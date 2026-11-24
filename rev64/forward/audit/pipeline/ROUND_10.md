# 对抗审计 ROUND 10 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。C 源码 `src_rs/` 与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与已修项不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。方法：**打开当前文件核实行号** + 全量通读本轮重点域（rules.rs 全 838 行 / evt.rs / coord.rs / asset.rs blit 实现 / gpu.rs render_frame / wgpu_thread.rs / jni.rs 全 1120 行 / gametest.rs / save.rs + rebuild_rust_apk.sh / game_dev_pipeline.sh / adversarial_audit_pipeline.sh）+ 对照 SPEC_HUMAN_PLAY §3-§5/§7/§8/§11 找未测分支组合 + grep 消费点实证 + **实算 dist 哈希核对基准** + FIX_QUEUE/ROUND_01~09 逐项去重；**未做设备实测**。
> **并发声明（W 类）**：审计起止 `HEAD=c064d638f82a5c3a0c921828b11fbd435c6e8ea4`（ROUND09 闭环），工作区 `git status` 全程 clean，**无 HEAD 漂移、无并行源码改动**。本轮所有行号以当前文件为准，无需 W 类中间态标注。
> **本轮重点（前 9 轮未覆盖区）**：规则引擎组合边界（铁路滑行/BFS/行营/大本营/炸弹/地雷/军旗/吃子优先）/ 事件契约深层（EventCounter/73 名/7 码）/ 渲染原子性（ViewTransform 逆变换/blit 边界/frame in-flight+stop join）/ JNI 异常覆盖（逐入口）/ 打包交付链（STORE/zipalign/双签/MANIFEST 哈希）/ 正向纯度。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | 表内不计(已知分叉/观察) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | jni.rs 生命周期 / save / state / 数据模型 | 12 | 2 | 9 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | game_dev_pipeline / rust_all / real_device / *_check / audit_pipeline | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | save 模块自述 / SPEC / 代码注释 / docs_rs | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | coord / asset blit / gpu render_frame / wgpu_thread | 10 | 0 | 9 | 1 | 0 | 2(W-01/W-02) | 否 |
| D5 事件规则正确性 | rules 组合边界 / evt / gametest / save | 14 | 1 | 10 | 1 | 2(已知分叉) | 0 | 否 |
| D6 交付物包管理 | rebuild / MANIFEST 哈希 / so 对账 / 路径 / 报告落盘 | 9 | 1 | 7 | 1 | 0 | 1(W-03) | 否 |
| D7 翻译忠实度 | 正向 vs C / SPEC / 单一真值源 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | 状态 / 提交 / 台账 | 5 | 0 | 4 | 1 | 0 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | ui / jni 屏态×触摸×绘制 / 钩子 | 12 | 0 | 11 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 / tombstone | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **101** | **6** | **85** | **10** | **3**(表内) | **3**(单列 W) | **0** |

> **四类计数口径**：**真问题 91**（NEW 6 + 持续↔前轮 85，每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计+实算哈希无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 10**（归主域，不重复计入真问题）/ **表内不计 3**（D5 已知 RRULE 分叉 + D5/D9 正面观察，均为 `| — |` 行不计入候选数）/ **撤回误报 3**（W-01~W-03 单列，不计入 101）/ **未开域 0**。目标 100 候选，实列 101（= 真问题 91 + 跨域重复 10），**未硬凑**——前 9 轮已穷尽表层判据/状态机/钩子/存档净化，本轮 NEW 仅 6 条且全部落在未覆盖的哈希基准/门禁诊断/JNI 异常/文档自述面。
> FIX_QUEUE F-01~F-19 + 前 9 轮即时修项：本轮逐项打开当前文件确认均已落地/裁定/转队列，标「↔已修/↔队列」不重复计真问题（§五逐项归档）。其中 F-16 已修 / F-17 撤回 / F-18 待修（N_REPLAY=512） / F-19 待修（save 模块头文档债务）——后两条本轮复核仍在。

---

## 二、逐域候选清单

