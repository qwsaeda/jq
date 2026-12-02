//! gpu — 真正的 wgpu GPU 渲染管线（shader + pipeline + 纹理 + vertex batch + blend + offscreen readback）
//! 设计依据：WGPU_RENDER_DESIGN.md §1-§3（wgpu 30 / gles 后端 / blend 必须真生效）。
//! ★ 与旧实现的区别：旧代码 offscreen 只 clear 纯色，CPU 合成画面再由 Canvas 显示（GPU 不参与场景生成）；
//!   本模块让 GPU 直接按 asset::build_scene 的 quad 列表绘制棋盘/棋子/UI，readback 后交 Canvas 显示。
//! ★ houdini 下 wgpu EGL window surface 创建失败（JS 文档 §4 已实锤），因此采用 offscreen texture 出屏：
//!   这是 GPU 渲染管线（不是 CPU 合成 + GPU blit），场景几何与纹理采样全部在 shader 中完成。
//! ★ 假绿防线（CODE_STYLE §9/§10）：每阶段写 jq.gpu_state 属性 + Validation ErrorScope 捕获到 jq.gpu_err；
//!   失败必须显式降级到 CPU 合成并写 jq.gpu_state=cpu_fallback，禁止"静默不画还报成功"。
#![cfg(target_os = "android")]
use std::collections::HashMap;

use super::quad::{Quad, scene_quads};
use crate::asset::Tex;
use crate::log::setprop;

/// 顶点：NDC pos(2) + UV(2) + tint(4) = 8 f32 = 32B
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    pos: [f32; 2],
    uv: [f32; 2],
    tint: [f32; 4],
}

const WGSL: &str = r#"
struct VSOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
};
@vertex fn vs(
    @location(0) p: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) tint: vec4<f32>,
) -> VSOut {
    var o: VSOut;
    o.pos = vec4<f32>(p, 0.0, 1.0);
    o.uv = uv;
    o.tint = tint;
    return o;
}
@group(0) @binding(0) var samp: sampler;
@group(0) @binding(1) var tex: texture_2d<f32>;
@fragment fn fs(i: VSOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex, samp, i.uv);
    // 直 alpha 混合（BlendState::ALPHA_BLENDING = src.rgb*src.a + dst.rgb*(1-src.a)）
    return vec4<f32>(t.rgb * i.tint.rgb, t.a * i.tint.a);
}
"#;

/// ★ 真机实证（2026-11-23）：GLES create_surface 失败根因 = MissingDisplayHandle。
///   RawHandle 同时给 Android EGL Display + ANativeWindow → surface_ok, adapter=true。
fn create_surface_and_device(
    win: *mut std::ffi::c_void, w: u32, h: u32,
) -> Option<(wgpu::Instance, wgpu::Surface<'static>, wgpu::Device, wgpu::Queue, wgpu::SurfaceConfiguration)> {
    use raw_window_handle::{AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle};
    use pollster::FutureExt;
    let nwin = std::ptr::NonNull::new(win as *mut ())?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::GL,
        flags: wgpu::InstanceFlags::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        backend_options: wgpu::BackendOptions::default(),
        display: None,
    });
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
        raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(nwin.cast())),
    };
    // ★ ROUND_25 D4-01：生产路径禁止 `.ok()?` 吞掉具体错误——调用方只拿 None 降级 CPU，
    //   无法区分"无 GPU"与"驱动错误"。逐点写 jq.gpu_state 具体错误文本（复用 probe 格式），
    //   诊断链不在这里断。
    let surface = match unsafe { instance.create_surface_unsafe(target) } {
        Ok(s) => s,
        Err(e) => {
            crate::log::setprop("jq.gpu_state", &format!("create_surface_err={e:?}"));
            return None;
        }
    };
    let adapter = match instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
        apply_limit_buckets: false,
    }).block_on() {
        Ok(a) => a,
        Err(e) => {
            crate::log::setprop("jq.gpu_state", &format!("request_adapter_err={e:?}"));
            return None;
        }
    };
    let caps = surface.get_capabilities(&adapter);
    let format = match caps.formats.first() {
        Some(f) => *f,
        None => {
            crate::log::setprop("jq.gpu_state", "surface_no_format");
            return None;
        }
    };
    let (device, queue) = match adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("junqi-rs-surface"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::default(),
    }).block_on() {
        Ok(dq) => dq,
        Err(e) => {
            crate::log::setprop("jq.gpu_state", &format!("request_device_err={e:?}"));
            return None;
        }
    };
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: w.max(1), height: h.max(1),
        present_mode: wgpu::PresentMode::AutoVsync,
        alpha_mode: *caps.alpha_modes.first()?,
        view_formats: vec![],
        color_space: wgpu::SurfaceColorSpace::Srgb,
        desired_maximum_frame_latency: 2,
    };
    surface.configure(&device, &config);
    Some((instance, surface, device, queue, config))
}

