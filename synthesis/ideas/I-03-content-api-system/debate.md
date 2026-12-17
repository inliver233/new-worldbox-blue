# I-03 议题辩论记录：完备的内容 API 体系（schema / 版本化 / 校验 / 热重载 / 代码与文档生成 / 工具链 / Mod 内容扩展）

> - 议题：I-03（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-17｜主持与裁判：I-03 辩论主持子进程（中立）
> - 主要依据：`synthesis/ideas/I-03-content-api-system/exploration.md`（约 1.78 万汉字，下称“探索报告”，引用写作 `探索 §x.y`）与 `exploration-SUMMARY.md`；`synthesis/CONFLICT_ADJUDICATION.md`（C-04 五条硬约束、D-03 内核与 crate 结构、D-07 生态、D-09 脚本层、§E 的 I-01 裁决）；`synthesis/blueprint/SHARED_CONTEXT.md`（§0 原则、§1 技术栈、§4 Q3、§5–§8 裁决摘要）；`synthesis/themes/13-data-driven-modding-reverse.md`（下称 `theme 13`，C1–C16、F1–F6、M1–M7/S1–S6/N1–N5、避坑 1–19；该文件在探索阶段尚未落盘，现已存在并与探索报告相互印证）；`synthesis/blueprint/research-content-creature-rules.md`（下称 `R-CR`，§2 Schema、§3 规则 DSL、§6.6 三层门禁、§6.7 制作管线、§7 性能）；`synthesis/blueprint/research-multiplayer-mod-llm.md`（下称 `R-MM`，§3 Mod 架构）；`synthesis/blueprint/R1_CHAPTER_BRIEFS.md`（下称 `R1 任务书`，02/13/14/20/23/26/27 章）；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 与 `debate.md`（格式与结论风格参考）；`synthesis/blueprint/prototype-results.md`（sim-core 实测）；`synthesis/blueprint/INBOX.md`（2026-12-17T22:25 idea-03 条目）。
> - 口径：只使用有来源锚点的论据；推断标 `[推断]`、归纳标 `[归纳]`、设计建议标 `[设计]`、设计估算标 `[设计估算]`、未实测标 `[待验证]`。外部来源编号（W-xx）沿用探索报告 §9.1 的 2026-12-17 抓取快照（`web_refs/idea-03/`）。
> - 立场安排：正反两方均为“最强论据”陈述，不代表裁判结论；裁判结论见 §6。
> - 编号说明：本辩论任务书要求的方案矩阵为 A（仅最小 RON schema + 加载校验）/ B（分阶段）/ C（一步到位完整平台）/ D（引入现成资产管线与编辑器框架）。探索报告 §6.1 的“方案 D（混合，推荐）”在本文中对应 **B 的完整分期路线 + I-01 边界**，二者不是同一个编号，阅读时请以本文 §5 的定义为准。

---

## 0. 裁判速览

1. **推荐路线**：**建议主进程裁决为 `adopted`——采纳方案 B（分阶段）**：**P0（现在，M0–M1）**最小强类型 RON + 加载期校验（V0–V2 + 未读字段审计）+ 全量错误报告（`file:line:col` + `path` + 稳定错误码 + `did_you_mean`）+ 稳定 ID 命名空间 + `data_hash` + 叠加/补丁语义规范；**P1（内容进入二批或首个 Mod/资料片时）**生成派生物（ID 常量、JSON Schema、Markdown/CSV 字段参考、`loc_keys`）+ `--check` 门禁 + Mod overlay 校验/冲突报告 + 存档 `mod_data` 段；**P2（首个 schema 破坏性变更或作者规模上升时）**内容 lint、CSV/TOML 单向导入导出、迁移链与 fixture、只读内容检查器、`SafeFields` 热重载离线原型；**P3（后置、不承诺）**可视化编辑器/Web 图鉴。**不推荐 C（一步到位完整平台）**；**D 只部分吸收**：LDtk/Tiled/Aseprite 仅用于地图/美术侧外部工具链（18/25 章），JSON Schema 导出供 VS Code/Web 使用，**不把 `bevy_asset`/HotReload 当内容主加载器**（内核不依赖 Bevy，D-03）。
2. **最强正方论据**：“数百种生物 × 数万条规则”的规模（148 候选 → 300–600 物种；约 800–1,200 条手写规则 → 编译展开 1.6 万–3.3 万条，`R-CR` §3.5）使人工审阅与手写常量不可持续；没有“类型即 schema + 加载期校验 + 生成派生物”，一次改名/拼写/悬空引用就会静默破坏内容或拖垮启动；成熟项目（SS14 11,537 个原型 + YAML Linter；CDDA 1,213 个 MONSTER + `report_unvisited`）证明内容规模化的前提就是内容 API 的工程层。
3. **最强反方论据**：P0 之外的多数能力（代码生成、文档生成、编辑器、`SafeFields` 热重载、迁移链）不是玩法闭环刚需，且早期 schema 高频变动、`api_version` 一旦公开即永久契约；主题 13 的 Must 项（M1–M7，合计约 24–37 人日 `[设计估算]`）已覆盖加载管线、补丁语义、稳定 ID/哈希、清单/事务启用、校验门禁；`R-CR` §2/§3/§6.6、`R-MM` §3.2 与草案 02 §7 已给出 RON overlay + 数据 DSL + 校验的 80% 设计，额外平台化是过度设计，小团队应先把 40 物种 demo 与玩法闭环跑通。
4. **核心冲突与裁判判定**：① **“已有研究是否已足够”**——足够支撑 P0，但不足以防 P1 之后的漂移（手写文档/常量/JSON Schema 与字段表多源）；裁判判定“**P0 直接落地已有研究，P1 才引入生成物，且生成物只覆盖稳定契约**”。② **热重载**——裁判判定“默认 `NewWorldOnly`；`SafeFields` 不进 P0/P1，仅在 P2 作为单机/编辑器/非确定性模式的离线原型，回放/联机禁用或记为外部输入”。③ **`wb_data` 改名**——D-03 与 R1 02 章任务书已把 `wb_data` 列入内核六 crate，裁判建议**不强制改名**：内容层就在 `wb_data`（或 `wb_data::content`）内实现，新增独立工具 crate `wb_content_gen` 与 `wb_mod`，避免全链改名成本；若主进程坚持语义更清晰，须一次性同步 02/20/23 章并保留 `wb_data` 别名。④ **探索报告的“方案 D”与任务书编号差异**——已在头部说明，裁判按任务书 A/B/C/D 裁决。
5. **与 I-01/I-02 的边界**：I-01 已裁决 B adopted（数据 DSL + Mod 数据 overlay + 类型/文档级端口预留）、C-lite deferred（不建 `wb_script`、不公开 ABI）；I-03 **不实现任何脚本 VM、不定义脚本钩子**，只负责 `mod.ron` 中 `content/patches/interactions/lang/ui` 段、只读 `ContentDb` 视图、`rule_hash` 中的内容部分与脚本元数据注册的 schema 校验端口（字段预留、P0–P2 不实现）。I-02 未裁决；若采纳，其权重表/行为参数作为**内容资产**由 I-03 的 schema/校验/哈希管理，推理运行时归 I-02 且默认关闭（`INBOX.md` idea-02 条目）。
6. **给主进程的建议裁决**：I-03 状态改为 `adopted`（方案 B 分阶段，P0 立即执行；P1–P3 写为带触发条件的路线图）；§6.2 的 15 条硬约束写入蓝图 02/12/13/14/20/23/27 章与 R1 任务书；把 §6.4 的待验证问题登记为 `experiment.md` 候选（优先 Q1/Q3/Q5/Q4）。
7. **成本口径**：P0 约 18–28 人日（含主题 13 的 M1/M2/M3/M7 合并；其中 I-03 增量 5–10 人日）、P1 约 10–16 人日、P2 约 10–18 人日、P3 ≥15–30 人日，均为 `[设计估算]`/`[推断]`，P0 可与 Must 项合并吸收，不新增独立里程碑。

---

## 1. 议题重述与范围

### 1.1 原始设想

`IDEAS_REGISTRY.md:7` 对 I-03 的登记是：“把‘生物/地形/物品/天气/规则/事件/UI 图标’全部收拢为一套稳定、版本化、可校验、可热重载、带 schema 与文档生成的内容 API（数据驱动 + 代码生成 + 沙箱脚本钩子 + 调试工具）”，潜在价值是“解决‘数百种生物 × 数万条规则’的可维护性与 Mod 生态；是 I-01 的基础设施”，风险是“过度设计、schema 演进成本、热重载复杂度”，关联蓝图 02、09、12、20、23 章，登记备注“open（部分由 content-creature-rules 研究覆盖）”。

探索报告 §1.1 把它拆成八个能力面：A Schema 定义、B 继承/覆盖/补丁、C 校验与报错、D 版本化与迁移、E 热重载与确定性、F 代码与文档生成、G 工具链、H Mod 内容扩展 API。本文沿用这八个能力面作为辩论的“事实清单”，避免“要/不要内容 API”这种无法裁决的整体命题。

### 1.2 拆成六个可分别裁决的子问题

与 I-01 辩论把议题拆成 Q1/Q2/Q3 的做法一致，本文把 I-03 拆成六个可以独立定价、独立分期的问题：

- **Q1（schema 与事实源）**：谁是 schema 的单一事实源？Rust 类型、外部 schema/IDL，还是双份？P0 是否只需要“Rust 类型 + RON + `deny_unknown_fields`”？是否把 `wb_data` 改名为 `wb_content`？
- **Q2（校验与诊断）**：校验做到哪一层（V0–V6 的哪几级进 P0）？是否全量收集、带 `file:line:col`/`path`/`did_you_mean`/`provenance`？是否做未读字段审计？错误结构如何固定以给 CI 与编辑器消费？
- **Q3（版本化与迁移）**：四轴（内容 schema / Mod 面向 API / Mod 自身存档 / 游戏与协议）是否现在全部引入？`migration.ron` 与 AST 层迁移链何时建？0.x 阶段是“硬切 + 明确报错”还是提前承诺 `api_version` semver？
- **Q4（热重载与确定性）**：默认档是什么？`SafeFields`（`#[hot]` 白名单 + `ArcSwap` + `DataRevision` + `HotDiff`）是否进入主线？回放/联机如何处理？
- **Q5（生成与工具链）**：代码生成、JSON Schema、文档生成、内容 lint、CSV/TOML 导入导出、只读检查器、可视化编辑器各自优先级与时机？
- **Q6（Mod 内容扩展 API）**：清单字段、依赖求解/事务启用、叠加顺序、补丁代数、冲突检测、命名空间、沙箱/体积/路径限制、`mod_data` 存档段；与 I-01 脚本清单的边界。

裁判在 §6 给出的建议是：**Q1/Q2/Q3（P0 最小部分）/Q6（P0 清单与补丁规范）现在做；Q5 的生成派生物与 Q6 的 overlay 校验在 P1；Q3 的迁移链、Q5 的 lint/CSV/检查器、Q4 的 SafeFields 原型在 P2；Q5 的可视化编辑器与任何热重载默认开启在 P3 或不做。**

### 1.3 议题边界与不在本辩论范围的事项

- **脚本 VM 与行为钩子**：I-01 已裁决 B adopted、C-lite deferred；C-04 冻结五条硬约束（`CONFLICT_ADJUDICATION.md` §C）。本辩论不讨论 Rhai/Luau/WASM 选型，不讨论“脚本能做什么”，只讨论 `mod.ron` 中 `scripts` 段字段预留与元数据注册 schema 的校验端口（`探索 §7`）。
- **小模型推理**：I-02 仍在探索/待辩论；本辩论只约定“若 I-02 采纳，权重表/行为参数作为内容资产由 I-03 管理，推理运行时不属于内容层”。
- **联机协议与锁步**：D-04 已裁决 P2 主机排序的确定性合作锁步；本辩论只引用 `content_hash`/`rule_hash` 握手与“热重载不得静默生效”。
- **美术/地图管线细节**：精灵/动画/调色板/地图编辑器的规格归 25 章、18 章；本辩论只讨论内容侧 `AssetId` 引用、资源清单（`assets/manifest`）与外部工具（LDtk/Tiled/Aseprite）的导入边界。
- **具体内容设计**：148 个候选生物清单、12 组 `CreatureDef` 字段、24 条示例规则、交互矩阵属于 `R-CR` 与 20 章；本辩论只引用其规模与结构作为论据，不重开内容设计。
- **已被探索报告 §6/§0 排除的路线**（正反双方均无异议）：外置 schema 当唯一事实源；YAML 主格式；生成全量 Rust 数据模型；热路径字符串查表；默认全量热重载；`#[serde(default)]` 式静默迁移；脚本进内容层；运行时代码执行/热补丁。

### 1.4 已冻结的硬约束与关键前提

1. **D-03 内核与 crate 结构**（`CONFLICT_ADJUDICATION.md` §D）：内核不用 ECS 当数据库；显式 SoA 列 + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列；ECS 仅存在于 `wb_app`（Bevy 视图层）；纯类型契约 crate `wb_api`；`wb_script` 只依赖 `wb_core + wb_api`（D-09）。R1 02 章任务书列出的内核六 crate 为 `wb_core`/`wb_world`/`wb_data`/`wb_path`/`wb_sim`/`wb_save`，新增 `wb_world::elem`、`wb_api`/`wb_mod`/`wb_script`/`wb_net`/`wb_narrative`（`R1_CHAPTER_BRIEFS.md:217-225`）。**模拟内核不依赖 Bevy**（探索 §2.8、§5.3）。
2. **C-04 五条硬约束**（`CONFLICT_ADJUDICATION.md` §C）：脚本只扩展四类（条件纯函数/权重数据/事务 Effect 回调/元数据注册）；每 tick 核心循环不调脚本；不得直接改世界或持有实体引用；只读快照 + 派生 RNG + 限时限调用沙箱 + 降级；VM 选型只做离线评估。
3. **I-01 裁决**（`CONFLICT_ADJUDICATION.md` §E；`I-01-scriptable-creature-api/verdict.md`）：B（数据 DSL + Mod 数据 overlay + 类型/文档级端口预留）adopted；C-lite deferred（不建 `wb_script` crate、不公开 ABI）；D deferred。裁决同时写明“核心 schema 高频变动，应先做内容、玩法闭环与数据 DSL”。
4. **性能基线**：默认档 1024²、2,000 具名个体 + 20,000 抽象乡民，单步 P95 ≤ 4 ms；实测 1024² 全量 CA 动态期 1.79 ms/tick（占 4 ms 预算约 45%），2048² 7.74 ms/tick（`prototype-results.md:20,25`）；`R-CR` §7.2 估算规则求值典型 0.35–0.7 ms/tick、P99 ≤ 1.5 ms 为 `[设计估算]`。内容加载/编译耗时尚未实测（探索 Q3 `[待验证]`）。
5. **原则**：`SHARED_CONTEXT.md` §0“合理最优：优先保证整体架构、核心循环、可玩闭环、性能基线、美术一致性；小部件不钻牛角尖”；`ideas/README.md:13`“不为‘新奇’而采纳”；`R1 任务书` 20 章下限 8,000 字、23 章下限 5,500 字（为最低要求，上不封顶）。
6. **规模口径**（沿用 `R-CR`，不另造数字）：148 个候选生物清单 → 目标 300–600 个图鉴可见物种；约 800–1,200 条手写规则 → 编译展开 16,000–33,000 条（含子句 40,000–60,000）；600 物种 × 约 80 行 ≈ 4.8 万行 RON，总量约 8 万–12 万行、4–6 MB 源文本（`R-CR` §3.5、§6.1；探索 §5.6 `[设计估算]`）。

---

## 2. 正方陈述：内容 API 体系是“数百物种 × 数万规则”的工程前提

**正方立场**：接受方案 B 的完整分期路线（P0→P1→P2，P3 后置），即“Rust 类型即 schema + RON + 加载期校验 + 生成派生物 + 受控热重载 + Mod overlay 校验”；承认 P2/P3 不是 MVP 刚需，但坚持 **P0 的校验/错误报告/未读字段审计与 P1 的生成派生物**是规模化的最低护栏，且越早做越便宜。

### P1 规模决定人工审阅不可持续：没有内容 API 就没有 300–600 物种

