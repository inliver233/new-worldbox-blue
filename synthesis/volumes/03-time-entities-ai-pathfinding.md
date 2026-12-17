# 第 03 册：时间、实体、AI 与寻路

## 本册导读

本册回应《新世界盒》最核心的一条工程主线：**世界怎样随时间推进、千级具名个体怎样被表示与决策、移动与查询怎样在 4 ms 单步预算内既确定又可扩展**。它融合专题 05（模拟循环、系统调度与时间抽象）、专题 06（智能体 AI 与工作调度）、专题 07（寻路、空间索引与影响图），并吸收专题 04（架构范式）、10（演化与 LOD）、12（存档与确定性）中与时间/实体/寻路相关的裁决。

阅读顺序建议：先读 §1（时间与调度骨架，所有系统都挂在它上面）与 §2（LOD 分区，决定谁在什么时候被算）；§3–§4 是实体和个体心智的数据模型；§5–§7 是 AI 与工作/小队；§8 是寻路与空间索引；§9 是预算与验收；最后看“自研落地清单”与“本册决策记录建议”。全册与 `CONFLICT_ADJUDICATION.md` 的 C-01…C-04、D-02/D-03/D-06/D-09/D-10、A-03 保持一致；凡未达成裁决或仅有单例证据的设计均显式标 `[设计]`/`[低置信]`。

统一用词遵循 `TERMINOLOGY_GLOSSARY.md`：逻辑刻（tick）与渲染帧分离；帧预算、时间轮、分频更新、错峰、LOD（模拟 LOD/渲染 LOD 必须加限定词）、工作（Job）/任务（Task）/预留（Reservation）、思考树（只读选择器）/行为树（局部动作序列）、流场（寻路方向场）与影响图（AI 打分场）不得混用。

**契约权威（R0 v0.3.1）**：本册的字段/元素层（§1.2–1.4）、`SystemId`/阶段/分频/时间轮、crate 依赖、存档段号与预算数字一律以 `synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1（2026-12-18，M-09 批量裁决勘误）** 为唯一权威，行内用 `〔R0:C-0x/…〕` 引用；与旧稿、`PERF_BUDGET.md` §3.3 九行映射或 `DECISIONS-BASELINE.md` §4 旧索引冲突处，以 R0 v0.3.1 为准。本册不重定义字段偏移、`SystemId` 数值、crate 依赖方向、存档段号与阶段预算。

---

## 执行摘要（≤800 字）

1. **时间**：内核采用单线程固定 10 Hz（10 tick/s、100 ms/刻；1 年=400 tick、1 季=100 tick、账期月=40 tick；`DAY_TICKS=240` 仅相位/光照）的确定性推进；“双时钟”把墙钟（表现、输入、笔刷）与世界钟（逻辑刻）分开，倍速=每帧多跑整数个逻辑刻，绝不放大 dt；8 阶段固定管线（命令→环境→感知→规划→裁决→移动→周期→事件，发布为 I/O 子步）；一切慢系统进**分频注册表**（周期+哈希/取模相位+阶段），一切延迟工作进**4096 桶时间轮**（到期 tick，同刻 `(category, serial)` 稳定序，可取消/合并），重系统用**固定工作量切片 + 游标续跑**（墙钟毫秒仅作验收目标/降级触发/遥测，不决定单步结果）。自动存档、哈希采样、冷却都按 tick 计时。

2. **LOD 与离屏**：模拟 LOD 只由**持久模拟状态分区**（`Loaded/Settled/Periphery/Background` 或 L0–L3）决定，镜头只影响渲染 LOD，不得改变规则档位；L0 完整个体、L1 简化代理、L2 统计群体（单位/GroupAgent，保留成员永久 ID 可展开）、L3 rtsim 表；切换带迟滞、身份跨档不变（持久 ID），提升/降级走“流入/流出/补算”三闸门；跳帧必须累计 dt 并用与 dt 无关的离散概率；积分补结必须与逐步精算等价否则不得启用。

3. **实体**：显式 SoA 列 + 世代槽位 `Handle{idx,gen}` + 永久 `PermId(u64)` 双轨；热列 + 稀有旁表；增删只经 `spawn_deferred / kill_entity` 唯一入口，迭代中不改结构；活跃集 + 脏标记驱动遍历。

4. **AI 分层**（C-01）：可见个体（≤约 2,000）= 效用/权重选择（Q12 定点）+ 纯数据 Job（阶段枚举）+ 按 JobKind 分桶 driver + 声明式预留三件套；宏观/离屏 = 注册式人生事件（否决算术平均、≥0.5 阈值、加权抽 1，补冷却/互斥/候选索引/`parent_event_id`）；仅英雄/将领等关键个体可选 HTN（4 ms 队列、≤128/tick）；行为树只作局部动作序列壳；思考树是只读选择器；**GOAP 零实现**。工作供给与领取解耦，先匹配后移除，有界匹配 ≤20 匈牙利/代价堆，预留按 `(owner, job_id)` 释放；行为扩展走 I-01 B 数据 DSL，权重表走 I-02 B0（`weights.ron`，无新 crate、`wb_script` 保留不建）。

5. **寻路**（D-06）：8×8 空间桶 CSR + 覆盖层 + 32×32 块存在位图 + 每格占用表；32×32 分区连通分量 + Portal 粗图；局部 A* `poll`（每片 64 扩展，预算 384、硬上限 2048，`Found/No/Unknown` 三态严格分离）；共享目标反向流场（`Arc` 发布式只读、`FLOW_CACHE_MAX=8`）；`PathQueue` 4 优先级桶（1.0 ms/tick P95 峰值上限/硬守卫，常规 0.20–0.40 ms 摊销）、每实体在途 ≤1、失败降级梯；三类失效源（`Chunk.rev`、`Blockers.hash`、`RouteKnowledge.v`）分离；影响图只做打分与 12 方向 steering，不进寻路代价；脚本层只接收只读 `Observation`、只产出白名单 `Intent`（D-09/C-04），不进每 tick 热路径。

**首要行动**：以 `CONTRACTS-R0.md` v0.3.1 为契约基线，先立 `wb_core`（Tick/Handle/PermId/derive_seed/stream/FreqSpec）与 `wb_path`（PassGrid/空间桶/AStar/poll/FlowField/PathQueue）契约，再落 `AgentFacts → Selector → Job → Driver → Reservation` 五件套与调试面（think_trail、任务账目守恒、BlockedReason、path_bench）。

---

## 1. 时间模型：单线程固定 10 Hz 确定性内核

### 1.1 总原则与冻结常量

**结论**：时间模型只有一个世界时间货币——逻辑刻 `Tick(u64)`；墙钟只属于表现层。内核单线程独占 `World`，阶段顺序写死并启动期校验；倍速只增加每帧执行的逻辑刻数；并行只允许在阶段 2/3/4 内部做“只读输入 → 分区/分块私有缓冲 → 固定序合并”。

冻结常量（权威：`〔R0:C-02/§2.1〕`、`〔R0:C-04/TIME-01..03〕`、`〔R0:C-01/K-07〕`；裁决 DR-05、A-03；专题 05 关键参数表）：

| 常量 | 值 | 说明 |
|---|---:|---|
| `TICK_HZ` | 10 | 1× 时 10 刻/秒，`dt = 100 ms`（`〔R0:C-04/TIME-01〕`） |
| `YEAR_TICKS` | 400 | 1 年 = 400 tick（40 s）；年度结算 `YEAR_LEDGER`（`〔R0:C-02/SYS-0075〕`） |
| `SEASON_TICKS` | 100 | 1 季 = 100 tick（`〔R0:C-02/SYS-0074〕`；`CLIMATE` 季节边界只在 100 tick） |
| `MONTH_TICKS` | 40 | 账期月 = 40 tick（月结/经济与政权 `ECONOMY`/`REALM` 周期 40，`〔R0:C-02/SYS-0068/0069〕`） |
| `DAY_TICKS` | 240 | 仅相位/光照/HUD 日（不参与规则年历，不要求整除 400） |
| `SPEEDS` | `[1,2,4,8,16]` | 倍速档；100× 仅“尽力”并如实显示实测倍率（`〔R0:C-04/TIME-02〕`） |
| `MAX_TICKS_PER_ADVANCE` | 40 | 单次 advance 批上限（防雪崩；与 R0 周期无关，属调度批参数） |
| `MAX_WALL_MS_PER_ADVANCE` | 250 | 单次推进墙钟切片上限 |
| `BACKLOG_CLAMP` | 1 tick | 余量最多留 1 刻，丢弃多余欠账并计入 `achieved_speed` |
| 格尺度换算 | 1 格 = 4 m | 10 tick/s 下“每刻 1 格”= 40 m/s；一切速度/扩散门用 `p = v(m/s)/40`（A-03；`〔R0:C-01/K-07〕`） |
| 热层/元素层 | 16 B/格；4 B/格 | 热层 `TerrainBase` 12 字段 16 B（`〔R0:C-01/H-01..H-12、K-04〕`）；元素层 `ElemChunk` 4 B/格仅活跃 32×32 块（`〔R0:C-01/W-02〕`） |

锚点：`01-ashfolk:src/simulation/tick.ts:1-3`、`01-ashfolk:src/simulation/simulation.ts:45-46,578-659`（`TICK_SECONDS=0.1`、`SIMULATION_SPEEDS`、`MAXIMUM_REAL_SECONDS=0.25`、`MAXIMUM_TICKS_PER_ADVANCE=40`）；`06-rim-rs:crates/rimworld_app/src/main.rs:147-152,235-241`（固定步内多跑 tick）；`06-rim-rs:crates/rimworld_sim/src/sim.rs:82-88`（`TICKS_PER_SECOND=60` 对照）；`14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:91,140,213`（`MaxQueuedTicks=5`、固定累加器）。

### 1.2 双时钟与倍速推进（P1 伪代码）

```rust
pub const TICK_MS: u32 = 100;
pub const MAX_TICKS_PER_ADVANCE: u32 = 40;
pub const MAX_WALL_MS_PER_ADVANCE: u32 = 250;

pub fn advance(sim: &mut Sim, wall_ms: u32, cmds: &[ScheduledOp]) -> AdvanceReport {
    let mut wall_left = wall_ms.min(MAX_WALL_MS_PER_ADVANCE);
    let mut ran = 0u32;
    for seg in split_by_command_times(cmds, sim.wall_clock_ms, wall_left) {
        for c in seg.cmds { sim.apply_command(c); }      // 校验失败仅告警入日志
        if sim.paused { continue; }                        // 暂停只停世界钟
        sim.wall_tasks.run(seg.ms);                        // 墙钟：笔刷/水位/延时 UI 任务
        sim.tick_backlog_ns += seg.ms as u64 * TICK_MS as u64 * 1_000_000 * sim.speed as u64;
        while sim.tick_backlog_ns >= TICK_MS as u64 * 1_000_000
            && ran < MAX_TICKS_PER_ADVANCE
            && sim.wall_spent_ms() < MAX_WALL_MS_PER_ADVANCE {
            sim.step(); ran += 1;
            sim.tick_backlog_ns -= TICK_MS as u64 * 1_000_000;
        }
    }
    let cap = TICK_MS as u64 * 1_000_000 * BACKLOG_CLAMP as u64;
    if sim.tick_backlog_ns > cap { sim.tick_backlog_ns = cap; sim.dropped_backlog += 1; }
    AdvanceReport { ticks: ran, achieved_speed: ran as f32 / (wall_ms as f32 / 1000.0) }
}
```

要点：`speed` 只乘进 `tick_backlog`；`dt` 永远等于 100 ms；`achieved_speed` 如实上报（HUD 显示“实际倍率/已降档”）。倍速切换、暂停、单步本身也是带时间戳的命令，进命令日志与回放，但不改变 `(tick, 命令)` 流。命令队列按 `seq` 去重、按 `epoch` 作废，非法命令不崩溃、只告警。锚点：`01-ashfolk:src/simulation/simulation.ts:578-659`；`13-widelands:src/commands/cmd_queue.h:53-73`（同类命令定序）；`06-rim-rs:crates/rimworld_sim/src/sim.rs:654-682`（`Sim::apply(Command)` 先校验）。

**版本 A/B/C 权衡**：A=多跑 tick（采纳，`06-rim-rs`/`01-ashfolk`/`14-space-station-14`）；B=放大 dt（`23-thrive` 的 `WorldTimeScale`、`16-veloren` 的 `TimeScale`、`12-mindustry` 的可变 delta）——只允许纯表现，规则层会改变概率门、寻路阈值、计时器速率；C=跳时间（`03-worlds`、`35-dfhack` `timestream`）——仅宏观层可选且须补偿所有倒计时，微层绝不跳期。`12-mindustry` 定义了 `EntityGroup.fixedUpdate` 却全仓未调用（`EntityGroup.java:101-145`），说明“可变 delta + 事后补固定步”不如第一天就固定步。

### 1.3 八阶段固定管线与阶段预算

按 `〔R0:C-02/STAGE-01..08〕` 固定 **8 个模拟阶段** + **1 个 `Publish` I/O 子步**（`〔R0:C-02/STAGE-IO〕`，不是第 9 个模拟阶段）；旧草案/旧 PB §3.3 的 9 行“9 阶段/9 步”表述已废弃（`〔R0:§0〕` 禁用旧编号）。阶段枚举/名称逐字取 R0（`Phase::Command/Environment/Perception/Planning/Adjudicate/Move/Cycle/Event`）；`FreqSpec.phase_in_step` 只取 `1..=8`。每阶段声明 `reads/writes/budget_ms/due()`，DEBUG 断言越权写列；并列按 `OrderKey { tick, phase, priority, id }` 全序稳定（`〔R0:C-03/ID-04〕`），同优先级按 `(priority, kind_rank, target_id, actor_id)` 破平。

| # | 阶段（R0） | 并行 | 写法/允许工作 | 1024² 常规 / 峰值（ms） | 允许的延迟工作 |
|---:|---|---|---|---|---|
| 1 | `Phase::Command` | 否（按 `seq`） | 命令去重/epoch 作废、时间轮 `pop_due`、神力/编辑命令 | 0.02 / 0.05 | 神力、读档校验、暂停/变速；`SCRIPT` 为保留端口（未启用） |
| 2 | `Phase::Environment`（2a+2b） | 按 32×32 块（rayon，各写各的脏格） | 2a 火/水/气候/天气/灾害/植被/积分/风场；2b 元素与粗格空气/热场；非活跃块积分 | 0.55 / 1.10（2a 0.30/0.60；2b 0.25/0.50） | 火/水/气候切片、元素/空气/热场、流场构建切片（固定工作量） |
| 3 | `Phase::Perception` | 按分区（默认 16，只读→分区缓冲） | 空间桶/视线/听觉/事件线索 → `Cue/Observation`；Belief 更新 | 0.40 / 0.70 | 线索生成、消息投递、听觉有界 Dijkstra |
| 4 | `Phase::Planning` | 按分区（只读→分区缓冲） | 效用/Job 选择、转向、路径请求消费（预算内） | 0.50 / 0.80（4u 0.20/0.30 + 4p 0.30/0.50） | 效用打分、`PathQueue` 预算消费、HTN ≤128/tick、`JOB_CLAIM` |
| 5 | `Phase::Adjudicate` | 否（`OrderKey` 全序串行） | 可行性/冲突/抢占/目标占用检查 | 0.15 / 0.25 | 可行性 `can_*` 校验、冲突消解、抢占 |
| 6 | `Phase::Move` | 否（串行） | 位置、`custody::transfer`、工单执行、战斗/死亡事务、`DeferredOps` 应用 | 0.25 / 0.40 | 移动提交、`COMBAT`、`JOB_EXEC`、`kill_entity`、`SPAWN` |
| 7 | `Phase::Cycle` | 否（内部可按分区/聚落并行） | 分频系统（生态 4/植被 10/家庭 8/聚落 16/经济与政权 40/季节 100/年 400 等） | 0.20 / 0.30 | 家庭/聚落/经济/政权/文化/信仰/战争/rtsim/LifeEvent |
| 8 | `Phase::Event` + `Publish` I/O 子步 | 否 | 事实归档、编年史、统计、`HASH`、快照差量编码；末尾 `Publish`（只发脏 ID/三缓冲） | 0.10 / 0.15 + I/O 0.15 / 0.25 | 事件归档、差量编码、`AUTO_SAVE`（时间轮）、`PUBLISH` |
| — | **合计**（`STG-SUM`） | — | 常规 2.32 ms（留约 1.68 ms 余量）/ 峰值 4.00 ms（=单步 P95 上限，P99 ≤8 ms） | **2.32 / 4.00** | — |

（阶段预算数字权威为 `〔R0:C-04/STG-1..STG-8、STG-4U、STG-4P、STG-PUB、STG-SUM〕`，状态 `[设计冻结]` 非实测；`〔R0:C-04/GATE-09〕` 以 `wb_headless bench` 实测为验收。全图 CA 1024² 1.79 ms（EV-P01）/2048² 7.74 ms（EV-P02）**禁止作为常态**（`〔R0:C-04/§4.2.1、ENV-06〕`）；超预算按 `DEG-01..07` 降级（`〔R0:C-04/§4.2.3〕`），不得静默丢步。）

### 1.4 分频注册表（解决周期散落）

**结论**：任何 `tick % N == 0` 不得散落在代码里；全部集中在 `wb_data/freq.ron`（逻辑路径唯一；`〔R0:C-02/§2.3〕`），形状按 R0 `FreqSpec`（含 `variant`、`stagger: Hash(u32 salt)`、`phase_in_step: 1..=8`、`budget_key`）；加载期校验 `(sys, variant)` 唯一、`phase` 与 `〔R0:C-02/§2.2〕` 归属阶段一致、`budget` 指向 `〔R0:C-04/BUD-*〕`；`freq.ron` 进 `data_hash`；`due()` 与逐 tick 串行结果一致（`〔R0:C-02/FREQ〕`）。

```rust
// wb_core/src/sys.rs（形状按 〔R0:C-02/§2.3〕）
pub struct SystemId(pub u16);      // 全表见 〔R0:C-02/§2.2〕；0x0000 保留非法，核心 0x0001..=0x7FFF，Mod 0x8000..=0xFFFF
pub struct FreqSpec {
    pub sys: SystemId, pub variant: u8, pub period: u32,   // period=0 保留给事件驱动/不周期
    pub stagger: Stagger, pub phase_in_step: u8, pub budget_key: &'static str,
}
pub enum Stagger { None, IdMod, Hash(u32) }                 // Hash 的 u32 为固定 salt 标签
#[inline] pub fn due(spec: &FreqSpec, tick: Tick, entity: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 { return true; }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => entity % p,
        Stagger::Hash(s) => splitmix64(seed ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (s as u64)) % p,
    };
    tick.0 % p == off
}
```

初始注册表（与 `〔R0:C-02/§2.2 SYS-*〕`、`〔R0:C-02/§2.3〕` 一致；`SystemId` 数值只取 R0，不得自造，补登走 R0 §5.3 CONTRACT-CHANGE）：

| 系统（`SystemId` 常量，R0 编号） | 周期（tick） | 错峰 | 阶段 | 预算键/依据 |
|---|---:|---|---|---|
| 移动/保管/战斗/工单执行（`MOVE` 0x0050、`CUSTODY` 0x0051、`COMBAT` 0x0052、`JOB_EXEC` 0x0053） | 1 | — | 6 | `BUD-MOVE`；旧 `BATTLE` 已拆为 `COMBAT`（阶段 6）+`WAR`（阶段 7，0x006B），无 `BATTLE` 单号 |
| 火/水（`FIRE` 0x0010、`WATER` 0x0011） | 1 | — | 2（2a） | `BUD-ENV-A`；仅活跃块 |
| 元素/空气/热（`ELEM` 0x0012、`AIR` 0x0013、`HEAT` 0x0014） | 1（活跃）/4（全图低频） | Hash/IdMod | 2（2b） | `BUD-ENV-B`；一致性见 `〔R0:C-02/SYS-0012..0014〕` |
| 风场/天气（`WIND` 0x008B 周期 8 Hash；`WEATHER` 0x0015 周期 8/40） | 8 / 40 | Hash/None | 2（2a） | `BUD-ENV-A`；天气子帽 ≤0.13 ms（`〔R0:C-04/ENV-01〕`） |
| 气候/季节（`CLIMATE` 0x0017、`SEASON` 0x0074） | 100 | None | 2（2a，名义）/7 | `BUD-ENV-A`/`BUD-CYC`；季节边界只在 100 tick |
| 非活跃块积分（`INTEGRATE` 0x0018） | 8 | Hash（块坐标错相） | 2（2a） | `BUD-ENV-A`；**默认关（`enabled=false`）**；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`（同函数固定工作量分帧）；`catch_up` 等价测试（D12-08）（〔R0:C-02/SYS-0018、C-04/GATE-04〕） |
| 感知（`PERCEPTION` 0x0020，variant 0/1/2） | 2 / 3 / 4（默认 3） | Hash(0x50455243) | 3 | `BUD-PER`；按物种 `think_rate` 选档 |
| 消息/流言（`COMMUNICATION` 0x0021 周期 4；`RUMOR` 0x008F 周期 10 Hash） | 4 / 10 | Hash | 3 / 7 | `BUD-PER`/`BUD-CYC` |
| 规划/转向/路径/HTN/领活（`PLANNING` 0x0030、`STEER` 0x0031、`PATH` 0x0032、`HTN` 0x0033、`JOB_CLAIM` 0x0034、`PATH_TIE` 0x008E） | 1–4（按 LOD）/ 1 / 4(IdMod) | Hash/IdMod/None | 4 | `BUD-PLAN`/`BUD-PATH`；`PATH` 每请求单片 64 扩展；`HTN` 4 ms 队列 ≤128/tick；`PATH_TIE` 仅在稳定全序仍需哈希平局时使用 |
| 需求/情绪/关系/生育（`NEEDS` 0x0063、`MOOD` 0x0093、`RELATION` 0x0092、`REPRO` 0x0094） | 4 / 8 / 40 / 40 | IdMod | 7 | `BUD-CYC`；`NEEDS` 4、`MOOD` 8、`RELATION` 40、`REPRO` 40 |
| 生态/植被/采食（`ECOLOGY` 0x0060、`VEGETATION` 0x0061、`GRAZE` 0x0062） | 4 / 10 / 10 | IdMod(chunk/实体) | 7 | `BUD-CYC`；`16-veloren:server/src/sys/terrain.rs:329-352` 对照 |
| 家庭/聚落/工单巡检/贸易/领土（`FAMILY` 0x0064、`SETTLEMENT` 0x0065、`JOB_CYCLE` 0x0066、`TRADE` 0x0067、`TERRITORY` 0x006C） | 8 / 16 / 16 / 16 / 16 | IdMod(household/settlement) | 7 | `BUD-CYC`；`17-project-alice` 交错月更对照 |
| 经济/政权/外交/战争/文化/信仰/条约/加入/税/火种/末日（`ECONOMY` 0x0068、`REALM` 0x0069、`DIPLOMACY` 0x006A、`WAR` 0x006B、`CULTURE` 0x006D、`FAITH` 0x006E、`TREATY` 0x006F、`REALM_JOIN` 0x0070、`TAX` 0x0071、`IGNITE` 0x008C、`DOOM` 0x0091） | 40 | IdMod(realm/faith/household) | 7 | `BUD-CYC`；账期月 40 tick |
| rtsim 离屏（`RTSIM` 0x0072）/ 人生事件（`LIFE_EVENT` 0x0073）/ 迁徙（`MIGRATION` 0x0077） | 10 Hash / 100 / 100 Hash | Hash/None | 7 | `BUD-CYC`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,111-190` |
| 年账本/Auto-Evo（`YEAR_LEDGER` 0x0075 周期 400；`EVO` 0x0076 周期 400 默认关） | 400 | None/Hash(区域,代) | 7 | `BUD-CYC`；`EVO` 默认关闭，开启须入档 PRNG 子流与 `data_hash` |
| 归档/哈希/发布/自动存档（`EVENT` 0x0080、`FACT_ARCHIVE` 0x0081、`HASH` 0x0086 周期 50＝`StateHash`；全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`、`PUBLISH` 0x0088 周期 1、`AUTO_SAVE` 0x0078 周期 400 固定游戏时间） | 1/50/400 | None | 8 | `BUD-EVT`/`BUD-PUB`；`AUTO_SAVE` 只排进固定游戏时间时间轮（`〔R0:C-02/SYS-0078、SYS-0086〕`） |
| 统计面板/调试（`STATS` 0x0085、`DIAGNOSTIC` 0x008A） | 25 帧（仅视图） | — | 仅视图/调试 | `BUD-VIEW`；不取模拟随机、不进 `world_hash` |

