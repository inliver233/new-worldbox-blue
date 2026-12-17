# 模拟内核、时间调度、实体/AI、寻路与空间索引：融合设计研究

> 研究稿 v1（2026-12-17），供 R1 逐章融合到 `02-技术栈与架构.md`、`05-生物与神话生物AI.md`（架构/AI 部分）、`09-寻路与空间索引.md`、`13-性能工程与基准.md`、`14-测试与验证策略.md`。**本文不改蓝图正文**；所有结论以「裁决建议 + 可粘贴的数据结构/伪代码/参数表 + SA 编号修改建议」形式给出，由主进程在 R1 取舍。
>
> 证据约定：`[依据: 项目 | 路径:行号]` 表示该锚点已被对应报告核对（行号相对各项目仓库快照，可能随版本漂移，检索时以「符号名 + 路径」为准）；`[依据: CONFLICT_PRESCAN Gxx]`、`[依据: 00-baseline-review C-xx/GAP-xx]` 引用蓝图审查；`[推断]`/`[归纳]`/`[待验证]` 表示研究者推断；`[设计]` 表示本文提出的新方案（尚无外部项目锚点）。
>
> 原型状态：截至撰稿时 `prototype/sim-core` 已落地 `rng.rs`、`ca.rs`、`spatial.rs`、`path.rs`、`save.rs`、`util.rs` 等模块（RNG/PCG32 与 xoshiro、32×32 分块 SoA 的沙水 CA、均匀网格空间哈希、256² A* 与流场、10 万实体 SoA 存档往返），**`synthesis/blueprint/prototype-results.md` 尚未产出**。本文凡涉及实测数字处一律写「待 prototype-results 回填」，§5.8 给出读取与引用协议，R1 融合时以实测替换，不得用本文的估算数字冒充实测。

---

## 0. 结论速览（给 R1 的一页裁决表）

| 议题 | 裁决建议 | 最强反方与为何不选 | 主要依据 |
|---|---|---|---|
| 内核存储范式 | **三层混合**：场层（分块 SoA）＋实体层（分域列式表 + 稀有组件旁表 + 世代句柄）＋视图层（Bevy ECS 仅 `wb_app`/`wb_render`）。不把通用 ECS 当模拟数据库 | SS14 用 ECS + 定向事件撑起 1,100+ 系统、11,537 原型；Thrive 用 Arch 生成并行时间表。但 SS14 自身查询仍是字典枚举、有 2,233 个 `[Dependency]` 系统字段；本游戏「万级规则」是**数据**不是**系统**，ECS 收益不兑现 | CONFLICT_PRESCAN G01/G04；06-rim-rs、02-gaia-maker、01-ashfolk 的反面记录 |
| tick 模型 | 固定 10 tick/s、倍速=每帧多 tick；**8 阶段**（对齐 12）＋发布为 I/O；分频注册表＋哈希错峰；延迟工作进时间轮；重系统走「同线程跨 tick 预算状态机」；结构修改走延迟命令缓冲 | 事件驱动/月步进（Worlds、Neighborly）适合纯宏观；本项目要求逐 tick 可回放、在场实体实时，故微观固定 tick、宏观（rtsim 层）事件/季节驱动 | G02/G14；12 §1；13 §3–§5 |
| 确定性口径（C-02） | **A 为基线**：「逐字节一致 = 同构建 × 同平台 × 同线程数 × 同数据哈希」；**B 为 M13 选项**：裁决链路全整数/定点（Q12/千分比）＋查表三角/幂，`f32` 只留在显示插值与不参与排序/哈希的派生量 | 全链路定点会拖慢首版并增加换算 bug；只做 A 则跨平台存档/回放只能「逻辑一致」 | 00-baseline-review C-02；G03/G16 |
| 离屏与 LOD | 四档：L0 完整个体 / L1 简化代理 / L2 统计群体（保留成员 ID 可展开）/ L3 rtsim 表；**切换只看模拟状态，不看镜头**；身份跨档保持 | rim-rs 用相机视野决定 1–5 vs 15 tick，违反铁律 1；Veloren 的 Loaded/Simulated 以「区块是否加载」为权威信号——那是多人服务器语义，单机上帝视角应改用「模拟热点」 | 06-rim-rs `camera.rs:30-42`；16-veloren `server/src/rtsim/tick.rs:653-670`；13 §4.1 |
| AI 架构 | **宏观 LifeEvent（带冷却/互斥）→ 中观效用选意图（Q12）→ 微观可中断 Job/Intent + 小 FSM/步骤驱动器**；神话生物保留显式状态表（数据化）；HTN 只作少量英雄/将领可选；**不采用 GOAP** | HTN 多步规划（SS14 4 ms 队列/128 NPC 配额）对「多步任务+可中断」最强，但本游戏绝大多数目标单步；纯行为树每 tick 重评且难序列化；GOAP 在 42 份摘要中无实现案例 | G07；14-ss14 `HTNPlanJob.cs:39`、`HTNSystem.cs:26,178,342`；07-keeperrl `monster_ai.cpp:1224-1262` |
| 工作分配 | 优先级类公式＋等待/距离/工具惩罚；**先匹配后移除**；显式预留（物品/站位/在途材料）＋TTL；抢占仅限硬约束或玩家；小批量有界匈牙利匹配（低频、每类 ≤20） | 无中央队列的声明式预留（rim-rs）并发好但线性扫描；全局任务队列（Porcupine）有先删后判丢任务实锤 | 06-rim-rs `reservation.rs:84-320`、`work.rs:129-173`；09-goblin-camp `JobManager.cpp:376-518`；10-project-porcupine `JobQueue.cs:114-153` |
| 寻路 | 保留 09 主体：8×8 空间桶 CSR＋覆盖层、局部 A*（预算 384/上限 2048，`Found/No/Unknown`）、反向流场（发布式只读副本）、32×32 分区连通分量＋走廊＋细化；**增补**：分帧 `poll(budget)`、射线快路径、路径请求调度与降级梯、缓存键与失效 | HPA* 仅 Mindustry 一例（12×12 簇＋raycast）；JPS 零实现案例且与变权地形不兼容；流场后台线程写、主线程读是 Mindustry 反例 | G08；16-veloren `common/src/astar.rs:101,158`；12-mindustry `Pathfinder.java:82,284-355`、`ControlPathfinder.java:88,1130-1212` |
| 性能工程 | 预算表按「地图档 × 人口档 × 内容档」三维；SoA＋位压缩＋定长池；chunk 并行读旧写新；`Scratch` 零分配断言；基准 JSON＋回归门槛（P95 退化 >10% 或 `alloc_per_step.p95` 0→非 0 失败）；prototype-results 实测回填 | 只按 1024²/2000 人一档无法覆盖 300 物种×万级规则；「FPS 高」不等于倍率达标 | 13 §1–§3；G14/G16；00-baseline-review C-16/GAP-13 |
| 测试 | 七层保留并扩充：属性测试、快照测试、确定性回归（线程 1/8、分批 1/2/5、逐步、双实例逐 tick、跨进程）、故事型集成（scenario DSL）、基准回归、内容校验门（schema＋未读字段审计＋三组测试自动骨架）、混沌测试（随机命令流＋随机地形编辑＋故障注入） | 仅期末数字与手写清单会漏掉误工/饿一年/重复交付；497 项测试全绿仍不可交付 | 14 §0–§2；17-project-alice `tests/determinism_tests.cpp:95-119`；13-widelands `regression_test.py:169-378` |

---

## 1. 模拟内核架构裁决建议（对应 02 章）

### 1.1 ECS vs 自研 SoA vs 混合：证据与裁决

**证据综述**（按项目列出范式、规模与可迁移结论）：

| 项目 | 模拟内核范式 | 规模证据 | 可迁移结论 | 锚点 |
|---|---|---|---|---|
| 14-space-station-14 | 运行时 ECS（句柄实体＋数据组件＋单例系统）＋定向事件总线＋原型分发表 | 316 Server / 776 Shared 系统、11,537 实体原型；查询仍是按组件字典枚举，作者注「将来用 Arch」；2,233 个 `[Dependency]` 系统字段 | ECS 收益来自「数百内容系统×万级原型×多人在场」；解耦在实体/事件层，不在系统层；ECS 不自动带来性能 | `EntityEventBus.Directed.cs:533,562`、`EntityManager.Components.cs:2698` |
| 23-thrive | 局内 Arch ECS＋属性声明式生成时间表；生态/物种用 OOP 领域对象 | `[RunsAfter]/[ReadsComponent]/[WritesToComponent]` 拓扑排序成 `SimpleBarrier(2)` 时间槽；更新期禁 `Create` | 「声明式依赖→生成调度」值得抄思想；但生成器绑定 C#/Arch，Rust 需另做 | `MicrobeWorldSimulation.generated.cs:11-37,675-702`、`WorldSimulation.cs:374-388` |
| 16-veloren | 在场实体 specs ECS；离屏 rtsim 独立表（非 ECS）；`bind::<Rule,Event>` | rtsim 每 tick 错峰、`par_iter_mut`；被否方案「未加载 NPC 常驻 ECS」 | 双轨：在场 ECS/表 + 离屏表，用稳定 `ActorId` 连接；未加载个体不做休眠实体 | `rtsim/src/lib.rs:56-65,162-209`、`rtsim/src/data/actor.rs:43` |
| 06-rim-rs | 无引擎依赖的大 `Sim` 状态机＋每 job 阶段枚举 driver＋XML Def/ThinkTree；Bevy 仅前端（0.19） | `rimworld_sim` 55,980 行、`Sim` 60+ 字段；`tick()` 顺序写死 | 引擎无关核心＋命令边界正确；集中巨 `Sim`/线性扫描是反面 | `crates/rimworld_sim/src/sim.rs:729-882`、`crates/rimworld_sim/Cargo.toml:9-14` |
| 02-gaia-maker | 单个 `Planet` Resource＋过程式 12 阶段流水线；ECS 只做壳/渲染/UI | 17,543 行 Rust 交付完整玩法；per-tile ECS 被否 | 网格场不是实体；单 Resource＋阶段函数成本低 | `src/planet/mod.rs:118-151`、`notes/rejected/...per-tile-ecs-entities-and-individual-ai.md` |
| 01-ashfolk | SoA typed-array 网格＋活跃集＋普通对象实体＋固定顺序系统；明确 No ECS、No event bus | 640² 世界；作者自述新增火山改 35 文件 | 注册点分散是自研 SoA 的真实代价，需「内容注册表＋校验门」 | `docs/plan.md:48-79,685-694` |
| 17-project-alice | DataContainer schema 生成的 SoA（54 对象/78 关系）＋固定顺序 tick | 字段 tag 直接控制存档/校验/并行遍历 | 「单一 schema 生成存储/序列化/校验」是数据导向的终极形态，可先手写等价物 | `src/gamestate/dcon_generated.txt`、`system_state.cpp:4937-5570` |
| 12-mindustry | 编译期组件拼装（非运行时 ECS）＋OOP 内容对象 | 48 个 `@Component`、约 498 方块 | 「新增内容只声明注解/数据，IO/同步/池化自动获得」可映射为 Rust 宏/derive | `annotations/.../EntityProcess.java:60-430`、`EntityIO.java:47-123` |
| 07/08/09/13/18/20 | OOP/组件树/对象式＋时间轮/稀疏格网 | 各自单线程模拟 | 大规模个体用「容器内值数组＋错峰」，不逐实体建对象/线程 | 19-citybound `microtraffic/mod.rs:19-105`；20-powder-toy `Simulation.h:38-84` |

**候选对照（Rust 生态）**：

| 候选 | 强项 | 与本项目的冲突/代价 | 结论 |
|---|---|---|---|
| `bevy_ecs` 独立使用 | 成熟、查询/事件/变更检测齐全、与视图层同源 | 与 Bevy 发布节奏绑定（0.18→0.19 数月内破坏性变更）；archetype 迭代顺序非 ID 序，跨版本不稳定；序列化仍需手写；模拟只需 9 阶段固定顺序，调度器价值低 | 不作为内核本体；仅 `wb_app` 使用 |
| `hecs` 0.11.4 | 轻量库（非框架）、`no_std`、依赖少、2026-12 仍活跃（ext-research-sim-foundations §1.2/§2.6） | 同样 archetype 迭代序；无内置变更检测；仅作「若必须 ECS」的备选 | 否（备选：只用于「具名个体/在场实体」子域，裁决仍按稳定 ID 排序） |
| `shipyard` | 并行调度、借用检查严格 | 学习曲线高；迭代序仍 archetype 化；与 Bevy 版本解耦但社区小 | 否 |
| `Arch` | 高性能、生成时间表 | C# 生态（Thrive fork），Rust 无对应成熟度 | 否（只抄「生成调度」思想） |
| `specs` | Veloren 在用 | 维护活跃度低；Veloren 也只用于在场实体 | 否 |
| **自研分域列式表 + 世代句柄 + 稀有组件旁表** | 迭代严格按槽位/ID 升序；每列可独立序列化/位压缩；无宏魔法；可写 `Counting` 分配器断言；与 12 的无状态随机/OrderKey 天然契合 | 需要自己写查询/预留/索引；内容增多后「注册点」会分散（Ashfolk 教训） | **选定（混合三层）** |

**裁决**：采用「**场层 + 实体层 + 视图层**」三层混合：

1. **场层**（`wb_world`/`wb_sim::field`）：分块 SoA 数组（地形、气候、火、湿度、占用位图），不是实体；扩散/传播走双缓冲「读旧写新」`swap`（Gaia Maker `heat_transfer.rs:53-102`；Powder Toy `CELL=4` 粗格场 `SimulationConfig.h:10-41`）。
2. **实体层**（`wb_sim`）：**分域列式表**（`Roster` 人、`Fauna` 动物、`Items`、`Jobs`、`BuildSites`、`Vessels`、`Sites`、`Squads`…），每表是 SoA；**稀有组件放旁表**（`MythState`、`Inventory`、`BeliefStore`、`Wound`、`Pregnancy`），用「槽位→组件」的稀疏映射 + 存在位图。这就是「混合」：热字段列式，冷/稀有组件按需挂载，避免给每只鹿背上 `MythState`。
3. **视图层**（`wb_app`/`wb_render`）：Bevy ECS 仅做渲染实体、UI、输入、相机；从只读快照/差量同步。

**重访触发条件**（写入 02 §3.1）：若出现以下任一情况，再评估「在场气泡内引入通用 ECS」——① 独立模拟系统超过约 200 个且查询组合爆炸；② 需要运行时热插拔系统/Mod 脚本直接注册系统；③ 进入多人预测回滚（需要按 tick 回滚组件集合）。否则不引入。

### 1.2 模块边界（修订 02 §2 依赖图）

