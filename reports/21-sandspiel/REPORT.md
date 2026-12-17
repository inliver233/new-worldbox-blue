# 21-sandspiel 深度调研报告：Sandspiel（Rust/WASM + WebGL 落沙元胞自动机）

> 说明：本报告只读访问了 `repos/21-sandspiel`。文中 `路径:行号` 均相对仓库根目录；`[推断]`/`[归纳]`/`[自述]` 表示非直接源码明证的内容。仓库为浅克隆（`git log` 仅 1 条提交，无法回溯历史）。

## 0. 元信息与仓库速览

- 项目 / 仓库：Sandspiel（包名 `sandtable`），来源 https://github.com/MaxBittker/sandspiel ，本地 `repos/21-sandspiel`。
- commit：`9936e06b07a583aedfba9589c0cead2917f405fb`，提交时间 `2026-09-09T22:40:41-04:00`，提交信息 “Load admin allowlist from optional local module”（浅克隆，历史不可见）。
- 规模：排除 `.git` 后共 108 个文件。扩展名统计：`.js` 26、`.png` 23、`.glsl` 14、`.json` 8、`.ts` 4、`.rs` 4、`.toml` 2、`.html` 2。核心代码行数：`crate/src/lib.rs` 440 行、`crate/src/species.rs` 1294 行、`crate/src/utils.rs` 57 行，Rust 合计约 1791 行；`js/fluid.js` 1009 行、`js/components/ui.js` 603 行、`js/benchmark.js` 104 行、`js/paint.js` 153 行、`js/render.js` 102 行、`js/index.js` 144 行；`functions/src/index.ts` 881 行（Firebase 后端）。
- 许可证：根目录 `LICENSE:1` 为 MIT（Copyright 2018 Max Bittker）；但 `package.json` 写 `"license": "(MIT OR Apache-2.0)"`，两处不一致。`js/fluid.js:1-21` 保留 Pavel Dobryakov WebGL-Fluid-Simulation 的 MIT 头。
- 维护状态：README 提供在线地址 `sandspiel.club`、`crate/Cargo.toml` 依赖较新（`rand 0.8.3`、`rand_xoshiro 0.6.0`、`web-sys 0.3`），`package.json` 已升级到 webpack 5 / firebase-tools 15 / workbox 7，说明近期仍在维护；但 `README` 中“可编程 CA API/上传自定义元素”的愿景未实现（`plan.md:1-17` 仍是设想清单）。`crate/tests/web.rs:11-13` 只有 `assert_eq!(1+1,2)` 占位测试。
- 一句话定位：一个 300×300 网格的“落沙”沙盒——Rust 编译到 WASM 负责元胞规则，WebGL 流体求解器负责风/烟与压力，`mem::` 指针零拷贝互通；前端用 React + Firebase 提供作品分享与 fork 的社区平台。

## 1. 项目定位与架构总览

**先纠正一个预期**：它并非 Cargo workspace，没有 `sim`/`core`/`website` 等 crate 划分。全仓只有一个 crate `sandtable`（`crate/Cargo.toml:2`，`crate-type = ["cdylib","rlib"]`），前端是普通 webpack 5 + React 16 项目，后端是 `functions/` 下的 Firebase Functions（Express + PostgreSQL）。可以按“三层”理解：

| 层 | 目录/文件 | 职责 | 与相邻层接口 |
|---|---|---|---|
| 模拟内核（Rust→WASM） | `crate/src/lib.rs`、`species.rs`、`utils.rs` | 网格存储、`tick()`、元素规则、画笔、撤销、RNG | 导出 `Universe`/`Cell`/`Wind`/`Species`；暴露 `cells()/winds()/burns()` 三个裸指针 |
| 表现与物理耦合（JS/GLSL） | `js/fluid.js`（GPU 流体）、`js/glsl/*.glsl`（14 个着色器）、`js/render.js`（regl 像素渲染） | 稳定流体求解、风/烟/压力、把 cells 渲染为彩色像素 | 直接以 `new Uint8Array(wasm.memory.buffer, ptr, W*H*4)` 读写 WASM 线性内存 |
| 交互与平台（JS/React/后端） | `js/index.js`（主循环）、`js/paint.js`、`js/components/ui.js`、`js/convertSVG.js`、`js/api.js`、`functions/src/index.ts` | 指针绘制、元素选择、PNG 快照上传/加载、Fork 树、投票/举报/管理 | Firebase Auth + Storage + Functions + Postgres（`sandspiel.postgres`） |

- 入口链：`js/bootstrap.js:4` 异步 `import("./index.js")`（因为 wasm 依赖）→ `js/index.js:74-117` 创建 `Universe.new(300,300)`、`startFluid`、`startWebGL`，启动 `renderLoop`，再 `boot()` 画初始地形 → `js/app.js:39-61` 用 React Router 挂载各页面。WASM 由 `@wasm-tool/wasm-pack-plugin` 在 webpack 构建时产出（`webpack.config.js:16-19`）。
- 模块依赖方向：`index.js` → (`crate/pkg`、`fluid.js`、`render.js`、`fps.js`、`paint.js`、`app.js`)；`fluid.js`/`render.js`/`components/ui.js` 直接 import `crate/pkg/sandtable_bg.wasm` 拿到 `memory`。后端的 `api/creations` 等接口与前端松耦合，可整体替换。
- 一次典型帧的数据流（见 §2、§8）：`requestAnimationFrame` → `universe.tick()`（读上一帧 GPU 回写的 `winds`，写 `burns`）→ `fluid.update()`（把 `cells`/`burns` 上传为纹理 → GPU 求解 → `velocityOut` 回写到 `winds` 内存）→ `drawSand()`（regl 把 `cells` 内存直接当 RGBA 纹理画到 sand 画布）→ 下一帧。

## 2. 核心模拟循环与时间调度

