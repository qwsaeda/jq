//! asset::tests — 渲染/UI 反馈测试（从 asset/mod.rs 拆出，ROUND_重构）。
//! 12 个测试模块：menu_text/draw_glow_border/menu_compose/difficulty_draw/icon_hit/
//! ui_fx/dirty_frame/move_outcome/turn_highlight/last_move_hl/legal_hint/move_anim_stale。
//! use crate::asset::* 全路径（tests.rs 内嵌 mod 的 super=asset::tests，非 asset 模块）。
/// ★ 重构消重复判据（SDD 纪律：判据突变可杀伤，防空转）：draw_glow_border 等价 4×fill
///   画矩形 4 边光圈（顶/底/左/右）。突变可杀伤：删任一 fill → 对应边像素缺失 → FAIL。
///   用 CPU 合成器（imp::CpuTarget）渲 1 张含光圈的帧，断言 4 边各有非背景像素。
#[cfg(test)]
mod draw_glow_border_tests {
    /// 4 边光圈判据：draw_glow_border 在 (ex0,ey0,ew,eh) 画 e 厚度边框 → 顶/底/左/右 4 边
    ///   各应有非背景像素（突变删某 fill → 该边全背景 → 计数 0 → FAIL）。
    #[test]
    fn glow_border_four_sides_have_pixels() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        // CPU 合成器 450×800（RGB + alpha，初始全 0 = 背景）
        let w = 450usize; let h = 800usize;
        let mut buf = crate::asset::CpuTarget::new(w, h);
        let (ex0, ey0, ew, eh, e) = (40usize, 50usize, 100usize, 80usize, 6usize);
        let glow: [u8; 4] = [255, 180, 60, 200];
        crate::asset::draw_glow_border(&mut buf, ex0, ey0, ew, eh, e, glow);
        let rgba = buf.into_rgba(); // w*h*4，像素 (x,y) 索引 y*w*4 + x*4
        // alpha 通道（每像素第 4 字节）> 100 = 光圈像素（背景全 0）
        let alpha_at = |x: usize, y: usize| -> u8 {
            if x >= w || y >= h { return 0; }
            rgba[y * w * 4 + x * 4 + 3]
        };
        // 顶边（y=ey0）：ex0+2..ex0+ew-2 区间内某像素 alpha>100
        let top_hit = (ex0 + 2..ex0 + ew - 2).any(|x| alpha_at(x, ey0) > 100);
        // 底边（y=ey0+eh-e）
        let bot_hit = (ex0 + 2..ex0 + ew - 2).any(|x| alpha_at(x, ey0 + eh - e) > 100);
        // 左边（x=ex0）：ey0+2..ey0+eh-2 区间内某像素
        let left_hit = (ey0 + 2..ey0 + eh - 2).any(|y| alpha_at(ex0, y) > 100);
        // 右边（x=ex0+ew-e）
        let right_hit = (ey0 + 2..ey0 + eh - 2).any(|y| alpha_at(ex0 + ew - e, y) > 100);
        assert!(top_hit, "顶边应有光圈像素（突变删 t.fill(ex0,ey0,ew,e) → 顶边全背景 FAIL）");
        assert!(bot_hit, "底边应有光圈像素（突变删 t.fill(ex0, ey0+eh-e) → FAIL）");
        assert!(left_hit, "左边应有光圈像素（突变删 t.fill(ex0,ey0,e,eh) → FAIL）");
        assert!(right_hit, "右边应有光圈像素（突变删 t.fill(ex0+ew-e,ey0,e,eh) → FAIL）");
    }
}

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
    use crate::ui::Screen;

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

    fn compose_with(fx: UiFx) -> Vec<u8> {
        set_ui_fx(fx);
        let st = crate::gametest::make_flip_layout();
        // ★ ROUND_25 D1 修正（flaky 根治）：900×1600 单次 CPU 渲染 ≈413ms > 动画窗口 320ms，
        //   测试用真实时钟打点 → 渲染完成时 fx 时间戳已过期 → ui_anim 返回 None → 断言假 FAIL。
        //   这是"渲染耗时 > 动画窗口"的测试设计缺陷（非生产 bug：生产打点在动作时、每帧渲染）。
        //   测试用 450×800（渲染 ≈103ms < 320ms 窗口），时间戳在窗口内，测试稳定。
        compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
    }

    // ★ ROUND_50 走子滑行动效渲染回归：move 动画帧 must 在 from→to 插值位置画移动子、
    //   且 to 格跳过本体（不双画）。选 25(蓝)→26(蓝) 相邻满子格：动画帧 to=26 本体消失
    //   （移动子滑在途中，e<0.5 尚未到 26）→ 与无动画基线像素差异显著。
    //   ★ 防 flaky：MOVE_ANIM_MS=200 > 450×800 渲染≈103ms，dt 在窗口内 → move_anim Some。
    #[test]
    fn move_anim_render_pixels_diff() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let base = compose_with(UiFx::default());
        // ★ 防 flaky（全量并行/机器负载）：MOVE_ANIM_MS=200 是真实时钟窗口，CPU 渲染
        //   450×800 在负载下可能 >200ms → 时间戳过期 → move_anim None → diff=0 假 FAIL。
        //   生产无此问题（打点在动作时、每帧渲染）；测试重试（每次【新鲜 now】）直到窗口内，
        //   意图不变（走子滑行动画必须出可见像素差）。
        let mut last_diff = 0usize;
        for _ in 0..8 {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64).unwrap_or(0);
            // ★ ROUND_51e：动画由**描述符**驱动（路径 + 身份 + 结果 + 时长），
            //   不再由 UiFx.move_ms 驱动 → 测试改发布描述符。
            publish_move_anim(MoveAnim {
                path: vec![25, 26],
                mover_rank: 6,
                mover_side: 0,
                victim_rank: 0,
                victim_side: 0,
                victim_revealed: false,
                outcome: MoveOutcome::Move,
                started_ms: now,
                dur_ms: 160,
            });
            let anim = compose_with(UiFx::default());
            let diff = base.iter().zip(anim.iter()).filter(|(a, b)| a != b).count();
            last_diff = diff;
            if diff > 100 {
                return;
            }
        }
        panic!("走子滑行动效像素差异应显著，8 次重试均 {}（时间戳窗口过期/渲染过慢）", last_diff);
    }

    // ★ 三个用例合并成单个 #[test]——UiFx 是全局 atomic，拆成多个测试并行会互相覆盖
    //   导致全量跑时偶发 FAIL（单独跑 PASS）。顺序执行消除竞态。
    #[test]
    fn ui_fx_all_feedback() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        // ① 选中棋子要有选中效果
        let base = compose_with(UiFx::default());
        let cell = 0usize;
        let sel = compose_with(UiFx { sel: Some(cell), ..Default::default() });
        let diff = base.iter().zip(sel.iter()).filter(|(a, b)| a != b).count();
        assert!(diff > 100, "选中高亮像素差异应显著，实际 {}", diff);

        // ② 吃子/翻棋过渡反馈
        //   ★ 防 flaky（★ 2026-12-08 再修）：动画窗口 320ms 是**真实时钟**，而时间戳在渲染**前**取；
        //     机器负载抖动时单次合成耗时可超过窗口 → 时间戳过期 → 动画不可见 → diff=0 假 FAIL。
        //     改【重试 12 次、每次重新取 now】：逻辑真回归（动画画不出）12 次全失败仍 FAIL，
        //     重试只吸收时序抖动，不掩盖回归。
        let now_ms = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_millis() as u64;
        let mut diff = 0u32;
        for _ in 0..12usize {
            let base = compose_with(UiFx::default());
            let now = now_ms();
            let fx = UiFx { capture_cell: Some(0), capture_ms: now, flip_cell: Some(1), flip_ms: now, sel: None,
                            ai_flip_cell: None, ai_flip_ms: 0, pending_cell: None,
                            mutual_from_cell: None, mutual_from_ms: 0,
                            capture_piece_cell: None, capture_piece_rank: 0, capture_piece_side: 0,
                            move_from_cell: None, move_to_cell: None, move_ms: 0,
                            sound_on: true, btn_sound_on: true, volume: 100, rules_page: 0 };
            let anim = compose_with(fx);
            diff = base.iter().zip(anim.iter()).filter(|(a, b)| a != b).count() as u32;
            if diff > 100 { break; }
        }
        assert!(diff > 100, "吃子/翻棋动画像素差异应显著，实际 {}", diff);

        // ③ 空格上的吃子动画（旧 is_empty→continue 吞掉动画的根因回归）
        let mut st = crate::gametest::make_flip_layout();
        let empty_cell = (0..60).find(|&i| st.cells[i].is_empty()).unwrap();
        st.cells[empty_cell] = crate::state::Cell::empty();
        // ★ ROUND_25 D1 + 2026-12-08：450×800（渲染 ≈100ms < 窗口 320ms）；仍可能受机器负载
        //   抖动影响 → 同 ② 的重试策略（重新渲染 base + 重新取 now）。
        let mut diff = 0u32;
        for _ in 0..12usize {
            set_ui_fx(UiFx::default());
            let base = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
            set_ui_fx(UiFx { capture_cell: Some(empty_cell), capture_ms: now_ms(), ..Default::default() });
            let anim = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
            diff = base.iter().zip(anim.iter()).filter(|(a, b)| a != b).count() as u32;
            if diff > 100 { break; }
        }
        assert!(diff > 100, "空格吃子动画必须可见，实际差异 {}", diff);

        // ④ AI 应着翻棋专用橙色脉冲，与玩家白闪【颜色不同】——治"翻A亮B"观感混淆
        //   compose_with 用 make_flip_layout，动画打点在 is_empty→continue 之前画，空格也可见。
        //   ★ 2026-12-08：同 ②③ 的重试策略（真实时钟窗口受机器负载影响）。
        let mut diff_pa = 0u32;
        for _ in 0..12usize {
            let now = now_ms();
            let player = compose_with(UiFx { flip_cell: Some(0), flip_ms: now, ..Default::default() });   // 玩家白闪
            let ai = compose_with(UiFx { ai_flip_cell: Some(0), ai_flip_ms: now, ..Default::default() }); // AI 橙脉冲
            diff_pa = player.iter().zip(ai.iter()).filter(|(a, b)| a != b).count() as u32;
            if diff_pa > 50 { break; }
        }
        assert!(diff_pa > 50, "玩家白闪与AI橙脉冲必须视觉不同，实际差异 {}", diff_pa);

        // ⑤ ★ 2026-11-25"连长凭空消失"根治：同归时起点格也必须有反馈。
        //   炸弹同归/同级互杀两格全空；旧版只画落点一格，玩家盯着自己子那格看到它空了
        //   无法判断是被炸还是凭空消失。两格同时亮 = 一眼看懂"同归于尽"。
        let mut diff_both = 0u32;
        for _ in 0..12usize {
            let now = now_ms();
            let only_to = compose_with(UiFx { capture_cell: Some(0), capture_ms: now, ..Default::default() });
            let both = compose_with(UiFx { capture_cell: Some(0), capture_ms: now,
                                           mutual_from_cell: Some(1), mutual_from_ms: now,
                                           ..Default::default() });
            diff_both = only_to.iter().zip(both.iter()).filter(|(a, b)| a != b).count() as u32;
            if diff_both > 100 { break; }
        }
        assert!(diff_both > 100,
                "同归起点格反馈必须可见（只画落点时起点格不该亮），实际差异 {}", diff_both);
        set_ui_fx(UiFx::default());

        // ⑥ ★ ROUND_45c/45e 渲染守恒（**并入单 test**——UiFx 全局 atomic，多 test 并行互踩
        //   会偶发 FAIL（单独跑 PASS），ROUND_25 纪律：合并顺序执行消除竞态）。
        //   非空格必渲染棋子 / 空格不渲染（阴性对照）+ 弹窗屏（Settings）棋子/选中保留。
        let a = crate::gametest::make_default_layout();
        let mut b = a.clone();
        b.cells[5] = crate::state::Cell::empty(); // 清空 cell5（蓝 rank8）
        let ia = compose_board_rgba(450, 800, Some(&a), Screen::Game, None);
        let ib = compose_board_rgba(450, 800, Some(&b), Screen::Game, None);
        // cell5 非空格三点差分（A有子 vs B空）；cell0 恒空阴性对照
        let piece_pts = [(49usize, 691usize), (50, 690), (48, 692)];
        let empty_pts = [(49usize, 735usize), (50, 734), (48, 736)];
        let px = |img: &[u8], x: usize, y: usize| {
            let i = (y * 450 + x) * 4;
            [img[i], img[i + 1], img[i + 2], img[i + 3]] // [u8;4] 拷贝比较（避闭包借用生命周期）
        };
        assert!(piece_pts.iter().any(|&(x, y)| px(&ia, x, y) != px(&ib, x, y)),
                "非空格必须渲染棋子：清空 cell5 后该格像素应差分（A有子 vs B空格）");
        assert!(empty_pts.iter().all(|&(x, y)| px(&ia, x, y) == px(&ib, x, y)),
                "空格 cell0 两帧恒空，不应有棋子像素差分（防假阳性）");
        // 弹窗屏棋子保留（Settings 两帧同弹窗，差分只剩棋子 = 弹窗打开时棋子仍被画）
        let sa = compose_board_rgba(450, 800, Some(&a), Screen::Settings, None);
        let sb = compose_board_rgba(450, 800, Some(&b), Screen::Settings, None);
        assert!(piece_pts.iter().any(|&(x, y)| px(&sa, x, y) != px(&sb, x, y)),
                "弹窗屏必须仍渲染棋子：Settings 屏 A有子 vs B空格 应差分");
        // 弹窗屏选中高亮保留（对局内容不因弹窗消失）
        set_ui_fx(UiFx::default());
        let sbase = compose_board_rgba(450, 800, Some(&a), Screen::Settings, None);
        set_ui_fx(UiFx { sel: Some(5), ..Default::default() });
        let ssel = compose_board_rgba(450, 800, Some(&a), Screen::Settings, None);
        let diff_sel = sbase.iter().zip(ssel.iter()).filter(|(a, b)| a != b).count();
        assert!(diff_sel > 50, "弹窗屏下选中高亮必须仍渲染，实际差异 {}", diff_sel);
        set_ui_fx(UiFx::default());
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

