# 21-sandspiel 精炼摘要

- 项目：Sandspiel（包名 `sandtable`） | 来源：https://github.com/MaxBittker/sandspiel | commit：`9936e06`（浅克隆，仅 1 条提交） | 许可证：MIT（`LICENSE:1`；`package.json` 另写 `MIT OR Apache-2.0`）
- 技术栈：Rust→WASM（wasm-bindgen、rand_xoshiro）+ WebGL2/WebGL1（regl + GPU 流体求解器）+ React 16 + webpack 5；后端 Firebase Functions/Auth/Storage + PostgreSQL | 规模：108 文件；Rust 约 1790 行（`species.rs` 1294、`lib.rs` 440）、`js/fluid.js` 1009 行、`ui.js` 603 行、`functions/src/index.ts` 881 行；非 Cargo workspace，单 crate + 前端 + 后端
- 架构范式：内存契约驱动的混合范式——“枚举分派的过程式元胞自动机（CPU） + 多 pass 渲染管线（GPU 流体/像素渲染）”，三方通过 WASM 线性内存中的三个定长数组零拷贝互通
- 一句话定位：300×300 落沙沙盒（19 种元素 + 风/烟/压力），配作品 PNG 存档、内容寻址分享与 Fork 树的社区平台
- 成熟度：活跃维护（2026-09 仍有提交，依赖升级到 webpack5/workbox7），但 README 承诺的“可编程 CA API/自定义元素”未实现；测试仅占位 `1+1=2`（`crate/tests/web.rs:11-13`）

## 五大精华

1. **4 字节 Cell 即全部状态**：`Cell { species: u8, ra: u8, rb: u8, clock: u8 }`（`crate/src/lib.rs:28-36`），`#[repr(u8)]` 枚举 + `#[repr(C)]` 使其恰为 RGBA8 四字节：R=物种、G=`ra`（年龄/能量/色相）、B=`rb`（倒计时/方向/克隆目标/气体质量）、A=`clock`。同一份字节同时是模拟状态、WebGL 纹理与 PNG 存档（`js/fluid.js:490-494`、`js/render.js:19`、`ui.js:171-212`）。
2. **两遍 tick + 写戳防重入 + 交替扫描**：每帧先 `blow_wind` 风送遍、再按物种规则遍，`generation` 每 pass 自增，扫描 x 方向随奇偶翻转（`lib.rs:180-231`）；`set` 写格时把 `clock` 置 `gen+1`，更新入口以 `clock.wrapping_sub(gen)==1` 跳过本 pass 已写入的格子（`lib.rs:104-107,433-439`），因此不需要双缓冲。
3. **规则 = match 分派 + 每元素一个邻域函数**：`Species::update`（`species.rs:39-67`）分派到 17 个 `update_*`，只通过 `SandApi::get/set` 读写 ±2 邻域，越界读返回 `Wall`、写丢弃（`lib.rs:77-108`）。用 `ra/rb` 组合出水波 opinion、燃烧计时、种子抽茎开花、火箭分段状态机、螨行走等，全部规则不到 1300 行。
4. **CPU 元胞 ↔ GPU 流体 4 字节耦合**：GPU 稳定流体解算每帧经 `velocityOut.glsl:8-17` 将 (vx,vy,p) 限幅编码进 RGBA8 回读到 `winds` 内存，`tick` 据此吹动低阈值元素；CPU 写 `burns{dx,dy,pressure,density}` 上传为纹理，`advection.glsl:13-18` 注烟、`clear.glsl:8-11` 加压力源、`gradientSubtract.glsl:20-39` 加风力并按物种 id（Wall/Cloner）把固体格速度清零。WebGL2 下用 PBO + `fenceSync` 异步回读（`fluid.js:801-814`）。
5. **社区存档即截图**：保存把 `cells` 转置成 PNG（`.data.png`）+ 渲染快照；后端以 `md5(cells)` 为内容寻址 id、`parent_id` 记录 Fork（`functions/src/index.ts:138-139,262-263`、`ui.js:171-212,326-409`）；加载把 PNG 像素逐字节回填 `cells` 内存，连寄存器原值一并恢复，世界暂停展示。

## 可复用设计 Top 5（Must/Should）

- [Must] 4 字节单元 + 通用 `ra/rb` 双寄存器：以最小状态表达复杂行为，且天然是 GPU 纹理/存档格式（`crate/src/lib.rs:28-36`）。
- [Must] clock 写戳 + 奇偶交替扫描：免双缓冲防同 tick 重入，并削弱方向偏置（`crate/src/lib.rs:203-207,433-439`）。
- [Must] 相对偏移 ±2 的 `SandApi` 与越界返回 `Wall`：规则局部化、缓存友好、硬边界零成本（`crate/src/lib.rs:77-108`）。
- [Should] CPU CA + GPU 流体分流，只交换每格 4 字节 `Wind` 接口（`js/fluid.js:595-619,783-851`、`js/glsl/gradientSubtract.glsl:17-40`）。
- [Should] GPU 状态异步回读（PBO + fence，WebGL1/iOS 退同步）（`js/fluid.js:455-463,801-814`）。
- [Nice] 笔画级全量撤销（`push_undo` 克隆整张 `cells`，上限 50，`lib.rs:286-301`）与像素/SVG 量化导入（`convertSVG.js:3-100`）：实现成本极低，适合原型期；网格扩大后需改为分块快照或逆操作日志。

