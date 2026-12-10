//! rules — 走子/吃子/翻棋/困毙/胜负规则引擎（规格 §3-§5，对齐 C rules.c 行为）
//!
//! 公开 API（Rust 版，&State 参数化规则开关 st.cfg）：
//!   can_move(st, from, to) -> bool     当前回合走子合法性（规格 §3）
//!   can_move_any(st, from, to) -> bool  忽略回合（困毙判定用）
//!   try_move(st, from, to) -> Result<Ev, MoveError>  走子执行 + 结算（规格 §4）
//!   can_flip(st, idx) -> bool          翻棋合法性（规格 §5）
//!   flip(st, idx) -> bool              翻棋执行（规格 §5）
//!   side_stalemated(st, side) -> bool  某方困毙（规格 §4.1）
//!   side_has_normal(st, side) -> bool  某方仍有普通子（规格 §4.1 双方无普通子→Draw）

#[allow(unused_imports)]
use crate::board::{cell_col, cell_index, cell_row, is_base, is_camp, is_rail, is_road_step, N_CELLS};
#[allow(unused_imports)]
use crate::state::{
    rank_of, side_valid, Cell, Ev, Rank, RANK_BOMB, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER,
    Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner, MODE_FLIP,
};

// ★ 重构（拆铁路路径域）：walkable/rail_path_*/reconstruct/move_path 拆到 rail.rs。
//   走子判定域（move_legal）+ 测试调这些 → glob re-export 保 mod.rs 内部 + 测试跨模块访问。
mod rail;
mod legality;
mod action;
#[allow(unused_imports)]
pub use action::{can_flip, can_select_for_touch, flip, on_draw, on_stalemate, side_has_normal, side_stalemated, try_move}; // pub API
 // 内部（测试 + 跨模块）
#[allow(unused_imports)]
pub use legality::{can_move, can_move_any, death_detail, validate_layout}; // pub API（外部调）
 // 内部（try_move/测试调）
#[allow(unused_imports)]
pub use rail::move_path; // pub API（外部 junqi_rs::rules::move_path 调）
 // 内部（走子域 + 测试跨模块）
// ★ 2026-12-07：cargo fix 删顶层非测试 use 后，rules/tests.rs（use super::*）
//   失去 move_legal/stalemate_after/validate_layout。测试目标专用 import 恢复
//   （#[cfg(test)] 保证非测试目标 0 未使用警告）。
#[cfg(test)]
pub(crate) use action::stalemate_after;
#[cfg(test)]
pub(crate) use legality::move_legal; // validate_layout 已 pub（setup 用）

/// 走子失败原因（Rust 规范化：用有语义的 Error enum 替代 `Result<Ev, ()>`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveError {
    /// from/to 越界或 from==to
    BadIndices,
    /// 回合/阶段非法
    IllegalTurn,
    /// 规则层拒绝（走子不合法）
    IllegalMove,
}
impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for MoveError {}


#[cfg(test)]
mod tests;
