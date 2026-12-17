# 21-sandspiel 深度调研报告：Sandspiel（Rust/WASM + WebGL 落沙元胞自动机）

> 说明：本报告为第二轮深读版，只读访问了 `repos/21-sandspiel`。文中 `路径:行号` 均相对仓库根目录；`[推断]`/`[归纳]`/`[自述]` 表示非直接源码明证的内容。仓库为浅克隆（`git log` 仅 1 条提交，无法回溯历史）。配套文件：`APPENDIX.md`（字段表/常量表/伪代码/证据索引）、`ESSENCE.md`（精华卡）、`READING_LOG.md`（逐文件台账）、`DEEP_DIVE_ELEMENTS.md` / `DEEP_DIVE_FLUID.md` / `DEEP_DIVE_PLATFORM.md`（专题分册）、`notes/`（Agent Notes）、`EXTRA_INDEX.md`（额外文档索引）、`SUMMARY.md`（摘要）。

## 0. 元信息与仓库速览

- 项目 / 仓库：Sandspiel（Rust 包名 `sandtable`），来源 https://github.com/MaxBittker/sandspiel ，本地 `repos/21-sandspiel`。README 自述为“built in rust (via wasm), webgl, and some JS glueing things together”的落沙游戏，并称目标是“支持与其他玩家分享和 fork 作品、最终支持通过可编程元胞自动机 API 编辑和上传自定义元素”（`README.md:9-14`）——后半句在代码中未实现。
- commit：`9936e06b07a583aedfba9589c0cead2917f405fb`，提交时间 `2026-09-09T22:40:41-04:00`，提交信息 “Load admin allowlist from optional local module”（浅克隆，`git rev-list --count HEAD` 为 1，无历史可追）。
- 规模：排除 `.git` 后 108 个文件。扩展名：`.js` 26、`.png` 23、`.glsl` 14、`.json` 8、`.ts` 4、`.rs` 4、`.toml` 2、`.html` 2、`.md` 2、`.svg` 2、`.rules` 2，其余各 1。核心代码行数见下表（`wc -l`）。
- 许可：根目录 `LICENSE:1-3` 为 MIT “Copyright (c) 2018 Max Bittker”；`package.json` 的 `license` 字段写 `"(MIT OR Apache-2.0)"`，两处不一致；`js/fluid.js:1-21` 保留上游 Pavel Dobryakov WebGL-Fluid-Simulation 的 MIT 版权头。`.gitattributes:1-10` 把 `js/fluid.js`、`js/fluidShaders.js`、`js/render.js`、`js/paint.js`、`js/components/ui.js`、`js/benchmark.js`、`webpack.config.js` 标为 `linguist-vendored`（这只影响 GitHub 语言占比，不影响它们是本项目核心代码）。
- 依赖与构建：`crate/Cargo.toml:11-21` 依赖 `cfg-if 0.1.7`、`wasm-bindgen 0.2`、`js-sys 0.3.19`、`rand 0.8.3`、`rand_xoshiro 0.6.0`、可选 `console_error_panic_hook`、`web-sys 0.3(console)`、`getrandom 0.2(js)`；`crate/Cargo.toml:30-38` release 用 `opt-level = 3`、`lto = true`、`wasm-opt = ['-O4']`；`crate/.cargo/config.toml:1-6` 固定 target 为 `wasm32-unknown-unknown` 并传 `--no-entry`。前端 `package.json`：React 16、react-router-dom 5、regl 1.3、firebase 8、glslify、dat.gui，dev 依赖 webpack 5 + wasm-pack-plugin + workbox 7。构建命令见 `README.md:16-26`（`cd crate && wasm-pack build`，webpack 自动再打包）。`crate/tests/web.rs:1-13` 只有 `assert_eq!(1+1, 2)` 的占位 wasm-bindgen 测试。
- 维护状态：`README.md` 提供在线地址 sandspiel.club；近期提交把 firebase 工具链升到 15、workbox 7、webpack 5，管理员白名单改为可选本地模块（`functions/src/admin.ts:1-12`）、上传校验改为可选模块（`functions/src/index.ts:15-27`），说明仍在维护与加固；但 `plan.md:1-25` 的“营养素/真菌/动物”设想仍是 TODO 性质，没有对应代码；`README.md:14` 的“可编程 CA API”没有实现。

**代码规模明细**

| 文件 | 行数 | 角色 |
|---|---:|---|
| `crate/src/lib.rs` | 440 | 网格、`Wind`/`Cell`/`Universe`、`SandApi`、`tick`、风吹、画笔、撤销、WASM 导出 |
| `crate/src/species.rs` | 1294 | `Species` 枚举（19 值）与 17 个 `update_*` 规则函数 |
| `crate/src/utils.rs` | 57 | 八邻域左/右转查表、3×3 方向编码、panic hook 转发 |
| `crate/Cargo.toml` | 49 | crate 元信息、依赖、release 优化配置 |
| `js/fluid.js` | 1009 | GPU 稳定流体求解、与 WASM 内存耦合、指针 splat、WebGL 能力探测 |
| `js/fluidShaders.js` | 76 | 编译 12 个 GLSL 着色器为 WebGL 对象 |
| `js/index.js` | 144 | 创建 300×300 `Universe`、`renderLoop`、Undo/粘贴事件、Sentry 初始化 |
| `js/render.js` | 102 | regl 把 `cells` 内存渲染为像素、`snapshot`、`pallette` 离屏取色 |
| `js/paint.js` | 153 | 鼠标/触摸画笔、沿线插值、撤销压栈 |
| `js/boot.js` | 67 | 初始地形动画（正弦沙丘 + 种子） |
| `js/benchmark.js` | 104 | `/bench` 路由性能测试（拆分 tick / fluid / render 耗时） |
| `js/fps.js` | 73 | 30 帧滑动均值 FPS 与 GA 打点 |
| `js/app.js` | 63 | React Router 路由与另一份 `sizeMap` |
| `js/api.js` | 25 | Firebase 初始化（auth/storage/functions） |
| `js/components/ui.js` | 603 | 主界面、元素按钮、尺寸、Wind、上传/加载/点赞/撤销 |
| `js/convertSVG.js` | 132 | SVG→画布像素→物种量化表 |
| `js/glsl/*.glsl` | 14 文件 | 流体 11 个（baseVertex/clear/display/splat/advection/advectionManualFilter/divergence/curl/vorticity/pressure/gradientSubtract/velocityOut 实际 12 个中 baseVertex 为顶点）+ 沙层 2 个 |
| `functions/src/index.ts` | 881 | Express HTTP API：上传/列表/详情/投票/举报/审核/封禁/热词 |
| `functions/src/admin.ts` | 14 | 可选管理员白名单 |
| `functions/src/ranges.ts` | 17 | 硬编码禁用 IP 段列表 |
| `functions/migration.ts` | 76 | 历史 schema 迁移脚本 |
| `sandspiel.postgres` | — | Postgres DDL（creations/votes/reports 等） |

（注：`js/glsl/` 下实际 14 个 `.glsl` 文件，其中 `fluidShaders.js:2-14` 加载 12 个；`sand.glsl`/`sandVertex.glsl` 由 `js/render.js:7-8` 单独加载。）

- 一句话定位：300×300 网格的落沙沙盒——Rust→WASM 跑 19 种元素的元胞规则，GPU 稳定流体求解器提供风/烟/压力并与之经每格 4 字节 `Wind` 双向耦合；前端 React + Firebase 提供 PNG 存档、内容寻址分享与 Fork 树的社区平台。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

- 目标（自述与代码一致的部分）：一个“有趣、可玩、可分享/ fork 作品”的落沙元胞自动机（`README.md:11-14`）；继承作者此前的 JS 版 dust 与 Lua 版 sand-toy；流体模拟代码改编自 WebGL-Fluid-Simulation（`README.md:30-31`）。
- 设计取舍：把“模拟内核”压进一个无外部引擎、约 1700 行的 Rust crate；把“连续场物理（风/烟/压力）”交给 GPU，通过 WASM 线性内存共享的三个定长数组打通 CPU/GPU/JS；用 PNG 把 `cells` 原始字节当作存档格式，让“分享/加载”几乎零序列化成本。

### 1.2 顶层模块图与目录职责（全模块覆盖表）

```
浏览器
├─ React UI (js/components/*, js/app.js)  ── 按钮/上传/浏览/登录/Fork
├─ 主循环 js/index.js (renderLoop)
│    ├─ Universe (crate/pkg, Rust→WASM) ── tick / paint / undo
│    ├─ fluid.js (WebGL 流体)  ── 风/烟/压力场
│    └─ render.js (regl)       ── 沙层像素渲染 / 快照 / 调色板
├─ 共享内存 wasm.memory.buffer ── cells / winds / burns 三个数组
└─ 网络 js/api.js → Firebase (Auth/Storage/Functions)
                      └─ functions/src/index.ts (Express on Cloud Functions)
                           └─ PostgreSQL + GCS 桶 creations/{id}.png, {id}.data.png
```

| 顶层模块/目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `crate/`（Rust 模拟内核） | 网格、元素规则、风送、画笔、撤销、RNG | `lib.rs`、`species.rs`、`utils.rs` | 是（全文） | 4 字节 `Cell`；两遍 tick；clock 写戳；`match Species` 分派 | 内存布局即接口；局部邻域规则；双寄存器状态机 |
| `js/`（前端胶水/渲染/交互） | 主循环、GPU 流体、regl 渲染、画笔、启动场景 | `index.js`、`fluid.js`、`render.js`、`paint.js`、`boot.js`、`benchmark.js`、`fps.js` | 是（全文） | `requestAnimationFrame`；共享内存视图；PBO+fence 回读；全屏三角形+数据纹理 | GPU/CPU 分流；异步回读；着色器即调色板 |
| `js/glsl/`（着色器） | 流体 12 pass 与沙层/顶点渲染 | `sand.glsl`、`gradientSubtract.glsl`、`velocityOut.glsl`、`advection.glsl`、`clear.glsl` 等 | 是（全文） | 稳定流体；`uCells` 物种 id 做固体边界；`uWind.w` 注烟；`uWind.z` 平方做压力源 | 用文本纹理把 CA 状态直接喂给物理求解器 |
| `js/components/`（React UI） | 元素选择、尺寸、上传/加载、浏览/投票/举报/后台 | `ui.js`、`browse.js`、`Post.js`、`admin.js`、`signin*.js`、`info.js` | `ui.js` 全文，`browse.js`/`Post.js` 检索，其余浏览 | 以 `Species` 键自动生成按钮；`Object.keys(Species)` 过滤；hash 路由加载作品 | 元素表单一来源；内容寻址分享 UI |
| `js/convertSVG.js` | 外部 SVG/图片→元素地图 | `convertSVG.js` | 是（全文） | 色相 7 档 × 明度 4 档查表；灰阶特判 | 图像导入的轻量量化方案 |
| `functions/`（Firebase 后端） | 上传校验、内容寻址、列表/搜索、投票、举报、审核、封禁、热词 | `src/index.ts`、`src/admin.ts`、`src/ranges.ts`、`migration.ts` | `index.ts` 分段读（约 70% 重点路径），`admin.ts`/`ranges.ts` 全文 | Express + PG 池(max 1)；md5(cells) 内容寻址；双 PNG 入 GCS | 内容寻址去重、Fork 树、限流与审核流 |
| `assets/`、`index.html`、`manifest.json`、`firebase.json`、`firestore.*`、`storage.rules` | 静态资源、页面壳、PWA、部署配置 | — | 浏览 | 广告/统计脚本、Service Worker | 无 |
| 根配置 | `package.json`、`webpack.config.js`、`pnpm-lock.yaml`/`yarn.lock`、`.babelrc`、`plan.md` | — | 是（`webpack.config.js`、`package.json`、`plan.md` 全文） | wasm-pack 插件自动编译 crate；glslify-loader | 无 |

### 1.3 模块依赖方向与入口

- 依赖方向：`js/bootstrap.js:4` → 异步 `import("./index.js")`（因为 wasm 是异步依赖，`webpack.config.js:70-72` 开启 `experiments.asyncWebAssembly`）。`js/index.js:20-28` 依次 import `./api`、`../crate/pkg`、`./render`、`./fps`、`./paint`、`./app`、`./fluid`、`./layout`。`js/fluid.js:24`、`js/render.js:2-3`、`js/components/ui.js:5-6` 直接 import `crate/pkg/sandtable_bg.wasm` 以拿 `memory`。
- 入口与首帧：`js/index.js:74-117`：
  1. `const n = 300; const universe = isBench ? window.u : Universe.new(n, n)`（`index.js:74-75`）；
  2. 按 `devicePixelRatio` 放大 `#sand-canvas` 像素尺寸（`index.js:82-83`）；
  3. 非 `/bench` 时 `fluid = startFluid({ universe })`、`drawSand = startWebGL({ canvas, universe })`（`index.js:95-101`）；
  4. 启动 `renderLoop()`（`index.js:102-112`）；
  5. `boot(width, height)` 异步画初始沙丘与种子（`index.js:115-117`、`boot.js:26-52`）；
  6. `js/app.js:61` 独立 `ReactDOM.render(<AppRouter/>, #ui)`，挂载 `/`、`/info/`、`/bench`、`/browse`、`/admin`、`/login` 路由（`app.js:39-59`）。
- 构建期依赖：`webpack.config.js:16-19` 的 `WasmPackPlugin` 指向 `crate/` 并传 `--target bundler`；`.glsl` 走 `raw-loader` + `glslify-loader`（`webpack.config.js:75-86`）；生产模式追加 `GenerateSW` Service Worker 缓存 HTML/图片（`webpack.config.js:29-52`）。

### 1.4 端到端数据流调用链

**链 A：鼠标落笔 → 模拟 → GPU → 渲染 → 上传 → Fork 加载**（每步均带锚点）

1. 用户在 `#sand-canvas` 按下鼠标：`paint.js:34-42` 的 `mousedown` 监听器调用 `universe.push_undo()`，置 `painting=true`，启动 100ms `setInterval(() => paint(event), 100)` 并立即 `paint(event)`。
2. `paint(event)`（`paint.js:130-153`）：用 `canvas.getBoundingClientRect()` 与 `canvas.width/ceil(devicePixelRatio)/boundingRect.width` 换算网格坐标，夹到 `width-1/height-1`；若 `window.UI.state.selectedElement < 0`（Wind 模式）直接 return；否则调用 `universe.paint(x, y, sizeMap[state.size], state.selectedElement)`。
3. WASM 侧 `Universe::paint`（`lib.rs:252-284`）：`radius = size/2`，在 `[-floor, ceil)` 方形内只画圆内格；仅当目标格为 `Empty` 或笔刷物种为 `Empty`（擦除）时写入 `Cell { species, ra: 60+size+rand*30+|gen%127-60|, rb: 0, clock: generation }`。该写入是**就地写 `cells` 内存**。
4. 下一帧 `requestAnimationFrame` 回调 `renderLoop`（`index.js:102-112`）：`!window.paused` 时依次 `fps.render()`、`universe.tick()`、`fluid.update()`，最后无论暂停与否都 `drawSand()`。
5. `Universe::tick`（`lib.rs:180-231`）：
   - 风送遍（`lib.rs:186-200`）读 `self.winds`（上一帧 GPU 回读的风场，`lib.rs:189`、`get_wind` `lib.rs:347-350`），对每个非空/非 Wall 格按物种阈值决定是否被吹走（`blow_wind` `lib.rs:352-432`），移动时 `set(0,0,EMPTY)` + `set(dx,dy,cell)`；
   - `generation += 1`（`lib.rs:201`）；
   - 规则遍（`lib.rs:202-228`）按奇偶翻转的 x 顺序遍历，先清 `burns[idx]`（`lib.rs:213-218`），再 `update_cell` → `Species::update` → `update_*`（`species.rs:39-67`）；规则通过 `SandApi::get/set` 在 ±2 邻域读写，通过 `set_fluid` 写 `burns[idx]`（`lib.rs:114-118`）；写入 `cells` 的格被打上 `clock = generation+1`（`lib.rs:107`）从而在同 pass 内被跳过（`lib.rs:433-439`）；
   - `generation += 1`（`lib.rs:230`）。
6. `fluid.update()`（`fluid.js:544-868`）：先重建三个 JS 内存视图（`fluid.js:545-554`），用 `dt = min((now-lastTime)/1000, 0.016)`（`fluid.js:558-559`）；速度自平流（`569-593`）；把 `burnsData`/`cellsData` 用 `gl.texImage2D(..., gl.RGBA, gl.UNSIGNED_BYTE, ...)` 上传到 `burns[0]`/`cells[0]` 纹理（`595-619`）；密度平流并注入 `uWind.w` 烟源（`627-648`、`advection.glsl:13-18`）；Wind 模式下把指针位移转成 splat（`653-659`、`870-904`）；curl/vorticity/divergence/clear(pressure 源)/25 次 Jacobi 压力迭代（`663-781`）；`velocityOut` 把 (vx,vy,p) 编码到 RGBA8（`787-800`、`velocityOut.glsl:8-15`）；回读到 WASM 的 `winds` 视图（`801-814`）；`gradientSubtract` 加风力并按 `uCells.r` 物种 id 做固体边界（`822-851`、`gradientSubtract.glsl:17-40`）；最后 `display` 把烟雾画到 `fluid-canvas`（`858-867`、`display.glsl:5-12`）。
7. `drawSand()`（`render.js:58-61`）：`regl.poll()` 后执行 `drawSand()`，其 `data` uniform 每帧重新执行 `cell_pointer = universe.cells(); cells = new Uint8Array(memory.buffer, cell_pointer, width*height*4); return dataTexture({width,height,data:cells})`（`render.js:26-34`），然后把 RGBA8 数据纹理交给 `sand.glsl` 画到 `sand-canvas`（`render.js:22-56`）。
8. 作品上传：点击 **Upload**（`ui.js:490` 按钮）→ `upload()`（`ui.js:171-212`）：
   - `snapshot(universe)` 用离屏 150×150 画布再走一次 regl 渲染出效果图 dataURL（`ui.js:172`、`render.js:64-72`）；
   - 读 `new Uint8Array(memory.buffer, universe.cells(), width*height*4)`（`ui.js:173-177`），在 JS 中按 `cell_index=(y+x*height)*4 → img_index=(x+y*width)*4` 转置写入 `ImageData`（`ui.js:189-201`），A 通道置 255，导出 `canvas.toDataURL("image/png")`（`ui.js:205`）；
   - 暂停并弹出提交菜单（`ui.js:207-211`）；`submit()`（`ui.js:223-294`）取 `currentUser.getIdToken()` 后 `POST functions._url("api/creations")`，body `{title, image: dataURL, parent_id: currentSubmission?.data?.id, cells}`（`ui.js:237-242,262-272`）。
9. 后端 `POST /api/creations`（`functions/src/index.ts:115-295`）：校验 Bearer ID token（`64-111`）→ 词过滤（`122-125`）→ 可选 `validateUpload`（`128-133`）→ `id = md5(cells)`、`publicId = id.slice(0,20)`（`138-139`）→ 并行查用户/重复/封禁/IP 封禁/限流（`142-213`）→ 并行 `uploadPNG(cells, ".data.png")`、`uploadPNG(image, ".png")` 到 GCS 与 `INSERT INTO creations(...)`（`244-265`）→ 返回 201，后台 `UPDATE creations SET children=children+1 WHERE id=parent`（`270-278`）。
10. 他人打开 `#<id>`：`ui.js:326-409` 的 `load()` 调 `GET api/creations/:id`（`index.ts:539-561`）→ 从 Storage 取 `.data.png` 的下载 URL → 载入 `Image` → 画布应用 `rotate(-90°)`、`scale(-1,1)` 变换（`ui.js:372-375`）→ `getImageData` → 把像素**逐字节**复制回 `universe.cells()` 内存（`ui.js:394-396`）→ `flush_undos()` + `push_undo()` → 暂停（`ui.js:397-399`）。Fork 只需再点 Upload，`parent_id` 即指向当前作品（`ui.js:240`），浏览页按 `GET api/creations?parent=<id>` 列出子作品（`index.ts:314-328`、`Post.js:48-61`）。

**链 B：初始场景（无用户输入）**

`index.js:116` `boot(300,300)` → `boot.js:26-41` 循环 `x=5..width-5 step 10`，`universe.paint(x, floor(height-40+5*sin(x/20)), rand*6+10, Sand)`，每次 `await sleep(16)` 形成沙丘动画；`boot.js:42-52` 每隔约 50px 在 `height/2+20*sin(x/20)` 处画半径 6 的 `Seed`，间隔 180ms。`window.stopboot=true` 可中断（`boot.js:39,49`，加载作品时设 `ui.js:306,392`）。

**链 C：GPU 风回到 CPU（跨帧闭环）**

上一帧 `fluid.update()` 末段 `velocityOut` → `gl.readPixels(0,0,width,height,gl.RGBA,gl.UNSIGNED_BYTE, 0)` 写入 PBO 并 `fenceSync`（`fluid.js:803-813`）；本帧 `clientWaitSync` 满足后 `getBufferSubData(PIXEL_PACK_BUFFER, 0, winds)` 把字节写进 WASM 的 `winds` 视图（`fluid.js:807-812`）→ 下一帧 `Universe::tick` 的 `get_wind` 读到（`lib.rs:189,347-350`）→ `blow_wind` 用 `wx = wind.dy - 126, wy = wind.dx - 126`（`lib.rs:399-400`）与物种阈值比较并移动元胞。因此在默认 WebGL2 路径上，风场与元胞之间固定存在约 1 帧延迟[归纳]；WebGL1/iOS 则同步 `readPixels` 直接写入 `winds` 视图（`fluid.js:801-802`）。


## 2. 核心模拟循环与时间调度

### 2.1 主循环

- 位置：`js/index.js:102-112`（`renderLoop`）：
  ```js
  const renderLoop = () => {
    if (!window.paused) {
      fps.render();      // 统计 30 帧滑动均值
      universe.tick();   // CPU 元胞：风送 + 规则
      fluid.update();    // GPU 流体 + 回写 winds + 画烟
    }
    drawSand();          // regl 画沙层（暂停时也画）
    window.animationId = requestAnimationFrame(renderLoop);
  };
  ```
- 时间模型：**没有固定步长、没有累加器、没有倍速/慢放**；每帧一次 `tick`，因此模拟速度 = 刷新率（60Hz 约 60 tick/s，120Hz 翻倍）[归纳]。暂停用 `window.paused`（`ui.js:135-146` 的 `togglePause/play/pause`），暂停时只跳过 tick 与 fluid.update，仍重绘沙层；UI 里还留着被注释的单步按钮 `{/* {paused && <button onClick={() => universe.tick()}>Tick</button>} */}`（`ui.js:512`）。主循环没有异常处理/追帧/掉帧补偿。
- 流体用真实时间差：`const dt = Math.min((Date.now() - lastTime) / 1000, 0.016); lastTime = Date.now();`（`fluid.js:558-559`），上限 16ms；`dt` 只用于速度/密度平流与 vorticity，元胞不消费 dt（规则按 tick 离散）[归纳]。
- 帧率监控：`js/fps.js:14-73` 维护最近 30 帧的 1/delta 均值，写入 `#fps` 文本；每 600 次采样（`samples=600`）向 GA 打点 `fps`，并在均值 <50/40/30/20 时额外打点（`fps.js:47-71`）——说明作者把 60fps 作为目标、<50fps 视为异常信号。
- 性能测试入口：`/bench` 路由由 `js/app.js:52` 挂载 `BenchmarkRunner`（`js/components/benchmarkRunner.js`）→ `runBenchmark`（`benchmark.js:93-102`）设 `window.paused=true`，跑 `runTest(50, 20, ...)`：每个 trial `universe.push_undo()`，循环 `m=20` 次分别计 `universe.tick()`（cpuTime）、`fluid.update()`（fluidTime）、`render()`（总 delta），最后 `pop_undo()`（`benchmark.js:32-56`）；`runTest` 统计 50 轮的 min/max/avg/±dev 并输出“avg:…ms cpu…ms fluid…ms”（`benchmark.js:57-92`）。仓库中没有保存任何实测数字。

