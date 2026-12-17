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
// 1024² 初始值（[推断]，M1 实测后写 PERF_BUDGET）：
//   elem_blocks = 64, elem_cells = 65_536, field_cells = 16_384, hydro_cells = 4_096
pub struct ElemCursor { pub phase: u8, pub next_block: u64, pub cells_done_in_block: u32 } // 入档；空则 phase=0

fn step_elem_budget(w: &mut World, tick: Tick, b: &WorkBudget) {
    let mut done_blocks = 0u32; let mut done_cells = 0u32;
    // 到期活跃块按 ChunkIdx 升序（BTreeMap 迭代，序稳定）；从游标续跑
    for (cidx, chunk) in w.elem.iter_due_sorted(tick, &mut w.elem_cursor) {
        if done_blocks >= b.elem_blocks || done_cells >= b.elem_cells { w.elem_cursor.next_block = cidx; break; }
        let n = step_elem_chunk(chunk, cidx, tick, b.elem_cells - done_cells); // 只遍历 present 位图命中的格
        done_cells += n; done_blocks += 1;
    }
    w.telemetry.record("elem", done_blocks, done_cells, wall_ms()); // 墙钟只记遥测，不参与裁决
}
```

**为什么**：① 成本与“活跃量”而非面积成正比（`01-ashfolk` 的 `CellSet` 紧凑索引 + `retain`，`src/world/cell-set.ts:1-87`；`14-space-station-14` 大气 15 TPS + 跨帧游标 `AtmosphereSystem.Processing.cs:620-640`）；② 固定工作量让“同一 tick 处理到哪”与机器速度无关，回放/联机不因慢机分叉；③ 墙钟遥测用于报警与画质/LOD 守卫，不改变模拟。**代价**：需要游标入档、欠账可见（`elem_backlog`），极端全图事件（全图着火）下会把更新摊到多 tick——这正是预期行为，而不是让单 tick 爆预算。**降级**：全图级事件（大洪水/大火灾）优先走 04 章 `Burns`/`water` 的解析式/稀疏表，元素层只做局部现象（§7.1）。

### 2.3 稀疏层的分配、枚举与回收

- `EcoDynamic`（64×64）：`BTreeMap<SuperIdx, EcoDynamic>` 或直接挂在 2×2 `Chunk` 的首块；仅当超块内任一格 `recover>0 || grazed>0` 时分配；每超块 8 KiB（2 B/格 × 4096）。全图最坏 1024²：256 个超块 × 8 KiB = 2 MiB。
- `ElemChunk`（32×32）：`BTreeMap<ChunkIdx, ElemChunk>`（按 `ChunkIdx` 升序迭代，保证确定性；**不用 `HashMap` 迭代**）。每块 4 KiB 负载 + 128 B `present` 位图 + 128 B `moved` 位图。分配条件：块内出现首个非空元素（神力/桥接/生成）；回收条件：`present` 全 0 且持续 400 tick（确定性计数），释放内存并从 `BTreeMap` 移除；读档时按存档位图重建。
- `present` 位图：`[u64; 16]`，位 `y*32+x` 为 1 表示非空；遍历用 `trailing_zeros()` 跳空格（非空率 <20% 时把 1024 格成本压到 ~200 格）；`moved` 同理，每 tick 清零（`memset` 128 B/块，成本可忽略），替代 8 位写戳（避开 `21-sandspiel` 8 位 `clock` 约 128 tick 回绕误跳的坑，专题 03 避坑 7）。
- 稀疏层与区块脏位：`Chunk.dirty: [u64; 16]` 每格 1 位，写入口置位；消费者（渲染分块网格、寻路 `PassGrid`、覆盖层、增量存档）各自读后清自身标记；`Chunk.revision: u64` 每次写 +1，供缓存判过期（`12-mindustry` 的 `Tile` 双事件/单写入口思想，`core/src/mindustry/world/Tile.java:240-260`）。

### 2.4 权衡与自研动作（本节）

| 方案 | 最强理由 | 被否/保留原因 |
|---|---|---|
| 32×32 区块（采用） | 与 16 B 热层预算对齐：1024 格 × 16 B = 16 KiB/块；`ElemChunk` 1024 格 × 4 B = 4 KiB；位图 1024 位恰好 16×u64；单块重建 ≤0.25 ms 预算可算 | — |
| 64×64 区块 | 区块数少 4×、边界少一半、并行粒度更大 | 单块热层 64 KiB、元素块 16 KiB，重建/上传超单帧预算；与草案/专题已定的 32×32 冲突 |
| 16×16 区块 | halo/邻块唤醒放大更小（原型指出 3×3 邻块唤醒使“每变化 1 块≈多算 18 块”） | 块数 ×4、元数据与调度开销上升；可用 16×16 **子块位图**（在 32×32 块内用 4 个 256 位掩码）替代 `[待验证]` |
| 每格对象/实体 | 直观、可按需挂组件 | 10 万格 DOM/GameObject 爆炸（`10-project-porcupine` 反例）；GC/缓存/存档全输 |

**自研动作**：M1 定义 `ChunkHot/ChunkWarm/CellFields/FieldDef` 与 `size_of==16` 断言；M2 实现 `GridTopology` 方形实现 + `Chunk` 索引/位图工具；M3 实现三档活跃与固定工作量预算游标（入档）；M4 实现 `EcoDynamic`/`ElemChunk` 稀疏分配与回收；全部配单测（边界、环面、位图遍历、游标续跑等价于不中断）。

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
    Climate=8, Moist=9, Biome=10, Transition=11, Resource=12, Fresh=13, Sites=14, Roads=15 } // 16..31 预留
pub struct StageSeeds([u64; 32]);
fn derive_stage_seeds(seed: u64) -> StageSeeds {
    let mut s = StageSeeds([0; 32]);
    for i in 0..32 { s.0[i] = stream(seed, SystemId::WorldGen, 0, 0, i as u64).next_u64(); } // SplitMix64
    s
}
```

