# 22-sands-of-rust 深度调研报告：sands-of-rust（GPU 块元胞自动机落沙模拟）

> 说明：本报告所有关键结论均附 `相对路径:行号` 或符号锚点；凡属推断均标注 `[推断]`/`[归纳]`/`[自述]`。行号以仓库当前快照为准。

## 0. 元信息与仓库速览

- **项目 / 仓库 URL / 本地路径**：sands-of-rust；来源 https://github.com/wg-romank/sands-of-rust；本地 `repos/22-sands-of-rust`
- **commit**：`5a9fbbec71d1cb4f855ab7413b49dee588ed5bf8`，提交时间 `2022-04-20T10:34:29+09:00`，提交信息 `Update README.md`；`git rev-list --count HEAD` 为 1，说明当前历史被压缩为单提交快照，无法追溯演进过程。
- **规模**：非 `.git` 文件共 27 个；4.7 MB（其中 `docs/preview.gif` 1.27 MB、`docs/preview.png` 0.94 MB、`docs/a560b05bf8c214a22e8e.module.wasm` 92 KB 占绝大部分）。手写源码约 850 行：Rust `src/*.rs` 715 行（`cell.rs` 49、`rules.rs` 118、`field.rs` 278、`lib.rs` 270），GLSL `shaders/*` 285 行（`compute.frag` 242、`copy.frag` 9、`display.frag` 24、`dummy.vert` 10），前端 `www/*` 共 244 行（`index.js` 153、`index.html` 54、`webpack.config.js` 19、`bootstrap.js` 1）。`docs/` 下是 webpack 预构建产物（`bootstrap.js` 482 行、`0.bootstrap.js`、`1.bootstrap.js`、wasm、两张预览图、两张 SVG 示意图）。另有根目录无扩展名文件 `text`（4570 字节），是作者的写作草稿/设计自述。
- **许可证**：仓库根目录没有 `LICENSE` 文件（`ls -la` 仅见 `Cargo.toml`、`Makefile`、`README.md`、`.gitignore`、`src`、`shaders`、`www`、`docs`、`text`），即“无明确许可证”。对复用而言这是硬风险：代码可读可学习，但法律上不可直接拷贝。
- **维护状态**：**停滞/原型演示**。唯一一次可见提交在 2022-04；README 自述依赖作者另一个未发布 crate（`Cargo.toml:17` `glsmrs = { path = "../glsmrs" }`，`README.md:70` 明确提示需自行检出并改路径），仓库本身**无法独立构建**；`text:47-50` 自述“远未完成”，计划中的规则宏、更多物质、刚体都未落地。
- **一句话定位**：一个用 **Rust→WebAssembly 做宿主壳、WebGL 1.0 片元着色器做并行计算** 的二维落沙（falling sands）模拟原型；它不采用传统逐格顺序更新，而是把 **块元胞自动机（Block Cellular Automata, BCA）** 规则编码进纹理，通过四相位“步进网格”在 GPU 上对整张纹理做一次 `map`，从而在浏览器里把模拟区域从 CPU 方案的 100×100 / 300×300 提升到“足够大的画布”（`README.md:5`；`text:10-22`）。

### 0.1 文件与代码量清单（全量精读范围）

本次逐文件通读了仓库中全部 12 个手写/半手写核心文件，另读了 4 个构建与配置类文件、2 个 `docs/` 部署文件与 `text`；清单如下（行数为 `wc -l` 实测）：

| 文件 | 行数 | 语言 | 精读方式 | 核心内容 |
|---|---|---|---|---|
| `src/lib.rs` | 270 | Rust | 全文 | wasm-bindgen 入口、GL 资源、三 pass 调度 |
| `src/field.rs` | 278 | Rust | 全文 | `#[cfg(test)]` CPU 参考实现与 5 个单测 |
| `src/rules.rs` | 118 | Rust | 全文 | 18 条规则的生成与双纹理打包 |
| `src/cell.rs` | 49 | Rust | 全文 | `CellType`、RGBA 浮点编码、调色板 |
| `shaders/compute.frag` | 242 | GLSL ES 1.0 | 全文 | 步进网格、邻域、画笔、规则扫描 |
| `shaders/display.frag` | 24 | GLSL ES 1.0 | 全文 | 颜色查表 + 噪声 |
| `shaders/copy.frag` | 9 | GLSL ES 1.0 | 全文 | 乒乓复制 |
| `shaders/dummy.vert` | 10 | GLSL ES 1.0 | 全文 | 全屏四边形 |
| `www/index.js` | 153 | JS (ES module) | 全文 | 主循环、输入、UI、录屏 |
| `www/index.html` | 54 | HTML/CSS | 全文 | 画布与控件布局 |
| `www/bootstrap.js` | 1 | JS | 全文 | 动态 import 入口 |
| `www/webpack.config.js` | 19 | JS | 全文 | webpack 输出到 `docs/` |
| `www/package.json` | 19（自写） | JSON | 全文 | `file:../pkg` 依赖、webpack 4 工具链 |
| `Cargo.toml` / `Makefile` / `.gitignore` / `README.md` / `text` | — | — | 全文 | 依赖、构建、说明与设计自述 |
| `docs/index.html`、`docs/*.bootstrap.js`（头部）、`docs/*.svg`（标题） | — | — | 部分 | 旧版部署产物，与 `www/` 有漂移 |

`Cargo.toml:8` 声明 `crate-type = ["cdylib", "rlib"]`（`cdylib` 给 wasm-pack，`rlib` 使 `cargo test` 可链）；`Makefile:1-15` 定义 `wasm`→`wasm-pack build`、`build`→`cd www && npm i .`、`serve`→`npm run start`、`test`→`cargo test`、`package`→删除并重建 `docs/`。`.gitignore` 忽略 `/target`、`Cargo.lock`、`www/node_modules`、`www/package-lock.json`——**`Cargo.lock` 不在库中**，依赖版本范围（`Cargo.toml:11` `console_error_panic_hook = "*"` 等）不可复现 `[归纳]`。

### 0.2 关键常量参数表

| 常量/参数 | 值 | 位置 | 作用 |
|---|---|---|---|
| 元胞类型数 | 3（`Empty, Sand, Wall`；`Water` 注释掉） | `src/cell.rs:10-15,12` | 打包分母、调色板长度 |
| 规则手写条数 / 生成后条数 | 9 → 18 | `src/rules.rs:24-52,54` | 规则纹理内容 |
| `useful_size` | 36（=18×2） | `src/rules.rs:54` | 有效 texel 数 |
| `next_po2` | 64（严格大于 36 的最小 2 的幂） | `src/rules.rs:55-58` | 规则纹理宽度 |
| 规则纹理尺寸 | `[64, 2]` RGBA FLOAT，128 texel | `src/rules.rs:91` | 图案/结果各一张，有效利用率 72/128=56.25% |
| `MAX_RULES_TEXTURE_SIZE` | 512（`i` 步长 2 → 至多 256 槽） | `shaders/compute.frag:21,194-197` | GLSL 常量循环上界 |
| 场地纹理格式 | `ColorFormat(GL::RGBA)`，`InternalFormat(GL::FLOAT)` | `src/lib.rs:163-165` | 每 texel 16 字节 |
| 模拟相位周期 | `time_step mod 4` | `shaders/compute.frag:74` | 四相位步进网格 |
| 画笔默认 | `color=Sand, radius=0`，拖动时 `radius=10` | `src/lib.rs:109-118`；`www/index.js:46` | 交互参数 |
| 密度换算 | `cellsPerInch = 50`；`ppi = devicePixelRatio * 96` | `www/index.js:11-14` | CSS 英寸→格数 |
| 目标帧率上限 | `fps = 120` | `www/index.js:15,144` | 步进限频阈值 `1000/fps` |
| 画布布局 | `canvas { width:100vw; height:90vh }` | `www/index.html:20-24` | 画布占屏 |
| 录制帧率 | `canvas.captureStream(25)`，`video/webm;codecs=vp8` | `www/index.js:110-111` | 演示录屏 |
| 开发服务器 | `0.0.0.0:8888`，`disableHostCheck: true` | `www/webpack.config.js:14-18` | 本地调试 |
| release 配置 | `lto = true`，`opt-level = 's'` | `Cargo.toml:37-39` | wasm 体积优先 |

## 1. 项目定位与架构总览

### 1.1 设计目标与问题意识

作者在 `text` 文件中完整交代了动机链 `[自述]`：

1. 受 Noita 与 Sandspiel 启发做落沙模拟，先用 Elm 写，撞到性能墙：纯 JS 单线程只能做到约 100×100（`text:10-12`）；转 WASM 后也只有约 300×300（`text:14-15`，指 Sandspiel 等实现）。
2. Noita 演讲提出把场地切段并行，但作者认为在当时的 WebAssembly 里难以实现（`text:17-19`）。
3. 找到 Haskell 的 Falling Turnip，它用并行数组实现 **块元胞自动机规则**：规则不是“某格根据邻居状态变成什么”，而是“这个 2×2 图案在下一步整体变成那个 2×2 图案”，因此不需要顺序中间状态（`text:21-26`）。
4. 关键类比：片元着色器就是对二维数组（纹理）做并行 `map`（`text:30-37`）；于是把场地打包为纹理，每个 texel 一格，整场一步 = 一次全屏渲染到浮点纹理（`README.md:13-15`、`shaders/compute.frag:228-242`）。

因此它**不是**一个游戏，而是一个“GPU 侧 CA 内核 + 最小交互/显示”的可行性验证（`README.md:43`、`README.md:47`）。

### 1.2 目录职责与模块图

| 路径 | 职责 | 关键符号 |
|---|---|---|
| `src/lib.rs` | wasm-bindgen 导出层：创建 WebGL 上下文、编译三个着色器程序、管理帧缓冲与纹理、每帧调度三个 pass；定义 `BrushStroke`、`Render` | `Render::new`、`Render::frame`、`make_quad` |
| `src/cell.rs` | 元胞类型枚举、RGBA 浮点打包、调色板纹理、给 JS 的 `color_hex` | `CellType`、`CellType::pack_rgba`、`CellType::color_texture_bytes` |
| `src/rules.rs` | 规则表定义（2×2 图案→2×2 结果）、Y 轴对称自动生成、规则/图案双纹理打包 | `Rules::with_symmetry`、`Rules::new`、`Rules::to_textures`、`texture` |
| `src/field.rs` | **仅供测试的 CPU 参考实现** + 5 个单元测试（`#[cfg(test)]` 包住绝大部分代码） | `Field::new`、`Field::bytes`、`grid_idx`、`encodde_neighborhood`、`Field::step` |
| `shaders/compute.frag` | 核心更新着色器：步进网格相位、邻域采样、画笔覆盖、规则线性扫描与替换 | `timedGridIndex`、`neighborhood`、`gravityBlackMagic`、`vectorId`、`main` |
| `shaders/copy.frag` | 乒乓缓冲复制（把新状态抄回“上一状态”缓冲） | `main` |
| `shaders/display.frag` | 展示 pass：把元胞值映射为颜色并加逐像素亮度抖动 | `rand`、`cell_color` |
| `shaders/dummy.vert` | 全屏四边形顶点着色器 | `main` |
| `www/index.js` | 浏览器侧主循环、画布尺寸→格数换算、指针画笔（ZingTouch Pan）、调色板 UI、播放/暂停、录屏 | `renderLoop`、`sor.Render.new`、`r.frame` |
| `text` | 作者自述的设计草稿（非正式文档） | — |
| `docs/` | 预构建 GitHub Pages 演示产物（与 `www/` 源码已不一致，见 §10.4） | — |

ASCII 模块图：

```
[浏览器 index.html]
   │  <canvas id="sands-of-rust-canvas">
   ▼
[www/index.js]  rAF 循环 ── r.frame(timeStep, update) ──► [WASM: Render]  (src/lib.rs)
   │  brush_move_to / brush_change_radius / brush_change_color          │
   │  sor.color_hex / sor.CellType                                      │
   ▼                                                                    ▼
[wasm32 Rust + glsmrs] ── 3 个 shader program（edit: include_str! 编译进 wasm）
   ├─ update_shader  (compute.frag) : temp_fb(field) ──► state_fb   [4+ 次采样/格 + 规则扫描]
   ├─ copy_shader    (copy.frag)    : state_fb        ──► temp_fb   [1 次采样/格]
   └─ display_shader (display.frag) : state_fb + color_texture ──► 默认帧缓冲（画布）
静态数据（只在 Render::new 时上传一次）：
   patterns_texture / rules_texture（rules.rs→texture，[next_po2×2] RGBA FLOAT）
   color_texture（cell.rs→color_texture_bytes，[3×1] RGBA FLOAT）
```

