//! asset::popups — 弹窗覆盖层绘制域（从 asset/mod.rs 拆出，ROUND_重构）。
//! 9 个屏态弹窗（GameSet/Settings/IngameMenu/NewGame/Difficulty/ExitConfirm/Game/
//! Replay/Stats），每屏独立函数，由 build_scene 按【原顺序】调用（保绘制顺序语义）。
use crate::asset::{DrawTarget, Tex, blit_9slice, base_rect, dlg_label, dlg_label_tex, draw_number, text_rows, popup_shell};
use crate::render::coord::ViewTransform;
use crate::ui;
use crate::evt::EventCounter;
pub(crate) fn popup_gameset<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = &crate::ui::SETTINGS_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            for (i, &(x0,y0,x1,y1)) in crate::ui::GAMESET_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                // ★ 原版皮肤：确定=蓝渐变 / 取消=灰 / 开关=btn_color2 绿块（替代自绘纯色）
                if i == 5 { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else if i == 4 { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else { t.blit(Tex::BtnColor2, 122,0,61,61, a,b,cw,ch, [255,255,255,255]); }
            }
            // 图集 220×414 = 9 行×46（烘焙真值）；行距走标准常量 46（不再按图集高度反推）
            let mut rows = vec![(0usize, 360.0f32, 433.0f32, 200.0f32, 46.0f32)]; // 标题
            for r in 0..4usize {
                let y = 490.0 + r as f32 * 75.0;
                rows.push((r + 1, 235.0, y + 23.0, 140.0, 46.0)); // 冒号标签（右缘对齐 290）
                rows.push((5, 450.0, y + 23.0, 100.0, 46.0));     // 开/关（开关中心 x=450）
            }
            text_rows(t, Tex::GameSetText, &rows, &vt, None);
            // ★ 用户 2026-11-24：确定/取消按钮文字改用【原版共用图集】（非自烘焙）
            //   新图集行 9=确定 / 10=取消（原版行 42/43，datah_012 Ok/Cancel）
            dlg_label(t, 9, 76, 37, 255.0, 816.0, 30.0, &vt);
            dlg_label(t, 10, 76, 37, 465.0, 816.0, 30.0, &vt);
    }

    /// [Settings] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_settings<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = &crate::ui::SETTINGS_PANEL_ORIG;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            // 标题'声音设置'（原版 Title TransLabel，datah_001 rect 55,10,440,50 → 720 基准中心 382,475）
            // 三个中文标签（原版 TransLabel，局部 x=40/40/40 y=90/165/240 → 720 基准）：
            //   静音模式:(245,550) / 按键声音:(245,625) / 音量:(212,700)
            // ★ 标签在左、控件在右（标签右缘 315 < 控件左缘 355），不重叠。
            if let Some(&(_, _, th)) = super::atlas::texture_rgba(Tex::SoundText) {
                text_rows(t, Tex::SoundText, &[
                    (0usize, 382.0f32, 475.0f32, 220.0f32, 40.0f32), // 标题
                    (1, 245.0, 550.0, 150.0, 40.0), // 静音模式:
                    (2, 245.0, 625.0, 150.0, 40.0), // 按键声音:
                    (3, 212.0, 700.0, 140.0, 40.0),  // 音量:
                ], &vt, Some(th as usize / 4)); // 本图集行距 40（160/4），非标准 46 → 显式传入
            }
            // 5 控件：0=Sound 1=BtnSound 2=Volume 3=Ok 4=Cancel
            for (i, &(x0,y0,x1,y1)) in crate::ui::SETTINGS_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                match i {
                    0 => { // Sound（总静音开关）：开=蓝(BtnNormal) / 关=灰(BtnGray) → 状态可视
                        if super::ui_sound_on() { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                        else { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                    }
                    1 => { // BtnSound（按键声音开关）：同上
                        if super::ui_btn_sound_on() { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                        else { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                    }
                    2 => { // Volume（原版 Slider + slider.cfg）：画轨道 + 滑块（按 volume 定位）
                        let track_h = 14usize;
                        let ty = b + ch.saturating_sub(track_h) / 2;
                        t.fill(a, ty, cw, track_h, [90, 90, 90, 255]); // 轨道
                        let vol = super::ui_volume().min(100) as f32 / 100.0;
                        let knob_w = 28usize;
                        let kx = a + ((cw.saturating_sub(knob_w)) as f32 * vol) as usize;
                        let kh = ch.min(40usize);
                        let ky = b + (ch.saturating_sub(kh)) / 2;
                        t.fill(kx, ky, knob_w, kh, [235, 235, 245, 255]); // 滑块手柄
                        t.fill(kx, ky, knob_w, 3, [160, 160, 170, 255]); // 手柄上沿高光
                    }
                    3 => { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                    _ => { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                }
            }
            // ★ 用户 2026-11-24 再指正"声音设置 UI 是瞎画的屎"根治：
            //   原版 datah_001 XML 的 Sound/BtnSound/Volume 控件【均无 text 属性】——
            //   开关状态用"开/关"字（原版共用图集行），音量用滑块，不画英文 Sound/BtnSound。
            //   旧实现在按钮上写英文 Sound/BtnSound = 自创 UI，本轮删除。
            //   开/关 字形取 gameset_text_atlas 行 5=开 / 行 6=关（原版共用图集，非自烘焙）。
            let &(sx0,sy0,sx1,sy1) = &crate::ui::SETTINGS_BTNS_ORIG[0];
            let s_cx = (sx0 + sx1) as f32 * 0.5;
            let s_cy = (sy0 + sy1) as f32 * 0.5;
            let &(bx0,by0,bx1,by1) = &crate::ui::SETTINGS_BTNS_ORIG[1];
            let b_cx = (bx0 + bx1) as f32 * 0.5;
            let b_cy = (by0 + by1) as f32 * 0.5;
            if let Some(&(_, _, _gth)) = super::atlas::texture_rgba(Tex::GameSetText) {
                let kh = 46usize; // gameset 图集 220×414 = 9 行×46（烘焙真值），标准行距
                let open_row = 5usize; // 开
                let close_row = 6usize; // 关
                // 静音模式开关：开=用行5字 / 关=用行6字（白字压在蓝/灰按钮上）
                let srow = if super::ui_sound_on() { open_row } else { close_row };
                let brow = if super::ui_btn_sound_on() { open_row } else { close_row };
                let row_w = 30usize;
                let glyph_sx = 90u32; // gameset 图集字形居中，实测 x∈[91,127]
                dlg_label_tex(t, Tex::GameSetText, 9, srow, glyph_sx, row_w, kh, s_cx, s_cy, 30.0, &vt);
                dlg_label_tex(t, Tex::GameSetText, 9, brow, glyph_sx, row_w, kh, b_cx, b_cy, 30.0, &vt);
            }
            // 确定/取消：原版共用图集 forward_text_atlas 行 3=确定 / 行 4=取消
            //   （原 dlg_batch_text 行 5/6，裁剪图集里对应行 3/4）
            dlg_label(t, 3, 76, 37, 255.0, 780.0, 30.0, &vt); // Ok 中心 (255,780)
            dlg_label(t, 4, 76, 37, 465.0, 780.0, 30.0, &vt); // Cancel 中心 (465,780)
    }

    /// [IngameMenu] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_ingamemenu<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            // ★ 正向真值：UI_COMPARE §3 实测 720 基准列中心 125/289/447/606（原 900 系 156/361/559/758 ÷1.25），
            //   行中心与原版一致。统一经 vt 变换，删除私有 kx=w/900, ky=h/1600。
            const INM_COLS_720: [f32; 4] = [124.8, 288.8, 447.2, 606.4];
            let (dx0, dy0, dw0, dh0) = base_rect(&vt, 24.0, 424.0, 840.0/1.25, 530.0/1.25);
            t.dim(dx0, dy0, dw0, dh0, 55, 255);
            if let Some(&(_, iw, ih)) = super::atlas::texture_rgba(Tex::ImenIcons) {
                let cw = iw / 4; let ch = ih / 2;
                for row in 0..2usize {
                    for (col, &cx) in INM_COLS_720.iter().enumerate() {
                        let cy = if row == 0 { 464.0 } else { 640.0 }; // 900系 580/800 ÷1.25
                        let (dx, dy, dw, dh) = base_rect(&vt, cx - 44.0, cy, 88.0, 80.0);
                        t.blit(Tex::ImenIcons, col as u32 * cw, row as u32 * ch, cw, ch, dx, dy, dw, dh,
                               [255,255,255,255]);
                    }
                }
            }
            // ★ 用户 2026-11-24：☰菜单 8 项文字改用原版共用图集（新行13-20）——
            //   每项字形宽高按原版实测（菜单项有长有短：重新开始151px / 悔棋75px …）。
            const INM_FX: [(usize, usize, usize); 8] = [
                (13, 151, 38), (14, 75, 37), (15, 148, 37), (16, 150, 37),
                (17, 152, 37), (18, 150, 37), (19, 150, 37), (20, 151, 37),
            ];
            for row in 0..2usize {
                for (col, &cx) in INM_COLS_720.iter().enumerate() {
                    let i = row * 4 + col;
                    let cy = if row == 0 { 576.0 } else { 752.0 };
                    let (atlas_row, wpx, hpx) = INM_FX[i];
                    dlg_label(t, atlas_row, wpx, hpx, cx, cy, 30.4, &vt);
                }
            }
    }

    /// [NewGame] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_newgame<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            popup_shell(t, w, h, 135.0, 482.0, 450.0, 315.0, &vt);
            for (i, &(x0,y0,x1,y1)) in crate::ui::NEWGAME_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                if i == 1 { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
            }
            // ★ F-01：坐标统一为中心语义（旧左上角值 + dw/2,dh/2；5/6 确定/取消落在按钮中心 255/465）
            // ★ 用户 2026-12-07 指正"04_newgame 这个截图UI就是自己画的"实锤根因（与 Diff/Exit/GameInfo 同一缺陷族）：
            //   NewGameText 图集 220×322 = 7 行×46（新局/玩法:/明暗棋:/布局明棋/翻棋暗棋/确定/取消），
            //   旧 text_rows 按 max_row+1 反推行距 → rh=322/5=64（真值 46）→ 行1 起 sy0 错位，取到
            //   "上一行下半 + 下一行上半"→ 玩法:/明暗棋: 标签与 布局明棋/翻棋暗棋 值文本逐行叠影
            //   （画面全糊，看起来像自创 UI）。行距现走常量 46（烘焙真值），不再依赖图集高度算术。
            let rows = [(0usize, 360.0f32, 508.0f32, 200.0f32, 46.0f32),
                        (1, 230.0, 563.0, 130.0, 46.0), (2, 230.0, 638.0, 130.0, 46.0),
                        (3, 455.0, 580.0, 200.0, 46.0), (4, 455.0, 655.0, 200.0, 46.0),
                        (6, -9999.0, -9999.0, 1.0, 1.0)]; // 哑行（行距已不依赖它，保留兼容）
            text_rows(t, Tex::NewGameText, &rows, &vt, None);
            // ★ 用户 2026-11-24：确定/取消改用原版共用图集（新行 9/10）
            dlg_label(t, 9, 76, 37, 255.0, 741.0, 30.0, &vt);
            dlg_label(t, 10, 76, 37, 465.0, 741.0, 30.0, &vt);
    }

    /// [Difficulty] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_difficulty<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = crate::ui::DIFFICULTY_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            // ★ 2026-11-23 接原版按钮皮肤（原版 btn.png 蓝渐变 9-patch，
            //   替换旧的"布局蓝/翻棋紫"自创纯色——datah_041 XML 无颜色属性）。
            //   datah_207 蓝渐变正常态 / datah_208 稍亮按下态，9-patch 边距 8/16/8/16。
            for &(x0,y0,x1,y1) in crate::ui::DIFF_BTNS_ORIG.iter() {
                let (dx, dy, dw, dh) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255,255,255,255]);
            }
            if let Some(&(_, _, _th)) = super::atlas::texture_rgba(Tex::DiffText) {
                // ★ 用户 2026-11-24：只保留自烘焙的【区域标签】（新手区:/中级区:…，4 行）；
                //   布局/翻棋按钮文字改用原版共用图集（新行 13=布局 / 12=翻棋）。
                // ★ DiffText 共 6 行（4标签+布局+翻棋），行距现走常量 46（烘焙真值），
                //   不再按 max_row+1 反推（旧法会算出 276/4=69 → 取字串入下一行 → 标签重影）。
                let mut rows: Vec<(usize, f32, f32, f32, f32)> = (0..4usize)
                    .map(|r| (r, 225.0, 527.0 + r as f32 * 75.0, 120.0, 46.0)).collect();
                rows.push((5, -9999.0, -9999.0, 1.0, 1.0)); // 哑行（行距已不依赖它，保留兼容）
                text_rows(t, Tex::DiffText, &rows, &vt, None);
            }
            for r in 0..4usize {
                let cy = 527.0 + r as f32 * 75.0;
                // 正向文字图集行 12=布局(原版282) / 11=翻棋(原版118)，字形宽高原版实测
                dlg_label(t, 12, 75, 37, 350.0, cy, 30.0, &vt); // 布局
                dlg_label(t, 11, 75, 37, 495.0, cy, 30.0, &vt); // 翻棋
            }
    }

    /// [ExitConfirm] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_exitconfirm<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            popup_shell(t, w, h, 135.0, 530.0, 450.0, 220.0, &vt);
            // 原版皮肤：退出(确定)=蓝渐变 / 继续(取消)=灰
            for (rect, skin) in &[
                (crate::ui::EXIT_BTN_QUIT, Tex::BtnNormal),
                (crate::ui::EXIT_BTN_STAY, Tex::BtnGray),
            ] {
                let (rx,ry,rw,rh) = base_rect(&vt, rect.x as f32, rect.y as f32, rect.w as f32, rect.h as f32);
                blit_9slice(t, *skin, rx,ry,rw,rh, 8,16,8,16, [255,255,255,255]);
            }
            if let Some(&(_, _, _th)) = super::atlas::texture_rgba(Tex::ExitText) {
                // ★ 用户 2026-11-24：确定/取消按钮文字改用原版图集（新行3/4），
                //   问句"真的要退出吗？"原版是运行时文本框无图集字，保留自烘焙。
                //   行距现走常量 46（烘焙真值）；哑行保留兼容但行距已不依赖它。
                let rows = [(0usize, 360.0f32, 593.0f32, 320.0f32, 46.0f32),
                            (4, -9999.0, -9999.0, 1.0, 1.0)];
                text_rows(t, Tex::ExitText, &rows, &vt, None);
            }
            dlg_label(t, 3, 76, 37, 255.0, 688.0, 30.0, &vt); // 确定（原版）
            dlg_label(t, 4, 76, 37, 465.0, 688.0, 30.0, &vt); // 取消（原版）
    }

    /// [Game] 对局 UI（☰/↩ 图标 + stats 角标，从 build_scene 提函数，保序）。
