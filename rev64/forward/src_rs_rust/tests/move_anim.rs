//! ★ ROUND_51e 移动动画 SDD（`docs_rs/MOVE_ANIM_SDD.md`）验收判据回归。
//!
//! 2026-12-11：用户「要原版」→ 自绘走子滑行/光圈/涟漪渲染已删除；本文件只保留
//!   ① 路径判据（动画路径 ≡ 规则层认定的合法路径：工兵绕行 / 铁路多格 / 一步公路 / 不可走）。
use junqi_rs::state::{Cell, Rank, Side, State, MODE_LAY, SIDE_BLUE};
use junqi_rs::{board, rules};

fn blank() -> State {
    let mut st = State::new();
    st.mode = MODE_LAY;
    st.turn = SIDE_BLUE;
    st.stage = junqi_rs::state::Stage::Play;
    st.winner = junqi_rs::state::Winner::None;
    st.cfg = [1, 1, 1, 1, 1];
    for c in st.cells.iter_mut() {
        *c = Cell { rank: Rank(0), side: SIDE_BLUE, revealed: true };
    }
    st
}

fn put(st: &mut State, idx: usize, rank: u8, side: Side) {
    st.cells[idx] = Cell { rank: Rank(rank), side, revealed: true };
}

/// ① 一步公路：路径长度 = 2
#[test]
fn move_path_road_step_is_two_cells() {
    let mut st = blank();
    put(&mut st, 30, 8, SIDE_BLUE); // (6,0) 蓝排长
    let p = rules::move_path(&st, 30, 31).expect("一步公路应有路径");
    assert_eq!(p, vec![30, 31], "一步公路路径 = [from, to]");
}

/// ① 铁路多格：路径长度 = 格数差 + 1（逐格推进，不是"一下飞过去"）
#[test]
fn move_path_rail_slide_visits_every_cell() {
    let mut st = blank();
    put(&mut st, 30, 8, SIDE_BLUE); // (6,0) 蓝排长
    // row6 是横向铁路 → (6,0)→(6,4) 应逐格经过
    let p = rules::move_path(&st, 30, 34).expect("row6 铁路滑行应有路径");
    assert_eq!(p, vec![30, 31, 32, 33, 34], "铁路滑行路径必须逐格经过");
}

/// ① 工兵绕行：路径**非直线**，且每一步都是真实铁路边（SDD M1 的核心诉求）
#[test]
fn move_path_engineer_follows_rail_not_straight_line() {
    let mut st = blank();
    put(&mut st, 30, 9, SIDE_BLUE); // (6,0) 蓝工兵
    // (6,0)→(10,4)：合法绕行 = 沿 col0 下行到 row10，再沿 row10 横行到 col4
    let p = rules::move_path(&st, 30, 54).expect("工兵铁路绕行应有路径");
    assert!(p.len() > 2, "工兵绕行路径应含多格（实际 {:?}）", p);
    assert_eq!(p[0], 30);
    assert_eq!(*p.last().unwrap(), 54);
    // 每一步必须是真实铁路边（横边或竖边），否则就是"斜穿棋盘"
    for w in p.windows(2) {
        let (r0, c0) = (board::cell_row(w[0]) as i32, board::cell_col(w[0]) as i32);
        let (r1, c1) = (board::cell_row(w[1]) as i32, board::cell_col(w[1]) as i32);
        let h_edge = r0 == r1 && board::rail_edge_h(r0, c0.min(c1));
        let v_edge = c0 == c1 && board::rail_edge_v(r0.min(r1), c0);
        assert!(h_edge || v_edge, "工兵路径步 {:?}→{:?} 不是铁路边", w[0], w[1]);
    }
    // 与直线不同：直线会是 (6,0)→(10,4) 的对角线，绕行路径必须经过 col0 的下方格
    assert!(p.contains(&35) && p.contains(&50), "绕行应先沿 col0 下行（经过 35/50），实际 {:?}", p);
}

/// ① 不可走：无路径（SDD INV-5 的前提）
#[test]
fn move_path_none_when_not_reachable() {
    let mut st = blank();
    put(&mut st, 30, 8, SIDE_BLUE);
    // (8,3)=43：既不同行也不同列，且**不是铁路格**（row8 非横向铁路 / col3 非纵向铁路）
    // → 非工兵不可达、工兵也不可达（工兵滑行终点须为铁路格）→ 无路径。
    assert!(rules::move_path(&st, 30, 43).is_none(), "非同排同列且非铁路格 → 无路径");
    // ★ 顺带固化"行营斜线"语义：(6,0)→(7,1) 是**合法一步**（行营斜线进营），
    //   旧直觉会误判为"斜穿不可走"（本测试初版就踩了这个坑）。
    assert_eq!(
        rules::move_path(&st, 30, 36).as_deref(),
        Some(&[30usize, 36][..]),
        "行营斜线一步合法（is_road_step 含行营斜线）"
    );
}







// ══════════ ROUND_51e SDD 审计补齐（原先"判据写了但没做"的三条）══════════





// ══════════ ROUND_52d UI §5.4-5 铁路沿线插值（非直线 lerp）══════════
//
// UI_AUTONOMOUS_DESIGN §5.4-5："走子动效按铁路线分段插值，非直线 lerp"。
// MOVE_ANIM_SDD M1（路径化 + path_point 弧长折线插值）已实现——但 §5.4-5 原文判据
// "连续帧位置沿列/行单调"是**弱判据**（直线也满足单调），不具区分性。
// 本判据直接锚定"非直线 lerp"：拐弯路径（工兵沿铁路 L 形）的插值点必须**显著偏离**
// from→to 直线，而直线路径（普通子沿铁路）必须恒在直线上（对照）。




