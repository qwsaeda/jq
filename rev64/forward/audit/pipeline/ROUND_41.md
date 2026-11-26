# 对抗审计台账 ROUND 41

> 生成：2026-11-25 ｜ 任务书：`BRIEF_41.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：无源码改动；`?? pipeline/ROUND_ANGLES.md` / `?? .../SUBAGENT_INSTRUCTIONS.md` / 他代理 `ROUND_32/34/43/47.md`（本轮只写本文件）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**渲染管线（清屏 / blend / 批处理 / surface / 尺寸 / swap）**
> 去重范围：`ROUND_01..24` + 现存的 `ROUND_32/34/43/47.md` + `FIX_QUEUE.md`；重复项如实标「跨域重复」，不冒充新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 渲染线程资源/无界等待/初始化尺寸 | 4 | 2 | 4 |
| D2 工具链门禁 | CPU-only 出图门禁/状态属性/对比树 | 4 | 1 | 5 |
| D3 文档一致性 | WGPU_RENDER_DESIGN/INDEX/注释漂移 | 8 | 1 | 1 |
| D4 渲染 GL | 清屏/blend/采样/批处理/surface/尺寸/swap | 8 | 3 | 7 |
| D5 事件规则 | 反馈动画时钟/规则真值残留 | 1 | 2 | 7 |
| D6 交付物包管理 | 硬编码路径/哈希基准/资源注入 | 1 | 1 | 8 |
| D7 翻译忠实度 | 注释 vs 恒等函数/双份几何 | 3 | 1 | 6 |
| D8 git 卫生 | 钩子/未跟踪文件/轮次断档 | 0 | 1 | 7 |
| D9 正向业务对齐 | 弹窗遮罩口径/命中反馈 | 1 | 1 | 6 |
| D10 真机与设备侧 | 设备侧文件开关/硬编码包名路径 | 2 | 0 | 4 |
| **合计** | | **32** | **13** | **55** |

分级：**P0 = 0**（本轮静态审计，无精确实测数据丢失/崩溃）／**P1 = 1**／**P2 = 12**／**P3 = 19**。
未开域：**0**（10 域全开；D8 静态只读只找到重复项与 1 条撤回，如实记少，不凑真问题）。

---

## D1 代码质量（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `render/gpu.rs:494-499` — readback 映射用无超时 `device.poll(Wait{timeout:None})`；设备 lost/驱动卡住时渲染线程永久阻塞，`wgpu_thread::stop()` 2s 超时分离线程后退出流程失去收口 — `.poll(wgpu::PollType::Wait { submission_index: None, timeout: None })` | P2 | 真问题 |
| D1-02 | `log.rs:37` — `ANativeWindow_setBuffersGeometry` 返回码直接丢弃；改 geometry 失败仍继续 lock/直写，buffer 尺寸与 w/h 不一致时无诊断，只表现为黑边/残影 — `ANativeWindow_setBuffersGeometry(window, w, h, WINDOW_FORMAT_RGBA_8888);` | P3 | 真问题 |
| D1-03 | `wgpu_thread.rs:90-93` — 子线程等父线程 COMMIT 用 100 万次 `yield_now()` 自旋，无时间上限；父线程异常路径会留下不可控的 CPU 空转 — `for _ in 0..1_000_000 { if COMMIT... break; }` | P3 | 真问题 |
| D1-04 | `render/gpu.rs:263-267,378-386` — 顶点缓冲初始仅 4096B，而一帧游戏场景约 60 棋子 ×6 顶点 ×32B≈11.5KB；首帧必然触发重建分配，初始容量与场景规模脱节 — `label: Some("junqi-vbuf-init"), size: 4096` | P3 | 真问题 |
| D1-05 | `render/gpu.rs:387-389` — 疑 `from_raw_parts` 读带 padding 的 Vertex 是 UB — 撤回：`#[repr(C)]` 8 个 f32 无 padding，`size_of::<Vertex>()=32`，字节数按 size_of 计算，安全 | — | 撤回误报 |
| D1-06 | `wgpu_thread.rs:121-124` — 疑 `attach_current_thread()` 从不 detach 泄漏 JVM 线程 — 撤回：jni 0.21 返回 `AttachGuard`，其 Drop 自动 detach；ROUND_24 D4-02 的措辞为静态误读，本轮不计新真问题 | — | 撤回误报 |
| D1-07 | `render/mod.rs:1` — `#![allow(dead_code)]` 吞掉整个 render 模块死代码告警，归 ROUND_06 D1-10 主域 — `#![allow(dead_code)]` | — | 跨域重复 |
| D1-08 | `canvas.rs:10` — `draw_rgba_to_surface` 零调用点整模块死代码，归 ROUND_01 D1-02 主域 — `pub fn draw_rgba_to_surface(` | — | 跨域重复 |
| D1-09 | `gles.rs:10` — `gles20_clear`/`gles20_viewport` 零调用点，归 ROUND_01 D1-03 主域 — `pub fn gles20_clear(env: &mut JNIEnv, ...)` | — | 跨域重复 |
| D1-10 | `render/gpu.rs:269-270` — surface 模式存 window 裸指针但无 `impl Drop` 释放，归 ROUND_02 D4-06 主域 — `window: if SURFACE_MODE.load(...) { Some(win) }` | — | 跨域重复 |

