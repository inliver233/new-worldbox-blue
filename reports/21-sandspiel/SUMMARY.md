# 21-sandspiel 精炼摘要

- 项目：Sandspiel（Rust 包名 `sandtable`） | 来源：https://github.com/MaxBittker/sandspiel | commit：`9936e06`（浅克隆仅 1 条提交，2026-09-09） | 许可证：MIT（`LICENSE:1`；`package.json` 另写 `MIT OR Apache-2.0`）
- 技术栈：Rust→WASM（wasm-bindgen、rand_xoshiro）+ WebGL2/WebGL1（regl + GPU 稳定流体）+ React 16 + webpack 5；后端 Firebase Functions/Auth/Storage + PostgreSQL | 规模：108 文件；Rust 约 1790 行（`lib.rs` 440、`species.rs` 1294）、`fluid.js` 1009、`ui.js` 603、`functions/src/index.ts` 881；**非 Cargo workspace**，单 crate + 前端 + 后端
- 架构范式：内存契约驱动的混合范式——枚举分派的 CPU 元胞自动机 + 多 pass GPU 流体/像素渲染；三方通过 WASM 线性内存中 `cells/winds/burns` 三个定长数组零拷贝互通
- 一句话定位：300×300 落沙沙盒（19 种元素 + 风/烟/压力），配 PNG 即存档、md5 内容寻址分享与 Fork 树社区
- 成熟度：活跃维护（近期升级 webpack5/workbox7/firebase-tools15，校验模块改为可选），但 README 的“可编程 CA API”未实现；测试仅 `1+1=2` 占位（`crate/tests/web.rs:11-13`）

## 五大精华

1. **4 字节 Cell 即全部状态**：`Cell { species: u8, ra: u8, rb: u8, clock: u8 }`（`crate/src/lib.rs:28-36`），R=物种、G=`ra`（色相/年龄/能量/朝向/极性）、B=`rb`（倒计时/跳跃高度/克隆或火箭目标/气体质量/滑动惯性）、A=`clock`（写戳）。同一份字节同时是模拟状态、RGBA8 纹理、PNG 存档（`fluid.js:490-494`、`render.js:19`、`ui.js:173-205`）。
2. **两遍 tick + 写戳防重入 + 奇偶交替扫描**：`lib.rs:180-231` 先风送 pass（读上帧 GPU 回写的 `winds`）再规则 pass，`generation` 每 pass 自增；`set` 写格时置 `clock=gen+1`，入口 `clock.wrapping_sub(gen)==1` 跳过本 pass 已写入格（`lib.rs:104-107,433-439`），因此无需双缓冲；规则 pass 的 x 方向随 `gen%2` 翻转（`lib.rs:203-207`）。
3. **规则 = match 分派 + 17 个邻域函数**：`Species::update`（`species.rs:39-67`）分派到 17 个 `update_*`，只通过 `SandApi::get/set` 读写 ±2 邻域（越界读返回 `Wall`、写丢弃，`lib.rs:77-108`）。用 `ra/rb` 组合出水波 opinion（`ra%2` 极性+`rb` 惯性）、木/油/植物 `rb` 燃烧倒计时、种子抽茎/开花/繁殖、火箭 `ra` 分段状态机、螨的跳跃觅食；全部规则不到 1300 行。
4. **CPU 元胞 ↔ GPU 流体经 4 字节 Wind 双向耦合**：GPU 每帧 `velocityOut.glsl:8-15` 把 (vx,vy,p) 限幅 ±250、`/500+0.5` 编码进 RGBA8 回读到 `winds`（WebGL2 用 PBO+`fenceSync` 异步，`fluid.js:801-814`）；CPU 写 `burns{dx,dy,pressure,density}` 上传纹理，`advection.glsl:13-18` 用 `.w` 注烟、`clear.glsl:8-11` 用 `.z*512` 平方做压力源、`gradientSubtract.glsl:24-38` 用 `.xy*-25` 加风并按物种 id 做边界（Wall/Cloner 零速、其余 0.95 阻尼）。
5. **社区存档即 PNG**：保存把 `cells` 转置成 `.data.png`（A 恒 255，丢弃 `clock`）+ 150×150 效果图；后端 `md5(cells)` 为内容 id、`parent_id` 记录 Fork（`functions/src/index.ts:138-139,224-265`、`ui.js:171-212`）；加载旋转 -90°/翻转后逐字节回填 `cells` 内存并暂停（`ui.js:372-399`）。

