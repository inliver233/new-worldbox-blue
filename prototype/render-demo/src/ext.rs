//! render-demo 扩展验证核心（B5/B8/B9/B11/B12）：
//! - B5：`WbInstance` 48 B 实例布局（pos/size/uv/palette/page+flags/key）+ 48 B 实例化批次
//! - B8：640×360 RT 最近邻 2× → 1280×720 完整场景（精灵+瓦片+光照/天气覆盖层+UI 覆盖层）
//! - B9：位图字体图集（代码生成 8×8/16×16 ASCII）渲染 500 条文本/标签
//! - B11：单 pass 2D 光照（albedo + 法线贴图 + 太阳方向光 + 2 点光 + 环境光）
//! - B12：最小特效 shader（4×4 Bayer 抖动 + 雨丝/雾 + 水面扭曲 + 风摆顶点位移）

use std::path::Path;
use std::time::Instant;

use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};
use wgpu::util::DeviceExt;

use crate::atlas::{self, Image, ENT_PAGE_DIM};
use crate::bench::{BuildInfo, HostInfo, Stat};
use crate::font;
use crate::renderer::{save_png, GpuCtx, CLEAR_COLOR};
use crate::scene::{self, Instance, Scene, SortMode};
use crate::tolerance::{self, ToleranceReport, ToleranceSpec};

pub const MAX_TS_FRAMES: u32 = 256;
pub const TS_PER_FRAME: u32 = 10; // scene, lighting, weather, upscale, ui
pub const SEED: u64 = 0x5EED_1234;
pub const BATCH_CAP: u32 = 4096; // 蓝图 10 §3.4 单批上限

// ---------------------------------------------------------------------------
// 48 B 实例布局（B5）
// ---------------------------------------------------------------------------

/// `wb_render` 草案 48 B 实例布局（对齐蓝图 10 §3.4/§4/§5 与 25 章 `ArtDef` 约定）。
/// 注：R1 稿 §3.4 的 Rust 片段含 `pad: u32`，pos 8 + uv 16 + tint 16 + flip 4 + key 4 + pad 4 = 52 B；
/// 本原型去掉 `pad`，把 size/layer/flags 显式编码进 48 B（见 README §扩展）。
/// - pos[2]     0..8   左上角世界像素（已吸附）
/// - size[2]    8..16  世界像素宽高（ArtDef canvas × scale）
/// - uv[4]      16..32 图集归一化 UV（u0,v0,u1,v1）
/// - palette[4] 32..36 [色系索引 series, 强度 intensity(255=1.0), 受击闪白 flash, RenderLayer 层号]
/// - page u16   36..38 图集页
/// - flags u16  38..40 bit0 flip_x / bit1 sway（风摆）/ bit2 emissive
/// - key u64    40..48 排序键（y 量化 << 16 | id）
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct WbInstance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub uv: [f32; 4],
    pub palette: [u8; 4],
    pub page: u16,
    pub flags: u16,
    pub key: u64,
}

const _: () = assert!(std::mem::size_of::<WbInstance>() == 48);
const _: () = assert!(std::mem::offset_of!(WbInstance, pos) == 0);
const _: () = assert!(std::mem::offset_of!(WbInstance, size) == 8);
const _: () = assert!(std::mem::offset_of!(WbInstance, uv) == 16);
const _: () = assert!(std::mem::offset_of!(WbInstance, palette) == 32);
const _: () = assert!(std::mem::offset_of!(WbInstance, page) == 36);
const _: () = assert!(std::mem::offset_of!(WbInstance, flags) == 38);
const _: () = assert!(std::mem::offset_of!(WbInstance, key) == 40);

/// UI 覆盖层实例（40 B）：pos8 + size8 + uv16 + color4 + pad4
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct UiInstance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub uv: [f32; 4],
    pub color: [u8; 4],
    pub _pad: [u8; 4],
}

const _: () = assert!(std::mem::size_of::<UiInstance>() == 40);

// ---------------------------------------------------------------------------
// 配置
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct ExtConfig {
    pub out_w: u32,
    pub out_h: u32,
    pub vres_w: u32,
    pub vres_h: u32,
    pub lighting: bool, // B11 法线贴图单 pass 光照
    pub lights: u32,    // 点光数 0..2
    pub weather: bool,  // B12 天气/特效 pass 启用
    pub dither: bool,   // 4×4 Bayer 抖动
    pub water: bool,    // 水面扭曲
    pub rain: bool,     // 雨丝 + 雾
    pub ui: bool,       // B8/B9 UI 覆盖层
    pub ui_labels: u32,
    pub ui_two_tier: bool,
    pub sway: bool, // 装饰瓦片风摆（顶点位移）
    pub chunk: u32, // 精灵单批上限（0 = 单 draw）
    // --- 缩放/相机（U24/M-10 补充） ---
    pub zoom: f32,      // 虚拟像素/世界像素（1.0 = 16 px/格基线）
    pub cam: [f32; 2],  // 虚拟屏左上角世界坐标（世界像素）
    pub native: bool,   // true = 直接渲染到 1280×720（world_scale=zoom*2，无 upscale pass）
    pub tile_capacity: u32, // 动态瓦片缓冲容量（0 = 用初始 tiles 长度）
}