草案 02 §2 的箭头 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_data → wb_core` 有两处问题：① `wb_render` 依赖 `wb_save` 不合理（渲染只消费快照，不需要序列化）；② 箭头把「编译依赖」与「数据流方向」混在一起（00-baseline-review C-06/C-07）。建议改为「职责/允许依赖/禁止依赖」表：

| crate | 职责 | 允许依赖 | 禁止依赖 |
|---|---|---|---|
| `wb_core` | `Id` 族、`Tick`、`Cell`、`Layer`、`OrderKey`、`SystemId`、无状态 RNG 与哈希、Q12 定点与查表数学、错误类型 | 仅 `std`（可加 `smallvec` 视需要） | 任何引擎/IO/并行库 |
| `wb_data` | RON schema、继承/标签/变体编译、`validate()`、未读字段审计、`data_hash`、内容注册表 | `wb_core`、`serde`、`ron`、`thiserror` | `wb_sim`、`bevy_*` |
| `wb_path` | 空间索引、`PassGrid` 契约、A*、流场、分区/走廊、路线缓存、路径请求队列 | `wb_core` | `wb_world`（不认 `Chunk`）、`wb_sim`、`bevy_*` |
| `wb_world` | `WorldMap`/`Chunk`、生成管线、编辑与 `revision`、`PassGrid` 实现、环境场（火/水/气候）；`wb_world::elem` 稀疏元素覆盖层（主进程裁决 A-02：4 B/格、仅活跃 32×32 块，火/水仍以 04 章 `Burns`/`water` 为权威，经 `HeatSources`/`water`/`Burns` 三接口交互） | `wb_core`、`wb_data`、`wb_path` | `wb_sim`、`bevy_*` |
| `wb_sim` | 名册/动物/物品/工单、感知-决策-裁决-提交、周期结算、事件归档、rtsim 层、LOD 与调度 | `wb_core`、`wb_data`、`wb_path`、`wb_world`、`rayon`、`serde`、`thiserror` | `bevy_*`、`winit`、`wgpu`、`wb_save`（避免环） |
| `wb_save` | 快照/差量编码、分块压缩、校验、迁移、重放日志；对 `wb_sim` 的只读快照 trait 实现序列化 | `wb_core`、`wb_data`、`wb_sim`、`wb_world` | `bevy_*`、`wb_app` |
| `wb_headless` | CLI：生成/长跑/重放/基准/场景/故障注入 | `wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`、`wb_core` | `bevy_*` |
| `wb_render` | 2D 渲染：分块瓦片网格、精灵合批、光照、LOD；只读快照视图类型 | `wb_core`（视图类型；或独立 `wb_view_types`）、`bevy_*` | `wb_save`、`wb_sim` 的写接口 |
| `wb_app` | Bevy 应用、输入、UI、`SimBridge`、命令发送、快照接收 | 以上全部 | — |

说明：`wb_render` 是否只依赖 `bevy_render`/`bevy_sprite` 子 crate 而不依赖完整 `bevy`，00-baseline-review 标为 `[待验证]`（Bevy 子 crate 依赖较紧；rim-rs 的做法是整个 `rimworld_app` 一个 Bevy 应用 + 读 `Sim` 只读状态）。**建议**：R1 先按「`wb_render` 可依赖 `bevy` 子 crate，失败则合并进 `wb_app`」写，不把拆分当硬约束。

### 1.3 tick 模型

**基础规则（保留并收紧）**：1× = 10 tick/s；倍速 = 每帧多跑 tick，不改 dt（CONFLICT_PRESCAN C02；rim-rs `Time::<Fixed>::from_hz(60)` + `ticks_per_step` 1/3/6/15，`app/main.rs:116,235-241`）；模拟线程独占 `World`；不丢步、欠账可见（13 §3）。

**8 阶段（对齐 12 §1，替换 02 §4 的 9 步）**：

| # | 阶段 | 并行 | 谁写 | 本阶段允许的延迟工作 |
|---|---|---|---|---|
| 1 | 命令 `Command` | 否（按 `seq` 串行） | 命令去重表、命令日志、延迟命令入队 | 玩家神力、读档校验、脚本指令 |
| 2 | 环境 `Environment` | 按空间块（`rayon`，各写各的脏格） | 地图脏格、火/水/气候场 | 预算状态机切片（火蔓延、流场构建、区域重算） |
| 3 | 感知 `Perception` | 是（按分区，只读→分区缓冲） | 各分区 `Cue/Observation` 缓冲 | 线索生成、消息投递 |
| 4 | 规划 `Planning` | 是（按分区） | 各分区 `Intent` 缓冲 | 效用评估、路径请求消费（预算内） |
| 5 | 裁决 `Adjudicate` | 否（串行，`OrderKey` 序） | 裁决队列 | 可行性检查、冲突消解 |
| 6 | 移动/保管 `Move` | 否（串行） | 位置、容器、回执、战斗结果 | 移动提交、`custody::transfer`、死亡事务 |
| 7 | 周期 `Cycle` | 否（内部可按分区/聚落并行） | 派生量、议案、忠诚、结算事实 | 分频系统（家庭 8、聚落 16、政权 40…）、rtsim 层 |
| 8 | 事件 `Event` | 否 | 事实归档、差量、脏块发布 | 事件归档、快照差量编码 |

> 与 02 §4 的 9 步差异：02 把「apply_commands」「environment」分列、把「publish」单列。建议 02 改写为 8 阶段 + 「发布」作为阶段 8 末尾的 I/O 子步（不算模拟阶段），避免 02 与 12 两套编号。

**分频注册表（Frequency Registry，新增；解决 C-11 散落）**：周期与相位是 `(SystemId, tick)` 的纯函数，写进 `wb_data` 并在 `wb_core::sys` 有常量：

```rust
// wb_core/src/sys.rs
pub struct SystemId(pub u16);
pub struct FreqSpec {
    pub sys: SystemId,
    pub period: u32,        // tick
    pub stagger: Stagger,   // None | IdMod | Hash(seed)
    pub phase_in_step: u8,  // 落在 8 阶段中的哪一段
}
pub enum Stagger { None, IdMod, Hash }
#[inline]
pub fn due(spec: &FreqSpec, tick: Tick, id: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 { return true; }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => id % p,
        Stagger::Hash => splitmix64(seed ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15)) % p,
    };
    tick.0 % p == off
}
```

建议的初始注册表（R1 可调，但必须集中在 `wb_data/frequencies.ron` 一处）：

| 系统 | 周期 | 错峰 | 阶段 | 依据 |
|---|---:|---|---|---|
| 移动、火、水、战斗结算 | 1 | — | 2/6 | 13 §5 |
| 感知（按物种 `think_rate`） | 2–4 | `Hash` | 3 | 13 §5；rim-rs 哈希错峰 `sim.rs:1356-1460` |
| 生态（进食/繁殖/生长） | 4 | `IdMod`（chunk_index） | 7 | 13 §5 |
| 家庭（需求结算/婚配/生育/照护） | 8 | `IdMod`（household_id） | 7 | 13 §5 |
| 聚落（库存/工单/派工/贸易） | 16 | `IdMod`（settlement_id） | 7 | 13 §5 |
| 政权（外交/战争评估/科技/忠诚） | 40 | `IdMod`（realm_id） | 7 | 13 §5；Project Alice 交错月更 `system_state.cpp:5274-5413` |
| rtsim 层（离屏聚落/商队/流言） | 10 | `Hash`（(seed+tick)%10） | 7 | 16-veloren `npc_ai/mod.rs:97,111-190` |
| 环境积分点（非活跃块） | 8 | `IdMod`（chunk 坐标错相） | 2 | 13 §4.2 |
| 统计面板/编年史汇总 | 25 帧 | — | 仅视图 | 13 §5 |

**哈希错峰 vs 取模**：`IdMod` 对连续 ID 分布均匀（人口/家庭/聚落都是顺序发放的 ID）；`Hash` 用于需要与 ID 无关、跨读档稳定且可防「同奇偶同拍」的场景（前作多名同奇偶乡民同拍；05 §7.3）。二者都写进 `FreqSpec`，禁止在代码里散落 `if tick % 8 == 0`。

**时间轮（延迟工作）**：延迟工作（工单超时、冷却、消息过期、重试、生长事件、自动存档）统一进「按到期 tick 分桶的时间轮」：桶数取 2 的幂（建议 1024 tick，覆盖 ≥100 秒 1×），超出窗口的进 `BTreeMap<u64, Vec<TimedCmd>>`；每 tick 在阶段 1 取出到期项。依据：Widelands `CmdQueue` 65536 桶 `vector<priority_queue>`、`duetime % 65536`（`cmd_queue.h:28-46`、`cmd_queue.cc:73-129`，其注释记录早期全局 `priority_queue` 在大对局成瓶颈）；KeeperRL `TimeQueue` 以 `ExtendedTime` 分桶、玩家桶优先（`time_queue.h:35-76`）；Citybound `Time.sleepers` 有序表二分插入（`cb_time/src/actors/mod.rs:58-67`）。**自动存档必须排进固定游戏时间的时间轮**，禁止按墙钟/帧率触发（Widelands 自认反例 `src/logic/game.cc:878-881`）。

```rust
// wb_sim/src/timewheel.rs
pub struct TimeWheel {
    buckets: Vec<Vec<TimedCmd>>,   // len = 1024（2 的幂）
    overflow: BTreeMap<u64, Vec<TimedCmd>>, // 到期 tick > 当前 + 1023
    pub next_id: u64,
}
pub struct TimedCmd { pub due: Tick, pub seq: u64, pub kind: TimedKind }
pub enum TimedKind {
    JobTimeout { job: JobId }, CooldownEnd { entity: u64, what: CooldownKind },
    MessageExpire { msg: u64 }, RetryPath { entity: u64, req: u64 },
    GrowthEvent { chunk: u32, kind: u8 }, AutoSave, Scenario { id: u32 },
}
impl TimeWheel {
    pub fn schedule(&mut self, due: Tick, kind: TimedKind) { /* 入桶或 overflow，seq 单调 */ }
    /// 每 tick 阶段 1 调用；桶内按 (due, seq) 排序后弹出，保证确定顺序
    pub fn pop_due(&mut self, now: Tick, out: &mut Vec<TimedCmd>) { /* ... */ }
}
```

**预算与跨帧可续状态机（C-06 裁决）**：所有「重且不可拆」的工作（大区域流场、全图区域重算、长距离批量路径、生态批量评估）只能是**同一模拟线程内的跨 tick 分帧状态机**，不允许另开线程写世界（00-baseline-review C-06 建议）。范式抄 SS14：每帧毫秒预算 + 每 N 个工作单元检查一次时钟 + 保存游标下帧续跑（大气 15 TPS、3 ms/帧预算、每 30 瓦片查时钟，`AtmosphereSystem.Processing.cs:620,682,700`、`CCVars.Atmos.cs:123,129`）；Mindustry 流场 12 ms 后台预算（`Pathfinder.java:82,284-355`）；zhulu 每帧 4 ms 双停止（`ZhuluYearDriverPatch.cs:19-149`）；Veloren `SlowJobPool`（`common/src/slowjob.rs:48`）。若用 `rayon`，只允许在阶段 2/3/4 内部「只读输入 → 分区私有缓冲 → 固定分区序合并」（02 §4；12 §2）。

```rust
// wb_sim/src/budget.rs
pub struct Budgeted { pub cursor: u32, pub state: u8, pub started_tick: Tick }
pub struct BudgetCfg { pub slice_us: u32, pub max_slices: u16 } // 默认 1000us / 8 片
pub trait Resumable { fn step_slice(&mut self, w: &mut World, b: &mut Budgeted, cfg: &BudgetCfg) -> SliceResult; }
pub enum SliceResult { Pending, Done, Cancelled }
```

**命令缓冲与延迟结构修改**：玩家/脚本/神力输入走 `Command { seq: u64, epoch: u32, kind: CommandKind }`，阶段 1 按 `seq` 去重、按 `epoch` 作废（12 §…；Mindustry 同步随机种子≠确定性，`NetClient.java:630-633`）。**迭代中禁止增删实体**：阶段 3/4/6 需要派生/销毁实体时写入 `DeferredOps { spawns: Vec<...>, kills: Vec<...> }`，在阶段 6 末或阶段 8 统一应用（Thrive 更新期禁 `Create`、用 CommandBuffer/删除队列，`WorldSimulation.cs:374-388,447-486,822-893`；CONFLICT_PRESCAN C13）。

**暂停 / 倍速 / 离屏（rtsim）**：

- 暂停：不推进 tick，视图继续读最近快照；暂停时的 UI 查询必须只读（不得触发模拟 RNG）。
- 倍速：每帧按 `clock.due()` 跑整数步，帧预算默认 8 ms，欠账显示「落后 N 步」（13 §3）。
- 离屏/远处：三档并存——**精算块**（活跃热点，每 tick/每 2 tick）、**积分块**（闭合形式积分，每 8 tick 错相推进，`SimMode::Integrated { last_tick }`，13 §4.2）、**rtsim 表**（远离个体、聚落级/商队/流言，事件/季节驱动，Veloren `rtsim`：`Data` 表 + `bind::<Rule,Event>` + Loaded/Simulated 双模式，`rtsim/src/lib.rs:56-65,162-209,314-336`；CDDA overmap 代理 `horde_entity.h:18-45`、`overmap.cpp:1559-1658`）。三档用稳定 ID 连接；提升/降级只做「物化/反物化」，身份不变（Veloren `ActorId` 跨模式保持 `rtsim/src/data/actor.rs:43`）。

**单 tick 更新顺序（汇总）**：

```text
tick t:
  1 Command   : 去重(seq)/作废(epoch) → 应用玩家命令 → 时间轮 pop_due → 延迟结构修改队列清空前检查
  2 Environment: 活跃块精算(火/水/气候) → 积分块到点积分(每8 tick 错相) → 预算状态机切片 → 脏格发布
  3 Perception : 按分区并行(只读世界+空间桶 → 分区 Cue/Observation 缓冲)
  4 Planning   : 按分区并行(效用打分 → Intent 缓冲；路径请求在预算内消费)
  5 Adjudicate : 按 (priority, kind_rank, target_id, actor_id) 全序串行裁决；可行性/冲突/抢占
  6 Move       : 按裁决序提交移动(占用校验) → custody::transfer → 战斗/死亡事务 → 应用 DeferredOps
  7 Cycle      : 分频系统(生态4/家庭8/聚落16/政权40/rtsim10)；只读本步已提交事实
  8 Event      : 归档 Event/Fact → 更新账本 → 生成 Delta → (I/O) 发布快照/差量
```

### 1.4 确定性策略与 CONFLICT-02 裁决

**问题**：02 §5/03 §3.1/06 §3.2 声称「裁决用整数/定点」，但 04 火蔓延用 `powf(1.5)`、05 转向用 `cos/sin/normalized`，`Roster`/`Fauna` 的坐标、需求、健康是 `f32` 且进入裁决与 `world_hash`（00-baseline-review C-02）。

**裁决建议（二选一，建议 A 基线 + B 渐进）**：

| 方案 | 内容 | 代价 | 适用 |
|---|---|---|---|
| **A（基线，立即写入 02 §5/12 D1）** | 正式限定：**「逐字节一致」= 同一构建 × 同一平台 × 同一线程数 × 同一 `data_hash` × 同一命令序列**；跨平台/跨编译器只承诺「逻辑一致」（同 tick 同裁决序列，数值允许末位差）；`world_hash` 用规范化整数序列化后哈希，不含裸 `f32` 位模式（`f32` 先量化到千分位/定点再入哈希） | 跨平台存档/回放不保证逐字节；CI 只在一台参考机上做哈希基线 | M0–M12；与 12 现有 `replay --compare-threads 1,8` 一致（同机） |
| **B（M13 选项，渐进）** | 裁决链路全整数/定点：坐标 = 格 + 子格定点（如 `sub_x: u8` 1/256 格）；需求/分数 = 千分比或 Q12（`i32`，4096=1.0）；`powf/exp` → 预计算表（1024 项）＋线性插值；`sin/cos` → Q12 查表；`sqrt` → `isqrt`；`f32` 白名单仅限视图插值/相机/动画相位 | 首版开发慢、换算 bug 多；表需版本化进 `data_hash` | 若出现跨平台联机/跨平台回放需求，或 M13 压测发现 f32→定点无性能损失时 |

**浮点白名单（写进 00 总纲「唯一浮点白名单」）**：`wb_sim`/`wb_path`/`wb_world` 的**裁决与哈希路径**禁止 `f32/f64` 的 `powf/exp/ln/sin/cos/atan2/normalized` 与比较；允许：① `wb_app`/`wb_render` 的插值、相机、动画；② `wb_sim` 输出快照中给视图的 `pos_f32` 派生量（由整数状态计算，不入 `world_hash`）。**外部证据（ext-research-sim-foundations §6.4）**：Rust `std` 文档对 `sin/cos/tan/exp/ln/powf/atan2/hypot` 等逐项标注「Unspecified precision — varies by platform, Rust version, and can even differ within the same execution」，NaN 位模式也不保证可移植；因此生成期的噪声/气候/生态公式同样不得依赖 std 超越函数——用查表（Q12/Q16.16 按量纲选，1024 项 `i16` + 线性插值）或钉版本 `libm 0.2.16`，发布构建不用 `-C target-cpu=native`，`world_hash` 只对整数/定点列与事实列哈希（不对裸 `f32` 位模式哈希）。CI 用 `clippy::disallowed_methods` 或 `rg` 白名单扫描（12 已用 `#![deny(clippy::disallowed_methods)]` 禁 `HashMap::iter`），并加一条「查表 vs `libm` 容差对拍」测试。

**RNG**：沿用 12 的无状态流 `stream(seed, SystemId, entity, tick, salt)`（SplitMix64 派生）；**补三件事**：

1. **`SystemId` 总表**（解决 C-08）：除 12 已有 11 个（PERCEPTION/PLANNING/ADJUDICATE/MOVE/ECONOMY/REALM/BATTLE/TERRITORY/FIRE/CLIMATE/ECOLOGY），登记 04/05/06/08 引用的 `STEER`、`IGNITE`、`WIND`、`CULTURE`、`REALM_JOIN`、`SPAWN`、`WEATHER`、`COMBAT`、`PATH_TIE`、`RTSIM`、`LIFE_EVENT`、`RUMOR`、`CONTENT_GEN`，并约定「新增必须追加、不得复用编号」；在 00 总纲维护「`SystemId` 总表」。
2. **计数器与 salt 注册**：同一 `(system, entity, tick)` 多次调用用单调计数器作 salt，计数器入档（12 §2 第 3 条已提出，但 `stream()` 签名不含计数器，C-09）；建议 `stream_ctr(seed, sys, entity, tick, salt, ctr)`，或 `RngCursor { ctr: u32 }` 存入实体/系统临时表。
3. **RNG 消耗与分支无关**：先判条件再取随机；遍历一律稳定 ID 升序；「失败也进冷却」（WorldBox 调研；13 §5）。

**排序与容器**：禁止 `HashMap` 迭代顺序进入结果（12 已禁）；并行阶段输出按分区索引升序收集再按 `OrderKey { tick, phase, priority, id }` 全排序；`BTreeMap`/`BTreeSet` 或排序 `Vec` 允许；`FxHashMap` 仅用于「按 key 查、不迭代」的索引（原型 `spatial.rs` 用 `FxHashMap` 做空间哈希，若其结果不进入裁决顺序则合规；进入顺序的查询必须改为排序输出）。

**哈希**：`world_hash` 按 12 的规范清单；每阶段/每日 checksum 用 Project Alice 做法（`get_save_checksum/get_mp_state_checksum/get_state_checksum`，`system_state.cpp:5592-5627`；`tests/determinism_tests.cpp:95-119` 双实例逐 tick 对照）；Widelands `SyncWrapper` 32 段摘要（`gamehost.cc:2105-2180`、`game.h:67-107`）可作「长周期分段落哈希」参考。

**跨平台声明**：写入 02 §5 与 12 D1：A 口径下「同种子同命令=逐字节相同」仅对同构建同平台同线程数成立；跨平台只保证事件序列/裁决序列一致；若 M13 采纳 B，则升级为「跨平台逐字节一致」并更新 CI。

### 1.5 线程模型裁决（修订 02 §4）

| 规则 | 内容 | 依据/反例 |
|---|---|---|
| 唯一写入者 | 模拟线程独占 `World`；阶段 5/6/7/8 串行 | 02 §4；rim-rs 单线程 Sim |
| 并行仅限 2/3/4 | `rayon` 只在阶段 2（按块各写脏格）、3/4（按分区只读→分区缓冲）内部；合并顺序固定 | 02 §4；17-project-alice `system_state.cpp:4957-5118`；02-gaia-maker `heat_transfer.rs:53-102` |
| 「后台切片」= 同线程跨 tick 状态机 | 不允许后台线程写世界；大计算切 `Budgeted::step_slice` 在阶段 2/4/7 内按毫秒预算推进 | 00-baseline-review C-06；SS14 大气/寻路/HTN 时间片 |
| 发布式只读副本 | 流场/区域图/路线等完成后发布为不可变 `Arc<T>`，读者拿 `Arc` 快照；禁止「寻路线程写、主线程读同一 Map」 | 12-mindustry `ControlPathfinder.java:126-130,1205-1210`（反例）；`Pathfinder.java:610-640` `completeWeights`（正例） |
| 视图线程只读 | 主线程只做快照同步、输入、UI；快照三缓冲/差量；同步预算 ≤1.5 ms | 13 §7；01-ashfolk Worker 单向契约 `simulation-worker-api.ts:20-25` |
| 不得因镜头改模拟 | 禁止 rim-rs 式 `camera → update_rate`；渲染 LOD 与模拟 LOD 分开命名 | 06-rim-rs `camera.rs:30-42,72-89`（反例）；铁律 1 |

