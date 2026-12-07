//! jni::oncreate — OnCreate 初始化域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! Activity 初始化 / GLView 绑定 / 渲染线程启动（jni 0.21 安全封装）。
use crate::jni::android_impl::*;
use crate::jni::state_impl::*;
use crate::jni::fx::*;
use crate::jni::helpers::*;
use crate::log::{info, setprop};
use crate::state::State;
use crate::evt;
use jni::objects::JClass;
use jni::sys::jobject;
    #[allow(non_snake_case)]
    pub(crate) fn Java_com_qwsaeda_App_OnCreate_inner(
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
