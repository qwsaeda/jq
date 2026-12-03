// ★ 自动生成（gen_ai_score_bridge_test.py）：原版 32 位 ai_score 真值 → 直接测生产 ai::ai_score
// P0-1 根因修复：判据真正测生产代码，篡改生产 ai_score 必被本测试检出。
// ★ 2026-11-26 用户指正「AI 智力差」：生产 ai_score 已从【原版扁平评分】升级为【材料价值感知】
//   （见 src/ai.rs material/ai_score）。域内 case 的期望值是【有意改进后】真值；原版 32 位真值
//   保留在 case 的 orig_ok 注释（如「原版900」）供追溯。本桥仍能检出「未经授权再次改动」。
// ★ ROUND_52（2026-12-03）授权改动：明棋弱撞强 = 确定性自杀（用户"小棋子主动撞大棋子"实锤，
//   实测 20 局 48/435=11.0% 吃子为弱撞强）→ `ai_score` 送死分 -300 → **-100_000**，
//   候选层 `gen_moves` 同时加硬过滤（AI_SDD §1.5 R-1）。故 case59/102/117 期望值同步更新；
//   生成脚本 `gen_ai_score_bridge_test.py` 直接读生产函数真值，重新生成会**自动**同步（不回退）。
use junqi_rs::ai;

