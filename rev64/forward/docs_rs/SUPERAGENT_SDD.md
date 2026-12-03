# 军棋正向开发 · 超智体（Superagent）编排 SDD —— 整体 SDD

> **定位**：本文是**编排层整体 SDD**（用户 2026-12-03 指令"我们少了一个 superagent 层面的协调，
> 要有一个整体 SDD 和拆分 SDD 一点一点啃、反反复复打磨"）。
> 回答"有没有新方法论"——**有**，就是**超智体层次化编排**。
> 本文定义：orchestrator 协调模型 + 片段分解 + 迭代回路 + 诚实边界。
> **拆分 SDD** = 每个可啃片段一份（`SUPERAGENT_SPLIT_P*.md`），从本文派生。
> 依据口径：原版解包业务资源（`spak_res/`）+ 正向规格文档（`docs_rs/`）+ 正向源码
> （`src_rs_rust/`）。本文为**方法论文档**，不改代码；改代码的判据走各拆分 SDD。

## 0. 结论（TL;DR）

1. **我们缺的不是"规格"，是"编排"**。SDD_WORKFLOW 已有每模块规格 + 门禁，但缺
   **整体分解 → 派发 sub-agents → 结果整合 → 迭代打磨** 的 orchestrator 层。
2. **superagent 模式有明确出处**（§2），我们把它**落到本地**：orchestrator = 主会话
   （持全局上下文 + AGENTS + 文档路由），sub-agents = `subagent` 工具（explore/general），
   片段 = 可啃的拆分 SDD。**规模小**（不是 2000，是有限个），但**结构同构**。
3. **第一口啃从最强靶子开始**：**P1 规则层 + P2 事件层是双强靶子**（机械可对拍）——
   P1 = `SPEC_RULES` 条款 → 实现 → 判据 → `spec_trace_check` 门禁；
   P2 = `evtest`（Rust 事件契约判据，规则层产出 `Ev`）+ 7 码名级断言 + spec_trace。
   符合"有靶子的领域方法可迁移"。
4. **诚实边界**（§7）：UI/渲染/AI 层**没有**干净对拍靶子 → 这些片段只能行为级/视觉级判据，
   不许伪装成机械对拍；MiniMax 数字自述未核验、材料已销毁，不引为基准。

## 1. 问题：我们缺 orchestrator 层

现状（已有）：`SPEC_RULES.md`（规则正本）+ `SPEC_HUMAN_PLAY.md`（实现规格）+
`AI_INTELLIGENCE_IMPROVEMENT.md`（AI 专项）+ `spec_trace_check.py`（门禁）+
`adversarial_audit_pipeline.sh`（99 轮×100 候选）+ `game_dev_pipeline.sh`（G0-G7）。

缺失（本 SDD 补）：**把一个目标分解成可啃片段、按片段派发独立子任务、收结果整合、
不齐回改再对拍、反复打磨**的编排层。即：规格是"每模块一份"，编排是"怎么把整件事
切成片 + 怎么调度 + 怎么迭代"——后者我们从来没有。

## 2. superagent 模式（论文出处）

**定义**：中心 orchestrator 直接对接需求 → 把复杂目标分解为有界子任务 → 委派专门化
sub-agents 独立推理 → 结果交回 orchestrator 整合 → 按需派后续或完成。控制集中，
认知模块化。

| 出处 | 要点 |
|---|---|
| AgentOrchestra（arXiv 2506.12508） | 层次化多智能体框架，通用任务求解 |
| Practitioner's Guide（Pattern 2） | 层次化编排 = orchestrator 委派有界子任务给 specialized sub-agents，控制回传 |
| Salesforce Superagents | central agent 作 project manager：分解 + 委派 + 拥有整体结果 |
| Google scaling（180 配置） | 智能体系统的**定量扩展原则**（多≠一定好，规模有代价） |

**关键**：Google 那篇的"规模有代价"很重要——不是 agent 越多越好，MiniMax 的 2000 是
**规模放大**，我们本地是**结构同构、规模克制**。

## 3. 我们的编排模型

| 角色 | 我们（本地） | MiniMax（自述） |
|---|---|---|
| Orchestrator | **主会话**（持全局上下文 + AGENTS + 路由） | 未公开内部模型编排 |
| Sub-agents | `subagent` 工具（explore/general，有限个） | 2000 个子智能体会话 |
| 任务分解 | **拆分 SDD**（`SUPERAGENT_SPLIT_P*.md`） | 模型自己切分 |
| 对拍 | 差分测试（规则/事件层） | 差分测试（工具输出） |
| 迭代 | SDD 工作流循环（先规格→实现→判据→门禁） | 验证器反馈采样 |

**协调回路**（orchestrator 职责）：
```
分解整体目标 → 按拆分 SDD 派发片段 → sub-agent 独立啃片段（啃=对拍+回改）
   → 收结果 → 整合（是否推进到下一片段？）→ 不齐 → 回改再对拍 → 齐 → 推进
   → 反反复复打磨（每个片段过 G0-G7 + 门禁）→ 下一片段
```