- **规则**：每步只读前序输出 + 自己的子种子；并行阶段只读共享输入、不共享 RNG；所有平局用 `(key, cell_idx)` 全序；新增步骤只能取新槽并升 `gen_version`，**禁止插队改映射**（`26-worldengine` 的“0.19.0 后不要改这里”注释是正例，`worldengine/generation.py:218-233`）。局部随机一律 `hash(stage_seed, x, y, purpose)`（哈希值噪声见专题 01 §算法 2：`lattice(i,j,salt)` SplitMix64 风格 + smoothstep 值噪声，只用 `+ − × ÷ floor`，噪声 `f64` 中间量，写回前量化）。
- **用量化保护确定性**：`elev` 分米、`temp` 摄氏整度、`moist` 0–255、`tree` 米、`water` 分米；`content_hash` 只哈希 12 列整数（+ `gen_version` + 冻结阈值），不哈希浮点中间量。
- **存档头 `WorldHeader`**：`{ gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, data_hash, content_hash }`；`data_hash` 覆盖 `worldgen.ron` 的关键阈值/规则版本；任何生成器改动必须 `gen_version += 1` 并更新金样。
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

**铁律（继承草案 03 §7.1）**：所有地形/水系/群系/归属/覆盖层修改（含神力、脚本、元素桥接）必须走 `WorldMap::edit`；写入口内部完成：合法性/成本校验 → 捕获逆补丁 → 写入热层/暖层 → 置 `dirty`/`revision` → 邻接与派生失效 → `EditLog` 记录 → 调度重算层级。`paint` 类笔刷按 `0.5 + 0.5·cos(d/R·π)` 软边（`01-ashfolk:src/terrain-editing.ts:74-76`），连续笔刷在批次内合并（天然去抖）。

**四级重算（专题 18 冲突 5 裁决，与本册一致）**：

| 层 | 触发 | 范围 | 预算/执行 | 失败/回滚 |
|---|---|---|---|---|
| T0 单格派生 | 任意 `edit` | 高度/温度偏移/群系/占用/覆盖层脏块/`dirty` 位 | 立即（批内 O(改格数)） | 逆补丁可撤销 |
| T1 有界区域 | 水位/河网/连通/寻路/聚落有效性受影响 | `rehydro`：自适应 bbox（24→48→96→128 格）或沿 `flow_dir` 下游到汇；`chunk_revision` 失效 → 寻路/区域图重建 | 事件驱动、按固定 `hydro_cells_per_tick = 4096` 分帧；小编辑（半径 ≤24）目标同步 ≤2 ms `[推断]`；大编辑目标 ≤3 tick 可见新湖轮廓、≤20 tick 完成 `[推断]` | `HydroJob{bbox, cursor, seeds, radius}` 可续跑/取消；重算中 `snapshot()` 返回 `Err(RecomputePending)` |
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
// 默认（worldgen.ron）：north_c=-12, south_c=34, lapse_c_per_m=0.35, sea_blend_dist=8, sea_blend=0.5, noise_amp=2.0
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

