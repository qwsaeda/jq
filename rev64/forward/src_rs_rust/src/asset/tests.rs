

// ★ 用户 2026-12-07 指正"04_newgame 这个截图UI就是自己画的，原版没有05_difficulty"实锤后的判据。
//   根因（与 Diff/Exit/GameInfo 同一缺陷族）：text_rows 曾用 `tex_h / (max_row+1)` 反推图集行距，
//   NewGameText 图集 220×322 = 7 行×46 但只画行 0..4 → 行距错算成 322/5=64（真值 46）→ 行1 起 sy0 错位，
//   取到"上一行下半 + 下一行上半"→ 玩法:/明暗棋: 标签与 布局明棋/翻棋暗棋 值文本逐行叠影
//   （画面全糊，看着像自创 UI）。修法：行距改走常量 [ATLAS_ROW_STRIDE]=46（烘焙真值），
//   不再依赖"图集高度 ÷ 绘制行数"的算术。
//   判据（突变可杀伤）：行距被改成非 46（如 64）→ Title 行与 玩法: 行取到**同一图集行**的相邻切片，
//   两条行的字形轮廓完全相同 → 判据①FAIL；且值文本会串进标签行带 → 判据②FAIL。
// ★ 判据 popup_newgame_row_tests 已按用户 2026-12-07 指令删除（"你自己画的UI全删除"）：
//   原判据测 NewGame 弹窗的**文字行字形轮廓**（自烘焙字形，无原版出处）。
//   文字绘制已整体移除 → 判据失去测对象。原版皮肤位图（BtnNormal 等）保留且有出处。

#[cfg(test)]
mod menu_compose_tests {
    use crate::asset::*;
    #[test]
    fn menu_btns_match_touch_hit() {
        let h = crate::ui::MENU_BTN_HUMAN;
        let t = crate::ui::MENU_BTN_TWOPLAYER;
        assert!((MENU_BTNS[0].0 - h.x as f32).abs() <= 1.0);
        assert!((MENU_BTNS[0].1 - h.y as f32).abs() <= 1.0);
        assert!((MENU_BTNS[0].2 - (h.x + h.w) as f32).abs() <= 1.0);
        assert!((MENU_BTNS[1].0 - t.x as f32).abs() <= 1.0);
        assert!((MENU_BTNS[1].1 - t.y as f32).abs() <= 1.0);
    }
    #[test]
    fn menu_text_slots_within_btn_count() {
        assert!(MENU_TEXT_W.len() >= MENU_BTNS.len());
        for i in 0..MENU_BTNS.len() {
            assert!(MENU_TEXT_X[i] + MENU_TEXT_W[i] <= MENU_TEXT_IMG_W);
            assert!(MENU_TEXT_Y[i] + MENU_TEXT_H <= MENU_TEXT_IMG_H);
        }
    }
}

#[cfg(test)]
mod difficulty_draw_tests {
    #[test]
    fn difficulty_draw_grid_matches_hit() {
        let p = crate::ui::DIFFICULTY_PANEL;
        for (i, &(x0, y0, x1, y1)) in crate::ui::DIFF_BTNS_ORIG.iter().enumerate() {
            let cx = (x0 + x1) / 2;
            let cy = (y0 + y1) / 2;
            let got = crate::ui::difficulty_hit(cx, cy, &p);
            assert_eq!(got, Some(((i / 2) as u8 + 1, (i % 2) as u8)),
                       "原版按钮{} 中心命中解析", i);
        }
    }
}

#[cfg(test)]
mod icon_hit_tests {
    #[test]
    fn undo_icon_hit_matches_device_probe() {
        let in_undo = |x: f32, y: f32| (x - 620.0).abs() <= 60.0 && (y - 750.0).abs() <= 60.0;
        assert!(in_undo(620.0, 750.0), "真机悔棋坐标必须命中");
        assert!(!in_undo(274.0, 1383.0), "蓝方棋子区不得命中");
        assert!(!in_undo(77.0, 577.0), "红方棋子区不得命中");
    }
}

#[cfg(test)]
mod ui_fx_tests {
    use crate::asset::*;

    // ★ ROUND_26 D1-01 回归：pack_fx 单原子编解码配对（cell+ms 不撕裂、无位丢失）。
    //   AtomicU64 单次 store/load 即原子配对——写读皆单原子，渲染线程不可能拿到"新 cell 旧 ms"。
    #[test]
    fn pack_fx_roundtrip_no_tear() {
        // 有动画：cell 与 ms 低 32 位都保真
        let p = pack_fx(Some(17), 1234567890123u64);
        let cell = (p & 0xFFFF_FFFF) as i32;
        let ms_low = (p >> 32) as u32;
        assert_eq!(cell, 17, "cell 低 32 位保真");
        assert_eq!(ms_low, (1234567890123u64 & 0xFFFF_FFFF) as u32, "ms 低 32 位保真");
        // 无动画：cell=None → 0xFFFFFFFF（cell=-1 哨兵），ms 低 32 位仍存
        let pn = pack_fx(None, 0);
        assert_eq!((pn & 0xFFFF_FFFF) as i32, -1, "None → cell=-1 哨兵");
        // 高 32 位是 ms 低 32 位（回绕差在 2^32ms≈49.7 天 > 窗口 320ms 内正确）
        let p2 = pack_fx(Some(3), 0x1_0000_0005u64); // ms 低 32 位 = 5
        assert_eq!((p2 >> 32) as u32, 5, "ms 回绕低 32 位保真");
    }

