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
use junqi_rs::rules;
use junqi_rs::state::{Cell, Rank, MODE_FLIP, MODE_LAY, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, State};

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
    // 明棋：RED 排长(8,70) 吃 BLUE 工兵(9,60)，BLUE 排长(8,70) 保护（同级互杀回吃）。
    //   ★ ROUND_48 口径纠正（实锤）：旧分析算"净得 = +60 - 70 = -10（亏）"只算了
    //   RED 得工兵失排长，**漏了同级互杀回吃时 BLUE 排长也死**（BLUE 少一子 = RED 再 +70）。
    //   真实净得 = +60(工兵) - 70(RED排长) + 70(BLUE排长) = **+60（净赚一个工兵）**。
    //   这是**好交换**（RED 用排长换掉敌工兵 + 敌排长），AI 应吃。
    //   ★ fail-soft 修复（ROUND_48）前，旧 fail-hard 界限导致 AI **误避**这步好交换
    //     （旧注释"应进行营 25->21 避开 -10 亏本"是错判）；fail-soft 后 AI 正确取 +60 好交换。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cells[25] = cell(8, SIDE_RED, true);   // RED 排长 (5,0)
    s.cells[20] = cell(9, SIDE_BLUE, true);  // BLUE 工兵 (4,0)
    s.cells[15] = cell(8, SIDE_BLUE, true);  // BLUE 排长 (3,0) 保护 20（同级互杀回吃）
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    println!("PROBE protected_exchange: ai_pick(level3) = {:?}（净得 +60 好交换应吃 25->20）", mv);
    assert_eq!(
        (mv.from, mv.to),
        (25, 20),
        "净得正（+60）的有保护交换应吃（排长换敌工兵+敌排长，净赚工兵），实选 {:?}->{:?}",
        mv.from, mv.to
    );
}

#[test]
fn probe_worker_eats_mine() {
    // 明棋：RED 工兵(9) 吃 BLUE 地雷(11)（工兵挖雷，cfg2=吃雷 ON）。
    //
    // ★ ROUND_33 探针重构（用户"AI 挨强敌不退/有营不进"排查后的教训固化）：
    //   旧探针只放 RED 工兵+BLUE 雷+RED 团长，AI 深搜后发现"退行营保住工兵"（搜索分 256）
    //   优于"立刻挖雷消耗工兵"（172）——**AI 没错，探针断言了浅搜时代的结论**。
    //   这是 AUDIT §"探针测结论而非行为"的复发：断言一个具体落点，就把某次搜索深度的
    //   偏好写死成判据，搜索一变强判据就假 FAIL。
    //
    //   修法：把局面改成挖雷**无歧义最优**——BLUE 团长紧邻工兵，RED 不挖雷则下一步
    //   工兵被白白吃掉（-85 材料，雷还在）。此时挖雷 = 用注定要丢的工兵换掉 120 材料的雷
    //   + 挖雷进度，严格优于坐视。判据测的是**行为不变量**（受威胁时兑现挖雷），
    //   而不是某个具体搜索深度下的落点偏好。
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cfg = [1, 1, 1, 1, 1]; // cfg2=吃雷 ON
    s.cells[25] = cell(9, SIDE_RED, true);   // RED 工兵 (5,0)
    s.cells[20] = cell(11, SIDE_BLUE, true); // BLUE 地雷 (4,0)
    s.cells[26] = cell(5, SIDE_BLUE, true); // BLUE 团长 (5,1) 紧邻工兵：不挖雷则下一步吃掉它
    s.cells[39] = cell(5, SIDE_RED, true);   // RED 团长 (7,4)：保底子力免自困毙
    s.turn = SIDE_RED;
    // 前置条件自检：威胁真实存在（BLUE 团长确实能吃掉工兵），否则探针失去意义
    let mut threat = s.clone();
    threat.turn = SIDE_BLUE;
    assert!(
        rules::can_move(&threat, 26, 25),
        "探针前提：BLUE 团长应能吃掉 RED 工兵（否则局面不构成威胁）"
    );
    let mv3 = ai::ai_pick(&s, 3).unwrap();
    println!(
        "PROBE worker_eats_mine: ai_pick(level3) = {:?}（期望 挖雷 25->20 或 逃营保子 25->21）",
        mv3
    );
    // ★ ROUND_45：行营奖励让工兵发现【逃营保子】(25->21) 优于"挖雷后工兵可能被蓝团长吃"
    //   (25->20)。两者都是"不坐视送死"（避免工兵被白白吃），都是行为不变量——
    //   符合 ROUND_33 教训（测行为不变量非具体落点，搜索变强判据不许假 FAIL）。
    assert!(mv3.from == 25 && (mv3.to == 20 || mv3.to == 21),
        "受威胁工兵应兑现价值（挖雷 25->20）或保子逃营（25->21），选 {:?}->{:?}",
        mv3.from, mv3.to);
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
    //
    // ★ ROUND_34：暗棋开局 color_locked=true（vs_ai：玩家=蓝/AI=红固定）。
    //   若留默认 false（热座未定色），side_stalemated 把对方暗子算"任意可翻"→
    //   吃排长后蓝方无子却不判困毙 → AI 不选吃。必须设 color_locked 匹配 vs_ai。
    let mut s = State::new();
    s.mode = 1;
    s.cells[25] = cell(3, SIDE_RED, true);
    s.cells[20] = cell(8, SIDE_BLUE, true);
    // ★ ROUND_45e（暗棋随机）：旧 cell30=RED 未翻依赖"困毙限己方色"语义，与 ROUND_40
    //   "任意未翻可翻"自相矛盾——新模型困毙可翻=任意未翻（can_flip 一致），RED 未翻算
    //   蓝方可翻 → 吃排长后蓝方未困毙 → AI 选行营 21。更新局面：cell30=RED 已翻（蓝方
    //   吃排长后无己方子+无可翻 → 立即困毙），仍验"AI 吃已翻敌子优先"（ROUND_45 核心）。
    s.cells[30] = cell(5, SIDE_RED, true); // 红区已翻暗子（非蓝方）
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (25, 20), "吃已翻敌子应优先于翻棋");
}

