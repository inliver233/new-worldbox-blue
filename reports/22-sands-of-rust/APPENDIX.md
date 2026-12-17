# 22-sands-of-rust 附录（APPENDIX）

> 本附录与 `REPORT.md` 互补：汇总可机械复用的数据表、常量、伪代码/公式、调用链、证据锚点索引、术语与未验证项。所有锚点均已在仓库 `repos/22-sands-of-rust` 内逐条核对存在（行号即当前快照的实际行号）。标注 `[推断]`/`[归纳]` 之处为分析结论，非源码原文。

## A. 数据结构字段表

### A.1 `CellType`（`src/cell.rs:8-15`，`#[wasm_bindgen]` 枚举，`#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug, EnumIter)]`）

| 字段/变体 | 类型/判别式 | 值/语义 | 备注 |
|---|---|---|---|
| `Empty` | idx = 0 | R 编码 `0.166667`，颜色 `[0,0,0,1]` | 初始场填充（`lib.rs:147`） |
| `Water`（注释） | — | 颜色 `[103/255,133/255,193/255,1]`（`cell.rs:39`） | 被注释掉，仅残留（`cell.rs:12`） |
| `Sand` | idx = 1 | R 编码 `0.5`，颜色 `[168/255,134/255,42/255,1]` | 唯一会运动物质 |
| `Wall` | idx = 2 | R 编码 `0.833333`，颜色 `[148/255,148/255,148/255,1]` | 初始填充行/墙体 |

方法：`pack_rgba(&self) -> [f32;4]`（`cell.rs:29-32`，只用 R，G/B/A 为 0；每次调用两次 `Self::iter()`）；`color(self) -> [f32;4]`（私有，`cell.rs:34-42`）；`color_texture_bytes(ctx) -> Result<UploadedTexture, String>`（`cell.rs:44-48`，纹理 `[len,1]` RGBA FLOAT）；自由函数 `color_hex(cell) -> String`（`cell.rs:17-26`，`HexColor` 转字符串）。

### A.2 `Rules`（`src/rules.rs:7-11`）

| 字段 | 类型 | 语义 | 当前值 |
|---|---|---|---|
| `rules` | `Vec<([CellType; 4], [CellType; 4])>` | `(pattern, result)`；四元组顺序 `[上左 p0, 上右 p1, 下左 p2, 下右 p3]` | 18 条（9 手写 × 2 镜像） |
| `useful_size` | `u32` | `rules.len() as u32 * 2` | 36 |
| `next_po2` | `u32` | `(0..).map(|n| 2u32.pow(n)).find(|&n| n > useful_size)` | 64 |

方法：`with_symmetry(pat) -> Vec<...>`（`rules.rs:14-21`）；`new() -> Self`（`rules.rs:23-61`）；`num_rules() -> f32`（`rules.rs:63-65`）；`texture_len() -> f32`（`rules.rs:67-69`）；`to_textures(&self, ctx) -> Result<(UploadedTexture, UploadedTexture), String>`（`rules.rs:71-79`）；`#[cfg(test)] rules(&self, slice) -> [CellType;4]`（`rules.rs:81-84`）；自由函数 `texture(ctx, arr, useful_size, next_po2) -> Result<UploadedTexture, String>`（`rules.rs:87-118`）。

### A.3 `Field`（`src/field.rs:6-10`，CPU 参考，绝大部分方法 `#[cfg(test)]`）

| 字段 | 类型 | 语义 | 布局要点 |
|---|---|---|---|
| `width` | `usize` | 列数 | 与 GPU 纹理宽一致 |
| `height` | `usize` | 含额外填充行的总行数 | GPU 纹理高同值 |
| `values` | `Vec<CellType>` | 行主序 AoS 单元序列 | 长度 `width*(height-1)`（`field.rs:16`）；`bytes()` 前置 `width` 个 `Wall` 后 `width*height`（`field.rs:27-34`） |

方法（供参考）：`new(w,h,fill: impl Fn(usize)->CellType)`（`field.rs:13-25`）；`bytes() -> Vec<[f32;4]>`（`field.rs:27-34`）；`get_idx(row,col) -> usize`（`field.rs:65-67`，`row*width+col`）；`height()` 私有返回 `self.height-1`（`field.rs:69-71`）；`encodde_neighborhood(gid,row,col) -> [CellType;4]`（`field.rs:73-90`）；`slice(i1..i4)`（`field.rs:92-105`）；`get_idx_clamp(row:i32,col:i32)`（`field.rs:107-114`，钳到 `[0,height-2]×[0,width-1]`）；`togglerc`（`field.rs:116-124`，测试用翻转 Empty/Sand）；`step(time_step, &Rules)`（`field.rs:126-151`）。自由函数 `grid_idx(i,j,time_step) -> u8`（`field.rs:40-61`，两相位）、`get_xy(w,h,idx)`（`field.rs:184-189`）。

### A.4 `BrushStroke`（`src/lib.rs:77-83`，`#[wasm_bindgen]`）

| 字段 | 类型 | 语义 | 默认/运行时 |
|---|---|---|---|
| `x` | `f32` | 圆心 UV x | 0（`lib.rs:111-113`） |
| `y` | `f32` | 圆心 UV y（GL 自下而上） | 0 |
| `color` | `CellType` | 绘制类型 | `Sand`（`lib.rs:114`） |
| `radius` | `f32` | 半径（格，按宽归一化） | 0（`lib.rs:115`）；拖动 10、抬起 0（`index.js:46,50`） |

方法：`new(x,y,color,radius)`（`lib.rs:86-93`，未导出构造，仅 Rust 侧用）；`move_to`（`lib.rs:95-98`）；`change_color`（`lib.rs:100-102`）；`change_radius`（`lib.rs:104-106`）；`Default`（`lib.rs:109-118`）。

### A.5 `Render`（`src/lib.rs:120-136`，`#[wasm_bindgen]`，单实例）

