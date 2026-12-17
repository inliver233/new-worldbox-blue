# 专题 03：元胞自动机与网格物理：落沙、流体、热、气压与化学反应

> 专题定位：为《新世界盒》的“元素/环境物理层”做选型与定参——在 1024² 瓦片、10 tick/s、单步 4 ms 预算、16 B/格硬预算下，决定采用何种元胞自动机（CA）、连续场、反应表与调度方案，并给出新增第 19 章《元素网格物理》的最小可行设计与扩展路线。 | 核心相关项目：20-powder-toy、21-sandspiel、22-sands-of-rust、24-alien、01-ashfolk、05-stella-dei、02-gaia-maker、10-project-porcupine、14-space-station-14、09-goblin-camp、04-songs-of-foss、23-thrive、18-cataclysm-dda、03-worlds、26-worldengine | 置信度：高（回查 22 份 REPORT/DEEP_DIVE；50 余条源码锚点回读 `repos/` 核验）

## 一句话结论

首版采用 **CPU 顺序确定型元素覆盖层 + 数据化反应表 + 活跃块分频**，连续场用读旧写新双缓冲；粗格空气/压力场列为 Phase 2 可选，GPU 只做视觉层、不做权威。

## 执行摘要（≤600 字）

项目群在“元胞物理”上形成清晰分工：`20-powder-toy` 证明了“**像素粒子 + 1/16 粗格连续场（压力/风速/环境热）+ 元素属性表 + 四阈值通用相变 + 概率门**”是 2D 物理沙盒的黄金骨架；`21-sandspiel` 用 **4 字节单元 + 写戳 + 奇偶扫描 + CPU/GPU 定长缓冲接口** 把成本压到 1,800 行；`22-sands-of-rust` 证明 **块元胞自动机（BCA）+ 四相位步进网格** 可在 WebGL 片元着色器里天然消除写冲突，但规则上限约 255 条且难存档；`24-alien` 代表另一极——全 GPU 的 SPH 粒子/软体，百万级吞吐但随机不可复现、无热/压/化学场。

最佳实践可归纳为五条：① 细网格承载个体/粒子、粗格或稀疏场承载慢变量（C1/C9）；② 元素与反应必须**表驱动**，通用相变阈值与概率门替代长分支（C2/C10）；③ 粒子层保持**单线程固定阶段顺序**以换确定性，连续场层用**读旧写新 + 双缓冲**换并行/顺序无关（C3/C5）；④ 只遍历**活跃集/活跃块**，慢系统分频 + 错峰 + 预算（C6）；⑤ 随机来自 `hash(seed, 位置, tick, salt)` 或入档 PRNG，快照/撤销含 RNG 状态（C11/C12）。

最大分歧有三：**CPU 顺序 CA vs GPU BCA**（G05）、**顺序确定 vs 顺序无关**（G15）、**空气/气压做不做、做到什么粒度**。裁决：首版 CPU 权威 + 元素覆盖层，空气场仅作 Phase 2 的 64×64 粗格可选场；落沙像素模拟不作为主玩法，只做瓦片级元素层（1 格 = 4 m 需按尺度换算减速门）。对《新世界盒》的首要行动是：在 04 章火/水/温度之外新增**稀疏元素覆盖层**（仅活跃区块分配，4 B/格，最坏 4 MiB）与统一反应表，接 `Burns`/`HeatSources`，不触碰 16 B/格基础预算。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 20-powder-toy | 双网格、空气场、热传导、相变、粒子池、快照差分 | 强 | `20-powder-toy:src/SimulationConfig.h:10-23` | CELL=4、CELLS=153×96、RES=612×384、NPART=235,008；粗格场把 PDE 成本降 16 倍 |
| 21-sandspiel | 4B 单元、写戳、奇偶扫描、规则 match、GPU 流体耦合 | 强 | `21-sandspiel:crate/src/lib.rs:28-36` | Cell{species,ra,rb,clock} 同时是模拟状态/RGBA 纹理/PNG 存档 |
| 22-sands-of-rust | 块 CA、四相位步进网格、规则纹理 | 强 | `22-sands-of-rust:shaders/compute.frag:46-122` | 2×2 块整体变换、块间不重叠，天然无写冲突；WebGL1 规则上限约 255 |
| 24-alien | 全 GPU SPH 流体/弹性固体、固定内核顺序 + 分频 + CUDA Graph | 强 | `24-alien:source/Engine/Impl/Kernels/ObjectProcessor.cuh:245-262` | 压力用上一帧密度、warp 级邻域归约；无热/压/化学元胞场，随机不可复现 |
| 01-ashfolk | 活跃集、地表分片、火/风/坡度、火后演替 | 强 | `01-ashfolk:src/simulation/nature/fire.ts:304-331` | 火只在 `CellSet` 活跃格上更新，风因子 `exp(strength*1.6*influence*alignment)`，上坡加速 |
| 05-stella-dei | 测地 icosphere SoA、热传导/水循环/风、双缓冲 | 强 | `05-stella-dei:src/simulation/planet.zig:773-794` | 6 邻居热传导只热→冷、扣邻居热容；分块并行读改写共享数组有竞争 |
| 02-gaia-maker | EBM 温度 6 次子迭代、水汽 4 次子迭代、Planet 单 Resource | 强 | `02-gaia-maker:src/planet/heat_transfer.rs:50-102` | 查表近似 + 读旧写新 `swap` 供 rayon 并行；12 阶段固定顺序 |
| 10-project-porcupine | 房间泛洪、房间级气体字典 + 内能、房间对温度扩散矩阵 | 强 | `10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228-253` | 传热 `k·ΔT·√P1·√P2·dt`；实现有对角下标错位与能量不守恒（反面） |
| 14-space-station-14 | 瓦片大气 GasMixture、LINDA 归档扩散、Monstermos、跨帧预算 | 强 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40` | 先归档旧值再扩散使结果与处理顺序无关；15 TPS + 3 ms/帧预算 |
| 09-goblin-camp | 共享 `flow` 流向场、水/火/污物顺流扩散、风 | 中 | `09-goblin-camp:Source/Eden/Map.cpp:510-535` | 一张流向场统一水扩散/污物/河中物品漂移；更新靠 1/N 抽签不可复现 |
| 04-songs-of-foss | 高程降序单趟汇流、大河流不蒸发、湖泊/河网 | 强 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-310` | 生成期一次性水量平衡；≥6000 流量不蒸发；每月三种 flow_type 重算 |
| 23-thrive | 化合物云网格：五点扩散 + 速度场平流 + SIMD | 中 | `23-thrive:src/microbe_stage/CompoundCloudPlane.cs:916-935` | `new=center*(1-d)+(四邻)*d/4`，d=delta×0.007；模拟与贴图打包同 pass |
| 18-cataclysm-dda | 气味场 3×3 两次求和扩散、无风、1000 回合停更 | 中 | `18-cataclysm-dda:src/scent_map.cpp:169-190` | 定点扩散、无风向平流、玩家不动 1000 回合即停更（简化反例） |
| 03-worlds | 局部确定性 RNG（位置+日期+偏移哈希） | 中 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-980` | `GetLocalRandomInt(date, offset)` 与遍历顺序无关，可增量重算 |
| 26-worldengine | 温度/降水公式、Holdridge、河流侵蚀 | 中 | `26-worldengine:worldengine/simulations/temperature.py:57-75` | 生成期离线管线；文档宣称的雨影未实现（引用前须回代码） |
| 12-mindustry | 单一 Tile + 双事件、后台预算寻路、分块渲染 | 中 | `12-mindustry:core/src/mindustry/world/Tile.java:240-260` | 瓦片变更走 Pre/Change 双事件；流场后台 12 ms 预算 |
| 16-veloren | rtsim 错峰跳帧 + 累计 dt、SlowJobPool | 中 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | `SIMULATED_TICK_SKIP=10`，累计 10 tick dt 不改变行为速率 |
| 08-dwarfcorp | 16³ 体素区块 5B 位打包、切片缓存 | 中 | `08-dwarfcorp:DwarfCorp/World/Voxels/VoxelData.cs:12-41` | 体素位打包 + 失效只到 y 切片；后台线程建 GPU 资源是反例 |
| 13-widelands | 时间轮、确定性同步、无元胞物理 | 弱（旁证） | `13-widelands:src/commands/cmd_queue.h:28-46` | 时间轮 65536 桶 + 逻辑线程 MD5 校验和，可借调度不借物理 |
| w02-stella-dei-itch | 有量纲热传导/水循环/0 维大气、双缓冲 | 中 | `w02-stella-dei-itch:SUMMARY.md:1-40` | 与 05 同源；量纲混用与写写竞争需规避 |
| w01-gleba-itch | 地转风近似 + 12 采样/年气候 | 弱（旁证） | `w01-gleba-itch:SUMMARY.md:8-20` | 不求解 Navier-Stokes，用气压带→风→雨影的轻量链 |
| 25-fantasy-map-generator | 规则点阵按行扫掠、46 步管线 | 弱（旁证） | `25-fantasy-map-generator:SUMMARY.md:12-20` | 生成期管线而非运行期 CA；按行扫掠可用于湿度的确定性更新 |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。

**C1（双网格分层）** 结论：细网格承载个体/粒子，慢变量（压力、风速、环境热、湿度）放粗格或稀疏场。
- 机制：`20-powder-toy` 用 `CELL=4` 把 612×384 像素降为 153×96 粗格（14,688 格），空气/热/墙/电导全在粗格上做 3×3 或 5 点 stencil；粒子只按 `x/CELL` 采样（`20-powder-toy:src/SimulationConfig.h:10-23`、`20-powder-toy:src/simulation/Air.cpp:260-330`）。`21-sandspiel` 把 300×300 CPU 元胞与 GPU 流体分流，接口只有每格 4 字节 `Wind`（`21-sandspiel:crate/src/lib.rs:109-118`）。`04-songs-of-foss` 用 256×256 粗格气候再双线性上采样到约 100 万格（`04-songs-of-foss:sote/game/climate/utils.lua:124-196`）。
- 为什么：stencil 场成本与格数成正比，面积降 16 倍即成本降 16 倍，同时保留细格细节；粗格场天然可延迟一帧、可并行、可单独存档。
- 代价：分辨率损失（TPT 气压显示是 4×4 色块）；粗细映射、边界对齐与单位换算易错（`22-sands-of-rust` 的 CPU/GPU 行语义错位是实锤）。
- 适用条件：地图边长 ≥ 256 格且存在“每帧全图扩散”类慢场时必用；若只是单格温度/湿度标量（《新世界盒》04 章已如此），不必升级为粗格场。

**C2（元素属性表 + 四阈值通用相变 + 概率门）** 结论：元素用静态属性表描述，通用相变由低/高压、低/高温四个阈值驱动，慢过程用概率门而不是每帧精确计算。
- 机制：`20-powder-toy` 的 `Element` 表含 `Advection/AirDrag/AirLoss/Loss/Collision/Gravity/Diffusion/HotAir/Falldown/Weight/HeatConduct/HeatCapacity/Flammable/Explosive` 与四个阈值及转换目标（`20-powder-toy:src/simulation/Element.h:40-46`、`reports/20-powder-toy/REPORT.md:492-507`）；水 `273.15 K→ICEI`、`373 K→WTRV`（`20-powder-toy:src/simulation/elements/WATR.cpp:30-46`）；热传导每帧以 `rng.chance(HeatConduct, 250)` 决定是否参与（`20-powder-toy:src/simulation/Simulation.cpp:2446-2458`）；点燃以 `chance(Flammable + pv*10, 1000)` 判定（`20-powder-toy:src/simulation/elements/FIRE.cpp:304-318`）。
- 为什么：把“速率”编码成期望命中率，平均成本从 O(元素数×邻域) 降到 O(命中数×开销)，且天然产生连续速率语义；阈值表让新增元素只需填表。
- 代价：概率门消耗随机数流、结果依赖抽签次数（复刻 RNG 需逐次对齐，`06-rim-rs` 已证明代价）；低导热元素在“抽不中”的帧完全跳过相变，短时间尺度上速率有抖动。
- 适用条件：元素种类 > 15 或需要 Mod 扩展时；若只有 5–8 种元素且需要严格可预测的演示，可用“每 N 刻一次”的确定性分频替代概率门。

**C3（固定阶段顺序 + 单线程确定性；Transition→Update→Move）** 结论：粒子步进采用固定三阶段与固定遍历顺序，作为确定性基线。
- 机制：`20-powder-toy` 每 tick 顺序为 `BeforeSim`（空气→环境热→引力→计数门控全局系统）→`UpdateParticles`（离屏处死→墙/STASIS 检查→空气反作用→邻域快照→速度更新→`TransitionPhase`→元素 `Update` 钩子→`MovementPhase`）→`AfterSim`（`20-powder-toy:src/simulation/Simulation.cpp:3727-3758`、`:2292-2409`）；`TransitionPhase` 在元素 `Update` 之前，热/压相变优先于元素私有逻辑（`:2411-2506`）。`22-sands-of-rust` 的 `gravityBlackMagic` 与 `21-sandspiel` 的 `tick` 也是固定顺序（`22-sands-of-rust:shaders/compute.frag:189-226`、`21-sandspiel:crate/src/lib.rs:180-231`）。
- 为什么：顺序固定 = 可回放、可撤销、可对拍；先相变后反应再移动，避免“已移动粒子又相变”的状态撕裂。
- 代价：顺序依赖偏置（先处理的粒子先占位），TPT 用随机左右方向、停滞检测与概率门抵消；并行化时粒子层不能按区间直接切块（`reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md:162-175`）。
- 适用条件：所有需要确定性回放/联机/调试的 CPU 元胞层；GPU 层只做视觉或独立语义时不受此限。

**C4（按层分治更新语义：粒子顺序确定、连续场读旧写新）** 结论：同一引擎内不同层采用不同更新语义——粒子/元素层顺序确定；热、压力、水汽等扩散场用双缓冲读旧写新；气体等要求顺序无关时先归档再扩散。
- 机制：`02-gaia-maker` 温度 6 次子迭代、水汽 4 次子迭代均读 `atemp` 写 `atemp_new` 后 `swap`（`02-gaia-maker:src/planet/heat_transfer.rs:50-102`、`02-gaia-maker:src/planet/water.rs:74-112`）；`14-space-station-14` LINDA 先 `Archive` 复制旧空气到 `AirArchived`，`Share` 用归档值算压差，使结果与瓦片处理顺序无关（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40`、`:117-127`）。
- 为什么：扩散场天然对称，读旧写新可消除顺序偏置且可直接并行；粒子有身份与占有关系，顺序确定更易实现“一帧一格”的守恒语义。
- 代价：双缓冲占 2 倍场内存、需 `swap`；归档每瓦片 `new GasMixture` 在 SS14 中占其 1/5 耗时（`AtmosphereSystem.LINDA.cs:121`），必须用值类型/内联数组。
- 适用条件：任何需要多线程或结果与并行度无关的连续场；单线程小场可直接顺序写，但一旦要并行就必须换。

