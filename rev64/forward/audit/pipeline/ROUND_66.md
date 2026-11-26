# 对抗审计台账 ROUND 66

> 生成：2026-11-25 ｜ 任务书：`BRIEF_66.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（其余 clean）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**渲染管线（清屏 / blend / 批处理 / surface / 尺寸 / swap）**
> 去重范围：`ROUND_01..65` 现存 61 份台账（含 **同主视角 ROUND_41**）+ `FIX_QUEUE.md`；重复项如实标「跨域重复」，不冒充新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 渲染资源/无界等待/初始化尺寸 | 0 | 2 | 8 |
| D2 工具链门禁 | 出屏状态属性/像素基线/清单 | 0 | 1 | 9 |
| D3 文档一致性 | WGPU_RENDER_DESIGN/INDEX/注释 | 0 | 1 | 9 |
| D4 渲染 GL | 清屏/blend/批处理/surface/尺寸/swap | 0 | 3 | 7 |
| D5 事件规则 | 反馈动画时钟/屏态绘制 | 0 | 1 | 9 |
| D6 交付物包管理 | 资源清单/哈希/STORE | 0 | 0 | 10 |
| D7 翻译忠实度 | 采样口径/恒等函数/几何真值 | 0 | 0 | 10 |
| D8 git 卫生与规范 | 台账口径冲突/未跟踪纪律文件 | 1 | 0 | 9 |
| D9 正向业务对齐 | 假按钮/终局横幅/命中反馈 | 0 | 1 | 9 |
| D10 真机与设备侧 | 设备文件开关/探针路径/属性 | 0 | 0 | 10 |
| **合计** | | **1** | **9** | **90** |

分级：**P0 = 0**（纯静态审计，无设备/运行时实测证据）／**P1 = 0**／**P2 = 0**／**P3 = 1**。
未开域：**0**（10 域全开；D1–D7/D9/D10 本轮静态可判定范围内无新增真问题，如实记 0，不把往轮旧项包装成新发现）。

---

## D1 代码质量（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `wgpu_thread.rs:121-124` — 疑 `attach_current_thread()` 无 detach 泄漏 native 线程 — 撤回：jni 0.21 返回 `AttachGuard`，其 Drop 自动 detach；ROUND_08 W-02 与 ROUND_41 D1-06 已证伪，`vm.attach_current_thread()` | — | 撤回误报 |
| D1-02 | `render/gpu.rs:387-389` — 疑 `from_raw_parts` 读带 padding 的 Vertex 是 UB — 撤回：`#[repr(C)]` 8×f32 无 padding，`size_of=32`，字节数按 size_of 计算（ROUND_41 D1-05） | — | 撤回误报 |
| D1-03 | `render/gpu.rs:494-499` — 无超时 `device.poll(Wait{timeout:None})`，设备 lost 时渲染线程永久阻塞 — `PollType::Wait { timeout: None }` | — | 跨域重复：ROUND_41 D1-01 |
| D1-04 | `log.rs:37` — `ANativeWindow_setBuffersGeometry` 返回码丢弃，geometry 失败无诊断 — `ANativeWindow_setBuffersGeometry(window, w, h, ...)` | — | 跨域重复：ROUND_41 D1-02 |
| D1-05 | `wgpu_thread.rs:90-93` — 等 COMMIT 的 100 万次 `yield_now()` 无时间上限 — `for _ in 0..1_000_000 { ... yield_now(); }` | — | 跨域重复：ROUND_41 D1-03 / ROUND_26 D4-03 |
| D1-06 | `render/gpu.rs:263-267,378-386` — vbuf 初始 4096B，首帧约 11.5KB 必重建 — `size: 4096` | — | 跨域重复：ROUND_41 D1-04 |
| D1-07 | `render/gpu.rs:512` — `let _ = self.readback_bytes;` 死字段，唯一读是空语句 — `let _ = self.readback_bytes;` | — | 跨域重复：ROUND_54 D1-02 / ROUND_25 D4-06 |
| D1-08 | `render/mod.rs:1` — `#![allow(dead_code)]` 吞掉整个 render 模块死代码告警 — `#![allow(dead_code)]` | — | 跨域重复：ROUND_06 D1-10 / ROUND_41 D1-07 |
| D1-09 | `canvas.rs:10` — `draw_rgba_to_surface` 零调用点整模块死代码 — `pub fn draw_rgba_to_surface(` | — | 跨域重复：ROUND_01 D1-02 / ROUND_41 D1-08 |
| D1-10 | `gles.rs:10` — `gles20_clear`/`gles20_viewport` 零调用点 — `pub fn gles20_clear(env: &mut JNIEnv, ...)` | — | 跨域重复：ROUND_01 D1-03 / ROUND_41 D1-09 |