### D1 代码质量（12 条：2 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | P3 | `src/jni.rs:390` — **OnCreate `new_global_ref(activity)` 失败留 pending 异常且未清**：`if let Ok(g)=...` 吞 Err 后直入 :396 `new_object`（带 pending 异常调 JNI，CheckJNI 下 abort）；对比同函数 :402-406（new_object 失败清）/ :422-427（new_global_ref(view) 失败清）两处均有 exception_clear，唯独 Activity global ref 这一处漏。`if let Ok(g) = je.new_global_ref(&activity_obj) { ... }`（无 clear） |
| D1-N2 | NEW | P3 | `src/jni.rs:27-33` + `:453-463` — `play_sfx_with_env` 在 GAME 锁外持 `G_ACTIVITY` raw jobject 调 sfx，OnDestroy 可并发 `G_ACTIVITY.swap(0)` + `DeleteGlobalRef` → 理论 UAF 窗口（F-08 仅根治 G_VIEW 渲染线程侧，音效侧未纳入）。音效非核心，降级 P3。`let act = G_ACTIVITY.load(Acquire); ... JObject::from_raw(act)` |
| D1-03 | 持续 | P2 | `src/jni.rs:633-634,643` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-09 D1-01）。`let x = bx720*1.25; ... let (bx,by)=(x*0.8,y*0.8)` |
| D1-04 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新（↔ROUND_01-09）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨），脏蓝 rank 13-24 处理不同（↔ROUND_01-09）。`else if v>12 { v-0xc }` |
| D1-06 | 持续 | P3 | `src/save.rs:542` — `validate_state(&mut st);` 返回值丢弃，cells 净化在前置循环已做但契约不自明（↔ROUND_01-09）。`validate_state(&mut st); Some(st)` |
| D1-07 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-09 D1-09）。 |
| D1-08 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-09）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-09 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done`/`wgpu_log_done` 只写不读死字段（↔ROUND_02-09）。 |
| D1-10 | 持续 | P2 | `src/canvas.rs:1-90` / `src/gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警（↔ROUND_01-09）。 |
| D1-11 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用死函数，且不重建布局（若接上开空/旧盘）（↔ROUND_02-09）。 |
| D1-12 | D1→D5 | 重复 | rank_norm 消费点（ai_score）归 D5 主域，本域不再计。 |

### D2 工具链门禁（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | **P2** | `rev64/tools/game_dev_pipeline.sh:52,77-88` — **ROUND_09 D2-N1 修漏 G3：G3 门禁 FAIL 仍零诊断**。`run_gate` FAIL 分支改读 `/tmp/gdp_${id}_full.log`，但 `gate_G3`（:77-88）从不写该文件（只写 `gdp_G3_flow.log`/`gdp_G3_ui.log`），`tail -12 _full.log` 失败才 fallback `gdp_G3.log`（wrapper，仅 flow_test 失败时有 8 行；render_ui(:80) 输出直接 `/dev/null`，ui_offline/color/geometry/layout(:83-86) 写 `gdp_G3_ui.log` 无 tail）→ 除 flow_test 外任一 G3 子步失败全流程报告零根因。`tail -12 /tmp/gdp_${id}_full.log ... || tail -8 /tmp/gdp_${id}.log` |
| D2-02 | 持续 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级（↔ROUND_06-09）。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`（↔ROUND_01-09）。 |
| D2-04 | 持续 | P2 | `rev64/tools/rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数，改名保前缀仍 PASS（↔ROUND_01-09）。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-09）。 |
| D2-06 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-09）。 |
| D2-07 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-09）。 |
| D2-08 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；含三词的空壳文件即 PASS（本轮打开当前文件复核仍在，↔ROUND_02-09 承诺增强未落地）。`for anchor in "域" "撤回" "P0"` |
| D2-09 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline_check 失败（RC≠0）置 fail=1 后仍继续跑读同批陈旧 PNG 的 ui_color_check，级联假判据（↔ROUND_04-09）。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]（↔ROUND_01-09）。 |
| D2-11 | D2→D6 | 重复 | rebuild 硬编码 IP / 不 source device.env 归 D6-01，本域仅登记。 |

### D3 文档一致性（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P3 | `src/save.rs:103-104` — **rewind_to 自述「只做快照还原+重置计数器的纯逻辑部分，实际逐条 try_move/flip 重放由调用方（rules.rs 落地后）驱动，完整重放待调用方串接」，但同函数 :126-138 已内置完整重放循环**（含 flip/try_move + 失败快照恢复）。注释把已实现功能描述成"待落地骨架"，读者误判重放未实现。注：与 D3-02/F-19 同为 save.rs 注释漂移族，但本条断言对象不同（重放实现状态 vs 明棋范式口径），独立计。`本方法只做"快照还原 + 重置计数器"的纯逻辑部分；完整重放…待调用方串接` |
| D3-02 | 持续(↔F-19) | P3 | `src/save.rs:4,95,129` — 模块头「复盘=明棋范式(强制全 revealed=1)」/rewind 契约②「重放前全翻开」/flip 步注释「明棋范式下已全翻开→flip 失败属既定边界」，三处均与 :122-124 已删强制翻开的 F2 实现相反（ROUND_09 D3-N1 → FIX_QUEUE F-19，本轮复核仍在）。`//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）` |
| D3-03 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-09）。 |
| D3-04 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03-09）。 |
| D3-05 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（当前 31 .rs / 8649 行 / 121+ 测试）（↔ROUND_02-09）。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — SPEC 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反（↔ROUND_08-09 D3-N1）。 |
| D3-07 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — SPEC §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 自有格式不同源（↔ROUND_08-09 D3-N2）。 |
| D3-08 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译（↔ROUND_01-09）。 |
| D3-09 | 持续 | P3 | `src/asset.rs:52,363` — 「当前 450×800」注释与真 surface 脱节（↔ROUND_03-09）。 |
| D3-10 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1066` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 `Screen` 10 变体不符（↔ROUND_03-09）。 |
| D3-11 | D3→D9 | 重复 | 状态机钩子/复盘出口归 D9 主域，本域仅登记。 |

### D4 渲染 GL（10 条：9 持续 + 1 重复；本轮无 NEW，2 条初疑撤回见 §三）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔FIX_QUEUE F-02/F-17 裁定设计决策，仅记视觉风险）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（↔ROUND_01-09）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（本轮打开 :516-532 复核仍在，↔ROUND_03-09）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-09）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-212` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值，且写回 `set_render_size` 供触摸（本轮复核 :208-212 仍在，↔ROUND_02-09）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-09）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-09）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-09）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束（↔ROUND_06-09）。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1 主域，本域不另计。 |

