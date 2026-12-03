//! save — 存档域校验（§8）+ 复盘重建（§7）
//!
//! 规格 §8：全量快照序列化 + 读后校验（原子语义：校验全通过才覆盖调用方状态）。
//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）+ 前 k 步逐条重放，确定性。
//!
//! 本模块纯逻辑层：域校验 / 复盘重建 / 容量截断。文件 I/O（one.sjq/one.sjg 磁盘
//! 读写 + 原子写 tmp+rename）属 jni/磁盘边界，留后续 NDK 阶段接 std::fs，此处只
//! 实现"校验 + 重建"纯函数（规格 §8 域校验 + §7 重放契约）。

use crate::board::N_CELLS;
use crate::state::{
    Cell, RANK_EMPTY, RANK_TOP, Rank, Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, State,
};

/// 复盘容量（对齐 C N_REPLAY=512：和棋前 1000 步，512 条够复盘）
pub const N_REPLAY: usize = 512;

/// 复盘记录器（规格 §7：走子记录 + 回放重建）
///
/// 基底用 60 格 cells 快照（非 30 字节布局）：精确还原 rank/side/revealed。
pub struct Replay {
    /// 开局 60 格快照（rank/side/revealed）
    pub init_cells: [Cell; N_CELLS],
    /// 开局 turn（ui_first 红先手语义）
    pub turn_init: Side,
    /// 开局 mode（LAY/FLIP 复盘语义）
    pub mode_init: u8,
    /// 走子序列（from, to），长度 n
    pub seq: Vec<[u8; 2]>,
    /// 每步是否翻棋（true=翻棋，false=走子）
    pub is_flip: Vec<bool>,
    /// 记录条数
    pub n: usize,
    /// 当前游标（进入复盘态从最新步开始；回退=cur-- 重建，前进=cur++ 走 1 步）
    pub cur: usize,
}

impl Replay {
    /// 初始化复盘记录器：拷开局 60 格快照 + turn/mode（规格 §7）
    ///
    /// ★ 注意：turn/mode 快照必须在 cells 快照之后写（C AUD-1000 B02-067：
    /// 旧缺陷 memset 清零含快照字段，前批误写在清零前被覆盖）。
    pub fn new(st: &State) -> Self {
        Self {
            init_cells: st.cells,
            turn_init: st.turn,
            mode_init: st.mode,
            seq: Vec::with_capacity(N_REPLAY),
            is_flip: Vec::with_capacity(N_REPLAY),
            n: 0,
            cur: 0,
        }
    }

    /// 记录一步（走子/翻棋成功）（规格 §7：容量满静默丢弃 + 越界 no-op）
    pub fn record(&mut self, from: usize, to: usize, is_flip: bool) {
        if self.n >= N_REPLAY {
            return; // 容量满静默丢弃（和棋 1000 步后半程，诚实边界）
        }
        if from >= N_CELLS || to >= N_CELLS {
            return; // 越界静默 no-op（外部输入脏值丢弃 = 无副作用）
        }
        self.seq.push([from as u8, to as u8]);
        self.is_flip.push(is_flip);
        self.n += 1;
        self.cur = self.n; // 游标跟随记录末尾
    }

    /// 设置游标（clamp 到 [0, n]）
    pub fn cur_set(&mut self, cur: usize) {
        self.cur = if cur > self.n { self.n } else { cur };
    }

    /// ★ RSAVE-001：悔棋时把复盘序列截断到 cur（丢弃撤销步的记录）。
    ///   与 cur_set 配套——只移游标不截断会让下次 record 追加到旧尾，seq 重复。
    pub fn truncate_to(&mut self, cur: usize) {
        let c = if cur > self.n { self.n } else { cur };
        self.seq.truncate(c);
        self.is_flip.truncate(c);
        self.n = c;
        self.cur = c;
    }

    pub fn cur(&self) -> usize {
        self.cur
    }
    pub fn count(&self) -> usize {
        self.n
    }

    /// 回放重建：st = 开局 60 格 cells 快照 + 前 cur 步逐条重走（规格 §7 确定性契约）
    ///
    /// 契约（C 实证）：
    /// ① 基底 = cells 快照（非 30 字节布局），精确还原 rank/side/revealed；
    /// ② 重放前全翻开（revealed=1，引擎 jq_can_move 要求）；
    /// ③ turn/mode 还原开局快照（旧硬编码 BLUE 缺陷已修）；
    /// ④ pieces_left/mines_cleared 归零（重放链自计数，防旧值残带入）；
    ///    ★ ROUND_11 D3-N1：旧注释含幻影字段 stale（Rust State 无此字段，系 C 口径残留），已删；
    /// ⑤ 中途失败（记录与引擎不一致）→ 快照恢复 + 返回 false（防御，不崩）。
    ///
    /// 返回：false=重建失败（已恢复调用方状态）/ true=重建成功。
    ///
    /// ★ ROUND_10 D3-N1 注释修正：旧注释称"仅骨架、重放由调用方驱动"已过时——
    ///   现实现（下方 ①② ... 及逐条重放段）已内置完整重放，本方法自洽完成"快照还原 +
    ///   计数器重置 + 逐条重放"，调用方无需再串接 try_move/flip。
    pub fn rewind_to(&self, st: &mut State, cur: usize) -> bool {
        // ★ 审计 A11：越界 cur clamp 到有效范围（与 cur_set 一致，不再直接拒绝）
        let cur = if cur > self.n { self.n } else { cur };
        // 防御：快照调用方原状态（重放失败时恢复）
        let snap = st.clone();
        // ① 开局 60 格快照还原
        st.cells = self.init_cells;
        // ② turn/mode 还原开局快照
        st.turn = self.turn_init;
        st.mode = self.mode_init;
        // ★ ROUND_40：ai_side 回到开局态（FLIP=UNKNOWN 待首翻定色；LAY=RED 固定），
        //   后续逐条重放的 flip() 会在首翻时重新定 ai_side（确定性重建）。
        st.ai_side = if self.mode_init == crate::state::MODE_FLIP {
            SIDE_UNKNOWN
        } else {
            SIDE_RED
        };
        // ③ winner 重置 + 计数器归零（重放链自计数）
        st.winner = crate::state::Winner::None;
        st.moves_since_eat = 0;
        st.total_moves = 0;
        st.pieces_left = [0, 0];
        st.mines_cleared = [0, 0];
        st.stage = crate::state::Stage::Play;
        // ★ F2 修复：删掉"强制全翻开"——init_cells 已是开局真实状态
        //   （明棋 revealed=true / 暗棋 revealed=false），强制翻开会让暗棋 flip 步回放失败
        //   （can_flip 见 revealed=true 直接拒）。按开局快照原样重放才是确定性重建。
        // ★ 审计 A4：逐条重放前 cur 步（规格 §7 确定性重建）
        for k in 0..cur {
            let (f, t) = (self.seq[k][0] as usize, self.seq[k][1] as usize);
            let ok = if self.is_flip[k] {
                // 暗棋翻棋步：明棋范式下已全翻开 → flip 失败属既定边界（防御中止）
                crate::rules::flip(st, f).is_some()
            } else {
                crate::rules::try_move(st, f, t).is_ok()
            };
            if !ok {
                *st = snap; // 重放失败：恢复调用方状态
                return false;
            }
        }
        true
    }
}

