# 对抗审计 ROUND 06 — 正向 Rust 源码 / 正向工具 / 正向文档 / 新流程驱动

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具（重点：**新流程 `game_dev_pipeline.sh` G0-G7**）+ `rev64/forward/docs_rs/`（重点：**UI_AUTONOMOUS_DESIGN.md**）。C 源码与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE 与已修项不重复计真问题）。
> 日期：2026-11-23。方法：**打开当前文件核实行号** + 全量通读本轮重点（game_dev_pipeline.sh / GATE_REPORT.md / coord.rs / asset.rs build_menu / jni.rs OnTouch 菜单+图标命中 / ui_icon_pos_check.py / ui_color_check.py / ui_offline_check.py / rebuild_rust_apk.sh）+ 消费点 grep 实证 + 与 BRIEF_01~05 / FIX_QUEUE / UI_AUTONOMOUS_DESIGN 逐项去重。**未做设备实测**。
> **并发声明（W 类）**：审计开始时 `git status` 显示 `?? rev64/tools/game_dev_pipeline.sh`、`?? rev64/forward/audit/GATE_REPORT.md`、` M AGENTS.md`；审计中父会话提交 `8694775a`（流程驱动入库），复核时工作区已 clean。本轮所有行号以**当前文件（8694775a）**为准；`8694775a` 提交本身是本轮审计对象，非"已修项"，不因入库而豁免。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔FIX_QUEUE/已修(不计) | 撤回·观察(不计) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 全 .rs / 死代码 / 状态 / build_menu | 12 | 3 | 8 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | **game_dev_pipeline.sh** / rust_all / rebuild / *_check.py / audit_pipeline | 15 | 9 | 5 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | GATE_REPORT / UI_AUTONOMOUS_DESIGN / 代码自述 / docs_rs | 10 | 2 | 7 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | asset.rs / gpu.rs / coord.rs / wgpu_thread.rs | 10 | 2 | 7 | 1 | 0 | 0 | 否 |
| D5 事件规则 | rules.rs / evt.rs / save.rs / gametest.rs / JNI 导出 | 10 | 1 | 7 | 1 | 1 | 0 | 否 |
| D6 交付物包管理 | rebuild / so 对账 / 路径 / 产物 / GATE_REPORT 入库 | 8 | 1 | 6 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | ui_icon_pos_check / coord / layout / 事件名 | 8 | 2 | 5 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | 状态 / 提交 / 台账 / 路由 | 5 | 2 | 2 | 1 | 0 | 0 | 否（候选偏少如实标注） |
| D9 正向业务对齐 | ui.rs / jni.rs 屏态×触摸×绘制 / **主菜单假按钮回归** | 12 | 3 | 7 | 2 | 0 | 0 | 否 |
| D10 真机与设备侧 | G5/G7 判据 / tap / 崩溃签名 / 设备 IP | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| **合计** | | **100** | **26** | **62** | **11** | **1** | **5**(单列) | **0** |

> **四类计数口径**：**真问题 88**（NEW 26 + 持续↔前轮 62，每条 file:line + ≤60 字证据；P1+ 标"待人工核定"，静态审计无设备实测不造 P0）/ **跨域重复 11**（主域标注，不重复计入真问题）/ **撤回·观察 5**（单列，不计入 100）/ **未开域 0**。
> 另列 **↔FIX_QUEUE/已修 1**（D5 行，明棋/暗棋 60 局双模式已修，仅引用不计）。目标 100 候选，实列 100；D8 候选偏少如实标注，未编造凑数。
> **F-01~F-15 与 ROUND_01~05 即时修项**：本轮逐项打开当前文件确认**均已落地**（F-01 text_rows 中心语义 asset.rs:344-357、F-02 背景铺满、F-04 btn6 jni.rs:767、F-05 OnEvent 分发 jni.rs:501-517、F-07 rp.cur 复位 jni.rs:882、F-08 STARTING CAS、F-11 begin_popup、F-12 OnCreate 原子重置、STORE 后置校验 rebuild:82-86 等），标"↔已修"不重复计真问题（§五归档）。

---

## 二、逐域候选清单