**口径统一（裁掉三处旧冲突）**：① **递减率**：草稿 03 写 `0.35 °C/m`（注释“游戏夸张值”）、草稿 04 写“每 100 m 降 6.5 °C”；统一为 `worldgen.ron: lapse_c_per_m = 0.35` 单源，文档写明“地图高程压缩（最高约 145 m）等效于真实约 7.8 km 山峰的垂直气候”，验收“雪线在最高峰 60–80%”按 0.35 校准（蓝图研究 D-01）。② **海洋保温**：草稿 03 的 `sea_dist ≤ 8` 缓和与草稿 04 的水格 `t×0.6 + sea×0.4` 是两套；统一为 `temperature()` 一个函数——陆地按 `lapse` 并受近海 `sea_blend`（默认 8 格/0.5），水格用 `water_moderation`。③ **季节不写回**：`temp` 恒为**基准温度**；季节偏移由 `temp_at()` 查询，季节切换只按块轮询更新 `state.ice` 与 `flags.SNOW`（省一次全图写；蓝图研究 §3.4/§3.7）。局部热源（熔岩/火/神力）放稀疏 `HeatSources: BTreeMap<Cell, i16>`（℃），不进 `temp`；元素层的温度在 `ElemChunk` 内另行管理（§7.2）。

### 5.2 风场与唯一 `sweep_line` 雨影

**统一风场（C-03/D-01）**：`climate.ron` 的 `wind.dir`（默认 `West`）是唯一来源，写入 `WorldHeader.wind_dir` 与 `WorldGenSpec`（禁止运行时 `hash(seed,"wind")` 现算）；生成期雨影扫描、编辑期 `sweep_line`、运行时火蔓延/气味偏置全部读同一 `wind`。每 64×64 块的 ±30° 摆动只用于火/气味，不改雨影方向（否则雨影不再是“一条线”）。P1 可选 3 风带/季节风带（FMG 的 6 个 30° 风带角，`precipitation-generator.ts:126-146`；SoE 的 `sigmoid(6·lat/90)^6` 双向融合，`calculate-continentality.lua:105-116`），v1 不做。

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

### 6.1 群系分类器：显式优先级 + 命中即 break + 兜底

**事实与裁决心智**：`04-songs-of-foss` 的 `recalculate-biomes.lua:18-109` 循环内只有 `t.biome = b` 没有 `break`，实际是**“后匹配覆盖前者”**（列表最后匹配者生效；`rocky-wasteland` 排首位只是被后续命中覆盖的兜底；`bog/marsh/swamp` 因 `has_marsh` 全仓恒 false 永不可达；`biomes-loader.lua:429-472` 的 42 条顺序表）。主报告曾误写“第一匹配者胜出”，D-07 已裁决按“后者覆盖”事实记录，并**更正草稿 04 的“第一匹配”写法**。`26-worldengine` 的 `"bare rock"` 无注册类会在序列化时抛错（`worldengine/simulations/biome.py:111`、`worldengine/biome.py:271-284`）。自研的确定性规则：

```rust
pub struct BiomeRule { pub id: u8, pub name: String, pub priority: i16,
    pub min_temp: i16, pub max_temp: i16, pub min_rain: u16, pub max_rain: u16,
    pub min_elev_dm: i16, pub max_elev_dm: i16, pub min_slope: u8, pub max_slope: u8,
    pub min_soil: u8, pub max_soil: u8, pub min_veg: u8, pub max_veg: u8,
    pub fuel: u8, pub seed_bank_permille: u16, pub regen: u8, pub years_to_mature: u8,
    pub degrade_to: Option<u8>, pub degrade_moist: u8, pub albedo_q8: u8, pub habitability_q8: u8 }
fn classify_biome(f: &CellFeatures, rules: &[BiomeRule] /* 按 priority 降序；末条 priority = i16::MIN 为 fallback */) -> u8 {
    for r in rules { if r.matches(f) { return r.id; } }      // 首条命中即返回（显式 priority 取代“列表顺序”）
    unreachable!("validate() 已断言存在唯一 fallback")
}
```