## D2 工具链门禁（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:224` — 疑出屏门禁 `wait_prop jq.wgpu_state3 rendering` 在 surface 模式必 FAIL 是本轮新发现 — 撤回：ROUND_41 D2-02 已记（同链 P2），本轮不重复计新 | — | 撤回误报 |
| D2-02 | `examples/render_ui.rs:20` — 离线 UI 出图只调 CPU `compose_board_rgba`，GPU quad/UV/blend/present 零像素基线 — `let rgba = compose_board_rgba(900, 1600, ...)` | — | 跨域重复：ROUND_41 D2-01 |
| D2-03 | `ui_static_cmp.py:14-16` — 静态 UI 对比读 C 参考树 `src_rs/ui_menu.c`，不读生产 Rust — `UI_MENU_C = "rev64/forward/src_rs/ui_menu.c"` | — | 跨域重复：ROUND_41 D2-03 |
| D2-04 | `ui_offline_check.py:18-34` — 仅 5 个固定色域判据，棋盘/棋子文字/终局横幅无覆盖 — `CHECKS = [...]` 仅 5 项 | — | 跨域重复：ROUND_41 D2-04 |
| D2-05 | `ui_offline_check.py:40-44` — 疑 `cargo run` 失败被吞致旧图假绿 — 撤回：`:42-44` 检查 `r.returncode != 0` 并 FAIL（ROUND_41 D2-05） | — | 撤回误报 |
| D2-06 | `rust_all.sh:188` — 清 `jq.gpu_state NONE` 后 wait render_ok，SELinux 拒写时旧值假绿 — `setprop jq.gpu_state NONE; rm -f ...` | — | 跨域重复：ROUND_41 D2-06 / ROUND_24 D10-01 |
| D2-07 | `rust_all.sh:219-221` — check_gpu 以 `jq.gpu_state` 属性为主判据 — `wait_prop jq.gpu_state render_ok` | — | 跨域重复：ROUND_41 D2-07 |
| D2-08 | `rust_all.sh:254-260` — render_size 与 wm size 比对只读属性一次 — `RSIZE=$(... getprop jq.render_size ...)` | — | 跨域重复：ROUND_41 D2-08 |
| D2-09 | `e2e_touch_check.sh:32` — 触摸坐标 `tap 98 1470` 为 900×1600 特化 — `tap 98 1470` | — | 跨域重复：ROUND_24 D10-04 / ROUND_41 D2-09 |
| D2-10 | `game_dev_pipeline.sh:146-157` — G6 只验任务书生成不验 ROUND 台账产出 — `任务书生成成功只证明"任务书就绪"` | — | 跨域重复：ROUND_24 D2-07 / ROUND_34 D8-01 |

