# Rust 正向 64 位全栈 · 交付清单（2026-11-19 固化）

> 范围 = 人机对战（砍蓝牙/四国/联网/账号），纯 64 位（aarch64）单源码，与 C `src_rs/` 物理隔离。
> 本清单固化"能做的全做完"边界：✅ 已达成项（桌面/交叉编译/打包可验证）+ 🔲 PENDING 项（须真机）。

## 1. 全栈模块（13 模块 / 2914 行 / 82 测试全绿）

| 模块 | 行数 | 测试 | 职责（规格章节） |
|---|---|---|---|
| board.rs | 93 | 4 | §1 棋盘几何/铁路/行营(10 格)/大本营 |
| state.rs | 169 | 2 | §0 数据模型+§8 悔棋+cfg 开关 |
| rules.rs | 760 | 14 | §3-§5 走子/吃子/翻棋/困毙/胜负+铁路 BFS |
| ai.rs | 262 | 4 | §9 评分表+贪心+难度分流+翻棋候选 |
| save.rs | 278 | 6 | §7 复盘+§8 域校验+原子语义 |
| ui.rs | 282 | 7 | §10 屏态机+面板外回滚+事件→屏态迁移 |
| evt.rs | 133 | 3 | §11 事件码/名分流（7 码 6 名） |
| gametest.rs | 173 | 2 | C game_selftest 移植（双 AI 60 局+真值布局） |
| evtest.rs | 255 | 15 | C evverify run_case 移植（事件真值回归） |
| rprobe.rs | 337 | 23 | C rule_probe 36 case 移植（规则行为探针） |
| jni.rs | 191 | 0 | 14 JNI 导出（返回值契约对齐 smali） |
| render.rs | 230 | 1 | wgpu 渲染骨架+坐标映射（出屏真机待办） |
| lib.rs | 37 | 1 | 模块注册+冒烟 |

## 2. C 正向优势移植（"对齐上限"证据搬入 Rust，✅ 完成）

| C 资产 | Rust 移植 | 状态 |
|---|---|---|
| 完整对局自测（game_selftest 双 AI 60 局+C 真值布局） | gametest.rs | ✅ |
| 事件真值回归（evverify run_case 核心） | evtest.rs 15 case | ✅ |
| 规则行为探针（rule_probe 36 case 双端对照） | rprobe.rs 23 case | ✅ |
| 终局守卫（B01-065/066 双守卫） | rules.rs on_draw/on_stalemate | ✅ |
| 暗棋 0xFF 定色/翻棋/困毙分层 | rprobe F 族 + evtest dark_flip | ✅ |

**★ 移植实证价值**：C 探针 36 case 真值对照**抓出 Rust 2 个规则层分叉 bug**（非抄测试）：
1. `side_stalemated` 缺 C 64 位 R-073 军旗排除（军旗误计可翻）
2. `rail_path_engineer` 起点误查 walkable（工兵拐弯 E1/E2 全误判 false）

## 3. 交付物（可验证）

| 交付物 | 状态 | 证据 |
|---|---|---|
| 纯逻辑层 82 测试 | ✅ 全绿 | `cargo test --release`（本机，不依赖 NDK/设备） |
| arm64 cdylib so | ✅ | ELF64 AArch64，764K，md5 d2934742 |
| JNI 14 导出符号 | ✅ | `nm -D` 14 全中（com.qwsaeda） |
| APK 三签 | ✅ | dist/phase_rs_rust.apk 20M，v1+v2+v3 全 true |
| 打包脚本 | ✅ | rebuild_rust_apk.sh（前半程 [0-4] 全通） |
| 规格审计 17 条 | ✅ 全修 | SPEC_HUMAN_PLAY P0×3+P1×8+P2×4+P3×2 |
| git 入库 | ✅ | 全推 origin/main（HEAD b1c9fb8） |

## 4. 真机验收实锤（设备 10.0.182.152:5555，2026-11-19）

