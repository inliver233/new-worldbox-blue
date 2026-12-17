# Agent Note: R0 跨章四表契约（CONTRACTS-R0 v0.2 终稿 + v0.3 修订落盘）作为字段、调度、crate 与预算的唯一权威

Status: implemented

## Problem

蓝图 R1 由 28 章（19 份 v0 草案改写 + 新增章节）并行融合，各章共享大量跨章事实：每格字段的字节偏移与位域、`SystemId` 数值与阶段顺序、workspace crate 依赖方向与存档段号、单步时间预算。若没有唯一权威，各章会各写一套数字。v0.1 冻结候选发布后仍暴露出多组冲突：

- 红队审校（`synthesis/qa/decisions-redteam-review-SUMMARY.md`，总分 6.8/10，P0×8）发现 CONTRACTS-R0 v0.1 与 DECISIONS-BASELINE 双契约并存：`TerrainBase` 偏移、`SystemId`、crate 依赖、存档段（0–22 vs 0–28）、阶段数（8 vs 9）均不一致，且前者被后者称为“不存在”。
- 同一 16 B 热层存在三套口径：A-01/D-01/theme-01 为 11 字段（无 `resource`），CONTRACTS-R0 v0.1 为 12 字段（含 `resource`、`state[7:4]=stage`、`flags.SNOW`），theme-02 仍用 `flags.FIRE/ICE/rsv`。
- I-01 裁决 C-lite deferred（不建 `wb_script`），但 D-09、v0.1 的 `SYS-0004`/`CRATE-06`/`GATE-13` 与 R1 简报仍按“在建脚本层”写；`OnThink→Intent` 也超出 C-04 四类扩展。
- 主题审校 R2 与 R1 章节上报更多撞口径：13 章段 20 `mod_data` vs 12 章段 12 `mods`、21/23/24 章 20–22 撞号、BL-C-26 的段 23–28；`BATTLE` 未拆；`WIND` 无 SystemId；时间轮 1024 vs 4096 桶；GAP-P17 下规划预算 1.00 ms、路径 0.70 ms 与 PathQueue 1.0 ms 守卫、PB §3.3 的 9 行预算表互相矛盾；`wb_data` 是否改名 `wb_content`。

不把这些收敛为一份带编号的权威表，R1 各章会把冲突写进“只差填代码”的蓝图，R2 审校只能逐章返工，实现阶段则会直接产生错误的偏移/段号/预算。

## Decision

`CONTRACTS-R0.md` 盘上版本为 **v0.2 终稿 + v0.3 修订中**（2026-12-17）：v0.2 主进程裁决生效后，`r0-v02-verification` 核验判 PARTIAL（残留 P0×4、P1×10），v0.3 在文件头部已标“v0.3（核验残留闭合：P0×4＋P1×10）”并落盘闭合口径；但 §6 变更记录表、文末与 `CONTRACTS-R0-SUMMARY.md` 仍停留在 v0.2，v0.3 的变更记录行待补。无论版本号行如何，本表仍是字段、`SystemId`、阶段、分频、crate、存档段号与预算的**唯一权威**；`DECISIONS-BASELINE.md` §4 降为指向本表 `§C-0x` 的索引，冲突时以本表为准。四表如下（详情与逐行编号见 [CONTRACTS-R0.md](../../../../synthesis/blueprint/CONTRACTS-R0.md)）：

### C-01 每格字段注册表

- 热层 `TerrainBase` 固定 **16 B/格、12 字段**、`#[repr(C)]` 零填充重排：`biome u8 / resource u8 / elev i16 / water u8 / moist u8 / temp i8 / veg u8 / tree u8 / flags u8 / flow_dir u8 / state u8 / owner u32`，并附 `size_of::<TerrainBase>() == 16` 与 `offset_of!` 编译期断言（`C-01/K-06`、`C-04/GATE-01`）。R-WG §5.5 原顺序会因 `owner` 对齐产生 3 B 填充变成 20 B，本表重排为唯一偏移。
- `state` 是火（bit 1:0）与冰（bit 3:2）的唯一权威，bit 7:4 为演替 `stage`；`flags` 移除火/冰位（保留 `FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7`）；任何系统不得在 `flags` 复制火/冰。
- `flow_dir` 高 3 位为下游方向、低 5 位为河流等级；等级 0 时方向清零；禁止 `8<<5` 编码；旧 `river_flow` 删除。
- 暖层 `EcoDynamic` 为 64×64 懒分配块，基础 2 B/格（`grazed`/`recover`）+ 可选第 3 字节 `aux`（默认不分配）；元素层 `ElemChunk` 为 32×32 活跃块 4 B/格（`wb_world::elem`），另有瞬态 128 B/块位图不入档；`shadow`/`river_flow` 为派生不入热层、不入档、不入 `world_hash`。
- 新增每格字段必须先改本表并递增版本；A-01 早期 10 字段清单、D-01 11 字段清单、theme-01/02 的 `flags.FIRE/ICE/rsv` 写法均作废。