### 2.2 一次 `Universe::tick` 的完整顺序

`crate/src/lib.rs:180-231`，按顺序：

1. **风送遍（wind pass）**，`for x in 0..width { for y in 0..height { ... } }`（`lib.rs:186-200`）：
   - `let cell = self.get_cell(x, y); let wind = self.get_wind(x, y);`（读 `cells[x*height+y]` 与 `winds[x*height+y]`）；
   - 调 `Universe::blow_wind(cell, wind, SandApi{ universe: self, x, y })`。`blow_wind` 入口先判断 `if cell.clock - api.universe.generation == 1 { return; }`（`lib.rs:353-355`，u8 wrapping）与该格是否 `Empty`（`356-358`）。
   - 风解码：`let wx = (wind.dy as i32) - 126; let wy = (wind.dx as i32) - 126;`（`lib.rs:399-400`）。注意字段名与网格轴的对应：`velocityOut.glsl` 把速度纹理的 `v.x`（沿纹理 s=网格 y 方向）编码到 R=`wind.dx`、`v.y`（沿纹理 t=网格 x 方向）编码到 G=`wind.dy`；因此 `wind.dy` 实为网格 x 方向风（wx），`wind.dx` 实为网格 y 方向风（wy），二者在 `blow_wind` 中交换使用是自洽的。偏移 `126` 是因为静风编码为 0.5×255≈127/128，减 126 后静风余量约 1–2。
   - 阈值表（`lib.rs:362-397`，源码为 `match cell.species`）：
     | 物种 | 阈值 | 物种 | 阈值 |
     |---|---:|---|---:|
     | Empty / Wall / Cloner | 500（实际永不触发，因为解码范围 -126..129） | Water / Acid（默认分支 `_`） | 40 |
     | Stone / Wood | 70 | Seed | 35 |
     | Plant / Lava / Ice | 60 | Sand / Mite / Rocket | 30 |
     | Fungus | 54 | Dust | 10 |
     | Oil | 50 | Fire / Gas | 5 |
   - 判定与移动（`lib.rs:402-431`）：`wx > threshold` → `dx=1`；`wy > threshold` → `dy=1`；`wx < -threshold` → `dx=-1`；`wy < -threshold` → `dy=-1`。若 `(dx!=0 || dy!=0)` 且 `api.get(dx,dy).species == Empty`：
     - 先 `api.set(0,0,EMPTY_CELL)`（清空自身，并打戳）；
     - 若 `dy == -1`（向上吹）且 `api.get(dx,-2)` 为 `Empty`，并且物种属于 `{Sand, Water, Lava, Acid, Mite, Dust, Oil, Rocket}`，则 `dy = -2`（可被托起两格）；
     - `api.set(dx, dy, cell)` 放下原 cell。
   - 注释 `lib.rs:390-395` 说明：存在“hacked species values outside of the enum”（历史存档/着色器里的非法 id），保留 `_ => 40` 默认分支以维持旧的 glitch 行为。
2. `self.generation = self.generation.wrapping_add(1);`（`lib.rs:201`）。
3. **规则遍（rule pass）**（`lib.rs:202-228`）：
   - 外层 `for x in 0..width`，`let scanx = if self.generation % 2 == 0 { self.width - (1 + x) } else { x };`（`lib.rs:203-207`）——`generation` 为偶数时从右向左扫，奇数时从左向右扫；
   - 内层 `for y in 0..height`；
   - `let idx = self.get_index(scanx, y);`，把 `self.burns[idx]` 重置为全零 `Wind{0,0,0,0}`（`lib.rs:213-218`）——因为 `set_fluid` 只写“规则当前所在格”自己的 `burns[idx]`（`lib.rs:114-118`），逐格先清后写不会误伤邻居的写入；被 clock 跳过（`update_cell` 提前 return）的格子也照样先清零；
   - `Universe::update_cell(cell, SandApi{ universe: self, x: scanx, y })`（`lib.rs:219-226`）→ 若 `cell.clock - generation != 1` 则 `cell.update(api)` → `self.species.update(*self, api)`（`lib.rs:47-49`、`species.rs:39-67`）。
4. `self.generation = self.generation.wrapping_add(1);`（`lib.rs:230`）。

### 2.3 clock 写戳与 generation 奇偶（核心不变量）

- `SandApi::set`（`lib.rs:94-108`）：`self.universe.cells[i] = v; self.universe.cells[i].clock = self.universe.generation.wrapping_add(1);`。即“在本 generation 内写入的格，clock = gen+1”。
- `update_cell`（`lib.rs:433-439`）与 `blow_wind`（`lib.rs:352-355`）都用 `if cell.clock - api.universe.generation == 1 { return; }` 跳过。设 tick 开始时 `gen = G`：
  - 风送遍：被移动/被改写（`set` 到空位）的格子 clock = G+1。若风送遍随后扫到该格（它在 x 顺序中更靠后），`clock - G == 1` → 跳过，避免同一格一趟内被吹两次；被清空的原格 clock 也 = G+1，但它是 Empty 本来就直接返回。
  - 风送遍后 `gen` 变为 `G+1`；规则遍写入的格 clock = G+2。规则遍扫描中，若 A 把自己的副本写进尚未轮到处理的 B（`api.set(dx,dy,cell)`），B 的 clock = G+2，轮到 B 时 `(G+2)-(G+1) == 1` → **跳过**，B 不会在同一 tick 里再次执行自己的规则——这正是“单缓冲就地更新”能工作的关键。
  - 反过来，风送遍被吹动的格 clock = G+1，进入规则遍时 `(G+1)-(G+1) == 0` → 不跳过，会照常执行一次规则（符合直觉：风搬完后还能按规则落/反应）。
  - 规则遍结束 `gen` 变为 `G+2`（偶数），下一 tick 风送遍的 `gen = G+2`，与上面同构。
- 代价：clock 只有 8 位并依赖 wrapping；如果某格长期不被写入，`clock` 与 `gen` 的差值会回绕，理论上约 256 次 tick 后可能偶然出现 `diff == 1` 的误跳过[推断，基于 `lib.rs:434` 的无符号减与 `generation: u8` 的 `wrapping_add`]。实际每 tick gen 加 2，长时间不动的格会在第 128 个 tick 后出现一次 `clock - gen ∈ {1}` 的窗口？需要具体算：未写过的格 clock 为 0（或写时的 gen+1），gen 每 tick +2；`(clock - gen) mod 256 == 1` 当且仅当 `gen ≡ clock - 1 (mod 256)`，由于 gen 奇偶固定（每 tick +2 保持同奇偶），而 clock 是被写入时的 gen+1（奇偶与 gen 相反）→ `clock - gen` 始终为奇数；要等于 1 需 gen = clock-1，即相差 256 的倍数，永不回绕到 1，除非 clock 与当前 gen 差 256 恰好 parity……实际 gen 从 G0 开始每 tick +2，经过 128 tick 回绕到同奇偶；clock 写入时 = 当时 gen+1；之后 gen 每 tick +2 变换奇偶? +2 不改奇偶，所以 gen 奇偶恒定！而 clock = gen_at_write+1 奇偶与 gen 相反。`clock - gen` 永远奇数且随 gen 变化：每 tick gen +2 → 差值 -2 mod 256；序列：1, 255, 253, ..., 3, 1 → 每 128 tick 差值回到 1，届时会误把未写过的格当成“本 pass 已写入”而跳过！等等：若差值序列包含 1，那第一次就跳过了？若某格写入时 clock = G+1，紧接着下一 pass gen = G+1 → 差值 0；下下 pass gen = G+2 → 差值 255；…经过 k 次 pass：差值 = (G+1 - (G+1+k)) mod 256 = -k mod 256。要等于 1 → k ≡ 255 mod 256，即 256 个 pass（128 tick）后会被误跳过 1 次。这只影响“未更新且恰好 128 tick 未被任何规则/风吹动写入的格”在一个 pass 内暂时跳过，下个 pass 差值 254/0 不再误判，影响轻微（可能延迟一帧的静物规则，比如缓慢生长的植物）。这是一个值得记录的不变量边界。
  - 另外 `paint` 写入 clock = `generation`（不是 gen+1，`lib.rs:279`），UI 画笔在帧间（rAF 之前）写入；下一个 tick 开始时 gen 可能已变，差值一般不恰为 1；即便恰为 1 也只会让新画的格跳过一帧[归纳]。

### 2.4 事件、撤销、暂停与其它调度

- 无游戏内事件队列 / 延迟任务 / 协程 / 后台模拟；所有逻辑在 rAF 的 `tick` 内同步完成。异步只出现在 UI 层：加载作品、上传、点赞、`boot()` 动画。
- 撤销（`lib.rs:286-301`）：`undo_stack: VecDeque<Vec<Cell>>`；`push_undo` → `push_front(self.cells.clone()); truncate(50)`；`pop_undo` → 弹出栈顶替换 `self.cells`；`flush_undos` 清空。JS 调用点：`paint.js:36`（mousedown）、`paint.js:64`（touchstart）、`ui.js:320-321`（SVG 导入后留基线）、`ui.js:397-398`（作品加载后留基线）、`ui.js:530`（Undo 按钮：先 `reset()` 清流体再 `pop_undo()`）、`index.js:131`（Ctrl/Cmd+Z：`reset(); universe.pop_undo();`）。内存：300×300×4 B = 360,000 B/快照；50 步上限约 18 MB（`cells.clone()` 堆分配）。
- `reset()`（`index.js:119-126`）：`fluid.reset(); fluid.update(); fluid.reset(); fluid.update(); universe.reset();`——两次清空/推进流体以确保密度/压力/速度归零；`Universe::reset` 把 `cells` 全部置 `EMPTY_CELL`（`lib.rs:172-179`）。
- `boot` 动画不是 tick 驱动，而是 `setTimeout` 异步 `paint`（`boot.js:26-52`），期间主循环照常在跑。

## 3. 世界生成与环境模拟

### 3.1 世界生成管线

- 世界大小硬编码 300×300（`js/index.js:74-75`），`Universe::new` 创建全 `EMPTY_CELL` 的 `cells`、全零 `winds`、全零 `burns`，`rng = SplitMix64(0x734f6b89de5f83cc)`（`lib.rs:303-333`）。没有噪声地形、板块、侵蚀、水文、气候、群系、资源分布；`plan.md:1-25` 只列了 Nutrient（Moisture/Sugar/Nitrogen）、Substrate（Dirt/Stone/Water）、Plant（kelp/grass/flower/vine）、Fungus（mycilium/puff-cap）、Animal（worm/ant/snail/shrimps）的愿望清单，未落地。
- 初始场景靠 `js/boot.js:7-61`：先等间距画沙丘（振幅 `5*sin(x/20)`，位于 `height-40` 附近，半径 `rand*6+10`），再画花种（`height/2+20*sin(x/20)`，半径 6）。`boot.js:8-15,54-60` 有被注释的圆形沙堆/石线备选配方；`drawBowl()`（`boot.js:62-65`）是引用未定义 `h/d` 的死代码。
- 玩家可通过 `paint` 任意造景（无沙/水/种子数量限制）；没有预设地图、关卡或存档模板。

### 3.2 环境物理（GPU 流体）与元胞的耦合

- 风、烟（密度）、压力是 GPU 上的一张 300×300 半浮点场（详见 §8）。元胞规则可见的环境量只有每格 4 字节 `Wind`：
  - `get_fluid()`（`lib.rs:109-113`）读 `winds[idx]`（上一帧由 GPU 回读的 `velocityOut` 打包字节）；
  - `set_fluid(Wind)`（`lib.rs:114-118`）写 `burns[idx]`（本帧规则产物，随即被 `fluid.update()` 上传为 `burns` 纹理）。
  - 规则里读取 `fluid.pressure` 的有三处：`update_dust`（`species.rs:95`，>120 变火并写 `pressure:80,density:5`）、`update_stone`（`species.rs:136`，>120 变沙）、`update_ice`（`species.rs:762`，>120 变水）；它们都以 `winds.pressure` 字节（`velocityOut` 的 B 通道）做绝对阈值比较。
  - 规则写 `burns` 的位置与语义：`update_dust`（`species.rs:106-111`，`dx:0,dy:0,pressure:80,density:5`）、`update_fire`（`598-603` 持续写 `dy:150,pressure:1,density:120`；引燃 Gas/Dust 时写 `pressure:80,density:40`，`615-620`）、`update_lava`（`633-638`，`dy:10,pressure:0,density:60`）、`update_oil`（`309-314`，`dy:10,pressure:10,density:180`）、`update_wood`（`735-740`，遇水写 `density:220`）。这些写入被 GPU 解释为：`uWind.w`（density，A 通道）→ 在 `advection.glsl:13-18` 直接加到烟密度（若 `>0.99` 则归零，`0.99` 阈值）；`uWind.z`（pressure，B 通道）→ `clear.glsl:8-11` 中 `pressure=z; pressure*=512; pressure*=pressure;` 后乘 `PRESSURE_DISSIPATION` 加进压力场；`uWind.xy`（dx,dy）→ `gradientSubtract.glsl:24-26` 的 `velocity.yx += wind * -25.0` 直接作为速度源（火 dy=150 → 网格 y 方向速度 -3750，向上喷发；油/熔岩 dy=10 → -250 缓慢上升）。
  - 固体/流体的边界耦合：`gradientSubtract.glsl:28-38` 用 `int type = int(cell.r * 255. + 0.1)` 读取 `uCells.r`（物种 id）：`type == 1 || type == 5`（Wall、Cloner）→ `velocity = vec2(0.)`；`type == 0 || type == 4 || type == 6`（Empty、Gas、Fire）→ 不衰减；**其余所有类型**（包括 Water、Sand、Stone、Plant、Wood、Lava、Ice、Acid、Dust、Mite、Oil、Rocket、Fungus、Seed…）→ `velocity *= 0.95`。也就是说只有 Wall/Cloner 是“无滑移固体”，其他实心元素只是 5% 阻尼的“多孔介质”；这使风能穿过沙/石但被削弱。
- 密度 0.99 归零阈值、压力平方放大（512 倍再平方）、风力系数 -25 都是经验魔法数（见 §8 常量表）。

### 3.3 19 个物种总览表

`Species`（`species.rs:12-37`）有效值 19 个（10、20、21 留空/注释）；`lib.rs:362-397` 的风阈值、`sand.glsl:36-133` 的渲染分支、`gradientSubtract.glsl:28-38` 的边界分类都按 id 直接对应。

| id | 名称 | 类别 | 主寄存器语义 | 一句话行为 | 规则函数 |
|---:|---|---|---|---|---|
| 0 | Empty | 空 | — | 空气；`update` 为空 | `Empty => {}` |
| 1 | Wall | 静态 | — | 永不移动/反应，风阈值 500 | `Wall => {}` |
| 2 | Sand | 颗粒 | `ra` 色相 | 下落/斜滑，可沉入水/气/油/酸（交换） | `update_sand` |
| 3 | Water | 液体 | `ra`: 极性+色相；`rb`: 滑动惯性 3/6 | 下落、斜滑、水平滑 1–2 格、`ra` 奇偶定向、向邻水传播 opinion | `update_water` |
| 4 | Gas | 气体 | `rb`: 分子数 1..5 | 向上/随机飘散，`rb` 控制分裂，与轻气合并 | `update_gas` |
| 5 | Cloner | 工具 | `rb`: 被克隆物种 id | 接触首个非 Empty/Cloner/Wall 物种后记住；按 10% 概率在 3×3 空位克隆 | `update_cloner` |
| 6 | Fire | 能量 | `ra`: 剩余寿命；`rb` 恒 0 | 每 tick `ra-=1..3`，`ra<5` 或遇水熄灭；点燃 Gas/Dust；`burns` 注入烟/压力/上升风 | `update_fire` |
| 7 | Wood | 可燃固体 | `rb`: 燃烧倒计时（90 起） | 遇火/熔岩 → `rb=90`；`rb>1` 递减，每 4 tick 在空位生火；遇水淬灭 | `update_wood` |
| 8 | Lava | 液体/热源 | `ra` 色相 | 慢流（下/斜/横）；点燃 Gas/Dust；遇水 → Stone 并消耗水；持续写 `burns` | `update_lava` |
| 9 | Ice | 固体/温度 | `ra`/`rb` 透传 | 高压化水、遇火熔水；邻水 7% 概率冻结成冰 | `update_ice` |
| 10 | *(Sink，已移除)* | — | — | 枚举留洞；`sand.glsl:92-95` 仍有 type==10 渲染分支 | — |
| 11 | Plant | 生命 | `ra`: 高度/能量（>50 生长）；`rb`: 燃烧倒计时 | 沿 Wood 蔓延（`ra` 漂移 ±7）；邻水/菌时蔓延；`ra>50` 向下生长；燃烧时生火 | `update_plant` |
| 12 | Acid | 液体/腐蚀 | `ra`: 剩余酸度（每次腐蚀 -60） | 下落/横移；被堵时腐蚀邻格（优先下、侧、上），低于 80 消失 | `update_acid` |
| 13 | Stone | 颗粒/固体 | `ra` 色相 | 拱形支撑（左上+右上皆石则不动）；高压变沙；否则像沙一样下落/置换 | `update_stone` |
| 14 | Dust | 颗粒/炸药 | `ra` 色相→火寿命 | 像沙下落、浮于水；高压变火并写爆炸 `burns` | `update_dust` |
| 15 | Mite | 生物 | `ra`: 朝向 0..2；`rb`: 跳跃剩余高度 | 横向走、遇障跳、吃 Dust/Plant/Wood/Seed、怕火/水/油、冰上滑、三面被围会死 | `update_mite` |
| 16 | Oil | 液体/可燃 | `rb`: 燃烧倒计时（50 起） | 遇火/熔岩/燃烧的油点燃；`rb>1` 递减并冒烟（75% 概率生火）；遇水熄灭 | `update_oil` |
| 17 | Rocket | 工具/弹道 | `rb`: 目标物种（100 未定）；`ra`: 阶段+方向 | 初始化→下落→遇物记物种→选 8 向发射→飞行中每步生成目标物种、20% 左/右转、前有障碍则 fizzle | `update_rocket` |
| 18 | Fungus | 生命/扩散 | `ra`: 能量（>120 生长）；`rb`: 燃烧倒计时（10 起） | 向非空/非菌/非火/非冰邻居扩散；啃木；`ra>120` 向空位生长；燃烧 | `update_fungus` |
| 19 | Seed | 生命/种子 | `rb`: 生长能量（0=下落，1..253=已扎根）；`ra`: 高度（>60 抽茎，>40 开花，≤40 繁殖） | 落到 Sand/Plant/Fungus 上获随机 `rb`；抽茎变 Plant；开花；遇水生成新 Seed | `update_seed` |


### 3.4 17 个 `update_*` 规则的逐条精读

以下每条按“入口锚点—行为/状态机—关键常量—伪代码—备注”记录。所有规则都只通过 `SandApi`（`get(dx,dy)`、`set(dx,dy,Cell)`、`get_fluid()`、`set_fluid(Wind)`、`rand_int(n)`、`once_in(n)`、`rand_dir()`、`rand_dir_2()`、`rand_vec()`、`rand_vec_8()`）与外界交互；`set` 过的格都会被打上 `clock=gen+1`，同 pass 内不再执行规则。

#### 1) `update_sand`（`species.rs:69-89`）
- 行为：取 `dx = api.rand_dir_2()`（±1）。读正下方 `nbr = api.get(0,1)`：
  - `nbr` 为 `Empty` → `set(0,0,EMPTY)` + `set(0,1,cell)`（下落）；
  - 否则 `(dx,1)` 为 `Empty` → 斜落；
  - 否则 `nbr` 属于 `{Water, Gas, Oil, Acid}` → 与下方交换（`set(0,0,nbr); set(0,1,cell)`），沙子下沉；
  - 否则 `set(0,0,cell)`（原地写回，仅刷新 clock）。
- 常量：无；`ra` 仅作色相/随机。
- 伪代码：`if below==Empty: move(0,1) elif diag==Empty: move(dx,1) elif below in fluids: swap(0,1) else keep`。

#### 2) `update_dust`（`species.rs:91-128`）
- 行为：`dx = api.rand_dir()`；`let fluid = api.get_fluid();`
  1. `if fluid.pressure > 120` → 自身变 `Fire { ra: 150 + cell.ra/10, rb: 0, clock: 0 }`，`set_fluid(Wind{dx:0,dy:0,pressure:80,density:5})`，return。即“高压→爆燃”。
  2. 否则像沙一样：下方 `Empty` 下落；下方 `Water` → 与水上浮（`set(0,0,nbr); set(0,1,cell)`）；`(dx,1)` 空 → 斜落；否则原地。
- 常量：压力阈值 `120`；火初始 `ra = 150 + ra/10`（ra 上限 255 → 最多 175）；爆炸 `burns{pressure:80, density:5}`。
- 备注：`fluid` 是 `winds` 快照（上一帧 GPU）；`ra` 在 `paint` 时被赋予 60+size+rand*30+|gen%127-60|，范围约 60..190。

#### 3) `update_stone`（`species.rs:130-165`）
- 行为：
  1. 拱形支撑判定：`if api.get(-1,-1).species == Stone && api.get(1,-1).species == Stone { return; }`——左上与右上都是石头时本格不动（可悬空成拱）。
  2. `let fluid = api.get_fluid(); if fluid.pressure > 120 && api.rand_int(1) == 0 { 变 Sand { ra: cell.ra, rb: 0, clock: 0 }; return; }`。
  3. 否则像沙一样下落（下方 Empty）、与 `{Water,Gas,Oil,Acid}` 交换、斜落失败则原地。
- 常量：压力阈值 120；`rand_int(1)==0` 恒真（`gen_range(0..1)` 只可能返回 0，见 §12 避坑）。
- 备注：第 1 步的支撑判定先于压力判定，因此成拱的石块永远不会被压力判定到；未成拱的石头在“压力字节>120”时直接变沙。

#### 4) `update_water`（`species.rs:167-282`，全项目最复杂的流体拟态规则）
- 行为分四段：
  1. **下落**：`let mut dx = api.rand_dir(); let below = api.get(0,1); let dx1 = api.get(dx,1);`
     - `below` 为 `Empty` 或 `Oil` → `set(0,0,below);` 若 `api.once_in(20)`（5% 概率）则重掷 `ra = 100 + rand_int(50)`（“下落时随机化方向”，`176-179`）；`set(0,1, Cell{ra, ..cell})`，return。注意把 `below` 写回自身位置，实现与水/油交换（水沉油浮）。
     - `elif dx1` 为 `Empty` 或 `Oil` → 斜落（与 `dx1` 交换）。
     - `elif api.get(-dx,1)` 为 `Empty` → 反向斜落。
  2. **定向**：`let left = cell.ra % 2 == 0; dx = if left { 1 } else { -1 };`——`ra` 最低位决定水平倾向；`dx0 = get(dx,0)`、`dxd = get(dx*2,0)`。
  3. **水平滑移 / opinion 传播**：
     - `if dx0.species == Empty && dxd.species == Empty`：`set(0,0,dxd)`（即把原地置空）+ `set(2*dx, 0, Cell{ rb: 6, ..cell })`（一次滑两格并记 `rb=6`）；随后 `let (dx,dy)=api.rand_vec_8(); let nbr=api.get(dx,dy);` 若 `nbr` 是 Water 且 `nbr.ra%2 != cell.ra%2`，则把邻居重写为 `Cell{ ra: cell.ra, ..cell }`（同化邻居的极性，`202-217`）。
     - `elif dx0.species == Empty || dx0.species == Oil`：`set(0,0,dx0)` + `set(dx,0, Cell{ rb: 3, ..cell })`（滑一格，记 `rb=3`）；同样在 `rand_vec_8` 邻水时传播 opinion（`221-234`）。
     - `elif cell.rb == 0`：若 `get(-dx,0)` 为 `Empty` → `bump`：`set(0,0, Cell{ ra: (cell.ra as i32 + dx) as u8, ..cell })`（把极性往反方向翻一次，`236-246`）。
     - `else`（滑不动且 `rb != 0`）：`set(0,0, Cell{ rb: cell.rb - 1, ..cell })`（减少惯性，`247-257`）。
  4. `species.rs:258-281` 是被注释掉的早期 opinion 扩散实验（`once_in(8)` 双向平均、`once_in(2)` 单向学习）。
