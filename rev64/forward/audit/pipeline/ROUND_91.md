# 对抗审计台账 ROUND 91

> 生成：2026-11-25 ｜ 任务书：`BRIEF_91.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` + `?? .../ROUND_ANGLES.md`（其余 clean）｜ 方法：静态逐行审计（未连设备，未 cargo build/test）
> 本轮主视角：**渲染管线（清屏/blend/批处理/surface/尺寸/swap）**
> 去重基准：实存 `ROUND_*.md`（01–24 跟踪 + 25–98 并行产出的未跟踪文件）+ `FIX_QUEUE.md`，按全部实存文件逐项 grep 检索。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | 渲染状态/死字段/守护/溢出 | 6 | 1 | 3 | 0 |
| D2 工具链门禁 | GPU 状态判据/测试数/钩子 | 2 | 2 | 6 | 0 |
| D3 文档一致性 | 模块头/注释 vs 实际出屏链 | 4 | 2 | 4 | 0 |
| D4 渲染 GL | 清屏/blend/批处理/surface/尺寸/swap | 7 | 1 | 2 | 0 |
| D5 事件规则 | FX 动画打点/跨局残留 | 1 | 2 | 7 | 0 |
| D6 交付物包管理 | 打包事务/哈希/STORE 门禁 | 1 | 2 | 7 | 0 |
| D7 翻译忠实度 | 正向规格 vs 实现（本域无新增） | 0 | 2 | 8 | 0 |
| D8 git 卫生与规范 | 未跟踪纪律文件/轮次缺号 | 2 | 2 | 6 | 0 |
| D9 正向业务对齐 | 屏态×FX/暗棋子反馈 | 1 | 2 | 7 | 0 |
| D10 真机与设备侧 | 只读分析（禁连设备） | 1 | 2 | 5 | 2 |
| **合计** | | **25** | **18** | **55** | **2** |

分级：**P0 = 0**（静态审计，无精确实测）／**P1 = 0**／**P2 = 9**／**P3 = 16**。
未开域：**2 行**（D10-09/D10-10：surface 重建/swap 真机像素级验证，本轮禁连设备，如实记少不凑数）。

---