**哈希 vs 取模**：`IdMod` 对顺序发放的稳定 ID（household/settlement/realm/chunk_index）均匀且更便宜；`Hash(salt)` 用于按物种 `think_rate`、感知/规划、非活跃块积分等需与 ID 奇偶解耦的场景；`Stagger::None` 仅用于每 tick 系统与全局季节/年切换（phase=0）。两者都要在 `freq.ron` 写明并计入 `data_hash`；相位分组存储按 `(period, phase)` 紧凑布局——原型实测（EV-P15【实测】：100 万条 0.103 ms/tick vs 桶索引 3.09 ms，约 30×；`〔R0:C-02/§2.3〕`）——**分频实体应按相位桶连续存放或周期性重排，禁止“原槽位 SoA + 到期桶下标列表”**。

### 1.5 4096 桶时间轮（`〔R0:C-02/WHEEL-01〕`）

**结论**：所有延迟工作（工单超时、冷却结束、消息过期、路径重试、生长事件、自动存档、剧情定时）统一为可序列化 `ScheduledOp`，按到期 tick 排入时间轮：**`WHEEL_BUCKETS = 4096`**（2¹²；1 桶 = 1 tick，覆盖 4096 tick = 10.24 游戏年；`〔R0:C-02/WHEEL-01、R0-DEC-11〕` 冻结；旧稿其他桶数口径一律作废）；超出窗口的进溢出表 `BTreeMap<u64, Vec<ScheduledOp>>`（或最小堆），随 `now` 推进迁回；桶内按 `(due_tick, category, serial)` 全序；`serial` 单调并入档；到期项在阶段 1 `Command` 的 `pop_due` 取出（`〔R0:C-02/STAGE-01〕`）。**桶数组不单独存档**：读档后由段 16C `world_state` 的 `ScheduledOp` 列表按 `due_tick % 4096` 重建（`〔R0:C-03/SAVE-16〕`）；`WHEEL_BUCKETS` 变更须走契约变更并升 `data_hash`。

```rust
pub const WHEEL_BUCKETS: usize = 4096;
pub struct TimeWheel { buckets: Vec<Vec<ScheduledOp>>, overflow: BTreeMap<u64, Vec<ScheduledOp>>, next_serial: u64 }
pub struct ScheduledOp { pub due_tick: Tick, pub category: u8, pub serial: u64, pub kind: TimedKind }
impl TimeWheel {
    pub fn schedule(&mut self, due_tick: Tick, category: u8, kind: TimedKind) -> CmdId { /* due < now+4096 入桶，否则 overflow；serial 单调并入档 */ }
    pub fn cancel(&mut self, id: CmdId) { /* 置墓碑 (due_tick, serial → cancelled)，到期跳过 */ }
    pub fn pop_due(&mut self, now: Tick, out: &mut Vec<ScheduledOp>) {
        // 1) 每 tick 把 overflow 中 due_tick < now+4096 的项迁入对应桶
        // 2) 取 buckets[now % 4096]，按 (due_tick, category, serial) 排序后弹出 due_tick <= now 的项
        // 3) 读档入口 rebuild_from(Vec<ScheduledOp>)：逐项按 due_tick % 4096 入桶/溢出表，重建 next_serial
    }
}
```

设计要点：① 桶内项按 `(due_tick, category, serial)` 排序，避免同槽“未来项”被提前弹出；② 取消用 `(due_tick, serial)` 代号的墓碑集合，等待自然过期，不做 O(n) 删除；③ 同键合并（如经济请求重排只认最新 `timerid`，`13-widelands:src/economy/economy.cc:1370-1375`）用“取消旧 + 排新”；④ 自动存档必须是排进时间轮的固定世界刻命令（`AUTO_SAVE` `SYS-0078`，默认每 400 tick），不能按墙钟或帧触发。锚点：`13-widelands:src/commands/cmd_queue.h:28-73`（65536 桶 + 旧全局堆瓶颈注释）、`cmd_queue.cc:73-129`；`07-keeperrl:time_queue.h:49-74`（按行动时刻分桶，玩家优先）；`19-citybound:cb_time/src/actors/mod.rs:58-67`（`sleepers` 二分插入）；反例 `13-widelands:src/logic/game.cc:883-886`（自动保存时机依赖 fps）。

### 1.6 毫秒预算跨帧续跑

**结论**：重且不可拆的工作只能是**同一模拟线程内的跨 tick 可续状态机**：保存游标，每 tick 取时间预算切片，下 tick 续跑；**规则相关的切片必须按固定工作量（节点数/瓦片数/实体数）而非墙钟决定**，墙钟预算只用于“何时暂停”，不得改变“在哪个 tick 完成”（否则不同机器结果分叉）。

```rust
pub struct Budgeted { pub cursor: u32, pub state: u8, pub started_tick: Tick }
pub struct BudgetCfg { pub slice_units: u32, pub slice_us: u32 }   // 例：slice_units=4096 节点 或 1 个 32×32 分区
pub trait Resumable { fn step_slice(&mut self, w: &mut World, b: &mut Budgeted, cfg: &BudgetCfg) -> SliceResult; }
pub enum SliceResult { Pending, Done, Cancelled }
```

范式来自 `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620,682,700`（15 TPS、`atmos.max_process_time=3ms`、每 30 瓦片查一次耗时、游标续跑）；`33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149`（每帧 4 ms + 8 国双停止）；`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,28,341`（流场 8 ms/60 Hz 分片）；`16-veloren:common/src/slowjob.rs:48`（`SlowJobPool`）。本项目按 `〔R0:R0-DEC-13〕`/`〔R0:C-04/§4〕`：墙钟毫秒仅作验收目标/降级触发/遥测，**逻辑调度一律用固定工作量**（活跃块数、元素格数、A* 扩展节点、评估次数、请求条数），墙钟不决定单步结果。流场构建按固定节点分片（如每 tick 固定 4096 节点；完成 tick 只由固定节点数决定）；分区重建以“整分区”为固定单位（1024 格 BFS 微秒级）；长路径按 `AStar::poll(block=64)` 扩展数分片；超出 `DEG-*` 阈值时写 `deferred/backlog` 计数，不静默丢。

### 1.7 暂停、倍速、单步、自动存档

| 语义 | 规则 | 锚点/反例 |
|---|---|---|
| 暂停 | 不推进 tick；墙钟任务是否暂停按任务类白名单（笔刷/相机/UI 继续；`world_tasks` 停）；暂停期间不改模拟 RNG、不触发模拟查询 | `15-ss14-docs:prediction-guide.md:433-505`（`NextUpdate += Interval`、`AutoPausedField`） |
| 倍速 | 每帧多跑整数 tick，批上限 40、墙钟上限 250 ms、余量钳到 1 刻；如实显示 `achieved_speed` | `01-ashfolk`、`04-songs-of-foss:game.lua:421-491`（`4^speed` 尝试 + 1/120 s 中止） |
| 单步 | 作为命令入队，执行 1 个 tick | — |
| 自动存档 | 时间轮定时事件（`AUTO_SAVE` `SYS-0078`，默认每 400 tick 固定游戏时间、无随机）；原子写 + 3 代备份 + 分段容器见 `〔R0:C-03/SAVE-00..22、SAVE-FOOTER〕` | 反例 `13-widelands:game.cc:883-886` |
| 周期计时 | 用绝对到期 tick（`NextTick = last + period`），不累加帧时间；暂停通过时间轴平移（暂停时长不计入世界钟） | `15-ss14-docs:prediction-guide.md:433-505`；反例 `08-dwarfcorp:WorldTime.cs:71` |

### 1.8 确定性契约（与第 12 册衔接；`〔R0:C-02/§2.4〕`）

- **`DetL1` 硬门禁**（D-02；旧称 L1；确定性分级统一写 `DetL1/DetL2/DetL3`，旧称 L1/L2/L3 仅作别名；`〔R0:C-04/GATE-03〕`）：同构建×同平台×同种子×同命令序列×同线程数×同 `data_hash` → 逐字节一致（每 50 tick `StateHash` 比对；全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`，`〔R0:C-02/SYS-0086〕`）；**1T vs 8T 同哈希**为 GATE-03 子门禁（GAP-P04）；跨平台只承诺“逻辑一致（同 tick 同裁决序列）”；`DetL2` 查表/自研数学为渐进方向；`DetL3` 全定点仅在锁步或跨平台哈希失败时对概率/坐标/弹道热点启用（`〔R0:C-02/§2.4 硬规则〕`）。
- **随机**：唯一派生入口 `derive_seed(seed, sys, entity, tick, salt: u64)` 与 `stream(seed, sys, entity, tick, salt)`（`〔R0:C-02/§2.4、HASH-01〕`）；**`salt` 是固定 `SaltTag` 标签，不是计数器**；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；删除“各系统 salt 计数器入档”；同一 `(sys, entity, tick)` 的多个独立调用点必须用不同 `SaltTag`；`entity` 用永久稳定 ID（`PermId`），批次动作用 0；新增 `SystemId` 只取 `〔R0:C-02/§2.2〕` 未用号并登记，不得自造。查询/预览不得推进模拟流（需要时用不同 `SaltTag` 或独立派生流）。
- **排序**：禁止 `HashMap`/`HashSet` 迭代序进入裁决；`FxHashMap` 仅按 key 查；输出按 `PermId` 升序/行列序后再裁决（`〔R0:C-02/§2.4 硬规则 ④〕`）。并行归约不用浮点求和；数值用整数或 Q12 定点（4096=1.0）；`f32/f64` 不得进裁决与 `world_hash`（GATE-14）。
- **时间相关确定性**：每块 `SimMode/last_tick/revision` 入段 10 `chunks_state`（`〔R0:C-03/SAVE-10〕`）；`tier` 随名册入段 7（`〔R0:C-03/SAVE-07〕`）；LOD 顺序无关测试（同种子“全图精算”与“热块+正常镜头移动”在同检查点哈希一致）对应 GATE-04/D12-08；`world_hash` 覆盖热层/已分配暖层/元素层持久部分/实体/事实，不含 `narrative_log`/派生缓存/UI（`〔R0:C-04/GATE-06〕`）。
- **StateHash**：形状 `StateHash { tick, world_hash: [u8; 32], parts: PartsHash }`（`〔R0:C-03/TYPE-17〕`）；每 50 tick 或批次后校验（`SYS-0086`）；失配须定位“首分歧 tick + 阶段 + 实体 + 双份状态/最近同步流”（`17-project-alice:system_state.cpp:5592-5627`；`13-widelands:game.h:67-107`、`gamehost.cc:2105-2180`）。

### 1.9 代表项目、决策与落地

- **代表项目**：`01-ashfolk`（10 Hz、5 档倍速、批 40、墙钟预算、活跃集 `cell-set.ts:1-87`）、`06-rim-rs`（固定步 + 多跑刻 + 哈希错峰）、`14-space-station-14`（固定累加器、帧预算状态机）、`13-widelands`（时间轮 + 同步流）、`16-veloren`（离屏 10 tick 错峰 + 累计 dt）、`04-songs-of-foss`（经度槽均摊）、`17-project-alice`（月更摊日）、`33-zhulu-rebuild`（双停止帧预算）。
- **版本 A/B/C 权衡**：见 §1.2、§1.8；裁决以 A（L1 确定性）为基线，L2/L3 渐进，决策/事件驱动仅用于 L3/rtsim 与可选宏层跳期（须做“跳过 vs 逐刻”等价测试，`35-dfhack:plugins/timestream.cpp:731-755`）。
- **落地清单**：① 冻结 `TimeConfig` 与 `wb_data/freq.ron`（形状/编号取 `〔R0:C-02/§2.3、§2.2〕`）；② 实现 P1 `advance` + 命令队列（`Command { seq, commit_tick, issuer, kind }`，`〔R0:C-03/TYPE-15〕`）；③ `FreqSpec/due` + `freq.ron` 加载校验；④ `TimeWheel(4096)` + `ScheduledOp` 枚举 + 段 16C 重建（`〔R0:C-02/WHEEL-01、C-03/SAVE-16〕`）；⑤ `Budgeted/Resumable` 基础设施（固定工作量完成条件）；⑥ 周期 StateHash（50 tick）+ 无头回放（`wb_headless replay --threads 1,8`）；⑦ 暂停/倍速/单步语义表与 HUD `achieved_speed`。
- **验收**（对应 `〔R0:C-04/GATE-03/05/09/15〕`）：同种子 2,000 刻两次哈希一致；`--threads 1` 与 `--threads 8` 哈希一致（GATE-03）；分批 1/2/5 发布哈希一致；`achieved_speed` 在高倍速如实下降；时间轮跨 10 年（4096 tick 窗口 + 溢出表）到期顺序正确、读档由 16C `ScheduledOp` 重建一致；暂停/恢复后定时器不齐发。

---

## 2. LOD 与离屏模拟：持久模拟状态分区

### 2.1 四档 LOD 与三档场

**结论**（C-03、D-02）：模拟 LOD 的档位由**持久模拟状态分区**决定（`Loaded / Settled / Periphery / Background`，对应 L0–L3），并随存档保存；**不得由渲染相机临时决定**。镜头/缩放只影响渲染 LOD 与快照同步范围。若玩家想聚焦某聚落，用显式“关注”命令进入命令日志，而不是靠镜头每帧偷改规则频率。

| 档 | 名称 | 谁处于此档（只看模拟状态） | 更新频率 | 行为保真 | 身份 |
|---|---|---|---|---|---|
| L0 | 完整个体 | 活跃块内个体（有具名 ID、船、战斗、火/洪水/熔岩、未完成工单、最近 8 tick 被编辑、巨兽）或被玩家命令/事件唤醒的个体 | 感知/规划每 1–2 tick；移动每 tick | 完整效用 + 小 FSM + 路径 + Belief | 永久 ID |
| L1 | 简化代理 | 非活跃块但有具名 ID 的居民/动物 | 每 4–10 tick（哈希错峰），期间用缓存意图/直线移动 | 简化效用（少量需求项、无逐候选 A*）+ 直线/局部避障 | 永久 ID |
| L2 | 统计群体（单位/GroupAgent） | 野生动物群/鱼群/兽群（GroupAgent：计数、质心、组成、成员永久 ID 列表可展开；默认档 20,000 统计群体单位按 `〔R0:C-04/TIER-02〕`） | 每 8–16 tick 或事件触发 | 群体扩散/迁移/被捕食；接触/受损时物化成员 | 成员永久 ID 保留 |
| L3 | rtsim 表 | 远处聚落级人口、商队、流言、资源丰度；压力档 2048² 的 200,000 抽象人口（AbstractCitizen，仅压力档，HUD 显式标注“抽象”，`〔R0:C-04/TIER-04〕`） | 每 10 tick 错峰 / 季节事件 / 无事件跳期（可选） | 事件规则 + 闭合积分 | 聚落 ID / 可确定性展开 |

场层同样分三档（与第 02 册活跃块规则对齐）：**活跃块**（火/水/元素/具名个体所在或最近编辑，精算每 tick 或每 2 tick）、**积分块**（`SimMode::Integrated { last_tick }`，闭合积分，每 8 tick 错相推进，恢复精细时补结）、**rtsim 表**（远离区域，季节/事件驱动）。原型实测 1024² 全图 CA 1.79 ms/tick（EV-P01）与 2048² 7.74 ms/tick（EV-P02）**禁止作为常态**（`〔R0:C-04/§4.2.1、ENV-06〕`）；2a 常规 0.30 ms / 峰值 0.60 ms，活跃块 >10%（≈100/1024）或 2a >0.60 ms 触发 `DEG-01`（脏块跳过→8T 并行→分帧），2048² 更迫使命中“活跃块精算 + 远区积分”（`prototype-results.md` 结果表条目 1–2；`〔R0:C-04/DEG-01〕`）。

**切换条件与迟滞**：`hot(chunk)` 由模拟状态计算（六条判定见草案 13 §4.1），进入 L0 需连续 2 次检查为热，退出需连续 4 次为冷；L2↔L1 按“群体进入活跃块/被攻击/被猎”；L3→L1/L0 在“聚落被激活/商队抵达/玩家命令/灾害”时触发。每次切换产生 `TierChanged` 事实并写入该实体的 `tier` 列（随名册入段 7，`〔R0:C-03/SAVE-07〕`）；每块 `SimMode/last_tick/revision` 入段 10 `chunks_state`（`〔R0:C-03/SAVE-10〕`）；档位由逻辑规则固定或存档保存，切换带迟滞（进 2 次热、退 4 次冷），回放/联机锁定同一档位序列（`〔R0:C-04/§4.7、D12-08〕`）。锚点：`16-veloren:rtsim/src/data/actor.rs:43`（`ActorId` 跨 Loaded/Simulated 保持）、`server/src/rtsim/tick.rs:521-537,653-670`（提升/降级）；`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42,72-89` 是反例（相机写 `update_rate`，同存档换窗口结果不同）；`03-worlds:Groups/CellGroup.cs:2265-2391` 是“自适应更新跨度”的正面公式但仅作宏观层参考。

### 2.2 提升/降级的“流入/流出/补算”三闸门

```text
降级 L0/L1 → L2/L3：
  1) 流出：把个体状态压缩为群体/聚落统计（计数、需求均值/分布、库存、伤病计数），成员永久 ID 保留在列表或可展开；
  2) 身份：PermId 不变；删除其活跃 Job/预留/路径请求并写 Event；空间桶移除；
  3) 守恒断言：人口/持有物/伤害账本 Before == After（失败 debug_assert! 并拒绝降级）。
升级 L2/L3 → L1/L0（catch_up）：
  1) 流入：从统计按确定性抽样展开个体（expand(seed, group_id, tick)），分配/复用永久 ID；
  2) 补算：以 last_tick..now 的离散事件批量结算（出生/死亡/受伤/被盗/抵达），用累计 dt 与离散概率；
  3) 写入空间桶与调度相位（相位由永久 ID 派生，不依赖顺序）。
