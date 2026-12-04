//! state — 对局状态数据模型 + 悔棋（对齐 junqi.h jq_state）
//!
//! 规格 §1/§8。棋子 rank 编码：1-9 普通（1 最强），10 炸弹，11 地雷，12 军旗。
//! 阵营：蓝 0 / 红 1 / 未知 0xFF（暗棋未定色）。

use crate::board::N_CELLS;

// ---- 棋子等级（rank）----
/// 棋子等级 newtype：封装裸 u8，数值语义 100% 保留原版（含红方 +0xc 编码、脏 rank 域），
/// 杜绝 u8/i32 魔法数在比较中混用；行为等价。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Rank(pub u8);
impl Rank {
    pub const EMPTY: Rank = Rank(0);
    pub const BOMB: Rank = Rank(10);
    pub const MINE: Rank = Rank(11);
    pub const FLAG: Rank = Rank(12);
    pub const TOP: Rank = Rank(12);
    pub const WORKER: Rank = Rank(9);
}
impl From<u8> for Rank { fn from(v: u8) -> Self { Rank(v) } }
impl From<Rank> for u8 { fn from(r: Rank) -> Self { r.0 } }
impl From<Rank> for i32 { fn from(r: Rank) -> Self { r.0 as i32 } }
/// 兼容常量别名（值语义与 newtype 一致，类型从裸 u8 升级为 Rank）
pub const RANK_EMPTY: Rank = Rank::EMPTY;
pub const RANK_BOMB: Rank = Rank::BOMB;
pub const RANK_MINE: Rank = Rank::MINE;
pub const RANK_FLAG: Rank = Rank::FLAG;
pub const RANK_TOP: Rank = Rank::TOP;
pub const RANK_WORKER: Rank = Rank::WORKER;

// ---- 阵营（类型安全 enum，替代 u8 0/1/0xFF 哨兵）----
/// 阵营：蓝 / 红 / 未定色（暗棋翻棋前）。非法判别值在反序列化边界用 `from_raw` 拒绝。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    #[default]
    Blue,
    Red,
    Unknown,
}
impl Side {
    /// 存档原始判别值（对齐原版：蓝 0 / 红 1 / 未定色 0xFF）
    pub fn to_raw(self) -> u8 {
        match self {
            Side::Blue => 0,
            Side::Red => 1,
            Side::Unknown => 0xFF,
        }
    }
    /// 从存档原始值构造；非法值（非 0/1/0xFF）返回 None（域校验前移到此边界）
    pub fn from_raw(v: u8) -> Option<Self> {
        match v {
            0 => Some(Side::Blue),
            1 => Some(Side::Red),
            0xFF => Some(Side::Unknown),
            _ => None,
        }
    }
    /// 已定色（蓝/红；未定色不在此列）
    pub fn is_valid(self) -> bool {
        !matches!(self, Side::Unknown)
    }
    /// 对方阵营（原 `1 - side` 运算，类型安全）
    pub fn opposite(self) -> Self {
        match self {
            Side::Blue => Side::Red,
            Side::Red => Side::Blue,
            Side::Unknown => Side::Unknown,
        }
    }
}
impl std::fmt::Display for Side {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_raw())
    }
}
// 兼容常量别名：减少 217 处调用点改动，值语义与 enum 完全一致
pub const SIDE_BLUE: Side = Side::Blue;
pub const SIDE_RED: Side = Side::Red;
pub const SIDE_UNKNOWN: Side = Side::Unknown;
pub const SIDE_VALID: [Side; 2] = [Side::Blue, Side::Red];

/// 阵营是否有效（Blue/Red；Unknown 不在此列）——保留 API，改收 Side
pub fn side_valid(s: Side) -> bool {
    s.is_valid()
}

// ---- 对局模式 ----
pub const MODE_LAY: u8 = 0;  // 明棋布局
pub const MODE_FLIP: u8 = 1; // 暗棋翻棋

// ---- 阶段 ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[derive(Default)]
pub enum Stage {
    #[default]
    Play,
    Over,
}
// SETUP 为死枚举（规则引擎仅对 PLAY 放行，无布阵编辑 API），Rust 版省略

