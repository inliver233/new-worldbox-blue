# 第 02 册：底层世界：网格、元胞物理、地形、水文与气候

> 分册定位：把「种子 → 网格 → 地形/水文/气候/群系 → 运行期慢演化 → 元素覆盖层物理 → 表现边界」这条底层链路写成可开工的教材。主要来源：专题 01/02/03/18/19（含 01 附录），蓝图研究 `research-worldgen-climate-gridphysics.md`、`art-baseline-research.md`、`research-weather-disaster-powers.md`、`ext-research-sim-foundations.md`，实测 `PERF_BUDGET.md` v1.1（EV-P01…P35）与上游 `prototype-results.md`，草案 03/04/13（只读），契约 `CONTRACTS-R0.md` v0.3.1（2026-12-18，M-09 批量裁决勘误，本册字段/`SystemId`/阶段/分频/crate/存档段号/预算的唯一权威；`DECISIONS-BASELINE.md` §4 仅索引）。全部裁决与 `CONFLICT_ADJUDICATION.md` 的 A-01…A-03、D-01/D-02/D-07/D-08/D-10、§F 及 `SHARED_CONTEXT.md` §5–§8 保持一致。
>
> 引用与状态戳约定：契约引用统一写 `〔R0:C-0x/…〕` 行号格式（`〔R0:C-01/H-03〕`）；前作数字用六档强制戳（`【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`，DR-04）；原型数字按 `synthesis/blueprint/PERF_BUDGET.md` v1.1 统一写 `【原型实测·开发机】` 并带 EV-P 编号（EV-P01…EV-P35：sim-core EV-P01–P16、render-demo EV-P17–P24、script-bench EV-P25–P28、content-schema EV-P29–P32、pixelfx EV-P33–P35；上游原始数据见 `prototype-results.md`；六档前作戳不适用于本项目原型）；未实测的预算写 `[推断]`/`[待实测]`（如 GAP-P15）。锚点格式统一为 `project_id:path:line`。

## 本册导读

底层世界要回答八个问题，本册逐节给出结论、数据结构、伪代码、锚点与验证项：

1. **网格与内存**：地图多大、每格多少字节、哪些字段常驻、哪些稀疏/派生？（§1、§2）
2. **怎么生成**：从种子到可玩世界的固定管线、子种子、确定性边界与失败回滚？（§3）
3. **地形与水**：侵蚀、填洼、汇流、河湖分级、`flow_dir` 位打包；玩家改地形后如何有界重算？（§4）
4. **气候**：温度、风、雨影、湿度、粗格气候与季节；哪些物理值得做、哪些是“宣称超卖”？（§5）
5. **生态底座**：群系数据表、植被功能型与演替、NPP/承载力接口、生态事件与分频？（§6）
6. **元胞物理**：元素层管什么、不管什么；更新顺序、尺度换算、反应表、热传导与相变；CPU/GPU 边界？（§7）
7. **表现与调试**：地形/覆盖层如何从权威字段投影；哪些是纯视图状态？（§8）
8. **预算与验收**：实测数字、各档预算、测试清单与 CI 门禁；旧草案 03/04/13 要改哪里；还有哪些遗留项？（§9–§11）

**不同读者的最短路径**：P0 内核实现者读 §1.2 → §2.1–2.2 → §3.1 → §4.3–4.4 → §5.1–5.3 → §6.1 → §7.1–7.4；表现层实现者读 §1.2、§8 与 §9.1；性能/测试工程师读 §1.4、§9；修订草案 03/04/13 的 R1 作者读 §10；主进程裁决者读 §11 与 `synthesis/blueprint/INBOX.md` 的 vol-02 条目。宏观生态演化见第 04 册，调度/实体/AI 见第 03 册，ECS/并行/GPU 通论见第 05 册，存档/Mod/工具链见第 06 册。

## 执行摘要（≤800 字）

本册回答“世界底层如何被表示、生成、改造与演化”。一句话结论：**1024² 方形瓦片 + 32×32 区块；16 B 热层 `TerrainBase` + 稀疏暖层（`EcoDynamic` 64×64、`ElemChunk` 32×32）+ 冷层/派生；生成期一次求解的固定步表管线（冻结子种子）+ 轻物理气候 + 数据表群系 + 优先填洼与汇流；运行期只读 + 慢弛豫 + 有界 `rehydro`；元胞物理只做稀疏元素覆盖层；CPU 权威、GPU 仅视觉。** 契约一律以 `CONTRACTS-R0.md` v0.3.1 为唯一权威（引用写 `〔R0:…〕`，`DECISIONS-BASELINE §4` 仅索引）。

关键口径：① 〔R0:C-01〕16 B 热层 12 字段零填充（`biome 0`、`resource 1`、`elev 2–3`、…、`owner 12–15`），`state` 为火/冰唯一权威（`state[1:0]` 火、`[3:2]` 冰、`[7:4]` 演替 `stage`），`flags` 去火/冰位，`flow_dir` 低 5 位河流等级（`level=0` 无下游、方向清零），`shadow`/`river_flow` 派生；② 〔R0:C-01/W-02〕`ElemChunk` 4.125 B/格（4 B 持久 `kind/aux/temp_cx10` + 128 B 瞬态 `moved`，无 `present`），活跃 32×32 块稀疏分配，火/水仍以 `Burns`/`water` 为权威；③ A-03 尺度换算 `p = v(m/s)/40`；④ 〔R0:C-04/GATE-03〕`DetL1` 同构建/平台/种子/命令/线程数逐字节一致（1T vs 8T 同哈希为门禁子项），`DetL2` 跨平台生成，`DetL3` 全定点仅热点（确定性分级统一写 `DetL1/DetL2/DetL3`，旧称 L1/L2/L3 仅作别名）；⑤ D-07/M-02 群系“后者覆盖”（`priority` 升序、兜底 `rocky-wasteland`/`meadow` 置首 `priority=0`、命中继续、后匹配覆盖前者；校验可达性/唯一 priority/遮蔽报告）；⑥ D-08 轻物理 + 数据表（26 无雨影、05 温室量纲错 10⁹、02 无风带/洋流）；⑦ 〔R0:R0-DEC-09〕预算 1024² 常规 2.32 ms / 峰值 4.00 ms：2a 0.30/0.60、2b 0.25/0.50（合 0.55/1.10，旧 PB 九行 deprecated）、Planning 峰值 0.80=4u 0.30+4p 0.50（常规 0.50=0.20+0.30）、PathQueue 1.0 ms 为峰值上限/硬守卫；实测 1024² 全图 CA 1.79 ms/tick（EV-P01）、脏块 0.080–0.982 ms、8 线程 4.65–5.25×（EV-P05），带 `【原型实测·开发机】` 戳。

首要动作：按 R0 v0.3.1 落 `TerrainBase`/`ElemChunk` 与 `SystemId`；落盘 `worldgen.ron / climate.ron / biomes.ron / ecology.ron / gridphysics.ron / reactions.ron`；实现 17 步管线与阶段热图/金值；统一 `sweep_line` 与 `WorldMap::edit + rehydro`；实现稀疏元素层与固定工作量预算；渲染/覆盖层只读快照。遗留 6 项（实测缺口与参数）见 §11，无阻塞性开放冲突。

## 1. 全局约束：常量、每格注册表与确定性口径

### 1.1 常量表（所有章节唯一来源，进 `00` 常量表与 `data_hash`）

| 常量 | 值 | 说明/来源 |
|---|---|---|
| 格距 | 1 格 = 4 m | DR-05 沿用；1 格/tick = 40 m/s，是所有扩散概率换算的分母 |
| 逻辑刻率 | 10 tick/s（1×）；1 tick = 0.1 s | DR-05；倍速 = 每真实秒多跑 tick，不把 dt 乘倍率 |
| 年/季/月/日 | 1 年 = 400 tick；1 季 = 100 tick；月 = 40 tick（账期/经济周期，非季节）；`DAY_TICKS = 240`（日相位，仅光照/HUD，与年不要求整除） | 〔R0:C-04/TIME-01〕〔R0:C-02/STAGE〕；DR-05；四季各 100 tick |
| 时间轮 | 4096 桶（覆盖 4096 tick = 10.24 游戏年）＋溢出表；到期项在阶段 1 `Command` 的 `pop_due` 取出 | 〔R0:C-02/WHEEL-01〕（v0.2 冻结；1024 桶口径作废）；桶数组不存档，由段 16C `ScheduledOp` 重建 |
| 世界规模 | 默认 1024²（1,048,576 格）；低配 512²；大图 2048²；压力档 2048² | 〔R0:C-04/TIER-01…04〕；草案 13 预算表；`SHARED_CONTEXT` §5 Q6 |
| 人口口径 | 512²：≤500 具名 + 5,000 统计群体（单位）；1024²：≤2,000 具名 + 20,000 统计群体；2048²：≤8,000 具名 + 80,000 统计群体；压力档 2048²：≤20,000 具名 + 200,000 抽象人口（仅本档，HUD 显式标注） | 〔R0:C-04/TIER-01…04〕；“统计群体（单位）”与压力档“抽象人口”不混用，默认档不称“抽象乡民” |
| 区块 | `CHUNK = 32`（1024 格/块）；逻辑区 64×64（2×2 块）；`EcoDynamic` 按 64×64 懒分配；元素块 32×32 | 〔R0:C-01/K-01…K-03〕；专题 01/02/18；蓝图研究 §1.1.3 |
| 粗格气候 | `C = clamp(size/4, 128, 256)`：512²→128²、1024²→256²、2048²→256²（1/64） | 〔R0:C-02/SYS-0017〕〔R0:C-04/MEM-01…03〕；`04-songs-of-foss:sote/game/entities/world.lua:95`（`climate_grid_size = 256`） |
| 高程单位 | `elev: i16` 分米（dm），海平面 0；水深 `water: u8` 分米 | 〔R0:C-01/H-03/H-04〕；草案 03 §2.1；`elev_dm/10` 为米 |
| 温度 | `temp: i8` 摄氏基准温度（不含季节/局部热源） | 〔R0:C-01/H-06〕；蓝图研究 §1.1.2、§3.1 |
| 雨影/湿度 | `moist: u8` 0–255 权威值；`shadow: i8` 派生不落盘 | 〔R0:C-01/H-05、C-01/D-01〕；A-01、D-01；蓝图研究 §3.3 |
| 河网 | `flow_dir`：高 3 位方向 0–7（E,SE,S,SW,W,NW,N,NE），低 5 位 `min(31, ilog2(flux))`；`level=0` 无下游且方向位清零 | 〔R0:C-01/H-10、H-10A〕；A-01、D-01；专题 01 冲突 3 |
| 河分级阈值 | `T = clamp(land/300, 64, 4096)`；`RiverClass = None / Creek(<3T) / Trunk(<9T) / Great(<27T) / Mega`（由 `river_class(flow_dir, gen_t)` 派生） | 〔R0:C-01/H-10A〕；蓝图研究 §1.3.1；1024² land≈55 万时 T≈1833，`ilog2(T)=10` |
| 季节 | 春 0 tick/+0℃/flow 1200‰；夏 100/+7/800；秋 200/−3/1000；冬 300/−12/600；季节边界 100 tick | 〔R0:C-02/SYS-0074〕；蓝图研究 §5.2；草案 04 §1.1 |
| 生成版本 | `gen_version: u32` + 冻结子种子槽表（32 槽，16 已用；`StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot, Tick(0), GEN_STAGE_SALT)`） | 〔R0:C-02/SYS-0001、HASH-01〕；`26-worldengine:worldengine/generation.py:218-233` |
| 对照种子 | 135 / 136 / 3271（1024²），仅复现命名，不作验收阈值 | DR-05 |

### 1.2 分层字段注册表：16 B 热层 + 暖层 + 冷层 + 派生（唯一权威：〔R0:C-01〕）

**总则（〔R0:C-01/K-01…K-07、INV-01…09〕）**：每格常驻、参与裁决、入档且入 `world_hash` 的“热层” `TerrainBase` 固定 16 B（`C-01/K-04`）；其余字段按“稀疏/可重算/粗格”分入暖层 `C-01/W-*`、冷层/派生层 `C-01/D-*`。热层字段只在 `wb_world::chunk` 定义一次（`C-01/K-05`），其他 crate/章只引用本表行号；`CONTRACTS-R0.md` v0.3.1 是字段/偏移/位域的唯一权威，`DECISIONS-BASELINE.md` §4 仅为索引。任何新增每格字段先改 R0 C-01 并走契约变更流程（§5.3），不得在本册另起偏移。

**热层 `TerrainBase`（16 B/格，零填充、自然对齐，v0.3.1 唯一偏移）**——`biome` 在偏移 0、`owner u32` 在偏移 12–15；`#[repr(C)]` 恰好 16 B、无隐式 padding（`size_of == 16`、`align_of == 4`、`offset_of!` 断言见 `C-01/INV-01`）：

| R0 行 | 偏移 | 字段 | 类型 | 字节 | 语义（权威口径） | 唯一权威写入者 / 读出者 |
|---|---|---:|---|---:|---|---|
| `C-01/H-01` | 0 | `biome` | `u8` | 1 | `BiomeId`（0–25；生成/编辑后必须有效） | worldgen/rehydro、`WorldMap::edit`；渲染/生态/寻路 |
| `C-01/H-02` | 1 | `resource` | `u8` | 1 | 高 4 位资源码（0=None,1=Ore,2=Coal,3=Gem,4=Oil,5=Fish,6=Clay,7=Stone,8=Gravel,9=Peat,10=WildCrop,11–15 预留；见 `H-02A`）、低 4 位丰度 0–15 等级 | worldgen、`edit`（开采/消耗）；AI/Job、结算 |
| `C-01/H-03` | 2–3 | `elev` | `i16` | 2 | 床面高程，分米，海平面＝0（−32768..32767 dm） | worldgen/rehydro、`edit`；渲染/水文/气候/寻路 |
| `C-01/H-04` | 4 | `water` | `u8` | 1 | 基准水深（dm，0＝陆；>0 为水体，淡水靠 `flags.FRESH`）；**水的唯一权威** | worldgen/rehydro、`edit`（漫水/抽水/填海）；元素层经桥接加/减 |
| `C-01/H-05` | 5 | `moist` | `u8` | 1 | 权威湿度 0–255；不存季节瞬态 | worldgen、`climate`/`WEATHER`（只改此字段）；生态/火险/农业 |
| `C-01/H-06` | 6 | `temp` | `i8` | 1 | **基准温度** °C（不含季节摆动/局部热源）；运行时有效温度＝`ClimateGrid` 季节项＋`lapse`＋局部项，不写回此字段 | worldgen（唯一基准）；运行期只读 |
| `C-01/H-07` | 7 | `veg` | `u8` | 1 | 植被量/草被 0–255（非树植被） | worldgen、`ecology`/`edit`；火燃料/放牧/渲染 |
| `C-01/H-08` | 8 | `tree` | `u8` | 1 | 树高（米，0＝无树，上限 255） | worldgen、`ecology`/`edit`；渲染/伐木/火 |
| `C-01/H-09` | 9 | `flags` | `u8` | 1 | 位域 `C-01/FLAG-00…07`：bit0 `FRESH`、bit1 `BRACKISH`、bit2 `SNOW`、bit3 `BRIDGE`、bit4 `SPARE4`（未分配前必须 0）、bit5 `ROAD`、bit6 `LAKE_OUTLET`、bit7 `SPARE7`（未分配前必须 0）；**不再含火/冰位** | 按位分属（worldgen/rehydro、气候、建造、编辑）；按位掩码写 |
| `C-01/H-10` | 10 | `flow_dir` | `u8` | 1 | 高 3 位＝下游方向 0–7（`D8` 索引）；低 5 位＝河流等级 `flow_level`（0＝无下游，1–31）；**`flow_level==0` 时方向位必须为 0**；禁止 `8<<5` 编码；`river_class(flow_dir, gen_t)` 派生 `RiverClass`（`C-01/H-10A`） | worldgen/rehydro（唯一）；04/09/19、渲染调试 |
| `C-01/H-11` | 11 | `state` | `u8` | 1 | 位 1:0 `fire`（0 无/1 燃烧/2 焦土/3 保留禁用；`STATE-01`）＋位 3:2 `ice`（0 无/1 薄/2 厚/3 保留禁用；`STATE-02`）＋位 7:4 `stage`（0 稳定；1–7 退化链深度；8–15 恢复阶段；`STATE-03`）；**火/冰唯一权威** | 按位分属：`FIRE` 写 `fire`（`state.fire==1` ⇔ `Burns` 有同格条目）、`CLIMATE` 写 `ice`、`ECOLOGY` 写 `stage`；不得整字节覆盖 |
| `C-01/H-12` | 12–15 | `owner` | `u32` | 4 | 领土实际控制者 `RealmId`（0＝无主；不等于 `settlement_owner`） | `territory`/`edit`；渲染疆域/外交/战争/统计 |

合计：1+1+2+1+1+1+1+1+1+1+1+4 = **16 B**。`1024² = 16 MiB`、`2048² = 64 MiB`（`C-01/K-04`）。位域不变量（`C-01/§1.3`）：`state` 保留码 3 永不得写入；`flags.FRESH` 与 `BRACKISH` 不得同时为 1；`flags.SNOW` 不得用于推断冰厚；`state.fire==1` ⇔ `Burns` 含该格条目；`flow_level==0 → dir==0`。

```rust
// wb_world::chunk —— 每格字段唯一 owner（〔R0:C-01/K-05〕）；SoA 按列存储，行视图仅用于打包/哈希/存档
pub const CHUNK: usize = 32;
pub const CHUNK_CELLS: usize = CHUNK * CHUNK; // 1024

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TerrainBase {      // 16 B，零填充（〔R0:C-01/H-01..H-12〕唯一偏移）
    pub biome: u8,            // offset 0
    pub resource: u8,         // offset 1
    pub elev: i16,            // offset 2..3 (little-endian)
    pub water: u8,            // offset 4
    pub moist: u8,            // offset 5
    pub temp: i8,             // offset 6
    pub veg: u8,              // offset 7
    pub tree: u8,             // offset 8
    pub flags: u8,            // offset 9
    pub flow_dir: u8,         // offset 10
    pub state: u8,            // offset 11
    pub owner: u32,           // offset 12..15 (little-endian)
}
const _: () = assert!(core::mem::size_of::<TerrainBase>() == 16);
const _: () = assert!(core::mem::align_of::<TerrainBase>() == 4);
// CI 另断言 offset_of!(TerrainBase, biome)==0, resource==1, elev==2, water==4, moist==5, temp==6,
// veg==7, tree==8, flags==9, flow_dir==10, state==11, owner==12（〔R0:C-01/INV-01〕）

pub struct ChunkHot {         // 12 个 SoA 数组；16 KiB/块（〔R0:C-01/INV-02〕）
    pub biome: [u8; CHUNK_CELLS], pub resource: [u8; CHUNK_CELLS], pub elev: [i16; CHUNK_CELLS],
    pub water: [u8; CHUNK_CELLS], pub moist: [u8; CHUNK_CELLS], pub temp: [i8; CHUNK_CELLS],
    pub veg: [u8; CHUNK_CELLS], pub tree: [u8; CHUNK_CELLS], pub flags: [u8; CHUNK_CELLS],
    pub flow_dir: [u8; CHUNK_CELLS], pub state: [u8; CHUNK_CELLS], pub owner: [u32; CHUNK_CELLS],
}
pub struct ChunkWarm {        // 暖层：按需分配（〔R0:C-01/W-01…W-06〕）
    pub eco: Option<Box<EcoDynamic>>,           // 64×64 超块：grazed u8 + recover u8（+可选 aux u8，默认不分配）
    pub elem: Option<Box<ElemChunk>>,           // 32×32 区块：kind u8 + aux u8 + temp_cx10 i16（4 B/格持久）
    pub territory: Option<Box<TerritoryChunk>>, // settlement_owner u32 + dist u8（dist 派生）
}
pub struct Chunk { pub hot: ChunkHot, pub warm: ChunkWarm, pub revision: u64, pub dirty: [u64; 16], pub active: bool, pub last_tick: u64 }

pub enum Layer { Hot, Warm, Cold, Derived }
pub struct FieldDef { pub name: &'static str, pub ty: &'static str, pub bits: u16, pub bytes: u16,
    pub layer: Layer, pub adjudicates: bool, pub renders: bool, pub saved: bool, pub hashed: bool, pub owner: &'static str }
// FieldDef 表只作 03/04/12/19 的派生索引，语义与偏移以 CONTRACTS-R0 v0.3.1 C-01 为准；不得另立第二套
```

**暖层（按块懒分配、稀疏、可存档，〔R0:C-01/W-01…W-06〕）**：

| R0 行 | 层/结构 | 粒度 | 字段 | 字节/格（分配后） | 分配/回收条件 | 说明 |
|---|---|---|---|---:|---|---|
| `C-01/W-01` | `EcoDynamic` | 64×64 超块（2×2 Chunk；`(y>>6,x>>6)` 索引） | `grazed [u8;4096]`＋`recover [u8;4096]`；**可选第 3 字节 `aux [u8;4096]`（默认不分配，启用需另立子编号）** | 2（启用 aux 后 3） | 块内任一格 `grazed>0` 或 `recover>0` 或 `aux` 非空；全零且无恢复需求时可在阶段 8 `DeferredOps` 回收 | `grazed` 采食压力 0–255、每 10 tick 衰减 1（`GRAZE`，`SYS-0062`）；`recover` 剩余季度 0–255（最大 5 年＝20 季＝2000 tick 量级，按 100 tick/季）；留种成败用初值编码（成功 `years_to_mature×4`、失败 0 走 `degrade_to`）；`aux` 未启用前必须为 0 |
| `C-01/W-02` | `ElemChunk` | 32×32 区块（`(y>>5,x>>5)` 索引；`ELEM_BLOCK`） | 持久：`kind [u8;1024]`＋`aux [u8;1024]`＋`temp_cx10 [i16;1024]`；**瞬态**：`moved [u64;16]`＝128 B/块（每 tick 重建，不入档、不入每格预算） | 4（持久）+ 0.125（瞬态）= **4.125** | 块内任一格 `kind != 0`；消空后按 19 章生命周期回收 | 持久部分 4 KiB/块、`size_of::<ElemChunk>() == 4096`（`C-01/INV-07`）；**无 `present` 位图**（以 `kind==0` 跳过）；`temp_cx10` 是 0.1℃ 元素温度 `i16`（覆盖熔岩 1200℃ 等，不是 LUT 索引）；`aux` 为生命/朝向/颜色变体/元素私有标志，语义由 19 章元素表显式声明 |
| `C-01/W-03` | `TerritoryChunk` | 32×32 区块（可选） | `settlement_owner: u32`（存）＋`dist: u8`（派生重算） | 5（仅聚落占用块） | 有聚落的块 | 仅 `settlement_owner` 入档；`dist` 不入档、不入哈希 |
| `C-01/W-04` | `Burns` | 稀疏 | `BTreeMap<Cell, BurnState>`（坐标键全序） | 不按格摊销 | 仅燃烧中格 | 与 `state.fire==1` 一一对应；阶段 2 `FIRE` 写 |
| `C-01/W-05` | `HeatSources` | 稀疏 | `BTreeMap<Cell, i16>` | 不按格摊销 | 有局部热源格 | 熔岩/火/神力；与 `ElemChunk.temp_cx10` 经 19 桥接口协同 |

> 懒分配地址确定性（`C-01/W-06`）：`EcoDynamic` 由 `(y>>6,x>>6)`、`ElemChunk` 由 `(y>>5,x>>5)` 得到，世界持固定行主序的 `Vec<Option<Box<…>>>` 或等价确定性映射；**禁止**把 `HashMap` 迭代顺序带入裁决；分块回收只发生在阶段 8 `DeferredOps`，且必须在存档前落定。未分配 ≡ 全零，稀疏不改变仲裁（`C-01/INV-06`）。

**冷层/派生（不入热层、不入档、不入 `world_hash`，〔R0:C-01/D-01…D-06〕）**：

| R0 行 | 名称 | 形态 | 1024² 大小 | 入档 | 说明 |
|---|---|---|---:|---|---|
| `C-01/D-01` | `shadow` | `Vec<i8>` n 格 | 1 MiB | 否 | 雨影派生；生成期全扫一次，编辑期按 `dirty_lines` 差值维护；不得写进 `moist` 之外的每格字段 |
| `C-01/D-02` | `river_flow` | **删除** | — | 否 | 由 `flow_dir` 等级＋`RiverClass`＋`gen_t` 现场计算/查表；不得再建 `WorldMap.river_flow` |
| `C-01/D-03` | 有效温度/季节项 | 粗格 `ClimateGrid`＋`lapse` 查询 | — | 否 | 不回写 `temp`（`temp` 只是基准） |
| `C-01/D-05` | `NPP`/承载力 | 粗格 `u16`（或 4×4 格） | 256²×2 B ≈ 128 KiB | 可重算 | 冷层/派生缓存；季节切换刷新 |
| `C-01/D-06` | `territory.dist` | 每格 `u8`（仅领土块） | 稀疏 | 否 | 由聚落位置 BFS/距离场重算 |
| — | `ClimateGrid` | `C×C` 粗格：`temp_sea i8, precip u8, humidity u8, wind_dir u8, wind_speed u8, season_amp u8, npp u16` | 256²×9 B ≈ 576 KiB（`C-04/MEM-02`） | 否（由世界参数重算） | §5.4；NPP 每季重算；`SYS-0017` 周期 100 tick |
| — | `field.terrain_dist` | 每格按需重算 | 0（不落数组） | 否 | 距海/距河距离只用于生成与图层 |

**内存核算（〔R0:C-04/MEM-01…04〕，与 PERF_BUDGET §3.1 一致）**：