```

反例与教训：`18-cataclysm-dda` 的尸潮代理进入现实气泡才物化（`horde_entity.h:18-45`、`overmap.cpp:1559-1658`），启示“跨层转移不设补偿闸门会导致数值凭空变化”；`16-veloren` 把未加载 NPC 常驻 ECS 的方案被否（内存/过滤不可控、ECS 无统一序列化）。本项目默认档（1024²/2,000 具名 + 20,000 统计群体（单位））不启用“抽象人口（AbstractCitizen）”，仅压力档（2048²/20,000 具名 + 200,000 抽象人口）启用且 HUD 显式标注、不进 `LifeArchive`（`〔R0:C-04/TIER-02/04〕`）。

### 2.3 累计 dt 与离散概率

跳帧/分频更新必须把“跳过期间的 dt”累计传入，否则行为速率变成 1/N：

```rust
// 离屏/慢系统：保存最近 N tick 的 dt 之和（或直接按 period*TICK_MS 传世界时间）
let simulated_dt = last_ticks.iter().sum();   // 单位：逻辑秒；N=period
fn discrete_chance(dt_ticks: u32, p_per_tick_q12: u32) -> u32 {
    // 与 dt 无关的每 tick 概率换算：p_dt = 1 - (1-p)^dt；小概率用 Q12 查表/整数近似
    // 规则层优先“固定概率表 + 按 dt 查表”，避免运行时 powf/expf 进裁决（D-02）
}
```

锚点：`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-190`（`SIMULATED_TICK_SKIP=10`、`VecDeque` 累计 10 tick 的 dt、`par_iter_mut`）；`16-veloren:rtsim/src/ai/mod.rs:89-96`（`discrete_chance`）；`06-rim-rs:crates/rimworld_sim/src/think.rs:358-392`（`ChancePerHour_Constant` 先记账再抽签、独立派生流不扰动主流）。规则：所有低频随机用 `derive_seed(entity, feature, time_bucket)`；同一 `IntentKind` 被放弃后的冷却进时间轮；失败也进冷却（避免每 tick 重试打爆）。

### 2.4 积分补结的等价性（D12-08）

- 任何积分（植被、湿度、饥饿、焦土恢复）必须是 `(authoritative_state_at_last_tick, last_tick, now_tick, chunk_params)` 的纯函数；必须与逐步精算在声明的误差界内等价，误差界入档为规则版本；否则**不得用积分代替精算**，改为“按预算分帧但每 tick 走同一函数”的延迟结算。
- 激活/休眠只允许影响“何时算”，不允许影响“算什么”；激活顺序不得改变随机抽取或 ID 分配（积分点随机用 `hash(seed, system, chunk_id, tick, salt)`）。
- 验收测试（`〔R0:C-04/GATE-04〕`）：同种子分别以“全图精算（所有块常热）”与“默认热块 + 正常镜头移动”跑 N tick，在同一检查点 `world_hash` 必须相等；存档持久化每块 `SimMode/last_tick`（段 10，`〔R0:C-03/SAVE-10〕`）后读档续跑等价；不可等价则停用积分，改同函数分帧延迟结算（`〔R0:C-02/§2.4 硬规则 ⑦〕`）。

### 2.5 边界与避坑

1. **镜头 LOD 进规则**：`06-rim-rs` 相机缩放直接写回每 pawn `update_rate`（1–5 vs 离屏 15），headless 测试默认 15 与带渲染运行不同；本项目禁止，渲染 LOD 另起一套档位且不改模拟哈希。
2. **未加载 NPC 常驻 ECS**：`16-veloren` 被否方案；未加载个体进 L3 表/统计，不入 ECS/热表。
3. **“一个图标代表两千人”的假数量**：统计群体（单位）必须持有成员永久 ID 列表或可确定性展开；压力档抽象人口必须 HUD 标注（`〔R0:C-04/TIER-04〕`）。
4. **同一目标同时被两套机制计时**：延迟进时间轮、周期进分频注册表、实体周期用绝对到期 tick，三者职责固定不重叠。
5. **LOD 切换不清理工作**：升级/降级必须释放/重建预留与路径请求、清理 `Destination`（站位行比 job 活得久），否则出现“幽灵预留”。

---

## 3. 实体表示与生命周期

### 3.1 三层混合：场层 + 实体层 + 视图层（D-03）

**结论**：内核**不用 ECS 当数据库**。场层（`wb_world`，分块 SoA 数组：地形/气候/火/水/占用位图）不是实体；实体层（`wb_sim`）是**分域列式表**（`Roster` 人、`Fauna` 动物、`Items`、`Jobs`、`BuildSites`、`Vessels`、`Sites`、`Squads`），每表为 SoA，稀有组件放旁表；视图层（`wb_app`/`wb_render`）的 Bevy ECS 只映射“当前档位可见实体”。裁决理由：ECS 收益来自“数百内容系统 × 万级原型 × 多人在场”（`14-space-station-14` 316 Server/776 Shared 系统、11,537 原型，但查询仍是组件字典枚举、2,233 个 `[Dependency]` 字段）；本作“万级规则”是**数据**不是**系统**。`06-rim-rs` 证明引擎无关内核 + 命令边界正确（`crates/rimworld_sim/Cargo.toml:9-14` 无 Bevy），`02-gaia-maker` 单 `Planet` + 阶段函数（`src/planet/mod.rs:118-151`）证明网格场用大资源成本低。

**与 R0 字段/元素层对齐（不重定义，只引用）**：每格权威定义见 `〔R0:C-01/H-01..H-12〕`——`TerrainBase` 12 字段（`biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner`）、零填充恰 16 B（`〔R0:C-01/K-04、INV-01〕`），唯一 owner 为 `wb_world::chunk`（`〔R0:C-01/K-05〕`）；`state` 位 1:0 火、3:2 冰、7:4 演替阶段（stage），是火/冰唯一权威（`〔R0:C-01/STATE-01..03〕`）；`flags` 不再承载火/冰（`〔R0:C-01/FLAG-00..07〕`）。暖层 `EcoDynamic` 为 64×64 懒分配、2 B/格基础（`grazed+recover`）＋可选第 3 字节 `aux` 默认不分配（`〔R0:C-01/W-01〕`）；元素层 `ElemChunk` 为 32×32 活跃块懒分配、持久 4 B/格（`kind u8 + aux u8 + temp_cx10 i16`，`temp_cx10` 为 0.1 °C 元素温度）＋瞬态 `moved [u64;16]` 不入每格预算（`〔R0:C-01/W-02、INV-07〕`），独立存段 18C（`〔R0:C-03/SAVE-18〕`）；派生层 `shadow` 重建、`river_flow` 删除（`〔R0:C-01/D-01..06〕`）。群系判定语义按 D-07「后者覆盖」（有序表最后匹配者生效，`rocky-wasteland` 必须首位，VR-10 主进程裁决）。

**crate 边界（`〔R0:C-03/§3.1〕`）**：活动 crate 13 个（`wb_core/wb_api/wb_data/wb_path/wb_world/wb_mod/wb_render/wb_sim/wb_save/wb_net/wb_narrative/wb_app/wb_headless`）＋保留名 1 个 `wb_script`（**不创建**，`〔R0:C-03/CRATE-06〕`）；`wb_sim` 不依赖 `bevy_*`/`wb_render`/`wb_save`/`wb_net`/`wb_script`/`wb_mod`/`wb_narrative`（`〔R0:C-03/CRATE-09〕`）；`wb_path` 只依赖 `wb_core+wb_api+wb_data`（`〔R0:C-03/CRATE-04〕`）；`wb_world` 不依赖 `wb_path`（`〔R0:C-03/CRATE-05〕`）；`wb_save` 经 `wb_api::SaveSectionProvider` 取段、不依赖 `wb_sim` 实现（`〔R0:C-03/CRATE-10、TYPE-20〕`）；无 `wb_engine` 独立 crate（装配在 `wb_app`）。

重访触发条件（写入 02 章）：① 独立模拟系统 >约 200 个且查询组合爆炸；② 需运行时热插拔系统/Mod 直接注册系统；③ 进入多人预测回滚需要按 tick 回滚组件集合。否则不引入 ECS；若必须 ECS，备选 `hecs 0.11.4` 仅用于在场实体子域，迭代按 `PermId` 升序（`〔R0:C-03/ID-04〕`）。

### 3.2 双轨句柄与 `Table<T>`

```rust
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct Handle { pub idx: u32, pub gen: u32 }   // 8 B，内部热引用
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct PermId(pub u64);                        // 对外永久 ID，0 保留，永不复用

pub struct Table<T> {
    slots: Vec<Slot<T>>,              // 列式：alive 位 + gen + data
    free: Vec<u32>,                   // 空闲槽栈（LIFO，确定）
    perm: Vec<u64>,                   // 槽 → 永久 ID
    id_to_slot: FxHashMap<u64, u32>,  // 仅按 key 查，不迭代
}
```

规则（`〔R0:C-03/ID-01..03〕`）：① 对外（事件、档案、存档引用、跨档/跨 LOD/跨模式）永远用 `PermId`（`〔R0:C-03/ID-01〕`）；对内热循环可用 `Handle{idx,gen}`（仅内部，**绝不入档/事件/命令/API/存档**，`〔R0:C-03/ID-03〕`）；槽位复用 `gen + 1`，旧句柄 `get()` 返回 `None`。② 热表**不搬移槽位**：删除只清 `alive` 并进 `free` 栈；`alive` 比例低于 50% 时在阶段 8 压实（重建 `id_to_slot` 与所有引用）。若坚持“末槽填洞”，必须同步 `id_to_slot`、空间桶、调度队列、脏标志，且外部引用只能是 `PermId`。③ 读档/回放必须能从永久 ID 重建 `id_to_slot` 与所有索引（禁止把数组下标当身份——`06-rim-rs` `sim/save.rs:8-10` 的 `DefId` 下标、`09-goblin-camp` 预设数组下标是反例）。锚点：`24-alien:Object::id` 由设备计数器发放且 GC 不变；`16-veloren:rtsim/src/data/actor.rs:43` `ActorId` 跨模式保持。

### 3.3 热列 SoA + 稀有旁表（可直接开工的字段草案）

```rust
pub struct Roster {                 // 人（名册）
    pub alive: BitSet, pub active: BitSet,      // 本 tick 需处理（LOD/唤醒）
    pub perm: Vec<u64>, pub gen: Vec<u32>,
    pub pos: Vec<Pos>,                          // Pos { x: u16, y: u16, layer: u8 } + 可选子格 u8
    pub need: Vec<[u16; 6]>,                    // 千分比 0..=1000：饥饿/体力/健康/安全/社交/温暖
    pub action: Vec<Action>,                    // #[repr(u8)] tag + u16 data
    pub intent: Vec<Intent>,                    // 见 §4.5
    pub job: Vec<Option<JobId>>,
    pub flags: Vec<u16>,                        // 夜间/武装/地下/… 位域
    pub mood: Vec<i16>,                         // base + ΣThought（缓存值）
    pub tier: Vec<u8>,                          // L0..L3 持久 LOD 档
    pub skills: Vec<[u16; 12]>,                 // 技能等级（或移入温层）
}
pub struct SideTable<T> { dense: Vec<T>, slot_to_dense: Vec<u32>, dense_to_slot: Vec<u32>, present: BitSet }
pub struct Rare { pub myth: SideTable<MythState>, pub belief: SideTable<BeliefStore>,
                  pub wound: SideTable<Wound>, pub inv: SideTable<Inventory>, pub pregnancy: SideTable<Pregnancy> }
```

热/温/冷分层（名册热列与冷页指针入段 7 `roster`，`〔R0:C-03/SAVE-07〕`；个人所知/信念入段 12 `beliefs`，`〔R0:C-03/SAVE-12〕`；容器/预留入段 9 `custody_reservations`，`〔R0:C-03/SAVE-09〕`；亲属/关系边入段 8 `kin_edges`，`〔R0:C-03/SAVE-08〕`）：热=每 tick 读写列（位置、需求、动作、意图、手持）；温=`BeliefStore/wound/pregnancy`（有上限、可淘汰）；冷=`LifeArchive`/个人史（分页 `Vec<Box<[Page]>>`，整页写档）。位压缩参考：`20-powder-toy` 56 B 定长 `Particle` + 空闲链表；`08-dwarfcorp` 16³ 体素 5 字节位打包；`12-mindustry` 读取 `PrototypeCache` 式差异字段；`17-project-alice` 的 DataContainer schema 生成 SoA。字符串驻留：模拟内禁止 `String`，用 `SymbolId(u32)`；事件用 `EventId + 参数枚举`，文本只在视图层生成。

### 3.4 生命周期唯一入口

```rust
// 出生/投放：进入 DeferredOps，由 `SPAWN`（SYS-008D，阶段 6 经 DeferredOps）在阶段 6 末/阶段 8 统一应用（〔R0:C-02/SYS-008D、SYS-0054〕）
pub struct DeferredOps { pub spawns: Vec<SpawnReq>, pub kills: Vec<PermId> }

pub fn kill_entity(w: &mut World, id: PermId, cause: DeathCause, ev: EventId) {
    let Some(slot) = w.lookup(id) else { debug_assert!(false); return; };
    w.settle_custody_on_death(slot, cause);          // 持有物走 custody::transfer → 地面/继承人/Consumed
    w.reservations.release_all(slot);                // 预留、Destination、Enroute
    w.spatial.remove(id);                             // 空间桶覆盖层
    w.schedule_deactivate(id);                        // 活跃集/分频到期项清位
    w.events.push(Event::Death { id, cause, tick: w.tick, cause_event: ev });
    w.table.free_slot(slot);                          // alive=0 → free 栈 → gen+1
}
```

规则（`〔R0:C-02/STAGE-01..08、SYS-0054、SYS-008D〕`）：① 死亡只有 `kill_entity` 一个入口（人/动物共用；`COMBAT` 0x0052 阶段 6 提交死亡事务）；② 迭代中禁止增删实体：阶段 3/4/6 只写 `DeferredOps`，阶段 6 末/阶段 8 按稳定 ID 排序应用（`DEFERRED` `SYS-0054`）；③ 死亡事务保证“一具尸体一次、一件物品一个去向”；④ 移除时级联释放他人对死者的预留（`06-rim-rs:reservation.rs:251-348`）并写事实；⑤ `spawn` 需确定性分配 `PermId`（单调计数器入档）与派生相位；⑥ 任何 `WorldMap::edit` 必须 bump `Chunk.revision` 并进 `EditLog`（见 §8.8）。

### 3.5 活跃集与脏传播

- 实体活跃集：`BitSet`（每槽 1 bit）+ 紧凑 `Vec<u32>`，`retain` 原地压缩（`01-ashfolk:src/world/cell-set.ts:1-87`）；每系统遍历“活跃 ∩ due(tick)”。
- 网格活跃集：`CellSet`（火/热/水/事件格），`retain` 压缩；`14-space-station-14` 的 `ActiveTiles` 同思路（`AtmosphereSystem.Processing.cs:620`）。
- 脏传播：`Chunk.dirty` 位图 + `revision: u64`；所有派生缓存（分区连通、流场、路线缓存、光照、渲染 mesh）以 `revision`/键失效；`Cue/Observation` 当 tick 末清空；`Belief` 有 TTL；`Event` 永久（分页归档）。
- 写入口：只允许 `set_*`/事务函数置脏（SS14 `Dirty(uid, comp)`，`EntityManager.cs:441`）；DEBUG 下用“列 owner + 阶段断言”捕获越权写。

**落地清单（§2–§3）**：`Handle/PermId/Table<T>`；`Roster/Fauna/SideTable` 骨架与类型登记表；`DeferredOps + kill_entity`；`tier` 列与四档切换函数（带迟滞计数器入档）；积分块 `SimMode/last_tick` 入档；活跃集 `BitSet/CellSet`；`TierChanged` 事实。**验收**：同种子 LOD 切换顺序不同终态哈希一致；半程读档续跑逐字段一致；句柄复用后旧句柄 `None`；预留/占用/空间桶三项不变量在长跑每 400 步审计通过。

---

## 4. 需求、情绪、技能、记忆与意图

### 4.1 需求：慢变量 + 阈值表 + 饱和曲线

**结论**：需求是慢变量（千分比 `0..=1000` 或 `focus_level 0..=400`），衰减率/阈值/饱和曲线全部来自物种或角色数据；阈值必须有迟滞（进入阈值 > 退出阈值）；需求结算由 `NEEDS` 系统在阶段 7 按周期 4 / IdMod 分频执行并累计 dt（`〔R0:C-02/SYS-0063〕`），阈值判定在阶段 4 规划时每 tick 可读，硬约束抢占仍每 tick 判定；需求越阈值生成 `internal` 工作或提升效用权重。

```rust
pub struct Needs { pub v: [u16; 6] }  // hunger, energy, health, safety, social, warmth
pub enum SatCurve { Square, InverseSquare, Linear, Const }  // hunger 用 n²，energy 用 1-(1-n)²，safety 用 n²
```

锚点与对照（`MOOD` 周期 8 / `RELATION` 周期 40 / `REPRO` 周期 40 均阶段 7 IdMod，`〔R0:C-02/SYS-0092..0094〕`）：`36-df-structures:df.personality.xml:1408-1414`（`personality_needst{id, focus_level, need_level}`，30 种 need）；`08-dwarfcorp:Components/AI/CreatureStats-Status.cs:13-67`（五阈值：Hunger 95/15、Energy 99/15、Happiness 49/20、Health 0.8/0.15、Boredom 20/15）；`09-goblin-camp:Source/Entity/NPC.cpp:268-290,314-356`（渴/饿/累直接生成 `internal` 作业并可抢占；`hunger>48000` 同类相食）；`01-ashfolk:src/simulation/society/needs.ts:22-41`（`hunger/warmth/energy/health ∈ 0..1`）。反例：`11-porcupine-fork` 的 `NeedState.needPercent/biggestNeed` 从未赋值、`27-neighborly` 的 `JobRole.requirements=[]` 硬编码——**声明即须有唯一写入口与接线测试**。

### 4.2 心情与 Thought 列表

**结论**：`mood = base + Σ Thought.value (按值域钳制)`；Thought 是带 `source_key`、`expires_at`、`value` 的可读条目，可叠加、可过期、可按来源撤销；UI 可直接列出“为何不开心”。禁止裸 float 心情而不给来源。

```rust
pub struct Thought { pub source: SourceKey, pub kind: u16, pub value: i16, pub expires_at: Tick, pub stack: u8 }
// 同 source_key 重复触发：刷新过期时间而不无限叠加；累加前按值域钳制
```

锚点：`08-dwarfcorp:Components/AI/DwarfThoughts.cs:58-66`（`Happiness = 50 + ΣThought.HappinessModifier`、按描述去重、带过期）；`36-df-structures:df.personality.xml:1326-1340,1462-1466`（`personality_moodst{emotion_type(170 项), strength, thought(282 种), severity}`，短期 8 + 长期 8 + 核心记忆）。情绪影响只通过“效用权重修正 + 决策倾向”进入（恐惧提高 `Flee` 权重、愤怒提高 `Attack` 权重），修正查表，不进浮点。

### 4.3 技能、特质与状态效果

- **技能**：`Skills { lv: [u16; 12], xp: … }`；工作权重按相关技能均值排序取前 6 个候选（`06-rim-rs:work.rs:96-103` 的 `INITIAL_ACTIVE_WORKS=6` 思路）；成长/衰减计数在阶段 7 分频结算。
- **特质/状态效果**：可叠加、可撤销的持续修正束，按 `source` 撤销（`27-neighborly:effects/effects.py:27-249` 的 `StatBuff(source=self)` 正例；`07-keeperrl:data_free/game_config/buffs.txt:1-12` 的 `startEffect/tickEffect/endEffect`；`09-goblin-camp:Source/Mechanism/StatusEffect.cpp:28-310` 的 `cooldown/statChanges/resistanceChanges/contagionChance`）。校验器检查每个 `AddTrait` 具备可执行的 `on_expire` 逆操作；禁止只加不减。
- **伤害/抗性在数据层**：伤害类型 × 护甲通道矩阵放在原型数据（详见第 15 册与 `research-content-creature-rules.md` §4.1）。

### 4.4 记忆、信念与信息来源

```rust
pub struct BeliefStore { pub items: SmallVec<[Belief; 8]> }       // 总数上限 ≤32（越界淘汰最旧/最低置信）
pub struct Belief { pub subject: Option<u64>, pub last_cell: Cell, pub seen: Tick,
                    pub confidence: u8, pub root: EventId, pub ttl: u16 }