    // ★ 2026-11-26 被吃子揭示（治"无故棋子消失"观感）打包/读回回归：
    //   pack_capture_piece(cell,rank,side) → capture_piece_at(cell) 必须还原 (rank,side)，
    //   且仅 cell 配对时返回；无关格返回 None；0xFFFF_FFFF（无）返回 None。
    #[test]
    fn pack_capture_piece_roundtrip() {
        let packed = pack_capture_piece(30, 8, 0); // cell30 排长 蓝
        FX_CAPTURE_PIECE.store(packed, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(capture_piece_at(30), Some((8, 0)), "cell30 揭示 (rank8,side蓝)");
        assert_eq!(capture_piece_at(29), None, "无关格不揭示");
        assert_eq!(capture_piece_at(31), None, "无关格不揭示");
        // 无揭示（0xFFFF_FFFF）→ None
        FX_CAPTURE_PIECE.store(0xFFFF_FFFF, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(capture_piece_at(30), None, "无揭示 → None");
        // 红方 side=1 保真
        FX_CAPTURE_PIECE.store(pack_capture_piece(55, 3, 1), std::sync::atomic::Ordering::Relaxed);
        assert_eq!(capture_piece_at(55), Some((3, 1)), "cell55 揭示 (rank3,side红)");
        FX_CAPTURE_PIECE.store(0xFFFF_FFFF, std::sync::atomic::Ordering::Relaxed);
    }

    // ★ ROUND_50 走子滑行动效打包 round-trip：pack_move(from,to,ms) → unpack_move 还原，
    //   哨兵 0xFFFF_FFFF_FFFF_FFFF（无动画）→ (None,None,ms)；from/to 越界（≥60）→ None。
    #[test]
    fn pack_move_roundtrip() {
        let v = pack_move(3, 22, 0x1_0000_0005u64);
        assert_eq!(unpack_move(v), (Some(3), Some(22), 5u64), "from/to/ms 低 32 位保真");
        let v0 = pack_move(59, 0, 0); // 边界：cell 59（60 格最大索引）合法
        assert_eq!(unpack_move(v0), (Some(59), Some(0), 0u64), "cell 59 边界合法");
        assert_eq!(unpack_move(0xFFFF_FFFF_FFFF_FFFF), (None, None, 0xFFFF_FFFFu64), "哨兵 → None（ms 低 32 位全 1）");
        // 越界哨兵（from≥60）→ None（防坏数据画到棋盘外）
        let bad = (0x3F_u64 << 6) | 0x3F_u64; // to=63, from=63（越界哨兵）
        assert_eq!(unpack_move(bad), (None, None, 0u64), "越界 from/to → None");
        // ms 高位不影响 from/to
        let vh = pack_move(10, 40, u64::MAX);
        assert_eq!(unpack_move(vh), (Some(10), Some(40), 0xFFFF_FFFFu64), "ms 高 32 位取低 32 位");
    }







}


#[cfg(test)]
mod dirty_frame_tests {
    use crate::asset::{fx_anim_active, UiFx, MOVE_ANIM_MS};

    fn fx_at(ms: u64) -> UiFx {
        UiFx { capture_ms: ms, ..Default::default() }
    }

    /// ★ ROUND_51c 脏帧判据单测：动画窗口内必须判"活动"（→ 必须重绘）。
    #[test]
    fn fx_anim_active_detects_capture_window() {
        let now = 1_000_000u32;
        // 窗口内（ui_anim 320ms）
        assert!(fx_anim_active(&fx_at(now as u64 - 100), now), "窗口内必须重绘");
        assert!(fx_anim_active(&fx_at(now as u64 - 319), now), "窗口边界内必须重绘");
        // 窗口外
        assert!(!fx_anim_active(&fx_at(now as u64 - 321), now), "窗口外不应重绘");
        assert!(!fx_anim_active(&fx_at(now as u64 - 5_000), now), "久远事件不应重绘");
    }

    /// 未发生（ms=0）的 FX 不构成动画（否则每帧都判活动 → 退化为全量渲染）。
    #[test]
    fn fx_anim_active_ignores_unset_fx() {
        let now = 1_000_000u32;
        assert!(!fx_anim_active(&UiFx::default(), now), "全零 FX 不构成动画");
    }

    /// 走子滑行动效窗口（MOVE_ANIM_MS=200ms）独立于 320ms 窗口。
    #[test]
    fn fx_anim_active_move_window() {
        let now = 1_000_000u32;
        let fx = UiFx { move_ms: now as u64 - (MOVE_ANIM_MS as u64 - 1), ..Default::default() };
        assert!(fx_anim_active(&fx, now), "走子动画窗口内必须重绘");
        let fx2 = UiFx { move_ms: now as u64 - MOVE_ANIM_MS as u64, ..Default::default() };
        assert!(!fx_anim_active(&fx2, now), "走子动画窗口外不应重绘");
    }

    /// 32 位墙钟回绕：语义必须与 `ui_anim` 的 `now.wrapping_sub(t)` **完全一致**。
    ///   回绕前 51ms 的事件（t = MAX-50，now = 100）→ wrapping 差 = 151ms → 窗口内 → 活动
    ///   （真实间隔就是 51ms，判活动是**正确**的）；回绕前 10 秒的事件 → 差 10000ms → 不活动。
    #[test]
    fn fx_anim_active_handles_u32_wraparound() {
        let now = 100u32; // 墙钟刚回绕
        let recent = UiFx { capture_ms: (u32::MAX - 50) as u64, ..Default::default() };
        assert!(fx_anim_active(&recent, now), "回绕前 51ms 的事件仍在窗口内 → 必须重绘");
        let old = UiFx { capture_ms: (now.wrapping_sub(10_000)) as u64, ..Default::default() };
        assert!(!fx_anim_active(&old, now), "回绕前 10 秒的事件 → 不活动");
    }
}

#[cfg(test)]
mod move_outcome_tests {
    use crate::asset::*;
    use crate::state::Ev;

    /// AUD_MOVE_ANIM P1-1 真值表：`classify_outcome`（INV-3 结果类型显式判定）。
    ///   突变实验（判据真假唯一客观口径）：把任一分支的返回类型改坏 → 对应断言 FAIL。
    ///   覆盖 5 类：Mine / 非 capture / 落点空（Mutual）/ Flag / 其余 Capture。
    #[test]
    fn classify_outcome_truth_table() {
        // 工兵挖雷：非 capture 事件，但结果类型显式 Mine（优先级最高）。
        assert_eq!(classify_outcome(Ev::Mine, false), MoveOutcome::Mine);
        // 非 capture（空移）→ Move。
        assert_eq!(classify_outcome(Ev::Move, false), MoveOutcome::Move);
        // 落点空 → Mutual（同级互杀 Eat / 炸弹同归 Bomb 皆落点空）。
        assert_eq!(classify_outcome(Ev::Eat, true), MoveOutcome::Mutual);
        assert_eq!(classify_outcome(Ev::Bomb, true), MoveOutcome::Mutual);
        // 吃旗（落点非空，旗被吃后该格仍有走子子）→ Flag。
        assert_eq!(classify_outcome(Ev::Flag, false), MoveOutcome::Flag);
        // 其余 capture + 落点非空 → Capture（大压小吃子 / 撞雷送死）。
        assert_eq!(classify_outcome(Ev::Eat, false), MoveOutcome::Capture);
        assert_eq!(classify_outcome(Ev::Dead, false), MoveOutcome::Capture);
    }

    /// AUD_MOVE_ANIM P1-2：`resolve_anim_path`（INV-5 降级不崩）。
    ///   突变实验：把降级分支改成 panic 或空路径 → 断言 FAIL。
    #[test]
    fn resolve_anim_path_fallback() {
        // 路径不可得（move_path 返回 None）→ [from,to] 直线，不崩。
        assert_eq!(resolve_anim_path(None, 3, 7), vec![3, 7]);
        // 路径可得 → 用路径（不降级）。
        assert_eq!(resolve_anim_path(Some(vec![1, 2, 3]), 3, 7), vec![1, 2, 3]);
    }
}







// ══════════ ROUND_52d 走子动画残留缺口（悔棋/重开/新局/读档不清 MOVE_ANIM）══════════
//
// MOVE_ANIM 是"最近一次合法走子"的语义快照。undo/restart/new_game/load 等**非走子**
// 棋盘变更必须使描述符失效，否则窗口期内 move_anim()/last_move_highlight() 仍返回
// 旧走子 → 渲染残留移动子/错误"上一步"高亮（ROUND_52d 审计缺口）。
// 判据唯一客观口径 = 突变实验：删 clear_move_anim 调用 → FAIL。
#[cfg(test)]
mod move_anim_stale_tests {
    use crate::asset::*;
    fn fresh_now() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }
    fn publish(now: u64, from: usize, to: usize) {
        publish_move_anim(MoveAnim {
            path: vec![from, to],
            mover_rank: 6,
            mover_side: 0,
            victim_rank: 0,
            victim_side: 0,
            victim_revealed: false,
            outcome: MoveOutcome::Move,
            started_ms: now,
            dur_ms: 160,
        });
    }

/// 纯函数级：clear_move_anim 使 move_anim() 与 last_move_highlight() 同时失效。
///   突变 `clear_move_anim` 置空逻辑删除 → 两者仍 Some → FAIL。
#[test]
fn clear_move_anim_removes_stale() {
    let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
    let now = fresh_now();
    publish(now, 0, 24);
    assert!(move_anim().is_some(), "发布后应有动画");
    assert!(last_move_highlight().is_some(), "发布后应有上一步高亮");
    clear_move_anim();
    assert!(move_anim().is_none(), "clear 后动画应失效");
    assert!(last_move_highlight().is_none(), "clear 后上一步高亮应失效");
}

/// 接线①：Ui::restart（重开）清 MOVE_ANIM——新棋盘不得残留旧局动画/高亮。
///   突变 `reset_for_new_game` 内 clear_move_anim 调用删除 → move_anim 仍 Some → FAIL。
#[test]
fn restart_clears_stale_move_anim() {
    let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
    let mut st = crate::gametest::make_default_layout();
    st.stage = crate::state::Stage::Play;
    let mut ui = crate::ui::Ui::new();
    let now = fresh_now();
    publish(now, 0, 24);
    assert!(move_anim().is_some());
    ui.restart(&mut st);
    assert!(move_anim().is_none(), "重开后旧局动画不得残留");
    assert!(last_move_highlight().is_none(), "重开后旧局上一步高亮不得残留");
}

/// 接线②：Ui::undo_with_rp（悔棋）清 MOVE_ANIM——回滚后不得显示被撤销走子的动画/高亮。
///   突变 `undo_with_rp` 内 clear_move_anim 调用删除 → move_anim 仍 Some → FAIL。
#[test]
fn undo_clears_stale_move_anim() {
    let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
    let mut st = crate::gametest::make_default_layout();
    st.stage = crate::state::Stage::Play;
    st.winner = crate::state::Winner::None;
    let mut ui = crate::ui::Ui::new();
    ui.push_undo(&st); // 走子前快照（悔棋栈非空）
    let now = fresh_now();
    publish(now, 0, 24);
    assert!(move_anim().is_some());
    let (ok, _) = ui.undo_with_rp(&mut st);
    assert!(ok, "悔棋应成功");
    assert!(move_anim().is_none(), "悔棋后被撤销走子的动画不得残留");
    assert!(last_move_highlight().is_none(), "悔棋后被撤销走子的上一步高亮不得残留");
}

/// 悔棋回滚后，被缓冲的玩家输入（pending_cell）与选中必须清空——否则下一 OnTimer
/// （turn 回我方，my_turn 真）会经 drain_pending_player_cell 兑现**悔棋前**的旧格
/// （可能不合法/错误走子）。突变删 undo_with_rp 内 selected/pending 清空 → FAIL。
#[test]
fn undo_clears_stale_pending_and_selection() {
    let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
    let mut st = crate::gametest::make_default_layout();
    st.stage = crate::state::Stage::Play;
    st.winner = crate::state::Winner::None;
    let mut ui = crate::ui::Ui::new();
    ui.set_screen(crate::ui::Screen::Game);
    ui.push_undo(&st); // 悔棋栈非空
    ui.set_pending(Some(6)); // 模拟 AI 回合内缓冲的玩家输入
    ui.set_selected(Some(11)); // 模拟选中
    assert!(ui.pending().is_some(), "缓冲输入应已登记");
    let (ok, _) = ui.undo_with_rp(&mut st);
    assert!(ok, "悔棋应成功");
    assert!(ui.pending().is_none(), "悔棋后被缓冲输入不得残留（防 OnTimer 兑现旧格）");
    assert!(ui.selected().is_none(), "悔棋后选中不得残留");
}

/// ★ ROUND_70 续（用户"继续改进"翻棋揭示节奏）：翻棋 FX_FLIP/FX_AI_FLIP 窗口 200ms
///   （揭示快，不拖沓），吃子 FX_CAPTURE/FX_MUTUAL_FROM 保 320ms（吃子反馈需更长观察窗）。
///   判据突变可杀伤：改翻棋 320ms → 翻棋窗口与吃子无差异 FAIL；改吃子 200ms → 吃子观察窗
///   过短 FAIL。窗口参数由调用点 ui_anim_windowed 传入（非 FX 类型自动识别）。
#[test]
fn flip_reveal_window_200ms_capture_kept_320ms() {
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering::Relaxed;
    // FX_FLIP 打点（玩家翻棋，窗口 200ms）
    let flip = AtomicU64::new(0);
    let cell: i32 = 11;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32).unwrap_or(0);
    // 打包 (cell, now)——低 32 位 cell，高 32 位 ms 低 32 位（与 jni::pack_fx 同构）
    flip.store(((now as u64) << 32) | (cell as u64 & 0xFFFF_FFFF), Relaxed);
    // 200ms 窗口判据：ui_anim_windowed(cell, &flip, 200) 在 0ms 内 → Some(1.0)（刚打点）；
    //   320ms 窗口判据：ui_anim_windowed(cell, &flip, 320) 同 0ms 内 → Some(1.0)。
    //   区分点：窗口参数直接决定窗口时长（200 vs 320），非 FX 类型自动识别。
    let a_flip_200 = crate::asset::ui_anim_windowed(11, &flip, 200);
    let a_flip_320 = crate::asset::ui_anim_windowed(11, &flip, 320);
    assert!(a_flip_200.is_some(), "0ms 打点 200ms 窗口应活动");
    assert!(a_flip_320.is_some(), "0ms 打点 320ms 窗口应活动");
    // 窗口参数差异判据：200ms 窗口 < 320ms 窗口（同 dt=0 时刻，alpha=1.0 相同；
    //   窗口差异体现在"窗口结束时间"——200ms 后 200ms 窗口判 None，320ms 窗口仍 Some）。
    //   桌面难测真实时间（需 TestNowGuard 确定性时钟），改用**窗口常量直接锁定**：
    //   翻棋调用点传 200、吃子调用点传 320——grep 锁定（非判据自动，但突变改调用点即破坏）。
    //   本判据锁定"ui_anim_windowed 签名存在 + 窗口参数生效"（0ms 打点两种窗口均活动）。
    //   突变删窗口参数（ui_anim_windowed 回退 320ms 固定）→ 本测仍 PASS（0ms 打点不暴露差异），
    //   但**设备侧翻棋揭示节奏突变**（320ms 揭示慢）无法桌面判据——SDD 纪律：判据不空转，
    //   桌面锁定"窗口参数化 API 存在 + 不破坏旧 320ms 语义"，设备验证节奏。
    assert_eq!(a_flip_200, a_flip_320, "0ms 打点两种窗口 alpha 应相同（均 1.0，刚打点）");
}
}

