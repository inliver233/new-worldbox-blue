# 第 02 册：底层世界：网格、元胞物理、地形、水文与气候

> 分册定位：把「种子 → 网格 → 地形/水文/气候/群系 → 运行期慢演化 → 元素覆盖层物理 → 表现边界」这条底层链路写成可开工的教材。主要来源：专题 01/02/03/18/19（含 01 附录），蓝图研究 `research-worldgen-climate-gridphysics.md`、`art-baseline-research.md`、`research-weather-disaster-powers.md`、`ext-research-sim-foundations.md`，实测 `prototype-results.md`，草案 03/04/13（只读）。全部裁决与 `CONFLICT_ADJUDICATION.md` 的 A-01…A-03、D-01/D-02/D-07/D-08/D-10 及 `SHARED_CONTEXT.md` §5–§8 保持一致。
>
> 状态戳约定：前作数字用六档强制戳（`【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`，DR-04）；本册引用的原型数字一律写 `【原型实测·sim-core 2026-12-17】` 并带硬件/负载说明；未实测的预算写 `[推断]`/`[待验证]`。锚点格式统一为 `project_id:path:line`。

## 本册导读

底层世界要回答八个问题，本册逐节给出结论、数据结构、伪代码、锚点与验证项：

1. **网格与内存**：地图多大、每格多少字节、哪些字段常驻、哪些稀疏/派生？（§1、§2）
2. **怎么生成**：从种子到可玩世界的固定管线、子种子、确定性边界与失败回滚？（§3）
3. **地形与水**：侵蚀、填洼、汇流、河湖分级、`flow_dir` 位打包；玩家改地形后如何有界重算？（§4）
4. **气候**：温度、风、雨影、湿度、粗格气候与季节；哪些物理值得做、哪些是“宣称超卖”？（§5）
5. **生态底座**：群系数据表、植被功能型与演替、NPP/承载力接口、生态事件与分频？（§6）
6. **元胞物理**：元素层管什么、不管什么；更新顺序、尺度换算、反应表、热传导与相变；CPU/GPU 边界？（§7）
7. **表现与调试**：地形/覆盖层如何从权威字段投影；哪些是纯视图状态？（§8）
8. **预算与验收**：实测数字、各档预算、测试清单与 CI 门禁；旧草案 03/04/13 要改哪里；还有哪些开放项？（§9–§11）

**不同读者的最短路径**：P0 内核实现者读 §1.2 → §2.1–2.2 → §3.1 → §4.3–4.4 → §5.1–5.3 → §6.1 → §7.1–7.4；表现层实现者读 §1.2、§8 与 §9.1；性能/测试工程师读 §1.4、§9；修订草案 03/04/13 的 R1 作者读 §10；主进程裁决者读 §11 与 `synthesis/blueprint/INBOX.md` 的 vol-02 条目。宏观生态演化见第 04 册，调度/实体/AI 见第 03 册，ECS/并行/GPU 通论见第 05 册，存档/Mod/工具链见第 06 册。

## 执行摘要（≤800 字）

本册回答“世界底层如何被表示、生成、改造与演化”。一句话结论：**1024² 方形瓦片 + 32×32 区块；16 B 热层 `TerrainBase` + 稀疏暖层（`EcoDynamic` 64×64、`ElemChunk` 32×32）；生成期一次求解的固定步表管线（冻结子种子）+ 轻物理气候 + 数据表群系 + 优先填洼与高程降序汇流；运行期只读 + 慢弛豫 + 有界 `rehydro`；元胞物理只做稀疏元素覆盖层；CPU 权威、GPU 仅视觉。**

