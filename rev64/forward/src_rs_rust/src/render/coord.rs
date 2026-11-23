//! 坐标变换 — 唯一真值源（正向开发：基于 C view_to_base / rs_ui_scale 与 datah 720×1280 基准）
//!
//! 规范基准 = 720×1280（datah XML 真值）。所有 UI/几何常量都表达在此基准，
//! 出屏用 base→view 正变换，触摸用 view→base 逆变换，两者严格对称，杜绝各写一套魔数。
//!
//! 变换公式（C jni_bridge.c:388-402 view_to_base / render.c:190-196 rs_ui_scale）：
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


/// ★ 棋子颜色校正（2026-11-23 实测）：atlas 原色(104,152,8) vs 原版真机截图(112,156,0)，
///   原版 app 对棋子做了统一 tint (+8,+4,-8)。CPU/GPU 两条渲染路径共用，保证颜色一致。
#[inline]
pub fn piece_tint(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    (r.saturating_add(8), g.saturating_add(4), b.saturating_sub(8))
}

/// 棋子正面椭圆外形逆平方半径（C piece atlas 真值）。CPU 合成(asset.rs)与 GPU 纹理遮罩(gpu.rs)
/// 必须共用此常量——ROUND_01 D4-06 抓出旧版两处各写 0.22/0.24 魔数，改一处漏一处。
pub const PIECE_ELLIPSE_INV_A: f32 = 0.22;
pub const PIECE_ELLIPSE_INV_B: f32 = 0.24;
#[inline]
pub fn in_piece_ellipse(nx: f32, ny: f32) -> bool {
    ((nx - 0.5).powi(2) / PIECE_ELLIPSE_INV_A + (ny - 0.5).powi(2) / PIECE_ELLIPSE_INV_B) < 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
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