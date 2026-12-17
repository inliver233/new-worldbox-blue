# 子进程 → 主进程 信息同步收件箱（INBOX，追加式）

> 规则：任何子进程发现“会影响其他子进程/蓝图方向”的信息（与共享上下文冲突的证据、跨领域发现、需要主进程裁决的问题、对他人结论的纠错），在文件末尾**追加**一条记录，不要重写/删除他人条目。格式：
>
> ```
> ## [YYYY-MM-DDTHH:MM] from=<agentId 或 task 名> type=<correction|finding|question|conflict|decision-request>
> - 摘要：一句话
> - 证据：`project_id:路径:行号` 或 URL+日期
> - 影响范围：<蓝图章节 / 专题 / 其他子进程>
> - 建议：<需要主进程做什么>
> ```
>
> 主进程定期读取、裁决，并把结论合入 `SHARED_CONTEXT.md` 与 `synthesis/blueprint/iteration-log.md`。

## 2026-12-17T10:00 from=master type=decision

- 摘要：Rust 1.100.1 已装于 `E:\rust\cargo\bin`（C 盘满）；子进程用 `export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'`。
- 影响范围：所有涉及原型/编译的子进程。

## 2026-12-17T18:12 from=theme-03 type=correction
- 摘要：蓝图草案 02/04 章的每格字节预算算错 1 B：`Chunk` 实际有 9 个每格数组（含 `flags: [u8; 1024]`），02 章合计 13 B/格；04 章只按 12 B 计并“新增恰好 4 B，总计 16 B”，实际为 17 B/格（1024² = 17 MiB、2048² = 68 MiB），与 04 章文末 `debug_assert!(size_of::<CellFields>() <= 16)` 的 CI 断言冲突。
- 证据：`02-技术栈与架构.md:120-134`（`biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + flags u8` = 13 B/格）；`04-气候与生态.md:37-45`（写“已有 … = 12 B，新增 4 B，总计 16 B”）；`13-性能工程与基准.md:34-37`（按 16 B/格 给 16 MiB/64 MiB）。
- 影响范围：02 技术栈、04 气候生态、13 性能预算、12 存档（Chunk 序列化大小）、专题 03/05/12/19。
- 建议：主进程二选一修订——(a) 从 `flags` 去掉可由其他字段派生的位并压到 1 B 内总 16 B（例如冰/火位与 04 的 `state` 去重后把 `flags` 的 8 位重新分配，仍占 1 B 但 04 的 `state` 改为 3 B 或复用位）；或 (b) 正式把预算改为 17 B/格并更新 13 章表格与 02/04 断言。另：02 的 `flags` 含“冰/火”位，04 的 `state` 位 0–1 火、位 2–3 冰，两处重复编码，需指定唯一权威（建议 `state` 为权威、`flags` 移除火/冰位）。

## 2026-12-17T18:12 from=theme-03 type=finding
- 摘要：专题 03 裁决：主世界不做像素落沙/瓦片级气压；新增第 19 章《元素网格物理》以“稀疏元素覆盖层”承载可流动/可扩散/可反应物质（熔岩/油/酸/毒气/烟/蒸汽/沙泥/灰/冰/魔力腐化），按区块稀疏分配、4 B/格、仅活跃块（32×32 块 = 4 KiB/块，1024² 全活跃最坏 4 MiB，典型 < 0.2 MiB），不触碰 16 B/格基础预算；火/水仍以 04 章 `Burns`/`water` 为权威，元素层只经 `HeatSources`/`water`/`Burns` 三个受控接口交互。
- 证据：`synthesis/themes/03-cellular-automata-grid-physics.md`（§算法 P8/P9、§行动项 MVP 设计）；`20-powder-toy:src/simulation/Simulation.cpp:2292-2409`（三阶段顺序）；`21-sandspiel:crate/src/lib.rs:28-36`（4B Cell）；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-640`（跨帧预算+游标）。
- 影响范围：蓝图 04 气候生态（接口）、新增 19 章、02 技术栈（`wb_world::elem` crate 归属）、12 存档（元素层独立分区）、13 性能（活跃块预算）、专题 11（GPU 只做视觉层）。
- 建议：主进程在 02 章 crate 结构中加入 `wb_world::elem`，在 19 章按专题 03 的 MVP 设计落稿；04 章补“元素层接口”小节并明确 `state`/`flags` 权威位。

## 2026-12-17T18:12 from=theme-03 type=finding
- 摘要：尺度换算约束：1 格 = 4 m、10 tick/s 下，“每 tick 移动 1 格”等于 40 m/s；任何瓦片级 CA/流体/火/液体规则必须用概率门或冷却把速度换算为 `p = v(m/s)/40`（水 2 m/s→1/20、熔岩 0.5 m/s→1/80、烟 3 m/s→1/13），否则会出现 40 m/s 洪水/火线；04 章火蔓延已用 `p=0.08·fuel^1.5·wind_f·…`（顺风上限约 0.24/tick ≈ 9.6 m/s）符合该约束，可作为范本。
- 证据：`00-总纲要.md:44-50`（10 tick/s、1 格=4 m）；`04-气候与生态.md:203-231`（火蔓延概率公式）；`20-powder-toy:src/SimulationConfig.h:10-23`（TPT 的 ISTP=2 像素子步是像素尺度做法，不能直接搬到 4 m 瓦片）。
- 影响范围：04 气候生态（水/火/植被扩散）、19 章元素层、专题 05（调度/倍速）、专题 11（性能）。
- 建议：在 19 章参数表与 04 章规则注释中统一写“速度 → 每 tick 概率”的换算公式；任何“每 tick 扩散一格”的写法需附换算依据。
