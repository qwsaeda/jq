//! 坐标变换 — 唯一真值源（正向开发：基于 datah 720×1280 基准 + 等比缩放/居中留边公式）
//!
//! 规范基准 = 720×1280（datah XML 真值）。所有 UI/几何常量都表达在此基准，
//! 出屏用 base→view 正变换，触摸用 view→base 逆变换，两者严格对称，杜绝各写一套魔数。
//!
//! 变换公式（等比缩放 + 居中留边，渲染与触摸严格对称）：
//!   s    = min(vw/720, vh/1280)        等比缩放（信箱模式，不拉伸）
//!   xoff = (vw - 720*s)/2              水平居中留边
//!   yoff = (vh - 1280*s)/2             垂直居中留边
//!   view = base*s + off                正变换（渲染）
//!   base = (view - off)/s              逆变换（触摸）

/// 等比缩放 + 居中偏移（正逆变换共用的唯一参数源）
pub struct ViewTransform {
    pub s: f32,
    pub xoff: f32,
    pub yoff: f32,
}

impl ViewTransform {
    pub fn new(view_w: i32, view_h: i32) -> Self {
        let sx = view_w.max(1) as f32 / 720.0;
        let sy = view_h.max(1) as f32 / 1280.0;
        let s = sx.min(sy).max(1e-6);
        let xoff = (view_w as f32 - 720.0 * s) * 0.5;
        let yoff = (view_h as f32 - 1280.0 * s) * 0.5;
        Self { s, xoff, yoff }
    }

    /// base → view 正变换（渲染几何摆放）
    #[inline]
    pub fn to_view(&self, bx: f32, by: f32) -> (f32, f32) {
        (bx * self.s + self.xoff, by * self.s + self.yoff)
    }

    /// view → base 逆变换（触摸命中）
    #[inline]
    pub fn to_base(&self, vx: f32, vy: f32) -> (f32, f32) {
        ((vx - self.xoff) / self.s, (vy - self.yoff) / self.s)
    }
}

/// view 坐标 → 720×1280 基准坐标（兼容旧调用：touch_base_coord）
pub fn touch_base_coord(vx: i32, vy: i32, view_w: i32, view_h: i32) -> (f32, f32) {
    ViewTransform::new(view_w, view_h).to_base(vx as f32, vy as f32)
}

/// ★ 棋盘格几何【唯一真值源】（720×1280 基准；原版 datah 棋盘图实测）：
///   cell 中心 x = BG_COL0_CX + col*BG_COL_W（col 0..4）；
///   image_row 0..5 → BG_ROW0_CY + row*BG_ROW_H；6..11 → BG_ROW6_CY + (row-6)*BG_ROW_H。
///   渲染（asset.rs::build_scene）与触摸（本文件 cell_from_base）必须共用这一套，
///   否则"画点 ≠ 触点"——历史坐标错位 bug 的根因就是两处各写一份魔数。
/// ★ 720 基准 ↔ 900 系虚拟坐标 换算（历史命中常量口径：命中区用 900 系书写，
///   view_to_cell/base_rect 用 720 基准，故 OnTouch 先 base*VIRTUAL_900 再各命中区 *VIRTUAL_720）。
///   定义成常量消除 jni.rs 里散落 8 处的裸 `0.8` 魔数（0.8 = 1/1.25）。
pub const VIRTUAL_900: f32 = 1.25;
pub const VIRTUAL_720: f32 = 0.8;

pub const BG_COL0_CX: f32 = 78.5;
pub const BG_COL_W: f32 = 140.5;
pub const BG_ROW0_CY: f32 = 222.0;
pub const BG_ROW_H: f32 = 71.0;
pub const BG_ROW6_CY: f32 = 822.0;

/// ★ ROUND_14 D4-N1：base 坐标 → 棋盘 cell 索引（平台无关，生产 view_to_cell 与桌面单测共用）。
///   越界判定用【未 clamp】的浮点列/行（容差 ±0.5 格 = 半格命中区）——旧版先 clamp 后判
///   使越界判定成死码，棋盘外触摸被 clamp 到边缘格误命中。
pub fn cell_from_base(bx: f32, by: f32) -> Option<usize> {
    let col_f = (bx - BG_COL0_CX) / BG_COL_W;
    if !(-0.5..=4.5).contains(&col_f) {
        return None;
    }
    let row_f = if by < BG_ROW6_CY {
        (by - BG_ROW0_CY) / BG_ROW_H
    } else {
        6.0 + (by - BG_ROW6_CY) / BG_ROW_H
    };
    if !(-0.5..=11.5).contains(&row_f) {
        return None;
    }
    let col = col_f.round().clamp(0.0, 4.0) as usize;
    let image_row = row_f.round().clamp(0.0, 11.0) as i32;
    let device_row = 11 - image_row;
    if !(0..12).contains(&device_row) {
        return None;
    }
    Some(device_row as usize * 5 + col)
}