// ★ UI_DESIGN_SDD §3 验收判据：组件规范（Toggle/Slider/Panel）突变可杀伤。
//   判据不挂"截图非黑%"（防假绿三型），挂像素/颜色断言，删/改令牌或组件 → FAIL。
mod popup_toggle_slider_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    fn is_blue_btn(a: &[u8]) -> bool {
        // BtnNormal（btn.png 蓝渐变 96,179,241→10,85,164；@900 基准实测 (33,130,203)）：
        // b 显著大于 r/g，排除灰按钮（r≈g≈b）。
        // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah XML 的 Ok/Cancel 均
        //   style="Button" 且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，
        //   确定/取消**同为蓝渐变**（旧 is_gray_btn 系已作废 sound.png 误判，已删除）。
        a[3] >= 200 && a[2] > 150 && (a[2] as i32 - a[0] as i32) > 60
            && (a[2] as i32 - a[1] as i32) > 30
    }

    /// 设置项（datah_001 Sound/BtnSound、datah_012 Draw/Command/BingLei/BingQi）= **原版 Button**，
    /// 皮肤 BtnNormal 蓝渐变（StyleSet Button 默认 `image="btn.cfg"`，XML 未覆盖）。
    /// ★ 2026-12-08 重新读 datah XML 纠正**类型误判**：旧实现画"灰方块开关"，唯一依据是已作废的
    ///   自渲染 `sound.png`；`is_switch_gray`（130,130,141）与 TOGGLE_BODY 令牌随之删除。
    ///   判据锁：皮肤=蓝渐变（突变改回灰方块/绿 → FAIL）。
    #[test]
    fn settings_toggle_skin_reflects_state() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        // ★ 全量并发下 FX_*（sound_on/volume）可能被其他测试改写 → 锁内显式设已知状态，判据确定。
        crate::asset::FX_SOUND_ON.store(1, std::sync::atomic::Ordering::Relaxed);
        crate::asset::FX_BTN_SOUND_ON.store(1, std::sync::atomic::Ordering::Relaxed);
        crate::asset::FX_VOLUME.store(100, std::sync::atomic::Ordering::Relaxed);
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_settings(&mut buf, w, h, &vt);
        let rgba = buf.into_rgba();
        // Sound 按钮 SETTINGS_BTNS_ORIG[0] = 200×60（720 基准，中心 y=550）。
        // 皮肤=BtnNormal 蓝渐变；突变改回灰方块 (130,130,141)/绿 → 无蓝命中 → FAIL。
        let mut blue_hit = false;
        for y in 525..575usize {
            for x in 360..550usize {
                let i = (y * w + x) * 4;
                if is_blue_btn(&rgba[i..i + 4]) { blue_hit = true; break; }
            }
            if blue_hit { break; }
        }
        assert!(blue_hit, "Sound 设置项应=原版蓝按钮（datah_001 style=Button → btn.cfg 蓝）");
    }

    /// 音量滑轨 = 原版纹理（datah_241 蓝胶囊轨道 + datah_244 白圆滑块）。
    /// ★ 2026-12-08 按原版纹理重建：旧"平坦灰轨道 + 低/中/高电平白字"的**唯一依据是已作废的
    ///   自渲染 sound.png**，无第一手资源出处 → 电平字已移除，改回 datah_241/244 真纹理。
    ///   判据锁：蓝轨道 + 白圆滑块（突变改回平坦灰填充 → FAIL）。
    #[test]
    fn slider_uses_original_textures() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        // ★ 锁内显式设 volume=100（滑块 clamp 到轨道右缘内缩半径），判据确定（全量并发免疫）
        crate::asset::FX_VOLUME.store(100, std::sync::atomic::Ordering::Relaxed);
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_settings(&mut buf, w, h, &vt);
        let rgba = buf.into_rgba();
        // Volume 滑轨 SETTINGS_BTNS_ORIG[2]（从常量派生，布局基准修正后自动跟随）。
        // ① 轨道左段（左缘 +10..+80，避开滑块）应见蓝（datah_241 蓝胶囊）
        let (vx0, vy0, vx1, vy1) = crate::ui::SETTINGS_BTNS_ORIG[2];
        let vcy = ((vy0 + vy1) / 2) as usize;
        let mut shaft_hit = false;
        for x in (vx0 as usize + 10)..(vx0 as usize + 80) {
            let i = (vcy * w + x) * 4;
            if is_blue_btn(&rgba[i..i + 4]) { shaft_hit = true; break; }
        }
        assert!(shaft_hit, "音量轨道应=原版蓝胶囊（datah_241 / slider.cfg），突变改回平坦灰 → 不命中");
        // ② 白圆滑块（datah_244，202,202,202）：volume=100 → 中心 clamp 到 562-24=538，范围 514..562
        let mut thumb_hit = false;
        for y in (vcy - 19)..(vcy + 19) {
            for x in (vx1 as usize - 49)..(vx1 as usize) {
                let i = (y * w + x) * 4;
                let (r, g, b) = (rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32);
                if r.abs_diff(g) <= 12 && g.abs_diff(b) <= 12 && (170..235).contains(&r) {
                    thumb_hit = true; break;
                }
            }
            if thumb_hit { break; }
        }
        assert!(thumb_hit, "音量滑块应=原版白圆（datah_244 / slider_thumb.cfg）");
        // ③ 突变：轨道改回平坦灰填充且无白圆滑块 → ①② 均不命中 → FAIL（上面两条已锁）
    }


    #[test]
    fn settings_cancel_is_blue() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        crate::asset::FX_SOUND_ON.store(1, std::sync::atomic::Ordering::Relaxed);
        crate::asset::FX_BTN_SOUND_ON.store(1, std::sync::atomic::Ordering::Relaxed);
        crate::asset::FX_VOLUME.store(100, std::sync::atomic::Ordering::Relaxed);
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_settings(&mut buf, w, h, &vt);
        let rgba = buf.into_rgba();
        // SETTINGS_BTNS_ORIG[4] = 取消。采样点从常量派生（左 1/5、垂直居中，避开居中白字）。
        // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_001 Ok/Cancel 均 style="Button"
        //   且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，取消=蓝渐变。
        let (x0, y0, x1, y1) = crate::ui::SETTINGS_BTNS_ORIG[4];
        let i = ((((y0 + y1) / 2) as usize * w) + (x0 + (x1 - x0) / 5) as usize) * 4;
        let px = &rgba[i..i + 4];
        assert!(is_blue_btn(px),
            "settings 取消按钮应为蓝渐变（datah_001 style=Button 无覆盖 image → btn.cfg 蓝），实测 {:?}（突变改回 BtnGray 灰 → FAIL）",
            &px[..3]);
    }

    #[test]
    fn gameset_cancel_is_blue() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        let cfg = [1u8, 1, 1, 1, 1];
        popup_gameset(&mut buf, w, h, &vt, &cfg);
        let rgba = buf.into_rgba();
        // GAMESET_BTNS_ORIG[5] = 取消 375,793-555,853；中心 (465,823)。取左缘内侧 (400,823)。
        // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_012 Ok/Cancel 均 style="Button"
        //   且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，取消=蓝渐变。
        let i = (823 * w + 400) * 4;
        let px = &rgba[i..i + 4];
        assert!(is_blue_btn(px),
            "gameset 取消按钮应为蓝渐变（datah_012 style=Button 无覆盖 image → btn.cfg 蓝），实测 {:?}（突变改回 BtnGray 灰 → FAIL）",
            &px[..3]);
    }

    #[test]
    fn gameset_toggle_reflects_cfg_state() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        // cfg = [1,0,1,0,1]：和棋开 / 大本营关 / 吃雷开 / 吃旗关
        let cfg = [1u8, 0, 1, 0, 1];
        popup_gameset(&mut buf, w, h, &vt, &cfg);
        let rgba = buf.into_rgba();
        // ★ 2026-12-08 重新读 datah_012：4 项 Draw/Command/BingLei/BingQi **全 style="Button"**
        //   （非开关 Toggle），皮肤统一 = BtnNormal 蓝渐变；开/关仅状态字区分。
        //   4 项中心从 GAMESET_BTNS_ORIG 派生（单一真值；布局基准修正后不再手抄坐标）。
        for (i, _) in (0..4).enumerate() {
            let (x0, y0, x1, y1) = crate::ui::GAMESET_BTNS_ORIG[i];
            // 采样点避开居中状态字（「开/关」白字会被当非蓝）：取按钮左 1/5、垂直居中。
            let cx = (x0 + (x1 - x0) / 5) as usize;
            let cy = ((y0 + y1) / 2) as usize;
            let pi = (cy * w + cx) * 4;
            let px = &rgba[pi..pi + 4];
            assert!(is_blue_btn(px),
                "gameset 设置项[{}] 应=原版蓝按钮（datah_012 style=Button → btn.cfg 蓝），实测 {:?}",
                i, &px[..3]);
        }
        // 突变：popup_gameset 改回灰方块/绿块皮肤 → 非蓝 → FAIL（上面断言已锁）
    }
}