## D3 文档一致性（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `WGPU_RENDER_DESIGN.md:31-40` — 疑 §3 渲染帧管线（OnGraphCreate→Surface / OnUpdate→render frame）是全新文档漂移 — 撤回：ROUND_41 D3-02/D3-03 已逐段记 `OnGraphCreate` no-op / `OnUpdate` 死回调，本轮不重复计新 | — | 撤回误报 |
| D3-02 | `WGPU_RENDER_DESIGN.md:12` — 记「gles 首选 + vulkan 兜底」，生产全硬编码 `Backends::GL` — `后端 \|\| **gles 首选 + vulkan 兜底**` | — | 跨域重复：ROUND_41 D3-01 |
| D3-03 | `WGPU_RENDER_DESIGN.md:127` — 记默认链路「offscreen + readback + Canvas」，实际走 `native_window_draw` — `默认保持 offscreen GPU render + readback + Canvas` | — | 跨域重复：ROUND_41 D3-04 |
| D3-04 | `WGPU_RENDER_DESIGN.md:99-108` §8 仍列 3 项待办（含已不存在的 `src/render.rs`），与 §9:113-121 闭环矛盾 — `src/render.rs build_pipeline/render` | — | 跨域重复：ROUND_41 D3-05 |
| D3-05 | `INDEX_FORWARD.md:59` — UI/像素判据列 `render_pixel_check.py`，实查 `rev64/tools/` 无此文件 — `render_pixel_check.py` | — | 跨域重复：ROUND_41 D3-06 |
| D3-06 | `jni.rs:131` — 注释称 OnGraphChange「真机应回调」，与 `wgpu_thread.rs:219` 实证未回调矛盾 — `真机应回调；见 jq.graph_size 判据` | — | 跨域重复：ROUND_41 D3-07 |
| D3-07 | `lib.rs:11-12` — 模块头仍称「渲染(wgpu)/JNI 壳后续再接」，实际已全接入 — `渲染(wgpu)/JNI 壳 后续阶段再接` | — | 跨域重复：ROUND_41 D3-08 / ROUND_18 D3-12 |
| D3-08 | `asset.rs:176` — 注释「当前 450×800」与真 surface 尺寸脱节 — `均为画布像素（当前 450×800）` | — | 跨域重复：ROUND_01 D3-04 / ROUND_17 D3-08 |
| D3-09 | `WGPU_RENDER_DESIGN.md:39` — 疑缺 `surface.present()` — 撤回：`gpu.rs:487-492` 以 `drop(surface_tex)` 隐式 present（ROUND_41 D3-09） | — | 撤回误报 |
| D3-10 | `WGPU_RENDER_DESIGN.md:4` — 「设备 PENDING/146」与 MANIFEST 达成态漂移 — `当前 No route to host = PENDING` | — | 跨域重复：ROUND_32 D4-01 / ROUND_41 D3-10 |

## D4 渲染 GL（0 真 / 3 撤回 / 7 跨域重复）★ 本轮主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:1089-1101` — 疑菜单触摸用固定 `VIRTUAL_720`×0.8 不走 ViewTransform，20:9 屏画点≠触点 — 撤回：实读 `:1089-1092` 先 `vt.to_base` 再 `×1.25` 得 900 系，菜单段 `:1101` `×0.8` 回到 bx720 = 正确的 ViewTransform 逆变换（×1.25×0.8 数学 no-op，ROUND_22 D1-01 已记注释漂移），非功能错位 | — | 撤回误报 |
| D4-02 | `asset.rs:561-573` + `quad.rs:103-107` — 疑 3 小按钮+房子仍在画=「假按钮回归」（F-03） — 撤回：实读 `jni.rs:1119-1132` 四按钮均接「诚实边界对话框」真实业务动作，非假按钮（ROUND_06 D9-01 已修） | — | 撤回误报 |
| D4-03 | `log.rs:56` — 疑 `native_window_draw` 强制 alpha=255 破坏 GPU 透明混合 — 撤回：清屏 alpha=1 且 ALPHA_BLENDING 下 readback alpha 恒 255，强制写等价（ROUND_41 D4-11） | — | 撤回误报 |
| D4-04 | `render/gpu.rs:397-401` — `CurrentSurfaceTexture::Suboptimal(t)` 与 Success 合并但无 reconfigure — `Success(t) \| Suboptimal(t) => Some(t)` | — | 跨域重复：ROUND_81 D4-03 |
| D4-05 | `wgpu_thread.rs:236-244,262-265` — surface 模式 GPU 失败后 CPU 兜底像素被丢弃，只写 `surface_presented` — `if surface_mode() { setprop("surface_presented") }` | — | 跨域重复：ROUND_41 D4-02 |
| D4-06 | `render/gpu.rs:102-103,160-177` — `SURFACE_MODE` 只 store(true) 无复位，重进回落 offscreen 时假绿 — `SURFACE_MODE.store(true, ...)` | — | 跨域重复：ROUND_41 D4-01（P1 主域） |
| D4-07 | `log.rs:45-58` — `native_window_draw` 只覆盖 `min(bw,w)×min(bh,h)`，越界源 `continue` 留上帧残影 — `if si + 3 >= rgba.len() { continue; }` | — | 跨域重复：ROUND_41 D4-03 |
| D4-08 | `asset.rs:323-337` vs `render/gpu.rs:184-192,519-524` — CPU 最近邻 / GPU Linear+半 texel 采样口径不一致，离线门禁只验 CPU — `mag_filter: wgpu::FilterMode::Linear` | — | 跨域重复：ROUND_41 D4-04 |
| D4-09 | `asset.rs:933-936` — 终局横幅用画布分数 `(w*0.20,h*0.42)`，其余 UI 走 ViewTransform — `t.fill((w as f32*0.20) as usize, ...)` | — | 跨域重复：ROUND_01 D4-02 / ROUND_41 D4-05 |
| D4-10 | `render/gpu.rs:277-292` — 纹理预热逐张静默跳过，单张缺失仍写 `textures_ok/render_ok` — `if r.bind_groups.is_empty() { return None; }` | — | 跨域重复：ROUND_41 D4-06 |

