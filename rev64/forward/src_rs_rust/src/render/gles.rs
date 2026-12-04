//! gles_render — 保留触摸坐标 → cell 映射（渲染几何真值，与 asset::build_scene 同源）
//! ★ 2026-11-23 死路径清理：旧的 wgpu surface/device/clear_frame/offscreen_render_* 全部删除，
//!   唯一 device 通路已迁入 render/gpu.rs::create_wgpu_device；出屏由 GpuRenderer 独占。
#[cfg(target_os = "android")]
pub(crate) mod gles_render {
    // ★ D1 审计（2026-12-04）：`use crate::ui::Rect` 已删——button_hit（唯一使用者）已移除。

    // ---- 触摸坐标 → cell 映射（对齐 C OnTouch 归一化 [0,1]² + 等比缩放 + yoff 居中，da36d6bc）----
    // ★ touch_base_coord 唯一真值在 super::coord（消除双份漂移），view_to_cell 直接复用

    /// view 坐标 → 棋盘 cell 索引（base 坐标下 cell 中心公式，row0=底蓝底线）
    pub fn view_to_cell(vx: i32, vy: i32, view_w: i32, view_h: i32) -> Option<usize> {
        let (bx, by) = super::super::coord::touch_base_coord(vx, vy, view_w, view_h);
        // ★ ROUND_14 D4-N1：边界判定提为平台无关的 coord::cell_from_base（单一真值源，桌面可测）。
        //   生产链 view_to_cell 与桌面单测共用同一函数，杜绝"修了 android 模块但测不到"。
        super::super::coord::cell_from_base(bx, by)
    }

    // ★ D1 审计（2026-12-04）：`button_hit` 已删——全仓零引用死代码（GL1 遗留 API，
    //   命中判定生产在 coord.rs/view_to_cell 路径，未接线，非契约）。

}

