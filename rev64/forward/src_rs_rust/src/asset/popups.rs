//! asset::popups — 弹窗覆盖层绘制域（从 asset/mod.rs 拆出，ROUND_重构）。
//! 9 个屏态弹窗（GameSet/Settings/IngameMenu/NewGame/Difficulty/ExitConfirm/Game/
//! Replay/Stats），每屏独立函数，由 build_scene 按【原顺序】调用（保绘制顺序语义）。
//!
//! ★ 2026-12-07 用户指令"你自己画的UI全删除"：
//!   移除全部**无原版出处自绘**元素（UI_SOURCE_TRACE §4 诚实边界）——
//!   ① 字体字形（自烘焙图集：text_rows/dlg_label/dlg_label_tex，全部文字绘制移除）
//!   ② 弹窗面板米色渐变（引擎自绘，dlg.png 纹理未解出）
//!   ③ Info 7 段数字（原版为系统字体 TransTextBox，Rust 无字体渲染）
//!   ④ 复盘回放控制条（无对应 datah XML）
//!   ☰ 菜单深色面板底（t.dim 自绘）一并移除。
//!   **保留**：全部有原版出处（S3 位图 / S2 cfg）的皮肤——按钮 BtnNormal/BtnGray
//!   （datah_207/209）、开关（btn.cfg）、滑轨（datah_241/242/244）、☰ 图标位图
//!   （imen_icons_atlas）、☰/↩ 图标（imen_hamburger_atlas）。
use crate::asset::{DrawTarget, Tex, blit_9slice, base_rect, popup_shell};
use crate::render::coord::ViewTransform;
// ★ 2026-12-07：EventCounter import 已删——popup_game/popup_stats 签名用全路径
//   crate::evt::EventCounter（删除自绘数字/标签后不再需要此别名）。
// ★ UI_DESIGN_SDD §2.3 ☰ 图标几何集中表（图标位图仍在，文字已删）
use crate::ui::token::ingame_menu as INM;

/// ★ UI_DESIGN_SDD §1.3 Toggle 组件原语（单一实现，P3 组件单一实现原则）。
///   开 = BtnNormal 蓝渐变（datah_207）/ 关 = BtnGray 灰（datah_209）。
///   ★ 2026-12-07 用户"你自己画的UI全删除"：状态字「开/关」为自烘焙字形，已移除；
///   按钮皮肤（原版 btn.cfg 出处）保留。
pub(crate) fn draw_toggle<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, on: bool) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    let skin = if on { Tex::BtnNormal } else { Tex::BtnGray };
    blit_9slice(t, skin, a, b, cw, ch, 8, 16, 8, 16, [255, 255, 255, 255]);
}

/// ★ UI_DESIGN_SDD §1.3 Slider 组件原语（单一实现）。音量滑轨 = **原版真纹理**：
///   轨道 = datah_242 灰胶囊（slider_shaft.png 未填充）/ 已填充 = datah_241 蓝胶囊 /
///   滑块 = datah_244 白圆（slider_thumb.png）。出处 = slider.cfg（datah_240/243 9patch 内边距）。
///   9patch 水平 (16,0,32,0)（顶/底 0 = 垂直不切，保留胶囊全高）；滑块固定 ch×ch 不拉伸。
///   滑块 x 按 vol_pct(0..100) 定位；无文字（原版 Slider 无 text）。
///   ★ 2026-12-07 UI 出处溯源：从"自绘灰条+白方块"改为原版真纹理（此前 slider.cfg 未解包，本轮定位 datah_240/243）。
pub(crate) fn draw_slider<T: DrawTarget>(t: &mut T, vt: &ViewTransform,
                                          x0: f32, y0: f32, x1: f32, y1: f32, vol_pct: u8) {
    let (a, b, cw, ch) = base_rect(vt, x0, y0, x1 - x0, y1 - y0);
    // 轨道：全宽灰胶囊（未填充）
    blit_9slice(t, Tex::SliderShaftGray, a, b, cw, ch, 16, 0, 32, 0, [255, 255, 255, 255]);
    let vol = (vol_pct.min(100)) as f32 / 100.0;
    let thumb_w = ch; // 白圆固定 ch×ch（纹理 48×48）
    let thumb_cx = a + ((cw.saturating_sub(thumb_w)) as f32 * vol) as usize;
    // 已填充段：从 a 到滑块中心，蓝胶囊
    let fill_end = thumb_cx + thumb_w / 2;
    if fill_end > a + 24 {
        blit_9slice(t, Tex::SliderShaftBlue, a, b, fill_end - a, ch, 16, 0, 32, 0, [255, 255, 255, 255]);
    }
    // 滑块：白圆固定 48×48（不拉伸）
    t.blit(Tex::SliderThumb, 0, 0, 48, 48, thumb_cx, b, thumb_w, ch, [255, 255, 255, 255]);
}