### 1.6 对 02 章的 SA 修改建议

- **SA-01（02 §1.2）**：Bevy 版本按锁定时的最新稳定版写（ext-research-sim-foundations §1.3 核到 2026-12-17 最新稳定为 **0.20.1（2026-10-28）**；rim-rs 已用 0.19，`crates/rimworld_app/src/main.rs:106-153`；00-baseline-review C-24 的 0.18 已过时）；并在 `rust-toolchain.toml` 钉工具链；增补「被否方案最强论据（Bevy ECS 做模拟/自研 wgpu）＋重访触发条件」。
- **SA-02（02 §2）**：用 §1.2 的「职责/允许依赖/禁止依赖」表替换箭头图；删去 `wb_render → wb_save`；明确 `wb_sim` 不依赖 `wb_save`；`wb_render` 子 crate 拆分标 `[待验证]`。
- **SA-03（02 §3.1）**：增补 §1.1 的 ECS 候选对照与三层混合裁决；写清「实体层=分域列式表 + 稀有组件旁表 + 世代句柄」；写入重访触发条件。
- **SA-04（02 §3.2 + 新增附录「类型登记簿」）**：类型登记簿（结构名/owner 文档/字段/类型/位宽/引入版本/是否入档）作为唯一真源（C-07）；`SystemId` 总表（C-08）；`Handle{idx,gen}` 内部句柄与 `u64` 永久 ID 双轨（§2.1）。
- **SA-05（02 §3.3/§3.5.1）**：`Roster`/`Fauna` 的坐标、需求、健康改整数/定点（Q12 或千分比），与 06/05 统一尺度（C-02/C-10）；把 05 的 `MythState`、`altitude`、`wound`、`nest`、`goal`、`heading` 登记进 `Fauna`/旁表。
- **SA-06（02 §4）**：9 步改 8 阶段（对齐 12）+ 发布为 I/O 子步；补分频注册表、时间轮、预算状态机、延迟结构修改、rtsim 离屏层（§1.3）。
- **SA-07（02 §5）**：写入 §1.4 的 A/B 裁决、浮点白名单、`SystemId` 总表、salt 计数器、跨平台声明；把「同种子跑 2000 tick 两次（1 线程 vs 8 线程）哈希相同」保留并加「同数据哈希」条件。
- **SA-08（02 §7）**：RON 内容增「继承/抽象/标签/变体 + 延迟解析 + 未读字段审计 + `schema_version` + `data_hash`」；关系表改为 tag 规则展开（见 §3.6）；数据热重载只影响新世界或显式应用（保留）。
- **SA-09（02 §9）**：ADR 索引增补：三层混合存储、rtsim 离屏层、分频注册表、预算状态机、确定性 A/B 口径、内容继承/标签、路径请求调度。

---

## 2. 实体表示与生命周期（对应 02 §3、05、09、13）

### 2.1 句柄：永久 ID、槽位、世代

**双轨**：对外（事件、档案、存档引用、跨档/跨模式）永远用**单调发放的 `u64` 永久 ID**（0 保留；`PersonId`/`AgentId`/`ItemId`/`JobId`/`BuildId`…）；对内热循环用 **`Handle { idx: u32, gen: u32 }`（8 字节）** 或直接用 `u32` 槽位 + 校验世代。删除采用末槽填洞 + `generation + 1`，旧句柄失效；永久 ID 永不复用（`PersonId` 可用 `u64`，或 `(index: u32, serial: u32)` 打包——后者查槽 O(1)，`[设计]`）。

```rust
// wb_core/src/handle.rs
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct Handle { pub idx: u32, pub gen: u32 }   // 8 B；槽位 + 世代
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct PermId(pub u64);                        // 永久 ID，0 保留

// wb_sim/src/table.rs：分域列式表的公共骨架
pub struct Table<T> {
    slots: Vec<Slot<T>>,      // Slot { gen: u32, alive: bool, data: T } 或拆成列
    free: Vec<u32>,           // 空闲槽栈（LIFO，确定）
    perm: Vec<u64>,           // 槽 → 永久 ID
    id_to_slot: FxHashMap<u64, u32>, // 只按 key 查，不迭代（不进入裁决顺序）
}
impl<T> Table<T> {
    pub fn get(&self, h: Handle) -> Option<&T> { let s = self.slots.get(h.idx as usize)?; (s.gen == h.gen && s.alive).then_some(&s.data) }
    pub fn remove(&mut self, h: Handle) -> Option<T> { /* 末槽填洞？不：分域列式表按下标对齐列，删除用 alive 位 + 延迟压实 */ }
}
```

**实现取舍（`[设计]`）**：02 §3.2 的 `Table<T>` 用「末槽填洞」会让槽位变动，破坏「按槽位并行的 SoA 列」与「同 tick 内句柄稳定」。建议：**热表（Roster/Fauna）不搬移槽位**，删除只清 `alive` 位并进 `free` 栈；当 `alive` 比例低于 50% 时在阶段 8 做一次**压实（compaction）**并重建 `id_to_slot` 与所有引用（或干脆用「分代槽 + 周期压实」）。若坚持末槽填洞，则必须像 02 §3.3 所说「同一函数内同步 `id_to_slot`、空间桶链、调度队列、脏标志」，且所有外部引用必须是永久 ID 而非句柄。两种都可行；推荐前者（压实放阶段 8，避免迭代中改槽位）。

### 2.2 组件存储：热列 + 稀有旁表

```rust
// wb_sim/src/roster.rs（热列，SoA；字段最终以类型登记簿为准）
pub struct Roster {
    pub alive:   BitSet,          // 每槽 1 bit
    pub active:  BitSet,          // 本 tick 需处理（LOD/唤醒）
    pub perm:    Vec<u64>,        // 永久 PersonId
    pub gen:     Vec<u32>,
    pub pos:     Vec<Pos>,        // Pos { x: u16, y: u16, layer: u8 } 或格 + 子格定点
    pub need:    Vec<[i16; 5]>,   // 千分比 0..=1000：饥饿/体力/健康/安全/社交
    pub action:  Vec<Action>,     // #[repr(u8)] 或 (tag u8, data u16)
    pub intent:  Vec<Intent>,     // 见 §3
    pub job:     Vec<Option<JobId>>, // 8 B
    pub flags:   Vec<u16>,        // 位域：nocturnal/armed/underground/...
}
// 稀有组件旁表（按槽位稀疏挂载；Slot → T，迭代时按槽位升序）
pub struct SideTable<T> { dense: Vec<T>, slot_to_dense: Vec<u32>, dense_to_slot: Vec<u32>, present: BitSet }
pub struct Rare { pub myth: SideTable<MythState>, pub belief: SideTable<BeliefStore>, pub wound: SideTable<Wound>, pub inv: SideTable<Inventory> }
```

- **热/温/冷**：热 = 每 tick 读写的列（位置、需求、动作、意图、手持）；温 = `BeliefStore`/`wound`/`pregnancy`（有上限、可淘汰）；冷 = `LifeArchive`/个人史（分页 `Vec<Box<[Page]>>`，存档整页写）（13 §6.5）。
- **位压缩**：层/性别/状态位进 `flags: u16`；需求 `i16` 千分比；`Action` 用 `#[repr(u8)]` 的 tag 或 `(u8, u16)` 拆开；坐标 `u16`（2048² 内）+ 子格 `u8`。实测可参考 20-powder-toy 定长 56 B `Particle` AoS + 空闲链表（`Particle.h:5-22`、`Simulation.h:38-84`）与 08-dwarfcorp 16³ 体素 5 字节位打包（`VoxelData.cs:12-41`）。
- **对象池**：`free: Vec<u32>` 复用槽位；`SmallVec<[T; N]>`（手持 4、意图缓冲 8、每桶线索 6）；`Scratch` 放所有临时缓冲（13 §6.3）。

### 2.3 活跃集与脏传播

- **活跃集**：`BitSet`（每槽 1 bit）+ 紧凑 `Vec<u32>`；`retain` 原地压缩（01-ashfolk `cell-set.ts:1-87`）。每个分频系统遍历「活跃 ∩ due(tick)」而非全表。
- **网格活跃集**：`CellSet`（格索引 → 紧凑列表，`retain` 压缩），用于火/热/水/事件格（01-ashfolk `fire.ts:97-103`）。
- **脏传播**：`Chunk.dirty: [u64; 16]`（1024 位/格）已有；任何 `WorldMap::edit` 必须 bump `Chunk.revision`（完整 `u64`）并入 `EditLog`（03）；派生缓存（分区连通分量、流场、路线缓存、光照、渲染 mesh）都以 `revision` 为键；`Cue`/`Observation` 当 tick 末清空；`Belief` 有 TTL；`Event` 永久（05 §1.3）。**规则**：只允许 `set_*` 唯一写入口置脏，禁止旁路写字段（CONFLICT_PRESCAN C17；SS14 `Dirty(uid, comp)`，`EntityManager.cs:441`）。

### 2.4 空间分区（与 09 章一致）

- 主索引：**8×8 格空间桶 CSR（按层）** + 覆盖层 `delta/gone`（09 §2）；重建阈值：覆盖层 > 活跃实体 1/4 时下次提交重建；10k 实体重建 ≤0.3 ms（09 §10，待实测）。
- 辅助：**每块存在位图**（chunk 32×32 内哪些格有实体；6 层 × 1024 位 = 96 B/chunk → 1024² 共 1024 chunk × 96 B = 96 KiB）用于「整块跳过」；**每格占用**（同层同格唯一占用表，移动裁决用，`[设计]` 可直接存 `u32` 槽位或 `u16` 计数）。ALIEN 的分层空间索引（整数格链表 ≤10 + 8×8 位瓦片/32×32 粗块位图 + 8×8 密度槽，`ObjectGrid.cuh`、`OccupancyGrid.cuh`、`DensityGrid.cuh`）是「点查/范围扫/粗筛」三分的范本。
- 不选四叉树（指针多、重建贵；网格均匀地图用固定桶即可）；空间哈希（`FxHashMap`）仅适合稀疏/无限地图或原型对照（`prototype/sim-core/src/spatial.rs` 正在测 10 万点 16 格均匀网格哈希）；CSR 更省且迭代序确定（桶内按 ID 升序）。
- **二级索引（可选，ext-research-sim-foundations §5.1/§5.2 结论 SF-14）**：`rstar 0.14` 只作「非均匀尺寸对象」（建筑占地、船、巨兽、疆域矩形、兴趣区）的二级索引，暂不引入；触发条件：>5,000 个非均匀对象或范围查询 P95 超标；`rstar::locate_within_distance` 迭代序不保证 ID 序，进入裁决前必须排序；`kiddo` 仅离线分析；`spatial/bvh/quadtree` 不采用。

### 2.5 LOD 四档：切换条件与预算（裁决 C-19 与「镜头 LOD」）

| 档 | 名称 | 谁处于此档（只看模拟状态） | 更新频率 | 行为保真 | 身份 |
|---|---|---|---|---|---|
| L0 | 完整个体 | 活跃块（13 §4.1：有具名个体/船/战斗、火/洪水/熔岩、未完成工单、最近 8 tick 被编辑、巨兽）内的个体；或有玩家命令/事件唤醒的个体 | 每 1–2 tick 感知/规划；移动每 tick | 完整效用+小 FSM+路径+Belief+动画 | 永久 ID |
| L1 | 简化代理 | 非活跃块但有具名 ID 的个体（居民、动物） | 每 4–10 tick（哈希错峰）；期间用缓存意图/直线移动 | 简化效用（少量需求项、无逐候选 A*；直线/局部避障） | 永久 ID |
| L2 | 统计群体 | 野生动物群/鱼群/兽群等「群体代理」（GroupAgent）：计数 + 质心 + 组成 + 成员 ID 列表（可展开） | 每 8–16 tick 或事件触发 | 群体层面扩散/迁移/被捕食；接触/受损时物化成员 | 成员永久 ID 保留（铁律 2） |
| L3 | rtsim 表 | 远处聚落级人口、商队、流言、资源丰度；压力档的「抽象乡民」（显式标注） | 每 10 tick 错峰/季节事件 | 事件规则 + 闭合积分；`bind::<Rule,Event>` | 聚落 ID/成员可展开 |

**切换规则（带迟滞）**：`hot(chunk)` 由模拟状态计算，进入 L0 需连续 2 次检查为热，退出需连续 4 次为冷（防抖）；L2↔L1 按「群体是否进入活跃块或被攻击/被猎」；L3→L1/L0 在「聚落被激活/商队抵达/玩家命令/灾害」时触发，先 `catch_up(last_tick, now)` 补结离散事件（13 §4.3）。**身份跨档**：`ActorId`/`PersonId` 不变（Veloren `ActorId` 跨 Loaded/Simulated，`rtsim/src/data/actor.rs:43`）；降档只把「完整状态」压成代理/统计，升档从代理/统计重建（或从档案取回）。

**C-19 裁决建议**：铁律 2 禁止「一个图标代表两千人」的假数量；「抽象乡民」只在**压力模式**存在且 HUD 显式标注「抽象」（01 P2 已如此写）。建议把 13 的「抽象乡民」统一改称「**统计群体（GroupAgent）/ 抽象人口（仅压力模式）**」，并规定：① 统计群体必须持有成员永久 ID 列表或可确定性展开（`expand(seed, group_id, tick) -> Vec<PersonId>`）；② 默认档（1024²/2000 具名）不启用抽象人口，改为「具名个体 + 野生动物统计群体」；③ 压力档的抽象人口不进 `LifeArchive`，只进聚落账本。

**预算**：L0 实体数 ≤ `MAX_L0`（建议默认档 3,000–5,000，按活跃块推导）；每 tick 感知/规划的总评估次数上限（如 20k 次评估/tick，超限则把剩余实体顺延到下一 tick 并记 `deferred` 计数，不静默丢）；L2/L3 更新成本按 `count / period` 摊平。

### 2.6 增删改生命周期（唯一入口）

```rust
// 删除：阶段 6 末/阶段 8 统一应用（不在迭代中改表）
pub fn kill_entity(w: &mut World, id: PermId, cause: DeathCause, ev: EventId) {
    let Some(slot) = w.lookup(id) else { debug_assert!(false, "kill unknown {id:?}"); return; };
    // 1) 死亡事务：一具尸体一次（C-15）；持有物走 custody::transfer 到地面/继承人/Consumed
    w.settle_custody_on_death(slot, cause);
    // 2) 预留释放：Job 预留、Destination、Enroute
    w.reservations.release_all(slot);
    // 3) 从空间桶覆盖层移除；活跃集清位；调度队列/时间轮中到期项标记失效
    w.spatial.remove(id);
    // 4) 记事实（Event）、更新账本（Ledger），写个人史（冷档案）
    w.events.push(Event::Death { id, cause, tick: w.tick, cause_event: ev });
    // 5) 清 alive 位、入 free 栈、generation+1（或延迟到压实）
    w.table.free_slot(slot);
}
```

规则：① 死亡只有一个入口 `kill_entity`（人或动物共用，C-15）；② 出生/投放走 `DeferredOps::spawn`，在阶段 6 末分配槽位并广播 `Spawn` 事实；③ 槽位复用时 `gen + 1`，旧句柄 `get()` 返回 `None`（14 §8「死亡换槽」故障注入已验证此点）；④ 读档/回放必须能重建 `id_to_slot` 与所有索引（稳定 ID，不用槽位/数组下标，CONFLICT_PRESCAN C16）。

---

## 3. AI 架构对比与推荐（对应 05 章）

### 3.1 选型矩阵（回答 GAP-08）

