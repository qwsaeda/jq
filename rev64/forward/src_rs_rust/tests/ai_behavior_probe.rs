//! AI 行为回归探针（2026-11-26 用户"AI 有子不吃、有营不进"指正）。
//!
//! ★ 结论（已实锤，见 docs_rs/AI_INTELLIGENCE_IMPROVEMENT.md）：
//!   - "有子不吃" **非真缺陷**：AI 吃免费子/好交换/受保护好交换/暗棋已翻敌子/工兵挖雷，
//!     且吃子优先于翻棋（下探针全 PASS）。
//!   - "有营不进" **部分是**：AI 在"行营是唯一安全退路"时会退营（camp_only_safe PASS）；
//!     但在"前进也安全"时偏好进攻（aggression），属合理取舍；
//!     "冒进缓慢陷阱"受 depth3 地平线效应限制（risky_advance 记录当前行为）。
//!   - 修复 = ai.rs `evaluate` 加 CAMP_BONUS（行营安全奖励），让 AI 珍惜安全岛。
use junqi_rs::ai;
use junqi_rs::state::{Cell, Rank, MODE_LAY, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, State};

fn cell(rank: u8, side: junqi_rs::state::Side, rev: bool) -> Cell {
    // 红方已翻开存 rank+0xc（state.rs rank_of 契约）
    let r = if rev && side == SIDE_RED { rank + 0x0c } else { rank };
    Cell { rank: Rank(r), side, revealed: rev }
}

// ═══════════════════════ "有子不吃" 探针（全 PASS，实锤非缺陷） ═══════════════════════

#[test]
fn probe_free_capture() {
    // 明棋：RED 师长(3) at (5,0)=25，BLUE 排长(8) at (4,0)=20 相邻可吃，无保护。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[25] = cell(3, SIDE_RED, true);
    s.cells[20] = cell(8, SIDE_BLUE, true);
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (25, 20), "免费吃子应选 25->20");
}

#[test]
fn probe_good_exchange_taken() {
    // 明棋：RED 师长(3) 吃 BLUE 团长(5)（师长>团长，净得），无保护 → AI 应吃。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[25] = cell(3, SIDE_RED, true);
    s.cells[20] = cell(5, SIDE_BLUE, true);
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (25, 20), "明显好交换应吃");
}

#[test]
fn probe_bad_exchange_declined() {
    // 明棋：RED 团长(5) 吃 BLUE 排长(8)，但 BLUE 军长(2) 在 (5,0)=25 能反吃回（25 与 20 相邻）。
    // 团长吃排长(+70-160=-90 亏) → AI 应不白吃（避免挂子）。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[35] = cell(5, SIDE_RED, true);   // RED 团长 (7,0)
    s.cells[30] = cell(8, SIDE_BLUE, true);  // BLUE 排长 (6,0)
    s.cells[25] = cell(2, SIDE_BLUE, true);  // BLUE 军长 (5,0) 保护 30
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert!(!(mv.from == 35 && mv.to == 30), "亏本交换应避免");
}

#[test]
fn probe_protected_good_exchange_taken() {
    // 明棋：RED 排长(70) 吃 BLUE 工兵(85)，BLUE 排长(70) 保护：+85-70=+15 净得
    // （廉价吃高价，被同级吃回仍赚）→ AI 应吃。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[25] = cell(8, SIDE_RED, true);   // RED 排长 (5,0)
    s.cells[20] = cell(9, SIDE_BLUE, true);  // BLUE 工兵 (4,0)
    s.cells[15] = cell(8, SIDE_BLUE, true);  // BLUE 排长 (3,0) 保护 20
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    println!("PROBE protected_exchange: ai_pick(level3) = {:?}（期望吃 25->20）", mv);
    assert_eq!((mv.from, mv.to), (25, 20), "净得正的有保护交换应吃");
}

#[test]
fn probe_worker_eats_mine() {
    // 明棋：RED 工兵(9) 吃 BLUE 地雷(11)（工兵挖雷，cfg2=吃雷 ON），无保护 → AI 应吃。
    // ★ ROUND_32 加深搜索后修探针：原局 RED 仅 1 子，挖雷后 RED 无普通子 → 轮到 RED 时
    //   `side_stalemated(RED)`=true → RED 判负（规格 §4.1 当前方困毙对方胜）——深搜正确拒绝
    //   "挖雷=送终"，浅搜（depth3）看不到才误吃。补 RED 第二子（团长 39）使局面真实：
    //   挖雷净得 +120-85=+35 材料（去雷且保留子力），不再是自困毙。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cfg = [1, 1, 1, 1, 1]; // cfg2=吃雷 ON
    s.cells[25] = cell(9, SIDE_RED, true);   // RED 工兵 (5,0)
    s.cells[20] = cell(11, SIDE_BLUE, true); // BLUE 地雷 (4,0)
    s.cells[39] = cell(5, SIDE_RED, true);    // RED 团长 (7,4)：保底子力，免自困毙
    s.cells[55] = cell(7, SIDE_BLUE, true);  // BLUE 连长 (11,0) 可动，防困毙
    s.turn = SIDE_RED;
    let can = junqi_rs::rules::can_move(&s, 25, 20);
    assert!(can, "工兵应可挖雷");
    let mv3 = ai::ai_pick(&s, 3).unwrap();
    println!("PROBE worker_eats_mine: ai_pick(level3) = {:?}（期望吃 25->20）", mv3);
    assert_eq!((mv3.from, mv3.to), (25, 20), "工兵应挖雷");
}

