# 22-sands-of-rust 精华提炼卡（ESSENCE）

> 每条固定五段：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。只保留真正独特、值得抄或值得警惕的设计。

### 精华 1：块元胞自动机（BCA）把“顺序依赖”改写成“块内封闭变换”

- **机制**：每步以对齐的 2×2 块为单位应用“图案 → 结果”规则；块内 4 格共享同一个结果矩阵，各取自己所在的角列（`shaders/compute.frag:124-175,189-226`）；规则表由 9 条手写规则经 `with_symmetry` 自动补 Y 轴镜像成 18 条（`src/rules.rs:14-61`）；CPU 参考实现同构（`src/field.rs:73-151`）。
- **设计洞察**：传统落沙必须“先上后下、先左后右”地串行扫描，是因为写后即读；BCA 让同一 2×2 块内 4 格的读写依赖闭合在块内、块间互不相交，于是整场更新退化成一次无冲突的并行 map。规则从“某格基于邻居变为什么”升级为“一个块整体变为另一个块”，表达力足以覆盖落沙/摊平/绕墙。
- **可迁移模式**：
  ```
  // 每格独立计算（GPU 片元着色器 = 对纹理的 map）
  gid = timedGridIndex(cell, t)          // 1..4：本格在块中的角
  nh  = neighborhood(cell, gid)          // 读同一 2×2 块的 4 个角
  (res, matched) = lookup(nh)            // 线性扫规则表
  return matched ? res[gid-1] : nh[gid-1]
  // 规则 = 数据：[(p0,p1,p2,p3) -> (r0,r1,r2,r3)]，镜像自动生成
  ```
- **适用边界与代价**：只能表达“整块变换”，无法表达需要顺序裁决的规则（多物质比重交换优先级、连锁反应顺序）；规则必须整块一致且通常守恒；规则数增长带来线性扫描成本，WebGL1 下还有 512 常量上限（`compute.frag:20-21,194-197`）。
- **对自研 WorldBox-like 的落点**：把 BCA 限定为“视觉物理层”（沙、水、岩浆、蒸汽的像素级表现），主体瓦片/实体逻辑仍用 CPU 顺序 CA 或事件系统；不要把 BCA 当作全游戏通用模拟内核。

### 精华 2：四相位步进网格轮换 2×2 块锚点，解决“颗粒卡边界”与对角流动

- **机制**：`gridIndex` 以翻转 y 后坐标的奇偶给出 `gid`（`compute.frag:46-69`）；`timedGridIndex` 按 `time_step mod 4` 对 `gid` 做 4 种置换：恒等 / 1↔4,2↔3 / 1↔3,2↔4 / 1↔2,3↔4（`compute.frag:72-122`）。四个相位对应 2×2 块锚点的四种奇偶类，逐帧轮换。
- **设计洞察**：如果每帧都固定按同一个 2×2 对齐切块，沙粒会被“锁”在块边界内，无法跨块斜向流动。轮换锚点让每个格子在 4 帧内当遍四种角角色，对角方向都被覆盖；更妙的是任意时刻块仍是互不重叠的划分，并行安全性不丢。这与 Noita/Tromp–Gruau 的 cellular gravity 思路一致（`compute.frag:71`）。
- **可迁移模式**：
  ```
  gid = parity(coord)                   // 1..4
  switch (t mod 4):
    0: gid' = gid
    1: gid' = {1:4, 4:1, 2:3, 3:2}[gid]
    2: gid' = {1:3, 3:1, 2:4, 4:2}[gid]
    3: gid' = {1:2, 2:1, 3:4, 4:3}[gid]
  ```
- **适用边界与代价**：`time_step` 必须单调递增且用整数取模；本项目把它当浮点 uniform 累加（`lib.rs:225`、`index.js:147`），长期运行有精度风险 `[推断]`；相位置换与邻域偏移方向必须成体系设计，否则会出现水平镜像式的“看似能跑但与 CPU 参考不一致”（§3.5、§12）。
- **对自研 WorldBox-like 的落点**：任何 GPU 格子物理层都要配套“块锚点轮换”或等价的无锁同步策略；相位用 `u32` 计数器 `& 3`，并在 CPU 侧用同一套置换函数做回放/单测。

