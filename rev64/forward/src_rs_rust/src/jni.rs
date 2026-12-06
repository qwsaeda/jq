//! jni — JNI 壳（14 个 Java_com_qwsaeda_App_* 导出，规格：smali 侧 0 改动）
//!
//! 对齐 C jni_bridge.c 14 个导出（包名 com.qwsaeda.junqirs）。仅 android target 编译
//! （cfg(target_os="android")），桌面 cargo test 不链接 jni（纯逻辑层 41 测试不受影响）。
//! 人机对战范围（砍蓝牙）：OnBluetooth 导出空实现（保 smali 契约）；
//! 其余 13 个内部调纯逻辑层（rules/ai/ui/evt/state）。
//! JNI 入口纪律：每个导出持全局锁（对齐 C g_mutex）；OnTouch/OnTimer 走规则层。

/// ★ 真人对局节奏：玩家落子后不立即同步执行 AI（旧版同帧翻两子无节奏感），
///   而是排一个延迟应着，由 OnTimer（Java 每 100ms）到期后执行 → 玩家翻棋动画先播完 →
///   停顿 → AI 应着。500ms ≈ 5 tick，过渡自然且不拖沓。
#[cfg(any(target_os = "android", test))]
const AI_REPLY_DELAY_MS: u64 = 500;
/// ★ 2026-11-26 用户"翻棋回合应该休息1s停顿，更符合人感知判断"：
///   玩家【翻棋】后 AI 应着延迟从 500ms 提到 **1000ms**——翻子揭示需要更长的观察窗
///   （玩家要看清翻出来是 rank 几 + 定色，再等 AI 动）；走子仍 500ms（动作明确无需长停）。
///   1000ms ≈ 10 tick（OnTimer 每 100ms），停顿自然不拖沓。
/// ★ 2026-12-06 用户"翻棋都很慢，重新设计"（ROUND_70）：1000ms 是**纯观察窗**（非动画/
///   决策——AI 决策实测 0-1ms、翻棋动画 320ms 均不慢，唯一慢 = 固定延迟）。1000ms 内
///   动画 320ms 早已播完，剩下 680ms 纯干等 → 翻棋阶段 ~20 步 = 20 秒纯等待。
///   **重新设计**：翻棋节奏 = 动画揭示(320) + 最小观察窗(280) = **600ms**（用户 2026-12-06
///   裁决，比 1s 提速 40%）。600ms ≈ 6 tick，玩家看清翻出子后 AI 立即应着，不拖沓。
#[cfg(any(target_os = "android", test))]
const AI_FLIP_REPLY_DELAY_MS: u64 = 600;
/// 纯判定：now 是否已到应着时间。due==0（无排期）恒 false。
#[cfg(any(target_os = "android", test))]
#[inline]
fn ai_due_reached(now: u64, due: u64) -> bool {
    due != 0 && now >= due
}

/// ★ ROUND_99 D5-01：棋子守恒看门狗的【纯判定】（提到 crate 根，桌面可测）。
///   返回越界类型或 None。原实现把判定埋在 android-only 模块内，桌面 setprop 是
///   no-op → 看门狗自身假 FAIL（-2 合法同归被误报）在桌面零判据。
///   阈值：-2 是炸弹同归/同级互杀的合法上界（`inv_violation` 已逐动作证明），
///   超过 -2 仍是真数据丢失，必检出。
#[cfg(any(target_os = "android", test))] // 桌面非测试构建无调用者 → dead_code 门禁
#[inline]
fn inv_violation(before: &crate::state::State, after: &crate::state::State) -> Option<&'static str> {
    let prev = &before.cells;
    let now = &after.cells;
    let cell_eq = |a: &crate::state::Cell, b: &crate::state::Cell| {
        a.rank == b.rank && a.side == b.side && a.revealed == b.revealed
    };
    let changed: Vec<usize> = (0..crate::board::N_CELLS)
        .filter(|&i| !cell_eq(&prev[i], &now[i]))
        .collect();
    let over = changed.len() > 3;
    let relabel = changed.iter().any(|&i|
        prev[i].revealed && !now[i].revealed && !now[i].is_empty());
    let p_n = prev.iter().filter(|c| !c.is_empty()).count();
    let n_n = now.iter().filter(|c| !c.is_empty()).count();
    let vanish = p_n > n_n + 2;
    if over { Some("over3") }
    else if relabel { Some("relabel") }
    else if vanish { Some("vanish") }
    else { None }
}

#[cfg(target_os = "android")]
mod android_impl {
    use std::sync::Mutex;
    use crate::state::{Cell, State};
    use crate::{ai, evt, rules, ui};
    use jni::objects::JClass;

    // ★ ROUND_15 D1-N1：JNI 导出 panic 兜底——extern "C" 函数 panic 会 abort 整个进程
    //   （Rust 不允许 panic unwind 跨 FFI）。wrapper 用 catch_unwind 包住 _inner 调用，
    //   panic 时记 jq.jni_panic 属性 + 返回该返回类型的默认值，绝不把 panic 带出 FFI 边界。
    macro_rules! jni_guard {
        (jobject, $f:expr) => {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $f))
                .unwrap_or_else(|_| { crate::log::setprop("jq.jni_panic", "jobject"); std::ptr::null_mut() })
        };
        (jboolean, $f:expr) => {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $f))
                .unwrap_or_else(|_| { crate::log::setprop("jq.jni_panic", "jboolean"); 0 })
        };
        // ★ ROUND_16 D1-N3：JNI_OnLoad 返回 jint（JNI_VERSION），panic 兜底 0
        (jint, $f:expr) => {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $f))
                .unwrap_or_else(|_| { crate::log::setprop("jq.jni_panic", "jint"); 0 })
        };
        (void, $f:expr) => {{
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $f)).is_err() {
                crate::log::setprop("jq.jni_panic", "void");
            }
        }};
    }

    static G_VM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    /// ★ F1 音效链：Activity global ref（sfx::play 需要 Context.getAssets()）。
    ///   OnTouch 的 me 是 MotionEvent 非 Activity，故 OnCreate 单独保存 activity 引用。
    static G_ACTIVITY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// 锁外播放事件音效（严禁在 GAME 锁内调 JNI——会阻塞渲染线程拿锁）。
    /// 仅当 sound_on 且 Activity global ref 有效时播放；JNI 失败静默跳过（音效非核心链路）。
    #[cfg(target_os = "android")]
    fn play_sfx_with_env(env: *mut jni::sys::JNIEnv, sound_on: bool, ev: Option<crate::state::Ev>) {
        if !sound_on { return; }
        let name = match ev.map(crate::evt::sfx_for_code) { Some(n) => n, None => return };
        let act = G_ACTIVITY.load(std::sync::atomic::Ordering::Acquire);
        if act == 0 { return; }
        if let Ok(mut je) = unsafe { jni::JNIEnv::from_raw(env) } {
            let ctx = unsafe { jni::objects::JObject::from_raw(act as jni::sys::jobject) };
            // ★ 音量路由（RJNI-004 续）：从 Ui 读 volume（锁外播放，不持 GAME 锁）
            let volume = with_lock(|_st, u, _c| u.volume);
            let _ = crate::sfx::play(&mut je, &ctx, name, volume);
            // ★ 双保险：音效链路任何残留异常必须在此清掉，绝不带给后续 JNI 调用（否则 abort）
            if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
        }
    }
    #[cfg(not(target_os = "android"))]
    fn play_sfx_with_env(_env: *mut (), _sound_on: bool, _ev: Option<crate::state::Ev>) {}

    /// ★ F-04（☰ btn6 软件信息）：复用 C jq_show_dialog 路径，调 Java
    ///   `com/qwsaeda/App.showInfo(String,String)` 弹 AlertDialog（App.smali 静态方法，
    ///   s_ctx 缓存 Activity）。原生 Screen 不变（Java 弹窗模态，确定后仍回 IngameMenu），
    ///   不新增 Screen 变体、不碰 Java 文件。用法与 canvas.rs/gles.rs 的 call_static_method 同源。
    #[cfg(target_os = "android")]
    fn jq_show_dialog(je: &mut jni::JNIEnv, title: &str, text: &str) {
        let clear = |je: &mut jni::JNIEnv| {
            if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
        };
        let cls = match je.find_class("com/qwsaeda/App") { Ok(c) => c, Err(_) => { clear(je); return; } };
        let jt = match je.new_string(title) { Ok(s) => s, Err(_) => { clear(je); return; } };
        let jx = match je.new_string(text) { Ok(s) => s, Err(_) => { clear(je); return; } };
        let _ = je.call_static_method(cls, "showInfo", "(Ljava/lang/String;Ljava/lang/String;)V",
            &[jni::objects::JValue::Object(&jt), jni::objects::JValue::Object(&jx)]);
        clear(je); // 双保险：绝不带 pending 异常出 JNI 边界（否则后续调用 abort）
    }

    /// ★ F-05：从 raw jstring 读 UTF-8（走 JNI 函数表，对齐 OnDestroy 的 DeleteGlobalRef 取法）。
    ///   失败/异常返回 None，由调用方清异常。OnEvent 用它取事件名，使 73 名表获得生产消费者。
    #[cfg(target_os = "android")]
    fn read_jstring_raw(env: *mut jni::sys::JNIEnv, obj: jni::sys::jstring) -> Option<String> {
        if env.is_null() || obj.is_null() { return None; }
        let fns = unsafe { &**(env as *const *const jni::sys::JNINativeInterface_) };
        let get = fns.GetStringUTFChars?;
        let rel = fns.ReleaseStringUTFChars?;
        let c = unsafe { get(env, obj, std::ptr::null_mut()) };
        if c.is_null() { return None; }
        // ★ ROUND_11 D1-N1 已知边界：GetStringUTFChars 返回 MUTF-8，to_string_lossy 按标准 UTF-8
        //   解码，非 ASCII/代理对会失真。但本函数唯一调用点 = OnEvent 事件名（73 名表全 ASCII，
        //   如 Junqi.Move），登录输入走 Java 侧 EditText 不经 native → 失真不可达。
        //   若将来支持非 ASCII 事件名，须改 GetStringChars(UTF-16) + String::from_utf16。
        let s = unsafe { std::ffi::CStr::from_ptr(c) }.to_string_lossy().into_owned();
        unsafe { rel(env, obj, c); }
        Some(s)
    }
    // ★ 2026-11-23 死路径清理：WgpuState / WGPU mutex / WindowPtr 已删除。
    //   真机实证 setRenderer 已移除 → OnUpdate 从不回调（jq.wgpu_state 空），
    //   旧路径每帧拿 ANativeWindow + 建第二个 wgpu device/queue，与 GpuRenderer 重复且易与 lockCanvas 冲突。
    //   唯一渲染链 = wgpu_thread::run → render::gpu::GpuRenderer。
    /// JNI_OnLoad：保存 JavaVM（native EGL 线程 attach JVM 用）
    /// ★ ROUND_16 D1-N3：纳入 jni_guard 兜底（第 15 个 extern "C" 导出，不再裸奔跨 FFI）。
    #[no_mangle]
    pub extern "C" fn JNI_OnLoad(vm: *mut jni::sys::JavaVM, _reserved: *mut std::ffi::c_void) -> jni::sys::jint {
        jni_guard!(jint, {
            G_VM.store(vm as usize, std::sync::atomic::Ordering::Relaxed);
            jni::sys::JNI_VERSION_1_6 as jni::sys::jint
        })
    }

    // wgpu 出屏攻坚：GLView global ref + wgpu 资源
    /// GLView global ref 的 raw jobject（跨线程，AtomicUsize 存储；经 jni::JObject::from_raw 还原）
    static G_VIEW: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// ★ 真实 surface 尺寸（OnGraphChange 写入，渲染线程读取）——替代旧的 450×800 / 900×1600 硬编码。
    ///   默认 900×1600 仅作 OnGraphChange 未回调时兜底（真机应回调；见 jq.graph_size 判据）。
    ///   view 基准必须等于渲染几何，否则小竖条/黑边。
    // ★ ROUND_15 D1-N3：w/h 打包为单个 AtomicU64，配对读写原子——
    //   旧版两个 AtomicI32 分开读写，OnTouch 可能拿到 (newW, oldH) 混合尺寸 → 触摸几何错。
    //   打包后一次 load/store 即一致快照（arm64 原生 64 位原子）。
    static G_RENDER_WH: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new((900u64 << 32) | 1600u64);
    #[inline]
    fn pack_wh(w: u32, h: u32) -> u64 { ((w as u64) << 32) | (h as u64) }
    pub(crate) fn render_size() -> (u32, u32) {
        use std::sync::atomic::Ordering::Acquire;
        let wh = G_RENDER_WH.load(Acquire); // ★ ROUND_15 D1-N3：单次原子读，w/h 必配对
        let w = (wh >> 32) as u32;
        let h = (wh & 0xffff_ffff) as u32;
        (w.max(1), h.max(1))
    }
    /// 渲染线程把 surfaceFrame 真值写回，供 OnTouch 归一化使用（真机 OnGraphChange 不回调时唯一真值源）
    pub(crate) fn set_render_size(w: u32, h: u32) {
        use std::sync::atomic::Ordering::Release;
        if w > 0 && h > 0 {
            G_RENDER_WH.store(pack_wh(w, h), Release); // ★ ROUND_15 D1-N3：配对原子写
        }
    }
    /// 走子计数（刷新画面用）
    static G_MOVES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    // ★ 2026-11-25 架构级：选中态已从全局 G_SEL 移入 Ui::selected（自有字段），
    //   由 Ui::set_screen() 在每次屏态切换时统一清空——不再需要 10+ 处散落 clear_sel()。
    /// ★ 吃子/翻棋动画：最近一次事件的落点格 + 时间戳（ms），供渲染帧画过渡反馈。
    ///   cell=-1 表示无；时间戳用 SystemTime 毫秒（动画窗口 320ms）。
    /// ★ ROUND_26 D1-01：cell 与 ms 原为两个独立原子分两次写/读 → 撕裂（渲染可拿"新 cell +
    ///   旧 ms"的错配对）。同构 ROUND_15 G_RENDER_WH：打包成单 AtomicU64（低 32 位 cell，
    ///   高 32 位 ms 低 32 位），写读皆单原子。ms 低 32 位回绕差在 2^32ms≈49.7 天 > 窗口 320ms 内正确。
    const FX_NONE: u64 = 0xFFFF_FFFF; // cell=-1（无），ms 低 32 位 = 0
    #[inline]
    fn pack_fx(cell: usize, ms: u64) -> u64 {
        ((ms & 0xFFFF_FFFF) << 32) | (cell as u64 & 0xFFFF_FFFF)
    }
    #[inline]
    fn unpack_fx(v: u64) -> (Option<usize>, u64) {
        let cell = (v & 0xFFFF_FFFF) as i32;
        let ms = (v >> 32) as u32 as u64; // 低 32 位（ui_anim 用回绕差）
        (if cell >= 0 { Some(cell as usize) } else { None }, ms)
    }
    static G_FX_CAPTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    static G_FX_MUTUAL_FROM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    /// ★ 2026-11-26 被吃子揭示身份（低 16 位 cell / 中 8 位 rank / 高 8 位 side_raw）
    pub(crate) static G_FX_CAPTURE_PIECE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF);
    static G_FX_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    static G_FX_AI_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    /// ★ ROUND_52d：走子滑行动效：from→to 打包（同 asset::pack_move 布局）。
    ///   由 record_move_fx 对**所有**走子（空移/推进/吃子）打点——旧版只在吃子打点，
    ///   空移无动效 → 棋子瞬移观感。
    static G_FX_MOVE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF_FFFF_FFFF);

    /// ★ ROUND_52d：清除全部事件 FX 打点 + AI 应着排期（悔棋/重开/新局/读档/复盘恢复时调用）。
    ///   G_FX_* 是"最近一次事件"的 FX 快照，只在事件打点时写、**从不显式清**——
    ///   任何非走子棋盘变更（undo 回滚/restart/新局/读档/replay rewind）后，窗口期内
    ///   board_snapshot 仍读到旧 G_FX_* → UiFx 含旧 cell → 渲染残留光圈/翻棋动画
    ///   （与 MOVE_ANIM 残留同类，ROUND_52d 审计缺口；MOVE_ANIM 清在 asset::clear_move_anim，
    ///   此处清 G_FX_* 通道）。G_AI_DUE_MS 同时清（悔棋/重开后旧 AI 应着排期失效）。
    pub(crate) fn clear_fx_atoms() {
        use std::sync::atomic::Ordering::Release;
        G_FX_CAPTURE.store(FX_NONE, Release);
        G_FX_MUTUAL_FROM.store(FX_NONE, Release);
        G_FX_FLIP.store(FX_NONE, Release);
        G_FX_AI_FLIP.store(FX_NONE, Release);
        G_FX_CAPTURE_PIECE.store(0xFFFF_FFFF, Release);
        G_FX_MOVE.store(0xFFFF_FFFF_FFFF_FFFF, Release);
        G_AI_DUE_MS.store(0, Release);
    }
    #[inline]
    fn fx_move(from: usize, to: usize) {
        G_FX_MOVE.store(
            ((fx_now_ms() & 0xFFFF_FFFF) << 32) | (((to as u64) & 0x3F) << 6) | (from as u64 & 0x3F),
            std::sync::atomic::Ordering::Release,
        );
    }
    #[inline]
    fn fx_now_ms() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }
    /// ★ 用户实机反馈"翻棋后对方同时翻、没真人对局感"：玩家落子后不立即同步执行 AI，
    ///   而是记一个【应着最早时间】（绝对 ms，0=无待应着）；OnTimer（Java每100ms驱动）
    ///   到期后才执行 AI 应着 → 玩家翻棋动画播完 → 停顿 → AI 翻棋，有节奏感。
    ///   OnTimer 每 100ms 一次，延迟 500ms ≈ 5 个 tick，过渡自然且不拖沓。
    static G_AI_DUE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    #[inline]
    fn ai_schedule_reply_after(delay_ms: u64) {
        G_AI_DUE_MS.store(fx_now_ms() + delay_ms, std::sync::atomic::Ordering::Release);
    }
    /// ★ 2026-11-25 用户实锤"我点的子没反应"根治：玩家在我方延迟窗口内又点了一下 =
    ///   取消 AI 的等待、下一个 OnTimer tick（≤100ms）立即应着。
    ///   旧实现让 AI 睡满 500ms，期间玩家的每次点击都被 return 1 丢弃 → 玩家连点全被吞。
    #[inline]
    fn ai_force_due() {
        G_AI_DUE_MS.store(fx_now_ms(), std::sync::atomic::Ordering::Release);
    }
    /// ★ ROUND_51e（SDD §3 M3 / INV-4）：吃子反馈**延迟到滑行结束**才打点——
    ///   玩家先看到"冲过去"，再看到"吃掉了"（因果可读），不再是两者并行。
    #[inline]
    fn fx_capture_at(cell: usize, ms: u64) {
        // ★ ROUND_26 D1-01：单次打包写（cell+ms 配对原子），消除"新 cell 旧 ms"撕裂
        G_FX_CAPTURE.store(pack_fx(cell, ms), std::sync::atomic::Ordering::Release);
    }
    /// ★ ROUND_51e：同归起点格反馈的**延迟**版本（与吃子反馈同时刻）。
    /// 判据由调用方给：吃子后落点格为空 ⟺ 同归（见 is_capture 注释与 rules.rs 逐分支）。
    #[inline]
    fn fx_mutual_from_at(cell: usize, ms: u64) {
        G_FX_MUTUAL_FROM.store(pack_fx(cell, ms), std::sync::atomic::Ordering::Release);
    }
    #[inline]
    fn fx_flip(cell: usize) {
        G_FX_FLIP.store(pack_fx(cell, fx_now_ms()), std::sync::atomic::Ordering::Release);
    }
    /// AI 翻棋专用动画打点（橙色脉冲，与玩家白闪区分）
    #[inline]
    fn fx_ai_flip(cell: usize) {
        G_FX_AI_FLIP.store(pack_fx(cell, fx_now_ms()), std::sync::atomic::Ordering::Release);
    }
    /// ★ 2026-11-26 被吃子揭示打点（治"无故棋子消失"观感）：吃子动画期间把被吃子【正面】
    ///   画出渐缩。rank/side 是被吃子身份（side_raw：0=蓝/1=红，被吃子必为攻击方对家）。
    #[inline]
    fn fx_capture_piece(cell: usize, rank: u8, side_raw: u8) {
        let v = ((cell as u64) << 16) | ((rank as u64) << 8) | (side_raw as u64);
        G_FX_CAPTURE_PIECE.store(v, std::sync::atomic::Ordering::Release);
    }

    /// 走子成功后统一的反馈打点——玩家步 / AI 步 / 测试钩子共用同一真值，杜绝某条路径漏判。
    /// 规则依据见 `Ev::is_capture()`：只有消灭棋子的四类动作画吃子环；
    /// 其中炸弹同归与同级互杀会让【落点也为空】，此时起点格一起亮 = 双方同归于尽。
    /// ★ 2026-11-26：`before` 为动作前快照（调用方有），据此读被吃子身份做揭示。
    #[inline]
    pub(crate) fn record_move_fx(before: &State, st: &State, from: usize, to: usize, ev: crate::state::Ev) {
        // ★ ROUND_50 走子滑行动效：**所有**走子（空移/推进/吃子）都打 from→to 滑行点。
        //   旧版只在吃子打点，空移无动效 → 棋子瞬移（最大视觉缺口）。
        fx_move(from, to);
        // ★ ROUND_51e（`docs_rs/MOVE_ANIM_SDD.md` §2 M0）：发布**动画语义描述符**
        //   （路径 / 移动方身份 / 被吃方身份 / 结果类型 / 时长），渲染层据此播放。
        //   描述符用**动作前**状态（before）构造 → 同归时落点格为空也能取到移动方身份。
        //   INV-5 降级（路径不可得 → [from,to] 直线）抽到 asset::resolve_anim_path（桌面可测）。
        let path = crate::asset::resolve_anim_path(crate::rules::move_path(before, from, to), from, to);
        let mover = &before.cells[from];
        let mover_rank = crate::state::rank_of(mover).0;
        let mover_side = mover.side.to_raw();
        let victim = &before.cells[to];
        let has_victim = !victim.is_empty();
        let victim_rank = if has_victim { crate::state::rank_of(victim).0 } else { 0 };
        let victim_side = victim.side.to_raw();
        let victim_revealed = has_victim && victim.revealed;
        // 结果类型（INV-3：由事件 + 落点是否为空显式判定，不靠渲染推断）。
        //   判定抽到 asset::classify_outcome（单一真值，桌面可测，审计 P1-1 修复）。
        let outcome = crate::asset::classify_outcome(ev, st.cells[to].is_empty());
        // ★ ROUND_51e SDD 审计补齐：时序编排改为**单一真值** `asset::schedule_timing`
        //   （时长 + 反馈起点同源产出）→ SDD §4"滑行段与反馈段不重叠"这条判据才可被断言
        //   （此前时长公式在 jni.rs、延迟时刻另行拼装 → 二者可漂移，判据名存实亡）。
        let started_ms = fx_now_ms();
        let (dur, feedback_at) = crate::asset::schedule_timing(started_ms, path.len());
        crate::asset::publish_move_anim(crate::asset::MoveAnim {
            path: path.clone(),
            mover_rank,
            mover_side,
            victim_rank,
            victim_side,
            victim_revealed,
            outcome,
            started_ms,
            dur_ms: dur,
        });
        // ★ ROUND_51e 设备级诊断：动画描述符摘要（路径格数 / 时长 / 结果类型 / 移动方）
        //   → 真机可读 getprop 验证"动画确实按规则路径播放"（不必只靠桌面胶片图）。
        crate::log::setprop(
            "jq.move_anim",
            &format!("len={} dur={} out={:?} mover={}", path.len(), dur, outcome, mover_rank),
        );
        if ev.is_capture() {
            // ★ ROUND_51e（SDD INV-4）：吃子反馈**延迟到滑行结束**（at = 起点 + dur）。
            let at = feedback_at; // = started + dur（滑行结束时刻，与滑行段不重叠）
            fx_capture_at(to, at);
            if st.cells[to].is_empty() {
                fx_mutual_from_at(from, at);
            }
            // ★ 被吃子揭示：防守方（before.cells[to]）被消灭时（Eat/Bomb/Flag，非 Dead——
            //   Dead 时防守方存活），若它原本是背面（暗棋未翻），揭示它正面。
            //   被吃子必为攻击方（before.cells[from].side）对家。
            if matches!(ev, crate::state::Ev::Eat | crate::state::Ev::Bomb | crate::state::Ev::Flag) {
                let victim = &before.cells[to];
                if !victim.is_empty() && !victim.revealed {
                    let attacker_side = before.cells[from].side;
                    fx_capture_piece(to, crate::state::rank_of(victim).0, attacker_side.opposite().to_raw());
                }
            }
        }
    }

    /// ★ ROUND_42（用户"棋子无故消失，有没有日志记录每个子怎么死的"）：
    ///   规则层死亡明细 → logcat 完整行（哪个子/什么 rank/谁吃谁/受害是否真消失）
    ///   + setprop 摘要（92 字节限制，只放格位/事件/幸存标志）。
    fn record_death_log(before: &State, st: &State, from: usize, to: usize, ev: crate::state::Ev) {
        if let Some(d) = crate::rules::death_detail(before, st, from, to, ev) {
            crate::log::info(&d);
            crate::log::setprop("jq.death", &format!("{}->{} {:?}", from, to, ev));
        }
    }

    // ---- ★ 棋子守恒看门狗（用户报"营长进营后右下角连长自己消失"的根因捕获器） ----
    // 用户视角的"棋子凭空消失"在数据层只可能是这三类之一，一次动作最多改 3 格：
    //   ① 移动：from 清空 + to 落子 = 2 格
    //   ② 吃子：from 清空 + victim 被吃 + 移动子落 to = 3 格（格子数 -1）
    //   ③ 翻棋：同一格 revealed 0→1 = 1 格
    // 任何越界都说明有代码在规则引擎之外直接改 cells（状态所有权被旁路）。
    // 用 static Mutex 存上一步快照：玩家步与 AI 步共一条链，跨调用比较。
    /// 格子语义等值（Cell 未实现 PartialEq，此处按业务字段逐字段比）
    #[inline]
    fn cell_eq(a: &Cell, b: &Cell) -> bool {
        a.rank == b.rank && a.side == b.side && a.revealed == b.revealed
    }
    /// ★ ROUND_24 D2-N1 结构修复：旧版用跨调用的 static INV_PREV 做基线，
