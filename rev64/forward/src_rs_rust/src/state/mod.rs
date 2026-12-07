//! state — 对局状态数据模型 + 悔棋（对齐 junqi.h jq_state）
//!
//! 规格 §1/§8。棋子 rank 编码：1-9 普通（1 最强），10 炸弹，11 地雷，12 军旗。
//! 阵营：蓝 0 / 红 1 / 未知 0xFF（暗棋未定色）。

use crate::board::N_CELLS;
mod types;
// ★ 重构（拆基础类型域）：Rank/Side/Stage/Winner/Ev/Cell + 校验函数拆到 types.rs。
pub use types::*; // 基础类型 re-export（State 域 + 全模块跨域访问）

// ---- 对局状态 ----
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub cells: [Cell; N_CELLS],
    /// ★ ROUND_37（W-08 / R-06 裁决）："本局移动进入过大本营"的运行时标记。
    ///   原文「进入任何大本营的棋子不能再移动」只约束**移动进入**的子；
    ///   开局摆入大本营的子（原版布局 byte28 排长落 (0,3)/(11,1)）不算"进入"，可正常移动。
    ///   默认全 false（开局摆入的棋子不冻结）；`rules::try_move` 在棋子落入大本营时置 true；
    ///   `undo_restore` 全字段覆盖自动同步（State Clone）。不参与序列化（每局重置）。
    pub enter_base: [bool; N_CELLS],
    pub turn: Side,      // 当前方（类型安全 enum，原 u8 0/1）
    pub stage: Stage,
    pub winner: Winner,
    pub moves_since_eat: i32, // 连续无吃子步数（和棋 70 步）
    pub total_moves: i32,     // 总步数（和棋 DRAW_TOTAL_MOVES 步）
    pub mines_cleared: [i32; 2], // 暗棋工兵挖雷计数 [蓝,红]
    pub pieces_left: [i32; 2],   // 存活子数快照（仅开局置25/存档归零/域校验；无增量递减——对齐 C 已删 refresh 口径）
    pub mode: u8,          // MODE_LAY / MODE_FLIP
    /// ★ ROUND_40：AI 方（ruleflip「首翻定色」后确定）。SIDE_UNKNOWN=首翻未发生（无阵营业务），
    ///   首翻时定为「翻出暗藏色」的反色（人机 AI 持反色）。`ai_enabled` 据此动态判断，
    ///   不再硬编码红方。undo_restore 全字段覆盖自动同步。
    ///   ★ P3 审计更正（2026-12-03）：旧注释"不持久化（读档按 mode 重置）"与实现矛盾——
    ///   `serialize_state` 实际持久化 ai_side（save.rs:496），`deserialize_state` 读回（save.rs:526），
    ///   `full_state_roundtrip` 断言往返相等。更正为"持久化"。
    pub ai_side: Side,
    /// 规则开关实时值（规格 §2：cfg[0]和棋 cfg[1]大本营 cfg[2]吃雷 cfg[3]吃旗 cfg[4]暗棋门槛）
    /// ★ ROUND_12 D3-N1 注释更正：旧注释"开局快照语义"与 SPEC §2 相反——cfg 是 UI 层改开关
    ///   即写的【实时全局值】（规则引擎读当前值），不是开局快照；快照回滚由 Ui::cfg_snap 负责。
    pub cfg: [u8; 5],
    /// wgpu 出屏初始化标记（OnUpdate 首次 create_wgpu_device 后置 true）
    pub wgpu_init_done: bool,
    /// wgpu device 诊断日志只打一次
    pub wgpu_log_done: bool,
}


/// ★ 和棋阈值【单一真值源】（rulelay/ruleflip 原文「连续70步没吃子判和 /
///   双方总步数达1000判和」）——rules.rs 判定、gametest.rs 统计共用，杜绝两处硬编码漂移。
pub const DRAW_MOVES_SINCE_EAT: i32 = 70;
pub const DRAW_TOTAL_MOVES: i32 = 1000;

impl Default for State {
    fn default() -> Self { Self::new() }
}

impl State {
    /// 初始化空盘（全 60 格 RANK_EMPTY，蓝先手，PLAY，暗棋翻棋）
    /// ★ 原版对齐：g_opt_mode 默认 1（暗棋翻棋，先手翻子定色）——seed 开局即绿色方块背面。
    ///   旧 MODE_LAY(明棋) 是自创默认，真机 orig_human.png 实锤原版为暗棋。
    pub fn new() -> Self {
        Self {
            cells: [Cell::empty(); N_CELLS],
            enter_base: [false; N_CELLS],
            turn: SIDE_BLUE,
            stage: Stage::Play,
            winner: Winner::None,
            moves_since_eat: 0,
            total_moves: 0,
            mines_cleared: [0, 0],
            pieces_left: [0, 0],
            mode: MODE_FLIP,
            ai_side: SIDE_UNKNOWN,
            // 规则开关默认全开（对齐原版：和棋/大本营/吃雷/吃旗/暗棋门槛）
            cfg: [1, 1, 1, 1, 1],
            wgpu_init_done: false,
            wgpu_log_done: false,
        }
    }