关键约定全部沿用主进程已裁决项：① A-01/D-01 的 16 B 热层注册表（12 字段含 `resource`；`state` 为火/冰唯一权威，`flags` 去火/冰位；`recover/grazed` 入暖层；`shadow/river_flow` 派生不入热层；`flow_dir` 低 5 位流量等级、`level=0` 即无下游，禁用 `8<<5` 溢出写法）；② A-02 稀疏元素覆盖层（4 B/格 × 活跃 32×32 块 = 4 KiB/块，1024² 全活跃最坏 4 MiB、典型 < 0.2 MiB，火/水仍以 `Burns`/`water` 为权威）；③ A-03 尺度换算 `p = v(m/s)/40`（水 2 m/s→1/20、熔岩 0.5 m/s→1/80、烟 3 m/s→1/13）；④ D-02 确定性 L1 同构建同平台逐字节一致（硬门禁）、L2 跨平台/跨构建、L3 全定点仅热点；⑤ D-07 群系“后者覆盖”事实（songs-of-foss 有序表最后匹配生效、`rocky-wasteland` 必须首位）与自研显式 `priority` + 命中即 `break` + 兜底；⑥ D-08 轻物理 + 数据表（26 无雨影、05 温室量纲错 10⁹、02 无风带/洋流）；⑦ D-10 性能数字以 `PERF_BUDGET.md` 为唯一来源——该文件截至本册尚未落盘，本册先引 `prototype-results.md`：1024² 全图 CA 1.79 ms/tick、2048² 7.74 ms/tick（占 8 ms 整步预算 96%）、脏块跳过 0.08–0.98 ms、8 线程 4.65–5.25×，均带硬件与负载注记。

首要动作：冻结字段注册表与 `size_of` 断言；落盘 `worldgen.ron / climate.ron / biomes.ron / ecology.ron / gridphysics.ron / reactions.ron`；实现固定步表管线与阶段热图/金值；统一 `sweep_line` 与 `WorldMap::edit + rehydro`；实现稀疏元素层与活跃块固定工作量预算；渲染/覆盖层只读快照。6 条开放项见 §11，其中网格物理预算（13 章 `environment` 0.30 ms 未含 2b）、粗格空气场分辨率与 `state` 高 4 位用途需主进程裁决。

## 1. 全局约束：常量、每格注册表与确定性口径

### 1.1 常量表（所有章节唯一来源，进 `00` 常量表与 `data_hash`）

| 常量 | 值 | 说明/来源 |
|---|---|---|
| 格距 | 1 格 = 4 m | DR-05 沿用；1 格/tick = 40 m/s，是所有扩散概率换算的分母 |
| 逻辑刻率 | 10 tick/s（1×）；1 tick = 0.1 s | DR-05；倍速 = 每真实秒多跑 tick，不把 dt 乘倍率 |
| 年/日 | 400 tick = 1 年；`DAY_TICKS = 240` | DR-05；四季各 100 tick |
| 世界规模 | 默认 1024²（1,048,576 格）；低配 512²；大图 2048²；压力档 2048² | 草案 13 预算表；`SHARED_CONTEXT` §5 Q6 |
| 区块 | `CHUNK = 32`（1024 格/块）；逻辑区 64×64（2×2 块）；`EcoDynamic` 按 64×64 懒分配 | 专题 01/02/18；蓝图研究 §1.1.3 |
| 粗格气候 | `C = clamp(size/4, 128, 256)`：512²→128²、1024²→256²、2048²→256²（1/64） | 蓝图研究 §2.2；`04-songs-of-foss:sote/game/entities/world.lua:95`（`climate_grid_size = 256`） |
| 高程单位 | `elev: i16` 分米（dm），海平面 0；水深 `water: u8` 分米 | 草案 03 §2.1；`elev_dm/10` 为米 |
| 温度 | `temp: i8` 摄氏基准温度（不含季节/局部热源） | 蓝图研究 §1.1.2、§3.1 |
| 雨影/湿度 | `moist: u8` 0–255 权威值；`shadow: i8` 派生不落盘 | A-01、D-01；蓝图研究 §3.3 |
| 河网 | `flow_dir`：高 3 位方向 0–7（E,SE,S,SW,W,NW,N,NE），低 5 位 `min(31, ilog2(flux))`；`level=0` 无下游 | A-01、D-01；专题 01 冲突 3 |
| 河分级阈值 | `T = clamp(land/300, 64, 4096)`；`RiverClass = None / Creek(<3T) / Trunk(<9T) / Great(<27T) / Mega` | 蓝图研究 §1.3.1；1024² land≈55 万时 T≈1833，`ilog2(T)=10` |
| 季节 | 春 0 tick/+0℃/flow 1200‰；夏 100/+7/800；秋 200/−3/1000；冬 300/−12/600 | 蓝图研究 §5.2；草案 04 §1.1 |
| 生成版本 | `gen_version: u32` + 冻结子种子槽表（32 槽，16 已用） | 蓝图研究 §2.4；`26-worldengine:worldengine/generation.py:218-233` |
| 对照种子 | 135 / 136 / 3271（1024²），仅复现命名，不作验收阈值 | DR-05 |