- **数量级**：`R-CR` §3.5 给出“约 800–1,200 条手写规则 → 编译后可求值规则 16,000–33,000 条（含子句约 40,000–60,000）”；§6.1 与探索 §5.6 给出 600 物种 × 约 80 行 ≈ 4.8 万行 RON、总量 8 万–12 万行、4–6 MB 源文本 `[设计估算]`。这个量级下，靠 grep/人工 review 保证“`diet.Prey` 引用的物种存在、`Hunt` 与 `diet` 对称、`habitat` 的群系 ID 存在、科技/营养级 DAG 无环”是不可能的。
- **先例的规模实证**：SS14 用 C# 原型类 + YAML 数据支撑 11,537 个实体原型、2,218 个 `.yml` 原型文件，并在 CI 中用 `Content.YAMLLinter` 起真实 server/client 双实例做 `ValidateDirectory` 与 `ValidateStaticFields`（`14-space-station-14:Content.YAMLLinter/Program.cs:81-110`；`reports/14-space-station-14/SUMMARY.md`）；CDDA 有 1,213 个 MONSTER 定义、827 处 `copy-from`，靠 `generic_factory` 的 `deferred` 延迟解析 + `finalize` 交叉校验 + `report_unvisited` 未读字段审计维持一致性（`18-cataclysm-dda:src/generic_factory.h:246-263,418-429`、`src/flexbuffer_json.cpp:14,249`；`reports/18-cataclysm-dda/SUMMARY.md`）。它们都不是“先堆内容、后补工程”，而是内容与加载器一起长出来。
- **“数万条规则”的承载结构**（探索 §5.6）：`KindTable`（按稳定 ID 排序后分配 `u16/u32` 稠密索引）+ `TagIndex`（位集/倒排）+ `RuleTable`（按 trigger 分组、组内按 `priority DESC, rule_id` 排序的扁平 `CompiledRule` 数组）+ `RefIndex`（正/反向引用）+ `pair_cache`（按 `DataRevision` 失效）。这些结构全部依赖“稳定 ID → 排序 → 索引 → 内容哈希”的不变量（探索 §3.2、§3.9）；若 P0 不把稳定 ID、命名空间、`data_hash` 与排序规则写死，P1 之后的索引、回放与联机握手都要返工。
- **量产目标**：`R-CR` §6.7 的目标是“常见物种 ≤0.5 人日、神话生物 ≤2 人日 `[设计估算]`；新增生物 1 个 `.ron`（40–120 行）+ 本地化 + 可选精灵、0 行 Rust”。这个目标只有在模板/继承、派生规则展开、加载期校验、`validate/lint/coverage` 命令齐备时才成立；否则每个物种的半天会耗在“错在哪一行、引用了谁不存在、为什么这条规则没触发”的排查上。

### P2 Mod 生态与长尾内容是第二条内容生产线

- `theme 13` 的 C10/C12/C16 与 `R-MM` §3 已经把 Mod 数据层的关键契约列清：稳定 ID 与内容哈希、实例只存 ID、四层版本兼容（`api_version`/`data_schema`/`save_schema`/`game_version`）、Mod 状态进 `mod_data` 段、下载默认禁用 + 显式启用 + 信任分级。Factorio 的 Mod 生态（`data.lua → data-updates.lua → data-final-fixes.lua` 三轮、依赖链深度 + 内部名自然序、记录“哪个 Mod 改了哪个原型”、`migrations/`；W-06/W-07）与 RimWorld 的 XPath 补丁/`MayRequire`（W-11/W-14）证明：**Mod 作者的生产力取决于加载器的可解释性与冲突处理，而不是引擎功能多少**。
- 没有稳定的 ID 命名空间（`base:` vs `mod_id:`）与显式补丁代数（Replace/Merge/Append/Prepend/Remove/Relative/When，`R-MM` §3.2.3），Mod 生态会重演 RimWorld“核心抽象被重定义”（W-10）与 Widelands“后加载者胜、`modify_unit` 不重算依赖缓存”（`13-widelands:src/logic/map_objects/description_manager.cc:132-180`）的兼容事故。
- 反过来说，Mod 是“数百物种”之外的长尾来源：若官方内容团队只能覆盖 300–600 物种，Mod 作者用 `patches/*.ron` + `interactions/*.ron` 做变体、平衡与联动，是内容规模的低成本补充（`theme 13` 决策树、`R-MM` §3.2.2）。这一切的前提是内容 API 先存在。

### P3 一致性与校验：把“运行期崩溃/静默失效”前移到加载期

- **未知字段必须报错**：`R-CR` §2.1 与 §6.6 已写死 `deny_unknown_fields`；`theme 13` 避坑 3 给出 `02-gaia-maker` 的 RON 冗余项被 serde 静默忽略且 0 测试的反例，以及 `10-project-porcupine` 的 `PrototypeMap.LoadPrototype` catch 后仍注册的坏定义反例（`PrototypeMap.cs:176-190`）。
- **未读字段审计**：`theme 13` C3 与避坑 2 指出 `27-neighborly` 的“字段声明了却不接线”（`DefaultJobRoleDef.requirements=[]` 硬编码）、`33-zhulu-rebuild` 的 `Offices.json`/`UiLayout.json` 零引用；CDDA 的 `JsonObject::report_unvisited()` 用访问位图在析构时报未读成员（`18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`），把“拼写错误/废弃字段”变成启动期可见问题。`R-CR` §2.6 与 `theme 13` C3 都把它列为必做。
- **全量收集与定位**：SS14 的 `ValidateDirectory` 返回 `Dictionary<string, HashSet<ErrorNode>>`（收集全部错误而非遇一即停，`IPrototypeManager.cs:419-439`）；KeeperRL 的 `PrettyInputArchive` 记录 token 的行/列并在错误中输出 `file:line:column`（`07-keeperrl:pretty_archive.cpp:8-12,255-258,378-436`）；RimWorld 把全部 Def 合并成一个大 XML，一处缺标签级联成满屏红错（W-10）——正方的结论是“按文件解析、错误隔离、全量收集、带行列与路径”，不是“合并文档”。
- **错误带建议**：worldbox-mcp 对未知资产 ID 附 Levenshtein `did_you_mean`（`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:146-147`），这是成熟且低成本的作者体验（探索 §3.4、§3.7）。`ContentDiagnostic { code, severity, file, line, col, path, def_id, message, suggestion, related, provenance }` 的固定结构（探索 §3.4）是 CI 与编辑器消费的前提。
- **补丁可解释性**：Factorio 记录“哪个 Mod 改了哪个原型”的历史（W-06）；逐鹿 `ModifierPipeline` 用 `(base+ΣAdd)×ΠMult` 与 `Reason` 字段做可解释 UI（`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:24-99`）；`explain <id>.<field>` 的 provenance 链让“这个值为什么是 58”可回答。正方承认 provenance 应仅在 debug/`--explain` 构建保留（探索 Q6），但“补丁来源可查”本身应在 P1 有。

### P4 工具化与文档生成：防漂移的最便宜手段

- **手写文档必然漂移**：DFHack 文档写 `LUA_MASKCOUNT,256` 而代码是 16384（`35-dfhack:library/LuaTools.cpp:509`；`reports/35-dfhack/SUMMARY.md`）；worldbox-mcp 的 `GetTileCommand` 描述包含未返回字段、`docs/architecture.md` 写 `HttpListener` 实为 `TcpListener`（`reports/32-worldbox-mcp/SUMMARY.md`）；逐鹿 `SplitEventsEnabled` 注释/代码/`default_config.json` 三方不一致（`theme 13` 避坑 6、17）。`R-CR` §2.2 的 12 组字段表若作为独立真源手写，迟早与 Rust 类型不一致。
- **生成派生物的成本远低于第二份真源**：从 Rust 类型（`schemars 1.2.3` 的 `#[derive(JsonSchema)]`，W-34/W-36）生成 `schema/*.schema.json`、`docs/content-reference.md`、`docs/content-fields.csv`、`content_ids.rs`、`loc_keys.txt`；CI 用 `content gen --check` 比对生成物与重新生成结果（对应 DF 的 codegen 零错门禁与 NeoForge datagen 入库检查，探索 §2.9、§2.4；`theme 13` S6 估算 4–8 人日）。
- **JSON Schema 的复用面**：同一份 JSON Schema 可给 VS Code 等 JSON Schema 编辑器、Web 图鉴、LLM 结构化输出约束（探索 §3.5、§4.1；W-30/W-31）；LDtk 直接发布 `JSON_SCHEMA.json` + QuickType 并列出 planned deprecations（W-31），说明“发布 schema + 弃用计划”是外部工具链可维护的成熟做法。
- **生成边界克制**：只生成 ID 常量/newtype、JSON Schema、文档参考、`loc_keys`、资源清单；不生成整份 Rust 数据模型（会与 Mod 动态数据冲突），不把内容值编进二进制（破坏 Mod 与热重载），不生成“大 switch”（`match` + 穷尽检查即可）（探索 §3.5）。内容调参只改 RON，不触发重编译。

### P5 内容量产对应 20 章的可验收交付

- `R1 任务书` 2.21 节对 20 章的要求包括：`CreatureDef`（定义头 + 12 组字段表）+ RON 主格式；`RuleDef(on, when, then, priority, weight, cooldown, tags, source)` + EBNF + 24 条示例（R-01…R-24）；148 行候选清单无缺列；“几百种/几万条”有可计算分解（模板 × 标签 × 批次数）；`wb_data` 最小原型验证计划（`validate()` 示例输出）；至少 10 个物种完整卡。验收项里的“`validate()` 示例输出”“24 条规则可解析”“148 行清单无缺列”直接依赖 P0 的校验器与错误结构；§2.2 的 12 组字段表要成为 Rust 文档注释的镜像，而非第二份真源（探索 §3.6）。
- `R-CR` §6.6 的三层门禁（L1 Schema/内容规则、L2 引用完整性/关系一致性/规则健康/数值 lint、L3 三组测试/smoke/规则覆盖/回归/内容回归）就是 P0–P2 的内容测试矩阵；`R-CR` §6.7 的 8 步制作管线（填模板 → 写 RON → 本地化 → 美术 → `validate` → `lint` → `smoke` → 入库）需要 CLI 面（`validate/lint/fmt/export/explain/coverage/gen --check`）才可执行，探索 §5.7 已把这些命令对齐到 8 步。
- 正方承认：P0 不做 lint 平衡、不做 CSV 导入、不做可视化编辑器也能交付 20 章；但**没有 `validate()` 与错误定位，20 章的“最小改动路径 ≤3 文件、0 行 Rust”只是纸面承诺**。

### P6 成本可控、可分期、可退出

- 主题 13 的 Must 项（M1 加载管线 5–8 人日、M2 继承/补丁语义 + 测试矩阵 3–5、M3 稳定 ID/内容哈希 2–3、M4 `wb_api` 四件套 4–6、M5 `wb_mod` 清单/依赖/事务启用 4–6、M6 存档 `mod_data` 3–4、M7 校验门禁与 CI 3–5；均 `[设计估算]`）合计约 24–37 人日，已经在 R1/蓝图规划内。I-03 的 P0 与 M1/M2/M3/M7 高度重叠，**增量主要是“错误结构/全量收集/未读字段审计/诊断渲染”，约 5–10 人日 `[设计估算]`**。
- P1 的生成派生物（S6 4–8 人日）+ overlay 校验/冲突报告（M5 的延伸）+ `mod_data`（M6）合计约 10–16 人日 `[设计估算]`；P2 的 lint/CSV/检查器/迁移链/SafeFields 原型约 10–18 人日 `[推断]`。每一阶段都有“关闭即回到上一阶段”的退出路径：不生成、不热重载、不做编辑器，游戏照常运行；内容层是纯数据与纯函数，不引入运行时风险。
- 正方承认：P3 可视化编辑器可能 ≥15–30 人日 `[推断]`，且需求未验证；不主张现在做。

### P7 版本化与迁移越早越便宜

- Minecraft 把 `data_pack_version` 与 `resource_pack_version` 独立递增（1.14 的 4 → 26.4 的 129/104，478 条版本记录，W-23），`data_version`（存档）独立递增；Factorio 用 `factorio_version` 只匹配一个主版本并用 `migrations/` 处理跨版本数据（W-06/W-07）；SS14 用 `migration.yml`（1,184 行）做旧 ID→新 ID/删除映射（`14-space-station-14:Resources/migration.yml:1-12`）。四轴正交（内容 schema / Mod 面向 API / Mod 自身存档 / 游戏与协议）不是学术洁癖，而是“改图标布局不该迫使模拟内容迁移”的工程必需（探索 §3.3）。
- 现在官方内容只有 40 个左右物种（`R-CR` §6.1：首批 40 → 二批 120 → 三批 300–500），`migration.ron` 几乎为空；**在 40 个物种时写入 `schema_version` 与 `migration.ron` 格式的成本近乎为零，在 600 个物种、已有玩家存档与第三方 Mod 之后再补，代价是重写存档与作者迁移**。正方不主张现在建完整 AST 迁移链，但主张 P0 就把 `CONTENT_SCHEMA_VERSION`、每个 `mod.ron` 的 `schema: 1`、稳定 ID 命名空间、`data_hash` 进存档头写进契约（探索 §5.5）。

### 正方让步（供交叉）

正方承认：① P2 的平衡 lint、CSV 导入导出、只读检查器与 P3 的可视化编辑器不是 MVP 刚需，需求未验证；② `SafeFields` 热重载是编辑体验优化，不是正确性必需，回放/联机下必须禁用或记为外部输入；③ 生成物有维护成本（`--check` 门禁、CI 时间、schema 与 RON 的编辑器体验差异），不能生成全量类型；④ 探索报告 §6.1 的“方案 D”在编号上与本任务书不同，且其中“I-01 脚本钩子”部分已被 I-01 裁决为 deferred，I-03 不应再承诺脚本层；⑤ `wb_data` 改名不是价值点，可以不改；⑥ 加载性能/内存（探索 Q3/Q9）、`HotDiff` 成本（Q4）、`schemars` 对 RON 枚举/newtype 的表达（Q2）均未实测，需 `experiment.md` 验证。

---

## 3. 反方陈述：先做玩法闭环与最小内容层，警惕“平台先行”

**反方立场**：支持“Rust 类型 + RON + 加载期校验 + 稳定 ID/hash”这一最小内核（≈方案 A），但反对在 P0/P1 阶段铺开代码生成、文档生成、JSON Schema、编辑器、迁移链与 `SafeFields` 热重载；主张按真实痛点演进，先把玩法闭环、40 物种 demo 与 20 章内容跑通，其余作为“有触发条件的后置项”。

### N1 过度设计与开发成本：内容平台不直接让游戏更好玩

- I-03 的登记包含八个能力面（探索 §1.1），探索报告给出的推荐路线又叠加了三档热重载、四轴版本、AST 迁移链、生成器、CLI 子命令面、游戏内检查器、调试桥、编辑器；`R1 任务书` 20 章下限 8,000 字、23 章下限 5,500 字，仅文档产出就是数万字。`theme 13` 的 Must 项合计 24–37 人日、Should 项合计 28–46 人日、Nice 项（WASM/Lua/Mod 浏览器/资产分发；不含视范围而定的 N5）另计 31–47 人日 `[设计估算]`。小团队的总预算有限，而 `SHARED_CONTEXT.md` §0 的原则是“优先保证整体架构、核心循环、可玩闭环、性能基线……不为小部件牺牲整体”。
- 编辑器与内容平台是典型的“投入在现在、收益在未来、且收益依赖内容规模”的能力：只有 40 个物种、尚无第三方作者时，可视化编辑器与 Web 图鉴没有用户；`DEMO_VALIDATION_PLAN.md`（`INBOX.md` 2026-12-17T22:10 条目）的 Demo V1–V6 尚未跑通，`prototype/render-demo/results/` 仍为空、`prototype/script-bench` 不存在，此时把资源投向内容平台是倒置的。
- 主题 13 避坑 19 直接警告“一次性把热重载/卸载/多人同房做满：资源/插件生命周期问题拖垮主线”，并以 `31-neomodloader` 不可卸载、`14-space-station-14` 版本 API 不承诺稳定、`34-worldbox-multiplayer` 晋升自愈复杂度高为证。

### N2 schema 演进与迁移负担：过早承诺 API 就是永久负债

- I-01 裁决已写明“**核心 schema 高频变动，应先做内容、玩法闭环与数据 DSL**”（`I-01-scriptable-creature-api/verdict.md`）。`R-CR` §2.2 的 12 组字段表、§3.2 的规则 DSL 仍在草案阶段（大量 `[建议]`），20 章尚未成文；此时把 `CONTENT_API_VERSION = "1.0.0"` 写进 `mod.ron` 并承诺 semver，等于在字段还会改名/增删的时期给第三方作者一个会碎的契约。
- 四轴版本（探索 §3.3）与 AST 层迁移链（`migrate_vN_to_vN+1` 纯函数 + 旧 fixture 金样 + `migrated/<vN>/` 产物）本身是长期维护资产：每个 `CONTENT_SCHEMA_VERSION` 要保留 fixture、写迁移测试、在 CI 跑 `migrate-test`（探索 §4.6）；`theme 13` C12 也承认“迁移链需要测试与旧档金样，多人严格模式必须拒绝任何不匹配”。在 0.x 阶段，**“硬切 + 明确报错”**（`探索 §3.3` 自己也承认 `0.x` 可硬切）比维护一条空迁移链更诚实。
- `migration.ron` 的 ID 改名/删除表在只有官方 base 时可后补：SS14 的 1,184 行 `migration.yml` 是在 11,537 个原型、多年积累后形成的（`14-space-station-14:Resources/migration.yml:1-12`），不是第一天写出来的。

### N3 代码生成与动态加载的复杂度：收益被高估、维护被低估