- 状态机：`ra` 奇偶 = 水平倾向（opinion），`rb` = 滑移惯性/冷却（3 或 6，逐 tick 递减到 0 后才允许 bump）；移动后 `rb` 重置为 3/6，所以水会“滑几步停一下再滑”。
- 常量：`once_in(20)`（5% 重掷 `ra`）、`rb:6`（双格滑）、`rb:3`（单格滑）、`ra ∈ 100..150`（重掷范围）、`ra%2` 极性。
- 伪代码：
  ```
  dx = rand_dir()
  if below in {Empty, Oil}: swap_down(); if 5%: ra = 100+rand(50); return
  if (dx,1) in {Empty, Oil}: swap(dx,1); return
  if (-dx,1) == Empty: move(-dx,1); return
  dir = (ra even ? +1 : -1)
  if (dir,0)==Empty and (2*dir,0)==Empty:
      move(2*dir, 0, rb=6); spread_opinion(8邻域)
  elif (dir,0) in {Empty, Oil}:
      swap(dir,0, rb=3); spread_opinion(8邻域)
  elif rb == 0 and (-dir,0)==Empty:
      ra += dir              # bump: 翻转倾向
  else if rb != 0:
      rb -= 1
  ```
- 备注：`set(0,0,dxd)` 在 `dxd` 为 Empty 时等价于把原格置空；若 `-dx,1` 分支命中则不会改 `rb`，水会连续下落。

#### 5) `update_oil`（`species.rs:284-368`）
- 行为：
  1. `let rb = cell.rb; let (dx,dy) = api.rand_vec(); let mut new_cell = cell; let nbr = api.get(dx,dy);`
  2. 点燃：`if rb == 0 && nbr.species == Fire || nbr.species == Lava || (nbr.species == Oil && nbr.rb > 1 && nbr.rb < 20)` → `new_cell = Oil{ ra, rb: 50, clock: 0 }`。注意运算符优先级：`(rb==0 && Fire) || Lava || (Oil && 1<rb<20)`——被引燃的油会把 `rb` 设为 50 形成“火线传播”。
  3. `if rb > 1`：`new_cell = Oil{ ra, rb: rb-1, clock: 0 }`；`set_fluid(Wind{dx:0,dy:10,pressure:10,density:180})`（每 tick 冒烟）；`if rb % 4 != 0 && nbr.species == Empty && nbr.species != Water`（`!= Water` 冗余）→ `set(dx,dy, Fire{ ra: 20+rand_int(30), rb:0, clock:0 })`（3/4 的 tick 在随机邻居点生火）；`if nbr.species == Water` → `new_cell = Oil{ ra: 50, rb: 0, clock: 0 }`（水熄火并重置颜色）。
  4. `else if rb == 1`：`set(0,0, Cell{ species: Empty, ra: cell.ra, rb: 90, clock: 0 })`，return（烧完消失，残留一个带 `rb=90` 的 Air 槽位，渲染上不可见）。
  5. 移动：优先 `(0,1)` 下落、`(dx,1)`、`(-dx,1)` 斜落、`(dx,0)`、`(-dx,0)` 横流，均要求目标为 `Empty`；否则 `set(0,0,new_cell)`。
- 常量：点燃后 `rb=50`；烟 `burns{dy:10,pressure:10,density:180}`；生火概率 3/4；火 `ra=20+rand(30)`；水冷却 `ra=50`。
- 备注：`new_cell` 在点燃分支里写 `rb:50`，但在同一 tick 的 `if rb > 1` 分支会被旧 `rb-1` 覆盖，所以旧 `rb>1` 的油不会被“重置回 50”；真正的点燃只对 `rb ∈ {0,1}` 生效。

#### 6) `update_gas`（`species.rs:370-413`）
- 行为：`let (dx,dy) = api.rand_vec(); let nbr = api.get(dx,dy);`
  1. `if cell.rb == 0 { api.set(0,0, Cell{ rb: 5, ..cell }); }`——初始化分子数 5（注意这里用 `cell.rb` 判断，仍继续执行后续分支，但后面用 `cell.rb` 的原值比较）。
  2. `if nbr.species == Empty`：`if cell.rb < 3`（单分子）→ `set(0,0,EMPTY); set(dx,dy,cell)`（整团飘走）；`else`（rb≥3）→ `set(0,0, Cell{ rb: 1, ..cell }); set(dx,dy, Cell{ rb: cell.rb - 1, ..cell })`（分裂：留 1 个、飘走 rb-1 个）。
  3. `elif (dx!=0 || dy!=0) && nbr.species == Gas && nbr.rb < 4` → 合并：`set(0,0,EMPTY)`；`set(dx,dy, Cell{ rb: nbr.rb + cell.rb, ..cell })`（两气体分子数相加）。
  4. 其他情况什么都不写（原地不动）。
- 常量：初始/补充 `rb=5`；单分子阈值 `rb<3`；可合并上限 `nbr.rb<4`。
- 备注：`rand_vec()` 有 1/9 概率返回 `(0,0)`，此时 `nbr` 是自身，`nbr.species == Gas && nbr.rb < 4` 不会命中（自身 rb=5 或刚设 1）；若 `rb<3` 且 `(0,0)` 空？不会，自身非空；`Empty` 分支不会走。注释 `374-379` 保留了未实现的 `set_fluid` 片段。

#### 7) `update_cloner`（`species.rs:428-471`）
- 行为：
  - `let mut clone_species = unsafe { mem::transmute(cell.rb as u8) };`（未校验地把 `rb` 当 `Species`）。
  - 双重循环 `for dx in [-1,0,1] { for dy in [-1,0,1] { ... } }`（3×3，含自身）：
    - `if cell.rb == 0`（未记录目标）：取邻居 `nbr_species`；若它不是 `Empty`/`Cloner`/`Wall` → 记 `clone_species = nbr_species`，`set(0,0, Cell{ species: cell.species, ra: 200, rb: clone_species as u8, clock: 0 })`，`break`（只跳出内层）。
    - `else`（已记录目标）：`if api.rand_int(100) > 90 && api.get(dx,dy).species == Empty`（10% 概率）→ 在空位生成 `Cell{ species: clone_species, ra: 80+rand_int(30)+|gen%127-60|, rb: 0, clock: 0 }`，`break`。
- 常量：3×3 邻域；克隆概率 10%（`rand_int(100) > 90`）；新元素 `ra = 80..109 + 0..60`；`ra=200` 标记已锁定目标。
- 备注：`transmute` 在 `rb` 为任意非合法判别值时是 UB（见 §12）；`cell.rb==0` 时 `clone_species` 先被 transmute(0)=Empty 再在找到邻居时覆盖。

#### 8) `update_rocket`（`species.rs:473-589`）
- 注释自述：“rocket has complicated behavior that is staged piecewise in ra. it would be awesome to diagram the ranges of values and their meaning”（`474-475`）。
- 状态机：
  1. 初始化：`if cell.rb == 0 { set(0,0, Cell{ ra: 0, rb: 100, ..cell }); return; }`（`rb=100` 表示目标未定）。
  2. `let clone_species = if cell.rb != 100 { unsafe { mem::transmute(cell.rb as u8) } } else { Species::Sand };`（默认 Sand）。
  3. `let (sx,sy) = api.rand_vec(); let sample = api.get(sx,sy);`
     - `if cell.rb == 100 && sample` 非 `Empty/Rocket/Wall/Cloner` → `set(0,0, Cell{ ra: 1, rb: sample.species as u8, ..cell }); return;`（记下首个接触的物种）。
  4. 按 `ra` 分支：
     - `ra == 0`：像沙一样下落/斜落/与 `{Water,Gas,Oil,Acid}` 交换/原地（`520-539`）。
     - `ra == 1`：`set(0,0, Cell{ ra: 2, ..cell })`（发射预备）。
     - `ra == 2`：`let (mut dx, mut dy) = api.rand_vec_8();` 若 `api.get(dx,dy)` 非空则反向 `dx*=-1; dy*=-1;`；`set(0,0, Cell{ ra: 100 + join_dy_dx(dx,dy), ..cell })`（把 3×3 方向编码进 `ra ∈ 100..108`）。
     - `ra > 50`（即飞行态）：`let (dx,dy) = split_dy_dx(cell.ra - 100);` 取前方 2 格 `nbr = api.get(dx, dy*2)`；若它是 `Empty/Fire/Rocket` → `set(0,0, Cell::new(clone_species)); set(0, dy, Cell::new(clone_species));`（在当前格与前方 1 格各生成一个目标物种，`Cell::new` 用 JS 随机给 `ra=100..150`）；再选下一方向：`match api.rand_int(100) % 5 { 0 => adjacency_left((dx,dy)), 1 => adjacency_right((dx,dy)), _ => (dx,dy) }`（20% 左转、20% 右转、60% 直行），`set(dx, dy*2, Cell{ ra: 100+join_dy_dx(ndx,ndy), ..cell })` 把火箭本体推到前方 2 格；否则（前方不可入）→ `set(0,0,EMPTY)`（fizzle）。
     - `3 ≤ ra ≤ 50`：无任何分支命中（不写回，仅靠 `cell.clock` 已过期？实际不做任何事，下 tick 仍按 fresh cell 进入同一判断）——状态机空洞[归纳]。
- 常量：`rb=100` 未定目标、默认 `Sand`；`ra` 阶段 0/1/2/>50；前进步长 `dy*2`（2 格）；转向概率 1/5、1/5；`Cell::new` 的 `ra=100+random()*50`（`lib.rs:39-46`）。
- 备注：`adjacency_left/right`（`utils.rs:3-28`）是八邻域环上的转向查表；`join_dy_dx(dx,dy) = (dx+1)*3 + (dy+1)`（`utils.rs:29-31`），`split_dy_dx` 为其逆（`33-41`）。

#### 9) `update_fire`（`species.rs:591-630`）
- 行为：
  1. `let ra = cell.ra; let mut degraded = cell.clone(); degraded.ra = ra - (2 + api.rand_dir()) as u8;`——每 tick 消耗 1–3 点 `ra`（`rand_dir ∈ {-1,0,1}`；`ra < 3` 时 u8 下溢回绕，但随后 `ra < 5` 分支会熄灭）。
  2. `let (dx,dy) = api.rand_vec();`
  3. `api.set_fluid(Wind{dx:0, dy:150, pressure:1, density:120});`——持续注入上升风与烟。
  4. 若 `api.get(dx,dy).species` 是 `Gas` 或 `Dust` → 把该邻居变成 `Fire{ ra: (150 + (dx+dy)*10) as u8, rb:0, clock:0 }`（`dx+dy ∈ -2..2` → `ra ∈ 130..170`），并 `set_fluid(Wind{dx:0,dy:0,pressure:80,density:40})`（点燃瞬间的压力脉冲）。
  5. 寿命与移动：`if ra < 5 || api.get(dx,dy).species == Water { set(0,0,EMPTY); }`；`else if api.get(dx,dy).species == Empty { set(0,0,EMPTY); set(dx,dy,degraded); }`（向上/随机空位扩散，因为 `rand_vec` 偏向各方向）；`else { set(0,0,degraded); }`。
- 常量：`ra` 初始（`paint` 或 `Cell::new`）约 60..190；消耗 1–3/tick；熄灭阈值 `ra<5`；`burns` 火焰 `dy:150, pressure:1, density:120`；点燃脉冲 `pressure:80, density:40`；新生火 `ra=150+(dx+dy)*10`。
- 备注：火把邻居 `Gas/Dust` 变成火时，邻居被 `set` 打上 clock 戳，跳过本 pass 的自身更新。

#### 10) `update_lava`（`species.rs:632-678`）
- 行为：
  1. `api.set_fluid(Wind{dx:0, dy:10, pressure:0, density:60});`
  2. `let (dx,dy) = api.rand_vec();`
  3. 若邻居 `Gas/Dust` → 邻居变 `Fire{ ra: 150+(dx+dy)*10, rb:0, clock:0 }`。
  4. `let sample = api.get(dx,dy);`
     - `if sample == Water` → 自身变 `Stone{ ra: 150+(dx+dy)*10, rb:0, clock:0 }`，且 `api.set(dx,dy,EMPTY)`（水被消耗）。
     - `elif api.get(0,1) == Empty` → 下落；
     - `elif api.get(dx,1) == Empty` → 斜落；
     - `elif api.get(dx,0) == Empty` → 横流（注意熔岩**不能主动移动**，只在 `Empty` 上流；且一次只能走一格，比水慢得多）；
     - `else` → 原地。
- 常量：`burns{dy:10,density:60}`；新生火/石 `ra=150+(dx+dy)*10`。
- 备注：熔岩不读取 `rb`；`rand_dir` 未使用（用 `rand_vec` 9 方向，1/9 概率 `(0,0)` 使 `sample` 为自身、`dx=dy=0` 时 `get(0,0)` 为自身非 Empty，不影响水判定）。


#### 11) `update_wood`（`species.rs:680-754`）
- 行为：`let rb = cell.rb; let (dx,dy) = api.rand_vec(); let nbr_species = api.get(dx,dy).species;`
  1. `if rb == 0 && nbr_species == Fire || nbr_species == Lava` → `set(0,0, Wood{ ra: cell.ra, rb: 90, clock: 0 })`（着火）。
  2. `if rb > 1`：`set(0,0, Wood{ ra, rb: rb-1, clock: 0 })`；
     - `if rb % 4 == 0 && nbr_species == Empty` → `set(dx,dy, Fire{ ra: 30+rand_int(60), rb:0, clock:0 })`（每 4 tick 在随机空位生火，`ra ∈ 30..89`）；
     - `if nbr_species == Water` → `set(0,0, Wood{ ra: 50, rb: 0, clock: 0 })` 并 `set_fluid(Wind{dx:0,dy:0,pressure:0,density:220})`（灭火并产生大量“蒸汽”密度）。
  3. `else if rb == 1` → `set(0,0, Cell{ species: Empty, ra: cell.ra, rb: 90, clock: 0 })`（烧尽消失）。
  4. 其它（`rb==0` 且未着火）：不做任何写入。
- 状态机：`rb=0` 未燃；`rb=90` 点燃；每 tick 减 1；`rb==1` 消失。`ra` 只透传。
- 常量：燃烧时长 90 tick；生火周期每 4 tick、`ra=30+rand_int(60)`；遇水淬灭 `ra=50`、`burns density=220`。
- 备注：优先级问题：`rb==0 && Fire || Lava` 中 Lava 分支与 `rb` 无关；但因后续 `if rb>1`/`else if rb==1` 以旧 `rb` 重写，除多一次 `set`（额外打戳/覆盖）外最终结果与加括号基本一致（`rb>1` → 变 `rb-1`，`rb==1` → 变 Empty，`rb==0` → 保持 `rb=90`）。

#### 12) `update_ice`（`species.rs:755-800`）
- 行为：
  1. `let (dx,dy) = api.rand_vec(); let i = api.rand_int(100); let fluid = api.get_fluid();`
  2. `if fluid.pressure > 120 && api.rand_int(1) == 0` → 自身变 `Water{ ra: cell.ra, rb: 0, clock: 0 }`，return（高压融化）。
  3. `let nbr_species = api.get(dx,dy).species;`
     - `if Fire || Lava` → 自身变 `Water{ ra: cell.ra, rb: cell.rb, clock: 0 }`；
     - `elif Water && i < 7` → 把 `(dx,dy)` 的水变成 `Ice{ ra: cell.ra, rb: cell.rb, clock: 0 }`（7% 概率冻结蔓延）。
- 常量：压力阈值 120；冻结概率 7%（`rand_int(100) < 7`）；不移动（冰是静态固体，可被 `paint` 放置）。
- 备注：融化/冻结是单向相变；没有“低温”环境量，冰只能在接触 Fire/Lava 时融化或靠压力；水的冻结不需要温度。

#### 13) `update_plant`（`species.rs:802-928`）
- 行为（拆四段）：
  1. **初始化与燃烧**：`let rb = cell.rb; let mut i = api.rand_int(100); let (dx,dy) = api.rand_vec(); let nbr_species = api.get(dx,dy).species;`
     - `if rb == 0 && nbr_species == Fire || nbr_species == Lava` → `set(0,0, Plant{ ra, rb: 20, clock: 0 })`（植物着火 `rb=20`）。
  2. **沿木蔓延**：`if nbr_species == Wood { let (dx,dy) = api.rand_vec(); let drift = (i%15)-7; let newra = (cell.ra as i32 + drift) as u8; if api.get(dx,dy).species == Empty { set(dx,dy, Plant{ ra: newra, rb: 0, clock: 0 }) } }`——植物碰到木头会以 ±7 的色相/能量漂移长到空位（注意 `i` 是 0..99，漂移范围为 -7..7）。
  3. **遇水/菌蔓延**：`if api.rand_int(100) > 80 && (nbr_species == Water || nbr_species == Fungus && (api.get(-dx,dy) 为 Empty/Water/Fungus))` → 重掷 `i`，`drift=(i%15)-7`，`newra=ra+drift`；`set(dx,dy, Cell{ ra: newra, rb: 0, ..cell })`（复制自身到 `dx,dy`）；`set(-dx, dy, EMPTY_CELL)`（凭空消耗对面一格——类似“吸收”）。条件里 `&&` 优先级高于 `||`，实际为 `Water || (Fungus && 对面空/水/菌)`。
  4. **燃烧衰减**：`if rb > 1 { set(0,0, Cell{ ra, rb: rb-1, ..cell }); if nbr_species == Empty { set(dx,dy, Fire{ ra: 20+rand_int(30), rb:0, clock:0 }) } if nbr_species == Water { set(0,0, Cell{ ra: 50, rb: 0, ..cell }) } } else if rb == 1 { set(0,0, EMPTY_CELL); }`——着火时每 tick 都有机会在随机空位生火（`ra=20..49`），遇水熄灭并把 `ra` 置 50。
  5. **生长/下垂**（`species.rs:899-927`）：`let ra = cell.ra; if ra > 50 && api.get(1,1) != Plant && api.get(-1,1) != Plant { if api.get(0,1) == Empty { let i = (Math.random()*Math.random()*100.) as i32; let dec = api.rand_int(30) - 20; if i + ra > 165 { set(0,1, Cell{ ra: (ra + dec) as u8, ..cell }) } } else { set(0,0, Cell{ ra: (ra-1) as u8, ..cell }) } }`——`ra>50` 且下方左右没有植物时，向下（+y）生长：用两个均匀随机数相乘得到偏向 0 的分布（均值约 25），加 `ra` 超过 165 才生长，生长时 `ra` 变化 `-20..+9`；若被挡则 `ra -= 1`（逐渐失去生长力）。
- 状态机：`ra` 同时是“高度/寿命/色相”——从种子转成 Plant 时被设为 `80+rand_int(30)`（`species.rs:995`），之后靠生长递减；`rb` 是燃烧倒计时（0 未燃，20 点燃）。
- 常量：燃烧 `rb=20`、每 tick 生火 `ra=20+rand(30)`、遇水 `ra=50`；生长阈值 `ra>50`、判定 `random*random*100 + ra > 165`、`dec = rand_int(30)-20`；木蔓延漂移 `±7`；水/菌蔓延概率 `>80`（约 19%）。
- 备注：`ra` 漂移直接当色相，因此一株植物色彩连续渐变；`set(-dx,dy,EMPTY)` 可能抹掉非 Empty 的东西（包括别的植物）——这是“有机扩散”的副作用[归纳]。

#### 14) `update_seed`（`species.rs:930-1044`）
- 行为分“下落态 `rb==0`”与“生长态 `rb>0`”：
  1. 公共：`let rb = cell.rb; let ra = cell.ra; let (dx,dy) = api.rand_vec(); let nbr_species = api.get(dx,dy).species;`
     - `if nbr_species == Fire || Lava` → 自身变 `Fire{ ra: 5, rb: 0, clock: 0 }`，return（种子极易燃）。
  2. **下落态**（`rb == 0`，`951-981`）：
     - `let dxf = api.rand_dir(); let nbr_species_below = api.get(dxf, 1).species;`
     - 若下方（斜下方优先）是 `Sand`/`Plant`/`Fungus` → `let rb = (api.rand_int(253)+1) as u8; set(0,0, Cell{ rb, ..cell }); return;`（扎根，获得 1..253 的生长能量，`ra` 保留）。
     - 否则像沙一样：正下方 `Empty` 下落；`(dxf,1)` 空斜落；下方为 `{Water,Gas,Oil,Acid}` 交换；否则原地。
  3. **生长态**（`rb > 0`）：
     - `if ra > 60`（抽茎，`983-1009`）：`let dxr = api.rand_dir(); if api.rand_int(100) > 75`（25% 概率/tick）：若 `(dxr,-1)`（上方）为 `Empty/Sand/Seed` 且 `(1,-1)`、`(-1,-1)` 都不是 `Plant` → `let ra = ra - rand_int(10); set(dxr,-1, Cell{ ra, ..cell });`（向上长出一节，能量略减）；同时 `set(0,0, Plant{ ra: 80+rand_int(30), rb: 0, clock: 0 })`（原地变成植物）；否则 `set(0,0, EMPTY_CELL)`（被堵则枯萎消失）。
     - `elif ra > 40`（开花，`1011-1036`）：`let (mdx,mdy) = api.rand_vec(); let (ldx,ldy) = adjacency_left((mdx,mdy)); let (rdx,rdy) = adjacency_right((mdx,mdy));` 若 `(mdx,mdy)` 为 `Empty` 或 `Plant` 且左/右至少一个为 `Empty`：`let i = (Math.random()*Math.random()*100.) as i32; let dec = 9 - api.rand_int(3);`（`dec ∈ 6..8`）；`if i + ra > 100` → `set(mdx,mdy, Cell{ ra: ra - dec, ..cell })`（在周围长出花瓣，颜色随 `ra` 递减变化）。
     - `else`（`ra ≤ 40`，繁殖，`1037-1041`）：`if nbr_species == Water → set(dx,dy, Cell::new(Species::Seed))`（遇水抛出新的种子，`Cell::new` 随机 `ra`）。
- 状态机：`rb=0` 下落；落在肥沃物上 → `rb=1..253`（能量/寿命）；`ra` 从 `paint` 的随机值（通常 60..190）开始，抽茎/开花阶段消耗；`ra` 从 >60 → 40..60 → ≤40 的过程对应“茎→花→繁殖”。
- 常量：扎根能量 `rand_int(253)+1`；抽茎阈值 `ra>60`、概率 `rand_int(100)>75`、生长 `ra - rand_int(10)`、转 Plant `ra=80+rand(30)`；开花阈值 `ra>40`、`i = random*random*100`、`ra > 100` 判定、`dec=9-rand(3)`；繁殖阈值 `ra≤40`。
- 备注：`set(0,0, EMPTY_CELL)` 在抽茎被堵时直接删除种子；开花态与抽茎态共享 `rb` 能量但从不递减 `rb`（`rb` 只决定“已扎根”与下落/生长切换）。

