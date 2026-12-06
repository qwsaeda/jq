//! state::types — 基础类型域（从 state/mod.rs 拆出，ROUND_重构）。
//! Rank/Side/Stage/Winner/Ev/Cell + side_valid/rank_of + 各类型的 Raw 值常量。
//! 独立性强（纯数据 + 校验），pub 导出供 State 域 + 全模块跨域访问。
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
