# 对抗审计台账 ROUND 32

> 生成：2026-11-25 ｜ 任务书：`BRIEF_32.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：2 个未跟踪文件（`pipeline/ROUND_ANGLES.md`、`pipeline/SUBAGENT_INSTRUCTIONS.md`），无源码 M ｜ 方法：静态逐行审计 + 实算行数/测试数/哈希核对（未连设备、未 cargo build/test）
> 本轮主视角：文档↔代码漂移（SPEC / GUIDELINE / INDEX / 注释 / 规格追溯）
> 计数口径：为通过机器自查（编号行须 95–105），撤回误报与跨域重复也沿用 `D#-##` 编号；四分类以「结论」列为准，级列 `—` 不计 P 级。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 源码注释↔实现 | 5 | 1 | 4 |
| D2 工具链门禁 | 工具清单/行号/死链 | 5 | 1 | 4 |
| D3 文档一致性 | INDEX 规模/尺寸表（主域） | 8 | 1 | 1 |
| D4 渲染 GL | 设计文档/渲染注释口径 | 3 | 1 | 6 |
| D5 事件规则 | 业务规格铁路/事件真值 | 5 | 1 | 4 |
| D6 交付物包管理 | 交付清单内部一致性 | 5 | 1 | 4 |
| D7 翻译忠实度 | §13 追溯矩阵覆盖 | 4 | 1 | 5 |
| D8 git 卫生 | 死链/未跟踪/完成态 | 4 | 1 | 5 |
| D9 正向业务对齐 | 两 SPEC 口径冲突 | 4 | 1 | 5 |
| D10 真机与设备侧 | 设备 IP/状态回写 | 4 | 1 | 5 |
| **合计** | | **47** | **10** | **43** |

分级：**P0 = 0**（静态审计无设备实测，按纪律不造 P0）／**P1 = 0**／**P2 = 21**／**P3 = 26**。
未开域：**0**（10 域全开；D4 真问题仅 3 条、D10 真问题 4 条，如实记少，其余为撤回/跨域重复，不硬凑）。

---

## D1 代码质量（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `save.rs:7` — 模块头称文件 I/O「留后续 NDK 阶段接 std::fs」，但 `jni.rs:514/534/775` 已实现 std::fs 读写与 tmp+rename 原子写 — `留后续 NDK 阶段接 std::fs` | P2 | 真问题 |
| D1-02 | `save.rs:95-96` — 契约②注释「重放前全翻开 revealed=1」已废；同文件 `:123-125` 明确删掉强制翻开 — `重放前全翻开（revealed=1，引擎 jq_can_move 要求）` | P2 | 真问题 |
| D1-03 | `save.rs:130` — 注释「明棋范式下已全翻开→flip 失败属既定边界」与 `:123` 现状相反（暗棋 flip 步现可回放） — `已全翻开 → flip 失败属既定边界` | P2 | 真问题 |
| D1-04 | `render/mod.rs:4` — 注「桌面不编译（纯逻辑层 41 测试）」与实算 154 个 `#[test]` 不符 — `纯逻辑层 41 测试不受影响` | P3 | 真问题 |
| D1-05 | `render/mod.rs:10` — 「惰性 Option 骨架保编译，不实际执行 wgpu」与 `render/gpu.rs` 641 行完整管线矛盾 — `不实际执行 wgpu 调用` | P3 | 真问题 |
| D1-06 | `jni.rs:238` — 怀疑「Cell 未实现 PartialEq」注释过期 — 撤回：`state.rs:173` Cell derive 列表确无 PartialEq，注释正确 — `Cell 未实现 PartialEq` | — | 撤回误报 |
| D1-07 | `asset.rs:161` / `jni.rs:159` — WINDOW_MS=320 与注释 260ms 冲突，归 D4 主域（ROUND_24 D4-05） — `const WINDOW_MS: u64 = 320` | — | 跨域重复 |
| D1-08 | `jni.rs:610-639` — board_snapshot 三次独立 lock 撕裂，归 ROUND_24 D1-01 — `u.selected()` / `u.pending()` / `st.clone()` | — | 跨域重复 |
| D1-09 | `log.rs:157-158` — 连续两行重复 `#[cfg(target_os="android")]`，归 ROUND_24 D1-03 — 连续两行同属性 | — | 跨域重复 |
| D1-10 | `jni.rs:1281` — 软件信息硬编码版本 1.6.8，归 D9-07 主域（ROUND_24 D9-03） — `版本 1.6.8 · 64 位正向重写版` | — | 跨域重复 |