#[test]
fn probe_dark_capture_revealed() {
    // 暗棋：RED 师长(3) revealed at (5,0)=25，BLUE 排长(8) revealed at (4,0)=20，无保护。
    // AI 应吃（暗棋下已翻敌子可确定性吃）。
    let mut s = State::new();
    s.mode = 1; // FLIP
    s.cells[25] = cell(3, SIDE_RED, true);
    s.cells[20] = cell(8, SIDE_BLUE, true);
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (25, 20), "暗棋下应吃已翻敌子");
}

#[test]
fn probe_adjacent_eat_preferred_over_flip() {
    // 暗棋：RED 有已翻师长(3) 可吃已翻蓝排长(8)，同时有其他未翻子可翻。
    // AI 应吃（吃子 > 翻棋），证明"有子不吃"不成立。
    let mut s = State::new();
    s.mode = 1;
    s.cells[25] = cell(3, SIDE_RED, true);
    s.cells[20] = cell(8, SIDE_BLUE, true);
    s.cells[30] = cell(5, SIDE_UNKNOWN, false); // 未翻子（可翻）
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (25, 20), "吃已翻敌子应优先于翻棋");
}

// ═══════════════════════ "有营不进" 探针 ═══════════════════════

#[test]
fn probe_camp_safety_not_eaten_inside() {
    // 行营安全岛规则：RED 团长在行营 (8,2)=42 内，BLUE 排长相邻 (7,2)=37 不能吃它。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[42] = cell(5, SIDE_RED, true); // RED 团长在行营
    s.cells[37] = cell(8, SIDE_BLUE, true); // BLUE 排长相邻
    s.turn = SIDE_BLUE;
    let can = junqi_rs::rules::can_move(&s, 37, 42);
    assert!(!can, "敌方不能吃行营内子");
}

#[test]
fn probe_camp_only_safe_escape() {
    // ★ "有营不进" 修复判据：RED 团长@37=(7,2) 被 BLUE 旅长@36=(7,1) 可吃（旅长4<团长5）。
    //   BLUE 军长@27=(5,2) 堵铁路（37->22 途经 27 被堵）且可吃 32；
    //   BLUE 旅长@43=(8,3) 可吃 38；BLUE 连长@55 可动防困毙。
    //   RED 唯一不丢子的着法 = 37->42（行营，敌方不能吃营内子）。搜索应选 42。
    //   若 AI 选非 42（丢团长），即"有营不进"缺陷实锤。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[37] = cell(5, SIDE_RED, true);   // RED 团长 (7,2)
    s.cells[36] = cell(4, SIDE_BLUE, true);  // BLUE 旅长 (7,1) 可吃 37
    s.cells[27] = cell(2, SIDE_BLUE, true);  // BLUE 军长 (5,2) 堵铁路+可吃 32
    s.cells[43] = cell(4, SIDE_BLUE, true);  // BLUE 旅长 (8,3) 可吃 38
    s.cells[55] = cell(7, SIDE_BLUE, true);  // BLUE 连长 (11,0) 防困毙
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (37, 42), "唯一不丢子着法应进行营 42");
}

#[test]
fn probe_camp_risky_advance_declined() {
    // ★ 地平线效应修复判据（depth3 FAIL → depth4 PASS）：RED 团长@37 受 BLUE 旅长@36 威胁；
    //   前进 22 是一步陷阱（17 可吃回）；前进 27 是缓慢陷阱（17→22 后绕后两吃）。
    //   depth3 看不到第二步威胁 → 冒进 27；depth4 看得见 → 退入行营 38/42 安全岛。
    //   改回 depth3（max_depth=3）本探针即 FAIL，证明搜索确实加深。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[37] = cell(5, SIDE_RED, true);   // RED 团长 (7,2)
    s.cells[48] = cell(8, SIDE_RED, true);   // RED 排长 (9,3) 行营内，安全（平衡材料）
    s.cells[36] = cell(4, SIDE_BLUE, true);  // BLUE 旅长 (7,1) 威胁 37
    s.cells[17] = cell(3, SIDE_BLUE, true);  // BLUE 师长 (3,2) 可吃 22 的团长
    s.cells[55] = cell(8, SIDE_BLUE, true);  // BLUE 排长 (11,0) 防困毙
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    println!("PROBE camp_risky_adv(level4): ai_pick(level3) = {:?}（depth4 应退行营，不冒进陷阱）", mv);
    assert!(mv.from == 37, "团长应响应威胁（移动 37）");
    assert!(
        junqi_rs::board::is_camp((mv.to / 5) as i32, (mv.to % 5) as i32),
        "depth4 应看穿缓慢陷阱，退入行营安全岛（38/42），不冒进 22/27"
    );
}