### C-02 系统 ID / 阶段 / 分频

- 固定 **8 个模拟阶段** + 1 个 `Publish` I/O 子步（不是第 9 个模拟阶段）：1 `Command` → 2 `Environment`（2a 火/水/气候/天气/灾害/生态，2b 元素与粗格空气/热场）→ 3 `Perception` → 4 `Planning` → 5 `Adjudicate` → 6 `Move` → 7 `Cycle` → 8 `Event`。所有章一律写“8 阶段（+ `Publish` I/O 子步）”。
- `SystemId(pub u16)`：`0x0000` 保留非法，`0x0001–0x7FFF` 核心，`0x8000–0xFFFF` 由加载器按 Mod 分配；v0.2 补登 `WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM`（`SYS-008B..0091`）与 `RELATION/MOOD/REPRO`（`SYS-0092..0094`，即 `0x0092 RELATION` / `0x0093 MOOD` / `0x0094 REPRO`，来源 r1-ch06）；`BATTLE` 拆为 `COMBAT`（0x0052，阶段 6）+ `WAR`（0x006B，阶段 7）；`SCRIPT`（0x0004）保留未启用；**全表 74 行**。
- 时间轮固定 `WHEEL_BUCKETS = 4096`；`freq.ron` 与 `SystemId` 总表做一致性检查；随机统一 `stream(seed, system, …)` 派生，`derive_seed` 与 `OrderKey` 全序规则归本表。
- v0.3 闭合口径（已落盘于各节，R2 照此审校）：`INTEGRATE` 默认关闭＋`DeferredSettlement` 回退（`C-02/SYS-0018`，D-02r）；`EVO` 默认关闭且仅在 `Background/Periphery` 持久分区（`C-02/SYS-0076`，D-07r）；联机锁步门控（`C-03/NET-01`，D-04r）；`world_hash` 懒分配层规范化（`C-01/INV-09`，allocated-zero ≡ unallocated）；确定性等级统一 `DetL1–3`／模拟档位 `LOD0–LOD3`；路径固定工作量配额 `C-04/PATH-01`；脚本预算按 M-05（P3 条件预留 ≤0.4 ms）；`Price(i64)`（`C-03/TYPE-35`）；粗格场 `CELL=4` 冻结（16×16 列 Phase 2 重访）；T3 稳定度/税单写者 08（`C-02/SYS-0071`）。

### C-03 crate / 类型 / 存档段

- **13 个 active crate + 1 个保留名**：`wb_script` 保留名、**不创建**，不在任何依赖图内（与 I-01 B adopted 对齐）；`wb_data` 名称冻结，不改名 `wb_content`；`wb_ui` 不单列 crate。
- 依赖方向：`wb_app → wb_sim → wb_world → wb_data → wb_api → wb_core`（另有 `wb_path`）；`wb_render`/`wb_save` 不依赖 `wb_sim` 实现（`wb_save` 经 `SaveSectionProvider`）；`wb_sim` 不依赖引擎/网络/脚本/Mod/叙述层；CI `cargo tree` 双向门禁（`C-03/CRATE-15`）。Bevy 精确锁 `=0.20.1`（仅阻塞时 `=0.18.1`），Rust 1.100.1 / edition 2024 / `#![forbid(unsafe_code)]`。
- 存档段统一 **0–22** + 文件尾 `file_hash`：10 `chunks_state`、11 `jobs_ops`（含 `ops` 窗口）、17 `mods`、18 `terrain`（18C 元素层、18D `edit_log`）、19 `patches`、20 `mod_data`、21 `narrative_log`、22 `external_inputs`；BL-C-26 的段 23–28 作废，天气/灾害/信仰并入 16C/16D 子区；段内 owner 变更不改段号。v0.3 另含联机锁步门控 `C-03/NET-01`（D-04r）；段 8 `kin_edges` 的 owner 校正为 06/22。
- `wb_api` 纯类型补登记 `TYPE-23..34`，公共字段只做加法；v0.3 增 `TYPE-35` `Price(i64)`/`GoodMap`（价格统一 `i64 Q12`）；`wb_script` 相关的 `Observation`/`Intent`/`HookHost` 与 H01–H19 仅作端口预留。

### C-04 预算总表