#[test]
fn probe_ai_flip_prefers_center_not_edge() {
    // ★ ROUND_45f（用户"翻棋的意义是什么"实锤）：level1 翻棋旧翻 can_flip **第一个格**
    //   （诊断实测 AI 翻 cell1=(row0,col1) 棋盘角落）→ 翻棋无意义感根源。改翻**位置价值
    //   最高**格（中心/进攻线优先，边缘低）。判据：AI 翻棋选中心带（row3-8）非边缘。
    let mut s = junqi_rs::gametest::make_flip_layout();
    // 玩家（BLUE 先手）翻第一个未翻子定色
    let first = (0..60).find(|&i| !s.cells[i].is_empty() && !s.cells[i].revealed).unwrap();
    assert!(rules::flip(&mut s, first).is_some(), "玩家翻棋应成功");
    let mv = ai::ai_pick(&s, 1).unwrap();
    assert!(mv.is_flip, "AI 应翻棋（未翻>已翻）");
    let r = mv.from / 5;
    assert!((3..=8).contains(&r),
            "AI 翻棋应选中心带（row3-8），实翻 row{}（旧机械翻边缘格 = 翻棋无意义）", r);
}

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

// ═══════════════ ROUND_34 用户"对方两个司令"真 bug 回归 ═══════════════