- **schema 生成对 RON 的覆盖存疑**：探索 Q2 自认未验证 `schemars 1.2.3` 对 RON 枚举变体（`Effect::Heal{..}`）、`Q12` newtype、`deny_unknown_fields` 的 JSON Schema 表达是否满足编辑器与 LLM 工具需要；RON 本身编辑器支持弱（探索 §5.2 已列弱点①），JSON Schema 只能约束“导出的 JSON 视图”，不是 RON 文件的实时补全/校验。要获得真正的 RON 编辑体验，仍需 `validate --watch` 或自研 LSP——前者已有，后者是另一个平台工程。
- **生成物过期门禁的 CI 成本**：DF-structures 的 129 个 XML（65,398 行）→ XSLT/Perl 生成 C++/Lua，靠 `data-definition.xsd` + CI 尺寸 diff 才守住一致性（探索 §2.9；`36-df-structures:StructType.pm:72-100`）；NeoForge datagen 产物入库 + CI 检查（探索 §2.4）。这些都是“生成器 + 守护”的长期成本；小团队在 schema 每月都变时，`content gen --check` 会成为高频失败点。
- **`content_ids.rs` 的反直觉成本**：生成官方 ID 常量意味着每次新增/删除官方物种都要重新生成并触发依赖该 crate 的重编译；探索 Q13 自认“是否需要给官方 ID 生成编译期常量”未定。热路径用稠密索引（按稳定 ID 排序后分配）已在 `KindTable` 解决，编译期常量只对“代码里硬编码引用官方 ID”的少量场景有价值，不值得为此增加生成链。
- **动态加载与生成的边界容易混**：生成全量 Rust 数据模型会与 Mod 动态数据冲突（Mod 必须能新增实例），探索 §3.5 已明确“不生成完整数据模型”；但一旦有生成器，团队很容易滑向“生成 serde 结构/生成 match 分支”，与“Rust 类型是唯一事实源”形成双源。

### N4 热重载与确定性冲突：默认不做才是成熟项目的常态

- **先例**：Factorio 的原型阶段只在启动时跑、运行期 `data` 不可访问（W-06）；CDDA `finalize` 后只读、无热重载（探索 §2.2）；RimWorld 重启加载（探索 §2.6）；Widelands 的 `modify_unit` 事后不重算依赖缓存是明确反例（探索 §2.3）。SS14 的热重载要求所有依赖原型的缓存订阅 `PrototypesReloaded`（`PrototypeManager.cs:341-369`），Minecraft 的 `PreparableReloadListener` 提醒离开世界后旧数据过期/内存泄漏（W-17），Bevy 的 `AssetEvent` 重载会同时影响所有句柄（W-24/W-26）。**热重载是“所有缓存所有者都要配合”的全局契约，漏一个就出现半新半旧世界。**
- **确定性与回放**：`data_hash` 变化必然改变 `rule_hash`；回放固定 `data_hash`，热重载在回放中要么禁用要么记为 `ExternalInput::HotReload { revision, data_hash }`（`R-MM` §3.2.5；探索 §3.8）；联机中权威端变更 `content_hash` 需重握手或重启，不允许半新半旧。这些都是额外的产品语义与测试面。
- **成本与收益不对称**：`SafeFields` 需要 `#[hot]` 字段标注、`HotDiff` 字段级 diff（600 物种/30k 规则上的耗时未测，探索 Q4）、`ArcSwap<ContentDb>`、`DataRevision` 失效全部派生缓存（UI 文本/图标、AI 感知缓存、`pair_cache`、规则索引）、`Fact::DataHotReloaded`、以及“实例只存 `ContentId`”的纪律。换来的只是单机作者改名字/图标/数值不用重开世界——**这是体验优化，不是正确性或内容量产的瓶颈**。默认档 `NewWorldOnly`（草案 02 §7 已有“热重载只影响新世界”）已经够用。

### N5 小团队先做玩法闭环：Demo 与内容清单优先于平台

- `SHARED_CONTEXT.md` §0 的“合理最优”与 §1 的产品目标（“每个生物/人都有自己的理由，可点开查一生”）都指向：先把 40 物种 demo、生态 smoke、个体一生与“点开查一生”跑通，再谈平台。`R-CR` §6.6 的三层门禁与 §6.7 的 8 步管线已给出内容作者的最小工作流；`theme 13` 的 M1–M7 已覆盖加载管线、补丁语义、稳定 ID/哈希、`wb_api`、`wb_mod`、`mod_data`、校验门禁——这些是 Must，而 P1/P2 的生成/文档/编辑器/lint 是 Should/Nice。
- `01-需求与约束` 只把 Mod 脚本接口列为 MAY（`I-01 debate.md` 引用 `01:98-113`）；`R1 任务书` 23 章任务书写明“联机/Mod 是 SHOULD/可选架构扩展，不写进 MUST 主线”（`R1_CHAPTER_BRIEFS.md` 2.24）。I-03 的 Mod 扩展 API 同样应遵循这一分层：P0 只保证 base 内容与最小 `mod.ron`/patch 规范，不承诺工坊、编辑器与完整冲突治理。

### N6 已有研究是否已经足够：RON overlay + 数据 DSL + 校验覆盖了 80%

- **已有覆盖**：`R-CR` §2（`CreatureDef` 定义头 + 12 组字段 + RON 主格式/TOML/JSON 导出 + 加载 8 步 + 本地化）、§3（`RuleDef` 五元组 + 闭集 `Condition`/`Effect` + 求值语义 + 五类规则载体 + “数万条”展开公式 + 静态校验与确定性）、§6.6（L1/L2/L3 三层门禁）、§6.7（制作管线与最小改动面）；`R-MM` §3.2（目录与 `mod.ron` 清单、`PatchOp` 八种语义、五阶段加载管线、校验清单、热重载三档表、`mod_data` 段）；`theme 13` M1–M7（加载管线/继承补丁测试矩阵/稳定 ID 与哈希/`wb_api` 四件套/`wb_mod` 事务启用/`mod_data`/校验门禁）；草案 02 §7 已有“`Species(...)` RON 片段 + `validate()` 四条 + 热重载只影响新世界”。
- **尚未覆盖的只是“工程外环”**：JSON Schema 生成、Markdown/CSV 字段参考、`content_ids.rs`、`--check` 门禁、`lint` 平衡规则、CSV 单向导入导出、只读检查器、`explain/conflicts`、可视化编辑器、`SafeFields` 热重载。这些正是探索报告 §3.5–§4 的增量。反方认为：**它们是有价值的，但不是 P0 的必要条件；把它们一次性塞进 P0/P1 会把“已有研究足够”变成“重复造轮子 + 镀金”**。
- 反方也承认已有研究有缺口：`R-CR` §6.6 的 L1/L2 校验“加载期 `panic!` + 输出所有错误”的写法、错误码/行列/did_you_mean/JSON 输出没有定稿；`R-MM` §3.2.4 的校验清单没有错误结构；`theme 13` M7 的 `--validate-mods` 没有约定输出格式。**所以反方支持 P0 补上“错误结构 + 全量收集 + 未读字段审计 + 稳定错误码”，反对 P0 补上生成/文档/编辑器/热重载。**

### N7 先例反证：平台先行的代价被低估

- DF-structures 的 IDL 生成路线（129 文件 6.5 万行 XML → XSLT/Perl → C++ 布局/反射/`find(id)`/Lua 元数据）是“外部 schema 优先”的极端样本，代价是生成器维护、字段顺序即布局、调试生成代码更难（探索 §2.9；`theme 13` C14）；本项目用 Rust 类型即 schema 可避开 XSLT/Perl 层，但一旦引入“生成 + 门禁 + 多目标”，复杂度会沿同一方向增长。
- LDtk 发布 `JSON_SCHEMA.json` + QuickType 并列出 planned deprecations（W-31），说明外部 schema 也有版本弃用负担；Tiled JSON Map Format 1.12.2、Aseprite CLI JSON（W-32/W-33）都是外部工具的版本契约——它们适合地图/美术，不适合替代内核内容格式。
- 闭源宿主的运行时编译/反射路线（`31-neomodloader` 的 Roslyn + publicized 程序集，`ModCompileLoadService.cs:1051-1071`；`32-worldbox-mcp` 的反射）是“宿主没有稳定扩展点”的不得已，不是自研应该模仿的目标（`theme 13` C15、避坑 11）。反方以此提醒：**平台能力一旦先于玩法，就容易为了“功能齐全”引入高维护组件**。

### N8 风险不对称：宁可少承诺，按真实痛点演进

- 校验过严/报错格式/迁移链出错会阻断作者（`R-MM` §3.2.4 的 `--mods.lax` 正是为此）；生成物与 schema 不同步会让 CI 频繁红；热重载会引入“半新半旧”事故；迁移链会在每次 schema 变更时增加维护面。相反，**晚一点做 P1/P2 的代价是可控的**：只要 P0 把稳定 ID、命名空间、`schema_version` 字段、`data_hash` 与补丁代数写死，生成物、迁移链、编辑器都可以后补而不推翻 P0。
- 反方主张的裁决措辞：**采纳方案 A 作为 P0 的全部内容（再加“错误结构 + 未读字段审计 + 稳定 ID/`schema_version`/`data_hash` + 叠加/补丁规范”），把 P1–P3 写成“有触发条件的路线图”，不进入当前里程碑承诺；`wb_data` 不改名；不建 `wb_content_gen` 独立 crate 直到 P1 触发；热重载维持 `NewWorldOnly`。**

### 反方让步（供交叉）

反方承认：① 只有 P0 的“最小校验”而不写错误结构/未读字段审计，会在 100+ 物种时立刻返工，所以 P0 必须把 `ContentDiagnostic` 与全量收集做进去；② `schema_version` 字段与 `migration.ron` 的**文件格式**现在写入成本极低，可以预留（但不建完整 AST 迁移链）；③ P1 的 JSON Schema/ID 常量生成在“首个第三方 Mod 或内容二批”出现时是合理的，反方反对的是“P0 就做”；④ P2 的平衡 lint 在内容作者 ≥2 人时是刚需；⑤ `SafeFields` 若只做单机编辑器原型，风险可控，但不应进默认构建与联机。

---

## 4. 逐项交锋（10 项）

### 交锋 1：分层与事实源（Rust 类型 SSOT vs 外部 schema/IDL；`wb_data` 改名）

- **正方**：成熟体系没有一家把“schema 文件”当唯一事实源：SS14 的 YAML 字段由 C# 原型类/组件类定义并反射校验（`IPrototypeManager.cs:424`）；Minecraft 用 Java `Codec`/`RecordCodecBuilder`（W-19）；Bevy 用 `#[derive(Asset, Reflect)]`（W-24/W-26）；Godot/Unity 用 `Resource`/`ScriptableObject`（W-27/W-28）。外部 schema 优先的 DF/LDtk 必须配生成器 + XSD/CI 守护（探索 §2.9、§3.1）。因此应坚持 **Rust 类型即 schema、RON 是序列化形态、JSON Schema/文档/ID 常量由类型生成**；并建议 `wb_content` 取代 `wb_data`（可留 `wb_data` re-export 别名）。
- **反方**：Rust 类型即 schema 没有争议；争议在“是否改名”。D-03 与 R1 02 章任务书已把 `wb_data` 写入内核六 crate，`R-CR` 与 20 章接口契约也写 `wb_data::validate()`；改名会牵动 02/20/23 章、`wb_api` 依赖表、CI `cargo tree` 断言与所有引用文档，收益只是语义更顺。主题 13 的 M1 直接写 `wb_data` crate（`theme 13` M1），并未要求改名。
- **裁判判定**：**事实源采纳正方**——Rust 类型是唯一 schema，RON 是主序列化，JSON Schema/文档/ID 常量是派生物，不维护第二份手写字段表；`R-CR` §2.2 的 12 组字段表改写为“Rust 文档注释的镜像/生成物”。**命名采纳反方**——不强制改名：内容层在 `wb_data` 内实现（建议内部模块 `wb_data::content` 或直接分层 `schema/parse/inherit/patch/validate/index/hash`），工具生成器作为独立 crate `wb_content_gen`（或 xtask），`wb_mod` 负责清单/叠加/热重载/诊断渲染。若主进程坚持 `wb_content`，必须一次性同步 02/20/23 章与 R1 任务书并保留 `pub use wb_data` 别名；不推荐“双名长期并存”（探索 §5.3 自己也指出前作“双真源”教训）。

### 交锋 2：版本化方案（四轴正交 vs 最小 `schema_version` + 硬切）

- **正方**：四条轴独立：`CONTENT_SCHEMA_VERSION`（内容文件格式）、`CONTENT_API_VERSION`/`SCRIPT_API_VERSION`（Mod 面向 API，semver）、`save_schema`（每个 Mod 自身存档）、`GAME_VERSION`/`SAVE_FORMAT_VERSION`/`data_hash`（游戏与协议）（探索 §3.3；`theme 13` C12；`R-MM` §3.5.1）。证据：Minecraft 把 data pack 与 resource pack 版本独立递增（125/98 个值，W-23），`data_version` 独立；Factorio 的 `factorio_version` 只匹配主版本（W-07）；SS14 `migration.yml` 证明“ID 映射迁移”与“结构迁移”是两种工具；Bevy/Godot 的热重载只解决“重读”，不解决迁移（探索 §0 第 3 条）。四轴应在 P0 写进 `mod.ron` 与内容包头。
- **反方**：四轴的方向对，但**现在只能冻结“字段名与含义”，不能冻结“值”与兼容承诺**。I-01 裁决明说核心 schema 高频变动；20 章尚未成文，12 组字段与规则 DSL 还会改。`api_version: "^1.0"` 一旦写进模板并允许第三方发布，就会把每次破坏性变更变成 semver 主版本 + 迁移说明 + 社区兼容测试。`migration.ron` 的 1,184 行是多年积累（SS14），不是 P0 产物；AST 层迁移链（探索 §3.3、§5.5）应等到**首个真实破坏性变更**之前再建（P2），现在只需“预留 `schema: 1` 字段 + `CONTENT_SCHEMA_VERSION = 1` 常量 + 无迁移则拒绝并报错”的硬切规则。
- **裁判判定**：**折中，按阶段落**。P0：`CONTENT_SCHEMA_VERSION: u32 = 1`、`mod.ron` 必须显式 `schema: 1`（官方 base 可缺省）、`migration.ron` 文件格式与 `retired_ids` 规则写入契约、`data_hash`/`rule_hash`/`content_hash` 定义与进存档头/握手、`GAME_VERSION`/`SAVE_FORMAT_VERSION` 沿用 12 章；**不发布 `api_version` semver 承诺，`0.x` 阶段明确“硬切 + 明确报错”**（探索 §3.3 自己允许）。P1（首个第三方 Mod 或公开 Mod 文档时）：冻结 `CONTENT_API_VERSION = "1.0.0"` 与四轴不匹配处理表。P2（首个破坏性 schema 变更前）：AST 层迁移链 + 旧 fixture 金样 + `migrate-test`。禁止 `#[serde(default)]` 静默兼容（探索 §3.3；术语表 T47）。

### 交锋 3：RON schema + 代码生成 vs 动态解析（生成什么、何时生成）

- **正方**：RON 主格式 + 加载期动态解析是数据层的正确形态（Mod 可动态加实例）；代码生成只生成“稳定且值得编译期约束”的契约：`content_ids.rs`（官方 ID 常量/newtype）、`schema/*.schema.json`、`docs/content-reference.md`、`docs/content-fields.csv`、`loc_keys.txt`、`assets/manifest.json`；不生成全量 Rust 模型、不把内容值编进二进制（探索 §3.5；`theme 13` S6）。生成物进版本库 + `content gen --check` 门禁（DF codegen 零错、NeoForge datagen 入库，探索 §2.4、§2.9）；JSON Schema 给 VS Code/Web 图鉴/LLM 结构化输出（W-30/W-31/W-36）。成本 4–8 人日 `[设计估算]`（`theme 13` S6）。
- **反方**：探索 Q2 未验证 `schemars` 对 RON 枚举/newtype 的表达；RON 编辑器支持弱，JSON Schema 只对“导出的 JSON 视图”有用，对 RON 文件本身不是补全/实时校验；`content_ids.rs` 会造成“增删官方 ID 即重编译”，探索 Q13 自认未定；`--check` 门禁在 schema 高频变动期是 CI 噪声源。反方主张：**P0 不做任何生成；P1 先做最便宜的 `schema --out`（JSON Schema）与文档生成，观察是否真的被编辑器/LLM/Web 使用，再决定是否生成 `content_ids.rs`；永远不生成全量类型。**
- **裁判判定**：**采纳反方时机、采纳正方边界**。P0 不做代码生成/文档生成（`R-CR` 字段表仍以 Rust 文档注释为真源，手写文档只允许“概念指南”类，并接受在 P1 被生成物替换）；P1 生成四类：JSON Schema、Markdown/CSV 字段参考、`loc_keys.txt`、`content_ids.rs`（`content_ids.rs` 是否保留由 Q13 实测决定，若保留则明确“仅 ID 常量、不含字段值、内容调参不重编译”）。`--check` 门禁在 P1 与生成物同日上线；生成物与 `--check` 失败即 CI 阻断。**不生成**：完整 Rust 数据模型、内容值二进制、枚举大 switch（探索 §3.5）。注意：生成 JSON Schema 前先做 Q2 小实验，若 `schemars` 表达不足，P1 可退化为“手写 JSON Schema 模板 + 测试断言与 Rust 类型同步”，但仍不建第二份字段真源。

