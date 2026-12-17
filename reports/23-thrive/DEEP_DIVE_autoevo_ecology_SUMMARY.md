# Thrive Auto-Evo 深挖摘要

正文：`DEEP_DIVE_autoevo_ecology.md`（§0–§6）+ `_part2.md`（§7–§12），约 2.2 万中文字，锚点见正文。

1. **运行**：`AutoEvoRun` 后台跑固定步骤队列（串行建 Miche→并发突变/迁移→算人口→登记新种→玩家钳制→清理），`FullSpeed` 并发≤1000；`EditorBase.OnEditorReady` 先归一化外部效果再应用结果。
2. **Miche**：每 Patch 动态压力树，硬门槛剪枝+比值相对分路径累加选叶；只读深拷贝树供迁移 dry-run。
3. **人口**：叶能量按相对分份额分配，人口=能量/个体成本；<5 或无叶且非玩家清零；`StrictNicheCompetition` 把得分平方。
4. **突变**：MP=100×难度倍率，沿压力树定向生成、整栈剪枝、每叶留 5 个；同阶段最佳突变体就地写回父种（Gen+1），跨阶段才建新种并继承人口。
5. **捕食/环境**：解析评分管线，能量=猎物人口×目标因子×0.1，禁循环捕食；16 个世界效果仅在进编辑器 50Myr 时间跳时改 `Biome`。
6. **双账本**：`SpeciesInPatch`（模拟）与 `gameplayPopulations`（表现）分离；外部效果合并为增量，`PlayerAutoEvoStrength`（0.7–0.9）钳制玩家变化；应用后丢弃表现人口再重建。
7. **随机**：默认 `runSeed` 随机、`CalculatePopulation` 未设种子、`MichePopulation.random` 未用、`NitrogenControl` 域未引用，整体不可复现。
8. **ECS**：Arch 只载局内实体；`ThriveWorld` 锁式组件注册；`WorldSimulation` 逻辑步长≤0.2s，处理期禁即时增删实体（`CommandBuffer`/销毁队列/`Invoke`）；Auto-Evo 纯对象不进 ECS；多线程用生成时间表（2 线程、40 次 `SignalAndWait`），为其预留 1 线程；物理 5 档降速。
9. **数据驱动**：化合物/器官/群系/过程/膜/难度为 JSON；树形/权重/公式/策略/常量硬编码（`auto-evo_parameters.json` 仅 3 字段）。
10. **坑**：`ReproductionCompoundPressure:196` 疑似乘错对象；`Miche.GetHashCode` 含可变 `Occupant`；`SimulationCache` 用 `ulong` 拼哈希（作者承认位重叠）；块能量口径不一致；预测 `Stop` 主线程 `Sleep` 忙等。移植保留"硬门槛+能量份额+定向突变剪枝+延迟外部效果"，简化 trait/资源/压力并全量种子化。
