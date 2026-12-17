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

### 1.4 确定性策略与 CONFLICT-02 裁决

**问题**：02 §5/03 §3.1/06 §3.2 声称「裁决用整数/定点」，但 04 火蔓延用 `powf(1.5)`、05 转向用 `cos/sin/normalized`，`Roster`/`Fauna` 的坐标、需求、健康是 `f32` 且进入裁决与 `world_hash`（00-baseline-review C-02）。

**裁决建议（二选一，建议 A 基线 + B 渐进）**：

| 方案 | 内容 | 代价 | 适用 |
|---|---|---|---|
| **A（基线，立即写入 02 §5/12 D1）** | 正式限定：**「逐字节一致」= 同一构建 × 同一平台 × 同一线程数 × 同一 `data_hash` × 同一命令序列**；跨平台/跨编译器只承诺「逻辑一致」（同 tick 同裁决序列，数值允许末位差）；`world_hash` 用规范化整数序列化后哈希，不含裸 `f32` 位模式（`f32` 先量化到千分位/定点再入哈希） | 跨平台存档/回放不保证逐字节；CI 只在一台参考机上做哈希基线 | M0–M12；与 12 现有 `replay --compare-threads 1,8` 一致（同机） |
| **B（M13 选项，渐进）** | 裁决链路全整数/定点：坐标 = 格 + 子格定点（如 `sub_x: u8` 1/256 格）；需求/分数 = 千分比或 Q12（`i32`，4096=1.0）；`powf/exp` → 预计算表（1024 项）＋线性插值；`sin/cos` → Q12 查表；`sqrt` → `isqrt`；`f32` 白名单仅限视图插值/相机/动画相位 | 首版开发慢、换算 bug 多；表需版本化进 `data_hash` | 若出现跨平台联机/跨平台回放需求，或 M13 压测发现 f32→定点无性能损失时 |

**浮点白名单（写进 00 总纲「唯一浮点白名单」）**：`wb_sim`/`wb_path`/`wb_world` 的**裁决与哈希路径**禁止 `f32/f64` 的 `powf/exp/ln/sin/cos/sqrt/normalized` 与比较；允许：① `wb_app`/`wb_render` 的插值、相机、动画；② `wb_sim` 输出快照中给视图的 `pos_f32` 派生量（由整数状态计算，不入 `world_hash`）。CI 用 `clippy::disallowed_methods` 或 `rg` 白名单扫描（12 已用 `#![deny(clippy::disallowed_methods)]` 禁 `HashMap::iter`）。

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

- **SA-01（02 §1.2）**：Bevy 版本按锁定时的最新稳定版写（rim-rs 已用 0.19，`crates/rimworld_app/src/main.rs:106-153`；00-baseline-review C-24）；增补「被否方案最强论据（Bevy ECS 做模拟/自研 wgpu）＋重访触发条件」。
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

