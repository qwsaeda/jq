# 规则层 turn 切换改动对抗审计台账（ROUND_52d，2026-12-03）

> 任务：审计 ROUND_52b（commit `d91049d2`）对 `rules.rs` `try_move` 扛旗分支
> 新增 `st.turn = me.opposite()`（rules.rs:618）的副作用——这是核心规则改动，
> 可能影响终局判定、事件流、动画、存档恢复。
> 范围：同 commit 的 `ai.rs` `flag_win_threat`/`flag_threat_of` 分流、`bs=i32::MIN`
> 软锁修复、`ai_strength` 断言修正的交叉影响。
> 纪律：不硬凑、撤回计入、P0 只给精确实测、判据空转单独成节、突变实验为判据真假
> 唯一客观口径。

## 0. 结论

| 维度 | 结果 |
|---|---|
| 改动正确性 | **正确**（意图达成，判据非空转） |
| P0/P1 回归 | **0 项**（无消费点依赖旧行为） |
| P2 发现 | 4 项（3 预先存在 / 1 测试补强建议） |
| 撤回 | 0 项（未误报） |
| 已修复 | 发现 1（quiescence 终局 MATE）+ 发现 4（扛旗 turn 契约钉死） |

**总判定**：ROUND_52b 的 turn 切换改动**无回归**——唯一消费点 `terminal` 判胜方向
已被该改动**修正**（修复前从 mover 视角取负 = AI 视扛旗为输）。审计发现 2 项 P2
值得修（quiescence 地平线 MATE / turn 契约直接断言），已在本轮修复。

---

## A. turn 切换副作用（逐项）

### A.1 事件流 / 消费点 — 无问题
- `record_move_fx`（jni.rs:280-349）：`mover_side = before.cells[from].side`（动作**前**快照），不读 `st.turn`。
- `run_ai_reply`（jni.rs:1091）/ `apply_player_cell`（jni.rs:1173）：扛旗后调 `ai::ai_enabled`。`ai_enabled` 要求 `stage==Play`（ai.rs:348），扛旗后 `stage=Over` → false，**不排 AI 应着**。正确。
- `terminal`（ai.rs:1201-1207）是唯一 `winner_of(st.turn)` 消费点（见 A.2）。
- `OnEvent`（jni.rs:1317）只查名表播音效，不读 turn。

### A.2 terminal/negamax — 正确（本次修复意图达成）
- `terminal`：`w if w == winner_of(st.turn) => MATE, _ => -MATE`。
- 扛旗后：`turn=me.opposite()`，`winner=me` → `winner_of(turn)=opposite`，`winner != opposite` → 从**对家视角**返 `-MATE` → 父层取负 `+MATE`（扛旗方胜）。与困毙路径一致。
- 修复前：turn 留 `me` → `+MATE` → 父层 `-MATE` → AI 视扛旗为输。**根因确认，修复方向正确**。
- 验证：`ai_pick_captures_flag_in_open_mode`（ai.rs:2665）PASS。

### A.3 存档/复盘 — 无问题（更一致）
- `rewind_to`（save.rs:106-148）逐条重放走 `rules::try_move` → 扛旗后 turn 重放 = 实况，无行为分歧。
- `validate_state`（save.rs:169-196）接受 `stage=Over` + turn/winner 合法，扛旗终局态可读档。
- `undo_restore`（save.rs:367+）全字段 clone，turn 随快照恢复。

### A.4 动画 — 无问题
- 描述符 `mover_side` 取 `before.cells[from].side`，不读 turn。
- `outcome`：扛旗后 `st.cells[to]=src_cell`（非空）→ 非 Mutual → `Ev::Flag` → `MoveOutcome::Flag`。正确。

## B. 其他 turn 切换路径 — 一致
- 空移/炸弹同归/挖雷/普通吃子 → 统一 footer（rules.rs:678-682）：`stage==Play` 时 `turn=opposite`。
- 扛旗 `cfg3==1`（rules.rs:607-620）：`on_flag_capture` 必置 `stage=Over` → turn 切换必然执行。
- 扛旗 `cfg3==0`（rules.rs:621-630）：`turn=opposite` + `stalemate_after`（不判胜）。
- **实测**（临时 scratch，已删）：cfg3=1 扛旗 turn 切 Red/winner=Blue；cfg3=0 扛旗 turn 切 Red/不设 winner；普通吃子 turn 切 Red/stage 保持 Play。全通过。
- `if st.stage == Over` 守卫（rules.rs:610）**冗余但正确**：`move_legal` 前置守卫保证进入扛旗分支时 `stage==Play && winner==None`，`on_flag_capture` 必置 `stage=Over`。

## C. 判据空转检查
- `ai_pick_captures_flag_in_open_mode`：**非空转**（突变删 turn 切换 → FAIL，AI 选 50→30 不扛旗；恢复 → PASS）。
- `ai_pick_fallback_when_all_moves_suicidal`：**非空转**（前置断言 `rule_legal>0` + `!side_stalemated`）。
- `flag_capture_win`：覆盖 stage/winner，**未覆盖 turn**（发现 4，已补）。