**C5（防重入三选一：写戳 / 双缓冲 / 归档）** 结论：单缓冲就地更新必须配写戳或奇偶扫描；双缓冲用于场；归档用于气体。
- 机制：`21-sandspiel` `SandApi::set` 写入时置 `clock = generation+1`，入口 `clock.wrapping_sub(generation)==1` 跳过本 pass 已写入格（`21-sandspiel:crate/src/lib.rs:94-108`、`:352-439`）；规则 pass 的 x 方向随 `generation%2` 翻转（`crate/src/lib.rs:180-231`）。`14-space-station-14` 用 `AirArchived` 归档（见 C4）。`02-gaia-maker` 用双缓冲。
- 为什么：单缓冲省一半内存与一次拷贝，写戳 1 字节即可；奇偶扫描抵消左右偏置，使水/沙近似对称。
- 代价：8 位 `clock` 每 128 tick 可能误跳一次（`reports/21-sandspiel/REPORT.md:171-180` 已复核该边界）；写戳与 `generation` 都依赖每 tick 严格 +2，插入额外 pass 会破坏不变量。
- 适用条件：格数 ≤ 约 512²、单线程、每格状态 ≤ 8 字节的落沙层；更大或需并行时改用双缓冲。

**C6（活跃集/活跃块 + 分频 + 错峰 + 预算）** 结论：禁止每 tick 全图全表扫描；只遍历活跃集合，慢系统分频、相位错开、单步预算封顶。
- 机制：`01-ashfolk` 火/热只在 `CellSet`（`Int32Array` 紧凑索引 + `Uint8Array` 成员位）上迭代，`retain` 原地压缩（`01-ashfolk:src/world/cell-set.ts:1-40`），地表每 tick 只算 32 行（`01-ashfolk:src/simulation/nature/surface.ts:8-24`）。`14-space-station-14` 大气 15 TPS + 3 ms/帧预算、每 30 瓦片检查耗时并保存游标（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640`）。`16-veloren` 离屏 NPC `(seed+tick)%10` 分十批 + 累计 dt（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120`）。`20-powder-toy` 用 `elementCount[]` 门控 GoL/电线全图扫描（`reports/20-powder-toy/REPORT.md:649-660`）。
- 为什么：成本与“活跃量”而非“地图面积”成正比；分频/错峰把尖峰摊平；预算是保证 1× 稳定与 100× 尽力的唯一手段。
- 代价：活跃集维护有成本（加入/去重/`retain`），漏加一格即“世界静止”；分频跳帧必须配累计 dt 或离散概率，否则行为速率随帧率变化（`16-veloren` 正例）。
- 适用条件：全部慢系统；《新世界盒》可直接复用 04 章定义的活跃/半活跃/休眠三档区块。

**C7（热传导：热容加权 + 稳定性 + 压力修正沸点）** 结论：热必须按热容记账；显式格式要么概率门降频，要么子迭代缩步；沸点/凝点随压力修正。
- 机制：`20-powder-toy` 8 邻域先算 `c_heat=ΣT_i·C_i`、`hc_total=ΣC_i`，把本粒子与全部参与邻居都设为 `pt=clamp(c_heat/hc_total)`，再 `ctemph -= 2.0f*pv` 修正沸点（`20-powder-toy:src/simulation/Simulation.cpp:2463-2517`）。`05-stella-dei` 按水量指数混合比热（地 700、水 4184、冰 2093 J·kg⁻¹·K⁻¹），只从热流向冷，但误用邻居热容（`05-stella-dei:src/simulation/planet.zig:702-714`、`:773-794`）。`02-gaia-maker` EBM 用 `T_new=(C·T+(in-out)·(86400/6)+邻格流)/C` 并迭代 6 次（`02-gaia-maker:src/planet/heat_transfer.rs:50-102`）。`10-project-porcupine` 房间对 `k·ΔT·√P1·√P2·dt`（`10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228-253`）。
- 为什么：热容不同却等温化会凭空增减内能（TPT 自认非严格守恒）；显式扩散稳定条件 `dt ≤ Δx²/(2α)`，子迭代/概率门是两种工程解。
- 代价：严格守恒需成对通量或按热容回写；子迭代次数 × 成本；压力修正需要压力场，否则只能用常数。
- 适用条件：有温度场与相变的元素层；《新世界盒》04 章已有 `temp i8` 与 `HeatSources`，元素层只读阈值、不另起炉灶。

**C8（空气/压力场：投影法五段式，或降级为“风向带”）** 结论：需要真气压时用“散度→压力→梯度→平滑/平流/涡量”的粗格投影；不需要时用主风向 + 局部源项的轻量场。
- 机制：`20-powder-toy` `Air::update_air`：边界松弛→墙边速度清零→`pv = Mix(edge, pv, 0.9999) + dp*0.3*0.5`→`vx += dx*0.4*0.5`→3×3 高斯平滑 + 远距平流（`advDistanceMult=0.7`、`AIR_VADV=0.3`）+ 涡量约束 + 风扇 + ±256 钳制，全程写 `ovx/ovy/opv` 后 `memcpy` 回写（`20-powder-toy:src/simulation/Air.cpp:260-330`、`reports/20-powder-toy/REPORT.md:236-250`）。`21-sandspiel` 用 GPU 稳定流体 25 次 Jacobi 压力迭代（`21-sandspiel:js/fluid.js:544-868`）。`04-songs-of-foss` 与《新世界盒》04 章选择“主风向 + 一维水汽扫描”而非求解流体。
- 为什么：投影法能以很低成本得到可信的烟/火/爆炸气流；但它不是必须品，WorldBox 式上帝模拟的玩法核心是火/水/温度/传播，不是 Navier-Stokes。
- 代价：五段式约 10⁵ 次浮点/帧（14,688 格 × 2–3 遍 9 点 stencil）；参数（0.3/0.4/0.7/0.3/0.9999）全是经验值；GPU 流体有回读延迟与格式坑。
- 适用条件：蒸汽爆炸、烟、火焰喷射、气体扩散是卖点时才做；否则用“风向带 + 局部压力源”即可。

**C9（守恒账本与显式外部池）** 结论：气体/能量/水必须走单一搬运函数并记账，禁止散落 `mass +=`。
- 机制：`14-space-station-14` `GasMixture` 用 `Moles[]` + `Volume` + `Temperature`，压强由理想气体状态方程 `P=TotalMoles·R·T/V` 得出（`14-space-station-14:Content.Shared/Atmos/GasMixture.cs:18-56`）。`10-project-porcupine` `AtmosphereComponent` 用气体字典 + `ThermalEnergy`，`CreateGas` 同时加 `amount*temperature` 内能（`10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:92-120`），但 `DestroyGas` 在遍历时用变化中的 `TotalGas` 做分母导致凭空造气（DEEP_DIVE 已核，反面）。`24-alien` 用 usable/raw/reserved/Depot 四账 + 守恒外能池。
- 为什么：多组分搬运/相变/反应最容易出现“总量漂移”，一旦漂移，经济与生态闭环都会失真。
- 代价：每次搬运多一次账本校验；多组分需先快照比例再扣减。
- 适用条件：任何有质量/能量参与相变与反应的系统；《新世界盒》至少给元素层与 04 章的水/火/植被留“外部池”（神力造物/销毁走外部池）。

**C10（反应表数据化，而非跨元素硬编码网）** 结论：反应写成数据表（反应物 A、B、条件、产物、概率），引擎查表；元素私有逻辑只保留“读表 + 处理本格”。
- 机制：`20-powder-toy` 的反面是 `FIRE.cpp:165-320` 引用二十余种元素、`try_move` 内置大量配对特判，新增元素常改 3–5 个文件（`reports/20-powder-toy/REPORT.md:952`）。正面样本是 `14-space-station-14` 的 `GasReactionPrototype` 按 priority 排序（`Resources/Prototypes/Atmospherics/reactions.yml`，见 `reports/14-space-station-14/REPORT.md:229`）与 `20-powder-toy` 自身的 `can_move[512][512]` 启动期预计算表（`reports/20-powder-toy/REPORT.md:506`）。
- 为什么：数据表可被加载期校验、可 Mod、可测试；硬编码网是维护债务。
- 代价：查表需要邻域配对枚举（O(邻居×反应)），需要按元素建索引；带条件（温度/压力/概率）的反应表结构更复杂。
- 适用条件：元素 ≥ 10 种或开放 Mod 时必做；少于 5 种且规则固定时可先用 `match`，但接口要留成表。

**C11（随机性：显式 PRNG / 位置哈希，禁止全局随机混入）** 结论：规则内随机来自显式 PRNG 或 `hash(seed, 位置, tick, salt)`，入档/入快照；禁止 `Math.random()`/`thread_rng()`。
- 机制：`20-powder-toy` RNG 状态随 `Save` 写入（`20-powder-toy:src/common/tpt-rand.cpp:10-24`、`SnapshotDelta.cpp:5-30`）；`03-worlds` 用 `(Seed, 经度, 纬度, 日期, queryOffset)` 的三维置换哈希，与遍历顺序无关（`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-980`）；反面是 `21-sandspiel` 的 `Cell::new` 与植物/种子/菌调用 `js_sys::Math::random()` 破坏固定种子（`reports/21-sandspiel/REPORT.md:457-461`）。
- 为什么：概率门、燃烧倒计时、元素生长都依赖随机；一旦混入不可控随机，回放/联机/存档一致性全部失效。
- 代价：位置哈希对“移动中的粒子”需把随机绑定到粒子身份或格子+tick，不能绑定到遍历序号；PRNG 消费顺序成为隐式契约。
- 适用条件：所有规则层；若采用无状态 `hash(seed, cell, tick, salt)` 可天然并行与增量重算。

**C12（快照/撤销含 RNG 与配置；差分压缩）** 结论：全量快照 + 连续差异段差分；快照必须包含 RNG、帧计数与影响物理的开关。
- 机制：`20-powder-toy` `Snapshot` 含 RNG 状态与 `frameCount`，`SnapshotDelta` 对定长字段用 `HunkVector` 连续差异段、粒子按 14×u32 前缀 diff（`20-powder-toy:src/simulation/SnapshotDelta.cpp:5-30`）；`21-sandspiel` 撤销栈只存 `cells`、不存 `winds/burns/rng/generation`，加载后从固定种子重来（反面，`reports/21-sandspiel/REPORT.md:609-612`）。
- 为什么：差分的体积与“改动量”成正比而非地图面积；缺 RNG 的快照无法复现后续。
- 代价：差分实现复杂（定长/变长字段两套）；`flood_water` 这类可选开关若不入档会改变回放外观（TPT 教训）。
- 适用条件：任何带撤销/回放的模拟；《新世界盒》可按 04/12 章已有快照分区把元素层作为独立分区。

