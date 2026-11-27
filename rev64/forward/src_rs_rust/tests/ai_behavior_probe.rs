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
use junqi_rs::state::{Cell, Rank, MODE_LAY, SIDE_BLUE, SIDE_RED, State};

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
        "PROBE worker_eats_mine: ai_pick(level3) = {:?}（期望吃 25->20）",
        mv3
    );
    assert_eq!((mv3.from, mv3.to), (25, 20), "受威胁工兵应挖雷（换掉雷优于白白送死）");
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
    s.color_locked = true;
    s.cells[25] = cell(3, SIDE_RED, true);
    s.cells[20] = cell(8, SIDE_BLUE, true);
    s.cells[30] = cell(5, SIDE_RED, false); // 红区未翻暗子（预设红，可翻）
    s.turn = SIDE_RED;
    let mv = ai::ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (25, 20), "吃已翻敌子应优先于翻棋");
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
fn probe_two_commanders_split_by_preset_color() {
    // 用户实锤：暗棋一方翻到两个司令（红区司令 + 蓝区司令都归同一方）。
    // ★ 根因：旧版暗棋布局 side=SIDE_UNKNOWN + flip 时 `c.side=st.turn` 把翻出的子
    //   动态赋给翻子方 → 先手可抢走两个司令。违反 ruleflip「先手玩家翻出第一个棋子后，
    //   则确定该玩家持此种颜色的棋子」——颜色是**预设**的（红区红/蓝区蓝），翻子只揭示。
    //
    //   正确语义（vs_ai，color_locked=true）：玩家=蓝/AI=红固定。
    //   玩家翻蓝区司令(24,预设蓝)归蓝；AI 翻红区司令(35,预设红)归红。两司令必分属双方。
    let mut s = junqi_rs::gametest::make_flip_layout();
    s.color_locked = true; // vs_ai：玩家=蓝/AI=红固定
    s.turn = SIDE_BLUE;    // 玩家先手
    // 布局真值：蓝区司令 cell24=(4,4)，红区司令 cell35=(7,0)
    assert_eq!(junqi_rs::state::rank_of(&s.cells[24]), Rank(1), "cell24 应为司令");
    assert_eq!(junqi_rs::state::rank_of(&s.cells[35]), Rank(1), "cell35 应为司令");
    assert_eq!(s.cells[24].side, SIDE_BLUE, "蓝区司令预设蓝");
    assert_eq!(s.cells[35].side, SIDE_RED, "红区司令预设红");
    // 玩家翻蓝区司令 → 归蓝（玩家）
    assert!(junqi_rs::rules::flip(&mut s, 24), "玩家应能翻己方蓝区司令");
    assert_eq!(s.cells[24].side, SIDE_BLUE, "蓝区司令翻出归蓝");
    // AI 翻红区司令 → 归红（AI）
    assert!(junqi_rs::rules::flip(&mut s, 35), "AI 应能翻己方红区司令");
    assert_eq!(s.cells[35].side, SIDE_RED, "红区司令翻出归红");
    // ★ 判据：两个司令分属双方（旧 bug 是同归一方）
    assert_ne!(s.cells[24].side, s.cells[35].side, "两个司令必须分属双方（修复后）");
    // 玩家不能再翻对方色暗子（can_flip 按己方色）
    s.turn = SIDE_BLUE;
    // 找一个蓝区未翻子，玩家可翻；红区未翻子玩家不可翻
    let blue_hidden = (0..30).find(|&i| !s.cells[i].is_empty() && !s.cells[i].revealed && s.cells[i].side == SIDE_BLUE);
    let red_hidden = (0..60).find(|&i| !s.cells[i].is_empty() && !s.cells[i].revealed && s.cells[i].side == SIDE_RED);
    if let Some(i) = blue_hidden {
        assert!(junqi_rs::rules::can_flip(&s, i), "玩家应能翻己方蓝区暗子");
    }
    if let Some(i) = red_hidden {
        assert!(!junqi_rs::rules::can_flip(&s, i), "玩家不能翻对方红区暗子（归对方，不利）");
    }
}
