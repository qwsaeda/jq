//! asset — 纯 Rust SPAK 原版资源解码（png crate）+ 场景描述（DrawTarget 单一真值）
//! 资源用 include_bytes! 编进 so（免运行时 assets I/O）。
//! ★ 重构（ROUND_重构）：拆 fx.rs（FX 视觉反馈域）+ move_anim.rs（走子动画域 + DrawTarget），
//!   渲染管线域（mod imp + build_scene）保本文件。glob re-export 保 asset::* API 不变。
mod fx;
mod move_anim;
#[allow(unused_imports)]
pub use fx::*; // FX 域（UiFx/set_ui_fx/FX_* 原子量渲染管线共享）
pub use move_anim::*; // 走子动画域 + DrawTarget + draw_glow_border（build_scene 调）
#[allow(unused_imports)]
use crate::asset::popups::*; // 弹窗覆盖层（保序调用，ROUND_重构）——lib 构建 popup_* 仅 tests 经此再导出，故 allow
mod atlas; // 图集解码域（texture_rgba/decode_png/CpuTarget，从 mod imp 拆出）
mod popups; // 弹窗覆盖层绘制域（从 mod imp 拆出）
mod text; // ★ 2026-12-08 文字光栅化域：原版字体 data_029 运行时直光栅化（替代自烘焙图集）
// ★ 正向开发规范（CODE_STYLE §13 / SPEC_HUMAN_PLAY §1）：
//   场景布局只有一份（build_scene），CPU 像素合成与 GPU render pass 都是 DrawTarget 的实现，
//   杜绝"画一套、GPU 另一套"漂移（旧版 CPU 合成与 wgpu 骨架各写一遍 = 渲染分叉根因）。
/// 主菜单文字图集切片元数据（业务真值）
/// 5 槽 = 人机/两人/联网/联机/四国；图集 136×214 竖排，每槽高 38
pub const MENU_TEXT_W: [u32; 5] = [136, 136, 66, 68, 134];
pub const MENU_TEXT_X: [u32; 5] = [0, 0, 35, 34, 1];
pub const MENU_TEXT_Y: [u32; 5] = [0, 44, 88, 132, 176];
pub const MENU_TEXT_H: u32 = 38;
pub const MENU_TEXT_IMG_W: u32 = 136;
pub const MENU_TEXT_IMG_H: u32 = 214;

/// 主菜单按钮矩形（720×1280 基准，原版真值）
/// 人机对战范围砍联网/联机/四国（SPEC_HUMAN_PLAY），只画 2 个有效按钮（与触摸命中 ui.rs 一致），
/// 避免画了点不动的"假按钮"。
// ★ 2026-12-10：改为直接从 ui 常量派生（单一真值）——旧手写副本在 ui 实测值更新后漂移，
//   被判据 menu_btns_match_touch_hit 抓住。
pub const MENU_BTNS: [(f32, f32, f32, f32); 2] = [
    (crate::ui::MENU_BTN_HUMAN.x as f32, crate::ui::MENU_BTN_HUMAN.y as f32,
     (crate::ui::MENU_BTN_HUMAN.x + crate::ui::MENU_BTN_HUMAN.w) as f32,
     (crate::ui::MENU_BTN_HUMAN.y + crate::ui::MENU_BTN_HUMAN.h) as f32),
    (crate::ui::MENU_BTN_TWOPLAYER.x as f32, crate::ui::MENU_BTN_TWOPLAYER.y as f32,
     (crate::ui::MENU_BTN_TWOPLAYER.x + crate::ui::MENU_BTN_TWOPLAYER.w) as f32,
     (crate::ui::MENU_BTN_TWOPLAYER.y + crate::ui::MENU_BTN_TWOPLAYER.h) as f32),
];
pub const MENU_BASE_W: f32 = 720.0;
pub const MENU_BASE_H: f32 = 1280.0;


// ★ 7 段数字段位表（SEG_DIGITS）已按用户 2026-12-07 指令删除：
//   "你自己画的UI全删除"——对局信息 Info 数值的 7 段数字是**无原版出处自绘**
//   （原版 Info 为运行时系统字体 TransTextBox，Rust 侧无字体渲染能力），按指令移除。

/// 场景用到的纹理资源（CPU/GPU 共用的逻辑名；GPU 据此上传对应 PNG 解码结果）
#[allow(dead_code)] // PieceBack/White 仅 GPU 路径构造（android-only）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tex {
    BoardBg,
    MenuBg,
    MenuBig,
    MenuSmall,
    House,
    /// 棋子正面图集（上传时按椭圆遮罩预处理）
    PieceFront,
    /// 棋子背面图集（上传时按方块 + 去底部 3px 分隔预处理）
    PieceBack,
    ImenIcons,
    ImenHamburger, // 对局态 ☰ 三横线 + ↩ 返回箭头真图标（imen_hamburger_atlas 128×64）
    DiffText,
    GameSetText,
    NewGameText,
    ExitText,
    SoundText,
    /// ★ 原版共用弹窗文字图集（dlg_batch_text.png 460×15000，行高 40）：
    ///   行2=Sound / 行3=BtnSound / 行4=Volume / 行5=确定 / 行6=取消（datah_001 声音设置 5 控件真值）
    DlgBatchText,
    GameInfoText, // datah_050 对局信息弹窗文字（标题+复盘/删除/返回）
    // ★ 原版 UI 位图皮肤（2026-11-23 接入，替代自绘纯色——用户"UI都是自己瞎画的"）：
    BtnNormal,   // datah_207 蓝渐变圆角按钮 9-patch (24×64)
    BtnPressed,  // datah_208 蓝渐变按下态 9-patch (24×64)
    BtnGray,     // datah_209 灰色圆角按钮 9-patch (24×64)
    PopupPanel,  // popup.png 原版弹窗面板 9-patch (320×80)（★ 2026-12-08 实锤：popup.png 实为彩色按钮，非面板）
    BtnColor2,   // btn_color2.png 4 块渐变圆角彩色按钮 (244×61, 每块61×61)
    /// ★ 原版音量滑轨真纹理（datah_241/242/244，出处 datah_240/243 slider.cfg 9patch 内边距）：
    ///   datah_241 蓝胶囊=已填充段 / datah_242 灰胶囊=未填充轨道 / datah_244 白圆=滑块手柄
    SliderShaftBlue, // datah_241 48×48 蓝胶囊（9patch 16,0,32,48）
    SliderShaftGray, // datah_242 48×48 灰胶囊（9patch 16,0,32,48）
    SliderThumb,     // datah_244 48×48 白圆（0,0,48,48 固定，不拉伸）
    /// 1×1 白色（用 tint 承载纯色矩形颜色）
    White,
}

