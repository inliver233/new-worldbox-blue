# I-07 探索报告：世界种子即内容 / 程序化世界共创（World-Seed DSL）

> - 议题：I-07（天马行空实验室）｜阶段：exploration｜日期：2026-12-17｜文档状态：**v1 完整初稿（按主进程收尾通知保存；§0–§6 必需结构均已完成，恢复后可再扩写案例与实测）**
> - 范围：把「世界种子」从地形生成的 `u64` 数字，升级为可分享、可校验、可版本迁移、可组合的**世界配方文档**（工作名 `WorldSeedDoc` / `.wbseed`，含 seed + 生成参数 + 内容/Mod 钉选 + 世界规则包 + 神话/文明/历史模板 + 开局预设 + 可选地图源），评估「一句话生成世界设定」（LLM 只做翻译、不裁决世界）与社区种子库/每日种子/挑战种子的可行性；给出 A/B/C/D 备选路线、15 个概念、蓝图整合、成本模型、原型计划、风险与辩论题。
> - 本地锚点：`从零开始的全新worldbox文档大全（也是最初的草案）/` 的 01/03/18/22/23/24/26 章（下称「草案 N 章」）、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（下称 R0）、`synthesis/blueprint/SHARED_CONTEXT.md`（§9–§14，M-01…M-11）、`synthesis/ideas/{I-01,I-03,I-05,I-06}/verdict.md`、`prototype/worldgen-bench/`、`synthesis/blueprint/prototype-results-worldgen.md`、`synthesis/blueprint/CONTENT_ONBOARDING_TUTORIAL.md`、`synthesis/blueprint/CONTENT_WORLD_LORE.md`。
> - 资料快照：`web_refs/idea-07/`（2026-12-17 经代理 `http://127.0.0.1:7892` 只读抓取；完整 URL↔文件表见同目录 `SOURCES.md`）：Wikipedia「Minecraft」「Dwarf Fortress」「RimWorld」「No Man's Sky」「Spore (2008 video game)」「Terraria」「Procedural generation」「Model synthesis / Wave function collapse」「Caves of Qud」「Cataclysm: Dark Days Ahead」；Dwarf Fortress Wiki「World generation」「Advanced world generation」；RimWorld Wiki「Scenario system / Scenario editor」；Terraria Wiki「Secret world seeds」；Factorio Wiki「Map generator」；outlines README（约束解码）。未运行任何被调研项目；小部分站点（Fandom、minecraft.wiki、DFHack wiki 等）返回 403/404，已在 `SOURCES.md` 记录尝试。
> - 证据口径：蓝图锚点写 `文件:行号` 或 `〔R0:编号〕`；网页写「Wikipedia『条目』」等并在 §7 列本地文件；推断、设计初值、成本推算分别标 `[推断]`/`[设计]`/`[推算]`/`[待验证]`；未实跑的新数字均标 `[推算]`，不改 `evidence-ledger.md`。术语沿用《新世界盒》统一口径（逻辑刻 tick、`world_seed`、`WorldId`、`data_hash`/`content_hash`/`rule_hash`/`world_hash`、`StageSeeds[0..31]`、`GEN_VERSION`、`GenParams`、`WorldHeader`、`GenStats`、`ModPin`、`PatchOp`、`SeedShare`、`Genesis`、`DataPack`、`StageSlot`）。

---

## 0. 结论速览（先给判断，后文给证据）

### 0.1 一句话判断

《新世界盒》其实已经有两块「种子即内容」的地基：**03 章的 `SeedShare` 短串**（`wb1-<size>-<seed:016x>-<style>-<land_permille>-<wind_dir>-<reject>-<gen_version>-<gen_t>-<content_hash[0..8]>`，`草案 03:1046-1089`）与 **23 章的内容 overlay/`ModPin`/`content_hash`**（`草案 23:455-640`）；22 章 Genesis（`prewarm_years`、`StageSeeds[16]`、GV-01…GV-10，`草案 22:886-931`）、`CONTENT_WORLD_LORE` 的 12 种族 / 12 信仰 / 14 神祇 / 8 条起源神话 / 7 时代模板、18 章新手预设（1024²、seed 3271、「初火界」、火种 S0，`CONTENT_ONBOARDING_TUTORIAL.md:142-151`）与 26 章 `wb_headless scenario`（`demos/*.ron`）则已经提供了「模板 + 开局条件」的素材。**缺少的不是能力，而是把它们装进同一个可分享、可校验、可迁移、可组合的「世界配方」外壳**，并把「玩家一句话 → 配方」与「配方 → 世界」两段的确定性边界钉死。

因此 I-07 的正确形态不是发明一门脚本语言或新生成器，而是：**以 03 章 `SeedShare` 为核升级出 `WorldSeedDoc`（RON 文档 `.wbseed` + 短码 `wb2-…`），把「地形生成参数、内容/Mod 钉选、世界规则包、Genesis 模板、开局预设、可选地图源」组合为一份数据；由闭集校验 + 确定性约束求解 + 默认补全决定它能否开世界；LLM（可选、默认关）只做「自然语言 → `WorldSeedDoc`」的翻译，输出必须通过同一个校验器，失败回退模板，绝不直接裁决世界。**

### 0.2 四条路线

| 路线 | 内容 | 与现行蓝图的关系 | 成本量级 `[推算]` | 主要风险 | 建议 |
|---|---|---|---|---|---|
| **A 极简：SeedShare v2（WorldSeedCard-lite）** | 只把 03 章 `SeedShare` 的 `schema` 升到 2，加 `world_name`、内容钉选摘要（`ModPin` 列表 + `content_hash`）、规则包 id、lore/genesis 模板 id、开局预设 id 与可选显示字段；不做 DSL、不做求解器；短码 `wb2-…` + `.wbseed.ron` 文件 | 完全落在 03 章 §7.6 与 23 章 `ModPin` 既有类型内；**零 R0 改动**；不新增存档段 | 2–3 人周（含测试） | 字段膨胀、短码变长、版本/内容不匹配体验 | **P0 立即做**（作为 B 的第一步） |
| **B 标准：World-Seed DSL（`WorldSeedDoc` + 约束编译 + 模板 + 短码/文件 + 本地种子库）** | 在 A 之上：统一文档 schema（`meta / terrain / content / rules / lore / start / source`）、闭集校验与 `ContentDiagnostic`、确定性约束求解/补全、`GEN_VERSION`/`data_hash`/`content_hash` 三轴兼容与 schema 迁移、规则包内容（挑战/每日）、Genesis 模板参数、内置预设（初火界/空白/永夜群岛等）、本地种子库与画廊（可选） | 复用 03 `GenParams`/`GenSource`/`WorldHeader`、23 overlay/`ModPin`/`PatchOp`、21 章 `WorldRules`、22 章 Genesis、18/26 章开局预设与 scenario；**P0 不需要 R0 v0.4**；P1 若需向 `WorldHeader` 新增字段或把 `WorldSeedDoc` 登记为跨 crate 纯类型，则按变更流程登记（见 §2.5） | 7–11 人周（含短码、迁移、测试与文档） | 范围蔓延成“第二套 Mod/第二套存档/第二套生成器”；规则组合不平衡；迁移面 | **推荐主线（P0 = A → P1 = B → P2 = B+）** |
| **C 平台：在线种子库 / 每日种子 / 榜单 / 世界护照云同步** | 在 B 之上做服务器：种子订阅、评分、每日固定种子、挑战榜单、世界回执/成就验证、云护照、Workshop 同源分发 | 需要后端/账号/治理/反作弊；与 01 章 MAY「种子分享与挑战」（`草案 01:160`）、23 章联机/Mod 分发；**不属于 v1 主线** | 12 人周+（不含长期运营） | 运营成本、审核、作弊、隐私、离线优先原则被稀释 | **延后**：v1 只做本地库 + 可复制文本/文件 + 可选手动分享；在线仅预留 `SeedCard` 文本格式 |
| **D 一句话生成世界设定（LLM 可选翻译器）** | 自然语言/几句设定 → 受 schema 约束的 `WorldSeedDoc`；LLM 只输出闭集 JSON/RON，经校验器 + 约束求解修正；离线模板（关键词→标签）兜底；无 LLM 时仍可用表单/随机 | 对齐 24 章既有岗位 4「开局设定重写 `LoreRewrite`」（`草案 24:50-65`）、三层分离（Fact/Narrative/Proposal）、`effects_enabled=false`、`external_inputs` 录制、`--no-llm` 默认；不新增运行时岗位类别 | D-lite（模板 + 约束解码适配）3–5 人周；D-full（多模型/质量调优）另计 | 幻觉、提示注入、断网、成本、文化敏感词、模型漂移导致同文本不同世界 | **D-lite 可选（P2，默认关）**；**驳回**「LLM 决定世界规则/直接写世界/每 tick 参与生成」 |

### 0.3 推荐路线

**B 分阶段（P0 = A，P1 = B 主体，P2 = B+D-lite 可选），C 延后，D-full 与「LLM 裁决世界」驳回。** 一句话：**「种子文档是数据，校验器是宪法，短码只是信封，生成器仍是唯一的造物主，LLM 最多是翻译。」**

### 0.4 分项判定

**该做（P0/P1）**

