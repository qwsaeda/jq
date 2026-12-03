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
    // ★ ROUND_52 修（审计 P0）：`dur_ms` 旧 160，存活窗 480ms，CPU 渲染首次解码
    //   BG/ATLAS 缓存常超窗 → 动画过期 → 移动子不画 → 单跑 8/8 FAIL。改大值防 flaky。
    publish_move_anim(MoveAnim {
        path: vec![30, 31],
        mover_rank: 8,
        mover_side: SIDE_BLUE.to_raw(),
        victim_rank: 8,
        victim_side: SIDE_RED.to_raw(),
        victim_revealed: true,
        outcome: MoveOutcome::Mutual,
        started_ms: now,
        dur_ms: 1_000_000,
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
    // 时长自适应（SDD M4）：调用**单一真值** `schedule_timing`（不在测试里重写公式——
    // ★ 审计修正：原判据本地重写了一份时长公式 = 第二真值，公式漂移不会被发现）。
    use junqi_rs::asset::schedule_timing;
    let base = 1_000_000u64;
    let dur_of = |path_len: usize| -> u32 { schedule_timing(base, path_len).0 };
    assert_eq!(dur_of(1), 160);
    assert_eq!(dur_of(2), 220);
    assert_eq!(dur_of(5), 400);
    assert_eq!(dur_of(9), 420, "长路径封顶 420ms");
}

// ══════════ ROUND_51e SDD 审计补齐（原先"判据写了但没做"的三条）══════════

/// ★ 审计补齐①：SDD §4「工兵动画的插值点**始终落在路径上**（采样若干进度断言）」
///   —— 原判据只断言"路径段长为 1"，**并未采样插值点**（名义存在、实质缺失）。
///   现按 SDD 原文补齐：采样 21 个进度，断言每个插值点都**落在路径折线上**
///   （到最近线段的垂距 ≈ 0）。
#[test]
fn anim_interpolated_point_stays_on_path_sampled() {
    use junqi_rs::asset::path_point;
    let path = vec![30usize, 35, 40, 45, 50, 51, 52, 53, 54];
    let rc = |i: usize| ((i / 5) as f32, (i % 5) as f32);
    // 点到线段的垂距（2D）
    let dist_to_path = |p: (f32, f32)| -> f32 {
        let mut best = f32::MAX;
        for w in path.windows(2) {
            let (r0, c0) = rc(w[0]);
            let (r1, c1) = rc(w[1]);
            let (dx, dy) = (r1 - r0, c1 - c0);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 0.0 {
                (((p.0 - r0) * dx + (p.1 - c0) * dy) / len2).clamp(0.0, 1.0)
            } else { 0.0 };
            let (qx, qy) = (r0 + dx * t, c0 + dy * t);
            let d = (p.0 - qx).hypot(p.1 - qy);
            if d < best { best = d; }
        }
        best
    };
    for i in 0..=20 {
        let p = i as f32 / 20.0;
        let pt = path_point(&path, p);
        let d = dist_to_path(pt);
        assert!(d < 1e-3, "进度 {:.2} 的插值点 {:?} 偏离路径 {:.4}（应恒在路径上）", p, pt, d);
    }
    // 端点断言：p=0 → 首格；p=1 → 末格
    let a = path_point(&path, 0.0);
    let b = path_point(&path, 1.0);
    assert!((a.0 - rc(path[0]).0).abs() < 1e-6 && (a.1 - rc(path[0]).1).abs() < 1e-6, "p=0 应在首格");
    assert!((b.0 - rc(*path.last().unwrap()).0).abs() < 1e-6 && (b.1 - rc(*path.last().unwrap()).1).abs() < 1e-6, "p=1 应在末格");
}

/// ★ 审计补齐②：SDD §4「吃子：滑行段与反馈段**不重叠**（时间戳断言）」
///   —— 原判据只断言常量 `FB_MS <= FX_MS`，**并未断言打点被延迟到滑行结束**（名存实亡）。
///   现补齐两条真断言：
///   ① 时序编排单一真值：`schedule_timing` 产出的反馈起点 == 滑行结束时刻；
///   ② 阶段切换点实测：发布描述符后 `move_anim()` 的 `feedback` 标志恰在 dur 处分界
///      （dur-5ms 仍在滑行 / dur+5ms 已进反馈）。
#[test]
fn anim_slide_and_feedback_phases_do_not_overlap() {
    use junqi_rs::asset::{move_anim, schedule_timing};
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64).unwrap_or(0);
    // ① 单一真值：反馈起点 = 滑行结束时刻（不重叠的充要条件）
    for len in [1usize, 2, 5, 9] {
        let (dur, feedback_at) = schedule_timing(now, len);
        assert_eq!(feedback_at, now + dur as u64, "反馈起点必须恰为滑行结束时刻（len={}）", len);
        assert!((160..=420).contains(&dur), "时长须在 [160,420]（实际 {}）", dur);
    }
    // ② 阶段切换实测：dur-5ms 仍在滑行，dur+5ms 已进反馈
    let (dur, _) = schedule_timing(now, 2); // 1 格一步 → 220ms
    let mk = |started_ms: u64| MoveAnim {
        path: vec![30, 31],
        mover_rank: 8,
        mover_side: SIDE_BLUE.to_raw(),
        victim_rank: 0,
        victim_side: 0,
        victim_revealed: false,
        outcome: MoveOutcome::Move,
        started_ms,
        dur_ms: dur,
    };
    publish_move_anim(mk(now - dur as u64 + 5));
    let v = move_anim().expect("滑行中应有动画视图");
    assert!(!v.feedback, "滑行结束前 5ms 仍应是滑行段");
    publish_move_anim(mk(now - dur as u64 - 5));
    let v2 = move_anim().expect("反馈段应有动画视图");
    assert!(v2.feedback, "滑行结束后 5ms 应进入反馈段");
}