### 1.2 分层字段注册表：16 B 热层 + 暖层 + 冷层 + 派生

**总则（A-01/D-01 细化）**：每格常驻、参与裁决、入档且入 `world_hash` 的“热层”固定 16 B；其余字段按“稀疏/可重算/粗格”分入暖层、冷层或派生缓存。`Chunk` 的每格字段只在 `wb_world::chunk` 定义一次，其他 crate/文档只引用；任何新增字段先改 `FieldDef` 注册表并通过 CI 的 `size_of` 断言。

**热层 `TerrainBase`（16 B/格）**——行视图按对齐重排（`owner u32` 在前、`elev i16` 次之，其余 10 个 `u8`），使 `#[repr(C)]` 恰好 16 B 无填充：

| 偏移 | 字段 | 类型 | 字节 | 语义 | 裁决要点 |
|---:|---|---|---:|---|---|
| 0–3 | `owner` | `u32` | 4 | 领土 `RealmId`（0 无主，实际控制；行政边界另层稀疏） | 08 只读；不缩 `u16` |
| 4–5 | `elev` | `i16` | 2 | 床面高程（dm，海平面 0） | 08/09/10 只读 |
| 6 | `biome` | `u8` | 1 | `BiomeId`（生成期单标签） | §6.1 |
| 7 | `water` | `u8` | 1 | 基准水深（dm，0 为陆）；**水的唯一权威** | 元素层经桥接加/减，不另起水 CA |
| 8 | `moist` | `u8` | 1 | 权威湿度 0–255（含雨影最终值） | 不含 `base_moist` 双重计湿 |
| 9 | `temp` | `i8` | 1 | **基准温度**（℃，不含季节/局部热源） | 季节与热源只经 `temp_at()` 查询 |
| 10 | `veg` | `u8` | 1 | 植被量 0–255 | 火/生态/渲染共用 |
| 11 | `tree` | `u8` | 1 | 树高（米） | 砍伐/遮挡/燃料 |
| 12 | `state` | `u8` | 1 | 位 1:0 火（0 无/1 燃烧/2 焦土/3 保留）；位 3:2 冰（0 无/1 薄/2 厚/3 保留）；位 7:4 见 §11 开放项 1 | **火/冰唯一权威**（A-01）；草稿 03 的 `rsv` 转正为 `state` |
| 13 | `flags` | `u8` | 1 | bit0 `FRESH`、bit1 `BRACKISH`、bit2 `SNOW`、bit3 `BRIDGE`、bit4 预留（码头/农田）、bit5 `ROAD`、bit6 `LAKE_OUTLET`、bit7 预留（盐碱/污染） | 移除旧 ICE(bit2)/FIRE(bit4) 位，改由 `state` 单一写入 |
| 14 | `flow_dir` | `u8` | 1 | 高 3 位下游方向 0–7；低 5 位 `min(31, ilog2(flux))`；**`level=0` 即无下游、方向位清零** | 禁止“8=无下游”（`8<<5=256` 溢出为 0=东向） |
| 15 | `resource` | `u8` | 1 | 高 4 位矿种、低 4 位丰度 | **口径补全**：A-01/D-01 的文字枚举行了 11 个字段（1+2+1×9=15 B），16 B 必须含草稿 03 十二字段中的 `resource`；本册按 16 B 含 `resource` 记账（见 §11 开放项 6） |