pub(crate) fn popup_game<T: DrawTarget>(t: &mut T, vt: &ViewTransform, stats: Option<&crate::evt::EventCounter>) {
            if let Some(&(_, iw, ih)) = super::atlas::texture_rgba(Tex::ImenHamburger) {
                let half = iw / 2; // 64（纹理切片宽）
                // ★ 2026-11-23 图标尺寸按 orig_game_real.png 像素实测修正（此前 70×70 画大了36%）：
                //   ☰ 900系 50×45 → 720基准 40×36；↩ 900系 54×56 → 720基准 43×45。
                //   中心不变 (217.6,699.2)/(500,698.4)，命中区在 jni.rs 仍 ±35（命中比绘制大是有意）。
                // ★ 自主设计：渲染几何直接用 coord.rs 的 ICON_* 公共常量——与触摸命中同源
                for (i, &(cx, cy)) in crate::render::coord::ICON_CENTERS_720.iter().enumerate() {
                    let iw = crate::render::coord::ICON_DRAW_W;
                    let ih2 = crate::render::coord::ICON_DRAW_H;
                    let (dx, dy, dw, dh) = base_rect(&vt, cx - iw*0.5, cy - ih2*0.5, iw, ih2);
                    t.blit(Tex::ImenHamburger, (i * half as usize) as u32, 0, half, ih,
                           dx, dy, dw, dh, [255,255,255,255]);
                }
            }
    }

    /// [Replay] 复盘覆盖层（从 build_scene 提函数，保序）。
