//! asset::popups — 弹窗覆盖层绘制域（从 asset/mod.rs 拆出，ROUND_重构）。
//! 9 个屏态弹窗（GameSet/Settings/IngameMenu/NewGame/Difficulty/ExitConfirm/Game/
//! Replay/Stats），每屏独立函数，由 build_scene 按【原顺序】调用（保绘制顺序语义）。
//!
//! ★ 2026-12-07 用户指令"你自己画的UI全删除"：
//!   移除全部**无原版出处自绘**元素（UI_SOURCE_TRACE §4 诚实边界）——
//!   ① 字体字形（自烘焙图集：text_rows/dlg_label/dlg_label_tex，全部文字绘制移除）
//!   ② 弹窗面板米色渐变（引擎自绘，dlg.png 纹理未解出）——★ 2026-12-08 已恢复为
//!      深炭灰 (45,41,38) 平坦填充（sound.png 真原版设备截图实测，见 popup_shell）
//!   ③ Info 7 段数字（原版为系统字体 TransTextBox，Rust 无字体渲染）
//!   ④ 复盘回放控制条（无对应 datah XML）
//!   ☰ 菜单深色面板底（t.dim 自绘）一并移除。
//!   **保留**：全部有原版出处（S3 位图 / S2 cfg）的皮肤——按钮 BtnNormal
//!   （datah_207/209）、开关（btn.cfg）、滑轨（datah_241/242/244）、☰ 图标位图
//!   （imen_icons_atlas）、☰/↩ 图标（imen_hamburger_atlas）。
use crate::asset::{DrawTarget, Tex, blit_9slice, base_rect, dlg_label, text_rows, popup_shell, PanelSkin};
use crate::render::coord::ViewTransform;
// ★ 2026-12-07：EventCounter import 已删——popup_game/popup_stats 签名用全路径
//   crate::evt::EventCounter（删除自绘数字/标签后不再需要此别名）。
// ★ UI_DESIGN_SDD §2.3 ☰ 图标几何集中表（图标位图仍在，文字已删）
use crate::ui::token::dlg_rows as DLG;
use crate::ui::token::ingame_menu as INM;

/// ★ UI_DESIGN_SDD §1.3 Toggle 组件原语（单一实现，P3 组件单一实现原则）。
///   开/关 = **原版平坦灰 (130,130,141)**（★ 2026-12-08 sound.png 真原版设备截图实测，
///   垂直/水平剖面均匀，无渐变；仅状态字'开/关'区分。旧"开=纯绿 (80,190,140)"系
///   gameset_orig_vs_fw 左半——**自渲染冒充原版**——误判，已纠正）。
pub(crate) fn draw_toggle<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, on: bool) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    // ★ 2026-12-08 sound.png 真原版实测：开关'开'/'关'均为平坦灰 (130,130,141)，无渐变。
    //   旧"开=纯绿"系 gameset_orig_vs_fw 左半（自渲染冒充）误判；原版开关皮肤=灰，仅状态字区分。
    use crate::ui::token::palette as P;
    t.fill(a, b, cw, ch, [P::TOGGLE_BODY[0], P::TOGGLE_BODY[1], P::TOGGLE_BODY[2], 255]);
    // ★ 2026-12-08 用户"我要的是原版出处"：状态字「开/关」恢复，用原版字体 data_029 光栅化
    //   （替代 2026-12-07 删除的自烘焙字形）。字串 = 原版 datah_012 text=（开/关）。
    //   ★ 2026-12-08 晚 sound.png 实测：状态字中心 x≈432@720，较开关中心(455) 左偏 23px（原版引擎
    //   定位，非居中）；垂直居中。旧居中 → 右偏 23px，已按实测左移。
    let label = if on { "开" } else { "关" };
    if let Some((buf, bw, bh)) = super::text::render_string(label, 22, [255, 255, 255, 255]) {
        let cx = (x0 + x1) * 0.5 - 23.0;
        let cy = (y0 + y1) * 0.5;
        let target_h = crate::ui::token::metrics::TOGGLE_TEXT_H;
        let scale = target_h / bh as f32;
        let dw = (bw as f32 * scale).max(1.0) as usize;
        let dh = target_h.max(1.0) as usize;
        // 文字中心 = 控件中心（与 dlg_label 同语义）
        let (vx, vy) = vt.to_view(cx, cy);
        let dx = (vx - dw as f32 * 0.5).max(0.0) as usize;
        let dy = (vy - dh as f32 * 0.5).max(0.0) as usize;
        t.blit_rgba(&buf, bw, bh, dx, dy, dw, dh);
    }
}