**C13（可观测：数据视图 + 单点读数 + 热图）** 结论：环境场同时服务玩法与调试，单点面板是最高性价比的调试工具。
- 机制：`20-powder-toy` 环境/热/风/涡量/引力透镜显示模式与玩法共享同一粗格场（`Renderer.cpp:1051-1133`，见 SUMMARY）；`05-stella-dei` 5 种数据视图 + F3 单点物理量面板（`reports/05-stella-dei/REPORT.md`）；`20-powder-toy` `GetSample(x,y)` 把 `pmap/photons/bmap/vx/vy/pv/hv` 与粒子字段填进 `Sample`（`reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md:269-271`）。
- 为什么：元胞系统的 bug 多为“局部状态不对”，单点读数比断点快一个数量级。
- 代价：几乎为零（只读接口）。
- 适用条件：所有阶段，从 M1 就要有。

**C14（GPU 边界：CPU 权威 + 定长字节接口 + 共享规则定义）** 结论：GPU 做视觉/大规模并行层时，接口收敛为每格定长字节缓冲；CPU 参考实现与 GPU 必须共享同一份规则/相位定义。
- 机制：`21-sandspiel` 三方通过 WASM 线性内存 `cells/winds/burns` 三个定长数组互通，GPU 每帧 `velocityOut` 回读 ±250 编码（`21-sandspiel:js/glsl/velocityOut.glsl:8-15`）；`22-sands-of-rust` 规则表 2×2 图案→结果、`with_symmetry` 自动补镜像（`22-sands-of-rust:src/rules.rs:14-61`）；其 CPU 参考实现 `field.rs` 已与 GPU 漂移（CPU 两相位 vs GPU 四相位，`22-sands-of-rust:src/field.rs:40-61`）。
- 为什么：GPU 纹理/存储缓冲只认定长；规则共享定义才能对拍。
- 代价：回读延迟 1 帧、格式错配（`21-sandspiel` 的 RG16F/RGBA 错配是实锤隐患）、跨 GPU 浮点不保证一致（`reports/22-sands-of-rust/REPORT.md:552-555`）。
- 适用条件：只在“视觉烟/光/热浪”或“百万级粒子非权威演示”时用；权威状态必须留在 CPU。

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 中分给本专题的 G05、G15，并补充 6 组新冲突；联动 G14、G16 与疑点 Q12、Q13、Q02。

### 冲突 1（G05）：CPU 顺序 CA vs GPU 块 CA/粒子
- **正方（CPU 顺序 CA）最强论据**：`20-powder-toy` 在 612×384 像素 + 195 种元素下用单线程固定顺序跑通全部玩法，且获得可撤销、可回放、RNG 入快照、全量/差分存档（`20-powder-toy:src/simulation/Simulation.cpp:2292-2409`、`SnapshotDelta.cpp:5-30`）；`21-sandspiel` 用不到 1,800 行 Rust 在 300×300 上跑出 19 种元素 + 水 opinion + 燃烧链，全部规则可读可改（`21-sandspiel:crate/src/species.rs:167-282`）。CPU 的**表达力**（逐元素状态机、条件反应、随机门）是 GPU 规则表难以匹敌的。
- **反方（GPU）最强论据**：`22-sands-of-rust` 证明 2×2 块元胞 + 四相位步进网格可把写冲突降到零、无需双缓冲/顺序裁决，在 WebGL1 片元着色器上每格独立（`22-sands-of-rust:shaders/compute.frag:46-122`）；`24-alien` 用全 GPU SPH + 指针数组 + CUDA Graph 把规模推到数十万对象/数百万粒子（`24-alien:source/Engine/Impl/SimulationKernelsService.cu:83-105`），CPU 方案在数量级上不可比。
- **适用边界**：CPU 适合 200×200–1024² 瓦片、元素 10–50 种、要求确定/存档/回放/Mod；GPU 适合“百万粒子/软体/纯视觉流体”，可容忍非确定与纹理状态难存档（`22-sands-of-rust` 无 `readPixels`、无存档；`24-alien` 随机来自主机 `rand()` 不可复现）。
- **裁决建议**：**首版 CPU 顺序确定型 CA + 稀疏元素覆盖层；GPU 只做视觉增强（烟/光/热浪/水流表面），不回写权威状态**。若未来做“落沙像素小游戏”作为独立模式，用 WebGPU compute + 整数纹理 + storage buffer（不学 `22` 的浮点相等匹配与常量 512 循环），且与主世界存档隔离。本裁决已核验 `Q12`（`22` CPU 两相位 vs GPU 四相位漂移、f32 `timeStep mod 4` 约 2²⁴ 帧后失真）与 `Q13`（`21` 的 8 位 clock 约 128 tick 回绕误跳、RG16F 按 RGBA 上传的 `INVALID_OPERATION` 隐患）。

### 冲突 2（G15）：顺序确定型 vs 顺序无关
- **正方（顺序确定型）最强论据**：`20-powder-toy` 与 `21-sandspiel` 都靠顺序确定换取“可回放 + 可撤销 + 可实现复杂占有语义（交换/吞噬/滑移）”；TPT 的 `UpdateParticles(start,end)` 分段接口与 `debug_nextToUpdate` 还支持慢放/调试（`reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md:119-121`）。顺序确定是单线程下最便宜的确定性。
- **反方（顺序无关）最强论据**：`14-space-station-14` LINDA 用归档使结果与瓦片处理顺序无关，从而能并行、能重放（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40`）；`02-gaia-maker` 读旧写新 + `swap` 让 rayon 并行且无锁（`02-gaia-maker:src/planet/heat_transfer.rs:50-102`）；`22-sands-of-rust` BCA 块间不重叠，天然并行（`22-sands-of-rust:src/rules.rs:14-61`）。
- **适用边界**：粒子/元素层有身份、有占有与交换，顺序确定更自然；扩散场（热/压/水汽）无身份，顺序无关更划算；`05-stella-dei` 的“双缓冲 + 并行写邻居”半吊子做法出现写-写竞争（`05-stella-dei:src/simulation/planet.zig:773-794`，回应 `Q02`：代码级确证 `newTemp[neighbour]`、`newWaterMass[target]` 读改写无同步，未运行复现）。
- **裁决建议**：**分层混合**——元素/粒子层用顺序确定（固定遍历、写戳或单缓冲）；连续场层统一“读旧写新 + 双缓冲”；若某场需要并行且要求结果与并行度无关，必须 owner-computes（每格只写自己）或归档（LINDA）二选一，禁止“读邻居写邻居”的共享数组。GPU BCA 只用于独立视觉层。

### 冲突 3（新）：气体/流体建模粒度——粗格场 vs 瓦片级 vs 房间级 vs 全局标量
- **正方 A（粗格连续场）**：`20-powder-toy` 粗格压力/风速/环境热能驱动火焰、烟、爆炸与粒子平流（`20-powder-toy:src/simulation/Air.cpp:260-330`）；`21-sandspiel` GPU 流体每格 4 字节 `Wind`（`21-sandspiel:crate/src/lib.rs:109-118`）。优点是空间连续、可驱动大量粒子；代价是分辨率与调参成本。
- **正方 B（瓦片级）**：`14-space-station-14` 每瓦片 `TileAtmosphere` 持 `GasMixture`（摩尔数组 + 体积 + 温度），有真实分压、气密、火焰热点与反应原型（`14-space-station-14:Content.Shared/Atmos/GasMixture.cs:18-56`、`reports/14-space-station-14/REPORT.md:208-231`）。最真实，但 9,000 行系统 + 15 TPS + 3 ms 预算，规模上限明确。
- **正方 C（房间级）**：`10-project-porcupine` 用 BFS 泛洪识别房间，房间级气体字典 + 内能，房间对稀疏矩阵传热（`10-project-porcupine:Assets/Scripts/Models/Area/RoomManager.cs:456-475`、`TemperatureDiffusion.cs:228-253`）。成本最低、适合基地/地下城玩法，但房间拆分/合并会分气错误（DEEP_DIVE 已列 4 条实锤缺陷）。
- **正方 D（全局标量/主风向）**：`05-stella-dei` 只有全局 CO₂/O₂ 与 0 维大气（`05-stella-dei:src/simulation/planet.zig:1249-1282` 附近）；`04-songs-of-foss` 与《新世界盒》04 章用“主风向 + 一维水汽扫描”不做流体（`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:4-118`）。
- **裁决建议**：按玩法选粒度，**不要混用**。《新世界盒》的玩法核心是上帝视角的元素/天气/火水/文明，不是气密工程：**MVP 用“全局主风向 + 局部热源/压力源”**（04 章已定）；**Phase 2 若做蒸汽/爆炸/毒气，上 64×64 粗格空气场**（16×16 瓦片 = 64 m 粗格，4096 格 × 4 float = 64 KiB，双缓冲 128 KiB，每 2 tick 更新一次，成本可忽略）；**瓦片级大气留给“基地/地下城”类子玩法或 Mod**，不进入主循环。

### 冲突 4（新）：元素状态编码——紧凑定长寄存器复用 vs 显式 schema/SoA
- **正方（紧凑定长）**：`21-sandspiel` 每格 4 字节 `{species,ra,rb,clock}`，同一份字节即模拟状态、RGBA8 纹理、PNG 存档，AoS/SoA 之争被“4 字节紧致 AoS = 纹理像素”化解（`21-sandspiel:crate/src/lib.rs:28-36`、`reports/21-sandspiel/REPORT.md:485-507`）；`20-powder-toy` 56 字节 `Particle` AoS + `life` 复用为空闲链表指针 + `offsetof` 反射（`reports/20-powder-toy/REPORT.md:473-490`）。内存与带宽最优。
- **反方（显式 schema）**：TPT 的 `tmp/tmp2/tmp3/tmp4/ctype/life` 在几十种元素间语义全不同，无类型检查、冲突实锤（`reports/20-powder-toy/REPORT.md:954`）；`21-sandspiel` 的 `transmute(rb)` 直接 UB（`reports/21-sandspiel/REPORT.md:995-998`），`ra/rb` 语义散落在 17 个函数（`reports/21-sandspiel/REPORT.md:1036`）。
- **裁决建议**：**保留“定长、每格 4 字节（持久）”的紧凑性，但放弃“字段复用无 schema”**，并按 `CONTRACTS-R0.md` v0.3.1 `C-01/W-02` 冻结布局：每块 `ElemChunk` 持久部分 4 B/格 = `kind: u8 + aux: u8 + temp_cx10: i16`（4 KiB/块，`size_of::<ElemChunk>() == 4096`）；`aux` 的语义在元素表里显式声明（`aux_semantics: enum`：寿命/倒计时/朝向/颜色变体/元素私有标志），`temp_cx10` 为 0.1 °C 元素温度；**不设格内状态位或写戳字节**，写戳/去重语义改用每块瞬态 `moved: [u64; 16]` 位图（128 B/块，每 tick 重建、不入档、不入每格预算）。用 Rust newtype + 单元测试约束；不做 `transmute`，非法 `kind` 一律按 `Empty` 处理。对低频大数组（TPT `portalp` 常驻 3.62 MB）按需分配。

### 冲突 5（新）：热传导实现——粒子概率门 vs 子迭代双缓冲 vs 房间矩阵 vs 瓦片归档
- **正方 A（概率门 + 邻域等温化）**：TPT 每个粒子以 `HeatConduct/250` 概率触发，8 邻域热容加权一次写回（`20-powder-toy:src/simulation/Simulation.cpp:2446-2506`）。零额外内存、与元素表天然绑定；但非严格守恒、等权同温。
- **正方 B（子迭代双缓冲 EBM）**：`02-gaia-maker` 每周期 6 次子迭代、四邻扩散系数 0.30，`05-stella-dei` 6 邻居只热→冷（`02-gaia-maker:src/planet/heat_transfer.rs:50-102`、`05-stella-dei:src/simulation/planet.zig:773-794`）。可并行、量纲清晰；但需要场数组与稳定步长。
- **正方 C（房间对矩阵）**：`10-project-porcupine` 只在有边界的房间对之间传热（`TemperatureDiffusion.cs:228-253`）。成本与房间数相关，适合“室内外温差”玩法；实现易错（对角下标错位、能量不守恒）。
- **裁决建议**：《新世界盒》04 章已有每格 `temp i8` + 季节/海拔/海洋保温解析式 + 稀疏 `HeatSources`，**MVP 不做逐格热扩散**：火/熔岩/神力只改 `HeatSources` 与目标格 `temp`，按块刷新；**Phase 2 若需要“熔岩烤热周围/冰面融化扩散”，在活跃块上做 1 次/4 tick 的 4 邻双缓冲显式扩散**（每块 1024 格 × 4 邻 × 4 字节，成本可测），不要采用 TPT 的非守恒等温化。若未来做基地玩法，再引入房间级模型，并修正其对角/守恒缺陷。

### 冲突 6（新）：反应组织——通用相变表 + 硬编码钩子 vs 纯数据反应表 vs 脚本钩子
- **正方 A（表 + 钩子）**：TPT 用四阈值通用相变覆盖大多数“温度/压力致变”，元素私有 `Update` 只写例外（`20-powder-toy:src/simulation/Element.h:40-46`、`WATR.cpp:30-46`）。实现快、表达力强；但跨元素反应散落（`FIRE.cpp:304-318` 之类）。
- **正方 B（纯数据反应表）**：`14-space-station-14` 的 `GasReactionPrototype` 按 priority 排序、条件含 `minimumTemperature` 与反应物阈值（`Resources/Prototypes/Atmospherics/reactions.yml`，见 REPORT:229）；可校验、可 Mod、可测试。但复杂连锁（如“熔岩+盐→玻璃”）需要条件表达力。
- **正方 C（脚本钩子）**：`20-powder-toy` Lua 可覆盖元素属性与钩子（`LuaElements.cpp:403-470`，见 SUMMARY），扩展性最强；但性能与安全不可控，热路径不进脚本 VM（`13-widelands` 的 C++ 解释 DSL 是折中）。
- **裁决建议**：**两层结构**——① 通用相变表（四阈值：低/高压、低/高温 + 目标）覆盖 80% 规则；② 数据化反应表（`{a, b, cond, product, prob, conserve}`）覆盖元素对反应，加载期校验引用与守恒字段；③ 脚本钩子只留给 Mod 的“低频/非热路径”事件（如元素被放置时触发）。不照抄 TPT 的跨文件硬编码网，也不照抄“所有逻辑都塞脚本”。

### 冲突 7（新）：是否把“落沙像素模拟”作为核心玩法
- **正方**：`20-powder-toy` 与 `21-sandspiel` 证明落沙本身有极强创作循环（造机器/造地形/分享存档），且技术栈轻（`21-sandspiel` 不到 1,800 行 Rust + 1,009 行 JS 流体）。
- **反方**：《新世界盒》已锁定 1024² 瓦片、1 格 = 4 m、10 tick/s、400 tick/年、个体/文明/历史为主轴（`00-总纲要.md:44-50`）；落沙的“像素级”运动在 4 m 瓦片上没有意义，且会把渲染、存档、确定性全部拉向另一套体系。
- **裁决建议**：**不做像素落沙主玩法**。把“落沙”降维为**瓦片级元素层**：只模拟“可流动/可扩散/可反应”的物质（熔岩、油、酸、毒气、烟、沙/泥、灰、冰）在瓦片间移动与反应；速度按尺度换算（见 §算法 P1 的减速门），每格最多 1 次移动/2–4 tick，避免“40 m/s 洪水”。若市场需要，可把像素落沙做成**独立小游戏模式**（单独 crate、单独存档、WebGPU 视觉层），不污染主模拟。

### 冲突 8（新）：并行化与确定性
- **正方（单线程确定性）**：`20-powder-toy`、`21-sandspiel`、`06-rim-rs`、`03-worlds`、`13-widelands` 模拟核心都是单线程/逻辑线程固定顺序；`17-project-alice` 单线程固定阶段 + 块内 SIMD/并行只用于只读阶段。
- **反方（多线程/GPU）**：`02-gaia-maker` rayon 双缓冲、`24-alien` 全 GPU、`05-stella-dei` 自研线程池按点分块、`23-thrive` SIMD + 任务并行（`23-thrive:src/microbe_stage/CompoundCloudPlane.cs:1156-1175`）。吞吐高，但 `05-stella-dei` 与 `12-mindustry` 都出现了“后台写/主线程读/无同步”的竞争实锤（回应 `G16`）。
- **裁决建议**：**模拟主线程单线程 + 固定阶段**是《新世界盒》的硬约束（02 章已锁定）；并行只允许出现在“只读阶段→私有缓冲→串行提交”的两段式，或后台预算线程产出只读发布副本（`12-mindustry` 流场发布式、`16-veloren` SlowJobPool）。GPU 只做渲染与独立视觉层。确定性测试用“同种子 + 同命令 + 单线程 vs 8 线程状态哈希一致”的 CI 门禁（`02-技术栈与架构.md:194`）。

## 算法与数据结构速查

### P1 顺序确定型粒子步进（TPT 七阶段简化 + 《新世界盒》尺度换算）

```
// 每 tick，遍历活跃元素块的单元（按 ChunkIdx 升序、块内 row-major 固定顺序）
fn step_elements(world, tick):
    for chunk in world.active_elem_chunks_sorted():          // 确定性顺序
        for cell in chunk.cells_row_major():                 // 固定顺序
            c = elem[cell]; if c.kind == EMPTY: continue
            // 1. 边界/墙/冻结
            if out_of_map(cell) or world.is_wall(cell): kill(cell); continue
            if world.state(cell) == STASIS: continue
            // 2. 邻域快照（3×3，只读；避免边改边读）
            nb = snapshot_neighbors(cell)
            // 3. 速度/扩散（元素表系数）
            if elem[c.kind].diffusion > 0 and rng_chance(hash(seed, cell, tick, SALT_DIFF), 1000, elem.diffusion):
                apply_random_drift(cell)
            // 4. 通用相变（四阈值 + 压力修正，可选）
            if transition_phase(cell, nb): continue           // 相变后本 tick 不再移动（TPT 语义）
            // 5. 元素私有反应（查反应表，不硬编码）
            if react_table(cell, nb): continue
            // 6. 移动：粉末/液体/气体，按尺度减速门
            if move_phase(cell, nb): continue
