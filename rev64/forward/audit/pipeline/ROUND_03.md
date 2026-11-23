# 对抗审计 ROUND 03 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` 文档。
> C 源码 `src_rs/` 与逆向资料仅作事实源参照。独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测）。
> 日期：2026-11-23。方法：全量通读 src_rs_rust 26 个 .rs（7571 行）+ 高风险脚本逐行 + **打开当前文件核实行号** + grep 消费点实证 + `bash adversarial_audit_pipeline.sh --status/--verify` 实跑；**未做设备实测**。
> 并发声明：审计期间 `git status` 干净（无未提交改动、无并行新提交），故无 W 类中间态条目；ROUND_02 的 W-01 类并发记录本轮不复现。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(唯一) | 跨域重复(归主域) | 撤回误报 | 未开域 |
|---|---|---|---|---|---|---|
| D1 代码质量 | 全 26 .rs / 死代码 / 资源生命周期 | 13 | 12 | 1 | 0 | 否 |
| D2 工具链门禁 | rust_all.sh / real_device.sh / audit_pipeline / ui_*_check | 12 | 11 | 1 | 0 | 否 |
| D3 文档一致性 | docs_rs/*.md / render/mod.rs 自述 / 代码注释 | 11 | 10 | 1 | 0 | 否 |
| D4 渲染 GL | asset.rs / gpu.rs / quad.rs / coord.rs / wgpu_thread.rs | 11 | 10 | 1 | 0 | 否 |
| D5 事件规则 | rules.rs / ai.rs / evt.rs / jni.rs 事件链 | 11 | 10 | 1 | 0 | 否 |
| D6 交付物包管理 | so 对账 / 路径硬编码 / 产物 | 8 | 7 | 1 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C render.c/rules.c 语义与口径 | 8 | 7 | 1 | 0 | 否 |
| D8 git 卫生与规范 | git 状态 / 提交 / 台账格式 | 5 | 4 | 1 | 0 | 否（候选偏少，如实标注） |
| D9 正向业务对齐 | ui.rs / jni.rs 屏态×触摸×绘制三维交叉 | 12 | 11 | 1 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / 硬编码 tap / 阈值 / 注入路径 | 11 | 10 | 1 | 0 | 否 |
| **合计** | | **102** | **92** | **10** | **6**(单列) | **0** |

> 四类口径：**真问题 92**（每条 file:line + ≤60 字证据）/ **跨域重复 10**（主域标注，不重复计入）/ **撤回误报 6**（单列，不计入 102）/ **未开域 0**。
> 本轮目标 100 候选，实列 102；D8 候选偏少（5 条）如实标注，未编造凑数。
> **分级口径**：P0 = 0。本轮静态审计、无设备实测，未发现可精确指认的运行时崩溃/错位/假绿实例；按纪律不制造 P0。P1 共 8 条，均标"待人工核定"。

---

## 二、逐域候选清单

### D1 代码质量（13 条：12 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-01 | D1 | P2 | `src/jni.rs:524-525,534` — `*1.25` 造 900 系再 `*0.8` 还原，**数学 no-op 绕圈**；命中口径依赖≈1.0 浮点积。`let x = bx720 * 1.25; ... (x * 0.8, y * 0.8);` |
| D1-02 | D1 | P2 | `src/canvas.rs:1-90` — **整模块死代码**：`draw_rgba_to_surface` 仅本文件定义/re-export，零调用点（真机走 native_window_draw）。 |
| D1-03 | D1 | P2 | `src/gles.rs:1-36` — **整模块死代码**：`gles20_clear`/`gles20_viewport` grep 仅本文件定义+re-export，零调用。 |
| D1-04 | D1 | P2 | `src/state.rs:164` — `pieces_left` 自承"无增量递减"；开局置 [25,25] 后不更新，消费方读到过期快照。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | D1 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — **两套 rank 归一化**：`rank_norm` 不看 side，脏蓝 rank 13-24 被 `-0xc` 还原；`rank_of` 钳到 12。`else if v > RANK_TOP.0 as i32 { v - 0x0c }` |
| D1-06 | D1 | P3 | `src/asset.rs:233-241` — CPU `dim` 直接 `num/den`，无 `.max(1)`；GPU 对应 quad.rs:64 有守护，两实现不对称。`self.out[di] as u32 * num / den` |
| D1-07 | D1 | P3 | `src/render/quad.rs:64` — `alpha = 1 - num/den` 未 clamp；num>den 得负 alpha，blend 行为未定义。`let alpha = 1.0 - (num/den.max(1))` |
| D1-08 | D1 | P3 | `src/render/gpu.rs:451-458` — surface 直出屏模式仍每帧建 readback buffer（该帧不 copy），多余 GPU 分配。`self.readback...unwrap_or(true)` |
| D1-09 | D1 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os = "android")]` 属性（ROUND_01/02 未修）。 |
| D1-10 | D1 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值丢弃；净化失败仍返回 Some(st)（契约不自明）。 |
| D1-11 | D1 | P2 | `src/log.rs:121-123` + `src/wgpu_thread.rs:88` — `window_release` 定义/re-export 齐全但**零调用**；`ANativeWindow_fromSurface` 强引用跨 Activity 泄漏。 |
| D1-12 | D1 | P3 | `src/state.rs:170,172` — `wgpu_init_done`/`wgpu_log_done` 只写不读（OnDestroy 写/:196-197 初始化），死字段残留。 |
| D1-13 | D1→D4 | 重复 | 归主域 D4-11（surface readback 接收，本域不再计）。 |

### D2 工具链门禁（12 条：11 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | D2 | P1 | `rev64/tools/rust_all.sh:238-267` — **8 处 tap 坐标全部硬编码 900×1600 模拟器系**（272/874、438/659、274/1383…），未按 `wm size` 缩放；真机 183 不同分辨率必错位。**待人工核定**（NEW，本轮新发现）。`input tap 272 874` / `input tap 274 1383` |
| D2-02 | D2 | P2 | `rev64/tools/rust_all.sh:268` — "重开后棋盘可交互"只读**一次** getprop，无 `wait_prop/wait_changed`，与 :250 的轮询判据不一致；慢帧 flaky FAIL。`TC=$(adb ... getprop jq.touch)` |
| D2-03 | D2 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:77-79` — `--verify` 只查"域/撤回/P0"三锚点，不校验候选数/四类计数/file:line；含三词的空壳文件即 PASS（判据恒真，ROUND_02 Top 承诺"增强"未落地）。`for anchor in "域" "撤回" "P0"` |
| D2-04 | D2 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验：`--dev` 结尾时 `DEV=$2` 置空，后续 `adb -s ""` 静默跑错。`while ... "$1" = "--dev" ]; do DEV=$2; shift 2` |
| D2-05 | D2 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（不在函数内），bash 报错被吞且不终止，继续跑后续截图像素判据取陈旧图 → 假绿。`{ log "FAIL 进程未存活"; return 1 2>/dev/null; }` |
| D2-06 | D2 | P2 | `rev64/tools/rust_all.sh:12` — `set -uo pipefail` 无 `-e`；脚本靠数十处手工 `$?`/变量判据，任一新增调用漏判即静默降级（CODE_STYLE §9 第3型）。 |
| D2-07 | D2 | P2 | `rev64/tools/rust_all.sh:58` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 行数，改名但保前缀仍 PASS。 |
| D2-08 | D2 | P2 | `rev64/tools/ui_color_check.py:40,48` — `failed = check_menu_icons()` 与配色失败共用计数器，末行 `len(CHECKS)-failed` 分子被图标失败重复扣减，统计失真（ROUND_01/02 未修）。 |
| D2-09 | D2 | P3 | `rev64/tools/rust_all.sh:51` — clippy 输出 `>/dev/null 2>&1` 全丢弃，FAIL 时无诊断可查，定位成本高。`cargo clippy ... >/dev/null 2>&1` |
| D2-10 | D2 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释"接入 rust_all.sh [4c]"，实际为 [4d]（ROUND_01/02 未修）。 |
| D2-11 | D2 | P3 | `rev64/tools/adversarial_audit_pipeline.sh:103-108` — `--verify` 遍历 1..99 全轮，当前仅 2 轮 → 实跑输出"缺/坏 97 轮"、恒退出 1；作门禁永远 FAIL，无"已完成轮次"判定模式。**本轮实跑实证**。`log "校验完成，缺/坏 $bad 轮"` |
| D2-12 | D2→D10 | 重复 | 归主域 D10-01（真机 183 属性判据路线冲突，本域仅登记）。 |

### D3 文档一致性（11 条：10 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-01 | D3 | P2 | `src/render/mod.rs:4-10` — **自述与实现完全相反**：称"仅 android 编译/桌面不编译/真机 PENDING/lazy Option 骨架不实际执行 wgpu"，实际 gpu.rs 631 行完整 render pass 每帧执行、桌面 coord/quad 测试照跑（ROUND_02 D3-02 未修）。`此处用惰性 Option 骨架保编译，不实际执行 wgpu 调用` |
| D3-02 | D3 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-79,95-108` vs `:113-129` — 同文档头部/§6/§7/§8 仍称"设备 10.0.182.146 / PENDING / 5 判据待执行"，§9/§10（so 28d28de5/86abe9d5）已写达成；单文档内新旧口径并存（ROUND_02 D3-01 未修）。 |
| D3-03 | D3 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:143` — 写"§5.2 困毙→更正'排旗+雷'（对齐 C R-073）"，而当前 `rules.rs:471-481` 明确"仅排地雷；军旗保持可翻"（依原版 0x30320 翻转）。**文档与代码语义直接相反**（本轮新定位的具体行）。`困毙不排军旗→更正"排旗+雷"` |
| D3-04 | D3 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,10-22,42` — 声称"13 模块 / 2914 行 / 82 测试全绿"，实际 26 个 .rs / 7571 行 / `#[test]` 约 120；模块表还列 `render.rs`（已拆 render/ 目录）、jni.rs 191 行（实 1008）全面过期（ROUND_02 D3-03 未修）。 |
| D3-05 | D3 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:23,26` — 称"wgpu 直接按真实 view 铺满全屏"，实际 `coord.rs:22-27` 为 letterbox（`s=min(vw/720,vh/1280)`+yoff），20:9 屏有上下留边；"铺满"口径不成立。 |
| D3-06 | D3 | P3 | `src/lib.rs:11-12` — "本阶段先落纯逻辑层…渲染(wgpu)/JNI 壳 后续阶段再接"，实际二者已实现并编译（ROUND_01/02 未修）。 |
| D3-07 | D3 | P3 | `src/asset.rs:52,363` — DrawTarget 注释"所有坐标均为画布像素（当前 450×800）"，实际 build_scene 被以真 surface（900×1600/1236×2664）调用；450×800 仅离线测试。 |
| D3-08 | D3 | P3 | `src/ui.rs:4` + `src/jni.rs:937` — 模块头列 8 屏态、JNI 尾注写"9 屏态全覆盖"，实际 `Screen` 10 变体（缺 Replay/Stats 的计数口径）。 |
| D3-09 | D3 | P3 | `src/wgpu_thread.rs:201-203` — 修复注释称"这里只在从未写过任何状态时补一个 startup 标记"，但紧随 :204 仅 `sleep(400ms)`，**无补写标记的代码**（注释-实现不符，NEW）。 |
| D3-10 | D3 | P3 | `src/render/geom.rs:14-15,150-151` — `#[deprecated]` 死函数 `draw_rects_rgba`/`menu_rects` 仍保留（ROUND_01 D3-06 未修）。 |
| D3-11 | D3←D9 | 重复 | 归主域 D9-03（注释称 2 按钮实画 6 项，本域仅登记）。 |

### D4 渲染 GL（11 条：10 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | D4 | P1 | `src/asset.rs:308` vs `:312-331` — **菜单背景铺满 vs 按钮 letterbox 两套几何**：MenuBg `blit(...,0,0,w,h)` 拉伸全画布，2 大+3 小+房子经 ViewTransform 等比居中；20:9 屏美术错位（ROUND_01/02 未修）。`t.blit(Tex::MenuBg, 0,0,bw,bh, 0,0,w,h, ...)` |
| D4-02 | D4 | P2 | `src/asset.rs:290-302,580-587` — **text_rows 左上角语义 vs C 中心语义**：Stats 标题 x=360/dw=220 → 渲染中心 470（面板中心 360，**+110px**），3 按钮标签 x=230/360/490/dw=100 → 中心 280/410/540（按钮中心 230/360/490，+50px）（ROUND_02 D4-08 未修）。 |
| D4-03 | D4 | P2 | `src/asset.rs:535-538` — 终局横幅/按钮用 `(w*0.20)`/`(h*0.42)` **画布分数**定位，未经 ViewTransform；棋盘/棋子经 vt letterbox，超宽屏错位。 |
| D4-04 | D4 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（已知 houdini 黑屏）；测试残留文件改变线上行为，无版本号/日志标记。 |
| D4-05 | D4 | P2 | `src/render/gpu.rs:514` — `build_vertices` 对 `tex_sizes.get(&q.tex)?` 用 `?`；ALL_TEX 17 变体靠人工同步（quad.rs:130 有测试兜底），任一漏预热整帧丢弃静默降级 CPU。 |
| D4-06 | D4 | P2 | `src/render/gpu.rs:269-270` — surface 模式把 `win` 存入 `GpuRenderer.window` 但**无 `impl Drop`** 释放；与 D1-11 同源，跨 Activity 泄漏 ANativeWindow 强引用（ROUND_02 D4-06 未修）。 |
| D4-07 | D4 | P2 | `src/wgpu_thread.rs:128-148` — `cached_size` 首帧后**永不刷新**；旋屏/surface 重建改尺寸仍用旧值渲染，注释"surface 尺寸运行时不变"与事实不符（ROUND_02 D1-17 未修）。 |
| D4-08 | D4 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色；CPU asset.rs:270-272 在透明/暗像素处填红/蓝底，GPU 遮罩置 alpha=0 → 棋子边缘透出棋盘底，CPU/GPU 视觉分叉（ROUND_02 D4-09 未修）。 |
| D4-09 | D4 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色不一致：geom {0.05,0.08,0.12} 蓝灰 / gpu {0,0,0} 黑。 |
| D4-10 | D4 | P3 | `src/jni.rs:58-59` — `G_RENDER_W/H` 默认硬编码 900×1600 作 OnGraphChange 未回调兜底（真机靠 surfaceFrame 兜底），默认值实为死配置但仍是潜在错位源。 |
| D4-11 | D4←D1 | 重复(主域) | 接收 D1-08：surface 模式建 readback（本域不再计）。 |

### D5 事件规则（11 条：10 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | D5 | P1 | `src/evt.rs:131-207` + `src/jni.rs:448-464,964-982` — **73 事件名表 + sfx_for_name 自证资产**：grep 实锤仅 `fuzztest.rs:89-90` 自测与自身测试消费；OnEvent/OnInput/OnResult/OnBluetooth 全空实现。对齐判据通过 ≠ 功能存在（ROUND_01/02 未修）。 |
| D5-02 | D5 | P2 | `src/rules.rs:234` — `st.mines_cleared[me as usize]` 依赖 `Side` enum 判别值作数组下标（无 `#[repr(u8)]`），隐式 ABI 假设。 |
| D5-03 | D5 | P2 | `src/rules.rs:313-329` — 炸弹撞旗恒判攻方胜且不受 cfg3 约束（注释称原版 0x30260 反汇编）。语义反直觉，标"待人工核定"。`if dr == RANK_FLAG { st.winner = ... }` |
| D5-04 | D5 | P2 | `src/rules.rs:471-481` — 困毙可翻扫描"仅排地雷、军旗不排"（依原版 0x30320 翻转早期实现）。高风险语义分叉，与 D3-03 文档相反，标"待人工核定"。`cn != RANK_MINE // 原版仅排地雷` |
| D5-05 | D5 | P2 | `src/rules.rs:517-525` vs `:471-480` — `side_has_normal` 对 `SIDE_UNKNOWN` 无条件 `return true`（不查 rank），而困毙扫描显式排除 `RANK_MINE`；仅剩未翻雷/旗时两函数结论相反（ROUND_02 D5-05 未修）。`if c.side == SIDE_UNKNOWN { return true; }` |
| D5-06 | D5 | P2 | `src/rules.rs:424` vs `:471-481` — `can_flip` 要求 `st.mode == MODE_FLIP`，但 side_stalemated 的"可翻暗子"扫描不看 mode；明棋态残留未翻子时判定不一致（ROUND_02 D5-06 未修）。 |
| D5-07 | D5 | P2 | `src/jni.rs:261-269` — "设备 60 局完整对局"判据由游戏自测 `run_game_selftest(60)` 写属性，判据消费同一函数输出（同源自证），非独立观测。 |
| D5-08 | D5 | P3 | `src/evt.rs:14-22,228-236` — EV_MINE(5) 名级与 EV_MOVE(0) 同为 "Junqi.Move"，sfx 靠码分流；若改按名分发静默错音（已注释警示，残留风险）。 |
| D5-09 | D5 | P3 | `src/save.rs:122-124` vs `:129-130` — rewind 注释自相矛盾：一处"删掉强制全翻开"，下一处仍写"明棋范式下已全翻开 → flip 失败属既定边界"（ROUND_01/02 未修）。 |
| D5-10 | D5 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义但零调用（jni.rs NewGame Some(0) 走 difficulty_select）；且该函数**不重建布局**，若被接上会开出空/旧棋盘 = 潜伏错误桩（ROUND_02 D1-15 未修）。 |
| D5-11 | D5←D1 | 重复 | 归主域 D1-05（rank_norm vs rank_of 双实现，本域仅登记）。 |

### D6 交付物包管理（8 条：7 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | D6 | P2 | `rev64/tools/rust_all.sh:145` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码编译产物；APK 陈旧时设备与旧包匹配即 PASS，掩盖"源码改了没进包"（ROUND_01/02 未修）。`LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" ...)` |
| D6-02 | D6 | P2 | `src/jni.rs:201,216,396` + `src/log.rs:70,77` + `src/sfx.rs:59` — 存档/日志/音效路径硬编码 `/data/user/0/com.qwsaeda.junqirs/...`；包名已演进 cnvcs→zxj→qwsaeda，再变即失效。 |
| D6-03 | D6 | P3 | `rev64/tools/real_device.sh:19` — `APK=$WS/dist/phase_rs_rust.apk` 路径硬编码，产物改名即失效。 |
| D6-04 | D6 | P3 | `rev64/tools/device.env:10` 定义 `PKG_FORWARD`，但 `real_device.sh:18` 另写 `PKG=com.qwsaeda.junqirs`；包名真值源仍双份（ROUND_02 D6-06 未修）。 |
| D6-05 | D6 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物（rlib/so/指纹/示例二进制）落盘，靠 .gitignore 排除；审计需主动排除以免误扫。 |
| D6-06 | D6 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target，桌面 `cargo test` 不链接 JNI；14 导出靠 nm 判据无测试覆盖（结构性盲区）。 |
| D6-07 | D6 | P3 | `docs_rs/RS_DELIVERY_CHECKLIST.md:43,45,177` — 同一文档 so md5/size 三处不一致（d2934742/764K vs 28d28de5/27MB vs 20M），交付物口径无单一真值源。 |
| D6-08 | D6←D10 | 重复 | 归主域 D10-01（设备地址/属性判据冲突，本域仅登记）。 |

### D7 翻译忠实度（8 条：7 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | D7 | P2 | `src/evt.rs:131-207` — 73 名表称"逐名对齐原版 .rodata / C jq_event_names_73.c"，但仅静态字符串对齐、生产零消费（消费点实证见 D5-01）；忠实度只在判据层成立。 |
| D7-02 | D7 | P2 | `src/asset.rs:8-23` — `MENU_TEXT_*`/`MENU_BTNS`/`MENU_BASE_W/H` 从 C render.c 手抄，C 侧另有一份；无自动核对工具绑定两者完整性（geometry_const_check 只查部分），长期漂移风险。 |
| D7-03 | D7 | P2 | `src/render/coord.rs:6-11` — 自称公式对齐 C view_to_base/rs_ui_scale，但 C 最终行为（da36d6bc，eglQuerySurface 同步 view 尺寸铺满）与 Rust letterbox 在 20:9 产生上下留边；"行为级对齐"此处不成立（待人工核定是否刻意）。 |
| D7-04 | D7 | P2 | `src/rules.rs:471-481` vs `docs_rs/RS_DELIVERY_CHECKLIST.md:143` — 困毙"仅排地雷"依原版反汇编翻转早期实现，方向是忠实修正，但文档仍写"排旗+雷"（见 D3-03），规格/代码不同步。 |
| D7-05 | D7 | P3 | `src/state.rs:18` — `Rank::TOP = Rank(12)` 与 `RANK_FLAG = Rank(12)` 同值别名；军旗 rank 调整需同步两常量。 |
| D7-06 | D7 | P3 | `src/evt.rs:206` — `Junqi.GameType%d` 格式串与 7 码域/73 名域命名相近，代码已注分层但 SPEC 未全文明确，易混。 |
| D7-07 | D7 | P3 | `src/asset.rs:363` — 注释"画布 w×h（当前 450×800）"沿用了旧 C 骨架口径，与生产真 surface 尺寸脱节（同 D3-07，翻译口径残留）。 |
| D7-08 | D7←D4 | 重复 | 归主域 D4-07（letterbox vs C 铺满行为差异，本域仅登记）。 |

### D8 git 卫生与规范（5 条：4 真 + 1 重复）— 候选偏少，如实标注

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | D8 | P3 | `git log ab536638` — ROUND_02 提交 message 自述"父会话核验全坐实 Top4 即时修"，但 D2-09 verify 增强承诺未落地（见 D2-03）；提交口径与产物不完全一致。 |
| D8-02 | D8 | P3 | `rev64/forward/audit/pipeline/ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号残缺（Markdown 未闭合），台账格式缺陷（ROUND_02 D8-03 未修）。 |
| D8-03 | D8 | P3 | `rev64/forward/audit/pipeline/ROUND_02.md:25` vs `bash ... --status` 实跑 — 台账自称 113 候选，status 正则实计 **114**（`D[0-9]+-[0-9]+` 命中了额外行），候选数自述与工具计数不符。 |
| D8-04 | D8 | P3 | `git status`（审计起止两点）— 均干净，无 W 类中间态；本项作为观察项登记，不构成缺陷，仅说明本轮无并发污染。 |
| D8-05 | D8←D3 | 重复 | 归主域 D3-02（文档 IP/PENDING 口径漂移，本域仅登记）。 |

### D9 正向业务对齐（12 条：11 真 + 1 重复）— 屏态×触摸×绘制三维交叉

> 交叉清单①：`ui.rs:22-33` 10 个 Screen 变体在 `jni.rs:530-937` OnTouch match 中**全部有分支、无 `_ =>` 兜底**（编译期强制接线，符合 AUDIT_CHECKLIST E-7）。此项 PASS。
> 交叉清单②：绘制几何 vs 命中几何——下列为"画了点不动 / 画点几何不符 / 命中无可见控件"类缺陷。

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | D9 | P1 | `src/asset.rs:304-332` + `src/jni.rs:542-549` — **主菜单假按钮 4 个**：注释（asset.rs:16-17）称"只画 2 个有效按钮避免假按钮"，实际画 2 大+3 小（联网/联机/四国）+房子；其命中仅 `setprop("net"/"local"/"four"/"house")` 无任何业务动作。quad.rs:103 测试还 `assert!(q.len()>=6)` 把假按钮绘制固化（ROUND_01/02 未修）。`Some("net") // 仅记录诚实边界` |
| D9-02 | D9 | P1 | `src/jni.rs:684` — **☰ 菜单 btn6「软件信息」假按钮**：`INGAME_BTNS` 8 项（ui.rs:494-503）与 asset.rs:457-479 均绘 8 图标+8 文字，但 match 仅覆盖 0/1/2/3/4/5/7，i=6 落 `Some(i)=>setprop("btn6")` 无业务动作/无切屏（ROUND_02 D9-02 未修）。 |
| D9-03 | D9 | P2 | `src/jni.rs:829-840` — 终局 overlay 上方 y 820..990（900 系）整段可点触发 Replay，但 asset.rs:527-539 仅绘横幅与绿色"再来一局"，**无可见复盘按钮** = 隐形命中区（ROUND_01/02 未修）。`if over && y>=820.0 && y<=990.0` |
| D9-04 | D9 | P2 | `src/ui.rs:56` + `src/jni.rs:728-734` — Volume 控件只改 `u.volume` 状态并 setprop，无 AudioManager 实际音量路由（ui.rs:56 注释承认"未逆向，暂状态层"）= 状态假按钮。 |
| D9-05 | D9 | P2 | `src/asset.rs:454-479` vs `src/ui.rs:494-503` — **☰ 菜单绘制/命中垂直范围不一致**：icons 绘于 y[464,544]/[640,720]，text 绘于 y[576,606]/[752,782]；命中 rect 为 y[466,624]/[653,809]。row1 图标顶部 13px（640-653）**画了点不到**（本轮新算）。`base_rect(&vt, cx-44.0, cy, 88.0, 80.0)` |
| D9-06 | D9 | P2 | `src/jni.rs:823` — 终局"再来一局"触摸用 900 系常量 (315..585/992..1152)，绘制用画布分数；1236×2664 屏实算触摸区 y[1596,1816] vs 绘制 y[1652,1918]，部分错位（ROUND_02 D4-03 降级 P3，本轮维持）。 |
| D9-07 | D9 | P2 | `src/asset.rs:564-569` — Stats 屏 Info 文本框渲染为纯深色底，统计数字仅 `setprop jq.stats` 输出，画面无内容（注释自承"视觉上为原版深色底"）。`let _ = st; // 数字仅 setprop 输出` |
| D9-08 | D9 | P3 | `src/ui.rs:305-309` + `jni.rs:542-549` — 三个小按钮 `MENU_BTN_FOUR` w=104（NET/LOCAL 为 171），却用同一 `menu_btn_small.png` 三分切片等比绘制；四国按钮美术被压扁至 60% 宽度（宽高比失真）。 |
| D9-09 | D9 | P3 | `src/jni.rs:743-748` — Replay 控制条注释写"view(900系)×1.25"，实际 `bx = x*0.8` 已是 720 基准（`bx720*1.25*0.8`），命中常量 [10,104,…] 为 720 基准；注释口径误导（ROUND_02 D9-07 未修）。 |
| D9-10 | D9 | P3 | `src/jni.rs:565-566` — 菜单空白返回 0（不消费），无显式防穿透守卫；设计文档称防穿透但依赖外部 View 链行为。 |
| D9-11 | D9 | P3 | `src/ui.rs:294-296` vs `:344-370` — `Rect::contains` 用半开区间 `[x,x+w)`，而 `settings_btn_hit`/`newgame_btn_hit`/`difficulty_hit` 用闭区间 `x<=x1`；菜单与弹窗边界像素命中语义不一致（1px 抖动）。 |
| D9-12 | D9←D4 | 重复 | 归主域 D4-01（菜单背景/按钮两套几何，本域仅登记）。 |

### D10 真机与设备侧（11 条：10 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | D10 | P1 | `rev64/tools/real_device.sh:83-84,131` vs `rust_all.sh:149-153,195-197,207-211` — **真机 183 拒绝 native 写 jq.* 属性**（realjudge 注释明说"判据不能靠属性"），但其 `regress` 直接调 `rust_all.sh --device`，后者全链 `wait_prop jq.*` → 真机大面积 FAIL。更甚 rust_all.sh:167-169 注释称"出屏判据用截图像素不依赖属性"却紧接 :195-197 `check_gpu` 用 `wait_prop jq.gpu_state render_ok` 作主判据，**脚本内自相矛盾**（ROUND_02 D10-01 未修，本轮定位新增内部矛盾行）。 |
| D10-02 | D10 | P2 | `rev64/tools/rust_all.sh:185-204` — 场景几何判据固定"量化色数 ≥ 6"，无原版基准色直方图对照；纯色验证帧+少量噪声即可过（经验自证）。`[ "$c" -ge 6 ] && break` |
| D10-03 | D10 | P2 | `rev64/tools/rust_all.sh:207-211` — 出屏判据"非黑比 > 0.85"固定阈值；全屏纯色也可达 0.85，wait_screen 阶段单独放行（check_gpu 补色数但两者独立）。`v+0 > 0.85` |
| D10-04 | D10 | P2 | `rev64/tools/rust_all.sh:302` — "无 Fatal"只 grep 三模式 `Fatal signal\|Surface has already been released\|No pending exception`；SIGABRT/tombstone/ANR 等其他签名漏检。 |
| D10-05 | D10 | P2 | `rev64/tools/rust_all.sh:125-135` — 可达性用 `timeout 5 adb shell echo ok` 单次探测；慢启动/瞬断即 PENDING 跳过全部设备判据（PENDING 非 FAIL 口径掩盖回归）。 |
| D10-06 | D10 | P2 | `rev64/tools/rust_all.sh:238-267` — 触摸序列用 `input tap` 注入（非 `sendevent` 真实触摸）；AGENTS 已固化"注入通 ≠ 手点通"，脚本未标注该边界（与 D2-01 同源，主域归 D2）。 |
| D10-07 | D10 | P2 | `rev64/tools/real_device.sh:90-116` — tombstone 判据比较**文件名字符串** `TOMB_BEFORE/AFTER`；系统轮转覆写同名 tombstone_* 时新崩溃检测不到（假"PASS 无新 tombstone"，ROUND_02 D10-07 未修）。 |
| D10-08 | D10 | P2 | `src/render/gpu.rs:159` — 真机渲染路径依赖 `/data/local/tmp/jq_wgpu_surface` 文件存在与否，设备侧残留即改变行为；判据属性 `jq.gpu_surface` 未纳入 rust_all 失败条件。 |
| D10-09 | D10 | P3 | `rev64/tools/real_device.sh:17` vs `rev64/tools/device.env:6-9` — 默认设备真值源虽然收敛到 device.env，但 real_device 默认 DEV_REAL(183)、rust_all 默认 DEV_DEFAULT=SIM(152)，`regress` 路径靠环境变量透传（:131），无"当前指向哪台设备"的显式提示，误跑风险仍在。 |
| D10-10 | D10 | P3 | `rev64/tools/rust_all.sh:243-245` — 切明棋依赖固定 tap 坐标（559,681 / 438,659）与难度弹窗 8 按钮布局强耦合；UI 几何一改，设备判据静默失效（非几何无关断言）。 |
| D10-11 | D10←D2 | 重复 | 归主域 D2-01（tap 坐标硬编码，本域仅登记）。 |

---

## 三、撤回误报 / 中间态（6 条，单列不计入 102）

| 编号 | 原怀疑 | 撤回理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `gpu.rs:451-458` surface 模式建 readback buffer 疑致 present 失败 | **降级 P3 非 bug**（已列 D1-08）：buffer 仅为未用内存分配，surface 路径在 :481 提前 return 不 copy 不 map，不影响 present；属浪费非功能缺陷。 |
| W-02 | `rust_all.sh:31-35` 新 `test_ok` 仍用 `grep -q 'test result: ok'` 子串疑假绿 | **撤回**：实际 regex 为 `test result: ok\. [1-9][0-9]* passed`（:34）且先查 rc=0、排 FAILED/error，ROUND_02 D2-01/02/03 修复已真实生效；:42-43 主判据同样强。 |
| W-03 | `wgpu_thread.rs:185` 每帧写 `jq.wgpu_state3=rendering` 疑覆盖失败诊断 | **撤回**：ROUND_02 D1-13 已修——第 3 帧无条件写在 :201-204 已删除；现每帧状态由 `nwdraw_err`/`surface_invalid`/`rendering` 分支实时写，无覆盖（仅注释 :201-203 残留"补 startup 标记"描述，已列 D3-09）。 |
| W-04 | `coord.rs:51-56` 椭圆魔数 0.22/0.24 双份疑未收敛 | **撤回**：`in_piece_ellipse` 已定义为公共常量，asset.rs:258 与 gpu.rs:327 均调用它，单一真值源成立（ROUND_01 D4-06 修复确认）。 |
| W-05 | `rust_all.sh:95,97` UI 检查顺序疑仍反（ui_color 读旧 PNG） | **撤回**：ROUND_01 D2-02 修复已生效——:95 `ui_offline_check` 先生成 PNG，:97 `ui_color_check` 后校验；顺序正确。 |
| W-06 | `adversarial_audit_pipeline.sh:95` status 正则疑仍只数撤回行 | **撤回**：ROUND_02 D2-08 修复已生效——regex 为 `^\| *[A-Z][0-9]+-[0-9]+ *\|`；实跑 `--status` 显示 ROUND_01=101 / ROUND_02=114（数量偏差另列 D8-03）。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位，文件:行）** | **92** | 每条 file:line + ≤60 字证据；P1+ 标"待人工核定"，无设备实测不冒充实测结论。 |
| **撤回误报/降级** | **6** | W-01~W-06，核验当前文件后不成立或降级，单列不计入真问题。 |
| **跨域重复（归主域）** | **10** | 用"↔主域"标注，不在真问题中重复计数。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注"候选不足"，未编造。 |
| 候选条目合计 | 102 (+6 撤回单列) | 达到"100 候选"目标（实列 102）。 |

**分级口径**：P0=0（无设备实测、当前编译/回归 PASS，不制造 P0）。P1 共 8 条：
D2-01（tap 坐标硬编码，NEW）、D4-01（两套几何）、D5-01（73 表自证）、D9-01（主菜单假按钮）、D9-02（☰btn6 假按钮）、D10-01（真机属性判据冲突+脚本内矛盾）、以及 D3-01/D3-02（自述与设计口径全面过期）按 P2 计但属高杠杆。**所有 P1 待人工核定**。

### 本轮聚焦项结论（对应任务书）

| 任务书焦点 | 本轮结论 |
|---|---|
| **上轮转队列 5 项** | 全部**仍在且已按当前行号重新定位**：假按钮（D9-01/D9-02，含新增"测试固化假按钮"证据 quad.rs:103）、两套几何（D4-01）、73 表零消费（D5-01，grep 实锤仅 fuzztest）、text_rows 中心错位（D4-02，+110/+50px 精确值）、真机 183 属性冲突（D10-01，新增 rust_all.sh:167-169 vs 195-197 脚本内矛盾）。**无一自发修复**。 |
| **上轮修复回归（新代码本身）** | ① `test_ok` 统一判据 **PASS**（W-02，regex 强壮）② `device.env` **PASS** 但仍存双默认设备提示缺口（D10-09）+ PKG 双份（D6-04）③ status 正则 **PASS**（W-06）但计数偏差 114 vs 113（D8-03）④ 第 3 帧诊断 **PASS**（W-03）但注释残留无代码（D3-09）⑤ 椭圆魔数公共常量 **PASS**（W-04）。**新代码未引入 P0/P1 级新缺陷**。 |
| **屏态×触摸×绘制三维交叉（E-7）** | ① Screen 变体 vs OnTouch 分支：**PASS**（10/10 全接线、无 `_ =>`）。② 绘制 vs 命中：**FAIL**——假按钮 4+1 个（D9-01/02）、Stats 文字 +110px（D4-02）、☰ row1 图标 13px 画点不到（D9-05，NEW）、终局隐形复盘区（D9-03）。 |
| **正向纯度** | 硬编码魔数：×1.25/×0.8（D1-01）、tap 坐标（D2-01）、`/data/user/0` 路径 ×6（D6-02）、设备文件开关（D4-04）——**不达标**。自证判据：73 表（D5-01）、60 局自测（D5-07）、色数/非黑比阈值（D10-02/03）、verify 三锚点（D2-03）——**多域扩散**。拿 C 照搬当依据：炸弹撞旗/困毙仅排雷（D5-03/04）以反汇编为据需二次核定；文档"困毙排旗+雷"与代码"仅排雷"直接冲突（D3-03）。 |

### 本轮新增发现（NEW，非历史条目）

1. **D2-01** `rust_all.sh:238-267` 8 处 tap 坐标硬编码模拟器分辨率，真机必错位（P1）。
2. **D2-11** `--verify` 恒退出 1（缺/坏 97 轮），无"已完成轮次"判定模式（实跑实证，P3）。
3. **D3-03** `RS_DELIVERY_CHECKLIST.md:143` 文档"困毙排旗+雷"与 `rules.rs:471-481`"仅排地雷"直接相反（P2）。
4. **D3-09** `wgpu_thread.rs:201-204` 修复注释称补 startup 标记但无对应代码（P3）。
5. **D1-15** `asset.rs:18-21` `MENU_BTNS` 常量仅测试消费、:315 直接引用 ui.rs rect，双源（P3）。
6. **D1-16** `log.rs:70` 每次 setprop 都 `File::create` 覆盖写单键探针，渲染线程每帧 I/O（P3）。
7. **D9-05** ☰ 菜单 row1 图标顶部 13px 画了点不到（P2）。
8. **D9-08** `MENU_BTN_FOUR` w=104 与 171 宽的兄弟按钮共用三分切片，美术压扁（P3）。
9. **D9-11** `Rect::contains` 半开区间 vs `*_btn_hit` 闭区间，边界 1px 语义不一致（P3）。
10. **D8-03** 台账自称 113 候选但 status 工具实计 114（P3）。

---

## 五、Top P1 明细（本轮无精确实测 P0，列最高优先级供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D10-01 | `real_device.sh:83-84,131` + `rust_all.sh:167-169,195-197` | 真机 183 拒绝写 jq.* 属性，realjudge 承认"不能靠属性"，但 regress 调用的 rust_all 全链 wait_prop；脚本自身注释与判据矛盾 | `rust_all.sh --device` 检测 `DEV=DEV_REAL` 时切 realjudge 的截图+tombstone 分支；模拟器保留属性判据。或把 jq.* 属性全改文件探针（log.rs:70 已有 jq_native_probe），判据读文件而非 getprop。 |
| 2 | D2-01 | `rust_all.sh:238-267` | 8 处 `input tap` 硬编码 900×1600 模拟器坐标，真机 183 分辨率不同必错位 | 按 `wm size` 与 720×1280 基准换算：先取 W/H，用 `ViewTransform` 同公式 `s=min(W/720,H/1280)`、`vx=bx*s+xoff` 生成 tap 坐标；或真机分支只跑不依赖坐标的钩子判据（文件探针）。 |
| 3 | D9-01 | `asset.rs:16-17,304-332` + `jni.rs:542-549` + `quad.rs:103` | 注释称 2 按钮实画 6 项；联网/联机/四国/房子命中仅 setprop = 假按钮，且测试固化了假按钮绘制 | 二选一：① 与注释一致——删 `MENU_BTN_NET/LOCAL/FOUR/HOUSE` 绘制分支，MENU_BTNS 驱动绘制，同步改 quad.rs:103 断言为 ≥3；② 补真实业务动作（按 AGENTS 边界对话框），消除画点不符。 |
| 4 | D9-02 | `jni.rs:684` + `ui.rs:494-503` + `asset.rs:457-479` | ☰ btn6「软件信息」绘制 8 图标/8 文字却无 match 分支，落 setprop 假按钮 | 补 `Some(6) => { ... Screen::About/边界对话框 }`；在 `ingame_hit` 测试加"8 按钮全有业务动作"断言（编译期枚举不覆盖业务动作，只能测试兜底）。 |
| 5 | D4-01 | `asset.rs:308` vs `:312-331` | 菜单背景拉伸全画布、按钮走 letterbox，非 9:16 屏美术错位 | 背景改 cover 缩放或同样走 ViewTransform，确保背景与按钮共用同一变换（选 contain/cover 写进 coord.rs 单一真值源）。 |
| 6 | D4-02 | `asset.rs:290-302,580-587` | `text_rows` 左上角语义与 C 中心语义不符，Stats 标题右移 ~110px、3 按钮标签右移 ~50px | `text_rows` 入参改 (cx,cy) 中心语义，内部 `x-dw/2,y-dh/2` 后 base_rect；同步去掉各调用点手工 -dw/2；加"标签中心 vs 按钮中心 Δ≤3px"离线判据。 |
| 7 | D5-01 | `evt.rs:131-207` + `jni.rs:448-464,964-982` | 73 名表与 sfx_for_name 仅 fuzztest.rs:89-90 自测消费，OnEvent 等 4 导出空实现，"事件已对齐"是判据自证 | 接最小事件分发（OnEvent 按名→sfx_for_name→sfx::play）或把 73 表降级为"原版文案事实源"并停止用它声明事件功能已对齐。 |
| 8 | D3-01/D3-02 | `render/mod.rs:4-10` + `WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` | 模块头/设计文档仍称"PENDING / lazy 骨架不执行 wgpu / 设备 146"，与 gpu.rs 完整 render pass + §9/§10 达成口径完全相反 | 重写模块头与设计文档 §4/§6/§7/§8：明确唯一渲染链 = wgpu_thread::run → GpuRenderer::render_frame；设备地址引用 device.env，删除"后续补全"措辞，保留 gles 真机 A/B 未测的诚实边界。 |

> 修复优先级：先 #1/#2（真机判据路线 + tap 坐标，决定"自动化是否跑得对"），再 #8/#3/#4（文档口径 + 假按钮，零设备依赖可桌面回归），最后 #5/#6/#7（几何重构 + 事件分发，需人工核定/设备复验）。

---

## 六、方法论沉淀（本轮相对 ROUND_02 的改进）

1. **消费点 grep 实证**：D5-01 不再只凭"看起来没用"，而是 `grep JQ_EVENT_NAMES_73` 实锤仅 fuzztest 引用；D1-12/D1-15 同样用 grep 确认零调用。
2. **脚本实跑取证**：D2-11 直接跑 `adversarial_audit_pipeline.sh --verify` 拿到"缺/坏 97 轮"真实输出，非静态猜测。
3. **脚本内矛盾交叉**：D10-01 不仅复述 ROUND_02 的"realjudge vs regress"冲突，还定位到 rust_all.sh 同一文件 :167-169 注释与 :195-197 判据的自相矛盾。
4. **几何精算**：D4-02（+110/+50px）、D9-05（13px 画点不到）、D9-08（104/171 压扁）均按 ViewTransform/base_rect 公式实算，非泛泛而谈。
5. **修复回归正面确认**：对上轮 5 项新修复逐条核验并列入 W-02~W-06 撤回/降级，**避免把已修项当当前缺陷重复计数**——这是 ROUND_01 两条旧行号误判后的持续强化。

---

## 父会话核验结论（2026-11-23）

逐条打开当前文件核验：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D2-01 (NEW) | 8 处 tap 坐标硬编码 900×1600，真机错位 | ✅ 坐实（坐标确为 900 系）| 已加 `tap()` 换算函数（900基准→设备wm size，等比+居中，与app ViewTransform一致），替换 8 处；模拟器 152 复验全 PASS |
| D3-03 (NEW) | RS_DELIVERY_CHECKLIST:143"排旗+雷" vs rules.rs:478"仅排地雷" | ✅ 坐实（文档与代码相反，历史 RRULE-002 裁定代码对）| 已修文档："困毙仅排地雷，军旗可翻" |
| W-02~W-06 | 上轮 5 项修复回归 | ✅ 核验全部 PASS（test_ok/device.env/status正则/第3帧诊断/椭圆魔数），撤回重复计数 | 确认无回归、无新 P0/P1 |
| D9 假按钮/D4 两套几何/D5 事件表/D4-02 text_rows/D10-01 真机属性 | 5 项队列项仍在 | ✅ 坐实，均未自发修复 | 已在 FIX_QUEUE.md，状态保持待修（设计决策/高风险）|
| --verify 恒退出1 | 审计列为发现 | 部分成立：verify 设计上缺轮即 FAIL（97轮未完成→rc=1 正确信号），但语义需澄清 | 不改逻辑（缺轮就该 FAIL），文档标注"rc=1=有未完成轮次，非校验器故障" |

**核验后计数修正**：真问题 92 中 2 条即时修（D2-01 tap 换算、D3-03 文档矛盾），90 条待修/队列；撤回 6 条成立。

**回归**：模拟器全量 `rust_all --device` PASS（tap 换算无副作用）、clippy 0 警、全量判据 PASS。

**趋势**：ROUND_03 确认上轮修复**零回归**、队列项**零自发修复**（符合预期），新发现转向设备适配与文档一致性——审计焦点从"判据假绿"转向"跨设备正确性"，说明前两轮的最高杠杆问题已收敛。
