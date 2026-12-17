# 21-sandspiel 精华提炼卡（ESSENCE）

> 每条：**机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点**。锚点相对 `repos/21-sandspiel`；推断已标注。

### 精华 1：4 字节 `Cell` 同时是模拟状态、GPU 纹理、存档字节

- **机制**：`#[wasm_bindgen] #[repr(C)] pub struct Cell { species: Species(#[repr(u8)]), ra: u8, rb: u8, clock: u8 }`（`crate/src/lib.rs:18-36`）；JS 用 `new Uint8Array(memory.buffer, universe.cells(), W*H*4)` 直接把它当 RGBA8 纹理（`js/fluid.js:490-494`、`js/render.js:19`）与 PNG 存档（`js/components/ui.js:173-205`）；R=物种、G=`ra`、B=`rb`、A=`clock`。
- **为什么有效**：零序列化、零拷贝、CPU/GPU/存档三种用途共享一份布局；4 字节对齐天然匹配 RGBA8；AoS 在“每格恰好一像素”时没有 SoA 的收益损失。
- **可迁移模式**：`struct Cell { species:u8, a:u8, b:u8, flags:u8 }` + `#[repr(C)]`/packed；导出 `cells_ptr()`；渲染端用 `texImage2D(RGBA, UNSIGNED_BYTE)`；存档端 `raw bytes → PNG/zip`。
- **边界与代价**：字段语义靠约定（`ra/rb` 在不同物种含义不同）；4 字节不够时扩展到 8 字节会同时改纹理格式、着色器、存档与后端校验；无类型安全，`transmute` 易越界（`species.rs:429,492`）。
- **落点**：作为自研 WorldBox-like 的底层网格格式；在 4 字节外再建 `ElementDef` 物性表（id→密度/可燃/颜色/默认寄存器），把“寄存器语义”文档化；存档加版本头。

### 精华 2：`clock` 写戳 + 单缓冲就地更新，免双缓冲

- **机制**：`SandApi::set` 写入时置 `clock = generation + 1`（`lib.rs:104-107`）；`update_cell` 与 `blow_wind` 入口 `if cell.clock - generation == 1 { return; }`（`lib.rs:352-355,433-439`）；`generation: u8` 每 pass 自增（每 tick +2，`lib.rs:201,230`）。
- **为什么有效**：单份 `cells` 即可保证“本 pass 已被别格写入/移动的格不再重复处理”；规则可以 `set` 邻居而不必担心邻居在同一 tick 再动一次；省掉一份整网格镜像与交换成本，也避免了双缓冲下“读旧写新”导致跨格交互的典型 bug。
- **可迁移模式**：
  ```
  fn set(x,y,c){ cells[idx]=c; cells[idx].clock = gen.wrapping_add(1) }
  fn visit(x,y){ let c=cells[idx]; if c.clock.wrapping_sub(gen)==1 { return } rules[c.species](c, api) }
  ```
- **边界与代价**：结果依赖扫描顺序，不能并行；`u8` 回绕导致未写入格约每 128 tick（256 pass）出现一次 `clock-gen==1` 的误跳过窗口（§2.3，[推断]）；`paint` 的 `clock=generation` 与 `set` 的 `+1` 不一致（`lib.rs:279`）。
- **落点**：原型阶段照抄；自研若要分块多线程或回放，改为双缓冲/分块 frontier，并保留 `clock` 作调试；用 `u32` 取代 `u8` 消除回绕。

### 精华 3：两遍 tick（风送 → 规则）与奇偶交替扫描

- **机制**：`Universe::tick` 先全网格 `blow_wind`（读 `winds`、移动被风吹动的格），再全网格规则；规则 pass 的 x 扫描方向为 `if generation%2==0 { width-1-x } else { x }`（`lib.rs:202-207`）。
- **为什么有效**：把“外力搬运”和“物种自反应”分成两个阶段，避免风与规则在同一遍里互相踩踏；交替扫描方向抵消“下落/斜滑总是偏向一侧”的顺序偏置，使沙堆、水面更对称。
- **可迁移模式**：`tick(){ wind_pass(); gen+=1; rule_pass(reverse = gen%2==0); gen+=1 }`；主序扫描（x 外层）与数组布局 `x*H+y` 一致。
- **边界与代价**：两遍全网格 O(W·H)；风送会移动格，若被吹到“尚未扫描”的格会被 clock 跳过风送（但规则 pass 会处理）；“先风后规则”的次序不可随意交换（例如先规则后风会让同一格一帧动两次）。
- **落点**：低成本获得对称性与清晰阶段划分；自研可在两遍之间插入“宏观事件/受力/温度扩散”等额外 pass，但要注意 `gen` 的奇偶与写戳。