| 尺寸 | 热层 | 暖层最坏（EcoDynamic + Elem） | 冷层（粗格场 CELL=4 双缓冲 + ClimateGrid） | 典型稳态合计 | 全暖层最坏合计 | 档位上限 |
|---|---:|---:|---:|---:|---:|---:|
| 512² | 4 MiB | 0.50 + 1 = 1.5 MiB | 0.75 + ≈144 KiB | ≈ 5–6 MiB | ≈ 6.4 MiB | ≤192 MiB |
| 1024² | 16 MiB | 2 + 4 = 6 MiB（元数据 168 KiB/块另计；D45 已裁 168 B/块，v0.4 生效） | 3 + ≈576 KiB | ≈ 18–22 MiB | ≈ 25.8 MiB | ≤512 MiB |
| 2048² | 64 MiB | 8 + 16 = 24 MiB | 12 + ≈576 KiB | ≈ 72–90 MiB | ≈ 101 MiB | ≤1 GiB |

> 内存不是三档瓶颈，真正的约束是**单步时间**（§9）。`world_hash` 覆盖：12 个热层字段＋已分配暖层数组（`EcoDynamic.grazed/recover` 若启用 `aux` 亦含）＋`ElemChunk` 持久部分＋实体表定点字段＋`WorldHeader`/`WorldGenSpec`；不含 `shadow`、`NPP`、`dist`、`corner_*`、未分配暖层零占位、容器槽位/遍历顺序（〔R0:C-01/§1.7、C-04/GATE-06〕）。

**归属、依赖与本册 SystemId 引用**：

- **crate 归属**（〔R0:C-03/CRATE-05、CRATE-01/02/03/06〕）：本册字段、生成管线、`WorldMap::edit`、`rehydro`、`ClimateGrid`、`shadow` 与 `wb_world::elem` 全部在 `wb_world`（L2）；允许依赖仅 `wb_core`、`wb_api`、`wb_data`（**不依赖** `wb_path`、`wb_sim`、`wb_save`、`wb_render`、`bevy_*`）。v0.3.1 crate 口径：**13 个 active crate + 1 个保留名**（`wb_script` 保留名、不创建；`C-03/CRATE-06`、`R0-DEC-03`）；`wb_render` 只依赖 `wb_core`+`wb_api`（+`bevy_*`），`wb_save` 依赖 `wb_core`/`wb_api`/`wb_world`/`wb_data`（不依赖 `wb_sim` 实现）；无 `wb_engine`。
- **本册相关 `SystemId`**（〔R0:C-02/SYS-*〕，全大写为唯一名；旧名 `WorldGen`→`WORLDGEN`、`Elem`→`ELEM`、`Wind` 已由 `WIND` 取代，见 `C-02/ALIAS`）：

| 常量 | 十六进制 | 阶段 | 默认周期(tick) | 预算键 | 本册用途 |
|---|---:|---|---:|---|---|
| `WORLDGEN` | 0x0001 | 非 tick | 生成期一次 | `BUD-GEN` | 17 步管线、`StageSeeds[0..31]`（`SYS-0001`） |
| `FIRE` | 0x0010 | 2a | 1 | `BUD-ENV-A` | `state.fire`＋`Burns`（`SYS-0010`） |
| `WATER` | 0x0011 | 2a | 1 | `BUD-ENV-A` | 水深/枯水/冰态（`SYS-0011`） |
| `ELEM` | 0x0012 | 2b | 1（活跃元素块） | `BUD-ENV-B` | 元素层 CA（`SYS-0012`） |
| `AIR` | 0x0013 | 2b | 1（活跃块）/4（全图低频） | `BUD-ENV-B` | 粗格空气场（`CELL=4`，Phase 2） |
| `HEAT` | 0x0014 | 2b | 1/4 | `BUD-ENV-B` | 热传导/相变（与 `AirField` 合并存储） |
| `WEATHER` / `HAZARD` | 0x0015 / 0x0016 | 2a | 8/40；事件驱动 | `BUD-ENV-A` | 天气/灾害接口（参数归 21 章） |
| `CLIMATE` | 0x0017 | 2a | 100（季节） | `BUD-ENV-A` | `ClimateGrid`、`state.ice`、`flags.SNOW`、`moist` |
| `INTEGRATE` | 0x0018 | 2a | 8（按块错相）；**默认关闭（`enabled=false`）** | `BUD-ENV-A` | 非活跃块闭合积分/补结；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`（〔R0:C-02/SYS-0018、C-04/GATE-04〕） |
| `REHYDRO` | 0x0019 | 2a（事件） | 事件驱动 | `BUD-ENV-B` | 局部重算水文/雨影 |
| `ECOLOGY` / `VEGETATION` / `GRAZE` | 0x0060 / 0x0061 / 0x0062 | 7 | 4 / 10 / 10 | `BUD-CYC` | `state.stage`、`veg/tree`、`EcoDynamic.grazed` |
| `SEASON` / `YEAR_LEDGER` / `EVO` | 0x0074 / 0x0075 / 0x0076 | 7 | 100 / 400 / 400（默认关） | `BUD-CYC` | 季节切换/年度账本/可选 Auto-Evo |
| `WIND` | 0x008B | 2a | 8（Hash） | `BUD-ENV-A` | 风场方向/强度；驱动 `sweep_line` 与火蔓延（取代 `hash(seed,"wind")`） |
| `SAVE` / `HASH` / `PUBLISH` | 0x0087 / 0x0086 / 0x0088 | 8 | 事件 / 50 / 1 | `BUD-EVT` / `BUD-PUB` | 段 0–22、`StateHash`（50 tick）/`world_hash`（400 tick 或 `HashCadence`）、`FrameDelta` |

### 1.3 确定性口径：D-02 的 `DetL1/DetL2/DetL3`（旧称 L1/L2/L3）与生成/运行两段承诺

主进程 D-02 采纳“分级确定性”，专题 01 的 Tier 0/1/2 与之映射如下（本册以此为准，其他章节只引用）：

| D-02 级别 | 本文对应 | 范围 | 承诺 | 手段 | 验证 |
|---|---|---|---|---|---|
| **`DetL1`（首版硬门禁；旧称 L1）** | 运行期 Tier 1 | 逻辑刻裁决/模拟 | 同构建 × 同平台 × 同种子 × 同命令 × 同 `data_hash` × 同线程数 → 逐字节一致；**1T vs 8T 同哈希作为 L1 门禁子项**（`〔R0:C-04/GATE-03〕`，GAP-P04） | 固定 dt；裁决只许整数/Q12/Q16 定点/查表/千分比 `chance`；`f32` 只进白名单非裁决字段；随机唯一入口 `derive_seed(seed, sys, entity, tick, salt)` / `stream(...)`，`salt` 是固定 `SaltTag` 而非计数器，`entity` 用 `PermId`（〔R0:C-02/HASH-01〕）；并行只做“只读输入 → 分区私有 → 有序提交”；预算用固定工作量（块数/格数/节点数），墙钟预算只作验收目标/降级触发/遥测（`R0-DEC-13`） | 双实例逐拍 `world_hash`/`StateHash`（每 50 tick）；线程 1 vs 8 哈希一致；命令回放 |
| **`DetL2`（目标，非首版门禁；旧称 L2）** | 生成期 Tier 0 | 世界生成（噪声/侵蚀/填洼/汇流/气候/群系） | 同种子 + 同 `WorldGenSpec` + 同 `gen_version` → 跨平台/跨构建一致 | 哈希值噪声只用 `+ − × ÷ floor sqrt`（IEEE 754 正确舍入）；`sin/cos/exp/pow` 走自研固定 1024 项 Q16 LUT；中间 `f64`，写回热层前量化；阶段子种子冻结；`content_hash` 只哈希量化后的整数列 + `gen_version` | Windows/Linux 双平台 `content_hash` 金值；噪声/单步金值；RNG 序列锁 |
| **`DetL3`（可选，仅热点；旧称 L3）** | 运行期 Tier 2 | 联机锁步/哈希对比失败时的概率、坐标热点 | 任意平台/线程数逐字节一致 | 白名单公式改 Q12/Q16 定点或整数表 | 跨平台对照夹具 |

**禁用清单（CI 静态检查 + clippy `disallowed_methods`）**：`rand()`/`thread_rng()`/`Math.random()`/`time()`/`SystemTime` 进入 `wb_world`/`wb_sim`；`f32::sqrt/powf/exp/sin/cos/ln/atan2` 进入裁决层（`wb_sim` 仅白名单函数）；`HashMap/HashSet` 的迭代参与写入或哈希（只可按 key 查找）；用墙钟毫秒数决定“本 tick 处理多少格”（必须换算成固定格数/块数，墙钟只用于遥测与 UI 响应守卫，见 `INBOX` theme-11 2026-12-17T19:10 条目）。

**浮点替换表（关键项）**：

| 位置 | 旧写法 | 替换 | 说明 |
|---|---|---|---|
| 火蔓延 `(f/255)^1.5` | `powf(1.5)`，`p: f32` 与 `u01` 比较 | `SPREAD_LUT[256]: u16 = round(1000·0.08·(f/255)^1.5)`（上限 80）；风因子整数 `×30/×10/×3` 再 `/10`；斜角 `×7/10`；最后 `chance(..., p_permille)` | 蓝图研究 §5.6(6)；`04-气候与生态.md:203-231` |
| 转向/8 向 | `cos/sin/normalized` | `DIR8` 表 8 个 `(i8, i8)` + Q12 权重查表 | 与 09 章同表；`05-stella-dei` 教训 |
| 承载力 | 5 因子 `f32` 乘积 + `ceil` | `range_fit_q10` 查表 + Q10 整数乘积（0–1024） | §6.3 |
| 季节水深 | `(base as f32 * flow).round()` | `(base as u16 * flow_permille + 500) / 1000` | 季节系数 1200/800/1000/600‰ |
| 热传导/相变（元素层） | 浮点温度 | 元素温度用 `temp_cx10: i16`（0.1℃）；概率用 `chance(n, 250)` 整数（〔R0:C-01/W-02〕） | §7.5 |
| `world_hash` | 直接哈希 `f32` 位模式 | 只哈希整数/定点/事实列；`f32` 先量化（如 `round(x×1024)`） | 蓝图研究 §1.2.2 |

### 1.4 性能数字与状态戳（唯一来源：PERF_BUDGET.md / EV-P01…P35；上游 prototype-results.md）

主进程 D-10 规定 `synthesis/blueprint/PERF_BUDGET.md`（由 `prototype-results.md` 派生，EV-P 条目）为唯一性能数字来源。该文件 **v1.1（2026-12-17）已落盘**；按 PERF_BUDGET §0.2，原型数字统一戳 `【原型实测·开发机】`（对应 EV-P01…EV-P35；六档前作戳不适用于本项目原型），引用时必须写 `见 PERF_BUDGET.md §x / EV-Pxx` 并保留“开发机 + 3 次中位 + 约 50% 背景负载”的限制。本册未实测的预算写 `[推断]`/`[待实测]`；带 `[波动]` 的项只按量级使用、不得写进验收阈值。测试环境与口径：

- 硬件：`12th Gen Intel Core i7-12700H`（6 P 核 + 8 E 核，14 核/20 线程，24 MiB L3）；15.8 GiB RAM；Windows 11 Home China 10.0.26100；rustc 1.100.1，`x86_64-pc-windows-msvc`，`opt-level=3, lto="thin", codegen-units=1`。
- 口径：每项多 tick/多轮取中位数，再对 3 次完整运行取中位数；**测试期间机器有约 50% 背景 CPU 占用，run2 出现负载尖峰**；1000 万格 CA 为简化沙/水规则（`kind u8 + energy u16` = 3 B/格、双缓冲 6 B/格），**不是生产环境物理**；正式基线须空闲机器按 PERF_BUDGET §5 GAP-P01 复测。

| EV | 基准项 | 规模 | 实测（中位数，`【原型实测·开发机】`） | 备注 |
|---|---|---|---|---|
| EV-P01 | CA 串行·全量·动态期 | 1024²（1024 块） | **1.79 ms/tick**（p95 2.47–2.71，max 3.57；三次 1.79/1.79/1.74 ms） | 1.71 ns/格；占 4 ms 整步预算 44.8%；每 tick 读 `u8`+`u16`、写双缓冲 |
| EV-P02 | CA 串行·全量·动态期 | 2048²（4096 块） | **7.74 ms/tick**（7.74/13.22/7.45；干净两次 7.45–7.74）`[波动]` | 1.85 ns/格；占大档 8 ms 预算 96.8% |
| EV-P03 | CA 1024²·脏块跳过 | 1024² | 动态期 **0.408 ms**（4.3×，活跃 161/1024=15.7%）；静止后 **2.1 µs** `[波动]`（≈800×，沉降 666 tick）；顶部降雨 **0.773 ms**（2.6×，29.3%）；局部笔刷 **0.080 ms**（24.5×，3.8%） | 与全量逐字节一致；沙/水守恒 |
| EV-P04 | CA 2048²·脏块跳过 | 2048² | 动态期 **0.982 ms**（8.3×，342/4096=8.3%）；静止后 **8.1 µs**（≈860×，沉降 1301 tick）；顶部降雨 **1.54 ms**（4.8×，14.6%）；局部笔刷 **0.124 ms**（57.4×，1.3%） | 同上 |
| EV-P05 | 并行 CA·全量·动态期 | 1024² / 2048² | 2 线程 1.60×/1.60×；4 线程 2.77×/3.02×；8 线程 4.65×/5.25×；20 线程 6.38×/6.89× `[波动]` | 逐字节一致；8 线程为拐点 |
| EV-P06 | 并行 CA + 脏块跳过（8 线程，降雨） | 1024² / 2048² | 0.405 / 0.752 ms（仅 1.9× / 2.05×） | 每 tick 工作量小，rayon 调度占比高；<0.3 ms 阶段并行不划算 |
| EV-P07/08/09 | 空间哈希：构建 / 半径查询 / 动态操作 | 10 万点，cell=16，世界 1024² | 构建 **3.29 ms**（32.9 ns/点）`[波动]`；查询 **1.03–1.11 µs/次**（朴素 81.4 µs，74×）；动态 **46.6 ns/op** | `FxHashMap<u64,Vec<u32>>`；生产版用固定 8×8 桶 + CSR（D-06） |
| EV-P13 | RNG 与噪声 | 1e8 u32；1024² | PCG32 109.0 ms（1.12 ns/个）；xoshiro256** 96.3 ms（0.96 ns/个）；白噪声 **0.895 ms**；4 倍频 value-noise fBm **40.5 ms** `[波动]` | fBm 25.7 M cell/s（38.6 ns/格）；只可生成期用 |
| EV-P14 | 存档·10 万实体 SoA（56 B/行，5.34 MiB） | — | 纯列编码 **1.22 ms** / 解码 **1.38 ms**；含 FNV-1a 校验 6.73 / 6.90 ms（校验独占 5.52 ms）；bincode 1.54 / 2.32 ms | 校验改用 CRC32/xxhash/blake3；bincode 不进 `wb_save`；元素层存档见 §7.6 |
| EV-P16 | 原型 11 项单测与一致性校验 | 3 次完整运行 | 跳过==全量、并行==串行、守恒、哈希==朴素、路径合法、BFS==最大连通分量、存档往返、调度 B==C==D 全 PASS | 仅覆盖原型范围 |

**读法**：① 全图每 tick 精算 CA 在默认档占 4 ms 预算的 44.8%（EV-P01）、大档占 96.8%（EV-P02），所以**“活跃块精算 + 远区积分”是硬约束而非优化**；按 〔R0:C-04/STG-2A、DEG-01〕，2a 常规 0.30 / 峰值 0.60 ms，活跃块须压到 ≤约 100/1024（≤10%）串行；全图 1.79 ms 禁作常态；② 脏块跳过的收益在静止（~800×）、局部编辑（24–57×）和动态期（4–8×）是数量级真实的，但“顶部持续降雨/全图事件”只有 2.6–4.8×，必须配预算封顶与分帧；③ 工作量 <0.3 ms 的阶段并行不划算，应串行或并入更大的并行批次；④ 截至 PERF_BUDGET v1.1，**没有“生产级火/温/压/蒸汽/植被/元素层”的实测**——专题 03 的 10–20 ns/格·步与 2b 的 0.25/0.50 ms 均为估算（PERF_BUDGET §5 GAP-P15、R0 `C-04/STG-2B` `[推算]`），M1/M6 必须以 `wb_headless bench-elem` / `bench-climate-grid` 实测后按 PERF_BUDGET §2.4 登记为 EV-P 新号段（已登记 EV-P29–P32 content-schema、EV-P33–P35 pixelfx；预留 EV-P36+ 整机基线/复测）。

## 2. 网格、分块、稀疏表示与活跃集

### 2.1 方形瓦片网格、区块与索引

**结论**：v1 锁定 **1024² 方形瓦片、1 格 = 4 m**，不引入 Voronoi/icosphere 作为核心模拟网格；区块 32×32（`Chunk`），逻辑区 64×64（2×2 块，用于 `EcoDynamic`、区域快照与 NPP 聚合）。索引约定：全局 `idx = y·W + x`（行主序）；块号 `chunk_idx = cy·(W/32) + cx`；块内偏移 `(y & 31)·32 + (x & 31)`；方向码 0–7 = `(dx,dy) = E(1,0), SE(1,1), S(0,1), SW(-1,1), W(-1,0), NW(-1,-1), N(0,-1), NE(1,-1)`，与草案 03 的 `flow_dir` 方向码一致。边界默认“墙/开放海”（地图外视为不可入、`elev=0` 海面），环面只作为 style 显式开关（默认关；环面下 `priority-flood` 必须以“虚拟外海边框”为汇，避免全图无出口）。

**依据与锚点**：WorldBox 本体为 `WorldTile[,]` 方形网格 + `zone×64` 分区 + 独立 `Height` 字段（`32-worldbox-mcp:docs/game-api-notes.md:15-32`，第三方反编译笔记，证据中）；方形让坐标、4/8 邻接、存档、笔刷、覆盖层、分块全部最便宜（专题 18 冲突 2 裁决）。反例：`10-project-porcupine` 每瓦片一个 GameObject（`TileSpriteController.cs:42-61`，见专题 18/19）；`25-fantasy-map-generator` 两级 Voronoi 在大图上 CPU 慢、且无 Worker（专题 18）。

**拓扑无关接口（为未来球面留口，不现在实现）**：把邻居查询收敛到 `GridTopology`（`neighbors4/8(cell) -> [Cell; N]`、`dir_of(cell, nb)`、`is_border(cell)`、`index(x,y)`），内核规则只依赖该接口；这样将来若做 cube-sphere/icosphere（`37-procgen-links` 的 face·N²+x·N+y + 跨面朝向表；`05-stella-dei:src/utils.zig:28,105`），只需换拓扑实现，不改 `wb_world` 规则（`w01-gleba-itch` 的“拓扑无关 tile 图”思想）。

**互操作世界的数据结构约束**（供 06/07/08/10 引用）：每格不建对象；`Chunk` 是破坏性更新、并行、脏追踪与存档的最小单位；任何字段写入必须经过 `WorldMap::edit`（玩家/神力/脚本）或明确的系统单一写入者（气候写 `state.ice`/`flags.SNOW`，火写 `state.fire` 与 `Burns`，生态写 `state` 高 4 位与 `recover/grazed`，元素桥接写 `water/flags/state`）。

### 2.2 三档活跃块、分频与固定工作量预算

**结论**：禁止每 tick 全图全表扫描。每个区块处于 `Active / SemiActive / Dormant` 三档之一，档位由**逻辑状态**推导并随存档保存（区块字段 `active`、`last_tick`、`tier: u8`），**不得由渲染相机/窗口/帧率决定**（D-02、C-03；`06-rim-rs` 按相机写 `update_rate` 的反例 `crates/rimworld_sim/src/camera.rs:30-42` 已由专题 06 上报）。档位规则：

| 档位 | 进入条件（逻辑状态） | 元素层 | 火/热 | 植被/水/采食 | 备注 |
|---|---|---|---|---|---|
| `Active` | 块内有元素/火/`Burns`；被编辑；最近 400 tick 内有事件（火/神力/战斗）；邻接 Active | 每 tick | 每 tick（仅 `Burns` 活跃格） | 每 10 tick（`tick % 10 == phase(chunk)`） | 编辑后立即升 Active，持续 ≥400 tick 或直至无变化 |
| `SemiActive` | 与 Active 相邻的 1 圈块；或最近 400–2400 tick 有事件；聚落占用块 | 每 4 tick | 仅 `Burns` | 每 10 tick | 可按 `sim_tier` 调整 |
| `Dormant` | 其余 | 不更新 | 不更新 | 不更新（年度轮询/远区积分） | 未扰动块零成本；唤醒由事件/编辑/邻块传播触发 |

分频周期（完整注册表见 §6.5/§9.1；周期入 `data_hash`）：元素 CA = 1 tick（Active 块）；空气/热粗格场 = 1 tick（Active 覆盖的场单元）+ 4 tick 全图低频（Phase 2）；火 = 1 tick；植被再生/采食衰减/水深 = 10 tick；季节切换/冰态 = 100 tick；粗格气候 `ClimateGrid`/NPP = 100 tick（懒重建 + 脏块）；雨影传播/rehydro = 事件驱动；生态事件 = 季/年；账本 = 400 tick。

**固定工作量预算（确定性预算）**：INBOX theme-11（2026-12-17T19:10）与专题 11 指出——凡影响裁决/回放的预算必须是固定工作量（块数/格数/节点数），墙钟毫秒只能作遥测与 UI 响应守卫。本册采用：

```rust
// 每 tick 环境/元素阶段的确定性预算：同一 tick 在任何机器上处理同一批块/格
pub struct WorkBudget { pub elem_blocks: u32, pub elem_cells: u32, pub field_cells: u32, pub hydro_cells: u32 }
// 1024² 上限取自〔R0:C-04/ENV-02〕：活跃元素格 ≤64,000/tick、活跃粗格单元 ≤16,000/tick（[推算，待实测 GAP-P15]）：
//   elem_blocks = 64, elem_cells = 64_000, field_cells = 16_000, hydro_cells = 4_096
pub struct ElemCursor { pub phase: u8, pub next_block: u64, pub cells_done_in_block: u32 } // 入档；空则 phase=0

