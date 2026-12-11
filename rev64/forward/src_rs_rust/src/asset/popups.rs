//! asset::popups — 弹窗覆盖层绘制域（从 asset/mod.rs 拆出，ROUND_重构）。
//! 9 个屏态弹窗（GameSet/Settings/IngameMenu/NewGame/Difficulty/ExitConfirm/Game/
//! Replay/Stats），每屏独立函数，由 build_scene 按【原顺序】调用（保绘制顺序语义）。
//!
//! ★ 2026-12-07 用户指令"你自己画的UI全删除"：
//!   移除全部**无原版出处自绘**元素（UI_SOURCE_TRACE §4 诚实边界）——
//!   ① 字体字形（自烘焙图集：text_rows/dlg_label/dlg_label_tex，全部文字绘制移除）
//!   ② 弹窗面板米色渐变（引擎自绘，dlg.png 纹理未解出）——★ 2026-12-08 已按资源证据恢复：
//!      `style="Dialog"` → dlg.cfg → dlg.png 浅灰渐变（datah_216），`image="popup.cfg"` → 深色半透明
//!   ③ Info 7 段数字（原版为系统字体 TransTextBox，Rust 无字体渲染）
//!   ④ 复盘回放控制条（无对应 datah XML）
//!   ☰ 菜单深色面板底（t.dim 自绘）一并移除。
//!   **保留**：全部有原版出处（S3 位图 / S2 cfg）的皮肤——按钮 BtnNormal
//!   （datah_207/209）、开关（btn.cfg）、滑轨（datah_241/242/244）、☰ 图标位图
//!   （imen_icons_atlas）、☰/↩ 图标（imen_hamburger_atlas）。
use crate::asset::{DrawTarget, Tex, blit_9slice, base_rect, dlg_label, dlg_label_black, text_rows, draw_centered_text, draw_centered_text_colored, draw_text_at, popup_shell, PanelSkin};
use crate::render::coord::ViewTransform;
// ★ 2026-12-07：EventCounter import 已删——popup_game/popup_stats 签名用全路径
//   crate::evt::EventCounter（删除自绘数字/标签后不再需要此别名）。
// ★ UI_DESIGN_SDD §2.3 ☰ 图标几何集中表（图标位图仍在，文字已删）
use crate::ui::token::dlg_rows as DLG;
use crate::ui::token::ingame_menu as INM;

/// ★ UI_DESIGN_SDD §1.3 设置项组件原语（单一实现，P3 组件单一实现原则）。
///
/// ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"追查中**重新读 datah XML**，纠正类型误判：
/// `datah_001`（声音设置）的 `Sound`/`BtnSound` 与 `datah_012`（游戏设置）的 `Draw`/`Command`/
/// `BingLei`/`BingQi` **全部 `style="Button"`**（200×60 / 210×60），**不是开关（Toggle）**。
/// 原版即蓝按钮（StyleSet `Button` 默认 `image="btn.cfg"` 蓝渐变），点击切换并动态显示
/// 「开/关」状态字（StyleSet `Button` 默认 `color="white"`，引擎居中）。
/// 旧实现画"平坦灰方块 + 状态字"（依据已作废的自渲染 `sound.png`），已纠正为蓝按钮。
pub(crate) fn draw_toggle<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, on: bool) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    // 皮肤 = BtnNormal（btn.cfg 蓝渐变 96,179,241→10,85,164；@900 实测 (33,130,203)）
    blit_9slice(t, Tex::BtnNormal, a, b, cw, ch, 8, 16, 8, 16, [255, 255, 255, 255]);
    // 状态字「开/关」= 原版字体 data_029 光栅化 + 白色（StyleSet Button color="white"），**居中**。
    //   ★ 旧实现按已作废 sound.png 实测"左偏 23px"——无第一手依据，回退为引擎默认居中。
    let label = if on { "开" } else { "关" };
    if let Some((buf, bw, bh)) = super::text::render_string(label, 22, [255, 255, 255, 255]) {
        let cx = (x0 + x1) * 0.5;
        let cy = (y0 + y1) * 0.5;
        let target_h = crate::ui::token::metrics::TOGGLE_TEXT_H;
        let scale = target_h / bh as f32;
        let dw = (bw as f32 * scale).max(1.0) as usize;
        let dh = target_h.max(1.0) as usize;
        let (vx, vy) = vt.to_view(cx, cy);
        let dx = (vx - dw as f32 * 0.5).max(0.0) as usize;
        let dy = (vy - dh as f32 * 0.5).max(0.0) as usize;
        t.blit_rgba(&buf, bw, bh, dx, dy, dw, dh);
    }
}