/// ★ 棋子颜色：完全正向自主设计（2026-11-23）——直接用验证过的原版棋子图集(datah_183)原色，
///   不再按来源存疑的 orig_*.png 做 tint。恒等函数保留结构，CPU/GPU 两条路径共用同一色值。
#[inline]
pub fn piece_tint(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    (r, g, b)
}

/// ★ 对局态 ☰/↩ 图标：唯一真值——720 基准中心 + 半径。渲染(asset.rs)与触摸命中(jni.rs)共用，
///   保证"画在哪就能点哪"（AUDIT_CHECKLIST §7 屏态×触摸×绘制交叉）。
pub const ICON_CENTERS_720: [(f32, f32); 2] = [(217.6, 699.2), (500.0, 698.4)];
pub const ICON_R: f32 = 35.0;            // 触摸命中半径
pub const ICON_DRAW_W: f32 = 51.0;       // 绘制宽（720基准，自主设计：略小于命中区，避免图标溢出可点区）
pub const ICON_DRAW_H: f32 = 48.0;

/// ★ 用户 2026-11-24 指正"谁让你设计成椭圆棋子"——原版棋子【不是椭圆】。
///   实测 piece_atlas.png 每格 53×40 四角全不透明（2120/2120 像素），是矩形渐变块+白字；
///   旧的 in_piece_ellipse 把我方棋子硬裁成椭圆 = 自创形状，非原版真值。
///   现改为矩形（恒 true）——棋子按图集原样显示。常量保留但不再用于裁形。
pub const PIECE_ELLIPSE_INV_A: f32 = 0.22; // 废弃（保留兼容，不再用于裁形）
pub const PIECE_ELLIPSE_INV_B: f32 = 0.24; // 废弃
#[inline]
pub fn in_piece_ellipse(_nx: f32, _ny: f32) -> bool {
    true // 矩形棋子：整格不透明，不再裁椭圆
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_from_base_outside_board_returns_none() {
        // ★ ROUND_14 D4-N1：棋盘外触摸必须返回 None（旧版 clamp 后误命中边缘格）
        assert_eq!(cell_from_base(-100.0, 500.0), None, "x 远小于棋盘");
        assert_eq!(cell_from_base(900.0, 500.0), None, "x 远大于棋盘");
        assert_eq!(cell_from_base(300.0, -100.0), None, "y 远小于棋盘");
        assert_eq!(cell_from_base(300.0, 1400.0), None, "y 远大于棋盘");
        // 半格容差边缘：恰在边界内应命中，超出半格外应 None
        assert!(cell_from_base(78.5 - 70.0, 222.0).is_some(), "半格内边缘命中");
        assert_eq!(cell_from_base(78.5 - 72.0, 222.0), None, "超出半格 None");
    }

    #[test]
    fn cell_from_base_centers_hit_correct_cell() {
        // 边缘格/中心格正常命中（修复边界不能破坏合法触摸）
        assert_eq!(cell_from_base(78.5, 222.0), Some(55));  // col0 image_row0 → device_row11
        assert_eq!(cell_from_base(640.5, 1177.0), Some(4)); // col4 image_row11 → device_row0
        assert!(cell_from_base(360.0, 700.0).is_some(), "棋盘中心必命中某格");
    }

    #[test]
    fn inverse_roundtrip_16_9_and_20_9() {
        for (w, h) in [(900, 1600), (1236, 2664), (720, 1280), (1080, 1920)] {
            let t = ViewTransform::new(w, h);
            for &(bx, by) in &[(216.0, 720.0), (496.0, 720.0), (360.0, 640.0)] {
                let (vx, vy) = t.to_view(bx, by);
                let (rx, ry) = t.to_base(vx, vy);
                assert!((rx - bx).abs() < 0.01 && (ry - by).abs() < 0.01,
                        "{}x{} base({},{}) → view({},{}) → base({},{})",
                        w, h, bx, by, vx, vy, rx, ry);
            }
        }
    }
    #[test]
    fn canonical_anchors() {
        let t = ViewTransform::new(900, 1600);
        assert!((t.s - 1.25).abs() < 1e-4 && t.yoff.abs() < 1e-4);
        let t2 = ViewTransform::new(1236, 2664);
        assert!(t2.s > 1.7 && t2.yoff > 200.0, "20:9 应有等比缩放+垂直留边: s={} yoff={}", t2.s, t2.yoff);
    }
}