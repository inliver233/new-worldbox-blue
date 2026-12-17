# 21-sandspiel 逐文件精读台账（READING_LOG）

> 仓库：`repos/21-sandspiel`（commit `9936e06`，浅克隆）。阅读方式：**全文** = 用 Read/cat 完整读完；**分段** = 按行号分段读完全文或绝大部分；**检索** = 仅 rg/sed 命中关键路径，未逐行读。行数为 `wc -l` 实测值。

| # | 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---:|---|---:|---|---|---|---|
| 1 | `README.md` | 31 | 全文 | 项目自述/构建 | 落沙 + Rust/WASM + WebGL + JS 胶水；目标分享/Fork 与可编程 CA API（未实现）；构建命令 `cd crate && wasm-pack build`；流体源自 WebGL-Fluid-Simulation | `README.md:9-14,16-26,30-31` |
| 2 | `plan.md` | 25 | 全文 | 设计待办 | 未落地的元素愿望清单：Nutrients（Moisture/Sugar/Nitrogen）、Substrates（Dirt/Stone/Water）、Plants（kelp/grass/flower/vine）、Fungus（mycilium/puff-cap）、Animals（worm/ant/snail/shrimps） | `plan.md:1-25` |
| 3 | `LICENSE` | 21 | 全文 | 许可 | MIT，Copyright (c) 2018 Max Bittker；与 `package.json` 的 `MIT OR Apache-2.0` 不一致 | `LICENSE:1-3` |
| 4 | `package.json` | 68 | 全文 | 前端依赖/脚本 | React 16 + regl 1.3 + firebase 8 + glslify + dat.gui；devDeps webpack 5、wasm-pack-plugin、workbox 7；脚本 build/start/deploy | `package.json:6-64` |
| 5 | `webpack.config.js` | 104 | 全文 | 构建 | `WasmPackPlugin(crateDirectory: crate, extraArgs:"--target bundler")`；`experiments.asyncWebAssembly`；glsl 经 raw-loader+glslify-loader；生产追加 GenerateSW | `webpack.config.js:16-19,70-72,75-86` |
| 6 | `index.html` | 120 | 全文 | 页面壳 | 两个叠加 canvas（sand-canvas、fluid-canvas）与 #ui/#fps；广告/GA 脚本；manifest/PWA；移动端 meta | `index.html:110-114` |
| 7 | `crate/Cargo.toml` | 49 | 全文 | Rust crate 配置 | 包名 sandtable，`cdylib+rlib`；依赖 wasm-bindgen/js-sys/rand/rand_xoshiro/web-sys(console)/getrandom(js)；release `opt-level=3,lto=true,wasm-opt -O4` | `crate/Cargo.toml:1-49` |
| 8 | `crate/.cargo/config.toml` | 6 | 全文 | Rust 构建目标 | 固定 `wasm32-unknown-unknown`，rustflags `--no-entry` | `crate/.cargo/config.toml:1-6` |
| 9 | `crate/src/lib.rs` | 440 | 全文 | 模拟内核/主循环/内存布局 | `Cell{species,ra,rb,clock}` 4 字节；`Wind{dx,dy,pressure,density}`；`tick` 风送+规则两遍、奇偶交替扫描；写戳 `clock=gen+1` 防重入；`blow_wind` 阈值表与 -126 解码；`paint` 圆刷；撤销全量 clone×50；固定 RNG 种子 | `lib.rs:18-36,59-69,180-231,252-284,286-333,352-439` |
| 10 | `crate/src/species.rs` | 1294 | 分段（3 段读完） | 元素规则 | `Species` 19 值（10/20/21 留洞）；17 个 `update_*` 的完整行为/寄存器/常量；水 opinion、燃烧 rb 链、种子生长、火箭 `ra` 状态机、螨 AI；3 处 `Math.random()` 破坏确定性；2 处 `transmute` UB 风险 | `species.rs:12-67,167-282,428-589,591-754,802-1172,1218-1294` |
| 11 | `crate/src/utils.rs` | 57 | 全文 | 邻域编码 | `adjacency_left/right` 八邻域环转向查表；`join_dy_dx=(dx+1)*3+(dy+1)` 与逆；panic hook 条件编译 | `utils.rs:3-41,43-57` |
| 12 | `crate/tests/web.rs` | 13 | 全文 | 测试 | 仅 `assert_eq!(1+1,2)` 占位，无实质测试 | `tests/web.rs:11-13` |
| 13 | `js/index.js` | 144 | 全文 | 主循环/入口 | 300×300 世界、`renderLoop`（fps→tick→fluid→draw）、Reset 两次清流体、Ctrl+Z 撤销、粘贴 SVG、Sentry 初始化 | `index.js:74-133,135-141` |
| 14 | `js/bootstrap.js` | 6 | 全文 | 异步入口 | 单一 `import("./index.js")` 处理 wasm 异步加载 | `bootstrap.js:4` |
| 15 | `js/app.js` | 63 | 全文 | 路由/UI 壳 | React Router 路由表；另一份未用于绘制的 `sizeMap=[2,5,10,18,30,45]` | `app.js:13,39-61` |
| 16 | `js/api.js` | 25 | 全文 | Firebase 初始化 | `firebase.initializeApp` 硬编码 Web 配置；导出 `functions/storage` | `api.js:11-25` |
| 17 | `js/constants.js` | 5 | 全文 | 常量 | pixel ratio 3/4（未被其他核心文件引用） | `constants.js:1-5` |
| 18 | `js/paint.js` | 153 | 全文 | 输入/画笔 | mousedown 压撤销栈+100ms 重复；`smoothPaint` 沿 `max(size/5,1)` 插值（≤1000 点）；坐标换算与 clamp；多指触摸 | `paint.js:34-42,92-119,130-153` |
| 19 | `js/render.js` | 102 | 全文 | 渲染/调色板 | regl 全屏三角+每帧刷新 `cells` 数据纹理；`sand.glsl` 着色；`snapshot` 150×150；`pallette()` 离屏渲染取色 | `render.js:10-100` |
| 20 | `js/fluid.js` | 1009 | 分段（2 段读完） | GPU 流体/耦合/回读 | 配置默认值；WebGL2/1 探测与格式回退；8 张 FBO（RG16F 的 burns/cells 却按 RGBA 上传）；每帧 13 步管线；PBO+fence 异步回读；splat；指针事件；dt 上限 0.016 | `fluid.js:50-58,81-193,300-494,544-868,870-915,936-1004` |
| 21 | `js/fluidShaders.js` | 76 | 全文 | 着色器编译 | 编译 12 个着色器并返回句柄 | `fluidShaders.js:2-75` |
| 22 | `js/boot.js` | 67 | 全文 | 初始场景 | 正弦沙丘 + 种子动画（sleep 16/180ms）；`stopboot` 中断；`drawBowl` 死代码 | `boot.js:7-65` |
| 23 | `js/benchmark.js` | 104 | 全文 | 性能测试 | `/bench` 50×20 测 cpu/fluid/render 分段耗时；`Species.Air` 不存在 | `benchmark.js:9-18,32-104` |
| 24 | `js/fps.js` | 73 | 全文 | 帧率监控 | 30 帧滑动均值；每 600 采样向 GA 打点 <50/40/30/20 | `fps.js:14-73` |
| 25 | `js/layout.js` | 54 | 全文 | 响应式布局 | 按横竖屏与广告位计算 canvas/UI 样式 | `layout.js:1-54` |
| 26 | `js/votes.js` | 26 | 全文 | 投票查询 | 批量 `GET api/votes?ids=`（≤200） | `votes.js:4-26` |
| 27 | `js/convertSVG.js` | 132 | 全文 | 图像导入 | `rgbaToSpecies` 灰阶特判 + 7×3 色相×明度量化表；`svgToImageData` 300×300 重排 | `convertSVG.js:3-79,81-132` |
| 28 | `js/components/ui.js` | 603 | 全文 | 主 UI/存档/Fork 入口 | 元素按钮由 `Species` 键生成；Dust 彩虹色；上传转置 PNG（A=255）；SVG 导入；按 hash 加载（旋转 -90°+翻转+逐字节回填）；点赞/限流/提交错误码 | `ui.js:19-60,171-294,296-409,464-600` |
| 29 | `js/components/info.js` | 114 | 全文 | 帮助文案 | 元素说明：Stone 成拱/高压变沙、Ice 冻水、Dust 易爆、Seed 长在沙/植物/菌等 | `info.js:75-108` |
| 30 | `js/components/benchmarkRunner.js` | 47 | 全文 | 基准 UI | 挂载后跑 `runBenchmark`，显示日志 | `benchmarkRunner.js:13-27` |
| 31 | `js/components/Post.js` | 174 | 部分（1-90 全文，其余检索） | 社区 thread/Fork | `fetchParent` 取父帖（`.slice(0,20)`）；`fetchChildren` 按 parent 列表；投票/举报按钮 | `Post.js:27-61` |
| 32 | `js/components/browse.js` | 330 | 检索 | 作品列表 | `GET api/creations` 列表/搜索；投票/举报请求；分页 requestId 防竞态 | `browse.js:111-170,206,238` |
| 33 | `js/styles.css` | — | 检索 | 样式 | canvas 层叠与 `pointer-events` | `styles.css:15,38,52,121` |
| 34 | `js/glsl/*.glsl`（14 个） | 411 合计 | 全文 | 渲染/流体着色器 | `advection` 注烟 0.99 阈值；`clear` 压力源 512²；`pressure` Jacobi；`gradientSubtract` 风力 -25+固体分类；`velocityOut` 限幅±250/500+0.5；`sand.glsl` 19 分支 HSV 颜色 + simplex 噪声 | 见 `APPENDIX.md` §E |
| 35 | `functions/src/index.ts` | 881 | 分段（约 70% 重点路径） | 后端 API/存储 | ID token 校验；可选 validateUpload（默认放行）；md5(cells) 内容寻址 20 位公开 id；IP 40/用户 5 限流；双 PNG 入 GCS；Postgres 写入与 children 计数；列表/全文搜索/投票/举报/审核/封禁/热词 | `index.ts:15-27,64-111,115-295,299-489,565-865` |
| 36 | `functions/src/admin.ts` | 14 | 全文 | 管理白名单 | 可选本地 `admin-list` 模块，缺失则无人是管理员 | `admin.ts:1-12` |
| 37 | `functions/src/ranges.ts` | 17 | 全文 | 封禁配置 | 硬编码 IP 段列表（GCP 段等） | `ranges.ts:1-17` |
| 38 | `functions/.env` | 3 | 全文（仅键名） | 后端配置 | `PG_CONNECTION_NAME/PG_USER/PG_NAME`；密码在 Secret Manager | `functions/.env:1-3`、`index.ts:29-34` |
| 39 | `sandspiel.postgres` | 88 | 全文 | 数据库 schema | creations/votes/reports/bans/rulings 表、唯一索引、tsvector 触发器、各查询索引 | `sandspiel.postgres:1-86` |
| 40 | `.gitattributes` / `.gitignore` | 10 / 12 | 全文 | 仓库配置 | linguist-vendored 标记核心 JS；忽略 crate/pkg、target、dist、node_modules 等 | `.gitattributes:1-10`、`.gitignore:1-12` |