| 字段 | 类型（glsmrs 别名） | 语义 | 创建/引用行 |
|---|---|---|---|
| `pipeline` | `gl::Pipeline` | shade 调度封装 | 172, 231-266 |
| `rules` | `Rules` | 规则真源 | 160 |
| `mesh` | `gl::Mesh` | 全屏四边形（2 属性 `vert_position`/`vert_uv`） | 69-75 |
| `brush` | `BrushStroke` | 交互状态 | 178 |
| `display_shader` | `gl::Program` | `dummy.vert`+`display.frag` | 42-49, 151 |
| `update_shader` | `gl::Program` | `dummy.vert`+`compute.frag` | 60-67, 153 |
| `copy_shader` | `gl::Program` | `dummy.vert`+`copy.frag` | 51-58, 152 |
| `display_fb` | `EmptyFramebuffer` | 视口 `canvas.width()×canvas.height()` | 155-156 |
| `state_fb` | `ColorFramebuffer` | 视口 `w×h`，挂 FLOAT RGBA 纹理 | 165 |
| `temp_fb` | `ColorFramebuffer` | 视口 `w×h`，初始内容由 `Field::bytes()` 上传 | 167-168 |
| `patterns_texture` | `UploadedTexture` | 规则图案 `[64,2]` | 161 |
| `rules_texture` | `UploadedTexture` | 规则结果 `[64,2]` | 161 |
| `color_texture` | `UploadedTexture` | 调色板 `[3,1]` | 170 |
| `dimensions` | `[f32; 2]` | `[w as f32, h as f32]`，供 `field_size` uniform | 188 |

导出方法：`new(canvas_name, w, h) -> Result<Render, JsValue>`（`lib.rs:140-190`）；`brush_move_to(x,y)`（`lib.rs:192-194`）；`brush_change_radius(radius)`（`lib.rs:196-198`）；`brush_change_color(color)`（`lib.rs:200-202`）；`brush_color() -> CellType`（`lib.rs:204-206`）；`frame(time_step, update) -> Result<(), String>`（`lib.rs:208-269`）。

### A.6 纹理/FBO 与 uniform 契约

| 资源/uniform | 尺寸或类型 | 行/列布局 | 说明 |
|---|---|---|---|
| patterns / rules 纹理 | `[next_po2, 2]` RGBA FLOAT | 行 y=0.25 存 `p0,p1`（x=2k,2k+1）；行 y=0.75 存 `p2,p3`；尾部 `next_po2-useful_size` 个零 texel | `rules.rs:87-118`；填充 `[0,0,0,0]` |
| state / temp 纹理 | `[w, h]` RGBA FLOAT，16 B/texel | 每 texel R 通道 = `pack_rgba`；G/B/A=0 | `lib.rs:163-168` |
| color_texture | `[3, 1]` RGBA FLOAT | 按 `CellType::iter()` 顺序 | `cell.rs:44-48` |
| update uniforms | 11 个：`num_rules, rules_texture_size, patterns, rules, position, color, radius, field, field_size, time_step, update` | — | `lib.rs:209-229`、`compute.frag:3-16` |
| copy uniforms | `field` | — | `lib.rs:238-243`、`copy.frag:3` |
| display uniforms | `field, color_texture` | — | `lib.rs:252-259`、`display.frag:3-4` |

## B. 常量参数表（穷举）

| 常量/参数 | 源码值 | 位置 | 说明 |
|---|---|---|---|
| 元胞类型数 | 3 | `cell.rs:10-15` | `Empty/Sand/Wall` |
| `pack_rgba` 公式 | `(idx+0.5)/len` | `cell.rs:30-31` | `len=Self::iter().len()` |
| 规则数（手写/生成） | 9 / 18 | `rules.rs:24-52,54` | `with_symmetry` ×2 |
| `useful_size` | `rules.len()*2` = 36 | `rules.rs:54` | 每条规则每行 2 texel |
| `next_po2` 条件 | 最小 2 的幂且 `> useful_size` | `rules.rs:55-58` | 36 → 64；若为 2 的幂会翻倍 |
| 规则纹理高 | 2 | `rules.rs:91` | `TextureSpec::pixel(ColorFormat(GL::RGBA), [next_po2, 2])` |
| 规则填充 texel | `[0.,0.,0.,0.]` | `rules.rs:88-90` | 非法编码 0 |
| `MAX_RULES_TEXTURE_SIZE` | 512. | `compute.frag:20-21` | 循环常量上界；步长 2 → 最多 256 槽 / 约 255 条规则 |
| 循环上界判断 | `i >= 2.*num_rules` 则 break | `compute.frag:194-197` | `i` 为 float，从 0 步进 2 |
| 规则采样偏移公式 | `(0.5/1.5 + i, 0.5/1.5) / (rules_texture_size, 2)` | `compute.frag:199-202` | 四角 texel 中心 |
| 时钟相位周期 | `mod(time_step, 4.)` | `compute.frag:74` | 4 种置换（`compute.frag:76-121`） |
| 规则镜像映射 | `[p1,p0,p3,p2] -> [r1,r0,r3,r2]` | `rules.rs:19` | Y 轴（左右）镜像 |
| 未匹配回退 | `nh * vectorId(gid)` | `compute.frag:225` | 矩阵列选择 |
| 画笔判定 | `sign(radius_adjusted^2 - dot(pt,pt))`，`pt = position - uv`，`radius_adjusted = radius / field_size.x` | `compute.frag:28-32` | 圆内为 1 |
| 画笔覆盖阈值 | `force_component != vec4(0)` | `compute.frag:39` | 非零则覆盖 4 邻域 |
| 顶点/UV/索引 | 4 顶点 `[-1,-1]..[1,1]`；UV `[0,0]..[1,1]`；索引 `[0,1,2,2,3,0]` | `lib.rs:29-31` | 全屏四边形 |
| 上下文类型 | `"webgl"` | `lib.rs:145` | WebGL 1.0 |
| 浮点格式 | `ColorFormat(GL::RGBA)` + `InternalFormat(GL::FLOAT)` | `lib.rs:163-165` | 空纹理 `upload(..., None)` |
| update 标志 | `update as i32 as f32` | `lib.rs:226` | JS 布尔转 float |
| 显示噪声 | `mix(0.7, 0.9, rand(frag_uv))` | `display.frag:15` | 静态逐像素亮度 |
| 哈希常量 | `vec2(12.9898, 78.233)`、`43758.5453` | `display.frag:9` | `fract(sin(dot)*...)` |
| `cellsPerInch` | 50 | `index.js:11` | CSS 英寸→格数 |
| `ppi` | `devicePixelRatio * 96` | `index.js:12` | 逻辑 PPI |
| `mWidth/mHeight` | `floor(brect.width/ppi*50)`、`floor(brect.height/ppi*50)` | `index.js:13-14` | 模拟网格尺寸 |
| `fps` | 120 | `index.js:15` | 限频阈值 `1000/fps≈8.33ms` |
| 拖动画笔半径 | 10 | `index.js:46` | 抬起置 0（`index.js:50`） |
| 累计时间判断 | `cum > 1000 / fps`，触发后 `cum = 0` | `index.js:144-146` | 余量丢弃 |
| 录屏 | `canvas.captureStream(25)`，`video/webm;codecs=vp8` | `index.js:110-111` | 25 fps |
| 画布布局 | `width:100vw; height:90vh` | `index.html:20-24` | 控件占底部 |
| webpack 输出 | `path.resolve(__dirname, "../docs")`，`bootstrap.js` | `webpack.config.js:7-8` | 部署到 docs |
| dev server | `0.0.0.0:8888`，`disableHostCheck: true` | `webpack.config.js:14-18` | 开发调试 |
| wasm 依赖 | `wasm-bindgen 0.2.79`、`js-sys/web-sys 0.3.56`、`strum 0.24.0`、`hex_color 1.0`、`console_error_panic_hook *`、`glsmrs { path = "../glsmrs" }` | `Cargo.toml:11-17` | 外部 `glsmrs` 未入库 |
| release | `lto = true`，`opt-level = 's'` | `Cargo.toml:37-39` | 体积优先 |
| crate 类型 | `cdylib`、`rlib` | `Cargo.toml:8` | 支持 wasm 与测试 |
| Makefile 目标 | `wasm`、`build`、`serve`、`test`、`package` | `Makefile:1-15` | `package` 重建 `docs/` |
| 忽略项 | `/target`、`Cargo.lock`、`www/node_modules`、`www/package-lock.json` | `.gitignore:1-4` | 无锁文件 |