```

- 来源：`20-powder-toy:src/simulation/Simulation.cpp:2292-2409`、`:2411-2506`、`:2864-3345`；`reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md:147-160`。
- 复杂度：O(A×1024×c)，A 为活跃元素块数，c≈30–60 次运算；若 A=1024（全图）≈ 1M 格 × 50 = 5×10⁷ 次运算/步，单线程约 20–40 ms，**超出 4 ms 预算**，因此必须靠活跃块/子块把 A 压到 ≤ 64（约 6.5 万格）。
- 尺度换算（《新世界盒》1 格 = 4 m，1 tick = 0.1 s）：期望速度 `v`（m/s）对应的每 tick 移动概率 `p = v × 0.1 / 4 = v/40`。例：水 2 m/s → p=0.05（1/20）；熔岩 0.5 m/s → p=1/80；烟 3 m/s → p=0.075。若 `p≥1` 则每 tick 1 格（40 m/s 是上限，仅爆炸抛射可用速度场而非元胞移动）。

### P2 写戳 + 奇偶扫描（单缓冲防重入，Sandspiel 模式 → 自研用块级瞬态 `moved` 位图）

```
// 参考模式（21-sandspiel）：每 pass generation 自增，格内 clock 写戳
// fn set(cell, v): cells[cell] = v; cells[cell].clock = generation + 1
// fn update_cell(cell, gen): if clock.wrapping_sub(gen) == 1 { return }  // 本 pass 已被写入 → 跳过

// 自研写法（R0 v0.3.1 C-01/W-02）：不占格内字节，每 tick 重建每块瞬态 moved: [u64; 16]（128 B/块）
fn mark_moved(chunk, i): chunk.moved[i >> 6] |= 1 << (i & 63)
fn was_moved(chunk, i):  (chunk.moved[i >> 6] >> (i & 63)) & 1 != 0
fn tick(active_chunks_sorted, tick):
    for chunk in active_chunks_sorted:               // ChunkIdx 升序
        chunk.moved = [0u64; 16]                     // 每 tick 重建；不入档、不入每格预算
    wind_pass()
    for chunk in active_chunks_sorted:
        for i in scan_order(row_major, parity = tick & 1):   // 奇偶翻转扫描方向
            if was_moved(chunk, i): continue         // 本 tick 已被写入 → 跳过
            update_cell(chunk, i)                    // 写入目标格时调用 mark_moved(chunk, dst)
```

- 来源：`21-sandspiel:crate/src/lib.rs:94-108`、`:180-231`、`:352-439`；布局按 `CONTRACTS-R0.md` v0.3.1 `C-01/W-02`。
- 复杂度：O(W×H×每格常数)；300×300 约 9 万格，规则平均 20–50 次运算 ≈ 2–5×10⁶ 次/tick。注意 `generation` 用 `u8` 时每 128 tick 回绕误跳（已复核）；自研改用每 tick 重建的 `moved` 位图，无回绕问题。

### P3 粗格空气场（TPT `update_air` 五段式 + 参数）

```
// 每 tick（或每 2 tick），对 C×C 粗格（可双缓冲：读 vx/vy/pv，写 ovx/ovy/opv）
for each coarse cell (x,y):
    // 1. 边界松弛：pv = Mix(edgePressure, pv, 0.8); v = Mix(edgeVel, v, 0.9)
    // 2. 墙边速度清零（bmap_blockair 非零格及其四邻）
    // 3. 散度→压力：
    dp = vx[x-1,y] - vx[x+1,y] + vy[x,y-1] - vy[x,y+1]
    pv = Mix(edgePressure, pv, 0.9999) + dp * 0.3 * 0.5
    // 4. 压力梯度→速度：
    dx = pv[x-1,y] - pv[x+1,y]; dy = pv[x,y-1] - pv[x,y+1]
    vx = Mix(edgeVx, vx, 0.999) + dx * 0.4 * 0.5
    vy = Mix(edgeVy, vy, 0.999) + dy * 0.4 * 0.5
    // 5. 3×3 高斯平滑（kernel=exp(-2(i²+j²)) 归一化）
    //    + 远距平流（advDistanceMult=0.7，沿速度主轴逐格回取，遇墙截断；混入权重 AIR_VADV=0.3）
    //    + 涡量约束：w=0.5*((vy[x+1]-vy[x-1])-(vx[y+1]-vx[y-1]))；d += vorticityCoeff/5 * 梯度(w) × w
    //    + 风扇墙源；钳制 ±256
swap(read, write)
```

- 来源：`20-powder-toy:src/simulation/Air.cpp:260-330`、`reports/20-powder-toy/REPORT.md:236-250`；涡量公式见 REPORT:246；默认 `vorticityCoeff=0.1`、`ambientAirTemp=295.15 K`。
- 复杂度：O(NCELL × ~60 flops)；TPT 14,688 格 ≈ 10⁵ flops/tick。**《新世界盒》Phase 2 建议**：粗格 16×16 瓦片（64 m），1024² 地图 → 64×64 = 4,096 格，每 2 tick 更新一次；4 float/格 = 64 KiB，双缓冲 128 KiB；成本 < 0.1 ms/步（估算）。

### P4 热传导两式

**(a) 概率门 + 热容加权等温化（TPT 式，非严格守恒）**
```
if rng_chance(hash(seed, cell, tick, SALT_HEAT), 250, HeatConduct[kind]):
    // 与空气/环境热交换（可选）
    alpha = min(0.04, 0.4 * hc);  T += alpha*(hv - T)/hc;  hv -= alpha*(hv - T)
    // 8 邻域：收集非绝缘邻居
    c_heat = Σ T_i*C_i;  hc_total = Σ C_i;  pt = clamp(c_heat/hc_total, TMIN, TMAX)
    for p in {self} ∪ neighbors: T_p = pt
    // 压力修正沸点/凝点
    ctemph = pt - 2.0*pv[cell]   // 液体→气体
    ctempl = pt - 2.0*pv[cell]   // 气体→液体
    if ctemph >= HighTemp[kind]: change_type(HighTempTransition[kind])
    if ctempl <= LowTemp[kind]:  change_type(LowTempTransition[kind])
```
来源：`20-powder-toy:src/simulation/Simulation.cpp:2446-2517`。

**(b) 双缓冲子迭代（Gaia 式，守恒近似，可并行）**
```
for it in 0..N_SUB:                         // Gaia: 6 次；单位秒
    T_new[p] = ( C[p]*T[p]
               + (inflow[p] - outflow[p]) * (86400/N_SUB)
               + Σ_{q∈4邻} 0.5*diff*C_air*(T[q] - T[p]) ) / C[p]
    swap(T, T_new)
// inflow = insolation*(1-albedo)*area + geothermal
// outflow = σ*T⁴*area*(1 - G_eff)，G_eff = G*(1 - 8e-5*max(h,0)*atm)
```
来源：`02-gaia-maker:src/planet/heat_transfer.rs:50-102`；`σ=5.67e-8`，`C_air` 每格大气热容，陆面 `5e6 J/(K·m²)`、海面 `4e6×10 m`。
- 稳定性：显式扩散需 `diff_coeff × dt / Δx² ≤ 0.25`（4 邻）；Gaia 用 6 次子迭代把有效步长降到 `86400/6 s`；Stella 的 `shareFactor = min(0.00002*dt/(6*iter), 1/7)` 是同类稳定性钳制（`05-stella-dei:src/simulation/planet.zig:963`）。

### P5 数据化反应表（推荐《新世界盒》形态）

```
struct Reaction {
    a: ElemKind, b: Option<ElemKind>,        // b=None 表示与地形/环境反应
    cond: Cond,                              // 温度区间、压力区间、邻接地形、是否接触空气/水
    product_a: ElemKind, product_b: Option<ElemKind>,
    prob_num: u16, prob_den: u16,            // 概率门，如 1/200
    conserve_mass: bool,                     // 加载期校验：产物质量 <= 反应物质量（或显式 external_pool）
}
fn try_react(cell, nb, tick) -> bool:
    for r in reaction_index[elem[cell].kind]:          // 按 a 建索引，避免 O(反应总数)
        if r.b and not nb.contains(r.b): continue
        if not cond_holds(r.cond, cell, nb): continue
        if not rng_chance(hash(seed, cell, tick, r.id), r.prob_den, r.prob_num): continue
        apply_product(cell, nb, r)                     // 写账本：消耗 a/b，产出 product；不足则跳过
        return true
    return false
