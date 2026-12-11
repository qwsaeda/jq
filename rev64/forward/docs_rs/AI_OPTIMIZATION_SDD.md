# AI 优化 SDD（AI_OPTIMIZATION_SDD）

> 用户 2026-12-10：「游戏规则就是 AI 算法的最基本底线，然后是 SDD 的优化设计实现文档……
> 这种棋牌策略游戏的 AI 算法都没有开源的或论文实现？你这 AI 水平非常的一般，人机一点没有成就感」。
>
> 本文档回答三件事：① 规则基线与 AI 的关系；② 已有文献/开源实现；③ 我们的优化路线图
> （每步：设计 → 判据 → 诚实边界）。**规则唯一真值 = `rules/`（rulelay/ruleflip 原文）**；
> AI 的一切打分项是启发式设计参数（见 `AI_RULES_ALIGNMENT_SDD.md`）。

## 0. 规则 = 底线（不变量）

`ai_pick` 返回的着法**必须**是规则层合法着法：`ai_pick_none_iff_rules_layer_no_move`
（ai_pick None ⟺ 规则层无合法着）。AI 优化**永不**改变规则；只改变"在合法着法里选哪个"。

## 1. 现有算法清单（当前实现）

| 层 | 实现 | 性质 |
|---|---|---|
| 搜索 | negamax + alpha-beta、PVS、LMR、置换表(TT)、迭代加深、aspiration window（OPT-3）、静态搜索(quiescence capture-only)、节点/时间预算 fail-soft | 经典博弈搜索 |
| 根节点 | 占营奖、破和加权、难度分档（depth2/4/5，level4 4× 预算） | 设计参数 |
| 评估 | 材料（位阶序=原文）+ 推进 + 行营/大本营奖励 + PST + 威胁罚 + 挖雷/扛旗/接敌/可动子数 | 混合（位阶=规则；权重=参数） |
| 贪心兜底 | level1 + 深搜失败兜底（行营奖、距离偏好、吃子安全评估） | 启发式 |
| 暗子处理 | 不透视：`ai_score` 暗目标恒 2；翻棋=盲翻（翻后还原）；gen_moves 不展开撞暗子；evaluate 跳过未翻 | 信息不完备处理 |

**能力上限**（诚实）：depth 4–5、线性评估、无信念跟踪、无自对弈学习。弱于人类高手是预期内的。

## 2. 文献与开源（回答"没有开源或论文实现？"）

**有**：

- **军棋/陆战棋**：*Military Chess Game Search Algorithm based on Deep Search*（确定性化 MCTS
  用于中国军棋，含初始信念态生成）；GitHub `victorsongyw/land-battle-chess-game`（minimax+alpha-beta）。
- **暗棋（Chinese Dark Chess）**：CDC 学术研究（含 2011 年左右的期刊论文）+ 课程实现
  `George0828Zhang/chinese-dark-chess-hw`（Negamax / MCTS / Negascout）。
- **不完全信息搜索（通用）**：Kriegspiel MCTS（Ciancarini & Favini, IJCAI 2009）；
  PIMC（Perfect Information Monte Carlo）= 确定性化 + 完全信息搜索取平均，是该类游戏的标准范式。
- **变体复杂度**：*On the complexity of Dark Chinese Chess*（arXiv 2112.02989）。

结论：方向有公开成果可循，我们的差距主要在**搜索深度/评估质量/暗子信念处理**。

## 3. 优化路线图（按性价比排序，每步须有判据）

| ID | 优化 | 设计 | 判据（可复现） | 预期 |
|---|---|---|---|---|
| OPT-1 | **暗子信念跟踪** | 公开信息推剩余暗子多重集（全套 − 已翻明 − 已阵亡），仅用于"危险估计"（敌方强子还剩几枚）；不透视位置 | 单测：多重集守恒 + 不随暗子排列变化（突变偷看→FAIL） | 中 |
| OPT-2 | **根节点 PIMC** | 对根候选着法在 K 份合法确定性化上取平均（K=2-3，预算内） | 强度样本不倒退（30 局硬门禁不输/零送死）+ 不透视判据 | 中高 |
| OPT-3 | **搜索效率** | aspiration window / SEE / 更优 TT 替换策略 | dense 探针节点数下降（确定性数字） | 中 |
| OPT-4 | **评估质量** | 仅在有数据支撑时调整；或自对弈回归调参 | 30 局样本 + 纪律门禁 | 高但风险大 |
| OPT-5 | **难度分档验证** | level4 vs level3 胜率必须 > 50%（否则"4 档"是假的） | 30 局样本 | 质量底线 |

### OPT-5 实测结果（2026-12-10，已执行）

- **实际深度**（dense 探针，`probe_depth_per_level`，生产 400ms 阀）：
  level2=depth2（1189 节点/3ms）、level3=depth3（32768 节点/98ms，节点上限）、
  level4=depth4（126656 节点/400ms，时间阀）。
- **强度样本**（30 局 lvl4 vs lvl3，`level4_not_weaker_than_level3_30`）：**胜2 负1 和27**。
  断言（胜≥负）勉强通过，但**没有清晰区分度**——军棋结构性多和棋 + depth4 的能力上限。
