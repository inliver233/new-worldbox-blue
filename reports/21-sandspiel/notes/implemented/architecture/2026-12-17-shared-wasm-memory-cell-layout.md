# Agent Note: 用 4 字节 Cell 与 WASM 线性内存作为模拟、渲染、存档的统一契约

Status: implemented

## Problem

落沙元胞自动机每帧要同时满足三件事：CPU 规则要频繁读写每格状态（物种 + 若干寄存器）；GPU 要按格渲染颜色，并让流体求解器知道每格是不是固体；玩家要能保存、分享和加载整张世界。若把模拟状态、渲染数据和存档分别建模，就要引入序列化/反序列化、纹理上传拷贝与字段映射；对 300×300=90,000 格、60fps 的场景，拷贝与映射本身就是主要开销，且三处字段容易漂移。项目需要在最小代码量下让这三方共享同一个真相。

## Decision

项目把每格压缩成一个 `#[repr(C)]` 的 4 字节结构 `Cell { species: Species(#[repr(u8)]), ra: u8, rb: u8, clock: u8 }`（`crate/src/lib.rs:28-36`），并把这个约定作为全局契约：

- **CPU 侧**：`Universe.cells: Vec<Cell>` 以 `x*height+y` 平铺（`crate/src/lib.rs:63,338-340`）；规则通过 `SandApi::get/set` 读写 `cells`（`crate/src/lib.rs:78-108`）；`species` 用显式判别值的枚举 `Species` 并保留 10/20/21 空号以兼容历史存档与着色器（`crate/src/species.rs:12-37`）。
- **GPU 侧**：`cells()/winds()/burns()` 导出裸指针（`crate/src/lib.rs:241-251`）；JS 以 `new Uint8Array(memory.buffer, ptr, W*H*4)` 零拷贝包装（`js/fluid.js:478-494`、`js/render.js:19`），`cells` 字节直接上传为 RGBA8 纹理（`js/render.js:26-34`、`js/fluid.js:595-619`）。通道语义固定为 R=species、G=`ra`、B=`rb`、A=`clock`；`sand.glsl` 据此按 `type` 分支着色（`js/glsl/sand.glsl:36-132`），`gradientSubtract.glsl` 直接以 `uCells.r` 的物种 id 区分固体边界（`js/glsl/gradientSubtract.glsl:28-38`）。
- **存档侧**：存档就是对 `cells` 的转置 PNG，R/G/B 保存 `species/ra/rb`，A 通道固定写 255（丢弃 `clock`）（`js/components/ui.js:173-205`）；加载时逆变换后逐字节写回 `cells`（`js/components/ui.js:372-399`）。服务端用 `md5(cells)` 前 20 位作内容寻址 id（`functions/src/index.ts:138-139`）。
- **寄存器约定**：`ra/rb` 不按物种定义独立结构体，而是两个通用字节，由各 `update_*` 自行解释：`ra` 承担色相/寿命/能量/朝向/极性/火箭阶段，`rb` 承担倒计时/气体质量/克隆或火箭目标 id/跳跃高度/滑移惯性（`crate/src/species.rs` 各 `update_*`；汇总表见 `reports/21-sandspiel/APPENDIX.md` §A.1 与 REPORT §3.3）。`clock` 同时承担单缓冲防重入（`crate/src/lib.rs:104-107,433-439`）。

必须保持的不变量：`Cell` 恰为 4 字节无 padding；字段顺序不可变；`Species` 判别值不可重排；`ra/rb` 在存档中必须原样保留；`clock` 不参与视觉，丢弃不影响外观。

## Alternatives considered

- **SoA + 双缓冲（`species: Vec<u8>`, `ra: Vec<u8>`, … + `next: 同构`）** — 最强论据：SoA 便于按字段遍历/SIMD，双缓冲让规则读旧写新，结果不依赖扫描顺序，也天然适合未来多线程并行。未采用的原因：双缓冲要维护两份 90k 格状态并交换，存档/纹理上传需要重新交错打包；而元胞规则几乎总是同时读多个字段（物种+寄存器），SoA 在 3×3 邻域访问上并不比 4 字节 AoS 更缓存友好；单线程 300×300 下双缓冲的收益抵不过额外代码与内存。项目改为单缓冲 + `clock` 写戳（见 `reports/21-sandspiel/notes/implemented/architecture/2026-12-17-clock-stamped-single-buffer-tick.md`）。
- **每元素独立 struct + 枚举载荷（`enum Element { Water{ra,rb}, Fire{ra}, … }`）** — 最强论据：类型安全、每个元素的状态字段有名字，编译器可检查完整性，不会出现“把 `rb` 当物种 id 传给 `transmute`”这类错误。未采用的原因：Rust 枚举载荷大小会取最大变体（对齐后 ≥4–8 字节），破坏“恰好 1 像素”的布局，无法直接当 RGBA8 纹理与 PNG 存档；且规则里跨物种读取邻居（`api.get(dx,dy).species`、比较 `nbr.ra%2`、读取 `nbr.rb`）在枚举载荷下要额外 match。项目选择“统一字节 + 约定语义”。
- **为渲染/存档另建版本化结构体（`RenderCell`/`SaveCell`）** — 最强论据：可以把 `clock` 排除在存档外、为存档加版本/校验字段，并允许渲染字段独立演进。未采用的原因：需要每帧/每次保存做一次 90k 格映射；项目追求“零序列化”，把版本化问题留给了外部（结果是至今没有版本号，见 Consequences）。

## Consequences

- **收益**：规则、渲染、存档、社区分享共用同一份字节，没有序列化与逐格拷贝；`paint`、规则写入、PNG 回填都只写 `cells` 一处；UI 调色板可以由同一套着色器离屏渲染自动生成（`js/render.js:74-100`）；新增元素时颜色分支与阈值/枚举的对应关系一目了然。
- **代价与已知上限**：4 个字节没有类型/版本信息，`ra/rb` 语义分散在 17 个规则函数中且含义重叠（同一个 `rb` 在不同物种是倒计时/质量/物种 id）；存档无版本头、无尺寸字段（固定 300×300）、无校验，`clock` 被丢弃后加载恒为 255，约每 128 tick 可能命中一次 `clock - generation == 1` 的误跳过窗口（`crate/src/lib.rs:279,434`）；`clock` 只有 8 位，约每 128 tick 对未写入格出现一次误跳过；`paint` 写 `clock = generation` 与 `set` 的 `generation+1` 不一致（`crate/src/lib.rs:279,107`）；无校验的 `rb` 经 `unsafe transmute` 转 `Species` 是 UB 入口（`crate/src/species.rs:429,492`，见 `reports/21-sandspiel/notes/rejected/architecture/2026-12-17-unchecked-transmute-register-species.md`）。
- **重访信号**：需要为存档加版本迁移/校验、把网格扩大到 ≥1000²、引入多线程/回放确定性、或元素数量超过约 25 种需要数据驱动时，应把 `Cell` 扩为带显式版本头与 `from_u8` 校验的 8 字节布局或改用 SoA+侧表，并同步改渲染纹理格式、着色器与后端校验。
