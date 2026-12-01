//! ai_pick_decision_check — AI 选着决策真值测试（C jni_bridge.c:309-380 逐分支语义）
//!
//! ai_score 评分表已有 154 case 桥接测试，但"给定局面 AI 到底选哪步"（候选过滤/
//! 难度分流/tie-break/翻棋回退/空移兜底）无判据——ai_score 对但选着逻辑错照样 PASS。
//! 本文件按 C ai_pick 源码逐分支构造局面，断言 Rust 选着 == C 语义推导的期望。
use junqi_rs::ai::ai_pick;
use junqi_rs::board::cell_index;
use junqi_rs::state::{Cell, Rank, State, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, MODE_LAY, MODE_FLIP};

fn clear(st: &mut State) {
    for c in st.cells.iter_mut() { *c = Cell::empty(); }
    st.turn = SIDE_RED; // AI 方
}
fn put(st: &mut State, row: usize, col: usize, rank: u8, side: junqi_rs::state::Side, rev: bool) {
    st.cells[cell_index(row, col)] = Cell { rank: Rank(rank), side, revealed: rev };
}

// 分支①：贪心选最高分——两个可吃目标（弱敌 rank8 vs 强敌 rank1 编码红方 +0xc）
// ★ 2026-11-26 AI 智力改进：ai_score 改材料价值感知，吃子=100+material(受害)-material(攻击)*0.4。
//   rank3 红(师长220) 吃 rank8 蓝(排长70) = 100+70-88 = 82。仍 > 空移(2) → 必选吃子。
//   （旧扁平评分：吃子恒 1000，与空移 2 同判——本断言不变，语义由"1000 vs 2"变"82 vs 2"）
#[test]
fn c_greedy_prefers_eat_over_empty() {
    let mut s = State::new(); s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; clear(&mut s);
    put(&mut s, 6, 0, 3 + 0xc, SIDE_RED, true);  // 红 rank3 在 (6,0)
    put(&mut s, 5, 0, 8, SIDE_BLUE, true);        // 蓝 rank8 在 (5,0) 相邻可吃
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!(mv.from, cell_index(6,0));
    assert_eq!(mv.to, cell_index(5,0), "贪心应吃蓝子而非空移");
}

// 分支②：level1 被动——sc>=2 取最小（空移 sc=2 < 吃子 sc=82+）
// C: 新手区优先 ws（最小分），有空移格则选空移，不吃子
#[test]
fn c_level1_safe_capture_preferred() {
    // ★ ROUND_45b（用户"直线不吃棋子"裁决）：level1 旧语义"空移优先不主动吃子"
    //   （ROUND_18）已被裁决推翻——新手区被动=不冒险，安全吃子（不被反吃、非同级互杀）
    //   优先于空移。红师长@(6,0) 吃蓝排长@(5,0)（相邻、无保护=安全）应吃。
    let mut s = State::new(); s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; clear(&mut s);
    put(&mut s, 6, 0, 3 + 0xc, SIDE_RED, true); // 红师长 (6,0)
    put(&mut s, 5, 0, 8, SIDE_BLUE, true);      // 蓝排长 (5,0) 相邻可吃，无保护
    let mv = ai_pick(&s, 1).unwrap();
    assert_eq!((mv.from, mv.to), (cell_index(6,0), cell_index(5,0)),
        "level1 应安全吃子（红师长吃蓝排长），选 {:?}->{:?}", mv.from, mv.to);
}

// 分支③：无走子 → 翻棋（暗棋未翻子定色）
#[test]
fn c_fallback_to_flip_when_no_move() {
    let mut s = State::new(); s.mode = MODE_FLIP; s.cfg = [1,1,1,1,1]; clear(&mut s);
    // ★ ROUND_34：暗子预设色（红方 AI 只能翻己方红区暗子）
    put(&mut s, 6, 0, 3, SIDE_RED, false);
    let mv = ai_pick(&s, 3).unwrap();
    assert!(mv.is_flip, "无可走子时应翻棋");
    assert_eq!(mv.from, cell_index(6,0));
    assert_eq!(mv.to, cell_index(6,0), "翻棋 from==to");
}

