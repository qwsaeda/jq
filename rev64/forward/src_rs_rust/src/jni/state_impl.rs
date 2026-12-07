//! jni::state — 全局锁/状态域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! Game 三态合一（Mutex<Option<Game>>）+ with_lock/with_game + 复盘恢复辅助。
//! 14 JNI 导出 + test_hooks 经 with_lock/with_game 闭包访问，全部 pub(crate)。
use std::sync::Mutex;
use crate::state::State;
use crate::{ui, evt};
use crate::save::Replay;
use crate::jni::fx::clear_fx_atoms; // restore_live_and_reset_rp 清 FX 残留
    pub(crate) struct Game { // ★ 字段 pub(crate)：test_hooks.rs 经 with_lock 闭包跨域访问
        pub(crate) state: State,
        pub(crate) ui: ui::Ui,
        pub(crate) cnt: evt::EventCounter,
        /// ★ F2 复盘记录器：真实对局每步（含 AI）记录，Replay 屏用它回退/前进/跳转
        pub(crate) rp: crate::save::Replay,
        /// ★ RSAVE-002：进入复盘前保存的实时局面（含非走子终局 stage/winner）。
        ///   "返回对局"时恢复它而非 rewind_to 重放——后者会丢认输/超时等非走子终局。
        pub(crate) live_state: Option<State>,
    }
    pub(crate) static GAME: Mutex<Option<Game>> = Mutex::new(None);

    pub(crate) fn with_lock<F, R>(f: F) -> R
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
    pub(crate) fn reset_replay() {
        with_game(|g| { g.rp = crate::save::Replay::new(&g.state); });
    }

    /// ★ F-09：进入覆盖性屏态（复盘 / 退出确认 / 游戏内菜单）前统一保存实时局面。
    ///   "返回对局"优先恢复此快照（保留认输/超时等非走子终局 stage/winner），无快照才 rewind 重放。
    ///   原实现只在复盘入口内联保存，其他入口（replayuitest 钩子 / Game→☰ / Game→ExitConfirm）
    ///   会漏存 → 返回时恢复陈旧快照。本 helper 是唯一保存点。
    pub(crate) fn save_live_state() {
        with_game(|g| { g.live_state = Some(g.state.clone()); });
    }

    /// ★ ROUND_07 D9-N3 修复：离开复盘 ANY 出口都恢复实时局面 + 复位 rp.cur。
    ///   复盘回退把 g.state 改成历史步；若不恢复 live_state 就切屏，历史局面带入后续走子/悔棋。
    pub(crate) fn restore_live_and_reset_rp() -> bool {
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
    pub(crate) fn with_game<F, R>(f: F) -> R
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