### D1 代码质量（12 条：3 NEW + 8 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-01 | NEW | P2 | `asset.rs:364` — build_menu 注释称"5 个按钮全画回"，实际绘 2 大+3 小+1 房子=**6 项**；注释与代码计数不符（自主设计定案新代码）。`/// 5 个按钮全画回` 后画 2+3+1 |
| D1-02 | NEW | P2 | `jni.rs:524-528,537` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op，命中口径依赖≈1.0 浮点积（本轮新代码仍保留）。`let x=bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-03 | NEW | P3 | `asset.rs:366-367` — MenuBg 用 `blit(...,0,0,w,h)` 拉伸整画布，按钮/图标走 `base_rect`(vt letterbox)；20:9 屏背景纵横比被拉伸 ~21%（见 D4-01）。`t.blit(Tex::MenuBg,0,0,bw,bh,0,0,w,h,...)` |
| D1-04 | 持续 | P2 | `state.rs:164` — `pieces_left` 自承"无增量递减"，开局 [25,25] 后不更新（↔ROUND_01-05 D1-04）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:144-152` — 两套 rank 归一化（rank_norm vs rank_of），脏蓝 rank 处理不同（↔ROUND_01-05 D1-05）。`else if v>12 { v-0xc }` |
| D1-06 | 持续 | P3 | `save.rs:532` — `validate_state(&mut st);` 返回值丢弃，净化失败仍 Some(st)（↔ROUND_01-05 D1-08）。`validate_state(&mut st); Some(st)` |
| D1-07 | 持续 | P3 | `log.rs:127-128` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-05 D1-09）。 |
| D1-08 | 持续 | P3 | `log.rs:70` — setprop 每次 `File::create` 覆盖写，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-05 D1-08）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-09 | 持续 | P3 | `log.rs:121-123` + `wgpu_thread.rs` — `window_release` 定义/re-export 零调用，ANativeWindow 强引用跨 Activity 泄漏（↔ROUND_02-05 D1-10）。 |
| D1-10 | 持续 | P3 | `state.rs:170,172` — `wgpu_init_done/wgpu_log_done` 只写不读死字段（↔ROUND_02-05 D1-12）。 |
| D1-11 | 持续 | P2 | `canvas.rs:1-90` / `gles.rs:1-36` — 两整模块死代码；`render/mod.rs:1` `#![allow(dead_code)]` 全局吞告警使死路径无法暴露（↔ROUND_01-05 D1-02/03、ROUND_02 D1-14）。 |
| D1-12 | D1→D4 | 重复 | 归主域 D4-01（背景铺满/按钮 letterbox 两套几何，本域不再计）。 |

### D2 工具链门禁（15 条：9 NEW + 5 持续 + 1 重复）— **本轮核心域**

> 新流程 `game_dev_pipeline.sh`（G0-G7）本身即审计对象。下列 NEW 均为当前文件（8694775a）实证。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | NEW | **P1** | `game_dev_pipeline.sh:81-87` — **G6 门禁假绿**：`adversarial_audit_pipeline.sh --round` 输出重定向 `/dev/null` 且 **rc 不检查**，紧接无条件 `echo ...; return 0`。任务书生成失败或 ROUND_XX 未产出，G6 仍报 PASS。`bash ... >/dev/null 2>&1; echo...; return 0` |
| D2-02 | NEW | **P1** | `game_dev_pipeline.sh:91-118,148` — **单阶段运行覆盖全量报告**：`write_report()` 用 `>${REPORT}` 无条件重写 GATE_REPORT.md；`--stage G2`/`--no-device` 只填部分 RESULTS 却写出"阶段定义"全 8 阶段外观，全量 PASS 台账被单行覆盖。`} > "$REPORT"` |
| D2-03 | NEW | **P1** | `game_dev_pipeline.sh:13,139-150` — **PENDING 语义断裂**：头注释承诺 `rc:3=PENDING`，但结尾只 `exit 0/exit 1`，从不返回 3；G5 `rc=3` 被记为 PENDING 却**不置 fail=1**，最终 `fail=0 → exit 0 → 全流程 PASS`，设备离线被包装成全绿。`if [ $grc -eq 3 ]; then RESULTS+=("G5:PENDING...")`（无 fail=1） |
| D2-04 | NEW | P2 | `game_dev_pipeline.sh:62-64,33-45` — G1/G2 经 `run_gate` 调 rust_all，rc=3（工具缺失/PENDING，rust_all.sh:11,87,152 确会返回 3）被 `run_gate` 当 FAIL（任何非 0 即 FAIL），与 G5 对 rc=3 的特殊处理不一致。`if "$@"; then... else local rc=$?; FAIL` |
| D2-05 | NEW | P2 | `game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，与 rust_all.sh:12 同源：新增 adb/python 调用漏判即静默降级（CODE_STYLE §9 第3型）。 |
| D2-06 | NEW | P2 | `game_dev_pipeline.sh:121-127` — `--stage` 与 `--to` 同时给定时，`should_run` 的 TO_STAGE 分支仍生效（OR 关系），`--stage G2 --to G5` 会跑 G0..G5 而非仅 G2；参数优先级未定义。`[ -n "$STAGE" ] && = "$id" && return 0; [ -n "$TO_STAGE" ] && {...}` |
| D2-07 | NEW | P2 | `game_dev_pipeline.sh:107` — GATE_REPORT 阶段定义写"G3 UI/几何门禁：ui_offline + ui_color + **ui_icon_pos(自洽)** + geometry_const + layout_align"，但 `gate_G3` 无独立 ui_icon_pos 调用——它只是被 ui_color_check.py:49 间接调用；ui_color_check 一旦改掉图标子检查，G3 报告仍宣称该判据存在。`gate_G3` 仅列 ui_offline/ui_color/geometry_const/layout_align |
| D2-08 | NEW | P3 | `game_dev_pipeline.sh:82` — G6 用 `ls -t ... | head -1 | grep -oE` 取末轮号；若 ROUND_*.md 文件名带空格/无匹配，`last` 为空→`$((0+1))` 静默重生成 BRIEF_01 覆盖已有任务书。 |
| D2-09 | NEW | P3 | `game_dev_pipeline.sh:36,41` — 判据日志固定写 `/tmp/gdp_${id}.log`（非工作区认可的 `/tmp/opencode`），失败 `tail -8` 仅留末 8 行，定位依赖易失临时文件。 |
| D2-10 | 持续 | P2 | `rust_all.sh:12` — `set -uo pipefail` 无 `-e`，靠数十处手工 `$?`（↔ROUND_01-05 D2-04/D2-07）。 |
| D2-11 | 持续 | P2 | `real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-05 D2-06）。 |
| D2-12 | 持续 | P2 | `real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-05 D2-07）。 |
| D2-13 | 持续 | P3 | `ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，末行 `len(CHECKS)-failed`（CHECKS=7）被图标失败重复扣减：图标 FAIL+7 色全过却输出"6/7"（↔ROUND_01-05 D2-08/D2-11）。 |
| D2-14 | 持续 | P3 | `adversarial_audit_pipeline.sh:77-79` — `--verify` 只查"域/撤回/P0"三锚点，不校验候选数/四类计数/file:line；含三词空壳文件即 PASS（↔ROUND_02-05 D2-09，承诺增强未落地）。 |
| D2-15 | D2→D6 | 重复 | 归主域 D6-01（rebuild 脚本硬编码设备 IP / 不 source device.env，本域仅登记）。 |

