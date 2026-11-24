# 对抗审计 ROUND 09 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。C 源码 `src_rs/` 与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-18 与已修项不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。方法：**打开当前文件核实行号** + 全量通读本轮重点域（rules.rs / save.rs / ai.rs / evt.rs / state.rs / board.rs / gametest.rs / wgpu_thread.rs / log.rs / jni.rs / ui.rs + game_dev_pipeline.sh / rust_all.sh / device.env / real_device.sh）+ 对照 SPEC_HUMAN_PLAY §3-§5/§7/§8/§9/§11 逐条找未测分支 + grep 消费点实证 + FIX_QUEUE/ROUND_01~08 逐项去重；**未做设备实测**。
> **并发声明（W 类）**：审计起始 HEAD=`2a76d184`，结束 HEAD=`bebed989`；漂移仅 `.gitignore` 一条（新增 GATE_REPORT_G* 忽略规则），**源码零改动**，本轮全部行号以当前文件为准，不受并发影响。审计开始时有 `?? GATE_REPORT_G0/G3/G6.md` 三个未跟踪单阶段报告，被 `bebed989` 以 ignore 规则处理。
> **本轮重点（任务书未覆盖区）**：规则引擎最深层边界 / 存档 JQRS1 字段与脏数据策略 / AI 无候选与难度分流 / 事件契约 7 码→6 名 / 渲染线程生命周期 / 新流程门 flow_test.rs + game_dev_pipeline.sh 修后残留。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | 表内↔已修/已知分叉/观察(不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | save/ai/state 数据模型 / 冗余 / 净化契约 | 12 | 2 | 9 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | game_dev_pipeline / rust_all / real_device / *_check | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | SPEC / 代码自述 / save 模块头 / docs_rs | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | asset / gpu / coord / quad / wgpu_thread | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | rules / save / ai / evt / gametest / hooks | 15 | 1 | 12 | 1 | 1(已知分叉) | 0 | 否 |
| D6 交付物包管理 | rebuild / so 对账 / 路径 / 报告落盘 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C / SPEC / 单一真值源 | 8 | 0 | 6 | 1 | 1(观察) | 0 | 否 |
| D8 git 卫生 | 状态 / 提交 / 台账 / W 类并发 | 5 | 0 | 4 | 1 | 0 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | ui / jni 钩子与复盘 / 新流程门 flow_test | 15 | 4 | 9 | 1 | 1(观察) | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 / tombstone | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **105** | **9** | **83** | **10** | **3**(表内) | **3**(单列 W) | **0** |

> **四类计数口径**：**真问题 92**（NEW 9 + 持续↔前轮 83，每条 file:line + ≤60 字证据；P1+ 标「待人工核定」，静态审计无设备实测不造 P0）/ **跨域重复 10**（主域标注，不重复计入真问题）/ **撤回误报 3**（W-01~W-03 单列，不计入 105）/ **未开域 0**。表内另有「已知 RRULE 分叉 1 + 正面观察 2」不计真问题。目标 100 候选，实列 105（含 3 条表内不计条目），未硬凑。
> FIX_QUEUE F-01~F-18 + 前 8 轮即时修项：本轮逐项打开当前文件确认均已落地/裁定，标「↔已修」不重复计真问题（§五逐项归档）。

---

## 二、逐域候选清单

### D1 代码质量（12 条：2 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | **P2** | `src/save.rs:514-521` — **存档 cells 字段"硬拒整档"与规格/模块自述"就地净化"相反**：SPEC §8(:208) 明定 cells 越域格归零（软净化），模块头(:489)亦写"越域格→就地净化(rank=0/side=0xFF/revealed=false)"，但实现 `Side::from_raw(side_raw)?`(非法 side 整档拒读)、`revealed "2"=>return None`(整档拒读)、`parse::<u8>().ok()?`(越整数拒读)；测试 :573-577 还把"revealed=2 拒读"固化为正确行为。单格脏字段应净化却拒掉整份存档。`let side = Side::from_raw(side_raw)?; ... "2" => return None` |
| D1-N2 | NEW | P3 | `src/gametest.rs:11-23` — `ai_step(_me, level)` 对同一状态**连调两次 `ai_pick`**（:13 取非翻步，失败再 :19 取翻步），ai_pick 是纯确定性函数，第二次调用结果被第一次完全决定；冗余 O(N²) 遍历 60 格×2，60 局自测钩子在渲染线程执行时放大（纯逻辑无功能影响，降级 P3）。`if let Some(mv)=ai::ai_pick(st,level){...} if let Some(mv)=ai::ai_pick(st,level){...}` |
| D1-03 | 持续 | P2 | `src/jni.rs:626,636` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-08 D1-01）。`let x=bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-04 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新（↔ROUND_01-08）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | 持续 | P2 | `src/ai.rs:10-18` vs `state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨），脏蓝 rank 13-24 处理不同（↔ROUND_01-08）。`else if v>12 { v-0xc }` |
| D1-06 | 持续 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值丢弃；cells 净化已在前置循环做，但契约不自明（↔ROUND_01-08）。`validate_state(&mut st); Some(st)` |
| D1-07 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-08 D1-09）。 |
| D1-08 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-08）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-09 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done`/`wgpu_log_done` 只写不读死字段（↔ROUND_02-08）。 |
| D1-10 | 持续 | P2 | `src/canvas.rs:1-90` / `gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警（↔ROUND_01-08）。 |
| D1-11 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用死函数，且不重建布局（若接上开空/旧盘）（↔ROUND_02-08）。 |
| D1-12 | D1→D5 | 重复 | rank_norm 消费点（ai_score）归 D5 主域，本域不再计。 |

### D2 工具链门禁（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | **P2** | `rev64/tools/game_dev_pipeline.sh:41,51` — **门禁 FAIL 零诊断**：`run_gate` 把 gate_* 的 stdout 重定向到 `/tmp/gdp_${id}.log`，但 gate_G1/G2/G4/G5/G7 在各自函数内又把真实命令输出重定向到 `/tmp/gdp_${id}_full.log`；:51 FAIL 分支 `tail -8 /tmp/gdp_${id}.log` 读到的是空包装日志 → 门禁失败时报告/tail 无任何根因（只能靠记住 `_full.log` 另查）。`tail -8 /tmp/gdp_${id}.log` |
| D2-02 | 持续 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级（↔ROUND_06-08）。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`（↔ROUND_01-08）。 |
| D2-04 | 持续 | P2 | `rev64/tools/rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数，改名保前缀仍 PASS（↔ROUND_01-08）。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-08）。 |
| D2-06 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-08）。 |
| D2-07 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-08）。 |
| D2-08 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:77-79` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；空壳文件即 PASS（↔ROUND_02-08，承诺增强未落地）。 |
| D2-09 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline_check 失败（RC≠0）置 fail=1 后仍继续跑 ui_color_check（读同批陈旧 PNG），级联假判据（↔ROUND_04 D2-01）。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]（↔ROUND_01-08）。 |
| D2-11 | D2→D6 | 重复 | rebuild 硬编码 IP / 不 source device.env 归 D6-01，本域仅登记。 |

### D3 文档一致性（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P3 | `src/save.rs:4,95,129` — **模块文档停留在旧明棋范式，与 F2 修复后实现相反**：模块头(:4)「复盘=明棋范式(强制全 revealed=1)」、rewind 契约(:95)「② 重放前全翻开」、flip 步注释(:129)「明棋范式下已全翻开→flip 失败属既定边界」——但 :122-124 已明确删强制翻开、暗棋 flip 步回放专项测试通过（`dark_game_replay_with_flip_step`）。读者据模块头会把正确实现误判为违规。`//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）` |
| D3-02 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-08）。 |
| D3-03 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03-08）。 |
| D3-04 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（当前 21 .rs / ≈8200 行 / 121+ 测试）（↔ROUND_02-08）。 |
| D3-05 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — SPEC 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反（↔ROUND_08 D3-N1）。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — SPEC §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 自有格式不同源（↔ROUND_08 D3-N2）。 |
| D3-07 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译（↔ROUND_01-08）。 |
| D3-08 | 持续 | P3 | `src/asset.rs:52,363` — 「当前 450×800」注释与真 surface 脱节（↔ROUND_03-08）。 |
| D3-09 | 持续 | P3 | `src/ui.rs:4` + `jni.rs:1059` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 `Screen` 10 变体不符（↔ROUND_03-08）。 |
| D3-10 | 持续 | P3 | `src/wgpu_thread.rs:281-284` — 注释称「补一个 startup 标记」，紧接仅 `sleep(400ms)` 无补写（↔ROUND_03-08）。 |
| D3-11 | D3→D9 | 重复 | 状态机钩子/复盘出口归 D9 主域，本域仅登记。 |

### D4 渲染 GL（10 条：9 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔FIX_QUEUE F-02/F-17 裁定设计决策，仅记视觉风险）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（↔ROUND_01-08）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-08）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-08）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-212` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值，且写回 `set_render_size` 供触摸（↔ROUND_02-08）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-08）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-08）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-08）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束（↔ROUND_06-08）。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1 主域，本域不另计。 |

### D5 事件规则正确性（15 条：1 NEW + 12 持续 + 1 重复 + 1 已知分叉单列）

> 本轮核心域：对照 SPEC_HUMAN_PLAY §3-§5/§9/§11 逐段核对规则结算/存档/AI/事件 + 钩子副作用实证。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-N1 | NEW | P3 | `src/rules.rs:471-481` + `:493-495` — **脏存档「已翻但 side=0xFF」格在困毙扫描中两个分支都落空**：未翻暗子扫描要求 `!c.revealed`（:475），可动子扫描又 `if !c.revealed || c.side==SIDE_UNKNOWN {continue}`（:493）→ revealed=true 且 side=UNKNOWN 的格既不算"可翻"也不算"可动"，可被误判该方困毙。正常路径翻棋会定色故不可达，属脏档（validate_state 不校验 revealed+UNKNOWN 组合）潜伏边界。`if !c.revealed && ...` + `if !c.revealed || c.side==SIDE_UNKNOWN { continue; }` |
| D5-02 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04-08）。 |
| D5-03 | 持续 | P3 | `src/save.rs:506,510-511` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 无下界钳（↔ROUND_04-08）。 |
| D5-04 | 持续 | P2 | `src/jni.rs:196-205` — cfgtest clone probe 判据仍恒真：`writable=probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true（ROUND_07 已标注，污染已消除但恒真未修）（↔ROUND_08 D5-09）。 |
| D5-05 | 持续 | P2 | `src/jni.rs:302-309` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`（ROUND_08 dedup 后只触发一次，但单次的不可逆污染仍在；`setprop jq.overtest 0` 去活无效——钩由文件触发）（↔ROUND_07/08 D5-N2/D2-N2）。 |
| D5-06 | 持续 | P2 | `src/jni.rs:321-333` — 「60 局完整对局」判据消费 `run_game_selftest` 自身输出（同源自证；D5-08 guard 截断修复后 total 可<60 暴露，但仍同源）（↔ROUND_02-08）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）（↔ROUND_01-08）。 |
| D5-08 | 持续 | P2 | `src/rules.rs:517-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反（↔ROUND_02-08；SPEC §5.2 称"故意不同"）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:424` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-08 / RRULE-003）。 |
| D5-10 | 持续 | P2 | `src/rules.rs:220-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)`（真实 rank），即便 `!dst.revealed` 仍按真 rank 决定攻击门槛 → 规则层透视未翻目标（↔ROUND_08 D5-N1，待人工核定 C-faithful）。 |
| D5-11 | 持续 | P3 | `src/evt.rs:14-22,260-262` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move（↔ROUND_01-08）。 |
| D5-12 | 持续 | P3 | `src/save.rs:122-130` — rewind 注释自相矛盾（"删强制全翻开" vs "明棋已全翻开→flip 失败既定边界"）（↔ROUND_01-08，与 D3-N1 同源）。 |
| D5-13 | 持续 | P3 | `src/save.rs:16 N_REPLAY=512` — 和棋上限 1000 步，复盘容量 512 → 长局后半程静默截断（↔FIX_QUEUE F-18，需兼容评估）。 |
| D5-14 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1 主域，本域仅登记。 |
| — | D5 | 已知分叉(单列) | `rules.rs:313-329` 炸弹撞旗无 SIDE_VALID / `:476` 困毙仅排雷 / `:424` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

### D6 交付物包管理（8 条：7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 10.0.182.152，不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV（↔ROUND_05-08）。`adb -s 10.0.182.152:5555 install -r` |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS（↔ROUND_01-08）。 |
| D6-03 | 持续 | P2 | `src/jni.rs:241,256,468` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02-08）。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-08）。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-08）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据（↔ROUND_03-08）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 报告生成时间固定、无「哪次 commit 生成」标记，交付台账与代码版本无法对账（↔ROUND_08）。 |
| D6-08 | D6←D2 | 重复 | rebuild IP 主域归 D6-01，本域不再计。 |

### D7 翻译忠实度（8 条：6 持续 + 1 重复 + 1 观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:156-160,168-172` — 30 字节默认布局仍 **4 处**硬编码（明暗两布局 + difficulty_select + restart），字节相同无单一真值源（↔ROUND_04-08）。 |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（↔ROUND_02-08）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-08，待人工核定是否刻意）。 |
| D7-04 | 持续 | P2 | `gametest.rs:175` vs `jni.rs:356` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04-08）。 |
| D7-05 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-08）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混（↔ROUND_03-08）。 |
| D7-07 | 持续(观察) | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |

### D8 git 卫生与规范（5 条：4 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续(W) | P3 | `git log 2a76d184→bebed989` — 审计期间 HEAD 漂移（仅 .gitignore 新增 GATE_REPORT_G* 忽略规则）；开始时的 `?? GATE_REPORT_G0/G3/G6.md` 被 ignore 处理，源码零改动，本轮行号全按当前文件复核。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-08 台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03-08）。 |
| D8-04 | 持续 | P3 | `git log 179f12fd/2a76d184` — 提交 message 自述「全流程 G0-G7 PASS」，但本轮 NEW 项与队列 F-18 并存，「全 PASS」口径需并列标注待修。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING 口径漂移归 D3-03，本域仅登记。 |

### D9 正向业务对齐（15 条：4 NEW + 9 持续 + 1 重复 + 1 观察）— **本轮 NEW 集中区：钩子出口 + 新流程门**

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-N1 | NEW | **P2** | `src/jni.rs:312-318` — **replayuitest 钩子进 Replay 调了 `save_live_state()`(:313) 但未调 `begin_popup()`**，与 ROUND_07 已修的另外三条 Replay 入口（:939/:913/:949 均补 begin_popup）不一致：钩子路径 BACK 经 `cancel_popup` 回陈旧 screen_snap（常 Menu/IngameMenu）而非 Game，屏态错乱。补 begin_popup 只在游戏内入口做了，钩子入口漏网。`with_lock(\|...\| { u.screen=Replay; });`（无 begin_popup） |
| D9-N2 | NEW | **P2** | `src/jni.rs:259-270` — **loadsave 钩子读入存档后只重建 `g.rp`，不清 `g.live_state`、不清 undo 栈**：若在有 live_state（复盘/覆盖屏）时触发读档，后续「返回对局」`restore_live_and_reset_rp`(:160-170) 优先取回旧 live_state，覆盖刚读入的新存档局面 → 读档结果被丢弃。`g.state = ls; g.rp = Replay::new(&g.state);`（无 live_state=None / clear_undo） |
| D9-N3 | NEW | **P2** | `examples/flow_test.rs:69-72` — **G3 新端到端流程门的「终局」段靠 `rules::on_draw(&mut st)` 直接强制注入**，非真实对弈收束（前段 40 步走子后未判任何胜负即强制和棋）；`check("终局winner=DRAW")` 验证的是 on_draw 单元行为（必然成功），门名「菜单→难度→开局→走子→终局」对"终局可达性"是判据自证。`rules::on_draw(&mut st); check(...st.winner==Winner::Draw)` |
| D9-N4 | NEW | **P2** | `examples/flow_test.rs:83-93` — **退出确认流程门直接 `ui.begin_popup(&st); ui.screen=Screen::ExitConfirm;` 手工设屏态**，绕过 jni.rs OnKey(:565-605)/OnTouch 的真实迁移路径；而 ROUND_07 D9-N1~N7 的 begin_popup/live_state 缺陷族**全部位于 JNI 胶水层**，此门纯逻辑层完全不可检出。G3 报告宣称「端到端流程 PASS」名不副实（覆盖的是 Ui 方法，不是输入→屏态链）。`ui.begin_popup(&st); ui.screen = Screen::ExitConfirm; ui.exit_confirm(false);` |
| D9-02 | 持续 | P2 | `src/jni.rs:832-840` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区（↔ROUND_01-08）。 |
| D9-03 | 持续 | P2 | `src/jni.rs:728-736` + `ui.rs:56` — Volume 控件只改状态并 setprop，无 AudioManager 路由（↔ROUND_02-08）。 |
| D9-04 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，数字仅 setprop（↔ROUND_02-08）。 |
| D9-05 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-08）。 |
| D9-06 | 持续 | P3 | `src/jni.rs:621` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-08）。 |
| D9-07 | 持续 | P3 | `src/jni.rs:748-751` — Replay 控制条注释「view×1.25」实为 720 基准（↔ROUND_02-08）。 |
| D9-08 | 持续 | P3 | `src/jni.rs:565-566` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-08）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:809` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录（↔ROUND_04-08）。 |
| D9-10 | 持续 | P3 | `src/jni.rs:154-156,589` — `save_live_state()` 每次 BACK 无条件覆盖（未确认 mode/cfg 也存），cancel_popup 回滚快照后 live_state 已污染（↔ROUND_07 D9-N6）。 |
| D9-11 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |
| — | D9 | 观察(不计) | `src/jni.rs:160-170,857-972` Replay 四出口 ROUND_07 已补 `restore_live_and_reset_rp` + begin_popup，本轮正面复核生效；唯钩子出口（D9-N1）与读档出口（D9-N2）、rewind 失败路径（ROUND_08 D9-N1 已修）为整族残留边界，不再重复计。 |

### D10 真机与设备侧（10 条：9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续 | P2 | `rev64/tools/rust_all.sh:146` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-08）。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229` — 场景色数 ≥6 无原版基准（↔ROUND_03-08）。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-08）。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（↔ROUND_03-08）。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」，脚本未标注（↔ROUND_03-08）。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed（↔ROUND_04-08）。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` — tombstone 判据比较文件名字符串，系统轮转覆写同名时漏检新崩溃（↔ROUND_02）。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；脚本 :191-192 自承 SELinux 可锁死写不进，锁死时旧值令判据假绿（↔ROUND_05-08）。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（↔ROUND_06-08）。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |

---

## 三、撤回误报 / 观察（W-01~W-03 单列，不计入 105）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `examples/flow_test.rs:38,77` 断言「开局50子」与 30 字节布局含 6 个 0 疑冲突（应 48 子）→ 疑门恒 FAIL | **撤回**：布局 30 字节第 6/8/12/16/18 共 **5** 个 0（非 6），25 非零×2 侧=50；`gametest.rs:283-288 default_layout_valid` 双 25 子断言佐证。门断言正确。 |
| W-02 | `src/jni.rs:312-318` replayuitest 钩子疑连 `save_live_state()` 都漏（ROUND_04 D9-03 旧结论） | **部分成立/重新定位**：F-09 已在 :313 补 `save_live_state()`，live_state 保存不缺；真正缺口是**漏 begin_popup**（已单列 D9-N1），不重复计旧项。 |
| W-03 | `src/log.rs:83-90 hook_triggered` 疑文件删失败仍每帧重触发（ROUND_08 D2-N1 旧结论） | **撤回**：ROUND_08 修复已生效——`FIRED: OnceLock<Mutex<HashSet>>`(:85-103) 进程内去重，触发过一次即 false，不依赖文件删除。当前无每帧重触发，不重复计。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **92** | NEW 9 + 持续↔前轮 83；每条 file:line + ≤60 字证据；P1+ 标「待人工核定」，静态审计无设备实测不造 P0。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **表内↔已修/已知分叉/观察（不计真问题）** | **3** | D5 已知 RRULE 分叉单列 + D7 ui_icon_pos 正面观察 + D9 Replay 整族正面观察。 |
| **撤回误报（单列，不计入 105）** | **3** | W-01~W-03，打开当前文件/代数核验后不成立或重新定位。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注「候选不足」，未编造。 |
| 候选条目合计 | 105（= 真问题 92 + 跨域重复 10 + 表内不计 3；W-01~W-03 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计、无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。P1 = 0。**本轮 9 条 NEW 全部 P2/P3**（需人工核定或桌面单测复验，不冒充实测）。

### 本轮聚焦项结论（对应任务书 7 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **规则引擎最深层** | 对照 SPEC §3-§5 逐段核对吃子/炸弹同归/地雷/军旗/行营安全岛/铁路工兵 BFS/困毙：主体结算与规格一致，**已知 RRULE-001/003 + F1 分叉按纪律不重复计**。NEW 仅 D5-N1（脏档 revealed+0xFF 格在困毙扫描中两分支落空的潜伏边界，P3）。真正的深层问题在**存档净化契约**（D1-N1）。 |
| **存档格式兼容** | **本轮最有价值 NEW D1-N1**：JQRS1 反序列化的 cells 字段实现「硬拒整档」，与 SPEC §8 + 模块自述的「越域格就地净化」直接相反，且测试固化了错误行为；D3-N1 揭露 save 模块头停留在旧明棋范式。F-18（N_REPLAY=512）持续。serialize/deserialize 主链 round-trip 本身正确（W-01 旁证）。 |
| **AI 边界** | `ai_score` 评分表与 SPEC §9.2 逐档一致，`ai_pick` 翻棋候选/难度分流/无候选 None 兜底完整。**无新 AI 功能分叉**；NEW D1-N2 为 ai_step 双调 ai_pick 的冗余（P3）。rank_norm vs rank_of 双实现、ai_step(_me) 未用形参均为前轮持续项。 |
| **事件契约** | `EV_NAME` 7 码→6 名（EV_MOVE/EV_MINE 同名）、`sfx_for_code` vs `sfx_for_name(ev_name)` 7 码交叉测试、EventCounter 码分流——本轮正面复核**全部成立**（evt.rs:299-301 交叉断言真在）。EV_MINE 按名分发恒归 EV_MOVE（D5-11）、cfgtest 恒真（D5-04）为持续缺口。 |
| **渲染线程/生命周期** | F-08（STARTING CAS + spawn 回滚 + COMMIT 闸门 + 线程自持 global ref）复核生效；`stop()` join 逻辑、attach/detach（AttachGuard Drop）、每帧 exception_clear 均正确。**无新生命周期 P0/P1**；cached_size 不刷新（D4-05）、surface 窗口无 Drop（D4-04）为持续。 |
| **正向纯度** | **新证据**：D9-N3/N4（新流程门用强制 on_draw + 直接设屏态代替真实链，判据自证 + 绕过被测胶水层）、D2-N1（门禁 FAIL 零诊断）、D1-N1（测试固化错误净化策略）。持续魔数 ×1.25/×0.8、30 字节布局 ×4、/data/user/0 路径 ×6、设备 IP 多源。 |
| **新流程门 flow_test.rs / game_dev_pipeline.sh 修后残留** | ROUND_08 四项修复（hook 去重 / 60 局 guard / rewind 回滚 / G6 八进制）本轮逐条复核**全部生效**（W-03 + G6 `10#` 实证）。但暴露 **4 条 NEW**：D2-N1（FAIL tail 读空日志）、D9-N3/N4（flow_test 强制终局 + 绕过 JNI）、D9-N1（钩子出口漏 begin_popup）——「修后残留」确是新审计对象。 |

### 正向开发纯度专项结论

- **单一真值源**：30 字节布局 4 处（D7-01）、设备 IP 多源（D6-01/D10-09）、/data/user/0 路径 ×6（D6-03）、MENU_TEXT_* C 手抄（D7-02）——不达标。coord.rs 公共常量 + F-16 ui_icon_pos 从源码解析（D7-07 观察）是正面进展。
- **自证/假绿判据**：D1-N1（测试固化 cells 硬拒）、D9-N3（强制 on_draw 冒充终局可达）、D9-N4（绕过被测 JNI 层）、D2-N1（FAIL 零诊断）、D5-04（cfgtest 恒真）——多域扩散。
- **拿 C 照搬当依据**：D3-06（SPEC §8 直接描述 C 存档格式）、D7-03（声称对齐 C 但 letterbox 已分叉，待人工核定）；本轮规则主体无新反汇编照搬结论。

---

## 五、FIX_QUEUE F-01~F-18 + 前 8 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:638-648` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:800-807` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:520-553` OnEvent 名→73 表→码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh:165-169,336-392` DEV_REAL 无属性路线 | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:167,896` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT + 自持 global ref | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:154-156,313,570,922,951,969` save_live_state 统一 | ✅ 已修（本轮暴露钩子/读档出口 D9-N1/N2）|
| F-10 困毙统计 | `gametest.rs:35-54` is_stalemate_terminal 真实判定 + :105-109 未收敛不计 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:594` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:350-367` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项，本轮静态未复核到载体 | 待修（转队列）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言（工具门禁未挂 rust_all） | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在 | 待修（需兼容评估）|
| ROUND_08 即时修（hk 去重 / 60局 guard / rewind 回滚 / G6 八进制 / flow_test 新门）| `log.rs:85-103` FIRED HashSet、`gametest.rs:105-109`、`jni.rs` rewind 成功才提交游标、`game_dev_pipeline.sh:100 10#`、`examples/flow_test.rs` —— 本轮逐条复核生效 | ✅ 已修（但新门自身暴露 D9-N3/N4）|

---

## 六、Top P2 明细（本轮无 P0/P1，列 9 条 NEW P2 供下轮修复输入；P3 项 D1-N2/D5-N1/D3-N1 见正文）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D1-N1 | `src/save.rs:514-521` + `SPEC_HUMAN_PLAY.md:208` | cells 字段硬拒整档（side/revealed/越整数 `?`/`return None`）与规格"越域格就地净化"相反，且测试 :573-577 固化错误 | 把 cells 三字段改为软净化：非法 side → `SIDE_UNKNOWN`、revealed 非 0/1 → false、rank 解析失败 → `RANK_EMPTY`，仅 cell 归零不拒整档；区分"头/枚举域硬拒"与"cells 软净化"两层；同步改 :573-577 测试断言，加"单格脏字段不丢整档"回归。 |
| 2 | D9-N1 | `src/jni.rs:312-318` | replayuitest 钩子进 Replay 补了 save_live_state 但漏 begin_popup，BACK 回陈旧 screen_snap | 在 :312 钩子分支统一先 `with_lock(\|st,u,_c\|{u.begin_popup(st); u.screen=Replay;})`（与 :939 同模式）；把"进 Replay 四入口 + 钩子入口"抽 `enter_replay()` helper 强制 begin_popup，杜绝再漏。 |
| 3 | D9-N2 | `src/jni.rs:259-270` | loadsave 读档后不清 live_state/undo，旧 live_state 在"返回对局"覆盖新读档局面 | 读档成功后 `with_game(\|g\|{ g.state=ls; g.live_state=None; g.rp=Replay::new(&ls); g.ui.clear_undo(); ... })`；补"复盘态→读档→返回对局"端到端单测断言取到的是读档局面。 |
| 4 | D9-N3 | `examples/flow_test.rs:69-72` | G3 端到端门终局段靠强制 on_draw 注入，验证的是 on_draw 单元行为而非真实终局可达 | 改为驱动真实收束：循环走子直到 `stage==Over`（复用 ai::ai_pick + rules::try_move，带 guard 上限），断言终局成因合法（winner!=None 或 stalemate）；或诚实把该 check 改名为"on_draw 终局态合法"，不再声称"完整流程终局"。 |
| 5 | D9-N4 | `examples/flow_test.rs:83-93` | 退出确认门直接设屏态，绕过 jni.rs OnKey/OnTouch（ROUND_07 缺陷族所在胶水层） | 在 flow_test 增一条"经 OnKey 语义等价路径"的断言，或把 jni.rs 的屏态迁移逻辑抽成可桌面测的纯函数（如 `handle_back(u,st)`）供 flow_test 直接调用，使门真正覆盖输入→屏态链；G3 报告措辞改为"Ui 层流程门"以诚实边界。 |
| 6 | D2-N1 | `game_dev_pipeline.sh:41,51` | 门禁 FAIL 时 tail 读空包装日志，零诊断 | 统一日志路径：run_gate 与各 gate_* 用同一个 `$LOG` 变量；或 FAIL 分支 `tail -8 /tmp/gdp_${id}_full.log 2>/dev/null || tail -8 /tmp/gdp_${id}.log`；报告 RESULTS 里附失败日志末行。 |
| 7 | D5-04 | `src/jni.rs:196-205` | cfgtest clone probe 判据恒真（set 0→check 0 + 还原后自等），永不 FAIL | 改为有鉴别力不变量：`probe.cfg[4]=alt`（取与 saved 不同的值），断言 `probe.cfg[4]!=saved[4]` 证明写入生效，再 `probe.cfg=saved` 断言 `probe.cfg==st.cfg` 证明还原；否则把该钩子从覆盖矩阵证据中降级为"静态语义"。 |
| 8 | D5-05 | `src/jni.rs:302-309` | overtest 钩子污染生产 stage/winner；`setprop jq.overtest 0` 去活无效（钩由文件触发） | 终局横幅渲染钩子改在 board_snapshot 注入探针 stage（clone 渲染）而非改生产 st；删无效 setprop；判据加"钩子后 restart→stage 恢复 Play"复位检测，杜绝假终局态残留。 |
| 9 | D3-N1 | `src/save.rs:4,95,129` | save 模块头/rewind 契约/flip 步注释停留旧明棋范式，与 F2 实现相反 | 重写模块头 §7 与 :95/:129 注释：「明棋按 60 格快照重放；暗棋 flip 步按 `flip()` 逐条回放（revealed 原样，不强制全翻开），F2 已覆盖；原版 C 明棋范式为历史边界」。与 SPEC §7（ROUND_08 D3-N1 待修）一并同步。 |

> 修复优先级：先 #1（存档净化契约，纯逻辑可桌面单测、影响脏档兼容性）、#2/#3（钩子/读档状态一致性，纯逻辑）、#4/#5（新流程门可信度，决定是否真正端到端）、#6（门禁可诊断性）；再 #7/#8（判据恒真/生产态污染，直接影响判据可信度）、#9（文档同步）。#2/#3 与 ROUND_07 快照整族同源，建议合并 `enter_overlay/leave_overlay` helper 根治。

---

## 七、方法论沉淀（本轮相对 ROUND_08 的改进）

1. **规格↔代码双向对账的第三层**：ROUND_08 已发现 SPEC §7/§8 落后于实现（D3-N1/N2），本轮进一步发现**代码模块自述也落后于自己的实现**——save.rs 模块头(:4)/rewind 契约(:95)/flip 注释(:129) 全停在 F2 前的明棋范式，与同文件 :122-124 的修复直接冲突（D3-N1）。审计从"规格 vs 代码"推进到"代码注释 vs 代码实现"。
2. **净化策略穿透到字段级**：D1-N1 不满足于"存档能 round-trip 就行"，逐字段核对 SPEC §8 的"头域硬拒 / cells 软净化"分层，抓到 side/revealed/越整数走了硬拒（`?`/`return None`）而非软化，且被测试固化——这是"测试通过但测错了策略"的假绿。
3. **新代码的"修后残留"再审计**：ROUND_08 刚新增的 flow_test.rs 与刚修的 game_dev_pipeline.sh 是首要对象。不满足于"门存在/修复已落地"，追踪门**实际验证了什么**（D9-N3 强制 on_draw、D9-N4 绕过 JNI）与**失败时能否诊断**（D2-N1 tail 读空）——修后代码本身即新审计对象。
4. **入口穷举的钩子/读档维度**：ROUND_07 穷举了游戏内 Replay 出口，本轮把"出口"概念扩展到**钩子出口**（D9-N1）与**读档出口**（D9-N2），发现这两条非用户路径同样会破坏 live_state/screen_snap 契约——缺陷族不止于 OnTouch/OnKey。
5. **诚实撤回不凑数**：W-01（50 子布局算术核验）、W-02（钩子 live_state 保存重新定位）、W-03（hook 去重修复生效）三条初疑经打开当前文件/代数核验后撤回或重新定位，不把已修/正确实现当缺陷计数——延续 ROUND_04+ 的撤回纪律。
6. **并发窗口精确界定**：HEAD 从 `2a76d184` 漂到 `bebed989`，但 `git diff --name-only` 证实仅 `.gitignore` 变更、源码零改动；据此声明"行号全按当前文件、不受并发影响"，而非笼统写"W 类中间态"。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，9 条 NEW：6 条即时修 + 2 条设计定位澄清 + 1 条文档债务转队列。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D1-N1 | 存档 cells 字段硬拒整档（非法 side/revealed=2/parse 失败）与 SPEC §8「越域格就地净化不拒读」相反 | ✅ 坐实 | 已修：全单格异常归零该格不拒整档；测试 `corrupt_save_rejected_or_purified` 从"固化错误行为"改为断言净化（revealed→false/side→UNKNOWN/rank→空） |
| D9-N1 | replayuitest 钩子进 Replay 漏 begin_popup | ✅ 坐实 | 已修：补 u.begin_popup(st) 快照 |
| D9-N2 | loadsave 读档不清 live_state/undo | ✅ 坐实 | 已修：读档后 g.live_state=None + u.clear_undo() |
| D2-N1 | game_dev_pipeline FAIL 分支 tail 读空 wrapper 日志 | ✅ 坐实 | 已修：改读真实 `_full.log`（fallback 旧 .log）|
| D5-N1 | 脏档 revealed=true+side=UNKNOWN 格困毙扫描两分支落空 | ✅ 坐实 | 已修：净化归一 revealed&&UNKNOWN→revealed=false（退回可翻未定色子）|
| D1-N2 | gametest::ai_step 双调 ai_pick（P3）| ✅ 坐实 | 已修：ai_pick 纯函数双调结果相同，简化为单次调用 |
| D9-N3 | flow_test 终局段靠强制 on_draw 注入非真实收束 | 核验 | 设计定位：flow_test 是**离线状态机门**（验证流程链不死锁/不泄漏），真实终局收束由 G2 gametest 60 局 + G5 设备验收覆盖；强制终局是快速达态手段，非伪装覆盖 |
| D9-N4 | 退出确认门直接设屏态绕开 JNI 胶水层 | 核验 | 设计定位：同上，纯状态机验证；JNI 胶水层由 G5 设备五判据 + 真机验证覆盖 |
| D3-N1 | save 模块头「复盘=明棋范式」停留旧口径 | 坐实 | 转 FIX_QUEUE F-19（文档债务，D3-N2 同族）|

**核验后计数修正**：真问题 92 中 6 条即时修 + 1 条转队列，2 条设计定位澄清（计数归 0），余 83 待修/队列；撤回 3 条成立。

**回归**：全流程 game_dev_pipeline.sh --device G0-G7 全 PASS；clippy 0 警 + android 编译 0 警 + cargo test 121/6/1/8 全绿。测试 `corrupt_save_rejected_or_purified` 已按新契约改断言（旧版把错误行为固化为"正确"是本轮修的核心）。