#### 15) `update_fungus`（`species.rs:1046-1172`）
- 行为：
  1. `let rb = cell.rb; let (dx,dy) = api.rand_vec(); let nbr_species = api.get(dx,dy).species;`
     - `if rb == 0 && nbr_species == Fire || nbr_species == Lava` → `set(0,0, Fungus{ ra, rb: 10, clock: 0 })`（着火 `rb=10`）。
  2. `let mut i = api.rand_int(100);`
     - **无差别扩散**（`1066-1087`）：`if nbr_species != Empty && != Fungus && != Fire && != Ice` → 重新 `rand_vec()`，`drift = (i%15)-7`，`newra = ra+drift`；若新邻居是 `Empty` → `set(dx,dy, Fungus{ ra: newra, rb: 0, clock: 0 })`。即菌只在“有非空邻居（可附着物）”时向旁边空位扩散。
     - **啃木**（`1089-1107`）：`if i > 9 && nbr_species == Wood && api.get(-dx,dy).species == Wood && api.get(dx,-dy).species == Wood && api.get(dx,dy).ra % 4 != 0` → 重掷 `i`，`drift=(i%15)-7`，`set(dx,dy, Cell{ ra: newra_as_u8, rb: 0, ..cell })`——把 `(dx,dy)` 的木头直接替换成菌（条件要求周围三面木头且目标木头的 `ra%4 != 0`，用于控制纹理/形态）。
  3. **燃烧**（`1109-1145`）：同木/植物：`rb>1` 递减并每次以 100% 概率在随机空位生 `Fire{ ra: 10+rand_int(10) }`；遇水 `ra=50, rb=0`；`rb==1` → Empty。
  4. **生长**（`1147-1171`）：`if ra > 120`：`rand_vec()` 得 `(mdx,mdy)`，左右邻 `adjacency_left/right`；若 `(mdx,mdy)` 为 `Empty` 且左右都不是 `Fungus` → `let i = random*random*100; let dec = 15 - rand_int(20);`（`dec ∈ -4..15`）；`if i + ra > 165` → `set(mdx,mdy, Cell{ ra: ra - dec, ..cell })`（向空位长出菌丝/伞盖，`ra` 可增可减）。
- 状态机：`ra` 能量/色相（>120 生长，燃烧/遇水改 50）；`rb` 燃烧倒计时（0/10）。
- 常量：着火 `rb=10`；生火 `ra=10+rand(10)`；生长阈值 `ra>120`、`random*random*100 + ra > 165`、`dec=15-rand(20)`；砍木条件 `i>9`、目标 `ra%4 != 0`。
- 备注：注意 `newra = (cell.ra as i32 + drift) as u8` 在 `1096-1097` 定义后用于 `Cell{ ra: newra, ...}`；若 `ra` 很小且 `drift` 为负，`as u8` 会回绕成接近 255 的大值，是潜在的“颜色/能量跳变”来源[推断]。

#### 16) `update_acid`（`species.rs:1174-1216`）
- 行为：
  1. `let dx = api.rand_dir(); let ra = cell.ra; let mut degraded = cell.clone(); degraded.ra = ra - 60; if degraded.ra < 80 { degraded = EMPTY_CELL; }`——每次腐蚀 `ra` 减 60；若新值 `<80` 则变 Empty（原设计：腐蚀一次后基本耗尽）。
  2. 移动：`if api.get(0,1) == Empty` 下落；`elif api.get(dx,0) == Empty` 横移；`elif api.get(-dx,0) == Empty` 反向横移；`else` 被堵 → 腐蚀：
     - 优先级：下方 `(0,1)` 若既非 Wall 也非 Acid → 自身 Empty，下方置 `degraded`；
     - 否则 `(dx,0)` 非 Wall/Acid → 自身 Empty，侧方置 `degraded`；
     - 否则 `(-dx,0)` 非 Wall/Acid → 同理；
     - 否则 `(0,-1)` 非 Wall/Acid/Empty → 上方置 `degraded`；
     - 否则原地 `set(0,0,cell)`。
- 状态机：`ra` 是酸度（`paint` 给 60+size+rand*30+|gen%127-60|，最小约 61、最大约 188）；一次腐蚀 -60；只有 `ra ≥ 140` 的酸能腐蚀两次（140→80→20 → Empty）。
- 常量：每次腐蚀 `-60`；消失阈值 `<80`；优先级 下 > 正向侧 > 反向侧 > 上。
- 备注：`ra - 60` 是 `u8` 减法，当 `ra < 60` 时回绕到 `196..255`，`<80` 判断为假，会得到“越用越强”的酸；正常 `paint` 的最小值 61 规避了这一点，但经 `Cloner`/`Rocket` 的 `Cell::new` 生成的酸 `ra ∈ 100..150` 也 ≥60；仅存档被篡改或 `ra` 被 `-` 到 <60 时才触发[推断]。

#### 17) `update_mite`（`species.rs:1218-1294`）
- 行为：
  1. 方向：`let mut i = api.rand_int(100); let mut dx = 0; if cell.ra < 20 { dx = (cell.ra as i32) - 1; } let mut dy = 1; let mut mite = cell.clone();`
  2. 跳跃状态机：`if cell.rb > 10 { mite.rb = mite.rb.saturating_sub(1); dy = -1; } else if cell.rb > 1 { mite.rb = mite.rb.saturating_sub(1); } else { dx = 0; }`——`rb>10`：向上跳（dy=-1）并递减；`2..=10`：普通下落（dy=1）并递减；`rb<=1`：垂直（dx=0）。
  3. 感知采样：`let nbr = api.get(dx,dy); let sx = (i%3)-1; i = api.rand_int(1000); let sy = (i%3)-1; let sample = api.get(sx,sy).species;`
     - `sample` 为 `Fire/Lava/Water/Oil` → `set(0,0,EMPTY)`，return（死亡）；
     - `sample` 为 `Plant/Wood/Seed` 且 `i > 800` → `set(0,0,EMPTY); set(sx,sy,cell)`（啃食并移动过去），return；
     - `sample == Dust` → `set(sx,sy, if i > 800 { cell } else { EMPTY_CELL })`（80% 吃掉尘，20% 被炸没）。
  4. 行动：
     - `if nbr == Empty` → `set(0,0,EMPTY); set(dx,dy,mite)`（走/落到前方空位）。
     - `elif dy == 1 && i > 800`（前方被挡 → 跳）：`i = api.rand_int(100); let mut ndx = (i%3)-1; if i < 6 { ndx = dx; } mite.ra = (1+ndx) as u8; mite.rb = 10 + (i%10) as u8;`（记为跳跃高度 10..19，并选新朝向；`i<6` 即 6% 概率保持原方向），`set(0,0,mite)`。
     - `else`：若 `(-1,0)`、`(1,0)`、`(0,-1)` 三面都是 Mite → `set(0,0,EMPTY)`（挤死）；否则若正下方是 `Ice`：若 `(dx,0)` 为 Empty → 滑过去；否则原地；否则原地。
- 状态机：`ra` = 朝向（0..2 映射 dx=-1,0,1；<20 时生效）；`rb` = 跳跃剩余高度（>10 上升、2..10 下落、<=1 不走）；`i` 同时充当行为骰子。
- 常量：跳跃高度 `10 + (i%10)`；吃 Plant/Wood/Seed 阈值 `i>800`（`rand_int(1000)` 的 20%）；吃 Dust 阈值 `i>800`；保持方向概率 `i<6`（6%）；三种死亡（火/熔岩/水/油接触、被 3 只螨围住、吃 Dust 时 20% 概率被消耗）。
- 备注：`Mite` 是唯一“主动移动 + 感知 + 觅食”的单元，行为像网格里的 Langton 蚂蚁与细胞自动机的混合；没有目标寻路，只有 3×3 随机采样。

### 3.5 伪随机数的管理与确定性边界

- Rust 侧 `Universe.rng: SplitMix64`（`rand_xoshiro`），固定种子 `0x734f6b89de5f83cc`（`lib.rs:322`），只通过 `SandApi` 暴露：`rand_int(n)`（`gen_range(0..n)`）、`once_in(n)`（`rand_int(n)==0`）、`rand_dir()`（`rand_int(1000)%3-1`）、`rand_dir_2()`（`rand_int(1000)%2` → ±1）、`rand_vec()`（`rand_int(2000)%9` 映射 9 方向，含 `(0,0)` 约 1/9）、`rand_vec_8()`（`rand_int(8)` 均匀 8 向）（`lib.rs:120-167`）。
- **确定性被三处 JS 随机打破**：`Cell::new`（`lib.rs:42`，JS `Math.random()*50`），`paint`（`lib.rs:276`，`rng.gen::<f32>()` 其实用的是 Rust rng——注意 `paint` 用的是 `self.rng.gen::<f32>()` 而 `Cell::new` 用 JS random），`update_plant`/`update_seed`/`update_fungus`（`species.rs:905,1024,1158`，用 `js_sys::Math::random()*Math::random()*100`）。此外 `sandspiel.postgres`/存档只保存 `cells`，不保存 `rng` 状态、`generation`、`winds/burns`；加载后从固定种子重新开始，但 `clock` 原样恢复。
- `rand_int(1)` 恒返回 0（`gen_range(0..1)`），导致所有“`&& api.rand_int(1)==0`”的条件退化为恒真（`species.rs:136,762`）。


## 4. 实体、AI 与任务系统

- **没有实体系统**：没有 ECS、GameObject、句柄/ID 池、组件数组、实体管理器、销毁队列；所有“生命体”都是 `cells` 数组里的一个 4 字节 `Cell`。没有任务/工作队列、没有行为树/GOAP/效用 AI、没有寻路（无 A*、无流场）、没有空间哈希/四叉树（邻域访问就是 `get(x+dx,y+dy)` 的直接数组下标，O(1)）。
- 仅有的三类“类智能体”实现方式：
  1. **Mite（`species.rs:1218-1294`）**：3×3 随机采样感知（`sx=(i%3)-1, sy=(rand_int(1000)%3)-1`）→ 危险物（Fire/Lava/Water/Oil）即死；食物（Plant/Wood/Seed/Dust）按 20% 概率移动并吃掉；前方为空则走；被挡则用 `rb=10+(i%10)` 设跳跃高度并在下一 tick 向上跳；三面被同类围住则死。这是“反应式规则 + 有限状态（walk→hop→fall）”而非规划式 AI。
  2. **Rocket（`species.rs:473-589`）**：弹道状态机，阶段存于 `ra`：`0` 下落休眠、`1` 点火、`2` 选向、`>50` 飞行（`ra-100` 编码方向）。飞行时每步以 `rand_int(100)%5` 决定左转/右转/直行（各 20%/20%/60%），前方 2 格被挡即 fizzle。无目标追踪，本质是“会拐弯的克隆画笔”。
  3. **Seed/Plant/Fungus 的生长（`species.rs:802-1172`）**：用 `ra` 能量阈值（>60、>40、>120）、`random*random` 偏置骰子与邻域空位条件驱动“抽茎/开花/繁殖/蔓延”，类似 L-system 的概率版。
- 与 WorldBox-like 的实体层差距（[归纳]）：本项目没有可独立移动/携带状态/跨格寻路/有归属（国家、阵营、需求、任务）的实体；`Mite` 是唯一接近“creature”的东西，但仍与网格强耦合、没有 ID、不能跨区域调度。若要迁移，需要在其上另建实体层（或把实体也编码成网格单元 + 侧表）。

## 5. 宏观系统

- **不适用（游戏内）**：没有国家、文明、文化、宗教、经济、贸易、人口、政治、战斗、健康等宏观规则；没有时间尺度分层（如“每 N tick 宏观结算”）。唯一的“宏观”是生态式的局部涌现：水-冰-火-植物-种子-菌-螨的连锁反应（§3.4）以及压力驱动的相变（Stone/Ice 在 `winds.pressure>120` 时变化）。
- **平台层的宏观系统**（值得单独记录）：
  - 作品库与 Fork 树：`creations` 表有 `parent_id`、`children` 计数（`sandspiel.postgres:1-15`、`functions/src/index.ts:270-278`）；`GET /api/creations?parent=<id>` 查子作品（`index.ts:314-328`）；`Post.js:27-61` 递归加载父帖并在 UI 中形成 thread。
  - 排序与发现：`GET /api/creations` 支持 `user`、`parent`、`title`（Postgres 全文检索 `plainto_tsquery`，`index.ts:330-357`）、`d`（最近 N 天，最多 366，`358-388`）、`q=score`（高分 85 条，`389-423`）、默认（最新 85 条，`424-458`）、`q=toprecent`（后排序 `481-483`）；所有列表过滤 `rulings.bad='yes'` 的隐藏作品，并附带 `reportcount`。注意 `filteredCreations` 里 `return true; return reportcount < 100 || score + 1 > reportcount * 3;`（`index.ts:460-465`）——过滤逻辑被 `return true;` 短路，实际未生效（潜在坏味道）。
  - 投票/热度：`PUT /creations/:id/vote`（`index.ts:591-640`）要求邮箱验证、`votes(id,uid)` 唯一索引防重复、`score=score+1`；`GET /votes?ids=...` 批量查询（`565-589`）；`GET /trending` 用正则 `#([^\s.?!]+)` 从最近 1000 条标题统计出现 >2 次的热词（`840-865`）。
  - 审核与封禁：`PUT /creations/:id/report`（`678-731`，同 IP 2 小时 >100 次限流，`report_reply` 对被举报的“子回复”若父帖作者是举报人则自动 `rulings` 判坏，`642-676`）；`PUT /creations/:id/judge`（`733-783`，管理员 `ruling=2` 会封禁作者 `bans(user_id)` 并把其全部作品标记 hidden）；`PUT /creations/:id/ban-ip`（`785-836`，封 IP 与作者并隐藏该 IP 的所有作品）；`GET /reports`（`493-537`）。
  - 管理员白名单来自可选本地模块 `admin-list.ts`（不存在则无人是管理员，`functions/src/admin.ts:1-12`）；禁用 IP 段硬编码在 `functions/src/ranges.ts:1-17`。

## 6. 关键数据模型与数据结构

### 6.1 `Cell`（`crate/src/lib.rs:28-36`）

```rust
#[wasm_bindgen]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    species: Species,   // 1 字节，#[repr(u8)] 枚举
    ra: u8,             // register A：色相/年龄/能量/朝向/极性…
    rb: u8,             // register B：倒计时/跳跃高度/克隆目标/火箭目标/气体质量…
    clock: u8,          // 最近一次写入时的 generation+1（防同 pass 重入）
}
```

| 字段 | 类型 | 语义（按元素） | 内存偏移 | GPU 通道 | 存档字节 |
|---|---|---|---:|---|---:|
| `species` | `Species` (`#[repr(u8)]`) | 物种 id 0..19（10/20/21 留洞） | 0 | R | 0 |
| `ra` | `u8` | 通用寄存器 A；水=极性、火/酸=寿命、种子/植物/菌=能量/高度、螨=朝向、火箭=阶段+方向、沙/木/石/油/尘=色相或随机 | 1 | G | 1 |
| `rb` | `u8` | 通用寄存器 B；木/油/植物/菌=燃烧倒计时、种子/气体=能量/分子数、螨=跳跃高度、克隆机/火箭=物种 id、火箭未定=100、水=滑动惯性 | 2 | B | 2 |
| `clock` | `u8` | 写戳：`set` 时置 `generation+1`；入口 `clock - generation == 1` 跳过 | 3 | A | 3 |

- 容器：`Vec<Cell>`（`Universe.cells`），`#[repr(C)]` 保证 4 字节连续、无 padding；`cells()` 导出 `*const Cell`（`lib.rs:241-243`）。
- JS 侧以 `new Uint8Array(memory.buffer, universe.cells(), width*height*4)` 直接读写（`fluid.js:490-494`、`render.js:19`、`ui.js:173-177`）。这是 AoS 布局，但因为每格恰好 4 字节，AoS 同时就是 RGBA8 纹理的逐像素布局——AoS/SoA 之争在此被“4 字节紧致 AoS = 纹理像素”化解。

### 6.2 `Wind`（`crate/src/lib.rs:18-26`）与编码

```rust
#[wasm_bindgen]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind { dx: u8, dy: u8, pressure: u8, density: u8 }
```

| 字段 | 类型 | 语义 | 偏移 | 纹理通道 | 编码/解码 |
|---|---|---|---:|---|---|---|
| `dx` | `u8` | 速度纹理 x 分量（对应网格 y 方向速度） | 0 | R | `velocityOut`: `clamp(v, ±250)/500 + 0.5`；`blow_wind`: `wy = wind.dx - 126`；`gradientSubtract`: `velocity.yx += wind * -25` |
| `dy` | `u8` | 速度纹理 y 分量（对应网格 x 方向速度） | 1 | G | 同上；`wx = wind.dy - 126` |
| `pressure` | `u8` | 压力场（`velocityOut` 的 B 通道），规则用 `>120` 判定 | 2 | B | `clear.glsl` 读 `uWind.z` 作为压力源：`p = z*512; p*=p;` 后乘 `PRESSURE_DISSIPATION` |
| `density` | `u8` | 烟/密度源，`advection.glsl` 读 `uWind.w` 直接加进烟密度 | 3 | A | `velocityOut` 未写 A（输出 0）；GPU 回读的 `winds.density` 恒 0[归纳] |

- 容器：`Universe.winds`（GPU→CPU 回写）与 `Universe.burns`（CPU→GPU 源项），各 `Vec<Wind>`，长度 `width*height`，初始化全零（`lib.rs:305-321`）；`winds()`/`burns()` 导出指针（`lib.rs:245-251`）。
- 语义错位：`SandApi::get_fluid()` 读 `winds[idx]`，`set_fluid()` 写 `burns[idx]`（`lib.rs:109-118`）——名字相同但一个是“上一帧 GPU 输出”，一个是“本帧 CPU 输入”；规则里 `set_fluid` 之后同 tick 再 `get_fluid` 读不到自己刚写的值。

### 6.3 `SandApi`（`crate/src/lib.rs:71-168`）

| 成员 | 签名 | 语义/限制 | 行号 |
|---|---|---|---|
| `x`, `y` | `i32` | 当前规则所在格坐标 | 72-73 |
| `universe` | `&'a mut Universe` | 可变借用整个世界（规则内可直接访问 `universe.generation`，`species.rs:430`、`utils.rs` 不涉及） | 74 |
| `get(dx,dy)` | `-> Cell` | `|dx|>2` 或 `|dy|>2` 直接 `panic!("oob set")`；越界（世界外）返回 `Wall{clock:generation}` | 78-93 |
| `set(dx,dy,v)` | `()` | `|dx|,|dy|>2` panic；越界静默丢弃；写入后强制 `clock = generation+1` | 94-108 |
| `get_fluid()` | `-> Wind` | 读 `winds[idx]` | 109-113 |
| `set_fluid(v)` | `()` | 写 `burns[idx]` | 114-118 |
| `rand_int(n)` | `-> i32` | `rng.gen_range(0..n)`；`n<=0` 会 panic[推断] | 120-122 |
| `once_in(n)` | `-> bool` | `rand_int(n)==0` | 124-126 |
| `rand_dir()` | `-> i32` | `rand_int(1000)%3 - 1` ∈ {-1,0,1} | 127-130 |
| `rand_dir_2()` | `-> i32` | `rand_int(1000)%2==0 ? -1 : 1` | 131-138 |
| `rand_vec()` | `-> (i32,i32)` | `rand_int(2000)%9` 映射到 9 个方向（含 (0,0)） | 140-153 |
| `rand_vec_8()` | `-> (i32,i32)` | `rand_int(8)` 均匀 8 邻域 | 155-167 |

### 6.4 `Universe`（`crate/src/lib.rs:59-69`）

| 字段 | 类型 | 语义 | 行号 |
|---|---|---|---|
| `width`, `height` | `i32` | 网格尺寸（JS 固定 300×300） | 61-62 |
| `cells` | `Vec<Cell>` | 主网格，长度 `width*height`，索引 `x*height+y` | 63 |
| `undo_stack` | `VecDeque<Vec<Cell>>` | 撤销快照栈，容量 50（全量 clone） | 64 |
| `winds` | `Vec<Wind>` | GPU 回写的风/压场（上帧） | 65 |
| `burns` | `Vec<Wind>` | 本帧 CPU 写入的燃烧/压力/风源 | 66 |
| `generation` | `u8` | 每 pass 自增（每 tick +2），用于写戳与奇偶扫描 | 67 |
| `rng` | `SplitMix64` | 固定种子 `0x734f6b89de5f83cc` | 68, 322 |

导出方法（`#[wasm_bindgen] impl Universe`，`lib.rs:170-334`）：`new(width,height)`、`reset()`、`tick()`、`width()`、`height()`、`cells()`、`winds()`、`burns()`、`paint(x,y,size,species)`、`push_undo()`、`pop_undo()`、`flush_undos()`。其中 `new` 是关联函数（JS 侧 `Universe.new(n,n)`，`index.js:75`）。

### 6.5 `Species` 枚举判别值表（`crate/src/species.rs:12-37`）

| 值 | 名称 | 值 | 名称 | 值 | 名称 |
|---:|---|---:|---|---:|---|
| 0 | Empty | 7 | Wood | 14 | Dust |
| 1 | Wall | 8 | Lava | 15 | Mite |
| 2 | Sand | 9 | Ice | 16 | Oil |
| 3 | Water | 10 | *(Sink，注释掉)* | 17 | Rocket |
| 4 | Gas | 11 | Plant | 18 | Fungus |
| 5 | Cloner | 12 | Acid | 19 | Seed |
| 6 | Fire | 13 | Stone | 20/21 | *(留空；`X=21` 注释)* |

- 注释掉的旧值：`X = 21`、`Sink = 10`、`Species::Snow => update_ice(cell, api)`、`update_x`、`update_sink`（`species.rs:20-25,55-64,414-426`）；`sand.glsl:92-95` 仍有 `type == 10`（sink）渲染分支。说明枚举值与渲染/存档曾一起演进，留洞是为了兼容旧存档。

### 6.6 内存布局与坐标映射

- 索引：`get_index(x,y) = (x * height + y) as usize`（`lib.rs:338-340`），**x 主序**。
- JS/WASM 视图：`new Uint8Array(memory.buffer, universe.cells(), width*height*4)`；`winds`、`burns` 同理（`fluid.js:478-494`；`update()` 内每次重建，`545-554`）。
- 纹理映射：`texImage2D(TEXTURE_2D, 0, RGBA, width, height, 0, RGBA, UNSIGNED_BYTE, cellsData)` 把内存按行解释：纹理行 t 对应 `x`（每行 300 个 = 同一 x 的 y=0..299），纹理列 s 对应 `y`。因此：
  - `sand.glsl:25-29`：`vec2 textCoord = ((uv * vec2(0.5, -0.5)) + vec2(0.5)).yx;` 用 `.yx` 交换 s/t 并翻转 y，才能正确采样；
  - `sandVertex.glsl:6-8` 的 `uv = position` 是裁剪空间 `[-1,1]`，所以先 `*0.5+0.5` 再 `.yx`；
  - 上传 PNG 的转置 `cell_index=(y+x*height)*4 → img_index=(x+y*width)*4`（`ui.js:189-201`）正是把网格坐标转回屏幕坐标（x 向右、y 向下）；`load()` 与 `svgToImageData` 反过来做 `translate(w/2,h/2); rotate(-90°); scale(-1,1); translate(-w/2,-h/2)`（`ui.js:372-375`、`convertSVG.js:108-115`）再盖回画布。
- 流体速度纹理的轴：`gradientSubtract.glsl:18-21` 的 `vL/vR` 是 s± 邻居、`vT/vB` 是 t± 邻居；结合上述映射，`velocity.x` 沿纹理 s = 网格 y，`velocity.y` 沿纹理 t = 网格 x；因此 `velocityOut` 的 R 通道（`Wind.dx`）是网格 y 速度、G 通道（`Wind.dy`）是网格 x 速度，与 `blow_wind` 中 `wx = wind.dy`、`wy = wind.dx` 的交叉取用一致（§2.2）。

### 6.7 GPU 纹理/FBO 格式（`js/fluid.js:300-381`）