/// ★ UI_DESIGN_SDD §1.3 Slider 组件原语（单一实现）。
///
/// ★ 2026-12-08 按原版纹理重建（替代已作废的 `sound.png`"平坦灰轨道 + 低/中/高电平字"）：
/// - **轨道** = `slider.cfg`（`datah_240` = `slider_shaft.png,16,0,32,48`）→ 纹理 `datah_241`
///   **蓝横条**（alpha 遮罩：实心区 36×16 居中，四角透明）；9patch 两端各留 6px 圆头、
///   中间 36px 横向拉伸成轨道长（纵向 16px 不缩放，与轨道高一致）。
/// - **滑块** = `slider_thumb.png`（`datah_243` = `0,0,48,48` → 不拉伸）→ 纹理 `datah_244`
///   **不透明白圆** (202,202,202)，48×48 原尺寸，中心 = 音量百分比位置。
/// - 旧实现的「低/中/高」电平白字**唯一依据是已作废的 sound.png**，无第一手资源出处 → 已移除。
pub(crate) fn draw_slider<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, vol_pct: u8) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    // ① 轨道：蓝胶囊横条横向 9patch 拉伸（两端 6px 圆头固定，中段拉伸；纵向不缩放）
    blit_9slice(t, Tex::SliderShaftBlue, a, b, cw, ch, 6, 16, 6, 16, [255, 255, 255, 255]);
    // ② 滑块：白圆，边长 = 轨道高（与 datah_243 `0,0,48,48` 不拉伸语义一致），中心 @ vol% 位置
    //   ★ 原版 Slider 语义：滑块中心约束在轨道内（vol=0 → 左缘内缩半径；vol=100 → 右缘内缩半径），
    //   否则端点时白圆会溢出轨道。
    //   ★ 2026-12-09：中心位置走 `ui::btn_hit::slider_thumb_cx`（画与触摸命中同一真值，
    //   防"看到的滑块位置"与"点到的音量"漂移）。
    let th = (ch as f32).min(48.0);
    let cx = crate::ui::slider_thumb_cx(x0, x1, y1 - y0, vol_pct);
    let cy = (y0 + y1) * 0.5;
    // 滑块按 view 像素尺寸 th 绘制，中心 = 720 基准位置经 ViewTransform 变换（坐标系不混用）
    let (vcx, vcy) = vt.to_view(cx, cy);
    let sx = (vcx - th * 0.5).max(0.0) as usize;
    let sy = (vcy - th * 0.5).max(0.0) as usize;
    t.blit(Tex::SliderThumb, 0, 0, 48, 48, sx, sy, th as usize, th as usize, [255, 255, 255, 255]);
}

