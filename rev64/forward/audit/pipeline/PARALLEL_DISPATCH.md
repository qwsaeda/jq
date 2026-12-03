# 并行派发协议（P4-05，2026-12-03）

orchestrator 用 `subagent` 工具把以下 8 份任务书**并行**派给 8 个 subagent
（每槽位一份 BRIEF_XX.md，互不重叠域）。

| 槽位 | 任务书 | 轮次 |
|---|---|---|
| 1 | BRIEF_96.md | ROUND 96 |
| 2 | BRIEF_97.md | ROUND 97 |
| 3 | BRIEF_98.md | ROUND 98 |
| 4 | BRIEF_99.md | ROUND 99 |
| 5 | BRIEF_100.md | ROUND 100 |
| 6 | BRIEF_101.md | ROUND 101 |
| 7 | BRIEF_102.md | ROUND 102 |
| 8 | BRIEF_103.md | ROUND 103 |

**并行纪律**（AUDIT_CHECKLIST E）：每槽位独立域视角、不硬凑、撤回计入、
P0 只给精确实测。产出写 ROUND_XX.md。

**诚实边界**：并行规模克制（本地有限 subagent，非 MiniMax 2000 量级）；
本协议验证"并行化结构"（≥2 轮并行），不做 99 轮全并行。