1. **`WorldSeedDoc`（`.wbseed`，RON 权威 + 短码 `wb2-…` 信封）**：统一承载 terrain/content/rules/lore/start/source；canonical 序列化 → blake3 → 短码或文件；任何分享都以文档为权威、短码只是可读入口（WS-01）。
2. **闭集校验 + 确定性约束求解/补全**：`validate_seed(doc, content) -> Vec<ContentDiagnostic>` 风格诊断（字段路径 + 修复建议）；`complete_defaults(doc)` 确定性补全；矛盾参数/互斥规则包/缺失内容 ID 一律报错或给可读建议，不静默改值（WS-03）。
3. **模板与预设（世界包）**：内置「初火界 3271 火种」「空白画布」「压力测试」「教学小世界 512² seed 7」等 `.wbseed` 预设 + 规则包 + lore 模板；18 章新手流程改为“选中一张世界卡”即可（WS-05/WS-14）。
4. **Genesis 模板接入**：把 22 章 `prewarm_years`、起源神话、种族/信仰权重、起始时代做成 `lore` 子块（WS-06）。
5. **版本与兼容**：`schema`/`gen_version`/`data_hash`/`content_hash` 四轴检查与迁移；`gen_version` 不符只提示不静默重算（延续 03 §7.6 既有纪律，WS-11）。
6. **本地种子库 + 导出预览卡**：`seeds/*.wbseed` + 索引 + 缩略图/统计 JSON；与 26 章 `wb_headless` 输出一致（WS-09）。

**延后（P2 之后 / 有需求再做）**

7. **LLM 一句话生成（D-lite）**：先做离线模板与表单，再在 24 章 `wb_narrative` 网关内加“世界设定翻译”任务（约束解码 + 校验 + 重试 ≤2 + 回退）；默认关、`--no-llm` 可用、录制可复现（WS-04）。
8. **每日/每周固定种子与社区挑战**：先把“日期 → 种子 + 规则包”的派生规则与本地榜单/回执跑通（WS-08/WS-15），在线榜单后置。
9. **世界基因组 Remix（交叉配方）**：作为编辑器附属小工具（WS-13）。
10. **地图蓝图（高度图/块表）打包进世界卡**：等 11 章编辑器与 `BlockMapSpec` owner 明确后接入（WS-12）。
11. **世界护照 + 回放/见证者展示联动**：与 I-06 P1 分支、I-05 导演联动（WS-02/WS-15）。

**驳回（当前形态）**

12. **通用脚本化生成 DSL / 在种子里写表达式或代码**：违反 I-01 裁决（数据 DSL，不建 `wb_script`）与 23 章“数据 Mod 不含代码”；种子只能是闭集数据。
13. **LLM 直接决定地形/事件/规则参数并跳过校验**、**每 tick 调用 LLM 生成世界**：违反 24 章禁止岗位与确定性铁律；驳回。
14. **把种子短码当唯一权威或把 `world_hash` 塞进种子卡强校验**：短码会随文档演进/截断；`world_hash` 是同构建+命令序列的结果，不是开局配方的一部分（作为可选“回执”由 I-06 重放验证，不进生成输入）。
15. **第二个 Mod/内容包管理器、第二套存档格式、在线账号体系**：全部复用 23 章 overlay/`ModPin`、12 章段 0–22；不做平行系统。

---

## 1. 奇思妙想概念（15 个）

> 每个概念统一八栏：想法 / 酷点 / 玩法价值 / 最小可行实现（MVI）/ 依赖接口 / 成本 / 风险 / 可测试性。成本单位为工程师人周（含测试，不含美术量产）。

### WS-01 世界名片：`WorldSeedDoc`（`.wbseed`）+ 短码 `wb2-…`

- **想法**：定义一份声明式世界配方 RON：`WorldSeedDoc { schema, meta{name,author,summary,tags}, terrain{gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, reject_attempt, gen_t, data_hash, content_hash}, content{pins:[ModPin], packs:[ContentPackRef]}, rules{rule_pack, overrides}, lore{genesis_spec, origin_myth, race_weights, faith_weights, era_start}, start{preset, fires, households, adults, starting_items, init_tick}, source{Procedural|Heightmap|BlockBlueprint}, checks{data_hash, content_hash} }`。短码 = canonical RON 的 blake3 前缀 + 压缩体（可选两种模式：`wb2s-` 仅 16 字节指纹引用“已发布预设”；`wb2f-` 内联完整文档 zstd+base32）。
- **酷点**：一张卡片/一串码重建同一世界；同一世界的 terrain/rules/lore 都能单独替换；像 Factorio「Map exchange string」与 Minecraft 种子那样一眼可分享（Wikipedia『Procedural generation』：“map seed is a (relatively) short number or text string”）。既有 03 章 `SeedShare` 的 `wb1-…` 正是它的前身，向下兼容解析。
- **玩法价值**：主播/社区挑战、教程发放、好友同图、WorldBox 式“来玩我的世界”UGC 第一入口。
- **MVI**：在 `wb_world::gen::SeedShare` 旁新增 `schema=2` 的 `WorldSeedDoc`（或 03 章内新类型），`to_text/parse/verify` 三函数；缺失字段取默认；未知字段拒绝（`deny_unknown_fields`）。
- **依赖接口**：03 `GenParams`/`WorldHeader`/`SeedShare`；23 `ModPin`/`content_hash`；12 段 1 meta。
- **成本**：2–3 人周（P0）。
- **风险**：字段过多导致短码过长（→ 分 `wb2s`/`wb2f`）；不同工具生成的 RON 格式漂移（→ canonical 序列化规则写死：字段顺序、整数表示、无注释、无 locale）。
- **可测试性**：高。`round_trip(doc)==doc`；同文档两次生成同 `content_hash`；短码解析失败给出具体位置；截断/篡改短码 → 明确 `SeedMismatch`。

### WS-02 世界护照（World Passport / 世界身份卡）

- **想法**：每个世界开局即有一张只读「护照」：世界名、seed、gen_version、`data_hash`/`content_hash`、规则包、内容钉选、创建日期（纪元）、作者、血统（父世界/分支/回放起点）；从段 1/2/3/4/5/18D 派生，不新增权威状态。
- **酷点**：世界像角色一样有“身份与履历”；与 I-06 的 If-世界分支（`parent_world_id/parent_tick`）天然拼成家谱；分享时一张卡说清“这是哪个世界、由谁生成、装了哪些内容”。
- **玩法价值**：社区传播、世界收藏、挑战溯源；为 I-05 编年史/截图导出提供元数据页眉。
- **MVI**：`WorldPassport::from_save(&save)` 纯函数渲染为 RON/文本；写入段 1 `meta` JSON（可选展示）；不参与 `world_hash`。
- **依赖接口**：R0 `SAVE-01/02/03/04/05/18`；23 `ModPin`；I-06 分支元数据。
- **成本**：1–2 人周。
- **风险**：护照字段若被误当权威 → 明确“只读派生、可重建”；版本号未来变更时旧护照需显示“已过期”。
- **可测试性**：高。读档后护照重算与保存值相等；改动护照不改变 `world_hash`（`passport_not_in_world_hash`）。

### WS-03 因果一致的参数约束求解（Seed Constraint Compiler）

- **想法**：玩家/作者写“意图”而不是精确参数：`style=archipelago, land_permille≈300, wind=West, climate=wet, include:["dwarf","dragon"], rule_pack="eternal_winter"`。编译器先做**闭集约束校验**（范围、互斥、依赖、内容 ID 是否存在、风格与 `land_permille` 是否冲突、Mod 依赖是否满足、规则包与 lore 模板是否兼容），再做**确定性补全**（缺省值、派生字段），最后可选做**确定性种子搜索**（在 `seed` 未指定时按 `hash(intent, n)` 递增尝试，最多 `K` 次，检查后验验收 `land_cells`、生境覆盖、GV-01…10，全固定工作量/固定尝试数，不用墙钟）。
- **酷点**：像 Dwarf Fortress 的「生成→校验→拒绝重试」但做成可解释的编译器：每条诊断给 `字段路径 + 违反的约束 + 建议修复`；把“调参玄学”变成“说需求、系统配参”。
- **玩法价值**：极大降低开局门槛；避免玩家输入矛盾参数得到劣质地图；给 LLM 翻译器一个可靠的落点（LLM 只管填意图字段，不负责算参数）。
- **MVI**：`validate_seed(doc, content_index) -> SmallVec<ContentDiagnostic>` + `complete_defaults(doc)` + `search_seed(intent, budget_attempts)`；全部纯函数、确定性、整数/定点。
- **依赖接口**：03 §3.4 后验验收规则与 `reject_attempt`；`wb_data` 的 `ContentDiagnostic` 格式与稳定 ID；23 依赖求解结果（只读）；R0 `C-04/BUD-GEN`。
- **成本**：2–4 人周（若不做通用 CSP，仅闭集规则，取低值）。
- **风险**：退化成通用约束求解器（→ 明确只支持闭集谓词：`Range/OneOf/Implies/Requires/Mutex/SumWeight`；不做任意布尔组合）；搜索不确定性（→ 尝试序号入文档，确保同输入同结果）。
- **可测试性**：高。属性测试：任何 `complete_defaults` 输出都过 `validate_seed`；诊断必含字段路径；同意图同 `search_seed` 结果相同；超预算返回 `SearchExhausted` 而非死循环。

### WS-04 一句话生成世界设定（Text→Seed DSL，LLM 可选 + 模板回退）