fn step_elem_budget(w: &mut World, tick: Tick, b: &WorkBudget) {
    let mut done_blocks = 0u32; let mut done_cells = 0u32;
    // 到期活跃块按 ChunkIdx 升序（BTreeMap 迭代，序稳定）；从游标续跑
    for (cidx, chunk) in w.elem.iter_due_sorted(tick, &mut w.elem_cursor) {
        if done_blocks >= b.elem_blocks || done_cells >= b.elem_cells { w.elem_cursor.next_block = cidx; break; }
        let n = step_elem_chunk(chunk, cidx, tick, b.elem_cells - done_cells); // 逐格检查 kind!=0，空块快速跳过（无 present 位图）
        done_cells += n; done_blocks += 1;
    }
    w.telemetry.record("elem", done_blocks, done_cells, wall_ms()); // 墙钟只记遥测，不参与裁决
}
```

**为什么**：① 成本与“活跃量”而非面积成正比（`01-ashfolk` 的 `CellSet` 紧凑索引 + `retain`，`src/world/cell-set.ts:1-87`；`14-space-station-14` 大气 15 TPS + 跨帧游标 `AtmosphereSystem.Processing.cs:620-640`）；② 固定工作量让“同一 tick 处理到哪”与机器速度无关，回放/联机不因慢机分叉；③ 墙钟遥测用于报警与画质/LOD 守卫，不改变模拟。**代价**：需要游标入档、欠账可见（`elem_backlog`），极端全图事件（全图着火）下会把更新摊到多 tick——这正是预期行为，而不是让单 tick 爆预算。**降级**：全图级事件（大洪水/大火灾）优先走 04 章 `Burns`/`water` 的解析式/稀疏表，元素层只做局部现象（§7.1）。

### 2.3 稀疏层的分配、枚举与回收

- `EcoDynamic`（64×64，`C-01/W-01`）：固定行主序 `Vec<Option<Box<EcoDynamic>>>`（`(y>>6,x>>6)` 索引，`C-01/W-06`）；仅当超块内任一格 `recover>0 || grazed>0`（或启用 `aux` 后非空）时分配；每超块 8 KiB（2 B/格 × 4096；启用 `aux` 后 12 KiB）。全图最坏 1024²：256 个超块 × 8 KiB = 2 MiB；全零且无恢复需求时可在阶段 8 `DeferredOps` 回收。
- `ElemChunk`（32×32，`C-01/W-02`）：`BTreeMap<ChunkIdx, ElemChunk>` 或固定行主序稀疏 `Vec<Option<Box<ElemChunk>>>`（按 `ChunkIdx` 升序迭代，保证确定性；**不用 `HashMap` 迭代**）。持久 4 KiB/块（`kind [u8;1024] + aux [u8;1024] + temp_cx10 [i16;1024]`，`size_of::<ElemChunk>() == 4096`、`C-01/INV-07`）＋瞬态 `moved [u64;16]` 128 B/块（0.125 B/格，每 tick 重建、不入档、不入每格预算）。分配条件：块内出现首个 `kind != 0`（神力/桥接/生成）；回收：块内全 `Empty` 且持续 400 tick（确定性计数），在阶段 8 `DeferredOps` 释放；读档时按 18C 稀疏块表重建。**无 `present` 位图**（v0.3.1 R0 冻结），块内遍历直接 `if kind == 0 { continue; }`，1024 格/块的固定扫描成本已可接受。
- `moved` 位图：`[u64; 16]`，位 `y*32+x` 为 1 表示本 tick 已移动/已写；每 tick 清零（`memset` 128 B/块，成本可忽略），替代 8 位写戳（避开 `21-sandspiel` 8 位 `clock` 约 128 tick 回绕误跳的坑，专题 03 避坑 7）；`trailing_zeros()` 仅用于遍历已置位格（增量唤醒），不承担“非空判定”。
- 未分配 ≡ 全零（`C-01/INV-06`）；分块回收只发生在阶段 8 `DeferredOps`，必须在存档前落定（`C-01/W-06`）。
- 稀疏层与区块脏位：`Chunk.dirty: [u64; 16]` 每格 1 位，写入口置位；消费者（渲染分块网格、寻路 `PassGrid`、覆盖层、增量存档）各自读后清自身标记；`Chunk.revision: u64` 每次写 +1，供缓存判过期（`12-mindustry` 的 `Tile` 双事件/单写入口思想，`core/src/mindustry/world/Tile.java:240-260`）。

### 2.4 权衡与自研动作（本节）

| 方案 | 最强理由 | 被否/保留原因 |
|---|---|---|
| 32×32 区块（采用，〔R0:C-01/K-01、K-03〕） | 与 16 B 热层预算对齐：1024 格 × 16 B = 16 KiB/块；`ElemChunk` 1024 格 × 4 B = 4 KiB 持久（+128 B 瞬态 `moved`）；单块重建 ≤0.25 ms 预算可算 | — |
| 64×64 区块 | 区块数少 4×、边界少一半、并行粒度更大 | 单块热层 64 KiB、元素块 16 KiB，重建/上传超单帧预算；与草案/专题已定的 32×32 冲突 |
| 16×16 区块 | halo/邻块唤醒放大更小（原型指出 3×3 邻块唤醒使“每变化 1 块≈多算 18 块”） | 块数 ×4、元数据与调度开销上升；可用 16×16 **子块位图**（在 32×32 块内用 4 个 256 位掩码）替代 `[待验证]` |
| 每格对象/实体 | 直观、可按需挂组件 | 10 万格 DOM/GameObject 爆炸（`10-project-porcupine` 反例）；GC/缓存/存档全输 |

**自研动作**：M1 按 〔R0:C-01〕 定义 `TerrainBase/ChunkHot/ChunkWarm/EcoDynamic/ElemChunk/TerritoryChunk` 与 `size_of`/`offset_of!` 断言；M2 实现 `GridTopology` 方形实现 + `Chunk` 索引/位图工具；M3 实现三档活跃与固定工作量预算游标（入档；`elem_blocks/elem_cells` 对齐 `C-04/ENV-02`：1024² 活跃元素格 ≤64,000/tick、活跃粗格单元 ≤16,000/tick）；M4 实现 `EcoDynamic`/`ElemChunk` 稀疏分配与回收（阶段 8 `DeferredOps`）；全部配单测（边界、环面、游标续跑等价于不中断）。

---

## 3. 世界生成管线：固定步表、子种子与确定性

### 3.1 17 步参考管线（每步独立子种子、可单测、可单独重跑、带耗时与热图）

综合 `25-fantasy-map-generator` 的 46 步 `{id, run}`（`src/model/generation-pipeline.ts:38-85`）、`26-worldengine` 的 9 阶段 + 100 冻结子种子（`worldengine/generation.py:218-233`）与 `04-songs-of-foss` 的 `gen_phase_02` 固定顺序（`sote/libsote/world-generator.lua:171-227`），蓝图研究给出 17 步方案（本册采用；与专题 01 的“12 步通用表”是同一管线的粗/细粒度两种写法）：

| # | 步骤 | 输入 → 输出 | 复杂度（n=size²，L=size/8） | 1024² 串行预算 `[推断]` | 可并行 | 子种子槽 |
|---:|---|---|---|---:|---|---|
| 0 | `validate` + 派生 `StageSeeds` | `GenParams` → `GenCtx` | O(1) | <0.1 ms | 否 | — |
| 1 | 宏观掩码（低分 fBm + 域扭曲 + 穹丘 + 造山带/脊状噪声） | style、`land_target` → `elev_lo: Vec<i16>`（L×L） | O(L²·9 oct) | 1 ms | 行并行 | `MASK`(0) |
| 2 | 抬升 + 细节（抖动双线性 + 高频噪声 + 坡向细节） | `elev_lo` → `rock: Vec<i16>`（n） | O(n·5 oct) | 25 ms | 行并行 | `DETAIL`(1) |
| 3 | 热侵蚀（6–12 次，休止角 24–28 dm） | `rock` 原地 | O(n·iters) | 30 ms | 块并行（需相位同步） | `EROSION`(2) |
| 4 | （可选）水力侵蚀：液滴 20k×30 步 或 SPL 30–100 步 | `rock` 原地 | O(drops·steps)/O(n·steps) | 0（M1 关）/40 ms（M6 开） | 分块 | `HYDRO_EROSION`(3) |
| 5 | Priority-Flood 填洼 | `rock` → `out/order: Vec<u32>`、`spill: Vec<i16>` | O(n log n) | 45 ms / 20 ms（桶队列） | 否（串行） | `FLOOD`(4) |
| 6 | 流量累积（逆拓扑序 + 基础降水） | `order/out` → `flux: Vec<u32>` | O(n) | 5 ms | 否 | `FLUX`(5) |
| 7 | 河床下切 + 河网 + 湖泊/塘 + 瀑布 | `flux/spill/rock/order` → `elev/water/flow_dir` | O(n)+连通块 | 12 ms | 提取行并行/展宽串行 | `RIVERS`(6) |
| 8 | 海岸/浅海/深海/礁/沙滩候选 | `spill/water` → `flags` 候选 tag | O(n) | 3 ms | 行并行 | `COAST`(7) |
| 9 | 温度（纬向 + 海拔 + 海面缓和 + 噪声） | `rock/water` → `temp: i8`、`ClimateGrid.temp_sea` | O(n)+O(C²) | 4 ms | 行并行 | `CLIMATE`(8) |
| 10 | 湿度（距海/距河距离场 + 唯一 `sweep_line` 雨影 + 合成） | → `shadow: i8`、`moist: u8` | O(n) | 8 ms | 距离场行并行/按行 sweep | `MOIST`(9) |
| 11 | 生境判定（有序规则，早退） | `temp/moist/elev/water` → `biome: u8` | 平均 O(n) | 6 ms | 行并行 | `BIOME`(10) |
| 12 | 过渡混合（温湿抖动 + 边缘借用） | `biome/temp/moist` 原地 | O(n) | 6 ms | 行并行 | `TRANSITION`(11) |
| 13 | 资源（树/矿脉/渔场/草籽 → `tree/resource/veg`） | — | O(n) | 5 ms | 行并行 | `RESOURCE`(12) |
| 14 | 淡咸标记（`FRESH/BRACKISH/LAKE_OUTLET`） | `water/flow_dir/out` → `flags` | O(n) | 2 ms | 行并行 | `FRESH`(13) |
| 15 | 写入热层 SoA + 统计 `GenStats` + `content_hash` | 全部 → `WorldMap` | O(n) | 8 ms | 按块 | — |
| 16 | （可选）站点预评分 / 道路骨架 | 只输出 `SiteCandidate`，不写地形 | O(n)+O(E log V) | 0（默认关）/20 ms | 是 | `SITES`(14)/`ROADS`(15) |

**预算读法**：上表之和约 160 ms（M1 无步骤 4/16），留余量给缓存未命中/分配/统计 → 1024² 串行目标 ≤300 ms、8 线程 ≤100 ms；512² ≤60/25 ms；2048² ≤1200/450 ms `[推断]`，M1 实测后以 `GenStats.ms_by_step` 修订并写 Note。道路不在生成期写 `flags.ROAD`（污染地形真相、编辑难回滚），由 08/09 用 `Track` 图 A* 或统一 Dijkstra 生成（专题 01 共识 12、蓝图研究 §2.3）。

### 3.2 冻结子种子、量化与指纹

```rust
#[repr(u8)]
pub enum StageSeed { Mask=0, Detail=1, Erosion=2, HydroErosion=3, Flood=4, Flux=5, Rivers=6, Coast=7,
    Climate=8, Moist=9, Biome=10, Transition=11, Resource=12, Fresh=13, Sites=14, Roads=15 } // 16..31 预留（C-02/HASH-01）
pub struct StageSeeds([u64; 32]);
fn derive_stage_seeds(seed: WorldSeed) -> StageSeeds {                  // 〔R0:C-02/HASH-01〕
    let mut s = StageSeeds([0; 32]);
    for slot in 0..32u64 { s.0[slot as usize] = derive_seed(seed, SystemId::WORLDGEN, slot, Tick(0), GEN_STAGE_SALT); }
    s
}
// derive_seed(seed, sys, entity, tick, salt) 为唯一派生入口；salt 是固定 SaltTag（如 GEN_STAGE_SALT），不是计数器；
// 同一次调用内多次抽样由 Rng 内部状态顺序推进（〔R0:C-02/HASH-01〕）；局部随机用 derive_seed(stage_seed, WORLDGEN, cell_key, Tick(0), salt)
```

- **规则**：每步只读前序输出 + 自己的子种子；并行阶段只读共享输入、不共享 RNG；所有平局用 `(key, cell_idx)` 全序；新增步骤只能取新槽并升 `gen_version`，**禁止插队改映射**（`26-worldengine` 的“0.19.0 后不要改这里”注释是正例，`worldengine/generation.py:218-233`）。局部随机一律 `derive_seed(stage_seed, SystemId::WORLDGEN, (x,y) 编码, Tick(0), salt)`（哈希值噪声见专题 01 §算法 2：`lattice(i,j,salt)` SplitMix64 风格 + smoothstep 值噪声，只用 `+ − × ÷ floor`，噪声 `f64` 中间量，写回前量化）。`WORLDGEN` 为 `0x0001`、默认周期“生成期一次”，`StageSeeds` 槽 0–15 的映射由 `C-02/HASH-01` 冻结（〔R0:C-02/SYS-0001、HASH-01〕）。
- **用量化保护确定性**：`elev` 分米、`temp` 摄氏整度、`moist` 0–255、`tree` 米、`water` 分米；`content_hash` 只哈希 12 列整数（+ `gen_version` + 冻结阈值），不哈希浮点中间量。
- **存档头 `WorldHeader`**：`{ gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, data_hash, content_hash }`；`data_hash` 覆盖 `worldgen.ron` 的关键阈值/规则版本；任何生成器改动必须 `gen_version += 1` 并更新金样。存档中段 4 为 `data_hash/content_hash`、段 18D 为 `gen_version/gen_t/edit_log`（〔R0:C-03/SAVE-04、SAVE-18〕）。
- **反面清单**：`26-worldengine` 的 `GenerationData` 只存 seed/n_plates/ocean_level/step，漏存 `temps/humids/gamma/offset`；`04-songs-of-foss` 存档无版本；`01-ashfolk` 用“种子 + 稀疏差分 + 生成指纹”但改一次河道算法就坏旧档；`02-gaia-maker` 的 `Sim.rng` 不入档（`src/planet/sim.rs:12-13,97`）；`25-fantasy-map-generator` 首行 `Math.random = Alea(seed)`（`src/model/graph/grid-generator.ts:32`），任一新增随机调用改变后续全部结果。自研一律“全量热层入档 + `gen_version` + 内容指纹 + 旧档金样夹具”，地形层是否叠加种子+差分压缩是存档层（第 06 册）的可选优化，不改变权威来源。

### 3.3 确定性测试与“科学宣称”审计

- 生成回归：固定种子 + style + 尺寸矩阵的 `content_hash`/`land_cells`/`river_cells`/`biome_cells` 金值（`gen_golden.json`）；噪声/单步金值；RNG 序列锁（参考 `26-worldengine` 的 `simulation_test.py:22-50`、`06-rim-rs` 差分 trace）；路由器 `cargo test -p wb_world` T-WG-01…17（§9.3）。对照种子沿用 DR-05 的 135/136/3271（仅复现命名）；建议追加 0/111/4096/8191/12345/7 作 style/尺寸/退化路径样本（蓝图研究 §6.3，`[建议]`）。
- **“科学模型”审计（D-08）**：引用前回代码，文档写“机制名 + 锚点 + 已知局限”，不写“真实物理”。已核验清单：`26-worldengine` README 宣称 rain shadows，但 `precipitation.py:31-109` 全文不读 elevation/风向/海洋距离（只读 temperature 与自身噪声）；`05-stella-dei` 温室项 `(h2o*4+co2*40)*ln(E)*64000` 量纲错 10⁹（面密度未换算 kg，温室仅约 2 W/m²），且分块并行写共享 `newTemperature[邻居]`/`newWaterMass[目标]`（`src/simulation/planet.zig:819-822,773-794,1354-1368`）；`02-gaia-maker` 的 “real physics and geology” 实为量纲真实 + 查表近似，无风带/季节/洋流；`04-songs-of-foss` 的板块/原始气候在无源码 `libSOTE.dll`（`sote/libsote/libsote.lua:16-67` 仅 50 个参数可见）；`24-alien` 的细胞类型 README 写 15、源码枚举 14 项（12 功能，`source/Data/CellTypeConstants.h:46-63`，INBOX theme-10）。这些项目只作“方向/接口/反例”证据，不作“物理正确性”背书。

### 3.4 两条路线的权衡与自研动作

- **全物理科学模型**（04 板块 + 02 EBM + 05 热/水汽 + 26 Holdridge + 16 SPL 侵蚀）：最强论据是气候—生态—文明自洽、雨影与垂直带可直接成为玩法；被否为默认路线的原因是宣称超卖、量纲事故、DLL 不可读、成本与调参难度对 2D 上帝沙盒不划算（D-08、专题 01 冲突 4）。
- **纯程序化噪声 + 模板/Voronoi 步表**（25、03、13）：最强论据是快、可控、无物理 bug，13 的直方图均衡（`src/editor/map_generator.cc:255-425`）让海陆比例成为稳定旋钮；被否为**唯一**路线的原因是无雨影/干湿带，文明选址/农业/河流失去地理依据。
- **采用**：分层管线 + 轻物理气候 + 数据表群系 + 可调侵蚀质量（专题 01/18 裁决，D-08）。宏观形状用“低分 fBm + 域扭曲 + 穹丘 + 造山带/脊状噪声”（`03-worlds` 的 15 大陆椭圆 + 9 层 Perlin 是廉价参考，`Assets/Scripts/WorldEngine/World.cs:2723-2831`）；分位阈值只用于“构图比例目标”（山 10%/3%、极地 12.6% 等，`26-worldengine:worldengine/generation.py:112-113`）并要求 `mask=land`，求得阈值冻结进 `WorldGenSpec`，不在运行期重算。

**自研动作**：M1 实现 `StageSeeds`/`WorldGenSpec` 与 `gen_version`/指纹；M2 实现确定噪声 + LUT + 量化；M3 实现 17 步骨架（可单步运行、计时、热图 CSV/PNG、`--gen-only` 无头）；M4 生产版管线测试（金值、跨线程哈希、无环、陆地占比偏差 ≤3%）。

---

## 4. 地形、侵蚀与水文

### 4.1 高程、海岸与水体分类

- `elev: i16` 分米：`elev <= 0` 且 `water > 0` 为海/湖/河水面；`water == 0` 且 `elev <= 0` 为低洼陆地（不依赖 `elev == 29` 这类硬编码判河，专题 01 避坑 15）。水深分档（草案 03 §4.7）：深海 `water ≥ 40 dm`；浅海 `1–39 dm`；沙滩候选 `elev ≤ 8 dm && temp ≥ 4℃`；礁候选 `water ≤ 12 dm && temp ≥ 22℃`；瀑布 `落差 ≥ 20 dm`；塘/湖以洼地连通块面积区分：`area ≥ max(8, n/700)` 为湖，否则为塘（`lake_min_area` 入 `worldgen.ron`）。
- 淡咸：`flags.FRESH`（内陆河/溪/湖/塘/瀑布）、`flags.BRACKISH`（河口：`spill == sea` 且距海 ≤2 格的河格；`estuary` 归浅海 + BRACKISH，蓝图研究 D-05）、`flags.LAKE_OUTLET`（湖溢流点）。水体身份由 `water > 0 + flags + flow_dir` 表达；`state.ice` 表示冰面，`flags.SNOW` 是冬季雪盖，两者不同物（D-01、蓝图研究 §1.1.6）。
- 陆地比例旋钮：`land_permille`（Continent 520 / Watershed 580 / Archipelago 300 / Atoll 150，草案 03）在宏观掩码/抬升后用分位或直方图均衡校准到目标 ±3%（T-WG-08）。

### 4.2 侵蚀：热侵蚀（默认）+ 可选水力侵蚀（质量滑块）

| 方法 | 参数（默认） | 来源/说明 | 阶段 |
|---|---|---|---|
| 热侵蚀（休止角） | `talus_dm = 24–28`，迭代 6–12 次；每轮把坡差超休止角的物质分给较低邻居 | 草案 03 §4.3；蓝图研究 §5.1 | 步骤 3，M1 默认开 |
| 液滴侵蚀（可选） | `CAPACITY=4, DEPOSITION_SPEED=0.3, EROSION_SPEED=0.32, HEIGHT_SCALE=1600, MAXIMUM_STEPS=60`；约 80 行 | `01-ashfolk:src/generation/erosion.ts:7-14`；专题 01 S1 | 步骤 4，`erosion_quality ∈ [0,1]`，0 跳过 |
| SPL + 坡面扩散（可选） | `q=0.2, q_=1.5, k_da=2.5`；`n_steps = 100 × erosion_quality` | `16-veloren:world/src/sim/erosion.rs:744-750`、`world/src/sim/mod.rs:889-893` | 步骤 4，高保真/大图可选 |
| 流功率快公式（备选） | `elevation -= 0.05 · water^0.8 · slope^2` | `37-procgen-links:reports/37-procgen-links/REPORT.md:103-110`（二手转写，仅公式参考） | 可选 |

**稳定性**：侵蚀必须确定性 tie-break（格坐标 + 子种子哈希），且只允许“读旧写新/双缓冲”或按行块的有序归约；不做两阶段共享写邻居（`05-stella-dei` 写-写竞争反例）。质量 0 时整步跳过，保证与无侵蚀管线逐位一致的分支测试。**代价**：热侵蚀只做局部坡面松弛，不会自发形成河谷；河谷由步骤 4/7（水力侵蚀/河床下切）负责。

### 4.3 填洼、汇流、河网与 `flow_dir` 位打包

**算法链（串行，结果确定）**：

1. **消平等高**：相邻等高/平台按 `hash(seed, FLOOD, x, y)` 加 `[0, +1]` 分米微扰直至严格不等（`04-songs-of-foss:sote/libsote/post-tectonic.lua:4-27` 的确定性版本）；排序键含 `(elev, spill, cell_idx)` 全序。
2. **Priority-Flood 填洼**：以边界/海格为已知汇，小顶堆按 `(spill, cell_idx)` 弹出；未访问邻格 `spill = max(h, cur.spill)`，`out` 记录出口。O(n log n)；栈/堆开销超 20% 总耗时可改 65,536 桶 FIFO（结果逐位相同，蓝图研究 §2.3）。
3. **流量累积（逆拓扑序）**：按 `order` 逆序把 `flux[c]` 加到 `out[c]` 指向的汇格；基础降水 `rain = clamp(150 + 100·n_p, 20, 400)`（mm/月，入表）。可选 MFD（按高差权重分给多个更低邻，专题 01 的 04 式）——**默认 MFD 用于河网流量的稳健性，`flow_dir` 保存最陡下游方向**；两者共用同一 `order`。
4. **河网/河床/湖泊**：
   - 成河阈值 `T = clamp(land_cells / 300, 64, 4096)`，`gen_t = T` 入 `WorldMap`。`flux_est = 1 << (flow_dir & 0x1F)`；`RiverClass`：`<T` 无河、`<3T` 溪（深 3 dm、宽 1）、`<9T` 支流/主干（8 dm、2）、`<27T` 大河（15 dm、3）、否则巨型（Mega）。1024² land≈55 万 → T≈1833，`ilog2(T)=10`，3T→12、9T→14、27T→15（蓝图研究 §1.3.1）。
   - 河床下切：按流量分级下切（`Lodge` 系数入表），落差 ≥20 dm 记瀑布；河口由“从湖/海周边反向 BFS 找高流量入水格”构造流域拓扑（`04-songs-of-foss:sote/libsote/hydrology/gen-rivers.lua:41-109`）。
   - 湖/塘：洼地连通块 ≥ `lake_min_area` 为湖，溢流点为出口（`flags.LAKE_OUTLET`+`flow_dir` 指向海）；动态湖泊（蓄水→溢流→合并）列为 P2 可选（`gen-dynamic-lakes.lua:171-254`）。
5. **`flow_dir` 打包（D-01 裁决）**：`level = min(31, ilog2(flux).max(0))`；若 `level == 0` 则整字节为 0（方向位清零，表示无下游/海/湖心）；否则 `flow_dir = (dir & 0b111) << 5 | level`。`level ≥ 1` 时下游方向必须指向 `spill` 不高于本格的邻居，全图无环（T-WG-04）。
6. **大河不蒸发**：生成期不对河格做逐格蒸发；“大河保水”（`04` 的 `flux < 6000` 才蒸发，`calculate-waterflow.lua:290-294`）在本作被吸收为：运行期**不逐 tick 模拟蒸发**，河水位只随季节 `flow_permille`（1200/800/1000/600‰）与 `water` 基准变动；湖/塘水位与枯水按 §6.5 的 10 tick/季节周期更新。

```rust
// 填洼 + 汇流 + flow_dir 打包（确定性；f64 允许出现在生成期，量化后写回）
fn hydrology(elev: &mut [i16], rain: &[u16], out: &mut [u32], gen_t: u32) -> (Vec<u32> /*flux*/, Vec<u8> /*flow_dir*/) {
    break_ties(elev, salt);                                // hash(seed, FLOOD, x, y) 微扰，严格不等
    let spill = priority_flood(elev, sea_dm);              // O(n log n)，边界/海为汇；键 (spill, cell_idx)
    let order = argsort_desc_by(elev, |c| (spill[c], c));  // 全序，无并列
    let mut flux: Vec<u32> = rain.iter().map(|&r| r as u32).collect();
    let mut flow_dir = vec![0u8; elev.len()];
    let mut done = vec![false; elev.len()];
    for &c in &order {
        if spill[c] <= sea_dm { done[c] = true; continue; }
        let mut best = (None, i16::MIN);
        for (k, nb) in neighbors8(c) {                     // 8 邻，跳过 done 或不低于本格者
            if !done[nb] && elev[nb] < elev[c] && elev[nb] > best.1 { best = (Some((k, nb)), elev[nb]); }
        }
        if let Some((k, nb)) = best.0 {
            // 流量：先加到最陡下游；若开 MFD，则按高差权重分给所有更低未处理邻（不改变 flow_dir 方向）
            flux[nb] = flux[nb].saturating_add(flux[c]);
            let level = 31 - flux[c].leading_zeros();      // floor(log2(flux))，flux=0 时为 0 → 特判
            let level = if flux[c] == 0 { 0 } else { (level).clamp(1, 31) as u8 };
            flow_dir[c] = if level == 0 { 0 } else { ((k as u8 & 0b111) << 5) | level };
        }
        done[c] = true;
    }
    (flux, flow_dir)
}
```

**验收（T-WG-04/05/06/11/12）**：每个 RIVER 沿 `flow_dir` 高 3 位 ≤n 步到海或 `LAKE_OUTLET`，无环；每个 `water>0` 格要么连通海，要么属于湖/塘且有出口；`T=1833` 时 `flux=1832→None, 1833→Creek, 5499→Trunk, 16497→Great, 49491→Mega`。

### 4.4 编辑：单一写入口、四级重算与有界 `rehydro`

**铁律（继承草案 03 §7.1，〔R0:C-01/INV-05、C-02/SYS-0019〕）**：所有地形/水系/群系/归属/覆盖层修改（含神力、脚本、元素桥接）必须走 `WorldMap::edit`；写入口内部完成：合法性/成本校验 → 捕获逆补丁 → 写入热层/暖层 → 置 `dirty`/`revision` → 邻接与派生失效 → `EditLog` 记录（入段 18D `edit_log`，`C-03/SAVE-18`）→ 调度重算层级。`paint` 类笔刷按 `0.5 + 0.5·cos(d/R·π)` 软边（`01-ashfolk:src/simulation/world/terrain-editing.ts:74-76`），连续笔刷在批次内合并（天然去抖）。`REHYDRO` 为 `0x0019`、阶段 2a、事件驱动（`period=0`）、预算键 `BUD-ENV-B`，不得在运行期逐 tick 触发（〔R0:C-02/SYS-0019〕）。

**四级重算（专题 18 冲突 5 裁决，与本册一致）**：

| 层 | 触发 | 范围 | 预算/执行 | 失败/回滚 |
|---|---|---|---|---|
| T0 单格派生 | 任意 `edit` | 高度/温度偏移/群系/占用/覆盖层脏块/`dirty` 位 | 立即（批内 O(改格数)） | 逆补丁可撤销 |
| T1 有界区域 | 水位/河网/连通/寻路/聚落有效性受影响 | `rehydro`：自适应 bbox（24→48→96→128 格）或沿 `flow_dir` 下游到汇；`chunk_revision` 失效 → 寻路/区域图重建 | 事件驱动（`REHYDRO`，阶段 2a，`BUD-ENV-B`）、按固定 `hydro_cells_per_tick = 4096` 分帧；小编辑（半径 ≤24）目标同步 ≤2 ms `[推断]`；大编辑目标 ≤3 tick 可见新湖轮廓、≤20 tick 完成 `[推断]` | `HydroJob{bbox, cursor, seeds, radius}` 可续跑/取消；重算中 `snapshot()` 返回 `Err(RecomputePending)` |
| T2 粗格气候 | 海平面/全球温度/降水倍率/CO₂ 等大尺度神力 | `ClimateGrid` 256² 重算 + 双线性上采样 + 受影响行 `shadow` | 懒重建（256² <2 ms `[推断]`） | 可在下一 tick 重算；不影响热层一致性 |
| T3 全量管线 | 换种子/尺寸/模板/导入 | 17 步整条；里程碑快照 + 事务回滚 | 工作线程/分阶段进度；重建期间禁存档 | 先快照再试跑；失败恢复快照（参考 `25-fantasy-map-generator:src/model/map-restoration.ts:65-144` 的 lock+恢复+回滚） |

**`rehydro` 区域算法与溢出升级**（蓝图研究 §2.5）：

```rust
fn rehydro(&mut self, edits: &[TerrainEdit], tick: Tick) -> EditReceipt {
    let mut radius = self.cfg.rehydro_radius;                 // 24，可配 12–64
    loop {
        let bbox = bbox_of(edits).expanded_by(radius).clamp_to_map();
        let ok = self.rehydro_region(bbox, edits);            // 清区域内临时态；以边界有水的格为种子按原 spill 入堆
                                                              // Priority-Flood → 逆序累加 flux → 按 gen_t 重提取河/湖/塘/瀑布/FRESH
        if ok || radius >= self.cfg.rehydro_max_radius { break; } // ok = 新水面/新流向未触碰 bbox 边界外陆地
        radius *= 2;                                          // 24 → 48 → 96 → 128
    }
    if !ok { /* 半径到 128 仍未收敛 → 记 hydro_full 标记，排 T1 全图重算作业（1024² ≤60 ms 目标 [推断]） */ }
    self.hydro_revision += 1;
    EditReceipt { hydro: true, hydro_full: !ok, revision: self.revision }
}
```

**为什么不照抄 `01-ashfolk`**：它静默 0.7 s（`QUIET_SECONDS_BEFORE_RECOMPUTE`，`src/simulation/world/water-recomputation.ts:11,101-117`）后**全图**重跑填洼/汇流，作者自承 768² 会有数十至百毫秒卡顿；自研采用“批次合并 + 有界 bbox + 固定工作量分帧”，只在溢出升级失败时才全图重算。**为什么不照抄 `04`**：本册删除“切断河道不按旧排水路径恢复、下游每 400 tick 水位 −1”的旧规则（C-03/D-01）；编辑一律触发 `rehydro`，堵河成湖、修桥湖消由同一套确定性算法给出，便于测试与撤销。**边界不变量**：`rehydro_region` 必须把“区域边界上有水的格”与“`flow_dir` 已指向区域外的河格”作为已知汇；否则会把下游误算成陆地、把湖面积算错（专题 01 避坑 11）。

**验收**：T-WG-11 堵 Trunk 河 → 堵点上方形成 `LAKE`、面积随上游 `flux` 单调增；T-WG-12 移除堵点 → 恢复（±1）；T-WG-13 边界附近堵大河 → 半径自动 24→48→96，结果与全图重算逐格一致；T-WG-09/10 雨影拆山/局部性（§5.2）；撤销后热层回到原值。

---

## 5. 气候：温度、风、雨影、湿度与粗格气候

### 5.1 统一温度函数（单参数 `lapse_c_per_m`）

```rust
pub struct TempParams { pub north_c: f64, pub south_c: f64, pub lapse_c_per_m: f64,
    pub sea_blend_dist: u8, pub sea_blend: f64, pub noise_amp: f64 }
