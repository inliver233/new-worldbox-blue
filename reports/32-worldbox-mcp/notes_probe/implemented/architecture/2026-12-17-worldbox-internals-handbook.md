# Agent Note: 跨四仓库汇编 WorldBox 内部架构与扩展点手册

Status: implemented

## Problem

31-neomodloader、32-worldbox-mcp、33-zhulu-rebuild、34-worldbox-multiplayer 四个仓库各自以不同方式接触 WorldBox 0.51.2 的内部：NML 公共化并补丁游戏程序集，MCP 以纯反射与 Unity PlayerLoop 驱动，逐鹿与多人层直接引 publicized DLL 并大量 Harmony 补丁。四份主报告各有侧重，但没有任何一份把「对象模型、模拟循环、扩展点对比、地图/笔刷行为、自研启示」合并为可交叉引用的证据全集；阅读者若只看单仓报告，会把某一仓的权宜之计（如反射私有字段、按字段 JSON patch 轮询、`getCurrentYear` 与 `world_time` 混用）误当作 WorldBox 的稳定契约。

## Decision

在 `reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook.md` 产出一份独立专项手册（不改动任何主报告），并在同目录给出 `DEEP_DIVE_worldbox_internals_handbook_SUMMARY.md` 摘要与 10 条核心发现。手册以五层对象模型（全局静态 Config / MapBox 单例 / 活体 CoreSystemManager / 模板 AssetManager / Unity 引擎层）为主干，逐对象给出字段表与锚点；以 `MapBox.updateSimulation(float)` 为唯一模拟入口整理帧内子步骤与三源时间差异；再按「注入方式」横向对比四仓，给出端到端调用链、字段/常量表、避坑清单、68 条证据锚点索引与冲突清单。证据标签固定为 [源码]/[笔记]/[wiki]/[推断]/[未知]，锚点统一为相对工作根的 `repos/...:行号`。与既有结论冲突处（NML 当前快照无 `general/event/` 目录、逐鹿快照分区自检 23 与摘要 25 不一致、`Village` 无独立类、`Game` 类无证据、x40 档倍率实为 20）在校验章节单独列出并以源码为准。

## Alternatives considered

- **修改四份主报告各自补充**：会破坏主报告既有结构并产生重复维护；主任务也明确要求不改动主报告。
- **只写一份对比表格**：无法满足真实锚点与字段级可复核性，也无法承载端到端调用链与避坑清单。
- **把反编译字段当作稳定 API 直接断言**：32 的 `docs/game-api-notes.md` 是对 0.51.2 的二手整理，直接当契约会在版本升级时误导；手册因此标注 [笔记] 并在版本漂移一节要求回查源码。

## Consequences

- **收益**：自研 WorldBox-like 时可直接引用 §5 的「该内建哪些扩展点」与 §5.3 的取舍对照，避免复制 34 的字段级轮询、NML 的私有字段 `t` 反射、33 的 36 项补丁登记表等被迫方案。
- **代价与局限**：手册基于四仓证据的交叉阅读，未对游戏 DLL 重新反编译；世界生成算法、`Game` 类、笔刷返回类型、`click_special_action` 语义等标注为 [未知]；33 与 34 的若干行号锚点来自仓库内自述与逐行阅读，若上游仓库更新需按 §8 索引重新核对。
- **必须重访的信号**：WorldBox 版本高于 0.51.2（build 549）、NML 恢复事件目录、或 34 文档与代码重新对齐时，需重跑 §9 的冲突清单并修订手册。
