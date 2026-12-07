#![allow(unused_imports, dead_code)]
//! rprobe — 规则行为回归（依据 = 原版规则文本 rulelay/ruleflip + SPEC_HUMAN_PLAY）
//!
//! ★ 正向开发口径：规则判定的依据只认【业务规格】（原版游戏内规则文本 rulelay/ruleflip
//! 与本项目 SPEC_HUMAN_PLAY），不认逆向产物（反汇编地址 / 兄弟实现行号）。
//! 每 case = 构造布局（probe_put）+ 判定（can_move/try_move/flip/stalemate）+ 规格断言。
//!
//! 覆盖 23 个 `#[test]` + `tests/rule_probe_bridge.rs` 的 11 case（A2/D2/E3-E9/F3/G1）
//!   = 34 case 全覆盖（引用时须两处合并计数）。

use crate::board::cell_index;
use crate::state::{Cell, Ev, State, Stage, Winner, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Rank};
use crate::rules;
use crate::state::Side;

// 棋盘行号常量（蓝底线 row0 / 中线 row5 / 红底线 row11）
const R_BLUE_BOT: usize = 0; // 蓝底线 row0
const R_MID: usize = 5;      // 中线 row5
const R_RED_TOP: usize = 11; // 红底线 row11

fn probe_put(st: &mut State, row: usize, col: usize, rank: u8, side: Side, rev: bool) {
    st.cells[cell_index(row, col)] = Cell { rank: Rank(rank), side, revealed: rev };
}

fn probe_red_rank(rank: u8) -> u8 {
    rank + 0x0c
}

fn probe_clear(st: &mut State) {
    for c in st.cells.iter_mut() {
        *c = Cell::empty();
    }
    st.turn = SIDE_BLUE;
    st.stage = Stage::Play;
    st.winner = Winner::None;
}

#[cfg(test)]
mod tests;