### 精华 3：规则表纹理化——同偏移存结果 + `mat4` 取列 + 未匹配恒等回退

- **机制**：规则与图案分别打包成两张 `[next_po2,2]` RGBA FLOAT 纹理：每条规则在行 1 占 `p0,p1`、行 2 占 `p2,p3`，结果四元组存在 rules 纹理相同坐标（`src/rules.rs:87-118`）。着色器用固定步长 2 循环扫描，`mat4 pattern = mat4(tex1..tex4)` 与 `nh` 比较；命中时按 `gid` 取 `rules` 同坐标 texel（`compute.frag:189-221`）；未命中返回 `nh * vectorId(gid)`（`compute.frag:177-187,225`）。
- **设计洞察**：①“输入图案与输出结果同偏移”让查表退化成一次坐标复用，不需要索引表；② `mat4` 的四列正好装 2×2 邻域，比较与取列都极其简短；③ 用矩阵乘单位基向量做“取第 gid 列”，既是未匹配回退也是恒等算子的零分支写法；④ 规则是数据不是代码，新增沙规则只改 Rust 数组。
- **可迁移模式**：
  ```
  // 纹理布局（宽度 W = next_po2，高 2）
  patterns[2k, 0]=p0  patterns[2k+1, 0]=p1
  patterns[2k, 1]=p2  patterns[2k+1, 1]=p3
  rules   同坐标存 r0..r3
  // 查表：k 从 0 到 R-1；nh == pattern_k ? rules_k[gid] : self
  ```
- **适用边界与代价**：线性扫描 O(R)；GLSL ES 1.00 要求常量循环上界，故 `MAX_RULES_TEXTURE_SIZE=512`、步长 2 导致上限约 255 条（`compute.frag:20-21,194-197`）；浮点相等匹配与纹理过滤强耦合；`next_po2` 严格大于 `useful_size`，当 `useful_size` 恰为 2 的幂时会翻倍浪费（`rules.rs:55-58`）。
- **对自研 WorldBox-like 的落点**：可借“同偏移存结果 + 规则数据化 + 自动镜像”的低成本规则管线；物质超过十几种时应升级为哈希索引、按主物质分桶或多 pass，或迁 WebGL2/WebGPU 用整数存储纹理。

### 精华 4：`(idx+0.5)/n` 一值两用——类型编码同时是调色板 texel 中心

- **机制**：`CellType::pack_rgba` 返回 `[(idx+0.5)/len, 0,0,0]`（`src/cell.rs:29-32`），`color_texture` 是按枚举顺序生成的 `[len,1]` 浮点纹理（`src/cell.rs:44-48`），`display.frag:12-17` 直接以 `vec2(pixel.r,0)` 查色。JS 调色板由 `sor.CellType` 枚举自动生成（`www/index.js:57-80`）。
- **设计洞察**：把编码值选在 0..1 的 texel 中心，既使 update pass 能用精确浮点相等做规则匹配（所有合法值互不重叠且远离边界），又使 display pass 即使开启双线性过滤也精确落在正确 texel 上；同时“类型编码”和“颜色”彻底解耦——更新逻辑不认识颜色，换皮只改调色板。枚举是唯一真源：分母、调色板长度、颜色表、UI 色块全自动跟随。
- **可迁移模式**：
  ```
  code(cell) = (enum_index(cell) + 0.5) / enum_count   // ∈(0,1)，模板骰子中心
  color = palette_texture.sample(code, 0)
  // 新增物质：枚举加一项 + 颜色表加一项，其余自动
  ```