pub(crate) fn popup_gameset<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                           cfg: &[u8; 5]) {
            let p = &crate::ui::SETTINGS_PANEL;
            // ★ 2026-12-08 资源证据定案（用户"自己分析 APK"）：datah_012 style="Dialog" 无 image 覆盖
            //   → StyleSet Dialog image="dlg.cfg" → dlg.png **浅灰渐变**。旧"深色面板+白字"系已作废
            //   sound.png 误判 + "白字可读性"推断，撤销。
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt,
                        PanelSkin::Dialog);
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
            //   ★ 2026-12-08 浅灰面板（dlg.cfg）上：Title color="black" → 染黑；标签 color="white"
            //     → 白字 + 黑描边（TransLabel 惯例，白字浅灰上可读）。
            //   标题（黑，无描边）
            // ★ 2026-12-10 文字位置全部从 XML ×1.5 几何派生（不再手抄坐标）：
            //   标题 XML 55,10-440,50；标签 XML 30,90-155,120（每行 +75）；确定/取消 = 按钮中心。
            let ox = p.x as f32;
            let oy = p.y as f32;
            text_rows(t, Tex::GameSetText,
                      &[(0usize, ox + 82.5, oy + 15.0, 660.0, 60.0)],
                      vt, None, [0, 0, 0, 255], false);
            // 4 冒号标签（白 + 黑描边，右缘 = XML 155×1.5 = ox+232.5，行中心 = (90+120)/2×1.5）
            let mut label_rows = Vec::new();
            for r in 0..4usize {
                let cy = oy + (105.0 + r as f32 * 75.0) * 1.5;
                label_rows.push((r + 1, ox + 82.5, cy - 30.0, 210.0, 60.0));
            }
            text_rows(t, Tex::GameSetText, &label_rows, vt, None, [255, 255, 255, 255], true);
            // 确定/取消按钮文字（原版共用图集行 9=确定 / 10=取消），居中于按钮
            let ok = crate::ui::GAMESET_BTNS_ORIG[4];
            let ca = crate::ui::GAMESET_BTNS_ORIG[5];
            dlg_label(t, DLG::OK_012.0, DLG::OK_012.1, DLG::OK_012.2,
                      (ok.0 + ok.2) as f32 / 2.0, (ok.1 + ok.3) as f32 / 2.0, 30.0, vt);
            dlg_label(t, DLG::CANCEL_012.0, DLG::CANCEL_012.1, DLG::CANCEL_012.2,
                      (ca.0 + ca.2) as f32 / 2.0, (ca.1 + ca.3) as f32 / 2.0, 30.0, vt);
            // ★ 2026-12-10 声音设置入口（S5 自设计，UI_SOURCE_TRACE §4.5）：datah_012 无此控件、
            //   原版入口未知。放在弹窗内、面板下方 (240,895)-(480,955)（不占主菜单原版画面）。
            let (sx, sy, sw, sh) = base_rect(vt, 240.0, 895.0, 240.0, 60.0);
            blit_9slice(t, Tex::BtnNormal, sx, sy, sw, sh, 8, 16, 8, 16, [255, 255, 255, 255]);
            draw_centered_text(t, "声音设置", sx, sy, sw, sh, 30);
    }

    /// [Settings] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_settings<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = &crate::ui::SETTINGS_PANEL_ORIG;
            // ★ 2026-12-08 资源证据定案（用户"自己分析 APK"）：datah_001 style="Dialog" 无 image 覆盖
            //   → StyleSet Dialog image="dlg.cfg" → dlg.png **浅灰渐变**。旧"深色面板+白字"系已作废
            //   sound.png 误判 + "白字可读性"推断，撤销（见 UI_SOURCE_TRACE §4.5）。
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt,
                        PanelSkin::Dialog);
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
            // ★ 2026-12-08 浅灰面板（dlg.cfg）上：Title color="black" → 染黑；标签 color="white"
            //   → 白字 + 黑描边（TransLabel 惯例，白字浅灰上可读）。
            // 标题（黑，无描边）
            // ★ 2026-12-10 文字位置从 XML ×1.5 几何派生（480 基准；不再手抄坐标）：
            //   标题 XML 55,10-440,50；标签 XML 40,90 / 40,165 / 40,240（高 30，左对齐）；
            //   确定/取消 = 按钮中心（XML Button 无自定义对齐 → 引擎居中）。
            let ox = p.x as f32;
            let oy = p.y as f32;
            text_rows(t, Tex::SoundText, &[
                (0usize, ox + 82.5, oy + 15.0, 660.0, 60.0), // 标题
            ], vt, Some(40), [0, 0, 0, 255], false);
            // 3 冒号标签（白 + 黑描边），左缘 XML 40×1.5，行中心 (90+30/2) 等 ×1.5
            text_rows(t, Tex::SoundText, &[
                (1, ox + 60.0, oy + 90.0 * 1.5, 210.0, 45.0), // 静音模式:
                (2, ox + 60.0, oy + 165.0 * 1.5, 210.0, 45.0), // 按键声音:
                (3, ox + 60.0, oy + 240.0 * 1.5, 172.5, 45.0),  // 音量:
            ], vt, Some(40), [255, 255, 255, 255], true); // 行距 40（sound 图集 4 行）
            let ok = crate::ui::SETTINGS_BTNS_ORIG[3];
            let ca = crate::ui::SETTINGS_BTNS_ORIG[4];
            dlg_label(t, DLG::OK_001.0, DLG::OK_001.1, DLG::OK_001.2,
                      (ok.0 + ok.2) as f32 / 2.0, (ok.1 + ok.3) as f32 / 2.0, 30.0, vt);
            dlg_label(t, DLG::CANCEL_001.0, DLG::CANCEL_001.1, DLG::CANCEL_001.2,
                      (ca.0 + ca.2) as f32 / 2.0, (ca.1 + ca.3) as f32 / 2.0, 30.0, vt);
    }

    /// [IngameMenu] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_ingamemenu<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let _ = (w, h); // 签名兼容（面板底/图标/文字走 720 基准 PANEL_RECT_720，不用画布 w/h）
            // ★ 2026-12-08 用户"菜单相关的背景都没有了？"实锤：原版 ☰ 菜单深色面板底
            //   = orig_ingame_menu.png 截图（P5）+ 采样（面板内 (22,31,0)/边框 (105,105,105)，
            //   P2）→ **有原版出处，已恢复**。旧实现 t.dim(panel,55,255)（≈0.78 压暗=深色半透明，
            //   透出棋盘微光，与原版截图一致）。2026-12-07 曾误删，2026-12-08 按"我要的是原版出处"恢复。
            let (dx0, dy0, dw0, dh0) = base_rect(vt, INM::PANEL_RECT_720.0, INM::PANEL_RECT_720.1, INM::PANEL_RECT_720.2, INM::PANEL_RECT_720.3);
            // ★ 2026-12-11：datah_006 显式 image="popup.cfg" → 原版 popup.png（data_115）9patch，
            //   不再用自绘 t.dim 平坦遮罩。
            blit_9slice(t, Tex::PopupPanel, dx0, dy0, dw0, dh0, 8, 8, 16, 16, [255, 255, 255, 255]);
            // ★ 2026-12-11：8 图标改为原版位图（spak_res 原版 PNG 组合图集），
            //   几何沿用 orig_ingame_menu 模板匹配实测（ICON_CX_720/ICON_TOP_720/ICON_DRAW_W/H）。
            for i in 0..8usize {
                let (ix, iy, iw, ih) = base_rect(
                    vt,
                    INM::ICON_CX_720[i] - INM::ICON_DRAW_W / 2.0,
                    INM::ICON_TOP_720[i],
                    INM::ICON_DRAW_W,
                    INM::ICON_DRAW_H,
                );
                t.blit(Tex::ImenIcons, ((i % 4) * 110) as u32, ((i / 4) * 100) as u32, 110, 100,
                       ix, iy, iw, ih, [255, 255, 255, 255]);
            }
            // ★ 用户 2026-11-24：☰菜单 8 项文字用原版共用图集（运行时原版字体光栅化）。
            //   每项字形宽高按原版实测；中心 y 逐项实测（TEXT_CY_720）。
            for i in 0..8usize {
                // ★ 2026-12-10：文字中心用实测值（≠ 图标中心，见 TEXT_CX_720 注释）
                let cx = INM::TEXT_CX_720[i];
                let cy = INM::TEXT_CY_720[i];
                let (atlas_row, wpx, hpx) = DLG::INGAME_MENU_8[i];
                dlg_label(t, atlas_row, wpx, hpx, cx, cy, 30.4, vt);
            }
    }

    /// 终局提示弹窗 = **原版 datah_078**（450×220 Dialog：Title「提示」+ Msg + 新局/复盘/关闭）。
    ///   ★ 2026-12-11：替代旧自绘彩色色带 + 绿色"再来一局"块（无原版出处，用户"其它UI还有问题"）。
    ///   几何逐控件取自 XML；皮肤 = StyleSet Dialog（dlg.png 原版 9patch）；文字 = 原版字体。