合计：4 + 2 + 10×1 = **16 B**。`1024² = 16 MiB`、`2048² = 64 MiB`，与 A-01 一致。`size_of::<CellFields>() == 16`、`FIELDS` 中 Hot 层字节和 = 16、`state`/`flags` 位不重叠，全部进 CI。

```rust
// wb_world::chunk —— 每格字段唯一 owner（03 章）；SoA 按列存储，行视图仅用于打包/哈希/存档
pub const CHUNK: usize = 32;
pub const CHUNK_CELLS: usize = CHUNK * CHUNK; // 1024

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CellFields {          // 16 B 行视图（字段顺序为对齐重排，语义与注册表一致）
    pub owner: u32,              // 0..3
    pub elev: i16,               // 4..5
    pub biome: u8, pub water: u8, pub moist: u8, pub temp: i8,
    pub veg: u8, pub tree: u8, pub state: u8, pub flags: u8,
    pub flow_dir: u8, pub resource: u8, // 6..15
}
const _: () = assert!(core::mem::size_of::<CellFields>() == 16);
const _: () = assert!(core::mem::align_of::<CellFields>() == 4);

pub struct ChunkHot {            // 16 KiB/块；SoA 分列，迭代按列向量化
    pub biome: [u8; CHUNK_CELLS], pub elev: [i16; CHUNK_CELLS], pub water: [u8; CHUNK_CELLS],
    pub moist: [u8; CHUNK_CELLS], pub temp: [i8; CHUNK_CELLS], pub veg: [u8; CHUNK_CELLS],
    pub tree: [u8; CHUNK_CELLS], pub owner: [u32; CHUNK_CELLS], pub state: [u8; CHUNK_CELLS],
    pub flags: [u8; CHUNK_CELLS], pub flow_dir: [u8; CHUNK_CELLS], pub resource: [u8; CHUNK_CELLS],
}
pub struct ChunkWarm {           // 暖层：按需分配，Option 指针每块仅 4×8 B
    pub eco: Option<Box<EcoDynamic>>,      // 64×64 超块，2 B/格（recover u8, grazed u8）
    pub elem: Option<Box<ElemChunk>>,      // 32×32 区块，4 B/格 + 128 B present + 128 B moved
    pub territory: Option<Box<TerritoryChunk>>, // settlement_owner u32 + dist u8（dist 派生）
}
pub struct Chunk { pub hot: ChunkHot, pub warm: ChunkWarm, pub revision: u64, pub dirty: [u64; 16], pub active: bool, pub last_tick: u64 }

pub enum Layer { Hot, Warm, Cold, Derived }
pub struct FieldDef { pub name: &'static str, pub ty: &'static str, pub bits: u16, pub bytes: u16,
    pub layer: Layer, pub adjudicates: bool, pub renders: bool, pub saved: bool, pub hashed: bool, pub owner: &'static str }
```

**暖层（按块懒分配、稀疏、可存档）**：

| 层 | 粒度 | 字段 | 字节/格（分配后） | 分配条件 | 说明 |
|---|---|---|---:|---|---|
| `EcoDynamic` | 64×64 超块（=2×2 Chunk） | `recover: u8`（剩余季度 0–255）、`grazed: u8`（采食压力 0–255，每 10 tick 衰减 1） | 2 | 块内任一格 `recover>0` 或 `grazed>0` | 留种成败用 `recover` 初值编码（成功 = `years_to_mature×4`，失败 = 0 且走 `degrade_to`）；`years_to_mature≤5` → 最大 20 季度，u8 不溢出 |
| `ElemChunk` | 32×32 区块（与 Chunk 对齐） | `kind u8, life u8, aux u8, temp_idx u8` + 块级 `present: [u64;16]`、`moved: [u64;16]` | 4（+0.25 元数据） | 块内任一格 `kind != Empty` | 4 KiB/块；`temp_idx` 查 256 项温度 LUT（覆盖 −50…1500℃，含熔岩 1200℃），见 §7.2 |
| `Territory` | 32×32 区块 | `settlement_owner: u32`（存）；`dist: u8`（派生重算） | 5（仅聚落占用块） | 有聚落的块 | 不占热层；`dist` 不入档 |

