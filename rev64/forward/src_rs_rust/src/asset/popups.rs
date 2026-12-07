//! asset::popups — 弹窗覆盖层绘制域（从 asset/mod.rs 拆出，ROUND_重构）。
//! 9 个屏态弹窗（GameSet/Settings/IngameMenu/NewGame/Difficulty/ExitConfirm/Game/
//! Replay/Stats），每屏独立函数，由 build_scene 按【原顺序】调用（保绘制顺序语义）。
use crate::asset::{DrawTarget, Tex, blit_9slice, base_rect, dlg_label, dlg_label_tex, draw_number, text_rows, popup_shell};
use crate::render::coord::ViewTransform;
use crate::ui;
use crate::evt::EventCounter;
// ★ UI_DESIGN_SDD §2.2/§2.3 集中表（按钮文字行号/☰图标几何单一真值）
use crate::ui::token::dlg_rows as DLG;
use crate::ui::token::ingame_menu as INM;

/// ★ UI_DESIGN_SDD §1.3 Toggle 组件原语（单一实现，P3 组件单一实现原则）。
///   开 = BtnNormal 蓝渐变 + 状态字"开"（gameset 图集行 5）/ 关 = BtnGray 灰 + "关"（行 6）。
///   settings/gameset 开关共用，不各写一套（杜绝"一屏一套"）。rect 为 720 基准按钮矩形
///   （x0,y0,x1,y1，已含偏移，中心语义）。★ 不画英文控件名（datah_012 实证）。
///   状态字高 = token::metrics::TOGGLE_TEXT_H（22，约按钮 1/3，datah_012 实证）。
pub(crate) fn draw_toggle<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, on: bool) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    let skin = if on { Tex::BtnNormal } else { Tex::BtnGray };
    blit_9slice(t, skin, a, b, cw, ch, 8, 16, 8, 16, [255, 255, 255, 255]);
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    if let Some(&(_, _, gth)) = super::atlas::texture_rgba(Tex::GameSetText) {
        let kh = gth as usize / 9; // gameset 220×414 = 9 行（开/关为行 5/6）
        let row = if on { 5 } else { 6 };
        dlg_label_tex(t, Tex::GameSetText, 9, row, 92, 36, kh, cx, cy,
                      crate::ui::token::metrics::TOGGLE_TEXT_H, vt);
    }
}

/// ★ UI_DESIGN_SDD §1.3 Slider 组件原语（单一实现）。音量滑轨：
///   轨道 = 内凹凹槽（TRACK_GRAY 内壁 + 上下沿高光 TRACK_HL_TOP/TRACK_HL_BOT bevel）；
///   滑块 = 蓝渐变竖条（KNOB_BLUE_TOP/MID/BOT，对齐 BtnNormal 光泽，原版滑块同光泽风）。
///   滑块 x 按 vol_pct(0..100) 定位；无文字（原版 Slider 无 text）。颜色收敛 token::palette。
///   ★ 原版 slider.cfg 不可得（spak_res 无该资源）→ 正向自绘，诚实边界见 UI_DESIGN_SDD §4。
pub(crate) fn draw_slider<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, vol_pct: u8) {
    use crate::ui::token::palette as P;
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    // 凹槽：高 14 居中；内壁 TRACK_GRAY，上下 2px 高光 bevel（上亮/下暗 → 内凹）
    let track_h = 14usize;
    let ty = b + ch.saturating_sub(track_h) / 2;
    t.fill(a, ty, cw, track_h, [P::TRACK_GRAY[0], P::TRACK_GRAY[1], P::TRACK_GRAY[2], 255]);
    t.fill(a, ty, cw, 2, [P::TRACK_HL_TOP[0], P::TRACK_HL_TOP[1], P::TRACK_HL_TOP[2], 255]);
    t.fill(a, ty + track_h - 2, cw, 2, [P::TRACK_HL_BOT[0], P::TRACK_HL_BOT[1], P::TRACK_HL_BOT[2], 255]);
    // 滑块：蓝渐变竖条（宽 28，高 ch.min(40)），上/中/下三段渐变
    let vol = (vol_pct.min(100)) as f32 / 100.0;
    let knob_w = 28usize;
    let kx = a + ((cw.saturating_sub(knob_w)) as f32 * vol) as usize;
    let kh = ch.min(40usize);
    let ky = b + (ch.saturating_sub(kh)) / 2;
    let th = kh / 3;
    t.fill(kx, ky, knob_w, th, [P::KNOB_BLUE_TOP[0], P::KNOB_BLUE_TOP[1], P::KNOB_BLUE_TOP[2], 255]);
    t.fill(kx, ky + th, knob_w, th.max(1), [P::KNOB_BLUE_MID[0], P::KNOB_BLUE_MID[1], P::KNOB_BLUE_MID[2], 255]);
    t.fill(kx, ky + th * 2, knob_w, kh - th * 2, [P::KNOB_BLUE_BOT[0], P::KNOB_BLUE_BOT[1], P::KNOB_BLUE_BOT[2], 255]);
    // 滑块左/右 1px 深边（立体感）
    t.fill(kx, ky, 1, kh, [20, 60, 110, 255]);
    t.fill(kx + knob_w - 1, ky, 1, kh, [20, 60, 110, 255]);
}