pub(crate) fn popup_gameover<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                            winner: crate::state::Winner) {
            popup_shell(t, w, h, 135.0, 530.0, 450.0, 220.0, vt, PanelSkin::default());
            // Title「提示」rect 55,10,440,50（x0,y0,x1,y1）color=black
            draw_centered_text(t, "提示", 190, 540, 385, 40, 30);
            // Msg rect 30,80,420,120 → (165,610,390,40)：胜方结果（原版字体）
            let msg = match winner {
                crate::state::Winner::Blue => "蓝方胜",
                crate::state::Winner::Red => "红方胜",
                _ => "和棋",
            };
            draw_centered_text(t, msg, 165, 610, 390, 40, 38);
            // 3 按钮：原版 Button 皮肤（btn.cfg 蓝渐变）+ XML rect（x0,y0,x1,y1）+ 原版文字
            for (k, label) in ["新局", "复盘", "关闭"].iter().enumerate() {
                let (dx, dy, dw, dh) = base_rect(vt, 135.0 + 25.0 + k as f32 * 140.0, 530.0 + 135.0, 120.0, 60.0);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255, 255, 255, 255]);
                draw_centered_text(t, label, dx, dy, dw, dh, 28);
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
            //   ★ 2026-12-08 浅灰面板（dlg.cfg）上：Title color="black" → 染黑；标签/值 color="white"
            //     → 白字 + 黑描边。
            // 标题（黑）
            text_rows(t, Tex::NewGameText, &[(0usize, 360.0f32, 508.0f32, 200.0f32, 46.0f32)],
                      vt, None, [0, 0, 0, 255], false);
            // 玩法/明暗棋标签 + 布局明棋/翻棋暗棋值（白 + 黑描边）
            text_rows(t, Tex::NewGameText, &[
                (1, 230.0, 563.0, 130.0, 46.0), (2, 230.0, 638.0, 130.0, 46.0),
                (3, 455.0, 580.0, 200.0, 46.0), (4, 455.0, 655.0, 200.0, 46.0),
            ], vt, None, [255, 255, 255, 255], true);
            // 确定/取消按钮文字（原版共用图集行 9=确定 / 10=取消）
            dlg_label(t, DLG::OK_012.0, DLG::OK_012.1, DLG::OK_012.2, 255.0, 741.0, 24.0, vt);
            dlg_label(t, DLG::CANCEL_012.0, DLG::CANCEL_012.1, DLG::CANCEL_012.2, 465.0, 741.0, 24.0, vt);
    }

    /// [Difficulty] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_difficulty<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = crate::ui::DIFFICULTY_PANEL;
            // ★ 2026-12-08 datah_041 style=BackDlg image=popup.cfg（显式覆盖）→ popup.cfg 深色半透明。
            //   不是 style="Dialog" 默认（dlg.cfg 浅灰），显式 Dark。
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt, PanelSkin::Dark);
            // ★ 2026-12-08 文字恢复（运行时原版字体光栅化）：区域标签/布局/翻棋。
            //   保留：8 个难度按钮皮肤（datah_207 原版蓝渐变 9patch）。
            for &(x0,y0,x1,y1) in crate::ui::DIFF_BTNS_ORIG.iter() {
                let (dx, dy, dw, dh) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255,255,255,255]);
            }
            let mut rows: Vec<(usize, f32, f32, f32, f32)> = (0..4usize)
                .map(|r| (r, 225.0, 527.0 + r as f32 * 75.0, 120.0, 46.0)).collect();
            rows.push((5, -9999.0, -9999.0, 1.0, 1.0)); // 哑行（行距已不依赖它，保留兼容）
            // 难度是 popup.cfg 深色面板 → 白字无描边（深底上可读）
            text_rows(t, Tex::DiffText, &rows, vt, None, [255, 255, 255, 255], false);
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
            //   ★ 2026-12-08 浅灰面板（dlg.cfg）上：问句 color="black" → 染黑。
            text_rows(t, Tex::ExitText, &[(0usize, 360.0f32, 593.0f32, 320.0f32, 46.0f32)],
                      vt, None, [0, 0, 0, 255], false);
            dlg_label(t, DLG::OK_001.0, DLG::OK_001.1, DLG::OK_001.2, 255.0, 688.0, 24.0, vt); // 确定（原版）
            dlg_label(t, DLG::CANCEL_001.0, DLG::CANCEL_001.1, DLG::CANCEL_001.2, 465.0, 688.0, 24.0, vt); // 取消（原版）
    }

    /// [Game] 对局 UI（☰/↩ 图标 + stats 角标，从 build_scene 提函数，保序）。