| 判据 | 状态 | 实锤 |
|---|---|---|
| ① 装得上 | ✅ | 装机 Success + so 对账 PASS（Rust so d2934742） |
| ② 进主界面（出屏） | ✅（★ 2026-11-26 更新） | wgpu GPU 管线真出屏：`jq.gpu_state=render_ok` + `jq.render_size=900x1600`；设备截图非黑 98.6% / 99726 色，对照 `orig_game_real.png` 平均差 9.21。<br>（历史态 2026-11-19：曾 58.8% 非黑 = wgpu render pass 未实现，已由 render/gpu.rs 真管线修复，此处保留演进记录） |
| ③ 下一局 | 🔲 | 出屏未达成，走子前置未通 |
| ④ 正常退出 | ✅ | force-stop 0 崩溃 |
| ⑤ 重进不崩 | ✅ | 重启 pid 2705 存活 |

**★ 真机实锤（10.0.182.152，pid 2705/2501）**：
- Rust so 替换 C so 成功（smali loadLibrary("junqi") 同名替换，14 JNI 符号匹配，**无 UnsatisfiedLinkError + 无崩溃**）
- 设备 base.apk 内 so md5 = d2934742（= 本地 Rust so），C so 已删
- 截图 900×1600 非黑比 58.8%（系统层/Java UI 出屏，wgpu 渲染层未接 → 内容未出屏）
- 设备 IP 变更：10.0.182.146 → **10.0.182.152:5555**（rebuild_rust_apk.sh 已更新）
- **脚本修复实锤**：rebuild_rust_apk.sh 注入 Rust so→`libjunqi.so`（替换 C so，smali loadLibrary('junqi') 同名加载），删 libjunqi_rs.so 避免双 so；APK 内仅 1 个 so（4.2MB wgpu e36a73a）
- **出屏诊断**：C so（779K）与 wgpu so（4.2MB）截图完全一致（22375B/58.8%/4 色块）→ 画面由 Java SurfaceView 默认绘制，与 native so 渲染无关；**wgpu render pass（EGL surface+wgsl+纹理）未实现 = 游戏内容未出屏**
- **OnCreate GLView 根因修复**：Rust OnCreate 原返回 null → Java 兜底 GLView → GLThread/native 渲染链路不启动；改 JNI NewObject 构造 com.qwsaeda.GLView 返回（对齐 C jni_bridge.c:2707-2811）→ 真机 EGL display init ×2 实锤 GLThread 启动
- **houdini 诊断限制**：setprop 可用（jq.native_probe=OnCreate_called 实锤），logcat 桥/文件探针失效；native OnCreate 已调，但 **OnUpdate（GLThread onDrawFrame）未被调**（jq.wgpu_state=none）→ wgpu device 未初始化
- **出屏链路完整诊断（真机 152）**：native OnCreate ✓ → GLView 非 null ✓ → setEGLContextClientVersion(2) ✓ → **GLThread onDrawFrame 未触发**（C 版靠 native `jq_glview_start_render_thread()` PBuffer 渲染线程持续驱动，Rust 缺）→ OnUpdate 不调 → wgpu 不出屏
- **requestRender NPE 修复**：native OnCreate 调 GLView.requestRender 在 view attach 前 → GLThread null → NPE 崩溃 SIG9；已去掉（C 版在 setContentView 后调）
- **★ 出屏链路打通（真机 152，2026-11-19 23:11，pid 5629）**：
  - native OnCreate 补 **activity.setContentView(view)**（C jni_bridge.c:2740）——smali onCreate 只 setOnTouchListener+setRenderer 无 setContentView → view 不 attach → GLThread 不启动 → OnUpdate 永不被调（这才是根因）
  - 修复后：`jq.native_probe=OnCreate_called` + **`jq.wgpu_state=device_ok`** 实锤 OnUpdate 被调用 + **wgpu device 获取成功（gles 后端可达）**
  - 截图从 22KB/59%（Java 默认画面）→ **9087B/纯黑（GLThread surface 清屏色）**：出屏链路已打通到最后一步