### 交锋 4：热重载范围与时机（默认档、`SafeFields`、回放/联机）

- **正方**：热重载要分档而不是全有或全无（探索 §0 第 4 条、§3.8）：`NewWorldOnly`（默认）→ `SafeFields`（仅 `#[hot]` 字段/展示资源，`ArcSwap<ContentDb>` + `DataRevision` 失效全部派生缓存 + `HotDiff` 判定）→ `RestartRequired`（schema/增删定义/规则/脚本变化）。先例：SS14 `ReloadPrototypes` + `PrototypesReloaded`（`PrototypeManager.cs:341-369`）、Minecraft `PreparableReloadListener`（W-17）、Bevy `file_watcher` + `AssetEvent`（W-24/W-25）；反例：Widelands `modify_unit` 不重算依赖缓存（探索 §2.3）。`SafeFields` 让内容作者改名字/图标/数值不必重启，对“数百物种”的调参效率有实际价值；回放/联机禁用或记为外部输入即可（`R-MM` §3.2.5）。
- **反方**：默认档 `NewWorldOnly` 在草案 02 §7 已存在，**P0/P1 无需新增任何东西**。`SafeFields` 的成本被低估：`#[hot]` 标注、`HotDiff` 在 600 物种/30k 规则上的耗时未测（Q4）、`ArcSwap` 换包要求所有缓存所有者按 `DataRevision` 失效（SS14 的教训是“漏一个就旧引用”，Minecraft 提醒离开世界后数据过期/泄漏，W-17）、实例只存 `ContentId` 的纪律需要全代码审计、`Fact::DataHotReloaded` 与回放外部输入语义需要产品裁决。Factorio 运行期原型不可改（W-06）、CDDA `finalize` 后只读（探索 §2.2）说明“不做热重载”不影响成为成功的内容驱动游戏；主题 13 避坑 19 警告不要一次性做满。`SafeFields` 是体验优化，不是正确性必需，且只对单机/编辑器有意义。
- **裁判判定**：**采纳反方时机**。默认 `NewWorldOnly`（P0 起写死）；`SafeFields` **不进 P0/P1**，仅在 P2 作为 `feature = "hot_reload"`、默认关闭的离线原型，且限定：单机 + 编辑器/调试模式 + `HotDiff` 白名单（无增删定义、无规则拓扑变化、仅 `#[hot]` 字段）+ `DataRevision` 失效 + `Fact` 记录；**回放/联机一律禁用或记为 `ExternalInput::HotReload { revision, data_hash }`，不得静默生效**；schema/规则/增删定义/脚本字节码变化一律 `RestartRequired`。资源（美术/音频）热重载可在 `wb_app` 展示层独立做（Bevy `AssetEvent` 思想，只改 `presentation_hash`，不影响 `data_hash`），不属于内容层 P0/P1。

### 交锋 5：schema 演化与迁移（AST 迁移链 vs 硬切 + 报错）

- **正方**：迁移在未类型化 AST 层（`ron::Value` 或自建 `ContentValue`）做 `vN→vN+1` 再按最新类型解析；迁移函数只读旧值、返回新值、不原地改源文件；结果写到 `migrated/<vN>/` 供核对；禁止 `#[serde(default)]` 掩盖必填缺失；`migration.ron`（`old_id → new_id | null`）处理 ID 改名/删除，读档时按 `MissingContentPolicy`（默认 `Fail`，单机可降级）（探索 §3.3、§5.5）。先例：SS14 `migration.yml`、Factorio `migrations/` + `on_configuration_changed`、Minecraft DataFixer（W-06/W-23）。存档头记录 `data_hash`、`CONTENT_SCHEMA_VERSION`、`migration_table_hash`、`mod_set_hash`、`rule_hash`；读档时相同直接加载、可迁移则迁移并写 `Fact::ContentMigrated`、否则拒绝并提示缺失内容。
- **反方**：方向正确但时机应后置。AST 层迁移链的 API（`ContentValue` 形态、迁移函数注册、错误定位）尚未原型（探索 Q11 `[待验证]`）；每加一个版本要保留 fixture、写迁移测试、在 CI 跑 `migrate-test`；在 0.x 且无公开 Mod 时，“硬切 + 明确报错 + 旧档提示缺失内容”成本更低、更诚实。`migration.ron` 的格式可以现在写进契约（空表），但迁移链、`MissingContentPolicy` 与 `Fact::ContentMigrated` 应等到**首个真实破坏性变更或首个公开存档**再实现（P2）。
- **裁判判定**：**折中**。P0：写死“禁止 `#[serde(default)]` 静默兼容”；`CONTENT_SCHEMA_VERSION` 与 `migration.ron`（`Vec<(old_id, Option<new_id>)>`）格式进入契约；存档头记录 `data_hash`/`CONTENT_SCHEMA_VERSION`/`rule_hash`；0.x 阶段策略 = 硬切 + 明确报错（列出缺失/旧版文件与字段）。P2 触发条件：首个 `CONTENT_SCHEMA_VERSION` 递增或首个公开可分发存档/Mod 之前，必须完成 AST 迁移链 + 旧 fixture 金样 + `migrate-test` + `migration.ron` 读档映射 + `MissingContentPolicy`。不提前承诺 `api_version` semver（见交锋 2）。

### 交锋 6：Mod 覆盖与冲突检测（叠加顺序、补丁代数、interactions、同 ID 规则）

- **正方**：叠加顺序必须写死：`base → official_overrides → mods（依赖深度 + mod_id 自然序）→ interactions（最后加载）→ user（本地、不进哈希/联机）`；每层内文件按相对路径字节序、文件内按声明序；最终排序写入 `DataPack` 元数据并参与 `data_hash`（探索 §3.10；`theme 13` C2/C7/C8；`R-MM` §3.2.2）。补丁代数为闭集：`Replace`（整字段/整元素替换，数组也整体替换）、`Merge`（仅结构体递归）、`Append`/`Prepend`、`Remove`、`Relative`（固定 `(base+add)*mul`，与逐鹿 `ModifierPipeline` 同构，`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:24-99`）、`When(HasMod/ContentExists)`、`New`（必须带命名空间）。冲突检测：同 ID 重复定义未标 `override: true` → Error 并列两处 `file:line`；补丁目标/路径不存在 → Error + `did_you_mean`（strict）或 Warning（lax）；`incompatible_with` 命中 → Error；`content conflicts` 列出“被多个层修改的字段”及最终来源；`explain <id>.<field>` 给 provenance 链（探索 §3.4、§3.10；`R-MM` §3.2.3/§3.2.4）。先例：Factorio 记录“哪个 Mod 改了哪个原型”（W-06）、CDDA `mod_interactions` 最后加载（`18-cataclysm-dda:src/init.cpp:567`）、RimWorld `loadBefore/After`/`forceLoad*`/`incompatibleWith`/`MayRequire`（W-12/W-14）、SS14 `PartialDirectory(path, index)` 顺序索引（W-01）、`31-neomodloader` 的 `ModEnablePlan` 事务式启用/回滚（`ModDepenSolveService.cs:84-109`）。
- **反方**：这些规范属于 P0 的“语义写死”，反方同意写入 `R-MM`/23 章；但**冲突检测工具（`conflicts`、`explain`、provenance、`incompatible_with` 强制、`When` 条件求值）与事务式启用计划是 P1 工程**，P0 只需“strict 模式下同 ID 重复/补丁目标缺失报错 + 两处 `file:line`”。`When` 条件加载在官方 base 无 Mod 时无用；`interactions` 层在第一个“Mod 改 Mod”的案例出现前可以只在目录约定中预留。依赖求解按 semver 范围求解是 `theme 13` 自己提醒的“别过度设计（先按区间校验）”（`theme 13` M5 风险行）。
- **裁判判定**：**语义 P0 写死、工具 P1 落地**。P0：五层顺序、补丁代数、列表默认整体替换、命名空间（`base:` vs `mod_id:`，Mod 不得写 `base:` 或他人命名空间）、同 ID 需 `override: true`、strict 下目标缺失为 Error、`mod.ron` 最小字段（`id/name/version/schema/depends`）；P0 不做 `conflicts/explain` CLI、不做 `interactions` 实际加载（仅目录预留）、不做 `When`（P1 与 `R-MM` overlay 校验一起）。P1：`wb_mod` 清单完整字段（`api_version/game_version/save_schema/optional_depends/load_after/incompatible_with/trust`）、三色 DFS + Kahn + 事务式启用/回滚（与 `theme 13` M5 合并，4–6 人日）、`conflicts`/`explain`/provenance（仅 debug/`--explain`）、`interactions` 最后加载、`When` 加载期求值进 `data_hash`、路径规范化/禁 `..`/单 Mod 体积与文件数上限（`R-MM` §3.5.3 的 64 MiB 口径）、新下载默认禁用（`31-neomodloader:services/ModDownloadService.cs:204-227`）。

### 交锋 7：校验错误报告（V0–V6 分层、全量收集、错误码/行列/`did_you_mean`/provenance）

- **正方**：校验分 V0 语法/类型（RON `SpannedError{code, span}` + `Position{line,col}`，W-35；`serde_path_to_error` 给 `path`，W-34）、V1 定义结构（ID 语法/唯一/命名空间、`abstract` 不可实例化、`extends` 无环、patch 目标存在、变体/阶段名唯一、数值区间）、V2 引用完整性（正向 + 反向 `RefIndex`，报告“谁引用了不存在的谁”）、V3 语义不变量（`Hunt ⇔ diet.Prey`、`Pack`/`Symbiosis` 双向、科技/营养级 DAG 无环、`habitat ⊆ biomes`、规则 `on` 事件已注册、`weight/priority/cooldown` 范围、无恒真/恒假、模板存在）、V4 审计/警告（未读字段、废弃字段、不可达规则、孤立定义、重复本地化、过期模板）、V5 平衡/内容 lint、V6 运行前 smoke（探索 §3.4；`R-CR` §6.6）。错误结构固定为 `ContentDiagnostic { code, severity, file, line, col, path, def_id, message, suggestion, related, provenance }`；错误码分段 `E1xxx` 语法/类型、`E2xxx` 结构/继承、`E3xxx` 引用、`E4xxx` 语义、`E5xxx` 补丁/Mod、`E6xxx` 迁移/版本、`W7xxx` 审计/平衡；全量收集（按 `(layer, mod_id, path, line)` 排序，上限如 200 条 + 汇总）；终端用 `miette`/`ariadne`，CI/编辑器用 `--format json`；`did_you_mean` 用 Levenshtein（worldbox-mcp `AssetCatalog.cs:146-147` 的成熟做法），阈值按 ID 长度自适应、最多 3 个候选；`--lax` 仅 Mod 作者开发期降级且禁入多人严格房（探索 §3.4、§3.7；`R-MM` §3.2.4）。
- **反方**：V0–V6 全做是平台工程；P0 只需 V0 + V1 + V2 的核心（ID 唯一/命名空间、`extends` 环、patch 目标、引用可达）+ 未读字段审计 + `ContentDiagnostic` 结构 + 行列/`path` + JSON 输出。V3 语义不变量与 `R-CR` §6.6 的 L2 关系一致性重叠，可随内容规则落地逐条加入；V5 平衡 lint 是 P2；V6 的 smoke/replay/eco-run 属 14/26 章既有测试，不是内容 API 的新增。`provenance` 在 P0 无补丁可解释（官方 base 无 Mod），应仅 debug/`--explain` 构建保留（探索 Q6）。`did_you_mean` 对字段名拼写错误可由 serde 错误 + 字段清单静态给出，成本低；对 ID 引用错误需要 ID 集合，P0 已有。错误码表一旦发布就是作者可见契约，应先小（E1/E2/E3/W4），不要一次定义 7 段 50 个码。
- **裁判判定**：**P0 做 V0+V1+V2 核心 + 未读字段审计 + `ContentDiagnostic` + JSON 输出 + `did_you_mean`（ID/字段）+ 稳定错误码（先 E1–E3 + W4，预留 E5/E6 段）**；V3 语义不变量与 20 章规则/交互矩阵同步落地（P0 末到 P1 初）；V5 平衡 lint 放 P2（默认 warning、CI 可升 error）；V6 归 14/26 章既有门禁，不在内容 API 重复定义。全量收集与“按文件解析、不合并大文档”从 P0 起就是硬约束（RimWorld 级联红错反例，W-10）。`provenance` 仅 debug/`--explain`（P1 与补丁/Mod 一起）；`--lax` 规则随 `R-MM` §3.2.4 写入 23 章。

### 交锋 8：工具链优先级（lint / 文档生成 / CSV / 只读检查器 / 可视化编辑器）

- **正方**：优先级应为 **校验器/CLI/`--check`/JSON Schema/文档生成 > CSV/TOML 单向导入导出/本地化检查/只读检查器 > 游戏内调试检查器/调试桥 > 可视化编辑器**（探索 §0 第 10 条、§4.1）。证据：Godot Inspector/Unity `ScriptableObject` 是引擎内编辑器的标杆（W-27/W-28），但建立在类型稳定 + 引擎内建序列化之上，不适合无头内核；LDtk/Tiled/Aseprite 的外部工具路线更适合美术/地图侧（W-31/W-32/W-33）；表格双向同步会冲突、丢注释/结构，只能“CSV 单向导入生成 `generated/*.ron` patch + `generated_from` 哈希 + `--dry-run/--check`，禁止双向同步”（探索 §4.3）。`R-CR` §6.7 的 8 步管线与探索 §5.7 的 CLI 面已对齐：`new/fmt/validate/lint/explain/coverage/test/gen --check`。
- **反方**：文档生成的价值在“字段参考”这一层，而 `R-CR` §2.2 已有一份字段表；P0 直接用它写 20 章即可，生成器（P1）应等字段表稳定。CSV/TOML 导出对策划/平衡有价值，但 `R-CR` §2.5 已给 TOML/JSON 等价示例；单向导入（`import --csv` → `generated/*.ron` patch）在 P2 前不是刚需。只读检查器/调试桥与 `R-MM` §3.6 的调试面、`theme 13` S5（5–8 人日）重叠，应归 23 章/调试面统一做，不在 I-03 另起。可视化编辑器（≥15–30 人日 `[推断]`）在作者需求验证前不做；若做，必须由生成的 JSON Schema 驱动，避免第二套 schema（探索 §4.1）。
- **裁判判定**：**按正方优先级、按反方时机**。P0：`wb_headless content validate`（strict/json/watch 可后置）、`fmt`、`new species|rule|biome` 脚手架（可选）、`hash`；`--watch` 可在 P0 末作为 `notify` 防抖的轻量功能（2–3 人日 `[推断]`）。P1：`schema --out`、`docs`、`ids --check`、`loc-check`、`export --json`、`gen --check`、`explain`（debug）、`conflicts`；CSV/TOML 导出（单向）与 `import --csv`（生成 patch，`--dry-run/--check`）放 P2；游戏内只读内容检查器与调试桥的 `content.*` 命令归 23 章调试面（`R-MM` §3.6）在 P1–P2 统一实现，I-03 只提供 `ContentDb` 只读查询 API 与 `ContentDiagnostic` 渲染函数。可视化编辑器 P3，不承诺。

### 交锋 9：与 I-01 脚本层 / I-02 小模型 / 13 章 / 20 章的职责边界