pub struct Memory { pub short: SmallVec<[MemSlot; 8]>, pub long: SmallVec<[MemSlot; 8]>, pub core: Option<MemSlot> }
```

- 置信度：目击 100、听到 70、一跳转告 60、每多一跳 ×0.6、下限 20（草案 05 §2.3）；`root_event` 去重环 `seen_events: SmallVec<[EventId; 8]>`。
- 过期：`Message.expires = sent + ttl(kind)`（火 400、龙 200、海怪 200、入侵 600、谣言 1200 tick）；`Belief` 超过 ttl 衰减，`>2×ttl` 删除；`last_cell` 在目标丢失后用于 `Hunt` 最多 60 tick，之后降为 `Trail`。
- 听觉是事件而非场：`commit` 产生 `Sound` 后做有界 Dijkstra（4 邻域、按 `(cost, cell)` 堆全序、到达步 `tick + ceil(cost/hear_speed)`、位置误差 `fuzz=min(cost/4,4)`，草案 05 §2.2）；禁止 O(N²) 广播。
- 禁止无界增长：`BeliefStore` 与 `Memory` 都是定长小缓冲，淘汰规则确定（最旧/最低置信/最小 ID 并列）。

### 4.5 Intent、抢占与可解释性

```rust
// 跨 crate / 脚本对外类型以 〔R0:C-03/TYPE-14〕 为准：
pub struct Intent {
    pub actor: PermId, pub kind: IntentKind, pub target: Option<TargetRef>,
    pub priority_class: u8, pub deadline_tick: Tick,
}
// IntentKind 白名单：Move | Attack | Follow | Interact | Build | Produce | Trade | SetGoal | EmitSignal
// 内核规划缓冲内部可携带下列扩展字段（不入 wb_api；仅供裁决/可解释性/存档）：
pub struct PlanIntent {
    pub kind: IntentKind, pub target: TargetRef, pub score: i32,     // Q12 定点，4096=1.0
    pub reason: ReasonCode,                                         // 哪个需求/关系/事件触发（可解释）
    pub priority_class: u8,                                         // 0 硬约束 … 4 饥饿抢占
    pub data_version: u32, pub since: Tick, pub deadline_tick: Tick, // 0=无；超时放弃并进冷却
}
```

**效用评分**（草案 05 §3.1，全部 Q12 定点；权重/曲线/参数表属 I-02 B0 数据机制，见 §5.3 末段；`〔R0:R0-DEC-12〕`）：`score(a) = Σ_i w_i · sat(need_i) · benefit_i(a) · cred(a) − w_time·time(a) − w_expo·exposure(a) − w_abandon·abandon(current,a)`；当前意图加 `commit_bias`（0.15）。`exposure(a)` 来自影响图（§8.9）或威胁 Cue 积分，**不作为寻路代价**。

**硬约束抢占表**（0 最高，串行判定，不参与效用打分）：0 脚下明火/熔岩/酸/洪水 → 立即移相邻安全格；1 本 tick 受击 → 反方向逃离并记 `attacker`；2 幼体被袭且有亲缘 → 护幼；3 收到海啸/火山 Cue → 向高处撤离；4 `hunger ≥ 0.95` → 觅食并忽略 <10% 的 exposure。抢占只能来自：硬约束、玩家强制命令、更高优先级类；被抢占的 Intent 写 `reason` 归档并进冷却（觅食 40、追猎 60、逃离 0 tick）。

**稳定排序**：`(score DESC, priority_class DESC, kind_rank ASC, target_id ASC)`；`kind_rank` 来自数据固定枚举顺序；平局不依赖哈希迭代（与 `〔R0:C-02/§2.4 硬规则 ④〕`、`〔R0:C-03/ID-04〕` 的 `(priority, kind_rank, target_id, actor_id)` 同义）。**冷却/退避**：同一 `IntentKind` 被放弃后分数 ×0.5 持续 `cooldown`；失败重试进时间轮（路径 5–8 tick，指数上限 60）。

### 4.6 接线测试清单（防“声明不接线”）

1. 缺粮 1 天 → 出现觅食/采集意图 → 库存回升 → 意图退出（端到端）。
2. 受伤事件 → `wound` 增加 → `attacker` 记录 → 下一 tick 抢占优先级 1 生效。
3. 每个需求降为 0 时至少触发一个行动且不会 NaN/下溢；每个状态效果到期后属性回到基线（按 source 撤销）。
4. 每个 `IntentKind` 至少有“触发/阻止/迟到失败”三组场景；每个神话状态机入口/出口有事件可查。
5. `think_trail`（根→giver→Intent 路径）、任务账目守恒（`生成 = 完成 + 取消 + 阻塞 + 进行中`）、`unsupported` 覆盖率报表进调试面板。

---

## 5. AI 架构：分层范式与选择

### 5.1 范式矩阵与术语纠偏

| 范式 | 代表项目与锚点 | 强项 | 代价/弱项 | 本项目结论 |
|---|---|---|---|---|
| 有限状态机（FSM） | `20-powder-toy:STKM.cpp:527-1262`、`09-goblin-camp:NPC.cpp:655-1654`、`13-widelands:bob.h:77-211` | `enum + match` 零成本、可序列化、可读 | 组合爆炸；巨型状态机难维护（GoblinCamp 约 1,000 行反例） | **执行层**：每个 `IntentKind` 一个小 FSM/步骤驱动器 |
| 行为树（BT） | `08-dwarfcorp:Act.cs:20-70`、`18-cataclysm-dda:behavior_oracle.cpp:40-89` | 可视化、可复用子树 | 每 tick 重评；`IEnumerator` 状态不可序列化；确定性顺序需额外约束 | **仅局部动作序列壳**（如 `GoTo → Wait → Work` 的局部复用），状态落 Job 阶段枚举/黑板 |
| 效用/权重选择 | `07-keeperrl:monster_ai.cpp:1224-1262`、`01-ashfolk:work-planner.ts:216-250` | 连续权衡、可解释、数据驱动 | 调参多、需迟滞/冷却/`commit_bias` | **可见个体默认决策层** |
| 思考树（ThinkTree） | `06-rim-rs:think.rs:222-575,288-314,645-662` | 数据化优先级树、`SubtreesByTag` Mod 挂点、未知节点降级 | 每决策从根重求值；`think_for` 每次重建候选 Vec 是头号热点 | **只抄三点**：权重排序、WorkGiver 优先级公式、声明式预留；**不引入树解释器**；术语上它是只读选择器（无 running/success、无跨 tick 节点记忆） |
| GOAP | 42 份材料**零实现**；`01-ashfolk`/`27-neighborly` ESSENCE 仅说“无需 GOAP” | 目标组合、自动规划 | 需状态谓词与搜索、调参难、无先例 | **不采用**；不得写成“某项目已用”；`07-keeperrl` 效用栈不是 GOAP |
| HTN | `14-space-station-14:HTNPlanJob.cs:39-60`、`HTNSystem.cs:26,178,342` | 多步任务、可中断、显式栈回滚 + 黑板 | 需任务库；配额/挂起；内存大 | **可选**：仅英雄/将领/使节/工程队，后台 4 ms 队列、每 tick ≤128 配额 |
| 人生事件（LifeEvent） | `27-neighborly:systems.py:782-835`、`life_event.py:288-318` | 事件即行为 + 历史优先；可外部追加考虑项 | 无冷却/互斥会高频重复、无候选索引 O(角色×事件) | **宏观/离屏默认**（补冷却/互斥/候选索引/`parent_event_id`） |
| Action 组合子 | `16-veloren:rtsim/src/ai/mod.rs:150-190,656-672` | 片段复用、可抢占（优先级 URGENT/IMPORTANT/CASUAL） | 需执行器与超时兜底 | **执行片段**：L1 简化代理与离屏 NPC；对话 600/60/30 s 超时兜底 |
| 权重表 + 可序列化 Job | `01-ashfolk:jobs/job.ts:77-84`、`decisions.ts:185-213` | 易存档、调试、加内容 | 无连续权衡 | 与效用评分结合：效用给分，Job 承载执行状态 |

术语纠偏（C-02，写入总纲/术语表）：`07-keeperrl` 的 `ByCollective` 是固定优先级瀑布（9 步先命中先返回，`monster_ai.cpp:1085-1101`），不是行为树；其 `MonsterAI` “效用”是 3–6 个行为打分 × 权重 + 单调不增支配剪枝 + 正分兜底；`14-space-station-14` 的 Context Steering 是局部避障不是影响图；`06-rim-rs` ThinkTree 是只读选择器。统一写“思考树（只读选择器）/行为树（局部动作序列）/效用栈/HTN”。

### 5.2 裁决 C-01：按“可见性 × 数量 × 任务跨度”分层

1. **可见个体（≤约 2,000）**：效用/权重选择 + 纯数据 Job（阶段枚举）+ 按 JobKind 分桶 driver + 声明式预留三件套。
2. **宏观/离屏角色（数万至百万级、月/年步进）**：注册式人生事件（带否决算术平均 + ≥0.5 阈值 + 加权抽 1；必须补冷却/互斥/候选索引/`parent_event_id`）或 JSON 事件驱动加权决策；不建模坐标与日程。
3. **少量关键个体**：可选 HTN（`HTN` `SYS-0033`，阶段 4，后台 4 ms 队列 + 每 tick ≤128 配额；超配额延后不静默丢，`〔R0:C-02/SYS-0033〕`）。
4. **行为树**只作局部动作序列壳；**GOAP 零实现**；**JPS 仅一句建议**。
5. 工作供给与领取解耦；有界匹配（≤20 匈牙利/代价堆）；先匹配后移除；预留按 `(owner, job_id)` 释放。

### 5.3 可见个体：`AgentFacts → Selector → Job → Driver → Reservation`

```text
阶段 3 感知  : Cue → Observation → Belief（有界）
阶段 4 规划  : think_for(agent, tick) 构造只读 AgentFacts 快照
               → 候选来源：需求项 / 关系表(tag 规则展开) / 事件唤醒 / 工作池倒排
               → 优先级类 0..4 硬约束先行；否则对候选效用打分(Q12)
               → 选 1 个 Intent（稳定排序 + commit_bias + 冷却）
               → 若需工作：产出 Job{kind, targets, step: JobStep} 并尝试 claim 预留（失败可回滚；(owner, job_id) 对称释放）
阶段 5 裁决  : can_* 可行性、同格/同目标冲突、抢占
阶段 6 提交  : driver 按 JobKind 推进 JobStep（8 变体：Goto→Pickup→Carry→Deliver…），返回 JobEvent（JOB_EXEC SYS-0053）
阶段 7 周期  : NEEDS(4)/MOOD(8)/RELATION(40)/FAMILY(8)/SETTLEMENT(16)/ECONOMY·REALM(40) 等分频结算；JOB_CYCLE(16) 超时/重试/预留回收；冷却与黑名单到期
```

**Driver 分桶**：`JobKind` 是稳定枚举（数据里写符号名，加载期映射；未知类型安全降级为 `NoWork` 并计入覆盖率报表，参考 `06-rim-rs:think.rs:832-1014` 的 `work_giver_for` 与 `support_stats()`）；每个 `JobKind` 注册一个 driver 函数，阶段枚举 `#[repr(u8)]` 进存档。`01-ashfolk` 的 `Job.update(tick): Job | null` 可作小对象风格参考；`18-cataclysm-dda` 的 `activity_actor` 多态长动作必须配反序列化注册表（`activity_actor.h:18-60`），是本项目“阶段枚举 + 注册 driver”的备选对照。

**AgentFacts 快照**（每次思考一次性构建，只读）：自身需求/情绪/技能/位置/层/手持/健康/当前意图；半径内感知摘要；所属聚落/家庭聚合；事件收件箱；冷却表；`data_version`。查询只走空间桶（§8.2）、关系表 tag 索引与事件索引，**禁止全表扫描、禁止每候选 A***（`06-rim-rs:work.rs:211-233,562-569` 是反例）。

**I-02 B0 权重表机制（`〔R0:R0-DEC-12〕`、`〔R0:C-03/§3.1.1、CRATE-03〕`）**：行为权重/效用曲线/参数系数可由离线工具（数据表/脚本/可选进化或回归调参）优化后固化为可读 RON 数据表（5–32 维线性权重/参数向量，归 `wb_data` 的 `weights.ron`/`RuleDef` 扩展）；运行时由**纯 Rust 确定性函数**求值（整数/Q12 或受控浮点＋派生种子），不引入推理框架/神经网络运行时、无新 crate、不建 `wb_intuition`；每条权重对应命名考虑项并可输出“理由”（支撑“每个生物都有理由”卖点）；失败/缺省回退规则 AI；与数据 DSL 共用加载/校验/`content_hash`。AI 主路径仍为规则/效用；B1（小 MLP）/C（tract/ONNX）deferred，D（GPU 推理）rejected。

### 5.4 宏观/离屏：注册式人生事件

公式（`27-neighborly:life_event.py:288-318`）：`P(event) = (base + Σ_{c: s_c>0} s_c) / (1 + #{c: s_c>0})`，其中 `s_c = consideration(event)`；`s_c == 0` 立即否决（P=0 并 break）；`s_c < 0` 视作不适用忽略。**注意**：无 clamp，考虑项可能与 base 叠加出 >1；分母把 base 也计作 1 项。周期流程（`systems.py:782-835`；R0 中 `LIFE_EVENT` `SYS-0073` 为阶段 7、周期 100 / 事件/季节，`〔R0:C-02/SYS-0073〕`）：对每个 `(Character, Active)`，按事件库注册序遍历，`instantiate` 失败跳过；`P ≥ 0.5` 进候选；候选非空则按 `P_i/ΣP_j` 加权抽 1；每角色每周期至多 1 个随机事件；无候选则“什么都不发生”。

**自研必须补的五件事**（否则 `27-neighborly` 的 `GetDivorced/BreakUp` 恒 ≥0.5 每周期必中、`StartDating` 对已有伴侣仅降到 0.05 会重演，`plugins/default_events.py:607-725`）：
1. 冷却 `last_event_tick[event_type]`（进时间轮或 `MindState`）；
2. 互斥标签 `exclusive_tags`（已婚不能再婚等）；
3. 每角色每周期至多 N 事（默认 1）与事件库软上限；
4. 候选索引：按年龄/职业/组件/关系标签倒排，避免 O(角色×事件)；
5. 因果链 `parent_event_id` 与 `event_id` 仅在真正派发时分配（`instantiate` 时分配会导致稀疏 ID 与顺序敏感）。

事件史先写后执行（`life_event.py:320-331`）保留，但 `to_dict()` 必须保留 `_data` 与角色；LLM 不进入此循环（叙事另册）。

### 5.5 关键个体：HTN 可选模块（P2）

`14-space-station-14:HTNSystem.cs:26` 的 `_planQueue = new(0.004)`（4 ms）、`HTNSystem.cs:178-190` 的轮转游标与 `ActiveNPCComponent`、`HTNSystem.cs:342-352` 的重规划冷却/`ConstantlyReplan`、`HTNPlanJob.cs:39-60` 的显式栈 `decompHistory`/`appliedStates` 回滚、`DoAfter.cs:14-40` 的取消条件与完成数据是完整范式。本项目仅对英雄/将领/使节开放（`HTN` `SYS-0033`，阶段 4，`BUD-PLAN`，`〔R0:C-02/SYS-0033〕`）：计划 + 黑板入档；`ActiveNPC` 上限 128/tick、超配额延后不静默丢；失败回退到效用层；后台队列预算只影响“何时算完”，若影响规则结果则改为固定工作量切片（与 §1.6、`〔R0:R0-DEC-13〕` 一致）。

### 5.6 行为树与思考树的边界

- 行为树若使用：只作为“局部动作序列壳”（类似 `08-dwarfcorp` 的 `GoToVoxelAct`），执行状态必须落到 `Job` 的阶段枚举/黑板上，保证读档可恢复；禁止用 C# `IEnumerator` 式不可序列化协程作全局范式。
- 思考树（`06-rim-rs`）：可作为数据格式的参考（条件/权重表 + NodeKind 枚举 + 未知节点安全降级 + 覆盖率体检），但**用枚举 `NodeKind` 作主键，字符串仅作兼容别名，加载期校验**；不引入“每决策从根重求值”的解释器环路。

### 5.7 脚本层与决策扩展边界（D-09、C-04；I-01 B / I-02 B0 裁决）

**状态（`〔R0:C-03/§3.1.1、CRATE-06、C-02/SYS-0004、C-04/BUD-SCRIPT、GATE-13〕`）**：I-01 裁决为 **B adopted（数据 DSL，RON `RuleDef`: `trigger → when → then`）**，C-lite/D **deferred**；`wb_script` 为**保留名、不创建**（活动 crate 13 + 保留 1），不公开 ABI、不实现脚本 VM、无 `Rhai/Lua/WASM` 运行时；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/H01–H19，`〔R0:C-03/TYPE-13/14/19〕`），`BUD-SCRIPT` 当前恒为 0、不进每 tick 核心循环。行为扩展走 `wb_data` 数据 DSL + Mod overlay（`〔R0:C-03/CRATE-03、§3.1.1〕`）；I-02 裁决为 **B0 adopted**（§5.3 末段权重表数据机制，无新 crate）。下表为保留端口若未来重访通过（I-01 C-lite 重访条件见 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`）必须遵守的约束：

| 维度 | 允许（保留端口契约） | 禁止 |
|---|---|---|
| 依赖与位置 | 若未来创建 `wb_script`：只依赖 `wb_core + wb_api`（+可选 VM 运行时）；由 `wb_app`/`wb_headless` 以 feature 注入 `HookHost`；当前不建 crate、不在依赖图内（`〔R0:C-03/CRATE-06、C-04/GATE-02/13〕`） | 依赖 `wb_sim`/`wb_world`/引擎；当前出现在任何 crate 依赖中 |
| 扩展面（仅四类） | ① 考虑项/条件纯函数（只读 `AgentFacts`/事件 → bool/整数/Q12 枚举）；② 权重/效用曲线（数据，归 `wb_data` `weights.ron`/`RuleDef` 扩展）；③ `Effect`/任务完成回调（宿主事务内、可按 `source` 回滚）；④ 自定义工作/事件/节点元数据（注册到宿主类型表 + schema 校验） | 每 tick 核心循环回调；新系统级逻辑；把脚本 VM 当第 5 类扩展 |
| 输入/输出 | `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 时收只读 `Observation`（`self_view`, `cues`, `settlement`, `events`, `tick`，`〔R0:C-03/TYPE-13〕`）；输出白名单 `Intent`（`Move/Attack/Follow/Interact/Build/Produce/Trade/SetGoal/EmitSignal`，`〔R0:C-03/TYPE-14〕`），与原生 AI 走同一 `can_*` 与 `OrderKey` 裁决 | 直接改世界、持有实体引用、直接发内部事件；读未探索区（迷雾）；自造 `IntentKind` |
| 随机与时间 | 宿主提供 `derive_seed(world_seed, SCRIPT, script_id, entity, tick, purpose)` 或 `stream(seed, SCRIPT, entity, tick, salt)`（`〔R0:C-02/§2.4〕`）；脚本内不 sleep、不起线程 | `thread_rng`/墙钟、跨 tick 持锁；直接裸哈希 `world_seed` |
| 沙箱与预算 | 若 C-lite 重访通过：限时/限调用/限内存；超时/异常/超预算 → 回退原生 AI + 限频告警 + 计数；每 tick 脚本总预算 0.10–0.20 ms 起点（`〔R0:C-04/BUD-SCRIPT〕`，当前为 0） | 运行时编译任意代码、反射私有成员、文件/网络 |
| 状态 | 脚本实例状态按 `<script_id, version, blob>` 独立分区（Mod 状态入段 20 `mod_data`，`〔R0:C-03/SAVE-20〕`） | 序列化宿主对象图；塞进实体热列 |

**LLM 同理**：仅宏观领袖/外交/编年史提案 + 候选集约束 + 规则裁决 + 模板 fallback + 落档（`NARRATIVE` `SYS-0084`，输出入段 21 `narrative_log`，不进 `world_hash`，`〔R0:C-02/SYS-0084、C-03/SAVE-21、TYPE-19〕`）；IO 不持世界锁、不进每 tick 个体循环（详见第 04/06 册）。

### 5.8 决策伪代码与可解释调试面

```rust
fn think_for(w: &World, agent: &Agent, tick: Tick) -> Option<Intent> {
    let f = AgentFacts::snapshot(w, agent);                 // 只读快照，预算内
    if let Some(intent) = hard_override(&f, w, tick) { return Some(intent); }  // 优先级 0..4
    let mut cands = SmallVec::<[Cand; 16]>::new();
    collect_need_cands(&f, &mut cands);                      // 需求项
    collect_event_wake(&f, &mut cands);                      // 事件唤醒（跳过相位限制）
    collect_relation_tag_rules(&f, w, &mut cands);           // tag 规则展开（非 N×N）
    if let Some(j) = try_claim_from_job_pool(&f, w, tick) { /* 先匹配后移除 + claim 预留 */ }
    let best = cands.iter().max_by(|a, b| a.order_key(&f).cmp(&b.order_key(&f)))?;   // Q12 + 稳定平局
    Some(best.to_intent(tick))
}
```

可解释性：每个 `Intent` 带 `reason`/`score` 与 `think_trail`；调试面板列“为什么没干活”（无候选/预算耗尽/不可达/被抢占/冷却中）；`32-worldbox-mcp` 的 `did_you_mean` 与 `33-zhulu-rebuild` 的 `MainReason/DetailedFormula` 是可解释 UI 思路；`06-rim-rs` 的 `--play` 脚本化 UI 回放可复现决策路径。


---

## 6. 工作调度、预留与匹配

### 6.1 供给与领取解耦：两段式

**结论**（专题 06 K2 裁决）：混合两段式——① **供给侧**维护按区域/职业/JobKind 分桶的 Job 池（建筑/库存阈值/世界事件/玩家命令四类来源）；② **领取侧**用声明式预留三件套解决并发冲突；③ 若并行规划，则每分区只读 Job 池、用中心串行派发或确定性 claim，禁止“先删后判”。

供给源：`09-goblin-camp:Source/Mechanism/StockManager.cpp:130-322`（按 `minimums - typeQuantities` 每秒生成砍树/采沼铁/工坊/倾倒作业）；`07-keeperrl:task_map.cpp:64-90`（按活动惰性生成、`getClosestTask` 取最近/可转移）；`10/11-porcupine` 的 `JobQueue.Enqueue` 三路分流（缺料入等待表、不可达入挂起表、否则排序表，`JobQueue.cs:47-62`）。

### 6.2 Job 数据模型与状态机

```rust
pub struct Job {
    pub id: JobId, pub kind: JobKind, pub site: Cell, pub layer: Layer,
    pub step: JobStep,                     // 8 变体（〔R0:C-03/TYPE-31〕：Goto/Pickup/Carry/Deliver/Work/…）
    pub state: JobState,                   // Queued | Blocked(reason) | Claimed | Working | Done | Failed | Cancelled
    pub priority_class: u8,                // 0..=4（与 Intent 抢占表一致）
    pub natural: i16,                      // 工种基础优先级（数据）
    pub pre_reqs: SmallVec<[JobId; 2]>,    // 搬运前置等（GoblinCamp 模式）
    pub reserved: SmallVec<[Reservation; 4]>,
    pub attempts: u8, pub created: Tick, pub waited_since: Tick,
    pub holder: Option<PermId>, pub source: JobSource,   // 建筑/库存/事件/玩家
}
// Reservation 六类以 〔R0:C-03/TYPE-31〕 为准：Item / Cell / Slot / Tool / Pile / Destination；
// RESERVE_TTL=400，16 tick 巡检（JOB_CYCLE SYS-0066），(owner, job_id) 对称释放。
pub enum Reservation { Item { id: ItemId, n: u32 }, Cell { c: Cell, l: Layer }, Slot { .. }, Tool { id: ItemId }, Pile { .. }, Destination { cell: Cell } }
```

规则：① Job 是纯数据、可序列化、可挂起；`step: JobStep`（8 变体）进档、读档续跑；`Job/JobStep/Reservation` owner=07（`〔R0:C-03/TYPE-31〕`），工单全字段入段 11 `jobs_ops`（含 `ops` 窗口：在途 op＋最近 W=4096 条 `Receipt`，`〔R0:C-03/SAVE-11〕`）；`JOB_EXEC` 在阶段 6 提交进度（`〔R0:C-02/SYS-0053〕`），`JOB_CYCLE` 在阶段 7 周期 16 做超时/重试/预留回收巡检（`SYS-0066`）；② Job 状态机显式迁移，`Blocked` 必须带原因与唤醒事件（库存到货、瓦片变化、房间变化）；③ 拆/合：玩家订单与聚落自动作业分 source 记账；取消/失败写 `JobCancelled/JobFailed` 事实并归档入段 14 `facts`（`〔R0:C-03/SAVE-14〕`）；④ Job 身份是 `(JobKind, target_entity/cell)` 结构化键（`08-dwarfcorp` 以 `Name` 做 `Equals/GetHashCode` 撞名是反例）；⑤ 断点：`04-songs-of-foss`/`10-project-porcupine` 读档丢订单是反例（`JobQueue/Character.state` 不存档），本项目 Job 池与玩家订单全量入段 11。