- **想法**：开局界面输入一段话（≤200 字）：“被永冬覆盖的群岛，矮人挖矿，信仰冰龙，历史只有两百年，火山很多。” → 得到一份 `.wbseed`：`{style: Archipelago, land_permille: ~250, lore:{origin_myth:"frost_exile", race_weights:{dwarf:0.6,...}, faith_weights:{ice_dragon:0.5}, prewarm_years:200}, rules:{rule_pack:"eternal_winter"}}`。路径：**文案 → 槽位抽取（模板/规则版）或 LLM 受约束输出（JSON Schema/RON 闭集）→ `validate_seed` → 约束求解修正 → 预览卡（世界名/生境/规则/神话摘要）→ 玩家确认 → 生成**。LLM 只产出 `WorldSeedDoc` 草稿，不调用生成器、不写世界、不改规则。
- **酷点**：把“世界设定”从程序员参数变成一句话；且**没有 LLM 也能用**（关键词表 / 同义词 / 模板槽位），联网模型只是“更容易听懂人话”。参考 outlines 的“结构化输出/约束解码”思路（`web_refs/idea-07/outlines-readme.md`）与 24 章岗位 4 `LoreRewrite` 的既有边界。
- **玩法价值**：内容创作者/新人第一分钟“许愿一个世界”；与 I-05 的“一句话故事”形成对称；可做“设定卡分享”（原文 + 生成出的 seed doc 一起存）。
- **MVI**：`SeedIntent` 中间表示（闭集槽位：地形风格/气候/种族/神祇/神话/历史长度/规则包/难度/特殊限制），模板提取器 + 可选 `wb_narrative` 任务 `SeedTranslate`（`effects_enabled=false`、默认关、录制 prompt/响应到段 22 `external_inputs` 或外部文件）；输出经 WS-03 校验，最多重试 2 次；永久回退到模板结果。
- **依赖接口**：24 章三层分离、`task_registry.ron`、双 System 注入隔离、预算/熔断、`--no-llm`；`wb_data` 稳定 ID（种族/神祇/神话/规则包候选闭集 ≤20 项/次）；03 `GenParams`。
- **成本**：D-lite 3–5 人周（模板 1.5、Schema/候选集 1、适配与录制 1、测试 1）；LLM 适配若用现成 HTTP 网关仅少量胶水。
- **风险**：模型编造不存在的 ID（→ 闭集候选 + 校验拒绝 + 重试）；提示注入（→ 双 System，玩家文本只进风格槽位；24 `INV-24-07`）；同文本不同模型给出不同世界（→ 结果落盘为 `WorldSeedDoc` 文件后与模型解耦，文档才是权威）；离线/隐私（→ 默认关、零网络可用）；“一句话”诱导过度承诺（→ 预览卡显示实际解析出的字段与“系统将保证的约束”）。
- **可测试性**：高。固定语料集断言：输出过 schema、所有 ID ∈ 候选集、`validate_seed` 零错误、同一响应重放得到同一文档、断网时模板路径仍可生成合法文档、LLM 超时/非法输出触发回退且记 `fallback_used`。

### WS-05 规则包 / 挑战种子（RulePack：世界规则的可分享组合）

- **想法**：把 21 章 `WorldRules`（如 `power_cost_mode ∈ {free, charges, faith}`、`pressure_field`、`volcano_winter`、`natural_dooms`）与 22 章世界规则（`genesis_default_years`、`ledger_retention`）等已有开关收拢为**命名规则包**（RON 内容）：`RulePack(id, name, description, rules: BTreeMap<WorldRuleId, Value>, conflicts, requires, tags)`。例如「永冬群岛」「无神时代（禁用神恩/神力或只留 3 项）」「灾难频发」「和平纪元」「极限人口」；Terraria「Secret world seeds」证明“种子可以改变机制而不仅是地形”（`web_refs/idea-07/terraria-secret-seeds.html`：“can affect the game's mechanics while playing in that world … change NPC shop inventories or permanently activate events”）；RimWorld scenario 的“permanent map condition / disable incidents / starting research / create incident repeat every X days”（`web_refs/idea-07/rimwiki-scenario.html`）给出“开局条件 + 规则覆盖”的成熟面板形态。
- **酷点**：一个规则包 = 一种玩法变体，且是**数据**：可校验、可哈希、可分享、可被 Mod 追加；不写代码。
- **玩法价值**：挑战玩法、主播企划、每日种子、难度阶梯；“同种子不同规则包”产生大量可重玩内容。
- **MVI**：`assets/base/rules/packs/*.ron` + `RulePackId`；加载期 `wb_data` 校验（每个 key 必须在已注册 `WorldRuleId` 闭集内、值域检查、冲突检查）；世界创建时合并进“世界规则表”并计入 `data_hash`（开局选定）；若允许运行中切换，则只允许“不影响已提交事实”的白名单项并落档（建议 v1 不允许运行中改）。
- **依赖接口**：21 章 `WorldRules`、`data_hash` 口径（`草案 21:1110`）；22 章 `genesis_default_years`；23 章内容 overlay（规则包作为 base/Mod 内容）；R0 `SAVE-04`（`data_hash` 含影响模拟的字段值）。
- **成本**：2–3 人周（内容 schema/校验 1、初版 6–10 个规则包 1、测试/金值 1）。
- **风险**：规则组合爆炸/不平衡（→ 先用 6–10 个经过 2,000 tick 冒烟的包；`conflicts` 声明互斥）；规则包进了 `data_hash` 但旧档没有 → 读档差异提示（12 §7.5 三档处置）；联机必须双方同规则包（`content_hash` 门控）。
- **可测试性**：高。每个规则包 `validate_ok` + 固定种子 2,000 tick 冒烟；同 seed + 不同规则包 → `data_hash` 不同且 `content_hash`（地形）相同、`world_hash` 按规则变化；未知 key 报错。

### WS-06 历史模板 / 神话种子（Genesis Spec）

- **想法**：把 22 章 Genesis（`prewarm_years ∈ 1..=500`，默认 0；`StageSeeds[16]`；`MAX_ATTEMPTS=8`；失败回落最小 Genesis；GV-01…GV-10 校验；`草案 22:886-931`）与 `CONTENT_WORLD_LORE` 的 8 条起源神话（`origin_myths.ron`）、7 时代、12 种族、12 信仰/14 神祇、命名基（12 套 `NameBase`）包装成 `lore` 子块：`{genesis_years: 0..=500, origin_myth: Option<MythId>, race_weights: BTreeMap<RaceId,Q12>, faith_weights: …, era_start: EraId, era_max: EraId, naming: NameBaseId, calendar: CalendarId}`。历史本身仍由 Genesis 引擎按种子**模拟**出来，模板只改“世界规则/权重/起点”，不写死事件。
- **酷点**：开局就是“有往事的世界”：五百年王朝兴衰、神话起源、遗迹与传说全部可追溯且同种子可复现；玩家能分享“我开局是龙裔遗民复国时代”的模板。
- **玩法价值**：直接服务 I-05 故事卡、I-06 回放与 22 章编年史；让“选世界”同时选“故事基调”。
- **MVI**：`GenesisSpec` RON（引用既有 `origin_myths.ron`/`eras.ron`/`races.ron`/`faiths.ron`，不新造内容类型）；生成入口在 `WorldGenSpec.lore` 传递；`GEN_HISTORY` 槽位按 22 章 `O-22-01` 待 R0 登记（暂用槽 16）；校验失败回落 `GenesisFallback` 并诊断。
- **依赖接口**：22 §7.1–7.4；`StageSeeds[16]`（R0 §2.4 已预留 16–31）；段 14 `facts`、16A/16D 初始态；`data_hash`（开关/权重入 data_hash）。
- **成本**：2–3 人周（不含已经要做的 Genesis 本体）。
- **风险**：预演耗时（`years × 成本`，见 §3）；权重全 0/非归一化（→ 校验归一化 Q12 求和）；历史模板与“自然涌现”冲突（→ 模板只给权重和起点，事件仍模拟）；GV 失败率（→ 确定性重试 + 回退 + 诊断）。
- **可测试性**：中高。同 seed+同 GenesisSpec 两次结果逐字节一致；GV-01…10 全过；`genesis_years=0` 时零 Genesis 事件；`origin_myth` 非法 ID 报错；模板不同 → 初始状态不同但地形 `content_hash` 相同。

### WS-07 内容包钉选与“世界=内容组合”（Content Pins / 缺料清单）

- **想法**：`WorldSeedDoc.content` 声明世界依赖的内容包/Mod 列表：`pins: [ModPin{id, version, content_hash, enabled, trust, mode}]`（直接复用 23 章 `ModPin`），以及 `data_hash`（最终内容哈希）。打开世界卡时，加载器按 23 章握手式流程比对：全齐且 `data_hash` 匹配 → 直接生成；缺失 → 输出可读清单 `Missing { mods:[…], packs:[…] }` 并提供“去订阅/禁用相关包/复制种子设置”选项；内容不一致 → 拒绝静默继续，显示差异（对齐 23 章 `ContentMismatch{missing, extra, hash_diff}` 与 D11 `content_mismatch_rejected`）。
- **酷点**：种子卡自带“配料表”；内容生态与种子生态互相导流；也允许“内容内联”小包（如几 KB 的规则包/命名包随卡打包），大包只引用。RimWorld 场景编辑器直接列出可用 mod/扩展（`web_refs/idea-07/rimwiki-scenario.html`：“Open Steam Workshop”按钮）与 CDDA「world settings and mods」（Wikipedia『Cataclysm: Dark Days Ahead』：“generates a world with different settings and mods”）是同类先例。
- **玩法价值**：UGC 生态可传播；避免“导入别人的种子结果地形不一样”的经典挫败。
- **MVI**：`content.pins` 字段 + `check_content(doc, installed) -> ContentCheckReport`；`wb_headless seed check <file>` 输出 JSON；不新造包管理器。
- **依赖接口**：23 `ModPin`、`ModManifest`、`DataPack`、`content_hash` 公式（`WBDH1`）；段 17 `mods`；R0 `SAVE-04/17/19`。
- **成本**：1–2 人周（多为对接与诊断）。
- **风险**：内容钉选引用 Mod 版权/分发（→ 只存 id+hash，不内联第三方资产；内联仅限作者原创/明确许可的小数据）；版本范围过窄导致频繁失效（→ 推荐钉精确 `content_hash` + 展示版本）；信任分级（复用 `Trust::{Verified, Unverified}`）。
- **可测试性**：高。缺一个 Mod → 报告列出；同内容不同加载顺序 → `data_hash` 同；篡改内容 → 明确失败；未知字段保留。

