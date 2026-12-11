//! jni::inner_fns — 12 个短 JNI _inner 函数（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! OnDestroy/Pause/Resume/Timer/Update/Event/Input/Key/GraphCreate/GraphChange/Result/Bluetooth。
//! 生命周期 + 事件分发 + 空实现保契约。14 个 pub extern "C" wrapper（JNI 符号本体）留 android_impl。
use crate::jni::state_impl::*;
use crate::jni::helpers::*;
use crate::ui;
use jni::objects::JClass;
    #[allow(non_snake_case)]
    pub(crate) fn Java_com_qwsaeda_App_OnDestroy_inner(env: *mut jni::sys::JNIEnv, _cls: JClass) {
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
    pub(crate) fn Java_com_qwsaeda_App_OnPause_inner(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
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
    pub(crate) fn Java_com_qwsaeda_App_OnResume_inner(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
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
    #[allow(non_snake_case)] // 名称镜像 JNI 导出符号 Java_com_qwsaeda_App_OnTimer
    pub(crate) fn Java_com_qwsaeda_App_OnTimer_inner(env: *mut jni::sys::JNIEnv, _cls: JClass) {
        let (ai_ev, sound_on) = super::gameplay::run_ai_reply(false);
        if sound_on { play_sfx_with_env(env, sound_on, ai_ev); }
        // ★ 2026-11-25：AI 落子后回合回到我方 → 立即兑现 AI 回合内被缓冲的玩家点击。
        //   此时 st.turn 已是我方（ai_enabled=false），apply_player_cell 里的 can_flip/
        //   can_move 判定自然成立；回合不对时该字段留待下一次兑现，不会误执行。
        let my_turn = with_lock(|st, u, _c| !crate::ai::ai_enabled(st, u.vs_ai));
        if my_turn { super::gameplay::drain_pending_player_cell(env); }
    }

    #[allow(non_snake_case)]
    pub(crate) fn Java_com_qwsaeda_App_OnUpdate_inner(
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
    pub(crate) fn Java_com_qwsaeda_App_OnEvent_inner(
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
    pub(crate) fn Java_com_qwsaeda_App_OnInput_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _text: jni::sys::jstring,
    ) {
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    pub(crate) fn Java_com_qwsaeda_App_OnKey_inner(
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
                | ui::Screen::GameSet | ui::Screen::Settings | ui::Screen::Stats
                | ui::Screen::GameRules | ui::Screen::Setup | ui::Screen::Layout
                | ui::Screen::SettingsHub | ui::Screen::ImageSet => {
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
    pub(crate) fn Java_com_qwsaeda_App_OnGraphCreate_inner(_env: *mut jni::sys::JNIEnv, _cls: JClass) {
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    pub(crate) fn Java_com_qwsaeda_App_OnGraphChange_inner(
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
    pub(crate) fn Java_com_qwsaeda_App_OnResult_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _req: jni::sys::jint,
        _res: jni::sys::jint,
        _data: jni::sys::jobject,
    ) {
        with_lock(|_s, _u, _c| {});
    }

    #[allow(non_snake_case)]
    pub(crate) fn Java_com_qwsaeda_App_OnBluetooth_inner(
        _env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        _intent: jni::sys::jobject,
    ) {
        // 诚实边界：人机对战无蓝牙，导出空实现保 smali 14 符号契约
    }
