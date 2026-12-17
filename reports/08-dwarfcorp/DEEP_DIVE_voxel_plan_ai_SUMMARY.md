# DEEP_DIVE_voxel_plan_ai 摘要

范围：DwarfCorp 体素地形、任务/行为/规划服务、个体 AI、寻路、液体/温度/区域/经济。先纠偏：仓库无 VoxelPlan、VoxelIcon、VoxelChunkManager、Pathfinder、"Plan" 类；对应真实符号为 DesignationSet、Library.RenderVoxelIcons、ChunkManager、AStarPlanner+CreatureMovement、PlanAct/PlanService。正文约 1.33 万中文字、9 节、24 条锚点避坑表。

## 10 条核心发现

1. 存储：16³ chunk、5 条 byte[4096] SoA（类型/草/贴花/液体/斜坡+3 标志）+ 逐层计数与 SliceCache，约 20.3KB/chunk；VoxelHandle.cs:26-72 负坐标移位取模存 off-by-one 隐患 [推断]。
2. 重建：改体素→OnTypeSet→按 Y 层失效→ChunkManager 队列→后台线程 Rebuild→切片缓存；但 ChunkRenderer.cs:107-132 同帧比较使 Visible 永真，MaxLiveChunks=10 的 LRU 驱逐实际失效；后台线程直调 GraphicsDevice。
3. 液体：WaterManager 0–8 级 CA，蒸发 1%、下落/填平/横向扩散 (int)(level*rate)、水+熔岩→Stone；AutoScaleThread 0.05s 预算自适应；与主线程无锁共享 VoxelData。
4. 任务：Task 用 Name 字符串作身份，TaskManager.AddTask 按名去重并覆盖优先级；OnVoxelChanged 遍历全部任务；匈牙利最优分配是死代码；SequentialTask 用 GUID 名，FleeEntityTask 名叫 "Kill Entity"。
5. 行为树：Act 以 IEnumerator<Status> + Select/Sequence/Parallel/Repeat/Condition/Domain/Wrap 组合；Domain 失败分支缺 break；Blackboard 无类型约束。
6. 规划服务：PlanService 2 线程 + PlanSubscriber + 500ms 阻塞 WaitFor；AStarPlanner 平方距离启发式×[1,3) 随机权重、MaxExpansions=10000、每 10 次扩展查 cancel；无用 OctTreeNode、逆向搜索被 use_inverse=false 写死；PlanAct 单元素 Weights + MaxTimeouts=4 可越界、9999s 超时，重试基本失效。
7. 寻路：CreatureMovement.Actions 表（Walk/Swim/Jump/Climb/Fall/DestroyObject 等，Cost+Speed+Allowed）驱动 3×3×3 邻域；Dig 邻域被注释；速度 = CreatureMovementAdjust(0.75)*Dexterity*Speed*SpeedAdjust。
8. 个体 AI：DwarfAI.Update 注释掉 base.Update；Happiness=50+ΣThought；UnhappinessTime 用 TotalMinutes 对比 HoursUnhappyBeforeQuitting=4.0（实为 4 分钟）；BoredomIncrease/EnergyDecrease 符号反直觉；GameSettings 的 AutoReset 特性值与初值不一致；职业/资源/区域均 JSON 驱动。
9. 温度/房间/经济：无逐体素温度，仅宏观 Temperature+Weather 与 Flammable（Heat×0.999、Flashpoint 100）规则点火；ZoneType JSON；Stockpile 容量 32/体素、IsAllowed 黑名单绕过白名单、每次入库全量重算资源缓存；DwarfBux 用 decimal，NewDay 发薪，Fire 赔 Pay×4。
10. 迁移建议：逻辑/渲染分离、版本号寻路快照、结构化任务键、按 chunk/体素索引事件、读档重建派生值；正文 §7 给出分层伪代码、接口与取舍对照。
