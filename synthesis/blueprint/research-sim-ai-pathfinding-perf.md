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
| `hecs` | 轻量、无调度器 | 同样 archetype 迭代序；无内置变更检测；生态小 | 否 |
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
| `wb_world` | `WorldMap`/`Chunk`、生成管线、编辑与 `revision`、`PassGrid` 实现、环境场（火/水/气候） | `wb_core`、`wb_data`、`wb_path` | `wb_sim`、`bevy_*` |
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

