# Worlds 二次深挖摘要（事件驱动 / PolityProminence / 解析人口 / DSL / 世界生成）

**范围**：commit `ef2bba6` 静态精读，覆盖专项主题 1–6；正文见 `DEEP_DIVE_macro_civ_events.md`（约 9700 中文字，§0–§3）与 `DEEP_DIVE_macro_civ_events_part2.md`（约 6400 中文字，§4–§6）。

**摘要**：Worlds 以“天”为唯一时间单位：`EvaluateEventsToHappen` 每次至多触发一个当天事件并计算 `_dateToSkipTo`，`Update` 在当天事件清空前返回 0，随后执行 18 阶段更新并把 `CurrentDate` 跳到下一事件或步长上限。人口组拥有自适应下一次更新事件（5 年–16 万年），人口用闭式公式 `PopulationAfterTime` 一步跨越任意 `timeSpan`；迁徙、部族形成均由延迟事件驱动。政体影响以每格 `PolityProminence.Value` 向量表示，`Σ≤1`、余量为未组织群体，所有来源写增量后经“offset 平移→归一化→最小人口清理”落地，最高者决定领土并由 `Territory` 维护内外边界与封闭无人区。事件/决策/动作用 JSON 定义、加载期编译为强类型表达式树，AI 与玩家共用选项/条件/效果，玩家路径自动暂停并弹对话框。世界生成含 9 段（8 个地形阶段+初始人口），群系/图层为数据驱动软隶属度；渲染用 `CellUpdateType/SubType` 位标志做 CPU 脏格重绘，但纹理仍全量上传。

**10 条核心发现**：

1. 事件树 `BinaryTree` 非平衡，等键入左子树（同日 LIFO）；存读档按中序列表重插会反转同日顺序 `[推断]`。
2. `BinaryTree.RemoveNode` 不递减 `Count`，而 `World.Synchronize()` 以删除模式调 `GetValues`；中部失效事件使计数虚高，续玩到队列耗尽可能空引用 `[推断]`。
3. `EvaluateEventsToHappen` 每次只触发一个事件；`Update` 见左端事件仍在当天即返回 0；`CellGroupCount<=0` 时时间冻结。
4. 局部 RNG 为 `|Seed+坐标+offset|` 经 Perlin 24 位置换表、只取低 8 位：offset 差 256 或经度差 256（世界宽 400）可碰撞；字符串 `GetHashCode()` 被用作持久化偏移。
5. `PolityProminence` 归一化不守恒：`CalculateProminenceDeltaOffset` 做全局平移（作者注释自认非正解）；并列最高/最近核依赖字典与 `HashSet` 顺序。
6. 同化在核心距离 >√3×1000≈1732 时符号翻转，未组织群体反向侵蚀政体；语言按最高份额整格替换。
7. `PolityProminenceCluster.RunCensus` 把成本写成赋值 `Min(cost+cost, cap)` 而非累加（bug）；簇 50 触发、至少切 25。
8. 自适应周期 `span=1825+ceil(730000·rand·circumstances·popFactor·promFactor)`，夹在 5 年–16 万年；`PopulationAfterTime` 超载衰减比增长快约 7 倍。
9. DSL 运算符右结合且无优先级（已文档化）；`random()` 偏移按解析顺序分配；`BuildValueExpressions<T>` 丢弃 `allowInputRequesters`；决策优先级硬编码为 `Decision`。
10. 生成进度 8+1（`TerrainGenerationSteps=9`，第 9 次由初始人口补齐）；笔刷改地形后流域重算未接线（TODO/注释）；`UpdateTextures` 每次全量 `SetPixels32+Apply`。