- 主循环在 `js/index.js:102-112`（符号 `renderLoop`）：浏览器 `requestAnimationFrame` 驱动，**没有固定步长、没有累加器、没有倍速**；每帧若 `!window.paused` 则依次 `fps.render()` → `universe.tick()` → `fluid.update()`，随后无论是否暂停都 `drawSand()`。因此模拟速度与显示器刷新率绑定（60Hz 即 60 tick/s，120Hz 即 120 tick/s 的“物理加速”）[归纳]。流体 `dt` 在 `js/fluid.js:558-559` 用 `Math.min((Date.now()-lastTime)/1000, 0.016)` 截断到 16ms。
- 暂停/继续：`window.paused` 布尔量，由 `ui.js:135-146` 的 `togglePause/play/pause` 切换；暂停时 tick 和 fluid 都不跑，但沙层仍重绘。没有单步按钮（`ui.js:512` 被注释）。
- 一次 `Universe::tick`（`crate/src/lib.rs:180-231`）分**两遍全网格扫描**：
  1. **风送阶段**（`lib.rs:186-200`）：对每个 (x,y) 调 `Universe::blow_wind(cell, wind, SandApi{..})`。`wind` 来自 `self.winds`（上一帧 GPU 回写）；按物种阈值判断是否被吹动，移动时先 `set(0,0,EMPTY)` 再 `set(dx,dy,cell)`。
  2. `generation = generation.wrapping_add(1)`（`lib.rs:201`）。
  3. **规则阶段**（`lib.rs:202-228`）：按物种更新。扫描顺序随 `generation` 奇偶翻转：`scanx = if generation%2==0 { width-(1+x) } else { x }`（`lib.rs:203-207`），即相邻 tick 一次从左到右、一次从右到左，以削弱方向偏置。对每格先把 `burns[idx]` 清零（`lib.rs:213-218`）再 `Universe::update_cell`。
  4. `generation = generation.wrapping_add(1)`（`lib.rs:230`）。所以每 tick `generation` 加 2，奇偶恰好对应扫描方向。
- **防重复更新机制（clock 写戳）**：每个 `Cell` 有 `clock: u8`。`SandApi::set` 写入任意格时强制 `clock = generation + 1`（`lib.rs:104-107`）；`update_cell`（`lib.rs:433-439`）与 `blow_wind`（`lib.rs:352-355`）入口都用 `if cell.clock - api.universe.generation == 1 { return; }`（`u8` wrapping 差值）跳过“本 pass 已被写入/移动”的格子。这避免了双缓冲，同时让“被移动的沙粒不会在同一 tick 被再处理一次”，也让相邻格通过 `api.set(dx,dy,...)` 就地把自己的副本推给邻居时，邻居本 pass 不会重复反应。代价是：同一 tick 内的先后次序决定结果，不能并行化[归纳]。
- **三块缓冲区**：`cells: Vec<Cell>`（主网格）、`winds: Vec<Wind>`（GPU→CPU 风场回写）、`burns: Vec<Wind>`（CPU→GPU 的源项，每 tick 清空后由火/油/熔岩/尘等写入）。`SandApi::get_fluid()` 读的是 `winds[idx]`，而 `set_fluid()` 写的是 `burns[idx]`（`lib.rs:109-118`）——命名与读写目标不一致；因此规则读取的“压力”其实是上一帧风场回写值，新写入的源项要等下一帧 GPU 处理后才可见。
- 撤销不是逐帧的，而是“笔画级”：`push_undo` 把整个 `cells` 克隆压入 `VecDeque`，`truncate(50)`（`lib.rs:286-289`）；`pop_undo` 仅恢复 `cells`（`lib.rs:291-297`），不恢复 `winds/burns/generation/rng`。JS 在 `mousedown/touchstart` 前压栈（`js/paint.js:36,64`），Ctrl/Cmd+Z 或 UI 按钮先 `reset()` 清流体再 `pop_undo()`（`js/index.js:119-133`、`ui.js:527-535`）。初始/载入作品后 `flush_undos` 再 `push_undo` 作为基线（`ui.js:320-321,397-398`）。
- 事件/延迟任务：没有游戏内事件队列或离屏模拟。唯一的“延迟”来自异步后端请求与 `boot()` 里 `await sleep(16/180)` 的入场动画（`js/boot.js:26-52`）。

## 3. 世界生成与环境模拟

- **世界生成极简**：固定 300×300（`js/index.js:74`），新建即全 `Empty`（`lib.rs:303-333`）。`boot()`（`js/boot.js:7-61`）用正弦曲线在地面撒三排沙丘：`paint(x, height-40+5*sin(x/20), rand*6+10, Sand)`，再每隔约 50px 撒 `Seed` 花种，形成初始景观。没有噪声/板块/侵蚀/气候系统。`plan.md` 仅列了营养素/植物/真菌/动物设想，未实现。
- **元素规则定义方式**：不是表驱动，也不是数据脚本，而是“**枚举 + match 分派 + 每元素一个自由函数**”：
  - `crate/src/species.rs:12-37` 定义 `#[wasm_bindgen] #[repr(u8)] pub enum Species`，共 19 个有效值：`Empty=0, Wall=1, Sand=2, Water=3, Gas=4, Cloner=5, Fire=6, Wood=7, Lava=8, Ice=9, Plant=11, Acid=12, Stone=13, Dust=14, Mite=15, Oil=16, Rocket=17, Fungus=18, Seed=19`。**显式指定判别值并留洞**（10、20 空缺，注释里保留 `Sink=10`、`X=21`、`Snow`），因为该 u8 直接作为渲染/存档的物种 id（见 §6、§9），必须与历史存档兼容；`lib.rs:390-395` 注释明确说明还有“hacked species values outside of the enum”需要默认分支保护旧 glitch 行为。
  - `Species::update`（`species.rs:39-67`）`match self` 分派到 `update_sand`…`update_mite` 共 17 个函数。
  - 每个规则函数只通过 `SandApi` 做两件事：`get(dx,dy)` 读邻域（强制 `|dx|,|dy| ≤ 2`，越界 panic `lib.rs:78-81`；世界外返回 `Species::Wall` 形成硬边界 `lib.rs:84-91`），`set(dx,dy,Cell)` 写（越界静默丢弃 `lib.rs:101-103`）。写入即打上 clock 戳。