mod imp {
    use super::{Tex, DrawTarget, CpuTarget}; // CpuTarget re-export from atlas.rs
    use super::popups::*; // 弹窗函数（保序调用，ROUND_重构）


    use crate::render::coord::ViewTransform;

    /// ★ ROUND_52d 合法落点提示（UI §5.4-4）：小圆点（可达空格）——菱形近似圆
    ///   （DrawTarget 只支持矩形 fill，GPU quad 显示列表无圆原语；菱形比方块更近"圆点"）。
    ///   2r+1 条水平条，宽度向上下线性收窄（菱形）。r = 点半径（px）。
    pub(crate) fn draw_dot<T: DrawTarget>(t: &mut T, cx: usize, cy: usize, r: usize, color: [u8; 4]) {
        if r == 0 { return; }
        for i in 0..(2 * r + 1) {
            let dy = i as i32 - r as i32; // -r..=r
            let w = (r as i32 - dy.abs()) as usize * 2 + 1; // 该行宽度（1..=2r+1）
            let x = cx.saturating_sub(w / 2);
            let y = cy.saturating_sub(r).saturating_add(i);
            t.fill(x, y, w, 1, color);
        }
    }

    /// ★ ROUND_52d 合法落点提示（UI §5.4-4）：敌格圆环——4 条薄边（同选中框样式），
    ///   围绕以 (cx,cy) 为中心、半径 r 的正方形边框。
    pub(crate) fn draw_ring<T: DrawTarget>(t: &mut T, cx: usize, cy: usize, r: usize, e: usize, color: [u8; 4]) {
        if r == 0 || e == 0 { return; }
        let x0 = cx.saturating_sub(r);
        let y0 = cy.saturating_sub(r);
        let side = r * 2;
        t.fill(x0, y0, side, e, color);
        t.fill(x0, y0 + side - e, side, e, color);
        t.fill(x0, y0, e, side, color);
        t.fill(x0 + side - e, y0, e, side, color);
    }