## 4. 片段分解（可啃清单）

| 片段 | 拆分 SDD | 靶子强度 | 对拍手段 |
|---|---|---|---|
| P1 规则层差分靶子 | `SUPERAGENT_SPLIT_P1_RULES.md` | **强**（机械可对拍） | SPEC_RULES 条款→判据→spec_trace_check | ✅ 完成（2026-12-03，ROUND_1+2） |
| P2 事件层机械对拍 | `SUPERAGENT_SPLIT_P2_EVENT.md` | **强**（机械可对拍） | evtest（Rust 移植 `evverify` 断言）+ 事件契约断言 + spec_trace | ✅ 完成（2026-12-03，ROUND_1：EV_FLIP 覆盖/73 名表逐名/声明更正） |
| P3 存档/复盘 round-trip | `SUPERAGENT_SPLIT_P3_SAVE.md` | 中（读写一致性对拍） | 存档写入→读回→一致性断言 | ✅ 完成（2026-12-03，ROUND_1：enter_base 语义/全字段等价/模式非默认） |
| P4 并行对抗审计 | `SUPERAGENT_SPLIT_P4_AUDIT.md` | 中（反馈环） | sub-agent 并行派发 + 撤回/实锤分类 | ✅ 完成（2026-12-03，ROUND_1：--parallel 并行化/--verify 深度校验/域数更正） |
| P5 AI 层（弱靶子） | `SUPERAGENT_SPLIT_P5_AI.md` | **弱**（无干净对拍） | 行为级判据（ai_rules / ai_strength）+ 诚实边界 | ✅ 完成（2026-12-03，ROUND_1：行为级标注/参数标注/强度联动声明） |

**排序原则**：先啃**强靶子**（P1/P2，机械可对拍），再中（P3/P4），最后弱（P5，只做
行为级判据，不伪装机械对拍）。这符合"有靶子的领域方法可迁移；没靶子=自信说法"。

## 5. 迭代回路（反反复复打磨）

每片段内部循环（这就是"啃"的机制）：
```
① 读第一手依据（rulelay/ruleflip / 原版 UI / 事件契约）
② 拆分 SDD 增/改条款（ID + 原文 + 实现 + 判据 + 状态）   ← 先规格
③ sub-agent 啃：实现 + 判据（不变量，非常数）            ← 再实现
④ 对拍：spec_trace_check / evtest（Rust 事件契约判据）/ cargo test  ← 判据
⑤ 不齐 → 回 ③（回改再对拍）；齐 → 门禁（clippy -D + 全流程）→ 推进
```
**顺序不可颠倒**（先改实现再补规格 = 回到"我写实现我写断言"闭环，见 SDD_WORKFLOW §4）。

## 6. 门禁与判据

- **本层门禁**：每个拆分 SDD 必须能被 `spec_trace_check.py` 追溯（锚点真实存在 /
  测试被引用 / 章节有追溯行 / 状态合法 / ❓ 已登记）。
- **防假绿三型**（管道吞码 / 判据恒真 / 静默降级）沿用 CODE_STYLE §9——sub-agent 返回
  "PASS" 必须能指到具体可执行判据，不许"自信的说法"。
- **判据质量红线**（SDD_WORKFLOW §5）：断言不变量（序关系/支配关系/单调性），
  不复述常数、不恒真。

## 7. 诚实边界

1. **规模克制**：本地 sub-agent 是有限个，**不是** MiniMax 的 2000。结构同构 ≠ 规模同等。
   我们不宣称能复现 2000 会话，只宣称"编排结构落地 + 最强靶子先啃"。
2. **靶子分层**：UI/渲染/AI 层无干净对拍 → 片段 P5 只做行为级判据，**不许伪装机械对拍**。
   "无靶子的领域，再多智能体也只是自信的说法"——这条对我们同样成立。
3. **对方自述未核验**：MiniMax 数字（200 万行 / 70%→94% / 宿主替换成功）为自述、
   材料已销毁、未独立核验。**不引为基准**，只引其方法论（差分测试 + 层次化编排）。
4. **本层不改代码**：本文定义架构；实际改动与判据在各拆分 SDD，按 SDD_WORKFLOW 流程走。

## 8. 来源与可复算

| 事实 | 来源 | 可复算 |
|---|---|---|
| superagent = 中心 orchestrator 分解+委派+整合 | AgentOrchestra / Practitioner's Guide / Salesforce | ✅ 概念层面 |
| 规模有代价，多≠一定好 | Google scaling（180 配置） | ✅ 论文 |
| MiniMax 2000 会话 / 200 万行 / 宿主替换成功 | MiniMax 11-28 博客 | ❌ 自述，材料已销毁 |
| 差分测试=把判断权交给可执行结果 | 同上 | ✅ 方法层面 |
| 我们编排结构（orchestrator=主会话，subagent=工具） | 本文 | ✅ 本工作区 |