pub(crate) fn popup_gameset<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                           cfg: &[u8; 5]) {
            let p = &crate::ui::SETTINGS_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            // ★ UI_DESIGN_SDD §1.3：4 规则开关（和棋/大本营/吃地雷/吃军旗）用 draw_toggle 单一实现
            //   （开=蓝渐变+开 / 关=灰+关，按 cfg[i] 状态）。旧实现 BtnColor2 绿块 + 恒"开"行5
            //   是双错（皮肤非原版蓝渐变实证 + 不反映开关状态）→ 本 SDD 组件规范落地修复。
            //   4=确定(蓝) 5=取消(灰)。
            for (i, &(x0,y0,x1,y1)) in crate::ui::GAMESET_BTNS_ORIG.iter().enumerate() {
                if i < 4 {
                    draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, cfg[i] == 1);
                } else {
                    // ★ 原版 datah_012 实证：Ok **和 Cancel 都是蓝渐变**（采样 (69,161,230) 双蓝）。
                    //   旧实现 Cancel=BtnGray 灰是错（原版取消不是灰按钮）→ 统一 BtnNormal。
                    let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                    blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
                }
            }
            // 图集 220×414 = 9 行×46（烘焙真值）；行距走标准常量 46（不再按图集高度反推）
            // ★ 标题 + 4 冒号标签（和棋:/大本营:/吃地雷:/吃军旗:）；开/关状态字由 draw_toggle 画，
            //   不再在此固定行5（旧 bug：4 开关恒"开"）。
            let mut rows = vec![(0usize, 360.0f32, 433.0f32, 200.0f32, 46.0f32)]; // 标题
            for r in 0..4usize {
                let y = 490.0 + r as f32 * 75.0;
                rows.push((r + 1, 235.0, y + 23.0, 140.0, 46.0)); // 冒号标签（右缘对齐 290）
            }
            text_rows(t, Tex::GameSetText, &rows, &vt, None);
            // ★ 用户 2026-11-24：确定/取消按钮文字改用【原版共用图集】（非自烘焙）
            //   新图集行 9=确定 / 10=取消（原版行 42/43，datah_012 Ok/Cancel）
            dlg_label(t, DLG::OK_012.0, DLG::OK_012.1, DLG::OK_012.2, 255.0, 816.0, 30.0, &vt);
            dlg_label(t, DLG::CANCEL_012.0, DLG::CANCEL_012.1, DLG::CANCEL_012.2, 465.0, 816.0, 30.0, &vt);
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
            // ★ UI_DESIGN_SDD §1.3：0/1 用 draw_toggle（开=蓝+开 / 关=灰+关，单一实现，
            //   与 gameset 开关同组件），2 用 draw_slider（颜色收敛 token::palette），
            //   3=确定(蓝) 4=取消(灰)。旧实现 0/1 各画皮肤+行5/6 字、2 自绘魔数 → 收敛。
            for (i, &(x0,y0,x1,y1)) in crate::ui::SETTINGS_BTNS_ORIG.iter().enumerate() {
                match i {
                    0 => draw_toggle(t, &vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_sound_on()),
                    1 => draw_toggle(t, &vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_btn_sound_on()),
                    2 => draw_slider(t, &vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_volume()),
                    3 | 4 => {
                        // ★ 原版 datah_012 实证：确定 **和取消都蓝渐变**（采样 (69,161,230) 双蓝）。
                        //   旧实现 Cancel=BtnGray 灰是错 → 统一 BtnNormal。
                        let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                        blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
                    }
                    _ => {}
                }
            }
            // 确定/取消：原版共用图集行 3=确定 / 行 4=取消（实测 bbox 75×36 / 74×37）
            dlg_label(t, DLG::OK_001.0, DLG::OK_001.1, DLG::OK_001.2, 255.0, 780.0, 30.0, &vt); // Ok 中心 (255,780)
            dlg_label(t, DLG::CANCEL_001.0, DLG::CANCEL_001.1, DLG::CANCEL_001.2, 465.0, 780.0, 30.0, &vt); // Cancel 中心 (465,780)
    }

    /// [IngameMenu] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_ingamemenu<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            // ★ 正向真值：UI_COMPARE §3 实测 720 基准列中心 125/289/447/606（原 900 系 156/361/559/758 ÷1.25），
            //   行中心与原版一致。统一经 vt 变换，删除私有 kx=w/900, ky=h/1600。
            let (dx0, dy0, dw0, dh0) = base_rect(&vt, INM::PANEL_RECT_720.0, INM::PANEL_RECT_720.1, INM::PANEL_RECT_720.2, INM::PANEL_RECT_720.3);
            t.dim(dx0, dy0, dw0, dh0, 55, 255);
            if let Some(&(_, iw, ih)) = super::atlas::texture_rgba(Tex::ImenIcons) {
                let cw = iw / 4; let ch = ih / 2;
                for row in 0..2usize {
                    for (col, &cx) in INM::ICON_COLS_720.iter().enumerate() {
                        let cy = INM::ICON_ROWS_720[row];
                        let (dx, dy, dw, dh) = base_rect(&vt, cx - INM::ICON_DRAW_W*0.5, cy, INM::ICON_DRAW_W, INM::ICON_DRAW_H);
                        t.blit(Tex::ImenIcons, col as u32 * cw, row as u32 * ch, cw, ch, dx, dy, dw, dh,
                               [255,255,255,255]);
                    }
                }
            }
            // ★ 用户 2026-11-24：☰菜单 8 项文字改用原版共用图集（新行13-20）——
            //   每项字形宽高按原版实测（菜单项有长有短：重新开始151px / 悔棋75px …）。
            for row in 0..2usize {
                for (col, &cx) in INM::ICON_COLS_720.iter().enumerate() {
                    let i = row * 4 + col;
                    let cy = INM::TEXT_ROWS_720[row];
                    let (atlas_row, wpx, hpx) = DLG::INGAME_MENU_8[i];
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
            dlg_label(t, DLG::OK_012.0, DLG::OK_012.1, DLG::OK_012.2, 255.0, 741.0, 30.0, &vt);
            dlg_label(t, DLG::CANCEL_012.0, DLG::CANCEL_012.1, DLG::CANCEL_012.2, 465.0, 741.0, 30.0, &vt);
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
                dlg_label(t, DLG::LAYOUT.0, DLG::LAYOUT.1, DLG::LAYOUT.2, 350.0, cy, 30.0, &vt); // 布局
                dlg_label(t, DLG::FLIP.0, DLG::FLIP.1, DLG::FLIP.2, 495.0, cy, 30.0, &vt); // 翻棋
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
            dlg_label(t, DLG::OK_001.0, DLG::OK_001.1, DLG::OK_001.2, 255.0, 688.0, 30.0, &vt); // 确定（原版）
            dlg_label(t, DLG::CANCEL_001.0, DLG::CANCEL_001.1, DLG::CANCEL_001.2, 465.0, 688.0, 30.0, &vt); // 取消（原版）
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
            { let (a,b,cw,ch) = base_rect(&vt, 10.0f32, 705.0f32, 460.0f32, 60.0f32);
              let c = crate::ui::token::palette::REPLAY_STRIP_BG; t.fill(a,b,cw,ch, [c[0],c[1],c[2],235]); } // 条底深色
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
            { let (a,b,cw,ch) = base_rect(&vt, px+30.0, py+75.0, 360.0, 210.0);
              let c = crate::ui::token::palette::INFO_BOX_BG; t.fill(a,b,cw,ch,[c[0],c[1],c[2],255]); }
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
            dlg_label(t, DLG::STATS_TITLE.0, DLG::STATS_TITLE.1, DLG::STATS_TITLE.2, 360.0, 473.0, 30.0, &vt);
            dlg_label(t, DLG::REPLAY.0, DLG::REPLAY.1, DLG::REPLAY.2, 230.0, 775.0, 30.0, &vt);
            dlg_label(t, DLG::DELETE.0, DLG::DELETE.1, DLG::DELETE.2, 360.0, 775.0, 30.0, &vt);
            dlg_label(t, DLG::BACK.0, DLG::BACK.1, DLG::BACK.2, 490.0, 775.0, 30.0, &vt);
    }