### 1.3 一次典型运行的数据流

1. 页面加载 → `www/index.js:4-17` 取 canvas、按 CSS 尺寸与 PPI 计算格数 `mWidth/mHeight`，调用 `sor.Render.new(...)`。
2. `Render::new`（`src/lib.rs:140-190`）：取 `"webgl"` 上下文（`lib.rs:145`）、编译 3 个程序、把 `Rules` 上传为两张浮点纹理（`lib.rs:160-161`）、创建 `state_fb`（空浮点纹理）与 `temp_fb`（由 CPU 端初始 `Field` 打包成浮点字节上传，`lib.rs:167`）、创建调色板纹理 `color_texture`（`lib.rs:170`）。
3. 每个渲染帧：JS 的 `renderLoop` 判断累计时间是否超过 `1000/fps`（`fps=120`，`index.js:15,144-148`），若是则 `r.frame(timeStep, update)` 并把 `timeStep += 1`。
4. `Render::frame`（`lib.rs:208-269`）顺序发三个全屏 pass：update（读 `temp_fb`→写 `state_fb`）→ copy（读 `state_fb`→写 `temp_fb`）→ display（读 `state_fb`+`color_texture`→画布默认帧缓冲）。
5. 用户拖动指针：`index.js:34-50` 把指针换算为 UV 坐标并调 `r.brush_move_to(x, y)`、`brush_change_radius(10)`；抬起时半径归 0。画笔作为 uniform 传入 update pass，在着色器里直接“盖写”本帧的元胞值（`compute.frag:27-44`）。

依赖方向：`lib.rs → rules/cell/field`，`rules/cell → glsmrs`，`field` 只依赖 `cell/rules` 且多在测试配置下；JS 只通过 wasm-bindgen 导出的 `Render`/`BrushStroke`/`CellType`/`color_hex` 与 Rust 交互（`lib.rs:77-118,120-270`，`cell.rs:8-26`）。值得注意的是 `Render` 的字段顺序与所有权（`lib.rs:120-136`）：`rules: Rules` 是 CPU 真源，三张 `UploadedTexture` 与两张 `ColorFramebuffer`/`EmptyFramebuffer` 由 `glsmrs` 的 RAII 句柄管理，`Program` 与 `Mesh` 同理；WASM 对象被 JS 持有期间，所有 GL 资源保持存活，`drop` 时随对象释放 `[推断]`（glsmrs 内部实现未读）。

### 1.4 端到端调用链（输入/事件 → 状态变更 → 渲染）

**(A) 初始化链（页面加载一次）**

1. `www/bootstrap.js:1` 动态 `import("./index.js")`（webpack 入口 `www/webpack.config.js:5`）。
2. `www/index.js:4-7` 取 `#sands-of-rust-canvas`，按 `getBoundingClientRect()` 写 `canvas.width/height`；`index.js:11-14` 算 `mWidth/mHeight`。
3. `www/index.js:17` `sor.Render.new("sands-of-rust-canvas", mWidth, mHeight)` → `src/lib.rs:140-190`：
   - `lib.rs:143-145` 找 canvas、建 `"webgl"` 上下文 `Ctx`；
   - `lib.rs:147` `field::Field::new(w,h,|_| Empty)`（CPU 生成 `w*(h-1)` 个 `Empty` 再前置一整行 `Wall`，`src/field.rs:13-34`）；
   - `lib.rs:149-153` 编译 `display/copy/update` 三个 `Program`（`include_str!` 嵌入 `shaders/*`）；
   - `lib.rs:155-156` 建 `display_fb`（画布分辨率）；`lib.rs:158` 建 `vp = Viewport::new(w,h)`；
   - `lib.rs:160-161` `Rules::new()` → `to_textures()` 上传 `patterns_texture`/`rules_texture`（`rules.rs:23-79`）；
   - `lib.rs:163-168` 建 `state_fb`（空 FLOAT 纹理）与 `temp_fb`（初始 `Field::bytes()` 上传）；
   - `lib.rs:170` 建 `color_texture`（`cell.rs:44-48`）；
   - `lib.rs:172-189` 建 `Pipeline` 并返回 `Render`。
4. `www/index.js:52-80` 读 `sor.CellType` 生成调色板 DOM；`index.js:153` 启动 `requestAnimationFrame(renderLoop)`。

**(B) 交互→状态→渲染链（以“拖动涂沙”为例）**

1. ZingTouch `Pan` 回调 `www/index.js:36-48`：把 `ev.clientX/Y` 归一化为 `canvasLeft∈[0,1]`、`canvasTop=1 - ...`（y 翻转为 GL 方向），调 `r.brush_change_radius(10)`（`index.js:46`）与 `r.brush_move_to(canvasLeft, canvasTop)`（`index.js:47`）。
2. wasm-bindgen 转发到 `lib.rs:192-198` → `BrushStroke::move_to/change_radius`（`lib.rs:95-106`），只改 `Render.brush` 的 4 个标量字段（`lib.rs:76-83`）。
3. 下一个 rAF：`www/index.js:139-151` 若 `cum > 1000/120` 则调 `r.frame(timeStep, update)`（`index.js:145`）并 `timeStep += 1`。
4. `Render::frame` 组 11 个 update uniform（`lib.rs:209-229`，含 `position/color/radius` 与 `field=temp_fb.color_slot()`）→ `pipeline.shade(&update_shader, …)`（`lib.rs:231-236`）写入 `state_fb`：
   - 每片元 `compute.frag:229` `timedGridIndex` → `gid`；`compute.frag:231` `neighborhood(uv,gid)` 采 4 角，其中每次 `texture()` 先执行 `brush(uv)`（`compute.frag:37-44`）：若本格在圆内则 4 角皆返回画笔色 `color`；
   - `compute.frag:236-237` `update != 0` → `gravityBlackMagic(nh,gid)` 扫规则纹理找到首条匹配并返回结果对应列；未匹配 `compute.frag:225` 返回 `nh * vectorId(gid)` 保持原值；
   - 写 `gl_FragColor` 到 `state_fb`（`compute.frag:237`）。
5. `Render::frame` 第二个 pass `copy_shader`（`lib.rs:238-250`）把 `state_fb` 整体复制进 `temp_fb`，供**下一帧**的 update pass 作为只读输入。
6. 第三个 pass `display_shader`（`lib.rs:252-266`）：读 `state_fb` 与 `color_texture`，`display.frag:12-17` 用 `pixel.r` 查色并乘 `mix(0.7,0.9,rand(frag_uv))` 噪声，写 `display_fb` 呈现到画布。
7. 若 `pan.end`：`www/index.js:50` `brush_change_radius(0)`，后续帧不再覆盖（`compute.frag:39` 的 `force_component != vec4(0)` 为假）。

**(C) 暂停/继续链**：`www/index.js:90-98` 点击切换 `update` 并改 SVG 图标 → `lib.rs:226` `update as i32 as f32` → `compute.frag:238-240` 走 `nh * vectorId(gid)` 分支（仍会采 4 邻域并应用画笔，但跳过规则扫描）；`timeStep` 仍在 `index.js:147` 递增，因此暂停期间相位继续空转。

整条链**没有任何 CPU 端模拟状态、没有回读、没有事件队列或存档写出**；状态只存在于 GPU 的 `state_fb`/`temp_fb` 两张纹理中。

### 1.5 全模块覆盖表（逐目录/文件，无遗漏）

| 目录/模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/`（Rust 宿主壳） | WASM 导出、GL 资源与 pass 调度 | `lib.rs`、`cell.rs`、`rules.rs`、`field.rs` | 是（4/4 全文） | wasm-bindgen `Render`；三 program；乒乓 FBO；uniform HashMap | 模拟/显示解耦、单对象持有全部 GL 资源 |
| `src/lib.rs` | 入口与每帧调度 | 270 行 | 是（全文） | `Render::new` 建资源、`Render::frame` 三 pass（`lib.rs:140-269`） | 每帧固定 pass 管线、画笔作为 uniform |
| `src/cell.rs` | 类型枚举与颜色编码 | 49 行 | 是（全文） | `pack_rgba=(idx+0.5)/len`、调色板纹理（`cell.rs:29-48`） | 类型/颜色单一真源，自动生成 UI 色块 |
| `src/rules.rs` | 规则表与双纹理打包 | 118 行 | 是（全文） | `with_symmetry` 自动镜像、`[next_po2,2]` 布局（`rules.rs:14-118`） | 规则即数据、同偏移存结果 |
| `src/field.rs` | CPU 参考实现 + 单测 | 278 行 | 是（全文） | `grid_idx`/`encodde_neighborhood`/`step`，`#[cfg(test)]`（`field.rs:39-152,191-278`） | 用 CPU oracle 校准 GPU 着色器（但有两相位偏差） |
| `shaders/`（GLSL） | GPU 计算与显示 | 4 个着色器 | 是（4/4 全文） | 全屏 quad；片元着色器即 map | WebGL1 无 compute 时的并行替代 |
| `shaders/compute.frag` | 核心更新 | 242 行 | 是（全文） | 步进网格、`mat4` 邻域、规则线性扫描（`compute.frag:46-242`） | BCA 块规则 + 四相位轮换 |
| `shaders/copy.frag` | 乒乓复制 | 9 行 | 是（全文） | `texture2D(field, frag_uv)` | 可被 FBO 互换消除 |
| `shaders/display.frag` | 调色与噪声 | 24 行 | 是（全文） | `pixel.r` 查调色板 + `mix(0.7,0.9,rand)`（`display.frag:12-24`） | 展示与模拟解耦 |
| `shaders/dummy.vert` | 全屏四边形顶点 | 10 行 | 是（全文） | 位置直接传 NDC，uv 传片元 | 最小化顶点管线 |
| `www/`（前端） | 调度、输入、UI、录屏 | `index.js`、`index.html`、`bootstrap.js`、`webpack.config.js`、`package.json` | 是（5/5 全文） | rAF 限频主循环、ZingTouch Pan、MediaRecorder（`index.js:34-153`） | 50 格/英寸换算、枚举驱动 UI |
| `docs/`（部署产物） | GitHub Pages 预构建 | `index.html`、`bootstrap.js`、`0/1.bootstrap.js`、wasm、svg/png/gif | 部分（`index.html` 全文；bundle 仅头部） | webpack 输出至 `../docs`（`webpack.config.js:7`） | 旧版 UI 与源码漂移的教训 |
| `text` | 作者设计草稿 | 55 行 | 是（全文） | Elm→WASM→GPU 动机、调试困难、未完成计划（`text:10-50`） | 理解设计取舍的第一手材料（非规范文档） |
| 根配置 | 构建与依赖 | `Cargo.toml`、`Makefile`、`.gitignore`、`README.md` | 是（4/4 全文） | `wasm-pack` + webpack；`glsmrs` 路径依赖（`Cargo.toml:17`） | 构建链简单，但外部依赖未 vendored |

未精读文件仅为 `docs/` 下的编译后 JS bundle（`bootstrap.js` 482 行、`0.bootstrap.js`、`1.bootstrap.js`）、wasm 二进制与图片/SVG 图形内容（已在 §14 注明）。

## 2. 核心模拟循环与时间调度

### 2.1 外层：浏览器 rAF 限频循环

`www/index.js:139-153`：

```js
const renderLoop = (timestamp) => {
  const delta = timestamp - lastCall;
  lastCall = timestamp;
  cum += delta;

  if (cum > 1000 / fps) {      // fps = 120
    r.frame(timeStep, update);
    cum = 0;                   // 注意：直接清零而非 cum -= 阈值
    timeStep += 1;
  }
  requestAnimationFrame(renderLoop);
}
```

要点：