## 避坑与不要照抄 Top 3

- `unsafe { mem::transmute(cell.rb as u8) }` 把寄存器当枚举用（`species.rs:429,492`），越界即 UB；应改成带校验的 `from_u8`。
- 规则多处以 `js_sys::Math::random()` 破坏确定性（`lib.rs:42`、`species.rs:905,1024,1158`），撤销只克隆 `cells` 不存 `winds/burns/rng/generation`（`lib.rs:286-297`），无法确定性回放。
- 细节 bug 与约定漂移：`rb == 0 && Fire || Lava` 优先级错误（`species.rs:686` 等，熔岩无视 rb）、`rand_int(1)==0` 恒真（`species.rs:136,762`）、`get_fluid` 读 `winds` 而 `set_fluid` 写 `burns` 且 `burns` 在规则前被清零（`lib.rs:109-118,213-218`）、`gradientSubtract.glsl:26` 自认 x 轴 hack、`burns/cells` FBO 创建为 RG 格式却按 RGBA 上传（`fluid.js:354-371,595-619`，[推断] 运行时会报错）。

## 独特亮点（其他项目没有的）

- 调色板由真实渲染器离屏渲染生成（`js/render.js:74-100` `pallette()`），着色器是颜色的唯一来源；`sand.glsl:36-133` 用物种字节驱动 HSV + simplex 噪声动画，同一套渲染器兼顾快照。
- 世界“存档”是原始内存的转置 PNG，服务端以 md5 内容寻址去重并形成 Fork 树；SVG 粘贴可经“色相×明度”查表量化成元素（`js/convertSVG.js:63-76`）。
- 水用 `ra` 极性做“opinion 传播”形成自平整水面（`species.rs:193-234`），把元胞自动机做出类流体观感而无需流体求解。
- 规则阶段对每格先清 `burns[idx]` 再由规则写入，于是“谁在这一 tick 里产烟/产压、何时被 GPU 看到”完全由扫描顺序与下一帧决定——一种极省接口的延迟写入模式，但也埋下顺序依赖的坑（`lib.rs:209-226`）。
- 整个模拟内核不到 1800 行 Rust、无第三方物理引擎，前端两个画布（沙层 + 半浮点流体层）叠加即完成全部表现，工程体量与效果之比非常高。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 把“元素—规则—寄存器—颜色—存档”压进一份固定字节布局，先换取极低的数据搬运成本，再谈扩展。
- 底层环境物理（风/烟/压力）可交给 GPU，但接口应收敛成每格固定字节的小缓冲，CPU 规则以 1 帧延迟读取即可。
- 规则以 `match species` 起步最快，元素超过约 20 种或需要 Mod 时再抽出数据表与脚本钩子（本项目未做）。
- 先写清坐标约定（x/y 方向、风单位编码）再实现耦合，否则会留下 `-126` 类魔法数与轴交换 hack。
- 存档必须带版本号、统一 RNG 并随档保存种子/流体状态，才能在副本上做确定性回放与多人同步。

## 局限与未验证项

- 浅克隆仅 1 个 commit，历史与实测性能数字缺失（`js/benchmark.js` 只测不存）；未运行构建，格式不匹配、`burns` 清零吞源项、`Species.Air` 引用等均为静态阅读的 [推断]。
- 未精读 `js/components/admin.js`、`browse.js`、`signin*.js`、`functions/migration.ts` 等非模拟子系统；`js/fluid.js` 核心算法源自 WebGL-Fluid-Simulation，未评估其原始正确性；作者博客未联网核对。

## 关键源码路径

- `crate/src/lib.rs:28-69` — Cell/Wind/Universe 的内存布局
- `crate/src/lib.rs:180-231` — tick 两遍循环、奇偶交替扫描、generation
- `crate/src/lib.rs:352-439` — blow_wind 阈值表与 clock 跳过逻辑
- `crate/src/species.rs:39-67` — Species 分派入口（枚举判别值见 12-37）
- `crate/src/species.rs:167-282` — update_water 的 ra 极性与 opinion 传播
- `crate/src/species.rs:473-589` — update_rocket 分段状态机与转向查表
- `crate/src/species.rs:930-1044` — update_seed 生长/开花流程
- `crate/src/utils.rs:3-41` — 邻域转向表与方向编码
- `js/index.js:74-133` — 300×300 世界、renderLoop、撤销快捷键
- `js/fluid.js:544-868` — GPU 流体每帧管线与 CPU↔GPU 耦合
- `js/glsl/velocityOut.glsl:6-17`、`js/glsl/gradientSubtract.glsl:17-40` — 风场编码/回写与固体边界
- `js/render.js:10-100` — regl 沙层渲染、快照与调色板
- `js/components/ui.js:171-212,326-409` — PNG 存档与按字节加载
- `functions/src/index.ts:115-290` — 上传校验、md5 内容寻址、GCS 与 Postgres

## 置信度与推荐精读指数

- 置信度：高（核心 Rust 内核、GLSL 耦合与存档/加载路径全部逐行读过；仅运行时行为与社交 UI 次要模块未验证） | 精读指数：★★★★★ | 原文报告：`reports/21-sandspiel/REPORT.md`（约 6200 中文字）
