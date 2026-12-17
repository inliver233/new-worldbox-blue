# 扩展来源调研：模拟内核的 Rust 基础件选型（Rust 模拟内核 crate / 不依赖引擎 / 视图层 Bevy）

> 调研日期：**2026-12-17**。调研方向：sim-foundations（模拟基础件与 Rust 生态选型）。
> 服务蓝图：`02-技术栈与架构`（主）、`09-寻路与空间索引`、`12-确定性存档与重放`、`13-性能工程与基准`、`14-测试与验证策略`，并为 `prototype/sim-core` 提供最小基准清单。
> 资料落盘：`web_refs/ext-sim-foundations/`（`raw/*.json` 为 crates.io API 原始 JSON，`pages/` 为 README / Cargo.toml / 源码 / 官方文档抓取，`INDEX.md` 为 URL+版本+日期总索引）；只读克隆源码：`repos/ext-sim/{hecs,pathfinding,slotmap}`（`git clone --depth 1`，共约 2.7 MB，commit 见 §0.2）。
> 证据约定：版本号、许可证、发布日期、下载量、MSRV、最近提交日期均为 **2026-12-17 当日**实测抓取；`[推断]` 表示由已核实事实推出但未做编译/运行验证；`[待验证]` 表示需要原型或二次核对；引用调研报告时使用 `reports/<项目>/<文件>:<行号>` 锚点。

---

## 0. 方法与数据来源

### 0.1 核查口径

对每个候选 crate 依次核对六项：① crates.io `/api/v1/crates/<name>` 的 `max_version`、首个非 yanked 版本的 `created_at`、`license`、`rust_version`（MSRV）、`downloads` / `recent_downloads`、`repository`；② 仓库 `commits.atom` 的最近提交日期（维护活跃度，2026-12-17 抓取）；③ README / docs.rs 首页的定位、API 与限制说明；④ 关键 crate 的 Cargo.toml / `src/lib.rs`（依赖闭包、feature、内部结构）；⑤ 必要时 `git clone --depth 1` 后读源码（`hecs`、`pathfinding`、`slotmap` 三个）；⑥ 对照 11 份相关项目报告（02-gaia-maker、06-rim-rs、09-goblin-camp、12-mindustry、13-widelands、14-space-station-14、16-veloren、19-citybound、20-powder-toy、22-sands-of-rust、23-thrive）的 SUMMARY / ESSENCE / DEEP_DIVE，抽取“真实项目怎么选、踩了什么坑”的证据。

统计口径说明：crates.io 的 `recent_downloads` 是 90 天滚动值；“最近提交”取自 GitHub 默认分支 atom feed（`commits.atom` 首条 `<updated>`），只代表主干活跃度，不代表发布频率；两者与“最近发布日期”一起才构成维护状态判断。

### 0.2 当日基线数字（先记住这 6 个数）

| 项 | 2026-12-17 实测值 | 对蓝图的直接影响 |
|---|---|---|
| Rust stable | **1.100.1**（channel 清单日期 2026-11-27；beta 1.102.0-beta.6） | `rust-toolchain.toml` 建议钉 `1.100.1`；主进程已在 `E:\rust` 装好该版本 |
| Bevy / bevy_ecs | **0.20.1**（2026-10-28；bevy MSRV 1.97.1、bevy_ecs MSRV 1.95.0）；0.18.1 为 2026-03-04、0.19.0 为 2026-06-19、0.20.0 为 2026-10-08 | 草案 02 §1.2 写的“Bevy 0.18（2026 年 3 月）”已落后两个 minor；06-rim-rs 用的 0.19 也不是最新 |
| rand | **0.10.5**（2026-12-09）；0.9.5、0.8.8 仍在打补丁 | 任务书列的“rand 0.8/0.9”已过时；0.9/0.10 均含 value-breaking 更改，不能把 rand 当“跨版本稳定”的确定性基座 |
| bincode | **3.0.0 是墓碑版本**（2025-12-16，包内只有 README 与一个“编译即报错”的 lib.rs）；最后可用版本 2.0.1（2025-03-10） | 草案与常见模板若引用 bincode 需全部替换；官方墓碑说明推荐 postcard / rkyv / wincode |
| pathfinding | **4.17.0**（2026-11-30，MSRV 1.88，Apache-2.0/MIT） | 可用于测试对拍与 `kuhn_munkres`；但不适合直接放热路径（无预算、有分配、无 `Unknown`），详见 §4 |
| 克隆核对 | hecs `f4bc6c74`（2026-12-13）、pathfinding `34d89143`（2026-12-05）、slotmap `eccedefc`（2026-09-04） | 三份源码均在 `repos/ext-sim/`；下文引用其 `src/...:行号` |

其他关键版本：hecs 0.11.4、shipyard 0.11.5、legion 0.4.0（2021 年后停更）、rayon 1.12.0、rstar 0.14.0、kiddo 6.4.0、noise 0.9.0、spade 2.15.1、delaunator 1.1.0、fast_poisson 1.0.2、postcard 1.2.0（稳定）/2.0.0-rc.5、rmp-serde 1.3.1、zstd 0.14.5、lz4_flex 0.14.2、slotmap 1.1.1、smallvec 1.16.6（稳定；2.0.0-rc.2 是预发布）、hashbrown 0.17.2、rustc-hash 2.1.5、criterion 0.8.2、divan 0.1.21、proptest 1.12.0、insta 1.49.0、loom 0.7.3、rapier2d 0.36.1、parry2d 0.31.1。

---

## 1. 结论速览

### 1.1 一句话总判断

**保持 02 草案的核心决策：模拟内核不使用 ECS 当数据库，用“显式 SoA + 稳定 u64 ID + 槽位表”并只依赖 `std`、`rayon`、`serde`/`serde` 派生与 `thiserror`；Bevy 只留在视图层，版本从 0.18 更新到 0.20.1 并在 `rust-toolchain.toml` 钉死工具链。** 外部 crate 只在“已验证成熟、边界清晰、不进入裁决哈希”的位置引入：`pathfinding` 做测试对拍（dev-dependency）、`rstar`/`kiddo` 做可选二级索引或离线工具、`spade`/`delaunator` 只在世界生成需要 Voronoi/Delaunay 时引入、`postcard`/`zstd`/`lz4_flex`/`blake3` 做存档容器内部编码与校验；**bincode 不可用（已停维护）**，**rapier2d/parry2d 不进内核**，**rand 不进入 `wb_core` 的随机流（保留自研 SplitMix64 无状态流）**。

### 1.2 选型总表（首选 / 备选 / 不采用）

| 领域 | 首选（版本） | 备选 | 不采用（原因） | 进入哪个 crate |
|---|---|---|---|---|
| 模拟实体存储 | 自研 SoA + `Table<T>`（与 slotmap 同构的 idx+version 键；稳定 u64 ID 另置） | hecs 0.11.4（若必须 ECS，作为库而非框架） | bevy_ecs 进内核（版本与引擎耦合、执行器顺序非拓扑、Message/Event API 随版本变）；shipyard（生态小、耦合）；legion（停更） | `wb_core`/`wb_sim` |
| 并行 | rayon 1.12.0（`par_iter_mut` + 双缓冲 / 固定分区） | std::thread 独占模拟线程 + crossbeam-channel 0.5.17 传命令/快照 | bevy_tasks 进内核（与 Bevy 0.20.x 同步升级）；自建线程池（无必要） | `wb_sim`/`wb_app` |
| 寻路 | 自研带预算与 epoch 的 A*（09 §5） + 自研反向 Dijkstra 流场 + 自研 32×32 分区粗图 | pathfinding 4.17.0 作为 dev-dependency 对拍；`kuhn_munkres` 用于有界指派（参考 09-goblin-camp） | 把 pathfinding 放热路径（无预算、返回 `Option` 无 `Unknown`、每次分配）；hierarchical_pathfinding（停更 2024-01）；JPS crate（变代价网格不适用且生态极小）；bevy_flowfield_tiles_plugin（绑 Bevy） | `wb_path`（dev: `pathfinding`） |
| 空间索引 | 自研 8×8 桶 CSR + delta/gone 覆盖层（09 §2） | rstar 0.14.0（非均匀大对象/矩形/区域的可选二级索引）；kiddo 6.4.0（静态点云离线分析） | spatial 1.0.1（近 90 天下载 37，维护弱）；bvh 0.13.0（3D BVH）；quadtree 0.5.0（低使用）；grid 1.0.1 仅可作工具层容器 | `wb_path`；`wb_world` |
| 噪声/生成 | noise 0.9.0（世界生成离线，钉版本）；Voronoi/Delaunay 首选 spade 2.15.1（鲁棒性优先） | delaunator 1.1.0 + voronoice 0.2.0（快速 2D）；fast_poisson 1.0.2（散点摆放）；fastnoise2 0.4.0（只在确认愿意引入 C++17/CMake 构建时） | simdnoise 3.1.6（crate 停更于 2020）；libnoise 1.2.0（非必需）；在 `wb_sim` 运行期用噪声 | `wb_world`（生成期）/ `tools` |
| 随机 | 自研 SplitMix64 无状态流（12 §2 已定） | rand_pcg 0.10.3（可移植、有参考向量）；rand_chacha 0.10.0（`set_stream` / `set_word_pos`）；rand_xoshiro 0.8.2（SplitMix64 + Xoshiro256++） | 模拟内核依赖 `rand` 的 `SmallRng`/`StdRng`（rand 书明确为 non-portable）；`Uniform`/浮点分布（0.9/0.10 有 value-breaking 变更）；`ahash`/`RandomState` 的随机种子进入顺序敏感处 | `wb_core`（自研）；dev 可用 rand_pcg/rand_chacha |
| 浮点确定性 | 裁决与生成用整数/定点/查表；必须的超越函数用 `libm` 0.2.16 并钉版本 | 256–1024 项整数查表（sin/cos/exp 的定点表） | `f32::sin/cos/exp/powf/atan2/...` 进入裁决（std 文档声明精度非确定）；`-C target-cpu=native` 发布构建；`-ffast-math`（稳定 Rust 无此开关，但 target-feature 会改动代码生成） | `wb_core`/`wb_sim`/`wb_world` |
| 序列化/存档 | 自研二进制容器（12 §6）+ serde 1.0.230 派生 + ron 0.12.3（内容数据）+ blake3 1.8.9（全文哈希）+ zstd 0.14.5（归档）/ lz4_flex 0.14.2（低延迟） | postcard 1.2.0（若某段想用通用编码器）；rmp-serde 1.3.1（MessagePack 兼容/调试）；bitcode 0.6.9；wincode 0.6.3（bincode 兼容迁移） | bincode（3.0.0 墓碑，2.0.1 起无人维护）；rkyv（0.8.18 可用但零拷贝校验/对齐复杂度高，仅当读档成为瓶颈再评估）；savefile/speedy（把布局控制权交给派生，与 12 §6 的段表/冷热分离冲突） | `wb_save`/`wb_data` |
| 数据结构 | smallvec 1.16.6、arrayvec 0.7.9、fixedbitset 0.5.9、indexmap 2.15.0、rustc-hash 2.1.5（固定种子）、bumpalo 3.20.4（临时 arena） | slotmap 1.1.1（若不自研 Table）；bitflags 2.13.2；bytemuck 1.25.2（`repr(C)` 列零拷贝）；rust-lapper 2.0.1（时间区间检索） | generational-arena 0.2.9（MPL-2.0、2023 停更）；typed-arena 2.0.2（2023 停更）；ahash/foldhash 默认态用于结果顺序（哈希值跨版本/平台会变） | `wb_core`/`wb_sim`/`wb_save` |
| 2D 物理 | **不引入**（网格离散规则内置） | parry2d 0.31.1 仅碰撞检测 + `enhanced-determinism`（若未来做抛物/落石/船只相撞） | rapier2d 0.36.1 进 `wb_sim` 主循环（确定性与存档复杂度、网格玩法不匹配、依赖重） | — |
| 基准/测试 | criterion 0.8.2（正式基准 + HTML）；divan 0.1.21（迭代期快速微基准）；proptest 1.12.0；insta 1.49.0；tracing 0.1.45 + tracing-chrome 0.7.2 | iai-callgrind 0.16.2（仅 Linux CI 指令计数）；dhat 0.3.3；memory-stats 1.2.0；cargo-nextest 0.9.154；sccache 0.21.0 | loom 0.7.3 不用于整模拟（只用于自研小型并发原语）；quickcheck（proptest 功能更全） | dev-dependencies / CI |

### 1.3 对五个关键争议点的直接回答

1. **模拟内核用不用 ECS？（对应 SHARED_CONTEXT Q1）** 不用 `bevy_ecs` 做内核数据库。理由不是“ECS 慢”，而是三条硬约束同时成立：① 确定性要求全序裁决（`OrderKey` 唯一排序，12 §3），而 `bevy_ecs` 的 `MultiThreadedExecutor` 明确允许系统在与当前运行系统冲突时“乱序”执行（`bevy_ecs` `schedule.rs` 0.20 主干的 `ScheduleBuildSettings::shuffle_seed` 文档），archetype 迭代顺序也不按稳定 ID；② 存档需要“按段/按列/冷热分页”的字节布局（12 §6 的 19 个段），ECS 组件列没有统一的序列化与版本迁移路径（16-veloren 的避坑即“ECS 组件没有统一序列化路径”，见 `reports/16-veloren/SUMMARY.md:27`）；③ 内核 crate 若依赖 `bevy_ecs 0.20.x`，就被绑上 Bevy 的 ~4 个月一版的破坏性节奏与 MSRV 抬升（0.20.1 的 `bevy_ecs` 依赖 `bevy_tasks`/`bevy_platform`/`bevy_utils`/`bevy_ptr`/`bevy_ecs_macros` 全部同版本号同步）。若将来确实需要 ECS 的“组件组合”表达力，首选 **hecs 0.11.4**（库而非框架、`no_std`、依赖仅 `hashbrown`+`foldhash`+`spin`+可选 `serde`、2026-12-14 仍活跃），并且只用于“具名个体/在场实体”子域，裁决仍按稳定 ID 排序。
2. **Bevy 版本？** 2026-12-17 最新稳定是 **0.20.1（2026-10-28）**，不是 0.18；0.20 的 `bevy_ecs` 已把“缓冲事件”改名为 `Message`（`MessageWriter`/`MessageReader`，`#[derive(Message)]`），`Event` 专指 `Observer` 的即时触发事件（`crates/bevy_ecs/README.md` 与本目录 `pages/bevy_ecs_event_mod.rs`）。`bevy_render`/`bevy_sprite` 0.20-dev 的 Cargo.toml 仍直接依赖 `bevy_ecs`、`bevy_app`、`bevy_asset`、`bevy_image`、`bevy_camera` 等，且 0.20 新增/拆分了 `bevy_camera`、`bevy_material`、`bevy_shape` 等子 crate——**“wb_render 只依赖 bevy_render/bevy_sprite/bevy_asset 等渲染子 crate”可以保留为“视图层内部不直接依赖 bevy 总门面”的约定，但不能理解成不传递依赖 bevy_ecs/bevy_app**；禁止依赖 Bevy 的边界应写成 `wb_core/wb_data/wb_path/wb_world/wb_sim/wb_save/wb_headless` 六个 crate。
3. **bincode 还能用吗？** 不能。bincode 3.0.0（2025-12-16）是维护者因骚扰事件发布的“墓碑版”，docs.rs 原文：“as its final release is being published containing only this README, as well as a lib.rs containing only a compiler error”；文档同时给出替代建议：`wincode`（bincode 兼容）、`postcard`（气质相近）、`rkyv`（零拷贝）。blueprint 12 §6 的自定义二进制容器方向不受影响，但任何示例/依赖里的 `bincode` 必须删除。
4. **“后台切片”能不能开线程？** 不能另开线程写世界（13 §2“模拟独占一个线程”与 09 §6“超过 1 ms 的切片放后台”存在措辞冲突，见 baseline review C-06）。外部证据支持“**同线程跨帧状态机**”：14-space-station-14 的大气系统以 15 TPS、每帧 3 ms 预算跑可续状态机（`reports/14-space-station-14/ESSENCE.md:55`），寻路每 tick 256 请求、3 ms 预算（同处）；12-mindustry 的流场用独立低优先级线程 + 12 ms 预算 + `completeWeights` 完成副本发布（`reports/12-mindustry/ESSENCE.md:73-77`），但同一份报告也记录其 `fields`“主线程读、寻路线程写”的危险用法（`:86`）。结论：**“切片”一律是同一模拟线程内的分帧状态机；rayon 只能用于“只读输入→分区/双缓冲写”的阶段 2/3/4。**
5. **浮点确定性怎么办？** Rust `std` 的 `f32`/`f64` 文档对 `sin`、`cos`、`tan`、`exp`、`ln`、`powf`、`atan2`、`hypot` 等逐项标注 “**Unspecified precision** — The precision of this function is non-deterministic. This means it varies by platform, Rust version, and can even differ within the same execution from one invocation to the next”，且 NaN 位模式“not guaranteed to be portable or even fully deterministic”。所以 02 §5“裁决用整数/定点”必须扩展为“**生成期的噪声/气候/生态公式也不得依赖 std 超越函数**”：要么查表（定点 Q16.16 + 整数插值），要么显式调用 `libm` 0.2.16 并钉死版本，并在 CI 加跨平台向量测试。

---

## 2. ECS 选型：bevy_ecs / hecs / shipyard / legion

### 2.1 四个候选的硬事实（2026-12-17 实测）

| crate | 最新版（日期） | 许可证 | MSRV | 最近提交 | 近期下载（90 天） | 依赖闭包（Cargo.toml 核对） | 维护状态 |
|---|---|---|---|---|---|---|---|
| **bevy_ecs** | 0.20.1（2026-10-28） | MIT OR Apache-2.0 | 1.95.0（bevy 总包 1.97.1） | 2026-12-17（Bevy 主干） | 3,437,026 | bevy_ptr / bevy_reflect（默认 feature）/ bevy_tasks / bevy_utils / bevy_platform / bevy_ecs_macros；slotmap、indexmap、fixedbitset、smallvec、arrayvec、bumpalo、concurrent-queue、crossbeam-utils、nonmax、variadics_please、thiserror、derive_more、bitflags；rand 0.10（仅 `debug` feature） | 高度活跃；每 ~3–4 个月一个破坏性 minor |
| **hecs** | 0.11.4（2026-12-14） | MIT OR Apache-2.0 | 1.81 | 2026-12-14 | 242,095 | hashbrown 0.17、foldhash 0.2、spin 0.12；可选 hecs-macros、serde 1 | 活跃（Cargo.toml 自带 `maintenance = actively-developed`） |
| **shipyard** | 0.11.5（2026-07-10） | MIT OR Apache-2.0 | 未声明 | 2026-11-20 | 30,122 | hashbrown、atomic_refcell、shipyard_proc 等（包体 1.35 MB，含文档） | 活跃但用户面小 |
| **legion** | 0.4.0（2021-02-25） | MIT | 未声明 | **2021-10-03** | 17,754 | rayon、smallvec、uuid 0.8、parking_lot 0.11、crossbeam-channel 等老旧依赖 | **停更 5 年，不采用** |

### 2.2 bevy_ecs 独立使用方式与关键 API（0.20 核对）

bevy_ecs README 明确写“created specifically for Bevy's needs, but it can easily be used as a standalone crate in other projects”，并给出不启动 App 的独立用法：`World::new()` → `world.spawn((Position, Velocity))` → `let mut schedule = Schedule::default(); schedule.add_systems(movement); schedule.run(&mut world);`（`pages/bevy_ecs_README.md:119-158`）。核心概念：

