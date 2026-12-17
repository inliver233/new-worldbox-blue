# ext-research-sim-foundations 摘要（2026-12-17）

范围：Rust 模拟内核基础件 + Bevy 视图层选型（蓝图 02/09/12/13/14）。证据见 `web_refs/ext-sim-foundations/INDEX.md`。

## 结论
1. 内核保持显式 SoA + 稳定 u64 ID + 槽位表，不用 ECS 当数据库，不引 bevy_ecs；必须 ECS 只用 hecs 0.11.4，shipyard 次之，legion 停更。
2. Bevy 最新 0.20.1（2026-10-28），非草案 0.18；Rust 1.100.1；0.20 缓冲事件改名 Message；bevy_render/sprite 传递依赖 bevy_ecs 等，禁 Bevy 边界为 6 个内核 crate。
3. 并行：独占模拟线程 + rayon 1.12.0 仅用于阶段 2/3/4；crossbeam-channel 传命令快照；bevy_tasks 不进内核；“后台切片”=同线程跨帧状态机（C-06）。
4. 寻路：热路径自研（预算 A*、反向 Dijkstra 流场、32×32 分区粗图）；pathfinding 4.17.0 仅 dev 对拍 + kuhn_munkres。
5. 空间索引：自研 8×8 CSR；rstar 仅可选二级索引；spatial/bvh/quadtree 不用。
6. 噪声/几何：noise 0.9.0 仅生成期钉版本；Voronoi 首选 spade 2.15.1；fastnoise2 需 C++/CMake 暂不纳入。
7. 随机/浮点：保留自研 SplitMix64 流，不依赖 rand（最新 0.10.5；SmallRng/StdRng non-portable）；需要时用 rand_pcg 0.10.3/rand_chacha 0.10.0。std 的 sin/cos/exp/powf 精度非确定 → 查表/定点或 libm 0.2.16，禁 target-cpu=native，禁并行浮点归约（C-02）。
8. 存档：禁 bincode（3.0.0 墓碑版）；保留自研 19 段容器；可选 serde + postcard 1.2.0；zstd 0.14.5 或 lz4_flex 0.14.2；blake3 1.8.9。
9. 数据结构：slotmap 1.1.1、smallvec 1.16.6（勿用 2.0 rc）、arrayvec 0.7.9、fixedbitset 0.5.9、indexmap 2.15.0、rustc-hash 2.1.5；禁 ahash 进顺序敏感处；rapier2d/parry2d 不进内核。
10. 测试/构建：criterion 0.8.2 + divan、proptest 1.12.0、insta 1.49.0；resolver=3、lto=thin、codegen-units=1、wb_core 保留 overflow-checks、release 保留 unwind；wasm 上 rayon 自动单线程。

## 建议/基准
SF-01…SF-22（§12，P0：01/03/05/07/11/12/13/20）；基准 B-01…B-08（§11）。

## 开放问题
hecs 触发阈值；fastnoise2 跨 SIMD；Bevy 0.20 UI API（交渲染）；wasm 流场；C-02 量化格式。跨领域发现见 §13.10。