| 范式 | 代表项目与锚点 | 强项 | 弱项/代价 | 本项目结论 |
|---|---|---|---|---|
| 有限状态机（FSM） | 20-powder-toy 火柴人 4 相步态（`STKM.cpp:527-1262`）；09-goblin-camp `NPC::Think()` 约 1,000 行状态机（`NPC.cpp:655-1654`）；13-widelands `Bob::Task`＋signal（`bob.h:77-211`） | `enum + match` 零成本；可序列化；可读 | 组合爆炸；连续权衡表达差；巨型状态机难维护（GoblinCamp 反面） | **执行层**：每个 `IntentKind` 一个小 FSM/步骤驱动器（05 §3.5 已有） |
| 行为树（BT） | 08-dwarfcorp 协程 `Act`（`Act.cs:20-70`、`CreatureAI.cs:673-693`）；18-cataclysm-dda 行为树＋utility＋oracle 混合 | 可视化、复用子树 | 每 tick 重评成本；确定性顺序需额外约束；无编辑器时收益减半 | **不用**（可把「组合子/步骤序列」当作轻量 BT） |
| 效用 AI（Utility） | 07-keeperrl 行为栈权重降序支配剪枝（`monster_ai.cpp:1224-1262`）；01-ashfolk `WORK_OPTIONS` 13 项权重（`work-planner.ts:38`）；05 现有评分公式 | 连续权衡、可解释（分数可展示）、数据驱动 | 调参多；需迟滞/冷却/`commit_bias` 防振荡 | **决策层：选「做什么」**（05 §3.1 保留，改定点） |
| GOAP | 42 份摘要无实现案例；01/27 ESSENCE 仅提「无需 GOAP」 | 目标组合、自动规划 | 需要世界状态谓词与搜索；调参难 | **不用**（GAP-08 结论；CONFLICT_PRESCAN G07） |
| HTN | 14-space-station-14 异步规划器（4 ms 队列/128 NPC 配额、显式栈＋回滚＋黑板，`HTNPlanJob.cs:39`、`HTNSystem.cs:26,178,342`） | 多步任务、可中断、层次分解 | 需要任务库；配额与挂起机制；大多数生物目标单步 | **可选**：仅少量英雄/将领/工程队（P2），不在 M3–M9 |
| ThinkTree | 06-rim-rs 解释器（`think.rs:222-575`）、`PrioritySorter`（`288-314,645-662`）、`WorkGiver` 公式（`work.rs:129-173`）、`ReservationManager`（`reservation.rs:84-320`） | 数据化优先级树＋Mod 挂点；未知节点安全降级 | 依赖 RimWorld 语义；每决策从根重求值；`think_for` 每次重建候选 Vec（`sim.rs:3475-3723`） | **只抄三点**：权重排序、WorkGiver 优先级公式、声明式预留；不引入树解释器 |
| LifeEvent（概率考虑式） | 27-neighborly `LifeEventSystem` 每月枚举事件、带否决算术平均、≥0.5 加权抽 1（`systems.py:782-835`、`life_event.py:223-348`）；`EventConsiderations` 外部追加考虑项 | 「事件即行为」＋历史优先；可扩展考虑项 | 无冷却/互斥会高频重复（其离婚/分手实锤）；无候选索引 O(角色×事件) | **宏观/离屏层**（L2/L3）：补冷却、互斥、候选索引、每角色每周期至多一事 |
| Action 组合子 | 16-veloren `then/choose/repeat/stop_if/interrupt_with/seq/until`（`rtsim/src/ai/mod.rs:150,177-408,764`）、`humanoid()/villager()` 复用（`npc_ai/mod.rs:746,1500`） | 片段复用、可抢占（`PRIORITY_URGENT=100/IMPORTANT=50/CASUAL=0`）、离屏轻量 | 组合子树仍需执行器与超时兜底（对话 600/60/30 秒） | **执行片段**：用于 L1 简化代理与群体行为；L0 用 Intent+FSM |
| 权重表＋可序列化 Job | 01-ashfolk `Job::update(tick)` 小对象＋打断分类（`job.ts`、`decisions.ts`） | 易存档、调试、加内容 | 无连续权衡 | 与效用评分结合（效用给分，Job 承载执行状态） |

### 3.2 推荐分层架构

```text
L3 rtsim 表 / 聚落宏观     : LifeEvent（季节/月）+ 规则绑定（bind::<Rule,Event>）  → 产生「聚落事件/商队/流言/出生死亡摘要」
L2 统计群体（GroupAgent）  : 群体级效用（迁移/觅食/躲避）+ 组合子片段；接触时物化
L1 简化代理（非活跃块个体）: 低频率（4–10 tick）效用选 Intent → 直线/局部避障 → 到达后触发事件
L0 完整个体（活跃块）      : 阶段3 感知(Cue→Observation→Belief) → 阶段4 效用评分(Q12)选 Intent
                             → 阶段5 可行性/冲突/抢占 → 阶段6 小 FSM/步骤驱动器执行（接近→接触→进食/交付）
神话生物                    : 显式状态转换表（RON 数据化；05 §6）+ 同一提交/感知基础设施
少量英雄/将领（P2 可选）   : HTN（预算挂起）或「小队目标机 + 成员效用」
```

**关键原则**：① 所有个体共用「感知→决策→裁决→提交→归档」循环与同一张关系表（05 §0 前作教训）；② 状态机/意图/Job 都是**纯数据**、可序列化、可挂起（07-keeperrl 启示：比行为树/GOAP 省配置且可序列化）；③ 打断必须有优先级与冷却，不能「每 tick 重选」；④ 「失败也进冷却」（WorldBox 调研，13 §5）。

### 3.3 需求 / 情绪 / 技能 / 记忆 / 目标 / 意图模型（`[设计]`，与 05/06 对齐）

```rust
// 需求：千分比 0..=1000；衰减率/阈值来自物种或角色数据；饱和曲线查表
pub struct Needs { pub v: [u16; 6] } // hunger, energy, health, safety, social, warmth(可选)
pub enum SatCurve { Square, InverseSquare, Linear, Const } // 05 §3.1：hunger n²，energy 1-(1-n)²，safety n²
// 情绪/记忆：DF 式有限槽（短期 8 + 长期 8）+ 带 TTL 的 Thought
pub struct Memory { pub slots: SmallVec<[MemSlot; 8]>, pub long: SmallVec<[MemSlot; 8]> }
pub struct MemSlot { pub subject: u64, pub kind: u16, pub cell: Cell, pub tick: Tick, pub ttl: u16, pub conf: u8, pub root: EventId }
pub struct Mood { pub base: i16, pub thoughts: SmallVec<[Thought; 8]> } // mood = base + Σ Thought.value (DwarfCorp: 50+ΣThought)
// 技能：u16 等级 + xp；工作权重按技能均值取前 6（rim-rs WorkSettings）
pub struct Skills { pub lv: [u16; 12] }
// 目标/意图
pub struct Intent {
    pub kind: IntentKind,        // u8 枚举；数据里是符号名
    pub target: Target,          // None | Entity(u64) | Cell(Cell, Layer) | Site(u32)
    pub score: i32,              // Q12，4096=1.0（05 §3.1）
    pub reason: ReasonCode,      // 可解释：哪个需求/关系/事件触发
    pub priority_class: u8,      // 0 硬约束 … 4 饥饿抢占（05 §3.3）
    pub data_version: u32,       // 内容哈希版本；内容变更则重评
    pub since: Tick,
    pub deadline: Tick,          // 0=无；超时自动放弃并进冷却
}
```

- **信念**：`BeliefStore` 有上限（建议 ≤32 条，环形淘汰最旧/最低置信）；字段 `subject, last_cell, seen_tick, confidence, root_event, ttl`（05 §1.2）；禁止无界增长（06 的 `BeliefStore` 风险）。
- **信息来源**：目击 100、听到 70、一跳转告 60、每跳 ×0.6、下限 20（05 §2.3）；`root_event` 去重环 `seen_events: SmallVec<[EventId; 8]>`。
- **情绪影响**：只通过「效用权重修正 + 决策倾向」进入，不直接改状态（例如恐惧提高 `Flee` 权重、愤怒提高 `Attack` 权重）；所有修正查表，不进浮点。

### 3.4 工作分配与匹配（05/06/07 共用）

**证据**：rim-rs 优先级公式 `naturalPriority + (4 − priority) × 100000`、emergency 分流、`WorkSettings` 初始化（`work.rs:57-173`）、`ReservationManager`/`DestinationManager`/`EnrouteManager`（`reservation.rs:48-348`）；Widelands 优先级 `weighting(priority) × max(1, 等待时长) × max(1, 30000 − cost)`、货物边权拥堵惩罚、Request 18 s 黑名单（`request.cc:282-350`、`flag.cc:282-320`）；GoblinCamp Job 前置链＋显式预留（`Job.hpp:45-160`）、每优先级/每类最多 20 个作业的有界匈牙利匹配 `10000 − 距离`、工具不符 `−2000`（`JobManager.cpp:172-249,376-518`、`KuhnMunkres.cpp:19-147`）；Porcupine 三路分流 JobQueue 与「先 RemoveAt 再判断」丢任务反例（`JobQueue.cs:47-153`）；Porcupine 库存软预留 120 s TTL（`Inventory.cs:102-164`）。

**推荐**：

```rust
// wb_sim/src/jobs.rs
pub struct Job {
    pub id: JobId, pub kind: JobKind, pub site: Cell, pub layer: Layer,
    pub state: JobState,            // Queued | Claimed | Blocked(reason) | Working | Done | Failed
    pub priority_class: u8,         // 0..=4（与 Intent 抢占表一致）
    pub natural: i16,               // 工种基础优先级
    pub pre_reqs: SmallVec<[JobId; 2]>, // 搬运前置等（GoblinCamp 模式）
    pub reserved: SmallVec<[Reservation; 4]>,
    pub attempts: u8, pub created: Tick, pub waited_since: Tick,
    pub holder: Option<PermId>,
}
pub enum Reservation { Item { id: ItemId, n: u32 }, Cell { c: Cell, l: Layer }, Enroute { item: ItemKind, n: u32 }, Tool { id: ItemId } }
// 选择公式（整数；全部可解释）
// score = priority_class * 1_000_000 + natural * 1000 + min(wait_ticks, 600) * 10 - dist_cost - tool_penalty
// 平局: (score desc, job_id asc)；负分不选
```

规则：① **先匹配后移除**（修 Porcupine 反例）；② 预留带 TTL 与释放路径（Job 结束/失败/持有者死亡/超时）；③ **抢占只来自**：硬约束优先级更高（05 §3.3 的 0–4）、玩家强制、更高级任务；被抢占的 Job 回到队列并保留 `attempts`；④ 失败退避：5–8 tick 重试（09 §5 前作证据），同一目标 3 次失败进黑名单（18 s ≈ 180 tick，或按 tick 折算）；⑤ 匈牙利匹配只在聚落周期（16 tick）对「每优先级/每类 ≤20 个作业」做一次，且用确定性实现（按 `(job_id, worker_id)` 排序后求解，平局取小 ID）；⑥ 预留获取顺序按 `(slot, entity id)` 防死锁；⑦ 「无中央队列的声明式预留」可作为 L0 个体自取任务的补充，但索引必须从线性扫描换成分桶/空间查询（rim-rs `work.rs:211-233,562-569` 对每候选一次 A* 的反面）。

### 3.5 群体 / 小队 / 派系 AI

- **群聚（boids）**：保留 05 §5.1–5.2：分离永远开启（前作 `flock=0` 跳过分离导致龙群重叠的反例）；对齐/凝聚由 `flock` 开关；同坐标用 `hash(seed, tick, me, other)` 派生方向；context steering 8 方向槽选 `interest − danger`；最大转向按物种（地面 90°/tick、水 45°、空 30°、Sky 15°）。转向用 Q12 查表（§1.4 B）。
- **小队（squad）**：`Squad { id, faction, members: Vec<PermId>, orders: Vec<Order>, order_index: Vec<u8>, target_coords: Vec<Cell>, target_entities: Vec<PermId>, leader: PermId }`；成员按 `order_index` 轮转命令（GoblinCamp `Squad.hpp:31-101`、`Squad.cpp:70-75`）；装备类别自动换装（`NPC.cpp:1895-2014`）；目标机 `GUARD/FOLLOW/RANGEDADVANTAGE`；小队决策走聚落/政权周期（16/40 tick），成员执行走 L0 循环。
- **派系/敌对势力**：目标机数据化：`goals + goal_specifiers + active_time + expiry_retreat`（GoblinCamp `factions.dat`，`Faction.cpp:203-318,424-441`）；村庄行为用「触发器概率上界取 max」而非中央导演（KeeperRL `village_behaviour.cpp:73-256`、`village_control.cpp:413-462`）；所有随机走 `stream(seed, sys::FACTION, faction_id, tick, salt)`。
- **群体代理（L2）**：`GroupAgent { id, species, count: u16, centroid: Pos, spread: u16, members: Vec<PermId> (可截断/可展开), state: GroupState }`；群体级移动用流场/直线；被攻击、进入活跃块或被玩家点选时按成员列表物化；出生/死亡用确定性抽样（`hash(seed, group_id, tick)`）落成具名记录（13 §4.3）。

### 3.6 数百种生物的行为如何数据驱动（回答 GAP-02/GAP-04）

**规模现实**：愿景 300+ 物种、万级规则；若 300 物种两两写关系是 9 万对，逐条手写与校验不可行。**方案：模板/继承 + 标签 + 片段组合 + 规则按标签展开**（依据：SS14 YAML `parent/abstract` 预编译 `EntitySpawnPlan`，`EntityPrototype.cs:145,255`；rim-rs XML 继承合并 `inherit.rs:39-131`；Neighborly 定义编译器 `extends/variants/tags`，`definition_compiler.py:26-118`；CDDA `copy-from` + `relative/proportional/extend/delete` + 未读字段审计，`generic_factory.h:139-584`、`flexbuffer_json.cpp:249-285`；Mindustry revision JSON 构建期字段迁移，`EntityIO.java:47-123`）。

```ron
// species/canids.ron（[设计] 草案，字段名最终以内容 schema 定稿为准）
Species(
  id: "wolf_grey",
  extends: "abstract:pack_predator",       // 继承合并（先父后子，子覆盖；列表默认追加，可写 replace）
  tags: ["canid", "pack", "carnivore", "ground", "medium", "tundra_adapted"],
  size: 0.78,
  moves: Moves(walk_q: 5734, swim_q: 0, fly_q: 0, max_turn_deg: 90, flock: Some((3, 7))),
  needs: Needs(hunger_rate_milli: 30, energy_rate_milli: 10, enter: { Forage: 350, Hunt: 300 }, exit: { Forage: 200, Hunt: 100 }),
  perceive: Perceive(sight: 9, hear: 7, night_q: 2458), // 0.6*4096
  behaviors: [Grazer, PackHunter(when: [Hunger(300), PackAtLeast(2)]), Scavenger, FleeThreat],
  relations: [
    // 规则按 tag 写，加载期展开为稀疏 (from,to) 表；不手写 300×300
    Rel(from: "canid", to: "cervid|lagomorph", kind: Hunt, weight_q: 3277, range: 9),
    Rel(from: "canid", to: "person", kind: FearIfArmed, weight_q: 4096, range: 6),
    Rel(from: "canid", to: "canid", kind: Pack, range: 5),
  ],
  art: Art(sheet: "wolf", frame: (24, 16), anims: ["walk", "run", "eat", "rest", "howl"]),
)
// 神话生物：状态表也进 RON（替换 05 §6 的 Markdown 表）
MythFsms([
  MythFsm(id: "dragon", states: [
    State("Circle",  alt: (60, 120), on: [
      Trans(to: "Approach", when: [Sees(prey|village|ship)], alt: (40, 80), set_target: true),
      Trans(to: "Search",   when: [Hunger(400), NoTargetFor(400)], alt: (40, 80)),
      Trans(to: "Leave",    when: [Hunger(900), NoTargetFor(1200)], alt: (80, 999)),
    ]),
    // ... 其余状态
  ]),
])
```

**规则 DSL（`when` 条件）扩展**：05 §4.1 的 `When` 枚举补 `Tag("cervid")`、`SizeClass(Small|Medium|Large|Huge)`、`SameGroup`、`HealthBelow(q)`、`TargetKind(Kind)`、`HasEffect(id)`、`ChunkFlag(...)`；求值器只有约 20 个内建执行器（`Grazer/PackHunter/Ambush/Scavenger/FleeThreat/Burrower/Flyer/Aquatic/MythFsm/Herd…`），物种数据只选执行器+参数；**禁止 `if kind == "wolf"`**（铁律 7）。

**校验门（`wb_data::validate()`）**：① ID 唯一、`extends` 无环、引用可达；② 标签存在且展开后关系表对称性（`Hunt(A→B)` 要求 `B.prey_of` 含 A 或 `B` 的标签被 A 的规则覆盖；`Pack` 必须双向；`Fear` 不要求反向）；③ 数值范围与单调性（阈值 enter > exit 等）；④ `when` 引用合法；⑤ **未读字段审计**（反序列化后报告未消费字段，仿 CDDA `report_unvisited`）；⑥ `schema_version` 与 `data_hash`；⑦ 每条关系规则/每个物种自动生成三组测试骨架（§6.2）。

### 3.7 调度：分频、错峰、事件驱动与候选索引

- **思考频率（ThinkRate）**：按档位（L0 每 1–2 tick；L1 每 4–10；L2 每 8–16；L3 季节/月）+ 按物种 `think_rate`（数据）；相位 `hash(seed, sys::PLANNING, entity_id) % period`（rim-rs 哈希错峰 `sim.rs:1356-1460`；Veloren `(seed+tick)%10`，`npc_ai/mod.rs:97`）。
- **事件驱动唤醒**：受伤、收到消息、工单发布、需求越阈值、进入活跃块、被玩家命令——写入 `WakeList`，下一 tick 跳过相位限制直接评估（「失败也进冷却」反向：成功事件立即唤醒）。
- **候选索引**：感知/决策只查「空间桶（范围）+ 关系表（物种/标签）+ 事件索引（`root_event`）」；禁止全表扫描（rim-rs `think_for` 每次重建十余个候选 Vec 的反面，`sim.rs:3475-3723`）。
- **决策冷却**：同一 `IntentKind` 被放弃后冷却（05 §3.4：觅食 40、追猎 60、逃离 0）；冷却进时间轮。
- **预算**：每 tick 效用评估次数上限 + 路径请求上限（§4.9）；超限顺延并计数。

### 3.8 对 05 章的 SA 修改建议

- **SA-10（05 §0/§1）**：把四档 LOD 与调度频率写进统一循环（§2.5、§3.7）；明确「关注度只看模拟状态」；补「候选索引 + 事件唤醒」。
- **SA-11（05 §1.2）**：`Fauna` 字段进 02 类型登记簿；`Intent` 增 `priority_class/deadline_tick`；需求/分数 Q12/千分比；`MythState` 入旁表。
- **SA-12（05 §2）**：感知按分区批量生成 `Cue`；听觉传播用事件+局部有界 Dijkstra（保留 05 §2.2，但 `BTreeMap` 改排序 `Vec`/固定数组以省常数）；`BeliefStore` 有界 ≤32 条。
- **SA-13（05 §3.5）**：用 §3.1 的选型矩阵替换/扩充；写明 GOAP 不用、HTN 仅可选、LifeEvent 用于宏观层。
- **SA-14（05 §3.3/§3.4）**：补 `priority_class`、抢占来源、失败退避/黑名单、决策节流、事件唤醒。
- **SA-15（05 §4）**：关系表改 tag 规则 + 加载期稀疏展开 + 自动三组测试骨架；`When` 枚举扩展（§3.6）。
- **SA-16（05 §5）**：boids/转向用定点查表；与 09 的路径请求/降级梯对接（§4.9）；`context_steer` 的 8 槽与 `danger` 来自影响图/障碍。
- **SA-17（05 §6）**：六个神话状态机给 RON schema（§3.6 示例）；`altitude` 与 `Layer` 关系写清（Air 层 `altitude>0`；Ground 层 0）；投放初值进数据。
- **SA-18（05 新增节「群体/小队/派系」）**：§3.5 内容。
- **SA-19（05 新增节「行为模板与内容量产」）**：§3.6 内容 + 校验门。
- **SA-20（05 §7）**：动画快照字段按 LOD 裁剪；`intent_target` 只给观察器、渲染层不得用来改画面（保留 05 §7.4）。