## D2 工具链门禁（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `examples/render_ui.rs:20` — 离线 UI 出图门禁只调 CPU `compose_board_rgba`；GPU quad 批次 / UV / blend / surface 路径零像素基线，GPU 专属缺陷（采样、透明、present）门禁全测不到 — `let rgba = compose_board_rgba(900, 1600, Some(&st), screen, None);` | P2 | 真问题 |
| D2-02 | `rust_all.sh:224` — 出屏判据只认 `jq.wgpu_state3=rendering`，但 surface 模式成功时 `wgpu_thread.rs:264` 写的是 `surface_presented` → 合法 surface 出屏必判 FAIL（与 D4-01 同链，门禁侧计数） — `wait_prop jq.wgpu_state3 rendering` | P2 | 真问题 |
| D2-03 | `ui_static_cmp.py:14-16` — 「静态 UI 对比」读 C 参考树 `src_rs/ui_menu.c` / `render.c`，不读生产 Rust `ui.rs` / `asset.rs`；验的是参考实现而非交付代码 — `UI_MENU_C = "rev64/forward/src_rs/ui_menu.c"` | P3 | 真问题 |
| D2-04 | `ui_offline_check.py:18-34` — 仅 5 个固定色域判据，棋盘/棋子文字/终局横幅/复盘控制条无覆盖；这些区域纹理全丢但 5 区正常仍 PASS — `CHECKS = [ ("menu", ...), ... ]` 仅 5 项 | P3 | 真问题 |
| D2-05 | `ui_offline_check.py:40-44` — 疑 `cargo run` 失败被吞导致旧图假绿 — 撤回：:42-44 显式检查 `r.returncode != 0` 并 FAIL，判据成立 | — | 撤回误报 |
| D2-06 | `rust_all.sh:188` — 清 `jq.gpu_state NONE` 后 wait render_ok，SELinux 锁死写属性时旧值假绿，归 ROUND_03/04 D10-01 主域 — `setprop jq.gpu_state NONE; rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复 |
| D2-07 | `rust_all.sh:219-221` — check_gpu 以 `jq.gpu_state` 属性为主判据（真机拒写则失效），归 ROUND_04 D10-01 主域 — `wait_prop jq.gpu_state render_ok` | — | 跨域重复 |
| D2-08 | `rust_all.sh:254-260` — render_size 与 wm size 比对只读属性一次，归 ROUND_03 D10 主域 — `RSIZE=$(... getprop jq.render_size ...)` | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:32` — 触摸坐标 `tap 98 1470` 为 900×1600 特化，归 ROUND_24 D10-04 主域 — `tap 98 1470` | — | 跨域重复 |
| D2-10 | `game_dev_pipeline.sh:146-157` — G6 只验任务书生成不验 ROUND 台账，归 ROUND_24 D2-07 主域 — `任务书生成成功只证明"任务书就绪"` | — | 跨域重复 |