- 模拟步进**由显示帧驱动**，没有独立的固定步长累加器、没有追帧/跳帧补偿；`cum = 0` 会丢弃余量（`index.js:146`），在 60 Hz 屏幕上每帧 `delta≈16.7ms > 8.33ms`，于是每个 rAF 恰好跑一步；在 120 Hz 屏上也是一个 rAF 一步。实际步频 = 屏幕刷新率（封顶 120），不是恒定的 120 `[归纳]`。
- `timeStep` 是 JS 侧无上限递增的整数（`index.js:147`），以 `f32` uniform 传进着色器并取 `mod(time_step, 4.)`（`compute.frag:74`）。**高精度浮点只有 24 位尾数**，超过约 2^24≈1677 万帧（60 fps 下约 3.2 天）后 `mod 4` 将失真，相位可能抖动或卡住 `[推断]`。更好的做法是 JS 侧 `timeStep = (timeStep + 1) & 3` 或作整数 uniform 传入。
- 暂停：`update` 是 JS 布尔量，点按钮切换（`index.js:83-98`），传入 `frame` 后经 `update as i32 as f32` 转为 uniform（`lib.rs:226`）。暂停时**仍执行三个 pass**、`timeStep` 仍递增，只是 update pass 跳过规则扫描，直接选回自身值（`compute.frag:236-240`），因此暂停时画笔仍然能画（画笔逻辑在 `neighborhood→texture()` 中，先于 `update` 判断生效）。

### 2.2 内层：`Render::frame` 的三段式 pass

`src/lib.rs:208-269` 每帧固定三次 `pipeline.shade`：

| 顺序 | 程序 | 输入纹理 | 输出 FBO | 每格成本 |
|---|---|---|---|---|
| 1 | `update_shader` (`compute.frag`) | `field ← temp_fb.color_slot()`（上一帧状态），`patterns`、`rules`；uniform：`time_step`、`update`、画笔 `position/color/radius` | `state_fb` (w×h) | 4 次场地采样 + 0 或最多 `4×N` 次图案采样 + 1 次结果采样 |
| 2 | `copy_shader` (`copy.frag`) | `state_fb` | `temp_fb` (w×h) | 1 采样 + 1 写 |
| 3 | `display_shader` (`display.frag`) | `state_fb`、`color_texture` | `display_fb`（画布分辨率） | 每显示像素 2 次采样 |

- 为什么是“update 写 `state_fb`，再 copy 回 `temp_fb`”而不是写完直接交换两个 FBO？[归纳] 因为 display pass 固定读取 `state_fb`，作者没有做 FBO 角色互换；所以每帧多付一次全场复制。对 2000×1000 级场地，这是一次额外的全屏填充与采样，成本可观但非致命。
- `display_fb` 的视口是 `canvas.width()×canvas.height()`（`lib.rs:155-156`），模拟纹理视口是 `w×h`（`lib.rs:158,165,168`）。**模拟分辨率与显示分辨率解耦**：模拟纹理被双线性/最近邻放大到整个画布显示（`display.frag:21`），这是很值得借鉴的一点。
- 没有事件队列、没有延迟任务、没有系统分频；唯一的“时间状态”就是 `time_step` 的 `mod 4`。

### 2.3 四相位步进网格（时间调度即相位切换）

`compute.frag:72-122` 的 `timedGridIndex` 把 `int(mod(time_step,4.))` 映射为相位置换：

| `t mod 4` | 置换 | 块锚点奇偶类（行,列）`[归纳]` |
|---|---|---|
| 0 | 恒等 | (偶, 偶) |
| 1 | 1↔4, 2↔3 | (奇, 奇) |
| 2 | 1↔3, 2↔4 | (奇, 偶) |
| 3 | 1↔2, 3↔4 | (偶, 奇) |

四个相位依次轮换 2×2 块的锚点奇偶类，使得**每一帧块与块不重叠地铺满全场，四帧之后每个格子在四个对角方向上都当过一次“块内焦点”**。这正是 README 所称 “stepping grid”（`README.md:23-32`）与着色器注释引用的 “Cellular Gravity Tromp, Gruau”（`compute.frag:71`）。CPU 参考实现只做了两相位（`t%2` 交换 `1↔4, 2↔3`，`field.rs:40-61`），与着色器的四相位不一致，见 §3.5 与 §12。

### 2.4 update pass 的 uniform 契约表

`Render::frame` 每次调用把 11 个 uniform 装进 `HashMap<&str, UniformData>`（`src/lib.rs:209-229`），名称由着色器声明的同名变量消费（`shaders/compute.frag:3-16`）。这是 Rust 与 GLSL 之间唯一的运行时数据接口：

| uniform 名 | 类型 | Rust 侧来源（`lib.rs` 行） | 着色器用途（`compute.frag` 行） |
|---|---|---|---|
| `num_rules` | float | `self.rules.num_rules()`（210） | 扫描上界 `i >= 2.*num_rules`（195） |
| `rules_texture_size` | float | `self.rules.texture_len()`（211） | 换算 pattern/rules 纹理坐标（199-202） |
| `patterns` | sampler2D | `&mut self.patterns_texture`（213-215） | 图案匹配（205-208） |
| `rules` | sampler2D | `&mut self.rules_texture`（216） | 取结果列（213-219） |
| `position` | vec2 | `[self.brush.x, self.brush.y]`（218-220） | `brush()` 圆心（28） |
| `color` | vec4 | `self.brush.color.pack_rgba()`（221） | 画笔颜色向量（32） |
| `radius` | float | `self.brush.radius`（222） | 画布半径（29-31） |
| `field` | sampler2D | `self.temp_fb.color_slot()`（223） | 上一帧状态（3,24,42） |
| `field_size` | vec2 | `self.dimensions`（224） | 格坐标换算（24,48,29） |
| `time_step` | float | 入参 `time_step`（225） | 相位 `mod 4`（74） |
| `update` | float | `update as i32 as f32`（226） | 是否执行规则（236） |

其余两个 pass 的 uniform 更简单：copy 只有 `field ← state_fb.color_slot()`（`lib.rs:238-243`）；display 有 `field ← state_fb.color_slot()` 与 `color_texture`（`lib.rs:252-259`）。由于 uniform 按字符串查表，**任何一侧拼写/名称漂移都只能在运行期暴露**；仓库没有对这张契约表的自动校验（`[归纳]`）。

## 3. 世界生成与环境模拟（BCA 核心算法）

### 3.1 没有世界生成

`Render::new` 用 `field::Field::new(w, h, |_| CellType::Empty)` 生成全空初始场（`lib.rs:147`）；`Field::bytes()` 在数组开头额外塞入一整行 `Wall` 作为“顶棚/地板”边界（`field.rs:27-34`）。没有噪声、气候、水文、生物群系等生成管线。

### 3.2 数据布局：一格一 texel 的浮点 RGBA 纹理

- 场地纹理尺寸 `[w, h]`，格式 `ColorFormat(GL::RGBA)`，内部格式 `InternalFormat(GL::FLOAT)`（`lib.rs:163-165`），元素是 `[f32; 4]`。
- 颜色/类型编码只用 R 通道：`CellType::pack_rgba` 返回 `[(idx + 0.5) / Self::iter().len(), 0., 0., 0.]`（`cell.rs:29-32`），其中 `idx` 是枚举判别式（`Empty=0, Sand=1, Wall=2`，`cell.rs:10-15`），`len` 由 `strum::EnumIter` 给出，当前为 3。于是 `Empty=0.1667, Sand=0.5, Wall=0.8333`。
- **为什么用 `(idx+0.5)/n`？** 因为它恰好是长度为 n 的 1D 调色板纹理中第 idx 个 texel 的中心坐标 `[归纳]`：`display.frag:12-17` 直接以 `vec2(pixel.r, 0)` 采样 `color_texture`（`cell.rs:44-48` 按枚举顺序生成 `[n,1]` 浮点 RGBA 调色板），即使在双线性过滤下也落在 texel 中心得到精确颜色；同时 `pixel.r` 在 display pass 中既当“类型索引”又当“颜色查找坐标”，**类型与颜色彻底解耦**——update pass 完全不知道颜色（`README.md:43`）。
- 每个 texel 的 G/B/A 通道被浪费（全 0），潜在可扩展为“一格 4 个字段”（如温度、压力、速度、寿命）或 4 个独立物质层 `[归纳]`。
- `Field`（CPU 参考，`field.rs:6-10`）只有 `width/height/values: Vec<CellType>`，是 AoS；GPU 端是纹理 SoA（每通道一个场）。`Field::new` 的 `values` 长度是 `width*(height-1)`，`bytes()` 前置 `width` 个 `Wall` 后补齐为 `width*height`（`field.rs:16-33`）——即 CPU 侧的 `height` 比实际有效行数多 1，这里存在语义错位（见 §12）。

### 3.3 规则表：2×2 图案 → 2×2 结果

`Rules::new`（`rules.rs:23-61`）手工写了 9 条沙规则，每条经 `with_symmetry`（`rules.rs:14-21`）自动生成关于 Y 轴的镜像伙伴：

```rust
// rules.rs:14-21
pub fn with_symmetry(pat: Vec<([CellType; 4], [CellType; 4])>) -> ... {
    pat.into_iter().flat_map(|(p, r)| vec![
        (p, r),
        // 0 1 / 2 3  → 左右镜像
        ([p[1], p[0], p[3], p[2]], [r[1], r[0], r[3], r[2]])
    ]).collect()
}
```

规则四元组顺序为 `[p0,p1; p2,p3]`（上左、上右、下左、下右，`rules.rs:17-18`）。9 条原始规则（`rules.rs:24-52`）可归纳为：

| # | 图案（`0 1 / 2 3`） | 结果 | 语义 |
|---|---|---|---|
| 1 | `Sand _ / _ _` | `_ _ / Sand _` | 孤立沙下落一格 |
| 2 | `Sand Sand / Sand _` | `Sand _ / Sand Sand` | 右下为空则沙斜滑右下 |
| 3 | `Sand Sand / _ _` | `_ _ / Sand Sand` | 一排沙整体下落 |
| 4 | `Sand _ / _ Sand` | `_ _ / Sand Sand` | 对角沙同时落到底行 |
| 5 | `Sand _ / Sand _` | `_ _ / Sand Sand` | 竖排沙向右摊平（流动） |
| 6 | `Sand Wall / _ _` | `_ Wall / Sand _` | 下方无墙可落 |
| 7 | `Sand Wall / _ Wall` | `_ Wall / Sand Wall` | 墙夹缝中下落 |
| 8 | `Sand _ / _ Wall` | `_ _ / Sand Wall` | 墙上方沙落到底 |
| 9 | `Sand _ / Wall _` | `_ _ / Wall Sand` | 绕过下方的墙滑动 |

配上镜像后共 `rules.len() = 18` 条（`rules.rs:54`）。这些是 Falling Turnip 风格的块规则（`README.md:3,17`），`text:21-26` 说明其好处是不需要“先算谁先更新”的顺序语义，天然可并行。

### 3.4 规则存储为两张纹理与着色器匹配

`Rules::to_textures`（`rules.rs:71-79`）生成 `patterns_texture` 与 `rules_texture`，二者都调用 `texture()`（`rules.rs:87-118`）：

- 每条规则占 **2 个连续 texel/行 × 2 行**：第 1 行（行内 x 连续）依次写 `p0,p1`，第 2 行写 `p2,p3`；行内总宽 `next_po2`，末尾用 `[0,0,0,0]` 填充到 `next_po2`。
- `useful_size = rules.len()*2`（当前 18×2=36）；`next_po2` 是**严格大于** `useful_size` 的最小 2 的幂（`rules.rs:54-58`），当前为 64（32 不够，64 才 `>`）。因此纹理 `[64, 2]` = 128 个浮点 RGBA texel，其中有效 36×2=72，半数是填充。注意“严格大于”使得 `useful_size` 恰为 2 的幂时会翻倍浪费 `[归纳]`。
- 结果存在与图案**相同偏移**处（`README.md:21`），所以匹配到第 k 条规则后直接按该格在块内的位置去 `rules` 纹理同一坐标取结果，不需要额外索引表。

着色器侧（`shaders/compute.frag:189-226`）：

```glsl
for (float i = 0.; i < MAX_RULES_TEXTURE_SIZE; i += 2.) {   // 常量上界 512
  if (i >= 2. * num_rules) break;
  vec2 off1 = (vec2(0.5, 0.5) + vec2(i, 0)) / vec2(rules_texture_size, 2);   // p0
  ... off2=(1.5,0.5) p1; off3=(0.5,1.5) p2; off4=(1.5,1.5) p3 ...
  mat4 pattern = mat4(texture2D(patterns, off1), ..., texture2D(patterns, off4));
  if (pattern == nh) {
    if (gid == 1) return texture2D(rules, off1);
    else if (gid == 2) return texture2D(rules, off2);
    else if (gid == 3) return texture2D(rules, off3);
    else if (gid == 4) return texture2D(rules, off4);
  }
}
return nh * vectorId(gid);   // 未匹配：列选择矩阵乘单位向量 → 取回自身列 = 不变
```