- **正方**：边界按探索 §7 的“边界铁律”：I-03 负责内容数据是什么、如何加载/校验/版本化/生成/工具化；I-01 负责脚本运行时/沙箱/预算/Intent；共享 `mod.ron`（I-03 解释 `content/patches/interactions/lang/ui` 段，I-01 解释 `scripts` 段）、只读 `ContentApi`（`get_*`/`by_tag`/`rules_for`/`loc`/`hash`/`revision`）、`rule_hash`（`data_hash` + 模拟内核版本 + 核心常量 + 脚本字节码哈希）、`Fact`（统一事件流）。I-03 给 I-01 的接口：`ContentDb` 只读视图 + 选择器校验（`apply_to` 引用的物种/标签 ID 必须存在）+ 元数据注册 schema（脚本 Mod 想新增 work/event/node 类型，必须在 `content/meta/*.ron` 声明并由 V1–V3 校验）；I-01 给 I-03 的接口：脚本字节码/源码哈希进 `rule_hash`、脚本清单/ABI 版本进 Mod 依赖求解、脚本故障 `Fact` 与内容诊断统一进调试面板；脚本不参与 `data_hash` 但参与 `rule_hash`。I-02 若采纳，其权重表/行为参数是内容资产（schema/校验/哈希由 I-03 管），推理运行时归 I-02 且默认关闭（`INBOX.md` idea-02 建议）。13 章负责性能预算/基准（内容加载/编译/规则求值指标进 13 章）；20 章负责内容数据大全（`CreatureDef`/`RuleDef`/交互矩阵/148 清单/三层门禁），I-03 提供其工程层（schema/加载/校验/生成/CLI）。
- **反方**：I-01 已裁决 C-lite deferred、不建 `wb_script`、不公开 ABI（`I-01 verdict.md`）；因此 I-03 **不应在 P0–P2 实现任何脚本元数据注册校验或 `scripts` 段解析**，只在 `mod.ron` 注释中写“`scripts` 段归 I-01 未来扩展”，避免“为不存在的功能建接口”。I-02 未裁决，权重表资产化同样只在 I-02 采纳后按需加入 schema，不提前设计。13 章/20 章是 R1 的写作任务，I-03 只应产出“可被回填的结论与接口”，不应替它们写章节正文（`AGENT_BRIEF` 权限纪律）。另外，20 章 `R-CR` 已有 `validate()` 与三层门禁，I-03 应“增强”而不是“替换”：保持 `CreatureDef`/`RuleDef` 字段名与 `R-CR` 一致，避免 20 章与 02 章出现两套类型名。
- **裁判判定**：**采纳反方收紧**：I-03 的 P0–P2 **不实现脚本元数据注册、不解析 `scripts` 段、不建 `wb_script`**；`mod.ron` 只定义 `content/patches/interactions/lang/ui` 与 `schema`/依赖字段，并在 23 章写明“`scripts` 段字段由 I-01 将来定义、I-03 只做共存校验（未知顶层段在 strict 下报错需预留白名单）”。共享契约仍按探索 §7 写入 02/13/20/23/27 章：`ContentApi` 只读视图、`rule_hash` 组成、`Fact` 统一、`data_hash` 不含脚本、`rule_hash` 含脚本字节码哈希（为 I-01 未来留位）。I-02 的权重表作为“P3/条件项”：若 I-02 采纳，I-03 增加 `weights/*.ron` 或 `behavior_params` 字段的 schema/校验/哈希；当前不设计。13 章回填内容加载/编译基准与预算；20 章回填 schema/校验/CLI/管线，字段名以 `R-CR` 为准（I-03 不另造 `CreatureDef` 字段）。

### 交锋 10：实现成本与时机（人日、哪些延后、`wb_data` 与 `wb_content_gen`）

- **正方**：P0 可与 `theme 13` Must 项合并（M1 5–8 + M2 3–5 + M3 2–3 + M7 3–5 = 13–21 人日 `[设计估算]`），I-03 增量（错误结构/全量收集/未读字段审计/诊断渲染/CLI `validate/fmt`）约 5–10 人日 `[推断]`；P1 的 S6（4–8）+ M5（4–6）+ M6（3–4）+ 文档/JSON Schema/`explain/conflicts` 增量约 10–16 人日 `[设计估算]`；P2 的 S3（4–6）+ 检查器/调试桥（与 S5 重叠）+ lint/CSV/迁移链约 10–18 人日 `[推断]`。分期摊到 M0–M4，不集中爆发；每阶段可退出。**不要现在做 P3 编辑器（≥15–30 人日 `[推断]`）。**
- **反方**：这些估算都是 `[设计估算]`，且主题 13 的 Must 合计 24–37 人日本身已是不小的投入；若 P1 的生成/文档/JSON Schema 与 P2 的 lint/CSV/迁移链都进主线，总额可能到 50–70 人日，挤占内容量产与性能优化。反方要求：**P1/P2 只在触发条件命中后批准，且在 `experiment.md` 里先验证 Q1/Q2/Q3/Q4/Q5 再投入**；P0 的增量应控制在 ≤10 人日 `[推断]`，并优先复用 `R-CR`/`theme 13` 的现成设计（不重写字段表、不另起 crate 名）。
- **裁判判定**：**采纳反方预算纪律**。P0 增量 ≤10 人日 `[推断]`、与 M1/M2/M3/M7 合并；P1 触发后 10–16 人日 `[设计估算]`；P2 触发后 10–18 人日 `[推断]`；P3 不排期。P0 不建 `wb_content_gen` 独立 crate（P1 触发时再建，或先以 `wb_headless content gen` 子命令实现）；`wb_data` 不改名（见交锋 1）；`experiment.md` 只在 P1 触发或主进程批准时写，优先 Q1/Q3/Q5/Q4（探索 §8）。

---

## 5. 方案矩阵与分期

### 5.1 A / B / C / D 对比矩阵

> 说明：本表按主进程辩论任务书的定义编号。A=仅最小 RON schema + 加载校验；B=分阶段（P0→P1→P2→P3）；C=一步到位完整内容平台；D=引入现成资产管线/编辑器框架（`bevy_asset`/HotReload、LDtk/Tiled、外部工具链）。探索报告 §6.1 的“方案 D（混合，推荐）”≈ 本表 B 的完整路线（不含已 deferred 的 I-01 脚本层）。

| 维度 | A：仅最小 RON schema + 加载校验（不做代码生成/文档生成/编辑器） | B：分阶段（P0→P1→P2→P3；**推荐**） | C：一步到位完整内容平台 | D：引入现成资产管线/编辑器框架 |
|---|---|---|---|---|
| 范围 | Rust 类型 + RON + `deny_unknown_fields` + `extends`/patch 最小语义 + V0–V2 校验 + 未读字段审计 + 错误带 `file:line:path` + 稳定 ID + `data_hash`；不做生成/文档/lint/CSV/迁移链/热重载/编辑器 | P0（同 A 并含 `ContentDiagnostic`/错误码/全量收集/`schema_version` 字段/叠加与补丁规范）；P1（ID 常量/JSON Schema/Markdown/CSV 参考/`loc_keys` + `--check` + Mod overlay 校验/冲突/`explain` + `mod_data`）；P2（内容 lint、CSV/TOML 单向导入导出、迁移链与 fixture、只读检查器、`SafeFields` 离线原型）；P3（可视化编辑器/Web 图鉴，后置） | A + B 全部能力一次性交付 + 完整四轴版本 + AST 迁移链 + 三档热重载默认可用 + 自研 Web/桌面编辑器 + 可能含脚本元数据注册/在线图鉴 | D1：`bevy_asset`/HotReload 作内容加载器；D2：LDtk/Tiled 作地图/关卡编辑器、Aseprite CLI 导出精灵；D3：外部 JSON Schema 编辑器（VS Code 等）驱动内容编辑；D4：外部工具链整体替代 RON 主格式 |
| 成本 | 与 `theme 13` M1/M2/M3/M7 合并，约 13–21 人日 `[设计估算]`（I-03 增量约 3–6 人日 `[推断]`） | P0 约 18–28 人日（含 Must 合并，I-03 增量 5–10 `[推断]`）；P1 约 10–16 `[设计估算]`；P2 约 10–18 `[推断]`；P3 ≥15–30 `[推断]`；合计 P0–P2 约 38–62 `[设计估算]`，摊到 M0–M4 | ≥80–150 人日 `[推断]`，需独立排期与长期维护（生成器/编辑器/迁移链/热重载/测试） | D2 导入适配约 3–6 人日 `[推断]`（归 18/25 章）；D3 随 P1 的 `schema --out` 几乎零成本；D1 展示层镜像约 2–4 人日 `[推断]`（可选）；D4 不可取 |
| 收益 | 立刻支撑 20 章内容与 40 物种 demo；校验/定位/未读字段审计到位；零运行时负担、零额外维护；确定性风险最低 | 终态完整且每步可验证：P0 解决“写对”，P1 解决“工具与 Mod 可协作”，P2 解决“规模化调参与迁移”，P3 解决“非文本作者”；生成物防文档/常量漂移；Mod 生态有正式入口 | 终态最完整；若一次做对可省分期协调成本 | D2/D3 借成熟工具（LDtk 1.5.3 的 JSON Schema + QuickType、Tiled 1.12.2 JSON、Aseprite `--data`，W-31–W-33）覆盖地图/美术/编辑体验，避免自研 |
| 风险 | 规模到 600 物种/3 万规则时：手写文档/字段表/ID 常量漂移；无 JSON Schema/工具链；无迁移链，首次改名即破档；Mod 无冲突报告；错误格式若现在不固定，P1 返工 | 分期边界漂移（P0 里偷做 P1、或 P1 拖延）；生成物与 schema 不同步（靠 `--check` 门禁）；`schemars` 对 RON 表达不足（Q2）；迁移链/SafeFields 成本未测（Q4/Q11）；P3 编辑器需求未验证 | 早期 schema 高频变动导致返工；编辑器锁定错误 schema；热重载/迁移链/确定性问题提前爆发；挤占玩法闭环与内容量产；违反“合理最优、不为小部件牺牲整体”；平台先行、玩法空心 | D1：`bevy_asset` 生命周期/热重载与确定性内容哈希、Mod 命名空间/补丁/版本化不匹配，且内核不依赖 Bevy（D-03）；D4：YAML/外部格式解析歧义与工具链自建（探索 §5.2）；D2：外部格式版本漂移（LDtk planned deprecations）与未校验导入产生悬空 `AssetId` |
| 对确定性/性能影响 | 无运行时影响；加载期校验/哈希在启动预算内（耗时 `[待验证]`） | P0/P1 同 A；P2 的 SafeFields 仅编辑器/单机原型；回放/联机禁用或记外部输入；生成物不进二进制 | 若含默认热重载/编辑器运行时，风险最高 | D1 若进内核会引入非确定性资产生命周期；D2/D3 不影响模拟内核 |
| 时机 | 现在（M0–M1） | **P0 现在**；P1 内容二批/首个 Mod 或资料片；P2 首个破坏性 schema 变更/作者 ≥2 人；P3 需求验证后 | 不早于 P2，且应拆解为 B 的分期 | D3 随 P1；D2 随 18/25 章；D1 仅 `wb_app` 展示层可选；D4 不采用 |
| 裁判判定 | **作为 P0 的底线采纳**（但必须包含 `ContentDiagnostic`/错误码/全量收集/未读字段审计/`schema_version` 字段，否则不完整） | **推荐（主裁决）** | **不推荐**（拒绝；可视为 B 的终态描述，不得一次性实施） | **部分吸收**（D2/D3 吸收；D1 仅限展示层、不作内容主加载器；D4 拒绝） |

### 5.2 B 的分期明细（裁判建议）

#### P0（现在，M0–M1）：最小强类型 RON + 校验 + 错误报告 + 未读字段审计

**交付物**：

1. `wb_data` 内容层：核心 Def（至少 `CreatureDef`、`BiomeDef`、`ItemDef`、`RuleDef`、`StateTableDef`，其余随 20 章/04/05 章补齐）的 Rust 类型；`#[serde(deny_unknown_fields)]`；RON 主格式；`extends`（单父默认、多父显式顺序、列表整体替换）、`abstract`、`variants`/`stages` 展开；闭集 `PatchOp`（Replace/Merge/Append/Prepend/Remove/Relative/When/New）语义写死并有测试矩阵（与 `theme 13` M2 合并）。
2. 加载管线：scan → parse（`ron::SpannedError` 行列）→ inherit（`deferred` 队列 + 环检测）→ expand → index（稳定 ID 字节序排序 → 稠密索引；`TagIndex`/`RuleTable`/`RefIndex` 最小版）→ validate（V0/V1/V2 核心）→ hash（`source_hash`/`data_hash`/`rule_hash`/`content_hash`）→ 冻结只读 `ContentDb(Arc)`（探索 §5.6 管线；`theme 13` M1）。
3. 校验与诊断：`ContentDiagnostic` 结构（`code/severity/file/line/col/path/def_id/message/suggestion/related`）；全量收集（按 `(layer, mod_id, path, line)` 排序，上限 200 + 汇总）；错误码先定 E1xxx（语法/类型）、E2xxx（结构/继承）、E3xxx（引用）、W4xxx（未读字段/审计），预留 E5xxx（补丁/Mod）、E6xxx（迁移/版本）、W7xxx（平衡）；`did_you_mean`（ID/字段）；终端人读渲染（`miette`/`ariadne` 任一，feature 可选）+ `--format json`；未读字段审计（字段消费清单 + 测试比对，`R-CR` §2.6、`theme 13` C3）；`--lax` 仅开发期降级并禁入多人严格房（写入 23 章）。
4. 稳定 ID 与哈希：`namespace:local_id` 语法；官方 `base:`、Mod 仅 `mod_id:`；`abstract` 不可实例化；`migration.ron` 文件格式与 `retired_ids` 规则写入契约（空表）；`CONTENT_SCHEMA_VERSION = 1`；`mod.ron` 最小字段（`id/name/version/schema/depends`）；`data_hash` 规范化（BTreeMap/排序 Vec、禁 `f32/f64` 进模拟语义、排除纯展示字段到可选 `presentation_hash`）；`data_hash`/`rule_hash` 进存档头与联机握手（与 12 章对齐）。
5. 叠加与补丁规范：五层顺序 `base → official_overrides → mods（依赖深度 + mod_id 自然序）→ interactions → user`；每层内文件按相对路径字节序；同 ID 重复定义未标 `override: true` → Error（列两处 `file:line`）；strict 下补丁目标/路径缺失 → Error + `did_you_mean`；列表默认整体替换；`interactions` 目录预留（P1 才实际加载）；`When` 语义写入文档（P1 实现）。
6. CLI（`wb_headless content ...`）：`validate [--strict|--lax] [--format json] [--watch 可选]`、`fmt`、`hash`、`new species|rule|biome`（可选脚手架）、`diff <a> <b>`（可选）。
7. 测试与 CI：内容测试夹具（最小内容包 + 每错误码 ≥1 个错误样例，golden diagnostics）；`proptest` 覆盖补丁代数与继承合并边界；`data_hash` 跨平台（Windows + Linux）golden；`R-CR` §6.6 的 L1/L2 核心项进 CI；`theme 13` M7 的 `--validate-mods` 与 MOD-T 用例对齐。

**成本**：与 `theme 13` M1/M2/M3/M7（13–21 人日 `[设计估算]`）合并后 P0 合计约 18–28 人日 `[设计估算]`，其中 I-03 增量（诊断结构/全量收集/未读字段审计/`did_you_mean`/CLI）约 5–10 人日 `[推断]`。**不做**：JSON Schema/ID 常量/文档生成、CSV/TOML 导入导出、平衡 lint、迁移链、`SafeFields`、游戏内检查器、调试桥、编辑器、脚本元数据注册。

**退出/降级**：若校验器/诊断导致加载耗时超预算（探索 Q3 目标 <300 ms debug / <100 ms release `[设计估算]`，`[待验证]`），优先并行解析（rayon）+ 按文件错误隔离，而不是砍掉全量收集；若 `--format json` 与终端渲染耦合，拆成 feature（`diagnostics-fancy` 可选，探索 §5.3）。

#### P1（触发后）：生成派生物 + Mod overlay 校验 + 文档/JSON Schema

**触发条件（满足任一）**：① 官方内容进入二批（约 120 物种）或首次出现“同一字段在两处手写不一致”的漂移事故；② 首个第三方 Mod/资料片或首次公开 Mod 文档（需要 `mod.ron` 完整字段与 overlay 校验）；③ 20 章成文后需要 `validate()` 示例输出/字段参考/JSON Schema 给 Web 图鉴或 LLM 工具（`R1 任务书` 20 章验收）；④ 主进程排期允许 10–16 人日 `[设计估算]`。

**交付物**：

1. 生成器（`wb_content_gen` 独立 crate 或 `wb_headless content gen` 子命令）：`schema --out`（`schemars` JSON Schema；先做 Q2 验证）、`docs`（Markdown/CSV 字段参考，从 Rust 文档注释生成）、`ids`（官方 ID 常量/newtype；是否保留按 Q13）、`loc_keys`；`--check` 门禁进 CI；生成物进版本库；**不生成**全量 Rust 模型/内容值二进制/大 switch。
2. Mod overlay 校验：`mod.ron` 完整字段（`api_version/game_version/save_schema/optional_depends/load_after/incompatible_with/trust`）；三色 DFS + Kahn 分层 + 事务式启用/回滚（`theme 13` M5，4–6 人日）；`interactions/*.ron` 最后加载；`When(HasMod/ContentExists)` 加载期求值进 `data_hash`；`content conflicts` 报告“被多个层修改的字段及最终来源”；`explain <id>.<field>`（debug/`--explain` 构建保留 provenance，探索 Q6）；`incompatible_with` 命中 → Error；`--lax` 与严格房规则写入 23 章；路径规范化/禁 `..`/单 Mod 体积与文件数上限（`R-MM` §3.5.3 的 64 MiB 口径）；新下载默认禁用（`theme 13` C16）。
3. 存档 `mod_data` 段：`BTreeMap<ModId, ModData{schema_version, state}>`；未知命名空间原样保留；写经 `save.before/load.after`；原子写（`theme 13` M6，3–4 人日；与 12 章段表对齐）。
4. 本地化：Fluent `.ftl` 主格式；键 `creature.<id>.name` 等；`loc-check`（zh-CN/en 缺键、占位符一致、未使用键警告）；`export --json`；`CONTENT_API_VERSION = "1.0.0"` 与四轴不匹配处理表（在首个第三方 Mod 前冻结）。
5. V3 语义不变量随 20 章规则落地：关系对称、DAG 无环、规则引用、`weight/priority/cooldown` 范围、恒真/恒假、模板存在。