## C. 算法伪代码与公式

### C.1 帧循环（JS + Rust 层）

```
// www/index.js:139-153
lastCall = 0; cum = 0; timeStep = 0; update = true
on rAF(timestamp):
    delta = timestamp - lastCall; lastCall = timestamp
    cum += delta
    if cum > 1000 / 120:
        r.frame(timeStep, update)        // wasm-bindgen → src/lib.rs:208
        cum = 0                           // 注意：余量丢弃
        timeStep += 1                     // 无限递增，以 f32 传 GPU
```

```
// src/lib.rs:208-269  Render::frame(time_step, update)
uniforms_update = {
  num_rules, rules_texture_size,
  patterns, rules,
  position=(brush.x, brush.y), color=brush.color.pack_rgba(), radius=brush.radius,
  field=temp_fb.color_slot(), field_size=dimensions,
  time_step, update=(update as f32)
}
pipeline.shade(update_shader, uniforms_update, mesh, target=state_fb)
pipeline.shade(copy_shader,   {field=state_fb}, mesh, target=temp_fb)
pipeline.shade(display_shader,{field=state_fb, color_texture}, mesh, target=display_fb)
```

### C.2 BCA 更新（每片元）

```
// shaders/compute.frag:46-122, 124-175, 189-226, 228-242
function gridIndex(uv):
    p = vec2(uv.x, 1.0 - uv.y) * field_size
    x = floor(mod(p.x, 2)); y = floor(mod(p.y, 2))
    if x==0 and y==0: return 1            // 焦点左上
    elif y==0:        return 2            // 焦点右上
    elif x==0:        return 3            // 焦点左下
    else:             return 4            // 焦点右下

function timedGridIndex(uv, t):
    idx = gridIndex(uv); phase = int(mod(t, 4))
    phase 0: return idx
    phase 1: return {1->4, 2->3, 3->2, 4->1}[idx]
    phase 2: return {1->3, 2->4, 3->1, 4->2}[idx]
    phase 3: return {1->2, 2->1, 3->4, 4->3}[idx]

function neighborhood(uv, gid):
    offsets:  gid=1: c1(0,0)  c2(-1,0)  c3(0,-1)  c4(-1,-1)
              gid=2: c1(1,0)  c2(0,0)   c3(1,-1)  c4(0,-1)
              gid=3: c1(0,1)  c2(-1,1)  c3(0,0)   c4(-1,0)
              gid=4: c1(1,1)  c2(0,1)   c3(1,0)   c4(0,0)
    return mat4(texture(uv, off1), texture(uv, off2), texture(uv, off3), texture(uv, off4))

function main():
    gid = timedGridIndex(frag_uv, time_step)
    nh  = neighborhood(frag_uv, gid)
    if update != 0: out = gravityBlackMagic(nh, gid)
    else:           out = nh * vectorId(gid)     // 取第 gid 列 = 自身
    gl_FragColor = out

function gravityBlackMagic(nh, gid):
    for i = 0.0; i < 512.0; i += 2.0:            // 常量上界（GLSL ES 1.00）
        if i >= 2.0 * num_rules: break
        pattern = mat4(tex(patterns, (0.5+i,0.5)), tex(patterns,(1.5+i,0.5)),
                       tex(patterns, (0.5+i,1.5)), tex(patterns,(1.5+i,1.5)))
        if pattern == nh:
            return tex(rules, same_offset_as_gid_corner)
    return nh * vectorId(gid)                    // 未匹配恒等
```

### C.3 邻域采样公式与 texel 中心推导

```
// compute.frag:23-25
textureOffset(uv, off) = texture2D(field, (uv * field_size + off) / field_size)

// 若片元对应格 (x, y)，片元中心 uv = ((x+0.5)/W, (y+0.5)/H)
// 则 uv * field_size = (x+0.5, y+0.5)  —— 正好是 texel 中心
// 加整数 off = (dx, dy) 后：
//   ((x+0.5+dx)/W, (y+0.5+dy)/H) = 格 (x+dx, y+dy) 的 texel 中心
// 前提：渲染视口尺寸 == 纹理尺寸 (W,H)，且过滤为 NEAREST [推断 glsmrs 设置]
```

边界处理（CPU 参考，`field.rs:107-114`）：