### D5 事件规则正确性（13 条：1 NEW + 11 持续 + 1 重复；另 2 条表内已知分叉/正面观察不计）

> 本轮核心域之一：对照 SPEC_HUMAN_PLAY §3-§5/§11 逐段核对规则结算组合边界 + 事件码/名链 + 钩子副作用。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-N1 | NEW | P3 | `src/gametest.rs:45` — `is_stalemate_terminal` 的 `Winner::None => true` 分支**不可达**：函数只在 :88-97 对 Red/Blue/Draw 三种 winner 调用，`Winner::None` 由 :98-103 单独按 `stage==Over` 处理。把"未收敛局也归类困毙"的语义藏在死码里，误导后续维护者以为已处理 guard 截断——实际靠调用侧另一套逻辑，两处口径一旦分叉即静默假判。`Winner::None => true, // 无 winner：…guard 截断兜底` |
| D5-02 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04-09）。 |
| D5-03 | 持续 | P3 | `src/save.rs:506,510-511` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 无下界钳（本轮复核 :504-511 仍在，↔ROUND_04-09）。 |
| D5-04 | 持续 | P2 | `src/jni.rs:196-205` — cfgtest clone probe 判据仍恒真：`writable=probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true（ROUND_07 标注、ROUND_08/09 复核，污染已消除但恒真未修）（↔ROUND_08/09 D5-04）。 |
| D5-05 | 持续 | P2 | `src/jni.rs:306-313` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`（本轮复核 :306-313；ROUND_08 dedup 后只触发一次，但单次不可逆污染仍在，`setprop jq.overtest 0` 去活无效——钩由文件触发）（↔ROUND_07/08/09）。 |
| D5-06 | 持续 | P2 | `src/jni.rs:328-339` — 「60 局完整对局」判据消费 `run_game_selftest` 自身输出（同源自证；ROUND_08 guard 截断修复后 total 可<60 暴露，但仍同源）（↔ROUND_02-09）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）（↔ROUND_01-09）。 |
| D5-08 | 持续 | P2 | `src/rules.rs:517-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反（↔ROUND_02-09；SPEC §5.2 称"故意不同"）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:424` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-09 / RRULE-003）。 |
| D5-10 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)`（真实 rank），即便 `!dst.revealed` 仍按真 rank 决定攻击门槛 → 规则层透视未翻目标（本轮复核 :218-238 仍在，↔ROUND_08 D5-N1，待人工核定 C-faithful）。 |
| D5-11 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move（本轮复核 :260-269 仍在，↔ROUND_01-09）。 |
| D5-12 | 持续 | P3 | `src/save.rs:16 N_REPLAY=512` — 和棋上限 1000 步，复盘容量 512 → 长局后半程静默截断（↔FIX_QUEUE F-18，需兼容评估）。 |
| D5-13 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1 主域，本域仅登记。 |
| — | D5 | 已知分叉(表内不计) | `rules.rs:313-329` 炸弹撞旗无 SIDE_VALID / `:476` 困毙仅排雷 / `:424` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |
| — | D5 | 正面核验(表内不计) | 本轮对照 SPEC §3-§5 逐段核对铁路滑行（直轨 :106-148 / 工兵 BFS :51-103）、行营安全岛（:200-205,:262-264）、大本营（:206-217,:240-254）、地雷不可动（:182-185）、吃子优先级（:366-386）、炸弹同归（:313-329）——**主体结算与规格一致，未发现新功能分叉**；`evt.rs:298-301` 码/名音效交叉断言（7 码全等）、`EventCounter::record` 码+总计数同步（:76-80）复核成立。 |

### D6 交付物包管理（9 条：1 NEW + 7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-N1 | NEW | **P2** | `dist/MANIFEST.md:22-23` + `rev64/forward/docs_rs/INDEX_FORWARD.md:65-66` — **Rust 交付物哈希基准陈旧（实算坐实）**：MANIFEST 记 `phase_rs_rust.apk` md5=`d5d7b71b…`、APK 内 so md5=`c9b63b07…`；INDEX_FORWARD 记 APK=`be4cfe0a…`、so=`c9b63b07…`；**实算** APK=`0fb9594ae525bb176c2f867d19dbd13e`、APK 内 so=`471377adc95289f7f22de9d612e0b2ec`（= 当前 target so）。三份文档两个 APK 哈希互不一致且均非现值，so 哈希全过期。根因：`rebuild_rust_apk.sh` 全程不回写 MANIFEST/INDEX（ROUND_05-09 多次重编 so 后基准漂移）。MANIFEST.md:3 自述用途「设备侧三方哈希核对（REAL_DEVICE_ACCEPTANCE SOP §3.1）」→ 基准失效直接破坏核对口径。`APK … md5 = **d5d7b71b…**` / `arm64 so … md5 = **c9b63b07…**` |
| D6-01 | 持续 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 10.0.182.152，不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV（本轮复核 :106-124 仍在，↔ROUND_05-09）。`adb -s 10.0.182.152:5555 install -r` |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS（↔ROUND_01-09）。 |
| D6-03 | 持续 | P2 | `src/jni.rs:241,256,468` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02-09）。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-09）。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-09）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据（↔ROUND_03-09）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 报告生成时间固定、无「哪次 commit 生成」标记，交付台账与代码版本无法对账（↔ROUND_08/09）。 |
| D6-08 | D6←D2 | 重复 | rebuild IP 主域归 D6-01，本域不再计。 |

### D7 翻译忠实度（8 条：7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:156-160,168-172` — 30 字节默认布局仍 **4 处**硬编码（明暗两布局 + difficulty_select + restart），字节相同无单一真值源（↔ROUND_04-09）。 |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（本轮复核 :8-13 仍在，↔ROUND_02-09）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-09，待人工核定是否刻意）。 |
| D7-04 | 持续 | P2 | `gametest.rs:175` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04-09）。 |
| D7-05 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-09）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混（本轮复核 :208 仍在，↔ROUND_03-09）。 |
| D7-07 | 持续(观察) | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |

### D8 git 卫生与规范（5 条：4 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续 | P3 | `git log c064d638` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 6 条并存，「全 PASS」口径需并列标注待修（↔ROUND_03-09）。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-09 台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03-09）。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` 目录 — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 10 轮，生成型样板污染仓库（↔ROUND_06 D8-05）。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING 口径漂移归 D3-04，本域仅登记。 |

### D9 正向业务对齐（12 条：11 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-02 | 持续 | P2 | `src/jni.rs:949-964` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区（↔ROUND_01-09）。 |
| D9-03 | 持续 | P2 | `src/jni.rs:860-866` + `ui.rs:56` — Volume 控件只改状态并 setprop，无 AudioManager 路由（本轮复核 :860-866 仍在，↔ROUND_02-09）。 |
| D9-04 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，数字仅 setprop（↔ROUND_02-09）。 |
| D9-05 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-09）。 |
| D9-06 | 持续 | P3 | `src/jni.rs:741` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-09）。 |
| D9-07 | 持续 | P3 | `src/jni.rs:875-877` — Replay 控制条注释「view×1.25」实为 720 基准（↔ROUND_02-09）。 |
| D9-08 | 持续 | P3 | `src/jni.rs:659` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-09）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:816` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录（↔ROUND_04-09）。 |
| D9-10 | 持续 | P3 | `src/jni.rs:154-156,596` — `save_live_state()` 每次 BACK 无条件覆盖（未确认 mode/cfg 也存），cancel_popup 回滚快照后 live_state 已污染（↔ROUND_07-09 D9-N6）。 |
| D9-11 | 持续 | P3 | `src/ui.rs:294` vs `:344` — `Rect::contains` 半开 `[x,x+w)` vs `*_btn_hit` 闭区间 `<=x1`，边界 1px 语义不一致（↔ROUND_03-09）。 |
| D9-12 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义但零调用死函数（↔ROUND_05-09）。 |
| D9-13 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |
| — | D9 | 正面核验(表内不计) | `jni.rs` 10 屏态 vs OnTouch match（:639-1065）全接线、无 `_ =>` 兜底（编译期强制）；ROUND_07 快照整族 + ROUND_09 钩子/读档出口修复（begin_popup×N / restore_live_and_reset_rp / 读档清 live_state+undo）本轮逐条复核生效，不重复计。 |

### D10 真机与设备侧（10 条：9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续 | P2 | `rev64/tools/rust_all.sh:146` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-09）。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229` — 场景色数 ≥6 无原版基准（↔ROUND_03-09）。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-09）。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（↔ROUND_03-09）。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」，脚本未标注（↔ROUND_03-09）。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed（↔ROUND_04-09）。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` — tombstone 判据比较文件名字符串，系统轮转覆写同名时漏检新崩溃（↔ROUND_02）。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；脚本 :191-192 自承 SELinux 可锁死写不进，锁死时旧值令判据假绿（↔ROUND_05-09）。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（本轮复核 :19 仍在，↔ROUND_06-09）。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |

---

## 三、撤回误报 / 正面观察（W-01~W-03 单列，不计入 101）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `rules.rs:106-148 rail_path_straight` 纵线 col2 中段 RRULE-008 删 `is_base(rr,2)` 后，疑可穿行大本营越界（P2） | **撤回**：`is_base(row,col)` 要求 col∈{1,3}（board.rs:21-23），col 固定 2 恒假；纵线中间格仍经 `walkable`（rules.rs:141→:42-47）拒 is_camp/is_base，且 :129 `is_camp(rr,2)` 显式阻断 (2,2)/(8,2)。删的是恒假死条件，无行为变化。 |
| W-02 | `rules.rs:51-103 rail_path_engineer` BFS 目标格免 `walkable`（:90-91），疑工兵可滑入行营/大本营（P2） | **撤回**：目标先经 `is_rail(tr,tc)` 守卫（:53），`is_rail` 在 board.rs:33-35 显式排除 is_camp/is_base；再叠加 move_legal 的行营落点一步门（:262-264）与大本营目标门（:240-254）。目标永不可能是行营/大本营。 |
| W-03 | `rebuild_rust_apk.sh:79` zipalign 回退分支 `-p 4` 参数歧义（`-p` 是否吃 4 作页大小），疑回退必失败致假绿 | **降级撤回**：首条 zipalign（:78，align=4194304）在正常环境成功（全流程 G4 实测 PASS），回退分支不进入；且 :70 已 `rm -f "$ALIGNED"`、:81 `[ -f "$ALIGNED" ]` 守卫，两条都失败时无产物即 exit 1，无陈旧包复用假绿。非缺陷。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **91** | NEW 6 + 持续↔前轮 85；每条 file:line + ≤60 字证据；P0=0（静态审计+实算哈希，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **表内不计（已知分叉/正面观察）** | **3** | D5 已知 RRULE 分叉 + D5/D9 正面观察三行（`| — |`，不计入候选数）。 |
| **撤回误报（单列，不计入 101）** | **3** | W-01~W-03，打开当前文件/代数/脚本流程核验后不成立或降级。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注，未编造。 |
| 候选条目合计 | 101（= 真问题 91 + 跨域重复 10；表内 3 条与 W-01~W-03 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。P1 = 0。**NEW 6 条：P2×2（D2-N1 门禁诊断、D6-N1 哈希基准）+ P3×4（D1-N1/N2、D3-N1、D5-N1）**，均待人工核定/桌面复验，不冒充实测。

### 本轮聚焦项结论（对应任务书 6 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **规则引擎组合边界（深挖）** | 对照 SPEC §3-§5 逐段核铁路直轨（:106-148）/工兵 BFS（:51-103）/行营安全岛/大本营/炸弹同归/地雷不可动/军旗/吃子优先级——**主体结算与规格一致，未发现新功能分叉**（W-01/W-02 两条初疑撤回）。NEW 仅 D5-N1（`is_stalemate_terminal` 死码分支，P3 文档语义）。真正的"修后残留"在文档侧（D3-N1 rewind_to 自述与实现相反）。按纪律不重复 RRULE-001/003。 |
| **事件契约深层** | `evt.rs` 7 码 EV_NAME / 73 名表 / `sfx_for_code` vs `sfx_for_name` 7 码交叉断言（:298-301）/ EventCounter 码+总计数（:76-80）/ 码值 from_u8 越界 None（:46-57）——本轮正面复核**全部成立**。持续缺口 EV_MINE 按名恒归 Move（D5-11）、cfgtest 恒真（D5-04）、overtest 污染（D5-05）为前轮已记。 |
| **渲染原子性** | ViewTransform `to_view`/`to_base` 严格对称，:76-87 roundtrip 测试覆盖 16:9/20:9（本轮代数复核成立）；CPU blit（asset.rs:201-235）对空纹理/越界 src/dst 全有守卫，9-slice 边距 clamp（:311）无下溢，piece draw（:264-297）源索引 saturating——**空纹理/越界 blit 边界稳健，无 NEW**。`gpu.rs render_frame`（:373-514）单一 `&mut self` 保证 frame 串行、surface 重配/错误 scope/present 收口完整；`wgpu_thread stop()` join 逻辑 F-08 修复复核生效（RUNNING=false 即 join，超时 detach 由线程自持 global ref 兜底）。持续 cached_size 不刷新（D4-05）、surface win 无 Drop（D4-04）。 |
| **JNI 异常处理完整性（逐入口）** | 14 导出逐一核对：OnCreate new_object/new_global_ref(view) 失败清异常（:402-406/:422-427）、jq_show_dialog 全清（:47-55）、OnKey（:589）、OnUpdate（:520）、OnEvent（:539）、OnTimer→play_sfx（:35）、OnTouch menu 音效（:685）——均覆盖。**NEW D1-N1**：OnCreate Activity global ref 失败（:390）独漏清除；**NEW D1-N2**：play_sfx 持 G_ACTIVITY raw ref 与 OnDestroy DeleteGlobalRef 的理论 UAF（P3）。OnTouch getter（:622-625）无异常清理为 ROUND_08 D1-N2 持续项（本轮不重复 NEW）。 |
| **打包/交付链** | rebuild STORE 前置删陈旧（:70）+ rc 捕获（:30/51/61/75/94）+ STORE 后置校验（:84-86）+ 双签验签（:97-99）+ 装机失败置码（:111-114/138）——逐段复核**全部生效**。**本轮最高价值 NEW D6-N1**：MANIFEST.md:22-23 与 INDEX_FORWARD.md:65-66 的 APK/so 哈希基准陈旧（实算三值互不一致、均非现值），破坏 MANIFEST.md:3 自述的"设备侧三方哈希核对"口径；根因 rebuild 脚本不回写基准文档。 |
| **正向纯度** | 单一真值源不达标（30 字节布局 ×4、设备 IP 多源、/data/user/0 路径 ×6、MENU_TEXT_* C 手抄）；自证判据持续（cfgtest 恒真、overtest 污染、60 局同源、色数/非黑比阈值）；**新证据 D2-N1**（G3 FAIL 零诊断——修一层后落到 gate_G3 未写 `_full.log` 的未覆盖子步）、**D3-N1**（rewind_to 注释把已实现重放说成"待落地骨架"）。无新"拿 C 照搬当依据"规则结论。 |

### 正向开发纯度专项结论

- **单一真值源**：coord.rs 公共常量 + F-16 ui_icon_pos 从源码解析（正面）；30 字节布局 ×4、设备 IP 三源、/data/user/0 路径 ×6、MENU_TEXT_* 手抄未收敛；**哈希基准三文档互不一致（D6-N1 NEW）**是新增的"多真值源"实例。
- **自证/假绿判据**：D2-N1（G3 门禁 FAIL 零诊断，决定 G3 结论可信度）、D5-04（cfgtest 恒真）、D5-05/D6（overtest 生产态污染）、D10-08（SELinux 属性锁死假绿）——多域扩散。
- **拿 C 照搬当依据**：D3-07（SPEC §8 描述 C 存档格式）持续；本轮规则主体对照 SPEC 一致，无新反汇编照搬结论；D3-N1 属"注释漂移"而非"拿 C 当依据"。
- **修后代码的再审计**：ROUND_09 D2-N1（FAIL 诊断改读 `_full.log`）修复本轮追踪到 G3 未写该文件 → D2-N1 NEW；ROUND_09 D1-N1（cells 软净化）/ D5-N1（revealed+UNKNOWN 归一）/ D9-N1/N2（钩子/读档状态）复核全部生效；F-19 文档债务（save 模块头）仍在，本轮另发现同文件新增 D3-N1 断言。

---

## 五、FIX_QUEUE F-01~F-19 + 前 9 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:664-674` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:807-815` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:527-559` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh` DEV_REAL 无属性路线（设备离线 PENDING） | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:167,899` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT + 自持 global ref | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:154-156,317,596,924,953,971` save_live_state 统一 | ✅ 已修（ROUND_09 钩子/读档出口已补）|
| F-10 困毙统计 | `gametest.rs:28-47` is_stalemate_terminal 真实判定 + :98-103 未收敛不计 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:601` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:357-374` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项，本轮静态未复核到载体 | 待修（队列）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言（工具门禁未挂 rust_all） | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（本轮复核） | 待修（需兼容评估）|
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,129` 仍在（本轮复核，与 D3-02 同源） | 待修（文档债务）|
| ROUND_09 即时修（cells 软净化 / revealed+UNKNOWN 归一 / 钩子补 begin_popup / loadsave 清 live_state / FAIL 诊断读 _full.log / ai_step 去重）| `save.rs:514-540`、`jni.rs:317-324,263-271,52`、`gametest.rs:11-16` —— 本轮逐条复核均生效（但 FAIL 诊断在 G3 不完整，见 D2-N1） | ✅ 已修（D2-N1 为修后残留）|