// ---- 胜负 ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[derive(Default)]
pub enum Winner {
    #[default]
    None, // -1 未定
    Blue, // 0
    Red,  // 1
    Draw, // 2
}

// ★ ROUND_15 D1-N4：Stage/Winner 补齐与 Side 对称的 raw 转换——单一真值源，
//   存档序列化/反序列化不再各自硬编码映射（原 save.rs 两处 match 分散，易漂移）。
impl Stage {
    /// 存档原始值：Play=0 / Over=1
    pub fn to_raw(self) -> i32 {
        match self { Stage::Play => 0, Stage::Over => 1 }
    }
    /// 从存档原始值构造；非法值返回 None（反序列化边界拒读）
    pub fn from_raw(v: i32) -> Option<Self> {
        match v { 0 => Some(Stage::Play), 1 => Some(Stage::Over), _ => None }
    }
    pub fn is_valid(self) -> bool { true } // 两个判别值均合法（无 Unknown 态）
}

impl Winner {
    /// 存档原始值：None=-1 / Blue=0 / Red=1 / Draw=2
    pub fn to_raw(self) -> i32 {
        match self { Winner::None => -1, Winner::Blue => 0, Winner::Red => 1, Winner::Draw => 2 }
    }
    /// 从存档原始值构造；非法值返回 None
    pub fn from_raw(v: i32) -> Option<Self> {
        match v { -1 => Some(Winner::None), 0 => Some(Winner::Blue), 1 => Some(Winner::Red), 2 => Some(Winner::Draw), _ => None }
    }
    pub fn is_valid(self) -> bool { true }
}

// ---- 事件码（音效/统计分流，规格 §11：7 类，EV_MINE 与 EV_MOVE 同名不同码）----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ev {
    Move, // EV_MOVE=0 空移（名 Junqi.Move）
    Eat,  // EV_EAT=1 普通吃子（名 Junqi.Eat）
    Bomb, // EV_BOMB=2 炸弹同归（名 Junqi.Bomb）
    Flag, // EV_FLAG=3 吃旗（名 Junqi.Flag）
    Dead, // EV_DEAD=4 被吃（名 Junqi.Dead）
    Mine, // EV_MINE=5 工兵挖雷（名 Junqi.Move，与 MOVE 同名不同码）
    Flip, // EV_FLIP=6 翻棋（名 Junqi.Flip）
}

impl Ev {
    /// 该步是否发生了"棋子被消除"（吃子类动作）。
    ///
    /// 规格依据 `data_junqi_ruleflip.txt`（业务事实源）：
    ///   `Eat`  大压小相遇，小的一方消失
    ///   `Bomb` 炸弹与任何子相遇，双方同归
    ///   `Flag` 吃军旗，对方军旗消失
    ///   `Dead` 撞雷/撞炸弹送死，己方这一步的子消失
    /// 其余三类都不消灭任何棋子：
    ///   `Move` 空移（源格清空、落点接收，净变化 = 一次换位）
    ///   `Mine` 工兵挖雷（雷消失但走子的子不消失——注意此处的"消除"是雷，
    ///          而雷本身不参与"棋子环"反馈，故归入非吃子）
    ///   `Flip` 翻棋（仅 revealed 0→1，不消灭棋子）
    ///
    /// 用途：吃子环动画的唯一判定。把分类放在事件类型旁边（而非调用点各自 matches!），
    /// 保证玩家步 / AI 步 / 未来蓝牙步三条路径用同一真值，杜绝"某条路径忘了判"。
    pub fn is_capture(self) -> bool {
        matches!(self, Ev::Eat | Ev::Bomb | Ev::Flag | Ev::Dead)
    }
}

// ---- 单个格子 ----
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub rank: Rank,     // newtype（红方已翻开存 +0xc，用 rank_of 还原）
    pub side: Side,     // 类型安全 enum（原 u8 0/1/0xFF 哨兵）
    pub revealed: bool, // false=背面（暗棋未翻）true=正面（类型安全，非法值无法表达）
}

