//! 文字光栅化域 —— ★ 2026-12-08 用户"我要的是原版出处"修正
//!
//! 背景：此前文字走【自烘焙图集】（make_*_atlas.py 用 PIL 把 data_font_all.ttf 烘焙成 PNG），
//! 用户"你自己画的UI全删除"据此删除。本模块实锤：`data_font_all.ttf` **逐字节 = 原版 .pak
//! 资源 data_029**（1,578,092B，manifest 登记，TrueType 魔数）→ 原版字体**一直在库**，
//! 文字有**原版出处**。本模块改为**运行时直接用原版字体光栅化**（ab_glyph，纯 Rust），
//! 替代自烘焙 PNG → 零自造中间产物，纯原版出处。
//!
//! 出处链：字形 = 原版字体（data_029，字节级一致）；字符串 = 原版 datah XML `text=` 属性。
//! 判据：`text_rasterizer_tests`（字体加载 + 中文字形非空 + 图集行布局）。
//! 防回流：`ui_source_check.py` Check F 禁 text_rows/dlg_label 自烘焙调用回流（改为本模块）。

use ab_glyph::{Font, FontVec, Glyph, PxScale};

/// ★ 原版字体资源：data_029（pak 解包）= data_font_all.ttf（字节级一致，实锤）。
///   嵌入 so 供运行时光栅化（1.58MB，CJK 全字）。
const ORIGINAL_FONT: &[u8] = include_bytes!("../../assets/data_font_all.ttf");

/// 光栅化对齐（与原版 datah XML align= 同源）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
}

/// 图集行规格（文字 + 对齐 + 颜色）
#[derive(Clone, Copy)]
pub(crate) struct RowSpec {
    pub text: &'static str,
    pub align: Align,
    pub color: [u8; 4],
}

impl RowSpec {
    pub(crate) const fn new(text: &'static str, align: Align) -> Self {
        Self { text, align, color: [255, 255, 255, 255] }
    }
    pub(crate) const fn with_color(text: &'static str, align: Align, color: [u8; 4]) -> Self {
        Self { text, align, color }
    }
}

/// 需要运行时从原版字体光栅化的文字图集（替换自烘焙 PNG）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TextAtlasKind {
    /// 共享弹窗按钮图集（forward_text_atlas，28 行，行高 40）
    DlgBatch,
    Difficulty,
    GameSet,
    NewGame,
    Exit,
    Sound,
    GameInfo,
}

use Align::*;
const C: Align = Center;
const R: Align = Right;
const L: Align = Left;