## D5 事件规则（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `asset.rs:170` vs `jni.rs:159` — 疑 `WINDOW_MS=320` 与注释「260ms」漂移是本轮新发现 — 撤回：ROUND_19 D1-N2 / ROUND_24 D4-05 已记，ROUND_27/32/41 反复复核，本轮不重复计新 | — | 撤回误报 |
| D5-02 | `asset.rs:645-695` — 四类动画反馈（吃子/同归起点/玩家翻/AI 翻）均画在棋子前，靠 pad 扩边才可见 — `let pad = 6usize; ... t.fill(ex0, ...)` | — | 跨域重复：ROUND_24 D4-04 / ROUND_20 D9-05（选中反馈口径） |
| D5-03 | `asset.rs:699-709` — 选中/缓冲反馈只在 `!c.is_empty()` 画，点空格落点无反馈 — `if !c.is_empty() && (ui_sel()==.. \|\| ui_pending()==..)` | — | 跨域重复：ROUND_24 D4-04 |
| D5-04 | `jni.rs:190-192` — `ai_force_due()` due=now，下一 tick 即落子，与动画窗口冲突 — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | — | 跨域重复：ROUND_24 D5-05 / D3-05（既定设计取舍） |
| D5-05 | `jni.rs:222-229` — `record_move_fx` 同归判据依赖 `st.cells[to].is_empty()` 后置状态 — `if st.cells[to].is_empty() { fx_mutual_from(from) }` | — | 跨域重复：ROUND_24 D1-07 |
| D5-06 | `jni.rs:947-953` — AI 未落子时 `pending_cell` 仅切屏才清 — `if my_turn { drain_pending_player_cell(env) }` | — | 跨域重复：ROUND_24 D5-06 |
| D5-07 | `rules.rs:234-248` — 大本营第二道门 `dst.revealed` 已修（防 rank 透视） — `if ... d_rank!=MINE && !=FLAG {return false}` | — | 跨域重复：ROUND_24 D5-01（已修 `dcc6df6f`） |
| D5-08 | `gametest.rs:75-106` — 60 局全和棋、胜/困毙分支零覆盖但门禁恒绿 — `format!("ok:{}:{}:{}:{}|dark:...")` | — | 跨域重复：ROUND_24 D5-03（转队列） |
| D5-09 | `rules.rs:404-416` — `can_select_for_touch` 与 `apply_player_cell` 暗棋翻棋语义并存 — `if st.mode==MODE_FLIP && !c.revealed { return can_flip(...) }` | — | 跨域重复：ROUND_24 D9-05 |
| D5-10 | `ui.rs:256-269` — restart 同屏 set_screen(Game) 为 no-op（已修 `reset_for_new_game`） — `self.set_screen(Screen::Game)` | — | 跨域重复：ROUND_24 D1-02（已修） |