### 6.3 声明式预留三件套

**核心**：互斥不靠中央锁，而靠“目标预留 + 站位占用 + 在途清单”；预留类型与 TTL 以 `〔R0:C-03/TYPE-31〕` 为准（`Reservation` 六类：Item/Cell/Slot/Tool/Pile/Destination；`RESERVE_TTL=400`；16 tick 巡检回收）；每行以 `(owner, job_id)` 为键，`cleanup_job` 精确释放；持有者死亡额外清理他人对死者的预留；预留行按 `(slot, entity_id)` 排序获取以防死锁；预留表入段 9 `custody_reservations`（`〔R0:C-03/SAVE-09〕`）。

| 表 | 键 | 字段 | 释放语义 |
|---|---|---|---|
| `Reservation` | `(target: Item/Cell/Pawn/Tool, row_id)` | `claimant{owner, job_id}`, `max_claimants`, `stack_count`（`STACK_ALL=-1`）, `respects_faction` | 完成/失败/取消/死亡/超时按 `(owner, job_id)` 释放；同派系/同队按 `respects` 共享 |
| `Destination` | `cell` | `owner`, `job: Option<JobId>`, `obsolete: bool` | **行比 job 活得久**：job 结束只置 `job=None`/标 obsolete，站位占用持久到离开或死亡 |
| `Enroute` | `(item_kind, claimant)` | 在途数量/来源格 | 搬运途中被取消时按来源回滚/落残料 |

锚点：`06-rim-rs:reservation.rs:48-62,251-348`（`Reservation{claimant, job, target, max_pawns, stack_count}`；`DestinationManager` 行比 job 活得久）；`09-goblin-camp:Include/Goblin/Task/Job.hpp:45-70`、`Job.cpp:64-79`（Job 内嵌预留、析构统一释放、`connectedEntity` 级联 CancelJob）；`11-porcupine-fork:Inventory.cs:110-135`（`Inventory.Claim` 带 120 s TTL 软预留）；`06-rim-rs` 的 `MAX_FOOD_RESERVERS=10` 展示共享语义。

自研改进：`06-rim-rs` 用线性 `Vec` 扫描预留行与 `pawn(id)` 是 O(rows)；本项目用 `HashMap<Target, SmallVec<[Row; 4]>>`（仅按 key 查）+ `(owner, job_id)` 侧索引；TTL 软预留用于可抢占的拾取类（`RESERVE_TTL=400`，`〔R0:C-03/TYPE-31〕`；由 `JOB_CYCLE` 16 tick 巡检/到期回收，`〔R0:C-02/SYS-0066〕`）；失败 `can_reserve` 可在 `start_job` 回滚且幂等。

### 6.4 优先级公式与 emergency 分流

```text
# 整数元组排序（可读、无浮点）：
priority_class（0..4） > natural（工种数据） > wait_ticks（min(wait,600)） > -dist_cost > -tool_penalty
# 等价可比较键：
key(job, worker) = (priority_class, natural, min(now - waited_since, 600), -(dist_cost + tool_penalty), Reverse(job_id))
```

- `06-rim-rs` 的 `naturalPriority + (4-priority)×100_000` 与 emergency 阈值二次分流（`work.rs:129-173`）给出“先找最紧急非紧急类型的优先级作阈值，再分出 emergency 列表”的语义；本项目用带 `is_urgent` 标签的二级队列实现，避免 f32 大数。
- `13-widelands` 请求优先级 `weighting × max(1, wait) × max(1, 30000 - cost)` 并做 18 s 黑名单（`request.cc:282-330`、`flag.cc:282-320`）——可作聚落级订单排序参考，自研用 64 位饱和乘与“等待项 + 距离项”即可。
- `19-citybound` 的 `graveness = -amount × importance`、`deal_usefulness = Σ(delta × graveness)/duration`（`households/mod.rs:219-242`）支持“缺口 × 重要度 / 行程时间”，适合家庭级需求选单；要有 deadline/取消，避免其 `AsyncCounter` 无超时挂起。
- **代价**：每 tick 全量重算候选是 O(任务数×工人数)；必须按区域/JobKind 分桶 + 空间桶预筛 + 等待项单调上升（避免饿死）。注意 `13` 公式用 `wait` 的毫秒量纲，自研统一为 tick。

### 6.5 有界匹配：小批量匈牙利 + 大规模代价堆

```text
`JOB_CLAIM`（`〔R0:C-02/SYS-0034〕`，阶段 4，周期 4 / IdMod）按 JobKind 桶触发有界匹配；`JOB_CYCLE`（`SYS-0066`，阶段 7，周期 16）做超时/重试/预留回收巡检：
  1) 收集该桶未指派且可执行的 Job（挂起缺料/不可达的跳过）
  2) 对最高优先级每类最多取 20 个 Job、最多 20 个空闲工人（工具总量预检）
  3) 方阵边权：10000 - dist8(job.target, worker.pos) - (needs_tool && !has_tool ? 2000 : 1)
     空位填 1；用确定性 Kuhn-Munkres（按 (job_id, worker_id) 排序后求解，平局取小 ID）
  4) 先匹配后移除：仅对成功指派的 Job 标记 Claimed 并写预留；未被指派的留在池中
  5) 超过 20 或工人 >200：退化为“每区域代价堆贪心”，cost = dist + tool/skill 罚项 + 负载因子 × 已分配数
```

锚点：`09-goblin-camp:Source/Task/JobManager.cpp:376-518`、`KuhnMunkres.cpp:19-147`（20+20 上限、`10000-距离`、工具不符 `-2000`、空位填 1）；`08-dwarfcorp:TaskManagement/TaskManager.cs:63-99`（`cost × (1 + 已分配数)` 贪心；其匈牙利 `AssignTasks` 全仓无调用者）——贪心/代价堆用于更大规模。`kuhn_munkres` crate 可用于低频有界指派，但必须固定输入顺序与平局规则；`09` 每 tick 多轮收集仍 O(N)，故只在 `JOB_CLAIM` 分频桶低频执行（≤20 上限）。

### 6.6 冷却、重试、黑名单与账目守恒

- **失败可回滚**：`10-project-porcupine:JobQueue.cs:114-153` 在循环里先 `RemoveAt` 再判断，条件失败不回插且 `i++` 跳项导致任务静默丢失——必须在测试中禁止“先移除后判断”。
- **重试上限**：`attempts/attemptMax`（`09-goblin-camp` 为 5），失败递归使父作业失败并 `Remove`；被抢占的 Job 回池保留 `attempts`。
- **退避**：路径失败 5–8 tick 重试、指数上限 60 tick；同目标 3 次失败进黑名单 180 tick（≈18 s）；卡住判定（2.5 s 无进展）触发有效重规划。
- **挂起与唤醒**：`11-porcupine-fork:JobManager.cs:76-110` 把不可达/缺料任务挂起并订阅库存/房间事件；本项目增加“瓦片/地形修订变化”唤醒（`10` 只在 `FurnitureManager.OnRemoved` 重评、漏瓦片变化是覆盖盲区）。
- **账目守恒指标**：`生成 = 完成 + 取消 + 阻塞 + 进行中`（按 source 与 JobKind 分桶）；调试面板显示阻塞原因 Top、平均等待、抢占次数、预留泄漏（应当为 0）。
- **抢占事务**：显式 `Preempt{reason, old_job, target}`：先释放旧预留（按 `(owner, job_id)`）再建新任务；未清理/双重占用是 `10/07` 的反例（`PrioritizeJob` 可能造成重复入队；`07` 对同任务被抢给 50 tick 冷却防抖）。

### 6.7 关键反例速查

| 反例 | 锚点 | 规避 |
|---|---|---|
| 先删后判丢任务 | `10-project-porcupine:JobQueue.cs:114-153` | 先匹配后移除 + 状态机 + 账目守恒 |
| 声明需求/岗位要求不接线 | `11-porcupine-fork:NeedState.cs:19-47`、`27-neighborly:components/business.py:308-310` | 唯一写入口 + 端到端测试 |
| 每候选全图 A* | `06-rim-rs:work.rs:211-233,562-569` | 区域/连通分量预筛 + 多源 A* + 缓存 |
| 预留表/实体表线性扫 | `06-rim-rs:reservation.rs:84-124`、`sim.rs:469-485` | 键索引 + 桶内 ID 升序 |
| 字符串名当任务身份 | `08-dwarfcorp:Task.cs:9-55`（`Name` 做 Equals） | `(JobKind, target)` 结构化键 |
| 任务/状态不存档 | `10-project-porcupine`（`JobQueue/Character.state` 不存） | Job 阶段枚举全量入档 |
| 相机/窗口依赖 LOD | `06-rim-rs:camera.rs:30-42` | LOD 由持久状态分区决定 |
| 无超时扇出 | `19-citybound:households/mod.rs:837-872`（`AsyncCounter` 无超时） | deadline + 取消 + 配额 |

---

## 7. 小队、群聚与群体 AI

### 7.1 小队：共享订单 + 角色站位 + 自动补装

```rust
pub struct Squad { pub id: SquadId, pub faction: FactionId, pub members: Vec<PermId>,
                   pub orders: Vec<Order>, pub order_index: Vec<u8>,
                   pub target_coords: Vec<Cell>, pub target_entities: Vec<PermId>, pub leader: PermId }
```

- 成员按 `order_index` 轮转命令（`09-goblin-camp:Include/Goblin/Mechanism/Squad.hpp:31-52`、`Squad.cpp:70-75`）；`GetOrder` 零额外状态。
- 执行前按武器/护甲类别自动补装，再执行 `GUARD`（找 RANGEDADVANTAGE 高地）/`FOLLOW`（`NPC.cpp:1895-2014`）；自研加 PATROL 等订单时须在 AI 执行分支与测试中落地（`09` 的 PATROL 仅 UI/枚举存在、AI 无分支，`SquadsDialog.cpp:71` 是反例）。
- 角色→站位/后撤规则表（近战/远程/治疗/指挥）与阵型数据化；小队决策走聚落/政权周期（16/40 tick），成员执行走 L0 循环；成员被控/死亡/离开时重建队形并把事件写入小队史。
- 派系/敌对势力：目标机数据化（`goals + goal_specifiers + active_time + expiry_retreat`，`09-goblin-camp:Source/Mechanism/Faction.cpp:203-318`）；小队与派系命令进命令队列（可回放）。

### 7.2 派系/国家条件触发器

`07-keeperrl:village_behaviour.cpp:169-256` 的 13 类 `AttackTrigger`（Timer、RoomTrigger、Power、FinishOff、SelfVictims、EnemyPopulation、Resource、StolenItems、MiningInProximity、Proximity、NumConquered、Immediate、AggravatingMinions）与 `village_control.cpp:413-425` 的更新顺序，以及 `w03-keeperrl-wiki` 的触发概率表（如 `RoomTrigger "THRONE" 0.0003`）是“条件触发器表驱动国家 AI”的范式。自研：

```text
每个触发器: { kind, params, cooldown_ticks, season_gate?, strength_ratio_gate?, weight }
触发：概率 = min(1, weight × 条件强度) 并乘冷却门；所有命中按 (weight, trigger_id) 取最大（不是求和爆炸）；
      每次触发写 Event 并进冷却时间轮；不要硬编码在 cpp -> 进 data/factions/*.ron
```

注意 `07` 的 `max` 会让高频触发淹没低频策略——改为“按类型分组 + 冷却 + 优先级”；`09` 的阵营目标机用 `updateFreq` 采样后再还原每秒概率的做法可借鉴但须写成 tick 单位。

### 7.3 群体代理（L2）、Boids 与 Context Steering

- `GroupAgent { id, species, count: u16, centroid: Pos, spread: u16, members: Vec<PermId>, state: GroupState }`；群体级移动用流场/直线（§8.6），被攻击/进入活跃块/被玩家点选时按成员列表物化（`expand(seed, group_id, tick)`）；出生/死亡用确定性抽样落成具名记录（与草稿 13 §4.3 观察者一致性一致）。
- **Boids/转向**：分离永远开启（前作 `flock=0` 跳过分离导致龙群重叠）；对齐/凝聚由 `flock` 开关；同坐标用 `hash(seed, tick, me, other)` 派生方向（禁止随机数）；最大转向按物种（地面 90°/tick、水 45°、空 30°、Sky 15°）；转向用 Q12 查表（§1.8）；`context_steer` 8/12 方向槽取 `interest − danger`。
- **影响图读数**：`danger[slot]` 来自影响图（§8.9）；只作 steering 的 Danger 项与效用 `exposure`，不写进 `PassGrid`/流场权重。

### 7.4 数据驱动行为模板与规则 DSL（数万交互规则）

- **行为模板**：物种数据只选执行器 + 参数（`Grazer/PackHunter/Ambush/Scavenger/FleeThreat/Burrower/Flyer/Aquatic/MythFsm/Herd…`），禁止 `if kind == "dragon"`；`MythFsm` 状态表进 RON（替代草案 05 正文表格）。
- **规则解剖**（`research-content-creature-rules.md` §3.1）：`RuleDef{ id, on: Trigger, when: Condition, then: [Effect], priority, weight: Q12, cooldown: u16, tags, source }`；三条边界：决策层可数据、条件层可注册变体、执行层是代码（规则只发 Effect，不直接写世界）。
- **五类规则载体**：事件触发规则（`ev_index`）、特质标签（可逆效果束）、反应表/交互矩阵（`ReactionTable` 稀疏行 + 推导与显式分离）、免疫/抗性矩阵（伤害类型 × 8 护甲通道）、状态效果（`StatusEffectDef{on_apply/tick_effect/on_expire}`）。
- **求值顺序与性能**（`research-content-creature-rules.md` §4.4）：事件到来 → `ev_index[EventKind]`（按 priority 降序、rule_id 升序冻结）→ 标签位集 `(tag_bits & need_subject)==need_subject` 过滤 → 冷却环 O(1) → 条件短路 → Q12 权重掷骰（派生流）→ 效果写 `EffectQueue`，在串行提交阶段按 `(priority DESC, rule_id ASC, subject_id ASC, target_id ASC)` 应用；同 tick 同 `(rule, subject, target)` 至多生效一次（`Once` 集合）。周期规则 `on: Tick(every: N)` 不进 `ev_index`，用 `(tick + hash_offset(subject_id)) % N == 0` 错峰。典型 2,500 个 LOD2+ 实体 → 约 300–800 事件/tick × 5–20 候选规则 = 4k–16k 次求值/tick，远低于“每实体扫全规则 5×10⁷ 次”。
- **校验门**：ID 唯一、`extends` 无环、标签展开后关系对称性、`enter>exit` 等阈值单调、`when` 引用合法、未读字段审计、`schema_version`/`data_hash`、每物种/规则自动生成三组测试骨架。
- **群聚/神话/首领**：神话生物状态表（`Circle/Approach/Search/Leave` 等）与事件 `Event::Myth` 衔接；`altitude` 与 `Layer` 关系写清（Air 层 `altitude>0`，Ground 层 0）；投放初值进数据（如龙 `hunger=0.45`）。

**落地清单（§6–§7）**：`Job/JobStep(8 变体)/JobState` 数据与序列化（`〔R0:C-03/TYPE-31、SAVE-11〕`）；预留三件套（`Reservation` 六类 + `Destination` + 在途清单）与 `(owner, job_id)` 释放、`RESERVE_TTL=400`、`JOB_CYCLE` 16 tick 巡检；`priority key` 函数与 urgent 二级队列；`JOB_CLAIM`（周期 4/IdMod）有界匹配（≤20 上限 + 确定性平局）；`Squad/Order/角色站位表`；`GroupAgent` 与 `expand`；`RuleDef/Condition/Effect` 闭合枚举 + `ev_index/tag_index/pair_cache`；`MythFsm` RON。**验收**：任务账目守恒、预留不变量（无孤儿/无重复占用/无泄漏）、匹配结果与暴力最大权对拍（小样本）、取消/死亡/挖断瞬态不丢任务、规则事件求值不超预算、`validate-content` 全过。

---

## 8. 寻路、空间索引与影响图

### 8.1 总路线：分层 + 近似 + 预算（D-06）

**结论**：没有一个大项目用“全图精确 A*”撑场面。首版采用 **直连/LOS 快路径 → 局部 A*（poll 384/2048）→ 共享目标反向流场 → 32×32 分区连通 + Portal 粗图 → 局部细化 + LOS 拉直**；**JPS、D* Lite 不采用**（42 份材料零实现，JPS 依赖均匀代价且与变权地形不兼容）；HPA* 仅 `12-mindustry` 一例（12×12 簇 + raycast），本项目用更轻的 32×32 分区 + Portal 粗图。精确 A* 保留为小图对拍基线（对照 Dijkstra）。锚点：`01-ashfolk:land-areas.ts:13,23,24,111,499`（40 m 区域图 CSR + 连通分量 + 区域 A* → 格 A* → LOS 拉直，`SNAP_RADIUS=120`）；`10/11-porcupine` 房间图 → 单格 A*；`12-mindustry:ControlPathfinder.java:88,1130-1212`（HPA* + raycast 快路径）；`16-veloren:common/src/astar.rs:47,158`（`poll` + 四档 `max_iters`）；`14-space-station-14:PathfindingSystem.cs:71,78,118,123`（256 请求 / 3 ms 软截止 / `Continuing`）；`07-keeperrl:shortest_path.cpp:290`（“Use a suboptimal, but faster pathfinding”）。

### 8.2 主空间索引：8×8 桶 CSR + 覆盖层 + 块存在位图 + 每格占用表

```rust
pub const BUCKET: u32 = 8;                     // 1024² → 128×128 桶
pub struct SpatialIndex {
    pub bw: u32, pub bh: u32,
    pub starts: Vec<u32>,                      // LAYERS*bw*bh + 1
    pub ids: Vec<u64>,                         // 按桶排序的永久 ID（桶内升序）
    pub delta: BTreeMap<u32, SmallVec<[u64; 8]>>,  // 覆盖层：迁入/新增
    pub gone: BTreeSet<u64>,                   // 覆盖层：删除/迁出
    pub needs_rebuild_at: usize,               // len(delta)+len(gone) > live/4 触发重建
}
pub struct BlockPresence { pub bits: [u64; 16], pub count: u16 }  // 每 32×32 块每层 1024 位
pub struct Occupancy { pub cell: Vec<u32> }    // 同层同格唯一占用（PermId 槽位或空）
```

- **构建**：O(n) 计数排序（统计每桶数量 → 前缀和 `starts` → 按 ID 升序填入 `ids`）；覆盖层超 `live/4` 时下一重建窗口重建；`delta`/`gone` 用 `BTreeMap`/`BTreeSet` 保持确定迭代序。
- **查询**：`for_each_in_rect`/`for_each_in_radius` 扫覆盖桶 + 覆盖层并过滤 `gone`；点查 O(1) 读 `Occupancy`；整块空判定 O(1) 读 `BlockPresence`；`nearest` 按切比雪夫环逐圈扫桶，同环结果按 ID 升序。**所有输出按永久 ID 升序后再交裁决**。
- **内存**（1024²、6 层、10k 实体）：`starts` 6×128×128×4 B ≈ 0.39 MB；`ids` 10k×8 B ≈ 0.08 MB；`BlockPresence` 1024×6×16 B ≈ 96 KB；`Occupancy` 1024²×4 B = 4 MB（按层展开 ×6 时改 u16 槽位或按层稀疏）。
- **实测基线**（`prototype-results.md`）：10 万点空间哈希半径查询每次 1.03–1.11 µs（满足 ≤2 µs 目标）、插入 32.9 ns/点、move/remove/insert 46.6 ns/op；但原型是 `FxHashMap` 均匀网格，CSR 计数排序应更快 `[待验证]`。四叉树/BVH 只留给物理宽相位/抛射物/多边形查询（`12-mindustry:EntityGroup.java:54,58` 的 `QuadTree` 与 `IntMap` 分工；`14:EntityLookupSystem.cs:237` 复用 `DynamicTree`）；`24-alien:ObjectGrid.cuh:62-63`、`OccupancyGrid.cuh:11,24-29`（整数格链 ≤10 + 8×8/32×32 位图）是分层范本；`05-stella-dei:planet.zig:667-679` 的 O(N) `getNearestPointTo`（源码 TODO “add a BSP”）是反例。可选二级索引 `rstar 0.14` 仅非均匀对象（建筑/船/巨兽/疆域矩形），触发条件 >5,000 非均匀对象或范围查询 P95 超标，且迭代结果入裁决前必须排序。

### 8.3 `PassGrid`、`Profile` 与 `Layer`

```rust
pub trait PassGrid {
    fn size(&self) -> (u32, u32);
    fn stand(&self, c: Cell, l: Layer, p: &Profile) -> bool;
    fn step(&self, from: Cell, to: Cell, l: Layer, p: &Profile) -> Option<u32>;  // None=不可走
}
pub struct Profile {
    pub id: u8, pub mode: Mode,        // Walk | Swim | Sail | Fly | Burrow
    pub climb_dm: u16, pub wade_dm: u8, pub swim_max_dm: u8,
    pub ice: bool, pub fire: bool, pub door: bool, pub dig: bool,
    pub clearance: u8, pub fly_min_alt: u16,
    pub sight: u8, pub hear: u8, pub night_sight: u8,
}
pub enum Layer { Ground, Water, Bed, Air, Cave, Sky }   // 6 层
```