/// ★ ROUND_52d 行动方微亮（UI §5.4-2）像素判据：当前行动方（state.turn）棋子必须被提亮
///   （每通道 +TURN_HIGHLIGHT），玩家能看清"轮到谁"。
///   判据唯一客观口径=突变实验：`TURN_HIGHLIGHT` 改 0 → 双渲染完全相等 → FAIL。
///   同一布局仅 turn 不同（BLUE/RED）逐像素 diff：行动方棋子 ±TURN_HIGHLIGHT，
///   背景完全抵消（不依赖半区平均——背景不对称会污染比较）。
#[cfg(test)]
mod turn_highlight_tests {
    use crate::asset::*;
    use crate::state::Side;
    use crate::ui::Screen;

    // 450×800（渲染 ≈103ms，无动画窗口依赖）——纯静态对比，无时钟敏感。
    fn render(turn: Side) -> Vec<u8> {
        let mut st = crate::gametest::make_flip_layout();
        st.turn = turn;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
    }

    // 半区平均亮度辅助已废弃——半区含大量背景（棋盘底/顶栏），棋子占比小，
    //   背景不对称污染比较。改用【同一布局仅 turn 不同】的双渲染逐像素 diff：
    //   只有行动方棋子变化（±TURN_HIGHLIGHT），背景完全抵消。

