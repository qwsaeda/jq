//! render::gpu_texture — GPU 纹理域（从 render/gpu.rs 拆出，ROUND_重构）。
//! tex_bytes（纹理 RGBA 取数）+ preprocess（棋子 alpha 遮罩/tint）+ upload_texture（wgpu 上传）。
//! 独立性强（纯纹理处理，不依赖 GpuRenderer 状态），pub(crate) 供 GpuRenderer::new 预热调用。
use crate::asset::{texture_rgba, Tex};
use crate::render::coord::{in_piece_ellipse, piece_tint};
pub(crate) fn tex_bytes(tex: Tex) -> Option<(Vec<u8>, u32, u32)> {
        if tex == Tex::White {
            return Some((vec![255, 255, 255, 255], 1, 1));
        }
        crate::asset::texture_rgba(tex).map(|(v, w, h)| (v.clone(), *w, *h))
    }

    /// 棋子纹理预乘 alpha 遮罩：正面椭圆 + 去分隔线；背面方块 + 去底部 3px（对齐 CPU piece 语义）
pub(crate) fn preprocess(tex: Tex, mut rgba: Vec<u8>, w: u32, h: u32) -> Vec<u8> {
        let (front, back) = match tex {
            Tex::PieceFront => (true, false),
            Tex::PieceBack => (false, true),
            _ => return rgba,
        };
        let cw = (w / 4) as usize;
        let ch = (h / 7) as usize;
        for cell in 0..28usize {
            let cx0 = (cell % 4) * cw;
            let cy0 = (cell / 4) * ch;
            for py in 0..ch {
                for px in 0..cw {
                    let i = ((cy0 + py) * w as usize + cx0 + px) * 4 + 3;
                    if i >= rgba.len() { continue; }
                    let nx = px as f32 / cw as f32;
                    let ny = py as f32 / ch as f32;
                    if front {
                        // ★ 用户 2026-11-24：矩形棋子按图集原样显示——不再裁椭圆、不再按亮度丢像素，
                        //   图集矩形渐变块所有像素保留（与 CPU piece() 一致）。
                        let inside = super::coord::in_piece_ellipse(nx, ny); // 现恒 true
                        if !inside { rgba[i] = 0; }
                    } else if back && py >= ch.saturating_sub(3) {
                        rgba[i] = 0;
                    }
                    // ★ 原版棋子 tint (+8,+4,-8)，atlas 原色 → 真机显示色（CPU/GPU 共用）
                    if rgba[i] != 0 {
                        let (nr, ng, nb) = super::coord::piece_tint(rgba[i-3], rgba[i-2], rgba[i-1]);
                        rgba[i-3] = nr; rgba[i-2] = ng; rgba[i-1] = nb;
                    }
                }
            }
        }
        rgba
    }

pub(crate) fn upload_texture(device: &wgpu::Device, queue: &wgpu::Queue,
                      rgba: &[u8], w: u32, h: u32, tex: Tex) -> wgpu::TextureView {
            let bpr = ((w * 4 + 255) / 256) * 256;
            let mut padded = vec![0u8; (bpr * h) as usize];
            for y in 0..h as usize {
                let src = &rgba[y * w as usize * 4..(y + 1) * w as usize * 4];
                padded[y * bpr as usize..y * bpr as usize + w as usize * 4].copy_from_slice(src);
            }
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(match tex { Tex::BoardBg => "junqi-board-bg", _ => "junqi-asset" }),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &padded,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            texture.create_view(&wgpu::TextureViewDescriptor::default())
    }
