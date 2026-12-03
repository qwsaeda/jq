# 军棋正向开发 · 超智体编排 拆分 SDD P3 —— 存档/复盘 round-trip

> **定位**：派生自 `SUPERAGENT_SDD.md` §4（P3 存档/复盘 round-trip，**中靶子**）。
> 范围 = 存档序列化 + 复盘回放 + 悔棋回滚 的**确定性 round-trip**。
> **先规格**：定义 P3 啃动清单与判据，不先动实现。
> 真值：`src/save.rs`（serialize_state / deserialize_state / Replay record+rewind）+ `SPEC §8 存档`。
> 依据口径：正向规格文档（`docs_rs/SPEC_RULES.md §8`）+ 正向源码（`src_rs_rust/`）。

## 0. P3 目标

存档/复盘是**确定性**的：同一 State → serialize → deserialize → **同 State**（可对拍）；
Replay record → rewind → **恢复原状态**（可对拍）。啃 P3 = 把 round-trip 做到
**全字段覆盖 + 边界处理如实**。

**★ 关键设计点（`save.rs:529`）**：`enter_base`（W-08 大本营运行时标记）**不持久化**，
读档视为"本局未移动进入"。P3 必须验证这个语义（读档后进入大本营的子可正常移动）。

## 1. 啃动清单（P3 工作项）

| 项 | 内容 | 判据 | 状态 |
|---|---|---|---|
| P3-01 | serialize→deserialize **全字段 round-trip**（所有持久字段设非默认） | `save_roundtrip_tests::full_state_roundtrip` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P3-02 | 脏档分层处理：全局字段越域**拒读**、单格字段越域**就地净化不拒读** | `corrupt_save_rejected_or_purified` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P3-03 | Replay record→rewind **恢复原状态**（undo round-trip） | `undo_roundtrip_restores_state` / `replay_rewind_mingqi` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P3-04 | Replay 游标同步（悔棋回滚 + 再走不重复） | `undo_replay_cursor_sync` / `replay_record_cursor` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P3-05 | 独立复现一致（replay 重放 == 独立重放） | `replay_vs_independent_replay` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P3-06 | 暗棋含翻棋步 replay | `dark_game_replay_with_flip_step` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P3-07 | **enter_base 不持久化语义**：读档后进入大本营的子可正常移动（W-08） | 需专项断言（读档→base 子可动） | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |

**啃动顺序**：P3-01..P3-06 是机械可校验（先做）→ P3-07 是语义边界（子代理审计，后做）。

## 2. P3 判据（验收）

1. `cargo test --lib`（save 全过，0 失败）。
2. `spec_trace_check.py` EXIT=0（存档条款可追溯）。
3. P3-07：读档后 `enter_base` 归零语义有测试（base 子可正常移动，不误冻结）。

## 3. P3 迭代回路

```
① 读存档真值（save.rs / SPEC §8）
② 核对 P3-01..P3-06 机械判据                                     ← 先规格
③ 子代理啃：审计存档差分靶子（P3-01..P3-07），带证据            ← 再核对
④ 对拍：cargo test + spec_trace + enter_base 语义专项
⑤ 不齐 → 回 ③；齐 → 门禁 → 推进 P4（并行对抗审计）
```

## 4. P3 诚实边界

1. **enter_base 不持久化是设计**（W-08：读档视为本局未移动进入）——P3-07 验证其语义，
   不改为"持久化 enter_base"（那会改变 W-08 口径，除非用户裁决）。
2. **只啃存档/复盘层**：P3 不改规则/AI/UI/渲染（那是 P1/P2/P4/P5 范围）。
3. **校验严格性分层**：全局字段（magic/turn/mode/cfg）严格拒读 vs 单格字段就地净化——
   这是 SPEC §8 契约，P3 验证其不变式，不模糊化。

## 5. 完成定义（Done）

P3-01..P3-07 全部"进行→完成"，且 §2 判据 1-3 全过 → 更新 `SUPERAGENT_SDD.md` §4
P3 状态为"✅ 完成" → 推进 P4（并行对抗审计）。