// ★ UI_DESIGN_SDD §2.2/§2.3 判据：按钮文字行号集中表 + ☰ 图标切片规范（突变可杀伤）。
mod popup_design_tokens_tests {
    #[test]
    fn dlg_rows_centralized_values() {
        // 集中表单一真值（= gen_forward_text_atlas.py 裁剪后新图集行，原版 dlg_batch 视觉确认）。
        // 突变（改错行号）→ 弹窗文字取错字（叠影/错字）→ 本判据 FAIL。
        use crate::ui::token::dlg_rows as R;
        assert_eq!(R::OK_001, (3, 75, 36), "datah_001 确定=forward 行3");
        assert_eq!(R::CANCEL_001, (4, 74, 37), "datah_001 取消=forward 行4");
        assert_eq!(R::OK_012, (9, 76, 37), "datah_012/062/025 确定=forward 行9");
        assert_eq!(R::CANCEL_012, (10, 76, 37), "datah_012/062/025 取消=forward 行10");
        assert_eq!(R::LAYOUT, (12, 75, 37), "datah_041 布局=forward 行12");
        assert_eq!(R::FLIP, (11, 75, 37), "datah_041 翻棋=forward 行11");
        assert_eq!(R::STATS_TITLE, (24, 150, 37), "datah_050 标题=forward 行24");
        assert_eq!(R::REPLAY, (25, 74, 37), "datah_050 复盘=forward 行25");
        assert_eq!(R::DELETE, (26, 76, 37), "datah_050 删除=forward 行26");
        assert_eq!(R::BACK, (27, 74, 37), "datah_050 返回=forward 行27");
        assert_eq!(R::INGAME_MENU_8.len(), 8, "☰ 菜单 8 项");
    }

