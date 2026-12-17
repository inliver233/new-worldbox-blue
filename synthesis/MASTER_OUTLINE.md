# 《世界模拟与上帝模拟架构与经验大全》总纲规划（主进程维护）

> 本文件是融合阶段的施工蓝图：专题 → 冲突裁决 → 分册 → 总纲。最终读者入口为 `synthesis/MASTER_ARCHITECTURE_BIBLE.md`。

## 一、证据层（阶段二产物）

- `reports/<id>/{REPORT.md, SUMMARY.md, READING_LOG.md, ESSENCE.md, APPENDIX.md, EXTRA_INDEX.md, parts/, notes/, DEEP_DIVE_*.md}`
- 43 个目标：37 仓库 + 1 wiki 仓库（w06）+ 5 网页（w01–w05）。
- 二次深挖探针：`reports/<id>/DEEP_DIVE_*.md`（SS14 内容子系统、Widelands 经济/Lua/网络、Project Alice POP/经济/线程、CDDA 地图/性能/数据、Veloren rtsim/worldsim/economy、Mindustry 网络/Entityc、KeeperRL AI/生态、Powder Toy 物理/空气/线程、Thrive Auto-Evo、SongsOfFOSS 地质/气候、Neighborly 社会/事件、FMG 政治/文化/命名、Gaia Maker 气候/文明 等）。

## 二、专题层（20 个专题，`synthesis/themes/NN-<slug>.md`）

登记表见 `workspace/state/themes.json`。每个专题子智能体：
- 读全部 43 份 `SUMMARY.md` + ≥20 份相关 `REPORT.md` + 关键 `DEEP_DIVE_*.md` / `ESSENCE.md` / `APPENDIX.md` / 项目 notes；
- 写 `synthesis/themes/NN-<slug>.md`（≥8000 中文字，固定结构：一句话结论 / 执行摘要 ≤600 字 / 证据地图 / 共识与最佳实践 / 分歧冲突与裁决建议 / 算法与数据结构速查 / 选型决策树矩阵 / 避坑清单 / 对自研 WorldBox-like 行动项 / 证据锚点汇总 ≥40 / 覆盖缺口与置信度）；
- 写 1 篇决策 Note 到 `synthesis/themes/notes/implemented/architecture/2026-12-17-theme-<NN>-<slug>.md` 并通过 verify；
- 在 `synthesis/themes/EXTRA_INDEX.md` 追加登记（由主进程统一建立骨架，各专题只写自己那行以避免并发写冲突？→ 主进程策略：专题文件放在 `synthesis/themes/NN-<slug>.md` 与 `NN-<slug>.appendix.md`，主进程最后扫描生成 `EXTRA_INDEX.md`）。

## 三、主进程冲突裁决（`synthesis/CONFLICT_ADJUDICATION.md`）

从各专题“一句话结论 + 执行摘要 + 分歧条目”中提炼跨专题冲突，至少覆盖：
1. 架构范式：纯 ECS（SS14/Rim-rs/Veloren/Gaia Maker）vs Actor（Citybound）vs 数据驱动 OOP/组件树（CDDA/KeeperRL/Widelands/Porcupine）vs 混合分层；
2. 模拟循环：固定 tick 全量更新 vs 分频/事件驱动 vs 回合制/跳跃（Worlds/Neighborly/Gaia）；是否允许“离屏 LOD 聚合”（Worlds 格级聚合、Veloren rtsim、RimWorld 式抽象）；
3. 确定性/多人：帧同步确定性（Mindustry/Widelands replay）vs 服务端权威状态同步（Mindustry 实际/SS14/WorldBox multiplayer）vs 预测回滚（SS14）；
4. 底层网格物理：CPU 元胞自动机（Powder Toy/Sandspiel）vs GPU 块元胞/粒子（sands-of-rust/ALIEN）vs 混合（Sandspiel CPU 元胞+GPU 流体）；稀疏活跃块/预算限流；
5. AI 与调度：Think Tree/效用/GOAP/HTN/行为树/事件驱动人生（Neighborly）的适用规模与成本；寻路：A*/HPA*/流场/区域图/分层；
6. 世界生成：物理科学模型（SongsOfFOSS/WorldEngine/Gaia Maker）vs 程序化噪声+Voronoi（FMG）vs 管线化分步生成；成本与可玩性的平衡；
7. 数据/Mod/存档：YAML/JSON/Lua/XML + 代码生成/校验 vs 运行时脚本绑定；Mod 加载器与反射 API（NeoModLoader/worldbox-mcp/DFHack）；版本迁移策略；
8. 宏观模拟抽象层级：个体代理（ashes/rim-rs/dwarfcorp）vs 统计/格级聚合（Worlds/Neighborly 月步进）vs 混合 LOD；
9. LLM 在世界模拟中的定位：叙述/事件生成层（Phos/Cultivation）vs 确定性规则裁决；成本/一致性/防幻觉边界；
10. 渲染/表现与模拟解耦、以及性能（SoA/并行/预算/脏标记/缓存）的通用法则。