- **Component**：`#[derive(Component)] struct Position { x: f32, y: f32 }`；**Resource**：`#[derive(Resource)]` 单例，用 `world.insert_resource`/`Res<T>`/`ResMut<T>` 访问；
- **Schedule / SystemSet**：`schedule.add_systems((a, b.before(c).after(d)))`，`configure_sets(Schedule, SetA.after(SetB))`，支持 `.chain()` 与 `Chain::set_chained_weak`（只在冲突时排序，`schedule.rs` 0.20 的 `Chain` 枚举含 `Independent`/`Chained`/`ChainedWeak`）；`ScheduleBuildSettings::ambiguity_detection` 默认 `LogLevel::Ignore`、`hierarchy_detection` 默认 `Warn`（`pages/bevy_ecs_schedule.rs:1940-1975` 附近）；
- **事件已分裂为两套**：`Message`（缓冲、拉取式，`MessageWriter`/`MessageReader`，`World::write_message` 一类；README 示例 `Message("Hello")`）与 `Event`（即时触发，`world.add_observer(|e: On<Speak>| ...)`，`world.trigger(Speak)`）。草案 02 §6 若沿用旧版 `EventWriter/EventReader` 写法，在 0.20 需改为 `MessageWriter/MessageReader`；
- **实体表示**：`Entity { index: EntityIndex(NonMaxU32), generation: EntityGeneration(u32) }`，`#[repr(C, align(8))]` 共 64 位，小端下 index 在前；`EntityGeneration::after_versions_and_could_alias` 文档明示 u32 generation 会回绕（`pages/bevy_ecs_entity_mod.rs:238-300, 440-480`）。`Entity::to_bits`/`from_bits` 的文档写的是“不保证结构、仅在**同一应用实例内**有意义”，**不能当存档稳定 ID**；
- **调度执行器**：`Schedule::default()` 的默认执行器由 `default_executor()` 决定，`multi_threaded` feature 开启时可用 `MultiThreadedExecutor`；文档明示 “The MultiThreadedExecutor allows systems to run out-of-order if the 'next' system has a conflict with a currently-running system. However, the multi-threaded executor can also produce orderings that are **not possible** in single-threaded execution, given a provided topographic system graph sort”（`pages/bevy_ecs_schedule.rs:1948-1952`）。这是“ECS 调度天生带不确定性”的第一手依据；
- **独立使用代价**：依赖闭包仍包含 `bevy_tasks`（async-executor、futures-lite、async-task、async-channel、concurrent-queue、crossbeam-queue）与 `bevy_platform`/`bevy_utils`，`default` features 还带 `bevy_reflect` 与 `backtrace`；`Cargo.toml` 的 `version = 0.20.0-dev` 与 Bevy 全仓同步。若 `wb_sim` 使用它，Bevy 大版本升级时 `wb_sim` 无法独善其身。

### 2.3 hecs（0.11.4）独立使用与细节

hecs 的定位是“a library, not a framework”：没有显式 System 抽象，用普通循环查 `World`。核对 `repos/ext-sim/hecs/src`：

- `World::spawn(components)` 返回 64 位 `Entity { id: u32, generation: NonZeroU32 }`（`entities.rs:15-20`）；有 `spawn_at`、`reserve_entity`、`reserve_entities`、`freelist()`/`set_freelist()`、`spawn_column_batch`/`spawn_column_batch_at`（`world.rs:133, 215-243, 307-321, 1012-1022`）——**读档时可恢复精确 Entity 句柄与 freelist**，这是它比 bevy_ecs 更适合“读档续跑”的加分项；
- 内部按 archetype 分组，每组每组件一列（columar）；`ArchetypeSet.archetypes: Vec<Archetype>`（`world.rs:1292-1304`）按创建顺序排列，查询按 archetype 顺序、组内按稠密数组顺序迭代（`query.rs:725-760, 869-920`）。因此**迭代顺序确定但不按稳定 ID 排序，且依赖生成/删除历史**；如果裁决需要“稳定 ID 升序”，应自己收集后按 ID 排序，或直接用我们的 SoA（`ids: Vec<PersonId>` 按槽位维护，按 ID 排序的 `sorted_ids: Vec<PersonId>` 另存）；
- 删除时 generation 递增（`entities.rs:380-384`），slot 复用安全；over 2^32 次复用仍会回绕——与蓝图 `generation: u32` 同风险，需在文档中写明；
- 提供 `CommandBuffer`（延迟结构修改）、`ChangeTracker`/`Changes`（变更检测）、`PreparedQuery`/`View`（预先解析访问元数据）、`Or`/`With`/`Without`/`Satisfies` 查询组合；
- 序列化是**半手工**：`column-serialize` 要求实现 `SerializeContext`/`DeserializeContext`，按 archetype 记录组件 ID 列表再逐列编码（`examples/serialize_to_disk.rs` 全文）；`row-serialize` 为逐行。没有版本迁移、没有字段级缺省策略——蓝图 12 §6-§8 的段表、`Assumption` 与迁移管线仍需自己写；
- 并行：hecs 本身不含调度器，可 `query_mut().into_iter().for_each` 串行，也可 `view_mut::<Q>()` 取 `View` 后配合 rayon 按 `BatchedIter`/`batch()` 分片（`query.rs:746` 的 `iter_batched`）。没有“系统依赖图自动并行”。

### 2.4 shipyard 与 legion 简述

- **shipyard 0.11.5**：默认 `parallel` feature 开启，提供 `Workload`/`IntoWorkload` 的并行调度、`View`/`ViewMut`/`UniqueView`、sparse-set 存储、`serde1` feature、`track` 变更跟踪；优点是把“并行 + 易用”做得较完整，缺点是用户面小（90 天下载 3 万，约为 hecs 的 1/8）、文档与版本节奏跟随个人维护者，且无引擎独立性叙事；对我们要“内核不依赖引擎、可审源码”的目标来说收益不明显。
- **legion 0.4.0**：最后一次发布 2021-02-25，最后提交 2021-10-03，依赖 `uuid 0.8`、`parking_lot 0.11` 等老 crate；**不采用**，仅作为“Archetype ECS 曾在 Rust 流行过”的历史注脚（hecs README 也把它列为思想来源之一）。

**性能/易用性横向对比（无实测数据，按结构与文档推断 `[推断]`）**：① 存储：bevy_ecs 用 Table/Archetype 列 + 批量迁移（`storage/table/mod.rs`），hecs 用 archetype 分组列，shipyard 用 sparse-set（EnTT 风格）——archetype 列对“遍历大量同组件实体”缓存最友好，sparse-set 对“频繁增删单个组件”更便宜；② 调度：bevy_ecs/shipyard 自带并行调度器（bevy_ecs 的 `MultiThreadedExecutor`/`Schedule`，shipyard 的 `Workload` + `parallel` 默认 feature），hecs 不提供调度（由调用方自己写循环/rayon）——对“内核只要确定性循环”的我们，hecs 的“没有调度器”反而是优点；③ 易用性：bevy_ecs 的 `Query`/`Res` 参数注入与 `Commands` 最省样板，但 0.20 的 `Message`/`Event` 二分与 `EntityWorldMut` 的 fallible API 需要重新学习；hecs 的类型化 `query_mut::<(&mut A, &B)>()` 与 `EntityBuilder` 简单直接；shipyard 的 `View`/`Unique` 介于两者之间；④ 与 Bevy 耦合：bevy_ecs 版本号与 Bevy 同步（0.20.1），hecs/shipyard 独立版本（0.11.4/0.11.5）不随 Bevy 变；⑤ 脱离引擎：四者都能独立使用，但只有 hecs/shipyard 是“引擎无关”的独立 crate，bevy_ecs 的默认 feature 带 `bevy_reflect`/`bevy_tasks`/`async_executor`。定量性能应以各 crate 自带 benches（hecs `benches/bench.rs`、bevy_ecs 的 `benches`）或我们自己的 B-05 为准，本报告不引用未经核对的第三方跑分。

### 2.5 对照调研中的 Bevy 项目与自研 ECS / Arch / specs 经验

- **02-gaia-maker（Rust edition 2024 + Bevy 0.15 + noise + rand 0.9 + rayon + rmp-serde/zstd）**：核心不是 ECS 驱动，而是单个大 `Planet` Resource + `Sim` SoA 双缓冲工作区；`Planet::advance` 固定 12 阶段；“Bevy ECS 只用于状态、事件、系统排序与精灵组件”`reports/02-gaia-maker/ESSENCE.md:7`。双缓冲并行模式是 `par_iter_mut().zip(par_iter())` 读旧写新再 `mem::swap`（`ESSENCE.md:180`）。其坑也很清楚：并行闭包里每格 `misc::get_rng()` 新 RNG、不可复现（`ESSENCE.md:181`），且 `Sim.rng` 不入档（SUMMARY 的避坑段）。**启示**：ECS 做“壳”与 SoA 做“核”可以共存；把逐格/逐单位状态放进 ECS 是它明确弃用的路线（DEEP_DIVE 标题即“这不是一个 ECS 驱动模拟的项目”，`reports/02-gaia-maker/DEEP_DIVE_bevy_ecs_patterns.md:5-7`）。
- **06-rim-rs（Bevy 0.19 仅前端 + 无 Bevy 依赖的 `rimworld_sim`）**：`rimworld_sim` 编译期不依赖 Bevy；Bevy 侧只用 `FixedUpdate` + `Time::<Fixed>::from_hz(60)` 驱动 `Sim::tick()`、以 Resource + Component + `.chain()` 通信，**全仓未用 Event/Message/Observer/States**（`reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md:621-630, 674`）；`FixedUpdate` 持 `ResMut<SimState>` 与读 `SimState` 的 `Update` 系统不会并发，因此**没有模拟并行**（同文件 `:754`）。**启示**：与蓝图“模拟独占线程 + 视图只读快照”同构的最直接可行性证据；“Bevy 0.19 的 Event 体系完全未使用”也说明视图层用 Resource + 命令通道就够。
- **14-space-station-14（C# / RobustToolbox，ECS 极大成者）**：原型分发表 + 定向事件总线 + 数百系统撑起 1,100+ 内容系统，是“ECS 路线最强论据”的代表；但它的组件查询仍是按组件字典枚举（作者注释“将来用 Arch”），并留下“别每 tick 查询所有电力组件”的 TODO（`reports/14-space-station-14/SUMMARY.md:27`）。结论：ECS 的收益在“系统/组件种类极多、社区并行贡献内容”，代价是枚举/序列化/顺序治理。
- **16-veloren（Rust specs ECS + 独立 rtsim 离屏表）**：在场实体用 specs，离屏全图 NPC 放独立 `Data` 表；被否方案是“把未加载 NPC 常驻为休眠 ECS 实体”，理由正是“内存/过滤成本不可控，ECS 组件也没有统一序列化路径”（`reports/16-veloren/SUMMARY.md:27`）。这与我们“名册 SoA 全量持久化 + 视图 ECS 只放可见实体”的分层一致。
- **23-thrive（C# Arch ECS，代码生成时间表 + CommandBuffer）**：纯模拟 ECS + 表现投影；更新期禁止 `Create`/删除、改走 CommandBuffer/删除队列（`reports/23-thrive/ESSENCE.md:33-37`）。这条纪律对我们同样成立：**任何“结构修改延迟到阶段末”的设计都比直接改容器更稳**，我们的“阶段 1–8 固定 + 裁决队列”等价于这个纪律。
- **19-citybound（无 ECS，纯 Actor 单线程）**：反例证明“单线程事件驱动也能做城市模拟”，但其 `thread_rng` 生成 ID、单线程 + `static mut`、每车道/每出行一个 Actor 的代价（`reports/19-citybound/ESSENCE.md:22, 44-49`）说明**不要在 SoA 与 Actor 之间摇摆**；蓝图选 SoA + 分频是折中。

### 2.6 推荐与重访触发条件

**推荐（结论 SF-03）**：维持 02 §3.1 “显式 SoA + generational index，不用 ECS 当数据库”。为回应 baseline review 的“缺被否 ECS 路线最强论据”，在 02 §3.1 增补：

- 最强论据：当组件组合数爆炸（>30 种组件、任意组合）、需要第三方/Mod 以“新系统 + 新组件”方式挂接且不重编译内核、或“在场实体”增删极频繁时，archetype ECS（bevy_ecs 0.20.1 / hecs 0.11.4）的查询自动过滤与缓存局部性优于手写 SoA 列。
- 我们不选的原因：WorldBox-like 的实体种类是**封闭枚举**（人、动物、物品、建筑、船…），每类字段稳定、由 12 个文档定义；我们的核心成本在“2000 具名 + 2 万抽象”的逐人列更新与存档，而非“组合查询”；且 ECS 迭代顺序/并行执行器与 12 §3 的全序裁决冲突。
- **重访触发条件**：① 原型实测 `wb_sim` 单步 >4 ms 且 profiler 显示 30% 以上耗在“多列满载 SoA 的无效读写”；② 出现必须由内容包动态增删组件种类的需求（Mod 新实体类型 > 50 种且字段各异）；③ 需要引入第二方系统（如第三方 AI 模块）挂接内核。满足任一，先做 2 周 hecs 0.11.4 的“在场实体子域”对照原型；不满足则永久保持 SoA。

---

## 3. 并行：rayon / bevy_tasks / std::thread / crossbeam

### 3.1 候选事实

| crate | 最新版（日期） | 许可证 | MSRV | 近期下载 | 定位与关键 API | 结论 |
|---|---|---|---|---|---|---|
| **rayon** | 1.12.0（2026-04-14） | MIT OR Apache-2.0 | 1.80（crates.io；README 主干写 1.85） | 206,033,530 | 数据并行库：`par_iter`/`par_iter_mut`/`par_chunks`/`par_sort`/`join`/`scope`/`ThreadPoolBuilder`；`collect::<Vec<_>>()` 对 `IndexedParallelIterator` 保序 | **首选**（阶段 2/3/4 内部） |
| **crossbeam** | 0.8.5（2026-09-05） | MIT OR Apache-2.0 | 1.61 | 36,549,428 | `crossbeam-channel` 0.5.17（MPMC）、`crossbeam-deque` 0.8.8（work-stealing deque）、`crossbeam-utils` 0.8.23（`CachePadded`、`Backoff`） | 备选：**只用于**命令/快照通道与自建小池；`rayon` 已内含 deque |
| **std::thread** | 标准库 | — | — | — | `thread::Builder`、`mpsc`、`Arc<Mutex>`；`Condvar`/`Barrier` | **首选**（独占模拟线程 + 固定步时钟） |
| **bevy_tasks** | 0.20.1（2026-10-28） | MIT OR Apache-2.0 | 随 Bevy | 3,422,670 | async 任务执行器：`TaskPool`/`ComputeTaskPool`、`Task`/`block_on`、`async_executor` | **不进入内核**；仅在 `wb_app` 内随 Bevy 使用 |
| Tokio / async-std | — | — | — | — | 异步 I/O 运行时 | 不采用（游戏模拟无网络 I/O，且依赖重） |

核对要点：
- `rayon` 的“确定性”来自使用方式而非库保证：`par_iter().map(...).collect::<Vec<_>>()` 保持输入顺序；`.for_each()` 里向共享 `Vec` 写入需要 `Mutex` 且顺序不定；`.reduce()`/`.sum()` 对浮点不满足结合律，结果随分块变化；`.par_bridge()` 把非索引迭代器桥接为并行，**顺序不定**，禁止用于输入产生顺序敏感输出的阶段。推荐的确定性写法是 **`par_iter_mut()` 写各自独立输出槽**（双缓冲的 `new` 场）或 **`par_chunks_mut(N)` 按固定分块写**，并在文档中把“输入分块方式”作为算法的一部分固定下来。
- `rayon` 在 `wasm32-unknown-unknown` 上默认退化为顺序迭代（README “By default, when building to WebAssembly, Rayon will treat it as any other platform without multithreading support and will fall back to sequential iteration”），因此 `wb_sim` 不必为 wasm 写两套代码；浏览器多线程需 `wasm-bindgen-rayon`。
- `crossbeam-channel` 用于 `wb_app` → 模拟线程的 `Command` 队列与模拟线程 → 视图的快照/差量通知；它是 MPMC，可多生产者，适合“输入系统 + 脚本 + 回放”多来源。但**命令去重仍靠单调 `seq`**（12 §5），通道本身不保证顺序，跨生产者到达顺序不确定 → 命令进入阶段 1 前必须按 `seq` 排序/去重（草案已写“按 `seq` 串行”）。
- `bevy_tasks` 是 async 执行器（`TaskPool` + `async_executor` + `async-channel` + `concurrent-queue`），为 Bevy 的资产加载/渲染异步任务服务；给模拟内核用它只会把内核与 Bevy 版本绑在一起，且“async 任务”语义不如 rayon 的“确定性分片”清晰。

### 3.2 任务划分模式（结合蓝图与调研）

| 模式 | 蓝图落点 | 做法 | 确定性要点 | 真实项目证据 |
|---|---|---|---|---|
| **独占模拟线程** | 02 §4、13 §2 | 模拟线程独占 `World`，1× = 100 ms/tick、10× = 10 ms、100× 尽力，记录实测倍率 | 与帧率无关；view 只读快照 | 06-rim-rs 的 `FixedUpdate` 驱动 `Sim::tick`（`reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md:627, 699`）；前作教训“FPS 198 但整世界 33 步/秒”（13 §2.2） |
| **按 chunk 并行（双缓冲）** | 12 §1 阶段 2、13 §4 | 读旧场 `a`，写新场 `b`；每个 chunk 只写自己的 `b` 区段；`mem::swap` | 分块固定（32×32 或 8×8）；写目标互不重叠；边界读取旧场固定快照 | 02-gaia-maker 温度/水汽 `atemp_new` 双缓冲 + `par_iter_mut().zip(par_iter())`（`reports/02-gaia-maker/ESSENCE.md:178-180`）；20-powder-toy 双网格粗格场（`reports/20-powder-toy/SUMMARY.md:10`） |
| **按分区并行（ID 取模）** | 12 §1 阶段 3/4 | `PARTS=16` 固定分区，`entity_id % PARTS`；每分区只写自己的 `Vec<Intent>` 缓冲；合并时按分区索引升序再按 `OrderKey` 全排序 | 分区是 `(id, 常量)` 的纯函数，不依赖线程数；合并结果唯一 | 12 §3 的 `merge()` 伪代码；16-veloren 离屏 NPC 按 `(seed+tick)%10` 分十批 + `par_iter_mut`（`reports/16-veloren/SUMMARY.md:13`） |
| **按系统并行（DAG 调度）** | 不用于内核 | bevy_ecs `Schedule` / shipyard `Workload` 自动检测读写冲突后并行 | 冲突判定靠组件/资源访问；需要严格链才保序；`MultiThreadedExecutor` 可产生非拓扑序 | bevy_ecs 0.20 `schedule.rs:1948-1952`；shipyard README “parallel (default)” |
| **请求队列 + 时间预算** | 09 §6、13 §4 | 寻路/流场请求入队，每 tick 取固定预算（条数或毫秒）处理，剩余留到下 tick | 预算计数与顺序必须按请求 ID/优先级固定，不能依赖墙钟（否则线程/机器不同结果不同——若只是推迟执行，下一 tick 结果仍要一致） | 14-space-station-14 每 tick 256 请求、3 ms（`reports/14-space-station-14/ESSENCE.md:55`）；12-mindustry 流场 12 ms 预算 + `completeWeights` 完成副本（`reports/12-mindustry/ESSENCE.md:73-77`） |
| **跨帧状态机** | 09 §6“切片放后台” | 同一线程维护 `cursor`/`frontier`，每次 `poll(budget)` 继续；结果完成时原子替换上一版 | 状态机步进次数是 `(tick, budget)` 的纯函数，线程数无关；若按墙钟预算则不同机器步数不同 → [推断] 必须用“每 tick 固定扩展节点数”或“按预算且结果不进入裁决” | SS14 大气 `Revalidate→TileEqualize→ActiveTiles→…` 超时保存游标（`reports/14-space-station-14/SUMMARY.md:12`）；Veloren `Astar::poll(iters)` 可中断分帧（`reports/16-veloren/ESSENCE.md:131-137`） |

