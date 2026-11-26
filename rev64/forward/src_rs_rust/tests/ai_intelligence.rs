//! ai_intelligence — AI 智力改进回归判据（2026-11-26 用户指正"AI 智力差"）。
//!
//! 旧 ai_score 扁平评分（所有吃子 1000 / 同级 900 / 炸弹 800）被证明导致：
//!   ① 拿炸弹打排长（浪费）② 无脑同级互杀（亏子）③ 不区分受害方价值
//!   （司令吃排长 vs 排长吃司令同分）④ 贪心单步无落点安全（挂子）。
//! 本文件构造具体局面断言 ai_pick/ai_score 选着符合【材料价值感知】改进语义，
//! 任何把这些缺陷改回去的改动都会使本测试 FAIL（防复发）。
use junqi_rs::ai::{ai_pick, ai_score};
use junqi_rs::state::{Cell, Rank, Side, MODE_LAY, SIDE_BLUE, SIDE_RED, State};

fn mk(side: Side, rank: u8, cell: usize, st: &mut State) {
    st.cells[cell] = Cell { rank: Rank(rank), side, revealed: true };
}

fn lay(st: &mut State) {
    st.mode = MODE_LAY;
    st.cfg = [1, 1, 1, 1, 0]; // 明棋
    st.turn = SIDE_RED;
}

/// ① 炸弹不得浪费在低价值子（排长）上——应改走空移/其他。
#[test]
fn bomb_not_wasted_on_common() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 8, 30, &mut s); // 蓝排长 (6,0) 相邻
    let mv = ai_pick(&s, 3).unwrap();
    assert!(!(mv.from == 35 && mv.to == 30), "AI 不应浪费炸弹打排长（选 {}->{}）", mv.from, mv.to);
}

/// ② 同级不得无脑互杀（亏子）——当存在【明确更优】的材料净得吃子时，AI 应选吃子
///   而非同级互杀。★ 2026-11-26 深搜：旧位置（红 rank5 被 pin 在 35，唯一前进=互杀）
///   下互杀其实是最优（其余全是撤退，退让更亏）——旧"avoid mutual"断言是单步贪心
///   的近视。改用【红 rank3 可安全吃蓝 rank8】的局面：互杀(35->30,净0) vs 吃子
///   (40->45,净得>0) → 深搜应选吃子。任何把深搜改回近视的改动都会 FAIL。
#[test]
fn equal_rank_not_mutual() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 5, 35, &mut s);  // 红团长 (7,0)
    mk(SIDE_BLUE, 5, 30, &mut s); // 蓝团长 (6,0) 相邻——同级互杀候选（35->30）
    mk(SIDE_RED, 3, 40, &mut s);  // 红师长 (8,0)
    mk(SIDE_BLUE, 8, 45, &mut s); // 蓝排长 (9,0) 相邻——红可安全吃（40->45，净得）
    let mv = ai_pick(&s, 3).unwrap();
    assert!(!(mv.from == 35 && mv.to == 30), "同级互杀(净0)非最优，应选材料净得吃子（选 {}->{}）", mv.from, mv.to);
}

/// ③ 评分表：炸弹打排长=-40（材料倒挂）、同级=1（低于空移2）、空移=2。
#[test]
fn score_material_values() {
    assert_eq!(ai_score(10, 8, true), Some(-40), "炸弹打排长=-40（宁可不打）");
    assert_eq!(ai_score(5, 5, true), Some(1), "同级互杀=1（低于空移2）");
    assert_eq!(ai_score(5, 0, true), Some(2), "空移 2");
    // 材料感知：排长吃司令（净得高）远高于司令吃排长（浪费）
    // rank8(排长,70) 吃 rank1... 8>1 送死；rank1(司令,300) 吃 rank8(排长,70)=100+70-120=50
    // rank8 不能吃 rank1，故用"军长吃师长(220) vs 军长吃排长(70)"证明材料感知
    assert!(ai_score(2, 3, true).unwrap() > ai_score(2, 8, true).unwrap(),
        "军长吃师长(220) 应高于军长吃排长(70)：{:?} vs {:?}", ai_score(2,3,true), ai_score(2,8,true));
}

/// ④ 同一攻击方两个可吃目标（不同价值、等距）→ 选高价值受害方（材料感知）。
#[test]
fn material_efficiency_prefers_expensive_victim() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 2, 30, &mut s);  // 红军长 (6,0)
    mk(SIDE_BLUE, 8, 25, &mut s); // 蓝排长 (5,0) 距离1，价值70
    mk(SIDE_BLUE, 3, 35, &mut s); // 蓝师长 (7,0) 距离1，价值220
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!(mv.from, 30, "军长走子");
    assert_eq!(mv.to, 35, "材料感知：军长应吃【师长】(220) 而非【排长】(70)，to={}", mv.to);
}

/// ⑤ 落点安全：吃完会被对方白吃（挂子）→ 避开。
#[test]
fn safety_avoid_hanging() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 3, 30, &mut s);  // 红师长 (6,0)
    mk(SIDE_BLUE, 8, 25, &mut s); // 蓝排长 (5,0) 可吃
    mk(SIDE_BLUE, 2, 20, &mut s); // 蓝军长 (4,0) —— 吃完后可白吃红师长（挂子威胁）
    let mv = ai_pick(&s, 3).unwrap();
    assert!(!(mv.from == 30 && mv.to == 25), "AI 不应吃排长后送师长（挂子），选 {}->{}", mv.from, mv.to);
}

/// ⑥ 对照：无挂子威胁时 AI 应正常吃。
#[test]
fn safety_control_eat_when_safe() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 3, 30, &mut s);  // 红师长 (6,0)
    mk(SIDE_BLUE, 8, 25, &mut s); // 蓝排长 (5,0) 可吃，无守卫
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (30, 25), "无挂子威胁时 AI 应正常吃排长");
}

/// ⑦ ★ 2026-11-26 多步搜索（negamax，用户指正"AI 仍是贪心单步"）——
///   3-ply 赢交换序列：贪心(1-ply+exchange_adjust) 只模拟一步反吃 → 判"挂子"退让；
///   深搜(depth3) 看到全链【吃排长(+70)→军长吃回(−220)→司令吃军长(+260)】净+110 赢交换，
///   应主动【清开 工兵 挡路】以启用该交换（10→15 司令吃掉挡路 工兵，让司令能接应）。
///   ★ 这是单步贪心【无法】做到的战术（1-ply 看不到第 2/3 步），改回单步即 FAIL。
#[test]
fn deep_search_finds_3ply_exchange() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 3, 30, &mut s);  // 红师长 (6,0)
    mk(SIDE_BLUE, 8, 25, &mut s); // 蓝排长 (5,0)
    mk(SIDE_BLUE, 2, 20, &mut s); // 蓝军长 (4,0) 保护 25（可吃回）
    mk(SIDE_RED, 1, 10, &mut s);  // 红司令 (2,0)
    mk(SIDE_BLUE, 9, 15, &mut s); // 蓝工兵 (3,0) 挡路（司令 10→20 被 15 挡）
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (10, 15),
        "深搜应清挡路工兵以启用3-ply赢交换（贪心只会退让 30->55），实际选 {}->{}", mv.from, mv.to);
}