设计巧思：

- 用 `mat4` 的 4 列装 2×2 邻域，匹配用 `pattern == nh`（矩阵逐分量相等）；返回结果时按 `gid` 取结果矩阵中**自己所在的角**列——由于同一 2×2 块内 4 个格子的 `gid` 分别是 1..4，且它们会读到**同一个块**的同一份规则结果，所以一次块规则变换对块内 4 格是一致的，块间又互不重叠，**不存在写冲突，也不需要原子操作或顺序裁决**。这是 BCA 能直接映射到 fragment shader 的根本原因。
- `nh * vectorId(gid)`（`compute.frag:177-187,225`）是优雅的“取列”技巧：`mat4 * (1,0,0,0)^T` 取出第 1 列（`gid=1`），`gid=2/3/4` 同理；未匹配即保持不变（恒等）。
- 循环上界必须是编译期常量 `MAX_RULES_TEXTURE_SIZE = 512.`（`compute.frag:20-21`），源码注释 `// unable to use uniform in loop comparison`（`compute.frag:192`）——这是 **GLSL ES 1.00（WebGL 1.0）的硬限制**。`i` 步长 2，最多覆盖 `i=0..510` 即 256 个规则槽；结合 `rules_texture_size = next_po2` 必须 ≤512，**规则数硬上限约 255 条**（`useful_size=510 → next_po2=512`；256 条时 `useful_size=512`，因严格大于会要求 1024，已超出常量上界）`[归纳]`。超过后：纹理宽会到 1024，但着色器扫描只到 512，后续规则静默失效。源码里 `// todo: this needs to be adjusted if we have more rules`（`compute.frag:20`）正是此意。
- 每条规则在 CPU 用 `CellType` 枚举表示、上传时仍是浮点编码，因此匹配是**浮点相等**。在当前写法下所有值来自同一套 `(idx+0.5)/n` 常量并原样回写纹理，理论上精确；但它依赖纹理采样不过滤、不丢精度（`[推断]` glsmrs 对这些纹理用 `NEAREST`；代码中未见显式设置采样的位置）。

### 3.5 邻域采样与坐标计算

`main`（`compute.frag:228-242`）：

```glsl
void main() {
  int gid = timedGridIndex(frag_uv, time_step);
  mat4 nh = neighborhood(frag_uv, gid);
  if (update != 0.0) gl_FragColor = gravityBlackMagic(nh, gid);
  else               gl_FragColor = nh * vectorId(gid);
}
```

- `gridIndex(coord)`（`compute.frag:46-69`）先 `vec2(coord.x, 1.0 - coord.y)` 翻转 y，再乘 `field_size` 取坐标奇偶，映射到 1..4：“1 焦点左上 / 2 焦点右上 / 3 焦点左下 / 4 焦点右下”。翻转 y 是因为 UV 原点在左下而参考实现以左上为第 0 行。
- `timedGridIndex` 对 `gridIndex` 结果施加 §2.3 的置换。
- `neighborhood(uv, gid)`（`compute.frag:124-175`）对 4 个角分别给 `vec2` 偏移：
  - `gid=1`：`(0,0) (-1,0) (0,-1) (-1,-1)`，注释分别标 own / right / down / down-right；
  - `gid=2`：`(1,0) (0,0) (1,-1) (0,-1)`；
  - `gid=3`：`(0,1) (-1,1) (0,0) (-1,0)`；
  - `gid=4`：`(1,1) (0,1) (1,0) (0,0)`。
  - 注意 `gid=1` 的 c2 偏移是 `(-1,0)` 却注释为 `right`，与 CPU 参考里 `c2=(r,c+1)` 的“右”方向不一致；若把偏移当作“加到纹理坐标上的量”，`+u` 才是右。`[推断]` 这要么是注释笔误、要么整个邻域相对 CPU 参考做了水平镜像；由于 `with_symmetry` 保证规则表对 Y 轴镜像闭合（每条规则都有镜像伙伴），水平镜像不影响任何物理结果，只改变相位/奇偶的命名。真正需要留意的只是：**CPU 参考测试与 GPU 着色器并非逐位等价的 oracle**。
- 采样函数 `textureOffset(uv, offset)`（`compute.frag:23-25`）为 `texture2D(field, (uv * field_size + offset) / field_size)`。为什么没有 `+0.5` 的 texel 中心修正？因为 `frag_uv` 在片元中心取值 `(x+0.5)/w`，乘以 `field_size` 得 `x+0.5`，恰是 texel 中心，再加整数偏移仍是中心 `[归纳]`。这要求场地纹理分辨率与渲染视口严格 1:1（由 `Viewport::new(w,h)`、视口与纹理同尺寸保证，`lib.rs:158-168`）。好处是邻域读取是 **4 次独立 `texture2D`**，避免了依赖硬件导数/`texelFetch`（WebGL 1.0 没有 `texelFetch`）的复杂写法，且可在任意位置偏移。
- 边界：着色器**没有**显式边界钳制；`field_size` 外采样行为取决于纹理 wrap 模式（代码未见设置，`[推断]` 为 `CLAMP_TO_EDGE`，否则 `REPEAT` 会造成左右/上下环绕）。CPU 参考用 `get_idx_clamp`（`field.rs:107-114`）做边缘钳制。初始上传的唯一墙行在数组首行（`field.rs:28-33`），按 GL 纹理首行对应 `t≈0` 的惯例，它在画面底部形成一条地面 `[推断]`（glsmrs 的上传是否翻转行无法在本仓库验证）。
- **画笔覆盖**：`texture(uv, offset)`（`compute.frag:37-44`）先算 `brush(uv)`；若**当前格**在画笔圆内（`force_component != vec4(0)`），则 4 个邻域采样**全部**返回画笔颜色。效果是该格在“被涂色”时，其 2×2 块被视为全画笔色，规则要么把颜料落下/摊开、要么恒等；同一帧内尚未涂到的邻居看到的是旧颜色 `[归纳]`。`brush(uv)` 用 `position - uv` 与 `radius / field_size.x` 比较（`compute.frag:27-35`），意味着半径以“格”为单位沿 x 轴归一化；当 `w≠h` 时，圆在格坐标系里按宽高比被拉成椭圆 `[归纳]`。

### 3.6 复杂度

设场地 W×H，规则数 R（当前 18），则每个模拟步：

- update pass：每格 4 次场地采样 + 最多 `4R` 次图案采样 + 至多 1 次结果采样 = 最坏 `4+4R+1 = 77` 次纹理访问（R=18；若某邻域无规则匹配，例如四格全沙 `[Sand,Sand,Sand,Sand]`，会扫完 18 条），平均取决于匹配位置。
- copy pass：每格 1 采样 + 1 写。
- display pass：每显示像素 2 采样（与模拟分辨率无关）。

时间 O(W·H·R)，无剪枝。作者自己也承认“Since we compute values per pixel we do some extra work here”（`README.md:41`）。

### 3.7 单格推演示例：一块 2×2 内的“一沙下落”如何自洽

以 `time_step ≡ 0 (mod 4)` 的一帧、一个 2×2 对齐块（行 r、r+1；列 c、c+1，均为偶数起点）为例，假设初始仅块内左上角 `(r,c)` 是 `Sand`，其余三格 `Empty`，四周无墙：

1. 块内 4 格的 `gridIndex` 分别为 `gid=1,2,3,4`（`compute.frag:46-69`）；`timedGridIndex` 在 `t%4==0` 时恒等（`compute.frag:76-77`）。
2. 4 格各自调用 `neighborhood()`，因 `gid` 不同而取各自的偏移（`compute.frag:136-164`），但**都落在同一个对齐块上**：四者读到的 `nh` 列序一致，均为 `[Sand, Empty, Empty, Empty]`。
3. `gravityBlackMagic` 扫描到第 1 条规则 `([Sand,Empty,Empty,Empty] → [Empty,Empty,Sand,Empty])`（`rules.rs:27`），4 格返回同一个结果矩阵的各自列：
   - `(r,c)` 取第 1 列 → `Empty`；`(r,c+1)` 取第 2 列 → `Empty`；`(r,c+1+? )` 即 `(r+1,c)` 取第 3 列 → `Sand`；`(r+1,c+1)` 取第 4 列 → `Empty`（`compute.frag:211-220`）。
4. 下一帧状态：沙子从 `(r,c)` 移到 `(r+1,c)`，正好下落一格；4 格的结果彼此无冲突，且不需要知道“谁先算”。
5. 若 `(r,c)` 在右上角（`gid=2` 类奇偶），则命中镜像规则 `([Empty,Sand,Empty,Empty] → [Empty,Empty,Empty,Sand])`（由 `rules.rs:15-20` 生成），同样落一格；这就是自动镜像存在的意义。
6. 若邻域无规则匹配（例如四格全 `Sand`，如沙堆内部），循环跑完 18 条后返回 `nh * vectorId(gid)`（`compute.frag:224-225`）＝取回自身列，沙保持静止。

该推演也解释了为何规则必须按“整块一致”来写：若某条规则把结果写成与图案无关的任意 2×2 组合，块内 4 格虽仍自洽，但会凭空增减物质；当前 9 条规则都是守恒的（沙粒数不变）`[归纳]`。

## 4. 实体、AI 与任务系统

**不适用**：项目没有任何实体、生物、殖民者、AI、寻路或任务系统。为便于自查，给出三条带锚点的判定依据：

1. **Rust 侧全部类型清单**只有 `BrushStroke`（`lib.rs:77-83`）、`Render`（`lib.rs:120-136`）、`CellType`（`cell.rs:8-15`）、`Rules`（`rules.rs:7-11`）、`Field`（`field.rs:6-10`），没有任何实体/组件/ID 池/行为树类型；`Field.values` 只存 `CellType`（`field.rs:9`）。
2. **交互模型是“指针 → 画笔 uniform”而非“选择/命令实体”**：JS 仅导出 `brush_move_to/brush_change_radius/brush_change_color/brush_color` 与 `frame`（`lib.rs:192-208`），`BrushStroke` 的 `move_to/change_color/change_radius`（`lib.rs:95-106`）只在同一帧的着色器里被读取，不产生任何持久实体或任务。
3. **无调度/队列结构**：`Render::frame` 每帧固定调三次 `pipeline.shade`（`lib.rs:231-266`），JS 主循环仅 `r.frame(timeStep, update)` 一次（`index.js:144-148`）；全仓库没有任务队列、优先级或事件循环相关符号（唯一“回放”是演示录屏 `MediaRecorder`，`index.js:100-137`，属视频而非实体状态）。对自研 WorldBox-like 而言，本章只能作为反例参考：纯 GPU 场模拟里**没有放置实体的自然位置**，这也是 §11 建议“CPU 管实体与宏观、GPU 只管高分辨率物理层”的原因之一。

## 5. 宏观系统

**不适用**：无国家、文明、文化、宗教、经济、贸易、人口、生态、政治、战斗、健康系统；无宏观/微观耦合。判定依据：

1. **状态只有“每格一个 `CellType`”**：GPU 纹理每 texel 的 R 通道是唯一状态（`cell.rs:29-32`、`lib.rs:163-165`），G/B/A 恒为 0，不承载任何人口、归属、资源量或随时间累计的量。
2. **规则表只有沙与墙的局部运动**：`Rules::new` 的 9 条规则涉及的物质只有 `Sand`、`Wall`、`Empty`（`rules.rs:24-52`），`Water` 被注释（`cell.rs:12`），没有任何跨格聚合、计数或全局事件。
3. **无时间尺度的分层**：整个程序只有 `time_step mod 4` 一个相位变量（`compute.frag:74`），没有“每 N tick 宏观更新一次”的分频机制（§2.1、§2.3）；`docs/` 与 `www/` 也只是演示外壳（`www/index.html:44-53`），不参与模拟。因此对 WorldBox-like 的宏观层没有可直接迁移的代码，只能借鉴其“显示与模拟解耦”的呈现层思路（§10.1）。

## 6. 关键数据模型与数据结构

### 6.1 枚举与打包

```rust
// src/cell.rs:8-15, 29-32
#[wasm_bindgen]
#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug, EnumIter)]
pub enum CellType {
    Empty,
    // Water,
    Sand,
    Wall,
}
impl CellType {
    pub fn pack_rgba(&self) -> [f32; 4] {
        let idx = Self::iter().take_while(|c| c != self).count() as f32;
        [(idx + 0.5) / Self::iter().len() as f32, 0., 0., 0.]
    }
}
```