// 默认（lapse 在 climate.ron；其余 worldgen.ron）：north_c=-12, south_c=34, lapse_c_per_m=0.35, sea_blend_dist=8, sea_blend=0.5, noise_amp=2.0
pub fn base_temp(y: u32, h: u32, elev_dm: i16, x: u32, w: u32, seed: u64, sea_dist: u8, sea_temp: i8, p: &TempParams) -> i8 {
    let lat = p.north_c + (p.south_c - p.north_c) * (y as f64 + 0.5) / h as f64;     // 北冷南热（2D 矩形世界，服务玩法）
    let n = p.noise_amp * noise(x as f64 * 7.0 / w as f64, y as f64 * 7.0 / h as f64, seed ^ 54);
    let mut t = lat - p.lapse_c_per_m * (elev_dm as f64 / 10.0) + n;                  // elev_dm/10 = 米
    if sea_dist <= p.sea_blend_dist { t = t * (1.0 - p.sea_blend) + sea_temp as f64 * p.sea_blend; }
    t.round().clamp(-60.0, 60.0) as i8
}
pub fn season_offset(tick: Tick, amp_permille: u16) -> i8 { /* 春 0 / 夏 +7 / 秋 −3 / 冬 −12，乘 amp_permille/1000 */ }
pub fn temp_at(base: i8, tick: Tick, amp_permille: u16, heat: i16) -> i8 { (base as i16 + season_offset(tick, amp_permille) as i16 + heat).clamp(-60, 60) as i8 }
```

**口径统一（裁掉三处旧冲突）**：① **递减率**：草稿 03 写 `0.35 °C/m`（注释“游戏夸张值”）、草稿 04 写“每 100 m 降 6.5 °C”；统一为 `climate.ron: lapse_c_per_m = 0.35` 单源（R0 v0.3.1 T-11 校正：v0.3 误写 `worldgen.ron`），文档写明“地图高程压缩（最高约 145 m）等效于真实约 7.8 km 山峰的垂直气候”，验收“雪线在最高峰 60–80%”按 0.35 校准（蓝图研究 D-01）。② **海洋保温**：草稿 03 的 `sea_dist ≤ 8` 缓和与草稿 04 的水格 `t×0.6 + sea×0.4` 是两套；统一为 `temperature()` 一个函数——陆地按 `lapse` 并受近海 `sea_blend`（默认 8 格/0.5），水格用 `water_moderation`。③ **季节不写回**：`temp` 恒为**基准温度**；季节偏移由 `temp_at()` 查询，季节切换只按块轮询更新 `state.ice` 与 `flags.SNOW`（省一次全图写；蓝图研究 §3.4/§3.7）。局部热源（熔岩/火/神力）放稀疏 `HeatSources: BTreeMap<Cell, i16>`（℃），不进 `temp`；元素层的温度在 `ElemChunk` 内另行管理（§7.2）。

### 5.2 风场与唯一 `sweep_line` 雨影

**统一风场（〔R0:C-02/SYS-008B〕`WIND` 0x008B，阶段 2a，周期 8 tick Hash，预算键 `BUD-ENV-A`；取代旧 `hash(world_seed,"wind")` 与 `Wind` 系统）**：`climate.ron` 的 `wind.dir`（默认 `West`）是唯一来源，写入 `WorldHeader.wind_dir` 与 `WorldGenSpec`；运行时方向/强度抽样走 `derive_seed(seed, WIND, 0, tick, wind_dir_tag)` 与按块 `derive_seed(seed, WIND, (bx,by) 编码, tick>>7, salt)`（〔R0:C-02/SYS-008B、HASH-01〕），禁止再以 `hash(seed,"wind")` 现算。生成期雨影扫描、编辑期 `sweep_line`、运行时火蔓延/气味偏置全部读同一 `WIND` 风场；`WIND` 只写天气/风场，不写 `temp` 基准。每 64×64 块的 ±30° 摆动只用于火/气味，不改雨影方向（否则雨影不再是“一条线”）。P1 可选 3 风带/季节风带（FMG 的 6 个 30° 风带角，`precipitation-generator.ts:126-146`；SoE 的 `sigmoid(6·lat/90)^6` 双向融合，`calculate-continentality.lua:105-116`），v1 不做。

```rust
// wb_world::climate::sweep —— 生成期与编辑期唯一实现（整数版，来自 04 §2.3 的 vapor 模型）
pub enum WindDir { W = 0, E = 1, N = 2, S = 3 }
pub struct Wind { pub dir: WindDir, pub base_vapor: u8 /*200*/, pub refill: u8 /*40*/, pub rain_k: u8 /*12*/,
                  pub lee_dry: u8 /*18*/, pub recover: u8 /*3*/ }
pub const CONVERGE_RUNS: u32 = 8;
pub fn sweep_line(vapor0: i32, elev: &[i16], is_sea: &[bool], old: Option<&[i8]>, out: &mut [i8], p: &Wind) -> u32 {
    let (mut vapor, mut prev, mut conv) = (p.base_vapor as i32, 0i32, 0u32);
    for i in 0..elev.len() {
        let e = elev[i] as i32;
        if is_sea[i] { vapor = (vapor + p.refill as i32).min(255); }
        let rise = e - prev;
        let raw = if rise > 0 { let rain = ((vapor * rise * p.rain_k as i32) / 1000).min(vapor); vapor -= rain; rain.min(127) }
                  else if rise < 0 { -((-rise * p.lee_dry as i32) / 100).min(127) } else { 0 };
        if !is_sea[i] { vapor = (vapor + p.recover as i32).min(255); }
        let new = raw.clamp(-128, 127) as i8; out[i] = new;
        conv = if old.map_or(false, |o| o[i] == new) { conv + 1 } else { 0 };
        if old.is_some() && conv >= CONVERGE_RUNS { return i as u32; }
        prev = e;
    }
    elev.len() as u32
}
```

- **生成期**：对每行（西/东风按行，南/北风按列）`sweep_line(from=0, old=None)` → `shadow[y][x]`（i8，−128..127）；对 `shadow` 做 3 行 `(1,2,1)/4` 平滑得 `shadow_s`（仅生成期）；`moist = clamp(moist_base + 60·coast_bonus + 50·river_bonus − shadow_s, 0, 255)`，其中 `moist_base = 110 + 90·n_m`、`coast_bonus = max(0, 1 − dist_coast/24)`、`river_bonus = max(0, 1 − dist_river/6)`（蓝图研究 §3.2/§3.3）。
- **编辑期**：只对 `dirty_lines: BTreeSet<u32>` 从 `max(0, x0−1)` 扫到收敛（连续 8 格与旧 `shadow` 相同即停，最坏 O(W)）；`moist += new_shadow − old_shadow`（差值叠加，不重做 3 行平滑）；这样“拆山后沙地回草原、堆山后背风变干”局部生效（T-WG-09/10）。
- **湿度公式统一（D-04）**：删除 `biome.base_moist` 参与 `moist` 计算（避免双重计湿、符号相反）；`moist` 是唯一权威；运行时降雨/蒸发/火烘直接对 `moist` 加减 `rain_offset/dry_offset`（不另存）。`shadow` 不入档、不入热层（A-01/D-01）。
- **P1 风带扫掠（可选的更廉价模型，25 式）**：水面 `humidity += 5·modifier·stepLength`；陆地损耗 `max(h/(10·modifier),1)·stepLength`；地形雨 `max(h[i+step]−h[i],0)·(h[i+step]/70)^2`；翻越 `h > 85`（`MAX_PASSABLE_ELEVATION`）把剩余水汽全部倾倒（雨影）；`temp < −5` 跳过（`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52,80-90`）。04 的完整气候合成（Hadley/ITCZ/地中海/大陆度季节/风速标量；`climate-simulation.lua:82-115,117-128,244-275`、`calculate-continentality.lua:105-116`）列为 P1 可选，参数示例：`TEMP_DELTA_PER_KM=4.3`、`BASE_RAINFALL=70`、`rain clamp [0,350]`、`climate_grid_size=256`（`04-songs-of-foss:sote/game/climate/utils.lua:168-171`、`sote/game/entities/world.lua:95`）。

### 5.3 参数表（`climate.ron` 与 `worldgen.ron` 默认值）

| 参数 | 默认 | 范围/说明 |
|---|---|---|
| `wind.{dir,base_vapor,refill,rain_k,lee_dry,recover}` | `West, 200, 40, 12, 18, 3` | 蓝图研究 §5.1；`converge_runs=8` |
| `north_c / south_c` | −12 / 34 ℃ | 可参数化为“赤道在中” |
| `lapse_c_per_m` | 0.35 ℃/m（压缩高程等效） | 0.25–0.5；唯一来源 |
| `sea_blend_dist / sea_blend` | 8 格 / 0.5 | 近海缓冲 |
| `temp_noise_amp` | 2.0 ℃ | 0–4 |
| `moist_base / n_m_amp / coast_bonus / river_bonus` | 110 / 90 / 60 / 50 | 距海 24 格、距河 6 格 |
| `shadow_smooth` | `[1,2,1]/4` | 仅生成期 |
| `seasons` | 春 0t/+0℃/1200‰；夏 100/+7/800‰；秋 200/−3/1000‰；冬 300/−12/600‰ | 季节系数用千分比整数 |
| `season_amp_permille` | 1000（v1 全图） | P1 可按纬度 `0.4+0.6·|lat|` |
| `ice.freeze_c / thaw_c / river_freeze_c` | −2 / +3 / −4 ℃ | `state.ice` 薄/厚：`thin_seasons=1, thick_seasons=2, thin_break_permille=50` |
| `climate_cell` | `clamp(size/4,128,256)` | 2048² 初用 256²（1/64），是否升 512² 见 §11 |
| `drought_seasons / drought_moist / fire_danger_threshold` | 2 季 / 60 / 600‰ | 生态事件初值 |

### 5.4 粗格气候 `ClimateGrid`（128²/256²）与 LOD

`ClimateGrid { c, cell_shift, temp_sea: Vec<i8>, precip: Vec<u8>, humidity: Vec<u8>, wind_dir: Vec<u8>, wind_speed: Vec<u8>, season_amp: Vec<u8>, npp: Vec<u16> }`：采样用四格双线性 `fx=(x+0.5)/cell_shift−0.5`（与 `04-songs-of-foss:sote/game/climate/utils.lua:124-152` 同法），越界 clamp；逐格 `temp = sea_temp + noise − lapse × elev_m`；`npp` 每季（100 tick）重算，服务 §6.3 承载力与远区积分。**缺陷规避**：04 的 `calculate-grid-elevation.lua:35` 把每粗格高程写成“最后一个 tile 的高程 ÷ 格内 tile 数”而非平均（蓝图研究 §2.2 已核实）——自研必须 `sum / max(1, land_cells)`，否则雨影/风速项被压小约 15 倍。**一致性**：v1 允许多数情况用全分辨率 O(n) 公式；当 size=2048² 或开启天气/NPP/季节振幅时切到 `ClimateGrid`；两者在 1024² 上 `temp` 差 ≤2℃、`moist` 差 ≤8（0–255）覆盖 99% 格作为 CI 容差（T-WG-14）。**更新**：`temp_sea/precip/humidity/wind/season_amp` 生成一次，编辑后只标脏受影响粗格，季节切换懒重建；`npp` 每季重算或 `veg/biome` 大改时标脏。

### 5.5 轻物理 vs EBM/水汽/碳循环：D-08 的边界

- **默认**：轻物理（纬向基温 + 高程递减 + 近海缓和 + 单一 `sweep_line` 雨影 + 距海/距河 + 数据表群系）。**可选二阶段**（仅当“气候变化/行星改造”成为主线玩法）：粗格 EBM（02 式 `T_new = (C·T + (in−out)·(86400/6) + 邻格流)/C`，6 次子迭代，`src/planet/heat_transfer.rs:50-102`）、水汽 4 次子迭代（`src/planet/water.rs:68-80`）、碳—氧账本（`src/planet/biome.rs:128-188`、`src/planet/atmo.rs:89-105`）；启用前提：① 固定步长、双缓冲、只写自己（owner-computes）；② SI 单位表 + 量纲测试（`05-stella-dei` 温室错 10⁹、热传导几乎无效是实锤教训）；③ 质量/能量/水守恒断言与单点金值；④ 只改 `ClimateGrid` 粗格并重新上采样，不逐 tick 改每格。**室温/基线**：`02-gaia-maker:assets/planet.params.ron:413` 的 150 周期预热只属于“行星改造模式”，默认模式不做预热。

**证据锚点（本节）**：`04-songs-of-foss:sote/game/climate/utils.lua:124-196`；`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116`；`04-songs-of-foss:sote/game/climate/climate-simulation.lua:82-128,244-275`；`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52,80-90`；`26-worldengine:worldengine/simulations/temperature.py:90-95`、`precipitation.py:31-109`（无雨影反例）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:3642-3725`（上风高差雨影，弱证据）；`02-gaia-maker:src/planet/heat_transfer.rs:50-102`；`05-stella-dei:src/simulation/planet.zig:702-714,819-822`；`w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:72-78`（闭源，仅方向）。

---

## 6. 生态底座：群系、植被演替、承载力接口与事件分频

> 本册只写“生成期数据表 + 运行期慢变量 + 与文明/元素的接口”；物种目录、Auto-Evo、故事与文明细节归第 04 册。

### 6.1 群系分类器：后者覆盖（`priority` 升序）+ 首位无条件兜底（D-07/M-02，〔R0:C-01/H-01〕）

**事实与裁决口径**：`04-songs-of-foss` 的 `recalculate-biomes.lua:18-109` 循环内只有 `t.biome = b` 没有 `break`，实际是**“后匹配覆盖前者”**（列表最后匹配者生效；`rocky-wasteland` 排首位只是被后续命中覆盖的兜底；`bog/marsh/swamp` 因 `has_marsh` 全仓恒 false 永不可达；`biomes-loader.lua:429-472` 的 42 条顺序表）。主报告曾误写“第一匹配者胜出”、草稿 04 曾写“第一匹配”，均须更正。D-07 与主进程 **M-02 最终口径（`SHARED_CONTEXT.md` §5）**：**后者覆盖**——`biomes.ron` 按 `priority` 升序逐条检查，命中继续、后匹配覆盖前者；无条件兜底 `meadow`/`rocky-wasteland` 置首 `priority=0`；校验可达性/唯一 `priority`/遮蔽报告；**不得写成“命中即 break”**。04 §2.6 为 owner 写法，03 §4.10 的 `biomes.ron` 语义必须同步。`26-worldengine` 的 `"bare rock"` 无注册类会在序列化时抛错（`worldengine/simulations/biome.py:111`、`worldengine/biome.py:271-284`），加载期必须拒绝未注册 id。自研的确定性规则：

```rust
pub struct BiomeRule { pub id: u8, pub name: String, pub priority: u16, /* 升序；0 = 无条件兜底（首位）；越大越晚匹配、最终胜出 */
    pub min_temp: i16, pub max_temp: i16, pub min_rain: u16, pub max_rain: u16,
    pub min_elev_dm: i16, pub max_elev_dm: i16, pub min_slope: u8, pub max_slope: u8,
    pub min_soil: u8, pub max_soil: u8, pub min_veg: u8, pub max_veg: u8,
    pub fuel: u8, pub seed_bank_permille: u16, pub regen: u8, pub years_to_mature: u8,
    pub degrade_to: Option<u8>, pub degrade_moist: u8, pub albedo_q8: u8, pub habitability_q8: u8 }
fn classify_biome(f: &CellFeatures, rules: &[BiomeRule] /* 按 priority 升序；rules[0] 为 priority=0 的无条件兜底 */) -> u8 {
    let mut out = rules[0].id;                              // 首位兜底（meadow / rocky-wasteland）
    for r in rules { if r.matches(f) { out = r.id; } }      // 命中继续、不 break：后匹配覆盖前者（D-07/M-02）
    out
}
```

- **规则集**：v1 采用草案 03 的 **26 条规则 = 16 陆地 + 10 水体/冰**（`deep_sea, shallow_sea, reef, lake, pond, falls, river, stream, estuary→shallow_sea, ice` + `swamp, volcano, alpine, mountain, plateau, beach, tundra, pine, rainforest, forest, grove, desert, badlands, savanna, grassland, meadow`；蓝图研究 D-05 计数更正：不是“23 种”也不是“20+6”）。`estuary` 保留 `BRACKISH` 标记；陆地无条件兜底取 `rocky-wasteland`/`meadow` 二者之一置首 `priority=0`（内容表定，加载期校验存在且条件恒真）。
- **校验（〔SHARED_CONTEXT M-02〕）**：`priority` 唯一且按升序存储；首条 `priority=0` 且无条件兜底；每个 `BiomeId` 至少一条规则且在标准种子集（135/136/3271 等）覆盖率 >0；**遮蔽报告**——统计每条规则命中后被后续规则覆盖的比例，任何群系命中率 >0 但最终覆盖率 =0（如 04 的 bog/marsh/swamp）即加载失败；规则阈值量化后比较，`NaN` 一律不匹配；`degrade_to` 无环。矩阵（25 的 5×26、26 的 7×8 Holdridge）与 `Köppen`/`Holdridge` 只做**派生**（展示/生态查询），不新增每格字节；软混合（`03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575` 的 `presence` 归一）只作 `foraging_capacity/arability` 的派生权重，不改 `biome u8`。
- **性能**：先缓存该格气候/坡度/土壤/植被特征再匹配（避免 04 的每格 42 次重复双线性插值）；生成期 O(N·R) 一次可接受，运行期只在显式重算作业（T2/T3）时跑。

### 6.2 植被功能型（派生）、顶极演替与火后恢复

**不新增每格字节**：用派生函数 `pft_mix(biome, veg, tree) -> [u8; 4]`（灌木/草/针叶/阔叶权重，0–255 归一）供生态（食草动物/ NPP）与渲染（色板）查询；参数表 `pft_base` 放 `biomes.ron`（例如阔叶林 `[灌木 10, 草 30, 针叶 10, 阔叶 50]`）。04 的四功能型乘子模型（基准 30000/40000/30000/50000、60000 软上限归一、月度弛豫 `v += (ideal−v)·0.005`，e 折约 16.7 年；`plant-simulation.lua:38-86,190-232,438-500`、`sote/main.lua:96`）作为生成期理想值与调参依据；运行期 `veg` 以 10 tick 再生（更贴游戏节奏）而非仅更新“定居省”（04 只对 `settled_province` 做月度弛豫，未定居区永停生成值，`world.lua:405-420`——自研改为“活跃/半活跃块 + 扰动标脏 + 年度轮询”）。**必测**：04 的 `plant-simulation.lua:155-156` 在 `if sand >= sand_max` 分支里算 `clay_aeration_loss`（应比较 clay）——自研每个乘子独立函数 + 属性测试（clay 超阈必影响 clay 损失、sand 超阈不得影响 clay）。

**混合演替（专题 02 冲突 3 裁决）**：顶极不落盘，由 `biome + 位置哈希 + 该群系允许的植物功能型` 推导（01 式 `climaxOf`，`src/simulation/nature/succession.ts:72-124`；`TREE_SPACING=5`）；扰动只写 `EcoDynamic.recover: u8`（剩余季度 0–255）与 `grazed: u8`：

```text
on_disturb(cell, cause ∈ {Fire, Lumber, Build, Magic}):
    seeded = chance(derive_seed(seed, SystemId::FIRE, cell_key(cell), tick, SaltTag::SEED_BANK), 1000, biome.seed_bank_permille)
    eco.recover = seeded ? biome.years_to_mature * 4 : 0       // 最大 5×4 = 20 季度，u8 安全
    if !seeded { state[7:4] = 1; /* 退化阶段（〔R0:C-01/STATE-03〕，写入者 ECOLOGY）；后续按 degrade_to 走 */ }
    mark_active(chunk_of(cell))
each_season(tick % 100 == 0):
    if recover > 0 { recover -= 1; veg += regen_step(progress = 1 − recover/(years_to_mature*4)) }
    else if 6 格内有成熟同类林 && chance(derive_seed(seed, SystemId::ECOLOGY, cell_key(cell), tick, SaltTag::WIND_SEED), 1000, 100) { recover = years_to_mature * 2 }
    if 未留种 && 连续 2 季 moist < biome.degrade_moist { biome = degrade_to }
    if 已退化 && 连续 2 季 moist ≥ degrade_moist + 20 { 升级回原群系（迟滞 20）}
```

**火后规则**：熄灭时按 `seed_bank` 判留种（成功 `recover = years_to_mature×4`、失败退化）；中途再着火 `recover = 0` 按失败处理；`state.fire=2` 表示焦土（未恢复）。火蔓延概率用整数表：`SPREAD_LUT[fuel] = round(1000·0.08·(fuel/255)^1.5)`（上限 80），乘风因子（顺风 30/侧风 10/逆风 3，斜角 ×7/10）、坡度因子（上坡加速，`01` 的 `exp(1.5·slope·rise)` 0.4–3 可用 16 档整数 LUT 近似）、`(255−moist)/255`、`(512−grazed)/512`；由 `chance(derive_seed(seed, SystemId::FIRE, cell_key(nb), tick, SaltTag::SPREAD), permille)` 判定（`FIRE` 0x0010，周期 1；`C-02/SYS-0010`）。燃料消耗 `left -= 1`、`veg -= burn_rate`、`tree` 每 4 tick −1、四邻 `heat += 4`（`HeatSources`）、`moist -= 6`；遇水/冰立即熄；`corner_passable` 阻止斜穿两块山岩。**燃速随倍速不变**：所有“每 tick/每 4 tick”的消耗显式乘周期长度或按 `tick` 判定（`06-rim-rs:plant.rs:193-197` 正确示范；`01` 的墙钟秒驱动是反例）。

### 6.3 NPP、承载力与“生态 → 文明”滞后接口

- **生产层（NPP/觅食口径）**：`ClimateGrid.npp`（u16，每季重算）由 `Te = (18·T_warm − 10·T_cold)/(T_warm − T_cold + 8)`、温度权重查表（替 `exp`，04 用 `1/(1+exp(−0.2(Te−10)))`）、`pp = w·(0.5·grass + 0.4·shrub + 0.3·broadleaf + 0.2·conifer)`、`wood = w·(0.3·conifer + 0.2·broadleaf + 0.1·shrub)`、猎物 `0.125·(pp+wood)`、果/种/海产/真菌分配（`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148,184-238`）生成；`Region.foragers_limit` 明确定义为**“每季可采食热量总量”**而非人口上限，人口上限 = `foragers_limit × 消费效率 / 人均需求`，换算系数同表。
- **分布层（栖息地权重）**：`habitat_score_q10 = Π range_fit_q10(feature, lo, hi)`（Q10，0–1024；多项式查表），`carrying_capacity = Σ (habitat_score · per_cell) >> 10`，再 `min(global_cap)`；`range_fit` 用梯形隶属 + ε 下限，避免纯乘积断崖（专题 02 冲突 5 裁决）。`CapacityCache` 键 `(SpeciesId, RegionId)`，值含 `env_version = hash(season_index, edit_revision, fire_revision)`，任一变化整体失效；区域用 32×32 或 64×64 块，每季只重算环境变化的块。
- **滞后单向接口（必须写入 04/08 章接口契约）**：`RegionSnapshot { foragers_limit, habitability, carrying_capacity, forage_targets }` 每月/季冻结一次；文明只读上一期快照，不读本 tick 生态值；反向影响（定居/农田/砍伐/火）走显式 `WorldMap::edit` 或生态事务记 `grazed/harvested`，形成“生态 → 文明 → 生态”的有延迟闭环，避免 `02-gaia-maker` 的半周期隐式滞后（`src/planet/mod.rs:135-151` 中 `update_civ_energy` 用上周期环境、`sim_civs` 又读本周期生物量）。