- **规则集**：v1 采用草案 03 的 **26 条规则 = 16 陆地 + 10 水体/冰**（`deep_sea, shallow_sea, reef, lake, pond, falls, river, stream, estuary→shallow_sea, ice` + `swamp, volcano, alpine, mountain, plateau, beach, tundra, pine, rainforest, forest, grove, desert, badlands, savanna, grassland, meadow`；蓝图研究 D-05 计数更正：不是“23 种”也不是“20+6”）。`estuary` 保留 `BRACKISH` 标记；`rocky-wasteland` 作为陆地兜底（映射到 `badlands` 或新增 `wasteland` id，由内容表定，加载期校验存在）。
- **校验**：`priority` 唯一；末条 `fallback` 无条件；每个 `BiomeId` 至少一条规则且在标准种子集（135/136/3271 等）覆盖率 >0；规则阈值量化后比较，`NaN` 一律不匹配；`degrade_to` 无环。矩阵（25 的 5×26、26 的 7×8 Holdridge）与 `Köppen`/`Holdridge` 只做**派生**（展示/生态查询），不新增每格字节；软混合（`03-worlds:Assets/Scripts/WorldEngine/World.cs:4528-4575` 的 `presence` 归一）只作 `foraging_capacity/arability` 的派生权重，不改 `biome u8`。
- **性能**：先缓存该格气候/坡度/土壤/植被特征再匹配（避免 04 的每格 42 次重复双线性插值）；生成期 O(N·R) 一次可接受，运行期只在显式重算作业（T2/T3）时跑。

### 6.2 植被功能型（派生）、顶极演替与火后恢复

**不新增每格字节**：用派生函数 `pft_mix(biome, veg, tree) -> [u8; 4]`（灌木/草/针叶/阔叶权重，0–255 归一）供生态（食草动物/ NPP）与渲染（色板）查询；参数表 `pft_base` 放 `biomes.ron`（例如阔叶林 `[灌木 10, 草 30, 针叶 10, 阔叶 50]`）。04 的四功能型乘子模型（基准 30000/40000/30000/50000、60000 软上限归一、月度弛豫 `v += (ideal−v)·0.005`，e 折约 16.7 年；`plant-simulation.lua:38-86,190-232,438-500`、`sote/main.lua:96`）作为生成期理想值与调参依据；运行期 `veg` 以 10 tick 再生（更贴游戏节奏）而非仅更新“定居省”（04 只对 `settled_province` 做月度弛豫，未定居区永停生成值，`world.lua:405-420`——自研改为“活跃/半活跃块 + 扰动标脏 + 年度轮询”）。**必测**：04 的 `plant-simulation.lua:155-156` 在 `if sand >= sand_max` 分支里算 `clay_aeration_loss`（应比较 clay）——自研每个乘子独立函数 + 属性测试（clay 超阈必影响 clay 损失、sand 超阈不得影响 clay）。

**混合演替（专题 02 冲突 3 裁决）**：顶极不落盘，由 `biome + 位置哈希 + 该群系允许的植物功能型` 推导（01 式 `climaxOf`，`src/simulation/nature/succession.ts:72-124`；`TREE_SPACING=5`）；扰动只写 `EcoDynamic.recover: u8`（剩余季度 0–255）与 `grazed: u8`：

```text
on_disturb(cell, cause ∈ {Fire, Lumber, Build, Magic}):
    seeded = chance(hash(seed, "seed_bank", cell, cause, tick), 1000, biome.seed_bank_permille)
    eco.recover = seeded ? biome.years_to_mature * 4 : 0       // 最大 5×4 = 20 季度，u8 安全
    if !seeded { state[7:4] = 1; /* 退化阶段；后续按 degrade_to 走（需 §11 开放项 1 批准）*/ }
    mark_active(chunk_of(cell))
each_season(tick % 100 == 0):
    if recover > 0 { recover -= 1; veg += regen_step(progress = 1 − recover/(years_to_mature*4)) }
    else if 6 格内有成熟同类林 && chance(hash(seed,"wind_seed",cell,season), 1000, 100) { recover = years_to_mature * 2 }
    if 未留种 && 连续 2 季 moist < biome.degrade_moist { biome = degrade_to }
    if 已退化 && 连续 2 季 moist ≥ degrade_moist + 20 { 升级回原群系（迟滞 20）}
```