// 分支④：翻棋只排军旗（地雷可翻）——C 2026-11-14 规则实证
#[test]
fn c_flip_all_hidden_including_flag() {
    // ★ ROUND_20 P2：暗棋下军旗/地雷都是背面，均可翻（ruleflip「轮流翻棋定色」）。
    //   旧口径"只排旗"导致仅剩暗军旗时 AI 无着 softlock（Probe C 实证），已删除该排除。
    let mut s = State::new(); s.mode = MODE_FLIP; s.cfg = [1,1,1,1,1]; clear(&mut s);
    put(&mut s, 6, 0, 12, SIDE_RED, false); // 己方红区未翻军旗（预设红，可翻）
    put(&mut s, 6, 1, 11, SIDE_RED, false); // 己方红区未翻地雷（可翻）
    let mv = ai_pick(&s, 3).unwrap();
    assert!(mv.is_flip, "AI 应有翻棋候选");
    // ★ ROUND_47：翻牌候选按【翻牌启发式】（位置/火力覆盖，不看隐藏子真值）选，
    //   不再是"遍历先到"——故断言【意图】而非具体格：军旗必须可翻（否则 softlock）。
    assert!(
        junqi_rs::rules::can_flip(&s, cell_index(6, 0)),
        "暗棋军旗可翻（旧口径会拒→softlock）"
    );
    assert!(mv.from == cell_index(6, 0) || mv.from == cell_index(6, 1),
        "翻牌候选应来自两处可翻格之一，实际 from={}", mv.from);
}

// 分支⑤：★ ROUND_41（用户裁决「未翻暗子只能翻成明子才有业务」）——
//   未翻暗子零业务，AI 不可攻（只能翻）；不透视仍由 ai_score 恒返 2 保证。
//   旧版"AI 可吃未翻暗子（ROUND_22）"已废——未翻暗子不可攻。
#[test]
fn c_dark_target_can_be_eaten_no_perspective() {
    // ① ai_score 对未翻暗目标恒返 2（不读真 rank）——保留不透视契约
    assert_eq!(junqi_rs::ai::ai_score(1, 8, false), Some(2), "暗目标应恒返2");
    assert_eq!(junqi_rs::ai::ai_score(1, 1, false), Some(2), "暗目标真rank高也应恒返2(不透视)");
    // ② 未翻暗子不可攻（零业务，仅可翻）
    let mut s = State::new(); s.mode = MODE_FLIP; s.cfg = [1,1,1,1,1]; clear(&mut s);
    put(&mut s, 6, 0, 3 + 0xc, SIDE_RED, true); // 红已翻司令
    put(&mut s, 5, 0, 8, SIDE_UNKNOWN, false);  // 蓝未翻暗子
    assert!(!junqi_rs::rules::can_move(&s, cell_index(6,0), cell_index(5,0)),
            "未翻暗子不可攻（零业务，仅可翻）");
    // ③ AI 仍应有候选（空移/翻棋），不再 None 卡住（ROUND_22 死锁修复延续）
    let mv = ai_pick(&s, 3);
    assert!(mv.is_some(), "AI 应有候选（空移/翻棋），不应 None 卡住");
    if let Some(m) = &mv {
        assert!(m.to != cell_index(5, 0) || m.is_flip, "AI 不得攻未翻暗子（零业务）");
    }
}

// 分支⑥：无候选返回 None（全空盘）
#[test]
fn c_no_candidate_returns_none() {
    let mut s = State::new(); s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; clear(&mut s);
    assert!(ai_pick(&s, 3).is_none(), "空盘无子可选应返 None");
}

// 分支⑦：用户"直线只能一步吃子"修复——同分真实吃子取更远目标（沿铁路滑到位）
// 红强子 (5,2) 沿 row5 铁路：近敌 (5,3) rank8蓝 与 远敌 (5,0) rank8蓝 同分（材料感知同为 82），
// 中间 (5,1) 空。AI 应优先走到更远的 (5,0)（dist=2 > dist=1），而非就近吃 (5,3)。
#[test]
fn c_equal_score_eat_prefers_farther_target() {
    let mut s = State::new(); s.mode = MODE_LAY; s.cfg = [1,1,1,1,0]; clear(&mut s);
    put(&mut s, 5, 2, 3 + 0xc, SIDE_RED, true); // 红 rank3 在 (5,2)（铁路中线行）
    put(&mut s, 5, 3, 8, SIDE_BLUE, true);       // 近敌 rank8 (5,3)（弱，可吃=82）
    put(&mut s, 5, 0, 8, SIDE_BLUE, true);       // 远敌 rank8 (5,0)，中间 (5,1) 空
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!(mv.from, cell_index(5,2));
    // (5,0) 与 (5,3) 都 82 分：加距离偏好后应取更远的 (5,0)
    assert_eq!(mv.to, cell_index(5,0), "同分吃子应取更远目标，避免一步一挪");
}