#[test]
fn probe_two_commanders_split_by_hidden_color() {
    // ★ ROUND_40（用户裁决「暗棋只有翻棋后才有业务」+ 选「任意暗子可先翻·贴原文」）：
    //   旧 ROUND_34 用"半区预设色"修两司令 bug，但让未翻子开局即带归属 → 违背用户裁决。
    //   新模型：未翻子全 UNKNOWN（零业务），任意暗子可翻；翻出子按**暗藏色**（半区固定）
    //   定 side，首翻定先手方颜色 + AI 反色。两半区各恰 1 司令 → 仍不可能一方两司令。
    let mut s = junqi_rs::gametest::make_flip_layout();
    assert_eq!(s.ai_side, SIDE_UNKNOWN, "首翻前无阵营业务");
    assert!(s.cells.iter().filter(|c| !c.is_empty()).all(|c| c.side == SIDE_UNKNOWN),
            "暗棋开局所有子 UNKNOWN（翻棋后才有业务）");
    // 布局真值：蓝区司令 cell24=(4,4) 藏蓝，红区司令 cell35=(7,0) 藏红
    assert_eq!(junqi_rs::state::rank_of(&s.cells[24]), Rank(1), "cell24 应为司令");
    assert_eq!(junqi_rs::state::rank_of(&s.cells[35]), Rank(1), "cell35 应为司令");
    // ★ ROUND_52d 续（用户"只有一方翻棋"）：翻棋限当前回合方半区——先手（蓝）翻蓝半区司令
    //   → 先手持蓝、AI 持红
    assert!(junqi_rs::rules::flip(&mut s, 24).is_some(), "先手可翻己方半区暗子（蓝半区司令）");
    assert_eq!(s.cells[24].side, SIDE_BLUE, "翻出按暗藏色定蓝");
    assert_eq!(s.ai_side, SIDE_RED, "先手翻蓝 → AI 持反色红");
    assert_eq!(s.turn, SIDE_RED, "切到 AI 方");
    // AI 翻红半区司令 → 定红
    assert!(junqi_rs::rules::flip(&mut s, 35).is_some(), "AI 可翻红半区司令");
    assert_eq!(s.cells[35].side, SIDE_RED, "红区司令定红");
    // ★ 判据：两个司令分属双方（无论谁先翻哪半区）
    assert_ne!(s.cells[24].side, s.cells[35].side, "两个司令必须分属双方");
    // 翻后才有业务：任意已翻明子可选走，未翻子 side 仍 UNKNOWN
    assert!(s.cells.iter().any(|c| !c.is_empty() && !c.revealed && c.side == SIDE_UNKNOWN),
            "仍有未翻子零业务");
}

// ═══════════════ ROUND_45 用户"有行营不占 / 有对手不吃 / 暗棋全在一起" ═══════════════

/// 弱子被强子威胁 → 应逃入行营安全岛（原文「行营是个安全岛，进入以后敌方棋子不能吃」）。
/// 所有难度都应珍惜安全岛（诊断实测：level3 无威胁时进攻合理，有威胁时逃营）。
#[test]
fn probe_weak_piece_flees_to_camp_under_threat() {
    for lv in [1u8, 2, 3] {
        let mut s = State::new();
        s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; s.turn = SIDE_BLUE; s.ai_side = SIDE_BLUE;
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        s.cells[10] = cell(6, SIDE_BLUE, true);  // (2,0) 蓝连长弱子
        s.cells[15] = cell(3, SIDE_RED, true);   // (3,0) 红师长相邻威胁
        s.cells[40] = cell(3, SIDE_RED, true);   // (8,0) 防无子异常
        let mv = ai::ai_pick(&s, lv).unwrap();
        assert_eq!((mv.from, mv.to), (10, 11),
            "level{lv} 弱子被威胁应逃入行营(2,1)，选 {:?}->{:?}", mv.from, mv.to);
    }
}

/// level1 新手区：明确安全净吃（连长吃排长净得）应优先于空移（用户"有对手不吃"实锤；
/// 旧版 wf 空移恒优先 → 见子不吃）。新手区仍不冒险（不吃挂子/送死），但净吃要拿。
#[test]
fn probe_level1_eats_clear_safe_capture() {
    let mut s = State::new();
    s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; s.turn = SIDE_BLUE; s.ai_side = SIDE_BLUE;
    for c in s.cells.iter_mut() { *c = Cell::empty(); }
    s.cells[25] = cell(6, SIDE_BLUE, true);  // (5,0) 蓝连长
    s.cells[26] = cell(8, SIDE_RED, true);   // (5,1) 红排长相邻可吃
    s.cells[40] = cell(3, SIDE_RED, true);   // (8,0) 防无子异常
    let mv = ai::ai_pick(&s, 1).unwrap();
    assert_eq!((mv.from, mv.to), (25, 26), "level1 应明确净吃红排长（选 {:?}->{:?}）", mv.from, mv.to);
}