/// ★ UI_DESIGN_SDD §1.3 Slider 组件原语（单一实现）。
///   ★ 2026-12-08 sound.png 真原版设备截图实锤：音量滑轨 = **平坦灰 (130,130,141)**（与开关同色，
///   垂直/水平剖面均匀，无胶囊/渐变），**无蓝填充、无白圆滑块**；当前音量以文字电平
///   「低/中/高」白字显示在值位置（原版实测「中」白字 @42%）。唯一证据 = sound.png。
///   （旧实现用 datah_241 蓝胶囊填充 + datah_244 白圆滑块——与原版不符，已回退。）
///   注：datah_240 "slider_shaft.png,16,0,32,48" 是 9patch cfg，但原版渲染为平坦灰（非纹理），
///   按原版实测色填充。
pub(crate) fn draw_slider<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, vol_pct: u8) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    // 轨道 = 平坦灰（原版实测 (130,130,141)）
    use crate::ui::token::palette as P;
    t.fill(a, b, cw, ch, [P::TOGGLE_BODY[0], P::TOGGLE_BODY[1], P::TOGGLE_BODY[2], 255]);
    // 电平文字「低/中/高」白字，中心 = 值位置（vol_pct/100 沿轨道），原版字体 data_029。
    let vol = vol_pct.min(100);
    let label = if vol < 34 { "低" } else if vol < 67 { "中" } else { "高" };
    if let Some((buf, bw, bh)) = super::text::render_string(label, 22, [255, 255, 255, 255]) {
        // 文字中心 = 值位置；target_h 对齐原版「中」字形高（sound.png 实测 14px@900 → ~11px@720）
        let target_h = crate::ui::token::metrics::SLIDER_LEVEL_TEXT_H;
        let scale = target_h / bh as f32;
        let dw = (bw as f32 * scale).max(1.0) as usize;
        let dh = target_h.max(1.0) as usize;
        let cx = x0 + (x1 - x0) * (vol as f32 / 100.0);
        let cy = (y0 + y1) * 0.5;
        let (vx, vy) = vt.to_view(cx, cy);
        let dx = (vx - dw as f32 * 0.5).max(0.0) as usize;
        let dy = (vy - dh as f32 * 0.5).max(0.0) as usize;
        t.blit_rgba(&buf, bw, bh, dx, dy, dw, dh);
    }
}