```
clamp_idx(row, col) = (clamp(row, 0, height-2) * width + clamp(col, 0, width-1))
// GPU 端无显式 clamp；依赖纹理 wrap 模式（推断 CLAMP_TO_EDGE）
```

画笔公式（`compute.frag:27-35, 37-44`）：

```
brush(uv)  = clamp(sign((radius / W)^2 - dot(position - uv, position - uv)), 0, 1) * color
sample(uv, off) = (brush(uv) != 0) ? brush(uv) : textureOffset(uv, off)
```

### C.4 规则编码/纹理尺寸公式

```
// rules.rs:14-21, 54-58, 87-118
mirror(p, r) = ([p1,p0,p3,p2], [r1,r0,r3,r2])
R = 2 * handwrittten_rules            // 当前 9 * 2 = 18
useful_size = 2 * R                   // 当前 36 texel / 行
next_po2 = min { 2^k : 2^k > useful_size }   // 当前 64（严格大于）
patterns_texel(k, row) [x=2k..2k+1] = rows [p0,p1] 或 [p2,p3]
rules_texel(k, row)    同坐标           = rows [r0,r1] 或 [r2,r3]
padding = next_po2 - useful_size 个 [0,0,0,0]
```

### C.5 复杂度与访存估算公式

```
每帧 update 采样数 ≈ W*H * (4 + 4*k + 1)       // k = 命中规则序号（1..R），未匹配 k=R
每帧 copy 采样数   = W*H
每帧 状态纹理流量   ≈ 16 B * [ W*H*(5+4k) + 2*W*H ]   // RGBA FLOAT = 4*4 B
双缓冲显存         = 32 * W * H 字节 (+ 规则/调色板常数)
规则数上限         ≈ floor(512/2) - 1 = 255（next_po2 ≤ 512）
```

## D. 端到端调用链（展开核对版）

1. `www/bootstrap.js:1` → `import("./index.js")`。
2. `www/index.js:4-17`：`canvas.width = brect.width`、`height = brect.height`；`mWidth=floor(brect.width/(dpr*96)*50)`、`mHeight=floor(brect.height/(dpr*96)*50)`；`r = sor.Render.new("sands-of-rust-canvas", mWidth, mHeight)`。
3. `src/lib.rs:140-190`：
   - 143-145 `get_canvas`、`Ctx::new(get_ctx_from_canvas(&canvas, "webgl"))`；
   - 147 `Field::new(w,h,|_| Empty)` → `field.rs:13-34`（`values` 长 `w*(h-1)`，`bytes()` 前置 `w` 个 `Wall`）；
   - 149-153 编译 `display_shader`/`copy_shader`/`update_shader`；
   - 155-158 `display_fb`（画布像素视口）、`vp=Viewport(w,h)`；
   - 160-161 `Rules::new()`（`rules.rs:23-61`）→ `to_textures()`（`rules.rs:71-79`）→ `texture()`（`rules.rs:87-118`）；
   - 163-168 `state_texture = texture_spec.upload(InternalFormat(FLOAT), None)`、`state_fb`；`temp_fb` = `upload_rgba(&empty_bytes.bytes())` + FBO；
   - 170 `CellType::color_texture_bytes`；
   - 172 `Pipeline::new`；174-189 组装 `Render`。
4. `www/index.js:52-80` 生成调色板按钮；`index.js:153` 启动 rAF。
5. 用户指针事件：`index.js:36-48` → `r.brush_change_radius(10)`（`lib.rs:196-198`）、`r.brush_move_to(left, top)`（`lib.rs:192-194`）→ `BrushStroke::move_to`（`lib.rs:95-98`）修改 `brush.x/y`。
6. `index.js:139-151` 触发 `r.frame(timeStep, update)` → `lib.rs:208-269`：
   - `lib.rs:209-229` 组装 11 个 update uniform；
   - `lib.rs:231-236` update pass：`compute.frag:228-242` → `timedGridIndex` → `neighborhood` → `texture()`/`brush()` → `gravityBlackMagic`/`identity` → 写 `state_fb`；
   - `lib.rs:238-250` copy pass：`copy.frag:7-9` 写 `temp_fb`；
   - `lib.rs:252-266` display pass：`display.frag:19-24` → `cell_color`（`display.frag:12-17`）→ `display_fb`。
7. 松开：`index.js:50` `pan.end = () => r.brush_change_radius(0)`。
8. 暂停：`index.js:90-98` 切换 `update` → `lib.rs:226` → `compute.frag:236-240` 走恒等分支（仍应用画笔）。
9. 记录：`index.js:105-136` `canvas.captureStream(25)` + `MediaRecorder` 下载 `webm`（仅录画布，不涉及模拟状态）。

## E. 证据锚点索引（逐条核对）