| 名称 | 纹理单元 id | 尺寸 | 内部格式/格式/类型（WebGL2） | 过滤 | 用途 |
|---|---|---|---|---|---|
| `velocity`（DoubleFBO） | 0,1 | `texWidth×texHeight` | `RG16F` / `RG` / `HALF_FLOAT` | LINEAR（不支持时 NEAREST） | 速度场，读写双缓冲 |
| `density`（DoubleFBO） | 2,3 | 同上 | `RGBA16F` / `RGBA` / `HALF_FLOAT` | LINEAR/NEAREST | 烟雾密度（R/G/B 为 splat 颜色，A=1） |
| `divergence` | 4 | 同上 | `R16F` / `RED` / `HALF_FLOAT` | NEAREST | 速度散度 |
| `curl` | 5 | 同上 | `R16F` / `RED` / `HALF_FLOAT` | NEAREST | 涡度 |
| `pressure`（DoubleFBO） | 6,7 | 同上 | `R16F` / `RED` / `HALF_FLOAT` | NEAREST | 压力（Jacobi 迭代） |
| `burns` | 8 | 同上 | `RG16F` / `RG` / `HALF_FLOAT` | LINEAR/NEAREST | CPU 写入的 `Wind` 源项（R=dx,G=dy,B=pressure,A=density）——**创建为 RG 但上传时用 RGBA**（见 §12） |
| `cells` | 10 | 同上 | `RG16F` / `RG` / `HALF_FLOAT` | LINEAR/NEAREST | CPU 的 `Cell` 原始字节（R=species,G=ra,B=rb,A=clock）——同样创建为 RG 但按 RGBA 上传 |
| `velocityOut` | 9 | 同上 | `RGBA` / `RGBA` / `UNSIGNED_BYTE` | LINEAR/NEAREST | `velocityOut.glsl` 打包 (vx,vy,p) 供 `readPixels` 回读 |
| PBO（WebGL2 非 iOS） | — | `width*height*4` 字节 | `PIXEL_PACK_BUFFER`, `STATIC_DRAW` | — | 异步回读中转（`fluid.js:455-463`） |

- 能力探测：`getWebGLContext`（`fluid.js:81-159`）优先 `webgl2`（参数 `alpha:false, depth:false, stencil:false, antialias:false, preserveDrawingBuffer:false`），失败退回 `webgl`/`experimental-webgl`；WebGL2 取 `EXT_color_buffer_float` 与 `OES_texture_float_linear`，WebGL1 取 `OES_texture_half_float` 与 `OES_texture_half_float_linear`；`getSupportedFormat` 对 `R16F→RG16F→RGBA16F` 做回退（`143-159`）；`supportRenderTextureFormat` 用 4×4 测试纹理+FBO 检查 `FRAMEBUFFER_COMPLETE`（`161-193`）；WebGL1 下 RGBA/RG/R 全部退化为 `RGBA`（`125-129`）。
- `texWidth = gl.drawingBufferWidth >> config.TEXTURE_DOWNSAMPLE`、`texHeight = ...`（`fluid.js:301-302`），默认 `TEXTURE_DOWNSAMPLE=0`，即 300×300；`initFramebuffers` 在缩放/GuI 改变时重建（`fluid.js:300-381`），`canvas.width = universe.width()`（`fluid.js:48-49`）。

### 6.8 JS 侧指针与视图

| 视图 | 创建位置 | 长度 | 说明 |
|---|---|---|---|
| `winds` | `fluid.js:478-482`、`545` | `width*height*4` | `new Uint8Array(memory.buffer, universe.winds(), len)`；`readPixels` 目标 |
| `burnsData` | `fluid.js:484-488`、`547-551` | 同上 | 上传到 `burns` 纹理 |
| `cellsData` | `fluid.js:490-494`、`553-554`；`render.js:19,31`；`ui.js:173-177,299-303,385-389` | 同上 | 上传到 `cells` 纹理 / 存档 / 加载 |
| `dataTexture` | `render.js:20`，每帧 `dataTexture({width,height,data:cells})`（`26-34`） | 300×300 RGBA | regl 数据纹理；`cells` 指针每次重新调用 `universe.cells()` 以防内存增长后旧视图失效 |

### 6.9 撤销栈与 RNG

- `undo_stack: VecDeque<Vec<Cell>>`：只保存 `cells`（`lib.rs:64, 286-301`）；不含 `winds/burns/generation/rng`。`push_undo` 可能性：每次 `mousedown/touchstart` 一次，支持连续 50 步；Java/JS 端在加载作品或导入 SVG 后 `flush_undos()` 再 `push_undo()` 作为基线（`ui.js:320-321,397-398`）。
- RNG：`rand_xoshiro::SplitMix64`，`SeedableRng::seed_from_u64(0x734f6b89de5f83cc)`（`lib.rs:322`）；`paint` 用 `self.rng.gen::<f32>()`（`lib.rs:276`），`Cell::new` 用 `js_sys::Math::random()`（`lib.rs:42`），`update_plant/seed/fungus` 用 `js_sys::Math::random()`（`species.rs:905,1024,1158`）。


## 7. 架构范式与解耦机制

### 7.1 范式占比

- **Rust 内核**：数据本地化的过程式元胞自动机 + 基于枚举 `match` 的“静态分派多态”（用自由函数替代虚函数/表驱动）。无泛型抽象、无 trait 对象、无 ECS、无事件总线、无插件系统；核心文件两位（`lib.rs`、`species.rs`）互引（`species.rs:1-5` `use super::utils::*; use Cell; use SandApi; use Wind; use EMPTY_CELL;`）。
- **前端**：React 16 类组件管 UI 状态（`ui.js:62-601`），命令式 JS 管主循环/渲染（`index.js`、`fluid.js`、`render.js`），regl 做 WebGL 状态封装。
- **GPU**：标准多 pass 渲染管线（稳定流体），通过共享内存/纹理与 CPU 耦合。
- **后端**：单文件 Express 路由 + 手写 SQL（pg），无 ORM；Firebase Auth 鉴权、Firebase Storage 存 PNG。

### 7.2 解耦点（接口清单）

| 解耦边界 | 契约 | 位置 | 说明 |
|---|---|---|---|
| 规则 ↔ 网格 | `SandApi::{get,set,get_fluid,set_fluid,rand_*}` | `lib.rs:71-168` | 规则只能碰 ±2 邻域，写即打戳；越界读返回 Wall |
| 规则 ↔ 规则 | 仅通过 `cells`/`burns` 共享内存 | `lib.rs:106,118` | 没有消息/事件；同一 tick 内先后顺序决定结果 |
| CPU ↔ GPU（风） | `winds: [Wind; W*H]` ↔ `velocityOut` RGBA8 | `fluid.js:787-814`、`velocityOut.glsl:6-15`、`lib.rs:109-113` | 每格 4 字节；约 1 帧延迟 |
| CPU ↔ GPU（源项/边界） | `burns: [Wind; W*H]`、`cells: [Cell; W*H]` ↔ `burns`/`cells` 纹理 | `fluid.js:595-619`、`gradientSubtract.glsl:8-40`、`advection.glsl:7,13-18`、`clear.glsl:5,8-11` | 物种 id 在着色器里直接当固体掩码（1/5 零速，其余 0.95 阻尼） |
| 模拟 ↔ 渲染 | `cells` 内存 ↔ `dataTexture` ↔ `sand.glsl` | `render.js:19-34`、`sand.glsl:19-137` | 渲染只读内存；颜色规则在着色器内按 id 分支 |
| 模拟 ↔ UI | `Species` 枚举导出 JS 对象；`Universe` 方法 | `lib.rs:18,170-334`、`ui.js:19-24,545-551` | UI 不需要知道内部寄存器语义 |
| 模拟 ↔ 存档 | `cells` 原始 4 字节 ↔ PNG 像素 | `ui.js:173-205,385-399` | 零序列化；PNG 即存档 |
| 前端 ↔ 后端 | REST `api/creations...` + Firebase ID token | `ui.js:264-272,337-346,424-433`、`functions/src/index.ts:115-881` | JSON；图片为 dataURL/PNG |
| 分享/Fork | `md5(cells)` 内容 id + `parent_id` | `functions/src/index.ts:138-139,245-257` | 同内容去重；父子构成树 |

### 7.3 扩展点分析（新增一种元素需要改哪些地方）

新增物种（例如 `plan.md` 里的 `Dirt`/`Worm`）需要触达的 5 处（全为手工同步）：
1. `Species` 枚举分配一个新判别值（`species.rs:12-37`；注意避开历史洞/旧存档值）；
2. `Species::update` 的 `match` 增加分支（`species.rs:40-66`），并实现 `update_xxx(cell, SandApi)`；
3. `Universe::blow_wind` 的风阈值表增加分支（`lib.rs:362-397`，不增加则走默认 40）；
4. `js/glsl/sand.glsl` 增加 `type == <id>` 的渲染/颜色分支（`sand.glsl:36-133`，不增加则 `color` 未初始化/沿用默认）；
5. `js/convertSVG.js` 的 `colorsToSpecies` 7×3 映射表加入新元素（可选，`convertSVG.js:66-74`），以及 `gradientSubtract.glsl:28-38` 的边界分类（新元素会落入“其余 → 0.95 阻尼”默认，通常无需改；若需零速固体则要加进 `type==1||type==5` 一类）；
6. 若需 UI 按钮：`ui.js:545-551` 自动遍历 `Species` 的字符串键，**无需改**；调色板由 `render.js:74-100` 自动生成，**无需改**。
- 因此“加元素”的真实工作量 = Rust 规则函数 + 三处小改（枚举/阈值/着色器）；若要做数据驱动/Mod，需把 2、3、4 抽成注册表——项目未做。

### 7.4 调色板的单一来源

- `js/render.js:74-100` `pallette()`：新建 `Universe.new(range, 1)`（`range = max(Species 数值)+1 = 20`），`reset()`，对每个整数 id 调 `universe.paint(id, 0, 1, id)` 画到 3×20 画布，用 `startWebGL({universe, canvas, isSnapshot:true})` 渲染后 `ctx.readPixels(0,0,1,range,RGBA,UNSIGNED_BYTE,data)`，按 `index=(range-1-id)*4` 取出 RGBA 并拼成 `rgba(r,g,b,0.25)`。这样 UI 按钮色块与最终渲染完全同源，改 `sand.glsl` 即同步换肤。代价：首屏多一次离屏渲染与一次 `readPixels`，且 `range` 由枚举值决定，留洞会导致空洞（`pallette_data[10]` 来自空 id 的颜色）。

## 8. 性能优化、并发与 GPU

### 8.1 CPU 侧

- 单线程；无 rayon、无 SIMD、无分块/脏标记；`tick` 每帧两趟全网格（300×300=90,000 格 ×2），每格规则平均常数次 `get/set`（邻域 ±2），复杂度 O(W·H)；空气（Empty）与 Wall 在 `blow_wind` 开头直接 return（`lib.rs:356-358`），`Species::update` 对 Empty/Wall 为空分支（`species.rs:42-43`），因此稀疏场景的成本主要在活动格。
- 缓存友好性：`cells` 为 4 字节紧凑数组，规则只触碰 3×3～5×5 邻域；扫描方向 `x` 外层、`y` 内层，与 `x*height+y` 的 x 主序一致，顺序访问内存。但风送遍固定 x 升序、规则遍奇偶交替（`lib.rs:186-207`）。
- `generation`/`clock` 为 u8，比较是单条减法；`paint` 圆内判定为 `dx*dx+dy*dy > radius*radius` 的浮点比较（`lib.rs:261`）。
- 撤销全量 clone 与 `cells` 指针零拷贝是 CPU 侧最大内存开销；`fluid.update()` 每帧三次 `new Uint8Array` 包装（`fluid.js:545-554`）避免旧 buffer 失效但产生小对象分配。
- 实测数据：无（`benchmark.js` 只定义流程）；`fps.js` 只在线上打点低帧率事件。作者把 60fps 作为目标（`fps.js:47-71` 阈值 50/40/30/20）[归纳]。

### 8.2 GPU 流体逐 pass 精读（`js/fluid.js:544-868`）

`update()` 每帧步骤（顺序即源码顺序；`texWidth/texHeight` 默认 300×300）：

| # | 阶段 | 程序 | 输入纹理/Uniform | 输出 | 行号 |
|---:|---|---|---|---|---|
| 0 | 时间/视图 | — | `dt = min((now-lastTime)/1000, 0.016)` | `lastTime=now`；`gl.viewport(0,0,texWidth,texHeight)` | 558-561 |
| 1 | 速度自平流 | `advectionProgram` | `uVelocity=velocity.read[0]`、`uSource=velocity.read[0]`、`texelSize=1/tex`、`dt`、`dissipation=VELOCITY_DISSIPATION(0.99)` | `velocity.write` → `swap` | 569-593 |
| 2 | 上传源项 | — | `burns[0]` ← `burnsData`（RGBA8）；`cells[0]` ← `cellsData`（RGBA8） | 纹理更新 | 595-619 |
| 3 | 密度平流 + 烟源 | `advectionProgram`（未重新 bind，沿用 #1 的 `dt/texelSize`） | `uWind=burns[0]`（`.w`=density）、`uVelocity=velocity.read`、`uSource=density.read`、`dissipation=DENSITY_DISSIPATION(0.98)` | `density.write` → `swap` | 627-648 |
| 4 | 指针 splat（仅 Wind 模式） | `splatProgram` | `pointer.moved && selectedElement < 0`：先速度（`color=(dx,dy,1)`、`point=(y/h,x/w)`、`radius=(size+1)/600`、`aspectRatio=w/h`），再密度（`color=fluidColor=[1,1,0.8]`） | `velocity.write`→swap；`density.write`→swap | 653-659, 870-904 |
| 5 | 涡度 | `curlProgram` | `uVelocity=velocity.read`、`texelSize` | `curl` | 663-676 |
| 6 | 涡旋约束 | `vorticityProgram` | `uVelocity`、`uCurl=curl`、`texelSize`、`curl=CURL(15)`、`dt` | `velocity.write`→swap | 683-705 |
| 7 | 散度 | `divergenceProgram` | `uVelocity`、`texelSize` | `divergence` | 710-723 |
| 8 | 压力耗散+压力源 | `clearProgram` | `uWind=burns[0]`（`.z`=pressure 源）、`uTexture=pressure.read`、`value=PRESSURE_DISSIPATION(0.8)` | `pressure.write`→swap | 729-751 |
| 9 | Jacobi 压力迭代 ×`PRESSURE_ITERATIONS`(25) | `pressureProgram` | `uDivergence=divergence`、`uPressure=pressureTexId`、`texelSize`；循环 25 次 `bindTexture(pressure.read); blit(pressure.write); swap` | `pressure` | 757-781 |
| 10 | 打包回读 | `velocityOutProgram` | `uTexture=velocity.read`、`uPressure=pressure.read` | `velocityOut`（RGBA8） | 787-800 |
| 11 | 回读到 CPU | — | `readPixels(0,0,w,h,RGBA,UNSIGNED_BYTE, winds|0)` | `winds`（WASM 内存） | 801-814 |
| 12 | 梯度减去 + 风力 + 固体边界 | `gradientSubtractProgram` | `uWind=burns[0]`、`uPressure=pressure.read`、`uVelocity=velocity.read`、`uCells=cells[0]`、`texelSize` | `velocity.write`→swap | 822-851 |
| 13 | 显示到屏幕 | `displayProgram` | `uTexture=density.read`；恢复 `gl.viewport(0,0,drawingBufferWidth,drawingBufferHeight)` | 默认帧缓冲（`blit(null)`） | 853-867 |

- `reset()`（`fluid.js:496-540`）：用 `clearProgram`（`value=0`）依次清空 `density`、`pressure`、`velocity`（各一并 swap）。`reset()` 后 `index.js:120-123` 会再 `fluid.update()` 两次以把显示与场归零。
- 双缓冲 `createDoubleFBO`（`fluid.js:419-436`）：用 getter `read`/`write` 返回 `fbo1/fbo2`，`swap()` 交换；`blit(destination)`（`441-472`）绑定目标 FBO 并 `drawElements(TRIANGLES, 6, UNSIGNED_SHORT, 0)` 画全屏四边形；`GLProgram`（`239-267`）链接顶点/片元着色器并缓存所有 active uniform 位置。

### 8.3 着色器逐个说明（`js/glsl/`）

| 文件（行数） | 关键行为 | 关键行 |
|---|---|---|
| `baseVertex.glsl`（17） | 全屏四边形顶点：`vUv=aPosition*0.5+0.5`，并算 `vL/vR/vT/vB`（±texelSize 的邻居采样坐标） | 10-16 |
| `advection.glsl`（20） | 半拉格朗日平流：`coord = vUv - dt*texture(uVelocity,vUv).xy*texelSize`；`density = texture(uWind,vUv).w*1.; if(density>0.99) density=0.; gl_FragColor = dissipation*(texture(uSource,coord)+vec4(density)); a=1.0` | 12-19 |
| `advectionManualFilter.glsl`（29） | 不支持线性过滤时的 4 点双线性插值版本（`bilerp`），坐标用 `gl_FragCoord.xy - dt*velocity` | 8-29 |
| `clear.glsl`（11） | 压力 clear：`pressure = uWind.z; pressure*=512.; pressure*=pressure; gl_FragColor = value*(texture(uTexture,vUv)+vec4(pressure))` | 8-11 |
| `curl.glsl`（15） | `vorticity = R - L - T + B`（速度场 y/x 差分） | 13-15 |
| `vorticity.glsl`（17） | `force = vec2(abs(T)-abs(B),0); force *= 1/length(force+0.00001)*curl*C; gl_FragColor = vec4(vel+force*dt,0,1)` | 13-17 |
| `divergence.glsl`（36） | `sampleVelocity` 对越界 uv 夹取并乘 -1 做边界；`div = 0.5*(R-L+T-B)` | 12-35 |
| `pressure.glsl`（22） | Jacobi：`p = (L+R+B+T - divergence)*0.25`，`boundary()` 夹取 uv | 10-22 |
| `gradientSubtract.glsl`（40） | 压力梯度减去；`velocity.yx += wind * -25.`（注释 “hack, probably wrong for X”）；`int type = int(cell.r*255.+0.1)`；`type==1||type==5 → velocity=0`；`type==0||type==4||type==6 → 不变`；其余 `velocity*=0.95` | 8-40 |
| `velocityOut.glsl`（16） | `v=texture(uTexture,vUv).rg; p=texture(uPressure,vUv).r; vp=vec3(v,p); clamp(-250,250); vp/=500.; vp+=vec3(0.5,0.5,0.); gl_FragColor=vec4(vp,0.)` | 6-15 |
| `splat.glsl`（14） | 高斯 splat：`p=vUv-point; p.x*=aspectRatio; splat=exp(-dot(p,p)/radius)*color; base=texture(uTarget,vUv).xyz; gl_FragColor=vec4(base+splat,1.)` | 12-14 |
| `display.glsl`（13） | 烟雾叠加显示：`color = texture(uTexture, vec2(1.-vUv.y, vUv.x)).rgb * 0.1 * 0.5; color=min(color,0.9); color=1-color; color*=vec3(0.95,0.9,0.9)` | 5-12 |
| `sand.glsl`（137） | 沙层着色：采样 `data`（RGBA8）按 `type` 分支算 HSV（见 §10.2）；`snoise3(floor(uv*resolution/dpi), t*0.05)` 动画噪声；`isSnapshot` 时 Empty 变白底；非快照用 `snoise2` 做 ±2.5% 明度抖动 | 19-137 |
| `sandVertex.glsl`（8） | 直通顶点：`uv=position; gl_Position=vec4(position,0,1)` | 6-8 |

### 8.4 浮点纹理与回读细节

- 半浮点 FBO 提供速度/压力/密度的高动态范围与线性过滤；`velocityOut` 专门转成 RGBA8 以便 `readPixels(UNSIGNED_BYTE)` 直接落到 WASM 的 `Vec<Wind>` 字节布局。`[250,250]` 的限幅与 `/500+0.5` 的编码使每字节分辨率约 1.96 单位（500/255）[归纳]。
- PBO/fence 路径（`fluid.js:801-814`）：
  - 若 WebGL1 或 iOS：`gl.readPixels(0,0,width,height,gl.RGBA,gl.UNSIGNED_BYTE,winds)` 同步写入 WASM 视图；
  - 若 WebGL2 非 iOS：第一次 `readPixels(...,0)` 把像素读入 PBO（`PIXEL_PACK_BUFFER`）并创建 `fenceSync(SYNC_GPU_COMMANDS_COMPLETE,0)`；后续每帧 `clientWaitSync(sync,0,0)`，若 `ALREADY_SIGNALED` 或 `CONDITION_SATISFIED` → `getBufferSubData(PIXEL_PACK_BUFFER,0,winds)` 把**上一帧**的像素拷进 WASM，然后发起本帧的 `readPixels` 和新 fence。若未满足则跳过（本轮 `winds` 保持旧值）。也就是说此路径的延迟可能 ≥1 帧，取决于 GPU 完成时间。
  - 注意 `reset()` 不重置 `sync`。

### 8.5 关键常量参数表（汇总）

| 类别 | 常量 | 值 | 位置 |
|---|---|---|---|
| 世界 | 网格尺寸 | 300×300（`n=300`） | `index.js:74`、`boot.js:11`、`benchmark.js:10` |
| 主循环 | 流体 `dt` 上限 | 0.016 s | `fluid.js:558` |
| 主循环 | 帧率统计窗口 / GA 采样 | 30 帧 / 600 次 | `fps.js:11,29-31,40` |
| 模拟 | `generation` 增量 | 每 pass +1（每 tick +2） | `lib.rs:201,230` |
| 模拟 | undo 上限 | 50 快照（每份 360 KB） | `lib.rs:64,288` |
| 风 | 解码偏移 | 126 | `lib.rs:399-400` |
| 风 | 阈值表 | 500/500/500,70/70,60/60/60,54,50,40(默认),35,30/30/30,10,5/5 | `lib.rs:362-397` |
| 风 | 托起两格条件 | `dy==-1` 且 `(dx,-2)` 空且物种 ∈ 8 种 | `lib.rs:416-428` |
| 画笔 | 笔刷尺寸 `sizeMap` | `[1,3,7,19,39]`（`ui.js:60`）；`app.js:13` 另有一份 `[2,5,10,18,30,45]` 未用于绘制 | `ui.js:60`、`paint.js:2,150` |
| 画笔 | 按下重复间隔 | 100 ms | `paint.js:39,94` |
| 画笔 | 插值步长 | `max(size/5, 1)`，最多 1000 点 | `paint.js:101,110` |
| 画笔 | `ra` 公式 | `60+size+rand*30+|gen%127-60|` | `lib.rs:274-277` |
| 存档 | 上传频率限制 | 本地 5 分钟 3 条；后端 IP 40 条/用户并发 5 条 | `ui.js:213-222`、`index.ts:206-213` |
| 存档 | 内容 id | `md5(cells)`（32 hex）→ `publicId` 前 20 字符 | `index.ts:138-139` |
| 存档 | 标题长度 | 200 | `index.ts:126`、`ui.js:585` |
| 流体 | 配置默认 | `TEXTURE_DOWNSAMPLE:0, DENSITY_DISSIPATION:0.98, VELOCITY_DISSIPATION:0.99, PRESSURE_DISSIPATION:0.8, PRESSURE_ITERATIONS:25, CURL:15, SPLAT_RADIUS:0.005` | `fluid.js:50-58` |
| 流体 | splat 半径 | `(UI.size+1)/600` | `fluid.js:889-892` |
| 流体 | splat 速度 | `dx,dy = 1000*(rand-0.5)`（随机 splat 时） | `fluid.js:911-912` |
| 流体 | 烟源 0.99 阈值 | `density > 0.99 → 0` | `advection.glsl:14-16` |
| 流体 | 压力源放大 | `z*512` 再平方 | `clear.glsl:8-10` |
| 流体 | 风力系数 | `-25`；风力 `velocity.yx += wind * -25` | `gradientSubtract.glsl:26` |
| 流体 | 固体阻尼 | 非 Empty/Gas/Fire/Wall/Cloner → `velocity *= 0.95` | `gradientSubtract.glsl:31-38` |
| 流体 | 回读编码 | `clamp(-250,250)/500 + 0.5` | `velocityOut.glsl:10-13` |
| 种子 | 扎根能量 | `rand_int(253)+1` | `species.rs:960` |
| 植物/菌 | 生长骰子 | `random*random*100 + ra > 165`（种子开花 >100） | `species.rs:905-907,1024-1026,1158-1160` |
| 燃烧 | 木/油/植物/菌/种子火 | `rb=90/50/20/10/ra=5` | `species.rs:693,297,816,1059,943` |
| 水 | 滑移 | `rb=6`（2 格）、`rb=3`（1 格）、5% 重掷 `ra` | `species.rs:176,201,220` |
| 酸 | 腐蚀消耗 | `ra -= 60`；`<80` 消失 | `species.rs:1179-1183` |
| 压力相变 | 阈值 | `pressure > 120`（Dust/Stone/Ice） | `species.rs:95,136,762` |
| 冰 | 冻结概率 | `rand_int(100) < 7` | `species.rs:788` |
| 克隆 | 克隆概率 | `rand_int(100) > 90` | `species.rs:454` |
| 火箭 | 转向概率 | `rand_int(100)%5`：0 左、1 右、其余直行 | `species.rs:570-575` |
| 螨 | 采样/跳/吃 | `rand_int(1000)`，`i>800`；跳高 `10+(i%10)`；三面同类死 | `species.rs:1241,1252,1274,1278-1282` |