**冷层/派生（不占每格热预算，可不入档，读档重建）**：

| 名称 | 形态 | 1024² 大小 | 入档 | 说明 |
|---|---|---:|---|---|
| `ClimateGrid` | `C×C` 粗格（`temp_sea i8, precip u8, humidity u8, wind_dir u8, wind_speed u8, season_amp u8, npp u16`） | 256²×9 B ≈ 590 KiB | 否（由世界参数重算） | §5.4；NPP 每季重算 |
| `shadow` | `Vec<i8>` n 格 | 1 MiB | 否 | 雨影派生；生成期全扫一次，编辑期按 `dirty_lines` 差值维护 |
| `HeatSources` | `BTreeMap<Cell, i16>` | 稀疏 | 是（稀疏） | 熔岩/火/神力的局部热增量（℃，非每格） |
| `Burns` | `BTreeMap<Cell, Burn{left: u8, intensity: u8, seeded: bool}>` | 稀疏 | 是（稀疏） | 火场唯一权威；与专题 03 的“活跃燃烧格”一致 |
| `field.terrain_dist` | 每格按需重算 | 0（不落数组） | 否 | 距海/距河距离只用于生成与图层 |

**内存核算（稳态典型 / 最坏）**：

| 尺寸 | 热层 | 暖层最坏（EcoDynamic + Elem） | 冷层（粗格气候 + 空气/热场 Phase 2） | 典型稳态合计 |
|---|---:|---:|---:|---:|
| 512² | 4 MiB | 0.5 + 1 = 1.5 MiB | 0.13 + ≈0.75 MiB | ≈ 5–6 MiB |
| 1024² | 16 MiB | 2 + 4 = 6 MiB | 0.59 + ≈1.5–3 MiB | ≈ 18–22 MiB |
| 2048² | 64 MiB | 8 + 16 = 24 MiB | 0.59 + ≈6–12 MiB | ≈ 72–90 MiB |

> 这与草案 13 的 512 MiB/1 GiB 稳态内存上限相比宽裕两个数量级；真正的约束是**单步时间**（§9），而非热层内存。`world_hash` 范围 = 热层 12 列 + 暖层已分配块（`recover/grazed/elem` 非空部分）+ 实体表定点字段 + `WorldHeader` + `WorldGenSpec`；不含 `shadow`、`ClimateGrid`、派生缓存、容器槽位/遍历顺序。

### 1.3 确定性口径：D-02 的 L1/L2/L3 与生成/运行两段承诺

主进程 D-02 采纳“分级确定性”，专题 01 的 Tier 0/1/2 与之映射如下（本册以此为准，其他章节只引用）：

| D-02 级别 | 本文对应 | 范围 | 承诺 | 手段 | 验证 |
|---|---|---|---|---|---|
| **L1（首版硬门禁）** | 运行期 Tier 1 | 逻辑刻裁决/模拟 | 同构建 × 同平台 × 同种子 × 同命令 → 逐字节一致 | 固定 dt；裁决只许整数/Q12/Q16 定点/查表/千分比 `chance`；`f32` 只进白名单非裁决字段；随机 `hash(seed, SystemId, cell/id, tick, salt)` 或入档 PRNG 子流；并行只做“只读输入 → 分区私有 → 有序提交”；预算用固定工作量（块数/格数/节点数），墙钟预算只作遥测 | 双实例逐拍 `world_hash`；线程 1 vs 8 哈希一致；命令回放 |
| **L2（目标，非首版门禁）** | 生成期 Tier 0 | 世界生成（噪声/侵蚀/填洼/汇流/气候/群系） | 同种子 + 同 `WorldGenSpec` + 同 `gen_version` → 跨平台/跨构建一致 | 哈希值噪声只用 `+ − × ÷ floor sqrt`（IEEE 754 正确舍入）；`sin/cos/exp/pow` 走自研固定 1024 项 Q16 LUT；中间 `f64`，写回热层前量化；阶段子种子冻结；`content_hash` 只哈希量化后的整数列 + `gen_version` | Windows/Linux 双平台 `content_hash` 金值；噪声/单步金值；RNG 序列锁 |
| **L3（可选，仅热点）** | 运行期 Tier 2 | 联机锁步/哈希对比失败时的概率、坐标热点 | 任意平台/线程数逐字节一致 | 白名单公式改 Q12/Q16 定点或整数表 | 跨平台对照夹具 |