- **每格状态机：`ra`/`rb` 两个通用字节**（不是每个物种独立 struct）：`Cell { species u8, ra u8, rb u8, clock u8 }`（`lib.rs:28-36`）。`ra` 多作“年龄/能量/色相/方向”；`rb` 多作“倒计时/燃烧计时/克隆物种 id/火箭方向/气体质量/种子能量”。典型用法：
  - 沙/尘/石/种子：向下落，否则用 `rand_dir()`（-1/0/1）试斜下，若下方是 `Water/Gas/Oil/Acid` 则交换（密度置换）。`update_sand` `species.rs:69-89`；`update_stone` `species.rs:130-165` 额外约定：若左上与右上都是 Stone 则直接 return（成拱稳定），否则比重力下落。
  - 水（`species.rs:167-282`）：下落/斜落/反向斜落；静止后在水平方向展开。用 `ra % 2` 作为“倾向方向”（`let left = cell.ra % 2 == 0; dx = if left {1} else {-1}`，`species.rs:193-194`），可一次滑两格（`scoot double`，置 `rb:6`），或滑一格（置 `rb:3`），滑不动时 `rb` 递减，`rb==0` 时允许“bump”把 `ra` 加/减 1。移动时会用 `rand_vec_8` 找邻水并把 `ra` 传播给“意见相反”的邻居（`species.rs:202-217,221-234`）——这套“opinion”机制让水面自发平整、有流动感。
  - 气体（`species.rs:370-413`）：`rb` 是分子数/寿命，`rb≥3` 时原地减到 1 并向随机方向发射 `rb-1` 的子团，实现扩散；会与 `rb<4` 的邻气合并。
  - 火（`species.rs:591-630`）：每 tick `ra` 减少 `2+rand_dir()`（1–3，`ra<5` 熄灭）；引燃邻格 `Gas/Dust`；遇 `Water` 熄灭；否则向随机空位扩散并写入 degraded 自身。同时 `set_fluid(Wind{dy:150, pressure:1, density:120})` 把燃烧产物写入 `burns`。
  - 熔岩（`species.rs:632-678`）：写 `burns{density:60}`；邻 `Gas/Dust` 点燃成火；邻 `Water` → 变 Stone 且水被消耗；自身慢速下落/横流。
  - 油（`species.rs:284-368`）：`rb=0` 遇火/熔岩或被 `rb∈(1,20)` 的油连锁点燃 → `rb=50`；`rb>1` 每 tick 递减并写 `burns{dy:10,density:180}`，`rb%4!=0` 时在空邻格生火（实现“冒黑烟”）；`rb==1` 消失；遇水熄灭。
  - 木（`species.rs:680-754`）：`rb=0` 遇火/熔岩 → `rb=90`；`rb>1` 递减，`rb%4==0` 且邻空则生火；邻水降温；`rb==1` 消失。植物/菌类有类似但更复杂的 rb 燃烧路径（`species.rs:802-928,1046-1172`）。
  - 植物（`species.rs:802-928`）：邻 `Wood` 时以 7/15 的 `ra` 漂移“长”到空位；`ra>50` 时向下（+y）在空位生长，条件 `(random*random*100 + ra) > 165`，否则 `ra-1`；`rand>80` 且邻水/菌时蔓延；`ra` 的漂移产生有机形态。
  - 种子（`species.rs:930-1044`）：`rb==0` 下落；落到 `Sand/Plant/Fungus` 上得到 `rb = 1..253` 的生长能量；`ra>60` 向上（-y）抽茎并把自己变 `Plant`；`40<ra≤60` 长花瓣；`ra≤40` 遇水繁殖新 Seed。
  - 菌（`species.rs:1046-1172`）：向任意非空非菌非火非冰邻居扩散；`i>9` 且三面为木时啃木并 `ra` 漂移；`ra>120` 时向空位生长（同样 `random*random*100+ra>165`）；`rb` 燃烧。
  - 冰（`species.rs:755-800`）：`fluid.pressure > 120` 且 `rand_int(1)==0`（恒真，见 §12）→ 化水；邻火/熔岩 → 水；邻水且 `rand_int(100)<7` → 把水冻成冰（冰蔓延）。
  - 酸（`species.rs:1174-1216`）：下落/横移；被堵时腐蚀下方/侧方/上方任意非 Wall 非 Acid 邻居，自身 `ra -= 60`，`ra<80` 变 Empty（每格只能腐蚀一次）。
  - 克隆机（`species.rs:428-471`）：`rb` 保存被克隆物种 id（`unsafe { mem::transmute(cell.rb as u8) }`），`rb==0` 时扫描 3×3 取第一个非 Empty/Cloner/Wall 物种并记下；之后每 tick 对 3×3 空位以 `rand_int(100)>90` 的概率吐出该物种。
  - 火箭（`species.rs:473-589`）：用 `ra` 分段的微型状态机：`rb` 存目标物种（100 为未定）→ `ra=0` 下落休眠 → 命中物体记物种并 `ra=1` → `ra=2` 选方向（8 邻域，撞到非空则反向）→ `ra>50` 以 `ra-100 = join_dy_dx(dx,dy)` 编码飞行方向，前方空/火/火箭时在自身与前方生成克隆物种，并按 1/5 概率左转、1/5 右转、3/5 直行（`adjacency_left/right` 查表 `utils.rs:3-28`），否则 fizzle（自毁）。效果是“烟花/弹道式撒材料”。
  - 尘（`species.rs:91-128`）：像沙一样下落，可浮在水上；若 `get_fluid().pressure > 120` 则变火并写 `burns{pressure:80,density:5}`（爆炸）。
  - 螨（`species.rs:1218-1294`）：行走小生物，`ra<20` 决定横向 dx，`rb>10` 时向上跳并递减（跳高），`rb>1` 时落下，否则原地；随机采样 3×3，遇火/熔岩/水/油死亡，`i>800` 时吃 Plant/Wood/Seed 并移动过去，吃 Dust；被三面 Mite 围住会死；在冰上滑行。