pub(crate) fn popup_game<T: DrawTarget>(t: &mut T, vt: &ViewTransform, _stats: Option<&crate::evt::EventCounter>) {
            // ★ 2026-12-11：☰/↩ 恢复（用户"☰ 这不显示了"实锤）。图集 = 原版截图裁剪（S3 派生，
            //   原版引擎以线条绘制、spak_res 无独立位图），几何 = 原版实测中心 + 半径 35。
            for (k, &(cx, cy)) in crate::render::coord::ICON_CENTERS_720.iter().enumerate() {
                let r = crate::render::coord::ICON_R;
                let (dx, dy, dw, dh) = base_rect(vt, cx - r, cy - r, r * 2.0, r * 2.0);
                t.blit(Tex::ImenHamburger, (k as u32) * 64, 0, 64, 64,
                       dx, dy, dw, dh, [255, 255, 255, 255]);
            }
    }

    /// [Replay] 复盘覆盖层（从 build_scene 提函数，保序）。
    ///   ★ 2026-12-09 复盘控制条恢复（datah_107 原版真值）：
    ///   `<Window style="BackDlg" rect="10,705,w460,h60">` + 5 个 `style="Button"`：
    ///   菜单(0,0,w84,60)/回退(94,0)/前进(188,0)/跳转(282,0)/返回(376,0)，
    ///   即绝对 x=10/104/198/292/386，y=705-765（720 基准）——与 jni/touch.rs 的命中区一致
    ///   （此前触摸逻辑在、渲染被删 → 用户点的是看不见的按钮）。
    ///   BackDlg = `style="Dialog" image=""` → 无面板底；按钮走 StyleSet Button（btn.cfg 蓝渐变）；
    ///   文字=原版字体运行时光栅化（白字黑描边）。