// ---- §8 存档域校验（原子语义：校验全通过才覆盖调用方状态）----

/// 读档后域校验（规格 §8：枚举域 / cells 逐格 / 计数钳）。
///
/// 返回：true=校验通过可覆盖 / false=脏档拒绝（调用方状态不变）。
/// 合法域：
///   - turn ∈ {0,1}
///   - stage ∈ {PLAY, OVER}（Rust 版无 SETUP，C STG_OVER=1 即上限）
///   - winner ∈ {None(-1), Blue(0), Red(1), Draw(2)}
/// - mode ∈ {LAY(0), FLIP(1)}
/// - cells 逐格：side∈{0,1,0xFF}、rank∈[0,24]、revealed∈{0,1}（越域格强制归零）
/// - 计数下界钳：pieces_left/mines_cleared 负值钳 0
///
/// ★ 审计 A5：两阶段存档校验（拒读不改调用方 + 显式净化）
/// 阶段1 `check_enums` 只读校验枚举域（失败调用方状态不变）；
/// 阶段2 `validate_state` 就地净化（cells 归零/计数钳）。
/// 文件反序列化层应先调 check_enums（原始判别值）再构造 State，最后调 validate_state。
pub fn check_enums(st: &State) -> bool {
    if !st.turn.is_valid() || st.mode > 1 { return false; }
    if !matches!(st.stage, crate::state::Stage::Play | crate::state::Stage::Over) { return false; }
    // winner 为 Rust enum（类型安全，非法判别值无法表达）；反序列化层须在构造 State 前校验原始 int ∈ {-1,0,1,2}
    true
}