    /// ★ 原版 9-patch 九宫格拉伸（2026-11-23 接入原版按钮/面板皮肤，替代自绘纯色）。
    ///   把源图按 (l,t,r,b) 边距切 9 块：4 角原尺寸、4 边单轴拉伸、中心双轴拉伸。
    ///   原版按钮皮肤 datah_207/208/209 (24×64) 边距 = 左8/上16/右8/下16（中间 8×32）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn blit_9slice<T: DrawTarget>(t: &mut T, tex: Tex, dx: usize, dy: usize,
                                  dw: usize, dh: usize, l: u32, top: u32, r: u32, b: u32,
                                  tint: [u8; 4]) {
        let Some((_, sw, sh)) = super::atlas::texture_rgba(tex) else { return };
        let (sw, sh) = (*sw, *sh);
        let (l, top, r, b) = (l.min(sw/2), top.min(sh/2), r.min(sw/2), b.min(sh/2));
        let (src_mid_w, src_mid_h) = (sw - l - r, sh - top - b);
        let dst_mid_w = dw.saturating_sub((l + r) as usize).max(1);
        let dst_mid_h = dh.saturating_sub((top + b) as usize).max(1);
        // 源 9 区 (sx,sy,sw9,sh9) → 目标 9 区 (dx,dy,dw9,dh9)
        let cols_src = [(0u32, l), (l, src_mid_w), (l + src_mid_w, r)];
        let rows_src = [(0u32, top), (top, src_mid_h), (top + src_mid_h, b)];
        let cols_dst = [(0usize, l as usize), (l as usize, dst_mid_w), (l as usize + dst_mid_w, r as usize)];
        let rows_dst = [(0usize, top as usize), (top as usize, dst_mid_h), (top as usize + dst_mid_h, b as usize)];
        for (cy, (sy, sh9)) in rows_src.iter().enumerate() {
            for (cx, (sx, sw9)) in cols_src.iter().enumerate() {
                if *sw9 == 0 || *sh9 == 0 { continue; }
                let (ox, ow) = cols_dst[cx];
                let (oy, oh) = rows_dst[cy];
                t.blit(tex, *sx, *sy, *sw9, *sh9,
                       dx + ox, dy + oy, ow, oh, tint);
            }
        }
    }

    /// base(x,y,w,h) rect → 画布像素（唯一变换：720 基准等比 + letterbox，CODE_STYLE 正向真值）
    #[inline]
    pub(crate) fn base_rect(vt: &ViewTransform, x: f32, y: f32, w: f32, h: f32) -> (usize, usize, usize, usize) {
        let (vx, vy) = vt.to_view(x, y);
        (vx.max(0.0) as usize, vy.max(0.0) as usize,
         (w * vt.s).max(1.0) as usize, (h * vt.s).max(1.0) as usize)
    }

    // 弹窗文字：从 1 列×N 行 atlas 取指定行，按 720 基准矩形贴图（几何经 vt 统一变换）
    // ★ F-01 语义修正：rows 的 (cx,cy) 是 720 基准的【文字中心】，与原版 C
    //   文字中心语义（tx0=cx-tw*0.5）同源；内部换算成左上角
    //   再交给 base_rect。旧版把中心当左上角 → 文字整体右移 dw/2（Stats 标题≈110px）。
    // ★ 2026-12-08 用户"我要的是原版出处"：文字图集已改【运行时从原版字体 data_029 光栅化】
    //   （text::TextAtlasKind，替代自烘焙 PNG）。字形 = 原版字体（字节级一致实锤），
    //   字串 = 原版 datah XML text=。`wpx`/`hpx` = 该行字形像素宽高（原版图集实测）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dlg_label<T: DrawTarget>(t: &mut T, row: usize, wpx: usize, hpx: usize,
                                cx: f32, cy: f32, target_h: f32, vt: &ViewTransform) {
        dlg_label_tex(t, Tex::DlgBatchText, 28, row, 0, wpx, hpx, cx, cy, target_h, vt, [255, 255, 255, 255]);
    }

    /// ★ 2026-12-08 Dialog 浅灰面板（dlg.cfg）标题：Title `color="black"` → 染黑。
    ///   （白字图集经 tint [0,0,0,255] 染黑，CPU blit RGB 相乘，alpha 保留。）
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dlg_label_black<T: DrawTarget>(t: &mut T, row: usize, wpx: usize, hpx: usize,
                                cx: f32, cy: f32, target_h: f32, vt: &ViewTransform) {
        dlg_label_tex(t, Tex::DlgBatchText, 28, row, 0, wpx, hpx, cx, cy, target_h, vt, [0, 0, 0, 255]);
    }

    /// 从指定图集的指定行取单字（按真实行高 rh=tex_h/rows_total），用于跨图集复用原版字形。
    /// sx=字形在图集内的起始 x。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dlg_label_tex<T: DrawTarget>(t: &mut T, tex: Tex, rows_total: usize, row: usize,
                                    sx: u32, wpx: usize, hpx: usize, cx: f32, cy: f32,
                                    target_h: f32, vt: &ViewTransform, tint: [u8; 4]) {
        let Some((_, tw, th)) = super::atlas::texture_rgba(tex) else { return };
        let (tw, th) = (*tw as usize, *th as usize);
        if wpx == 0 || hpx == 0 || tw == 0 || th == 0 || rows_total == 0 { return; }
        let rh = th / rows_total;
        let sy0 = row * rh;
        if sy0 + rh > th || sx as usize + wpx > tw { return; }
        let scale = target_h / hpx as f32;
        let dw = wpx as f32 * scale;
        let (dx, dy, dw2, dh2) = base_rect(vt, cx - dw * 0.5, cy - target_h * 0.5, dw, target_h);
        t.blit(tex, sx, sy0 as u32, wpx as u32, rh as u32, dx, dy, dw2, dh2, tint);
    }

    /// ★ 图集文字行**标准行距**（46px，正向烘焙真值）。
    const ATLAS_ROW_STRIDE: usize = 46;

    /// 竖排文本图集（每行一行，按行号取）逐行贴到画布中心 (cx,cy)，贴图尺寸 (dw,dh)。
    /// rows: (图集行号, 中心x, 中心y, 宽, 高)；中心语义统一（F-01）。
    /// `rh`: 行距（像素）。None = 用标准行距 [ATLAS_ROW_STRIDE]（46，烘焙真值）；
    ///   个别图集行距不同（如 sound 图集 40）须显式传入。
    /// ★ 2026-12-08 Dialog 弹窗（dlg.cfg 浅灰面板）文字着色：`tint` 染字形（[0,0,0,255]=黑，
    ///   [255,255,255,255]=白）；`shadow`=黑描边（+2,+2 偏移先画黑字形再画 tint，白字浅灰上可读，
    ///   原版引擎 TransLabel 惯例）。深色面板（popup.cfg）用白字无 shadow（tint 白 + shadow=false）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn text_rows<T: DrawTarget>(t: &mut T, tex: Tex,
                                 rows: &[(usize, f32, f32, f32, f32)], vt: &ViewTransform,
                                 rh: Option<usize>, tint: [u8; 4], shadow: bool) {
        let (tex_w, tex_h) = match super::atlas::texture_rgba(tex) { Some((_, w, h)) => (*w as usize, *h as usize), None => return };
        let rh = rh.unwrap_or(ATLAS_ROW_STRIDE).max(1);
        for &(idx, cx, cy, dw, dh) in rows {
            let sy0 = idx * rh;
            if sy0 >= tex_h { continue; }
            let (dx, dy, dw2, dh2) = base_rect(vt, cx - dw * 0.5, cy - dh * 0.5, dw, dh);
            // ★ 黑描边（先画偏移黑字形，再画 tint 字形；白字浅灰面板上可读）
            if shadow {
                let (sdx, sdy) = (dx.saturating_add(2), dy.saturating_add(2));
                t.blit(tex, 0, sy0 as u32, tex_w as u32, rh.min(tex_h - sy0) as u32,
                       sdx, sdy, dw2, dh2, [0, 0, 0, 255]);
            }
            t.blit(tex, 0, sy0 as u32, tex_w as u32, rh.min(tex_h - sy0) as u32,
                   dx, dy, dw2, dh2, tint);
        }
    }

    /// ★ 2026-12-09 终局/控件居中文字（原版字体 data_029 运行时光栅化）：
    ///   白字 + 黑描边（+2,+2），在彩色底/按钮上可读。`size` = 字号（像素高，720 基准）。
    ///   等比缩放到目标区高 ~55%，水平/垂直居中。
    pub(crate) fn draw_centered_text<T: DrawTarget>(t: &mut T, s: &str, x: usize, y: usize,
                                         w: usize, h: usize, size: usize) {
        draw_centered_text_colored(t, s, x, y, w, h, size, [255, 255, 255, 255]);
    }

    /// 同上，可指定字色。黑描边只在浅色字（白字）时画——深色字（如 Dialog 标题黑字）
    /// 在浅灰面板上本就清晰，加黑边只会糊。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_centered_text_colored<T: DrawTarget>(t: &mut T, s: &str, x: usize, y: usize,
                                         w: usize, h: usize, size: usize, fg: [u8; 4]) {
        let Some((buf, bw, bh)) = super::text::render_string(s, size as u32, fg) else { return };
        let dh = ((h as f32 * 0.55) as usize).max(1);
        let scale = dh as f32 / bh.max(1) as f32;
        let dw = ((bw as f32 * scale) as usize).max(1);
        let dx = x + w.saturating_sub(dw) / 2;
        let dy = y + h.saturating_sub(dh) / 2;
        // 黑描边（先画偏移黑字形，同尺寸对齐）——仅白字需要
        if fg == [255, 255, 255, 255] {
            if let Some((sbuf, sbw, sbh)) = super::text::render_string(s, size as u32, [0, 0, 0, 255]) {
                t.blit_rgba(&sbuf, sbw, sbh, dx + 2, dy + 2, dw, dh);
            }
        }
        t.blit_rgba(&buf, bw, bh, dx, dy, dw, dh);
    }

    /// ★ 2026-12-09 左对齐单行文字（规则正文行；原版字体运行时光栅化）。
    ///   `(x,y)` = 左上角（720 基准 → view）；可选黑描边（浅灰面板上的白字）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_text_at<T: DrawTarget>(t: &mut T, s: &str, vt: &ViewTransform,
                                  x: f32, y: f32, size: usize, fg: [u8; 4], shadow: bool) {
        if s.is_empty() { return; }
        let (vx, vy) = vt.to_view(x, y);
        let Some((buf, bw, bh)) = super::text::render_string(s, size as u32, fg) else { return };
        if shadow {
            if let Some((sbuf, sbw, sbh)) = super::text::render_string(s, size as u32, [0, 0, 0, 255]) {
                t.blit_rgba(&sbuf, sbw, sbh, vx as usize + 2, vy as usize + 2, bw as usize, bh as usize);
            }
        }
        t.blit_rgba(&buf, bw, bh, vx as usize, vy as usize, bw as usize, bh as usize);
    }


    /// 主菜单画面：★ 完全正向自主设计（2026-11-23 用户定案）——不依赖来源存疑的 orig_*.png，
    ///   改用【从原始 APK 现场解包字节验证过的原版资源】组装：
    ///   menu_bg.png(datax_294 士兵背景) + menu_btn_big/small.png(原版按钮贴图) + icon_house.png(原版房子)。
    ///   所有几何统一走 720×1280 基准 + ViewTransform（单一真值源），与 jni.rs 触摸命中严格对称。
    ///   5 个按钮全画回（自主设计下用验证过的资源，命中逻辑在 jni.rs 已存在）。
    fn build_menu<T: DrawTarget>(t: &mut T, w: usize, h: usize) {
        let vt = ViewTransform::new(w as i32, h as i32);
        // ① 背景：士兵美术铺满画布（美术资源自适应，不参与基准几何；铺满不留黑边）
        if let Some(&(_, bw, bh)) = super::atlas::texture_rgba(Tex::MenuBg) {
            t.blit(Tex::MenuBg, 0, 0, bw, bh, 0, 0, w, h, [255,255,255,255]);
        }
        // ② 2 大按钮（人机/两人）：ui.rs 720 基准 rect → base_rect 统一变换
        if let Some(&(_, bw, _bh)) = super::atlas::texture_rgba(Tex::MenuBig) {
            let half = bw / 2;
            for (i, r) in [crate::ui::MENU_BTN_HUMAN, crate::ui::MENU_BTN_TWOPLAYER].iter().enumerate() {
                let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
                t.blit(Tex::MenuBig, (i * half as usize) as u32, 0, half, _bh, dx, dy, dw, dh, [255,255,255,255]);
            }
        }
        // ③ 3 小按钮（联网/联机/四国）
        if let Some(&(_, sw, sh)) = super::atlas::texture_rgba(Tex::MenuSmall) {
            let seg = sw / 3;
            for (i, r) in [crate::ui::MENU_BTN_NET, crate::ui::MENU_BTN_LOCAL, crate::ui::MENU_BTN_FOUR].iter().enumerate() {
                let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
                t.blit(Tex::MenuSmall, i as u32 * seg, 0, seg, sh, dx, dy, dw, dh, [255,255,255,255]);
            }
        }
        // ③b 声音设置（S5 自设计入口）：主菜单底部空白区，屏内按钮
        {
            let r = crate::ui::MENU_BTN_SOUND;
            let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
            blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255, 255, 255, 255]);
            draw_centered_text(t, "声音设置", dx, dy, dw, dh, 30);
        }
        // ④ 左下房子（原版资源）
        if let Some(&(_, hw, hh)) = super::atlas::texture_rgba(Tex::House) {
            let r = crate::ui::MENU_BTN_HOUSE;
            let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
            t.blit(Tex::House, 0, 0, hw, hh, dx, dy, dw, dh, [255,255,255,255]);
        }
    }

    /// 弹窗外壳。★ 2026-12-08 深夜资源证据定案（用户"原版的apk不都项目里，自己分析"）：
    /// **`style="Dialog"`（无 image 覆盖）→ StyleSet Dialog image="dlg.cfg" → dlg.png（datah_216）
    /// 24×67 浅灰渐变体 237→184 + 灰边 105 + 深底边 10**；仅显式 `image="popup.cfg"` → 深色半透明。
    /// 旧"唯一证据 = sound.png 深炭灰"已作废（sound.png 系正向自渲染冒充原版）。
    /// ☰ 菜单（popup.cfg）是半透明深色，走 popup_ingamemenu 不在此。
    /// 弹窗面板皮肤（★ 2026-12-08 军棋.apk 资源证据：原版两种皮肤，按 datah XML 区分）。