- **实验：放宽 level4 时间阀 ×4（1600ms）** → 实测仍停在 depth4（撞 **节点上限** 131072，
  非时间）。depth5 在稠密局面约需 260 万节点（~8s），不可行 → **回退**，不留无效改动。
- **结论（诚实）**：4 档真实存在（深度 3 vs 4 实测），但最高档对次高档的强度提升在样本内
  不可证明。要真正区分档位需要更强搜索（depth6+/MCTS），属大型项目；当前登记为已知边界。
- ★ **2026-12-11 OPT-3（aspiration window）后重测**：同一 `probe_depth_per_level` 现为
  level2=depth2（1189 节点）、**level3=depth4（18,319 节点 / 58ms）**、**level4=depth5
  （113,226 节点 / 366ms）**。上面"level3 只能 depth3、level4 只能 depth4"的结论已被
  OPT-3 超越；"放宽时间阀仍 depth4（节点上限）"的实验在当时为真，现 depth5 已能在原预算内完成。

## 4. 已做实验与负结果（2026-12-09/10，全部实测，不保留无效改动）

| 实验 | 结果 | 处置 |
|---|---|---|
| 盲翻保留真实 rank（曾登记为"透视"） | **误读**：`apply_flip_blind` 翻后还原暗态；全暗子置换后选着不变 | SDD 已更正；判据 `ai_pick_ignores_hidden_identity`（偷看突变→FAIL） |
| 翻棋分支 expectimax（K=2 确定性化） | 采样值恒等（搜索本就不读暗子）→ 零行为变化、2× 成本 | **回退** |
| 工兵盲撞暗子罚 | 突变存活（暗目标本就 flat 2） | **回退** |
| killer/history 着法排序 | dense 探针 depth2/4 节点数完全相同（131072/1189） | **回退** |
| 自对弈参数调优首轮（9/9 参数键 × ±1 步，100 对/候选） | 全部候选 Elo 下界 ≤ 0（最大点估计 +5.2，CI [−5.2,+15.6]；~93% 和棋）；`mine_clear_bonus=200` CI 全负、`root_camp_bonus_idle=0` 被战术题库拦下 | **不改基线**；详见 PARAM_TUNING_SDD §首轮真实调参 |

## 5. 诚实边界

- 强度样本是行为级统计（30 局），非机械对拍；胜率噪声大，硬门禁用纪律指标（不输/零送死/炸弹纪律）。
- 真机时间预算下 depth5 可能回到 depth4（fail-soft，安全但不更强）。
- 人机成就感 = 难度分档真实有效（OPT-5）+ 搜索/评估质量，需逐步验证，不靠参数堆砌。

### OPT-3 实测结果（2026-12-11）

- **实现**：根节点迭代加深加 aspiration window（`search.rs`；初始窗 = 上轮完整
  分值 ±250）。fail-low 才扩到全窗重搜同一层（TT 界限仍有效，重搜更便宜）；
  fail-high 不重搜——根层每个提升 alpha 的着法都已全窗口重搜为精确值。
- **判据（确定性节点数）**：`opt3_dense_depth4_nodes`（`src/ai/tests.rs`）在稠密探针上
  用固定节点上限搜索，断言 ① depth4 完整节点 ≤ 基线 ② 生产预算（32,768）内 level3
  必须完成 depth4。实测：**58,921 → 18,319 节点（−68.9%）**；窗口 100–400 不敏感
  （18,210–18,319）。
- **强度判据（实际深度，`probe_depth_per_level`）**：level3 **depth3 → depth4**；
  level4 **depth4 → depth5**（均在原 400ms 预算内）。
- **回归**：`cargo test` 全绿（lib 277 passed）、clippy 0 警、战术题库全命中、
  `ai_strength` 纪律门禁 PASS（对 lvl1：胜3 负0 和27，送死 0，炸弹吃子 8 全强子；
  level4 vs level3：胜5 负0 和25）。
- **诚实边界**：30 局胜负数是噪声大的信息性指标（胜率不作硬门禁）；节点数是稠密
  单探针上的确定性数字，换局面幅度会变，但"更少节点换同深度"是结构性收益。
  aspiration 只改窗口，不剪掉任何合法搜索线。

## OPT-4 实施记录（2026-12-11）

- 评估参数已收进 `AiParams`（默认 = 现值，零行为变化），自对弈 A/B + Elo 调参框架落地
  （`tests/param_tuning.rs` / `tests/tactical_bank.rs` / `scripts/tune.py`）。
- 方法、判据、首轮负结果与诚实边界见 `PARAM_TUNING_SDD.md` §实施记录。

## OPT-1 实施记录（2026-12-11）

- 起点：暗棋机会节点语义已在 ROUND_47 实现（`src/ai/mod.rs` flip 段：不窥视、等概率先验、邻接火力启发式）。
- 下一增量：**信念更新**——敌方暗子被翻出/被吃后，从剩余多重集中移除，重算暗格先验分布；
  评估用期望材料替代固定未知值。
- 验证口径（不可跳）：`cargo test --lib ai_`（规则判据）+ `cargo test --release --lib ai_strength -- --ignored`（30 局强度，胜率信息性、硬门禁=不输+零送死+炸弹零弱子吃）。