- `CellType` 同时被 `wasm_bindgen` 导出给 JS（JS 用 `Object.keys(sor.CellType).filter(isNaN)` 枚举它来生成调色板按钮，`index.js:57-80`），并靠 `strum` 的 `EnumIter` 保证 `Rules`/`pack_rgba`/`color_texture_bytes` 三处的顺序一致。**新增一种物质只需在枚举里加一项**，打包分母、调色板长度、颜色表自动跟随（`cell.rs:34-48`）；`Water` 被注释掉（`cell.rs:12,39`），说明作者曾实现过水后又精简掉了（`text:43` 自述“2 substances (sand and water)”）`[归纳]`。
- `color_hex(cell)`（`cell.rs:17-26`）把 0..1 颜色乘 255 转十六进制字符串给 JS 做 UI 色块；注意它只取 RGB 前三个分量，alpha 忽略。

### 6.2 `Rules`

```rust
// src/rules.rs:7-11
pub struct Rules {
    rules: Vec<([CellType; 4], [CellType; 4])>,  // (pattern, result)，CPU 真源
    useful_size: u32,   // rules.len() * 2
    next_po2: u32,      // 严格大于 useful_size 的最小 2 的幂
}
```

`rules` 字段是规则的唯一真理来源（source of truth），`to_textures` 每帧不需要重算——实际只在 `Render::new` 上传一次（`lib.rs:160-161`）；`num_rules()`/`texture_len()` 每帧以 uniform 传入（`lib.rs:210-211`）。

### 6.3 `Render` 与帧缓冲

```rust
// src/lib.rs:120-136（节选）
pub struct Render {
    pipeline: Pipeline, rules: Rules, mesh: Mesh, brush: BrushStroke,
    display_shader: Program, update_shader: Program, copy_shader: Program,
    display_fb: EmptyFramebuffer,
    state_fb: ColorFramebuffer, temp_fb: ColorFramebuffer,
    patterns_texture: UploadedTexture, rules_texture: UploadedTexture,
    color_texture: UploadedTexture,
    dimensions: [f32; 2],
}
```

- `state_fb` 与 `temp_fb` 同为 `ColorFramebuffer`，各挂一张 `[w,h]` 浮点 RGBA 纹理，构成乒乓对；`display_fb` 是 `EmptyFramebuffer`，视口为画布像素尺寸（`lib.rs:155-168`）。
- `temp_fb` 的初始内容来自 `Field::new(w,h, |_| Empty).bytes()`（`lib.rs:147,167`）；`state_fb` 先以 `None` 上传空纹理（`lib.rs:163-165`），第一帧由 update pass 填充。
- `Render::new` 把 `mesh`、三个 `Program`、所有纹理与 FBO 全塞进一个 WASM 对象，由 wasm-bindgen 在 JS 侧持有句柄（`#[wasm_bindgen] impl Render`，`lib.rs:138-190`）。

### 6.4 CPU 参考 `Field`（测试专用）

`field.rs:1-2,39-152` 全部在 `#[cfg(test)]` 下，包括 `grid_idx`、`encodde_neighborhood`（源码拼写如此）、`get_idx_clamp`、`step`。`Field::step` 对每个格按 `grid_idx` 取 2×2 邻域、查 `Rules::rules`、把结果的 `gid-1` 列写进 `new_values`，再整体替换（`field.rs:126-151`）；这是双缓冲的“全同步”更新，等价于 GPU 一帧。测试覆盖：`test_grid_idx`、`test_rules_invariant`（四沙不变）、`test_encode_nh`、`test_encode_nh_small_field`、`test_step`（`field.rs:191-278`）。

### 6.5 核心数据结构字段表

**(1) `CellType`（`src/cell.rs:8-15`，`wasm_bindgen` 导出枚举，Rust 默认判别式，`Copy`；CPU 侧存于 `Vec<CellType>`，GPU 侧编码为 `f32`）**

| 变体 | 判别式 idx | `pack_rgba()` 的 R 值 `(idx+0.5)/3` | 颜色（`color()`，`cell.rs:34-42`） | 备注 |
|---|---|---|---|---|
| `Empty` | 0 | 0.166667 | `[0,0,0,1]` 黑 | 初始场填充值 |
| `Water`（注释掉） | — | — | `[103/255,133/255,193/255,1]` | `cell.rs:12,39`，残留 |
| `Sand` | 1 | 0.5 | `[168/255,134/255,42/255,1]` 沙黄 | 唯一会动的物质 |
| `Wall` | 2 | 0.833333 | `[148/255,148/255,148/255,1]` 灰 | 初始顶行/边界用 |

`pack_rgba()` 的 G/B/A 恒为 0（`cell.rs:31`）。注意实现每次调用都跑两遍 `Self::iter()`（`take_while(...).count()` 与 `.len()`，`cell.rs:30-31`），在初始化上传时无足轻重，但属于可缓存的重复计算 `[归纳]`。

**(2) `Rules`（`src/rules.rs:7-11`，CPU 侧 AoS，仅初始化时构造一次）**

| 字段 | 类型 | 语义 | 内存/规模 |
|---|---|---|---|
| `rules` | `Vec<([CellType; 4], [CellType; 4])>` | 规则真源：`(pattern, result)`，`pattern` 按 `p0,p1,p2,p3`（上左、上右、下左、下右） | 18 条 × 8 个枚举；若枚举占 1 字节约 144 B（实际布局以编译器为准）`[推断]` |
| `useful_size` | `u32` | `rules.len()*2`，有效 texel 数（每条规则占每行 2 texel） | 36 |
| `next_po2` | `u32` | 严格大于 `useful_size` 的最小 2 的幂，规则纹理宽度 | 64 |

**(3) `Field`（`src/field.rs:6-10`，`#[cfg(test)]` CPU 参考，AoS `Vec<CellType>`；`width/height` 为 `usize`）**

| 字段 | 类型 | 语义 | 布局细节 |
|---|---|---|---|
| `width` | `usize` | 列数 | 与 GPU 纹理宽一致 |
| `height` | `usize` | 含顶部 `Wall` 填充行的总行数 | GPU 纹理高同值 |
| `values` | `Vec<CellType>` | 行主序（row-major）单元数组 | 长度 `width*(height-1)`（`field.rs:16`），不含填充行；`bytes()` 前置 `width` 个 `Wall` 后长度 `width*height`（`field.rs:27-34`） |

**(4) `BrushStroke`（`src/lib.rs:77-83`，`#[wasm_bindgen]`，JS 侧持句柄；`Render::brush` 内嵌）**

| 字段 | 类型 | 语义 | 默认值（`lib.rs:109-118`）/ 运行时 |
|---|---|---|---|
| `x` | `f32` | 画笔圆心 UV x（0..1，自左向右） | `0.` |
| `y` | `f32` | 画笔圆心 UV y（0..1，GL 自下而上） | `0.` |
| `color` | `CellType` | 绘制颜色/类型 | `CellType::Sand` |
| `radius` | `f32` | 半径（以 x 方向“格”为单位再除以 `field_size.x`） | `0.`；拖动时 `index.js:46` 设 10，抬起设 0（`index.js:50`） |

**(5) `Render`（`src/lib.rs:120-136`，`#[wasm_bindgen]`，全局单实例）**

| 字段 | 类型 | 语义/生命周期 | 关键行 |
|---|---|---|---|
| `pipeline` | `gl::Pipeline` | glsmrs 绘制封装 | 172, 231 |
| `rules` | `Rules` | 规则真源与 size 元数据 | 160 |
| `mesh` | `gl::Mesh` | 单位四边形（4 顶点 + 6 索引，`make_quad`） | 28-34, 69-75 |
| `brush` | `BrushStroke` | 交互状态 | 178 |
| `display_shader` / `update_shader` / `copy_shader` | `gl::Program` | 三个片元程序（共用 `dummy.vert`） | 42-67, 151-153 |
| `display_fb` | `EmptyFramebuffer` | 默认帧缓冲代理，视口 = 画布像素 | 155-156 |
| `state_fb` | `ColorFramebuffer` | 最新状态（display 与 copy 的输入） | 165 |
| `temp_fb` | `ColorFramebuffer` | 上一状态（update 的输入，copy 的目标） | 167-168 |
| `patterns_texture` / `rules_texture` | `UploadedTexture` | 规则/图案纹理 `[64,2]` FLOAT RGBA | 161, 185-186 |
| `color_texture` | `UploadedTexture` | 调色板 `[3,1]` FLOAT RGBA | 170, 187 |
| `dimensions` | `[f32; 2]` | `[w, h]`，作为 `field_size` uniform | 188, 224 |

### 6.6 纹理/帧缓冲布局与显存估算

| GPU 资源 | 尺寸（texel） | 格式 | 每 texel | 当前（假设 800×450 格） | 4K 场（3840×2160 格）`[推断]` |
|---|---|---|---|---|---|
| `state_fb` 颜色槽 | `w × h` | RGBA FLOAT | 16 B | 5.76 MB | 132.7 MB |
| `temp_fb` 颜色槽 | `w × h` | RGBA FLOAT | 16 B | 5.76 MB | 132.7 MB |
| `patterns_texture` | `next_po2 × 2` = 64×2 | RGBA FLOAT | 16 B | 2 KB | 同左（与场大小无关） |
| `rules_texture` | 64×2 | RGBA FLOAT | 16 B | 2 KB | 同左 |
| `color_texture` | `3 × 1` | RGBA FLOAT | 16 B | 48 B | 同左 |

推理：单张 `w×h` RGBA FLOAT 纹理占 `16·w·h` 字节；乒乓两张即 `32·w·h` 字节。`docs` 预览中的“2K/4K”（`text:43`）若指 3840×2160 格，则仅两张状态纹理就约 265 MB 显存，再加上显示帧缓冲与驱动开销，对移动端（README 提到 iPhone 6，`README.md:47`）不现实；更可能“4K”指**显示画布**为 4K 而格数按 50 格/英寸换算后约 1500×800 级（约 38 MB），这与 `www/index.js:11-14` 的格数换算一致 `[归纳]`。规则纹理大小与物质种类呈**线性**（`2×R` 向上取 2 的幂），并非 README 字面所说的指数；但可编写规则的空间是 `|CellType|^4`，随物质种类四次方增长（§12）。

## 7. 架构范式与解耦机制

- **范式**：极小规模“函数式 map 思维 + 数据驱动规则表 + 薄命令式宿主壳”。没有 ECS、没有 Actor、没有事件总线。
  - 数据驱动：规则是数据（`Vec<([CellType;4],[CellType;4])>`），由 `with_symmetry` 派生、打包成纹理让着色器解释执行——**新增沙规则只改 `Rules::new` 里的数组，不改着色器**（`rules.rs:23-52`）。
  - 着色器即函数：作者在 `text:30-33` 明确把 fragment shader 理解为“对 2D 纹理数组的并行 `map`”，`compute.frag` 的结构确实是一个纯函数 `(field, patterns, rules, time_step, brush) → field'`，没有任何累积可变全局状态（`time_step` 的相位是输入参数）。
  - 渲染解耦：state 更新逻辑与展示逻辑分离在两个着色器，`display.frag` 可独立改配色/噪声（`README.md:43`；`display.frag:12-17`）。
- **解耦边界**：
  - JS↔Rust 边界极薄：只暴露 `Render` 构造、`frame(time_step, update)`、三个画笔 setter 与 `color_hex`/`CellType`（`lib.rs:138-270`，`cell.rs:8-26`）。JS 不接触任何 GL 对象。
  - Rust↔GLSL 边界是字符串 include（`include_str!("../shaders/*.frag")`，`lib.rs:42-67`）加一套按名字字符串查表的 uniform `HashMap`（`lib.rs:209-229`）。**uniform 名称是隐式契约**，没有类型检查：Rust 侧写错名字或着色器改名会在运行时报错/静默失效 `[归纳]`。
  - 规则↔着色器边界是纹理布局契约：图案 texel 顺序 `(p0,p1)` 在行 1、`(p2,p3)` 在行 2，结果同偏移（`rules.rs:87-118` 与 `compute.frag:199-221` 必须严格一致）。这一契约没有文档化之外的校验（除一个 `test_rules_invariant`），是移植时最容易踩错的地方。
- **为何没有“系统爆炸”**：总共只有 1 个通用更新 pass，所有物质共用同一套规则表与同一循环；代价是无法表达“每种物质不同的更新阶段/速度/随机性”，见 §12。