/// surface 直出屏是否启用（wgpu_thread 据此跳过 Java Canvas，避免双写同一 Surface）
static SURFACE_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) fn surface_mode() -> bool { SURFACE_MODE.load(std::sync::atomic::Ordering::Acquire) }

pub(crate) struct GpuRenderer {
    _instance: Option<wgpu::Instance>,                  // surface/device 句柄归属它，必须保活
    surface: Option<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>,
    window: Option<*mut std::ffi::c_void>,              // ANativeWindow 强引用，Drop 时释放
    target_format: wgpu::TextureFormat,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    bgl: wgpu::BindGroupLayout,
    bind_groups: HashMap<Tex, wgpu::BindGroup>,
    tex_sizes: HashMap<Tex, (u32, u32)>,
    vbuf: wgpu::Buffer,
    vbuf_bytes: u64,
    offscreen: Option<(wgpu::Texture, u32, u32)>,
    readback: Option<wgpu::Buffer>,
    readback_bytes: u64,
    /// ★ ROUND_51b 帧耗时细分累加器（诊断）：每帧累加 build/scope/total 微秒，
    ///   由渲染循环每秒取走并发布一次 setprop（避免**每帧** setprop 的 I/O 开销干扰测量）。
    pub(crate) dbg_build_us: u64,
    pub(crate) dbg_scope_us: u64,
    pub(crate) dbg_total_us: u64,
    pub(crate) dbg_frames: u64,
    pub(crate) dbg_scene_us: u64,
    /// ★ ROUND_51b 性能根治：回读输出缓冲**复用**（旧实现每帧 `vec![0u8; w*h*4]`
    ///   = 5.76MB 分配 + 清零 + 页错误，模拟器实测数 ms/帧；真机每帧 5.76MB 堆分配更贵）。
    pub(crate) out_buf: Vec<u8>,
}

/// ★ ROUND_51b 帧耗时细分取件（诊断）：取走并清零累加器，由渲染循环每秒发布一次 setprop。
///   返回 (build_us, scope_us, total_us, frames) —— 帧数用于求平均。
pub(crate) fn take_frame_timings(r: &mut GpuRenderer) -> (u64, u64, u64, u64, u64) {
    let out = (r.dbg_build_us, r.dbg_scope_us, r.dbg_total_us, r.dbg_frames, r.dbg_scene_us);
    r.dbg_build_us = 0;
    r.dbg_scope_us = 0;
    r.dbg_total_us = 0;
    r.dbg_frames = 0;
    r.dbg_scene_us = 0;
    out
}

/// 获取 wgpu gles device/queue（原 RenderCtx::create_wgpu_device，随死路径清理迁入本模块）
fn create_wgpu_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    use pollster::FutureExt;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::GL, // gles 后端，对齐 WGPU_RENDER_DESIGN §1
        flags: wgpu::InstanceFlags::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        backend_options: wgpu::BackendOptions::default(),
        display: None,
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        })
        .block_on().ok()?;
    adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("junqi-rs"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::default(),
    }).block_on().ok()
}

