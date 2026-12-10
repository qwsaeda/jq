//! wgpu_thread — 纯 Rust native 渲染线程：attach JVM 轮询 Surface → ANativeWindow → wgpu surface → 循环渲染
#[cfg(target_os = "android")]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    static RUNNING: AtomicBool = AtomicBool::new(false);
    static STOP: AtomicBool = AtomicBool::new(false);
    /// ★ ROUND_15 D1-N2：停止代次——每次 stop() 增 1。start() 用代次识别
    ///   "清 STOP 前 vs spawn 后"之间是否发生了 stop，避免 start 的 STOP.store(false)
    ///   覆盖 stop 信号 → 新线程持将删 view_addr（UAF 窗口）。
    static STOP_GEN: AtomicU64 = AtomicU64::new(0);
    /// ★ F-08: start() 独占位——并发 start 时只有一个线程能进入 spawn 段，
    ///   防"两个 start 同时看到 RUNNING=false → 双 spawn"。
    static STARTING: AtomicBool = AtomicBool::new(false);
    /// ★ F-08: 父线程提交闸门。RUNNING=true 由父线程在 spawn 成功后写入；
    ///   子线程 run() 返回后必须等 COMMIT=true 才清 RUNNING，避免"快失败子线程先清
    ///   RUNNING=false、父线程随后置 true"留下陈旧 true → 后续 start 永久阻塞黑屏。
    static COMMIT: AtomicBool = AtomicBool::new(false);
    /// 渲染线程 handle（Mutex 安全，替代 static mut；start 写 / stop take+join 串行）
    static JOIN: std::sync::Mutex<Option<std::thread::JoinHandle<()>>> = std::sync::Mutex::new(None);

    /// 停止渲染线程（OnDestroy 调用，防退出 SIGABRT）
    pub fn stop() {
        STOP.store(true, Ordering::SeqCst);
        STOP_GEN.fetch_add(1, Ordering::SeqCst); // ★ ROUND_15 D1-N2：停止代次 +1
        // ★ JNI-04: 不无界 join（启动期 150×33ms≈5s + block_on 会让 UI 线程 ANR）。
        //   轮询 RUNNING 最多 2s；RUNNING=false 即证明 run() 已完全返回、线程不再触碰 view。
        for _ in 0..200 {
            if !RUNNING.load(Ordering::SeqCst) { break; }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if let Ok(mut guard) = JOIN.lock() {
            if let Some(h) = guard.take() {
                if !RUNNING.load(Ordering::SeqCst) {
                    // ★ F-08: 线程确已退出 → join 立即返回，保证 stop() 返回前线程真结束，
                    //   OnDestroy 随后释放 G_VIEW 时不可能有线程仍持有 view 引用（无 UAF）。
                    let _ = h.join();
                }
                // ★ F-08 超时未退出则 drop handle 分离线程（避免 UI ANR）。
                //   此路径的 UAF 由 run() 内的"私有 JNI global ref"兜底：
                //   线程自持 GLView 的 global ref，OnDestroy 删除 G_VIEW 不会让其 view 悬空。
            }
        }
    }

    /// 启动 wgpu 渲染线程（native 独占 window，无 Java GLThread 竞争）
    pub fn start(vm_addr: usize, view_addr: usize) {
        // ★ JNI-05/N3: 先轮询等旧线程退出（≤2s），防重建 activity 时无渲染线程 → 永久黑屏。
        for _ in 0..200 {
            if !RUNNING.load(Ordering::SeqCst) { break; }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // ★ F-08: 用 STARTING CAS 抢占 start 独占位，替代原 RUNNING.swap(true) 的抢占角色。
        //   RUNNING 必须等到 spawn 成功后才置 true（下方），故并发/竞争不能直接拿 RUNNING 当锁。
        if STARTING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            crate::log::setprop("jq.wgpu_state3", "start_busy");
            return; // 已有另一个 start() 在 spawn 段，放弃本次（防双 spawn）
        }
        if RUNNING.load(Ordering::SeqCst) {
            // 旧线程等待窗口内仍未退出（极端），不动 STOP，放弃本次启动
            STARTING.store(false, Ordering::SeqCst);
            crate::log::setprop("jq.wgpu_state3", "start_blocked_old_thread");
            return;
        }
        // ★ ROUND_15 D1-N2：记录代次后清 STOP；若清完发现 stop() 已增代次（说明 stop
        //   抢在 spawn 前发生），立即撤销 STOP=false 并放弃启动——绝不覆盖 stop 信号。
        let gen0 = STOP_GEN.load(Ordering::SeqCst);
        STOP.store(false, Ordering::SeqCst);
        COMMIT.store(false, Ordering::SeqCst);
        if STOP_GEN.load(Ordering::SeqCst) != gen0 {
            STOP.store(true, Ordering::SeqCst); // 撤销：恢复 stop 信号
            STARTING.store(false, Ordering::SeqCst);
            crate::log::setprop("jq.wgpu_state3", "start_preempted_by_stop");
            return;
        }

        // ★ F-08: 用 catch_unwind 包住 thread::spawn——资源耗尽时 spawn 会 panic；
        //   不捕获则 RUNNING 永久停在 true（旧代码先置 true 再 spawn）→ 线程永不启动 → 黑屏。
        let spawned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::thread::spawn(move || {
                // ★ JNI-11: 删除全局 panic hook——它静默所有线程日志；catch_unwind 已阻止 panic 跨线程 abort
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    unsafe { run(vm_addr, view_addr) }
                }));
                if result.is_err() {
                    crate::log::setprop("jq.wgpu_state3", "panicked");
                }
                // ★ F-08: 等父线程提交 RUNNING=true 后再清，防快失败线程先清 false
                //   被父线程随后的 true 覆盖（陈旧 true = 永久黑屏）。COMMIT 在 start() 返回前必置 true；
                //   加轮次上限兜底，防父线程异常时子线程无限 yield。
                for _ in 0..1_000_000 {
                    if COMMIT.load(Ordering::SeqCst) { break; }
                    std::thread::yield_now();
                }
                // run() 已完全返回，此后线程不再触碰 view/G_VIEW；可安全通知 stop()
                RUNNING.store(false, Ordering::SeqCst);
            })
        }));

        match spawned {
            Ok(h) => {
                // spawn 成功：才把 RUNNING 置 true（RUNNING=true ⟺ spawn 成功，原子提交）。
                if let Ok(mut guard) = JOIN.lock() { *guard = Some(h); }
                RUNNING.store(true, Ordering::SeqCst);
            }
            Err(_) => {
                // ★ F-08 回滚：spawn 失败（资源耗尽）→ RUNNING 显式复位 false，
                //   允许后续 start() 重试，否则永久 true = 黑屏。写诊断属性留档。
                RUNNING.store(false, Ordering::SeqCst);
                crate::log::setprop("jq.wgpu_state3", "spawn_failed");
            }
        }
        COMMIT.store(true, Ordering::SeqCst); // 放行子线程退出清理
        STARTING.store(false, Ordering::SeqCst);
    }

    unsafe fn run(vm_addr: usize, view_addr: usize) {
        let vm = match jni::JavaVM::from_raw(vm_addr as *mut jni::sys::JavaVM) {
            Ok(v) => v,
            Err(_) => { crate::log::setprop("jq.wgpu_state3", "vm_fail"); return; }
        };
        let mut env = match vm.attach_current_thread() {
            Ok(e) => e,
            Err(_) => { crate::log::setprop("jq.wgpu_state3", "attach_fail"); return; }
        };
        crate::log::setprop("jq.wgpu_state3", "attached");

        // ★ F-08 UAF 根治：线程自持一份 GLView 的 JNI global ref，生命周期与本线程绑定，
        //   不再依赖 jni.rs 的 G_VIEW。stop() 超时 detach 后 OnDestroy 删除 G_VIEW 也不会
        //   让本线程的 view 引用悬空（NewGlobalRef 生成的是独立引用，删原件不影响副本）。
        //   GlobalRef 随 run() 返回自动 Drop → DeleteGlobalRef，不会泄漏。
        let view_local = jni::objects::JObject::from_raw(view_addr as jni::sys::jobject);
        let view_owned = match env.new_global_ref(&view_local) {
            Ok(g) => Some(g),
            Err(_) => {
                // 极端 OOM：清 pending 异常，回退到旧行为（raw 引用），功能不变
                if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
                crate::log::setprop("jq.wgpu_state3", "view_globalref_fail");
                None
            }
        };
        let view: &jni::objects::JObject<'static> = match view_owned.as_ref() {
            Some(g) => g.as_obj(),
            None => &view_local,
        };

        #[allow(unused_assignments)]
        let mut gpu: Option<crate::render::gpu::GpuRenderer> = None;

        // ① 轮询等 Surface 有效（setContentView 后异步创建）
        let mut window: *mut std::ffi::c_void = std::ptr::null_mut();
        for _ in 0..150 {
            if STOP.load(Ordering::SeqCst) { return; } // ★ JNI-04: 启动期也响应停止，防 stop() join 长时间阻塞→ANR
            // ★ P2 根治：每轮轮询的 getHolder/getSurface/isValid 局部引用必须在独立 local frame 内，
            //   帧末 PopLocalFrame 回收（jni 0.21 JObject 无 Drop，旧实现 150 轮 ×2~3 引用逼近
            //   ART 512 上限，慢启动时会 local reference table overflow 崩溃）。
            let mut got_window: *mut std::ffi::c_void = std::ptr::null_mut();
            let _ = env.with_local_frame(8, |env| -> jni::errors::Result<()> {
                let surf = env.call_method(view, "getHolder", "()Landroid/view/SurfaceHolder;", &[])
                    .ok().and_then(|v| v.l().ok())
                    .and_then(|holder| env.call_method(holder, "getSurface", "()Landroid/view/Surface;", &[]).ok().and_then(|s| s.l().ok()));
                if let Some(so) = surf {
                    let valid = env.call_method(&so, "isValid", "()Z", &[]).ok().and_then(|v| v.z().ok()).unwrap_or(false);
                    if valid {
                        // ANativeWindow_fromSurface 拿强引用，存为裸指针独立于 local frame 存活
                        // ★ 真机 SIGBUS 根因：旧 `env as *mut _ as *mut _` 把 &mut JNIEnv 层级转错，
                        //   ANativeWindow_fromSurface 拿到垃圾 JNIEnv* → 真机 PAC 直接跳飞。
                        //   get_raw() 才是 NDK 要求的 JNIEnv*（模拟器侥幸没崩，真机必崩）。
                        got_window = crate::log::surface_to_window(env.get_raw() as *mut std::ffi::c_void, so.into_raw());
                    }
                    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
                }
                Ok(())
            });
            if !got_window.is_null() { window = got_window; break; }
            std::thread::sleep(std::time::Duration::from_millis(33));
        }
        if window.is_null() {
            crate::log::setprop("jq.wgpu_state3", "window_timeout");
            return;
        }
        crate::log::setprop("jq.wgpu_state3", "window_ok");

        // ★ GPU 渲染管线初始化（必须在拿到 ANativeWindow 后——surface 直出屏需要 window handle）
        let (iw, ih) = crate::jni::render_size();
        gpu = match crate::render::gpu::GpuRenderer::init(window, iw, ih) {
            Some(g) => Some(g),
            None => { crate::log::setprop("jq.gpu_state", "cpu_fallback"); None }
        };

        // ② ★ P1 修复：删除无用的 wgpu device 创建门槛。
        //   旧代码在此 request_adapter/request_device，但 _dev/_q 后续完全未使用——
        //   实际出屏走 log::native_window_draw(ANativeWindow 直写)（ROUND_25 删 canvas.rs 死代码后），
        //   不需要 wgpu device。当 wgpu GL 后端不可用（houdini/无 GPU 环境）时 request_device
        //   返回 None → 渲染线程在出第一帧前就 return，整屏全黑，且 jq.wgpu_state3=device_fail
        //   把自伤伪装成"GPU 不可用"。CPU 渲染路径本可用，不应被无关依赖一票否决。
        crate::log::setprop("jq.wgpu_state3", "device_unneeded");
        // ★ 黑屏根治：启动时拿到的 window 仅供 wgpu surface 模式 init 使用；
        //   offscreen 模式每帧从当前 surface 重取 ANativeWindow（画完 release），故此处必须释放
        //   启动时的强引用，避免泄漏 + 避免误用失效指针（Surface 重建后旧 window 无效→全黑）。
        if !crate::render::gpu::surface_mode() {
            crate::log::window_release(window);
        } // surface 模式：GpuRenderer 持有同一 window，由它释放

        // ③ 渲染循环：wgpu offscreen RGBA → Java Surface.lockCanvas 显示
        // ★ 崩溃根治：每帧从 view 重取当前 Surface（系统回收/重建后自动恢复），
        //   不再用一次性 surf_global（失效后 lockCanvas 抛 IllegalStateException abort）。
        // ★ 真机优化：surfaceFrame 尺寸只在前几帧读（每帧 JNI getSurfaceFrame 在真机上会拖死渲染循环），
        //   之后用缓存真值。surface 尺寸运行时不变，无需每帧读。
        let mut cached_size: Option<(u32, u32)> = None;
        // ★ ROUND_51b 卡顿根治：帧率目标 60fps。wgpu present = AutoVsync（present 阻塞至垂直
        //   同步），帧本身已按刷新率调速；旧【400ms 无脑 sleep】（"wgpu 出屏达成"遗留调试节流）
        //   把帧率压到 2.5fps → 用户"画面居然卡顿，这种游戏安卓2.2时代的"。改为【目标间隔补时
        //   sleep】：本帧耗时 < 目标才补足剩余，present 已 vsync 阻塞（耗时 ≥ 目标）则不再睡。
        //   GPU 路径 ~60fps（vsync 封顶），CPU 兜底路径也不空转烧 CPU。
        const FRAME_TARGET_MS: u64 = 16; // 60fps 目标（vsync 封顶，实际显示刷新率）
        let mut last_frame = std::time::Instant::now();
        // ★ ROUND_51b 时钟自校准：模拟器里 clock_gettime 穿翻译层可能极慢——若每次
        //   Instant::now() 代价 X 微秒，则我加的 N 次时钟读 = N*X/1000 毫秒会**污染**
        //   帧耗时测量。发布一次 10000 次时钟读的实测单价，供判读"测量本身是否在作怪"。
        {
            let t = std::time::Instant::now();
            let mut acc = std::time::Duration::ZERO;
            for _ in 0..10000 {
                let a = std::time::Instant::now();
                acc += a.duration_since(a);
            }
            let per_ns = t.elapsed().as_nanos() / 10000;
            crate::log::setprop("jq.clock_ns", &format!("{}", per_ns));
        }
        // ★ ROUND_51c 脏帧跳过状态：上一帧已渲染的**场景签名** + 上次实际渲染时刻。
        //   签名 = board(State) + screen + stats(EventCounter) + fx(UiFx)——覆盖全部 11 个
        //   渲染相关 FX 原子量（UiFx 字段一一对应，见 asset.rs set_ui_fx）。
        let mut last_board: Option<crate::state::State> = None;
        let mut last_screen: Option<crate::ui::Screen> = None;
        let mut last_stats: Option<crate::evt::EventCounter> = None;
        let mut last_fx: Option<crate::asset::UiFx> = None;
        let mut last_render_at: Option<std::time::Instant> = None;
        let mut skip_cnt: u64 = 0;
        // ★ 安全刷新窗口：无论签名判据是否漏判，最多 300ms 强制重绘一次
        //   （漏判后果 = 画面最多滞后 300ms，而非永久冻结）。
        const SKIP_REFRESH_MS: u64 = 300;
        // ★ ROUND_51b 帧率实测钩子状态（见循环内发布 jq.render_fps / jq.render_cpu_ms）
        let mut fps_cnt: u64 = 0;
        let mut cpu_us_acc: u64 = 0;
        let mut snap_us_acc: u64 = 0;
        let mut frame_us_acc: u64 = 0;
        let mut hooks_us_acc: u64 = 0;
        let mut fps_window = std::time::Instant::now();
        loop {
            let t_loop = std::time::Instant::now();
            if STOP.load(Ordering::SeqCst) { break; }
            // ★ JNI 异常安全：本线程 attach JVM 后长期运行，上一帧若某次 JNI 调用抛异常
            //   会挂到本帧 → 下次 JNI 调用 "No pending exception expected" abort。
            //   每帧开头清一次，保证帧间异常不累积（canvas.rs 内部也清 lockCanvas 异常）。
            if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
            let t_hooks = std::time::Instant::now();
            crate::jni::run_test_hooks(env.get_raw()); // 真机验证钩子（setRenderer 移除后 OnUpdate 不调，改由此线程驱动）
            hooks_us_acc += t_hooks.elapsed().as_micros() as u64;
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // ★ 真实 surface 尺寸：OnGraphChange → jni::render_size 为主；
                //   但真机实证 App.OnGraphChange 未被回调（jq.graph_size=NONE，smali 链断裂），
                //   故每帧直接从 SurfaceHolder.getSurfaceFrame() 读真值——不依赖回调，
                //   非 900×1600 屏幕也不会被拉伸/留黑边（C da36d6bc 同类根因）。
                let (rw, rh) = if let Some(s) = cached_size { s } else {
                    let s = super::surface_frame_size(&mut env, view).unwrap_or_else(crate::jni::render_size);
                    cached_size = Some(s);
                    // ★ 真机 OnGraphChange 不回调 → 写回原子量供 OnTouch 归一化（真机 1236×2664 触摸必需）
                    crate::jni::set_render_size(s.0, s.1);
                    crate::log::setprop("jq.render_size", &format!("{}x{}", s.0, s.1));
                    s
                };
                let t_cpu = std::time::Instant::now();
                // ★ ROUND_51b：GPU 路径像素写入 renderer 的**复用缓冲**（out_buf），此处只持有
                //   "CPU 兜底合成"的备用像素（GPU 成功时为 None → 零分配）。
                let fallback_px: Option<Vec<u8>> = {
                    // ★ ROUND_51b 细分：快照（含 GAME Mutex 等待 + State 克隆）单独计时——
                    //   区分"锁竞争/克隆开销"与"build_scene 建 quad 开销"。
                    let t_snap = std::time::Instant::now();
                    let (board, screen, stats, fx) = match crate::jni::board_snapshot() { Some(b) => b, None => return };
                    snap_us_acc += t_snap.elapsed().as_micros() as u64;
                    // ★ ROUND_51c 脏帧判定（idle 不重绘）：签名未变 + 无进行中动画 +
                    //   距上次渲染 < 安全窗口 → 跳过本帧渲染（画面内容本就无变化，
                    //   ANativeWindow 保留上次内容）。
                    let now_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as u32)
                        .unwrap_or(0);
                    // ★ ROUND_51e：走子动画窗口由**描述符**给出（自适应时长，最长 740ms），
                    //   比 UiFx.move_ms 的固定 200ms 窗口长 → 必须并入判据，否则动画中途
                    //   会被脏帧跳过（画面卡在半个动画）。
                    let anim = crate::asset::fx_anim_active(&fx, now_ms)
                        || crate::asset::move_anim_active(now_ms);
                    let changed = last_board.as_ref() != Some(&board)
                        || last_screen != Some(screen)
                        || last_stats.as_ref() != Some(&stats)
                        || last_fx != Some(fx);
                    let fresh = last_render_at.map(|t| t.elapsed().as_millis() as u64).unwrap_or(u64::MAX);
                    if !changed && !anim && fresh < SKIP_REFRESH_MS {
                        skip_cnt += 1;
                        return; // 跳过本帧渲染（画面无变化）
                    }
                    last_board = Some(board.clone());
                    last_screen = Some(screen);
                    last_stats = Some(stats.clone());
                    last_fx = Some(fx);
                    last_render_at = Some(std::time::Instant::now());
                    fps_cnt += 1;
                    // ★ 用户 2026-11-24：设置 UI 视觉反馈（选中高亮/吃子/翻棋动画）供 build_scene 读取
                    crate::asset::set_ui_fx(fx);
                    // ★ GPU 优先：wgpu render pass 直接按 quad 列表画棋盘/棋子/UI；
                    //   任一帧失败则降级 CPU 合成并落 jq.gpu_state，判据据此区分真 GPU 出屏与兜底。
                    // ★ 2026-12-10 真机文字缺失根因修复：GPU 显示列表无动态 RGBA 纹理通道
                    //   （QuadTarget::blit_rgba 诚实边界 = 空实现）→ 运行时字体文字
                    //   （开/关状态字、规则正文、终局文字、布阵条…）在真机不可见。
                    //   修：本帧含动态文字 quad 时整帧走 CPU 合成（CPU 路径文字正确，
                    //   设备实测 35fps 可接受），属性区分于 GPU 真失败。
                    let (quads, dyn_n) = crate::render::quad::scene_quads_meta(
                        rw as usize, rh as usize, Some(&board), screen, Some(&stats));
                    let ok = if dyn_n > 0 {
                        crate::log::setprop("jq.gpu_state", "cpu_text_fallback");
                        false
                    } else {
                        match gpu.as_mut() {
                            Some(g) => g.render_frame(&quads, rw, rh).is_some(),
                            None => false,
                        }
                    };
                    if ok {
                        None
                    } else {
                        // 文字回退不覆盖 GPU 真失败标记（dyn_n>0 时上面已写 cpu_text_fallback）
                        if dyn_n == 0 {
                            crate::log::setprop("jq.gpu_state", "cpu_fallback");
                        }
                        Some(crate::asset::compose_board_rgba(rw as usize, rh as usize, Some(&board), screen, Some(&stats)))
                    }
                };
                // ★ ROUND_51b CPU 侧帧工作耗时（诊断）：本块 = 棋盘快照克隆 + build_scene
                //   建 quad + build_vertices + write_buffer + 提交/present 提交路径。
                //   与帧总耗时对比可区分【代码浪费】（CPU 占比高→可优化，真机同样受益）
                //   vs【仿真 GPU 开销】（CPU 占比低→非代码瓶颈，真机原生 GPU 无此开销）。
                cpu_us_acc += t_cpu.elapsed().as_micros() as u64;
                // ★ P0 根治（local reference table overflow）：本线程 attach 一次后永久循环，
                //   旧实现每帧 getHolder/getSurface/isValid + canvas 内 ~7 个 JObject 局部引用
                //   从不删除（注释"用完自动释放"是错误认知——jni-rs 的 JObject Drop 不删局部 ref），
                //   ~9 ref/帧 × 400ms → 约 20-60s 触发 ART "local reference table overflow (max=512)" 崩溃。
                //   with_local_frame 在帧末 PopLocalFrame 一次性回收本帧全部局部引用。
                let _ = env.with_local_frame(16, |env| -> jni::errors::Result<()> {
                    let cur = env.call_method(view, "getHolder", "()Landroid/view/SurfaceHolder;", &[])
                        .ok().and_then(|v| v.l().ok())
                        .and_then(|holder| env.call_method(holder, "getSurface", "()Landroid/view/Surface;", &[]).ok().and_then(|s| s.l().ok()));
                    if let Some(surface) = cur {
                        let valid = env.call_method(&surface, "isValid", "()Z", &[])
                            .ok().and_then(|v| v.z().ok()).unwrap_or(false);
                        if valid {
                            // ★ 状态属性反映"当前帧"结果：成功写 rendering、失败写 canvas_err。
                            //   旧实现只在 frame==3 写一次 rendering、失败才写 err →
                            //   一次偶发失败就把属性永久卡在 canvas_err（画面其实正常），判据假 FAIL。
                            if crate::render::gpu::surface_mode() {
                                // wgpu 已直接 present 到 ANativeWindow，禁止再写同一 Surface
                                crate::log::setprop("jq.wgpu_state3", "surface_presented");
                            } else {
                                // ★ 黑屏根治（2026-11-23 用户实锤）：每帧从【当前 surface】重取 ANativeWindow，
                                //   画完 release。旧实现用启动时缓存的 window 裸指针，Surface 被系统回收重建后
                                //   指针失效 → native_window_draw 持续失败 → GPU 算完但屏幕全黑，
                                //   而 jq.gpu_state=render_ok 让判据假绿。
                                let cur_win = unsafe {
                                    crate::log::surface_to_window(
                                        env.get_raw() as *mut std::ffi::c_void,
                                        surface.into_raw(),
                                    )
                                };
                                let rc = if cur_win.is_null() { -1 } else {
                                    // ★ ROUND_51b：像素来源 = renderer 复用缓冲（GPU 路径）
                                    //   或 CPU 兜底合成结果（GPU 失败时）。
                                    let px: &[u8] = match fallback_px.as_deref() {
                                        Some(v) => v,
                                        None => gpu.as_ref().map(|g| g.out_buf.as_slice()).unwrap_or(&[]),
                                    };
                                    let r = unsafe { crate::log::native_window_draw(cur_win, px, rw as i32, rh as i32) };
                                    unsafe { crate::log::window_release(cur_win); }
                                    r
                                };
                                crate::log::setprop("jq.wgpu_state3", if rc >= 0 { "rendering" } else { "nwdraw_err" });
                            }
                        } else {
                            crate::log::setprop("jq.wgpu_state3", "surface_invalid");
                        }
                    }
                    Ok(())
                });
            }));
            if let Err(payload) = &r {
                let msg = payload.downcast_ref::<&str>().copied()
                    .or_else(|| payload.downcast_ref::<String>().map(|s| s.as_str()))
                    .unwrap_or("?");
                crate::log::setprop("jq.err", &msg.chars().take(40).collect::<String>());
                crate::log::setprop("jq.wgpu_state3", "frame_panic"); break;
            }
            // ★ ROUND_51b 帧率实测钩子：每帧计数，每秒发布 jq.render_fps + jq.render_cpu_ms
            //   ——把"60fps 目标补时 sleep 结构性保证"坐实成**设备实测数值**（同 jq.wgpu_state3
            //   的诊断 setprop 口径，**无每帧额外 I/O**——仅每秒一次）。
            //   jq.render_cpu_ms = 本窗口内 CPU 侧帧工作平均毫秒（与帧总耗时对比可判定
            //   "代码浪费" vs "仿真 GPU 开销"）。
            frame_us_acc += t_loop.elapsed().as_micros() as u64;
            let ws = fps_window.elapsed().as_millis() as u64;
            if ws >= 1000 {
                // ★ 渲染帧数（实际视觉更新/秒）+ 跳过率（idle 省电效果）
                crate::log::setprop("jq.render_fps", &format!("{}", fps_cnt * 1000 / ws));
                let iter = fps_cnt + skip_cnt;
                // ★ 渲染**循环频率**（迭代/秒 = 渲染帧 + 跳过帧）——**不卡顿不变式的正确指标**：
                //   渲染循环本身必须持续运转（否则 = 被节流/阻塞 → 画面卡死）。
                //   对照：ROUND_51b 修复前 `sleep(400ms)` → 循环频率 2.5Hz（画面 2.5fps）；
                //   修复后 60Hz。注意**不能用 render_fps 当此门禁**：它的语义是"实际渲染帧/秒"，
                //   脏帧跳过生效时（静止棋盘）天然为 2-3 → 用它做门禁会误报（审计实测）。
                crate::log::setprop("jq.render_loop_hz", &format!("{}", iter * 1000 / ws));
                crate::log::setprop(
                    "jq.render_skip_pct",
                    &format!("{}", if iter > 0 { skip_cnt * 100 / iter } else { 0 }),
                );
                // 原始微秒和（每窗口）+ 帧体总耗时：便于直接算各段差值定位缺口
                crate::log::setprop("jq.cpu_us", &format!("{}", cpu_us_acc));
                crate::log::setprop("jq.snap_us", &format!("{}", snap_us_acc));
                crate::log::setprop("jq.frame_us", &format!("{}", frame_us_acc));
                crate::log::setprop("jq.hooks_us", &format!("{}", hooks_us_acc));
                // ★ GPU 侧帧耗时细分（build=建顶点+上传 / scope=**每帧强制 CPU-GPU 同步** /
                //   total=render_frame 全体）：定位残差是代码浪费还是仿真 GPU 开销。
                if let Some(g) = gpu.as_mut() {
                    let (b, s, t, n, sc) = crate::render::gpu::take_frame_timings(g);
                    if n > 0 {
                        crate::log::setprop("jq.gpu_build_ms", &format!("{}", b / 1000 / n));
                        crate::log::setprop("jq.gpu_scope_ms", &format!("{}", s / 1000 / n));
                        crate::log::setprop("jq.gpu_total_ms", &format!("{}", t / 1000 / n));
                        crate::log::setprop("jq.scene_ms", &format!("{}", sc / 1000 / n));
                    }
                }
                fps_cnt = 0;
                skip_cnt = 0;
                cpu_us_acc = 0;
                snap_us_acc = 0;
                frame_us_acc = 0;
                hooks_us_acc = 0;
                fps_window = std::time::Instant::now();
            }
            // ★ ROUND_02 D1-13 修复：第3帧不再无条件写 rendering——旧逻辑会覆盖当帧的
            //   nwdraw_err/canvas_err/surface_invalid 诊断，把失败伪装成成功（CODE_STYLE §9 静默降级）。
            //   每帧状态已由各分支实时写入，这里只在从未写过任何状态时补一个 startup 标记。
            // ★ ROUND_51b 帧率节流：目标 60fps 补时 sleep（见循环头注释；旧 400ms 无脑 sleep 是卡顿根因）。
            let elapsed = last_frame.elapsed().as_millis() as u64;
            if elapsed < FRAME_TARGET_MS {
                std::thread::sleep(std::time::Duration::from_millis(FRAME_TARGET_MS - elapsed));
            }
            last_frame = std::time::Instant::now();
        }
    }
}
/// 从 SurfaceHolder.getSurfaceFrame() 直接读当前 surface 真实尺寸（不依赖 OnGraphChange 回调）
#[cfg(target_os = "android")]
fn surface_frame_size(env: &mut jni::JNIEnv, view: &jni::objects::JObject<'_>) -> Option<(u32, u32)> {
    let mut size = (0u32, 0u32);
    let _ = env.with_local_frame(8, |env| -> jni::errors::Result<()> {
        let holder = env.call_method(view, "getHolder", "()Landroid/view/SurfaceHolder;", &[])
            .ok().and_then(|v| v.l().ok());
        if let Some(h) = holder {
            let rect = env.call_method(h, "getSurfaceFrame", "()Landroid/graphics/Rect;", &[])
                .ok().and_then(|v| v.l().ok());
            if let Some(r) = rect {
                let w = env.call_method(&r, "width", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(0);
                let h = env.call_method(&r, "height", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(0);
                if w > 0 && h > 0 { size = (w as u32, h as u32); }
            }
        }
        if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
        Ok(())
    });
    if size.0 > 0 && size.1 > 0 { Some(size) } else { None }
}

#[cfg(target_os = "android")]
pub use imp::{start, stop};
#[cfg(not(target_os = "android"))]
pub fn start(_vm: usize, _view: usize) {}
#[cfg(not(target_os = "android"))]
pub fn stop() {}