## 可复用设计 Top 5（Must/Should）

- [Must] 4 字节单元 + 通用 `ra/rb` 双寄存器：最小状态表达复杂行为，且天然是 GPU 纹理/存档格式（`crate/src/lib.rs:28-36`）。
- [Must] clock 写戳 + 奇偶交替扫描：免双缓冲防同 tick 重入；注意 8 位回绕约每 128 tick 可能误跳一次（`crate/src/lib.rs:104-107,201-207,433-439`）。
- [Must] 相对偏移 ±2 的 `SandApi` 与越界返回 `Wall`：规则局部化、缓存友好、硬边界零成本（`crate/src/lib.rs:77-108`）。
- [Should] CPU CA + GPU 流体分流，只交换每格 4 字节 `Wind` 接口；先 CPU 模拟风也可保持同接口（`fluid.js:595-619,787-851`、`velocityOut.glsl`、`gradientSubtract.glsl`）。
- [Should] GPU 状态异步回读（PBO+fence，WebGL1/iOS 退同步）与内容寻址分享/Fork（`fluid.js:455-463,801-814`、`functions/src/index.ts:138-139`）。
- [Nice] 笔画级全量撤销（50 快照×360 KB，`lib.rs:286-301`）与 SVG/像素量化导入（`convertSVG.js:3-100`）：原型期低成本；网格扩大后需分块快照或逆操作日志。

## 避坑与不要照抄 Top 3

- `unsafe { mem::transmute(cell.rb as u8) }` 把寄存器当枚举（`species.rs:429,492`），非法判别值即 UB；应改用带校验的 `from_u8`。
- 确定性与一致性缺陷：`Cell::new`/植物/种子/菌调用 `js_sys::Math::random()`（`lib.rs:42`、`species.rs:905,1024,1158`）破坏固定种子 `SplitMix64`；撤销/存档不保存 `winds/burns/rng/generation`（`lib.rs:286-301`）；痕迹：`paint` 写 `clock=generation` 而非 `gen+1`（`lib.rs:279`）。
- 规则与接口的细节坑：`rb == 0 && Fire || Lava` 优先级（`species.rs:290-292,686,809,1052`，后果被后续分支部分掩盖但多写一次）；`rand_int(1)==0` 恒真（`species.rs:136,762`）；`get_fluid` 读 `winds`、`set_fluid` 写 `burns` 且 `burns[idx]` 在规则前清零（`lib.rs:109-118,213-218`，已复核：因只写自身 idx 不会吞邻居源项）；压力绝对字节阈值 `>120` 与 `velocityOut` 静压编码 127/128 口径冲突（[推断] 待验证）；`burns/cells` 纹理创建为 RG16F 却按 RGBA/UNSIGNED_BYTE 上传（`fluid.js:354-371,595-619`，[推断] WebGL2 下会报 INVALID_OPERATION）；`gradientSubtract.glsl:26` 自认 x 轴 hack；`update_acid` 的 `ra-60` u8 回绕（`species.rs:1179-1183`）；`benchmark.js:17` 引用不存在的 `Species.Air`；两份不同的 `sizeMap`（`app.js:13` vs `ui.js:60`）；服务端默认 `validateUpload` 放行（`index.ts:21-27`）。

## 独特亮点（其他项目没有的）