### WS-08 每日/每周固定种子（Daily / Weekly Seed）

- **想法**：`DailySeed(date, variant) = { seed: derive_seed(hash("daily" || date || variant)…, rule_pack: "daily_" || week, lore: 固定模板, size: 1024 }`，或内容目录 `assets/base/seeds/daily/2026-12-17.wbseed`。所有人同一天玩同一张世界卡（同 seed、同规则包、同 Genesis 模板）；目标由社区约定或内置“世界目标卡”（如“第 20 年人口 ≥ X / 建成奇观 Y / 存活到第 100 年”），成绩以本地记录为主。
- **酷点**：零服务器也能做“每日挑战”；因子是**确定性 + 可验证**：同一天同输入必然同世界（Wikipedia『Procedural generation』“same content exists at the same places for all players (thanks to a single random seed … )”）。
- **玩法价值**：社区话题、回访率、主播同图竞速；不需要在线服务即可起步。
- **MVI**：日期→`WorldSeedDoc` 纯函数（用固定盐 `derive_seed`）；`wb_headless daily --date YYYY-MM-DD --days 100 --out` 出指标/历史摘要；UI 一个“今日世界”按钮。
- **依赖接口**：R0 `derive_seed`（`HASH-01`）、23 规则包、22 Genesis、26 scenario、I-06 回放导出。
- **成本**：1–2 人周（本地版）。
- **风险**：日期时区/跨版本 `gen_version` 变化使今日种子不同（→ 种子卡固定 `gen_version` 并随版本归档旧卡；本地按机器日期可能不一致 → 允许手动选日期）；“榜单无服务端”易伪造（→ 用 WS-15 可验证回执，不做强安全承诺）；缺乏运营内容则冷启动（→ 先内置 7–14 张手工审过的卡）。
- **可测试性**：高。同日期两次生成同 `content_hash`；跨日期不同；时区显式参数化。

### WS-09 种子库 / 社区图鉴（Seed Library & Gallery）

- **想法**：本地“种子库”目录 `seeds/<id>.wbseed` + `index.ron`（标题、作者、标签、一句话简介、规则包、世界名、统计摘要 `GenStats` 摘录、缩略图 PNG 路径、`content_hash`）；支持导入（粘贴短码/拖文件/扫描目录）、导出、收藏、按标签筛选；预览卡用 `wb_headless` 输出（生境统计、陆地占比、河网/湖泊、`content_hash`）而非打开完整模拟。可选用离线渲染缩略图。
- **酷点**：把“分享一个种子”变成有图有数据的卡片流；与 25 章像素美术/截图回归共用缩略图管线；与 I-05 故事卡共享“一句话 + 事件摘要”的展示语法。
- **玩法价值**：内容发现与再利用；优秀创作者的舞台；官方可发“本周精选”。
- **MVI**：`SeedLibrary`（读目录/写索引）+ `wb_headless seed card --file x.wbseed --out card.json`；UI 网格视图（11 章）。
- **依赖接口**：03 `GenStats`、`content_hash`；26 输出格式；10/11 渲染/UI；23 Mod 目录（可选从 `mods/` 同源扫描）。
- **成本**：2–3 人周（本地版）。
- **风险**：恶意/超大文件（→ 大小上限、`parse` 前限长、字段白名单）；重复/过期卡（→ `content_hash` + 生成时间戳）；缩略图存储膨胀（→ 仅 PNG 小图、按需重建）。
- **可测试性**：中高。索引解析确定性；坏文件隔离不崩；缩略图/统计与 `wb_headless gen` 金值一致。

### WS-10 种子编辑器 / 参数调音台（所见即所得的 `.wbseed` 表单）

- **想法**：开局/编辑器界面把 `WorldSeedDoc` 映射为分组表单：世界名/尺寸/风格/陆地占比/风向/规则包/神话模板/历史长度/开局火种数……每项带范围、默认值、影响说明、依赖提示（如“选规则包 `eternal_winter` 会把温度整体下调”）；改动实时对应 RON 预览与诊断；可一键“掷骰子”（换 seed）或“锁定已调参数只随机其余”。预览尽量轻：参数/统计预览（陆地占比估算可用低分辨率或缓存）而非每次全量生成；确认生成时再做完整 17 步 + 后验验收。
- **酷点**：既服务新手（滑杆），也服务作者（直接看 RON、复制短码）；“调音台”而非“代码”。
- **玩法价值**：降低上手门槛；让参数与内容 ID 可发现。
- **MVI**：`wb_app` 表单（11 章 UI 规范）+ `validate_seed` 即时诊断 + `seed.to_ron()` 预览；不做自研编辑器框架（I-03 已裁决“吸收 LDtk/Tiled/JSON Schema 编辑体验，P3 后置可视化编辑器”）。
- **依赖接口**：11 章；03 `/`、`SeedShare`；26 章 `first-minute` 截图回归；`wb_render::ui`。
- **成本**：2–4 人周（可 P2）。
- **风险**：UI 膨胀与主线争资源（→ 表单复用“开局预设”界面，不新做独立应用）；预览成本（→ 仅统计预览、结果缓存、明确标注非最终）。
- **可测试性**：中。控件→文档 round-trip；非法输入即时诊断；预览不写档、不入 `world_hash`。

### WS-11 种子版本迁移与兼容（GEN_VERSION / schema 迁移）

- **想法**：`WorldSeedDoc` 带 `schema`（文档语法版本）、`gen_version`（生成算法版本）、`data_hash`（内容/参数）与 `content_hash`（预期地形指纹）。打开旧卡：① schema 旧 → 纯函数迁移链 `migrate_seed(vN→vN+1)`（参考 24 章 `schema_migrate_golden` 与 23 章 `data_schema` 迁移）；② `gen_version` 旧/新 → **不静默重算地形**，提示“此卡由旧版生成算法创建”，给出“以旧算法（若可得）重放 / 按当前算法重新生成（新 WorldId）/ 仅查看参数”三选一；③ `data_hash` 不同 → 列出差异（内容/规则包/Mod）；④ `content_hash` 与本地生成结果不同 → `SeedMismatch`，附首个差异字段/参数（对齐 03 §7.6 既有 `ShareMismatch` 与“旧档知情提示”纪律，`草案 03:1046-1089`）。
- **酷点**：种子是“长期资产”：十年后仍知道当年那张卡发生了什么；ASHFOLK 式 `generation-fingerprint` 知情提示的教训已被 03 章吸收，这里把它延伸到整份世界卡。
- **玩法价值**：信任与收藏价值；Mod/内容更新后不“炸卡”。
- **MVI**：`SeedMigration { from, to, f: fn(WorldSeedDocV1)->WorldSeedDocV2 }` 表 + `--check-seed` 诊断输出；golden 夹具。
- **依赖接口**：03 `GEN_VERSION`/`WorldHeader`/`ShareMismatch`；12 章版本迁移与 `Assumption`；23 章五字段兼容；R0 `SAVE-01`。
- **成本**：1–2 人周（首个迁移器与机制；后续按版本递增）。
- **风险**：迁移链累积复杂（→ 只迁语义、不迁派生；每版 golden 夹具）；旧算法不可得（→ 只提示不承诺重放；可存“预期统计 + content_hash”作证据）。
- **可测试性**：高。v1→v2 夹具；`gen_version` 不符时无副作用；同卡同版本同 `content_hash`；冲突时诊断可读。

### WS-12 地图源打包：高度图 / 块蓝图作为“世界卡来源”

- **想法**：把 03 章 `GenSource::{Procedural, Heightmap(HeightmapSpec), BlockBlueprint(BlockMapSpec)}` 纳入 `WorldSeedDoc.source`：高度图（PNG + sidecar JSON，含 `sea_level_px`/`elev_range_dm`/`seed`/`fingerprint`）与块构造（`BlockMapSpec`，`cell_size:1|8|32`、调色板 + 行索引）可以单独成文件并在卡中引用 `source_ref`（路径/内容哈希），或小图直接内联 base64（限尺寸，如 ≤64×64 块）。procedural 卡与 blueprint 卡可互相“提取”（把生成结果导出为高度图/块表再编辑，再作为新卡分享）。
- **酷点**：玩家的“手绘/工具生成地图”也能进入同一分享生态；`content_hash` 作为唯一验收（往返一致，T-WG-35）。
- **玩法价值**：地图创作、复刻真实地理、挑战图（小编织图）分享。
- **MVI**：`source` 枚举 + 引用的 base64/文件哈希 + 导入校验（尺寸 512/1024/2048、位深、拒绝抗锯齿颜色图、sidecar 必填）；`SeedShare` 不内联大图，短码只带 `source_hash`。
- **依赖接口**：03 §7.6（`GenSource`、`HeightmapSpec`、`BlockMapSpec`、PNG/JSON 导入导出）；11 章编辑器；23 章 Mod 地图；`Q-03-14`（`BlockMapSpec` owner 待裁决）。
- **成本**：2–3 人周（P2）。
- **风险**：数据体积（→ 外置文件 + 哈希引用）；来源文件缺失/篡改（→ 清晰报错）；`BlockMapSpec` 规格尚未定稿（→ 等裁决）。
- **可测试性**：高。导入→导出→再导入 `content_hash` 一致；坏 sidecar 拒绝；短码不因内联图而爆炸。