impl ExtConfig {
    pub fn rt640() -> Self {
        Self {
            out_w: 1280,
            out_h: 720,
            vres_w: 640,
            vres_h: 360,
            lighting: false,
            lights: 0,
            weather: false,
            dither: false,
            water: false,
            rain: false,
            ui: false,
            ui_labels: 0,
            ui_two_tier: false,
            sway: false,
            chunk: 0,
            zoom: 1.0,
            cam: [0.0, 0.0],
            native: false,
            tile_capacity: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// 法线贴图（由 albedo 的 alpha×亮度经 Sobel 自动生成，RG8；对齐 10 §5.2 / M-03①）
// ---------------------------------------------------------------------------

pub fn build_normal_map(albedo: &Image) -> Vec<u8> {
    let w = albedo.w as i32;
    let h = albedo.h as i32;
    let mut out = vec![0u8; (albedo.w * albedo.h * 2) as usize];
    let height = |x: i32, y: i32| -> f32 {
        if x < 0 || y < 0 || x >= w || y >= h {
            return 0.0;
        }
        let p = albedo.get(x as u32, y as u32);
        let a = p[3] as f32 / 255.0;
        a * (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0
    };
    for y in 0..h {
        for x in 0..w {
            let dx = (height(x + 1, y) - height(x - 1, y)) * 0.5;
            let dy = (height(x, y + 1) - height(x, y - 1)) * 0.5;
            let s = 3.0;
            let nx = -dx * s;
            let ny = -dy * s;
            let inv = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
            let enc = |v: f32| ((v * inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            let i = ((y as u32 * albedo.w + x as u32) * 2) as usize;
            out[i] = enc(nx);
            out[i + 1] = enc(ny);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 实例构建
// ---------------------------------------------------------------------------

pub fn build_wb_sprites(sc: &Scene, out: &mut Vec<WbInstance>) {
    build_wb_sprites_ex(sc, out, false);
}

/// `legacy_flip=true` 时复现旧 `Instance` 管线着色器的实际行为：旧布局 flags 字段位于 offset 38 未被
/// 顶点属性读取，着色器把 sort_key 低 32 位的 bit0 当 flip（= id & 1）。用于与旧管线逐像素对照。
pub fn build_wb_sprites_ex(sc: &Scene, out: &mut Vec<WbInstance>, legacy_flip: bool) {
    out.clear();
    let inv = 1.0 / ENT_PAGE_DIM as f32;
    let n = sc.order.len();
    for pos in 0..n {
        let ei = sc.order[pos];
        let e = &sc.entities[ei as usize];
        let frame = (e.phase as u32) % atlas::ENT_FRAMES;
        let (rx, ry, rw, rh) = atlas::entity_frame_rect(e.kind as u32, frame);
        let snap = |v: f32| v.round();
        let key = (sc.keys.get(ei as usize).copied().unwrap_or(0) as u64) << 16 | e.id as u64;
        let flip = if legacy_flip { (e.id & 1) != 0 } else { e.vx < 0.0 };
        out.push(WbInstance {
            pos: [snap(e.x - 8.0), snap(e.y - 24.0)],
            size: [16.0, 24.0],
            uv: [rx as f32 * inv, ry as f32 * inv, (rx + rw) as f32 * inv, (ry + rh) as f32 * inv],
            palette: [0, 255, (e.flash * 255.0).clamp(0.0, 255.0) as u8, 4], // layer 4 = L4 y 排序实体
            page: 0,
            flags: if flip { 1 } else { 0 },
            key,
        });
    }
}

pub fn wb_tile(inst: &Instance, layer: u8, sway: bool) -> WbInstance {
    WbInstance {
        pos: inst.pos,
        size: inst.size,
        uv: inst.uv,
        palette: [0, 255, 0, layer],
        page: inst.page as u16,
        flags: (inst.flags & 1) | if sway { 2 } else { 0 },
        key: 0,
    }
}

/// 生成 UI 覆盖层实例：面板矩形 + 标题 + `count` 条标签（tier0 8 px / tier1 16 px）。
pub fn build_ui_labels(count: usize, two_tier: bool, out: &mut Vec<UiInstance>) {
    out.clear();
    // 面板（白块 UV + 半透明色）
    font::layout_rect(0.0, 0.0, 1280.0, 28.0, 0, [24, 28, 42, 235], out);
    font::layout_rect(1052.0, 36.0, 220.0, 640.0, 0, [20, 24, 36, 200], out);
    font::layout_rect(0.0, 692.0, 1280.0, 28.0, 0, [24, 28, 42, 220], out);
    font::layout_text(
        "NEW WORLD BOX  PROTOTYPE HUD  POP 12,345  FOOD 4,210  WOOD 1,208  TICK 004200",
        12.0,
        6.0,
        1,
        [240, 232, 210, 255],
        out,
    );
    for i in 0..count {
        let tier: u8 = if two_tier && i % 5 == 0 { 1 } else { 0 };
        let col = i % 8;
        let row = i / 8;
        let x = 12.0 + (col as f32) * 128.0;
        let y = 36.0 + (row as f32) * 12.5;
        let text = format!("U{:03} H{:02} F{:03} T{}", i, 30 + (i * 7) % 70, (i * 37) % 1000, (i * 11) % 9);
        let color = if i % 7 == 0 { [255, 226, 150, 255] } else { [220, 228, 240, 255] };
        font::layout_text(&text, x, y, tier, color, out);
    }
}

// ---------------------------------------------------------------------------
// GPU 适配器选择（B8 集显/软适配器路径）
// ---------------------------------------------------------------------------

pub fn list_adapters() -> Vec<wgpu::AdapterInfo> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    adapters.iter().map(|a| a.get_info()).collect()
}

fn gpu_from_adapter(adapter: wgpu::Adapter) -> Result<GpuCtx, String> {
    let info = adapter.get_info();
    let has_timestamps = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
    let mut features = wgpu::Features::empty();
    if has_timestamps {
        features |= wgpu::Features::TIMESTAMP_QUERY;
    }
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("render-demo-ext-device"),
        required_features: features,
        required_limits: wgpu::Limits::default(),
        default_queue: wgpu::QueueDescriptor::default(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
    }))
    .map_err(|e| format!("request_device({}) 失败: {e}", info.name))?;
    Ok(GpuCtx { instance: wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle()), adapter, device, queue, info, has_timestamps })
}

/// 按设备类型选择适配器：`IntegratedGpu`（集显）或 `Cpu`（WARP/SwiftShader 等软适配器）。
pub fn gpu_select(device_type: wgpu::DeviceType) -> Result<GpuCtx, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    for a in adapters {
        let info = a.get_info();
        if info.device_type == device_type {
            match gpu_from_adapter(a) {
                Ok(g) => return Ok(g),
                Err(e) => return Err(e),
            }
        }
    }
    Err(format!("未找到 {device_type:?} 适配器"))
}

/// 选择指定后端的离散 GPU 适配器（用于同 GPU 跨后端容差对照，如 Vulkan vs DX12）。
pub fn gpu_select_backend(backend: wgpu::Backend) -> Result<GpuCtx, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    for a in adapters {
        let info = a.get_info();
        if info.backend == backend && info.device_type == wgpu::DeviceType::DiscreteGpu {
            return gpu_from_adapter(a);
        }
    }
    Err(format!("未找到 {backend:?} 离散 GPU 适配器"))
}

pub fn adapter_summary(info: &wgpu::AdapterInfo, timestamps: bool) -> AdapterSummary {
    AdapterSummary {
        name: info.name.clone(),
        backend: format!("{:?}", info.backend),
        device_type: format!("{:?}", info.device_type),
        driver: info.driver.clone(),
        driver_info: info.driver_info.clone(),
        vendor: info.vendor,
        device: info.device,
        timestamps,
    }
}

// ---------------------------------------------------------------------------
// 着色器 uniform 结构（与 shader_ext.wgsl 对齐）
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct ExtGlobals {
    viewport: [f32; 2],
    world_scale: f32,
    time: f32,
    fx: [f32; 4],
    cam: [f32; 2],
    _pad2: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct PointLight2 {
    pos: [f32; 2],
    radius: f32,
    intensity: f32,
    color: [f32; 4],
    falloff: f32,
    _p0: f32,
    _p1: f32,
    _p2: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct PbrParams {
    ambient: [f32; 4],
    sun_dir: [f32; 4],
    sun_color: [f32; 4],
    viewport: [f32; 4],
    lights: [PointLight2; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct WeatherParams {
    vsize: [f32; 4],
    fog: [f32; 4],
    rain: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct UpscaleParams {
    rect: [f32; 4],
    vsize: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct UiParams {
    viewport: [f32; 2],
    _pad: [f32; 2],
}

const NORMAL_CLEAR: wgpu::Color = wgpu::Color { r: 0.5, g: 0.5, b: 1.0, a: 1.0 };

// ---------------------------------------------------------------------------
// 扩展渲染器
// ---------------------------------------------------------------------------

pub struct ExtRenderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub cfg: ExtConfig,
    pub scale: u32,
    pub offset: (u32, u32),
    scene_tex: wgpu::Texture,
    scene_view: wgpu::TextureView,
    normal_rt: wgpu::Texture,
    normal_rt_view: wgpu::TextureView,
    lit_tex: wgpu::Texture,
    lit_view: wgpu::TextureView,
    weather_tex: wgpu::Texture,
    weather_view: wgpu::TextureView,
    output_tex: wgpu::Texture,
    output_view: wgpu::TextureView,
    _tile_tex: wgpu::Texture,
    _tile_norm_tex: wgpu::Texture,
    _ent_tex: wgpu::Texture,
    _ent_norm_tex: wgpu::Texture,
    _font_tex: wgpu::Texture,
    globals_buf: wgpu::Buffer,
    weather_buf: wgpu::Buffer,
    _pbr_buf: wgpu::Buffer,
    _upscale_buf: wgpu::Buffer,
    _ui_buf: wgpu::Buffer,
    bg_tiles: wgpu::BindGroup,
    bg_ent: wgpu::BindGroup,
    bg_pbr: wgpu::BindGroup,
    bg_weather: wgpu::BindGroup,
    bg_upscale: wgpu::BindGroup,
    bg_ui: wgpu::BindGroup,
    pipe_ldr: wgpu::RenderPipeline,
    pipe_mrt: wgpu::RenderPipeline,
    pipe_light: wgpu::RenderPipeline,
    pipe_weather: wgpu::RenderPipeline,
    pipe_upscale: wgpu::RenderPipeline,
    pipe_ui: wgpu::RenderPipeline,
    tile_buf: wgpu::Buffer,
    tile_capacity: u32,
    pub tile_ranges: [(u32, u32); 3],
    sprite_buf: wgpu::Buffer,
    pub sprite_capacity: u32,
    ui_inst_buf: wgpu::Buffer,
    pub ui_capacity: u32,
    query_set: Option<wgpu::QuerySet>,
    resolve_buf: Option<wgpu::Buffer>,
    read_buf: Option<wgpu::Buffer>,
    pub ts_period_ns: f32,
    globals_base: ExtGlobals,
    weather_base: WeatherParams,
    pub atlas_bytes: u64,
    pub normal_bytes: u64,
    pub font_bytes: u64,
    pub rt_bytes: u64,
}

fn create_atlas_array(device: &wgpu::Device, queue: &wgpu::Queue, imgs: &[Image], label: &str, format: wgpu::TextureFormat, bpp: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let w = imgs[0].w;
    let h = imgs[0].h;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: imgs.len() as u32 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for (i, img) in imgs.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z: i as u32 }, aspect: wgpu::TextureAspect::All },
            &img.px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * bpp), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }
    let view = tex.create_view(&wgpu::TextureViewDescriptor { label: Some(label), dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
    (tex, view)
}

fn create_tex2d(device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32, label: &str) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor { label: Some(label), ..Default::default() });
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

const WB_ATTRS: [wgpu::VertexAttribute; 6] = [
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Uint8x4, offset: 32, shader_location: 3 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Uint16x2, offset: 36, shader_location: 4 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Uint32, offset: 40, shader_location: 5 },
];

const UI_ATTRS: [wgpu::VertexAttribute; 4] = [
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Unorm8x4, offset: 32, shader_location: 3 },
];

impl ExtRenderer {
    pub fn new(gpu: &GpuCtx, cfg: ExtConfig, tiles: &[WbInstance], ground_n: u32, decor_n: u32, overlay_n: u32) -> Self {
        let device = gpu.device.clone();
        let queue = gpu.queue.clone();
        let (vw, vh) = (cfg.vres_w, cfg.vres_h);
        let (scene_tex, scene_view) = create_target(&device, vw, vh, "ext_scene");
        let (normal_rt, normal_rt_view) = create_target(&device, vw, vh, "ext_normal_rt");
        let (lit_tex, lit_view) = create_target(&device, vw, vh, "ext_lit");
        let (weather_tex, weather_view) = create_target(&device, vw, vh, "ext_weather");
        let (output_tex, output_view) = create_target(&device, cfg.out_w, cfg.out_h, "ext_output");

        // 图集 + 自动法线图 + 字体图集
        let tile_img = atlas::build_tile_atlas();
        let ent_img = atlas::build_entity_page(0);
        let tile_norm = build_normal_map(&tile_img);
        let ent_norm = build_normal_map(&ent_img);
        let font_img = font::build_font_atlas();
        let (tile_tex, tile_view) = create_atlas_array(&device, &queue, &[tile_img.clone()], "ext_tile_atlas", wgpu::TextureFormat::Rgba8Unorm, 4);
        let (ent_tex, ent_view) = create_atlas_array(&device, &queue, &[ent_img.clone()], "ext_ent_atlas", wgpu::TextureFormat::Rgba8Unorm, 4);
        let tile_norm_img = Image { w: tile_img.w, h: tile_img.h, px: tile_norm };
        let ent_norm_img = Image { w: ent_img.w, h: ent_img.h, px: ent_norm };
        let (tile_norm_tex, tile_norm_view) = create_atlas_array(&device, &queue, &[tile_norm_img.clone()], "ext_tile_normals", wgpu::TextureFormat::Rg8Unorm, 2);
        let (ent_norm_tex, ent_norm_view) = create_atlas_array(&device, &queue, &[ent_norm_img.clone()], "ext_ent_normals", wgpu::TextureFormat::Rg8Unorm, 2);
        let (font_tex, font_view) = create_tex2d(&device, &queue, font_img.w, font_img.h, "ext_font_atlas");
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &font_tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &font_img.px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(font_img.w * 4), rows_per_image: Some(font_img.h) },
            wgpu::Extent3d { width: font_img.w, height: font_img.h, depth_or_array_layers: 1 },
        );

        let atlas_bytes = (tile_img.bytes() + ent_img.bytes() + font_img.bytes()) as u64;
        let normal_bytes = (tile_norm_img.bytes() + ent_norm_img.bytes()) as u64;
        let font_bytes = font_img.bytes() as u64;
        let rt_bytes = ((vw * vh * 4) as u64) * 4 + (cfg.out_w * cfg.out_h * 4) as u64;

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ext_nearest"),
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

        let scale = (cfg.out_w / vw).min(cfg.out_h / vh).max(1);
        let offset = ((cfg.out_w - vw * scale) / 2, (cfg.out_h - vh * scale) / 2);

        let globals_base = ExtGlobals {
            viewport: if cfg.native { [cfg.out_w as f32, cfg.out_h as f32] } else { [vw as f32, vh as f32] },
            world_scale: if cfg.native { cfg.zoom * 2.0 } else { cfg.zoom },
            time: 0.0,
            fx: [if cfg.sway { 1.5 } else { 0.0 }, 0.0, 0.0, 0.0],
            cam: cfg.cam,
            _pad2: [0.0; 2],
        };
        let globals_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ext_globals"), contents: bytemuck::bytes_of(&globals_base), usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST });

        let up = UpscaleParams { rect: [offset.0 as f32, offset.1 as f32, scale as f32, 0.0], vsize: [vw as f32, vh as f32, 0.0, 0.0] };
        let upscale_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ext_upscale"), contents: bytemuck::bytes_of(&up), usage: wgpu::BufferUsages::UNIFORM });

        // B11 光照参数：黄昏偏夜环境 + 左上暖主光（对齐 10 §5.2/§7.5）+ 2 点光（暖/冷）
        let sun_len = (0.45f32 * 0.45 + 0.55 * 0.55 + 0.70 * 0.70).sqrt();
        let sun_dir = [-0.45 / sun_len, -0.55 / sun_len, 0.70 / sun_len, 0.85];
        let point = |pos: [f32; 2], radius: f32, intensity: f32, color: [f32; 4]| PointLight2 { pos, radius, intensity, color, falloff: 1.0, _p0: 0.0, _p1: 0.0, _p2: 0.0 };
        let pbr = PbrParams {
            ambient: [0.22, 0.24, 0.34, 1.0],
            sun_dir,
            sun_color: [1.0, 0.93, 0.78, 1.0],
            viewport: [vw as f32, vh as f32, cfg.lights.min(2) as f32, 0.0],
            lights: [
                point([160.0, 110.0], 70.0, 1.0, [1.0, 0.72, 0.36, 1.0]),
                point([480.0, 260.0], 70.0, 0.9, [0.45, 0.68, 1.0, 1.0]),
            ],
        };
        let pbr_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ext_pbr"), contents: bytemuck::bytes_of(&pbr), usage: wgpu::BufferUsages::UNIFORM });

        let weather_base = WeatherParams {
            vsize: [vw as f32, vh as f32, 0.0, if cfg.dither { 1.0 } else { 0.0 }],
            fog: if cfg.weather { [0.45, 0.52, 0.62, 0.22] } else { [0.0, 0.0, 0.0, 0.0] },
            rain: [
                if cfg.weather && cfg.rain { 1.0 } else { 0.0 },
                if cfg.weather && cfg.water { 1.5 } else { 0.0 },
                if cfg.weather && cfg.dither { 1.0 } else { 0.0 },
                if cfg.weather && cfg.water { 1.0 } else { 0.0 },
            ],
        };
        let weather_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ext_weather"), contents: bytemuck::bytes_of(&weather_base), usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST });

        let ui_params = UiParams { viewport: [cfg.out_w as f32, cfg.out_h as f32], _pad: [0.0; 2] };
        let ui_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ext_ui"), contents: bytemuck::bytes_of(&ui_params), usage: wgpu::BufferUsages::UNIFORM });

        // 着色器与布局
        let guard = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ext-shader"), source: wgpu::ShaderSource::Wgsl(include_str!("shader_ext.wgsl").into()) });
        if let Some(err) = pollster::block_on(guard.pop()) {
            eprintln!("[ext shader error] {err}");
            let cinfo = pollster::block_on(shader.get_compilation_info());
            for m in &cinfo.messages {
                eprintln!("[ext shader {:?}] {:?}: {}", m.message_type, m.location, m.message);
            }
            panic!("ext shader 编译失败");
        }
        let tex_entry = |binding: u32, dim: wgpu::TextureViewDimension| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: dim, multisampled: false },
            count: None,
        };
        let samp_entry = |binding: u32| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
        let ubo_entry = |binding: u32, vis: wgpu::ShaderStages| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: vis,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let bgl_scene = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ext_bgl_scene"),
            entries: &[ubo_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT), tex_entry(1, wgpu::TextureViewDimension::D2Array), tex_entry(2, wgpu::TextureViewDimension::D2Array), samp_entry(3)],
        });
        let bgl_fs = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ext_bgl_fs"),
            entries: &[ubo_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1, wgpu::TextureViewDimension::D2), samp_entry(2)],
        });
        let bgl_pbr = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ext_bgl_pbr"),
            entries: &[ubo_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1, wgpu::TextureViewDimension::D2), tex_entry(2, wgpu::TextureViewDimension::D2), samp_entry(3)],
        });
        let bgl_ui = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ext_bgl_ui"),
            entries: &[ubo_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT), tex_entry(1, wgpu::TextureViewDimension::D2), samp_entry(2)],
        });

        let bg_scene = |label: &str, albedo: &wgpu::TextureView, normal: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bgl_scene,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(albedo) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(normal) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        };
        let bg_tiles = bg_scene("ext_bg_tiles", &tile_view, &tile_norm_view);
        let bg_ent = bg_scene("ext_bg_ent", &ent_view, &ent_norm_view);
        let bg_pbr = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ext_bg_pbr"),
            layout: &bgl_pbr,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: pbr_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&scene_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&normal_rt_view) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let weather_src = if cfg.lighting { &lit_view } else { &scene_view };
        let bg_weather = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ext_bg_weather"),
            layout: &bgl_fs,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: weather_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(weather_src) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let upscale_src = if cfg.weather {
            &weather_view
        } else if cfg.lighting {
            &lit_view
        } else {
            &scene_view
        };
        let bg_upscale = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ext_bg_upscale"),
            layout: &bgl_fs,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: upscale_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(upscale_src) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let bg_ui = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ext_bg_ui"),
            layout: &bgl_ui,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ui_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&font_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });

        // 管线
        let pl_scene = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ext_pl_scene"), bind_group_layouts: &[Some(&bgl_scene)], immediate_size: 0 });
        let pl_fs = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ext_pl_fs"), bind_group_layouts: &[Some(&bgl_fs)], immediate_size: 0 });
        let pl_pbr = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ext_pl_pbr"), bind_group_layouts: &[Some(&bgl_pbr)], immediate_size: 0 });
        let pl_ui = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ext_pl_ui"), bind_group_layouts: &[Some(&bgl_ui)], immediate_size: 0 });
        let target = |blend: Option<wgpu::BlendState>| wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba8Unorm, blend, write_mask: wgpu::ColorWrites::ALL };
        let blend = wgpu::BlendState::ALPHA_BLENDING;
        let vb_wb = wgpu::VertexBufferLayout { array_stride: 48, step_mode: wgpu::VertexStepMode::Instance, attributes: &WB_ATTRS };
        let make_scene_pipe = |label: &str, entry: &str, targets: &[Option<wgpu::ColorTargetState>]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl_scene),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_wb48"), compilation_options: Default::default(), buffers: &[Some(vb_wb.clone())] },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(entry), compilation_options: Default::default(), targets }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipe_ldr = make_scene_pipe("ext_pipe_ldr", "fs_wb48", &[Some(target(Some(blend)))]);
        let pipe_mrt = make_scene_pipe("ext_pipe_mrt", "fs_wb48_mrt", &[Some(target(Some(blend))), Some(target(None))]);
        let make_fs_pipe = |label: &str, layout: &wgpu::PipelineLayout, entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_fullscreen"), compilation_options: Default::default(), buffers: &[] },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(entry), compilation_options: Default::default(), targets: &[Some(target(None))] }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipe_light = make_fs_pipe("ext_pipe_light", &pl_pbr, "fs_lighting_pbr");
        let pipe_weather = make_fs_pipe("ext_pipe_weather", &pl_fs, "fs_weather");
        let pipe_upscale = make_fs_pipe("ext_pipe_upscale", &pl_fs, "fs_upscale_ext");
        let vb_ui = wgpu::VertexBufferLayout { array_stride: 40, step_mode: wgpu::VertexStepMode::Instance, attributes: &UI_ATTRS };
        let pipe_ui = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ext_pipe_ui"),
            layout: Some(&pl_ui),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_ui"), compilation_options: Default::default(), buffers: &[Some(vb_ui)] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_ui"), compilation_options: Default::default(), targets: &[Some(target(Some(blend)))] }),
            multiview_mask: None,
            cache: None,
        });

        // 静态瓦片缓冲（3 层连续；zoom 基准可按帧上传可见瓦片子集）
        let tile_cap = tiles.len().max(cfg.tile_capacity as usize).max(1024) as u32;
        let tile_buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_tile_instances"), size: tile_cap as u64 * 48, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        if !tiles.is_empty() {
            queue.write_buffer(&tile_buf, 0, bytemuck::cast_slice(tiles));
        }
        let tile_ranges = [(0, ground_n), (ground_n, decor_n), (ground_n + decor_n, overlay_n)];

        let sprite_capacity = 1024u32;
        let sprite_buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_sprite_instances"), size: sprite_capacity as u64 * 48, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let ui_capacity = 1024u32;
        let ui_inst_buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_ui_instances"), size: ui_capacity as u64 * 40, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });

        let (query_set, resolve_buf, read_buf) = if gpu.has_timestamps {
            let count = MAX_TS_FRAMES * TS_PER_FRAME;
            let qs = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("ext_ts"), ty: wgpu::QueryType::Timestamp, count });
            let rb = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_ts_resolve"), size: count as u64 * 8, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
            let rdb = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_ts_read"), size: count as u64 * 8, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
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
            normal_rt,
            normal_rt_view,
            lit_tex,
            lit_view,
            weather_tex,
            weather_view,
            output_tex,
            output_view,
            _tile_tex: tile_tex,
            _tile_norm_tex: tile_norm_tex,
            _ent_tex: ent_tex,
            _ent_norm_tex: ent_norm_tex,
            _font_tex: font_tex,
            globals_buf,
            weather_buf,
            _pbr_buf: pbr_buf,
            _upscale_buf: upscale_buf,
            _ui_buf: ui_buf,
            bg_tiles,
            bg_ent,
            bg_pbr,
            bg_weather,
            bg_upscale,
            bg_ui,
            pipe_ldr,
            pipe_mrt,
            pipe_light,
            pipe_weather,
            pipe_upscale,
            pipe_ui,
            tile_buf,
            tile_capacity: tile_cap,
            tile_ranges,
            sprite_buf,
            sprite_capacity,
            ui_inst_buf,
            ui_capacity,
            query_set,
            resolve_buf,
            read_buf,
            ts_period_ns,
            globals_base,
            weather_base,
            atlas_bytes,
            normal_bytes,
            font_bytes,
            rt_bytes,
        }
    }

    /// 更新显示时钟（sway / 雨丝 / 水面扭曲；纯表现层，不占模拟 RNG）
    pub fn set_time(&self, t: f32) {
        let mut g = self.globals_base;
        g.time = t;
        self.queue.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&g));
        let mut w = self.weather_base;
        w.vsize[2] = t;
        self.queue.write_buffer(&self.weather_buf, 0, bytemuck::bytes_of(&w));
    }

    pub fn upload_sprites(&mut self, sprites: &[WbInstance]) -> u64 {
        let n = sprites.len() as u32;
        if n > self.sprite_capacity {
            let new_cap = n.next_power_of_two().max(1024);
            self.sprite_buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_sprite_instances"), size: new_cap as u64 * 48, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            self.sprite_capacity = new_cap;
        }
        if n > 0 {
            self.queue.write_buffer(&self.sprite_buf, 0, bytemuck::cast_slice(sprites));
        }
        n as u64 * 48
    }

    /// 上传可见瓦片子集（zoom 基准：按相机 AABB 剔除后的 3 层瓦片）
    pub fn upload_tiles(&mut self, tiles: &[WbInstance], gn: u32, dn: u32, on: u32) -> u64 {
        let n = tiles.len() as u32;
        if n > self.tile_capacity {
            let new_cap = n.next_power_of_two().max(1024);
            self.tile_buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_tile_instances"), size: new_cap as u64 * 48, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            self.tile_capacity = new_cap;
        }
        if n > 0 {
            self.queue.write_buffer(&self.tile_buf, 0, bytemuck::cast_slice(tiles));
        }
        self.tile_ranges = [(0, gn), (gn, dn), (gn + dn, on)];
        n as u64 * 48
    }

    pub fn upload_ui(&mut self, ui: &[UiInstance]) -> u64 {
        let n = ui.len() as u32;
        if n > self.ui_capacity {
            let new_cap = n.next_power_of_two().max(1024);
            self.ui_inst_buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_ui_instances"), size: new_cap as u64 * 40, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            self.ui_capacity = new_cap;
        }
        if n > 0 {
            self.queue.write_buffer(&self.ui_inst_buf, 0, bytemuck::cast_slice(ui));
        }
        n as u64 * 40
    }

    /// 编码一帧：scene(0/1) → lighting(2/3) → weather(4/5) → upscale(6/7) → ui(8/9)。返回 draw call 数。
    pub fn encode_frame(&self, encoder: &mut wgpu::CommandEncoder, sprite_count: u32, ui_count: u32, ts_base: Option<u32>) -> u32 {
        let mut draws = 0u32;
        let ts = |off: u32| -> Option<wgpu::RenderPassTimestampWrites<'_>> {
            match (ts_base, self.query_set.as_ref()) {
                (Some(b), Some(qs)) => Some(wgpu::RenderPassTimestampWrites { query_set: qs, beginning_of_pass_write_index: Some(b + off), end_of_pass_write_index: Some(b + off + 1) }),
                _ => None,
            }
        };
        fn color_att(view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> Option<wgpu::RenderPassColorAttachment<'_>> {
            Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })
        }
        let clear = || wgpu::LoadOp::Clear(CLEAR_COLOR);

        // --- Pass 1：场景（瓦片 3 层 + 48 B 精灵；B11 时 MRT albedo+normal） ---
        let direct = self.cfg.native && !self.cfg.lighting && !self.cfg.weather;
        {
            let scene_target = if direct { &self.output_view } else { &self.scene_view };
            let mut pass = if self.cfg.lighting {
                encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ext_scene_mrt"),
                    color_attachments: &[color_att(&self.scene_view, clear()), color_att(&self.normal_rt_view, wgpu::LoadOp::Clear(NORMAL_CLEAR))],
                    depth_stencil_attachment: None,
                    timestamp_writes: ts(0),
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
            } else {
                encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ext_scene"),
                    color_attachments: &[color_att(scene_target, clear())],
                    depth_stencil_attachment: None,
                    timestamp_writes: ts(0),
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
            };
            pass.set_pipeline(if self.cfg.lighting { &self.pipe_mrt } else { &self.pipe_ldr });
            pass.set_vertex_buffer(0, self.tile_buf.slice(..));
            pass.set_bind_group(0, &self.bg_tiles, &[]);
            for (start, count) in self.tile_ranges {
                if count > 0 {
                    pass.draw(0..6, start..start + count);
                    draws += 1;
                }
            }
            if sprite_count > 0 {
                pass.set_vertex_buffer(0, self.sprite_buf.slice(..));
                pass.set_bind_group(0, &self.bg_ent, &[]);
                if self.cfg.chunk > 0 {
                    let mut start = 0u32;
                    while start < sprite_count {
                        let c = (sprite_count - start).min(self.cfg.chunk);
                        pass.draw(0..6, start..start + c);
                        draws += 1;
                        start += c;
                    }
                } else {
                    pass.draw(0..6, 0..sprite_count);
                    draws += 1;
                }
            }
        }

        // --- Pass 2：B11 单 pass 法线光照 ---
        if self.cfg.lighting {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ext_lighting"),
                color_attachments: &[color_att(&self.lit_view, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
                depth_stencil_attachment: None,
                timestamp_writes: ts(2),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipe_light);
            pass.set_bind_group(0, &self.bg_pbr, &[]);
            pass.draw(0..3, 0..1);
            draws += 1;
        }

        // --- Pass 3：B12 天气/特效 ---
        if self.cfg.weather {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ext_weather"),
                color_attachments: &[color_att(&self.weather_view, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
                depth_stencil_attachment: None,
                timestamp_writes: ts(4),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipe_weather);
            pass.set_bind_group(0, &self.bg_weather, &[]);
            pass.draw(0..3, 0..1);
            draws += 1;
        }

        // --- Pass 4：最近邻整数放大（native 直绘模式跳过） ---
        if !direct {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ext_upscale"),
                color_attachments: &[color_att(&self.output_view, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
                depth_stencil_attachment: None,
                timestamp_writes: ts(6),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipe_upscale);
            pass.set_bind_group(0, &self.bg_upscale, &[]);
            pass.draw(0..3, 0..1);
            draws += 1;
        }

        // --- Pass 5：UI 覆盖层（1280×720 原生分辨率） ---
        if self.cfg.ui && ui_count > 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ext_ui"),
                color_attachments: &[color_att(&self.output_view, wgpu::LoadOp::Load)],
                depth_stencil_attachment: None,
                timestamp_writes: ts(8),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipe_ui);
            pass.set_vertex_buffer(0, self.ui_inst_buf.slice(..));
            pass.set_bind_group(0, &self.bg_ui, &[]);
            let mut start = 0u32;
            while start < ui_count {
                let c = (ui_count - start).min(BATCH_CAP);
                pass.draw(0..6, start..start + c);
                draws += 1;
                start += c;
            }
        }
        draws
    }

    pub fn submit_and_wait(&self, encoder: wgpu::CommandEncoder) {
        self.queue.submit([encoder.finish()]);
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    pub fn encode_ts_resolve(&self, encoder: &mut wgpu::CommandEncoder, count: u32) {
        if let (Some(qs), Some(rb), Some(rdb)) = (self.query_set.as_ref(), self.resolve_buf.as_ref(), self.read_buf.as_ref()) {
            encoder.resolve_query_set(qs, 0..count, rb, 0);
            encoder.copy_buffer_to_buffer(rb, 0, rdb, 0, count as u64 * 8);
        }
    }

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
            let data = slice.get_mapped_range().expect("ext ts mapped");
            data.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect::<Vec<u64>>()
        };
        rdb.unmap();
        out
    }

    fn read_tex(&self, tex: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let unpadded = w * 4;
        let padded = unpadded.div_ceil(256) * 256;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("ext_readback"), size: (padded * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ext_readback") });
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
            let data = slice.get_mapped_range().expect("ext readback mapped");
            for row in 0..h {
                let s = (row * padded) as usize;
                out.extend_from_slice(&data[s..s + unpadded as usize]);
            }
        }
        buf.unmap();
        out
    }

    pub fn read_output(&self) -> Vec<u8> {
        self.read_tex(&self.output_tex, self.cfg.out_w, self.cfg.out_h)
    }
}

