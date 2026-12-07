#![allow(unused_imports, dead_code)]
//! evtest — 事件副作用真值回归（移植 C evverify.c run_case 核心 case）
//!
//! 把 C 正向的"事件契约对齐"证据（evverify 174 断言核心）搬进 Rust：
//! 走子/吃子/扛旗/挖雷 → 事件码 + stage + winner 真值断言，对齐 C 行为基准。

use crate::state::{Cell, Ev, State, Stage, Winner, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Rank, MODE_LAY};
use crate::rules;

/// C mk_flag 夹具：cell53 蓝 rank2 + cell58 红旗（rank12+0xc=24）
fn mk_flag() -> State {
    let mut st = State::new();
    st.mode = MODE_LAY; // 扛旗规则夹具是明棋语义，显式声明（不依赖 State 默认 mode）
    st.turn = SIDE_BLUE;
    st.stage = Stage::Play;
    st.winner = Winner::None;
    st.cells[53] = Cell { rank: Rank(2), side: SIDE_BLUE, revealed: true };
    st.cells[58] = Cell { rank: Rank(24), side: SIDE_RED, revealed: true }; // 红旗编码
    st
}

/// C mk_mine 夹具：cell49 蓝工兵 rank9 + cell54 红雷（11+0xc=23）+ cell59 红 rank3
fn mk_mine() -> State {
    let mut st = State::new();
    st.turn = SIDE_BLUE;
    st.stage = Stage::Play;
    st.winner = Winner::None;
    st.cells[49] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: true };
    st.cells[54] = Cell { rank: Rank(23), side: SIDE_RED, revealed: true }; // 雷编码
    st.cells[59] = Cell { rank: Rank(15), side: SIDE_RED, revealed: true };
    st
}

#[cfg(test)]
mod tests;
