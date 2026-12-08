//! asset::atlas — 图集解码域（从 asset/mod.rs 的 mod imp 拆出，ROUND_重构）。
//! 原版资源 PNG 解码缓存（OnceLock）+ texture_rgba 取数 + decode_png + CpuTarget
//! （CPU 像素合成器，实现 DrawTarget）。纯解码/合成，不依赖场景绘制。
use crate::asset::Tex;
use crate::asset::DrawTarget; // re-export from move_anim.rs
use std::io::Cursor;
    /// 缓存解码结果（避免每帧重复解码 712KB 背景 + 棋子图集）
    static BG_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static ATLAS_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    #[allow(dead_code)] // 原版图集保留供后续弹窗文字复用
    static MENU_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static MENU_BG_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static MENU_BIG_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static MENU_SMALL_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static HOUSE_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static IMEN_ICONS_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static IMEN_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static IMEN_HAMBURGER_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static DIFF_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static GAMESET_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static NEWGAME_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static EXIT_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static SOUND_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    /// ★ 原版共用弹窗文字图集（datah_001 五控件文字：Sound/BtnSound/Volume/确定/取消）
    static DLG_BATCH_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static GAMEINFO_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_NORMAL_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_PRESSED_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_GRAY_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static POPUP_PANEL_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_COLOR2_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static SLIDER_SHAFT_BLUE_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static SLIDER_SHAFT_GRAY_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static SLIDER_THUMB_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();

    /// GPU 上传入口：按逻辑纹理名取解码后的 RGBA（只解码一次，跨帧复用）
    pub(crate) fn texture_rgba(tex: Tex) -> Option<&'static (Vec<u8>, u32, u32)> {
        let slot = match tex {
            Tex::BoardBg => &BG_CACHE,
            Tex::MenuBg => &MENU_BG_CACHE,
            Tex::MenuBig => &MENU_BIG_CACHE,
            Tex::MenuSmall => &MENU_SMALL_CACHE,
            Tex::House => &HOUSE_CACHE,
            Tex::PieceFront | Tex::PieceBack => &ATLAS_CACHE,
            Tex::ImenIcons => &IMEN_ICONS_CACHE,
            Tex::ImenText => &IMEN_TEXT_CACHE,
            Tex::ImenHamburger => &IMEN_HAMBURGER_CACHE,
            Tex::DiffText => &DIFF_TEXT_CACHE,
            Tex::GameSetText => &GAMESET_TEXT_CACHE,
            Tex::NewGameText => &NEWGAME_TEXT_CACHE,
            Tex::ExitText => &EXIT_TEXT_CACHE,
            Tex::SoundText => &SOUND_TEXT_CACHE,
            Tex::DlgBatchText => &DLG_BATCH_TEXT_CACHE,
            Tex::GameInfoText => &GAMEINFO_TEXT_CACHE,
            Tex::BtnNormal => &BTN_NORMAL_CACHE,
            Tex::BtnPressed => &BTN_PRESSED_CACHE,
            Tex::BtnGray => &BTN_GRAY_CACHE,
            Tex::PopupPanel => &POPUP_PANEL_CACHE,
            Tex::BtnColor2 => &BTN_COLOR2_CACHE,
            Tex::SliderShaftBlue => &SLIDER_SHAFT_BLUE_CACHE,
            Tex::SliderShaftGray => &SLIDER_SHAFT_GRAY_CACHE,
            Tex::SliderThumb => &SLIDER_THUMB_CACHE,
            Tex::White => return None, // 白纹理由 GPU 侧 1×1 常量生成
        };
        type DecodeFn = fn() -> Option<(Vec<u8>, u32, u32)>;
        let init: DecodeFn = match tex {
            Tex::BoardBg => || decode_png(include_bytes!("../../assets/board_bg.png")),
            Tex::MenuBg => || decode_png(include_bytes!("../../assets/menu_bg.png")),
            Tex::MenuBig => || decode_png(include_bytes!("../../assets/menu_btn_big.png")),
            Tex::MenuSmall => || decode_png(include_bytes!("../../assets/menu_btn_small.png")),
            Tex::House => || decode_png(include_bytes!("../../assets/icon_house.png")),
            Tex::PieceFront | Tex::PieceBack => || decode_png(include_bytes!("../../assets/piece_atlas.png")),
            Tex::ImenIcons => || decode_png(include_bytes!("../../assets/imen_icons_atlas.png")),
            // ★ 2026-12-08 用户"我要的是原版出处"：文字图集改为【运行时从原版字体 data_029 光栅化】
            //   （替代自烘焙 PNG）。原版字体 data_font_all.ttf 逐字节 = pak 资源 data_029（实锤），
            //   字形/字串全部原版出处。ImenText 未使用（☰ 菜单文字走 DlgBatchText），保留原 PNG。
            Tex::ImenText => || decode_png(include_bytes!("../../assets/imen_text_atlas.png")),
            Tex::ImenHamburger => || decode_png(include_bytes!("../../assets/imen_hamburger_atlas.png")),
            Tex::DiffText => || Some(super::text::TextAtlasKind::Difficulty.rasterize()),
            Tex::GameSetText => || Some(super::text::TextAtlasKind::GameSet.rasterize()),
            Tex::NewGameText => || Some(super::text::TextAtlasKind::NewGame.rasterize()),
            Tex::ExitText => || Some(super::text::TextAtlasKind::Exit.rasterize()),
            Tex::SoundText => || Some(super::text::TextAtlasKind::Sound.rasterize()),
            Tex::DlgBatchText => || Some(super::text::TextAtlasKind::DlgBatch.rasterize()),
            Tex::GameInfoText => || Some(super::text::TextAtlasKind::GameInfo.rasterize()),
            Tex::BtnNormal => || decode_png(include_bytes!("../../assets/btn_normal.png")),
            Tex::BtnPressed => || decode_png(include_bytes!("../../assets/btn_pressed.png")),
            Tex::BtnGray => || decode_png(include_bytes!("../../assets/btn_gray.png")),
            Tex::PopupPanel => || decode_png(include_bytes!("../../assets/popup_panel.png")),
            Tex::BtnColor2 => || decode_png(include_bytes!("../../assets/btn_color2.png")),
            // ★ 原版滑轨真纹理（出处 datah_241/242/244，slider.cfg datah_240/243）
            Tex::SliderShaftBlue => || decode_png(include_bytes!("../../assets/slider_shaft_blue.png")),
            Tex::SliderShaftGray => || decode_png(include_bytes!("../../assets/slider_shaft_gray.png")),
            Tex::SliderThumb => || decode_png(include_bytes!("../../assets/slider_thumb.png")),
            Tex::White => unreachable!(),
        };
        slot.get_or_init(init).as_ref()
    }

    fn decode_png(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(
            png::Transformations::EXPAND
                | png::Transformations::ALPHA
                | png::Transformations::STRIP_16,
        );
        let mut reader = decoder.read_info().ok()?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).ok()?;
        Some((buf[..info.buffer_size()].to_vec(), info.width, info.height))
    }

    /// CPU 目标：保持原逐像素合成语义（最近邻采样 + alpha 混合），桌面离线 UI 门禁继续可用。
    pub(crate) struct CpuTarget {
        out: Vec<u8>,
        w: usize,
        h: usize,
    }
    impl CpuTarget {
        pub(crate) fn new(w: usize, h: usize) -> Self {
            Self { out: vec![0u8; w * h * 4], w, h }
        }
        pub(crate) fn into_rgba(self) -> Vec<u8> { self.out }
    }
    impl DrawTarget for CpuTarget {
        fn blit(&mut self, tex: Tex, sx0: u32, sy0: u32, sw: u32, sh: u32,
                dx0: usize, dy0: usize, dw: usize, dh: usize, tint: [u8; 4]) {
            if dw == 0 || dh == 0 || sw == 0 || sh == 0 { return; }
            let Some((src, tw, th)) = texture_rgba(tex) else { return };
            let (tw, th) = (*tw as usize, *th as usize);
            for dy in 0..dh {
                let y = dy0 + dy;
                if y >= self.h { break; }
                for dx in 0..dw {
                    let x = dx0 + dx;
                    if x >= self.w { break; }
                    let sxp = sx0 as usize + dx * sw as usize / dw;
                    let syp = sy0 as usize + dy * sh as usize / dh;
                    if sxp >= tw || syp >= th { continue; }
                    let si = (syp * tw + sxp) * 4;
                    if si + 3 >= src.len() { continue; }
                    let a = src[si + 3] as u16 * tint[3] as u16 / 255;
                    if a == 0 { continue; }
                    let di = (y * self.w + x) * 4;
                    let sr = src[si] as u16 * tint[0] as u16 / 255;
                    let sg = src[si + 1] as u16 * tint[1] as u16 / 255;
                    let sb = src[si + 2] as u16 * tint[2] as u16 / 255;
                    if a == 255 {
                        self.out[di] = sr as u8; self.out[di+1] = sg as u8;
                        self.out[di+2] = sb as u8; self.out[di+3] = 255;
                    } else {
                        let ia = 255 - a;
                        self.out[di] = ((self.out[di] as u16 * ia + sr * a) / 255) as u8;
                        self.out[di+1] = ((self.out[di+1] as u16 * ia + sg * a) / 255) as u8;
                        self.out[di+2] = ((self.out[di+2] as u16 * ia + sb * a) / 255) as u8;
                        self.out[di+3] = 255;
                    }
                }
            }
        }
        fn fill(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, color: [u8; 4]) {
            if dw == 0 || dh == 0 { return; }
            let a = color[3] as u16;
            for y in dy0.min(self.h)..(dy0 + dh).min(self.h) {
                for x in dx0.min(self.w)..(dx0 + dw).min(self.w) {
                    let di = (y * self.w + x) * 4;
                    if a == 255 {
                        self.out[di] = color[0]; self.out[di+1] = color[1]; self.out[di+2] = color[2];
                    } else {
                        let ia = 255 - a;
                        self.out[di] = ((self.out[di] as u16 * ia + color[0] as u16 * a) / 255) as u8;
                        self.out[di+1] = ((self.out[di+1] as u16 * ia + color[1] as u16 * a) / 255) as u8;
                        self.out[di+2] = ((self.out[di+2] as u16 * ia + color[2] as u16 * a) / 255) as u8;
                    }
                    self.out[di+3] = 255;
                }
            }
        }
        fn blit_rgba(&mut self, rgba: &[u8], sw: u32, sh: u32,
                     dx0: usize, dy0: usize, dw: usize, dh: usize) {
            // 原始 RGBA 直贴（最近邻缩放 + alpha 混合），语义与 blit 相同但数据源为运行时光栅化缓冲。
            if dw == 0 || dh == 0 || sw == 0 || sh == 0 { return; }
            let (sw, sh) = (sw as usize, sh as usize);
            for dy in 0..dh {
                let y = dy0 + dy;
                if y >= self.h { break; }
                for dx in 0..dw {
                    let x = dx0 + dx;
                    if x >= self.w { break; }
                    let sxp = dx * sw / dw;
                    let syp = dy * sh / dh;
                    if sxp >= sw || syp >= sh { continue; }
                    let si = (syp * sw + sxp) * 4;
                    if si + 3 >= rgba.len() { continue; }
                    let a = rgba[si + 3] as u16;
                    if a == 0 { continue; }
                    let di = (y * self.w + x) * 4;
                    if a == 255 {
                        self.out[di] = rgba[si]; self.out[di+1] = rgba[si+1];
                        self.out[di+2] = rgba[si+2]; self.out[di+3] = 255;
                    } else {
                        let ia = 255 - a;
                        self.out[di] = ((self.out[di] as u16 * ia + rgba[si] as u16 * a) / 255) as u8;
                        self.out[di+1] = ((self.out[di+1] as u16 * ia + rgba[si+1] as u16 * a) / 255) as u8;
                        self.out[di+2] = ((self.out[di+2] as u16 * ia + rgba[si+2] as u16 * a) / 255) as u8;
                        self.out[di+3] = 255;
                    }
                }
            }
        }
        fn dim(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, num: u32, den: u32) {
            for y in dy0.min(self.h)..(dy0 + dh).min(self.h) {
                for x in dx0.min(self.w)..(dx0 + dw).min(self.w) {
                    let di = (y * self.w + x) * 4;
                    self.out[di] = (self.out[di] as u32 * num / den) as u8;
                    self.out[di+1] = (self.out[di+1] as u32 * num / den) as u8;
                    self.out[di+2] = (self.out[di+2] as u32 * num / den) as u8;
                }
            }
        }
        fn piece(&mut self, hidden: bool, sc: usize, sr: usize, cell_w: usize, cell_h: usize,
                 uv_h: usize, cx: f32, cy: f32, pw: usize, ph: usize, base: [u8; 3],
                 lighten: u8) {
            if pw == 0 || ph == 0 { return; }
            let Some((atlas, aw, ah)) = texture_rgba(Tex::PieceFront) else { return };
            let (aw, ah) = (*aw as usize, *ah as usize);
            let x0 = (cx - pw as f32 * 0.5) as usize;
            let y0 = (cy - ph as f32 * 0.5) as usize;
            for py in 0..ph {
                for px in 0..pw {
                    let dx = x0 + px;
                    let dy = y0 + py;
                    if dx >= self.w || dy >= self.h { continue; }
                    let nx = px as f32 / pw as f32;
                    let ny = py as f32 / ph as f32;
                    let in_piece = if hidden { true }
                        else { crate::render::coord::in_piece_ellipse(nx, ny) };
                    if !in_piece { continue; }
                    let di = (dy * self.w + dx) * 4;
                    let ax = (sc * cell_w + px * cell_w / pw).min(aw.saturating_sub(1));
                    let ay = (sr * cell_h + py * uv_h / ph).min(ah.saturating_sub(1));
                    let ai = (ay * aw + ax) * 4;
                    // ★ 用户 2026-11-24：矩形棋子按图集【原样】显示——图集每格矩形渐变块+白字，
                    //   所有像素不透明（2120/2120）。旧的 ar+ag+ab>120 把渐变暗部降级成 base 纯色，
                    //   失去原版立体渐变。现凡 alpha>10 直接用图集原色+tint。
                    // ★ ROUND_52d 行动方微亮：`lighten>0`（行动方棋子）对图集色加轻量提亮。
                    if ai + 3 < atlas.len() && atlas[ai+3] > 10 {
                        let ar = atlas[ai]; let ag = atlas[ai+1]; let ab = atlas[ai+2];
                        let (nr, ng, nb) = crate::render::coord::piece_tint(ar, ag, ab);
                        self.out[di] = nr.saturating_add(lighten);
                        self.out[di+1] = ng.saturating_add(lighten);
                        self.out[di+2] = nb.saturating_add(lighten);
                        self.out[di+3] = 255;
                        continue;
                    }
                    self.out[di] = base[0].saturating_add(lighten);
                    self.out[di+1] = base[1].saturating_add(lighten);
                    self.out[di+2] = base[2].saturating_add(lighten);
                    self.out[di+3] = 255;
                }
            }
        }
    }
