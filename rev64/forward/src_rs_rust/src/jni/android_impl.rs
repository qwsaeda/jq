//! jni::android_impl — JNI 壳 android-only 实现（从 jni/mod.rs 拆出，ROUND_重构）。
//! 14 个 Java_com_qwsaeda_App_* 导出 + 全局锁 + AI 应着 + 触摸分发 + 测试钩子。
//! 仅 android target 编译（#[cfg(target_os="android")]），桌面走 noop 路径。
    use crate::state::State;
use crate::jni::fx::*; // FX 打点域（glob 取全部 pub(crate) 项）
use crate::jni::state_impl::*; // 全局锁/状态域（glob 取 pub(crate) 项）
use crate::jni::helpers::*; // JNI 辅助域（glob 取 pub(crate) 全局引用/函数）
    use crate::{evt, ui};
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
        let (sound_on, btn_sound_on, volume, sel, rules_page, anim_trans, piece_anim, night_mode) = with_lock(|_st, u, _c|
            (u.sound_on, u.btn_sound_on, u.volume,
             if u.screen == ui::Screen::Setup { u.setup.selected } else { u.selected() },
             u.rules_page, u.anim_trans, u.piece_anim, u.night_mode));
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
            anim_trans,
            piece_anim,
            night_mode,
            btn_sound_on,
            volume,
            rules_page: rules_page.min(255) as u8,
        };
        // ★ 2026-12-09 复盘进度（datah_111 CurMov+Move）：顺序获取（不与上面的 with_lock 嵌套，
        //   同一 GAME Mutex 嵌套会死锁）。非复盘屏写哨兵 = 不绘制。
        let (rp_cur, rp_cnt) = with_game(|g| {
            if g.ui.screen == ui::Screen::Replay {
                (g.rp.cur() as i32, g.rp.count() as i32)
            } else {
                (-1, -1)
            }
        });
        crate::asset::set_replay_progress(rp_cur, rp_cnt);
        let (ll, ls) = with_lock(|_st, u, _c| (u.layout_list.clone(), u.layout_sel));
        crate::asset::set_layout_snap(ll, ls);
        with_lock(|st, u, c| Some((
            // 布阵屏：渲染布阵态（己方半场可编辑），而非对局局面。
            if u.screen == ui::Screen::Setup { u.setup.to_state() } else { st.clone() },
            u.screen, evt::EventCounter { by_code: c.by_code, total: c.total }, fx)))
    }



    // ★ ROUND_15 D1-N1：14 个 JNI 导出的 catch_unwind wrapper（见 jni_guard 宏定义）
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnCreate(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        activity: jni::sys::jobject,
    )-> jni::sys::jobject {
        jni_guard!(jobject, super::oncreate::Java_com_qwsaeda_App_OnCreate_inner(env, _cls, activity))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnDestroy(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnDestroy_inner(env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnPause(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnPause_inner(_env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnResume(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnResume_inner(_env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnTimer(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnTimer_inner(env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnUpdate(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
    )-> jni::sys::jboolean {
        jni_guard!(jboolean, super::inner_fns::Java_com_qwsaeda_App_OnUpdate_inner(env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnEvent(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        name: jni::sys::jstring,
        _value: jni::sys::jstring,
    ) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnEvent_inner(env, _cls, name, _value))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnInput(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _text: jni::sys::jstring,
    ) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnInput_inner(_env, _cls, _text))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnKey(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        key: jni::sys::jobject,
    )-> jni::sys::jboolean {
        jni_guard!(jboolean, super::inner_fns::Java_com_qwsaeda_App_OnKey_inner(env, _cls, key))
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
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnGraphCreate_inner(_env, _cls))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnGraphChange(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        w: jni::sys::jint,
        h: jni::sys::jint,
    ) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnGraphChange_inner(_env, _cls, w, h))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnResult(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _req: jni::sys::jint,
        _res: jni::sys::jint,
        _data: jni::sys::jobject,
    ) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnResult_inner(_env, _cls, _req, _res, _data))
    }
    #[no_mangle]
    pub extern "C" fn Java_com_qwsaeda_App_OnBluetooth(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _intent: jni::sys::jobject,
    ) {
        jni_guard!(void, super::inner_fns::Java_com_qwsaeda_App_OnBluetooth_inner(_env, _cls, _intent))
    }
