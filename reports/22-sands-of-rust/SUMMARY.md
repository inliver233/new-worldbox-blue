# 22-sands-of-rust 精炼摘要

- 项目：sands-of-rust | 来源：https://github.com/wg-romank/sands-of-rust | commit：`5a9fbbec71d1cb4f855ab7413b49dee588ed5bf8`（2022-04-20，单提交快照） | 许可证：仓库无 `LICENSE` 文件（复用有法律风险）
- 技术栈：Rust（`wasm-bindgen`→WASM）+ WebGL 1.0 片元着色器（GLSL ES 1.00）+ 外部 `glsmrs` 路径依赖 + JS/webpack 4 | 规模：27 个文件、手写源码约 850 行（Rust 715、GLSL 285、前端 244） | 核心目录：`src/`、`shaders/`、`www/`、`docs/`
- 架构范式：极小“函数式 map 思维 + 数据驱动规则表 + 薄 wasm-bindgen 宿主壳”；无 ECS/Actor/事件总线
- 一句话定位：用 **块元胞自动机（BCA）+ 四相位步进网格** 在 WebGL1 片元着色器里并行模拟落沙的可行性原型；不依赖 CPU 回读，状态只活在两张浮点纹理里
- 成熟度：**停滞/原型演示**（唯一提交在 2022-04；依赖未发布 crate `Cargo.toml:17`、`README.md:70`，无法独立构建；`text:47-50` 自述规则宏/更多物质/刚体均未做；`docs/` 与 `www/` 已漂移）

## 五大精华

1. **块元胞自动机消除顺序依赖**：2×2 块整体 `图案→结果`，块内 4 格读取同一结果矩阵的各自角列、块间不重叠，因此无写冲突；9 条手写沙规则由 `with_symmetry` 自动补镜像成 18 条（`src/rules.rs:14-61`、`shaders/compute.frag:124-175,189-226`）。
2. **四相位步进网格**：`timedGridIndex` 按 `time_step mod 4` 对 `gid∈{1..4}` 做四种置换，轮换 2×2 块锚点的奇偶类，既保持块划分无重叠，又让每格四帧内当遍四种角角色，支持对角流动（`shaders/compute.frag:46-122`）。
3. **规则纹理化 + `mat4` 取列**：图案/结果各存 `[next_po2,2]` 浮点纹理、同偏移，扫描时 `pattern == nh` 比较、按 `gid` 取结果列，未匹配返回 `nh * vectorId(gid)` 保持原值（`src/rules.rs:87-118`、`shaders/compute.frag:177-187,189-226`）。
4. **`(idx+0.5)/n` 一值两用**：类型编码同时是调色板 texel 中心，display 直接以 `vec2(pixel.r,0)` 查色；枚举是类型/颜色/调色板/JS UI 的唯一真源（`src/cell.rs:29-48`、`shaders/display.frag:12-17`、`www/index.js:57-80`）。
5. **模拟/显示分辨率解耦 + 画笔 uniform 注入**：模拟按 `50 格/英寸` 换算、显示放大到画布全分辨率并加静态噪声（`www/index.js:11-14`、`src/lib.rs:155-168,252-266`）；画笔用 3 个 uniform 在邻域采样前覆盖本格四角，无需回读（`shaders/compute.frag:27-44`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **BCA + 步进网格作为 GPU 视觉物理层**：把串行 CA 改写成块内封闭变换（`shaders/compute.frag:72-175`）；局限是只能表达整块守恒变换、规则数在 WebGL1 下约 255 条封顶（`compute.frag:20-21,194-197`）。
- [Must] **多通道/类型/颜色/UI 单一真源**：`#[wasm_bindgen] enum CellType` + `EnumIter` 驱动编码、调色板与 JS 按钮（`src/cell.rs:8-48`、`www/index.js:57-80`）；新增物质只改 Rust 枚举与规则数组。
- [Must] **模拟格与屏幕像素分离**：模拟 FBO `w×h`、显示 FBO 画布分辨率（`src/lib.rs:155-168`、`www/index.js:11-14`），性能与观感解耦。
- [Must] **CPU 参考实现 + 黄金单测校准 GPU**：`src/field.rs:39-181,191-278` 用 Rust 实现同构 BCA 并文本可视化；本项目两份实现已漂移（CPU 两相位 vs GPU 四相位，`field.rs:40-61` vs `compute.frag:72-122`），移植时须共享同一份相位/规则定义。
- [Should] **乒乓 FBO 交换（去掉多余 copy）与 WebGL2/WebGPU 升级**：当前 update 后固定 copy 一次全场（`src/lib.rs:238-250`、`copy.frag:7-9`）；改用可交换 FBO 句柄并向 `texelFetch`/整数纹理/compute shader 迁移可解除常量循环与浮点相等限制。