## D3 文档一致性（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `WGPU_RENDER_DESIGN.md:12` — 记「gles 首选 + vulkan 兜底」，生产 `gpu.rs:60,128` 全部硬编码 `Backends::GL`，无 vulkan 兜底分支 — `后端 | **gles 首选 + vulkan 兜底**` | P2 | 真问题 |
| D3-02 | `WGPU_RENDER_DESIGN.md:31` — 记 `OnGraphCreate → wgpu::instance → adapter/Device`，实际 `jni.rs:1498-1500` 是 no-op，初始化在渲染线程 `wgpu_thread.rs:185` — `OnGraphCreate → wgpu::instance → adapter/Device` | P2 | 真问题 |
| D3-03 | `WGPU_RENDER_DESIGN.md:33` — 记「OnUpdate（GLThread onDrawFrame）→渲染帧」，实际是独立 native 线程循环 `wgpu_thread.rs:210` + 帧末 sleep 400ms — `OnUpdate（GLThread onDrawFrame）→ 渲染帧` | P2 | 真问题 |
| D3-04 | `WGPU_RENDER_DESIGN.md:127` — 记默认出屏链路为「offscreen GPU render + readback + Canvas」，实际 `wgpu_thread.rs:277` 走 `native_window_draw` 直写 ANativeWindow，canvas.rs 是死代码 — `默认保持 offscreen GPU render + readback + Canvas` | P2 | 真问题 |
| D3-05 | `WGPU_RENDER_DESIGN.md:99-108` §8 仍列 3 项待办（含已不存在的 `src/render.rs`），与同文件 §9:113-121「三项已闭环」自相矛盾 — `src/render.rs build_pipeline/render` | P3 | 真问题 |
| D3-06 | `INDEX_FORWARD.md:59` — UI/像素判据清单列 `render_pixel_check.py`，实查 `rev64/tools/` 无此文件（只有 `render_map.py`） — `render_pixel_check.py` | P3 | 真问题 |
| D3-07 | `jni.rs:131` — 注释称 OnGraphChange「真机应回调」，与 `wgpu_thread.rs:219-220`「真机实证未回调（jq.graph_size=NONE，smali 链断裂）」直接矛盾 — `默认 900×1600 仅作 OnGraphChange 未回调时兜底（真机应回调）` | P3 | 真问题 |
| D3-08 | `lib.rs:11-12` — 模块头仍称「渲染(wgpu)/JNI 壳后续阶段再接」，而 :21-25 已全部接入并生产出屏 — `渲染(wgpu)/JNI 壳 后续阶段再接。` | P3 | 真问题 |
| D3-09 | `WGPU_RENDER_DESIGN.md:39` — 疑缺 `surface.present()` 调用 — 撤回：`gpu.rs:487-492` wgpu 30 以 `drop(surface_tex)` 隐式 present 并写 `presented`，不是缺失 | — | 撤回误报 |
| D3-10 | `WGPU_RENDER_DESIGN.md:4` — 「设备 PENDING」与 MANIFEST:26 达成态漂移，归 ROUND_32 D4-01 / D10-04 主域 — `当前 No route to host = PENDING` | — | 跨域重复 |