## D1 代码质量（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `src/log.rs:37` — `ANativeWindow_setBuffersGeometry` 返回值完全丢弃；失败时 buf 实际几何/格式与请求的 w/h 不符，后续按请求尺寸写 pixels 无兜底 — `ANativeWindow_setBuffersGeometry(window, w, h, WINDOW_FORMAT_RGBA_8888);` | P2 | 真问题 |
| D1-02 | `src/log.rs:24-30,51` — `ANativeWindow_Buffer.format` 被读入结构体却从不校验；若系统回退 RGB_565(3)，`di=y*stride*4` 按 4B/像素写越出实际行宽（ROUND_04 W-02 只撤回循环边界，未覆盖 format 分支）— `pub format: i32,` 仅定义未使用 | P2 | 真问题 |
| D1-03 | `src/render/gpu.rs:512` — `readback_bytes` 字段每次重建时被赋值，运行期从不读取，仅 `let _ = self.readback_bytes;` 显式吞告警，属死状态 — `let _ = self.readback_bytes;` | P3 | 真问题 |
| D1-04 | `src/render/mod.rs:1` — crate 级 `#![allow(dead_code)]` 全局吞死代码告警，使 `render/{geom,cpu,gles}` 三个已标 deprecated 的死模块长期不被编译期暴露 — `#![allow(dead_code)]` | P3 | 真问题 |
| D1-05 | `src/wgpu_thread.rs:146` — `#[allow(unused_assignments)]` 掩盖 `gpu` 变量初始化赋值从未被读取的事实（句柄只在 init 期用，之后不再消费）— `#[allow(unused_assignments)] let mut gpu: Option<...> = None;` | P3 | 真问题 |
| D1-06 | `src/canvas.rs:25` — `(w*h) as usize` 在 i32 域先相乘，超大 surface 下溢出为负再转 usize，数组长度异常（该模块虽死，仍属渲染链残留缺陷面）— `let n = (w * h) as usize;` | P3 | 真问题 |
| D1-07 | `src/asset.rs:376-385` — 怀疑 CPU `dim` 的 `den=0` 致除零崩溃 — 撤回：两处调用点 den 均为常量 255（`:585`/`:838`），不可达；与 quad.rs:64 的守护差异归 ROUND_01 D1-06 | — | 撤回误报 |
| D1-08 | `src/canvas.rs:1-90` — 整模块 `draw_rgba_to_surface` 零调用点，归 ROUND_01 D1-02 主域 | — | 跨域重复 |
| D1-09 | `src/asset.rs:295` — 怀疑 `Tex::White => unreachable!()` 可达致 panic — 归 ROUND_24 D4-R1（同码已撤回） | — | 跨域重复 |
| D1-10 | `src/render/gpu.rs:375` — `quads.is_empty()` 直接返回 None 致合法空场景误判 GPU 失败，归 ROUND_24 D4-06 主域 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/rust_all.sh:224` — GPU 出屏判据只接受 `jq.wgpu_state3=rendering`；surface 直出屏模式（gpu.rs:159-164 文件 opt-in）写的是 `surface_presented`（wgpu_thread.rs:264），成功却判 FAIL，判据与实现分叉 — `wait_prop jq.wgpu_state3 rendering && log PASS` | P2 | 真问题 |
| D2-02 | `rev64/tools/rust_all.sh:59` — 测试门禁仍只要求"至少一个 test binary 有 ok"，不校验全局测试总数；删掉测试文件仍可绿（ROUND_24 D2-02 持续，regex 已修但总数未校）— `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | P3 | 真问题 |
| D2-03 | `rev64/tools/rust_all.sh:337-339` — 怀疑 loadsave/undotest/replaytest 写 `fail` 被当 PASS — 撤回：ROUND_24 父会话已裁定"条件性结果合法，保留现状"，本轮不重复计 | — | 撤回误报 |
| D2-04 | `rev64/tools/e2e_touch_check.sh:27,55` — 怀疑固定 `sleep 4` 慢设备假 FAIL — 撤回：ROUND_24 D2-08 已记，本轮只登记不重复 | — | 撤回误报 |
| D2-05 | `rev64/tools/rust_all.sh:337-339` — 结果属性非 NONE 即 PASS | — | 跨域重复：归 ROUND_24 D2-01 主域 |
| D2-06 | `rev64/tools/rust_all.sh:173-176` — `wait_prop` 固定 15×1s 无总超时 | — | 跨域重复：归 ROUND_24 D10-05 主域 |
| D2-07 | `rev64/tools/rust_all.sh:188` — 清 hook 文件不清 `jq.<name>_res` | — | 跨域重复：归 ROUND_24 D10-01 主域 |
| D2-08 | `rev64/tools/game_dev_pipeline.sh:152-155` — G6 只验任务书生成不验台账产出 | — | 跨域重复：归 ROUND_24 D2-07 主域 |
| D2-09 | `rev64/tools/e2e_touch_check.sh:32` — `tap 98 1470` 为 900×1600 特化 | — | 跨域重复：归 ROUND_24 D10-04 主域 |
| D2-10 | `rev64/tools/hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 | — | 跨域重复：归 ROUND_24 D6-04 主域 |

## D3 文档一致性（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `src/render/gpu.rs:3-6` — 模块头称"readback 后交 Canvas 显示"，实际出屏走 wgpu_thread.rs:277 的 `native_window_draw`，canvas.rs 已死；文档描述的生产链不存在 — `readback 后交 Canvas 显示` | P3 | 真问题 |
| D3-02 | `src/wgpu_thread.rs:192` — 注释仍称"实际出屏走 asset::compose_board_rgba(CPU) + canvas::draw_rgba_to_surface"，与本函数 :277 的 native_window_draw 相反 — `+ canvas::draw_rgba_to_surface(Java Canvas)` | P3 | 真问题 |
| D3-03 | `src/asset.rs:176` — DrawTarget trait 注释"当前 450×800"，生产以 surfaceFrame 真值（900×1600/1236×2664）调用；450×800 只见于离线测试 — `所有坐标均为画布像素（当前 450×800）` | P3 | 真问题 |
| D3-04 | `src/asset.rs:164` — `ui_anim` 文档注释写"260ms 窗口"，同函数 `WINDOW_MS` 常量为 320，同文件内自相矛盾（ROUND_24 D4-05 记的是 jni.rs 侧，非本行）— `/// 动画强度 0.0..1.0（260ms 窗口内递减）` | P3 | 真问题 |
| D3-05 | `rev64/forward/docs_rs/WGPU_RENDER_DESIGN.md:4` — 怀疑设备 IP 146 与 device.env 152 冲突 — 撤回：ROUND_02 D3-01 已记，非新增 | — | 撤回误报 |
| D3-06 | `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md:64` — 怀疑 revealed 门未同步 — 撤回：ROUND_95 D3-05 已证伪（`db145cfc` 三处同步） | — | 撤回误报 |
| D3-07 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` — 记 8092 行/135 测试（实测 9544/154） | — | 跨域重复：归 ROUND_24 D3-01 主域 |
| D3-08 | `src/save.rs:4` — 模块头强制 revealed=1 与实现相反 | — | 跨域重复：归 ROUND_24 D3-04 主域 |
| D3-09 | `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 AI 催办/输入缓冲 | — | 跨域重复：归 ROUND_24 D3-03 主域 |
| D3-10 | `rev64/forward/docs_rs/INDEX_FORWARD.md:59` — 列 `render_pixel_check.py` 为活跃判据但磁盘无此文件 | — | 跨域重复：归 ROUND_35 D3-05 主域 |