/// 见 [`crate::ui::token::palette`] 的分类依据与证据。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PanelSkin {
    /// ① dlg.cfg（StyleSet `Dialog` 默认）：dlg.png 24×67 浅灰渐变 + 灰边 + 深色底边。
    ///    datah_001 声音设置 / datah_012 游戏设置 / datah_062 新局 / datah_050 对局信息 等
    ///    **绝大多数 `style="Dialog"` 弹窗**（无 `image=` 覆盖）→ dlg.cfg → 浅灰渐变。
    ///    ★ 2026-12-08 **资源证据定案**（用户"原版的apk不都项目里，自己分析"）：
    ///    datam_088 StyleSet `<Style name="Dialog" image="dlg.cfg"/>` + datah_215
    ///    `dlg.png,8,55,16,59` + datah_216（24×67 浅灰渐变体 237→184 / 灰边 105 / 深底边 10）。
    ///    旧"深色面板+白字"系已作废 sound.png 误判 + "白字可读性"推断，撤销。
    ///    Title `color="black"` 在浅灰上可见；标签白字配黑描边（TransLabel 惯例）可读。
    #[default]
    Dialog,
    /// ② popup.cfg（深色半透明，PANEL_DARK_BODY）：显式 `image="popup.cfg"` 的
    ///    ☰ 菜单（datah_006/067）/ 人机难度（datah_041）/ 图像设置（datah_003/004）等。
    ///    （真原版 orig_ingame_menu 颜色代数解出 α0.786）。
    Dark,
}