| # | 锚点 | 内容（真实符号/事实） |
|---|---|---|
| 1 | `README.md:3` | 自述用 render-to-texture 在 GPU 计算落沙、借鉴 Falling Turnip 并适配 WebGL 1.0 |
| 2 | `README.md:15` | 2×2 邻域 BCA 规则说明 |
| 3 | `README.md:21` | 规则存两张纹理、结果存同偏移、纹理尺寸取 2 的幂并填充 |
| 4 | `README.md:27-32` | 步进网格四步邻域查询（`t mod 4 == 0..3`） |
| 5 | `README.md:41` | “per pixel 有额外工作……还有优化空间” |
| 6 | `README.md:47` | 限制：规则纹理随物质种类增长；建议层次化匹配 |
| 7 | `README.md:70` | 依赖未发布 `glsmrs` 改动，需改 `Cargo.toml` 路径 |
| 8 | `text:10-22` | 自述 JS 100×100、WASM 300×300、Noita 分段并行难在 WASM 实现、发现 Falling Turnip |
| 9 | `text:30-43` | 片元着色器=对纹理的 map；调试只能染色；Rust 参考实现；可扩到 2K/4K（自述） |
| 10 | `text:47-50` | 未完成计划：规则宏、更多物质、刚体 |
| 11 | `Cargo.toml:8` | `crate-type = ["cdylib", "rlib"]` |
| 12 | `Cargo.toml:17` | `glsmrs = { path = "../glsmrs" }`（未入库依赖） |
| 13 | `Cargo.toml:37-39` | `[profile.release] lto = true; opt-level = 's'` |
| 14 | `Makefile:1-15` | `wasm-pack build`、`npm i .`、`npm run start`、`cargo test`、`package` 重建 `docs` |
| 15 | `src/cell.rs:10-15` | `CellType { Empty, /*Water*/, Sand, Wall }` 枚举与派生 |
| 16 | `src/cell.rs:29-32` | `pack_rgba` = `(idx+0.5)/len`，其余通道 0 |
| 17 | `src/cell.rs:44-48` | `color_texture_bytes` 生成 `[len,1]` RGBA FLOAT 调色板 |
| 18 | `src/cell.rs:17-26` | `color_hex` 输出十六进制给 JS |
| 19 | `src/rules.rs:14-21` | `with_symmetry` 生成 Y 轴镜像规则 |
| 20 | `src/rules.rs:24-52` | 9 条手写沙/墙规则数组 |
| 21 | `src/rules.rs:54-58` | `useful_size = rules.len()*2`、`next_po2` 严格大于的最小 2 的幂 |
| 22 | `src/rules.rs:87-118` | 规则/图案双纹理 `[next_po2,2]` 打包与 `[0,0,0,0]` 填充 |
| 23 | `src/field.rs:13-25` | `Field::new` 仅分配 `width*(height-1)` 个值 |
| 24 | `src/field.rs:27-34` | `bytes()` 前置 `width` 个 `Wall` 并 `chain` 打包 |
| 25 | `src/field.rs:40-61` | `grid_idx` 两相位（`time_step % 2`，交换 1↔4、2↔3） |
| 26 | `src/field.rs:73-90` | `encodde_neighborhood` 按 gid 取 2×2 块 |
| 27 | `src/field.rs:107-114` | `get_idx_clamp` 边界钳制 |
| 28 | `src/field.rs:126-151` | `Field::step` 双缓冲同步更新 + 调试 `println!`（144-146） |
| 29 | `src/field.rs:191-278` | 5 个单测（`test_grid_idx` 等） |
| 30 | `src/lib.rs:28-34` | `make_quad` 顶点/UV/索引 |
| 31 | `src/lib.rs:42-67` | 三个着色器 program 的 `Program::new` 与 `include_str!` |
| 32 | `src/lib.rs:145` | `get_ctx_from_canvas(&canvas, "webgl")` WebGL 1.0 上下文 |
| 33 | `src/lib.rs:155-168` | `display_fb`、`vp`、`state_fb`/`temp_fb` 创建与 FLOAT 纹理 |
| 34 | `src/lib.rs:160-161` | `Rules::new()` + `to_textures()` |
| 35 | `src/lib.rs:208-229` | `Render::frame` 组装 11 个 update uniform 的 `HashMap` |
| 36 | `src/lib.rs:226` | `update as i32 as f32` |
| 37 | `src/lib.rs:231-266` | 三 pass 调用（update / copy / display） |
| 38 | `shaders/compute.frag:20-21` | `MAX_RULES_TEXTURE_SIZE = 512.` 与 todo 注释 |
| 39 | `shaders/compute.frag:23-25` | `textureOffset` 公式 |
| 40 | `shaders/compute.frag:27-44` | `brush()` 与 `texture()` 画笔覆盖 |
| 41 | `shaders/compute.frag:46-69` | `gridIndex` 坐标翻转与奇偶 → gid |
| 42 | `shaders/compute.frag:72-122` | `timedGridIndex` 四相位置换与 “Cellular Gravity Tromp, Gruau” 注释（71） |
| 43 | `shaders/compute.frag:124-175` | `neighborhood` 四种 gid 偏移与 4 次采样 |
| 44 | `shaders/compute.frag:177-187` | `vectorId` 单位基向量 |
| 45 | `shaders/compute.frag:189-226` | `gravityBlackMagic` 线性扫描、`pattern == nh`、列选择、恒等回退 |
| 46 | `shaders/compute.frag:228-242` | `main`：update/暂停分支 |
| 47 | `shaders/copy.frag:7-9` | 全场复制 |
| 48 | `shaders/display.frag:8-10` | `rand` 哈希 |
| 49 | `shaders/display.frag:12-24` | `cell_color` 查表 + 0.7–0.9 噪声 + main |
| 50 | `shaders/dummy.vert:3-10` | 全屏四边形顶点着色器 |
| 51 | `www/index.js:11-17` | 50 格/英寸、`ppi=dpr*96`、`fps=120`、`Render.new` |
| 52 | `www/index.js:34-50` | ZingTouch Pan → UV 坐标 → `brush_change_radius(10)`/`brush_move_to`、`pan.end` 归零 |
| 53 | `www/index.js:52-80` | 枚举生成调色板按钮并 `brush_change_color` |
| 54 | `www/index.js:90-98` | 播放/暂停切换 `update`（含 `play_pause.getElementById` 疑似 bug） |
| 55 | `www/index.js:100-137` | `captureStream(25)` + `MediaRecorder` 录屏 |
| 56 | `www/index.js:139-153` | rAF 限频主循环、`cum=0`、`timeStep+=1` |
| 57 | `www/index.html:20-24` | 画布 `100vw × 90vh` |
| 58 | `www/index.html:44-54` | 画布、record/play-pause 控件、`bootstrap.js` |
| 59 | `www/webpack.config.js:5-18` | 输出 `../docs`、devServer 8888、`disableHostCheck` |
| 60 | `www/package.json:9-19` | `file:../pkg` 依赖、`zingtouch`、webpack 4 |
| 61 | `docs/index.html:46-51` | 旧版 `play`/`pause` 控件（与 `www/index.html` 不一致） |
| 62 | `.gitignore:1-4` | 忽略 `Cargo.lock` 等 |
| 63 | `README.md:5` | 自述 GPU 并行使大场地成为可能（营销/主张，需与代码区分） |

## F. 术语速查

