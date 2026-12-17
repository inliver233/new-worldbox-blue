# Agent Note: 单缓冲元胞网格用 clock 写戳防重入，并用奇偶交替的扫描方向抵消偏置

Status: implemented

## Problem

落沙规则会在同一个 tick 里把自身或自身副本写到邻居格（沙落下、水滑移、火点燃邻居、种子抽茎）。若只有一个 `cells` 缓冲并按顺序逐格调用规则，刚被写入的邻居（位于扫描顺序后方）会在同一 tick 再次执行自己的规则，导致一帧移动多格、连锁反应被放大甚至振荡。常见解法是双缓冲（读旧写新），但双缓冲要维护两份网格、交换缓冲，并把“写入”与“碰撞/交换”的语义拆开。另一个问题是固定方向的扫描会让下落/侧滑行为偏向一侧（例如总是先处理左侧水，使水偏向右侧摊开）。项目需要在单份 300×300 网格、无额外镜像的前提下解决这两个问题。

## Decision

项目采用“单缓冲 + 每格 `clock` 写戳 + 扫描方向交替 + 每 pass 自增 `generation`”的组合，全部内联在 `Universe::tick` 与 `SandApi::set` 中：

- `Cell` 的第 4 个字节是 `clock: u8`（`crate/src/lib.rs:35`）；`Universe` 有 `generation: u8`（`crate/src/lib.rs:67`）。
- `SandApi::set(x,y,cell)` 写入后强制 `cells[i].clock = generation.wrapping_add(1)`（`crate/src/lib.rs:104-107`）。`paint` 是唯一例外，写 `clock = generation`（`crate/src/lib.rs:279`）。
- 公共入口守卫：`if cell.clock - api.universe.generation == 1 { return; }`（u8 wrapping），分别位于 `blow_wind`（`crate/src/lib.rs:352-355`）与 `update_cell`（`crate/src/lib.rs:433-439`）。
- `tick` 的结构：① 固定 x 升序的风送 pass（`crate/src/lib.rs:186-200`）→ ② `generation = generation.wrapping_add(1)`（`:201`）→ ③ 规则 pass，外层 `scanx = if generation % 2 == 0 { width - (1 + x) } else { x }`（`:202-207`）→ ④ `generation = generation.wrapping_add(1)`（`:230`）。因此每 tick `generation` 加 2、奇偶交替，决定规则 pass 的左右扫描方向。
- 规则 pass 在调用 `update_cell` 之前把 `burns[idx]` 清为零（`crate/src/lib.rs:213-218`）；`set_fluid` 只写规则当前格自己的 `burns[idx]`（`crate/src/lib.rs:114-118`），所以逐格清零不会抹掉邻居的写入。

由此得到的不变量：
1. 同一 pass 内被 `set` 写入的格（包括被移动后落点处留下的副本）在随后轮到它时 `clock - generation == 1`，跳过本 pass 的规则；
2. 风送 pass 被吹动的格 `clock = G+1`；规则 pass 开始时 `generation = G+1`，差值 0，所以被风吹过的格仍会在本 tick 执行一次规则；
3. 规则写入邻居 B 时 B 被跳过，但规则函数对 B 的读取（`api.get`）看到的是写入后的新值——即“写后即不可再动，读后即可见”。

## Alternatives considered

- **双缓冲（`cells` + `next`，每 tick 读旧写新后交换）** — 最强论据：规则顺序完全不影响结果、天然可并行/分块、不会出现写戳回绕问题。未采用的原因：需要两份 90k 格缓冲（每份 360 KB）与交换逻辑；“交换/碰撞”规则（水与油互换、沙与酸互换）要同时写 old/new 两个缓冲并处理冲突，代码比现在复杂；且 300×300 单线程下没有并行收益。代价是当前方案的结果依赖扫描顺序（见 Consequences）。
- **把 `clock` 扩成 `u32` 或每格存 `last_updated_tick`** — 最强论据：彻底消除 u8 回绕（约每 256 pass 可能误跳一次，见 `crate/src/lib.rs:434` 的 wrapping 语义）；也便于调试/回放。未采用的原因：`Cell` 必须保持 4 字节以直接复用为 RGBA8 纹理与 PNG 存档；扩宽会破坏整个渲染/存档布局。结果：项目接受了 u8 回绕的边界。
- **只对“可移动元素”做标记位（`moved: 1 bit`）而非代数戳** — 最强论据：只需 1 bit，且无需读取 `generation`。未采用的原因：标记位需要在每 tick 开头清除全部 90k 格的标记（额外一次全网格扫描且要防止清除掉邻居本 tick 的标记），而代数戳利用自然递增的 `generation` 零成本清零。

## Consequences

- **收益**：单份 360 KB 网格完成防重入；规则代码可以直接写邻居而无需考虑双缓冲；风送与规则两阶段清晰；奇偶交替扫描使沙/水/植物的形态左右对称；`generation` 同时被 `sand.glsl` 用作动画相位来源（`t` 来自 regl tick）。
- **代价与已知上限**：结果依赖扫描顺序（同 tick 内先处理谁会影响最终布局），无法确定性并行；`u8` 回绕使未写入格在 `clock - generation` 每 256 pass 归 1 一次，约每 128 tick 会有一个 pass 误跳过该类格（可能让缓慢生长/燃烧的静物延迟一个 pass，影响很小但存在）；`paint` 写 `clock = generation` 与 `set` 的 `+1` 口径不一致（`crate/src/lib.rs:279`），新画的格若恰好命中差值 1 会延后一帧；规则中若出现“在同一个 pass 内先 `set` 自己的邻居又期望邻居执行规则”的需求则无法表达。
- **重访信号**：需要多线程/分块并行、确定性回放/多人锁步、或网格扩大到 1000² 以上时，应改为双缓冲 + 分块 frontier，把 `clock` 降级为纯调试字段；若保留本方案，至少把 `clock`/`generation` 换成 `u32` 或把 `paint` 的写戳统一为 `generation+1`。
