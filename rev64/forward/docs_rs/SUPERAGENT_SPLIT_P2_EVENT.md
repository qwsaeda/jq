# 军棋正向开发 · 超智体编排 拆分 SDD P2 —— 事件层机械对拍

> **定位**：派生自 `SUPERAGENT_SDD.md` §4（P2 事件层机械对拍，**强靶子**）。
> 范围 = 事件契约（规格 §11：7 事件码 + 名级映射 + 码/名分流统计 + 73 名表 + 音效链）。
> **先规格**：定义 P2 啃动清单与判据，不先动实现。
> 事件真值：`src/evt.rs`（EV_NAME[7] / JQ_EVENT_NAMES_73 / sfx_for_code / sfx_for_name /
> code_for_event_name / EventCounter）+ `src/evtest.rs`（evverify 移植 run_case_*）。
> 依据口径：正向规格文档（`docs_rs/SPEC_RULES.md §11` 事件契约）+ 正向源码（`src_rs_rust/`）。

## 0. P2 目标

事件契约是**可机械对拍**的层：走子/吃子/扛旗/挖雷/炸弹 → 事件码 + stage + winner 是
**确定性输出**，可逐码断言。啃 P2 = 把事件层差分靶子做到**全覆盖 + 无桩伪装**。

**★ 诚实边界（`evt.rs:10` 已明示）**：分发成功 ≠ 业务实现，**部分事件为分发桩**。
P2 必须**列出桩清单并如实标注**，不许伪装成业务实现（同 ROUND_1 的 ⚠️ 不伪装一致）。

## 1. 啃动清单（P2 工作项）

| 项 | 内容 | 判据 | 状态 |
|---|---|---|---|
| P2-01 | 7 事件码/名级映射（`EV_NAME[7]`）与 SPEC §11 一致 | `evt::ev_name_mapping` + `ev_code_values` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P2-02 | 事件副作用真值（走子/吃子/扛旗/挖雷/炸弹/同归 → 事件码+stage+winner） | `evtest` run_case_* 全覆盖 | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P2-03 | 73 名表主事件链（Junqi.Move/Eat/Bomb/Flag/Dead/Flip）无缺口 | `name_to_73_index` 主链命中 | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P2-04 | 码/名音效链对齐（`sfx_for_code(c) == sfx_for_name(ev_name(c))`，7 码） | `event_name_dispatch_chain` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P2-05 | EventCounter 码分流（EV_MINE vs EV_MOVE 同名不同码计数独立） | `counter_by_code` | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |
| P2-06 | **分发桩清单如实标注**（哪些事件是桩、非业务实现） | 人工复核 + 台账 | ✅ 完成（ROUND_1/2 闭环，见 §6 台账） |

**啃动顺序**：P2-01..P2-05 是机械可校验（先做）→ P2-06 是诚实边界（子代理审计，后做）。

## 2. P2 判据（验收）

1. `cargo test --lib`（evt + evtest 全过，0 失败）。
2. `spec_trace_check.py` EXIT=0（事件条款可追溯）。
3. P2-06：桩清单**如实标注**（每个桩注明"分发桩，非业务实现"，不伪装）。

## 3. P2 迭代回路

```
① 读事件真值（evt.rs / evtest.rs / SPEC §11 事件契约）
② 核对 P2-01..P2-05 机械判据                                     ← 先规格
③ 子代理啃：审计事件层差分靶子（P2-01..P2-06），带证据            ← 再核对
④ 对拍：cargo test + spec_trace + 桩清单复核
⑤ 不齐 → 回 ③；齐 → 门禁 → 推进 P3（存档/复盘 round-trip）
```

## 4. P2 诚实边界

1. **桩不伪装**：分发桩（evt.rs:10 明示）如实列出，注明"分发成功≠业务实现"。
2. **只啃事件层**：P2 不改规则/AI/UI/渲染/存档（那些是 P1/P3-P5 范围）。
3. **73 名表非全实现**：73 名表是原版业务真值（含终局/登录/联机等非主事件），
   本层只保证**主事件链**（7 码）机械对拍，其余名表项如实标注"名级存在，非本层业务"。

## 5. 完成定义（Done）

P2-01..P2-06 全部"进行→完成"，且 §2 判据 1-3 全过 → 更新 `SUPERAGENT_SDD.md` §4
P2 状态为"✅ 完成" → 推进 P3（存档/复盘 round-trip）。

## 6. 审计轮次台账（ROUND_1，2026-12-03）

