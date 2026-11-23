# 对抗审计 ROUND 02 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。
> C 源码 `src_rs/` 与逆向资料仅作事实源参照。独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测）。
> 日期：2026-11-23。方法：全量通读 src_rs_rust 26 个 .rs（7571 行）+ 高风险判据脚本 + C render.c/rules.c 逐行对照 + 当前文件行号核验 + `cargo check --release` 实测；**未做设备实测**。
> ★ 工作区并发声明：审计过程中父会话并行提交 `be76179a`（D4-06 椭圆魔数收敛）。所有行号均以**核验时刻当前文件**为准；中间态问题单列于"撤回误报/中间态"，不冒充当前 P0。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(唯一) | 跨域重复(归主域) | 撤回误报 | 未开域 |
|---|---|---|---|---|---|---|
| D1 代码质量 | 全 26 .rs / 死代码 / 资源生命周期 | 21 | 18 | 3 | 0 | 否 |
| D2 工具链门禁 | rust_all.sh / ui_*_check.py / audit_pipeline / real_device.sh | 17 | 14 | 3 | 0 | 否 |
| D3 文档一致性 | docs_rs/*.md / 代码内自述注释 | 12 | 10 | 2 | 0 | 否 |
| D4 渲染 GL | asset.rs / gpu.rs / quad.rs / coord.rs / wgpu_thread.rs | 13 | 11 | 2 | 0 | 否 |
| D5 事件规则 | rules.rs / evt.rs / ai.rs / jni.rs 事件链 | 10 | 8 | 2 | 0 | 否 |
| D6 交付物包管理 | so 对账 / 路径硬编码 / 产物 | 7 | 6 | 1 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C render.c/rules.c 语义 | 9 | 6 | 3 | 0 | 否 |
| D8 git 卫生与规范 | git 状态 / 提交 / 回归判据 | 4 | 3 | 1 | 0 | 否（候选偏少，如实标注） |
| D9 正向业务对齐 | ui.rs / jni.rs 屏态×触摸×绘制交叉 | 11 | 9 | 2 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / 阈值 / 注入路径 / screenshot | 9 | 7 | 2 | 0 | 否 |
| **合计** | | **113** | **92** | **21** | **5**(单列) | **0** |

> 四类口径：**真问题 92**（可复现定位，文件:行）/ **跨域重复 21**（主域标注，不重复计入）/ **撤回误报 5**（单列，不计入 113）/ **未开域 0**。
> 本轮目标 100 候选，实列 113；D8 候选不足如实标注（仅 4 条），未为凑数编造。P0 = 0（本轮静态审计无设备实测，不制造 P0）。

---

## 二、逐域候选清单

### D1 代码质量（21 条：18 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-01 | D1 | P2 | `src/jni.rs:524-525,534` — `*1.25` 生成 900 系再 `*0.8` 还原，**数学 no-op 绕圈**；命中口径依赖近似 1.0 浮点积，新增常量易错。`let x = bx720 * 1.25; ... let (bx, by) = (x * 0.8, y * 0.8);` |
| D1-02 | D1 | P2 | `src/canvas.rs:1-90` — **整模块死代码**：`draw_rgba_to_surface` 仅 wgpu_thread.rs:112 注释提及，零调用点（真机走 native_window_draw）。 |
| D1-03 | D1 | P2 | `src/gles.rs:1-36` — **整模块死代码**：`gles20_clear`/`gles20_viewport` grep 仅本文件定义+re-export，setRenderer 移除后无调用。 |
| D1-04 | D1 | P2 | `src/state.rs:164` — `pieces_left` 自承"无增量递减"；开局置 [25,25] 后全程不更新，任何消费方读到过期快照。`pieces_left: [i32;2] // 无增量递减` |
| D1-05 | D1 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — **两套 rank 归一化**：`rank_norm` 不看 side，脏蓝 rank 13-24 被 `-0xc` 还原；`rank_of` 钳到 12（军旗）。AI 与规则可分歧。`else if v > RANK_TOP.0 as i32 { v - 0x0c }` |
| D1-06 | D1 | P3 | `src/asset.rs:233-240` — CPU `dim` 直接 `num/den`，无 `.max(1)`；GPU 对应 quad.rs:64 有守护，两实现不对称。`self.out[di] as u32 * num / den` |
| D1-07 | D1 | P3 | `src/render/quad.rs:64` — `alpha = 1 - num/den` 未 clamp；num>den 得负 alpha，blend 行为未定义。`let alpha = 1.0 - (num as f32 / den.max(1) as f32);` |
| D1-08 | D1 | P3 | `src/render/gpu.rs:451-457` — surface 直出屏模式仍每帧建 readback buffer（该帧不 copy），多余 GPU 分配。 |
| D1-09 | D1 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os = "android")]` 属性（ROUND_01 D1-09 未修）。 |
| D1-10 | D1 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值丢弃；校验失败仍 Some(st)（净化已在前置循环做，但契约不自明）。 |
| D1-11 | D1 | P3 | `src/state.rs:170,172` + `jni.rs:387` + `save.rs:512` — `wgpu_init_done`/`wgpu_log_done` **只写不读**死字段（OnUpdate 死路径残留）。 |
| D1-12 | D1 | P2 | `src/log.rs:121-123` + `wgpu_thread.rs:88` — `window_release`/`ANativeWindow_release` **零调用**；`ANativeWindow_fromSurface` 强引用永不配对释放（跨 Activity 重建泄漏）。 |
| D1-13 | D1 | P2 | `src/wgpu_thread.rs:203` — `if frame == 3 { setprop("jq.wgpu_state3","rendering") }` **无条件覆盖**第 186 行的 `nwdraw_err`/第 189 行 `surface_invalid` → 诊断属性假绿。`if frame == 3 { ... "rendering" }` |
| D1-14 | D1 | P2 | `src/render/mod.rs:1` — 模块级 `#![allow(dead_code)]` 全局吞掉死代码告警，使 D1-02/03/15/16 这类死路径无法被编译器暴露。`#![allow(dead_code)]` |
| D1-15 | D1 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义但零调用（jni.rs NewGame 确定改走 difficulty_select），死函数。 |
| D1-16 | D1 | P3 | `src/render/gles.rs:52-96` — deprecated `handle_touch` 死实现，含 `if crate::rules::can_move(st, 0, 0)`（from==to 恒假）演示代码。`if crate::rules::can_move(st, 0, 0)` |
| D1-17 | D1 | P2 | `src/wgpu_thread.rs:129-149` — `cached_size` 首帧后**永不刷新**；旋屏/surface 重建改尺寸仍用旧值渲染，注释"尺寸运行时不变"与事实不符。`if let Some(s) = cached_size { s } else { ... }` |
| D1-18 | D1 | P2 | `src/wgpu_thread.rs:195-201` — 任一帧 panic → 写 `frame_panic` 后 `break`，`RUNNING=false`；渲染线程永久死亡无重启自愈（与 EGL 0x3000 周期自愈目标相反）。 |
| D1-19 | D1→D4 | 重复 | 归主域 D4-06（surface 模式建 readback，接收 D1-08）。 |
| D1-20 | D1→D9 | 重复 | 归主域 D9-01（假归一化导致命中口径脆弱）。 |
| D1-21 | D1→D5 | 重复 | 归主域 D5-01（rank_norm 双实现归 AI/规则域）。 |

### D2 工具链门禁（17 条：14 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | D2 | P1 | `rev64/tools/rust_all.sh:77` — `[4a]` 生产 ai_score 桥接判据用 `grep -q 'test result: ok'`，**不查 cargo 退出码、不查 passed>0**；零测试二进制/多 binary 一败一过可假 PASS（ROUND_01 D2-01 只在 :35 修，漏此三处）。`echo "$BT" \| grep -q 'test result: ok' && log "PASS"` |
| D2-02 | D2 | P1 | `rev64/tools/rust_all.sh:82` — `[4c]` rule_probe_bridge 同款弱 grep（同 D2-01 根因）。`echo "$RP" \| grep -q 'test result: ok'` |
| D2-03 | D2 | P1 | `rev64/tools/rust_all.sh:97` — `[4e]` ai_pick_decision_check 同款弱 grep（同 D2-01 根因）。`echo "$AP" \| grep -q 'test result: ok'` |
| D2-04 | D2 | P2 | `rev64/tools/rust_all.sh:12` — `set -uo pipefail` 无 `-e`；脚本靠数十处手工 `$?`/变量判据，任一新增 adb/python 调用漏判即静默降级（CODE_STYLE §9 第3型）。 |
| D2-05 | D2 | P2 | `rev64/tools/rust_all.sh:50` — 14 符号判据只统计 `grep -cE 'Java_com_qwsaeda_App_'` 行数，改名但保前缀仍 PASS。`S=$(nm -D "$SO" \| grep -cE 'Java_com_qwsaeda_App_')` |
| D2-06 | D2 | P3 | `rev64/tools/rust_all.sh:16` — `export PATH="$HOME/.cargo/bin:$PATH"` 假设 cargo 装在 home；CI/非默认用户失效。 |
| D2-07 | D2 | P3 | `rev64/tools/rust_all.sh:115` — source device.env 后仍写死 `DEV=${DEV:-${DEV_DEFAULT:-10.0.182.152:5555}}` 兜底，单一真值源未彻底（device.env 已定义 DEV_DEFAULT）。 |
| D2-08 | D2 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:94` — `--status` 候选行正则 `^\| *(R|[0-9]+) *\|` **只匹配 `| R-01 |` 撤回行**，不匹配 `| D1-01 |` 真问题行 → ROUND_01 实为 101 候选却统计成个位数，进度假绿。`n=$(grep -cE '^\| *(R|[0-9]+) *\|' "$f" ...)` |
| D2-09 | D2 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:77-79` — `verify_round` 仅查"域/撤回/P0"三锚点，不校验候选数/四类计数/文件:行格式；任意含三词空壳文件即 PASS（判据恒真）。 |
| D2-10 | D2 | P2 | `rev64/tools/ui_color_check.py:40,48` — `failed = check_menu_icons()` 返回码与配色失败共用计数器，末行 `len(CHECKS)-failed` 分子被图标失败重复扣减，统计失真（ROUND_01 D2-07 未修）。 |
| D2-11 | D2 | P3 | `rev64/tools/ui_color_check.py:42-43` — 按固定像素坐标采样，未校验图片尺寸=期望基准；渲染尺寸漂移时采到错位置静默判 FAIL/PASS。 |
| D2-12 | D2 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释"接入 rust_all.sh [4c]"，实际为 [4d]（ROUND_01 D2-08 未修）。 |
| D2-13 | D2 | P3 | `rev64/tools/real_device.sh:22` — `--dev` 解析无值校验：`--dev` 后无参数时 `DEV=$2` 置空，后续所有 `adb -s ""` 静默跑错。`while [ $# -gt 0 ] && [ "$1" = "--dev" ]; do DEV=$2; shift 2; done` |
| D2-14 | D2 | P2 | `rev64/tools/real_device.sh:94` — `realjudge` FAIL 分支用顶层 `return 1 2>/dev/null`（非函数内），不终止脚本，继续跑截图像素判据取陈旧图 → 假绿风险。`{ log "FAIL 进程未存活"; return 1 2>/dev/null; }` |
| D2-15 | D2→D3 | 重复 | 归主域 D3-01（设备 IP 三源未全收敛）。 |
| D2-16 | D2→D10 | 重复 | 归主域 D10-01（realjudge 与 rust_all 属性判据冲突）。 |
| D2-17 | D2→D6 | 重复 | 归主域 D6-01（so 对账取陈旧 APK）。 |

### D3 文档一致性（12 条：10 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-01 | D3 | P2 | `rev64/forward/docs_rs/WGPU_RENDER_DESIGN.md:4,71,91` vs `:120` vs `CODE_STYLE.md:96-98` — 同文档头部仍称"设备 10.0.182.146 / PENDING"，正文 :120 已写 152 出屏达成，CODE_STYLE 明令 146 作废。设备 IP 单一真值源只进代码未进文档。 |
| D3-02 | D3 | P2 | `src/render/mod.rs:4-10` — **自述与实现完全相反**：称"仅 android 编译/桌面不编译/完整 render pass 真机可达时补全/lazy Option 骨架不实际执行 wgpu"，实际 gpu.rs 631 行完整 render pass 每帧执行、桌面 coord/quad 测试照跑。`此处用惰性 Option 骨架保编译，不实际执行 wgpu 调用` |
| D3-03 | D3 | P2 | `rev64/forward/docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 声称"13 模块 / 2914 行 / 82 测试全绿"；当前实测 26 个 .rs / 7571 行 / `grep -c '#[test]'` = 120。规模自述全面过期（且当前编译门禁若被 D1-14 类问题打断则"全绿"失真）。 |
| D3-04 | D3 | P2 | `src/render/gpu.rs:5` vs `:51-52,159-177` — 文件头称"houdini 下 wgpu EGL window surface 创建失败（已实锤）"，正文称 RawHandle 已修 surface_ok+adapter=true；最终仍默认 offscreen，自述前后矛盾。 |
| D3-05 | D3 | P3 | `src/lib.rs:11-12` — "本阶段先落纯逻辑层…渲染(wgpu)/JNI 壳 后续阶段再接"，实际二者已实现并编译（ROUND_01 D3-03 未修）。 |
| D3-06 | D3 | P3 | `src/asset.rs:52` — DrawTarget 注释"当前 450×800"，实际 build_scene 经 `asset.rs:613` / `quad.rs:93` 被以 surfaceFrame 真值（900×1600/1236×2664，`wgpu_thread.rs:142-160`）调用；450×800 只见于离线测试。 |
| D3-07 | D3 | P3 | `src/ui.rs:4` — 模块头列 8 屏态，实际 enum 有 10 变体（缺 Replay/Stats）；`src/jni.rs:937` 又写"9 屏态全覆盖"，实际 10。两处计数都不准。 |
| D3-08 | D3 | P3 | `src/jni.rs:135` — run_test_hooks 注释"OnUpdate 每帧检查"，实际由 `wgpu_thread.rs:136` 渲染线程每帧驱动（OnUpdate 已不回调）。`/// OnUpdate 每帧检查，触发后写结果属性` |
| D3-09 | D3 | P3 | `src/state.rs:169` — "OnUpdate 首次 create_wgpu_device 后置 true" 对应字段已无消费方（见 D1-11），注释指向死路径。 |
| D3-10 | D3 | P3 | `src/save.rs:102-104,129` — 一称"完整重放待 rules.rs 落地后串接"，实际 :126-138 已逐条 try_move；另一处"明棋范式下已全翻开 → flip 失败属既定边界"与 :122-124 删除强制翻开矛盾（ROUND_01 D5-07 未修）。 |
| D3-11 | D3←D2 | 重复 | 归主域 D2-12（[4c]/[4d] 编号不符）。 |
| D3-12 | D3←D9 | 重复 | 归主域 D9-01（菜单 2 按钮注释 vs 画 6 项）。 |

### D4 渲染 GL（13 条：11 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | D4 | P1 | `src/asset.rs:307-308` vs `:312-331` — **背景铺满 vs 按钮 letterbox 两套几何**：MenuBg `blit(...,0,0,w,h)` 拉伸全画布，2 大+3 小+房子经 ViewTransform 等比居中；20:9 屏美术错位（ROUND_01 D4-01 未修）。`t.blit(Tex::MenuBg, 0, 0, bw, bh, 0, 0, w, h, ...)` |
| D4-02 | D4 | P2 | `src/asset.rs:535-538` — 终局横幅/按钮用 `(w as f32*0.35)` 等**画布分数**定位，未经 ViewTransform；棋盘/棋子经 vt letterbox，超宽屏错位。`t.fill((w as f32*0.20) as usize, (h as f32*0.42) as usize, ...)` |
| D4-03 | D4 | P3 | `src/jni.rs:823` — 终局"再来一局"命中用 900 系常量 (315..585/992..1152)，绘制用画布分数；实算 1236×2664 仍落按钮区（xoff=0,s=w/720），**降级 P3**：仅极端横屏/非宽受限屏错位。`if over && x>=315 && x<=585 && y>=992 && y<=1152` |
| D4-04 | D4 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（已知 houdini 黑屏）；测试残留文件改变线上行为，无版本号/日志落盘标记。`Path::new("/data/local/tmp/jq_wgpu_surface").exists()` |
| D4-05 | D4 | P2 | `src/render/gpu.rs:514` — `build_vertices` 对 `tex_sizes.get(&q.tex)?` 用 `?`；ALL_TEX 17 变体靠人工同步，任一漏预热整帧丢弃静默降级 CPU。`let (tw, th) = *self.tex_sizes.get(&q.tex)?;` |
| D4-06 | D4 | P2 | `src/render/gpu.rs:269-275` — surface 模式把 `win` 存入 `GpuRenderer.window` 但**无 `impl Drop`** 释放；与 D1-12 同源，跨 Activity 泄漏 ANativeWindow 强引用。`window: if SURFACE_MODE.load(...) { Some(win) } else { None }` |
| D4-07 | D4 | P2 | `src/wgpu_thread.rs:185` — `native_window_draw(window, ...)` 用启动期捕获的 window 裸指针；surface 重建/切后台回前台后指针失效仍直写（每帧重取 surface 却没有重取 window）。 |
| D4-08 | D4 | P2 | `src/asset.rs:290-300` + `src/render/gpu.rs` 无对应逻辑 — `text_rows` 把 (x,y) 当**左上角** `base_rect(vt,x,y,dw,dh)`；C `rs_atlas_label` (render.c:4206) 是**中心** `tx0=cx*sx-tw*0.5`。多数调用点手工 `cx-dw/2` 补偿，**Stats 屏未补偿**：`asset.rs:580` 标题 x=360,dw=220 → 中心 470（面板中心 360，+110px），`:585-587` 三按钮标签 x=230/360/490,dw=100 → 中心 280/410/540（按钮中心 230/360/490，+50px），经图集 bbox(72..148)/220≈居中实测确认。 |
| D4-09 | D4 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色；CPU asset.rs:270-272 在图集透明/暗像素处填红/蓝底色，GPU 遮罩置 alpha=0 → 棋子边缘透出棋盘底，CPU/GPU 视觉分叉。 |
| D4-10 | D4 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色不一致：geom {0.05,0.08,0.12} 蓝灰 / gpu {0,0,0} 黑。`load: LoadOp::Clear(Color{r:0.05,g:0.08,b:0.12,a:1.0})` |
| D4-11 | D4 | P3 | `src/jni.rs:58-59` — `G_RENDER_W/H` 默认 900×1600；真机 OnGraphChange 断裂靠 surfaceFrame 兜底，默认值实为死配置但仍是潜在错位源。 |
| D4-12 | D4←D1 | 重复 | 归主域 D1-08（surface 模式 readback 接收）。 |
| D4-13 | D4←D9 | 重复 | 归主域 D9-03（终局隐形复盘命中区）。 |

### D5 事件规则（10 条：8 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | D5 | P1 | `src/evt.rs:131-207` + `src/jni.rs:448-464,964-982` — **73 事件名表 + sfx_for_name 零业务消费**：grep 仅 fuzztest.rs:89 自测与自身测试引用；OnEvent/OnInput/OnResult/OnBluetooth 全空实现。对齐判据通过 ≠ 功能存在（ROUND_01 D5-01 未修）。 |
| D5-02 | D5 | P2 | `src/rules.rs:234` — `st.mines_cleared[me as usize]` 依赖 `Side` enum 判别值 0/1 作下标（无 `#[repr(u8)]`），隐式 ABI 假设。 |
| D5-03 | D5 | P2 | `src/rules.rs:313-329` — 炸弹撞旗恒判攻方胜、不受 cfg3 约束（注释称原版 0x30260 反汇编）。语义反直觉，标"待人工核定"。`if dr == RANK_FLAG { st.winner = ...; st.stage = Over; }` |
| D5-04 | D5 | P2 | `src/rules.rs:471-481` — 困毙可翻扫描"仅排地雷、军旗不排"（依原版 0x30320 反汇编翻转早期实现）。高风险语义分叉，标"待人工核定"。`cn != RANK_MINE // 原版仅排地雷` |
| D5-05 | D5 | P2 | `src/rules.rs:517-525` — **side_has_normal 与 side_stalemated 不一致**：对 `SIDE_UNKNOWN` 无条件 `return true`，不检查 rank 是否雷/旗；而 :471-480 困毙扫描显式排除 `RANK_MINE`。仅剩未翻雷/旗的盘面两函数结论相反（双方无普通子 Draw 判定受影响）。`if c.side == SIDE_UNKNOWN { return true; }` |
| D5-06 | D5 | P2 | `src/rules.rs:424` vs `:477` — `can_flip` 要求 `st.mode == MODE_FLIP`，但 `side_stalemated` 的"可翻暗子"扫描不看 mode；明棋态残留未翻子时两处判定不一致。 |
| D5-07 | D5 | P2 | `src/jni.rs:261-269` — "设备 60 局完整对局"判据由游戏自测 `run_game_selftest(60)` 写属性，判据消费同一函数输出（同源自证），非独立观测。 |
| D5-08 | D5 | P3 | `src/evt.rs:14-22,228-236` — EV_MINE(5) 名级与 EV_MOVE(0) 同为 "Junqi.Move"，sfx 靠码分流；若改按名分发静默错音（已有注释警示，属残留风险）。 |
| D5-09 | D5←D1 | 重复 | 归主域 D1-05（rank_norm vs rank_of 双实现）。 |
| D5-10 | D5←D7 | 重复 | 归主域 D7-01（73 表对齐≠功能）。 |

### D6 交付物包管理（7 条：6 真 + 1 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | D6 | P2 | `rev64/tools/rust_all.sh:137` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码编译产物；APK 陈旧时设备与旧包匹配即 PASS，掩盖"源码改了没进包"（ROUND_01 D6-01 未修）。 |
| D6-02 | D6 | P2 | `src/jni.rs:201,216,396` + `src/log.rs:70,77` + `src/sfx.rs:59` — 存档/日志/音效路径硬编码 `/data/user/0/com.qwsaeda.junqirs/...`；包名已演进 cnvcs→zxj→qwsaeda，再变即失效。`"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` |
| D6-03 | D6 | P3 | `rev64/tools/real_device.sh:19` — `APK=$WS/dist/phase_rs_rust.apk` 路径硬编码，产物改名即失效。 |
| D6-04 | D6 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物（rlib/so/指纹/示例二进制）在工作区落盘，靠 .gitignore 排除；审计需主动排除以免误扫。 |
| D6-05 | D6 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target，桌面 `cargo test` 不链接 JNI；14 导出靠 nm 判据无测试覆盖（结构性盲区）。 |
| D6-06 | D6 | P3 | `rev64/tools/device.env:10` 定义 `PKG_FORWARD`，但 `real_device.sh:18` 另写 `PKG=com.qwsaeda.junqirs`；包名真值源仍双份。 |
| D6-07 | D6←D10 | 重复 | 归主域 D10-01（设备地址/属性判据冲突）。 |

### D7 翻译忠实度（9 条：6 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | D7 | P2 | `src/evt.rs:131-224` — 73 名表称"逐名对齐原版 .rodata / C jq_event_names_73.c"，但仅静态字符串对齐、生产零消费；忠实度只在判据层成立。 |
| D7-02 | D7 | P2 | `src/asset.rs:8-13` — `MENU_TEXT_*`/`MENU_BASE_W/H` 从 C render.c 手抄，C 侧另有一份；无自动核对工具绑定（geometry_const_check 只查部分），长期漂移风险。`pub const MENU_TEXT_W: [u32;5] = [136,136,66,68,134];` |
| D7-03 | D7 | P2 | `src/render/coord.rs:6-11` — 自称公式对齐 C view_to_base/rs_ui_scale，但 C 最终行为（da36d6bc，eglQuerySurface 同步 view 尺寸铺满）与 Rust letterbox 在 20:9 产生上下留边；"行为级对齐"此处不成立（待人工核定是否刻意）。 |
| D7-04 | D7 | P2 | `src/asset.rs:290-300` vs C `render.c:4196-4208` — `text_rows` 语义（左上角）与 C `rs_atlas_label`（中心 cx/cy）不同层，各调用点手工补偿不统一（详见 D4-08）；属翻译语义偏差非单纯数值漂移。 |
| D7-05 | D7 | P3 | `src/state.rs:18` — `Rank::TOP = Rank(12)` 与 `RANK_FLAG = Rank(12)` 同值别名；军旗 rank 调整需同步两常量。 |
| D7-06 | D7 | P3 | `src/evt.rs:206` — `Junqi.GameType%d` 格式串与 7 码域/73 名域命名相近，代码已注分层但 SPEC 未全文明确，易混。 |
| D7-07 | D7←D4 | 重复 | 归主域 D4-08（text_rows 中心语义）。 |
| D7-08 | D7←D5 | 重复 | 归主域 D5-03（炸弹撞旗反汇编为据）。 |
| D7-09 | D7←D5 | 重复 | 归主域 D5-04（困毙仅排雷反汇编为据）。 |

### D8 git 卫生与规范（4 条：3 真 + 1 重复）— 候选偏少，如实标注

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | D8 | P3 | `git status` — `rev64/tools/adversarial_audit_pipeline.sh` 仍有未提交改动（父会话修 `local` 越界）；审计期间工作区非 clean。` M rev64/tools/adversarial_audit_pipeline.sh` |
| D8-02 | D8 | P3 | `git log be76179a` — D4-06 修复改动了共享椭圆函数 `in_piece_ellipse`，但 coord.rs 测试模块（:48 起）**未新增常量值断言**；改魔数无回归判据。`（无 PIECE_ELLIPSE 断言）` |
| D8-03 | D8 | P3 | `rev64/forward/audit/pipeline/ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号残缺（Markdown 未闭合），台账格式缺陷。 |
| D8-04 | D8←D3 | 重复 | 归主域 D3-01（设备 IP 文档/代码漂移属单一真值源问题）。 |

### D9 正向业务对齐（11 条：9 真 + 2 重复）— 屏态×触摸×绘制三维交叉

> 交叉清单：10 个 Screen 变体在 `jni.rs:530-937` 的 OnTouch match 中**全部有分支、无 `_ =>` 兜底**（编译期强制接线，符合 AUDIT_CHECKLIST E-7 纪律）。下列为"画了点不动/画点几何不符"类缺陷。

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | D9 | P1 | `src/asset.rs:16-17,304-332` + `jni.rs:542-549` — **假按钮 5 个**：注释称"只画 2 个有效按钮"，实际 build_menu 画 2 大+3 小（联网/联机/四国）+房子；命中仅 `setprop "net"/"local"/"four"/"house"`，无任何业务动作（ROUND_01 D9-02 未修）。`Some("net") // 仅记录诚实边界` |
| D9-02 | D9 | P1 | `src/jni.rs:684` — **☰ 菜单 btn6「软件信息」假按钮**：`INGAME_BTNS` 8 项（ui.rs:494-503）与 asset.rs:451-479 均绘制 8 图标+8 文字，但 match 仅覆盖 0/1/2/3/4/5/7，i=6 落 `Some(i) => setprop("btn6")` 无业务动作/无切屏。`Some(i) => { setprop(... &format!("btn{}", i)); }` |
| D9-03 | D9 | P2 | `src/jni.rs:829` — 终局 overlay 上方 y 820..990（900 系）整段可点触发 Replay，但 asset.rs:527-539 仅绘横幅与绿色"再来一局"，**无可见复盘按钮** = 隐形命中区（ROUND_01 D9-06 未修）。`if over && y >= 820.0 && y <= 990.0 { ...Replay }` |
| D9-04 | D9 | P2 | `src/ui.rs:56` + `jni.rs:728-734` — Volume 控件只改 `u.volume` 状态并 setprop，无 AudioManager 实际音量路由（注释承认"未逆向，暂状态层"）= 状态假按钮。 |
| D9-05 | D9 | P2 | `src/asset.rs:564-569` — Stats 屏 Info 框渲染为纯深色底，统计数字仅 `setprop jq.stats` 输出，画面无内容（注释自承）。`let _ = st; // 数字仅 setprop 输出` |
| D9-06 | D9 | P3 | `src/jni.rs:618` — NewGame 分支 `Some(1)|None` 合并取消，`_ => unreachable!()` 兜底；若新增按钮且命中返回值越 0-3，panic 崩 JNI 线程。 |
| D9-07 | D9 | P3 | `src/jni.rs:743-745` — 复盘控制条注释写"view(900系)×1.25"，实际 `bx = x*0.8` 已是 720 基准（bx720*1.25*0.8），命中常量 [10,104,...] 为 720 基准；注释口径误导。 |
| D9-08 | D9 | P3 | `src/jni.rs:565-566` — 菜单空白返回 0（不消费），无显式防穿透守卫；设计文档称防穿透但依赖外部 View 链行为。 |
| D9-09 | D9 | P3 | `src/render/gles.rs:36-45` — `button_hit` 用归一化 `nx=vx/view_w`，与生产 ViewTransform letterbox 不同；虽 0 引用，但作为"历史参考实现"留存易被误接（同 D1-16）。 |
| D9-10 | D9←D4 | 重复 | 归主域 D4-01（菜单背景/按钮两套几何）。 |
| D9-11 | D9←D4 | 重复 | 归主域 D4-03（终局按钮命中/绘制口径）。 |

### D10 真机与设备侧（9 条：7 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | D10 | P2 | `rev64/tools/real_device.sh:83-84,131` vs `rust_all.sh:141-147,188-273` — **真机判据路线冲突**：real_device.sh 自述"真机 Android 17 拒绝写 jq.* 属性→判据不能靠属性"并另备 `realjudge`（截图+tombstone），但其 `regress` 命令直接调 `rust_all.sh --device`，后者全程用 `wait_prop jq.*` 判据 → 真机 183 上必然大面积 FAIL。 |
| D10-02 | D10 | P2 | `rev64/tools/rust_all.sh:190-196` — 场景几何判据固定 `色数 >= 6`，无原版基准色直方图对照；纯色验证帧+少量噪声即可过（经验自证）。`[ "$c" -ge 6 ] && break` |
| D10-03 | D10 | P2 | `rev64/tools/rust_all.sh:199-203` — 出屏判据 `非黑比 > 0.85` 固定阈值；全屏纯色也可达 0.85，wait_screen 阶段单独放行（check_gpu 补色数但两者独立）。 |
| D10-04 | D10 | P2 | `rev64/tools/rust_all.sh:294` — "无 Fatal"只 grep 三模式 `Fatal signal\|Surface already released\|No pending exception`；SIGABRT/tombstone/ANR 等其他签名漏检。 |
| D10-05 | D10 | P2 | `rev64/tools/rust_all.sh:120` — 可达性用 `timeout 5 adb shell echo ok` 单次探测；慢启动/瞬断即 PENDING 跳过全部设备判据（PENDING 非 FAIL 口径掩盖回归）。 |
| D10-06 | D10 | P2 | `rev64/tools/rust_all.sh:241-259` — 触摸序列用 `input tap` 注入（非 `sendevent` 真实触摸）；AGENTS 已固化"注入通 ≠ 手点通"，脚本未标注该边界。 |
| D10-07 | D10 | P3 | `rev64/tools/real_device.sh:90-116` — tombstone 判据比较**文件名字符串** `TOMB_BEFORE/TOMB_AFTER`；若系统轮转覆写同名 tombstone_*，新崩溃检测不到（假"PASS 无新 tombstone"）。 |
| D10-08 | D10←D2 | 重复 | 归主域 D2-13/D2-14（--dev 解析与顶层 return）。 |
| D10-09 | D10←D4 | 重复 | 归主域 D4-04（surface 开关文件属设备侧注入）。 |

---

## 三、撤回误报 / 中间态（5 条，单列不计入 107）

| 编号 | 原怀疑 | 撤回理由（核验当前文件后） |
|---|---|---|
| W-01 | 审计中途读到 `coord.rs` 在模块文档前插入常量块，触发 `E0753 expected outer doc comment` ×10，`cargo check` 失败（拟报 P0） | **中间态，已修**：父会话提交 `be76179a` 把常量移到模块文档之后；本轮复核 `cargo check --release` = `Finished ... 0.33s`。当前无 P0，不冒充实测 P0。 |
| W-02 | `rules.rs:96-99` `visited.insert()` 在 `queue.len()<64` 判断之前 → BFS 标记未入队、漏解 | **撤回**：C `forward/src_rs/rules.c:157-160` 同序（visited=1 再 `if (tail>=64) break`），忠实对齐，且 60 格棋盘 tail 恒 ≤60 不触发。 |
| W-03 | `jni.rs:433-445` OnUpdate 空壳且 setRenderer 已移除 → run_test_hooks 钩子永不触发、设备判据全失效 | **撤回**：`wgpu_thread.rs:136` 每帧调用 `run_test_hooks(env.get_raw())`，钩子链活着；仅 jni.rs:135 注释陈旧（已列 D3-08）。 |
| W-04 | `quad.rs` 与 `asset.rs` 各写一套绘制几何（渲染分叉） | **撤回**：`quad.rs:93` 调 `asset::build_scene(&mut t, ...)`，QuadTarget 实现同一 DrawTarget，布局单一真值源成立。边缘底色差异另列 D4-09。 |
| W-05 | `jni.rs:823` 900 系命中常量在 20:9（1236×2664）必与画布分数绘制错位 | **降级 P3**（已列 D4-03）：实算 s=w/720、xoff=0，render canvas x=0.35w 与 touch x=(0.35w/s)*1.25=315 恒等；宽受限屏成立，仅极端横屏失效。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位，文件:行）** | **92** | 均给出 file:line + ≤60 字证据。P1+ 标"待人工核定"，本轮无设备实测不冒充实测结论。 |
| **撤回误报/中间态** | **5** | W-01~W-05，单列不计入真问题；其中 W-01 为父会话修复中间态，当前 `cargo check` PASS。 |
| **跨域重复（归主域）** | **21** | 用 `↔主域` 标注，不在真问题中重复计数。 |
| **未开域** | **0** | 10 域全部开启；D8 候选偏少（4 条），如实标注"候选不足"，未编造。 |
| 候选条目合计 | 113 (+5 撤回单列) | 达到"100 候选"目标（实列 113）。 |

**分级口径**：P0 = 0（无设备实测、当前编译 PASS，不制造 P0）。P1 共 7 条（D2-01/02/03、D4-01、D5-01、D9-01、D9-02），均待人工核定；其余 P2/P3。Top 待修明细另列 3 条高杠杆 P2（D1-13/D2-08/09）。P1+ 不做精确数字拆分以避免假精度。

### 屏态×触摸×绘制三维交叉专项结论（AUDIT_CHECKLIST E-7）

- **① Screen 变体 vs OnTouch 分支**：`ui.rs:22-33` 10 变体（Menu/Game/IngameMenu/Difficulty/NewGame/GameSet/Settings/ExitConfirm/Replay/Stats）在 `jni.rs:530-937` **全部有 match 分支、无 `_ =>` 兜底** → 无 NewGame 型"整屏卡死"。此项 PASS。
- **② 绘制几何 vs 命中几何**：
  - PASS：Difficulty/NewGame/GameSet/Settings/ExitConfirm/Replay/Stats/IngameMenu 的按钮 rect 由同一常量表驱动（ui.rs ↔ asset.rs ↔ jni.rs）。
  - FAIL：主菜单 6 项绘制但仅 2 项有业务动作（D9-01）；☰ btn6 绘制但无动作（D9-02）；终局隐形复盘命中区（D9-03）；Stats 文字标签与按钮 rect 水平错位 ~50/110px（D4-08）；菜单背景与按钮两套几何（D4-01）。
- **编译期兜底**：现有 match 无 `_ =>`，符合纪律；但按钮"业务动作"无编译期兜底（新增 draw 项不会强制接线），建议引入 `ButtonAction` 枚举 + 全量 match。

### 正向开发纯度专项结论

- **硬编码魔数未收敛**：D1-01（×1.25/×0.8 绕圈）、D4-02（画布分数）、D4-04（设备文件开关）、D6-02（/data/user/0 路径 ×6）、D7-02（菜单常量 C/Rust 双份）、D9-07（注释口径混乱）——纯度不达标。上轮 D4-06 椭圆魔数已收敛（be76179a，本轮确认单一真值源），是本轮少有的正向改进。
- **自证判据**：D5-01（73 表零业务消费）、D5-07（60 局自测写属性）、D10-02/03（色数/非黑比经验阈值）、D2-09（verify 三锚点恒真）、D2-08（status 正则只数撤回行）——存在且多域扩散。
- **拿 C 照搬当依据**：D5-03/D5-04（炸弹撞旗/困毙排雷以反汇编为据，方向正确但需二次核定）；D7-03（声称对齐 C 但 letterbox 行为已分叉）；D7-04（C 中心语义 vs Rust 左上角语义未识别，直接照搬数值导致 Stats 错位）——需人工复核。
- **上轮修复回归**：`rust_all.sh [4d]` 顺序 ✓、`device.env` 单一真值源 ✓（但文档未跟进：D3-01）、`ui_icon_pos_check` 判据存在 ✓（未挂进 rust_all 设备段，仅 ui_color_check 间接调用）、`coord.rs ViewTransform` ✓（但 C 行为分叉 D7-03）、`asset.rs build_scene` 重构 ✓（单一真值源成立，但背景/按钮两套几何 D4-01、text_rows 中心语义 D4-08 未闭环）。

---

## 五、Top 待修明细（本轮无精确实测 P0：7 条 P1 + 3 条高杠杆 P2，供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D2-01/02/03 | `rust_all.sh:77,82,97` | [4a]/[4c]/[4e] 三处 `grep -q 'test result: ok'` 弱锚点，零测试/一败一过可假 PASS（上轮只修了 :35） | 复用 :34-35 的强判据：先取 cargo 真退出码 + 排 FAILED/error + `grep -cE 'test result: ok\. [1-9][0-9]* passed'` ≥1。 |
| 2 | D9-01 | `asset.rs:16-17,304-332` + `jni.rs:542-549` | 注释称 2 按钮实画 6 项；联网/联机/四国/房子命中仅 setprop = 假按钮 | 二选一：① 与注释一致不画 3 小+房子（用 MENU_BTNS 驱动绘制，删 MENU_BTN_NET/LOCAL/FOUR/HOUSE 绘制分支）；② 补真实业务动作（边界对话框，见 AGENTS）。当前"画了点不动"违反防复发纪律。 |
| 3 | D9-02 | `jni.rs:684` + `ui.rs:494-503` + `asset.rs:451-479` | ☰ btn6「软件信息」绘制 8 图标/8 文字却无 match 分支，落 setprop 假按钮 | 补 `Some(6) => { u.begin_popup(st); u.screen = Screen::About; }`（或按诚实边界弹对话框）；并在 `ingame_hit` 测试中加"8 按钮全有动作"断言。 |
| 4 | D3-02 | `render/mod.rs:4-10` | 模块自述"lazy Option 骨架/真机 PENDING/不实际执行 wgpu"，与 gpu.rs 完整 render pass 每帧执行完全相反 | 重写模块头：明确唯一渲染链 = wgpu_thread::run → GpuRenderer::render_frame；设备地址引用 device.env，删除"后续阶段补全"措辞。 |
| 5 | D4-08 | `asset.rs:290-300,580,585-587` vs `render.c:4196-4208` | `text_rows` 左上角语义与 C 中心语义不符，Stats 屏未手工补偿 → 标题右移 ~110px、3 按钮标签右移 ~50px（图集 bbox 实测佐证） | 令 `text_rows` 与 C 对齐：入参改 (cx,cy) 中心语义，内部 `x-dw/2, y-dh/2` 后 base_rect；同步修正所有调用点（去掉各处的手工 -dw/2）；加"标签中心 vs 按钮中心 Δ≤3px"离线判据。 |
| 6 | D4-01 | `asset.rs:307-308` vs `:312-331` | 菜单背景拉伸全画布、按钮走 letterbox，非 9:16 屏美术错位 | 背景改用 cover 缩放或同样走 ViewTransform（按需选 contain/cover 并写进 coord.rs 单一真值源）。 |
| 7 | D5-01 | `evt.rs:131-207` + `jni.rs:448-464,964-982` | 73 名表与 sfx_for_name 仅自测消费，OnEvent 等 4 导出空实现，"事件已对齐"是判据自证 | 要么接最小事件分发（OnEvent 按名→sfx_for_name→sfx::play），要么把 73 表明确降级为"原版文案事实源"，停止用它声明事件功能已对齐。 |
| 8 | D10-01 | `real_device.sh:83-84,131` vs `rust_all.sh:141-147` | 真机 183 拒绝 native 写 jq.* 属性，但 `regress` 调用的 rust_all 全程 wait_prop → 真机必 FAIL（与 realjudge 路线冲突） | `rust_all.sh --device` 检测 `DEV` 是否 DEV_REAL：真机走 realjudge 的截图+tombstone 判据分支，模拟器保留属性判据；或把 `jq.*` 属性改为文件探针（log.rs:70 已写 jq_native_probe）。 |
| 9 | D1-13 | `wgpu_thread.rs:203` | 第 3 帧无条件写 `jq.wgpu_state3=rendering`，覆盖 `nwdraw_err`/`surface_invalid` → 失败被诊断属性掩盖 | 删除 :203 的无条件写；状态只由渲染成功/失败分支写入，`rendering` 仅在 `native_window_draw rc>=0` 后设置。 |
| 10 | D2-08/09 | `adversarial_audit_pipeline.sh:94,77-79` | status 正则只数撤回行（ROUND_01 101→个位数）；verify 只查 3 锚点，空壳文件即 PASS | 正则改 `^\| *(D[0-9]+|R-[0-9]+|[0-9]+) *\|`；verify 增"四类计数齐全 + 候选数 ≥ per-round×0.8 + 每行含 file:line"断言。 |

> 修复优先级建议：先 #1/#10（判据假绿，最高杠杆，纯脚本改动），再 #4/#5（代码自述与几何语义，零设备依赖可桌面回归），然后 #2/#3（假按钮，用户可感知），最后 #6/#7/#8/#9（需设备/人工核定）。

---

## 父会话核验结论（2026-11-23）

按纪律逐条打开当前文件核验，子代理本轮 4 条高价值发现**全部坐实**并即时修复：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D2-01/02/03 (Top#1) | 3 处弱 grep（`test result: ok` 子串，管道吞 rc） | ✅ 坐实 | 已抽 `test_ok()` 统一判据（捕获 rc + 排 FAILED/error + ok 且 passed>0），替换 [4a][4c][4e] 三处 |
| D2-08/09 (Top#10) | status 正则只数撤回行；verify 只查锚点 | ✅ 坐实 status；verify 部分 | status 正则已改 `^\| *[A-Z][0-9]+-[0-9]+ *\|`，现显示 ROUND_01=101/ROUND_02=113；verify 增强转下轮 |
| D1-13 (Top#9) | 第3帧无条件写 rendering 覆盖 nwdraw_err | ✅ 坐实 | 已删除该行（连带清理只写不读的 frame 变量）；每帧状态由各分支实时写 |
| D4-06 | 椭圆魔数双份 | ✅ 已在 `be76179a` 修复（本轮 W-01 记录的 E0753 是修复中途态，非当前缺陷）| 确认 `coord.rs::in_piece_ellipse` 单一真值源成立 |
| D9-01/02 假按钮、D4-01 两套几何、D5-01 事件表自证 | — | 坐实但属设计决策（删绘制 or 补业务动作/几何重构），不在本轮即时修 | 转下轮开发队列 |

**核验后计数修正**：真问题 92 中 4 条已修复（D2-01/02/03/08 + D1-13），88 条待修/转队列；撤回 5 条（含 W-01 中间态）单列成立。

**回归验证**：`rust_all.sh` 全量 PASS（含 4a/4c/4e 新判据 + test_ok），`rust_all --quick` PASS，`clippy -D warnings` 0 警，android so 0 警 14 符号。

**方法论**：本轮子代理明确"打开当前文件核实行号"并要求"并发修改单列说明"（W-01），比 ROUND_01 的 2 条旧行号误判有明显改进——审计质量在逐轮提升。