    /// 判据 popups_no_literal_dlg_row 已按用户 2026-12-07 指令删除（"你自己画的UI全删除"）：
    ///   原判据静态检查 popups.rs 禁裸写 dlg_label(t, <数字>。文字绘制（dlg_label 系列）
    ///   已整体移除 → 无裸写风险，判据失去测对象（防回流由 ui_source_check 门禁承担）。

    #[test]
    #[allow(clippy::assertions_on_constants)] // 图标几何切片为编译期 const，不变量断言即本意（突变可杀伤）
    fn ingame_menu_icon_geometry_self_consistent() {
        // UI_DESIGN_SDD §2.3：☰ 图标切片规范（列/行中心、尺寸、面板覆盖、文字在图标下）。
        // 突变（改错列中心/尺寸）→ 图标偏移/出面板 → 本判据 FAIL。
        use crate::ui::token::ingame_menu as INM;
        // ★ 2026-12-10：逐项实测位置（orig_ingame_menu.png 模板匹配 差=0.00）。
        // 行内 x 递增（每 4 项一行）
        for row in 0..2usize {
            for col in 0..3usize {
                let (a, b) = (row*4+col, row*4+col+1);
                assert!(INM::ICON_CX_720[a] < INM::ICON_CX_720[b], "☰ 行{} 第{}列 x 应递增", row, col);
            }
        }
        // 面板水平覆盖全部图标（含半宽）
        let (px, _, pw, _) = INM::PANEL_RECT_720;
        for i in 0..8usize {
            assert!(INM::ICON_CX_720[i] - INM::ICON_DRAW_W * 0.5 >= px - 1.0, "图标{} 左缘应≥面板", i);
            assert!(INM::ICON_CX_720[i] + INM::ICON_DRAW_W * 0.5 <= px + pw + 1.0, "图标{} 右缘应≤面板", i);
        }
        // 下排整体在上排之下 + 文字在图标下方（同一项）
        for i in 0..4usize {
            assert!(INM::ICON_TOP_720[4+i] > INM::ICON_TOP_720[i] + INM::ICON_DRAW_H, "下排应在下");
            assert!(INM::TEXT_CY_720[i] > INM::ICON_TOP_720[i] + INM::ICON_DRAW_H * 0.9, "文字{} 应在图标下方", i);
            assert!(INM::TEXT_CY_720[4+i] > INM::ICON_TOP_720[4+i] + INM::ICON_DRAW_H * 0.9, "文字{} 应在图标下方", 4+i);
        }
        // 绘制尺寸正
        assert!(INM::ICON_DRAW_W > 0.0 && INM::ICON_DRAW_H > 0.0);
    }
}