### WS-13 世界基因组 / 配方混剪（Seed Mixer / Remix）

- **想法**：把多张世界卡的“基因”交叉：`remix(A, B, policy)` 按字段来源选择（地形取 A、规则包取 B、神话模板取 C、开局预设取 A 的均分策略），生成一张新卡；支持“单字段变异”（只换 seed / 只换规则包 / 只换神话）并实时 `validate_seed`；若组合冲突（规则包与种族权重、海平面与陆地占比、历史长度与起始时代）由 WS-03 给出修复建议。
- **酷点**：像捏脸/配装一样“捏世界”；与 I-06“世界 Remix”区分：I-06 是**同一世界的时间分支**，这里是**开局配方重组**，两者共用“世界血统/护照”展示。
- **玩法价值**：高重玩性、创作辅助；社区可做“我的世界是 A×B×C”。
- **MVI**：`remix(docA, docB, choose: fn(field)->Source) -> WorldSeedDoc` 纯函数 + 校验 + 预览；不做自动遗传算法（可作后续）。
- **依赖接口**：WS-01 文档、WS-03 校验、WS-02 护照血统字段（只作展示）。
- **成本**：1–2 人周（P2）。
- **风险**：产生“合法但无趣/过难”的组合（→ 预览统计 + 后验验收 + 社区标签）；来源混杂导致难复现（→ 血统字段只作展示，不参与生成）。
- **可测试性**：高。交换律/幂等/来源断言；所有 remix 结果过校验；同输入同输出。

### WS-14 官方/社区世界包预设（World Packs）

- **想法**：把“新手默认世界”（1024²、seed 3271、「初火界」、火种 S0、`pack_id: "core_default"`、`start_era=stone_age`、`spin_up_cycles=150`，`CONTENT_ONBOARDING_TUTORIAL.md:142-151`）、“教学小世界”（512²、seed 7）、“空白画布”“压力测试”“永冬群岛”“龙之纪元”“无神时代”等做成 `assets/base/seeds/*.wbseed` + `world_packs.ron` 索引。启动界面 = 世界卡列表（带缩略图/标签/难度）+ “自定义”进入 WS-10 表单 / 粘贴短码 / 一句话生成（WS-04）。
- **酷点**：玩家第一眼看到的是“世界选择”，不是“参数表单”；官方预设本身就是“种子即内容”的示范。
- **玩法价值**：新手 3 次点击内看到活着（贴合 18 章首小时目标）；内容展示与难度分层。
- **MVI**：8–12 张 `.wbseed` 预设 + 索引 + 每张卡的金值 `content_hash` 与 2,000 tick 冒烟；`wb_headless scenario` 可直接读取 `preset` 名称。
- **依赖接口**：18 章预设与种子纪律（`CONTENT_ONBOARDING_TUTORIAL.md:151`）；26 章 `demos/*.ron`；03 金值；`CONTENT_WORLD_LORE` §1.5。
- **成本**：2–3 人周（含内容审校）。
- **风险**：预设与内容/数值更新不同步（→ 纳入 26 回归门禁，内容变更时重算金值）；预设太多让选择困难（→ 首屏 4–6 张，其余进“更多”）。
- **可测试性**：高。每张预设 `validate_seed` 零错误、`content_hash` 金值、冒烟指标达标（如人口≥下限、无 GV 失败、`ONB-T20` 类似断言）。

### WS-15 可验证世界回执（Seed Attestation：种子 + 命令日志 + 终态哈希）

- **想法**：给“挑战/每日种子”加一张可选**回执**：`Attestation { seed_doc_hash, build_hash, platform, start_tick, end_tick, command_log_hash, external_inputs_hash, final_world_hash }`；验证者用 `wb_headless replay --verify` 从同一 `WorldSeedDoc` 重放命令日志，逐检查点比对 `StateHash`/`world_hash`（复用 12 章回放等式、R0 `GATE-15`、I-06 的“防作弊靠可验证重放而非信任分享码”）。不是安全证明，而是“可复现声明”。
- **酷点**：无服务器也能让人相信“这局真是在这张卡上打出来的”；同时给未来社区榜单留接口。
- **玩法价值**：挑战赛/速度赛/主播活动的信任底座；世界史册可附“回执编号”。
- **MVI**：`Attestation` RON 文件 + `wb_headless replay --verify --attestation` 输出 `Ok/Mismatch` 与首个差异 tick；回执不入 `world_hash`（文件外置或段 1 meta 展示）。
- **依赖接口**：12 章回放等式与 `Command` 日志；R0 `GATE-15`、`NET-01`（同 build/平台或 DetL2）；I-06 回放/分支；26 测试族。
- **成本**：1–2 人周（复用现有 replay 校验）。
- **风险**：跨构建/跨平台不可验证（→ 回执写 build_hash/platform；仅同构建保证）；命令日志体积（→ 外置压缩）；被误当“防作弊”强承诺（→ 文案明确“可复现声明”）。
- **可测试性**：高。同卡同日志 → `world_hash` 一致；篡改任一命令 → 首个分歧 tick 可定位；`--no-llm` 下 external_inputs 为空也通过。

---

## 2. 蓝图整合（与现行契约/章节的接口与改动点）

### 2.1 边界铁律（先说不做什么）

1. **种子 DSL 不是脚本**：纯 RON 闭集数据，无表达式、无代码、无 `impl`；遵守 I-01 裁决 B（数据 DSL，不建 `wb_script`）与 23 章“数据 Mod 不含代码”。
2. **不是第二套 Mod 系统**：内容钉选 → `ModPin`；内容包/规则包/神话模板 → `wb_data` 内容 + 23 overlay 五阶段；不新建包管理器。
3. **不是第二套存档**：不新增段 0–22；世界卡与回执是**文件**（外置），开局时把必要字段写入既有段（`WorldHeader`/`gen_meta`、段 1 meta）；段号/入哈希口径以 R0 为准。
4. **不改 17 步生成**：种子只是 `GenParams`/`GenSource` 的打包；任何改变生成输出的改动仍必须升 `GEN_VERSION` 并重录金值（`草案 03:326-353`；R0 `SYS-0001`）。
5. **LLM 不进裁决/不进生成循环**：只做开局一次性的文本→文档翻译（24 章岗位 4 的延伸），`effects_enabled=false`、默认关、`--no-llm`、录制回放、模板 fallback。
6. **派生展示字段不入 `world_hash`**：护照/画廊/回执/摘要都是派生或外置文件；`world_hash` 只吃事实（M-08-2）。
7. **离线优先、确定性优先**：短码/文档只是信封，权威是 canonical 文档 + `content_hash`；同一文档在任何机器上必须解析为同一 `GenParams` 与同一 `data_hash`/`content_hash`（L1 同构建同平台；L2 跨平台目标）。

### 2.2 `WorldSeedDoc` 分层与字段（提议，非现行契约）

```text
WorldSeedDoc(
  schema: u16,                 // = 2（v2 文档语法；v1 对应 03 章 SeedShare，解析时自动上迁）
  meta: (name, author, summary, tags),             // 展示；入 canonical 文本但不单独入哈希（除 name 可选）
  terrain: (gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode,
            reject_attempt, gen_t, data_hash, content_hash),   // ≈ 03 GenParams + WorldHeader 投影
  content: (pins: [ModPin], packs: [ContentPackRef], data_hash), // 23 ModPin / content_hash
  rules: (rule_pack: Option<RulePackId>, overrides: BTreeMap<WorldRuleId, RuleValue>), // 21 WorldRules 闭集
  lore: (genesis: GenesisSpec),                     // 22 GenesisSpec（prewarm_years/origin_myth/race_weights/faith_weights/era_start…）
  start: (preset: Option<PresetId>, fires, households_per_fire, adults_per_household, starting_items, init_tick), // 18/26 开局
  source: (Procedural | Heightmap(HeightmapSpecRef) | BlockBlueprint(BlockMapSpecRef)), // 03 GenSource
)
```

- **分层复用而非重定义**：`terrain` 直接对应 03 章 `GenParams`/`WorldHeader`（`草案 03:35-80`）；`content.pins` 直接是 23 章 `ModPin`（`草案 23:927-975`）；`rules` 的 key 必须是 21 章 `WorldRules` 已注册闭集（`草案 21:722/1110`）；`lore` 引用 22 章 `WorldGenSpec.lore` 与 `CONTENT_WORLD_LORE` 内容 ID；`start` 复用 18 章预设与 26 章 scenario 字段语义；`source` 复用 03 §7.6 `GenSource`。
- **与 03 `SeedShare` 的关系**：`SeedShare` 是 `WorldSeedDoc.terrain` 的短码投影（v1）；v2 文档 `to_share()` 仍能导出 `wb1-…` 仅地形串（兼容旧工具），完整卡用 `wb2-…`。`parse` 接受 `wb1-…` 并升级为 v2（`content`/`rules`/`lore` 取默认）。
- **canonical 文本**：字段固定顺序、整数十进制、`BTreeMap` 排序、无注释/空白/尾随逗号、字符串 NFC；`doc_hash = blake3("WBSD2" || canonical_ron)`；`content_hash` 仍由生成输出决定（不要与 `doc_hash` 混用）。
- **归属建议**：`WorldSeedDoc` 作为**编排层文档**由 L4（`wb_headless`/`wb_app` 的 seed 载入器，与 26 章 `ScenarioFile` 同层）解析与调度，子块类型仍归各 owner（03/22/23/21/18），避免在 `wb_world` 里引入 `wb_mod` 依赖；若要让 P1 的“种子库/编辑器/校验器”共享同一强类型，建议把 `WorldSeedDoc` 纯类型登记进 `wb_api`（走 R0 变更）或 `wb_data::seed`（需 `wb_data` 不依赖 `wb_world`，故 terrain 子块做成与 03 `GenParams` 一一映射的字段结构）。**推荐先 L4 编排，待需要跨 crate 共享时再登记 `wb_api` 纯类型**。