## D4 渲染 GL（8 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `render/gpu.rs:102-103,160-177` + `wgpu_thread.rs:200,262` — `SURFACE_MODE` 只在 surface 创建成功时 `store(true)`，**全程无 `store(false)`**；Activity 重建再次 init 时若 surface 创建失败回落 offscreen，旧 true 仍使渲染线程跳过 native_window_draw → 画面停帧/全黑而 `jq.wgpu_state3=surface_presented` 假绿 — `SURFACE_MODE.store(true, ...)` 无复位点 | **P1** | 真问题 |
| D4-02 | `wgpu_thread.rs:236-244,262-265` — surface 模式下 GPU 帧失败（`render_scene=None` 已 CPU 合成非空 rgba）后仅写 `surface_presented`，CPU 兜底像素被丢弃、任何帧都无更新；`jq.gpu_state=cpu_fallback` 与「已显示」状态脱节 — `if surface_mode() { setprop("surface_presented") }` 无 else 绘制 | P2 | 真问题 |
| D4-03 | `log.rs:45-58` — `native_window_draw` 只遍历 `min(bw,w)×min(bh,h)`，且 `si+3>=rgba.len(){continue}` 直接跳过写像素；buffer 大于源尺寸或源 RGBA 短一像素时该区域保留上帧内容，无整屏清屏 → 残影/黑边；swap 后视觉帧非完整帧 — `if si + 3 >= rgba.len() { continue; }` | P2 | 真问题 |
| D4-04 | `asset.rs:323-337` vs `render/gpu.rs:184-192,519-524` — 同一 `build_scene` 两路采样口径不同：CPU 最近邻 `sxp=sx0+dx*sw/dw`，GPU sampler mag/min `Linear` + 半 texel UV；文字/按钮缩放后 CPU 与 GPU 像素不一致，而离线门禁（D2-01）只验 CPU — `mag_filter: wgpu::FilterMode::Linear` | P2 | 真问题 |
| D4-05 | `asset.rs:933-936` — 终局横幅用画布分数 `(w*0.20, h*0.42)` 定位，其余 UI 全走 `ViewTransform` letterbox；20:9（1236×2664）yoff≈228px 时横幅相对棋盘/按钮上移约 300px，破坏「画点=触点」单一真值 — `t.fill((w as f32*0.20) as usize, (h as f32*0.42) as usize, ...)` | P3 | 真问题 |
| D4-06 | `render/gpu.rs:277-292` — 纹理预热逐张 `if let Some(...)`，某张解码失败只被静默跳过；仅 `bind_groups.is_empty()` 判全空，单张缺失时场景少图但仍写 `jq.gpu_state=textures_ok/render_ok`，属「部分退化假绿」 — `if r.bind_groups.is_empty() { return None; }` | P2 | 真问题 |
| D4-07 | `render/gpu.rs:184-192,353-357` — sampler 设 `mipmap_filter: Linear`，但所有纹理 `mip_level_count: 1` 且不生成 mipmap；过滤档位与资源实际层级不匹配，只是无效配置却暗示有 mip 链 — `mipmap_filter: wgpu::MipmapFilterMode::Linear` / `mip_level_count: 1` | P3 | 真问题 |
| D4-08 | `wgpu_thread.rs:184-188` + `jni.rs:136-137` — GPU init 用 `render_size()` 默认 900×1600 建 surface/offscreen，而首帧 `surfaceFrame` 真值可能是 1236×2664；offscreen 纹理必重建一次，默认尺寸是无效预热（非错值，属口径浪费） — `let (iw, ih) = crate::jni::render_size();` | P3 | 真问题 |
| D4-09 | `render/gpu.rs:441-453` — 疑 quad 批处理 slice 偏移 off-by-one — 撤回：`vs=start*6`/`vc=count*6`，每 quad 固定 6 顶点且顺序与 vbuf 一致，`slice(off..off+len)` 精确对齐 | — | 撤回误报 |
| D4-10 | `wgpu_thread.rs:251` — 疑 `with_local_frame(16, ...)` 容量 16 会在多 JNI 引用帧溢出 — 撤回：JNI `PushLocalFrame` 容量是初始容量、按需增长，非硬上限 | — | 撤回误报 |
| D4-11 | `log.rs:56` — 疑强制 `rgba[si+3]`→255 破坏 GPU alpha 混合 — 撤回：清屏 alpha=1 且 ALPHA_BLENDING 下 dst.a 恒 1，readback alpha 恒 255，强制写不改变结果 | — | 撤回误报 |
| D4-12 | `wgpu_thread.rs:209,222-229` — `cached_size` 首帧后永不刷新，旋屏/重建仍用旧 rw/rh，归 ROUND_02 D1-17 主域（ROUND_01–24 连续记录） — `let (rw,rh) = if let Some(s)=cached_size {s} else {...}` | — | 跨域重复 |
| D4-13 | `render/quad.rs:64` — `alpha=1-num/den` 未 clamp，num>den 得负 alpha，归 ROUND_01 D1-07 主域 — `let alpha = 1.0 - (num as f32 / den.max(1) as f32);` | — | 跨域重复 |
| D4-14 | `render/gpu.rs:375` — `quads.is_empty()` 直接 None → CPU 兜底，合法空场景误判为 GPU 失败，归 ROUND_24 D4-06 主域 — `if quads.is_empty() { return None; }` | — | 跨域重复 |
| D4-15 | `render/gpu.rs:520` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃，归 ROUND_03 D4-05 主域 — `let (tw, th) = *self.tex_sizes.get(&q.tex)?;` | — | 跨域重复 |
| D4-16 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps），归 ROUND_24 D4-07 主域 — `std::thread::sleep(Duration::from_millis(400));` | — | 跨域重复 |
| D4-17 | `render/gpu.rs:269-270` — surface window 无 `impl Drop` 释放，归 ROUND_02 D4-06 主域（D1-10 同项） — `Some(win)` 无析构 | — | 跨域重复 |
| D4-18 | `asset.rs:170` — `WINDOW_MS=320` 与 `jni.rs:159` 注释「动画窗口 260ms」口径漂移，归 ROUND_24 D4-05 主域 — `const WINDOW_MS: u64 = 320;` | — | 跨域重复 |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `asset.rs:162-173` — 反馈动画时钟用墙钟 `SystemTime::now()`，设备校时/ntp 回跳时 `saturating_sub` 得到巨大 dt → `dt>=WINDOW_MS` 立刻返回 None，吃子/翻棋高亮整窗口不可见（条件性） — `let dt = now.saturating_sub(t); if dt >= WINDOW_MS { return None; }` | P3 | 真问题 |
| D5-02 | `jni.rs:222-228` — 疑 `record_move_fx` 在 `Ev::Dead` 误判同归 — 撤回：ROUND_24 D5-R1 host 实证 `from_empty=true / to_empty=false`，目标格非空，不触发 mutual_from | — | 撤回误报 |
| D5-03 | `rules.rs:245,732` — 疑大本营第二道门仍透视隐藏 rank — 撤回：ROUND_24 已修，:732 注释明确未翻暗子跳门且有 `base_gate_does_not_peek_hidden_rank` 回归 | — | 撤回误报 |
| D5-04 | `jni.rs:190-191` — `ai_force_due` 把 due 设为 now，与 320ms 动画窗口冲突，归 ROUND_24 D5-05 主域（HEAD `db145cfc` 已核为既定催办设计取舍） — `G_AI_DUE_MS.store(fx_now_ms(), ...)` | — | 跨域重复 |
| D5-05 | `jni.rs:1479-1480` — AI 回合连点只保留最后 cell，归 ROUND_24 D5-04 主域 — `u.set_pending(Some(cell)); ai_force_due();` | — | 跨域重复 |
| D5-06 | `jni.rs:884` — 第二步先 `take_selected()`，失败则选中丢失，归 ROUND_24 D5-07 主域 — `u.take_selected()` | — | 跨域重复 |
| D5-07 | `gametest.rs:75-106` — 60 局和棋判据恒真，归 ROUND_24 D5-03 主域（HEAD 已记三分支单测覆盖，转队列） — `assert_eq!(total, 60, ...)` | — | 跨域重复 |
| D5-08 | `jni.rs:248-287` — `inv_check` 跨调用 static 快照已在 ROUND_24 结构级修为动作内局部快照，归 D2-N1 主域 — `fn inv_check(before: &State, after: &State, ...)` | — | 跨域重复 |
| D5-09 | `save.rs:4` — 模块头「重建强制全 revealed=1」与实现相反，归 ROUND_24 D3-04 主域 — `重建强制全 revealed=1` | — | 跨域重复 |
| D5-10 | `ui.rs:252-256,267` — `reset_for_new_game()` 已统一清 undo/selected/pending，ROUND_24 D1-02 已修 — `self.reset_for_new_game();` | — | 跨域重复 |