### 6.4 生态事件（瘟疫、蝗灾、干旱、火山/核爆改群系）

- **统一事件模型**：每个事件 `{ kind, source, start_tick, remaining, target, state: u8 }` 入 `SparseEvents`（BTreeMap/有序 Vec），必入档、带 `event_id` 与可观测计数（`PlagueStarted/Ended/LocustStarted/Ended/DroughtStarted`），**禁止“有规则无入口”的空函数**（`02-gaia-maker` 的 `cause_plague_random` 为空实现，`src/planet/plague.rs:36,46-95`）。
- **瘟疫**（聚落级，02 式状态机）：`target_pop = pop×(1 − lethality[stage])`，每周期 `pop -= (pop − target/2)·speed[stage]`；工业时代后向最大未感染聚落传播下一阶段；治愈/免疫 2 年；触发入口：神力、商路、迁徙、随机检定。
- **蝗灾**（**[自研设计]**，42 份 SUMMARY 与核心 REPORT 全库零实现）：`LocustSwarm { cell, n: f32, heading, remaining_days }`；每日 `n *= 1 + growth·f(rain, temp, veg)`，`n < 1` 移除，`n > 阈值` 分裂并顺风迁往高 `veg` 邻格；取食 `veg -= bite·n`、`grazed += 96`、农田 `crop_loss += …`；死亡来自降雨/低温/天敌/药喷。参数全部放 `eco_events.ron`。
- **干旱/野火季**：连续 2 季 `moist < drought_moist` 且降水低分位 → `veg` 再生 ×0.5、`recover` 暂停、火险 +50%；`fire_danger = LUT(veg, moist, temp, wind) ≥ 阈值` → 火蔓延概率 ×2。**火/核爆改群系**：`02-gaia-maker` 对 Fire/NuclearExplosion 强制概率 1.0（`src/planet/biome.rs:194-265`）；本作采用更温和的“统一 `disturb(cell, cause)` + 退化/恢复”，仅在神力“焚尽/核爆”时允许强制降级。

### 6.5 更新频率与分频注册表（周期、错峰与 `SystemId` 一律以 〔R0:C-02/SYS-*、C-02/FREQ〕 为准，入 `data_hash`）

> R0 v0.3.1 冻结：周期只取允许表 1/2/3/4/8/10/16/40/50/100/400（事件驱动 `period=0`）；错峰用 `Stagger::IdMod`（连续稳定 ID）或 `Stagger::Hash(salt)`（与 ID 奇偶解耦），**不得**在代码散落 `if tick % 8 == 0` 或运行时 `rand()%N`；月 = 40 tick 为账期（经济/政权周期），季节仍为 100 tick（〔R0:C-02/SYS-0068/0069、SEASON 0x0074〕）。

| 系统（`SystemId`） | 周期（tick） | 相位/错峰 | 范围 | 备注 |
|---|---:|---|---|---|
| `ELEM`（0x0012） | 1 | 活跃块按 `ChunkIdx` 升序 + 固定工作量游标 | 仅活跃元素格 + 邻格 | 半活跃块 4 tick；休眠不更新；`elem_active_cells ≤64k@1024²`（`C-04/ENV-02`） |
| `FIRE`（0x0010） | 1 | `Burns` 活跃格有序 | 仅含 `Burns` 的块 | `HeatSources` 同步更新；`state.fire` 唯一写入 |
| `WATER`（0x0011） | 1 | 活跃块 | 活跃块 | 水深/枯水/冰态；`p=v/40` 概率门，不得浮点 |
| `AIR`/`HEAT`（0x0013/0x0014） | 1（活跃块）/4（全图低频，`variant=1`，`IdMod`） | 按块错相 | 活跃粗格块（`CELL=4`，Phase 2） | §7.7；与 `AirField` 合并存储 |
| `VEGETATION`/`GRAZE`（0x0061/0x0062） | 10 | `IdMod`（活跃块） | 活跃+半活跃块；远区积分 | `grazed` 每 10 tick −1；`veg/tree` 再生 |
| `CLIMATE`（0x0017）/`SEASON`（0x0074） | 100 | 季节边界 `phase=0`；块轮询 | 全图按块 | 只写 `state.ice`/`flags.SNOW`/`moist`，不写 `temp` 基准 |
| `ClimateGrid`（含 NPP） | 100（懒重建 + 脏块） | 季节切换触发 | 256² | 生成后仅编辑/季节触发；`C-04/ENV-05` 目标 <2 ms `[推断]` |
| `REHYDRO`（0x0019） | 事件驱动（`period=0`） | 编辑批次合并 + 固定格数分帧 | 受影响行/自适应 bbox | §4.4；`BUD-ENV-B` |
| `ECOLOGY`（0x0060）/`YEAR_LEDGER`（0x0075） | 4 / 100（季事件）/ 400（年） | 按区域 / 年切换 | 全图粗查 | 账本 11 项（草案 04 §6）；`EVO`（0x0076）默认关闭 |
| `INTEGRATE`（0x0018） | 8 | `Hash` 按块坐标错相 | 全图非活跃块 | **默认关（`enabled=false`）**；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`（同函数固定工作量分帧）；必须与逐步精算等价或通过 D9 等价测试（D-02/D12-08）；激活前 `catch_up`（〔R0:C-02/SYS-0018、C-04/GATE-04〕） |
| `WIND`（0x008B） | 8 | `Hash` | 全图/按块 | 驱动 `sweep_line` 与火蔓延（§5.2） |
| 月账期（40 tick） | 40 | `IdMod(settlement_id/realm_id)` | `ECONOMY`/`REALM` 等（0x0068/0x0069） | 本册只提供 `RegionSnapshot` 月/季冻结值（§6.3） |

**证据锚点（本节）**：`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`；`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`；`26-worldengine:worldengine/simulations/biome.py:10-116`；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,272-288`；`01-ashfolk:src/simulation/nature/succession.ts:24-32,72-124,180-211`、`src/simulation/nature/fire.ts:304-331,386-401`；`02-gaia-maker:src/planet/biome.rs:194-265`、`src/planet/animal.rs:20,44-120,189-235`、`src/planet/plague.rs:46-95`；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:383-445`；`16-veloren:rtsim/src/rule/replenish_resources.rs:11-52`（资源丰度因子 + 轮转回补，P2 可选）。

---

## 7. 元胞与网格物理：稀疏元素覆盖层（新增 19 章的核心）

### 7.1 双层权威与桥接契约（A-02 细化，〔R0:C-01/W-02/W-05、C-03/CRATE-05、C-03/SAVE-18〕）

**定位**：主世界不做像素落沙、不做瓦片级气压、不做全图落沙 CA。04 章的热层（`water`、`state.ice`、`state.fire` + `Burns`、`veg`、`tree`）与气候（`temp`/`moist`）是地形尺度慢变量/大范围现象的**唯一权威**；第 19 章只定义**“可流动/可扩散/可反应的覆盖物质层”**（熔岩、油、酸、毒气、烟、蒸汽、沙/泥、灰、冰、魔力/腐化等）。

| 维度 | tile 层（03/04，热层 16 B） | 元素层（19，稀疏 `ElemChunk`，`wb_world::elem`） |
|---|---|---|
| 管什么 | 水深、冰厚、火态、植被、树、`flow_dir`、湿度、基准温度 | 瞬态/局部/移动物质：熔岩、油、酸、毒气、烟、蒸汽、沙泥、灰、冰、魔力/腐化、预热/火花等 |
| 时间尺度 | tick–年（分频 1/10/100/400） | tick（活跃块每 tick，半活跃 4 tick） |
| 存储 | `ChunkHot` + 暖层 `EcoDynamic` | `ChunkWarm.elem: Option<Box<ElemChunk>>`（4 B/格持久 + 0.125 B/格瞬态 `moved`，仅活跃 32×32 块；`C-01/W-02`） |
| 权威 | 火/水/冰/植被/树的最终值 | 元素格自身；对 tile 的影响只经桥接函数 |
| 存档 | 必存（段 18A/18B） | 只存非空 `ElemChunk` 持久部分，段 18 独立子区 **18C**（`C-03/SAVE-18`）；`AirField` 等派生场不入档 |
| crate 归属 | `wb_world::chunk`（`C-03/CRATE-05`） | `wb_world::elem`（`wb_world` 内模块，owner 19，不另建 crate；`wb_world` 仅依赖 `wb_core/wb_api/wb_data`） |

**三个受控接口（A-02）**：元素层与主世界只经 `HeatSources`、`water`、`Burns` 三个受控界面交互，外加一个“批量桥接冲刷”函数；**禁止**元素层直接改 `biome/elev/water` 而不经桥接；**禁止** tile 层每 tick 扫描元素层；**禁止**两套水/火各算各的。

桥接规则（写入第 19 章“与 03/04 的契约”，在 CA 提交阶段末尾批量调用，避免写-写竞争）：

1. **元素 → tile（`bridge_to_tile(world, cell, kind, amount)`，去重、按 cell 升序）**：
   - `Water` 落到格上：若 `water == 0 && 陆` → `water = min(water + amount, 3)`（小水洼，不触发 `rehydro`）；若 `water > 0` → `water = min(water + amount, 255)`；若该格有火 → `state.fire = 0` 并 `Burns.remove(cell)`；元素水量累计超 `merge_threshold = 32` → 合并进 tile 并移除元素（避免双份水）。
   - `Lava` 接触 `water > 0` 或 `state.ice != 0` → 生成 `Steam` 元素 + 接触格 `water = 0`（或减半）、可选 `elev += 2 dm`（冷却成岩）；相邻可燃格 `state.fire = 1` 并建 `Burns` 条目。
   - `Ice`/低温 → `state.ice = 1/2`（薄/厚）；`Snow` 元素 → `flags.SNOW`（与 `state.ice` 不同物）。
   - `Acid` 溶解 `tree/veg` 或可腐蚀群系 → **必须走 `WorldMap::edit(EditKind::SetTree/SetVeg/…)`**（保证 `EditLog`/`revision`/`dirty` 一致，03 §7.1 铁律）。
   - `Smoke/Steam/Ember` 不直接改 tile；`Ember` 只做火苗/热源（可选 `HeatSources` 增量），tile 级火仍由 `Burns` 管（燃料/留种/恢复）。
2. **tile → 元素（`spawn_from_tile`，事件驱动，不扫全图）**：`Burns` 熄灭/点燃时按需生成少量 `Smoke`；河/湖水面在 `HeatSources > 60℃` 附近蒸发 → `Steam`；神力笔刷（`Lava/Acid/Sand/Water` 写元素格；`Water` 神力写 tile `water`；`Fire` 神力写 `Burns`）；P1 天气雨滴/雷电 `Spark`。
3. **禁止**：元素层直接改 `chunk.biome/elev/water`；tile 层每 tick 扫元素层；两套水/火各算各的；元素层写 `world_hash` 之外的派生（`AirField` 不入档、可重建）。

**为什么不让元素层接管全部水**：全图水 CA 每 tick 成本过高（`20-powder-toy` 仅 612×384 像素且单线程 60 FPS 已吃满）；水的 `flow_dir`/`rehydro`/寻路游泳/帆船依赖 tile `water` 与 `flow_dir`（09 章）；存档与 `world_hash` 已把 `water` 纳入热层。元素水只做小股/瞬时（雨滴、蒸汽凝结、破冰溢水），超阈值并入 tile。

**天气/灾害/神力的 owner 边界（VR-25 落点）**：`WeatherKind` 13 种、`WeatherState`/`WeatherCell`、雷暴/风暴/沙尘暴时长与风力常量、灾害 FSM、41 项神力与 `PowerOp` 参数以 **21 章与 `research-weather-disaster-powers.md` 为唯一 owner**；本册只引用接口与预算键：`WEATHER`（0x0015，8 tick 平流 / 40 tick 全球态重抽，只改 `moist`/`SNOW`，不改 `shadow` 与 `temp` 基准，`C-04/ENV-01` 天气子帽 ≤0.13 ms 计入 2a）、`HAZARD`（0x0016，事件驱动，所有地形改动走 `WorldMap::edit`、独立 `HazardId`）、`POWER`（0x0003，阶段 1）、`WIND`（0x008B，§5.2）；天气/灾害状态入段 16C（〔R0:C-02/SYS-0015/0016/0003/008B；C-03/SAVE-16；C-04/ENV-01〕）。

### 7.2 数据结构、元素表与 `ElemCell` 编码

```rust
pub const ELEM_CHUNK: usize = 32;                 // = CHUNK；ELEM_BLOCK（〔R0:C-01/K-03〕）
#[repr(C)]
pub struct ElemChunk {                            // 4 KiB 持久（〔R0:C-01/W-02、INV-07〕）；无 present 位图
    pub kind: [u8; 1024],                         // 0 = Empty；1..=255 元素 id（稳定，禁止改名/改序）
    pub aux: [u8; 1024],                          // 生命/朝向/颜色变体/元素私有标志；语义由元素表 state_semantics 声明
    pub temp_cx10: [i16; 1024],                   // 0.1℃ 元素温度（i16，覆盖熔岩 1200℃）；不是 LUT 索引
}
const _: () = assert!(core::mem::size_of::<ElemChunk>() == 4096);
pub struct ElemChunkRuntime { pub moved: [u64; 16] }   // 128 B/块（0.125 B/格）瞬态：每 tick 重建、不入档、不入每格预算
pub struct ElemLayer {
    pub chunks: BTreeMap<ChunkIdx, ElemChunk>,     // 稀疏；按 ChunkIdx 升序迭代（确定性；不用 HashMap 迭代）
    pub moved: BTreeMap<ChunkIdx, ElemChunkRuntime>,
    pub backlog_blocks: u32,                       // 本 tick 因预算延后的块数（欠账可见，elem_backlog）
    pub elem_active_cells: u32,                    // 本 tick 活跃元素格数（≤64k@1024²，C-04/ENV-02）
}
```

- **为何用 `temp_cx10: i16` 而不是 LUT 索引**：〔R0:C-01/W-02〕冻结 `kind u8 + aux u8 + temp_cx10 i16` = 4 B/格持久（4 KiB/块，`size_of::<ElemChunk>() == 4096`）；`i16` 以 0.1℃ 为单位覆盖 −3276.8…3276.7℃，无刻度损失地容纳相变阈值 0/100/250/300/700/1200℃ 与熔岩 1200℃。瞬态 `moved` 128 B/块（0.125 B/格）每 tick 重建、不入档、不入每格预算——故元素层合计 4.125 B/格（R0 W-02；PB §3.1 口径），但每格持久预算仍是 4 B（A-02）。**无 `present` 位图**（R0 v0.3.1 已裁定），块内遍历直接跳过 `kind==0`；典型非空率 <20%，1024 格/块的固定扫描成本可接受。
- **MVP 元素（10 种，专题 03 裁决）**：`Lava`（高温、慢流、遇水成石/蒸汽）、`Oil`（可燃、浮水）、`Acid`（腐蚀地形/生物、有限寿命）、`PoisonGas`（扩散、伤生物）、`Smoke`（上升、衰减）、`Steam`（上升、冷凝成水）、`Sand/Mud`（粉末、可被水冲）、`Ash`（沉积、肥力）、`Ice`（冻结水面、融化成水）、`Mana/Corruption`（扩散、改变植被/生物，可 Mod 扩展）。**v1 24 元素表（蓝图研究 §4.2，数据表目标；目标 64、`u8` 上限 255）**：`Empty(0), Stone(1), Wall(2), Ice(3), Snow(4), Wood(5), Leaves(6), Ash(7), Sand(8), Soil(9), Gravel(10), Salt(11), Seed(12), Water(13), Lava(14), Oil(15), Acid(16), Mud(17), Steam(18), Smoke(19), Gas(20), Ember(21), Spark(22), Magic(23)`。`Ember` 是短命火苗/热源，不替代 `Burns`。
- **`ElementDef`（`gridphysics.ron` + `elements.ron`）字段**：`id: u8, name, category: Empty|Solid|Powder|Liquid|Gas|Energy, density: u16（空 0、空气 1、水 1000、沙 1600、熔岩 2500）, speed_mps_x10: u16（→概率门 p=v/40）, dispersion: u8（1–8，水平扩散半径，液体上限 4 格 = 16 m）, viscosity: u8, flammable: u8, heat_conduct: u8（0–255，默认 128，概率门 /250）, heat_capacity: u16, default_temp_cx10: i16, high_temp_cx10/high_target, low_temp_cx10/low_target（相变阈值+目标，0.1℃）, life_ticks: u16, corrosive: u8, blocks_air: bool, movable: bool, aux_semantics: enum（Life/Orientation/ColorVariant/…，明确 `ElemChunk.aux` 各位含义）, color_ramp: [u8; 4], flags: bitflags（EMITS_LIGHT/BUOYANT/EXPLOSIVE/ACID/STATIC/SEED/MAGIC）`。加载期校验：`id` 唯一、目标存在、`speed_mps ≤ 40`、`dispersion ≤ 4`（液体）、`floor > 0`、flags 合法。

### 7.3 更新顺序与确定性（顺序确定型 CA）

```rust
// 每 tick，对到期活跃元素块（ChunkIdx 升序；半活跃块每 4 tick；预算游标见 §2.2）
fn grid_physics_tick(w: &mut World, tick: Tick) {
    let active = w.elem_active_blocks();                  // 位图/紧凑 Vec<ChunkIdx>；有元素/上 tick 变化/邻场脏/被神力编辑
    w.air.update_active(&active, tick);                   // Phase 2：粗格场，双缓冲读旧写新后 swap；v1 无
    for c in w.elem_active_cells_sorted(&active) {        // 1) 过渡：热传导（概率门/整数）+ 阈值相变；变类型后本 tick 不再 update/move
        w.transition_phase(c, tick);
    }
    for c in w.elem_active_cells_sorted(&active) {        // 2) 反应：查 ReactionTable[a] 索引
        if w.elem[c].kind != Empty { w.react_phase(c, tick); }
    }
    w.move_phase(&active, tick);                          // 3) 移动：粉末/液体/气体/能量；x 方向随 tick&1 奇偶翻转
    w.bridge_flush(tick);                                 // 4) 桥接 tile：批量、去重、按 cell 升序；写 HeatSources/water/Burns/WorldMap::edit
    w.elem.clear_moved_bits();                            // 5) 清 moved 位图（128 B/块）
}
```

- **阶段与遍历顺序**：`grid_physics_tick` 是阶段 2 `Phase::Environment` 的 2b 子步（〔R0:C-02/STAGE-02、C-04/STG-2B〕；SystemId：`ELEM` 0x0012、`AIR` 0x0013、`HEAT` 0x0014，归 `BUD-ENV-B`）。活跃块按 `ChunkIdx` 升序；块内按 `y*32+x` 行主序（`kind==0` 跳过，无 `present` 位图）；同一 tick 内固定 `Transition → React → Move → Bridge`。防重入用块级 `moved` 位图（无回绕）或 `u32` generation，不用 `21-sandspiel` 的 `u8 clock`（约 128 tick 回绕误跳，专题 03 避坑 7）。
- **随机**：一律无状态 `derive_seed(world_seed, SystemId::ELEM, cell_key, tick, salt)`（或 `stream(...)` 取同一流），`salt` 是固定 `SaltTag` 标签枚举（`DIAGONAL/REACTION/SPREAD/LIFE/MOVE/HEAT` 各一个常量），**不是计数器**；同一次调用内多次抽样由 `Rng` 内部状态推进（〔R0:C-02/HASH-01〕）。**禁止**用遍历序号/循环计数做随机（`03-worlds:TerrainCell.cs:960-980` 位置哈希思想）；同一 `(sys, entity, tick, salt)` 的随机消耗与分支无关（先判条件后取随机）；同一 `(x,y,tick,salt)` 在任意活跃集遍历顺序/线程数下同值——这是“活跃集剪枝不改变结果”的前提。
- **裁决四元组**：元素移动与反应冲突按 `(tick, phase, priority, 稳定ID)` 裁决（`OrderKey{tick, phase, priority, id}`，〔R0:C-03/ID-04〕）；同一目标格被多个元素争抢时，先写者成功，后写者重读目标失败则放弃（不覆盖）。
- **整数核心**：`kind/aux/temp_cx10`、格坐标、速度档、概率 `num/den` 全部整数；只有与气候 `temp/moist` 或粗格场交互时用查表/整数缩放，`sin/exp` 不进裁决路径。
- **跨平台**：哈希用 `wb_core::splitmix64`/固定算法（不用 `std::hash`）；`BTreeMap` 迭代稳定；`HashMap` 可查询不可参与遍历写世界（`C-02/HASH-01 ②`）。

### 7.4 尺度换算：速度 → 每 tick 概率门（A-03，范本公式）

**推导**：1 格 = 4 m，1 tick = 0.1 s，故“每 tick 移动 1 格”= 40 m/s。任何扩散/移动规则必须把速度 `v (m/s)` 换算为每 tick 概率 `p = v × 0.1 / 4 = v / 40`（或等价的冷却 `ceil(40/v)` tick 一次）；**任何“每 tick 扩散一格”的写法必须附换算依据**（A-03）。概率门用 `chance(derive_seed(world_seed, ELEM, cell_key, tick, SaltTag::MOVE), 40, v_x10)` 形式（整数千分比/分母）。

| 物质 | 参考流速 `v` | 每 tick 概率 `p` | 说明 |
|---|---:|---:|---|
| 水（Water） | 2 m/s | 1/20 | 平地/顺流；顺 `flow_dir` 不额外加速（河由 tile 水文学管） |
| 油（Oil） | 1 m/s | 1/40 | 浮于水、可燃 |
| 酸（Acid） | 1.5 m/s | 3/80 | 黏度略高于水 |
| 熔岩（Lava） | 0.5 m/s | 1/80 | 高黏度；冷却成 Stone |
| 泥（Mud） | 0.2 m/s | 1/200 | 高黏度 |
| 烟（Smoke） | 3 m/s | 1/13 | 上升 + 风平流偏置 |
| 蒸汽（Steam） | 2.5 m/s | 1/16 | 上升；冷凝 <100℃ 为 Water |
| 毒气（PoisonGas） | 2 m/s | 1/20 | 扩散；伤生物 |
| 魔力/腐化（Mana） | 0.5 m/s | 1/80 | 可 Mod 扩展 |
| 火蔓延（tile 级 `Burns`） | 顺风上限约 9.6 m/s | 约 0.24/tick | 范本：`p = 0.08·fuel^1.5·wind_f·slope·(1−moist/255)·(1−grazed/512)`，经 `SPREAD_LUT` 整数化 |

**水平铺展**：液体向左右各尝试 `1..=dispersion` 格（先近后远，仅目标更低或可置换）；`dispersion` 默认：水 5、油 4、酸 4、熔岩 2、泥 1，**上限 4 格（16 m）**（TPT 的 30 格在 4 m 尺度是 120 m，过大）。**粉末**：下方可入 → 落；否则随机先左后右的对角下（45° 堆角）；都不可则静止且移出活跃集直到邻格变化。**气体**：`BUOYANT` 且上方可入 → 上升；否则随机横向/斜向扩散 1 格；受粗格风速 `(vx,vy)` 平流（每 N tick 一次）；`aux` 中按 `AuxSemantics::Life` 解读的寿命递减。**能量/火苗**：`Ember` 寿命 10–30 tick（存 `aux`），每 tick 以 `flammable/255 × LUT(moist)` 概率点燃 4 邻可燃物，对邻格 `heat += 4`，遇水/冰/蒸汽熄灭；`Spark` 寿命 2–5 tick，可点燃 `Gas/Oil`。**不依赖风场的物质**：粉末/液体只做重力 + 密度交换；只有气体/烟/蒸汽/火花读粗格风场（Phase 2），这样气压场成本只在有气体的活跃块发生。

### 7.5 相变表、热传导与反应表（数据化，禁止跨元素硬编码）

**通用相变（4 阈值 + 目标）**：每元素 `high_temp_cx10/high_target`、`low_temp_cx10/low_target`（可选压力阈值）；`transition_phase` 先比温度再变类型，变类型后本 tick 不再 `update/move`（TPT 语义）。默认阈值（`gridphysics.ron`，0.1℃ 单位，`temp_cx10`）：`Water→Ice 0℃`、`Water→Steam 100℃`、`Ice→Water 0℃`、`Lava→Stone 700℃`、`Steam→Water 100℃`、`Oil→Ember 250℃`、`Wood→Ember/Ash 300℃`。v1 不做潜热；相变保留原 `temp_cx10`（避免“融冰瞬间升温”跳变）。

**热传导（整数、按热容加权成对通量，守恒）**：

```rust
fn conduct_pair(ta: i16, ca: u16, tb: i16, cb: u16) -> (i16, i16) {   // 温度单位 0.1℃；ca/cb 为相对热容
    let diff = ta as i32 - tb as i32;
    if diff == 0 { return (ta, tb); }
    let (ka, kb) = (ca as i32, cb as i32);
    let q = (diff * kb / (ka + kb)) / 4;      // /4 = 每 tick 传导率；a 给 b 的热量按 b 的热容份额加权
    ((ta as i32 - q) as i16, (tb as i32 + q) as i16)   // 成对修改：a.temp -= q, b.temp += q（能量守恒）
}
```

热传导触发可用 `chance(ca, 250)` 概率门（`HeatConduct/250`，`20-powder-toy:src/simulation/Simulation.cpp:2446-2506` 的采样率），但**不采用 TPT 的“8 邻域不同热容一起设成同温”等温化**（非严格守恒；专题 03 避坑 13）。显式扩散稳定条件：4 邻双缓冲 `diff_coeff × dt / Δx² ≤ 0.25`；Phase 2 若需要“熔岩烤热周围/冰面融化扩散”，只在活跃块上做每 4 tick 一次的 4 邻双缓冲整数扩散。**压力修正沸点**（`ctemph -= 2.0·pv`，`Simulation.cpp:2508-2517`）仅在有粗格空气场时启用，v1 用常数阈值。

**反应表（`reactions.ron`）**：

```rust
pub struct Reaction { pub a: u8, pub b: u8,            // b=0 表示与任意邻格/环境
    pub result_a: u8, pub result_b: u8, pub prob_permille: u16, pub temp_delta_cx10: i16,
    pub consume_a: bool, pub consume_b: bool, pub needs_heat_cx10: i16, pub tag: u8 }
