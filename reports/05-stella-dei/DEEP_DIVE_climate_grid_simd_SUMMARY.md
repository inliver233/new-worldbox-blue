# DEEP_DIVE_climate_grid_simd 摘要与十条核心发现

- **配套文档**：主文 `DEEP_DIVE_climate_grid_simd.md`（§0 概览、§1 网格、§2 气候链）+ `_part2.md`（§3 SoA/SIMD/Arena/双缓冲、§4 Job 线程池与并发）+ `_part3.md`（§5 兔子 FSM/植被/CO₂、§6 渲染与 OpenCL、§7 字段表/迁移/避坑）。三份合计约 1.67 万汉字符（6940 + 4329 + 5412），基于 commit `006940ad`；所有 `路径:行号` 锚点已程序校验存在，数值估算标 **[推导]**，静态推理标 **[推断]**，未运行游戏。
- **覆盖**：icosphere 细分/边哈希/八分域/最近点；热容-传导-日照-辐射温室-Tetens comptime LUT-沸腾/蒸发-径流 `sendWater`-降水-风-植被/CO₂ 逐个公式拆解（含量纲与稳定性）；SoA+alignedAlloc+`@Vector`+Arena+双缓冲；`EventLoop/Job` 分块并行、写-写竞争表、锁与死锁路径；兔子三态 FSM、生态耦合表；三平面/视差/Bloom/大气散射/5 种数据视图；OpenCL 死代码逐条差异；字段表、自研 WorldBox-like 迁移蓝图与 23 条避坑。

## 十条核心发现

1. **网格**：细分网格 V=10·4ⁿ+2、F=20·4ⁿ（n=7 为 163,842 点 / 327,680 面）；边中点归一化投影去重；`[6]u32` 邻接实际用自指哨兵（注释 0xFFFFFFFF 已过时），12 个原始顶点只有 5 个邻居，`Direction` 槽序无几何意义；每帧全量上传约 8.5 MB、8 卦限无剔除；`getNearestPointTo` 为 O(N) 暴力且每兔每 tick 调用。
2. **两套时钟**：物理 `dt` 取含 33 ms 睡眠的循环周期（`main.zig:230-238`），`gameTime` 却用 simulate 计算耗时×timeScale（`play.zig:693-696`）；`timeScale` 可调到 2×10⁸，温度/水/生命各有 `dt<21600`、`dt<15000`、`timeScale<1e5` 不同阈值。
3. **温室项量纲错 10⁹**：`h2o/co2` 面密度未把 10⁹ kg 换成 kg，温室仅约 2 W/m²（<0.5% E），模型退化为裸黑体（平衡 283.4 K）；若补上换算会被 `min(0.9E)` 截断成约 504 K。开局温度被 `play.zig:221` 硬设 293.15 K。
4. **热传导近乎无效且不守恒**：热容混合按 `waterLevel/2e6`、热导率按 `waterLevel/2`，尺度差 10⁶；单 tick 传热比例仅 4.2×10⁻⁷（弛豫需 ~3.9×10⁵ tick）；扣自身温降误用邻居热容，水陆边界能量不守恒。
5. **水循环三处量纲/数值事故**：沸腾通量少除 10⁹ → 超过 373 K 一格瞬间清空；蒸发无速率限制、一步到饱和，RH=1 又满足 >0.95 降水阈 → 同 tick"蒸发→降雨"自锁；SIMD 循环漏分块尾部（n=7 最后 2 点）、2~3 核机器分块起点不对齐会触发 `@alignCast`。
6. **风与水汽脱钩**：气压梯度力被 `if(false)` 关闭，科里奥利只给 x 加恒加速度（平衡约 49 km/h），水汽固定每 tick 把旧水汽的 1/4 推给"最右邻居"，与风速/方向无关；Wind 视图 y 分量被 `kmPerWaterMass` 二次缩放≈0（`terrain.vs:30` + `terrain.fs:146`）。
7. **CO₂/O₂"闭环"仅名义存在**：满植被耗尽 CO₂ 约需 2×10¹⁰ tick（≈21 年真实时间）；O₂ 无消耗方（兔子不呼吸）；均匀植被在日/夜净衰减约 0.5%/tick 难以自持（依赖手动播种）。
8. **双缓冲只保护一半**：仅保证渲染/下一阶段读到完整旧快照；同代跨块散射仍竞争：`newTemp[邻居]`、`newWaterMass[target]`（覆盖写可吞水）、`newWaterVaporMass[rightmostNeighbour]`、`vegetation[neighbour]`、全局 CO₂/O₂、`heatCapacityCache` 读旧值。
9. **死锁与实体缺陷**：`lifeformsLock` 在 `aiStep` 妊娠生产时重入（`planet.zig:1570 → life.zig:200 → planet.zig:1632`）自死锁；单核时 `updateLoop` 占满唯一 worker 使分块永不执行；`orderedRemove` 跳过后继；扩容后外层切片悬空；渲染线程无锁遍历 `lifeforms`。
10. **OpenCL 已腐烂**：`simulation.cl` 有 `int temp` 截断、`waterLevel=0`、无温室、参数结构体失配、`signbit` 反向、工作项数误算；渲染侧大气每像素约 200 次 `exp`、地表距离硬编码 500、视差误用 `lightDir`、uniform 每次字符串查找。

**迁移结论**：值得抄的是"测地 icosphere + SoA 对齐切片 + comptime LUT + 数据视图/单点调试面板 + Arena 一次性分配"这一骨架；气候公式必须统一 SI 量纲、改守恒通量形式与速率限制，并行改为 owner-computes 双缓冲 + 固定任务槽 + 稳定 ID 实体池，OpenCL 与现状渲染细节不要照搬。