## 避坑与不要照抄 Top 3

- **别照抄浮点相等匹配 + 常量 512 规则循环**：`pattern == nh` 依赖过滤/精度、规则上限约 255 条；先用整数 ID 纹理或 storage buffer（`compute.frag:194-226`、`rules.rs:87-118`）。
- **别把 `Field::new` 的 `h-1` 语义与前置 `Wall` 行带进运行期**：CPU 值数组长度 `width*(height-1)`，`bytes()` 前置一行 `Wall`，与 GPU 纹理高同值不同义（`field.rs:13-34`、`lib.rs:147,163`）。
- **别把 `timeStep` 当无限累加浮点传 uniform，也别学无回读单对象设计**：`f32` 尾数 ~2^24 帧后 `mod 4` 失真 `[推断]`（`www/index.js:147`、`lib.rs:225`、`compute.frag:74`）；无 `readPixels`/存档/实体耦合（`lib.rs:120-270`）。

## 独特亮点（其他项目没有的）

- 在 WebGL1 无 compute 的年代，把 BCA 步进网格完整映射到片元着色器，并用 `mat4` 列选择做“取自身角”的优雅回退（`compute.frag:177-187,225`）。
- 规则表“图案/结果同偏移存储 + 自动 Y 镜像”，用极少代码换来规则数据化（`rules.rs:14-21,87-118`）。
- 画笔作为采样前覆盖的 uniform 注入，暂停时也能涂画（`compute.frag:37-44,236-240`）。
- 作者 `text` 自述完整记录“Elm→WASM→GPU”的取舍与 GPU 调试只能染色的痛点，是罕见的一手设计史料。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- GPU BCA 只适合做视觉物理层（沙/水/岩浆），核心瓦片、生物、国家、历史留在 CPU 权威层；GPU 纹理状态难存档、难查询、难确定。
- 若做 GPU 物理层：直接选 WebGL2/WebGPU；状态用整数纹理/storage buffer；FBO 用可交换句柄；相位用 `u32 & 3`；以空块/活跃块剪枝替代全屏扫描。
- 规则与类型做成数据驱动注册表（JSON/RON/TS），构建期生成 Rust/GLSL/UI 常量，并对规则数设配额或索引。
- “类型编码=调色板坐标”的思想可升级为 `u16 类型 ID + 调色板查表`；显示层与更新层严格解耦。
- 任何 GPU 内核都配 CPU 参考实现与黄金用例，但两份实现共用同一份规则/相位定义，避免漂移。

## 局限与未验证项

- `glsmrs` 不在仓库，浮点纹理扩展、wrap/filter、行翻转、`Pipeline::shade` 内部不可核实（`Cargo.toml:17`）。
- 未构建/未运行；性能（2K/4K、iPhone 6、带宽估算）均为作者自述或算术推断，无基准代码。
- CPU/GPU 相位与左右方向约定不一致；`play_pause.getElementById`/`record.getElementById` 疑似静态 bug（`index.js:92,107`），未浏览器实测。
- `docs/` 中 bundle/wasm/图片未逐行读；无许可证；git 仅 1 个提交，无法追溯 `Water` 被移除的历史。

## 关键源码路径

- `src/lib.rs:140-269` — `Render::new` 资源创建与 `Render::frame` 三 pass 调度
- `src/cell.rs:8-48` — `CellType`、`(idx+0.5)/n` 打包、调色板纹理
- `src/rules.rs:14-118` — 9 条规则、镜像生成、`[next_po2,2]` 双纹理布局
- `src/field.rs:40-151,191-278` — CPU 参考实现（`grid_idx`/`encodde_neighborhood`/`step`）与 5 个单测
- `shaders/compute.frag:46-122` — `gridIndex`/`timedGridIndex` 步进网格
- `shaders/compute.frag:124-226` — `neighborhood`、`vectorId`、`gravityBlackMagic` 规则扫描
- `shaders/compute.frag:228-242` — `main`（update/暂停）
- `shaders/display.frag:8-24` — 调色板查表 + 逐像素噪声
- `www/index.js:11-17,139-153` — 50 格/英寸换算与 rAF 限频循环
- `text:10-50` — 作者自述设计动机、调试困难与未竟计划

## 置信度与推荐精读指数

- 置信度：**高**（仓库极小，19 个手写/配置文件全文精读，锚点已逐条核对存在；`glsmrs` 外部依赖与运行时行为为唯一盲区）
- 精读指数：★★★★☆（4/5；思想密度高、代码短小，适合作为 GPU CA 入门与迁移边界参考）
- 原文报告：`reports/22-sands-of-rust/REPORT.md`（约 1.1 万中文字）；另见 `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md`、`notes/`