`wb_path` 只依赖 `wb_core+wb_api+wb_data`，不依赖 `wb_world`/`Chunk`/Bevy（`〔R0:C-03/CRATE-04〕`）；`wb_world` 不依赖 `wb_path`（`〔R0:C-03/CRATE-05〕`）：`PassGrid` 契约定义在 `wb_path`，由 `wb_sim` 侧的只读适配器把 `WorldMap`（地形/建筑/门/水/火）映射为可站与代价（`wb_sim` 同时依赖 `wb_world` 与 `wb_path`，`〔R0:C-03/CRATE-09〕`）。`Profile` 能力表把“谁能走什么”从寻路代码剥离（`08-dwarfcorp:Components/AI/MoveType.cs:9` 15 种 MoveType、`CreatureMovement.cs:23` 能力表；`07-keeperrl:position.cpp:1158` 按 MovementType 叠加入口代价 5.0/1+strength/10/10/∞）。层间切换（上船、进洞、起飞/降落、爬梯）是显式 `Transfer` 动作而非寻路边；Cave/Sky 用每 32×32 块存在位图 + 稀疏格懒分配；不引入 `18-cataclysm-dda` 式 21 层 Z 网格（其每层 `level_cache` 约 1.5 MiB、21 层约 32 MiB 的反面）。挖掘（`dig=true`）把“可挖但不可站”格视作代价 30 的可走格，提交时经 `WorldMap::edit` 产生地形修改事件，不直接改世界。移动速度换算遵循 A-03：`Profile` 的格/tick 速度须注明对应 m/s（1 格/tick = 40 m/s），避免“每 tick 一格”的失真。

### 8.4 局部 A*：分帧 `poll`、整数代价、全序与三态

```rust
const C_STRAIGHT: u32 = 10; const C_DIAG: u32 = 14;
const DIR8: [(i8,i8); 8] = [(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1)];  // E,SE,S,SW,W,NW,N,NE
fn octile(a: Cell, b: Cell) -> u32 { let (dx,dy)=(|a.x-b.x| as u32, |a.y-b.y| as u32); 10*dx.max(dy)+4*dx.min(dy) }
#[derive(Copy, Clone, Eq, PartialEq)] struct Node { f: u32, g: u32, cell: u32 }  // f 小 → g 大 → cell 升序
pub struct AStarJob { pub from: Cell, pub to: Cell, pub layer: Layer, pub profile: u8,
                      pub budget: u32, pub expanded: u32, pub state: u8 }
pub enum Poll { Pending, Found(Vec<Cell>), No, Unknown, Cancelled }

impl AStar {
    pub fn poll(&mut self, job: &mut AStarJob, grid: &impl PassGrid, block: u32) -> Poll {
        if job.state == NEW { self.epoch += 1; if self.epoch == 0 { self.stamp.fill(0); self.epoch = 1; } seed start; job.state = OPEN; }
        let mut n = 0;
        while n < block {
            let Some(Reverse(node)) = self.heap.pop() else { return Poll::No };       // 开表耗尽 = 真不可达
            if self.stamp[c] != ep || node.g != self.g[c] { continue; }               // 懒删除过期条目
            if c == goal { return Poll::Found(self.retrace()) }
            if job.expanded >= job.budget { return Poll::Unknown }                    // 预算耗尽 ≠ 不可达
            job.expanded += 1; n += 1;
            for d in DIR8 {
                let Some(step) = grid.step(cur, nb, layer, profile) else { continue };  // 对角要求两条正交侧格可走
                let ng = node.g + step;
                if self.stamp[ni] == ep && self.g[ni] <= ng { continue; }
                // 可选重开余量：关闭节点仅当 ng + ceil(C_STRAIGHT*0.8)=8 < 旧 g 才重开（06-rim-rs:path.rs:350-355）
                self.g[ni] = ng; self.parent[ni] = c; self.stamp[ni] = ep;
                self.heap.push(Reverse(Node { f: ng + octile(nb, goal), g: ng, cell: ni }));
            }
        }
        Poll::Pending
    }
}
```

- **调用**：`block = SLICE_EXPANSIONS = 64`；`budget = 384`（P95）/硬上限 `2048`；每 tick 阶段 4 由 `PathQueue` 按优先级轮转消费，未完成留 `in_flight` 下 tick 续跑。
- **可采纳性**：地形最小步 ≥ `C_STRAIGHT=10`，octile 永不高估；加权/误差启发（`08-dwarfcorp:AStarPlanner.cs:343` 的 `f=g'+w(h+100)`、`07-keeperrl:shortest_path.cpp:283-300` 的反向 15 步+15 格裁剪）只允许在长路/紧急标记 `approximate`，CI 对照 Dijkstra 控制误差上界（目标 ≤1.5× 精确、95% ≤1.2× `[设计]`）。
- **堆选型**：原型实测 256²、20% 障碍下短距离（8–32 格）A* median 8.6 µs / p95 27.8 µs、扩展 median 72 / p95 220（超 384 仅 0.5%）；长距离（~150 格）median 381 µs、扩展中位 2525（944/1000 超 384、598/1000 超 2048）——**384/2048 只适用于短距局部 A*，长距必须走分区粗图/流场**。堆先用 `BinaryHeap`，若基准显示 4 叉堆/桶队列（Dial）有收益再换，不提前优化。
- **穿角与语义**：对角移动要求两条正交侧格都可走（`06-rim-rs:path.rs:71`）；`Unknown` 与 `No` 严格分开：`No` 只在开表耗尽或同层同 profile 连通分量不同时返回；`Unknown` 走降级梯。锚点：`06-rim-rs:path.rs:14,71,218,350-355`（`IMPASSABLE=10_000`、4 叉堆、`reopen_margin`）；`prototype/sim-core/src/path.rs:132,151,244`（二叉堆+懒删除+epoch/stamp+`validate_path`）；`16-veloren:common/src/astar.rs:47,158`（`PathResult::{Path,Exhausted,Pending,None}`）。

### 8.5 32×32 分区连通分量 + Portal 粗图

```rust
pub struct PartComps { pub comp: Vec<u16>, pub rev: u32, pub portals: Vec<Portal> }   // u16::MAX = 不可站
pub struct Portal { pub a: PartId, pub b: PartId, pub cell_a: Cell, pub cell_b: Cell,
                    pub cost: u32, pub layer: Layer, pub profile: u8 }

fn rebuild_part(part: Rect, grid: &impl PassGrid, layer: Layer, p: &Profile, rev: u32) -> PartComps {
    // 分区内 1024 格四邻域 BFS 标分量（门/传送门不穿，另记 Portal）
    // 公共边扫描：每对相邻分区每 (profile, layer) 至多保留 4 条最小代价 Portal（双向生成）
}
// find_path: 同分区且同分量 → 局部 A*(budget=384)；跨区 → 粗图判连通（不连通即 No）→ 粗路线 + 段内 A*(256/段) → LOS 拉直
```

- **失效**：每分区带 `revision: u32`；地形/建筑修改 O(1) 标脏本格/邻格与本分区及 8 邻分区的门户；`comp` 按需（查询/粗图重建时）懒重算，不做跨分区并查集的分裂维护（`07-keeperrl:sectors.cpp:38,98` 的增量扇区强但复杂；`06-rim-rs:region.rs:22,152,202,442` 的 12×12 `Regions`/Portal/`traverse` 上限 BFS 可作对照）。粗路线缓存 `(from_part, to_part, profile, layer) → Vec<PartId>` 用 LRU，分区 rev 变即失效。
- **内存**：`comp: [profile][cell] u16`，1024² / 32² = 1024 分区 × 1024 格 × 2 B = 2 MB/profile；按 `CACHE_COMPS=1024` 懒计算，不预计算全部 profile。
- **失败语义**：段内 A* 返回 `Unknown` 要重试/改次优 Portal，仍失败 → `Unknown`；`No` 仅在粗图不连通/同分区异分量时给出。粗图 Dijkstra 平局按 `(part_id, comp_id)` 升序。近似路径在观察器如实标“近似”。

### 8.6 共享目标反向流场

```rust
// FlowKey：任何一项变化都换新场
key = hash(goal_set_hash, profile_id, layer, blockers_hash, region_id, min_chunk_rev)
pub struct FlowField { pub key: u64, pub region: Rect, pub dist: Vec<u32>, pub next: Vec<u8>, pub built_tick: Tick }
// build：目标格 dist=0 入堆/队列 → 8 邻反向扩展（不穿角）→ dist[nb] = d + step；next[nb] = nb→c 的方向码（255=不可达/目标）
// 发布：同模拟线程按固定工作量分帧（如每 tick 固定 4096 节点；完成 tick 由固定节点数决定，〔R0:R0-DEC-13〕；墙钟毫秒仅遥测/降级触发）；完成后 Arc<FlowField> 原子替换发布；
//       查询：step = next[cur]；提交前复核 grid.step(cur, step)；每步不信任缓存。
const FLOW_CACHE_MAX: usize = 8;  // 1024² 约 5 MB/场；256² 约 320 KB/场
```

- **共享目标集**：回城/取水/觅食点/逃难点/集结/商队目标；只服务“同一目标集合 + 同一 profile + 同一 layer + 同一区域”。
- **实测盈亏平衡**：256² 单目标全图 BFS 建场 median 1.96 ms / p95 2.40 ms（p95 满足 ≤8 ms 目标），回溯 0.5–0.8 µs；“1 次建场 ≈ 5 次长距 A*（≈230 次短 A*）”→ 同一目标在缓存窗内 ≥5 个查询就走流场（`prototype-results.md` 流场条目）。生产版用 10/14 代价 Dijkstra 会比 BFS 慢 `[待验证]`。
- **反例**：`12-mindustry:ControlPathfinder.java:126-130,1205-1210` 主线程读、寻路线程写同一 `LongMap`（源码注“very dangerous usage” + `catch(Exception ignored)`）；`12-mindustry:Pathfinder.java:26,28,111,217,545` 是正例（`maxUpdate=8ms`/`updateFPS=60`——二手报告误写 12 ms/30 FPS，12 ms/30 FPS 属 `ControlPathfinder.java:82,84`；`refreshIntervalMs=100`；`completeWeights` 发布；`cache[256][maxCosts][maxFields]` 硬编码上限）；`09-goblin-camp:Source/Entity/NPC.cpp:1740` 寻路线程上限 12 且非池化、超限同步回主线程是反例。本项目默认**同模拟线程分帧**；若未来专用服务器改用后台，只允许“私有缓冲写完 → 原子发布只读 `Arc`”。

### 8.7 `PathQueue` 与失败降级梯

```rust
pub struct PathQueue { pub buckets: [Vec<PathReq>; 4],   // 0 紧急(逃/战) 1 工单/移动指令 2 常规 3 闲逛
                       pub in_flight: FxHashMap<PermId, JobSlot> }  // 每实体在途 ≤1；新请求替换旧请求
pub struct PathReq { pub id: u64, pub entity: PermId, pub from: Cell, pub to: Cell, pub layer: Layer,
                     pub profile: u8, pub kind: ReqKind, pub issued: Tick, pub deadline: Tick, pub retries: u8 }

fn tick_path_budget(now: Tick, budget_us: u32 = 1000) {     // BUD-PATH：常规 0.20–0.40 ms 摊销、规划内峰值子预算 0.50 ms；1.0 ms/tick P95 为峰值上限/硬守卫（〔R0:C-04/STG-4P、BUD-PATH、GATE-08〕）
    while elapsed_us() < budget_us {
        let Some(req) = pick_next_by_priority_and_age() else { break };
        let slot = in_flight.entry(req.entity).or_default();
        match astar.poll(&mut slot.job, grid, SLICE_EXPANSIONS /*64*/) {
            Pending => slot.keep = true,
            Found(cells) => { slot.emit(cells); in_flight.remove(&req.entity); }
            No => { slot.emit(No); record_unreachable(&req); }
            Unknown => { slot.expanded += 64; if slot.expanded >= MAX_ASTAR { degrade(&req) } }
            Cancelled => { in_flight.remove(&req.entity); }
        }
    }
}
```

**预算与降级口径（`〔R0:C-04/§4.2.1、§4.2.3、GATE-08、DEG-03/04〕`）**：路径消耗在阶段 4 `Planning` 内按 `BUD-PATH` 执行——**1.0 ms/tick P95 为峰值上限/硬守卫**，常规按 0.20–0.40 ms 摊销、规划内峰值子预算 0.50 ms；`path_ms >0.40 ms`（常规）或 `>0.50 ms`（规划峰值子预算）即节流/分帧（`DEG-03`：闲逛降级直线/丢弃、64 扩展分片、`MAX_PENDING_REQUESTS=4096` 拒低优先级、记 `path_backlog`）；`path_ms_p95 >1.00 ms` 熔断本 tick 新请求、只续在途、按优先级抢占（`DEG-04`），不产生非法步。

**失败降级梯**：0 相邻/直线快路径（同层且 LOS 全可走，整数 DDA 超覆盖，对角过角检查，终点不可走先吸附最近可站点 `SNAP_RADIUS`）→ 1 路线缓存命中且未失效 → 2 局部 A*（384，分帧）→ 3 `Unknown` 且 goal ∈ 共享目标集：查/建流场，未就绪用旧场（标 Age）→ 4 仍 `Unknown`：32×32 分区粗搜 + Portal + 段内细化（256/段）→ 5 仍 `Unknown`：本 tick 不动，`BlockedReason::Unknown`，退避 5–8 tick（指数上限 60）→ 6 `No`：`BlockedReason::Unreachable`，效用重评换目标；同目标 3 次失败黑名单 180 tick → 7 紧急且无路：局部避障（Context Steering 12 方向远离威胁）+ 直线尝试，绝不返回非法步。`MAX_PENDING=4096`、`PER_ENTITY_IN_FLIGHT=1`；低优先级（闲逛）可丢弃或降级为直线；紧急请求可抢占低优先级预算。首步提交前 `can_contact(cur, next)` 复核。`BlockedReason { Unreachable, Unknown, Stale, Cooldown, NoStep }` 进调试面板与决策解释。

### 8.8 失效与缓存：三类失效源分离

```text
Chunk.rev          : u64   // 地形/建筑/植物等世界内容修改，完整递增（每块 32×32）
Blockers.hash      : u64   // 火场/敌对单位/施工区等临时阻断，独立哈希，不进 Chunk.rev
RouteKnowledge.v   : u32   // 个人已知地图版本（桥断/修好/新路、已知火、分区），仅个人规划混合
FlowKey  = hash(goal_set_hash, profile_id, layer, blockers_hash, region_id, min_chunk_rev)
RouteKey = hash(from, to, profile_id, layer, regions_hash, blockers_hash)
RouteCache.get_valid：命中后校验路径经过的 chunk.rev 未超构建时；每 K=8 步 validate_remaining；每步 can_contact
失效：rev[part] 变 → 重算该分区 comp + 相邻 portal + 经过该分区的粗路线缓存条目
```

- 派生缓存（`PathGrid`/`Regions`/`RouteCache`/`FlowField` 派生量/`KnownGrid` 派生量）**一律不入档**（`#[serde(skip)]`），读档按最新 rev 懒重建（`06-rim-rs` 存档排除 `path_grid`/`regions` 等的 REPORT §(8)；`〔R0:C-01/INV-05〕` 要求任何热层写经唯一入口并 bump `Chunk.revision`）；个人黑名单/退避计数/个人知识属纯数据：信念/个人所知入段 12 `beliefs`（`〔R0:C-03/SAVE-12〕`），工单/ops 入段 11（`SAVE-11`）。
- 锚点：`14-space-station-14:PathfindingSystem.cs:227`（`DirtyChunk`）；`12-mindustry:Pathfinder.java:111,191`（100 ms 节流）；`ControlPathfinder.java:85`（1 s 失效检查）；`35-dfhack:library/include/modules/MapCache.h:332-336`（5 脏位 + `WriteAll`）；`36-df-structures:df.block.xml:276-299`（`path_cost/path_tag/walkable`）、`df.world.xml:717`（`reindex_pathfinding`）；`01-ashfolk` 导航不入档、读档全量 `rebuild()`（注意水位变化全量重建是其缺点）。

### 8.9 影响图：只做打分与 steering，不进寻路代价

```text
粗格：CELL=4 或 8；1024² → 256² 或 128²；i16 量化，分来源缩放与钳制
双缓冲：tick t 读 old、写 new；来源事件在阶段 2 写入 new（火/敌对/巨兽/领地/战斗）
new[x,y] = clamp_i16( old[x,y] * DECAY + Σ_s strength_s * kernel((x,y) - pos_s) )
DECAY = 0.995–0.999/tick 或每 8 tick 一次（DECAY_8 = DECAY^8）；用定点/查表避免 f32 漂移
读取：danger(cell) = new[cell/CELL]；Context Steering 12 方向：interest[i] = max(0, dot(dir_i, to_target))
      chosen = argmax_i ( interest[i] - DANGER_WEIGHT * danger[i] )
```

- 用途限定：① 效用里的 `exposure/danger` 打分；② Context Steering 的 `Danger[12]`；③ 狩猎压力/聚落吸引力等宏观粗格读数。**不进**逐格 A* 代价、`PassGrid::step()`、流场权重。
- 置信度与依据：项目群无完整 AI 影响图实现（仅 `12-mindustry` `AvoidanceProcess` 双缓冲避让势场、`15-ss14-docs:npcs.md:113-114` 的 12 方向 `Interest − Danger`、`18-cataclysm-dda:scent_map.cpp:59,81` 的无风气味场、`20-powder-toy` `CELL=4` 粗格）；因此衰减率/扩散核/来源强度均为 `[设计]`、低置信，须原型调参；影响图不进 `world_hash` 或按整数四舍五入后入哈希。若采用，必须随火/单位/领地事件更新，否则“过期误导”。

### 8.10 多 Z 层、个人知识（`KnownGrid`）与移动能力

`KnownGrid` 包装 `PassGrid`，只暴露“该实体已知的桥/路/火/分区”；知识更新事件携带 `(cell, flag, version)`；规划用 `KnownGrid`，提交时用真实 `PassGrid` 复核（知识过期可接受但需可解释）。与第 05 章的 `Belief` 同步字段。多 Z 层用 `Layer` 枚举 + 2D 网格 + 显式 `Transfer`；Cave/Sky 稀疏；飞行在 Air 层用同一 A*（`climb_dm=600` 限制单步爬升，`altitude` 单独维护）；`Profile` 增 `door/dig/clearance/fly_min_alt`；`Burrow` 只在 `dig=true` 时可走“可挖”代价 30 格。

### 8.11 参数总表与实测基线

| 参数 | 建议值 | 来源/备注 |
|---|---:|---|
| `BUCKET` / `PART` / `LAYERS` | 8 格 / 32 格 / 6 | 草案 09；Mindustry 簇 12 对照；Veloren Region 512 |
| `C_STRAIGHT` / `C_DIAG` | 10 / 14 | 草案 09；`06-rim-rs` 速度换算 `clamp(60/speed,1,450)` |
| `ASTAR_BUDGET_DEFAULT` / `MAX` | 384 / 2048 扩展 | 草案 09；仅短距局部 A* 适用（原型长距 2525 median） |
| `SLICE_EXPANSIONS` | 64/次 poll | 研究稿 §4.9；Veloren 每帧 250–750 对照 |
| `BUD-PATH` 路径预算 | 常规 0.20–0.40 ms 摊销（取 0.30）；规划内峰值子预算 0.50 ms；**1.0 ms/tick P95 为峰值上限/硬守卫**；>0.40/0.50 节流、>1.00 熔断 | `〔R0:C-04/STG-4P、BUD-PATH、GATE-08、DEG-03/04〕`；SS14 3 ms/256 请求对照 |
| `MAX_PENDING_REQUESTS` / `PER_ENTITY_IN_FLIGHT` | 4096 / 1 | 研究稿 §4.9 |
| `RETRY_MIN/MAX` / `BLACKLIST_TICKS` | 5 / 60 tick；180 tick | 研究稿 §4.9 |
| `FLOW_REGION` / `FLOW_CACHE_MAX` | 256×256 / 8 场 | 256² 约 320 KB/场 → ≤2.6 MB |
| 流场构建预算 | 固定工作量分片（如每 tick 固定节点 4096；完成 tick 由节点数决定）；墙钟（8 ms/场、`Pathfinder` 8 ms/60 Hz、刷新节流 100 ms）仅作遥测/降级参考 | `〔R0:R0-DEC-13〕`；源码核验 `12-mindustry:Pathfinder.java:26,28,111` |
| `CACHE_ROUTES` / `CACHE_WAYPOINTS` / `CACHE_COMPS` | 2048 / 524,288 / 1024 | 草案 09 §1.2 |
| 重开余量 | `ceil(C_STRAIGHT*0.8)=8` | `06-rim-rs:path.rs:351` |
| 影响图粗格 / 衰减 | CELL=4–8，i16，DECAY 0.995–0.999/tick 或每 8 tick 一次 | `[设计]` |

**实测基线（`prototype-results.md` / `PERF_BUDGET.md` EV-P07…EV-P12、EV-P15，i7-12700H/20T·Win11，仅量级）**：空间哈希半径查询 1.0–1.1 µs（EV-P08）；10 万点构建 3.29 ms、10k 外推 0.33 ms（EV-P07）；动态操作 46.6 ns/op（EV-P09）；A* 短距 median 8.6 µs / p95 27.8 µs（扩展 P95 220），长距 median 381 µs / p95 1.38 ms（扩展中位 2525）；流场 256² 建场 1.96 ms / p95 2.40 ms、回溯 0.5–0.8 µs；CA 1024² 全量 1.79 ms（撞 4 ms 预算 45%）、2048² 7.74 ms；调度 D（分频分组）0.103 ms/tick。**注意**：原型是 256²、20% 随机障碍、二叉堆+懒删除+epoch，无 32×32 分区、无 10/14 代价 Dijkstra、无 CSR；`prototype-results.md` 的数字只说明量级，不作验收阈值。

**不采用**：JPS/JPS+（零实现、均匀代价假设不成立；`06-rim-rs` ESSENCE 仅一句建议）；D* Lite（零实现）；Widelands 式“寻路状态内嵌图节点”（`13-widelands:src/economy/routeastar.h:67` 明言同经济不可并发两场寻路）；把影响图塞进 `PassGrid`；把 `Unknown` 退化成 `No`；`HashMap` 迭代序参与平局；`hashbrown` 随机种子影响结果。