- **适用边界与代价**：RGBA 四通道仅用 1 通道，显存与带宽浪费 75%；编码是浮点，跨平台/过滤/精度有隐患；类型数受 float 精度与调色板宽度限制（实际远未触及）。现代方案应改用整数 ID + 统一调色板或查找表。
- **对自研 WorldBox-like 的落点**：类型/颜色/UI 的“单一真源”极其值得抄（尤其数据驱动 Mod 想让作者只登记一次）；编码方式建议改为 `u16` 类型 ID + `u32` 属性位，颜色查表放 CPU 或 GPU 常量/纹理。

### 精华 5：模拟分辨率与显示分辨率解耦 + 全屏片元着色器作为计算内核

- **机制**：模拟纹理与 `state_fb`/`temp_fb` 视口是 `w×h`（`src/lib.rs:158,163-168`），由 JS 按 `cellsPerInch=50`、`ppi=devicePixelRatio*96` 从屏幕物理尺寸换算（`www/index.js:11-14`）；display pass 渲染到全画布分辨率并叠加逐像素噪声（`lib.rs:155-156,252-266`、`shaders/display.frag:12-24`）。三个着色器共用同一个全屏四边形（`www` 无关，`src/lib.rs:28-34,69-75`、`dummy.vert:3-10`）。
- **设计洞察**：在 WebGL1 没有 compute shader 的年代，把“二维数组 map”编码为“渲染一张全屏 quad 到纹理”，是一次干净的概念映射（作者自述 `text:30-37`）；模拟用粗网格、显示用全分辨率放大，使性能与画面观感解耦，顺便让 4K 屏也能以合理格数运行。
- **可迁移模式**：
  ```
  simW = floor(cssWidthInches * 50); simH = floor(cssHeightInches * 50)
  simFBO = [simW, simH]; displayFBO = [canvas.width, canvas.height]
  pass(update, read=temp, write=state)
  pass(display, read=state + palette, write=canvas)
  ```
- **适用边界与代价**：放大后每格是实心色块，需要显示端加噪声/纹理才有质感；`radius/field_size.x` 的圆形在 `w≠h` 时会被拉成椭圆（`compute.frag:29`）；模拟纹理分辨率与视口严格 1:1 是邻域采样的前提（§3.5）。
- **对自研 WorldBox-like 的落点**：把“世界格”与“屏幕像素”分离是必抄原则；GPU 视觉物理层可在低分辨率网格跑、在显示层做材质/光照，CPU 逻辑网格再作为权威层单独存在。

### 精华 6：双缓冲乒乓 + 帧内三 pass（以及“多余 copy”的教训）

- **机制**：`state_fb` 与 `temp_fb` 各挂一张 `w×h` 浮点纹理（`src/lib.rs:163-168`）。`Render::frame` 依次：update 读 `temp_fb` 写 `state_fb`（`lib.rs:223,231-236`）；copy 读 `state_fb` 写 `temp_fb`（`lib.rs:238-250`、`copy.frag:8`）；display 读 `state_fb` 写画布（`lib.rs:252-266`）。
- **设计洞察**：所有并行 CA 都需要“读旧写新”，GPU 上用两张纹理 + FBO 切换即可；但本实现因 display 固定读 `state_fb`，不得不每帧再抄一遍到 `temp_fb`——这多出一次全场读写（§8.5 估算约 1–2 次额外采样/格）。正确做法是维护 `latest/previous` 两个 FBO 句柄并在 pass 间交换。
- **可迁移模式**：
  ```
  // 改进版：无 copy
  guest = previous; write = latest
  pass(update, read=previous, write=latest)
  pass(display, read=latest)
  swap(previous, latest)
  ```
- **适用边界与代价**：乒乓占用双倍状态显存（`32·w·h` 字节，§6.6）；WebGL1 的浮点 FBO 需扩展支持；若引入多 substep 或温度/速度等多场，需要更多纹理或通道打包。
- **对自研 WorldBox-like 的落点**：GPU 物理层从第一天就用可交换句柄勿留 copy pass；如果未来需要在 CPU 侧读修改写，考虑“CPU 权威格 + GPU 增量补丁纹理”而非全量回读。

### 精华 7：画笔作为 uniform 在邻域采样前覆盖——无回读的“上帝之手”输入通道