### 精华 4：相对偏移 ±2 的 `SandApi` 与“越界即墙”

- **机制**：`get(dx,dy)` 对 `|dx|>2 || |dy|>2` 直接 panic，世界外返回 `Species::Wall`（clock=generation）；`set` 越界静默丢弃（`lib.rs:78-108`）。
- **为什么有效**：规则只可能触碰局部邻域，天然缓存友好、不可能越界写；世界边界无需额外分支即成为硬墙；`get` 返回值而非指针，规则代码简单。
- **可迁移模式**：`api.get(dx,dy) -> Cell`、`api.set(dx,dy,Cell)`；边界哨兵 `Wall`；越界写 no-op；断言邻域上限防误用。
- **边界与代价**：全局效果（爆炸半径 >2、龙卷风、选区编辑）需另开 API；每次 `get` 复制 4 字节（可接受）；panic 在生产 wasm 中会 trap，需确保规则不越界。
- **落点**：自研网格规则的标准接口；对范围攻击/天气加“批处理 API”（`fill_circle`、`add_pressure`）而不破坏局部访问器。

### 精华 5：`ra`/`rb` 双寄存器让 19 种元素各有微型状态机

- **机制**：见 `species.rs` 各 `update_*`：`ra` = 色相/寿命/能量/朝向/极性（水 `ra%2`、火/酸 `ra`、种子/植物/菌 `ra`、螨 `ra`、火箭 `ra` 阶段+方向）；`rb` = 倒计时/质量/目标/跳跃高度/滑移惯性（木/油/植物/菌 `rb`、气体 `rb` 分子数、克隆/火箭 `rb` 物种 id、螨 `rb` 跳高、水 `rb` 3/6）。
- **为什么有效**：不用为每个元素定义 struct；同一套局部读写 API 可以表达“燃烧计时、生长能量、走向、火箭弹道”等完全不同状态；`ra` 同时当色相，使状态与外观天然联动、无需额外颜色字段。
- **可迁移模式**：为每个元素列一张“寄存器表”（字段、初值、递减/自增规则、触发阈值、对应视觉）；把魔法数提取为常量/枚举。
- **边界与代价**：可读性差（`rb` 在不同物种含义完全不同，需读函数才能懂）；`ra` 同时承担色相与逻辑导致 `paint` 的随机配色影响行为（如水随机重掷 `ra` 改变极性，`species.rs:176-179`）；8 位宽度不够时需扩字段。
- **落点**：首版照搬“两字节状态寄存器 + 注释表”；元素 >20 或需要 Mod 时改成 `Cell { species:u16, state_a:u16, state_b:u16, clock:u16 }` 或侧表；把寄存器语义写进 `ElementDef`。

### 精华 6：CPU 元胞 ↔ GPU 流体，经每格 4 字节 `Wind` 双向耦合

- **机制**：CPU→GPU 写 `burns[idx] = Wind{dx,dy,pressure,density}`（`lib.rs:114-118`），`fluid.js:595-619` 上传为纹理；GPU 着色器消费：`advection.glsl:13-18` 用 `.w` 注烟（`>0.99` 归零）、`clear.glsl:8-11` 用 `.z*512` 平方做压力源、`gradientSubtract.glsl:24-26` 用 `.xy * -25` 加速风力；GPU→CPU 由 `velocityOut.glsl:8-15` 把 (vx,vy,p) 打包 RGBA8，`readPixels` 回写 `winds`（`fluid.js:801-814`），`blow_wind` 用 `wind.dy-126`/`wind.dx-126` 与物种阈值比（`lib.rs:399-430`）。
- **为什么有效**：把“离散规则”与“连续场”分给 CPU/GPU 各自擅长的部分；接口仅 4 字节/格，耦合成本极低；火→烟/压/上升风、爆炸→压力、风→吹动轻元素全部自动涌现，无需为每个反应写 VFX。
- **可迁移模式**：`Wind` 语义表 + 打包函数 `pack(vx,vy,p) = clamp(±250)/500+0.5`；CPU 规则只调用 `get_fluid/set_fluid`；GPU 每个着色器只读一种语义。
- **边界与代价**：1–2 帧延迟（GPU 回读 + 上传）；坐标/分量轴约定隐藏在 4 处（`-126`、`.yx`、`.yx += wind*-25`、`sand.glsl` 的 `.yx`），注释自认 X 轴 hack；`get_fluid` 读 `winds` 但 `set_fluid` 写 `burns`，名字误导；`winds.density` 恒 0。
- **落点**：自研若要风/烟/压，保留同一 `Wind` 接口先用 CPU 简化风场实现，后续无缝替换为 GPU 求解；必须写“单位与坐标约定”文档 + 风场单测。