pub fn validate_state(st: &mut State) -> bool {
    use crate::state::{Stage, Winner};
    // ★ P2-5 接线：阶段1 = 只读枚举域校验（check_enums，失败时不改调用方任何字段）；
    //   阶段2 = 下方就地净化（cells 归零/计数钳）。此前 check_enums 零调用死代码，
    //   SPEC §8 两阶段契约未落地。现在所有 validate_state 调用点自动获得两阶段语义。
    if !check_enums(st) {
        return false;
    }
    // 枚举域校验（任一越域拒读）
    if !st.turn.is_valid() {
        return false;
    }
    if matches!(st.stage, Stage::Over) {
        // OK
    } else if !matches!(st.stage, Stage::Play) {
        return false;
    }
    match st.winner {
        Winner::None | Winner::Blue | Winner::Red | Winner::Draw => {}
    }
    if st.mode > 1 {
        return false;
    }
    // cells 逐格域校验（越域格强制归零，防脏值入引擎）
    for c in st.cells.iter_mut() {
        let side_ok = matches!(c.side, SIDE_BLUE | SIDE_RED | SIDE_UNKNOWN);
        // ★ F3: rank 域 side 感知——红方已翻开存 +0xc(≤24)，蓝方/未定色 raw(≤12)。
        //   旧版统一 ≤24 会让蓝方脏 rank∈[13,24] 通过校验，rank_of 钳到 12=军旗 → 错误胜负。
        let rank_ok = if c.side == SIDE_RED {
            c.rank <= Rank(RANK_TOP.0 + 0x0c) // 红方 ≤24
        } else {
            c.rank <= RANK_TOP // 蓝/未定色 ≤12
        };
        // revealed 已是 bool（类型安全，非法值无法表达）——原 rev_ok 域校验前移到反序列化边界
        if !side_ok || !rank_ok {
            c.rank = RANK_EMPTY;
            c.side = SIDE_UNKNOWN;
            c.revealed = false;
        }
    }
    // 计数下界钳 0（负值脏档钳 0，防进规则引擎/AI）
    for i in 0..2 {
        if st.pieces_left[i] < 0 {
            st.pieces_left[i] = 0;
        }
        if st.mines_cleared[i] < 0 {
            st.mines_cleared[i] = 0;
        }
    }
    // ★ ROUND_11 D5-N1 修复：mse/total_moves 上下界钳（脏档 i32::MAX 经 rules.rs 的
    //   `+=1` 回绕成负数 → 假和棋/计数错乱；与已修下界 D5-03 是不同面）。
    //   moves_since_eat 上限 1000（≥70 即触发和棋，钳 1000 不影响行为）；
    //   total_moves 上限 10000（远超 1000 步和棋线，超此值必为脏档）。
    const MSE_MAX: i32 = 1000;
    const TOTAL_MAX: i32 = 10_000;
    st.moves_since_eat = st.moves_since_eat.clamp(0, MSE_MAX);
    st.total_moves = st.total_moves.clamp(0, TOTAL_MAX);
    // ★ ROUND_52d：stage/winner 一致性净化——winner 已决 ⟹ 终局必然已发生。
    //   脏档（手工构造/损坏/旧版）stage=Play + winner≠None：读档后 move_legal 已拒走子
    //   （ROUND_86 D5-01/02），但渲染仍按 stage=Play 画对局界面、AI 可能继续走——
    //   一致性修复：stage→Over（保留胜负），防"winner 已决却像在继续下"的错乱。
    if st.stage == Stage::Play && st.winner != Winner::None {
        st.stage = Stage::Over;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Stage, Winner};

    // §8 枚举域校验：脏 turn/stage/mode 拒读
    #[test]
    fn sjg_domain_check() {
        let mut st = State::new();
        st.mode = 2; // 越域（turn 已 Side enum 类型安全，无法表达非法判别值）
        assert!(!validate_state(&mut st), "turn=2 拒读");
        let mut st2 = State::new();
        st2.turn = SIDE_RED;
        st2.stage = Stage::Over; // 合法
        st2.winner = Winner::Red; // 合法
        st2.mode = 1; // FLIP 合法
        assert!(validate_state(&mut st2), "合法域通过");
    }

    // §8 cells 逐格越域强制归零
    #[test]
    fn sjg_cells_domain() {
        let mut st = State::new();
        st.cells[0].rank = Rank(30); // >24 越域
        st.cells[0].side = SIDE_BLUE;
        st.cells[0].revealed = true;
        assert!(validate_state(&mut st), "cells 越域格归零不拒读");
        assert_eq!(st.cells[0].rank, RANK_EMPTY, "越域格 rank 归零");
        assert_eq!(st.cells[0].side, SIDE_UNKNOWN, "越域格 side 归 UNKNOWN");

        let mut st2 = State::new();
        // side 非法值在反序列化边界 from_raw 拒（Side enum 内部无法表达）
        assert!(Side::from_raw(7).is_none(), "越域 side=7 被 from_raw 拒（类型安全边界）");
        // 内部"越域格归零"改由 rank 越域触发验证
        st2.cells[5].rank = Rank(30); // >24 越域
        st2.cells[5].revealed = true;
        assert!(validate_state(&mut st2));
        assert_eq!(st2.cells[5].rank, RANK_EMPTY, "越域格全格归零");
    }

    // §8 计数下界钳 0
    #[test]
    fn sjg_count_clamp() {
        let mut st = State::new();
        st.pieces_left[0] = -3;
        st.pieces_left[1] = 2;
        st.mines_cleared[0] = -1;
        assert!(validate_state(&mut st));
        assert_eq!(st.pieces_left[0], 0, "负值钳 0");
        assert_eq!(st.pieces_left[1], 2, "正值保持");
        assert_eq!(st.mines_cleared[0], 0);
    }

    // §7 复盘记录 + 游标跟随
    #[test]
    fn replay_record_cursor() {
        let st = State::new();
        let mut rp = Replay::new(&st);
        assert_eq!(rp.count(), 0);
        rp.record(6, 11, false);
        assert_eq!(rp.count(), 1);
        assert_eq!(rp.cur(), 1, "游标跟随记录末尾");
        rp.record(30, 25, true);
        assert_eq!(rp.count(), 2);
        assert_eq!(rp.cur(), 2);
        rp.cur_set(0);
        assert_eq!(rp.cur(), 0);
        rp.cur_set(999);
        assert_eq!(rp.cur(), 2, "clamp 到 n");
    }

    // §7 复盘重建：开局快照 + 全翻开 + 计数归零
    #[test]
    fn replay_rewind_mingqi() {
        // ★ 审计 A4：用真实布局 + 合法走子（旧夹具从空盘记录 6→11，重放必失败）
        let mut init = crate::gametest::make_default_layout();
        init.turn = SIDE_BLUE;
        init.mode = 0; // LAY 明棋（棋子已 revealed，可重放走子）
        init.cfg = [1, 1, 1, 1, 0];

        let mut rp = Replay::new(&init);
        rp.record(6, 11, false); // cell6→cell11 合法走子（真机实证）

        let mut st = init.clone();
        let ok = rp.rewind_to(&mut st, 1);
        assert!(ok);
        assert_eq!(st.turn, SIDE_RED, "重放1步后 turn 切红");
        assert_eq!(st.mode, 0, "mode 还原开局快照");
        assert!(st.cells[6].is_empty(), "重放后源格 cell6 清空");
        assert!(!st.cells[11].is_empty(), "重放后目标格 cell11 有子");
        assert_eq!(st.mines_cleared, [0, 0]);
        assert_eq!(st.mines_cleared, [0, 0]);
        assert_eq!(st.stage, Stage::Play);
    }

    // §7 复盘一致性：记录 N 步 → rewind K → 与独立重放前 K 步 cells 逐格一致
    #[test]
    fn replay_vs_independent_replay() {
        let init = crate::gametest::make_default_layout();
        // ★ 动态生成合法走子序列（模拟 C run_replay 的 gen_moves），避免固定坐标失效
        let mut gen = init.clone();
        let mut seq: Vec<(usize, usize)> = Vec::new();
        for _ in 0..4 {
            if let Some(mv) = crate::ai::ai_pick(&gen, 1) {
                if mv.is_flip { break; }
                if crate::rules::try_move(&mut gen, mv.from, mv.to).is_ok() {
                    seq.push((mv.from, mv.to));
                } else { break; }
            } else { break; }
        }
        let k = seq.len() / 2;
        assert!(k >= 1, "至少生成 1 步合法序列");
        let mut rp = Replay::new(&init);
        for &(f, t) in &seq { rp.record(f, t, false); }
        // 独立重放前 K 步（不走 replay API）
        let mut ref_st = init.clone();
        for &(f, t) in &seq[..k] {
            let _ = crate::rules::try_move(&mut ref_st, f, t);
        }
        // replay API 重放到 cur=2
        let mut got = init.clone();
        let ok = rp.rewind_to(&mut got, k);
        assert!(ok, "rewind cur=k 成功");
        // cells 逐格一致（确定性契约）
        let same = got.cells.iter().zip(ref_st.cells.iter()).all(|(a, b)| {
            a.rank == b.rank && a.side == b.side && a.revealed == b.revealed
        });
        assert!(same, "rewind 重建 cells == 独立重放前 K 步（C run_replay 基准）");
    }

    // ★ 悔棋一致性：走子前快照 → 走子 → undo_restore → 状态回退
    #[test]
    fn undo_roundtrip_restores_state() {
        let mut st = crate::gametest::make_default_layout();
        st.cfg = [1, 1, 1, 1, 0];
        let snap = st.clone();
        // 玩家 EAT（蓝 25 吃红 30）
        let ev = crate::rules::try_move(&mut st, 25, 30);
        assert_eq!(ev, Ok(crate::state::Ev::Eat), "走子 EV_EAT（C run_undo 步骤1）");
        assert!(st.cells[25].is_empty() && !st.cells[30].is_empty(), "走子改变棋盘");
        // undo 恢复全字段（★ P3-03 ROUND_2 P1：旧判据只断言 cells/turn/stage 3/12 字段，
        //   漏 winner/mode/cfg/ai_side/mse/tm/mc/pl/enter_base——undo_restore 本体是全字段 clone）
        st.undo_restore(&snap);
        let same_cells = st.cells.iter().zip(snap.cells.iter())
            .all(|(a,b)| a.rank==b.rank && a.side==b.side && a.revealed==b.revealed);
        assert!(same_cells, "undo_restore cells 全格回退（C run_undo 基准）");
        assert_eq!(st.turn, snap.turn, "undo_restore turn");
        assert_eq!(st.stage, snap.stage, "undo_restore stage");
        assert_eq!(st.winner, snap.winner, "undo_restore winner");
        assert_eq!(st.mode, snap.mode, "undo_restore mode");
        assert_eq!(st.cfg, snap.cfg, "undo_restore cfg");
        assert_eq!(st.ai_side, snap.ai_side, "undo_restore ai_side");
        assert_eq!(st.moves_since_eat, snap.moves_since_eat, "undo_restore moves_since_eat");
        assert_eq!(st.total_moves, snap.total_moves, "undo_restore total_moves");
        assert_eq!(st.mines_cleared, snap.mines_cleared, "undo_restore mines_cleared");
        assert_eq!(st.pieces_left, snap.pieces_left, "undo_restore pieces_left");
        assert_eq!(st.enter_base, snap.enter_base, "undo_restore enter_base（W-08 标记同步）");
    }

    /// ★ ROUND_2-A P1 修正（A2）：旧判据"12 字段"是**数量口径非覆盖口径**——EAT 走子只改
    ///   cells/turn/total_moves 3 项，其余 9 项走子前后本就相等 → `st.X==snap.X` **恒真**
    ///   （突变实证：undo_restore 漏 winner+enter_base → 测试仍 PASS，零覆盖）。
    ///   修法：undo **前**把**所有**字段人为改成与快照不同的值——若 undo_restore 漏任一字段，
    ///   该字段保留脏值 ≠ snap 值 → 断言必失败。区分力与走子改了几项无关，12 字段全覆盖。
    #[test]
    fn undo_restores_every_field_even_when_move_left_it_unchanged() {
        use crate::state::{MODE_LAY, Stage, Winner};
        let mut st = crate::gametest::make_default_layout();
        st.cfg = [1, 1, 1, 1, 0];
        st.mines_cleared = [2, 3];
        st.pieces_left = [17, 21];
        st.ai_side = SIDE_RED;
        st.moves_since_eat = 33;
        st.total_moves = 42;
        st.enter_base[3] = true;
        let snap = st.clone();
        // 玩家 EAT（蓝 25 吃红 30）→ 再 undo
        let ev = crate::rules::try_move(&mut st, 25, 30);
        assert_eq!(ev, Ok(crate::state::Ev::Eat), "走子 EV_EAT");
        // ★ 核心：把**所有**持久字段改成 ≠ snap 的脏值（模拟"undo 漏拷该字段"的后果）
        st.turn = snap.turn.opposite();
        st.stage = Stage::Over;
        st.winner = Winner::Blue;
        st.mode = MODE_LAY;
        st.cfg = [0, 1, 0, 1, 1];
        st.ai_side = SIDE_BLUE;
        st.moves_since_eat = 1;
        st.total_moves = 999;
        st.mines_cleared = [9, 9];
        st.pieces_left = [1, 1];
        st.enter_base = [true; crate::board::N_CELLS];
        // 若 undo_restore 漏任一字段 → 该字段保留脏值 ≠ snap → 断言失败（12 字段全覆盖）
        st.undo_restore(&snap);
        assert!(st.cells.iter().zip(snap.cells.iter())
            .all(|(a,b)| a.rank==b.rank && a.side==b.side && a.revealed==b.revealed),
            "undo_restore cells 全格回退");
        assert_eq!(st.turn, snap.turn, "undo_restore turn（脏值须被 snap 覆盖）");
        assert_eq!(st.stage, snap.stage, "undo_restore stage（脏值须被 snap 覆盖）");
        assert_eq!(st.winner, snap.winner, "undo_restore winner（脏值须被 snap 覆盖）");
        assert_eq!(st.mode, snap.mode, "undo_restore mode（脏值须被 snap 覆盖）");
        assert_eq!(st.cfg, snap.cfg, "undo_restore cfg（脏值须被 snap 覆盖）");
        assert_eq!(st.ai_side, snap.ai_side, "undo_restore ai_side（脏值须被 snap 覆盖）");
        assert_eq!(st.moves_since_eat, snap.moves_since_eat, "undo_restore moves_since_eat");
        assert_eq!(st.total_moves, snap.total_moves, "undo_restore total_moves");
        assert_eq!(st.mines_cleared, snap.mines_cleared, "undo_restore mines_cleared");
        assert_eq!(st.pieces_left, snap.pieces_left, "undo_restore pieces_left");
        assert_eq!(st.enter_base, snap.enter_base, "undo_restore enter_base（W-08 标记回退）");
    }

    /// §7 复盘越界 cur 拒绝/clamp：`rewind_to` 越界 cur 应 clamp 到 n 且状态重建成功（审计 A11）
    #[test]
    fn replay_rewind_oob() {
        let st = State::new();
        let rp = Replay::new(&st);
        let mut out = State::new();
        assert!(rp.rewind_to(&mut out, 999), "cur>n clamp 到 n（审计 A11），重建成功");
        assert_eq!(out.stage, crate::state::Stage::Play, "重建后阶段合法");
        assert!(out.turn.is_valid(), "重建后 turn 合法");
    }
}