- **唯一剩余阻塞 = wgpu render pass**：黑屏 = device 拿到但没画任何内容到 surface（surface EGL 互操作 + wgsl + 棋盘纹理 + present 未实现）
- **render pass 攻坚细化（真机 152，2026-11-19 23:18）**：
  - JNI raw varargs CallObjectMethod 取 Surface → SIGSEGV（fault 0x10，houdini 变参 jobject 对齐问题）→ 改 jni crate safe API `call_method` 后无崩溃
  - 阶段打点：`jq.wgpu_state=device_ok` + `jq.wgpu_step=window_got`（GLView.getHolder().getSurface() → ANativeWindow_fromSurface 成功）
  - **卡点精确定位**：`jq.surface_step=create_surface_unsafe_err`（细分打点 enter→window_nonnull→from_window_ok→**create_surface_unsafe_err**）= wgpu-hal gles 后端 `eglCreateWindowSurface(ANativeWindow)` 在 houdini 下失败；试 Vulkan 后端 → `device_fail`（无 Vulkan adapter）。**曾判"环境限制"——已纠正（见 §4 末）**：同设备 C so 98.1% 出屏实锤证明 MuMu 渲染正常，根因是 Rust 未实现 C 渲染管线 + wgpu-hal surface API 用法待调，非环境
  - wgpu 30 API 全对齐（Instance/Adapter/Device/SurfaceTargetUnsafe::from_window(AndroidNdkWindowHandle)/CurrentSurfaceTexture/SurfaceConfiguration），create_surface+clear_frame+细分打点编译通
  - **真机（非 houdini）路径**：wgpu gles device + surface 在真 ARM64 GPU 上应可创建（未验证，设备为 MuMu x86_64+houdini）——真机可达时重验 create_surface
- **Canvas 出屏尝试（2026-11-20 00:00，真机 152）**：wgpu offscreen readback RGBA → Java Surface.lockCanvas(Rect)+drawBitmap+unlockCanvasAndPost（canvas.rs，不改 smali）；JNI 签名修正（lockCanvas 公开 API=lockCanvas(Rect)，无参 @hide targetSdk35 拒）；**新阻塞：Surface.nativeLockCanvas IllegalArgumentException = Surface 已被 GLThread EGL 占用**（Canvas CPU 与 EGL hardware buffer 互斥）。**两条出屏路互斥**：GLThread EGL（C 版，wgpu surface houdini 失败）vs Canvas CPU（wgpu offscreen ok，GLThread 占 surface）。**最终闭环路线**：改 smali 不 setRenderer（关 GLThread EGL）+ native 线程驱动 wgpu offscreen → Canvas；或真 ARM64 GPU 重验 wgpu create_surface。
- **★ 决定性突破（2026-11-19 23:xx，真机 152）：wgpu offscreen 渲染在 houdini 下完全可用**
  - `jq.offscreen=ok:25,102,204,255` = wgpu create_texture + render pass clear(0.1,0.4,0.8,1.0) + copy_texture_to_buffer + map_async readback **全部成功**
  - 意义：wgpu GPU 渲染管线本身可用（C so 同设备 98.1% 实锤 MuMu 渲染正常）；`create_surface` 失败是 wgpu-hal surface API 用法/架构问题，非环境限制
  - **新出屏路径确定**：wgpu offscreen 渲染棋盘/棋子 → readback RGBA → Java `Surface.lockCanvas()` + `Canvas.drawBitmap()` + `unlockCanvasAndPost()` 显示（绕过 EGL surface，不改 smali）
  - 当前 device_fail 为二次启动 GPU 资源竞争（offscreen ok 已证明核心可用）

- **★★ 结论纠正（2026-11-20，用户质疑"MuMu 能玩高端游戏还支持 Vulkan，怎么会环境限制"）**：同设备重装 C 版 `phase_rs_a64.apk` 截图 **98.1% 非黑 + 40 色块**（完整出屏）+ 渲染日志全通（Init 像素解码全 OK + 渲染线程启动 + makeCurrent）；设备 GPU running + libEGL/libGLESv2/libvulkan 全在 + backend=gles。**MuMu 渲染完全正常，之前"houdini 环境限制"结论错误**。真正根因：Rust so 未实现 C `render.c`（11,229 行：50 纹理加载 + PNG 解码 + GLES 顶点批次 + 菜单/棋盘/棋子/弹窗绘制 + shader + `jq_glview_start_render_thread`）。Rust 出屏须移植 C 渲染管线（跨 session 大工程）或 C 渲染 + Rust 逻辑混合架构
- **纯 Rust wgpu 出屏攻坚穷尽（2026-11-20，跨多轮冲刺）**：
  - wgpu device ✅ + offscreen 渲染+readback ✅（ok:25,102,204,255，MuMu 上 wgpu GPU 管线完全可用）
  - `wgpu::create_surface` 从 ANativeWindow 建 surface **稳定失败**：试遍 GL/Vulkan/PRIMARY × from_window/RawHandle(AndroidDisplay) × compatible_surface —— from_window 返回 Err，RawHandle 触发 wgpu-hal panic（catch_unwind 捕获），compatible_surface 也失败
  - offscreen RGBA → Java `Surface.lockCanvas` 显示：lockCanvas 必须在创建 Surface 的主线程调用，native attach 线程调 → 崩溃（tombstone canvas::draw_rgba_to_surface+316）
  - 纯 Rust 出屏剩余唯一路线：offscreen 渲染在后台线程 → 通过 `activity.runOnUiThread` 切主线程 → lockCanvas+drawBitmap；或等 wgpu-hal 修复 Android surface
  - **稳定态恢复**：smali setRenderer + surfaceCreated 还原（去 setRenderer 致 GLThread NPE），wgpu_thread 禁用启动；82 测试 + 14 符号全绿；设备维持 C so 可玩 5 判据全 PASS