### D3 文档一致性（10 条：2 NEW + 7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-01 | NEW | P2 | `GATE_REPORT.md:12` + `game_dev_pipeline.sh:81-87` — 报告写"G6 PASS 对抗审计任务书"，但 G6 只生成任务书、不执行审计、不校验 ROUND_XX；读者会把"任务书已生成"误读为"审计已完成"（假绿语义）。`| G6 | PASS | 对抗审计任务书 |` |
| D3-02 | NEW | P3 | `jni.rs:614` — 菜单命中注释仍写"几何用原版 orig_menu.png 真值 720×1280"，但 UI_AUTONOMOUS_DESIGN.md:3-5 已宣告 orig_*.png 来源存疑退役；新代码注释沿用旧事实源口径。`// 几何用原版 orig_menu.png 真值` |
| D3-03 | 持续 | P2 | `render/mod.rs:4-10` — 模块自述"仅 android 编译/真机 PENDING/lazy Option 骨架不执行 wgpu"与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-05 D3）。 |
| D3-04 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 同文档头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03-05 D3-04）。 |
| D3-05 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实测 20 .rs/8100+ 行/121 测试）（↔ROUND_02-05 D3-05）。 |
| D3-06 | 持续 | P3 | `lib.rs:11-12` — "本阶段先落纯逻辑层…渲染/JNI 壳后续阶段再接"，实已实现编译（↔ROUND_01-05 D3-06）。 |
| D3-07 | 持续 | P3 | `jni.rs:909,937` + `ui.rs:4` — "9 屏态全覆盖"/模块头 8 屏态与 `Screen` 10 变体不符（↔ROUND_03-05 D3-08）。 |
| D3-08 | 持续 | P3 | `wgpu_thread.rs:201-204` — 注释称"补一个 startup 标记"，紧接仅 `sleep(400ms)` 无补写（↔ROUND_03-05 D3-09）。 |
| D3-09 | 持续 | P3 | `asset.rs:~450` — popup_shell 注释"面板 fallback 未对齐"，与 UI_AUTONOMOUS_DESIGN.md §4 诚实边界一致但正文仍大量引用原版像素对比口径（如 design 文档 :37 "不再输出 vs orig 指标" 与历史台账并存）。`不再输出"vs orig_*.png 平均差"` |
| D3-10 | D3→D9 | 重复 | 归主域 D9-01（主菜单假按钮回归，本域仅登记）。 |

### D4 渲染 GL（10 条：2 NEW + 7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | NEW | P2 | `asset.rs:366-367` vs `:374-389` — 菜单背景铺满整画布（美术自适应），按钮/房子走 `base_rect`(vt letterbox)；非 9:16 屏两套几何，背景纵横比失真（UI_AUTONOMOUS_DESIGN 已声明"背景不参与基准几何"，属设计取舍但视觉风险实存）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | NEW | P3 | `coord.rs:58-61` — ICON_DRAW_W=51/ICON_DRAW_H=48 与 ICON_R=35 两套尺寸各自定义；注释称"略小于命中区"，实为全宽 51>半径 35（半宽 25.5<35），口径靠读者心算，无断言约束二者关系。`ICON_DRAW_W=51; ICON_R=35` |
| D4-03 | 持续 | P2 | `render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（已知 houdini 黑屏）；测试残留文件改变线上行为（↔ROUND_01-05 D4-04）。 |
| D4-04 | 持续 | P2 | `render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-05 D4-05）。 |
| D4-05 | 持续 | P2 | `render/gpu.rs:269-274` — surface 模式存 win 无 `impl Drop` 释放（↔ROUND_02-05 D4-06）。 |
| D4-06 | 持续 | P2 | `wgpu_thread.rs:195-210` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值（↔ROUND_02-05 D4-07）。 |
| D4-07 | 持续 | P2 | `render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-05 D4-08）。 |
| D4-08 | 持续 | P3 | `render/geom.rs:110` vs `render/gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-05 D4-10）。 |
| D4-09 | 持续 | P3 | `jni.rs:58-59` — `G_RENDER_W/H` 默认硬编码 900×1600 作 OnGraphChange 未回调兜底（↔ROUND_01-05 D4-11）。 |
| D4-10 | D4←D1 | 重复 | 归主域 D1-03（背景拉伸，本域 D4-01 主记）。 |

