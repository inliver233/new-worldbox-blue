//! wgpu 31 渲染器：虚拟分辨率 RT（640×360 / 480×270）+ 最近邻整数放大、
//! 瓦片 3 层 + 实例化精灵、受击闪白、昼夜+点光全屏 pass、时间戳查询与读回。

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::atlas::{self, Image, ENT_PAGES};
use crate::scene::Instance;

pub const CLEAR_COLOR: wgpu::Color = wgpu::Color { r: 0.04, g: 0.05, b: 0.08, a: 1.0 };
pub const MAX_LIGHTS: usize = 128;
pub const MAX_TS_FRAMES: u32 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderMode {
    /// 模式 B：虚拟分辨率离屏 RT + 整数倍最近邻放大到 1280×720
    Rt,
    /// 模式 A 变体：直接以 zoom 倍率渲染到 1280×720（每虚拟像素 = zoom×zoom 屏幕像素）
    Native,
}

impl RenderMode {
    pub fn name(self) -> &'static str {
        match self {
            RenderMode::Rt => "rt",
            RenderMode::Native => "native",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RenderConfig {
    pub out_w: u32,
    pub out_h: u32,
    pub vres_w: u32,
    pub vres_h: u32,
    pub mode: RenderMode,
    pub zoom: u32,
    pub lighting: bool,
    pub light_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    viewport: [f32; 2],
    world_scale: f32,
    _pad: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UpscaleParams {
    rect: [f32; 4],  // offset_x, offset_y, scale, pad
    vsize: [f32; 4], // vw, vh, pad, pad
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Light {
    pos: [f32; 2],
    radius: f32,
    intensity: f32,
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightingParams {
    ambient: [f32; 4],
    vsize: [f32; 4],
    count: [f32; 4],
    lights: [Light; MAX_LIGHTS],
}

#[derive(Clone, Copy, Debug)]
pub struct FramePlan {
    pub sprite_count: u32,
    pub use_pages: bool,
    pub per_sprite: bool,
    /// 多页模式的 runs：(page, start, count)；单页模式忽略
    pub runs_len: u32,
}

pub struct GpuCtx {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub info: wgpu::AdapterInfo,
    pub has_timestamps: bool,
}

pub fn init_gpu() -> Result<GpuCtx, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .map_err(|e| format!("request_adapter 失败: {e}"))?;
    let info = adapter.get_info();
    let has_timestamps = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
    let mut features = wgpu::Features::empty();
    if has_timestamps {
        features |= wgpu::Features::TIMESTAMP_QUERY;
    }
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("render-demo-device"),
        required_features: features,
        required_limits: wgpu::Limits::default(),
        default_queue: wgpu::QueueDescriptor::default(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
    }))
    .map_err(|e| format!("request_device 失败: {e}"))?;
    Ok(GpuCtx { instance, adapter, device, queue, info, has_timestamps })
}

fn create_atlas_array(device: &wgpu::Device, queue: &wgpu::Queue, imgs: &[Image], label: &str) -> (wgpu::Texture, wgpu::TextureView) {
    let w = imgs[0].w;
    let h = imgs[0].h;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: imgs.len() as u32 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for (i, img) in imgs.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: 0, z: i as u32 },
                aspect: wgpu::TextureAspect::All,
            },
            &img.px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }
    let view = tex.create_view(&wgpu::TextureViewDescriptor {
        label: Some(label),
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    (tex, view)
}

fn create_target(device: &wgpu::Device, w: u32, h: u32, label: &str) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor { label: Some(label), ..Default::default() });
    (tex, view)
}