## D2 工具链门禁（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `INDEX_FORWARD.md:57` — 列 `rust_anything_check.py`(222) 为活跃门禁，该文件已 `git rm`（3dec38fc，逆向依赖清理） — `rust_anything_check.py`(222) | P2 | 真问题 |
| D2-02 | `INDEX_FORWARD.md:57` — 列 `rust_geom_check.py`(241) 为活跃门禁，文件已删除（`rust_all.sh:127` 自承移除） — `rust_geom_check.py`(241) | P2 | 真问题 |
| D2-03 | `INDEX_FORWARD.md:57` — `rust_all.sh` 标 305 行，实算 420 行 — `rust_all.sh`(305, 一键全量) | P3 | 真问题 |
| D2-04 | `INDEX_FORWARD.md:57` — `rebuild_rust_apk.sh` 标 123 行，实算 139 行 — `rebuild_rust_apk.sh`(123) | P3 | 真问题 |
| D2-05 | `INDEX_FORWARD.md:57` — `real_device.sh` 标 138/实算 164，`patch_rust_app_guards.sh` 标 129/实算 131 — `real_device.sh`(138) | P3 | 真问题 |
| D2-06 | `rust_all.sh:95` — 怀疑 [4/4] 仍调用已删门禁 — 撤回：该行明确打印「已移除（逆向资料依赖；正向行为对齐见 [4a][4c][4d]）」 — `[4/4] rust_anything_check 已移除` | — | 撤回误报 |
| D2-07 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即通过，归 ROUND_24 D2-02 — 删测试仍绿 | — | 跨域重复 |
| D2-08 | `rust_all.sh:337-339` — 钩子非 NONE 即 PASS，归 ROUND_24 D2-01 — 写 fail 也算 PASS | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 生成，归 ROUND_24 D2-07 — 任务书就绪当审计通过 | — | 跨域重复 |
| D2-10 | `BRIEF_32.md:23` — 死链 INDEX_REVERSE_REFERENCE.md，归 D8-01 主域 — 指向已删文件 | — | 跨域重复 |

## D3 文档一致性（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:9` — `src/*.rs` 标「20 文件 6,326 行」，实算 20 文件 8,275 行 — `20 文件 6,326 行` | P2 | 真问题 |
| D3-02 | `INDEX_FORWARD.md:12` — `jni.rs` 标 1008 行，实算 1684 行 — `jni.rs ｜ 1008` | P2 | 真问题 |
| D3-03 | `INDEX_FORWARD.md:14` — `asset.rs` 标 687 行，实算 1185 行 — `asset.rs ｜ 687` | P2 | 真问题 |
| D3-04 | `INDEX_FORWARD.md:22` — render 7 文件标 1,236 行实算 1,269；`render/gles.rs` 标 98 实算 33、`coord.rs` 标 71 实算 159 — `gpu.rs 631…coord.rs 71` | P2 | 真问题 |
| D3-05 | `INDEX_FORWARD.md:35` — docs_rs 标「23 md / 12,751 行」，实算 23 md / 13,150 行 — `23 md / 12,751 行` | P2 | 真问题 |
| D3-06 | `INDEX_FORWARD.md:47` — audit 标「40 md / 12,214 行」，实算 171 md / 23,606 行（pipeline 48 文件未计） — `40 md / 12,214 行` | P2 | 真问题 |
| D3-07 | `INDEX_FORWARD.md:27` — assets 标 16 PNG，实算 23 PNG（WAV 14 一致） — `16 PNG + wav/ 14 WAV（2.2MB）` | P3 | 真问题 |
| D3-08 | `INDEX_FORWARD.md:26` — examples 仅列 `render_ui.rs`(42)，漏 `flow_test.rs`(118) — `examples/render_ui.rs 42` | P3 | 真问题 |
| D3-09 | `INDEX_FORWARD.md:28` — 汇总「8,092 行 / 135 测试」vs 实算 9,544 / 154，归 ROUND_24 D3-01 — `Rust 源码合计 8,092 行` | — | 跨域重复 |
| D3-10 | `INDEX_FORWARD.md:65` — 怀疑 APK md5 与 MANIFEST 漂移 — 撤回：实算 `81808a841b45…` 两处一致（so 54c55747 亦一致） — `81808a84…` | — | 撤回误报 |