## D6 交付物包管理（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `examples/render_ui.rs:14` + `ui_offline_check.py:15` — 离线出图/校验共用硬编码 `/tmp/opencode/ui_offline`；并行会话或换机时门禁读到别的会话遗留 PNG 即假绿，且无输出目录新鲜度校验 — `let out = "/tmp/opencode/ui_offline";` | P3 | 真问题 |
| D6-02 | `INDEX_FORWARD.md:65` / `MANIFEST.md:22` APK md5 漂移 — 撤回：ROUND_32 D3-10 已实算两处一致（`81808a84…`，so `54c55747…`） | — | 撤回误报 |
| D6-03 | `dist/MANIFEST.md:17` — 「64 位 so」仍指 C 参考树 `src_rs/dist/libjunqi_rs.so`，与 :23 Rust APK 内 so `54c55747` 两口径并存，归 ROUND_24 D6-01 主域 — `64 位 so: rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复 |
| D6-04 | `build_phases.sh:89` — `inject_spak_res` 按 refs 清单注入，与 Rust APK 全量资源口径分叉，归 ROUND_24 D6-03 主域 — `inject_spak_res() {` | — | 跨域重复 |
| D6-05 | `hash_baseline_consistency_check.py:22-23` — 只核对 Rust APK 三处 + phase3 两处，phase0/1/2 md5 从不实算，归 ROUND_24 D6-04 主域 — `APK = .../dist/phase_rs_rust.apk` | — | 跨域重复 |
| D6-06 | `dist/MANIFEST.md:36` — v1+v2+v3 口径已在 ROUND_15 D6-N1 更正，非当前缺陷 — `须 v1+v2+v3 = true` | — | 跨域重复 |
| D6-07 | `WGPU_RENDER_DESIGN.md:4` — 交付物状态「PENDING」未回写，归 ROUND_32 D4-01 主域 — `当前 No route to host = PENDING` | — | 跨域重复 |
| D6-08 | `INDEX_FORWARD.md:47` — audit 规模计数过期（40 md），归 ROUND_32 D3-06 主域 — `audit/（40 md / 12,214 行）` | — | 跨域重复 |
| D6-09 | `INDEX_FORWARD.md:65` — Rust APK 27MB 与 WGPU_RENDER_DESIGN.md:90 so 469968B 的旧规模口径未同步，归 ROUND_32 D3 主域 — `phase_rs_rust.apk（27MB` | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:2` — 生成日期 2026-11-17 早于当前审计日 2026-11-25，规模/轮次文档族同源过期，归 ROUND_32 D3 主域 — `# 生成: 2026-11-17` | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `render/gpu.rs:334-337` — 注释称「原版棋子 tint (+8,+4,-8)，atlas 原色 → 真机显示色」，但 `coord.rs:94-96` 的 `piece_tint` 已是恒等函数；注释描述的是已被用户 11-24 定案废弃的旧色变换 — `let (nr, ng, nb) = super::coord::piece_tint(...)` | P3 | 真问题 |
| D7-02 | `asset.rs:194-195` — `DrawTarget::piece` 文档仍写「椭圆正面 / 方块背面」，而 `coord.rs:112` `in_piece_ellipse` 恒 true（矩形棋子），CPU/GPU 均已按矩形绘制 — `/// 棋子：椭圆正面 / 方块背面` | P3 | 真问题 |
| D7-03 | `render/geom.rs:14,150` + `render/cpu.rs:3` — 两套 deprecated 几何/CPU 渲染实现仍随 crate 编译进 so，`render/mod.rs:1` 又全局 allow(dead_code)；「单一真值源=build_scene」的声明与仓库实存双份几何并存 — `#[deprecated(note="UI-09: 未引用的历史几何绘制")]` | P3 | 真问题 |
| D7-04 | `render/coord.rs:109-110` — 疑废弃常量 `PIECE_ELLIPSE_INV_A/B` 仍是被读的魔数 — 撤回：`in_piece_ellipse` 恒 true 且不读这两常量，ROUND_17 W-03 已确认 | — | 撤回误报 |
| D7-05 | `save.rs:4` vs `:123-125` — 模块头与实现矛盾，归 ROUND_24 D3-04 主域 — `强制全 revealed=1` | — | 跨域重复 |
| D7-06 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增回归，归 ROUND_24 D7-01 主域 — `§13 追溯矩阵` | — | 跨域重复 |
| D7-07 | `SPEC_BUSINESS.md:68` — EV_DEAD「同归」归属两文档不一致，归 ROUND_24 D7-02 主域 — `EV_DEAD` | — | 跨域重复 |
| D7-08 | `SPEC_HUMAN_PLAY.md:209` — §7 复盘 revealed=1 与 save.rs 实际相反，归 ROUND_24 D7-03 主域 — `重建时强制全 revealed=1` | — | 跨域重复 |
| D7-09 | `gametest.rs:11-16` — `ai_step(_me)` 忽略指定方参数，归 ROUND_24 D7-04 主域 — `let _me: u8,` | — | 跨域重复 |
| D7-10 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 AI 门控未同步 pending/催办，归 ROUND_24 D3-03 主域 — `9.4 AI 介入门控` | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `pipeline/ROUND_ANGLES.md:1` — 疑本轮引入未跟踪文件 — 撤回：`git status --short` 实读为父会话生成，ROUND_34 D8-02 已记，本轮未写入任何其它文件 | — | 撤回误报 |
| D8-02 | `.git/hooks/pre-commit:8` — pre-commit 仅跑哈希基准脚本，不校验规模/测试数，归 ROUND_24 D8-01 主域 — `python3 rev64/tools/hash_baseline_consistency_check.py` | — | 跨域重复 |
| D8-03 | `rev64/tools/install_hooks.sh:1` — 钩子装在本地 `.git/hooks` 不入版本库，归 ROUND_24 D8-02 主域 — `install_hooks.sh` | — | 跨域重复 |
| D8-04 | `INDEX_FORWARD.md:52` — 称 pipeline 99 轮 BRIEF/ROUND 已产出，归 ROUND_32 D8-03 主域 — `BRIEF_01..99.md + ROUND_XX.md` | — | 跨域重复 |
| D8-05 | `AGENTS.md:15` vs `INDEX_FORWARD.md:57` — 已删工具仍列活跃门禁，归 ROUND_32 D8-04 主域 — `rust_anything_check.py` | — | 跨域重复 |
| D8-06 | `game_dev_pipeline.sh:146-157` — G6 不校验台账存在，归 ROUND_34 D8-01 主域 — `任务书生成成功只证明"任务书就绪"` | — | 跨域重复 |
| D8-07 | `pipeline/ROUND_ANGLES.md:1` — 纪律文件未跟踪，新 clone 无法继承，归 ROUND_34 D8-02 主域 — `?? ROUND_ANGLES.md` | — | 跨域重复 |
| D8-08 | `pipeline/BRIEF_41.md:3` — 99 份 BRIEF 与现存 28 份 ROUND 断档，归 ROUND_34 D8-01 主域 — `目标 100 个候选问题` | — | 跨域重复 |

## D9 正向业务对齐（1 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `asset.rs:582-585,833-838` — 同为弹窗，普通弹窗用 `popup_shell` 全屏 dim（255*65/100），☰ 游戏内菜单只给面板矩形局部 `dim(55,255)`；同一「弹窗遮罩」业务语义两套视觉口径 — `t.dim(dx0, dy0, dw0, dh0, 55, 255);` vs `t.dim(0, 0, w, h, 255*65/100, 255)` | P3 | 真问题 |
| D9-02 | `jni.rs:1091-1101` — 疑 720→900→720 双重缩放导致命中错位 — 撤回：`VIRTUAL_900*VIRTUAL_720=1.0`，`bx` 还原为 `bx720` 后交给 720 基准 rect，代数一致 | — | 撤回误报 |
| D9-03 | `ui.rs:191` — `newgame_confirm` 全仓零调用死代码，归 ROUND_24 D9-01 主域 — `pub fn newgame_confirm(&mut self, st: &mut State)` | — | 跨域重复 |
| D9-04 | `ui.rs:285` — `open_ingame_menu` 零调用，归 ROUND_24 D9-02 主域 — `pub fn open_ingame_menu(&mut self)` | — | 跨域重复 |
| D9-05 | `jni.rs:1281` — 版本文案硬编码 1.6.8，归 ROUND_24 D9-03 主域 — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复 |
| D9-06 | `ui.rs:183,277,575` — `difficulty_select`/restart 无条件重置 `st.cfg=[1,1,1,1,1]`，归 ROUND_24 D9-04 主域 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复 |
| D9-07 | `asset.rs:699` — 选中/pending 框只在 `!c.is_empty()` 时画，空格落点无反馈，归 ROUND_24 D4-04 主域 — `if !c.is_empty() && ...` | — | 跨域重复 |
| D9-08 | `jni.rs:1015-1019` — 终局 overlay 隐形 Replay 命中区，归 ROUND_01 D9-06 主域 — `y >= 820.0 && y <= 990.0` | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 0 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `render/gpu.rs:159-160` — 生产出屏路径由设备侧文件 `/data/local/tmp/jq_wgpu_surface` 是否存在决定（offscreen ↔ window surface），该开关不在 MANIFEST/INDEX/任何门禁清单登记；shell 侧一个文件即可静默切换出屏链路，并与 D4-01 粘性 flag 耦合 — `std::path::Path::new("/data/local/tmp/jq_wgpu_surface").exists()` | P2 | 真问题 |
| D10-02 | `log.rs:70` — 文件探针路径硬编码包名 `com.qwsaeda.junqirs`；包名演进链（cnvcs→zxj→qwsaeda）再变时漏改即静默失去设备侧探针，判据读不到任何状态 — `"/data/user/0/com.qwsaeda.junqirs/files/jq_native_probe"` | P3 | 真问题 |
| D10-03 | `rust_all.sh:358` — 真机路线清触发文件却不清 `jq.<name>_res` 残留，归 ROUND_24 D10-01 主域 — `rm -f /data/local/tmp/jq_hook_*; am force-stop` | — | 跨域重复 |
| D10-04 | `e2e_touch_check.sh:25` — 清 seq 钩子只清触发文件与 seq prop，语义靠隐式约定，归 ROUND_24 D2-04 主域 — `setprop jq.mutualtest 0; setprop jq.dumpseq 0` | — | 跨域重复 |
| D10-05 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure`，半离线返回错误串被当属性值，归 ROUND_24 D10-03 主域 — `prop(){ $A shell getprop "$1" ...; }` | — | 跨域重复 |
| D10-06 | `rust_all.sh:319-321` — 切后台回前台先写 `NONE` 再 wait render_ok，属性写不进时旧值假绿，归 ROUND_05 D10-01 主域 — `setprop jq.gpu_state NONE; am start` | — | 跨域重复 |

---

## 核验结论（本轮主视角逐项）

1. **SURFACE_MODE 是否可复位？** —— 否。全仓 `SURFACE_MODE` 仅 `gpu.rs:164` 一处 `store(true)`，无 false 写入；配合 `wgpu_thread.rs:200/262` 的「surface 模式跳过 native_window_draw」，重进 Activity 且 surface 创建失败时必然停帧且状态假绿（D4-01，本轮唯一 P1）。
2. **surface 模式 GPU 失败时 CPU 兜底是否显示？** —— 否。`wgpu_thread.rs:236-244` 已合成非空 rgba，但 `:262-265` 只写 `surface_presented` 不绘制（D4-02）。
3. **native_window_draw 是否整屏清屏？** —— 否。只覆盖 `min(bw,w)×min(bh,h)` 且越界源像素 `continue` 跳过，残留即上帧（D4-03）；ROUND_04 W-02 只撤回「越界写」，未覆盖「未覆盖区不清」。
4. **CPU/GPU 采样是否一致？** —— 否。CPU 最近邻、GPU Linear+半 texel（D4-04）；离线门禁只跑 CPU（D2-01），故 GPU 像素无基线。
5. **出屏门禁在 surface 模式能否通过？** —— 不能。`rust_all.sh:224` 只认 `rendering`，而成功路径写 `surface_presented`（D2-02）。
6. **文档是否跟上实现？** —— 8 处真漂移（D3-01~08），集中在 `WGPU_RENDER_DESIGN.md` 的后端/入口/线程/出屏链路四段陈旧描述。
7. **往轮结论是否被误当新发现？** —— 已逐条去重：cached_size、空 quad、tex_sizes `?`、readback 浪费、quad alpha 未 clamp、400ms sleep、window 无 Drop、UI FX 260/320ms 全部标跨域重复；`inv_check`/大本营门/restart pending 三项已修也如实标注，不冒充当前真问题。

## Top P0

本轮无 P0（静态审计，未连设备、未 build/test；D4-01 虽可致黑屏，但触发需设备侧 surface 开关 + 重进失败，缺精确实测，按纪律定 P1 而非 P0）。

## 次优先（P1→P2 修复建议，结构级优先）

1. **P1 D4-01**：在 `GpuRenderer::init` 入口按本次初始化结果显式 `SURFACE_MODE.store(surface_ok)`（含失败回落 offscreen 时写 false），并由 `init` 返回值向 `wgpu_thread` 传递「本帧是否 surface 模式」，去掉全局粘性开关。
2. **P2 D4-02**：surface 模式下 `render_scene=None` 时不得吞掉 CPU rgba——要么切回 native_window_draw 画一次兜底帧，要么把状态明确写成 `surface_fallback_undisplayed`，禁止 `surface_presented` 假绿。
3. **P2 D4-03**：`native_window_draw` 先整屏写清屏色，再逐像素覆盖；短 RGBA 分支改为写清屏色而非 `continue`。
4. **P2 D2-01/D4-04**：给 GPU 路径加离线像素判据（headless wgpu offscreen 出图）或把 sampler 改 `Nearest` 与 CPU 单一真值对齐，二选一并写进 `WGPU_RENDER_DESIGN.md`。

## 方法论沉淀

- 本轮从「渲染管线」纵向穿透：纹理预热 → quad 批处理 → blend/shader → readback/swap → 窗口直写 → 门禁与文档，逐层找「静态可判定的不一致」，而非重复前 24 轮的 cached_size/present 老问题。
- 新发现均带当前文件行号：`gpu.rs:102/164/184/277/334/494`、`wgpu_thread.rs:200/262`、`log.rs:37/45-58`、`asset.rs:323/582/933`、`WGPU_RENDER_DESIGN.md:12/31/33/127`、`examples/render_ui.rs:20`。
- 纪律：撤回 13 条均写明「为何撤回」（UB/语义等价/已修/判据 rc 已查/他人主域），跨域重复 55 条均指向主域轮次，不硬凑真问题；未开域 0，D8 只记 1 撤回 + 7 重复（如实记少）。

候选总数=100，真问题=32/撤回=13/跨域重复=55/未开域=0。