### 精华 7：稳定流体求解器的工程参数与半浮点 FBO 回退链

- **机制**：`fluid.js:50-58` 默认 `TEXTURE_DOWNSAMPLE:0, DENSITY_DISSIPATION:0.98, VELOCITY_DISSIPATION:0.99, PRESSURE_DISSIPATION:0.8, PRESSURE_ITERATIONS:25, CURL:15, SPLAT_RADIUS:0.005`；`getWebGLContext` 优先 WebGL2（`RGBA16F/RG16F/R16F` + `EXT_color_buffer_float` + `OES_texture_float_linear`），逐级回退 `R16F→RG16F→RGBA16F`（`fluid.js:81-193`）；WebGL1 用 `OES_texture_half_float` 与手动双线性 `advectionManualFilter.glsl`。
- **为什么有效**：半浮点 FBO 提供足够动态范围与线性过滤；格式回退覆盖不同 GPU/WebGL 版本；压力迭代 25 次兼顾稳定与开销；`TEXTURE_DOWNSAMPLE` 可让玩家降分辨率保帧率。
- **可迁移模式**：能力探测函数 + `createFBO/createDoubleFBO` 封装（`383-436`）；逐 pass 表格化（见 `APPENDIX.md` §C/§E）。
- **边界与代价**：没有显式粘度/扩散项（只有速度耗散 0.99）；压力 25 次 Jacobi 在高密度烟下可能不够；纹理每帧全量 `texImage2D` 上传；`burns/cells` 用 RG16F 创建却按 RGBA8 上传，存在 WebGL2 格式不匹配风险（§12-6）。
- **落点**：自研做烟雾/风场可直接移植该管线；把两处 RG/RGBA 统一为 RGBA8（burns/cells）或改 RGBA16F；把配置参数放进设置面板。

### 精华 8：PBO + `fenceSync` 的异步 GPU→CPU 回读

- **机制**：WebGL2 非 iOS 时预先分配 `PIXEL_PACK_BUFFER`（`width*height*4` 字节，`fluid.js:455-463`）；每帧 `readPixels(...,0)` 到 PBO + `fenceSync(SYNC_GPU_COMMANDS_COMPLETE)`；下一帧 `clientWaitSync(sync,0,0)` 若 `ALREADY_SIGNALED/CONDITION_SATISFIED` 则 `getBufferSubData(PBO,0,winds)` 并重新发起 `readPixels+fence`（`fluid.js:801-814`）；WebGL1/iOS 同步 `readPixels(...,winds)`。
- **为什么有效**：把 GPU 完成等待摊到多帧，避免 `readPixels` 同步阻塞造成流水线气泡；代价是固定 1 帧延迟（对风场可接受）。
- **可迁移模式**：双缓冲 PBO + fence；把“最新可用结果”与“在途请求”分开；Capability 分支降级。
- **边界与代价**：未就绪时直接跳过（`winds` 保持旧值）；需处理 `reset()`、上下文丢失、内存增长后视图重建（`fluid.js:545-554`）；iOS 走同步路径（`isIOS` 检测 `fluid.js:31-46`）。
- **落点**：WorldBox-like 若要把 GPU 场（风/温度/光照）回灌给 CPU 代理（生物寻路、天气事件），用同一模式；为 WebGL1 保留同步降级即可。

### 精华 9：PNG 即存档 + 转置/旋转不变式

