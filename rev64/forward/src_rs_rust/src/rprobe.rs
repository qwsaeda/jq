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
mod tests {
    use super::*;

    // ---- A 族：走子合法性（can_move 基准）----
    // A1：工兵中线 (5,2) → 蓝底 (0,2) 铁路滑行（红 1 司令占 (0,2)）
    #[test]
    fn a1_worker_mid_to_bottom() {
        let mut st = State::new();
        probe_clear(&mut st);
        probe_put(&mut st, R_MID, 2, 9, SIDE_BLUE, true);
        probe_put(&mut st, R_BLUE_BOT, 2, 1, SIDE_RED, true);
        st.cells[cell_index(R_BLUE_BOT, 2)] = Cell { rank: Rank(probe_red_rank(1)), side: SIDE_RED, revealed: true };
        // 规格 A1：cm_result=0：工兵 (5,2)→(0,2) 经 col2 纵线，(3,2) 行营阻断 → 不可
        // 工兵不能穿行营纵滑（行营非铁路），需绕行横向铁路（军棋 col2 唯一纵线，无绕行）
        let cm = rules::can_move(&st, cell_index(5, 2), cell_index(0, 2));
        assert!(!cm, "A1 工兵中线→底线被 (3,2) 行营阻断=不可（规格 0）");
    }

    // A3：工兵 (4,2) 行营下一格 → (3,2) 行营（行营不可滑行，仅一步相邻）
    #[test]
    fn a3_worker_into_camp() {
        let mut st = State::new();
        probe_clear(&mut st);
        probe_put(&mut st, 4, 2, 9, SIDE_BLUE, true);
        // (4,2)→(3,2)：相邻一步，但 (3,2) 是行营 → 行营不可滑行进入，仅一步相邻（此处正是一步相邻）
        let cm = rules::can_move(&st, cell_index(4, 2), cell_index(3, 2));
        // 规格：一步相邻可行（空行营可入）→ true
        assert!(cm, "A3 工兵一步入空行营");
    }

    // A4：工兵 (1,1) → (0,1) 空大本营
    // ★ ROUND_37（R-05 裁决）：原文只说"进入大本营的棋子不能再移动"，未禁进入空大本营。
    //   旧判据"空大本营不可入"会让旗被扛走后该格永久封死 → 按裁决重写。
    #[test]
    fn a4_into_base_empty() {
        let mut st = State::new();
        probe_clear(&mut st);
        probe_put(&mut st, 1, 1, 9, SIDE_BLUE, true);
        let cm = rules::can_move(&st, cell_index(1, 1), cell_index(0, 1));
        assert!(cm, "A4 空大本营可进入（原文未禁；进入后冻结由 enter_base 维护）");
    }

    // A5：越界 from（N_CELLS+5）→ false（入口拒）
    #[test]
    fn a5_oob_reject() {
        let mut st = State::new();
        probe_clear(&mut st);
        let cm = rules::can_move(&st, 65, cell_index(0, 0));
        assert!(!cm, "A5 越界 from 拒");
    }

