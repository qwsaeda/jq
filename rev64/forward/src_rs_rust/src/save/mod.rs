//! save — 存档域校验（§8）+ 复盘重建（§7）
//!
//! 规格 §8：全量快照序列化 + 读后校验（原子语义：校验全通过才覆盖调用方状态）。
//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）+ 前 k 步逐条重放，确定性。
//!
//! 本模块纯逻辑层：域校验 / 复盘重建 / 容量截断。文件 I/O（one.sjq/one.sjg 磁盘
//! 读写 + 原子写 tmp+rename）属 jni/磁盘边界，留后续 NDK 阶段接 std::fs，此处只
//! 实现"校验 + 重建"纯函数（规格 §8 域校验 + §7 重放契约）。

use crate::state::{
    RANK_EMPTY, RANK_TOP, Rank, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, State,
};

// ★ 重构（拆 Replay/序列化域）：replay.rs（Replay 复盘）+ serialize.rs（State 序列化）。
mod layouts;
mod replay;
mod serialize;
pub use layouts::LayoutStore; // pub API（布局存档库）
pub use replay::Replay; // pub API（复盘）
pub use serialize::{deserialize_state, serialize_state}; // pub API（存档）
// ★ 2026-12-07：cargo fix 删顶层 use 后 save/tests.rs（use crate::save::*）
//   失去 Cell/Side。测试目标专用 import 恢复。
#[cfg(test)]
pub(crate) use crate::state::{Cell, Side};

/// 复盘容量（对齐 C N_REPLAY=512：和棋前 1000 步，512 条够复盘）
pub const N_REPLAY: usize = 512;

/// 复盘记录器（规格 §7：走子记录 + 回放重建）
///
/// 基底用 60 格 cells 快照（非 30 字节布局）：精确还原 rank/side/revealed。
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

// ============================================================================
// ★ F4 存档全量序列化 / 反序列化（SPEC §8：全字段快照 + 分层校验 + 原子语义）
// ============================================================================

pub(crate) const SAVE_MAGIC: &str = "JQRS2"; // ★ ROUND_40：头部新增 ai_side(16)，旧格式 JQRS1 拒读

/// 全量序列化 State → 文本（60 格 + turn/stage/winner/计数/mode/cfg）。
/// 格式：magic|turn|stage|winner|mse|tm|mc0|mc1|pl0|pl1|mode|cfg0..4|60×(rank,side,revealed)
#[cfg(test)]
mod tests;