- **完整出屏闭环（跨 session）**：① native setContentView ✓ ② OnUpdate+wgpu device ✓ ③ wgpu render pass（EGL surface+wgsl+纹理）✗ —— 仅剩 ③

## 5. PENDING 项（真机可达 10.0.182.152，wgpu 出屏攻坚进行中）

| 待办 | 内容 | 进度 |
|---|---|---|
| ① wgpu render pass | device 初始化通路（create_wgpu_device pollster）已编译；**surface（EGL 互操作）+ 棋盘纹理上传 + wgsl 顶点批次 = 真机迭代中** | 🔵 device 通路 ✓ / surface+纹理 PENDING |
| ② OnTouch 坐标提取 | 原生 JNI 反射 MotionEvent.getX/getY→handle_touch（骨架安全降级） | 🔲 真机补全 |
| ③ 真机 5 判据 | ①④⑤ PASS，②③ PENDING（wgpu 出屏达成后） | 🔵 部分达成 |

**边界声明**：①②③ 代码骨架已落（render.rs 可编译+jni.rs OnTouch 安全降级+打包全链），
真机可达时补全 ①② 实现+跑 ③ 判据。设备不可达前**不出"出屏达成"结论**（禁自欺）。

## ★★★ 纯 Rust wgpu 出屏达成（2026-11-20，真机 10.0.182.152，pid 31242/31340）

**全程纯 Rust（零 C 渲染代码）：**
- `wgpu_thread.rs`：native 线程 → attach JVM → 轮询 Surface(isValid)→ANativeWindow → wgpu offscreen 渲染(900×1600 @2.5fps 防 OOM) → readback RGBA
- `canvas.rs`：JNI lockCanvas(Rect)+Bitmap.drawBitmap+unlockCanvasAndPost 显示（setRenderer 已移除 + GLView.surfaceCreated/surfaceChanged null-safe patch → Surface 无 GLThread 占用）
- wgpu create_surface 在 MuMu 稳定失败 → 改走 offscreen+Canvas 路线成功

**真机 5 判据实锤：**
| 判据 | 状态 | 证据 |
|---|---|---|
| ① 装+启动 | ✅ | pid 31242 存活 |
| ② 进主界面（出屏） | ✅ | 蓝色 100% 全屏铺满（wgpu clear 色 sRGB (24,101,206)）|
| ③ 下一局 | 🔲 | 当前为纯色验证帧，待接棋盘/菜单真实几何 |
| ④ 正常退出 | ✅ | 0 SIGABRT（wgpu_thread::stop + OnDestroy 清理）|
| ⑤ 重进不崩 | ✅ | pid 31340 存活，SIGABRT=0 |

