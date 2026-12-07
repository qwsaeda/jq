//! jni::helpers — JNI 辅助域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! 全局 JNI 引用（VM/Activity/View/WH/MOVES）+ play_sfx/jq_show_dialog/read_jstring/
//! pack_wh/render_size/set_render_size。pub(crate) 供 JNI 导出 + 渲染线程跨域访问。
use crate::state::Ev;
use crate::sfx;
use crate::log::setprop;
use std::sync::atomic::Ordering;
use crate::jni::state_impl::with_lock; // play_sfx_with_env 取 volume
    pub(crate) static G_VM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    /// ★ F1 音效链：Activity global ref（sfx::play 需要 Context.getAssets()）。
    ///   OnTouch 的 me 是 MotionEvent 非 Activity，故 OnCreate 单独保存 activity 引用。
    pub(crate) static G_ACTIVITY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// 锁外播放事件音效（严禁在 GAME 锁内调 JNI——会阻塞渲染线程拿锁）。
    /// 仅当 sound_on 且 Activity global ref 有效时播放；JNI 失败静默跳过（音效非核心链路）。
    #[cfg(target_os = "android")]
    pub(crate) fn play_sfx_with_env(env: *mut jni::sys::JNIEnv, sound_on: bool, ev: Option<crate::state::Ev>) {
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
    pub(crate) fn play_sfx_with_env(_env: *mut (), _sound_on: bool, _ev: Option<crate::state::Ev>) {}

    /// ★ F-04（☰ btn6 软件信息）：复用 C jq_show_dialog 路径，调 Java
    ///   `com/qwsaeda/App.showInfo(String,String)` 弹 AlertDialog（App.smali 静态方法，
    ///   s_ctx 缓存 Activity）。原生 Screen 不变（Java 弹窗模态，确定后仍回 IngameMenu），
    ///   不新增 Screen 变体、不碰 Java 文件。用法与 canvas.rs/gles.rs 的 call_static_method 同源。
    #[cfg(target_os = "android")]
    pub(crate) fn jq_show_dialog(je: &mut jni::JNIEnv, title: &str, text: &str) {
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
    pub(crate) fn read_jstring_raw(env: *mut jni::sys::JNIEnv, obj: jni::sys::jstring) -> Option<String> {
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

    // wgpu 出屏攻坚：GLView global ref + wgpu 资源
    /// GLView global ref 的 raw jobject（跨线程，AtomicUsize 存储；经 jni::JObject::from_raw 还原）
    pub(crate) static G_VIEW: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// ★ 真实 surface 尺寸（OnGraphChange 写入，渲染线程读取）——替代旧的 450×800 / 900×1600 硬编码。
    ///   默认 900×1600 仅作 OnGraphChange 未回调时兜底（真机应回调；见 jq.graph_size 判据）。
    ///   view 基准必须等于渲染几何，否则小竖条/黑边。
    // ★ ROUND_15 D1-N3：w/h 打包为单个 AtomicU64，配对读写原子——
    //   旧版两个 AtomicI32 分开读写，OnTouch 可能拿到 (newW, oldH) 混合尺寸 → 触摸几何错。
    //   打包后一次 load/store 即一致快照（arm64 原生 64 位原子）。
    pub(crate) static G_RENDER_WH: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new((900u64 << 32) | 1600u64);
    #[inline]
    pub(crate) fn pack_wh(w: u32, h: u32) -> u64 { ((w as u64) << 32) | (h as u64) }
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
    pub(crate) static G_MOVES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