#[cfg(test)]
mod dark_replay_tests {
    use super::*;
    use crate::state::{Cell, Rank, MODE_FLIP};

    #[test]
    fn dark_game_replay_with_flip_step() {
        // ★ F2: 暗棋对局含 flip 步，复盘必须能重建（旧版强制全翻开导致 flip 回放失败）
        let mut st = State::new();
        st.mode = MODE_FLIP;
        // 两个未翻暗子
        // ★ ROUND_34：暗子预设色（蓝半区=蓝方），翻只揭示不改归属
        st.cells[6] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: false };
        st.cells[11] = Cell { rank: Rank(5), side: SIDE_RED, revealed: false };
        let st_init = st.clone();
        let mut rp = Replay::new(&st_init);
        // 记录一个翻棋步（cell6）
        rp.record(6, 6, true);
        // 重放到第1步：应成功（flip 回放），且 cell6 已翻开定色
        let mut out = st_init.clone();
        assert!(rp.rewind_to(&mut out, 1), "暗棋 flip 步复盘应成功");
        assert!(out.cells[6].revealed, "翻棋步回放后 cell6 已翻开");
        // 重放到第0步：回到开局未翻
        let mut out0 = st_init.clone();
        assert!(rp.rewind_to(&mut out0, 0), "回退到开局应成功");
        assert!(!out0.cells[6].revealed, "开局 cell6 未翻");
    }

    #[test]
    fn real_move_sequence_record_rewind() {
        // ★ F2 接线回归：真实走子（非测试合成）记录→逐步重放→回退/前进，验证生产链契约
        use crate::gametest::make_default_layout;
        use crate::state::SIDE_BLUE;
        let st0 = make_default_layout();
        let mut st = st0.clone();
        let mut rp = Replay::new(&st0);
        st.turn = SIDE_BLUE;
        // 找一个合法走子并记录（蓝方子）
        let mut rec = None;
        'outer: for from in 0..60 {
            if st.cells[from].is_empty() || st.cells[from].side != SIDE_BLUE || !st.cells[from].revealed { continue; }
            for to in 0..60 {
                if crate::rules::can_move(&st, from, to) {
                    assert!(crate::rules::try_move(&mut st, from, to).is_ok());
                    rp.record(from, to, false);
                    rec = Some((from, to));
                    break 'outer;
                }
            }
        }
        let (from, to) = rec.expect("开局应有合法走子");
        assert_eq!(rp.count(), 1);
        // 回放 1 步 = 当前真实局面（位置 moved）
        let mut out1 = st0.clone();
        assert!(rp.rewind_to(&mut out1, 1), "真实走子回放应成功");
        assert!(out1.cells[to].side == SIDE_BLUE, "回放后目标格有蓝子");
        assert!(out1.cells[from].is_empty(), "回放后源格空");
        // 回退 0 步 = 开局
        let mut out0 = st0.clone();
        assert!(rp.rewind_to(&mut out0, 0));
        assert!(
            out0.cells.iter().zip(st0.cells.iter()).all(|(a, b)| a.rank == b.rank && a.side == b.side && a.revealed == b.revealed),
            "回退到开局应还原 60 格"
        );
    }
}