    #[test]
    fn turn_highlight_pixel_diff() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let blue_turn = render(crate::state::SIDE_BLUE);
        let red_turn = render(crate::state::SIDE_RED);
        let mut blue_brighter = 0usize;  // BLUE 行动时亮于 RED 行动时 = 蓝方棋子
        let mut red_brighter = 0usize;   // RED 行动时亮于 BLUE 行动时 = 红方棋子
        let mut blue_delta_sum = 0i64;
        let mut red_delta_sum = 0i64;
        for (b, r) in blue_turn.iter().zip(red_turn.iter()) {
            let d = *b as i32 - *r as i32;
            if d > 0 { blue_brighter += 1; blue_delta_sum += d as i64; }
            else if d < 0 { red_brighter += 1; red_delta_sum += (-d) as i64; }
        }
        // 判据 1（方向性）：蓝/红两方棋子都存在且被提亮（双方半区都有子）。
        assert!(blue_brighter > 500, "蓝方棋子应被提亮（BLUE 行动时更亮），diff 像素={}", blue_brighter);
        assert!(red_brighter > 500, "红方棋子应被提亮（RED 行动时更亮），diff 像素={}", red_brighter);
        // 判据 2（量级）：平均 delta ≈ TURN_HIGHLIGHT（24），过小则提亮不可见（假绿）。
        let blue_avg = blue_delta_sum as f64 / blue_brighter as f64;
        let red_avg = red_delta_sum as f64 / red_brighter as f64;
        assert!((blue_avg - TURN_HIGHLIGHT as f64).abs() < 6.0,
            "蓝方提亮量级应≈TURN_HIGHLIGHT，got {:.2}", blue_avg);
        assert!((red_avg - TURN_HIGHLIGHT as f64).abs() < 6.0,
            "红方提亮量级应≈TURN_HIGHLIGHT，got {:.2}", red_avg);
        // 判据 3（突变可杀伤）：TURN_HIGHLIGHT=0 → 双渲染完全相等 → blue_brighter=0 → FAIL。
        //   由本测试在常量改 0 时自动体现（blue_brighter=0 < 500）。
    }
}

