//! jni::gameplay — AI 应着 + 玩家触摸分发域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! run_ai_reply（锁外 AI 决策 + 重锁验证）+ apply_player_cell（翻棋/走子唯一分发点）
//! + drain_pending_player_cell（AI 回合缓冲输入兑现）。
//! 依赖 android_impl/fx 的 pub(crate) 项（glob use），JNI 入口（OnTimer/OnTouch）跨域调。
use crate::jni::android_impl::*;
use crate::jni::state_impl::*;
use crate::jni::helpers::*; // G_MOVES/play_sfx_with_env（JNI 辅助域） // with_game（全局锁域）
use crate::jni::android_impl::inv_check; // 棋子守恒看门狗
use crate::jni::fx::*;
use crate::{ai, evt, rules, ui};
use crate::state::{Ev, State};
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint};
    pub(crate) fn run_ai_reply(force: bool) -> (Option<crate::state::Ev>, bool) {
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
    pub(crate) fn apply_player_cell(env: *mut jni::sys::JNIEnv, cell: usize) -> jni::sys::jboolean {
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
    pub(crate) fn drain_pending_player_cell(env: *mut jni::sys::JNIEnv) {
        let pending = with_lock(|_st, u, _c| u.take_pending());
        if let Some(cell) = pending {
            crate::log::setprop("jq.drain", &format!("cell{}", cell));
            let _ = apply_player_cell(env, cell);
        }
    }

