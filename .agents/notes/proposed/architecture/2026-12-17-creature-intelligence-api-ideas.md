# Agent Note: 设立“天马行空实验室”，探索生物行为脚本 API、极小决策模型与内容 API 体系

Status: proposed

## Problem

用户提出三个可能极大增强游戏可拓展性与生物智能研究的设想：① 为大量内容/生物提供完备的 API 系统，允许脚本赋予生物行为逻辑（甚至类似编程对抗游戏的玩法）；② 接入极小、快速的决策模型（如微型神经网络/轻量世界模型）作为生物“直觉”层；③ 完整的内容 API 体系。这些设想跨越生物 AI、内容生产、Mod/脚本安全、离线学习推理、玩法外延等多个领域，存在大量成熟研究（Screeps、Robocode、Gladiabots、Halite、Neural MMO、TinyML、learning agents 等），但同时也可能带来架构复杂度、性能/确定性损失与过度设计风险。需要判断是否采纳、如何以最小侵入方式并入蓝图，并用探索—实验—辩论—裁决的正式流程，避免拍脑袋或为新颖性牺牲整体。

## Proposal

设立 `synthesis/ideas/`（IDEAS LAB），流程为：立项登记（`IDEAS_REGISTRY.md`）→ 子进程联网探索与（可选）clone/小实验 → 正反辩论 → 主进程裁决（adopted/deferred/rejected）→ 决策笔记与蓝图回填。首批立题：

- **I-01 生物行为脚本 / 可编程 API**：调研编程对抗游戏与沙箱脚本生态（Screeps、Robocode、Gladiabots、WarriorJS、Halite、microRTS、Lux AI、Neural MMO 等）的 API 设计、沙箱隔离、每 tick 指令预算、确定性、错误处理、调试工具；评估在《新世界盒》中作为“可选 Mod/玩家脚本层”（非核心模拟必选项）的可行性。
- **I-02 极小快速决策模型**：调研微型神经网络/TinyML/游戏 AI 小模型推理（ONNX Runtime、tract、candle、burn、tinygrad 等 Rust 侧方案）、行为克隆/神经进化训练小网络、决策 Transformer/JEPA 类世界模型轻量化的现状；估算数千–数万生物每 tick 推理的吞吐与内存，评估作为“直觉层”与效用/行为树混合的可行性与边界；结论可能为暂缓（只留接口）或限定用于少数英雄单位/离线生成策略。
- **I-03 完备内容 API 体系**：与正在进行的 `research-content-creature-rules.md` 衔接，形成版本化 schema、数据校验、热重载、代码生成、文档生成、调试/编辑器工具的内容 API 设计；作为 I-01 的承载基础。

每个 Idea 的产出结构：`exploration.md`（≥6000 字，真实来源锚点）、`experiment.md`（可选：小实验/基准/估算）、`debate.md`（正反论据、适用边界、成本与收益、对架构的影响、结论建议）、`verdict.md`（主进程裁决）。采纳项需写 implemented 决策笔记并回填蓝图相应章节（05/20/23 等）。

> 进展（2026-12-17）：IDEAS LAB 已建立，I-01/I-02/I-03 均完成探索、辩论与裁决并回填蓝图，裁决见 [IDEAS LAB 三项裁决](../../implemented/architecture/2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)。

## Alternatives considered

- **不设专门流程，直接并入现有内容/联机研究任务** — 最强论据是省一层管理、少几个文件。但这些设想可能改变内容/脚本/AI 的架构边界，需要独立探索与辩论、并留下可追溯的裁决；并入常规任务容易被“当作普通细节”草率处理，故设立独立 IDEAS LAB。
- **直接采纳三个设想并写入蓝图（不调查不辩论）** — 最强论据是响应快、满足探索欲。但未经验证的 API/模型方案可能拖累核心性能与确定性（违反“合理最优、不牺牲整体”），且成熟项目已有大量可借鉴的教训，应先调查再裁决，故否决。

## Acceptance criteria

- `synthesis/ideas/README.md`、`IDEAS_REGISTRY.md` 存在并登记 I-01/I-02/I-03。
- 每个 Idea 有 `exploration.md`（≥6000 字）与 `debate.md`；I-02 至少给出吞吐/内存量级估算或小实验。
- 主进程为每个 Idea 写出 `verdict.md` 并更新 registry 状态；采纳项有 implemented 决策笔记且通过 `npm run verify-notes`。
- 蓝图 `MASTER_OUTLINE.md` 与 `SHARED_CONTEXT.md` 的相关条目同步更新。

## Risks

- 探索范围失控（每个方向都值得写一本书）：每个 Idea 的探索限定在 2–3 个子进程、明确篇幅下限但不设上限，设时间盒；辩论必须落到“是否采纳 + 最小侵入方案 + 代价上限”。
- 采纳脚本 API / 微型模型可能引入非确定性、安全与性能风险：默认定位为**可选外围层**，核心模拟内核不依赖；接口设计服从内核确定性。
- 结论可能全部为 deferred/rejected：这也是有效产出，在 registry 与决策库记录理由，避免日后重复讨论。