/// 弹窗外壳（全屏模态遮罩 + 面板底）。★ 2026-12-08 用户"要原版的"+原版=军棋.apk：
/// 面板皮肤按 [`PanelSkin`] 二分类，**依据全部来自解包业务资源**（spak_res）：
///
/// - `Dialog` = `dlg.cfg`（datah_215 → dlg.png，浅灰渐变 237→184 + 灰边 105 + 深色底边 10）
/// - `Dark`   = `popup.cfg`（data_114 → popup.png,8,8,16,16；真原版 ☰ 菜单颜色代数 α0.786）
///
/// 历史：2026-12-08 曾把所有弹窗统一为深色半透明，依据仅为已作废的自渲染 `sound.png`；
/// 现按 datah XML 的 `style=`/`image=` 属性区分（Title `color="black"` 须浅色面板）。
/// ☰ 菜单（popup.cfg，深色）走 popup_ingamemenu 的 t.dim，不在此。
#[allow(clippy::too_many_arguments)]
pub(crate) fn popup_shell<T: DrawTarget>(t: &mut T, w: usize, h: usize,
                                  px: f32, py: f32, pw: f32, ph: f32, vt: &ViewTransform,
                                  skin: PanelSkin) {
    // ① 全屏模态遮罩（黑 alpha 0.35）——★ UI_DESIGN_SDD §1.2 令牌（Palette::MODAL_DIM_DIV）
    //   （原版 modal=true 全屏遮罩，保留）
    t.dim(0, 0, w, h, 255 * crate::ui::token::palette::MODAL_DIM_DIV as u32 / 100, 255);
    // ② 面板 = 按皮肤绘制
    let (x0, y0, pw2, ph2) = base_rect(vt, px, py, pw, ph);
    use crate::ui::token::palette as P;
    match skin {
        PanelSkin::Dark => {
            // 深色半透明（popup.cfg 类：☰ 菜单/人机难度）。面板体随底透出，四边直接过渡。
            t.fill(x0, y0, pw2, ph2,
                   [P::PANEL_DARK_BODY[0], P::PANEL_DARK_BODY[1], P::PANEL_DARK_BODY[2], P::PANEL_DARK_ALPHA]);
        }
        PanelSkin::Dialog => {
            // 浅色（dlg.cfg 类，datah_001/012 等绝大多数 style="Dialog" 弹窗）。
            // dlg.png 24×67：体浅灰**垂直渐变 237→184**（顶部→底部），左右/上边灰 105，底边深 10，
            // 四角透明。9patch 参数 (8,55,16,59) 对 24×67 退化（8+16=24 全宽，55+59>67）→ 引擎
            // 直接拉伸；此处按 dlg.png 实测体渐变逐行填充 + 灰边 + 深底边近似（忠实纹理证据）。
            let (top, bot) = (237u8, 184u8);
            for dy in 0..ph2 {
                let f = if ph2 > 1 { dy as f32 / (ph2 - 1) as f32 } else { 0.0 };
                let cv = (top as f32 + (bot as f32 - top as f32) * f) as u8;
                t.fill(x0, y0 + dy, pw2, 1, [cv, cv, cv, P::PANEL_DIALOG_ALPHA]);
            }
            // 边框（灰 105，宽 2）+ 底边（深 10，宽 3）
            let [er, eg, eb] = P::PANEL_DIALOG_BORDER;
            t.fill(x0, y0, pw2, 2, [er, eg, eb, 255]);
            t.fill(x0, y0, 2, ph2, [er, eg, eb, 255]);
            t.fill(x0.saturating_add(pw2).saturating_sub(2), y0, 2, ph2, [er, eg, eb, 255]);
            let [fr, fg, fb] = P::PANEL_DIALOG_BOTTOM;
            t.fill(x0, y0.saturating_add(ph2).saturating_sub(3), pw2, 3, [fr, fg, fb, 255]);
        }
    }
}


    /// [GameSet] 弹窗覆盖层（从 build_scene 提函数，保绘制顺序，ROUND_重构）。
    pub fn build_scene<T: DrawTarget>(t: &mut T, w: usize, h: usize,
                                             board: Option<&crate::state::State>,
                                             screen: crate::ui::Screen,
                                             stats: Option<&crate::evt::EventCounter>) {
        if screen == crate::ui::Screen::Menu { build_menu(t, w, h); return; }
        // ★ 唯一变换：720×1280 基准 → 画布（等比 s + letterbox），替代旧的 sx=w/720,sy=h/1280 非等比
        let vt = ViewTransform::new(w as i32, h as i32);
        if let Some(&(_, bw, bh)) = super::atlas::texture_rgba(Tex::BoardBg) {
            t.blit(Tex::BoardBg, 0, 0, bw, bh, 0, 0, w, h, [255,255,255,255]);
        }
        // 棋盘格 + 棋子（BG_* 几何真值 = coord.rs 唯一真值源，渲染/触摸共用，杜绝画点≠触点）
        use crate::render::coord::{BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW_H, BG_ROW6_CY};
        let bg_row_cy = |image_row: usize| -> f32 {
            if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
            else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H }
        };
        // ★ ROUND_51e：浮点版行坐标（动画插值位置用）
        let bg_row_cy_f = |image_row: f32| -> f32 {
            if image_row <= 5.0 { BG_ROW0_CY + image_row * BG_ROW_H }
            else { BG_ROW6_CY + (image_row - 6.0) * BG_ROW_H }
        };
        // ★ 用户 2026-11-24 反馈"棋子无故消失"根治：旧实现只在对局/游戏内菜单/复盘画棋子，
        //   打开任何弹窗（声音设置/游戏设置/难度/新局/退出确认/统计）时棋子全部不画——
        //   棋盘线还在、棋子凭空消失，正是用户所见。原版弹窗是【覆盖在实时棋盘之上】的对话框，
        //   背景棋子必须保留。Menu 已在 :571 早退，故此处除 Menu 外所有屏态都画棋子。
        let show_pieces = !matches!(screen, crate::ui::Screen::Menu);
        // ★ ROUND_52d 复盘残留修复：Replay 屏是【静态历史查看】，不画任何"当前局动画反馈"
        //   （走子滑行/上一步高亮/吃子光圈/翻棋脉冲/选中框）。旧实现 Replay 屏经
        //   show_pieces 走同分支 → 进入/导航 Replay 时 MOVE_ANIM/G_FX_*/selected 残留
        //   从 Game 屏带入 → 历史局面叠当前局动画（错乱）。抑制 = 语义正确 + 一并消除
        //   进入/导航残留（离开 Replay 已 clear_move_anim/clear_fx_atoms，见 jni restore_live）。
        let anim_feedback = show_pieces && screen != crate::ui::Screen::Replay;
        if show_pieces {
            if let Some(st) = board {
                // ★ ROUND_50 走子滑行动效：读一次（每帧），移动子画在 from→to 插值位置（置顶）。
                //   from 格已空（子移出）、to 格有子（状态落位）——插值让"从哪到哪"可见，
                //   治旧版"空移瞬移、看不出动"的最大视觉缺口。
                // ★ ROUND_51e（SDD M0）：动画视图 = 路径插值位置 + 移动方身份 + 结果类型。
                let mv = if anim_feedback { super::move_anim() } else { None };
                // ★ ROUND_52d 上一步高亮（§5.4-3）：from/to 两格淡黄叠层（BGA lastMove 色系），
                //   320ms 渐隐。画在棋子【之下】（格背景）——棋子占格 0.59×0.82，
                //   高亮在格缝隙+空格（from 格已空）可见，与吃子圈/行动方微亮共存不冲突。
                //   单一真值 = MOVE_ANIM 描述符（`last_move_highlight`，与走子动画同源 INV-1）。
                if anim_feedback {
                    if let Some((hl_from, hl_to, hl_a)) = super::last_move_highlight() {
                        let hl_color = [255u8, 211, 0, (90.0 * hl_a) as u8];
                        let hpw = (BG_COL_W * vt.s * 0.85) as usize;
                        let hph = (BG_ROW_H * vt.s * 0.85) as usize;
                        for &hl_cell in &[hl_from, hl_to] {
                            let dr = hl_cell / 5;
                            let dc = hl_cell % 5;
                            let (cx, cy) = vt.to_view(
                                BG_COL0_CX + dc as f32 * BG_COL_W,
                                bg_row_cy(11 - dr),
                            );
                            let hx0 = (cx - hpw as f32 * 0.5) as usize;
                            let hy0 = (cy - hph as f32 * 0.5) as usize;
                            t.fill(hx0, hy0, hpw, hph, hl_color);
                        }
                    }
                }
                let (aw, ah) = match super::atlas::texture_rgba(Tex::PieceFront) {
                    Some((_, w, h)) => (*w, *h), None => (0, 0),
                };
                for device_row in 0..12usize {
                    for col in 0..5usize {
                        let cell_idx = device_row * 5 + col;
                        let c = &st.cells[cell_idx];
                        let image_row = 11 - device_row;
                        let (cx, cy) = vt.to_view(BG_COL0_CX + col as f32 * BG_COL_W, bg_row_cy(image_row));
                        // ★ 用户 2026-11-24 修复"吃子无动效"：动画/选中反馈必须在
                        //   `is_empty() → continue` 之前画——吃子后目标格往往已为空，
                        //   旧实现在 continue 之后画动画 → 空格直接跳过 → 动画永不显示。
                        let ph = (BG_ROW_H * vt.s * 0.82) as usize;
                        let pw = (BG_COL_W * vt.s * 0.59) as usize;
                        let dx0 = (cx - pw as f32 * 0.5) as usize;
                        let dy0 = (cy - ph as f32 * 0.5) as usize;
                        // 吃子过渡（320ms）：被吃格画收缩橙光圈（吃子反馈需更长观察窗）
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_CAPTURE, 320) {
                                let e = ((1.0 - a) * 14.0).max(2.0) as usize;
                                let glow = [255u8, 180, 60, (a * 255.0) as u8];
                                let pad = 6usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                                // ★ 2026-11-26 被吃子揭示（治"无故棋子消失"观感）：把被吃子【正面】
                                //   画出渐缩——暗棋下被吃的背面子不再"凭空消失"，玩家能看到自己
                                //   吃掉的是 rank 几（旧版背面直接消失 → 不知发生啥 = 误读为 bug）。
                                //   由大到小渐缩（收尾消失），正面身份来自 FX_CAPTURE_PIECE。
                                if let Some((vrank, vside)) = super::capture_piece_at(cell_idx) {
                                    let vbase: [u8; 3] = if vside == 1 { [222, 132, 51] } else { [82, 137, 179] };
                                    let vr = (vrank as usize).saturating_sub(1).min(11);
                                    let vsc = vr % 4;
                                    let vsub = vr / 4;
                                    let vsr = if vside == 1 { vsub } else { 3 + vsub };
                                    let vcell_w = (aw / 4) as usize;
                                    let vcell_h = (ah / 7) as usize;
                                    let shrink = 0.45 + 0.55 * a; // 由大到小渐缩
                                    let vpw = ((pw as f32) * shrink).max(2.0) as usize;
                                    let vph = ((ph as f32) * shrink).max(2.0) as usize;
                                    t.piece(false, vsc, vsr, vcell_w, vcell_h, vcell_h, cx, cy, vpw, vph, vbase, 0);
                                }
                            }
                        }
                        // ★ 同归起点格（2026-11-25"连长凭空消失"根治）：
                        //   炸弹同归 / 同级互杀时两格全空，起点格也要亮，
                        //   让"我的子没了"被看懂为"双方同归于尽"。与落点同色同时长。
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_MUTUAL_FROM, 320) {
                                let e = ((1.0 - a) * 14.0).max(2.0) as usize;
                                let glow = [255u8, 180, 60, (a * 255.0) as u8];
                                let pad = 6usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                            }
                        }
                        // 玩家翻棋过渡（★ ROUND_70 续 200ms）：白闪渐隐（= 我方翻子）。
                        //   旧版 320ms 窗口揭示慢（玩家等 320ms 才看清翻出子），现 200ms（与走子
                        //   动画对齐，快速揭示不拖沓）。画在棋子【外圈】，否则被随后绘制盖住。
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_FLIP, 200) {
                                let e = ((1.0 - a) * 10.0).max(3.0) as usize;
                                let glow = [255u8, 255, 220, (a * 220.0) as u8];
                                let pad = 8usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                            }
                        }
                        // ★ AI 应着翻棋（★ ROUND_70 续 200ms）：橙色脉冲外框（= 对方翻子，与玩家白框区分）。
                        //   旧版 320ms → 200ms（翻棋揭示快，不拖沓）。治"翻A亮B"观感：第二个亮起格
                        //   是橙色 = 电脑下的，不是玩家点击的延续。
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_AI_FLIP, 200) {
                                let e = ((1.0 - a) * 12.0).max(4.0) as usize;
                                let glow = [255u8, 130, 30, (a * 240.0) as u8];
                                let pad = 10usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                            }
                        }
                        // 选中高亮（空格无需画选中框，但棋子需要）
                        // ★ 2026-11-25：被缓冲的玩家输入（AI 回合内的点击）同样画选中框——
                        //   让玩家看到"这次点击已登记，轮到我方就执行"，杜绝"点了没反应"的观感。
                        if anim_feedback
                            && !c.is_empty()
                            && (super::ui_sel() == Some(cell_idx) || super::ui_pending() == Some(cell_idx)) {
                            let bx0 = dx0.saturating_sub(4); let by0 = dy0.saturating_sub(4);
                            let bw = pw + 8; let bh = ph + 8;
                            let edge = 4usize;
                            let glow = [80u8, 230, 255, 200];
                            t.fill(bx0, by0, bw, edge, glow);
                            t.fill(bx0, by0 + bh - edge, bw, edge, glow);
                            t.fill(bx0, by0, edge, bh, glow);
                            t.fill(bx0 + bw - edge, by0, edge, bh, glow);
                        }
                        if c.is_empty() { continue; } // 空格：动画已画，跳过棋子本体
                        // ★ ROUND_50 走子滑行动效：to 格由插值移动子置顶画（此处跳过本体，
                        //   避免"to 格一个 + 插值途中一个"双画）。
                        // ★ ROUND_51e：动画期间落点格的棋子本体跳过（移动子画在插值位置）
                        if let Some(v) = &mv {
                            if cell_idx == v.to_cell { continue; }
                        }
                        let cell_w = (aw / 4) as usize;
                        let cell_h = (ah / 7) as usize;
                        let base: [u8; 3] = if c.side == crate::state::SIDE_RED { [222,132,51] } else { [82,137,179] };
                        let hidden = st.mode == crate::state::MODE_FLIP && !c.revealed;
                        let rank = u8::from(crate::state::rank_of(c)) as usize;
                        let r_idx = rank.saturating_sub(1).min(11);
                        let sc = if hidden { 0 } else { r_idx % 4 };
                        let subrow = r_idx / 4;
                        let sr = if hidden { 6 }
                            else if c.side == crate::state::SIDE_RED { subrow } else { 3 + subrow };
                        let uv_h = if hidden { cell_h.saturating_sub(3) } else { cell_h };
                        // ★ ROUND_52d 行动方微亮（UI §5.4-2）：当前行动方棋子轻量提亮，
                        //   玩家能看清"轮到谁走"（原版无回合指示，回合只由"能点谁"隐式体现）。
                        //   暗棋 fixed 布局 pieces 为 SIDE_UNKNOWN（side 由半区位置隐含），
                        //   明棋/随机暗棋 pieces 有真 side → 统一 `piece_side`：真 side 优先，
                        //   否则按位置（蓝下 6 行/红上 6 行）。TURN_HIGHLIGHT 为设计参数（§5.3）。
                        let lighten = if super::piece_side(cell_idx, c) == st.turn {
                            super::TURN_HIGHLIGHT
                        } else { 0 };
                        t.piece(hidden, sc, sr, cell_w, cell_h, uv_h, cx, cy, pw, ph, base, lighten);
                    }
                }
                // ★ ROUND_51e 移动动画（SDD §3 M1/M2/M3/M5）：
                //   ① 移动子沿**实际路径**插值（工兵沿铁路绕行，铁路多格逐格推进）；
                //   ② 身份用**移动方**（mover_rank/side，来自动作前状态）→ 同归（落点格为空）
                //      也照常画出移动子（旧实现一帧都不画 = "我的子凭空消失"）；
                //   ③ 反馈段（滑行结束）：明棋已翻明的被吃方**渐缩**（旧实现明棋下完全
                //      看不到被吃方）+ 落点涟漪。
                if let Some(v) = &mv {
                    let ph = (BG_ROW_H * vt.s * 0.82) as usize;
                    let pw = (BG_COL_W * vt.s * 0.59) as usize;
                    let cell_w = (aw / 4) as usize;
                    let cell_h = (ah / 7) as usize;
                    // 插值位置（棋盘坐标 → 视图坐标）
                    let (ix, iy) = vt.to_view(
                        BG_COL0_CX + v.col * BG_COL_W,
                        bg_row_cy_f(11.0 - v.row),
                    );
                    // 反馈有效段进度 0..MOVE_ANIM_FB_MS → 1（由大到小）
                    let fb_p = if v.feedback {
                        (v.feedback_p * super::MOVE_ANIM_FX_MS as f32 / super::MOVE_ANIM_FB_MS as f32).min(1.0)
                    } else { 0.0 };
                    let shrink = (1.0 - fb_p).max(0.0);
                    // ① 移动子（沿路径插值 + 移动方身份）
                    //   ★ 同归（Mutual）反馈段：移动方**一同消失**（双方同归于尽）→ 渐缩。
                    //     否则画面显示"我的子还站在落点格" = 同归却像单方存活（语义错）。
                    let mover_shrink = if v.feedback && v.outcome == super::MoveOutcome::Mutual { shrink } else { 1.0 };
                    if v.mover_rank > 0 && mover_shrink > 0.02 {
                        let mside_red = v.mover_side == 1;
                        let base: [u8; 3] = if mside_red { [222,132,51] } else { [82,137,179] };
                        let r_idx = (v.mover_rank as usize).saturating_sub(1).min(11);
                        let sc = r_idx % 4;
                        let subrow = r_idx / 4;
                        let sr = if mside_red { subrow } else { 3 + subrow };
                        let mpw = ((pw as f32) * mover_shrink).max(2.0) as usize;
                        let mph = ((ph as f32) * mover_shrink).max(2.0) as usize;
                        t.piece(false, sc, sr, cell_w, cell_h, cell_h, ix, iy, mpw, mph, base, 0);
                    }
                    // ② 反馈段：被吃方渐缩（**画在移动子之上** → 明棋下能看清"谁被吃掉"；
                    //   旧实现被移动子完全盖住 = 吃子过程不可见）
                    if v.feedback && v.victim_revealed && v.victim_rank > 0 && shrink > 0.02 {
                        let to_r = v.to_cell / 5; let to_c = v.to_cell % 5;
                        let (vx, vy) = vt.to_view(
                            BG_COL0_CX + to_c as f32 * BG_COL_W,
                            bg_row_cy_f(11.0 - to_r as f32),
                        );
                        let vbase: [u8; 3] = if v.victim_side == 1 { [222, 132, 51] } else { [82, 137, 179] };
                        let vr = (v.victim_rank as usize).saturating_sub(1).min(11);
                        let vsc = vr % 4;
                        let vsr = if v.victim_side == 1 { vr / 4 } else { 3 + vr / 4 };
                        let vpw = ((pw as f32) * shrink).max(2.0) as usize;
                        let vph = ((ph as f32) * shrink).max(2.0) as usize;
                        t.piece(false, vsc, vsr, cell_w, cell_h, cell_h, vx, vy, vpw, vph, vbase, 0);
                        // 落点涟漪（SDD M5）：到位后一圈渐隐的浅色环
                        let e = ((1.0 - fb_p) * 12.0).max(3.0) as usize;
                        let ripple = [255u8, 240, 200, (shrink * 220.0) as u8];
                        let pad = 6usize;
                        let ex0 = (vx as usize).saturating_sub(pad); let ey0 = (vy as usize).saturating_sub(pad);
                        let ew = pw + pad * 2; let eh = ph + pad * 2;
                        t.fill(ex0, ey0, ew, e, ripple);
                        t.fill(ex0, ey0 + eh - e, ew, e, ripple);
                        t.fill(ex0, ey0, e, eh, ripple);
                        t.fill(ex0 + ew - e, ey0, e, eh, ripple);
                    }

                }
                // ★ ROUND_52d 合法落点提示（UI §5.4-4）：选中子后可达目标格。
                //   空格 → 半透明小圆点（占格宽 1/3）；敌格 → 圆环（chess `.valid-move` 双态）。
                //   与规则层**同源**（legal_move_targets = rules::can_move 单一真值），
                //   玩家不必先点目标格再被拒（"玩家不该疑惑点哪"，BGA）。
                //   选中态 + 棋盘都在场景签名（fx.sel + board）→ 脏帧判据天然覆盖（无时间源）。
                if let Some(sel) = super::ui_sel() {
                    let targets = super::legal_move_targets(st, sel);
                    for to in targets {
                        let dr = to / 5;
                        let dc = to % 5;
                        let (cx, cy) = vt.to_view(
                            BG_COL0_CX + dc as f32 * BG_COL_W,
                            bg_row_cy(11 - dr),
                        );
                        if st.cells[to].is_empty() {
                            // 空格 → 小圆点（直径 ≈ 1/3 格宽）
                            let r = (BG_COL_W * vt.s / 6.0).max(2.0) as usize;
                            draw_dot(t, cx as usize, cy as usize, r, [255u8, 255, 255, 130]);
                        } else {
                            // 敌格 → 圆环（围绕该格棋子）
                            let r = (BG_COL_W * vt.s * 0.32) as usize;
                            draw_ring(t, cx as usize, cy as usize, r, 3, [255u8, 90, 90, 200]);
                        }
                    }
                }

            }
        }
        // 游戏设置 datah_012
        if screen == crate::ui::Screen::GameSet {
            let cfg = board.map(|s| s.cfg).unwrap_or([1, 1, 1, 1, 1]);
            popup_gameset(t, w, h, &vt, &cfg);
        }
        // 声音设置 datah_001
        // ★ 用户 2026-11-24 指正"声音设置的UI是你自己设计的屎UI"——按业务规格重做：
        //   原版 datah_001 XML = 左标签 + 右控件：Sound(Button 无text) / BtnSound(Button 无text) /
        //   Volume(Slider, image=slider.cfg) / Ok(Button text=确定) / Cancel(Button text=取消)。
        //   原版控件文字真值在共用图集 dlg_batch_text.png 行 2-6（Sound/BtnSound/Volume/确定/取消），
        //   原版即在 5 控件上写这些字（Sound/BtnSound/Volume 为控件名，Ok/Cancel 为按钮文字）。
        //   旧版用自烘焙中文标签 + 纯色块、无确定/取消文字、无开关状态、无滑块 = 自创 UI。
        if screen == crate::ui::Screen::Settings { popup_settings(t, w, h, &vt); }
        // ☰ 菜单：半透明黑面板 + 8 图标 + 8 白字
        if screen == crate::ui::Screen::IngameMenu { popup_ingamemenu(t, w, h, &vt); }
        // 两人新局弹窗 datah_062
        if screen == crate::ui::Screen::NewGame { popup_newgame(t, w, h, &vt); }
        // 人机难度弹窗 datah_041
        if screen == crate::ui::Screen::Difficulty { popup_difficulty(t, w, h, &vt); }
        // ★ 复盘控制条 datah_107 原版真值（popup_replay 内实现）：
        //   `<Window style="BackDlg" rect="10,705,w460,h60">` + 5 个 style="Button"
        //   （菜单/回退/前进/跳转/返回）各 84×60，x=10/104/198/292/386，y=705-765；
        //   BackDlg = Dialog image="" → 无面板底；按钮走 StyleSet Button（btn.cfg 蓝渐变）。
        //   （旧注释的"5 色"口径无第一手依据，已删除。）
        if screen == crate::ui::Screen::Replay { popup_replay(t, &vt); }
        // 终局覆盖（rs_draw_overlay 真值）
        if let Some(st) = board {
            if st.stage == crate::state::Stage::Over {
                // ★ 2026-12-09 用户"UI有问题"（截图）：终局只画纯色块、**无任何文字** →
                //   玩家看不懂结果，观感"弹窗不可玩了"。色带 rect 仍是原值（红/蓝/灰胜方色
                //   + 绿色"再来一局"按钮区，触摸区 y992-1152 与之对齐），补原版字体文字。
                let (txt, c) = match st.winner {
                    crate::state::Winner::Blue => ("蓝方胜", [38, 89, 217, 230]),
                    crate::state::Winner::Red => ("红方胜", [217, 51, 51, 230]),
                    _ => ("和棋", [140, 140, 140, 230]),
                };
                let rx = (w as f32 * 0.20) as usize; let ry = (h as f32 * 0.42) as usize;
                let rw = (w as f32 * 0.60) as usize; let rh = (h as f32 * 0.16) as usize;
                t.fill(rx, ry, rw, rh, c);
                draw_centered_text(t, txt, rx, ry, rw, rh, 64);
                let gx = (w as f32 * 0.35) as usize; let gy = (h as f32 * 0.62) as usize;
                let gw = (w as f32 * 0.30) as usize; let gh = (h as f32 * 0.10) as usize;
                t.fill(gx, gy, gw, gh, [51, 191, 77, 230]);
                draw_centered_text(t, "再来一局", gx, gy, gw, gh, 44);
            }
        }
        // 退出确认 datah_025
        if screen == crate::ui::Screen::ExitConfirm { popup_exitconfirm(t, w, h, &vt); }
        // ★ 对局信息/战况统计弹窗 datah_050（原版真值，UI_COMPARE §9 几何 Δ=0）：
        //   面板 420×380 居中偏移(150,450)；标题'对局信息'；Info 文本框 30,75-390,285；
        //   3 按钮 复盘 25,295-135,355 / 删除 155,295-265,355 / 返回 285,295-395,355。
        //   旧实现是自创柱状图（非原版 UI），本轮按 datah_050 真值重建。
        if screen == crate::ui::Screen::Stats { popup_stats(t, w, h, &vt, stats); }
        // ★ 对局态 ☰/↩ 真图标（正向真值：原版截图实测中心 900 系 (272,874)/(625,873)，
        //   ÷1.25 → 720 基准 (217.6,699.2)/(500,698.4)，半径 35（70×70 命中区，C ui_imen_icon_rect）。
        //   采用截图实测 y 而非旧常量 (270,900)——后者与截图差 27px，判据已抓出。
        //   统一走 vt 一个变换（与 C rs_ui_scale 同源），真机 20:9 / 模拟器 9:16 都对齐。
        if screen == crate::ui::Screen::Game { popup_game(t, &vt, stats); }
        // ★ 2026-12-10 布局管理（datah_020）
        if screen == crate::ui::Screen::Layout { popup_layout(t, w, h, &vt); }
        // ★ 2026-12-10 布阵编辑条（datah_101）：棋盘棋子由 board 分支绘制，此处只画按钮条
        if screen == crate::ui::Screen::Setup { popup_setup_bar(t, &vt); }
        // ★ 2026-12-09 游戏规则正文（datah_079）
        if screen == crate::ui::Screen::GameRules {
            popup_rules(t, w, h, &vt, board.map(|s| s.mode == crate::state::MODE_FLIP).unwrap_or(false));
        }
    }

    pub fn compose_board_rgba(w: usize, h: usize,
                              board: Option<&crate::state::State>,
                              screen: crate::ui::Screen,
                              stats: Option<&crate::evt::EventCounter>) -> Vec<u8> {
        let mut t = CpuTarget::new(w, h);
        build_scene(&mut t, w, h, board, screen, stats);
        t.into_rgba()
    }
}
#[allow(unused_imports)] // GPU 渲染模块（android-only）与桌面测试共用
pub(crate) use atlas::texture_rgba;
pub(crate) use atlas::CpuTarget; // CPU 合成器（桌面离线 UI 门禁用，不出 crate）
pub(crate) use imp::{blit_9slice, base_rect,
    popup_shell, dlg_label, dlg_label_black, text_rows, draw_centered_text, draw_centered_text_colored, draw_text_at, PanelSkin,
}; // 绘制原语（popups.rs 跨域用）
pub use imp::build_scene; // 临时截图工具用（用完删，恢复 pub(crate)）
pub use imp::compose_board_rgba;

#[cfg(test)]
mod tests;