- 伪随机：`SandApi::rand_int(n)` 用 `SplitMix64`（`lib.rs:120-122`），`rand_dir()` 取 `rand_int(1000)%3-1`（-1/0/1），`rand_dir_2()` 取 ±1，`rand_vec()` 为 9 方向（`2000%9`，含 `(0,0)` 约占 1/9），`rand_vec_8()` 均匀 8 方向（`lib.rs:127-167`）。RNG 种子固定为 `0x734f6b89de5f83cc`（`lib.rs:322`），因此理论可复现；但 `Cell::new`（`lib.rs:42`）、`paint`（`lib.rs:276`）、植物/种子/菌（`species.rs:905,1024,1158`）直接调用 `js_sys::Math::random()`，**打破了跨平台确定性**。

## 4. 实体、AI 与任务系统

- 本项目没有传统实体系统：没有 ECS、句柄、ID 池、行为树、寻路、工作队列。所有“活物”都是网格单元或网格内的一个小状态机。
- 唯一接近“agent”的是 `Mite`（`species.rs:1218-1294`）与 `Seed` 的生长（`species.rs:930-1044`）、`Rocket` 的弹道（`species.rs:473-589`）：
  - Mite 用 `ra` 存朝向（0..2 → dx=-1/0/1），`rb` 存“跳跃剩余高度”，用 `(i%3)-1, (i%1000%3)-1` 采样 3×3 邻域做环境判定；被堵时以 `i<6` 的概率保持原方向、其余重掷方向（`species.rs:1266-1275`）。
  - Rocket 的方向编码复用 `utils::join_dy_dx/split_dy_dx`（3×3 坐标压成 0..8，`utils.rs:29-41`），转弯用八邻域环上的左/右邻查表（`adjacency_left/right`）。
- 没有实体与宏观系统的耦合；若迁移到 WorldBox-like，这一层需要完全重写，但“用一两个通用字节做每格状态机、用邻域查表实现转向/生长”的思路可直接借用[归纳]。

## 5. 宏观系统

- 不适用：本作没有国家/文明/经济/人口/政治等宏观系统。其“生态”只存在于微观层：水-冰-火-植物-种子-菌-螨的局部反应链（§3），以及“压力”驱动的相变（Stone/Ice 在 `fluid.pressure > 120` 时分别变 Sand/Water，`species.rs:136,762`）。“社区”层由外部平台承担：作品以 PNG 存储、按 `parent_id` 构成 Fork 树（`functions/src/index.ts:115-290`，`js/components/Post.js:27-61`），有投票（`/creations/:id/vote`）、举报、封禁、按标题全文检索（`sandspiel.postgres` 的 `tsv` 触发器）和热门标签（`/trending`，`index.ts:840-862`）。

## 6. 关键数据模型与数据结构

- **`Cell`（4 字节，SoA 的反面——紧凑 AoS）**：`lib.rs:18-36`
  ```rust
  #[wasm_bindgen] #[repr(C)]
  pub struct Cell { species: Species, ra: u8, rb: u8, clock: u8 }
  ```
  `Species` 是 `#[repr(u8)]`，所以 `Cell` 内存布局恰为 `[species, ra, rb, clock]` 四字节。JS 侧直接以 `new Uint8Array(memory.buffer, universe.cells(), width*height*4)` 当作 RGBA8 纹理：R=物种 id、G=`ra`、B=`rb`、A=`clock`（`js/fluid.js:490-494`、`js/render.js:19`、`js/components/ui.js:173-177`）。这是全项目最核心的设计：**模拟状态、渲染数据、存档格式三者是同一份字节**。
- **`Wind`（4 字节）**：`lib.rs:18-26`，`{dx: u8, dy: u8, pressure: u8, density: u8}`。`winds` 由 GPU 的 `velocityOut.glsl` 把风速 (vx,vy) 与压力 p 限幅到 [-250,250]、除以 500 再加 0.5 编码进 RGB，回读字节后 `blow_wind` 以 `wx = wind.dy as i32 - 126; wy = wind.dx as i32 - 126`（`lib.rs:399-400`）解码并与物种阈值比较；`pressure` 字节在规则里以 `>120` 判断（`species.rs:95,136,762`）。
- **`Universe`**：`lib.rs:59-69`：`width/height: i32`、`cells: Vec<Cell>`、`undo_stack: VecDeque<Vec<Cell>>`、`winds: Vec<Wind>`、`burns: Vec<Wind>`、`generation: u8`、`rng: SplitMix64`。
- **索引与布局**：`get_index(x,y) = (x * height + y)`（`lib.rs:338-340`），即 **x 为主序（列优先）**。上传到 WebGL 时每行 300 个 texel 恰好是同一 x 的 y 序列，因此 `sand.glsl:26-29` 用 `textCoord = ((uv*vec2(0.5,-0.5))+vec2(0.5)).yx` 交换 xy 并翻转 y；这也是上传 PNG 时“为了历史兼容做转置”（`ui.js:187-201`）以及加载时把画布旋转 -90° 并 `scale(-1,1)`（`ui.js:372-375`、`convertSVG.js:108-115`）的根源。
- **物种枚举直接作为接口**：wasm-bindgen 把 `Species` 导出为 JS 对象（`Species.Sand` 等），UI 用 `Object.keys(Species).filter(非数字键)` 自动生成 19 个元素按钮（`ui.js:545-551`）；`js/render.js:74-100` 的 `pallette()` 更巧妙：新建一个 `range×1` 的 `Universe`，对每个物种调用 `paint(id,0,1,id)` 后用真实渲染管线画到离屏画布并 `readPixels`，反推出每个元素在 UI 上的代表色——**调色板由渲染着色器单一来源生成**。
- 容器选型：全部用 `Vec` 平铺，无分块（chunk）、无稀疏结构、无脏标记；`get/set` 只接受相对 ±2 的偏移，说明规则被设计为局部且缓存友好（每个规则函数只触碰 3×3~5×5 范围）。

## 7. 架构范式与解耦机制