const INSTANCE_ATTRS: [wgpu::VertexAttribute; 6] = [
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Unorm8x4, offset: 32, shader_location: 3 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Uint8x2, offset: 36, shader_location: 4 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Uint32, offset: 40, shader_location: 5 }, // flags 位于 sort_key 低 16 位（4 字节对齐）
];

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub cfg: RenderConfig,
    pub scale: u32,
    pub offset: (u32, u32),
    // 纹理
    scene_tex: wgpu::Texture,
    scene_view: wgpu::TextureView,
    lit_tex: wgpu::Texture,
    lit_view: wgpu::TextureView,
    output_tex: wgpu::Texture,
    output_view: wgpu::TextureView,
    // 图集（保留纹理对象以统计内存）
    _tile_tex: wgpu::Texture,
    _ent_single_tex: wgpu::Texture,
    _ent_pages_tex: wgpu::Texture,
    // uniform
    _globals_buf: wgpu::Buffer,
    _upscale_buf: wgpu::Buffer,
    _lighting_buf: wgpu::Buffer,
    // bind groups
    bg_tiles: wgpu::BindGroup,
    bg_single: wgpu::BindGroup,
    bg_pages: wgpu::BindGroup,
    bg_upscale: wgpu::BindGroup,
    bg_lighting: wgpu::BindGroup,
    // 管线
    sprite_pipeline: wgpu::RenderPipeline,
    upscale_pipeline: wgpu::RenderPipeline,
    lighting_pipeline: wgpu::RenderPipeline,
    // 实例缓冲
    tile_buf: wgpu::Buffer,
    pub tile_ranges: [(u32, u32); 3],
    sprite_buf: wgpu::Buffer,
    pub sprite_capacity: u32,
    // 时间戳
    pub query_set: Option<wgpu::QuerySet>,
    resolve_buf: Option<wgpu::Buffer>,
    read_buf: Option<wgpu::Buffer>,
    pub ts_period_ns: f32,
    // 纹理内存统计（字节）
    pub atlas_bytes: u64,
}

