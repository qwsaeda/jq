//! jni::fx — JNI 事件反馈打点域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! FX_* 原子量（打包 cell+ms）+ fx_* 打点 + record_move_fx/record_death_log/cell_eq。
//! 供渲染帧（board_snapshot）+ JNI 导出 + test_hooks 跨域读，全部 pub(crate)。
use crate::state::{rank_of, Cell, State, Rank, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_WORKER, SIDE_BLUE, SIDE_RED, Ev};
use crate::board::{cell_col, cell_row, N_CELLS};
use crate::rules;
use crate::log;
    /// ★ 吃子/翻棋动画：最近一次事件的落点格 + 时间戳（ms），供渲染帧画过渡反馈。
    ///   cell=-1 表示无；时间戳用 SystemTime 毫秒（动画窗口 320ms）。
    /// ★ ROUND_26 D1-01：cell 与 ms 原为两个独立原子分两次写/读 → 撕裂（渲染可拿"新 cell +
    ///   旧 ms"的错配对）。同构 ROUND_15 G_RENDER_WH：打包成单 AtomicU64（低 32 位 cell，
    ///   高 32 位 ms 低 32 位），写读皆单原子。ms 低 32 位回绕差在 2^32ms≈49.7 天 > 窗口 320ms 内正确。
    const FX_NONE: u64 = 0xFFFF_FFFF; // cell=-1（无），ms 低 32 位 = 0
    #[inline]
    pub(crate) fn pack_fx(cell: usize, ms: u64) -> u64 {
        ((ms & 0xFFFF_FFFF) << 32) | (cell as u64 & 0xFFFF_FFFF)
    }
    #[inline]
    pub(crate) fn unpack_fx(v: u64) -> (Option<usize>, u64) {
        let cell = (v & 0xFFFF_FFFF) as i32;
        let ms = (v >> 32) as u32 as u64; // 低 32 位（ui_anim 用回绕差）
        (if cell >= 0 { Some(cell as usize) } else { None }, ms)
    }
    pub(crate) static G_FX_CAPTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    pub(crate) static G_FX_MUTUAL_FROM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    /// ★ 2026-11-26 被吃子揭示身份（低 16 位 cell / 中 8 位 rank / 高 8 位 side_raw）
    pub(crate) static G_FX_CAPTURE_PIECE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF);
    pub(crate) static G_FX_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    pub(crate) static G_FX_AI_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
    /// ★ ROUND_52d：走子滑行动效：from→to 打包（同 asset::pack_move 布局）。
    ///   由 record_move_fx 对**所有**走子（空移/推进/吃子）打点——旧版只在吃子打点，
    ///   空移无动效 → 棋子瞬移观感。
    pub(crate) static G_FX_MOVE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF_FFFF_FFFF);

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
    pub(crate) fn fx_move(from: usize, to: usize) {
        G_FX_MOVE.store(
            ((fx_now_ms() & 0xFFFF_FFFF) << 32) | (((to as u64) & 0x3F) << 6) | (from as u64 & 0x3F),
            std::sync::atomic::Ordering::Release,
        );
    }
    #[inline]
    pub(crate) fn fx_now_ms() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }
    /// ★ 用户实机反馈"翻棋后对方同时翻、没真人对局感"：玩家落子后不立即同步执行 AI，
    ///   而是记一个【应着最早时间】（绝对 ms，0=无待应着）；OnTimer（Java每100ms驱动）
    ///   到期后才执行 AI 应着 → 玩家翻棋动画播完 → 停顿 → AI 翻棋，有节奏感。
    ///   OnTimer 每 100ms 一次，延迟 500ms ≈ 5 个 tick，过渡自然且不拖沓。
    pub(crate) static G_AI_DUE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    #[inline]
    pub(crate) fn ai_schedule_reply_after(delay_ms: u64) {
        G_AI_DUE_MS.store(fx_now_ms() + delay_ms, std::sync::atomic::Ordering::Release);
    }
    /// ★ 2026-11-25 用户实锤"我点的子没反应"根治：玩家在我方延迟窗口内又点了一下 =
    ///   取消 AI 的等待、下一个 OnTimer tick（≤100ms）立即应着。
    ///   旧实现让 AI 睡满 500ms，期间玩家的每次点击都被 return 1 丢弃 → 玩家连点全被吞。
    #[inline]
    pub(crate) fn ai_force_due() {
        G_AI_DUE_MS.store(fx_now_ms(), std::sync::atomic::Ordering::Release);
    }
    /// ★ ROUND_51e（SDD §3 M3 / INV-4）：吃子反馈**延迟到滑行结束**才打点——
    ///   玩家先看到"冲过去"，再看到"吃掉了"（因果可读），不再是两者并行。
    #[inline]
    pub(crate) fn fx_capture_at(cell: usize, ms: u64) {
        // ★ ROUND_26 D1-01：单次打包写（cell+ms 配对原子），消除"新 cell 旧 ms"撕裂
        G_FX_CAPTURE.store(pack_fx(cell, ms), std::sync::atomic::Ordering::Release);
    }
    /// ★ ROUND_51e：同归起点格反馈的**延迟**版本（与吃子反馈同时刻）。
    /// 判据由调用方给：吃子后落点格为空 ⟺ 同归（见 is_capture 注释与 rules.rs 逐分支）。
    #[inline]
    pub(crate) fn fx_mutual_from_at(cell: usize, ms: u64) {
        G_FX_MUTUAL_FROM.store(pack_fx(cell, ms), std::sync::atomic::Ordering::Release);
    }
    #[inline]
    pub(crate) fn fx_flip(cell: usize) {
        G_FX_FLIP.store(pack_fx(cell, fx_now_ms()), std::sync::atomic::Ordering::Release);
    }
    /// AI 翻棋专用动画打点（橙色脉冲，与玩家白闪区分）
    #[inline]
    pub(crate) fn fx_ai_flip(cell: usize) {
        G_FX_AI_FLIP.store(pack_fx(cell, fx_now_ms()), std::sync::atomic::Ordering::Release);
    }
    /// ★ 2026-11-26 被吃子揭示打点（治"无故棋子消失"观感）：吃子动画期间把被吃子【正面】
    ///   画出渐缩。rank/side 是被吃子身份（side_raw：0=蓝/1=红，被吃子必为攻击方对家）。
    #[inline]
    pub(crate) fn fx_capture_piece(cell: usize, rank: u8, side_raw: u8) {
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
    pub(crate) fn record_death_log(before: &State, st: &State, from: usize, to: usize, ev: crate::state::Ev) {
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
    pub(crate) fn cell_eq(a: &Cell, b: &Cell) -> bool {
        a.rank == b.rank && a.side == b.side && a.revealed == b.revealed
    }
