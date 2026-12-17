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
7. **成本口径**：P0 约 15–24 人日、P1 约 10–16 人日、P2 约 10–18 人日、P3 ≥15–30 人日，均为 `[设计估算]`/`[推断]`，P0 可与主题 13 的 Must 项（M1/M2/M3/M7）合并吸收，不新增独立里程碑。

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