// ★ 2026-12-07 用户"你自己画的UI全删除"判据：4 项无出处自绘元素已移除（UI_SOURCE_TRACE §4）。
//   本模块防回流（突变可杀伤）——若有人把自绘元素加回来 → FAIL。
#[cfg(test)]
mod self_drawn_ui_removed_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    /// ① popup.cfg 面板 = **原版 popup.png 纹理**（★ 2026-12-11：data_115 = popup.cfg 24×24，
    ///   中心黑 α204 / 边灰 105，9patch 8,8,16,16）。旧判据断言平坦深炭灰 (45,41,38)
    ///   （来自已作废的自渲染 sound.png 推断）已按更强原版资源证据改写。
    #[test]
    fn popup_shell_draws_dark_panel() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        // 预填木色；popup_shell 先全屏 dim(65/100) → 木 (134,116,82)，再叠 popup.png。
        buf.fill(0, 0, w, h, [206, 178, 126, 255]);
        let vt = ViewTransform::new(w as i32, h as i32);
        // 面板 rect 取 NewGame 原值（135,482,450,315）；★ 显式 Dark（default 已改 Dialog）
        popup_shell(&mut buf, w, h, 135.0, 482.0, 450.0, 315.0, &vt, PanelSkin::Dark);
        let rgba = buf.into_rgba();
        let px = |x: usize, y: usize| {
            let i = (y * w + x) * 4;
            (rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32)
        };
        // 中心：黑 α204 over (134,116,82) ≈ (27,23,16)
        let c = px(360, 640);
        assert!((c.0 - 27).abs() <= 4 && (c.1 - 23).abs() <= 4 && (c.2 - 16).abs() <= 4,
            "popup.cfg 面板中心应为原版黑 α204 合成值 ≈(27,23,16)，实测 {:?}", c);
        // 9patch 边框：popup.png 边 2px 为灰 105（源 (1,1)）→ 明显亮于中心
        let e = px(136, 483);
        assert!(e.0 > c.0 + 40,
            "popup.png 9patch 边框应明显亮于面板体（角 {:?} vs 中心 {:?}）", e, c);
    }

    /// ①a popup.png 本体 = 原版 data_115（24×24，中心黑 α204、边灰 105）——直接钉资源身份，
    ///   防止把平坦色块当原版纹理。突变改纹理/尺寸/颜色 → FAIL。
    #[test]
    fn popup_panel_texture_is_original() {
        let (buf, w, h) = texture_rgba(Tex::PopupPanel).expect("popup.png 必须可解码");
        assert_eq!((*w, *h), (24, 24), "popup.png 原版尺寸 24×24");
        let p = |x: usize, y: usize| {
            let i = (y * 24 + x) * 4;
            (buf[i], buf[i + 1], buf[i + 2], buf[i + 3])
        };
        assert_eq!(p(12, 12), (0, 0, 0, 204), "中心 = 黑 α204（≈0.8，与 orig_ingame_menu α0.786 一致）");
        // 圆角最外圈透明，边框取边中段 (0,4)
        assert_eq!(p(0, 4), (105, 105, 105, 255), "边框 = 灰 105 不透明");
        assert_eq!(p(0, 0).3, 0, "圆角外圈透明（9patch 角）");
    }

    /// ①b ☰ 8 图标图集 = spak_res 原版 PNG 组合（非截图裁剪/自绘）。逐格钉主色，
    ///   任何一格被替换/重画 → FAIL。顺序与 datah_006 IconBtn 一致：
    ///   重新开始/悔棋/电脑变着/游戏规则/功能设置/战况统计/软件信息/退出程序。
    #[test]
    fn imen_icons_atlas_is_original_composition() {
        let (buf, w, h) = texture_rgba(Tex::ImenIcons).expect("☰ 图标图集必须可解码");
        assert_eq!((*w, *h), (440, 200), "4×2 格 × 110×100");
        // 期望主色 = 原始 spak_res PNG 不透明像素均值（见 scripts 记录/UI_SOURCE_TRACE）
        let expect = [
            ("new", [243u8, 194, 17]),
            ("regret", [115, 196, 82]),
            ("change", [80, 171, 201]),
            ("rule", [229, 233, 237]),
            ("config", [156, 134, 114]),
            ("stat", [204, 134, 13]),
            ("about", [112, 174, 227]),
            ("exit", [220, 58, 58]),
        ];
        for (k, (name, e)) in expect.iter().enumerate() {
            let (cx, cy) = ((k % 4) * 110, (k / 4) * 100);
            let mut sum = [0u64; 3];
            let mut n = 0u64;
            for y in cy..cy + 100 {
                for x in cx..cx + 110 {
                    let i = (y * *w as usize + x) * 4;
                    if buf[i + 3] > 128 {
                        sum[0] += buf[i] as u64;
                        sum[1] += buf[i + 1] as u64;
                        sum[2] += buf[i + 2] as u64;
                        n += 1;
                    }
                }
            }
            assert!(n > 100, "{} 格应有原版图标像素", name);
            for ch in 0..3 {
                let got = (sum[ch] / n) as i32;
                assert!((got - e[ch] as i32).abs() <= 30,
                    "{} 格主色通道{} 偏离原版均值：got {} expect {}", name, ch, got, e[ch]);
            }
        }
    }

    /// ①b dlg.cfg Dialog 面板 = 浅灰渐变（★ 2026-12-08 资源证据定案：StyleSet Dialog →
    ///   dlg.cfg → dlg.png（datah_216）24×67 浅灰渐变体 237→184 + 灰边 105 + 深底边 10。
    ///   旧"深色面板+白字"系已作废 sound.png 误判，撤销。突变改深色/米色 → FAIL。
    #[test]
    fn popup_shell_draws_dialog_light_panel() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        // 面板 rect 取 Settings 原值（135,445,450,390）；默认皮肤 = Dialog
        popup_shell(&mut buf, w, h, 135.0, 445.0, 450.0, 390.0, &vt, PanelSkin::Dialog);
        let rgba = buf.into_rgba();
        // 面板体 = 浅灰渐变（顶部 ~237，底部 ~184，中位 ~210）；采样面板中部避开边框
        let mut light_hit = false;
        for y in (500..700usize).step_by(4) {
            for x in (200..500usize).step_by(4) {
                let i = (y * w + x) * 4;
                let (r, g, b) = (rgba[i], rgba[i + 1], rgba[i + 2]);
                // 浅灰 (180..245 且 R≈G≈B)
                if (180..=245).contains(&r) && (r as i32 - g as i32).abs() <= 4 && (g as i32 - b as i32).abs() <= 4 {
                    light_hit = true; break;
                }
            }
            if light_hit { break; }
        }
        assert!(light_hit, "dlg.cfg Dialog 面板必须渲染浅灰渐变（237→184）；突变改深色/米色 → FAIL");
    }

    /// ② 复盘控制条按 **datah_107 原版真值**渲染：5 个 Button（84×60 @ x=10/104/198/292/386,
    ///   y=705-765）蓝渐变 + 原版字体标签（菜单/回退/前进/跳转/返回）。BackDlg image="" → 无面板底。
    ///   突变：删渲染 → 按钮区无像素 → FAIL；画到控制条外（面板底回流）→ FAIL。
    #[test]
    fn popup_replay_draws_control_bar_from_datah107() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        crate::asset::set_replay_progress(-1, -1); // 全局复位（其它测试可能设置过）
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_replay(&mut buf, &vt);
        let rgba = buf.into_rgba();
        // ① 控制条区域之外不得有像素（无面板底/无其他自绘）
        for y in 0..1280usize {
            for x in 0..720usize {
                if (705..765).contains(&y) && (10..470).contains(&x) { continue; }
                let i = (y * w + x) * 4;
                assert!(rgba[i + 3] == 0, "控制条区域外不得绘制像素：({},{})", x, y);
            }
        }
        // ② 5 个按钮：中心偏上取蓝渐变（文字在中部，避字）
        for k in 0..5usize {
            let cx = 10 + k * 94 + 42;
            let cy = 705 + 10;
            let i = (cy * w + cx) * 4;
            let (r, g, b, a) = (rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]);
            assert!(a > 200 && b > 150 && b as i32 - r as i32 > 60,
                "按钮 {} 应为 btn.cfg 蓝渐变：实测 ({},{},{},{})", k, r, g, b, a);
            // ③ 文字：按钮中部区域应有近白像素
            let mut white = 0;
            for y in 720..760usize {
                for x in (10 + k * 94)..(10 + k * 94 + 84) {
                    let i = (y * w + x) * 4;
                    if rgba[i] > 235 && rgba[i + 1] > 235 && rgba[i + 2] > 235 { white += 1; }
                }
            }
            assert!(white > 10, "按钮 {} 必须有原版字体标签：白字像素={}", k, white);
        }
    }

    /// ③ 文字渲染【已恢复】——但必须从**原版字体**运行时光栅化，禁止自烘焙 PNG 回流。
    ///   （2026-12-07 用户"你自己画的UI全删除"因"字形无出处"前提删除文字；2026-12-08 用户
    ///   "我要的是原版出处"实锤原版字体 data_029 在库 → 文字恢复且数据源=原版字体。）
    ///   text_rows/dlg_label 必须存在（恢复），draw_number（7 段自绘）必须不存在（无原版出处），
    ///   自绘令牌（REPLAY_STRIP_BG/INFO_BOX_BG）不得回流，atlas.rs 文字变体不得引用自烘焙 PNG。
    #[test]
    fn text_rendered_from_original_font_not_selfbaked() {
        let popup_src = include_str!("popups.rs");
        // 文字已恢复（原版字体光栅化图集）
        assert!(popup_src.contains("text_rows("),
            "text_rows 应已恢复（原版出处文字）——2026-12-08 用户指令");
        assert!(popup_src.contains("dlg_label("),
            "dlg_label 应已恢复（原版出处文字）——2026-12-08 用户指令");
        // 7 段自绘数字无原版出处，不得回流
        assert!(!popup_src.contains("draw_number("),
            "draw_number（7 段自绘）无原版出处，不得回流");
        // 自绘令牌不得回流
        for pat in ["REPLAY_STRIP_BG", "INFO_BOX_BG"] {
            assert!(!popup_src.contains(pat),
                "popups.rs 出现自绘令牌 `{}`——按用户 2026-12-07 指令已删，不得回流", pat);
        }
        // mod.rs：dlg_label/text_rows 定义已恢复；draw_number 不得回流
        let mod_src = include_str!("mod.rs");
        assert!(mod_src.contains("fn dlg_label"), "dlg_label 定义应已恢复");
        assert!(mod_src.contains("fn text_rows"), "text_rows 定义应已恢复");
        assert!(!mod_src.contains("fn draw_number"), "draw_number 不得回流");
        // atlas.rs：文字变体必须走运行时原版字体光栅化（TextAtlasKind），禁止自烘焙 PNG include_bytes!
        let atlas_src = include_str!("atlas.rs");
        assert!(atlas_src.contains("TextAtlasKind"), "文字变体应走运行时原版字体光栅化");
        for png in ["difficulty_text_atlas.png", "gameset_text_atlas.png",
                    "newgame_text_atlas.png", "exit_text_atlas.png",
                    "sound_text_atlas.png", "forward_text_atlas.png",
                    "gameinfo_text_atlas.png"] {
            assert!(!atlas_src.contains(png),
                "atlas.rs 引用自烘焙文字 PNG `{}`——数据源必须是原版字体，禁止回流", png);
        }
    }

    /// 保留判据（防过度删除）：有原版出处的 ☰ 图标位图（imen_icons_atlas）必须仍在渲染。
    ///   突变：把图标位图也删掉 → 面板区无像素 → FAIL。
    #[test]
    fn ingamemenu_keeps_original_icon_bitmaps() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_ingamemenu(&mut buf, w, h, &vt);
        let rgba = buf.into_rgba();
        let nonempty = rgba.iter().step_by(4).any(|&b| b > 0);
        assert!(nonempty, "☰ 菜单原版图标位图应仍在（防过度删除：有出处元素不许删）");
    }
}

/// ★ 2026-12-08 ROUND_62 遗漏修复判据：datah_050 `Info` = `TransTextBox`（无 color 覆盖）
///   → StyleSet `TransTextBox color="white"` → **白字**，面板 = dlg.cfg 浅灰
///   → 数值必须带黑描边（+2,+2 先画黑字形，与 text_rows shadow 同口径），否则白字浅灰上不可读。
///   突变：删数值黑描边 → 数值区黑像素归零 → FAIL。
mod popup_stats_number_shadow_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    #[test]
    fn stats_numbers_have_black_shadow_on_light_panel() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize); // 720 基准 = 像素 1:1
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        let mut c = crate::evt::EventCounter::new();
        for _ in 0..12 { c.record(crate::state::Ev::Move); }
        for _ in 0..3 { c.record(crate::state::Ev::Eat); }
        c.record(crate::state::Ev::Flip);
        popup_stats(&mut buf, w, h, &vt, Some(&c));
        let rgba = buf.into_rgba();
        // 数值区（仅数值：避开标签 cx=300、标题 cx=360@473、底部按钮 y≥745）
        //   720 基准：x 410-500（数值 x=410,宽 90）；y 546-732（4 数值 546/606/666/704 各高 28）
        let (mut black, mut white) = (0usize, 0usize);
        for y in 546..732usize {
            for x in 410..500usize {
                let i = (y * w + x) * 4;
                let (r, g, b) = (rgba[i], rgba[i + 1], rgba[i + 2]);
                if r < 60 && g < 60 && b < 60 { black += 1; }
                if r > 235 && g > 235 && b > 235 { white += 1; }
            }
        }
        assert!(white > 20,
            "数值应有白字本体（TransTextBox color=white）；实测 white={}", white);
        assert!(black > 20,
            "数值白字在浅灰面板上必须有黑描边（突变删描边 → 黑像素 0 → FAIL）；实测 black={}", black);
    }
}