- 1024² 默认档单步 **P95 ≤ 4.00 ms（P99 ≤ 8 ms）**，并给“常规负载 2.32 ms / 峰值负载 4.00 ms”两列；8 阶段 + Publish 峰值分配为：Command 0.05 / Environment 1.10（2a 0.60 + 2b 0.50）/ Perception 0.70 / Planning 0.80（4u 规则效用 0.30 + 4p 路径 0.50）/ Adjudicate 0.25 / Move 0.40 / Cycle 0.30 / Event 0.15 / Publish 0.25 ms。512² 2.00 ms、2048² 8.00 ms。
- **PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫**（`C-04/GATE-08`），不是常态分配；路径常规 **0.20–0.40 ms 摊销**（常规列取 0.30 ms），规划内峰值子预算 0.50 ms；超出即节流/分帧（每请求单片 64 扩展、`MAX_PENDING_REQUESTS=4096` 拒低优先级、闲逛降级直线/丢弃、记 `path_backlog`），>1.0 ms 熔断本 tick 新请求；规划峰值 0.80 ms＝4u 0.30＋4p 0.50；整步 P95≤4.0 ms 仍是更高层门禁（GAP-P17 裁定）。R1 的 09/13 章不得再写“路径子预算 0.70/1.00 ms（0.30+0.70）”。
- 墙钟毫秒是验收目标与降级触发阈值，**不是逻辑调度单位**；逻辑调度一律用固定工作量（活跃块数、元素格数、A* 扩展节点、评估次数、请求条数；路径配额 `C-04/PATH-01`），墙钟只作遥测/守卫。预算数字与分配唯一权威是 `C-04`，实测数字与口径唯一来源是 `PERF_BUDGET.md`（v0.3 RT-23 分工；13 章只引 `〔R0:C-04/…〕`＋EV-P 号）。
- 15 项硬门禁分“已激活”（编译期热层断言、crate 依赖、禁浮点/禁哈希序等）与“待激活”（`wb_headless bench` 产出后入 CI），未激活不得谎称已达标；数字统一带 `【实测 EV-Pxx】`/`【推算】`/`[待实测 GAP-Pxx]` 状态戳。

### 修订原因与边界

- **v0.2 保留 v0.1 全部已发布编号，只做追加（`SYS-008B..0091`、`TYPE-23..34`、`BEVY-01/ENV-01`）与数值口径修订，避免引用悬空；v0.2 吸收红队 P0 结论、主题审校 R2 修订、R1 变更记录 `r1-changes/CH-01/02/07/08/12.md`、I-01..I-03 verdict 与分册 open items。v0.3 不新增编号行语义，只闭合 `r0-v02-verification` 残留 P0×4＋P1×10（默认关闭/回退、锁步门控、EVO 持久分区、懒层哈希规范化、固定工作量配额、`Price(i64)` 等，见各行内注明的 v0.3 口径）。**
- 引用语法强制 `〔R0:C-0x/行号〕`；各章不得重新定义字段偏移、位域、`SystemId`、crate 依赖、存档段号或预算数字。变更走 `INBOX.md` 的 `[CONTRACT-CHANGE]` → 主进程裁决 → 递增版本并在 §6 变更记录留痕。破坏性契约（`SystemId` 数值、段号、热层偏移、`wb_api` 公共字段）改需 major + 迁移器。
- 关联决策笔记：[I-01/I-02/I-03 裁决](2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)、[R1 主进程裁决 M-01…M-06](2026-12-17-r1-master-rulings-content-biome-art-script.md)、[M-07/M-08 裁决（内容数据、哈希口径、Mod/D-23）](2026-12-18-r1-r2-rulings-content-hash-mod.md)、[知识体系交付物契约](2026-12-17-knowledge-deliverables-schema.md)。

## Alternatives considered