pub(crate) fn popup_gameset<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                           cfg: &[u8; 5]) {
            let p = &crate::ui::SETTINGS_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt,
                        PanelSkin::Dark); // ★ 2026-12-08 多数决回退：同 popup_settings 依据
            // ★ UI_DESIGN_SDD §1.3：4 规则开关（和棋/大本营/吃地雷/吃军旗）用 draw_toggle 单一实现
            //   （开/关=原版平坦灰 (130,130,141)，按 cfg[i] 状态）。
            //   ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：4=确定/5=取消**同为蓝**
            //   （datah_012 Ok/Cancel 均 style="Button" 无自定义 image → StyleSet Button 默认 btn.cfg 蓝）。
            for (i, &(x0,y0,x1,y1)) in crate::ui::GAMESET_BTNS_ORIG.iter().enumerate() {
                if i < 4 {
                    draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, cfg[i] == 1);
                } else {
                    // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_012 的 Ok/Cancel 均
                    //   style="Button" 且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，
                    //   确定/取消**同为蓝渐变**（旧 BtnGray 系已作废 sound.png 误判，已纠正）。
                    let (a,b,cw,ch) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                    blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
                }
            }
            // ★ 2026-12-08 用户"我要的是原版出处"：文字恢复，图集已改【运行时原版字体光栅化】
            //   （text::TextAtlasKind，替代自烘焙 PNG）。字形=原版字体 data_029，字串=原版 datah XML。
            //   标题 + 4 冒号标签（和棋:/大本营:/吃地雷:/吃军旗:）；开/关状态字由 draw_toggle 画。
            let mut rows = vec![(0usize, 360.0f32, 433.0f32, 200.0f32, 46.0f32)]; // 标题
            for r in 0..4usize {
                let y = 490.0 + r as f32 * 75.0;
                rows.push((r + 1, 235.0, y + 23.0, 140.0, 46.0)); // 冒号标签（右缘对齐 290）
            }
            text_rows(t, Tex::GameSetText, &rows, vt, None);
            // 确定/取消按钮文字（原版共用图集行 9=确定 / 10=取消）
            dlg_label(t, DLG::OK_012.0, DLG::OK_012.1, DLG::OK_012.2, 255.0, 816.0, 24.0, vt);
            dlg_label(t, DLG::CANCEL_012.0, DLG::CANCEL_012.1, DLG::CANCEL_012.2, 465.0, 816.0, 24.0, vt);
    }

    /// [Settings] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_settings<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = &crate::ui::SETTINGS_PANEL_ORIG;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt,
                        PanelSkin::Dark); // ★ 2026-12-08 多数决回退：datah_001 白字占绝对多数
                        //   （Title + 3 标签 color="white" + 按钮文字 Button 默认 white）→ 浅色面板
                        //   会让全部文字不可见；原版实际渲染=深色面板+白字（dlg.cfg 位图未生效）。
                        //   Title color="black" 是少数派且与白字矛盾，已按多数决取深色，见 UI_SOURCE_TRACE §4.5
            // 5 控件：0=Sound 1=BtnSound 2=Volume 3=Ok 4=Cancel
            //   toggle（原版 btn.cfg 皮肤）/ slider（原版 datah_241/242/244 纹理）保留。
            // ★ 2026-12-08 文字恢复（运行时原版字体光栅化）：标题/标签/确定/取消。
            for (i, &(x0,y0,x1,y1)) in crate::ui::SETTINGS_BTNS_ORIG.iter().enumerate() {
                match i {
                    0 => draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_sound_on()),
                    1 => draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_btn_sound_on()),
                    2 => draw_slider(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_volume()),
                    3 | 4 => {
                        // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_001 的 Ok/Cancel 均
                        //   style="Button" 且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，
                        //   确定/取消**同为蓝渐变**（旧 BtnGray 系已作废 sound.png 误判，已纠正）。
                        let (a,b,cw,ch) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                        blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
                    }
                    _ => {}
                }
            }
            // 标签在左、控件在右（标签右缘 315 < 控件左缘 355），不重叠。
            text_rows(t, Tex::SoundText, &[
                (0usize, 382.0f32, 475.0f32, 152.0f32, 29.0f32), // 标题（★ 2026-12-08 sound.png 实测 102x26@900 → ~82x21@720）
                (1, 237.0, 550.0, 119.0, 22.0), // 静音模式:（左对齐 x≈178@720，实测 84x20@900 → 67x16@720）
                (2, 237.0, 625.0, 119.0, 22.0), // 按键声音:
                (3, 233.0, 700.0, 110.0, 22.0),  // 音量:
            ], vt, Some(40)); // 行距 40（sound 图集 4 行）
            dlg_label(t, DLG::OK_001.0, DLG::OK_001.1, DLG::OK_001.2, 220.0, 780.0, 24.0, vt); // Ok 中心（★ sound.png 实测文字中心 (220,779)，原版引擎左偏按钮中心 35px，非居中）
            dlg_label(t, DLG::CANCEL_001.0, DLG::CANCEL_001.1, DLG::CANCEL_001.2, 430.0, 780.0, 24.0, vt); // Cancel 中心（实测 (430,779)）
    }

    /// [IngameMenu] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_ingamemenu<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let _ = (w, h); // 签名兼容（面板底/图标/文字走 720 基准 PANEL_RECT_720，不用画布 w/h）
            // ★ 2026-12-08 用户"菜单相关的背景都没有了？"实锤：原版 ☰ 菜单深色面板底
            //   = orig_ingame_menu.png 截图（P5）+ 采样（面板内 (22,31,0)/边框 (105,105,105)，
            //   P2）→ **有原版出处，已恢复**。旧实现 t.dim(panel,55,255)（≈0.78 压暗=深色半透明，
            //   透出棋盘微光，与原版截图一致）。2026-12-07 曾误删，2026-12-08 按"我要的是原版出处"恢复。
            let (dx0, dy0, dw0, dh0) = base_rect(vt, INM::PANEL_RECT_720.0, INM::PANEL_RECT_720.1, INM::PANEL_RECT_720.2, INM::PANEL_RECT_720.3);
            t.dim(dx0, dy0, dw0, dh0, 55, 255);
            //   保留：8 个 ☰ 图标位图（imen_icons_atlas 原版）。
            if let Some(&(_, iw, ih)) = super::atlas::texture_rgba(Tex::ImenIcons) {
                let cw = iw / 4; let ch = ih / 2;
                for row in 0..2usize {
                    for (col, &cx) in INM::ICON_COLS_720.iter().enumerate() {
                        let cy = INM::ICON_ROWS_720[row];
                        let (dx, dy, dw, dh) = base_rect(vt, cx - INM::ICON_DRAW_W*0.5, cy, INM::ICON_DRAW_W, INM::ICON_DRAW_H);
                        t.blit(Tex::ImenIcons, col as u32 * cw, row as u32 * ch, cw, ch, dx, dy, dw, dh,
                               [255,255,255,255]);
                    }
                }
            }
            // ★ 用户 2026-11-24：☰菜单 8 项文字用原版共用图集（运行时原版字体光栅化）。
            //   每项字形宽高按原版实测（菜单项有长有短：重新开始151px / 悔棋75px …）。
            for row in 0..2usize {
                for (col, &cx) in INM::ICON_COLS_720.iter().enumerate() {
                    let i = row * 4 + col;
                    let cy = INM::TEXT_ROWS_720[row];
                    let (atlas_row, wpx, hpx) = DLG::INGAME_MENU_8[i];
                    dlg_label(t, atlas_row, wpx, hpx, cx, cy, 30.4, vt);
                }
            }
    }

    /// [NewGame] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_newgame<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            popup_shell(t, w, h, 135.0, 482.0, 450.0, 315.0, vt, PanelSkin::default());
            for &(x0,y0,x1,y1) in crate::ui::NEWGAME_BTNS_ORIG.iter() {
                let (a,b,cw,ch) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_002 Ok/Cancel 均
                //   style="Button" 且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，
                //   确定/取消**同为蓝渐变**（旧 i==1 走 BtnGray 系已作废 sound.png 误判，已纠正）。
                blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
            }
            // ★ 2026-12-08 文字恢复（运行时原版字体光栅化）：标题/玩法标签/值/确定/取消。
            let rows = [(0usize, 360.0f32, 508.0f32, 200.0f32, 46.0f32),
                        (1, 230.0, 563.0, 130.0, 46.0), (2, 230.0, 638.0, 130.0, 46.0),
                        (3, 455.0, 580.0, 200.0, 46.0), (4, 455.0, 655.0, 200.0, 46.0),
                        (6, -9999.0, -9999.0, 1.0, 1.0)]; // 哑行（行距已不依赖它，保留兼容）
            text_rows(t, Tex::NewGameText, &rows, vt, None);
            // 确定/取消按钮文字（原版共用图集行 9=确定 / 10=取消）
            dlg_label(t, DLG::OK_012.0, DLG::OK_012.1, DLG::OK_012.2, 255.0, 741.0, 24.0, vt);
            dlg_label(t, DLG::CANCEL_012.0, DLG::CANCEL_012.1, DLG::CANCEL_012.2, 465.0, 741.0, 24.0, vt);
    }

    /// [Difficulty] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_difficulty<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = crate::ui::DIFFICULTY_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt, PanelSkin::default());
            // ★ 2026-12-08 文字恢复（运行时原版字体光栅化）：区域标签/布局/翻棋。
            //   保留：8 个难度按钮皮肤（datah_207 原版蓝渐变 9patch）。
            for &(x0,y0,x1,y1) in crate::ui::DIFF_BTNS_ORIG.iter() {
                let (dx, dy, dw, dh) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255,255,255,255]);
            }
            let mut rows: Vec<(usize, f32, f32, f32, f32)> = (0..4usize)
                .map(|r| (r, 225.0, 527.0 + r as f32 * 75.0, 120.0, 46.0)).collect();
            rows.push((5, -9999.0, -9999.0, 1.0, 1.0)); // 哑行（行距已不依赖它，保留兼容）
            text_rows(t, Tex::DiffText, &rows, vt, None);
            for r in 0..4usize {
                let cy = 527.0 + r as f32 * 75.0;
                // 正向文字图集行 12=布局(原版282) / 11=翻棋(原版118)，字形宽高原版实测
                dlg_label(t, DLG::LAYOUT.0, DLG::LAYOUT.1, DLG::LAYOUT.2, 350.0, cy, 24.0, vt); // 布局
                dlg_label(t, DLG::FLIP.0, DLG::FLIP.1, DLG::FLIP.2, 495.0, cy, 24.0, vt); // 翻棋
            }
    }

    /// [ExitConfirm] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_exitconfirm<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            popup_shell(t, w, h, 135.0, 530.0, 450.0, 220.0, vt, PanelSkin::default());
            // ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_007 Ok/Cancel 均
            //   style="Button" 且无自定义 image → StyleSet Button 默认 image="btn.cfg" **蓝色**，
            //   退出/继续**同为蓝渐变**（旧 EXIT_BTN_STAY 走 BtnGray 系已作废 sound.png 误判，已纠正）。
            for (rect, skin) in &[
                (crate::ui::EXIT_BTN_QUIT, Tex::BtnNormal),
                (crate::ui::EXIT_BTN_STAY, Tex::BtnNormal),
            ] {
                let (rx,ry,rw,rh) = base_rect(vt, rect.x as f32, rect.y as f32, rect.w as f32, rect.h as f32);
                blit_9slice(t, *skin, rx,ry,rw,rh, 8,16,8,16, [255,255,255,255]);
            }
            // ★ 2026-12-08 文字恢复（运行时原版字体光栅化）：问句/确定/取消。
            let rows = [(0usize, 360.0f32, 593.0f32, 320.0f32, 46.0f32),
                        (4, -9999.0, -9999.0, 1.0, 1.0)];
            text_rows(t, Tex::ExitText, &rows, vt, None);
            dlg_label(t, DLG::OK_001.0, DLG::OK_001.1, DLG::OK_001.2, 255.0, 688.0, 24.0, vt); // 确定（原版）
            dlg_label(t, DLG::CANCEL_001.0, DLG::CANCEL_001.1, DLG::CANCEL_001.2, 465.0, 688.0, 24.0, vt); // 取消（原版）
    }

    /// [Game] 对局 UI（☰/↩ 图标 + stats 角标，从 build_scene 提函数，保序）。