    /// ★ ROUND_40：暗棋未翻子的暗藏颜色（半区固定）。
    ///   依据 = ruleflip「先手翻出第一个棋子后确定颜色」+ 原版布局两半区各 25 子、
    ///   各恰 1 司令/1 军旗。蓝半区（row0-5）藏蓝、红半区（row6-11）藏红。
    ///   未翻子不可移动（move_legal 拒 !revealed），故其位置即原始半区、藏色稳定。
    pub fn hidden_side_of(idx: usize) -> Side {
        if idx < N_CELLS && idx / 5 >= 6 { SIDE_RED } else { SIDE_BLUE }
    }

    /// ★ ROUND_45e（用户裁决"暗棋不是随机的 → 全盘随机洗牌 + 翻出定色"）：
    ///   暗棋随机布局。依据 = ruleflip「先手玩家翻出第一个棋子后确定该玩家持此种颜色」
    ///   （颜色未知需翻出才定 → 布局随机）+ 用户裁决。50 子（每色 25：1司令/1军长/2师长/
    ///   2旅长/2团长/2营长/3连长/3排长/3工兵/2炸弹/3雷/1旗）洗牌放**非行营 50 格**
    ///   （46 兵站 + 4 大本营），行营 10 格空（安全岛开局空）。颜色**预分配**（每色 25 子
    ///   含各兵种），翻出 reveal 即见色；首翻定色（flip 内）：第一个翻出的子颜色 = 先手方。
    ///   区别于旧 SPEC §5.3 固定布局：布局随机（不固定 JQ_DEFAULT_LAY）+ 颜色不按半区
    ///   （蓝子可到红半区），每色恰 1 司令（预分配保证）。种子可控 → 测试可复现。
    pub fn random_flip_layout(seed: u64) -> State {
        use crate::board::is_camp;
        const DARK_25: [u8; 25] =
            [1, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 7, 8, 8, 8, 9, 9, 9, 10, 10, 11, 11, 11, 12];
        let mut st = State::new();
        st.mode = MODE_FLIP;
        st.turn = SIDE_BLUE;
        st.stage = Stage::Play;
        st.winner = Winner::None;
        st.cfg = [1, 1, 1, 1, 1];
        st.moves_since_eat = 0;
        st.total_moves = 0;
        st.mines_cleared = [0, 0];
        st.pieces_left = [25, 25];
        st.ai_side = SIDE_UNKNOWN;
        // 50 子（每色 25，rank raw，side 预分配色）
        let mut pieces: Vec<(Rank, Side)> = Vec::with_capacity(50);
        for &r in &DARK_25 { pieces.push((Rank(r), SIDE_BLUE)); }
        for &r in &DARK_25 { pieces.push((Rank(r), SIDE_RED)); }
        // 50 可放格：非行营（60 - 行营 10 = 50，含大本营 4）
        let mut slots: Vec<usize> = (0..N_CELLS)
            .filter(|&i| !is_camp((i / 5) as i32, (i % 5) as i32))
            .collect();
        let mut rng = SplitMix64::new(seed);
        // Fisher-Yates 洗格 + 洗子（独立 shuffle；子按位映射格）
        for i in (1..slots.len()).rev() {
            let j = (rng.next_u64() % (i as u64 + 1)) as usize;
            slots.swap(i, j);
        }
        for i in (1..pieces.len()).rev() {
            let j = (rng.next_u64() % (i as u64 + 1)) as usize;
            pieces.swap(i, j);
        }
        for (k, &idx) in slots.iter().enumerate() {
            let (rank, side) = pieces[k];
            st.cells[idx] = Cell { rank, side, revealed: false };
        }
        st
    }

    /// 整盘恢复（悔棋）：全字段覆盖（规格 §6）
    pub fn undo_restore(&mut self, snap: &State) {
        if std::ptr::eq(self, snap) {
            return;
        }
        *self = snap.clone();
    }
}

/// ★ ROUND_45e：SplitMix64（可复现伪随机，无外部依赖）。
///   种子可控 → 测试可复现；生产种子 = 时间纳秒（random_flip_layout 调用方）。
struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self { SplitMix64(seed) }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests;