pub(crate) fn popup_replay<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                  board: Option<&crate::state::State>) {
            { let (a,b,c,d) = base_rect(&vt, 10.0f32, 705.0f32, 460.0f32, 60.0f32); t.fill(a,b,c,d, [26,26,36,235]); } // 条底深色
            let colors: [[u8;3];5] = [[115,115,140],[217,102,51],[51,166,89],[115,77,191],[51,115,230]];
            for (i, col) in colors.iter().enumerate() {
                let bx = [10.0f32, 104.0, 198.0, 292.0, 386.0][i];
                { let (a,b,c,d) = base_rect(&vt, bx, 705.0f32, 84.0f32, 60.0f32); t.fill(a,b,c,d, [col[0],col[1],col[2],230]); }
            }
    }

    /// [Stats] 战况统计弹窗（从 build_scene 提函数，保序）。
pub(crate) fn popup_stats<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                 stats: Option<&crate::evt::EventCounter>) {
            let px = 150.0f32; let py = 450.0f32;
            popup_shell(t, w, h, px, py, 420.0, 380.0, &vt);
            // Info 文本框（半透明深色，显示 event 统计摘要数字）
            { let (a,b,cw,ch) = base_rect(&vt, px+30.0, py+75.0, 360.0, 210.0); t.fill(a,b,cw,ch,[30,30,30,255]); }
            if let Some(st) = stats {
                // ★ 用户 2026-11-24 指正"屎 UI"后修复：Info 框原本是【空深色块】（内容被 `let _ = st;` 丢弃）。
                //   现按真实 EventCounter 画数值（原版 Info 是运行时文本框，显示真实统计）：
                //   蓝方=走子+吃子+炸弹等蓝方事件数、红方=红方事件数、步数=总事件数、回合=翻棋数。
                //   数值用 7 段数字自绘（原版共用图集只含 0/1/2/3，画不了任意计数）。
                let blue = st.by_code[crate::state::Ev::Move as usize]
                    + st.by_code[crate::state::Ev::Eat as usize];
                let red = st.by_code[crate::state::Ev::Bomb as usize]
                    + st.by_code[crate::state::Ev::Dead as usize];
                let flips = st.by_code[crate::state::Ev::Flip as usize];
                for (v, y720) in [(blue, 560.0f32), (red, 620.0), (st.total, 680.0), (flips, 718.0)] {
                    // ★ 数值移到标签右侧（标签 cx=300，数值 x=410），避免数值框与标签字重叠造成重影
                    let (nx, ny, nw, nh) = base_rect(&vt, px + 260.0, py + (y720 - 450.0) - 14.0, 90.0, 28.0);
                    draw_number(t, v, nx, ny, nw, nh, w, [255, 255, 255, 255]);
                }
            }
            // 3 按钮（原版真值局部 rect + 偏移）
            for (bx0, by0, bx1, by1) in [(25.0f32,295.0f32,135.0f32,355.0f32),
                                          (155.0,295.0,265.0,355.0),
                                          (285.0,295.0,395.0,355.0)] {
                let (a,b,cw,ch) = base_rect(&vt, px+bx0, py+by0, bx1-bx0, by1-by0);
                blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
            }
            if let Some(&(_, _, _th)) = super::atlas::texture_rgba(Tex::GameInfoText) {
                // ★ 用户 2026-11-24：标题+3按钮文字改用原版共用图集（新行24-27），
                //   4 个数据标签（蓝方/红方/步数/回合）原版无对应图集字（运行时文本框），保留自烘焙。
                //   行距现走常量 46（烘焙真值，图集 368/8=46）；哑行保留兼容但行距已不依赖它。
                let rows = [
                    (1usize, 300.0f32, 560.0f32, 150.0f32, 46.0f32), // 蓝方
                    (2, 300.0, 620.0, 150.0, 46.0), // 红方
                    (3, 300.0, 680.0, 150.0, 46.0), // 步数
                    (4, 300.0, 718.0, 150.0, 46.0), // 回合（上移避免与底部按钮重叠）
                    (7, -9999.0, -9999.0, 1.0, 1.0), // 哑行（行距已不依赖它，保留兼容）
                ];
                text_rows(t, Tex::GameInfoText, &rows, &vt, None);
            }
            // 原版字：标题'对局信息'(新行24) + 3按钮 复盘(25)/删除(26)/返回(27)
            dlg_label(t, 24, 150, 37, 360.0, 473.0, 30.0, &vt);
            dlg_label(t, 25, 74, 37, 230.0, 775.0, 30.0, &vt);
            dlg_label(t, 26, 76, 37, 360.0, 775.0, 30.0, &vt);
            dlg_label(t, 27, 74, 37, 490.0, 775.0, 30.0, &vt);
    }