### 8.6 性能瓶颈与权衡（证据视角）

- 设计上的主要开销：每帧两次 90k 格扫描 + 每格邻域 get/set（CPU），25 次压力迭代（GPU，90k×25=2.25M 片元/帧），三次纹理上传（`burns`/`cells` 每帧全量 `texImage2D`）与一次 RGBA8 回读（PBO 异步化，但仍每帧 `readPixels` + `getBufferSubData`）。
- 作者手段：GPU 解算流体以避开 CPU 连续场；`velocityOut` 8 位打包降低回读带宽；PBO+fence 避免 GPU→CPU 同步停顿（桌面 WebGL2）；`TEXTURE_DOWNSAMPLE` 可把流体纹理降到 1/2、1/4（`fluid.js:198-200,301-302`）；`Empty/Wall` 早退；`clock` 写戳免双缓冲。
- 已知上限：单线程 CA 在 300×300 约 18 万次格访问/帧；若扩到 1000×1000（100 万格）线性放大 ~11 倍，预计 CPU 是瓶颈[推断]；无分块、无脏区、无并行、无 SIMD；撤销全量快照随网格面积线性增长；`texImage2D` 每帧全量上传可改为 `texSubImage2D` 或增量（项目未做）。


## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式：`cells` 原始字节转置成 PNG

- 上传（`ui.js:171-212`）：
  1. 效果图：`snapshot(universe)` → 新建 150×150 canvas，`startWebGL({universe, canvas, isSnapshot:true})` 渲染一帧，`canvas.toDataURL("image/png")`（`render.js:64-72`）；
  2. 数据图：读 `cells = new Uint8Array(memory.buffer, universe.cells(), width*height*4)`（`ui.js:173-177`），创建 `ImageData(width,height)`；双循环 `for x in 0..width { for y in 0..height { cell_index=(y+x*height)*4; img_index=(x+y*width)*4; for i in 0..4 { imgData.data[img_index+i] = (i==3) ? 255 : cells[cell_index+i]; } } }`（`ui.js:189-201`）——**转置 + 把 clock 通道改成 255**（不是保留 A 字节！），`putImageData` 后 `toDataURL("image/png")`（`ui.js:203-205`）。
  - 关键点：存档 PNG 的像素 `(x,y)` 的 R/G/B = `Cell.species/ra/rb`，A 恒 255；`clock` 不保存（加载后由 `set`/规则重写）。
  3. 暂停并显示提交菜单（`ui.js:207-211`），`payload = { title, image, parent_id: currentSubmission?.data?.id, cells }`（`ui.js:237-242`），`fetch(functions._url("api/creations"), {method:"POST", headers:{Authorization:"Bearer "+token}, body: JSON.stringify(payload)})`（`ui.js:262-272`）。
- 后端处理（`functions/src/index.ts:115-295`）：
  - 鉴权 `validateFirebaseIdToken`（`64-111`）：接受 `Authorization: Bearer <idToken>` 或 cookie `__session`，`getAuth().verifyIdToken(idToken)` 写入 `req.user`；
  - `wordfilter.blacklisted(title)` → 418（`122-125`；`index.ts:867-876` 调整了词表：移除 `homo/crazy/crip/kraut/spook`，加入 `porn/fuck/rape/n i g`）；
  - `trimmed_title = title.slice(0,200)`（`126`）；
  - `validateUpload(image, cells)` 可选模块（`15-27,128-133`）：默认 `() => ({valid:true})`，公开仓库没有 `validate-upload.ts`，因此**默认不校验上传内容**（安全/审核风险，见 §12）；
  - `id = crypto.createHash("md5").update(cells).digest("hex")`，`publicId = id.slice(0,20)`（`138-139`）——**内容寻址**：同一 `cells` PNG 字符串得到同一 id；`exists` 查询若已存在返回 202 “already exists”（`194-199`）；
  - 并行检查（`142-213`）：用户邮箱已验证（否则 301）、用户是否被封（`bans` 401）、IP 是否被封（`ip_bans` 401）、IP 当日作品数 >40（302）、用户并发/未完成? `userCountRows.count >= 5`（429）；具体 SQL 未在本次精读中逐行核对（`142-185`），错误码与 `ui.js:251-259` 的提示文案对应；
  - 上传两图：`uploadPNG(cells, ".data.png")`、`uploadPNG(image, ".png")` → 文件名 `creations/${id}.data.png` / `creations/${id}.png`（`224-242`）；`file.save(buffer, { metadata:{contentType: mimeType}, public:true, validation:"md5" })`（`237-241`）；
  - 写库：`INSERT INTO creations(id, data_id, user_id, parent_id, title, score, ip, timestamp) VALUES($1..$7, to_timestamp($8/1000.0))`，`values=[publicId, data.id(32位md5), uid, parent_id, trimmed_title, 0, ip, Date.now()]`（`244-257`）；
  - `Promise.all([uploadPNG(cells,...), uploadPNG(image,...), INSERT])`（`261-265`），返回 201 `{id}`（`268`）；若 `parent_id` 存在，后台 `UPDATE creations SET children=COALESCE(children,0)+1 WHERE id=$1`（`271-277`）。
- 加载（`ui.js:326-409`）：
  - hash（`location.hash.replace(/#/,"")`）变化时 `load()`（`ui.js:128-133,326-331`）；若 `currentSubmission.id == id` 则跳过（防重复加载）；
  - `GET functions._url("api/creations/"+id)`（`337-346`）→ 后端 `GET /creations/:id`（`index.ts:539-561`）查 `SELECT * FROM creations WHERE id=$1`，返回 `{...data, id: data.data_id}`（即返回 32 位 `data_id`）；
  - 前端用 `storage.refFromURL("gs://sandtable-8d0f7.appspot.com/creations/" + data.id + ".data.png").getDownloadURL()` 取下载 URL → `fetch` 为 blob（`349-362`）；
  - 创建 `Image` 加载 blob URL；画布 300×300，`ctx.translate(w/2,h/2); ctx.rotate(-90*PI/180); ctx.scale(-1,1); ctx.translate(-w/2,-h/2); ctx.drawImage(img,0,0); getImageData`（`372-383`）——这是 §9.1 转置的逆变换；
  - `reset(); window.stopboot = true;` 然后把 `imgData.data[i]` 逐字节拷入 `cellsData[i]`（`385-396`），**包括 A 通道（clock）**，而 PNG 的 A 恒为 255，因此加载后所有格 `clock=255`（若某格 `clock - generation == 1` 可能偶然命中一次跳过[推断]）；`flush_undos(); push_undo(); this.pause();`（`397-399`）。
  - 注意：加载不恢复 `winds/burns/rng/generation`；加载后暂停，用户点播放继续。
- 删除/清空：Reset 按钮 `reset()`（`ui.js:154-161`）确认后 `play(); location.hash=""; setState currentSubmission null; reset()`；Undo 按钮先 `reset()` 再 `pop_undo()`（`ui.js:527-535`）。

### 9.2 后端数据模型（`sandspiel.postgres`）

| 表 | 字段 | 说明 |
|---|---|---|
| `creations` | `id char(20) PRIMARY KEY`、`ip inet`、`data_id char(32) NOT NULL`、`title varchar(220)`、`score integer`、`children integer`、`user_id char(32)`、`parent_id char(32)`、`timestamp timestamp DEFAULT NOW()`、`tsv tsvector` | `id`=md5 前 20 位（公开），`data_id`=完整 md5；`tsv` 由 `creations_search_trigger()` 在 INSERT/UPDATE 时 `to_tsvector(coalesce(title,''))` 更新，GIN 索引 `tsv_idx`；另建 timestamp/score/id/ip/user_id/data_id/parent_id 索引（`sandspiel.postgres:1-53`） |
| `votes` | `id char(20)`、`uid text`，唯一索引 `(id,uid)` | 防重复投票（`index.ts:605-625`） |
| `reports` | `id char(20) REFERENCES creations(id)`、`ip inet`、`timestamp` | 举报记录（`index.ts:689-726`） |
| `rulings` | （从 `index.ts:670-673,762-776` 推断为 `id, bad`） | `bad='yes'` 的作品在列表查询中被 `NOT EXISTS ... rulings.bad='yes'` 隐藏 |
| `bans` / `ip_bans` | `user_id` / `ip` | 封禁（`index.ts:753,802,806`） |
| `creations_search_trigger` / `tsvectorupdate` | 触发器 | 标题全文检索 |

- 数据库连接：`getPool()`（`index.ts:39-54`）懒创建 `pg.Pool`，`max: 1`，密码来自 Secret Manager `PG_PASSWORD`（`defineSecret`），生产环境走 Cloud SQL unix socket `/cloudsql/<PG_CONNECTION_NAME>`；非密参数在 `functions/.env` 的 `PG_CONNECTION_NAME/PG_USER/PG_NAME`（值不在此复述）；`exports.api = functions.runWith({secrets:[pgPassword]}).https.onRequest(app)`（`879-881`）。
- 错误码/限流汇总（与前端 `ui.js:251-259` 对照）：202 重复；301 邮箱未验证/已投票；302 网络当日过多；400 上传校验失败（可选模块）；401 被封；418 标题词过滤；429 发帖过快。

### 9.3 Fork 树与展示

- `parent_id` 在 `ui.js:240` 取 `currentSubmission?.data?.id`（32 位 `data_id`）；后端 `creations.parent_id char(32)` 原样存；`children` 计数由后台加一（`index.ts:271-277`）。
- 列表按 `parent` 查询：`GET /api/creations?parent=<id>`（`index.ts:314-328`，参数来自 `browse.js`/`Post.js:50`，用 32 位 id 比对 `c.parent_id`）；`Post.js:27-45` 的 `fetchParent()` 用 `GET /api/creations/<parent_id.slice(0,20)>` 取父帖（详情返回 `id: data.data_id` 32 位再 `.slice(0,20)` 给列表用）。注意 id 长度在 20/32 位间来回 slice，是潜在的一致性坑（见 §12）。
- 帖子详情返回的 `id` 是 `data.data_id`（32 位），而列表返回的 `id` 是 20 位 `publicId`（`index.ts:467-479` vs `539-561`）——前端 `ui.js:328` 加载 hash 时用 20 位，但 `currentSubmission.id` 可能被设为 `data.id`（32 位，`ui.js:360`）；`ui.js:333` 的比较 `currentSubmission.id == id` 只在同源时成立。

### 9.4 数据驱动与 Mod

- **无数据驱动规则**：没有 JSON/Lua/XML 元素定义；19 个元素全部硬编码在 Rust 枚举/函数、`blow_wind` 阈值表、`sand.glsl` 颜色分支、`convertSVG` 量化表四处（§7.3）。
- **无 Mod/插件/脚本 API**：没有加载外部脚本的入口；`README.md:14` 的“可编程 CA API”未实现；`plan.md` 仅是文本愿望。
- 唯一的“运行时配置”：`fluid.js:195-224` 的 `dat.GUI`（`TEXTURE_DOWNSAMPLE`、`DENSITY_DISSIPATION`、`VELOCITY_DISSIPATION`、`PRESSURE_DISSIPATION`、`PRESSURE_ITERATIONS`、`CURL`、`SPLAT_RADIUS`，以及 “Random splats” 按钮）；`ui.js:60` 的 `sizeMap`；`benchmark.js` 的常数。
- 版本迁移：无存档版本号、无迁移代码；`functions/migration.ts`（76 行，未精读全文）从名称看是数据库/数据迁移脚本而非存档格式迁移。兼容性完全依赖 `Cell` 4 字节布局、`Species` 判别值、`sand.glsl` 分支与 PNG 方向约定永久不变。

## 10. 表现层与交互/网络

### 10.1 渲染管线（`js/render.js`）

- `startWebGL({canvas, universe, isSnapshot=false})`（`render.js:10-62`）：
  - `regl({ canvas, attributes: { preserveDrawingBuffer: isSnapshot } })`（`11-14`）——截图时保留绘制缓冲；
  - `width = universe.width(); height = universe.height(); cell_pointer = universe.cells(); cells = new Uint8Array(memory.buffer, cell_pointer, width*height*4); const dataTexture = regl.texture({ width, height, data: cells });`（`16-20`）；
  - `drawSand = regl({ frag: sand.glsl, vert: sandVertex.glsl, uniforms: { t: ({tick}) => tick, data: () => { cell_pointer = universe.cells(); cells = new Uint8Array(...); return dataTexture({width,height,data:cells}); }, resolution: ({viewportWidth,viewportHeight}) => [w,h], dpi: window.devicePixelRatio*2, isSnapshot }, attributes: { position: [[-1,4],[-1,-1],[4,-1]] }, count: 3 })`（`22-56`）——全屏三角形（覆盖 [-1,1] 的 3 顶点大三角），`t` 是 regl 自增的帧计数，用于 `sand.glsl` 的动画噪声；
  - 返回 `() => { regl.poll(); drawSand(); }`（`58-61`），每帧由 `index.js:108` 调用。
- `snapshot(universe)`（`64-72`）：150×150 离屏 canvas + `isSnapshot:true` 渲染 → `toDataURL("image/png")`。
- `pallette()`（`74-100`）：§7.4。
- 双画布：`index.html:114` 同时存在 `<canvas id="sand-canvas">` 与 `<canvas id="fluid-canvas">`；CSS 定位叠加（`js/styles.css:38-52`）；`sand-canvas` 在顶层接收鼠标事件（`paint.js:3,34,53,63,82`），`fluid.js:936-1004` 也在 `sandCanvas` 上监听 mousemove/touchmove 计算 splat 速度（仅 `selectedElement<0` 时由 `update()` 消费，`fluid.js:653-659`）。

### 10.2 `sand.glsl` 的颜色规则表（`js/glsl/sand.glsl:36-133`）

`type = int((data.r*255)+0.1)`；`hue=0, saturation=0.6, lightness=0.3+data.g*0.5` 为初值；`noise = snoise3(vec3(floor(uv*resolution/dpi), t*0.05))`（`33`）；每个 type 分支改 hue/sat/light：

| type | 物种 | 颜色规则（要点） | 行号 |
|---:|---|---|---|
| 0 | Empty | 非快照：hue 0, sat 0.1, light 0.1, alpha 0.1（透明底，透出 fluid 画布）；快照：sat 0.05, light 1.01, alpha 1（白底） | 36-45 |
| 1 | Wall | hue 0.1, sat 0.1, light 0.4 | 46-49 |
| 2 | Sand | hue 0.1, sat 0.5, light += 0.3 | 50-53 |
| 3 | Water | hue 0.6；light = 0.7 + g*0.25 + noise*0.1；`polarity = int(mod(g*255,2)+0.1)`，偶极性 +0.01 | 54-61 |
| 4 | Gas | hue 0, light += 0.4, sat = 0.2 + b*1.5 | 62-65 |
| 5 | Cloner | hue 0.9, sat 0.3 | 66-68 |
| 6 | Fire | hue = g*0.1, sat 0.7, light = 0.7 + g*0.3 + (noise+0.8)*0.5；快照 -0.2 | 69-77 |
| 7 | Wood | hue = g*0.1, sat 0.3, light = 0.3 + g*0.3 | 78-81 |
| 8 | Lava | hue = g*0.1, light = 0.7 + g*0.25 + noise*0.1 | 82-84 |
| 9 | Ice | hue 0.6, sat 0.4, light = 0.7 + g*0.5 | 85-88 |
| 10 | Sink（旧） | hue 0.9, sat 0.4, light 1.0 | 89-92 |
| 11 | Plant | hue 0.4, sat 0.4 | 93-95 |
| 12 | Acid | hue 0.18, sat 0.9, light = 0.8 + g*0.2 + noise*0.05 | 96-99 |
| 13 | Stone | hue = -0.4 + g*0.5, sat 0.1 | 100-103 |
| 14 | Dust | hue = g*2.0 + t*0.0008（随时间循环变色）, sat 0.4, light 0.8 | 104-107 |
| 15 | Mite | hue 0.8, sat 0.9, light 0.8 | 108-111 |
| 16 | Oil | hue = g*5.0 + t*0.008, sat 0.2, light 0.3 | 112-116 |
| 17 | Rocket | hue 0, sat = 0.4 + b, light 0.9 | 117-120 |
| 18 | Fungus | hue = g*0.15 - 0.1, sat = g*0.8 - 0.05, light = 1.5 - g*0.2 | 121-126 |
| 19 | Seed | hue = fract(fract(b*2)*0.5) - 0.3, sat = 0.7*(g+0.4) + b*0.2, light = 0.9*(g+0.9) | 127-132 |

（注：`sand.glsl` 共 137 行；`133-135` 为非快照时的 `lightness` 抖动，`136-137` 为 `hsv2rgb` 输出。）

- 观察：`data.g`（`ra`）大量直接当色相/亮度；`data.b`（`rb`）只用于 Gas（饱和）、Rocket（饱和）、Seed（色相/饱和）；`data.a`（clock）从不参与着色。因此**存档丢弃 clock 不影响外观**，但 `ra/rb` 必须保留。
- 渲染性能：每次整屏片元执行 19 路分支 + 2 次 simplex 噪声（3D/2D），但 300×300×dpr² 像素量小；无 mipmap/实例化需求。

### 10.3 输入与交互（`js/paint.js`、`ui.js`、`fluid.js`）

- 鼠标：`mousedown` → `push_undo`、`painting=true`、100ms 重复定时 `paint(event)`、`lastPaint=event`；`mousemove` → `smoothPaint(event)`（清定时器、重设 100ms 重复定时、若 `painting` 则按 `step=max(size/5,1)` 在 `lastPaint` 与当前点之间线性补点，最多 1000 点，逐点 `paint`，最后再画当前点）；`mouseup`（body）→ 停定时、`painting=false`、`lastPaint=null`；`mouseleave` → 停定时。
- 触摸：`touchstart` → `push_undo`、`painting=true`、`handleTouches`；`touchmove` → 阻止滚动（未暂停时）、`handleTouches`；1 指走 `smoothPaint`，多指 `forEach(paint)`（`paint.js:121-128`）；`touchend` 清理。
- `paint(event)`（`paint.js:130-153`）：每帧 `getBoundingClientRect()` 重新算 `scaleX/scaleY = canvas.width/ceil(dpr)/boundingRect.width`；`x=min(floor(canvasLeft), width-1)`、`y=...`；若 `selectedElement < 0` 返回（Wind 模式）；否则 `universe.paint(x,y,sizeMap[state.size],selectedElement)`。
- 尺寸开关：`ui.js:60` `sizeMap=[1,3,7,19,39]`，默认 `state.size=2` → 直径 7；`app.js:13` 的 `[2,5,10,18,30,45]` 未被 `paint.js` 使用（`paint.js:2` 从 `components/ui` 导入）。
- 元素按钮：`ui.js:21-58` `ElementButton(name, selectedElement, setElement)`：`elementID = Species[name]`；`color = pallette_data[elementID]`；Dust(id 14) 用彩虹渐变背景特殊处理（`ui.js:28-40`）；选中时 `color.replace("0.25","1.5")`；点击 `setElement(elementID)`。按钮列表由 `Object.keys(Species).filter(x => !Number.isInteger(Number.parseInt(x)))` 生成（`ui.js:545-551`）；“Wind”按钮把 `selectedElement` 置 -1（`ui.js:536-544`）。
- 顶部按钮：暂停/播放（`ui.js:472-486`）、Upload（`490`）、Browse 链接（`491-499`）、Reset（`502`）、Info（`503-510`）、尺寸（`513-526`）、Undo `↜`（`527-535`）、Wind（`536-544`）、元素按钮（`545-551`）、提交作品标题/点赞（`558-571`）、提交菜单（`573-597`）。
- 快捷键/粘贴：Ctrl/Cmd+Z → `reset(); universe.pop_undo()`（`index.js:128-133`）；`paste` 事件若文本含 `<svg` → `window.UI.loadSVG(text)`（`index.js:135-141`）；`loadSVG`（`ui.js:296-324`）用 `svgToImageData`（`convertSVG.js:81-132`：设宽高 300、同样旋转/翻转、把 SVG 画到 canvas 取 `ImageData`），`reset()`、`stopboot=true`，对每个像素 `rgbaToSpecies(r,g,b,a)` 写 `species`，并 `ra = floor(100+Math.random()*50)`、`rb=0`、`clock=0`；`flush_undos(); push_undo(); pause();`。
- `rgbaToSpecies`（`convertSVG.js:3-79`）：`a<250 → Empty`；转 HSL；`s<0.05` 灰阶：`l<0.05 → Wall`、`l>0.95 → Empty`、`l>0.5 → Sand`；彩色 `hueIndex = floor((h+25.7)/360*7)`（0..6）、`lightnessIndex = floor(l*4-0.25)`（0..3），查 7×3 表 `colorsToSpecies`（`convertSVG.js:66-74`）：
  ```
  红: [Fire, Lava, Rocket]
  黄: [Wood, null, Gas]
  绿: [Plant, Dust, Acid]
  绿2: [Plant, Dust, Acid]   // 重复一档，因为感知接近
  蓝: [Water, Ice, Stone]
  紫: [Oil, Seed, Fungus]
  紫罗兰: [Cloner, Mite, null]
  ```
  查不到返回 `Empty`（`76-78`）。
- `fluid.js` 的指针事件（`936-1004`）：在 `sandCanvas` 上监听 `mousemove`/`touchmove`/`mousedown`/`touchstart` 并维护 `pointers[]`（每个 `{id,x,y,dx,dy,down,moved,color=[1,1,0.8]}`）；移动时 `dx=(canvasLeft-x)*10, dy=(canvasTop-y)*10`；`update()` 中 `if (pointer.moved && window.UI.state.selectedElement < 0) splat(...)`（`fluid.js:653-659`）；`splat` 把 `point=(y/canvas.height, x/canvas.width)`、`color=(dy,dx,1.0)` 加到速度；`radius=(window.UI.state.size+1)/600`（`fluid.js:889-892`）。`ui.js` 未初始化前（首帧前）访问 `window.UI.state` 可能为空——实际 `UI` 在 React 挂载后设 `window.UI=this`（`ui.js:75`），`index.js:116` 的 `boot` 与 rAF 启动在 `app.js` 渲染之后才由用户/浏览器调度，一般安全[推断]。