pub(crate) fn popup_game<T: DrawTarget>(t: &mut T, vt: &ViewTransform, stats: Option<&crate::evt::EventCounter>) {
            let _ = stats; // 统计角标文字已删（自烘焙字形）；☰/↩ 图标位图保留（原版）。
            if let Some(&(_, iw, ih)) = super::atlas::texture_rgba(Tex::ImenHamburger) {
                let half = iw / 2; // 64（纹理切片宽）
                for (i, &(cx, cy)) in crate::render::coord::ICON_CENTERS_720.iter().enumerate() {
                    let iw = crate::render::coord::ICON_DRAW_W;
                    let ih2 = crate::render::coord::ICON_DRAW_H;
                    let (dx, dy, dw, dh) = base_rect(vt, cx - iw*0.5, cy - ih2*0.5, iw, ih2);
                    t.blit(Tex::ImenHamburger, (i * half as usize) as u32, 0, half, ih,
                           dx, dy, dw, dh, [255,255,255,255]);
                }
            }
    }

    /// [Replay] 复盘覆盖层（从 build_scene 提函数，保序）。
    ///   ★ 2026-12-07 用户"你自己画的UI全删除"：回放控制条为**无出处自绘**
    ///   （无对应 datah XML 独立弹窗），已移除——复盘现在仅显示走子动画语义（无控制条）。