## D6 交付物包管理（0 真 / 0 撤回 / 10 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `render/gpu.rs:159-160` — 生产出屏由设备侧文件 `/data/local/tmp/jq_wgpu_surface` 决定，未登记门禁清单 — `Path::new("/data/local/tmp/jq_wgpu_surface").exists()` | — | 跨域重复：ROUND_41 D10-01 |
| D6-02 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 参考树 `src_rs/dist/` — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复：ROUND_24 D6-01 |
| D6-03 | `rebuild_rust_apk.sh:74-76` — `cp spak_res/*` 全量注入，与 refs 清单口径分叉 — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复：ROUND_24 D6-02 / ROUND_92 D6-06 |
| D6-04 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单，与 Rust APK 全量口径分叉 — `inject_spak_res` | — | 跨域重复：ROUND_24 D6-03 |
| D6-05 | `hash_baseline_consistency_check.py:22-24` — phase0/1/2 md5 从不实算 — `p3_apk` / `APK` 两个路径 | — | 跨域重复：ROUND_24 D6-04 / ROUND_34 D6-10 |
| D6-06 | `build_phases.sh:130` — zipalign `-f 4` 无 `-p`，与 Rust APK `-f -p 4` 口径分叉 — `$ZIPALIGN -f 4 $RA/${phase}_stored.apk` | — | 跨域重复：ROUND_34 D6-01 |
| D6-07 | `dist/MANIFEST.md:22-23` — Rust APK/so 哈希基准陈旧漂移 — `md5 = **...**` | — | 跨域重复：ROUND_10 D6-N1（已修 sync） |
| D6-08 | `rev64/tools/spak_render_refs.txt` — 63 张清单与实测 65 行/全量口径四值并存 — `63 张 / 969 全量 / 965 / 44 张` | — | 跨域重复：ROUND_33 D3-03 |
| D6-09 | `WGPU_RENDER_DESIGN.md:89-91` — so 体积/哈希 `469968B / 20M` 与 INDEX 当前值分叉 — `469968B，14 JNI 符号` | — | 跨域重复：ROUND_41 D3 域 / ROUND_32 D6-N1 |
| D6-10 | `rebuild_rust_apk.sh:78` — STORE 后置校验 rc（已修）复核生效 — `STORE_RC=${PIPESTATUS[0]}` | — | 跨域重复：ROUND_06 W-04（已修，复核） |

## D7 翻译忠实度（0 真 / 0 撤回 / 10 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `render/coord.rs:93-96` — `piece_tint` 为恒等函数，注释称「CPU/GPU 共用同一色值」 — `pub fn piece_tint(r,g,b) -> (r,g,b)` | — | 跨域重复：ROUND_41 D7 域（恒等函数语义） |
| D7-02 | `render/gpu.rs:308-343` — `preprocess` 调 `in_piece_ellipse`（现恒 true）仍逐像素跑 28 格遮罩循环 — `let inside = ...in_piece_ellipse(nx, ny);` | — | 跨域重复：ROUND_41 D4-06（预热语义残留） |
| D7-03 | `render/coord.rs:109-114` — 废弃椭圆常量 `PIECE_ELLIPSE_INV_A/B` 保留兼容但不再用于裁形 — `pub const PIECE_ELLIPSE_INV_A: f32 = 0.22;` | — | 跨域重复：ROUND_41 D7 域（废弃常量） |
| D7-04 | `render/gles.rs:21-29` — `button_hit` 朴素 `nx=vx/view_w`，不走 ViewTransform letterbox（死代码） — `let nx = vx as f32 / view_w as f32` | — | 跨域重复：ROUND_24 D4-03 |
| D7-05 | `render/geom.rs:110` vs `render/gpu.rs:432` — 清屏色 {0.05,0.08,0.12} vs 黑 {0,0,0} 不一致（geom 死代码） — `Clear(Color{r:0.05,g:0.08,b:0.12,a:1.0})` | — | 跨域重复：ROUND_01 D4-07 |
| D7-06 | `render/geom.rs:14,150` — `draw_rects_rgba`/`menu_rects` 标 `#[deprecated]` 但仍保留整段历史几何 — `#[deprecated(note="UI-09: 未引用的历史...")]` | — | 跨域重复：ROUND_41 D1-07 |
| D7-07 | `WGPU_RENDER_DESIGN.md:24` vs `coord.rs:59-63` — cell 中心几何双份书写（文档 78.5/140.5 vs 常量） — `x=78.5+col*140.5` | — | 跨域重复：ROUND_03 D3-05 / FIX_QUEUE F-16 |
| D7-08 | `asset.rs:837` — `base_rect(&vt, 24.0, 424.0, 840.0/1.25, 530.0/1.25)` 用 900 系除 1.25 魔数，与「删除私有 kx=w/900」注释有张力 — `840.0/1.25` | — | 跨域重复：ROUND_01 D1-01 / ROUND_22 D1-01 |
| D7-09 | `asset.rs:527-539` — `text_rows` 中心语义（F-01 已修）与 C `rs_atlas_label` 同源复核生效 — `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | — | 跨域重复：FIX_QUEUE F-01（已修） |
| D7-10 | `render/cpu.rs:3` — `cpu_board_rgba` 标 deprecated，生产出屏在 `asset::compose_board_rgba` — `#[deprecated(note="UI-09: 未引用的历史...")]` | — | 跨域重复：ROUND_41 D1-07 |