### D5 事件规则（10 条：1 NEW + 7 持续 + 1 重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | NEW | P3 | `jni.rs:1075-1082` — OnBluetooth 导出仍是空实现（`with_lock` 空转），注释称"人机对战无蓝牙，保 14 符号契约"——诚实边界成立，但该导出在 smali 侧若被调用无任何行为（本轮新代码未改，作为观察项，非真缺陷降级 P3）。`pub extern "C" fn ...OnBluetooth ... { // 空实现 }` |
| D5-02 | 持续 | P2 | `rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（`Side` 无 `#[repr(u8)]`），隐式 ABI 假设（↔ROUND_01-05 D5）。 |
| D5-03 | 持续 | P2 | `rules.rs:517-525` vs `:477` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 `return true` 不查 rank，与困毙扫描"仅排地雷"结论相反（↔ROUND_02-05 D5-07）。`if c.side == SIDE_UNKNOWN { return true; }` |
| D5-04 | 持续 | P2 | `rules.rs:424` vs `:471-481` — can_flip 要求 `MODE_FLIP`，side_stalemated 可翻扫描不看 mode（↔ROUND_02-05 D5-08 / RRULE-003 已知分叉，此处记"判定不一致"视角）。 |
| D5-05 | 持续 | P2 | `save.rs:21-40` — `Replay` 结构无 cfg 快照；rewind_to 还原 cells/turn/mode/winner 但无 cfg，对局中改规则开关后复盘用当前 cfg 重放（↔ROUND_04 D1-01）。`pub struct Replay { init_cells, turn_init, mode_init, seq... }` 无 cfg |
| D5-06 | 持续 | P3 | `save.rs:506,510-511` — cfg[0..4] 经 pu8 接受 0..255 但引擎只判 `==1`；mse/tm 用 `p(i)?` 无下界钳（↔ROUND_04 D1-02/03）。`moves_since_eat: p(4)?` |
| D5-07 | 持续 | P3 | `evt.rs:5` vs `:131-224` — 头注称"对齐 C JQ_EVENT_NAMES[7]"，另有 73 名表；7 码域/73 名域分层文档未一处讲清（↔ROUND_04 D3-02）。 |
| D5-08 | 持续 | P3 | `evt.rs:14-22,228-236` — EV_MINE(5) 名级 = EV_MOVE 同名不同码，sfx 靠码分流；改按名分发静默错音（↔ROUND_01-05 D5-08）。 |
| D5-09 | D5←D1 | 重复 | 归主域 D1-06（validate_state 返回值丢弃，本域不再计）。 |
| D5-10 | ↔已修 | — | `gametest.rs:57-72` + `jni.rs:304-309` — 60 局自测明暗双模式已修（`ok:...|dark:...`），ROUND_04 D5-01 Top#1 落地，本轮不重复计真问题（§五归档）。 |

### D6 交付物包管理（8 条：1 NEW + 6 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | NEW | P2 | `rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，**从不 source device.env**（已存在单一真值源 device.env:6-10）；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV，G4 打包仍装旧机（↔ROUND_05 D2-05，本轮因新流程 --device 参数而放大）。`adb -s 10.0.182.152:5555 install -r` |
| D6-02 | 持续 | P2 | `rust_all.sh:161` — so 对账基准取 dist/phase_rs_rust.apk 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS（↔ROUND_01-05 D6）。`LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" ...)` |
| D6-03 | 持续 | P2 | `jni.rs:201,216,399` + `log.rs:70,77` + `sfx.rs:59` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6；包名再演进即失效（↔ROUND_02-05 D6）。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-05 D6-09）。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-05 D6）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI；14 导出靠 nm 判据无测试覆盖（↔ROUND_03-05 D6）。 |
| D6-07 | 持续 | P3 | `GATE_REPORT.md` — 新报告文件已入库（8694775a），但 D2-02 的单阶段覆盖使其可被部分结果重写并提交，交付台账保护缺口（本轮 NEW 风险，持续项归此）。 |
| D6-08 | D6←D2 | 重复 | 归主域 D6-01（rebuild IP，本域不再计）。 |

### D7 翻译忠实度（8 条：2 NEW + 5 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | NEW | P2 | `ui_icon_pos_check.py:18-19` — 自洽判据把图标中心 **TRUTH_720=[(217.6,699.2),(500,698.4)] 硬编码第三份**，与 coord.rs:58 `ICON_CENTERS_720` 重复且无绑定；改公共常量后判据不跟随 → 假绿/假 FAIL。UI_AUTONOMOUS_DESIGN.md:25 宣称"杜绝两套魔数"。`TRUTH_720=[(217.6,699.2),(500.0,698.4)]` |
| D7-02 | NEW | P3 | `ui_icon_pos_check.py:30-38` — 图标靠"青色像素"颜色阈值检测（`g>180 and b>210 ...`）判定几何位置；图标自主设计若换色调，位置正确也 FAIL——自洽判据绑死美术色值。`if 90<r<190 and g>180 and b>210...` |
| D7-03 | 持续 | P2 | `gametest.rs:152,164,267` — 30 字节默认布局仍 **3 处硬编码**（明暗两布局 + 自测 lay），字节相同无单一真值源（ROUND_04 D7-01 从 4 处降到 3，仍未收敛）。`3,7,6,5,8,10,0,9,...` ×3 |
| D7-04 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄，C 侧另有一份无自动核对全量（↔ROUND_02-05 D7-02）。 |
| D7-05 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，C 最终铺满 vs Rust letterbox（↔ROUND_03-05 D7-03，待人工核定是否刻意）。 |
| D7-06 | 持续 | P3 | `state.rs:18` — `Rank::TOP` 与 `RANK_FLAG` 同值别名(12)（↔ROUND_02-05 D7-05）。 |
| D7-07 | 持续 | P3 | `evt.rs:206` — "Junqi.GameType%d" 格式串与 7 码/73 名域命名易混（↔ROUND_03-05 D7-06）。 |
| D7-08 | D7←D4 | 重复 | 归主域 D4-01（letterbox 背景取舍，本域不再计）。 |