#[cfg(test)]
mod domain_side_tests {
    use super::*;
    use crate::state::{Cell, Rank, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN};

    #[test]
    fn rank_domain_is_side_aware() {
        // ★ F3: 蓝方 rank=20（红方编码域）必须被拒归零，红方 rank=20 合法保留
        let mut st = State::new();
        st.cells[0] = Cell { rank: Rank(20), side: SIDE_BLUE, revealed: true };
        st.cells[1] = Cell { rank: Rank(20), side: SIDE_RED, revealed: true };
        st.cells[2] = Cell { rank: Rank(20), side: SIDE_UNKNOWN, revealed: false };
        assert!(validate_state(&mut st));
        assert!(st.cells[0].is_empty(), "蓝方 rank20 归零");
        assert_eq!(st.cells[1].rank, Rank(20), "红方 rank20 保留");
        assert!(st.cells[2].is_empty(), "未定色 rank20 归零");
    }
}

// ============================================================================
// ★ F4 存档全量序列化 / 反序列化（SPEC §8：全字段快照 + 分层校验 + 原子语义）
// ============================================================================

const SAVE_MAGIC: &str = "JQRS2"; // ★ ROUND_40：头部新增 ai_side(16)，旧格式 JQRS1 拒读

/// 全量序列化 State → 文本（60 格 + turn/stage/winner/计数/mode/cfg）。
/// 格式：magic|turn|stage|winner|mse|tm|mc0|mc1|pl0|pl1|mode|cfg0..4|60×(rank,side,revealed)
pub fn serialize_state(st: &State) -> String {
    // ★ ROUND_15 D1-N4：改用 state 单一真值源的 to_raw（原硬编码两处 match 易漂移）
    let stage = st.stage.to_raw();
    let winner = st.winner.to_raw();
    let mut s = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        SAVE_MAGIC, st.turn.to_raw(), stage, winner, st.moves_since_eat, st.total_moves,
        st.mines_cleared[0], st.mines_cleared[1], st.pieces_left[0], st.pieces_left[1],
        st.mode, st.cfg[0], st.cfg[1], st.cfg[2], st.cfg[3], st.cfg[4], st.ai_side.to_raw()
    );
    for c in st.cells.iter() {
        s.push_str(&format!("|{},{},{}", c.rank.0, c.side.to_raw(), if c.revealed { 1 } else { 0 }));
    }
    s
}

