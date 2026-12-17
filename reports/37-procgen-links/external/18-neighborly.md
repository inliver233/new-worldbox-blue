# 项目条目卡 18：Neighborly（`README.md:33`）

- 对应仓库条目：`README.md:33`（Procedural History → Social Simulation 下第 1 条：`https://github.com/ShiJbey/neighborly`）
- 抓取状态：成功。curl HTTP 200，302706 字节；正文抽取 6949 字符，见 `external/_extracted/33.md`，原始 HTML `external/_raw/33.body`
- 性质：Python 的叙事向 agent-based 聚落模拟框架（ShiJbey 的博士研究），MIT；README 顶部注释“This project is no longer maintained or supported. It serves as an archive of my PhD research. (April 7, 2026)”（`external/_extracted/33.md:8`）
- 对应自研支柱：实体与 AI 调度（低精度社会模拟）、数据模型（ECS）、数据驱动/插件

## 要点（按原文）
1. **目标**：可扩展的 agent-based 聚落模拟，为“涌现叙事（emergent narrative）”研究服务；程序化生成虚拟聚落，模拟居民多代人生（特质、状态、关系、职业、人生事件等）；所有人生事件成为生成角色故事与遗产的积木；完整历史可供数据分析或作为游戏内容（`external/_extracted/33.md:10`）。
2. **灵感来源**：学术项目 Talk of the Town；商业世界模拟 Caves of Qud、**Dwarf Fortress**、Crusader Kings、**RimWorld**、**WorldBox**（`external/_extracted/33.md:12`）。
3. **核心能力清单**：程序化生成聚落与居民历史；**低精度社会模拟**可在数分钟内模拟数百年世界历史；**ECS 架构**；插件系统；角色可创业/就业；特质（traits）修正属性与关系；基于浪漫与声望的关系；随机人生事件；社会规则（角色如何看彼此）；地点偏好规则；Polars 分析；导出 JSON（`external/_extracted/33.md:19-32`）。
4. **系统约束（caveats）**：只模拟单个聚落；角色同一时刻只能有一个职业；**不建模实体的精确位置**（`external/_extracted/33.md:34-38`）。
5. **插件机制**：插件是可导入的 Python 模块/包，可不改核心库而更改行为；每个插件需有顶层 `load_plugin(sim)` 函数，加载时调用（`external/_extracted/33.md:118-127`）。
6. **数据/测试**：输出 JSON；使用 Polars 做快速数据分析；README 建议参考 `tests/` 目录学习内容加载、运行与保存（`external/_extracted/33.md:31,151-153`）。

## 可迁移结论
- “低精度社会模拟（不看精确位置、只保留关系/职业/事件）”是宏观历史层的极佳抽象：自研可用它与 WorldBox 式格子微观层分工（宏观 tick 数分钟跑几百年）。
- `load_plugin(sim)` 这一极简插件契约值得抄：插件只是“向模拟注册内容”，对新生物/建筑/事件/规则都可套用。
- ECS + JSON 导出 + Polars 分析，说明“模拟输出即数据资产”的设计：存档同时是分析数据源。

## 原文摘录
> “Utilize a low-fidelity social simulation to simulate hundreds of years of world history within minutes.”（`external/_extracted/33.md:22`）
> “On a more serious note... this project is no longer maintained”（README 实际原文：`This project is no longer maintained or supported.`，`external/_extracted/33.md:8`）
> “Does not model the exact position of entities.”（`external/_extracted/33.md:38`）

## 局限
仅抓取 README 渲染页；README 自述当前结构已与 2022 IEEE CoG 论文版本“greatly different”（`external/_extracted/33.md:16-17`），论文未读。仓库已归档不再维护（截至 2026-04）。
