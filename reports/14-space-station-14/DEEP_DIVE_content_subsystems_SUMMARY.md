# 14-space-station-14 内容子系统深挖摘要

主文：`DEEP_DIVE_content_subsystems.md` + `DEEP_DIVE_content_subsystems_part2.md`（commit `e283f8c`，锚点相对 `repos/14-space-station-14/`）。

## 10 条核心发现

1. 大气=11 阶段跨帧状态机：15 TPS、3ms 预算、每 30 对象查时钟、`Queue` 游标续跑（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-821`）。
2. LINDA 先 `Archive` 再 `Share`（`delta=(m1-m2)/(邻数+1)`）保证顺序无关；4 周期平均、16 周期解散兴奋组；`Archive` 占 LINDA 约 1/5 耗时（`AtmosphereSystem.LINDA.cs:117-126,215-321`）。
3. Monstermos：200/2000 上限 BFS + O(n log n) 快路径 + O(n²) 兜底；太空触发两遍泛洪失压，`SpacingEscapeRatio=0.15`（`AtmosphereSystem.Monstermos.cs:29-371,373-574`）。
4. 化学：`ReactionPrototype` 按反应物建 `FrozenDictionary` 双索引，`UpdateChemicals` 统一入口（反应→溢出→事件→Dirty），最多 20 轮；`Solution` 用 `List`+`RemoveSwap`+`FixedPoint2`（`ChemicalReactionSystem.cs:26,56-79`；`SharedSolutionContainerSystem.cs:403-427`）。
5. 代谢：每 1s、最多 3 种试剂、`PredictedRandom(tick, entity, owner)` 洗牌，效果/条件数据驱动（`MetabolizerSystem.cs:154-298`；`MetabolizerComponent.cs:27,96`）。
6. 电力：`GenIdStorage<NodeId(Index,Generation)>` O(1)；电池为跨层唯一边，按高度分层并行（Saltern 1477/11/2/2/3）；按 `supplyRatio` 比例限电 + 斜坡爬升（`PowerState.cs:26-43,84-332`；`BatteryRampPegSolver.cs:37-74,96-293`）。
7. 拓扑与数值分离：`NodeGroupSystem` 脏队列+世代号+flood fill，旧组 `AfterRemake` 迁移数据（管道 `DivideInto`）；`PauseUpdating` 单 bool 不可重入（`NodeGroupSystem.cs:56,160-287`）。
8. 伤害四事件（Before/DamageModify/DamageDealt/DamageChanged）；器官=实体容器，事件由 `BodyRelayedEvent` 中继；血液=`Solution`；本快照无手术系统（`DamageableSystem.Events.cs:251-305`；`BodySystem.Relay.cs:23-88`；`BloodstreamSystem.cs:46-97`）。
9. 预测回滚：`Dirty` 收集被改组件，`ResetPredictedEntities` 删预测实体+按最后确认状态 `ComponentHandleState` 回滚，`PredictTicks` 重放未确认输入（`ClientGameStateManager.cs:637-862`；`EntityManager.cs:436-475`）。
10. PVS：16 瓦片区块、视野 25/32.5、预算 50/200/250/75、20 tick 脏缓冲、ZSTD 3；`[AutoGenerateComponentState]` 源生成状态代码（`PvsSystem.cs:47,321-380`；`CVars.cs:287-348`；`ComponentNetworkGenerator.cs:18-22`）。

## 迁移要点（5）

- 重模拟统一“活跃集合+慢频+毫秒预算+跨帧游标”，勿混用全量轮询（Barotrauma/Bloodstream/Respirator/PowerNet 查询为反例）。
- 瓦片用 SoA 值数组+归档双缓冲替代 class 与 `Dictionary`。
- 反应/效果走原型+条件数组+参与者索引；数值求解器留代码。
- 拓扑重建与每 tick 求解分离，旧组 `AfterRemake` 迁移状态。
- 脏标记+最后确认快照同时服务存档增量、回放、时间倒流；随机绑定确定性种子。

## 字数与验证

中文约 1.8 万字（主文 11,812 + part2 6,214），精读核心文件 30 个；Agent Notes 2 篇（`notes_probe/implemented/architecture/2026-12-17-*.md`），tree/format 校验均 `ok`。未精读清单见 part2 PART 11。