- 调色板由真实渲染器离屏渲染生成（`render.js:74-100` `pallette()`），`sand.glsl:36-133` 是颜色的唯一来源，改着色器即全站换肤。
- 世界存档是原始内存的转置 PNG，服务端 md5 内容寻址去重并形成 Fork 树；SVG 粘贴经“色相×明度”7×3 表量化成元素（`convertSVG.js:63-76`）。
- 水用 `ra` 极性做 opinion 传播 + `rb` 滑移惯性（`species.rs:193-234`），不用流体求解就得到自平整水面；火/油/木/植物/菌用统一 `rb` 倒计时构建燃烧链，结果直接变成 GPU 的烟/压力/上升风。
- 整个模拟内核不到 1800 行 Rust、零第三方物理引擎，两个叠加画布（沙层 + 半浮点流体层）完成全部表现。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 把“元素—规则—寄存器—颜色—存档”压进一份固定字节布局，先换取极低的数据搬运成本，再谈扩展；新增元素目前要改 5 处（枚举/match/风阈值/着色器/量化表），自研应尽早表驱动+版本化 id 契约。
- 底层环境物理（风/烟/压力）可交给 GPU，接口收敛为每格固定字节缓冲，CPU 以 1 帧延迟读取；魔法数（0.99、512²、-25、126）要提成配置并写清坐标/编码约定。
- 规则以 `match species` 起步最快；元素 >20 或需 Mod 时改注册表与脚本钩子（本项目未做）。
- 存档必须带版本号、统一 RNG 并保存种子/流体状态，才能确定性回放与多人同步（本项目反面教材）。
- 若要加 WorldBox 式生物/国家，需在网格 CA 之外新建实体层与每 N tick 的宏观结算；`Mite` 只证明了“网格内小状态机”能做什么，不能替代实体 AI/寻路。

## 局限与未验证项

- 浅克隆仅 1 commit；无实测性能数字（`benchmark.js` 只测不存）；未运行构建，格式不匹配、静压阈值、`Species.Air`、首帧 `window.UI` 时序均为静态 [推断]。
- 未逐行精读 `browse.js`、`admin.js`、`signin*.js`、`Post.js` 后半、`hypertext.js`、`menu.js`、`functions/migration.ts`、`functions/src/index.ts` 的 `/reports` 与部分限流 SQL；`fluid.js` 核心算法源自 WebGL-Fluid-Simulation，未评估原始算法正确性；作者博客未联网核对。

## 关键源码路径

- `crate/src/lib.rs:28-69` — Cell/Wind/Universe 内存布局
- `crate/src/lib.rs:180-231` — tick 两遍循环、奇偶交替扫描、generation
- `crate/src/lib.rs:352-439` — blow_wind 阈值表与 clock 跳过逻辑
- `crate/src/species.rs:12-67` — Species 判别值（含留洞）与分派
- `crate/src/species.rs:167-282` — update_water 的 ra 极性与 opinion 传播
- `crate/src/species.rs:473-589` — update_rocket 分段状态机与转向查表
- `crate/src/species.rs:930-1044` — update_seed 生长/开花/繁殖
- `crate/src/species.rs:1218-1294` — update_mite 的感知与觅食
- `crate/src/utils.rs:3-41` — 邻域转向表与方向编码
- `js/index.js:74-133` — 300×300 世界、renderLoop、撤销快捷键
- `js/fluid.js:300-381,544-868` — FBO 格式与每帧 13 步流体管线
- `js/glsl/velocityOut.glsl:6-15`、`js/glsl/gradientSubtract.glsl:17-40` — 风场编码/回写与固体边界
- `js/glsl/advection.glsl:11-19`、`js/glsl/clear.glsl:7-11` — 烟源与压力源
- `js/render.js:10-100` — regl 沙层渲染、快照与调色板
- `js/components/ui.js:171-212,326-409` — PNG 存档与按字节加载
- `js/convertSVG.js:3-100` — 颜色→物种量化
- `functions/src/index.ts:64-111,115-295` — 鉴权、上传校验、md5 内容寻址、GCS 与 Postgres

## 置信度与推荐精读指数

- 置信度：高（Rust 内核、GLSL 耦合、fluid.js、ui.js、render.js、paint.js、index.js、convertSVG.js 全文精读；后端主路径分段精读；仅运行时行为与社交 UI 次要模块未验证） | 精读指数：★★★★★ | 原文报告：`reports/21-sandspiel/REPORT.md`（约 18000 中文字，含 §15 架构自测十问）
- 配套文档：`APPENDIX.md`（A–G 字段/常量/伪代码/调用链/100 条证据锚点/术语/待核验，约 5300 中文字）、`ESSENCE.md`（16 条精华卡）、`READING_LOG.md`（40 个文件台账）、`DEEP_DIVE_ELEMENTS.md`/`DEEP_DIVE_FLUID.md`/`DEEP_DIVE_PLATFORM.md`（专题分册）、`notes/`（5 篇 Agent Notes，verify=ok）、`EXTRA_INDEX.md`（索引）