## 8. 性能优化、并发与 GPU

### 8.1 已采用的优化

1. **GPU 数据并行**：每个片元独立算一格，`w×h` 格同时更新；单步时间与格数近似线性而非与规则/格数平方相关（`README.md:5,15`；`text:30-37`）。
2. **块元胞自动机消除读写冲突**：2×2 块划分使读写依赖在块内封闭、块间不相交，因此无需原子、无需“双缓冲 + 顺序裁决”以外的机制（§3.4）。每格每步 4 次邻域采样即可自洽，避免传统顺序 CA 的串行依赖 `[归纳]`。
3. **规则纹理化**：规则与图案常驻纹理（GPU 缓存友好），匹配是内存访问而非分支代码；且只用一次上传。
4. **只读场地双缓冲 + 全屏 draw**：唯一同步点是每帧的 3 次 FBO 切换（`lib.rs:231-266`）；没有 CPU↔GPU 回读（`readPixels` 完全未用）。
5. **模拟/显示分辨率解耦**：模拟 `mWidth≈CSS 宽(in)×50 格/英寸`（`index.js:11-14`，即约 2 个物理像素一格），显示按画布物理像素放大；`fps=120` 限频避免无意义高频步进（`index.js:15`）。
6. **规则顺序**：高频规则排在前面，匹配即 `return`（`compute.frag:211-221`），天然有短路收益；源码注释 “Another room for optimization is here”（`README.md:41`）。

### 8.2 GPU 相对 CPU 的收益与源码自述

- `text:10-22`：纯 JS 约 100×100，WASM 约 300×300，GPU 方案“可扩展到 2K 甚至 4K（若显存足够）”（`text:43`），在 iPhone 6 上也能跑（`README.md:47`）。这些是**作者自述，本仓库没有基准测试代码或实测数据**，不能当作已复现结论。
- 从负载估算：以 800×450 格 ≈ 36 万格、60 fps 计，每帧 update pass 约 `36 万 × (4 + 平均图案采样~10..30 + 1)` ≈ 500 万～1200 万次纹理访问 `[推断]`，对桌面/中端移动 GPU 属轻负载；真正瓶颈在“每格线性扫描规则”和“每帧一次多余 copy pass”。当格数到 2K×1K=200 万格时，每帧采样量升到 3～7 亿次，瓶颈转为带宽与规则扫描 `[推断]`。

### 8.3 未采用但值得注意的优化空间（源码/TODO 提示或可推断）

- **消除 copy pass**：交换 `state_fb`/`temp_fb` 角色即可（§2.2）`[归纳]`。
- **跳过空块/活性块**：当前全屏无差别更新，即使 90% 是空场也要扫完每格每条规则 `[归纳]`；没有 mipmap、tile 标记或间接绘制。
- **规则分层/索引**：规则扫描是线性的；注释提到“matching in hierarchy”（`README.md:47`）。可用哈希或基于物质类型的子表（GLSL ES 1.0 无动态索引常量数组，限制较大）。
- **纹理压缩/多字段打包**：每格 4 通道只用 1 通道（§3.2）。
- **uniform 传递开销**：`Render::frame` 每次调用都新建两个 `HashMap` 与 `Vec`（`lib.rs:209-243`），在 WASM 里是每帧的堆分配；可预分配或改用固定槽位 `[归纳]`。
- **常量循环上界 512**：受 WebGL 1.0 限制；迁到 WebGL 2 / WebGPU（compute shader、storage buffer、动态循环、整数 ID）可直接解除。

### 8.4 并发与确定性

- 并行只存在于 GPU 内部；CPU 侧单线程（WASM 无 worker）。JS 只负责调度与输入。
- **确定性**：在当前规则下，`float` 相等比较 + 固定的每格独立计算，理论上 GPU 各片元无数据竞争，同一 GPU 上结果可复现；但**跨 GPU/驱动不保证**：依赖浮点纹理格式支持、过滤模式、坐标舍入以及 `pattern == nh` 的精确相等，且 `display.frag` 的噪声用 `sin` 哈希（仅视觉）。因此不适合做“确定性回放/联机同步” `[推断]`。

### 8.5 每帧工作量与带宽估算表

设场地为 `W×H` 格、规则数 `R=18`、画布显示像素 `C`：

| pass | 每片元纹理采样（最坏/典型） | 每片元写出 | 备注 |
|---|---|---|---|
| update | 4（场地邻域）+ 4R=72（无匹配时扫完）/ 典型 4+4·k（k 为命中规则序号） + 1（结果） | 1 texel | `compute.frag:169-172,194-221` |
| copy | 1 | 1 texel | `copy.frag:8`，“多余的一遍”（§2.2） |
| display | 2（state + 调色板） | 1 像素 | 按画布分辨率 `C`，非 `W×H` |
| **合计（状态纹理访问）** | 约 `(5 + 4k)·W·H` 读 + `2·W·H` 写 | — | 每帧 |

以 `W×H=800×450=36 万格`、平均命中在第 6 条规则（`k≈6`）估算：update 读约 `(5+24)×36万≈1040 万` texel，写出 36 万；copy 读 36 万写 36 万。按 RGBA FLOAT 16 B/texel 计，总流量约 `(10.4M+0.36M+0.36M)×16 B ≈ 178 MB/帧`，60 fps 下约 **10.7 GB/s**，对桌面 GPU 的纹理缓存/显存带宽很轻松，但对移动 GPU 已接近中等负载 `[推断]`（未计纹理缓存命中与硬件压缩，实际会低很多）。若所有格都是规则未覆盖的“满沙块”（`k=18`），单帧读流量升至约 `(5+72)×36万×16 B ≈ 444 MB`，60 fps 约 26.6 GB/s，是同一场景 2.5 倍；这说明了“规则顺序 + 未匹配走完全表”是主要成本变量。如果把场扩大到 2048×1024（210 万格），带宽相应放大 5.8 倍，约 62–154 GB/s，已到中端独显极限；此时若无空块跳过/分层规则，帧率会明显下降 `[归纳]`。以上均为算术估算，仓库无基准代码，切勿当作实测数据（见 §14）。

## 9. 存档、序列化、数据驱动与 Mod

- **存档/序列化**：不适用——没有存档、没有状态导出/导入 API（`Render` 只暴露 `frame` 与画笔操作，`lib.rs:139-270`）；状态只活在 GPU 纹理里，没有 `readPixels` 回读路径。
- **规则数据驱动程度**：规则是 Rust 源码里的 `vec!` 常量（`rules.rs:24-52`），编译进 WASM；不是 JSON/脚本外部配置，不存在热加载或 Mod 钩子。但结构上“规则 = (pattern, result) 数据 + 纹理打包”已经具备把 `Rules::new` 换成解析外部数据的最小改造点（字段只有 4+4 个枚举）`[归纳]`。
- **版本迁移**：无。
- **可确定性/回放**：`time_step` 相位是唯一的隐式状态，规则表静态，理论上只需保存初始场即可重放；但无回读手段、跨平台确定性存疑（§8.4）。

## 10. 表现层与交互/网络

### 10.1 展示着色器

`shaders/display.frag:8-24`：

```glsl
float rand(vec2 co){ return fract(sin(dot(co, vec2(12.9898, 78.233))) * 43758.5453); }
vec4 cell_color(vec4 pixel) {
    vec2 color_uv = vec2(pixel.r, 0);
    vec4 color = texture2D(color_texture, color_uv);
    float scale = mix(0.7, 0.9, rand(frag_uv));
    return vec4(scale * color.rgb, 1.);
}
void main() {
    vec4 pixel = texture2D(field, vec2(frag_uv.x, frag_uv.y));
    gl_FragColor = cell_color(pixel);
}
```

- 颜色查表用 `pixel.r`（类型编码）→ 调色板纹理（§3.2）。
- `scale = mix(0.7, 0.9, rand(frag_uv))` 给每个**屏幕片元**（非每格）加 0.7–0.9 的静态明度噪点，形成沙粒质感；噪声在 `frag_uv` 上固定，不会闪烁 `[归纳]`。由于 `display_fb` 是画布分辨率，放大后同一格内多个像素各取不同 `rand`，纹理更细。
- 展示完全只读 `state_fb`，与模拟解耦；可独立换配色/换渲染风格。

### 10.2 交互

- **画布与格数**：`index.js:4-17` 用 `canvas.getBoundingClientRect()` 设定 canvas 像素尺寸，然后按 `cellsPerInch = 50`、`ppi = devicePixelRatio * 96` 计算 `mWidth/mHeight`（CSS 英寸 × 50 格）。这是“物理尺寸→格数”的缩放策略，保证不同屏幕的“沙粒大小”一致。
- **画笔**：ZingTouch 的 `Pan` 手势绑定在画布上（`index.js:9,34-50`）；把 `clientX/Y` 归一化为 `[0,1]`，y 翻转成 GL 自下而上坐标（`index.js:40-44`）；拖动中 `brush_change_radius(10)`、`brush_move_to`，`pan.end` 时 `brush_change_radius(0)`（`index.js:46-50`）。**画笔位置是每帧渲染时读取的 uniform**（`lib.rs:217-223`），不是事件队列，因此快速拖动只在最后一帧位置生效（点采样而非轨迹插值）`[归纳]`。
- **调色板 UI**：JS 遍历 `sor.CellType` 的非数字键动态生成色块按钮（`index.js:52-80`），颜色来自 `sor.color_hex(...)`；点击后 `r.brush_change_color(sor.CellType[e])`。
- **播放/暂停、录屏**：`index.js:83-98` 切换 `update` 并改 SVG 图标；`index.js:100-137` 用 `canvas.captureStream(25)` + `MediaRecorder` 录 `webm` 下载。均属演示辅助。
- **调试/错误**：`console_error_panic_hook::set_once()`（`lib.rs:141`）把 Rust panic 打到控制台；`log!` 宏（`lib.rs:36-40`）备而少用；`frame` 返回 `Result<(), String>`，但 JS 调用 `r.frame(timeStep, update)` 未检查返回值（`index.js:145`），出错会成为未捕获异常 `[归纳]`。作者在 `text:39-40` 自述 GPU 调试困难：不能 `println`、不能暂停，只能“条件满足时把像素染某色”，且非常慢。

### 10.3 网络/多人

**不适用**：无网络、无同步、无预测回滚。

### 10.4 `docs/` 预构建产物与 `www/` 源码的漂移

- `docs/index.html:46-51` 只有 `play`/`pause` 两个 SVG 图标；而 `www/index.html:46-51` 是 `record`/`play-pause` 两个组合 SVG。说明 `docs/` 是较早一次 `make package` 构建的部署产物，没有随最新源码重打包 `[归纳]`。
- `docs/a560b05bf8c214a22e8e.module.wasm` 约 92 KB，与 `Cargo.toml:37-39` 的 `lto = true, opt-level = 's'` 体积优化目标一致。
- `www/webpack.config.js:5-18`：入口 `bootstrap.js`，输出到 `../docs`，开发服务器 `0.0.0.0:8888`，`disableHostCheck: true`；`package.json:10` 通过 `file:../pkg` 依赖 `wasm-pack build` 的产物；`Makefile:1-15` 提供 `wasm/build/serve/test/package`。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 前提立场：`sands-of-rust` 证明的是“GPU 块 CA 适合**大规模、规则简单、局部、视觉型**的场物理”；WorldBox-like 的主体（格子、生物、国家、历史、存档）仍应在 CPU 侧以可序列化、可确定的数据结构为主。下列按 Must/Should/Nice 分组。

### Must