### 10.4 网络接口一览（`functions/src/index.ts`）

| 方法 | 路径 | 鉴权 | 作用 | 锚点 |
|---|---|---|---|---|
| POST | `/api/creations` | Firebase ID token | 上传作品（title/image/cells/parent_id），md5(cells) 去重，双 PNG 入 GCS，写 creations | `115-295` |
| GET | `/api/creations` | 无 | 列表/搜索：`user`、`parent`、`title`(全文)、`d`(最近 N 天)、`q=score`、`q=toprecent`、默认最新；隐藏 bad 作品 | `299-489` |
| GET | `/api/creations/:id` | 无 | 详情（返回 32 位 data_id 作为 id） | `539-561` |
| GET | `/api/votes?ids=` | Firebase ID token | 查询当前用户对哪些作品投过票 | `565-589` |
| PUT | `/api/creations/:id/vote` | Firebase ID token + 邮箱验证 | 投票（votes 唯一 + score+1） | `591-640` |
| PUT | `/api/creations/:id/report` | Firebase ID token | 举报（IP 2h 限 100 次；自动裁决子回复） | `642-731` |
| GET | `/api/reports` | 无（管理页用） | 列出举报 | `493-537` |
| PUT | `/api/creations/:id/judge` | 管理员 | 裁决 `ruling`；`ruling=2` 封作者并隐藏其全部作品 | `733-783` |
| PUT | `/api/creations/:id/ban-ip` | 管理员 | 封 IP+用户并隐藏该 IP 全部作品 | `785-836` |
| GET | `/api/trending` | 无 | 最近 1000 条标题的 #hashtag 热词（>2 次） | `840-865` |

- 前端 API 调用点：`ui.js:265`（上传）、`ui.js:337`（详情）、`ui.js:427`（投票）、`browse.js:143`（列表）、`browse.js:206`（投票）、`browse.js:238`（举报）、`Post.js:28,50`（父/子帖）、`votes.js:13-16`（批量已投票查询）。
- 客户端 Firebase 配置硬编码在 `js/api.js:11-18`（Web API key/projectId 属公开配置）；`functions/.env` 仅含 `PG_CONNECTION_NAME/PG_USER/PG_NAME` 三个非密变量，DB 密码在 Secret Manager（`index.ts:29-34`）。Sentry DSN 硬编码在 `js/index.js:6-8`。
- 无多人实时同步：没有 WebSocket、状态广播、预测回滚或确定性锁步；社区交互全是异步 HTTP。作品“多人同屏”不存在，每个玩家本地模拟自己的 300×300 世界。


## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### 11.1 按 Must / Should / Nice 分组

每条格式：**机制 — 为什么 — 落地要点（数据结构/伪代码）— 来源锚点 — 适配代价**。

**Must（3 个月内必须落地的骨架）**

1. **4 字节 `Cell` 作为模拟/渲染/存档三合一的唯一状态** — 为什么：零序列化、零拷贝上传 GPU、PNG 即存档、调试直观；一屏 300×300 只需 360 KB — 落地：`struct Cell { species: u8, ra: u8, rb: u8, clock: u8 }`，`#[repr(C)]`/packed；GPU 用 RGBA8 数据纹理；存档写 raw 字节 + 版本头 — 锚点：`crate/src/lib.rs:28-36`、`js/render.js:19`、`js/components/ui.js:173-205` — 代价：字段语义靠约定，需配套 schema 文档与 `from_u8` 校验；4 字节寄存器不够时需扩到 8 字节并同步改存档/着色器。
2. **相对偏移 ±2 的 `SandApi` 与越界返回 `Wall`/写丢弃** — 为什么：规则局部化、缓存友好、世界边界零成本硬墙、不可能写出越界访问 — 落地：`get(dx,dy)` 越界返回静止固体；`set` 越界 no-op；断言 `|dx|,|dy|<=2` — 锚点：`lib.rs:77-108` — 代价：需要“全局操作”（爆炸范围、路径）时得另开 API；托管语言注意避免每格分配。
3. **写入打戳 `clock` + 奇偶交替扫描，免双缓冲** — 为什么：单份 `cells` 即可避免同 tick 重复更新，省一份 360 KB+ 的镜像与交换成本；交替扫描消除左右偏置 — 落地：`set` 时 `clock = gen+1`；更新入口 `if clock.wrapping_sub(gen) == 1 { skip }`；每 pass `gen += 1`；规则遍 x 方向随 `gen%2` 翻转；注意 8 位回绕约 128 tick 后可能误跳一次（§2.3）— 锚点：`lib.rs:104-107,201-207,433-439` — 代价：结果依赖扫描顺序，难以多线程并行；若将来并行，应改为双缓冲/分块+边界交换，把 `clock` 退化为纯调试量。
4. **“枚举 + match 分派 + 每元素一个纯邻域函数”的规则组织** — 为什么：不到 1800 行 Rust 支撑 19 种元素与丰富涌现；每个函数可独立单测/移植 — 落地：`match species { ... }` + `update_x(cell, api)`；首版照抄此结构，元素超过 ~25 个再表驱动化 — 锚点：`species.rs:12-67` 与全部 `update_*` — 代价：新增元素改 4–5 处（§7.3），需要 checklist/代码生成来防漏。
5. **CPU 元胞与 GPU 连续场（风/烟/压）解耦，经每格 4 字节 `Wind` 交换** — 为什么：CA 玩“离散规则”，流体解“连续场”，各自用最擅长的硬件；接口极窄 — 落地：CPU→GPU：`burns` 4 字节/格（风、压、烟源）；GPU→CPU：`velocityOut` 8 位打包 RGBA8 回读；先用 CPU 简化风场也可保持同一 `Wind` 接口 — 锚点：`lib.rs:109-118`、`fluid.js:595-619,787-814`、`velocityOut.glsl`、`gradientSubtract.glsl` — 代价：1 帧延迟、格式/坐标约定复杂（x 主序 + 纹理 yx 交换）、PBO/fence 兼容 WebGL1/iOS；要写清约定并可视化调试。
6. **统一 RNG（可存档）与确定性设计** — 为什么：本项目因 `Math.random()` 混用、存档不存种子/流体状态而无法回放，这是自研 WorldBox-like 做多人/回放/测试的硬伤 — 落地：所有随机走 `SandApi::rand_int`；`Universe` 含 `rng_state`、`generation`、可选的 `winds/burns`；存档带 `seed + rng_state + version`；所有规则只依赖 (cells, winds, rng) — 锚点（反面教材）：`lib.rs:42,276,322`、`species.rs:905,1024,1158` — 代价：存档略大、需维护 RNG 序列化；换来确定性测试与回放。

**Should（提升工程上限）**

7. **GPU 状态异步回读（PBO + `fenceSync` + `clientWaitSync`/`getBufferSubData`）** — 为什么：避免每帧 `readPixels` 同步阻塞流水线 — 落地：仿 `fluid.js:455-463,801-814`；维护双缓冲 PBO，等待上一帧 fence；WebGL1/iOS 走同步降级 — 锚点：同上 — 代价：多 1 帧延迟；需处理 `reset()` 后 fence 状态与 `memory.buffer` 失效重建视图（`fluid.js:545-554`）。
8. **笔画级全量快照撤销（小网格）→ 分块快照/逆操作日志（大网格）** — 为什么：本项目 50×360KB 简单可靠；WorldBox-like 网格通常 ≥1000²，全量 clone 会到 GB 级 — 落地：按 16×16/32×32 分块记录脏块快照；或记录 (index, old_cell) 逆操作日志 — 锚点：`lib.rs:286-301`（当前实现） — 代价：分块方案需定义块哈希/脏追踪；原型期仍可照抄全量方案。
9. **内容寻址的分享/Fork 存储（md5(cells) + `parent_id` 树）** — 为什么：去重、可验证、零数据库 blob；Fork 树天然激励二次创作 — 落地：`id = hash(payload)`；服务端存对象存储 + 关系表；加 `format_version` 与 `validate-upload` 防止任意 PNG 注入（当前默认不校验是风险）— 锚点：`functions/src/index.ts:138-139,224-265`、`ui.js:171-212,326-409` — 代价：需处理版本迁移（v0→v1）、id 长度（20 vs 32）一致性、限流与审核。
10. **用着色器做“数据纹理→颜色”的单一调色板来源** — 为什么：UI 色块与最终画面一致；加元素只改着色器 — 落地：离屏 1×N 渲染后 `readPixels` 取每 id 代表色（`render.js:74-100`）；正式项目可改为共享常量表避免多一次 GPU 往返 — 代价：颜色规则硬编码在 GLSL，若要做可配置皮肤需数据化。
11. **流体/爆炸的物理耦合而非脚本耦合** — 为什么：火/油/尘/熔岩写 `burns` 的 density/pressure/dy，GPU 自动产生烟、压力、上升风；无需为每个反应写 VFX 脚本 — 落地：定义 `Wind` 语义表（§6.2）并保持“每格 4 字节”；烟=密度源、爆炸=压力源、热浪=速度源 — 锚点：`species.rs:598-603,106-111,309-314`、`advection.glsl:13-18`、`clear.glsl:8-11`、`gradientSubtract.glsl:24-26` — 代价：魔法数（0.99、512 平方、-25）需要调参；建议把参数提取为配置表。
12. **规则/渲染/UI/存档的“物种 id 契约”版本化** — 为什么：本项目枚举留洞、旧 `type==10` 分支、20/32 位 id 混用都靠人记 — 落地：维护 `ELEMENTS.md` 或自动生成 `elements.def`（id、名称、颜色、阈值、默认寄存器）；CI 校验前后端与着色器 id 表一致 — 锚点：`species.rs:12-37`、`sand.glsl:36-133`、`convertSVG.js:66-74`、`lib.rs:362-397` — 代价：引入代码生成/清单同步；收益是新增元素不再漏改。

**Nice（有余力再做）**

13. **SVG/图片通过“色相×明度”查表量化为元素** — 为什么：给玩家低成本的“导入地图/画作”入口，代码仅约 80 行 — 落地：`convertSVG.js:3-79` 的 7×3 表；可改成最近邻颜色距离或可配置调色板 — 代价：量化误差大，仅适合作画/示意。
14. **首屏/新手引导用异步 `paint` 动画搭景** — 为什么：`boot.js:26-52` 用 `await sleep` 逐段画沙丘/种子，比一次性静态铺满更有“生成”感 — 落地：保留 `stopboot` 中断；自研可做成“世界创世动画” — 代价：需处理与用户/加载流程的竞态。
15. **交替主轴（x 主序）与着色器 `.yx` 交换** — 为什么：内存顺序与纹理列优先天然契合，省一次真正的转置（只在存档/加载时做）— 落地：`get_index=x*H+y`；着色器 `textCoord = (...) .yx`；加载按旋转 -90°/翻转还原 — 锚点：`lib.rs:338-340`、`sand.glsl:25-29`、`ui.js:372-375` — 代价：坐标约定反直觉，新人易写错；务必在文档/命名中显式声明。
16. **拆分的性能基准入口（cpu/fluid/render 分别计时）** — 为什么：`benchmark.js:32-104` 用固定场景 + 50×20 次采样输出均值±偏差，能快速定位是 tick 还是 fluid 慢 — 落地：纳入 CI 做性能回归（当前项目没有记录数字，是可改进点）— 代价：需要固定场景与可重复环境。

### 11.2 与 WorldBox 元素系统的对照迁移清单

（WorldBox 侧为公开产品特征的 [归纳]，非本仓库内容；右侧为 sandspiel 现有能力与迁移落点。）

| WorldBox-like 需求 | sandspiel 现有对应 | 差距 / 迁移方案 |
|---|---|---|
| 多元素网格（沙、水、火、酸、熔岩、冰、石、木、油、种子、植物、菌、尘等） | 19 种：Sand/Water/Fire/Lava/Acid/Ice/Stone/Wood/Oil/Seed/Plant/Fungus/Dust/Mite/Gas/Cloner/Rocket/Wall/Empty（`species.rs:12-37`） | 元素种类接近，但每个元素没有“温度/密度/可燃性/毒性/导电性”等数据表属性；需在 `ra/rb` 或侧表中引入物性，或改为数据驱动注册表 |
| 元素物性（温度、可燃、密度、酸碱、导电）与状态变化 | 用函数内硬编码 + `ra/rb` 临时寄存器；压力用 GPU `Wind.pressure` | 建议加 `[ElementDef]`：`id,name,color,density,flammability,melt_point,burn_ticks,...` 与通用反应表；`ra/rb` 留作动态状态（温度/寿命/能量），把“何种邻居触发何种反应”表驱动化 |
| 水/油/酸的液体流动与液位 | `update_water` 的 fall→diag→double-scoot→bump + `ra` 极性 opinion（`species.rs:167-282`） | 观感优秀、代码短；但对“压强差/连通器”无真实静水压；若要大规模水模拟可保留 opinion 方案作为 LOD，或换 GPU/分块液体 |
| 沙/土/石/矿的粉末堆积与塌方 | `update_sand`/`update_stone`/`update_dust`（颗粒下落+斜滑+密度交换）；Stone 有拱形支撑与高压沙化（`species.rs:130-165`） | 无“角度休止/安息角”，斜滑为 45°；可加 `ra` 记录坡度/安息角阈值；Stone 的 `pressure>120` 判定有编码疑问（§12） |
| 火/熔岩/燃烧链与烟 | Fire/`rb` 燃烧倒计时/Wood/Oil/Plant/Fungus 的 `rb` 系统 + `burns` 烟/压力源（`species.rs:591-754,1046-1172`） | 有“燃烧计时+概率生火+遇水熄灭+GPU 烟”完整链，可直接借用；缺“温度扩散”（火不会烤热邻居，只随机点燃）与“风助火势”（wind 不增强火）——可在 `update_fire` 读取 `get_fluid` 风/压扩展 |
| 爆炸/冲击（炸弹、陨石、闪电） | Dust 高压爆燃（`species.rs:91-128`）、Fire 点燃脉冲 `pressure:80`、GPU 压力场 | 缺“全局爆炸/冲击波”API；可加 `SandApi::explode(cx,cy,r,power)` 写 `burns.pressure` 一圈并清/转 `cells`；闪电可加 `Species::Lightning` 或临时高能 `Fire` |
| 生物（人、动物）与移动 | 仅 `Mite` 网格生物（`species.rs:1218-1294`），无独立实体层 | 差距最大：WorldBox 生物是带血量/饥饿/归属/移动的实体。迁移建议：网格单元继续承载静态/粉末/液体，另建 `entities: Vec<Entity>` + 网格 `entity_id` 槽（或 `Cell` 用特殊 id 指向侧表），用分块空间哈希做邻域查询，`tick` 中先 CA 后实体；把 Mite 的“3×3 采样+rb 跳跃”升级为实体移动/寻路 |
| 文明/国家/人口/战争 | 无（见 §5） | 需自建宏观层：每 N tick（如每 60 tick）结算；实体归属聚合成“定居点/国家”图；可用事件队列与任务调度（本项目无事件队列，需新增） |
| 玩家“上帝能力”（雨、火山、龙卷风、闪电、陨石、造墙/造山） | 19 个画笔元素 + Wind splat（`ui.js:545-551`、`fluid.js:653-659,870-904`）；`paint` 圆形笔刷（`lib.rs:252-284`） | 迁移落点：`paint(x,y,size,species)` 与 `splat` 已是“工具原语”；新增工具=“在网格/流体上执行一组原语”（如火山=定时 `paint` Lava + `set_fluid` 压力；龙卷风=连续 `splat` + 旋转速度场）；`window.UI.state.selectedElement` 的工具模式可扩展为工具枚举 |
| 世界地图/群系/存档分享 | 固定 300² 单屏；PNG 存档 + md5 分享 + Fork 树 | 群系/多区域需要更大的网格与分块加载（当前无分块）；分享/Fork 机制可直接复用并加 `format_version`；若做 Mod，需要把 §7.3 的 4–5 处注册点表驱动化并暴露稳定 API（当前无） |
| 回放/多人/确定性 | 无；RNG 被 `Math.random()` 污染（§3.5） | 统一 RNG + 存种子/流体状态 + 固定 tick（当前帧率耦合）；见 Must-6 |

### 11.3 极简可复刻 CA 架构蓝本（伪代码）

```
// 数据（单份内存，GPU/存档共用）
cells: [Cell; W*H]      // { species:u8, ra:u8, rb:u8, clock:u8 }
winds: [Wind; W*H]      // { dx:u8, dy:u8, pressure:u8, density:u8 } ← GPU 上帧回写
burns: [Wind; W*H]      // CPU 本帧写入的烟/压/风源 → GPU
gen: u8; rng: SplitMix64

fn get(x, y): Cell { if out_of_bounds: return Wall; cells[x*H+y] }
fn set(x, y, c)    { if out_of_bounds: return; cells[x*H+y] = c with clock = gen+1 }
fn get_fluid(x,y): Wind { winds[x*H+y] }
fn set_fluid(x,y, w)    { burns[x*H+y] = w }

fn tick():
  // pass 1: 风送（读上帧 winds）
  for x in 0..W: for y in 0..H:
     c = get(x,y); if c==Empty: continue
     if c.clock.wrapping_sub(gen) == 1: continue
     w = get_fluid(x,y); wx = w.dy - 126; wy = w.dx - 126
     (dx,dy) = (sign(wx>thr[c]), sign(wy>thr[c])) // 反向同理
     if (dx,dy)!=(0,0) and get(x+dx,y+dy)==Empty:
        set(x,y,Empty); set(x+dx,y+dy,c)
  gen += 1
  // pass 2: 规则（奇偶交替方向）
  for i in 0..W:
     x = (gen%2==0) ? W-1-i : i
     for y in 0..H:
        burns[x*H+y] = ZERO
        c = get(x,y)
        if c.clock.wrapping_sub(gen) == 1: continue   // 本 pass 已被写入/移动
        RULES[c.species](c, api{x,y})                  // 只做 ±2 邻域 get/set/get_fluid/set_fluid/rng
  gen += 1

// 每帧（rAF）：
on_frame():
  tick()
  gpu.update(cells, burns)   // 上传 burns/cells 纹理 → 流体多 pass → readPixels 到 winds
  render(cells)              // RGBA8 数据纹理 → 按 species 着色的片元着色器
```

## 12. 避坑、失败教训与未竟之处

每条给出**精确行号 + 触发条件**（除特别注明外均为静态阅读 [推断]/[归纳]）。

1. **`unsafe { mem::transmute(u8 -> Species) }` 无校验判别值（UB 风险）**
   - 位置：`species.rs:429`（`update_cloner` 的 `let mut clone_species = unsafe { mem::transmute(cell.rb as u8) };`）与 `species.rs:492`（`update_rocket` 的 `clone_species = unsafe { mem::transmute(cell.rb as u8) }`）。
   - 触发条件：`cell.rb` 取任何不在 `Species` 合法判别值集合（0..=9, 11..=19）的字节，例如 `rb = 10`（Sink 被删）、`rb = 20`、`rb = 100`（Rocket 未定目标时虽写 `rb=100`，但 `update_rocket` 在 `491-495` 先判断 `rb != 100` 才 transmute，因此 100 被避开；但 `Cloner` 没有这个保护：若某存档/篡改 PNG 让 Cloner 的 `rb=10/20/21/255`，或 `Cell::new` 之外的路径写入了非法 `rb`），或通过 `clone_species as u8` 的 UB 传播。Rust 中 `transmute` 到无判别值的枚举是未定义行为，可能生成任意值/崩溃。
   - 修复方向：`Species::from_u8(u8) -> Option<Species>`（`match` 合法值），非法时回退 `Empty`/`Sand`。
2. **运算符优先级：`rb == 0 && Fire || Lava`**
   - 位置：`species.rs:290-292`（oil）、`686`（wood）、`809`（plant）、`1052`（fungus）。
   - 触发条件：任意这些元素处于 `rb != 0`（已燃烧/已点燃）且邻居为 `Lava`（或 oil 的 `nbr Oil && 1<rb<20`）。Rust `&&` 优先级高于 `||`，表达式等价 `(rb==0 && Fire) || Lava || ...`；实际后果：wood/plant/fungus 的 `set(0,0, rb=90/20/10)` 会被后续 `if rb>1`/`else if rb==1`（用旧 `rb`）覆盖，大多不改变最终结果，但会多一次 `set`（多打 clock 戳，可能覆盖同一 pass 内其他人写入的该格）；oil 的 `new_cell=rb:50` 同样被 `rb>1` 分支覆盖，仅在旧 `rb∈{0,1}` 时生效。若作者本意是“未燃烧且遇火/熔岩”，应加括号；若本意就是“熔岩无视 rb 直接点燃”，也应拆成显式分支避免误读。
3. **`api.rand_int(1) == 0` 恒真**
   - 位置：`species.rs:136`（stone 高压变沙）、`species.rs:762`（ice 高压化水）。
   - 触发条件：`fluid.pressure > 120` 成立时，`rand_int(1) = gen_range(0..1) = 0`，条件恒真，所以相变是“必发”而非概率。若想 50% 应写 `rand_int(2)==0`。
4. **`get_fluid` 读 `winds`、`set_fluid` 写 `burns` 的读写不对称 + 1 帧延迟**
   - 位置：`lib.rs:109-118`；调用点 `species.rs:93-95,134-136,760-762`（读）与 `106-111,309-314,598-620,633-638,735-740`（写）；清 `burns` 在 `lib.rs:213-218`。
   - 触发条件：任何规则在同一 tick 内 `set_fluid(...)` 后立刻 `get_fluid()` 读到的仍是上一帧 GPU 的输出（且 `winds.density` 通道由 `velocityOut` 输出 0，恒为 0）；新写入的烟/压在下一帧 `fluid.update()` 后才进入 GPU，再下一帧才可能回写 `winds`——因果链至少 2 帧[归纳]。
   - 关于“清零顺序”：`burns[idx]` 在规则 pass 轮到该格时先清零（`213-218`），然后才执行规则（`219-226`）。由于 `set_fluid` 只写当前规则格自己的 `idx`（`114-118`），邻居写入不会落到别格，因此**不存在“被邻居提前写入后被清零吞掉”的问题**（第一轮报告中的该推测经复核不成立，特此更正）。但若未来给 `set_fluid` 增加“写邻居”能力，必须把清零移到 pass 开始前的整数组 `fill(ZERO)`，否则会吞源项。
5. **压力阈值的绝对字节比较（编码口径不一致）**
   - 位置：`velocityOut.glsl:8-15` 把 `p` 编码为 `clamp(p,±250)/500 + 0.5`（即 `p=0` → 0.5 → 约 127/128 字节）；规则却用 `wind.pressure > 120` 绝对阈值（`species.rs:95,136,762`）。按此编码，静压 `p=0` 对应 127/128 > 120，条件在“压力 > -14.7”时恒成立——若运行时石头/尘/冰确如源码字面那样“无压也触发”，则与 `info.js` 的“Stone: turns into sand under pressure / Dust: dangerously explosive”描述不符；可能实际压力场常态为负值或另有约定未读到。
   - 需要运行验证：在浏览器中查看 `winds.pressure` 分布与首批 Stone/Dust 行为。迁移时应显式定义零偏（例如 `wind.pressure.wrapping_sub(128) as i8` 后与阈值比较），不要混用绝对字节与有符号量。
6. **`burns`/`cells` 纹理创建为 RG 格式却以 RGBA/UNSIGNED_BYTE 上传**
   - 位置：`fluid.js:354-371` 用 `rg.internalFormat`/`rg.format`（WebGL2 下 `RG16F`/`RG`）/`halfFloatTexType` 创建 `burns`、`cells`；`fluid.js:595-619` 却 `gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, burnsData/cellsData)`。
   - 触发条件：WebGL2 路径每帧无条件执行。按 WebGL2 规范，`internalformat` 与 `format` 不匹配（`RG16F` vs `RGBA`）产生 `INVALID_OPERATION`，纹理可能保持为空或上一状态；若线上可用，可能依赖具体实现的宽容行为或实际走了 WebGL1 分支。迁移时直接用 `RGBA8` 纹理（`gl.RGBA/gl.RGBA/gl.UNSIGNED_BYTE`）创建这两张纹理即可，这也与 `cellsData` 的 4 字节布局一致。
