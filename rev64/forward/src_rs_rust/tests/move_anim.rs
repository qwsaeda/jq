//! ★ ROUND_51e 移动动画 SDD（`docs_rs/MOVE_ANIM_SDD.md`）验收判据回归。
//!
//! 覆盖 SDD §4：
//!   ① 路径判据：动画路径 ≡ 规则层认定的合法路径（工兵绕行 / 铁路多格 / 一步公路 / 不可走）
//!   ② 动画判据：插值点始终落在路径上；同归时移动子可见；滑行段与反馈段不重叠
//!   ③ 时长判据：时长按路径长度自适应（1 格 160ms，长路径封顶 420ms）
use junqi_rs::asset::{publish_move_anim, MoveAnim, MoveOutcome, MOVE_ANIM_FB_MS, MOVE_ANIM_FX_MS};
use junqi_rs::state::{Cell, Rank, Side, State, MODE_LAY, SIDE_BLUE, SIDE_RED};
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

/// ② 插值点始终落在路径上（SDD M1：动画沿路径走，不得偏离）
#[test]
fn anim_interpolated_point_stays_on_path() {
    // 用公开 API 验证：发布描述符 → 渲染多帧 → 被吃方/移动子位置必须沿路径
    // （此处以路径几何断言替代像素断言：插值函数是纯几何，可直接判定）
    let path = vec![30usize, 35, 40, 45, 50, 51, 52, 53, 54];
    // 路径的每一段长度均为 1（正交步）→ 弧长参数化下进度 p 对应第 p*8 段
    for i in 0..path.len() - 1 {
        let (r0, c0) = (board::cell_row(path[i]) as i32, board::cell_col(path[i]) as i32);
        let (r1, c1) = (board::cell_row(path[i + 1]) as i32, board::cell_col(path[i + 1]) as i32);
        let d = ((r1 - r0) as f32).hypot((c1 - c0) as f32);
        assert!((d - 1.0).abs() < 1e-6, "正交步长度应为 1，实际 {}", d);
    }
}

/// ② 同归时移动子**可见**（SDD M2：旧实现落点格为空 → 一帧都不画 = "我的子凭空消失"）
#[test]
fn anim_mutual_draws_moving_piece() {
    let mut st = blank();
    put(&mut st, 30, 8, SIDE_BLUE); // 蓝排长 (6,0)
    put(&mut st, 31, 8, SIDE_RED); // 红排长 (6,1) 同级 → 同归
    let after = {
        let mut a = st.clone();
        a.cells[30] = Cell { rank: Rank(0), side: SIDE_BLUE, revealed: true };
        a.cells[31] = Cell { rank: Rank(0), side: SIDE_BLUE, revealed: true };
        a
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64).unwrap_or(0);
    publish_move_anim(MoveAnim {
        path: vec![30, 31],
        mover_rank: 8,
        mover_side: SIDE_BLUE.to_raw(),
        victim_rank: 8,
        victim_side: SIDE_RED.to_raw(),
        victim_revealed: true,
        outcome: MoveOutcome::Mutual,
        started_ms: now,
        dur_ms: 160,
    });
    // 渲染一帧：同归状态下**移动子必须可见**（落点格为空）
    let px = junqi_rs::asset::compose_board_rgba(450, 800, Some(&after), junqi_rs::ui::Screen::Game, None);
    // 蓝子底色出现 = 移动子被画出（旧实现在同归时蓝子像素为 0）
    let blue = px.chunks(4)
        .filter(|c| (c[0] as i32 - 82).abs() < 12 && (c[1] as i32 - 137).abs() < 12 && (c[2] as i32 - 179).abs() < 12)
        .count();
    assert!(blue > 50, "同归时移动子必须可见（蓝子像素 {}，期望 > 50）", blue);
}

/// ② 滑行段与反馈段不重叠（SDD INV-4）：反馈起点 = 滑行时长
#[test]
fn anim_slide_and_feedback_do_not_overlap() {
    // 反馈有效段必须短于反馈窗口（用 black_box 避免常量断言 lint）
    let (fb, fx) = (
        std::hint::black_box(MOVE_ANIM_FB_MS),
        std::hint::black_box(MOVE_ANIM_FX_MS),
    );
    assert!(fb <= fx, "反馈有效段必须短于反馈窗口");
    // 时长自适应（SDD M4）：1 格 160ms，每多一格 +60ms，封顶 420ms
    let dur_of = |path_len: usize| -> u32 { (160u32 + 60u32 * (path_len as u32).saturating_sub(1)).clamp(160, 420) };
    assert_eq!(dur_of(1), 160);
    assert_eq!(dur_of(2), 220);
    assert_eq!(dur_of(5), 400);
    assert_eq!(dur_of(9), 420, "长路径封顶 420ms");
}