- **机制**：`brush(uv)` 以 `position - uv`、`radius / field_size.x` 判定圆内，返回 `clamp(sign(...)) * color`（`compute.frag:27-35`）；`texture(uv, offset)` 先查 `brush(uv)`，非零则 4 个邻域采样全部返回画笔色（`compute.frag:37-44`）。`position/color/radius` 每帧由 `Render::frame` 从 `BrushStroke` 取（`lib.rs:217-223`）。暂停时（`update==0`）仍走 `nh * vectorId(gid)`，画笔依然生效（`compute.frag:238-240`）。
- **设计洞察**：在“状态只在 GPU、没有回读”的约束下，输入不写纹理、不跑额外 pass，只需三个 uniform，就在计算的同时“叠加”到源数据读取上。这相当于把游戏输入当作场的边界条件，成本近乎为零；暂停仍可涂画也顺带免费获得。
- **可迁移模式**：
  ```
  // 在读取邻域处做输入注入（而非修改状态纹理）
  sample(cell, off):
      if inside_brush(cell): return brush_color   // 当前格在笔刷内
      return field[(cell + off) / size]
  ```
- **适用边界与代价**：① 笔刷内 4 个邻域全被覆盖，被涂格“看不到”周围已有沙，急涂会把下落中的沙重置（`[归纳]`）；② 只有“当前格是否在圆内”，不支持多笔刷、轨迹插值（点采样）或撤销；③ 笔刷判定用 `uv` 比较，`radius/field_size.x` 导致宽高比非 1 时成椭圆；④ 每帧只认最后位置（`index.js:46-47`），快速拖动不连续。
- **对自研 WorldBox-like 的落点**：GPU 层可借“uniform 注入 + 采样处覆盖”做零成本笔刷/天气/全局力；正式游戏需补充轨迹插值、撤销栈、多笔刷与规则化的“权限范围”，并把真正的地形修改落到 CPU 权威层。

### 精华 8：CPU 参考实现 + 单元测试作为 GPU 着色器的“离线调试器”

- **机制**：`src/field.rs` 在 `#[cfg(test)]` 下实现 `grid_idx`、`encodde_neighborhood`、`get_idx_clamp`、`Field::step` 与 `Display`（`field.rs:39-181`），配 5 个单测覆盖相位、规则不变性、邻域编码与一次步进（`field.rs:191-278`）；`Rules::rules` 测试版线性查找、未匹配返回原图案（`src/rules.rs:81-84`）；`Makefile:10-11` 用 `cargo test` 执行。
- **设计洞察**：GPU 没有打印/断点，作者自述只能染色调试且极慢（`text:39-42`），于是先在 Rust 里写同构版本并配 `Display` 文本快照，把“看不懂的 GLSL bug”降级为“可在本地断言的邻域编码问题”。这是小型图形项目最务实可测试性投资。
- **可迁移模式**：
  ```
  // 同一套规则/相位函数，两个执行后端
  rust: fn step_cpu(field, rules, t) -> field'   // #[cfg(test)] 可断言、可打印
  glsl: void main() { ... }                       // 同逻辑的片元版本
  test: assert encode(block, gid) == expected; assert step(...) == golden
  ```
- **适用边界与代价**：本项目两份实现已经漂移——CPU 仅两相位（`field.rs:40-61`）而 GPU 四相位（`compute.frag:72-122`）；方向注释也不一致（§3.5）。参考实现被 `#[cfg(test)]` 锁死、混入 `println!`（`field.rs:144-146`），不能作运行期复用。
- **对自研 WorldBox-like 的落点**：任何 GPU 物理规则都值得配 CPU 参考 + 黄金用例；但必须让两份实现共用同一份相位/规则定义（代码生成或数据表），并明确它只用于等价性校验而非运行时 oracle，避免“测试绿了但着色器错了”。

### 精华 9：枚举驱动的数据流——从 Rust 枚举到 JS UI 零胶水

