# ext-research-sim-foundations 摘要（2026-12-17）

- 主题：Rust 模拟内核（不依赖引擎）+ Bevy 视图层的基础件选型；服务蓝图 02/09/12/13/14 与 `prototype/sim-core`。
- 证据：crates.io API 94 个 crate、docs.rs/GitHub/Rust 官方文档抓取（存 `web_refs/ext-sim-foundations/`，索引 `INDEX.md`）；只读克隆 hecs、pathfinding、slotmap 源码（`repos/ext-sim/`）；对照 11 份项目报告。

## 结论
1. **模拟内核维持“显式 SoA + 稳定 u64 ID + 槽位表”，不用 ECS 当数据库**；`wb_sim` 不引入 `bevy_ecs`（版本与 Bevy 同步、`MultiThreadedExecutor` 可乱序、组件列无统一序列化）。若将来必须 ECS，只用 hecs 0.11.4（活跃、no_std、库非框架）；shipyard 0.11.5 次之；legion 0.4.0 停更（2021）不用。
2. **Bevy 最新稳定是 0.20.1（2026-10-28）**，不是草案的 0.18（0.18.1/0.19.0/0.20.0 分别为 2026-03-04/06-19/10-08）；bevy 0.20.1 MSRV 1.97.1，bevy_ecs 1.95.0；Rust stable 1.100.1（2026-11-27）。0.20 把缓冲事件改名 `Message`（`MessageWriter/MessageReader`），`Event` 只给 `Observer`；`bevy_render/bevy_sprite` 传递依赖 bevy_ecs/bevy_app 等（0.20 新拆 bevy_camera/bevy_material/bevy_shape），禁止依赖 Bevy 的边界应是 6 个内核 crate。
3. **并行**：独占模拟线程（std::thread）+ rayon 1.12.0 只用于阶段 2 双缓冲与阶段 3/4 只读→分区缓冲；命令/快照用 crossbeam-channel 0.5.17；bevy_tasks 不进内核。“后台切片”统一为同线程跨帧状态机（SS14 模式），不另开线程写世界（回应 C-06）。
4. **寻路**：热路径自研（预算 A*、反向 Dijkstra 流场、32×32 分区粗图 + portal，按 09）；pathfinding 4.17.0 仅 dev 对拍（无预算/无 Unknown/按调用分配 FxIndexMap+BinaryHeap）+ `kuhn_munkres`；不采用 hierarchical_pathfinding（停更 2024-01）、JPS crate、Bevy 流场插件。
5. **空间索引**：自研 8×8 CSR + delta/gone 覆盖层为主；rstar 0.14.0 仅作可选二级索引（非均匀大对象）；kiddo 6.4.0/grid 只作工具；spatial 1.0.1（维护弱）、bvh 0.13.0（3D）、quadtree 不采用。
6. **噪声/几何**：noise 0.9.0 仅生成期并钉版本；Voronoi/Delaunay 首选 spade 2.15.1，备选 delaunator 1.1.0 + voronoice 0.2.0；fast_poisson 1.0.2 可选；fastnoise2 0.4.0 需 C++17/CMake（Windows 须 ClangCL）暂不纳入。
7. **随机与浮点**：保留自研 SplitMix64 无状态流，内核不依赖 rand（最新 0.10.5；Rand Book 明示 SmallRng/StdRng non-portable，minor 可改值）；需 PRNG 时用 rand_pcg 0.10.3 或 rand_chacha 0.10.0。Rust std 的 sin/cos/exp/powf 等文档声明精度非确定 → 裁决与生成期一律查表/定点或 libm 0.2.16，禁 `-C target-cpu=native`，禁并行浮点归约（回应 C-02）。
8. **存档**：禁用 bincode（3.0.0 为墓碑版，2025-12-16；最后可用 2.0.1）；保留自研 19 段容器；可选 serde 1.0.230 + postcard 1.2.0（稳定线）；zstd 0.14.5 / lz4_flex 0.14.2；blake3 1.8.9；rmp-serde/bitcode/wincode/rkyv 列备选；savefile/speedy 不用。
9. **数据结构/物理**：slotmap 1.1.1（可选）、smallvec 1.16.6（勿用 2.0 rc）、arrayvec 0.7.9、fixedbitset 0.5.9、indexmap 2.15.0、rustc-hash 2.1.5；禁 ahash/RandomState 进顺序敏感处。**rapier2d 0.36.1/parry2d 0.31.1 不进内核**（enhanced-determinism 需 libm+scalar+indexmap，与定点裁决/八阶段/段表不匹配）。
10. **基准/测试/工具链**：criterion 0.8.2 + divan 0.1.21、proptest 1.12.0、insta 1.49.0、loom 仅小型并发原语；profile 模板（resolver=3、lto=thin、codegen-units=1、发布保留 overflow-checks 于 wb_core、tests 忽略 panic 设置故日常 release 保留 unwind）；wasm32-unknown-unknown 上 rayon 自动退化单线程；Windows 用 rustup-init/MSVC + VS Build Tools。

## 给蓝图的修改建议
`SF-01…SF-22`：P0 必改：SF-01（Bevy 0.20.1 + Message/Event）、SF-03（ECS 被否路线最强论据与重访条件）、SF-05（后台切片=同线程跨帧）、SF-07（pathfinding 仅 dev）、SF-11（弃 bincode）、SF-12（rand 政策与自研流）、SF-13（浮点非确定+生成期）、SF-20（profile/panic 陷阱）。其余见正文 §12。

## 原型最小基准（§11）
B-01 网格/CA 吞吐、B-02 空间桶、B-03 局部 A*、B-03b 分层粒度 12/16/32、B-04 流场、B-05 并行扩展、B-06 存档往返、B-07 RNG、B-07b 噪声/生成、B-08 分配/内存；每项含负载、指标、通过线、工具与 JSON 约定。

## 开放问题 / 未验证
hecs 子域触发阈值；fastnoise2 跨 SIMD 档一致性；Bevy 0.20.1 feature/2D-UI API 名（交渲染专题）；wasm 单线程分帧流场预算；zstd/lz4 存档峰值；overflow-checks 对基准影响；noise 0.9 修改器是否含超越函数；C-02 量化格式需 04/05 统一。建议入 INBOX 的 5 条跨领域发现见 §13.10。