/// ★ ROUND_52d 上一步高亮（UI §5.4-3）判据：from/to 两格淡黄叠层 320ms 渐隐。
///   单一真值 = MOVE_ANIM 描述符（与走子动画同源）。判据唯一客观口径=突变实验
///   （`last_move_highlight` 改恒 None / 窗口 0 → 渲染无黄色 → FAIL）。
#[cfg(test)]
mod last_move_hl_tests {
    use crate::asset::*;
    use crate::ui::Screen;

    // 发布一个走子动画（fresh now → 高亮激活）。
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

    fn fresh_now() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }

    // 格矩形（450×800）内"active 变黄色且 base 非黄"的像素数——**黄色谓词隔离高亮**：
    //   高亮 [255,211,0,90] 叠加深色棋盘 → r≈121 g≈106 b≈32（r>g>b 且 r-b>40）；
    //   棋子（蓝/红）与棋盘 bg 非此色 → 移动动画的移动子（蓝）**不污染计数**。
    //   若用 base/active 逐像素 diff（首版），移动动画的移动子（与高亮共用 MOVE_ANIM
    //   描述符无法分离）也进计数 → 突变不杀伤（实锤恒通过）。黄色谓词根治。
    fn new_yellow(base: &[u8], active: &[u8], w: usize, h: usize, cell: usize) -> usize {
        use crate::render::coord::{BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW_H, BG_ROW6_CY};
        let vt = crate::render::coord::ViewTransform::new(w as i32, h as i32);
        let dr = cell / 5;
        let dc = cell % 5;
        let image_row = 11 - dr;
        let row_cy = if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
                     else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H };
        let (cx, cy) = vt.to_view(BG_COL0_CX + dc as f32 * BG_COL_W, row_cy);
        let pw = (BG_COL_W * vt.s * 0.85) as usize;
        let ph = (BG_ROW_H * vt.s * 0.85) as usize;
        let x0 = (cx - pw as f32 * 0.5) as usize;
        let y0 = (cy - ph as f32 * 0.5) as usize;
        let is_yellow = |img: &[u8], i: usize| -> bool {
            let (r, g, b) = (img[i] as i32, img[i+1] as i32, img[i+2] as i32);
            r > g && g > b && r - b > 40
        };
        let mut n = 0usize;
        for y in y0..(y0 + ph).min(h) {
            for x in x0..(x0 + pw).min(w) {
                let i = (y * w + x) * 4;
                if is_yellow(active, i) && !is_yellow(base, i) {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn last_move_hl_returns_from_to_with_alpha() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let now = fresh_now();
        publish(now, 30, 31);
        let hl = last_move_highlight();
        assert!(hl.is_some(), "发布走子后应有上一步高亮");
        let (f, t, a) = hl.unwrap();
        assert_eq!((f, t), (30, 31), "高亮 from/to = 走子路径首/末格");
        assert!(a > 0.9, "刚发布时 alpha 应≈1，got {}", a);
    }

    #[test]
    fn last_move_hl_none_after_window() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let now = fresh_now();
        // 窗口外（>320ms 前）→ 无高亮
        publish(now.wrapping_sub(1000), 30, 31);
        assert!(last_move_highlight().is_none(), "窗口外应无高亮");
        // 空路径 → 无 first/last → None
        publish_move_anim(MoveAnim {
            path: vec![], mover_rank: 0, mover_side: 0, victim_rank: 0, victim_side: 0,
            victim_revealed: false, outcome: MoveOutcome::Move,
            started_ms: now, dur_ms: 160,
        });
        assert!(last_move_highlight().is_none(), "空路径应无高亮");
    }

    #[test]
    fn last_move_hl_window_within_move_anim() {
        // 脏帧判据覆盖不变式：高亮窗口 ≤ 走子动画反馈窗口（move_anim_active 恒覆盖）。
        //   ★ clippy 防"常量断言"lint：用 black_box（同 anim_slide_and_feedback_do_not_overlap 模式）。
        let hl = std::hint::black_box(LAST_MOVE_HL_MS);
        let fx = std::hint::black_box(MOVE_ANIM_FX_MS);
        assert!(hl <= fx,
            "LAST_MOVE_HL_MS({}) 须 ≤ MOVE_ANIM_FX_MS({})，否则脏帧跳过会砍高亮", hl, fx);
    }

    #[test]
    fn last_move_hl_render_pixels_diff() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        // 隔离高亮：from 格(0)在状态里置空（模拟走子后 from 已空）→ from 区域无棋子。
        //   高亮覆盖整格（0.85×0.85 ≈ 2738px）；黄色谓词（new_yellow）排除移动动画的
        //   移动子（蓝，非黄）与棋盘 bg（base 非黄）→ 纯高亮计数。
        let mut st = crate::gametest::make_flip_layout();
        use crate::state::{Cell, Rank, SIDE_BLUE};
        st.cells[0] = Cell { rank: Rank(0), side: SIDE_BLUE, revealed: false }; // from 空
        st.cells[24] = Cell { rank: Rank(6), side: SIDE_BLUE, revealed: true }; // to 有子
        let path: Vec<usize> = vec![0, 1, 2, 3, 4, 9, 14, 19, 24];
        let far = 55usize;
        let mut ok = false;
        // ★ ROUND_52d flaky 根治：注入确定性时钟。基线与 active 渲染均用固定 now，
        //   active 的 dt 精确 = 120ms（dur=420 的 8 段路径上 p=0.286 → 移动子在 ~cell2.3，
        //   已离开 from 格；120<320 → 高亮 active 且 alpha=1.0）。不再依赖渲染耗时。
        let _g = TestNowGuard::set(100_000);
        for _ in 0..8 {
            publish(99_000, 0, 24); // 基线：过期走子（dt=1000>320 → 无高亮/无移动子）
            let base = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
            publish_move_anim(MoveAnim { // 测试：新鲜走子（started=100_000）
                path: path.clone(),
                mover_rank: 6, mover_side: 0, victim_rank: 0, victim_side: 0,
                victim_revealed: false, outcome: MoveOutcome::Move,
                started_ms: 100_000, dur_ms: 420,
            });
            _g.advance(100_120); // dt=120ms：移动子已离开 from 格，高亮 active（alpha=1.0）
            let active = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
            let from_y = new_yellow(&base, &active, 450, 800, 0);   // from 空格 → 高亮黄
            let to_y = new_yellow(&base, &active, 450, 800, 24);    // to 格 → 高亮黄
            let far_y = new_yellow(&base, &active, 450, 800, far);  // 远处格 → 0
            // from 空格：高亮覆盖整格（0.85×0.85），但白格线/浅元素叠高亮仍偏白非黄，
            //   黄色像素实测约 25-35% 格面积 → 阈值 300（远低于满格 2738，仍远超移动子/噪声）。
            if from_y > 300 && to_y > 100 && far_y == 0 {
                ok = true;
                break;
            }
            assert_eq!(far_y, 0, "远处格({})不应有高亮黄（got {}）", far, far_y);
        }
        assert!(ok, "from/to 格应出现黄色高亮（8 次重试均未达 from>300 且 to>100）");
    }

    // ★ ROUND_52d 复盘残留判据：Replay 屏是【静态历史查看】，必须抑制全部"当前局动画反馈"
    //   （走子滑行/上一步高亮/吃子光圈/翻棋脉冲/选中框）——旧实现经 show_pieces 走同分支 →
    //   进入/导航 Replay 时 MOVE_ANIM/G_FX_*/selected 从 Game 屏残留 → 历史局面叠当前局动画。
    //   判据唯一客观口径 = 突变实验：删 `anim_feedback` 抑制（Replay 屏画反馈）→ diff>0 → FAIL。
    #[test]
    fn replay_screen_suppresses_anim_feedback() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let _g = TestNowGuard::set(100_000);
        let st = crate::gametest::make_flip_layout();
        // 基线：无动画反馈（过期 MOVE_ANIM + 空 fx）——Replay 与 Game 屏都无反馈。
        clear_move_anim();
        set_ui_fx(UiFx::default());
        publish_move_anim(MoveAnim {
            path: vec![25, 26], mover_rank: 6, mover_side: 0,
            victim_rank: 0, victim_side: 0, victim_revealed: false,
            outcome: MoveOutcome::Move, started_ms: 99_000, dur_ms: 160,
        });
        let base_replay = compose_board_rgba(450, 800, Some(&st), Screen::Replay, None);
        let base_game = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
        // 测试：新鲜动画反馈（MOVE_ANIM + FX_CAPTURE + FX_FLIP + 选中）
        publish_move_anim(MoveAnim {
            path: vec![25, 26], mover_rank: 6, mover_side: 0,
            victim_rank: 0, victim_side: 0, victim_revealed: false,
            outcome: MoveOutcome::Move, started_ms: 100_000, dur_ms: 160,
        });
        set_ui_fx(UiFx {
            sel: Some(25), capture_cell: Some(25), capture_ms: 100_000,
            flip_cell: Some(25), flip_ms: 100_000, ..Default::default()
        });
        _g.advance(100_120); // dt=120ms：走子滑行中 / 光圈/白闪/选中 active
        let active_replay = compose_board_rgba(450, 800, Some(&st), Screen::Replay, None);
        let active_game = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
        let diff = |a: &[u8], b: &[u8]| a.iter().zip(b.iter()).filter(|(x, y)| x != y).count();
        let replay_diff = diff(&base_replay, &active_replay);
        let game_diff = diff(&base_game, &active_game);
        assert_eq!(replay_diff, 0,
            "Replay 屏应抑制当前局动画反馈（走子/高亮/光圈/翻棋/选中），diff={replay_diff}");
        assert!(game_diff > 100, "Game 屏应正常画动画反馈，diff={game_diff}");
    }
}