---

## 9. AI 与寻路性能预算、可观测性与测试验收

### 9.1 预算与指标

**性能数字唯一来源**为 `synthesis/blueprint/PERF_BUDGET.md` v1.1 与 `evidence-ledger.md` v1.2（EV-P01…EV-P35 已合入 §7.2；【原型实测·开发机】口径，含“50% 背景负载/3 次中位”限制）；**预算口径与阶段分配唯一权威**为 `〔R0:C-04〕` v0.3.1：**逻辑预算 = 固定工作量（活跃块数、元素格数、A* 扩展节点数、评估次数、请求条数），墙钟毫秒仅作验收目标/降级触发/遥测**（`〔R0:R0-DEC-13〕`、`〔R0:C-04/§4 引言〕`）。旧 `PERF_BUDGET.md` §3.3 九行阶段分配（含 2b 单列、总 4.5–4.6 ms、路径 ≤0.50 常读）**已废弃**（GAP-P17 由 `〔R0:C-04/§4.2.1〕` 关闭）；GAP-P15（2b 元素层 0.50 ms/粗格气候 <2 ms）与 GAP-P18（整机基准）仍 `[待实测]`。未出实测的项（整机 AI 效用/规则求值、10/14 代价 Dijkstra 流场、32×32 分区长途、CSR 重建、脚本决策耗时）一律写 `[待实测]`，不得用估算冒充实测。

以草案 13 §1.3 的四档（小/默认/大/压力）为外框，新增内容档 C0（约 40 物种/1,000 规则）、C1（150/5,000）、C2（300+/10,000+）；M-01 门槛：物种 40→≥120→300–500、可求值规则 20k–50k；规则求值成本应随“每 tick 实际求值的规则条数”线性增长而不是随规则表总条数。过程指标写进 bench JSON：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier{L0,L1,L2,L3}`、`active_chunks`、`spatial_rebuilds`、`deferred_evals`、`job_accounting`。

| 档 | 地图 | 具名个体 | 统计群体（单位）/抽象人口（仅压力档） | 物种/规则 | 单步 P95 | 单步 P99 | 稳态内存 |
|---|---|---|---:|---|---:|---:|---:|
| 小 | 512² | 500 | 5,000 | C0 | ≤2 ms | ≤4 ms | ≤192 MiB |
| 默认（`TIER-02`） | 1024² | 2,000 | 20,000 统计群体（单位） | C1 | ≤4 ms | ≤8 ms | ≤512 MiB |
| 大 | 2048² | 8,000 | 80,000 | C2 | ≤8 ms | ≤16 ms | ≤1 GiB |
| 压力（`TIER-04`） | 2048² | 20,000 | 200,000 抽象人口（AbstractCitizen，仅本档显式标注） | C2 | ≤12 ms（尽力） | ≤24 ms | ≤2 GiB |

阶段预算见 §1.3 与 `〔R0:C-04/STG-*〕`：1024² 默认档**常规负载 2.32 ms（各阶段典型之和）/ 峰值负载 4.00 ms（单步 P95 上限，P99 ≤8 ms）**；`Planning` 峰值 0.80 ms = **4u 0.30 + 4p 0.50**（常规 0.50 = 0.20 + 0.30）；`PathQueue` **1.0 ms/tick P95 为峰值上限/硬守卫**、常规 0.20–0.40 ms 摊销（`〔R0:C-04/§4.2.1、STG-4U/4P、BUD-PATH、GATE-08、DEG-03/04〕`）；旧“路径 ≤0.50 常读 + 规划 1.00”写法不得再引。降级触发 `DEG-01..07`（`〔R0:C-04/§4.2.3〕`）：路径 `path_ms >0.40`（常规）或 `>0.50`（规划峰值）节流/分帧，`path_ms_p95 >1.00` 熔断新请求，不产生非法步。回归门槛（`〔R0:C-04/GATE-09/10〕`）：相对上一已接受基线 P95 退化 >10%，或 `alloc_per_step.p95` 从 0 变非 0，或 `unknown_rate > 5%`，或 `rules_evaluated_per_tick` 异常放大 → CI 失败，必须同提交附决策笔记。`ctx` 无界面基准须标注 CPU/GPU/RAM/OS/电源模式/构建哈希/线程数/种子/是否 release。

### 9.2 测试与验收清单

| 层 | 断言/场景 | 入口/门禁 |
|---|---|---|
| 属性测试（proptest） | `Table` 句柄/世代回绕；空间索引 vs 穷举；A* vs Dijkstra（随机网格/随机 profile）；流场 vs Dijkstra；`due()` 与逐 tick 串行等价；`Node` 全序 | 每次提交（小样本） |
| 快照（insta） | RON 校验错误文本、A* 路径、事件日志片段、tick trace、`world_hash` 稳定值 | 每次提交 |
| 因果成对 | 每关系/物种自动生成“触发/阻止/迟到失败”三组场景；狼追鹿+人避险（V1） | 每次提交 |
| 守恒不变量 | 四本账 + 预留不变量（无孤儿/无重复占用/无泄漏）+ 空间索引不变量（桶内 ID 升序、覆盖层一致）+ 任务账目守恒 | `debug_assert!` + `--audit N` |
| 重放确定性 | threads 1/8（1T vs 8T 同哈希，`GATE-03`）、batch 1/2/5、step-callback、跨进程；双实例逐 tick checksum；阶段 checksum；LOD 切换顺序不同终态哈希一致（`GATE-04`）；跨 `data_hash` 必须失败（`GATE-15`） | `wb_headless replay/determinism` |
| 长跑 | 三种子 20,000 tick；观察者一致性（一直观察 vs 从未观察摘要一致）；LOD 提升/降级一致性；rtsim 与精算边界 | 每晚 + 发布前 |
| 混沌/故障注入 | 随机命令流 + 随机地形编辑（拆桥/点火/筑墙）+ 随机死亡/出生/LOD 切换/请求风暴；断言不 panic 且不变量成立 | 每晚 + 发布前 |
| 寻路专项 | 分帧结果与整次 A* 一致；`Unknown` 不产生非法步；“改一格 → 缓存/流场/分区失效”属性测试；命中路线缓存后地形变化仍正确；`alloc_per_step` 零分配 | `wb_path` 测试集 |
| demo 剧本 | V1（狼追鹿+人避险）、V2（采集→搬运→入仓，满仓拒绝有原因）、V3（拆桥绕行与修桥回归：下一 tick 失效并绕行、修桥后 ≤3 tick 回归）、V4（龙掠城 600 tick + 读档续跑逐字段一致）、V6（300 物种/10,000 规则 2,000 tick 过 `validate` 且在预算内） | `wb_headless scenario --run` |

**验收通过判据**：① `cargo tree -p wb_sim -e normal` 无 Bevy/IO/脚本依赖且 `wb_script` 不出现在任何 crate 依赖（保留名门禁，`〔R0:C-03/CRATE-15、C-04/GATE-02/13〕`）；② `validate-content` 全过且无未读字段（`〔R0:C-03/CRATE-03〕`）；③ 默认档 **1024²（1,048,576 格）** + 2,000 具名个体 + 20,000 统计群体（单位）10 Hz 单步 P95 ≤4 ms（峰值；常规 2.32 ms；目标，按实测记录差距，`〔R0:C-04/TIER-02、GATE-09〕`）；④ 同种子 2,000 刻哈希一致、`--threads 1/8` 一致（`GATE-03`）；⑤ 路径 P95 ≤1.0 ms（峰值上限/硬守卫）、常规 0.20–0.40 ms 摊销、`unknown_rate ≤5%`（`〔R0:C-04/GATE-08、DEG-03/04〕`）；⑥ 任务账目守恒与预留不变量长跑零违例；⑦ LOD 顺序无关测试通过（`GATE-04`）；⑧ `wb_headless bench` 指标见 `〔R0:C-04/§4.7〕`（含 `path_backlog`、`deferred_evals`、`speed_achieved`、`backlog_ticks`、`elem_backlog`）。

### 9.3 避坑清单（时间/实体/AI/寻路合并）

1. 用帧间隔/墙钟/`ElapsedGameTime.Milliseconds` 驱动规则或自动保存（`13-widelands:game.cc:883-886`、`08-dwarfcorp:WorldTime.cs:71`、`02-gaia-maker:manage_planet.rs:79`）→ 固定 tick + 世界钟 + 时间轮。
2. 倍速放大 dt（`23-thrive` `WorldTimeScale`、`12-mindustry` 可变 delta）→ 只多跑 tick + 上限 + 欠账钳制 + `achieved_speed`。
3. 每 tick 全量扫描/全图分配（`01-ashfolk:docs/plan.md:48-79`；`20-powder-toy:src/simulation/Simulation.cpp:692-702`（700 行 `new char[XRES*YRES]`，612×384=235,008 B，非 3132–3136 的 `flood_water` 调用）→ 活跃集 + 脏区 + 分频 + 复用缓冲。
4. 同刻全实体触发（无错峰）→ `(stable_id, tick)` 纯函数相位；禁运行时 `rand()%N`。
5. 时间轮桶宽/回绕不入档；`sleep` 协程做延迟（`28-cultivation-world-sim` 跨月 Task 不取消）→ 定时事件可序列化、带到期与代号。
6. 相机 LOD 破坏可复现（`06-rim-rs:camera.rs:30-42`）→ 模拟 LOD 由持久状态决定，回放锁档位。
7. 声明字段不接线（`11-porcupine-fork:NeedState.cs:19-47`、`27-neighborly:business.py:308-310`）→ 唯一写入口 + 端到端测试。
8. 纯概率抽签缺冷却/互斥（`27-neighborly:plugins/default_events.py:607-725`）→ 冷却/互斥/候选索引/`parent_event_id`。
9. 先 `RemoveAt` 再判断（`10-project-porcupine:JobQueue.cs:114-153`）→ 先匹配后移除 + 账目守恒。
10. 每候选一次 A*（`06-rim-rs:work.rs:211-233,562-569`）→ 区域/分量预筛 + 多源 A* + 流场。
11. 改一格就重建整图/整场（`06-rim-rs:refresh_path_grid`、`12-mindustry:Pathfinder.java:201` 自注“super slow”）→ revision 分区懒重算 + 三类失效源。
12. 主线程读、后台线程写同一 Map（`12-mindustry:ControlPathfinder.java:126-130`）→ 发布式只读或同线程分帧。
13. 寻路线程非池化/超限同步回退（`09-goblin-camp:NPC.cpp:1740`）→ 固定预算队列。
14. `Unknown` 当 `No`（`16-veloren:astar.rs:47,57,62`、`14:PathfindingSystem.cs:123`）→ 三态/四态严格区分。
15. 路径只验第一步/永不复核（草案 09 §8.3 前作教训）→ 路线缓存版本 + 每 K=8 步校验 + 每步 `can_contact`。
16. 寻路状态写在全局节点导致不可重入（`13-widelands:routeastar.h:66-67`）→ 状态归请求/实例，`epoch` 复用。
17. 每次搜索 O(area) 分配/清零（`06-rim-rs` 报告 §4.5 `path.rs:357-368`）→ `g/parent/stamp` + epoch。
18. 包围盒过小（`18-cataclysm-dda:pathfinding.cpp:560` `pad=16` 自嘲）→ 不裁剪或分区粗图替代。
19. 线性扫描替代空间索引（`05-stella-dei:planet.zig:667-679`、`06-rim-rs:sim.rs:469-485`）→ 桶 + 占用表 + 位图。
20. 缓存未接入或永不失效（`10-project-porcupine:Pathfinding/Cache.cs` 全库无调用）→ 接入点 + 命中/失效率指标 + 一致性测试。
21. 影响图当寻路代价（缓存键爆炸；不同物种危险观不同）→ 只打分/steering；火/敌对作为 `Blockers` 独立哈希。
22. 术语误用与不存在的能力：把 `07` 效用栈称 GOAP、`08` Task/Act 称 GOAP、写“某项目用 JPS/影响图”（42 份材料 GOAP/JPS/D* Lite 零实现）→ 按项目写准原名，“设计建议”与“已有实现”分开。
23. 流场/缓存维度硬编码队伍/目标上限（`12-mindustry:Pathfinder.java:98,217` `Flowfield[256][maxCosts][maxFields]`）→ 可增长容器或显式上限入文档。
24. 迭代中增删实体/重排容器（`23-thrive` 强制 `CommandBuffer`/删除队列）→ `DeferredOps` 阶段末应用。
25. 自动演化/后台计算混入主状态且不保证确定性（`23-thrive:AutoEvoRun.cs:57-60`、`24-alien:CudaNumberGenerator.cuh:114-130`）→ 显式种子 + 外部效果账本（第 04 册）。

---

## 10. 开放冲突与重访信号

本册已按 `synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1（2026-12-18，M-09 批量裁决勘误）** 对齐并做 R0 引用补齐（字段 §1.2–1.4、`SystemId` §2.2、分频/时间轮 §2.3、crate §3.1、存档段 §3.4、预算 §4.2/§4.2.1/§4.2.3、类型 TYPE-13/14/15/17/19/31/35）；原“时间轮桶数”与“流场切片按节点还是按墙钟”两项已分别由 `〔R0:R0-DEC-11、R0:C-02/WHEEL-01〕` 与 `〔R0:R0-DEC-13〕` 关闭，不再列为开放冲突。当前遗留 3 项（open_conflicts = 3）：

1. **LOD“玩家聚焦某聚落”实现**（研究稿 Q-03，仍开放）：镜头不得改规则档位；若玩家想高保真观察某聚落，本册建议用显式“关注”命令（进命令日志与存档）。这涉及第 05/13/19 册（渲染/UI/性能），待主进程确认命令语义与 UI 入口。
2. **影响图覆盖薄弱**（T69）：仅有避让势场/文档旁证，参数为 `[设计]` 低置信；若首版实现成本高，可推迟到 P2 并退回简单距离/威胁打分（不影响寻路与 AI 主干）。
3. **未实测项**：`03-worlds` “1000 年/秒”、`14-space-station-14` 大气/HTN 实战 P95、`16-veloren` 离屏 NPC 总量、2b 元素层 0.50 ms/2048² 1.50 ms、整机 `wb_headless bench`（GAP-P15/P18）等均为 `[推断]/[待实测]`；本册引用仅作机制对照，不作验收依据。

**重访信号**：① 基准显示寻路常规摊销 >0.40 ms 或峰值 `path_ms_p95 >1.0 ms`、长距 `Unknown` 比例升高 → 先按 `DEG-03/04` 节流/分帧并调 `SLICE_EXPANSIONS`/分区粒度/流场目标集，仍不行再评估 HPA* 粗路线缓存或专用服务器后台发布；② 出现大量 `Stale`/穿墙/走进火 → 检查三类失效源与 `Blockers` 哈希；③ 玩家高频改地形卡帧 → 分区/流场改固定节点分片 + 脏块；④ 分频注册表周期与 04/06/08/13 冲突 → 只改 `wb_data/freq.ron` 并 bump `data_hash`（先走 `〔R0:C-02/§2.3〕` 表）；⑤ 若 L2 跨平台确定性立项 → 把 §4 需求/效用/转向的查表与 Q12 全面定稿并跑 libm 容差对拍；⑥ 若引入 3D 体素/洞穴核心玩法 → `Layer`+稀疏层升级为体素分块 3D `poll` 并保留能力表；⑦ 若 I-01 C-lite 重访通过 → 按 `〔R0:C-03/CRATE-06、C-04/BUD-SCRIPT、GATE-13〕` 建 `wb_script` 并补 `prototype/script-bench`；⑧ 若 `2048²` 2b 或整机基准实测超 `〔R0:C-04/STG-*〕` 设计值 → 走 R0 §5.3 变更流程调数不改行号。

---

## 自研落地清单（Must/Should/Nice）

### Must（P0，首个可玩闭环前必须落地）

| # | 动作 | 技术方案 | 参考锚点 | 工作量/风险 |
|---|---|---|---|---|
| M1 | 冻结 `TimeConfig` + 8 阶段骨架 + 常量表 | `TICK_HZ=10`（100 ms）、`YEAR_TICKS=400`、`SEASON_TICKS=100`、`MONTH_TICKS=40`（账期月）、`DAY_TICKS=240`（仅相位/光照）、速度档 `[1,2,4,8,16]`、8 阶段表（名称/预算逐字取 `〔R0:C-02/STAGE-*、C-04/STG-*〕`） | `〔R0:C-02/§2.1、C-04/STG-SUM〕`；`01-ashfolk:tick.ts:1-3`；`06-rim-rs:sim.rs:729-882` | 1 人日/低 |
| M2 | 固定步双时钟 `advance` + 命令队列 | §1.2 伪代码；`cmd{seq,epoch,kind}`、去重/校验、失败仅告警；`achieved_speed` | `01-ashfolk:simulation.ts:578-659`；`06-rim-rs:sim.rs:654-682`；`13-widelands:cmd_queue.h:53-73` | 2 人日/中 |
| M3 | 分频注册表 + 哈希/取模相位 | `FreqSpec/due`（`variant`/`Hash(u32 salt)`/`phase_in_step 1..=8`/`budget_key`）+ `wb_data/freq.ron` + `data_hash`；`SystemId` 数值只取 `〔R0:C-02/§2.2〕`（含 `PATH_TIE` 0x008E 等；不自造） | `〔R0:C-02/§2.2–§2.3〕`；`06-rim-rs:hash.rs:8-39`、`sim.rs:1356-1460`；`16-veloren:npc_ai/mod.rs:97` | 1.5 人日/中 |
| M4 | 4096 桶时间轮 + `ScheduledOp` | §1.5；`WHEEL_BUCKETS=4096`；桶数组不单独存档、由段 16C `ScheduledOp` 按 `due_tick % 4096` 重建；`serial` 单调入档；取消墓碑；同键合并 | `〔R0:C-02/WHEEL-01、C-03/SAVE-16〕`；`13-widelands:cmd_queue.cc:73-129`；`07-keeperrl:time_queue.h:49-74` | 2 人日/中 |
| M5 | 预算续跑基础设施 | `Budgeted/Resumable`；固定节点分片；接入 1–2 个最重系统 | `14:AtmosphereSystem.Processing.cs:620,682,700`；`33:ZhuluYearDriverPatch.cs:19-149` | 3 人日/中 |
| M6 | 实体双轨 ID + `Table<T>` + 热列/旁表 | `Handle{idx,gen}`、`PermId(u64)`、`Roster/Fauna/SideTable`、`DeferredOps`、`kill_entity` 唯一入口 | `24-alien` 稳定 ID；`16-veloren:actor.rs:43`；`23-thrive:WorldSimulation.cs:447,822` | 3–4 人日/中 |
| M7 | 四档 LOD + 持久分区 + 提升/降级三闸门 | `tier` 列入档、迟滞、守恒断言、`TierChanged` 事实；镜头不动规则 | `16-veloren:tick.rs:521-537,653-670`；反例 `06-rim-rs:camera.rs:30-42` | 3–5 人日/中高 |
| M8 | 个体心智内核（需求/Thought/技能/信念/Intent） | 千分比/Q12；阈值表；Thought 可逆；Belief ≤32；抢占表 0–4；`reason`/`think_trail` | `36-df-structures:df.personality.xml:1326-1414`；`08-dwarfcorp:DwarfThoughts.cs:58-66` | 3–5 人日/低中 |
| M9 | `AgentFacts → Selector → Job → Driver → Reservation` 五件套 | 效用/权重选择 + 纯数据 Job（`JobStep` 8 变体）+ JobKind 分桶 driver + 声明式预留（`Reservation` 六类，`RESERVE_TTL=400`，16 tick `JOB_CYCLE` 巡检）+ `(owner, job_id)` 对称释放 + 先匹配后移除；权重表按 I-02 B0 入 `wb_data` `weights.ron` | `〔R0:C-03/TYPE-31、C-02/SYS-0034/0053/0066、R0-DEC-12〕`； `06-rim-rs:think.rs:48-97,288-314`、`work.rs:129-173`、`reservation.rs:48-348`；`07-keeperrl:monster_ai.cpp:1224-1262`；`01-ashfolk:job.ts:77-84` | 5–8 人日/中高 |
| M10 | `wb_path` crate：`PassGrid`、8×8 CSR 空间桶、位图、占用表 | `SpatialIndex`、`BlockPresence`、`Occupancy`、排序输出、覆盖层重建阈值 | 草案 09 §2；`24-alien:ObjectGrid.cuh:62-63`、`OccupancyGrid.cuh:11,24-29`；`prototype/sim-core/src/spatial.rs` | 3–5 人日/中 |
| M11 | 局部 A* `poll(64)` + 三态 + 预算 384/2048 | 整数代价、octile、`Node` 全序、`DIR8`、穿角、`stamp/epoch`、`Unknown≠No` | `06-rim-rs:path.rs:14,71,218,350-355`；`16-veloren:astar.rs:47,158`；`prototype/sim-core/src/path.rs:132,151,244` | 4–6 人日/中 |
| M12 | `PathQueue` + 失败降级梯 + `BlockedReason` | 4 桶、`BUD-PATH` 常规 0.20–0.40 ms 摊销/规划峰值 0.50 ms/1.0 ms 峰值上限硬守卫、每实体 ≤1、退避/黑名单、`path_backlog`、调试面板 | `〔R0:C-04/STG-4P、BUD-PATH、GATE-08、DEG-03/04〕`；`14:PathfindingSystem.cs:71,78,123`；`01-ashfolk:movement.ts` 的 `futileReplans` | 4–6 人日/中 |
| M13 | 确定性测试基线 | 同种子两次/`--threads 1,8`（1T vs 8T 同哈希，GATE-03）/batch 1,2,5/双实例/跨进程；每 50 tick StateHash（`SYS-0086`）；`alloc_per_step==0`（GATE-07） | `〔R0:C-04/GATE-03/07/15〕`； `17-project-alice:tests/determinism_tests.cpp:95-119`、`system_state.cpp:5592-5627`；`13-widelands:game.h:67-107` | 2–3 人日/低 |

### Should（P1，首个可玩版本内）

