// render-demo 着色器（WGSL）：实例化精灵/瓦片 + 光照 pass + 最近邻整数放大
// 所有坐标：世界像素（y 向下），虚拟分辨率 640x360 或 480x270。

struct Globals {
    viewport: vec2<f32>,   // 目标像素尺寸（rt 模式=虚拟分辨率；native 模式=1280x720）
    world_scale: f32,      // 每个世界像素对应的目标像素数（rt=1，native=zoom）
    _pad: f32,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var atlas_tex: texture_2d_array<f32>;
@group(0) @binding(2) var atlas_samp: sampler;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) extra: vec2<f32>, // x = flash(0..1), y = atlas layer
};

@vertex
fn vs_sprite(
    @builtin(vertex_index) vi: u32,
    @location(0) pos: vec2<f32>,     // 左上角（世界像素）
    @location(1) size: vec2<f32>,    // 宽高（世界像素）
    @location(2) uv: vec4<f32>,      // u0,v0,u1,v1
    @location(3) color: vec4<f32>,   // 乘色 RGBA
    @location(4) fp: vec2<u32>,      // x=flash(0..255), y=page
    @location(5) flags: u32,         // bit0 = flip_x（取自 sort_key 低 16 位）
) -> VOut {
    // 两个三角形：0,1,2 / 2,1,3
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let c = corners[vi];
    let world = (pos + c * size) * g.world_scale;
    let ndc = vec2<f32>(
        world.x / g.viewport.x * 2.0 - 1.0,
        1.0 - world.y / g.viewport.y * 2.0,
    );
    var u = mix(uv.x, uv.z, c.x);
    let v = mix(uv.y, uv.w, c.y);
    if ((flags & 1u) != 0u) {
        u = mix(uv.z, uv.x, c.x);
    }
    var o: VOut;
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.uv = vec2<f32>(u, v);
    o.color = color;
    o.extra = vec2<f32>(f32(fp.x) / 255.0, f32(fp.y));
    return o;
}

@fragment
fn fs_sprite(in: VOut) -> @location(0) vec4<f32> {
    let layer = i32(in.extra.y + 0.5); // 已由顶点阶段从整数页号转来
    let c = textureSample(atlas_tex, atlas_samp, in.uv, layer);
    let a = c.a * in.color.a;
    if (a < 0.004) {
        discard;
    }
    var rgb = c.rgb * in.color.rgb;
    // 受击闪白：向白色线性混合
    rgb = mix(rgb, vec3<f32>(1.0, 1.0, 1.0), clamp(in.extra.x, 0.0, 1.0));
    return vec4<f32>(rgb, a);
}

// ---------- 全屏三角形（放大 / 光照 / 呈现共用） ----------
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

struct UpscaleParams {
    rect: vec4<f32>,   // offset_x, offset_y, scale(整数), _pad —— 目标像素
    vsize: vec4<f32>,  // 虚拟宽, 虚拟高, _, _
};
@group(0) @binding(0) var<uniform> up: UpscaleParams;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var src_samp: sampler;

@fragment
fn fs_upscale(in: FOut) -> @location(0) vec4<f32> {
    // in.pos.xy 是目标像素中心（x+0.5, y+0.5），左上角为原点
    let q = in.pos.xy - up.rect.xy;
    let vp = floor(q / up.rect.z);
    if (vp.x < 0.0 || vp.y < 0.0 || vp.x >= up.vsize.x || vp.y >= up.vsize.y) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0); // 黑边（letterbox）
    }
    let uv = (vp + 0.5) / up.vsize.xy;
    let c = textureSample(src_tex, src_samp, uv);
    return vec4<f32>(c.rgb, 1.0);
}

// 1:1 呈现（窗口模式：把 1280x720 的 output_tex 拷到 surface，目标格式任意）
@fragment
fn fs_present(in: FOut) -> @location(0) vec4<f32> {
    let uv = in.pos.xy / up.vsize.xy;
    let c = textureSample(src_tex, src_samp, uv);
    return vec4<f32>(c.rgb, 1.0);
}

// ---------- 简易 2D 光照（昼夜环境色 + 点光，无阴影） ----------
struct Light {
    pos: vec2<f32>,     // 世界像素
    radius: f32,
    intensity: f32,
    color: vec4<f32>,
};

struct LightingParams {
    ambient: vec4<f32>,     // rgb 环境乘色
    vsize: vec4<f32>,       // 宽, 高, _, _
    count: vec4<f32>,       // x = 点光数
    lights: array<Light, 128>,
};

@group(0) @binding(0) var<uniform> lp: LightingParams;
@group(0) @binding(1) var scene_src: texture_2d<f32>;
@group(0) @binding(2) var scene_samp: sampler;

@fragment
fn fs_lighting(in: FOut) -> @location(0) vec4<f32> {
    let uv = in.pos.xy / lp.vsize.xy;
    let base = textureSample(scene_src, scene_samp, uv);
    let p = uv * lp.vsize.xy;
    var light = lp.ambient.rgb;
    let n = u32(lp.count.x);
    for (var i = 0u; i < n; i = i + 1u) {
        let l = lp.lights[i];
        let d = distance(p, l.pos);
        let s = clamp(1.0 - d / max(l.radius, 0.001), 0.0, 1.0);
        light += l.color.rgb * (s * s * l.intensity);
    }
    return vec4<f32>(base.rgb * light, 1.0);
}
