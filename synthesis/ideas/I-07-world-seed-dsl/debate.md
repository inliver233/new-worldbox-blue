# I-07 议题辩论记录：「世界种子即内容」——World-Seed DSL、一句话生成世界与程序化世界共创

> - 议题：I-07（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-17｜主持与裁判：I-07 辩论主持子进程（中立）
> - 主要依据：`synthesis/ideas/I-07-world-seed-dsl/exploration.md`（下称“探索报告”，引用写作 `探索 §x.y`，约 4.4 万字节）；`web_refs/idea-07/SOURCES.md` 与同目录 27 个 2026-12-17 抓取快照；`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（下称 R0，按编号引用 `〔R0:C-0x/…〕`）；`synthesis/blueprint/SHARED_CONTEXT.md` §9–§14（M-01…M-11）；`synthesis/blueprint/prototype-results-worldgen.md`（下称“worldgen 实测”）；草案 01/03/18/21/22/23/24/26/27 章（下称“草案 N 章”）；`synthesis/blueprint/CONTENT_ONBOARDING_TUTORIAL.md`、`CONTENT_WORLD_LORE.md`；`synthesis/ideas/{I-01,I-02,I-03,I-05,I-06}/verdict.md`；实现仓库现状（`game/crates/wb_world/src/gen/{mod.rs,rng.rs,hash.rs,params.rs}`、`game/crates/wb_core/src/hash.rs`、`game/crates/wb_headless/src/cli.rs`、`workspace/state/impl_tasks.csv`，按本次辩论可读到的代码与记录为据）。
> - 口径：只使用有来源锚点的论据；推断标 `[推断]`、归纳标 `[归纳]`、设计建议标 `[设计]`、待验证标 `[待验证]`、本机实测标 `[原型实测·开发机]`、目标值标 `[目标]`；探索报告中的成本数字均为 `[推算]/[估算]`，不得当作验收阈值；外部网页均以 `web_refs/idea-07/` 的 2026-12-17 快照为准；实现仓库的 `GEN_VERSION=2`、草案哈希 `Hasher256`、`GenTuning` 等均为本次辩论新核对的代码事实，优先于探索报告的抽象描述。
> - 立场安排：正反两方均为“最强论据”陈述，不代表裁判结论；裁判结论见 §0、§4、§5、§6。

---

## 0. 裁判速览

1. **推荐路线**：建议主进程裁决为 **“I-07 采纳 B 分阶段（P0 / P1 / P2），延后 C 与次生概念，驳回脚本化种子 DSL 与 LLM 裁决世界”**，但相对探索报告做六处收紧（详见 §4.2）：
   - **P0（现在可做，R0 v0.3.1 内，零契约改动）**：把 03 章 `SeedShare` 升为 schema 2 的**完整生成参数卡**（补齐 `enable_prewarm`/`enable_sites`/`tuning_profile` 等所有影响输出的字段；`tuning` 以命名档 id + 哈希钉选，不内联任意浮点调参）；`wb1` 只读兼容并按缺省升级；canonical RON 文件 `.wbseed`；`wb_headless seed show/check` 只读子命令；4 张内置预设卡（「初火界」3271、教学 512² seed 7、空白、压力）；**不做**短码压缩/本地库/UI/LLM。成本 1.5–2.5 人周 `[估算]`。
   - **P1（条件立项，需 R0 v0.4 小幅增量）**：`WorldSeedDoc` 编排文档（L4 `wb_headless`/`wb_app` 拥有，子块复用 03/21/22/23/18 类型）＋`validate_seed`/`complete_defaults` 闭集校验＋6–8 个 `RulePack` 内容＋`GenesisSpec`（默认 `prewarm_years=0`，可选 100 年须实测门控）＋本地种子库目录与索引；世界护照为只读派生（段 1 meta，可选）。成本 5–8 人周 `[估算]`。
   - **P2（延后、默认关、逐项 go/no-go）**：D-lite 一句话生成（`wb_narrative` 的 `SeedTranslate`，只输出闭集槽位 `SeedIntent`，经校验器与模板兜底）＋每日种子纯函数派生＋`SeedAttestation`（复用 I-06/12 回放校验，明确“可复现声明、非防作弊”）＋`search_seed`（默认 K=0）＋Remix＋高度图/块蓝图来源打包＋画廊缩略图/表单 UI。
   - **延后**：在线种子库/榜单/云护照/账号体系（C）；Workshop 同源分发；服务端权威的挑战赛。
   - **驳回**：种子内表达式/脚本（违反 I-01 裁决 B 与草案 23:449“数据 Mod 不含代码”）；LLM 直接决定地形/规则/事件并跳过校验、每 tick 调用 LLM；把短码当唯一权威；把 `world_hash` 作为种子卡硬校验或生成输入；第二套 Mod 管理器/第二套存档格式/新存档段/新 `SystemId`/新 crate；规则包运行中切换；把 `WorldSeedDoc` 做成通用 CSP 或生成器插件。
2. **最强正方论据**：① 地基已存在：03 `SeedShare`（草案 03:1063-1080）与 `WorldHeader`（草案 03:65-81）已写死“生成参数全部入档，禁止只存 seed”；23 章 `ModPin`/`content_hash`（草案 23:634-638、949）、22 章 Genesis（草案 22:886-931）、18 章「初火界」预设（`CONTENT_ONBOARDING_TUTORIAL.md:142-151`）与 26 章 `ScenarioFile` 都已备料；I-07 主要是“装壳 + 校验 + 模板”，不是新生成器。② 实现仓库已到 i6-worldgen 合并（`impl_tasks.csv`：`i6-worldgen … merged 85801d1`），`GenParams`/`WorldHeader`/`GEN_VERSION`/`StageSeeds` 已落盘（`game/crates/wb_world/src/gen/mod.rs:207-345`），P0 是自然的小增量。③ 先例成熟：Factorio「Map exchange string」把整份生成设置压成可分享字符串（`factorio-map-generator.html:393-394`）；DF `world_gen.txt` 可复制粘贴、缺 token 用默认（DF Wiki『Advanced world generation』）；RimWorld scenario 编辑器可保存/加载/随机化 seed 并设永久规则（RimWorld Wiki『Scenario』）；Terraria 秘密种子改变机制而非只改地形（Terraria Wiki『Secret world seeds』）；Wikipedia『Procedural generation』明确“同种子同内容便于玩家分享”。④ 成本低、可逆：全部在非模拟热路径（加载期/开局前），不占 4.00 ms tick、不新增 `SystemId`、不改 17 步；P0 失败可整块回退。
3. **最强反方论据**：① **重叠**：`WorldSeedDoc` 的 `content`/`rules`/`lore` 分别撞上 23 章 overlay/`ModPin`、21 章 `WorldRules`（`power_cost_mode` 等已属 `data_hash`，草案 21:722）、22 章 Genesis；不做成“引用信封”就会变成第二套 Mod/规则/历史系统。② **不可复现**：探索的 `terrain` 字段漏了实现里的 `enable_sites`/`enable_prewarm`/`tuning`（`GenTuning` 约 50+ 字段，`params.rs:272+`），同 seed/style 不同 tuning 会产出不同 `content_hash`；且实现 `content_hash` 仍是草案 `Hasher256`（`gen/hash.rs:4-9`），`wb_core` 尚无 blake3 实现（`wb_core/src/hash.rs:9-10`），`GEN_VERSION` 已在实现期由 1 升到 2（`gen/rng.rs:36`）——在哈希实现与生成器冻结前把 `content_hash` 写进分享卡并当硬校验，等于给未来每次合法升级制造“炸卡”。③ **短码有损与参数空间**：03 `wb1` 短串只编码 9 项、截断 `content_hash`，结构体却有 13 个字段（草案 03:1067-1076），与 `T-WG-33`“往返逐字段一致”（草案 03:1179）矛盾；`wb2f` 200–600 字符、解析耗时全未实测（探索 §3 为 `[推算]`）。④ **GEN_VERSION/迁移成本**：03 已定“任何改变输出的改动必须 +1 并重录金值”（草案 03:326-353）；worldgen 实测 1024² 527/234 ms 超 `BUD-GEN` 300/100 ms 1.76×/2.34×（worldgen 实测 §2），生成器本身还要优化并重录金值，种子卡在 1.0 前固化 `gen_version+content_hash` 只会反复作废。⑤ **作弊/分享滥用**：无服务器时“每日种子/挑战榜单/回执”不能防作弊；回执只能证明“同构建同命令可复现”，改命令日志/多开/挑图无法根除；种子库还要处理恶意/超大文件、版权与审核。⑥ **LLM 幻觉**：草案 24 只允许 5 类合法岗位、`effects_enabled=false` 默认、`--no-llm` 默认、双 System 防注入（草案 24:7、37、63、77）；一旦让 LLM 决定内容 ID/规则组合，就撞上闭集候选与 I-03 内容治理。⑦ **范围蔓延**：15 个概念横跨 03/18/21/22/23/24/26 七章与 UI/文件/运营，探索自估 P1 7–11 人周、C 12 人周+，而 I-01/I-02/I-03/I-05/I-06 先例都是“最小采纳、重头延后”。⑧ **与 17 步耦合**：`reject_attempt` 是生成内部重试结果（0..=3，草案 03:385-387），写进分享卡会诱导“固定重试序号”的伪需求；搜索种子要跑 K 次完整生成（按 worldgen 实测 1024² 1T 0.53 s、8T 0.23 s，K=4 最坏 2.1/0.94 s `[推算]`），与开局等待预算冲突。
4. **核心冲突已识别**：① “种子=可分享的完整世界配方” vs “现行 `SeedShare` 只是地形参数投影、`content_hash` 尚未冻结”；② “一句话许愿世界”的产品吸引力 vs “LLM 只翻译、不裁决、默认关”的 24 章铁律；③ “每日/挑战/种子库/护照的社区传播价值” vs “无服务器、无审核、离线优先与确定性优先”；④ “P1 一次性把 rules/lore/start 全装进文档” vs “21/22/23/18 各有 owner，装进文档就多一套口径”；⑤ “探索推荐 P0=A 2–3 人周 → P1=B 7–11 人周” vs “本辩论要求 P0 先修 `wb1` 丢失字段并把 tuning 钉成命名档，P1 的规则包/Genesis 按实测门控”。
5. **给主进程的建议裁决（一句话）**：**I-07 采纳 B 分阶段（P0 SeedShare v2 完整生成参数卡与 `wb_headless seed`；P1 WorldSeedDoc 编排文档＋闭集校验＋规则包＋Genesis 模板＋本地种子库；P2 D-lite 一句话翻译/每日种子/回执/搜索，默认关、逐项 go/no-go）；延后 C 在线种子库/榜单/云护照与 Remix/地图源打包/画廊 UI；驳回脚本化种子 DSL、LLM 裁决世界、第二套 Mod/存档、短码唯一权威、`world_hash` 入卡；P0 不需 R0 v0.4，P1 需 R0 v0.4 小幅增量（无新段号/无新 SystemId/无新 crate）**。详见 §6。

---

## 1. 议题重述与范围

### 1.1 原始设想与探索报告的 15 个概念

I-07 的设想是：把《新世界盒》的「世界种子」从一个 `u64` 数字，升级为可分享、可校验、可版本迁移、可组合的**世界配方文档**（`WorldSeedDoc` / `.wbseed`，含 seed + 生成参数 + 内容/Mod 钉选 + 世界规则包 + 神话/文明/历史模板 + 开局预设 + 可选地图源），并评估“一句话生成世界设定”（LLM 只做翻译、不裁决）与社区种子库/每日种子/挑战种子的可行性。探索报告给出四条路线（`探索 §0.2`）：**A** 极简 `SeedShare v2`；**B** 标准 `WorldSeedDoc + 约束校验 + 模板 + 本地库`；**C** 平台（在线种子库/每日种子/榜单/世界护照云同步）；**D** 一句话生成（LLM 可选翻译器）。15 个概念（WS-01…WS-15）按功能族与归期如下（成本为探索 `[估算]`，归期为本次辩论建议）：

| 功能族 | 概念 | 一句话 | 探索成本 `[估算]` | 本辩论归期 |
|---|---|---|---|---:|
| 文档与格式 | WS-01 世界名片 `WorldSeedDoc` + 短码 `wb2` | 一份声明式世界配方 RON + `wb2f`/`wb2s` 信封 | 2–3 人周 | **P0 最小版（仅地形卡 `SeedShare v2`）/ P1 完整版** |
| 文档与格式 | WS-11 版本迁移与兼容 | `schema`/`gen_version`/`data_hash`/`content_hash` 四轴检查与迁移 | 1–2 人周 | **P0 机制（`gen_version` 只提示）/ P1 迁移器与 golden** |
| 文档与格式 | WS-12 地图源打包（高度图/块蓝图） | `GenSource` 文件作为世界卡来源 | 2–3 人周 | **P2/延后**（等 11 章 `BlockMapSpec` owner 定稿） |
| 校验与生成 | WS-03 因果一致约束求解 | 闭集校验 + 确定性补全 + 可选种子搜索 | 2–4 人周 | **P1 闭集校验/补全；搜索列 P2 且默认 K=0** |
| 校验与生成 | WS-13 世界基因组 Remix | 多张世界卡按字段交叉 | 1–2 人周 | **P2/延后**（与 I-06 时间分支区分） |
| 内容与规则 | WS-05 规则包 / 挑战种子 | 把 `WorldRules` 开关收拢为命名 RON 包 | 2–3 人周 | **P1（6–8 个，2000 tick 冒烟门控）** |
| 内容与规则 | WS-06 历史模板 / 神话种子 | `prewarm_years`/神话/种族信仰权重/起始时代 | 2–3 人周 | **P1（默认 0 年，可选 100 年实测门控）** |
| 内容与规则 | WS-07 内容包钉选与缺料清单 | `pins: [ModPin]` + 缺料报告 | 1–2 人周 | **P1** |
| 内容与规则 | WS-14 世界包预设 | 官方/社区预设卡列表 | 2–3 人周 | **P0 4 张卡 / P1 8–12 张 + 索引** |
| 体验与入口 | WS-04 一句话生成世界设定 | 文本→闭集槽位→文档，LLM 可选 + 模板回退 | 3–5 人周（D-lite） | **P2、默认关、模板先行** |
| 体验与入口 | WS-10 种子编辑器 / 调音台 | 表单映射 `.wbseed` + 即时诊断 | 2–4 人周 | **P2/延后**（不新做编辑器框架） |
| 社区与传播 | WS-08 每日/每周固定种子 | 日期→文档纯函数派生 | 1–2 人周（本地） | **P2（本地派生，无榜单）** |
| 社区与传播 | WS-09 种子库 / 图鉴 | 本地目录 + 索引 + 预览卡 | 2–3 人周 | **P1 本地目录与索引 / P2 画廊缩略图** |
| 社区与传播 | WS-02 世界护照 | 只读派生身份卡（段 1/2/3/4/5/18D） | 1–2 人周 | **P1 只读派生（段 1 meta，可选）** |
| 社区与传播 | WS-15 可验证世界回执 | 种子 + 命令日志 + 终态哈希，重放验证 | 1–2 人周 | **P2（复用 I-06/12 回放校验，非防作弊）** |

### 1.2 拆成可分别裁决的子问题

| 子问题 | 内容 | 对应概念/路线 | 裁判建议 |
|---|---|---|---|
| Q1 文档形态与归属 | 单一 `WorldSeedDoc` vs 三件套；L4 编排 vs `wb_api` 纯类型；短码双轨 | WS-01/12/13，A/B | **P0 `SeedShare v2` 归 `wb_world::gen`；P1 `WorldSeedDoc` 归 L4 编排；跨 crate 强类型再登记 `wb_api`** |
| Q2 校验与补全 | 闭集诊断、确定性补全、是否做种子搜索 | WS-03 | **P1 只做闭集校验+补全；`search_seed` 列 P2、默认 K=0、仅显式按钮** |
| Q3 内容/规则/Genesis 组合 | `RulePack`、`GenesisSpec`、`content.pins`、预设卡 | WS-05/06/07/14 | **P0 预设卡；P1 规则包/钉选/Genesis(0/100 年)；运行中不可切换** |
| Q4 入口体验 | 一句话生成、表单调音台 | WS-04/10，D | **P2 D-lite 默认关、模板兜底；表单 P2；不做独立编辑器应用** |
| Q5 传播与社区 | 护照、每日种子、种子库、回执、在线平台 | WS-02/08/09/15，C | **P1 本地库+只读护照；P2 每日派生+回执；C 在线平台延后** |
| Q6 版本迁移 | `gen_version`/`schema`/`data_hash`/`content_hash` 四轴 | WS-11 | **P0 机制（只提示不静默重算）；P1 迁移器 golden；`content_hash` 暂为可选展示** |
| Q7 与既有 owner 边界 | 23 overlay、21 `WorldRules`、22 Genesis、18 预设 | 全部 | **种子文档只做“引用信封”，不新造规则/内容/历史系统** |
| Q8 时机与契约 | P0/P1/P2 排期、R0 v0.4、原型门控 | 路线 B | **P0 不需 v0.4；P1 需 v0.4 小幅增量；原型 E1 先行** |

### 1.3 议题边界（不在本辩论范围的事项）

- 不讨论改变 17 步生成管线、`StageSeeds[0..15]`、`GEN_VERSION` 语义（任何改变输出的改动仍须升版本并重录金值，〔R0:C-02/SYS-0001〕、草案 03:326-353）；不讨论引入 WFC 或通用约束求解器（Wikipedia『Model synthesis / Wave function collapse』仅作“约束求解”旁证，探索 §7 已明确 I-07 不引入 WFC）。
- 不讨论新 crate、新 `SystemId`、新存档段（段 23+）——探索报告已明确“不做平行系统”，本辩论双方无异议；不讨论把种子文档做成 `wb_sim` 的依赖。
- 不讨论在线服务端、账号体系、排行榜反作弊、Workshop 同源分发（C 路线延后）；不讨论服务器权威的每日挑战。
- 不讨论美术资产、UI 视觉规格、LLM 提示词工程细节（分别归 25/11/24 章与 I-05）；不讨论联机锁步中的种子同步（锁步用 `data_hash`/`rule_hash` 门控，〔R0:C-03/NET-01〕）。
- 不讨论 4096² 大档与多尺度（M-10/M-11，R0-OPEN-15/16）；本辩论只按现行 512²/1024²/2048² 档位测算。
- 不讨论游戏主循环/内容量产排期本身，只讨论 I-07 的相对时机与前置条件。

### 1.4 已冻结前提与硬约束（正反双方均须遵守）

1. **确定性分级**（D-02；〔R0:C-04/GATE-03〕）：首版硬门禁 L1＝同构建×同平台×同种子×同参数×同命令×同线程数逐字节一致；跨平台 `content_hash` 一致为 L2 目标。种子文档必须确定性地映射到 `GenParams`，同文档在任何机器上解析为同一参数与同一 `data_hash`/`content_hash`（L1）。
2. **17 步与子种子槽冻结**（〔R0:C-02/HASH-01〕）：`StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot, Tick(0), GEN_STAGE_SALT)`；槽 0–15 固定命名，16–31 预留；新增步骤只能取未用槽；`GEN_VERSION` 入档（草案 03:326-353）。
3. **三种哈希不可混用**：`content_hash`（03 生成输出指纹，草案 03:790-819）≠ `data_hash`（内容/参数最终态，〔R0:C-03/SAVE-04〕）≠ `world_hash`（全图事实哈希，M-08-2）。`world_hash` 只吃事实，叙事/派生/诊断不进（〔R0:C-02/SYS-0086〕）。
4. **存档落点**：`gen_meta`（`WorldHeader` 生成参数）入 18D、入 `data_hash`（〔R0:C-03/SAVE-18〕，v0.3.1 T-12）；`world_seed` 在段 5（〔R0:C-03/SAVE-05〕）；段 1 可选 meta JSON 不进 `world_hash`、进 `file_hash`（〔R0:C-03/SAVE-01〕）；段 17 `mods`（`ModPin`）、段 19 `patches`、段 22 `external_inputs`（〔R0:C-03/SAVE-17/19/22〕）。段 0–22 冻结，不新增段。
5. **crate 冻结**：13 active crate＋1 保留名 `wb_script`（不创建）；`wb_world` 不依赖 `wb_mod`/`wb_save`/`wb_sim`；`wb_data` 不依赖 `wb_world`；`wb_sim` 不依赖 `wb_mod`/`wb_narrative`（〔R0:C-03/CRATE-03/05/07/09/10〕）；`wb_headless` 承担无头子命令（〔R0:C-03/CRATE-14〕）。
6. **内容治理**：稳定内容 ID、`ContentDiagnostic`（文件/行号/条目 ID/字段路径/修复建议）、`schema_version`、`content_hash` 分层（source/data/rule）、加载阶段 0–5、不实现脚本层（I-03 verdict；〔R0:C-03/CRATE-03〕）。
7. **数据 Mod 不含代码**：纯 RON + 闭集补丁；`ModPin { id, version, content_hash, enabled, trust, mode }`；`data_hash = blake3("WBDH1" || sorted files || overlay_meta)`；`content_hash = data_hash`（握手用）；缺 Mod 不得静默替换（草案 23:449/634-638/660/949）。
8. **LLM 三层分离**：`Fact` 进 `world_hash`；`Narrative` 进段 21 不进 `world_hash` 但进 `file_hash`；`ExternalInput` 进段 22；合法岗位仅五类（含岗位 4 `LoreRewrite` 开局一次性），禁止岗位不得触碰规则/随机/存档；默认双闸（feature + `narrative.enabled=false`）＋`--no-llm`；`effects_enabled=false` 默认（M-08-5）；双 System 隔离防注入（草案 24:7/18-45/50-77；〔R0:C-02/SYS-0084〕）。
9. **哈希节奏**（M-08-2）：`StateHash` 每 50 tick 轻量；全图 `world_hash` 只在 400 tick/检查点/失步诊断等低频点计算；禁止每 50 tick 全图。
10. **预算**：`BUD-GEN` 512² ≤60 ms（8T ≤25）、1024² ≤300 ms（8T ≤100）、2048² ≤1200 ms（8T ≤450）（〔R0:C-04/BUD-GEN〕）；单步常规/峰值 1024² 2.32/4.00 ms、2048² 8.00 ms；UI ≤1 ms（`BUD-VIEW`）；`GATE-11` 存档体积 512² ≤2 MiB、1024² ≤8 MiB、2048² ≤32 MiB、压力档 ≤64 MiB。
11. **18 章预设与种子纪律**：默认 1024²、seed 3271、「初火界」、`pack_id: core_default`、`start_era=stone_age`、`presim_ticks=800`、`spin_up_cycles=150`；教学 512² seed 7；`ONB-T20` 两次生成 `content_hash` 一致；种子分享 UI 已列为开放问题（`CONTENT_ONBOARDING_TUTORIAL.md:142-151/785/819`；T-25 `spin_up_ticks=6000`）。
12. **合理最优**：优先整体架构、核心闭环、性能基线；不为小部件牺牲整体（`SHARED_CONTEXT.md` §0；`ideas/README.md:13`）；I-01/I-02/I-03/I-05/I-06 已确立“只采纳最小可验证部分、重头延后、不建空 crate/空 trait”的先例。
13. **R0 变更流程**：任何新类型/字段/数值/段号必须走 `INBOX.md` 的 `[CONTRACT-CHANGE]`（R0 §5.3），由主进程裁决；已发布行号不改语义，只追加或 deprecated。
14. **无服务器、离线优先**：v1 不假设联网；任何分享/种子库/回执必须离线可用；`--no-llm` 下零网络。

### 1.5 数字口径与事实核对（对探索报告与本辩论的勘误）

**（1）`wb1` 短串有损，与 `T-WG-33` 矛盾。** 草案 03 的 `SeedShare` 结构体有 13 个字段：`schema, gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, reject_attempt, gen_t, data_hash, content_hash`（草案 03:1066-1073）；但短串格式只写 `wb1-<size>-<seed:016x>-<style>-<land_permille>-<wind_dir>-<reject>-<gen_version>-<gen_t>-<content_hash[0..8] hex>`（草案 03:1075），**漏掉 `sea_level_dm`、`wind_belt_mode`、`data_hash`，且 `content_hash` 只留前缀**。而 `T-WG-33` 要求“`to_text()`→`parse()` 往返逐字段一致”（草案 03:1179）。二者不可同时成立：要么把这三个字段定为“生成期恒 0/派生、不参与往返”，要么升级格式。裁判采纳后者：P0 的 `SeedShare v2` 必须编码**全部影响输出的字段**；`wb1` 解析时按缺省补全并输出 `LegacySeedShare` 诊断（不静默当作等价）。

**（2）探索的 `terrain` 字段漏了实现里的三个生成输入。** 实现仓库 `GenParams`（`game/crates/wb_world/src/gen/mod.rs:207-245`）除草案字段外还有 `enable_sites: bool`、`enable_prewarm: bool`（默认均 `true`，`enable_prewarm` 影响 `veg` 与 `content_hash`）与 `tuning: GenTuning`（`params.rs:272+`，含温度/风/湿度/噪声频率/阈值等约 50+ 项）；探索 §1 的 `terrain` 字段表与 §2.2 的分层均未列出它们。结论：**一份不记录这些输入的种子文档，无法保证同 `content_hash`**。裁判建议：分享卡只允许 `tuning_profile`（命名档 id + 该档哈希）与 `enable_prewarm`/`enable_sites` 两个布尔；不允许把任意 `GenTuning` 浮点内联进卡（否则 canonical 文本、跨平台浮点文本化、体积与校验都失控）。默认档 = `GenTuning::DEFAULT`（`profile="default"`），未来命名档（如 `low_mem`/`high_detail`）走 `wb_data` 内容文件与 `data_hash`。

**（3）`GEN_VERSION` 已为 2，`content_hash` 仍是草案哈希。** 实现仓库 `GEN_VERSION = 2`（`gen/rng.rs:36`），注释说明因切换到 `wb_core::rng::derive_seed` 的 `mix64` 口径与步骤 7 湖溢流点修正，输出整体变化并已重录金值；`gen/hash.rs:4-9` 明确 `content_hash` 当前由零依赖的 `Hasher256`（256 位草案哈希，非密码学强度）产出，待 `wb_core::hash` 引入 blake3 后替换并重录金值；`wb_core/src/hash.rs:9-10、113-118` 确认 I0–I1 保持零第三方依赖，只有 `Digest32` 占位 trait。**推论**：在 1.0 前 `GEN_VERSION` 与哈希实现至少还会各变一次；把 `content_hash` 作为分享卡的硬校验/硬拒绝条件，会在这两次合法变更时把所有旧卡判死。裁判建议：P0/P1 的卡片把 `content_hash` 记为**可选展示字段**（附 `hash_impl`/`gen_version` 标签），校验只做“同版本同哈希实现下比对，不一致给出差异与原因（版本/内容/参数）”，不静默拒绝；硬校验只在 1.0 冻结后由 P2 的 `SeedAttestation`/挑战场景启用。

**（4）探索对世界 Lore 的计数有出入（不影响裁决）。** 探索 §0.1 写“8 条起源神话”“12 套 `NameBase`”；`CONTENT_WORLD_LORE.md` 标题写“八条「起源传说」变体”（:273），但同一文件的 `LorePack` 汇总写 `origin_myths(6)`（:980）与 `OriginMyth × 6`（:1094）；命名基汇总写 `name_bases(8)`（:980），§6.3 标题又写“十一套语言风格（`NameBase`；≥6 达标）”（:850）。结论：**I-07 不得把任何条目数写死为常量**；`validate_seed` 的候选集与 LLM 的闭集候选必须从 `wb_data` 运行期数据（`lore.ron` 等）构造；文档里只写“12 种族/12 信仰/14 神祇/7 时代”这类已由 LORE §1 与 R0 多轮确认的口径，其余以数据为准。

**（5）生成耗时口径。** worldgen 实测（`[原型实测·开发机]`＋`[原型未迁移]`）：1024² 总耗时 1T 526.6 ms / 8T 234.3 ms（`BUD-GEN` 300/100，超 1.76×/2.34×）；512² 128.8/60.4 ms（预算 60/25）；2048² 2160.4/941.3 ms（预算 1200/450）；步骤 15 `content_hash` 1024² 1T 11.45 ms；`content_hash` 金值示例 512² Continent 135 `cc465ccd…`、1024² Watershed 3271 `e472e83b…`（worldgen 实测 §2/§4）。注意：这些是原型金值，实现仓库已 `GEN_VERSION=2` 并重录，**不可直接当现行金值引用**。探索 §3 的“种子搜索 K=4 最坏 2.1 s@1T / 0.94 s@8T@1024²”由上述外推，属 `[推算]`；若在 512² 上 K=4 则约 0.5 s/0.24 s。所有“搜索”体验必须按实测门控（§5）。

**（6）术语冲突（Q-07-01，须写 INBOX）。** 草案 03 的 `WorldHeader.content_hash` 是**生成输出指纹**（草案 03:81），而 R0 `SAVE-04`、23 章与 `wb_data` 的 `content_hash` 是**内容最终态哈希**（`= data_hash`，〔R0:C-03/SAVE-04〕、草案 23:634-638）；草案 03 的 `WorldHeader.data_hash` 是“内容/参数哈希（含 `worldgen.ron`/`biomes.ron` 关键阈值、`freq.ron`、`gen_version`）”（草案 03:80），与 R0 `data_hash`（最终 overlay 内容哈希）也不是同一对象。裁判建议：R2 统一命名——03 生成输出指纹改名 `gen_content_hash`（只改名/加注，不改值与金值），种子文档字段用 `terrain.gen_content_hash`、`content.data_hash`、`doc_hash`（canonical 文档哈希）三个不同名字，禁止在卡上出现两个裸 `content_hash`。

**（7）实现与契约的缺口。** `wb_headless` 当前 CLI 只有 `scenario/bench/list/version/help`（`cli.rs:605、668`）；26 章引用的 `wb_headless gen`、`replay` 仍 `[未运行]`（草案 26:272、396）。因此 P0 的 `wb_headless seed show/check` 是在现有二进制上加只读子命令，不依赖 `gen`/`replay` 先落地。R0 v0.3.1 的 18D `gen_meta` 在当前 `wb_save` 实现中尚未落盘（本次 grep 未见 `gen_meta`/`GenMeta`）——P0/P1 不得假设它已存在；`WorldHeader` 与种子文档的映射以 03 章为准，`gen_meta` 是契约目标。

**（8）`StageSeeds[16]` 仍未登记。** 草案 22 §7.1 用槽 16 派生 Genesis 历史（`StageSeeds[16]`，草案 22:917），R0 仍“槽 0–15 固定、16–31 预留、`GEN_HISTORY` 未登记 → `O-22-01` 仍开”（R0 `R0-OPEN-07`、22 §7.1 注）。P1 默认 `prewarm_years=0` 不触碰该槽；若启用 Genesis 或正式登记，走 R0 v0.4 把槽 16 命名为 `GEN_HISTORY`。

---

## 2. 立场交锋（6 轮）

> 说明：每轮先列正方最强论点（P），再列反方最强论点（N），最后给裁判记录（J）。正反双方均引用可核证据，不把 `[推算]` 当实测。

### 第 1 轮：产品价值与需求——“种子即内容”是共创入口，还是 Mod 生态与预设卡已覆盖？

**正方（P1）**：“世界种子即内容”不是新造需求，而是把已有的三块地基接成一个入口。第一，18 章新手世界就是一张种子卡：1024²、seed 3271、「初火界」、`pack_id: core_default`、`start_era=stone_age`、`presim_ticks=800`、`spin_up_cycles=150`、2–4 处火种（`CONTENT_ONBOARDING_TUTORIAL.md:142-151`），`ONB-T20` 已要求两次生成 `content_hash` 一致；`CONTENT_ONBOARDING_TUTORIAL.md:819` 已把“更多开局预设、种子分享 UI”列为开放问题——I-07 就是它的实现口径。第二，传播先例成熟：Factorio 的 Map exchange string 把整份生成设置压成可粘贴字符串（`factorio-map-generator.html:393-394`）；Minecraft/DF/RimWorld/Terraria 的种子或 scenario 都是玩家社区的第一入口（Wikipedia『Procedural generation』、DF Wiki、RimWorld Wiki、Terraria Wiki）。第三，产品差异化：本作已有 `WorldRules`、Genesis、神话模板与 `ModPin`，把它们装进一张卡，玩家能分享的不再是“一个数字”，而是“一张世界配方”——主播同图、社区挑战、教学发放、好友同世界都是零边际成本。第四，成本结构对：P0 只是 `SeedShare` 升级（探索估 2–3 人周），完全在非热路径、可整块回退；即便需求不足，损失也只是一个卡片格式。

**反方（N1）**：需求是假设，且“种子卡”的新增价值可能被高估。第一，**分享种子本来就有**：03 章已有 `SeedShare` 短串（草案 03:1063-1080），Minecraft 式“输入 seed 重开”在设置界面改 `seed` 字段即可；真正缺的是“种子 UI”而不是“种子格式”。第二，**内容组合的传播已有 `ModPin`/overlay**：23 章已能声明 Mod 列表、版本与 `content_hash` 并在握手时比对（草案 23:949/959）；再做一个 `WorldSeedDoc.content/rules/lore` 要么与它重复，要么让玩家面对“装 Mod”和“装种子卡”两套概念。第三，**社交层没有验证**：探索把世界护照、每日种子、挑战榜、种子库画廊、回执一起端上桌（15 个概念里 5 个是社交/传播），但本作是离线单机优先、无服务器、无账号（01 章仅把“种子分享与挑战”列为 MAY，草案 01:160）；没有运营团队时，“每日种子”只会冷启动成“每天一个没人玩的固定数字”。第四，**时机不对**：当前实现阶段 I0–I6 正在收口（`impl_tasks.csv`：i6-worldgen、i6-life、i6-poli、i6-econ、i6-content 等多线并行，`i6-wx` 仍在进行），生成器还超 `BUD-GEN` 预算 1.76×/2.34×（worldgen 实测 §2），此时把资源投到分享卡 UI/短码/种子库是“在未验收的地基上装修”。第五，I-01/I-02/I-03/I-05/I-06 的先例一致：只采纳最小可验证部分，重头延后。

**裁判（J1）**：正方在“预设卡是 18 章既有承诺、P0 成本低且可逆”上成立；反方在“分享种子已有、Mod 组合已有、社交层需求未验证、生成器尚未稳定”上成立。结论：**把 I-07 的价值锚点从“社交平台”收窄为“预设卡 + 可复现配方”**。P0 只做“完整生成参数卡 + 内置 4 张预设 + 无头校验”，不做短码压缩、不做 UI、不做种子库、不做每日种子；社交层（WS-02/08/09/15、C 路线）全部后置到 P1 本地库/P2 可选，且以“本地优先、无服务器”为前提。产品叙事上，不把 I-07 写成“1.0 卖点”，而写成“18 章预设与分享接口的实现口径 + 23 章内容生态的种子入口”。

### 第 2 轮：文档形态与确定性——“一份 WorldSeedDoc 全带” vs “参数空间爆炸与不可复现”

**正方（P2）**：一份 `WorldSeedDoc` 是唯一能保证“分享的是同一个世界”的形态。03 章自己就写死了“生成参数全部入档，禁止只存 seed”（草案 03:86），因为前作 26-worldengine 只存 seed/step 不存 temps/humids/gamma/offset 导致旧档错位（草案 03:86 依据）。`WorldHeader` 已有 12 个字段（`gen_version/seed/size/style/sea_level_dm/land_permille/wind_dir/wind_belt_mode/reject_attempt/gen_t/data_hash/content_hash`，草案 03:66-80），实现 `GenParams` 再加 `enable_sites/enable_prewarm/tuning`（`gen/mod.rs:207-230`）——这些都必须进卡，否则“同卡不同图”。canonical 序列化（固定字段顺序、整数十进制、`BTreeMap` 排序、无注释/空白、NFC）→ blake3 → `doc_hash`，短码只是信封（探索 WS-01）。校验器是宪法：任何矛盾参数、未知字段、越界、互斥规则、缺失内容 ID 都给“字段路径 + 违反约束 + 建议修复”，不静默改值（探索 WS-03）；`complete_defaults` 确定性补全；`wb1` 旧串可升级。这样，同一份文档在任何机器上映射到同一 `GenParams`，`content_hash` 只作为“同版本校验与展示”。

**反方（N2）**：上述目标都对，但**“一份文档全带”在 1.0 前做不到，硬做会制造不可复现与契约债**。逐项算账：
- **字段漏项与 tuning 爆炸**：探索 §2.2 的 `terrain` 字段漏了 `enable_sites`/`enable_prewarm`/`tuning`（§1.5 第 2 条）；`GenTuning` 约 50+ 项含多个 `f64`（`params.rs:272+`），若内联进 RON，canonical 文本会因浮点格式化（`0.35` vs `0.35000000000000003`）与版本差异漂移，跨平台 L2 更不可保证；若只存 `tuning` 哈希，则“卡上写着调参但无法从卡重建”只是伪复现。**正确做法是把 tuning 变成命名档（id + hash）**，而不是文档的一部分自由字段——这等于承认“文档不是万能的，内容侧要收口”。
- **`content_hash` 未冻结**：实现 `GEN_VERSION=2`（`gen/rng.rs:36`），`content_hash` 由草案 `Hasher256` 产出（`gen/hash.rs:4-9`），`wb_core` 的 blake3 还是占位（`wb_core/src/hash.rs:9-10、113-118`）。1.0 前至少还会因 blake3 切换与生成器优化再 bump 两次；把 `content_hash` 当硬校验，旧卡在每次升级时都会“失效”。03 章自己的纪律是“`gen_version`/`data_hash` 不符只提示不静默重算”（草案 03:1088），不是“拒绝”。
- **短码不可靠**：`wb1` 短串漏字段且截断哈希（§1.5 第 1 条）；`wb2f` 200–600 字符、`wb2s` 需注册表，全部 `[推算]` 未实测（探索 §3）；canonical RON 的“字段顺序/整数表示”若没有单一实现，两个工具（Rust 与脚本）生成不同 `doc_hash` 就会互认失败。短码应只做“人类可读入口”，权威永远是文档文件 + `doc_hash`。
- **与 17 步/重试的耦合**：`reject_attempt` 是生成内部“后验验收失败后的确定性重试序号 0..=3”（草案 03:385-387），玩家分享的卡写 `reject_attempt=2` 没有意义——重试由生成器内部决定，写进卡会诱导“固定重试序号”的伪需求，并让 `content_hash` 随重试序号变；探索也承认 `reject_attempt` 只在“引用已生成结果/短码校验”时用于复现（探索 §2.4）。裁判应明确：分享卡**不写** `reject_attempt`/`gen_t`（后者由陆地占比派生），只在 `GenStats`/回执里作为结果展示。
- **与 23 章 `ModPin` 的边界**：`content.pins` 直接复用 `ModPin`，但种子卡不是 Mod 清单的替代；缺 Mod 时按 23 章“不得静默替换为默认值、缺失清单进段 1 meta 与 `LoadError`”（草案 23:660），不是种子文档自己发明一套缺料语义。

**裁判（J2）**：正方证明了“完整记录生成输入是 03 章既有纪律、`WorldSeedDoc` 是正确方向”；反方证明了“探索版字段表不完整、tuning 必须命名档化、`content_hash` 不能当硬校验、`reject_attempt`/`gen_t` 不该进分享卡、短码只能当信封”。结论：**P0 的 `SeedShare v2` 只覆盖“地形生成卡”**——字段 = `schema, gen_version, seed, size, style, sea_level_dm(0), land_permille, wind_dir, wind_belt_mode(0), tuning_profile, enable_prewarm, enable_sites, gen_content_hash(可选，含 hash_impl 标签)`；**不含** `reject_attempt`/`gen_t`/`data_hash` 硬校验；`wb1` 解析为 `Legacy` 并提示升级；`content_hash` 不一致只给差异（版本/内容/参数/哈希实现），不静默重算。P1 的 `WorldSeedDoc` 再扩展 `content/rules/lore/start/source`，且 `terrain` 直接复用 P0 的类型，不重复定义。

### 第 3 轮：内容/规则/Genesis——“规则包+钉选+神话模板=世界配方” vs “与 23/21/22/18 重叠”

**正方（P3）**：一个世界不只是地形。草案 21 的 `WorldRules` 已有 `power_cost_mode ∈ {free, charges, faith}`、`pressure_field`、`volcano_winter`、`natural_dooms` 等开关，并明确属 `data_hash`（草案 21:722、1110）；草案 22 的 Genesis 有 `prewarm_years ∈ 1..=500`（默认 0）、`StageSeeds[16]`、`MAX_ATTEMPTS=8`、GV-01…GV-10（草案 22:886-931）；`CONTENT_WORLD_LORE` 已有 12 种族/12 信仰/14 神祇/7 时代/起源神话与命名基；RimWorld scenario 的“永久地图条件/禁用事件/起始科技/Workshop 按钮”与 Terraria 秘密种子的“改机制而非只改地形”证明“规则包 + 种子”是成熟形态（RimWorld Wiki、Terraria Wiki）。把这些收拢为 `RulePack`（命名 RON，key 必须在已注册 `WorldRuleId` 闭集内）与 `GenesisSpec`（只给权重与起点，事件仍由 Genesis 引擎模拟），让“同种子不同规则包”产生大量可重玩内容（探索 WS-05/06），而且全是数据：可校验、可哈希、可分享、可被 Mod 追加。

**反方（N3）**：方向对，但**边界必须钉死，否则就是第二套系统**。第一，**规则包的权威在 21 章**：`WorldRules` 的值已经在 `data_hash` 里；若 `RulePack` 只是“把若干 `WorldRuleId→Value` 的默认组合写成内容文件”，那它是内容不是新机制；若允许 `overrides: BTreeMap<WorldRuleId, Value>` 在种子里随意覆盖，就等于给种子开了“绕过 21 章规则表与 Mod overlay 的后门”——`data_hash` 的计算必须仍走 23 章 `Hash/Publish` 五阶段（草案 23:588），否则联机/回放握手对不上。第二，**`RulePack` 进 `data_hash` 还是 `world_hash`**：探索 §6 辩题 5 已自问。按 R0，开关属 `data_hash`（草案 21:722、22:921）；但若规则影响初始状态（如 `natural_dooms` 生成的末日状态），其效果进 `world_hash`，开关本身仍只进 `data_hash`。运行中切换必须禁止（v1 只在新开局选），否则回放/锁步/存档迁移全乱。第三，**Genesis 的代价未实测**：草案 22 默认 `prewarm_years=0`（关闭），探索 §3 自己把 200 年预演标为“秒级–十秒级 `[待实测]`”；worldgen 实测显示 1024² 生成已超预算 1.76×/2.34×，Genesis 的“简化宏观预演”若按 `years×400 tick` 抽签，500 年可能远超 UI 等待预算。第四，**内容质量**：6–10 个规则包要“每个 2,000 tick 冒烟、平衡可通关”，这不是写 RON，是内容审校；探索把 WS-05 估 2–3 人周已偏乐观。第五，**神话模板不能反向赋规则**：`CONTENT_WORLD_LORE:288` 明确“不得由传说反推规则（如「天骨说」不赋予种族任何数值加成）”；`GenesisSpec` 只能给权重/起点/时代，不能写死事件或王朝。第六，**`content.pins` 的版本泥潭**：Mod 更新/下架后精确 `content_hash` 钉选会让卡“过期”；若软引用则“同卡不同图”；探索辩题 10 已指出这是两难，没有服务器/注册表时只能“钉精确 + 显式按当前内容重算（新 `WorldId`）”。

**裁判（J3）**：正方在“规则包/Genesis 模板/钉选是真实玩法价值、先例成熟”上成立；反方在“权威归 21/22/23/18 owner、覆盖必须走内容 overlay、Genesis 耗时未测、运行中不可切换、传说不赋规则、钉选两难”上成立。结论：**P1 的 `WorldSeedDoc` 只做“引用信封”**：`rules.rule_pack: Option<RulePackId>`（引用 `wb_data` 中已校验的 `rules/packs/*.ron`，合并与哈希走 23 章 `Hash/Publish`；不允许种子内任意 `overrides`，P1 不做 overrides）；`lore: Option<GenesisSpecId>`（引用 `wb_data` 的模板，字段仅 `prewarm_years∈{0,100}`（P1 两档，200–500 须 22 章实测后开）、`origin_myth: Option<MythId>`、`race_weights`/`faith_weights` 归一化 Q12、`era_start`；事件仍模拟）；`content.pins: Vec<ModPin>`（精确 `content_hash`，缺料给清单，显式“按当前内容重算→新 `WorldId`”）；规则包首版 6–8 个、每个 2,000 tick 冒烟 + 固定种子金值，运行中不可切换。`RulePack` 作为普通内容文件进 `data_hash`（经 23 章五阶段），不新增 `world_hash` 成员；`GenesisSpec` 的开关/权重入 `data_hash`，初始 Genesis 事实入 `world_hash`（草案 22:921）。`content.pins` 的第三方资产只存 id/version/hash，不内联（合规，探索 Q-07-10）。

### 第 4 轮：LLM 一句话生成——“降低门槛的翻译器” vs “幻觉、注入、漂移与内容治理”

**正方（P4）**：一句话生成是“许愿一个世界”的最低门槛入口，且在本作框架内可以做得**很克制**。草案 24 已把“开局设定重写 `LoreRewrite`”列为合法岗位 4：开局一次性、≤10 项/job、输入 1,600 tokens/输出 800 tokens、写本局副本、逐块强校验 + 逐块 fallback（草案 24:59、`24-LLM叙述层可选架构.fusion-notes.md:337/382`）；`outlines` 的约束解码证明“模型输出受 schema 约束”是成熟做法（`outlines-readme.md`）。D-lite 的形态是：玩家输入 ≤200 字 → `SeedIntent` 闭集槽位（地形风格/气候/种族/神祇/神话/历史长度/规则包/难度/特殊限制）→ 模板提取器（关键词/同义词，离线可用）或可选 LLM 受约束输出 → `validate_seed` + `complete_defaults` → 预览卡（实际解析出的字段与“系统将保证的约束”）→ 玩家确认 → 生成。LLM 只产出 `WorldSeedDoc` 草稿，不调用生成器、不写世界、不改规则；没有 LLM 时模板路径仍能生成合法文档；默认关、`--no-llm` 可用、录制回放；失败重试 ≤2 后永久回退模板（探索 WS-04）。这样，最坏情况也只是“模板抽槽位”，不会比表单差。

**反方（N4）**：问题不在“能不能约束”，而在“值不值得现在做、以及约束之外还剩什么”。第一，**治理**：草案 24 的禁止岗位写得很死——“战斗胜负/伤害/经济守恒/人口/资源/合法性/冷却/距离/坐标系/拓扑/实体存在性/生老病死/随机数/存档结构”都由确定性规则承担（草案 24:63）；若 LLM 输出“永冬群岛+冰龙信仰+矮人挖矿”，它实际在选 `rule_pack="eternal_winter"`、`origin_myth="frost_exile"`、`faith_weights{ice_dragon:0.5}`、`race_weights{dwarf:0.6}`——这些是**规则与内容权重**，不是纯文案。一旦模型给出未注册 ID，选择只有：拒绝重试（体验差）、忽略（静默丢意图）、自动新建内容（越过 I-03 内容治理，且无法校验平衡）——三条路都不好。第二，**模型漂移与复现**：同文本不同模型/不同版本给不同文档；探索的解法是“落盘为 `WorldSeedDoc` 后与模型解耦”，但这意味着“一句话”只是一次性生成器，不是可复现能力；若用户想重放“上次那句话”，仍要靠保存的文档。第三，**成本与离线**：草案 24 默认双闸关闭、`--no-llm` 为默认入口（草案 24:37、77），意味着多数玩家看不到；开了又要处理断网、超时、隐私、提示注入（双 System `INV-24-07`）、文化敏感词。第四，**模板已能覆盖 80%**：≤200 字的“永冬群岛、矮人、冰龙、两百年历史、火山多”完全可以用关键词表 + 同义词 + 闭集槽位覆盖；LLM 的边际收益只是“听懂更绕的人话”。第五，**与 I-05 的 LLM 说书人争预算与边界**：I-05 裁决 C（P2 默认关）已把 LLM 限定为“说书人声音”（StoryVoice），岗位 4 `LoreRewrite` 也已存在；再加一个 `SeedTranslate` 是第三个 LLM 入口，任务注册表、预算（每世界 `max_calls=400`/`max_tokens=300_000`）、录制键、回退测试都要扩。第六，**“一句话”诱导过度承诺**：玩家说“一个没有战争、人人幸福的乌托邦”，系统只能改规则开关，不能保证幸福；预览卡若不做“能力边界”说明，会制造落差。

**裁判（J4）**：正方证明了“在 24 章框架内做 D-lite 技术上可行、有模板兜底”；反方证明了“它碰的是规则/权重而非纯文案、模型漂移与治理风险真实、模板已覆盖大部分、应最后做”。结论：**D-lite 列 P2、默认关、模板先行**；若做，必须满足：① 只输出 `SeedIntent` 闭集槽位（≤12 个槽位，候选 ID 从 `wb_data` 运行期构造、每次 ≤20 项）；② 输出经 `validate_seed`，失败重试 ≤2 后永久回退模板；③ 不新增“开局世界”专用运行时岗位，优先扩展岗位 4 `LoreRewrite` 的 `task_name`（如 `lore.seed_translate.v1`）或 `SeedIntent` 翻译任务，遵守双闸、`--no-llm`、`effects_enabled=false`、双 System、录制进段 22/外部文件；④ 世界文档落盘后与模型解耦，不承诺“同文本跨模型同世界”；⑤ 预览卡必须展示“解析出的字段 + 系统保证的约束 + 无法保证的内容”；⑥ 绝不允许 LLM 自动新建内容/规则包/神话。**驳回**任何“LLM 直接决定地形参数并跳过校验”“每 tick 调用 LLM”“LLM 当导演/裁决者”的形态。

### 第 5 轮：分享生态与作弊——“本地每日种子/回执/种子库/护照” vs “无服务器防作弊与运营成本”

**正方（P5）**：社区层可以“零服务器”起步。第一，每日种子是纯函数：`DailySeed(date, variant) = derive_seed(hash("daily"||date||variant), …)`，同一天同输入必然同世界（探索 WS-08；R0 `C-02/HASH-01` `derive_seed` 纯函数）；跨版本/时区由卡上 `gen_version` 与显式日期参数化处理，本地即可跑。第二，回执是可验证声明而非防作弊：`Attestation { seed_doc_hash, build_hash, platform, start_tick, end_tick, command_log_hash, external_inputs_hash, final_world_hash }`，验证者用 `wb_headless replay --verify` 从同一 `WorldSeedDoc` 重放命令日志、逐检查点比对 `StateHash`/`world_hash`（复用 12 章回放等式、R0 `GATE-15`、I-06 的“防作弊靠可验证重放而非信任分享码”）。第三，种子库只是目录 + 索引 + 缩略图，与 25 章截图回归、I-05 故事卡共享展示语法；本地 100 张卡载入 `<100 ms`、索引 `<64 KiB`、缩略图 `2–8 MiB`（探索 §3 `[推算]`）。第四，世界护照是从段 1/2/3/4/5/18D 派生的只读卡片，不新增权威状态、不入 `world_hash`（探索 WS-02）。这些都不需要服务器，也不破坏离线优先。

**反方（N5）**：零服务器能“跑起来”，但**不能兑现社区承诺，且会引入新风险**。第一，**防作弊边界**：没有服务端权威，回执只能证明“这份命令日志在这张卡上重放得到这个终态”；作弊者可以改命令日志、用更强神力脚本、多开、挑一张好图只提交好局——回执无法证明“这是人类正常游玩”。探索自己也承认“不是安全证明，而是可复现声明”（WS-15），但社区文案很容易把它包装成“已验证”，制造虚假信任。第二，**跨构建/跨平台**：R0 `NET-01` 要求同 `build_hash` + 同平台/架构或 `DetL2` 才可锁步；回执同理只能同构建保证；玩家 A 的 Windows 构建与玩家 B 的 Linux/新版本构建之间验证会失败，“每日挑战”若跨版本就作废。第三，**恶意/超大文件**：种子库要接收外部 `.wbseed`/短码，解析前限长、字段白名单、拒绝未知字段、坏文件隔离；短码/文档可被构造为“合法但极端”的参数（如 `land_permille=900`、`size=2048`、`prewarm_years=500`）导致开局极慢或生成失败——必须有预算/上限与“拒绝原因”。第四，**版权与审核**：`content.pins` 引用 Mod、种子库索引标题/简介/缩略图都是 UGC；无审核团队时只能“只存 id+hash、不内联第三方资产、本地目录不公开”，等于社区层做不大。第五，**UI 与运营成本**：种子库网格、画廊、护照、每日入口、回执展示，都是 UI/美术/本地化/可访问性工作量；探索把 WS-09 估 2–3 人周，只算了数据层，没算 11 章 UI 与 25 章缩略图管线。第六，**冷启动**：没有 7–14 张手工审过的卡与运营节奏，“每日种子”只是一个没人点的按钮；探索 WS-08 风险栏自己写了“缺乏运营内容则冷启动”。

**裁判（J5）**：正方证明了“本地每日派生/回执/种子库/护照技术上可行且不碰确定性”；反方证明了“回执不是防作弊、跨构建会失效、UGC 有安全与版权风险、UI/运营成本被低估、冷启动真实”。结论：**P1 只做“本地种子库目录 + 索引 + 只读护照（段 1 meta）”，且只读、默认本地、无公开分享服务**；P2 做“每日种子纯函数派生（本地、显式日期）+ `SeedAttestation`（明确文案‘可复现声明，非防作弊’、仅同构建/同平台、命令日志外置）+ 画廊缩略图（复用 25 章截图管线）”；C 路线（在线种子库/榜单/云护照/账号）延后，不列入 v1；任何外部文档必须过“解析前限长 + 字段白名单 + 预算上限（size/genesis years/搜索次数）+ 坏文件隔离”四道闸。回执与挑战不计主线成就/统计（若未来有成就系统，需在 26/08 章另行裁定）。

### 第 6 轮：时机、契约与证据缺口——“P0 立即、P1 顺延” vs “原型未跑、金值未稳、先修生成器”

**正方（P6）**：P0 不需要等任何东西。`i6-worldgen` 已合并（`impl_tasks.csv`：`merged 85801d1`），`GenParams`/`WorldHeader`/`GEN_VERSION`/`StageSeeds`/`Hasher256` 都在代码里（`gen/mod.rs`、`gen/rng.rs`、`gen/hash.rs`）；`SeedShare` 只是新增一个纯数据类型与三四个函数（`to_ron/from_ron/to_text/parse/validate`），不改 17 步、不改 `WorldHeader`、不改存档段、不新增 `SystemId`；`wb_headless` 已有 `scenario` 与 `ScenarioFile`（`cli.rs`），加 `seed show/check` 是同类只读命令。P1 才需要 R0 v0.4，而 R0 变更流程成熟（v0.3→v0.3.1 已走通）；规则包/Genesis 都是 `wb_data` 内容文件，不动内核。等“生成器优化完成”是无底洞——worldgen 实测已给出明确的降本方向（降噪声阶数、flood 换桶队列等，worldgen 实测 §2.1），但那是 03/13 的活，不应阻塞“把参数完整记录并校验”这件独立的小事。

**反方（N6）**：P0 本身小，但“P0 立即”有两个前提必须先做：① **先把 `SeedShare v2` 的字段集钉死并写一个独立原型**——探索 §4 的 `prototype/seed-doc` 尚未运行，20 组夹具、属性测试、canonical 规则、短码长度全未实测；在没有原型前，任何“字段就这些”“文档 ≤8 KiB”“解析 0.2–1 ms”都是 `[推算]`。② **先明确“谁是生成输入的权威”**：当前 `GenParams` 含 `tuning: GenTuning`（50+ 字段），而 `WorldHeader` 不存 `tuning`；若种子卡只存 `tuning_profile`，那么“非默认 tuning 的存档/回放”如何保证 `data_hash`/`content_hash` 一致？这需要 03/12/13 先确认 `tuning` 的归档与哈希口径（是入 `gen_meta` 的 `tuning_profile_id + hash`，还是把 `GenTuning` 的哈希进 `data_hash`），否则 P0 的卡只是“默认档专用”。③ **P1 的证据缺口更多**：Genesis 预演耗时（100/200/500 年 @1024²/2048²）无实测（探索 Q-07-05）；规则包 6–8 个的 2,000 tick 冒烟与平衡未跑；LLM 翻译 30 条语料 mock 未跑；`wb_headless gen/replay` 尚未实现（26 章仍 `[未运行]`），回执验证要等 I4 回放命令。④ **R0 v0.4 的会签成本**：P1 要动 `gen_meta` 字段、槽 16 `GEN_HISTORY`、`WorldSeedDoc` 类型登记、术语改名（`gen_content_hash`），涉及 03/12/21/22/23/24 六个 owner；I-06 的 v0.4 提案（`base_state_hash`/`BranchMeta`/NWRP 头）也在排队，v0.4 一次装太多会拖慢核验。⑤ **I-06 的教训**：I-06 辩论把“探索推荐的 A 立即做”收窄为“P0 回放基座（不含完整时间轴 UI）”，并给 P1 设独立 go/no-go；I-07 应照做——P0 只做“无头可校验的卡”，任何 UI/短码/库/LLM 都不进 P0。

**裁判（J6）**：正方在“P0 代码面小、不碰内核、可逆”上成立；反方在“原型未跑、tuning 归档口径未定、P1 证据缺口多、v0.4 会签成本、I-06 先例”上成立。结论：**P0 立即立项，但范围再收窄并加两个前置澄清**：① P0 只做 `wb_world::gen::SeedShare` schema 2 + canonical RON + `wb_headless seed show/check` + 4 张预设卡 + 单测/属性测试；**不做**短码压缩（`wb2f`/`wb2s` 留 P1）、不做本地库、不做 UI、不做 `search_seed`；② P0 开工前在 INBOX 澄清两件事：`GenTuning` 的归档/哈希口径（`tuning_profile_id + hash` 入 `gen_meta` 或 `data_hash`）与 `WorldHeader.content_hash` 的术语加注；③ P0 的 `content_hash` 只做“同 `gen_version` + 同 `hash_impl` 下比对”，不做硬拒绝；④ P1 立项前必须完成 E1（`seed-doc` 原型）、E2（规则包冒烟）、E3（Genesis 预演实测）、E4（tuning 口径会签）四项中的前三项，并通过 R0 v0.4 会签；⑤ P2 的 D-lite/每日/回执/搜索各自独立 go/no-go，任一失败只砍该项，不影响 P0/P1。

---

## 3. 12 道辩题逐条裁决建议

> 说明：12 题对应探索 §6 Q1–Q12。每题给出“正方最强论点 / 反方最强论点 / 裁判建议 / 前置实验”；建议可直接写入 `verdict.md` 与 R2 回填清单。

| # | 辩题 | 裁判建议（一句话） | 归期 |
|---:|---|---|---|
| 1 | 单一超级文档 vs 三件套 | **单一 `WorldSeedDoc` 作“引用信封”，规则/Genesis/预设仍是独立内容文件** | P0 地形卡 / P1 文档 |
| 2 | L4 编排 vs `wb_api` 纯类型 | **先 L4 编排；需跨 crate 强类型时再登记 `wb_api`（R0 v0.4）** | P1 |
| 3 | 确定性种子搜索 | **P2、默认 K=0、仅显式按钮；按实测门控** | P2 |
| 4 | 短码 `wb2f` vs `wb2s` | **双轨但都只是信封；权威是 canonical 文档 + `doc_hash`；`wb2s` 仅引用内置预设** | P1 |
| 5 | `RulePack` 进 `data_hash` 还是 `world_hash` | **开关进 `data_hash`（经 23 章 `Hash/Publish`），效果进 `world_hash`；运行中不可切换** | P1 |
| 6 | Genesis 模板做到多深 | **只做 `prewarm_years` + 权重/起点/时代；P1 仅 0/100 年；事件仍模拟** | P1 |
| 7 | LLM 翻译的合法边界 | **只填闭集槽位 `SeedIntent`；不新建内容/规则；失败回退模板** | P2 |
| 8 | 一句话生成归属 `wb_narrative` 网关 vs 独立离线工具 | **归属 `wb_narrative`（复用双闸/录制/预算/双 System），不新建独立工具** | P2 |
| 9 | 每日种子/挑战是否需要在线服务与榜单 | **v1 只做本地日期派生 + 可复现回执；在线榜单/服务端延后** | P2 / C 延后 |
| 10 | `content.pins` 强钉选 vs 软引用 | **精确 `content_hash` 钉选；缺料给清单；显式“按当前内容重算→新 `WorldId`”** | P1 |
| 11 | 世界护照/画廊/回执等展示与社交层是否进主线 | **只做只读护照（段 1 meta）与本地索引；画廊/回执/在线全部后置** | P1 最小 / P2 |
| 12 | `wb1` 扩展 vs `wb2` 双轨 + R2 改名 `content_hash` | **`wb2` 双轨、`wb1` 只读兼容；R2 改名/加注 `gen_content_hash`（不改值）** | P0 |

### 辩题 1：种子文档应是“单一超级文档”还是“地形 SeedShare + 独立 scenario/Mod 清单的三件套”？

- **正方最强**：玩家只想要“一张卡/一串码”，三件套（地形卡 + `ScenarioFile` + Mod 清单）会丢失关联、容易带错文件；`WorldSeedDoc` 把 `terrain/content/rules/lore/start/source` 放在一个 canonical 文档里，`doc_hash` 一次校验，分享与版本迁移都只有一个入口；Factorio Map exchange string 与 RimWorld scenario（含 mod 列表）证明“一个入口”体验最好（`factorio-map-generator.html:393-394`、RimWorld Wiki）。
- **反方最强**：规则/Genesis/预设的权威 owner 在 21/22/23/18 章，把它们的完整定义复制进种子文档必然漂移；`ScenarioFile` 是 14/26 章的测试夹具格式（含 `commands[]`/`assertions`），Mod 清单是 23 章 `ModPin`/`data_hash` 的领域——种子文档若重定义字段，就是第二套口径。更安全的形态是“**信封 + 引用**”：`WorldSeedDoc` 只保存 `rule_pack: RulePackId`、`genesis: GenesisSpecId`、`pins: [ModPin]`、`start.preset: PresetId` 等引用，实际定义都在 `wb_data`/`wb_mod` 内容文件里。
- **裁判建议**：**采纳“单一 `WorldSeedDoc` 作为引用信封”**。字段只存引用与极少量覆盖（P1 不允许 `rules.overrides`；`start` 只存 `preset` 与必要开局计数）；子块类型直接复用 03 `GenParams` 投影、23 `ModPin`、21 `RulePackId`、22 `GenesisSpecId`、18 `PresetId`；`source` 复用 03 `GenSource`（`HeightmapSpec`/`BlockMapSpec` 留 P2）。三件套仍可独立存在（`scenario` 文件、Mod 清单、`.wbseed`），但**分享时以 `.wbseed` 为唯一入口**，它内部引用它们。P0 只做地形卡，P1 才扩成信封。
- **前置实验**：E1（`seed-doc` 原型）验证“引用信封 + canonical RON”的 round-trip 与 `doc_hash` 稳定；用 `lore.sample.ron`/`rules.sample.ron` 的稳定 ID 做 20 组夹具，断言所有引用 ID 在 `wb_data` 校验后存在或报 `ContentDiagnostic`。

### 辩题 2：`WorldSeedDoc` 应归属 L4 编排文档，还是登记为 `wb_api` 纯类型（触发 R0 v0.4）？

- **正方最强**：登记 `wb_api` 纯类型可让 `wb_headless`/`wb_app`/未来编辑器/种子库共享同一强类型，避免“解析两次、校验两套”；R0 已有 `TYPE-01..35` 登记先例，`WorldSeedDoc` 只是数据，不含实现，天然适合 `wb_api`。
- **反方最强**：`wb_api` 是冻结契约面（〔R0:C-03/CRATE-02〕），每加一个类型都要走 R0 变更、会签与核验；`WorldSeedDoc` 的 `terrain` 子块依赖 03 `GenParams`、`content` 依赖 23 `ModPin`、`lore` 依赖 22 `GenesisSpec`，而 `wb_api` 不能依赖 `wb_world`/`wb_mod`/`wb_sim`（〔R0:C-03/CRATE-02〕“不得出现 `wb_sim` 类型”）；硬塞进 `wb_api` 只会逼出“扁平复制字段”的重复定义。`wb_headless` 本就是 L4 编排（〔R0:C-03/CRATE-14〕），`ScenarioFile` 也在 `wb_headless` 内（`cli.rs`/`scenario_file.rs`），把 `WorldSeedDoc` 放 L4 与先例一致。
- **裁判建议**：**先 L4 编排（`wb_headless` 内的 `seed_doc` 模块，`wb_app` 复用其纯解析/校验函数；可放 `wb_world::gen` 的 `SeedShare` 作为地形子块）**；只有当 P2 的编辑器/种子库/多工具共享需要跨 crate 强类型时，再按 R0 变更登记 `wb_api` 纯类型（提案 `TYPE-36 WorldSeedDoc`，字段扁平或仅含 `wb_core`/`wb_api` 可见类型）。P1 的 R0 v0.4 只登记 `gen_meta` 可选字段与槽 16，不急着登记 `WorldSeedDoc` 类型。
- **前置实验**：E1 原型里同时试“L4 解析 + `wb_world::SeedShare` 子块”的结构；若发现 `wb_app` 需要依赖 `wb_headless`（不应如此），则把纯解析/校验下沉到 `wb_world::gen::seed` 或走 `wb_api` 登记（在 R0 v0.4 前提交 INBOX 评估）。

### 辩题 3：要不要“确定性种子搜索”（WS-03 的 `search_seed`）？

- **正方最强**：玩家/作者写意图而非精确参数，系统按 `hash(intent, n)` 递增尝试、最多 K 次，检查后验验收（`land_cells`、生境覆盖、GV-01…10），把“调参玄学”变成“说需求、系统配参”；DF 式“生成→校验→拒绝重试”本就存在（草案 03:385-387）；`land_permille`/`style` 冲突时自动找可行种子比让玩家反复点“掷骰子”体验好。
- **反方最强**：每次尝试 = 一次完整生成（worldgen 实测 1024² 1T 526.6 ms / 8T 234.3 ms；512² 128.8/60.4 ms；2048² 2160/941 ms），且实现 `GEN_VERSION=2` 后耗时未重测；K=4 最坏 `[推算]` 2.1 s@1T / 0.94 s@8T@1024²、2048² 更久；`BUD-GEN` 预算本就超 1.76×/2.34×，搜索会放大等待并占满 UI；更重要的是，它诱导玩家跳过对 `style`/`land_permille`/规则包的理解，且“搜索成功”依赖后验验收阈值（可能随版本变），会把“参数空间”变成“黑盒抽奖”。
- **裁判建议**：**P2、默认 K=0、仅显式“帮我找种子”按钮触发**；搜索必须是纯确定性（`attempt` 序号入文档 `search_attempt` 或只记录最终 seed，不记录尝试历史）；最多 K=4；每次尝试计入 `BUD-GEN` 但不占 tick；UI 必须有进度/可取消；若平均尝试 >2 或单次搜索 >2 s（1024²）则降级为“提示换 seed”。P0/P1 不做。
- **前置实验**：E2 `seed-search-bench`：在 `wb_world::gen` 上跑 512²/1024² 各 50 组意图（含故意冲突的 `style+land_permille`），记录平均尝试次数、P50/P95 耗时、失败率；门槛：平均尝试 ≤2、1024² 8T 单次搜索 ≤2 s，否则 K=0。

### 辩题 4：短码 `wb2` 应内联完整文档（`wb2f`）还是只做“引用 + 指纹”（`wb2s` 需要注册表/预设）？

- **正方最强**：`wb2s-` 只带 16 字节指纹引用“已发布预设/本地库已有卡”，短、可读、适合聊天/直播口播；`wb2f-` 内联 zstd+base32 完整文档，离线可移植；两种模式并存覆盖“内置预设”与“自定义卡”两类场景（探索 WS-01）。
- **反方最强**：`wb2s` 依赖“已发布预设注册表/本地库”，离线玩家收到一个 `wb2s` 但本地没有对应卡就完全不可用；`wb2f` 长度 200–600 字符（`[推算]`，未实测），长于 `wb1` 的约 60 字符，复制粘贴/手输体验差；更根本的是，**短码不该是权威**——它无法携带未来新增字段，压缩/编码一变就全部失效；`wb1` 的教训（漏字段、截断哈希，§1.5 第 1 条）说明短码只能当“入口提示”，不能当存储格式。
- **裁判建议**：**P0 不做短码（只做 `.wbseed` RON 文件 + `doc_hash`）**；**P1 再做 `wb2` 双轨**：`wb2f-`（内联 canonical 文档的 zstd+base32，`doc_hash` 校验）与 `wb2s-`（`<preset_id>-<doc_hash[0..8]>`，仅当引用内置/本地已安装预设时可用，找不到就报错并提示改用 `wb2f`/文件，不联网）；`wb1` 只读兼容。任何短码解析后都得到同一 `WorldSeedDoc`，再走 `validate_seed`；**权威永远是文档/`doc_hash`**。短码长度上限 `[目标]` ≤512 字符（`wb2f` 超限时提示用文件）；解析耗时 `[目标]` ≤1 ms。
- **前置实验**：E1 原型实测 10 张真实卡的 `wb2f` 长度分布、zstd 压缩率、解析耗时、截断/篡改短码的错误定位；E6（P1）验证 `wb2s` 找不到预设时的错误路径。

### 辩题 5：规则包（`RulePack`）属于“内容（`data_hash`）”还是“世界规则状态（`world_hash`/16E）”？

- **正方最强**：`RulePack` 是内容（`assets/base/rules/packs/*.ron` + `RulePackId`），可被 Mod 追加、可校验、可哈希；`WorldRules` 的开关（`power_cost_mode`、`pressure_field`、`natural_dooms`、`volcano_winter` 等）本就属 `data_hash`（草案 21:722、22:921），`data_hash` 是内容最终态哈希，把规则包合并进内容 overlay 五阶段后自然进 `data_hash`，无需新增段/字段。
- **反方最强**：规则包一旦影响初始状态或运行期状态（如 `natural_dooms` 启动 `DoomRun`、`pressure_field` 创建天气状态、`volcano_winter` 改气候），其**效果**进 `world_hash`；若只进 `data_hash` 而不写任何档内标记，读档时 `data_hash` 不一致只能“提示”，无法回答“这个存档到底用了哪个规则包”；若允许运行中切换，回放/锁步/成就全乱；16E“可选世界规则”子区目前没有冻结字段（R0 无 16E 规则子区，只有 16C/16D），临时加字段就是新契约。
- **裁判建议**：**开关进 `data_hash`，效果进 `world_hash`；运行中不可切换**。P1 把 `RulePack` 作为普通内容文件（`wb_data` 校验 key ∈ 已注册 `WorldRuleId`、值域、`conflicts`/`requires`），世界创建时按 23 章 overlay 五阶段合并并 `Hash/Publish` 得到 `data_hash`；**不新增 16E 规则子区**；为可追溯，在 R0 v0.4 给 18D `gen_meta` 增可选字段 `rule_pack_id`（入 `data_hash`；旧档缺省空）；`GenesisSpec` 开关同理（`genesis_spec_hash`）。禁止运行中切换；若未来要做“和平模式”等运行中规则，走 21/12 章新提案（仅白名单非事实项 + 入档/入哈希）。
- **前置实验**：E4 `rulepack-smoke`：6–8 个包各跑固定种子 2,000 tick + 冒烟断言（无 GV 失败、人口/粮食不崩、预算不超）；断言“同 seed 不同规则包 → `data_hash` 不同、地形 `gen_content_hash` 相同、`world_hash` 按规则变化”；`wb_headless validate-content` 能报未知 key/冲突。

### 辩题 6：Genesis 模板应该做到多深？

- **正方最强**：`prewarm_years` 1..=500、起源神话、种族/信仰权重、起始时代做成 `GenesisSpec` 能让开局就有“往事五百年”，服务 I-05 故事卡与 22 章编年史；权重/起点是数据，事件仍由 Genesis 引擎按种子模拟，不写死事件，符合“历史由模拟涌现”；`CONTENT_WORLD_LORE` 已提供起源神话/时代/种族/信仰素材（`CONTENT_WORLD_LORE:199/273/308`）。
- **反方最强**：Genesis 预演耗时完全未实测（探索 Q-07-05；草案 22 默认 `prewarm_years=0`）；`years×400 tick` 的简化宏观抽签在 100/200/500 年 @1024²/2048² 的墙钟未知；`MAX_ATTEMPTS=8` 的拒绝重试可能把耗时再乘 8；`StageSeeds[16]` 未登记（O-22-01 开）；若允许“指定历史事件/王朝/神话应验”的脚本化历史，就会破坏 22 章“历史由模拟涌现”的原则；`origin_myth` 只是只读文本，不得反推规则（`CONTENT_WORLD_LORE:288`）。
- **裁判建议**：**只做 `prewarm_years` + 权重/起点/时代**，不做脚本化历史。P1 只开放 `prewarm_years ∈ {0, 100}`（0 为默认、不触碰槽 16；100 需 E3 实测通过且 UI 明确耗时/可取消）；200–500 等 22 章实测后由 R0 v0.4 登记槽 16 `GEN_HISTORY` 再开；`origin_myth`/`race_weights`/`faith_weights`（归一化 Q12，全 0 拒绝）/`era_start` 只引用 `wb_data` 稳定 ID；校验失败回落 `GenesisFallback` 并给 `ContentDiagnostic`；历史事实进 `world_hash`，开关/权重进 `data_hash`。
- **前置实验**：E3 `genesis-prewarm-bench`：在 22 章 Genesis 实现可用后，测 100/200/500 年 @1024²/2048² 的墙钟、GV 失败率、重试次数分布；门槛：100 年 @1024² ≤5 s `[目标]` 且失败率 ≤10%（否则只留 0 年，P2 再议）；同时验证 `prewarm_years=0` 时零 Genesis 事件、初始状态与无模板一致。

### 辩题 7：LLM 翻译的合法边界在哪？

- **正方最强**：LLM 只填闭集槽位（地形风格/气候/种族/神祇/神话/历史长度/规则包/难度/特殊限制）已能覆盖“一句话”的主要价值；自由文本世界名/简介属于 `Narrative` 层（可入段 21/展示），不影响世界；未注册 ID 一律拒绝重试、不自动新建内容（探索 WS-04）。
- **反方最强**：即使只填槽位，模型也可能“编造不存在的 ID”、把“永冬”映射到不存在的规则包、或把“无神”误选成 `faith_weights=0`（全 0 非法）；提示注入（玩家文本进入 prompt）需要双 System 隔离；同文本不同模型给不同结果，产品若宣传“一句话复现世界”会失信；让 LLM 输出“规则组合建议”实质是让它做规则设计，越过 I-03 内容治理与 21 章平衡审校；若允许自由文本世界名，还要处理长度/敏感词/重名。
- **裁判建议**：**只填闭集槽位 `SeedIntent`（≤12 槽），不输出自由文本世界规则**；世界名/简介若需要，走 `Narrative` 层（模板优先，LLM 仅作可选 `NameSuggest` 岗位），不进 `WorldSeedDoc` 的生成输入；未注册 ID → 拒绝重试 ≤2 → 回退模板（模板输出 `SeedIntent` → `validate_seed` → `complete_defaults`）；`faith_weights`/`race_weights` 全 0 非法；候选集从 `wb_data` 运行期构造（≤20 项/类/次）；双 System 防注入；`--no-llm` 下零网络；结果落盘为 `.wbseed` 后与模型解耦，不承诺跨模型一致。
- **前置实验**：E5 `llm-seedtranslate-mock`：固定 30 条中文语料（含 5 条刁钻/注入/无解语料）+ 离线 mock 响应（含非法 ID、越界值、空响应、超时），断言：输出 schema 合法、ID ⊆ 候选集、`validate_seed` 零错误、非法触发回退、重放同响应得同文档、断网模板路径仍可生成合法文档；记录 `fallback_used`。

### 辩题 8：“一句话生成世界”应由 24 章 `wb_narrative` 网关承载（复用预算/录制/双 System），还是做一个独立的离线开局工具（不进游戏运行时）？

- **正方最强**：独立离线工具简单、不耦合叙事层、不占运行时预算，生成 `.wbseed` 文件后交给游戏即可；离线工具可以单独用 Python/脚本迭代，不污染 `wb_narrative` 的任务注册表。
- **反方最强**：独立工具没有 24 章的双闸（feature + `narrative.enabled`）、`--no-llm`、预算（`max_calls=400`/`max_tokens=300_000`）、并发信号量 4、熔断、录制回放（段 22 `external_inputs`）、双 System 隔离与 `ReplayPolicy`，要么重造一套，要么裸调网络——违反“LLM 只经统一网关、永不直接写世界/裁决”（草案 24:7/77）；而且它需要读 `wb_data` 的闭集候选与稳定 ID，独立工具要么复制一份数据（漂移），要么依赖游戏导出（多一步）。`wb_narrative` 已有岗位 4 `LoreRewrite` 与 `SeedTranslate` 扩展点（草案 24:59）。
- **裁判建议**：**归属 `wb_narrative`**，不新建独立工具。实现为 `LlmTaskKind` 的 `SeedTranslate`（或岗位 4 `LoreRewrite` 的 `task_name = "lore.seed_translate.v1"`），复用双闸、`--no-llm`、`effects_enabled=false`、双 System、预算/熔断/录制（段 22 或外部文件）；**只输出 `SeedIntent`**，由 L4 种子校验器转成 `WorldSeedDoc`；模板路径（关键词/同义词/闭集槽位）在 `wb_headless seed translate --template` 中离线可用，不依赖 `wb_narrative` 是否启用。
- **前置实验**：E5 的 mock 先以“纯函数 `translate_template(text) -> SeedIntent` + `translate_mock(text) -> SeedIntent`”验证；再接 `wb_narrative` 的录制/回放夹具（`fixtures/llm/` 风格，参照草案 24 的 `lore_vectors.json`/`template_baseline.json` 思路）。

### 辩题 9：每日种子/挑战是否需要在线服务与榜单？

- **正方最强**：无服务器也能做“每日挑战”：日期→`WorldSeedDoc` 纯函数（`derive_seed`），所有人同一天同卡；成绩本地记录 + 可选回执（`SeedAttestation`）重放验证；先内置 7–14 张手工审过的卡，冷启动靠官方内容而非服务端（探索 WS-08/WS-15）。
- **反方最强**：没有服务端权威，榜单可伪造、回执不能证明“人类正常游玩”、跨构建/跨平台验证会失败（R0 `NET-01` 的同构建前提）；“每日种子”若跨 `GEN_VERSION` 变化，昨天的卡今天就作废；无运营团队时每日更新会断更；回执的命令日志体积（1,000 tick 约数 KiB–数十 KiB `[推算]`）与验证时间（10,000 tick 回放 0.476 ms/tick 原型口径，I-06 引用）都不适合做高频社交。
- **裁判建议**：**v1 只做本地日期派生（P2）+ 可复现回执（P2，可选）；在线榜单/服务端权威/云同步延后（C 路线）**。每日种子必须把 `gen_version` 与 `date` 显式写进卡，并允许手动选日期（避免时区/版本不一致）；回执文案固定为“可复现声明，非防作弊”，仅同 `build_hash` + 同平台/架构有效，命令日志外置压缩；挑战不计主线成就（若未来有成就系统，另案）。
- **前置实验**：E6 `attestation-replay`：同卡同命令日志重放 → `world_hash` 一致；篡改任一命令 → 首个分歧 tick 可定位（`.wbd`/`FirstDivergence`）；跨版本/缺 Mod 明确报“不可验证”；每日派生同日期同文档、跨日期不同、时区显式参数化。

### 辩题 10：种子卡是否应携带 `content.pins`（强钉选）还是“软引用 + 缺料时降级提示”？

- **正方最强**：强钉选（精确 `content_hash`）才能保证“同卡同图”；23 章已有 `ModPin { id, version, content_hash, enabled, trust, mode }` 与握手 `ContentMismatch { missing, extra, hash_diff }`（草案 23:949/959），复用即可；缺料时列出缺失清单，拒绝静默继续（`content_mismatch_rejected`，D11）。
- **反方最强**：Mod 更新/下架/重排后精确哈希钉选会让卡“过期”，玩家体验是“我的卡打不开了”；软引用友好但可能“同卡不同图”，破坏种子分享的信任；两难没有服务器/注册表时无解；若允许自动降级到“当前内容”，又会产生与作者意图不同的世界，且 `WorldId`/`content_hash` 变化需要明确告知。
- **裁判建议**：**精确 `content_hash` 钉选 + 缺料清单 + 显式“按当前内容重算（新 `WorldId`）”**。`content.pins` 直接复用 `ModPin`；打开卡时按 23 章五阶段构造 overlay 并比对 `data_hash`/`content_hash`：全齐 → 直接生成；缺失/不一致 → 列 `Missing { mods, packs }` + 差异，提供“去启用/订阅（离线=本地安装）”“禁用相关包”“按当前内容重算（明确产生新 `WorldId` 与新 `content_hash`，不覆盖旧世界）”；不自动静默替换。`Trust` 分级复用（`Verified`/`Unverified`）；只存 id/version/hash，不内联第三方资产。
- **前置实验**：E4 扩展：缺一个 Mod → 报告列出；同内容不同加载顺序 → `data_hash` 同；篡改内容 → 明确失败；按当前内容重算 → 新 `WorldId`、旧档不动；未知字段保留（前向兼容）。

### 辩题 11：世界护照/画廊/回执等“展示与社交层”是否值得进主线？

- **正方最强**：护照只读派生、零权威状态、与 I-06 分支血统天然拼接；画廊/种子库让优秀创作者被发现；回执给挑战赛留接口；都是低成本高传播（探索 WS-02/09/15）。
- **反方最强**：它们不改变模拟与确定性，却拉高 UI/文件/审核/运营复杂度；11 章 UI、25 章缩略图/字体、14/26 测试面都要加；当前主线应先保核心闭环与性能基线（`SHARED_CONTEXT` §0）；探索把 5 个社交概念都列“该做/延后”，但主线资源有限，遵循“合理最优”，应只做 1–2 个。
- **裁判建议**：**主线只做两件最小的**：① **只读世界护照**（P1，`WorldPassport::from_save(&save)` 纯函数渲染为 RON/文本，写段 1 可选 meta JSON 的 `passport` 对象；不入 `world_hash`、入 `file_hash`；`passport_not_in_world_hash` 测试）；② **本地种子库目录 + 索引**（P1，`seeds/*.wbseed` + `index.ron` + `wb_headless seed list/card`）。画廊缩略图/网格 UI、回执展示、在线分享全部 P2/延后；任何社交功能不得进 `wb_sim` 或影响 `world_hash`。
- **前置实验**：E7 `seed-library`：100 张卡载入 `<100 ms`（`[目标]`）、索引 `<64 KiB`、坏文件隔离不崩、卡片摘要与 `wb_headless` 统计一致；护照重算与保存值相等、改护照不改 `world_hash`。

### 辩题 12：`WorldSeedDoc` 与 03 `SeedShare` 的兼容策略——继续扩展 `wb1` 还是新开 `wb2` 双轨？能否接受 R2 改名/加注 `content_hash`？

- **正方最强**：继续扩展 `wb1`（追加字段、旧解析器容忍前缀）可保持单一格式，旧工具不用改；`wb1` 已有 `schema` 字段（草案 03:1068），理论上可升 `schema=2`。
- **反方最强**：`wb1` 是固定分隔符的位置串，追加字段会让旧解析器（只认 9 段）失败；且现有 `wb1` 已漏字段/截断哈希（§1.5 第 1 条），继续扩只会把缺陷固化；新开 `wb2` 双轨（`wb1` 只读兼容、`wb2` 新格式）语义清晰、旧工具不坏；术语上 `WorldHeader.content_hash`（生成指纹）与 `data_hash` 内容哈希同名不同义，R2 必须改名/加注，否则种子卡上会出现两个 `content_hash`。
- **裁判建议**：**`wb2` 双轨、`wb1` 只读兼容**：`parse` 接受 `wb1-…` 并升级为 `SeedShareV2`（`tuning_profile="default"`、`enable_prewarm=true`、`enable_sites=true`、`gen_content_hash=None`，并输出 `LegacySeedShare` 诊断）；`wb1` 的 `to_text()` 保留为“旧工具兼容导出（仅地形前缀）”，不再作为主格式。**接受 R2 术语修正**：把 03 的 `WorldHeader.content_hash` 在文档中改称 `gen_content_hash`（或至少加注“生成输出指纹，非内容哈希”），**不改值、不改金值**；`WorldSeedDoc` 中用 `terrain.gen_content_hash` / `content.data_hash` / `doc_hash` 三个名字；此条写入 INBOX 作为 Q-07-01 的裁决请求。
- **前置实验**：E1 原型做 20 组夹具：`wb1` 合法/篡改/截断/越界、`wb2` 合法/未知字段/缺失字段/旧 `wb1` 升级/`wb2f` 短码往返；断言 `wb1` 全部可升级、诊断含字段路径、`doc_hash` 稳定。

---

## 4. 路线评估与最终推荐

### 4.1 四路线逐维评估

> 说明：在探索 §0.2 基础上按本辩论分期与修正重写；成本为工程师人周（含测试/审校，不含美术量产），`[估算]` 非承诺。

| 维度 | A（`SeedShare v2` 地形卡） | B（A + `WorldSeedDoc` 校验/规则包/模板/本地库） | C（在线种子库/每日榜单/云护照） | D（一句话生成） |
|---|---|---|---|---|
| 本辩论分期 | **P0**：schema 2 完整生成参数卡 + `wb_headless seed show/check` + 4 张预设卡；**P1**：并入 B 的 `terrain` 子块；短码 P1 | **P1**：`WorldSeedDoc` 引用信封 + 闭集校验/补全 + 6–8 规则包 + `GenesisSpec`(0/100 年) + `content.pins` + 本地库/只读护照；**P2**：每日派生/回执/搜索/Remix/地图源/画廊 | **延后**：在线服务端/榜单/账号/云同步；仅预留 `SeedCard` 文本与 `SeedAttestation` | **P2（D-lite，默认关）**：`SeedIntent` 闭集槽位 + 模板先行 + `wb_narrative` 可选翻译；**驳回** D-full/LLM 裁决 |
| 产品价值 | 中高（兑现 18 章预设与“同图”基础；零门槛） | 高（真正的“世界配方”：规则包/历史模板/内容组合；UGC 入口） | 很高但依赖运营与服务器；无服务器时是空壳 | 中高（新人第一分钟“许愿世界”）；模板已覆盖大部分 |
| 成本 `[估算]` | 探索 2–3；**裁判 P0：1.5–2.5 人周**（无头优先、不含短码/UI） | 探索 7–11；**裁判 P1：5–8 人周**（规则包内容 1.5–2、Genesis 接线 1–1.5、校验/补全 1.5–2、文档/库/护照 1–1.5、测试 1） | 探索 12 人周+（不含长期运营） | D-lite 3–5 人周；模板先行 1–1.5 人周 |
| 工程风险 | 低：纯数据 + 只读子命令；风险在“字段漏项”与 `content_hash` 未冻结 | 中：owner 边界、规则包平衡、Genesis 耗时、Mod 钉选、v0.4 会签 | 高：服务器/账号/反作弊/审核/隐私/跨构建 | 中：幻觉/注入/漂移/治理；默认关降低风险 |
| 可逆性 | 高：可整块移除 | 中高：内容文件 + L4 编排 + 可选项；不碰内核 | 低（一旦上线即成依赖） | 高：默认关、模板兜底 |
| R0 兼容 | **v0.3.1 内可做**（仅 INBOX 澄清 tuning 归档与术语） | **需 v0.4 小幅增量**（`gen_meta` 可选字段、槽 16、术语、类型/子命令注记） | 不涉及内核；但需产品/运营立项 | 复用 24 章 `LlmTaskKind`/段 22；不新增段 |
| 与冻结约束冲突 | 无 | 无（不改 17 步/段表/哈希口径） | 与“离线优先/无服务器”定位冲突 | 无（只要默认关、`effects_enabled=false`） |
| 裁判判定 | **采纳（P0）** | **条件立项（P1）** | **延后** | **P2 可选（默认关）** |

### 4.2 对探索报告“推荐 B”的六处修正

1. **P0 收窄为“完整生成参数卡 + 无头校验 + 4 张预设卡”，不含短码、本地库、UI**。探索把 `SeedShare v2` 与 `WorldSeedDoc`、短码、种子库混在 P0/P1 边界；裁判要求 P0 先把 `wb1` 的丢字段缺陷修掉（§1.5 第 1 条）并把实现里的 `enable_prewarm`/`enable_sites`/`tuning` 纳入（§1.5 第 2 条），其余全部 P1/P2。P0 不需要 R0 v0.4。
2. **`tuning` 命名档化，不内联任意调参**。探索的 `terrain` 字段表没有 `tuning`；实现 `GenParams.tuning: GenTuning`（约 50+ 字段，含多个 `f64`，`params.rs:272+`）若内联进 canonical RON 会造成浮点文本漂移与体积膨胀。修正：卡上只存 `tuning_profile`（id + 该档哈希），命名档定义在 `wb_data` 内容文件并进 `data_hash`；默认档 `"default"` = `GenTuning::DEFAULT`；P0 不允许自定义 tuning 入卡。
3. **`content_hash` 降级为“可选展示 + 同版本比对”，不做硬拒绝**。实现 `GEN_VERSION=2`（`gen/rng.rs:36`）、`Hasher256` 草案哈希（`gen/hash.rs:4-9`）、`wb_core` blake3 占位（`wb_core/src/hash.rs:9-10`）决定了 1.0 前至少还会变两次；03 章既有纪律也是“只提示不静默重算”（草案 03:1088）。修正：卡上 `gen_content_hash: Option<[u8;32]>` + `hash_impl: "Hasher256"|"blake3"` + `gen_version`；校验仅在“同 `gen_version` 且同 `hash_impl`”时比对，不一致给差异原因；`reject_attempt`/`gen_t` 不进分享卡。
4. **`RulePack`/`GenesisSpec`/`content.pins` 全部做成“引用信封”，且 P1 不允许种子内 `rules.overrides`**。探索 §2.2 的 `rules.overrides: BTreeMap<WorldRuleId, RuleValue>` 与 `content.packs` 会让种子成为绕过 21/23 章的后门；修正：`rules.rule_pack: Option<RulePackId>` 引用 `wb_data` 内容文件，合并与哈希走 23 章 `Hash/Publish`；`lore: Option<GenesisSpecId>`（或内联只含 0/100 年与权重的极简结构，ID 校验）；`content.pins: Vec<ModPin>`；`start.preset: Option<PresetId>`。运行中不可切换。
5. **Genesis 默认 0 年、P1 只开 0/100 年，200–500 年等实测与槽 16 登记**。探索 WS-06 直接写 `prewarm_years ∈ 1..=500`；裁判按“默认关 + 实测门控”收紧（E3），并在 R0 v0.4 登记 `GEN_HISTORY` 槽 16（关闭 O-22-01）前不启用 100 年以上。
6. **D-lite 从“P2 可选”进一步钉死为“模板先行、只输出 `SeedIntent`、优先复用岗位 4、不新建内容/规则”**，并把“每日种子/回执/搜索/Remix/地图源/画廊 UI”逐项列为独立 P2 go/no-go；C 路线（在线种子库/榜单/云护照）明确“v1 不做”，不再保留“平台”幻想。

### 4.3 最终推荐（分期落地）

| 期 | 范围 | 成本 `[估算]` | 依赖/前置 | 判定 |
|---|---|---|---|---|
| **P0** 完整生成参数卡 | `wb_world::gen::SeedShare` schema 2（`seed/size/style/sea_level_dm/land_permille/wind_dir/wind_belt_mode/tuning_profile/enable_prewarm/enable_sites/gen_version/gen_content_hash?`）+ canonical RON `.wbseed` + `to_ron/from_ron/validate` + `wb1` 只读升级 + `wb_headless seed show/check`（只读）+ 4 张内置预设卡（初火界 3271/教学 512² seed 7/空白/压力）+ 测试 `SD-T01..T04` | 1.5–2.5 人周 | i6-worldgen 已合并；INBOX 澄清 `GenTuning` 归档口径与 `gen_content_hash` 术语；E1 原型通过 | **采纳**（R0 v0.3.1 内） |
| **P1** `WorldSeedDoc` + 校验 + 规则包 + 模板 + 本地库 | `WorldSeedDoc` 引用信封（`meta/terrain/content/rules/lore/start/source`）+ `validate_seed`/`complete_defaults`（闭集诊断）+ `RulePack` 6–8 个（`wb_data` 内容 + 2000 tick 冒烟）+ `GenesisSpec`（0/100 年，E3 通过后）+ `content.pins` 缺料清单 + `wb_headless seed check --content` + 本地种子库目录/索引 + 只读护照（段 1 meta）+ 短码 `wb2f/wb2s`（可选子项）+ 迁移器与 golden | 5–8 人周＋R0 v0.4 1–2 人日 | P0 稳定；E1/E2/E4 通过；E3 对 100 年通过；R0 v0.4 获批；`wb_headless gen` 可用（可选，`seed check` 不依赖） | **条件立项** |
| **P2** 可选扩展（默认关、逐项 go/no-go） | D-lite 一句话翻译（`SeedIntent` + 模板 + `wb_narrative` 可选）；每日种子本地派生；`SeedAttestation`（回放验证）；`search_seed`（默认 K=0）；Remix；高度图/块蓝图来源打包；画廊缩略图/表单 UI | D-lite 3–5；其余各 1–3；合计 8–14 人周（可拆项） | P1 稳定；E5/E6 通过；`wb_headless replay` 可用；I-06 P0 回放基座；11/25 章 UI/缩略图排期 | **延后、逐项 go/no-go** |
| 延后 | C 在线种子库/榜单/云护照/账号/Workshop 分发；服务端权威挑战；跨构建回执；内容包内联第三方资产 | — | 产品/运营立项 | **延后** |
| 驳回 | 种子内脚本/表达式 DSL；LLM 直接决定世界并跳过校验、每 tick LLM；短码唯一权威；`world_hash` 入卡硬校验/作为生成输入；第二套 Mod/存档/新段/新 `SystemId`/新 crate；规则包运行中切换；通用 CSP/生成器插件；WFC | — | — | **驳回** |

### 4.4 建议的 `SeedShare v2` 最小字段与校验规则（P0，供 R2 回填 03 章）

**（1）字段（纯数据、`deny_unknown_fields`）**：

```text
SeedShareV2 {
  schema: u16 = 2,
  gen_version: u32,               // 必填；= 生成器 GEN_VERSION（当前实现为 2）
  seed: u64,                      // 必填
  size: u16,                      // 512 | 1024 | 2048
  style: u8,                      // 0..=3（Continent/Watershed/Archipelago/Atoll）
  sea_level_dm: i16 = 0,          // 生成期恒 0；保留字段
  land_permille: u16,             // 0..=900；0 = style 默认
  wind_dir: u8,                   // 0..=3（W/E/N/S）；v1 仅 0 默认
  wind_belt_mode: u8 = 0,         // v1 仅 0；1 预留
  tuning_profile: String,         // 命名档 id；默认 "default"（= GenTuning::DEFAULT）；不允许内联调参
  enable_prewarm: bool = true,    // 影响 veg 与 gen_content_hash
  enable_sites: bool = true,      // 不影响 gen_content_hash（步骤 16）
  gen_content_hash: Option<[u8; 32]>, // 可选；仅展示/同版本比对
  hash_impl: String,              // "Hasher256" | "blake3"；与 gen_version 共同决定可比性
}
```

- 字段来源：`GenParams`（`game/crates/wb_world/src/gen/mod.rs:207-245`）与 `WorldHeader`（草案 03:66-80）；`reject_attempt`/`gen_t`/`data_hash` **不入卡**（`gen_t` 由 `land_permille` 派生；`reject_attempt` 是生成内部结果；`data_hash` 属内容/参数最终态，由 `wb_mod`/`wb_data` 计算，不属地形卡）。
- `doc_hash = blake3("WBS2" || canonical_ron)`（P0 实现若 blake3 未接入可先用 `Hasher256` 并标 `hash_impl`；1.0 切换后重录）。canonical 规则：字段固定顺序、整数十进制、无注释/空白/尾随逗号、字符串 NFC、`BTreeMap` 排序、无 locale。
- 文件名 `seeds/<id>.wbseed`；`id` 可由 `doc_hash[0..8]` 或作者自定义 slug（`[a-z0-9_-]{1,32}`），冲突时以 `doc_hash` 区分。

**（2）校验规则（`validate_seed` 的 P0 子集，返回 `ContentDiagnostic` 风格）**：

| 检查 | 规则 | 诊断示例 |
|---|---|---|
| schema | 仅接受 `2`；`1` 走 `wb1` 升级路径 | `schema: unsupported 3 (expected 2)` |
| 范围 | `size∈{512,1024,2048}`、`style∈0..=3`、`land_permille≤900`、`wind_dir≤3`、`wind_belt_mode≤1`、`sea_level_dm==0` | `land_permille: 950 > 900` |
| 枚举/ID | `tuning_profile` 必须在已加载命名档表中 | `tuning_profile: unknown "high_detail" (did you mean "default"?)` |
| 互斥/依赖 | `wind_belt_mode=1` 在 v1 拒绝（或提示降级）；`enable_prewarm=false` 允许但提示会影响 `gen_content_hash` | `wind_belt_mode: 1 is reserved (v1=0)` |
| 哈希 | `gen_content_hash` 仅在 `gen_version` 与 `hash_impl` 均匹配时比对；不匹配只告警 | `gen_content_hash: mismatch (gen_version 2 vs local 3)` |
| 未知字段 | 拒绝（`deny_unknown_fields`） | `unknown field "foo" at terrain.foo` |

### 4.5 版本与兼容矩阵（四轴）

| 情形 | 处理 | 依据 |
|---|---|---|
| `schema` 旧（`wb1`） | 自动升级为 `SeedShareV2`，缺省补全，输出 `LegacySeedShare` 提示 | 探索 WS-11；草案 03:1088 |
| `gen_version` 不同 | **不静默重算**；提示“此卡由旧版生成算法创建”，给三选一：按旧算法重放（若可得）/按当前算法重生成（新 `WorldId`）/仅查看参数 | 草案 03:1088；03:349-353 |
| `data_hash` 不同（内容/规则/Mod） | 列出差异（缺失 Mod/规则包/内容 ID）；按 23 章三档处置（提示/禁回放/拒绝） | 草案 23:660；12 §7.5 |
| `gen_content_hash` 不同（同版本） | 告警并给首个差异（参数/内容/哈希实现）；不静默接受、不自动覆盖 | 草案 03:1078；§1.5 |
| 规则包/Genesis 开关变更 | 属新开局选择；旧档读档按 `data_hash` 差异提示；运行中不可切换 | 草案 21:722；22:921 |

---

## 5. Kill criteria / go-no-go 指标

> 门槛除注明“实测”外均为 `[目标]/[设计]`；原型阶段只记录不阻断，进入实现的每一期必须全过 go 条件才开工/继续。

### 5.1 分期 go/no-go

| 期 | Go 条件（全满足才开工/继续） | No-go / 退回 |
|---|---|---|
| **P0** | ① E1 `seed-doc` 原型通过（20 组夹具、属性测试、`wb1` 全部可升级、诊断含字段路径）；② INBOX 澄清 `GenTuning` 归档口径（`tuning_profile_id+hash` 入 `gen_meta` 或 `data_hash`）与 `gen_content_hash` 术语；③ 字段集覆盖全部影响输出的生成输入（`enable_prewarm`/`enable_sites`/`tuning_profile` 等），同卡同 `gen_version` 同 `hash_impl` → 同 `GenParams` → 同 `gen_content_hash`（L1）；④ 不改 17 步、不改 `WorldHeader` 语义、不 bump `GEN_VERSION`、不占 tick、不新增 `SystemId`/crate/段；⑤ 文档 ≤8 KiB、解析+校验 ≤1 ms `[目标]`；⑥ 4 张预设卡 `validate` 零错误且与 18 章值一致（3271/512² seed 7 等）；⑦ 回归：i6-worldgen 金值不变 | 任一：需要改 `GenParams` 输出/`GEN_VERSION`；或发现漏字段无法在不改生成器的前提下补齐；或 P0 使 i6 收口顺延 >1 周 → 冻结 P0，退回 INBOX 重议 |
| **P1** | ① P0 稳定 ≥1 个里程碑；② E4 `rulepack-smoke`：6–8 个规则包各 2,000 tick 冒烟通过、未知 key/冲突报错、同 seed 不同包 `data_hash` 不同且地形 `gen_content_hash` 相同；③ E3 `genesis-prewarm`：100 年 @1024² ≤5 s `[目标]` 且 GV 失败率 ≤10%（否则只留 0 年）；④ `validate_seed`/`complete_defaults` 属性测试：任何 `complete_defaults` 输出过 `validate_seed`；⑤ 缺 Mod → 缺失清单 + 显式重算新 `WorldId`；⑥ R0 v0.4 获批（§6.3）；⑦ 不新增存档段/`SystemId`/crate；⑧ 本地库 100 张卡载入 ≤100 ms、坏文件隔离；护照不改 `world_hash` | 任一：规则包合并与 23 章 `Hash/Publish` 口径冲突且无法会签；Genesis 100 年 >15 s 或失败率 >25%；缺 Mod 路径出现静默替换；R0 v0.4 被拒且无替代（则 P1 降级为“仅 P0 + 模板文件”，不做规则包/Genesis）→ 停止 P1 |
| **P2** | ① P1 稳定 ≥1 个里程碑；② E5 `llm-seedtranslate-mock`：30 条语料全过、ID ⊆ 候选集、失败回退、重放一致、断网模板可用；③ E2 `seed-search-bench`：平均尝试 ≤2、1024² 8T 单次 ≤2 s（否则 K=0 或砍）；④ E6 `attestation-replay`：同卡同日志 `world_hash` 一致、篡改可定位、跨版本明确“不可验证”；⑤ 每项默认关/独立开关、可单独关闭；⑥ 无新 crate/新段/新 `SystemId` | 任一：LLM 输出需要自动新建内容/规则；搜索平均尝试 >4 或 1024² 单次 >5 s；回执跨版本误报“已验证”；每日种子无法固定 `gen_version`；→ 只保留模板/本地派生，砍该项 |

### 5.2 Kill criteria（任一触发即停止/回退对应特性）

| # | 指标/事件 | 门槛 | 未过处置 |
|---:|---|---|---|
| K1 | 确定性回归 | 同卡同 `gen_version` 同 `hash_impl` 两跑 `gen_content_hash` 不一致；或种子文档改动导致 i6-worldgen 金值变化 | 立即回退；不得合入；提 P0 bug |
| K2 | 热路径污染 | `wb_sim` 单步新增 >0 ms 或 `alloc_per_step` 由 0 变非 0；tick 内新增任何种子解析/校验 | 移到加载期/无头；否则砍掉该特性 |
| K3 | 静默 bump | 为种子卡功能改 17 步/`GenParams` 输出而 bump `GEN_VERSION` 且未重录金值 | 阻断合入；走 R0/03 变更流程 |
| K4 | 漏字段 | 任一影响 `gen_content_hash` 的输入不在卡上（如 `tuning` 非默认、`enable_prewarm` 漏） | 补齐字段；禁止上线“部分可复现”卡 |
| K5 | canonical 漂移 | Rust 与脚本/另一工具对同一文档产出不同 `doc_hash`；或浮点文本化进入 canonical | 固化 canonical 规范与单一实现；禁止内联浮点 |
| K6 | 短码失真 | `wb2f` 长度 >512 字符且无“改用文件”提示；或截断/篡改不能定位；或 `wb2s` 无预设时联网 | 降级为“仅文件分享”；`wb2s` 报错并提示 `wb2f`/文件 |
| K7 | 哈希误杀 | 旧卡因 `gen_version`/`hash_impl` 合法升级被判“无效/拒绝打开” | 必须“提示 + 三选一”，不得拒绝；修测试 |
| K8 | 规则包失衡 | 任一规则包 2,000 tick 冒烟失败（GV 失败、人口/粮食崩溃、预算超） | 移出首发包；只保留审过的 6–8 个 |
| K9 | Genesis 超时 | 100 年 @1024² >15 s，或 GV 失败率 >25%，或 UI 无进度/不可取消 | 只留 0 年；200–500 年不开；等 22 章优化 |
| K10 | LLM 越界 | 输出出现候选集外 ID、自动新建内容/规则、`--no-llm` 下联网、跳过校验写世界 | 立即回退该路径；默认关；重写夹具 |
| K11 | 范围蔓延 | 任一阶段把 C 在线平台/画廊 UI/编辑器/Remix/搜索塞进 P0/P1 | 主进程否决；写回 INBOX |
| K12 | 契约冲突 | 需要新存档段/新 `SystemId`/新 crate/改 `world_hash` 预映像/运行中切规则包 | 停止并走 R0 变更；不得绕过 |
| K13 | 文件安全 | 外部 `.wbseed` 可触发 OOM/超长解析/路径穿越/生成耗时 >60 s（2048²/500 年） | 解析前限长（≤64 KiB）、字段白名单、预算上限、坏文件隔离 |
| K14 | 排期冲突 | I-07 使 i6 收口/核心闭环/`BUD-GEN` 优化顺延 >1 周 | I-07 冻结/让路，核心优先 |

### 5.3 重访信号（触发重新评估，不自动立项）

- `GEN_VERSION` 稳定（≥1 个发布里程碑不再 bump）且 blake3 接入、金值重录完成 → 可把 `gen_content_hash` 从“可选展示”升为“同版本强校验”，并启用 `SeedAttestation`；
- `BUD-GEN` 达标（1024² 1T ≤300 ms / 8T ≤100 ms）→ 可重评 `search_seed`（默认 K 从 0 调到 1–2）；
- 22 章 Genesis 实测 100/200/500 年可接受 → 开放 200–500 年与槽 16 登记；
- 11 章 UI 与 25 章缩略图管线就绪 → 重评画廊/表单/每日入口；
- 产品确定有在线排行/挑战赛 → 重评 C 路线与 `SeedAttestation` 的服务端权威版本；
- 用户/Mod 作者提出 ≥5 个“规则包/Genesis 模板无法表达”的真实用例 → 重评 `rules.overrides` 或脚本化扩展（仍须走 I-01/I-03 边界）；
- I-06 P1 分支落地 → 重评“世界护照血统/分支分享”是否统一引用 `WorldSeedDoc`。

---

## 6. 对主进程的裁决建议

### 6.1 建议裁决措辞（可直接写入 `verdict.md`）

> **建议裁决：I-07 采纳 B 分阶段（P0 / P1 / P2），延后 C 与次生概念，驳回脚本化种子 DSL 与 LLM 裁决世界。**
>
> - **P0（采纳，R0 v0.3.1 内，零契约改动）**：`wb_world::gen::SeedShare` 升 schema 2，成为**完整生成参数卡**——字段含 `gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, tuning_profile, enable_prewarm, enable_sites, gen_content_hash?, hash_impl`；canonical RON 文件 `.wbseed` + `doc_hash`；`wb1` 只读兼容并升级；`wb_headless seed show/check` 只读子命令；4 张内置预设卡（「初火界」1024²/3271、教学 512²/7、空白、压力）；`reject_attempt`/`gen_t`/`data_hash` 不入卡；`gen_content_hash` 仅同 `gen_version`+同 `hash_impl` 比对、不硬拒绝；不做短码/本地库/UI/LLM。成本 1.5–2.5 人周 `[估算]`。
> - **P1（条件立项，需 R0 v0.4 小幅增量）**：`WorldSeedDoc` 引用信封（`meta/terrain/content/rules/lore/start/source`，L4 `wb_headless`/`wb_app` 拥有）＋`validate_seed`/`complete_defaults` 闭集校验＋`RulePack` 6–8 个（`wb_data` 内容，2000 tick 冒烟）＋`GenesisSpec`（`prewarm_years∈{0,100}`、权重/起点/时代；默认 0；100 年须 E3 通过）＋`content.pins: Vec<ModPin>`（缺料清单 + 显式重算新 `WorldId`）＋`wb_headless seed check --content`＋本地种子库目录/索引＋只读世界护照（段 1 meta）；短码 `wb2f/wb2s` 作 P1 可选子项；不做种子内 `rules.overrides`、不做运行中规则切换。成本 5–8 人周＋1–2 人日契约 `[估算]`。开工前置：E1/E4 通过、E3 对 100 年通过、R0 v0.4 获批、独立排期。
> - **P2（延后、默认关、逐项 go/no-go）**：D-lite 一句话生成（`SeedIntent` 闭集槽位 + 模板先行 + `wb_narrative` 的 `SeedTranslate`/岗位 4 扩展，双闸、`--no-llm`、`effects_enabled=false`、录制回放）；每日种子本地派生（显式日期 + `gen_version`）；`SeedAttestation`（复用 I-06/12 回放校验，文案“可复现声明、非防作弊”、仅同构建/同平台）；`search_seed`（默认 K=0，仅显式按钮）；Remix；高度图/块蓝图来源打包；画廊缩略图/表单 UI。成本 8–14 人周 `[估算]`（可拆项，D-lite 3–5）。
> - **延后**：C 在线种子库/榜单/云护照/账号/Workshop 分发/服务端权威挑战；跨构建回执；内容包内联第三方资产。
> - **驳回**：种子内表达式/脚本 DSL；LLM 直接决定地形/规则/事件并跳过校验、每 tick 调用 LLM、LLM 当导演/裁决者；短码当唯一权威；`world_hash` 入卡硬校验或作为生成输入；第二套 Mod 管理器/第二套存档格式/新存档段/新 `SystemId`/新 crate；规则包运行中切换；通用 CSP/生成器插件；WFC。
> - **R0 v0.4：需要，但仅 P1 需要，且为小幅增量**（无 major、无新段号、无新 `SystemId`、无新 crate；P0 不需要 v0.4，只需 INBOX 澄清 `GenTuning` 归档口径与 `gen_content_hash` 术语）。

### 6.2 落点章与回填要点（03 / 16 / 18 / 23 / 24 / 26 / 27，附 12 / 21 / 22 / 13 / 14 / 11 / 01 / 02）

| 章 | 回填内容（只用文字、类型与约束，不写运行时实现） | 依据 |
|---|---|---|
| **03 世界生成与地形** | §7.6 扩写：`SeedShare` schema 2（`SeedShareV2` 字段表与 canonical RON 规则；`wb1` 只读升级；`doc_hash`）；明确 `reject_attempt`/`gen_t`/`data_hash` 不入卡；`gen_content_hash` 更名/加注；`tuning_profile` 命名档（`GenTuning::DEFAULT` 为 `"default"`）；`enable_prewarm`/`enable_sites` 入卡；`wb_headless seed show/check` 为只读工具；`SeedShare` 仍只投影地形，`WorldSeedDoc` 由 L4 编排引用 | 草案 03 §1.2/§7.6/§10 D-03-11；`game/wb_world/src/gen/mod.rs`；§1.5 |
| **16 里程碑路线图** | 在 I6 之后加 I6 后续小项“种子卡 P0（0.5 里程碑内，不新增 crate）”；P1 列入 1.0 后/高级模式；P2 列“可选项、默认关”；与 16 章 M/C/A/V 编号映射按 T-24 口径，不新增里程碑编号 | 16 章；`impl_tasks.csv`；I-06 verdict 分期先例 |
| **18 启动提示词 / 新手** | 预设卡与 18 章对齐：`初火界`（1024²/3271/`core_default`/`stone_age`/`presim_ticks=800`/`spin_up_cycles=150`）、教学 512²/7、空白/压力；`ONB-T20` 扩展为“从预设卡加载两次 `gen_content_hash` 一致”；把 `CONTENT_ONBOARDING_TUTORIAL.md:819` 的“种子分享 UI”标为“P2 可选、P0 仅无头校验”，不做首小时 UI 负担 | `CONTENT_ONBOARDING_TUTORIAL.md:142-151/785/819`；T-25 |
| **23 多人联机与 Mod** | 写死：`content.pins` 直接复用 `ModPin`；缺 Mod 不得静默替换（草案 23:660）；规则包作为普通内容文件走 overlay 五阶段与 `Hash/Publish`；`data_hash`/`content_hash` 握手口径不变；种子卡不替代 Mod 清单；`display_only` 规则沿用；`RulePackId` 若入内容需登记稳定 ID 与 `schema_version` | 草案 23 §3/§6.1；〔R0:C-03/SAVE-04/17/19〕 |
| **24 LLM 叙述层** | 若 P2 启用：`SeedTranslate`（或岗位 4 `LoreRewrite` 的 `task_name="lore.seed_translate.v1"`）；只输出 `SeedIntent` 闭集槽位；输入 ≤200 字玩家文本只进风格槽位（双 System `INV-24-07`）；输出经 `validate_seed`、重试 ≤2、永久回退模板；`effects_enabled=false`、双闸、`--no-llm`、录制进段 22/外部文件；不新增“开局世界”专用运行时岗位类别；不承诺跨模型一致 | 草案 24 §1/§3/§5；M-08-5；I-05 verdict C |
| **26 Demo 与逻辑验证用例** | 新增 `SD-T01…SD-T14`（登记到 14/26 的旁支族，不改 `R-01…R-25` 编号）：`SD-T01` 文档/`wb1` 升级/短码 round-trip；`SD-T02` 同卡同版本两跑 `gen_content_hash` 一致（L1）；`SD-T03` 未知字段/越界/非法 ID/互斥 → 诊断含字段路径；`SD-T04` 补全/搜索确定性；`SD-T05` 缺 Mod/内容不匹配 → 缺失清单（复用 `content_mismatch_rejected` 语义）；`SD-T06` `gen_version`/`hash_impl` 不符 → 提示不静默重算；`SD-T07` schema 迁移 golden；`SD-T08` LLM mock 经校验、失败回退（P2）；`SD-T09` 规则包改 `data_hash`、同 seed 地形 `gen_content_hash` 不变；`SD-T10` `GenesisSpec` 过 GV-01…10 且确定性（0 年零事件）；`SD-T11` 回执重放 `world_hash` 一致、篡改可定位；`SD-T12` 高度图/块表来源往返 `gen_content_hash` 一致；`SD-T13` 预设卡金值与 2,000 tick 冒烟；`SD-T14` 每日种子同日期同结果；另加 `wb_headless seed show/check` 的 CLI 用例与“旧卡提示三选一”用例 | 26 §1.1/§4；14 §2.3；I-06 回填先例 |
| **27 术语表与决策索引** | 登记术语：`WorldSeedDoc`（`.wbseed`）、`SeedShare v2`（`wb1` 兼容）、`doc_hash`、`tuning_profile`、`RulePack`、`GenesisSpec`、`WorldPassport`、`SeedLibrary`、`SeedAttestation`、`SeedIntent`、`SeedTranslate`、`gen_content_hash`（与 `data_hash`/`world_hash` 区分）；登记 Q-07-01…Q-07-12 的处置与 I-07 采纳台账 | 27 章；探索 §5 |
| 附：12 确定性存档与重放 | `gen_meta` 可选字段 `rule_pack_id`/`genesis_spec_hash`/`seed_schema`（入 `data_hash`，旧档缺省空）；段 1 meta `passport`/`branch` 约定（不入 `world_hash`、入 `file_hash`）；`SeedAttestation` 复用回放校验与 `GATE-15`；`external_inputs` 段 22 用于 LLM 翻译录制 | 〔R0:C-03/SAVE-01/18/22〕；〔R0:C-04/GATE-15〕 |
| 附：21 天气灾害与神话神力 | `WorldRules` 开关清单与 `RulePack` 映射（`power_cost_mode`/`pressure_field`/`volcano_winter`/`natural_dooms` 等）；`RulePack` 只组合已注册 key，不新造规则；规则包 2,000 tick 冒烟与平衡门控 | 草案 21:722/1110 |
| 附：22 宏观历史与涌现叙事 | `GenesisSpec` 字段（`prewarm_years∈{0,100}`、`origin_myth`、`race_weights`/`faith_weights` 归一化 Q12、`era_start`）；事件仍由 Genesis 引擎模拟、不得写死；`origin_myth` 只读不反推规则；槽 16 `GEN_HISTORY` 登记（R0 v0.4） | 草案 22 §7；`CONTENT_WORLD_LORE:199/288`；O-22-01 |
| 附：13 性能 / 14 测试 / 11 UI / 01 需求 / 02 架构 | 13：不新增 `SystemId`、不占 8 阶段预算；搜索/Genesis 预演归 `BUD-GEN`/开局等待，列 `bench_seed_validate`/`bench_seed_search`/`bench_genesis_prewarm`；14：`T-SD-*` 测试族与门禁；11：P2 的表单/画廊/护照 UI 规范，不新做编辑器；01：把“种子分享与挑战”MAY 收窄为“预设卡 + 本地分享（P0/P1）/挑战（P2 可选）”；02：依赖表注记 `wb_headless` 承担 seed 子命令、不新增 crate | R0 `BUD-GEN`/`CRATE-14`；草案 01:160 |

### 6.3 是否需要 R0 v0.4：需要（仅 P1，小幅增量，无 major）

**结论**：**P0 可在 R0 v0.3.1 内完成**（只需在 INBOX 澄清 `GenTuning` 归档口径与 `gen_content_hash` 术语，`wb_world`/`wb_headless` 内部实现）；**P1 开工前需要 R0 v0.4**；P2 不新增契约（复用 24 章 `LlmTaskKind`/段 22 与 I-06 回放）。v0.4 不需要 major、不新增 `SystemId`、不新增 crate、不新增存档段。建议变更清单：

| # | 行号/目标 | 变更（提议） | 影响章 | 备注 |
|---:|---|---|---|---|
| C1 | `C-03/SAVE-18` 18D `gen_meta` | 增可选字段 `rule_pack_id: Option<RulePackId>`、`genesis_spec_hash: Option<[u8;32]>`、`seed_schema: u16`（均入 `data_hash`；缺省空/0，旧档兼容）；`tuning_profile_id`/`tuning_profile_hash` 也在此或由 `data_hash` 覆盖（二选一，由 03/12 会签） | 03/12/21/22 | 不新增段；`gen_meta` 已在 v0.3.1 T-12 登记 |
| C2 | `C-02/HASH-01` 槽位表 | 把槽 16 命名 `GEN_HISTORY`（公式沿用 `derive_seed(world_seed, WORLDGEN, 16, Tick(0), GEN_STAGE_SALT)`；16–31 其余仍预留）；关闭 `O-22-01` | 22/03/12 | 默认 `prewarm_years=0` 不使用 |
| C3 | `C-03/TYPE-36`（新增，TYPE-35 已被 `Price(i64)` 占用） | 若主进程同意登记：`WorldSeedDoc`（纯类型，L4 拥有）或仅登记 `RulePackId`/`PresetId`/`GenesisSpecId` 稳定 ID 类型；若 P1 先走 L4，则 TYPE-36 可延到 P2 编辑器时再登记 | 03/21/22/23 | 不新增 crate；`wb_api` 不依赖领域 crate |
| C4 | `C-03/SAVE-01` meta JSON 约定 | 段 1 可选 `meta` JSON 增 `passport` 对象 schema（`world_name, seed, gen_version, data_hash, gen_content_hash, rule_pack_id, genesis_spec_hash, pins, created_at_local`；**不进 `world_hash`，进 `file_hash`**）；不新增段 | 12/18/23 | 与 I-06 `BranchMeta` 共用 `meta` 对象 |
| C5 | `C-02/SYS-0001` / 03 术语注记 | 明确 `WorldHeader.content_hash` 为“生成输出指纹”，R2 文档改称 `gen_content_hash`（不改值/金值）；`WorldHeader.data_hash` 为“生成参数/内容哈希”，与 `SAVE-04 data_hash` 的关系加注；种子卡不出现两个裸 `content_hash` | 03/12/23/27 | 纯文档/加注，不改字段 |
| C6 | `C-03/CRATE-14` + `C-04/GATE-15` | `wb_headless` 职责注记扩展：`seed show/check`（P0）、`seed check --content`/`seed list/card`（P1）、`seed translate`（P2 可选）；`GATE-15` 不强制扩，如扩则增 `seed_doc_roundtrip`/`seed_content_mismatch_rejected` 用例 | 03/14/26 | 无新 crate；若主进程认为 `GATE-15` 不扩，则用例放 14 章 `T-SD-*` |

**不建议放进 v0.4 的**：新存档段（如 `seed_meta` 段 23）；新 `SystemId`；新 crate；`world_hash` 预映像改动；把 `WorldSeedDoc` 放进 `wb_sim` 依赖；`RulePack` 运行中切换字段；`content_hash` 硬拒绝语义；性能预算数字改动。

### 6.4 原型与实验计划

| 编号 | 原型/实验 | 内容 | 门槛 | 期 |
|---|---|---|---|---|
| **E1** | `prototype/seed-doc`（std-only Rust 或脚本级，1–2 天） | 把 `SeedShareV2`/`WorldSeedDoc` 的 canonical RON、`doc_hash`、`wb1` 升级、`validate_seed` 闭集诊断、`wb2f/wb2s` 短码往返做成可跑夹具；用 20 组夹具（合法/越界/互斥/旧 `wb1`/缺字段/未知字段/篡改短码/`tuning_profile` 未知/`gen_content_hash` 不匹配）＋属性测试；可对照 `game/crates/wb_world/src/gen/mod.rs` 的 `GenParams` 字段做映射断言 | 100% round-trip；诊断均带字段路径；`wb1` 全部可升级；不引入新依赖；文档 ≤8 KiB；`wb2f` 长度分布实测记录 | P0 前置 |
| **E2** | `seed-search-bench`（基于 `wb_world::gen`，2–3 天） | `search_seed(intent, K)` 在 512²/1024² 各 50 组意图上统计平均尝试次数、P50/P95 耗时、失败率；含故意冲突意图 | 平均尝试 ≤2；1024² 8T 单次搜索 ≤2 s；否则 K=0 并降级为“提示换 seed” | P2 前置 |
| **E3** | `genesis-prewarm-bench`（2–3 天，待 22 章 Genesis 实现） | 测 100/200/500 年 @1024²/2048² 墙钟、GV 失败率、重试分布；验证 `prewarm_years=0` 零事件、初始状态与无模板一致 | 100 年 @1024² ≤5 s `[目标]` 且失败率 ≤10%；200–500 年记录不承诺 | P1 前置（100 年） |
| **E4** | `rulepack-smoke`（2–3 天，基于 `wb_data`/`wb_mod`） | 6–8 个 `RulePack` 内容文件 + 校验（未知 key/值域/冲突/依赖）+ 固定种子 2,000 tick 冒烟 + `data_hash` 差异/地形 `gen_content_hash` 相同断言 + 缺 Mod 报告 | 全部包冒烟通过；未知 key 报错；`content_mismatch_rejected` 语义复用 | P1 前置 |
| **E5** | `llm-seedtranslate-mock`（1–2 天，离线） | 30 条中文语料 + 离线 mock 响应（合法/非法 ID/越界/空/超时/注入）；`translate_template` 与 `translate_mock` 两条路径；`validate_seed` + 重试 ≤2 + 回退断言；录制键/重放一致 | schema 合法；ID ⊆ 候选集；断网模板可用；回退记录 `fallback_used`；不接真实模型也能验证边界 | P2 前置 |
| **E6** | `attestation-replay`（1–2 天，复用 `wb_headless replay`/12 章） | `Attestation` RON + `replay --verify --attestation`：同卡同日志 `world_hash` 一致；篡改任一命令 → 首个分歧 tick；跨 `gen_version`/缺 Mod → 明确“不可验证” | 一致/定位/拒绝三路径全过；回执不入 `world_hash` | P2 前置 |
| **E7** | `seed-library`（1–2 天） | 100 张卡目录 + `index.ron` + `wb_headless seed list/card`；坏文件隔离；缩略图占位（可选） | 载入 ≤100 ms `[目标]`；索引 ≤64 KiB；坏文件不崩；摘要与 `wb_headless` 统计一致 | P1 子项 |

> 说明：E1 可在 P0 开工前由原型子进程独立完成，不改 `game/` 代码；E2–E7 均需在对应实现（`wb_world::gen`、`wb_data`/`wb_mod`、22 章 Genesis、`wb_narrative`、`wb_headless replay`）可用后跑。所有实测数字标 `【原型实测·开发机】` 并登记 `evidence-ledger`（EV-P 待分配），未登记前不引用为验收阈值。

### 6.5 若采纳应写入的硬约束（15 条）

1. **种子文档是数据不是脚本**：纯 RON 闭集数据，无表达式/代码/`impl`；遵守 I-01 裁决 B 与草案 23:449。
2. **权威是 canonical 文档 + `doc_hash`**：短码/文本只是信封；任何解析结果必须回到 `WorldSeedDoc` 并过 `validate_seed`。
3. **生成器唯一**：种子只打包 `GenParams`/`GenSource`；不插入 17 步、不新增随机槽、不改 `GEN_VERSION` 语义。
4. **字段完整**：所有影响 `gen_content_hash` 的输入（含 `enable_prewarm`、`tuning_profile`）必须入卡；不允许内联任意 `GenTuning` 浮点；`reject_attempt`/`gen_t`/`data_hash` 不入卡。
5. **`content_hash` 纪律**：`gen_content_hash` 仅在同 `gen_version`+同 `hash_impl` 下比对；不匹配只提示，不静默重算、不硬拒绝（1.0 前）。
6. **不碰内核**：不新增 crate/`SystemId`/存档段；`wb_world` 不依赖 `wb_mod`/`wb_save`/`wb_sim`；`wb_sim` 不依赖种子/叙事；全部在加载期/开局前/无头。
7. **哈希三分**：`gen_content_hash`（生成输出指纹）/`data_hash`（内容/参数最终态）/`world_hash`（事实）；派生展示字段（护照/画廊/回执/摘要）不入 `world_hash`。
8. **引用信封**：`content.pins` 复用 `ModPin`；`RulePack`/`GenesisSpec`/`Preset` 是 `wb_data` 内容文件，种子只存 ID；P1 不允许 `rules.overrides`；运行中不可切换规则包。
9. **缺料不静默**：缺 Mod/内容 ID/规则包 → 明确清单 + 三选一（启用/禁用/按当前内容重算新 `WorldId`），不得默认替换。
10. **Genesis 只给权重与起点**：不写死事件/王朝/神话应验；`origin_myth` 只读不反推规则；`prewarm_years` 默认 0，P1 仅 0/100 年；100 年须 E3 门控。
11. **LLM 只翻译**：只输出 `SeedIntent` 闭集槽位；不新建内容/规则；经 `validate_seed`、重试 ≤2、模板兜底；默认关、双闸、`--no-llm`、`effects_enabled=false`、双 System、录制回放；不承诺跨模型一致。
12. **离线优先**：无服务器/账号依赖；`--no-llm` 零网络；种子库/回执本地可用；任何“在线”功能（C）延后。
13. **安全与上限**：外部文档解析前限长（≤64 KiB）、字段白名单、`deny_unknown_fields`、`size`/`prewarm_years`/搜索 K 上限、坏文件隔离、拒绝原因可读。
14. **测试门禁**：`SD-T01…SD-T14` 登记 14/26；`SD-T02` 确定性 L1；`SD-T09` 规则包 `data_hash` 变化且地形 `gen_content_hash` 不变；`passport_not_in_world_hash`；`seed_content_mismatch_rejected`。
15. **契约流程**：任何字段/类型/术语变更走 INBOX `[CONTRACT-CHANGE]`；P0 不依赖 R0 v0.4；P1 的 C1–C6 经 03/12/21/22/23/24 会签；不绕过 R0 直接改内核。

### 6.6 与其它 Idea / 章节的边界

- **I-01（脚本/可编程 API）**：I-07 不提供任何脚本能力；种子是闭集数据；I-01 的重访条件（DSL 无法表达的真实用例 ≥5 个 + 原型 + 排期）不因 I-07 改变。
- **I-02（极小决策模型）**：`tuning_profile` 只引用离线调参固化后的命名档（I-02 B0 的 `weights.ron` 思想）；种子不携带权重/模型；模型推理不参与种子解析。
- **I-03（内容 API）**：所有 `RaceId/FaithId/MythId/RulePackId/PresetId/ModId` 必须来自 `wb_data` 稳定 ID 与闭集；诊断复用 `ContentDiagnostic`；规则包/预设/种子卡纳入 I-03 P1 的“生成派生物/JSON Schema”；不新建包管理器；P3 可视化编辑器仍后置。
- **I-05（活世界导演）**：`GenesisSpec` 与 `origin_myths.ron`/`story_patterns.ron` 衔接；画廊摘要可消费 Director 只读输出；LLM 说书人（C，P2 默认关）与 `SeedTranslate` 是两个任务、共享 24 章边界；I-05 不因 I-07 新增 `SystemId`。
- **I-06（时间机器）**：I-06 延后的 TM-10“世界名片与分享码”与 TM-15“Remix”统一引用 I-07 的 `WorldSeedDoc` 格式，不另立格式；I-06 只保留“回执/分支血统/回放导出”；`SeedAttestation` 复用 I-06 P0 回放与 12 章回放校验；分支血统（`parent_world_id/parent_tick`）与护照共用段 1 meta 展示，不入 `world_hash`。
- **I-04（多尺度）**：4096² 不纳入 I-07 卡（`size` 仅 512/1024/2048）；若未来开 4096²，走 R0 变更并重录金值。

### 6.7 对主进程的后续动作建议（子进程不越权修改）

1. 产出 `synthesis/ideas/I-07-world-seed-dsl/verdict.md`（按 §6.1 措辞），更新 `synthesis/ideas/IDEAS_REGISTRY.md` 的 I-07 状态与 `workspace/state/ideas.json`；按主进程规范写入 `.agents/notes/`（implemented/proposed 视主进程规范）。
2. 在 `INBOX.md` 追加 I-07 裁决摘要、Q-07-01 术语裁决请求（`gen_content_hash` 加注/改名）、`GenTuning` 归档口径请求，以及 §6.3 的 `[CONTRACT-CHANGE]` 六条（R0 v0.4 候选），由 03/12/21/22/23/24/26 会签。
3. 把 §6.2 的回填要点分发给 R2/后续章作者（03/16/18/23/24/26/27，附 12/21/22/13/14/11/01/02）；`evidence-ledger.md` 预留 E1–E7 的 EV-P 号段（未登记前不引数）。
4. 登记原型任务书 E1（`prototype/seed-doc`）为 P0 前置候选；在 i6 收口后插入 P0 小项（不新增 crate）；P1 待 E3/E4 与 R0 v0.4 后立项；P2 各项独立任务书。
5. 与 18 章 owner 对齐「初火界」预设卡字段（`presim_ticks=800`、`spin_up_cycles=150`、`pack_id`、`start_era`）与 `ONB-T20` 的“从卡加载两次一致”口径；与 25/11 章对齐“P2 画廊缩略图复用截图管线”。

---

## 7. 反对意见保留（Red Team 备忘录）

> 即使主进程采纳 §6.1，以下反对意见与隐忧继续保留，作为复盘与回退依据；每条给出“何时重评”。

1. **需求是假设**：没有任何玩家数据证明“世界配方卡/每日种子/种子库”会被高频使用；若 P0/P1 落地后使用率低，P1 的 5–8 人周与 P2 的 8–14 人周就是沉没成本。→ 重评：P0 后 3 个月走查/（可选、经用户同意的）遥测。
2. **`content_hash` 的“炸卡”风险仍在**：本辩论把 `gen_content_hash` 降级为可选展示，但只要 UI 展示“同卡校验失败”字样，玩家仍会理解为“卡坏了”；`GEN_VERSION=2` 与 `Hasher256→blake3` 的两次切换会让所有 1.0 前导出的卡显示“旧版”。→ 重评：blake3 接入并重录金值后；届时 P2 的 `SeedAttestation` 才可启用硬校验。
3. **`tuning_profile` 是新的内容治理面**：命名档定义在 `wb_data`，但“谁可以新增档、档之间如何兼容、Mod 能否追加档”尚未在 I-03 讨论；若 Mod 追加 `high_detail` 档，种子卡引用它时缺料如何处理？→ 重评：I-03 P1 内容治理与 23 章 overlay 会签时。
4. **规则包平衡是内容黑洞**：6–8 个包 × 2,000 tick 冒烟只是下限；真实平衡（经济/人口/灾害/信仰）需要长跑与调参，探索估 2–3 人周很可能不够；若做不好，“永冬群岛”“无神时代”会变成“不好玩开关”。→ 重评：E4 结果与 26 章长跑数据。
5. **Genesis 预演可能不可用**：若 100 年 @1024² 实测远超 5 s 或 GV 失败率高，P1 的 `lore` 子块就只剩 `origin_myth`/权重（无“往事”），I-07 的“历史模板”卖点大幅缩水。→ 重评：E3 出数。
6. **`wb_headless gen/replay` 尚未实现**：26 章仍 `[未运行]`；P0 的 `seed check` 若想“本地按同参数重生成验证 `gen_content_hash`”，需要 `gen` 子命令或直接调用 `wb_world::gen`；若 `gen` 迟迟不落，`seed check` 只能做 schema 校验、不能验哈希。→ 重评：I4/I6 无头子命令落地时。
7. **`gen_meta` 在实现里还没落盘**：R0 SAVE-18 写了 `gen_meta`，但当前 `wb_save` 未见实现；P1 依赖的 `rule_pack_id`/`genesis_spec_hash` 字段在实现落地前只是契约纸面。→ 重评：wb_save 登记 18D `gen_meta` 时。
8. **短码体验可能不及预期**：`wb2f` 200–600 字符对聊天/直播口播仍长；`wb2s` 依赖本地已有预设；玩家可能仍选择“截图分享参数”。→ 重评：E1 实测长度分布 + P1 可用性走查。
9. **Mod 钉选两难未解**：精确 `content_hash` 会过期，软引用会漂移；本辩论选“精确 + 显式重算”，但这要求玩家理解“新 `WorldId`”，教育成本可能高于预期。→ 重评：P1 可用性测试与 23 章 Mod 生态实际更新频率。
10. **回执的“虚假信任”风险**：即使文案写“非防作弊”，社区仍可能把 `SeedAttestation` 当“已验证”；跨构建失败会被误读为“作弊”。→ 重评：若产品真要做挑战赛，需服务端重算或明确不做“已验证”徽章。
11. **每日种子的版本与运营**：`GEN_VERSION`/内容更新会使旧日卡失效；无运营时每日卡会断更。→ 重评：P2 立项前确认是否有 7–14 张手工卡与更新节奏。
12. **LLM 模板覆盖率的乐观估计**：中文口语的多样性（“像北欧神话但更冷”“别太离谱”“要能种田”）可能超出关键词表；模板路径体验差会让“一句话生成”名不副实。→ 重评：E5 语料实测与用户走查。
13. **范围蔓延惯性**：15 个概念天然勾连（卡→短码→种子库→每日→回执→护照→Remix→编辑器→LLM），每加一个都“只差一点”；I-01/I-02/I-03/I-05/I-06 先例虽在，但 I-07 与 7 章交叉、概念数最多。→ 重评：每次 INBOX 新需求。
14. **v0.4 会签排队**：I-06 的 v0.4 提案（`base_state_hash`/`BranchMeta`/NWRP 头）与本辩论的 C1–C6 都要走 R0 v0.4；一次装太多会拖慢核验，且 `gen_meta` 字段/术语改名涉及 03/12/21/22/23/24 六 owner。→ 重评：主进程排 v0.4 批次时；必要时把 C1–C2（P1 必需）与 C3–C6（可延）拆两批。
15. **测试与维护税**：`SD-T01…SD-T14`、7 个原型/实验、四轴兼容矩阵、规则包冒烟、Genesis 门控——长期维护成本可能被低估；尤其 `wb2` 双轨与 `wb1` 兼容要长期保留。→ 重评：每里程碑复盘。
16. **若主进程只想要“最小代价的最大卖点”**：建议只做 P0（1.5–2.5 人周）＋P1 的“本地预设卡 + `validate_seed` + 缺料清单”（不做规则包/Genesis/种子库），可把 P1 压到 2–3 人周；代价是“世界配方”只剩地形+内容钉选，规则包/历史模板的玩法变体延后——这是产品取舍，保留为备选方案 B-lite。

---

## 8. 证据锚点索引（精选）

### 8.1 本项目文件

| 锚点 | 用途 |
|---|---|
| `synthesis/ideas/I-07-world-seed-dsl/exploration.md` §0–§7（尤其 §0.1–§0.4、§1 WS-01…15、§2.1–§2.6、§3、§4、§5 Q-07-01…12、§6 辩题 1–12） | 本辩论全部“探索 §x.y”引用 |
| `web_refs/idea-07/SOURCES.md`（27 个快照） | 外部概念/机制锚点（Wikipedia『Procedural generation』『Minecraft』『Dwarf Fortress』『RimWorld』『Spore』『No Man's Sky』『Terraria』『Caves of Qud』『Cataclysm: DDDA』『Wave function collapse』；DF Wiki『World generation』『Advanced world generation』；RimWorld Wiki『Scenario』；Terraria Wiki『Secret world seeds』；Factorio Wiki『Map generator』；outlines README） |
| `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1：`C-02/SYS-0001`（行 195）、`C-02/HASH-01`（行 436-456）、`C-03/CRATE-01..14`（行 468-483）、`C-03/TYPE-02/16/18/35`（行 471/544/546/572）、`C-03/SAVE-01/04/05/17/18/19/22`（行 597-618）、`C-03/NET-01`（行 492-501）、`C-04/BUD-GEN`（行 709）、`C-04/GATE-11/15`（行 755/759）、`R0-OPEN-07`（行 939）、§5.3 变更流程 | 冻结约束、段表、哈希口径、预算与门禁 |
| `synthesis/blueprint/SHARED_CONTEXT.md` §9–§14（M-01…M-11；尤其 M-08-2、M-08-5、T-12、T-25、T-30） | 主进程裁决与边界 |
| `synthesis/blueprint/prototype-results-worldgen.md` §2/§2.1/§4 | 生成耗时、超预算 1.76×/2.34×、金值示例、降本方向 |
| 草案 03 §1.2（`GenParams`/`WorldHeader`，行 30-125）、§3.1–3.4（行 297-387）、§4.14（行 790-819）、§7.6（行 1046-1088）、§10 D-03-06/11/12（行 1140-1146）、§12 T-WG-02/03/33/34/35（行 1157-1181） | `SeedShare`、`WorldHeader`、`GEN_VERSION`、`reject_attempt`、`GenSource`、金值/往返测试 |
| 草案 18 §2.1–2.2（`CONTENT_ONBOARDING_TUTORIAL.md:142-151/785/819`） | 预设与种子纪律、`ONB-T20`、种子分享 UI 开放问题 |
| 草案 21:722/1110、§7；草案 22 §7.1–7.2（行 886-931）；草案 23:449/634-638/660/949/959；草案 24:7/18-45/50-77；草案 26:272/396/398 | `WorldRules`/Genesis/`ModPin`/`content_hash`/LLM 边界/测试命令 |
| `CONTENT_WORLD_LORE.md:14/199/273/288/308/850/980/1094` | 12 种族/12 信仰/14 神祇/7 时代、起源神话与命名基计数出入、传说不赋规则 |
| `synthesis/ideas/{I-01,I-02,I-03,I-05,I-06}/verdict.md` | 先例：数据 DSL/不建 `wb_script`；B0 调参；内容 API 分阶段；I-05 导演/LLM 说书人；I-06 分享码/Remix 延后、需 R0 v0.4 |
| `game/crates/wb_world/src/gen/mod.rs:207-345`、`gen/rng.rs:36`、`gen/hash.rs:4-9`、`gen/params.rs:272+`、`game/crates/wb_core/src/hash.rs:9-10/113-118`、`game/crates/wb_headless/src/cli.rs:605/668`、`workspace/state/impl_tasks.csv` | 实现现状：`GenParams`/`GenTuning`/`WorldHeader`/`GEN_VERSION=2`/草案哈希/`wb_headless` 子命令/i6-worldgen 已合并 |
| `prototype/seed-doc/`（建议新建；尚不存在） | E1 原型位置；不修改 `prototype/worldgen-bench/` |

### 8.2 外部来源（均 2026-12-17 抓取，快照在 `web_refs/idea-07/`）

- Wikipedia「Procedural generation」（`wiki-procedural-generation.html`）：`map seed` 是短数字/文本串；同种子同内容便于分享。
- Wikipedia「Minecraft」（`wiki-minecraft.html`）：程序化生成与 Random-Seed speedrun（背景）。
- Wikipedia「Dwarf Fortress」（`wiki-dwarf-fortress.html`）、DF Wiki「World generation」（`dfwiki-world-gen.html`）：基础参数、seeded 分形、生成 seed 写入 gamelog、不合格世界拒绝重试。
- DF Wiki「Advanced world generation」（`dfwiki-advanced-world-gen.html`）：`world_gen.txt` 可复制粘贴分享、4 个 seed、End Year、拒绝参数、缺 token 用默认。
- Wikipedia「RimWorld」（`wiki-rimworld.html`）、RimWorld Wiki「Scenario system / Scenario editor」（`rimwiki-scenario.html`、`rimwiki-scenario-editor.html`）：起始状况、永久地图条件、禁用/创建事件、起始科技、保存/编辑/随机化 seed、Workshop 按钮。
- Wikipedia「Terraria」（`wiki-terraria.html`）、Terraria Wiki「Secret world seeds」（`terraria-secret-seeds.html`）：特殊种子改变机制而非只改地形、可组合、需标识符解锁。
- Factorio Wiki「Map generator」（`factorio-map-generator.html`）：预设、手动设置、Map exchange string `>>>eNp…` 分享整份生成设置、seed 是随机起点。
- Wikipedia「Spore (2008 video game)」（`wiki-spore.html`）：Sporepedia 自动上传/下载、异步分享。
- Wikipedia「No Man's Sky」（`wiki-no-mans-sky.html`）：程序化宇宙/分享背景（glyph 页面 403，未作细节锚点）。
- Wikipedia「Caves of Qud」（`wiki-caves-of-qud.html`）、「Cataclysm: Dark Days Ahead」（`wiki-cataclysm-dda.html`）：部分预生成+部分程序化；开局前以不同设置与 mods 生成世界再选 scenario（背景）。
- Wikipedia「Model synthesis / Wave function collapse」（`wiki-wave-function-collapse.html`、`wiki-wfc-algorithm.html`）：约束求解式生成家族（仅旁证；I-07 不引入 WFC）。
- `outlines-readme.md`：结构化/约束解码（LLM 输出受 schema 约束的旁证）。
- 未取得（记录尝试）：`minecraft.wiki/w/Seed_(level_generation)`（403）、Fandom `nomanssky.fandom.com/wiki/Glyph` 与 `worldbox.fandom.com`（403）、`wiki.factorio.com/index.php?title=Map_exchange_string`（404）、Wikipedia『Songs of Syx』（404）、`wiki-minecraft-seed.html`（404）、`wiki-special-seeds.html`（404）。