## 未读/仅浏览文件与原因

- `js/components/admin.js`（298 行）：管理后台 UI，与模拟内核/迁移无关；仅确认存在与路由（`app.js:23-29`），未逐行读。
- `js/components/signin.js`（125）、`signinButton.js`（98）、`menu.js`（16）、`hypertext.js`（41）：FirebaseUI 登录与通用小组件，非核心；仅通过 `ui.js`/`app.js` 引用点了解作用。
- `js/components/Post.js:91-174`：帖子卡片渲染与投票/举报按钮细节，非模拟相关；关键数据流已在 27-61 与 `browse.js` 检索中确认。
- `js/components/browse.js` 完整 330 行：仅检索请求/投票/举报/防竞态路径，未逐行读渲染 JSX。
- `functions/migration.ts`（76 行）：历史数据迁移脚本（猜测为数据库迁移而非存档格式迁移），未读；已在 §14 注明。
- `functions/src/index.ts` 内 `GET /reports`（493-537）与部分限流 SQL（142-193 中的若干查询）未逐行核对，仅按返回码与上下文描述。
- `firebase.json`、`.firebaserc`、`firestore.rules`、`firestore.indexes.json`、`storage.rules`、`manifest.json`、`assets/*`（图标/字体/ads.txt 等 30+ 文件）：部署与静态资源，不载模拟逻辑。
- `pnpm-lock.yaml`、`yarn.lock`、`functions/package-lock.json`、`functions/tsconfig.json`、`functions/tslint.json`、`.babelrc`：锁文件与工具配置，未读。
- `crate/pkg/`、`crate/target/`、`dist/`、`node_modules/`：构建产物/依赖，不在仓库中（已 gitignore）。