---

## 4. 寻路与空间索引（对应 09 章）

### 4.1 空间索引选型与实现草案

| 索引 | 查询 | 更新 | 内存（1024²/10k 实体） | 结论 |
|---|---|---|---|---|
| **8×8 空间桶 CSR（按层）+ 覆盖层** | 矩形/环形/最近邻 O(桶+命中) | 批量 O(n) 计数排序；单点走覆盖层 | `starts`: 6×128×128×4 B ≈ 0.39 MB；`ids`: 10k×8 B ≈ 0.08 MB | **主索引**（09 §2 保留） |
| 空间哈希（均匀网格 + `FxHashMap`） | 同上 | O(1) 增删 | 哈希表开销 + 不可控迭代序 | 仅稀疏/原型对照（`prototype/sim-core/src/spatial.rs`） |
| 四叉树 | 范围/最近邻 | 指针多、重建贵 | 高 | 否 |
| 分层位图/密度槽 | 点查/粗筛 | 位运算 O(1) | 每块 96 B（6 层×1024 bit） | **辅助**（整块跳过、点查有无实体） |
| 每格占用表 | 同层同格唯一 | 移动提交时写 | `u32`/格 或 `u16` | **辅助**（移动裁决；与 05「同层同格唯一占用」对齐） |

```rust
// wb_path/src/spatial.rs（保留 09 §2 结构，补两点）
pub struct SpatialIndex {
    pub bw: u32, pub bh: u32,
    pub starts: Vec<u32>,                     // LAYERS*bw*bh + 1
    pub ids: Vec<u64>,                        // 桶内按永久 ID 升序
    pub delta: BTreeMap<u32, SmallVec<[u64; 8]>>, // 覆盖层：迁入/新增
    pub gone: BTreeSet<u64>,                  // 覆盖层：删除/迁出
    pub built_tick: Tick,
    pub needs_rebuild_at: usize,              // 覆盖层 > live/4 时置位（09 §2.3）
}
pub struct BlockPresence { pub bits: [u64; 16], pub count: u16 } // 每 32×32 块、每层：哪些格有实体
```

**查询**：`for_each_in_rect` 先扫覆盖层 `gone` 过滤；`nearest` 环形扩张（09 §2.4）；补 `for_each_in_radius`（圆）与 `any_in_block`（O(1) 位图）。**确定性**：桶内按 ID 升序，`delta` 用 `BTreeMap`/`BTreeSet`；所有输出按 ID 排序后交给裁决。**测试**：`spatial_vs_bruteforce`（09 §2.5 保留）+ 覆盖层随机增删移动后再对照。

### 4.2 A*：堆、预算、分帧、取消

**保留 09 §5**：整数代价 10/14、octile 启发、穿角检查（两条正交路径每一段）、`stamp/epoch` 懒删除、`Node { score, cost, cell }` 全序（同分：cost 大者优先 → 更接近目标，再 cell 升序）、`PathResult { Found(Vec<Cell>), No, Unknown }`、预算 384（上限 2048）、相邻直连快路径。

**增补**：

1. **分帧/可取消接口**（16-veloren `Astar::poll` 每帧迭代预算、返回 `Pending/Path/Exhausted`，`common/src/astar.rs:101,158`）：

```rust
pub struct AStarJob { pub from: Cell, pub to: Cell, pub layer: Layer, pub profile: u8, pub budget: u32, pub expanded: u32 }
pub enum Poll { Pending, Found(Vec<Cell>), No, Unknown, Cancelled }
impl AStar {
    /// 每 tick 由路径调度器在预算内调用；状态存于 AStar 的 scratch（按 job 槽位复用）
    pub fn poll(&mut self, job: &mut AStarJob, grid: &impl PassGrid, slice: u32, cancel: &dyn Fn(Cell) -> bool) -> Poll { /* ... */ }
}
```

2. **堆选型**：09 用 `BinaryHeap`（原型 `path.rs` 同）；rim-rs 为复刻 .NET 排序用 4 叉堆（`path.rs:218-266,332-420`）。建议：**先实测**（`prototype-results` 的 A* 扩展/秒）再决定是否换 4 叉堆或**桶队列**（整数代价有界时 Dial 算法 O(1)/op，`[设计]`）。不提前优化。
3. **固定邻居序**：`DIR8` 常量序；`Node` 全序；`HashMap` 不进入。
4. **预算策略**：默认 384 扩展/请求（P95），硬上限 2048；`Unknown` ≠ `No`（09 §4 保留）。
5. **失败降级梯**（回答 GAP-09）：

```text
请求路径 (from → goal, profile, layer)
  ├─ 0. 相邻/直线快路径: 同层且 step 链全可走 → Found（LOS 拉直，Mindustry raycast 快路径；01-ashfolk LOS 拉直）
  ├─ 1. 路线缓存命中且未失效 → 直接返回
  ├─ 2. 局部 A*（预算 384，可分帧）→ Found / No / Unknown
  ├─ 3. Unknown → 流场（若 goal ∈ 共享目标集）→ 若流场未就绪/过期 → 用上一次有效流场
  ├─ 4. 仍 Unknown → 分层长途（32×32 分区粗搜 + 局部细化）
  ├─ 5. 仍 Unknown → 本 tick 不移动，记 BlockedReason::Unknown，退避 5–8 tick 重试（指数退避上限 60）
  ├─ 6. No → 记 BlockedReason::Unreachable；换目标（效用重评）；同目标 3 次失败进黑名单 180 tick
  └─ 7. 紧急（逃离/战斗）且无路 → 局部避障（context steering 向远离威胁方向）+ 直线尝试，绝不返回非法步
```

### 4.3 JPS 评估

CONFLICT_PRESCAN G08 与术语表 T70 均指出：**JPS 在 42 份摘要中零实现案例**，仅 `06-rim-rs` ESSENCE 一句建议。JPS 依赖「均匀代价 + 固定转向规则」，而本项目地形代价 10–24、涉水 ×2.5、火场/冰面特殊，且 09 已用穿角规则；JPS 直接套用会破坏代价语义。**结论：不采用、不引用为证据**；若未来出现「纯均匀代价 profile（如飞行/道路）」且实测 A* 成为热点，再评估 JPS+。
- **对拍工具（ext-research-sim-foundations §4.4）**：`pathfinding 4.17` 只作 dev-dependency——用 `astar`/`dijkstra_all`/`connected_components` 在无等代价分支的小图上对拍代价与可达性（不比路径序列）；热路径仍用自研（需要 `Unknown` 三态、扩展数预算、`(score,cost,cell)` 全序、`epoch/stamp` 与 `PassGrid`）；`kuhn_munkres` 只用于低频有界指派；`hierarchical_pathfinding`（停更）与 JPS crate 不采用。

### 4.4 HPA* / 分层长途（09 §7 保留 + 增补）

- 32×32 分区（`PART`）、每分区每 `(profile, layer)` 四邻接 BFS 连通分量（u16，`u16::MAX` 不可站）、相邻分区公共边界扫描 `portals`（每对 ≤4 条最小代价）、粗图 Dijkstra（平局按 `(分区, 分量)` 升序）、相邻 portal 间局部 A*（每段预算 256），失败改次优 portal，仍失败 → `Unknown`。
- 依据：Mindustry `ControlPathfinder` 12×12 簇 HPA* + 直线 raycast 快路径（`ControlPathfinder.java:88,1130-1212`）；rim-rs 12×12 `Regions` + Portal + 两种 flood（`region.rs:152-224,442-475`）；Ashfolk 40m 区域图 CSR 邻接 + 区域 A* → 格 A* → LOS 拉直（`land-areas.ts:56`、`navigation.ts`）。
- **增补**：① 粗路线缓存（`(from_part, to_part, profile, layer) → Vec<part>`，LRU，分区修订变化即失效）；② 分区 8 邻校验（portal 跨两分区）；③ 误差目标保留（≤1.5× 精确，95% ≤1.2×，09 §7；CI 对照全图 Dijkstra）；④ **不保证全局最优**要在观察器如实显示「近似」。
- 内存估算：分量 `[profile][cell] u16`，1024²/32² = 1024 分区 × 1024 格 × 2 B = 2 MB/profile；按 `CACHE_COMPS=1024` 项 LRU（约 2 MB 上限）懒计算，不预计算全部 profile。

### 4.5 流场（09 §6 保留 + 发布式只读副本）

- 反向 Dijkstra 从目标集向外扩展；`dist: Vec<u32>` + `next: Vec<u8>`；缓存键 `FlowKey = hash(goal_set_hash, profile_id, layer, blockers_hash, region, min_chunk_rev)`。
- **发布式并发**：构建在预算状态机里分帧推进（256² ≤8 ms，单片 ≤1 ms；**按固定节点数/tick 分帧**（如 4096 节点），不按墙钟，避免机器速度改变行为——ext-research-sim-foundations §4.4），完成后 `Arc<FlowField>`（或 `OnceCell` 替换）原子发布；读者只读 `Arc`，**禁止**主线程读、后台写同一 Map（Mindustry `ControlPathfinder.java:126-130,1205-1210` 反例；`Pathfinder.java:610-640` `completeWeights` 正例；术语表 T71）。
- **共享目标**：回城/取水/觅食点/逃难点/商队目标；`step()` 返回前复核一步 `grid.step`（不信任缓存）。
- 与 09 不同：09 写「超过 1 ms 的切片放后台」——按 C-06 裁决改为「同一模拟线程跨 tick 分帧」，不另开线程。

### 4.6 区域图 / 连通分量

- 分区内连通分量：**修订号驱动懒重算**（每分区 32×32=1024 格，BFS 微秒级）；不做全局并查集的分裂维护（KeeperRL `Sectors` 并查集式增删 `sectors.cpp:38-135,198-209` 很强，但分裂/合并复杂；Widelands 用「合并即时、分裂延迟 200 ms + balance 判定」`economy.cc:127-220,1370-1390`——我们分区粒度小，直接重算分区更简单）。
- 可达性 `No` 判定：同层同 profile 下，`from` 与 `goal` 在同一分区 → 分量号比较；跨分区 → 粗图连通性（portal 边 BFS）。流场 `next` 全 255 也可判 `No`。
- 区域图（聚落/房间/站点）可选：与 32×32 分区独立；用于「站点内/站间两级寻路」（Veloren `movement.rs:3,75`）与聚落间商路。

### 4.7 动态障碍与缓存失效

- **三类失效源分离**：① 地图修订（`Chunk.revision`，完整 `u64`）；② 临时阻断 `Blockers`（火场、敌对单位、施工区）不进地图修订号，单独哈希进 `FlowKey`/`RouteKey`；③ 个人知识 `RouteKnowledge.version`（09 §9 `KnownGrid`）。
- `RouteCache::get_valid` 校验路径经过的 chunks；`validate_remaining` 从当前索引逐段 `step`；每 K=8 步主动校验；每步提交 `can_contact(cur,next)` 复核（09 §8.1 保留）。
- **编辑事件到达**：按格算 `(cx,cy)` 与分区号 O(1) 标脏；流场按 `min_chunk_rev` 失效；分区按 `revision[part]` 与 8 邻失效。
- 前作教训保留：`NextStep` 只验第一步 → 走到断点才停（09 §8.3）；本方案「三重校验 + `BlockedReason::Stale` 事件」。

### 4.8 多 Z 层与移动类型（飞行/游泳/挖掘/穿门）

- **不引入 CDDA 式 21 层 Z 网格**（其 132×132×21 的现实气泡与 `level_cache` 每层约 1.5 MiB、21 层约 32 MiB 是反面参照，`map_scale_constants.h:11-51`、`level_cache.h:30-197`）。本项目用 `Layer { Ground, Water, Bed, Air, Cave, Sky }` 枚举 + 2D 网格；Cave/Sky 层 M10 前以**每块可选层存在位图 + 稀疏格数组**实现（`[设计]`），不预分配全图。
- `Profile` 增补字段（09 §3.1 保留 + 扩展）：

```rust
pub struct Profile {
    pub id: u8, pub mode: Mode,         // Walk | Swim | Sail | Fly | Burrow(新增)
    pub climb_dm: u16, pub wade_dm: u8, pub swim_max_dm: u8,
    pub ice: bool, pub fire: bool,
    pub door: bool,                     // 可穿门/闸门（建筑门）
    pub dig: bool,                      // 可挖隧道（矮人/蚁/蠕虫）
    pub clearance: u8,                  // 体型净空（格高的分米/或 0..=255 抽象）
    pub fly_min_alt: u16,               // 飞行最低高度（米）；Air 层用
    pub sight: u8, pub hear: u8, pub night_sight: u8,
}
```

- 层间切换（上船、进洞、起飞/降落）是显式 `Transfer` 动作，不是寻路边（09 §3.3 保留）；飞行在 Air 层用同一 A*（`climb_dm=600` 限制单步爬升；`altitude` 单独维护，05 §5.4）；挖掘（Burrow）只在 `dig=true` 的 profile 下把「可挖但非可站」格视作代价 30 的可走格，并在提交时产生地形修改事件（走 `WorldMap::edit`）。

### 4.9 路径请求调度与预算（回答 GAP-09）

```rust
// wb_path/src/queue.rs
pub struct PathQueue { pub buckets: [Vec<PathReq>; 4], pub in_flight: FxHashMap<PermId, u64> } // 优先级桶：0 紧急 1 工单 2 常规 3 闲逛
pub struct PathReq { pub id: u64, pub entity: PermId, pub from: Cell, pub to: Cell, pub layer: Layer, pub profile: u8,
                     pub kind: ReqKind, pub issued: Tick, pub deadline: Tick, pub retries: u8 }
// 每 tick 阶段 4 内：在 PATH_TICK_BUDGET_US（建议 1000us，09 §10 的 1.0 ms）内按优先级轮转消费；
// 每请求单片 SLICE_EXPANSIONS=64；未完成保留在 in_flight，下一 tick 续跑；同一实体在途请求 ≤1。
// 低优先级（闲逛）可被丢弃或降级为直线；紧急请求可抢占低优先级预算。
```

| 参数 | 建议值 | 说明 |
|---|---:|---|
| `PATH_TICK_BUDGET_US` | 1000 | 09 §10：每 tick 寻路总耗时 P95 ≤1.0 ms |
| `SLICE_EXPANSIONS` | 64 | 单片扩展数（分帧粒度） |
| `ASTAR_BUDGET_DEFAULT` / `MAX` | 384 / 2048 | 09 §1.2 |
| `MAX_PENDING_REQUESTS` | 4096 | 超限拒绝低优先级并计数 |
| `PER_ENTITY_IN_FLIGHT` | 1 | 防请求风暴 |
| `RETRY_MIN/MAX` | 5 / 60 tick | 失败退避（前作 5–8 步重试） |
| `BLACKLIST_TICKS` | 180 | 同目标 3 次失败黑名单（≈18 s） |
| `FLOW_REGION` | 256×256 | 09 §1.2 |
| `FLOW_CACHE_MAX` | 8 场 | `[设计]` 每场 320 KB → ≤2.6 MB |
| `CACHE_ROUTES/WAYPOINTS/COMPS` | 2048 / 524 288 / 1024 | 09 §1.2 保留 |

### 4.10 影响图 / 势场（若适用）

- **定位**：术语表 T71 明确「流场只指寻路；AI 打分写影响图；势场指物理/避让」。影响图**不替代** A*/流场，只服务：① 效用里的 `exposure`（威胁/火/龙/洪水）；② steering 的 `danger[slot]`；③ 领地/威望/气味/狩猎压力等粗格打分；④ 猎食压力、聚落吸引力。
- **实现**：粗格（建议每 4×4 格一格，或每 chunk 32×32 一格，`[设计]`）`i16` 数组，读旧写新双缓冲扩散+衰减；来源由事件写入（龙低飞、火灾、战斗、巨兽、领地）；Powder Toy 的 `CELL=4` 粗格场（`SimulationConfig.h:10-41`）与 ALIEN 的密度槽（`DensityGrid.cuh`）是先例。查询 O(1)，在阶段 2 与积分块同步更新。
- **不用于**：逐格寻路代价（会与 `PassGrid` 重复且难失效）。

### 4.11 对 09 章的 SA 修改建议