```

- 来源：反例 `20-powder-toy:src/simulation/elements/FIRE.cpp:304-318`（跨元素硬编码）；正面 `14-space-station-14:Resources/Prototypes/Atmospherics/reactions.yml`（`reports/14-space-station-14/REPORT.md:229`）；`can_move[512][512]` 预计算表见 `reports/20-powder-toy/REPORT.md:506`。
- 复杂度：O(每格 × 命中元素的反应条数 × 邻域检查)；索引后平均 1–3 条；加载期做引用完整性与守恒检查。

### P6 块元胞自动机 + 四相位步进网格（GPU 视觉层参考）

```
// 每片元（每格）独立执行；2×2 块整体变换，块间不重叠
gid = gridIndex(uv)                       // 1=左上 2=右上 3=左下 4=右下（按格坐标奇偶）
gid = timedGridIndex(gid, time_step % 4)  // 四相位置换：轮换块锚点奇偶类
nh  = mat4(采样 2×2 邻域)                  // 4 次 texture2D，无 texelFetch
for i in 0..R step 2:                     // 规则纹理 [next_po2, 2]；WebGL1 上限约 255 条
    if nh == pattern[i]: return rule_result[i][gid]   // 取结果矩阵中自己所在列
return nh * vectorId(gid)                 // 未匹配 = 取回自身列（恒等）
```
来源：`22-sands-of-rust:shaders/compute.frag:46-122`、`:189-226`、`src/rules.rs:14-61`。
- 复杂度：O(W×H×R) 纹理访问；R=18 时最坏 77 次/格；WebGL1 常量循环上界 512（`MAX_RULES_TEXTURE_SIZE`），规则数上限约 255。
- 迁移注意：用整数 ID 纹理/storage buffer 替代浮点相等；相位用 `u32 & 3`；去掉多余 copy pass 改乒乓 FBO；CPU 参考实现与 GPU 共用同一份规则/相位定义（`22-sands-of-rust:src/field.rs:40-61` 已漂移）。

### P7 活跃块分频调度（《新世界盒》推荐）

```
// 每 tick：
1. 收集本 tick 到期的活跃块：对 active_chunks 按 last_tick + period 判定（period: 元素=1，半活跃=4，休眠=∞）
2. 对每个到期块（按 ChunkIdx 升序）：
     if 块有元素层: step_elements(chunk, tick)          // 只遍历该块 1024 格，或更细的 16×16 子块位图
     if tick % 10 == 0: step_fire_water(chunk)           // 04 章：火每 tick、水/植被每 10 tick
     if tick % 40 == 0: refresh_temp(chunk)              // 半活跃块