**成本**：10–16 人日 `[设计估算]`（S6 4–8 + M5 4–6 + M6 3–4 + 文档/JSON Schema/`explain/conflicts` 增量，部分重叠）。**不做**：平衡 lint、CSV 导入、迁移链、SafeFields、编辑器、脚本元数据注册。

#### P2（触发后）：内容 lint + 批量导入导出 + 迁移链 + 只读检查器 + SafeFields 原型

**触发条件（满足任一）**：① 首个 `CONTENT_SCHEMA_VERSION` 破坏性变更或首个公开可分发存档/Mod（必须先有迁移链）；② 内容作者 ≥2 人、平衡调参频繁或出现“缺图/缺键/数值爆炸到运行期才炸”（lint/CSV 刚需）；③ 有明确的单机作者需求要求“改数值/图标不重启”（`SafeFields` 原型）；④ 主进程排期允许 10–18 人日 `[推断]`。

**交付物**：

1. 迁移链：AST 层（`ron::Value`/`ContentValue`）`migrate_vN_to_vN+1` 纯函数 + 旧 fixture 金样 + `migrate-test`；`migration.ron` 读档映射 + `MissingContentPolicy`（默认 `Fail`，单机可降级）；`Fact::ContentMigrated`；迁移产物写到 `migrated/<vN>/`（探索 §3.3、§5.5；Q11 先验证）。
2. 内容 lint（V5）：平衡/覆盖/资源/本地化（`R-CR` §6.5/§6.6；探索 §4.2）；默认 warning、`--severity-map` 可升 error；退出码 0/1/2；`content coverage`（规则命中统计，配 26 章沙盒地图）；`content balance`。
3. 批量导入导出：`export --json/--toml/--csv`（可调参子集）；`import --csv --kind species`（`--dry-run`、`--force`、`--check`；生成 `patches/generated/*.ron`，带 `generated_from` 哈希；**禁止双向同步**，探索 §4.3）；本地化 CSV 导出/导入。
4. 只读检查器与调试桥内容面：游戏内内容浏览器（按 Kind 搜索/过滤/标签、字段值 + 来源 + 反向引用、实时校验错误列表）；调试桥 `content.list/get/explain/validate/reload`（仅单机 SafeFields、本地回环 + token + 准入闸 + 有界队列，复用 `R-MM` §3.6 结论）；归 23 章调试面统一实现，I-03 提供只读查询 API 与诊断渲染。
5. `SafeFields` 离线原型（`feature = "hot_reload"`，默认关闭）：`#[hot]` 标注、`HotDiff` 白名单（无增删定义、无规则拓扑变化、仅展示/纯调参字段）、`ArcSwap<ContentDb>` + `DataRevision` 失效全部派生缓存 + `Fact::DataHotReloaded`；回放/联机禁用或记 `ExternalInput::HotReload`；先测 Q4（HotDiff 在 600 物种/30k 规则上的耗时）再决定是否保留；**不进默认构建、不进联机**。

**成本**：10–18 人日 `[推断]`（S3 4–6 + lint/CSV/迁移链/检查器增量；检查器与 S5 重叠部分归 23 章）。**不做**：可视化编辑器、脚本层。

#### P3（后置、不承诺）：可视化编辑器 / Web 图鉴

**触发条件**：P1 的 JSON Schema 已被真实外部工具（VS Code/Web 图鉴/LLM 工具）消费；出现 ≥3 名非技术作者或明确的内容团队需求；主进程单独立项 ≥15–30 人日 `[推断]`。**形态**：由生成的 JSON Schema 驱动，不自建第二套 schema；优先 Web/本地 JSON 编辑器（编辑 JSON 视图再导出 RON patch），不自研 LSP；若做自研编辑器，必须先做“导入/导出往返测试 + schema 一致性门禁”。

### 5.3 升级/降级条件（写进蓝图 23 章与 R1 任务书的“重访信号”）

**P0 → P1（满足任一，且主进程批准排期）**：

- 内容进入二批（约 120 物种）或 20 章成文；或
- 首个第三方 Mod/资料片/公开 Mod 文档出现；或
- 出现一次真实的手写文档/字段表/ID 常量与代码不一致的漂移事故；或
- 20 章验收需要 `validate()` 示例输出、JSON Schema 或字段参考（`R1 任务书` 2.21）。

**P1 → P2（满足任一）**：

- 首次 `CONTENT_SCHEMA_VERSION` 递增或首个公开存档/Mod（**迁移链为强制前置**）；或
- 内容作者 ≥2 人、平衡调参频繁、`lint` 误报/漏报有真实样本；或
- 单机作者提出“改名字/图标/数值不想重启世界”的具体需求且 Q4 基准通过；或
- 需要 CSV/表格给策划批量调参（Q12 有真实样本）。

**P2 → P3**：

- JSON Schema 已有真实外部消费者；非技术作者 ≥3 名或内容团队有明确编辑器需求；主进程单独立项。

**降级/退出条件（任一命中，回到上一阶段）**：

- P0 校验/诊断导致默认档加载超预算（探索 Q3 目标 `[待验证]`）或 `--format json` 不稳定；
- P1 生成物 `--check` 频繁失败且无法在一个迭代内稳定（说明 schema 未稳定，暂缓生成，改回手写字段表 + 人工检查）；
- P2 `HotDiff` 在目标规模上耗时不可接受、或缓存失效出现“半新半旧”事故、或回放/联机确定性回归失败 → 关闭 `SafeFields`，保持 `NewWorldOnly`；
- P2 迁移链在 fixture 上出现静默丢字段 → 立即停止发布该 schema 版本，修复迁移并补金样；
- 任何阶段作者上手成本高于手写 RON/现有工具 → 回退到上一阶段。

### 5.4 D 的适用边界（外部工具与资产框架）

- **D1（`bevy_asset`/HotReload 作内容加载器）——拒绝**：内核不依赖 Bevy（`SHARED_CONTEXT.md` §1、D-03；探索 §2.8 明确“模拟内核不依赖 Bevy，所以只能借鉴其 Handle/事件/热重载设计，不能直接依赖 `bevy_asset` 做内容加载”）；`bevy_asset` 的 `Handle` 不是强引用、资产可卸载、热重载会同时影响所有句柄（W-24/W-26），与“内容定义不可变 + `data_hash` 确定性 + Mod 命名空间/补丁/版本化”不是同一层问题。可选：`wb_app` 在展示层把 `ContentDb` 镜像为 Bevy 资产（`AssetEvent` 驱动 UI/精灵刷新，只影响 `presentation_hash`），约 2–4 人日 `[推断]`，不属 I-03 主路线。
- **D2（LDtk/Tiled/Aseprite）——吸收到 18/25 章**：地图/关卡/精灵/动画属于美术与地图管线；LDtk 发布 `JSON_SCHEMA.json`/`MINIMAL_JSON_SCHEMA.json` + QuickType 并列出 planned deprecations（W-31），Tiled 有 JSON Map Format 1.12.2（W-32），Aseprite CLI 支持 `--data <json>`/`--format json-hash|json-array`/`--script`（W-33）。内容侧只写 `AssetId`（`sprite`/`icon`/`palette`/`sfx`），资源清单 `assets/manifest` 由 `wb_headless assets pack` 生成并校验（探索 §4.5）；导入适配与版本锁定由 18/25 章负责，I-03 提供 AssetId 存在性与清单 schema 校验。
- **D3（JSON Schema 驱动的外部编辑器）——吸收到 P1**：`wb_headless content schema --out schema/` + `content export --json` 让 VS Code/Web 图鉴/LLM 工具使用生成的 JSON Schema（探索 §4.1）；这是“低成本获得编辑器体验”的正解，不需要自研 LSP/桌面编辑器。
- **D4（外部工具链整体替代 RON 主格式）——拒绝**：YAML 解析歧义、无类型直连；JSON 无注释、枚举需自造 tag；TOML 表达嵌套枚举/变体别扭；自定义文本 DSL（KeeperRL 式）工具链全自建（探索 §5.2；`R-CR` §2.3）。RON 主格式 + JSON 导出 + TOML/CSV 单向导入 + Fluent 本地化保持不变。


---

## 6. 裁判结论建议

### 6.1 推荐路线（给主进程的裁决建议）

**建议裁决：`adopted`——采纳方案 B（分阶段）；方案 A 作为 P0 底线并补齐错误诊断；方案 C 不推荐；方案 D 仅吸收 D2/D3（外部地图/美术工具与 JSON Schema 编辑体验），拒绝 D1/D4。**

建议措辞：

> 采纳 I-03 的**方案 B（分阶段内容 API）**：**P0 现在执行**——Rust 类型即 schema、RON 主格式、最小强类型定义 + `extends`/补丁闭集语义、加载期校验（V0–V2 核心 + 未读字段审计）、`ContentDiagnostic` 全量收集与 `file:line:col + path + 稳定错误码 + did_you_mean`、`--format json`、稳定 ID 命名空间、`CONTENT_SCHEMA_VERSION = 1`、`migration.ron` 格式预留、`data_hash`/`rule_hash`/`content_hash`、五层叠加顺序与补丁规范、`mod.ron` 最小字段；**P1 触发后执行**——生成派生物（JSON Schema/Markdown/CSV 字段参考/`loc_keys`，`content_ids.rs` 视 Q13）+ `--check` 门禁、Mod overlay 校验/冲突报告/`explain`、`interactions` 最后加载、`When` 条件、存档 `mod_data` 段、本地化检查、`CONTENT_API_VERSION` 冻结；**P2 触发后执行**——内容 lint、CSV/TOML 单向导入导出、AST 迁移链与 fixture、只读内容检查器（与 23 章调试面统一）、`SafeFields` 热重载离线原型（默认关闭、仅单机/编辑器）；**P3 后置**——可视化编辑器/Web 图鉴。**不采纳**一步到位平台（C）；**不把** `bevy_asset`/HotReload 当内容主加载器；LDtk/Tiled/Aseprite 仅用于 18/25 章的地图/美术侧；`wb_data` 不改名（内容层在 `wb_data` 内实现，P1 触发时新增工具 crate `wb_content_gen`）；**不实现**脚本 VM/脚本元数据注册（I-01 C-lite deferred，只保留 `mod.ron` 的 `scripts` 段共存规则与 `rule_hash` 端口）。I-03 登记状态改为 `adopted`（P0 立即；P1–P3 为带触发条件的路线图）。

**理由浓缩**：正方在“规模决定工程层必要、错误报告/未读字段审计/稳定 ID/哈希必须现在做、生成派生物防漂移、版本化越早越便宜”上论据成立且与 I-01 B adopted、`theme 13` Must、`R-CR` §6.6/§6.7、R1 20 章验收直接衔接；反方在“P1 生成/文档、P2 lint/CSV/迁移链/SafeFields、P3 编辑器不是 MVP 刚需，早期 schema 高频变动，平台先行会挤占玩法闭环与内容量产”上论据在当下更强。B 的分期恰好同时满足两边：**P0 把不可逆的契约（ID/命名空间/schema 版本字段/哈希/补丁语义/错误结构）写死，P1–P3 只做可后补的派生物与工具，每阶段可退出。**

### 6.2 必须遵守的硬约束清单（写入蓝图）

1. **单一事实源**：Rust 类型是唯一 schema；RON 是主序列化形态；JSON Schema、Markdown/CSV 字段参考、ID 常量、`loc_keys`、资源清单均为派生物并由 `--check` 守护；不维护第二份手写字段表/外部 IDL 为唯一真源；`R-CR` §2.2 的 12 组字段表是 Rust 文档注释的镜像。
2. **命名与 crate 归属**：`wb_data` 保留为内容层（schema/parse/inherit/patch/expand/validate/index/hash/db/api）；`wb_content_gen` 为 P1 触发的生成工具（或先做 `wb_headless content gen` 子命令）；`wb_mod` 负责清单/依赖/事务启用/叠加/热重载编排/诊断渲染；`wb_sim` 只依赖只读 `ContentDb` API；`wb_data` 不依赖 Bevy/`wb_sim`/`wb_mod`；`wb_script` 不建（I-01 裁决）。
3. **schema 版本号**：`CONTENT_SCHEMA_VERSION: u32 = 1`；每个 `mod.ron` 必须显式 `schema: 1`（官方 base 可缺省）；破坏性变更 +1；`PRESENTATION_SCHEMA_VERSION` 可选独立（改图标/UI 布局不迫使模拟内容迁移）；0.x 阶段硬切 + 明确报错；禁止 `#[serde(default)]` 静默兼容必填字段缺失（术语表 T47）；P2 前建好 AST 迁移链（首个破坏性变更/公开存档前为强制）。
4. **稳定内容 ID**：`[a-z][a-z0-9_]*(\.[a-z0-9_]+)*:[a-z][a-z0-9_]*`；官方 `base:`（可省略，规范化为 `base:`），Mod 只能 `mod_id:`，不得写 `base:` 或他人命名空间；`abstract: true` 不可实例化；变体 `父ID.变体名`；ID 发布后语义不可变、不复用（`retired_ids` 检查）；重命名/删除只经 `migration.ron`（`old_id → new_id | null`）；运行期稠密索引（`u16/u32`）按稳定 ID 字节序分配，不入存档/网络/事件（实例/组件/存档/事件只存 `ContentId`）。
5. **确定性内容哈希**：`source_hash`（原始文件字节，判定增量重载）/ `data_hash`（解析+继承/补丁+展开后的规范化内容，决定模拟语义）/ `content_hash`（每包按相对路径排序后的 blake3）/ `rule_hash`（`data_hash` ⊕ 模拟内核版本 ⊕ 核心常量 ⊕ 规则编译版本 ⊕ 脚本字节码哈希）；哈希与文件顺序、`HashMap` 随机序、指针/`usize` 无关；映射用 `BTreeMap`/排序 `Vec`；数值只用整数/定点（`Q12`），禁止 `f32/f64` 进模拟语义（草案 02 §5；A-01/A-03）；`data_hash` 进存档头与联机握手；CI 至少在 Windows + Linux 双平台比对 `data_hash`（Q5）。
6. **无运行时代码执行**：数据 Mod 零代码；补丁引擎只支持闭集操作（无脚本、无路径表达式求值）；脚本只走 I-01 且 C-lite deferred（不建 `wb_script`、不公开 ABI、P0–P2 不实现脚本元数据注册）；`mod.ron` 的 `scripts` 段仅在 P1 起作为“未知顶层段白名单”共存，字段由 I-01 将来定义；文件读取限制在 Mod 目录内（路径规范化 + 禁止 `..`/符号链接逃逸）；单 Mod 体积/文件数上限（`R-MM` §3.5.3 的 64 MiB 口径）；未验证/新下载 Mod 默认禁用（`theme 13` C16）。
7. **校验错误格式**：`ContentDiagnostic { code: &'static str, severity: Error|Warning|Info, file: Option<PathBuf>, line: Option<u32>, col: Option<u32>, path: Option<String>, def_id: Option<ContentId>, message: String, suggestion: Option<String>, related: Vec<RelatedSpan>, provenance: Vec<Origin> }`；错误码段 `E1xxx` 语法/类型、`E2xxx` 结构/继承、`E3xxx` 引用、`E4xxx` 语义、`E5xxx` 补丁/Mod、`E6xxx` 迁移/版本、`W4xxx/W7xxx` 审计/平衡；全量收集（按 `(layer, mod_id, path, line)` 排序，上限 200 + 汇总）；按文件解析、错误隔离，绝不合并成单文档（RimWorld 级联红错反例）；`--format json` 给 CI/编辑器；`did_you_mean` 最多 3 个候选；默认 strict，任何 Error 使加载失败；`--lax` 仅开发期且禁入多人严格房。
8. **热重载默认关闭且受限**：默认 `NewWorldOnly`（文件变化仅提示“下次新世界生效”，世界记录 `data_hash`）；`SafeFields` 仅 P2 离线原型、`feature = "hot_reload"` 默认关闭、仅单机/编辑器/非确定性调试模式，且仅当 `HotDiff` 判定“无增删定义、无规则拓扑变化、无继承/补丁结构变化、所有变化字段均带 `#[hot]`”才允许 `ArcSwap<ContentDb>` + `DataRevision += 1` + 全部派生缓存失效 + `Fact::DataHotReloaded`；回放固定 `data_hash`，热重载在回放中禁用或记为 `ExternalInput::HotReload { revision, data_hash }`；联机不得静默生效（需重握手或重启）；schema/规则/增删定义/脚本字节码变化一律 `RestartRequired`；资源展示层热重载仅在 `wb_app`（只改 `presentation_hash`）。
9. **叠加顺序与补丁代数写死**：`base → official_overrides → mods（依赖深度 + mod_id 自然序）→ interactions（最后加载）→ user（本地，不进哈希/联机）`；每层内文件按相对路径字节序、文件内按声明序；最终排序写入 `DataPack` 元数据并参与 `data_hash`；列表默认整体替换，追加用 `Append/Prepend`；`Relative` 固定 `(base+add)*mul`；`When(HasMod/ContentExists)` 加载期求值进 `data_hash`；同 ID 重复定义未标 `override: true` → Error（两处 `file:line`）；补丁目标/路径不存在 → strict Error / lax Warning + `did_you_mean`；`incompatible_with` → Error；`content conflicts` 列出多 Mod 修改的字段与最终来源（P1）；`explain` 给 provenance 链（debug/`--explain`）。
10. **生成边界**：只生成 ID 常量/newtype（可选，视 Q13）、JSON Schema、Markdown/CSV 字段参考、`loc_keys`、资源清单；不生成整份 Rust 数据模型、不把内容值编进二进制、不生成枚举大 switch；生成物进版本库 + `content gen --check` 门禁；内容调参不触发重编译；JSON Schema 若因 `schemars` 表达不足（Q2）退化，则用手写模板 + 类型同步测试，但不得形成第二份字段真源。
11. **校验分层**：P0 = V0（语法/类型）+ V1（结构/继承）+ V2（引用完整性）+ 未读字段审计（V4 子集）；V3 语义不变量随 20 章规则落地（P0 末–P1 初）；V5 平衡 lint 为 P2、默认 warning、CI 可升 error；V6 运行前 smoke/replay/eco-run 归 14/26 章既有门禁，不在内容 API 重复定义。
12. **工具链优先级**：校验器/CLI/`--check`/JSON Schema/文档生成 > CSV/TOML 单向导入导出/本地化检查/只读检查器 > 热重载 `SafeFields` > 可视化编辑器；不做双向 CSV 同步；`import --csv` 只生成 `patches/generated/*.ron`（带 `generated_from` 哈希、`--dry-run/--check`）；只读检查器/调试桥与 23 章调试面统一，不另起一套。
13. **本地化**：Fluent `.ftl` 为主，键 `<kind>.<id>.<field>`（如 `creature.wolf_grey.name`）；zh-CN 与 en 缺键校验（`--strict-loc` 下为 error）；回退链 `zh-CN → en → key`；Mod 同键按层覆盖、缺键回退 base（需 `lang_fallback: true`）；导出 CSV 给翻译，导入只写 `.ftl` 并检查占位符；进 LLM 的文本单独通道（`R-MM` §4.7）。
14. **与 I-01/I-02 边界**：I-03 不实现脚本 VM、不定义行为钩子；I-01 不定义内容字段；共享 `mod.ron`（`content/patches/interactions/lang/ui` 归 I-03，`scripts` 归 I-01 将来）、只读 `ContentApi`（`get_*`/`by_tag`/`rules_for`/`loc`/`hash`/`revision`）、`rule_hash`（`data_hash` + 内核 + 核心常量 + 脚本字节码哈希）、`Fact`；I-02 若采纳，权重表/行为参数作为内容资产由 I-03 管理，推理运行时归 I-02 且默认关闭；P0–P2 不设计 I-02 字段。
15. **性能与确定性门禁**：内容加载/编译基准（600 物种 + 1,000 手写规则 → 2–5 万编译规则；目标 <300 ms debug / <100 ms release 为 `[设计估算]`，`[待验证]`）进 13 章与 CI；规则求值 P99 ≤1.5 ms（`R-CR` §7.2 `[设计估算]`）待实测；内容改动不得使默认档 4 ms 预算退化（CA 1024² 已占 1.79 ms/45%，`prototype-results.md:20`）；`data_hash` 双平台一致；`replay --compare-threads 1,8` 与 `eco-run` smoke 保持通过。