impl GpuRenderer {
    /// 创建 surface/device + pipeline + 纹理（app 生命周期内一次），失败返回 None（调用方降级 CPU）
    pub(crate) fn init(win: *mut std::ffi::c_void, w: u32, h: u32) -> Option<Self> {
        // ★ 优先 window surface 直出屏；失败退回 offscreen readback → Canvas（已验证可用路径）
        // ★ houdini 实证：surface 能 create/present 但画面到不了屏幕（亮红清屏仍全黑）。
        //   默认走已验证 offscreen；真 ARM64 设备可 `echo 1 > /data/local/tmp/jq_wgpu_surface`
        //   开启 window surface 直出屏验证，无需重编。
        let surface_opt_in = std::path::Path::new("/data/local/tmp/jq_wgpu_surface").exists();
        let (instance, surface, device, queue, target_format) = if surface_opt_in && !win.is_null() {
            match create_surface_and_device(win, w, h) {
                Some(v) => {
                    setprop("jq.gpu_surface", "surface_ok");
                    SURFACE_MODE.store(true, std::sync::atomic::Ordering::Release);
                    let fmt = v.4.format;
                    (Some(v.0), Some((v.1, v.4)), v.2, v.3, fmt)
                }
                None => {
                    setprop("jq.gpu_surface", "surface_fail");
                    // ★ ROUND_41 D4-01 P1 根治：旧实现只在 surface 创建成功时 store(true)，
                    //   失败/降级路径保留上一局的旧值 → 跨 Activity 重建时 SURFACE_MODE 残留 true，
                    //   `window` 字段用旧 ANativeWindow 指针（已销毁）→ UAF。
                    //   修：每次 renderer 构造时【显式】写当前模式（成功=true，失败=false）。
                    SURFACE_MODE.store(false, std::sync::atomic::Ordering::Release);
                    let (d, q) = create_wgpu_device()?;
                    (None, None, d, q, wgpu::TextureFormat::Rgba8Unorm)
                }
            }
        } else {
            // ★ ROUND_41 D4-01：无 surface（未 opt-in / win 为空）同样显式清零，
            //   防上一局残留 true 导致 window 用已销毁 ANativeWindow 指针（UAF）。
            SURFACE_MODE.store(false, std::sync::atomic::Ordering::Release);
            // ★ ROUND_51b 假绿根治：属性复位——上一进程写过 "presented" 时，本进程走回读
            //   路径却仍显示 "presented"（实测残留）→ 门禁/人工判读会误判"直出屏在用"。
            setprop("jq.gpu_surface", "off");
            let (d, q) = create_wgpu_device()?;
            (None, None, d, q, wgpu::TextureFormat::Rgba8Unorm)
        };
        setprop("jq.gpu_state", "device_ok");

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("junqi-scene-shader"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("junqi-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("junqi-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("junqi-pipeline-layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        // ★ 假绿防线：pipeline 创建失败必须被 ErrorScope 抓到并写 jq.gpu_err
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("junqi-scene-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    // ★ WGPU_RENDER_DESIGN §3 ⑤ blend 必须真生效（C 22bbc7ff 第四型假绿：透明区画成黑底）
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            cache: None,
            multiview_mask: None,
        });
        if let Some(e) = pollster::block_on(scope.pop()) {
            setprop("jq.gpu_err", &format!("pipeline:{:?}", e).chars().take(60).collect::<String>());
            setprop("jq.gpu_state", "pipeline_err");
            return None;
        }
        setprop("jq.gpu_state", "pipeline_ok");

        let vbuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("junqi-vbuf-init"), size: 4096,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut r = Self {
            _instance: instance, surface, window: if SURFACE_MODE.load(std::sync::atomic::Ordering::Acquire)
                { Some(win) } else { None }, target_format,
            device, queue, pipeline, sampler, bgl,
            bind_groups: HashMap::new(), tex_sizes: HashMap::new(),
            vbuf, vbuf_bytes: 4096,
            offscreen: None, readback: None, readback_bytes: 0,
            dbg_build_us: 0, dbg_scope_us: 0, dbg_total_us: 0, dbg_frames: 0, dbg_scene_us: 0,
            out_buf: Vec::new(),
        };
        // 预热全部纹理（解码一次 + 上传一次，跨帧复用）
        for &tex in ALL_TEX {
            if let Some((rgba, w, h)) = Self::tex_bytes(tex) {
                let rgba = Self::preprocess(tex, rgba, w, h);
                let view = Self::upload_texture(&r.device, &r.queue, &rgba, w, h, tex);
                let bg = r.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("junqi-bindgroup"),
                    layout: &r.bgl,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Sampler(&r.sampler) },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                    ],
                });
                r.bind_groups.insert(tex, bg);
                r.tex_sizes.insert(tex, (w, h));
            }
        }
        if r.bind_groups.is_empty() {
            setprop("jq.gpu_state", "texture_fail");
            return None;
        }
        setprop("jq.gpu_state", "textures_ok");
        Some(r)
    }

    fn tex_bytes(tex: Tex) -> Option<(Vec<u8>, u32, u32)> {
        if tex == Tex::White {
            return Some((vec![255, 255, 255, 255], 1, 1));
        }
        crate::asset::texture_rgba(tex).map(|(v, w, h)| (v.clone(), *w, *h))
    }

    /// 棋子纹理预乘 alpha 遮罩：正面椭圆 + 去分隔线；背面方块 + 去底部 3px（对齐 CPU piece 语义）
    fn preprocess(tex: Tex, mut rgba: Vec<u8>, w: u32, h: u32) -> Vec<u8> {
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

    fn upload_texture(device: &wgpu::Device, queue: &wgpu::Queue,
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

    /// 按 quad 列表渲染一帧（surface 直出屏 或 offscreen readback）
        /// 返回 Some(true)=渲染成功（离屏路径像素在 self.out_buf；surface 直出屏无需像素），
    ///   None=失败（调用方降级 CPU 合成）。
    pub(crate) fn render_frame(&mut self, quads: &[Quad], w: u32, h: u32) -> Option<bool> {
            if quads.is_empty() { return None; }
            // ★ ROUND_51b 每帧耗时细分（诊断）：定位帧时间去向——build（建顶点+上传）/
            //   scope（**每帧强制 CPU-GPU 同步**的 error scope pop）/total（render_frame 全体）。
            let t_frame = std::time::Instant::now();
            let verts = self.build_vertices(quads, w, h)?;
            let need = (verts.len() * std::mem::size_of::<Vertex>()) as u64;
            if need > self.vbuf_bytes {
                self.vbuf = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("junqi-vbuf"),
                    size: need.max(4096),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.vbuf_bytes = need.max(4096);
            }
            self.queue.write_buffer(&self.vbuf, 0, unsafe {
                std::slice::from_raw_parts(verts.as_ptr() as *const u8, verts.len() * std::mem::size_of::<Vertex>())
            });
            let build_us = t_frame.elapsed().as_micros() as u64;

            // ★ surface 直出屏：拿当前交换链纹理；尺寸变化时重新 configure（OnGraphChange 真值）
            let surface_tex = if let Some((surface, config)) = self.surface.as_mut() {
                if config.width != w || config.height != h {
                    config.width = w; config.height = h;
                    surface.configure(&self.device, config);
                }
                match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
                    _ => { setprop("jq.gpu_surface", "acquire_fail"); return None; }
                }
            } else { None };

            // offscreen 兜底：texture 按需重建（surface 模式不创建）
            if surface_tex.is_none() {
                let size_changed = self.offscreen.as_ref().map(|(_, ow, oh)| *ow != w || *oh != h).unwrap_or(true);
                if size_changed {
                    let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("junqi-offscreen"),
                        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                        view_formats: &[],
                    });
                    self.offscreen = Some((tex, w, h));
                }
            }
            let view = match &surface_tex {
                Some(t) => t.texture.create_view(&wgpu::TextureViewDescriptor::default()),
                None => self.offscreen.as_ref().unwrap().0.create_view(&wgpu::TextureViewDescriptor::default()),
            };

            let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("junqi-scene-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view, resolve_target: None, depth_slice: None,
                        ops: wgpu::Operations {
                            // C glClearColor 对齐：清黑，背景纹理随后铺满
                            load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None, timestamp_writes: None,
                    occlusion_query_set: None, multiview_mask: None,
                });
                pass.set_pipeline(&self.pipeline);
                // 按纹理连续段分组提交（保持图层顺序 + 减少 bind/draw 次数）
                for (tex, start, count) in super::quad::quad_batches(quads) {
                    let Some(bg) = self.bind_groups.get(&tex) else {
                        setprop("jq.gpu_err", "missing_bindgroup");
                        return None;
                    };
                    pass.set_bind_group(0, bg, &[]);
                    let vs = start * 6;
                    let vc = count * 6;
                    let off = (vs * std::mem::size_of::<Vertex>()) as u64;
                    let len = (vc * std::mem::size_of::<Vertex>()) as u64;
                    pass.set_vertex_buffer(0, self.vbuf.slice(off..off + len));
                    pass.draw(0..vc as u32, 0..1);
                }
            }
        let bpr = ((w * 4 + 255) / 256) * 256;
        let rb_bytes = (bpr * h) as u64;
        if self.readback.as_ref().map(|b| b.size() != rb_bytes).unwrap_or(true) {
            self.readback = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("junqi-readback"), size: rb_bytes,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }));
            self.readback_bytes = rb_bytes;
        }
        let rb = self.readback.as_ref().unwrap();
        if surface_tex.is_none() {
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.offscreen.as_ref().unwrap().0, mip_level: 0, origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: rb,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h),
                    },
                },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
        }
        self.queue.submit(Some(enc.finish()));
        let t_submit = std::time::Instant::now();
        // ★ ROUND_51b 诊断：`pollster::block_on(scope.pop())` = **每帧强制 CPU-GPU 同步**
        //   （等 GPU 完成本帧才继续）→ 摧毁 CPU/GPU 流水线重叠，真机同样付此代价。
        //   实测本段耗时占帧比（jq.gpu_scope_ms）决定是否改为异步 error 回调。
        if let Some(e) = pollster::block_on(scope.pop()) {
            setprop("jq.gpu_err", &format!("render:{:?}", e).chars().take(60).collect::<String>());
            setprop("jq.gpu_state", "render_err");
            return None;
        }
        let t_scope = std::time::Instant::now();
        let scope_us = t_scope.duration_since(t_submit).as_micros() as u64;
        let total_us = t_frame.elapsed().as_micros() as u64;
        // ★ 累加（不每帧 setprop——每帧 I/O 会干扰测量本身）；由渲染循环每秒取走发布
        self.dbg_build_us += build_us;
        self.dbg_scope_us += scope_us;
        self.dbg_total_us += total_us;
        self.dbg_frames += 1;
        if surface_tex.is_some() {
            drop(surface_tex); // SurfaceTexture Drop = present（wgpu 30 无显式 present）
            setprop("jq.gpu_surface", "presented");
            setprop("jq.gpu_state", "render_ok");
            return Some(true); // surface 直出屏 → wgpu_thread 跳过 Java Canvas
        }

        let (tx, rx) = std::sync::mpsc::channel();
        rb.map_async(wgpu::MapMode::Read, 0..rb_bytes, move |r| { let _ = tx.send(r); });
        if self.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).is_err() {
            setprop("jq.gpu_state", "poll_err");
            return None;
        }
        let Ok(Ok(())) = rx.recv() else {
            setprop("jq.gpu_state", "map_err");
            return None;
        };
        let mapped = rb.get_mapped_range(0..rb_bytes).ok()?;
        // ★ ROUND_51b：输出缓冲**复用**（resize 长度不变时不清零）——去掉每帧 5.76MB 分配
        let need_px = (w as usize) * (h as usize) * 4;
        if self.out_buf.len() != need_px {
            self.out_buf.resize(need_px, 0);
        }
        for y in 0..h as usize {
            let src = &mapped[y * bpr as usize..y * bpr as usize + w as usize * 4];
            self.out_buf[y * w as usize * 4..(y + 1) * w as usize * 4].copy_from_slice(src);
        }
        drop(mapped);
        rb.unmap();
        let _ = self.readback_bytes;
        setprop("jq.gpu_surface", "readback");
        setprop("jq.gpu_state", "render_ok");
        Some(true)
    }

    fn build_vertices(&self, quads: &[Quad], w: u32, h: u32) -> Option<Vec<Vertex>> {
        let mut out = Vec::with_capacity(quads.len() * 6);
        for q in quads {
            let (tw, th) = *self.tex_sizes.get(&q.tex)?;
            let u0 = (q.sx0 as f32 + 0.5) / tw as f32;
            let u1 = (q.sx0 as f32 + q.sw as f32 - 0.5) / tw as f32;
            let v0 = (q.sy0 as f32 + 0.5) / th as f32;
            let v1 = (q.sy0 as f32 + q.sh as f32 - 0.5) / th as f32;
            let ndc = |x: f32, y: f32| [x / w as f32 * 2.0 - 1.0, 1.0 - y / h as f32 * 2.0];
            let p00 = ndc(q.dx0, q.dy0);
            let p10 = ndc(q.dx0 + q.dw, q.dy0);
            let p01 = ndc(q.dx0, q.dy0 + q.dh);
            let p11 = ndc(q.dx0 + q.dw, q.dy0 + q.dh);
            let t = q.tint;
            out.extend_from_slice(&[
                Vertex { pos: p00, uv: [u0, v0], tint: t },
                Vertex { pos: p10, uv: [u1, v0], tint: t },
                Vertex { pos: p01, uv: [u0, v1], tint: t },
                Vertex { pos: p10, uv: [u1, v0], tint: t },
                Vertex { pos: p11, uv: [u1, v1], tint: t },
                Vertex { pos: p01, uv: [u0, v1], tint: t },
            ]);
        }
        Some(out)
    }
}