**火后规则**：熄灭时按 `seed_bank` 判留种（成功 `recover = years_to_mature×4`、失败退化）；中途再着火 `recover = 0` 按失败处理；`state.fire=2` 表示焦土（未恢复）。火蔓延概率用整数表：`SPREAD_LUT[fuel] = round(1000·0.08·(fuel/255)^1.5)`（上限 80），乘风因子（顺风 30/侧风 10/逆风 3，斜角 ×7/10）、坡度因子（上坡加速，`01` 的 `exp(1.5·slope·rise)` 0.4–3 可用 16 档整数 LUT 近似）、`(255−moist)/255`、`(512−grazed)/512`；由 `chance(hash(seed, Fire, nb, tick, k), permille)` 判定。燃料消耗 `left -= 1`、`veg -= burn_rate`、`tree` 每 4 tick −1、四邻 `heat += 4`（`HeatSources`）、`moist -= 6`；遇水/冰立即熄；`corner_passable` 阻止斜穿两块山岩。**燃速随倍速不变**：所有“每 tick/每 4 tick”的消耗显式乘周期长度或按 `tick` 判定（`06-rim-rs:plant.rs:193-197` 正确示范；`01` 的墙钟秒驱动是反例）。

### 6.3 NPP、承载力与“生态 → 文明”滞后接口

- **生产层（NPP/觅食口径）**：`ClimateGrid.npp`（u16，每季重算）由 `Te = (18·T_warm − 10·T_cold)/(T_warm − T_cold + 8)`、温度权重查表（替 `exp`，04 用 `1/(1+exp(−0.2(Te−10)))`）、`pp = w·(0.5·grass + 0.4·shrub + 0.3·broadleaf + 0.2·conifer)`、`wood = w·(0.3·conifer + 0.2·broadleaf + 0.1·shrub)`、猎物 `0.125·(pp+wood)`、果/种/海产/真菌分配（`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148,184-238`）生成；`Region.foragers_limit` 明确定义为**“每季可采食热量总量”**而非人口上限，人口上限 = `foragers_limit × 消费效率 / 人均需求`，换算系数同表。
- **分布层（栖息地权重）**：`habitat_score_q10 = Π range_fit_q10(feature, lo, hi)`（Q10，0–1024；多项式查表），`carrying_capacity = Σ (habitat_score · per_cell) >> 10`，再 `min(global_cap)`；`range_fit` 用梯形隶属 + ε 下限，避免纯乘积断崖（专题 02 冲突 5 裁决）。`CapacityCache` 键 `(SpeciesId, RegionId)`，值含 `env_version = hash(season_index, edit_revision, fire_revision)`，任一变化整体失效；区域用 32×32 或 64×64 块，每季只重算环境变化的块。
- **滞后单向接口（必须写入 04/08 章接口契约）**：`RegionSnapshot { foragers_limit, habitability, carrying_capacity, forage_targets }` 每月/季冻结一次；文明只读上一期快照，不读本 tick 生态值；反向影响（定居/农田/砍伐/火）走显式 `WorldMap::edit` 或生态事务记 `grazed/harvested`，形成“生态 → 文明 → 生态”的有延迟闭环，避免 `02-gaia-maker` 的半周期隐式滞后（`src/planet/mod.rs:135-151` 中 `update_civ_energy` 用上周期环境、`sim_civs` 又读本周期生物量）。

### 6.4 生态事件（瘟疫、蝗灾、干旱、火山/核爆改群系）