---

## 六、Top P2 明细（本轮无 P0/P1，列 2 条 NEW P2 + 4 条高价值 NEW P3 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D6-N1 | `dist/MANIFEST.md:22-23` + `INDEX_FORWARD.md:65-66` | Rust 交付物哈希基准三文档互不一致且全过期（实算 APK `0fb9594a…` / so `471377ad…`；文档 d5d7b71b / be4cfe0a / c9b63b07），破坏设备侧三方核对口径 | 在 `rebuild_rust_apk.sh` 打包末尾（:100 后）自动回写 MANIFEST 与 INDEX_FORWARD：用 `$OUTAPK` 与 APK 内 so 实算 md5 更新对应字段（幂等替换）；加门禁"交付后 MANIFEST 哈希 == 实际哈希"否则 FAIL；一次性把两文档现值刷成 `0fb9594a…` / `471377ad…`。 |
| 2 | D2-N1 | `game_dev_pipeline.sh:52,77-88` | G3 门禁 FAIL 零诊断——ROUND_09 改读 `_full.log` 但 gate_G3 从不写它，render_ui 输出 /dev/null、ui_* 写 gdp_G3_ui.log 无 tail | 让 gate_G3 把所有子步输出统一重定向到 `/tmp/gdp_G3_full.log`（render_ui 去 /dev/null，ui_offline/color/geometry/layout 用 `>>` 追加同一文件）；或在 gate_G3 每个 `|| return 1` 前 `tail -12` 对应日志；与 run_gate 的 `_full.log` 约定对齐，杜绝"改一层漏一层"。 |
| 3 | D1-N1 | `src/jni.rs:390` | OnCreate `new_global_ref(activity)` 失败留 pending 异常带出 JNI 边界（同函数其余两处均清） | 改为 `match je.new_global_ref(&activity_obj) { Ok(g)=>{...forget(g)}, Err(_)=>{ if je.exception_check().unwrap_or(false){let _=je.exception_clear();} } }`；或统一抽 `fn clear(je)` helper（jq_show_dialog 已有）复用于全部失败路径。 |
| 4 | D3-N1 | `src/save.rs:103-104` + `:126-138` | rewind_to 注释称"仅骨架、重放由调用方驱动"，实际已内置完整重放循环，把已实现功能说成待落地 | 重写 :102-104 注释：「本方法完成开局快照还原 + 前 cur 步逐条重放（flip/try_move），失败恢复调用方快照；无需调用方再驱动重放」；同步清理 D3-02/F-19 三处旧明棋范式注释（合并一次改完 save 注释族）。 |
| 5 | D1-N2 | `src/jni.rs:27-33,453-463` | play_sfx_with_env 持 G_ACTIVITY raw ref 与 OnDestroy DeleteGlobalRef 理论 UAF（F-08 仅覆盖 G_VIEW 渲染线程侧） | 音效播放也走"自持 global ref"策略：OnCreate 保存的 G_ACTIVITY 副本在播放前 `CloneGlobalRef`（jni crate 无安全 raw 构造则复用 wgpu_thread 的函数表 NewGlobalRef 模式），播放后 Delete；或把音效播放串行进渲染线程已受 F-08 保护的生命周期。P3 非核心，可观察不改。 |
| 6 | D5-N1 | `src/gametest.rs:45` | `is_stalemate_terminal` 的 `Winner::None => true` 死码分支误导维护者以为 guard 截断已归类困毙 | 删除 :45 分支或改为 `Winner::None => false`（与实际调用语义一致：未收敛局由 :98-103 单独判定、不计困毙）；加注释说明"未收敛局不属终局成因"，避免两处口径分叉。 |