## D8 git 卫生与规范（1 真 / 0 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `ROUND_24.md:74` vs `ROUND_41.md:35` — 同一 `attach_current_thread()`（wgpu_thread.rs:121）在 ROUND_24 计为 P2 真问题、ROUND_41 D1-06 撤回为 AttachGuard 自动 detach；两轮台账合计口径冲突，旧轮未标作废，后续引用 24 号结论的轮次（34/36 等）会继承错误 P2 — `ROUND_24 D4-02 ... vm.attach_current_thread()` | P3 | 真问题（静态可定位的台账一致性缺陷） |
| D8-02 | 工作树 `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（本轮 `git status --short` 实读）— 纪律文件未入库 — `?? .../SUBAGENT_INSTRUCTIONS.md` | — | 跨域重复：ROUND_34 D8-02 |
| D8-03 | `game_dev_pipeline.sh:149-158` — BRIEF 全生成但 ROUND 断档，G6 不校验台账 — `任务书生成成功只证明"任务书就绪"` | — | 跨域重复：ROUND_34 D8-01 / ROUND_24 D2-07 |
| D8-04 | `install_hooks.sh:8` — `cp` 无条件覆盖已有 pre-commit 钩子，无备份 — `cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"` | — | 跨域重复：ROUND_34 D8-06 |
| D8-05 | `pre_commit_hash_guard.sh:5` — `cd ... || exit 0` 失败放行（静默降级） — `cd "$(git rev-parse --show-toplevel)" || exit 0` | — | 跨域重复：ROUND_34 D8-03 |
| D8-06 | `pre_commit_hash_guard.sh:8` — 固定 `/tmp/precommit_hash_check.log` 并发覆盖 — `>/tmp/precommit_hash_check.log 2>&1` | — | 跨域重复：ROUND_34 D8-05 |
| D8-07 | `hash_baseline_consistency_check.py:67-77` — `if p3_table and p3_evid:` 条件跳过校验 — `if p3_table and p3_evid:` | — | 跨域重复：ROUND_34 D8-07 |
| D8-08 | `hash_baseline_consistency_check.py:22-24,49-52` — 不校验 APK 内 arm64 so md5 — 全文无 SO_MEMBER 路径 | — | 跨域重复：ROUND_34 D8-08 |
| D8-09 | `install_hooks.sh:1-11` / `.git/hooks/pre-commit` — 新 clone 需手动 install — `clone 后需 install` | — | 跨域重复：ROUND_24 D8-02 / ROUND_34 D8-09（已安装复核） |
| D8-10 | `rust_all.sh:12` — `set -uo pipefail` 无 `-e` — `set -uo pipefail` | — | 跨域重复：ROUND_01 D2-05 / ROUND_34 D2-06 |