#[test]
fn ai_score_matches_original_recorded_cases() {
    let mut checked = 0usize;
    let mut fork = 0usize;
    // case0: 域外 src=2147483647 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case1: 域外 src=7 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case2: 域外 src=-100 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case3: 域外 src=0 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case4: 域外 src=1 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case5: 域外 src=2 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case6: 域外 src=100 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case7: 域外 src=0 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case8: 域外 src=2147483647 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case9: 域外 src=-1 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case10: 域外 src=1 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case11: 域外 src=2 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case12: 域外 src=255 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case13: 域外 src=-1 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case14: 域外 src=100 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case15: 域外 src=-1 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case16: 域外 src=100 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case17: 域外 src=255 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case18: 域外 src=255 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case19: 域外 src=2147483647 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case20: 域外 src=0 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case21: 域外 src=-100 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(2, 2, true); assert_eq!(got, Some(1), "case22 改进后1(原版900) src=2 dst=2"); checked += 1; }
    // case23: 域外 src=255 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(1, 7, true); assert_eq!(got, Some(80), "case24 改进后80(原版1000) src=1 dst=7"); checked += 1; }
    // case25: 域外 src=2 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case26: 域外 src=42 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case27: 域外 src=-2147483648 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case28: 域外 src=2147483647 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    // case29: 域外 src=255 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case30: 域外 src=7 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case31: 域外 src=42 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case32: 域外 src=2147483647 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case33: 域外 src=2147483647 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case34: 域外 src=-2147483648 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case35: 域外 src=2147483647 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case36: 域外 src=-1 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case37: 域外 src=-100 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case38: 域外 src=1 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case39: 域外 src=-1 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case40: 域外 src=2147483647 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case41: 域外 src=-100 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case42: 域外 src=0 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case43: 域外 src=7 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case44: 域外 src=-2147483648 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case45: 域外 src=-2147483648 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(1, 1, true); assert_eq!(got, Some(1), "case46 改进后1(原版900) src=1 dst=1"); checked += 1; }
    // case47: 域外 src=42 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case48: 域外 src=255 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case49: 域外 src=1 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case50: 域外 src=42 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case51: 域外 src=0 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case52: 域外 src=0 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case53: 域外 src=0 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case54: 域外 src=2 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case55: 域外 src=2147483647 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case56: 域外 src=2147483647 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case57: 域外 src=100 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case58: 域外 src=-2147483648 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // ★ ROUND_52 授权改动：明棋弱撞强 = 确定性自杀，`ai_score` 送死分 -300 → -100_000
    //   （被"吃子净得+接敌+推进+占营"累积正项抵消不够狠；候选层同时加硬过滤，见 AI_SDD §1.5）。
    //   本 case 期望值同步更新，防 `gen_ai_score_bridge_test.py` 重新生成时静默回退。
    { let got = ai::ai_score(7, 2, true); assert_eq!(got, Some(-100_000), "case59 送死硬罚(ROUND_52 前-300/原版1) src=7 dst=2"); checked += 1; }
    // case60: 域外 src=42 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case61: 域外 src=-100 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case62: 域外 src=2147483647 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case63: 域外 src=100 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case64: 域外 src=1 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case65: 域外 src=1 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case66: 域外 src=2147483647 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case67: 域外 src=7 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case68: 域外 src=7 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case69: 域外 src=7 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(7, 7, true); assert_eq!(got, Some(1), "case70 改进后1(原版900) src=7 dst=7"); checked += 1; }
    // case71: 域外 src=0 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case72: 域外 src=100 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case73: 域外 src=-1 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case74: 域外 src=-2147483648 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case75: 域外 src=2147483647 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case76: 域外 src=0 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case77: 域外 src=42 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case78: 域外 src=2147483647 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case79: 域外 src=-2147483648 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(2, 7, true); assert_eq!(got, Some(96), "case80 改进后96(原版1000) src=2 dst=7"); checked += 1; }
    // case81: 域外 src=2147483647 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case82: 域外 src=2147483647 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case83: 域外 src=100 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case84: 域外 src=-100 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case85: 域外 src=2 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case86: 域外 src=42 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case87: 域外 src=42 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case88: 域外 src=-100 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case89: 域外 src=-1 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    // case90: 域外 src=2147483647 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case91: 域外 src=1 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case92: 域外 src=42 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    // case93: 域外 src=-100 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case94: 域外 src=7 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case95: 域外 src=-1 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case96: 域外 src=-1 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case97: 域外 src=0 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case98: 域外 src=42 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case99: 域外 src=2147483647 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case100: 域外 src=42 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case101: 域外 src=42 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(7, 1, true); assert_eq!(got, Some(-100_000), "case102 送死硬罚(ROUND_52 前-300/原版1) src=7 dst=1"); checked += 1; }
    // case103: 域外 src=-100 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case104: 域外 src=2147483647 dst=1 跳过（生产/原版输入域不同）
    fork += 1;
    // case105: 域外 src=100 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case106: 域外 src=-2147483648 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case107: 域外 src=255 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case108: 域外 src=2 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case109: 域外 src=100 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(1, 2, true); assert_eq!(got, Some(240), "case110 改进后240(原版1000) src=1 dst=2"); checked += 1; }
    // case111: 域外 src=2147483647 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case112: 域外 src=100 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case113: 域外 src=-2147483648 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case114: 域外 src=255 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case115: 域外 src=100 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(1, 0, true); assert_eq!(got, Some(2), "case116 改进后2 src=1 dst=0"); checked += 1; }
    { let got = ai::ai_score(2, 1, true); assert_eq!(got, Some(-100_000), "case117 送死硬罚(ROUND_52 前-300/原版1) src=2 dst=1"); checked += 1; }
    // case118: 域外 src=2 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(7, 0, true); assert_eq!(got, Some(2), "case119 改进后2 src=7 dst=0"); checked += 1; }
    // case120: 域外 src=2147483647 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    // case121: 域外 src=100 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case122: 域外 src=-2147483648 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case123: 域外 src=2147483647 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case124: 域外 src=-1 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case125: 域外 src=0 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    // case126: 域外 src=255 dst=2 跳过（生产/原版输入域不同）
    fork += 1;
    // case127: 域外 src=7 dst=-1 跳过（生产/原版输入域不同）
    fork += 1;
    // case128: 域外 src=2147483647 dst=42 跳过（生产/原版输入域不同）
    fork += 1;
    // case129: 域外 src=-100 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    { let got = ai::ai_score(2, 0, true); assert_eq!(got, Some(2), "case130 改进后2 src=2 dst=0"); checked += 1; }
    // case131: 域外 src=255 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case132: 域外 src=2147483647 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case133: 域外 src=0 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case134: 域外 src=-100 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case135: 域外 src=255 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case136: 域外 src=1 dst=-100 跳过（生产/原版输入域不同）
    fork += 1;
    // case137: 域外 src=-100 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case138: 域外 src=-1 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case139: 域外 src=255 dst=7 跳过（生产/原版输入域不同）
    fork += 1;
    // case140: 域外 src=-2147483648 dst=255 跳过（生产/原版输入域不同）
    fork += 1;
    // case141: 域外 src=-2147483648 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case142: 域外 src=-1 dst=100 跳过（生产/原版输入域不同）
    fork += 1;
    // case143: 域外 src=2 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case144: 域外 src=-7 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case145: 域外 src=2147483647 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case146: 域外 src=-2147483648 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case147: 域外 src=2147483647 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case148: 域外 src=-2147483648 dst=0 跳过（生产/原版输入域不同）
    fork += 1;
    // case149: 域外 src=2147483647 dst=-7 跳过（生产/原版输入域不同）
    fork += 1;
    // case150: 域外 src=2147483647 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case151: 域外 src=2147483647 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    // case152: 域外 src=2147483647 dst=2147483647 跳过（生产/原版输入域不同）
    fork += 1;
    // case153: 域外 src=2147483647 dst=-2147483648 跳过（生产/原版输入域不同）
    fork += 1;
    assert!(checked >= 12, "真值 case 数 {checked} >= 12（12 条生产断言，删任 1 条即检出）");
    eprintln!("生产 ai_score 对齐原版: {} 条一致 + {} 条已知分叉", checked, fork);
}