- **SA-21（09 §1.2）**：常量表补 §4.9 的 `PATH_TICK_BUDGET_US`、`SLICE_EXPANSIONS`、`MAX_PENDING_REQUESTS`、`PER_ENTITY_IN_FLIGHT`、`RETRY_MIN/MAX`、`BLACKLIST_TICKS`、`FLOW_CACHE_MAX`、`BLOCK_PRESENCE`。
- **SA-22（09 §2）**：保留 CSR+覆盖层；补「每块存在位图」「每格占用」「覆盖层重建阈值」与内存估算表（§4.1）；明确输出排序。
- **SA-23（09 §3）**：`Profile` 增 `door/dig/clearance/fly_min_alt/Burrow`；补多 Z 层（Cave/Sky 稀疏层）与层切换走 `Transfer`（§4.8）。
- **SA-24（09 §4）**：三查询保留；补 `Reach::Unknown` 的降级去向与 `can_contact` 每步复核。
- **SA-25（09 §5）**：A* 增 `poll(budget)` 分帧/取消接口、固定邻居序、堆选型实测决策、失败降级梯（§4.2）。
- **SA-26（09 §6/§7）**：流场改发布式只读 `Arc`（不跨线程写）；分层补 raycast 快路径与粗路线缓存；portal ≤4 与误差目标保留。
- **SA-27（09 §8）**：动态障碍三类失效源分离（`Blockers` 不入修订号）；缓存键、`validate_remaining`、LRU 保留（§4.7）。
- **SA-28（09 §9）**：`KnownGrid` 的 `known_bridges/roads/fires/parts` 与 05 的 `Belief` 同步字段写入 05；知识更新事件携带 `(cell, flag, version)`。
- **SA-29（09 新增节「路径请求调度与降级」）**：§4.9 + §4.2 降级梯；影响图适用范围（§4.10）。
- **SA-30（09 §10/§11）**：预算表补 2048² 规模与内存；JPS 结论（不采用、不引用为证据，§4.3）；测试增「分帧结果与整次 A* 一致」「请求预算耗尽不产生非法步」「LOD 降级后路径仍合法」。

---

## 5. 性能工程与基准（对应 13 章）

### 5.1 目标与预算表（在 13 §1.3 上增「内容档」与 AI/寻路指标）

13 §1.3 的四档（小/默认/大/压力）保留；新增一维「**内容档**」：C0 基线（40 物种、约 1,000 条规则，对应草案现状）、C1（150 物种/5,000 规则）、C2 愿景（300+ 物种、10,000+ 规则）。规则求值成本应随「每 tick 实际求值的规则条数」线性增长，而不是随「规则表总条数」；因此基准必须报告 `rules_evaluated_per_tick` 与 `ai_evals_per_tick`。

| 档 | 地图 | 具名个体 | 统计群体/抽象人口 | 物种/规则 | 单步 P95 | 单步 P99 | 1× 帧 | 稳态内存 | 依据 |
|---|---|---|---:|---|---:|---:|---:|---:|---|
| 小 | 512² | 500 | 5,000 群体单位 | C0 | ≤2 ms | ≤4 ms | ≥60 FPS | ≤192 MiB | 13 §1.3 |
| 默认 | 1024² | 2,000 | 20,000（压力档才叫抽象人口） | C1 | ≤4 ms | ≤8 ms | ≥60 FPS | ≤512 MiB | 13 §1.3 + 01 §3 |
| 大 | 2048² | 8,000 | 80,000 | C2 | ≤8 ms | ≤16 ms | ≥60 FPS | ≤1 GiB | 13 §1.3 |
| 压力 | 2048² | 20,000 | 200,000 抽象人口（显式标注） | C2 | ≤12 ms（尽力） | ≤24 ms | ≥60 FPS | ≤2 GiB | 13 §1.3；C-19 裁决见 §2.5 |

**新增过程指标**（写进 bench JSON）：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued / completed / unknown / pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier {L0,L1,L2,L3}`、`active_chunks`、`spatial_rebuilds`、`deferred_evals`。**预算分解**（默认档 4 ms）沿用 13 §1.4，但把「路径请求」明确计入阶段 4 的 0.80 ms 内（子预算 ≤0.50 ms 为路径，≤0.30 ms 为效用/规则求值，`[设计]`）。

### 5.2 数据结构布局

- **SoA 与列对齐**：热列连续 `Vec<T>`；每列长度 = 槽位数；访问按槽位顺序即缓存友好（原型 `save.rs` 用 10 万实体 SoA 对比手写二进制 vs bincode）。
- **位压缩**：`BitSet`（alive/active/dirty/present）；小整数列（`u8/u16/i16`）；Q12 `i16/i32`；枚举 `#[repr(u8)]`；`flags: u16`；坐标 `u16` + 子格 `u8`。参考：Powder Toy 56 B 定长粒子 + 空闲链表 + `pmap` 打包索引（`Particle.h:5-22`、`Simulation.h:38-84`）；DwarfCorp 16³ 体素 5 字节（`VoxelData.cs:12-41`）；Widelands 每节点 40 B 六边形 `Field`（`field.h:55-303`）。
- **字符串驻留**：模拟内禁止 `String`；名称/物种/事件文本用 `SymbolId(u32)`（内容表下标或哈希）；事件用 `EventId + 参数枚举`，文本只在视图层生成（13 §6.4）。
- **临时缓冲**：`Scratch { intents: Vec<Vec<Intent>>, cues: Vec<Vec<Cue>>, merge: Vec<(OrderKey, Intent)>, ... }` 随 `World` 持有，容量按人口档预留；debug 用 `Counting` 分配器断言「一步内零堆分配」（13 §6.3 保留，原型可验证）。

### 5.3 并行划分

| 阶段 | 划分 | 读写 | 合并 | 依据 |
|---|---|---|---|---|
| 2 环境 | 按 chunk（32×32） | 读旧场/写新场（双缓冲 `swap`）或各写各的脏格 | 按 chunk 索引顺序 | Gaia Maker `heat_transfer.rs:53-102`、`water.rs:74-112`；CA 原型 |
| 3 感知 | 按分区（`entity_id % PARTS`，默认 16） | 只读世界+空间桶 → 写分区 `Observation/Cue` 缓冲 | 按分区索引升序再全排序 | 12 §2；rim-rs 哈希错峰 |
| 4 规划 | 同上 | 只读 + 写分区 `Intent` 缓冲（路径请求只入队，不在此改世界） | 按 `OrderKey` 全排序 | 12 §2；02 §4 |
| 5–8 | 串行 | 唯一写入者 | — | 02 §4 |

**规则**：任何并行闭包不得持有 `&mut World`；`rayon` 的 `par_iter_mut` 只在「按 chunk 的独立列切片」上用（Gaia Maker `swap` 模式）；并行结果必须与串行**逐字节一致**（原型 `ca.rs` 已验证「串行/并行/脏块跳过三者逐字节一致」——待 prototype-results 回填数字）。**反例**：Mindustry 后台寻路线程写、主线程读（`ControlPathfinder.java:126-130`）；DwarfCorp 后台线程创建 GPU 网格（`ChunkManager.cs:178`、`VoxelChunk.cs:105-127`）。

### 5.4 避免分配 / 对象池

- 池化：槽位空闲栈；`SmallVec`；`Arc<FlowField>` 复用；`Vec` 容量预留；`mem::take` 技巧仅用于「取出—并行—放回」（Veloren `par_iter_mut` 用法）。
- 禁止：step 路径里的 `format!`/`String`/`HashMap` 新建/`Vec` 扩容（超出预留时扩容一次并记事件）；`Box<dyn Trait>` 在热路径（用枚举/函数指针表；Powder Toy `SimTool` 函数指针表 `src/simulation/simtools/`）。
- 对象池验证：`alloc_per_step.p95 == 0` 作为 CI 回归门槛（13 §12）。

### 5.5 渲染批处理（只给与模拟的接口，细节归 10/13 §7）

保留 13 §7 的预算（draw call、过绘、纹理内存、精灵实例、快照同步 ≤1.5 ms、UI ≤1 ms）；强调三点：① **模拟 LOD 与渲染 LOD 分开**（渲染按缩放三档：≥1.0 全动画、0.25–1.0 单帧简化、<0.25 聚合标记可展开——聚合只影响画面，不改变模拟档位）；② 帧字段单一来源（Ashfolk `frame.ts`/`FrameBuilder`/`frameBuffers` 三处手工同步的反面，`docs/plan.md:67-68`）；③ 工作线程只产 CPU 数据、主线程上传 GPU（CONFLICT_PRESCAN C27）。快照只发脏 ID（三缓冲/差量，02 §4）。

### 5.6 基准与回归

- **微基准（criterion 0.8.2 正式基准；迭代期可加 divan 0.1.21；Linux CI 可选 iai-callgrind 0.16.2 指令计数；ext-research-sim-foundations §1.2）**：`wb_path/benches/{spatial,astar,flow,regions}.rs`、`wb_sim/benches/{rng,rule_eval,utility,reservation,snapshot}.rs`、`wb_world/benches/{chunk_edit,ca_parallel}.rs`；原型 `prototype/sim-core` 的微基准（RNG/CA/空间/A*/流场/存档）作为首版基线。
- **整机基准**：保留 13 §8.1 命令与 JSON 报告格式；新增 `--content C0|C1|C2`、`--tier-bench`（打印各 LOD 档实体数与耗时）、`--path-bench`（路径请求/完成/降级统计）、`--species 300 --rules 10000`。
- **回归门槛**（13 §12 保留 + 增）：相对上一已接受基线，P95 退化 >10% 或 `alloc_per_step.p95` 0→非 0 或 `unknown_rate` 超 5% 或 `rules_evaluated_per_tick` 异常放大 → CI 失败；确属必要的退化须同提交附笔记。
- **环境记录**：构建哈希、命令、CPU/GPU/RAM/OS/电源模式/软件渲染、线程数、计时开关；每档三次取 P95 中位数并报波动（>10% 标「环境不稳定」）（13 §12）。

### 5.7 Profiling

保留 13 §9：`tracing` + `tracing-chrome`（阶段/分区 span）、`cargo flamegraph`、VS 并发可视化/Superluminal、`dhat-rs`、criterion、egui 性能面板（debug）；Bevy `FrameTimeDiagnosticsPlugin` 仅 debug。新增：`wb_headless --features trace -- bench ... --trace` 输出每阶段 P95；`--profile-paths` 统计 A* 扩展直方图（P50/P95/P99 与 Unknown 率）。

### 5.8 prototype-results 读取与引用协议（实测数字回填位）

`prototype/sim-core` 的模块与本文章节的对应：`rng.rs`（无状态哈希/PCG32/xoshiro 吞吐）→ §1.4；`ca.rs`（32×32 分块 SoA CA 串行/并行/脏块逐字节一致与吞吐）→ §5.3；`spatial.rs`（10 万点 16 格均匀网格哈希 vs 朴素 O(N²)）→ §4.1/§2.4；`path.rs`（256²、20% 障碍：A* 二叉堆+懒删除+时间戳+octile+不穿角；单目标流场 BFS 反向 next）→ §4.2/§4.5；`save.rs`（10 万实体 SoA：手写二进制 vs serde+bincode 往返字节/耗时）→ §5.2/§5.6。**R1 融合时**：读取 `synthesis/blueprint/prototype-results.md`，把每个数字连同「主机、线程数、种子、是否 release、warmup/采样」写入 13 §1.5「Rust 基线」新表，并在本文对应小节把「待回填」替换为 `[实测: prototype-results §x]`。**注意**：原型数字是开发机单次/小样本微基准，不得直接当作 13 §1.3 预算的验收证据；它回答「量级是否可信」，整机验收仍靠 `wb_headless bench`。另：原型 `Cargo.toml` 里的 `bincode 1.3` 仅作对照——ext-research-sim-foundations §1.3 核实 bincode 3.0.0 已是「墓碑版」、2.x 起无人维护，**`wb_save` 不得引入 bincode**；正式容器用 12 §6 自研二进制 + `zstd`/`lz4_flex` + `blake3`，通用编码备选 `postcard 1.2`。

### 5.9 对 13 章的 SA 修改建议

- **SA-31（13 §1.3）**：预算表加「内容档 C0/C1/C2」与过程指标（§5.1）；把「抽象乡民」口径按 §2.5 改写（C-19）。
- **SA-32（13 §1.4）**：阶段预算与 12 的 8 阶段对齐；规划阶段内拆分「路径 ≤0.50 ms / 效用与规则求值 ≤0.30 ms」子预算（`[设计]`，M13 按实测修订）。
- **SA-33（13 §4/§5）**：活跃块+积分推进扩展为「精算/积分/rtsim 表」三档 + 四档 LOD（§2.5）；分频表并入分频注册表（C-11）；补时间轮与预算状态机（§1.3）。
- **SA-34（13 §6）**：热点方法补 4 叉堆/桶队列实测选型、发布式只读副本、`SymbolId` 驻留、位压缩、`Scratch`、每格占用/每块存在位图；引用 prototype-results。
- **SA-35（13 §7）**：渲染预算保留；明确「渲染 LOD ≠ 模拟 LOD」；不重复 10 章细节，只留接口与预算。
- **SA-36（13 §8）**：基准命令与 JSON 字段扩展（§5.6）；新增 `--content`、`--tier-bench`、`--path-bench`；新增 Rust 基线表（原型数字回填位，§5.8）。
- **SA-37（13 §11/§12）**：坑清单增补：相机 LOD 破坏确定性（rim-rs）、后台线程写/主线程读 Map（Mindustry）、每候选 A*（rim-rs）、`HashMap` 迭代进裁决、浮点进裁决（C-02）、迭代中增删实体（Thrive 反面）、无界队列/请求风暴、自动存档依赖帧率（Widelands 反面）、`serde(default)` 当迁移（rim-rs 反面）；回归门槛加 `unknown_rate` 与 `rules_evaluated_per_tick`。
- **SA-38（13 新增 §「实体与内存预算」）**：每类实体热列字节估算（人 ~160–240 B、动物 ~64–96 B、规则 64 B/条、空间索引/缓存上限，§4.1/§4.11），作为 2048² 与 C2 档的内存验收依据。

---

## 6. 测试与验证策略（对应 14 章）

### 6.1 分层补充（在 14 §1 七层上扩展）

| 层 | 新增/强化 | 入口 | 时机 | 失败意味着 |
|---|---|---|---|---|
| L0 属性测试 | `proptest 1.12.0`：`Table` 句柄/世代、空间索引 vs 穷举、A* vs Dijkstra（随机网格/随机 profile）、流场 vs Dijkstra、`OrderKey` 全序、`stream()` 同键同值且异键低相关、分频 `due()` 与串行逐 tick 等价、规则 `when` 求值器无 panic | `cargo test -p wb_core -p wb_path -p wb_sim --features proptest` | 每次提交（小样本） | 数据结构/算法边界错 |
| L0' 快照测试 | `insta 1.49.0`（`.snap` 入仓，CI 用 `INSTA_UPDATE=no`）：RON 校验错误文本、事件日志片段、A* 路径、tick trace、存档头部/段布局、`world_hash` 稳定值 | 同上 | 每次提交 | 输出意外变化（需显式 `cargo insta review`） |
| L1 单元 | 保留 | `cargo test -p wb_core -p wb_data -p wb_sim` | 每次提交 | 局部逻辑错 |
| L2 因果成对 | 保留三组（触发/阻止/迟到失败）＋**由关系规则/物种自动生成骨架**（§6.2） | `cargo test -p wb_sim --test causal_` | 每次提交 | 新关系未接通或误触 |
| L3 守恒不变量 | 四本账保留；增「预留不变量」（无孤儿预留/无重复占用/无泄漏）与「空间索引不变量」（桶内 ID 升序、覆盖层一致） | `debug_assert!` + `--audit N` | 每次提交（小世界）、长跑每 400 步 | 凭空产生/消失或索引腐化 |
| L4 重放确定性 | 保留 threads 1/8、batch 1/2/5、step-callback、跨进程；**增**：双实例逐 tick 对照（同进程两个 `World` 同种子逐 tick 比较 checksum）、阶段 checksum、不同 LOD 切换路径（同一世界无论先激活哪块结果一致）、跨 `data_hash` 应失败 | `wb_headless replay` / `determinism` | 每次提交 | 确定性被破坏 |
| L5 长跑 | 保留三种子 20,000 tick、80 年家谱、半程读档；**增**：观察者一致性（一直观察 vs 从未观察摘要一致，13 §4.3/GAP-13）、LOD 提升/降级一致性、rtsim 层与精算层边界 | `wb_headless longrun` | 每晚 + 发布前 | 低概率异常、长期漂移、LOD 语义不一致 |
| L6 截图回归 | 保留 72 张；增「渲染 LOD 档位截图不改模拟哈希」 | `wb_app --screenshot-script` | 每次提交（子集）、每晚（全矩阵） | 画面回归/LOD 错 |
| L7 手工走查 | 保留 | 人工 | 每里程碑 | 验收五问答不上 |
| **L8 混沌 / 故障注入** | 保留 8 种故障；增：随机命令流（玩家笔刷/神力随机作用于随机格）、随机地形编辑（拆桥/点火/筑墙）、随机死亡/出生、随机读档续跑、随机 LOD 切换、请求风暴；断言不变量与不 panic | `wb_headless fault --all` / `chaos --seed --steps` | 每晚 + 发布前 | 未覆盖的交互/崩溃 |
| **L9 内容校验门** | `wb_data::validate()` 全量 + 未读字段审计 + 继承环检测 + 关系对称 + 三组测试覆盖 + 数值范围 + `data_hash` | `cargo run -p wb_headless -- validate-content` | 每次提交 | 内容配置错误 |

### 6.2 内容量产质量门（回答 GAP-15）

每新增一个物种/关系规则/建筑/神力，必须同时具备：① 内容卡片（模板字段齐全）；② `validate()` 通过；③ 三组测试骨架（由注册表/关系规则生成，缺一 `cargo test` 失败，14 §9 的 `every_relation_has_three_groups` 保留并改为按**规则**而非按 9 万对）；④ 数值基线（长跑人口/物种存活/经济指标快照，偏离阈值需评审）；⑤ 性能预算（`ai_evals_per_tick` / `rules_evaluated_per_tick` 不超档）；⑥ 内容评审清单（是否用继承/标签、是否引入新字段、是否更新 `data_hash`、是否附三组测试）。参考：Widelands `regression_test.py:169-378`（无头场景 Lua + 随机 homedir + `--fail-on-errors` + 存档重启循环）；Thrive 双测试栈（xUnit 22 文件 + gdUnit4 44 文件）与游戏内 benchmark（`MicrobeBenchmark.cs:19-44`）；Project Alice `tests/determinism_tests.cpp:95-119` 双实例逐 tick + 1826 天存读等价。

### 6.3 确定性回归的扩展矩阵