### 3.3 确定性并行的注意点（建议写入 02 §4/§5 与 14 §2）

1. **浮点归约禁止并行**：`f32` 加法不满足结合律，`par_iter().sum::<f32>()` 的累加树随线程数/分块变化；所有账本求和用 `i64`/`u64` 定点，或串行按 ID 序累加。
2. **线程数不影响结果的三条硬规则**：① 写目标按固定分区/固定块分配（`id % PARTS` 或 `chunk_index % N`），不按“工作线程”分配；② 合并顺序固定（先按分区索引升序再按 `OrderKey` 全排序，12 §3 已有）；③ 不在并行闭包里读“其他分区在本步会被写的数据”（读旧场/只读快照）。
3. **不为并行牺牲结果**：09 §6 的“超过 1 ms 切片、下一 tick 继续”如果按墙钟切，不同机器会完成于不同 tick → 行为分叉。建议改为“**每 tick 固定扩展节点数**（例如 4096 节点/ tick）”，或保持“流场未就绪时用旧场/短程 A*，但就绪 tick 由节点计数决定”。这条需要回写到 09 §6 与 baseline review C-06。
4. **rayon 全局池 vs 自建池**：`wb_headless --threads N` 应通过 `ThreadPoolBuilder::new().num_threads(n).build()` 得到私有池并在 `run_step` 中 `pool.install(|| ...)`，这样 1 线程对照与 8 线程测试不会互相污染，也不会影响 Bevy 的全局池。`bevy_tasks`/Bevy 的 `ComputeTaskPool` 与模拟线程分属两套池，不要共享（避免视图负载改变模拟调度）。
5. **Loom/crossbeam 的适用范围**：需要原子交接的只有命令通道与三缓冲快照发布（`arc-swap` 1.9.5 已成熟，可直接使用，`Publisher` 的 `ArcSwap<Frame>` 与草案 12 §4.1 一致）。`loom` 0.7.3 只适合给自研的小型无锁结构（例如自定义 ring buffer）做模型检查，不要把整个模拟丢给 loom。

---

## 4. 寻路：pathfinding / HPA / 分层 / 流场 / 多线程

### 4.1 候选事实

| crate / 方案 | 最新版（日期） | 许可证 | 维护 | 能力与限制（实读源码/README 核对） | 结论 |
|---|---|---|---|---|---|
| **pathfinding** | 4.17.0（2026-11-30） | Apache-2.0/MIT | MSRV 1.88，edition 2024，最近提交 2026-12-05 | `directed::astar`（A*，节点 `N: Eq + Hash + Clone`，代价 `C: Zero + Ord + Copy`，内部 `BinaryHeap` + `FxIndexMap<N,(usize,C)>`，每次调用分配；返回 `Option<(Vec<N>, C)>`，**无预算参数、无 `Unknown` 三态**）；`astar_bag`（全部最短路，文档注明返回顺序 non-deterministic）；`fringe`/`idastar`/`dijkstra`/`dijkstra_bidirectional`/`dijkstra_all`/`dijkstra_reach`（全图距离/可达集）；`bfs`/`dfs`/`connected_components`/`strongly_connected_components`/`topological_sort`/`kruskal`/`prim`/`yen`；`kuhn_munkres`（匈牙利最大/最小权匹配）；`grid::Grid` 与 `matrix::Matrix`（邻接矩阵/网格容器）。**无 JPS、无 HPA*、无流场/多源 Dijkstra 专用 API**（`dijkstra_all` 可近似当距离图但节点是 `N: Hash+Clone`）。4.17 新增调用方自定义 tie-break 与 Bellman-Ford（`CHANGELOG.md` v4.17.0） | **dev-dependency 对拍/工具**；不进热路径 |
| **hierarchical_pathfinding** | 0.5.0 | 见 crates.io | 最近提交 2024-01-02，下载 1.6 万 | HPA* 风格“网格分块 + 缓存块入口间路径图”；近似路径，可设 `config.perfect_paths` 求精确；无并行/预算 API | 不采用（停更；与自研 32×32 分区等价） |
| **bevy_flowfield_tiles_plugin** | 0.16.0 | 见 crates.io | 下载 2 万 | Bevy 插件：tile 流场寻路；与 Bevy 版本耦合 | 不采用（视图层插件，不进内核） |
| **jps / grid_pathfinding** | 1.1.1 / 0.3.0 | 见 crates.io | 下载 <1 万 | 跳点搜索（JPS）；适用于**均匀代价** 8 邻接网格 | 不采用（地形代价 10–24 + 穿角规则使 JPS 剪枝前提不成立；低使用量） |
| **自研**（09 已有）：局部 A* + 反向流场 + 32×32 分区粗图 + 路线缓存 | — | 项目自有 | — | 09 §5–§8 已给出伪代码：`AStar { g, parent, stamp, heap, epoch }`、`Node { score, cost, cell }` 全序、`PathResult::{Found, No, Unknown}`、流场 `build_flow` 反向 Dijkstra、`PartitionGrid` 分量 + portal + 粗搜 + 细化 | **首选**（按 09 实现，做原型基准 B-03/B-04） |

### 4.2 pathfinding 4.17.0 实读细节（为什么只做 oracle）

从 `repos/ext-sim/pathfinding/src/directed/astar.rs` 读到的实现要点：

- 入口签名 `astar<N, C, FN, IN, FH, FS>(start, successors, heuristic, success) -> Option<(Vec<N>, C)>`，`successors(node)` 返回 `IntoIterator<Item=(N, C)>`（可以返回 `SmallVec`/数组，不必 `Vec`）；`start` 为 `&N`；`parents: FxIndexMap<N, (usize, C)>` 以 `N` 为键存父指针与 g 值，`to_see: BinaryHeap<SmallestCostHolder>` 存 `(estimated_cost, cost, index)` 并反向比较当最小堆用；
- 平局规则写在文档里：`# Tie-breaking: Nodes whose estimated total cost is equal are taken in order of decreasing cost from the start`（即同一 f 值优先更深节点），并给出“开放 120×120 网格上精确启发式时扩展 238 节点 vs 14,399 节点”的说明；4.17 允许用“把 tie-break 夹进启发式的小数余量”方式自定义平局（文档示例 `STEP=1024`）；**但平局顺序依赖 `BinaryHeap` 的具体实现与插入顺序**，不是我们 09 §5 规定的 `(score, cost, cell)` 显式全序——若拿它做对拍，只能比较路径代价，不能逐格比较路径本身（除非再加明确的 tie-break 或后处理排序）；
- `astar_bag` 文档直接注明“returns all shortest paths (in a non-deterministic order)”；其 `sinks: Vec<usize>` 与 `zero_cost_edge` 处理零代价环；
- `dijkstra_all(start, successors) -> HashMap<N, (N, C)>` 返回所有可达节点的 `(parent, cost)`，可用来对拍流场的 `dist`，但返回 `HashMap` 不稳定迭代序——对拍时按 cell 排序；
- `kuhn_munkres(weights) -> (C, Vec<usize>)` / `kuhn_munkres_min`：矩形矩阵，复杂度 O(n³)；对应 09-goblin-camp 的 `JobManager`“每优先级/每类最多 20 个作业上用 `10000 - 距离` 做有界匈牙利匹配”（`reports/09-goblin-camp/SUMMARY.md:11`，原 `Source/Task/JobManager.cpp:376-518`）。如果我们的“派工/匹配”需要全局最优小规模指派，可直接复用此实现（测试/离线或低频阶段；每 tick 上限 20 个的规模可控）。

### 4.3 对照项目的寻路实现与性能经验（写进 09 的对照表）

| 项目 | 做法与数字 | 可借鉴 / 避坑 | 锚点 |
|---|---|---|---|
| **06-rim-rs** | 自写 4 叉堆 `Frontier` + 固定邻接序 `N,S,E,W,NE,SE,SW,NW` + octile 启发式 + `Closed` 重开余量；`PathGrid { costs: Grid<u32>, full_buildings: Grid<bool> }`；**每次搜索分配 `area` 个 `Node`**；被阻挡立即同步重寻路；无分层/流场；`can_reach` 对每个候选跑一次 A* | 抄：`PathGrid` 由 `Map` 派生与统一重建入口、`find_path_touch`（到目标 1 格内即成功）、重开余量思想；避：每次分配、同步即时重寻路、逐候选 A* | `reports/06-rim-rs/ESSENCE.md:69-74` |
| **06-rim-rs 区域图** | `REGION_SIZE=12`；区内 4 连通分量 → region；`RegionType ∈ {Normal, Portal, ImpassableFreeAir}`；两次 `flood` 推导 `room_of` 与 `component_of`；`traverse(root, entry, processor, max_regions)` 带上限 BFS；`MAX_REGIONS_BEFORE_GLOBAL=30` 回退全局 | 抄：用同一 `flood(accept)` 生成“房间/空气/连通分量”多层索引；带 `max_regions` 上限防全图 BFS；避：整图 `Regions::build` 大重建（宜按 chunk 局部重建） | `reports/06-rim-rs/ESSENCE.md:77-82` |
| **12-mindustry 流场** | `Pathfinder`：瓦片状态打包 `int[] tiles`；独立低优先级线程 `sleep(33ms)`；每个 `Flowfield` 前沿 `updateFrontier(path, maxUpdate=12ms)`，完成时发布 `completeWeights`；主线程 `getNextTile` 只做 8 邻域比较；`PathfindQueue` 用 `int[] queue + float[] weights` 零分配二叉堆；任何 tile 变更标脏（主线程每 100ms 统一标脏） | 抄：流场完成副本发布、零分配堆、完成前用旧场；避：`fields` 主线程读/寻路线程写（`:86` 记录 TODO 危险用法与 `catch(Exception ignored)` 掩盖崩溃）；避：任何 tile 变更触发全场刷新 | `reports/12-mindustry/ESSENCE.md:73-78, 86` |
| **12-mindustry 控制寻路** | `ControlPathfinder`：`clusterSize=12`、`clusters[256][][]`；后台 30 FPS、12ms/帧预算维护簇内边与局部流场；直线 raycast 快路径（`lastRaycastTile/world.tileChanges` 缓存）覆盖大多数指令；`fields` 按 `(destPos, costId, team)` 缓存，1 秒失效检查时保留 `oldCache` 平滑过渡 | 抄：raycast 直达快路径；1 秒失效 + 旧场平滑；簇=12×12 与 09 §7 `PART=32` 是同一思想的粒度差异（12 更细 → portal 更多、粗搜更贵；32 是 1024² 下 1024 分区，需基准 B-03b 对比 12/16/32） | `reports/12-mindustry/ESSENCE.md:81-86` |
| **13-widelands** | 旗图寻路：`RoutingNode` 内嵌 `mpf_cycle_`/`mpf_cookie`/`realcost`/`backlink`/`estimate`；`cycle` 判是否访问过、`cookie` 判是否在堆中 → O(1) 清状态免 memset；`Router::find_nearest` 多源 A* 一次求最近供给旗；边权含拥堵惩罚 `c += c*(fillA+fillB)/2`；整个 `findpath` 持 `kPathfinding` 锁（不并行） | 抄：节点内嵌版本号/堆内标记（我们的 `stamp: Vec<u32>` + `epoch` 同构，且对独立数组实现更干净）；多源 A* 替代“每次目标一次搜索”；避：寻路全局锁与节点强耦合 | `reports/13-widelands/ESSENCE.md:71-74, 138-141` |
| **16-veloren** | `Astar { iter, max_iters, max_cost, potential_nodes: BinaryHeap<PathEntry<S>>, visited_nodes: HashMap<S, NodeEntry<S>>, closest_node }`；`poll(iters, heuristic, neighbors, satisfied) -> PathResult<S>` 每次最多展开 `iters` 个节点，返回 `Path(s, cost)` / `Exhausted(closest_path)` / `None(closest_path)` / `Pending`；`PathLength::{Small,Medium,Long,Longest}` → `max_iters=500/5,000/25,000/75,000`，每帧 `poll 250/400/500/750`；`Chaser` 缓存搜索状态最多 10 个；两级导航：站内 tile A*（`ASTAR_ITERS=1000`）+ 站间 `Track` 图 A*（250 次迭代）+ 无路直线兜底 | 抄：`Pending` 可续 + `Exhausted(closest)`（近邻目标/逃向时的“最接近路径”）、按路径长度分档预算；避：`HashMap` 键状态在大图上内存/清空成本高 | `reports/16-veloren/ESSENCE.md:58-64, 131-137` |
| **14-space-station-14** | 寻路系统每 tick 256 请求、3 ms 预算、`Parallel.For`；大气 15 TPS、3 ms/帧预算、跨帧状态机；JobQueue 注释记录“寻路队列多线程化失败”历史 | 抄：固定时间/数量预算 + 只并行“逐请求独立、输出可延后合并”的段；避：共享队列在并行区修改 | `reports/14-space-station-14/ESSENCE.md:55-56` |
| **09-goblin-camp** | `CacheTile` 只读导航缓存（地形代价 + 火 +500 + 桥 + 水深 min(20,depth) + 门/陷阱等）；`NPC::findPath` 每次 `new TCODPath`，`pathingThreadCount < 12` 则开 `boost::thread` 否则同步；`tFindPath` 持 `pathMutex`/`cacheMutex` 共享读锁并预扫危险格；移动遇占用用 `FindEquivalentMoveTarget` 三点公共邻格绕行 | 抄：可写世界 / 只读导航缓存 / 脏集合三分离；避：按需开线程而非池化；避：超限退化阻塞主线程；避：每格两个 `std::set` | `reports/09-goblin-camp/ESSENCE.md:52-58` |
| **19-citybound** | 每条 `Lane` 实现 `Link`，非路口车道自任 landmark（入度≥3），3 跳内传播路由表（`hops_from_landmark < IDEAL_LANDMARK_RADIUS(3)`），`routing_timeout = 15` tick 合并拓扑抖动，`forget_routes` 反向传播；无全局最短路保证 | 只适用于“道路网络动态拓扑 + 分布式 Actor”；我们的 1024² 静态网格不需要 landmark 路由；若未来做“道路图上的商队/军队长途”，可借鉴“有限跳数路由 + 超时合并”替代全图 Dijkstra | `reports/19-citybound/ESSENCE.md:44-49` |
| **09-goblin-camp / 13-widelands 的流场** | `Map::CalculateFlow` 用优先队列 BFS 沿河给水格定向 + 高度图最低邻居方向；水/污物/物品漂移共享 `flow`；风场统一火/烟/蒸汽/箭矢 | 环境流场与寻路流场是两类东西：前者是“方向/风向”，后者是“到目标的代价梯度”；不要共用一张表，但可共用“按修订失效 + 每 tick 预算”的缓存框架 | `reports/09-goblin-camp/ESSENCE.md:108-113` |

### 4.4 推荐（结论 SF-07/08/09）

1. **热路径全部自研**（即 09 §5–§7 的写法），不依赖 `pathfinding`。理由：09 需要 `PathResult::Unknown` 三态、按“扩展节点数”的固定预算、`(score, cost, cell)` 显式全序与 `epoch/stamp` 零清空、以及 `PassGrid` 抽象以支持 `KnownGrid`（个人道路知识，09 §9）；这些 `pathfinding::astar` 都不提供（返回 `Option`，`N: Eq+Hash+Clone` 且按 `N` 分配 `FxIndexMap`，无预算/三态，平局规则不同）。
2. **`pathfinding = "4.17"` 仅作 dev-dependency**：小图对拍（`astar` 与自研 A* 在同一 `PassGrid` 上比较代价；`dijkstra_all` 对拍流场 `dist`；`connected_components` 对拍分区连通分量），以及低频指派阶段的 `kuhn_munkres`。注意对拍时只比代价与可达性，不比路径序列（平局不同）；并且要固定测试图无等代价分支，或自研侧也按 `pathfinding` 的 “同 f 优先更深” 规则验证。
3. **流场（09 §6）**：实现反向多源 Dijkstra + 二叉堆（或 4 叉堆，参考 rim-rs 的 sift 规则可减深度）；`next: Vec<u8>` 存方向码、`255` 为“无”；前沿扩展按**固定节点数/ tick** 分帧（例如 4096 节点），不按墙钟；完成前用 `old` 流场或短程 A*；实现完成副本原子发布（`Arc<FlowField>` 或 `OnceCell` 替换）以避免 Mindustry 的读写竞争（`reports/12-mindustry/ESSENCE.md:86`）。
4. **分层（09 §7）**：维持 32×32 分区 + 每分区 4 邻接（不跨分区穿角）+ portal（每对分区保留 ≤4 条最小代价）+ 小图 Dijkstra + 分段局部 A*；增加“**直线 raycast 快路径**”（同层、同 profile、8 邻接无阻挡直接走，参考 Mindustry `ControlPathfinder`）与“**同目标多源 A***”（参考 Widelands `find_nearest`）作为可选优化；粒度 12/16/32 需用 B-03b 基准选型，不凭直觉。
5. **多线程寻路**：原型阶段**单线程**（与 12 §1 阶段 3/4 的 rayon 分区并行分开：寻路属于规划阶段，可按分区并行只写各自 `Intent`）；若以后要独立寻路线程，只允许“请求队列 + 只读 `PassGrid` 快照 + 完成副本发布”，不允许在模拟线程外改世界（与 13 §2 一致）。

---

## 5. 空间索引：grid / 空间哈希 / 四叉树 / BVH / interval tree

### 5.1 候选事实