- **机制**：保存时 `cell_index=(y+x*height)*4` → `img_index=(x+y*width)*4` 转置成屏幕坐标 PNG（A 恒 255 丢弃 clock）（`ui.js:187-205`）；加载时画布 `translate(w/2,h/2); rotate(-90°); scale(-1,1); translate(-w/2,-h/2)`（`ui.js:372-375`）还原后逐字节写回 `cells`（`ui.js:394-396`）；SVG 导入使用同一变换（`convertSVG.js:108-115`）。
- **为什么有效**：PNG 浏览器原生支持、体积小（大面积同色压缩好）、可直接当缩略图；不用写序列化/解析；加载后 `ra/rb` 原样恢复，世界状态（除 fluid/rng/clock）完整。
- **可迁移模式**：`raw_cells → ImageData(转置) → PNG`；`PNG → canvas 变换 → getImageData → raw_cells`；存档外包一层 `FORMAT_VERSION + world_size + seed`。
- **边界与代价**：无版本号、无校验和、无尺寸字段（硬编码 300×300）；转置/旋转约定与 x 主序布局强耦合，一旦改布局旧档全毁；A 通道丢弃 clock、加载后恒 255 导致偶发 `clock-gen==1` 跳过（[推断]）；PNG 可被任意篡改（见精华 15）。
- **落点**：保留 PNG/raw 思路，但加头部元数据（magic、version、width、height、seed、rng_state、generation、可选风速场快照），加载做尺寸与版本校验与迁移。

### 精华 10：内容寻址 `md5(cells)` + `parent_id` Fork 树

- **机制**：服务端 `id = md5(cells)`、`publicId = id.slice(0,20)`（`functions/src/index.ts:138-139`）；重复内容 202（`194-199`）；两图入 GCS `creations/{id}.png`、`{id}.data.png`（`224-263`）；`creations(id,data_id,user_id,parent_id,title,score,children,ip,timestamp)`（`244-257`、`sandspiel.postgres:1-46`）；列表按 `parent` 查子作品（`index.ts:314-328`），`Post.js:27-61` 组成 thread。
- **为什么有效**：内容寻址天然去重、可验证、便于缓存；Fork 只需带父 id，零额外数据；同一份 PNG 既是存档又是内容哈希来源。
- **可迁移模式**：`hash(payload)` 作对象键；对象存储 + 关系表分离；`parent_id` + `children` 计数；列表接口支持 `parent/user/title/score/time`。
- **边界与代价**：20 位截断 id 与 32 位 `data_id` 在前后端来回 slice（`ui.js:328,360`、`index.ts:139,471,550`、`Post.js:29,40`），容易混淆；哈希基于 PNG base64 字符串（含编码细节），同一世界重编码可能不同 id[推断]；无版本字段→格式升级无法区分；无权属/许可证元数据。
- **落点**：自研存档分享可沿用；id 统一用 `data_id` 全量或明确 public_id 规则；加 `format_version`、创建者、父作品和编辑器版本；对内容做结构校验（见精华 15）。

### 精华 11：调色板由真实渲染器离屏生成（着色器是颜色唯一来源）

- **机制**：`pallette()`（`js/render.js:74-100`）：`Universe.new(range,1)`（`range=20`）→ `reset` → 对每个 id `paint(id,0,1,id)` → 用 `startWebGL({isSnapshot:true})` 画到 3×20 画布 → `ctx.readPixels` → 拼 `rgba(r,g,b,0.25)`；`ui.js:19-24` 的 `ElementButton` 直接用 `pallette_data[elementID]`。
- **为什么有效**：UI 与画面绝对一致；改 `sand.glsl` 即全局换肤；无需在前端维护第二份颜色表；`isSnapshot` 模式保证底图可读。
- **可迁移模式**：`element_id → 离屏渲染 1×N → readPixels → 颜色表`；或退化为共享 `elements.json` 颜色字段（省一次 GPU 往返）。
- **边界与代价**：多一次离屏渲染与 `readPixels`（首屏开销）；`range=max(id)+1` 使枚举留洞产生空洞颜色；颜色逻辑分散在 137 行 GLSL 分支里，难以做主题/皮肤。
- **落点**：自研元素颜色建议单一数据源（`ElementDef.color`），着色器从 uniform/纹理查表；保留 `pallette()` 思路做校验工具（对比 UI 色与实际渲染色）。

### 精华 12：水用 `ra` 极性 + `rb` 滑移惯性实现“自平整水面”