impl Renderer {
    pub fn new(gpu: &GpuCtx, cfg: RenderConfig, tiles: &[Instance], ground_n: u32, decor_n: u32, overlay_n: u32) -> Self {
        let device = gpu.device.clone();
        let queue = gpu.queue.clone();
        let (scene_w, scene_h) = match cfg.mode {
            RenderMode::Rt => (cfg.vres_w, cfg.vres_h),
            RenderMode::Native => (cfg.out_w, cfg.out_h),
        };
        let (scene_tex, scene_view) = create_target(&device, scene_w, scene_h, "scene_tex");
        let (lit_tex, lit_view) = create_target(&device, scene_w, scene_h, "lit_tex");
        let (output_tex, output_view) = create_target(&device, cfg.out_w, cfg.out_h, "output_tex");

        // 图集
        let tile_img = atlas::build_tile_atlas();
        let single_img = atlas::build_entity_page(0);
        let page_imgs: Vec<Image> = (0..ENT_PAGES as u32).map(atlas::build_entity_page).collect();
        let (tile_tex, tile_view) = create_atlas_array(&device, &queue, &[tile_img.clone()], "tile_atlas");
        let (ent_single_tex, ent_single_view) = create_atlas_array(&device, &queue, &[single_img.clone()], "entity_atlas_single");
        let (ent_pages_tex, ent_pages_view) = create_atlas_array(&device, &queue, &page_imgs, "entity_atlas_pages");
        let atlas_bytes = (tile_img.bytes() + single_img.bytes() + page_imgs.iter().map(|i| i.bytes()).sum::<usize>()) as u64;

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });

        // 整数缩放
        let scale = (cfg.out_w / cfg.vres_w).min(cfg.out_h / cfg.vres_h).max(1);
        let offset = ((cfg.out_w - cfg.vres_w * scale) / 2, (cfg.out_h - cfg.vres_h * scale) / 2);

        // uniform
        let globals = match cfg.mode {
            RenderMode::Rt => Globals { viewport: [cfg.vres_w as f32, cfg.vres_h as f32], world_scale: 1.0, _pad: 0.0 },
            RenderMode::Native => Globals { viewport: [cfg.out_w as f32, cfg.out_h as f32], world_scale: cfg.zoom as f32, _pad: 0.0 },
        };
        let globals_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("globals"),
            contents: bytemuck::bytes_of(&globals),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let up = UpscaleParams {
            rect: [offset.0 as f32, offset.1 as f32, scale as f32, 0.0],
            vsize: [cfg.vres_w as f32, cfg.vres_h as f32, 0.0, 0.0],
        };
        let upscale_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("upscale"),
            contents: bytemuck::bytes_of(&up),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        // 光照：夜晚环境色 + 确定性点光（火把/窗灯）
        let mut lp = LightingParams {
            ambient: [0.34, 0.38, 0.58, 1.0],
            vsize: [scene_w as f32, scene_h as f32, 0.0, 0.0],
            count: [cfg.light_count.min(MAX_LIGHTS as u32) as f32, 0.0, 0.0, 0.0],
            lights: [Light { pos: [0.0; 2], radius: 1.0, intensity: 0.0, color: [0.0; 4] }; MAX_LIGHTS],
        };
        let mut rng = crate::scene::Rng::new(0xF11E_5EED);
        for i in 0..(cfg.light_count.min(MAX_LIGHTS as u32) as usize) {
            let warm = i % 3 != 0;
            lp.lights[i] = Light {
                pos: [rng.range(0.0, scene_w as f32), rng.range(0.0, scene_h as f32)],
                radius: rng.range(36.0, 72.0),
                intensity: rng.range(0.55, 1.05),
                color: if warm { [1.0, 0.70, 0.34, 1.0] } else { [0.45, 0.68, 1.0, 1.0] },
            };
        }
        let lighting_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("lighting"),
            contents: bytemuck::bytes_of(&lp),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        // 着色器与布局
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("render-demo-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let tex_entry = |binding: u32, dim: wgpu::TextureViewDimension| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: dim, multisampled: false },
            count: None,
        };
        let samp_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let ubo_entry = |binding: u32, vis: wgpu::ShaderStages| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: vis,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let bgl_scene = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bgl_scene"),
            entries: &[ubo_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT), tex_entry(1, wgpu::TextureViewDimension::D2Array), samp_entry(2)],
        });
        let bgl_fs = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bgl_fullscreen"),
            entries: &[ubo_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1, wgpu::TextureViewDimension::D2), samp_entry(2)],
        });
        let bg_scene = |label: &str, view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bgl_scene,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        };
        let bg_tiles = bg_scene("bg_tiles", &tile_view);
        let bg_single = bg_scene("bg_single", &ent_single_view);
        let bg_pages = bg_scene("bg_pages", &ent_pages_view);
        let bg_fs = |label: &str, ubo: &wgpu::Buffer, view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bgl_fs,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: ubo.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        };
        let upscale_src = if cfg.lighting { &lit_view } else { &scene_view };
        let bg_upscale = bg_fs("bg_upscale", &upscale_buf, upscale_src);
        let bg_lighting = bg_fs("bg_lighting", &lighting_buf, &scene_view);

        // 管线
        let layout_scene = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pl_scene"),
            bind_group_layouts: &[Some(&bgl_scene)],
            immediate_size: 0,
        });
        let layout_fs = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pl_fs"),
            bind_group_layouts: &[Some(&bgl_fs)],
            immediate_size: 0,
        });
        let blend = wgpu::BlendState::ALPHA_BLENDING;
        let target = |blend: Option<wgpu::BlendState>| wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba8Unorm, blend, write_mask: wgpu::ColorWrites::ALL };
        let vb_layout = wgpu::VertexBufferLayout { array_stride: 48, step_mode: wgpu::VertexStepMode::Instance, attributes: &INSTANCE_ATTRS };
        let sprite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sprite_pipeline"),
            layout: Some(&layout_scene),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_sprite"), compilation_options: Default::default(), buffers: &[Some(vb_layout.clone())] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_sprite"), compilation_options: Default::default(), targets: &[Some(target(Some(blend)))] }),
            multiview_mask: None,
            cache: None,
        });
        let upscale_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upscale_pipeline"),
            layout: Some(&layout_fs),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_fullscreen"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_upscale"), compilation_options: Default::default(), targets: &[Some(target(None))] }),
            multiview_mask: None,
            cache: None,
        });
        let lighting_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lighting_pipeline"),
            layout: Some(&layout_fs),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_fullscreen"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_lighting"), compilation_options: Default::default(), targets: &[Some(target(None))] }),
            multiview_mask: None,
            cache: None,
        });

        // 静态瓦片缓冲（3 层连续存放）
        let tile_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tile_instances"),
            contents: bytemuck::cast_slice(tiles),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let tile_ranges = [(0, ground_n), (ground_n, decor_n), (ground_n + decor_n, overlay_n)];

        // 精灵实例缓冲（初始 1024 容量，按需扩容）
        let sprite_capacity = 1024u32;
        let sprite_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sprite_instances"),
            size: sprite_capacity as u64 * 48,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // 时间戳
        let (query_set, resolve_buf, read_buf) = if gpu.has_timestamps {
            let count = MAX_TS_FRAMES * 6;
            let qs = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("ts"), ty: wgpu::QueryType::Timestamp, count });
            let rb = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ts_resolve"),
                size: count as u64 * 8,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            });
            let rdb = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ts_read"),
                size: count as u64 * 8,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            (Some(qs), Some(rb), Some(rdb))
        } else {
            (None, None, None)
        };
        let ts_period_ns = queue.get_timestamp_period();

        Self {
            device,
            queue,
            cfg,
            scale,
            offset,
            scene_tex,
            scene_view,
            lit_tex,
            lit_view,
            output_tex,
            output_view,
            _tile_tex: tile_tex,
            _ent_single_tex: ent_single_tex,
            _ent_pages_tex: ent_pages_tex,
            _globals_buf: globals_buf,
            _upscale_buf: upscale_buf,
            _lighting_buf: lighting_buf,
            bg_tiles,
            bg_single,
            bg_pages,
            bg_upscale,
            bg_lighting,
            sprite_pipeline,
            upscale_pipeline,
            lighting_pipeline,
            tile_buf,
            tile_ranges,
            sprite_buf,
            sprite_capacity,
            query_set,
            resolve_buf,
            read_buf,
            ts_period_ns,
            atlas_bytes,
        }
    }

    /// 上传精灵实例（48 B/实例）；返回上传字节数
    pub fn upload_sprites(&mut self, sprites: &[Instance]) -> u64 {
        let n = sprites.len() as u32;
        if n > self.sprite_capacity {
            let new_cap = n.next_power_of_two().max(1024);
            self.sprite_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("sprite_instances"),
                size: new_cap as u64 * 48,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.sprite_capacity = new_cap;
        }
        if n > 0 {
            self.queue.write_buffer(&self.sprite_buf, 0, bytemuck::cast_slice(sprites));
        }
        n as u64 * 48
    }

    /// 编码一帧。ts_base: Some(帧序号*6) 时写入时间戳（scene: +0/+1，lighting: +2/+3，upscale: +4/+5）。返回 draw call 数。
    pub fn encode_frame(&self, encoder: &mut wgpu::CommandEncoder, plan: &FramePlan, runs: &[(u8, u32, u32)], ts_base: Option<u32>) -> u32 {
        let mut draws = 0u32;
        let ts = |off: u32| -> Option<wgpu::RenderPassTimestampWrites<'_>> {
            match (ts_base, self.query_set.as_ref()) {
                (Some(b), Some(qs)) => Some(wgpu::RenderPassTimestampWrites {
                    query_set: qs,
                    beginning_of_pass_write_index: Some(b + off),
                    end_of_pass_write_index: Some(b + off + 1),
                }),
                _ => None,
            }
        };
        fn color_att(view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> Option<wgpu::RenderPassColorAttachment<'_>> {
            Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })
        }
        let store_color = || wgpu::LoadOp::Clear(CLEAR_COLOR);

        // --- Pass 1：场景（瓦片 3 层 + 精灵）---
        let scene_target: &wgpu::TextureView = match self.cfg.mode {
            RenderMode::Rt => &self.scene_view,
            RenderMode::Native => {
                if self.cfg.lighting {
                    &self.scene_view
                } else {
                    &self.output_view
                }
            }
        };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[color_att(scene_target, store_color())],
                depth_stencil_attachment: None,
                timestamp_writes: ts(0),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.sprite_pipeline);
            pass.set_vertex_buffer(0, self.tile_buf.slice(..));
            pass.set_bind_group(0, &self.bg_tiles, &[]);
            for (start, count) in self.tile_ranges {
                if count > 0 {
                    pass.draw(0..6, start..start + count);
                    draws += 1;
                }
            }
            if plan.sprite_count > 0 {
                pass.set_vertex_buffer(0, self.sprite_buf.slice(..));
                pass.set_bind_group(0, if plan.use_pages { &self.bg_pages } else { &self.bg_single }, &[]);
                if plan.per_sprite {
                    for i in 0..plan.sprite_count {
                        pass.draw(0..6, i..i + 1);
                        draws += 1;
                    }
                } else if plan.use_pages {
                    for &(_, start, count) in &runs[..plan.runs_len as usize] {
                        if count > 0 {
                            pass.draw(0..6, start..start + count);
                            draws += 1;
                        }
                    }
                } else {
                    pass.draw(0..6, 0..plan.sprite_count);
                    draws += 1;
                }
            }
        }

        // --- Pass 2：光照 ---
        if self.cfg.lighting {
            let target = match self.cfg.mode {
                RenderMode::Rt => &self.lit_view,
                RenderMode::Native => &self.output_view,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lighting"),
                color_attachments: &[color_att(target, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
                depth_stencil_attachment: None,
                timestamp_writes: ts(2),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.lighting_pipeline);
            pass.set_bind_group(0, &self.bg_lighting, &[]);
            pass.draw(0..3, 0..1);
            draws += 1;
        }

        // --- Pass 3：最近邻整数放大（仅 RT 模式）---
        if self.cfg.mode == RenderMode::Rt {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("upscale"),
                color_attachments: &[color_att(&self.output_view, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
                depth_stencil_attachment: None,
                timestamp_writes: ts(4),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.upscale_pipeline);
            pass.set_bind_group(0, &self.bg_upscale, &[]);
            pass.draw(0..3, 0..1);
            draws += 1;
        }
        draws
    }

    /// 单帧提交并等待完成
    pub fn submit_and_wait(&self, encoder: wgpu::CommandEncoder) {
        self.queue.submit([encoder.finish()]);
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// 在 encoder 末尾追加时间戳 resolve + copy（count 个查询）
    pub fn encode_ts_resolve(&self, encoder: &mut wgpu::CommandEncoder, count: u32) {
        if let (Some(qs), Some(rb), Some(rdb)) = (self.query_set.as_ref(), self.resolve_buf.as_ref(), self.read_buf.as_ref()) {
            encoder.resolve_query_set(qs, 0..count, rb, 0);
            encoder.copy_buffer_to_buffer(rb, 0, rdb, 0, count as u64 * 8);
        }
    }

    /// 读取时间戳（需先 submit_and_wait 包含 encode_ts_resolve 的 encoder）
    pub fn read_ts(&self, count: u32) -> Vec<u64> {
        let Some(rdb) = self.read_buf.as_ref() else { return Vec::new() };
        let slice = rdb.slice(0..count as u64 * 8);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let _ = rx.recv();
        let out = {
            let data = slice.get_mapped_range().expect("ts mapped range");
            data.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect::<Vec<u64>>()
        };
        rdb.unmap();
        out
    }

    /// 读回纹理为紧致 RGBA8（去 padding）
    pub fn read_texture(&self, which: Texel, w: u32, h: u32) -> Vec<u8> {
        let tex = match which {
            Texel::Scene => &self.scene_tex,
            Texel::Output => &self.output_tex,
        };
        let unpadded = w * 4;
        let padded = unpadded.div_ceil(256) * 256;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let _ = rx.recv();
        let mut out = Vec::with_capacity((unpadded * h) as usize);
        {
            let data = slice.get_mapped_range().expect("readback mapped");
            for row in 0..h {
                let s = (row * padded) as usize;
                out.extend_from_slice(&data[s..s + unpadded as usize]);
            }
        }
        buf.unmap();
        out
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Texel {
    Scene,
    Output,
}

/// 保存 RGBA8 为 PNG
pub fn save_png(path: &std::path::Path, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    Ok(())
}

/// CPU 最近邻整数放大（自测/软渲染共用）
pub fn upscale_nearest(src: &[u8], sw: u32, sh: u32, scale: u32) -> Vec<u8> {
    let dw = sw * scale;
    let dh = sh * scale;
    let mut out = vec![0u8; (dw * dh * 4) as usize];
    for y in 0..dh {
        let sy = y / scale;
        for x in 0..dw {
            let sx = x / scale;
            let si = ((sy * sw + sx) * 4) as usize;
            let di = ((y * dw + x) * 4) as usize;
            out[di..di + 4].copy_from_slice(&src[si..si + 4]);
        }
    }
    out
}