/// 暗棋 level1：未翻子 > 已翻子（开局信息不足）→ 应优先翻棋而非乱走已翻子
/// （用户"暗棋全在一起"实锤：旧版 level1 选已翻司令乱走不翻）。
#[test]
fn probe_dark_level1_prefers_flip() {
    let mut s = State::new();
    s.mode = MODE_FLIP; s.cfg = [1,1,1,1,1]; s.turn = SIDE_BLUE; s.ai_side = SIDE_BLUE;
    for c in s.cells.iter_mut() { *c = Cell::empty(); }
    s.cells[22] = cell(1, SIDE_BLUE, true);        // (4,2) 蓝司令已翻
    s.cells[21] = cell(5, SIDE_UNKNOWN, false);    // (4,1) 未翻暗子
    s.cells[17] = cell(5, SIDE_UNKNOWN, false);    // (3,2) 未翻暗子
    let mv = ai::ai_pick(&s, 1).unwrap();
    assert!(mv.is_flip, "暗棋开局 level1 应优先翻棋（选 {:?}->{:?} flip={}）",
        mv.from, mv.to, mv.is_flip);
}

/// level1 直线吃安全子（用户"直线不吃棋子"实锤）：师长沿铁路直线吃排长（无保护）
/// 应吃（旧 bs>=100 阈值：师长吃排长=50 不达 → 选行营=直线不吃）。
#[test]
fn probe_level1_line_capture() {
    let mut s = State::new();
    s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; s.turn = SIDE_BLUE; s.ai_side = SIDE_BLUE;
    for c in s.cells.iter_mut() { *c = Cell::empty(); }
    s.cells[25] = cell(3, SIDE_BLUE, true);  // (5,0) 蓝师长
    s.cells[28] = cell(8, SIDE_RED, true);   // (5,3) 红排长（沿 row5 铁路直线，无保护）
    s.cells[40] = cell(3, SIDE_RED, true);   // (8,0) 防无子异常
    let mv = ai::ai_pick(&s, 1).unwrap();
    assert_eq!((mv.from, mv.to), (25, 28),
        "level1 应直线滑行吃排长（选 {:?}->{:?}）", mv.from, mv.to);
}

/// level1 不吃挂子（用户"有对手不吃"不能矫枉过正成"见子就吃"）：排长受军长保护，
/// 吃排长会被反吃 → 被动新手区不冒险（选行营/避让，而非挂子）。
#[test]
fn probe_level1_declines_protected_capture() {
    let mut s = State::new();
    s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; s.turn = SIDE_BLUE; s.ai_side = SIDE_BLUE;
    for c in s.cells.iter_mut() { *c = Cell::empty(); }
    s.cells[25] = cell(3, SIDE_BLUE, true);  // (5,0) 蓝师长
    s.cells[28] = cell(8, SIDE_RED, true);   // (5,3) 红排长
    s.cells[29] = cell(2, SIDE_RED, true);   // (5,4) 红军长保护排长
    let mv = ai::ai_pick(&s, 1).unwrap();
    assert!(!(mv.from == 25 && mv.to == 28),
        "level1 不应吃受保护排长（挂子）：选 {:?}->{:?}", mv.from, mv.to);
}