每条：各方最强论据 + 代表项目与锚点 + 适用边界 + 主进程裁决 + 重访触发条件。

## 四、分册层（7 册，`synthesis/volumes/NN-<slug>.md`，每册 ≥10000 字，建议 12000–18000）

| 册 | slug | 标题 | 主要来源专题 | 大纲 |
|---|---|---|---|---|
| 01 | `01-overview-reference-architecture` | 总论与参考架构 | 04,05,11,20 + 各册摘要 | 世界模拟的五大支柱与问题域；统一术语；参考架构总图（模拟内核 / 数据定义层 / 调度层 / 表现与交互层 / 工具与 Mod 层 / 持久化层）；三种规模原型（轻量 2D 瓦片、中型殖民地、行星宏观）；MVP 路线（P0–P3）；技术栈选型对比（C#/Unity、Rust+Bevy、C++、TS/WASM、Java）；《经验大全》使用指南 |
| 02 | `02-world-grid-physics-climate` | 底层世界：网格、元胞物理、地形、水文与气候 | 01,02,03,18,10 | 网格/分区/稀疏表示；CA 规则表与更新顺序（Powder Toy/Sandspiel/sands-of-rust/ALIEN）；空气/压力/热传导/化学反应；地形生成管线（板块/噪声/侵蚀/水文）；气候模型（EBM/温度/风带/降水/洋流）；生态群系与演替；GPU 并行及 CPU/GPU 边界；参数与预算表 |
| 03 | `03-time-entities-ai-pathfinding` | 时间、实体、AI 与寻路 | 05,06,07 | tick 模型与分频/LOD/离屏模拟；实体表示与生命周期；需求/情绪/技能；AI 架构对比（FSM/行为树/效用/GOAP/HTN/Think Tree/LifeEvent）；任务调度与工作优先级；小队与群体 AI；寻路（A*/HPA*/流场/区域图/分层/Z 层）；空间索引与影响图；AI 性能预算 |
| 04 | `04-macro-civilization-economy-ecology-narrative` | 宏观模拟：文明、经济、生态演化与叙事 | 08,09,10,16,17 | 聚落/城市/国家/王朝/外交/战争；文化/宗教/语言；人口与迁徙（代理 vs 聚合）；经济模型（市场/价格/供需/生产链/物流/贸易）；生态与 Auto-Evo 进化；社会关系/事件史/Story Sifting/涌现叙事；LLM Agent 驱动世界模拟定位与风险 |
| 05 | `05-architecture-performance-gpu` | 架构范式、性能、并发与 GPU | 04,05,11,14 | ECS vs Actor vs 数据驱动 vs OOP 的落地对比；定向事件总线与系统解耦；数据布局（SoA/AoS/句柄/对象池/分块/脏标记）；多线程任务划分与预算；SIMD/缓存；GPU 计算；确定性模拟要素；网络同步/预测/回滚；大型工程可维护性与性能回归 |
| 06 | `06-data-save-modding-reverse-engineering` | 数据、存档、Mod、工具链与逆向工程 | 12,13,14,17,18 | 数据驱动体系（原型/继承/校验/热重载）；脚本绑定（Lua/表达式 DSL）；Mod 加载器/钩子/反射 API/代码生成；WorldBox 内部对象模型与 Mod 生态经验；DF 数据结构逆向（df-structures/DFHack）；存档格式/版本迁移/回放/调试；工具链与编辑器设计 |
| 07 | `07-engineering-pitfalls-project-matrix` | 工程化、避坑红宝书与项目评测矩阵 | 20 + 全部 | 工程实践（构建/测试/CI/基准/数据校验/文档）；43 目标评测矩阵（定位/技术栈/规模/架构范式/精华 Top3/避坑 Top3/学习价值/难度/精读指数）；分阶段学习路径（按技术栈与目标）；避坑红宝书（性能/正确性/架构/数据/多人/LLM 六大类）；失败项目复盘（Citybound/Porcupine/Worlds/LLM 原型）；未解问题与前沿线索 |