- 范式占比：Rust 内核是**基于枚举分派的 OOP 式多态替代**（`match Species` + 函数表）与**数据本地化的过程式 CA**；前端是 **React 组件 + 命令式 WebGL**；GPU 部分是标准的“多 pass 渲染管线”架构。没有 ECS/Actor/事件总线/插件钩子。
- 解耦手段主要有三：
  1. **内存契约解耦**：Rust 与 JS 不通过对象/回调交互，而是共享线性内存里的三个定长数组（`cells/winds/burns`），布局、语义、字节序就是接口（§6）。好处是零序列化、零拷贝、渲染即数据；代价是任何字段改动都会同时破坏渲染、存档、后端校验。
  2. **GPU/CPU 分工解耦**：GPU 只做连续的流体场（速度/密度/压力），CPU 做离散元胞；两者每帧只交换 4 字节/格的 `Wind`（`velocityOut.glsl:8-17` 回写，`gradientSubtract.glsl:20-39` 读 `burns` 加力并读 `cells` 做固体边界：`type==1||type==5`（Wall/Cloner）速度清零，其他非 Empty/Gas/Fire 速度乘 0.95）。`advection.glsl:13-18` 把 `uWind.w`（燃烧密度）注入烟雾，`clear.glsl:8-11` 把 `uWind.z`（压力）平方放大成压力源。这意味着“火/爆炸产生风与烟”是**物理耦合而非脚本耦合**。
  3. **规则与画布解耦**：`paint`、`loadSVG`、`load`（读作品）都只写 `cells` 内存；`tick` 不关心画笔来源。SVG 导入用一套“颜色→物种”量化表：透明度 <250→Empty，灰阶→Wall/Empty/Sand，彩色按色相 7 档 × 明度 4 档查表（`js/convertSVG.js:63-76`）。
- 无“系统爆炸”问题：只有约 17 个规则函数，每个 20–120 行，直接 `match`；扩展新元素需同时改枚举（占用新 id）、`update()` 分派、`blow_wind` 阈值表、`sand.glsl` 的颜色分支、`rgbaToSpecies` 的映射（以及可能的 `gradientSubtract.glsl` 固体判断）——**扩展点分散在 5 处**，是典型的小项目取舍。

## 8. 性能优化、并发与 GPU

- **单线程**：Rust 侧完全单线程，无 rayon/SIMD/分块/并行；`tick` 每帧做两次全网格遍历（300×300=90,000 格 ×2），每格规则平均数次 `get/set`（含 `rand_int`），复杂度 O(W·H)；`blow_wind` 对 `Empty` 与 `Wall` 直接返回，规则阶段 `Empty`/`Wall` 在 `Species::update` 中为空分支，因此纯空气格的代价极低（`lib.rs:353-358`、`species.rs:42-43`）。[推断] 60fps 的 CPU 预算主要花在活动格子上；作者用 `js/benchmark.js` 在 `/bench` 路由测 50 轮 × 20 次 `tick/update/render` 并分别报告 cpu/fluid 毫秒数（`js/benchmark.js:32-104`），但仓库未记录实测数字；`js/fps.js:47-71` 只在平均帧率低于 50/40/30/20 时向 GA 打点，说明作者把 60fps 当目标、50fps 以下视为异常。
- **零拷贝与内存视图刷新**：WASM 线性内存可能增长导致旧 `ArrayBuffer` 失效，代码因此每次 `update()` 都重新 `new Uint8Array(memory.buffer, universe.winds(), ...)`（`fluid.js:545-554`），regl 的 `data` uniform 每帧也重新取指针并建视图（`render.js:26-34`）。
- **GPU 流体**（`js/fluid.js`，改编自 WebGL-Fluid-Simulation）：默认 `TEXTURE_DOWNSAMPLE:0`、`DENSITY_DISSIPATION:0.98`、`VELOCITY_DISSIPATION:0.99`、`PRESSURE_DISSIPATION:0.8`、`PRESSURE_ITERATIONS:25`、`CURL:15`（`fluid.js:50-58`），半浮点 FBO、WebGL2 优先、无 WebGL2 时退到 WebGL1+手动双线性（`advectionManualFilter.glsl`）。每帧 pass 顺序：速度自平流 → 上传 `burns`/`cells` 纹理（`fluid.js:595-619`）→ 密度平流（含燃烧源）→ 指针 splat（仅“Wind”模式，`selectedElement<0` 时，`fluid.js:653-659`）→ curl → vorticity confinement → divergence → clear（压力耗散+压力源）→ 25 次 Jacobi 压力迭代（`fluid.js:777-781`）→ `velocityOut` 编码 → 回读 → gradient subtract（加风力、固体边界）→ 显示到 `fluid-canvas`。
- **异步回读**：WebGL2 非 iOS 时用 PBO + `fenceSync`/`clientWaitSync`：上一帧发出 `readPixels(...,0)` 到 PBO 并 fence，下一帧 `ALREADY_SIGNALED/CONDITION_SATISFIED` 时 `getBufferSubData` 取回（`fluid.js:455-463,801-814`），把 GPU→CPU 的停顿摊到两帧；WebGL1/iOS 同步 `readPixels` 直写 `winds` 视图。无论如何都有约 1 帧延迟：本帧 `tick` 读的是上一帧 `fluid.update` 回写的风场[归纳]。
- **渲染优化**：沙层是一个全屏三角形 + 单张 `cells` 纹理，在片元着色器里按物种分支算 HSV（`sand.glsl:36-133`），并用 simplex 噪声给水/火/熔岩/油/尘加动画与静态抖动；`pallette()` 复用同一渲染器离屏取色。没有为每个元素建 mesh，没有批处理问题。`render.js` 使用 regl 管理 WebGL 状态。
- **内存/CPU 的已知浪费**：撤销每次 `cells.clone()` 全量快照（360KB；50 步约 18MB 上限）；`upload()` 在 JS 里逐格转置拷贝（`ui.js:189-201`）；`paint()` 每次重新 `getBoundingClientRect()`（`paint.js:134`）；`load()` 逐字节复制 `width*height*4`（`ui.js:394-396`）。无脏矩形/增量更新/分块 LOD。

## 9. 存档、序列化、数据驱动与 Mod