- **机制**：`update_water`（`species.rs:167-282`）：下落/斜落/与油交换（`once_in(20)` 时重掷 `ra=100+rand_int(50)`）；静止时 `left = ra%2==0; dx = left?1:-1`；两格空则滑 2 格并置 `rb=6`，一格空则滑 1 格并置 `rb=3`；`rb!=0` 时只递减；`rb==0` 且反向侧空时 `bump`（`ra += dx`）；移动后用 `rand_vec_8` 找邻水并把自己的 `ra` 写给“极性相反”的邻居（opinion 传播）。
- **为什么有效**：不需要解压/液位场，仅靠“极性方向 + 惯性 + 邻域同化”就得到会流动、会铺平、有波动的液面；代码约 110 行；`ra` 同时决定色相，水面颜色自然斑驳。
- **可迁移模式**：`polarity = ra & 1`、`inertia = rb`、`spread_opinion(dir8)`；状态机：fall → slide(1|2) → cooldown → bump。
- **边界与代价**：没有真实静水压/连通器，水不会自动找平到同一液位，只做局部扩散；`once_in(20)` 重掷 `ra` 会让下落中的水随机换向，长期看是“混合”而非严格守恒；`set(0,0,dxd)` 写法隐含 dxd 必为空。
- **落点**：作为低成本“类液体”LOD 非常适合网格达 500–1000² 的 WorldBox-like；若需要真实液位/压强，另做分块液位或 GPU 求解，并以本规则作 CPU 降级。

### 精华 13：统一的 `rb` 燃烧倒计时链（木/油/植物/菌/种子）

- **机制**：`update_wood`（`species.rs:680-754`，`rb=90` 点燃，`rb>1` 递减，`rb%4==0` 在空位生火 `ra=30+rand(60)`，遇水 `ra=50` 淬灭，`rb==1` 消失）；`update_oil`（`284-368`，`rb=50`，每 tick 递减 + `burns{density:180}` 冒烟 + 75% 概率在空邻生火）；`update_plant`（`802-928`，`rb=20`，每 tick 生火 `ra=20+rand(30)`）；`update_fungus`（`1046-1172`，`rb=10`，生火 `ra=10+rand(10)`）；`update_seed`（`930-1044`，遇火/熔岩直接变 `Fire ra=5`）。
- **为什么有效**：一个 `rb` 字节就能表达“可燃物种类 × 燃烧时长 × 蔓延速度”；火焰本体用 `ra` 存剩余寿命（`1` tick 减 1–3），复用同一 `ra` 做色相；烟/压力通过 `burns` 交给 GPU，燃烧链视觉与物理自动联动。
- **可迁移模式**：`if rb==0 && 遇火 → rb = BURN_TICKS[species]; if rb>1 { rb--; maybe_spawn_fire(rate); if 遇水 → extinguish } else if rb==1 { → ash/Empty }`；`BURN_TICKS` 表驱动。
- **边界与代价**：优先级 bug 使 `Lava` 无视 `rb`（`686,809,1052`，结果多为多余写入）；没有温度扩散（火只随机点燃邻格，不会“烤热”远处）；`oil` 的 `rb%4!=0` 生成率 75% 偏高；植物/菌的 `ra` 生长与燃烧共用字段，燃烧时色相突变。
- **落点**：自研可直接用 `rb` 燃烧链做烧烤/火灾/爆炸传播；把 `BURN_TICKS`、`SPREAD_RATE`、`water_quench` 提成元素物性表；加温度场（每格 u8 温度）后可把“随机点燃”升级为“温度>燃点”。

### 精华 14：反面教材——确定性被三处 `Math.random()` 破坏

- **机制**：Rust 侧固定种子 `SplitMix64(0x734f6b89de5f83cc)`（`lib.rs:322`），但 `Cell::new` 用 `js_sys::Math::random()`（`lib.rs:42`）、`update_plant/seed/fungus` 用 `js_sys::Math::random()*Math::random()*100`（`species.rs:905,1024,1158`）、`paint` 用 `self.rng.gen::<f32>()`（`lib.rs:276`）且写 `clock=generation`（`lib.rs:279`）；存档只存 `cells`（无 `rng/gen/winds/burns`），加载不重置随机序列。
- **为什么值得记**：即使作者有意做了 `SplitMix64`，三点 JS 随机就足以让“同存档同操作→不同结果”，也使任何回放、确定性测试、多人锁步、防作弊不可能；这是 Tutorial 级项目最常见的隐性债。
- **可迁移模式（反面）**：**禁止**在 sim 代码里直接调平台随机；所有随机必须经 `SimRng`，其状态随存档保存；UI 层随机（画笔配色）与 sim 随机分离；存档包含 `seed + rng_state + generation + winds/burns`。
- **边界与代价**：统一 RNG 后每帧多一次序列化/反序列化状态（几十字节）；必须固定 tick（本项目帧率耦合使 60Hz 与 120Hz 玩家状态不同步[归纳]）。
- **落点**：自研第一天就上 `SimRng` + 固定步长 + 版本化存档；加“确定性回归测试”：同一 seed + 操作脚本跑 N tick，比较 `cells` 哈希。

