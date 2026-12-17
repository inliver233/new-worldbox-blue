# Agent Note: 世界生成器采用保守规则为默认、创造性权重为可调项

Status: implemented

## Problem

自研 WorldBox-like 的内容生成（世界地形、地标、建筑、地名、事件）通常是多个子生成器串联的管线。清单里 Here Dragons Abound 的作者记录了一个典型失败：单个生成器偶尔产出不可接受结果，在由多个独立生成系统组成、且一次运行要几分钟的程序里，“至少一个系统出坏结果”的概率会被组合放大，最后只能不断重跑或干脆把整条规则关掉（`external/_extracted/15.md:7-13`）。需要在“追求创意/惊喜”与“稳定可接受”之间做一个默认策略选择。

## Decision

本报告采纳的迁移决策是：**默认用“几乎总能产出可接受结果”的保守规则，把创意性作为可选权重（temperature）暴露给配置**。依据是清单资料中的直接经验：作者在罗盘生成器上从“创意式”转向“保守式”后，“mostly creates acceptable (if vanilla) results, and I don't usually have to re-run the generator to avoid a bad result”（`external/_extracted/15.md:13`）；并设想给规则选项标注温度权重，例如 `<radialElement> => {0} <thinCircle> | {10} <thickCircle> | {50} <weirdCircle>`（`external/_extracted/15.md:15-28`）。

配套要求（同样来自资料）：
- 对生成器的失败要有“局部回退”而非整条管线重跑：把各子系统看作可独立重掷的步骤，与 Red Blob 的 Planetary Dungeon“门生成与房间生成解耦”（`external/_extracted/42.md:177`）同构。
- 任何常量/权重都要外置可调：forhinhexes 作者对地形降水公式 `ΔP = max(0, 0.005·z − 7.6)` 自承“记不清来源、要调参”（`external/_extracted/93.md:9-10`），Azgaar 的群系矩阵 `modifier=12` 也是可调参数（`external/_extracted/91.md:50`）；自研对应为数据文件 + `temperature` 字段。
- 记录“可接受率”：每次生成后统计被拒绝/重掷的比例，作为该子系统的质量指标（对应 neighborly 把低精度模拟结果导出 JSON 供分析的做法，`external/_extracted/33.md:31-32`）。

## Alternatives considered

- **默认走创意式生成器，偶尔产出惊喜** — 最强论据是：WorldBox-like 的卖点是“每次世界都不一样”和有趣的地标/事件，保守规则会趋于同质化（作者自己说结果“if vanilla”）。被否原因：在串联管线中，单个子系统的低接受率会被系统数量放大（`external/_extracted/15.md:9`），玩家/开发者重掷成本高；且作者承认原计划的“回看坏结果再改规则”反馈闭环在实践中几乎没发生（`external/_extracted/15.md:11`）。因此不设为默认，只保留为可选权重。
- **每步都严格校验 + 全局回溯重生成** — 最强论据是：可保证最终输出 100% 满足约束，不需要“保守度”调参。被否原因：资料显示世界级生成动辄数分钟（`external/_extracted/15.md:9`），全局回溯重生成代价高；且组合约束很难以简单规则表达。因此改为按子步骤局部回退 + 默认保守。
- **不做生成器、全部手写内容** — 最强论据是：质量可控、无失效风险。被否原因：与 WorldBox-like“程序化生成世界”的产品定位冲突，且不在本资料清单讨论范围。因此不予考虑。

## Consequences

- **收益**：默认输出稳定可用，首次进入游戏的世界很少需要“重开”；创意模式可作为玩家设置/Mod 的显式选择，提高内容多样性而不牺牲基线体验。
- **代价与已知上限**：保守规则下世界会偏“vanilla”，需要额外做创意池（高权重稀有规则）才能避免千篇一律；`temperature` 权重是作者“设想”而未在其项目中实现的机制（原文 “One feature I thought about”），迁移到自研时属于 `[推断]` 需自行验证的扩展；可接受率指标需要埋点与离线统计，初期成本不低。重访信号：若用户反馈“世界都长得差不多”，应提高默认温度并增加稀有规则；若重掷率 > 阈值，则回收创意规则。
- **与清单其他条目的关系**：本条与“生成器可接受率”来自同一篇首页文章（`external/14-heredragonsabound-home.md`），其直接经验仅限罗盘图标生成，推广到整个世界生成器属于本报告基于其论点的 `[归纳]`。