**禁用清单（CI 静态检查 + clippy `disallowed_methods`）**：`rand()`/`thread_rng()`/`Math.random()`/`time()`/`SystemTime` 进入 `wb_world`/`wb_sim`；`f32::sqrt/powf/exp/sin/cos/ln/atan2` 进入裁决层（`wb_sim` 仅白名单函数）；`HashMap/HashSet` 的迭代参与写入或哈希（只可按 key 查找）；用墙钟毫秒数决定“本 tick 处理多少格”（必须换算成固定格数/块数，墙钟只用于遥测与 UI 响应守卫，见 `INBOX` theme-11 2026-12-17T19:10 条目）。

**浮点替换表（关键项）**：

| 位置 | 旧写法 | 替换 | 说明 |
|---|---|---|---|
| 火蔓延 `(f/255)^1.5` | `powf(1.5)`，`p: f32` 与 `u01` 比较 | `SPREAD_LUT[256]: u16 = round(1000·0.08·(f/255)^1.5)`（上限 80）；风因子整数 `×30/×10/×3` 再 `/10`；斜角 `×7/10`；最后 `chance(..., p_permille)` | 蓝图研究 §5.6(6)；`04-气候与生态.md:203-231` |
| 转向/8 向 | `cos/sin/normalized` | `DIR8` 表 8 个 `(i8, i8)` + Q12 权重查表 | 与 09 章同表；`05-stella-dei` 教训 |
| 承载力 | 5 因子 `f32` 乘积 + `ceil` | `range_fit_q10` 查表 + Q10 整数乘积（0–1024） | §6.3 |
| 季节水深 | `(base as f32 * flow).round()` | `(base as u16 * flow_permille + 500) / 1000` | 季节系数 1200/800/1000/600‰ |
| 热传导/相变（元素层） | 浮点温度 | `temp` 用 LUT 索引 `u8` 或 `i16`（0.1℃），概率用 `chance(n, 250)` 整数 | §7.5 |
| `world_hash` | 直接哈希 `f32` 位模式 | 只哈希整数/定点/事实列；`f32` 先量化（如 `round(x×1024)`） | 蓝图研究 §1.2.2 |

### 1.4 性能数字与状态戳（唯一来源：prototype-results → PERF_BUDGET）

主进程 D-10 规定 `synthesis/blueprint/PERF_BUDGET.md`（由 `prototype-results.md` 派生，EV-P 条目）为唯一性能数字来源。**截至本册撰写，`PERF_BUDGET.md` 尚未落盘**；本册所有实测数字直接引自 `synthesis/blueprint/prototype-results.md` 的“sim-core 微基准（2026-12-17）”一节，并统一加戳 `【原型实测·sim-core 2026-12-17】`。测试环境与口径：

- 硬件：`12th Gen Intel Core i7-12700H`（6 P 核 + 8 E 核，14 核/20 线程，24 MiB L3）；15.8 GiB RAM；Windows 11 Home China 10.0.26100；rustc 1.100.1，`x86_64-pc-windows-msvc`，`opt-level=3, lto="thin", codegen-units=1`。
- 口径：每项多 tick/多轮取中位数，再对 3 次完整运行取中位数；**测试期间机器有约 50% 背景 CPU 占用，run2 出现负载尖峰**；波动 >20% 的项标 `[波动]`，只按量级使用；正式基线须空闲机器复测。