> 修复优先级：先 #1（哈希基准，直接影响交付可核对性、纯文档+脚本可复现）、#2（G3 门禁诊断，决定 UI 门结论可信度、纯脚本）；再 #3/#4/#6（JNI 异常清理 + 注释/死码，纯逻辑可桌面回归）；#5 为 P3 观察项可暂缓。#1 是"修后不回写基准"类缺陷，建议与 rebuild 脚本加统一交付后处理钩子根治（同时覆盖未来 so 重编）。

---

## 七、方法论沉淀（本轮相对 ROUND_09 的改进）

1. **哈希基准的实算核对**：不满足于"MANIFEST 已补 Rust APK 基准（2026-11-23）"的历史结论，直接 `md5sum` 实算 APK / APK 内 so / target so 与三份文档逐值对比，抓到 d5d7b71b / be4cfe0a / c9b63b07 三个陈旧值互不一致——"基准已建立"≠"基准持续有效"，重编 so 后必须回写，这是前 9 轮"修后残留"方法在交付物域的延伸。
2. **门禁修复的逐级追踪**：ROUND_09 把 FAIL 诊断从 wrapper 日志改读 `_full.log`，本轮追踪到 gate_G3 恰恰不写 `_full.log`——修复只覆盖了"有 _full.log 的 gate"，漏掉 G3 这一分支。审计"修复本身"时按调用链逐 gate 核对日志路径约定，而非只看 run_gate 一处。
3. **规则组合边界的代数撤回**：对铁路纵线大本营删除（W-01）与工兵 BFS 目标免 walkable（W-02）两条初疑，不凭直觉报缺陷，而是通过 `is_base` col∈{1,3} 在 col2 恒假、`is_rail` 显式排 camp/base、加上 move_legal 双重目标门的代数/调用链核验后撤回——延续 ROUND_04+ 的"撤回计入"纪律。
4. **JNI 异常的逐入口对照**：不泛泛说"JNI 异常风险"，而是 14 个导出逐一列调用点，发现 OnCreate Activity global ref 失败（:390）是三处 `new_global_ref`/`new_object` 中唯一未清异常的，定位精确到行；并把"修后 G_VIEW 已保护但 G_ACTIVITY 音效侧未纳入"作为新的生命周期视角（D1-N2，P3 观察）。
5. **渲染原子性的边界穷举**：对 CPU blit 的 4 类边界（空纹理 None / dst 越界 break / src 越界 continue / 缓冲 si+3 越界）与 9-slice padding clamp、piece 源索引 saturating 逐一核对，确认无越界写后如实标"无 NEW"并记入正面观察，不强行凑规则域缺陷。
6. **诚实 NEW 数量**：前 9 轮累计 ~85 持续项，本轮可复现的新问题仅 6 条（2 P2 + 4 P3），如实标注而不编造；101 候选主要由持续项+跨域重复构成，符合"挖不到如实标注，绝不编造凑数"的纪律。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，6 条 NEW：5 条即时修 + 1 条核验为已覆盖。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D6-N1 (P2) | 三文档哈希全过期互不一致（实测 APK=0fb9594a/so=471377ad，文档记 d5d7b71b/be4cfe0a/c9b63b07）| ✅ 实算坐实 | 已修：新增 sync_rust_hash_baseline.py 从 APK 实测回写 MANIFEST+INDEX_FORWARD，挂 gate_G4（rebuild 后自动同步，幂等）；全流程后复验四 counsel 一致（新哈希 23a8e943/31476cbb 自动同步，"已最新"证明 G4 已写）|
| D2-N1 (P2) | G3 门禁 FAIL 读 _full.log 但 gate_G3 从不写它 | ✅ 坐实 | 已修：gate_G3 所有子步输出统一进 _full.log（render_ui 不再 /dev/null，失败即 cat 落盘）|
| D1-N1 (P3) | OnCreate new_global_ref 失败独漏 exception_clear | ✅ 坐实 | 已修：改 match，Err 分支 check/clear，与同函数另两处对齐 |
| D1-N2 (P3) | play_sfx 持 G_ACTIVITY raw ref 理论 UAF | 核验 | 核验为已覆盖：G_ACTIVITY 与 G_VIEW 对称（OnDestroy swap(0) 清零 + 播放侧 load!=0 守卫），且 D1-02 实锤所有 play 调用点主线程串行 + OnDestroy 主线程 → UAF 窗口不可达；不加额外锁（避免新风险）|
| D3-N1 (P3) | save.rs rewind_to 注释称"仅骨架"但已内置完整重放 | ✅ 坐实 | 已修：注释更正为"自洽完成还原+重置+重放" |
| D5-N1 (P3) | gametest Winner::None=>true 死码分支 | ✅ 坐实 | 已修：加注说明不可达（未收敛局已被 D5-N2 排除），保留 match 穷尽防御 |

**核验后计数修正**：真问题 90 中 5 条即时修 + 1 条核验为已覆盖（计数归 0），余 85 待修/队列；撤回 3 条成立。

**回归**：全流程 game_dev_pipeline.sh --device G0-G7 全 PASS；clippy 0 警 + android 编译 0 警 + cargo test 121/6/1/8 全绿。D6-N1 根治实测：G4 rebuild 产出新哈希后两文档自动同步、四 counsel 一致。

**重要设计定案**：哈希基准改为"打包时自动同步"而非手填静态值——MANIFEST/INDEX_FORWARD 哈希随每次 G4 产物更新，这是正确口径（旧静态值必然陈旧）。
