//! ui::btn_hit — 按钮命中判定域（从 ui/mod.rs 拆出，ROUND_重构）。
//! 纯几何命中判定（exit/settings/newgame/difficulty/ingame 按钮），无 UI 状态依赖。
//! 调 Rect（Ui 状态域）——pub(crate) 供 jni 触摸分发 + 测试调用。
use super::Rect; // Rect 在 ui/mod.rs（Ui 状态域）
use super::{GAMESET_BTNS_ORIG, SETTINGS_BTNS_ORIG}; // 按钮几何常量（mod.rs 定义）
use super::{DIFF_BTNS_ORIG, INGAME_BTNS, NEWGAME_BTNS_ORIG}; // 难度/游戏内/新局按钮几何（mod.rs 顶层 pub const）
pub fn is_outside_panel(px: i32, py: i32, panel: &Rect) -> bool {
    !panel.contains(px, py)
}

/// ★ 2026-12-09 音量滑轨几何**单一真值**（画与命中共用，防两端漂移）：
///   滑块中心 x = 音量百分比位置，端点内缩半个滑块（vol=0 在轨道左缘内侧，
///   vol=100 在右缘内侧）——原版 Slider 语义。
///   `track_h720` = 轨道高（720 基准），滑块直径取其 1 倍。
pub fn slider_thumb_cx(x0: f32, x1: f32, track_h720: f32, vol_pct: u8) -> f32 {
    let half = track_h720.max(2.0) * 0.5;
    let (lo, hi) = (x0 + half, x1 - half);
    if hi <= lo {
        return (x0 + x1) * 0.5;
    }
    // 与 slider_vol_from_x 严格互逆：0..100 映射到滑块中心的可行区间 [lo, hi]。
    lo + (hi - lo) * (vol_pct.min(100) as f32 / 100.0)
}

/// 反函数：触摸 x（720 基准）→ 音量百分比 0-100（点哪就是哪，替代旧的 +10 循环）。
pub fn slider_vol_from_x(x0: f32, x1: f32, track_h720: f32, px: f32) -> u8 {
    let half = track_h720.max(2.0) * 0.5;
    let (lo, hi) = (x0 + half, x1 - half);
    if hi <= lo {
        return 0;
    }
    let f = ((px - lo) / (hi - lo)).clamp(0.0, 1.0);
    (f * 100.0).round() as u8
}

/// ★ 原版 datah_012 游戏设置面板真值（450×465 → 720 偏移 +135,+407.5）
// ★ 2026-12-10 基准修正（480 基准 ×1.5）: 450×465 → 675×697.5，居中 (22.5, 291.25)
pub const SETTINGS_PANEL: Rect = Rect { x: 22, y: 291, w: 675, h: 698 };
/// ★ 原版 datah_025 退出确认真值（450×220 居中 → 720 偏移 +135,+530，整数化 530）
/// 确定=退出（Junqi.ExitConfirm「真的要退出吗？」），取消=继续对局
///   ★ 2026-12-11 基准修正（480×800 → 720×1280 ×1.5，面板居中 (22,475)）：
///   确定 Confirm 局部 30,135-210,195 → 720 基准 (68,678)-(338,768)
///   取消 Cancel 局部 240,135-420,195 → 720 基准 (383,678)-(653,768)
pub const EXIT_BTN_QUIT: Rect = Rect { x: 68, y: 678, w: 270, h: 90 };
pub const EXIT_BTN_STAY: Rect = Rect { x: 383, y: 678, w: 270, h: 90 };
pub fn exit_btn_hit(x: f32, y: f32) -> Option<bool> {
    if EXIT_BTN_QUIT.contains(x as i32, y as i32) { Some(true) }  // 退出
    else if EXIT_BTN_STAY.contains(x as i32, y as i32) { Some(false) } // 继续
    else { None }
}

/// ★ 设置弹窗命中：GameSet 用 datah_012 真值，Settings（声音）用 datah_001 真值。
/// 统一语义索引：0-3=开关（Settings 仅 0/1/2 有效）、4=确定、5=取消
pub fn settings_btn_hit(x: f32, y: f32, is_gameset: bool) -> Option<u8> {
    if is_gameset {
        for (i, &(x0, y0, x1, y1)) in GAMESET_BTNS_ORIG.iter().enumerate() {
            if x >= x0 as f32 && x <= x1 as f32 && y >= y0 as f32 && y <= y1 as f32 {
                return Some(i as u8); // 0-3=cfg开关, 4=确定, 5=取消
            }
        }
    } else {
        for (i, &(x0, y0, x1, y1)) in SETTINGS_BTNS_ORIG.iter().enumerate() {
            if x >= x0 as f32 && x <= x1 as f32 && y >= y0 as f32 && y <= y1 as f32 {
                // datah_001 索引 3/4 = 确定/取消 → 映射到统一 4/5
                return Some(if i < 3 { i as u8 } else { (i + 1) as u8 });
            }
        }
    }
    None
}

/// 原版 datah_062 新局弹窗按钮命中：0=确定 1=取消 2=明棋 3=暗棋
pub fn newgame_btn_hit(x: f32, y: f32) -> Option<u8> {
    for (i, &(x0, y0, x1, y1)) in NEWGAME_BTNS_ORIG.iter().enumerate() {
        if x >= x0 as f32 && x <= x1 as f32 && y >= y0 as f32 && y <= y1 as f32 {
            return Some(i as u8);
        }
    }
    None
}

/// 难度弹窗 8 按钮（level 1-4 × mode 布局/翻棋）。按钮索引 0-7。
/// 命中判定 + 解析 (level, mode)。
pub fn difficulty_hit(px: i32, py: i32, _panel: &Rect) -> Option<(u8, u8)> {
    // ★ 原版 datah_041 真值命中：8 按钮坐标（已含中心偏移），逐按钮矩形判定
    for (i, &(x0, y0, x1, y1)) in DIFF_BTNS_ORIG.iter().enumerate() {
        if px >= x0 && px <= x1 && py >= y0 && py <= y1 {
            let level = (i / 2) as u8 + 1; // 行 0-3 → level 1-4
            let mode = (i % 2) as u8;      // 列 0=Lay / 1=Flip
            return Some((level, mode));
        }
    }
    None // 面板外/按钮间隙（调用方判取消）
}

pub fn ingame_hit(x: i32, y: i32) -> Option<u8> {
    for (i, &(x0, y0, x1, y1)) in INGAME_BTNS.iter().enumerate() {
        if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
            return Some(i as u8);
        }
    }
    None
}

/// ★ 2026-12-11 datah_003「功能设置」hub 真值（260×270，480 基准 ×1.5 → 390×405 居中 (165,437)）。
pub const SETTINGSHUB_PANEL: Rect = Rect { x: 165, y: 437, w: 390, h: 405 };
/// XML 25,25-235,85 / 25,105-235,165 / 25,185-235,245 → ×1.5 + (165,437.5)
pub const SETTINGSHUB_BTNS: [(i32, i32, i32, i32); 3] = [
    (202, 475, 517, 565), // 图像设置
    (202, 595, 517, 685), // 声音设置
    (202, 715, 517, 805), // 游戏设置
];
/// hub 按钮命中（0=图像 / 1=声音 / 2=游戏）。
pub fn settingshub_hit(x: i32, y: i32) -> Option<usize> {
    SETTINGSHUB_BTNS.iter().position(|&(x0, y0, x1, y1)| x >= x0 && x <= x1 && y >= y0 && y <= y1)
}