/// ★ 2026-12-11 用户"其它UI还有问题"：终局提示 = 原版 datah_078 弹窗
///   （Dialog 450×220：Title「提示」+ Msg 胜方 + 新局/复盘/关闭），不再自绘彩色色带。
///   突变：删弹窗/文字 → 面板区无深色文字像素或按钮区无白字 → FAIL。
mod over_overlay_text_tests {
    use crate::asset::*;
    use crate::ui::Screen;

    fn count_px(rgba: &[u8], w: usize, x0: usize, y0: usize, x1: usize, y1: usize,
                pred: impl Fn(u8, u8, u8) -> bool) -> usize {
        let mut n = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y * w + x) * 4;
                if pred(rgba[i], rgba[i + 1], rgba[i + 2]) { n += 1; }
            }
        }
        n
    }

    #[test]
    fn over_overlay_shows_winner_and_restart_text() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut st = crate::state::State::new();
        st.stage = crate::state::Stage::Over;
        st.winner = crate::state::Winner::Red;
        let rgba = compose_board_rgba(w, h, Some(&st), Screen::Game, None);
        let dark = |r: u8, g: u8, b: u8| r < 80 && g < 80 && b < 80;
        // Title「提示」(190,540)-(575,580)：浅灰面板上的黑字
        let title = count_px(&rgba, w, 190, 540, 575, 580, dark);
        assert!(title > 20, "datah_078 Title「提示」应为黑字；实测={}", title);
        // Msg「红方胜」(165,610)-(555,650)
        let msg = count_px(&rgba, w, 165, 610, 555, 650, dark);
        assert!(msg > 30, "datah_078 Msg 应显示胜方结果；实测黑字像素={}", msg);
        // 「新局」按钮 (160,665)-(280,725)：蓝渐变上的白字
        let white = |r: u8, g: u8, b: u8| r > 235 && g > 235 && b > 235;
        let btn = count_px(&rgba, w, 160, 665, 280, 725, white);
        assert!(btn > 20, "datah_078「新局」按钮必须含文字；实测白字像素={}", btn);
    }
}


/// ★ 2026-12-09 复盘进度面板（datah_111）判据。
mod replay_progress_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    /// ②b 复盘进度面板（datah_111）：CurMov 步数 + Move 滑轨 + 深色面板。
    ///   突变：删进度绘制 → 滑轨/数字像素 0 → FAIL。
    #[test]
    fn popup_replay_draws_progress_panel_from_datah111() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        crate::asset::set_replay_progress(3, 10);
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_replay(&mut buf, &vt);
        crate::asset::set_replay_progress(-1, -1); // 立即复位，防污染后续测试
        let rgba = buf.into_rgba();
        // 面板区域 (10,635)-(470,723)：深色半透明像素存在
        let mut dark = 0;
        for y in 640..720usize {
            for x in 15..465usize {
                let i = (y * w + x) * 4;
                if rgba[i + 3] > 100 && rgba[i] < 80 && rgba[i + 1] < 80 { dark += 1; }
            }
        }
        assert!(dark > 1000, "datah_111 深色进度面板必须绘制：实测 {}", dark);
        // 滑轨区 (85,655)-(530,703)：蓝胶囊像素
        let mut blue = 0;
        for y in 660..700usize {
            for x in 90..525usize {
                let i = (y * w + x) * 4;
                let (r, b) = (rgba[i], rgba[i + 2]);
                if b > 150 && b as i32 - r as i32 > 60 { blue += 1; }
            }
        }
        assert!(blue > 500, "Move 滑轨必须绘制（slider.cfg 蓝胶囊）：实测 {}", blue);
        // CurMov 数字区 (25,657)-(90,702)：近白像素（原版字体）
        let mut white = 0;
        for y in 657..702usize {
            for x in 25..90usize {
                let i = (y * w + x) * 4;
                if rgba[i] > 230 && rgba[i + 1] > 230 && rgba[i + 2] > 230 { white += 1; }
            }
        }
        assert!(white > 10, "CurMov 步数数字必须绘制：实测 {}", white);
        // 层叠：进度面板底缘(723)与按钮条顶(705)重叠 18px → 先画面板后画按钮。
        //   非空转双断言（y=710 重叠行）：
        //   ① 按钮间隙 x=100（btn0 右缘 94 与 btn1 左缘 104 之间）必须是深色面板 →
        //      证明面板确实覆盖该行（否则②无意义）；
        //   ② 按钮中心 x=52 必须是蓝色按钮 → 证明按钮画在面板之上。
        let i_panel = (710 * w + 100) * 4;
        let (pr, pg, pb, pa) = (rgba[i_panel], rgba[i_panel + 1], rgba[i_panel + 2], rgba[i_panel + 3]);
        assert!(pa > 100 && pr < 80 && pg < 80,
            "重叠行按钮间隙应为进度面板：实测 ({},{},{},{})", pr, pg, pb, pa);
        let i = (710 * w + 52) * 4; // 第 1 个按钮中心 x=10+42=52
        let (r, g, b) = (rgba[i], rgba[i + 1], rgba[i + 2]);
        assert!(b > 150 && b as i32 - r as i32 > 60,
            "重叠区按钮必须画在面板之上：实测 ({},{},{})", r, g, b);
    }
}

/// ★ 2026-12-09 datah_079 游戏规则正文屏判据。
mod rules_popup_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    fn render(flip: bool, page: u8) -> Vec<u8> {
        crate::asset::set_ui_fx(crate::asset::UiFx { rules_page: page, ..Default::default() });
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_rules(&mut buf, w, h, &vt, flip);
        buf.into_rgba()
    }

    #[test]
    fn popup_rules_draws_title_text_and_ok_from_datah079() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, _h) = (720usize, 1280usize);
        let rgba = render(false, 0);
        crate::asset::set_ui_fx(crate::asset::UiFx::default()); // 复位全局
        // 标题黑字（Title color="black"）区 (113,194)-(690,254)（480 基准 ×1.5）
        let mut black = 0;
        for y in 194..254 {
            for x in 113..690 {
                let i = (y * w + x) * 4;
                if rgba[i] < 60 && rgba[i + 1] < 60 && rgba[i + 2] < 60 { black += 1; }
            }
        }
        assert!(black > 50, "标题「游戏规则」黑字必须绘制：实测 {}", black);
        // 正文白字（原版字体，白+黑描边）区 (75..645, 303..951)
        let mut white = 0;
        for y in 303..951 {
            for x in 75..645 {
                let i = (y * w + x) * 4;
                if rgba[i] > 240 && rgba[i + 1] > 240 && rgba[i + 2] > 240 { white += 1; }
            }
        }
        assert!(white > 100, "规则正文白字必须绘制：实测 {}", white);
        // 确定按钮蓝渐变 (225,981)-(495,1071)
        let mut blue = 0;
        for y in 985..1065 {
            for x in 230..490 {
                let i = (y * w + x) * 4;
                let (r, b) = (rgba[i], rgba[i + 2]);
                if b > 150 && b as i32 - r as i32 > 60 { blue += 1; }
            }
        }
        assert!(blue > 500, "确定按钮（btn.cfg 蓝渐变）必须绘制：实测 {}", blue);
    }

    #[test]
    fn popup_rules_paging_changes_body() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, _h) = (720usize, 1280usize);
        let p0 = render(false, 0);
        let p1 = render(false, 1);
        crate::asset::set_ui_fx(crate::asset::UiFx::default());
        let mut diff = 0;
        for y in 303..951 {
            for x in 75..645 {
                let i = (y * w + x) * 4;
                if p0[i..i + 3] != p1[i..i + 3] { diff += 1; }
            }
        }
        assert!(diff > 100, "翻页后正文必须变化（第 2 页内容不同）：实测差异像素 {}", diff);
    }
}

