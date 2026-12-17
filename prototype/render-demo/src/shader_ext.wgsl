// render-demo 扩展验证着色器（WGSL，手写，无外部 crate）：
// - B5：48 B `WbInstance`（pos/size/uv/palette[series,intensity,flash,layer]/page+flags/key）实例化精灵与瓦片
// - B11：MRT 场景 pass 输出 albedo + 法线，单 pass 2D 光照（环境光 + 太阳方向光 + 2 点光，法线贴图）
// - B12：天气/特效 pass（雨丝 + 雾 + 4×4 Bayer 抖动 + 水面扭曲；显示时钟驱动，无状态）
// - B8：最近邻整数 2× 放大 + UI 覆盖层（位图字体/面板，原生 1280×720 目标上 alpha 混合）

struct ExtGlobals {
    viewport: vec2<f32>,   // 目标像素尺寸（RT 模式 = 虚拟分辨率）
    world_scale: f32,      // 世界像素 → 目标像素倍率（RT=zoom，native=zoom*2）
    time: f32,             // 显示时钟（秒，仅表现层）
    fx: vec4<f32>,         // x = 风摆幅度(px)；yzw 保留
    cam: vec2<f32>,        // 虚拟屏左上角对应的世界坐标（世界像素）
    _pad2: vec2<f32>,
};
@group(0) @binding(0) var<uniform> g: ExtGlobals;
@group(0) @binding(1) var albedo_tex: texture_2d_array<f32>;
@group(0) @binding(2) var normal_tex: texture_2d_array<f32>;
@group(0) @binding(3) var atlas_samp: sampler;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) palette: vec4<f32>, // x=series/255, y=intensity/255, z=flash/255, w=layer/255
    @location(2) extra: vec2<f32>,   // x=page, y=flags
};

@vertex
fn vs_wb48(
    @builtin(vertex_index) vi: u32,
    @location(0) pos: vec2<f32>,     // 世界像素（已吸附，左上角）
    @location(1) size: vec2<f32>,    // 世界像素宽高
    @location(2) uv: vec4<f32>,      // u0,v0,u1,v1
    @location(3) palette: vec4<u32>, // Uint8x4: series, intensity, flash, layer
    @location(4) pf: vec2<u32>,      // Uint16x2: page, flags（bit0 flip_x, bit1 sway, bit2 emissive）
    @location(5) key: u32,           // Uint32: 排序键低 32 位
) -> VOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let c = corners[vi];
    let flags = pf.y;
    var p = pos;
    // 风摆（flags bit1）：仅装饰层；顶点级，顶部摆动大、底部固定；显示时钟驱动，不占模拟 RNG
    if ((flags & 2u) != 0u) {
        let amp = g.fx.x;
        p.x += sin(g.time * 2.2 + pos.y * 0.15 + pos.x * 0.03) * amp * (1.0 - c.y);
    }
    let world = (p + c * size - g.cam) * g.world_scale;
    let ndc = vec2<f32>(world.x / g.viewport.x * 2.0 - 1.0, 1.0 - world.y / g.viewport.y * 2.0);
    var u = mix(uv.x, uv.z, c.x);
    let v = mix(uv.y, uv.w, c.y);
    if ((flags & 1u) != 0u) {
        u = mix(uv.z, uv.x, c.x);
    }
    var o: VOut;
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.uv = vec2<f32>(u, v);
    o.palette = vec4<f32>(
        f32(palette.x) / 255.0,
        f32(palette.y) / 255.0,
        f32(palette.z) / 255.0,
        f32(palette.w) / 255.0,
    );
    o.extra = vec2<f32>(f32(pf.x), f32(flags));
    let _k = key;
    return o;
}

fn shade(albedo: vec4<f32>, palette: vec4<f32>) -> vec3<f32> {
    // palette: x=色系索引（stub：染色 LUT 未接入，乘 1.0）、y=强度/亮度乘子（255=1.0）、z=受击闪白
    var rgb = albedo.rgb * palette.y;
    rgb = mix(rgb, vec3<f32>(1.0, 1.0, 1.0), clamp(palette.z, 0.0, 1.0));
    return rgb;
}

@fragment
fn fs_wb48(in: VOut) -> @location(0) vec4<f32> {
    let layer = i32(in.extra.x + 0.5);
    let c = textureSample(albedo_tex, atlas_samp, in.uv, layer);
    if (c.a < 0.004) {
        discard;
    }
    return vec4<f32>(shade(c, in.palette), c.a);
}