| crate / 方案 | 最新版（日期） | 许可证 | 近期下载 | 维护（最近提交） | 结构/用途 | 适配我们的世界 | 结论 |
|---|---|---|---|---|---|---|---|
| **自研 8×8 CSR 桶 + delta/gone**（09 §2） | — | 自有 | — | — | 行偏移 `starts` + 成员 `ids`，按 `(layer, by, bx)` 行；重建用计数排序 O(n)；两次重建间用 `BTreeMap<u32, SmallVec<[EntityId;8]>>` 覆盖层 + `BTreeSet` 墓碑 | **完全适配**：所有个体大小相近、以格为单位；层仅 6 个枚举；查询“矩形/最近邻”固定 3×3 桶；顺序稳定（桶内按 ID） | **首选** |
| **rstar** | 0.14.0（2026-11-01） | MIT OR Apache-2.0 | 21,667,218 | 2026-11-30，MSRV 1.90 | R*-tree；`RTreeObject`/`PointDistance`；`bulk_load`（可开 `rayon` 并行构建）、`insert/remove`、`nearest_neighbor_iter`、`locate_within_distance`、`locate_in_rectangle`；支持任意维度/矩形/线段（`geo` 用其做空间索引） | 适合**非均匀尺寸对象**（建筑占地、船、巨兽、疆域矩形、兴趣区、事件点）与“最近 k 个/范围查询”；对同尺寸一格一点的海量个体不划算（每个对象带 AABB 与平衡树开销） | **可选二级索引**（先不引入；当出现 >5,000 个非均匀对象或范围查询 P95 超标时再引入） |
| **kiddo** | 6.4.0（2026-12-14） | MIT OR Apache-2.0 | 1,265,521 | 2026-12-14，MSRV 1.89 | k-d tree；`KdTree` 支持 `f64/f32/f16`、`fixed` 定点、`u8/u16/u32` 坐标；可选 SIMD；最近邻/半径/范围内查询；适合低维静态点集 | 适合“离线分析/工具”（例如 200 万格地图上的聚落选址、30 个气候站最近邻），不适合每 tick 动态位置 | 不引入（可选工具） |
| **spatial** | 1.0.1（2024-05-03） | MIT/Apache-2.0 | 9,787 | 2024-05-03 | 2D/3D 空间哈希/四叉树等 | 近 90 天下载 37，维护弱，无理由替换自研 | **不采用** |
| **bvh** | 0.13.0（2026-10-12） | MIT | 45,011（90 天） | 2026-10-12，MSRV 1.90 | 3D AABB 层次包围盒，射线求交、最近命中；`bvh::bvh::Bvh` 支持 `rayon` 构建 | 为 3D 光线追踪/碰撞设计；2D 瓦片世界用不到 | **不采用** |
| **grid** | 1.0.1（2026-04-20） | MIT | 6,992,363（90 天） | 2026-10-22，MSRV 1.59 | 2D 容器 `Grid<T>`：`get/get_mut`、`index`、行/列迭代、`from_vec`；`no_std` 可；无空间查询、无邻域搜索 | 可替代手写 `Vec` 索引做工具/编辑器层；内核热路径用 `Vec<u8>` 平面数组更快 | 不强制；工具层可选 |
| **quadtree** | 0.5.0（2025-10-16） | MIT | 631（90 天） | 2025-10-16 | 简单四叉树 | 低使用、功能少；均匀网格世界不需要 | **不采用** |
| **rust-lapper** | 2.0.1（2026-11-10） | 见 crates.io | 589,984（90 天） | 2026-11-10，MSRV 1.59 | 区间重叠查询（interval overlap）；`Lapper`/`LapperIterator` | 可用于“时间轴区间”查询（编年史事实的存活区间、工单占用区间、议案有效期）；也可用自研 `BTreeMap` 区间树 | 可选（M10+ 若需要区间检索再引入） |
| interval tree（theban_interval_tree 0.7.1 / unbounded-interval-tree 1.1.2 / nodit 0.10.2） | — | — | 小到中 | 部分停更 | 通用区间树 | 二选一即可；不进入内核基线 | 不纳入首批 |

### 5.2 自研轻量网格索引 vs 库的取舍分析

- **为什么自研 CSR 比通用空间哈希更合适**：① 我们的主键就是整数格坐标 `(x, y)`，`bucket = layer*(bh*bw) + (y/8)*bw + x/8` 是纯算术，无哈希函数、无桶内链表指针；② 计数排序重建是 O(n)，10k 实体 ≤0.3 ms（09 §10 的预算，需由 B-02 基准验证），而 `HashMap<Bucket, Vec<Id>>` 每 tick 重建会产生大量小分配与哈希开销；③ CSR 的桶内成员按 ID 升序（调用方传入已按 ID 排序的 `ids`），查询顺序天然确定，符合 02 §5 第 3–4 条；④ 覆盖层（`delta`/`gone`）只在“两次重建之间”使用，迁出/迁入/删除的 O(1) 写入由移动提交阶段统一维护（09 §2.3），避免 CSR 单点删除的 O(n)。
- **何时该换库**：① 查询类型从“点/矩形/最近邻”扩展到“任意多边形/线段相交/范围聚合”；② 实体尺寸差异大（建筑 5×5、巨兽 9×9、船 3×1、区域 64×64），此时一格一点的一级桶仍用于“格上有什么”，再叠加一个 `RTree<SiteRect>` 做“区域与实体相交”的二级索引；③ 对象数量 >100k 且动态增删频繁（rstar 的 `insert/remove` 是 O(log n) 且缓存友好；但每 tick 大量移动仍应重建而非逐点更新）。
- **rstar 0.14 的注意点**：`bulk_load` 需要一次性给出全量迭代器，`rayon` feature 可并行构建（`rstar/Cargo.toml` 的 `rayon = ["dep:rayon"]`）；`locate_within_distance` 返回的迭代器顺序不保证与 ID 序一致——若结果要进入裁决，必须排序或转成 `BTreeSet`。`rstar` 的 MSRV 1.90 高于 `hecs` 的 1.81，与工具链 1.100.1 无冲突。
- **与项目经验的对应**：06-rim-rs 的“区域 BFS + `max_regions` 上限”是一个“分区级索引”；12-mindustry 的 `EntityGroup` 用 `Seq + QuadTree + IntMap`（`reports/12-mindustry/SUMMARY.md:59`），说明“动态实体用序列 + 四叉树做范围查询”在工业级 RTS 可用，但它是 2D 动态实体 + 大量单位；我们 1024² 世界的最优结构仍是“桶 + 分块”。

**推荐（结论 SF-14）**：一级索引 = 自研 8×8 CSR（按层）；暂不引入 rstar/kiddo/spatial/bvh；`grid` 仅可作工具层；`rust-lapper` 等区间结构按 M10+ 需求再评估。原型 `sim-core` 必须先跑 B-02（空间哈希/桶查询）拿实测数据再决定是否加二级索引。

---

## 6. 噪声与生成、Voronoi/Delaunay、随机与浮点确定性

### 6.1 噪声 crate

| crate | 最新版（日期） | 许可证 | 近期下载 | 维护（最近提交） | 要点 | 结论 |
|---|---|---|---|---|---|---|
| **noise** | 0.9.0（2024-03-23） | Apache-2.0/MIT | 565,408（90 天） | 2025-02-14 | 纯 Rust；`NoiseFn::get([f64; N])`；提供 `Perlin`、`OpenSimplex`、`Simplex`、`SuperSimplex`、`Value`、`Worley`、`Fbm`、`Billow`、`RidgedMulti`、`HybridMulti`、`BasicMulti`、`Checkerboard`、`Cylinders`、`ScaleBias`、`Displace`、`Cache` 等；`Seedable` 接口；依赖 `rand 0.9` + `rand_xorshift 0.4`；`images` feature 可选（依赖 `image 0.25`） | **首选（仅 `wb_world` 生成期）**；钉 `=0.9.0`；注意其 `rand` 依赖会带入 `rand 0.9` 与 `rand_xorshift`（只在 `wb_world`，不进 `wb_core`/`wb_sim`） |
| **fastnoise2**（+ fastnoise2-sys） | 0.4.0（2026-01-21） | MIT | 883（90 天） | 2026-01-21 | 包装 C++ FastNoise2（C++17；需要 CMake 与 C++ 编译器，或预编译 `FastNoise2` 静态库 + `FASTNOISE2_LIB_DIR`）；`SafeNode::from_encoded_node_tree` + `gen_uniform_grid_2d(&mut buf, x_off, y_off, x_size, y_size, x_step, y_step, seed) -> min_max`；节点树可编码为字符串；线程安全；FastSIMD 编译多档 SIMD（Scalar/SSE2/SSE4.1/AVX2/AVX512/NEON/WASM SIMD）运行时选最快；上游 README 明示“On Windows using ClangCL is recommended as MSVC has SIMD compiler bugs, which cause incorrect generation” | **不纳入首批**；仅当 1024²/2048² 多倍频噪声生成实测 >3 s 冷启动预算且愿意引入 C++ 工具链与跨 ISA 一致性验证（B-07b）时再评估；Windows 上必须 ClangCL |
| **simdnoise** | 3.1.6（2020-05-30） | Apache-2.0/MIT | 4,666 | 仓库 2026-10-28 仍有提交但 crate 自 2020 未发版 | 运行时特性检测的 SIMD 噪声（Perlin/Fractal/Worley/Cellular/Planar） | **不采用**（发布停更 6 年；与 noise 重叠） |
| **libnoise** | 1.2.0（2025-04-29） | MIT | 6,043 | 2025-04-29 | libnoise 的 Rust 移植；模块化生成器/修改器/组合器 | 不采用（非必需；与 noise 重叠） |

**要点**：
- noise-rs 的梯度噪声本身只做加减乘与查表（不含 `sin/cos/exp`）[推断：基于 Perlin/Simplex/Worley 的常规实现]，但 `Fbm` 的 octave 叠加是 `f64` 加法，需固定 octave 数与顺序；**生成期用 `f64` 可以做确定性计算**（IEEE 754 基本运算跨平台一致），但不得调用 `powf`/`exp`/`sin`（噪声库的 `ScaleBias`、`Power` 等修改器可能涉及这些——使用前检查/避免，或结果量化到整数地形列后不再回写浮点）。真正的风险是“噪声库版本升级改变输出”：`noise 0.9.0` 自 2024-03 未发新版，钉死版本即可；建议在 `wb_data` 的 `data_hash` 之外再加一个 `gen_version`（含 noise 版本）。
- 世界生成的输出应只依赖 `WorldSeed` + 生成器版本；生成后的地图列（`elev: i16`、`temp: i8`、`moist: u8`、`biome: u8`）是整数，存档只存整数列（12 §6 段 18），不存浮点噪声中间值。

### 6.2 Voronoi / Delaunay / Poisson disk

| crate | 最新版（日期） | 许可证 | 近期下载 | 要点 | 结论 |
|---|---|---|---|---|---|
| **spade** | 2.15.1（2026-03-24） | MIT OR Apache-2.0 | 8,178,127 | 2D Delaunay（可带 hierarchy 加速插入/最近邻）、增量/批量构建、顶点删除、约束 Delaunay（CDT）、Delaunay refinement、Voronoi 对偶提取、自然邻域插值；默认使用精确几何谓词（`precise` kernel）避免舍入错误 | **首选**（当需要 CDT/鲁棒几何时）；Voronoi 单元格 / 板块 / 气候带 / 聚落势力范围生成 |
| **delaunator** | 1.1.0（2026-05-12） | ISC | 251,936 | Mapbox delaunator 的 Rust 移植；极快 2D Delaunay（README 参考：1 万点 3.75 ms、10 万点 63.6 ms、100 万点 0.9 s，旧 i7 实测）；只做三角剖分，无 CDT/Voronoi 提取；MSRV 1.87 | **备选**：仅需要“快速三角剖分 + 自己提对偶”时用（voronoice 即基于它） |
| **voronoice** | 0.2.0（2022-02-28） | MIT | 8,186（90 天） | 基于 delaunator 的 Voronoi 构建，带 `set_lloyd_relaxation_iterations(n)`、边界框、单元迭代；README 参考 1,000 点 150 µs、10,000 点 1.5 ms | 备选；停更于 2022 但代码简单稳定；若需要 Lloyd 松弛的“漂亮”Voronoi 格子可直接用，或按 spade/delaunator 自写 50 行 |
| **fast_poisson** | 1.0.2（2025-03-26） | MIT OR Apache-2.0 | 5,553（90 天） | Bridson 算法 2D/3D Poisson disk；`Poisson2D::new().generate()` 返回 Vec；MSRV 1.67 | 可选：森林/矿石/遗迹/聚落的蓝噪声散点；也可自写（Bridson 约 80 行）但没必要 |

**建议**：Tile 网格世界不需要全局三角剖分。Voronoi 只在生成期用于“把世界分成不规则区域”（板块、文化区、聚落腹地、生态省），生成一次后**栅格化为 `u16 region_id` 列**再进入模拟；不要把 Delaunay 结构带进每 tick 循环。如果只需要“抖动网格”，用“每个 32×32 块内一个抖动种子点 + 最近种子点归属”的整数 Voronoi（`jittered grid`）即可，不必引库；当真需要鲁棒 CDT（例如可编辑的地图区划）时选 spade 2.15.1。

### 6.3 随机数：rand 0.8 / 0.9 / 0.10 与可用的替代

**版本事实**：`rand` 最新 0.10.5（2026-12-09），0.9.5（2026-07-11）、0.8.8（2026-08-25）仍维护；配套 `rand_pcg 0.10.3`、`rand_chacha 0.10.0`、`rand_xoshiro 0.8.2`、`rand_xorshift 0.5.0`（均 2026-11-18 前后更新，MSRV 1.85）。`rand 0.10.0`（2026-02-08）把 `StdRng` 内部的 `rand_chacha` 换成 `chacha20`（输出不变），并重命名了 `choose_multiple`→`sample` 等；`rand 0.9.0`（2025-01-27）把 `thread_rng()` 改为 `rand::rng()`、`gen`→`random`、`gen_range`→`random_range`、`distributions`→`distr`、`uniform` 构造返回 `Result`、`usize/isize` 不再被 `StandardUniform` 直接支持等。

**Rust Rand Book 的可复现性政策（`pages/rand_book_crate_reprod.html`，2026-12-17 抓取）**：
- 库只做“有限承诺”：值改变（value-breaking）但非 API 破坏的更改**允许在 minor 版本发生**；
- `rand::rngs::SmallRng` 与 `rand::rngs::StdRng` 被明确声明为 **non-portable**：可有确定性，但不同平台/库版本可给出不同结果（且 0.10 起 non-portable 项在 patch 版本也可改值）；
- 其余 PRNG/分布“expected to be portable”：跨平台可复现、跨 patch 可复现、minor 可有据可查地改值；PRNG 用参考向量测试（如 `Pcg64Mcg::seed_from_u64(0)` 首个 u64 为 `0x5603f242407deca2`，`pages/rand_pcg_lib.rs`（第 69-70 行））；
- **不要直接采样 `usize`/`isize`**（32/64 位宽度不同）——0.9 起已从多数 API 移除，`random_range` 内部用 `UniformUsize` 尽量用 u32 采样提高可移植性；
- **浮点分布（`rand_distr`）的 `f32`/`f64` 结果不保证可移植**（舍入模式与超越函数依赖平台；他们倾向用 `libm` 而非 std）。

**各生成器**（Rand Book `guide-rngs.html` 表中“AMD Ryzen 9 9950X3D 上 u64 输出”的粗略吞吐，仅作相对量级）：
- `Pcg32`（5 GB/s，16 B 状态）、`Pcg64`（7 GB/s，32 B）、`Pcg64Mcg`（8 GB/s，16 B）：可移植、参考向量验证、支持 jump-ahead；`rand_pcg` 0.10.3。
- `Xoshiro256PlusPlus`（11 GB/s，32 B）、`Xoshiro256Plus`（13 GB/s，32 B，低位线性复杂度低不适合作为最低位随机源）；`SplitMix64`（13 GB/s，8 B）；`rand_xoshiro` 0.8.2 同时导出 `SplitMix64`（可用于初始化）。
- `ChaCha8/12/20Rng`（5.8/4.1/2.6 GB/s，320 B 状态）：可移植、密码学级、`rand_chacha 0.10.0` 提供 `get_seed/get_stream/get_word_pos/set_stream/set_word_pos`（16 个 u32 词一块，计数器 64 位 → 68 位偏移）——适合“每系统独立流 + 可跳转/可存档”的方案。
- `SmallRng`：快但 **non-portable**，禁止出现在任何影响世界哈希或重放的地方（可用于视图层粒子特效等纯表现随机）。
- `fastrand 2.5.0`、`nanorand 0.8.0`、`smallrand 1.1.0`：轻量非 rand 生态；无“跨版本值稳定”承诺，不进入内核。

**对蓝图的建议（结论 SF-12）**：保持 12 §2 的自研无状态 `stream(seed, sys, entity, tick, salt)` + SplitMix64 混合（`wb_core` 零依赖），**不把 `rand` 加入 `wb_sim`**。理由：① 值稳定完全由我们自己负责（可写黄金向量测试，例如 `stream(WorldSeed(3271), sys::PLANNING, 42, Tick(7), 0).next_u64() == <常量>`）；② 无状态流天然与遍历顺序解耦，避免“活跃顺序影响随机数消耗”（12 §11 前作证据）；③ 不引入 `rand` 的版本漂移（0.8→0.9→0.10 三次 API/值变更）。外部工具/基准/测试如需标准 PRNG，选 `rand_pcg 0.10.3`（可移植）或 `rand_chacha 0.10.0`（需要可跳转流时）；所有概率接口用整数千分比（`chance(permille)` 已有 Lemire 乘法降偏差）；**禁止** `Uniform`/`f32` 随机进入裁决。

### 6.4 浮点确定性：证据与替代方案

1. **std 文档的第一手证据**（`https://doc.rust-lang.org/std/primitive.f32.html`，2026-12-17）：`sin`、`cos`、`tan`、`asin`、`acos`、`atan`、`atan2`、`exp`、`exp2`、`exp_m1`、`ln`、`ln_1p`、`log`、`log2`、`log10`、`powf`、`powi`、`sqrt` 之外的 `cbrt`、`hypot`、`sinh`、`cosh`、`tanh`、`asinh`、`acosh`、`atanh`、`to_degrees`、`to_radians`、`fdim` 等逐项带 “**§ Unspecified precision** — The precision of this function is non-deterministic. This means it varies by platform, Rust version, and can even differ within the same execution from one invocation to the next.”；`mul_add` 的 FMA 结果文档称按 IEEE 754 精确舍入，但“是否有原生 FMA 指令取决于目标硬件”；NaN 位模式“not guaranteed to be portable or even fully deterministic”；`f32::algebraic_add` 等 `algebraic_*` 运算文档明示 “Algebraic operations are non-deterministic”。
2. **稳定 Rust 没有 `-ffast-math` 开关**（不是 C/C++ 的 `-ffast-math` 场景）；但 `-C target-cpu=native` 会让 LLVM 为本机启用 AVX2/FMA 等特性、改变内联与向量化路径，`-C target-feature` 同理（`rustc` codegen options：`target-cpu native` 使用宿主处理器）。**发布构建固定 `target-cpu=generic`（默认）与 target-feature，不用 `native`**；若使用 `mul_add` 则要求在 x86_64/ARM64/WASM 上都走同一库实现（`libm` 的 `fma`）或干脆不用 FMA 指令。
3. **`libm 0.2.16`**（2026-01-24，Rust 实现、原 `compiler-builtins` 项目的一部分；`docs.rs/libm`）提供纯 Rust 的 `sin/cos/exp/pow/log/atan2/...`，是“跨平台确定性超越函数”的可行来源；rapier 的 `enhanced-determinism` feature 就是“`simba/libm_force` + 标量数学 + `indexmap`”的组合（`rapier2d/Cargo.toml`：`enhanced-determinism = ["simba/libm_force", "parry2d/enhanced-determinism"]`，parry 侧为 `["simba/libm_force", "indexmap", "glamx/libm", "glamx/scalar-math"]`）——这是业界成熟做法，但它同时**禁用了 SIMD** 且用 `f32`/`f64` 仍依赖库版本；所以我们不把物理引擎搬进内核，只借其“固定 libm + 标量 + 确定性容器”的思路。
4. **落地规则（回应 baseline review C-02，并扩到生成期）**：
   - 裁决层（阶段 5–8）与任何进入 `world_hash` 的状态：只用整数/定点（建议 Q16.16 或 Q8.8，按 04/05 文档的量纲选）；加减乘与移位天然确定；除法用“乘倒数表”或 `i32::div_euclid`（Rust 整数除法跨平台确定）；
   - 连续量（连续气候场、植被、热度扩散）：若必须用 `f32`/`f64`，**只允许 `+ - * / sqrt`（IEEE 754 保证正确舍入）**，禁止 `sin/cos/exp/ln/powf/atan2`；必须的三角函数用 1024 项 `i16` 查表 + 线性插值（表由 `libm` 生成一次后作为常量数据进仓库）；必须的 `exp(-x)` 用查表或定点近似多项式；
   - 并行/串行必须给出相同结果：禁止浮点并行归约；双缓冲并行只做逐格独立函数（与顺序无关）；
   - `world_hash` 只对整数列、定点列（转换后的 `i32`/`i64`）与事实列做哈希，不对 `f32` 位模式直接做哈希（不同编译器版本的 NaN/中间精度风险）；
   - CI 加一条“数学一致性”测试：在同一输入下，用 `libm` 调用与查表结果对比（容差固定）、检查所有 `f32::sin/exp/powf` 在 `wb_sim`/`wb_world`/`wb_path` 源码中零出现（clippy `disallowed_methods` 或 `rg` 门禁）。

