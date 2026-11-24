# 对抗审计 ROUND 08 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。C 源码 `src_rs/` 与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-18 与已修项不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。方法：**打开当前文件核实行号** + 全量通读本轮重点域（save.rs / rules.rs / ai.rs / jni.rs / ui.rs / gametest.rs / evt.rs / log.rs / wgpu_thread.rs / coord.rs / board.rs + game_dev_pipeline.sh / rust_all.sh / device.env）+ 对照 SPEC_HUMAN_PLAY §3-§5/§7/§9/§11 逐条找未测分支 + grep 消费点实证 + FIX_QUEUE/ROUND_01~07 逐项去重；**未做设备实测**。
> **并发声明（W 类）**：审计起止 `HEAD=179f12fd`（ROUND_07 闭环提交）未漂移；工作区有 `?? GATE_REPORT_G0.md` / `?? GATE_REPORT_G6.md` / `?? rev64/forward/src_rs_rust/examples/flow_test.rs` 三个未跟踪文件（ROUND_06/07 单阶段验证 + 父会话新建的流测试残留）。**审计末段父会话又并行修改 `M rev64/tools/game_dev_pipeline.sh` 并新增 `?? GATE_REPORT_G3.md`**（单阶段验证残留）——均为审计对象文件，本轮所有行号以首次打开时刻的快照为准；如果父会话已修改 D2 域相关脚本，需父会话核验后再定论，不把并发中间态冒充当前缺陷。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔已修/已知分叉/观察(不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | jni.rs 生命周期 / save / state / 死代码 | 12 | 2 | 9 | 1 | 0 | 1(W-02) | 否 |
| D2 工具链门禁 | game_dev_pipeline / rust_all / real_device / *_check | 11 | 2 | 8 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | SPEC / UI_AUTONOMOUS_DESIGN / 代码自述 | 11 | 2 | 8 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | asset / gpu / coord / quad / wgpu_thread | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | rules / ai / save / gametest / evt / hooks | 13 | 2 | 9 | 1 | 1(已知分叉) | 0 | 否 |
| D6 交付物包管理 | rebuild / so 对账 / 路径 / 报告落盘 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C / SPEC / 单一真值源 | 8 | 0 | 7 | 1 | 0 | 1(W-03) | 否 |
| D8 git 卫生 | 状态 / 提交 / 台账 / W 类并发 | 5 | 0 | 4 | 1 | 0 | 0 | 否（候选偏少，如实标注）|
| D9 正向业务对齐 | ui / jni 屏态×触摸×绘制 / 复盘游标 | 14 | 1 | 11 | 1 | 1(观察) | 1(W-01) | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 / tombstone | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **102** | **9** | **81** | **10** | **2**(表内) | **3**(单列) | **0** |

> **四类计数口径**：**真问题 90**（NEW 9 + 持续↔前轮 81，每条 file:line + ≤60 字证据；P1+ 标「待人工核定」，静态审计无设备实测不造 P0）/ **跨域重复 10**（主域标注，不重复计入真问题）/ **表内↔已修·已知分叉·观察 2**（不计真问题）/ **单列撤回误报 3**（不计入 102）/ **未开域 0**。目标 100 候选，实列 102（含 2 表内不计条目），未硬凑。
> FIX_QUEUE F-01~F-18 + 前 7 轮即时修项：本轮逐项打开当前文件确认均已落地/裁定，标「↔已修」不重复计真问题（§五逐项归档）。

---

## 二、逐域候选清单

### D1 代码质量（12 条：2 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | P2 | `src/jni.rs:383-386` vs `:395-400,417-421` — **OnCreate 失败路径 G_ACTIVITY global ref 泄漏**：`new_global_ref(activity)` 后 `forget` 保活，但 `new_object` 失败(:399)/`new_global_ref(view)` 失败(:420) 两条早退路径均未 DeleteGlobalRef；若该失败路径不走 OnDestroy，Activity 强引用永久泄漏。`if let Ok(g)=je.new_global_ref(&activity_obj){...forget(g)}` 后直接 `return null_mut()` |
| D1-N2 | NEW | P2 | `src/jni.rs:615-618` — **OnTouch 三个 getter 无异常清理**：`getAction/getX/getY` 用 `.ok().and_then()` 吞 Err 但不 `exception_check/clear`；对比 OnKey(:582)/OnUpdate(:513) 均清。pending 异常带出 JNI 边界 → 下次 JNI 调用 "No pending exception" abort。`:615 je.call_method(&ev,"getAction"...).ok()...`（全程无 clear） |
| D1-03 | 持续 | P2 | `src/jni.rs:524-528,537,636` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-07 D1-01）。`let x=bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-04 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新（↔ROUND_01-07）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | 持续 | P2 | `src/ai.rs:10-18` vs `state.rs:144-152` — 两套 rank 归一化（rank_norm vs rank_of），脏蓝 rank 13-24 处理不同（↔ROUND_01-07）。`else if v>12 { v-0xc }` |
| D1-06 | 持续 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值丢弃，净化失败仍 Some(st)（↔ROUND_01-07 D1-10）。`validate_state(&mut st); Some(st)` |
| D1-07 | 持续 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-07 D1-09）。 |
| D1-08 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-07）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-09 | 持续 | P3 | `src/log.rs:121-123` + `wgpu_thread.rs:262` — `window_release` 真调用存在（W-01 撤回旧"零调用"），但 surface 模式 `GpuRenderer.window` 无 Drop 释放（主域归 D4-04，本域降级登记）。 |
| D1-10 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done/wgpu_log_done` 只写不读死字段（↔ROUND_02-07）。 |
| D1-11 | 持续 | P2 | `src/canvas.rs:1-90` / `gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警（↔ROUND_01-07）。 |
| D1-12 | D1→D5 | 重复 | rank_norm 消费点（ai_score）归 D5 主域，本域不再计。 |

### D2 工具链门禁（11 条：2 NEW + 8 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | P2 | `src/log.rs:83-90` + `jni.rs:196,208,235,259,273,302,312,321` — **文件钩子删除失败时无内存去重会每帧重触发**：`hook_triggered` 中 `let _ = remove_file(path)` 忽略删除失败；jni.rs:290 注释自承「文件删除在 houdini 下失败」，但仅 `menutest`(:291-295) 有 `MENU_HOOK_DONE` 守卫，其余 8 个钩子无任何去重。最重：`gametest`(:321) 每帧重跑 120 局同步自测 → 渲染线程卡死；`overtest`(:302) 每帧强置 stage=Over。`Ok(_) => { let _ = std::fs::remove_file(&path); true }` |
| D2-N2 | NEW | P2 | `src/jni.rs:309` + `rev64/tools/rust_all.sh:289-290` — **overtest 去活无效 + 判据无法检重触发**：jni.rs:309 `setprop("jq.overtest","0")` 去活的是**属性**，但钩子由**文件** `/data/local/tmp/jq_hook_overtest` 触发（log.rs:84），属性写 0 对触发无影响；脚本 :290 只等 `jq.overtest_res=over_set`（属性不复位），重复触发无法被判据发现。与 D2-N1 同源但独立缺陷面。`crate::log::setprop("jq.overtest", "0");` |
| D2-03 | 持续 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级（↔ROUND_06 D2-05）。 |
| D2-04 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-07）。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-07）。 |
| D2-06 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — `set -uo pipefail` 无 `-e`（↔ROUND_01-07）。 |
| D2-07 | 持续 | P2 | `rev64/tools/rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 行数，改名保前缀仍 PASS（↔ROUND_01-07）。 |
| D2-08 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-07）。 |
| D2-09 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:77-79` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；空壳文件即 PASS（↔ROUND_02-07，承诺增强未落地）。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]（↔ROUND_01-07）。 |
| D2-11 | D2→D6 | 重复 | rebuild_rust_apk.sh 硬编码 IP / 不 source device.env 归 D6-01，本域仅登记。 |

### D3 文档一致性（11 条：2 NEW + 8 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` vs `src/save.rs:122-140` — **复盘语义规格与实现相反**：SPEC 明写「复盘=明棋范式强制全 revealed=1 / 暗棋翻棋序列不可忠实回放=设计边界（C replay.c 实证）」，但 Rust（F2 修复）已删强制翻开、并用 `flip()` 逐条回放暗棋翻棋步且专项测试通过（`dark_game_replay_with_flip_step`）。规格陈旧未同步，读者据 SPEC 会判正确实现为违规。`复盘 = 明棋范式：重建时强制全 revealed=1` |
| D3-N2 | NEW | P3 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` vs `src/save.rs:471-533` — **存档字段契约不符**：SPEC §8 称序列化含 `stale 缓存` 且 `stage∈{0,1,2}`（C SETUP=2），Rust `State` 无 stale 字段、`deserialize_state:502` 只接受 stage 0/1，`SAVE_MAGIC="JQRS1"` 自有格式——规格描述的是 C 格式，与 Rust 实际格式不同源。`全量快照：序列化整 jq_state（60 格 + ... + stale 缓存）` |
| D3-03 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-07）。 |
| D3-04 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03-07）。 |
| D3-05 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（当前 29 .rs / ≈8000 行 / 121+ 测试）（↔ROUND_02-07）。 |
| D3-06 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译（↔ROUND_01-07）。 |
| D3-07 | 持续 | P3 | `src/asset.rs:52,363` — 「当前 450×800」注释与真 surface 脱节（↔ROUND_03-07）。 |
| D3-08 | 持续 | P3 | `src/ui.rs:4` + `jni.rs:1064` — 8/9 屏态计数与 `Screen` 10 变体不符（↔ROUND_03-07）。 |
| D3-09 | 持续 | P3 | `src/wgpu_thread.rs:281-284` — 注释称「补一个 startup 标记」，紧接仅 `sleep(400ms)` 无补写（↔ROUND_03-07）。 |
| D3-10 | 持续 | P3 | `src/save.rs:24` — 注释「ui_first 红先手语义」与 `State::new`/布局 `turn=BLUE` 相反（↔ROUND_04 D3-01）。 |
| D3-11 | D3→D9 | 重复 | 状态机快照回滚归 D9 主域，本域仅登记。 |

### D4 渲染 GL（10 条：9 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔FIX_QUEUE F-02/F-17 裁定设计决策，本条仅记视觉风险）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（↔ROUND_01-07）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-07）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-07）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195-210` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值，且 :212 把旧值写回 `set_render_size` 供触摸（↔ROUND_02-07）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-07）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-07）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-07）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束（↔ROUND_06-07 D4-09）。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1 主域，本域不另计。 |

### D5 事件规则正确性（13 条：2 NEW + 9 持续 + 1 重复 + 1 已知分叉单列）

> 本轮重点：对照 SPEC_HUMAN_PLAY §3-§5/§7/§9/§11 逐段核对 + 钩子副作用实证。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-N1 | NEW | P2（待人工核定） | `src/rules.rs:206-217,220-238` — **规则层透视未翻暗子 rank**：暗棋 cfg4 雷/旗攻击门控读 `rank_of(dst)`（真实 rank），即便 `dst.revealed=false` 仍按真 rank 决定「仅工兵可攻/需挖满 3 雷」；与 SPEC §9.2「暗棋不透视（未翻目标恒给 2）」的 AI 语义不一致。当前 UI 触摸路径走同格翻子、ai_pick(:69) 也过滤未翻目标，故属潜伏分叉而非现成错位；需核定是否 C-faithful。`let dr = rank_of(dst); if st.mode==MODE_FLIP && ... (dr==RANK_MINE||dr==RANK_FLAG)` |
| D5-N2 | NEW | P2 | `src/gametest.rs:95-106,214` — **60 局自测判据恒真**：终局统计 `Winner::None => stalemates += 1` 无条件把「guard=5000 截断未收束」的局计入困毙，而测试只断言 `total==60`；若 60 局全部卡 guard（stage 仍 Play/winner=None），total 仍=60 → 测试 PASS，把「完全没收敛」伪装成「困毙覆盖」。这是 F-10 修复遗留的判据恒真缺口。`Winner::None => stalemates += 1, // 无着可走 / guard 截断兜底` + `assert_eq!(total, 60, ...)` |
| D5-03 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04 D1-01）。 |
| D5-04 | 持续 | P3 | `src/save.rs:506,510-511` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 无下界钳（↔ROUND_04 D1-02/03）。 |
| D5-05 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）（↔ROUND_01-08）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:517-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反（↔ROUND_02-07；SPEC §5.2 称二者「故意不同」但本视角记录判定分歧）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:424` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-07 / RRULE-003）。 |
| D5-08 | 持续 | P2 | `src/jni.rs:321-333` — 「60 局完整对局」设备判据消费 `run_game_selftest` 自身输出（同源自证；叠加 D5-N2 判据恒真）（↔ROUND_02-07）。 |
| D5-09 | 持续 | P2 | `src/jni.rs:197-204` — cfgtest clone probe 判据仍恒真：`writable = probe.cfg[4]==0`（设 0 后判 0）永 true，`probe.cfg==st.cfg` 还原后永 true（ROUND_07 已标注恒真但未修；污染危害已消除）。 |
| D5-10 | 持续 | P3 | `src/evt.rs:14-22,230-240` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move（↔ROUND_01-07 D5-08）。 |
| D5-11 | 持续 | P3 | `src/save.rs:122-130` — rewind 注释自相矛盾（「删强制全翻开」vs「明棋已全翻开→flip 失败既定边界」）（↔ROUND_01-07）。与 D3-N1 同源：注释与规格均停留在旧明棋范式。 |
| D5-12 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1 主域，本域仅登记。 |
| — | D5 | 已知分叉(单列) | `rules.rs:324-328` 炸弹撞旗无 SIDE_VALID / `:476` 困毙仅排雷 / `:424` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

### D6 交付物包管理（8 条：7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 10.0.182.152，不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV（↔ROUND_05-07）。 |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 dist/phase_rs_rust.apk 内 so 而非当前源码产物（↔ROUND_01-07）。 |
| D6-03 | 持续 | P2 | `src/jni.rs:241,256,468` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02-07）。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-07）。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-07）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据（↔ROUND_03-07）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 报告生成时间 2026-11-23 23:57，当前 HEAD 已 `179f12fd`；报告为一次性落盘产物，无「哪次 commit 生成」标记，交付台账与代码版本无法对账（本轮新视角，归持续）。 |
| D6-08 | D6←D2 | 重复 | rebuild IP 主域归 D6-01，本域不再计。 |

### D7 翻译忠实度（8 条：7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `gametest.rs:151-155,163-167` + `ui.rs:129-132,204-207` — 30 字节默认布局仍 3~4 处硬编码（↔ROUND_04-07 D7-01/03）。 |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（↔ROUND_02-07）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-07，待人工核定）。 |
| D7-04 | 持续 | P2 | `gametest.rs:170` vs `jni.rs:356` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04 D7-02，部分随 F10 修）。 |
| D7-05 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-07）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混（↔ROUND_03-07）。 |
| D7-07 | 持续(观察) | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |

### D8 git 卫生与规范（5 条：4 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续(W) | P3 | `git status` — 未跟踪 `GATE_REPORT_G0.md` / `GATE_REPORT_G6.md`（ROUND_06 单阶段残留）与 `examples/flow_test.rs`（本轮审计期间出现，父会话新建流测试）；均未入库即被引用/存在，工作区非 clean。`?? .../examples/flow_test.rs` |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-07 台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03-07）。 |
| D8-04 | 持续 | P3 | `git log 179f12fd` — 提交 message 自述「全流程 G0-G7 PASS / N_REPLAY 转队列」，但本轮 NEW 项（钩子重触发/判据恒真）与队列 F-18 并存，「全 PASS」口径需并列标注待修。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING 口径漂移归 D3-04，本域仅登记。 |

### D9 正向业务对齐（14 条：1 NEW + 11 持续 + 1 重复 + 1 观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-N1 | NEW | P2 | `src/jni.rs:883-896` — **Replay 前进/后退在 rewind_to 失败时游标与棋盘失配**：btn1/btn2 先 `cur_set(cur)`（:885/:893）再 `rewind_to`；而 `rewind_to` 失败时 `:135 *st=snap` 恢复棋盘但不回滚 `rp.cur` → 游标指向新步、棋盘停在旧步，下次再前进/后退从错误游标继续，复盘链断裂。`g.rp.cur_set(cur); g.rp.rewind_to(&mut g.state, cur)` |
| D9-02 | 持续 | P2 | `src/jni.rs:832-840` — 终局 overlay 上方 y 820..990（900 系）整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区（↔ROUND_01-07 D9-03）。 |
| D9-03 | 持续 | P2 | `src/jni.rs:728-736` + `ui.rs:56` — Volume 控件只改状态并 setprop，无 AudioManager 路由（↔ROUND_02-07）。 |
| D9-04 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop（↔ROUND_02-07）。 |
| D9-05 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-07）。 |
| D9-06 | 持续 | P3 | `src/jni.rs:621` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-07）。 |
| D9-07 | 持续 | P3 | `src/jni.rs:748-751` — Replay 控制条注释「view×1.25」实为 720 基准（↔ROUND_02-07）。 |
| D9-08 | 持续 | P3 | `src/jni.rs:565-566` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-07）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:809` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录，假按钮模式泛化（↔ROUND_04 D9-02）。 |
| D9-10 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义但零调用死函数（↔ROUND_05 D1-04）。 |
| D9-11 | 持续 | P3 | `src/ui.rs:294` vs `:344` — `Rect::contains` 半开 `[x,x+w)` vs `*_btn_hit` 闭区间 `<=x1`，边界 1px 语义不一致（↔ROUND_03 D9-11）。 |
| D9-12 | 持续 | P3 | `src/jni.rs:154-156,570` — `save_live_state()` 每次 BACK 无条件覆盖（未确认 mode/cfg 也存），cancel_popup 回滚快照后 live_state 已污染（ROUND_07 D9-N6，本轮复核仍在）。 |
| D9-13 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |
| — | D9 | 观察(不计) | `src/jni.rs:867-915` Replay 四出口（btn0/btn1/btn2/btn3/btn4）ROUND_07 已补 `restore_live_and_reset_rp` + begin_popup，本轮正面复核生效；唯前/后退失败路径的新缺口已单列 D9-N1，整族不再重复计。 |

### D10 真机与设备侧（10 条：9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续 | P2 | `rev64/tools/rust_all.sh:146` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-07）。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229` — 场景色数 ≥6 无原版基准（↔ROUND_03-07）。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-07）。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（↔ROUND_03-07）。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-293` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」，脚本未标注（↔ROUND_03-07）。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed（↔ROUND_04-07）。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` — tombstone 判据比较文件名字符串，系统轮转覆写同名时漏检新崩溃（↔ROUND_02；本轮重新定位）。`TOMB_BEFORE/TOMB_AFTER` |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；脚本 :191-192 自承 SELinux 可锁死写不进，锁死时旧值令判据假绿（↔ROUND_05-07）。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（↔ROUND_06-07 D10-09）。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |

---

## 三、撤回误报 / 观察（单列，不计入 101）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `ui.rs:257-263 SETTINGS_BTNS_ORIG` 索引 3=确定/4=取消 vs `jni.rs:821-835` 按 4=确定/5=取消 处理，疑「确定无效、取消却确认」的按钮错位（P1） | **撤回**：`ui.rs:355 settings_btn_hit` 对声音设置显式映射 `if i<3 {i} else {i+1}`，即 datah 索引 3/4 → 统一索引 4/5，与 jni.rs 处理完全一致；单测 `settings_btn_hit_grid`(:529-538) 双几何断言佐证。非缺陷。 |
| W-02 | `wgpu_thread.rs:107 vm.attach_current_thread()` 渲染线程退出时未见 `detach_current_thread()`，疑 JNI attach 泄漏（P2） | **撤回**：jni 0.21 `attach_current_thread()` 返回 `AttachGuard`，其 Drop 自动 detach（区别于 `attach_current_thread_permanently()`）；run() 返回即 Drop，无泄漏。 |
| W-03 | `gametest.rs:151-155` 30 字节布局 rank 分布疑不符合「每方 25 子/标准军制」 | **撤回**：实算每方 25 子，rank 计数 1×1+2×1+3×2+4×2+5×2+6×2+7×3+8×3+9×3+10×2+11×3+12×1=25（司令 1/军长 1/师长 2…军旗 1），与标准军制一致；`default_layout_valid`(:277-288) 断言佐证。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **90** | NEW 9 + 持续↔前轮 81；每条 file:line + ≤60 字证据；P1+ 标「待人工核定」，静态审计无设备实测不造 P0。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **表内↔已修/已知分叉/观察（不计真问题）** | **2** | D5 已知 RRULE 分叉单列 + D9 Replay 整族正面观察。 |
| **撤回误报（单列，不计入 101）** | **3** | W-01~W-03，打开当前文件/代数核验后不成立。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注「候选不足」，未编造。 |
| 候选条目合计 | 102（= 真问题 90 + 跨域重复 10 + 表内不计 2；W-01~W-03 另单列不计）| 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计、无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。P1 = 0（本轮 NEW 均为 P2/P3，需人工核定或设备复验，不冒充实测）。**本轮 9 条 NEW 全部为 P2（待人工核定）**。

### 本轮聚焦项结论（对应任务书 6 大重点）

| 任务书重点 | 本轮结论 |
|---|---|
| **存档/复盘深层** | serialize/deserialize round-trip 主体正确（head 拒读/cells 净化/计数钳分层清晰）；**NEW D3-N1**：SPEC §7 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反，规格陈旧；**NEW D9-N1**：Replay 前进/后退 rewind 失败时 `cur_set` 不回滚→游标/棋盘失配。F-18（N_REPLAY=512）已记不重复。 |
| **规则引擎边界** | 对照 SPEC §3-§5 逐段核对：铁路滑行/工兵 BFS/行营/大本营/困毙/炸弹撞旗主体一致；**NEW D5-N1**（暗棋 cfg4 读真实 rank = 规则层透视未翻目标，潜伏分叉，待人工核定）。已知 RRULE-001/003 + F1 分叉按纪律不重复。 |
| **AI** | `ai_score` 评分表与 SPEC §9.2 逐档一致（含暗棋不透视）；`ai_pick` 翻棋候选/难度分流/无候选 None 兜底完整。`ai_step(_me)` 未用形参、空移兜底不可达均为前轮已记持续项，本轮无新增 AI 功能分叉。 |
| **JNI 生命周期深层** | **NEW D1-N1**（OnCreate 失败路径 G_ACTIVITY global ref 泄漏）、**NEW D1-N2**（OnTouch getter 无异常清理）；OnDestroy stop→删两 GlobalRef→release_all 顺序正确（复核生效，W-02 attach/detach 撤回）。native 线程 attach/detach 无新缺口。 |
| **游戏流程端到端** | Screen 10 变体 vs OnTouch match 全接线 PASS；ROUND_07 状态机快照整族修复（☰/Replay 补 begin_popup + restore_live_and_reset_rp）复核生效；本轮仅抓到其未覆盖边界（D9-N1）。主菜单→难度→开局→走子→终局→再来一局主链通畅，无新死路。 |
| **正向纯度** | 硬编码魔数 ×1.25/×0.8、30 字节布局 ×3-4、/data/user/0 路径 ×6、设备 IP 多源——持续不达标；自证判据 **NEW D5-N2**（60 局 guard 截断算困毙，total==60 恒真）、D2-N1/N2（钩子重触发/去活无效）、D5-09（cfgtest 恒真）——多域扩散。 |

### 正向开发纯度专项结论

- **自证/假绿判据**：D5-N2（60 局 guard 截断被算困毙 + 只断言 total）、D2-N1（钩子删失败每帧重触发）、D2-N2（setprop 去活文件钩子无效）、D5-09（cfgtest clone 后仍恒真）——本轮 4 条新判据缺陷，集中在「钩子/自测」面。
- **状态一致性**：D9-N1 是 ROUND_07 快照整族修复后暴露的单一残留边界（rewind 失败路径），非整族回归；「进入覆盖屏 begin_popup / 离开 Replay 恢复 live_state」两契约本轮复核成立。
- **单一真值源**：coord.rs 公共常量 + F-16 ui_icon_pos 从源码解析（本轮复核生效）是正面进展；SPEC §7/§8（D3-N1/N2）、30 字节布局、设备 IP、/data/user/0 路径仍未收敛。
- **拿 C 照搬当依据**：D3-N2 揭示 SPEC §8 直接描述 C 存档格式（含 stale 缓存/stage=2）而 Rust 已自有格式——「照搬 C 规格当 Rust 契约」是新一轮文档侧风险；规则主体本轮无新反汇编照搬结论。

---

## 五、FIX_QUEUE F-01~F-18 + 前 7 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover | `asset.rs:366-367` 背景铺满 + 按钮 vt（F-17 裁定设计决策） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:638-648` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:800-807` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:520-553` OnEvent 名→73 表→码→sfx 真通路 | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh:165-169,340-392` DEV_REAL 无属性路线（设备离线 PENDING） | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:167,896` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT 闸门 + 线程自持 global ref | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:154-156,313,570,922,951,969` save_live_state 统一 | ✅ 已修（本轮新暴露 D9-N1 失败路径）|
| F-10 困毙统计 | `gametest.rs:35-54` is_stalemate_terminal 真实判定 | ✅ 已修（本轮新暴露 D5-N2 guard 截断仍算困毙）|
| F-11 ExitConfirm begin_popup | `jni.rs:594` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:350-367` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项（ROUND_05 D1-03），本轮静态未复核到载体 | 待修（转队列）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测已加码/名全等交叉断言（工具门禁仍未挂 rust_all，归持续 D5 面）| 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定为设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（ROUND_07 转队列） | 待修（需兼容评估）|
| ROUND_07 即时修（☰/Replay begin_popup + restore helper + cfgtest clone + --no-device SKIP + G6 取最大轮号）| `jni.rs:954-972,160-170,197-204` + `game_dev_pipeline.sh:96,156` 实证 | ✅ 已修（本轮复核生效）|

---

## 六、Top P2 明细（本轮无 P0/P1，列 9 条 NEW P2 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D2-N1 | `log.rs:83-90` + `jni.rs:196,302,321` | 文件钩子删失败时除 menutest 外无内存去重，gametest 每帧重跑 120 局 / overtest 每帧强置终局 | 抽 `HookGuard`（`HashSet<&'static str>` 或每钩子一个 AtomicBool），`hook_triggered` 成功即标记；或统一在 `run_test_hooks` 入口用一次性位图去重，覆盖全部 9 个钩子（不只 menutest）。 |
| 2 | D5-N2 | `gametest.rs:95-106,214` | 60 局自测把 guard=5000 截断（winner=None/stage=Play）计入 stalemates，`total==60` 恒真 | 把 `Winner::None` 分支单列为 `truncated` 计数并断言 `truncated==0`；或终局统计前校验 `stage==Over && winner!=None`，否则判 FAIL。设备钩子判据同步要求 `sm` 中不含截断局（jni.rs:327 的 `total==60` 加 `truncated==0` 条件）。 |
| 3 | D9-N1 | `jni.rs:883-896` | Replay 前进/后退先 cur_set 再 rewind_to，失败时棋盘回滚但游标不回滚 → 游标/棋盘失配 | 只在 `rewind_to` 成功后 `cur_set(cur)`；失败则恢复旧游标（`let old=g.rp.cur(); if !rewind {... cur_set(old)}`）；或把 cur_set 收进 rewind_to 内部保证原子性。补「rewind 失败→再前进」单测。 |
| 4 | D1-N1 | `jni.rs:383-386,395-400,417-421` | OnCreate 失败早退路径未删 G_ACTIVITY global ref | 把 G_ACTIVITY 保存延后到所有可能失败的 JNI 调用之后（:389/:415 成功后），或两条早退分支先 `DeleteGlobalRef(G_ACTIVITY.swap(0))`；补「new_object 失败×N」压力验证。 |
| 5 | D1-N2 | `jni.rs:615-618` | OnTouch getAction/getX/getY 无 exception_check/clear | 三处 `.ok()` 后统一 `if je.exception_check().unwrap_or(false){ let _=je.exception_clear(); }`（对齐 OnKey:582）；若异常则该次触摸返回 0 不消费。 |
| 6 | D2-N2 | `jni.rs:309` + `rust_all.sh:289-290` | `setprop jq.overtest 0` 去活无效（钩由文件触发）+ 判据属性不复位无法检重触发 | 删无效的 setprop，改为钩子触发后由 jni 侧一次性标记去重（同 #1）；判据加「restart 后 `jq.overtest_res` 应恢复非 over_set」的复位检测。 |
| 7 | D3-N1 | `SPEC_HUMAN_PLAY.md:196-197` vs `save.rs:122-140` | SPEC 复盘语义与 F2 后实现相反（明棋范式/暗棋不可回放 vs 已支持暗棋 flip 回放） | 修订 SPEC §7：写明「明棋按 60 格快照重放；暗棋 flip 步按 `flip()` 逐条回放（revealed 原样、不强制全翻开），F2 已覆盖；原版 C 的明棋范式为历史边界」。同步修正 save.rs:129 残留旧注释。 |
| 8 | D5-N1 | `rules.rs:206-217,220-238` | 暗棋 cfg4 雷/旗门控读真实 rank，规则层透视未翻目标 | 核定 C 行为：若原版亦按真 rank 门控则在 SPEC §3/§4 注明「规则层按真实 rank，不透明度仅在 AI 评分层」；若不应透视则对 `!dst.revealed` 目标跳过雷/旗门控（归翻棋交互）。标待人工核定，不贸然改规则。 |
| 9 | D3-N2 | `SPEC_HUMAN_PLAY.md:205,207` vs `save.rs:471-533` | SPEC §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 格式不同源 | 在 SPEC §8 增「Rust 实现子节」：明确 `SAVE_MAGIC=JQRS1`、无 stale 字段、stage∈{0,1}、字段顺序与 `serialize_state` 一致；C 格式保留作事实源对照而非 Rust 契约。 |

> 修复优先级：先 #1/#2（钩子每帧重触发 + 60 局恒真，直接决定判据可信度），再 #3/#4/#5（状态/生命周期/异常清理，纯逻辑可桌面回归），最后 #6~#9（去活判据/SPEC 同步/规则核定）。#1 与 #6 同源「钩子去重」，建议合并为一个 HookGuard helper 根治。

---

## 七、方法论沉淀（本轮相对 ROUND_07 的改进）

1. **钩子副作用穷举 + 去重守卫对照**：ROUND_07 已区分 clone probe（合法）与生产态污染（cfgtest/overtest），本轮进一步对 `run_test_hooks` 全部 9 个钩子逐一核对「删失败是否重触发」，发现只有 menutest 有内存去重（D2-N1），并把「setprop 去活文件钩子无效」（D2-N2）作为独立缺陷面——不停在「钩子已改 clone」的旧结论。
2. **判据恒真的第二层解剖**：ROUND_05 F-10 修了「困毙统计恒 0」，本轮沿同一数据流再下一层，发现 `Winner::None => stalemates+=1` + 只断言 `total==60` 仍让「全部 guard 截断」假 PASS（D5-N2）——修一层后继续审下一层，不被「已修」掩盖。
3. **规格↔实现双向对账**：不只查代码是否符合规格（D5-N1 规则层透视），也查规格是否落后于实现（D3-N1 复盘语义、D3-N2 存档格式），识别「拿 C 规格当 Rust 契约」的文档侧风险。
4. **失败路径字面追踪**：D1-N1 沿 OnCreate 的三条早退路径（JNIEnv from_raw / new_object / new_global_ref）逐个检查 global ref 配对释放；D9-N1 沿 rewind 失败分支检查 `cur_set` 的原子性——都是「成功路径正确但失败路径留缺口」类问题。
5. **诚实撤回不凑数**：W-01（Settings 索引映射疑错位）、W-02（JNI attach 未 detach）、W-03（布局子数不符）三条初疑经打开当前文件/代数核验后全部撤回并单列，未把正确实现当缺陷计数——延续 ROUND_04+ 的撤回纪律。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，4 条高价值 NEW 即时修复：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D2-N1 (NEW) | 文件钩子删除失败时 8 个钩子每帧重触发，gametest 每帧重跑 120 局卡死渲染线程 | ✅ 坐实（jni.rs:290 自承删除失败）| 已修：log.rs::hook_triggered 加进程内去重集合（OnceLock<Mutex<HashSet>>），触发过一次即 false，不依赖文件删除 |
| D5-N2 (NEW) | 60局自测 guard 截断局算 stalemates，total 恒==60 判据恒真 | ✅ 坐实 | 已修：Winner::None 只有 stage==Over 才算困毙终局，未收敛局不计入→total<60→判据 FAIL 暴露 |
| D9-N1 (NEW) | Replay 前进/后退 rewind 失败时 cur_set 不回滚→游标与棋盘失配 | ✅ 坐实 | 已修：rewind 成功才提交游标，失败回滚 old |
| (流程自抓) | G6 报告行缺失——ROUND_08 的 "08" 在 $(()) 里是非法八进制→next 算错 | ✅ 实跑发现 | 已修：`$(( 10#${last} + 1 ))` 强制十进制 |

另：G3 新增端到端流程门（examples/flow_test.rs：菜单→难度→开局→走子→终局→重开+退出确认，明暗各15项）。

**核验后计数修正**：真问题 90 中 3 条即时修 + 1 条流程自抓修，余 87 待修/队列；撤回 3 条成立。

**回归**：全流程 game_dev_pipeline.sh --device G0-G7 全 PASS（含新 flow_test 端到端门 + G6 八进制修复后正常出报告）；clippy 0 警 + android 编译 0 警。