pub(crate) fn popup_gameset<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform,
                                           cfg: &[u8; 5]) {
            let p = &crate::ui::SETTINGS_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt);
            // ★ UI_DESIGN_SDD §1.3：4 规则开关（和棋/大本营/吃地雷/吃军旗）用 draw_toggle 单一实现
            //   （开=蓝渐变 / 关=灰，按 cfg[i] 状态）。
            //   4=确定(蓝) 5=取消(蓝，原版 datah_012 实证双蓝)。
            for (i, &(x0,y0,x1,y1)) in crate::ui::GAMESET_BTNS_ORIG.iter().enumerate() {
                if i < 4 {
                    draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, cfg[i] == 1);
                } else {
                    // ★ 原版 datah_012 实证：Ok **和 Cancel 都是蓝渐变**（采样 (69,161,230) 双蓝）。
                    let (a,b,cw,ch) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                    blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
                }
            }
            // ★ 2026-12-07：标题/标签/确定/取消文字（自烘焙字形）已删除——仅保留原版皮肤。
    }

    /// [Settings] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_settings<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = &crate::ui::SETTINGS_PANEL_ORIG;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt);
            // 5 控件：0=Sound 1=BtnSound 2=Volume 3=Ok 4=Cancel
            // ★ 2026-12-07：标题/标签/确定/取消文字（自烘焙字形）已删除。
            //   toggle（原版 btn.cfg 皮肤）/ slider（原版 datah_241/242/244 纹理）保留。
            for (i, &(x0,y0,x1,y1)) in crate::ui::SETTINGS_BTNS_ORIG.iter().enumerate() {
                match i {
                    0 => draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_sound_on()),
                    1 => draw_toggle(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_btn_sound_on()),
                    2 => draw_slider(t, vt, x0 as f32, y0 as f32, x1 as f32, y1 as f32, super::ui_volume()),
                    3 | 4 => {
                        // ★ 原版 datah_012 实证：确定 **和取消都蓝渐变**（采样 (69,161,230) 双蓝）。
                        let (a,b,cw,ch) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                        blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
                    }
                    _ => {}
                }
            }
    }

    /// [IngameMenu] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_ingamemenu<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            // ★ 2026-12-07 用户"你自己画的UI全删除"：
            //   ① 深色面板底（t.dim 自绘）已移除；② 8 项菜单文字（自烘焙字形）已移除。
            let _ = (w, h); // 面板底已删 → w/h 仅保留签名兼容（build_scene 调用不变）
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
    }

    /// [NewGame] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_newgame<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            popup_shell(t, w, h, 135.0, 482.0, 450.0, 315.0, vt);
            for (i, &(x0,y0,x1,y1)) in crate::ui::NEWGAME_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                if i == 1 { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
            }
            // ★ 2026-12-07：标题/玩法标签/确定/取消文字（自烘焙字形）已删除。
    }

    /// [Difficulty] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_difficulty<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            let p = crate::ui::DIFFICULTY_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, vt);
            // ★ 2026-12-07：区域标签/布局/翻棋文字（自烘焙字形）已删除。
            //   保留：8 个难度按钮皮肤（datah_207 原版蓝渐变 9patch）。
            for &(x0,y0,x1,y1) in crate::ui::DIFF_BTNS_ORIG.iter() {
                let (dx, dy, dw, dh) = base_rect(vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255,255,255,255]);
            }
    }

    /// [ExitConfirm] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
pub(crate) fn popup_exitconfirm<T: DrawTarget>(t: &mut T, w: usize, h: usize, vt: &ViewTransform) {
            popup_shell(t, w, h, 135.0, 530.0, 450.0, 220.0, vt);
            // 原版皮肤：退出(确定)=蓝渐变 / 继续(取消)=灰
            for (rect, skin) in &[
                (crate::ui::EXIT_BTN_QUIT, Tex::BtnNormal),
                (crate::ui::EXIT_BTN_STAY, Tex::BtnGray),
            ] {
                let (rx,ry,rw,rh) = base_rect(vt, rect.x as f32, rect.y as f32, rect.w as f32, rect.h as f32);
                blit_9slice(t, *skin, rx,ry,rw,rh, 8,16,8,16, [255,255,255,255]);
            }
            // ★ 2026-12-07：问句/确定/取消文字（自烘焙字形）已删除。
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
                                 _stats: Option<&crate::evt::EventCounter>) {
            let px = 150.0f32; let py = 450.0f32;
            popup_shell(t, w, h, px, py, 420.0, 380.0, vt);
            // ★ 2026-12-07 用户"你自己画的UI全删除"：
            //   ① Info 数值框背景（t.fill 半透明深色自绘）已移除；
            //   ② Info 7 段数字（draw_number 自绘，原版为系统字体 TransTextBox）已移除；
            //   ③ 4 数据标签/标题/3 按钮文字（自烘焙字形）已移除。
            //   保留：3 个按钮皮肤（datah_207 原版蓝渐变 9patch）。
            //   ★ _stats 不再读取（数值已删）；参数保留签名稳定，下划线前缀=有意不用。
            for (bx0, by0, bx1, by1) in [(25.0f32,295.0f32,135.0f32,355.0f32),
                                          (155.0,295.0,265.0,355.0),
                                          (285.0,295.0,395.0,355.0)] {
                let (a,b,cw,ch) = base_rect(vt, px+bx0, py+by0, bx1-bx0, by1-by0);
                blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
            }
    }