| 术语 | 含义（结合本项目） |
|---|---|
| 落沙模拟 / falling sands | 以沙粒下落、堆积、滑动为核心的二维元胞沙盒（Sandspiel/Noita 同类） |
| CA / 元胞自动机 | 网格上按局部邻域规则同步更新的离散动力系统；本项目为 `CellType` 重写纹理 |
| BCA / 块元胞自动机 | 以固定大小块（此处 2×2）为单位应用“图案→结果”变换的 CA，块内变换整体生效，天然可并行 |
| stepping grid / 步进网格 | 每步轮换块锚点奇偶类（4 相位）的调度方式，避免颗粒锁死在块边界并支持对角流动 |
| gid（1..4） | 一个格子在当前相位下作为 2×2 块哪个角的编号：1 左上、2 右上、3 左下、4 右下 |
| patterns / rules 纹理 | 分别存放 2×2 图案与对应结果的两张 `[next_po2,2]` 浮点纹理，同偏移存结果 |
| texel | 纹理像素单元；本项目 1 texel = 1 个模拟格子 |
| FBO / ColorFramebuffer | 离屏渲染目标；`state_fb`（最新状态）与 `temp_fb`（上一状态）构成乒乓 |
| 乒乓（ping-pong） | 一块读旧写新、另一块读新写旧，交替使用以避免读写同一纹理 |
| `pack_rgba` | `(idx+0.5)/len` 浮点编码；既是类型编码也是调色板 texel 中心坐标 |
| `next_po2` | 严格大于 `useful_size` 的最小 2 的幂，规则纹理宽度 |
| `vectorId(gid)` | 单位基向量，`mat4 * vectorId(gid)` 取矩阵第 gid 列（未匹配时取回自身） |
| uniform | 着色器每帧常量输入；本项目 11 个 update uniform 由 Rust `HashMap` 传入 |
| `field_size` | `[w,h]`，用于 UV↔格坐标换算 |
| readPixels / 回读 | 从 GPU 纹理读回 CPU；本项目完全未使用（导致无存档/无实体耦合） |
| glsmrs | 作者自写的 Rust/WebGL 封装 crate，经路径依赖引入但未随仓库发布 |
| wasm-bindgen | Rust↔JS 绑定生成器；导出 `Render`/`BrushStroke`/`CellType`/`color_hex` |
| `strum::EnumIter` | 为枚举生成迭代器，保证编码、调色板、规则顺序一致 |

## G. 未验证项与未读部分

1. **`glsmrs` 外部 crate 未读**：`Cargo.toml:17` 指向 `../glsmrs`，按任务边界不能越界读取，故以下行为未能核实：`Ctx::new` 是否启用 `OES_texture_float`/`WEBGL_color_buffer_float` 等扩展；纹理 wrap（是否 `CLAMP_TO_EDGE`）与过滤（`NEAREST`/`LINEAR`）默认值；`upload_rgba` 是否翻转行序（影响初始 `Wall` 行在画面上还是下）；`Pipeline::shade` 的具体调用（是否每 pass 重新绑定程序/属性、是否清屏、是否设置 viewport）；`Program::new` 编译失败时错误形态。
2. **未构建/未运行**：按纪律没有执行 `cargo build`、`wasm-pack`、`npm`、浏览器运行；所有性能/带宽/显存数字均为基于代码的算术估算（已标 `[推断]`/`[归纳]`），不是实测。
3. **GPU 调试染色路径**：`compute.frag:234-241` 留有注释掉的 `for` 循环调试代码（`// for (int i = 0; i < 10; ...)` 与 `gl_FragColor = nh * vectorId(gid)`），仅静态阅读，未验证其原意。
4. **`play_pause.getElementById` 与 `record.getElementById`**：静态判断标准 DOM `Element` 无 `getElementById` 方法（`index.js:92,107`），但未在浏览器实测，标记为 `[推断]`。
5. **坐标系/相位一致性**：CPU `field.rs` 两相位与 GPU 四相位、`compute.frag:140,146` 偏移注释与 CPU 方向不一致；因规则 Y 轴对称无法仅凭静态阅读判定实际画面左右/上下翻转情况，需运行验证（属于已知未验证项）。
6. **`docs/` 生成物**：未反编译 wasm/bundle，只确认 `docs/index.html` UI 与 `www/index.html` 不一致，滞后程度未完全量化。
7. **README 中的性能主张**（“2K/4K”、“iPhone 6 可运行”、规则纹理“指数增长”）均为作者自述，未实测；本报告已将可核对的代码事实与主张分开。
8. **图片/SVG 内容**：`docs/preview.png`、`docs/preview.gif`、`docs/rules-illustration.svg`、`docs/stepping-grid.svg` 未逐元素解析，仅核对存在与大致主题，不承载代码结论。

## H. 规则全表（18 条，含镜像）与逐条语义

源码 `src/rules.rs:24-52` 手工写了 9 条规则，`with_symmetry`（`src/rules.rs:14-21`）为每条追加左右镜像 `[p0,p1,p2,p3] → [p1,p0,p3,p2]` 与 `[r0,r1,r2,r3] → [r1,r0,r3,r2]`。下表按“上左 p0 / 上右 p1 / 下左 p2 / 下右 p3”的布局逐条转述（`S`=Sand，`W`=Wall，`_`=Empty）：

| 序号 | 图案（p0 p1 / p2 p3） | 结果（r0 r1 / r2 r3） | 语义解释 | 锚点 |
|---|---|---|---|---|
| 1 | `S _ / _ _` | `_ _ / S _` | 孤立沙下方为空，垂直下落一格 | `rules.rs:27` |
| 1′ | `_ S / _ _` | `_ _ / _ S` | 规则 1 的镜像：右上沙垂直下落 | `rules.rs:15-20` |
| 2 | `S S / S _` | `S _ / S S` | 右下为空，右上沙斜滑到右下（沙堆休止角） | `rules.rs:30` |
| 2′ | `S S / _ S` | `_ S / S S` | 规则 2 的镜像：左下为空则左上沙斜滑左下 | — |
| 3 | `S S / _ _` | `_ _ / S S` | 顶行两沙、底行皆空，整排下落一格 | `rules.rs:33` |
| 3′ | 同 3（图案自身水平对称） | 同 3 | 镜像后与自身相同（规则表中仍存两份） | — |
| 4 | `S _ / _ S` | `_ _ / S S` | 对角沙，左上沙落到左下，右下不动 | `rules.rs:36` |
| 4′ | `_ S / S _` | `_ _ / S S` | 规则 4 的镜像 | — |
| 5 | `S _ / S _` | `_ _ / S S` | 左列两沙竖排，整体向右摊平（流动性） | `rules.rs:39` |
| 5′ | `_ S / _ S` | `_ _ / S S` | 规则 5 的镜像：向右摊平变成向左摊平 | — |
| 6 | `S W / _ _` | `_ W / S _` | 右侧是墙，沙仍可落向下方空位 | `rules.rs:42` |
| 6′ | `W S / _ _` | `W _ / _ S` | 规则 6 的镜像 | — |
| 7 | `S W / _ W` | `_ W / S W` | 墙夹缝（右列上下皆墙），沙在左列下落 | `rules.rs:45` |
| 7′ | `W S / W _` | `W _ / W S` | 规则 7 的镜像 | — |
| 8 | `S _ / _ W` | `_ _ / S W` | 右下是墙，沙垂直落到墙左侧 | `rules.rs:48` |
| 8′ | `_ S / W _` | `_ _ / W S` | 规则 8 的镜像 | — |
| 9 | `S _ / W _` | `_ _ / W S` | 左下是墙，沙被挤向右下滑动 | `rules.rs:51` |
| 9′ | `_ S / _ W` | `_ _ / S W` | 规则 9 的镜像 | — |