pub(crate) fn popup_replay<T: DrawTarget>(t: &mut T, vt: &ViewTransform) {
            // ★ 2026-12-09 复盘进度（datah_111 原版真值）：
            //   `<Window style="Dialog" rect="10,635,w460,h88" image="popup.cfg">`
            //   + `CurMov` EditLabel (15,22,65,h45) + `Move` Slider (75,20,445,h48)。
            //   显式 image="popup.cfg" → 深色半透明面板（无全屏 dim，非模态外壳）。
            //   （datah_076 是同一内容的居中变体，用于其它屏；复盘屏用 datah_111 的 (10,635)。）
            //   ★ 层叠：datah_111 面板底缘 635+88=723 与 datah_107 按钮条顶 705 在原版几何上
            //     重叠 18px → 先画进度面板、后画按钮条（按钮在上，不被面板盖住）。
            if let Some((cur, count)) = super::replay_progress() {
                if count > 0 {
                    let (px, py, pw, ph) = base_rect(vt, 10.0, 635.0, 460.0, 88.0);
                    // datah_111 显式 image="popup.cfg" → 原版 popup.png 9patch。
                    blit_9slice(t, Tex::PopupPanel, px, py, pw, ph, 8, 8, 16, 16, [255, 255, 255, 255]);
                    // 步数（原版字体，CurMov 区居中）
                    let (mx, my, mw, mh) = base_rect(vt, 25.0, 657.0, 65.0, 45.0);
                    draw_centered_text(t, &cur.to_string(), mx, my, mw, mh, 26);
                    // 滑轨（与触摸同一映射：slider_thumb_cx）
                    let pct = ((cur.max(0) * 100) / count.max(1)) as u8;
                    draw_slider(t, vt, 85.0, 655.0, 530.0, 703.0, pct.min(100));
                }
            }
            const LABELS: [&str; 5] = ["菜单", "回退", "前进", "跳转", "返回"];
            for (k, &label) in LABELS.iter().enumerate() {
                let x0 = 10.0 + k as f32 * 94.0;
                let (dx, dy, dw, dh) = base_rect(vt, x0, 705.0, 84.0, 60.0);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255, 255, 255, 255]);
                draw_centered_text(t, label, dx, dy, dw, dh, 30);
            }
    }

    /// [Setup] 布阵编辑按钮条（datah_101 原版真值）：
    ///   `<Window style="BackDlg" rect="10,705,w460,h60" image="">` + 4 Button 84×60：
    ///   布局(0,0)/出征(94,0)/取消(188,0)/返回(376,0) → 绝对 x=10/104/198/292/386，y=705-765。
    ///   4 按钮全实现：布局 → datah_020 布局管理；出征/取消/返回见 touch。
    pub(crate) fn popup_setup_bar<T: DrawTarget>(t: &mut T, vt: &ViewTransform) {
            // 注意原版 x 值：布局 0 / 出征 94 / 取消 188 / 返回 **376**（不是 282，中间有间隙）。
            for (x0, label) in [(0.0f32, "布局"), (94.0, "出征"), (188.0, "取消"), (376.0, "返回")] {
                let (dx, dy, dw, dh) = base_rect(vt, 10.0 + x0, 705.0, 84.0, 60.0);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255, 255, 255, 255]);
                draw_centered_text(t, label, dx, dy, dw, dh, 30);
            }
    }

    /// [Layout] 布局管理（datah_020 原版真值）：
    ///   `<Window style="Dialog" rect="0,0,400,535" center="true" modal="true">`（dlg.cfg 浅灰）
    ///   + Title 保存布局（TransLabel black）+ ListBox (20,75,380,440)
    ///   + 保存(15,455,100,515)/改名(110,455,195,515)/删除(205,455,290,515)/关闭(300,455,385,515)。
    ///
    ///   本轮实现：列表 + 保存/载入/删除/关闭。
    ///   「改名」需文本输入框（原版此 XML 无输入控件）→ 该槽位改为「载入」，如实登记于 UI_COMPARE。
    pub(crate) fn popup_layout<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let (px, py) = (160.0f32, 372.5f32); // (720-400)/2, (1280-535)/2
            popup_shell(t, w, h, px, py, 400.0, 535.0, vt, PanelSkin::Dialog);
            // 标题（黑字）
            let (tx, ty, tw, th) = base_rect(vt, px + 55.0, py + 10.0, 390.0, 40.0);
            draw_centered_text_colored(t, "保存布局", tx, ty, tw, th, 30, [0, 0, 0, 255]);
            // 列表（LayoutStore 快照）：行高 32，最多 13 行；选中行高亮
            let (lx, ly) = (px + 20.0, py + 75.0);
            let (ll, sel) = super::layout_snap();
            const ROW_H: usize = 32;
            let max_rows = (440 / ROW_H).min(ll.len());
            for (i, name) in ll.iter().take(max_rows).enumerate() {
                let (rx, ry, rw, rh) = base_rect(vt, lx, ly + (i * ROW_H) as f32, 360.0, ROW_H as f32);
                if sel == Some(i) {
                    // 选中行高亮（设计决定：ListBox 选中样式未在 XML 定义，用半透明蓝）
                    // 选中行 = 原版按下态按钮皮肤（btn1.cfg → datah_208），不用自绘色块。
                    blit_9slice(t, Tex::BtnPressed, rx, ry, rw, rh, 8, 16, 8, 16, [255, 255, 255, 255]);
                }
                draw_text_at(t, name, vt, lx + 8.0, ly + 4.0 + (i * ROW_H) as f32, 22,
                             [255, 255, 255, 255], true);
            }
            // 4 按钮：保存/载入/删除/关闭（载入占用原「改名」槽位）
            for (x0, label) in [(15.0f32, "保存"), (110.0, "载入"), (205.0, "删除"), (300.0, "关闭")] {
                let (dx, dy, dw, dh) = base_rect(vt, px + x0, py + 455.0, 85.0, 60.0);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255, 255, 255, 255]);
                draw_centered_text(t, label, dx, dy, dw, dh, 28);
            }
    }

    /// [GameRules] 游戏规则正文（datah_079 原版真值）：
    ///   `<Window style="Dialog" rect="c-220,c-275,c220,c340" center="false" modal="true">`
    ///   → 440×615 面板（720 基准 140..580 / 365..980）；
    ///   Title `游戏规则`（TransLabel color="black"）位于 55,10,440,50；
    ///   Rule = TransTextBox 30,80,410,515（正文=原版规则原文，分页显示）；
    ///   Ok Button 130,535,310,595（确定）。
    ///   分页：点正文区翻下一页（页号 Ui::rules_page → 渲染快照 FX_RULES_PAGE）。
    pub(crate) fn popup_rules<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                             flip: bool) {
            popup_shell(t, w, h, 140.0, 365.0, 440.0, 615.0, vt, PanelSkin::Dialog);
            // 标题（原版 Title color="black" → 黑字，无描边）
            let (tx, ty, tw, th) = base_rect(vt, 195.0, 375.0, 385.0, 40.0);
            draw_centered_text_colored(t, "游戏规则", tx, ty, tw, th, 30, [0, 0, 0, 255]);
            // 正文（分页；白字 + 黑描边，浅灰面板上可读）
            let page = super::ui_rules_page();
            for (i, line) in crate::ui::rules_page_lines(flip, page).iter().enumerate() {
                draw_text_at(t, line, vt, 176.0, 452.0 + i as f32 * 28.0, 22,
                             [255, 255, 255, 255], true);
            }
            // 确定按钮（StyleSet Button → btn.cfg 蓝渐变）
            let (ox, oy, ow, oh) = base_rect(vt, 270.0, 900.0, 180.0, 60.0);
            blit_9slice(t, Tex::BtnNormal, ox, oy, ow, oh, 8, 16, 8, 16, [255, 255, 255, 255]);
            draw_centered_text(t, "确定", ox, oy, ow, oh, 30);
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
                // ★ 2026-12-08 资源证据：datah_050 `Info` = `TransTextBox`（无 color 覆盖）
                //   → StyleSet `TransTextBox color="white"` → **白字**，而面板 = dlg.cfg 浅灰
                //   → 白字必须带黑描边（TransLabel 惯例，+2,+2 偏移先画黑字形，与 text_rows
                //   shadow 同口径），否则白字在浅灰上不可读（ROUND_62 遗漏的缺陷）。
                for (v, y720) in [(blue, 560.0f32), (red, 620.0), (st.total, 680.0), (flips, 718.0)] {
                    let s = v.to_string();
                    let (dx, dy, dw, dh) = base_rect(vt, px + 260.0, py + (y720 - 450.0) - 14.0, 90.0, 28.0);
                    // 黑描边（先画 +2,+2 偏移黑字形）
                    if let Some((sbuf, sbw, sbh)) = super::text::render_string(&s, 30, [0, 0, 0, 255]) {
                        let scale = dh as f32 / sbh as f32;
                        let dw_eff = (sbw as f32 * scale) as usize;
                        t.blit_rgba(&sbuf, sbw, sbh, dx + (dw - dw_eff) / 2 + 2, dy + 2, dw_eff, dh);
                    }
                    // 白字本体（等比缩放至目标高，数字宽按比例）
                    if let Some((buf, bw, bh)) = super::text::render_string(&s, 30, [255, 255, 255, 255]) {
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
            //   ★ 2026-12-08 浅灰面板（dlg.cfg）上：标签 color="white" → 白字 + 黑描边。
            let rows = [
                (1usize, 300.0f32, 560.0f32, 150.0f32, 46.0f32), // 蓝方
                (2, 300.0, 620.0, 150.0, 46.0), // 红方
                (3, 300.0, 680.0, 150.0, 46.0), // 步数
                (4, 300.0, 718.0, 150.0, 46.0), // 回合（上移避免与底部按钮重叠）
                (7, -9999.0, -9999.0, 1.0, 1.0), // 哑行（行距已不依赖它，保留兼容）
            ];
            text_rows(t, Tex::GameInfoText, &rows, vt, None, [255, 255, 255, 255], true);
            // 原版字：标题'对局信息'(新行24，★ 2026-12-08 浅灰面板上染黑) + 3按钮 复盘(25)/删除(26)/返回(27)
            dlg_label_black(t, DLG::STATS_TITLE.0, DLG::STATS_TITLE.1, DLG::STATS_TITLE.2, 360.0, 473.0, 24.0, vt);
            dlg_label(t, DLG::REPLAY.0, DLG::REPLAY.1, DLG::REPLAY.2, 230.0, 775.0, 24.0, vt);
            dlg_label(t, DLG::DELETE.0, DLG::DELETE.1, DLG::DELETE.2, 360.0, 775.0, 24.0, vt);
            dlg_label(t, DLG::BACK.0, DLG::BACK.1, DLG::BACK.2, 490.0, 775.0, 24.0, vt);
    }