1. **块元胞自动机 + 步进网格（Stepping Grid）作为 GPU 物理层的更新范式** — 为什么：把有方向依赖的落沙/水流变成块内封闭变换，天然并行、无原子竞争、无顺序重排；四相位轮换块锚点奇偶类，避免颗粒卡在 2×2 边界并允许对角流动。落地要点：2×2 块按 (row%2, col%2) 定义 `gid∈{1..4}`，`timedGridIndex` 按 `t%4` 做 4 种置换（`compute.frag:72-122`）；每格只取自己所在块的结果列。来源锚点：`shaders/compute.frag:72-122,124-175,228-242`、`src/rules.rs:14-61`。适配代价：低（若做沙/水/岩浆/蒸汽等视觉物理层）；需用整数/位运算替代浮点相等。
2. **2×2 图案规则表 + 自动镜像生成** — 为什么：规则写成 `4 元组→4 元组` 的数据，作者手写 9 条得 18 条，维护成本低；镜像规则自动生成避免成对出错。落地要点：`with_symmetry` 生成 `(p1,p0,p3,p2)→(r1,r0,r3,r2)`；规则上传到纹理，匹配结果同偏移存储。来源锚点：`src/rules.rs:14-61,87-118`、`shaders/compute.frag:189-226`。适配代价：低；但规则数上限（WebGL1 下 ~255）和线性扫描成本需用 WebGL2 纹理数组/哈希/按需规则子集规避。
3. **模拟分辨率与显示分辨率解耦** — 为什么：模拟用粗网格（如 50 格/英寸≈2 物理像素一格）保证性能，显示按画布全分辨率放大并叠加程序化颗粒噪声；UI 呈现与更新逻辑彻底分离。落地要点：两张 FBO 视口分别 `Viewport::new(w,h)` 与 `Viewport::new(canvas.w, canvas.h)`；display shader 只读状态纹理。来源锚点：`src/lib.rs:155-168,252-266`、`shaders/display.frag:12-24`、`www/index.js:11-17`。适配代价：低。
4. **CPU / GPU 分层：实体、宏观与存档留在 CPU，局部物理层放 GPU** — 为什么：该项目的 `Render` 只暴露 `frame` 与画笔，没有回读、没有实体、没有存档接口；GPU 纹理状态难以参与 AI 查询、任务调度、存档与确定性回放。落地要点：CPU 侧保留权威瓦片/实体网格，GPU 仅作为“像素级沙水层”或“装饰性物理层”的从属数据；需要交互时只上传小块差异（画笔式 uniform 或多张小纹理），需要回读时再做 `readPixels`/storage buffer。来源锚点：`src/lib.rs:120-270`（暴露面）、`shaders/compute.frag:27-44`（uniform 画笔通道）。适配代价：中（需要设计 CPU↔GPU 同步协议）。
5. **先用 CPU 参考实现 + 单测校准规则，再移植到着色器** — 为什么：作者在 `text:42` 自述“不得不写一个 Rust 参考实现来对照 GLSL”，因为 GPU 无法断点/打印（`text:39-40`）；`src/field.rs` 的 `grid_idx/encodde_neighborhood/step` 与 5 个单测即此产物。落地要点：在 Rust/TS 测试里用与着色器相同的规则表与相位函数生成小场 golden 输出；移植时逐行核对坐标/行序/偏移约定（本次已发现 CPU 两相位 vs GPU 四相位、`gid=1` 的 right 偏移注释与 CPU 方向不一致）。来源锚点：`src/field.rs:40-151,191-278`、`text:39-43`。适配代价：低。
6. **规则/类型/调色板单一真源，UI 从枚举自动生成** — 为什么：`CellType` 枚举同时驱动打包编码、规则表、颜色纹理和 JS 调色板 UI（`cell.rs:8-48`、`index.js:57-80`）；新增物质时不会漏改。落地要点：类型表 + 每类型颜色 + `(idx+0.5)/n` 编码；display shader 只读编码查颜色。来源锚点：`src/cell.rs:8-48`、`shaders/display.frag:12-17`。适配代价：低。

### Should

7. **去除多余 copy pass：直接交换乒乓 FBO** — 每帧省一次全场“读状态→写另一缓冲”（`lib.rs:238-250`）。落地要点：维护 `latest`/`previous` 两个 FBO 句柄，update 写 `previous` 读 `latest`，显示读新 `latest`，每帧交换。适配代价：低。
8. **选 WebGL2 / WebGPU 而非 WebGL1 片元着色器** — 为什么：WebGL1/GLSL ES 1.00 强制常量循环上界（`compute.frag:20-21,192`）导致规则数被硬编码 `MAX_RULES_TEXTURE_SIZE=512` 限制；且浮点 FBO 需要扩展支持（代码未见显式启用，`[推断]` 由 glsmrs 处理）。WebGL2 可动态循环、`texelFetch`、整数纹理；WebGPU compute shader 可进一步使用 storage buffer、workgroup 共享内存与原子。适配代价：中。
9. **用“活性块/脏标记/稀疏调度”替代全屏无差别更新** — 为什么：当前每次步进对全图每格都做 4 次邻域采样和规则扫描，空场也照算（`compute.frag:189-226`）；WorldBox-like 世界多为静态，CPU 早退/分块脏标记收益远大于 GPU。若保留 GPU 路径，可把网格分块、仅对活跃块发 draw call（间接绘制/多矩形）。适配代价：中。
10. **数据驱动规则外部化（JSON/脚本/AOT 代码生成）与规则宏** — 作者自述“手写 GLSL 规则不有趣，需要宏生成规则”（`text:48`、`README.md:47`）。落地要点：规则改由数据文件描述并做构建期校验（镜像配对、冲突检测、固定点检查）；着色器只做通用查表。适配代价：中。
11. **整数 ID + 精确匹配，避免浮点相等与纹理过滤依赖** — 当前 `pattern == nh` 依赖精确浮点相等及 `NEAREST` 采样 `[推断]`；迁移时用 `R8UI/R32UI` 纹理 + `texelFetch`（WebGL2）或 storage buffer。适配代价：低。
12. **每格多通道打包多字段** — 当前 RGBA 只用 R 通道（`cell.rs:29-32`）；可把 4 个“层”（如类型、温度、压力、年龄/速度）压进 4 通道，或在同一张纹理里放多物质类型。适配代价：低–中。

### Nice

13. **步进网格的“噪声/随机”扩展**：当前所有格完全确定性，导致沙堆形态过于规则；可在规则中引入基于哈希的打破平局（如左/右滑的随机选择），注意并行下要保证对称性不破坏块一致性 `[推断]`。
14. **GPU 物理层与视觉粒子层分离**：本方只把沙画成色块 + 屏幕噪声；若追求 Noita 风格，可把显示 pass 换成元胞边界追踪/法线光照/材质纹理，而 update 逻辑不变（`display.frag` 完全可替换）。
15. **帧时间与相位用整数同步**：`timeStep` 用 `u32`/`& 3` 而非累加 `f32` uniform（`index.js:147`、`lib.rs:225`、`compute.frag:74`），避免长时运行精度退化。

## 12. 避坑、失败教训与未竟之处

1. **仓库不可独立构建**：`Cargo.toml:17` 依赖 `../glsmrs` 路径，该 crate 不在本仓库且 README 说明依赖作者未发布改动（`README.md:70`）。复刻时只能“读思想”，不能直接 `cargo build`；所有关于 GL 资源创建细节（浮点纹理扩展、wrap/filter 模式、FBO 完整性）在本仓库**不可见**。
2. **规则数硬上限与线性扫描成本**：`MAX_RULES_TEXTURE_SIZE=512` + 每轮 `i+=2` → 最多约 255 条规则（§3.4）；每格每步最坏 72+ 次图案采样。README 称“规则编码为纹理后纹理尺寸随物质种类指数增长”（`README.md:47`），严格说本实现纹理宽度是 `2×R` 取下一个 2 的幂（**线性**），真正“爆炸”的是 `|类型|^4` 种可能的 2×2 图案带来的规则编写与覆盖压力，以及 po2 取整浪费 `[归纳]`。不要把它当成“能轻松支持几十种物质”的架构。
3. **CPU 参考实现与 GPU 着色器不一致**：`field.rs:40-61` 是 2 相位（`t%2`），`compute.frag:72-122` 是 4 相位；`field.rs:84` 与 `compute.frag:140,146` 的左右方向/注释存在矛盾（§3.5）。`cargo test` 通过不等于着色器正确；移植时不可拿这套测试当 oracle。
4. **`Field::new` 的 `h-1` 怪癖**：`field.rs:16` 构造 `width*(height-1)` 个值，`bytes()` 再前置 `width` 个 `Wall`（`field.rs:27-34`）；而 `Render::new` 用同一 `h` 作为纹理高度与视口高度（`lib.rs:147,158,163`）。这导致 CPU `Field` 的坐标语义与 GPU 差一行，且若 `h==0` 会下溢 `[推断]`。初始状态上传后那条 `Wall` 行究竟落在画面顶还是底，取决于 glsmrs 上传是否翻转行，仓库内无法确认。
5. **浮点纹理依赖**：`InternalFormat(GL::FLOAT)` 渲染目标（`lib.rs:164-165,167`）在 WebGL 1.0 需要 `WEBGL_color_buffer_float`/`EXT_color_buffer_float` 与 `OES_texture_float` 类扩展；代码未见检查扩展可用性（`[推断]` 由 glsmrs 内部启用或未处理），在不支持的设备上会创建失败或得到不完整 FBO，而 JS 侧 `sor.Render.new(...)` 没有 try/catch（`index.js:17`）。
6. **浮点相等匹配脆弱**：`pattern == nh`（`compute.frag:211`）要求图案纹理与场地纹理在所有位级上一致；若某平台/驱动对 `RGBA FLOAT` 默认过滤不是 `NEAREST`（例如 `LINEAR` 在 texel 中心仍精确，但一旦 `frag_uv` 因插值或分辨率不匹配偏离中心就会混色），匹配会静默失败并退化为恒等（`compute.frag:225`），表现为“沙突然不动”。这是移植时最先应替换为整数纹理的地方。
7. **`timeStep` 浮点累加精度**：见 §2.1；长期运行后相位错乱风险。
8. **规则表含 `[0,0,0,0]` 填充**：`rules.rs:88-90` 填充值为零向量，对应编码 `0` 而非任何合法 `CellType`（合法最小是 `0.5/3≈0.1667`）。由于循环上界用 `num_rules` 控制，正常不会匹配到填充；但若 `num_rules` 传错（如传入 `texture_len()`），填充可能被误当“空格图案”匹配。
9. **画笔覆盖的语义副作用**：画笔在 `texture(uv, offset)` 里对 4 个邻域采样一视同仁地覆盖（`compute.frag:37-44`），使被涂格“看不见”周围已有沙子；急涂时可能把正在下落的沙瞬间替换/重置。作为演示无妨，作为游戏笔刷会与玩家预期冲突 `[归纳]`。
10. **每帧 HashMap 分配、`frame` 返回值未检查、`docs/` 与 `www/` 漂移、无许可证**：见 §8.3、§10.2、§10.4、§0。均属工程化欠债。
11. **`encode` 闭包只拿 `idx` 不拿 `(x,y)`**：`Field::new` 的签名是 `fill: impl Fn(usize) -> CellType`（`field.rs:13`），测试 `test_encode_nh` 只能自己把 `idx` 换算成 `(x,y)`（`field.rs:184-189,216-225`）。对一个二维场而言这是 API 设计缺陷，移植时应传 `(x,y)` 或 `(col,row)` `[归纳]`。
12. **`Field::step` 混入调试输出**：`step` 在规则结果变化时 `println!("gid=... -> ...")`（`field.rs:144-146`），并且测试 `test_step` 也大量 `println!`（`field.rs:266-272`）；说明该参考实现从设计就是一次性对齐工具，而非可维护的参考模型（与 `text:42` 自述吻合）。不要把它当可复用库。
13. **`Rules::to_textures` 中的无谓 `clone`**：`rules.iter().map(|(p, _)| p.clone())` 与 `(|(_, r)| r.clone())`（`rules.rs:72-73`）对 `[CellType; 4]`（`Copy` 数组）调用 `clone`，只是风格问题，不影响正确性 `[归纳]`；类似地 `Field::step` 每步 `values.clone()` 是 O(w·h) 拷贝（`field.rs:129`），参考实现本可双缓冲复用。
14. **着色器内的 TODO 与未完成优化**：`compute.frag:20`（`MAX_RULES_TEXTURE_SIZE` 需随规则数调整）、`compute.frag:135`（`// todo: time-based shifting`，邻域偏移未做时间移位，改由 `timedGridIndex` 置换 `gid` 间接实现）、`compute.frag:224`（`// todo: check`，未匹配回退路径）；以及 `README.md:41` “Another room for optimization is here”、`README.md:47` 希望做层级匹配。这些是作者明示的未竟之处，也是移植时的改造清单。
15. **`Field::new` 的 `height-1` 与 `Render` 的 `h` 同值不同义**：`Render::new` 中 `Field::new(w, h, ...)` 用 `h` 生成 `w*(h-1)` 行数据（`lib.rs:147`、`field.rs:16`），而纹理/视口用 `w×h`（`lib.rs:158,163`），靠 `bytes()` 前置一行 `Wall` 才凑齐 `w*h` 个 texel（`field.rs:27-34`）。如果未来把 `Field` 用于运行期导出/导入，必须明确这 1 行的偏移，否则会整体错行 `[归纳]`。
16. **JavaScript 侧的两个小 bug 倾向**：`play_pause` 回调里 `let pp = play_pause.getElementById('pp')`（`index.js:92`），`Element.getElementById` 并不存在（标准是 `document.getElementById`；SVG 元素继承自 `Element`，没有该方法），点击播放/暂停时该行会抛 `TypeError`，`update` 已被翻转但图标不更新 `[推断]`（未运行验证，属静态读码结论）；同样 `record.getElementById('cc')`（`index.js:107`）与 `record.getElementById('pp')` 写法一致，说明作者依赖了某处非标准行为或此路径未在浏览器实测。同类问题还有 `index.js:144` 比较 `cum > 1000/fps` 后 `cum = 0` 丢弃余量。
17. **`docs` 下的 `index.html` 引用的是旧版 UI（`play`/`pause` 两个 SVG）**，而 `www/index.html:46-51` 已改成 `record`/`play-pause`；`Makefile:13-15` 的 `package` 才会重建 `docs`，说明仓库所带演示页面落后于源码（§10.4）。
18. **“不要照抄”清单**：浮点色值编码 + 浮点相等匹配；常量 512 的规则循环；update 后跟一个 copy pass；所有物质混在单一全局规则表且无裁剪；`Field::new` 的 `h-1` 语义；把 `timeStep` 以累加浮点传 uniform；无读回/无存档的单对象 `Render` 设计。