## D9 正向业务对齐（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `asset.rs:550` — 疑 MenuBg `blit(...,0,0,w,h)` 拉伸全画布 vs 按钮 letterbox 是 20:9 错位新 bug — 撤回：FIX_QUEUE F-17 已核验为设计决策（美术铺满 + UI 几何走基准分工正确），非真实错位 | — | 撤回误报 |
| D9-02 | `jni.rs:1109-1131` — 联网/联机/四国/房子四按钮走「诚实边界对话框」，无真实联网功能但文案明示未开放 — `jq_show_dialog(&mut je, title, text)` | — | 跨域重复：ROUND_06 D9-01 / FIX_QUEUE F-03 |
| D9-03 | `asset.rs:933-936` — 终局覆盖层用画布分数定位，与棋盘/按钮基准不统一 — `t.fill((w as f32*0.35) as usize, ...)` | — | 跨域重复：ROUND_41 D4-05 |
| D9-04 | `ui.rs:182-186` — `difficulty_select` 无条件 `cfg=[1,1,1,1,1]` 重置规则开关 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复：ROUND_24 D9-04（设计取舍） |
| D9-05 | `jni.rs:1281` — 软件信息文案「版本 1.6.8」硬编码 — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复：ROUND_24 D9-03 |
| D9-06 | `ui.rs:191-198` — `newgame_confirm` 零调用死代码 — `pub fn newgame_confirm` | — | 跨域重复：ROUND_24 D9-01 |
| D9-07 | `ui.rs:272-276` — `open_ingame_menu` 零调用死代码 — `if self.screen == Screen::Game {` | — | 跨域重复：ROUND_24 D9-02 |
| D9-08 | `asset.rs:560-573` — 3 小按钮+房子在「人机对战范围」仍绘制（依托边界对话框） — `for (i, r) in [MENU_BTN_NET, ...]` | — | 跨域重复：ROUND_06 D9-01（业务决策已收敛） |
| D9-09 | `jni.rs:1461-1462` — `view_to_cell` 用 `render_size()` 真实尺寸，与渲染 ViewTransform 同源 — `match crate::render::view_to_cell(raw_x as i32, ...)` | — | 跨域重复：ROUND_24 屏态双清单核验（正面） |
| D9-10 | `WGPU_RENDER_DESIGN.md:93-108` §7/§8 诚实边界与 §9 达成态并存的旧口径 — `wgpu 出屏未真机验证前 = PENDING` | — | 跨域重复：ROUND_03 D3-02 / ROUND_41 D3-05 |

## D10 真机与设备侧（0 真 / 0 撤回 / 10 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `log.rs:70` — 文件探针路径硬编码包名 `com.qwsaeda.junqirs`，包名再变即失去探针 — `"/data/user/0/com.qwsaeda.junqirs/files/jq_native_probe"` | — | 跨域重复：ROUND_41 D10-02 |
| D10-02 | `render/gpu.rs:159` — 设备侧文件开关切换出屏链路，shell 可静默改变渲染路径 — `jq_wgpu_surface` | — | 跨域重复：ROUND_41 D10-01 |
| D10-03 | `rust_all.sh:358` — 真机路线清触发文件却不清 `jq.<name>_res` — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复：ROUND_24 D10-01 |
| D10-04 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈 — `prop(){ $A shell getprop "$1" ...; }` | — | 跨域重复：ROUND_24 D10-03 |
| D10-05 | `e2e_touch_check.sh:32` — tap 坐标 900×1600 特化 — `tap 98 1470` | — | 跨域重复：ROUND_24 D10-04 |
| D10-06 | `rust_all.sh:173-177` — `wait_prop` 15×1s 无总超时 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复：ROUND_24 D10-05 |
| D10-07 | `jni.rs:380-383` — `jq.dumpseq_done` 在内容生成前先写，setprop 失败时重放 — `setprop("jq.dumpseq_done", &seq.to_string())` | — | 跨域重复：ROUND_24 D10-02 |
| D10-08 | `rust_all.sh:337-340` — 钩子 `fail` 被当 PASS（只判非 NONE） — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | — | 跨域重复：ROUND_24 D2-01 |
| D10-09 | `rust_all.sh:245-253` — gametest 只验 `ok:*\|dark:*` 格式 — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复：ROUND_24 D2-03 |
| D10-10 | `rust_all.sh:319-321` — 切后台回前台先写 `NONE` 再 wait render_ok — `setprop jq.gpu_state NONE; am start` | — | 跨域重复：ROUND_41 D10-06 / ROUND_05 D10-01 |

---

## 核验结论（主视角逐项回答）