| # | 动作 | 技术方案 | 参考锚点 | 工作量/风险 |
|---|---|---|---|---|
| S1 | 32×32 分区连通 + Portal 粗图 + 粗路线缓存 | §8.5；分区 rev 懒重算；Portal ≤4；段内 256 预算；近似标注 | `06-rim-rs:region.rs:22,152,202,442`；`12-mindustry:ControlPathfinder.java:88`；`01-ashfolk:land-areas.ts:499` | 5–8 人日/中高 |
| S2 | 反向流场发布器 + 共享目标集 | §8.6；固定节点分片（完成 tick 由节点数决定，`〔R0:R0-DEC-13〕`）；`Arc<FlowField>`；`FLOW_CACHE_MAX=8`；查询复核 `grid.step` | `12-mindustry:Pathfinder.java:26,28,111,217,545`；原型 `path.rs:273,292` | 4–6 人日/中 |
| S3 | 动态障碍与三类失效源 | §8.8；`Chunk.rev`/`Blockers.hash`/`RouteKnowledge.v`；`RouteCache` 校验；派生不入档 | `14:PathfindingSystem.cs:227`；`35-dfhack:MapCache.h:332-336`；`36-df-structures:df.world.xml:717` | 4–6 人日/高 |
| S4 | 宏观人生事件系统（补五件事） | 注册式 `LifeEvent`；冷却/互斥/候选索引/每周期 N=1/`parent_event_id`；事件史先写后执行 | `27-neighborly:systems.py:782-835`、`life_event.py:288-331`；`plugins/default_events.py:607-725`（反例） | 4–6 人日/中 |
| S5 | 有界匹配 + 小队/派系触发器 | 每桶 ≤20 匈牙利 + 代价堆；`Squad/Order` 轮转；触发器表 + 冷却 | `09-goblin-camp:JobManager.cpp:376-518`、`Squad.hpp:31-52`；`07-keeperrl:village_behaviour.cpp:169-256` | 4–6 人日/中 |
| S6 | 数据驱动规则 DSL + 行为模板 + `validate()`（I-01 B adopted；I-02 B0 权重表） | `RuleDef/Condition/Effect` 闭合枚举；`weights.ron`；`ev_index/tag_index/pair_cache`；标签位集；覆盖率体检；不建 `wb_script` | `〔R0:C-03/CRATE-03、§3.1.1、R0-DEC-12〕`； `research-content-creature-rules.md` §3–4；`14-space-station-14:EntityEventBus.Directed.cs:533,562`；`07-keeperrl:effect_type.h:435-543` | 4–6 人日/中 |
| S7 | 影响图 + Context Steering 12 方向 | 粗格 i16 双缓冲、事件写入、衰减；只打分/steering | `15-ss14-docs:npcs.md:113-114`；`12-mindustry` `AvoidanceProcess`；`18-cataclysm-dda:scent_map.cpp:59,81` | 3–5 人日/中高（低置信） |
| S8 | `KnownGrid` 个人知识 + 多 Z 稀疏层 | 已知桥/路/火/分区；`Layer` 6 层 + `Transfer`；Cave/Sky 稀疏 | 草案 09 §9；`07-keeperrl` `KnownTiles`；`08-dwarfcorp:MoveType.cs:9` | 5–8 人日/中 |
| S9 | 数据 DSL + I-02 B0 权重表（I-01 B adopted；`wb_script` 保留不建） | 行为/规则以 RON `RuleDef` 数据 DSL + `weights.ron` 承载；仅 `wb_api` 端口预留 `Observation`/`Intent`/`HookHost`；L1 沙箱脚本（`wb_script`/VM）deferred，不建 crate、不公开 ABI；若 C-lite 重访通过再按 §5.7 表约束实现 | `〔R0:C-03/CRATE-06、§3.1.1、C-02/SYS-0004、C-04/BUD-SCRIPT/GATE-13、R0-DEC-12〕`；`research-content-creature-rules.md` §3.2；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md` | L0/B0 1–2 人日；L1 5–10 人日/高（deferred） |
| S10 | 调试可观测面 | `think_trail`、任务账目、心情来源、`BlockedReason`、`path_bench`、`--tier-bench`、`--content` | `06-rim-rs` `--play`；`33-zhulu-rebuild:KingdomStateVm.cs` `MainReason/DetailedFormula` | 2–3 人日/低 |

### Nice（P2，按需/实验）

| # | 动作 | 说明 |
|---|---|---|
| N1 | 关键个体 HTN 可选模块 | `HTN` `SYS-0033`（阶段 4，`BUD-PLAN`）；后台 4 ms 队列、≤128 配额、显式栈回滚、计划/黑板入档（`14:HTNPlanJob.cs:39-60`、`HTNSystem.cs:26,178,342`）；先有 M8–M9（`〔R0:C-02/SYS-0033〕`） |
| N2 | 局部行为树壳 | 仅对“动作序列需 running/并行/重试”的小片段使用，执行状态必须进 Job 阶段/黑板 |
| N3 | 宏层“无事件跳期”原型（默认关） | 仅 `Aggregated` 区域；TICK_TRIGGERS 保护 + 计数器补偿；先写“跳过 vs 逐刻”等价测试（`35-dfhack:timestream.cpp:100-135,731-755`） |
| N4 | HPA* 粗路线缓存与误差上界 CI | 32×32 分区上 LRU + Dijkstra 对拍 1.5×/1.2×；观察器标“近似” |
| N5 | 效用/权重调参工作台 | 权重表外置热重载 + 改前/改后轨迹对比（`02-gaia-maker` RON 表；`11-porcupine-fork:DevConsole`） |
| N6 | 行为回放可视化 | 录制 `(tick, agent, job, trail, needs)` 按时间轴回放“为什么选这个” |
| N7 | 支持“关注聚落”命令 | 显式命令改模拟关注状态（进命令日志/存档），不靠镜头（见 §10 开放冲突 3） |
| N8 | 外部工具暂停点/批处理入口 | 帧末固定让路点 + RAII 锁（`35-dfhack:Core.cpp:1662-1664`） |

---

## 本册决策记录建议

本册已写两篇 Agent Note 草稿，建议主进程审阅后择优晋升到 `.agents/notes/implemented/architecture/`（并保留原草稿或移动）：

1. `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-03-time-ai-pathfinding-contract.md`
   - 主题：**时间、AI 与寻路的总契约**——单线程固定 10 Hz + 双时钟 + 8 阶段；分频注册表 + 4096 桶时间轮 + 固定工作量预算续跑；AI 三层（可见个体效用+Job+分桶 driver+声明式预留；宏观人生事件；HTN 仅关键个体；GOAP 零实现；思考树≠行为树）；寻路默认（8×8 桶 CSR、32×32 分区+Portal、A* poll 384/2048、共享流场、1 ms/tick PathQueue、发布式只读）。
   - 对应裁决：A-03、C-01、C-02、C-03、D-02、D-03、D-06、D-09、D-10。

2. `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-03-entity-lod-and-script-boundary.md`
   - 主题：**实体表示、LOD 持久分区与脚本/决策边界**——场层/实体层/视图层三层混合；`Handle{idx,gen}`+`PermId` 双轨与 `Table<T>`；`DeferredOps`+`kill_entity` 唯一入口；四档 LOD 只由模拟状态决定、切换迟滞、三闸门、累计 dt 与离散概率、积分补结等价性；脚本层只依赖 `wb_core+wb_api`，只读 `Observation`→白名单 `Intent`，四类扩展面，不进每 tick 热路径；影响图只打分不进寻路代价。
   - 对应裁决：C-03、C-04、D-02、D-03、D-09。

**R0 v0.3.1 对齐说明**：上述两篇 Note 草稿已同步修订为引用 `CONTRACTS-R0.md` v0.3.1（`〔R0:…〕`、`SystemId` 全表、`freq.ron`、4096 桶时间轮与 16C 重建、`derive_seed` 固定 `SaltTag`、`TYPE-14/17/31`、`SAVE-07..18`、`R0-DEC-09/11/12/13`、I-01 B / I-02 B0、`DetL1–3`/GATE-03 口径），修订后重跑 verify 为 `ok`。

**其他可沉淀要点**：若主进程合并为总纲条目，建议在 00 总纲/02 章登记：`SystemId` 总表、`freq.ron` 周期表、时间轮桶宽（4096）与 `data_hash` 关系；在 05 章登记本期 §4/§5/§7 的字段与校验门（`Intent`/`Observation` 逐字引 `〔R0:C-03/TYPE-13/14〕`）；在 09 章登记 §8 的参数表与 `BlockedReason` 枚举（`JobStep`/`Reservation` 引 `〔R0:C-03/TYPE-31〕`）；在 13/14 章登记 §9 的预算/门槛/demo V1–V6（预算逐字引 `〔R0:C-04/STG-*、GATE-*、DEG-*〕`，不得再引旧 PB 九行）。

---

## 参考来源索引

**专题（全文通读/重点节）**
- `synthesis/themes/05-simulation-loop-scheduling.md`（P1–P8、关键参数表、冲突 05-1…05-10、避坑清单 1–15）
- `synthesis/themes/06-agent-ai-jobs.md`（K1–K7、§1–§10 算法/字段表、避坑 1–20、行动项 M1–M6/S1–S6）
- `synthesis/themes/07-pathfinding-spatial-index.md`（C1–C12、§1–§9 伪代码、参数总表、决策矩阵、避坑 1–20、行动项 M1–M8/S1–S6）
- `synthesis/themes/04-architecture-paradigms.md`（§7 架构推荐、crate 依赖表、I-01 脚本边界、避坑 1–20）
- `synthesis/themes/10-evolution-artificial-life.md`（共识 10/11：LOD/分频/错峰、衍生场分层）
- `synthesis/themes/12-save-determinism-replay.md`（C12-01…C12-12、D12-03/D12-08、A9 分频/累计 dt、确定性回归矩阵）

**蓝图研究/裁决/原型**
- `synthesis/blueprint/CONTRACTS-R0.md`（**v0.3.1，2026-12-18，唯一权威**：C-01 字段/16 B/STATE/FLAG/W-01/W-02/INV-01…09、C-02 8 阶段/`SystemId` 全表/`freq.ron`/WHEEL-01 4096 桶/`derive_seed`、C-03 CRATE-01..14/TYPE-01..35/ID-01..06/SAVE-00..22、C-04 常规/峰值预算/`DEG-*`/`GATE-*`、§6.1 `R0-DEC-01..21`）
- `synthesis/blueprint/r0-v02-changes.md`、`synthesis/qa/volumes-review-round1.md`（本轮 VR-02/05…18 对齐依据）
- `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`synthesis/ideas/I-02-tiny-decision-models/verdict.md`（I-01 B / I-02 B0 裁决）
- `synthesis/CONFLICT_ADJUDICATION.md`（A-03、C-01…C-04、D-02、D-03、D-06、D-09、D-10、DR-05）
- `synthesis/blueprint/SHARED_CONTEXT.md`（§1、§5–§8）
- `synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（§1.3 tick 模型、§1.4 确定性、§1.5 线程、§2 实体/LOD、§3 AI、§4 寻路、§5 性能、§6 测试、§7 SA-01…SA-46）
- `synthesis/blueprint/research-content-creature-rules.md`（§3 规则 DSL、§4 交互矩阵、§6 内容校验、§7 性能估算）
- `synthesis/blueprint/ext-research-sim-foundations.md`（§4.2 `pathfinding 4.17` 仅对拍、§5 空间索引、§6.4 浮点确定性）
- `synthesis/blueprint/prototype-results.md`（CA、空间哈希、A* 长/短距、流场、调度 D、存档、RNG 实测数字与 `[待验证]` 清单）
- `synthesis/blueprint/PERF_BUDGET.md`（性能数字唯一来源 v1.1：逻辑预算=固定工作量、墙钟仅遥测/降级触发；EV-P01…EV-P35 实测汇总与 `[待实测]` 清单；**其 §3.3 九行阶段分配已按 `〔R0:C-04/§4.2.1〕` 重分配，旧口径 deprecated**）
- `synthesis/blueprint/evidence-ledger.md`（v1.2，EV-P01…EV-P35 已合入 §7.2）
- `synthesis/TERMINOLOGY_GLOSSARY.md`（T01–T16、T53–T71、T87–T100、K2 禁止混用词对）
- 草案（只读参考）：`05-生物与神话生物AI.md`（统一循环、感知、效用、抢占）、`09-寻路与空间索引.md`（常量、CSR、A*、流场、分区、缓存、KnownGrid）、`13-性能工程与基准.md`（预算表、阶段分解、活跃块、分频）

**项目锚点（project_id:path:line，均来自专题/研究稿已核验条目）**
- `01-ashfolk`：`src/simulation/tick.ts:1-3`、`src/simulation/simulation.ts:45-46,578-659`、`src/world/cell-set.ts:1-87`、`src/simulation/society/work-planner.ts:38-52,216-250`、`src/simulation/society/decisions.ts:185-213`、`src/simulation/society/jobs/job.ts:77-84`、`src/simulation/agents/land-areas.ts:13,23,24,111,499`、`docs/plan.md:48-79,67-68,685-694`
- `02-gaia-maker`：`src/planet/mod.rs:118-151`、`src/planet/heat_transfer.rs:53-102`、`src/manage_planet.rs:79,160-245`、`src/planet/new.rs:81-117`
- `03-worlds`：`Assets/Scripts/WorldEngine/World.cs:1347-1496`、`Groups/CellGroup.cs:2265-2391`、`Territory.cs:166,235,250`
- `04-songs-of-foss`：`sote/game/entities/world.lua:137-148,772-773`、`sote/game/scenes/game.lua:421-491`
- `06-rim-rs`：`crates/rimworld_sim/src/sim.rs:82-88,729-882,1356-1460`、`hash.rs:8-39`、`camera.rs:13-16,30-42,72-89`、`think.rs:48-97,222-575,288-314,358-392,645-662,832-1014`、`work.rs:96-103,129-173,211-233,534-656`、`reservation.rs:48-62,84-320,251-348`、`job.rs:521-532`、`path.rs:14,71,218,350-355`、`region.rs:22,152,202,442`、`sim/save.rs:8-10,40-152`、`crates/rimworld_app/src/main.rs:116,147-152,235-241`
- `07-keeperrl`：`monster_ai.cpp:1085-1101,1224-1262`、`task_map.cpp:64-90`、`village_behaviour.cpp:169-256`、`village_control.cpp:413-425`、`time_queue.h:49-74`、`shortest_path.cpp:31,33,72,256,283-300`、`position.cpp:1158`、`sectors.cpp:38,98`、`data_free/game_config/buffs.txt:1-12`、`effect_type.h:435-543`
- `08-dwarfcorp`：`DwarfCorp/TaskManagement/TaskManager.cs:63-99`、`ControlFlow/Select.cs:37-59`、`Act.cs:17-78`、`Components/AI/DwarfThoughts.cs:58-66`、`CreatureStats-Status.cs:13-67`、`Components/AI/MoveType.cs:9`、`Tools/Planning/AStarPlanner.cs:343,352`、`PlanService.cs:75,96`、`World/WorldTime.cs:71`、`WorldManager.cs:190-343`
- `09-goblin-camp`：`Include/Goblin/Task/Job.hpp:45-70`、`Source/Task/JobManager.cpp:172-249,376-518`、`KuhnMunkres.cpp:19-147`、`Squad.hpp:31-52`、`Squad.cpp:70-75`、`NPC.cpp:268-290,655-1654,1740,1895-2014`、`StockManager.cpp:130-322`、`Source/Mechanism/StatusEffect.cpp:28-310`、`Faction.cpp:203-318`、`Game.hpp:43-61`
- `10-project-porcupine` / `11-porcupine-fork`：`JobQueue.cs:47-62,114-153`、`Character.cs:326-364`、`State.cs:14-35`、`JobManager.cs:76-110`、`Inventory.cs:110-135`、`NeedState.cs:19-47`、`Pathfinder.cs:82,126`、`Path_AStar.cs:29`、`Path_RoomGraph.cs:12`
- `12-mindustry`：`core/src/mindustry/ai/Pathfinder.java:26,28,60-92,111,191,201,217,341,407-428,545,610-640`、`ControlPathfinder.java:82,84,85,88,113,126-130,1205-1212`、`entities/EntityGroup.java:54,58,101-145`、`core/src/mindustry/Vars.java:181`、`Logic.java:464-549`
- `13-widelands`：`src/commands/cmd_queue.h:28-73`、`cmd_queue.cc:73-129`、`src/economy/routeastar.h:67,102-169,193`、`src/logic/pathfield.h:45`、`src/logic/map.cc:1105,2076-2079`、`src/economy/request.cc:282-330`、`flag.cc:282-320`、`economy.cc:127-220,1370-1375`、`src/logic/map_objects/bob.h:77-100,195-211`、`src/ai/defaultai.cc:232-315`、`src/logic/game.cc:850-892`、`game.h:67-107`、`gamehost.cc:2105-2180`
- `14-space-station-14`：`RobustToolbox/Robust.Shared/Timing/GameLoop.cs:91,140,162-243`、`GameObjects/EntitySystemManager.cs:244,283`、`EntityManager.cs:272-297,441`、`EntityEventBus.Directed.cs:533,562`、`AtmosphereSystem.Processing.cs:24,620-700`、`Content.Shared/CCVar/CCVars.Atmos.cs:123,129`、`Content.Server/NPC/HTN/HTNPlanJob.cs:39-60`、`HTNSystem.cs:26,178-190,342-352`、`DoAfter.cs:14-40`、`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71,78,114-123,166,227`、`Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:73,237`、`Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:113-135`
- `15-ss14-docs`：`src/en/ss14-by-example/prediction-guide.md:433-505`、`src/en/space-station-14/core-tech/npcs.md:3-147`
- `16-veloren`：`rtsim/src/ai/mod.rs:89-96,150-190,656-672`、`rtsim/src/rule/npc_ai/mod.rs:97-125,1500-1520`、`rtsim/src/rule/npc_ai/movement.rs:3-73,102`、`rtsim/src/data/actor.rs:43`、`server/src/rtsim/tick.rs:521-537,653-670`、`common/src/astar.rs:47,158`、`common/src/path.rs:1035`、`common/src/slowjob.rs:10,48,129-137`、`common/src/region.rs:51,62-64`
- `17-project-alice`：`src/gamestate/system_state.cpp:4937-5570,5274-5413,5592-5627`、`src/economy/demographics.cpp:2113-2137`、`src/provinces/province_templates.hpp:165,174,197,200,294`、`tests/determinism_tests.cpp:95-119`
- `18-cataclysm-dda`：`src/activity_actor.h:18-60`、`src/behavior_oracle.cpp:40-89`、`src/pathfinding.cpp:252,533,560,652`、`src/scent_map.cpp:59,81`、`src/horde_entity.h:18-45`、`src/map_scale_constants.h:11-51`、`src/active_item_cache.h:53-100`
- `19-citybound`：`cb_time/src/actors/mod.rs:17-67`、`cb_simulation/src/transport/microtraffic/mod.rs:151-152,254-255`、`cb_simulation/src/transport/pathfinding/mod.rs:13,53,136,203`、`cb_simulation/src/economy/households/mod.rs:219-242,347-456,837-872`
- `20-powder-toy`：`src/simulation/STKM.cpp:527-1262,805-827`、`FIGH.cpp:62-200`、`src/SimulationConfig.h:10-41`、`Particle.h:5-22`、`Simulation.h:38-84`
- `23-thrive`：`src/general/base_stage/WorldSimulation.cs:36,154-174,183-233,319,374-388,447-486,822-893`、`src/auto-evo/AutoEvoRun.cs:57-60,72-89,587-702`、`simulation_parameters/Constants.cs:20`
- `24-alien`：`source/Engine/Impl/Kernels/ObjectGrid.cuh:62-63,134`、`OccupancyGrid.cuh:11,24-29`、`DensityGrid.cuh:52-65`、`source/Data/EngineConstants.h:21,30`、`CudaNumberGenerator.cuh:114-130`
- `25-fantasy-map-generator`：`src/model/economy/markets-generator.ts:138`、`src/model/economy/routes-generator.ts:283-286`、`src/utils/path-utils.ts:340,350`
- `27-neighborly`：`src/neighborly/systems.py:782-835`、`life_event.py:223-348,288-318,320-331,389-410`、`plugins/default_events.py:607-725`、`components/business.py:308-310`、`src/neighborly/ecs.py:844-887`
- `33-zhulu-rebuild`：`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149`、`Scripts/Core/DeterministicRandom.cs:16-56`、`Scripts/Gameplay/ModifierPipeline.cs:19,48`、`Scripts/Gameplay/KingdomStateVm.cs:46-177`
- `35-dfhack` / `36-df-structures`：`plugins/timestream.cpp:81,100-135,286-289,731-755`、`library/Core.cpp:1631-1680`、`library/include/modules/MapCache.h:332-336`、`library/modules/MapCache.cpp:1354`、`df.block.xml:276-299`、`df.world.xml:184,717`、`df.personality.xml:1326-1340,1408-1414,1462-1466`、`df.job.xml:1726-1740,1797-1806`
- `research-content-creature-rules.md` / `research-sim-ai-pathfinding-perf.md` 内引用的 `01-ashfolk`、`07-keeperrl`、`14-space-station-14`、`17-project-alice`、`18-cataclysm-dda` 等锚点见上文各节。

**原型源码（基准与对拍基线）**：`prototype/sim-core/src/path.rs:1-10,16,132,151,244,273,292`、`spatial.rs:1-4,24,51,90`、`save.rs`、`ca.rs`、`rng.rs`。

> 修订记录（2026-12-18，final-signoff 机械同步）：`INTEGRATE` 标默认关＋`DeferredSettlement` 回退；`HASH` 区分 `StateHash`（50 tick）/`world_hash`（400 tick 或 `HashCadence`）；`R0-DEC-*` 补 `R0:` 前缀；`DetL1–3` 别名注；C2 内容档补 M-01 门槛；版本引用统一 R0 v0.3.1 / PB v1.1 / ledger v1.2。