## 13. 关键源码导读路径

1. `README.md:3-5,11-47` — 项目定位、BCA 思路、步进网格四步说明、规则纹理化与已知限制（仅作概览，不将宣传语当结论）。
2. `text:10-43` — 作者自述：Elm→WASM→GPU 的性能动机、发现 Falling Turnip、片元着色器=并行 map、无调试手段、Rust 参考实现；`text:47-50` 是未完成计划。
3. `src/lib.rs:140-190` — `Render::new`：WebGL1 上下文、3 个 program、两张规则纹理、`state_fb`/`temp_fb` 乒乓、初始 `Field` 上传。
4. `src/lib.rs:208-269` — `Render::frame`：三 pass 调度、uniform 清单、画笔 uniform、`update as i32 as f32`。
5. `src/lib.rs:77-118` — `BrushStroke`：最小交互状态对象。
6. `src/cell.rs:8-48` — `CellType` 枚举（含被注释的 `Water`）、`(idx+0.5)/n` 打包、颜色表与调色板纹理、`color_hex` UI 桥。
7. `src/rules.rs:14-61` — 9 条沙规则 + `with_symmetry` 自动镜像、`useful_size`/`next_po2` 计算。
8. `src/rules.rs:87-118` — 规则/图案双纹理的 texel 布局（`p0,p1` 行 1、`p2,p3` 行 2，同偏移存结果）。
9. `shaders/compute.frag:23-44` — `textureOffset` 的 texel 中心采样技巧、`brush` 圆判定、`texture()` 画笔覆盖。
10. `shaders/compute.frag:46-69` — `gridIndex`：UV→格坐标（翻 y）→ 奇偶→`gid 1..4`。
11. `shaders/compute.frag:72-122` — `timedGridIndex`：`t%4` 的四种相位置换（步进网格核心）。
12. `shaders/compute.frag:124-175` — `neighborhood`：四种 `gid` 对应的 4 个邻域偏移，`mat4` 打包。
13. `shaders/compute.frag:177-226` — `vectorId` 取列技巧、`gravityBlackMagic` 规则线性扫描、匹配替换、恒等回退。
14. `shaders/compute.frag:228-242` — `main`：update/暂停两分支。
15. `shaders/display.frag:8-24` — 颜色查表 + 逐像素噪声放大显示。
16. `src/field.rs:40-151` — CPU 参考实现：`grid_idx`（2 相位）、`encodde_neighborhood`、`get_idx_clamp`、`step` 双缓冲同步更新。
17. `src/field.rs:191-278` — 5 个单测（规则不变性、邻域编码、步进示例）。
18. `www/index.js:11-17,139-153` — 格数换算（50 格/英寸、`ppi=dpr*96`）、rAF 限频主循环与 `timeStep` 递增。
19. `www/index.js:34-80` — ZingTouch 平移画笔坐标换算与从枚举自动生成的调色板。
20. `www/webpack.config.js:5-18` + `Makefile:1-15` — 构建/打包/部署（输出到 `docs/`）流程。

## 14. 局限与未验证项

- **外部依赖不可读**：`glsmrs` crate 不在本仓库（`Cargo.toml:17`），因此以下细节未能从源码验证，只能标 `[推断]`：WebGL 1.0 浮点纹理/渲染扩展是否自动启用；纹理 wrap 模式（`CLAMP_TO_EDGE` 还是 `REPEAT`）与过滤模式（`NEAREST`/`LINEAR`）；`upload_rgba` 是否翻转行序；`Pipeline::shade` 是否每 pass 重建状态、是否有额外开销；`Ctx::new` 是否请求 `highp`/处理上下文丢失。
- **无法运行验证**：按纪律未构建、未运行仓库脚本；所有性能数字均来自作者自述（`text:43`、`README.md:47`）或本报告的算术估算（已标 `[推断]`），无实测 FPS、无格数上限实测。
- **规则语义**：9 条规则的行为表格（§3.3）由 `rules.rs:24-52` 直接读码转述；在 4 相位 GPU 实现下某些规则组合是否会出现“沙粒悬空/抖动”未验证（仓库仅有 2 相位 CPU 的 `test_step` 一例）。
- **`docs/` 构建产物**：只读了 `docs/index.html` 与两个 bundle 开头，未反编译 wasm 或比对 bundle 与当前 `src/`，因此 `docs/` 相对源码的滞后程度只确认了 UI 结构差异（`docs/index.html:46-51` vs `www/index.html:46-51`）。
- **`text` 文件**：是草稿性质的自述（含未填的“(diagram)”占位，`text:24,28,35`），不作为代码事实依据，仅用于说明动机。
- **中文写作范围**：`docs/rules-illustration.svg` 与 `docs/stepping-grid.svg` 为示意图，未逐一解析其图形元素（与 README 文字描述一致，信息冗余）。
- **元数据**：git 历史仅 1 个提交，无法判断项目是否曾在其他分支开发过水/更多物质；`Water` 仅在 `cell.rs:12,39` 以注释形式残留。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`www/bootstrap.js:1` 动态 import `www/index.js` → `index.js:4-17` 取 canvas、算格数并 `sor.Render.new(...)` → `src/lib.rs:140-190` 建 WebGL 上下文、编译 3 个程序、上传规则/初始场纹理、建乒乓 FBO → `index.js:153` 启动 `requestAnimationFrame(renderLoop)` → `index.js:144-148` 首次 `cum > 1000/120` 时调 `r.frame(0, true)` → `lib.rs:209-236` 装 uniform 并 `pipeline.shade(update_shader, …, state_fb)` → `compute.frag:228-242` 每片元算出一格写入 `state_fb`。详见 §1.4(A)。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
一帧内严格三段：update 以 `temp_fb` 为唯一输入读旧状态、写 `state_fb`（`lib.rs:223,231-236`）；copy 读 `state_fb` 写 `temp_fb`（`lib.rs:238-250`、`copy.frag:8`）；display 只读 `state_fb` 与 `color_texture` 写画布（`lib.rs:252-266`）。无系统分层、无分频；同一 pass 内各片元互相不可见，相位由 uniform `time_step` 传入（`compute.frag:74,229`）。因此依赖只有“帧内 temp→state→temp 的乒乓顺序”和“`time_step mod 4` 的四相位循环”（§2.2–§2.3）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新增一种**物质**：在 `CellType` 枚举加变体（`src/cell.rs:10-15`），在 `CellType::color` 加颜色分支（`cell.rs:34-42`）；编码分母、调色板长度、JS 调色板自动跟随（`cell.rs:29-48`、`index.js:57-80`）。然后为该物质在 `Rules::new` 增加 2×2 规则（`src/rules.rs:24-52`，镜像自动生成），并检查规则总数是否仍 ≤255（§3.4 常量 512 上界）。无需改着色器与 JS。
- 新增**建筑/物品/事件**：项目没有此类系统或注册表，最小侵入点只能是 `CellType` + 规则表（把建筑当静态 `Wall` 类元胞）；真正需要新系统时必须扩 CPU 侧状态与回读通道（当前完全没有，§9、§11 Must 4）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
不适用：不存在智能体、感知、计划或任务（§4）。最接近“感知→行动”的链路是“指针 Pan 事件 → `brush_move_to/radius`（`index.js:36-50`）→ 下一帧 uniform（`lib.rs:217-223`）→ `brush()` 在着色器里覆盖本格邻域（`compute.frag:27-44`）→ 规则把颜料落下（`compute.frag:236-237`）”。整个“决策”是硬编码的圆内着色，没有状态机或目标。

**(5) 实体如何存储、索引、查找、销毁？**
没有实体。唯一“索引”是纹理坐标：`texel (col,row)` 对应 `uv=(col+0.5)/w,(row+0.5)/h`（§3.5 texel 中心推导）；CPU `Field::get_idx(row,col)=row*width+col`（`field.rs:65-67`）。销毁不存在；画笔只能把格设为某 `CellType`（`compute.frag:27-35` + `cell.rs:29-32`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
无寻路、无空间索引。唯一的“查询”是每片元读自己所在 2×2 块的 4 个邻格（`compute.frag:169-172`）并线性扫描规则纹理（最多 18 条，`compute.frag:194-222`），复杂度 O(1) 邻域 + O(R) 规则，无跨帧缓存（每帧重算，无活性块/脏块，§8.3）。

**(7) 世界如何生成、随机性/种子如何管理？**
没有生成管线：全空场 + 顶部/底部一整行 `Wall` 填充（`lib.rs:147`、`field.rs:27-34`）。没有随机数、没有种子；唯一的“噪声”是 display pass 里基于 `frag_uv` 的确定性哈希 `rand()`（`display.frag:8-10,15`），只影响亮度，不影响模拟。测试里用圆形沙环作为手工初始场（`field.rs:216-225`）。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
没有任何存档/读档/迁移（§9）：`Render` 不暴露导出或回读（`lib.rs:139-270`），状态只在两张 GPU 浮点纹理里；`time_step` 只存在于 JS 局部变量（`index.js:86,147`），规则表编译进 WASM（`rules.rs:24-52`）。因此“一致性”无从谈起；若要加，最小方案是 CPU 侧维护权威格数组 + `readPixels` 或重新上传（§11）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
作者的手段：① 用 BCA + 步进网格把顺序依赖变成可并行块变换（`compute.frag:72-175`、`rules.rs:14-61`）；② 规则纹理化一次上传（`lib.rs:160-161`）；③ 模拟/显示分辨率解耦（`lib.rs:155-168`、`index.js:11-14`）；④ 120 fps 上限避免无谓步进（`index.js:15,144`）；⑤ 规则顺序短路（`compute.frag:211-221`）。剩余瓶颈（证据来自代码结构，无基准）：每格每步 4 次邻域 + 最多 72 次图案采样 + 1 次结果采样（`compute.frag:169-221`），每帧一次多余 copy（`lib.rs:238-250`），无空块/活性块跳过，规则上限 255 条（`compute.frag:20-21,194-197`）。此外作者自述 GPU 调试困难只能用染色法（`text:39-40`）。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **即时涂画类权力**（生成/删除/画墙）：复用画笔 uniform 通道（`lib.rs:217-223`、`compute.frag:27-44`）；可在 JS 增加半径/颜色 setter 或扩展 `CellType`（`cell.rs:10-15`），改 `index.js:52-80` 的 UI 即可，不动模拟内核。
- **规则型新玩法**（新物质/新反应）：只改 `CellType` + `Rules::new`（§3.3、§15(3)），风险是规则数与扫描成本（§3.4）。
- **全局/宏观权力**（天气、事件、统计）：当前架构没有入口——需要新增 CPU 侧场/实体、GPU→CPU 回读（`readPixels` 未实现）或把 uniform 作为全局参数注入着色器（如“重力方向/风”可加一个 vec2 uniform 到 update pass，侵入很小）。最小侵入点是每帧 `Render::frame` 的 uniform 表（`lib.rs:209-229`）与 `compute.frag:3-16` 的声明。