3. 更新活跃块集合：有元素/火/被编辑/最近 400 tick 有事件 → 活跃；相邻 → 半活跃
```
来源：`04-气候与生态.md:122-130`（三档活跃）、`01-ashfolk:src/simulation/nature/surface.ts:8-24`（分片 32 行）、`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640`（预算+游标）。
- 复杂度：O(活跃块数 × 1024 × c)；最坏需预算封顶（超时保存游标，下 tick 续跑）。

### 参数表

**表 A：TPT 元素系数样本（`reports/20-powder-toy/REPORT.md:342-359`）**

| 属性 | WATR | DUST | OIL | GAS | FIRE | 语义 |
|---|---:|---:|---:|---:|---:|---|
| Advection | 0.6 | 0.7 | 0.6 | 1.0 | 0.9 | 风速带入 |
| Loss | 0.95 | 0.80 | 0.95 | 0.30 | 0.20 | 自身速度衰减 |
| Diffusion | 0 | 0 | 0 | 0.75 | 0 | 随机扩散幅度 |
| Falldown | 2 | 1 | 2 | 0 | 1 | 0 气/固、1 粉、2 液 |
| Weight | 30 | 85 | 20 | 1 | 2 | 轻重排序（`can_move` 依据） |
| HeatConduct | 29 | 70 | 42 | 42 | 88 | 导热概率/250 |
| Flammable | 0 | 10 | 20 | 600 | 0 | 点燃概率（/1000，加权压力） |
| 高温转换 | 373 K→WTRV | — | 333 K→GAS | 573 K→FIRE | 2773 K→PLSM | `HighTemperature` |

**表 B：Sandspiel 风阈值与寄存器（`21-sandspiel:crate/src/lib.rs:362-397`、`species.rs:12-37`）**

| 物种 | 风阈值（±126 编码） | 寄存器语义 |
|---|---:|---|
| Fire/Gas | 5 | Fire: ra=寿命；Gas: rb=分子数 1..5 |
| Dust | 10 | ra=色相 |
| Sand/Mite/Rocket | 30 | Rocket: ra=阶段+方向, rb=目标物种 |
| Seed | 35 | rb=生长能量；ra=高度 |
| Water/Acid（默认） | 40 | Water: ra=极性+色相, rb=滑移惯性 3/6 |
| Oil | 50 | rb=燃烧倒计时（50 起） |
| Fungus | 54 | ra=能量（>120 生长）, rb=燃烧倒计时 |
| Plant/Lava/Ice | 60 | Plant: ra=高度/能量；Ice 无寄存器 |
| Stone/Wood | 70 | Wood: rb=燃烧倒计时（90 起） |
| Wall/Cloner/Empty | 500（永不触发） | Cloner: rb=克隆目标物种 |

**表 C：《新世界盒》19 章 MVP 推荐参数（初始值，M13 按实测修订）**

| 参数 | 建议值 | 依据/说明 |
|---|---|---|
| 元素格尺寸 | 1 瓦片（4 m） | 与 02 章 `Chunk` 对齐；不做像素子格 |
| 逻辑刻率 | 10 tick/s（1×）；1 刻 = 0.1 s | 02 章锁定 |
| 元素层存储 | 稀疏：仅活跃区块分配 `ElemChunk` 持久部分（`kind+aux+temp_cx10`），4 B/格 = 4 KiB/块；另有 128 B/块瞬态 `moved` 位图 | 不触碰 16 B/格基础预算；1024² 全活跃最坏 4 MiB；`moved` 每 tick 重建、不入档、不入每格预算（R0 `C-01/W-02`） |
| ElemChunk 持久布局 | `kind: [u8;1024] + aux: [u8;1024] + temp_cx10: [i16;1024]`（4 KiB/块，`size_of == 4096`） | `aux`=寿命/倒计时/朝向/私有标志（元素表声明）；`temp_cx10`=0.1 °C 元素温度；写戳/去重改用每块瞬态 `moved: [u64;16]`（128 B/块，每 tick 重建） |
| 活跃块判定 | 有元素/火/被编辑/最近 400 tick 有事件；相邻块半活跃 | 沿用 04 章三档 |
| 元素更新周期 | 活跃块每 tick；半活跃块每 4 tick；休眠块不更新 | 04 章：火每 tick、水/植被每 10 tick |
| 液体移动概率 | `p = v/40`，水 2 m/s → 1/20；油 1 m/s → 1/40；熔岩 0.5 m/s → 1/80 | 1 格 = 4 m，1 tick = 0.1 s |
| 气体移动概率 | 烟 3 m/s → 1/13；毒气 2 m/s → 1/20 | 同上；用无状态哈希 |
| 水平铺展半径 | 液体 ≤ 4 格（16 m），仅当目标更低 | TPT 的 30 格在 4 m 尺度是 120 m，过大 |
| 元素种类（MVP） | 10：Lava、Oil、Acid、PoisonGas、Smoke、Steam、Sand/Mud、Ash、Ice、Mana/Corruption | 火/水沿用 04 章 `Burns`/`water`，元素层只通过反应表交互 |
| 粗格空气场（Phase 2） | 16×16 瓦片/粗格（64 m）→ 64×64=4,096 格；4 float/格；每 2 tick 更新 | 64 KiB，双缓冲 128 KiB；成本 < 0.1 ms/步（估算） |
| 粗格场参数 | `TSTEPP=0.3`、`TSTEPV=0.4`、`VLOSS=0.999`、`PLOSS=0.9999`、`VADV=0.3`、`vorticityCoeff=0.1` | 沿用 TPT 默认（`20-powder-toy:src/simulation/Air.cpp:260-330`） |
| 热扩散（Phase 2） | 活跃块 4 邻双缓冲，每 4 tick 1 次，系数 ≤ 0.25 | 稳定条件；MVP 不做逐格扩散，只用 `HeatSources` |
| RNG | `hash(world_seed, SystemId::ELEM, cell_idx, tick, salt)` 或 SplitMix64 入档 | 02 章 `wb_core::rng::stream`；`SystemId::ELEM` 为 R0 `C-02` 全大写常量 |
| 元素层内存 | 1024² 全活跃 4 MiB；典型 < 0.5 MiB | 远低于 512 MiB 总预算 |

### P8 复杂度与内存预算推导（《新世界盒》三档地图）

**内存**（与 02 章 `Chunk` 32×32 = 1024 格、16 B/格对齐）：

| 项 | 计算 | 1024²（默认） | 2048²（大） | 说明 |
|---|---|---:|---:|---|
| 基础地形 `Chunk` | 1024 格 × 16 B × 区块数 | 16 MiB | 64 MiB | 02 章已锁定，元素层不碰 |
| 元素层 `ElemChunk` | 1024 格 × 4 B × 活跃区块数（持久）＋ 128 B × 活跃区块数（瞬态 `moved`，不入档） | 全活跃 4 MiB（瞬态 128 KiB）；典型 5% 0.2 MiB | 全活跃 16 MiB（瞬态 512 KiB）；典型 0.8 MiB | `BTreeMap<ChunkIdx, ElemChunk>` 稀疏分配 |
| 元素层索引开销 | 每活跃块约 64 B（BTreeMap 节点 + 位图 128 B） | 全活跃约 0.2 MiB | 约 0.8 MiB | 位图 `present: [u64;16]` 用于跳过空格 |
| 粗格空气场（Phase 2） | 64×64 格 × 4 float × 4 B × 2（双缓冲） | 128 KiB | 512 KiB（粗格随地图缩放） | 另有 blockair 图 4 KiB |
| 热扩散双缓冲（Phase 2） | 活跃块 1024 格 × 2 B（i16，0.1 ℃ 精度）× 2 | 64 活跃块 256 KiB | 256 活跃块 1 MiB | 仅活跃块 |
| 元素层存档（增量） | 每活跃块 4 KiB + 128 B 位图 + 头 | 100 活跃块约 0.4 MiB | 400 活跃块约 1.7 MiB | 随区块脏标记增量写 |

**吞吐**（单线程，按 1–3×10⁹ 次简单运算/秒估算；必须用 `wb_headless bench` 实测修订）：

| 场景 | 计算 | 估算耗时/步 | 4 ms 预算判定 |
|---|---|---:|---|
| 活跃元素块 16 个，每格 50 次运算 | 16×1024×50 = 0.82M 次 | 0.3–0.8 ms | ✓ 轻松 |
| 活跃元素块 64 个，每格 50 次运算 | 64×1024×50 = 3.3M 次 | 1.1–3.3 ms | ⚠️ 接近上限；用 `present` 位图跳过空格（非空率 < 20% → 约 0.4 ms） |
| 全图 1024 块全活跃（极端：全图着火/洪水） | 1M×50 = 52M 次 | 17–52 ms | ✗ 超预算 → 必须分帧/游标 + 每 tick 只处理 1/4 活跃块，或降级为“火/水走 04 章解析式” |
| 粗格空气场每 2 tick 一次 | 4096×60 = 0.25M flops / 2 tick | 0.04–0.08 ms/步 | ✓ 可忽略 |
| 活跃块热扩散每 4 tick 一次 | 64×1024×4 = 0.26M ops / 4 tick | 0.02–0.06 ms/步 | ✓ 可忽略 |

**结论**：元素层的成本完全由“活跃块数 × 非空格比例”决定，而不是地图面积。MVP 应把预算定在 **活跃元素块 ≤ 64、非空格 ≤ 20%**，并用 `present` 位图 + 子块（16×16，64 位）两级跳过；对“全图事件”用 04 章的解析式/稀疏 `Burns`/`HeatSources` 兜底，不要求逐格 CA 跑满全图。这也解释了为什么 02 章把 16 B/格基础预算与“活跃块”绑定：**地图面积决定内存，活跃量决定时间**。

### P9 确定性设计细节（元素层）

1. **随机**：`rng = hash(world_seed, SystemId::ELEM, cell_idx, tick, salt)`（无状态）；移动方向、反应抽签、相变概率各自用不同 `salt`，避免“改一个规则导致后续所有抽签错位”（`03-worlds:TerrainCell.cs:960-980` 的位置哈希思想；`02-技术栈与架构.md:189` 已锁定 `stream(seed, SystemId, EntityId, tick, salt)`）。
2. **遍历顺序**：活跃块按 `ChunkIdx` 升序；块内按 `y*32+x` 行主序；同一 tick 内先 `Transition` 再 `React` 再 `Move`（固定阶段）。写戳/去重按 R0 `C-01/W-02` 用每块瞬态 `moved: [u64;16]` 位图（每 tick 重建、不入档），不设格内写戳字节。
3. **裁决四元组**：元素移动与反应冲突按 `tick, phase, priority, 稳定ID` 裁决（02 章）；同一目标格被多个元素争抢时，优先级高者先写，后写者重读目标失败则放弃（不覆盖）。
4. **浮点**：元素层核心用整数（`kind/aux/temp_cx10`、格坐标、速度档），概率用整数 `num/den`；只有与 04 章 `temp`/粗格场交互时用 `f32`，并在状态哈希中按位比较。避免 `sin/exp` 进入裁决路径。
5. **跨平台**：`hash` 用固定算法（SplitMix64/wyhash，不用 `std::hash`）；`BTreeMap` 迭代顺序稳定；禁止 `HashMap` 迭代参与模拟（可查询但不可遍历写世界）。

## 选型决策树 / 决策矩阵

**按场景推荐**

| 场景 | 推荐方案 | 理由 |
|---|---|---|
| 小规模原型（≤ 256²、< 10 元素、单人） | CPU 顺序 CA + 4B 单元 + 写戳 + `match` 规则；单线程；全量快照撤销 | 开发最快（`21-sandspiel` 路径）；确定性天然 |
| 中等规模单机（512²–1024²、10–30 元素、要存档/Mod/回放） | CPU 顺序 CA + 稀疏元素覆盖层 + 数据化反应表 + 活跃块分频 + 粗格空气场（可选） | 本专题裁决路线；`20-powder-toy` 骨架 + `21` 紧凑编码 + 数据表 |
| 大规模/多人（1024²–2048²、多人） | 单权威主机 + CPU 元素层 + 状态同步/命令日志；不做客户端预测元胞 | 元胞状态量大，预测回滚不划算；权威主机 + 增量帧（`34-worldbox-multiplayer` 路径） |
| Web/GPU 视觉层（烟/光/热浪/落沙演示） | WebGPU/WebGL2 compute + 整数纹理/storage buffer + 乒乓；CPU 权威只读发布 | `22`/`21` 的教训：浮点相等、常量循环、回读延迟、跨 GPU 非确定 |

**维度矩阵（✓ 推荐 / ⚠️ 可用但有条件 / ✗ 不推荐）**

| 方案 | 确定性 | 表达力 | 吞吐 | 存档/回放 | 实现成本 | Mod 友好 | 适用 |
|---|---|---|---|---|---|---|---|
| CPU 顺序 CA（TPT 式） | ✓ | ✓ | ⚠️（10⁵ 格级） | ✓ | 中 | ⚠️（需表驱动） | 首版权威层 |
| CPU 顺序 CA + 写戳（Sandspiel 式） | ✓ | ⚠️（寄存器复用） | ✓（10⁵ 格级） | ⚠️（需补 RNG/版本） | 低 | ✗（match 分散） | 原型/小规模 |
| GPU BCA（sands-of-rust 式） | ⚠️（同 GPU 可复现，跨 GPU 不保证） | ✗（整块变换） | ✓（10⁶ 格级） | ✗（无回读） | 中 | ⚠️（规则纹理） | 视觉层/独立小游戏 |
| GPU SPH/粒子（ALIEN 式） | ✗（主机 rand） | ✓（软体/神经） | ✓（10⁵ 对象） | ⚠️（.sim 存档） | 高 | ✗ | 人工生命演示 |
| 粗格空气场（TPT Air） | ✓（双缓冲） | ⚠️（4 m/粗格分辨率） | ✓（10⁴ 格） | ✓ | 中 | ⚠️ | Phase 2 天气/爆炸 |
| 瓦片级大气（SS14 LINDA） | ✓（归档） | ✓（分压/反应） | ⚠️（15 TPS + 3 ms 预算） | ✓ | 高 | ✓（YAML） | 基地/地下城子玩法 |
| 房间级大气（Porcupine） | ✓ | ⚠️（无空间梯度） | ✓（房间数级） | ⚠️（实现有缺陷） | 中 | ⚠️ | 基地/室内玩法 |
| 全局标量/主风向（04 章） | ✓ | ⚠️ | ✓ | ✓ | 低 | ✓ | 主世界 MVP |

## 避坑清单

1. **热路径全图堆分配** — `flood_water` 每次 `new char[XRES*YRES]`（235 KB）并清零，默认关闭（`20-powder-toy:src/simulation/Simulation.cpp:692-762`、`reports/20-powder-toy/REPORT.md:947`）→ 规避：复用缓冲 + 脏区块 + 分帧。
2. **跨元素硬编码反应网** — `FIRE.cpp:165-320`、`SPRK.cpp:56-150`、`Simulation.cpp:1190-1502` 内置二十余种元素配对（`reports/20-powder-toy/REPORT.md:952`）→ 规避：反应表 + 元素索引 + 加载期校验。
3. **无 schema 的字段复用** — TPT 的 `tmp/tmp2/tmp3/tmp4/ctype/life` 语义数十种、冲突实锤（`reports/20-powder-toy/REPORT.md:954`）→ 规避：元素表显式声明 `aux` 语义，Rust newtype 约束。
4. **`transmute` 读寄存器** — `21-sandspiel` `species.rs:429,492` 把 `rb` 当枚举，非法值即 UB（`reports/21-sandspiel/REPORT.md:995-998`）→ 规避：`from_u8` 校验，非法回退 `Empty`。
5. **`rand_int(1)==0` 恒真 / 概率写错** — `species.rs:136,762` 使“概率相变”变必然（`reports/21-sandspiel/REPORT.md:1002-1004`）→ 规避：概率 API 断言 `n>=2`，单测边界值。
6. **把 `Math.random()`/`thread_rng()` 混进规则** — `21-sandspiel` `lib.rs:42`、`species.rs:905,1024,1158` 破坏固定种子（`reports/21-sandspiel/REPORT.md:459-461`）→ 规避：只允许 `rng::stream` / 显式 PRNG，CI 禁止全局随机。
7. **8 位写戳/相位回绕** — `21-sandspiel` `clock: u8` 约每 128 tick 误跳（`reports/21-sandspiel/REPORT.md:171-180`）；`22-sands-of-rust` `f32 timeStep mod 4` 约 2²⁴ 帧后失真（`www/index.js:147`，见 SUMMARY）→ 规避：用 `u16/u32` 或 `u32 & 3`。
8. **CPU 参考与 GPU 实现漂移** — `22-sands-of-rust` CPU 两相位 vs GPU 四相位（`src/field.rs:40-61` vs `shaders/compute.frag:72-122`）→ 规避：共享同一份规则/相位定义，黄金用例对拍。
9. **浮点相等匹配 + 常量循环上界** — `22-sands-of-rust` `pattern == nh`、`MAX_RULES_TEXTURE_SIZE=512` 使规则上限约 255（`shaders/compute.frag:189-226`）→ 规避：整数 ID 纹理/storage buffer；规则数配额与索引。
10. **GPU 纹理格式错配** — `21-sandspiel` `burns/cells` 创建为 `RG16F/RG` 却以 `RGBA/UNSIGNED_BYTE` 上传（`reports/21-sandspiel/REPORT.md:1012-1014`）→ 规避：统一 `RGBA8`，启动期 `FRAMEBUFFER_COMPLETE` 校验。
11. **静压零偏与绝对字节阈值** — `21-sandspiel` `velocityOut` 编码 0→127/128，规则用 `pressure > 120` 绝对比较（`reports/21-sandspiel/REPORT.md:1009-1011`）→ 规避：有符号解码 `(byte as i16 - 128)` + 明确阈值。
12. **并行读改写共享数组** — `05-stella-dei` `newTemp[neighbour]`、`newWaterMass[target]` 无同步（`05-stella-dei:src/simulation/planet.zig:773-794`）→ 规避：owner-computes 或双缓冲后串行提交；`Q02` 已代码级确证。
13. **等温化不守恒** — TPT 8 邻域把不同热容粒子设成同一温度（`20-powder-toy:src/simulation/Simulation.cpp:2463-2506`）；Porcupine 高温房钳 0、低温房加全额（`reports/10-project-porcupine/DEEP_DIVE_gas_temp_power_lua_SUMMARY.md:18`）→ 规避：成对通量或按热容回写，加守恒断言。
14. **多组分气体搬运造气/毁能** — Porcupine `MoveGasTo` 在遍历时用变化中的 `TotalGas` 做分母（`AtmosphereComponent.cs:109-176`，见 DEEP_DIVE 发现 2）→ 规避：先快照比例与温度，再统一扣减。
15. **房间拆分分气重复叠加** — Porcupine `ActualFloodFill` 首遇旧房搬空、第 7 步再按旧房比例搬（DEEP_DIVE 发现 1）→ 规避：拆分前一次性冻结旧房总量，按瓦片数分配。
16. **把 `flow`/扩散场当“真实流体”** — `09-goblin-camp` 一张 `flow` 方向场兼做水/污物/漂移，且 1/N 抽签不可复现（`09-goblin-camp:Source/Eden/Map.cpp:510-535`、`reports/09-goblin-camp/REPORT.md:186-200`）→ 规避：流向场只做“顺流偏置”，水量用守恒账本。
17. **大河流被蒸发掉** — `04-songs-of-foss` 对 `<6000` 才蒸发，注释“Don't evaporate big rivers”（`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-310`）→ 规避：流量分级 + 大河保护阈值，写入参数表。
18. **文档宣称与实现不符** — `26-worldengine` README 称雨影实际未实现（`reports/26-worldengine/SUMMARY.md:12`）；`04-songs-of-foss` README 称多人/失步检测代码中未找到（`reports/04-songs-of-foss/SUMMARY.md:53`）→ 规避：引用前回代码，锚点写到行。
19. **无版本头的存档与默认放行上传** — `21-sandspiel` PNG 无版本头、撤销不存 `winds/burns/rng/generation`、`validateUpload` 默认放行（`reports/21-sandspiel/REPORT.md:1033-1039`）→ 规避：版本头 + 指纹 + 全量/差分快照 + 服务端校验。
20. **把落沙“帧率 = tick 率”** — `21-sandspiel` 无固定步长、模拟速度 = 刷新率（`reports/21-sandspiel/REPORT.md:137`）→ 规避：固定 dt + 倍速多跑 tick（02 章已锁定）。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 与 `04-气候与生态.md`、`02-技术栈与架构.md` 的已锁定约束对齐：1 格 = 4 m、10 tick/s、400 tick/年、1024² 默认、16 B/格、单步 4 ms、确定性四元组 `tick, phase, priority, 稳定ID`。

**Must（M1–M3 必须完成）**

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| M1 | 新增 `wb_world::elem` 稀疏元素层 | 仅活跃区块分配 `ElemChunk` 持久部分（4 B/格）：`kind: [u8;1024]`、`aux: [u8;1024]`、`temp_cx10: [i16;1024]`（4 KiB/块，`size_of == 4096`）；另有瞬态 `moved: [u64;16]`（128 B/块，每 tick 重建、不入档、不入每格预算）；提供 `get/set/remove/iter_active` | `21-sandspiel:crate/src/lib.rs:28-36`；`20-powder-toy:src/Simulation.cpp:2292-2409`；R0 v0.3.1 `C-01/W-02` | 3–5 人日；风险低（内存最坏 4 MiB） |
| M2 | 元素表 + 通用相变表（RON） | `ElemDef { id, name, density, state, speed_mps, spread, flammable, heat_conduct, melt_at, freeze_at, high_temp_to, low_temp_to, color, ... }`；加载期校验 id 唯一、引用存在、`speed_mps` 在 [0, 40] | `20-powder-toy:src/simulation/Element.h:40-46`；`WATR.cpp:30-46` | 2–3 人日；风险中（表单调性/守恒校验） |
| M3 | 反应表 + 概率门 + 守恒账本 | `Reaction{a,b,cond,product,prob,conserve}`；按 `a` 建索引；`apply_product` 单一写入点；`hash(seed, cell, tick, salt)` 抽签；与 04 章 `Burns`/`HeatSources` 对接 | `14-space-station-14:REPORT.md:229`（GasReactionPrototype）；`03-worlds:TerrainCell.cs:960-980` | 4–6 人日；风险中（反应表设计需迭代） |
| M4 | 三阶段步进 + 活跃块分频 | `transition → react → move`；活跃块每 tick、半活跃每 4 tick；超 3 ms 保存游标下 tick 续跑 | `20-powder-toy:src/simulation/Simulation.cpp:3727-3758`；`14-space-station-14:AtmosphereSystem.Processing.cs:620-640` | 3–4 人日；风险中（活跃块漏加） |
| M5 | 无头回放与守恒测试 | `wb_headless`：同种子 2000 tick 两次、单线程 vs 8 线程状态哈希一致；元素守恒断言；反应表黄金用例（火/水/熔岩/酸各 5 条） | `02-技术栈与架构.md:194,245-246`；`22-sands-of-rust:src/field.rs:40-61`（反例） | 2–3 人日；风险低 |

**Should（M4–M8 逐步补齐）**

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| S1 | 粗格空气/压力场（Phase 2） | 64×64 粗格（16×16 瓦片），4 float/格，双缓冲，每 2 tick 一次五段式；只驱动烟/火偏置/蒸汽爆炸，不驱动单位 | `20-powder-toy:src/simulation/Air.cpp:260-330`；`21-sandspiel:js/glsl/velocityOut.glsl:8-15` | 5–8 人日；风险中（调参与尺度换算） |
| S2 | 活跃块内热扩散 | 4 邻双缓冲显式扩散，每 4 tick 一次，系数 ≤ 0.25；只对活跃块；接 `HeatSources` | `02-gaia-maker:src/planet/heat_transfer.rs:50-102` | 2–3 人日；风险低 |
| S3 | 元素层数据视图与单点面板 | 调试覆盖层：元素 id 着色 + 单格 `Sample{kind,aux,temp_cx10,temp,water,fire}` 读数 | `20-powder-toy:GetSample`；`05-stella-dei` 数据视图 | 1–2 人日；风险低 |
| S4 | Mod 钩子 | 元素表/反应表支持外部 RON 覆盖（同名覆盖 + 加载期校验）；脚本钩子只留低频事件 | `13-widelands` 数据/行为分离；`31-neomodloader` 资产覆盖 | 3–5 人日；风险中（安全/校验） |
| S5 | 存档分区与版本迁移 | 元素层作为独立存档分区（版本号 + 块级存在位图 + 稀疏块）；读档重建活跃块集合；RNG 状态入档 | `20-powder-toy:SnapshotDelta.cpp:5-30`；`12-mindustry` revision JSON | 3–4 人日；风险中（跨版本） |

**Nice（按玩法需求触发）**

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| N1 | GPU 视觉层（烟/光/热浪） | 只读元素层/场，WebGPU compute 或 Bevy 着色器；不回写权威 | `22-sands-of-rust:shaders/compute.frag:46-122`；`21-sandspiel:js/fluid.js:544-868` | 8–12 人日；风险高（跨平台） |
| N2 | 房间级大气（基地/地下城） | BFS 房间泛洪 + 房间级气体字典 + 房间对传热；修正 Porcupine 的拆分/守恒缺陷 | `10-project-porcupine:RoomManager.cs:456-475` | 6–10 人日；风险中 |
| N3 | 落沙像素小游戏模式 | 独立 crate + WebGPU compute + 整数纹理；与主世界存档隔离 | `20-powder-toy` 全链路；`22-sands-of-rust` | 10+ 人日；风险高 |
| N4 | 可编程元素（Lua/脚本） | 只暴露属性覆盖与低频钩子；热路径不进 VM | `20-powder-toy:LuaElements.cpp:403-470`；`13-widelands` | 5–8 人日；风险中 |

### 《新世界盒》19 章《元素网格物理》最小可行设计（MVP）

**定位**：04 章已定义“火/水/温度/湿度/季节”的**权威世界事实**（每格 `temp i8`、`water u8`、`state u8`、`Burns`、`HeatSources`，16 B/格已满）。19 章不重复这些字段，只定义**“可流动/可扩散/可反应的覆盖物质层”**（熔岩、油、酸、毒气、烟、蒸汽、沙/泥、灰、冰、魔力/腐化）及其规则、反应表、调度与预算。

**数据结构（建议）**

```rust
pub const ELEM_CHUNK: usize = 32;            // 与 Chunk 对齐：1024 格
#[repr(C)]
pub struct ElemChunk {                       // 持久部分 4096 B（R0 C-01/W-02，INV-07：size_of == 4096）
    pub kind: [u8; 1024],                    // 0 = Empty；ElemKind（v1 24 种，u8）
    pub aux: [u8; 1024],                     // 生命/朝向/颜色变体/元素私有标志（元素表声明）
    pub temp_cx10: [i16; 1024],              // 元素温度，0.1 °C
}
pub struct ElemChunkRt {                     // 瞬态运行态：每 tick 重建，不入档、不入每格预算
    pub moved: [u64; 16],                    // 128 B：1024 位写戳/去重位图
    pub present: [u64; 16],                  // 1024 位：本块非空位图（快速跳过/迭代）
    pub active: bool,                        // 与 Chunk.active 同步
}
pub struct ElemLayer {
    pub chunks: BTreeMap<ChunkIdx, ElemChunk>,      // 稀疏：无元素块不占内存
    pub rt: BTreeMap<ChunkIdx, ElemChunkRt>,        // 瞬态；读档/重建时清零
}
```

- 内存：1024² 地图 = 1024 区块；全活跃 1024 × 4 KiB = 4 MiB（另瞬态 `moved` 128 B/块 × 活跃块，全活跃 128 KiB）；典型（< 5% 活跃）< 0.2 MiB。远低于 512 MiB 预算。`ElemChunk` 持久部分不含状态/写戳字段；写戳/去重由 `moved` 位图承担（每 tick 重建，不入档、不入每格预算）。
- 元素表（10 种 MVP）：`Lava`（高温、慢流、遇水成石/蒸汽）、`Oil`（可燃、浮水）、`Acid`（腐蚀地形/生物、有限寿命）、`PoisonGas`（扩散、伤生物）、`Smoke`（上升、衰减）、`Steam`（上升、冷凝成水）、`Sand/Mud`（粉末、可被水冲）、`Ash`（沉积、肥力）、`Ice`（冻结水面、融化成水）、`Mana/Corruption`（扩散、改变植被/生物，可 Mod 扩展）。
- 阶段顺序（每 tick）：① 元素层 `Transition`（温度/压力阈值相变，读 04 章 `temp` 与可选粗格压力）；② `React`（反应表）；③ `Move`（粉末/液体/气体，按 `p=v/40` 减速门）；④ 写回 `Burns`/`HeatSources`/`water` 的接口（例如熔岩使 `water>0` 格转 `Steam` 并减水深）。
- 与 04 章边界：火仍由 04 章 `Burns` 管理（每 tick），元素层只通过反应表“被点燃/助燃/灭火”；水仍由 04 章 `water` 水深管理，元素层只处理“覆盖在陆地上的油/酸/熔岩/沙”和“水面上的油膜/冰盖”（可选 `aux` 标志）。
- 复杂度目标：活跃元素块 ≤ 64（6.5 万格）× 50 运算 = 3.3×10⁶ 次/步，单线程 < 2 ms（估算，需基准验证）；若活跃块更多，用 16×16 子块位图（`present` 已给 1024 位）只遍历非空子块。
- 验收用例（M5 黄金测试）：① 熔岩遇水 → 石 + 蒸汽 + 水量减少；② 油浮水、点燃后蔓延并生成烟；③ 酸腐蚀沙/木并在寿命尽后消失；④ 毒气在活跃块内扩散、被风吹偏置；⑤ 同种子 2000 tick 两次状态哈希一致；⑥ 单线程 vs 8 线程（渲染/后台）状态哈希一致；⑦ 活跃块休眠后元素静止、唤醒后继续；⑧ 元素层存档往返后逐字节一致。

**扩展路线（M1→M5）**

- **M1（MVP）**：元素层 + 10 元素 + 相变/反应表 + 活跃块分频 + 无头测试。目标：熔岩/油/酸/毒气/烟可用，火/水仍走 04 章。
- **M2（Phase 2）**：粗格空气/压力场（64×64）+ 活跃块热扩散；蒸汽爆炸、烟受风、火借风势；数据视图/单点面板。
- **M3（数据驱动）**：元素表/反应表外置 RON + 加载期校验 + Mod 覆盖；脚本钩子（低频）。
- **M4（表现）**：GPU 视觉层（烟/光/热浪）只读；可选落沙像素小游戏独立模式。
- **M5（玩法纵深）**：房间级大气（基地/地下城）、可编程元素、跨区块元素流（河流搬运油/毒）。

## 证据锚点汇总

> 以下 50 条均已回读 `repos/<id>/` 对应文件核验（行号基于本仓库快照）。

| # | 锚点 `project_id:path:line` | 符号/机制 | 核验要点 |
|---:|---|---|---|
| 1 | `20-powder-toy:src/SimulationConfig.h:10-23` | `CELL/CELLS/RES/NPART` | CELL=4、CELLS=153×96、RES=612×384、NPART=235,008 |
| 2 | `20-powder-toy:src/simulation/Simulation.cpp:3727-3758` | `Simulation::BeforeSim` | 空气→环境热→引力→计数→pmap 重建的固定顺序 |
| 3 | `20-powder-toy:src/simulation/Simulation.cpp:2292-2409` | `UpdateParticles` | 逐粒子七阶段；相变后本帧不再移动 |
| 4 | `20-powder-toy:src/simulation/Simulation.cpp:2411-2506` | `TransitionPhase` | 热传导概率门、空气交换 `alpha=min(0.04,0.4*hc)`、8 邻域等温化 |
| 5 | `20-powder-toy:src/simulation/Simulation.cpp:2508-2517` | 压力修正沸点 | `ctemph -= 2.0f*pv`、`ctempl -= 2.0f*pv` |
| 6 | `20-powder-toy:src/simulation/Simulation.cpp:2864-3345` | `MovementPhase` | 粉末/液体滑移、液体铺展 `rt=30/10`、能量分支 |
| 7 | `20-powder-toy:src/simulation/Simulation.cpp:1104-1188` | `eval_move` | `can_move[pt][dest]` 四值编码（0 阻挡/1 交换/2 共存/3 精算） |
| 8 | `20-powder-toy:src/simulation/Simulation.cpp:2139-2253` | `PlanMove` | `ISTP=2` 子步、`MAX_VELOCITY=1e4`、防穿墙 |
| 9 | `20-powder-toy:src/simulation/Simulation.cpp:3443-3618` | `SimulateGoL` | 每格 5×u32 位打包邻域计数、多数决出生 |
| 10 | `20-powder-toy:src/simulation/Simulation.cpp:692-762` | `flood_water` | 每次 `new char[235008]` 的性能陷阱 |
| 11 | `20-powder-toy:src/simulation/Air.cpp:260-330` | `Air::update_air` | 边界松弛、散度→压力、梯度→速度 |
| 12 | `20-powder-toy:src/simulation/Air.cpp:79-253` | `Air::update_airh` | 环境热扩散 + Boussinesq 浮力对流 |
| 13 | `20-powder-toy:src/simulation/Element.h:40-46` | `Element` 属性 | `Weight/HeatConduct/HeatCapacity/Properties` |
| 14 | `20-powder-toy:src/simulation/elements/WATR.cpp:30-46` | `WATR` 阈值 | HeatConduct=29；273.15→ICEI、373→WTRV |
| 15 | `20-powder-toy:src/simulation/elements/FIRE.cpp:304-318` | 点燃概率门 | `chance(Flammable + pv*10, 1000)` |
| 16 | `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-30` | `HunkVector` | 定长字段连续差异段、变长字段单独处理 |
| 17 | `20-powder-toy:src/common/tpt-rand.cpp:10-24` | `RNG::next` | xorshift 类 PRNG，状态可存快照 |
| 18 | `20-powder-toy:src/simulation/gravity/Fft.cpp:102-251` | `GravityImpl` | FFT 2× 填充、工作线程延迟一帧、`memcmp` 复用 |
| 19 | `21-sandspiel:crate/src/lib.rs:28-36` | `Cell` | 4 字节 `{species,ra,rb,clock}` |
| 20 | `21-sandspiel:crate/src/lib.rs:94-108` | `SandApi::set` | 写入置 `clock=generation+1`；越界写丢弃 |
| 21 | `21-sandspiel:crate/src/lib.rs:180-231` | `Universe::tick` | 风送遍→`generation+1`→规则遍（奇偶翻转 x）→`generation+1` |
| 22 | `21-sandspiel:crate/src/lib.rs:352-439` | `blow_wind`/`update_cell` | 风阈值表、写戳跳过、`get` 越界返回 Wall |
| 23 | `21-sandspiel:crate/src/species.rs:167-282` | `update_water` | `ra` 极性 + `rb` 滑移惯性 3/6 + opinion 传播 |
| 24 | `21-sandspiel:crate/src/species.rs:370-413` | `update_gas` | `rb` 分子数分裂/合并（1..5） |
| 25 | `21-sandspiel:crate/src/species.rs:591-630` | `update_fire` | `ra` 寿命、`set_fluid{dy:150,p:1,d:120}` |
| 26 | `21-sandspiel:crate/src/species.rs:680-754` | `update_wood` | `rb` 燃烧倒计时 90、每 4 tick 生火、遇水淬灭 |
| 27 | `21-sandspiel:crate/src/species.rs:1218-1294` | `update_mite` | 网格内小状态机（walk→hop→fall） |
| 28 | `21-sandspiel:js/glsl/velocityOut.glsl:8-15` | 风/压编码 | `clamp(±250)/500 + 0.5` → RGBA8 |
| 29 | `21-sandspiel:js/glsl/gradientSubtract.glsl:24-38` | 风源与边界 | `velocity.yx += wind*-25`；Wall/Cloner 零速，其余 0.95 阻尼 |
| 30 | `21-sandspiel:js/fluid.js:544-868` | `fluid.update` | 13 步管线（压力 25 次 Jacobi、curl 15、耗散 0.98/0.99） |
| 31 | `22-sands-of-rust:src/rules.rs:14-61` | `with_symmetry`/`Rules::new` | 9 条沙规则 + Y 镜像 = 18 条 |
| 32 | `22-sands-of-rust:shaders/compute.frag:46-122` | `gridIndex`/`timedGridIndex` | 2×2 块四角 `gid` 与四相位置换 |
| 33 | `22-sands-of-rust:shaders/compute.frag:189-226` | `gravityBlackMagic` | `pattern == nh` 扫描、取结果列、上限 512 常量循环 |
| 34 | `22-sands-of-rust:src/field.rs:40-61` | CPU `grid_idx` | CPU 两相位，与 GPU 四相位已漂移 |
| 35 | `22-sands-of-rust:src/cell.rs:29-48` | `pack_rgba`/调色板 | `(idx+0.5)/n` 一值两用 |
| 36 | `24-alien:source/Engine/Impl/Kernels/ObjectProcessor.cuh:245-262` | SPH 压力 | `cellPressure = objectDensity`（上一帧密度） |
| 37 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83-105` | `launchTimestepKernels` | 固定内核顺序；`tick%3` 角力/内摩擦/刚性 |
| 38 | `24-alien:source/Engine/Impl/Kernels/Entities.cuh:664-700` | `Object` | `alignas(32)`、`connections[6]`、u64 `id` |
| 39 | `24-alien:source/Engine/Impl/SimulationKernelsService.cuh:14-24` | `CudaGraphConfig` | 离散配置作 CUDA Graph 缓存键 |
| 40 | `01-ashfolk:src/simulation/nature/fire.ts:177-194` | `#refreshWind` | `exp(strength*1.6*influence*alignment)` 风因子 |
| 41 | `01-ashfolk:src/simulation/nature/fire.ts:304-331` | `#spreadHeat` | 坡度因子 `clamp(exp(1.5*slopeInfluence*rise),0.4,3)` |
| 42 | `01-ashfolk:src/simulation/nature/surface.ts:8-24` | `ROWS_PER_TICK` | 每 tick 32 行；`SEGMENT_CELLS=32` |
| 43 | `01-ashfolk:src/world/cell-set.ts:1-40` | `CellSet` | 紧凑 `Int32Array` + `Uint8Array` 成员位 + `retain` |
| 44 | `05-stella-dei:src/simulation/planet.zig:702-714` | `computeHeatCapacity` | 地 700/水 4184/冰 2093 按水量指数混合 |
| 45 | `05-stella-dei:src/simulation/planet.zig:773-794` | 邻居热传导 | 只 `dT<0`；用邻居热容（假设同材质） |
| 46 | `05-stella-dei:src/simulation/planet.zig:951-1005` | `simulateWater` | 沸腾/蒸发/径流份额稳定性钳制 |
| 47 | `05-stella-dei:src/simulation/planet.zig:1249-1282` | Tetens LUT | comptime 预计算饱和蒸气压表 |
| 48 | `02-gaia-maker:src/planet/heat_transfer.rs:50-102` | EBM 温度 | 6 次子迭代双缓冲、`T_new=(C·T+…)/C` |
| 49 | `02-gaia-maker:src/planet/water.rs:74-112` | 水汽迭代 | 4 次子迭代双缓冲、海洋/建筑/四邻扩散 |
| 50 | `02-gaia-maker:src/planet/mod.rs:134-152` | `Planet::advance` | 12 阶段固定顺序 |
| 51 | `10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:92-120` | `CreateGas`/`DestroyGas` | 气体字典 + `ThermalEnergy`；销毁用变化中 `TotalGas` 有缺陷 |
| 52 | `10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228-253` | `UpdateTemperature` | `k·ΔT·√P1·√P2·dt` 房间对传热 |
| 53 | `10-project-porcupine:Assets/Scripts/Models/Area/RoomManager.cs:456-475` | `ActualFloodFill` | 四邻+垂直邻 BFS、`RoomEnclosure` 阻断 |
| 54 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40` | `ProcessCell` | 归档后按四方向 `CompareExchange` 扩散 |
| 55 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117-127` | `Archive` | 每瓦片 `new GasMixture` 占 1/5 耗时 |
| 56 | `14-space-station-14:Content.Shared/Atmos/GasMixture.cs:18-56` | `GasMixture` | `Moles[]`、`TotalMoles` SIMD、`P=ΣnRT/V` |
| 57 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640` | `UpdateProcessing` | 跨帧状态机 + 时间片预算 |
| 58 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:29-60` | `EqualizePressureInZone` | 摩尔差阈值 + 预分配数组 BFS |
| 59 | `09-goblin-camp:Source/Eden/Map.cpp:510-535` | `CalculateFlow` | 河道优先队列 BFS + 八邻最低 + 随机水格方向 |
| 60 | `09-goblin-camp:Source/Mechanism/Water.cpp:70-100` | `WaterNode::Update` | 邻域平均深度扩散、1/100 蒸发、河床回灌 |
| 61 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-75` | `process_tile_waterflow` | 单格水量平衡入口 |
| 62 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-310` | 蒸发规则 | `<6000` 才蒸发；按高差分配给低邻居 |
| 63 | `23-thrive:src/microbe_stage/CompoundCloudPlane.cs:916-935` | `PartialDiffuse` | 五点扩散 `d=delta*0.007`、双缓冲 `OldDensity` |
| 64 | `23-thrive:src/microbe_stage/CompoundCloudPlane.cs:1156-1175` | `PartialAdvect` | 按行切片并行、速度场平流 + 衰减 |
| 65 | `18-cataclysm-dda:src/scent_map.cpp:169-190` | `scent_map::update` | 玩家不动 1000 回合停更；无风平流 |
| 66 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-980` | `GetLocalRandomInt` | `(Seed, 经纬度, 日期, offset)` 位置哈希 |
| 67 | `26-worldengine:worldengine/simulations/temperature.py:57-75` | 温度生成 | 轨道/倾角高斯 + 纬度插值（离线管线） |
| 68 | `12-mindustry:core/src/mindustry/world/Tile.java:240-260` | `Tile.setBlock` | `preChanged()`/`changeBuild` 双事件入口 |
| 69 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-120` | `SIMULATED_TICK_SKIP` | 错峰 10 tick + 累计 dt 缓冲 |
| 70 | `08-dwarfcorp:DwarfCorp/World/Voxels/VoxelData.cs:12-41` | 体素位打包 | 16³ 区块每体素 5 字节（REPORT 锚点） |