/// 反序列化 + 分层校验（SPEC §8）：
/// ① magic / 字段数 / 枚举原始域不符 → 拒读（返回 None，调用方状态不变）
/// ② cells 越域格 → 就地净化（rank=0/side=0xFF/revealed=false）
/// ③ 计数负值 → 钳 0
pub fn deserialize_state(text: &str) -> Option<State> {
    use crate::state::{Stage, Winner};
    let parts: Vec<&str> = text.split('|').collect();
    if parts.len() != 17 + N_CELLS || parts[0] != SAVE_MAGIC { return None; }
    let hdr = 17; // ★ ROUND_40：头部新增 ai_side(16) → cells 起点 16→17
    let p = |i: usize| parts[i].parse::<i32>().ok();
    // ★ P2 根治：严格 u8 范围解析——旧 `p(i)? as u8` 会把 256 截断成 0、257 截断成 1
    //   静默接受越域枚举（SPEC §8 要求拒读）。现在解析 i32 后显式判 0..=255 再转。
    let pu8 = |i: usize| -> Option<u8> { let v = p(i)?; if (0..=255).contains(&v) { Some(v as u8) } else { None } };
    // 枚举原始域（硬拒，拒读不改调用方）
    let turn = crate::state::Side::from_raw(pu8(1)?)?;
    if !turn.is_valid() { return None; }
    // ★ ROUND_15 D1-N4：改用 state 单一真值源的 from_raw（与 serialize 对称）
    let stage = Stage::from_raw(p(2)?)?;
    let winner = Winner::from_raw(p(3)?)?;
    let mode = pu8(10)?; // 头部字段：magic(0) turn(1) stage(2) winner(3) mse(4) tm(5) mc0(6) mc1(7) pl0(8) pl1(9) mode(10) cfg(11..16)
    if mode > 1 { return None; }
    let cfg: [u8; 5] = [pu8(11)?, pu8(12)?, pu8(13)?, pu8(14)?, pu8(15)?];
    let ai_side = crate::state::Side::from_raw(pu8(16)?).unwrap_or(SIDE_UNKNOWN);
    let mut st = State {
        cells: [Cell::empty(); N_CELLS],
        enter_base: [false; N_CELLS], // W-08：不持久化，读档视为"本局未移动进入"
        turn, stage, winner,
        moves_since_eat: p(4)?, total_moves: p(5)?,
        mines_cleared: [p(6)?, p(7)?], pieces_left: [p(8)?, p(9)?],
        mode, ai_side, cfg, wgpu_init_done: false, wgpu_log_done: false,
    };
    // ★ ROUND_09 D1-N1 修复：cells 逐格【就地净化】（与 SPEC §8 / validate_state 契约一致）——
    //   旧版对非法 side / revealed="2" / parse 失败走 ? / return None = 硬拒整档，
    //   单格脏字段就丢整份存档，与"越域格强制归零、不拒读"的规格相反。
    //   现所有单格字段异常都归零该格（Cell::empty），整档仍可读。
    for i in 0..N_CELLS {
        let cell_fields: Vec<&str> = parts[hdr + i].split(',').collect();
        // 字段结构异常（非 3 段）也只归零该格，不拒整档
        if cell_fields.len() != 3 { st.cells[i] = Cell::empty(); continue; }
        let rank = match cell_fields[0].parse::<u8>() { Ok(v) => v as i32, Err(_) => { st.cells[i] = Cell::empty(); continue; } };
        let side_raw = match cell_fields[1].parse::<u8>() { Ok(v) => v, Err(_) => { st.cells[i] = Cell::empty(); continue; } };
        // 非法阵营域 → 归 UNKNOWN（不拒整档）；后续 rank 净化按未定方域（≤12）
        let side = crate::state::Side::from_raw(side_raw).unwrap_or(SIDE_UNKNOWN);
        // revealed 非 0/1 → 归 false（不拒整档）
        let mut revealed = match cell_fields[2] { "0" => false, "1" => true, _ => false };
        // ★ ROUND_09 D5-N1 修复：脏档 revealed=true 但 side=UNKNOWN(0xFF) 是不一致态（揭示必已定色）——
        //   困毙扫描两分支都会跳过该格（分支1要 !revealed，分支2要 side≠UNKNOWN）→ 误判困毙。
        //   归一为 revealed=false，退回"可翻未定色子"语义，两分支不再同时落空。
        if revealed && side == SIDE_UNKNOWN { revealed = false; }
        // rank 域 side 感知净化（红≤24 / 蓝·未定≤12，越域归零）
        let rank_limit = RANK_TOP.0 as i32 + if side == SIDE_RED { 0x0c } else { 0 };
        let rank_ok = rank >= 0 && rank <= rank_limit;
        st.cells[i] = if rank_ok {
            Cell { rank: Rank(rank as u8), side, revealed }
        } else {
            Cell::empty()
        };
    }
    // 阶段2：计数负值钳 0（就地净化，不改枚举已校验领域）
    validate_state(&mut st);
    Some(st)
}