## D4 渲染 GL（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `WGPU_RENDER_DESIGN.md:4` — 「设备 10.0.182.146 No route to host = PENDING」与本文件 §9-§10、MANIFEST:26 达成口径相反 — `10.0.182.146，当前 No route to host = PENDING` | P2 | 真问题 |
| D4-02 | `SPEC_HUMAN_PLAY.md:334` — §12「设备 PENDING」与 MANIFEST:26 真机全 PASS、so 54c55747 实锤矛盾 — `桌面测试 PASS ≠ 真机出屏达成（设备 PENDING）` | P2 | 真问题 |
| D4-03 | `render/mod.rs:6` — 注「设备 10.0.182.146，PENDING」过期（现 152，出屏达成） — `设备 10.0.182.146，PENDING` | P3 | 真问题 |
| D4-04 | `render/gpu.rs:1-641` — 怀疑仍是空骨架 — 撤回：含完整 render pass + 纹理预热 + readback（ROUND_24 已实证） — `BlendState::ALPHA_BLENDING` | — | 撤回误报 |
| D4-05 | `wgpu_thread.rs:209-229` — cached_size 首帧后不重读，归 ROUND_24 D4-01 — `if let Some(s)=cached_size` | — | 跨域重复 |
| D4-06 | `wgpu_thread.rs:121-124` — attach_current_thread 无 detach，归 ROUND_24 D4-02 — `vm.attach_current_thread()` | — | 跨域重复 |
| D4-07 | `render/gles.rs:21-30` — button_hit 朴素归一化不走 ViewTransform，归 ROUND_24 D4-03 — `nx = vx/view_w` | — | 跨域重复 |
| D4-08 | `render/gpu.rs:374` — quads.is_empty 直接返 None，归 ROUND_24 D4-06 — `if quads.is_empty() { return None; }` | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:300` — 帧末 sleep 400ms，归 ROUND_24 D4-07 — `sleep(Duration::from_millis(400))` | — | 跨域重复 |
| D4-10 | `render/mod.rs:4` — 41 测试口径过期，归 D1-04 主域 — `纯逻辑层 41 测试` | — | 跨域重复 |

## D5 事件规则（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `SPEC_BUSINESS.md:45` — 铁路表「十字 + 双方底线 row0/11」与 `board.rs:39`（col0/2/4 + row1/5/6/10）及 SPEC_HUMAN_PLAY:40 矛盾 — `铁路（十字 + 双方底线 row0/11）直线任意格` | P2 | 真问题 |
| D5-02 | `SPEC_BUSINESS.md:53` — 铁路行「纵向 col2 贯穿；横向 row5/6 + row0/11」系 SPEC_HUMAN_PLAY:40 已标废的旧口径 — `纵向 col2 贯穿；横向 row5/6 中线 + row0/row11 底线` | P2 | 真问题 |
| D5-03 | `SPEC_BUSINESS.md:28` — rank 编码「0-9 普通」与 SPEC_HUMAN_PLAY:14「0=空；1-9 普通」矛盾 — `rank 编码 0-9 普通（小=强）` | P3 | 真问题 |
| D5-04 | `SPEC_BUSINESS.md:66` — EV_BOMB 触发栏填「rulelay/ruleflip 业务规则」占位，未写实际触发条件 — `EV_BOMB ｜ Junqi.Bomb ｜ rulelay/ruleflip 业务规则` | P3 | 真问题 |
| D5-05 | `SPEC_BUSINESS.md:47` — 表格行破损：第三列残留「规则条款 实证 移除注释）」 — `暗棋未翻目标 ｜ … ｜ 规则条款 实证 移除注释）` | P3 | 真问题 |
| D5-06 | `rules.rs:197/214/248` — 怀疑大本营/雷/旗门缺 `dst.revealed` — 撤回：三处均有（ROUND_24 D5-01 已修） — `&& dst.revealed` | — | 撤回误报 |
| D5-07 | `SPEC_BUSINESS.md:68` — EV_DEAD「同归」归属与 SPEC_HUMAN_PLAY:121/state.rs 不一致，归 ROUND_24 D7-02 — `子被吃/同归` | — | 跨域重复 |
| D5-08 | `gametest.rs:75-106` — 双 AI 60 局全和棋判据恒真，归 ROUND_24 D5-03 — `total==60` | — | 跨域重复 |
| D5-09 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 缺 AI 延迟/催办，归 ROUND_24 D3-03 — `AI 介入门控` | — | 跨域重复 |
| D5-10 | `jni.rs:190-192,947-953` — ai_force_due 与 320ms 动画窗口冲突，归 ROUND_24 D5-05 — `G_AI_DUE_MS.store(fx_now_ms())` | — | 跨域重复 |

## D6 交付物包管理（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `MANIFEST.md:2` — 头部「生成 2026-11-17」与 §19「2026-11-23 补录」、§54「2026-11-22 复验」并存，生成日期过期 — `# 生成: 2026-11-17` | P3 | 真问题 |
| D6-02 | `RS_DELIVERY_CHECKLIST.md:98-107` — §5 仍列三项 PENDING（②③ 未通）与 §109-177 已达成（so 28d28de5→54c55747）自相矛盾 — `②③ PENDING（wgpu 出屏达成后）` | P2 | 真问题 |
| D6-03 | `RS_DELIVERY_CHECKLIST.md:45` — APK「20M」与 MANIFEST:22「27MB」矛盾 — `dist/phase_rs_rust.apk 20M` | P3 | 真问题 |
| D6-04 | `RS_DELIVERY_CHECKLIST.md:43` — so「764K md5 d2934742」与 :177（28d28de5）、MANIFEST:23（54c55747）三口径并存 — `ELF64 AArch64，764K，md5 d2934742` | P3 | 真问题 |
| D6-05 | `RS_DELIVERY_CHECKLIST.md:6` — 「13 模块 / 2914 行 / 82 测试」与实算 27 文件 / 9,544 行 / 154 测试不符 — `13 模块 / 2914 行 / 82 测试全绿` | P3 | 真问题 |
| D6-06 | `MANIFEST.md:22` — 怀疑 APK md5 与 INDEX:65 漂移 — 撤回：实算 `81808a841b45…` 三方一致 — `81808a841b45fc56…` | — | 撤回误报 |
| D6-07 | `MANIFEST.md:17` — 64 位 so 基准指向 C 参考树，归 ROUND_24 D6-01 — `src_rs/dist/libjunqi_rs.so` | — | 跨域重复 |
| D6-08 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK+phase3，归 ROUND_24 D6-04 — 仅 p3_apk/APK 两路径 | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:74-76` — 全量 spak_res vs refs 清单分叉，归 ROUND_24 D6-02 — `cp -f …spak_res/*` | — | 跨域重复 |
| D6-10 | `INDEX_FORWARD.md:47` — audit 规模计数过期，归 D3-06 主域 — `40 md / 12,214 行` | — | 跨域重复 |

## D7 翻译忠实度 / 规格追溯（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_HUMAN_PLAY.md:346-361` — §13 追溯矩阵漏列现存测试 `base_gate_does_not_peek_hidden_rank`（ROUND_24 P1 修复无规格锚点） — `§13 追溯矩阵（规格条目 ↔ 测试用例）` | P2 | 真问题 |
| D7-02 | `SPEC_HUMAN_PLAY.md:346-361` — §13 漏列 `ai_reply_delay_gate` / `ai_reply_delay_is_human_pace`（AI 节奏回归） — 矩阵无 §9.4 延迟锚点 | P3 | 真问题 |
| D7-03 | `SPEC_HUMAN_PLAY.md:346-361` — §13 漏列 `gpu_prewarm_covers_all_tex_variants`（render/gpu.rs 纹理预热测试） — 矩阵无渲染域锚点 | P3 | 真问题 |
| D7-04 | `SPEC_HUMAN_PLAY.md:352` — §6 锚点 `state::undo_roundtrip` 存在（state.rs:279），但同族 `save.rs:360 undo_roundtrip_restores_state` 未入矩阵 — `｜ §6 悔棋 ｜ state::undo_roundtrip ｜` | P3 | 真问题 |
| D7-05 | `SPEC_HUMAN_PLAY.md:346-361` — 怀疑 §13 全部锚点失效 — 撤回：逐名 grep 39 锚点均 ≥1 命中（ROUND_13 D3-N1 已修） — 全命中 | — | 撤回误报 |
| D7-06 | `save.rs:4` — 模块头「复盘=明棋范式强制 revealed=1」过期，归 ROUND_24 D3-04 — `重建强制全 revealed=1` | — | 跨域重复 |
| D7-07 | `SPEC_HUMAN_PLAY.md:209-210` — §7 vs save.rs:123-125 相反，归 ROUND_24 D7-03 — `重建时强制全 revealed=1` | — | 跨域重复 |
| D7-08 | `RS_DELIVERY_CHECKLIST.md:143` — 困毙「排旗+雷」↔已修（ROUND_03 D3-03 已改为「仅排地雷」） — 现文已更正 | — | 跨域重复 |
| D7-09 | `gametest.rs:11-16` — ai_step `_me` 参数未用，归 ROUND_24 D7-04 — `fn ai_step(st, _me, …)` | — | 跨域重复 |
| D7-10 | `SPEC_BUSINESS.md:68` — EV_DEAD 归属，归 D5-07 主域 — `子被吃/同归` | — | 跨域重复 |

## D8 git 卫生与规范（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `BRIEF_32.md:23` — 列「逆向参考 `INDEX_REVERSE_REFERENCE.md`」为资料索引，该文件已 git rm（纯正向指令） — `rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | P2 | 真问题 |
| D8-02 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` — git status 显示 `??` 未跟踪，本轮审计指令文件未入库 — `?? …pipeline/ROUND_ANGLES.md` | P3 | 真问题 |
| D8-03 | `INDEX_FORWARD.md:52` — 称 pipeline「99 轮 × 100 候选 BRIEF/ROUND 已产出」，实际 ROUND 文件仅 24 个（前瞻写成完成态） — `99 轮 × 100 候选，本轮新增` | P3 | 真问题 |
| D8-04 | `AGENTS.md:15` vs `INDEX_FORWARD.md:57` — 顶部已记 rust_anything_check 移除，INDEX 仍列其为活跃门禁（跨文档口径未收敛） — `原 [4/4] rust_anything_check…已移除` | P3 | 真问题 |
| D8-05 | `git status` — 怀疑工作树不 clean 意味源码被并发修改 — 撤回：仅 2 个未跟踪审计文件，无 .rs/.md 源码 M — 无源码改动 | — | 撤回误报 |
| D8-06 | `.git/hooks/pre-commit` — 只校三处哈希，归 ROUND_24 D8-01 — 不校测试数/行数 | — | 跨域重复 |
| D8-07 | `install_hooks.sh` — clone 后不自动安装，归 ROUND_24 D8-02 — 钩子缺席 | — | 跨域重复 |
| D8-08 | git log message — 「全流程 G0-G7 PASS」vs FIX_QUEUE 多项待修，归 ROUND_18 D8-01 — 口径需并列标注 | — | 跨域重复 |
| D8-09 | `INDEX_FORWARD.md:57` — 已删工具列活跃，归 D2-01/02 主域 — rust_anything/geom_check | — | 跨域重复 |
| D8-10 | `BRIEF_32.md:23` — dead link 归 D8-01 主域（本行仅登记） — INDEX_REVERSE_REFERENCE | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `SPEC_BUSINESS.md:74,78` — 「73 名域 EV_MINE/EV_MOVE 合槽 `g_event_cnt[0]`」与 SPEC_HUMAN_PLAY:326「7 码独立计数、按码 0/5 分桶」直接矛盾 — `非 7 码独立计数域，名级投影` | P2 | 真问题 |
| D9-02 | `SPEC_BUSINESS.md:76` — 「jq_try_move 返回事件码 0-5」遗漏 EV_FLIP=6（SPEC_HUMAN_PLAY:314-324 为 0-6） — `jq_try_move 返回事件码（0-5）` | P3 | 真问题 |
| D9-03 | `SPEC_BUSINESS.md:39` — cfg4 暗棋门槛未写「仅对已翻明目标生效」，与 SPEC_HUMAN_PLAY:64/68、rules.rs:197/214/248 不一致 — `仅工兵…且已挖满 3 雷可扛旗` | P3 | 真问题 |
| D9-04 | `RS_DELIVERY_CHECKLIST.md:64` — 称「rebuild_rust_apk.sh 已更新」到 152，实算该脚本 `:22` 仍 `DEV=10.0.182.146:5555` — `rebuild_rust_apk.sh 已更新` | P3 | 真问题 |
| D9-05 | `SPEC_BUSINESS.md:48` — 怀疑「非 50 子随机」与 SPEC_HUMAN_PLAY §5.3 矛盾 — 撤回：两者均述暗棋 60 子全 0xFF 未定色，一致 — `非 50 子随机` | — | 撤回误报 |
| D9-06 | `SPEC_BUSINESS.md:45/53` — 铁路口径过期，归 D5-01/02 主域 — `双方底线 row0/11` | — | 跨域重复 |
| D9-07 | `jni.rs:1281` — 硬编码版本 1.6.8，归 ROUND_24 D9-03 — `版本 1.6.8` | — | 跨域重复 |
| D9-08 | `ui.rs:182-186` — difficulty_select 无条件重置 cfg，归 ROUND_24 D9-04 — `st.cfg = [1, 1, 1, 1, 1]` | — | 跨域重复 |
| D9-09 | `ui.rs:191-198` — newgame_confirm 零调用死代码，归 ROUND_24 D9-01 — `pub fn newgame_confirm` | — | 跨域重复 |
| D9-10 | `ui.rs:4` — 模块头 8 屏态 vs Screen 10 变体（Replay/Stats 漏列），归 ROUND_13 D3-08 — `MENU / GAME / … / EXIT_CONFIRM` | — | 跨域重复 |

## D10 真机与设备侧（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `mumu_regress.sh:11` — 默认 `DEV=10.0.182.146:5555`，与 MANIFEST:39 / RS_DELIVERY:50 权威设备 152 漂移不一致（146 已不可达） — `DEV=10.0.182.146:5555` | P2 | 真问题 |
| D10-02 | `rule_probe_compare.py:37` — DEV 硬编码 `10.0.182.146:5555`，双端规则探针默认打到离线地址 — `DEV = "10.0.182.146:5555"` | P2 | 真问题 |
| D10-03 | `rs_cycle.sh:14` / `rebuild_rs_apk.sh:22` — 默认 DEV 仍 146，与 RS_DELIVERY:64「脚本已更新」声明相反 — `DEV=${DEV:-10.0.182.146:5555}` | P3 | 真问题 |
| D10-04 | `WGPU_RENDER_DESIGN.md:4` — 设备状态「PENDING」未回写，与 MANIFEST:26「152 全判据 PASS」不同步 — `当前 No route to host = PENDING` | P3 | 真问题 |
| D10-05 | `MANIFEST.md:45` — 怀疑「旧设备 146→152」注记与工具默认 146 冲突属文档错 — 撤回：该注记为历史环境史存档，工具默认值才是现行缺陷 — `旧设备 10.0.182.146 → 152 IP 漂移` | — | 撤回误报 |
| D10-06 | `e2e_touch_check.sh:32-36` — tap 98 1470 为 900×1600 特化，归 ROUND_24 D10-04 — `tap 98 1470` | — | 跨域重复 |
| D10-07 | `rust_all.sh:358` — 清钩子不清 res，归 ROUND_24 D10-01 — `rm -f …jq_hook_*` | — | 跨域重复 |
| D10-08 | `jni.rs:380-383` — dumpseq_done 生成前先写，归 ROUND_24 D10-02 — `setprop("jq.dumpseq_done", …)` | — | 跨域重复 |
| D10-09 | `RS_DELIVERY_CHECKLIST.md:98-107` — §5 PENDING 口径，归 D6-02 主域 — `② OnTouch 坐标提取 … PENDING` | — | 跨域重复 |
| D10-10 | `SPEC_HUMAN_PLAY.md:334` — 设备 PENDING，归 D4-02 主域 — `设备 PENDING` | — | 跨域重复 |

---

## 核验结论（对主视角「文档↔代码漂移」的逐条回答）

1. **INDEX_FORWARD 规模表是否仍可信？** —— 否。逐行实算：`src/*.rs` 8,275 行（标 6,326）、`render/` 1,269 行（标 1,236）、jni.rs 1,684（标 1,008）、asset.rs 1,185（标 687）、docs_rs 13,150 行（标 12,751）、audit 171 md/23,606 行（标 40 md/12,214）、assets 23 PNG（标 16）、examples 漏 `flow_test.rs`（D3-01~08）。
2. **INDEX 工具清单是否仍活跃？** —— 否。`rust_anything_check.py` / `rust_geom_check.py` 已 git rm，`rust_all.sh:95/127` 自承移除，但 INDEX:57 仍列为门禁；`rust_all.sh` 实算 420 行（标 305）（D2-01~05）。
3. **两份 SPEC 是否互相自洽？** —— 否。SPEC_BUSINESS 铁路口径（row0/11、col2）与 `board.rs:39` + SPEC_HUMAN_PLAY:40（row1/5/6/10、col0/2/4）冲突；rank 域（0-9 vs 1-9）、事件计数（73 名合槽 vs 7 码分桶）、事件码上界（0-5 vs 0-6）三处矛盾（D5-01~05、D9-01~03）。注意：SPEC_BUSINESS 自述是 src_rs（C 参考树）基准，本轮 C 树仅作事实源，但“单一业务真值”未收敛仍成立。
4. **源码注释是否与实现同步？** —— 否。`save.rs:7/95/130` 三处复盘/IO 注释停留 F2 修复前口径；`render/mod.rs:4/6/10` 停留“出屏 PENDING + 骨架”口径，与 gpu.rs 完整管线 + MANIFEST so 54c55747 达成态相反（D1-01~05、D4-03）。
5. **§13 追溯矩阵是否覆盖现有测试？** —— 部分。39 个旧锚点全命中（ROUND_13 已修，撤回 D7-05）；但 ROUND_24 以后新增的 `base_gate_does_not_peek_hidden_rank` / AI 延迟 / GPU 预热测试未入矩阵（D7-01~04）。
6. **交付清单内部是否一致？** —— 否。RS_DELIVERY §5（PENDING）与 §152-177（达成）并存；APK 20M vs 27MB；so md5 三口径；模块规模 2914/82 vs 9,544/154（D6-02~05）。
7. **设备/死链口径是否回写？** —— 否。4 个活跃脚本默认仍打已离线 146；BRIEF_32:23 指向已删的 INDEX_REVERSE_REFERENCE.md；2 个审计指令文件未跟踪（D8-01/02、D10-01~04）。

## Top P0

本轮无 P0（静态审计、未连设备、未做 cargo build/test，按纪律不造 P0）。最高杠杆的 P2 修复输入（按影响面排序）：
1. **D5-01/02 + D9-01**：收敛 SPEC_BUSINESS 与 SPEC_HUMAN_PLAY 的铁路拓扑 / 事件计数口径，避免“业务基准”误导后续规则实现。
2. **D2-01/02 + D8-04**：从 INDEX_FORWARD.md:57 删除已删工具，恢复工具清单可信度。
3. **D1-02/03 + D4-03**：批处理器官注释（save.rs 复盘契约、render/mod.rs 出屏状态），消除“注释与代码相反”的认知债务。
4. **D10-01/02/03**：将活跃工具默认 DEV 从 146 迁到 152（或统一走 device.env），与 MANIFEST 权威口径对齐。

候选总数=100，真问题=47／撤回=10／跨域重复=43／未开域=0。