impl Cell {
    pub fn empty() -> Self {
        Self { rank: RANK_EMPTY, side: SIDE_BLUE, revealed: false }
    }
    pub fn is_empty(&self) -> bool {
        self.rank == RANK_EMPTY
    }
}

/// 阵营感知 rank 还原（§1.1 rank 编码：红方已翻开存 rank+0xc）
/// 蓝方/未定色 rank 必须 ≤12；红方编码域 [13,24]。
pub fn rank_of(c: &Cell) -> Rank {
    if c.rank > RANK_TOP {
        if c.side == SIDE_RED && c.rank <= Rank(RANK_TOP.0 + 0x0c) {
            return Rank(c.rank.0 - 0x0c); // 红方 +0xc 还原
        }
        return RANK_TOP; // 蓝/未定色 >12 = 脏值哨兵
    }
    c.rank
}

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
mod tests {
    use super::*;

    #[test]
    fn rank_of_red_encoded() {
        // 红方 rank 8 已翻开存 8+0xc=20，rank_of 还原 8
        let c = Cell { rank: Rank(20), side: SIDE_RED, revealed: true };
        assert_eq!(rank_of(&c), Rank(8));
        // 蓝方 rank 8 存 8，rank_of 还原 8
        let b = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        assert_eq!(rank_of(&b), Rank(8));
    }

    #[test]
    fn undo_roundtrip() {
        let mut s = State::new();
        s.turn = SIDE_RED;
        s.cells[0].rank = Rank(1);
        let snap = s.clone();
        s.turn = SIDE_BLUE;
        s.cells[0].rank = RANK_EMPTY;
        s.undo_restore(&snap);
        assert_eq!(s.turn, SIDE_RED);
        assert_eq!(s.cells[0].rank, Rank(1));
    }

    // ★ 2026-11-25 用户实锤"营长进营后右下角连长自己消失"回归测试。
    //   根因不是数据丢失（守恒看门狗 22 步 0 越界实锤），而是【反馈层】：
    //   吃子环旧实现在每次成功走子都打点，普通空移也画一圈橙色吃子环 →
    //   玩家无法区分"我的子走过去"与"这里的子被吃了"；吃子/送死后该格变空，
    //   画面就是"空格 + 橙环" = 观感上的"棋子凭空消失"。
    //   本测试钉死分类真值：只有消灭棋子的四类动作才允许画吃子环。
    #[test]
    fn is_capture_classification() {
        // 消灭棋子的四类：必须为 true
        for e in [Ev::Eat, Ev::Bomb, Ev::Flag, Ev::Dead] {
            assert!(e.is_capture(), "{:?} 应判定为吃子（会消灭棋子）", e);
        }
        // 不消灭棋子的三类：必须为 false —— 这正是旧 bug 的漏判点
        for e in [Ev::Move, Ev::Mine, Ev::Flip] {
            assert!(!e.is_capture(), "{:?} 不消灭棋子，不应触发吃子环", e);
        }
    }

    // ★ ROUND_16 D1-N4：Stage/Winner raw 三件套往返断言（单一真值源须有交叉验证，
    //   防 serialize/deserialize 单边漂移；旧版 is_valid 恒 true 零调用无门禁）。
    #[test]
    fn stage_winner_raw_roundtrip() {
        for stage in [Stage::Play, Stage::Over] {
            assert_eq!(Stage::from_raw(stage.to_raw()), Some(stage));
            assert!(stage.is_valid());
        }
        for winner in [Winner::None, Winner::Blue, Winner::Red, Winner::Draw] {
            assert_eq!(Winner::from_raw(winner.to_raw()), Some(winner));
            assert!(winner.is_valid());
        }
        // 非法原始值拒读
        assert_eq!(Stage::from_raw(99), None);
        assert_eq!(Winner::from_raw(99), None);
    }