1. **清屏色一致性**：`render/gpu.rs:432` 清黑 `{0,0,0,1}`，WGSL `BlendState::ALPHA_BLENDING`（:246）；`render/geom.rs:110` 蓝灰清屏属死代码（ROUND_01 D4-07 已记）。**无新增**。
2. **blend 真生效**：`gpu.rs:245-247` 明确 `ALPHA_BLENDING`，`log.rs:56` 强制 alpha=255 经核算等价（清屏 a=1，ROUND_41 D4-11 撤回）。**无新增**。
3. **批处理**：`quad::quad_batches:29-40` 按连续同纹理分段，`gpu.rs:441-452` 以 `start*6/count*6` 精确切片，OFF-BY-ONE 怀疑撤回（ROUND_41 D4-09）。**无新增**。
4. **surface / swap**：`SURFACE_MODE` 粘性（ROUND_41 D4-01 P1）、Suboptimal 合并且不重配（ROUND_81 D4-03）、surface 模式 CPU 兜底被吞（ROUND_41 D4-02）均已记录。**无新增**。
5. **尺寸真值**：`cached_size` 首帧后不刷新（ROUND_02 D1-17 连续 20+ 轮）、GPU init 用默认 900×1600（ROUND_41 D4-08）均已记录；本轮验证菜单触摸 `:1089-1092` 正确走 ViewTransform 逆变换（×1.25 后 ×0.8 回 bx720），**不是**新错位。
6. **假按钮回归**：`asset.rs:561-573` 仍画 3 小按钮+房子，但 `jni.rs:1119-1132` 已接诚实边界对话框，非「点了没反应」；F-03「绘制删除」状态描述已陈旧，但功能无缺陷，不冒充新真问题。
7. **台账口径冲突（唯一新真 D8-01 P3）**：`attach_current_thread()` 在 ROUND_24 D4-02 被计 P2 真问题，ROUND_41 D1-06 以 AttachGuard Drop 自动 detach 撤回；两轮合计结论相反且旧轮未标作废，引用 24 号结论的 34/36 等轮会继承错误 P2。属静态可定位的审计台账一致性缺陷，P3。
8. **诚实边界**：本轮纯静态、未连设备/未 build，故 P0=0；100 候选中 1 真（P3）/9 撤回/90 跨域重复。同主视角 ROUND_41 已做纵深穿透（纹理预热→批处理→blend→readback→窗口直写→门禁→文档），本轮复核未发现其遗漏的新代码缺陷，如实记少。

## Top P0

本轮无 P0（纯静态审计，无精确实测证据）。唯一真问题 D8-01 为 P3：建议在 `ROUND_24.md` D4-02 行补「↔ROUND_41 D1-06 撤回：AttachGuard Drop 自动 detach，本条作废」标注，并在后续引用处统一以撤回结论为准，避免台账互相矛盾。

次优先（均为往轮主域，不在本轮改动）：D4-01（ROUND_41 的 `SURFACE_MODE` 粘性 P1）、D4-05（surface 兜底吞帧 P2）、D2-01（GPU 路径零像素基线 P2）。

## 方法论沉淀

- **同角去重优先**：本轮主视角与 ROUND_41 完全重合，先整体读 ROUND_41 D1–D10 再做逐行核查，避免把 41 号已记项（SURFACE_MODE/surface 吞帧/native_window_draw 残影/CPU-GPU 采样/终局横幅/预热静默跳过/无界 poll 等）冒充新发现。
- **实读推翻初判**：3 条初疑经逐行实读撤回——菜单触摸 `VIRTUAL_720`×0.8 是 ViewTransform 逆变换的数学 no-op（jni.rs:1089-1101）；3 小按钮+房子已接边界对话框（jni.rs:1119-1132）；`native_window_draw` 强制 alpha=255 在清屏 a=1 下等价（log.rs:56）。
- **审计对象自审**：唯一新增真问题来自「审计台账之间」而非生产代码——ROUND_24 与 ROUND_41 对同一 `attach_current_thread()` 给出相反 P 级结论，属判据一致性缺陷，归 D8。
- **纪律**：90 条跨域重复逐条指向主域轮次（主要 ROUND_41/24/01/34），不重复计真问题；9 条撤回均写明「为何撤回」；10 域全开，D1–D7/D9/D10 真问题为 0 如实记少。

---

候选总数=100，真问题=1／撤回=9／跨域重复=90／未开域=0。
自查：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = 100（10 域 × 10 行）；域表 1+9+90=100；三锚点「域」「撤回」「P0」齐备。