- **“存档格式 = 内存布局”**：保存时（`ui.js:171-212`）把 `cells` 的 `width*height*4` 字节按 `cell_index=(y+x*height)*4 → img_index=(x+y*width)*4` 转置写入 `ImageData`（A 通道置 255 或保留），导出为 `.data.png`；另用 `snapshot()` 渲染一张 150×150 的效果图 PNG（`render.js:64-72`）。两者都 POST 到 `/api/creations`（`ui.js:264-272`）。
- 后端（`functions/src/index.ts:115-290`）：校验登录 Firebase ID token；`id = md5(cells)`、`publicId = id.slice(0,20)`（`index.ts:138-139`）实现**内容寻址去重**（重复返回 202）；两文件上传到 GCS `creations/{id}.data.png` 与 `.png`（`index.ts:224-263`）；写入 Postgres `creations(id, data_id, user_id, parent_id, title, score, ip, timestamp)`（schema 见 `sandspiel.postgres:1-15`），`parent_id` 即 Fork 来源；有邮箱验证、封禁、每 IP 40 条/每用户并发 5 条限流（`index.ts:206-213`）、标题词过滤、可选 `validate-upload` 模块（缺省放行，`index.ts:21-27`）。
- 加载（`ui.js:326-409`）：`GET api/creations/:id` → 取 Storage 下载 URL → 载入 `.data.png` → 在 canvas 上旋转 -90°、水平翻转后 `getImageData` → **逐字节直接写回 `universe.cells()` 内存**（`ui.js:394-396`），因此不仅恢复物种，还恢复 `ra/rb/clock` 原值 → `flush_undos/push_undo` → 暂停。`hash` 变化即触发加载（`ui.js:128-133`）。
- **没有版本号/迁移**：格式兼容性完全依赖 `Cell` 4 字节布局与 `Species` 判别值的永久稳定（这也是枚举留洞与 `gradientSubtract.glsl:28-31` 里 `type==1||type==5` 写死数字的原因）。没有回放、快照序列、确定性重放（RNG 被 `Math::random` 污染，见 §3）。
- 数据驱动/Mod：无。无 JSON/Lua 规则、无 Mod 加载、无脚本钩子；README 说“希望支持通过可编程 CA API 上传自定义元素”，但代码中没有对应实现。唯一的“配置”是 `fluid.js:195-224` 的 `dat.GUI` 调参面板（纹理降采样、耗散、迭代数、涡度、splat 半径）与 `ui.js:60` 的笔刷尺寸表 `[1,3,7,19,39]`。

## 10. 表现层与交互/网络

- 双画布叠加：`#sand-canvas` 由 regl 画元胞（`js/render.js:10-61`），`#fluid-canvas` 由 fluid.js 画烟雾（`display.glsl` 把密度映射为反相暗色叠加）。画布逻辑尺寸 300×300，显示尺寸由 `js/layout.js` 按横竖屏与 UI/广告位计算，`devicePixelRatio` 影响渲染 `dpi`（`render.js:40`）与像素步长。
- 渲染与模拟解耦仅靠共享内存；`render.js` 每帧从 `universe.cells()` 刷新视图并 `dataTexture({width,height,data:cells})` 重新上传（`render.js:26-34`），没有增量纹理更新。
- 交互：`paint.js` 在 `mousedown` 压撤销栈并启动 100ms 定时重复绘制（`paint.js:34-42`）；`mousemove` 时 `smoothPaint` 在上一位置与当前位置之间按 `step=max(size/5,1)` 插值补点（上限 1000 点，`paint.js:92-119`），支持触屏多指同时画（`handleTouches`）。坐标换算用 `canvas.width/ceil(devicePixelRatio)/boundingRect.width` 缩放，并夹到 `width-1/height-1`。选择“Wind”按钮（`selectedElement=-1`）后画家不落笔，鼠标移动改为给流体加 splat（`fluid.js:653-659,936-944`）；splat 半径随笔刷尺寸缩放（`fluid.js:889-892`）。
- 其他交互：Ctrl/Cmd+Z 撤销并清空流体（`index.js:128-133`）；粘贴含 `<svg` 的剪贴板文本可把 SVG 量化为元素铺进世界（`index.js:135-141`、`ui.js:296-324`）；UI 文本（`ui.js:545-551`）自动列出所有元素；`ui.js:464-600` 的 React 组件提供暂停/上传/浏览/重置/信息/尺寸/撤销/Wind/元素按钮，以及加载作品时的点赞和标题。
- 网络：无多人同步/预测回滚。异步社区功能（上传、点赞、举报、浏览）全部走百毫秒级 HTTP 请求；`api.js:11-18` 硬编码 Firebase Web 配置（此类配置本就是公开的）；`functions/.env` 含 `PG_CONNECTION_NAME/PG_USER/PG_NAME` 三个数据库变量名（值不在报告中复述），仓库根目录还提交了 `sandspiel.postgres` DDL 与 `.firebaserc`。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

**Must**
1. **4 字节单元格 + 双寄存器设计**（`crate/src/lib.rs:28-36`、`species.rs`）：`species: u8 + ra: u8 + rb: u8 + clock: u8`，把渲染/存档/模拟统一成一份字节，极大降低 GPU 上传和存档成本。落地：同构 struct + 定长 `Vec`，渲染用 RGBA8 纹理、存档用 PNG 或 raw 字节；预留枚举值空洞。代价：字段语义靠约定，需要文档和胶水校验。
2. **“写入打戳”防重入 + 奇偶行/列交替扫描**（`lib.rs:104-107,203-207,433-439`）：无需双缓冲即可保证同 tick 内不重复处理被移动单元，扫描方向交替消除偏置。落地：每格带 `clock: u8`，写入时置 `gen+1`，更新入口 `if clock.wrapping_sub(gen)==1 { skip }`；`gen` 每 pass 自增。代价：顺序敏感、难并行（如需多线程应改双缓冲+分块）。
3. **相对偏移 ±2 的 SandApi 访问器**（`lib.rs:77-108`）：`get(dx,dy)` 越界返回 Wall、`set` 静默丢弃，规则只写局部读写，天然缓存友好且不会越界。落地：Rust/C++/C# 均可照搬；迁移到托管语言时用内联 span 减少分配。
4. **CPU 元胞 + GPU 流体，通过 4 字节 Wind 场双向耦合**（`lib.rs:109-118`、`js/fluid.js:595-619,783-814`、`velocityOut.glsl`、`gradientSubtract.glsl`）：GPU 只解连续风/压/烟，CPU 只解离散元素，每格每帧只交换 4 字节；`gradientSubtract.glsl:28-33` 用物种 id 给固体格零速度，`advection.glsl:13-18` 用 `Wind.w` 注烟。落地：开始可用 CPU 简化风场，保留同样的 `Wind{dx,dy,pressure,density}` 接口以后换 GPU。代价：需处理 GPU→CPU 回读延迟（PBO+fence 或接受 1 帧延迟）与格式兼容。
5. **元素即枚举分派 + `ra/rb` 微型状态机**（`species.rs:39-67`、水/种子/火箭/螨示例）：一个物种一个函数、用两字节存“能量/倒计时/方向/目标物种”，就能表达水波、燃烧、生长、克隆、火箭等复杂行为，总代码不到 1300 行。落地：先照此实现 10–15 种元素，再抽象成表驱动；为每个元素写 1 屏单元测试（当前项目缺测试，是改进点）。

