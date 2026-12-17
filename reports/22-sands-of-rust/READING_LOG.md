# 22-sands-of-rust 逐文件精读台账（READING_LOG）

> 说明：本表记录本次调研对 `repos/22-sands-of-rust` 内每个文件的阅读方式与产出；“全文”指用 Read 工具从头读到尾，“部分”指仅读头部/无法逐行解析的二进制或生成物。统计口径按仓库实际文件，共 27 个非 `.git` 文件。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/lib.rs` | 270 | 全文 | 宿主壳 / GL 资源 / 每帧调度 | ① `Render::new` 建 WebGL1 上下文、3 个 program、规则/调色板/状态纹理与两张乒乓 FBO；② `Render::frame` 每帧固定 update→copy→display 三 pass，uniform 用 `HashMap<&str, UniformData>` 组装；③ 画笔 4 字段经 wasm-bindgen 暴露，`update` 以 `as i32 as f32` 传入 | `lib.rs:28-34`、`lib.rs:140-190`、`lib.rs:208-269`、`lib.rs:77-118` |
| `src/cell.rs` | 49 | 全文 | 数据模型 / 颜色 | ① `CellType {Empty, /*Water*/, Sand, Wall}` 用 `strum::EnumIter` 定序；② `pack_rgba=(idx+0.5)/len` 同时是调色板 texel 中心坐标；③ `color_texture_bytes` 生成 `[len,1]` 浮点调色板，`color_hex` 给 JS UI | `cell.rs:8-15`、`cell.rs:29-32`、`cell.rs:44-48`、`cell.rs:17-26` |
| `src/rules.rs` | 118 | 全文 | 规则表 / 纹理打包 | ① 9 条手写沙规则（沙下落/斜滑/摊平/绕墙）经 `with_symmetry` 自动镜像成 18 条；② `useful_size=rules.len()*2=36`，`next_po2` 是严格大于它的最小 2 的幂=64；③ 双纹理 `[next_po2,2]`：行 1 存 `p0,p1`、行 2 存 `p2,p3`，结果存同偏移，尾部 `[0,0,0,0]` 填充 | `rules.rs:14-21`、`rules.rs:23-61`、`rules.rs:54-58`、`rules.rs:87-118` |
| `src/field.rs` | 278 | 全文 | CPU 参考实现 / 测试 | ① 全部有效逻辑在 `#[cfg(test)]` 下：`grid_idx` 两相位（`t%2`）、`encodde_neighborhood`、`get_idx_clamp`、`Field::step`；② `Field::new` 只分配 `width*(height-1)` 个值，`bytes()` 前置一整行 `Wall` 凑齐 `width*height`；③ 5 个单测 + `Display` 文本可视化 + 残留 `println!`；与 GPU 着色器四相位不一致，非等价 oracle | `field.rs:13-34`、`field.rs:40-61`、`field.rs:73-90`、`field.rs:126-151`、`field.rs:191-278` |
| `shaders/compute.frag` | 242 | 全文 | GPU 核心更新算法 | ① `gridIndex` 翻转 y 后按坐标奇偶定 `gid∈{1..4}`，`timedGridIndex` 按 `t mod 4` 做四种置换（四相位步进网格）；② `neighborhood` 按 `gid` 给 4 个偏移，拼成 `mat4`，`texture()` 先执行 `brush()` 覆盖 4 个采样；③ `gravityBlackMagic` 常量上界 512 线性扫描规则，`pattern == nh` 时按 `gid` 取结果列，未匹配 `nh * vectorId(gid)` 保持原值 | `compute.frag:46-69`、`compute.frag:72-122`、`compute.frag:124-175`、`compute.frag:189-226`、`compute.frag:228-242` |
| `shaders/copy.frag` | 9 | 全文 | 乒乓复制 | 单一 `texture2D(field, frag_uv)` 把 `state_fb` 抄回 `temp_fb`，是 update 与 display 固定读写角色造成的额外全场 pass | `copy.frag:7-9` |
| `shaders/display.frag` | 24 | 全文 | 表现层 | ① 以 `vec2(pixel.r,0)` 查调色板把类型映射为颜色；② `rand(frag_uv)` 哈希为每个屏幕像素加 0.7–0.9 静态明度噪声；只读 `state_fb`，与更新解耦 | `display.frag:8-10`、`display.frag:12-17`、`display.frag:19-24` |
| `shaders/dummy.vert` | 10 | 全文 | 全屏四边形 | 顶点位置直接作 NDC，uv 透传 `frag_uv`；三 program 共用 | `dummy.vert:3-10` |
| `www/index.js` | 153 | 全文 | 主循环 / 输入 / UI / 录屏 | ① 格数换算 `cellsPerInch=50`、`ppi=dpr*96`；② rAF 限频 `fps=120`，`cum>1000/fps` 时 `r.frame(timeStep, update)`、`timeStep+=1`、`cum=0`；③ ZingTouch Pan 转 UV 坐标（y 翻转）驱动画笔；④ 从 `sor.CellType` 自动生成调色板；⑤ `play_pause.getElementById` 疑似静态 bug | `index.js:11-17`、`index.js:34-80`、`index.js:90-98`、`index.js:139-153` |
| `www/index.html` | 54 | 全文 | 页面布局 | 全屏画布 `100vw×90vh`、底部 record/play-pause 两个 SVG 控件、`<script src="./bootstrap.js">` | `index.html:20-24`、`index.html:44-54` |
| `www/bootstrap.js` | 1 | 全文 | 前端入口 | 动态 `import("./index.js")` 并打印错误 | `bootstrap.js:1` |
| `www/webpack.config.js` | 19 | 全文 | 构建 | 入口 `bootstrap.js`，输出 `../docs`，`CopyWebpackPlugin(['index.html'])`，devServer `0.0.0.0:8888`、`disableHostCheck: true` | `webpack.config.js:5-18` |
| `www/package.json` | 19 | 全文 | 前端依赖 | `sands-of-rust: file:../pkg`（wasm-pack 产物）、`zingtouch`；webpack 4 / webpack-dev-server 3 | `package.json:9-19` |
| `README.md` | 71 | 全文 | 项目说明 | ① 自述“render-to-texture 方式在 GPU 上算更新”、灵感来自 Sandspiel/Noita/Falling Turnip；② 步进网格四步邻域说明；③ 限制：规则纹理随物质种类爆炸式增长、线性匹配建议层次化；④ 依赖未发布 `glsmrs` 改动 | `README.md:3-5`、`README.md:15-43`、`README.md:47`、`README.md:70` |
| `text` | 55 | 全文 | 作者设计自述（草稿） | ① Elm→WASM→GPU 的性能动机与 100×100 / 300×300 自述；② “片元着色器就是对纹理数组做 map”；③ GPU 调试困难只能用染色；④ Rust 参考实现为对齐 GLSL；⑤ 未完成计划（规则宏、更多物质、刚体） | `text:10-22`、`text:30-43`、`text:47-50` |
| `Cargo.toml` | 40 | 全文 | Rust 依赖与构建 | `cdylib+rlib`；依赖 `wasm-bindgen/strum/hex_color/glsmrs(path ../glsmrs)`；web-sys 仅启用最小特性集；release `lto=true, opt-level='s'` | `Cargo.toml:7-17`、`Cargo.toml:37-39` |
| `Makefile` | 15 | 全文 | 构建脚本 | `wasm: wasm-pack build`、`build: cd www && npm i .`、`serve`、`test: cargo test`、`package` 重建 `docs/` | `Makefile:1-15` |
| `.gitignore` | 4 | 全文 | 版本控制 | 忽略 `/target`、`Cargo.lock`、`www/node_modules`、`www/package-lock.json`（无锁文件，依赖不可复现） | `.gitignore:1-4` |
| `docs/index.html` | 54 | 全文 | 部署页面 | 与 `www/index.html` 同布局，但控件只有 `play`/`pause` 两个 SVG，说明 `docs/` 为旧构建产物，落后于源码 | `docs/index.html:46-51` |
| `docs/0.bootstrap.js`、`docs/1.bootstrap.js`、`docs/bootstrap.js` | 49 / 46 / 482 | 部分（头部片段） | 部署 bundle | webpackJsonp 分包；含 `../pkg/sands_of_rust.js` 胶水与 wasm 加载，属生成物，未逐行分析 | `docs/0.bootstrap.js:1` |
| `docs/a560b05bf8c214a22e8e.module.wasm` | 二进制 92 KB | 未读（二进制） | wasm 模块 | 未反编译；体积与 `opt-level='s'+lto` 对应 | — |
| `docs/preview.png`、`docs/preview.gif` | 二进制 0.94 / 1.27 MB | 未读（图片） | 演示截图/动图 | 仅作展示，无代码信息 | — |
| `docs/rules-illustration.svg`、`docs/stepping-grid.svg` | 10.6 / 26.4 KB | 部分（标题与结构） | 示意图 | 与 README 规则/步进网格描述对应的矢量图，信息与正文重复 | `README.md:19,25` |
| `workspace/templates/REPORT_TEMPLATE.md` 等 | — | 全文（工作区） | 写作规范 | 仅用于报告格式，不属于被调研仓库 | — |