## 覆盖缺口与置信度

- **已覆盖**：`20-powder-toy`（模拟核心、空气、热、相变、粒子池、快照、线程模型）、`21-sandspiel`（Cell/写戳/17 规则/GPU 流体/PNG 存档）、`22-sands-of-rust`（BCA/四相位/规则纹理/CPU 参考）、`24-alien`（SPH/内核顺序/CUDA Graph/对象布局）、`01-ashfolk`（火/地表/活跃集）、`05-stella-dei`（热/水/风/双缓冲）、`02-gaia-maker`（EBM/水汽/阶段）、`10-project-porcupine`（房间/气体/温度）、`14-space-station-14`（LINDA/Monstermos/GasMixture/预算）、`09-goblin-camp`（flow/水/火）、`04-songs-of-foss`（水量平衡/蒸发）、`23-thrive`（化合物云）、`18-cataclysm-dda`（气味场）、`03-worlds`（位置哈希）、`26-worldengine`（离线温度）、`12-mindustry`（Tile 双事件）、`16-veloren`（错峰 dt）、`08-dwarfcorp`（体素打包）。
- **仅从 SUMMARY/REPORT 片段引用、未逐行回读源码的锚点**：`08-dwarfcorp` 体素位打包、`13-widelands` 时间轮、`w02-stella-dei-itch`、`w01-gleba-itch`、`25-fantasy-map-generator`；它们在文中只作旁证，不作为裁决依据。
- **未充分覆盖**：`20-powder-toy` 约 180 个元素实现文件只抽样（WATR/FIRE）；`21-sandspiel` 的 `DEEP_DIVE_PLATFORM` 与后端只读摘要；`24-alien` 的 `MutationProcessor`/着色器未读；`22-sands-of-rust` 的 `glsmrs` 外部依赖不可见；`05-stella-dei` 的并行竞争为代码级 `[推断]`（未运行复现，回应 `Q02`）。
- **需后续核验**：① 《新世界盒》元素层在 1024²、64 活跃块下的实测单步耗时（本文为算术估算）；② 粗格空气场 64×64 的调参与视觉收益；③ 元素层与 04 章 `Burns`/`water` 的边界在极端场景（全图着火/洪水）下的耦合成本；④ `Q12`/`Q13` 的运行时验证（`22` 的 `timeStep mod 4` 失真、`21` 的 RG16F 错配在真实浏览器中的表现）。
- **置信度**：高（核心结论均有 2 个以上项目源码级锚点；裁决路线与 02/04 章已锁定约束一致）。

