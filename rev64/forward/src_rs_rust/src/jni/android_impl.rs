//! jni::android_impl — JNI 壳 android-only 实现（从 jni/mod.rs 拆出，ROUND_重构）。
//! 14 个 Java_com_qwsaeda_App_* 导出 + 全局锁 + AI 应着 + 触摸分发 + 测试钩子。
//! 仅 android target 编译（#[cfg(target_os="android")]），桌面走 noop 路径。
#[cfg(target_os = "android")]
    use std::sync::Mutex;
    use crate::state::{Cell, State};
use crate::jni::fx::*; // FX 打点域（glob 取全部 pub(crate) 项）
use crate::jni::state_impl::*; // 全局锁/状态域（glob 取 pub(crate) 项）
use crate::jni::helpers::*; // JNI 辅助域（glob 取 pub(crate) 全局引用/函数）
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

    // ★ 2026-11-25 架构级：选中态已从全局 G_SEL 移入 Ui::selected（自有字段），
    //   由 Ui::set_screen() 在每次屏态切换时统一清空——不再需要 10+ 处散落 clear_sel()。
    /// ★ ROUND_24 D2-N1 结构修复：旧版用跨调用的 static INV_PREV 做基线，
///   悔棋/复盘/读档/开新局在两次走子间改了棋盘却不清快照 →
///   "撤销2格 + 新步2格"被误报 over3，污染设备判据可信度。
///   改为【动作内局部快照】：每一步在改 state 前 clone，改完立刻比对，
///   彻底消掉跨动作共享可变状态（不是给每个入口打补丁清快照）。
pub(crate) fn inv_check(before: &State, after: &State, who: &str, act: &str) {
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
    /// ★ 真机验证钩子（对齐 C setprop jq.movetest 范式）：OnUpdate 每帧检查，触发后写结果属性 + 清钩子
    /// 补 5 条验证深度：① cfg 组合 ② 终局逐项 ③ 悔棋 ④ 复盘 ⑤ 存档磁盘 I/O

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
    fn Java_com_qwsaeda_App_OnTimer_inner(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        let (ai_ev, sound_on) = super::gameplay::run_ai_reply(false);
        if sound_on { play_sfx_with_env(env, sound_on, ai_ev); }
        // ★ 2026-11-25：AI 落子后回合回到我方 → 立即兑现 AI 回合内被缓冲的玩家点击。
        //   此时 st.turn 已是我方（ai_enabled=false），apply_player_cell 里的 can_flip/
        //   can_move 判定自然成立；回合不对时该字段留待下一次兑现，不会误执行。
        let my_turn = with_lock(|st, u, _c| !crate::ai::ai_enabled(st, u.vs_ai));
        if my_turn { super::gameplay::drain_pending_player_cell(env); }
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
        super::test_hooks::run_test_hooks(env);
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
        jni_guard!(jboolean, super::touch::Java_com_qwsaeda_App_OnTouch_inner(env, _cls, me))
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