// ★ 数据源 = 原版 datah XML text= + 原版字体字号（make_*.py 实测）。逐条有原版出处。
// 共享按钮图集：行号 = DLG 常量行号（gen_forward_text_atlas.py 裁剪后新行序）
// row3=确定 row4=取消 row9=确定 row10=取消 row11=翻棋 row12=布局
// row13-20=☰菜单8 row24=对局信息 row25=复盘 row26=删除 row27=返回
const DLG_BATCH_ROWS: &[RowSpec] = &[
    RowSpec::new("", C), RowSpec::new("", C), RowSpec::new("", C),
    RowSpec::new("确定", L), RowSpec::new("取消", L),
    RowSpec::new("", C), RowSpec::new("", C), RowSpec::new("", C), RowSpec::new("", C),
    RowSpec::new("确定", L), RowSpec::new("取消", L),
    RowSpec::new("翻棋", L), RowSpec::new("布局", L),
    RowSpec::new("重新开始", L), RowSpec::new("悔棋", L), RowSpec::new("电脑变着", L),
    RowSpec::new("游戏规则", L), RowSpec::new("功能设置", L), RowSpec::new("战况统计", L),
    RowSpec::new("软件信息", L), RowSpec::new("退出程序", L),
    RowSpec::new("", C), RowSpec::new("", C), RowSpec::new("", C),
    RowSpec::new("对局信息", L), RowSpec::new("复盘", L), RowSpec::new("删除", L), RowSpec::new("返回", L),
];
const DIFF_ROWS: &[RowSpec] = &[
    RowSpec::new("新手区:", C), RowSpec::new("中级区:", C),
    RowSpec::new("高级区:", C), RowSpec::new("好友区:", C),
    RowSpec::new("布局", C), RowSpec::new("翻棋", C),
];
const GAMESET_ROWS: &[RowSpec] = &[
    RowSpec::new("游戏设置", C), RowSpec::new("和棋:", R), RowSpec::new("大本营:", R),
    RowSpec::new("吃地雷:", R), RowSpec::new("吃军旗:", R),
    RowSpec::new("开", C), RowSpec::new("关", C),
    RowSpec::new("确定", C), RowSpec::new("取消", C),
];
const NEWGAME_ROWS: &[RowSpec] = &[
    RowSpec::new("新局", C), RowSpec::new("玩法:", R), RowSpec::new("明暗棋:", R),
    RowSpec::new("布局明棋", C), RowSpec::new("翻棋暗棋", C),
    RowSpec::new("确定", C), RowSpec::new("取消", C),
];
const EXIT_ROWS: &[RowSpec] = &[
    RowSpec::new("真的要退出吗？", C), RowSpec::new("您真的要悔棋吗？", C),
    RowSpec::new("您真的要认输吗？", C), RowSpec::new("确定", C), RowSpec::new("取消", C),
];
const SOUND_ROWS: &[RowSpec] = &[
    // ★ 2026-12-08 深夜：标题在 Dialog 浅灰面板上染黑（text_rows tint=[0,0,0,255]）。
    //   烘焙 [227,226,226] 仅作无 tint 兜底色；旧"标题浅灰 (227,226,226)"唯一依据是
    //   已作废 sound.png 实测 + "深炭灰面板上黑不可见"推断，撤销（Title color="black"）。
    RowSpec::with_color("声音设置", C, [227, 226, 226, 255]),
    RowSpec::new("静音模式:", L), RowSpec::new("按键声音:", L), RowSpec::new("音量:", L),
];
const GAMEINFO_ROWS: &[RowSpec] = &[
    RowSpec::new("对局信息", C), RowSpec::new("蓝方", C), RowSpec::new("红方", C),
    RowSpec::new("步数", C), RowSpec::new("回合", C),
    RowSpec::new("复盘", C), RowSpec::new("删除", C), RowSpec::new("返回", C),
];

impl TextAtlasKind {
    /// 返回 (rows, row_h, font_px, min_w)
    pub(crate) fn spec(self) -> (&'static [RowSpec], u32, u32, u32) {
        match self {
            TextAtlasKind::DlgBatch => (DLG_BATCH_ROWS, 40, 38, 460),
            TextAtlasKind::Difficulty => (DIFF_ROWS, 46, 38, 220),
            TextAtlasKind::GameSet => (GAMESET_ROWS, 46, 38, 220),
            TextAtlasKind::NewGame => (NEWGAME_ROWS, 46, 38, 220),
            TextAtlasKind::Exit => (EXIT_ROWS, 46, 38, 220),
            TextAtlasKind::Sound => (SOUND_ROWS, 40, 30, 220),
            TextAtlasKind::GameInfo => (GAMEINFO_ROWS, 46, 38, 220),
        }
    }

    /// 运行时光栅化（原版字体）
    pub(crate) fn rasterize(self) -> (Vec<u8>, u32, u32) {
        let (rows, row_h, font_px, min_w) = self.spec();
        let (mut buf, w, h) = rasterize_atlas(rows, row_h, font_px, min_w);
        // 逐行颜色（RowSpec.color 烘焙进 alpha 字；非白行覆盖）
        for (i, spec) in rows.iter().enumerate() {
            if spec.color != [255, 255, 255, 255] {
                let y0 = (i as u32 * row_h) as usize;
                let y1 = ((i as u32 + 1) * row_h).min(h) as usize;
                for y in y0..y1 {
                    for x in 0..(w as usize) {
                        let di = (y * (w as usize) + x) * 4;
                        if buf[di + 3] > 0 {
                            buf[di] = spec.color[0];
                            buf[di + 1] = spec.color[1];
                            buf[di + 2] = spec.color[2];
                        }
                    }
                }
            }
        }
        (buf, w, h)
    }
}

/// 原版字体解析缓存（OnceLock）：render_string 每次调用不重复 1.5MB 拷贝+解析。
/// 字体字节是 const（编译期嵌入），解析一次后复用。
static FONT_CACHE: std::sync::OnceLock<Option<FontVec>> = std::sync::OnceLock::new();