/// ★ 必须与 asset::Tex 全量同步：新增纹理未预热 → build_vertices 取不到尺寸 →
///   该帧 GPU 渲染失败并静默降级 CPU（CODE_STYLE §9 静默降级假绿）。
///   asset.rs 增加 Tex 变体时，此处必须同补（编译期靠 exhaustiveness 无法保证，靠注释纪律 + 测试）。
const ALL_TEX: &[Tex] = &[
    Tex::White, Tex::BoardBg, Tex::MenuBg, Tex::MenuBig, Tex::MenuSmall, Tex::House,
    Tex::PieceFront, Tex::PieceBack, Tex::ImenIcons, Tex::ImenText, Tex::ImenHamburger,
    Tex::DiffText, Tex::GameSetText, Tex::NewGameText, Tex::ExitText, Tex::SoundText,
    Tex::GameInfoText,
    // ★ 原版共用弹窗文字图集（datah_001 五控件 Sound/BtnSound/Volume/确定/取消）
    Tex::DlgBatchText,
    // ★ 原版 UI 位图皮肤（2026-11-23 接入，替代自绘纯色）
    Tex::BtnNormal, Tex::BtnPressed, Tex::BtnGray, Tex::PopupPanel, Tex::BtnColor2,
];



/// ★ 诊断钩子：尝试从 ANativeWindow 创建 wgpu window surface，返回完整错误文本。
///   旧实现 `Err(_) => setprop("create_surface_unsafe_err")` 把错误吞掉，只剩"失败"无法定位。
///   只在 jq_hook_surfprobe 触发时调用，不进正常启动链。
#[allow(dead_code)] // 真机 surface 攻坚诊断保留，按需由钩子调用
pub(crate) fn probe_window_surface(win: *mut std::ffi::c_void) -> String {
    if win.is_null() { return "null_window".to_string(); }
    use raw_window_handle::{
        AndroidDisplayHandle, AndroidNdkWindowHandle, HasWindowHandle,
        RawDisplayHandle, RawWindowHandle, WindowHandle,
    };
    let nwin = match std::ptr::NonNull::new(win as *mut ()) {
        Some(n) => n, None => return "null_nonnull".to_string(),
    };
    struct WinHandle(std::ptr::NonNull<()>);
    impl HasWindowHandle for WinHandle {
        fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(self.0.cast()))) })
        }
    }
    let wh = WinHandle(nwin);
    let mut out = String::new();
    for backend in [wgpu::Backends::GL, wgpu::Backends::PRIMARY] {
        let tag = if backend == wgpu::Backends::GL { "gl" } else { "primary" };
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: backend,
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            backend_options: wgpu::BackendOptions::default(),
            display: None,
        });
        let target = match unsafe { wgpu::SurfaceTargetUnsafe::from_window(&wh) } {
            Ok(t) => t,
            Err(e) => { out.push_str(&format!("{tag}:from_window_err={e:?}; ")); continue; }
        };
        match unsafe { instance.create_surface_unsafe(target) } {
            Ok(s) => {
                let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
                    force_fallback_adapter: false, compatible_surface: Some(&s),
                    apply_limit_buckets: false,
                }));
                out.push_str(&format!("{tag}:surface_ok,adapter={}; ", adapter.is_ok()));
            }
            Err(e) => out.push_str(&format!("{tag}:create_err={e:?}; ")),
        }
    }
    // ★ 关键策略：GLES 后端要求 DisplayHandle（MissingDisplayHandle 实证）。
    //   from_window 只给 window handle → 必失败；RawHandle 同时给 Android EGL display + window。
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::GL,
        flags: wgpu::InstanceFlags::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        backend_options: wgpu::BackendOptions::default(),
        display: None,
    });
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
        raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(nwin.cast())),
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { instance.create_surface_unsafe(target) })) {
        Ok(Ok(surface)) => {
            let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: false, compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            }));
            out.push_str(&format!("rawhandle:surface_ok,adapter={}; ", adapter.is_ok()));
        }
        Ok(Err(e)) => out.push_str(&format!("rawhandle:create_err={e:?}; ")),
        Err(_) => out.push_str("rawhandle:PANIC; "),
    }
    if out.is_empty() { "no_result".to_string() } else { out }
}

/// 渲染一帧的便捷入口：GPU 失败时返回 None（调用方按 jq.gpu_state 决定是否降级）
pub(crate) fn render_scene(r: &mut GpuRenderer, w: u32, h: u32,
                    board: Option<&crate::state::State>,
                    screen: crate::ui::Screen,
                    stats: Option<&crate::evt::EventCounter>) -> Option<bool> {
    // ★ ROUND_51b 细分：build_scene（建 quad 列表）与 render_frame（GPU）分开计时
    let t_scene = std::time::Instant::now();
    let quads = scene_quads(w as usize, h as usize, board, screen, stats);
    r.dbg_scene_us += t_scene.elapsed().as_micros() as u64;
    r.render_frame(&quads, w, h)
}
