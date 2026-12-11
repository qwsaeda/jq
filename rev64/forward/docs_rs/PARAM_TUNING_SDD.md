# 自对弈参数调优 SDD（2026-12-11）

## 目标
在不动规则层、不引入神经网络的前提下，用 A/B 自对弈 + Elo 拟合调优评估参数，使 AI 可测地变强。

## 不可违反的约束
- 规则层是底线：任何参数组合下 `ai_pick_none_iff_rules_layer_no_move` 必须通过。
- 纪律硬门禁（来自 ai_strength 口径）：不输、零可避免送死、炸弹零弱子吃。
- 战术题库必须全部命中（已知最佳着不许因调参丢失）。
- 每个候选参数集必须有 A/B 对局证据，不许"调参→快照→假绿"。

## 参数空间（首轮，全部来自评估函数）
ROOT_CAMP_BONUS_IDLE / WORKER_K / HUNT_K / DIG_K / FLAG_THREAT_DIST1..3 / MINE_CLEAR_BONUS / FLIP_EXPLORE_K

## 评估协议
1. 基准版本 = 当前 main 的 AI（baseline）。
2. 候选 = 基线 ± 参数扰动。
3. A/B 对弈：同种子同布局，候选持蓝/基线持红，然后染色互换；每对局计 1 分（胜=1，和=0.5，负=0）。
4. 样本量：先 100 局粗筛（±0.1 分差可检出），晋级者 400 局（Elo 置信区间 < 40）。
5. 拟合 Bradley-Terry → Elo 差及 95% 置信区间。
6. 晋级条件：Elo 差 > 0 且下界 > 0；否则回退。

## 判据
- `param_tuning_ab_framework_runs`：框架可跑通 1 局并产出分数。
- `candidate_never_breaks_rules`：任意候选下规则底线判据通过。
- `discipline_gates_hold`：纪律三硬门禁对每个候选生效。
- `tactical_bank_all_pass`：战术题库全命中。
- 最终接受：Elo 下界 > 0 且纪律与题库不退化。

## 实施步骤
1. 从 tests/ai_strength.rs 抽对弈驱动（开局/推进/终局判定/统计）。
2. 参数注入：把常量改为可配置（`AiParams` 结构，默认值 = 现值，零行为变化）。
3. 写 tests/param_tuning.rs（#[ignore]）：--param k=v 形式接受候选，输出 JSON 分数。
4. 写 scripts/tune.py：坐标下降/CMA-ES 调用 cargo test，汇总 Elo。
5. 战术题库：tests/tactical_bank.rs，每项 = 局面 + 期望着法/禁着。

## 诚实边界
- Elo 差在 100 局内只能检出粗差异，小改动可能需要数千局。
- 和棋占比高会压低信息量（军棋 70 步判和）。
- 参数调优不能突破搜索深度地平线（depth4 看不到多步组合），真正的量级提升仍需 MCTS/PIMC。
