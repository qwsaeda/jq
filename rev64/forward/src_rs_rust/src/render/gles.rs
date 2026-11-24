//! gles_render — 保留触摸坐标 → cell 映射（渲染几何真值，与 asset::build_scene 同源）
//! ★ 2026-11-23 死路径清理：旧的 wgpu surface/device/clear_frame/offscreen_render_* 全部删除，
//!   唯一 device 通路已迁入 render/gpu.rs::create_wgpu_device；出屏由 GpuRenderer 独占。
#[cfg(target_os = "android")]
pub(crate) mod gles_render {
    use crate::state::State;
    use crate::ui::Rect;

    // ---- 触摸坐标 → cell 映射（对齐 C OnTouch 归一化 [0,1]² + 等比缩放 + yoff 居中，da36d6bc）----
    // ★ touch_base_coord 唯一真值在 super::coord（消除双份漂移），view_to_cell 直接复用

    /// view 坐标 → 棋盘 cell 索引（base 坐标下 cell 中心公式，row0=底蓝底线）
    pub fn view_to_cell(vx: i32, vy: i32, view_w: i32, view_h: i32) -> Option<usize> {
        let (bx, by) = super::super::coord::touch_base_coord(vx, vy, view_w, view_h);
        // ★ ROUND_14 D4-N1：边界判定提为平台无关的 coord::cell_from_base（单一真值源，桌面可测）。
        //   生产链 view_to_cell 与桌面单测共用同一函数，杜绝"修了 android 模块但测不到"。
        super::super::coord::cell_from_base(bx, by)
    }

    /// 按钮归一化命中（nx=x/view_w, ny=y/view_h vs 720×1280 基准归一化）
    /// 给定 view 坐标 + 按钮在 720×1280 基准的 rect，判命中
    pub fn button_hit(vx: i32, vy: i32, view_w: i32, view_h: i32, btn: &Rect) -> bool {
        let nx = if view_w > 0 { vx as f32 / view_w as f32 } else { 0.0 };
        let ny = if view_h > 0 { vy as f32 / view_h as f32 } else { 0.0 };
        // 按钮归一化（720×1280 基准）
        let bx = btn.x as f32 / 720.0;
        let by = btn.y as f32 / 1280.0;
        let bw = btn.w as f32 / 720.0;
        let bh = btn.h as f32 / 1280.0;
        nx >= bx && nx <= bx + bw && ny >= by && ny <= by + bh
    }

}