- **统一事件模型**：每个事件 `{ kind, source, start_tick, remaining, target, state: u8 }` 入 `SparseEvents`（BTreeMap/有序 Vec），必入档、带 `event_id` 与可观测计数（`PlagueStarted/Ended/LocustStarted/Ended/DroughtStarted`），**禁止“有规则无入口”的空函数**（`02-gaia-maker` 的 `cause_plague_random` 为空实现，`src/planet/plague.rs:36,46-95`）。
- **瘟疫**（聚落级，02 式状态机）：`target_pop = pop×(1 − lethality[stage])`，每周期 `pop -= (pop − target/2)·speed[stage]`；工业时代后向最大未感染聚落传播下一阶段；治愈/免疫 2 年；触发入口：神力、商路、迁徙、随机检定。
- **蝗灾**（**[自研设计]**，42 份 SUMMARY 与核心 REPORT 全库零实现）：`LocustSwarm { cell, n: f32, heading, remaining_days }`；每日 `n *= 1 + growth·f(rain, temp, veg)`，`n < 1` 移除，`n > 阈值` 分裂并顺风迁往高 `veg` 邻格；取食 `veg -= bite·n`、`grazed += 96`、农田 `crop_loss += …`；死亡来自降雨/低温/天敌/药喷。参数全部放 `eco_events.ron`。
- **干旱/野火季**：连续 2 季 `moist < drought_moist` 且降水低分位 → `veg` 再生 ×0.5、`recover` 暂停、火险 +50%；`fire_danger = LUT(veg, moist, temp, wind) ≥ 阈值` → 火蔓延概率 ×2。**火/核爆改群系**：`02-gaia-maker` 对 Fire/NuclearExplosion 强制概率 1.0（`src/planet/biome.rs:194-265`）；本作采用更温和的“统一 `disturb(cell, cause)` + 退化/恢复”，仅在神力“焚尽/核爆”时允许强制降级。

### 6.5 更新频率与分频注册表（生态/气候/物理切片，入 `data_hash`；最终由 13 章收口）

| 系统 | 周期（tick） | 相位/错峰 | 范围 | 备注 |
|---|---:|---|---|---|
| 元素层 CA | 1 | 活跃块按 `ChunkIdx` 升序 + 固定工作量游标 | 仅活跃元素格 + 邻格 | 半活跃块 4 tick；休眠不更新 |
| 火（`Burns` 蔓延/熄灭） | 1 | 活跃燃烧格有序 | 仅含 `Burns` 的块 | `HeatSources` 同步更新 |
| 粗格空气/热场（Phase 2） | 1（活跃块）/4（全图低频） | 按块错相 | 活跃粗格块 | §7.7 |
| 植被再生 / 采食衰减 / 水深 | 10 | 活跃块 `phase = hash(seed,"phase",chunk)%10` | 活跃+半活跃块；远区积分 | `grazed` 每 10 tick −1 |
| 季节 / 冰态 / 雪盖 | 100 | 块轮询（32/64 tick 轮完） | 全图按块 | 只写 `state.ice`/`flags.SNOW`，不写 `temp` |
| `ClimateGrid`（含 NPP） | 100 | 懒重建 + 脏块 | 256² | 生成后仅编辑/季节触发 |
| 雨影/湿度编辑传播 | 事件驱动 | `dirty_lines` 有序 | 受影响行 | `sweep_line` 收敛 8 |
| `rehydro` | 事件驱动 | 编辑批次合并 + 固定格数分帧 | 自适应 bbox | §4.4 |
| 生态事件检查 / 账本 | 100（季）/400（年） | 按区域/年切换 | 全图粗查 | 账本 11 项（草案 04 §6） |
| 远区积分（非活跃块） | 8（按块错相） | 非活跃块 | 全图非活跃块 | 必须与逐步精算等价或通过 D9 等价测试（D-02/D12-08） |

**证据锚点（本节）**：`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`；`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`；`26-worldengine:worldengine/simulations/biome.py:10-116`；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,272-288`；`01-ashfolk:src/simulation/nature/succession.ts:24-32,72-124,180-211`、`src/simulation/nature/fire.ts:304-331,386-401`；`02-gaia-maker:src/planet/biome.rs:194-265`、`src/planet/animal.rs:20,44-120,189-235`、`src/planet/plague.rs:46-95`；`23-thrive:src/auto-evo/MichePopulation.cs:383-445`；`16-veloren:rtsim/src/rule/replenish_resources.rs:11-52`（资源丰度因子 + 轮转回补，P2 可选）。

<!-- VOL02_APPEND -->