### D8 git 卫生与规范（5 条：2 NEW + 2 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | NEW | P3 | `git log 8694775a` — 提交 message 自述"首次全流程 G0-G7 全 PASS"，但本轮 D2-01/02/03 证明 G6 恒 PASS、G5 PENDING 被包装成全绿；提交口径与门禁真实语义不符。`首次全流程实跑G0-G7全PASS` |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-05 D8）。 |
| D8-03 | 持续 | P3 | `git log ae80f1cf` — 提交自述"假按钮删除"（FIX_QUEUE F-03）但同提交"5 按钮全画回"实际恢复 4 个无动作按钮（见 D9-01）；提交内自述前后矛盾。`主菜单...5按钮全画回` + FIX_QUEUE F-03 已修 |
| D8-04 | D8←D3 | 重复 | 归主域 D3-01（GATE_REPORT G6 语义，本域仅登记）。 |
| D8-05 | NEW | P3 | `git ls-files .../pipeline/BRIEF_*.md` — 仓库跟踪 BRIEF_01~99 共 **99 个自动生成同模板任务书**，而 ROUND 仅 6 轮；生成型样板文件污染仓库，`game_dev_pipeline.sh:81-87` 每次又重生成（↔本轮 G6 主题）。`BRIEF_01.md ... BRIEF_99.md`（99 tracked / 6 ROUND） |

### D9 正向业务对齐（12 条：3 NEW + 7 持续 + 2 重复）— 屏态×触摸×绘制交叉