**未读文件与原因**：`docs/` 下 webpack 生成的 JS bundle（`bootstrap.js`、`0.bootstrap.js`、`1.bootstrap.js`）与 `a560b05bf8c214a22e8e.module.wasm` 为构建产物/二进制，不含新增设计信息，仅核对了头部与存在性；`docs/preview.png`、`docs/preview.gif` 为图片，不承载代码事实；两张 SVG 示意图与 README 描述重复，仅读取了结构与标题。`glsmrs` crate 不在本仓库（`Cargo.toml:17` 指向 `../glsmrs`，且严禁越界读取其他目录），因此与其相关的 GL 初始化细节（浮点纹理扩展、wrap/filter 模式、行翻转、shader 绑定实现）归入未验证项（见 REPORT §14、APPENDIX G）。

**精读文件统计**：手写源码/配置/文档 19 个文件全文精读（`src/*.rs` 4 个、`shaders/*` 4 个、`www/*` 5 个、`README.md`、`text`、`Cargo.toml`、`Makefile`、`.gitignore`、`docs/index.html`），另有 4 个 `docs/` 生成物部分读取；核心代码文件 12 个（Rust 4 + GLSL 4 + JS/HTML/webpack 4）全部以 Read 工具读完全文，满足 tier-2 ≥12 要求。