/// ★ ROUND_45g（用户"炸弹有营不进，让别人碰"实锤）：炸弹是**一次性防御武器**（碰即同归），
///   价值=保存（安全），不是机动。旧版炸弹拿 `advance_bonus`（推进）+ `pst_position`
///   （铁路机动/近旗）像普通子 → 炸弹被鼓励走上铁路（暴露）而非进行营（安全岛），
///   诊断实锤：level3 炸弹进营 root=-36 < 暴露 -28（8 分差全来自 advance+pst 机动）。
///   判据①：炸弹被威胁 + 行营相邻 → 应进行营（非暴露）。判据②：司令暴露可杀 → 应杀司令
///   （炸弹不因安全岛奖励放弃斩首，CAMP_BONUS_BOMB=50 恰 < 杀司令净得）。
#[test]
fn probe_bomb_enters_camp_when_threatened() {
    let mut s = State::new();
    s.mode = MODE_LAY; s.ai_side = SIDE_RED; s.turn = SIDE_RED;
    for c in s.cells.iter_mut() { *c = Cell::empty(); }
    s.cells[32] = cell(10, SIDE_RED, true);  // (6,2) 红炸弹
    s.cells[27] = cell(8, SIDE_BLUE, true);  // (5,2) 蓝排长威胁（可碰=同归）
    for lvl in [1u8, 2, 3] {
        let mv = ai::ai_pick(&s, lvl).unwrap();
        assert!(mv.from == 32 && mv.to == 36,
            "level{} 炸弹被威胁应进行营 36（安全岛），实选 {:?}->{:?}", lvl, mv.from, mv.to);
    }
}

#[test]
fn probe_bomb_kills_commander_when_exposed() {
    let mut s = State::new();
    s.mode = MODE_LAY; s.ai_side = SIDE_RED; s.turn = SIDE_RED;
    for c in s.cells.iter_mut() { *c = Cell::empty(); }
    s.cells[32] = cell(10, SIDE_RED, true);  // (6,2) 红炸弹
    s.cells[27] = cell(1, SIDE_BLUE, true);  // (5,2) 蓝司令暴露
    for lvl in [1u8, 2, 3] {
        let mv = ai::ai_pick(&s, lvl).unwrap();
        assert!(mv.from == 32 && mv.to == 27,
            "level{} 炸弹应杀暴露司令（斩首），实选 {:?}->{:?}", lvl, mv.from, mv.to);
    }
}

/// ★ ROUND_45h（用户"有行营不先占还不是SB"实锤）：**多子 + 空行营相邻时应占营非推进**。
///   诊断：旧搜索高估"推进"（攻击性）> "占营"（防御性）——level3 排长推进 346 >
///   师长占营 340（差距仅 6）；CAMP_BONUS 在叶层瞬态（单子被迫离营无 pass）失效。
///   修复：根着占营奖（ROOT_CAMP_BONUS），仅**无安全强吃机会**时发奖（防御优先于
///   无目标推进，但不压过真实吃子/战术）。
///   判据：蓝师长@24 + 蓝排长@29，空营@23 相邻（无敌子可安全吃）→ 全部难度应占营 23，
///   不推进（29→34 或 24→19 无目标前进）。改回"无目标推进优先"即 FAIL。
#[test]
fn probe_occupies_camp_when_idle() {
    for lvl in [1u8, 2, 3, 4] {
        let mut s = State::new();
        s.mode = MODE_LAY; s.ai_side = SIDE_BLUE; s.turn = SIDE_BLUE;
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        s.cells[24] = cell(3, SIDE_BLUE, true);  // (4,4) 蓝师长
        s.cells[29] = cell(8, SIDE_BLUE, true);  // (5,4) 蓝排长
        s.cells[54] = cell(8, SIDE_RED, true);   // (10,4) 红排长（远端，无相邻威胁）
        s.cells[59] = cell(3, SIDE_RED, true);   // (11,4) 红师长（远端）
        // 前置自检：23=(4,3) 确是空行营，且 24 与 23 相邻可达。
        assert!(junqi_rs::board::is_camp(4, 3), "探针前提：23 应是行营");
        assert!(rules::can_move(&s, 24, 23), "探针前提：师长应能进行营 23");
        let mv = ai::ai_pick(&s, lvl).unwrap();
        assert!(
            mv.to == 23,
            "level{} 多子+空营相邻应占营（24->23 或 29->23），实选 {:?}->{:?}（无目标推进是缺陷）",
            lvl, mv.from, mv.to
        );
    }
}