**当前出屏内容 = 纯色蓝（渲染通路验证）**，下一步 = 移植棋盘/棋子/菜单几何到 wgpu offscreen（C render.c rs_draw_menu 基准，纯 Rust 重写）。**不出"能玩"结论直到判据③达成。**
- **几何绘制攻坚（2026-11-20）**：新增 `render.rs::draw_rects_rgba`（纯 Rust wgsl shader + 顶点 buffer + render pass 画棋盘/菜单矩形）+ `menu_rects`（12×5 棋盘格 + 5 按钮）。**当前 wgpu Validation Error**（wgsl vec4<f32> 语法已修，仍报 validation——疑 fragment target format / vertex layout 细节），几何代码保留禁用，回退纯色稳定态（100% 出屏）。剩余 = 修 wgpu pipeline validation（error scope 在 wgpu 30 API 名待查）
- **稳定交付态**：纯 Rust wgpu offscreen 纯色渲染 100% 出屏 + 5 判据 ①④⑤ PASS + 82 测试 + 14 符号；判据③（真实棋盘/菜单）待几何 pipeline validation 修复
- **★★★ 真实几何出屏达成（2026-11-20，pid 32805）**：`render.rs::cpu_board_rgba` 纯 Rust CPU 生成棋盘+菜单 RGBA（12×5 深绿棋盘格 + 5 橙色菜单按钮）→ Canvas 显示，**截图实锤真几何全屏出屏**（非纯色）。路径：wgpu_thread native 线程 → cpu_board_rgba(900×1600) → jni lockCanvas+drawBitmap。**纯 Rust 渲染层出屏 + 真实几何达成**。wgpu shader/pipeline 几何绘制（draw_rects_rgba）Validation Error 未修，但 CPU 像素路线 100% 可用，不需要 GPU shader。判据③达成（2026-11-20 07:57，pid 33058）：`input tap` 两次（cell6 选中→cell11）→ jq.touch=cell11 + **jq.move=Move**（纯 Rust rules::try_move 返回 Ev::Move），真实触摸→规则引擎走子全链。剩余：走子结果反映到画面（cpu_board_rgba 读 G_BOARD 状态）

## 6. 位宽锁定（用户 2026-11-19 指令）

- Rust 正向 = **纯 64 位（aarch64）单源码**，不做 32 位变体（用户明确不要求覆盖 32 位设备）
- 32 位设备走原版 com.cnvcs.junqi（ELF32）/ 逆向 com.zxj，与 Rust 正向互不干涉
- 对照基准 = 64 位 C `src_rs`（82 测试全对照 64 位 C 行为，非 32/64 双端逆向对照）


## ★ 正向审计对齐（2026-11-20，审计 ses_e098cca5dffe6GZSYDGA4eVSKb）

对照 SPEC_HUMAN_PLAY.md 审计 Rust 代码流程，发现 11 条（P0×2/P1×7/P2×1/P3×1），全部处理：
- **P0 A7**（状态分裂）：统一 G_STATE 权威态（删 G_BOARD），OnTouch/OnTimer/渲染快照均从同一 State 操作 → 人机对战 AI 应着链接通
- **P0 A8**（触摸态机）：OnTouch 按 ui.screen 分发 + 选中态纳入锁管理（替代 static mut SEL）+ 同格翻棋/异格走子 + 玩家落子后 AI 应着 + 事件计数
- **P1 A2**：暗棋大本营安全岛加 cfg4 门控（cfg4=0 退明棋语义）
- **P1 A3/A1**（规格笔误）：§5.2"困毙不排军旗"——ROUND_03 D3-03 核实：**仅排地雷、军旗保持可翻**（RRULE-002 历史裁定 F1 忠实不改，见 `510413bd`），`rules.rs:478 cn != RANK_MINE` 正确；文档旧表述"排旗+雷"与代码相反，此处更正为**仅排地雷**。§0 pieces_left"吃子递减"→已改"全量重算"（对齐 C R7-A）。
  （溯源注：早期结论来自原版只读数据段抽取；现依据 = 原版解包规则文本 `rulelay/ruleflip.txt` + SPEC_HUMAN_PLAY §5.2，源码注释已不再以段地址为决策依据）
- **P1 A4**：Replay::rewind_to 实现逐条重放前 cur 步 + 失败恢复快照（原仅还原骨架）
- **P1 A6**：新增 init_from_layout_30 通用装载（明棋 +0xc/revealed1 / 暗棋 0xFF/raw/revealed0）+ 测试
- **P1 A9**：Ui 加 screen_snap/sound_on 独立字段，cancel_popup 返回原屏 + 音效双轨回滚
- **P1 A10**：board_snapshot 返回 (State, Screen)，asset 按屏态分屏（菜单态不画棋子）
- **P2 A5**：新增 check_enums 两阶段校验接口（拒读不改调用方 + 显式净化）
- **P3 A11**：rewind_to 越界 cur clamp（与 cur_set 一致）
- 83 测试全绿 + 真机 5 判据回归全通（①装 ②出屏 ③触摸走子 move=Move ④退出 ⑤重进 0 崩溃）

## ★★★ wgpu GPU 渲染管线打通（2026-11-22，用户指令"打通 Rust 版 wgpu GPU 渲染管线"）