| 维度 | 变化 | 断言 | 依据 |
|---|---|---|---|
| 线程数 | 1 vs 8 | 存档哈希相同 | 02 §5；12 |
| 分批 | 1/2/5 tick 发布 | 相同 | 14 §5 |
| 逐步回调 | 每 tick 只读查询 + 差量编码 | 相同 | 14 §5 |
| 双实例 | 同进程两 `World` 逐 tick | 每 tick checksum 相同；首个不同 tick/阶段/实体输出 | 17-project-alice `system_state.cpp:5592-5627`、`tests/determinism_tests.cpp:95-119` |
| 跨进程 | 同命令跑两次 | `save_hash` 相同 | 14 §5 |
| LOD 顺序 | 先激活 A 块再 B vs 先 B 再 A；提升/降级次数不同 | 终态哈希相同 | 13 §4.3；GAP-13（`[设计]` 新增） |
| 数据哈希 | 内容表改一字段 | 读旧档拒绝或走迁移；同 `data_hash` 才比较 | 12；rim-rs `defs_fingerprint` 反例（`sim/save.rs:92-124`） |
| 平台 | 同机 CI 必跑；跨平台 nightly 报告「逻辑一致」 | A 口径：同机逐字节；B 口径：跨平台逐字节（M13 后） | C-02 |

### 6.4 demo 验证清单（回答 GAP-18）

| 编号 | demo 剧本（`wb_headless scenario --run`） | 种子/地图 | 操作序列 | 通过标准 | 证据产物 |
|---|---|---|---|---|---|
| V1 | 狼追鹿 + 人避险（M3） | 7 / 512² | 投放两狼一鹿；龙低飞进 12 格 | 三组测试齐；观察器显示 `Intent`/`reason`/分数；第一处分歧可查 | trace + 截图 + 事件日志 |
| V2 | 采集→搬运→入仓（M5） | 7 / 512² | 指定采集 10 单位；中途取消一次；满仓一次 | 四本账每步成立；满仓拒绝有原因；取消落残料 | 不变量报告 + 账本 |
| V3 | 断桥绕行与修桥回归（M8） | 7 / 512² | 拆唯一桥 → 修桥 | 下一 tick 失效并绕行；修桥后 ≤3 tick 回归；`Unknown` 不产生非法步 | 路径 trace + `BlockedReason` |
| V4 | 龙掠城（M10） | 7 / 512² | 放龙；观察 600 tick；存档→读档续跑 | 状态转换可查；`LowFly/Approach` 可区分；读档续跑逐字段一致 | 事件日志 + 截图 + 存档哈希 |
| V5 | 三火种十年（M9/M13） | 3271 / 1024² | 无干预 4,000 tick（10 年）；中途倍速 10× | 三处命运可解释地不同；实测倍率如实显示；`bench` 四口径齐全 | 长跑报告 + JSON |
| V6 | 内容量产抽检（C2） | 3271 / 1024² | 300 物种、10,000 规则全量加载；跑 2,000 tick | `validate` 通过；`ai_evals_per_tick` 在预算内；无未读字段 | 校验报告 + bench |

**demo 规则**：每个 V 里程碑一个可运行脚本（种子 + 命令序列 + 期望事件/指标 JSON）；改了架构或内容后 demo 必须重跑；demo 通过才允许更新里程碑状态（00 §6 验收五问 + 14 §11 DoD 保留）。

### 6.5 对 14 章的 SA 修改建议

- **SA-39（14 §1）**：分层表增 L0 属性测试、L0' 快照测试、L8 混沌/fuzz、L9 内容校验门（§6.1）。
- **SA-40（14 §2）**：三组场景模板增加「由关系规则/物种自动生成骨架」；第一处分歧保留。
- **SA-41（14 §5）**：确定性回归增双实例逐 tick、阶段 checksum、LOD 切换顺序、跨 `data_hash` 应失败（§6.3）。
- **SA-42（14 §6）**：长跑增「观察者一致性」（一直观察 vs 从未观察摘要一致）与 LOD 提升/降级一致性（GAP-13）；半程读档与家谱保留。
- **SA-43（14 §7）**：截图回归保留 72 张；增渲染 LOD 档位与「切换图层/渲染 LOD 不改模拟哈希」。
- **SA-44（14 §8）**：故障注入扩充：预留泄漏、LOD 提升丢身份、流场过期/缓存键缺项、RNG 计数器未入档、迭代中结构修改、确定性破坏（乱序/浮点/`HashMap` 迭代）、存档段缺失；混沌：随机命令流 + 随机地形编辑（§6.1 L8）。
- **SA-45（14 §9/§10）**：覆盖门槛增「内容质量门」（§6.2）；CI 增 `validate-content`、属性测试、bench 回归、demo 剧本冒烟。
- **SA-46（14 新增「demo 验证清单」节）**：§6.4。

---

## 7. 对 02/05/09/13/14 章的逐节修改建议汇总（SA-01…SA-46）

> 用法：R1 融合时按 SA 编号逐条落笔；每条在蓝图里写成「改什么 / 为什么（带锚点）/ 被否方案与重访条件」。优先级：P0 = 影响架构或确定性，P1 = 影响规模与性能，P2 = 打磨。

### 7.1 02 技术栈与架构（SA-01…SA-09，均 P0/P1）

| SA | 章节 | 改什么 | 为什么（锚点） | 被否/代价 | 优先级 |
|---|---|---|---|---|---|
| SA-01 | §1.2 | Bevy 版本以锁定为准；补被否方案最强论据与重访条件 | rim-rs 已用 0.19；C-24 | 自研 wgpu 控制力强但 UI/输入全自写 | P1 |
| SA-02 | §2 | 依赖图改职责表；删 `wb_render → wb_save`；`wb_render` 子 crate 拆分标 `[待验证]` | C-06/C-07；rim-rs 整 app 用法 | 拆 `wb_render` 失败则并入 `wb_app` | P0 |
| SA-03 | §3.1 | 增 ECS 候选对照（bevy_ecs/hecs/shipyard/Arch/specs）与三层混合裁决、重访触发条件 | G01/G04；SS14 反身提醒 | 通用 ECS 的调度/变更检测需自研替代 | P0 |
| SA-04 | §3.2+附录 | 类型登记簿 + `SystemId` 总表；内部 `Handle{idx,gen}` 与永久 ID 双轨 | C-07/C-08；02 §3.3 | 登记簿维护成本 | P0 |
| SA-05 | §3.3/§3.5.1 | Roster/Fauna 改整数/定点；补 `MythState/altitude/wound/nest/goal/heading` 登记；需求尺度统一 | C-02/C-10；05 §1.2 | 全定点开发慢（方案 B 可渐进） | P0 |
| SA-06 | §4 | 9 步改 8 阶段（对齐 12）+ 发布为 I/O；补分频注册表、时间轮、预算状态机、延迟结构修改、rtsim 离屏层 | 12 §1；C-06/C-11/C-13；G02/G14 | 事件驱动宏观层只用于 rtsim | P0 |
| SA-07 | §5 | 写死 A/B 确定性口径、浮点白名单、salt 计数器、跨平台声明 | C-02/C-09；G03/G16 | 只做 A 则跨平台只逻辑一致 | P0 |
| SA-08 | §7 | RON 增继承/抽象/标签/变体、延迟解析、未读字段审计、`schema_version`、`data_hash`；关系表按 tag 展开 | GAP-04；SS14/rim-rs/CDDA/Neighborly | 继承编译器要自写（约 1–2 周） | P1 |
| SA-09 | §9 | ADR 索引增补 7 条（三层混合、rtsim、分频注册表、预算状态机、确定性 A/B、内容继承、路径请求调度） | 本文 §1–§4 | — | P1 |

### 7.2 05 生物与神话生物 AI（SA-10…SA-20）

| SA | 章节 | 改什么 | 为什么（锚点） | 被否/代价 | 优先级 |
|---|---|---|---|---|---|
| SA-10 | §0/§1 | 四档 LOD 与调度频率写进统一循环；关注度只看模拟状态；候选索引+事件唤醒 | 13 §4.1；rim-rs 相机 LOD 反例 | 镜头驱动会破坏铁律 1 | P0 |
| SA-11 | §1.2 | `Fauna` 字段登记；`Intent` 增 `priority_class/deadline`；Q12/千分比；`MythState` 旁表 | C-02/C-07 | — | P0 |
| SA-12 | §2 | 分区批量 `Cue`；听觉传播用排序容器/固定数组；`BeliefStore` 有界 ≤32 | 05 §2.2；06 风险 | 有界会遗忘旧目标（用 `last_cell` 兜底） | P1 |
| SA-13 | §3.5 | 用 §3.1 选型矩阵替换/扩充；GOAP 不用、HTN 仅可选、LifeEvent 用于宏观层 | G07/GAP-08；42 份摘要无 GOAP 案例 | 放弃多步自动规划 | P1 |
| SA-14 | §3.3/§3.4 | 补 `priority_class`、抢占来源、失败退避/黑名单、决策节流、事件唤醒 | 13 §5；rim-rs/WorldBox 调研 | — | P1 |
| SA-15 | §4 | 关系表改 tag 规则 + 稀疏展开 + 自动三组测试骨架；`When` 扩展 | GAP-02；05 §4.2 | 展开表需缓存与校验 | P0 |
| SA-16 | §5 | boids/转向定点查表；与 09 路径请求/降级梯对接；`danger` 来自影响图/障碍 | C-02；09 §5 | 定点转向略失真（视觉可接受） | P1 |
| SA-17 | §6 | 六个神话状态机给 RON schema；`altitude` 与 `Layer` 关系写清；投放初值进数据 | GAP-05；铁律 7 | 表格→数据有一次性迁移成本 | P1 |
| SA-18 | 新增节 | 群体/小队/派系 AI（§3.5） | KeeperRL/GoblinCamp | 小队决策低频可能反应慢（用事件唤醒补） | P2 |
| SA-19 | 新增节 | 行为模板与内容量产（§3.6）+ 校验门 | GAP-02/04 | — | P1 |
| SA-20 | §7 | 动画快照按 LOD 裁剪；`intent_target` 只给观察器 | 05 §7.4 | — | P2 |

### 7.3 09 寻路与空间索引（SA-21…SA-30）

| SA | 章节 | 改什么 | 为什么（锚点） | 被否/代价 | 优先级 |
|---|---|---|---|---|---|
| SA-21 | §1.2 | 常量表补路径预算/分片/请求上限/重试/黑名单/流场缓存/位图 | §4.9 | — | P1 |
| SA-22 | §2 | CSR+覆盖层保留；补每块存在位图、每格占用、重建阈值、内存估算、输出排序 | ALIEN 分层索引；§4.1 | 位图多占约 96 KiB/1024² | P1 |
| SA-23 | §3 | `Profile` 增 `door/dig/clearance/fly_min_alt/Burrow`；多 Z 稀疏层；层切换走 `Transfer` | CDDA 21 层反面；GAP-09 | 洞穴/浮岛延后到 M10 | P1 |
| SA-24 | §4 | 三查询保留；补 `Unknown` 去向与 `can_contact` 每步复核 | 09 §4 | — | P1 |
| SA-25 | §5 | A* 增 `poll` 分帧/取消；堆选型实测；失败降级梯 | Veloren `astar.rs:101,158` | 分帧增加状态管理 | P0 |
| SA-26 | §6/§7 | 流场发布式只读 `Arc`；分层补 raycast 快路径与粗路线缓存 | Mindustry 正反例；G08 | 不可变发布带来一次拷贝/Arc 开销 | P0 |
| SA-27 | §8 | 三类失效源分离（`Blockers` 不入修订号）；缓存键/校验/LRU 保留 | 09 §8；Mindustry | — | P1 |
| SA-28 | §9 | `KnownGrid` 与 05 `Belief` 同步字段写入 05；知识更新事件 | 09 §9；铁律 4 | 个人知识内存随聚落增长（用位图） | P1 |
| SA-29 | 新增节 | 路径请求调度与降级梯；影响图适用范围 | GAP-09；§4.9/§4.10 | 影响图不用于寻路 | P1 |
| SA-30 | §10/§11 | 预算表补 2048² 与内存；JPS 结论；增 3 条测试 | §4.3/§4.11 | — | P2 |

### 7.4 13 性能工程与基准（SA-31…SA-38）

| SA | 章节 | 改什么 | 为什么（锚点） | 被否/代价 | 优先级 |
|---|---|---|---|---|---|
| SA-31 | §1.3 | 加内容档 C0/C1/C2 与过程指标；改「抽象乡民」口径 | C-16/C-19；GAP-13 | 指标多，报告需扩展 | P0 |
| SA-32 | §1.4 | 阶段预算对齐 8 阶段；规划内拆分路径/效用子预算 | 12 §1；§5.1 | 子预算为初始值，M13 修订 | P1 |
| SA-33 | §4/§5 | 三档离屏 + 四档 LOD；分频注册表；时间轮与预算状态机 | C-11；G14；§1.3/§2.5 | — | P0 |
| SA-34 | §6 | 补 4 叉堆/桶队列实测、发布式只读副本、`SymbolId`、位压缩、`Scratch`、位图；引用 prototype-results | §5.2–§5.4；§5.8 | — | P1 |
| SA-35 | §7 | 渲染预算保留；渲染 LOD ≠ 模拟 LOD；不重复 10 章 | 铁律 1 | — | P2 |
| SA-36 | §8 | 基准命令/JSON 字段扩展；Rust 基线表回填位 | §5.6/§5.8 | 原型数字不能当验收 | P1 |
| SA-37 | §11/§12 | 坑清单增补 9 条；回归门槛加 `unknown_rate`/`rules_evaluated_per_tick` | 各项目避坑；13 §11 | — | P1 |
| SA-38 | 新增节 | 实体与内存预算表（每人/每动物/每规则/索引/缓存） | §4.1/§4.11；13 §6.5 | 估算值 M13 按实测修订 | P2 |

### 7.5 14 测试与验证策略（SA-39…SA-46）

| SA | 章节 | 改什么 | 为什么（锚点） | 被否/代价 | 优先级 |
|---|---|---|---|---|---|
| SA-39 | §1 | 增 L0 属性、L0' 快照、L8 混沌、L9 内容校验门 | §6.1；GAP-15 | 属性测试耗时需控制样本量 | P0 |
| SA-40 | §2 | 三组场景由关系规则/物种自动生成骨架 | GAP-02/15；14 §9 种子 | — | P1 |
| SA-41 | §5 | 增双实例逐 tick、阶段 checksum、LOD 顺序、跨 `data_hash` 应失败 | Alice `determinism_tests.cpp:95-119`；GAP-13 | — | P0 |
| SA-42 | §6 | 长跑增观察者一致性与 LOD 提升/降级一致性 | GAP-13；13 §4.3 | 长跑时间增加（每 400 步审计保留） | P1 |
| SA-43 | §7 | 增渲染 LOD 档位截图；图层/渲染 LOD 不改模拟哈希 | 14 §7 保留 | 截图基线数量增加 | P2 |
| SA-44 | §8 | 故障注入扩充 7 类 + 混沌（随机命令流/随机地形编辑） | §6.1 L8 | 混沌失败需保留种子与最近检查点 | P1 |
| SA-45 | §9/§10 | 覆盖门槛加内容质量门；CI 增 `validate-content`、属性测试、bench 回归、demo 冒烟 | §6.2；GAP-15 | CI 时间增长（用子集+nightly 全量） | P1 |
| SA-46 | 新增节 | demo 验证清单 V1–V6 | GAP-18；§6.4 | — | P1 |

---

## 8. 开放问题（建议主进程裁决或追加到 INBOX）

| # | 问题 | 现状/冲突 | 建议裁决 | 影响 |
|---|---|---|---|---|
| Q-01 | 确定性是否在 M13 前升到方案 B（全定点/查表）？ | C-02：02 §5 声称整数，实际 04/05/06 有 f32 | 先 A；把 B 拆成 M13 可选任务，并在 00 写浮点白名单 | 02/04/05/06/12 |
| Q-02 | 「抽象乡民」是否保留？ | 铁律 2 vs 01 P2 压力模式 vs 13 默认档 | 默认档改「具名个体+统计群体」；抽象人口仅压力模式且 HUD 标注、可确定性展开 | 01/13/14 |
| Q-03 | 模拟 LOD 的「热点」是否只由 13 §4.1 六条决定？ | 单机上帝视角需要「玩家正在看的聚落」高保真，但镜头不得改模拟 | 由**模拟状态**决定；若玩家想聚焦某聚落，用显式「神力：关注」命令（进命令日志）而非镜头 | 02/13 |
| Q-04 | Bevy 版本与 `wb_render` 拆分 | 0.18（草案）vs 0.19（rim-rs）vs **0.20.1（ext-research-sim-foundations §1.3 实核）**；`bevy_render/bevy_sprite` 仍传递依赖 `bevy_ecs/bevy_app` | 锁 0.20.1；「禁止依赖 Bevy」的边界写成 `wb_core/wb_data/wb_path/wb_world/wb_sim/wb_save/wb_headless` 六个 crate，`wb_render` 可依赖 `bevy` 子 crate（内部不直接用总门面）；拆分失败即并入 `wb_app` | 02 |
| Q-05 | `Table` 删除用「不搬移+压实」还是「末槽填洞」？ | 02 §3.3 写末槽填洞；本文建议不搬移+阶段 8 压实 | 由原型/基准定；两者都要求外部引用永久 ID | 02/05/09 |
| Q-06 | 路径请求预算与每实体在途上限初始值？ | 09 §10 只给总预算 1.0 ms | 初值 §4.9，M13 按实测修订 | 09/13 |
| Q-07 | 分区连通分量用「懒重算」还是并查集增量？ | KeeperRL 增量强但复杂；09 现为缓存 | 先懒重算（32×32 小分区）；若实测热点再换增量 | 09 |
| Q-08 | 是否需要 HTN（将领/工程队）？ | SS14 有，但本游戏目标多单步 | P2 可选；M3–M9 不做 | 05 |
| Q-09 | 多 Z 层（洞穴/浮岛）的层规则与内存？ | 09 §3.3 写 M10 前按 03 补 | M10 前用每块可选层位图+稀疏数组；不预分配全图 | 03/09 |
| Q-10 | 内容档 C1/C2 的物种/规则数与性能预算？ | GAP-02 给 300–500 物种、万级规则 | 先定 C0（40/1k）与 C2（300/10k）两档验收，C1 过渡 | 01/04/05/13 |
| Q-11 | 关系表按 tag 展开后是否入档？ | 展开表是派生数据 | 不落盘（由 `data_hash` 重建）；只落盘 `data_hash` | 02/12 |
| Q-12 | 流场缓存上限与 `Arc` 发布的内存？ | 09 只写 256² ≤8 ms | 8 场上限（≈2.6 MB），M13 实测调 | 09/13 |
| Q-13 | 原型实测（prototype-results）由谁回填到 13 §1.5 与本文？ | 原型进行中 | R1 融合前由主进程合入 `prototype-results.md`，R1 以实测替换「待回填」 | 13 |