**Should**
6. **内容寻址的分享/Fork**（`functions/src/index.ts:138-139`、`ui.js:171-212,326-409`）：`md5(cells)` 作 id 天然去重，`parent_id` 构成 Fork 树，PNG 无损保存全部寄存器。落地：自研可沿用“原始字节→PNG/zip→对象存储 + 内容哈希 + parent 字段”，并**加上格式版本号与迁移函数**（本项目缺失）。
7. **笔画级全量快照撤销**（`lib.rs:286-301`）：实现最简单、行为可靠，但内存是 `50 × W×H×4`；自研若网格更大应改为分块快照或逆操作日志。落地前评估网格尺寸（300² 可照搬；1000² 需改造）。
8. **GPU 状态回读的异步模式**（`fluid.js:455-463,801-814`）：PBO + `fenceSync` 双缓冲回读，避免每帧 `readPixels` 同步阻塞；移动端/WebGL1 退回同步路径。迁移价值高，可直接抄结构。
9. **注册表驱动的渲染/调色板**（`render.js:74-100`、`sand.glsl:36-133`）：用真实着色器离屏渲染生成 UI 色板、每个物种 id 对应一个颜色分支，保证“看到的就是画出来的”。若自研元素多，应把这部分数据化为 `element_id → 着色参数` 查找表。

**Nice**
10. **SVG/图片量化为元素**（`convertSVG.js:3-100`）：色相×明度查表把外部图形转成世界，作为“导入地图/画作”的轻量方案。
11. **交替主轴（x-major）布局 + 着色器 swizzle**（`lib.rs:338-340`、`sand.glsl:26-29`）：若采用 x 主序存储，GPU 纹理坐标只需 `.yx` 交换即可，相当于免费转置。
12. **benchmark 页面拆分 cpu/fluid 耗时**（`js/benchmark.js:32-104`）：把模拟与渲染分别计时，便于定位瓶颈；自研应把它纳入 CI/性能回归。

## 12. 避坑、失败教训与未竟之处

- **`unsafe mem::transmute` 读物种 id**（`species.rs:429,492`）：`Cloner` 的 `rb`、`Rocket` 的 `rb` 被直接 `transmute(u8 → Species)`；若 `rb` 越界（例如存档被篡改、或 `new()` 未初始化 `rb` 之外的值）即未定义行为。自研应改为带校验的 `Species::from_u8 -> Option`。另注意 `Cloner` 在 `rb==0` 时 `clone_species` 由 `transmute(0)` 得到 `Empty`，依赖 0 是合法判别值。
- **运算符优先级 bug**：`if rb == 0 && nbr_species == Species::Fire || nbr_species == Species::Lava`（`species.rs:290-292,686,809,1052`）等价于 `(rb==0 && Fire) || Lava`，导致熔岩**无视 `rb`** 总能重新点燃/重置燃烧计时；若意图是“未燃烧且遇火/熔岩”，应给后两项加括号。油与木的行为因此与字面注释略有出入。
- **`api.rand_int(1) == 0` 恒真**（`species.rs:136,762`）：Stone/Ice 在高压下的相变被写成“随机”，实际每 tick 必触发（只要 pressure>120）。自研需审阅概率参数。
- **`get_fluid` 读 `winds`、`set_fluid` 写 `burns`**（`lib.rs:109-118`）：规则里的 `pressure>120` 判断读的是上一帧 GPU 回写，爆炸/燃烧源项要延迟一帧才生效；同时 `tick` 内 `burns[idx]` 在规则执行前被清零（`lib.rs:213-218`），同 tick 内先写的源项不会被后写覆盖？——实际是每个格只清自己的槽位，其余格后续写入不受影响，但若某格在轮到它之前被邻居写入了 `burns`，轮到它时会被清零（`lib.rs:213-218` 位于 `update_cell` 之前），也就是说**邻居在 tick 中“提前”写入的燃烧源会被自己的清零吃掉**，结果依赖扫描顺序[推断，基于 `lib.rs:209-226` 的源码顺序]。这是需要警惕的“共享缓冲区 + 就地清零”陷阱。
- **渲染/物理字节格式不一致（待运行验证）**：`burns`/`cells` FBO 以 `ext.formatRG`（WebGL2 下为 `RG16F`+`RG`）创建（`fluid.js:354-371`），但上传时用 `gl.RGBA` 内格式与 `UNSIGNED_BYTE` 类型（`fluid.js:595-619`）。按 WebGL2 规范 internalformat 与 format 不匹配会报 `INVALID_OPERATION`[推断]；若线上仍可用，可能是该版本仅在部分环境触发或存在未读到的兜底逻辑，迁移时应直接用 RGBA8/匹配格式。
- **坐标/轴向 hack 与注释自认**：`gradientSubtract.glsl:26` “velocity.yx += wind * -25.; // hack, probably wrong for X”，`blow_wind` 里 `wx` 取 `wind.dy`、`wy` 取 `wind.dx`（`lib.rs:399-400`），回读编码 `velocityOut.glsl:8-17` 对 x/y 的约定与网格 y 向下并不严格统一，`126` 而非 `127/128` 的偏移也是魔法数。自研应在第一版就把坐标约定（x 向右、y 向下、风速单位）写清楚并做可视化调试。
- **扫描顺序导致的“提前清 burns”**（见上）以及 `undo` 不保存 `winds/burns/generation/rng`（`lib.rs:291-297`）：撤销后世界并非精确回滚（流体状态和后续随机序列已变），无法实现确定性回放。
- **非确定性来源**：`Cell::new`、`paint`、植物/种子/菌直接调用 `js_sys::Math::random()`（`lib.rs:42,276`、`species.rs:905,1024,1158`），而其余规则用固定种子 `SplitMix64`。结果：同一存档加载后（加载路径不重设 RNG、且 `clock` 原样恢复）演化不可复现。自研应统一 RNG 并随存档保存种子与状态。
- **过期/死代码**：`js/benchmark.js:17` 引用不存在的 `Species.Air`（枚举中无此值，仅 `Empty`），会把 `undefined` 传入 `paint`（`js/benchmark.js` 的 `/bench` 页面可能失效）[推断]；`js/boot.js:62-65` 的 `drawBowl()` 引用未定义变量 `h/d`；`js/fluid.js:758` 留有 `//TODO`；`utils.rs:1` 的 `cfg_if` 与 `fluid.js` 大量注释掉的旧代码；`crate/tests/web.rs` 只有 `1+1=2`。`README.md:23` 提到“可编程 CA API”尚未实现。
- **两处许可证声明不一致**（`LICENSE` MIT vs `package.json` `MIT OR Apache-2.0`），二次分发时应以 `LICENSE` 与源码为准并注明 fluid 代码的 MIT 来源（`js/fluid.js:1-21`）。
- **不要照抄的部分**：`unsafe transmute`、固定 `js_sys::Math::random()`、每格全量 clone 的撤销（大网格）、把 UI 颜色硬编码在 200 行着色器分支里、后端与前端之间无版本号的裸 PNG 存档格式、无测试的“只靠手动玩”的验证方式。