### 精华 15：反面教材——可选安全模块 + 默认放行的上传校验

- **机制**：`functions/src/index.ts:15-27` 默认 `validateUpload = () => ({valid:true})`，仅当存在未提交的 `validate-upload.ts` 才校验；`uploadPNG` 直接 base64 解码存 GCS（`224-241`）；`id=md5(cells)`（`138`）；`/creations` 仅依赖登陆 + 词过滤 + 限流；管理白名单同样来自可选本地模块（`admin.ts:1-12`）。仓库还提交了 `functions/.env`（仅非密键名，密码在 Secret Manager，`index.ts:29-34`）与 `sandspiel.postgres` schema。
- **为什么值得记**：公开仓库默认“不校验”意味着任何登录用户可上传任意 PNG 作为 `.data.png`；客户端加载时逐字节写入 `cells` 内存（`ui.js:394-396`），非法 `species` 会进入规则入口（`match` 无 `_` 分支的 `Species::update` 遇到非法枚举是 UB 的另一个入口[推断]），非法 `rb` 触发 `transmute` UB（`species.rs:429,492`）。这是“内容寻址 ≠ 内容可信”。
- **可迁移模式（反面）**：服务端必须校验：PNG 尺寸=300×300、R 通道 ∈ 合法物种集合、结构/熵/尺寸上限、A 通道策略；默认拒绝而非默认放行；`admin allowlist` 缺失时应 fail-closed（项目此处做对了：缺失则无人是 admin）。
- **边界与代价**：严格校验会拒绝旧 glitch 内容（源码 `lib.rs:390-395` 提到存在枚举外物种值以保留旧 glitch，说明线上确有非标数据[推断]）；需做版本兼容或白名单。
- **落点**：自研分享/Mod 系统：上传即验证 + 沙箱解析 + 拒绝未知 id 或映射到 `Empty`；`from_u8` 返回 `Option`；存档解析失败时保留原始 blob 并提示。

### 精华 16：Rust→WASM 边界刻意做小：4 个导出类型 + 12 个方法

- **机制**：`#[wasm_bindgen]` 仅用于 `Wind`、`Cell`、`Species`、`Universe`（`lib.rs:18,28,59`、`species.rs:12`）；`Universe` 导出 `new/reset/tick/width/height/cells/winds/burns/paint/push_undo/pop_undo/flush_undos`（`lib.rs:170-334`）；`Cell`/`Wind` 为 `#[repr(C)]` 纯数据便于 JS 视图；`SandApi` 不导出，仅在 Rust 规则内部使用。
- **为什么有效**：跨语言调用次数少（每帧 1 次 tick + 若干 paint）；大数据走内存视图；`wasm-bindgen` 生成胶水小；`getrandom` 启用 `js` feature 以便在 WASM 里用 `rand`；release `wasm-opt -O4` + lto 压体积。
- **可迁移模式**：导出“粗粒度命令 + 裸指针数据 + 少量枚举常量”；避免逐格跨语言调用；JS 侧把 `memory.buffer` 视图封装并每帧重建；`console_error_panic_hook` 仅开发启用（`Cargo.toml:14-19`、`utils.rs:43-57`）。
- **边界与代价**：`wasm.memory.buffer` 增长会 detach 旧视图（代码在 `fluid.js:545-554`、`render.js:30-34` 重建以规避）；`*const Cell` 指针在 Rust 侧没有生命周期保证（JS 持有指针期间若 `Vec` 重分配 `cells`——本项目 `cells` 只在 `pop_undo` 时整体替换（`lib.rs:294`），JS 视图会指向旧缓冲[推断]；`render.js:30` 每帧重新取 `universe.cells()` 规避了大部分）；错误只能 panic→trap。
- **落点**：自研若用 WASM 内核，保持“粗粒度命令 + 指针 + 定长布局”；用显式 `resize()`/`version()` 检测重分配；或改用 `SharedArrayBuffer`/WebGPU buffer 直连减少拷贝。