// validate(): id 合法；prob_permille ≤ 1000；不得出现“无限自催化环”（a==result_a && b==result_b && ΔT==0 && prob==1000）；
//             守恒：产物质量（或声明的 external_pool 记账）≤ 反应物质量
```

v1 示例（12 条，节选）：`Water + Lava → Stone + Steam（1000‰, ΔT −200）`；`Water + Ember → Steam + Empty（800‰, −50）`；`Water + Ice → Ice（合并，200‰）`；`Steam + Ice/Snow → Water（300‰, +20）`；`Acid + Stone → Empty + Acid（100‰）`；`Acid + Wood/Leaves → Ash + Acid（150‰）`；`Lava + Wood/Leaves/Oil → Ember + Smoke（600‰, +80）`；`Ember + Wood/Leaves/Oil → Ember + Smoke（按 flammable 查表, +40）`；`Ember + Gas → Ember + Smoke（500‰, +100）`；`Spark + Gas/Oil → Ember（900‰, +60）`；`Salt + Water → Saltwater（100‰，v1 可省略→BRACKISH）`；`Seed + Soil+Water → Wood/Leaves（10‰，P1）`。**反面**：`20-powder-toy` 的 `FIRE.cpp:165-320`、`SPRK.cpp:56-150` 在代码里跨元素硬编码配对，新增元素常改 3–5 个文件（`reports/20-powder-toy/REPORT.md:952`）；正面是 `14-space-station-14` 的 `GasReactionPrototype` 按 priority 排序（`Resources/Prototypes/Atmospherics/reactions.yml`）。**守恒账本**：元素层维护 `kind` 计数/质量账本；神力/天气产生的物质走“外部池（ExternalPool）”记账，避免凭空造/灭。

### 7.6 性能预算、降级策略与存档

| 档位 | 单步上限〔R0:C-04/TIER-01…04〕 | 2b `grid_physics` 预算（常规/峰值）〔R0:C-04/STG-2B、BUD-ENV-B〕 | 活跃元素格上限/tick〔R0:C-04/ENV-02〕 | 活跃粗格单元上限/tick〔R0:C-04/ENV-02〕 | 备注 |
|---|---:|---:|---:|---:|---|
| 512² | P95 ≤2 ms | 0.25 ms（峰值） | 32k（12%） | 8k | 全图 262k 格，典型元素 <5% |
| 1024² | 常规 2.32 ms / 峰值 4.00 ms | **常规 0.25 ms / 峰值 0.50 ms**（并入 2 Environment：2a 0.30/0.60 + 2b → 常规 0.55 / 峰值 1.10；**不再单列追加，总单步仍 4.00 ms**） | 64k（6%） | 16k | 2b 内部建议 `ELEM` 0.40–0.50 ms、`AIR+HEAT` ≤0.10 ms（`C-04/ENV-04`，`[推算，待实测 GAP-P15]`） |
| 2048² | P95 ≤8 ms | 1.50 ms（峰值） | 128k（3%） | 32k | 超上限元素格按块轮转延迟到下一 tick，保持确定性“欠账” |
| 压力档 2048² | P95 ≤12 ms（尽力） | 2.5 ms | 256k | 64k | 尽力档，允许降级；超限走 `elem_backlog`（`C-04/ENV-03`） |

> **旧 PB 九行已 deprecated**：`PERF_BUDGET.md` §3.3 旧阶段表（`environment 0.30 ms`、2b `0.5–0.6 ms` 单列、总预算 4.5–4.6 ms、PathQueue/planning 冲突“待裁决”）按 〔R0:C-04/§4.2、R0-DEC-09〕 已重分配为 **8 阶段 + `Publish` I/O 子步**：1024² 常规 2.32 ms / 峰值 4.00 ms，2a 0.30/0.60、2b 0.25/0.50、2 Environment 0.55/1.10；GAP-P17 已关闭。R1 不得再写 4.5–4.6 ms 或“9 阶段/9 行”（〔R0:§4.2.1、§5.1 禁止事项〕）。

- **估算依据**：专题 03 §P8（16 活跃块 ≈ 0.82M 次简单运算 → 0.3–0.8 ms；64 块 ≈ 3.3M 次 → 1.1–3.3 ms；以 `kind==0` 跳过空格、非空率 <20% 时约 0.4 ms；全图 1024 块全活跃 52M 次 → 17–52 ms，必须分帧/降级为 04 解析式）。蓝图研究 §4.10 从 TPT 235k 粒子/16 ms 推算 60–100 ns/粒子、Rust SoA 目标 10–20 ns/格·步 → 64k 格 ≈ 0.6–1.3 ms，因此 R0 的 2b 峰值 0.50 ms `[推算]` 需“静止格跳过 + 场只算活跃块 + `C-04/DEG-02` 触发（>0.50 ms 或 >64k 活跃元素格 → 按块轮转欠账）”同时成立（GAP-P15）。**原型参照**：`【原型实测·开发机】`（PERF_BUDGET EV-P01…P04）1024² 全图简单 CA（u8 类型 + u16 能量）1.79 ms/tick、脏块 39 个 0.080 ms、161 个 0.408 ms；2048² 全图 7.74 ms/tick、脏块 342 个 0.982 ms——生产元素层每格更贵，M1 必须用 `wb_headless bench-elem` 回填 PERF_BUDGET（§5 GAP-P15，预留 EV-P 新号段）。
- **降级策略（确定性）**：超过活跃上限时按块轮转（固定 `ChunkIdx` 升序 + 游标），记录 `elem_backlog`（欠账可见，不静默丢更新；`C-04/DEG-02`、`C-04/ENV-03`）；极端全图着火/洪水退回 04 章 `Burns`/`water` 解析式与稀疏表。
- **内存**：1024² 全活跃最坏元素持久 4 MiB（4 B/格 × 1024 块）+ 瞬态 `moved` 0.125 MiB（128 B/块）；典型 5% 约 0.2 MiB；2048² 持久最坏 16 MiB；粗格场（Air+Heat 双缓冲 `CELL=4`）1024² ≈ 3 MiB、2048² ≈ 12 MiB（〔R0:C-04/MEM-02/03〕）。远低于 512 MiB 总预算（`【原型实测·开发机】` EV-P14：10 万实体 SoA 存档编码 1.22 ms / 解码 1.38 ms 的手写列式量级可作为元素层列式编解码的设计参照，避免逐字节 FNV-1a 的 5.52 ms 慢校验）。
- **存档与哈希**：`ElemChunk` 持久部分写入段 18 的子区 **18C**（块级存在位图 + 稀疏块，只存非空块；`C-03/SAVE-18`）；`moved` 不入档；段 10 `chunks_state` 存 `elem_active`/`elem_backlog`/块模式（`C-03/SAVE-10`）；`AirField`/`HeatField` 不入档（由元素层与气候重建）；`world_hash` 包含元素层持久部分（`kind/aux/temp_cx10`，不含瞬态 `moved`；`C-04/GATE-06`）；读档重建活跃集合并清零 `moved`。

### 7.7 粗格空气/压力场（Phase 2 可选）与 CPU/GPU 边界

**粗格空气场（TPT 五段式投影；分辨率由 R0 冻结为 `CELL=4`）**：`AIR`（0x0013）与 `HEAT`（0x0014）属阶段 2b，默认周期 1 tick（活跃块）+ `variant=1` 4 tick（全图低频，`IdMod`），双缓冲读写后 `swap`（〔R0:C-02/SYS-0013/0014、C-02/FREQ〕）。**粗格 `CELL=4`（4×4 世界格 = 1 粗格）：1024²→256²、512²→128²、2048²→512²**；Air+Heat 双缓冲 1024² ≈ 3 MiB、2048² ≈ 12 MiB（〔R0:C-04/MEM-02/03〕）；活跃粗格单元 ≤16k/tick@1024²（`C-04/ENV-02`）。Phase 2 用时每 tick 对活跃粗格块执行：常量 `AIR_TSTEPP=0.3, AIR_TSTEPV=0.4, AIR_VADV=0.3, AIR_VLOSS=0.999, AIR_PLOSS=0.9999, vorticityCoeff=0.1, advDistanceMult=0.7, ambientAirTemp=22℃`（`20-powder-toy:src/simulation/Air.cpp:260-330`）。① 3×3 高斯平滑（整数核 `[1,2,1;2,4,2;1,2,1]/16` 近似 `exp(-2(i²+j²))`）；② 散度→压力 `dp = vx[x-1]−vx[x+1]+vy[y-1]−vy[y+1]`，`p = mix(edge_p, p, 0.9999) + dp·0.3·0.5`；③ 压力梯度→速度，`v += d·0.4·0.5`，邻格 `blocks_air` 对应分量清零；④ 远距平流（遇 `blocks_air` 截断）；⑤ 涡量约束；然后双缓冲 `swap`。背景风来自 `WIND`/`ClimateGrid` 的盛行风（§5.2），粗格场只算局部扰动（爆炸、蒸汽、龙卷风等），无扰动时 ~20 tick 衰减回背景。**里程碑**：v1 元素层先落地；`AIR` 粗格场按 19 章里程碑启用（仍属 2b 预算、`CELL=4`；不再存在 16×16 瓦片 64×64 的替代口径）。

**CPU CA vs GPU（证据与裁决）**：

| 方案 | 代表项目与证据 | 优点 | 代价/边界 | 自研裁决 |
|---|---|---|---|---|
| CPU 顺序 CA（单线程） | `20-powder-toy` 612×384/235k 粒子/195 元素，固定顺序 + RNG 入快照 + 差分撤销（`Simulation.cpp:2292-2409`、`SnapshotDelta.cpp:5-30`）；`21-sandspiel` 300×300 CPU CA + 写戳 + 奇偶扫描（`crate/src/lib.rs:28-36,180-231`） | 确定性、可存档/撤销/回放、表达力强、可调试 | 全图每 tick O(n)，必须活跃集/分频 | **权威层（v1）** |
| CPU CA + GPU 流体（混合） | `21-sandspiel` 每格 4 B `Wind` 接口（`velocityOut.glsl:8-15`），回读 1 帧延迟，RG16F 错配隐患；规则里 `Math::random()` 破坏确定性（`species.rs:905,1024,1158`） | 视觉流体质感好 | 两套语义、回读延迟 | 可选视觉层，不参与裁决 |
| GPU 块 CA（BCA） | `22-sands-of-rust` 2×2 块 + 四相位步进网格 + 规则纹理（`shaders/compute.frag:46-122`、`src/rules.rs:14-61`） | 无写冲突、天然并行、WebGL1 可跑 | WebGL1 规则上限约 255；浮点相等匹配不可靠；无回读/存档；CPU 参考实现已与 GPU 漂移（`src/field.rs:40-61` 两相位 vs GPU 四相位） | **不做权威**；仅可做纯视觉叠加 |
| 全 GPU 粒子 | `24-alien` ~50 内核固定顺序 + CUDA Graph + 指针数组；随机来自主机 `rand()` 不可复现；无热/压/化学元胞场；GC 主机同步 | 百万级粒子/软体 | 非可复现、状态难存档、硬件门槛 | **不采用**（反例价值大于借鉴） |
| 瓦片级大气 | `14-space-station-14` LINDA 归档 + `GasMixture`（`AtmosphereSystem.LINDA.cs:11-40`、`GasMixture.cs:18-56`） | 分压/气密/反应最真实 | 9,000 行系统 + 15 TPS + 3 ms 墙钟预算 | 仅基地/地下城子玩法，不进主循环 |
| 房间级大气 | `10-project-porcupine` 房间泛洪 + 气体字典 + 房间对传热（`AtmosphereComponent.cs:92-120`、`TemperatureDiffusion.cs:228-253`） | 成本低、适合室内 | 拆分/合并分气、销毁用变化中 `TotalGas` 造气等缺陷 | P2 可选，须修正缺陷 |

**GPU 边界（硬规则，采纳主题 11/19 与 INBOX）**：权威状态 CPU；GPU 表示必须可从 CPU 重建；GPU 不持有唯一真相；着色器规则/相位/元素定义与 CPU 共用同一份 RON/生成代码；任何影响玩法/存档的量不在 GPU；验收“关掉 GPU 仍正确存档/回放”。GPU 只做视觉（烟/光/热浪/表面水波/粒子）。

**验收用例（黄金测试）**：① 熔岩遇水 → 石 + 蒸汽 + 水量减少；② 油浮水、点燃后蔓延并生成烟；③ 酸腐蚀沙/木并在寿命尽后消失；④ 毒气在活跃块内扩散、被风吹偏置；⑤ 同种子 2000 tick 两次状态哈希一致；⑥ 单线程 vs 8 线程（渲染/后台）状态哈希一致；⑦ 活跃块休眠后元素静止、唤醒后继续；⑧ 元素层存档往返后逐字节一致；另加 T-WG-18…25（§9.3）。

**证据锚点（本节）**：`20-powder-toy:src/SimulationConfig.h:10-23`、`src/simulation/Simulation.cpp:2292-2409,2411-2506,2508-2517,3727-3758`、`src/simulation/Air.cpp:260-330`、`src/simulation/Element.h:40-46`、`src/simulation/elements/WATR.cpp:30-46`、`src/simulation/elements/FIRE.cpp:304-318`、`src/simulation/SnapshotDelta.cpp:5-30`；`21-sandspiel:crate/src/lib.rs:28-36,94-108,180-231,352-439`、`crate/src/species.rs:905,1024,1158`；`22-sands-of-rust:shaders/compute.frag:46-122,189-226`、`src/field.rs:40-61`、`src/rules.rs:14-61`；`24-alien:source/Engine/Impl/Kernels/ObjectProcessor.cuh:245-262`、`CudaNumberGenerator.cuh:114-130`；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40`、`Content.Shared/Atmos/GasMixture.cs:18-56`；`10-project-porcupine:Assets/Scripts/Models/Area/AtmosphereComponent.cs:92-120`、`TemperatureDiffusion.cs:228-253`；`01-ashfolk:src/world/cell-set.ts:1-87`、`src/simulation/nature/fire.ts:304-331`；`02-gaia-maker:src/planet/heat_transfer.rs:50-102`；`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-367,290-294`。

---

## 8. 表现层边界：地形渲染、覆盖层与调试（专题 19 相关节）

### 8.1 从权威字段到画面（模拟—表现分离）

- **硬规则（〔R0:C-03/CRATE-08、TYPE-01/02/03/09〕）**：模拟内核零引擎依赖、可无头；渲染只读 `WorldView`/`FrameDelta` 或快照（`wb_render` 只依赖 `wb_core`+`wb_api` + `bevy_* =0.20.1`，不依赖 `wb_sim`/`wb_world`/`wb_save`）；覆盖层用 `wb_api::OverlayLayer`；`06-rim-rs` 的 `rimworld_sim` 不依赖 Bevy、前端只读 `visual_position()`；`02-gaia-maker` 的 `Planet` 是唯一 Resource；`23-thrive` 否决 Godot 场景树承载玩法；`01-ashfolk` 只读 `WorldMirror`；`20-powder-toy` 只读 `RenderableSimulation` 切片。反例：`05-stella-dei` 模拟内嵌 GL 无法无头；`10-project-porcupine` 每瓦片一个 GameObject。
- **L0 地形/水面**：采用自研分块网格（32×32 块，33×33 共享角点 + 顶点色 + 水面子索引），块内 3×3 角块 5 型自动拼接（`02-gaia-maker:src/draw.rs:532-544` 的角点连通性 → 5 种角型）；资产按 `art-baseline-research.md` §4.1 的“推荐 C+E”：26 生境 × 16 dual-grid 角块 = **416 帧** + 水/岸/崖 3 组 blob（约 141 帧）+ 4–6 对高频生境 4 帧过渡（24 帧）≈ **580 帧**（替代按两两配对 1,300 帧的不可行方案；16×16 瓦片、2 px gutter、每帧 ≤8 色）。水：`water` 深度 α 阈值（`≤2 dm` 0.55、`2–20 dm` 0.80、`>20 dm` 不画地面），岸线泡沫（跨 0 时 1 px 外扩），冰面换材质；`flow_dir` 高 3 位映射 8 向流动纹理 UV 旋转；瀑布 4 帧。群系色板/季节色偏由 `biome + veg + tree + pft_mix` 派生。
- **LOD 与脏块**：`Chunk.dirty` 位置位（不入档；`C-03/SAVE-10` 明确不存可重算的 `dirty`）；每帧重建预算 ≤2 ms、单块 ≤0.25 ms、最多 8 块，超预算下帧续跑；重建只写 CPU 顶点数组，**GPU 资源只在主线程创建/上传**（工作线程上传是 `08-dwarfcorp` 反例）。渲染 LOD 三档（换表示而非改可见性）：远<4、中 4–16、近 ≥16 px/格；滞回 4.0/3.2、16.0/12.8（仅 10 章定义，〔R0:C-04/RENDER-05〕），截图基线固定 3.5/14/48 避开滞回边界（`art-baseline-research.md:20`）。**模拟 LOD 与此无关**（D-02；模拟档位由持久逻辑状态决定，`C-04/DEG-*`/`C-02/HASH-01 ⑥`）。
- **光照/昼夜/季节/天气叠加**：自研单一 lighting pass（法线 + 点光 + 昼夜 + 季节色调，`Rgba16Float` → tonemap），点光上限桌面 64（high 128）；`art-baseline` ART-15 记录的四时段表与 `height/tan(elev)` 公式不一致需先二选一；阴影 low 档用斜切四边形（`shadow_len = height_m / tan(elevation)`，45° 上限）、high 档半分辨率 shadow buffer，不做逐墙遮挡（明示取舍）。**全部是视图状态，不进 `world_hash`**（`light_phase` 用显示钟，`art-baseline-research.md:62`）。
- **像素完美**：世界层整数倍缩放（`projection.scale = 1/k` 或低分辨率 RT 整数放大）、最近邻采样（`default_nearest`）、相机/实体位置吸附屏幕像素；UI 不强制像素完美（每（字体, 字号）一张图集，字体句柄 ≤2）。`ext-research-rendering-animation.md` 的像素相机约 150 行（移植停更 `bevy_pixel_camera` 的 `pixel_zoom.rs`）。

### 8.2 覆盖层/数据视图与 F3 单点面板

```rust
pub enum OverlayKind { Continuous, Diverging, Categorical }
pub enum Granularity { Tile, Province, Mixed }
pub enum UpdateKind { Static, Dynamic, DirtyDriven }     // 动态层可 5 s 节流烘焙
pub struct OverlayDesc { pub id: OverlayId, pub kind: OverlayKind, pub source: FieldRef,
    pub quantizer: Quantizer, pub palette: PaletteId /* 64 或 256 色 LUT */, pub granularity: Granularity,
    pub update: UpdateKind, pub debug: bool, pub z: u16, pub persist: false /* 覆盖层永不落盘 */ }
```

- **v1 必需图层（7 个）**：海拔、温度、湿度、资源、文化、冲突、疆域（数据源与专题 08 对齐）；另加调试用：雨影/`shadow`、`flow_dir` 流量等级、`RiverClass`、`recover/grazed`、元素层、`npp`、`fuel`。实现 = “每格取样函数 → 索引 → 调色板 LUT 纹理”（`02-gaia-maker:src/overlay.rs:38-106` 的 64 级温度映射；`04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18` 的 44 个地图模式、`TILE|PROVINCE|MIXED` × `STATIC|DYNAMIC`；`05-stella-dei:src/states/play.zig:986-1046` 的 F3 单点面板；`11-porcupine-fork` 的 5 s 烘焙 100×100 是最慢下限参考，不作为默认）。**触发**：切层 / `Chunk.revision` 变化 / 动态层 5 s 节流；绝不每帧逐格；不把覆盖层/SVG/DOM 当存档（`25-fantasy-map-generator` “用自己的画作数据库”反例）。
- **单点读数面板（F3）**：鼠标悬停格显示原始值 + 单位（`elev_dm`、`water`、`temp`、`moist`、`biome` id/名、`flow_dir` 方向 + level + `RiverClass`、`state` 位、`flags` 位、`veg/tree`、`recover/grazed`、元素 `kind/life/aux/temp`、`shadow`、命中群系规则 id）；调试与体验双赢（`05-stella-dei` 的 F3 面板、`20-powder-toy` 的 `GetSample`）。
- **数据视图 vs 覆盖层**：统一术语区分——`Overlay` 是玩家可见的数据图层（可配图例/色带），`DataView` 是调试读数模式（`TERMINOLOGY_GLOSSARY` T137/T140）；二者共用同一注册表与 LUT，但 `debug: bool` 与默认开关不同。

### 8.3 渲染预算与测量口径（与 §9 共享）

| 项 | 预算/目标 | 依据/状态 |
|---|---|---|
| 瓦片脏块重建 | ≤2 ms/帧；单块 ≤0.25 ms；≤8 块 | 专题 19 P8（来自 `ext-research-rendering-animation.md` 的 B3）`[预算，未实测]` |
| 20k 实体提取 + 排序 + 写 z | CPU ≤1.5 ms | 专题 19 P8（B4/B6）；自研 48 B 实例批次可省约 40% 带宽（400–600 行） |
| 光照 pass（64/128 点光） | ≤1.5 ms | 专题 19 P8（B7） |
| UI（四面板 + 中文） | ≤1.0 ms；字体图集 ≤4 张 | 专题 19 P8（B9） |
| 过绘 | ≤2.5× 屏幕像素（与 20k 可见实体冲突，见 RD-23） | 专题 19 C18；需联动可见实体上限/LOD/RT 模式 |
| 纹理内存 | ≤128 MiB（high 实配 88 MiB） | ext-research RD-17 |
| 截图回归 | 3 次逐像素一致；MAE ≤2/255；变化像素 ≤0.5% | 固定种子/dt/相机/显示钟/光照相位/画质档/粒子关闭 |
| 渲染主线程整帧 | P95 ≤8.8 ms（60 FPS 留余量） | ext-research B4 目标 `[待原型验证]` |

---

## 9. 性能预算、基准与测试验收

### 9.1 各档总预算与阶段分解（唯一权威：〔R0:C-04/TIER-01…04、C-04/STG-1…STG-SUM、R0-DEC-09〕）

| 档 | 地图 | 具名个体 / 统计群体（单位）（压力档为抽象人口） | 单步 P95 / P99 | 1× 帧（独显） | 稳态内存上限 | 存档大小上限 |
|---|---|---|---:|---|---:|---:|
| 小 | 512² | ≤500 具名 / 5,000 统计群体 | ≤2 / ≤4 ms | ≥60 FPS | ≤192 MiB | ≤2 MiB |
| 默认 | 1024² | ≤2,000 具名 / 20,000 统计群体 | ≤4 / ≤8 ms | ≥60 FPS | ≤512 MiB | ≤8 MiB |
| 大 | 2048² | ≤8,000 具名 / 80,000 统计群体 | ≤8 / ≤16 ms | ≥60 FPS | ≤1 GiB | ≤32 MiB |
| 压力 | 2048² | ≤20,000 具名 / 200,000 **抽象人口**（仅本档，HUD 显式标注） | ≤12 ms（尽力）/ ≤24 ms | ≥60 FPS | ≤2 GiB | ≤64 MiB |

> 以上为 〔R0:C-04/TIER-01…04、GATE-09/10/11〕 设计冻结值，非实测（`[待实测 GAP-P18]`）；默认档 20,000 是**统计群体（单位）**，不是“抽象乡民”；仅压力档 200,000 称“抽象人口”（〔R0:C-04/TIER-04〕）。**本册关注的环境/物理切片（〔R0:C-04/§4.2、§4.2.1、§4.2.2；R0-DEC-09〕）**：1024² 单步上限 4.00 ms（P95）/8 ms（P99），**常规负载 2.32 ms / 峰值负载 4.00 ms**。阶段 2 = 2a 环境（火/水/天气/灾害/气候/积分/风场）**常规 0.30 / 峰值 0.60 ms** ＋ 2b 元素与粗格场（`grid_physics`）**常规 0.25 / 峰值 0.50 ms**，合计 **常规 0.55 / 峰值 1.10 ms**——2b 的 0.50 ms 已纳入 2 Environment（**v0.1 的“2a 0.30 + 2b 0.50 = 0.80 ms”式合并行已被 v0.2/v0.3.1 常规/峰值两列取代：峰值 2a 0.60 + 2b 0.50 = 1.10 ms，常规 0.30+0.25 = 0.55 ms；0.80 仅作历史对照**），不再单列追加（旧 PB §3.3 的 `environment 0.30 + 2b 0.5–0.6 → 4.5–4.6 ms` 与 9 行阶段表 **deprecated**）。Planning 峰值 0.80 ms = 4u 0.30 + 4p 0.50（常规 0.50 = 0.20 + 0.30），PathQueue 1.0 ms/tick P95 为**峰值上限/硬守卫**、常规 0.2–0.4 ms 摊销，超出走节流/分帧/`path_backlog`（`C-04/DEG-03/04`，GAP-P17 已关闭）。CA 全图扫描最坏 1.79 ms（EV-P01；2048² 7.74 ms，EV-P02）**禁止作为常态**；常规活跃块 0.3–0.6 ms（EV-P03 动态 0.408 ms、笔刷 0.080 ms；EV-P05 8T 全图 0.404 ms）；2b 内部分配建议 `ELEM` 0.40–0.50 ms、`AIR+HEAT` ≤0.10 ms（`C-04/ENV-04`，`[推算，待实测 GAP-P15]`）。`[波动]` 项已标注，约 50% 背景负载，需空闲机复测。

**8 阶段单步预算（1024² 默认档；〔R0:C-04/STG-1…8、STG-PUB、STG-SUM〕）**：