---

## 7. 序列化与存档

### 7.1 候选事实

| crate | 最新版（日期） | 许可证 | 近期下载 | 维护（最近提交） | 定位与关键事实 | 结论 |
|---|---|---|---|---|---|---|
| **serde** | 1.0.230（2026-12-08） | MIT OR Apache-2.0 | 537,124,508 | 2026-12-08 | 派生 `Serialize/Deserialize`；`wb_data` 的 RON 与存档结构体描述的标准件 | **必需**（`wb_data`、`wb_save`、`wb_core` 派生结构） |
| **ron** | 0.12.3（2026-10-28） | MIT OR Apache-2.0 | 26,950,621 | 2026-10-28 | Rusty Object Notation：内容数据（species/biomes/…）的人写格式 | **必需**（`wb_data`）；加未读字段审计 |
| **bincode** | 3.0.0（2025-12-16） | MIT | 96,553,500（90 天，存量） | 无人维护（墓碑） | 3.0.0 仅 README + “compile_error” lib.rs；最后可用 2.0.1（2025-03-10）；2.x 改成 `Encode/Decode` trait + 可选 `serde` feature | **禁用**（把任何 `bincode` 替换掉） |
| **postcard** | 1.2.0（2026-11-21，稳定）/ 2.0.0-rc.5（2026-12-13） | MIT OR Apache-2.0 | 57,920,103（90 天） | 2026-12-15 | `no_std` + serde 的紧凑二进制；varint 编码整数/长度/枚举判别；线格式有规范（Wire Spec 1.0/1.1，2.0 实现 1.1）；`Flavors` 可插拔；1.2.0 MSRV 1.88 | **备选通用编码器**（如需在自研容器里用 serde 编码某段，优先 postcard 1.2.0 而非 2.0.0-rc） |
| **rmp-serde** | 1.3.1（2025-12-23） | MIT | 37,115,144（90 天） | 2026-12-23 | MessagePack 的 serde 绑定；`to_vec`（紧凑数组）/`to_vec_named`（自描述 map）；带 `config` 模块可调 | 备选：`wb_data` 若想转二进制包、或与外部工具（Python/C#）交换；存档主格式不建议（自描述开销） |
| **bitcode** | 0.6.9（2025-12-18） | MIT OR Apache-2.0 | 4,098,166（90 天） | 2026-06-28 | 位级紧凑编码 + derives；支持 serde 兼容；对枚举/整数做位打包 | 备选（体积敏感时评估）；非必需 |
| **wincode** | 0.6.3（2026-10-13） | Apache-2.0 | 4,667,134（90 天） | 2026-10-13 | “Fast bincode de/serialization with placement initialization”；bincode 墓碑文档推荐的替代；MSRV 1.89 | 备选（仅当已有 bincode 2.x 迁移需求）；新项目无必要 |
| **rkyv** | 0.8.18（2026-08-05） | MIT | 43,292,190（90 天） | 2026-09-25 | 零拷贝反序列化（archived 类型，需对齐与校验）；适合“读档即映射大数组” | 暂不采用；若 M13 实测“读档解码 32 MiB 存档 >500 ms”再把冷段（地形/事实）改 rkyv 段并加校验 |
| **savefile** | 0.20.7（2026-11-28） | MIT/Apache-2.0 | 12,468（90 天） | 2026-11-28 | derive 宏 + 内建 schema 版本化（`savefile_versions`）、小端磁盘格式、快速原样拷贝 | 不采用：把字段布局与版本控制交给宏，难与 12 §6 的 19 段/冷热分页/上限校验对齐；可借鉴其版本校验思路 |
| **speedy** | 0.8.7（2024-01-14） | MIT/Apache-2.0 | 292,266（90 天） | 2024-10-16 | 快速派生序列化 | 不采用（更新慢；定位与 savefile 类似） |
| **zstd** | 0.14.5 / 0.13.6（2026-11-24） | BSD-3-Clause | 161,947,842（90 天） | 2026-12-14 | 绑定官方 libzstd（C 编译）；压缩比高、速度可调（level 1–3 适合存档） | **首选归档压缩**（存档冷段/完整快照压缩；`zstd::stream::encode_all`/`bulk` 上限控制） |
| **lz4_flex** | 0.14.2（2026-11-15） | MIT | 61,134,631（90 天） | 2026-11-26 | 纯 Rust LZ4 block/frame；`compress_prepend_size`；解压极快 | **首选低延迟压缩**（自动存档/热段/网络差量）；`lz4` 1.28.1 是 C 绑定，不选 |
| **blake3** | 1.8.9（2026-12-01） | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | 80,237,178（90 天） | 2026-12-01 | 加密级哈希、并行树哈希、`Hasher::update` 流式 | **首选**（12 §6 段 19 全文哈希 + `world_hash` + 批次 `data_hash`） |
| **crc32fast** | 1.5.6（2026-11-24） | MIT OR Apache-2.0 | 318,687,901（90 天） | 2026-11-24 | CRC32 快速实现（SIMD） | 备选（若只要快速非加密校验；blake3 已覆盖） |
| **ciborium** | 0.2.2（2024-01-24） | Apache-2.0 | 103,617,289（90 天） | 2024-01 | CBOR serde | 不采用（本蓝图无 CBOR 需求） |
| **flexbuffers / rmp / postcard 自描述** | — | — | — | — | 无 schema 的自描述二进制 | 不采用（存档要强 schema + 版本迁移） |

### 7.2 版本化、迁移、增量快照的工程建议（对接 12 §6–§9）

1. **容器与编码分离**：12 §6 的“19 段 + 头部”本身就是容器规范，完全不需要 bincode/postcard；每段的内部编码可以是：① 手写 `put_u16_le/put_u32_le/put_i16_le` + 长度前缀（推荐用于热段：`Roster` 列、`custody`、`IdHighWater`，可控字节布局与解码上界）；② serde + postcard 1.2.0（推荐用于 `wb_data` 定义的结构化冷段：`Fact`、`LifeArchive`、`BeliefStore`，代码量小、版本迁移可用 `#[serde(default)]` + 显式 `Assumption` 处理）；③ RLE（地形，12 §6 已写）。**禁止**在同一种段里混用两种编码而不在段头标明 `codec: u8`。
2. **版本化**：段 1 `major: u16, minor: u16, flags: u32`（12 §6 已有）+ 每段可选 `codec`；`major` 变化走 `migrate_vN_to_vN+1` 链（12 §8 已有），`minor` 追加字段。serde 侧**不要**用 `#[serde(default)]` 冒充迁移（06-rim-rs 的坑：`serde(default)` 不是迁移，`reports/06-rim-rs/SUMMARY.md:28`；且 gaia-maker 的 RON 冗余项被 serde 静默忽略，`reports/02-gaia-maker/SUMMARY.md:32`）——建议 `wb_data` 使用 `#[serde(deny_unknown_fields)]` + 启动校验 + 未读字段审计脚本（遍历 RON 与结构体字段）。
3. **增量快照**：12 §4 的三缓冲 + 差量已经定义“按 ID 的 `Change` 有序日志”。需要补一条：**差量/快照的 `data_hash` 与 `world_hash` 计算范围必须列成表**（哪些列入哈希、哪些派生物不入）。20-powder-toy 的教训可作参照：`Snapshot` 含 `RngState`、`FrameCount`，但 `Hash()` 不覆盖 `signs/Authors`（`reports/20-powder-toy/ESSENCE.md:78`）——哈希覆盖不全就会“回放对拍通过但世界不同”。
4. **确定性哈希**：`world_hash` 用 blake3 1.8.9，只喂“稳定 ID + 事实列 + 量化整数列”，不喂槽位/容器顺序/派生缓存（12 §10 已有）。blake3 的 SIMD 实现跨平台输出一致（密码学哈希的输出不依赖实现路径）[已知事实：BLAKE3 规范定义输出，任意实现一致——可直接依赖，无需 `libm` 式担心]。若只要“快速非对抗校验”，可选 `xxhash-rust 0.8.21`（BSL-1.0）或 `twox-hash 2.1.5`，但**不要**把 `foldhash`/`ahash` 用于持久哈希（其文档明示输出不保证跨版本/跨平台一致：`pages/docs_foldhash.html`、`pages/docs_ahash.html`）。
5. **压缩选择**：热段不压缩（RLE 已足够）；冷段（`Fact` 页、`LifeArchive`、`BeliefStore`、地形块）用 zstd level 1–3（存档归档）或 lz4_flex（自动存档快速）。注意 zstd 0.14.5 与 0.13.6 同日期发布（0.14 线新增接口）；若用 `zstd` 默认 feature 会编译 C 库 `zstd-sys`，Windows 需要 C 编译器（MSVC/Clang）——工具链上没问题（VS Build Tools 已有），但交叉编译到 wasm 时改用 `lz4_flex`（纯 Rust）或关闭压缩。
6. **读档安全**：所有段解码必须带 `declared_len` 上限（12 §7 已有 `DecodeLimit`）；serde 侧可加 `#[serde(deny_unknown_fields)]` 与自定义 `Visitor` 限制 `Vec` 长度；`postcard` 的 `from_bytes` 不校验“剩余字节”，需自己检查 `consumed == len`；`rmp-serde` 同理。`rkyv` 若启用必须先做字节校验（`rkyv::access` 的验证）再访问。

**推荐（结论 SF-11）**：`wb_save` 依赖 `serde 1.0.230`（derive）+ `blake3 1.8.9` + `zstd 0.14.5`（可选 feature）+ `lz4_flex 0.14.2`（可选 feature）+ `thiserror 2.0.21`；`postcard 1.2.0` 仅在需要“结构化段”时作为可选 feature（不进默认依赖），`bincode` 完全移除；`rmp-serde`/`bitcode`/`wincode`/`rkyv` 列入备选评估表不默认引入。

---

## 8. 数据结构与 2D 物理

### 8.1 通用容器（核对版本/许可证/维护）

| crate | 最新版（日期） | 许可证 | MSRV | 维护（最近提交） | 用途与注意点 | 结论 |
|---|---|---|---|---|---|---|
| **slotmap** | 1.1.1（2025-12-06） | Zlib | 1.58 | 2026-09-04 | `SlotMap`/`HopSlotMap`/`DenseSlotMap`/`SecondaryMap`/`SparseSecondaryMap`；`KeyData { idx: u32, version: NonZeroU32 }`（version 恒为奇数，每次删除 +2 或类似；`as_ffi` 64 位）；`serde` feature 下键在序列化后仍有效；插入/删除/访问 O(1) | **备选**：若不自研 `Table<T>`，直接依赖 slotmap 1.1.1（与蓝图 `Slot { generation: u32, value: T }` + `free` 链同构）；但 slotmap 的 key **不是永久 ID**（删除后复用槽位），我们的稳定 ID 必须另存并保证“槽位键变化不影响裁决” |
| **generational-arena** | 0.2.9（2023-05-22） | MPL-2.0 | 未声明 | 2023-05-22 | `Arena<T>` 句柄 `(index, generation)` | 不采用（停更 + MPL-2.0；slotmap 更活跃且 Zlib） |
| **smallvec** | 1.16.6（2026-11-18；2.0.0-rc.2 是预发布） | MIT OR Apache-2.0 | 1.100（2.0 rc） | 2026-12-16 | 内联小数组；`SmallVec<[T; N]>`；`union`/`const_generics` feature | **首选**（手持物 `SmallVec<ItemId;4>`、分区意图 `SmallVec<Intent;8>`；钉 1.16.x，不用 2.0 rc） |
| **arrayvec** | 0.7.9（2026-11-28） | MIT OR Apache-2.0 | 1.51 | 2026-11-28 | 固定容量栈数组 `ArrayVec<T, N>`/`ArrayString`；溢出可返回错误 | 首选（固定上限的临时缓冲，如 8 邻域、短路径段） |
| **bitvec** | 1.1.1（2026-06-18） | MIT | 1.56 | 仓库 2023-04-12 | 位切片库（`BitVec`/`BitSlice`/`BitArray`）；功能强、类型系统复杂 | 不首选；蓝图已有 `dirty: [u64; 16]`、`known_parts: Vec<u64>` 手写位操作，更轻且零依赖 |
| **fixedbitset** | 0.5.9（2026-11-08） | MIT OR Apache-2.0 | 1.56 | 2026-11-08 | 可增长固定位集合；集合运算；bevy_ecs 0.20 自身依赖它 | 可选（若需集合运算/迭代器；否则 `Vec<u64>` 足够） |
| **indexmap** | 2.15.0（2026-12-12） | Apache-2.0 OR MIT | 1.85 | 2026-12-12 | 保持插入序的哈希表 `IndexMap<K,V,S>`/`IndexSet` | 推荐用于“需要稳定迭代顺序 + O(1) 查找”的登记表（如内容注册表、缓存键表）；比 `BTreeMap` 快、顺序为插入序（注意不是 ID 序，裁决仍要按 ID 排序） |
| **hashbrown** | 0.17.2（2026-11-22） | MIT OR Apache-2.0 | 1.85 | 2026-12-07 | SwissTable 实现；`DefaultHashBuilder` 默认是 foldhash；可自定 `S: BuildHasher` | 仅作为依赖出现；内核不直接依赖，统一用 `std::collections` + 显式 hasher 或 `indexmap` |
| **rustc-hash** | 2.1.5（2026-12-15） | Apache-2.0 OR MIT | 1.77 | 2026-12-15 | `FxHasher`/`FxHashMap`/`FxHashSet`（固定种子、快、非 DoS 抗性） | **首选有固定种子的快哈希**（查找表/缓存键，绝不用于持久哈希或迭代顺序） |
| **foldhash** | 0.2.0（2025-08-23） | Zlib | 1.60 | 2025 | 快哈希；`FixedState`（固定种子）/ `RandomState`；文档明示不保证跨版本/跨平台输出一致 | 只在 `hashbrown`/`hecs` 内部出现；不直接用于持久格式 |
| **ahash** | 0.8.17（2026-12-10） | MIT OR Apache-2.0 | 1.65 | 2026-12-10 | 带密钥的 AES 加速哈希；文档明示“different computers or … different versions of ahash may observe different hash values for the same input” | **禁止**用于任何影响结果顺序/持久哈希的地方（可作进程内防碰撞表，但无必要） |
| **fxhash** | 0.2.1（2017-07-29） | Apache-2.0/MIT | — | — | 旧 crate | 不采用（用 `rustc-hash` 替代） |
| **bumpalo** | 3.20.4（2026-11-13） | MIT OR Apache-2.0 | 1.71.1 | 2026-12-15 | 快 bump 分配器（`Bump`/`Box`/`Vec`）；适合每 tick/每阶段临时对象 | 备选（若 `Scratch` 复用 struct 太繁琐可把“每步可丢弃字符串/事件草稿”放 `Bump`，每 tick `reset()`；但 13 §6.3 的“零堆分配”目标优先用复用缓冲） |
| **typed-arena** | 2.0.2（2023-01-09） | MIT | — | 2023-01-09 | 同类型 arena | 不采用（停更 3 年） |
| **bitflags** | 2.13.2（2026-09-10） | MIT OR Apache-2.0 | 1.56 | 2026-09-10 | 位标志 newtype 宏 | 可选：`Chunk.flags` 若拆多个 bitflag 可用；热路径仍可用 `u8` 常量 |
| **bytemuck** | 1.25.2（2026-07-19） | Zlib OR Apache-2.0 OR MIT | — | 2026-07 | `Pod`/`Zeroable`/`cast_slice` 零拷贝转换 | 可选：仅对 `#[repr(C)]` 的整数列（如 `[i16; 1024]`）做零拷贝读写/哈希；浮点列不 `Pod` 入哈希 |

### 8.2 哈希容器在模拟中的取舍（回应 C-02 与 02 §5 第 3 条）

- **规则一**：任何**迭代顺序**会影响结果的容器，禁用 `HashMap`/`HashSet`（不管 hasher 是否固定）——用 `BTreeMap`/`BTreeSet`（按 key 全序）或“排序后的 `Vec`”或 `IndexMap`（插入序确定但不等于 ID 序，仍需显式排序）。02 §5 第 3 条与 12 §2 硬规则 2 已写，建议在 `wb_sim/lib.rs` 加 `#![deny(clippy::disallowed_methods)]` 并在 `clippy.toml` 禁用 `std::collections::HashMap::iter`/`keys`/`values`/`into_iter`（`reports/02-gaia-maker` 的教训是“HashMap 迭代顺序进入裁决”）。
- **规则二**：`HashMap` 只用于“按 key 查找、不迭代”的加速表（例如 `id_to_slot`、缓存 `RouteCache`）；此时用 `rustc-hash` 的 `FxHashMap`（固定种子、快）或 `indexmap` 均可；**不能用 `ahash`/默认 `RandomState`** 做“与外部结果相关”的事（虽然只查 key 不影响结果，但调试/复现更难，且 ahash 的随机种子来自 `getrandom`，在无 OS 熵源环境行为不同）。
- **规则三**：`world_hash` 与存档只用已排序的稳定 ID 序列（`alive_ids()` 按 ID 升序），不依赖任何哈希容器顺序。

### 8.3 2D 物理引擎（parry2d / rapier2d）是否引入？