### 6.3 若采纳需回填的蓝图章节

| 文件 / 章节 | 回填内容 | 依据 |
|---|---|---|
| `02-技术栈与架构.md`（§2 crate 职责、§7 内容数据、§8 工具链） | crate 表：`wb_data` 内容层（schema/parse/inherit/patch/expand/validate/index/hash/db/api；不依赖 Bevy/`wb_sim`/`wb_mod`）；`wb_mod` 清单/依赖/事务启用/叠加/热重载编排/诊断渲染；`wb_content_gen`（P1 触发时新增）或 `wb_headless content gen`；`wb_sim` 只读 `ContentDb`；`wb_script` 不建（I-01 裁决）。§7：Rust 类型 SSOT + RON 主格式 + `deny_unknown_fields` + `extends`/补丁闭集 + V0–V2 校验 + 未读字段审计 + 稳定 ID/`data_hash`/`rule_hash`/`schema_version` + 五层叠加顺序 + 热重载默认 `NewWorldOnly`。§8：工具链增 `wb_headless content validate/fmt/hash/export/schema/docs/explain/conflicts/import/lint/gen --check`（P0/P1/P2 标注）；CI 增内容门禁。**不把** `bevy_asset` 写入内容加载 | 探索 §3、§5.3–§5.5；`theme 13` M1–M7；`R-MM` §3.2；D-03；I-01 verdict |
| `13-性能工程与基准.md`（§1 预算、§8 基准、§12 回归） | 新增内容加载/编译基准项（600 物种 + 1,000 手写规则 → 2–5 万编译规则；目标 <300 ms debug / <100 ms release `[设计估算]`，`[待验证]`）；`data_hash` 计算与双平台一致；`HotDiff` 基准（若 P2）；规则求值 P99 ≤1.5 ms 与 planning 0.80 ms 的分账；CI 回归门槛“内容改动不得使默认档 4 ms 预算退化”；内容规模档 C0/C1/C2 | 探索 §5.6、§8 Q3/Q4/Q5/Q10；`R-CR` §7；`prototype-results.md:20,25`；`R1 任务书` 2.14 |
| `20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md`（§2 Schema、§3 规则 DSL、§6 管线/门禁、§9 新增物种路径） | 字段表与 Rust 文档注释对齐（P1 起生成 `docs/content-reference.md`）；`CreatureDef` 定义头（`id/abstract/extends/patch/tags/variants/lod_class/loc`）+ 12 组字段；`RuleDef` 五元组 + 闭集 `Condition/Effect` + 求值语义；148 候选清单落表；加载管线 8 步 + `validate()` 示例输出；三层门禁（L1/L2/L3）与 `ContentDiagnostic` 错误样例；制作管线 CLI（`new/fmt/validate/lint/explain/coverage/gen --check`）；“新增一个生物最小改动面 ≤3 文件、0 行 Rust”；本地化键规范；与 Mod overlay/`data_hash`/资源清单的关系 | `R-CR` §2、§3、§6.6、§6.7；探索 §3.4、§4、§5.6–§5.7；`R1 任务书` 2.21 |
| `23-多人联机与Mod架构.md`（§3 Mod 分层、§6 版本/存档/哈希） | 数据 Mod 五阶段加载（Register → Load（继承/延迟）→ Patch（拓扑序 + interactions）→ Finalize 校验 → Hash/Publish）；`PatchOp` 八语义；叠加五层顺序；同 ID/`override`/冲突/`When`/`incompatible_with`；`mod.ron` 完整字段（`id/name/version/api_version/game_version/schema/save_schema/depends/optional_depends/load_after/incompatible_with/trust`）；四轴版本与不匹配处理；`ContentDiagnostic` 与 `--lax` 严格房规则；热重载三档（默认 `NewWorldOnly`；`SafeFields` 仅 P2 单机原型；`RestartRequired`）；`mod_data` 段 20 与未知命名空间保留；路径/体积/信任分级；**I-01 边界**：`scripts` 段归 I-01（C-lite deferred），`rule_hash` 端口预留，不实现脚本元数据注册 | `R-MM` §3.1–§3.7；`theme 13` C1–C16、M5/M6、避坑 1–19；探索 §3.3、§3.10、§5.1、§5.5、§7；I-01 verdict |
| `R1_CHAPTER_BRIEFS.md`（02/13/14/20/23/26/27 章任务书） | 02 章：crate 表与 §7 内容总则增补上述条目；13 章：内容加载/编译/规则求值基准与内容规模档；14 章：内容测试矩阵（V0–V6、错误样例 golden diagnostics、迁移 fixture、双平台 `data_hash`、`eco-run`/规则覆盖）；20 章：必读增补 `theme 13`、I-03 结论与 `ContentDiagnostic`；23 章：Mod 部分增补叠加顺序/补丁代数/冲突/`mod_data`/`mod.ron` 字段/I-01 边界；26 章：内容夹具/错误样例/验收用例（`T-CN` 类）；27 章：术语（`ContentId`、`source_hash`、`data_hash`、`content_hash`、`rule_hash`、`DataRevision`、`schema_version`、`ContentDiagnostic`、`NewWorldOnly`、`SafeFields`、`RestartRequired`、`PatchOp`、`mod_data`） | `R1 任务书` 2.3/2.14/2.15/2.21/2.24/2.27；探索 §1.4、§5；`R-CR` §6.6；`R-MM` §3 |
| `12-确定性存档与重放.md`（存档头、回放） | 存档头记录 `data_hash`/`CONTENT_SCHEMA_VERSION`/`migration_table_hash`/`mod_set_hash`/`rule_hash`；回放固定 `data_hash`，热重载在回放中禁用或记为 `ExternalInput::HotReload`；`mod_data` 段 20（与 12 章段表对齐）；`data_hash` 变化时旧档提示/迁移/拒绝三种路径 | 探索 §3.8、§3.9、§5.5；`R-MM` §3.2.5、§3.5.2；`theme 13` C13 |
| `14-测试与验证策略.md` | 内容门禁：`validate --strict`、`lint`、`schema/docs/ids --check`、`loc-check`、`migrate-test`、错误样例 golden diagnostics、`data_hash` 双平台、`replay --compare-threads 1,8`、`eco-run` smoke、规则覆盖；`theme 13` MOD-T 用例对齐 | 探索 §4.6；`R-CR` §6.6；`theme 13` M7；`R-MM` §3.7 |
| `27-术语与决策索引.md` + `synthesis/TERMINOLOGY_GLOSSARY.md` | 术语增补：`ContentId`/稳定 ID、`data_hash`、`source_hash`、`content_hash`、`rule_hash`、`DataRevision`、`schema_version`、`ContentDiagnostic`、`NewWorldOnly`/`SafeFields`/`RestartRequired`、`PatchOp`、`mod_data`；决策记录：I-03 方案 B 分阶段、`wb_data` 不改名、热重载默认关闭、`api_version` P1 冻结 | 探索 §1.4；本文 §6.2 |
| `synthesis/ideas/IDEAS_REGISTRY.md` | I-03 状态改为 `adopted`（P0 立即；P1–P3 带触发条件路线图）；备注“方案 B 分阶段；C 不推荐；D 仅吸收外部地图/美术工具与 JSON Schema 编辑” | `ideas/README.md:11-13`；本文 §6.1 |
| `synthesis/ideas/I-03-content-api-system/verdict.md`（主进程写） | 由主进程按 §6.1 写正式裁决与决策笔记（子进程不写） | `ideas/README.md:11-13` |

> 说明：当前 `synthesis/blueprint/` 下 20/23/27 章正文尚未成文（由主进程 R1 融合时新增/改写）；上表按 `SHARED_CONTEXT.md` §1 的章节编号与 `R1_CHAPTER_BRIEFS.md` 的任务书给出。02 章（271 行 / 2,094 字）、13 章（435 行 / 4,263 字）、12 章、14 章为既有草案，按 R1 任务书改写。若主进程对章节编号/文件名有调整，以主进程章节表为准。


### 6.4 待验证问题与建议实验（写入 `experiment.md` 的候选；仅当 P1/P2 触发或主进程批准时执行）

按优先级排列（沿用探索 §8 的 Q1–Q15 编号）：

| 优先级 | 问题 | 验证方式 | 影响 |
|---|---|---|---|
| **P0 前/中（可先做小实验）** | Q1 RON `SpannedError` 行列 + `serde_path_to_error` 能否覆盖字段级诊断？多错误收集是否必须自建 AST 遍历？ | 600 物种/30k 规则 fixture 注入 50 类错误，测诊断位置/路径/耗时 | 决定 V0/V1 实现路线与错误码设计 |
| **P0 前/中** | Q3 加载 600 物种 + 1,000 手写规则（展开 2–5 万）+ 26 群系 + 物品/建筑/科技的实际耗时与内存？并行解析/位集索引收益？ | `criterion` 基准 + 合成内容包；目标 <300 ms debug / <100 ms release `[设计估算]` | 决定是否需要二进制缓存/增量编译；13 章预算 |
| **P0 前/中** | Q5 `data_hash` 规范化（字段序、`BTreeMap`、整数/定点）在 Windows/Linux 是否稳定？RON 换行/注释是否影响？ | 双平台 CI 计算 + 单测 golden hash | 决定回放/联机握手口径 |
| P1 前 | Q2 `schemars 1.2.3` 对 RON 枚举变体/`Q12` newtype/`deny_unknown_fields` 的 JSON Schema 表达是否满足编辑器与 LLM 工具需要？ | 生成 schema 并用 `jsonschema 0.66` 校验导出 JSON | 决定是否保留 JSON Schema 生成物/退化方案 |
| P1 前 | Q7 多 Mod 冲突检测（同 ID、同字段多补丁、目标缺失、`When`）在 50 个 Mod 下的误报/漏报；`interactions` 最后加载是否足够？ | 构造 20 个“互相打补丁”的合成 Mod 集；测加载与报告 | 决定 `wb_mod` 冲突报告策略 |
| P2 前 | Q4 `ArcSwap<ContentDb>` + `DataRevision` 缓存失效成本；`HotDiff` 在 600 物种/30k 规则上的耗时？ | 改 1 个物种名称/数值，测重编译 + diff + 换包 | 决定 `SafeFields` 是否保留/默认开启 |
| P2 前 | Q11 迁移链在 AST 层（`ron::Value`/`ContentValue`）的可行性与错误定位质量；旧 fixture 覆盖多少版本？ | 原型：v1→v2 字段改名/枚举增删；golden 迁移测试 | 决定迁移框架 API |
| P2 前 | Q6 补丁 provenance 的内存/CPU 成本；是否只在 debug/`--explain` 保留？ | 10 个 Mod × 50 补丁 fixture 对比开/关 | 决定默认构建是否带 provenance |
| P2 | Q12 CSV→生成 patch 在 300 行物种表上的 diff 噪声/列稳定性；是否值得双向编辑（反方：不做双向）？ | 用 148 候选清单导出一版 CSV 再导入 | 决定是否 P2 投入表格管线 |
| P2 | Q8 Fluent 在 Bevy/无头环境的集成（`fluent-bundle 0.16` 加载/回退/伪本地化/占位符校验） | 原型：100 条 `creature.*` 键，zh-CN/en/pseudo；测缺键/占位符错误 | 决定本地化格式与工具链 |
| P2 | Q9 600 物种“一物种一文件”在 Windows 文件系统/杀毒/CI 上的解析耗时与句柄成本；是否合并分片？ | 600 文件 vs 30 文件（每文件 20 定义）加载耗时 | 决定目录组织与打包格式 |
| P2 | Q10 规则展开（模板 × 标签）在 30k 规则下的编译耗时与索引大小；位集 vs `SmallVec` 的 `pair_cache` 命中率？ | 合成内容 + `eco-run` 采样 | 决定 `TagIndex`/`RuleTable` 实现 |
| P1/P2 | Q13 是否需要官方 ID 编译期常量，还是全部运行期字符串查表？ | 对比热路径查询成本与重编译频率 | 决定 `content_ids.rs` 是否保留 |
| P2 | Q14 内容覆盖/平衡 lint 的误报率与作者接受度；哪些 lint 默认 error/warning？ | 对 148 候选清单跑 lint，人工审阅 | 决定 V5 默认阈值 |
| P1 后（I-01 若重访） | Q15 `mod.ron` 同时含 `content` 与 `scripts` 时依赖求解、启用计划、`content_hash`/`rule_hash` 边界是否清晰？ | 与 I-01 原型联调一个“数据+脚本”Mod | 决定 §7 契约是否需修订（当前 C-lite deferred，仅端口预留） |

**建议的最小实验批次**（若主进程批准）：① Q1 + Q5 可合并为一个 `wb_data` 诊断/哈希原型（2–4 人日 `[推断]`）；② Q3 合成内容包基准（1–2 人日 `[推断]`）；③ Q2 用 `schemars` 生成 1 个 `CreatureDef` JSON Schema 并验证（0.5–1 人日 `[推断]`）。其余在对应阶段触发前做。

### 6.5 若主进程采纳后的同步动作（供主进程，不由子进程执行）

1. 写 `verdict.md`；把 `IDEAS_REGISTRY.md` 的 I-03 状态改为 `adopted`（P0 立即，P1–P3 触发条件写入备注）。
2. 在 `CONFLICT_ADJUDICATION.md` §E 记录 I-03 裁决；在 `SHARED_CONTEXT.md` §5 增加摘要；在 `INBOX.md` 通知 R1 02/12/13/14/20/23/26/27 章 owner 与 `theme 13` owner（补充“`wb_data` 不改名、`wb_content_gen` 为 P1 工具 crate、`scripts` 段归 I-01”）。
3. 让 R1 02 章任务书把“`wb_data` 内容层职责/`wb_content_gen`/`wb_mod`”与“§7 内容数据总则/§8 工具链”按 §6.3 回填；13 章任务书补内容加载/规则求值基准；20 章任务书补 `theme 13` 与 `ContentDiagnostic`；23 章任务书补叠加/补丁/冲突/热重载/`mod_data`/`mod.ron` 字段。
4. 把 §6.4 的 Q1/Q3/Q5/Q2 登记为 `experiment.md` 候选（在 P1 触发或主进程批准时执行）；不阻塞 P0。
5. 若主进程决定改名为 `wb_content`，一次性在 02/20/23 章与 R1 任务书同步，并保留 `wb_data` 别名（不长期双名）。