struct MrtOut {
    @location(0) albedo: vec4<f32>,
    @location(1) normal: vec4<f32>,
};

@fragment
fn fs_wb48_mrt(in: VOut) -> MrtOut {
    let layer = i32(in.extra.x + 0.5);
    let c = textureSample(albedo_tex, atlas_samp, in.uv, layer);
    if (c.a < 0.004) {
        discard;
    }
    let nr = textureSample(normal_tex, atlas_samp, in.uv, layer);
    let nx = nr.x * 2.0 - 1.0;
    let ny = nr.y * 2.0 - 1.0;
    let nz = sqrt(max(1.0 - nx * nx - ny * ny, 0.001));
    var o: MrtOut;
    o.albedo = vec4<f32>(shade(c, in.palette), c.a);
    o.normal = vec4<f32>(nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5, 1.0);
    return o;
}

// ---------- 全屏三角形 ----------
struct FOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) p: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) vi: u32) -> FOut {
    var p = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0),
    );
    var o: FOut;
    o.pos = vec4<f32>(p[vi], 0.0, 1.0);
    o.p = p[vi];
    return o;
}

// ---------- B11 单 pass 2D 光照（albedo + 法线贴图 + 太阳方向光 + 2 点光 + 环境光） ----------
struct PointLight2 {
    pos: vec2<f32>,     // 目标像素（虚拟分辨率）
    radius: f32,
    intensity: f32,
    color: vec4<f32>,
    falloff: f32,
    _p0: f32,
    _p1: f32,
    _p2: f32,
};

struct PbrParams {
    ambient: vec4<f32>,     // rgb 环境色
    sun_dir: vec4<f32>,     // xyz = 指向光源方向（已归一化），w = 强度
    sun_color: vec4<f32>,   // rgb
    viewport: vec4<f32>,    // x=宽, y=高, z=点光数(0..2), w=保留
    lights: array<PointLight2, 2>,
};
@group(0) @binding(0) var<uniform> pp: PbrParams;
@group(0) @binding(1) var albedo_src: texture_2d<f32>;
@group(0) @binding(2) var normal_src: texture_2d<f32>;
@group(0) @binding(3) var pbr_samp: sampler;

@fragment
fn fs_lighting_pbr(in: FOut) -> @location(0) vec4<f32> {
    let uv = in.pos.xy / pp.viewport.xy;
    let a = textureSample(albedo_src, pbr_samp, uv).rgb;
    let nraw = textureSample(normal_src, pbr_samp, uv).xyz * 2.0 - 1.0;
    let n = normalize(vec3<f32>(nraw.x, nraw.y, max(nraw.z, 0.001)));
    let ndl = max(dot(n, pp.sun_dir.xyz), 0.0);
    var c = a * (pp.ambient.rgb + pp.sun_color.rgb * (ndl * pp.sun_dir.w));
    let count = u32(pp.viewport.z);
    for (var i = 0u; i < count; i = i + 1u) {
        let l = pp.lights[i];
        let to_l = l.pos - in.pos.xy;
        let d = length(to_l);
        let s = d / max(l.radius, 0.001);
        if (s < 1.0) {
            let dir = vec3<f32>(to_l / max(d, 0.001), 0.0);
            let ndl2 = max(dot(n, dir), 0.0) * 0.7 + 0.3;
            let q = 1.0 - s * s;
            let atten = l.intensity * q * q / (1.0 + l.falloff * s * s);
            c += a * l.color.rgb * (atten * ndl2);
        }
    }
    return vec4<f32>(c, 1.0);
}

// ---------- B12 天气/特效 pass（雨丝 + 雾 + 4×4 Bayer 抖动 + 水面扭曲） ----------
struct WeatherParams {
    vsize: vec4<f32>,   // x=宽, y=高, z=显示时间(s), w=抖动强度
    fog: vec4<f32>,     // rgb 雾色, a 雾浓度
    rain: vec4<f32>,    // x=雨强, y=水面扭曲幅度(px), z=抖动开关(0/1), w=水面扭曲开关(0/1)
};
@group(0) @binding(0) var<uniform> wp: WeatherParams;
@group(0) @binding(1) var wsrc: texture_2d<f32>;
@group(0) @binding(2) var wsamp: sampler;

fn hash11(x: f32) -> f32 {
    let s = sin(x * 127.1 + 311.7) * 43758.5453;
    return fract(s);
}

fn bayer4(p: vec2<u32>) -> f32 {
    var m = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    let i = (p.y % 4u) * 4u + (p.x % 4u);
    return (m[i] + 0.5) / 16.0;
}