### 2.3 与 `wb_data` / Mod overlay / `content_hash` / 23 章的接口

| 接口点 | 现行口径 | I-07 用法 | 是否需改动 |
|---|---|---|---|
| 内容加载阶段 0–5（I-03 P0） | Register → Load → Patch → Finalize → Hash/Publish；`ContentDiagnostic` | 规则包/神话模板/预设是普通内容文件；种子校验复用 `wb_data::validate` 的诊断格式与稳定 ID 校验 | 否（仅新增内容文件类型 `rules/packs/*.ron`、`seeds/*.wbseed` 的 schema 校验器归属 03/21/22） |
| `ModPin` / 段 17 `mods` | `{id, version, content_hash, enabled, trust, mode}`；未知/禁用 pin 保留 | `content.pins` 直接使用；种子打开时比对；缺失给 `Missing` 清单 | 否（若 `content.pins` 需要写入种子文件，只是引用类型） |
| `data_hash`/`content_hash`（段 4） | `data_hash = blake3("WBDH1" || sorted files || overlay_meta)`；`content_hash = data_hash`（握手用）；03 的 `WorldHeader.content_hash` 是**生成输出指纹** | 种子卡的 `terrain.data_hash`/`content_hash` 与段 4/18D 对齐；`doc_hash` 单独定义，不混用；缺内容时比对失败给差异 | 否（注意命名冲突：03 的 `content_hash` = 地形输出指纹 vs 23/段 4 的 `content_hash` = 内容哈希。建议 R0 注记/R2 统一口径：段 4 用 `data_hash`，03 用 `gen_content_hash` 或明确“生成输出指纹”，避免种子卡上两个 `content_hash` 歧义——**这是 I-07 发现的术语冲突，写入开放问题**） |
| `PatchList`/`PatchOp` 闭集 | Replace/Merge/Append/Prepend/Remove/RemoveList/Relative/When/New | 规则包/预设默认不内嵌 patch；若需“世界级微调”，只允许引用 `content.packs` 声明的 `PatchList`（走 23 overlay，不另造 DSL） | 否 |
| 版本兼容五字段（23 §6.1） | `proto/api_version/data_schema/save_schema/game_version` | 种子卡增加 `schema`（文档语法）与 `gen_version`（生成算法）；不复制五字段，只引用 | 否 |
| 握手 `ContentMismatch` | `{missing, extra, hash_diff}` | 种子加载复用同一诊断结构（本地“预握手”） | 否 |

### 2.4 与存档 / `gen_params` / `StageSeeds` / `GEN_VERSION` / 17 步 / 26 用例

- **存档**：`WorldHeader`（`草案 03:66-80`）已含 `gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, reject_attempt, gen_t, data_hash, content_hash`，对应 R0 `SAVE-18` 18D `gen_meta`（入 `data_hash`，T-12）与 `SAVE-05` `world_seed`、`SAVE-04` `data_hash`。I-07 的 `rules`/`lore`（GenesisSpec）/`start` 如果影响模拟，则必须进入 `data_hash`（世界规则/开关，`草案 22:921`、`草案 21:1110`）或初始状态（Genesis 事实进 `world_hash`）；**`gen_meta` 已是 `WorldHeader` 生成参数落点**，如需追加 `rule_pack_id`/`genesis_spec_hash`/`seed_schema` 字段，属于 03 的 `WorldHeader` 扩展 → **需 R0 v0.4 登记（字段 + 入 `data_hash` 口径），或先以“规则包/Genesis 字段各自进 `data_hash`（内容哈希），`gen_meta` 不改”的方式绕开**。
- **`StageSeeds[0..31]` / 槽位**：地形 17 步仍只用槽 0–15；22 章 Genesis 用槽 16（`StageSeeds[16]`，`草案 22:917`，**R0 仍标 0–15 固定、16–31 预留，`GEN_HISTORY` 未登记 → O-22-01 仍开**）。I-07 建议：P1 不动槽位；若 `GEN_HISTORY` 需要正式登记，走 R0 变更把槽 16 命名为 `GEN_HISTORY`，并声明“新增步骤只能取未用槽”；**种子 DSL 不引入任何新的随机槽**。
- **`GEN_VERSION`**：世界卡写死 `gen_version`；任何影响生成输出的改动（如 `erosion` 开启，R0 `SYS-0001` T-14）必须 +1 并重录金值；旧卡在新版打开只提示不静默重算（`草案 03:349-353`、`草案 03:1083-1089`）。`worldgen-bench` 金值（512² Continent 135 → `cc465ccd…` 等，`prototype-results-worldgen.md` §4）作为回归夹具的起点。
- **17 步**：种子不插入新步骤；后验验收（陆地 ±3%、河网连通、生境占比，`草案 03:382-387`）与最多 3 次 `reject_attempt` 重试仍由 `gen` 内部完成，结果写回 `WorldHeader.reject_attempt` 与 `content_hash`；`WorldSeedDoc.terrain.reject_attempt` 仅在“引用已生成结果/短码校验”时用于复现，生成入口默认从 0 开始。
- **18 章新手流程**：默认 1024² seed 3271「初火界」= 内置 `world_packs.ron` 的第一张卡；教学 512² seed 7 同理；`ONB-T20`（两次生成 NewPlayerWorld `content_hash` 一致）扩展为“从预设卡加载两次一致”；种子分享 UI 属 18 章开放问题（`CONTENT_ONBOARDING_TUTORIAL.md:819` 已列“种子分享 UI”），I-07 即其实现口径。
- **26 章用例（提议新增 `SD-T01…SD-T14`，登记到 14/26 的旁支族，不改现有 `R-01…R-25` 编号）**：
  - `SD-T01` 文档/短码 round-trip；`SD-T02` 同文档两次生成 `content_hash` 一致（L1）；`SD-T03` 未知字段/越界/非法 ID/互斥规则 → 诊断含字段路径；`SD-T04` 约束补全/搜索确定性；`SD-T05` 缺 Mod/内容不匹配 → 缺失清单（复用 `content_mismatch_rejected` 语义）；`SD-T06` `gen_version`/`data_hash` 不符 → 提示不静默重算；`SD-T07` schema 迁移 golden；`SD-T08` LLM 输出经校验、失败回退（若启用）；`SD-T09` 规则包改变 `data_hash` 且同 seed 地形 `content_hash` 不变；`SD-T10` GenesisSpec 过 GV-01…10 且确定性；`SD-T11` 回执重放 `world_hash` 一致、篡改可定位；`SD-T12` 高度图/块表来源往返 `content_hash` 一致；`SD-T13` 预设世界包金值与 2,000 tick 冒烟；`SD-T14` 每日种子同日期同结果。

### 2.5 是否需要 R0 v0.4？

- **P0（A：`SeedShare` v2/`WorldSeedCard-lite`）**：**不需要**。仅扩展 03 章 §7.6 的 `SeedShare` 文档（`schema=2`，可选字段；`wb1` 兼容解析），不改段 0–22、不改 `SystemId`、不改 `WorldHeader`、不加生成步骤、不改哈希口径。
- **P1（B 主体）**：若仅以“内容层”（`rules/packs/*.ron`、`seeds/*.wbseed`、`GenesisSpec` 引用既有内容、`gen_meta` 已入 `data_hash`）落地且**不向 `WorldHeader` 加字段**，也可**不改 R0**（世界规则/Genesis 字段经 `data_hash` 覆盖，初始 Genesis 事实经 `world_hash` 覆盖）。建议在 R0 v0.4（或 v0.3.2 勘误）做**三件小登记**（走 `CONTRACTS-R0.md:820-834` 的变更流程）：
  1. `WorldHeader`/`gen_meta` 增可选字段 `rule_pack_id`、`genesis_spec_hash`、`seed_schema`（入 `data_hash`；缺省 0/空，旧档兼容）；
  2. 槽 16 登记 `GEN_HISTORY`（关闭 `O-22-01`；`StageSeeds[16]` 已在 22 章使用）；
  3. 明确 16E“可选世界规则”子区的字段与哈希成员（若规则包允许运行中变更）；并新增 `TYPE` 登记 `WorldSeedDoc`（若放 `wb_api`）与类型 `RulePackId`/`PresetId`。
- **术语冲突提示**：03 的 `WorldHeader.content_hash`（生成输出指纹）与 R0 `SAVE-04 / wb_data / 23 章` 的 `content_hash`（内容最终态哈希）同名不同义（`草案 03:75-77` vs `R0:600`）。种子卡同时带两者会误导，建议 R2 文档统一为 `gen_content_hash`（03 输出指纹）与 `data_hash`（内容），R0 加注；**不改值、只改名/加注**。
- **与 24 章**：D-lite 若启用，新增 `LlmTaskKind::SeedTranslate`（或挂在岗位 4 `LoreRewrite` 的 `style/task` 扩展），属 24 章 task_registry 内容；需要 24 章 R2 注明“开局翻译任务只输出种子文档、不写本局状态（或写本局副本 `WorldSeedDoc` 文件）”，`effects_enabled=false` 保持。

### 2.6 与 I-03 / I-05 / I-06 的联动

