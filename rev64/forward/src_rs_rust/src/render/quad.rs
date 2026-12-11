//! quad — 平台无关的场景显示列表（DrawTarget → GPU quad 批次）
//! 与 CPU 像素合成共用 asset::build_scene（布局单一真值，CODE_STYLE §13）。
use crate::asset::{self, Tex};

/// 一个纹理矩形（dst 为画布像素坐标，src 为纹理像素坐标）
#[derive(Clone, Debug)]
pub(crate) struct Quad {
    pub(crate) tex: Tex,
    pub(crate) sx0: u32,
    pub(crate) sy0: u32,
    pub(crate) sw: u32,
    pub(crate) sh: u32,
    pub(crate) dx0: f32,
    pub(crate) dy0: f32,
    pub(crate) dw: f32,
    pub(crate) dh: f32,
    /// 线性 tint（RGB 乘法 + alpha），纯色 quad 用 White 纹理承载
    pub(crate) tint: [f32; 4],
}

/// 收集 asset::build_scene 发出的所有绘制指令，供 GPU 一次性上传/绘制
#[derive(Default)]
pub(crate) struct QuadTarget {
    /// ★ 2026-12-10：本帧动态 RGBA（运行时字体文字）quad 数。GPU 显示列表无动态纹理通道
    /// （见 blit_rgba 诚实边界）→ 调用方据此整帧改走 CPU 合成，保证真机文字可见。
    pub dyn_count: usize,
    pub(crate) quads: Vec<Quad>,
}