几点读表须知（均为 `[归纳]`）：

- 规则 3 与 3′ 完全相同，`with_symmetry` 不做去重，因此 18 条中实际只有 17 条互异；`Rules::rules` 线性查找取第一个匹配，结果一致，无功能影响，只是多占 2 个 texel 与一次循环迭代。
- 9 条规则没有出现“Wall 移动”或“Sand 变 Empty 以外物质”，因此物质守恒只可能因规则撰写失误而破坏，当前 18 条都保持 `Sand`/`Wall` 数量不变（四沙块 `[S,S,S,S]` 无匹配 → 保持，见 `field.rs:204-210` 的 `test_rules_invariant`）。
- 规则表中没有“沙与空交换但左右两列同时变”的规则导致凭空消失；每条结果的非空单元数均等于图案中的非空单元数（按上表顺序逐条核对为 1,1,3,3,2,2,2,2,2,2,2,2,3,3,2,2,2,2，图案与结果一一相同）。
- 规则 6–9 说明作者试图让沙在墙边“绕行/贴墙下落”，但块规则只能表达 2×2 局部结果，复杂堆叠行为需要多条组合规则；这也解释了为什么只有沙与墙时预览很有限（`text:49` 自述“只有 2 种物质，一两分钟后就不那么有趣”）。
- 新增规则必须保证整块一致与守恒，否则块内 4 格读取同一结果矩阵时会集体凭空增减；建议在 CPU 侧加一条“规则守恒/镜像配对”单元测试（当前只有 `test_rules_invariant` 测一个特例，`field.rs:203-210`）。

## I. CPU 参考实现与规则生成的补充伪代码

### I.1 `Rules::new` 与 `with_symmetry` 等价伪代码

```
function with_symmetry(pat_list):
    out = []
    for (p, r) in pat_list:                 // p = [p0,p1,p2,p3]
        out.append((p, r))
        out.append(([p1,p0,p3,p2], [r1,r0,r3,r2]))   // 左右镜像
    return out

function rules_new():
    rules = with_symmetry(9 条手写规则)
    useful_size = len(rules) * 2            // 36
    next_po2 = 1
    while next_po2 <= useful_size:          // 严格大于
        next_po2 *= 2                       // 64
    return Rules { rules, useful_size, next_po2 }
```

### I.2 `Field::step`（CPU 参考，`field.rs:126-151`）等价伪代码

```
function step(field, time_step, rules):
    new_values = copy(field.values)         // 旧值整份复制，读旧写新
    for row in 0..field.height-1:
        for col in 0..field.width:
            gid = grid_idx(row, col, time_step)          // 仅两相位：t%2
            nh  = encodde_neighborhood(gid, row, col)    // 越界用 clamp
            shifted = rules.rules(nh)                    // 线性查找，未匹配返回 nh
            if shifted != nh: println(debug)             // 残留调试输出
            new_values[row*width+col] = shifted[gid-1]
    field.values = new_values
```

注意：`grid_idx`（`field.rs:40-61`）只处理 `time_step % 2`，而着色器 `timedGridIndex` 处理 `mod 4`；两者的 `encodde_neighborhood` 方向约定与 `resources` 偏移也不完全一致（见 REPORT §3.5）。因此该 CPU 参考只能验证“规则表与邻域形状”的粗略语义，不能作为 GPU 输出的逐位黄金答案。

### I.3 `field::bytes` 与初始场上传

```
function Field.new(w, h, fill):
    values = [Fill(idx) for idx in 0 .. w*(h-1))]   // 少一行
    return { width: w, height: h, values }

function Field.bytes():
    padding = [Wall.pack() for _ in 0 .. w]          // 前置一整行 Wall
    body    = [v.pack() for v in values]
    return padding + body                            // 总长 w*h
```

随后 `Render::new` 用 `texture_spec.upload_rgba(&ctx, &empty_bytes.bytes())` 上传为 `temp_fb` 的初始内容（`lib.rs:167`）。若 `glsmrs` 按 GL 惯例把数组第一行放到纹理 v=0（多数实现如此），则这一行 `Wall` 在显示上位于画布底边；若 `glsmrs` 做了行翻转，则在顶边。仓库内无法确认（见 G）。

## J. 自研接入路线图（把本项目转化为 WorldBox-like 组件）

以下为 `[归纳]`/`[建议]`，不是仓库既有代码。

**阶段 0：借思想不借代码（1–2 周量级）**
- 读 `shaders/compute.frag:46-122`（步进网格）与 `src/rules.rs:14-61`（规则表+镜像），在 CPU 上用任意语言实现一个 2×2 BCA 落沙 demo，验证“块内 4 格取同一结果列”的自洽性（可直接用本报告 §3.7 的单格推演作为测试用例）。
- 同时实现“传统顺序 CA”版本，用同一批场景（沙堆、漏沙、沙绕墙）对比两者视觉差异，明确 BCA 不能表达的顺序规则（如沙压水、燃烧顺序）有哪些。

**阶段 1：搭 CPU 权威世界层**
- 世界瓦片用 `u16` 类型 ID + `u32` 属性位（温度/湿度/寿命）存储，按区块（如 32×32）分块、脏标记增量更新；元素表、颜色、UI 元数据放在数据文件（JSON/RON）中做单一真源，构建期生成常量（对应精华 4/9）。
- 世界生成（噪声/海拔/生物群系）、实体（生物/建筑/物品）、国家/历史等宏观系统全部落在这一层，保证可存档、可回放、可查询（本项目在 §4、§5、§9 均为空白）。