- **I-03（内容 API）**：种子 DSL 是内容 API 的最大消费者之一：所有 `RaceId/FaithId/MythId/RulePackId/PresetId/ModId` 都必须来自 `wb_data` 稳定 ID 与闭集；诊断复用 `ContentDiagnostic`；`content_hash` 分层沿用 source/data/rule；规则包/预设/种子卡纳入 I-03 P1 的“生成派生物/文档/JSON Schema”（可用 JSON Schema 给编辑器与 LLM 约束解码）。
- **I-05（活世界导演）**：GenesisSpec 与 `origin_myths.ron`/`story_patterns.ron` 衔接（D-lite 已采纳）；种子画廊可用 Director 只读排序出的“世界名片摘要”（高 salience 事件 1 句）；LLM 若做“一句话世界”的展示文本，归 24 章说书人声音（Narrative 不入 `world_hash`），世界生成只用 `WorldSeedDoc`。
- **I-06（时间机器）**：I-06 分支保留原 `world_seed`、只换 `WorldId`/epoch；同一 `WorldSeedDoc` 可新建多个 `WorldId`；若-分支的 `parent_world_id/parent_tick/parent_world_hash` 与 WS-02 护照血统共用展示；WS-15 回执直接用 I-06/12 章的回放校验；I-06 TM-10「世界名片与分享码」与本议题 WS-01 合并口径（I-06 延后的“分享码/Remix”应引用 I-07 的 `WorldSeedDoc`，不另立格式）。
- **I-01/I-02**：无脚本、无模型推理；种子不携带脚本。

---

## 3. 性能/成本模型 `[推算]`

> 除标注外均为推算；实测锚点：worldgen-bench 1024² 1T ≈ 527 ms / 8T ≈ 234 ms（预算 300/100 ms），512² ≈ 129/60 ms，2048² ≈ 2160/941 ms（`prototype-results-worldgen.md` §2）；`content_hash` 在步骤 15 写入（约 11 ms@1024²）；`save-bench` 1024² 整档读档 ≈ 52 ms、编码 62 ms（I-06 引用）。

| 项 | 估算 | 依据/说明 |
|---|---|---|
| 解析 `WorldSeedDoc` + 校验（无 Mod，纯内容索引） | `[推算]` 0.2–1 ms，文档 ≤8 KiB | 纯 RON 反序列化 + 闭集查表；不涉及生成 |
| 短码生成（canonical + blake3 + base32） | `[推算]` <0.05 ms；`wb2f` 码长 200–600 字符（zstd 后） | 文档 1–4 KiB；base32 4/5 膨胀 |
| 约束校验/补全（WS-03 闭集） | `[推算]` 0.1–0.5 ms | 数十条闭集谓词；无搜索 |
| 确定性种子搜索（若启用） | 每次尝试 = 1 次完整生成（1024² 1T ≈ 0.53 s / 8T ≈ 0.23 s，**若验收还要 +validate/prewarm ≈ 17 ms**）；上限 `K=4` → `[推算]` 最坏 2.1 s（1T）/ 0.94 s（8T）@1024² | `[推算]` 由 worldgen-bench 外推；与 DF 式拒绝重试（最多 3 次）同量级；UI 需进度/可取消；**默认 K=0（不搜索），仅“帮我找种子”按钮触发** |
| 规则包合并 + `data_hash` | `[推算]` <1 ms（随内容文件数线性） | 复用 23 章 `Hash/Publish` |
| Genesis 模板（`genesis_years=200`） | `[推算]` 秒级–十秒级（依赖 22 章 Genesis 实现；按简化宏观预演，`years×400 tick` 的宏观抽签，非全量 8 阶段）；`[待实测]` | 22 章默认 `prewarm_years=0`；建议 UI 默认 0/100，200–500 明确提示耗时 |
| 本地种子库载入 100 张卡 + 缩略图 | `[推算]` <100 ms；索引 RON <64 KiB；100 张 256² PNG 缩略图 ≈ 2–8 MiB | 缩略图按需缓存；统计摘要复用 `GenStats` |
| 每日种子派生 | `[推算]` <0.01 ms（`derive_seed` 纯函数） | R0 `HASH-01` |
| WS-15 回执重放校验 | `[推算]` = 回放 tick 数 × 单步成本（10 Hz 实时；save-bench 10,000 tick 回放校验 0.476 ms/tick 为 I-06 引用之原型口径）`[待复核]` | 只对“提交回执”时跑；与正常游戏无关 |
| LLM 翻译一次（D-lite） | `[推算]` 1 次调用，输入 ≤1.5k tokens + 输出 ≤0.6k tokens；按 24 章预算口径（每世界 `max_calls=400`/`max_tokens=300_000`）占比 ≈0.2%/0.5%；年成本量级 <$0.01（单次） | 24 章成本模型（I-05 引用：≈82 次/年、≈72k tokens/年、$0.007–0.34/年，按 F=200 推）；开局一次性，远低于叙事预算 |
| 存储 | 每张 `.wbseed` 1–8 KiB；100 张 <1 MiB；回执 1–4 KiB | 外置文件，不入存档段 |

**预算归属**：全部在**非模拟热路径**（加载期/开局前/UI 线程外）；不占 4.00 ms tick、不新增 `SystemId`、不改 `C-04/BUD-*` 预算；重生成成本归 `BUD-GEN`（已有）。**唯一需警惕的是“种子搜索”与“Genesis 预演”叠加**：建议搜索默认关，Genesis 默认 0 年，两者同时开启时 UI 必须显示预估耗时与进度。

---

## 4. 原型验证计划（最小可跑，1–2 个）

- **P1（优先，1–2 天）：`prototype/seed-doc`（std-only Rust 或脚本级）**
  - 内容：把 03 章 `SeedShare` 的 `wb1` 格式与 `wb2` `WorldSeedDoc` 做解析/规范化/短码往返；`validate_seed` 闭集诊断（范围/互斥/未知 ID/缺 Mod）；读取 `prototype/worldgen-bench` 的 `GenParams`/金值，断言“同一 doc → 同一 `GenParams` → 同 `content_hash`（在原型哈希口径内）”；做 20 组夹具（合法/越界/互斥/旧版 v1/缺字段/带未知字段）与属性测试。
  - 门槛：100% round-trip；诊断均带字段路径；`wb1` 旧串全部可升级；不引入新依赖。
  - 产出：`synthesis/ideas/I-07-world-seed-dsl/experiment.md`（若继续）或直接并入后续实现任务。
- **P2（次优先，2–3 天）：约束求解 + GenesisSpec 夹具 + 每日派生**
  - 内容：`search_seed(intent, K)` 在 worldgen-bench 上跑 1024²/512² 小样本统计（平均尝试次数、耗时、失败率）；每日派生 `date→doc` 的时区/版本行为；规则包合并 → `data_hash` 变化、同 seed 地形 `content_hash` 不变的断言。
  - 门槛：记录实测尝试分布与耗时（标 `【原型实测·开发机】`）；若平均尝试 >2 或单次搜索 >2 s 则默认 K=0 并降级为“提示换 seed”。
- **P3（可选，不阻塞）**：LLM 翻译 dry-run（离线 mock 响应 + 固定 30 条语料），断言 schema 合法、ID ⊆ 候选集、回退路径；**不接真实模型也能验证边界**。

---

## 5. 风险与开放问题

| 编号 | 风险/问题 | 类型 | 建议/去向 |
|---|---|---|---|
| Q-07-01 | 03 的 `WorldHeader.content_hash`（生成输出指纹）与 R0/23 的 `content_hash`（内容哈希）同名不同义 | 术语冲突 | 建议 R2 统一命名（如生成输出指纹改名 `gen_content_hash`），R0 加注；不改值。写入 INBOX |
| Q-07-02 | `WorldSeedDoc` 归属哪个 crate（`wb_world::gen` 不能依赖 `wb_mod`；`wb_data` 不依赖 `wb_world`） | 架构 | 推荐 L4 编排 + 子块引用 owner 类型；需跨 crate 强类型时登记 `wb_api` 纯类型（R0 v0.4）。与 02/12/23 owner 会签 |
| Q-07-03 | `WorldHeader`/`gen_meta` 是否追加 `rule_pack_id`/`genesis_spec_hash`/`seed_schema` | 契约 | 建议 R0 v0.4 小登记；不追加时用“规则/Genesis 各自进 `data_hash`”落地 |
| Q-07-04 | 槽 16 `GEN_HISTORY` 登记（`O-22-01`） | 契约 | 随 R0 v0.4 关闭；不阻塞 `genesis_years=0` 默认档 |
| Q-07-05 | Genesis 预演真实耗时（100/200/500 年 @1024²/2048²）与 `StageSeeds[16]` 重试成本 | 性能 `[待实测]` | 22/13/03 实测后定默认值与 UI 提示；复用 `reject_attempt` 上限 |
| Q-07-06 | 规则包是否允许运行中平滑切换（如“和平模式”） | 玩法/确定性 | 建议 v1 不允许；只在新开局选；若允许，仅白名单非事实项并须入档/入哈希（走 R0） |
| Q-07-07 | LLM 翻译的模型漂移/隐私/离线 | 产品 | 文档落盘后与模型解耦；默认关、`--no-llm`、模板兜底；不承诺“同文本跨模型同世界” |
| Q-07-08 | 短码长度与“已发布预设引用”依赖服务器/索引 | 格式 | `wb2s` 仅引用内置/本地已安装预设 id+`doc_hash`；找不到则报错并提示粘贴 `wb2f`/文件；不强制联网 |
| Q-07-09 | 规则包组合不平衡/不可通关 | 内容 | 初版只放 6–10 个经冒烟审过的包；每个包带 `tags`/`difficulty`/`conflicts`；26 门禁跑 |
| Q-07-10 | 种子卡与 Mod 版权/分发 | 合规 | `content.pins` 只存引用（id/version/hash）；不内联第三方资产；内联仅限原创/许可数据；复用 `Trust` 分级 |
| Q-07-11 | 与 I-06 分享码/世界名片重复 | 协同 | I-06 延后的 TM-10/TM-15 统一引用 I-07 文档格式；I-06 只保留“回执/分支血统/回放导出” |
| Q-07-12 | 是否需要专门的“种子 DSL 章” | 文档 | 不新增章：03（GenParams/SeedShare/GenSource）、23（ModPin/content_hash）、22（Genesis）、21（WorldRules）、18/26（预设/scenario）各 owner 加小节；27 登记术语（WorldSeedDoc / RulePack / GenesisSpec / SeedLibrary / SeedAttestation） |