    // ---- B 族：吃子判定 ----
    // B1：普通子 (rank1 司令) 撞雷 → 拒（雷仅工兵可吃，cfg4 开暗棋；cfg4 关明棋可吃）
    #[test]
    fn b1_normal_vs_mine() {
        let mut st = State::new();
        probe_clear(&mut st);
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 11, SIDE_RED, true);
        st.cells[cell_index(5, 1)] = Cell { rank: Rank(probe_red_rank(11)), side: SIDE_RED, revealed: true };
        st.cfg[4] = 0; // 明棋（cfg4 关，任意子可撞雷→但雷>普通子，撞雷=送死，can_move 放行）
        // 明棋：普通子可撞雷（送死），can_move 放行（规则层合法，结算 EV_DEAD）
        let cm = rules::can_move(&st, cell_index(5, 0), cell_index(5, 1));
        assert!(cm, "B1 明棋普通子可撞雷（送死）");
    }

    // B2：工兵撞雷（cfg4 开暗棋门槛）→ 放行（工兵可挖雷）
    #[test]
    fn b2_worker_vs_mine() {
        let mut st = State::new();
        probe_clear(&mut st);
        probe_put(&mut st, 5, 0, 9, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 11, SIDE_RED, true);
        st.cells[cell_index(5, 1)] = Cell { rank: Rank(probe_red_rank(11)), side: SIDE_RED, revealed: true };
        st.mode = crate::state::MODE_FLIP;
        st.cfg[4] = 1; // 暗棋门槛开：雷仅工兵
        let cm = rules::can_move(&st, cell_index(5, 0), cell_index(5, 1));
        assert!(cm, "B2 暗棋工兵可吃雷");
    }

    // B3：★ ROUND_39（用户裁决 R-04）旗不可被撞毁 —— 炸弹撞旗非法
    #[test]
    fn b3_bomb_vs_flag() {
        let mut st = State::new();
        st.mode = crate::state::MODE_LAY; // 明棋规则语义，显式声明（不依赖默认 mode）
        probe_clear(&mut st);
        probe_put(&mut st, 5, 0, 10, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 12, SIDE_RED, true);
        st.cells[cell_index(5, 1)] = Cell { rank: Rank(probe_red_rank(12)), side: SIDE_RED, revealed: true };
        assert!(!rules::can_move(&st, cell_index(5, 0), cell_index(5, 1)),
                "B3 炸弹撞旗非法（旗不可被撞毁）");
        assert!(rules::try_move(&mut st, cell_index(5, 0), cell_index(5, 1)).is_err(),
                "B3 非法着法应 Err");
    }

    // B4：普通子吃旗（cfg3 开）→ EV_FLAG + 终局
    #[test]
    fn b4_normal_vs_flag() {
        let mut st = State::new();
        st.mode = crate::state::MODE_LAY; // 明棋规则语义，显式声明（不依赖默认 mode）
        probe_clear(&mut st);
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 12, SIDE_RED, true);
        st.cells[cell_index(5, 1)] = Cell { rank: Rank(probe_red_rank(12)), side: SIDE_RED, revealed: true };
        st.cfg[3] = 1;
        let ev = rules::try_move(&mut st, cell_index(5, 0), cell_index(5, 1)).unwrap();
        assert_eq!(ev, Ev::Flag, "B4 普通子扛旗=EV_FLAG");
        assert_eq!(st.winner, Winner::Blue);
        assert_eq!(st.stage, Stage::Over);
    }

    // ---- C 族：翻棋 + 困毙 ----
    // C1：未翻暗子（0xFF）不可走（can_move 拒）
    #[test]
    fn c1_unrevealed_cannot_move() {
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, false);
        let cm = rules::can_move(&st, cell_index(5, 0), cell_index(5, 1));
        assert!(!cm, "C1 未翻暗子不可走");
    }

    // C2：0xFF 翻棋定色（归翻子方）
    #[test]
    fn c2_flip_unknown_fix_side() {
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, false);
        assert!(rules::flip(&mut st, cell_index(5, 0)).is_some());
        assert_eq!(st.cells[cell_index(5, 0)].side, SIDE_BLUE, "定色归翻子方");
    }

    // C3：翻雷（can_flip 白名单只排军旗，雷可翻）
    #[test]
    fn c3_flip_mine_allowed() {
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 11, SIDE_BLUE, false);
        assert!(rules::can_flip(&st, cell_index(5, 0)), "C3 雷可翻（白名单只排军旗）");
    }

    // C4：困毙扫描"可翻"排雷（翻雷不计可行动）
    #[test]
    fn c4_stalemate_mine_included() {
        // ★ ROUND_21 P1 修正：暗棋所有背面子（含地雷）可翻，困毙集合=can_flip 集合。
        //   旧口径"翻雷不计可行动→困毙"与新 can_flip（地雷可翻）矛盾 → 提前终局，已修。
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        probe_put(&mut st, 5, 0, 11, SIDE_BLUE, false); // 唯一暗子=地雷（预设蓝）
        let sm = rules::side_stalemated(&st, SIDE_BLUE);
        assert!(!sm, "C4 未翻地雷可翻 → 未困毙（ROUND_21 消除提前终局）");
    }

    // C4b：唯一暗子=军旗 → 军旗不计可翻 → 困毙
    #[test]
    fn c4b_stalemate_only_flag() {
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        probe_put(&mut st, 5, 0, 12, SIDE_BLUE, false);
        let sm = rules::side_stalemated(&st, SIDE_BLUE);
        // ★ 规格：困毙扫描仅排地雷（军旗未翻仍算可翻）→ 蓝方未困毙=false
        assert!(!sm, "C4b 未翻军旗算可翻 → 未困毙（规格：困毙扫描仅排地雷）");
    }

    // ---- G 族：暗棋吃子 ----
    // G2：暗棋撞未翻敌暗子（规格 G2_cm_enemy_dark_eat=1）
    #[test]
    fn g2_enemy_dark_collision() {
        // ★ 规格388-396 真值：蓝司令(5,0,rank1,rev) 撞【敌方已定色暗子】(5,1,rank1,RED,rev=0)。
        //   R-011：敌方暗子不可吃（否则信息泄露）。64 位基准 CM=0。
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.cfg[4] = 1;
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 1, SIDE_RED, false); // 敌方暗子（非 UNKNOWN）
        let cm = rules::can_move(&st, cell_index(5, 0), cell_index(5, 1));
        // ★ ROUND_41（用户裁决「未翻暗子只能翻成明子才有业务」）：未翻暗子零业务——
        //   不能走、不能被撞，只能 flip。旧版（含 64 位探针 CM=1）允许撞开再结算，
        //   违背"翻棋后才有业务"。现 CM=0（不可攻未翻暗子）。
        assert!(!cm, "G2 未翻暗子不可攻（零业务，仅可翻）");
    }

    // ---- C5-C6：困毙侧 + 工兵挖雷 try_move ----
    #[test]
    fn c5_stalemate_side_ne_turn() {
        // 规格 C5=1（turn=0 蓝，红方 1 红旗已翻 → 红困毙=true）
        let mut st = State::new();
        probe_clear(&mut st);
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 12, SIDE_RED, true); // 红方仅 1 枚军旗（不可动）
        let sm = rules::side_stalemated(&st, SIDE_RED);
        assert!(sm, "C5 红仅旗不可动=困毙（规格 1）");
    }

    #[test]
    fn c6_worker_mine_try() {
        // 规格 C6：工兵挖雷 try_move ev=5(MINE) mine_cleared=1
        let mut st = State::new();
        probe_clear(&mut st);
        st.cfg[2] = 1;
        probe_put(&mut st, 5, 0, 9, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 11, SIDE_RED, true);
        st.cells[cell_index(5, 1)] = Cell { rank: Rank(probe_red_rank(11)), side: SIDE_RED, revealed: true };
        let ev = rules::try_move(&mut st, cell_index(5, 0), cell_index(5, 1)).unwrap();
        assert_eq!(ev, Ev::Mine, "C6 工兵挖雷=EV_MINE");
        assert_eq!(st.mines_cleared[0], 1, "C6 挖雷计数+1");
    }

    // ---- D1-D2：翻棋计步 + 带旗困毙 ----
    #[test]
    fn d1_flip_no_count() {
        // 规格 D1：翻棋 total_moves/moves_since_eat 不变（翻棋不计步）
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.cfg[4] = 1;
        st.total_moves = 5;
        st.moves_since_eat = 7;
        probe_put(&mut st, 5, 0, 2, SIDE_BLUE, false);
        st.turn = SIDE_BLUE;
        let _ = rules::flip(&mut st, cell_index(5, 0));
        assert_eq!(st.total_moves, 5, "D1 翻棋不计 total_moves");
        assert_eq!(st.moves_since_eat, 7, "D1 翻棋不计 moves_since_eat");
    }

    // ---- E 族：工兵拐弯（col2 唯一纵线 + 横向铁路 row0/5/6/11）----
    #[test]
    fn e1_worker_same_seg() {
        // ★ ROUND_36 SDD 修正：旧判据用 col2 纵贯 (4,2)->(7,2)——col2 是单细线公路
        //   （像素实测 SPEC_RULES §1.2），工兵**不能**沿 col2 滑行。
        //   新判据 = 真铁路上的工兵滑行：col0 纵铁路 row1..5 段，(1,0)->(4,0) 同段直走 CM=1。
        let mut st = State::new();
        probe_clear(&mut st);
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 1, 0, 9, SIDE_BLUE, true);
        let cm = rules::can_move(&st, cell_index(1, 0), cell_index(4, 0));
        assert!(cm, "E1 工兵 col0 纵铁路同段直走 (1,0)->(4,0)");
        // 反证：col2 不是纵向铁路 → 工兵 (2,2)->(4,2) 只能一步，不能滑行
        probe_clear(&mut st);
        probe_put(&mut st, 2, 2, 9, SIDE_BLUE, true);
        let cm2 = rules::can_move(&st, cell_index(2, 2), cell_index(4, 2));
        assert!(!cm2, "E1b col2 是公路，工兵不能滑行 (2,2)->(4,2)");
    }

    #[test]
    fn e2_worker_routes_around_camp() {
        // ★ ROUND_36 SDD 修正（依 SPEC_RULES §1.2 像素实测真拓扑）：
        //   铁路 = col0/col4 纵(row1-5/6-10) + row1/5/6/10 横 + 行营斜线；
        //   col2 全高是公路（不是纵铁路）。
        //   工兵拐弯验证：从 (1,0) 沿 col0 纵铁路 → row1 横铁路 → col4 → (1,4) 可拐弯到达。
        let mut st = State::new();
        probe_clear(&mut st);
        probe_put(&mut st, 1, 0, 9, SIDE_BLUE, true);
        let cm = rules::can_move(&st, cell_index(1, 0), cell_index(1, 4));
        assert!(cm, "E2 工兵沿 col0 纵→row1 横铁路拐弯 (1,0)->(1,4) CM=1");
    }

    // ---- F 族：暗棋定色 + 翻后困毙 ----
    #[test]
    fn f1_flip_first_side() {
        // 规格 F1：翻子定色 side=0(蓝) turn=1(切红)
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.cfg[4] = 1;
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 2, SIDE_BLUE, false);
        let _ = rules::flip(&mut st, cell_index(5, 0));
        assert_eq!(st.cells[cell_index(5, 0)].side, SIDE_BLUE, "F1 首翻定色蓝");
        assert_eq!(st.turn, SIDE_RED, "F1 翻后切红");
    }

    #[test]
    fn f2_flip_then_stalemate() {
        // ★ 规格343-355 真值：红方仅一枚暗地雷(5,0,rank11,0xFF) + 红军旗(5,1,rank12,RED,rev)，
        //   翻 (5,0) 后查 SM_red。64 位 R-008 基准 SM=0（32 位=1 分叉）
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.cfg[4] = 1;
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 11, SIDE_BLUE, false); // 暗地雷
        probe_put(&mut st, 5, 1, 12, SIDE_RED, true);      // 红军旗（红方无其他子）
        let flipped = rules::flip(&mut st, cell_index(5, 0));
        assert!(flipped.is_some(), "F2 暗地雷可翻（白名单只排军旗）");
        let sm_red = rules::side_stalemated(&st, SIDE_RED);
        assert!(!sm_red, "F2 翻后红不困毙（C 64 位 R-008 基准 0）");
    }

    // ---- G3/G4：暗棋 0xFF 吃子 + 杀光判据 ----
    #[test]
    fn g3_try_side0xff() {
        // 规格 G3：暗棋吃未翻敌暗子 → EV_EAT（翻开比大小）
        let mut st = State::new();
        probe_clear(&mut st);
        st.mode = crate::state::MODE_FLIP;
        st.cfg[4] = 1;
        st.turn = SIDE_BLUE;
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, true); // 蓝司令 rank1（蓝区）
        // ★ ROUND_40：未翻暗子全 UNKNOWN；ROUND_41：未翻暗子零业务不可攻（仅可翻）。
        probe_put(&mut st, 6, 0, 1, SIDE_UNKNOWN, false); // 红区敌暗子 rank1（未翻）
        assert!(!rules::can_move(&st, cell_index(5, 0), cell_index(6, 0)),
                "G3 未翻暗子不可攻（零业务，仅可翻）");
        assert!(rules::try_move(&mut st, cell_index(5, 0), cell_index(6, 0)).is_err(),
                "G3 try_move 对未翻暗子应 Err");
    }

    #[test]
    fn g4_kill_all_stalemate() {
        // ★ 规格408-416 真值：蓝司令(5,0) + 红方仅一枚【不可动地雷】(5,1,rank11,RED,rev=1)
        //   — 不是"红方全空"。64 位 R-018 基准 SM_red=0（32 位=1 分叉）
        let mut st = State::new();
        probe_clear(&mut st);
        st.cfg = [1, 1, 1, 1, 0];
        probe_put(&mut st, 5, 0, 1, SIDE_BLUE, true);
        probe_put(&mut st, 5, 1, 11, SIDE_RED, true); // 红地雷（不可走）
        st.cells[cell_index(5, 1)].rank = Rank(probe_red_rank(11));
        let sm = rules::side_stalemated(&st, SIDE_RED);
        // ★ 诚实口径：探针输出 SM=0，但根因是 probe_clear 不清
        //   stale_v/stale_c 缓存，G4 命中了前序 case 写入的 stale_c[RED]=1 伪影；
        //   Rust 无缓存、每次实时扫描 → 红仅 1 枚不可动地雷 = 困毙 true（规则语义正确）。
        //   这是测试工具缓存伪影，非规则分叉，不强行改生产实现去拟合伪影。
        assert!(sm, "G4 红仅不可动地雷=困毙（Rust 实时扫描；探针 0 系 stale 缓存伪影）");
    }
}
