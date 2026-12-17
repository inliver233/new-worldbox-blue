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

1. **模拟内核用不用 ECS？（对应 SHARED_CONTEXT Q1）** 不用 `bevy_ecs` 做内核数据库。理由不是“ECS 慢”，而是三条硬约束同时成立：① 确定性要求全序裁决（`OrderKey` 唯一排序，12 §3），而 `bevy_ecs` 的 `MultiThreadedExecutor` 明确允许系统在与当前运行系统冲突时“乱序”执行（`bevy_ecs` `schedule.rs` 0.20 主干的 `ScheduleBuildSettings::shuffle_seed` 文档），archetype 迭代顺序也不按稳定 ID；② 存档需要“按段/按列/冷热分页”的字节布局（12 §6 的 19 个段），ECS 组件列没有统一的序列化与版本迁移路径（16-veloren 的避坑即“ECS 组件没有统一序列化路径”，见 `reports/16-veloren/SUMMARY.md:467`）；③ 内核 crate 若依赖 `bevy_ecs 0.20.x`，就被绑上 Bevy 的 ~4 个月一版的破坏性节奏与 MSRV 抬升（0.20.1 的 `bevy_ecs` 依赖 `bevy_tasks`/`bevy_platform`/`bevy_utils`/`bevy_ptr`/`bevy_ecs_macros` 全部同版本号同步）。若将来确实需要 ECS 的“组件组合”表达力，首选 **hecs 0.11.4**（库而非框架、`no_std`、依赖仅 `hashbrown`+`foldhash`+`spin`+可选 `serde`、2026-12-14 仍活跃），并且只用于“具名个体/在场实体”子域，裁决仍按稳定 ID 排序。
2. **Bevy 版本？** 2026-12-17 最新稳定是 **0.20.1（2026-10-28）**，不是 0.18；0.20 的 `bevy_ecs` 已把“缓冲事件”改名为 `Message`（`MessageWriter`/`MessageReader`，`#[derive(Message)]`），`Event` 专指 `Observer` 的即时触发事件（`crates/bevy_ecs/README.md` 与本目录 `pages/bevy_ecs_event_mod.rs`）。`bevy_render`/`bevy_sprite` 0.20-dev 的 Cargo.toml 仍直接依赖 `bevy_ecs`、`bevy_app`、`bevy_asset`、`bevy_image`、`bevy_camera` 等，且 0.20 新增/拆分了 `bevy_camera`、`bevy_material`、`bevy_shape` 等子 crate——**“wb_render 只依赖 bevy_render/bevy_sprite/bevy_asset 等渲染子 crate”可以保留为“视图层内部不直接依赖 bevy 总门面”的约定，但不能理解成不传递依赖 bevy_ecs/bevy_app**；禁止依赖 Bevy 的边界应写成 `wb_core/wb_data/wb_path/wb_world/wb_sim/wb_save/wb_headless` 六个 crate。
3. **bincode 还能用吗？** 不能。bincode 3.0.0（2025-12-16）是维护者因骚扰事件发布的“墓碑版”，docs.rs 原文：“as its final release is being published containing only this README, as well as a lib.rs containing only a compiler error”；文档同时给出替代建议：`wincode`（bincode 兼容）、`postcard`（气质相近）、`rkyv`（零拷贝）。blueprint 12 §6 的自定义二进制容器方向不受影响，但任何示例/依赖里的 `bincode` 必须删除。
4. **“后台切片”能不能开线程？** 不能另开线程写世界（13 §2“模拟独占一个线程”与 09 §6“超过 1 ms 的切片放后台”存在措辞冲突，见 baseline review C-06）。外部证据支持“**同线程跨帧状态机**”：14-space-station-14 的大气系统以 15 TPS、每帧 3 ms 预算跑可续状态机（`reports/14-space-station-14/ESSENCE.md:55`），寻路每 tick 256 请求、3 ms 预算（同处）；12-mindustry 的流场用独立低优先级线程 + 12 ms 预算 + `completeWeights` 完成副本发布（`reports/12-mindustry/ESSENCE.md:73-77`），但同一份报告也记录其 `fields`“主线程读、寻路线程写”的危险用法（`:86`）。结论：**“切片”一律是同一模拟线程内的分帧状态机；rayon 只能用于“只读输入→分区/双缓冲写”的阶段 2/3/4。**
5. **浮点确定性怎么办？** Rust `std` 的 `f32`/`f64` 文档对 `sin`、`cos`、`tan`、`exp`、`ln`、`powf`、`atan2`、`hypot` 等逐项标注 “**Unspecified precision** — The precision of this function is non-deterministic. This means it varies by platform, Rust version, and can even differ within the same execution from one invocation to the next”，且 NaN 位模式“not guaranteed to be portable or even fully deterministic”。所以 02 §5“裁决用整数/定点”必须扩展为“**生成期的噪声/气候/生态公式也不得依赖 std 超越函数**”：要么查表（定点 Q16.16 + 整数插值），要么显式调用 `libm` 0.2.16 并钉死版本，并在 CI 加跨平台向量测试。

---