## 详实附录索引

- 本专题 Agent Note：[`notes/implemented/architecture/2026-12-17-theme-03-cellular-automata-grid-physics.md`](notes/implemented/architecture/2026-12-17-theme-03-cellular-automata-grid-physics.md)（Status: implemented；首选路线、备选对手、后果与重访信号）。
- 证据深读（均已回读片段并引用）：
  - `reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md`（§1 模拟核心、BeforeSim 13 步、UpdateParticles 七阶段、无奇偶扫描的澄清）
  - `reports/20-powder-toy/REPORT.md`（§3 空气/热/元素/反应/GoL、§6 数据结构、§8 线程与预算、§12 避坑）
  - `reports/20-powder-toy/APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`
  - `reports/21-sandspiel/DEEP_DIVE_ELEMENTS.md`（19 元素规则速查）、`DEEP_DIVE_FLUID.md`（13 步流体管线与常量）、`DEEP_DIVE_PLATFORM.md`
  - `reports/21-sandspiel/REPORT.md`（§2 tick、§3 规则、§6 数据结构、§8 性能、§12 避坑）、`APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`
  - `reports/22-sands-of-rust/REPORT.md`（§3 BCA、§8 性能/确定性）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/24-alien/REPORT.md`（§3 内核顺序、§8 物理）、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/05-stella-dei/DEEP_DIVE_climate_grid_simd.md` 与 `_SUMMARY.md`（网格/SIMD/双缓冲/竞争/避坑）
  - `reports/02-gaia-maker/DEEP_DIVE_climate_civ_engine.md` 与 `_SUMMARY.md`（EBM/水汽/碳循环）
  - `reports/10-project-porcupine/DEEP_DIVE_gas_temp_power_lua.md` 与 `_SUMMARY.md`（房间/气体/温度缺陷清单）
  - `reports/14-space-station-14/REPORT.md`（§3.3 大气）、`reports/01-ashfolk/REPORT.md`（§3.4 地表/火）、`reports/09-goblin-camp/REPORT.md`（§3.3 flow/水/火）、`reports/04-songs-of-foss/REPORT.md`（§3.4 水文）、`reports/23-thrive/REPORT.md`（§3.4 化合物云）、`reports/18-cataclysm-dda/REPORT.md`（§3.6 气味场）。
- 蓝图约束：`从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md`（16 B/格、`Chunk` 32×32、RNG 流、CI 回放）、`04-气候与生态.md`（火/水/温度/活跃块三档）、`13-性能工程与基准.md`（4 ms/步预算表）。
- 术语：`synthesis/TERMINOLOGY_GLOSSARY.md`（T73–T86 元胞物理、T54/T56/T77/T82/T83/T85/T86 等）。
- 冲突预扫描：`synthesis/CONFLICT_PRESCAN.md`（G05、G15、G14、G16；Q02、Q12、Q13）。
