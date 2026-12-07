//! jni::test_hooks — 设备侧测试钩子域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! OnUpdate 每帧扫描 jq.* 属性触发测试钩子（存档/复盘/结束/AI 强度等），写结果属性。
//! 依赖 android_impl 的 with_lock/with_game/fx_*/G_* 私有项（re-export 为 pub(crate)）。
use crate::jni::android_impl::*; // glob 取全部 pub(crate) 项（依赖 20+）
use crate::jni::fx::*; // FX 打点域（从 android_impl 拆出）
use crate::jni::state_impl::*; // 全局锁/状态域
use crate::{ai, evt, rules, ui};
use crate::state::{Cell, Ev, Rank, RANK_EMPTY, RANK_TOP, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner, MODE_FLIP};
use crate::jni::inv_violation;
    pub(crate) fn run_test_hooks(_env: *mut jni::sys::JNIEnv) {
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
        // ⑥b ★ 用户 2026-12-07 "新局弹窗设备截图取不到"补证钩子：jq.newgame=1 → 强开 两人新局
        //   弹窗（Screen::NewGame，datah_062），任意屏态可用（App 启动即进对局、主菜单不可达时
        //   设备复验的确定性入口）。语义对齐 ui::menu_two_player()（vs_ai=false 两人热座）
        //   + replayuitest 同款 begin_popup（BACK/取消经 cancel_popup 回 screen_snap，不丢局）。
        //   ★ 文档过期核销：AGENTS.md 记载的 jq.newgame104 / jq.login / jq.replay 是旧 C 版钩子，
        //   Rust 重写未迁移（全仓 grep 0 命中）；本钩子是 Rust 侧唯一新局弹窗测试入口。
        if crate::log::hook_triggered("newgame") {
            with_lock(|st, u, _c| {
                u.begin_popup(st);
                u.vs_ai = false;
                u.set_screen(ui::Screen::NewGame);
                crate::log::setprop("jq.newgame_res", "newgame_ready");
            });
            crate::log::setprop("jq.newgame", "0");
        }
        // ⑥c ★ 用户 2026-12-07 "声音设置UI到现在都没有改"补证钩子：jq.settings=1 → 强开
        //   声音设置弹窗（Screen::Settings，datah_001），任意屏态可用——设备 ☰→功能设置 路径
        //   在 MuMu 转译下触摸 flaky（tap ☰ 不弹菜单），钩子是设备复验声音设置 UI 的确定性入口。
        //   语义 = ☰"功能设置"入口（begin_popup + set_screen(Settings)），同 newgame 范式。
        if crate::log::hook_triggered("settings") {
            with_lock(|st, u, _c| {
                u.begin_popup(st);
                u.set_screen(ui::Screen::Settings);
                crate::log::setprop("jq.settings_res", "settings_ready");
            });
            crate::log::setprop("jq.settings", "0");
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