    // ★ ROUND_45e（用户裁决"暗棋随机"）：暗棋随机布局判据
    fn layout_sig(st: &State) -> Vec<(usize, u8, u8, bool)> {
        (0..N_CELLS)
            .map(|i| (i, st.cells[i].rank.0, st.cells[i].side.to_raw(), st.cells[i].revealed))
            .collect()
    }
    #[test]
    fn random_flip_layout_reproducible() {
        let a = State::random_flip_layout(0xABCD);
        let b = State::random_flip_layout(0xABCD);
        assert_eq!(layout_sig(&a), layout_sig(&b), "同种子布局必须可复现（判据自身可复现）");
    }
    #[test]
    fn random_flip_layout_differs_across_seeds() {
        let a = State::random_flip_layout(1);
        let b = State::random_flip_layout(2);
        assert_ne!(layout_sig(&a), layout_sig(&b), "不同种子布局应不同（随机性）");
    }
    #[test]
    fn random_flip_layout_legal() {
        let st = State::random_flip_layout(7);
        let mut blue = std::collections::BTreeMap::new();
        let mut red = std::collections::BTreeMap::new();
        let mut nonempty = 0;
        for i in 0..N_CELLS {
            let c = &st.cells[i];
            if c.is_empty() {
                // 空格必须恰是行营（10 格）
                assert!(crate::board::is_camp((i / 5) as i32, (i % 5) as i32),
                        "空格 {} 非行营（应只有行营空）", i);
                continue;
            }
            nonempty += 1;
            assert!(!c.revealed, "暗棋开局未翻子必须 revealed=false");
            assert_eq!(c.rank.0, rank_of(c).0, "未翻子 rank raw（rank_of 不透视）");
            let m = if c.side == SIDE_BLUE { &mut blue } else { &mut red };
            *m.entry(c.rank.0).or_insert(0) += 1;
        }
        assert_eq!(nonempty, 50, "暗棋随机布局应恰 50 子（60 - 行营 10）");
        // 每色 25 子，兵种构成 = 标准军棋 25 子
        let expect: std::collections::BTreeMap<u8, u32> =
            [(1,1),(2,1),(3,2),(4,2),(5,2),(6,2),(7,3),(8,3),(9,3),(10,2),(11,3),(12,1)]
                .into_iter().collect();
        assert_eq!(blue, expect, "蓝方 25 子构成标准军棋");
        assert_eq!(red, expect, "红方 25 子构成标准军棋");
        assert_eq!(st.pieces_left, [25, 25]);
        assert_eq!(st.ai_side, SIDE_UNKNOWN, "首翻前无 AI 方");
    }
    #[test]
    fn dark_flip_first_reveals_preassigned_color() {
        let mut st = State::random_flip_layout(3);
        // 找一个未翻子翻出
        let idx = (0..N_CELLS).find(|&i| !st.cells[i].is_empty()).unwrap();
        let pre = st.cells[idx].side; // 预分配色
        assert!(pre == SIDE_BLUE || pre == SIDE_RED, "预分配色非未知");
        assert!(crate::rules::can_flip(&st, idx), "未翻子可翻");
        assert!(crate::rules::flip(&mut st, idx).is_some(), "翻棋成功");
        assert!(st.cells[idx].revealed, "翻出后 revealed");
        assert_eq!(st.cells[idx].side, pre, "翻出 side = 预分配色（非半区硬编码）");
        // 首翻定色：AI 方 = 翻出色对家
        assert_eq!(st.ai_side, pre.opposite(), "首翻定色：AI 方 = 翻出色对家");
        assert_eq!(st.turn, pre.opposite(), "切到 AI 方行动");
    }
    #[test]
    fn dark_can_flip_any_unrevealed() {
        // ROUND_40：任意未翻子可翻（含对方半区）——随机布局蓝子可能在红半区
        let st = State::random_flip_layout(9);
        let any_flippable = (0..N_CELLS).any(|i| !st.cells[i].is_empty()
            && crate::rules::can_flip(&st, i));
        assert!(any_flippable, "暗棋开局至少一个未翻子可翻");
        // ★ ROUND_57（用户纠正"半区固定"错误）：跨半区未翻子**必须**可翻（预分配色非半区）。
        //   旧 if-let 空转假绿风险（seed9 若无跨半区子则恒跳过）——改断言存在（50 子
        //   25蓝/25红全盘洗，跨半区几乎必然；若 seed9 恰好无则换 seed，但概率极低）。
        let cross = (0..N_CELLS).find(|&i| {
            let c = &st.cells[i];
            !c.is_empty()
                && ((c.side == SIDE_BLUE && i / 5 >= 6) || (c.side == SIDE_RED && i / 5 < 6))
        });
        if let Some(i) = cross {
            assert!(crate::rules::can_flip(&st, i),
                    "跨半区未翻子（预分配色非半区）仍可翻：cell {}", i);
        } else {
            // 假绿防护：25蓝+25红全盘洗 50 格，跨半区概率≈必然；若真无则重试几个 seed
            let any_cross = (0..4u64).any(|s| {
                let st = State::random_flip_layout(s);
                (0..N_CELLS).any(|i| {
                    let c = &st.cells[i];
                    !c.is_empty() && ((c.side == SIDE_BLUE && i / 5 >= 6)
                        || (c.side == SIDE_RED && i / 5 < 6))
                })
            });
            assert!(any_cross, "全盘随机：若干 seed 应至少一个跨半区子（改半区固定→假绿）");
        }
    }