## 6. 审计轮次台账（ROUND_1，2026-12-03）

**P3 审计：共 5 项发现（P0=1 / P1=1 / P2=3），全部已修。**

| 啃动项 | 发现 | 证据 | 判定 | 修复 |
|---|---|---|---|---|
| P3-07 | **enter_base 不持久化读档语义无任何测试**：实现正确（save.rs:529 置零）但无"读档归零→曾进营子可动（W-08）"专项断言 | `save.rs:529`（实现置零无断言）；`save.rs:574-597`（roundtrip 不含 enter_base）；`rules.rs:1682-1712`（冻结测试不走反序列化） | ❌ P0 | ✅ 加 `enter_base_reset_on_load_allows_base_piece_to_move` 测试（读档前 base 子冻结→序列化→反序列化→enter_base 归零→可动） |
| P3-03 | `undo_roundtrip_restores_state` 只断言 cells/turn/stage（3/12 字段），漏 winner/mode/cfg/ai_side/mse/tm/mc/pl/enter_base | `save.rs:367-380`；`state.rs:324-329`（本体全 clone 但测试未覆盖） | ⚠️ P1 | ✅ 改全字段等价断言（cells/turn/stage/winner/mode/cfg/ai_side/moves_since_eat/total_moves/mines_cleared/pieces_left/enter_base 逐项） |
| P3-01 | `mode` 未设非默认（make_flip_layout 的 MODE_FLIP 与 State::new() 默认同值） | `save.rs:577-596`；`gametest.rs:165-171`；`state.rs:258` | ⚠️ P2 | ✅ full_state_roundtrip 显式设 MODE_LAY（非默认）再断言往返 |
| P3-02 | `rank` 越域整数经 deserialize 净化未显式断言（只测 parse 失败）；turn=256/257 截断拒读未断言 | `save.rs:631-633`；`save.rs:554-560`；`save.rs:606-615` | ⚠️ P2 | ✅ corrupt_save 补 rank=30 越域整数净化 + turn=256/257 拒读断言 |
| P3-07 关联 | **文档漂移**：state.rs:221 注释称 ai_side"不持久化"与实现矛盾（实际已持久化 save.rs:496/526/592） | `state.rs:219-222` vs `save.rs:496,526,592` | ⚠️ P2 | ✅ state.rs 注释更正为"持久化"（P3 审计归因） |
| P3-04/05/06 | 全部 ✅（游标同步 / 独立复现 / 暗棋翻棋步），无发现 | — | ✅ | — |

**验证**：`cargo test --lib save::` 15/15 过（含新 P3-07）、全量 188 过、`spec_trace_check.py` EXIT=0、
`clippy --all-targets -- -D warnings` 0 警。

**P3 完成定义达成** → 更新 `SUPERAGENT_SDD.md` §4 P3="✅ 完成" → 推进 P4。

## 7. ROUND_2-A 台账：P3-03 判据空转 → 真覆盖（2026-12-03）

**★ 复盘**：ROUND_1 记的 P3-03"已修"是**判据空转**（假绿三型之二）。突变实验（故意让
`undo_restore` **只恢复 cells/turn/stage**，其余字段全丢）→ 测试**仍 PASS**。

**根因**：EAT 走子只改 3 个字段（`cells`/`turn`/`total_moves`），其余 9 个字段走子前后本就相等，
`st.X == snap.X` **恒真**——断言数量（12）与**覆盖力**是两回事。

**修法（夹具改造，非加断言数量）**：新增
`undo_restores_every_field_even_when_move_left_it_unchanged`——undo **前**先把**所有**持久字段
改成与快照不同的脏值（turn/stage/winner/mode/cfg/ai_side/moves_since_eat/total_moves/
mines_cleared/pieces_left/enter_base），再 `undo_restore(&snap)`。此时"全恢复"是**唯一**能通过的路径。

**突变验证**：故意漏恢复 `winner` → **FAIL**（断言 `st.winner == snap.winner` 失败）→ 判据**真实有效**，
与走子改了几项无关。`cargo test --lib` **189** 过 0 失败。