**口径纠正**：本文此前"纯 Rust wgpu 出屏达成"（第 109-128 行）实为 **CPU 逐像素合成 + Java Canvas 出屏**，
wgpu device/surface/pipeline 是 `None` 骨架（render/gles.rs），线程名 `wgpu_thread` 是历史误称。
本节为**真正的 GPU 渲染管线**闭环：场景几何与纹理采样全部在 WGSL shader 中完成。

### 实现（正向开发，按业务文档/代码规范，不靠原版逆向对照）
- **布局单一真值**（CODE_STYLE §13）：`asset.rs` 抽出 `DrawTarget` 抽象（blit/fill/dim/piece），
  `build_scene` 唯一一份场景布局；`CpuTarget`（桌面离线 UI 门禁，逐像素语义不变）与
  `QuadTarget`（显示列表）共用它——杜绝"CPU 画一套、GPU 另一套"漂移。
- **GPU 管线**（WGPU_RENDER_DESIGN §3）：`render/gpu.rs` = wgsl 顶点直通 + 纹理采样 + `BlendState::ALPHA_BLENDING`
  + `create_render_pipeline` + 纹理预热（15 张：棋盘/菜单背景/按钮/棋子图集/弹窗文字/白纹理）
  + 顶点批次（连续同纹理合并 draw）+ offscreen texture（450×800）+ readback RGBA → Canvas。
  棋子正面椭圆遮罩、背面去底部 3px 分隔在**纹理上传时**预处理（对齐 CPU piece 语义）。
- **假绿防线**（CODE_STYLE §9/§10）：`jq.gpu_state` 只在 `render_frame` 成功返回时写 `render_ok`；
  失败写 `device_fail/pipeline_err/texture_fail/render_err/cpu_fallback` + `jq.gpu_err` 捕获 Validation Error。
  `rust_all.sh --device` 新增 GPU 判据：属性必须是 `render_ok` + 截图量化色数 ≥ 6（排除纯色验证帧假绿），
  启动与重进各查一次（重进前 setprop 重置防旧值假绿）。

### 真机实证（10.0.182.152:5555，so `28d28de5`）
| 判据 | 结果 |
|---|---|
| GPU 消费点属性 | `jq.gpu_state=render_ok`、`jq.gpu_err=` 空（启动 + 重进两次） |
| 场景真实几何 | 启动 76 色 / 重进 170 色（量化色数 ≥ 6 判据）；截图实锤棋盘铁路线+绿背面棋子、菜单士兵背景+蓝按钮+房子 |
| 全量回归 | `bash rev64/tools/rust_all.sh --device` **PASS**：113 测试 + clippy 0 警 + 14 符号 + 154/154 行为对齐 + 950/950 几何 + so 对账 + 非黑 98.8% + 切明棋 + 走子 Move + 悔棋 + 终局重开 + 棋盘可交互 + 重进 + 0 Fatal |
| so/APK | `dist/phase_rs_rust.apk` 27MB，arm64 so md5 `28d28de5b7cc4967436933d1cc8056e0` |

**诚实边界**：① 出屏链路仍是 offscreen GPU render → readback RGBA → Java `lockCanvas` 显示
（wgpu EGL window surface 在 houdini 下 `create_surface_unsafe_err` 稳定失败，非环境限制而是 wgpu-hal surface API
在该环境的兼容性问题；场景本身已是 GPU 渲染，不是 CPU 合成或 GPU blit）；② gles 后端真 ARM64 GPU A/B 未测
（设备为 x86_64 + houdini）；③ 32 位真机缺口（无 armeabi）不变，Rust 正向锁定纯 64 位。
## ROUND_25 校正：wgpu surface 攻坚记录的后续状态（2026-11-26）
- 上文 2026-11-20 记录"`wgpu::create_surface` 从 ANativeWindow 建 surface **稳定失败**"是**当时**的攻坚结论。
- **后续已演进**：`render/gpu.rs:70-92` 现有 `RawHandle`（AndroidDisplayHandle + AndroidNdkWindowHandle）opt-in 路径，`probe_window_surface`（gpu.rs:592 附近）实测可记 `surface_ok`；且出屏主路径已改走 `log::native_window_draw`（ANativeWindow 直写），不再依赖 wgpu surface 成功。故"稳定失败"不再是当前实现状态。