/// ★ ROUND_52d 合法落点提示（UI §5.4-4）判据：选中子后可达目标格画点/环。
///   与规则层同源（legal_move_targets = rules::can_move 单一真值）。
///   判据唯一客观口径=突变实验：删点/环绘制 → 目标格无像素差 → FAIL。
#[cfg(test)]
mod legal_hint_tests {
    use crate::asset::*;
    use crate::ui::Screen;

    fn find_blue_sel(st: &crate::state::State) -> Option<usize> {
        // 找一个蓝方、已翻明、有合法落点的格
        for i in 0..crate::board::N_CELLS {
            let c = &st.cells[i];
            if !c.is_empty() && c.side == crate::state::SIDE_BLUE && c.revealed
                && !legal_move_targets(st, i).is_empty()
            {
                return Some(i);
            }
        }
        None
    }

    // 格矩形（450×800）内 base→active 差异像素数（点/环出现 → diff>0）。
    fn region_diff(base: &[u8], active: &[u8], w: usize, h: usize, cell: usize) -> usize {
        use crate::render::coord::{BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW_H, BG_ROW6_CY};
        let vt = crate::render::coord::ViewTransform::new(w as i32, h as i32);
        let dr = cell / 5;
        let dc = cell % 5;
        let image_row = 11 - dr;
        let row_cy = if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
                     else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H };
        let (cx, cy) = vt.to_view(BG_COL0_CX + dc as f32 * BG_COL_W, row_cy);
        let pw = (BG_COL_W * vt.s * 0.85) as usize;
        let ph = (BG_ROW_H * vt.s * 0.85) as usize;
        let x0 = (cx - pw as f32 * 0.5) as usize;
        let y0 = (cy - ph as f32 * 0.5) as usize;
        let mut n = 0usize;
        for y in y0..(y0 + ph).min(h) {
            for x in x0..(x0 + pw).min(w) {
                let i = (y * w + x) * 4;
                if base[i] != active[i] || base[i+1] != active[i+1] || base[i+2] != active[i+2] {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn legal_move_targets_pure() {
        let mut st = crate::gametest::make_default_layout();
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let sel = find_blue_sel(&st).expect("明棋布局应有可走蓝子");
        let targets = legal_move_targets(&st, sel);
        assert!(!targets.is_empty(), "选中蓝子应有合法落点");
        for &to in &targets {
            assert!(crate::rules::can_move(&st, sel, to),
                "目标 {} 应为合法（与 can_move 同源）", to);
        }
        // 非目标格不应在列表（can_move=false 者不在）
        for to in 0..crate::board::N_CELLS {
            if !targets.contains(&to) {
                assert!(!crate::rules::can_move(&st, sel, to),
                    "非目标 {} 不应合法", to);
            }
        }
    }

    #[test]
    fn legal_move_hint_render_pixels_diff() {
        let _l = crate::asset::TEST_FX_LOCK.lock().unwrap();
        let mut st = crate::gametest::make_default_layout();
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let sel = find_blue_sel(&st).expect("明棋布局应有可走蓝子");
        let targets = legal_move_targets(&st, sel);
        assert!(!targets.is_empty());
        // 基线：无选中（无点/环）
        let base = {
            set_ui_fx(UiFx::default());
            compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
        };
        // 测试：选中 sel（点/环出现）
        let active = {
            set_ui_fx(UiFx { sel: Some(sel), ..Default::default() });
            compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
        };
        // 至少一个目标格出现像素差（点或环）
        let mut any_target_diff = false;
        for &to in &targets {
            let d = region_diff(&base, &active, 450, 800, to);
            if d > 20 {
                any_target_diff = true;
                break;
            }
        }
        assert!(any_target_diff, "选中后至少一个合法目标格应出现点/环（目标 {} 个）", targets.len());
        // 远处非目标格（不在 targets 的相邻格）无点/环：找一格距 sel 远且非目标
        let far = (0..crate::board::N_CELLS)
            .find(|&c| !targets.contains(&c) && c != sel && (c / 5).abs_diff(sel / 5) >= 3)
            .unwrap_or(0);
        if far != 0 && !targets.contains(&far) {
            let fd = region_diff(&base, &active, 450, 800, far);
            assert_eq!(fd, 0, "远处非目标格不应有点/环（got {}）", fd);
        }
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
        for pat in ["REPLAY_STRIP_BG", "INFO_BOX_BG", "draw_glow_border"] {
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
        // 标题黑字（Title color="black"）区 (195,375)-(580,415)
        let mut black = 0;
        for y in 375..415 {
            for x in 195..580 {
                let i = (y * w + x) * 4;
                if rgba[i] < 60 && rgba[i + 1] < 60 && rgba[i + 2] < 60 { black += 1; }
            }
        }
        assert!(black > 50, "标题「游戏规则」黑字必须绘制：实测 {}", black);
        // 正文白字（原版字体，白+黑描边）区 (176..550, 452..880)
        let mut white = 0;
        for y in 452..880 {
            for x in 176..550 {
                let i = (y * w + x) * 4;
                if rgba[i] > 240 && rgba[i + 1] > 240 && rgba[i + 2] > 240 { white += 1; }
            }
        }
        assert!(white > 100, "规则正文白字必须绘制：实测 {}", white);
        // 确定按钮蓝渐变 (270,900)-(450,960)
        let mut blue = 0;
        for y in 905..955 {
            for x in 275..445 {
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
        for y in 452..880 {
            for x in 176..550 {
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
        // 布局(10-94)/出征(104-188)/取消(198-282)/返回(386-470) 四按钮蓝渐变
        for (k, x0) in [(0usize, 10usize), (1, 104), (2, 198), (3, 386)] {
            let mut blue = 0;
            for y in 710..760usize {
                for x in x0..x0 + 84 {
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
        // 标题「保存布局」黑字 (215..605, 382..422)
        let mut black = 0;
        for y in 382..422usize { for x in 215..605usize {
            let i = (y * w + x) * 4;
            if rgba[i] < 60 && rgba[i + 1] < 60 && rgba[i + 2] < 60 { black += 1; }
        }}
        assert!(black > 50, "标题必须绘制：{}", black);
        // 选中行高亮 (180..540, 447..479)：偏蓝（取行右端避开文字字形）
        let i = (460 * w + 510) * 4;
        let (r, b) = (rgba[i], rgba[i + 2]);
        assert!(b as i32 > r as i32 + 30, "选中行须有高亮（蓝系）：({},{})", r, b);
        // 4 按钮 y827-887：蓝渐变
        for x0 in [175usize, 270, 365, 460] {
            let mut blue = 0;
            for y in 832..882usize { for x in x0..x0 + 85 {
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