**总风险判断**：技术风险主要在“边界纪律”而非算法——只要坚持“文档是数据、校验器统一、生成器唯一、LLM 只翻译”，成本与确定性都可控；最大不确定性是 Genesis 预演耗时与规则包内容质量，两者都用“默认关 + 金值/冒烟门禁”控制。

---

## 6. 辩论题清单（≥8；供 `debate.md` 正反方使用）

1. **种子文档应是“单一超级文档”还是“地形 SeedShare + 独立 scenario/Mod 清单的三件套”？** 前者分享方便但字段膨胀/跨 owner；后者各司其职但玩家要带三个文件。是否 `WorldSeedDoc` 只做“引用信封”，而规则包/Genesis/scenario 仍以独立内容文件存在？
2. **`WorldSeedDoc` 应归属 L4 编排文档，还是登记为 `wb_api` 纯类型（触发 R0 v0.4）？** 前者零契约改动但有重复解析；后者统一强类型但增契约面与冻结成本。
3. **要不要“确定性种子搜索”（WS-03 的 `search_seed`）？** 它提升“说需求就出好图”的体验，但会放大生成耗时（×K）并可能诱导玩家跳过调参；是否默认 K=0、仅显式按钮触发？
4. **短码 `wb2` 应内联完整文档（`wb2f`）还是只做“引用 + 指纹”（`wb2s` 需要注册表/预设）？** 权衡可移植性 vs 长度 vs 服务器依赖；是否需要离线可用的两种模式并存？
5. **规则包（RulePack）属于“内容（data_hash）”还是“世界规则状态（world_hash/16E）”？** 对开局选定、运行中不可变的规则，进 `data_hash` 是否足够？若允许中途切换，确定性与联机/回放怎么守？
6. **Genesis 模板应该做到多深？** 只做 `prewarm_years`+权重/起点（本次建议），还是允许“指定历史事件/王朝/神话应验”的脚本化历史模板？后者是否会破坏“历史由模拟涌现”的 22 章原则？
7. **LLM 翻译的合法边界在哪？** 只填闭集槽位（模板也能做）是否足够？是否允许 LLM 输出自由文本世界名/简介/规则组合建议？若模型给出未注册的种族/神祇/规则，是拒绝重试、忽略还是自动新建内容（后者是否越过 I-03 内容治理）？
8. **“一句话生成世界”应由 24 章 `wb_narrative` 网关承载（复用预算/录制/双 System），还是做一个独立的离线开局工具（不进游戏运行时）？** 前者统一治理但耦合叙事层；后者简单但缺录制/重试/回退基础设施。
9. **每日种子/挑战是否需要在线服务与榜单？** 本地日期派生 + 可验证回执（WS-15）的“无服务器挑战”是否足够支撑社区？没有服务端权威时，回执对防作弊的价值边界在哪里（同构建/跨构建、改命令日志）？
10. **种子卡是否应携带 `content.pins`（强钉选）还是“软引用 + 缺料时降级提示”？** 强钉选可复现但卡易失效（Mod 更新/下架）；软引用友好但可能造成“同卡不同图”。是否默认钉精确 `content_hash`、允许用户显式“按当前内容重算（新 WorldId）”？
11. **世界护照/画廊/回执等“展示与社交层”是否值得进主线？** 它们不改变模拟与确定性，却会拉高 UI/文件/审核/运营复杂度；遵循“合理最优”，应只做哪 1–2 个（如：开局预设 + 短码/文件分享），把哪些留给后期或社区工具？
12. **`WorldSeedDoc` 与 03 `SeedShare` 的兼容策略**：是继续扩展 `wb1` 字符串（追加字段、旧解析器容忍前缀）还是新开 `wb2` 双轨（`wb1` 只读兼容）？以及是否能接受“R2 把 03 的 `content_hash` 改名/加注”这一术语修正？

---

## 7. 参考来源（本地锚点 + `web_refs/idea-07/`）

**本地蓝图与原型（权威）**：`从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md`（§1.2 `GenParams`、§3.1 17 步、§3.2 `StageSeeds`/`GEN_VERSION`、§3.4 后验验收、§7.6 `GenSource`/`SeedShare`/版本兼容、§10 决策 D-03-06/11/12、§12 开放问题）；`…/23-多人联机与Mod架构.md`（§3 overlay 五阶段、`ModPin`、`PatchOp`、`content_hash`、§6.1 版本兼容）；`…/22-宏观历史与涌现叙事.md`（§7 Genesis、GV-01…10、命名、历法）；`…/24-LLM叙述层可选架构.md`（§1.1–1.3 三层分离与合法/禁止岗位、`LoreRewrite`）；`…/21-天气灾害与神话神力.md`（`WorldRules`、`data_hash`）；`…/01-需求与约束.md`（MAY 种子分享与挑战）；`…/18-启动提示词.md`（启用骨架/纪律）；`…/26-Demo与逻辑验证用例集.md`（V0–V4、`wb_headless scenario`）；`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（`C-02/SYS-0001`、`C-02/HASH-01`、`C-03/SAVE-04/05/16/17/18/20/21/22`、`C-03/CRATE-*`、`C-03/NET-01`、`C-04`）；`synthesis/blueprint/SHARED_CONTEXT.md`（§9–§14，M-01…M-11）；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`I-03-content-api-system/verdict.md`、`I-05-living-world-director/verdict.md`、`I-06-world-time-machine/verdict.md`；`prototype/worldgen-bench/README.md` 与 `synthesis/blueprint/prototype-results-worldgen.md`；`synthesis/blueprint/CONTENT_ONBOARDING_TUTORIAL.md`（§2.1 推荐种子/预设、种子纪律）；`synthesis/blueprint/CONTENT_WORLD_LORE.md`（§1.5 开局、`origin_myths.ron`、`eras.ron`、种族/信仰/命名）；`E:/新worldbox项目调查/game/crates/wb_world/src/gen/params.rs`（当前实现参数常量；种子分享/GenSource 尚未在实现仓库落盘）。

**网页快照（概念/先例旁证，均 2026-12-17 抓取；详见 `web_refs/idea-07/SOURCES.md`）**：

- `wiki-procedural-generation.html`（Wikipedia『Procedural generation』：`map seed` 是短数字/文本串；同种子同内容便于玩家分享发现）。
- `wiki-minecraft.html`（Wikipedia『Minecraft』：speedrunning 的 Random-Seed 类别；程序化生成的不可预测性）。
- `dfwiki-world-gen.html`、`dfwiki-advanced-world-gen.html`（Dwarf Fortress Wiki『World generation』『Advanced world generation』：参数集 `world_gen.txt` 可复制粘贴、4 个 seed、End Year、savagery/volcanism/mineral 参数、拒绝重试参数、`export-worldgen`）。
- `rimwiki-scenario.html`、`rimwiki-scenario-editor.html`（RimWorld Wiki『Scenario system / Scenario editor』：scenario 决定开局状况、永久地图条件、事件、禁用/创建事件、起始科技、可保存/编辑/随机化 seed；Workshop 按钮）。
- `terraria-secret-seeds.html`（Terraria Wiki『Secret world seeds』：特殊种子改变机制而不仅是地形，可组合、可输入标识符发现）。
- `factorio-map-generator.html`（Factorio Wiki『Map generator』：预设 Death world/Marathon 等、手动设置、Map exchange string `>>>eNp…` 可分享整份生成设置、seed 是生成设置之上的随机起点）。
- `wiki-spore.html`（Wikipedia『Spore (2008 video game)』：Sporepedia 自动上传/下载他人创作、异步分享）。
- `wiki-no-mans-sky.html`（Wikipedia『No Man's Sky』：仅作程序化宇宙/分享概念背景；glyph 页面未取得，未作细节锚点）。
- `wiki-caves-of-qud.html`、`wiki-cataclysm-dda.html`（Wikipedia：部分预生成+部分程序化；开局前以不同设置与 mods 生成世界再选 scenario）。
- `wiki-wave-function-collapse.html`（Wikipedia『Model synthesis / Wave function collapse』：约束求解式程序化生成家族，Gumin 2016 推广；仅作“约束求解”旁证，I-07 不引入 WFC）。
- `outlines-readme.md`（outlines：结构化/约束解码生成，仅作 LLM 输出受 schema 约束的旁证）。
- 未取得（记录尝试）：`minecraft.wiki/w/Seed_(level_generation)`（403）、Fandom `nomanssky.fandom.com/wiki/Glyph` 与 `worldbox.fandom.com`（403）、`wiki.factorio.com/index.php?title=Map_exchange_string`（404）、Wikipedia『Songs of Syx』（404）、`wiki-minecraft-seed.html`（404）。

**报告引用方式**：正文以「草案 N 章:行号」「〔R0:编号〕」「Wikipedia『条目』」「Dwarf Fortress Wiki」等指代，本地文件↔URL 映射见 `web_refs/idea-07/SOURCES.md`。