7. **`gradientSubtract.glsl` 的风力轴/系数 hack**
   - 位置：`gradientSubtract.glsl:24-26`：`vec2 wind = texture2D(uWind, vUv).xy; velocity.yx += wind * -25.; // hack, probably wrong for X`。
   - 问题：`Wind.dx/dy` 与纹理/网格轴的对应关系跨 4 处（`lib.rs:399-400`、`velocityOut.glsl:8-15`、`gradientSubtract.glsl:24-26`、`sand.glsl:25-29`）靠手工约定；`-25`、`126`、`512²`、`0.99` 是无注释魔法数。注释自认“probably wrong for X”。迁移时应做“风场单位测试”：给单格 `Wind`，断言风把它往哪个网格方向吹，并用可视化调试层验证。
8. **bug/隐患清单（按严重度）**
   - `update_acid` `ra - 60` 的 u8 回绕（`species.rs:1179-1183`）：`ra<60` 时减 60 变 196..255，不满足 `<80` → 酸被“续命”；触发条件：`ra<60`（正常 `paint` 最小值约 61 可避开，但 `ra` 来自随机/存档时可能 <60）。
   - `update_fungus` 的 `(cell.ra as i32 + drift) as u8`（`species.rs:1073-1074`）：`ra<7` 且 drift 负时回绕成 ~250，导致色相/能量跳变。
   - `update_seed` 落在 `Sand/Plant/Fungus` 的判定只看随机方向 `dxf` 的斜下方 `(dxf,1)`（`species.rs:954-963`），不检查正下方 `(0,1)` 之外的更多位置，可能穿过实心下方继续下落（当 `dxf=0` 时检查正下；`rand_dir` 有 1/3 概率为 0，1/3 为 ±1，所以只在斜下空时错过正下的肥沃物而继续下落）[归纳]。
   - `update_plant` 蔓延时 `set(-dx, dy, EMPTY_CELL)`（`species.rs:858`）会抹掉对侧任意非空元素（不仅水/菌），属于“扩散连根拔起”的副作用；`update_fungus` 啃木直接替换目标格（`species.rs:1098-1106`）而不检查目标是否已被其他规则改动。
   - `Rocket` 的 `3..=50` 的 `ra` 无分支处理（`species.rs:520-588`）；`Cell::new` 用 JS `Math.random()`（`lib.rs:42`）导致克隆/火箭产物打破 Rust RNG 确定性。
   - `Cloner` 的 3×3 循环里 `break` 只跳出内层，外层继续跑；`rb==0` 找到目标后不会立即 `break` 外层，但 `cell.rb` 是旧值仍为 0，后续邻居不会再覆盖 `clone_species`（局部变量），只多算几次 `api.get`（`species.rs:431-452`）。
   - `update_fire` 的 `degraded.ra = ra - (2 + api.rand_dir()) as u8`（`species.rs:594`）：`ra<3` 时 u8 下溢（在 `ra<5` 分支之前计算），虽不影响最终熄灭但会瞬时产生一个大 `ra` 的 `degraded` 副本，若随后写入邻居（`ra<5` 分支先 return，不会写；仅当 `ra≥5` 且 `rand_dir=-1` 时 ra-1≥4 无下溢），实际安全[归纳]。
   - `gradientSubtract.glsl:31-38`：Wall（1）与 Cloner（5）被当固体零速；但 `sand.glsl:66-68` 的 Cloner 是紫色工具而非墙——玩家可能奇怪“为什么风穿不过（或边界处）Cloner”；`type==6`（Fire）不衰减速度，导致火焰区风阻为零。
   - `index.js:102-112` 主循环在 `window.paused` 时仍调用 `drawSand()`，但 `fluid.update()` 不跑，`fluid-canvas` 上残留上一帧烟；`reset()` 只在手动重置时清空。
   - `ui.js:460-465` 的举报过滤被 `return true;` 短路（见 §5）。
   - `functions/src/index.ts:15-27` 默认 `validateUpload = () => ({valid:true})`——公开部署若未提供私有 `validate-upload.ts`，任意内容可上传；`index.ts:267-268` 先返回 201 再做后台更新 `children`（失败只打日志），可能计数不一致。
   - `js/benchmark.js:17` 引用 `Species.Air`（枚举中不存在，`benchmark.js:9-18` 的 `setup()` 会传入 `undefined`），`/bench` 路径实际可能报错或画出空元素[推断]；`js/boot.js:62-65` 的 `drawBowl()` 使用未定义的 `h/d`（死代码）；`js/app.js:13` 与 `js/components/ui.js:60` 存在两份不同的 `sizeMap`（前者 `[2,5,10,18,30,45]`，后者 `[1,3,7,19,39]`，`paint.js` 用的是后者）。
   - `js/fluid.js:758` 留有 `//TODO`（压力循环前）；`js/index.js:6-8` 硬编码 Sentry DSN；`js/api.js:11-18` 硬编码 Firebase Web 配置（公开配置，但配合可选校验缺失值得注意）。
   - 许可证不一致：`LICENSE:1`（MIT）vs `package.json`（`MIT OR Apache-2.0`）；二次分发以 `LICENSE` 与 `js/fluid.js:1-21` 的 MIT 声明为准。
9. **不要照抄的清单**
   - 不要抄 `unsafe transmute` 读寄存器与 `rand_int(1)` 这类“看似概率”的写法；
   - 不要抄“帧率 = tick 率”的主循环（无固定步长/倍速），至少为回放/测试加固定步长模式；
   - 不要把 `ra/rb` 语义分散到 17 个函数而无表格/枚举常量（可读性差，且 `rb` 在不同物种含义全不同）；
   - 不要抄“PNG 无版本头 + 无 schema 校验 + 服务端默认不校验上传”的存档链；
   - 不要抄把 `Math.random()` 混进规则的做法；
   - 不要抄“绝对压力字节 >120”这类与编码口径脱节的阈值，除非你先定义清楚的 signed 解码；
   - 不要抄 4 份重复的 `sizeMap`/死代码/无测试占位；用单一常量与类型检查。


## 13. 关键源码导读路径

1. `crate/src/lib.rs:18-69` — `Wind`/`Cell`/`EMPTY_CELL`/`Universe`：4 字节内存布局与字段语义。
2. `crate/src/lib.rs:71-168` — `SandApi`：±2 邻域 `get/set`、越界返回 Wall、写戳、`get_fluid/set_fluid`、全部随机辅助。
3. `crate/src/lib.rs:180-231` — `Universe::tick`：风送 pass → `generation+=1` → 奇偶翻转规则 pass（清 burns + `update_cell`）→ `generation+=1`。
4. `crate/src/lib.rs:252-284` — `paint`：圆形笔刷、只覆盖 Empty/擦除、`ra` 配色公式与 `clock=generation`。
5. `crate/src/lib.rs:286-333` — 撤销栈（全量 clone、上限 50）与 `new`（固定 RNG 种子 `0x734f6b89de5f83cc`）。
6. `crate/src/lib.rs:352-439` — `blow_wind` 物种风阈值表（500/70/60/54/50/40/35/30/10/5）、`wx/wy` 解码与托起两格条件；`update_cell` 的 `clock` 跳过判断。
7. `crate/src/species.rs:12-67` — `Species` 判别值（含 10/20/21 留洞）与 `Species::update` 的 `match` 分派。
8. `crate/src/species.rs:69-165` — `update_sand`/`update_dust`/`update_stone`：颗粒下落、密度交换、高压爆燃/沙化、石拱支撑。
9. `crate/src/species.rs:167-282` — `update_water`：`ra%2` 极性、scoot double（`rb:6`）、单格滑（`rb:3`）、bump、opinion 传播、被注释的旧实验。
10. `crate/src/species.rs:284-413` — `update_oil`（`rb:50` 燃烧链）与 `update_gas`（`rb` 分子数分裂/合并）。
11. `crate/src/species.rs:428-471` — `update_cloner`：`rb` 存物种 id、3×3 采样、10% 克隆。
12. `crate/src/species.rs:473-589` — `update_rocket`：`ra` 分段状态机（0/1/2/>50）、`rb` 目标物种、`join_dy_dx` 方向编码、20%/20%/60% 转向。
13. `crate/src/species.rs:591-754` — `update_fire`（`ra` 寿命、`burns dy:150`）、`update_lava`（水→石）、`update_wood`（`rb:90`、每 4 tick 生火、遇水 `density:220`）。
14. `crate/src/species.rs:755-1044` — `update_ice`（7% 冻结）、`update_plant`（木蔓延、水/菌蔓延、`random*random*100+ra>165` 生长）、`update_seed`（扎根 `rb=rand(253)+1`、抽茎/开花/繁殖）。
15. `crate/src/species.rs:1046-1294` — `update_fungus`（扩散/啃木/生长）、`update_acid`（`ra-=60` 腐蚀）、`update_mite`（`ra` 朝向、`rb` 跳跃、3×3 感知觅食）。
16. `crate/src/utils.rs:3-41` — `adjacency_left/right` 八邻域环转向查表、`join_dy_dx`/`split_dy_dx` 3×3 方向编码。
17. `js/index.js:74-133` — 300×300 世界、`renderLoop` 的 tick→fluid→draw、Reset 两次清流体、Ctrl+Z 撤销。
18. `js/paint.js:34-153` — mousedown 压撤销栈 + 100ms 重复、`smoothPaint` 沿 `step=max(size/5,1)` 补点、坐标换算与 clamp。
19. `js/fluid.js:50-58,81-193` — 流体配置默认值、WebGL2/1 能力探测与半浮点格式回退链。
20. `js/fluid.js:300-494` — 8 张 FBO 的创建（velocity/density/divergence/curl/pressure/burns/cells/velocityOut）、`createFBO/createDoubleFBO`、WASM 三视图。
21. `js/fluid.js:544-868` — 每帧 13 步管线；重点 `595-619`（上传 burns/cells）、`663-781`（curl/vorticity/divergence/clear/25 次压力迭代）、`787-814`（velocityOut+PBO/fence 回读）、`822-851`（加风力+固体边界）。
22. `js/fluid.js:870-915` — `splat`（速度/密度两次高斯 splat）与 `multipleSplats`。
23. `js/glsl/velocityOut.glsl:6-15`、`js/glsl/gradientSubtract.glsl:17-40`、`js/glsl/advection.glsl:11-19`、`js/glsl/clear.glsl:7-11` — CPU↔GPU 的四个耦合点与魔法数（`-250..250/500+0.5`、`-25`、`0.99`、`512²`）。
24. `js/render.js:10-100` — regl 全屏三角+数据纹理渲染、`snapshot`、`pallette()` 离屏取色。
25. `js/glsl/sand.glsl:19-137` — 19 个 type 的 HSV 颜色分支、`snoise3/snoise2` 动画与抖动、快照模式。
26. `js/components/ui.js:19-60,171-212,296-409` — 元素按钮自动生成、上传（转置 PNG）、SVG 导入、加载（旋转翻转+逐字节回填）、暂停/点赞。
27. `js/convertSVG.js:3-132` — `rgbaToSpecies` 的灰阶特判与 7×3 颜色量化表；`svgToImageData` 的 300×300 重排。
28. `js/boot.js:7-61` — 初始沙丘/种子动画；`js/benchmark.js:32-104` — cpu/fluid 分段计时基准。
29. `functions/src/index.ts:64-111` — Firebase ID token 校验；`115-295` — 上传（词过滤、可选校验、md5 内容寻址、限流、双 PNG、Postgres 写入、children 计数）。
30. `functions/src/index.ts:299-489` — 列表/搜索（全文、时间窗、评分、parent、隐藏 bad、reportcount）。
31. `functions/src/index.ts:565-865` — 投票、举报自动裁决、管理员 judge/ban-ip、trending 热词。
32. `sandspiel.postgres:1-86` — creations/votes/reports/bans/rulings 表结构、tsvector 触发器与索引。

## 14. 局限与未验证项

- **浅克隆**：`git log` 仅 1 条提交，无法确认历史演化、`plan.md` 的落地过程、`jbuilder`/旧版流体耦合是否曾不同。
- **未运行验证**（按纪律不构建、不运行仓库脚本）：以下均为静态阅读结论，需在浏览器/Node 中复核：
  1. `fluid.js:595-619` 的 RG16F 纹理按 RGBA/UNSIGNED_BYTE 上传是否在 WebGL2 下报 `INVALID_OPERATION`；
  2. `velocityOut.glsl` 的静压编码（0.5≈127/128）与规则 `pressure > 120` 的绝对阈值是否导致静息也触发 Dust/Stone/Ice 相变；
  3. `burns`/`cells` 纹理采样在 `gradientSubtract.glsl` 中的实际通道对齐（`.r`=物种 id 在 `RG16F` 下的量化）；
  4. `/bench` 中 `Species.Air` 为 `undefined` 时的实际行为；
  5. 主循环 `fluid.update()` 首帧 `window.UI.state` 是否已定义。
- **未逐行精读的部分**：`js/components/browse.js`（330 行，列表/搜索/投票/举报 UI）仅检索关键路径；`js/components/admin.js`（298 行）、`js/components/signin.js`（125 行）、`js/components/signinButton.js`（98 行）、`js/components/Post.js`（174 行，读了 1-90 与 27-61 检索）、`js/components/hypertext.js`、`js/components/menu.js`、`js/components/info.js`（读了全文 114 行）、`js/convertSVG.js` 全文已读；`functions/migration.ts`（76 行）未读；`functions/src/index.ts` 中 `GET /reports` 与管理端部分 SQL、部分限流 SQL 未逐行核对；`firebase.json`、`firestore.rules`、`firestore.indexes.json`、`storage.rules`、`manifest.json`、`assets/*` 仅目录级浏览。
- **外部信息**：`README.md` 提到的作者博客《Making Sandspiel》(maxbittker.com/making-sandspiel) 未联网核对；`js/fluid.js` 注明改编自 Pavel Dobryakov 的 WebGL-Fluid-Simulation，本报告未逐行比对其与原版的差异，仅按仓库实际代码解读。
- **数值性能**：仓库没有保存任何 benchmark 输出；本报告的一切复杂度/性能判断为结构分析 [归纳]，没有实测 ms/帧率。
- **WorldBox 对照**：§11.2 的 WorldBox 侧能力描述来自公开产品常识 [归纳]，未在此仓库或外部文档中核实，仅用于迁移对照。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`webpack` 入口 `js/bootstrap.js:4` 异步 `import("./index.js")` → `index.js:21` import `crate/pkg` → `index.js:75` `Universe.new(300,300)`（`lib.rs:303-333`）→ 若 `!isBench`：`index.js:96` `startFluid({universe})`（初始化 WebGL 上下文/FBO/着色器/纹理，`fluid.js:47-300`）、`index.js:97` `startWebGL({canvas,universe})`（regl 程序与数据纹理，`render.js:10-62`）→ `index.js:112` `renderLoop()` 立即执行一次：`universe.tick()`（`lib.rs:180-231`）→ `fluid.update()`（`fluid.js:544-868`）→ `drawSand()`（`render.js:58-61`）→ `requestAnimationFrame(renderLoop)` 进入下一帧；随后 `index.js:116` `boot(300,300)` 通过 `await sleep` 异步往 `cells` 里追加初始沙丘与种子（`boot.js:26-52`）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
顺序：① 风送 pass（读上帧 `winds`，读/写 `cells`，`lib.rs:186-200`，写戳=gen+1）→ ② `gen+=1` → ③ 规则 pass（按 `gen%2` 决定 x 方向，逐格先 `burns[idx]=0` 再 `update_cell`；规则读 `cells`/`winds`、写 `cells`/`burns`，写 `cells` 戳=gen+1 使本 pass 后续跳过，`lib.rs:202-228`）→ ④ `gen+=1`。依赖：规则只依赖 3×3~5×5 邻域的 `cells` 与上一帧 `winds`；GPU 流体依赖上一帧规则写出的 `burns` 与本帧/上帧 `cells` 纹理（`fluid.js:595-619`）；渲染依赖本帧 `cells`；三者按 tick → fluid → render 串行（`index.js:105-108`）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
无注册表/数据流程，需手工改：① `crate/src/species.rs:12-37` 加枚举判别值；② `species.rs:40-66` `match` 加分支并实现 `update_xxx`（可用 `SandApi` 全部能力）；③ `crate/src/lib.rs:362-397` `blow_wind` 阈值 match（否则默认 40）；④ `js/glsl/sand.glsl:36-133` 加 `type==<id>` 颜色分支（否则无颜色）；⑤ 可选 `js/convertSVG.js:66-74` 量化表；⑥ 若需自定义流体边界，改 `gradientSubtract.glsl:31-38` 的分类（默认落入 0.95 阻尼）；⑦ UI 按钮与调色板由 `ui.js:545-551` 与 `render.js:74-100` 自动生成无需改。若加“建筑/物品/事件”这类非网格对象，本项目没有对应扩展点，需新建实体/事件系统。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以 `Mite` 为例（`species.rs:1218-1294`，每 tick）：① 读 `ra<20` 得水平倾向 `dx=ra-1`，读 `rb` 决定 `dy`（`>10` 向上跳并 `rb-=1`；`2..=10` 下落并 `rb-=1`；`<=1` 原地）；② 随机采样 3×3：`sx=(i%3)-1`、`sy=(rand_int(1000)%3)-1`，`sample=get(sx,sy).species`；③ 危险判断（Fire/Lava/Water/Oil → 自杀）；④ 食物判断（Plant/Wood/Seed 且 `i>800` → 移过去吃掉；Dust → 80% 吃掉/20% 被消耗）；⑤ 行动：前方 `(dx,dy)` 为 Empty → 走过去；否则若 `dy==1 && i>800` → 设 `ra=1+ndx`（新朝向，6% 保持旧向）、`rb=10+(i%10)`（跳高）准备下一 tick 起跳；否则原地（若左/右/上三面皆 Mite 则死亡；若下方是 Ice 且有横向空位则滑走）。没有目标记忆/任务队列/寻路。

**(5) 实体如何存储、索引、查找、销毁？**
没有独立实体。所有对象（包括唯一生物 Mite）就是 `cells` 数组里一个 4 字节 `Cell`，索引 `x*height+y`（`lib.rs:338-340`）；查找 = 直接下标（规则内相对偏移 ±2）；销毁 = `set(dx,dy,EMPTY_CELL)` 或 `set(0,0,EMPTY_CELL)` 覆盖（如 `species.rs:1249,1253,1282`）。无句柄/ID 池/生成销毁队列；`Cloner`/`Rocket` 用 `rb` 存“物种 id”而非实体引用。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
无寻路（A*/流场/导航网格都没有）。空间查询只有规则内的局部 `api.get(dx,dy)`（O(1) 数组下标，`|dx|,|dy|<=2`）和全局线性扫描：`tick` 的两趟 `for x { for y }` 为 O(W·H)（300×300 时每趟 90,000 格）；`update_mite` 的 3×3 随机采样是 O(1)；没有空间哈希/四叉树/分块索引。缓存局部性靠 4 字节紧凑数组与邻域访问；无显式缓存/脏区。

**(7) 世界如何生成、随机性/种子如何管理？**
生成：固定 300×300 空世界（`index.js:74`、`lib.rs:303-333`）+ `boot.js:26-52` 的正弦沙丘与种子初始绘制；无程序化地形。随机性：Rust `SplitMix64` 固定种子 `0x734f6b89de5f83cc`（`lib.rs:322`），经 `SandApi` 的 `rand_int/once_in/rand_dir/rand_dir_2/rand_vec/rand_vec_8` 供规则使用；但 `Cell::new`（`lib.rs:42`）与植物/种子/菌（`species.rs:905,1024,1158`）调用 `js_sys::Math::random()`，且 `paint`（`lib.rs:276`）用 `self.rng.gen::<f32>()`；存档不保存 RNG/`generation`，加载后随机序列从头开始，因此跨平台/跨存档不可复现。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：仅 `cells` 的内存字节（PNG 像素 R=`species`、G=`ra`、B=`rb`、A=255；`clock` 被丢弃）——`ui.js:173-205`；不含 `winds`、`burns`、`rng`、`generation`、`undo_stack`、`width/height`（固定 300）、流体密度/速度。读档 `ui.js:385-399` 把 PNG 像素逐字节写回 `cells`（A=255 使所有格 `clock=255`），随后 `flush_undos` + `push_undo` + 暂停。版本迁移：无版本号、无迁移代码；依赖 `Cell` 布局、`Species` 判别值、`sand.glsl` 分支、转置/旋转约定永久兼容；`functions/migration.ts` 是数据库迁移而非存档迁移。一致性：服务端以 `md5(cells)` 做去重与内容 id，但默认 `validateUpload` 放行（`index.ts:21-27`），且 PNG 可被任意篡改后上传。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
候选瓶颈：① 单线程 CPU `tick` 两趟 90k 格 + 每格多次 `get/set`（`lib.rs:186-228`）——作者手段：`Empty/Wall` 早退（`lib.rs:356-358`、`species.rs:42-43`）、`clock` 写戳免双缓冲、邻域限制 ±2、4 字节紧凑数组；② GPU 流体每帧 300²×25 次压力迭代 + 多次全屏 pass（`fluid.js:663-851`）——手段：`TEXTURE_DOWNSAMPLE` 可降分辨率（`fluid.js:198-200,301-302`）、半浮点纹理、`velocityOut` 8 位打包、PBO+fence 异步回读（`455-463,801-814`）；③ GPU→CPU 回读/上传带宽——每帧两次 `texImage2D` 上传 + 一次 `readPixels`（`595-619,801-814`）。实测数据缺失：`benchmark.js:32-104` 只测不存；`fps.js:47-71` 仅低帧率打点。**结论（[归纳]）**：作者没有提供实测瓶颈数据；按代码结构，CPU 两趟全网格扫描与单线程规则是扩展网格时最先撞墙的地方。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- 画笔类权力（雨、火、酸、造墙、造山、擦除）：复用 `Universe::paint(x,y,size,species)`（`lib.rs:252-284`）与 `paint.js` 的输入管线；在 `ui.js:536-551` 的 `selectedElement` 上扩展“工具模式”（当前 `-1` 已表示 Wind），工具=“按帧调用若干 `paint`/`set_fluid`/`splat`”。
- 力场类权力（风、龙卷风、引力）：最小侵入点是 `fluid.js:870-904` 的 `splat(x,y,dx,dy,color)`（直接往速度场加速度）与 `burns` 的 `Wind` 源项；或由 JS 通过 `universe.winds()` 指针直接写 `winds`（GPU 会在下一帧 `readPixels` 覆盖，需谨慎[推断]）。
- 规则类权力（闪电、爆炸、变异、时间加速）：加一个 `Species` 值（按 §7.3 改 4–5 处）或给 `Universe` 加 `#[wasm_bindgen]` 方法（如 `explode(cx,cy,r)`：遍历圆内 `cells` 改物种/清空，并写 `burns` 的 pressure/dy），前端在 `ui.js` 加按钮调用——对现有 17 个规则函数零改动。
- 渲染类权力（高亮/选区/工具预览）：改 `sand.glsl`/`render.js` 的 uniform；不影响模拟。
- 最大程度不侵入：不改 `tick`/`species.rs` 现有规则，把新玩法做成“外部事件源”（JS 定时器/用户输入）调用 `Universe` 的导出方法或直接写 `cells` 内存视图；缺点是会打破“只有 tick 写 cells”的不变量，写 `cells` 时应同步 `clock = 当前 generation`（可加 `paint` 作为安全入口）[归纳]。