/// 同一纹理且连续的 quad 合并为一次 draw（减少 draw call，保持图层顺序）
/// 返回 (纹理, quad 起始索引, quad 数量)——GPU 侧据此算顶点 buffer slice 偏移
pub(crate) fn quad_batches(quads: &[Quad]) -> Vec<(Tex, usize, usize)> {
    let mut out: Vec<(Tex, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < quads.len() {
        let tex = quads[i].tex;
        let mut j = i + 1;
        while j < quads.len() && quads[j].tex == tex { j += 1; }
        out.push((tex, i, j - i));
        i = j;
    }
    out
}

impl asset::DrawTarget for QuadTarget {
    fn blit(&mut self, tex: Tex, sx0: u32, sy0: u32, sw: u32, sh: u32,
            dx0: usize, dy0: usize, dw: usize, dh: usize, tint: [u8; 4]) {
        if dw == 0 || dh == 0 || sw == 0 || sh == 0 { return; }
        self.quads.push(Quad {
            tex, sx0, sy0, sw, sh,
            dx0: dx0 as f32, dy0: dy0 as f32, dw: dw as f32, dh: dh as f32,
            tint: [tint[0] as f32 / 255.0, tint[1] as f32 / 255.0,
                   tint[2] as f32 / 255.0, tint[3] as f32 / 255.0],
        });
    }
    fn fill(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, color: [u8; 4]) {
        if dw == 0 || dh == 0 { return; }
        self.quads.push(Quad {
            tex: Tex::White, sx0: 0, sy0: 0, sw: 1, sh: 1,
            dx0: dx0 as f32, dy0: dy0 as f32, dw: dw as f32, dh: dh as f32,
            tint: [color[0] as f32/255.0, color[1] as f32/255.0,
                   color[2] as f32/255.0, color[3] as f32/255.0],
        });
    }
    fn blit_rgba(&mut self, _rgba: &[u8], _sw: u32, _sh: u32,
                 _dx0: usize, _dy0: usize, _dw: usize, _dh: usize) {
        self.dyn_count += 1;
        // ★ 诚实边界：GPU 显示列表只有 Tex 枚举纹理通道，无动态 RGBA 缓冲通道。
        //   运行时字光栅化（原版字体 data_029）只走 CPU 合成路径（MuMu 当前验证路径，
        //   GPU 直出屏未验证——WGPU_RENDER_DESIGN）。GPU 暂不绘制动态文字，明确标注不静默。
        //   若将来 GPU 直出屏成为验证路径，须补动态纹理上传（bind_groups 动态通道）。
    }
    fn dim(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, num: u32, den: u32) {
        // CPU 行为 = RGB × num/den；等价 GPU 黑半透明覆盖 alpha = 1-num/den
        let alpha = 1.0 - (num as f32 / den.max(1) as f32);
        self.quads.push(Quad {
            tex: Tex::White, sx0: 0, sy0: 0, sw: 1, sh: 1,
            dx0: dx0 as f32, dy0: dy0 as f32, dw: dw as f32, dh: dh as f32,
            tint: [0.0, 0.0, 0.0, alpha],
        });
    }
    fn piece(&mut self, hidden: bool, sc: usize, sr: usize, cell_w: usize, cell_h: usize,
             _uv_h: usize, cx: f32, cy: f32, pw: usize, ph: usize, _base: [u8; 3],
             lighten: u8) {
        if pw == 0 || ph == 0 || cell_w == 0 || cell_h == 0 { return; }
        // ★ ROUND_52d 行动方微亮：GPU 显示列表只能表达【乘法】tint（shader `t.rgb*i.tint.rgb`），
        //   与 CPU 的精确加法 `saturating_add(lighten)` 不同。乘法近似 1+lighten/255 提亮方向一致
        //   （24/255≈9%：c=150 → +13.5，CPU 加法 +24）。判据在 CPU 路径（compose_board_rgba），
        //   GPU 仅为方向性微亮提示，非精确像素契约（设备 PENDING，无 GPU 像素判据）。
        let k = 1.0 + lighten as f32 / 255.0;
        self.quads.push(Quad {
            tex: if hidden { Tex::PieceBack } else { Tex::PieceFront },
            sx0: sc as u32 * cell_w as u32,
            sy0: sr as u32 * cell_h as u32,
            sw: cell_w as u32,
            sh: cell_h as u32,
            dx0: cx - pw as f32 * 0.5, dy0: cy - ph as f32 * 0.5,
            dw: pw as f32, dh: ph as f32,
            tint: [k, k, k, 1.0],
        });
    }
}

/// 生成场景 quad 列表（布局唯一真值在 asset::build_scene）
pub(crate) fn scene_quads(w: usize, h: usize,
                   board: Option<&crate::state::State>,
                   screen: crate::ui::Screen,
                   stats: Option<&crate::evt::EventCounter>) -> Vec<Quad> {
    scene_quads_meta(w, h, board, screen, stats).0
}

/// 同 scene_quads，但附带**动态 RGBA quad 数**（>0 = 本帧含运行时字体文字，
/// GPU 路径画不了 → 调用方须走 CPU 合成）。
pub(crate) fn scene_quads_meta(w: usize, h: usize,
                   board: Option<&crate::state::State>,
                   screen: crate::ui::Screen,
                   stats: Option<&crate::evt::EventCounter>) -> (Vec<Quad>, usize) {
    let mut t = QuadTarget::default();
    asset::build_scene(&mut t, w, h, board, screen, stats);
    (t.quads, t.dyn_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_scene_has_background_and_buttons() {
        let q = scene_quads(450, 800, None, crate::ui::Screen::Menu, None);
        // ★ 2026-12-10 用户选 2：非原版按钮/房子位图已删除，主菜单只剩原版背景。
        assert_eq!(q[0].tex, Tex::MenuBg, "第一层是原版背景");
        for x in &q {
            assert!(x.dw > 0.0 && x.dh > 0.0, "quad 尺寸必须正");
        }
    }
    #[test]
    fn game_scene_has_board_background() {
        let q = scene_quads(450, 800, None, crate::ui::Screen::Game, None);
        assert!(!q.is_empty());
        assert_eq!(q[0].tex, Tex::BoardBg, "第一层必须是棋盘背景");
    }
    #[test]
    fn game_scene_emits_one_quad_per_piece() {
        let layout = [3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5,
                      4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7];
        let st = crate::gametest::init_from_layout_30(&layout, crate::state::MODE_LAY);
        let n = st.cells.iter().filter(|c| !c.is_empty()).count();
        assert!(n > 0, "开局必须有子");
        let q = scene_quads(450, 800, Some(&st), crate::ui::Screen::Game, None);
        let pieces = q.iter().filter(|x| x.tex == Tex::PieceFront || x.tex == Tex::PieceBack).count();
        assert_eq!(pieces, n, "棋子 quad 数必须等于棋盘非空子数");
    }
    #[test]
    fn gpu_prewarm_covers_all_tex_variants() {
        // ★ 防静默降级（CODE_STYLE §9）：asset::Tex 每加一个变体，gpu.rs 的 ALL_TEX 必须同步预热，
        //   否则该纹理的 quad 在 build_vertices 取不到尺寸 → GPU 帧失败 → 静默回落 CPU。
        let asset = include_str!("../asset/mod.rs");
        let gpu = include_str!("gpu.rs");
        let enum_body = asset
            .split("enum Tex {") // 可见性无关（pub / pub(crate) 均可），防枚举声明前缀改动误伤
            .nth(1)
            .and_then(|s| s.split('}').next())
            .expect("Tex 枚举存在");
        let variants: Vec<&str> = enum_body
            .lines()
            .map(|l| l.split("//").next().unwrap_or("").trim().trim_end_matches(',').trim())
            .filter(|n| !n.is_empty() && n.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false))
            .collect();
        assert!(variants.len() >= 15, "Tex 变体数异常: {}", variants.len());
        let all_tex = gpu.split("const ALL_TEX: &[Tex] = &[").nth(1)
            .and_then(|s| s.split("];").next()).expect("ALL_TEX 存在");
        for v in variants {
            assert!(all_tex.contains(&format!("Tex::{}", v)),
                    "纹理 {} 未加入 gpu.rs ALL_TEX（会导致该屏态静默降级 CPU）", v);
        }
    }

    /// ★ 2026-12-11（用户"☰ 这不显示了"）：对局态必须画 ☰/↩ 两个入口图标。
    ///   图集 = 原版截图裁剪（S3 派生），几何 = 原版实测中心 + 半径 35。
    ///   突变：删 popup_game 绘制 → 0 quad → FAIL。
    #[test]
    fn game_screen_draws_imen_icons() {
        let layout = [3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5,
                      4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7];
        let st = crate::gametest::init_from_layout_30(&layout, crate::state::MODE_LAY);
        let q = scene_quads(450, 800, Some(&st), crate::ui::Screen::Game, None);
        let n = q.iter().filter(|x| x.tex == crate::asset::Tex::ImenHamburger).count();
        assert_eq!(n, 2, "对局态应画 ☰ 与 ↩ 两个图标，实得 {}", n);
    }

    /// ☰ 菜单面板底 = **原版 popup.png 纹理**（datah_006 显式 image="popup.cfg" → data_115）。
    ///   历史：2026-12-07 曾删自绘 t.dim；2026-12-08 按截图恢复 t.dim；2026-12-11 找到真正的
    ///   原版 popup.png 纹理（24×24，中心黑 α204/边灰105）后改用纹理。
    ///   突变改回自绘 dim/平坦色块 → 无 Tex::PopupPanel quad → FAIL。
    #[test]
    fn ingamemenu_has_original_panel_background() {
        let layout = [3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5,
                      4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7];
        let st = crate::gametest::init_from_layout_30(&layout, crate::state::MODE_LAY);
        let q = scene_quads(450, 800, Some(&st), crate::ui::Screen::IngameMenu, None);
        let d = q.iter().find(|x| x.tex == crate::asset::Tex::PopupPanel);
        assert!(d.is_some(),
            "☰ 菜单必须渲染原版 popup.png 面板（data_115；突变改回自绘 → FAIL）");
    }
}

#[cfg(test)]
mod dyn_text_tests {
    use super::*;
    use crate::ui::Screen;

    /// ★ 2026-12-10：含运行时文字的场景必须报告 dyn_count>0（GPU 路径画不了 → 调用方走 CPU）。
    /// 突变：blit_rgba 不计数 → has_text=false → FAIL。
    #[test]
    fn settings_scene_reports_dynamic_text() {
        let st = crate::state::State::new();
        let (_q, dyn_n) = scene_quads_meta(450, 800, Some(&st), Screen::Settings, None);
        assert!(dyn_n > 0, "声音设置含运行时文字（开/关等）→ dyn_count 必须 >0，实测 {}", dyn_n);
    }

    /// 动态文字数 = 场景里真正用运行时字体渲染的元素数：
    ///   主菜单 = 纯原版背景 + 皮肤按钮（无运行时文字）→ 0（声音设置入口已移入游戏设置弹窗）；
    ///   游戏设置含「声音设置」按钮标签（运行时字体）→ >0；
    ///   难度弹窗 = 图集文字 + 按钮位图 → 0（不误触发 CPU 回退）。
    #[test]
    fn dynamic_text_count_matches_scene_content() {
        let (_q, dyn_menu) = scene_quads_meta(450, 800, None, Screen::Menu, None);
        assert_eq!(dyn_menu, 0, "主菜单为纯图集场景（无运行时文字）→ 不应回退 CPU，实测 {}", dyn_menu);
        let st = crate::state::State::new();
        let (_q, dyn_gset) = scene_quads_meta(450, 800, Some(&st), Screen::GameSet, None);
        assert!(dyn_gset > 0, "游戏设置含运行时文字（声音设置标签）→ 必须 >0，实测 {}", dyn_gset);
        let (_q, dyn_diff) = scene_quads_meta(450, 800, Some(&st), Screen::Difficulty, None);
        assert_eq!(dyn_diff, 0, "难度弹窗为纯图集场景 → 不应回退 CPU，实测 {}", dyn_diff);
    }
}