| 阶段 | 常规 / 峰值（ms） | 本册职责 | 确定性预算（固定工作量） |
|---|---:|---|---|
| 1 `Phase::Command` | 0.02 / 0.05 | 编辑命令/神力/`EditCmd` 入队去重；时间轮 `pop_due` | 按命令条数上限；时间轮 4096 桶（`C-02/WHEEL-01`） |
| 2 `Phase::Environment`（2a+2b） | 0.55 / 1.10（2a 0.30/0.60；2b 0.25/0.50） | 2a：`Burns`/火/水/天气/气候/植被/积分/`WIND`；2b：`ELEM`/`AIR`/`HEAT` 元素层与粗格场 | `active_chunks` 上限（`C-04/DEG-01`：>10% 或 2a>0.60 ms 触发）；`elem_active_cells ≤64k`、粗格活跃单元 ≤16k（`C-04/ENV-02`）；超限轮转 `elem_backlog` |
| 3 `Phase::Perception` | 0.40 / 0.70 | （不属本册；调用 `WorldView::tile/in_rect` 只读） | 每 tick 查询 ≤1,500 次（`C-04/DEG-06`） |
| 4 `Phase::Planning` | 0.50 / 0.80（4u 0.20/0.30；4p 0.30/0.50） | （不属本册） | PathQueue 1.0 ms 峰值上限/硬守卫；`MAX_PENDING_REQUESTS=4096`、单片 64 扩展 |
| 5 `Phase::Adjudicate` | 0.15 / 0.25 | （不属本册；元素/桥接冲突走 `OrderKey`） | 稳定全序 `(tick, phase, priority, id)` |
| 6 `Phase::Move` | 0.25 / 0.40 | （不属本册；`DeferredOps` 回收暖层/元素块） | 只对具名/可见个体逐格移动；回收在阶段 8 前落定 |
| 7 `Phase::Cycle` | 0.20 / 0.30 | 生态慢层：`ECOLOGY`(4)/`VEGETATION`(10)/`GRAZE`(10)/`SEASON`(100)/`YEAR_LEDGER`(400) | 到期组按 `(period, phase)` 分组存储（EV-P15）；周期入 `freq.ron`/`data_hash` |
| 8 `Phase::Event`（+`Publish` I/O 子步） | 0.10 / 0.15（+ `Publish` 0.15 / 0.25） | 段 18/10 地形与元素层编码、`HASH`（`StateHash` 50 tick；`world_hash` 400 tick/`HashCadence`）、`FrameDelta` | 每 50 tick `StateHash`（轻量）；全图 `world_hash` 默认 400 tick 或命令驱动，禁止每 50 tick 全图；`Publish` 只发脏 ID |
| **合计** | **常规 2.32 / 峰值 4.00** | | 阶段 P95 之和可短时 >4.0 ms；同 tick 同时达峰按 `C-04/DEG-07` 降级分帧 |

### 9.2 基准命令与目标（`wb_headless bench-*`，初始值 `[待实测]`）

| 基准 | 配置 | 目标 |
|---|---|---|
| `bench-gen` | 512/1024/2048 × 1/8 线程 × 5 次 | 1024² 串行 ≤300 ms、8 线程 ≤100 ms；输出 `GenStats.ms_by_step` |
| `bench-gen-steps` | 1024² 每步耗时 | 与 §3.1 预算偏差 ≤50%（记录，不硬卡） |
| `bench-step` | 1024² 2,000 具名 + 20,000 统计群体，1×/25× | 单步常规 ≤2.32 ms / 峰值 P95 ≤4.00 ms（`C-04/STG-SUM`）；其中 2b ≤0.50 ms（峰值） |
| `bench-elem` | 1024² 活跃元素 64k + 粗格场 16k | P95 ≤0.50 ms（2b 峰值）；`elem_backlog == 0`（`C-04/ENV-02/03`、`C-04/DEG-02`） |
| `bench-elem-2048` | 2048² 128k + 32k | P95 ≤1.5 ms |
| `bench-rehydro` | 堵 Trunk 河（1024²） | 同步 ≤2 ms（半径 24）；分帧 ≤20 tick 完成 |
| `bench-sweep` | 1024² 全图 sweep / 编辑单行 | ≤8 ms / ≤0.05 ms |
| `bench-climate-grid` | 256² 重建 + NPP | ≤2 ms |
| `bench-elem-mem` | 1024² 10% 块分配 `ElemChunk` | 内存增量 ≤0.5 MiB |

**原型实测可作参照的项（PERF_BUDGET EV-P07/P08/P09/P13/P14，均 `【原型实测·开发机】`）**：白噪声 1024² `0.895 ms`；4 倍频 value-noise fBm 1024² `40.5 ms [波动]`（生成期一次可用，不能每 tick 重算）；PCG32/xoshiro256** `1.12 / 0.96 ns/u32`；空间哈希 10 万点查询 `1.03–1.11 µs`、动态操作 46.6 ns/op；存档 10 万实体 5.34 MiB 纯列编码 `1.22 ms`/解码 `1.38 ms`（i7-12700H/20T·Win11，约 50% 背景负载）。

### 9.3 测试清单（T-WG-01…26 摘要 + 验收）

| 编号 | 测试 | 断言 |
|---|---|---|
| T-WG-01 | 注册表尺寸与偏移 | `size_of::<TerrainBase>() == 16`、`align_of == 4`；`offset_of!` 依次为 `biome 0, resource 1, elev 2, water 4, moist 5, temp 6, veg 7, tree 8, flags 9, flow_dir 10, state 11, owner 12`；`ChunkHot` 16 KiB/块；`size_of::<ElemChunk>() == 4096`（〔R0:C-01/INV-01/02/07〕） |
| T-WG-02 | 同种子跨线程哈希 | 1024² × 4 style × 种子 {0,111,3271}，`--threads 1` vs 8：`content_hash` 相同、`GenStats` 逐字段相同（`DetL1` 门禁子项，〔R0:C-04/GATE-03〕） |
| T-WG-03 | 生成金值 | 1024² Watershed seed 3271：`content_hash`、`land_cells`、`river_cells`、`biome_cells` 入仓对比 |
| T-WG-04 | 河流连通/无环 | 每 style × 3 种子：沿 `flow_dir` 高 3 位 ≤n 步到海或 `LAKE_OUTLET`，无环 |
| T-WG-05 | 无孤立积水 | 每个 `water>0` 格连通海或属湖/塘且有出口 |
| T-WG-06 | `flow_dir` 等级与 `RiverClass` | `T=1833` 时 flux 边界映射正确；`flux_est` 与 `1<<level` 一致 |
| T-WG-07 | 生境计数与遮蔽报告 | 26 条规则 = 16 陆地 + 10 水体/冰；首位 `priority=0` 无条件兜底；每 `BiomeId` ≥1 条可达、无“命中但最终覆盖率 0”的永不可达；`biome_cells` 求和 = n |
| T-WG-08 | 陆地占比 | 4 style × 5 种子与 `land_target` 偏差 ≤3% |
| T-WG-09 | 雨影形成/拆山 | 抬 20 格山脊：东坡 `moist ≤ 西坡 −40`；拆后 ±1 回原值，`shadow` 归 0 |
| T-WG-10 | 雨影编辑局部性 | 山脊拆 3 格缺口只影响缺口及下风带；扫描行数 ≤3，收敛步数 ≤W |
| T-WG-11 | 堵河成湖 | 1024² seed 3271 堵 Trunk 河：堵点上方成 `LAKE`，面积随上游 `flux` 单调增，`hydro=true` |
| T-WG-12 | 修桥湖消 | 移除堵点：湖消失，`water/flow_dir/flags` 回原值（±1） |
| T-WG-13 | `rehydro` 溢出升级 | 边界附近堵大河：半径 24→48→96，结果与全图重算逐格一致 |
| T-WG-14 | 粗格气候 vs 全分辨率 | 1024² seed 3271：`temp` 差 ≤2℃、`moist` 差 ≤8 占 99% 格；NPP 非负且随季节变化 |
| T-WG-15 | 温度直减率 | 同格抬升 100 m：`base_temp` 降 35℃（±1）；`lapse_c_per_m` 单源（改 RON 即生效） |
| T-WG-16 | 裁决无浮点 | 火蔓延/承载力/需求路径无 `f32`；`world_hash` 不含派生缓存 |
| T-WG-17 | 死亡/账本 | 统一 `kill` 入口；`Ledger` 11 项完整 |
| T-WG-18 | 元素层确定性 | 同种子、打乱活跃集遍历顺序/线程数：`world_hash` 相同、`ElemChunk` 逐字节相同 |
| T-WG-19 | 元素反应守恒 | 水+熔岩、酸+石、火+木：元素计数/质量账本守恒，产物符合表 |
| T-WG-20 | 火不穿角 | 两块山岩夹住的对角不传播（`corner_passable`） |
| T-WG-21 | 空气场零源稳态 | 无元素/无扰动：活跃块 0，场保持背景风，残差 <1（Q8）；v1 无场时跳过/恒真 |
| T-WG-22 | 热传导收敛 | 100℃ 与 0℃ 两格相邻：温差单调减小趋 0，`i16` 不溢出 |
| T-WG-23 | 相变不重复处理 | 水→冰→水单 tick：变类型后本 tick 不再 update/move，下一 tick 正常 |
| T-WG-24 | 桥接唯一入口 | 酸溶解树只经 `WorldMap::edit`；`revision` 增、`dirty` 置位、`EditLog` 有记录 |
| T-WG-25 | 存档往返 | 含元素/暖层/气候网格：读档 `world_hash` 相同；`AirField` 重建一致 |
| T-WG-26 | 分频注册表 | 周期与 §6.5 一致；改周期入 `data_hash` |

**CI 门禁（对齐〔R0:C-04/GATE-01…15〕）**：`cargo test -p wb_world`（T-WG-01…17 + `GATE-01` 编译期偏移断言）+ `wb_sim`（18–24）+ `wb_save`（25，`GATE-05` 存读往返）；`bench-gen --size 1024 --threads 1,8` 超预算失败；`content_hash` 金值（改算法必须升 `gen_version` 并在 PR 说明）；`world_hash` 跨线程/跨块序一致（`GATE-03/04`）；`GATE-06` 哈希范围（含元素层持久部分、不含 `shadow`/`narrative_log`）；`GATE-14` 裁决无浮点/无 `HashMap` 迭代序；数据 lint（`biomes.ron/gridphysics.ron/reactions.ron/elements.ron` 的 `validate()`：`priority` 唯一且升序、首位 `priority=0` 无条件兜底、**后者覆盖**语义测试（构造“先命中后被覆盖”用例）、遮蔽报告、ID 合法、概率 ≤1000、无永动环、`degrade_to` 无环）；无头场景回归 `gen / rehydro / elem-fire / elem-water-lava / climate-season`（种子 + 命令序列 + 期望 JSON）；D9 相机/活跃块不变性测试（全图常热 vs 默认热块 + 相机来回移动，同 tick `world_hash` 相同——D12-08）。

### 9.4 回归种子与版本

- 对照种子：135 / 136 / 3271（DR-05，仅复现命名，不作验收阈值）。建议补充 `0/111`（4 style 矩阵）、`4096`（Archipelago 岛链）、`8191`（2048² 大图性能）、`12345`（Atoll 退化路径）、`7`（环面/边界测试）`[建议]`。
- 版本：`gen_version`、`content_hash`、`data_hash`、`build_hash`（四指纹）进存档与回放头（专题 12 建议）；旧档金样夹具随版本入库，读档时指纹不符弹知情提示（`01-ashfolk` 的 `generation-fingerprint.ts:45-111` 是正面 UI 参考）。

---

## 10. 旧草案（03/04/13）必须修改之处清单（只读校核，供 R1 作者逐条落实）