## 13. 关键源码导读路径

1. `crate/src/lib.rs:18-69` — `Wind`/`Cell`/`EMPTY_CELL`/`Universe` 的内存布局与字段。
2. `crate/src/lib.rs:71-168` — `SandApi`：`get/set` 范围校验、越界返回 Wall、写戳、`get_fluid/set_fluid`、随机数辅助。
3. `crate/src/lib.rs:180-231` — `Universe::tick`：风送 pass → 奇偶翻转扫描的规则 pass，`generation` 每 pass 自增。
4. `crate/src/lib.rs:252-284` — `paint`：圆形笔刷、仅覆盖 Empty（或擦除）、`ra` 的配色扰动公式。
5. `crate/src/lib.rs:286-333` — 撤销栈（全量 clone、上限 50）与 `new` 的固定 RNG 种子。
6. `crate/src/lib.rs:352-439` — `blow_wind` 物种阈值表与移动逻辑；`update_cell` 的 clock 跳过判断。
7. `crate/src/species.rs:12-67` — `Species` 判别值（含留洞）与 `update` 分派。
8. `crate/src/species.rs:167-282` — `update_water`：ra 极性、scoot double、opinion 传播（本项目最有“涌现感”的规则）。
9. `crate/src/species.rs:473-589` — `update_rocket`：用 `ra` 分段的状态机 + 八邻域转向查表。
10. `crate/src/species.rs:930-1044` — `update_seed`：落种→生长能量→抽茎/开花→遇水繁殖。
11. `crate/src/species.rs:1218-1294` — `update_mite`：网格内行走生物的最小 AI。
12. `crate/src/utils.rs:3-41` — `adjacency_left/right` 环邻域查表与 `join_dy_dx/split_dy_dx` 方向编码。
13. `js/index.js:74-133` — 300×300 世界、`renderLoop` 的 tick→fluid→draw 顺序、Ctrl+Z 撤销。
14. `js/fluid.js:300-494` — FBO 初始化（velocity/density/pressure/burns/cells/velocityOut）与 WASM 内存三视图。
15. `js/fluid.js:544-868` — 每帧流体管线全流程；重点 `595-619`（上传 cells/burns）、`777-814`（压力迭代+回读）、`816-851`（加风力与固体边界）。
16. `js/glsl/velocityOut.glsl:6-17`、`js/glsl/gradientSubtract.glsl:17-40`、`js/glsl/advection.glsl:10-19`、`js/glsl/clear.glsl:7-11` — CPU↔GPU 的 4 个耦合点。
17. `js/render.js:10-100` — regl 渲染 cells 纹理、`snapshot` 与 `pallette` 离屏取色。
18. `js/components/ui.js:171-212,326-409` — 存档为 PNG（转置）与按 PNG 字节原样回填 `cells` 内存。
19. `js/convertSVG.js:3-100` — 像素颜色→物种的量化表。
20. `functions/src/index.ts:115-290` — 上传校验、md5 内容寻址、GCS 双 PNG、Postgres 写入与限流。

## 14. 局限与未验证项

- 仓库是浅克隆（1 个 commit），无法查看历史演化、`plan.md` 的落地过程，也无法确认 `gradientSubtract`/`cell` 纹理格式不一致是否曾在历史版本修过或线上实际表现如何。
- 未运行任何构建/浏览器测试（按纪律不执行仓库脚本），因此以下仅为静态阅读结论：§8 的性能数字缺实测（`benchmark.js` 只定义流程不存结果）；§12 的 RGBA/RG 格式不匹配、`burns` 清零顺序导致的“吞源项”、`Species.Air` 越界行为均标为 [推断]，需要运行验证。
- 未逐行精读的子系统：`js/components/admin.js`（298 行，管理/审核 UI）、`js/components/browse.js`（330 行，列表与搜索）、`js/components/signin*.js`/`menu.js`/`hypertext.js`、`functions/migration.ts`、`functions/src/admin.ts`（仅读 14 行全文）、`.firebaserc`/`firebase.json`/`firestore.rules`；这些与模拟内核无关，对 WorldBox-like 迁移价值低。
- `js/fluid.js` 明确标注改编自 Pavel Dobryakov 的 WebGL-Fluid-Simulation，GPU 求解器本身不是本项目原创；本报告只把它作为“如何与 CA 耦合”的素材，没有评估其原始算法正确性。
- README 关于“在线可玩/社区化/可编程元素”等属于宣传或愿景，正文结论均以源码为准；作者博客《Making Sandspiel》未联网核对。
