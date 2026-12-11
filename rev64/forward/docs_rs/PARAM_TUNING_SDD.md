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

## 实施记录（2026-12-11）

### 落地清单（`rev64/forward/src_rs_rust/`）
| 文件 | 作用 |
|---|---|
| `src/ai/params.rs` | `AiParams`（9 参数，`BASELINE` 直接引用原评估常量 = 零行为变化）+ thread-local 注入（`set_params`/`with_params`/`current_params`）+ `k=v,k=v` 解析 + JSON |
| `src/ai/evaluate.rs` / `src/ai/greedy.rs` | 评估读取注入参数（dig_k/hunt_k/mine_clear_bonus/worker_k/flag_threat_dist1..3/root_camp_bonus_idle/flip_explore_k）；规则层不动 |
| `tests/common/mod.rs` | 自对弈驱动（开局/推进/终局/统计）：每步按行棋方注入参数，先验 `ai_pick None ⟺ 规则层无合法着`，累计可避免送死/炸弹吃弱子；`ai_strength.rs` 复用同一驱动与纪律口径 |
| `tests/param_tuning.rs` | `#[ignore]` A/B 框架：同种子染色互换（候选蓝/基线红 → 候选红/基线蓝），每对 1 分（胜 1 / 和 0.5 / 负 0），Bradley-Terry Elo + bootstrap 95% CI，输出单行 `PARAM_TUNING_JSON` |
| `tests/tactical_bank.rs` | 9 个已修缺陷局面（送死×2 / 炸弹撞弱子×3 / 炸弹该炸强子×2 / 有营不占 / 被压制逃命 / 工兵挖雷），候选参数下必须全命中 |
| `scripts/tune.py` | 坐标下降：战术题库 → A/B 评分 → 独立复算 Elo 并与 Rust 对账 → **Elo 下界 > 0 且门禁通过**才接受，否则回退；结果写 `target/param_tuning_result.json` |

### 运行方式
```bash
cd rev64/forward/src_rs_rust
# 单候选（1 对 = 2 局）：
JQ_AI_PARAMS="dig_k=10,hunt_k=8" JQ_TUNE_PAIRS=4 \
  cargo test --release --test param_tuning -- --ignored --nocapture
# 坐标下降（真实调参建议 --release + 大 --pairs）：
python3 scripts/tune.py --pairs 100 --release
# 战术题库（默认基线）：
cargo test --test tactical_bank
```

### 判据落地
- `param_tuning_ab_framework_runs` → `tests/param_tuning.rs::param_tuning_ab_framework_runs`（1 对即 2 局，产出 JSON 分数；实测 debug 下 1 对 ~10s）。
- `candidate_never_breaks_rules` → 驱动每步断言 `ai_pick None ⟺ rules_has_move`（违反即 `rules_violations>0`，测试 FAIL；JSON 先输出便于定位）。
- `discipline_gates_hold` → 驱动累计可避免送死 / 炸弹吃弱子，非 0 即 FAIL（与 `ai_strength` 同口径）。
- `tactical_bank_all_pass` → `tests/tactical_bank.rs::tactical_bank_all_pass`；tune.py 在评分前先跑。

### 首轮实测与负结果（不假绿）
- `cargo test --lib`：276 全绿（新增 5 条参数层判据，含"注入是活的"：同一局面 `dig_k=0` 与默认评估差值 = `12×14`）。
- 冒烟：`tune.py --pairs 1 --rounds 1 --keys dig_k --max-evals 2` → `dig_k±4` 均为 2 和、Elo 0、下界 0 → **拒绝回退**。1 对样本 CI 退化，只能证明框架闭环，**不能**据此说 `dig_k` 无优化空间；真实结论需大样本。
- 默认参数 = 原常量（`AiParams::BASELINE` 引用原常量，`baseline_default_matches_legacy_values` 锁定），未调参时行为零变化。

### 首轮真实调参（release，level2，100 对/候选 = 200 局，2026-12-11）
命令：`python3 scripts/tune.py --pairs 100 --release --rounds 1 --keys dig_k,hunt_k,worker_k,flag_threat_dist1 --max-evals 8`
（每候选先过战术题库，全部命中；纪律门禁全部 0 违规。）

| 参数 | Δ | Elo 差 | 95% CI | 胜/和/负 | 结论 |
|---|---:|---:|---:|---:|---|
| dig_k | +4 | −6.9 | [−17.4, +3.5] | 6/184/10 | 拒绝（下界≤0） |
| dig_k | −4 | +5.2 | [−5.2, +15.6] | 9/185/6 | 拒绝（下界≤0） |
| hunt_k | +2 | +1.7 | [−10.4, +12.2] | 6/189/5 | 拒绝 |
| hunt_k | −2 | −8.7 | [−19.1, +1.7] | 5/185/10 | 拒绝 |
| worker_k | +20 | −5.2 | [−13.9, +3.5] | 4/189/7 | 拒绝 |
| worker_k | −20 | −1.7 | [−10.4, +6.9] | 7/185/8 | 拒绝 |
| flag_threat_dist1 | +300 | 0.0 | [0.0, 0.0] | 7/186/7 | 拒绝（无净效应） |
| flag_threat_dist1 | −300 | 0.0 | [0.0, 0.0] | 7/186/7 | 拒绝（无净效应） |

**结论**：无候选满足"Elo 下界 > 0"，按协议**不晋级**（不跑 400 对确认阶段）、**不改基线**。
和棋占 ~93%（信息量低），100 对只能排除中/大效应；点估计最大的 `dig_k−4`（+5.2 Elo）
下界仍为负。要真正检出小改进需更决定性的对局（更深搜索/降和棋率）或数千对样本，
这也印证 SDD 的诚实边界：参数调优不能突破搜索深度地平线。

第二轮（剩余 5 键，同命令换 `--keys root_camp_bonus_idle,flag_threat_dist2,flag_threat_dist3,mine_clear_bonus,flip_explore_k`）：

| 参数 | Δ | Elo 差 | 95% CI | 结论 |
|---|---:|---:|---:|---|
| root_camp_bonus_idle | +3 | −5.2 | [−13.9, +3.5] | 拒绝 |
| root_camp_bonus_idle | −3 | — | — | **战术题库 FAIL**（`camp_first_when_idle`）→ 拒绝 |
| flag_threat_dist2 | ±150 | 0.0 / −1.7 | [0,0] / [−5.2,0] | 拒绝（无净效应） |
| flag_threat_dist3 | ±100 | 0.0 | [0,0] | 拒绝（无净效应） |
| mine_clear_bonus | +50 | +3.5 | [−5.2, +12.2] | 拒绝 |
| mine_clear_bonus | −50 | **−10.4** | **[−19.1, −3.5]** | 拒绝（CI 全负：基线 250 明确优于 200） |
| flip_explore_k | +10 / −10 | −3.5 / +3.5 | 均跨 0 | 拒绝 |

**参数空间结论（9/9 键已扫）**：无任何候选达到晋级线 → 保持基线。
两条有价值的旁证：① `root_camp_bonus_idle=0` 被战术题库当场拦下（题库不是装饰）；
② `mine_clear_bonus=200` 的 CI 全在 0 以下，是唯一"数据明确支持现值"的参数。
其余键的 CI 均跨 0 = 100 对样本无法区分，既不能说更好也不能说更坏（不假绿）。
