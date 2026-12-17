# Agent Note: 原型移植前必须先过“并发—生命周期—单位”缺陷审查清单

Status: implemented

## Problem

Stella Dei 的核心逻辑可读、公式完整，但它是单人实验原型：并行模拟靠双缓冲却仍有跨块共享写，实体列表在持锁遍历中被修改，物理量混用“质量单位”与“水深”阈值，测试只剩一个无法编译的 `test` 块。如果照着代码逐行搬进自研项目，这些缺陷会以“偶发死锁 / 回放不一致 / 兔子一沾水就死”的形式在联调期才暴露。需要一份从真实证据提炼、可在移植评审时逐项打勾的审查清单。

## Decision

自研移植任何 Stella Dei 机制之前，**must** 按下表逐项核验并给出结论；表中每项均记录证据锚点、触发条件与修正方向：

| # | 缺陷/风险 | 证据锚点 | 触发条件 | 审查动作 |
|---|---|---|---|---|
| 1 | 分块并行对共享 `new*` 数组跨块读-改-写 | `src/simulation/planet.zig:791, 1165, 1373, 1434` | 线程数 ≥2，邻居/目标落在其他分块（几乎每 tick） | 改为每块私有累加器 + 归约，或 owner-computes |
| 2 | 模拟线程与渲染线程无锁共享 `Planet` 数组 | `src/simulation/planet.zig:468-470, 538-577`；`src/states/play.zig:593-602` | 每帧 `upload`/逐兔绘制与 `simulate`/`aiStep` 并发 | 双缓冲或按帧快照；生产者-消费者屏障 |
| 3 | 持 `lifeformsLock` 调用 `aiStep`，生育时 `addLifeform` 再次加锁 | `src/simulation/planet.zig:1570-1578, 1631-1636`；`src/simulation/life.zig:199-202` | 任意兔子完成妊娠且未触发 1/6 死亡 | `aiStep` 返回待添加列表，外层统一 append；或可重入/无锁队列 |
| 4 | 遍历中 `orderedRemove` + 扩容导致 `self` 悬挂 | `src/simulation/life.zig:199-205, 219-230`；`src/simulation/planet.zig:1572-1577` | 一次 tick 内有出生或死亡 | 稳定 ID + 槽位池 + 延迟删除；不要依赖 `if (i >= len) break` |
| 5 | 全网格 O(N) 最近点/拾取 | `src/simulation/planet.zig:667-679`；`src/simulation/life.zig:73`；`src/states/play.zig:268, 291, 826-835` | 每兔每 tick、每帧相机、每次鼠标移动 | 球面网格哈希/四叉树；实体按所在格索引反查 |
| 6 | 任务池自等待 + 每帧堆分配 `Job` | `src/loop.zig:64-65, 81-87`；`src/main.zig:368-376`；`src/simulation/planet.zig:1471-1487` | 每个模拟阶段提交与线程数等量的任务 | 固定缓冲任务池；主循环线程不要占用 worker 再等待 |
| 7 | 质量单位与水深混用 | `src/simulation/life.zig:83`（`waterMass > 1`，≈0.52mm [推导]）vs `src/simulation/planet.zig:1430`（`>= 1_000_000`，≈520m [推导]） | 兔子踏入任何液态水膜 | 统一以 km/mm 水深表达阈值；提供 `waterDepth(i)` 辅助函数 |
| 8 | 单位混比导致死分支 | `src/simulation/planet.zig:1531`（秒 `dt` 对 `365 * ns_per_day`） | 地质分支永远不成立 | 统一用 `std.time.ns_per_s` 或统一游戏秒 |
| 9 | 存档路径写死、无读档、无实体 | `src/states/play.zig:1073-1137`；`src/states/main_menu.zig:189-193` | 玩家尝试 Load 或重启恢复 | 参数化存档槽、格式版本迁移、实体与派生场完整序列化、原子快照 |
| 10 | 模拟层内嵌 OpenGL | `src/simulation/planet.zig:243-248, 381-397, 508-614` | 想把模拟跑在无头/测试/服务器 | 拆出纯数据核；GPU 上传由渲染适配器读取切片 |
| 11 | 测试失效 | `src/main.zig:398-404` 与 `src/main.zig:52` 签名不符 | `zig build test` | 建立最小无头模拟测试：固定 seed、固定 dt、断言守恒与快照 |
| 12 | 资源未释放 | `src/states/play.zig:1139-1143`；`src/renderer.zig:243-246`；`src/utils.zig:197-200` | 多次状态切换（主菜单↔游戏） | 资源所有权表 + deinit 断言/泄漏检测 |
| 13 | OpenCL 内核与 CPU 实现分叉 | `src/simulation/simulation.cl:7-15, 35-38, 75-84`；`src/simulation/planet.zig:681-690, 811-825` | 启用 `USE_OPENCL` 或非 Windows | 同源生成或共享公式表；不启用则删除死代码 |
| 14 | 工具 UI 复用键、点击穿透 | `src/states/play.zig:981-983, 616-653`；`src/ui.zig:40-42, 74-76` | 点面板上的按钮/区域时仍执行当前工具 | 唯一控件 ID；输入消费与层级；面板区域屏蔽工具 |