#[cfg(test)]
mod save_roundtrip_tests {
    use super::*;
    use crate::gametest::make_flip_layout;
    use crate::state::{Stage, Winner};

    #[test]
    fn full_state_roundtrip() {
        // ★ ROUND_14 D1-N2：旧版名为"全字段"却只断言 5/10 字段，且 mse/mc/pl 留默认值 →
        //   即便 serialize 漏字段也测不出。现把所有持久字段设为非默认值再逐一断言。
        let mut st = make_flip_layout();
        st.turn = SIDE_RED; st.stage = Stage::Over; st.winner = Winner::Blue;
        st.cfg = [1, 0, 1, 0, 1]; st.total_moves = 42;
        st.moves_since_eat = 33; st.mines_cleared = [2, 3]; st.pieces_left = [17, 21];
        st.ai_side = SIDE_RED; // ROUND_40：ai_side 非默认，验证持久化
        // ★ P3-01（ROUND_2 P2）：make_flip_layout 的 mode=FLIP 与 State::new() 默认同值，
        //   未达"所有持久字段设非默认"——显式设 MODE_LAY（非默认）再断言往返。
        st.mode = crate::state::MODE_LAY;
        let text = serialize_state(&st);
        let got = deserialize_state(&text).expect("合法存档应可读");
        assert_eq!(got.cells.iter().map(|c|(c.rank.0,c.side.to_raw(),c.revealed)).collect::<Vec<_>>(),
                   st.cells.iter().map(|c|(c.rank.0,c.side.to_raw(),c.revealed)).collect::<Vec<_>>());
        // 10 类持久字段逐一断言（wgpu_* 运行时标记不入存档，排除）
        assert_eq!(got.turn, st.turn);
        assert_eq!(got.stage, st.stage);
        assert_eq!(got.winner, st.winner);
        assert_eq!(got.mode, st.mode);
        assert_eq!(got.cfg, st.cfg);
        assert_eq!(got.ai_side, st.ai_side, "ROUND_40 ai_side 须持久化");
        assert_eq!(got.moves_since_eat, st.moves_since_eat);
        assert_eq!(got.total_moves, st.total_moves);
        assert_eq!(got.mines_cleared, st.mines_cleared);
        assert_eq!(got.pieces_left, st.pieces_left);
    }

    #[test]
    fn corrupt_save_rejected_or_purified() {
        let st = make_flip_layout();
        let text = serialize_state(&st);
        // magic 损坏 → 拒读
        assert!(deserialize_state(&text.replace("JQRS2", "BAD!!")).is_none());
        // turn 越域 → 拒读（不改调用方，函数返回 None）
        let mut parts: Vec<&str> = text.split('|').collect();
        parts[1] = "2"; // turn=2 非法
        assert!(deserialize_state(&parts.join("|")).is_none());        // ★ P2 回归：越域整数 256 不得被 as u8 截断成 0 静默接受（turn/mode/cfg 同理）
        let mut parts: Vec<&str> = text.split('|').collect();
        parts[10] = "257"; // mode=257（截断成 1 会被旧逻辑接受）
        assert!(deserialize_state(&parts.join("|")).is_none(), "mode 越域整数应拒读");
        let mut parts: Vec<&str> = text.split('|').collect();
        parts[11] = "256"; // cfg[0]=256（截断成 0 会被旧逻辑接受）
        assert!(deserialize_state(&parts.join("|")).is_none(), "cfg 越域整数应拒读");
        // ★ ROUND_09 D1-N1：cells 单格脏字段【就地净化不拒读】——与 SPEC §8 / validate_state 契约一致。
        //   整档仍可读，仅该格归零；全局元字段（magic/turn/mode/cfg）仍严格拒读（上方断言）。
        let mut parts: Vec<String> = text.split('|').map(str::to_string).collect();
        let cell_parts: Vec<String> = parts[17].split(',').map(str::to_string).collect();
        assert_eq!(cell_parts.len(), 3);
        let (rank_s, side_s, _reveal_s) = (&cell_parts[0], &cell_parts[1], &cell_parts[2]);
        // revealed=2 → 净化为 false，整档可读
        parts[17] = format!("{},{},2", rank_s, side_s);
        let purified = deserialize_state(&parts.join("|")).expect("单格 revealed 越域不应拒整档");
        assert!(!purified.cells[0].revealed, "revealed 越域应净化为 false");
        // side=9（非法阵营）→ 净化为 UNKNOWN，整档可读
        parts[17] = format!("{},9,{}", rank_s, _reveal_s);
        let purified = deserialize_state(&parts.join("|")).expect("单格 side 越域不应拒整档");
        assert_eq!(purified.cells[0].side, SIDE_UNKNOWN, "side 越域应净化为 UNKNOWN");
        // rank parse 失败 → 净化该格为空，整档可读
        parts[17] = format!("bad,{},{}", side_s, _reveal_s);
        let purified = deserialize_state(&parts.join("|")).expect("单格 rank parse 失败不应拒整档");
        assert_eq!(purified.cells[0].rank.0, RANK_EMPTY.0, "rank parse 失败应净化为空格");
        // ★ P3-02（ROUND_2 P2 缺口）：rank **越域整数**（>红方上限 24）经 deserialize 净化，
        //   非仅 parse 失败。★ ROUND_2-A A3-rank 归因更正：净化由**两条路径兜底**
        //   （inline 域检查 `save.rs:566-567` + `validate_state` `save.rs:203-210`）——
        //   突变实验须**同时**破坏两条路径才会 FAIL（仅破坏 inline 时 validate_state 兜住），
        //   故本断言的归因不能单一化为 inline 判分。
        let mut parts: Vec<String> = text.split('|').map(str::to_string).collect();
        parts[17] = format!("30,{},{}", side_s, _reveal_s); // rank=30 > 24
        let purified = deserialize_state(&parts.join("|")).expect("rank 越域整数不应拒整档");
        assert_eq!(purified.cells[0].rank.0, RANK_EMPTY.0, "rank 越域整数应净化为空格");
        // ★ P3-02：turn 越域整数 256/257 不得被 as u8 截断接受（实现 pu8 save.rs:516 拒读）
        //   ★ ROUND_2-A A3-turn 归因更正：本断言与上方 `mode=257`/`cfg[0]=256` 断言**走同一
        //   `pu8` 闭包**（`save.rs:528`）——突变 `pu8` 时测试**先** FAIL 于 mode/cfg 处，
        //   永不到达此处，故本断言是**冗余覆盖**（保留作文档价值，非独立判据）。
        let mut parts: Vec<&str> = text.split('|').collect();
        parts[1] = "256";
        assert!(deserialize_state(&parts.join("|")).is_none(), "turn=256 越域整数应拒读");
        parts[1] = "257";
        assert!(deserialize_state(&parts.join("|")).is_none(), "turn=257 越域整数应拒读");
    }