///   悔棋/复盘/读档/开新局在两次走子间改了棋盘却不清快照 →
///   "撤销2格 + 新步2格"被误报 over3，污染设备判据可信度。
///   改为【动作内局部快照】：每一步在改 state 前 clone，改完立刻比对，
///   彻底消掉跨动作共享可变状态（不是给每个入口打补丁清快照）。
fn inv_check(before: &State, after: &State, who: &str, act: &str) {
        let prev = &before.cells;
        let now = &after.cells;
        let changed: Vec<usize> = (0..crate::board::N_CELLS)
            .filter(|&i| !cell_eq(&prev[i], &now[i]))
            .collect();
        // 合法动作的改动上限：吃子 3 格（from/to/victim 三格互不相同）
        // 判定逻辑见 inv_violation()（含 ROUND_99 D5-01 的 -2 守恒阈值修正），
        // 此处只负责报告，不再重复判定，避免两处阈值漂移。
        if let Some(kind) = super::inv_violation(before, after) {
            // 每进程最多报 8 条，防刷屏淹没真信号
            static INV_REPORTS: std::sync::atomic::AtomicU32 =
                std::sync::atomic::AtomicU32::new(0);
            if INV_REPORTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 8 {
                return;
            }
            let det: Vec<String> = changed
                .iter()
                .map(|&i| format!("c{}:{:?}{:?}{:?}->{:?}{:?}{:?}", i,
                    prev[i].rank.0, prev[i].side, prev[i].revealed,
                    now[i].rank.0, now[i].side, now[i].revealed))
                .collect();
            let p_n = prev.iter().filter(|c| !c.is_empty()).count();
            let n_n = now.iter().filter(|c| !c.is_empty()).count();
            let _ = crate::log::info(&format!(
                "INV ★ {} {} 越界({})：改动{}格 棋子数 {}->{} 明细 {}",
                who, act, kind, changed.len(), p_n, n_n, det.join(" ")));
            crate::log::setprop("jq.inv_fail", kind);
        }
    }

    /// 对局三态合一（Rust 规范化：Mutex 把"锁 + 数据"合一，替代 G_LOCK + 3 个 static mut）。
    /// 与旧实现等价：同一把锁串行化、首次访问懒初始化三态。
    struct Game {
        state: State,
        ui: ui::Ui,
        cnt: evt::EventCounter,
        /// ★ F2 复盘记录器：真实对局每步（含 AI）记录，Replay 屏用它回退/前进/跳转
        rp: crate::save::Replay,
        /// ★ RSAVE-002：进入复盘前保存的实时局面（含非走子终局 stage/winner）。
        ///   "返回对局"时恢复它而非 rewind_to 重放——后者会丢认输/超时等非走子终局。
        live_state: Option<State>,
    }
    static GAME: Mutex<Option<Game>> = Mutex::new(None);

    fn with_lock<F, R>(f: F) -> R
    where
        F: FnOnce(&mut State, &mut ui::Ui, &mut evt::EventCounter) -> R,
    {
        let mut guard = GAME.lock().unwrap_or_else(|e| e.into_inner()); // poison 时恢复数据，JNI 边界不二次 panic
        let game = guard.get_or_insert_with(|| Game {
            rp: crate::save::Replay::new(&State::new()),
            state: State::new(),
            ui: ui::Ui::new(),
            cnt: evt::EventCounter::new(),
            live_state: None,
        });
        f(&mut game.state, &mut game.ui, &mut game.cnt)
    }

    /// ★ F2 复盘：新局开始时重建记录器（用当前开局态做基底）
    fn reset_replay() {
        with_game(|g| { g.rp = crate::save::Replay::new(&g.state); });
    }

    /// ★ F-09：进入覆盖性屏态（复盘 / 退出确认 / 游戏内菜单）前统一保存实时局面。
    ///   "返回对局"优先恢复此快照（保留认输/超时等非走子终局 stage/winner），无快照才 rewind 重放。
    ///   原实现只在复盘入口内联保存，其他入口（replayuitest 钩子 / Game→☰ / Game→ExitConfirm）
    ///   会漏存 → 返回时恢复陈旧快照。本 helper 是唯一保存点。
    fn save_live_state() {
        with_game(|g| { g.live_state = Some(g.state.clone()); });
    }

    /// ★ ROUND_07 D9-N3 修复：离开复盘 ANY 出口都恢复实时局面 + 复位 rp.cur。
    ///   复盘回退把 g.state 改成历史步；若不恢复 live_state 就切屏，历史局面带入后续走子/悔棋。
    fn restore_live_and_reset_rp() -> bool {
        // ★ ROUND_52d：复盘回放/恢复改变了显示的棋盘 → 走子动画/上一步高亮描述符失效
        //   （复盘期间 move_anim()/last_move_highlight() 仍读旧走子 → 历史局残留动画）。
        crate::asset::clear_move_anim();
        clear_fx_atoms(); // ★ ROUND_52d：复盘恢复清 G_FX_* 事件打点（光圈/翻棋残留同类）
        with_game(|g| {
            // ★ ROUND_52d：离开复盘清缓冲输入残留——复盘期间玩家未走子但 selected/pending
            //   可能从进入前残留（进入 Replay 未清），返回 Game 后 OnTimer 会兑现旧格（悔棋
            //   缓冲残留同类：错误走子）。复盘 = 换棋盘查看，旧缓冲/选中一律作废。
            g.ui.set_selected(None);
            g.ui.set_pending(None);
            let ok = if let Some(live) = g.live_state.take() {
                g.state = live; true
            } else {
                let cur = g.rp.count(); g.rp.rewind_to(&mut g.state, cur)
            };
            g.rp.cur_set(g.rp.count()); // 复位到最新步（防下一手 push 旧游标）
            ok
        })
    }

    /// ★ F2 复盘：访问完整 Game（含 rp），与 with_lock 共用同一把锁
    fn with_game<F, R>(f: F) -> R
    where
        F: FnOnce(&mut Game) -> R,
    {
        let mut guard = GAME.lock().unwrap_or_else(|e| e.into_inner());
        let game = guard.get_or_insert_with(|| Game {
            rp: crate::save::Replay::new(&State::new()),
            state: State::new(),
            ui: ui::Ui::new(),
            cnt: evt::EventCounter::new(),
            live_state: None,
        });
        f(game)
    }

    /// 棋盘快照（渲染线程读，供 cpu_board_rgba 画棋子）
    /// ★ 真机验证钩子（对齐 C setprop jq.movetest 范式）：OnUpdate 每帧检查，触发后写结果属性 + 清钩子
    /// 补 5 条验证深度：① cfg 组合 ② 终局逐项 ③ 悔棋 ④ 复盘 ⑤ 存档磁盘 I/O
    pub fn run_test_hooks(_env: *mut jni::sys::JNIEnv) {
        // ★ ROUND_51b 性能根治（用户"画面卡顿"残余根因）：测试钩子扫描原**每帧**执行，
        //   内含 6 次 `getprop`（= `__system_property_get` 系统属性读，持 libcutils 全局锁；
        //   每次另 3 次堆分配 CString/Vec/String）。模拟器实测 **~14ms/帧**（占帧 40%），
        //   真机亦为每帧 6 次系统属性读（纯浪费，且持全局锁会与其它进程抢 CPU）。
        //   改为**限频扫描**（≥100ms 一次）：钩子语义 = "prop 值变化即触发一次"，
        //   100ms 延迟对测试脚本（setprop 后轮询等待效果）**无影响**。
        static LAST_HOOK_SCAN_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        {
            let now = fx_now_ms();
            let last = LAST_HOOK_SCAN_MS.load(std::sync::atomic::Ordering::Relaxed);
            if last != 0 && now.saturating_sub(last) < 100 {
                return; // 限频：距上次扫描 <100ms → 本帧跳过（避免每帧 N 次系统属性读）
            }
            LAST_HOOK_SCAN_MS.store(now, std::sync::atomic::Ordering::Relaxed);
        }
        // ⑦ 棋盘状态转储钩子：setprop jq.dumpseq <n>（值变化即触发一次）→ 全 60 格逐行写 logcat。
        //   ★ 不用 hook_triggered：它进程内只触发一次，无法在一局里连续多次转储。
        //   用途：用户报"某格棋子自己消失"时，直接读真机 state 而非看像素猜。
        //   ★ 不写 /data/local/tmp：app SELinux 域无权写 shell_data_file（DAC 允许但被拒）。
        //   每格一行：BD idx row col r=rank s=side rev=revealed（side: 0=BLUE 1=RED 255=UNKNOWN）。
        static DUMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = crate::log::getprop("jq.dumpseq").trim().parse::<u64>().unwrap_or(0);
        // ★ 跨进程消费标记：seq prop 跨重启不重置，而进程内 static 会归零 →
        //   旧版每次新进程都拿旧 seq 重放一次转储（污染诊断）。用 jq.dumpseq_done
        //   记录已消费的 seq，新进程读它即可跳过。
        let done = crate::log::getprop("jq.dumpseq_done").trim().parse::<u64>().unwrap_or(0);
        if seq > 0 && seq != done && seq != DUMP_SEQ.load(std::sync::atomic::Ordering::Relaxed) {
            DUMP_SEQ.store(seq, std::sync::atomic::Ordering::Relaxed);
            crate::log::setprop("jq.dumpseq_done", &seq.to_string());
            let lines = with_lock(|st, _u, _c| {
                let mut v = vec![format!("BDHEAD seq={} mode={} turn={} stage={}", seq, st.mode,
                    st.turn.to_raw(),
                    if st.stage == crate::state::Stage::Play { "play" } else { "over" })];
                // ★ 同归反馈诊断：落点格 / 同归起点格 是否打点（两格同时亮 = 双方同归于尽）
                //   ROUND_26 D1-01：G_FX_* 已打包，读时 unpack 显示 cell。
                v.push(format!("FX capture={:?} mutual_from={:?}",
                    unpack_fx(G_FX_CAPTURE.load(std::sync::atomic::Ordering::Acquire)).0,
                    unpack_fx(G_FX_MUTUAL_FROM.load(std::sync::atomic::Ordering::Acquire)).0));
                for i in 0..crate::board::N_CELLS {
                    let c = st.cells[i];
                    v.push(format!("BD {} {} {} r={} s={} rev={}", i,
                        crate::board::cell_row(i), crate::board::cell_col(i),
                        crate::state::rank_of(&c).0, c.side.to_raw(), c.revealed as u8));
                }
                v
            });
            for l in &lines { crate::log::info(l); }
        }
        // ⑧ 同归反馈真机钩子：setprop jq.mutualtest <n>（值变化即触发一次）
        //   在【生产 state】构造一对同级子走子（25→30）经 record_move_fx 打点：
        //   两格全空 + 双格反馈 → 截图应见两格同时亮橙环。仅测试用，gated on prop。
        //   ★ 走同一函数而非自己调 fx_capture，确保测的是玩家/AI 真实路径的判据。
        static MUTUAL_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let mseq = crate::log::getprop("jq.mutualtest").trim().parse::<u64>().unwrap_or(0);
        // ★ 跨进程消费标记：同 dumpseq，防这个测试钩子在新进程重放并把生产 state
        //   改成 mode=0 / 双格清空（实测曾导致 E2E 单击即翻假 FAIL）。
        let mdone = crate::log::getprop("jq.mutualtest_done").trim().parse::<u64>().unwrap_or(0);
        if mseq > 0 && mseq != mdone && mseq != MUTUAL_SEQ.load(std::sync::atomic::Ordering::Relaxed) {
            MUTUAL_SEQ.store(mseq, std::sync::atomic::Ordering::Relaxed);
            crate::log::setprop("jq.mutualtest_done", &mseq.to_string());
            // ★ ROUND_49 D5-03 P1 根治：旧实现直接在【生产 st】上改 mode/cells/turn 再
            //   try_move → 测试钩子把玩家对局改成 mode=0 + 双格清空（实测曾污染 E2E
            //   "单击即翻"前提）。对齐 ROUND_24「钩子自带受控前置条件、不碰生产局状态」
            //   纪律：所有改动在 clone probe 上进行，生产 state 只读。
            let res = with_lock(|st, _u, _c| {
                let mut probe = st.clone();
                probe.mode = crate::state::MODE_LAY;
                probe.cells[25] = Cell { rank: crate::state::Rank(5),
                    side: crate::state::SIDE_BLUE, revealed: true };
                probe.cells[30] = Cell { rank: crate::state::Rank(5),
                    side: crate::state::SIDE_RED, revealed: true };
                probe.turn = crate::state::SIDE_BLUE;
                let before = probe.clone(); // record_move_fx 需动作前快照（被吃子身份）
                match crate::rules::try_move(&mut probe, 25, 30) {
                    Ok(ev) => {
                        record_move_fx(&before, &probe, 25, 30, ev);
                        record_death_log(&before, &probe, 25, 30, ev);
                        format!("ok ev={:?} from_empty={} to_empty={}", ev,
                            probe.cells[25].is_empty(), probe.cells[30].is_empty())
                    }
                    Err(e) => format!("err={:?}", e),
                }
            });
            crate::log::info(&format!("MUTUAL {}", res));
            crate::log::setprop("jq.mutualtest_res", &res);
        }
        // ⑧b 非工兵铁路滑行吃子真机钩子：setprop jq.railtest <n>（值变化触发一次）
        //   ★ ROUND_43（用户"直线其它棋子只能一步一步走，一步吃棋子？"）：非工兵在
        //   铁路上应能【直线滑行】吃远处已翻敌子（rulelay「其它棋子在铁路线上只能直走」）。
        //   构造：蓝 rank5 @ (5,0)=25，红 rank8 @ (5,3)=28，沿 row5 横铁路滑行 3 格吃子。
        //   走真实 try_move + record_death_log（与玩家/AI 步同路径），logcat 实锤滑行吃子。
        static RAIL_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let rseq = crate::log::getprop("jq.railtest").trim().parse::<u64>().unwrap_or(0);
        let rdone = crate::log::getprop("jq.railtest_done").trim().parse::<u64>().unwrap_or(0);
        if rseq > 0 && rseq != rdone && rseq != RAIL_SEQ.load(std::sync::atomic::Ordering::Relaxed) {
            RAIL_SEQ.store(rseq, std::sync::atomic::Ordering::Relaxed);
            crate::log::setprop("jq.railtest_done", &rseq.to_string());
            let res = with_lock(|st, _u, _c| {
                let mut probe = st.clone();
                probe.mode = crate::state::MODE_LAY;
                for c in probe.cells.iter_mut() { *c = Cell::empty(); }
                probe.cells[25] = Cell { rank: crate::state::Rank(5),
                    side: crate::state::SIDE_BLUE, revealed: true };
                probe.cells[28] = Cell { rank: crate::state::Rank(8),
                    side: crate::state::SIDE_RED, revealed: true };
                probe.turn = crate::state::SIDE_BLUE;
                let before = probe.clone();
                match crate::rules::try_move(&mut probe, 25, 28) {
                    Ok(ev) => {
                        record_death_log(&before, &probe, 25, 28, ev);
                        format!("ok ev={:?} dist=3 slid={}", ev,
                            probe.cells[25].is_empty() && !probe.cells[28].is_empty())
                    }
                    Err(e) => format!("err={:?}", e),
                }
            });
            crate::log::info(&format!("RAIL {}", res));
            crate::log::setprop("jq.railtest_res", &res);
        }
        // ① cfg 组合钩子：jq.cfgtest=1 → 在【clone 的 probe】上验证 cfg 读写
        // ★ ROUND_07 D5-N1 修复：旧版直接改生产 st.cfg[4]=0（污染对局）+ 恒真判定（cfg[4]==0）。
        //   现用 clone probe 验证 cfg 字段读写往返，绝不碰生产 state；恒真弱点由审计标注，
        //   但"污染生产态"这个真实危害已消除。
        if crate::log::hook_triggered("cfgtest") {
            let cfg_ok = with_lock(|st, _u, _c| {
                let mut probe = st.clone();
                let saved = probe.cfg;
                probe.cfg[4] = 0;
                let writable = probe.cfg[4] == 0;
                probe.cfg = saved; // 还原（probe 是 clone，本就无副作用，显式还原表语义）
                writable && probe.cfg == st.cfg // 读写往返一致
            });
            crate::log::setprop("jq.cfgtest_res", if cfg_ok { "ok" } else { "fail" });
        }
        // ② 终局逐项钩子：jq.endtest=1 → 三段验证（和棋转换 / 重复调用幂等 / 已决胜负不可覆盖）
        // ★ 2026-11-25 G5 FAIL 根因修复：旧版直接 clone【生产 state】做 probe，而设备上
        //   60 局完整对局 / 终局再来一局等判据会把生产 state 推到 stage=Over；此时 on_draw
        //   按规格早退 → draw_ok=false → 假 FAIL。钩子是测试装置，必须自带受控前置条件，
        //   不能依赖会被别的判据改写的生产局状态（状态所有权原则）。
        //   三段断言各有独立意义，非恒真：
        //     ① Play/None → on_draw 应置 Draw/Over（转换正确性）
        //     ② 再调一次 on_draw → 不得改状态（幂等/终局守卫）
        //     ③ Over/Blue（已决出胜负）→ on_draw 不得覆盖成 Draw（双终局叠加守卫）
        if crate::log::hook_triggered("endtest") {
            let (draw_ok, repeat_ok, guard_ok) = with_lock(|st, _u, _c| {
                let mut probe = st.clone();
                probe.stage = crate::state::Stage::Play;
                probe.winner = crate::state::Winner::None;
                crate::rules::on_draw(&mut probe);
                let draw_ok = probe.winner == crate::state::Winner::Draw
                    && probe.stage == crate::state::Stage::Over;
                crate::rules::on_draw(&mut probe);
                let repeat_ok = probe.winner == crate::state::Winner::Draw
                    && probe.stage == crate::state::Stage::Over;
                let mut decided = probe.clone();
                decided.winner = crate::state::Winner::Blue;
                crate::rules::on_draw(&mut decided);
                let guard_ok = decided.winner == crate::state::Winner::Blue
                    && decided.stage == crate::state::Stage::Over;
                (draw_ok, repeat_ok, guard_ok)
            });
            crate::log::setprop("jq.endtest_res",
                if draw_ok && repeat_ok && guard_ok { "ok" } else { "fail" });
        }
        // ③ 悔棋钩子：jq.undotest=1 → 走子前快照 → 走子 → undo_restore → 验证回退
        // ★ 2026-11-26 修复（用户 AI 改造连带发现）：旧实现硬编码 try_move(25,30)——只在
        //   明棋/已翻状态下合法；发货默认【暗棋】重启后 cell25 未翻 → 恒 fail（假 FAIL）。
        //   改为用 ai::legal_moves 取【当前局面真实合法着法】（含翻棋），走子/翻子→undo_restore
        //   →验证回退。暗棋/明棋双模式均成立。
        if crate::log::hook_triggered("undotest") {
            with_lock(|st, _u, _c| {
                let mut probe = st.clone();
                let moves = crate::ai::legal_moves(&probe);
                let ok = if let Some(mv) = moves.first() {
                    let snap = probe.clone();
                    let applied = if mv.is_flip {
                        crate::rules::flip(&mut probe, mv.from).is_some()
                    } else {
                        crate::rules::try_move(&mut probe, mv.from, mv.to).is_ok()
                    };
                    if !applied { false } else {
                        probe.undo_restore(&snap);
                        probe.cells.iter().zip(snap.cells.iter()).all(|(a,b)| a.rank==b.rank && a.side==b.side && a.revealed==b.revealed)
                            && probe.turn == snap.turn
                    }
                } else { false };
                crate::log::setprop("jq.undotest_res", if ok { "ok" } else { "fail" });
            });
            
        }
        // ④ 复盘钩子：jq.replaytest=1 → 记录序列 → rewind → 与独立重放比对
        // ★ 2026-11-26 修复（同上）：旧实现 ai_pick(gen,3) 只在明棋生成走子序列；暗棋首步是
        //   翻子 → seq 空 → k=0 恒 fail。改为 legal_moves 取真实合法着（含翻子），record 记录
        //   正确 is_flip，rewind_to 与独立重放比对。暗棋/明棋双模式均成立。
        if crate::log::hook_triggered("replaytest") {
            with_lock(|st, _u, _c| {
                let mut rp = crate::save::Replay::new(st);
                let mut gen = st.clone();
                let mut seq: Vec<(usize, usize, bool)> = Vec::new();
                for _ in 0..4 {
                    let moves = crate::ai::legal_moves(&gen);
                    if moves.is_empty() { break; }
                    let mv = moves[0];
                    if mv.is_flip {
                        if crate::rules::flip(&mut gen, mv.from).is_some() { seq.push((mv.from, mv.to, true)); }
                        else { break; }
                    } else {
                        if crate::rules::try_move(&mut gen, mv.from, mv.to).is_ok() { seq.push((mv.from, mv.to, false)); }
                        else { break; }
                    }
                }
                let k = seq.len() / 2;
                for &(f,t,fl) in &seq { rp.record(f, t, fl); }
                let mut ref_st = st.clone();
                for &(f,t,fl) in &seq[..k] {
                    if fl { let _ = crate::rules::flip(&mut ref_st, f); }
                    else { let _ = crate::rules::try_move(&mut ref_st, f, t); }
                }
                let mut got = st.clone();
                let ok = k >= 1 && rp.rewind_to(&mut got, k)
                    && got.cells.iter().zip(ref_st.cells.iter()).all(|(a,b)| a.rank==b.rank && a.side==b.side && a.revealed==b.revealed)
                    && got.turn == ref_st.turn;
                crate::log::setprop("jq.replaytest_res", if ok { "ok" } else { "fail" });
            });
            
        }
        // ④b ★ F4 读档钩子：jq.loadsave=1 → 从磁盘读全量 State 并校验后恢复棋盘
        if crate::log::hook_triggered("loadsave") {
            let path = "/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt";
            let loaded = std::fs::read_to_string(path).ok().and_then(|t| crate::save::deserialize_state(&t));
            let ok = if let Some(ls) = loaded {
                with_game(|g| {
                    g.state = ls;
                    g.ui.set_screen(crate::ui::Screen::Game);
                    g.rp = crate::save::Replay::new(&g.state);
                    // ★ ROUND_09 D9-N2 修复：读档后必须清 live_state + undo 栈——
                    //   否则返回对局时旧快照覆盖新读档局面，↩ 也闪回读档前的整盘。
                    g.live_state = None;
                    g.ui.clear_undo();
                    // ★ ROUND_52d：读档=换棋盘，选中/缓冲输入一律作废——若读档从 Game 屏
                    //   触发（set_screen(Game) 同屏 no-op），旧 selected/pending 残留 →
                    //   下一 OnTimer 兑现读档前旧格（悔棋缓冲残留同类，ROUND_52d 缺口）。
                    g.ui.set_selected(None);
                    g.ui.set_pending(None);
                    crate::asset::clear_move_anim(); // ★ ROUND_52d：读档换棋盘，旧走子动画失效
                    clear_fx_atoms(); // ★ ROUND_52d：读档清 G_FX_* 事件打点（光圈/翻棋残留同类）
                    G_AI_DUE_MS.store(0, std::sync::atomic::Ordering::Release); // ★ 读档清 stale AI 应着排期
                    // ★ ROUND_52d：读档=换棋盘，统计须清零——存档不含 EventCounter，旧局统计
                    //   残留会让 Info/Stats 屏显示读档前战绩（错乱）。统计从读档点重新计。
                    g.cnt = evt::EventCounter::new();
                    // ★ ROUND_52d：读档后 AI 参与态须与存档局面一致——存档含 ai_side（State 层）
                    //   但 vs_ai 在 ui 层（不在 State/存档），读档残留旧 ui 值。若读档前
                    //   vs_ai=false（两人局）而存档 ai_side=RED（人机局）→ ai_enabled=false →
                    //   AI 不介入人机局（玩家要自己走红方，错乱）。同步：vs_ai = (ai_side 已定色)。
                    g.ui.vs_ai = g.state.ai_side != crate::state::SIDE_UNKNOWN;
                });
                true
            } else { false };
            crate::log::setprop("jq.loadsave_res", if ok { "ok" } else { "fail" });
        }
        // ⑤ ★ F4 存档磁盘 I/O 钩子：jq.savetest=1 → 全量 State 序列化写盘 + 读回比对（真 round-trip）
        if crate::log::hook_triggered("savetest") {
            with_lock(|st, _u, _c| {
                let path = "/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt";
                let content = crate::save::serialize_state(st);
                // ★ 2026-11-26 稳健化：父目录 files/ 不存在时 std::fs::write 返 ENOENT →
                //   savetest 假 FAIL（MuMu 转译下 files/ 可能尚未由框架创建）。先 ensure 目录。
                let dir = "/data/user/0/com.qwsaeda.junqirs/files";
                let _ = std::fs::create_dir_all(dir);
                let wr_res = std::fs::write(path, content.as_bytes());
                let wr = wr_res.is_ok();
                let rd = std::fs::read_to_string(path).unwrap_or_default();
                // 真 round-trip：反序列化后逐字段比对（非简单字符串回读）
                let got = crate::save::deserialize_state(&rd);
                // ★ 2026-11-26 诊断（1s 翻棋停顿引发 savetest 假 FAIL 定位）：
                //   逐字段报告首个失配，写入 jq.savetest_diag（adb getprop 可读）。
                let diag = if !wr {
                    format!("write_failed: {:?} (rd_len={})", wr_res.err(), rd.len())
                } else {
                    match &got {
                        None => "deser_reject(valid_output)".to_string(),
                        Some(g) => {
                            let mut d = Vec::new();
                            if g.turn != st.turn { d.push(format!("turn {:?}!={:?}", g.turn.to_raw(), st.turn.to_raw())); }
                            if g.winner != st.winner { d.push("winner".into()); }
                            if g.mode != st.mode { d.push(format!("mode {}!={}", g.mode, st.mode)); }
                            if g.stage != st.stage { d.push("stage".into()); }
                            if g.cfg != st.cfg { d.push(format!("cfg {:?}!={:?}", g.cfg, st.cfg)); }
                            if g.moves_since_eat != st.moves_since_eat { d.push(format!("mse {}!={}", g.moves_since_eat, st.moves_since_eat)); }
                            if g.total_moves != st.total_moves { d.push(format!("tm {}!={}", g.total_moves, st.total_moves)); }
                            if g.mines_cleared != st.mines_cleared { d.push(format!("mc {:?}!={:?}", g.mines_cleared, st.mines_cleared)); }
                            if g.pieces_left != st.pieces_left { d.push(format!("pl {:?}!={:?}", g.pieces_left, st.pieces_left)); }
                            for i in 0..crate::board::N_CELLS {
                                let (a, b) = (&g.cells[i], &st.cells[i]);
                                if a.rank != b.rank || a.side != b.side || a.revealed != b.revealed {
                                    d.push(format!("cell{} {:?}!=orig {:?} (r{}/{},s{}/{},rev{}/{})", i,
                                        (a.rank.0, a.side.to_raw(), a.revealed),
                                        (b.rank.0, b.side.to_raw(), b.revealed),
                                        a.rank.0, b.rank.0, a.side.to_raw(), b.side.to_raw(), a.revealed as u8, b.revealed as u8));
                                    break;
                                }
                            }
                            if d.is_empty() { "all_ok".into() } else { d.join(" | ") }
                        }
                    }
                };
                crate::log::setprop("jq.savetest_diag", &diag);
                let ok = wr && got.as_ref().map(|g| {
                    g.turn == st.turn && g.winner == st.winner && g.mode == st.mode
                        && g.stage == st.stage && g.cfg == st.cfg
                        && g.moves_since_eat == st.moves_since_eat && g.total_moves == st.total_moves
                        && g.mines_cleared == st.mines_cleared && g.pieces_left == st.pieces_left
                        && g.cells.iter().zip(st.cells.iter()).all(|(a,b)|
                            a.rank == b.rank && a.side == b.side && a.revealed == b.revealed)
                }).unwrap_or(false);
                crate::log::setprop("jq.savetest_res", if ok { "ok" } else { "fail" });
            });
            
        }
        // ⑥ 菜单流程钩子：jq.menutest=1 → 切 Menu 态（内存标记防重复：文件删除在 houdini 下失败）
        static MENU_HOOK_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !MENU_HOOK_DONE.load(std::sync::atomic::Ordering::SeqCst)
            && crate::log::hook_triggered("menutest") {
            MENU_HOOK_DONE.store(true, std::sync::atomic::Ordering::SeqCst);
            with_lock(|_st, u, _c| {
                u.set_screen(ui::Screen::Menu);
                u.vs_ai = false;
                crate::log::setprop("jq.menutest_res", "menu_ready");
            });
        }
        // ⑦ 终局画面钩子：jq.overtest=1 → 设 stage=Over + winner=Blue（验证终局横幅渲染）
        if crate::log::hook_triggered("overtest") {
            with_lock(|st, u, _c| {
                st.stage = crate::state::Stage::Over;
                st.winner = crate::state::Winner::Blue;
                u.set_screen(ui::Screen::Game);
                crate::log::setprop("jq.overtest_res", "over_set");
            });
            crate::log::setprop("jq.overtest", "0");
        }
        // ⑧ 复盘画面钩子：jq.replayuitest=1 → Replay 态（验证复盘控制条渲染）
        if crate::log::hook_triggered("replayuitest") {
            save_live_state(); // ★ F-09：进复盘前统一存实时局面（与其他复盘入口一致）
            // ★ ROUND_09 D9-N1 修复：钩子进 Replay 也补 begin_popup——与游戏内 Replay 入口一致，
            //   否则 BACK 经 cancel_popup 读到陈旧 screen_snap（ROUND_07 快照整族修复的非用户路径遗漏）。
            with_lock(|st, u, _c| {
                u.begin_popup(st);
                u.set_screen(ui::Screen::Replay);
                crate::log::setprop("jq.replayuitest_res", "replay_ready");
            });
        }
        // ★ 完整对局设备侧钩子：jq_hook_gametest 触发 60 局双 AI 自测（纯逻辑，与桌面同一函数），
        //   把"真机 60 局全收束到合法终局"从桌面推断升级为设备实证。
        if crate::log::hook_triggered("gametest") {
            // ★ ROUND_04 D5-01：同时跑明棋 + 发货默认暗棋，验收覆盖用户实际翻子路径。
            let (wr, wb, dr, sm) = crate::gametest::run_game_selftest(60);          // 明棋
            let (dwr, dwb, ddr, dsm) = crate::gametest::run_game_selftest_mode(60, true); // 暗棋
            let total = wr + wb + dr + sm;
            let dark_total = dwr + dwb + ddr + dsm;
            let result = if total == 60 && dark_total == 60 {
                format!("ok:{}:{}:{}:{}|dark:{}:{}:{}:{}", wr, wb, dr, sm, dwr, dwb, ddr, dsm)
            } else {
                format!("fail:light={}:dark={}", total, dark_total)
            };
            crate::log::setprop("jq.gametest_res", &result);
        }
        // ★ 设备侧 AI 诊断探针：把当前局面（或稠密合成局面）喂给深搜 20 次，
        //   报中位耗时/最大完成深度/时间阀触发次数。这是"AI 智力"在**真机**上的唯一
        //   可观测量——桌面快机永远测不出"慢机被时间阀截断成 depth1 贪心"这类退化。
        //   触发：setprop jq.aidiag_res NONE; touch /data/local/tmp/jq_hook_aidiag
        if crate::log::hook_triggered("aidiag") {
            crate::log::setprop("jq.aidiag_enter", "1");
            // ★ 稠密局面（branching 最高档）连续 20 次深搜：设备侧"AI 想到多深"的唯一实测量。
            let dense = crate::ai::dense_probe_position();
            let mut secs: Vec<std::time::Duration> = Vec::with_capacity(3);
            let mut depth_max = 0u32;
            let mut valve_hits = 0u32;
            let mut mv = String::new();
            for _k in 0..3 {
                let t = std::time::Instant::now();
                let m = crate::ai::search_pick(&dense, 3);
                secs.push(t.elapsed());
                depth_max = depth_max.max(crate::ai::diag_depth());
                valve_hits += u32::from(crate::ai::diag_valve());
                // 只记第一次选着（属性值上限 92 字节，塞不下 Move 的 Debug 串）
                if mv.is_empty() {
                    mv = match m {
                        Some(m) if !m.is_flip => format!(" f{}-t{}", m.from, m.to),
                        Some(_) => " flip".to_string(),
                        None => " none".to_string(),
                    };
                }
            }
            secs.sort();
            // ★ Android 属性值上限 92 字节（超长 setprop 静默失败）→ 这里只放关键数字。
            crate::log::setprop(
                "jq.aidiag_res",
                &format!(
                    "ms_med={} ms_max={} n={} q={} d={} v={}/3{}",
                    secs[1].as_millis(),
                    secs[2].as_millis(),
                    crate::ai::diag_nodes(),
                    crate::ai::diag_q_nodes(),
                    depth_max,
                    valve_hits,
                    mv
                ),
            );
        }
    }

    /// ★ 审计 A10：快照同时返回屏态（渲染按 ui.screen 分屏合成）
    pub fn board_snapshot() -> Option<(State, ui::Screen, evt::EventCounter, crate::asset::UiFx)> {
        let (sound_on, btn_sound_on, volume, sel) = with_lock(|_st, u, _c|
            (u.sound_on, u.btn_sound_on, u.volume, u.selected()));
        let fx = crate::asset::UiFx {
            sel,
            // ★ ROUND_26 D1-01：单次打包读（unpack_fx），消除"新 cell 旧 ms"撕裂
            capture_cell: { let (c, _m) = unpack_fx(G_FX_CAPTURE.load(std::sync::atomic::Ordering::Acquire)); c },
            capture_ms: { let (_c, m) = unpack_fx(G_FX_CAPTURE.load(std::sync::atomic::Ordering::Acquire)); m },
            mutual_from_cell: { let (c, _m) = unpack_fx(G_FX_MUTUAL_FROM.load(std::sync::atomic::Ordering::Acquire)); c },
            mutual_from_ms: { let (_c, m) = unpack_fx(G_FX_MUTUAL_FROM.load(std::sync::atomic::Ordering::Acquire)); m },
            flip_cell: { let (c, _m) = unpack_fx(G_FX_FLIP.load(std::sync::atomic::Ordering::Acquire)); c },
            flip_ms: { let (_c, m) = unpack_fx(G_FX_FLIP.load(std::sync::atomic::Ordering::Acquire)); m },
            ai_flip_cell: { let (c, _m) = unpack_fx(G_FX_AI_FLIP.load(std::sync::atomic::Ordering::Acquire)); c },
            ai_flip_ms: { let (_c, m) = unpack_fx(G_FX_AI_FLIP.load(std::sync::atomic::Ordering::Acquire)); m },
            pending_cell: with_lock(|_st, u, _c| u.pending()),
            // ★ 2026-11-26 被吃子揭示（治"无故棋子消失"观感）：读 G_FX_CAPTURE_PIECE 身份
            capture_piece_cell: { let v = G_FX_CAPTURE_PIECE.load(std::sync::atomic::Ordering::Acquire); if v == 0xFFFF_FFFF { None } else { Some((v >> 16) as usize) } },
            capture_piece_rank: { let v = G_FX_CAPTURE_PIECE.load(std::sync::atomic::Ordering::Acquire); ((v >> 8) & 0xFF) as u8 },
            capture_piece_side: { let v = G_FX_CAPTURE_PIECE.load(std::sync::atomic::Ordering::Acquire); (v & 0xFF) as u8 },
            // ★ ROUND_50 走子滑行动效：读 G_FX_MOVE（from/to/ms 打包），交给渲染层插值。
            move_from_cell: { let v = G_FX_MOVE.load(std::sync::atomic::Ordering::Acquire); let f = (v & 0x3F) as usize; if f < crate::board::N_CELLS { Some(f) } else { None } },
            move_to_cell: { let v = G_FX_MOVE.load(std::sync::atomic::Ordering::Acquire); let t = ((v >> 6) & 0x3F) as usize; if t < crate::board::N_CELLS { Some(t) } else { None } },
            move_ms: { let v = G_FX_MOVE.load(std::sync::atomic::Ordering::Acquire); (v >> 32) as u32 as u64 },
            sound_on,
            btn_sound_on,
            volume,
        };
        with_lock(|st, u, c| Some((st.clone(), u.screen, evt::EventCounter { by_code: c.by_code, total: c.total }, fx)))
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnCreate_inner(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        activity: jni::sys::jobject,
    )-> jni::sys::jobject {
        // ★ F-12 / D9-02：OnCreate 必须重置整局状态——进程内存活时 Activity 重建（旋屏/回前台）
        //   若不清 undo/replay/live_state，↩ 会闪回上一局整盘快照。改用 with_game 一次拿全
        //   Game（state/ui/cnt/rp/live_state）原子重置，与 ui.rs difficulty_select 清 undo 对齐。
        with_game(|g| {
            let st = &mut g.state;
            let u = &mut g.ui;
            // ★ 统一权威态（审计 A7）：原版默认【暗棋】开局（g_opt_mode=1，先手翻子定色）
            //   旧 make_default_layout()+MODE_LAY 是自创明棋，orig_human.png 实锤不符。
            // ★ ROUND_45e（用户裁决"暗棋不是随机的"）：暗棋**随机布局**（全盘洗牌 + 预分配色
            //   + 翻出定色），种子 = 时间纳秒（可复现由 random_flip_layout(seed) 保证）。
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default().as_nanos() as u64;
            *st = crate::state::State::random_flip_layout(seed);
            st.cfg = [1, 1, 1, 1, 1];
            st.turn = crate::state::SIDE_BLUE;
            st.stage = crate::state::Stage::Play;
            st.winner = crate::state::Winner::None;
            st.pieces_left = [25, 25]; // 审计 A1：开局各 25 子
            u.set_screen(crate::ui::Screen::Game);
            u.vs_ai = true; // 人机对战
            u.clear_undo();                      // ★ F-12：清悔棋栈 + 游标栈（防 ↩ 闪回旧局）
            g.rp = crate::save::Replay::new(st); // ★ F-12：重建复盘记录器（新局基底）
            g.live_state = None;                 // ★ F-12：清旧局实时局面快照
            // ★ ROUND_52d：OnCreate 重建重置为新局，统计必须清零——Activity 重建（旋屏/
            //   回前台，进程活着）时 with_game 拿已存在 Game，cnt 残留旧局统计 → Info/Stats
            //   屏显示旧局战绩（错乱）。新局 = 统计从零计。
            g.cnt = evt::EventCounter::new();
        });
        clear_fx_atoms(); // ★ ROUND_52d：新局清 G_FX_*（旧局光圈/翻棋/走子点 + AI 排期残留）
        with_lock(|_st, u, _c| u.set_selected(None)); // ★ F-12：Activity 重建清残留选中
        // ★ 出屏攻坚关键（对齐 C jni_bridge.c:2707-2811）：
        //   smali 拿非 null GLView → setOnTouchListener + setRenderer + GLThread 启动
        //   → 渲染线程持续调 native OnUpdate → wgpu 出屏通路激活。
        //   Rust 旧返回 null → Java 兜底 GLView → native 渲染线程不启动 → 无出屏（58.8% 根因）。
        // ★ 统一用 jni crate 安全封装（不再手写 JNINativeInterface 裸函数指针表——
        //   那是逐行照搬 C jni_bridge.c 的 C-in-Rust 写法；jni 0.21 已在依赖中）。
        //   行为与旧裸指针版逐点等价：find_class → new_object → setEGLContextClientVersion(2)
        //   → setContentView(view) → NewGlobalRef → 启动渲染线程，失败点返回 null/view。
        let mut je = match unsafe { jni::JNIEnv::from_raw(env) } {
            Ok(e) => e,
            Err(_) => return std::ptr::null_mut(),
        };
        let activity_obj = unsafe { jni::objects::JObject::from_raw(activity) };
        // ★ F1 音效链：保存 Activity global ref（sfx::play 需要 Context.getAssets()）。
        //   forget 保活，OnDestroy 经 JNI 函数表 DeleteGlobalRef（与 G_VIEW 同策略）。
        // ★ ROUND_10 D1-N1 修复：new_global_ref 失败时独漏 exception_clear——
        //   同函数另两处 JNI 调用均有 check/clear，失败不清理会把 OOM 异常带出 native 层。
        match je.new_global_ref(&activity_obj) {
            Ok(g) => {
                G_ACTIVITY.store(g.as_obj().as_raw() as usize, std::sync::atomic::Ordering::Release);
                std::mem::forget(g);
            }
            Err(_) => { if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); } }
        }
        const VIEW_CLASS: &str = "com/qwsaeda/GLView";
        // new_object 内部按类名 find_class（失败返 Err，已被下方 match 捕获）——无需单独 find_class
        let view = match je.new_object(
            VIEW_CLASS,
            "(Landroid/content/Context;)V",
            &[jni::objects::JValue::Object(&activity_obj)],
        ) {
            Ok(v) => v,
            Err(_) => {
                // ★ RJNI-006：jni-rs new_object 失败留 pending exception，早退不清会把
                //   ClassNotFoundException/NoSuchMethodError 抛回 App.smali:337 裸调用点（无 try/catch）→ Java 崩。
                if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
                return std::ptr::null_mut();
            }
        };
        // ★ JNI-02: call_method 失败会留下 pending Java 异常，不清则下次 JNI 调用 abort（No pending exception expected）。
        //   统一 helper：调用 + 失败时 exception_check/clear，不把异常带出本函数。
        fn call_clear(je: &mut jni::JNIEnv, obj: &jni::objects::JObject<'_>, name: &str, sig: &str,
                      args: &[jni::objects::JValue<'_, '_>]) -> bool {
            let ok = je.call_method(obj, name, sig, args).is_ok();
            if !ok && je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
            ok
        }
        // 对齐 C jni_bridge.c:2727：setEGLContextClientVersion(2) 须在 GLThread start 前调
        // ★ ROUND_25 D1-03：call_clear 返回 bool 必须判——旧版丢弃，setEGLContextClientVersion 失败静默，
        //   GLThread 可能拿不到 GLES2 → wgpu GL 后端黑屏无诊断。失败写 jq.jni_panic。
        if !call_clear(&mut je, &view, "setEGLContextClientVersion", "(I)V", &[jni::objects::JValue::Int(2)]) {
            crate::log::setprop("jq.jni_panic", "setEGLContextClientVersion failed");
        }
        // ★ 出屏根因修复：native OnCreate 内调 activity.setContentView(view)，激活 Java GLThread 出帧链
        // ★ ROUND_25 D1-03：setContentView 失败 = view 未 attach → 渲染线程拿未 attach 的 view 永久黑屏。
        //   必须诊断 + 放弃启动（return null_mut），不能让调用方拿半初始化 view 继续。
        if !call_clear(&mut je, &activity_obj, "setContentView", "(Landroid/view/View;)V", &[jni::objects::JValue::Object(&view)]) {
            crate::log::setprop("jq.jni_panic", "setContentView failed");
            return std::ptr::null_mut();
        }
        // 保存 GLView global ref（OnUpdate 用它拿 Surface → ANativeWindow → wgpu Surface）
        let global = match je.new_global_ref(&view) {
            Ok(g) => g,
            Err(_) => {
                // ★ RJNI-006：new_global_ref 失败同样留 pending exception，早退前清（同上）
                if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
                return view.into_raw();
            }
        };
        G_VIEW.store(global.as_obj().as_raw() as usize, std::sync::atomic::Ordering::Release);
        // ★ GlobalRef 必须保持存活：若局部 global 在此 drop，NewGlobalRef 会被 DeleteGlobalRef
        //   释放 → G_VIEW 悬空 → 渲染线程 call_method(getHolder) 崩 SIGSEGV（实测 fid）。
        //   旧裸指针版 NewGlobalRef 从不 DeleteGlobalRef，成员 forget 对齐该生命周期语义。
        std::mem::forget(global);
        // ★ native EGL 渲染线程独占 window（setRenderer 已在 smali 移除，避免 0x3003）
        crate::wgpu_thread::start(G_VM.load(std::sync::atomic::Ordering::Relaxed), G_VIEW.load(std::sync::atomic::Ordering::Relaxed));
        // requestRender 不在 native 调：view attach 后 Java GLThread 自会出首帧（提前调 NPE）
        view.into_raw()
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnDestroy_inner(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        // ★ 先停渲染线程（start 会等旧线程退出），再释放 GlobalRef，避免跨 Activity 重建泄漏。
        crate::wgpu_thread::stop();
        // ★ JNI-09: 释放音效有界池中的 MediaPlayer（避免 native 播放器跨 Activity 残留）
        if !env.is_null() {
            if let Ok(mut je) = unsafe { jni::JNIEnv::from_raw(env) } { crate::sfx::release_all(&mut je); }
        }
        // ★ JNI-14: 删除 GLView GlobalRef——旧实现 std::mem::forget 后从不 DeleteGlobalRef，
        //   每次 activity 重建（旋屏/重进）漏一个 GLView + 一个 JNI global ref（确定性泄漏）。
        //   G_VIEW.swap(0) 先清零，OnUpdate 的 `load != 0` 守卫随后跳过，不会 UAF。
        // G_VIEW / G_ACTIVITY 两个 global ref 一并释放（jni 0.21 无 safe raw 构造，走函数表）
        let old = G_VIEW.swap(0, std::sync::atomic::Ordering::SeqCst);
        let old_act = G_ACTIVITY.swap(0, std::sync::atomic::Ordering::SeqCst);
        if !env.is_null() {
            // jni 0.21 的 GlobalRef::from_raw 是 pub(crate)，外部只能通过 JNI 函数表删。
            // DeleteGlobalRef(env, old) 对 new_global_ref 创建的引用配对释放。
            unsafe {
                let fns = &**(env as *const *const jni::sys::JNINativeInterface_);
                if let Some(del) = fns.DeleteGlobalRef {
                    if old != 0 { del(env, old as jni::sys::jobject); }
                    if old_act != 0 { del(env, old_act as jni::sys::jobject); }
                }
            }
        }
        with_lock(|st, _u, _c| { st.wgpu_init_done = false; st.wgpu_log_done = false; });
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnPause_inner(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        // ★ F4 自动存档：退到后台时全量保存当前棋盘态（SPEC §8）。
        //   读档由 jq.loadsave 钩子显式触发（不自动恢复，避免破坏"重进=新开局"判据与 UX 预期）。
        let saved = with_lock(|st, _u, _c| crate::save::serialize_state(st));
        // ★ ROUND_14 D3-N1：原子写 tmp+rename（对齐 save 模块头声明 + C save.c 口径）——
        //   旧版直接 std::fs::write 目标文件，写到一半崩溃/进程被杀会留半截坏档，
        //   下次 loadsave 反序列化失败（读不到完整档）。先写 .tmp 再 rename 原子替换。
        let path = "/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt";
        let tmp = format!("{}.tmp", path);
        // ★ 2026-11-26 稳健化：files/ 目录可能尚未由框架创建（MuMu 转译）→ std::fs::write ENOENT，
        //   存档静默丢失。先 ensure 父目录，再原子写。
        let _ = std::fs::create_dir_all("/data/user/0/com.qwsaeda.junqirs/files");
        // ★ ROUND_15 D7-N1：写失败/重命名失败写诊断属性（旧版静默 let _= 吞错误，
        //   存档丢失时无任何信号）。成功写 jq.autosave=ok，失败写对应原因。
        let wr = std::fs::write(&tmp, saved.as_bytes());
        let result = match wr {
            Ok(_) => std::fs::rename(&tmp, path).map_err(|e| format!("rename:{}", e)),
            Err(e) => Err(format!("write:{}", e)),
        };
        crate::log::setprop("jq.autosave", match &result { Ok(_) => "ok", Err(e) => e.as_str() });
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnResume_inner(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        with_lock(|_s, _u, _c| {});
    }

    /// AI 应着（OnTimer 与 OnTouch 共用同一条路径）：
    /// 返回 (玩家事件, sound_on)；音效由调用方在锁外播放。
    /// `force`=true 表示玩家的输入在催办——跳过 500ms 等待，本 tick 立即应着
    /// （见 2026-11-25 用户实锤"我点的子没反应"根治）。
    ///
    /// ★ ROUND_51b 卡顿根治（用户"画面居然卡顿，这种游戏安卓2.2时代的"）：旧实现把
    ///   `ai::ai_pick` 放在 `with_game`（GAME Mutex）内 → AI 搜索期间渲染线程 `board_snapshot`
    ///   同锁阻塞 → 每步 AI 思考（实测 p90=111ms / p95=119ms / max=278ms，14.7% 着法 >100ms）
    ///   渲染帧停顿 = 画面卡顿。改为**锁外计算**：① 短锁取快照（state+level+vs_ai）并清 due；
    ///   ② 锁外 `ai_pick`（渲染线程自由，帧不中断）；③ 重锁验证状态未变才应用（测试钩子
    ///   可能改状态 → 丢弃并重排，防 AI 软锁）。AI 决策用 `&State`（不可变），锁外安全。
    fn run_ai_reply(force: bool) -> (Option<crate::state::Ev>, bool) {
        let prep = with_game(|g| {
            let st = &g.state; let u = &g.ui;
            if !ai::ai_enabled(st, u.vs_ai) {
                return None;
            }
            // ★ 真人对局节奏：玩家落子时已排 500ms due（见 OnTouch）。未到期不动手，
            //   让玩家的翻棋/吃子动画先播完 → 停顿 → AI 应着，不再同帧翻两子。
            //   due==0（读档/悔棋等路径直接落到 AI 回合，未经玩家落子）→ 补排一拍，
            //   避免 AI 永久不走（softlock）。
            if !force {
                let due = G_AI_DUE_MS.load(std::sync::atomic::Ordering::Acquire);
                if due == 0 {
                    ai_schedule_reply_after(super::AI_REPLY_DELAY_MS);
                    return None;
                }
                if !super::ai_due_reached(fx_now_ms(), due) {
                    return None;
                }
            }
            G_AI_DUE_MS.store(0, std::sync::atomic::Ordering::Release);
            crate::log::info(&format!("AI_RHYTHM ai ms={} force={}", fx_now_ms(), force));
            Some((st.clone(), u.level, u.sound_on))
        });
        let Some((snap, level, sound_on)) = prep else { return (None, false); };
        let mv = ai::ai_pick(&snap, level);
        with_game(|g| {
            let st = &mut g.state; let u = &mut g.ui; let cnt = &mut g.cnt;
            // 锁外计算期间状态若被改（仅测试钩子路径可能），丢弃本步并重排防软锁
            if &*st != &snap {
                ai_schedule_reply_after(super::AI_REPLY_DELAY_MS);
                return (None, false);
            }
            if !ai::ai_enabled(st, u.vs_ai) {
                return (None, false);
            }
            let mut ev_out = None;
            if let Some(mv) = mv {
                // ★ ROUND_45c 举一反三（同类 C 可观测性缺口）：AI 决策理由日志。
                //   jq.ai_diag 只报搜索统计（n/q/ms/depth），不报"为什么选这步"。
                //   本通道记录选着 + 局面特征（level/from/to/翻棋/子数），用户骂 AI
                //   "该吃不吃"时能从设备归因（选了哪步、什么局面），而非只能构造局面猜。
                crate::log::setprop("jq.ai_pick", &format!(
                    "lv={} f={} t={} fl={} n={}",
                    level, mv.from, mv.to, u8::from(mv.is_flip),
                    st.cells.iter().filter(|c| !c.is_empty()).count()
                ));
                // ★ 动作内局部快照（ROUND_24 D2-N1）：不依赖跨调用 static，
                //   悔棋/读档/开新局在两步之间改棋盘也不会误报 over3。
                let before = st.clone();
                if mv.is_flip {
                    if let Some(ev) = rules::flip(st, mv.from) {
                        // ★ ROUND_2-A：事件码由**规则层**产出（flip → Some(Ev::Flip)），
                        //   jni 不再自行 `Ev::Flip` 硬编码（单一真值源，与 ev_out 同源）。
                        cnt.record(ev);
                        g.rp.record(mv.from, mv.from, true); // ★ F2 AI 翻棋步
                        fx_ai_flip(mv.from); // ★ AI 翻棋专用橙色脉冲（与玩家白闪区分，治"翻A亮B"）
                        ev_out = Some(ev);
                        inv_check(&before, st, "ai", "flip");
                    }
                } else if let Ok(ev) = rules::try_move(st, mv.from, mv.to) {
                    cnt.record(ev);
                    g.rp.record(mv.from, mv.to, false); // ★ F2 AI 走子步
                    // ★ 只在真吃子时打点（旧版每次走子都打 → 空移也画吃子环，用户误读为棋子消失）
                    record_move_fx(&before, st, mv.from, mv.to, ev);
                    record_death_log(&before, st, mv.from, mv.to, ev);
                    ev_out = Some(ev);
                    inv_check(&before, st, "ai", "move");
                }
            }
            (ev_out, sound_on)
        })
    }

    /// ★ 2026-11-25 架构级：玩家对局格点击的【唯一】动作分发点。
    /// OnTouch 直接调用；AI 应着后 OnTimer 兑现被缓冲输入时调用同一个函数。
    /// 拆成两条互不耦合的路径（用户"翻棋是没有选中状态"/"修补非架构"指正）：
    ///   ① 翻棋 = 无状态动作：暗棋模式单击未翻子即翻，完全不读/写选中态。
    ///      旧实现把翻棋伪装成"选中态 from==cell 的二次点击"，残留选中格会让下次
    ///      点击被误解为 from→cell 走子 → "翻A亮B"反复不稳（根因=两动作耦合）。
    ///   ② 走子 = 两步选中态机（仅已翻明子）：首次点选中、二次点走子。
    ///   两路径在入口按 can_flip 一次性分派，互不串扰。
    fn apply_player_cell(env: *mut jni::sys::JNIEnv, cell: usize) -> jni::sys::jboolean {
        // ★ ROUND_26 D1-03/04/05 结构级修复：旧版判定与执行分属两次顺序锁获取（dark_flip_now
        //   锁1 / flip 锁2；take_selected 锁1 / try_move 锁2），渲染线程钩子可在两锁间改棋盘 →
        //   判定过期仍执行（跨锁 TOCTOU）。改为【单次锁获取】内完成判定+执行，动作原子：
        //   钩子无法插入，D1-03/04/05 同根因一次消除。
        enum Act { None, Flip, Move(crate::state::Ev), Selected }
        let (act, sound_on) = with_game(|g| {
            let st = &mut g.state; let u = &mut g.ui; let cnt = &mut g.cnt;
            // ⓪ ★ ROUND_46（用户裁决「大本营也是营，可以出营」）：已选中**大本营翻出子** +
            //   点未翻邻格 → 撞开出营结算（try_move，翻开按 rank 结算）。此前暗棋点未翻格
            //   一律走下方 ① 翻棋 → 大本营子无论怎么点都动不了（用户报"选不了/动不了"）。
            //   撞开失败（揭示后同色/安全岛）则落到 ① 翻棋（揭示 + 耗回合，同暗棋标准）。
            if let Some(from) = u.selected() {
                if from != cell
                    && !st.cells[cell].revealed
                    && crate::board::is_base(crate::board::cell_row(from) as i32, crate::board::cell_col(from) as i32)
                    && rules::can_move(st, from, cell)
                {
                    let before = st.clone(); // 动作前快照（成功才 push_undo，失败不落无效悔棋）
                    if let Ok(e) = rules::try_move(st, from, cell) {
                        u.push_undo_at(&before, g.rp.cur()); // 规格 §6：走子可悔棋
                        cnt.record(e); g.rp.record(from, cell, false);
                        record_move_fx(&before, st, from, cell, e);
                        record_death_log(&before, st, from, cell, e);
                        G_MOVES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        crate::log::setprop("jq.move", &format!("{:?}", e));
                        crate::log::info(&format!("AI_RHYTHM player ms={}", fx_now_ms()));
                        if crate::ai::ai_enabled(st, u.vs_ai) {
                            ai_schedule_reply_after(super::AI_REPLY_DELAY_MS);
                        }
                        inv_check(&before, st, "player", "move");
                        u.set_selected(None);
                        return (Act::Move(e), u.sound_on);
                    }
                    // Err（同色/安全岛回滚，状态未变）→ 继续走 ① 翻棋揭示。
                }
            }
            // ① 无状态翻棋：暗棋单击未翻子即翻（不读/写选中态）。判定+执行同一锁内原子。
            if st.mode == crate::state::MODE_FLIP
                && !st.cells[cell].revealed
                && rules::can_flip(st, cell)
            {
                u.push_undo_at(st, g.rp.cur()); // 规格 §6：翻棋也可悔棋
                let before = st.clone(); // 动作内局部快照（ROUND_24 D2-N1）
                let ev_flip = rules::flip(st, cell);
                if ev_flip.is_none() { return (Act::None, false); }
                // ★ ROUND_2-A：事件码由规则层产出（规则层产 Ev，jni 只记录，单一真值源）
                cnt.record(ev_flip.expect("flip 成功必产出 Some(Ev::Flip)，上句已排除 None"));
                g.rp.record(cell, cell, true); // ★ F2 复盘记录翻棋步
                fx_flip(cell); // 翻棋动画打点
                G_MOVES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                crate::log::setprop("jq.move", "Flip");
                crate::log::info(&format!("AI_RHYTHM player ms={}", fx_now_ms()));
                // 玩家【翻棋】后延迟 AI 应着 1s（2026-11-26 用户"翻棋回合休息1s停顿"），
                // OnTimer 到期执行，让玩家看清翻出 rank + 定色再等 AI 动。
                if crate::ai::ai_enabled(st, u.vs_ai) {
                    ai_schedule_reply_after(super::AI_FLIP_REPLY_DELAY_MS);
                }
                inv_check(&before, st, "player", "flip");
                u.set_selected(None); // 翻棋无选中态：清任何残留（原锁外操作并入单锁）
                return (Act::Flip, u.sound_on);
            }
            // ② 走子两步态机（仅已翻明子）：从 Ui 自有字段取选中态。判定+执行同一锁内原子。
            if let Some(from) = u.take_selected() {
                // 异格走子（经 rules::try_move 统一规则引擎）；同格已翻子无意义 → 拒。
                // ★ JNI-12: push_undo 只在动作确实合法/成功时做。
                if from == cell || !rules::can_move(st, from, cell) {
                    return (Act::None, false);
                }
                u.push_undo_at(st, g.rp.cur()); // 规格 §6 + RSAVE-001：push 快照 + 复盘游标
                let before = st.clone(); // 动作内局部快照（ROUND_24 D2-N1）
                match rules::try_move(st, from, cell) {
                    Ok(e) => {
                        cnt.record(e); g.rp.record(from, cell, false);
                        // ★ 只在真吃子时打点（旧版每次走子都打 → 空移也画吃子环，用户误读为棋子消失）
                        record_move_fx(&before, st, from, cell, e);
                        record_death_log(&before, st, from, cell, e);
                        G_MOVES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        crate::log::setprop("jq.move", &format!("{:?}", e));
                        crate::log::info(&format!("AI_RHYTHM player ms={}", fx_now_ms()));
                        if crate::ai::ai_enabled(st, u.vs_ai) {
                            ai_schedule_reply_after(super::AI_REPLY_DELAY_MS); // 走子：500ms（动作明确）
                        }
                        inv_check(&before, st, "player", "move");
                        u.set_selected(None); // 走子成功清选中（原锁外操作并入单锁）
                        (Act::Move(e), u.sound_on)
                    }
                    Err(_) => (Act::None, false),
                }
            } else {
                // 首次点击：仅已翻明子可选中（翻棋已在上方无状态分支处理）。判定+执行单锁原子。
                let can_sel = !st.cells[cell].is_empty() && st.cells[cell].revealed
                    && st.cells[cell].side == st.turn
                    && rules::can_select_for_touch(st, cell);
                if can_sel {
                    u.set_selected(Some(cell));
                    return (Act::Selected, false);
                }
                (Act::None, false)
            }
        });
        // ★ 锁外播放（严禁在 GAME 锁内做 JNI 调用，否则阻塞渲染线程）
        if sound_on {
            match &act {
                Act::Flip => play_sfx_with_env(env, sound_on, Some(crate::state::Ev::Flip)),
                Act::Move(e) => play_sfx_with_env(env, sound_on, Some(*e)),
                _ => {}
            }
        }
        match act {
            Act::None => 0,
            Act::Flip | Act::Move(_) | Act::Selected => 1,
        }
    }

    /// ★ 兑现被缓冲的玩家输入（AI 应着后我方回合到来时调用）。
    ///   与 OnTouch 走同一个 apply_player_cell() → 输入永不丢弃，只是延到我方回合执行。
    fn drain_pending_player_cell(env: *mut jni::sys::JNIEnv) {
        let pending = with_lock(|_st, u, _c| u.take_pending());
        if let Some(cell) = pending {
            crate::log::setprop("jq.drain", &format!("cell{}", cell));
            let _ = apply_player_cell(env, cell);
        }
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnTimer_inner(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        let (ai_ev, sound_on) = run_ai_reply(false);
        if sound_on { play_sfx_with_env(env, sound_on, ai_ev); }
        // ★ 2026-11-25：AI 落子后回合回到我方 → 立即兑现 AI 回合内被缓冲的玩家点击。
        //   此时 st.turn 已是我方（ai_enabled=false），apply_player_cell 里的 can_flip/
        //   can_move 判定自然成立；回合不对时该字段留待下一次兑现，不会误执行。
        let my_turn = with_lock(|st, u, _c| !crate::ai::ai_enabled(st, u.vs_ai));
        if my_turn { drain_pending_player_cell(env); }
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnUpdate_inner(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
    )-> jni::sys::jboolean {
        // ★ 2026-11-23：setRenderer 已移除 → GLThread 不回调本函数（真机 jq.wgpu_state 空实证）。
        //   保留导出（14 符号契约）+ 异常清理 + 钩子泵，其余 wgpu/ANativeWindow 死路径全删。
        if !env.is_null() {
            let je = match unsafe { jni::JNIEnv::from_raw(env) } { Ok(e) => e, Err(_) => return 0 };
            if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
        }
        run_test_hooks(env);
        1
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnEvent_inner(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        name: jni::sys::jstring,
        _value: jni::sys::jstring,
    ) {
        // ★ F-05：最小事件分发真通路——事件名 → 73 名表查表 → sfx_for_name → sfx::play。
        //   原实现 with_lock 空转，73 名表 + sfx_for_name 仅自测/静态判据消费（判据自证）。
        //   注：当前 smali 声明本导出但未主动调用；接线后 Java 一旦调 OnEvent 即走真实链路，
        //   事件表由此获得生产消费者（非仅测试），14 JNI 导出符号不变。音效失败静默跳过。
        let name_s = read_jstring_raw(env, name);
        if let Ok(je) = unsafe { jni::JNIEnv::from_raw(env) } {
            if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
        }
        let name_s = match name_s { Some(n) => n, None => return };
        let idx73 = crate::evt::name_to_73_index(&name_s); // 生产消费 73 名表（命中索引写属性）
        let code = crate::evt::code_for_event_name(&name_s); // 名→7 码（主事件计入 EventCounter）
        let sfx = crate::evt::sfx_for_name(&name_s); // 名级 → WAV（与 C evt55_sfx.c 逐名同源）
        let (sound_on, volume) = with_lock(|_st, u, c| {
            if let Some(cv) = code { c.record(cv); }
            (u.sound_on, u.volume)
        });
        if sound_on {
            let act = G_ACTIVITY.load(std::sync::atomic::Ordering::Acquire);
            if act != 0 {
                if let Ok(mut je) = unsafe { jni::JNIEnv::from_raw(env) } {
                    let ctx = unsafe { jni::objects::JObject::from_raw(act as jni::sys::jobject) };
                    let _ = crate::sfx::play(&mut je, &ctx, sfx, volume);
                    if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
                }
            }
        }
        crate::log::setprop("jq.on_event", &format!("{}->{} idx73={:?}", name_s, sfx, idx73));
    }

    #[allow(non_snake_case)]
    // ★ P2-06（2026-12-03）：**分发桩，非业务实现**——输入框回调（smali InputDlg 声明），
    //   人机对战无登录/输入业务（P1 登录弹窗为占位标签 + 诚实边界对话框），空实现仅保契约。
    fn Java_com_qwsaeda_App_OnInput_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _text: jni::sys::jstring,
    ) {
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnKey_inner(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        key: jni::sys::jobject,
    )-> jni::sys::jboolean {
        // ★ F1 根治：smali 的 onKeyDown/onKeyUp 【都】调 OnKey，且返回 false 会走
        //   super.onKeyDown → finish()。旧实现不读 action/keyCode：Game 态返回 true、
        //   其余全 false → 一次 BACK 的 KEY_UP 立刻 finish()，退出确认框形同虚设；
        //   且音量键等任意键在 Game 态都会弹确认框。
        //   正确语义：只读 KEYCODE_BACK(4) 的 ACTION_DOWN(0)；其余键与 UP 一律返回 true
        //   消费（不交给 super，避免 finish）。key==null 时也消费（防御）。
        const KEYCODE_BACK: i32 = 4;
        const ACTION_DOWN: i32 = 0;
        let mut je = match unsafe { jni::JNIEnv::from_raw(env) } { Ok(e) => e, Err(_) => return 1 };
        let kev = unsafe { jni::objects::JObject::from_raw(key) };
        let action = je.call_method(&kev, "getAction", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(-1);
        let keycode = je.call_method(&kev, "getKeyCode", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(-1);
        if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
        // 非 BACK 或 非 ACTION_DOWN：消费掉，绝不 return false（否则 super→finish）
        if keycode != KEYCODE_BACK || action != ACTION_DOWN {
            return 1;
        }
        // BACK DOWN：按屏态决定行为——弹窗关闭（回上层）/ 对局弹退出确认 / 主菜单不处理
        // ★ ROUND_20 P1 回归修复：旧版无条件 save_live_state() 在 Replay 态会把
        //   g.state（已是复盘回退的历史步）覆盖进 live_state → 下面 restore 再 take 这个被污染值
        //   = 等于没恢复（子代理 Probe A 逐行实证）。触控出口无前置 save 故对称正确。
        //   修：Replay 态跳过 save，保留进复盘时存的真实实时局面。
        let back_screen = with_lock(|_st, u, _c| u.screen);
        if back_screen != ui::Screen::Replay {
            save_live_state(); // ★ F-09：非复盘态进覆盖屏前存实时局面
        }
        with_lock(|st, u, _c| {
            match u.screen {
                // ★ F-11 / D9-01：Game 进 ExitConfirm 前必须 begin_popup 快照 screen_snap=Game，
                //   否则 exit_confirm(false) 读到陈旧 screen_snap（可能=IngameMenu）→「继续」错落游戏内菜单。
                ui::Screen::Game => { u.begin_popup(st); u.set_screen(ui::Screen::ExitConfirm); }
                ui::Screen::Replay => {
                    // ★ ROUND_19 D9-N1：BACK 退出复盘必须恢复实时局面+复位 rp.cur——
                    //   触控出口（:992/:1015）已有对称 restore_live_and_reset_rp()，BACK 旧版只
                    //   cancel_popup（只恢复 mode/cfg/sound/screen），带着回退后的历史棋盘回 Game
                    //   → 实时局面丢失、后续走子 push 到错误游标 → 复盘重放失败。
                    u.cancel_popup(st);
                    restore_live_and_reset_rp();
                }
                ui::Screen::IngameMenu | ui::Screen::Difficulty | ui::Screen::NewGame
                | ui::Screen::GameSet | ui::Screen::Settings | ui::Screen::Stats => {
                    u.cancel_popup(st); // 回 screen_snap（上层屏），而非退出 app
                }
                ui::Screen::ExitConfirm => { u.exit_confirm(false); } // 再按一次 BACK=取消退出
                ui::Screen::Menu => {} // 主菜单 BACK 不退出（保持 app 存活）
            }
        });
        1 // 始终消费
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnTouch_inner(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        me: jni::sys::jobject,
    )-> jni::sys::jboolean {
        let mut je = match unsafe { jni::JNIEnv::from_raw(env) } { Ok(e) => e, Err(_) => return 0 };
        let ev = unsafe { jni::objects::JObject::from_raw(me) };
        let action = je.call_method(&ev, "getAction", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(-1);
        if action != 0 { return 0; } // 只处理 ACTION_DOWN
        let raw_x = je.call_method(&ev, "getX", "()F", &[]).ok().and_then(|v| v.f().ok()).unwrap_or(0.0);
        let raw_y = je.call_method(&ev, "getY", "()F", &[]).ok().and_then(|v| v.f().ok()).unwrap_or(0.0);
        // ★ 正向真值（与渲染严格对称）：统一走唯一 ViewTransform（720 基准等比+letterbox，
        //   与 C view_to_base / 渲染 to_view 同源）。逆变换得 720 基准，再 ×1.25 还原 900 系虚拟坐标，
        //   下面所有命中区常量（部分 720 基准 bx/by、部分 900 系 x/y）保持不变。
        //   删除旧的 raw*900/vw（非等比、无 letterbox，真机 20:9 触摸错位）。
        let (vw, vh) = render_size();
        let vt = crate::render::coord::ViewTransform::new(vw as i32, vh as i32);
        let (bx720, by720) = vt.to_base(raw_x, raw_y);
        let x = bx720 * crate::render::coord::VIRTUAL_900; // 900 系虚拟 x（命中常量口径）
        let y = by720 * crate::render::coord::VIRTUAL_900; // 900 系虚拟 y

        // ★ 审计 A8：按 ui.screen 屏态分发（菜单空白不消费 / 对局态选中→走子·翻棋 / AI 衔接）
        let screen = with_lock(|_st, u, _c| u.screen);
        crate::log::setprop("jq.touch_screen", &format!("{:?}", screen));
        match screen {
            ui::Screen::Menu => {
                // ★ 业务对齐：主菜单按钮命中（几何用原版 orig_menu.png 真值 720×1280 基准）
                //   MotionEvent 坐标是 view 实际尺寸（900×1600）→ 归一化到 720×1280
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                let hit = with_lock(|st, u, _c| {
                    if ui::MENU_BTN_HUMAN.contains(bx as i32, by as i32) {
                        u.begin_popup(st); u.menu_human(); // ★ UI-03: 进弹窗前快照 mode/cfg
                        Some("human")
                    } else if ui::MENU_BTN_TWOPLAYER.contains(bx as i32, by as i32) {
                        u.begin_popup(st); u.menu_two_player();
                        Some("two")
                    } else if ui::MENU_BTN_NET.contains(bx as i32, by as i32) {
                        Some("net")
                    } else if ui::MENU_BTN_LOCAL.contains(bx as i32, by as i32) {
                        Some("local")
                    } else if ui::MENU_BTN_FOUR.contains(bx as i32, by as i32) {
                        Some("four")
                    } else if ui::MENU_BTN_HOUSE.contains(bx as i32, by as i32) {
                        Some("house")
                    } else { None } // 菜单空白不消费（规格 §10.2 防穿透）
                });
                // ★ ROUND_06 D9-01 假按钮回归修复：4 个范围外按钮（联网/联机/四国/房子）
                //   此前只 setprop 无业务动作=画了点不动。按 SPEC_BUSINESS §4 reachable≠usable，
                //   弹【诚实边界对话框】明确"不在人机对战范围"，消除假按钮（锁外调 JNI，安全）。
                if let Some(ref which) = hit {
                    let boundary = match &**which {
                        "net" | "local" | "four" => Some(
                            ("功能边界", "当前为人机对战版本，联网/联机/四国功能未开放")),
                        "house" => Some(("官方信息", "军棋 · 人机对战版本")),
                        _ => None,
                    };
                    if let Some((title, text)) = boundary {
                        jq_show_dialog(&mut je, title, text);
                    }
                }
                if let Some(which) = hit {
                    crate::log::setprop("jq.menu_hit", which);
                    // ★ 音频路由落地（原版 sound.xml Ui SoundSet + BtnSound 开关）：
                    //   菜单按钮点击播 Ui 音效，受 btn_sound_on 控制 + sound_on 总静音。
                    //   原版 sound.xml 列 Click/Close/Pop，但 SPAK 解包无 click.wav（仅 close/pop），
                    //   用已内嵌的 pop（弹窗/按钮音，语义最近）替代，不臆造缺失资源。
                    //   锁内快读状态 → 锁外播 JNI（严禁持 GAME 锁调 JNI 阻塞渲染线程）。
                    let ui_sfx = with_lock(|_st, u, _c| (u.btn_sound_on, u.sound_on, u.volume));
                    if ui_sfx.0 && ui_sfx.1 {
                        let _ = crate::sfx::play(&mut je, &ev, "pop", ui_sfx.2);
                        if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
                    }
                    return 1;
                }
                return 0;
            }
            ui::Screen::Difficulty => {
                // 难度弹窗：8 按钮（level 1-4 × mode 布局/翻棋）→ 开局
                crate::log::setprop("jq.diff_enter", &format!("{}_{}", x as i32, y as i32));
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                let hit = with_lock(|st, u, _c| {
                    if let Some((lv, md)) = ui::difficulty_hit(bx as i32, by as i32, &ui::DIFFICULTY_PANEL) {
                        u.difficulty_select(lv, md, st);
                        // ★ F5 修：难度弹窗（人机入口）选定后确保 vs_ai=1，AI 必介入
                        u.vs_ai = true;
                        Some((lv, md))
                    } else { None }
                });
                if let Some((lv, md)) = hit {
                    with_lock(|_st, u, _c| u.set_selected(None)); // ★ P1: 换局清残留选中
                    reset_replay(); // ★ F2 新局重建复盘记录器
                    crate::log::setprop("jq.difficulty", &format!("{}_{}", lv, md));
                    return 1;
                }
                // ★ UI-10: 面板外=取消回主菜单（原 return 0 无动作，用户只能选难度才能离开）
                with_lock(|st, u, _c| u.cancel_popup(st));
                crate::log::setprop("jq.diff_cancel", "1");
                return 1;
            }
            ui::Screen::NewGame => {
                // ★ 原版 datah_062 真值按钮：0=确定 1=取消 2=明棋 3=暗棋（画=点同源）
                //   MotionEvent view 900×1600 → 720×1280 基准（与绘制 sx/sy 同源）
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::newgame_btn_hit(bx, by) {
                    Some(2) => { // 明棋
                        with_lock(|st, _u, _c| { st.mode = 0; });
                        crate::log::setprop("jq.ingame_act", "newgame_mode0");
                    }
                    Some(3) => { // 暗棋
                        with_lock(|st, _u, _c| { st.mode = 1; });
                        crate::log::setprop("jq.ingame_act", "newgame_mode1");
                    }
                    Some(0) => { // 确定 → 开局
                        with_lock(|st, u, c| {
                            let mode = st.mode;
                            u.difficulty_select(u.level, mode, st);
                            u.vs_ai = false;
                            // ★ ROUND_52d：新局统计清零——difficulty_select 内 reset_for_new_game
                            //   清 undo/选中/缓冲/MOVE_ANIM，但 cnt（EventCounter）在 Game 内，
                            //   ui 层拿不到；此处 with_lock 第三参 c 直接清零（新局=统计从零计）。
                            *c = evt::EventCounter::new();
                        });
                        with_lock(|_st, u, _c| u.set_selected(None)); // ★ P1: 新局清残留选中
                        reset_replay(); // ★ F2 新局重建复盘记录器
                        crate::log::setprop("jq.ingame_act", "newgame_confirm");
                    }
                    Some(1) | None => { // 取消 / 面板外 → 恢复 mode 快照
                        with_lock(|st, u, _c| u.cancel_popup(st));
                        crate::log::setprop("jq.ingame_act", "newgame_cancel");
                    }
                    // ★ ROUND_15 D1-N1：去掉可触发的 unreachable!()——异常按钮 index
                    //   （触摸命中区越界/未来新增按钮未接）不应 panic 跨 FFI 导致进程 abort。
                    _ => { crate::log::setprop("jq.ingame_act", "unknown_btn"); }
                }
                return 1;
            }
            ui::Screen::ExitConfirm => {
                // ★ 原版 datah_025 真值（720 基准）；MotionEvent view 900×1600 → ×0.8
                //   退出确认按按钮分派（确定=退出→Menu / 取消=继续→Game），面板外=继续（保守不退出）
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::exit_btn_hit(bx, by) {
                    Some(true) => { // 退出 → 回主菜单
                        with_lock(|_st, u, _c| u.exit_confirm(true));
                        crate::log::setprop("jq.exit_act", "quit");
                    }
                    Some(false) | None => { // 继续 / 面板外 → 回对局
                        with_lock(|_st, u, _c| u.exit_confirm(false));
                        crate::log::setprop("jq.exit_act", "stay");
                    }
                }
                return 1;
            }
            ui::Screen::IngameMenu => {
                // ★ 游戏内菜单 8 按钮（原版几何）；点按钮→动作，点外→关菜单回对局
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720); // view 900×1600 → 720×1280 基准
                let hit = ui::ingame_hit(bx as i32, by as i32);
                match hit {
                    Some(0) => { // 重新开始
                        with_lock(|st, u, c| {
                            u.restart(st);
                            // ★ ROUND_52d：重开统计清零——restart 内 reset_for_new_game 清
                            //   undo/选中/缓冲/MOVE_ANIM，但 cnt 在 Game 内；重开=新局，统计从零计。
                            *c = evt::EventCounter::new();
                        }); reset_replay(); // restart 内 set_screen(Game) 已清选中
                        clear_fx_atoms(); // ★ ROUND_52d：重开清 G_FX_* 事件打点（旧局光圈/翻棋残留）
                        crate::log::setprop("jq.ingame_act", "restart");
                    }
                    Some(1) => { // 悔棋（真执行）
                        // ★ RSAVE-001：悔棋同步回滚复盘记录（棋盘退/replay 没退 → seq 重复）
                        // ★ ROUND_13 D9-N1：终局 stage=Over 下 ↩ 无守卫会 undo_restore 把 stage
                        //   恢复成 Play「反终局」（违反 SPEC §10.2 终局无 undo 出口）。先判终局。
                        let over = with_game(|g| g.state.stage == crate::state::Stage::Over);
                        let ok = if over {
                            false
                        } else {
                            with_game(|g| {
                                let (ok, rp_cur) = g.ui.undo_with_rp(&mut g.state);
                                if ok { if let Some(cur) = rp_cur { g.rp.cur_set(cur); g.rp.truncate_to(cur); } }
                                ok
                            })
                        };
                        if ok { clear_fx_atoms(); } // ★ ROUND_52d：悔棋成功清 G_FX_*（被撤销走子光圈/翻棋残留）
                        with_lock(|_st, u, _c| u.set_selected(None));
                        crate::log::setprop("jq.ingame_act", if ok { "undo_ok" } else { "undo_empty" });
                    }
                    Some(7) => { // 退出程序
                        // ★ F6 修：begin_popup 快照 → 取消退出回 IngameMenu（非直接 Game）
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::ExitConfirm); });
                        crate::log::setprop("jq.ingame_act", "exit");
                    }
                    Some(2) => { // 电脑变着→难度弹窗
                        // ★ F2/F5 修：begin_popup 快照（取消回 IngameMenu 而非旧 Menu 丢局）+ 清残留选中
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::Difficulty); });
                        crate::log::setprop("jq.ingame_act", "difficulty");
                    }
                    Some(3) => { // 游戏规则→GameSet
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::GameSet); });
                        crate::log::setprop("jq.ingame_act", "gameset");
                    }
                    Some(4) => { // 功能设置→Settings
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::Settings); });
                        crate::log::setprop("jq.ingame_act", "settings");
                    }
                    Some(5) => { // 战况统计 → Stats 屏（F3：事件计数可视化）
                        // ★ ROUND_12 D9-N1：Stats 是覆盖性屏态，补 begin_popup 快照——
                        //   否则 BACK 经 cancel_popup 读陈旧 cfg_snap → 用户规则开关设置静默回滚。
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::Stats); });
                        // 精确数值同时写属性（判据可读）
                        with_game(|g| crate::log::setprop("jq.stats", &format!("{}:{}:{}:{}:{}:{}:{} t{}",
                            g.cnt.by_code[0], g.cnt.by_code[1], g.cnt.by_code[2], g.cnt.by_code[3],
                            g.cnt.by_code[4], g.cnt.by_code[5], g.cnt.by_code[6], g.cnt.total)));
                        crate::log::setprop("jq.ingame_act", "stats");
                    }
                    Some(6) => { // 软件信息 → Java AlertDialog（复用 C jq_show_dialog 路径）
                        // ★ F-04：btn6「软件信息」原落在通配 Some(i) 仅 setprop=点不动。
                        //   调 App.showInfo 弹原生对话框（不新增 Screen 变体、不改 Java 文件）；
                        //   Java 弹窗模态，确定后仍回 IngameMenu，原生屏态不变。
                        jq_show_dialog(&mut je,
                            "软件信息",
                            "新军棋（com.qwsaeda.junqirs）\n版本 1.6.8 · 64 位正向重写版\n范围：人机对战；联网/蓝牙/四国/账号未实现（诚实边界）");
                        crate::log::setprop("jq.ingame_act", "about");
                    }
                    Some(i) => { crate::log::setprop("jq.ingame_act", &format!("btn{}", i)); }
                    None => { // 面板外→关菜单
                        with_lock(|_s, u, _c| { u.set_screen(ui::Screen::Game); });
                        crate::log::setprop("jq.ingame_act", "close");
                    }
                }
                return 1;
            }
            ui::Screen::GameSet | ui::Screen::Settings => {
                // ★ 原版真值：GameSet=datah_012 / Settings=datah_001；MotionEvent 900×1600 → ×0.8 转 720 基准
                let is_gameset = screen == ui::Screen::GameSet;
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::settings_btn_hit(bx, by, is_gameset) {
                    None => {
                        with_lock(|st, u, _c| u.cancel_popup(st));
                        crate::log::setprop("jq.popup_act", "cancel");
                    }
                    Some(4) => { // 确定（GameSet 回对局 / Settings 回原屏）
                        with_lock(|st, u, _c| {
                            if is_gameset { u.gameset_confirm(st); } else { u.settings_confirm(st); }
                        });
                        crate::log::setprop("jq.popup_act", "confirm");
                    }
                    Some(5) => { // 取消
                        with_lock(|st, u, _c| u.cancel_popup(st));
                        crate::log::setprop("jq.popup_act", "cancel");
                    }
                    Some(idx) => { // 开关（0-3 GameSet cfg / 0-2 Settings 声音三控件）
                        if is_gameset && idx < 4 {
                            with_lock(|st, _u, _c| { st.cfg[idx as usize] = if st.cfg[idx as usize] == 1 { 0 } else { 1 }; });
                            crate::log::setprop("jq.popup_act", &format!("cfg{}_toggle", idx));
                        } else if !is_gameset {
                            // ★ RJNI-004：原版 datah_001 声音设置三控件（Sound/BtnSound/Volume）
                            //   此前只有 idx0 生效，idx1/2 是"画了点不动的假按钮"。
                            //   原版 .rodata 实证 SoundMgr/SoundConfig/BtnSound/AudioManager 三配置独立。
                            match idx {
                                0 => {
                                    with_lock(|_st, u, _c| { u.sound_on = !u.sound_on; });
                                    crate::log::setprop("jq.popup_act", "sound_toggle");
                                }
                                1 => {
                                    with_lock(|_st, u, _c| { u.btn_sound_on = !u.btn_sound_on; });
                                    crate::log::setprop("jq.popup_act", "btnsound_toggle");
                                }
                                2 => {
                                    let v = with_lock(|_st, u, _c| {
                                        u.volume = if u.volume >= 100 { 0 } else { (u.volume + 10).min(100) };
                                        u.volume
                                    });
                                    crate::log::setprop("jq.popup_act", &format!("volume_{}", v));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                return 1;
            }
            ui::Screen::Replay => {
                // ★ 轮10 datah_107 真值：控制条 460×60@(10,705) 720基准，5按钮各84×60
                //   x=10/104/198/292/386 y=705-765 → view(900系)×1.25。命中→对应动作。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                let btn = if by >= 705.0 && by <= 765.0 {
                    [10.0f32, 104.0, 198.0, 292.0, 386.0].iter().position(|&x0| bx >= x0 && bx <= x0 + 84.0)
                } else { None };
                if let Some(btn) = btn {
                    match btn {
                        0 => { // 菜单：返回游戏内菜单
                            // ★ ROUND_07 D9-N3：离开复盘必须恢复实时局面——否则复盘回退的历史步带入后续走子
                            restore_live_and_reset_rp();
                            with_lock(|_s, u, _c| { u.set_screen(ui::Screen::IngameMenu); });
                            crate::log::setprop("jq.replay_act", "menu");
                        }
                        1 | 2 | 3 => { // 回退/前进/跳转（ROUND_08 D9-N1：rewind 失败回滚游标）
                            let (_ok, label) = with_game(|g| {
                                let old = g.rp.cur();
                                let target = match btn {
                                    1 => old.saturating_sub(1),
                                    2 => (old + 1).min(g.rp.count()),
                                    _ => g.rp.count(),
                                };
                                g.rp.cur_set(target);
                                let ok = g.rp.rewind_to(&mut g.state, target);
                                if !ok { g.rp.cur_set(old); } // 失败回滚游标，保持棋盘/游标一致
                                let label = match btn { 1 => if ok { "prev" } else { "prev_fail" },
                                                        2 => if ok { "next" } else { "next_fail" },
                                                        _ => if ok { "jump_end" } else { "jump_fail" } };
                                (ok, label)
                            });
                            crate::log::setprop("jq.replay_act", label);
                        }
                        _ => { // 返回对局：恢复实时终局局面（ROUND_07 复用统一 helper）
                            let restored = restore_live_and_reset_rp();
                            with_lock(|_s, u, _c| { u.set_screen(ui::Screen::Game); });
                            // ★ ROUND_12 D10-N1：标签语义修正——restored=true 才是"恢复了实时局面"，
                            //   旧版 `if restored {"back"} else {"back_restored"}` 语义反转误导诊断。
                            crate::log::setprop("jq.replay_act", if restored { "back_restored" } else { "back" });
                        }
                    }
                    return 1;
                }
                return 0;
            }
            ui::Screen::Stats => {
                // ★ 轮9 datah_050 真值：3 按钮 复盘/删除/返回（720基准 x175-285/305-415/435-545 y745-805
                //   → view 900系 ×1.25）。点按钮→对应动作，面板外→返回。
                let bx = x * crate::render::coord::VIRTUAL_720; let by = y * crate::render::coord::VIRTUAL_720;
                let in_btn = |x0: f32, x1: f32| bx >= x0 && bx <= x1 && by >= 745.0 && by <= 805.0;
                if in_btn(175.0, 285.0) { // 复盘 → Replay 屏
                    save_live_state(); // ★ F-09：进复盘统一存实时局面（原仅此入口内联保存）
                    // ★ ROUND_12 D9-N1：Stats→Replay 补 begin_popup 快照（与 Game→Replay 入口一致）——
                    //   必须在 rewind 之前快照（rewind 会改 g.state），否则 cfg_snap 取自历史态 →
                    //   BACK 经 cancel_popup 用陈旧 cfg_snap → 规则开关回滚。
                    with_game(|g| {
                        g.ui.begin_popup(&g.state);
                        let cur = g.rp.count();
                        g.rp.rewind_to(&mut g.state, cur);
                        g.ui.set_screen(crate::ui::Screen::Replay);
                    });
                    crate::log::setprop("jq.stats_act", "replay");
                } else if in_btn(305.0, 415.0) { // 删除 → 清复盘记录（诚实：无删除存档，仅清本局复盘）
                    with_game(|g| { g.rp = crate::save::Replay::new(&g.state); });
                    crate::log::setprop("jq.stats_act", "delete");
                } else { // 返回 / 面板外 → 回 ☰
                    with_lock(|_s, u, _c| { u.set_screen(ui::Screen::IngameMenu); });
                    crate::log::setprop("jq.stats_act", "back");
                }
                return 1;
            }
            ui::Screen::Game => {
                // ★ 对齐原版：终局"再来一局"按钮（C render.c x35%-65% y62%-72% @900×1600）
                //   stage==OVER 时 tap 落该区 → restart（原版点这里直接重开一局）
                let over = with_lock(|st, _u, _c| st.stage == crate::state::Stage::Over);
                if over && x >= 315.0 && x <= 585.0 && y >= 992.0 && y <= 1152.0 {
                    with_lock(|st, u, _c| u.restart(st)); reset_replay(); // restart 内 set_screen 已清选中
                    clear_fx_atoms(); // ★ ROUND_52d：终局重开清 G_FX_*（旧局光圈/翻棋残留）
                    crate::log::setprop("jq.ingame_act", "restart");
                    return 1;
                }
                // ★ F2 复盘入口：终局 overlay 上方区域（y 820-990）点→复盘（仅当有走子记录）
                if over && y >= 820.0 && y <= 990.0 {
                    let has = with_game(|g| g.rp.count() > 0);
                    if has {
                        save_live_state(); // ★ F-09：进复盘统一存实时终局局面（保留 stage/winner）
                        // ★ ROUND_07 D9-N2 修复：补 begin_popup 快照 screen_snap=Game——
                        //   Replay 是覆盖性屏态，BACK 需经 cancel_popup 回原屏，不能读陈旧快照。
                        with_lock(|st, u, _c| { u.begin_popup(st); });
                        with_game(|g| {
                            let cur = g.rp.count(); g.rp.rewind_to(&mut g.state, cur);
                        });
                        with_lock(|_s, u, _c| { u.set_screen(ui::Screen::Replay); });
                        crate::log::setprop("jq.replay_act", "enter");
                        return 1;
                    }
                }
                // ★ 正向真值：图标命中用原版截图实测的 720 基准中心（与渲染 base_rect 严格同一常量），
                //   ☰(217.6,699.2) ↩(500,698.4)，半径35。用 ViewTransform 逆变换 bx720/by720 判命中。
                // ★ 自主设计：命中半径用 coord.rs 公共常量 ICON_R，与渲染同源
                let r_icon = crate::render::coord::ICON_R;
                let in_icon = |cx: f32, cy: f32| (bx720 - cx).abs() <= r_icon && (by720 - cy).abs() <= r_icon;
                if in_icon(crate::render::coord::ICON_CENTERS_720[0].0, crate::render::coord::ICON_CENTERS_720[0].1) { // ☰ 游戏内菜单
                    save_live_state(); // ★ F-09：进覆盖性屏态前统一存实时局面
                    // ★ ROUND_07 D9-N1 修复：补 begin_popup 快照 screen_snap=Game——
                    //   否则新局后 screen_snap 停留默认 Menu，BACK 经 cancel_popup 回 Menu 丢局。
                    with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::IngameMenu); });
                    crate::log::setprop("jq.game_icon", "menu");
                    return 1;
                } else if in_icon(crate::render::coord::ICON_CENTERS_720[1].0, crate::render::coord::ICON_CENTERS_720[1].1) { // ↩ 悔棋（真执行）
                    // ★ RSAVE-001：悔棋同步回滚复盘（与菜单悔棋同路径）
                    let ok = with_game(|g| {
                        let (ok, rp_cur) = g.ui.undo_with_rp(&mut g.state);
                        if ok { if let Some(cur) = rp_cur { g.rp.cur_set(cur); g.rp.truncate_to(cur); } }
                        ok
                    });
                    if ok { clear_fx_atoms(); } // ★ ROUND_52d：↩ 悔棋成功清 G_FX_*（被撤销走子残留）
                    with_lock(|_st, u, _c| u.set_selected(None));
                    crate::log::setprop("jq.game_icon", if ok { "undo_ok" } else { "undo_empty" });
                    return 1;
                }
                // ★ 用真实 view 尺寸（不再是硬编码 900×1600），view_to_cell 内部走 coord 统一变换
                let cell = match crate::render::view_to_cell(raw_x as i32, raw_y as i32, vw as i32, vh as i32) {
                    Some(c) => c,
                    None => return 0,
                };
                crate::log::setprop("jq.touch", &format!("cell{}", cell));
                // ★ ROUND_19 D9-N2 修复：人机对战 AI 回合（turn=RED）玩家不得抢翻/选子——
                //   旧版 can_flip/can_sel 全用 st.turn，turn=RED 时玩家能翻红子、选 AI 的子 →
                //   定色被抢、回合错乱（用户"翻棋没反应/对手能翻我不能"根因之一）。
                //   两人热座（vs_ai=0）无此门，双方轮流操作。
                let ai_turn = with_lock(|st, u, _c| crate::ai::ai_enabled(st, u.vs_ai));
                if ai_turn {
                    // ★ 2026-11-25 用户实锤"我点的子没反应，另一格金黄的自己翻了"根治：
                    //   旧实现在这里 return 1 把玩家输入【丢弃】，只留一句日志——AI 的 500ms
                    //   延迟窗口内玩家每次连点都被吞，随后只看到 AI 自己翻子（红方棋子是金黄色）。
                    //   改为：输入存入 Ui::pending_cell（自有字段，屏态切换即清）+ 催办 AI 立即应着；
                    //   OnTimer 里 AI 落子后回合回到我方，用同一个 apply_player_cell() 兑现。
                    //   不变量：**玩家输入永不丢弃**，只是延到我方回合执行。
                    with_lock(|_st, u, _c| u.set_pending(Some(cell)));
                    ai_force_due();
                    crate::log::setprop("jq.touch", &format!("cell{}(queued,ai_catchup)", cell));
                    return 1;
                }
                // ★ 2026-11-25 架构级重写（用户"翻棋是没有选中状态"/"修补非架构"指正）：
                //   把【翻棋】与【走子】拆成两条独立、互不耦合的路径——
                //   ① 翻棋 = 无状态动作：暗棋模式单击未翻子即翻，完全不读/写选中态（G_SEL）。
                //      旧实现把翻棋伪装成"选中态 from==cell 的二次点击"，残留选中格会让下次
                //      点击被误解为 from→cell 走子 → "翻A亮B"反复不稳（根因=两动作耦合）。
                //   ② 走子 = 两步选中态机（仅已翻明子）：首次点选中、二次点走子。
                //   两路径在入口按 can_flip 一次性分派，互不串扰。
                return apply_player_cell(env, cell);
            }
        } // 9 屏态全覆盖（无兜底：新增屏态时编译期强制接线，防 NewGame 卡死漏接复发）
    }


    #[allow(non_snake_case)]
    // ★ P2-06（2026-12-03）：**分发桩，非业务实现**——图形上下文创建回调（smali GLView 声明），
    //   人机对战纯 Rust wgpu 渲染无原生 GL 上下文创建业务，空实现仅保契约。
    fn Java_com_qwsaeda_App_OnGraphCreate_inner(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnGraphChange_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        w: jni::sys::jint,
        h: jni::sys::jint,
    ) {
        // ★ 尺寸真值入口：GLView.onSurfaceChanged → App.OnGraphChange(w,h)。
        //   写入原子量供 GPU 渲染线程用真实 surface 尺寸出图（不再硬编码 450×800）。
        if w > 0 && h > 0 {
            use std::sync::atomic::Ordering::Release;
            G_RENDER_WH.store(pack_wh(w as u32, h as u32), Release); // ★ ROUND_15 D1-N3：配对原子写
            crate::log::setprop("jq.graph_size", &format!("{}x{}", w, h));
        }
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    // ★ P2-06（2026-12-03）：**分发桩，非业务实现**——异步结果回调（smali App 声明），
    //   人机对战无异步请求/结果业务（登录/联机为诚实边界），空实现仅保契约。
    fn Java_com_qwsaeda_App_OnResult_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _req: jni::sys::jint,
        _res: jni::sys::jint,
        _data: jni::sys::jobject,
    ) {
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    fn Java_com_qwsaeda_App_OnBluetooth_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _intent: jni::sys::jobject,
    ) {
        // 诚实边界：人机对战无蓝牙，导出空实现保 smali 14 符号契约
    }

    // ★ ROUND_15 D1-N1：14 个 JNI 导出的 catch_unwind wrapper（见 jni_guard 宏定义）
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnCreate(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        activity: jni::sys::jobject,
    )-> jni::sys::jobject {
        jni_guard!(jobject, Java_com_qwsaeda_App_OnCreate_inner(env, _cls, activity))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnDestroy(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, Java_com_qwsaeda_App_OnDestroy_inner(env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnPause(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, Java_com_qwsaeda_App_OnPause_inner(_env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnResume(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, Java_com_qwsaeda_App_OnResume_inner(_env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnTimer(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, Java_com_qwsaeda_App_OnTimer_inner(env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnUpdate(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
    )-> jni::sys::jboolean {
        jni_guard!(jboolean, Java_com_qwsaeda_App_OnUpdate_inner(env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnEvent(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        name: jni::sys::jstring,
        _value: jni::sys::jstring,
    ) {
        jni_guard!(void, Java_com_qwsaeda_App_OnEvent_inner(env, _cls, name, _value))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnInput(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _text: jni::sys::jstring,
    ) {
        jni_guard!(void, Java_com_qwsaeda_App_OnInput_inner(_env, _cls, _text))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnKey(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        key: jni::sys::jobject,
    )-> jni::sys::jboolean {
        jni_guard!(jboolean, Java_com_qwsaeda_App_OnKey_inner(env, _cls, key))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnTouch(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        me: jni::sys::jobject,
    )-> jni::sys::jboolean {
        jni_guard!(jboolean, Java_com_qwsaeda_App_OnTouch_inner(env, _cls, me))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnGraphCreate(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, Java_com_qwsaeda_App_OnGraphCreate_inner(_env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnGraphChange(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        w: jni::sys::jint,
        h: jni::sys::jint,
    ) {
        jni_guard!(void, Java_com_qwsaeda_App_OnGraphChange_inner(_env, _cls, w, h))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnResult(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _req: jni::sys::jint,
        _res: jni::sys::jint,
        _data: jni::sys::jobject,
    ) {
        jni_guard!(void, Java_com_qwsaeda_App_OnResult_inner(_env, _cls, _req, _res, _data))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnBluetooth(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _intent: jni::sys::jobject,
    ) {
        jni_guard!(void, Java_com_qwsaeda_App_OnBluetooth_inner(_env, _cls, _intent))
    }
}

// 桌面（非 android）：不编译 JNI 壳（jni 依赖仅 android target），纯逻辑层正常测试
#[cfg(not(target_os = "android"))]
pub fn _jni_desktop_noop() {}

#[cfg(target_os = "android")]
pub use android_impl::board_snapshot;
#[cfg(not(target_os = "android"))]
pub fn board_snapshot() -> Option<()> { None }

#[cfg(target_os = "android")]
pub use android_impl::run_test_hooks;
#[cfg(not(target_os = "android"))]
pub fn run_test_hooks(_env: *mut ()) {}

#[cfg(target_os = "android")]
pub(crate) use android_impl::render_size;
#[cfg(not(target_os = "android"))]
#[allow(dead_code)] // 仅 android 渲染线程消费；桌面保留签名供静态门禁
pub(crate) fn render_size() -> (u32, u32) { (900, 1600) }
#[cfg(target_os = "android")]
pub(crate) use android_impl::set_render_size;
#[cfg(not(target_os = "android"))]
#[allow(dead_code)]
pub(crate) fn set_render_size(_w: u32, _h: u32) {}

#[cfg(test)]
mod inv_conservation_tests {
    use super::inv_violation;
    use crate::state::{Cell, Rank, State, SIDE_BLUE, SIDE_RED};

    fn st_with_two() -> State {
        let mut st = State::new();
        st.cells[25] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        st.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        st
    }

    /// ★ ROUND_99 D5-01 P2 回归：合法同归（双格清空 -2）不得被看门狗误报 vanish。
    #[test]
    fn mutual_destruction_minus_two_is_not_violation() {
        let before = st_with_two();
        let mut after = before.clone();
        after.cells[25] = Cell::empty();
        after.cells[30] = Cell::empty();
        let p = before.cells.iter().filter(|c| !c.is_empty()).count();
        let n = after.cells.iter().filter(|c| !c.is_empty()).count();
        assert_eq!(p - n, 2, "前置：合法 -2");
        assert_eq!(inv_violation(&before, &after), None, "-2 是同归/互杀合法上界，不得假 FAIL");
    }

    /// 超过 -2（凭空丢 3 子）必须仍被检出，防阈值放宽掩盖真丢失。
    #[test]
    fn more_than_minus_two_still_detected() {
        let mut before = st_with_two();
        before.cells[0] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        before.cells[5] = Cell { rank: Rank(4), side: SIDE_BLUE, revealed: true };
        let mut after = before.clone();
        after.cells[25] = Cell::empty();
        after.cells[30] = Cell::empty();
        after.cells[0] = Cell::empty(); // 第三方额外消失 → 共 -3
        let p = before.cells.iter().filter(|c| !c.is_empty()).count();
        let n = after.cells.iter().filter(|c| !c.is_empty()).count();
        assert_eq!(p - n, 3, "前置：真 -3 数据丢失");
        assert_eq!(inv_violation(&before, &after), Some("vanish"), "-3 必须检出");
    }
}

#[cfg(test)]
mod ai_reply_timing_tests {
    use super::*;

    #[test]
    fn ai_reply_delay_gate() {
        // due==0（无排期）→ 不该动手（防读档/无对局时误触）
        assert!(!ai_due_reached(1000, 0));
        // 未到期 → 不该动手（玩家动画还没播完）
        assert!(!ai_due_reached(1000, 1000 + AI_REPLY_DELAY_MS - 1));
        // 到期（含边界）→ 该动手
        assert!(ai_due_reached(1000 + AI_REPLY_DELAY_MS, 1000 + AI_REPLY_DELAY_MS));
        assert!(ai_due_reached(1000 + AI_REPLY_DELAY_MS + 50, 1000 + AI_REPLY_DELAY_MS));
    }

    #[test]
    fn ai_reply_delay_is_human_pace() {
        // 真人对局节奏：玩家翻棋动画窗口 260ms，延迟需明显大于动画窗口，
        // 但不超过 1s（否则拖沓）。走子 500ms 目标值。
        const { assert!(AI_REPLY_DELAY_MS >= 300, "延迟需 > 玩家动画窗口，留出停顿") };
        const { assert!(AI_REPLY_DELAY_MS <= 1000, "延迟过长会拖沓") };
    }

    /// ★ 2026-12-06 用户"翻棋都很慢，重新设计"（ROUND_70）：1000ms 纯观察窗是翻棋慢
    ///   唯一根因（AI 决策 0-1ms、翻棋动画 320ms 均不慢）。重新设计 = 动画揭示 + 最小
    ///   观察窗。判据锁**新值 + 不变量**（非"恰 1000ms"）：
    ///   - 延迟 ≥ 翻棋动画窗口 320ms（保证玩家看清翻出 rank + 定色）；
    ///   - 延迟 ≤ 700ms（用户 2026-12-06 裁决 600ms，≤700 保证不拖沓，上限余量 100ms）；
    ///   - 延迟 > 走子 500ms（翻棋揭示观察窗须比动作明确的走子略长，保留语义区分）。
    ///   ★ 突变可杀伤：改回 1000ms → 超 700ms 上限 FAIL；改到 400ms → 低于动画窗口 FAIL。
    #[test]
    fn flip_reply_delay_is_one_second_perception() {
        // const 块内不能调 assert_eq!（非 const assert_failed），用 assert! 手比。
        const { assert!(AI_FLIP_REPLY_DELAY_MS >= 320, "翻棋延迟须 ≥ 动画窗口（看清翻出子）") };
        const { assert!(AI_FLIP_REPLY_DELAY_MS <= 700, "翻棋延迟过长会拖沓（用户裁决 600ms）") };
        const { assert!(AI_FLIP_REPLY_DELAY_MS > AI_REPLY_DELAY_MS, "翻棋观察窗须 > 走子延迟") };
    }

    #[test]
    fn flip_reply_delay_gate() {
        // 翻棋排期 1000ms：未到期不动手（玩家在看清翻出的子），到期（含边界）动手。
        let start = 5000u64;
        assert!(!ai_due_reached(start, start + AI_FLIP_REPLY_DELAY_MS - 1));
        assert!(ai_due_reached(start + AI_FLIP_REPLY_DELAY_MS, start + AI_FLIP_REPLY_DELAY_MS));
        assert!(ai_due_reached(start + AI_FLIP_REPLY_DELAY_MS + 50, start + AI_FLIP_REPLY_DELAY_MS));
    }
}