审查流程（process）：

- 每次引入一个机制，**must** 在同一次改动里补齐：无头测试（固定 seed + 固定 dt 的 N 步快照）、锚点登记、上表对应项的勾选结论。
- 结论写入 Agent Note 或报告「避坑」章节，不许只留在聊天里。
- 回放一致性作为验收项：同一 seed、同一输入序列跑两遍，温度/水量/植被数组逐元素相等。

## Alternatives considered

- **“先照搬，跑起来再修”**——最快能见到效果，最强论据是原型本来就不追求确定性。但缺陷 1/2/3 会污染架构（线程边界与锁设计），后期修复等于重写；且单位错误会直接误导玩法数值，故不选。
- **只做代码评审不写清单**——成本最低。最强论据是评审已能发现明显问题。但 Stella Dei 的多数问题需要跨文件对照（如 0.52mm 与 520m 的阈值差异、锁的重入路径）才看得出来，一次性评审易漏，故采用可逐项打勾的清单。
- **换成现成引擎的并发模型（如 ECS 调度器）**——能省去自研任务池风险。最强论据是成熟引擎已处理调度与确定性问题。但本项目仍要用 Zig/自研数据层验证迁移模式，且先要看清 Stella Dei 缺陷边界才能评估替换收益，故暂不选。

## Consequences

- **收益**：把“哪里能抄、哪里必须改”固化成 14 条可核对动作，后续专题/自研落地无需重新通读 1654 行 `planet.zig` 即可避坑；单位换算规则（1 单位≈0.52mm）也直接进入术语表。
- **代价与已知上限**：清单基于静态阅读，未运行复现（见 `reports/05-stella-dei/REPORT.md` 第 14 章）；其中死锁、测试无法编译等为 [推断]，若实际仓库能编译/运行需回填结论。平台/线程模型变化（如改用 WASM 单线程）时第 1/2/6 项需重评。
- **重访信号**：自研项目启用多线程模拟、实体数量超过数百、或需要回放/多人时，**must** 回到本清单并把“未验证”升级为实测数据。

## Verification

- 所列锚点均可在 `repos/05-stella-dei/` 下按行号直接核对；推导过程见 `reports/05-stella-dei/REPORT.md` 第 4.2、8、12 章与 `reports/05-stella-dei/APPENDIX.md` B 节。
- 关联笔记：[测地行星核心](../architecture/2026-12-17-geodesic-icosphere-planet-core.md)、[气候生态闭环](../feature/2026-12-17-planet-climate-ecology-loop.md)、[被否的分块并行方案](../../rejected/architecture/2026-12-17-chunk-parallel-shared-buffer.md)。