## 五、总纲层（主进程）

`synthesis/MASTER_ARCHITECTURE_BIBLE.md`：
1. 序章：这份《大全》是什么、怎么用、证据等级与置信度约定；
2. 全景图：世界模拟的五大支柱 + 参考架构总图 + 数据流（tick → 状态 → 渲染/存档/网络）；
3. 统一术语表（tick/LOD/chunk/原型/确定性/定向事件/story sifting/Auto-Evo/rtsim 等）；
4. 跨项目决策矩阵（10+ 组技术选型：首选/备选/反例/适用边界/证据项目）；
5. 分阶段实现路线图：P0 原型闭环（最小世界+网格+元素+基础 Agent）→ P1 最小可玩（文明/部落+经济+存档）→ P2 规模与生态（LOD/并行/性能预算/生态演化）→ P3 历史叙事/Mod 生态/联机/LLM 叙述层；每阶段列必做项、推荐参考项目、验收指标、常见坑；
6. 避坑红宝书（汇总各专题）；
7. 全部专题、分册、项目报告索引与阅读顺序推荐；
8. 局限、未验证项与后续研究建议。

## 六、审校与收尾

- 派出 2–3 个审校子智能体：锚点真实性与文件存在性抽检、跨文档矛盾检查、遗漏与索引一致性检查；
- 主进程修订；沉淀核心技术路线决策笔记到 `.agents/notes/implemented/architecture/`（≥6 篇）；
- 最终交付：根 `README.md`（导航）、总纲、7 分册、20 专题、43 项目报告、决策库，全部 git 提交并 `npm run verify-notes` 通过。

## 七、天马行空实验室（IDEAS LAB，2026-12-17 加入）

- 目的：给“可能极大增强可拓展性/可能性”的大胆设想正规通道：**立项 → 联网探索/clone/小实验 → 正反辩论 → 主进程裁决 → 决策笔记/蓝图回填**。目录 `synthesis/ideas/`，登记表 `synthesis/ideas/IDEAS_REGISTRY.md`。
- 首批议题：
  - **I-01 生物行为脚本 / 可编程 API**（数据 DSL + 沙箱脚本 + 可选可视化；参考 Screeps / Robocode / Gladiabots / WarriorJS / Halite / microRTS / Lux AI / Neural MMO 等编程对抗游戏与沙箱游戏生态）；
  - **I-02 极小快速决策模型**（TinyML/微型神经网络/轻量世界模型作为生物“直觉层”，与效用/行为树/规则混合；需吞吐/内存量级估算与小实验）；
  - **I-03 完备的内容 API 体系**（版本化 schema、校验、热重载、代码生成、文档、调试/编辑器；与 `research-content-creature-rules.md` 衔接）。
- 裁决原则：默认定位为**可选外围层**（核心模拟内核不依赖脚本/模型）；采纳须回答“是否让游戏更好玩/更可扩展/更可维护、成本上限、是否损害性能与确定性”；采纳后回填蓝图 05/20/23 等章节，拒绝/暂缓项写明理由避免重复讨论。