---

## 9. 附录

### 9.1 核心数据结构索引（本文定义/引用的）

| 结构 | 位置 | 用途 | 备注 |
|---|---|---|---|
| `Handle{idx,gen}` / `PermId(u64)` | §2.1 | 内部句柄 / 对外永久 ID | 双轨 |
| `Table<T>`（alive 位+free 栈+压实） | §2.1 | 分域列式表骨架 | `[设计]` |
| `Roster` / `SideTable<T>` | §2.2 | 热列 SoA / 稀有组件旁表 | 字段以登记簿为准 |
| `SpatialIndex` / `BlockPresence` | §4.1 | 8×8 CSR+覆盖层 / 每块存在位图 | 09 §2 扩展 |
| `FreqSpec` / `Stagger` / `TimeWheel` / `TimedCmd` | §1.3 | 分频注册表 / 时间轮 | `[设计]` |
| `Budgeted` / `BudgetCfg` / `Resumable` | §1.3 | 跨 tick 预算状态机 | 仿 SS14 |
| `Needs` / `Memory` / `Mood` / `Intent` / `BeliefStore` | §3.3 | AI 状态 | 05/06 对齐 |
| `Job` / `Reservation` | §3.4 | 工单与预留 | 07 对齐 |
| `GroupAgent` / `Squad` / `MythFsm`(RON) | §3.5/§3.6 | 群体/小队/神话 | `[设计]` |
| `Profile`（扩展） | §4.8 | 交通能力 | 09 §3.1 扩展 |
| `AStarJob` / `Poll` / `PathQueue` / `PathReq` | §4.2/§4.9 | 分帧 A* / 请求调度 | `[设计]` |

### 9.2 证据锚点索引（按项目，均来自已核对报告）

- **06-rim-rs**：`crates/rimworld_sim/src/think.rs:222-575`（ThinkTree 解释器）、`288-314,645-662`（PrioritySorter）、`crates/rimworld_sim/src/work.rs:57-173`（WorkSettings/优先级公式）、`211-233,562-569`（每候选 A* 反例）、`crates/rimworld_sim/src/reservation.rs:48-348`（预留三件套）、`crates/rimworld_sim/src/sim.rs:729-882`（tick 顺序）、`1356-1460`（哈希错峰）、`3475-3723`（think_for 重建候选）、`crates/rimworld_sim/src/camera.rs:30-42,72-89`（相机 LOD 反例）、`crates/rimworld_sim/src/path.rs:218-266,332-420`（4 叉堆 A*）、`crates/rimworld_sim/src/region.rs:152-224,442-475`（12×12 Regions/Portal）、`crates/rimworld_app/src/main.rs:106-153,235-241`（Bevy 0.19 固定步）、`crates/rimworld_sim/src/sim/save.rs:40-124`（存档/指纹反例）、`crates/rimworld_sim/Cargo.toml:9-14`（无 Bevy 依赖）。
- **14-space-station-14**：`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533,562`、`EntityManager.Components.cs:2698`、`EntityManager.cs:441`（Dirty）、`EntitySystemManager.cs:244`（拓扑排序）、`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620,682,700`、`Content.Shared/CCVar/CCVars.Atmos.cs:123,129`（15 TPS/3 ms 预算）、`AtmosphereSystem.LINDA.cs:11,117`（顺序无关）、`Content.Server/NPC/HTN/HTNPlanJob.cs:39`、`HTNSystem.cs:26,178,342`（HTN 4 ms/128 配额）、`Content.Server/Power/Pow3r/PowerState.cs:26,84`（世代 ID）。
- **16-veloren**：`rtsim/src/lib.rs:56-65,162-209,314-336`（rtsim 表/规则绑定）、`rtsim/src/data/actor.rs:43`（Loaded/Simulated）、`rtsim/src/rule/npc_ai/mod.rs:97,111-190`（(seed+tick)%10、累计 dt）、`rtsim/src/ai/mod.rs:150,177-408,764`（Action 组合子）、`common/src/astar.rs:101,158`（分帧 A*）、`common/src/slowjob.rs:48`、`server/src/rtsim/tick.rs:521-537,653-670`（提升/降级）、`common/src/region.rs:51,74`（RegionMap）、`rtsim/src/data/mod.rs:37`（版本不符清空反例）。
- **12-mindustry**：`annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60-430,663-826`、`EntityIO.java:47-123`（revision JSON 迁移）、`core/src/mindustry/ai/Pathfinder.java:82,284-355,610-640`（流场 12 ms 预算/发布）、`ControlPathfinder.java:88,1130-1212`（HPA*+raycast）、`:126-130,1205-1210`（后台写反例）、`core/src/mindustry/entities/EntityGroup.java:46-145,258-327`、`core/src/mindustry/world/Tile.java:240-299,609-705`、`core/src/mindustry/entities/comp/BuildingComp.java:655-672`（sleep）、`core/src/mindustry/core/NetClient.java:630-633`（同步随机种子≠确定性）。
- **13-widelands**：`src/commands/cmd_queue.h:28-46`、`cmd_queue.cc:73-129`（65536 桶时间轮）、`src/logic/game.h:67-107`、`gamehost.cc:2105-2180`（SyncWrapper 32 段 MD5）、`src/economy/request.cc:282-350`、`flag.cc:282-320`（优先级公式/18 s 黑名单）、`src/economy/economy.cc:127-220,1370-1390`（延迟分裂 200 ms）、`src/logic/map_objects/bob.h:77-211`（任务栈+signal）、`routeastar.h:30-197,102-169`（节点内嵌状态/多源 A*）、`regression_test.py:169-378`（无头回归）、`src/logic/game.cc:878-881`（存档依赖帧率反例）。
- **18-cataclysm-dda**：`src/map_scale_constants.h:11-51`（12×12×11×21）、`src/submap.h:62-92,291-295`（uniform 懒分配）、`src/level_cache.h:30-197`（每层 ~1.5 MiB）、`src/map_cache.cpp:82-377`、`src/lightmap.cpp:864-865,1227-1359`（光源缓冲/衰减）、`src/active_item_cache.h:53-100`、`src/generic_factory.h:139-584`（数据工厂）、`src/flexbuffer_json.cpp:249-285`（未读字段审计）、`src/overmap.cpp:1559-1658`（离屏代理物化）、`horde_entity.h:18-45`。
- **19-citybound**：`cb_time/src/actors/mod.rs:58-67`（sleepers 二分插入）、`cb_simulation/src/transport/microtraffic/mod.rs:19-105,248-465,743-799`（车道值数组/IDM/错峰）、`cb_simulation/src/transport/pathfinding/mod.rs:13-265`（landmark 路由）、`cb_planning/src/lib.rs:489-568`（纯函数规划差分）、`cb_util/src/random.rs:42-44`（thread_rng 反例）。
- **23-thrive**：`src/general/base_stage/WorldSimulation.cs:36,183-233,374-388,447-486,822-893`（固定步/禁 Create/CommandBuffer）、`src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37,675-702`（生成时间槽）、`src/auto-evo/AutoEvoRun.cs:72-89,587-702`（后台 5–20 ms/步）、`src/microbe_stage/MicrobeBenchmark.cs:19-44`（游戏内基准）。
- **02-gaia-maker**：`src/planet/mod.rs:118-151`（Planet/advance）、`src/planet/sim.rs:11-76`（Sim 工作区）、`src/planet/heat_transfer.rs:53-102`、`water.rs:74-112`（双缓冲 swap）、`src/manage_planet.rs:79,160-245`（FixedUpdate 自门控反例）、`src/planet/civ_energy.rs:114-303`（能源矩阵）。
- **01-ashfolk**：`src/workers/simulation-worker-api.ts:20-25`、`src/simulation/simulation.ts:45-46,578-659`（Worker 契约/墙钟 0.25 s/每批≤40）、`src/world/cell-set.ts:1-87`（活跃集 retain）、`src/simulation/frame-builder.ts:28-125`（行位图增量）、`src/generation/generation-fingerprint.ts:45-111`（生成指纹）、`src/simulation/society/work-planner.ts:38`（权重表）、`src/simulation/agents/land-areas.ts:56`、`navigation.ts`（两级寻路）、`docs/plan.md:48-79,80-101,126-148,685-694`（自述痛点/不做清单）。
- **07-keeperrl**：`time_queue.h:35-76`（整数时间队列）、`model.cpp:143-163`（五阶段）、`monster_ai.cpp:1224-1262`（效用行为栈）、`task_map.cpp:64-123`（惰性任务池）、`sectors.cpp:38-135,198-209`（增量扇区）、`shortest_path.cpp:283-300`（误差启发式）、`village_behaviour.cpp:73-256`、`village_control.cpp:413-462`（触发器生态）、`main.cpp:354`（全局 Random 反例）。
- **08-dwarfcorp**：`TaskManagement/Task.cs:9-55`、`Act.cs:20-70`、`CreatureAI.cs:673-693`（Task+Act）、`Tools/Planning/AStarPlanner.cs:343,713-719`（加权 A*）、`PlanService.cs:73-109`（2 线程池）、`World/Voxels/VoxelData.cs:12-41`（5 字节位打包）、`ChunkManager.cs:178`（后台 GPU 反例）、`WorldTime.cs:71`（ElapsedGameTime.Milliseconds 反例）。
- **09-goblin-camp**：`Include/Goblin/Task/Job.hpp:45-160`、`Source/Task/JobManager.cpp:172-249,376-518`、`KuhnMunkres.cpp:19-147`（有界匈牙利匹配）、`Include/Goblin/Mechanism/Squad.hpp:31-101`（小队订单轮转）、`Source/Mechanism/Faction.cpp:203-318`（派系目标机）、`Source/Util/Game.cpp:1079-1347`（25 Hz 分层）、`Source/Entity/NPC.cpp:655-1654`（巨型状态机反例）。
- **10-project-porcupine**：`JobQueue.cs:47-153`（三路分流/先删后判反例）、`TimeManager.cs:19-37,175-250`（5 相位/10 桶慢更）、`Inventory.cs:102-164`（120 s TTL 软预留）。
- **17-project-alice**：`src/gamestate/system_state.cpp:4937-5570,5592-5627`（固定顺序 tick/三 checksum）、`5274-5413`（交错月更）、`src/economy/demographics.cpp:2113-2137`（块并行）、`tests/determinism_tests.cpp:95-119`（双实例逐 tick）、`src/headless_run.hpp:62-116`（无头仿真）。
- **24-alien**：`source/Engine/Impl/Kernels/GarbageCollectorKernels.cuh:29-64`、`GarbageCollectorKernels.cu:15-57,186-322`（指针数组/整堆压缩）、`EngineConstants.h:21`（tick%3/%6/%100）、`ObjectGrid.cuh`、`OccupancyGrid.cuh`、`DensityGrid.cuh`（分层空间索引）、`CudaNumberGenerator.cuh:114-130`（随机不可复现反例）。
- **20-powder-toy**：`src/SimulationConfig.h:10-41`（CELL=4 双网格）、`src/simulation/Particle.h:5-22`、`Simulation.h:38-84`（56 B 粒子/空闲链表/pmap）、`Simulation.cpp:2292-2409`（七阶段）、`tpt-rand.cpp:10-24`（RNG 入快照）、`Fft.cpp:102-251`（延迟一帧的异步）。
- **27-neighborly**：`src/neighborly/systems.py:782-835`（LifeEventSystem）、`life_event.py:223-348,389-441`（概率公式/考虑项）、`defs/definition_compiler.py:26-118`（extends/variants/tags）、`components/relationship.py:20-328`（有向关系）、`plugins/default_events.py:408-417,619-629,696-706`（无冷却高频反例）。
- **22-sands-of-rust**：`shaders/compute.frag:46-122`（四相位步进网格）、`src/rules.rs:14-118`（BCA 规则）；**02-gaia-maker 深挖**：`DEEP_DIVE_bevy_ecs_patterns.md`（11 模式+反模式）。

### 9.3 与草案/审查的对应（便于 R1 对照）

- 本文 §1 对应 02 §1–§5、§9 与 00-baseline-review C-02/C-06/C-07/C-08/C-09/C-11/C-13/C-16/C-24。
- 本文 §2 对应 02 §3.3/§3.5.1、13 §4/§6.5、C-07/C-19。
- 本文 §3 对应 05 §1–§7 与 GAP-02/04/05/08/09；对应 CONFLICT_PRESCAN G07/G10/G14/C19/C20。
- 本文 §4 对应 09 §1–§11 与 GAP-09；对应 G08/G14/C21/C22。
- 本文 §5 对应 13 §1–§12 与 GAP-13；对应 G14/G16/C08/C11/C12/C27。
- 本文 §6 对应 14 §1–§11 与 GAP-15/18；对应 G22/C14/C15/C24。
- 本文未展开、留给其他研究稿的：世界生成/气候（03/04，T01/T02/T03）、渲染/美术（10/25/26，T19）、存档格式与迁移（12，T12）、文明/经济（08，T08/T09）、联机/LLM（T14/T17）。

### 9.4 与 ext-research-sim-foundations / 主进程裁决的交叉核对（R1 合并用）

| 事项 | 本文原稿 | 外部核对结果 | 处理 |
|---|---|---|---|
| Bevy 版本 | 写「以锁定为准（0.18→0.19）」 | ext-research-sim-foundations §1.3 实核 2026-12-17 最新稳定为 **0.20.1（2026-10-28）**；`bevy_render/bevy_sprite` 仍传递依赖 `bevy_ecs/bevy_app` | 已改 SA-01/Q-04；禁止依赖 Bevy 的边界写成 `wb_core/wb_data/wb_path/wb_world/wb_sim/wb_save/wb_headless` 六个 crate |
| ECS 备选 | 仅列 hecs 为否 | §2.6：若必须 ECS，首选 `hecs 0.11.4` 且只用于在场实体子域；重访触发条件三条 | 已改 §1.1 候选表与 SA-03 |
| 浮点确定性 | A/B 口径 + 浮点白名单 | §6.4：std 超越函数「Unspecified precision」逐项有据；建议 Q16.16/Q8.8 按量纲选、`libm 0.2.16` 钉版本、禁 `-C target-cpu=native`、`world_hash` 只哈希整数/定点列 | 已补 §1.4；B 方案升级为「全定点/查表 + 可选 libm」 |
| 寻路库 | 仅自研 | §4.4：`pathfinding 4.17` 仅 dev-dependency 对拍；`kuhn_munkres` 低频指派；JPS/hierarchical_pathfinding 不采用 | 已补 §4.3/§4.5 |
| 空间索引 | CSR + 覆盖层 | §5.1/§5.2：`rstar 0.14` 只作非均匀对象二级索引（可选）；`kiddo` 离线；`spatial/bvh/quadtree` 不采用 | 已补 §4.1 |
| 序列化 | 原型 `save.rs` 用 bincode 对照 | §1.3：bincode 3.0.0 墓碑版、2.x 起无人维护 | 已补 §5.8：`wb_save` 不得引入 bincode，用自研容器 + `zstd`/`lz4_flex` + `blake3`（备选 `postcard`） |
| 基准/测试库 | criterion/proptest/insta | §1.2/§9.3：criterion 0.8.2、divan 0.1.21、iai-callgrind、proptest 1.12.0、insta 1.49.0、dhat、memory-stats、tracing + tracing-chrome | 已补 §5.6/§6.1 |
| 主进程裁决 A-02 | 未提元素层 | 稀疏元素覆盖层 `wb_world::elem`（4 B/格、仅活跃 32×32 块），火/水以 04 章为权威，经三接口交互 | 已补 §1.2 crate 表 |
| 主进程裁决 A-03 | 未提速度换算 | 1 格=4 m、10 tick/s：每 tick 移动 1 格 = 40 m/s；扩散/移动须按 `p = v(m/s)/40` 换算（04 火蔓延为范本） | R1 在 09/05 的移动速度与「每 tick 一步」表述中补换算依据；本文 `Profile` 的 `walk/swim/fly` 用「格/tick」时必须注明对应 m/s（§4.8） |

> 说明：ext-research-sim-foundations 与本文结论方向一致（自研 SoA + Table、rayon 仅阶段 2/3/4、自研 A*/流场/CSR、同线程跨帧状态机、整数/定点裁决）；R1 合并时以该文 §1.2 选型总表为准更新版本号，本文只保留「与 05/09/13/14 接口相关」的裁决。

### 9.5 变更记录

- v1.1（2026-12-17）：交叉核对 `ext-research-sim-foundations.md`（Bevy 0.20.1、hecs 备选、libm/查表、rstar 二级索引、pathfinding 对拍、bincode 墓碑、工具库版本）与主进程裁决 A-02/A-03；补 §9.4。
- v1（2026-12-17）：首版；基于 43 项目 SUMMARY/ESSENCE/DEEP_DIVE、CONFLICT_PRESCAN、00-baseline-review、草案 00/02/05/09/13/14 与 prototype/sim-core 已落地模块（实测未出）；产出 SA-01…SA-46 与开放问题 Q-01…Q-13。