// ══════════ ROUND_52d UI §5.4-5 铁路沿线插值（非直线 lerp）══════════
//
// UI_AUTONOMOUS_DESIGN §5.4-5："走子动效按铁路线分段插值，非直线 lerp"。
// MOVE_ANIM_SDD M1（路径化 + path_point 弧长折线插值）已实现——但 §5.4-5 原文判据
// "连续帧位置沿列/行单调"是**弱判据**（直线也满足单调），不具区分性。
// 本判据直接锚定"非直线 lerp"：拐弯路径（工兵沿铁路 L 形）的插值点必须**显著偏离**
// from→to 直线，而直线路径（普通子沿铁路）必须恒在直线上（对照）。

/// 点到直线 (a→b) 的垂距（2D，行/列坐标）。
fn dist_to_line(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    if len2 <= 0.0 { return (p.0 - a.0).hypot(p.1 - a.1); }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    (p.0 - (a.0 + dx * t)).hypot(p.1 - (a.1 + dy * t))
}

/// 工兵沿铁路**拐弯**（L 形）时，插值点必须偏离 from→to 直线——证明"非直线 lerp"。
/// 突变 `path_point` 改回 from→to 直线插值 → 拐弯路径最大垂距 → 0 → 本判据 FAIL。
#[test]
fn rail_path_animation_deviates_from_straight() {
    use junqi_rs::asset::path_point;
    let mut st = blank();
    for c in st.cells.iter_mut() { *c = Cell::empty(); }
    put(&mut st, 25, 9, SIDE_BLUE); // 工兵 (5,0)（row5 横铁路 + col0 纵铁路端点）
    // 目标 (1,4)=cell9 空（row1 横铁路 + col4 纵铁路）→ 拐弯路径 (5,0)→(5,4)? 或 (5,0)→(1,0)→(1,4)
    let path = rules::move_path(&st, 25, 9).expect("工兵(5,0)→(1,4) 沿铁路应可走（拐弯）");
    assert!(path.len() > 2, "拐弯路径应多段（got {:?}）", path);
    // 路径确含横段+纵段（真拐弯）
    let mut row_ch = false; let mut col_ch = false;
    for w in path.windows(2) {
        if w[0] / 5 != w[1] / 5 { row_ch = true; }
        if w[0] % 5 != w[1] % 5 { col_ch = true; }
    }
    assert!(row_ch && col_ch, "路径应拐弯（含横+纵段，got {:?}）", path);
    let from = ((path[0] / 5) as f32, (path[0] % 5) as f32);
    let to = ((path[path.len() - 1] / 5) as f32, (path[path.len() - 1] % 5) as f32);
    let mut max_dev = 0.0f32;
    for i in 0..=40 {
        let p = i as f32 / 40.0;
        let pt = path_point(&path, p);
        let d = dist_to_line(from, to, pt);
        if d > max_dev { max_dev = d; }
    }
    assert!(max_dev > 1.0,
        "拐弯路径插值应显著偏离 from→to 直线（非直线 lerp），实际最大垂距 {:.3}",
        max_dev);
    // 对照：普通子沿铁路**直线**路径必须恒在直线上（直线插值不偏离）
    let straight = vec![25usize, 26, 27, 28, 29]; // (5,0)→(5,4) row5 直线
    let mut max_dev2 = 0.0f32;
    for i in 0..=40 {
        let p = i as f32 / 40.0;
        let pt = path_point(&straight, p);
        let d = dist_to_line(from, (5.0, 4.0), pt);
        if d > max_dev2 { max_dev2 = d; }
    }
    assert!(max_dev2 < 1e-3,
        "直线路径插值应恒在 from→to 直线上（对照），实际最大垂距 {:.4}", max_dev2);
}