- **机制**：`CellType` 同时被 `#[wasm_bindgen]` 导出为 JS 对象（`cell.rs:8-15`）；`color_hex(cell)` 把 Rust 颜色表转十六进制给 UI（`cell.rs:17-26`）；`www/index.js:57-80` 用 `Object.keys(sor.CellType).filter(isNaN)` 动态生成色块按钮并绑定 `r.brush_change_color(...)`；`Rules::to_textures` 与调色板共享同一 `EnumIter` 顺序（`rules.rs:71-79`、`cell.rs:44-48`）。
- **设计洞察**：新增物质只改 Rust 一处枚举+颜色，JS 调色板、编码分母、调色板纹理长度全部自动更新；不需要手写 JS 常量或同步两个语言里的 id 表。小型跨语言项目这样“单一真源”的收益极大。
- **可迁移模式**：
  ```
  #[wasm_bindgen] enum CellType { Empty, Sand, Wall }
  EnumIter -> pack(idx), color(idx), color_texture()[len]
  js: for name of Object.keys(CellType) → button(color_hex(CellType[name]))
  ```
- **适用边界与代价**：依赖 `strum::EnumIter` 的声明顺序与 `pack_rgba` 的 `take_while` 计数一致；重排/删除枚举值会改变已有存档与纹理编码（本项目无存档，故无感）；`color_hex` 忽略 alpha；`Color` 与类型耦合在同一枚举 impl 中，Mod 想覆盖颜色需另加机制。
- **对自研 WorldBox-like 的落点**：把“元素/建筑/物品类型表 + 颜色 + UI 元数据”做成数据驱动的单一注册表（JSON/RON/TS 共享），生成 Rust/GLSL/UI 三端常量；热重载与 Mod 在此基础上扩展。

### 精华 10：WebGL1 约束塑造的架构——哪些是“可移植性妥协”，何时该重访

- **机制**：上下文写死 `"webgl"`（`src/lib.rs:145`）；着色器用 `texture2D`、`varying`、`precision highp float`（`compute.frag:1-18`）；规则循环上界必须是常量 `512.`（`compute.frag:20-21,194-197`，注释 `unable to use uniform in loop comparison`）；状态用 `RGBA FLOAT` 纹理与 FBO（`lib.rs:163-168`）；无 `texelFetch`、无整数存储纹理、无计算着色器、无多线程。
- **设计洞察**：这套架构的每一项“别扭”几乎都是为 WebGL1 最大兼容（作者明确以“最大性能与可移植性”为目标，`README.md:3`；`text:6,15-17` 讲 Elm/WASM/GPU 的取舍）付出的代价：常量循环上界→规则数 255 封顶；浮点纹理→需要扩展且相等匹配脆弱；无 compute→用全屏 quad 模拟 map；无回读→无存档/实体耦合。它是一张清晰的“旧 API 约束清单”。
- **可迁移模式**：
  ```
  // 典型 WebGL1 片段计算模板
  precision highp float;
  uniform sampler2D field; uniform vec2 field_size; uniform float time_step;
  varying vec2 frag_uv;
  void main() { /* 用 texture2D(field, uv+offset/size) 取邻域，常量循环 */ }
  // 升级路径：WebGL2 (texelFetch, uint textures, dynamic loop) → WebGPU compute (storage buffer, workgroup)
  ```
- **适用边界与代价**：现代浏览器已普遍支持 WebGL2（`texelFetch`、整数纹理、动态循环）甚至 WebGPU（compute shader、storage buffer、共享内存）；死守 WebGL1 让规则数、精度、算法自由度都受限。反过来说，如果目标用户包含旧设备/超广覆盖，WebGL1 方案仍然成立。
- **对自研 WorldBox-like 的落点**：新项目直接上 WebGL2（WebGPU 视目标平台而定）；把光栅化/计算后端抽象为接口，状态用整数纹理或 storage buffer；如果必须 WebGL1，则以本项目为参照提前接受“常量循环、浮点纹理、无回读”的三条边界并做好规则数配额。