**阶段 2：按需叠加 GPU 视觉物理层**
- 仅对“像素级、局部、规则简单”的物质（沙/水/岩浆/烟）开启 GPU 层；直接选 WebGL2（`texelFetch`、整数纹理、动态循环）或 WebGPU（compute shader、storage buffer）。
- 数据结构：`type_id: u32`（或 `u16` 打包）、状态纹理乒乓两张（但用可交换 FBO，不写 copy pass）；规则表按主物质分桶或哈希索引，避免 O(R) 全表扫描；用 `(idx+0.5)/n` 或 texel 中心对齐保证采样精确，但匹配用整数 ID 而非浮点相等。
- 输入通道：保留“uniform 注入”的笔刷/天气/风向；正式游戏需在 CPU 层记录操作历史（轨迹、撤销、权限），GPU 层只是从属。

**阶段 3：存档、确定性与宏观耦合**
- 存档只保存 CPU 权威层（瓦片、实体、事件、随机种子、tick 计数）；GPU 层可由 CPU 状态重建（需要提供 `readPixels` 回读或从 CPU 上传纹理的路径，本项目两者都没有，是最大缺口）。
- 确定性：随机数由种子+坐标+历史哈希派生，不依赖 GPU 浮点；GPU 层若只做视觉可接受非确定，不得反哺权威状态。
- 周期对账：CPU 权威层的“可通行/可破坏”属性如被 GPU 物理改变，必须通过回读或事件上报写回，避免双份真相。

**何时该放弃 GPU 层**：若目标是纯 2D 网格策略/上帝模拟（如 WorldBox 本体），格子数通常几十万以内、规则复杂且高度依赖顺序与实体耦合、必须离线存档与可复现——此时 CPU 分块 CA + 脏块调度往往更简单、更可控；只有当需要“屏幕级像素物理”（Noita 式每像素破坏、流体、火焰蔓延）时，GPU 层才值得引入。这一判断与本项目作者自述的性能动机（`text:10-22`）和限制（`README.md:47`）一致。

## K. 合规、依赖与可复现性提示

1. **许可证缺失**：仓库根目录没有 `LICENSE` 文件，也没有在 `README.md`、`Cargo.toml`（`Cargo.toml:4` 仅有作者名与邮箱）中声明许可条款。对自研项目的含义：可以阅读源码学习算法思想（BCA 步进网格本身源自公开的 Falling Turnip / Tromp–Gruau 思路，见 `README.md:3,17` 与 `shaders/compute.frag:71`），但不能直接拷贝代码或二进制产物；若确需复用，应先联系作者确认许可。本报告刻意只提炼机制、伪代码与设计判断，不复制大段源码。
2. **外部依赖不可得**：`Cargo.toml:17` 的 `glsmrs = { path = "../glsmrs" }` 指向作者本地目录，`README.md:70` 自述依赖其未发布改动；同时 `.gitignore:2` 忽略了 `Cargo.lock`，`Cargo.toml:11` 还有通配版本 `console_error_panic_hook = "*"`。因此即便补上路径，依赖树也未必能复现 2022 年的构建结果；复刻时若要走通构建，需要自行补齐一个最小的 WebGL 封装或改用成熟 crate（如 `web-sys` 直接用 WebGL API），这本身也是把本项目“可读不可跑”转为可用的第一道工作。
3. **工具链年代**：`www/package.json` 使用 webpack 4 与 webpack-dev-server 3（`package.json:14-19`），`www/webpack.config.js:17` 还带有 `disableHostCheck: true`（新版 devServer 已移除该选项）；在现代 Node 环境下需更新工具链或改用 Vite 等，才能跑起 `make serve`（`Makefile:7-8`）。`Makefile:1-3` 的 `wasm` 目标依赖 `wasm-pack build`，而 `www/package.json:10` 的依赖写作 `"sands-of-rust": "file:../pkg"`，即 `wasm-pack` 默认输出的 `pkg/` 目录。
4. **可复现的核对方式**：本报告所有结论均可用“打开仓库对应 `路径:行号` 查看源码”复核；行号基于 commit `5a9fbbec71d1cb4f855ab7413b49dee588ed5bf8` 的文件快照。若日后仓库更新导致行号偏移，请以锚点中的符号名（如 `timedGridIndex`、`gravityBlackMagic`、`Field::step`、`with_symmetry`、`pack_rgba`、`Render::frame`）为准检索。

## L. 写后语义自检摘记（对应 write-notes-like-deepseek quality-gate）

- **Problem 独立性**：三篇 implemented 笔记与一篇 rejected 笔记的问题陈述均可脱离方案单独成立——核心问题是“顺序 CA 无法利用 GPU 并行 / 场状态与规则如何进入 GPU 纹理 / GPU 无理断点与打印 / 传统分段并行在 WASM 不可行”。
- **Alternatives 真实性**：笔记中的备选均来自源码或作者自述中确有依据的路线——CPU/WASM 顺序 CA（`text:10-16`）、Noita 式分段并行（`text:17-19`）、WebGL2/WebGPU（`README.md:3` 的“最大可移植性”目标与 `compute.frag:20-21` 的 WebGL1 限制）、GPU 染色调试（`text:39-40`）；每个备选先写其最强理由再说明为何未选/被否，未编造不存在的外部框架对比。
- **Consequences 完备性**：每篇都同时列出收益与代价，并给出重访信号（如规则数逼近 255、需要顺序物理、需要几十种物质时重访 BCA/WebGL1 路线）。性能相关表述未使用“提升 N 倍”之类缺少基线的相对量词，改为记录作者自述的场地量级（`text:10-16`）与本报告标注为估算的带宽数字。
- **缺口提示**：本项目无可运行环境，无法给出“跑什么命令得到什么输出”的验证证据；`APPENDIX.md §G` 已集中列出全部未验证项。后续若有条件运行，应优先验证：浮点扩展支持、纹理过滤与行翻转、CPU 两相位与 GPU 四相位的行为差异、`index.js:92,107` 的 DOM 调用是否抛错。