pub(crate) fn popup_replay<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                  board: Option<&crate::state::State>) {
            // t 借而不 move（`&*t`）：保留 DrawTarget 参数签名兼容，且让判据的"回流突变"
            // （把控制条 fill 加回来）能编译——否则 `let _ = (t,..)` move 会让回流突变编译失败，
            // 判据失去可杀伤性（判据 popup_replay_draws_nothing）。
            let _t = &*t;
            let _ = (_t, vt, board);
    }

    /// [Stats] 战况统计弹窗（从 build_scene 提函数，保序）。
pub(crate) fn popup_stats<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                 stats: Option<&crate::evt::EventCounter>) {
            let px = 150.0f32; let py = 450.0f32;
            popup_shell(t, w, h, px, py, 420.0, 380.0, vt, PanelSkin::default());
            // ★ 2026-12-07 用户"你自己画的UI全删除"：Info 数值框背景（t.fill 半透明深色自绘）
            //   无原版出处，已移除且不再恢复。仅保留原版皮肤（3 按钮 9patch）+ 原版字体文字。
            // ★ 2026-12-08 用户"我要的是原版出处"：文字恢复，图集=运行时原版字体光栅化。
            //   数值（蓝方/红方/步数/回合）用原版字体 data_029 光栅化（替代旧 7 段自绘 draw_number）。
            if let Some(st) = stats {
                let blue = st.by_code[crate::state::Ev::Move as usize]
                    + st.by_code[crate::state::Ev::Eat as usize];
                let red = st.by_code[crate::state::Ev::Bomb as usize]
                    + st.by_code[crate::state::Ev::Dead as usize];
                let flips = st.by_code[crate::state::Ev::Flip as usize];
                // 数值移到标签右侧（标签 cx=300，数值 x=410）
                for (v, y720) in [(blue, 560.0f32), (red, 620.0), (st.total, 680.0), (flips, 718.0)] {
                    if let Some((buf, bw, bh)) = super::text::render_string(&v.to_string(), 30, [255,255,255,255]) {
                        let (dx, dy, dw, dh) = base_rect(vt, px + 260.0, py + (y720 - 450.0) - 14.0, 90.0, 28.0);
                        // 等比缩放至目标高（数字宽按比例）
                        let scale = dh as f32 / bh as f32;
                        let dw_eff = (bw as f32 * scale) as usize;
                        t.blit_rgba(&buf, bw, bh, dx + (dw - dw_eff) / 2, dy, dw_eff, dh);
                    }
                }
            }
            // 3 按钮（原版真值局部 rect + 偏移）
            for (bx0, by0, bx1, by1) in [(25.0f32,295.0f32,135.0f32,355.0f32),
                                          (155.0,295.0,265.0,355.0),
                                          (285.0,295.0,395.0,355.0)] {
                let (a,b,cw,ch) = base_rect(vt, px+bx0, py+by0, bx1-bx0, by1-by0);
                blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
            }
            // ★ 4 数据标签（蓝方/红方/步数/回合）原版为运行时文本框，字串=原版 datah XML text=；
            //   行距现走常量 46（烘焙真值，图集 368/8=46）；哑行保留兼容但行距已不依赖它。
            let rows = [
                (1usize, 300.0f32, 560.0f32, 150.0f32, 46.0f32), // 蓝方
                (2, 300.0, 620.0, 150.0, 46.0), // 红方
                (3, 300.0, 680.0, 150.0, 46.0), // 步数
                (4, 300.0, 718.0, 150.0, 46.0), // 回合（上移避免与底部按钮重叠）
                (7, -9999.0, -9999.0, 1.0, 1.0), // 哑行（行距已不依赖它，保留兼容）
            ];
            text_rows(t, Tex::GameInfoText, &rows, vt, None);
            // 原版字：标题'对局信息'(新行24) + 3按钮 复盘(25)/删除(26)/返回(27)
            dlg_label(t, DLG::STATS_TITLE.0, DLG::STATS_TITLE.1, DLG::STATS_TITLE.2, 360.0, 473.0, 24.0, vt);
            dlg_label(t, DLG::REPLAY.0, DLG::REPLAY.1, DLG::REPLAY.2, 230.0, 775.0, 24.0, vt);
            dlg_label(t, DLG::DELETE.0, DLG::DELETE.1, DLG::DELETE.2, 360.0, 775.0, 24.0, vt);
            dlg_label(t, DLG::BACK.0, DLG::BACK.1, DLG::BACK.2, 490.0, 775.0, 24.0, vt);
    }