**事实**：`rapier2d 0.36.1`（2026-10-10，Apache-2.0，MSRV 1.86）是 Dimforge 的 2D 刚体物理引擎（`rapier2d` 默认 feature `["dim2","f32","std","block-solver"]`）；`parry2d 0.31.1`（2026-09-18，Apache-2.0）是其碰撞检测库。关键 feature（实读 `crates/rapier2d/Cargo.toml`、`crates/parry2d/Cargo.toml`）：
- `enhanced-determinism = ["simba/libm_force", "parry2d/enhanced-determinism"]`；parry 侧为 `["simba/libm_force", "indexmap", "glamx/libm", "glamx/scalar-math"]`；
- `parallel = ["dep:rayon", "std", "parry2d/parallel"]`；
- `simd8`（f32，仅 8 通道 SIMD，需 AVX2）；`serde-serialize`、`profiling`、`debug-render`、`fem`、`simd8`、`unsync-callbacks` 等；
- CHANGELOG v0.36 条目：“`enhanced-determinism` can now be combined with `parallel`, with results bitwise identical for any thread-pool size, and costs no measurable performance anymore (cross-platform determinism now rests on glam's shared scalar core plus `libm`-pinned transcendentals). It remains incompatible with `simd8`, and cross-platform reproducibility still requires matching numeric features (`block-solver`, f32 vs f64).”
- 依赖闭包：`glamx`、`simba`、`wide`、`parry2d`、`num-traits`、`approx`、`arrayvec`、`bitflags`、`log`、`thiserror`、`profiling`、`static_assertions`、`web-time`（可选）、`serde`（可选）；parry2d 另有 `slab`、`ena`、`downcast-rs`、`hashbrown`、`smallvec`、`ordered-float`、`foldhash`、`spade`（默认启用 `spade` feature）等。

**利弊分析（是否进 `wb_sim`）**：
- 利：天然支持凸多边形/圆/胶囊/段/旋转刚体、接触流形、关节、CCD、睡眠、软体；`enhanced-determinism` + `parallel` 已被上游承诺线程数无关的按位一致；`serde-serialize` 可存快照；若做“炮弹/落石/船只碰撞/桥梁受力/投石机”，能省大量几何代码。
- 弊：① 与我们的“网格离散 + 整数定点裁决”模型冲突：rapier 位置/速度为 `f32`，即使开启 `enhanced-determinism` 也仍依赖 `libm` 版本、`f32` 语义与 feature 组合（block-solver、f32 vs f64），与 02 §5 第 2 条“裁决用整数/定点”不一致；② 存档：rapier 世界状态是内部句柄/图结构，要写入 12 §6 的段表必须额外做快照序列化并在读档后重建句柄映射（`serde-serialize` 可帮助但仍是第二套生命周期）；③ 与 12 §1 八阶段的所有权冲突：物理步进会修改大量刚体状态，难以保持“阶段 5 裁决、阶段 6 单一写入点”；④ 依赖 30+ crate 与 C/构建工具(无 C 但 SIMD/wide/glam 生态)；⑤ 我们世界 1 格=4 米、个体以格为位置，绝大多数碰撞是“是否可站/是否接触”，用 09 §4 `can_contact` 一行代码而非物理引擎。
- **结论（SF-19）**：**不引入** `rapier2d`/`parry2d` 进 `wb_sim`；投石/箭矢/落石用解析弹道（整数/定点抛物线，参考 09-goblin-camp `FlightPath` 思路，`reports/09-goblin-camp/SUMMARY.md:35`）或网格规则解决。若 M12 后要做“可交互物理沙盒物件”，把 rapier2d **放在独立可选 crate（如 `wb_phys`）+ 只服务于表现/局部子系统**，并强制 `enhanced-determinism`（不开 `simd8`、不开 `parallel`，或只开 `parallel` 且固定线程池）与 `f64` 或统一 `f32`，且其状态**不进入 `world_hash`**（或明确标注为“表现层物理”）；引入前先做 1 周原型测 200 刚体 1000 tick 的耗时与存档往返。

---

## 9. 基准与测试

### 9.1 候选事实

| crate | 最新版（日期） | 许可证 | MSRV | 维护（最近提交） | 用途与要点 | 结论 |
|---|---|---|---|---|---|---|
| **criterion** | 0.8.2（2026-02-04） | Apache-2.0 OR MIT | 1.86 | 2026-11-24 | 统计基准：`criterion_group!`/`criterion_main!`、`BenchmarkGroup`、`b.iter`/`iter_batched`、HTML 报告、基线比较；编译较重 | **首选**（09/13 已计划；正式基准 + 回归） |
| **divan** | 0.1.21（2025-04-10） | MIT OR Apache-2.0 | 1.80 | 2026-07-19 | 轻量基准：`#[divan::bench]`、`#[divan::bench(args = [...])]`、`Bencher::with_inputs`、`divan::black_box`；编译快、开销低 | **首选（迭代期微基准）**；与 criterion 并用，不替代正式基线 |
| **iai-callgrind** | 0.16.2（2026-12-04） | Apache-2.0 OR MIT | 1.74.1 | 2026-12 | 指令数/缓存命中/分支预测的确定性测量（需 Valgrind；主要 Linux） | 可选（Linux CI 指令计数回归） |
| **proptest** | 1.12.0（2026-10-10） | MIT OR Apache-2.0 | 1.88 | 2026-10-10 | 属性测试：`proptest!`、`prop_assert!`、策略组合、失败用例收缩（shrink） | **首选**（空间桶/Table/支配的随机不变量） |
| **quickcheck** | 1.1.0（2026-02-10） | Unlicense OR MIT | 1.85 | 2026-02 | 更早的属性测试库，功能弱于 proptest | 不采用（proptest 已定） |
| **insta** | 1.49.0（2026-10-03） | Apache-2.0 | 1.66.0 | 2026-12-16 | 快照测试：`assert_debug_snapshot!`/`assert_json_snapshot!`、`.snap` 文件、`cargo insta review` | **首选**（RON 校验报告、重放哈希/分歧定位、基准 JSON schema） |
| **loom** | 0.7.3（2026-11-08） | MIT | 1.73 | 2026-11-30 | 并发模型检查：置换原子操作/内存序的所有可能执行 | 仅用于自研小型并发原语（≤百行）；不用于整模拟；`arc-swap` 已成熟可直接用 |
| **dhat** | 0.3.3（2024-02-04） | MIT OR Apache-2.0 | 未声明 | 2025-02-20 | 堆分配剖析（全局 allocator 钩子 + DHAT viewer） | 可选（13 §9 已列） |
| **memory-stats** | 1.2.0（2024-06-26） | MIT OR Apache-2.0 | 未声明 | 2024 | 取 RSS（Windows Working Set） | 首选（13 §8.4 已列） |
| **tracing** / **tracing-chrome** | 0.1.45（2026-12-14） / 0.7.2（2024-03-15） | MIT | 1.71.0 / — | 2026-12-14 / 2024 | 结构化 span + Chrome/Perfetto 导出 | 首选（13 §9 已列）；`tracing-chrome` 较旧但稳定 |
| **cargo-nextest** | 0.9.154（2026-12-14） | Apache-2.0 OR MIT | 1.91 | 2026-12-14 | 更快、并行的测试运行器 | 工具（CI/本地，非依赖） |
| **sccache** | 0.21.0（2026-12-04） | Apache-2.0 | 1.91 | 2026-12-04 | 编译缓存 | 工具（可选） |
| **bacon** | 3.27.0（2026-12-12） | AGPL-3.0 | 1.85 | 2026-12-12 | 后台 `cargo check`/clippy | 工具（AGPL 只约束工具本身，不传染项目；若不喜可不用） |

### 9.2 性能预算与基准模板

**13 §8 已经定义了 `wb_headless bench` 的 JSON 报告字段**，本节只补三件事：

1. **双入口**：`wb_headless bench` 跑“端到端 profile（small/default/large/stress）”；`cargo bench -p wb_path -p wb_world -p wb_sim` 跑“微基准”（criterion 0.8.2 的 `benches/` + 迭代期 divan）。两者共享同一个“统计函数”（P50/P95/P99 取排序后第 k 个，不插值；预热 ≥200 步/≥1 s；测量 ≥5 s 且 ≥180 步，13 §8.2 已有）。
2. **divan 模板（迭代期建议，放 `wb_path/benches/divan_*.rs`，`harness = false`）**：

```rust
fn main() { divan::main(); }

const SIZES: &[u32] = &[512, 1024, 2048];

#[divan::bench(args = SIZES)]
fn spatial_rebuild(bencher: divan::Bencher, size: u32) {
    let (ids, pos) = fixtures::entities(size, 10_000); // 固定种子、按 ID 升序
    let mut idx = wb_path::SpatialIndex::default();
    bencher.bench_local(|| {
        idx.rebuild(size, size, &ids, |id| pos[id as usize], wb_core::Tick(1));
    });
}

#[divan::bench(args = [(64u32, 1u32), (64, 8), (256, 8)])]
fn astar_queries(bencher: divan::Bencher, (grid, n): (u32, u32)) {
    let g = fixtures::maze_grid(grid, 3271); // 固定种子
    let queries = fixtures::queries(grid, 3271, 500);
    let mut scratch = wb_path::AStar::new(grid as usize * grid as usize);
    bencher.with_inputs(|| scratch.clone()).bench(|mut s| {
        for q in &queries { let _ = wb_path::astar(&g, q.from, q.to, q.layer, &q.profile, 384, &mut s); }
    });
}
```

3. **criterion 模板（正式基线，`benches/baseline.rs`）**：

```rust
use criterion::{criterion_group, criterion_main, Criterion, BatchSize};
fn bench_group(c: &mut Criterion) {
    let (g, queries) = fixtures::default_world(3271); // 1024², 2000 agents, 20k abstract
    let mut group = c.benchmark_group("path");
    group.sample_size(50);
    group.bench_function("astar_384_budget_per_query", |b| {
        let mut s = wb_path::AStar::new(1024 * 1024);
        b.iter_batched(|| queries.clone(), |qs| {
            for q in &qs { let _ = wb_path::astar(&g, q.from, q.to, q.layer, &q.profile, 384, &mut s); }
        }, BatchSize::LargeInput);
    });
    group.finish();
}
criterion_group!(benches, bench_group);
criterion_main!(benches);
```

4. **回归门槛**（13 §12 已有，补充工具层）：`criterion` 的 `--save-baseline`/`--baseline` 或自定义 JSON 比对；CI 用 `wb_headless bench --json` 输出存 `docs/bench/YYYY-MM-DD-<build>.json`；P95 退化 >10% 或 `alloc_per_step.p95` 0→非 0 失败（13 §12.4 已有）。`divan` 不用于 CI 门槛（缺稳定统计），只做本地 profiling 前的快筛。

### 9.3 测试库的落点（对接 14）

- **proptest 1.12.0**：`spatial_vs_bruteforce`（09 §2.5）用随机实体 + 随机矩形/最近邻对拍；`Table<T>` 随机 insert/remove/get 对拍参考 `BTreeMap` + 检查 generation；`stream(seed,sys,entity,tick,salt)` 的确定性（同输入同输出、不同 `sys`/`entity` 互不相关）；`step` 的幂等/边界。proptest 的失败用例会收缩成最小反例，直接存成回归单测。
- **insta 1.49.0**：快照 `wb_data::validate()` 的错误报告（逐字段）；重放测试的分歧定位行 `diverge tick=1234 phase=Adjudicate entity=Person(8821) a=… b=…`；`bench --json` 的 schema（不含时间数字，只含字段名/结构）；`./saves/` 迁移结果的 `Assumed` 清单。注意 `.snap` 文件进仓库，CI 用 `INSTA_UPDATE=no`（默认）失败即报 diff。
- **loom 0.7.3**：只给自研的 `CommandQueue`（若有）或快照 ring 做模型检查；`arc-swap` 1.9.5 与 `crossbeam-channel` 0.5.17 的并发正确性由上游负责，不重复测。
- **dhat 0.3.3**：跑 500 步看总分配与峰值（13 §9 已列）；配合 13 §6.3 的 `Counting` allocator `assert_no_alloc_in_step`（debug 断言）双保险。

---

## 10. 构建与工具链

### 10.1 Workspace 组织（核对 Cargo 官方文档，2026-12-17）

- Cargo 文档明确：`[patch]`、`[replace]`、`[profile.*]` **只在 workspace 根 manifest 被识别**，成员 crate 里的同节被忽略（`pages/cargo_workspaces.html`）；`[workspace.dependencies]` 供成员用 `foo.workspace = true` 继承；`[workspace.package]` 继承版本/edition/许可证；`resolver` 可设为 `"3"`（Edition 2024 默认，feature 解析更严格）。
- 建议的根 `Cargo.toml` 骨架（与 02 §2 的 9 个 crate 对应）：

```toml
[workspace]
resolver = "3"
members = [
  "crates/wb_core", "crates/wb_data", "crates/wb_path", "crates/wb_world",
  "crates/wb_sim", "crates/wb_save", "crates/wb_headless", "crates/wb_app", "crates/wb_render",
]
default-members = ["crates/wb_headless", "crates/wb_app"]

[workspace.package]
edition = "2024"
rust-version = "1.100"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
# 内核（无 bevy）
rayon = "1.12.0"
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0"            # 仅 bench JSON（注释：不用于存档）
ron = "0.12.3"
thiserror = "2.0.21"
smallvec = { version = "1.16.6", features = ["union", "const_generics"] }
arrayvec = "0.7.9"
indexmap = "2.15.0"
rustc-hash = "2.1.5"
blake3 = "1.8.9"
zstd = "0.14.5"
lz4_flex = "0.14.2"
arc-swap = "1.9.5"
slotmap = "1.1.1"             # 可选：若不自研 Table
libm = "0.2.16"               # 仅当必须用超越函数
# 视图层（仅 wb_app / wb_render 可引用）
bevy = { version = "0.20.1", default-features = false, features = ["bevy_render", "bevy_sprite", "bevy_ui", "bevy_asset", "bevy_winit", "bevy_window", "bevy_log", "bevy_core_pipeline", "multi_threaded"] }
# 开发/测试
pathfinding = "4.17.0"
proptest = "1.12.0"
insta = "1.49.0"
criterion = { version = "0.8.2", default-features = false, features = ["html_reports"] }
divan = "0.1.21"
tracing = "0.1.45"
tracing-chrome = "0.7.2"
memory-stats = "1.2.0"
# bevy 0.20.1 的 feature 名（如 bevy_render/bevy_sprite/bevy_ui/bevy_winit 是否仍存在于总门面）需在原型 `cargo add bevy` 后以 Cargo.toml 为准；[待验证]
```

> 注：`bevy` 总包的 feature 列表在 0.20 已重组（`bevy_camera`、`bevy_material`、`bevy_shape` 等子 crate 出现，`pages/bevy_render_Cargo.toml`）；上表 feature 名来自 0.19/0.20 的常见组合，**引入时以 `cargo add bevy@0.20.1` 生成的 Cargo.toml 为准**。可用 `bevy = { version = "0.20.1", features = ["bevy_sprite", "bevy_ui", ...] }` 或直接依赖子 crate。

### 10.2 Profile 设置（核对 Cargo 文档默认值与语义）

| 设置 | Cargo 默认（dev / release） | 建议值 | 理由 |
|---|---|---|---|
| `opt-level` | 0 / 3 | dev: `1`（或 `[profile.dev.package."*"] opt-level = 3`）；release: `3`；bench: 继承 release | 调试体验与运行速度折中；依赖（serde/rayon/bevy）在 dev 下也优化可显著提高交互体验 |
| `debug` | true / false | dev: `1`（limited）；release: `"line-tables-only"`（或 `false`） | 保留回溯行号；发布包体积可控 |
| `debug-assertions` | true / false | dev true；release **false** | 13 §6.3 的计数分配器仅在 debug 启用；发布关闭 |
| `overflow-checks` | true / false | dev true；release **对 `wb_core`/`wb_sim`/`wb_path` 保持 true（或显式用 `wrapping_*`）**；bench 同 release | 防 debug/release 行为不同（整数溢出 panic vs wrap）；若担心性能，用 `[profile.release.package.wb_core] overflow-checks = true` 逐包开启，并跑基准验证影响 <2%（[待验证]） |
| `lto` | false / false | release: `"thin"`（或 `"fat"` 对比）；bench: `"thin"` | thin LTO 编译时间增加少、跨 crate 内联收益大；`fat` 链接更慢；LTO 不改变整数语义（同一 target/feature 下） |
| `codegen-units` | 256 / 16 | release: `1`（配合 thin LTO）或 `4`（编译时间优先）；bench: `1` | 减少跨单元内联损失；编译时间在 9 crate 规模可接受（原型实测） |
| `panic` | unwind / unwind | release: `"abort"`（可选）；测试/基准忽略该设置 | Cargo 文档：tests、benchmarks、build scripts、proc macros 忽略 `panic` 设置；abort 下测试时依赖被强制 unwind；abort 减小二进制并避免 unwind 表，但会禁止 `catch_unwind`（14 §2.5 的 `assert_fault_is_caught` 用 `catch_unwind` → **测试档不能用 abort**） |
| `strip` | none / none | release: `"debuginfo"` 或 `"symbols"` | 减小分发体积（保留回溯则 `"debuginfo"`） |
| `incremental` | true / false | dev true；release false | 默认即可 |
| 自定义 `release-sim` | — | `inherits = "release"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"` | 可作为分发 profile；日常 `release` 保留 unwind 以便 `catch_unwind` 与 panic 定位 |
| `target-cpu` | 默认 generic | **保持默认** | 不用 `-C target-cpu=native`（跨机器结果/性能不可复现）；如需 SIMD 优化在基准中单独对比 |

### 10.3 编译时间与开发循环

- 拆 workspace 后**不要让 `wb_app`/`wb_render`/`wb_headless` 成为默认编译目标的全部**：用 `default-members` 或 `cargo check -p wb_sim -p wb_path` 做快速检查；`cargo test -p wb_core -p wb_path -p wb_save` 秒级；`wb_app` 的 Bevy 全量编译（0.20 依赖上百 crate）可放到独立 target dir 或 sccache。
- `sccache 0.21.0` 对 Bevy 大依赖树收益明显（需 `RUSTC_WRAPPER=sccache`）；`cargo-nextest 0.9.154` 用于并行跑测试。
- `rust-toolchain.toml`：

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
targets = ["wasm32-unknown-unknown"]
profile = "default"
```

（1.100.1 满足 Bevy 0.20.1 的 1.97.1 与所有选定 crate 的 MSRV；wasm 目标按需装。）

### 10.4 wasm 与交叉编译

- `wasm32-unknown-unknown`（Tier 2）：`std::thread::spawn` 会 panic、`std::fs` 恒错、`println!` 无效（`pages/rustc_wasm32.html`）；`rayon` 自动退化顺序迭代（README）；适合把 `wb_sim` + `wb_headless` 的子集（无文件 I/O 的纯模拟/回放）编成网页演示；浏览器里做完整存档需把 `wb_save` 的 I/O 换成 `Vec<u8>` 内存接口。
- `wasm32-wasip1`（Tier 2）：支持 WASI preview1 系统调用（文件、stdout 等），可跑带存档 I/O 的无头模拟，但没有标准线程（`rayon` 仍退化单线程）；适合做 CI 里的 sandboxed 回放。
- 交叉编译：`rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-gnu`（GNU 目标在 Linux 上交叉较易；MSVC 目标需 Windows 或 xwin）；`cargo build --target ...`；注意 `zstd` 是 C 绑定，交叉编译需对应 C 工具链（或只对目标平台启用）。
- 浏览器多线程（可选，M14+）：`wasm-bindgen 0.2.130` + `wasm-bindgen-rayon`；确定性仍由分区/合并顺序保证，与线程数无关。

### 10.5 Windows 上安装 rustup 的具体命令（核对 rustup 书）

1. 下载并运行 `rustup-init.exe`（64 位）：浏览器打开 `https://win.rustup.rs/x86_64` 或 `winget install Rustlang.Rustup`；默认 host 为 `x86_64-pc-windows-msvc`。
2. MSVC ABI 需要 Visual Studio 的链接器与库（安装 **Visual Studio Build Tools 2022** 的“使用 C++ 的桌面开发”工作负载）。GNU ABI 不强制 VS 但许多 crate 需要 MSYS2/MinGW；**推荐 MSVC**（rustup 书：“Since the MSVC ABI provides the best interoperation with other Windows software it is recommended for most purposes”）。
3. 安装组件与目标：

```powershell
rustup default stable
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown
rustc --version   # 应显示 1.100.1 或更新
```

4. 若 C 盘空间紧张（本环境 C 盘已满），安装前设置 `RUSTUP_HOME=E:\rust\rustup`、`CARGO_HOME=E:\rust\cargo` 并把 `E:\rust\cargo\bin` 加入 PATH；国内网络可设 `RUSTUP_DIST_SERVER=https://rsproxy.cn`、`RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`（或 TUNA 镜像）[可选，未在本环境验证]。本机主进程已把 Rust 1.100.1 装在 `E:\rust\cargo\bin`（见 `synthesis/blueprint/INBOX.md` 2026-12-17T10:00 条目），子进程使用 `export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'`。
5. 若需要 `x86_64-pc-windows-gnu`：`rustup toolchain install stable-gnu`（同一 toolchain 也可 `rustup target add x86_64-pc-windows-gnu`）。

---

## 11. `prototype/sim-core` 最小基准清单

> 目的：在写任何玩法代码之前，用 ≤1 周的独立 crate 验证“技术选型 + 预算数字”是否成立。所有基准固定 `WorldSeed(3271)`、固定输入生成器、输出 JSON（字段见 13 §8.5）；默认在 `E:\rust` 的 Rust 1.100.1、release 档、`lto="thin"` 下跑；每项至少测 1 线程与 8 线程（若适用）。通过线来自 09 §10 / 13 §1.3 的草案预算，不通过就回写到 13 §12 的差距记录，不改预算。

| 编号 | 基准 | 负载（固定种子 3271） | 测量指标 | 通过线（草案） | 工具与位置 | 产出/备注 |
|---|---|---|---|---|---|---|
| **B-01 网格/CA 吞吐** | 1024² 格、`Chunk 32×32` 全图；水/火/植被三场各 1 次双缓冲子步（每格 1 次邻域读 4 邻或 8 邻） | ns/格、ms/步（1 线程 / 8 线程）、加速比 | 单步 environment P95 ≤ 0.30 ms（02 §4 表，只算活跃块；全图绝对上限 ≤ 4 ms/步） | divan（微）+ `wb_headless bench`（端到端） | 验证 13 §4 “活跃块 + 积分”的必要性：全图每步 vs 活跃块每步两组数 |
| **B-02 空间桶查询/重建** | 10,000 实体（随机均匀 1024²）、`rebuild` 1000 次；矩形 3×3 桶查询 10 万次；`nearest` 1 万次；覆盖层 insert/remove/moved 各 2 万次 | rebuild 耗时（ms/次，P50/P95）；矩形查询（µs/次）；`nearest`（µs/次）；覆盖层超 1/4 触发重建的 tick 数 | rebuild ≤ 0.3 ms（09 §10）；矩形查询 ≤ 2 µs（09 §10）；与穷举对拍结果一致（proptest） | divan + criterion | 同时测 `BTreeMap` 覆盖层 vs `HashMap`（仅查找）差异；给出 1k/10k/100k 三档曲线 |
| **B-03 局部 A*** | 1024² 迷宫/开放地（`PassGrid` 实现 `RectGrid`），500 条查询（长度分 3 档：≤16、16–64、64+ 格）；每查询预算 384 | 扩展节点数分布（P50/P95/P99）；单次耗时 µs；`Found/No/Unknown` 比例；与 `pathfinding 4.17` 的 `dijkstra` 对拍代价误差 | 扩展节点 P50/P95/P99 ≤ 60/384/1024（09 §10）；每 tick 寻路总耗时 P95 ≤ 1.0 ms（2000 人 + 20k 抽象时） | criterion（正式）+ divan（快速） | 同时实测“每次分配 `BinaryHeap`/`Vec`” vs “复用 `AStar` scratch”的差距（对应 rim-rs 的坑） |
| **B-03b 分层粒度** | 同图，`PART ∈ {12,16,32}`；200 对远点 | 粗搜耗时、细化耗时、路径代价 / 精确 Dijkstra 代价比值（P50/P95/max） | 代价 ≤1.5× 精确、95% ≤1.2×（09 §7）；可达性一致（无漏路） | criterion | 输出三档粒度的总耗时 vs 误差，决定 09 §1.2 的 `PART=32` 是否改为 16/12 |
| **B-04 流场** | 256² 区域、50 个目标格、`Walk` profile；构建 100 次；查询 10 万次 `step` | 构建 ms/次（P50/P95）；build 分帧每片（4096 节点/tick）耗时；查询 ns/次；与 `dijkstra_all` 对拍 `dist` 一致 | 构建 ≤ 8 ms、分帧每片 ≤ 1 ms（09 §10）；`step` ≤ 20 ns/次 [推断目标] | divan + criterion | 对比“反向 Dijkstra 二叉堆” vs “4 叉堆”；测 256² vs 128² vs 512² 的曲线 |
| **B-05 并行扩展** | 阶段 3/4（感知/规划）在 2000 具名 + 20k 抽象下的分区并行；线程数 T ∈ {1,2,4,8,16} | 每阶段 ms（P50/P95）；加速比 S(T)=T1/TT；`--threads 1` 与 `8` 的世界哈希 | 1 线程与 8 线程哈希相同（D1）；阶段 3 ≤1.0 ms、阶段 4 ≤0.8 ms（13 §1.4）；8 线程加速比 ≥3× [推断目标] | `wb_headless bench --threads`（需自建 rayon 私有池） | 同时记录 CPU 型号/核数；若扩展差，定位串行段（Amdahl）与 false sharing |
| **B-06 存档往返** | 1024² + 2000 具名 + 20k 抽象完整世界（地形 RLE、名册 SoA、custody、事实 10 万条）；`save → load → world_hash`；再 `load → 跑 100 tick == 不读档跑 100 tick` | 存档字节；save ms（P95）；load ms（P95）；`world_hash` 耗时；峰值 RSS（memory-stats） | 存档 ≤ 8 MiB（默认档，13 §1.3）；load ≤ 3 s 冷启动预算内；`save_load_continues` 哈希相同（D6） | `wb_headless bench --save` + criterion | 对比 zstd level 1/3 与 lz4_flex 的体积/耗时；对比 blake3 vs crc32fast 的校验耗时 |
| **B-07 RNG 速度与一致性** | `stream(seed,sys,entity,tick,salt)` 生成 1000 万次 `next_u64`；`below(1000)` 生成 1000 万次 | ns/次（u64、below(1000)、chance(permille)）；黄金向量（前 16 个 u64）比对 | ns/次 ≤ 5 ns [推断目标]；黄金向量跨线程/跨平台一致；`cargo test` 固定向量 | criterion/divan + `wb_core` 单测 | 同时测自研 SplitMix64 与 `rand_pcg::Pcg64Mcg`/`rand_xoshiro::Xoshiro256PlusPlus` 的吞吐作参照（仅基准 crate 依赖，不进 `wb_core`） |
| **B-07b 噪声/生成** | 1024² 与 2048² 的多倍频（6 octave Fbm + 域扭曲）高程/湿度/温度三图；生成 1 次 | 冷启动 ms；每格 ns；输出与“固定字节快照”一致（blake3） | 1024² 冷启动 ≤ 3 s（13 §1.3）；输出哈希固定（跨线程/跨运行一致） | `wb_headless map-preview` 计时 + insta 快照哈希 | 若 >3 s 再评估 fastnoise2（需 C++/CMake/ClangCL）或 noise 的 parallel batch（`PlaneMapBuilder` 是否并行 [待验证]） |
| **B-08 分配与内存** | 默认档跑 500 步；debug 构建 `Counting` allocator 断言 `step()` 内零分配；release 用 dhat 看总分配 | alloc_per_step P95/max；稳态 RSS（P50/P95）；dhat 总字节/峰值 | `alloc_per_step.p95 == 0`（13 §12.4）；稳态内存 ≤ 512 MiB（默认档，13 §1.3） | `assert_no_alloc_in_step` + dhat + memory-stats | 若 `Scratch`/`SmallVec` 不足导致分配，记录来源（栈/`format!`/`Vec` 扩容） |

**基准执行约定**：① 每项跑 3 次取 P95 中位数并报最大相对波动（13 §12.2）；② 报告必须带 `host`（CPU/内存/OS/是否虚拟机）与 `rustc -V`；③ 1 线程对照与 8 线程结果都要留档；④ 基准数据以 JSON 存在 `docs/bench/`，图表可后补；⑤ 失败项写 `gap` 记录（实测/目标/原因假设/下一步），不删项。

---

## 12. 对蓝图的修改建议清单（SF-01 … SF-22）

> 格式：编号 | 目标章节 | 现状 | 建议改写 | 依据（本报告 § / 外部锚点）。优先级 P0（必须改）/P1（建议改）/P2（可选）。

| 编号 | 目标 | 现状/问题 | 建议 | 依据 |
|---|---|---|---|---|
| **SF-01** P0 | 02 §1.2、§8、§9 | 写“Bevy 0.18（2026-03）”，单一博客来源 [待验证] | 改为“Bevy **0.20.1**（2026-10-28 最新稳定；0.18.1→0.19.0→0.20.0 分别 2026-03-04 / 06-19 / 10-08）；`rust-toolchain.toml` 钉 1.100.1；bevy 0.20.1 元数据 MSRV 1.97.1”；在 §9 ADR 加“Bevy 版本锁定策略：视图层随 Bevy 升级，内核不随”；`bevy_ecs` 0.20 的缓冲事件已改名 `Message`（`MessageWriter/MessageReader`），`Event` 仅用于 `Observer`——渲染/UI 章若写旧 API 需同步改 | §0.2、§2.2；crates.io bevy_ecs 版本历史；bevy_ecs README/`schedule.rs` |
| **SF-02** P1 | 02 §2 依赖方向、§6 | “`wb_render` 只依赖 `bevy_render`/`bevy_sprite`/`bevy_asset` 等渲染子 crate”易被读成不依赖 bevy_ecs | 改为表：`wb_core/wb_data/wb_path/wb_world/wb_sim/wb_save/wb_headless` **禁止任何 `bevy_*`**；`wb_render`/`wb_app` 属于视图层，允许（且不可避免）传递依赖 `bevy_ecs`/`bevy_app`/`bevy_asset`/`bevy_image`/`bevy_camera` 等；0.20 已拆出 `bevy_camera`/`bevy_material`/`bevy_shape` 等子 crate，子 crate 列表每版会变 → 以总门面 `bevy` 的 feature 为准 | §2.2、§2.4；`pages/bevy_render_Cargo.toml`、`bevy_sprite_Cargo.toml` |
| **SF-03** P0 | 02 §3.1、§9 ADR#2 | 只有“为什么不用 ECS”的结论，缺被否路线最强论据与重访条件（baseline review 已提） | 增加一段“被否 ECS 路线：最强论据与重访触发条件”：引 SS14（定向事件 + 原型分发表 + 1,100+ 系统）、Veloren（在场实体 specs、离屏表）、Thrive（Arch + CommandBuffer）为最强论据；给出三条重访触发条件（§2.6）；明确“若用 ECS 只用 hecs 0.11.4，不把 bevy_ecs 引入内核” | §2.5–2.6；`reports/14-space-station-14/SUMMARY.md:11-27`、`reports/16-veloren/SUMMARY.md:27`、`reports/23-thrive/ESSENCE.md:33-37` |
| **SF-04** P1 | 02 §3.2 `Slot/Table` | 自研 `Table<T>` 只有接口，无键设计细节 | 补：槽位键 `idx: u32 + generation: NonZeroU32`（与 slotmap 1.1.1 `KeyData` 同构，version 恒奇、回绕 2^31 次后复用会碰撞）；**稳定 `u64 ID` 与槽位键分离**（槽位键可随末槽填洞变化，ID 不变）；若不想自研可依赖 slotmap 1.1.1（Zlib，serde feature 保 key 有效），但 iteration order 不稳定、key 不是永久 ID | §8.1；`repos/ext-sim/slotmap/src/lib.rs:234-300` |
| **SF-05** P0 | 02 §4、09 §6、13 §2、13 §4（C-06） | “超过 1 ms 的切片放后台、下一 tick 继续”与“模拟独占一个线程”措辞冲突 | 统一为：**“后台”= 同一模拟线程内的跨帧状态机（游标/前沿 + 每 tick 固定节点数或固定毫秒预算），不得另开线程写世界；rayon 只用于阶段 2（双缓冲）与阶段 3/4（只读输入→分区缓冲）**；若要“毫秒预算”必须保证“完成 tick 只由 tick 计数/节点计数决定”，否则不同机器会分叉；引 SS14 大气/寻路预算与 Veloren `Astar::poll` 为模式来源 | §1.3-4、§3.2–3.3；`reports/14-space-station-14/ESSENCE.md:55`、`reports/16-veloren/ESSENCE.md:131-137` |
| **SF-06** P1 | 13 §8.1、13 §9、02 §4 | `--threads` 默认 1（基准固定单线程模拟），缺少并行扩展测量 | 增加 `--threads 1,2,4,8,16` 的并行扩展基准（B-05），默认主基准同时报 1 线程与物理核数两行；明确 rayon 私有 `ThreadPool`（`ThreadPoolBuilder::num_threads`）与 Bevy 全局池隔离；`wb_headless bench --threads` 默认值建议改为“1 作对照 + 自动跑物理核数”，CLI 文档写清 | §3.3、§11 B-05；rayon 文档 `ThreadPoolBuilder` |
| **SF-07** P0 | 09 §5、09 §10 | 未说明 `pathfinding` crate 的取舍，读者可能误以为“用现成 A*” | 明确：热路径 **自研** `AStar`（09 §5 伪代码）；`pathfinding = "4.17.0"` 仅 `[dev-dependencies]`（小图对拍 `astar`/`dijkstra_all`/`connected_components`；`kuhn_munkres` 用于有界指派）。写明理由：`astar` 返回 `Option` 无 `Unknown`、无预算参数、按调用分配 `FxIndexMap` + `BinaryHeap`、节点需 `Eq+Hash+Clone`、平局规则与 09 §5 不同（`pages/pathfinding` 源码） | §4.1–4.2；`repos/ext-sim/pathfinding/src/directed/astar.rs:122-170` |
| **SF-08** P1 | 09 §6 流场 | 写了反向 Dijkstra + 分帧，但缺“完成副本发布/零分配堆/旧场兜底” | 补：`FlowField` 存入 `Arc<FlowField>`（或 `OnceCell` 替换），完成时原子发布，读者拿旧场直到新场就绪；堆用可复用 `BinaryHeap` 或自写 4 叉堆（清零用 `clear()` + 容量保留）；`next` 方向码 255 哨兵、`step` 前复核 `grid.step`（09 已有）；参考 Mindustry `PathfindQueue` 的零分配堆与 `completeWeights`，避开其“主线程读/寻路线程写” | §4.3；`reports/12-mindustry/ESSENCE.md:73-78, 86` |
| **SF-09** P1 | 09 §7 分层 | 32×32 分区 + portal + 粗搜 + 细化已完整，但未含“直线快路径”与“多源 A*”，且未解释为何不用 HPA crate | 补：① `hierarchical_pathfinding 0.5.0` 停更（2024-01）且只做近似；我们的设计是 HPA* 的定制版（分区/portal/粗图），不引依赖；② 增加“直线 raycast 快路径”（同层无阻挡 8 邻接直达，缓存 `(from,to) → bool` 按 `revision` 失效）覆盖大多数短指令；③ 增加“同目标多源 A*”（一次求最近水源/仓库/避难所）；④ 粒度 12/16/32 用 B-03b 选型 | §4.3；`reports/12-mindustry/ESSENCE.md:81-86`、`reports/13-widelands/ESSENCE.md:71-74` |
| **SF-10** P1 | 09 §10、13 §6.6 | 预算表没有对照数字来源 | 加“外部对照”列：WorldBox 单次 A* 25–80 µs、社交/跟随类寻路占近四成热点（13 §6.6 已引）；Mindustry 流场 12 ms 预算/完成副本；SS14 256 请求/3 ms；Veloren `poll` 250–750 iters/帧、`max_iters` 500–75,000；rim-rs 每次分配 `area` 个 Node；Widelands 每节点 40 B → 512² 图约 10 MB 常驻 | §4.3；`reports/16-veloren/ESSENCE.md:131-137`、`reports/12-mindustry/ESSENCE.md:81-86`、`reports/13-widelands/ESSENCE.md:127` |
| **SF-11** P0 | 12 §6 存档、§8 迁移 | 未写依赖；工程模板常引 `bincode` | 明确：**禁用 bincode（3.0.0 为墓碑，最后可用 2.0.1，无人维护）**；保留自研 19 段容器 + 手写小端热段；结构化冷段可选 `serde 1.0.230 + postcard 1.2.0`（稳定线；不要 2.0.0-rc）；压缩 `zstd 0.14.5`（归档）/`lz4_flex 0.14.2`（低延迟）；哈希 `blake3 1.8.9`；`rmp-serde 1.3.1` 列为备选仅用于外部交换/调试；`rkyv 0.8.18` 仅当读档成瓶颈再评估；`savefile`/`speedy` 不采用（布局交给宏，与段表/冷热分页冲突）；`#[serde(deny_unknown_fields)]` + 未读字段审计替代静默忽略 | §7.1–7.2；docs.rs bincode 3.0.0 原文；`pages/postcard_README.md` |
| **SF-12** P0 | 12 §2 随机流、02 §5 | 自研 SplitMix64 流已定，但未写“为什么不用 rand / rand 0.10 的 non-portable 声明” | 补：`rand` 最新 0.10.5（0.9.5/0.8.8 仍在维护）；Rust Rand Book 声明 `SmallRng`/`StdRng` 为 **non-portable**、value-breaking 更改允许在 minor 版本、禁止直接采样 `usize/isize`、浮点分布不保证可移植（`rand_book_crate_reprod.html`）；因此内核保留自研无状态流（无外部依赖、可黄金向量测试）；dev/工具如需 PRNG，选 `rand_pcg 0.10.3`（参考向量）或 `rand_chacha 0.10.0`（`set_stream`/`set_word_pos`）；禁止 `SmallRng`/`StdRng` 出现在任何影响 `world_hash` 的路径 | §6.3；`pages/rand_CHANGELOG.md`、`pages/rand_book_crate_reprod.html`、`pages/rand_pcg_lib.rs` |
| **SF-13** P0 | 12 §2 硬规则、02 §5、04/05 的浮点公式（C-02） | 只说“裁决用整数/定点”，未覆盖生成期与超越函数 | 加硬规则：**std 的 `sin/cos/tan/exp/ln/powf/atan2/hypot/...` 文档声明 “Unspecified precision … 跨平台/跨 Rust 版本/同进程两次调用可变”**（Rust f32 文档 2026-12-17）；裁决 + `world_hash` 只吃整数/定点/量化列；生成期与生态/气候公式中的超越函数改成 1024 项查表或显式 `libm 0.2.16`（钉版本）并加跨平台向量测试；禁止 `-C target-cpu=native` 发布；`f32/f64` 只允许 `+ - * / sqrt`（IEEE 正确舍入）且禁止并行浮点归约；CI 用 clippy `disallowed_methods`/`rg` 检查 `wb_sim`/`wb_world`/`wb_path` 无 `f32::sin/exp/powf` | §6.4；`pages/rust_f32.html`；`parry2d_Cargo.toml` 的 `enhanced-determinism` 组合 |
| **SF-14** P1 | 09 §2、13 §6.1–6.2、02 §3.4 | 自研 CSR 桶已定，但无“何时换库/加二级索引” | 补决策表：一级索引 8×8 CSR（按层）；`rstar 0.14.0` 仅当非均匀大对象查询成为瓶颈时作二级索引（注意 `locate_within_distance` 结果不保证顺序、MSRV 1.90）；`kiddo 6.4.0`/`grid 1.0.1` 只作工具；`spatial 1.0.1`（维护弱）、`bvh 0.13.0`（3D）、`quadtree 0.5.0` 不采用；`rust-lapper 2.0.1` 可选于时间区间检索 | §5.1–5.2；crates.io 元数据与 `docs.rs/rstar` |
| **SF-15** P1 | 02 §5 第 3 条、12 §2 硬规则 2、13 §11 | “禁用 HashMap 迭代顺序”，未指定 hasher 与替代 | 补：迭代敏感处用 `BTreeMap/BTreeSet`/排序 `Vec`/`IndexMap 2.15.0`（插入序）；仅查找加速表用 `FxHashMap`（`rustc-hash 2.1.5`，固定种子）；禁用 `ahash`（不同机器/版本哈希值不同）与默认 `RandomState` 作持久/顺序敏感用途；`foldhash 0.2.0` 文档亦不保证跨版本/跨平台一致；`clippy.toml` 禁用 `HashMap::iter` 等 | §8.2；`pages/docs_ahash.html`、`docs_foldhash.html`、`docs_rustc_hash.html` |
| **SF-16** P2 | 13 §9 Profiling、§8 基准 | 已列 criterion/tracing/dhat/memory-stats | 补：`divan 0.1.21` 作迭代期快速微基准（与 criterion 0.8.2 并用）；`iai-callgrind 0.16.2` 仅 Linux CI 指令计数；`cargo-nextest 0.9.154`、`sccache 0.21.0` 工具；`loom 0.7.3` 仅自研小型并发原语；`quickcheck` 不采用 | §9.1；crates.io 元数据 |
| **SF-17** P1 | 14 测试策略 | 未列属性测试/快照测试工具 | 补：`proptest 1.12.0`（空间桶 vs 穷举、Table 随机增删、RNG 向量、StepGrid 边界）；`insta 1.49.0`（RON 校验报告、重放分歧行、bench JSON schema 快照）；快照测试 CI 用默认不更新模式；`loom` 限定范围 | §9.3；`docs_insta.html`、`docs_proptest.html` |
| **SF-18** P2 | 02 §3.4 `Chunk`、§3.3、13 §6.4 | `SmallVec<ItemId;4>` 等已用，但无版本/许可证注记；`dirty: [u64;16]` 手写位图 | 明确：`smallvec = "1.16.6"`（**不要 2.0.0-rc.2**）、`arrayvec 0.7.9`、`fixedbitset 0.5.9`（可选）；`dirty`/`known_parts` 保留 `[u64]/Vec<u64>` 手写位操作（比 bitvec 1.1.1 更轻）；`bitflags 2.13.2` 可选；`bytemuck 1.25.2` 只用于 `repr(C)` 整数列的零拷贝读写/哈希，不用于浮点列 | §8.1；crates.io 版本历史（smallvec 2.0 rc） |
| **SF-19** P1 | 02 §3.1、§6、§9 ADR | 未讨论 2D 物理引擎 | 明确 **不引入 rapier2d 0.36.1 / parry2d 0.31.1 进 `wb_sim`**；给利弊（§8.3）：`enhanced-determinism` 依赖 `simba/libm_force`+scalar math+indexmap、与 `parallel` 可组合且线程数无关（v0.36 CHANGELOG）、不兼容 `simd8`、要求匹配 `block-solver`/f32-f64；仍与我们的定点裁决/八阶段/存档段表不匹配；未来若做“可交互物理物件”，放独立 `wb_phys` 表现层 crate，且状态不进入 `world_hash` | §8.3；`rapier2d/Cargo.toml`、`rapier_CHANGELOG.md` v0.36 |
| **SF-20** P0 | 02 §8 构建、13 §12 | 只有命令表，无 profile/workspace 模板与 `panic=abort` 陷阱 | 补 §10.1–10.2 的 Cargo.toml 模板：`resolver="3"`、根 `[profile.*]`（只根 manifest 生效）、release `lto="thin"`+`codegen-units=1`+`strip="debuginfo"`；**tests/bench 忽略 `panic` 设置，abort 会破坏 `catch_unwind` 故障注入测试**（Cargo 文档），建议保留 `panic="unwind"` 作日常发布，另设 `release-sim`（fat LTO+abort）；`overflow-checks` 在发布保留于 `wb_core` 或显式 `wrapping_*`；dev `opt-level=1` + 依赖 `opt-level=3`；`rust-toolchain.toml` 钉 1.100.1 | §10.1–10.3；`pages/cargo_profiles.html`、`pages/cargo_workspaces.html` |
| **SF-21** P1 | 02 §8、17 参考资料 | 无 Windows 安装与 wasm 说明 | 补 §10.4–10.5：`winget install Rustlang.Rustup` 或 `rustup-init.exe`（MSVC ABI 需 VS Build Tools“使用 C++ 的桌面开发”；GNU 可选）；`rustup component add rustfmt clippy`；`rustup target add wasm32-unknown-unknown`；wasm32-unknown-unknown 上 `std::thread::spawn` panic、`std::fs` 恒错、`rayon` 自动退化顺序迭代；wasm32-wasip1 可做带文件 I/O 的无头回放；交叉编译注意 zstd 的 C 绑定；国内镜像（rsproxy/TUNA）可选 [未验证] | §10.4–10.5；`pages/rustc_wasm32.html`、`pages/rustup_windows.html`、`rayon_README.md` |
| **SF-22** P1 | 02 §2、§3.1、§9 ADR#2；09 §10；12 §6；13 §1.3/§8 | 依赖方向图有箭头歧义（C-06/07）；预算表无对照 | 依赖方向改为表（允许/禁止/理由）+ 每 crate 依赖清单与版本（§10.1）；在 13 §1.3 预算表加“外部对照/依据”列并在 13 §6.1–6.2 写清“活跃块 + 积分”是 4 ms 单步的前提（全图精算的 B-01 数据作为证据）；把 §11 的 B-01…B-08 列入 `prototype/sim-core` 的验收清单 | §10.1、§11；13 §1.2–1.3 |

---

## 13. 开放问题与未验证项

1. **模拟内核是否需要“中期 hecs 子域”**：本报告建议永久 SoA；但若 23-thrive 式“组件种类 >30 且 Mod 可加组件”进入路线图，需重新评估 hecs 0.11.4。触发条件见 §2.6（量化阈值需原型定）。
2. **fastnoise2 跨机一致性未验证 [待验证]**：FastSIMD 运行时选最快 SIMD 档，且上游 README 提示 MSVC 有 SIMD 编译器 bug 需 ClangCL；不同 SIMD 档是否给出逐位相同输出尚未实测。若采用，必须用 B-07b 在 SSE2/AVX2/AVX512/NEON 上比对 blake3 输出。
3. **Bevy 0.20.1 的具体 2D/UI API 名**（`bevy_ui`、`bevy_camera`、`On<Pointer<Click>>` 等）属于渲染/UI 专题的核对范围；本报告只核实了版本、MSRV、bevy_ecs 的 `Message`/`Event` 分裂与子 crate 拆分；`wb_app`/`wb_render` 的 Cargo feature 列表以 `cargo add` 生成结果为准 [待验证]。
4. **rand 0.10 与 bevy 0.20 的关系**：bevy_ecs 0.20 的 `debug` feature 会引入 `rand 0.10`（仅 debug 诊断），但那是视图层依赖；只要 `wb_sim` 不依赖 rand，两者无冲突。
5. **分帧流场在 wasm（单线程）下的预算**：wasm 上 `rayon` 退化单线程；B-04/B-05 需补一组 wasm 数据（或明确 wasm 版只跑小图/低倍速）。
6. **zstd/lz4 在存档峰值上的行为**：12 §6 冷热分页 + 段级压缩 vs 整文件压缩的峰值内存（13 §1.3 存档峰值 ≤1 GiB）；需在 B-06 中分别测 `zstd::stream` 与 `lz4_flex::compress_prepend_size` 的峰值 RSS。
7. **`overflow-checks=true` 对 release 基准的影响**：需在 B-01/B-03 对比开/关的 P95 差异；若 <2% 建议保留。
8. **`noise 0.9.0` 的修改器是否使用 `sin/exp/powf`**：本报告未逐文件核对其全部修改器实现，生成管线应只用已确认的算术类节点（Perlin/Simplex/Worley/Fbm/Add/Multiply/Clamp）[待验证]；需要时用 `rg` 查 `noise-rs` 源码中的 `sin|cos|exp|powf|ln`。
9. **C-02（浮点确定性）与 04/05 文档的衔接**：本报告给出“查表 / 定点 / libm”三条路径，但气候/生态专题需决定统一量化格式（Q16.16 还是查表索引），否则 04/05 的公式仍需改；建议在 `synthesis/blueprint/INBOX.md` 追加一条 finding 供主进程裁决（本子进程按权限未写 INBOX）。
10. **主进程可能关心的跨领域发现（建议写入 INBOX）**：① Bevy 最新稳定为 0.20.1（草案 0.18 需更新），`bevy_ecs` 0.20 的缓冲事件改名 `Message`；② bincode 已停维护（墓碑版 3.0.0），模板需替换为 postcard 1.2.0/自研容器；③ rand 最新为 0.10.5 且 `SmallRng`/`StdRng` 明确 non-portable；④ `std` 超越函数文档声明精度非确定，C-02 需覆盖生成期；⑤ Bevy 0.20 子 crate 拆分（bevy_camera 等）影响 02 的 `wb_render` 依赖描述。

---

## 14. 证据与锚点索引

### 14.1 外部锚点（URL + 版本 + 日期，均 2026-12-17 抓取；原始件在 `web_refs/ext-sim-foundations/`）

- crates.io API：`https://crates.io/api/v1/crates/<name>`（94 个 crate 的原始 JSON 在 `raw/`；摘要 `raw/_batch1.txt`…`_batch8.txt`、`raw/_versions_key.txt`）。
- 维护状态：`https://github.com/<repo>/commits.atom` → `raw/_last_commit.txt`（legion 2021-10-03；hecs 2026-12-14；shipyard 2026-11-20；pathfinding 2026-12-05；bevy 2026-12-17；noise-rs 2025-02-14；hierarchical_pathfinding 2024-01-02；generational-arena 2023-05-22 等）。
- Bevy：`https://github.com/bevyengine/bevy/blob/main/crates/bevy_ecs/README.md`、`.../crates/bevy_ecs/Cargo.toml`、`.../crates/bevy_ecs/src/entity/mod.rs`（Entity 64 位/gen 回绕）、`.../src/schedule/schedule.rs`（MultiThreadedExecutor 乱序说明）、`.../src/event/mod.rs`、`.../src/message/mod.rs`、`.../crates/bevy_render/Cargo.toml`、`.../crates/bevy_sprite/Cargo.toml`、`.../crates/bevy_tasks/Cargo.toml`（均 `pages/bevy_*` 或 `pages/bevy_*_Cargo.toml`）。
- hecs：`https://github.com/Ralith/hecs`（本地 `repos/ext-sim/hecs`，commit `f4bc6c740e19dc12676893f8d4af920cdeff6c93`）：`src/entities.rs:15-80`（Entity 布局）、`src/world.rs:41-60, 133, 215-243, 1012-1022, 1292-1304`（World/Archetype/freelist）、`src/query.rs:725-760`（迭代）、`src/serialize/mod.rs`、`examples/serialize_to_disk.rs`、`Cargo.toml`（deps/features）。
- shipyard：`https://github.com/leudz/shipyard`（`pages/shipyard_README.md`、`shipyard_Cargo.toml`、`shipyard_lib.rs`）。
- legion：`https://github.com/amethyst/legion`（`pages/legion_Cargo.toml`；crates.io 0.4.0 / 2021-02-25）。
- pathfinding：`https://github.com/evenfurther/pathfinding`（本地 `repos/ext-sim/pathfinding`，commit `34d89143c4f4c027de0213240b518e57a43f42f6`）：`src/lib.rs`（算法清单）、`src/directed/astar.rs:112-170`（A* 实现/平局说明）、`src/directed/dijkstra.rs:351, 379`（`dijkstra_all`/`dijkstra_partial`）、`src/kuhn_munkres.rs:118, 261`、`CHANGELOG.md` v4.17.0。
- slotmap：`https://github.com/orlp/slotmap`（本地 `repos/ext-sim/slotmap`，commit `eccedefc5e09746944678ddcb854d1d709abb444`）：`src/lib.rs:234-300`（KeyData）、`src/basic.rs:129`、`src/hop.rs:152`、`src/sparse_secondary.rs:69`。
- 随机：`https://github.com/rust-random/rand`（`CHANGELOG.md` 0.10.0/0.9.0 条目）、`https://rust-random.github.io/book/crate-reprod.html`（可复现性政策）、`.../guide-rngs.html`（生成器吞吐表）、`pages/rand_pcg_lib.rs`、`pages/rand_xoshiro_lib.rs`、`https://docs.rs/rand_chacha/latest/rand_chacha/struct.ChaCha12Rng.html`（get/set_stream/word_pos）。
- 浮点：`https://doc.rust-lang.org/std/primitive.f32.html`（各超越函数 `§ Unspecified precision`；NaN 位模式；`algebraic_*` 非确定）、`https://doc.rust-lang.org/rustc/codegen-options/index.html`（`target-cpu=native`）、`https://docs.rs/libm/latest/libm/`。
- 序列化：`https://docs.rs/bincode/3.0.0/bincode/`（墓碑原文）、`https://docs.rs/bincode/2.0.1/bincode/`、`https://github.com/jamesmunns/postcard`（README：2.0 rc、1.2.0 稳定、Wire Spec 1.1）、`https://github.com/3Hren/msgpack-rust`（rmp-serde）、`https://github.com/SoftbearStudios/bitcode`、`https://github.com/avl/savefile`、`https://github.com/pseitz/lz4_flex`、`https://github.com/gyscos/zstd-rs`、`https://github.com/BLAKE3-team/BLAKE3`。
- 噪声/几何：`https://github.com/razaekel/noise-rs`（Cargo.toml：rand 0.9/rand_xorshift 0.4）、`https://github.com/Lemonzyy/fastnoise2-rs`、`https://github.com/Auburn/FastNoise2`（FastSIMD 多档、MSVC SIMD bug 需 ClangCL）、`https://github.com/Stoeoef/spade`、`https://github.com/mourner/delaunator-rs`、`https://github.com/andreesteve/voronoice`、`https://github.com/Kromey/fast_poisson`。
- 空间索引：`https://github.com/georust/rstar`（`rstar/Cargo.toml`：MSRV 1.90、rayon feature）、`https://docs.rs/kiddo/latest/kiddo/`、`https://github.com/becheran/grid`、`https://github.com/svenstaro/bvh`、`https://crates.io/crates/spatial`、`https://crates.io/crates/rust-lapper`。
- 物理：`https://github.com/dimforge/rapier`（`crates/rapier2d/Cargo.toml`、`CHANGELOG.md` v0.36）、`https://github.com/dimforge/parry`（`crates/parry2d/Cargo.toml`）。
- 基准/测试：`https://docs.rs/criterion/latest/criterion/`、`https://docs.rs/divan/latest/divan/`、`https://docs.rs/proptest/latest/proptest/`、`https://docs.rs/insta/latest/insta/`、`https://docs.rs/loom/latest/loom/`、`https://crates.io/crates/iai-callgrind`。
- 构建：`https://doc.rust-lang.org/cargo/reference/profiles.html`、`https://doc.rust-lang.org/cargo/reference/workspaces.html`、`https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html`、`.../wasm32-wasip1.html`、`https://rust-lang.github.io/rustup/installation/windows.html`、`https://static.rust-lang.org/dist/channel-rust-stable.toml`（1.100.1，2026-11-27）。

### 14.2 内部锚点（调研报告）

- 结构：`reports/02-gaia-maker/ESSENCE.md:7`（Planet Resource + Sim 双缓冲；ECS 只做壳）、`:178-182`（双缓冲并行与 per-cell RNG 坑）；`reports/02-gaia-maker/DEEP_DIVE_bevy_ecs_patterns.md:5-15`；`reports/02-gaia-maker/SUMMARY.md:4`（Bevy 0.15 + rand 0.9 + rayon + rmp-serde/zstd）、`:33`（RON 静默忽略冗余）。
- 确定性核心：`reports/06-rim-rs/SUMMARY.md:4, 82-89`；`reports/06-rim-rs/ESSENCE.md:5`（引擎无关核心）、`:69-74`（自写 4 叉堆 A*、每次分配 area Node）、`:77-82`（12×12 region + portal + flood）、`:117-123`（最小存档、派生重建、指纹）、`:125-131`（计数器式 RNG）；`reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md:621-630, 674, 754`（Bevy 只做壳、无 Event 体系、无模拟并行）。
- 寻路/流场：`reports/12-mindustry/ESSENCE.md:73-78`（流场 12 ms/完成副本）、`:81-86`（HPA* cluster=12、raycast、主线程读/寻路线程写 TODO）；`reports/12-mindustry/SUMMARY.md:59`（EntityGroup Seq+QuadTree+IntMap）；`reports/13-widelands/ESSENCE.md:71-74`（节点内嵌 cycle/cookie/多源 A*）、`:127`（40 B/节点约 10 MB）、`:138-141`（六边形坡度代价、Pathfield 池、kPathfinding 锁）；`reports/16-veloren/ESSENCE.md:58-64`（两级导航）、`:131-137`（`Astar::poll` 预算分档）、`:149-153`（SlowJobPool）；`reports/14-space-station-14/ESSENCE.md:55-56`（256 请求/3 ms、15 TPS/3 ms、只并行独立段）；`reports/09-goblin-camp/ESSENCE.md:52-58`（CacheTile、TCODPath 线程上限 12、超限阻塞）、`:108-113`（共享 flow 场）；`reports/19-citybound/ESSENCE.md:44-49`（landmark 路由）、`:22`（thread_rng 生成 ID）。
- 存档/随机/数据：`reports/20-powder-toy/ESSENCE.md:78-79, 105-106`（Snapshot 含 RngState、Hash 覆盖不全、异步 FFT）；`reports/22-sands-of-rust/ESSENCE.md:19, 77`（GPU 仅视觉物理层、世界格与像素分离）；`reports/23-thrive/ESSENCE.md:33-37`（CommandBuffer + 删除队列）、`:7-9`（双时钟）；`reports/16-veloren/SUMMARY.md:27`（未加载 NPC 不常驻 ECS）；`reports/14-space-station-14/SUMMARY.md:11-27, 393`（定向事件 + 分发表；查询字典枚举 TODO）。

### 14.3 置信度与未验证清单（汇总）

- **高置信**：所有 crate 的版本/日期/许可证/下载/MSRV（crates.io API 原始 JSON 已存）；bevy_ecs 0.20 的 Message/Event、Entity 布局、MultiThreadedExecutor 说明（README/源码原文）；hecs/pathfinding/slotmap 的实现细节（本地 clone 实读）；Rust std 超越函数“非确定”声明（官方文档原文）；Cargo profile/workspace 规则（官方文档原文）；bincode 墓碑文字（docs.rs 原文）；rand 可复现性政策（Rand Book 原文）。
- **中置信（推断）**：noise-rs 的梯度噪声不含超越函数（未逐模块核对）；B-04 的 `step` ≤20 ns、B-05 的 8 线程加速比 ≥3×、B-07 的 ≤5 ns 为工程目标 [推断]；`overflow-checks=true` 对基准影响 <2% [待验证]。
- **未验证**：fastnoise2 跨 SIMD 档逐位一致性；bevy 0.20.1 各 feature 名；wasm 单线程下分帧流场预算；zstd/lz4 存档峰值；国内 rustup 镜像可用性；noise 0.9.0 修改器实现细节。