---

## 7. 未决问题与风险

1. **`wb_data` 改名与否**：本文建议不改名（D-03/R1 02 已列六 crate，改名牵动 02/20/23 与 `wb_api` 依赖表）；若主进程坚持 `wb_content`，须一次性同步并保留别名。风险：双名长期并存形成“双真源”（探索 §5.3 自述的前作教训）。
2. **`api_version` 冻结时机**：P0 只写字段名与 `schema: 1`，不承诺 semver；P1（首个第三方 Mod）冻结 `CONTENT_API_VERSION = "1.0.0"`。风险：若在 20 章字段仍变动时提前冻结，会制造永久兼容负债（I-01 裁决“核心 schema 高频变动”）。
3. **迁移链启动时机**：P2 前必须有 AST 迁移链 + fixture（首个 `CONTENT_SCHEMA_VERSION` 递增或首个公开存档/Mod 之前）；但探索 Q11 未验证 `ContentValue` 迁移 API 与错误定位。风险：若首个破坏性变更来得早于 P2 触发，会临时抱佛脚；建议主进程在 20 章成文时复查 `schema_version` 是否已递增。
4. **`SafeFields` 是否值得进主线**：本文建议仅 P2 离线原型、默认关闭、仅单机/编辑器；`HotDiff` 在 600 物种/30k 规则上的耗时（Q4）与缓存失效审计成本未实测。风险：若缓存所有者登记不全，出现“半新半旧”（SS14 教训、Widelands 反例）；若进联机/回放，会破坏 `rule_hash` 确定性。
5. **加载性能/内存未实测**：600 物种 + 1,000 手写规则（展开 2–5 万）+ 8 万–12 万行 RON 的加载/编译耗时与内存（Q3）、600 文件 vs 30 文件的 Windows 文件系统成本（Q9）均为 `[设计估算]/[待验证]`；`R-CR` §7.2 的规则求值 0.35–0.7 ms/tick、P99 ≤1.5 ms 也是 `[设计估算]`。风险：若实测超 13 章预算，需二进制缓存/增量编译/分片合并，增加 P1 范围。
6. **`schemars`/JSON Schema 对 RON 的表达**：Q2 未验证；RON 编辑器支持弱（探索 §5.2），JSON Schema 只对导出的 JSON 视图有用；若 Q2 失败，P1 退化为“手写 JSON Schema 模板 + 类型同步测试”，但仍不得形成第二份字段真源。风险：生成物与 RON 的编辑器体验落差导致作者仍依赖 `validate --watch`。
7. **错误码体系是作者可见契约**：P0 只定义 E1/E2/E3/W4 段，E5/E6/W7 预留；一旦发布，改名/重编号会破坏 CI 过滤与文档链接。风险：P1/P2 新增错误码需遵守“只增不改”的版本规则。
8. **内容 lint 误报与作者接受度**：Q14 未测；`R-CR` §6.5 的平衡区间是 `[设计建议]`，DPS/TTK/体速/litter/gestation 阈值可能在真实内容上误报。风险：lint 过严会阻断作者；P2 默认 warning、CI 可升 error、按 `--severity-map` 调整。
9. **与 I-02 的权重表资产边界**：I-02 未裁决（`INBOX.md` 2026-12-17T18:45 idea-02 条目建议“权重表作为内容资产”）；若 I-02 采纳，I-03 需增加 `weights/*.ron` 或 `behavior_params` 的 schema/校验/哈希，但当前不设计。风险：I-02 先落地时若字段命名与 `CreatureDef` 不一致，会返工。
10. **与 I-01 的 `mod.ron` 合并清单**：I-01 C-lite deferred，`scripts` 段字段未定；P0/P1 的 `mod.ron` 解析需允许 `scripts` 作为“未知顶层段白名单”共存，但 strict 模式下其他未知顶层段应报错。风险：I-01 重访时若字段名变化，需同步 `wb_mod` 清单 schema（探索 Q15）。
11. **本地化 Fluent 集成成本**：Q8 未测；`fluent-bundle 0.16` 在无头/Bevy 环境的加载/回退/伪本地化/占位符校验、CSV 导出工具是否自写未定。风险：Fluent 语法学习成本 vs Minecraft 式扁平 JSON 的简单性（探索 §6.2 子决策表）；P1 可先支持简单子集。
12. **生成物的 CI 成本与开发者体验**：`content gen --check` 在 schema 高频变动期可能频繁失败；生成物入库会增大 diff。风险：若 P1 触发时 schema 仍未稳定，应暂缓生成，回到手写字段表 + `validate --watch`（见 §5.3 降级条件）。
13. **外部工具版本漂移**：LDtk JSON 1.5.3 有 planned deprecations（W-31）；Tiled 1.12.2、Aseprite CLI 版本随上游变化；导入适配归 18/25 章，需锁定版本并在 CI 做 fixture 往返测试。风险：外部格式升级导致地图/美术导入失败，不影响内容主格式（RON）。
14. **规则求值/内容加载与 4 ms 预算的分账**：`prototype-results.md:20` 显示 1024² 全量 CA 1.79 ms/tick 已占 4 ms 的 45%；`R-CR` §7.2 规则求值 0.35–0.7 ms/tick 为 `[设计估算]`；内容规模档 C0/C1/C2 的预算需 13 章统一（`INBOX.md` 2026-12-17T22:05 perf-budget 条目亦提醒 PathQueue 1.0 ms 与 planning 0.80 ms 的冲突）。风险：内容 API 的索引/校验/热重载若进入 tick 路径（不应进入），会挤占预算；本文硬约束已限定校验/编译只在加载期，运行期只读 `ContentDb`。
15. **子进程权限与同步**：本文只写 `debate.md` 与 `debate-SUMMARY.md`；`verdict.md`、`IDEAS_REGISTRY.md`、蓝图回填、`INBOX.md` 上报均由主进程执行。风险：若 R1 章节 owner 在未看到本辩论的情况下先写 20/23 章，可能出现 `wb_data`/`wb_content`、`ContentDiagnostic` 字段名不一致；建议主进程在 R1 派发前同步 §6.3 的回填清单。

---

## 8. 证据锚点索引（精选）

### 8.1 本项目文件

| 锚点 | 用途 |
|---|---|
| `synthesis/ideas/I-03-content-api-system/exploration.md` §0–§10 | 探索报告：八能力面、14 案例对比、设计原则、工具链、推荐设计、Q1–Q15、W-01–W-36 |
| `synthesis/ideas/I-03-content-api-system/exploration-SUMMARY.md` | 五大发现、推荐方案、边界、不做、待验证 |
| `synthesis/CONFLICT_ADJUDICATION.md` §C-04、§D（D-03/D-04/D-07/D-09）、§E（I-01 裁决） | 脚本五约束、内核/crate 结构、联机路线、生态三层、I-01 B adopted/C-lite deferred |
| `synthesis/blueprint/SHARED_CONTEXT.md` §0、§1、§4 Q3、§5–§8 | 原则、技术栈、内容格式开放问题、裁决摘要 |
| `synthesis/themes/13-data-driven-modding-reverse.md` C1–C16、F1–F6、M1–M7、S1–S6、N1–N5、避坑 1–19、决策树 | 数据驱动/Mod 共识、人日估算、避坑 |
| `synthesis/blueprint/research-content-creature-rules.md` §2.1–§2.6、§3.1–§3.6、§4、§6.1、§6.5–§6.7、§7 | `CreatureDef` 12 组字段、RON 主格式、规则 DSL、数万条展开、三层门禁、制作管线、性能估算 |
| `synthesis/blueprint/research-multiplayer-mod-llm.md` §3.1–§3.7、§5.2 | Mod 四铁律、`mod.ron`、PatchOp 八语义、五阶段加载、校验清单、热重载三档、`mod_data`、四层版本、调试面、MM-06/MM-09 |
| `synthesis/blueprint/R1_CHAPTER_BRIEFS.md` 2.3/2.14/2.15/2.21/2.24/2.27 | 02/13/14/20/23/26/27 章任务书（20 章下限 8,000 字、23 章下限 5,500 字） |
| `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`debate.md` | I-01 裁决（B adopted、C-lite deferred、D deferred）与辩论格式/结论风格 |
| `synthesis/blueprint/prototype-results.md` §sim-core | CA 1024² 1.79 ms/tick、2048² 7.74 ms/tick、8 线程 4.65×/5.25× 等实测 |
| `synthesis/ideas/IDEAS_REGISTRY.md:7` | I-03 登记原文 |
| `synthesis/blueprint/INBOX.md` 2026-12-17T22:25 idea-03、22:05 perf-budget、18:45 idea-02、22:10 demo-validation-plan | 探索完成通报、PERF_BUDGET、I-02 建议（权重表作为内容资产）、Demo 验证计划 |

### 8.2 探索报告外部锚点（W-xx，2026-12-17 抓取，快照 `web_refs/idea-03/`）

| 编号 | 来源/版本 | 本文引用要点 |
|---|---|---|
| W-01 | SS14 Docs《Partial Prototypes》 | `!Partial`/`!Clear`/`!CombineIndex`/`!PartialOnly`、`PartialFile/PartialDirectory(path,index)`、`ValidateDirectory(partialNoOriginalError)` |
| W-02 | SS14 Docs《Sandboxing》 | IL 可验证性 + 成员白名单（本项目数据 Mod 不走此路线） |
| W-06 | Factorio《Data lifecycle》2.1.28 | settings/prototype 两阶段；`data/-updates/-final-fixes` 三轮；依赖深度 + 内部名自然序；记录改动历史；运行期原型不可改；`migrations/`、`on_configuration_changed` |
| W-07 | Factorio《Mod structure》2.1.28 | 依赖前缀 `! ? + (?) ~` 与版本比较；`factorio_version` 单主版本；`migrations/` |
| W-10/W-11/W-12/W-13/W-14 | RimWorld Wiki（XML 结构/PatchOperations/About.xml/ConfigErrors/MayRequire） | 大 XML 级联报错反例；XPath 补丁；`loadBefore/After`/`forceLoad*`/`incompatibleWith`；`ConfigErrors()`；`MayRequire` |
| W-16–W-22 | NeoForge Docs（metadata/reload listeners/datamaps/codecs/i18n/models/registries） | `pack.mcmeta` sections；`PreparableReloadListener` 生命周期/泄漏提醒；`DataMapType`；`Codec`/`DataResult`；datagen 入库检查 |
| W-23 | misode/mcmeta `versions/data.json` | 478 条版本记录；`data_pack_version` 4→129（125 个值）、`resource_pack_version` 4→104（98 个值）、`data_version=5136` |
| W-24/W-25/W-26 | Bevy `bevy_asset` 0.20.1 / `hot_asset_reloading.rs` / `custom_asset.rs` | `Asset`/`Handle`/`AssetServer`/`AssetLoader`；`file_watcher`/`watch_for_changes_override`；`AssetEvent`；processed asset |
| W-27/W-28/W-29 | Godot Resources / Unity ScriptableObject / Addressables | 类型即 schema + 引擎内编辑器；`.tres`/`.res`；`[CreateAssetMenu]`；寻址/依赖/引用计数 |
| W-30/W-31/W-32/W-33 | JSON Schema / LDtk 1.5.3 / Tiled 1.12.2 / Aseprite CLI | JSON Schema 标准；LDtk `JSON_SCHEMA.json` + QuickType + planned deprecations；Tiled JSON Map Format；Aseprite `--data`/`--script` |
| W-34 | crates.io API（2026-12-17） | `schemars 1.2.3`、`ron 0.12.3`、`serde_path_to_error 0.1.20`、`miette 7.6.0`、`ariadne 0.6.0`、`notify 9.0.0`、`insta 1.49.0`、`proptest 1.12.0`、`criterion 0.8.2`、`fluent-bundle 0.16.0`、`jsonschema 0.66.1` |
| W-35 | ron 源码 `src/error.rs` | `SpannedError { code, span }`；`Position { line, col }` |
| W-36 | schemars README | `#[derive(JsonSchema)]` + `schema_for!` |

### 8.3 参考项目源码锚点（只读抽检，行号以 2026-12-17 工作树为准）

| 锚点 | 用途 |
|---|---|
| `14-space-station-14:Content.YAMLLinter/Program.cs:81-110` | 双端校验 `ValidateDirectory`/`ValidateStaticFields` |
| `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/IPrototypeManager.cs:419-439,424,592,784` | 全量错误收集；`ValidateDirectory`；`PartialFile/PartialDirectory` |
| `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.cs:53,341-369` | `ReloadPrototypes` + `PrototypesReloaded` 缓存订阅教训 |
| `14-space-station-14:Resources/migration.yml:1-12` | 1,184 行旧 ID→新 ID/删除映射 |
| `18-cataclysm-dda:src/generic_factory.h:246-263,418-429,658-671` | `deferred` 延迟继承、`finalize`、`extend/delete/relative/proportional` |
| `18-cataclysm-dda:src/flexbuffer_json.cpp:14,249-288` | `report_unvisited` 未读字段审计 |
| `18-cataclysm-dda:src/init.cpp:567` | `mod_interactions` 最后加载 |
| `13-widelands:src/logic/map_objects/description_manager.cc:132-180` | `modify_unit` 后不重算依赖缓存的反例；覆盖策略 |
| `07-keeperrl:pretty_archive.cpp:8-12,255-258,378-436`；`content_factory.cpp:62-307` | 行列级错误；`KeyVerifier` 键校验 |
| `36-df-structures:StructType.pm:72-100`；`data-definition.xsd` | XML IDL → 生成 `find(id)`/布局/反射；XSD/CI 守护 |
| `35-dfhack:library/LuaTools.cpp:509` | 文档写 256 实为 16384 的文档漂移实证 |
| `31-neomodloader:services/ModDepenSolveService.cs:84-109`；`ModEnablePlan.cs:5-20`；`services/ModDownloadService.cs:204-227`；`services/ModCompileLoadService.cs:1051-1071` | 三色 DFS/事务启用回滚；新下载默认禁用；运行时编译反例 |
| `32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:23,146-147` | 未知资产 `UNKNOWN_ASSET` + Levenshtein `did_you_mean` |
| `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:24-99`；`Scripts/Persistence/ZhuluSaveCore.cs:89-110` | `(base+ΣAdd)×ΠMult`；快照 v5/原子写/3 代备份 |
| `10-project-porcupine:Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190` | 加载失败仍注册的反例（`theme 13` 避坑 3） |

### 8.4 结论速查（供主进程 30 秒扫描）

- **建议裁决**：`adopted`（方案 B 分阶段；P0 立即，P1/P2/P3 带触发条件；C 不推荐；D 仅吸收 D2/D3）。
- **P0 做**：Rust 类型即 schema + RON + `deny_unknown_fields` + `extends`/补丁闭集语义 + V0–V2 校验 + 未读字段审计 + `ContentDiagnostic`（`file:line:col`/`path`/错误码/`did_you_mean`/全量收集/JSON 输出）+ 稳定 ID 命名空间 + `CONTENT_SCHEMA_VERSION=1` + `migration.ron` 格式预留 + `data_hash`/`rule_hash` + 五层叠加顺序 + `mod.ron` 最小字段 + CLI `validate/fmt/hash`。
- **P0 不做**：代码生成/文档生成/JSON Schema、CSV/TOML 导入导出、平衡 lint、迁移链、`SafeFields` 热重载、游戏内检查器、调试桥、编辑器、脚本元数据注册。
- **P1 做**（触发后）：JSON Schema/Markdown/CSV 字段参考/`loc_keys` + `--check`、`content_ids.rs`（视 Q13）、Mod overlay 校验/`conflicts`/`explain`/`interactions`/`When`、`mod_data` 段、本地化检查、`CONTENT_API_VERSION` 冻结、V3 语义不变量。
- **P2 做**（触发后）：内容 lint、CSV/TOML 单向导入导出、AST 迁移链 + fixture、只读检查器（与 23 章调试面统一）、`SafeFields` 离线原型（默认关闭、仅单机/编辑器）。
- **P3**：可视化编辑器/Web 图鉴（后置、不承诺、由 JSON Schema 驱动）。
- **不改名**：`wb_data` 保留；`wb_content_gen` 为 P1 触发时的工具 crate（或先做 `wb_headless content gen` 子命令）。
- **热重载**：默认 `NewWorldOnly`；`SafeFields` 仅 P2 离线原型、仅单机/编辑器/非确定性模式；回放/联机禁用或记 `ExternalInput::HotReload`；schema/规则/增删定义/脚本字节码变化一律 `RestartRequired`。
- **与 I-01**：不实现脚本 VM/脚本元数据注册；`scripts` 段归 I-01（C-lite deferred）；`mod.ron` 共存规则与 `rule_hash` 端口预留。