| 基准项 | 规模 | 实测（中位数） | 备注/状态戳 |
|---|---|---|---|
| CA 串行·全量扫描·动态期 | 1024² | **1.79 ms/tick**（p95 2.47–2.71，max 3.57） | 1.71 ns/格；3 次 1.79/1.79/1.74；每 tick 读 `u8` 类型 + `u16` 能量、写双缓冲 `【原型实测·sim-core 2026-12-17】` |
| CA 串行·全量扫描·动态期 | 2048² | **7.74 ms/tick**（7.74/13.22/7.45；干净两次 7.45–7.74）`[波动]` | 1.85 ns/格；≈ 8 ms 整步预算的 96% |
| CA 脏块跳过·动态期 | 1024² / 2048² | 0.408 ms（活跃 161/1024 = 15.7%，4.3×）/ 0.982 ms（342/4096 = 8.3%，8.3×） | 与全量逐字节一致 |
| CA 脏块跳过·完全静止后 | 1024² / 2048² | 2.1 µs（约 800×）/ 8.1 µs（约 860×） | 活跃块 0；沉降分别耗 666 / 1301 tick |
| CA 脏块跳过·稳态+顶部降雨 | 1024² / 2048² | 0.773 ms（活跃 29.3%，2.6×）/ 1.54 ms（14.6%，4.8×）`[波动]` | 粒子穿全图，收益有限 |
| CA 脏块跳过·局部笔刷 33×33 | 1024² / 2048² | 0.080 ms（活跃 3.8%，24.5×）/ 0.124 ms（1.3%，57.4×） | 典型编辑/神力场景 |
| 并行 CA·全量（2/4/8/20 线程） | 1024² / 2048² | 1.60× / 2.77–3.02× / 4.65–5.25× / 6.38–6.89× | 全部与串行逐字节一致；8 线程为拐点 |
| 并行 CA + 脏块跳过（8 线程，降雨） | 1024² / 2048² | 0.405 / 0.752 ms（仅 1.9× / 2.05×） | 工作量 <0.3 ms 时 rayon 调度开销占比高 |
| 噪声·白噪声（xoshiro256**） | 1024² | 0.895 ms（1.17 G cell/s） | 生成期可用 |
| 噪声·4 倍频 value-noise fBm | 1024² f32 | 40.5 ms（25.7 M cell/s，38.6 ns/格）`[波动]` | 每 tick 重算不可行，只用于生成期/缓存 |
| RNG·PCG32 / xoshiro256** `next_u32` | 1e8 个 | 109.0 ms（1.12 ns/个）/ 96.3 ms（0.96 ns/个） | 对齐官方/参考向量 |
| 空间哈希·构建/查询/动态 | 10 万点，cell=16 | 构建 3.29 ms；查询 1.03–1.11 µs/次（朴素 81.4 µs，约 74×）；动态操作 46.6 ns/op | 桶内 `Vec` 有堆分配；生产版用固定 8×8 桶 + CSR（D-06） |
| 存档·10 万实体 SoA（56 B/行，5.34 MiB） | — | 手写列式编码 6.73 / 解码 6.90 ms（其中逐字节 FNV-1a 5.52 ms）；纯列 1.22 / 1.38 ms；bincode 1.54 / 2.32 ms | 校验改用 CRC32/xxhash/blake3；元素层存档见 §7.6 |

**读法**：① 全图每 tick 精算 CA 在默认档吃 4 ms 预算的 45%、大档吃满 96%，所以**“活跃块精算 + 远区积分”是硬约束而非优化**；② 脏块跳过的收益在静止（~800×）、局部编辑（24–57×）和动态期（4–8×）是数量级真实的，但“顶部持续降雨/全图事件”只有 2.6–4.8×，必须配预算封顶与分帧；③ 工作量 <0.3 ms 的阶段并行不划算，应串行或并入更大的并行批次；④ 截至本册无“生产级火/温/压/蒸汽/植被”的实测，专题 03 的 10–20 ns/格·步与蓝图研究的 0.5–0.6 ms 均为估算 `[待验证]`，M1/M6 必须以 `wb_headless bench-elem` 实测后回填 `PERF_BUDGET.md` 的 EV-P 条目。

<!-- VOL02_APPEND -->