// ---------------------------------------------------------------------------
// 报告结构
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AdapterSummary {
    pub name: String,
    pub backend: String,
    pub device_type: String,
    pub driver: String,
    pub driver_info: String,
    pub vendor: u32,
    pub device: u32,
    pub timestamps: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExtResult {
    pub name: String,
    pub n_sprites: u32,
    pub frames: u32,
    pub vres: String,
    pub out: String,
    pub draw_calls: u32,
    pub tile_instances: u32,
    pub sprite_instances: u32,
    pub ui_instances: u32,
    pub ui_draws: u32,
    pub upload_bytes_per_frame: u64,
    pub atlas_mib: f64,
    pub normal_mib: f64,
    pub font_atlas_bytes: u64,
    pub rt_mib: f64,
    pub tex_total_mib: f64,
    pub cpu_update_ms: Stat,
    pub cpu_sort_ms: Stat,
    pub cpu_build_ms: Stat,
    pub cpu_ui_ms: Stat,
    pub cpu_submit_ms: Stat,
    pub cpu_total_ms: Stat,
    pub frame_serial_ms: Stat,
    pub gpu_scene_ms: Stat,
    pub gpu_lighting_ms: Stat,
    pub gpu_weather_ms: Stat,
    pub gpu_upscale_ms: Stat,
    pub gpu_ui_ms: Stat,
    pub gpu_total_ms: Stat,
    pub pipelined_wall_ms: f64,
    pub fps_serial_p50: f64,
    pub fps_1pct_low: f64,
    pub ok_60fps_serial: bool,
    pub ok_60fps_gpu: bool,
    pub ok_ui_cpu_1ms: bool,
    pub ok_ui_gpu_1ms: bool,
    pub note: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StageTolerance {
    pub stage: String,
    pub tolerance: ToleranceReport,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CrossAdapter {
    pub secondary: AdapterSummary,
    pub tolerance: ToleranceReport,
    pub stages: Vec<StageTolerance>,
    pub png_primary: String,
    pub png_secondary: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExtReport {
    pub title: String,
    pub date: String,
    pub tag: String,
    pub host: HostInfo,
    pub primary: AdapterSummary,
    pub adapters_seen: Vec<AdapterSummary>,
    pub build: BuildInfo,
    pub results: Vec<ExtResult>,
    pub cross_adapter: Vec<CrossAdapter>,
    pub same_adapter_determinism: Option<ToleranceReport>,
    pub fullscene_png: String,
    pub notes: Vec<String>,
}

// ---------------------------------------------------------------------------
// 基准执行
// ---------------------------------------------------------------------------

fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[allow(clippy::too_many_arguments)]
pub fn run_ext_bench(gpu: &GpuCtx, cfg: ExtConfig, n: usize, frames: usize, warmup: usize, name: &str, seed: u64, note: &str) -> Result<ExtResult, String> {
    let layers = scene::build_tile_layers(cfg.vres_w, cfg.vres_h);
    let mut tiles: Vec<WbInstance> = Vec::with_capacity(layers.ground.len() + layers.decor.len() + layers.overlay.len());
    for inst in &layers.ground {
        tiles.push(wb_tile(inst, 0, false));
    }
    for inst in &layers.decor {
        tiles.push(wb_tile(inst, 1, cfg.sway));
    }
    for inst in &layers.overlay {
        tiles.push(wb_tile(inst, 2, false));
    }
    let (gn, dn, on) = (layers.ground.len() as u32, layers.decor.len() as u32, layers.overlay.len() as u32);
    let tile_n = tiles.len() as u32;
    let mut r = ExtRenderer::new(gpu, cfg, &tiles, gn, dn, on);
    let mut sc = Scene::new(n, seed, cfg.vres_w as f32, cfg.vres_h as f32);
    let mut sprites: Vec<WbInstance> = Vec::with_capacity(n);
    let mut ui_inst: Vec<UiInstance> = Vec::new();
    let dt = 1.0 / 60.0;

    let mut upd = Vec::with_capacity(frames);
    let mut sort_t = Vec::with_capacity(frames);
    let mut build_t = Vec::with_capacity(frames);
    let mut ui_t = Vec::with_capacity(frames);
    let mut submit_t = Vec::with_capacity(frames);
    let mut total_t = Vec::with_capacity(frames);
    let mut frame_t = Vec::with_capacity(frames);
    let mut draws_last = 0u32;
    let mut upload_last = 0u64;
    let mut ui_last = 0u32;
    let mut ui_draws_last = 0u32;

    for f in 0..(warmup + frames) {
        let t0 = Instant::now();
        sc.update(dt);
        let t1 = Instant::now();
        sc.fill_keys(SortMode::Y);
        sc.sort_radix();
        let t2 = Instant::now();
        build_wb_sprites(&sc, &mut sprites);
        let up_s = r.upload_sprites(&sprites);
        let t3 = Instant::now();
        let mut up_u = 0u64;
        if cfg.ui {
            build_ui_labels(cfg.ui_labels as usize, cfg.ui_two_tier, &mut ui_inst);
            up_u = r.upload_ui(&ui_inst);
        }
        let t4 = Instant::now();
        r.set_time(f as f32 * dt);
        let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ext_frame") });
        let draws = r.encode_frame(&mut enc, sprites.len() as u32, if cfg.ui { ui_inst.len() as u32 } else { 0 }, None);
        r.queue.submit([enc.finish()]);
        let t5 = Instant::now();
        let _ = r.device.poll(wgpu::PollType::wait_indefinitely());
        let t6 = Instant::now();
        if f >= warmup {
            upd.push(ms(t1 - t0));
            sort_t.push(ms(t2 - t1));
            build_t.push(ms(t3 - t2));
            ui_t.push(ms(t4 - t3));
            submit_t.push(ms(t5 - t4));
            total_t.push(ms(t5 - t0));
            frame_t.push(ms(t6 - t0));
            draws_last = draws;
            upload_last = up_s + up_u;
            ui_last = if cfg.ui { ui_inst.len() as u32 } else { 0 };
            ui_draws_last = if cfg.ui && ui_last > 0 { ui_last.div_ceil(BATCH_CAP) } else { 0 };
        }
    }

    // 批量提交 + GPU 时间戳
    let mut gpu_scene = Stat::default();
    let mut gpu_light = Stat::default();
    let mut gpu_weather = Stat::default();
    let mut gpu_up = Stat::default();
    let mut gpu_ui = Stat::default();
    let mut gpu_total = Stat::default();
    let mut pipelined_wall = 0.0;
    if gpu.has_timestamps {
        let f = (frames.min(MAX_TS_FRAMES as usize)).max(1) as u32;
        let sprite_n = sprites.len() as u32;
        let ui_n = if cfg.ui { ui_inst.len() as u32 } else { 0 };
        let start = Instant::now();
        for i in 0..f {
            r.set_time(i as f32 * dt);
            let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ext_batch") });
            r.encode_frame(&mut enc, sprite_n, ui_n, Some(i * TS_PER_FRAME));
            r.queue.submit([enc.finish()]);
        }
        let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ext_ts") });
        r.encode_ts_resolve(&mut enc, f * TS_PER_FRAME);
        r.queue.submit([enc.finish()]);
        let _ = r.device.poll(wgpu::PollType::wait_indefinitely());
        pipelined_wall = start.elapsed().as_secs_f64() * 1000.0 / f as f64;
        let ts = r.read_ts(f * TS_PER_FRAME);
        let period = r.ts_period_ns as f64 / 1e6;
        let mut vs = Vec::with_capacity(f as usize);
        let mut vl = Vec::new();
        let mut vw = Vec::new();
        let mut vu = Vec::new();
        let mut vui = Vec::new();
        let mut vt = Vec::with_capacity(f as usize);
        for i in 0..f as usize {
            let b = i * TS_PER_FRAME as usize;
            let sc_ms = ts[b + 1].saturating_sub(ts[b]) as f64 * period;
            vs.push(sc_ms);
            let mut tot = sc_ms;
            if cfg.lighting {
                let l = ts[b + 3].saturating_sub(ts[b + 2]) as f64 * period;
                vl.push(l);
                tot += l;
            }
            if cfg.weather {
                let w = ts[b + 5].saturating_sub(ts[b + 4]) as f64 * period;
                vw.push(w);
                tot += w;
            }
            let u = ts[b + 7].saturating_sub(ts[b + 6]) as f64 * period;
            vu.push(u);
            tot += u;
            if cfg.ui && ui_n > 0 {
                let ui = ts[b + 9].saturating_sub(ts[b + 8]) as f64 * period;
                vui.push(ui);
                tot += ui;
            }
            vt.push(tot);
        }
        gpu_scene = crate::bench::stat(&vs);
        gpu_light = crate::bench::stat(&vl);
        gpu_weather = crate::bench::stat(&vw);
        gpu_up = crate::bench::stat(&vu);
        gpu_ui = crate::bench::stat(&vui);
        gpu_total = crate::bench::stat(&vt);
    }

    let frame_serial = crate::bench::stat(&frame_t);
    let fps_serial_p50 = 1000.0 / frame_serial.p50.max(1e-6);
    let fps_1pct_low = 1000.0 / frame_serial.p99.max(1e-6);
    let cpu_ui = crate::bench::stat(&ui_t);
    let cpu_submit = crate::bench::stat(&submit_t);
    let atlas_mib = r.atlas_bytes as f64 / (1024.0 * 1024.0);
    let normal_mib = r.normal_bytes as f64 / (1024.0 * 1024.0);
    let rt_mib = r.rt_bytes as f64 / (1024.0 * 1024.0);
    let tex_total_mib = atlas_mib + normal_mib + rt_mib;

    Ok(ExtResult {
        name: name.to_string(),
        n_sprites: n as u32,
        frames: frames as u32,
        vres: format!("{}x{}", cfg.vres_w, cfg.vres_h),
        out: format!("{}x{}", cfg.out_w, cfg.out_h),
        draw_calls: draws_last,
        tile_instances: tile_n,
        sprite_instances: n as u32,
        ui_instances: ui_last,
        ui_draws: ui_draws_last,
        upload_bytes_per_frame: upload_last,
        atlas_mib,
        normal_mib,
        font_atlas_bytes: r.font_bytes,
        rt_mib,
        tex_total_mib,
        cpu_update_ms: crate::bench::stat(&upd),
        cpu_sort_ms: crate::bench::stat(&sort_t),
        cpu_build_ms: crate::bench::stat(&build_t),
        cpu_ui_ms: cpu_ui.clone(),
        cpu_submit_ms: cpu_submit.clone(),
        cpu_total_ms: crate::bench::stat(&total_t),
        frame_serial_ms: frame_serial.clone(),
        gpu_scene_ms: gpu_scene,
        gpu_lighting_ms: gpu_light,
        gpu_weather_ms: gpu_weather,
        gpu_upscale_ms: gpu_up,
        gpu_ui_ms: gpu_ui.clone(),
        gpu_total_ms: gpu_total.clone(),
        pipelined_wall_ms: pipelined_wall,
        fps_serial_p50,
        fps_1pct_low,
        ok_60fps_serial: frame_serial.p95 <= 16.667,
        ok_60fps_gpu: gpu_total.p95 <= 16.667 && gpu.has_timestamps,
        ok_ui_cpu_1ms: !cfg.ui || (cpu_ui.p95 + cpu_submit.p95) <= 1.0,
        ok_ui_gpu_1ms: !cfg.ui || gpu_ui.p95 <= 1.0 || !gpu.has_timestamps,
        note: note.to_string(),
    })
}

/// 固定场景离屏渲染一帧，返回 1280×720 RGBA（用于 B10 截图/确定性/容差比较）
pub fn render_fixed_scene(gpu: &GpuCtx, cfg: ExtConfig, n: usize, seed: u64, time_sec: f32) -> Result<Vec<u8>, String> {
    render_fixed_scene_ex(gpu, cfg, n, seed, time_sec, false)
}

pub fn render_fixed_scene_ex(gpu: &GpuCtx, cfg: ExtConfig, n: usize, seed: u64, time_sec: f32, legacy_flip: bool) -> Result<Vec<u8>, String> {
    let layers = scene::build_tile_layers(cfg.vres_w, cfg.vres_h);
    let mut tiles: Vec<WbInstance> = Vec::with_capacity(layers.ground.len() + layers.decor.len() + layers.overlay.len());
    for inst in &layers.ground {
        tiles.push(wb_tile(inst, 0, false));
    }
    for inst in &layers.decor {
        tiles.push(wb_tile(inst, 1, cfg.sway));
    }
    for inst in &layers.overlay {
        tiles.push(wb_tile(inst, 2, false));
    }
    let (gn, dn, on) = (layers.ground.len() as u32, layers.decor.len() as u32, layers.overlay.len() as u32);
    let mut r = ExtRenderer::new(gpu, cfg, &tiles, gn, dn, on);
    let mut sc = Scene::new(n, seed, cfg.vres_w as f32, cfg.vres_h as f32);
    let dt = 1.0 / 60.0;
    let steps = (time_sec * 60.0).round().max(1.0) as usize;
    for _ in 0..steps {
        sc.update(dt);
    }
    let mut sprites: Vec<WbInstance> = Vec::with_capacity(n);
    let mut ui_inst: Vec<UiInstance> = Vec::new();
    if n > 0 {
        sc.fill_keys(SortMode::Y);
        sc.sort_radix();
        build_wb_sprites_ex(&sc, &mut sprites, legacy_flip);
    }
    r.upload_sprites(&sprites);
    if cfg.ui {
        build_ui_labels(cfg.ui_labels as usize, cfg.ui_two_tier, &mut ui_inst);
        r.upload_ui(&ui_inst);
    }
    r.set_time(time_sec);
    let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ext_fixed") });
    r.encode_frame(&mut enc, sprites.len() as u32, if cfg.ui { ui_inst.len() as u32 } else { 0 }, None);
    r.submit_and_wait(enc);
    Ok(r.read_output())
}

/// 保存 RGBA8 PNG
pub fn save_rgba_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    save_png(path, w, h, rgba)
}

pub fn full_cfg() -> ExtConfig {
    ExtConfig { lighting: true, lights: 2, weather: true, dither: true, water: true, rain: true, ui: true, ui_labels: 120, sway: true, chunk: BATCH_CAP, ..ExtConfig::rt640() }
}

pub fn fixed_compare_spec() -> ToleranceSpec {
    ToleranceSpec::default()
}

/// 供 suite 使用：比较两帧并返回报告
pub fn compare_frames(a: &[u8], b: &[u8], w: u32, h: u32) -> Result<ToleranceReport, String> {
    tolerance::compare_rgba(a, b, w, h, &ToleranceSpec::default())
}

// 占位：保持 `Instance` 导入用于 wb_tile 类型（编译期检查）
const _: fn(&Instance) -> WbInstance = |i| wb_tile(i, 0, false);

// ---------------------------------------------------------------------------
// U24/M-10 补充：缩放/相机（0.25×–8× 连续缩放、锚点保持、缩放阶梯性能）
// ---------------------------------------------------------------------------

/// 相机中心 → 虚拟屏左上角世界坐标
pub fn cam_for_center(center: [f32; 2], vw: f32, vh: f32, zoom: f32) -> [f32; 2] {
    [center[0] - vw * 0.5 / zoom, center[1] - vh * 0.5 / zoom]
}

/// 相机吸附：世界→虚拟像素偏移量量化为整数虚拟像素（cam 为 1/zoom 的整数倍）
pub fn snap_cam(cam: [f32; 2], zoom: f32) -> [f32; 2] {
    [(cam[0] * zoom).floor() / zoom, (cam[1] * zoom).floor() / zoom]
}

/// 虚拟屏像素 → 世界像素
pub fn screen_to_world(screen: [f32; 2], cam: [f32; 2], zoom: f32) -> [f32; 2] {
    [cam[0] + screen[0] / zoom, cam[1] + screen[1] / zoom]
}

/// 世界像素 → 虚拟屏像素
pub fn world_to_screen(world: [f32; 2], cam: [f32; 2], zoom: f32) -> [f32; 2] {
    [(world[0] - cam[0]) * zoom, (world[1] - cam[1]) * zoom]
}

/// 以屏幕锚点（鼠标位置，虚拟像素）为中心缩放：保持锚点下的世界点不动。
/// `snap=true` 时把结果相机吸附到 1/zoom 虚拟像素格（像素完美模式，锚点漂移 ≤0.5 世界像素）。
pub fn zoom_about_anchor(cam: [f32; 2], anchor_screen: [f32; 2], z_old: f32, z_new: f32, snap: bool) -> [f32; 2] {
    let w = screen_to_world(anchor_screen, cam, z_old);
    let c = [w[0] - anchor_screen[0] / z_new, w[1] - anchor_screen[1] / z_new];
    if snap { snap_cam(c, z_new) } else { c }
}

/// 整数缩放档（世界像素 → 整数虚拟像素：最近邻严格像素完美）
pub fn is_integer_zoom(z: f32) -> bool {
    (z - z.round()).abs() < 1e-4
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ZoomResult {
    pub name: String,
    pub mode: String,
    pub zoom: f32,
    pub world_px: u32,
    pub n_sprites_world: u32,
    pub visible_sprites: u32,
    pub visible_ground: u32,
    pub visible_decor: u32,
    pub visible_overlay: u32,
    pub visible_tiles: u32,
    pub triangles: u64,
    pub draw_calls: u32,
    pub upload_bytes_per_frame: u64,
    pub cpu_update_ms: Stat,
    pub cpu_sort_ms: Stat,
    pub cpu_cull_ms: Stat,
    pub cpu_submit_ms: Stat,
    pub frame_serial_ms: Stat,
    pub gpu_scene_ms: Stat,
    pub gpu_upscale_ms: Stat,
    pub gpu_total_ms: Stat,
    pub fps_serial_p50: f64,
    pub fps_1pct_low: f64,
    pub ok_60fps_serial: bool,
    pub ok_60fps_gpu: bool,
}

/// 缩放阶梯基准：4096×4096 世界像素（256×256 格）上 20k 精灵 + 全图瓦片，按相机 AABB 剔除后渲染。
/// `native=false`：640×360 RT + 2× 放大；`native=true`：直接 1280×720（world_scale = zoom*2）。
#[allow(clippy::too_many_arguments)]
pub fn run_zoom_bench(gpu: &GpuCtx, native: bool, zoom: f32, n: usize, frames: usize, warmup: usize, name: &str, seed: u64) -> Result<ZoomResult, String> {
    let world_px = 4096u32;
    let layers = scene::build_tile_layers(world_px, world_px);
    let g_tiles: Vec<WbInstance> = layers.ground.iter().map(|i| wb_tile(i, 0, false)).collect();
    let d_tiles: Vec<WbInstance> = layers.decor.iter().map(|i| wb_tile(i, 1, false)).collect();
    let o_tiles: Vec<WbInstance> = layers.overlay.iter().map(|i| wb_tile(i, 2, false)).collect();
    let (vw, vh) = (640.0f32, 360.0f32);
    let center = [world_px as f32 * 0.5, world_px as f32 * 0.5];
    let cam = snap_cam(cam_for_center(center, vw, vh, zoom), zoom);
    let cfg = ExtConfig { zoom, cam, native, chunk: BATCH_CAP, tile_capacity: 24000, ..ExtConfig::rt640() };
    let mut r = ExtRenderer::new(gpu, cfg, &[], 0, 0, 0);
    let mut sc = Scene::new(n, seed, world_px as f32, world_px as f32);
    let mut vis_tiles: Vec<WbInstance> = Vec::with_capacity(24000);
    let mut vis_sprites: Vec<WbInstance> = Vec::with_capacity(n);
    let dt = 1.0 / 60.0;
    let (wx0, wy0) = (cam[0], cam[1]);
    let (wx1, wy1) = (cam[0] + vw / zoom, cam[1] + vh / zoom);
    let inv = 1.0 / ENT_PAGE_DIM as f32;

    let mut upd = Vec::with_capacity(frames);
    let mut sort_t = Vec::with_capacity(frames);
    let mut cull_t = Vec::with_capacity(frames);
    let mut submit_t = Vec::with_capacity(frames);
    let mut frame_t = Vec::with_capacity(frames);
    let mut draws_last = 0u32;
    let mut upload_last = 0u64;
    let mut counts_last = (0u32, 0u32, 0u32, 0u32); // sprites, ground, decor, overlay

    for f in 0..(warmup + frames) {
        let t0 = Instant::now();
        sc.update(dt);
        let t1 = Instant::now();
        sc.fill_keys(SortMode::Y);
        sc.sort_radix();
        let t2 = Instant::now();
        // 瓦片剔除（3 层按 AABB）
        vis_tiles.clear();
        for t in &g_tiles {
            if t.pos[0] + t.size[0] > wx0 && t.pos[0] < wx1 && t.pos[1] + t.size[1] > wy0 && t.pos[1] < wy1 {
                vis_tiles.push(*t);
            }
        }
        let gn = vis_tiles.len() as u32;
        for t in &d_tiles {
            if t.pos[0] + t.size[0] > wx0 && t.pos[0] < wx1 && t.pos[1] + t.size[1] > wy0 && t.pos[1] < wy1 {
                vis_tiles.push(*t);
            }
        }
        let dn = vis_tiles.len() as u32 - gn;
        for t in &o_tiles {
            if t.pos[0] + t.size[0] > wx0 && t.pos[0] < wx1 && t.pos[1] + t.size[1] > wy0 && t.pos[1] < wy1 {
                vis_tiles.push(*t);
            }
        }
        let on = vis_tiles.len() as u32 - gn - dn;
        // 精灵剔除 + 构建（保持 Y 序）
        vis_sprites.clear();
        for pos in 0..sc.order.len() {
            let ei = sc.order[pos];
            let e = &sc.entities[ei as usize];
            let sx = (e.x - 8.0).round();
            let sy = (e.y - 24.0).round();
            if sx + 16.0 <= wx0 || sx >= wx1 || sy + 24.0 <= wy0 || sy >= wy1 {
                continue;
            }
            let frame = (e.phase as u32) % atlas::ENT_FRAMES;
            let (rx, ry, rw, rh) = atlas::entity_frame_rect(e.kind as u32, frame);
            let key = (sc.keys.get(ei as usize).copied().unwrap_or(0) as u64) << 16 | e.id as u64;
            vis_sprites.push(WbInstance {
                pos: [sx, sy],
                size: [16.0, 24.0],
                uv: [rx as f32 * inv, ry as f32 * inv, (rx + rw) as f32 * inv, (ry + rh) as f32 * inv],
                palette: [0, 255, (e.flash * 255.0).clamp(0.0, 255.0) as u8, 4],
                page: 0,
                flags: if e.vx < 0.0 { 1 } else { 0 },
                key,
            });
        }
        let t3 = Instant::now();
        let up = r.upload_tiles(&vis_tiles, gn, dn, on) + r.upload_sprites(&vis_sprites);
        r.set_time(f as f32 * dt);
        let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("zoom_frame") });
        let draws = r.encode_frame(&mut enc, vis_sprites.len() as u32, 0, None);
        r.queue.submit([enc.finish()]);
        let t4 = Instant::now();
        let _ = r.device.poll(wgpu::PollType::wait_indefinitely());
        let t5 = Instant::now();
        if f >= warmup {
            upd.push(ms(t1 - t0));
            sort_t.push(ms(t2 - t1));
            cull_t.push(ms(t3 - t2));
            submit_t.push(ms(t4 - t3));
            frame_t.push(ms(t5 - t0));
            draws_last = draws;
            upload_last = up;
            counts_last = (vis_sprites.len() as u32, gn, dn, on);
        }
    }

    let mut gpu_scene = Stat::default();
    let mut gpu_up = Stat::default();
    let mut gpu_total = Stat::default();
    if gpu.has_timestamps {
        let f = (frames.min(MAX_TS_FRAMES as usize)).max(1) as u32;
        let sp_n = vis_sprites.len() as u32;
        let start = Instant::now();
        for i in 0..f {
            r.set_time(i as f32 * dt);
            let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("zoom_batch") });
            r.encode_frame(&mut enc, sp_n, 0, Some(i * TS_PER_FRAME));
            r.queue.submit([enc.finish()]);
        }
        let mut enc = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("zoom_ts") });
        r.encode_ts_resolve(&mut enc, f * TS_PER_FRAME);
        r.queue.submit([enc.finish()]);
        let _ = r.device.poll(wgpu::PollType::wait_indefinitely());
        let pipelined = start.elapsed().as_secs_f64() * 1000.0 / f as f64;
        let _ = pipelined;
        let ts = r.read_ts(f * TS_PER_FRAME);
        let period = r.ts_period_ns as f64 / 1e6;
        let mut vs = Vec::with_capacity(f as usize);
        let mut vu = Vec::new();
        let mut vt = Vec::with_capacity(f as usize);
        for i in 0..f as usize {
            let b = i * TS_PER_FRAME as usize;
            let s = ts[b + 1].saturating_sub(ts[b]) as f64 * period;
            vs.push(s);
            let mut tot = s;
            if !native {
                let u = ts[b + 7].saturating_sub(ts[b + 6]) as f64 * period;
                vu.push(u);
                tot += u;
            }
            vt.push(tot);
        }
        gpu_scene = crate::bench::stat(&vs);
        gpu_up = crate::bench::stat(&vu);
        gpu_total = crate::bench::stat(&vt);
    }

    let frame_serial = crate::bench::stat(&frame_t);
    let (vs_n, gn, dn, on) = counts_last;
    let vis_tiles_n = gn + dn + on;
    let triangles = ((vs_n + vis_tiles_n) as u64) * 2;
    Ok(ZoomResult {
        name: name.to_string(),
        mode: if native { "native1280".into() } else { "rt640x2".into() },
        zoom,
        world_px,
        n_sprites_world: n as u32,
        visible_sprites: vs_n,
        visible_ground: gn,
        visible_decor: dn,
        visible_overlay: on,
        visible_tiles: vis_tiles_n,
        triangles,
        draw_calls: draws_last,
        upload_bytes_per_frame: upload_last,
        cpu_update_ms: crate::bench::stat(&upd),
        cpu_sort_ms: crate::bench::stat(&sort_t),
        cpu_cull_ms: crate::bench::stat(&cull_t),
        cpu_submit_ms: crate::bench::stat(&submit_t),
        frame_serial_ms: frame_serial.clone(),
        gpu_scene_ms: gpu_scene,
        gpu_upscale_ms: gpu_up,
        gpu_total_ms: gpu_total.clone(),
        fps_serial_p50: 1000.0 / frame_serial.p50.max(1e-6),
        fps_1pct_low: 1000.0 / frame_serial.p99.max(1e-6),
        ok_60fps_serial: frame_serial.p95 <= 16.667,
        ok_60fps_gpu: gpu_total.p95 <= 16.667 && gpu.has_timestamps,
    })
}