| # | 草案位置 | 旧写法/问题 | 修改（强制） | 依据 |
|---:|---|---|---|---|
| 1 | 03 §2.1、§6 `Chunk` | 12 字段 + `rsv` =16 B；`Chunk` 结构无 `state` | 按 〔R0:C-01/H-01…H-12〕：`rsv` 删除由 `state` 取代（12 字段含 `resource`）；`TerrainBase` 零填充重排（`biome` 偏移 0、`owner` 12–15）；`ChunkHot/ChunkWarm` 分热/暖层；`size_of==16`/`offset_of!` 断言（`C-01/INV-01`） | R0 v0.3.1 C-01；A-01/D-01 |
| 2 | 03 §2.3 `flags` | bit2 `ICE`、bit4 `FIRE` | 按 `C-01/FLAG-00…07`：bit0 FRESH、bit1 BRACKISH、bit2 SNOW、bit3 BRIDGE、bit4 SPARE4、bit5 ROAD、bit6 LAKE_OUTLET、bit7 SPARE7；火/冰迁 `state`（STATE-01/02）、演替 `stage` 占 `state[7:4]`（STATE-03）；所有消费者改访问器 | R0 C-01/STATE、FLAG；D-01 |
| 3 | 03 §2.3、§4.4 `flow_dir` | “高 3 位方向 0..=7，8=无下游”与高 3 位冲突（`8<<5=256` 溢出 u8 变 0=东向） | `level=0` 即无下游、方向位清零；新增 `RiverClass` 派生；`river_flow` 稀疏表删除 | 专题 01 冲突 3；WG-04 |
| 4 | 03 §4.8 温度 / 04 §2.1 | 03 `lapse=0.35 ℃/m` vs 04 “每 100 m 降 6.5 ℃”；两套海洋保温 | 统一 `temperature()`；`lapse_c_per_m=0.35` 单源（文档写明“压缩高程等效”）；`sea_blend` 统一；删 04 的 6.5 ℃/100 m | D-01/D-08 衍生；WG-07/19 |
| 5 | 03 §4.9 雨影 / 04 §2.3 | 两套雨影算法（亏缺累加 vs vapor 模型） | 唯一 `wb_world::climate::sweep_line`（04 模型）；`old_shadow` 参数；03 §4.9 改调用；负号统一（`moist = … − shadow_s`） | C-03/D-03；WG-08/21 |
| 6 | 03 §4.9 / 04 §2.2 湿度 | 03 公式与 04 `biome.base_moist` 双重计湿、符号相反 | 删除 `base_moist` 参与计算；`moist = moist_base + bonuses − shadow_s`；动态项直接加减 `moist` | D-04；WG-20/33 |
| 7 | 04 §1.2 每格预算 | “再加 4 B 合计 16 B 正好触顶”（实际 02+03+04=20 B，加 08=25 B） | 改为引用热层注册表：`state` 入热层、`grazed/recover` 入 64×64 懒分配 `EcoDynamic`、`shadow` 派生、`river_flow` 删除；删“再加 4 B”表述 | 裁决 A-01；WG-17 |
| 8 | 04 §2.4 风场 | `hash(seed,"wind")` 四选一 | 改 `worldgen.ron/climate.ron` 的 `wind.dir`（默认 West）入 `WorldHeader`；运行时走 `WIND`（0x008B，周期 8 tick Hash，`derive_seed` 固定 salt）；块 ±30° 摆动只影响火/气味 | 〔R0:C-02/SYS-008B、HASH-01〕；C-03 |
| 9 | 04 §3.2 河流流量 | `flow 0–4` 等级；“切断河道不恢复，下游每 400 tick 水位 −1” | 删除旧规则；消费 `flow_dir` 低 5 位 + `RiverClass`；编辑一律 `rehydro`；运行时只做游泳/航行/结冰修正 | C-03/D-01；WG-26 |
| 10 | 04 §4.3 火蔓延 | `powf(1.5)`、`f32` 与 `u01` 比较 | `SPREAD_LUT[256]` + 千分比 `chance`；风/斜角整数权重；`moist/grazed` 线性整数项 | C-02；WG-28 |
| 11 | 04 §4.5 留种恢复 | `recover = years_to_mature×4`（最大 20）若压 4 bit 溢出 | `recover` 存暖层 `EcoDynamic.recover` u8（0–255 季度）；`state[7:4]` = `stage`（0 稳定/1–7 退化链深度/8–15 恢复阶段，`C-01/STATE-03`，写入者 `ECOLOGY`） | 〔R0:C-01/STATE-03、W-01〕；D-02/D-01 |
| 12 | 04 §2.6 季节 | 查表写 `temp` | `temp` 保持基准；`temp_at()` 查询；季节只写 `state.ice`/`flags.SNOW` 并发 `SeasonChanged` | WG-18/24 |
| 13 | 04 §7.2 承载力 | 5 因子 `f32` 乘积 + `ceil` | Q10 整数 + `range_fit` 查表；`CapacityCache` 键加 `env_version`；`foragers_limit` 定义为“每季可采食热量”非人口上限 | C-02；WG-31、专题 02 R8 |
| 14 | 04 §10.2 `biome.ron` / §9 物种 | `base_moist`；40 种无派生字段 | 删 `base_moist`；`biomes.ron` 加 `pft_base` 等派生；物种首批 40→≥120→300–500 分三批（M-01）；可求值规则 20k–50k（M-01）；加 `min_viable_pop/extinct_threshold` | WG-32/33、专题 02 R7/R9 |
| 15 | 04 群系判定表述 | 主报告/草稿曾写“第一匹配胜出”（与 04 代码“最后匹配覆盖”相反） | 按 D-07/M-02 写清“后者覆盖”事实；自研 `biomes.ron` 按 `priority` 升序、首位 `priority=0` 无条件兜底（`rocky-wasteland`/`meadow`）、命中继续不 break、后匹配覆盖前者；校验唯一 priority/可达性/**遮蔽报告** | 〔SHARED_CONTEXT M-02〕；D-07 |
| 16 | 03 §7.4 `rehydro` | 固定半径 24、单次 ≤2 ms（墙钟） | 自适应 24→48→96→128→全图 + 溢出检测；固定 `hydro_cells_per_tick` 分帧；`HydroJob` 可续跑；重算中 `snapshot()` 拒绝 | 专题 18 冲突 5；WG-14 |
| 17 | 03 §4.10 生境计数 | 标题“23 种”，规则表 26 条 | 计数改为“26 条规则 = 16 陆地 + 10 水体/冰”；`estuary` 归浅海 + `BRACKISH` | D-05；WG-09 |
| 18 | 13 §1.4 阶段预算 | 无网格物理阶段；`environment 0.30 ms`；9 行/墙钟预算写法 | 按 〔R0:C-04〕 重分配 8 阶段 + `Publish` 子步：1024² 常规 2.32 / 峰值 4.00 ms；2a 0.30/0.60 + 2b 0.25/0.50 → 2 Environment 0.55/1.10；Planning 峰值 0.80=4u 0.30+4p 0.50（PathQueue 1.0 为峰值上限/硬守卫）；旧 PB 九行 deprecated；确定性预算写固定块/格数，墙钟仅验收目标/降级触发/遥测（`R0-DEC-13`） | 〔R0:C-04/§4.2、§4.2.1、R0-DEC-09/13〕 |
| 19 | 13 §5 分频表 | 周期散落、系统名与 R0 不一致 | 合并 §6.5 表并引 `freq.ron`/〔R0:C-02/SYS、FREQ〕：`WorldGen`→`WORLDGEN`、`Elem`→`ELEM`、新增 `WIND` 8 tick；周期只取允许表，错峰 `IdMod`/`Hash`；月=40 tick 账期；时间轮 4096 桶；改周期入 `data_hash` | 〔R0:C-02/SYS、FREQ、WHEEL-01〕；C-11 |
| 20 | 新增 19 章 | 草案无元素层 | 按本册 §7 与蓝图研究 §4.11 目录落稿：双层权威 + 桥接、元素表、更新顺序/确定性、`p=v/40`、反应表、粗格空气场 `CELL=4`（`C-02/SYS-0013`，Phase 2）、`ElemChunk` 4.125 B/格（`C-01/W-02`，无 `present`、`temp_cx10 i16`）、CPU/GPU、预算/降级、段 18C 存档/哈希、测试 | 〔R0:C-01/W-02、C-02/SYS-0012…0014〕；A-02/A-03 |

---

## 11. 遗留项与待实测缺口（R0 v0.3.1 生效后；非阻塞冲突）

> **Round-1 八条开放项的裁决结果（〔R0 v0.3.1〕）**：① `state[7:4]` → 已冻结为 `stage`（`C-01/STATE-03`）；② 粗格空气场 → 已冻结 `CELL=4` 双缓冲（`C-02/SYS-0013/0014`、`C-04/MEM-02/03`）；③ 网格物理子预算 → `R0-DEC-09` 关闭（1024² 常规 2.32 / 峰值 4.00 ms；2a 0.30/0.60 + 2b 0.25/0.50 → 2 Environment 0.55/1.10；旧 PB 九行 deprecated）；⑤ `ElemChunk` → `C-01/W-02` 冻结 4 B 持久（`kind/aux/temp_cx10 i16`）+ 128 B 瞬态 `moved`（4.125 B/格合计），无 `present`；⑥ `resource` → `C-01/H-02` 12 字段含 `resource`（偏移 1）。以下 6 项为仍需实测/参数确认的遗留项，均不阻塞 R1：

| # | 遗留项 | 现状/依据 | 处置建议 | owner |
|---:|---|---|---|---|
| 1 | 生产级 2b 与气候粗格实测缺口（`GAP-P15`） | `PERF_BUDGET.md` v1.1 的 EV-P01…P35 中仅 sim-core EV-P01…P16 覆盖简化 CA（render-demo EV-P17–P24、script-bench EV-P25–P28、content-schema EV-P29–P32、pixelfx EV-P33–P35 不覆盖生产 2b）；2b 常规 0.25 / 峰值 0.50 ms、`ELEM 0.40–0.50 ms`、`AIR+HEAT ≤0.10 ms`、`ClimateGrid 256² <2 ms` 均为 `[推算]/[待实测]`（`C-04/STG-2B`、`C-04/ENV-04/05`、GAP-P15） | M1 实现 `wb_headless bench-elem`（1024² 活跃 64k+粗格 16k，P95 ≤0.50 ms、`elem_backlog==0`）、`bench-climate-grid`、`bench-rehydro` 后按 PERF_BUDGET §2.4 登记 EV-P 新号段（已登记 EV-P29–P32 content-schema、EV-P33–P35 pixelfx；预留 EV-P36+ 整机基线/复测）；未出数前不得把设计冻结当已达标 | 元素物理/世界生成 owner；13 章 |
| 2 | 2048² 粗格气候分辨率 | `C=clamp(size/4,128,256)` → 2048² 取 256²（1/64；`C-04/MEM-03` 约 576 KiB）；Q-WG-5 曾问是否升 512²（1/16） | 先按 R0 的 256² 落地，以 T-WG-14（temp 差 ≤2℃、moist 差 ≤8 覆盖 99% 格）与 `bench-climate-grid` 判定；若雨影/垂直带在 2048² 失真，走 R0 §5.3 CONTRACT-CHANGE 升 512²（约 2.4 MiB） | 03/04 章 owner |
| 3 | 元素水 `merge_threshold=32` 与“元素水淹没建筑” | `04` 的 `water` 热层与 21 章 `Flood`（临时积水、不改 `Chunk.water` 基准）各有权威；元素层只做小股/瞬时水（§7.1） | 维持 `merge_threshold = 32`；元素层不做“淹没建筑/冲毁”玩法（洪水/海啸走 `HAZARD`/`Flood`）；若玩法确需，走 CONTRACT-CHANGE 并明确与 04/21 的边界 | 19/21 章 owner |
| 4 | `EcoDynamic.aux` 第三字节（默认不分配） | `C-01/W-01` 允许可选第 3 字节 `aux`（如土壤扰动/肥力），但要求“语义须另立子编号后方可启用”；当前基础 2 B（`grazed`+`recover`） | 默认不分配；启用前先在 R0 C-01 立子编号并定义位语义、存档/哈希/内存增量（+1 B/格：1024² +1 MiB） | 04 章 owner |
| 5 | 天气/灾害/神力参数与常量 | `WeatherKind` 13 种、`WeatherState`/`WeatherCell`、Storm 时长与风力常量、41 项神力与 `PowerOp` 清单不在本册；owner = 21 章与 `research-weather-disaster-powers.md` | 本册只引接口与预算键（`WEATHER` 0x0015、`HAZARD` 0x0016、`POWER` 0x0003；`C-04/ENV-01` 天气子帽 ≤0.13 ms 计入 2a）；R1 21 章按 owner 稿落稿并在 04/19 章回引 | R1 21 章 owner |
| 6 | `flow_dir` 方向表与 `gen_t` 阈值公式的单一定义 | `C-01/H-10A` 规定方向表由 03/04 单一定义；本册 §2.1 给方向码 `E,SE,S,SW,W,NW,N,NE`（0–7），§4.3 给 `T=clamp(land/300,64,4096)` 与 `river_class(flow_dir, gen_t)` 派生 | R1 在 03/04 章形成唯一权威定义并写入 `worldgen.ron`（`river_T_div=300` 等），本册引用；若数值需改（如 300→400）走数据表版本而非章节私改 | 03/04 章 owner |

**遗留项计数：6 条（均为实测缺口/参数确认，无阻塞性开放冲突；R0 v0.2 已解决原 8 项中的 5 项，另 1 项 `Element` 字节口径转为 W-02 已实现口径）。**

---

## 自研落地清单（Must / Should / Nice）

> 工作量按 1 人周 ≈ 5 人日估算；锚点为参考来源；与专题 01/02/03/18 行动项合并去重。

### Must（P0，决定工程是否返工）

| # | 动作 | 技术方案 | 参考锚点 | 预估/风险 |
|---:|---|---|---|---|
| M1 | 按 R0 v0.3.1 落 `TerrainBase/ChunkHot/ChunkWarm` | 〔R0:C-01〕12 字段零填充偏移（`biome 0, resource 1, elev 2, …, owner 12–15`）；`state[1:0]` 火、`[3:2]` 冰、`[7:4]` stage；`flags` 去火/冰位；`ChunkHot/ChunkWarm/EcoDynamic/ElemChunk/TerritoryChunk`；CI `size_of`/`offset_of!`/位断言；`world_hash` 清单 | 〔R0:C-01/H-01…H-12、INV-01…09〕；本册 §1.2 | 3–5 人日；风险低 |
| M2 | `WorldGenSpec` + `StageSeeds` + `WorldHeader` + `gen_version`/四指纹 | 32 槽冻结子种子；`WorldGenSpec` 入档；读档指纹校验与知情 UI | `26-worldengine:worldengine/generation.py:218-233`、`01-ashfolk:src/generation/generation-fingerprint.ts:45-111` | 3–5 人日；风险低 |
| M3 | Tier-0 确定性生成基础库 | 哈希值噪声（`+ − × ÷ floor sqrt`）+ 1024 项 Q16 LUT + 量化 + `content_hash` | 草稿 03 §3.1；专题 01 §算法 2；`ext-research-sim-foundations.md` §6.4 | 1 周；风险中 |
| M4 | 17 步管线骨架与 `GenStats` | 阶段枚举 + `run(ctx)`；独立子种子；逐阶段耗时/热图 CSV/PNG；`--gen-only` 无头 | `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`；`04-songs-of-foss:sote/libsote/world-generator.lua:171-227` | 2–3 周；风险中 |
| M5 | 地形/侵蚀/填洼/汇流/河网 | 热侵蚀 6–12 次；Priority-Flood + 逆拓扑 flux + `RiverClass` + `flow_dir` 位打包；`flow_dir` 无环测试 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-367`；`04` 的 `post-tectonic.lua:4-27` | 2–3 周；风险中高 |
| M6 | 统一气候：`temperature()` + `sweep_line` + `moist` + `ClimateGrid` | `lapse_c_per_m=0.35` 单源；`wind.dir` 入档；差值维护 `moist/shadow`；粗格 128/256² + 双线性 + NPP | `04-songs-of-foss:sote/game/climate/utils.lua:124-196`；`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:44-52`；蓝图研究 §3 | 1.5–2 周；风险中 |
| M7 | 群系数据表（后者覆盖）与校验 | `biomes.ron` 26 条规则 + `priority` 升序 + 首位 `priority=0` 无条件兜底 + 命中继续/后匹配覆盖；加载期校验唯一 priority、可达性、**遮蔽报告**与“先命中后被覆盖”用例 | 〔SHARED_CONTEXT M-02〕；`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`；`26-worldengine:worldengine/simulations/biome.py:10-116` | 3–5 人日；风险低 |
| M8 | 单一写入口 + 四级重算 + 有界 `rehydro` | `EditCmd`/逆补丁；自适应 bbox + 溢出升级 + 固定格数分帧；`snapshot()` 拒绝半结算；撤销/重做 | 专题 18 冲突 4/5；`01-ashfolk:src/simulation/world/water-recomputation.ts:11,101-117`；`25-fantasy-map-generator:src/model/map-restoration.ts:65-144` | 2–3 周；风险高 |
| M9 | 三档活跃块 + 固定工作量预算游标 | `Active/SemiActive/Dormant` 由逻辑状态推导并入档；`WorkBudget` 入 `data_hash`；`elem_backlog`/遥测可见 | `01-ashfolk:src/world/cell-set.ts:1-87`；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640`；INBOX theme-11 | 4–6 人日；风险中 |
| M10 | 稀疏元素层（`wb_world::elem`）+ 10 元素 MVP | `ElemChunk` 4 B 持久（`kind [u8;1024]`、`aux [u8;1024]`、`temp_cx10 [i16;1024]`）+ 128 B 瞬态 `moved`（无 `present`；〔R0:C-01/W-02〕）；`BTreeMap` 稀疏块；`transition→react→move→bridge`；`p=v/40` 概率门；`Reaction`/`ElementDef` 表 + `validate()` | 〔R0:C-01/W-02、C-02/SYS-0012〕；本册 §7；专题 03 §P8/§P9；`20-powder-toy:src/simulation/Simulation.cpp:2292-2409`；`21-sandspiel:crate/src/lib.rs:28-36` | 1–1.5 周；风险中高 |
| M11 | 元素层与 04 的桥接 + 存档分区 | `HeatSources/water/Burns` 三接口 + `bridge_flush`；酸/熔岩改 tile 必走 `WorldMap::edit`；段 18C 独立分区（`C-03/SAVE-18`）+ 段 10 `chunks_state`（`elem_active`/`elem_backlog`）+ 版本 + 往返测试 | 本册 §7.1/§7.6；〔R0:C-03/SAVE-10/18〕；蓝图研究 §4.1/§4.9/§4.10 | 4–6 人日；风险中 |
| M12 | 测试与基准门禁 | T-WG-01…26 核心集；`--headless` 金值；`bench-gen/bench-elem/bench-rehydro/bench-sweep`；CI 门禁 | 本册 §9；`prototype-results.md` | 1 周；风险低 |

### Should（P1，显著提升质量/效率）

| # | 动作 | 技术方案 | 参考锚点 | 预估/风险 |
|---:|---|---|---|---|
| S1 | 可选水力侵蚀质量滑块 | 液滴侵蚀（01 参数）+ 可选 SPL；`erosion_quality∈[0,1]`；确定性 tie-break | `01-ashfolk:src/generation/erosion.ts:7-14`；`16-veloren:world/src/sim/erosion.rs:744-750` | 1–2 周；风险中 |
| S2 | 粗格 `ClimateGrid` 全面接管 2048²/天气/NPP | 2048² 用 256²；季节 NPP 每 100 tick；与全分辨率容差测试 | 蓝图研究 §3.4 | 3–5 人日；风险中 |
| S3 | 更丰富的轻气候（04 式 Hadley/ITCZ/大陆度季节/月份插值）或 25 式风带扫掠 | 2 套 `sweep` 风格由数据表选择：单一 `wind.dir`（v1）→ 3 风带/季节（P1）；每月 Jan/Jul 双端点 + 月内插值 | `04-songs-of-foss:sote/game/climate/climate-simulation.lua:82-275`；`25` §precipitation | 1–2 周；风险中 |
| S4 | 植被功能型 + 顶极 + 恢复状态机（完整） | `pft_mix` 派生；`EcoDynamic{recover,grazed}`（第 3 字节 `aux` 默认不分配）；留种/风媒补种/退化迟滞；`state[7:4]` stage（〔R0:C-01/STATE-03〕） | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86,190-232,438-500`；`01-ashfolk:src/simulation/nature/succession.ts:24-212` | 4–6 人日；风险中 |
| S5 | NPP/承载力/`RegionSnapshot` 接口 | NPP LUT；Q10 `habitat_score`；`CapacityCache(env_version)`；月/季冻结快照给文明 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148,184-238`；`02-gaia-maker:src/planet/animal.rs:189-235` | 4–6 人日；风险中 |
| S6 | 生态事件（瘟疫/蝗灾/干旱/野火季） | 统一 `SparseEvents`；状态机 + 触发入口 + 可观测计数；蝗灾自研模板 | `02-gaia-maker:src/planet/plague.rs:46-95`；专题 02 §算法 7 | 3–5 人日；风险中 |
| S7 | 覆盖层注册表 + 7 必需图层 + F3 面板 | `OverlayDesc`；LUT 64/256；dirty/5 s；单点原始值+单位 | `02-gaia-maker:src/overlay.rs:38-106`；`04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18`；`05-stella-dei:src/states/play.zig:986-1046` | 4–6 人日；风险低 |
| S8 | 地形分块渲染（33×33 角点 mesh + 3×3 角块 5 型） | 复用 `Chunk.revision` 脏块队列；单块 ≤0.25 ms、每帧 ≤2 ms；主线程上传 | 专题 19 C8/P4；`02-gaia-maker:src/draw.rs:532-544`；`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58` | 1–2 周；风险中 |
| S9 | 元素层数据视图与单点面板 | 元素 id 着色 + 单格 `Sample{kind,life,aux,temp,water,fire,recover,grazed}` | `20-powder-toy` `GetSample`；`05-stella-dei` F3 | 2–3 人日；风险低 |
| S10 | 地图导入/导出（PNG 高程 + sidecar） | 8/16-bit 灰度高度图 + sidecar JSON（尺寸/海平面/范围/版本/指纹/调色板）；三工作流（Random/crust+plate/heightmap-only）；校验与预览 | `04-songs-of-foss:sote/game/scenes/world-loader.lua:103-415`；`25-fantasy-map-generator:src/model/physical/heightmap-generator.ts:463-502`；专题 18 P8 | 4–6 人日；风险中 |

### Nice（P2，按玩法需求触发）

| # | 动作 | 技术方案 | 参考锚点 | 预估/风险 |
|---:|---|---|---|---|
| N1 | 粗格空气/压力场（Phase 2，`AIR`/`HEAT` 2b） | `CELL=4`（1024²→256²；〔R0:C-02/SYS-0013/0014〕）；TPT 五段式；仅活跃块（≤16k 粗格单元@1024²）；背景风来自 `WIND`/`ClimateGrid`；数据视图 | `20-powder-toy:src/simulation/Air.cpp:260-330` | 5–8 人日；风险中 |
| N2 | 活跃块内热扩散（Phase 2） | 4 邻双缓冲整数扩散，每 4 tick，系数 ≤0.25；接 `HeatSources` | `02-gaia-maker:src/planet/heat_transfer.rs:50-102` | 2–3 人日；风险低 |
| N3 | 动态湖泊（体积填满→合并/排水） | `gen-dynamic-lakes` 简化版；仅编辑器/高保真 | `04-songs-of-foss:sote/libsote/hydrology/gen-dynamic-lakes.lua:171-254` | 1–2 周；风险中 |
| N4 | 可选 EBM/水汽/碳循环模式（气候重算作业） | 粗格 128/256²；SI 单位表 + 守恒断言 + 量纲测试；不逐 tick 改每格 | `02-gaia-maker:src/planet/heat_transfer.rs:50-102`、`src/planet/water.rs:68-80` | 2–3 周；风险高 |
| N5 | GPU 视觉层（烟/光/热浪/流体） | 只读元素层/场；WebGPU compute 或 Bevy 着色器；规则/相位与 CPU 同源（若做 BCA）；关掉 GPU 仍正确存档 | 专题 03 冲突 1；`22-sands-of-rust:shaders/compute.frag:46-122` | 2–3 周；风险高 |
| N6 | 球面世界（二阶段） | cube-sphere/icosphere + 拓扑无关接口；不渗入规则 | `05-stella-dei:src/utils.zig:28,105`；`37-procgen-links` | 3–4 周；风险高 |
| N7 | 元素层 Mod 覆盖与低频脚本钩子 | 元素表/反应表 RON overlay + 加载期校验；脚本只在低频事件（非热路径） | `13-widelands` 数据/行为分离；`31-neomodloader` 资产覆盖 | 3–5 人日；风险中 |

---

## 本册决策记录建议

以下两篇 Agent Note 草稿已按 `write-notes-like-deepseek` 格式写入 `synthesis/volumes/notes/implemented/architecture/`，建议主进程审阅后择优晋升到 `.agents/notes/implemented/architecture/`：

1. [`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-02-terrain-climate-water.md`](notes/implemented/architecture/2026-12-17-vol-02-terrain-climate-water.md)——记录：**〔R0:C-01〕16 B 热层 `TerrainBase`（12 字段零填充、`state[1:0]` 火/`[3:2]` 冰/`[7:4]` stage、`flags` 去火/冰位、`flow_dir` 低 5 位河流等级）、分层扩展（暖层 `EcoDynamic` 2 B + 可选 aux / 冷层 `ClimateGrid` / 派生 `shadow`）、17 步冻结子种子管线（`WORLDGEN` + `derive_seed` 固定 `SaltTag`）、统一温度/`WIND`(0x008B)/唯一 `sweep_line`、群系“后者覆盖”（`priority` 升序、首位兜底、遮蔽报告；M-02）、Priority-Flood + 派生 `RiverClass`、有界自适应 `rehydro`（`REHYDRO` 0x0019）与四级重算、`DetL1–3` 映射（`GATE-03`；旧称 L1/L2/L3）、〔R0:R0-DEC-09〕预算（1024² 常规 2.32 / 峰值 4.00 ms）**。应沉淀的决策要点：字段注册表与 CI 断言是唯一入口；生成期 Tier 0 对应 `DetL2`、运行期对应 `DetL1`（1T/8T 同哈希为门禁子项）；`rehydro` 必须有溢出升级与半结算禁存档；群系规则必须“后者覆盖”+ 首位兜底 + 可达性/遮蔽报告。
2. [`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-02-element-grid-physics.md`](notes/implemented/architecture/2026-12-17-vol-02-element-grid-physics.md)——记录：**稀疏元素覆盖层（`wb_world::elem`；〔R0:C-01/W-02〕`ElemChunk` = 4 B/格持久 `kind/aux/temp_cx10 i16` + 128 B 瞬态 `moved`，合计 4.125 B/格，无 `present`；活跃 32×32 块；火/水仍以 04 的 `Burns`/`water` 为权威，仅经 `HeatSources`/`water`/`Burns` 三接口 + `bridge_flush` 交互）、`p = v/40` 尺度换算与概率门、`transition→react→move→bridge` 固定顺序（`ELEM` 0x0012，阶段 2b）、`moved` 位图替代 8 位写戳、反应表/相变表数据化与守恒账本、CPU 权威 + GPU 仅视觉、固定工作量预算（`elem_active_cells ≤64k`、粗格单元 ≤16k，超限 `elem_backlog`）、粗格空气场 `CELL=4`（Phase 2）、段 18C 存档**。应沉淀的决策要点：元素层永远不替换 `Burns`/`water`；任何“每 tick 扩散一格”必须附换算；粗格空气场仅 Phase 2、`CELL=4` 且不进通用事件；全图事件退 04 解析式。

另：R0 v0.2 已关闭原 §11 的 5 条开放项（`state[7:4]`、粗格空气场分辨率、2b 预算、`ElemChunk` 字节口径、`resource` 字段）；§11 剩余 6 项为 GAP-P15 实测缺口、2048² 粗格气候参数、元素水阈值、`EcoDynamic.aux` 启用、天气/灾害常量 owner、`flow_dir` 方向表单一定义，均按 owner 推进，不阻塞 R1。

---

## 参考来源索引

**专题（synthesis/themes/）**：

- `01-worldgen-terrain.md`（及 `.appendix.md`）：世界生成管线、每格注册表、确定性分级、MFD 水文、粗格气候、群系语义纠偏、17 步管线与参数。
- `02-ecology-biomes.md`：群系优先级/可达性、植被功能型、顶极演替与 `EcoDynamic`、NPP/承载力、生态事件与分频、LOD 不由相机决定。
- `03-cellular-automata-grid-physics.md`：稀疏元素层、`p=v/40` 尺度换算、三阶段/写戳/奇偶扫描、粗格空气场五段式、热传导、反应表、CPU/GPU 裁决、预算。
- `18-map-generators-editors.md`：方形瓦片/两级 Voronoi 取舍、步骤表、编辑四级重算、覆盖层、PNG 导入、旧草案校核。
- `19-rendering-ui-god-tools.md`（表现层相关节）：模拟-表现分离、像素完美、分块渲染/脏块/主线程上传、2D 光照、覆盖层烘焙、帧预算、截图回归。
- 交叉引用：`04-architecture-paradigms.md`（内核不用 ECS 当数据库、`wb_api`）、`05-simulation-loop-scheduling.md`（三时钟/分频/固定工作量预算）、`11-performance-parallel-gpu.md`（活跃块、并行拐点、GPU 边界）、`12-save-determinism-replay.md`（`DetL1–3`（旧称 L1/L2/L3）、D12-08、存档分区）、`20-engineering-pitfalls-community.md`（内容校验、门禁分层）。

**蓝图研究（synthesis/blueprint/）**：

- `research-worldgen-climate-gridphysics.md`（本册主依据：§1 冲突裁决/注册表、§2 管线、§3 气候生态、§4 网格物理、§5 数据表、§6 验证、§7 修改建议 WG-01…45、§8 开放问题）。
- `art-baseline-research.md`（§1.1 瓦片尺寸、§1.4 光照、§4.1 地形瓦片 416/580 帧核算、§4.2 水面与河流方向、§4.3 植被季节）。
- `research-weather-disaster-powers.md`（§3.2 野火增量、§3.3 洪水/海啸、§3.11 元胞/元素规则对照、§3.12 米制→格换算、§4 `PowerOp` 命令化）。
- `ext-research-sim-foundations.md`（§6 噪声/Voronoi/随机/浮点确定性、§8 容器/2D 物理不引入、§10.1 workspace 与 crate 依赖）。
- `synthesis/blueprint/PERF_BUDGET.md` v1.1（2026-12-17，性能实测唯一来源：§1 硬件口径、§2.1 EV-P01…P35 实测、§2.3 十条结论、§2.4 台账登记行、§3 三档预算/阶段预算、§5 GAP-P01…P23）；`synthesis/blueprint/evidence-ledger.md` v1.2（§7.2 已登记 EV-P01…P35，数字唯一真源）。**注意**：PB §3.3 的 9 行阶段预算与“2b 0.5–0.6 单列、总 4.5–4.6 ms、GAP-P17 待裁”已按 〔R0:C-04/§4.2、R0-DEC-09〕 **deprecated**，本册预算一律引 R0 v0.3.1。上游 `prototype-results.md`（sim-core 微基准原始口径/结果表/[待验证]）。
- `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（2026-12-18，**唯一契约权威**：C-01 每格注册表与 W-01…W-06、D-01…D-06、INV-01…09；C-02 8 阶段/`SystemId` 全表/`freq.ron`/4096 桶/`derive_seed`；C-03 13 active+1 reserved crate/`wb_api`/段 0–22/TYPE-01…35；C-04 常规/峰值预算、`GATE-01…15`、`DEG-01…07`、`R0-DEC-01…21`）；`DECISIONS-BASELINE.md` §4 仅为索引。`SHARED_CONTEXT.md` §5 的 **M-02 群系语义最终口径**（后者覆盖）。
- `00-baseline-review.md`（C-01/C-02/C-03/C-07/C-08/C-11/C-15/C-21 与 GAP 清单）；`SHARED_CONTEXT.md` §1/§5–§8；`CONFLICT_ADJUDICATION.md` A-01…A-03、D-01/D-02/D-07/D-08/D-10、DR-04/DR-05；`INBOX.md`（theme-01/02/03/06/10/11/12/19/20、proto-sim-core 条目）。

**草案（只读）**：`从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md`、`04-气候与生态.md`、`13-性能工程与基准.md`、`02-技术栈与架构.md`。

**关键项目证据锚点（≥40，均已由专题回读核验；格式 `project_id:path:line`）**：

| # | 锚点 | 内容 |
|---:|---|---|
| 1 | `04-songs-of-foss:sote/libsote/world-generator.lua:171-227` | `gen_phase_02` 固定阶段顺序 |
| 2 | `04-songs-of-foss:sote/game/entities/world.lua:95` | `climate_grid_size = 256` |
| 3 | `04-songs-of-foss:sote/game/climate/utils.lua:124-196` | 双线性权重 + `TEMP_DELTA_PER_KM=4.3` |
| 4 | `04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116` | `sigmoid(6·lat/90)^6` 双向融合 |
| 5 | `04-songs-of-foss:sote/game/climate/climate-simulation.lua:82-128,244-275` | 纬向基温、基础降水 70、湿度/风速 |
| 6 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-367,290-294` | 高程降序 MFD；“<6000 才蒸发” |
| 7 | `04-songs-of-foss:sote/libsote/hydrology/gen-dynamic-lakes.lua:171-254` | 动态湖泊蓄水/溢流/合并 |
| 8 | `04-songs-of-foss:sote/libsote/post-tectonic.lua:4-27` | 等高消平 |
| 9 | `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` | 群系逐条匹配、无 break（后匹配覆盖） |
| 10 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` | 42 群系顺序（`rocky-wasteland` 首位） |
| 11 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86,155-156,190-232,438-500` | 功能型乘子、sand/clay 错列、软上限 60000 |
| 12 | `04-songs-of-foss:sote/game/entities/world.lua:405-420` | 仅 `settled_province` 月度弛豫 |
| 13 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148,184-238` | NPP/觅食产出公式 |
| 14 | `04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:31-59` | 运行期 `love.math.random`（反例） |
| 15 | `26-worldengine:worldengine/generation.py:218-233` | 100 个冻结子种子 |
| 16 | `26-worldengine:worldengine/simulations/precipitation.py:31-109` | 降水无雨影（README 超卖） |
| 17 | `26-worldengine:worldengine/simulations/biome.py:10-116` | Holdridge 7×8；`"bare rock"` 未注册（`:111`） |
| 18 | `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85` | 46 步 `{id, run}` 管线 |
| 19 | `25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52,80-90` | 风带水汽扫描与雨影公式 |
| 20 | `25-fantasy-map-generator:src/model/physical/river-generator.ts:17-19` | 成河/通航阈值 30/100 |
| 21 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:32` | `Math.random = Alea(seed)`（反例） |
| 22 | `02-gaia-maker:src/planet/heat_transfer.rs:50-102` | EBM 温度 6 次子迭代双缓冲 |
| 23 | `02-gaia-maker:src/planet/biome.rs:194-265` | 群系优先级 + 迟滞相变 |
| 24 | `02-gaia-maker:src/planet/animal.rs:20,44-120,189-235` | 存量 Logistic/拥挤/承载力 |
| 25 | `02-gaia-maker:src/planet/sim.rs:12-13,97` | `Sim.rng` 不入档（反例） |
| 26 | `02-gaia-maker:src/planet/plague.rs:36,46-95` | 瘟疫状态机与空入口 |
| 27 | `05-stella-dei:src/simulation/planet.zig:702-714,773-794,819-822` | 热容混合、并行写竞争、温室量纲错 |
| 28 | `16-veloren:world/src/sim/erosion.rs:744-750`、`world/src/sim/mod.rs:889-893` | 100 步侵蚀与参数 |
| 29 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991` | 位置+日期哈希局部随机 |
| 30 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2551-2646,4528-4575` | 9 步管线、群系 presence 软混合 |
| 31 | `01-ashfolk:src/generation/erosion.ts:7-14` | 液滴侵蚀参数 |
| 32 | `01-ashfolk:src/simulation/world/water-recomputation.ts:11,101-117` | 0.7 s 静默后全图重算水文（反例/参照） |
| 33 | `01-ashfolk:src/simulation/nature/succession.ts:24-32,72-124,180-211` | 顶极哈希、恢复/留种参数 |
| 34 | `01-ashfolk:src/world/cell-set.ts:1-87`、`src/simulation/nature/surface.ts:8-24` | 活跃集、每 tick 32 行 |
| 35 | `13-widelands:src/editor/map_generator.cc:255-425` | 中点位移 + 1024 桶直方图均衡 |
| 36 | `20-powder-toy:src/SimulationConfig.h:10-23`、`src/simulation/Simulation.cpp:2292-2409,2411-2517` | 双网格、七阶段、相变/热传导/压力修正 |
| 37 | `20-powder-toy:src/simulation/Air.cpp:260-330`、`src/simulation/SnapshotDelta.cpp:5-30` | 粗格空气场、快照差分 |
| 38 | `20-powder-toy:src/simulation/elements/FIRE.cpp:304-318`、`WATR.cpp:30-46` | 点燃概率门、水相变阈值 |
| 39 | `21-sandspiel:crate/src/lib.rs:28-36,94-108,180-231`、`species.rs:905,1024,1158` | 4 B Cell、写戳、奇偶扫描、`Math::random` 反例 |
| 40 | `22-sands-of-rust:shaders/compute.frag:46-122`、`src/field.rs:40-61` | BCA 四相位、CPU/GPU 漂移 |
| 41 | `24-alien:source/Engine/Impl/Kernels/ObjectProcessor.cuh:245-262`、`CudaNumberGenerator.cuh:114-130` | SPH 压力、主机随机不可复现 |
| 42 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40`、`AtmosphereSystem.Processing.cs:620-640` | 归档扩散、跨帧预算游标 |
| 43 | `10-project-porcupine:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228-253`、`AtmosphereComponent.cs:92-120` | 房间对传热、气体字典（缺陷反例） |
| 44 | `09-goblin-camp:Source/Eden/Map.cpp:510-535` | 共享 `flow` 方向场（反例：不可复现抽签） |
| 45 | `23-thrive:src/auto-evo/simulation/MichePopulation.cs:383-445`、`src/auto-evo/steps/CalculatePopulation.cs:67-69` | 能量→人口；`new XoShiRo` 非确定 |
| 46 | `06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:247-258`、`src/camera.rs:30-42` | Perlin 参数子流；相机 LOD 反例 |
| 47 | `32-worldbox-mcp:docs/game-api-notes.md:15-32` | `WorldTile{main_type, top_type, Height, x, y}`、`zone×64`（第三方） |
| 48 | `w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:72-78` | 地转风 + 12 采样/年 + 雨影（闭源自述） |
| 49 | `37-procgen-links:reports/37-procgen-links/REPORT.md:103-110` | 流功率侵蚀/地形降水/温度快公式（二手） |
| 50 | `15-ss14-docs:src/en/robust-toolbox/toolshed.md:29-50`（旁证） | 类型化调试/工具面（表现与调试章参考） |

> 证据等级：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断（DR-07）。上表 1–46 为专题/蓝图研究回读核验的源码锚点；47–50 为第三方/闭源/二手，只作方向或数据模型参考，不据以下算法结论。完整 85+ 证据锚点见专题 01（70 条）、专题 02（85 条）、专题 03（70 条）、专题 18（104 条）、专题 19（82 条）的“证据锚点汇总”。


> 修订记录（2026-12-18，final-signoff 机械同步）：`INTEGRATE` 标默认关＋`DeferredSettlement` 回退；`HASH` 区分 `StateHash`（50 tick）/`world_hash`（400 tick 或 `HashCadence`）；阶段 2b 引用改 `C-04/STG-2B`；`R0-DEC-*` 补 `R0:` 前缀；`DetL1–3` 别名注；物种/规则补 M-01 门槛；版本引用统一 R0 v0.3.1 / PB v1.1 / ledger v1.2。