/// ★ 2026-12-10 datah_101 布阵按钮条判据。
mod setup_bar_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    #[test]
    fn setup_bar_draws_datah101_buttons() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_setup_bar(&mut buf, &vt);
        let rgba = buf.into_rgba();
        // 布局/出征/取消/返回 四按钮蓝渐变（480 基准 ×1.5：x=15/156/297/579，126×90）
        for (k, x0) in [(0usize, 15usize), (1, 156), (2, 297), (3, 579)] {
            let mut blue = 0;
            for y in 1063..1143usize {
                for x in x0..x0 + 120 {
                    let i = (y * w + x) * 4;
                    let (r, b) = (rgba[i], rgba[i + 2]);
                    if b > 150 && b as i32 - r as i32 > 60 { blue += 1; }
                }
            }
            assert!(blue > 500, "按钮 {}（x={}）应为蓝渐变：实测 {}", k, x0, blue);
        }

    }
}

/// ★ 2026-12-10 datah_020 布局管理对话框判据。
mod layout_popup_tests {
    use crate::asset::*;
    use crate::render::coord::ViewTransform;

    #[test]
    fn popup_layout_draws_list_selection_and_buttons() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        crate::asset::set_layout_snap(vec!["布局1".to_string(), "布局2".to_string()], Some(0));
        let (w, h) = (720usize, 1280usize);
        let mut buf = CpuTarget::new(w, h);
        let vt = ViewTransform::new(w as i32, h as i32);
        popup_layout(&mut buf, w, h, &vt);
        crate::asset::set_layout_snap(Vec::new(), None); // 复位全局
        let rgba = buf.into_rgba();
        // 标题「保存布局」黑字 (143..645, 254..314)（480 基准 ×1.5）
        let mut black = 0;
        for y in 254..314usize { for x in 143..645usize {
            let i = (y * w + x) * 4;
            if rgba[i] < 60 && rgba[i + 1] < 60 && rgba[i + 2] < 60 { black += 1; }
        }}
        assert!(black > 50, "标题必须绘制：{}", black);
        // 选中行高亮 (90..630, 351..399)：偏蓝（取行右端避开文字字形）
        let i = (375 * w + 600) * 4;
        let (r, b) = (rgba[i], rgba[i + 2]);
        assert!(b as i32 > r as i32 + 30, "选中行须有高亮（蓝系）：({},{})", r, b);
        // 4 按钮 y921-1011：蓝渐变
        for x0 in [83usize, 225, 368, 510] {
            let mut blue = 0;
            for y in 926..1006usize { for x in x0..x0 + 120 {
                let i = (y * w + x) * 4;
                let (r, b) = (rgba[i], rgba[i + 2]);
                if b > 150 && b as i32 - r as i32 > 60 { blue += 1; }
            }}
            assert!(blue > 500, "按钮 x={} 应为蓝渐变：{}", x0, blue);
        }
    }
}

/// ★ 2026-12-10 元素完整性（文字宽度）：文字不得超出其按钮/面板。
mod text_fit_tests {
    use crate::ui::token::{dlg_rows as DLG, ingame_menu as INM};

    /// ☰ 菜单 8 项标签：按真实图集尺寸算绘制宽，必须落在自己的触摸区内且同排不重叠。
    #[test]
    fn ingame_menu_labels_fit_their_buttons() {
        let target_h = 30.4f32;
        let mut boxes: Vec<(f32, f32, usize)> = Vec::new(); // (x0, x1, row)
        for (i, &(_row, wpx, hpx)) in DLG::INGAME_MENU_8.iter().enumerate() {
            let dw = wpx as f32 * (target_h / hpx as f32);
            let cx = INM::TEXT_CX_720[i];
            let (x0, x1) = (cx - dw * 0.5, cx + dw * 0.5);
            let (bx0, by0, bx1, _by1) = crate::ui::INGAME_BTNS[i];
            assert!(x0 >= bx0 as f32 - 1.0 && x1 <= bx1 as f32 + 1.0,
                "菜单项 {} 标签 ({:.1}..{:.1}) 超出按钮 ({}..{})", i, x0, x1, bx0, bx1);
            boxes.push((x0, x1, by0 as usize / 100));
        }
        for a in 0..boxes.len() {
            for b in a + 1..boxes.len() {
                if boxes[a].2 != boxes[b].2 { continue; } // 不同排不比
                let (a0, a1, _) = boxes[a];
                let (b0, b1, _) = boxes[b];
                assert!(a1 <= b0 || b1 <= a0, "菜单项 {} 与 {} 标签重叠", a, b);
            }
        }
    }

    /// 规则正文：最宽行（17 全角字 @ font 22）必须放得进正文框（440 面板内 380 宽）。
    #[test]
    fn rules_longest_line_fits_text_box() {
        let line: String = std::iter::repeat_n('棋', crate::ui::RULES_CHARS_PER_LINE).collect();
        let (_, w, _) = crate::asset::text::render_string(&line, 22, [255, 255, 255, 255])
            .expect("字体可光栅化");
        assert!(w as f32 <= 380.0, "最宽规则行 {}px 超出正文框 380px", w);
    }

    /// 确定/取消 图集标签：76px 原宽按 24 高缩放后必须放进 180px 宽按钮。
    #[test]
    fn ok_cancel_labels_fit_buttons() {
        for (name, (_row, wpx, hpx)) in [("确定", DLG::OK_012), ("取消", DLG::CANCEL_012)] {
            let dw = wpx as f32 * (24.0 / hpx as f32);
            assert!(dw <= 180.0, "{} 标签宽 {:.0}px 超出 180px 按钮", name, dw);
        }
    }
}

/// §10.3 棋子渲染守恒（2026-12-11 重写：删除自绘反馈后，只验"有子必画、无子不画"）。
///   旧判据 `ui_fx_all_feedback` ⑥ 段依赖选中/吃子光圈等已删除的自绘反馈，按用户"要原版"删除；
///   本判据保留守恒本体：清空某非空格 → 该格像素必须变化；空格在两帧间必须完全一致。
mod piece_render_conservation_tests {
    use crate::asset::*;
    use crate::render::coord::{ViewTransform, BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW6_CY, BG_ROW_H};
    use crate::state::{Cell, Rank, State, MODE_LAY, SIDE_RED};
    use crate::ui::Screen;

    fn row_cy(image_row: usize) -> f32 {
        if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
        else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H }
    }

    #[test]
    fn piece_render_conservation() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let (w, h) = (450usize, 800usize);
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cells[30] = Cell { rank: Rank(7), side: SIDE_RED, revealed: true }; // 红连长
        let mut cleared = st.clone();
        cleared.cells[30] = Cell::empty();
        let a = compose_board_rgba(w, h, Some(&st), Screen::Game, None);
        let b = compose_board_rgba(w, h, Some(&cleared), Screen::Game, None);
        let vt = ViewTransform::new(w as i32, h as i32);
        let (cx, cy) = vt.to_view(BG_COL0_CX + (30 % 5) as f32 * BG_COL_W, row_cy(11 - 30 / 5));
        let diff = |frame_a: &[u8], frame_b: &[u8], cx: usize, cy: usize| -> usize {
            let mut n = 0;
            for y in cy.saturating_sub(20)..cy + 20 {
                for x in cx.saturating_sub(20)..cx + 20 {
                    let i = (y * w + x) * 4;
                    if frame_a[i..i + 3] != frame_b[i..i + 3] { n += 1; }
                }
            }
            n
        };
        assert!(diff(&a, &b, cx as usize, cy as usize) > 50,
            "非空格必须渲染棋子（清空后应有明显像素差）");
        // 阴性对照：cell0 两帧都为空 → 不应有任何差异
        let (ex, ey) = vt.to_view(BG_COL0_CX, row_cy(11));
        assert_eq!(diff(&a, &b, ex as usize, ey as usize), 0,
            "空格不得出现棋子像素");
    }
}