    /// P3-07（★ ROUND_2 P0 缺口）：enter_base 不持久化读档语义（W-08）
    ///   曾"本局移动进入"大本营的子（enter_base=true 冻结）读档后 enter_base 归零
    ///   （视为"本局未移动进入"）→ 可正常移动（不误冻结）。
    ///   ★ ROUND_2-A A1 归因更正：置零**不是**某条显式清零语句的效果，而是"存档格式
    ///   不含 enter_base 字段"的直接后果（serialize_state 不写它，deserialize 构造时
    ///   按 `[false; N_CELLS]` 初始化，见本文件 deserialize 的 State 字面量）——
    ///   突变实验：把 deserialize 的 enter_base 改成 `[true; N_CELLS]` → 本测试 FAIL，
    ///   而"走子闸门读 enter_base"路径不受影响，证实归因在**持久化格式**而非几何。
    #[test]
    fn enter_base_reset_on_load_allows_base_piece_to_move() {
        let mut st = State::new();
        st.mode = crate::state::MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_BLUE;
        st.stage = Stage::Play;
        for c in st.cells.iter_mut() { *c = Cell::empty(); }
        st.cells[3] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // (0,3) 大本营
        st.enter_base[3] = true; // 本局移动进入 → 冻结
        assert!(!crate::rules::can_move(&st, 3, 4), "enter_base=true 冻结（读档前大本营子不可动）");
        // 序列化→反序列化：enter_base 不持久化 → 归零
        let text = serialize_state(&st);
        let got = deserialize_state(&text).expect("合法存档应可读");
        assert!(!got.enter_base[3], "读档后 enter_base 归零（W-08：读档视为本局未移动进入）");
        assert!(crate::rules::can_move(&got, 3, 4), "读档后大本营子可正常移动（不误冻结）");
    }

    // ★ ROUND_52d：stage=Play + winner 已决 脏档一致性净化——winner 已决 ⟹ 终局必然已发生，
    //   validate_state 修复 stage→Over（保留胜负），防"winner 已决却像在继续下"的错乱。
    //   突变删 validate_state 内一致性净化 → stage 仍 Play → FAIL。
    #[test]
    fn validate_fixes_play_with_winner_decided() {
        let mut st = make_flip_layout();
        st.stage = Stage::Play;
        st.winner = Winner::Blue; // 脏组合：winner 已决但 stage 仍 Play
        let ok = validate_state(&mut st);
        assert!(ok, "合法枚举域应通过校验");
        assert_eq!(st.stage, Stage::Over, "winner 已决 ⟹ stage 应修复为 Over（保留胜负）");
        assert_eq!(st.winner, Winner::Blue, "胜负应保留（不抹除）");
        // 对照：正常 Play + winner=None 不受影响
        let mut st2 = make_flip_layout();
        st2.stage = Stage::Play;
        st2.winner = Winner::None;
        validate_state(&mut st2);
        assert_eq!(st2.stage, Stage::Play, "正常 Play 不误改");
    }
}

#[cfg(test)]
mod rsave001_tests {
    use super::*;
    #[test]
    fn undo_replay_cursor_sync() {
        let st = crate::state::State::new();
        let mut rp = Replay::new(&st);
        rp.record(6, 11, false); // 玩家步
        rp.record(3, 8, false);  // AI 步
        assert_eq!(rp.count(), 2);
        // 模拟悔棋回到玩家动作前（cur=0）
        let cur = 0;
        rp.cur_set(cur);
        rp.truncate_to(cur);
        assert_eq!(rp.count(), 0, "悔棋后 replay 应回滚到 0 步");
        rp.record(6, 11, false); // 再走
        assert_eq!(rp.count(), 1, "再走后只应有 1 步，无重复");
        assert_eq!(rp.seq[0], [6, 11]);
    }
}