> 交叉①：`ui.rs:22-33` Screen 10 变体在 `jni.rs` OnTouch match 中全部有分支、无 `_ =>` 兜底（编译期强制接线）——此项 PASS。
> 交叉②：绘制 vs 命中——本轮**新发现主菜单假按钮回归**（F-03 修复被设计定案回退）。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | NEW | **P1** | `asset.rs:374-389` + `jni.rs:622-638` — **主菜单 4 假按钮回归**：F-03 曾"删假按钮"，但 ae80f1cf 设计定案"5 按钮全画回"恢复 3 小按钮+房子绘制，其命中仅 `Some("net"/"local"/"four"/"house")`→setprop 无业务动作（画了点不动，违反防复发纪律）。`else if MENU_BTN_NET.contains(...) { Some("net") }` |
| D9-02 | NEW | P2 | `jni.rs:617-620` — 菜单命中前 `let (bx,by)=(x*0.8,y*0.8)` 把已是 720 基准的 bx720 又反向缩放；前面 `x=bx720*1.25`，×0.8 近似还原成 no-op（同 D1-02），使命中口径脆弱。`let (bx, by) = (x * 0.8, y * 0.8);` |
| D9-03 | NEW | P3 | `jni.rs:940-947` — 图标命中 `in_icon` 用**方形半径** `(abs(dx)<=R && abs(dy)<=R)`，而绘制 `asset.rs:686` 画的是图集图标（方形美术），几何自洽；但 ICON_R=35 边界与 ICON_DRAW_W/H 半宽 25.5/24 不一致（见 D4-02），命中区大于可见区 10px（测试判据 tol=25 掩盖）。`in_icon = abs(bx-cx)<=r && abs(by-cy)<=r` |
| D9-04 | 持续 | P2 | `jni.rs:832-840` — 终局 overlay 上方 y 820..990（900 系）整段可点触发 Replay，但绘制仅横幅与"再来一局"——隐形命中区（↔ROUND_01-05 D9-03）。`if over && y>=820.0 && y<=990.0 {...Replay}` |
| D9-05 | 持续 | P2 | `jni.rs:728-736` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 实际路由（↔ROUND_02-05 D9-04）。 |
| D9-06 | 持续 | P2 | `asset.rs:~570` — Stats 屏 Info 框画面无内容，统计数字仅 setprop 输出（↔ROUND_02-05 D9-05）。 |
| D9-07 | 持续 | P2 | `asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-05 D9-05）。 |
| D9-08 | 持续 | P3 | `jni.rs:621` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-05 D9-06）。 |
| D9-09 | 持续 | P3 | `jni.rs:748-751` — Replay 控制条注释"×1.25"实为 720 基准（↔ROUND_02-05 D9-09）。 |
| D9-10 | 持续 | P3 | `jni.rs:565-566` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-05 D9-08）。 |
| D9-11 | D9←D4 | 重复 | 归主域 D4-01（背景/按钮两套几何，本域仅登记）。 |
| D9-12 | D9←D1 | 重复 | 归主域 D1-02（×1.25/×0.8 no-op，本域仅登记）。 |

### D10 真机与设备侧（10 条：1 NEW + 8 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | NEW | P2 | `fuzz_all.sh:90-98,122-125` + `game_dev_pipeline.sh:89,146` — fuzz_all 的 D 段（Frida）不可达只标"PENDING 不阻断"且仍 exit 0；G7 经 run_gate 收 rc=0→PASS，报告写"渗透门禁 PASS"但未声明 D 段未跑（↔本轮 PENDING 语义主题）。`⚠ D 段 PENDING（环境依赖）` 后 `exit 0` |
| D10-02 | 持续 | P2 | `rust_all.sh:217` — 场景色数 ≥6 无原版基准（↔ROUND_03-05 D10-02）。`[ "$c" -ge 6 ] && break` |
| D10-03 | 持续 | P2 | `rust_all.sh:224` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-05 D10-03）。`v+0 > 0.85` |
| D10-04 | 持续 | P2 | `rust_all.sh:144` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-05 D10-05）。 |
| D10-05 | 持续 | P2 | `rust_all.sh:254-268` — 触摸用 `input tap` 注入非 sendevent；AGENTS 已固化"注入通≠手点通"，脚本未标注（↔ROUND_03-05 D10-06）。 |
| D10-06 | 持续 | P2 | `rust_all.sh:285-286` — "重开后棋盘可交互"只读一次 getprop 无 wait_changed，慢帧 flaky FAIL（↔ROUND_04-05 D10-06）。 |
| D10-07 | 持续 | P2 | `rust_all.sh:319` — "无 Fatal"只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（↔ROUND_03-05 D10-07）。 |
| D10-08 | 持续 | P3 | `rust_all.sh:307-309` — "切后台回前台"先 `setprop jq.gpu_state NONE` 再 wait render_ok；脚本 :183-184 自承 SELinux 可锁死写不进，锁死时旧 render_ok 令判据立即假绿（↔ROUND_05 D10-01）。 |
| D10-09 | 持续 | P3 | `game_dev_pipeline.sh:20` — 默认 `DEV=10.0.182.152:5555` 写死，未 source device.env；与 real_device.sh 默认 DEV_REAL(183)、rust_all 默认 152 形成三源（↔ROUND_01 D3-01，新流程再添一源）。`DEV=10.0.182.152:5555` |
| D10-10 | D10←D6 | 重复 | 归主域 D6-01（rebuild IP 硬编码，本域仅登记）。 |

---

## 三、撤回误报 / 观察（5 条，单列不计入 100）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `game_dev_pipeline.sh:36` 日志写 `/tmp` 违反 AGENTS"prefer /tmp/opencode" | **降级 P3**（已列 D2-09）：属环境约定偏离，非功能缺陷；且判据日志本就是临时诊断，不升级为假绿。 |
| W-02 | `OnBluetooth` 空实现（D5-01）拟报 P1"事件功能缺失" | **降级 P3 观察项**：UI_AUTONOMOUS_DESIGN/SPEC 范围明确"人机对战、砍蓝牙"，空实现是保 14 符号契约的诚实边界，非缺陷。 |
| W-03 | `ui_icon_pos_check.py` 颜色阈值检测（D7-02）疑"判据恒假" | **降级 P3**：当前图标美术确为青色，判据可用；仅属"绑死美术色"的脆弱性，非当前假绿。 |
| W-04 | `rebuild_rust_apk.sh` STORE/zipalign 静默降级（ROUND_05 D2-02/03）疑仍在 | **撤回**：当前 :67-86 已 `rm -f` + `PIPESTATUS` rc + STORE 后置校验（compress=0），ROUND_05 即时修真实生效，不重复计。 |
| W-05 | 主菜单假按钮（D9-01）疑"F-03 未修" | **改判为 NEW 回归**：F-03 确实已修（删假按钮），但 ae80f1cf 设计定案"5 按钮全画回"**重新引入** 4 个无动作按钮，故按当前代码的真实缺陷计入 NEW，并注明是 F-03 回退（非"未修"）。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **88** | NEW 26（其中 9 条来自新流程 game_dev_pipeline.sh）+ 持续↔前轮 62；P1+ 标"待人工核定"，静态审计无设备实测不造 P0。 |
| **跨域重复（归主域）** | **11** | 已用"↔主域"标注，不在真问题中重复计数。 |
| **↔FIX_QUEUE/已修（不计真问题）** | **1**（D5-10 明暗 60 局已修，§五另列 F-01~F-15 全量归档） | 逐项打开当前文件确认落地，不重复计。 |
| **撤回·观察（不计真问题）** | **5** | W-01~W-05，单列。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注，未编造。 |
| 候选条目合计 | 100（另 5 撤回单列 + 1 ↔已修表内） | 达到"100 候选"目标。 |

**分级口径**：P0 = 0（本轮静态审计、无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。**P1 共 4 条**（D2-01 G6 恒 PASS、D2-02 单阶段覆盖报告、D2-03 PENDING 包装成全绿、D9-01 主菜单假按钮回归），均待人工核定；其余 P2/P3。P1+ 不做精确数字拆分以避免假精度。

### 本轮聚焦项结论（对应任务书）

| 任务书焦点 | 本轮结论 |
|---|---|
| **新流程 game_dev_pipeline.sh 假绿/门禁缺陷** | **坐实 5 条**：G6 只生成任务书且 rc 不查、恒 PASS（D2-01）；单阶段运行重写全量 GATE_REPORT（D2-02）；PENDING rc=3 从不返回且 G5 PENDING 不置 fail → 全流程 PASS（D2-03）；G1/G2 把 rust_all 的 rc=3 当 FAIL（D2-04）；G3 报告宣称 ui_icon_pos 独立门禁实为内嵌（D2-07）。**新流程本身是本轮最高杠杆风险区**。 |
| **自主设计新代码（build_menu / coord 常量 / ui_icon_pos / ui_color）** | asset.rs build_menu 用验证资源组装、coord.rs ICON_* 公共常量被 asset.rs:686 与 jni.rs:940-947 真实共用——**单一真值源在渲染/触摸侧成立**（正面）；但 ui_icon_pos_check.py:18 私存第三份 TRUTH_720 且绑死青色阈值（D7-01/02），build_menu 注释 5 vs 实画 6（D1-01），背景铺满/按钮 letterbox 两几何（D4-01），**并重新引入 4 个假按钮**（D9-01 P1）。 |
| **屏态×触摸×绘制交叉** | Screen 10 变体 vs OnTouch match 全接线 PASS；绘制 vs 命中 FAIL：假按钮回归（D9-01）、终局隐形复盘区（D9-04）、☰ row1 13px 画点不到（D9-07）、图标命中半径大于可见区 10px（D9-03）。 |
| **正向纯度（硬编码魔数/自证判据）** | 不达标：×1.25/×0.8（D1-02）、TRUTH_720 第三份（D7-01）、布局 30 字节 ×3（D7-03）、/data/user/0 路径 ×6（D6-03）、rebuild 硬编码 IP（D6-01）、G6 自证 PASS（D2-01）、fuzz_all D 段 PENDING 仍报 PASS（D10-01）。 |
| **规则/存档/JNI 生命周期未覆盖区** | Replay 无 cfg 快照（D5-05）、mse/tm 无钳（D5-06）、mines_cleared 无 repr（D5-02）、side_has_normal 与困毙扫描不一致（D5-03）——多为此前轮次持续项，本轮无新增业务层 P1（OnBluetooth 空实现为诚实边界，降级 P3）。 |

### 正向开发纯度专项结论

- **单一真值源**：coord.rs 公共常量（渲染/触摸）成立是正面进展；但判据脚本（ui_icon_pos_check.py）、设备地址（game_dev_pipeline.sh + rebuild + rust_all + real_device）、30 字节布局（×3）、×1.25/×0.8 仍多份——**纯度不达标**。
- **自证判据**：G6 恒 PASS（D2-01）、GATE_REPORT G6 语义（D3-01）、fuzz_all D 段 PENDING 报 PASS（D10-01）——新流程引入了新的自证面。
- **拿 C 照搬当依据**：render/coord.rs 声称对齐 C 但 letterbox vs C 铺满（D7-05，待人工核定）；本轮无新反汇编照搬结论。

---

## 五、FIX_QUEUE F-01~F-15 + 前 5 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复） |
| F-02 背景 cover | `asset.rs:366-367` 背景铺满 + 按钮 vt（设计定案：美术自适应） | ✅ 已修（↔D4-01 视角） |
| F-03 主菜单假按钮 | 曾删，ae80f1cf"5 按钮全画回"**重新引入** | ⚠️ **回归**（D9-01 计 NEW，非"未修"） |
| F-04 ☰btn6 软件信息 | `jni.rs:767-772` `Some(6)=>jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:501-517` OnEvent 名→码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | real_device.sh 有 DEV_REAL 分支（设备离线 PENDING 未补验，环境） | ✅ 已修（PENDING） |
| F-07 复盘 rp.cur 复位 | `jni.rs:882` `g.rp.cur_set(g.rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-50` STARTING CAS + spawn 回滚 | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:294,570,899,928,943` save_live_state 统一 | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs` is_stalemate_terminal 真实判定 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:578` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:329-346` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项（ROUND_05 D1-03，本轮静态未复核到载体文件，归持续） | 待修（转队列） |
| F-15 sfx_for_code 交叉门禁 | 队列项（ROUND_05 D5-01，本轮未新增证据，归持续） | 待修（转队列） |
| ROUND_05 即时修（patch set -eu / GEN_RC / setVolume clear / STORE 后置校验） | `rebuild:67-86`、`rust_all GEN_RC`、`sfx.rs` ok_vol 检查实证 | ✅ 已修 |

---

## 六、Top P1 明细（本轮无精确实测 P0，列 4 条 P1 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D2-01 | `game_dev_pipeline.sh:81-87` | G6 忽略 `adversarial_audit_pipeline.sh` 的 rc 且 `/dev/null` 吞输出，无条件 return 0 → **G6 恒 PASS**，"对抗审计门禁"名存实亡 | 捕获 rc：`bash ... --round $next --per-round 100 \|\| { log "G6 任务书生成失败"; return 1; }`；并校验 `BRIEF_XX.md` 已生成且在回路完成态检查 `ROUND_XX.md` 存在（区分"任务书就绪"与"审计完成"两状态，后者单独门禁）。 |
| 2 | D2-02 | `game_dev_pipeline.sh:91-118,148` | 单阶段/`--no-device` 运行 `write_report` 用 `>${REPORT}` 把全量 GATE_REPORT 覆盖成部分结果，已入库台账可被部分结果污染 | 报告增加 `mode` 元信息（full/stage Gx/no-device）；单阶段运行写入独立文件 `GATE_REPORT_Gx.md` 而非覆盖主报告；或合并写入（读旧 RESULTS 仅更新本次阶段）。 |
| 3 | D2-03 | `game_dev_pipeline.sh:13,139-150` | 头注释承诺 rc=3=PENDING，实现只 exit 0/1；G5 rc=3 记 PENDING 却不置 fail，最终"全流程 PASS"掩盖设备未验收 | 增加 `pending=0`：G5 rc=3 时 `pending=1`；结尾按 `fail>0→exit 1 / fail=0&&pending>0→exit 3 / 全 PASS→exit 0`；报告 G5 PENDING 同时总判定写"PENDING 非全绿"，与 AGENTS §124y-189 口径一致。 |
| 4 | D9-01 | `asset.rs:374-389` + `jni.rs:622-638` | F-03 修复被 ae80f1cf"5 按钮全画回"回退：联网/联机/四国/房子 4 个按钮绘制但命中仅 setprop，画了点不动 | 二选一：① 与"只画 2 有效按钮"一致——删 3 小按钮+房子绘制，同步更新 build_menu 注释计数与 quad 测试断言；② 补真实业务动作（按 AGENTS 边界对话框：联网/联机/四国=诚实边界弹窗，房子=官网边界）。当前"画点不符"违反防复发纪律。 |

> 修复优先级：先 #1/#2/#3（新流程门禁假绿，纯脚本、零设备依赖，决定后续所有阶段结论可信度），再 #4（假按钮回归，用户可感知）。#3 与 AGENTS"设备不可达 PENDING 非 FAIL"口径强相关，建议与 device.env 单一真值源（D6-01/D10-09）一并收敛。

---

## 七、方法论沉淀（本轮相对 ROUND_05 的改进）

1. **新审计对象优先**：本轮把父会话刚提交 `8694775a` 的 `game_dev_pipeline.sh` + `GATE_REPORT.md` 作为首要对象，而非沿用前五轮聚焦的 src_rs_rust 细节——审计跟随工作区新代码。
2. **门禁语义而非只看命令存在**：D2-01/02/03 不满足于"G6/G5 有代码"，而是追踪 rc 流向、报告落盘、最终 exit 码，抓到 3 条假绿（恒 PASS / 覆盖 / PENDING 包装）。
3. **FIX_QUEUE 回退识别**：D9-01 不停在"F-03 已修"的历史结论，而是打开当前 build_menu/jni 命中，发现设计定案把假按钮重新引入，改判 NEW 回归并注明回退来源——避免"已修项"掩盖当前真缺陷。
4. **单一真值源穿透到判据**：D7-01 不止看 coord.rs 公共常量是否建立（已建立），还 grep 判据脚本是否私存副本，抓到 ui_icon_pos_check.py 第三份 TRUTH_720——判据层也会破坏单一真值源。
5. **诚实降级**：OnBluetooth 空实现（W-02）、ui_icon 颜色检测（W-03）等按 SPEC/自主设计边界降级为观察项，不凑 P1；STORE 后置校验（W-04）确认前轮修复生效后撤回，不重复计。

---

## 父会话核验结论（2026-11-23）

逐条打开当前文件核验，4 条 P1 全部坐实并即时修复：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D2-01 (P1) | G6 恒 PASS（吞 rc + 无条件 return 0） | ✅ 坐实 | 已修：查审计脚本真 rc + 校验 BRIEF 文件生成，失败即 FAIL |
| D2-02 (P1) | 单阶段运行覆盖全量 GATE_REPORT | ✅ 坐实 | 已修：单阶段写 GATE_REPORT_Gx.md，全量保持 GATE_REPORT.md（参数解析后赋值） |
| D2-03 (P1) | rc=3 承诺 PENDING 但实现只 0/1，设备离线包装成 PASS | ✅ 坐实 | 已修：run_gate rc=3→PENDING 不置 fail；最终判定有 PENDING→exit 3，不报"全流程 PASS" |
| D9-01 (P1) | 5 按钮画回引入 4 假按钮（仅 setprop 无动作） | ✅ 坐实 | 已修：4 范围外按钮点按弹【诚实边界对话框】（jq_show_dialog），消除假按钮 |
| D7-01 (P2) | ui_icon_pos_check 私存第三份 TRUTH_720 | 坐实 | 转队列（Python 无法直接 import Rust 常量，加同步注释，保持数值一致）|
| D4-01 (P2) | build_menu 背景铺满 vs 按钮 letterbox 两套几何 | 坐实 | 转队列（美术资源自适应，非基准几何，影响小）|

**回归**：全流程 `game_dev_pipeline.sh --device` G0-G7 全 PASS。修复过程中流程又抓到一个真 bug——
`which.as_str()` 在 android 老编译器是 unstable（`str_as_str`），桌面 clippy 放过但 android so 编译失败，
G1/G2/G4 连锁 FAIL；改 `&**which` 后全绿。**再次印证流程门禁的价值**。

**核验后计数修正**：真问题 88 中 4 条即时修，余 84 待修/队列；撤回 5 条成立。