**P2 审计：共 4 项发现（P0=0 / P1=1 / P2=3），全部已修。**

| 啃动项 | 发现 | 证据 | 判定 | 修复 |
|---|---|---|---|---|
| P2-02 | **EV_FLIP(6) 事件码副作用零覆盖**：rules::flip 返回 bool（不产出 Ev），Ev::Flip 仅 jni 分发层 record——7 码中仅 Flip 无副作用断言 | `evtest.rs:239-255`（dark_flip 无 Ev::Flip）；`rules.rs:724`（flip 返回 bool）；`jni.rs:1143/1216` | ❌ P1 | ✅ `dark_flip` 补 `code_for_event_name("Junqi.Flip")==Ev::Flip` + `EV_NAME[6]=="Junqi.Flip"` 断言（evtest.rs） |
| P2-03 | 73 名表主事件链判据未逐名断言（names_73_count_and_key 只抽查 [0]/[5]/BlueWin/NotExist） | `evt.rs:219-225` | ⚠️ P2 | ✅ 改 6 主名逐名 `name_to_73_index` 断言（Move/Eat/Bomb/Flag/Dead/Flip 索引 0-5） |
| P2-06 | **声明与实际不一致**：evt.rs:6/271"OnEvent 提供生产消费者"夸大（smali 声明未 invoke，invoke-static 计数=0）；OnInput/OnResult/OnGraphCreate 空桩无"分发桩"标注 | `evt.rs:6-7,271` vs `jni.rs:1329`、`App.smali:65`；`jni.rs:1357-1363/1847-1849/1869-1877` | ⚠️ P2 | ✅ evt.rs 头部 + code_for_event_name 注释改"接口就绪、消费端未接线"；jni.rs 三空桩加"**分发桩，非业务实现**"标注 |
| P2-01/04/05 | 全部 ✅（7 码名级映射 / 码名音效链逐码对齐 / EV_MINE 独立计数），无发现 | — | ✅ | — |

**验证**：`cargo test --lib` 188 过 0 失败、`spec_trace_check.py` EXIT=0（✅51 ⚠️0 ❌0 ❓0）、
`clippy --all-targets -- -D warnings` 0 警。

**P2 完成定义达成** → 更新 `SUPERAGENT_SDD.md` §4 P2="✅ 完成" → 推进 P3。

## 7. ROUND_2-A 台账：P2-02 伪修复 → 真闭合（2026-12-03）

**★ 关键复盘**：ROUND_1 记的 P2-02"已修"是**伪修复**——补的两条断言
（`code_for_event_name("Junqi.Flip")==Ev::Flip`、`EV_NAME[6]=="Junqi.Flip"`）与
`evt.rs:105`/`:328` 的既有断言**逐字等价**，零边际覆盖，且不触碰"翻棋副作用 → 事件码"这条链。

**根因**：`rules::flip` 返回 `bool`，**规则层不产出 `Ev`** → `Ev::Flip` 只能在 jni 分发层硬编码
产生（`jni.rs:1143/1216`），桌面判据**结构上无法**断言"翻棋产出事件码"。这是**接口设计缺口**，
不是断言写得不够。

**修法（改接口而非加重复断言）**：

| 项 | 改动 | 证据 |
|---|---|---|
| 接口 | `rules::flip` 返回类型 `bool` → `Option<crate::state::Ev>`（成功=`Some(Ev::Flip)`，不可翻=`None`） | `rules.rs` flip 签名 + 两处 return |
| 调用点 | 26 处调用点迁移（`.is_some()`/`.is_none()`/`expect("...排除 None")`） | `grep -c 'rules::flip'` = 26 |
| 消除硬编码 | jni 层两处不再自行写 `Ev::Flip`，改记 `flip` 返回的 `Ev`（事件码单一真值源） | `jni.rs` AI/玩家翻棋分支 |
| 真判据 | `dark_flip` 改断**副作用产出**：`flip(&mut st,25)==Some(Ev::Flip)` + `ev_name(Ev::Flip)=="Junqi.Flip"` | `evtest.rs` dark_flip |

**验证**：`cargo test --lib` **189** 过 0 失败、`clippy --all-targets -- -D warnings` 0 警、
`cargo test` 全量 **253** passed（ROUND_52 后 256）（+1 ignored）。★ 判据**可被突变实验击穿**：把 flip 的返回值
改成 `Some(Ev::Move)` → dark_flip 断言即失败（ROUND_1 的旧断言对此类突变**完全无感**）。