## D4 渲染 GL（7 真 / 1 撤回 / 2 跨域重复）— 本轮主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `src/asset.rs:310,334-335` vs `src/render/gpu.rs:189-191` — **CPU 兜底与 GPU 出屏采样口径分叉**：CPU 逐像素最近邻取源，GPU sampler 用 Linear 双线性；同一场景两路径边缘像素不同（锯齿/模糊），"行为级对齐"仅对 GPU 路径成立 — `最近邻采样 + alpha 混合` / `mag_filter: wgpu::FilterMode::Linear` | P2 | 真问题 |
| D4-02 | `src/asset.rs:612-613` — **BoardBg 拉伸整画布而棋子走 letterbox**：棋盘背景 `blit(...,0,0,w,h)` 非等比铺满，格线/棋子却经 `ViewTransform` 等比居中；20:9 真机（1236×2664）背景与棋子错位（↔F-02 同类，但 BoardBg 位点往轮未单列）— `t.blit(Tex::BoardBg, 0, 0, bw, bh, 0, 0, w, h, ...)` | P2 | 真问题 |
| D4-03 | `src/render/gpu.rs:494-499` — **readback 等待无超时且无 STOP 检查**：`device.poll(Wait{timeout:None})` 在 device lost/驱动卡死时永久阻塞，渲染线程不再检查 `STOP`，OnDestroy 的 stop() 2s 超时后分离线程 → 残留线程仍持 JNIEnv/global ref — `device.poll(wgpu::PollType::Wait { timeout: None })` | P2 | 真问题 |
| D4-04 | `src/log.rs:51-56` — **窗口像素格式未分支**：`buf.format` 不校验即按 RGBA_8888 4B 写，并把 alpha 强制 255 丢弃传入 alpha；若 buffer 为 RGBX/RGB565 则颜色错位/越界，与"支持 RGBA/RGBX"注释承诺不符 — `*bits.add(di + 3) = 255;` | P2 | 真问题 |
| D4-05 | `src/render/gpu.rs:92,246` — **alpha_mode 取 capabilities 首项不校验**：shader 输出非预乘色 + `BlendState::ALPHA_BLENDING`（期望非预乘 src），若首项为 `Premultiplied` 则合成偏暗；无任何判据断言实际 alpha_mode — `alpha_mode: *caps.alpha_modes.first()?` | P2 | 真问题 |
| D4-06 | `src/render/gpu.rs:457-464,512` — **surface 直出屏仍分配 readback buffer**：surface 模式该帧不 copy（`:466` 条件跳过）却仍按 bpr×h 创建 MAP_READ 缓冲，`readback_bytes` 还成了死字段，白耗 GPU 内存 — `self.readback = Some(device.create_buffer(...))` | P3 | 真问题 |
| D4-07 | `src/wgpu_thread.rs:270-278` vs `src/render/gpu.rs:160-166` — **surface 重建后 GPU 侧仍持 init 期旧 window**：每帧重取 ANativeWindow 只用于 offscreen 的 native_window_draw；surface 模式（opt-in）的 `GpuRenderer.surface/window` 从未随新 Surface 重建，present 到失效 window → 黑屏，而属性仍写 `surface_presented` 假绿 — `surface: Some((v.1, v.4))` / `window: if SURFACE_MODE {...Some(win)}` | P2 | 真问题 |
| D4-08 | `src/render/gpu.rs:387-389` — 怀疑 `from_raw_parts(verts.as_ptr(), 0)` 在空 slice 时 UB — 撤回：`:375` 已拒空 quads，每 quad 必产 6 顶点，`Vec::as_ptr` 对非空 vec 返回有效对齐指针，无可复现 UB | — | 撤回误报 |
| D4-09 | `src/wgpu_thread.rs:222-229` — `cached_size` 首帧缓存后尺寸变化不再重读 | — | 跨域重复：归 ROUND_24 D4-01 主域 |
| D4-10 | `src/wgpu_thread.rs:300` — 帧末固定 400ms sleep 短于 320ms 动画窗口，多数闪光在帧间过期 | — | 跨域重复：归 ROUND_69 D4-01 / ROUND_24 D4-07 主域 |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `src/jni.rs:160-171,196-215` — **FX 动画 cell/ms 跨局残留**：4 组 `G_FX_*` 只在打点时写、在 `fx_now_ms()` 窗口自然过期，OnCreate/difficulty_select/restart（ui.rs:252-270）均不清零；若新局在旧局最后一次吃子/翻棋后 320ms 内开始，旧格会闪旧动画（ROUND_69 D9-01 只记 stale AI due，未覆盖 FX）— `static G_FX_CAPTURE ... AtomicI32::new(-1)` 无 reset 调用 | P3 | 真问题 |
| D5-02 | `src/jni.rs:196-215,610-628` — 怀疑 G_FX cell/ms 非配对读是新增 — 撤回：ROUND_26 D1-01 已记四组独立 Release/Acquire 撕裂 | — | 撤回误报 |
| D5-03 | `src/jni.rs:196,204` — 怀疑同归两格时间戳不同步 — 撤回：ROUND_49 D4-02 已记，本轮不重复 | — | 撤回误报 |
| D5-04 | `src/jni.rs:196-215` — FX cell/ms 两次独立原子写 → 归 ROUND_26 D1-01 | — | 跨域重复 |
| D5-05 | `src/asset.rs:127-141` — 13 个 Relaxed FX 原子无配对快照 → 归 ROUND_26 D1-02 | — | 跨域重复 |
| D5-06 | `src/asset.rs:164` — 260ms 注释 vs 320ms 常量 → 归 ROUND_24 D4-05 族（本轮 D3-04 记同文件新位点） | — | 跨域重复 |
| D5-07 | `src/ui.rs:183,277` — difficulty_select/restart 无条件重置 cfg → 归 ROUND_95 D5-03 主域 | — | 跨域重复 |
| D5-08 | `src/jni.rs:190-192,947-953` — `ai_force_due` 最短下一 tick 落子 < 320ms 动画窗口 → 归 ROUND_24 D5-05（父会话判既定取舍） | — | 跨域重复 |
| D5-09 | `src/gametest.rs:75-106` — 60 局全和棋、胜/困毙分支零覆盖 → 归 ROUND_24 D5-03 主域 | — | 跨域重复 |
| D5-10 | `src/rules.rs:245-250` — 大本营第二道门 revealed 已补 → 归 ROUND_24 D5-01（↔已修） | — | 跨域重复 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/rebuild_rust_apk.sh:96-100` — **验签在覆盖基准产物之后**：`mv -f "$ALIGNED" "$OUTAPK"` 先覆盖 dist/phase_rs_rust.apk，随后才 `apksigner verify`；验签失败虽 exit 1，但错误 APK 已写入交付路径并破坏 MANIFEST/INDEX 哈希一致性，需靠下一步门禁才能发现 — `mv -f "$ALIGNED" "$OUTAPK"` 在 verify 之前 | P3 | 真问题 |
| D6-02 | `rev64/tools/rebuild_rust_apk.sh:87` — 怀疑 BAD_STORE 校验漏 .png/.dex — 撤回：ROUND_54 D2-04 已记并归其主域 | — | 撤回误报 |
| D6-03 | `rev64/tools/rebuild_rust_apk.sh:87` — 怀疑 unzip 失败被当 PASS — 撤回：ROUND_75 D6-04 已记 | — | 撤回误报 |
| D6-04 | `rev64/tools/rebuild_rust_apk.sh:79` — zipalign 回退 rc 未查 → 归 ROUND_75 D6-01 | — | 跨域重复 |
| D6-05 | `rev64/tools/rebuild_rust_apk.sh:77` — 注释 16k 对齐 vs 命令 4MiB → 归 ROUND_58 D3-05 | — | 跨域重复 |
| D6-06 | `rev64/tools/rebuild_rust_apk.sh:74-76` — 全量 spak_res 拷贝与 refs 清单口径分叉 → 归 ROUND_24 D6-02 | — | 跨域重复 |
| D6-07 | `dist/MANIFEST.md:17` — 64 位 so 基准仍指 C 参考树 → 归 ROUND_24 D6-01 | — | 跨域重复 |
| D6-08 | `rev64/tools/hash_baseline_consistency_check.py:66-80` — phase0/1/2 哈希从不实算 → 归 ROUND_24 D6-04 | — | 跨域重复 |
| D6-09 | `rev64/tools/build_phases.sh:89-108` — 按 refs 注入与 Rust APK 全量口径分叉 → 归 ROUND_24 D6-03 | — | 跨域重复 |
| D6-10 | `rev64/tools/rebuild_rust_apk.sh:96` — 覆盖后无原子 rename/temp 校验 → 同 D6-01 主域，本域登记 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 2 撤回 / 8 跨域重复）

> 本域本轮**未发现可复现的新增真问题**，如实记少、不把重复项硬标为新问题。

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `src/render/gpu.rs:159` — 怀疑 `/data/local/tmp/jq_wgpu_surface` 文件开关为新增 — 撤回：ROUND_01 D4-04 起持续记录 | — | 撤回误报 |
| D7-02 | `src/render/gpu.rs:431-433` — 怀疑清屏色"对齐 C glClearColor"措辞违反纯正向纪律 — 撤回：C 正向参考树属合法事实源参照（AGENTS），且清屏色为自主设计，不构成逆向依赖 | — | 撤回误报 |
| D7-03 | `src/render/gpu.rs:159` — 文件 opt-in 决定生产渲染路径 | — | 跨域重复：归 ROUND_01 D4-04 主域 |
| D7-04 | `src/render/gpu.rs:517-541` — `tex_sizes.get(&q.tex)?` 缺预热整帧丢弃 → 归 ROUND_03 D4-05 主域 | — | 跨域重复 |
| D7-05 | `src/asset.rs:612-613` — BoardBg 两套几何 → 归本轮 D4-02 主域 | — | 跨域重复 |
| D7-06 | `src/render/gpu.rs:189-191` vs `src/asset.rs:310` — CPU/GPU 采样口径分叉 → 归本轮 D4-01 主域 | — | 跨域重复 |
| D7-07 | `src/render/gpu.rs:525` — NDC 直映射 vs ViewTransform 真值源 → 与 D4-02 同源，归其主域 | — | 跨域重复 |
| D7-08 | `src/render/quad.rs:62-69` — `alpha=1-num/den` 未 clamp → 归 ROUND_01 D1-07 主域 | — | 跨域重复 |
| D7-09 | `src/asset.rs:527-539` — `text_rows` 中心语义 → 归 FIX_QUEUE F-01（↔已修） | — | 跨域重复 |
| D7-10 | `src/render/gpu.rs:546-556` — ALL_TEX 人工同步靠注释纪律 → 归 ROUND_11 W-02（已有门禁测试） | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` + `ROUND_ANGLES.md:1` — 两份子代理纪律/视角文件仍处未跟踪状态（`git status --short` 显示 `??`），不入版本库；新 clone 后本轮审计纪律与视角分配无版本化依据 — `?? .../SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-02 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md:3` — 视角表宣称 99 轮编排，但审计台账大量轮次文件（含本轮 91）处于未跟踪状态，未入库前无法按轮次版本化追溯 — `# 对抗审计轮次—视角轮换表（ROUND 25–99）` | P3 | 真问题 |
| D8-03 | `rev64/forward/audit/pipeline/ROUND_91.md:1` — 怀疑本轮有生产代码改动 — 撤回：仅写本台账，src_rs_rust/ 干净 | — | 撤回误报 |
| D8-04 | `rev64/forward/audit/pipeline/ROUND_91.md:1` — 怀疑本子代理执行了 add/commit — 撤回：全程只读 + 仅写 ROUND_91.md | — | 撤回误报 |
| D8-05 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` — 规模/测试数漂移 | — | 跨域重复：归 ROUND_24 D3-01 主域 |
| D8-06 | `.git/hooks/pre-commit:3` — 只校三处哈希 | — | 跨域重复：归 ROUND_24 D8-01 主域 |
| D8-07 | `rev64/tools/install_hooks.sh:1` — clone 后需手装钩子 | — | 跨域重复：归 ROUND_24 D8-02 主域 |
| D8-08 | `rev64/forward/audit/pipeline/FIX_QUEUE.md:37` — F-14 音效持久化长期悬置 | — | 跨域重复：归 ROUND_95 D8-02 主域 |
| D8-09 | `rev64/forward/audit/pipeline/ROUND_95.md:8` — git 卫生域同型（未跟踪纪律文件/轮次缺号） | — | 跨域重复：归 ROUND_95 D8 主域 |
| D8-10 | `dist/MANIFEST.md:17` — so 基准指向 C 参考树 | — | 跨域重复：归 ROUND_24 D6-01 主域 |

## D9 正向业务对齐（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `src/asset.rs:699-700` — **暗棋空格无选中反馈**：选中框仅 `!c.is_empty()` 时画；暗棋玩家点未翻暗子作翻棋目标时该格"非空但 hidden"，而空格落点无反馈，配合同归两格全空动画，用户难判断本次点击是否被登记（同族 ROUND_24 D4-04，但暗棋落点场景往轮未单列）— `if !c.is_empty() && (ui_sel()==Some(cell_idx) || ui_pending()==Some(cell_idx))` | P3 | 真问题 |
| D9-02 | `src/asset.rs:645-655` — 怀疑吃子动画画在 `continue` 之后永不可见 — 撤回：ROUND 2026-11-24 已修，动画在 :710 的 `continue` 之前绘制 | — | 撤回误报 |
| D9-03 | `src/asset.rs:400-401` — 怀疑 hidden 子 CPU 走 PieceFront 而 GPU 走 PieceBack 致暗棋两路径不一致 — 撤回：`texture_rgba` 两变体同指 ATLAS_CACHE（:251），仅底部 3px 裁剪方式不同（uv_h vs alpha），语义等价 | — | 撤回误报 |
| D9-04 | `src/asset.rs:700` — 空格无选中框 → 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D9-05 | `src/asset.rs:620-722` — 全屏弹窗保留棋子（2026-11-24 修复）正面对账，无新增 | — | 跨域重复：↔已修，本轮登记 |
| D9-06 | `src/asset.rs:585,838` — 遮罩 dim 65%/55% 两处魔数 → 归 D1-07 家族 | — | 跨域重复 |
| D9-07 | `src/asset.rs:639-643` — 棋子 0.59×0.82 间隙比例 → 归 UI_AUTONOMOUS_DESIGN / 往轮几何对齐 | — | 跨域重复 |
| D9-08 | `src/asset.rs:546-573` — 3 小按钮+房子绘制与 2 大按钮业务分流 → 归 FIX_QUEUE F-03（↔已修） | — | 跨域重复 |
| D9-09 | `src/asset.rs:717-722` — 军旗 rank12 切片 r_idx=11 → 往轮棋子图集切片口径已核，无新增 | — | 跨域重复 |
| D9-10 | `src/asset.rs:1000-1032` — 对局信息弹窗文字/按钮几何 → 归 UI_COMPARE 已有比对 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 2 撤回 / 5 跨域重复 / 2 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/rust_all.sh:220-224` — 设备判据把 `jq.gpu_state=render_ok` 与 `jq.wgpu_state3=rendering` 并列为出屏成功；surface 模式成功路径写 `surface_presented`（wgpu_thread.rs:264）且 `jq.gpu_state=render_ok`（gpu.rs:490），两属性组合从未被判据覆盖 — `wait_prop jq.wgpu_state3 rendering` | P3 | 真问题（只读静态分析，未连设备） |
| D10-02 | 怀疑设备 `jq.render_size` 与 `wm size` 仍漂移 — 撤回：rust_all.sh:255-257 已用 surfaceFrame 兜底口径，`jq.graph_size=NONE` 属已知 smali 断裂不参与判据 | — | 撤回误报 |
| D10-03 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:8` — 怀疑本轮物理设备可达 — 撤回：指令明令禁连 adb/设备，仅静态分析 | — | 撤回误报 |
| D10-04 | `src/wgpu_thread.rs:222-229` — cached_size 首帧缓存 → 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D10-05 | `src/render/gpu.rs:159` — opt-in 文件残留改变渲染路径 → 归 ROUND_01 D10-05 主域 | — | 跨域重复 |
| D10-06 | `src/log.rs:70` — setprop 每次写私有目录探针文件 → 归 ROUND_24 D1-05 主域 | — | 跨域重复 |
| D10-07 | `rev64/tools/real_device.sh:1` — 真机路线清 hook 不清 `_res` → 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-08 | `rev64/tools/e2e_touch_check.sh:12` — `prop()` 无 adb_ensure 自愈 → 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-09 | `src/render/gpu.rs:392-401` — 未开域：surface 重建/旋屏后 `get_current_texture` 与 reconfigure 的真机像素级验证，本轮禁连设备 | — | 未开域 |
| D10-10 | `src/wgpu_thread.rs:270-282` — 未开域：swap/present 后画面铺满无黑边的真机截图判据，本轮禁连设备 | — | 未开域 |

---

## 核验结论

1. **清屏/blend 真生效吗？** —— 静态可读：`gpu.rs:431-433` 清黑 a=1，`gpu.rs:246` 配 `ALPHA_BLENDING`，WGSL `:45-48` 输出非预乘色；但 **alpha_mode 未校验**（D4-05）且 **CPU 兜底采样口径与 GPU 分叉**（D4-01），"blend 真生效"只有 GPU 单路径的注释自证，无跨路径像素判据。
2. **批处理正确吗？** —— `quad.rs:29-40` 按连续同纹理分组、保持图层顺序、顶点 slice 偏移与 `build_vertices` 的 6 顶点/quad 一致；未发现越界或顺序错。`gpu.rs:512` 的 `readback_bytes` 是死字段（D1-03），surface 模式仍分配读回缓冲（D4-06）。
3. **surface/尺寸/swap 自洽吗？** —— **不自洽**：`cached_size` 首帧后不刷新（D4-09 跨域）、surface 模式持有 init 期旧 window 不随重建更新（D4-07）、`device.poll` 无超时可永久阻塞（D4-03）、`setBuffersGeometry` rc/format 不校验（D1-01/D1-02/D4-04）。
4. **判据能检出上述失败吗？** —— 不能：设备门禁只认 `rendering`（D2-01/D10-01），surface 成功写 `surface_presented` 反被判 FAIL；测试总数不校（D2-02）。
5. **文档与实现一致吗？** —— 不一致：gpu.rs 模块头/wgpu_thread.rs:192 仍描述 Canvas 路径（D3-01/02），asset.rs:176 仍写 450×800（D3-03），ui_anim 260/320 同文件漂移（D3-04）。
6. **重复纪律** —— 渲染管线是 91 轮高频域，`cached_size`/400ms/FX 原子/文件 opt-in 等 55 条按往轮主域登记为跨域重复，未计入新增真问题；D7 无新增真问题如实记 0。

## Top P0

本轮无 P0（纯静态审计，未连设备、未跑像素级判据，无精确实测证据）。最高优先级 P2 候选：

1. **D4-03** `gpu.rs:494-499` — readback 等待无超时 + 无 STOP 检查，可致渲染线程永久阻塞 / OnDestroy ANR。
2. **D4-07** `gpu.rs:160-166` + `wgpu_thread.rs:270-282` — surface 重建后 GPU 仍持旧 window，present 失效且属性假绿。
3. **D4-01** `asset.rs:310` vs `gpu.rs:189` — CPU/GPU 采样口径分叉，兜底路径与 GPU 出屏像素不一致。
4. **D2-01** `rust_all.sh:224` — 判据只认 `rendering`，surface 成功写 `surface_presented` 被判 FAIL。
5. **D4-02** `asset.rs:612-613` — BoardBg 拉伸与棋子 letterbox 两套几何，20:9 屏错位。

候选总数=100，真问题=25/撤回=18/跨域重复=55/未开域=2。
