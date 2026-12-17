# DEEP_DIVE_voxel_plan_ai 摘要

范围：DwarfCorp 体素、任务/行为/规划服务、个体 AI、寻路、液体/温度/区域/经济。纠偏：仓库无 VoxelPlan、VoxelIcon、VoxelChunkManager、Pathfinder 类；真实对应 DesignationSet、RenderVoxelIcons、ChunkManager、AStarPlanner、PlanAct/PlanService。

1. 存储：16³ chunk、5 条 byte[4096] SoA + 逐层计数/SliceCache；VoxelHandle.cs:26-72 负坐标移位取模存隐患 [推断]。
2. 重建：OnTypeSet→按 Y 层失效→ChunkManager 队列→后台 Rebuild；ChunkRenderer.cs:107-132 同帧比较使 Visible 永真，MaxLiveChunks=10 的 LRU 失效；后台线程直调 GraphicsDevice。
3. 液体：WaterManager 0–8 级 CA（蒸发 1%、下落/填平/扩散 (int)(level*rate)、水+熔岩→Stone），AutoScaleThread 预算 0.05s，与主线程无锁共享数据。
4. 任务：Task 以 Name 字符串为身份，AddTask 按名去重并覆盖优先级；OnVoxelChanged 遍历全部任务；匈牙利分配是死代码；FleeEntityTask 名叫 "Kill Entity"。
5. 行为树：Act 以 IEnumerator<Status> + Select/Sequence/Parallel/Repeat/Condition/Domain/Wrap 组合；Domain 失败分支缺 break。
6. 规划服务：PlanService 2 线程 + 500ms 阻塞 WaitFor；AStarPlanner 平方距离启发式×[1,3) 随机权重、MaxExpansions=10000；OctTreeNode 无用、逆向关闭；PlanAct 单元素 Weights+MaxTimeouts=4 越界、9999s 超时，重试失效。
7. 寻路：CreatureMovement.Actions 表（Cost+Speed+Allowed）驱动 3×3×3 邻域；Dig 邻域被注释；速度 = Adjust(0.75)*Dexterity*Speed*SpeedAdjust。
8. 个体 AI：DwarfAI.Update 注释 base.Update；Happiness=50+ΣThought；UnhappinessTime 用 TotalMinutes 对比 4.0 小时（实为 4 分钟）；BoredomIncrease/EnergyDecrease 符号反；GameSettings AutoReset 特性与初值不一致。
9. 温度/房间/经济：无逐体素温度，仅 Temperature+Weather 与 Flammable（Heat×0.999/Flashpoint 100）；ZoneType JSON；Stockpile IsAllowed 黑名单绕过白名单、入库全量重算；DwarfBux 用 decimal，NewDay 发薪，Fire 赔 Pay×4。
10. 迁移：逻辑/渲染分离、版本号寻路快照、结构化任务键、按 chunk 索引事件、读档重建派生值；§7 伪代码/取舍，§8 24 条避坑表。