- **保留 v0.1 冻结候选，R1 各章各自按上游研究稿写、R2 再统一** — 最强论据是少一轮契约修订，R1 可以立即全速开工，不必等待。但红队已经证明 v0.1 同时存在双契约、16 B 口径分歧、`wb_script` 与 I-01 冲突、段号 0–22 vs 0–28、8 vs 9 阶段与 GAP-P17 预算矛盾六项 P0；这些会直接进入章节正文并放大返工，且 R2 无法机械判定谁对。因此先出 v0.2 并让 19/21/23 等冲突密集章等待，其余章按 `〔R0:...〕` 引用后继续。
- **各章自定数字、多套口径并行（例如 13 §1.4 保留“C2 规则 10,000+”作为全项目口径，PB §3.3 保留 9 行预算，theme-02 保留“priority 降序 + 命中即 break”）** — 最强论据是各章 owner 最了解本域，写起来自然且不必等主进程。但同一字段/段号/预算在实现时会落到同一份代码上，多套口径就是潜在缺陷；因此本表接管唯一权威，内容规模口径按 M-01 分层、群系语义按 M-02 统一（见 [R1 裁决笔记](2026-12-17-r1-master-rulings-content-biome-art-script.md)）。
- **不设 CONTRACTS-R0，直接以 DECISIONS-BASELINE 或 PERF_BUDGET 为唯一真源** — 最强论据是少维护一份文档、少一个版本号。但 DECISIONS-BASELINE 是语义裁决集合，PERF_BUDGET 只覆盖性能数字，二者都无法同时承载热层偏移、`SystemId` 数值、crate 依赖与存档段号；红队指出的 P0 恰恰是这两套“准契约”并存。故保留 R0 作为四表唯一权威，DECISIONS-BASELINE §4 改为索引。
- **用 ECS（独立使用 `bevy_ecs`）作模拟内核数据库** — 最强论据是生态成熟、系统调度与查询开箱即用、减少自研基础设施。但 D-03 已裁决内核用显式 SoA 列 + 世代槽位 + 稳定 `u64` ID + 固定 8 阶段 + 定向事件/命令队列，ECS 只存在于 `wb_app` 视图层；把 ECS 当权威存储会把迭代顺序、槽位 ID 与可变借用带入确定性与存档边界，故不采用，只在 `wb_api` 契约层以纯类型对接视图实体。
- **停在 v0.2，把核验残留 P0×4＋P1×10 留到 R2 逐章发现再改** — 最强论据是少一次版本修订、R1/R2 可立即并行。但残留（`INTEGRATE` 默认开无回退、锁步无 L2/内容哈希门控、`EVO` “离屏”违背镜头无关、懒层全零/未分配哈希不等价、墙钟三套固定工作量）会直接变成实现缺陷和确定性测试失败；故在 v0.3 一次性闭合，并以 `C-01/INV-09` 等行内注保留可追溯口径。

## Consequences

- **收益**：跨章事实有单一权威与可机械解析的 `〔R0:...〕` 引用；v0.2 关闭红队列出的双契约、16 B 多口径、`wb_script` 冲突、段号撞号、8/9 阶段与 GAP-P17 六类 P0；v0.3 进一步闭合核验残留（默认关闭/回退、锁步门控、EVO 持久分区、懒层哈希规范化、固定工作量配额、`Price(i64)` 等）；`wb_script` 保留名 + `wb_data` 名称冻结让 I-01/I-03 裁决能直接落到 crate 表与依赖门禁；编号只追加 + 版本记录使旧引用不会悬空。
- **代价与已知上限**：契约冻结后，变更要走 INBOX → 主进程裁决 → 版本号的往返，R1 章节遇到缺项不能“章内临时定义”；仍有大量 `[待实测 GAP-Pxx]`（2b 0.50 ms、2048² 8.00 ms、PathQueue 1.0 ms、存档压缩 8 MiB、渲染 128 MiB、`render-demo`/`script-bench` 结果），**设计冻结不等于实测达标**；盘上版本号尚未完全同步——`CONTRACTS-R0.md` 头部已标 v0.3 但 §6 变更记录与文末仍写 v0.2，`CONTRACTS-R0-SUMMARY.md` 仍标 v0.2，需补 v0.3 行；`r0-v02-changes.md` 留痕与 §6 变更记录需保持同步。
- **触发重访的信号**：`wb_headless bench` 或原型实测推翻 4.00 ms / 8.00 ms 分配或 PathQueue 1.0 ms 守卫；`EcoDynamic.aux` 启用；Mod 冲突/重排规则改变 `SystemId` 分配；或 R2 发现某章无法在不改公共契约的前提下表达其领域语义（走 major 版本与迁移器）。

## Verification

- `synthesis/blueprint/CONTRACTS-R0.md` 头部版本已标 v0.3（v0.2 终稿 + v0.3 闭合口径落盘；§6 变更记录表与文末仍旧 v0.2 待补）；§1.2 含 `size_of`/`align_of` 断言与 12 字段偏移表（`C-01/H-01..H-12`），§1.7 有 `C-01/INV-09` 懒层哈希规范化，§2.1 列出 8 阶段 + `Publish` 子步（`C-02/STAGE-*`），§2.2 有 **74 行** `SystemId`（含 `SYS-008B..0091` 与 `SYS-0092..0094` `RELATION/MOOD/REPRO`），§2.3 时间轮 `WHEEL_BUCKETS = 4096`，§3.1 为 13 active + 1 保留名，§3.4 段 0–22，§4.2 为常规 2.32 / 峰值 4.00 ms 表与 §4.2.1 GAP-P17 裁定（规划峰值 0.80＝4u 0.30＋4p 0.50；PathQueue 1.0 峰值上限/常规 0.2–0.4 摊销），§6 为变更记录（目前仅 v0.1/v0.2 行）。
- `DECISIONS-BASELINE.md` §4 已改为索引；`CONFLICT_ADJUDICATION.md` §5/§E 与 `SHARED_CONTEXT.md` §9/§10/§11 的裁决与四表一致。
- 跨笔记链接由 `npm run verify-notes`（tree/format/archived 三线）校验通过。