@fragment
fn fs_weather(in: FOut) -> @location(0) vec4<f32> {
    let p = in.pos.xy;
    let vp = wp.vsize.xy;
    let uv = p / vp;
    var c = textureSample(wsrc, wsamp, uv);
    // 水面扭曲：按水体色相判别（蓝通道显著高于红/绿），小振幅正弦偏移；无状态
    if (wp.rain.w > 0.5) {
        let is_water = select(0.0, 1.0, (c.b > c.r + 0.10) && (c.b > c.g + 0.04));
        let off = vec2<f32>(
            sin(p.y * 0.42 + wp.vsize.z * 2.1),
            cos(p.x * 0.35 + wp.vsize.z * 1.7),
        ) * wp.rain.y * is_water / vp;
        let c2 = textureSample(wsrc, wsamp, uv + off);
        c = select(c, c2, is_water > 0.5);
    }
    // 雾/阴天色调
    c = vec4<f32>(mix(c.rgb, wp.fog.rgb, wp.fog.a), c.a);
    // 雨丝：每 6 px 一列，列哈希决定速度/相位/是否落雨；显示时钟驱动、派生 RNG（hash），不占模拟 RNG
    if (wp.rain.x > 0.0) {
        let col = floor(p.x / 6.0);
        let rnd = hash11(col * 1.37 + 0.5);
        let speed = 160.0 + rnd * 120.0;
        let yy = fract((p.y - wp.vsize.z * speed) / 64.0 + rnd * 7.0);
        let streak = smoothstep(0.86, 0.98, yy) * step(0.72, rnd);
        let a = streak * 0.38 * wp.rain.x;
        c = vec4<f32>(mix(c.rgb, vec3<f32>(0.78, 0.84, 0.95), a), c.a);
    }
    // 4×4 Bayer 抖动（5-bit 量化）；wp.vsize.w 为抖动强度
    if (wp.rain.z > 0.5) {
        let b = bayer4(vec2<u32>(u32(p.x), u32(p.y))) - 0.5;
        let d = wp.vsize.w;
        let q = floor(clamp(c.rgb * 31.0 + b * d + 0.5, vec3<f32>(0.0), vec3<f32>(31.0))) / 31.0;
        c = vec4<f32>(q, c.a);
    }
    return vec4<f32>(c.rgb, 1.0);
}

// ---------- 最近邻整数放大 ----------
struct UpscaleParams {
    rect: vec4<f32>,   // offset_x, offset_y, scale, _pad
    vsize: vec4<f32>,  // 虚拟宽, 虚拟高, _, _
};
@group(0) @binding(0) var<uniform> up: UpscaleParams;
@group(0) @binding(1) var usrc: texture_2d<f32>;
@group(0) @binding(2) var usamp: sampler;

@fragment
fn fs_upscale_ext(in: FOut) -> @location(0) vec4<f32> {
    let q = in.pos.xy - up.rect.xy;
    let vp = floor(q / up.rect.z);
    if (vp.x < 0.0 || vp.y < 0.0 || vp.x >= up.vsize.x || vp.y >= up.vsize.y) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let uv = (vp + 0.5) / up.vsize.xy;
    let c = textureSample(usrc, usamp, uv);
    return vec4<f32>(c.rgb, 1.0);
}

// ---------- UI 覆盖层（位图字体 + 面板，1280×720 原生分辨率） ----------
struct UiParams {
    viewport: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> uip: UiParams;
@group(0) @binding(1) var font_tex: texture_2d<f32>;
@group(0) @binding(2) var font_samp: sampler;

struct UiOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_ui(
    @builtin(vertex_index) vi: u32,
    @location(0) pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) uv: vec4<f32>,
    @location(3) color: vec4<f32>,
) -> UiOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let c = corners[vi];
    let world = pos + c * size;
    let ndc = vec2<f32>(world.x / uip.viewport.x * 2.0 - 1.0, 1.0 - world.y / uip.viewport.y * 2.0);
    var o: UiOut;
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.uv = vec2<f32>(mix(uv.x, uv.z, c.x), mix(uv.y, uv.w, c.y));
    o.color = color;
    return o;
}

@fragment
fn fs_ui(in: UiOut) -> @location(0) vec4<f32> {
    let t = textureSample(font_tex, font_samp, in.uv);
    let a = t.a * in.color.a;
    if (a < 0.004) {
        discard;
    }
    return vec4<f32>(in.color.rgb, a);
}