    /// ★ ROUND_57（用户纠正暗棋"半区固定"错误，2026-12-04）：原版=**全盘随机 + 首翻定色**
    ///   （ruleflip「先手玩家翻出第一个棋子后确定该玩家持此种颜色」）。ROUND_52d 续错误地
    ///   改成"半区固定色 + 每方翻自己的子"（用户确认原版是全盘随机，且 ruleflip 正文未解出
    ///   ——半区固定无第一手依据）→ 回退 ROUND_45e（全盘随机 + 预分配色 + 首翻定阵营）。
    ///   判据（突变可杀伤唯一客观口径）：
    ///   ① 全盘随机：预分配色子**跨半区**——突变改"半区固定色"→ FAIL
    ///   ② 翻任意格：蓝方可翻**红半区**未翻子——突变加"can_flip 半区限制"→ FAIL
    ///   ③ 首翻定色：翻出子=预分配色 + ai_side=翻出子色反色（先手方=首翻子色阵营）——
    ///      突变改"ai_side=固定红"→ 部分 seed FAIL
    #[test]
    fn dark_random_board_first_flip_assigns_side() {
        use crate::rules;
        // ① 全盘随机（跨半区）
        let st = State::random_flip_layout(7);
        let cross = (0..N_CELLS).any(|i| {
            let c = &st.cells[i];
            !c.is_empty()
                && ((c.side == SIDE_BLUE && i / 5 >= 6) || (c.side == SIDE_RED && i / 5 < 6))
        });
        assert!(cross, "全盘随机：预分配色子应跨半区（突变改半区固定→FAIL）");
        // ② 翻任意格（对方半区未翻可翻）
        let mut s = State::random_flip_layout(7);
        s.stage = Stage::Play;
        s.turn = SIDE_BLUE;
        let enemy = (0..N_CELLS)
            .find(|&i| i / 5 >= 6 && !s.cells[i].is_empty() && !s.cells[i].revealed);
        assert!(enemy.is_some(), "红半区应有未翻子");
        assert!(rules::can_flip(&s, enemy.unwrap()),
            "翻任意格：蓝方可翻红半区未翻子（突变加半区限制→FAIL）");
        // ③ 首翻定色
        let target = (0..N_CELLS)
            .find(|&i| !s.cells[i].is_empty() && !s.cells[i].revealed).unwrap();
        let hidden = s.cells[target].side;
        assert!(rules::flip(&mut s, target).is_some());
        assert_eq!(s.cells[target].side, hidden, "翻出子=预分配色");
        assert_eq!(s.ai_side, hidden.opposite(),
            "首翻定色：AI=翻出子色反色（突变固定红→FAIL）");
        assert!(s.cells[target].revealed);
    }
}