fn cached_font() -> Option<&'static FontVec> {
    FONT_CACHE.get_or_init(|| FontVec::try_from_vec(ORIGINAL_FONT.to_vec()).ok()).as_ref()
}

/// 单字符串 → RGBA 位图（原版字体，透明底 + 白字）。
/// 返回 (rgba, w, h)。失败返回 None（字体损坏/空串）。
/// ★ 与原版引擎语义同源：光栅化原版字体字形，非自烘焙。
pub(crate) fn render_string(s: &str, font_px: u32, color: [u8; 4]) -> Option<(Vec<u8>, u32, u32)> {
    if s.is_empty() || font_px == 0 {
        return None;
    }
    let font = cached_font()?;
    let scale = PxScale { x: font_px as f32, y: font_px as f32 };
    let upm = font.units_per_em()?.max(1.0);
    let k = font_px as f32 / upm;
    let ascent = font.ascent_unscaled() * k;
    let descent = font.descent_unscaled() * k;

    // 计算总宽 + 每字符 glyph
    let mut glyphs: Vec<(Glyph, f32)> = Vec::new();
    let mut pen_x = 0.0f32;
    for ch in s.chars() {
        let gid = font.glyph_id(ch);
        let glyph = gid.with_scale(scale);
        let advance = font.h_advance_unscaled(gid) * k;
        glyphs.push((glyph, pen_x));
        pen_x += advance;
    }
    let total_w = if pen_x > 0.0 { pen_x.ceil() as u32 } else { font_px };

    // 计算包围盒（含 ascent/descent）
    let h = (ascent - descent).ceil().max(1.0) as u32;
    let w = total_w.max(1);
    let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];

    for (glyph, gx) in &glyphs {
        let Some(outline) = font.outline_glyph(glyph.clone()) else { continue };
        let b = outline.px_bounds();
        let ox = (gx + b.min.x - ascent * 0.0) as i32;
        let oy = (ascent + b.min.y).max(0.0) as u32;
        let gw = b.width().ceil() as u32;
        let gh = b.height().ceil() as u32;
        outline.draw(|x, y, v| {
            let px = ox + x as i32;
            let py = oy + y;
            if px < 0 || py >= h || px as u32 >= w {
                return;
            }
            let di = ((py as usize) * (w as usize) + (px as usize)) * 4;
            let a = (v * 255.0) as u8;
            if a == 0 {
                return;
            }
            // 合成（白字 + 色 tint；alpha 直通）
            if buf[di + 3] == 0 {
                buf[di] = color[0];
                buf[di + 1] = color[1];
                buf[di + 2] = color[2];
                buf[di + 3] = a;
            } else {
                // 重叠：取最大 alpha
                buf[di + 3] = buf[di + 3].max(a);
            }
            let _ = (gw, gh);
        });
    }
    Some((buf, w, h))
}

/// 字串列表 → 竖排行图集（每行一行，行高 row_h）。
/// 与原版 dlg_batch/make_*_atlas 同布局语义：字形垂直居中，x 按各行 align。
/// 返回 (rgba, width, height)。行宽 = max(所有行字形宽, min_w)。
pub(crate) fn rasterize_atlas(
    rows: &[RowSpec],
    row_h: u32,
    font_px: u32,
    min_w: u32,
) -> (Vec<u8>, u32, u32) {
    // 先光栅化每行
    let mut row_bufs: Vec<(Vec<u8>, u32, u32)> = Vec::new();
    let mut max_w = min_w;
    for spec in rows {
        match render_string(spec.text, font_px, [255, 255, 255, 255]) {
            Some((buf, w, h)) => {
                max_w = max_w.max(w);
                row_bufs.push((buf, w, h));
            }
            None => row_bufs.push((Vec::new(), 0, 0)),
        }
    }
    let w = max_w.max(1);
    let h = row_h * rows.len() as u32;
    let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
    for (i, ((rbuf, rw, rh), spec)) in row_bufs.iter().zip(rows.iter()).enumerate() {
        if rbuf.is_empty() || *rw == 0 || *rh == 0 {
            continue;
        }
        let x = match spec.align {
            Align::Left => 2u32,
            Align::Center => w.saturating_sub(*rw) / 2,
            Align::Right => w.saturating_sub(*rw),
        };
        let y = i as u32 * row_h + row_h.saturating_sub(*rh) / 2;
        for (dy, row_y) in (0..*rh).enumerate() {
            let ty = y + row_y;
            if ty >= h {
                break;
            }
            for (col_x, _) in (0..*rw).enumerate() {
                let tx = x + col_x as u32;
                if tx >= w {
                    break;
                }
                let si = ((dy) * (*rw as usize) + (col_x)) * 4;
                let a = rbuf[si + 3];
                if a == 0 {
                    continue;
                }
                let di = ((ty as usize) * (w as usize) + (tx as usize)) * 4;
                out[di] = rbuf[si];
                out[di + 1] = rbuf[si + 1];
                out[di + 2] = rbuf[si + 2];
                out[di + 3] = a;
            }
        }
    }
    (out, w, h)
}