## D. 边界情况
- 炸弹撞旗被 `move_legal` 拒（rules.rs:366）→ 不改盘/不切 turn。实测正确。
- 其他子扛旗：`st.cells[to]=src_cell`（移动子占旗位），`st.cells[from]=empty`。目标格非空（有移动子），语义正确。
- `on_flag_capture`（rules.rs:893-904）：`st.winner = winner_from_side(me)` = **扛旗方 me**。实测 cfg3=1 蓝扛红旗 → `winner=Blue`。

## E. 发现清单（不硬凑）

| # | 发现 | 文件:行号 | 严重度 |
|---|---|---|---|
| 1 | **预先存在·非本次引入**：`quiescence`（ai.rs:1139-1198）不查 `stage==Over`，扛旗在静态搜索扩展叶被走到时按材料评估而非 MATE。本次 turn 切换恰好修正了该评估的**方向符号**，但仍非 MATE。根层/主搜索内扛旗由 `negamax` 正确返回 MATE，影响限于地平线边缘。 | ai.rs:1139-1198 | P2（预先存在）→ **已修** |
| 2 | **防御脆弱性（非当前 bug）**：`if st.stage == Over` 守卫包裹 turn 切换+落子+计数（rules.rs:610-619）——若未来 `on_flag_capture` 改为"某种情况不置 Over"，则该分支 `return Ok(Ev::Flag)` 且不改盘/不切 turn（部分状态）。当前被 `move_legal` 前置守卫保证不可达，属易碎结构。建议 `debug_assert!(st.stage == Over)` 或移出守卫。 | rules.rs:610-619 | P2（防御建议，未修） |
| 3 | **预先存在·非本次引入**：扛旗分支提前 return（rules.rs:620）跳过 `enter_base` 维护段（rules.rs:670-675）——移动子进大本营旗位不置 `enter_base[to]=true`。因游戏已 `stage=Over`，无观察效应。 | rules.rs:620 vs 670-675 | P2（无观察效应） |
| 4 | **测试补强**：`flag_capture_win`（rules.rs:1181-1193）只断言 `stage/winner`，未断言 `turn`。turn 契约（terminal 判胜方向前提）仅由 `ai_pick` 间接覆盖。 | rules.rs:1181-1193 | P2（测试补强）→ **已修** |

## F. 突变实验汇总

| 突变 | 判据 | 结果 |
|---|---|---|
| 删 `st.turn = me.opposite()`（rules.rs:618） | `ai_pick_captures_flag_in_open_mode` | **FAIL**（AI 选 50→30 不扛旗）→ 判据有效 |
| 删 quiescence 顶部 `if st.stage == Over` 分支 | `quiescence_returns_terminal_on_over` | **FAIL**（返回材料 -226 而非 -MATE）→ 判据有效 |

## G. 修复记录（ROUND_52d）

| 发现 | 修复 | 验证 |
|---|---|---|
| 1 quiescence 地平线 MATE | `quiescence` 顶部加 `if st.stage == Over { return terminal(st); }`（先于 qdepth/poisoned） | `quiescence_returns_terminal_on_over` PASS + 突变 FAIL（材料 -226） |
| 4 turn 契约 | `flag_capture_win` 补 `assert_eq!(s.turn, SIDE_RED)` | 该测试 PASS |

**修复后验证链**：`cargo test --release` **262 全绿**（+1 新判据）+ `ai_strength` ignored、
clippy 0 警、`cargo build --target aarch64-linux-android` 0 错、`spec_trace` EXIT=0、
`reverse_purity` EXIT=0、`adversarial_audit_pipeline --verify` EXIT=0（55/28）。

## H. 强度基线重跑（确认改动无扰）

`ai_strength`（`#[ignore]`，ROUND_52d 改动后重跑）：**胜11 负0 和19** 局30、
ai_ms=220146、营内率=72.5%、炸弹吃子=13（全强子）、真暴露=6、送死=0。
与 ROUND_52c 基线**完全一致** → quiescence 终局 MATE 改动 + MOVE_ANIM 抽取未扰动 AI 强度；
纪律三硬门禁（不输/零送死/炸弹零弱子吃）全过。

## I. 修复记录追加（ROUND_52d，发现 2/3）

| 发现 | 修复 | 验证 |
|---|---|---|
| 2 防御脆弱性（`if st.stage == Over` 守卫） | `try_move` 扛旗分支 `on_flag_capture` 后加 `debug_assert!(st.stage == Stage::Over)`——若未来 `on_flag_capture` 改为"某种情况不置 Over"，debug 构建捕获（否则 return 且不改盘/不切 turn） | debug 构建 `flag_capture_win` PASS（断言不触发，不变量成立） |
| 3 `enter_base` 跳过 | **不修**（终局后无移动，无观察效应；已登记为 no-effect） | — |

**验证链**：`cargo test --release` 263 全绿（不变）+ `cargo test --lib flag_capture_win`（debug，断言不触发）+ clippy 0 警。