#[cfg(test)]
mod text_rasterizer_tests {
    use super::*;

    #[test]
    fn original_font_loads_and_renders_chinese() {
        // 原版字体可加载 + 中文字形非空（原版出处实锤）
        let (buf, w, h) = render_string("游戏设置", 38, [255, 255, 255, 255]).unwrap();
        assert!(w > 0 && h > 0, "光栅化尺寸必须正");
        let lit = buf.iter().skip(3).step_by(4).filter(|&&a| a > 50).count();
        assert!(lit > 10, "中文必须渲染出非空像素，实际 {} 个", lit);
    }

    #[test]
    fn atlas_rows_match_expected_layout() {
        // 图集行布局：每行 row_h，行高与字串数一致
        let rows = [
            RowSpec::new("确定", Align::Center),
            RowSpec::new("取消", Align::Center),
        ];
        let (buf, w, h) = rasterize_atlas(&rows, 46, 38, 220);
        assert_eq!(h, 92, "2 行 × 46");
        assert_eq!(w, 220);
        // 行 0 有字（确定），行 1 有字（取消）
        let row0_lit = buf[..(220 * 46 * 4)].iter().skip(3).step_by(4).filter(|&&a| a > 50).count();
        let row1_lit = buf[(220 * 46 * 4)..].iter().skip(3).step_by(4).filter(|&&a| a > 50).count();
        assert!(row0_lit > 5 && row1_lit > 5, "两行都必须有字");
    }

    #[test]
    fn font_is_original_resource_size() {
        // 原版字体 data_029 = data_font_all.ttf（1,578,092B 字节级一致，实锤）
        assert_eq!(ORIGINAL_FONT.len(), 1_578_092, "原版字体 data_029 尺寸");
    }

    #[test]
    fn all_text_atlas_kinds_rasterize_with_pixels() {
        use TextAtlasKind::*;
        for kind in [DlgBatch, Difficulty, GameSet, NewGame, Exit, Sound, GameInfo] {
            let (buf, w, h) = kind.rasterize();
            assert!(w > 0 && h > 0, "{:?} 尺寸必须正", kind);
            let lit = buf.iter().skip(3).step_by(4).filter(|&&a| a > 50).count();
            assert!(lit > 50, "{:?} 必须渲染出字（亮像素 {}）", kind, lit);
        }
    }

    #[test]
    fn dlg_batch_rows_are_at_expected_indices() {
        // DlgBatch 行号 = DLG 常量行号（3=确定 4=取消 11=翻棋 12=布局 13=重新开始 24=对局信息）
        let (rows, row_h, _, _) = TextAtlasKind::DlgBatch.spec();
        assert_eq!(row_h, 40);
        assert_eq!(rows.len(), 28, "28 行（gen_forward_text_atlas 裁剪后）");
        assert_eq!(rows[3].text, "确定");
        assert_eq!(rows[4].text, "取消");
        assert_eq!(rows[11].text, "翻棋");
        assert_eq!(rows[12].text, "布局");
        assert_eq!(rows[13].text, "重新开始");
        assert_eq!(rows[20].text, "退出程序");
        assert_eq!(rows[24].text, "对局信息");
        assert_eq!(rows[27].text, "返回");
    }
}
