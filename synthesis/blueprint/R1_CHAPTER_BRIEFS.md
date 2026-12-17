# 蓝图融合 R1 逐章任务书总集（R1_CHAPTER_BRIEFS）

> **文档性质**：R1「初融」波次的逐章施工任务书总集，可整份下发，也可把 §2 的每张任务卡原样拆成 28 份子进程任务书。**本文件不改蓝图正文**。
> **历史文档提示（2026-12-18，patrol-f r1）**：本文件为 R1 派发时快照（v1.0，2026-12-17），仅作历史任务书保留；19/20 章已按 M-13/R2I-0158 平铺改名为 `19-元素与网格物理.md`、`20-内容数据大全-生物图鉴与交互规则.md`（下列 63–64/372/381 已同步为现行文件名），新子进程请以盘上实际文件名与 `CONTRACTS-R0.md` v0.3.2 为准。
> **适用目标**：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 19 份现有草案（00–18）与 9 份新增章节（19–27）。
> **版本**：v1.0（2026-12-17）。**作者**：R1 任务书撰写子进程。**读者**：主进程（§1、§3、§4、§5）与 R1 章节子进程（§1 + 自己那一张任务卡 + §2.0 速查表）。
> **依据**：`synthesis/blueprint/00-baseline-review.md`（下称 [基线]）、`synthesis/CONFLICT_ADJUDICATION.md`（[裁决]）、`synthesis/blueprint/SHARED_CONTEXT.md`（[共享]）、`synthesis/blueprint/INBOX.md`（[INBOX]）、`synthesis/TERMINOLOGY_GLOSSARY.md`（[术语]）、`synthesis/CONFLICT_PRESCAN.md`（[预扫]）、`synthesis/MASTER_OUTLINE.md`（[大纲]）、7 份 `synthesis/blueprint/research-*.md` 与 4 份 `ext-research-*.md`、`art-baseline-research.md`、`workspace/state/blueprint.json`、`prototype/sim-core/results/run{1,2}.txt`、草案 19 份。

---

## 0. 速览

- R1 目标文件共 **28 份**：19 份现有草案（文件名保持不变）+ 9 份新增（19–27，文件名见 §1.3）。
- 现状：43 个项目已有 `SUMMARY.md`/`ESSENCE.md`/`READING_LOG.md`/`APPENDIX.md`/`EXTRA_INDEX.md`；20 个专题中 **03、06 已完成**，01/04/07/10/12 有初稿文件但状态仍是 dispatched，其余尚未落盘；`prototype/sim-core/results/run1.txt`、`run2.txt` 有实测，`prototype/render-demo/results/` 为空，`synthesis/blueprint/prototype-results.md` 尚未产出；`evidence-ledger.md`、`DECISIONS-BASELINE.md`、`CHANGES-R1.md`、`iteration-log.md` 尚未建档（见 §5 提醒 1–4）。
- 融合顺序一句话：**先修矛盾（C-xx）→ 再补缺口（GAP-xx）→ 后吸调研（研究稿/专题/项目证据）→ 最后统一登记（00 与 27）**。
- 规则一句话：**每一行都可以改；每一次改都要有理由、有来源、有记录；旧决策不删除，只标注被推翻及原因**。

---

## 1. R1 总则

### 1.1 输入速查与缩写

| 缩写 | 文件 |
|---|---|
| [基线] | `synthesis/blueprint/00-baseline-review.md`（§2 逐份评估、§3.2 冲突表、§4 GAP 表、§5 映射、§6 规范、§7 风险与开放问题） |
| [裁决] / [共享] / [INBOX] | `synthesis/CONFLICT_ADJUDICATION.md` / `SHARED_CONTEXT.md` / `INBOX.md`（末尾 50 行必读） |
| [术语] / [预扫] / [大纲] | `synthesis/TERMINOLOGY_GLOSSARY.md`（T01–T158、K1/K2） / `synthesis/CONFLICT_PRESCAN.md` / `synthesis/MASTER_OUTLINE.md` |
| R-WG | `synthesis/blueprint/research-worldgen-climate-gridphysics.md`（03/04/19 章） |
| R-HL | `synthesis/blueprint/research-humans-labor-civ-economy.md`（06/07/08 章） |
| R-CR | `synthesis/blueprint/research-content-creature-rules.md`（20 章及 04/05 章） |
| R-WX | `synthesis/blueprint/research-weather-disaster-powers.md`（21 章及 03/04/05 章） |
| R-SA | `synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（02/05/09/13/14 章） |
| R-MM | `synthesis/blueprint/research-multiplayer-mod-llm.md`（23/24 章及 12/02 章） |
| R-PL | `synthesis/blueprint/research-prior-lessons.md`（00/13/14/15/16 章） |
| ART-B | `synthesis/blueprint/art-baseline-research.md`（10/11/25 章） |
| X-SF / X-RA / X-AT / X-WS | `ext-research-sim-foundations.md` / `ext-research-rendering-animation.md` / `ext-research-art-tools-assets.md` / `ext-research-worldsim-projects.md` |
| 专题 | `synthesis/themes/NN-<slug>.md` 与同名 `.appendix.md`；先查 `synthesis/themes/EXTRA_INDEX.md` |
| 项目证据 | `reports/<id>/`（先读 `ESSENCE.md`、`SUMMARY.md`、`EXTRA_INDEX.md`；必要时读 `REPORT.md` 指定节与 `DEEP_DIVE_*.md`、`APPENDIX.md`） |
| 原型结果 | `prototype/sim-core/results/run1.txt`、`run2.txt`；`prototype/render-demo/` 仅有源码规格，`prototype-results.md` 未产出 |

**降级读法（专题未完成时强制）**：专题 status=done → 直接引用专题；专题有初稿文件但 status=dispatched → 可引用但标 `[专题初稿·待复核]`；专题文件不存在 → 用对应 `research-*.md` 的指定节 + `reports/<id>/ESSENCE.md`/`SUMMARY.md`，涉及具体参数/机制必须回读 `REPORT.md` 或 `DEEP_DIVE_*.md` 的对应节并标锚点；仅从 `SUMMARY.md` 得到的只能写方向性结论，标 `[摘要级·待复核]`。

### 1.2 R1 融合工作流（子进程按此执行）

1. **开工三读**：[共享] 全文、[INBOX] 末尾 50 行、自己那一章的任务卡 + [基线] §2 中对应行。
2. **读目标章现行草案全文**（不许只读标题）；记下现有铁律/常量/编号/数据结构名与测试编号，后续保留可复用的部分。
3. **按任务卡「必读输入」优先级读证据**：研究稿对应节 → 专题对应节 → 若干项目 `ESSENCE.md`/`SUMMARY.md` → 必要时 1–3 份项目 `REPORT.md`/`DEEP_DIVE` 节。**禁止通读全部 43 份报告**。
4. **先钉契约**：若你的章是某字段/枚举/表的 owner，先按 §1.7 裁决与 [基线] §6.1 写 `0. 一句话结论与范围` 与登记表；若你只是引用方，必须引用 owner 章（写 `见 NN 章 §x`），不得复制定义。
5. **改稿顺序**：先修严重冲突（C-xx）→ 再补 GAP → 再吸收调研（A 档直接改写条款；B 档增补小节；C 档只在「调研依据」列一行）→ 最后补四节与开放问题。
6. **写骨架再回填**：先写头信息块与统一骨架的节标题，落盘主文件；超出主文件容量的长证据表、长清单、RON 样例、测试矩阵放同目录 `<NN>-<slug>.fusion-notes.md`，主文件用链接引用并在回执报告。中间稿可放 `synthesis/blueprint/parts/r1-<NN>/`（若该目录未获授权，则直接写主文件骨架后分段覆盖同一文件）。
7. **三件套记录**：每处实质修改写清「改了什么（到小节/条款）/ 为什么（`[依据: …]` 锚点 + C/GAP）/ 被否方案是什么（最强论据 + 重访触发条件，写进本章 `## 决策记录`）」。
8. **数字与证据戳**：每个新增/改动的数字、阈值、预算、常量必须带六档证据戳（§1.6）与行内锚点；推不出出处的写 `[本稿推断，待验证]`。
9. **自检 10 项**（§1.11）通过后写回执；不通过继续改，不得提前收尾。
10. **收尾**：只提交目标文件（+ 可选 fusion-notes）；跨章问题写进回执 `open=`，必须让别人处理的追加到 [INBOX] 末尾（仅追加）。

### 1.3 输出位置与文件命名

- **19 份现有草案**：直接修改 `从零开始的全新worldbox文档大全（也是最初的草案）/` 下同名文件，**不得改名**（注意 `05-生物与神话生物AI.md` 中间无空格；其余以目录实际文件名为准）。
- **9 份新增章节**（以 `workspace/state/blueprint.json` 的 `planned_new_chapters` 为准，文件名照抄）：

| 编号 | 文件名 | 主题 |
|---|---|---|
| 19 | `19-元素与网格物理.md` | 稀疏元素层、粗格空气/热场、相变与反应、桥接 |
| 20 | `20-内容数据大全-生物图鉴与交互规则.md` | CreatureDef 分类学、Schema、规则 DSL、交互矩阵、148 候选清单、三层门禁 |
| 21 | `21-天气灾害与神话神力.md` | 13 种天气、灾害 FSM、41 项神力、信仰与神话、末日 |
| 22 | `22-宏观历史与涌现叙事.md` | 事件史、编年史、观察者投影、故事筛选（自建）、因果链 |
| 23 | `23-多人联机与Mod架构.md` | 主机排序确定性锁步（P2）、校验与重连、RON overlay、脚本与钩子 |
| 24 | `24-LLM叙述层可选架构.md` | 可选 crate、提案→裁决→落档、录制回放、test_mode、预算熔断 |
| 25 | `25-美术素材规格与像素动画管线.md` | 素材规格、动画默认表、过渡帧、许可、量产管线、验收指标 |
| 26 | `26-Demo与逻辑验证用例集.md` | demo 剧本 V0–V4、用例总索引、基准/截图矩阵、CI 入口 |
| 27 | `27-术语表与决策记录索引.md` | 术语总表（T01–T158 存续）、决策库 D-xx、C/GAP/建议 ID 台账 |

- **允许写的其他文件**：同目录 `<NN>-<slug>.fusion-notes.md`（本任务书授权）；[INBOX] 末尾追加；若任务书明确授权，可写 `synthesis/blueprint/notes/implemented/architecture/2026-12-17-r1-ch<NN>-<slug>.md` 并用 `AGENT_NOTE_ROOT=synthesis/blueprint/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 双校验（默认由主进程在合入时从章内 `## 决策记录` 摘取生成，子进程不写）。**不得**改其他草案章节、`synthesis/` 其他文件、`reports/`、`repos/`、`web_refs/`、`00-baseline-review.md`、[裁决]、[共享]、[术语]、EXTRA_INDEX。

### 1.4 可选实验分支流程

主进程可为任一章建本地分支/工作树 `exp/r1-<slug>`（或 `exp/r1-<NN>`）并通知子进程工作目录。在分支模式下：子进程**只**写草案目标文件与同目录 `<NN>-<slug>.fusion-notes.md`；不 commit、不 merge、不 rebase、不删分支、不碰其他章；回执里给 `branch=exp/r1-<slug>`。主进程审查 diff 后合并或丢弃；丢弃时把该章结论与失败原因记入 [INBOX] 或章内决策记录。未启用分支时按 1.3 直接改草案。

### 1.5 无上限原则

- 本任务书给出的字数下限、条目数、用例数、候选生物数**都是最低要求，不是上限**；上不封顶。
- 允许拆出任意多份 `*.fusion-notes.md`（长表、长清单、RON 样例、证据锚点表、备选方案对比），但必须在主文件「调研依据」节列出链接并登记到回执与章内目录。
- 不设经验/精华/测试条数上限；值得记录的公式、反例、参数、外部资料都要落盘。
- 唯一保持简洁的是回执（≤350 字）。**不灌水**：每一节至少落到「数据结构 / 伪代码 / 参数表 / 测试用例 / 证据戳」之一，不写泛泛而谈的教科书段落或 README 复述。

### 1.6 证据规则（DR-04、DR-07）与数字戳（强制）

- **行内锚点格式**：`[依据: 项目-id §节 | 专题 TNN | 前作 文件:行 | 研究稿 R-XX §节 | 推断]`。禁止只写「据调研」「据某项目」。引用前用 `ls`/`grep` 核对文件与行号真实存在。
- **证据等级（DR-07）**：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断；闭源游戏（WorldBox 等）只写「公开声称 / 第三方观察」，不得写「其内部实现是……」；`[摘要]` 级结论只能支撑方向性表述，机制/参数须回读 `REPORT.md`/`ESSENCE.md`/专题或降级 `[待验证]`。
- **六档数字状态戳（DR-04，强制）**：

| 戳 | 何时用 | 示例 |
|---|---|---|
| 【前作实测·现行】 | 引 `E:/worldbox` 现行构建且可复核的实测数字 | seed 135 三图期末 224/146/174 人（以 `verification.md` 为准） |
| 【旧构建】 | 引前作旧版/旧规则数字，只作历史参照 | V1 面积配额乡民、旧火种规则数字 |
| 【推算】 | 由公式/参数推导、未实测 | 按 1024²×16 B 推得 16 MiB |
| 【代码事实】 | 直接来自源码/配置/工件 | 某枚举 43 项、某默认值 0.02 |
| 【复盘记录·待复现】 | 来自复盘/审查记录但缺最小复现 | 15 号中「复盘记录」条目 |
| 【未找到依据】 | 查无实据；不得当事实写入正文，只能列开放问题或删除 | 「9600 万」等 |

- **原型数字（DR-06）**：引用 `prototype/` 实测（如 sim-core 的 CA/寻路/存档/调度结果）一律标 `【代码事实】` + `[原型未迁移]`，并写清 fixture、编译配置（release, lto=thin, codegen-units=1）、主机（CPU 型号/线程数）、与蓝图层面的差异；`prototype-results.md` 正式产出后由主进程统一升级戳记。未运行的模拟结果一律 `[未运行]`，不得写成已通过。
- **新数字规则**：必须带六档戳 + 锚点；无出处的写 `[本稿推断，待验证]` 并进 `## 开放问题`；数字台账 `synthesis/blueprint/evidence-ledger.md`（主进程建 EV-xx）由 13/14/15 引用，不在正文重复造账。
- **历史决策保留**：被推翻的旧条款不删除——改删除线或移入 `## 决策记录` 的「被否方案」，写清推翻依据；版本递增（00 的变更记录由主进程维护）。

### 1.7 裁决遵守（强制）

以下裁决**已生效**，与本任务书冲突时以裁决原文为准；不同意时正文仍按裁决写，在 `## 决策记录` 写「反对意见 + 依据」，回执 `open=` 上报，不得两边都不改或另起一套定义。

- **A-01 每格 16 B 热层注册表**：热层 = `biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + state u8 + flags u8` = 16 B/格（1024²=16 MiB、2048²=64 MiB）；`state`（位 0–1 火、位 2–3 冰、位 4–7 演替阶段）为火/冰唯一权威，`flags` 移除火/冰位；`grazed/recover` 入暖层（稀疏/每块侧表，`recover` 最大 20 季度）；`shadow` 派生不入热层；删 `river_flow`（由 `flow_dir` + `RiverClass` 表达）；`rsv → state`；`settlement_owner`/`dist` 入领土稀疏层；新增每格字段必须先改注册表与 `size_of::<CellFields>()` 断言。04 章旧「+4 B 合计 16 B」写法为错误，须改。
- **A-02 元素网格物理为稀疏覆盖层**：主世界不做全图像素落沙与瓦片级气压；第 19 章用稀疏元素覆盖层（4 B/格、仅活跃 32×32 块 = 4 KiB/块，1024² 全活跃最坏 4 MiB、典型 <0.2 MiB），不占热层；火/水以 04 章 `Burns`/`water` 为权威；元素层只经 `HeatSources`/`water`/`Burns` 三个受控接口交互；crate 归 `wb_world::elem`；独立存档分区；GPU 仅视觉层，不做权威 CA。
- **A-03 尺度换算**：1 格=4 m、10 tick/s 下「每 tick 扩散一格」= 40 m/s；任何瓦片级 CA/流体/火/植被扩散规则必须写概率门或冷却 `p = v(m/s) / 40`（水 2 m/s→1/20、熔岩 0.5 m/s→1/80、烟 3 m/s→1/13）；04 章火蔓延 `p=0.08·fuel^1.5·wind_f·…`（顺风上限约 0.24/tick ≈ 9.6 m/s）为范本；「每 tick 移动一格」必须附换算依据。
- **DR-01…DR-08**：双层编号（`L-xx` 根因层 + `L01–L36` 规则层）；唯一数字来源 `evidence-ledger.md`（13/14 前作基线只用 V2 20,000 步 EV-05，bench 以 `E:/worldbox/docs/bench.md` 那套为唯一历史参照）；15 号授权修订（L37–L40、复盘记录状态，保留原编号与证据戳）；六档数字戳入 00 证据等级；常量沿用 `1 格=4 米`、`10 tick/s=1×`、`400 tick=1 年`、`DAY_TICKS=240`、对照种子 135/136/3271（仅复现命名，不作验收阈值），**不沿用** 5 万–20 万抽象乡民、`MAX_TOWNS=48`、6 texel/格纹理、16×16 营地锁区；研究/原型迁移门（DR-06）；证据等级（DR-07）；旧脚本只进 `tools/legacy/` 或 `docs/evidence/legacy/`（DR-08）。
- **专题 06 上报 C-01…C-04**：AI 分层（可见个体 ≤约 2,000 = 效用/权重 + 纯数据 Job + 阶段枚举 + 按 JobKind 分桶 driver + 声明式预留；宏观/离屏 = 注册式人生事件或 JSON 事件；HTN 仅少量关键个体，4 ms 队列/≤128 配额；行为树只做局部动作序列壳；**GOAP 零实现、JPS 零实现**不得写成某项目已有实现）；术语纠偏（思考树 = 只读选择器；行为树 = 局部动作序列；KeeperRL `ByCollective` = 固定优先级瀑布；Context Steering = 局部避障 ≠ 影响图；影响图保持低置信设计建议）；LOD 档位/update_rate 由逻辑规则固定或随存档保存，**不得由渲染相机决定**（否 `06-rim-rs` 相机 LOD），错峰用派生种子 + 累计 dt/`discrete_chance`；I-01 脚本五条硬约束（只扩展四类：条件纯函数/权重数据/事务 Effect 回调/元数据注册；每 tick 热路径不调脚本；不改世界不持实体引用；只读快照 + 派生 RNG + 限时限调用沙箱 + 降级；VM 选型只做离线评估）。LLM 同理：提案 + 候选集约束 + 规则裁决 + 模板 fallback + 落档。
- **基线 C-01…C-27 的建议裁决**（[基线] §3.2）：未在 [裁决] 中被覆盖的仍按建议执行（尤其 C-04 领土两层语义、C-05 `where_`/`presence`、C-07 类型只在 owner 章定义、C-08 `SystemId` 全大写总表由 `wb_core::sys` 登记、C-09 `stream(seed,sys,entity,tick,salt_tag)` 内部局部计数、C-11 分频注册表唯一来源 13 章、C-12 08 补税率/国库/稳定度/信仰而非 11 删字段、C-13 图层总表、C-14 `Location::Consumed`、C-15 统一 `DeathCause` 与 `kill` 唯一入口、C-16 性能预算总表唯一来源 13 章、C-17 LOD 阈值以 10 章为准、C-18 不做 3D 几何/深度图但允许 2D 法线光照、视差、体积光、C-19 抽象乡民仅压力档且可确定性展开、C-20 撤销统一到 12 章内容寻址页历史、C-21 生境计数与调色板去重、C-22 地精不在 05、C-23 `ops` 窗口化入档、C-25 双密度登记、C-26 存档段按字段登记簿、C-27 并发上限以 00 为准）。
- **尚在「待裁决队列」的议题**（ECS 细节、AI 选型、确定性 A/B、联机、LLM、Mod 脚本、寻路、世界生成、性能预算）：按 [共享] §1 已锁定方向与 R-WG/R-SA/R-MM 的建议写，文内标 `[待裁决]` 并列入开放问题；**确定性按案 A 基线写**（同构建×同平台×同线程×同 data_hash 逐字节一致，跨平台逻辑一致；f32 只走唯一白名单，裁决只许整数/定点/查表；生成期承诺用哈希值噪声 + 固定 LUT；全定点化为 M13 备选）。

### 1.8 统一骨架（28 份全部采用）与保留常量

所有章统一骨架（节名固定，便于脚本校验；编号可微调）：

```text
# NN 章节标题
> 文档版本: v0.x（R1 初融） | 最近修订: 2026-12-17 R1 | 主责: R1-CH<NN> | 上游: <NN…> | 下游: <NN…>
## 0. 一句话结论与范围            （≤8 行；保留原引言并标修订日期）
## 1..N 正文                      （保留原编号与「读完必须能回答」，可增删小节；条款尾附锚点与证据戳）
## N+1 调研依据                   （表：项目/专题 | 结论 | 落点本节 | 证据等级；列 fusion-notes 链接）
## N+2 决策记录                   （D-NN | 决定 | 被否方案及最强论据 | 重访触发条件 | 来源）
## N+3 验收与测试                 （新增/修改的 MUST 验收、测试 ID、性能/内容门槛）
## N+4 开放问题                   （[待验证]、[推断]、[待裁决]、需实验/联网核实项，各带 owner 与验证方式）
## 读完必须能回答                  （保留，可追加）
```

- **保留**：十条铁律（编号与语义不动，可在 00 加子条）；`1 格=4 米`、`10 tick/s`、`400 tick/年`、`DAY_TICKS=240`、默认 1024²、对照种子 135/136/3271；既有 W/P/H/C/E/U/S 需求编号与 L01–L36、T01–T14、L01–L12 编号（被推翻的加删除线或移入被否方案）。
- **正在落地的横向约定**（R-WG §1、R-SA §1、R-HL §1.3）：整数 Q12 尺度、类型只在登记簿/owner 章定义、分频注册表、每格字段注册表、`SystemId` 总表、性能预算总表、只读快照与命令通道；任何新名字先查 [术语] T 编号与 K2 禁混用词对。

### 1.9 新增章节（19–27）的硬要求

每份新章除统一骨架外必须包含：`目标/非目标`（含不做什么）、Rust 结构体/枚举草案、至少 1 段 RON schema 样例、关键伪代码/公式、参数表（名称/类型/默认值/范围/来源戳）、确定性与分频/预算、存档段与 `world_hash` 覆盖、接口契约（字段/枚举/事件/文件路径）、测试（三组测试 + 不变量 + 基准 + 回归种子）、与相邻章引用关系、开放问题。禁止把新章写成资料综述：每节必须落到可施工对象。新章的 GAP 认领见 §2.0 矩阵，不得静默丢 GAP。

### 1.10 与 EXTRA_INDEX / INBOX 协作

- 先读 `synthesis/themes/EXTRA_INDEX.md` 发现专题附录（当前有条目：专题 01 附录、专题 01/03 笔记等）；先读 `reports/<id>/EXTRA_INDEX.md` 发现 DEEP_DIVE/PART 清单。
- [INBOX] 只追加、不重写、不删他人条目；格式：`## [YYYY-MM-DDTHH:MM] from=<task 名> type=<correction|finding|question|conflict|decision-request>` + 摘要/证据/影响范围/建议。默认跨章问题写进回执 `open=`，由主进程代录，减少并发追加冲突；只有发现「会影响其他子进程的纠错/裁决请求」才直接追加。
- 新增的 `*.fusion-notes.md`、以及你认为应进索引的额外文件，只在回执与主文件「调研依据」中登记，由主进程统一写入草案目录的 `EXTRA_INDEX.md`；**子进程不改 EXTRA_INDEX**。

### 1.11 自检 10 项与回执

自检：① 头信息块 5 行齐全；② 四节齐全；③ 每条 C/GAP 有处置或「不做 + 理由」；④ 每个新数字有六档戳 + 锚点，无 `【未找到依据】` 当事实；⑤ 锚点抽检 ≥10 条均能定位；⑥ 字段/枚举/常量只在 owner 章定义一次，其余引用；⑦ 每条新增条款落到数据结构/伪代码/参数/测试至少一项；⑧ 每条 MUST 有测试 ID/验收方式；⑨ 旧决策保留、改名全章搜索替换；⑩ 字数达到本章下限（不含 fusion-notes）。

回执（最后一条消息，≤350 字 / ≤15 行）：

```text
[R1] doc=<NN> status=done | words=<中文字数> | added=<n sections> | conflicts_resolved=<C-xx…>
gaps_touched=<GAP-xx…> | refs=<k> | notes=<fusion-notes 文件名或 none> | branch=<若用分支> | verify=ok | open=<n>
open: 1) … 2) …
```

---

## 2. 逐章任务书

### 2.0 速查表与 GAP 认领矩阵

**字数下限**：重要章 6000–8000、标准章 4000–5500、轻章 1500–3500；均为下限，上不封顶。

| 章 | 基线评级 | 波次 | 下限 | 必改 C | 主 GAP | 核心 owner 对象 |
|---|---|---|---:|---|---|---|
| 00 | 保留+修订 | 4 | 5000 | C-05/08/13/16/18/21/25/27 | 01/02/03/23 | 铁律、七张唯一来源表、文档地图 |
| 01 | 保留+修订 | 1 | 4000 | C-16/18/19 | 02/18/01 | 需求编号、X 系列、MUST 验收 |
| 02 | 保留+修订 | 1 | 5000 | C-01/02/06/07/24 | 04 | crate 表、类型登记簿、SystemId 总表 |
| 03 | 需大改 | 2 | 6500 | C-01/03/07/21/25 | 11 | `Chunk`/字段注册表、生成管线 |
| 04 | 需大改 | 2 | 6500 | C-01/02/03/11/15 | 02/12/13 | 气候/水文消费、火、物种账本 |
| 05 | 保留+修订 | 2 | 6000 | C-02/07/10/15 | 05/08/02/04 | `Fauna`/`MythState`、`CreatureDef` 消费 |
| 06 | 保留+修订 | 2 | 5500 | C-05/10/14/15 | 06/10/20 | `PersonId`/`Roster`/`Where`/需求尺度 |
| 07 | 保留 | 2 | 5000 | C-07/14/23 | 04/09 | `Location`/`Receipt`/Job 状态机 |
| 08 | 需大改 | 2 | 7000 | C-01/04/12/13/15 | 06/07/10/20 | 市场/财政/王朝/文化/领土稀疏层 |
| 09 | 保留 | 2 | 4000 | C-06/07 | 09/13 | `PassGrid`/`Reach`/`Wake`/路径调度 |
| 10 | 需大改 | 2 | 6000 | C-17/21/25 | 14/17 | 渲染管线、LOD 阈值、ART 规格消费 |
| 11 | 保留+修订 | 2 | 4000 | C-12/13/20/24 | 14/12 | 面板字段、图层总表、图标/撤销 |
| 12 | 保留+修订 | 1 | 5500 | C-02/08/09/20/23/26 | 19 | 存档段、`world_hash`、确定性白名单 |
| 13 | 保留+修订 | 1 | 5000 | C-11/16/17/19 | 13 | 性能预算总表、分频注册表、积分 |
| 14 | 保留+修订 | 3 | 5000 | C-15/19 | 15/18 | 测试编号、回归基线、demo 剧本 |
| 15 | 保留+修订 | 1 | 8000 | C-18/19 | 01/22 | L01–L36、L37+、反例规则 |
| 16 | 需大改 | 3 | 5000 | C-16/22/27 | 03/14/18 | 里程碑 M/C/A/V、退出与回退 |
| 17 | 需重写 | 1 | 3500 | C-24 | 21/01 | 三层证据索引 |
| 18 | 需重写 | 4 | 2000 | C-27 | 21 | 启动提示词占位与 R4 清单 |
| 19 | 新增 | 3 | 6000 | A-01/02/03 | 12 | 稀疏元素层、`ElemChunk`、桥接 |
| 20 | 新增 | 3 | 8000 | C-07/A-03 | 02/04/05/15 | `CreatureDef`、`RuleDef`、交互矩阵 |
| 21 | 新增 | 3 | 6500 | A-03/C-15 | 12/05/06 | `WeatherState`、`Hazard`、`PowerOp`、信仰 |
| 22 | 新增 | 4 | 5000 | — | 20 | `EventLog`、编年史、故事筛选 |
| 23 | 新增 | 3 | 5500 | C-06/C-08 | 24/04 | `Command`、Mod overlay、钩子 H01–H19 |
| 24 | 新增 | 4 | 4500 | — | 16 | `NarrativeLog`、提案/录制/回放 |
| 25 | 新增 | 3 | 6000 | C-17/C-21 | 14/17 | 素材规格、动画表、许可、量产管线 |
| 26 | 新增 | 4 | 5500 | — | 18/15 | 用例总索引、demo V0–V4、基准/截图 |
| 27 | 新增 | 4 | 4500 | — | 01/23/22 | 术语总表、D-xx、C/GAP/建议 ID 台账 |

**GAP 认领矩阵（每项至少一个主责 + 一个验收落点）**：GAP-01→17/27/00/各章「调研依据」；GAP-02→01/04/05/20；GAP-03→16；GAP-04→02/20/23；GAP-05→05/20/21；GAP-06→06/08/21/22；GAP-07→08；GAP-08→05；GAP-09→09；GAP-10→06（健康/身体/疾病节）+ 08（战争节）+ 26（用例）；GAP-11→03 §7（地图工具/编辑器导入导出接口）+ 26；GAP-12→21/04；GAP-13→13/04；GAP-14→10/11/25；GAP-15→14/20/26；GAP-16→24；GAP-17→10/25；GAP-18→16/14/26；GAP-19→12；GAP-20→22；GAP-21→17/18；GAP-22→15/27；GAP-23→00/27；GAP-24→23。

### 2.1 00-总纲要（保留+修订｜波次 4，最后改｜下限 5000 字）

- **文件**：`00-总纲要.md`（158 行 / 3,274 字）。**必改**：C-05、C-08、C-13、C-16、C-18、C-21、C-25、C-27；GAP-01、02、03、23。
- **必读**：[基线] §2.1 行 00、§3.2、§4.2 GAP-01/02/03/23、§6.1/§6.4；R-PL §6.2；R-WG §1；R-SA §0/§1；R-HL §1.3；R-CR §6.1；[裁决] 全文；[术语] K1/K2；[大纲] 二/四/五节；专题 04/05/12/20（若落盘）。**优先读**：R-PL §6.2、R-WG §1、R-SA §1.1–1.5、[裁决] A-01…A-03/DR-04/DR-05。
- **必须吸收**：① 00 是唯一最高指引，需版本号/变更记录/owner 表/修订流程（GAP-23）；② 七张唯一来源表：每格字段注册表（A-01）、`SystemId` 总表（C-08）、类型登记簿（C-07）、性能预算总表（C-16，唯一来源 13 章）、分频注册表（C-11，唯一来源 13 章）、内容规模与预算表（GAP-02）、证据六档与数字戳（DR-04）；③ 确定性口径写死（C-02：同构建同平台同线程 + data_hash 逐字节一致，跨平台逻辑一致；整数裁决 + 浮点白名单）；④ `Where/Presence` 统一由 06 定义（C-05）；⑤ 图层/列表/双密度/并发上限（C-13/25/27）；⑥ 铁律 2/5/7/9 补子条（抽象乡民仅压力档、确定性 A/B、RON 数据驱动与校验、守恒外能池）；⑦ 文档地图纳入 19–27 与 `synthesis/` 证据库入口；⑧ 「不做 3D 几何/深度图，但允许 2D 法线光照、视差、体积光」（C-18）；⑨ `M0–M9 + C1–C6 + A1–A3 + V0–V4` 里程碑概览（16 章详述）。
- **结构与验收**：保留 §0–§7 并扩至 §10：§0 结论与范围 → §1 十条铁律（+子条）→ §2 常量表 + 七张表索引（详细表放本章或 27/13，只一处定义）→ §3 文档地图（19+9+证据库+专题/分册入口）→ §4 技术决策摘要 → §5 里程碑概览 → §6 工作方式 → §7 术语表（≥40–80 条，指向 27）→ §8 文档 owner 与修订流程 → §9 变更记录（版本/日期/摘要/依据 C/GAP/D-ID/受影响文档/子进程）→ §10 读完必须能回答。验收：脚本能按 00 §2.1 接口对照表校验其它章声明；变更记录至少一行 `v0.3-R1`（由主进程最终合并后填）。
- **接口契约**：00 §2.1 跨文档接口表必须覆盖 `Where/Presence`、`Chunk`/`CellFields`、`SystemId`、`Phase`、`Event`/`EventKind`、`Command`/`CommandKind`、`DeathCause`、`Location`、`Layer` 清单、周期表、性能预算表指针、文件路径约定。所有章引 00 的条款写 `见 00 §x`。
- **禁止**：不抄各章细节（只留铁律/常量/接口/地图/里程碑概览/工作方式/术语/变更）；不改铁律编号与常量数值；不另造第二套预算/字段表；不在 00 未定稿前改 19–27 的具体内容（00 最后改）。

### 2.2 01-需求与约束（保留+修订｜波次 1｜下限 4000 字）

- **文件**：`01-需求与约束.md`（128 行 / 2,095 字）。**必改**：C-16、C-18、C-19；GAP-02、GAP-18、GAP-01、GAP-12（天气/神话作为需求）。
- **必读**：R-CR §0/§6.1/§6.3；R-HL §0.2/§8.1；R-MM §0/§2.1/§4.1；R-WX §0/§1.4/§4.2；X-WS §0；ART-B §0/§5；R-PL §6.4；[基线] §2.1 行 01、§4.2 GAP-02/18；[共享] §1；专题 20（或 R-PL §5.1）。
- **必须吸收**：① 新增 `X` 系列需求：X1 物种 300–500（首批 40→120→300+）、X2 规则 2 万–5 万条可求值、X3 神话/传说 12–20、X4 文化/宗教/语言/王朝、X5 市场/财政、X6 画面标杆（HD 观感，16 px 基线不默认 2×）、X7 demo 验证、X8 联机/Mod/LLM 为 SHOULD/可选（不进 MUST）；② 性能分档 512²/1024²/2048² 与内容档 C0/C1/C2，数值引用 13 章唯一预算表（C-16）；③ 「抽象乡民」仅压力档且默认玩法与人数面板只认具名个体（C-19）；④ WON'T 改写：不做 3D 几何/深度图，但 2D 法线光照/视差/体积光属 2D 范畴（C-18）；⑤ 「demo 验证」写成可验收定义：`wb_headless scenario` 输出 trace + 指标 JSON + 固定截图（GAP-18）；⑥ 每条 MUST 带「验收方式 + 归属里程碑 + 测试 ID」；⑦ 内容可扩展性验收：新增 1 个物种/规则/建筑的改动文件数与耗时上限。
- **结构与验收**：保留 W/P/H/C/E/U/S 编号并逐条补「验收方式/里程碑/测试 ID」列；新增 §X 内容规模与可扩展性；新增 §性能分档（引用 13）；新增 §demo 定义与三轮验证纪律（R1 初审→R2 交叉→R3 验证）；新增四节。验收：脚本可统计「MUST 无验收」= 0。
- **接口契约**：需求编号 `W/P/H/C/E/U/S/X` 全项目唯一；X 系列状态（首批/目标/上限）与 04/05/20 物种表、16 里程碑对应。
- **禁止**：不把联机/LLM 写成 MUST；不删除原需求编号；不复制 13 章预算数字；不把「星之海级画质」写成「照搬商业素材」。

### 2.3 02-技术栈与架构（保留+修订｜波次 1｜下限 5000 字）

- **文件**：`02-技术栈与架构.md`（271 行 / 2,094 字）。**必改**：C-01、C-02、C-06、C-07、C-24；GAP-04。
- **必读**：R-SA §1、§2、§7.1；X-SF §1–§3、§12；X-RA §1、§3、§9；R-MM §5.2；R-WG §1.1；[裁决] A-01/A-02/C-01…C-04；[基线] §2.1 行 02、§3.2 C-01/02/06/07/24；专题 03/04/06（03/06 done，04 初稿）；项目 06-rim-rs（`DEEP_DIVE_thinktrees_jobs_bevy.md`）、02-gaia-maker、01-ashfolk。
- **必须吸收**：① 内核 = 三层混合：场层分块 SoA + 实体层分域列式表 + 稀有组件旁表 + 世代句柄 + 视图层 Bevy ECS；不把通用 ECS 当模拟数据库，写「被否方案最强论据 + 重访触发条件」（SS14 1,100+ 系统、Veloren 双模式）；② crate 职责表替代箭头图：`wb_core`/`wb_world`/`wb_data`/`wb_path`/`wb_sim`/`wb_save` 内核六 crate（不依赖 Bevy）；`wb_app`/`wb_render`/`wb_ui` 视图；新增 `wb_world::elem`、`wb_api`/`wb_mod`/`wb_script`/`wb_net`/`wb_narrative`；删 `wb_render → wb_save` 箭头；`wb_render` 子 crate 拆分标 `[待验证]`；③ Bevy 版本：X-SF/X-RA 实测最新 0.20.1（2026-10-28）、0.18.1 为 2026-03；未动工建议锁 0.20.1，已动工锁 `=0.18.1` 并锁生态版本（C-24 需主进程裁决，文内两案并写 ADR）；④ 并行：独占模拟线程 + rayon 仅阶段 2/3/4；「后台切片」= 同线程跨 tick 预算状态机，禁另开线程写世界（C-06）；⑤ 确定性白名单与 `f32` 禁入裁决/`world_hash`（C-02）；⑥ 类型登记簿（Type Registry）附录：每个核心结构一个 owner 章；⑦ 数据层引入继承/标签/变体/延迟加载/未读字段审计（GAP-04，详见 20/23 章）；⑧ `validate()` 启动门禁 + `#[derive(Validate)]` + `schema_version` + `data_hash`。
- **结构与验收**：§2 依赖表改为 `crate | 允许依赖 | 禁止依赖 | 理由`；§3 增「类型登记簿」附录与「实体/句柄/槽位/世代」；§4 线程模型表；§5 确定性条款（A 基线 + B 选项 M13）；§6 渲染接口边界（只写与 10/25 的接口）；§7 数据驱动与 schema 总则；新增「被否架构方案」（ECS 当数据库、纯 wgpu 自研渲染、Godot/C#、Actor 每实体）与 ADR 7/8/9。验收：crate 依赖图与测试 `cargo tree` 断言；`size_of::<CellFields>() == 16` 断言由 03 定义、02 引用。
- **接口契约**：`wb_core::sys::SystemId` 总表（全大写，随各章增长）；`Handle{idx,gen}` + `PermId(u64)`；`Command`/`CommandKind{Player,Mod,Narrative,Net}`；`Event`/`EventKind`；三缓冲快照与差量 `Change{Upsert,Remove,Terrain,Owner,…}`；`data_hash`/`schema_version`。
- **禁止**：不把 `powf/cos/sin/f32` 留在裁决路径；不把 Bevy ECS 写成模拟数据库；不保留「宿主切片放后台线程」措辞；不未经核实写 Bevy 0.18 API 名；不新增未登记类型。

### 2.4 03-世界生成与地形（需大改｜波次 2｜下限 6500 字）

- **文件**：`03-世界生成与地形.md`（601 行 / 4,797 字）。**必改**：C-01、C-03、C-07、C-21、C-25；GAP-11、GAP-01。
- **必读**：R-WG §1.1–1.4、§2、§3.1–3.5、§5.1/5.5/5.6、§6、§7.1、§7.4；专题 01（有初稿 + `.appendix.md` 字段注册表草案）；R-WX §3.12（灾害改地形走 `WorldMap::edit`）；项目 04-songs-of-foss（`DEEP_DIVE_geology_climate_pipeline.md`）、25-fantasy-map-generator、26-worldengine、02-gaia-maker、16-veloren；[基线] §2.1 行 03；[INBOX] theme-01 两条纠错（`flow_dir` 位打包溢出、群系后匹配覆盖）。
- **必须吸收**：① `Chunk`/`CellFields` 16 B 热层注册表按 A-01 只在本章定义一次（02/04/08/12/13/19 引用）；`grazed/recover` 暖层、`shadow` 派生、`river_flow` 删除、`settlement_owner` 稀疏层；② 17 步生成管线步骤表（id/输入/输出/复杂度/可并行/可单独重跑/预算），冻结 32 槽 `StageSeeds` + `gen_version` + 参数入档；1024² 串行 ≤300 ms、8 线程 ≤100 ms（引用 13 章总表）；③ 算法选型：低分 fBm + 域扭曲 + 造山带（不做完整板块构造，Voronoi 地壳可选）；热侵蚀 + 可选液滴/stream-power；Priority-Flood + 逆拓扑汇流；湖泊连通块；统一 `sweep_line` 雨影；有序规则表生境（注意 `04-songs-of-foss` 实为后匹配覆盖）；④ 水文统一：`flow_dir` = 低 5 位 `level=ilog2(flux)` + 高 3 位方向（level=0 即无下游，方向位清零，修 `8<<5` 溢出），派生 `RiverClass{None,Creek,Trunk,Great,Mega}` 阈值 `T/3T/9T/27T`；⑤ `rehydro` 自适应半径 24→48→96→128→全图 + 溢出检测 + 分帧 `HydroJob`（小编辑 ≤2 ms、大编辑 ≤3 tick 可见）；风场由 `climate.ron` 的 `wind.dir`（默认西风）驱动，生成期与编辑期共用；⑥ 生境计数：26 = 16 陆地 + 10 水体/冰（统一写法，删「23 种」）；⑦ 新增「块构造地图/手工地图/PNG 或 JSON 导入导出/种子分享」接口小节（GAP-11），版本化 `gen_version` + 生成指纹；⑧ 测试与 M1 验收：每步一个单测、生成预算、长跑不变量、确定性（同 data_hash 逐字节）、编辑后局部重算等价性。
- **结构与验收**：§1 目标输入输出与规模档 → §2 内存与字段注册表（唯一 owner）→ §3 生成管线步骤表 → §4 步骤详解（保留原 15 步并扩到 17 步，每步写算法/参数/复杂度和引用）→ §5 大图策略 → §6 分块存储（与 12 存档段对齐）→ §7 编辑接口 `WorldMap::edit` + `EditLog` + `EditKind` 扩充 + rehydro + 地图工具接口 → §8 前作教训 → §9 测试与验收 → 四节。验收：`size_of` 断言；同种子两跑 `content_hash` 一致；编辑堵河成湖/修桥湖消用例；生成 1024² 计时。
- **接口契约**：`CellFields` 字段表；`WorldMap{chunks, log, gen_t, flow 派生, …}` 与 02 登记一致；`flow_dir`/`RiverClass` 供 04/09/12/19；`EditKind` 增补（Burns/Water/Elem 桥接由 19/21 定义）；`gen_version` 入 12 段 18；种子分享格式。
- **禁止**：不在本章之外重定义 `Chunk`；不保留「16 B 正好触顶」旧算术；不写「23 种生境」；不写 `flow_dir` 方向码 8；不把 EBM/完整板块物理写成已采用（降级为「轻物理近似/查表」+ 二阶段备选）；不以 `SUMMARY.md` 结论代替源码事实（群系覆盖语义已勘误）。

### 2.5 04-气候与生态（需大改｜波次 2｜下限 6500 字）

- **文件**：`04-气候与生态.md`（601 行 / 5,152 字）。**必改**：C-01、C-02、C-03、C-11、C-15；GAP-02、GAP-06、GAP-12、GAP-13。
- **必读**：R-WG §1.2/1.3/1.4、§3 全部、§5.2–5.3、§7.2、§7.4；R-CR §4/§5/§6.1/§6.6；R-WX §2、§3.2/§3.8–3.12、§6、§8.2；R-HL §2.9；专题 02/03/10（03 done; 01/04 初稿）；项目 04-songs-of-foss、23-thrive（`DEEP_DIVE_autoevo_ecology.md`）、02-gaia-maker（`DEEP_DIVE_climate_civ_engine.md`）、01-ashfolk、20-powder-toy；[基线] §2.1 行 04；[INBOX] theme-01/03 纠错。
- **必须吸收**：① 消费 03 的 `flow_dir`/`RiverClass`/`wind.dir`，删除 04 的「切河每 400 tick 水位 −1」与独立 `flow 0–4` 语义（C-03）；② 温度统一单函数：`lapse_c_per_m = 0.35`（删 6.5 ℃/100 m）；湿度统一 `moist_base + bonuses − shadow`（删 `biome.base_moist`）；生境 26 条（16 陆地 + 10 水体/冰）；③ 浮点→整数/查表：火蔓延 `powf(1.5)` → `SPREAD_LUT`（保留概率换算式 A-03），生态裁决用 Q10 整数 + `range_fit` 查表；`f32` 不进裁决与 `world_hash`（C-02）；④ 粗格气候 `ClimateGrid` 128²/256² + 双线性 + 海拔递减，每季重算 NPP；PFT 由 `biome+veg+tree` 派生不占字节；演替用 `state.stage` + 暖层 `recover`（最大 20 季度）；⑤ 生态事件（干旱/野火/爆发/迁徙/灭绝）数据驱动；承载力 Q10 整数 + 密度桶；⑥ `Ledger` 与 `DeathCause` 按 C-15 统一（11 项账本 ↔ 06 八类映射表），`kill` 唯一入口；⑦ 物种表由 40 静态清单升级为量产表：加「批次（首批/二批/三批）/LOD 档/测试组/CR 编号/art 字段引用」，指向 20 章，不在本章堆数百行；首批 40 保留为 `content/creatures/batch1/`；⑧ 新增「可积分系统清单与误差界」（引用 13 章唯一来源）；⑨ 新增「天气/元素接口」小节：天气只改 `moist` 与雪位（见 21），元素层经 `HeatSources`/`water`/`Burns` 交互（见 19、A-02）；⑩ 气候值用 R-WG §3.8 差异表逐条修订（列出旧值→新值→依据）。
- **结构与验收**：保留 §0–§13 编号并重排：§1 常量与每格预算（改为引用 A-01 16 B + 暖层）→ §2 气候场（温度/风/雨影/湿度/粗格 LOD/群系表）→ §3 水体（消费 03 语义 + 火/冰/连通）→ §4 火（`SPREAD_LUT`）→ §5 植被再生与演替 → §6 物种账本与守恒（统一 `Ledger`）→ §7 食物链/承载量/密度 → §8 栖息地评分与扩散 → §9 物种清单（40 首批 + 量产列）→ §10 RON（`climate.ron`/`biomes.ron`/`eco.ron` 样例）→ §11 长跑与不变量 → §12 实施顺序与前作教训 → §13 读完必须能回答 → 四节。验收：火蔓延查表与旧 `powf` 误差 ≤1 级用例；账本守恒三处检查；干旱/野火/爆发事件各 1 组三组测试；气候-生态分频与 13 一致。
- **接口契约**：`Burns`/`water`/`state` 权威；`ClimateGrid` 参数；`Ledger` 字段与 `DeathCause` 统一枚举（04 给完整枚举与映射，06 引用）；物种 `SpeciesId`/`LOD`/`art` 引用 20/25；天气接口 21；元素接口 19；`world_hash` 覆盖字段供 12。
- **禁止**：不重定义 `Chunk`；不保留 `river_flow` 行、`powf`、`cos/sin`、`f32` 裁决；不写「Wind.dir 四向随机」；不把 40 物种表写成上限；不把生态演替当作群系分类；不忽略 `04-songs-of-foss` 群系「后匹配覆盖」勘误。

### 2.6 05-生物与神话生物 AI（保留+修订｜波次 2｜下限 6000 字）

- **文件**：`05-生物与神话生物AI.md`（516 行 / 5,092 字）。**必改**：C-02、C-07、C-10、C-15；GAP-05、GAP-08、GAP-02、GAP-04。
- **必读**：R-CR §1–§4、§6、§7、§8.1（CR-01…22）、§8.2（OQ-01…12）；R-SA §2.5、§3、§7.2；R-HL §1.3、§2.6；R-WX §5.4；专题 06（done）与 `synthesis/themes/06-agent-ai-jobs.md` 共识/冲突；[裁决] 专题 06 C-01…C-04；项目 06-rim-rs（`DEEP_DIVE_thinktrees_jobs_bevy.md`）、07-keeperrl（`DEEP_DIVE_ai_ecology_squads.md`）、14-space-station-14（HTN 节）、01-ashfolk、16-veloren、15-ss14-docs。
- **必须吸收**：① AI 分层按裁决 C-01：可见个体（≤约 2,000）效用/权重 + 纯数据 Job（阶段枚举）+ 按 JobKind 分桶 driver + 声明式预留；宏观/离屏 = 注册式人生事件或 JSON 事件；HTN 仅少量关键个体（4 ms 队列/≤128/tick）；行为树只做局部动作序列；GOAP 不用；② 术语纠偏：思考树（只读选择器，无跨 tick 节点记忆，只有 `think_data` 冷却）/ 行为树 / 效用栈 / HTN；Context Steering 是局部避障 ≠ 影响图；③ 9 阶段循环保留（Cue→Observation→Message→Belief→Intent→可行性→裁决→提交→事实），`canSense/canReach/canContact` 分离，转向用 `DIR8` 查表替代 `cos/sin/normalized`，所有概率走 Q12 整数/查表（C-02）；④ `Fauna`/`MythState`/`altitude`/`heading`/`wound`/`nest` 字段进类型登记簿（C-07）；`hunger` 尺度统一（C-10，Q12 u16 0–100）；`Cue::Weather(Tsunami/Volcano)` 非法→新增 `Cue::Hazard`；`WeatherKind` 引用 21 章；⑤ 6 个神话状态机（dragon/kraken/cyclops/roc/jiao/vulture）改为 RON 状态转换表 + 校验规则，并按 GAP-05 扩到 12–20 种（飞行掠食、海怪、陆上巨人、亡灵、元素、巨兽、多头/九尾等），每类给设计模板与三组测试自动骨架；神话生物与信仰耦合引用 21（守护兽/讨伐/祭品）；不繁殖、不计承载量、数量上限/刷新规则与 04 一致；⑥ 行为架构选型矩阵（§3.5 扩写）+ 行为模板/片段复用（Veloren Action 组合子 `then/choose/repeat/stop_if/interrupt_with`、Ashfolk `WORK_OPTIONS` 权重表 + Job 小对象）；⑦ 模拟分区 LOD（L0–L3，逻辑规则固定或入档，不看镜头）；⑧ 统一 `kill` 唯一死亡入口 + `DeathCause`（C-15）。
- **结构与验收**：保留 §1–§9 主旨并重排：§1 范围与铁律 → §2 数据与登记字段 → §3 统一循环 + §3.5 选型矩阵 + 行为模板复用 → §4 关系表（有向/对称检查）与 Cue/Observation → §5 效用/FSM/并发状态机（整数 Q12）→ §6 神话生物（RON 状态表 + 12–20 种设计卡 + 测试骨架）→ §7 动作→动画映射（引用 25 事件帧）→ §8 测试（三组 + 自动生成）→ §9 性能（每实体预算，引用 13）→ 四节。验收：每种神话生物 1 份 RON 样例 + 校验通过；转向/效用查表测试；`CreatureDef` 消费 20 章的 1 个样板物种。
- **接口契约**：`Fauna`/`MythState`/`AgentFacts`/`Belief`/`Cue`/`Intent`/`Job`；与 06 共享 `Where/Presence`、`hunger` 尺度、`DeathCause`、`kill`；与 09 `KnownGrid` 同步字段 `(cell, flag, version)` 写进 05；与 20 的 `CreatureDef`/`RuleDef`；与 21 的 `Cue::Hazard` 与神话召唤；与 10/25 的动画事件名。
- **禁止**：不写 GOAP/JPS 为已有实现；不把 KeeperRL 效用写成 GOAP 或行为树；不把状态机表只留 Markdown 不给 RON schema；不用 `cos/sin/f32` 进裁决；不保留「镜头 LOD」；不写 6 种为上限或把地精写入。

### 2.7 06-人类个体与家庭（保留+修订｜波次 2｜下限 5500 字）

- **文件**：`06-人类个体与家庭.md`（588 行 / 4,139 字）。**必改**：C-02、C-05、C-10、C-14、C-15；GAP-06、GAP-10、GAP-20。
- **必读**：R-HL §1、§2 全部、§5、§6.2、§8.1/§8.2；R-SA §2、§3.3；R-CR §4.6；R-WX §5.3、§6.3–6.4；专题 06（done）、专题 10/12（初稿）；项目 36-df-structures（`DEEP_DIVE_df_object_model_handbook.md`）、27-neighborly（`DEEP_DIVE_social_events_story.md`、`DEEP_DIVE_code_review.md`）、16-veloren、17-project-alice（`DEEP_DIVE_pop_economy_threads.md`）、18-cataclysm-dda、14-space-station-14；[基线] §2.1 行 06。
- **必须吸收**：① 需求 5 项改 Q12 `u16`（0–100 尺度）查表、整数裁决，与 05 共用语义（C-10）；Roster 增 `mood`，稀疏扩展组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots`（短期 8 槽/长期 8 槽），有限槽位替换单 `BeliefStore` 无限增长；② 新增「人生事件引擎」：`LifeEventDef`（RON）+ 带否决算术平均 `p=(base+Σ正项)/(1+#正项)`（0 否决、<0 不适用）+ 冷却/互斥/候选索引 + 每角色每季 ≤1 + `execute→record→notify` + 失败留痕；`Event` 增 `parent_event_id/importance/tags`；③ `where_` 字段名与 `Presence` 由本章定义（Rust 关键字说明，C-05），`altitude` 归 `Where::Air{cell,altitude}`；④ 生命周期补：婚配池索引/联姻、孕期、成长阶段与学徒、继承法五选一与遗产守恒、链式迁移/难民；统一 `DeathCause` 并做 04 动物八类/11 项账本映射；`kill` 唯一入口（一具尸体一次）；`Birth` 扣粮改用 `Location::Consumed`（C-14）；⑤ 情绪/记忆：想法分组均值×堆叠幂 + seek + 阈值/MTB，短期/长期记忆槽；⑥ 决策链：硬抢占 → 效用 Top-K → Job 状态机 → 可解释四元组（候选/被拒/理由/所知），LOD L0–L3；⑦ 健康/身体部位/疾病/医疗/温度的最小模型（GAP-10：`injured/diseased/cold/heatstroke` 标志扩为 `Health{body_parts, conditions, wounds}`，伤害入口与 08 战争共用；参考 14-ss14 伤害管线、18-cataclysm-dda 身体部位温度、08-dwarfcorp 健康多部件）；⑧ 文化/族群/阶层的最小节：与 08 文化向量、21 信仰、22 个人史衔接，本章只放个体侧（属性/从属/记忆投影）。
- **结构与验收**：保留 §1–§9 原编号并逐节修订：§1 身份与字段（`PersonId` u64 + generational slot）→ §2 生命周期（婚配/生育/继承/分户/迁居）→ §3 需求/情绪/记忆/健康（Q12）→ §4 行为决策与 Job → §5 个人史 `Event` 与人生事件 → §6 Fact/Belief → §7 守恒（人口/在途/负重）→ §8 测试 T01–T14 + H 系列用例引用 26 → §9 实施顺序 → 四节。验收：需求 Q12 边界用例；婚配/继承/死亡/尸体守恒用例；LifeEvent 冷却/互斥用例；`where_` 全章一致。
- **接口契约**：`Where`/`Presence`/`Roster`/`PersonId`/`DeathCause`/`Location::Consumed`；与 05 关系表共享字段；与 07 `Job`/`Reservation`；与 08 人口/婚配/继承/文化；与 12 存档段（冷档案分页/稀疏组件）；与 21 信仰归属；与 22 `Event`/`parent_event_id`。
- **禁止**：不写 `where` 字段名（用 `where_` 并说明）；不保留 0–100 `f32` 需求与 `cos/sin`；不保留 `BuildId::CONSUMED`；不造第二套 `DeathCause`/`kill` 入口；不把社交/情绪/关系网删成单 `Belief`；不引入「镜头决定 LOD」。

### 2.8 07-劳动建造与物流（保留｜波次 2｜下限 5000 字）

- **文件**：`07-劳动建造与物流.md`（549 行 / 3,465 字）。**必改**：C-07、C-14、C-23；GAP-04、GAP-09。
- **必读**：R-HL §1.3、§3 全部、§5、§6.3、§8.1；专题 06（done）、专题 09/15（若落盘）；项目 13-widelands（`DEEP_DIVE_economy_lua_network.md`）、12-mindustry、09-goblin-camp（`DEEP_DIVE_jobs_matching_economy.md`）、17-project-alice（`DEEP_DIVE_pop_economy_threads.md`）、06-rim-rs、10-project-porcupine（`DEEP_DIVE_JOBS_AND_AI.md`）、11-porcupine-fork；[基线] §2.1 行 07。
- **必须吸收**：① 保留现有主体（实物唯一 `Location`、`transfer` 七步事务 + `Receipt{accepted,blocked,wake}`、`op` 去重、工单 10 阶段、四阶段建造、三级船、陆车到岸三处理、撤港/沉没、物料守恒 L01–L12）；② 修正「八段」与 11 态枚举矛盾，统一为一个状态机表；③ `Job` 增 `JobStep/pre_reqs/parent/attempts`，Job/Task 两级、链式任务、级联失败；统一 `Reservation`（Item/Cell/Slot/Tool/Pile + Destination + 超时回收 TTL）；④ 分配扩八因子（+tool/role），候选桶 + Top-K + 每 tick 每 (priority,kind) ≤20×20 有界匈牙利匹配（贪心回退，可替换 Matcher），先匹配后移除；抢占冷却 40 tick；⑤ 建造蓝图 `BlueprintDef`（多格/朝向/依赖/升级/维修/残料）；仓储 `Stockpile/AcceptFilter/earmarked`；运输两档：任务式默认 + Widelands 旗路网（合并即时、分裂延迟 200 ms、Request/Supply/Transfer、优先级公式、18 s 黑名单）；⑥ `RecipeDef`（Mindustry `Consume` 组合式消耗、两级效率取最小、`edelta()` 进度、副产物、腐败失效）；`ops` 窗口化入档（C-23：窗口 = 当前在途 op 区间，存档独立段，大小估算写进 12），淘汰策略不得影响同 op 返回；⑦ 守恒增 `spoiled/wear`；调度预算与降级顺序；建筑模块/房间/数据驱动工单 schema（GAP-04/09 最小版）；⑧ 跨聚落物流接口对接 08 市场（TradeRoute/库存协议）。
- **结构与验收**：保留 §1–§12 并新增 §工单/配方/建筑数据 schema、§跨聚落物流接口、§预算与降级；给 `Receipt`、`Reservation`、`Job`、`RecipeDef` 的 Rust 结构片段与状态图。验收：全章状态枚举一致性表；预留超时/抢占/先匹配后移除用例；`ops` 窗口读档回放用例；守恒账 3 处检查。
- **接口契约**：`Location::Consumed`（C-14）；`Location` 枚举全集；`Receipt{accepted,blocked,wake:Wake}`（`Wake::Path` 对接 09）；`Job`/`JobStep`/`Reservation`；`BlueprintDef`/`RecipeDef`/`Stockpile`；`ops` 存档段；与 06 决策、08 市场/库存/贸易、09 寻路、12 存档、19 元素（搬运/热）接口。
- **禁止**：不重写 07 已验证骨架；不删 `Receipt`/`op` 去重/守恒；不把 `ops` 上限「淘汰最小 op」保留为唯一策略；不把 65536 条上限写成硬编码（改窗口化）；不跨章改 06/09 正文，接口写「见 06 §x」。

### 2.9 08-文明经济与政权（需大改｜波次 2｜下限 7000 字）

- **文件**：`08-文明经济与政权.md`（586 行 / 5,262 字）。**必改**：C-01、C-04、C-12、C-13、C-15；GAP-06、GAP-07、GAP-10、GAP-20、GAP-05。
- **必读**：R-HL §1.1、§4 全部（§4.2–4.11）、§5、§6.4、§8.1；R-WX §5.3、§5.5、§6.4；R-SA §2.5；专题 08/09/16/15（若落盘；09 有 note）；项目 03-worlds（`DEEP_DIVE_macro_civ_events.md`）、25-fantasy-map-generator（`DEEP_DIVE_politics_culture_names.md`）、17-project-alice（`DEEP_DIVE_pop_economy_threads.md`）、13-widelands、33-zhulu-rebuild、32-worldbox-mcp（`DEEP_DIVE_worldbox_internals_handbook.md`）、34-worldbox-multiplayer；[基线] §2.1 行 08。
- **必须吸收**：① 领土两层语义按 C-04：`Chunk.owner: u32`（RealmId，实际控制，入 16 B 热层）+ `TerritoryField.settlement_owner`（SettlementId，行政边界，稀疏/按块存，不占每格预算）+ `dist` 仅派生不入热层；11 图层拆「实际控制/行政边界/声索」；删除 08 §10 的 +5 B 每格字段；② 经济四层：T0 库存补货（保留）→ T1 市场与价格（Project Alice 供需反馈：商品速度 0.02、平滑 0.0075、EMA、置信度，定点类型）→ T2 贸易路线与货币（`TradeRoute`、`Coin`，粮本位起步为建议、货币入主线与否列开放问题、关税、工资）→ T3 财政（税种、国库、预算、稳定度：目标 + 惯性 0.8/0.2 + 软饱和）；③ 文化/宗教/语言：`Culture` 向量 + 双缓冲 + `dt/(dt+C)`；`Faith` 四型（Folk/Organized/Cult/Heresy，FMG 流程）；程序化语言（Worlds 轻量音节/词素）+ 命名两步法（FMG Meaning×NameBase、独立随机流、权威名+铭牌）；④ 王朝/政体：`Dynasty/RealmRank/Government/Stability/继承法/摄政/继承危机`；外交 `TreatyKind`（附庸/朝贡/联姻/NAP/贸易/联盟）+ `CasusBelli` 证据；战争增 `WarGoal/WarScore/围城/赔款/厌战`（逐鹿证据），与 06 健康/伤害接口打通（GAP-10 战争侧），不保留「每轮最多 2 人受伤」的终版抽象；⑤ 聚落选址扩张 `colony_score` 两段式（声索→真实迁居建镇）；疆域保留硬归属 Dijkstra + 稀疏 `ProminenceCell`（仅多政体/边疆格、成对 delta、≥500‰ 改写 owner）；`Demography` 与五类迁徙；⑥ 编年史 `ChronicleEntry` 分层/十年裁剪/因果链/故事筛选预留（22 章详述）；宏观 LOD M0–M3（年错相、Worlds 自适应跨度、时间片预算、开局预演）；⑦ 11 面板字段对齐：税率/国库/年收支/稳定度/不满来源/最近叛乱/主信仰全部有结算字段（C-12）；图层总表按 C-13；⑧ 40 tick 经济周期、分频周期写进 13 分频注册表；所有随机整数/定点。
- **结构与验收**：保留 §0–§14 骨架并扩章：§0 不变量 → §1 聚落派生 → §2 经济（2A 库存/2B 市场/2C 财政）→ §3 科技 DAG → §4 文化/宗教/语言/命名 → §5 政权（王朝/继承/稳定）→ §6 外交 → §7 议案 → §8 战争（+围城/赔款/厌战）→ §9 灭亡与归档（遗民去向/编年史）→ §10 领土（两层语义 + 稀疏层）→ §11 面板与图层需求（引用 11 总表）→ §12 测试（新增 H-01…H-39 引用 + S0–S4 故事回归引用 26）→ §13 实施顺序 → §14 读完必须能回答 → 四节。验收：价格/税收/稳定度/信仰各有数值用例；领土两层一致性用例；文化双缓冲守恒；战役 WarScore 纯函数用例。
- **接口契约**：`Settlement`/`Realm`/`Dynasty`/`Culture`/`Faith`/`Language`/`Treaty`/`Motion`/`Army`/`Battle`/`WarScore`/`TradeRoute`/`Coin`/`ChronicleEntry`；`Chunk.owner`（03 定义）；`TerritoryField` 稀疏层；与 07 市场/库存、11 面板/图层、21 信仰/Favor、22 编年史、12 存档与 `world_hash`、13 宏观 LOD/预算。
- **禁止**：不保留每格 +5 B 与 `Field.settlement_owner` 进热层；不保留「抽象接触战」为终版；不写无字段的税率/国库/稳定度；不把文化/宗教写成两条路径；不把 `RealmId` 与 `SettlementId` 混用；不跨章修改 11/21/22 正文；不把 `Worlds` 的 `PolityProminence` 当唯一模型（用硬归属 + 稀疏混合）。

### 2.10 09-寻路与空间索引（保留｜波次 2｜下限 4000 字）

- **文件**：`09-寻路与空间索引.md`（493 行 / 3,367 字）。**必改**：C-06、C-07；GAP-09、GAP-13。
- **必读**：R-SA §4 全部（§4.1–4.11）、§7.3、§2.4；X-SF §4–§5；专题 07（有初稿）与 `synthesis/themes/07-pathfinding-spatial-index.md`；项目 16-veloren（`common/src/astar.rs` 分帧）、12-mindustry（`Pathfinder` 12 ms 流场、HPA*）、06-rim-rs（12×12 region + portal）、13-widelands、01-ashfolk、08-dwarfcorp；[基线] §2.1 行 09。
- **必须吸收**：① 保留 8×8 CSR 空间桶 + 覆盖层 `delta/gone` + 重建阈值、`PassGrid` 契约解耦（`wb_path` 不依赖 `wb_world`）、局部 A*（budget 384/2048，`Found/No/Unknown`，`Unknown≠No`）、反向流场（FlowKey 四要素）、32×32 分区 + 分层长途（目标 ≤1.5×）、`RouteCache` 三重校验、`KnownGrid`、12 项测试；② 增补：`poll(budget)` 分帧可中断 A*（返回 `Pending/Path/Exhausted`）、raycast 快路径、路径请求调度（1 ms/tick 预算、每实体在途 ≤1、退避 5–60、黑名单 180）、降级梯（重试/换目标/放弃/直线/等待）、预算耗尽状态机；③ 流场「发布式只读副本」`Arc`，禁主线程读/后台写同一 Map；禁止在模拟单线程外写世界；「后台切片」= 同线程跨 tick 状态机（C-06）；④ **JPS 不采用**（零实现证据 + 与变权地形不兼容），不得写「某项目采用 JPS」；HPA* 只归 mindustry 等有锚点处；⑤ `KnownGrid` 与 05 `Belief` 同步字段 `(cell, flag, version)` 写入 05 并在本章引用；⑥ 多 Z 层/飞行/游泳/挖掘/穿门移动类型规则（M10 前）；分区 × profile 内存估算表（`CACHE_COMPS` 1024 是否够 2048² × 多 profile）；⑦ 影响图/势场只作 AI 打分低置信设计建议（[预扫] T69）；动态障碍 D* Lite 评估（可选，不作承诺）；⑧ 与 07 `Wake::Path`、`BlockedReason`、`Reach` 的对接表。
- **结构与验收**：保留 §1–§8 主体：§1 契约与数据结构 → §2 空间索引 → §3 局部 A* → §4 穿角/通行 → §5 反向流场 → §6 请求调度/分帧/降级 → §7 分层长途/区域 → §8 缓存/失效/内存 → §9 测试 → §10 性能预算（引用 13）→ 四节。验收：`Unknown≠No` 用例；分帧与串行等价用例；预算耗尽降级用例；内存估算表。
- **接口契约**：`PassGrid`、`Reach{Found,No,Unknown}`、`BlockedReason`、`Wake::Path`、`RouteCache`、`FlowKey`、`KnownGrid`（同步字段）、`PathRequest`；与 07、05、12（路径缓存是否入档）、13（1 ms/tick 预算）、03（地形编辑失效）。
- **禁止**：不把 09 重写掉既有契约；不写 JPS 已采用；不写「后台线程切片写世界」；不遗漏与 `Wake::Path` 对接；不承诺 D* Lite 为必做；不把 Context Steering 当影响图。

### 2.11 10-渲染与像素美术（需大改｜波次 2｜下限 6000 字）

- **文件**：`10-渲染与像素美术.md`（687 行 / 5,655 字）。**必改**：C-17、C-21、C-25、C-18；GAP-14、GAP-17、GAP-12（天气视觉）。
- **必读**：ART-B 全文（重点 §0 核心发现、§6 修改清单 ART-01…27）；X-AT §4、§5、§6、§7、§8；X-RA §1–§6、§9、§10（RD-01…24）；X-WS §0/§1/§5；专题 19（若落盘）；项目 02-gaia-maker（3×3 角块、图层物化）、01-ashfolk（增量帧、帧字段单一来源教训）、12-mindustry（30×30 块缓存/sleep）、14-space-station-14（脏组件/预测）、04-songs-of-foss、25-fantasy-map-generator；`prototype/render-demo` 规格（X-RA §9）；[基线] §2.1 行 10。
- **必须吸收**：① C-21：调色板去重（P22=P60=`#318a99`，改 P60 为不重复色），统一为 64 色唯一；生境计数引用 03（26 = 16 陆地 + 10 水/冰）；② 过渡帧改 dual-grid：16 帧/生境 = 416 + 水/岸/崖 blob 141 + 高频过渡 24 ≈ 580 帧（替代 26 两两×4=1300），清单与生成规则写入；③ WorldBox ProMax 实测观感 = 低像素密度 + 极高内容量 + 黑描边 + 可换色组合（瓦片 8×8、单位 8–10 px、图标 28×28、建筑 23–34 px、185 瓦片/去变体 71、52 表型 5 色阶、88 旗色、116 特质、350+ 神力、10 时代）；**维持 16 px/格基线，不默认 2×**；高精度观感靠 9 阶 hue-shift、5 级明度、左上光、克制抖动、粒子/光照/后期（详见 25）；④ `species.ron` 的 `art` 扩为 `{template, palette_series, parts, scale, anims, hit_body}` 并启动校验（防「声明不接线」）；⑤ 动画：10 fps 默认（100 ms；12 fps 漂移），idle 4–6、walk 8–12、3 向 + 镜像、攻击 5 帧（hit 对齐裁决）、death 3、hurt/swim/fly/神话状态；距离驱动步态 1.4 m/s ≈ 11 帧/s；事件帧 events（命中/音效）；⑥ 帧字段单一数据源（`frame.ts`/`FrameBuilder`/`frameBuffers` 三处手工同步教训→由 schema 生成清单）；渲染缓存失效矩阵（地形/归属/元素/天气/时间/缩放/选中/动画）；⑦ LOD 阈值以本章 §4 为唯一来源（远<4、中 4–16、近 ≥16 px/格；滞回 4.0/3.2、16.0/12.8），13 §7 改引用（C-17）；档位表统一；⑧ 渲染技术栈：Bevy 内置 Sprite + 自研像素相机（~150 行，替代停更 `bevy_pixel_camera`）+ 自研 32×32 分块 mesh + 自研单一光照 pass（HDR + SSBO），`bevy_ecs_tilemap`/`bevy_light_2d` 仅对照；Bevy 0.20.1/0.18.1 双案；`dt` 仅表现插值；工作线程只产 CPU 顶点、主线程上传；⑨ 预算：图集/纹理 64/128 MiB 与 13 对齐（消除 10 的 64 MiB 与 13 的 64/48/32 冲突）；20k 精灵覆盖 ≈3.7×1080p 与过绘 ≤2.5× 冲突需给取舍；C-25 双密度（地表 4 px/m、竖立物 10 px/m、缩放档 px/格）在 00 登记；⑩ 截图回归 4/16 边界落滞回边界需调整；天气/2D 法线/视差/体积光（C-18）。
- **结构与验收**：保留 §0–§10 并重写 §7–§9：§1 范围 → §2 快照纯函数与差量 → §3 分层合成/合批/y 排序 → §4 像素完美/缩放/LOD 单一来源 → §5 2D 光照/昼夜/季节/天气表现 → §6 动画与事件帧 → §7 像素美术圣经（16×16/16×24/64 色/左上光/描边/命名/Aseprite 图层/20 项检查表）→ §8 标杆拆解与高精度观感（引用 25，不重复规格）→ §9 缓存失效矩阵、帧字段单一来源、截图回归、预算 → §10 实施顺序 → 四节。验收：调色板唯一性脚本；LOD 阈值单源 grep；过渡帧计数 580；帧字段 schema 生成测试；图集预算断言。
- **接口契约**：`Snapshot`/`Change` 渲染输入；`FrameContract`（单一字段表）；`RenderLayer` 枚举与 11 图层对应；`art` 字段 schema（20 消费）；`AnimEvent`（05/25 对齐）；`HitShape`；纹理预算指针 13；`quality` 档位与 2× 选项。
- **禁止**：不保留重复调色板；不写「64 色 去重」却留重复；不写「每瓦片手绘灰度高度图」而无生产管线/工作量；不把 64×48 写成 300+ 物种统一上限；不把 LOD 阈值写第二套；不引用商业游戏素材原图；不写 Bevy 未核实 API。

### 2.12 11-UI与图标设计规范（保留+修订｜波次 2｜下限 4000 字）

- **文件**：`11-UI与图标设计规范.md`（748 行 / 4,339 字）。**必改**：C-12、C-13、C-20、C-24；GAP-14、GAP-17、GAP-12。
- **必读**：ART-B §6（ART-28…36）；X-RA §6、§7、§8；X-AT §5.7、§6.2、§7.5；R-WX §4（神力 UI）、§5（信仰面板）；R-HL §4.4/§4.7（面板字段）；R-MM §3.1/§3.4（Mod 调试面）；专题 19（若落盘）；项目 02-gaia-maker（`CursorMode`）、32-worldbox-mcp、20-powder-toy（`SimTool`）、33-zhulu-rebuild（可解释 UI）、19-citybound、31-neomodloader；[基线] §2.1 行 11。
- **必须吸收**：① 面板字段与 08 对齐：财政（税率、国库、年收支）、稳定（稳定度、不满来源、最近叛乱）、文化（主信仰、主流技艺）全部有 08 模型字段可渲（C-12）；② 图层总表（C-13）：以 01 U4（地形/温度/湿度/资源/疆域/威胁/物种分布）为基础，合并 08 六套（疆域/忠诚/战争/贸易/科技/饥荒）与 08 领土两层（实际控制/行政边界/声索），列 `数据源 | 默认开关 | 对应面板 | owner 章`；「七图层」与「8 项含关闭」统一口径；③ 撤销重做统一到 12 §9 内容寻址 8 KiB 页历史（只改根指针），「8 槽检查点」改为「最近 N 个命令检查点」并说明与页历史关系（C-20）；④ 图标由注册表派生（物种/生境/资源/建筑约 128+，扩展至 400+ 的生成与校验流水线：注册表驱动、RGBA 唯一、轮廓唯一、24 px 可辨、边缘透明、WCAG 对比 图形 3:1/文字 4.5:1、色盲/24px 测试）；图标语言与 10 统一（像素语言；SVG 仅作源，烘焙量化或直接像素，需在决策记录给方案）；`toolbar.ron` 对齐补 3 项缺失；⑤ 字体与 UI 栈：主 UI `bevy_ui`（0.20.1 新 API：`Node.border_radius`、`BoxShadow::new` 5 参、`ImageNode`、`Button`、`TextReader`），`bevy_egui` 仅 debug；中文正文 Noto Sans/Serif SC + 像素字体 Fusion Pixel（备选 Ark Pixel/Cubic 11；Zpix 商用收费不用），`FontSmoothing::None` + 字号档位（X-RA RD-13/14）；`usvg` 仅解析器；Bevy 0.20.1/0.18.1 双案；⑥ 上帝工具统一入口：`CursorMode`（10 态）+ `CursorAction`/`GodPower` 校验成本→改状态→重算派生→置脏重绘（gaia-maker/Powder Toy `SimTool`），神力 41 项清单引用 21，不在 11 重复参数；⑦ 可解释 UI：`MainReason/DetailedFormula` 来自单一数值管线（逐鹿），`raw+warnings` 可观测（30-worldbox-llm）；⑧ 调试控制台/外部控制面（MCP 式）是否纳入愿景列开放问题（GAP-12，不写 MUST）；⑨ 高速倍率实测倍率、六视口不重叠测试、触控/键盘、a11y 保留。
- **结构与验收**：保留 §1–§9：§1 只读窗口 + 命令通道 → §2 布局 → §3 面板（对齐 08 字段，逐个列字段表）→ §4 图层总表 → §5 图标规范 + 注册表派生流水线 → §6 主题/字体 → §7 输入/撤销（引用 12）→ §8 Bevy 实现（0.20.1 重写）→ §9 测试 → 四节。验收：面板字段脚本比对 08；图层表覆盖 01 U4 + 08 六套；图标检查 4 道自动检查 + 400+ 清单生成规则；无未定义字段。
- **接口契约**：`PanelField` 表（与 08 字段名一致）；`LayerId` 总表；`UndoHistory` 引用 12；`IconId` 注册表；`ToolbarDef`；`CursorMode`/`GodPower` 引用 21；字体/字号档位；与 10 调色板/图标语言、25 素材规格。
- **禁止**：不保留未定义面板字段；不保留两套撤销；不写矢量与像素两套美术语言而不说明；不重复 21 的神力参数；不引未核实 Bevy API；不把调试控制面写成 MUST。

### 2.13 12-确定性存档与重放（保留+修订｜波次 1｜下限 5500 字）

- **文件**：`12-确定性存档与重放.md`（466 行 / 4,224 字）。**必改**：C-02、C-08、C-09、C-20、C-23、C-26；GAP-19。
- **必读**：R-SA §1.4/§1.5/§2.2/§7.4；R-WG §1.2、§5.5；R-MM §2.3–2.8、§3.5、§4.5、§5.1；R-HL §3.6；专题 12（初稿）；X-SF §8；项目 12-mindustry（`DEEP_DIVE_netcode_entityc.md`）、17-project-alice（`DEEP_DIVE_pop_economy_threads.md`）、14-space-station-14、13-widelands、20-powder-toy、01-ashfolk、33-zhulu-rebuild；`prototype/sim-core/results/run1.txt` §6 存档往返；[基线] §2.1 行 12。
- **必须吸收**：① 确定性口径（C-02，案 A 基线）：同构建×同平台×同线程数×同 `data_hash` 逐字节一致；跨平台逻辑一致；裁决只许整数/定点/查表；`f32` 只走唯一白名单，`world_hash` 对浮点先量化；B 选项（M13 全定点/查表）列入开放问题；② `SystemId` 总表由 `wb_core::sys` 一处登记、常量全大写（补 `IGNITE`/`STEER`/`CULTURE`/`REALM_JOIN`/`TREATY`/`WIND`/`HAZARD`/`WEATHER`/`ELEM`/`LIFE_EVENT`/`CHRONICLE` 等，C-08）；`Wind` 走 `stream` 不走裸 `hash`；③ 随机：`stream(seed, sys, entity, tick, salt_tag) -> Rng`，局部计数器在 `Rng` 内部递增，**删除「计数器入档」**（C-09）；`SystemId` 表登记 salt 枚举；④ 存档段按字段登记簿自动生成清单（C-26）：补 `corpses/meals/detritus_pool/ops(窗口)/edit_log/gen_t`；`river_flow` 已删；新增段 20 `mod_data`、21 `narrative_log`、22 `external_inputs` 与 D9–D11；元素层独立分区（19）、天气/灾害/信仰分区（21）；段大小估算；⑤ `ops` 作为独立段入档 + 窗口化（C-23）；⑥ 读档九步 + 十项结构校验 + 8 种 `LoadError` 保留；迁移升级：字段级迁移（Mindustry revision JSON 式）、单一 schema 生成/校验、checksum 标签（`mp_checksum_excluded` 显式声明）、样例档库 + CI `migrate_all_samples`（GAP-19）；⑦ `world_hash` 全清单（覆盖 `fauna/items/jobs/territory/weather/hazards/faith/elem/chronicle facts` 等，narrative 不进哈希）；⑧ 撤销历史保留内容寻址 8 KiB 页 + `History` + `snaps` + 分叉清理 cap 4096（C-20 唯一方案）；⑨ 新增：`--llm-replay`、`net-loopback` 模式下外部输入录制/回放（R-MM）；`D9/D10/D11` 确定性条款；⑩ 保留「内容 ID 字符串 + `data_hash`」规避 `DefId` 表下标；参考 `prototype/sim-core` 存档往返数字（5.34 MiB/100k 实体、编码/解码 ms 级）标 `[原型未迁移]`。
- **结构与验收**：保留 §1–§9 并扩：§1 D1–D8（新增 D9–D11）→ §2 单步 8 阶段时序 + 截止点（与 02/13 对齐）→ §3 随机流 → §4 `OrderKey` → §5 快照/差量 → §6 存档段总表（编号 1–22，含 owner 与大小）→ §7 迁移/schema/样例档 CI → §8 `world_hash` 全清单 → §9 编辑历史/撤销 → §10 重放测试四条命令 + net-loopback → 四节。验收：段表与各章字段登记一致；`stream` 无计数器入档；`world_hash` 覆盖表；样例档迁移 CI 名；`ops` 段大小估算。
- **接口契约**：`SaveHeader{save_version, data_hash, gen_version, schema_version, world_seed, …}`；段 1–22 编号；`SystemId` 总表；`stream()` 签名；`world_hash` 字段清单；`LoadError` 八种；`invalidate` 增 `Resync/Handover`；`--llm-replay`/`net-loopback` 命令；与 23/24 的录制契约。
- **禁止**：不重定义 `SystemId` 于多章；不保留 salt 计数器入档；不保留 `ops` 未入档；不用 `serde(default)`/表下标；不把 `narrative_log` 写入 `world_hash`；不保留「淘汰最小 op 即可」；不忽略跨平台浮点声明。

### 2.14 13-性能工程与基准（保留+修订｜波次 1｜下限 5000 字）

- **文件**：`13-性能工程与基准.md`（435 行 / 4,263 字）。**必改**：C-11、C-16、C-17、C-19；GAP-13、GAP-02、GAP-09、GAP-12。
- **必读**：R-SA §5 全部、§7.4、§6.4；R-WG §2.2、§3.9、§4.10、§1.2；R-HL §1.4、§5.3；R-CR §7；R-WX §7；专题 11（若落盘）；X-SF §3/§11；X-RA §3.5；`prototype/sim-core/results/run1.txt`、`run2.txt`（主机 i7-12700H/14 核 20 线程、rustc 1.100.1、release lto=thin）；[基线] §2.1 行 13、C-16/17/19。
- **必须吸收**：① 性能预算总表唯一来源（本章 §1.3）：四档（512²/1024²/2048²/压力）+ 内容档 C0/C1/C2，补 `ai_evals_per_tick`、路径请求/扩展、天气/元素/历史等指标；01/03/16 只引用（C-16）；② 分频注册表（C-11）：`系统 | 周期 | 相位/错峰函数 | 阶段 | 来源章`，气候/生态/经济/家庭/政权/天气/元素/编年史统一登记，周期入 `data_hash`；时间轮（1024 桶 + 溢出表）承载冷却/超时/自动存档；重系统走同线程跨 tick 预算状态机（C-06）；③ 远区积分形式化（GAP-13）：可积分系统清单（植被/土壤水分/水位/焦土/冰雪/抽象营养/宏观人口/文化等）、公式、误差界、激活补结精确语义、「一直观察 vs 从未观察摘要一致」验收测试名（100 tick 观察一致性）、L2/L3 名册仍在+低频+聚合渲染 + 聚合↔抽样一致测试（X-WS WS-14）；④ 「抽象乡民」仅压力档显式模式、可确定性展开，默认面板只认具名（C-19，Q-03）；⑤ 活跃块/脏传播/分块 SoA/缓存；GPU 仅视觉层（A-02）；⑥ 基准与回归：脚本/JSON 报告格式（含 `host`、`toolchain`、`data_hash`、`content_tier`）、达标规则、按内容规模缩放（物种数×个体数×规则数）；⑦ 回填原型实测（标 `[原型未迁移]`）：CA 1024² 串行全量 median 1.79 ms / 脏块 0.40–0.43 ms / 8 线程全量 0.40–0.83 ms；2048² 串行 7.74 ms / 脏块 0.93–1.57 ms；RNG xoshiro256** 0.96–1.01 ns/个；A* 长距离（256², 1000 次）median 378 µs、48 格以上超 384 扩展 944/1000；流场建场 median 1.96 ms、共享目标回溯 0.5–0.8 µs；存档 100k 实体 5.34 MiB 编码 6.73 ms/解码 6.90 ms；分频分组存储 D 0.11 ms/160 tick（对比全量扫描）——均须写 fixture/配置/差异；⑧ 远区积分/LOD 不与相机耦合（裁决 C-03）；⑨ 性能验收加「每格 ≤16 B」断言与内存预算（1024²=16 MiB、2048²=64 MiB）；⑩ 常见坑更新（SS14 时间片、Mindustry 12 ms 流场、Veloren 错峰累计 dt、Alice 交错月更、powder-toy CELL=4、ashfolk 活跃集）。
- **结构与验收**：保留 §1–§9 并扩：§1 口径与预算总表（唯一来源）→ §2 阶段预算分解 → §3 前作基线（只用 V2 20,000 步 EV-05，旧数标【旧构建】）→ §4 活跃块/分频/远区积分（形式化 + 误差界 + 测试名）→ §5 分频注册表 → §6 热点方法 → §7 渲染预算（引用 10/25）→ §8 基准脚本/JSON/达标规则/内容档缩放 → §9 画质档位与降档 → 四节。验收：总表数字与 01/03/16 一致；积分观察一致性测试名；原型数字回填表；分频表覆盖各章周期。
- **接口契约**：预算总表 ID（`PB-xx`）；分频注册表 ID（`FD-xx`）；`bench_*` 命令名；`BenchReport` JSON 字段；原型回填协议；与 12 `data_hash`/`Phase` list；与 04/08/21 周期一致。
- **禁止**：不写第二套预算表（16 的 ≤1.5 s、01 的 3 s 改为引用 + 区分生成/冷启动）；不保留「远区积分 3 行规则」无形式化；不把抽象乡民当默认玩法；不用相机 LOD；不把原型数字写成【前作实测·现行】；不省略主机/配置。

### 2.15 14-测试与验证策略（保留+修订｜波次 3｜下限 5000 字）

- **文件**：`14-测试与验证策略.md`（339 行 / 3,587 字）。**必改**：C-15、C-19；GAP-15、GAP-18、GAP-13。
- **必读**：R-SA §6 全部、§7.5；R-HL §5；R-PL §4、§6.4；R-WX §7.5；R-CR §6.6；专题 20（若落盘）；项目 13-widelands（`regression_test.py` 无头场景 Lua + 随机 homedir + `--fail-on-errors` + 存档重启 + 周期哈希）、17-project-alice（`tests/determinism_tests.cpp` 双实例逐 tick + 每日 checksum）、23-thrive、06-rim-rs（`--play`）、33-zhulu-rebuild（零依赖测试运行器 41 套件）、18-cataclysm-dda；[基线] §2.1 行 14、C-15/19。
- **必须吸收**：① 七层测试（L1 单元…L7 手工走查）保留，扩展 L0 属性测试、L0' 快照测试、L8 混沌、L9 内容校验门（R-SA §6.1）；② 前作基线更新（C-19）：删除 V1 旧数（9,958+3,153 人、13 聚落、3 文明）作为当前基线，改引 V2 20,000 步 EV-05 并标【前作实测·现行】；「9600 万」「SwiftShader 掉帧」标【未找到依据】或删除；③ 物种账不变量对齐 C-15（统一 `Ledger` 11 项与 06 八类映射），四本账三处检查保留（人口/物料/物种/营养）；④ 内容量产质量门（GAP-15）：内容卡片 + 自动生成三组测试骨架 + 数值/行为回归基线表（人口曲线/物种存活率/经济指标）+ 性能回归按内容量缩放 + 内容评审清单（继承/标签/新字段/data_hash/三组测试）；⑤ demo 验证（GAP-18）：定义 `wb_headless scenario` 的输入（种子 + 命令序列）与输出（trace/事件/指标 JSON/固定截图），V0–V4 demo 剧本索引指向 26；⑥ 确定性回归扩展：双实例逐 tick、阶段 checksum、LOD 切换顺序、观察者一致性、回放校验在首个不匹配处停止（OpenFront）、固定种子集 135/136/3271 + 新增固定种子；⑦ 官方入口三剧本（第一分钟 / 第一场意外 / 第一年到数代之后）+ 演出诚实性测试 + 幽灵人口守卫（R-PL §6.4）；⑧ 原型迁移门（DR-06）：引用原型结论须附 fixture + test + 差异说明或 `[原型未迁移]`；⑨ 截图回归 72 张（4 时段×3 缩放×6 视口）保留，按 GPU 驱动族分目录；⑩ 故障注入 8 种 + 覆盖看「两张清单为零」；CI 流水线与 DoD。
- **结构与验收**：保留 §1–§12：§1 七层 + L0/L0'/L8/L9 → §2 三组因果成对 + `FirstDivergence` → §3 四本账与不变量（对齐 `Ledger`）→ §4 固定种子与场景库（更新基线）→ §5 重放确定性命令矩阵 → §6 长跑（20,000 tick/80 年家谱）→ §7 截图回归 → §8 故障注入 → §9 内容质量门与数值回归基线表 → §10 demo 剧本入口（V0–V4）→ §11 CI/DoD → §12 读完必须能回答 → 四节。验收：01 MUST ↔ 测试 ID 对照表完整；每个新章至少 N 条测试 ID 登记在 26；无未标戳前作数字。
- **接口契约**：测试 ID 命名（T/L/H/WG/WX/CR/SA/S/DEMO）；`wb_headless scenario` CLI；指标 JSON schema；`FirstDivergence` 结构；截图矩阵；与 26 的分工（14 定策略/编号/门禁，26 放剧本与用例明细）。
- **禁止**：不保留过期前作基线；不另造 `Ledger`；不把「测试总数」当行为正确；不写「原型已证明」无 fixture；不遗漏 demo 通过→文档更新绑定；不把 L9 内容校验门省掉。

### 2.16 15-经验教训清单（保留+修订｜波次 1｜下限 8000 字）

- **文件**：`15-经验教训清单.md`（452 行 / 9,486 字）。**必改**：C-18、C-19；GAP-01、GAP-22；DR-01/DR-03/DR-04。
- **必读**：R-PL §1–§5、§6.1、§7（DR-01…08）；专题 20（若落盘）；[预扫] §三 Top 30 与 §二 共识 C01–C31；[基线] §2.1 行 15、§5 映射行 15；43 项目 `SUMMARY.md` 的「避坑 Top 3」（经专题 20 或 [预扫] 汇总，不逐份通读）；项目 01-ashfolk（`docs/plan.md` 自述痛点）、02-gaia-maker、06-rim-rs、16-veloren、33-zhulu-rebuild 等反面证据。
- **必须吸收**：① 双层编号（DR-01）：新增 §1.5 根因层 `L-01…L-18`（来自 R-PL §2：双真源/多内核镜像、身份/显示/账本脱节、广度先于深度、验证与数字口径失守等），规则层 `L01–L36` 编号保留并互链；② 按 DR-03 授权修订：保留原编号与证据戳，重写「复盘记录」状态（按 R-PL §4.3 回填已有主锚的条目，无锚的标【复盘记录·待复现】并列最小复现清单，GAP-22）；新增 `L37–L40`（来自调研的通用硬规则：确定性三件套、显式迁移/指纹、事件史持久化、数据校验门禁——按 R-PL §6.1 与 DR-03 命名与证据）；③ 追加 `L37+` 调研教训（可扩到 60–80 条，按「性能/正确性/架构/数据/多人/LLM/工程」分类，每条带 `来源=项目-id/报告节`、反例锚点、规避规则、反例测试、映射铁律/里程碑）；④ 每条新增 `[调研]` 列与 `来源` 列；⑤ C-18：L30「不做 3D」改写为「不做 3D 几何/深度图，但允许 2D 法线光照、视差、体积光（high 档）」；⑥ C-19：抽象乡民/旧火种数字标签更正；⑦ 铁律映射表与里程碑高风险表更新（地精 C-22 修正引用 05 六种 + 可扩展清单）；⑧ 开工前自检 36 问更新；评审引用编号不变。
- **结构与验收**：保留 A–I 九组；新增 §1.5 根因层；每条格式固定「现象/证据 → 根因 → 新项目规则 → 反例测试 → 出处 → 分类 → 映射铁律/里程碑」；新增「调研教训新增区」与「复盘记录最小复现清单」；新增四节。验收：L01–L36 无编号丢失；每条有分类与来源戳；L37+ 每条有项目锚点；无【未找到依据】当事实。
- **接口契约**：教训编号 `Lxx` 被 00/14/16 引用；`L-xx` 只用于根因层；调研教训分类枚举；与 27 决策索引的索引关系；与 14 反例测试名一致。
- **禁止**：不删/改原 L01–L36 编号；不把复盘记录写成已复现；不把 L30 写成「完全不做光影」；不堆无锚点泛泛教训；不遗漏分类列。

### 2.17 16-里程碑路线图（需大改｜波次 3｜下限 5000 字）

- **文件**：`16-里程碑路线图.md`（343 行 / 3,344 字）。**必改**：C-16、C-22、C-27；GAP-03、GAP-14、GAP-18、GAP-02、GAP-13。
- **必读**：R-PL §6.3；R-HL §5.2；R-SA §6.4；R-CR §6.6；R-MM §0（P0–P3）；ART-B §0/§6；X-AT §6.8；[基线] §2.1 行 16、§4.2 GAP-03；专题 20（若落盘）；项目 01-ashfolk roadmap、02-gaia-maker 预热、17-project-alice presimulate 730 天。
- **必须吸收**：① 重排为 **M0–M9 闭环里程碑 + C1–C6 内容里程碑 + A1–A3 美术里程碑 + V0–V4 验证里程碑**（GAP-03）：M0 骨架 → M1 世界生成 → M2 网格/元素/气候 → M3 具名个体+需求+AI → M4 生态账本 → M5 劳动/建造/物流 → M6 聚落/政权/外交 → M7 存读档/确定性/回放 → M8 文化/宗教/历史 → M9 最小可玩闭环（上帝工具/UI/渲染）；C1 物种 40→120→300+、C2 规则/关系/科技/建筑扩表、C3 神话 12–20、C4 文化/宗教/语言/王朝、C5 天气/灾害全谱、C6 Mod/编辑器（联机/LLM 为可选后置）；A1 像素标杆复刻、A2 全资产重绘、A3 光照/材质/动画打磨；V0 垂直切片门（先于广度）、V1 demo 剧本、V2 数值平衡长跑、V3 性能压测、V4 跨平台/发布前一致性；② 每里程碑沿用「目标/交付物/验收/禁止提前做/并行划分」四件套并加「风险/回退或停止条件/工作量估算/对应 GAP 与 C」；③ C-16：所有时间指标改为引用 13 章预算表 + 01（生成预算与冷启动分开命名）；C-22：地精删去，神话引用 05 的 `dragon/kraken/cyclops/roc/jiao/vulture` + 05 扩展清单；④ C-27：并行上限统一（实现期 ≤3 或由 00 定，融合期按主进程 20–32）；⑤ 预热/预演步骤（开局预热 150 周期、presimulate 730 天）纳入 M1/M6 验收；⑥ 垂直切片 `V0` 前置于内容量产；每阶段附 `wb_headless` demo 名（指向 26）。
- **结构与验收**：§1 总览表（M/C/A/V 四组）→ §2 各里程碑卡 → §3 硬依赖图 → §4 通用 DoD → §5 风险与回退 → §6 开工前验收五问 → 四节。验收：无地精；无与 13/01 冲突的时间数字；每个 GAP-03 子项有里程碑承接；每个里程碑有回退条件。
- **接口契约**：里程碑 ID `M0–M9/C1–C6/A1–A3/V0–V4`；与 01 X 系列、13 性能表、14/26 demo 剧本、15 教训映射。
- **禁止**：不保留单线 M0–M14 小世界版；不写「M6 ≥30 物种」为上限；不写未估工作量/回退；不把 V 系列省掉。

### 2.18 17-参考资料与学习清单（需重写｜波次 1｜下限 3500 字）

- **文件**：`17-参考资料与学习清单.md`（220 行 / 4,423 字）。**必改**：C-24；GAP-21、GAP-01。
- **必读**：全部 `reports/*/SUMMARY.md` 的导航与 `EXTRA_INDEX.md` 结构（可抽样，不逐份通读）；`synthesis/themes/EXTRA_INDEX.md`；[大纲] 二/四/五节；[基线] §2.1 行 17、§4.2 GAP-21；R-PL §8；X-SF/X-RA/X-AT/X-WS 的来源与锚点节；ART-B §7；`E:/worldbox/docs/research/` 24+13+2 清单（R-PL 引用）。
- **必须吸收**：① 重写为三层索引：A. 本轮调研证据库（43 项目 `reports/<id>/` + 20 专题 `synthesis/themes/` + 7 分册 `synthesis/volumes/` + 蓝图研究稿 `synthesis/blueprint/research-*.md` / `ext-research-*.md` / `art-baseline-research.md`，并注明各专题状态与「未落盘」）；B. 前作研究文档（`E:/worldbox/docs/research/` 24 份 + 13 + 2，标 `前作 文件` 引用规则，不复制）；C. 外部一手资料（保留已核对条目，补本轮新增 SS14/Robust、DFHack/df-structures、WorldBox 逆向/MCP/zhulu/multiplayer、Veloren、Widelands、Songs of Eons、Thrive、Neighborly、FMG、Project Alice、Bevy 0.20.1 等）；② 每条列 `ID/名称 | 定位 | 技术栈 | 证据等级 | 用于章节 | 关键文件`；核对状态升级流程（未核对→已核对→已失效）；③ C-24：Bevy 版本核对结果（0.18.1 / 0.20.1）写入，未核实外部事实标 `[待验证]`；④ 去除过时「未核对」占位；⑤ 指南与阅读顺序（按 00→01→…→27 或按角色：实现者/美术/内容设计）；⑥ 每条外部链接保留 URL + 访问日期（2026-12-17）。
- **结构与验收**：§1 怎么用 → §2 本轮调研证据库（按主题/章节组织）→ §3 专题与分册索引（含状态）→ §4 前作研究文档 → §5 外部资料（核对状态）→ §6 按章节的必读书单 → §7 核对状态升级流程 → 四节。验收：覆盖 43 项目 + 20 专题 + 7 分册 + 7 蓝本研究稿 + 4 扩展调研；无「未核对」当已核对；引用路径存在（对未落盘的 volumes/themes 标「待产出」）。
- **接口契约**：条目 ID；与 00 §3 文档地图、27 术语/决策索引、各章「调研依据」输出列互引；`reports/<id>/EXTRA_INDEX.md` 入口。
- **禁止**：不复制前作 24 份长文；不把未核对链接标已核对；不遗漏蓝图研究稿与扩展调研；不写死 volumes 内容（尚未产出）。

### 2.19 18-启动提示词（需重写｜波次 4｜下限 2000 字）

- **文件**：`18-启动提示词.md`（49 行 / 1,139 字）。**必改**：C-27；GAP-21。
- **必读**：00/17/16 的 R1 稿（成稿后）；[基线] §2.1 行 18、§7.2 Q-09/Q-12；R-PL §6；[共享] §0–§1；R-CR §6.7（新增一个生物的最小改动路径）；R-MM §0（P0–P3 阶段）；R-PL §6.4。
- **必须吸收**：① 明确标注「R1 仅定稿骨架，R4 由 00 维护者统一重写」，不抢改实现细节；② 路径占位：新仓库尚未建立（`docs/blueprint-2d/` 旧名与新仓库占位说明）；③ 读文档顺序：00 → 01/02/13/12 → 本章 → 专题/分册/证据索引 → 27；④ 工作纪律：铁律、无上限、证据六档、原型迁移门、内容量产/美术标杆/验证轮次纪律、每轮验收五问、决策库/证据索引入口；⑤ 并行上限与 00 一致（实现期 ≤3；融合期按主进程规则），删除「最多 3 个子进程」陈旧绝对写法；⑥ 第一轮汇报格式与回执；⑦ 不包含未定稿的 GAP 承诺。
- **结构与验收**：§1 给实现者的第一指令 → §2 必读顺序与新文档清单（19–27）→ §3 M0 骨架与首轮目标 → §4 工作纪律（8+ 条）→ §5 汇报格式 → §6 给人类操作清单 → 四节。验收：路径不再指向旧名；覆盖 19–27 与决策/证据索引；与 00 不矛盾。
- **接口契约**：只引用 00/01/16/27 的 ID 与路径；不新造字段或常量。
- **禁止**：不写死未定数字；不保留「最多 3 个子进程」绝对约束；不引用不存在的文件；不提前宣告 R4 定稿。

### 2.20 19-元素与网格物理（新增｜波次 3｜下限 6000 字）

- **文件**：`19-元素与网格物理.md`（新建）。**必改/遵守**：A-01、A-02、A-03；GAP-12。**依赖**：03/04/02/12/13 的字段注册表、火/水权威与预算表。
- **必读**：R-WG §4 全部（§4.1–4.11）、§5.4/5.5/5.6、§6、§7.3（WG-35a…35j）、§7.4；专题 03（done，含 `synthesis/themes/03-cellular-automata-grid-physics.md` 与决策 Note）；X-WS §0/§5（Sandboxels 509 元素、48 预设、1,320 反应）；项目 20-powder-toy（`DEEP_DIVE_physics_air_threads.md`：三阶段、CELL=4 粗格、四阈值）、21-sandspiel（`DEEP_DIVE_ELEMENTS.md`/`DEEP_DIVE_FLUID.md`）、22-sands-of-rust、24-alien、01-ashfolk；`prototype/sim-core/src/ca.rs` 与 `results/run1.txt`（CA 实测，标 `[原型未迁移]`）。
- **必须吸收**：① 定位：主世界不做全图像素落沙/瓦片级气压；元素层 = 稀疏覆盖层，4 B/格（或 `ElemChunk` 4.125 B/格），仅活跃 32×32 块 = 4 KiB/块，1024² 全活跃最坏 4 MiB、典型 <0.2 MiB，不占 16 B 热层；② 双层权威：tile 层管地形尺度水/冰/火/植被/流（04 的 `Burns`/`water`/`state` 权威）；元素层管烟/蒸汽/熔岩/油/酸/毒气/沙泥/灰/火花/冰/魔力腐化等；单向桥接，元素层改地形必须走 `WorldMap::edit`；只经 `HeatSources`/`water`/`Burns` 三接口交互；③ 元素表 v1 24 个（目标 64，u8 上限 255）：属性表（密度/相态/热导/比热/燃点/腐蚀/反应标签等）+ 4 阈值相变 + 数据化 `Reaction` 表，禁跨元素硬编码；④ 更新顺序：活跃块空气/热场（`CELL=4` 粗格、双缓冲、3×3 核/散度/梯度/平流/涡量）→ 相变/反应 → 元素 `update` → 移动（奇偶扫描 + `moved` 位图）→ 桥接；随机用 `hash(seed, Elem, cell, tick, salt)`（独立流/确定性）；⑤ 尺度换算 A-03：所有扩散/流动用概率门或冷却 `p=v/40`（水 2 m/s→1/20、熔岩 0.5 m/s→1/80、烟 3 m/s→1/13），参数表逐项附换算依据；⑥ CPU CA 为权威；GPU 仅可选视觉层（20 确定性/快照、21 `Math.random` 破确定性、22 WebGL1 规则上限、24 不可复现 RNG 作为反面）；⑦ 预算：1024² 网格物理 0.5–0.6 ms（活跃元素 ≤64k、粗格 ≤16k/tick，`[设计估算]` 须标），超限按块轮转并记 `elem_backlog`；⑧ 存档：元素层独立分区（`ElemChunk` 稀疏）与 `world_hash` 覆盖；⑨ 与 21 灾害（熔岩/洪水/烟）、与 04 生态（燃烧/灰肥）、与 13 性能（活跃块/预算）、与 10 渲染（水波/粒子/光照仅视觉）的接口；⑩ `Cue::Hazard` 由 21 定义、元素事件写 05 消费；测试 26 条 + 基准 9 项 + 回归种子 7 个 + CI 门禁。
- **结构与验收**：§0 目标与非目标 → §1 定位/双层权威/边界 → §2 `ElemChunk`/`ElemCell`/属性表/元素清单（≥10 个样例完整）→ §3 相变与反应表（≥8 条样例行）→ §4 更新顺序伪代码（5 段）→ §5 粗格空气/热场（CELL=4）→ §6 移动/相变/反应规则（含概率换算表）→ §7 CPU vs GPU 裁决 → §8 与 04/21/10 接口 → §9 预算/分频/活跃块 → §10 存档与 `world_hash` → §11 测试（正/反/边界 26 条）+ 基准 + 种子 → 四节。验收：`p=v/40` 全表可算；`Elems` 数量=24 v1；无跨元素硬编码；预算与 13 一致；原型 CA 数字回填（fixture `sim-core`，标 `[原型未迁移]`）。
- **接口契约**：`wb_world::elem::{ElemChunk, ElemId, ElemProps, Reaction}`；`HeatSources`/`water`/`Burns` 桥接枚举；`SystemId::ELEM`、`SystemId::AIR`（如拆）；存档段（19 独立分区）；`world_hash` 覆盖；与 03 `WorldMap::edit`；与 04 `SPREAD_LUT`；与 21 `Hazard`。
- **禁止**：不把元素层写进 16 B 热层；不做全图逐格落沙/瓦片气压；不让 GPU 做权威 CA；不写「每 tick 移动一格」而不附换算；不把 `HeatSources` 等接口复制到 04/21 正文（只引用）；不省略「非目标」。

### 2.21 20-内容数据大全-生物图鉴与交互规则（新增｜波次 3｜下限 8000 字）

- **文件**：`20-内容数据大全-生物图鉴与交互规则.md`（新建）。**必改/遵守**：A-03、C-07、C-10、C-15；GAP-02、GAP-04、GAP-05、GAP-15。**依赖**：02 数据 schema、04 生态、05 AI、06 人生事件、25 美术。
- **必读**：R-CR 全文（重点 §0、§1 分类学、§2 Schema、§3 DSL、§4 交互矩阵、§6 内容与管线、§7 性能、§8 CR-01…22/OQ-01…12）；R-HL §2.3/§4.5；R-WX §5.2（神话数据）；R-MM §3.2（Mod overlay）；专题 02（若落盘）、10（演替）；X-WS §0/§5；项目 32-worldbox-mcp（`DEEP_DIVE_worldbox_internals_handbook.md`，WorldBox Asset×Library×Trait×Behaviour 量化）、18-cataclysm-dda（1,213 MONSTER/827 `copy-from`）、07-keeperrl（268 生物/111 `inherit`/76 buff/117 法术）、09-goblin-camp（46 `npc_type`）、08-dwarfcorp（33 类/13 群系/10 种族）、23-thrive、14-space-station-14（2,218 原型/继承/partial）、27-neighborly（51 特质）、20-powder-toy（509 元素/48 行为预设/1,320 反应）、ext-worldsim Sandboxels；04/05 草案物种表与状态机。
- **必须吸收**：① 数量目标与分解：首批 40（现有）→ 二批 120 → 三批 300–500；1024² 世界 LOD2+ ≤2,500、LOD3 ≤24；148 个候选生物清单（14 龙/海怪、8 神祇/半神、20 幻想、10 亡灵、10 元素、8 巨兽、8 恶魔、11 智慧种族……原样落表并标来源/档位/稀有度/12 群系分布）；② 分类学：六轴 + 十一大类目 × LOD 0–3 × 数量预算；行为复杂度 LOD 档位与迁移规则；③ Schema：`CreatureDef`（定义头 + 继承/变体/标签 + 12 组字段表）+ RON 主格式 + TOML/JSON 导出；`art` 字段 `{template, palette_series, parts, scale, anims, hit_body}` 引用 25；加载管线 8 步 + 本地化；④ 规则语言：`RuleDef(on, when, then, priority, weight, cooldown, tags, source)` + EBNF + 24 条示例（R-01…R-24，每条标来源）+ 五类规则载体；「数万规则」= 模板×标签展开（20,000–50,000 可求值）而非手写；加载/校验/确定性规则；⑤ 交互矩阵：六类关系语义、稀疏行存储（禁 N×N 稠密）、推导与显式分离、标签倒排 + u64 位集 + `pair_cache` + 事件总线 + 空间桶、`SpreadDef`（疾病/火/文化传播）；与 05 关系表/06 LifeEvent 的衔接；⑥ 内容管线：148 候选 → 物种卡 → RON → `validate()` → 三层门禁（L1 静态/L2 行为三组/L3 数值与性能回归）；平衡区间表；新增一个物种的最小改动路径（≤3 文件、无代码改动）；⑦ 性能：15–35 ms/tick 朴素 → 0.35–0.7 ms/tick（七件套优化；`[设计估算]` 必须标并给换算/基准计划，不得写成实测）；⑧ 与 Mod/overlay、存档 `data_hash`、内容指纹、本地化、图标/素材注册表的关系。
- **结构与验收**：§0 目标/非目标与规模上限 → §1 分类学与 LOD → §2 `CreatureDef` Schema + RON 样板（≥3 个完整物种：普通食草/捕食/神话）→ §3 规则 DSL + EBNF + 24 例 → §4 交互矩阵与查询索引 → §5 传播模型 → §6 候选清单（148 行表或 table+f notes）→ §7 变体/稀有度/群系分布/平衡区间 → §8 内容管线与三层门禁 → §9 新增物种路径 → §10 性能模型与预算 → §11 测试 + 验收 → 四节。验收：`wb_data` 最小原型验证计划（`validate()` 示例输出）；24 条规则可解析；至少 10 个物种完整卡；148 行清单无缺列；「几百种/几万条」有可计算分解（模板×标签×批次数）。
- **接口契约**：`CreatureDef`/`RuleDef`/`SpreadDef`/`Tag`/`RelationKind`/`SpeciesId`/`TraitId`/`LOD` 枚举；`content/creatures/*.ron` 路径约定；`wb_data` 加载/校验 API；与 04 `SpeciesId`/生态字段、05 `Fauna`/状态表、06 `LifeEventDef`、21 `deities`、25 `art`、02 `wb_mod` overlay、12 `data_hash`。
- **禁止**：不写「几万条手写规则」；不把 40 或 148 写成上限；不把 `[设计估算]` 性能写成实测；不发明无锚点项目数字；不在 `RuleDef` 用字符串函数名而无加载期校验；不把脚本 VM 作为主线（RON 主格式，Lua 非主线）；不省略「新增元素/物种改哪些文件」自测题。

### 2.22 21-天气灾害与神话神力（新增｜波次 3｜下限 6500 字）

- **文件**：`21-天气灾害与神话神力.md`（新建）。**必改/遵守**：A-01、A-02、A-03、C-15；GAP-12、GAP-05。**注意**：R-WX 中「每格预算 20 B」与新裁决 A-01 冲突，以 A-01 的 16 B 热层 + 暖层为准，不用 20 B。
- **必读**：R-WX 全文（§0、§1、§2、§3、§4、§5、§6、§7、§8、§9）；R-HL §2.3/§4.5（信仰/文化）；主题 02/15/17（若落盘）；项目 01-ashfolk（灾害/神力）、02-gaia-maker（`CursorAction` 校验）、04-songs-of-foss、05-stella-dei、20-powder-toy、21-sandspiel、22-sands-of-rust、26-worldengine、32-worldbox-mcp（`GodPower` 5 委托）、27-neighborly、25-fantasy-map-generator；05 神话状态机与 04 火模型。
- **必须吸收**：① 天气：全局 `WeatherState`（13 种 `WeatherKind`）+ ≤24 个局部 `WeatherCell`（8 tick 平流、覆盖块级效果），不做逐格流体，1/4 粗格压力场仅可选；天气只改 `moist` 与雪位，不改 `shadow`/基值；环境预算 ≤0.13 ms（`[设计]`）；② 灾害：统一稀疏 `Hazard` + FSM `Pending→Warning→Active→Waning→Recover→Done`；逐种触发/算法/影响/恢复：野火增量（风向量/坡度/余烬/雪阻断，消费 04 火模型）、洪水/海啸、火山、地震、龙卷风/飓风、陨石、干旱/饥荒、瘟疫/蝗灾、雪崩/滑坡；地形改动全部走 `WorldMap::edit`；③ 神力：`CommandKind::Power(PowerOp{power,center,radius,target,strength,aim,params})`，预览与执行共用纯 `resolve`；41 项能力参数表、冷却/上限/回执；借鉴 WorldBox `GodPower` 与 Ashfolk/Stella Dei 工具并给取舍；④ 神话：`deities/faiths/blessings/relics/ruins/dooms.ron`；`Folk→Organized→Cult→Heresy`；`Favor` 驱动自动奇迹/天谴（同一 PowerOp 通道）；Modifier 祝福/诅咒传播；末日为分阶段 PowerOp 脚本；神话召唤复用 05 六种巨兽/扩展清单；⑤ 反馈：`disturb(cell, cause)` 演替与 `ground_mod`；`preparedness/resilience`；难民 `InTransit/Homeless`（对接 06/08）；饥荒→战争输入；瘟疫经贸易回执与难民传播；⑥ 确定性：新增 `SystemId` 12–16（如 WEATHER/HAZARD/POWER/FAITH/DOOM）全 `stream(seed, sys, entity, tick, salt)` 整数；存档段 20–22 与 `world_hash` 覆盖；⑦ 尺度换算 `p=v/40`；⑧ 13 条证据化避坑；60+ 验收用例（天气/灾害/神力/神话/反馈/性能/确定性）→ 在 26 登记编号。
- **结构与验收**：§0 一句话结论/铁律/硬约束 → §1 五层数据流/归属 crate/时间尺度/常量 → §2 天气（状态/生成/影响/耦合/状态机/伪代码/测试）→ §3 灾害（统一模型 + 9 类 + 参数表 + 伪代码 + 测试）→ §4 神力（接口/41 项能力表/冷却/撤销/预览/测试）→ §5 神话（Schema/Favor/召唤/遗迹/祝福/末日/测试）→ §6 生态与文明反馈 → §7 性能与确定性 → §8 对 03/04/05 的修改映射（WX-01…42）→ 四节。验收：`WeatherKind` 13 种与 05 Cue 对齐；9 类灾害各有触发/恢复测试；41 项神力表完整（含冷却/粒度/撤销支持）；`PowerOp` 预览=执行纯函数用例；信仰状态机用例；对 03/04/05 的依赖只引用不重定义。
- **接口契约**：`WeatherState`/`WeatherKind`/`WeatherCell`/`Hazard`/`HazardKind`/`PowerOp`/`GodPower`/`Favor`/`Faith`/`Deity`/`Blessing`/`Doom`；`SystemId::WEATHER/HAZARD/FAITH/DOOM`；`Cue::Hazard`（05 消费）；`Chunk` 不改；存档段与 `world_hash`；与 04 `Burns`/`water`、19 元素桥、08 战争/信仰、06 难民、10/25 天气视觉、11 面板、12/13。
- **禁止**：不写「每格 20 B」；不做逐格天气流体；不让天气改 `shadow`/基础温度；不绕过 `WorldMap::edit` 改地形；不把 LLM 纳入本章（24 章）；不写 41 项神力无参数/冷却；不把 `Cue::Weather(Tsunami/Volcano)` 当合法枚举；不跨章改 03/04/05 正文。

### 2.23 22-宏观历史与涌现叙事（新增｜波次 4｜下限 5000 字）

- **文件**：`22-宏观历史与涌现叙事.md`（新建）。**必改/遵守**：GAP-20、GAP-06；依赖 06/08/16 与 12（事件段）。
- **必读**：R-HL §4.8、§5.2（故事回归 S0–S4）；R-MM §4.6–4.8（LLM 叙事边界，仅引用）；R-PL §3（K-09 观察者「原因可查」）；专题 16（若落盘）；项目 27-neighborly（`DEEP_DIVE_social_events_story.md`：`LifeEvent`、双历史、`to_json`/SQL 导出、无 Story Sifting）、03-worlds（`DEEP_DIVE_macro_civ_events.md`：事件排程/瞬态事件不入档反面）、36-df-structures（`DEEP_DIVE_df_object_model_handbook.md`：`history_event` 134 类/`world_history`/`history_event_collection`）、25-fantasy-map-generator（`pack.events` 五类二分插入 + remap）、28-cultivation-world-sim（SQLite 四表 + 观察者视角重写 + `StoryEventService` 概率扩写≠sifting）、33-zhulu-rebuild（断代史/评语进快照）、35-dfhack（EventManager 轮询差分）、37-procgen-links（DF 演讲命中 0）；X-WS（DF Legends 拒绝重试、Aevum 因果锥、观察即提交）。
- **必须吸收**：① 定位与边界：本章管「世界/政体/聚落/家族/个人」事件史的持久化、编年史、观察者投影与故事筛选；与 06 个人史 `Event`、08 `ChronicleEntry`、12 存档段对齐（06/08 的字段名以它们为准，本章定义索引/筛选/投影层，不另造 `Event`）；② 事件史 append-only：`HistoryEvent{event_id u64, tick, kind, actors, place, cause_event_id: Option, importance u8, tags, facts_hash, narrative_ref}`；事实（进 `world_hash`）与叙事文本（不进 `world_hash`）分离；③ 编年史分层（个人/家庭/聚落/政体/世界）+ 十年裁剪 + 因果链（`caused_by`/`led_to`）+ 重大事件只向 1 跳亲密关系投影、读取时按观察者重写（ cultivation 模式，标注 1 跳为已知局限）；④ 重要性评分：稀有度/中心度/后果/波及数（0–100，整数）；⑤ 故事筛选 StorySifting：**42 份材料零实现，自建模块**——模式 DSL（角色约束/时间窗/事件序列/因果链）、过滤器、评分、模板叙事（保留 event id 引用）；明确与 28 的 `StoryEventService`（概率扩写）不同；⑥ 宏观历史三路线取舍：每 tick 阶段为主干；远区改为「起因处预约事件」（`schedule_event` 不变量，X-WS WS-09）+ 因果链编年史；DF 式「生成→校验→拒绝重试」只用于开局历史生成，并给校验规则；⑦ 生成期历史与运行时历史边界；⑧ LLM 钩子：只读事件史、输出 `NarrativeLog` 候选、模板 fallback、必落档（详见 24）；⑨ 性能：append-only 缓冲 + 批量压缩 + 索引（按角色/时间/地点），预算入 13；⑩ 测试：10 年故事回归 S0–S4（0→40,000 tick 逐阶段必发事件 + 不变量 + 指标 JSON）、投影一致性、压缩后查询等价、确定性排序（同 tick 多事件按 event_id）、`[未运行]` 标记。
- **结构与验收**：§0 目标/非目标与边界 → §1 `HistoryEvent`/`EventKind` 分类（≥30 类粗分类引用 DF 134 类）→ §2 因果链与预约事件不变量 → §3 编年史分层/裁剪/索引 → §4 观察者投影 → §5 重要性评分 → §6 故事筛选（DSL 语法 + 至少 12 条模式样例 + 评分 + 模板）→ §7 生成期历史（校验/拒绝重试）→ §8 与 06/08/12/24 接口 → §9 性能与预算 → §10 存档与 `world_hash` → §11 测试（三组 + 故事回归 + 基准）→ 四节。验收：每条模式样例有输入事件序列→输出故事卡；`world_hash` 只覆盖 facts；投影读取不复制记忆数组；S0–S4 剧本指向 26；压缩后查询等价用例。
- **接口契约**：`HistoryEvent`/`EventLog`/`ChronicleEntry`/`StoryPattern`/`StoryCard`/`ImportanceScore`/`ObserverView`；`Fact` vs `Narrative` 标志；存档段（事件史/编年史/叙事索引）；`wb_core::sys::SystemId::CHRONICLE`；与 06 `Event`/`parent_event_id`、08 `ChronicleEntry`、12 `world_hash`、16 V1–V4、24 `NarrativeLog`、26 用例编号。
- **禁止**：不写 Story Sifting 已被某项目实现（零实现，自建）；不把 28 的扩写当筛选；不把 LLM 叙述当事实；不复制 06/08 的事件结构；不把瞬态事件当历史；不写「无裁剪/无索引」的无限增长方案；不把 `[未运行]` 写成通过。

### 2.24 23-多人联机与Mod架构（新增｜波次 3｜下限 5500 字）

- **文件**：`23-多人联机与Mod架构.md`（新建）。**必改/遵守**：C-06、C-08、C-06 专题/裁决脚本五条硬约束、DR-07；GAP-24、GAP-04。**定位**：01 的 SHOULD/可选架构扩展，不写进 MUST 主线。
- **必读**：R-MM §0、§2 全部、§3 全部、§5.2/§5.4、§5.6；专题 14/13（若落盘；14 有 note）；项目 34-worldbox-multiplayer（King/Follower 单权威、epoch、30s 对账、94 处 Harmony 反例）、31-neomodloader（事务式启用计划、两段式加载、Roslyn 运行时编译、资源覆盖、`SerializedCustomData`）、12-mindustry（`DEEP_DIVE_netcode_entityc.md`：服务端权威 vs 同步随机种子被否、内容哈希）、13-widelands（`DEEP_DIVE_economy_lua_network.md`：逻辑线程/SyncWrapper/回放/Add-on）、14-space-station-14（YAML 继承/partial/`migration.yml`）、16-veloren（rtsim/RegionMap）、19-citybound（Actor 被否）、33-zhulu-rebuild（补丁登记/回滚）、35-dfhack/36-df-structures（结构 IDL/协作暂停）、32-worldbox-mcp（反射 API 非长期契约）、06-rim-rs（`--play`）；X-WS（OpenFront 零依赖 core/哈希回放）。
- **必须吸收（联机）**：① 路线：P0–P1 单机确定性；P2 默认「主机排序的确定性合作锁步」（客户端只发意图 → 排序者赋 `seq/commit_tick` → `CommandBatch` 广播 → 各端重算）+ `wb_save` 快照 cut-over 重连；备选权威主机状态镜像；不做 P2P、预测回滚、默认状态同步；② 命令模型：`Command` 增 `commit_tick/issuer`，来源由 `Issuer` 承载（`Issuer::{Local, Player, Mod, Narrative, Replay}`；**以 R0 v0.3 为准**：`CommandKind` 仅表动作类型，不得复制 `{Player,Mod,Narrative,Net}`，〔R0:C-03/TYPE-15〕）；客户端只发意图；`invalidate{Resync,Handover}`；③ 校验与 desync 诊断：**以 R0 v0.3 为准**：每 50 tick 轻量 `StateHash` + 低频全图 `world_hash`（默认 400 tick/命令驱动 `HashCadence`，M-08-2）+ `PartsHash` + `SyncRing` + `.wbd` 证据包；失步只重同步失步端；快照独立 lane + 缓冲重放 + `epoch` 门控；④ 时间加速/暂停同步、断线重连与中途加入、专用服（可选）、配置项、测试/验收用例（含 `net-loopback`）、风险与不做什么；⑤ 明确 34-worldbox-multiplayer 的「不是确定性帧同步」边界与 12-mindustry 服务端权威校验的对照。
- **必须吸收（Mod）**：⑥ 数据驱动 Mod：RON overlay 五阶段（Register → Load（继承/延迟引用）→ Patch（拓扑序 + interactions）→ Finalize 校验 → Hash）；补丁操作 `Replace/Merge/Append/Remove/Relative/When`；**以 R0 v0.3 为准**：多父继承 last-wins（M-08-3）、`PatchOp` 专指 `wb_mod` 闭集补丁操作（M-08-6）；热重载三档；内容 ID 命名空间与冲突策略；⑦ 脚本扩展：**以 R0 v0.3 为准**：P2 数据行为 DSL；`wb_script` **保留名、不创建**（I-01 B adopted，C-lite/D deferred）；`BUD-SCRIPT` 当前 0，若 P3 重访通过按 M-05 条件预留 ≤0.4 ms（wasmi 为确定性默认、wasmtime 仅离线/竞技场加速、Rhai ≤~20 次/tick），不进 13/23 主线预算，Lua 非首选；脚本五条硬约束（裁决 C-04：只扩展四类、热路径不调脚本、不改世界不持引用、只读快照/派生 RNG/限时限调用沙箱/降级、VM 只做离线评估）；`FreqSpec` v0.3 增 `sym`/`enabled`（Mod 系统 `MOD(id)` `0x8000–0xFFFF` 经 `freq.ron` overlay 登记，未声明不得调用模拟随机）；⑧ 引擎内建订阅点 H01–H19 清单 + 只读视图 + 命令出箱 + 预算 + 异常隔离；内建扩展与调试面替代 WorldBox 反射；⑨ 版本兼容/存档（**以 R0 v0.3 为准**：段 0–22 现行表；`mods` 段 17、`patches` 段 19、`mod_data` 段 20〔R0:C-03/SAVE-17/19/20〕与 `ModId+DataVersion+Data`、内容包清单）、沙箱、资源覆盖；⑩ 对照 31/12/13 的治理（新下载默认禁用、事务式启用/失败回滚、依赖求解、确定性排序、稳定公开 API）。
- **结构与验收**：§0 结论/范围（含 P0–P3 定位、非 MUST）→ §1 联机路线选型与最强论据 → §2 同步状态清单/命令模型/校验与重连/时间控制 → §3 Mod 分层与 overlay 五阶段/补丁操作/热重载 → §4 脚本扩展与五条硬约束 → §5 钩子清单 H01–H19/只读视图/沙箱 → §6 版本/存档/哈希/资源覆盖 → §7 架构图/配置/伪代码 → §8 测试（net-loopback、desync 注入、overlay 场景、补丁冲突、热重载回滚、Mod 存档）→ §9 风险与不做什么 → 四节。验收：`net-loopback` 回放用例；overlay 五阶段样例（至少 3 个补丁操作）；H01–H19 表；MM Must 条目（MM-01…09/11/14/15）落到本节。
- **接口契约**：`Command{commit_tick,issuer}`/`CommandBatch`/`invalidate{Resync,Handover}`；`ModManifest`/`PatchOp`/`OverlayStage`；`HookId H01–H19`；`wb_api/wb_mod/wb_net` crate（**`wb_script` 保留名不创建**，以 R0 v0.3 为准）；存档段 17/19/20（以〔R0:C-03/SAVE-*〕现行表为准）；`StateHash`/`world_hash` 与 `PartsHash`（M-08-2）；`net-loopback` CLI；与 02/12/22/24/01。
- **禁止**：不把联机/Mod 写成 MUST 或 P0；不写 P2P/默认预测回滚/默认状态同步；不把 Lua 写成首选 VM；不把 WorldBox 反射 API 当长期契约；不写「只关 AI 不封写入口」；不复制 R-MM 长表到本章而不给接口；不新增未登记 `SystemId`/存档段。
- **【R0 v0.3 校准（2026-12-18）】**：本卡中与 R0 v0.3 冲突的旧表述一律**以 R0 v0.3 为准**——`CommandKind` 不复制来源（来源由 `Issuer` 承载，TYPE-15）；`wb_script` 保留名、不创建（CRATE-06；无 P3 可选 WASM 作为当前范围；BUD-SCRIPT 当前 0）；周期校验用轻量 `StateHash`（每 50 tick），全图 `world_hash` 仅低频 `HashCadence`（M-08-2）；锁步门控与按档快照/超时/`D` 见〔R0:C-03/NET-01〕；多父继承 last-wins（M-08-3）；`PatchOp` 命名消歧（M-08-6）；存档段 0–22 以 §3.4 为唯一权威。

### 2.25 24-LLM叙述层可选架构（新增｜波次 4｜下限 4500 字）

- **文件**：`24-LLM叙述层可选架构.md`（新建）。**必改/遵守**：裁决专题 06 C-04（LLM 同理条款）、DR-06/07；GAP-16。**定位**：可选 crate、默认关闭、不进 MUST。
- **必读**：R-MM §0、§4 全部（§4.1–4.8）、§5.2/§5.4/§5.5、§5.6；专题 17（若落盘）；项目 28-cultivation-world-sim（`DEEP_DIVE_llm_worldsim_patterns.md`：候选 ≤20、`can_possibly_start`/`commit_next_plan`、`test_mode`、决策边界锁）、29-phos（双层 clamp、`PendingConsequence`、记忆前缀）、30-worldbox-llm（`DEEP_DIVE_lineage_28_29_30.md`：双 System 隔离、钳制→继承→0、无持久化/无鉴权死路径）、33-zhulu-rebuild（AI 史官异步队列/熔断/必落档/模板兜底）；22 章接口。
- **必须吸收**：① 定位与边界：只做叙述/外交表演 + 独立裁判/命名/低频提案；不做规则裁决、不直接改世界、不持世界锁；可完全关闭（`--no-llm` 默认）；② 三层分离：`Fact`（进 `world_hash`）/ `Narrative`（进存档段 21，不进哈希）/ `Proposal·ExternalInput`（录制，段 22）；提案 → `Adjudicator`（规则）→ 事件日志；双 `System` 隔离（人格/内容 vs 输出格式契约）；候选集 ≤20；schema 校验 + 双层钳制 + 告警；③ 失败封闭：`test_mode` 确定性 fallback、模板 fallback、超时/并发信号量/预算熔断、未知任务 fail-closed、绝不触网测试；LLM IO 仅在决策边界/事件/任务完成后，不持锁（prepare 持锁 → LLM 无锁 → commit 持锁）；④ 离线可复现：录制键 = `blake3(task + schema + template + 规范化上下文 + 模型 + 参数)`；回放 = seed + 命令 + 外部输入（`--llm-replay`）；`schemaVersion`；摘要/记忆前缀入快照；⑤ 接口 schema：提案输入/输出、`NarrativeLog`、`NarrativeProposal`、`AdjudicationResult`、`ExternalInput` 录制格式；⑥ 成本预算/并发/超时/重试/降级表；安全与内容治理（提示注入、越权、敏感内容、数据外发）；⑦ 28/29/30 死路径清单 + 四项共同空白；⑧ 测试：录制回放逐字节一致、`test_mode` 全局长跑、schema 违规拒绝、超时 fallback、预算熔断、并发不串世界；⑨ MM 接口衔接（02 crate `wb_narrative`、12 段 20–22/D9–D11、00 铁律、16 后置 P3）。
- **结构与验收**：§0 定位与开关 → §1 不变量（事实/叙事/提案三层）→ §2 架构与数据流（含 ASCII 图与伪代码）→ §3 接口 schema（RON/JSON 样例各 ≥2）→ §4 裁决与钳制/候选集/双 System → §5 录制/回放/`test_mode`/`schemaVersion` → §6 成本/并发/超时/熔断/降级 → §7 安全与内容治理 → §8 与 12/22/02/16 衔接 → §9 测试与验收 → §10 风险与死路径 → 四节。验收：`--llm-replay` 用例；`test_mode` 整局无网络可跑；录制键可复算；`Narrative` 不进 `world_hash` 脚本断言；无「LLM 直接写状态」接口。
- **接口契约**：`NarrativeProposal`/`NarrativeLog`/`AdjudicationResult`/`ExternalInput`/`LlmTaskKind`/`Budget`；存档段 21/22；`--llm-replay`/`--no-llm`；`wb_narrative` crate；与 22 `StoryCard`/`HistoryEvent`（只读事件史 + 写叙事）、12 哈希排除、02 线程/依赖、23 命令。
- **禁止**：不把 LLM 写成 MUST 或默认开启；不让 LLM 直接改状态/裁决/持锁；不把 `sanitize` 做成全量替换状态（改 prev 键并集合并 + 别名表 + delta 钳制）；不省略模板 fallback；不把失败静默归零当目标（须告警 + 重试 + 记录）；不省略安全/成本；不把 `Narrative` 写入 `world_hash`。

### 2.26 25-美术素材规格与像素动画管线（新增｜波次 3｜下限 6000 字）

- **文件**：`25-美术素材规格与像素动画管线.md`（新建）。**必改/遵守**：C-17、C-21、C-18、C-25；GAP-14、GAP-17。**依赖**：10（渲染/像素圣经）、11（图标）、20（物种 art 字段）。
- **必读**：ART-B 全文（§0、§2–§7）；X-AT 全文重点 §2–§7、§8（AT-01…32、Q-AT-01…10）；X-RA §4、§5、§6、§8、§9；专题 19（若落盘）；项目 02-gaia-maker（图集/角块）、01-ashfolk（增量帧/渲染 LOD）、12-mindustry（30×30 块缓存）、04-songs-of-foss、25-fantasy-map-generator；`prototype/render-demo`（源码与基准规格 B1–B12）；草案 10 §7/§8、11 §5。
- **必须吸收**：① 观感定位：16 px/格为基线，不默认 2×；「高精度/星之海/ProMax」= 低像素密度 + 极高内容量 + 黑描边 + 可换色组合 + 9 阶 hue-shift + 5 级明度 + 左上光 + 克制抖动 + 光照/粒子/后期（8 个可测维度）；明确「不做 3D 几何/深度图，允许 2D 法线光照、视差、体积光（C-18）」；② 素材规格：瓦片 16×16、人物 16×24（高精度档候选 24×36/32×48 列可选，不改轴）；巨兽分档（如 16×16 / 32×32 / 32×48 / 64×48）按体型而非统一上限；建筑按占地×密度；`{template, palette_series, parts, scale, anims, hit_body}` 五轴复用；③ WorldBox ProMax 实测基线表（8×8 瓦片、8–10 px 单位、28×28 图标、23–34 px 建筑、185 瓦片/71 唯一、52 表型/5 色阶、88 旗色、116 特质、350+ 神力、10 时代）作为对照，不照抄素材；④ 过渡帧：dual-grid 16 帧/生境 = 416 + blob 水/岸/崖 141 + 高频 24 ≈ 580 帧；地形过渡与细节密度量化；⑤ 动画默认表：10 fps（100 ms；12 fps 漂移）、idle 4–6、walk 8–12（8/6/4 步态与 contact/down/pass/swing）、3 向 + 镜像、攻击 5 帧（hit 事件对齐裁决）、death 3、hurt/swim/fly/神话状态；俯视 walk 4/run 8；逐帧时长 + `events`（命中/音效）；距离驱动步态 1.4 m/s ≈ 11 帧/s；锚点/切片 pivot/禁 trim + 统一 anchor/禁旋转；⑥ Aseprite 工具链：主路线 Aseprite（$19.99/人，EULA 禁再分发二进制，作品归作者，v1.3.18.7）+ 自研 `pack_atlas`/检查器；零预算 Pixelorama（MIT）/LibreSprite（GPL-2.0）；CLI 命令写全；json-hash 元数据字段；构建期烘焙 `atlas.png + ron`；PixelLab 等 AI 仅草稿并登记/披露；⑦ 许可：白名单 CC0 / OGA-BY / CC-BY 4.0；CC-BY-SA、GPL 默认禁；CC-BY-NC 禁；itch 免费包≠可商用；Lospec 无统一许可；严禁商业游戏素材（WorldBox/星之海/星露谷等），只学原则；许可核查五步法 + 记录模板；⑧ 量产管线：一个模板 N 色系 × 部件拼装（LPC 模式 10 类部件、zPos/priority、逐图 credits）；T0–T3 分级：300 种 ≈4,060 帧 ≈1.5–2.5 页 2048²，约 1,470–2,610 人时（`[估算]`，±50%）；`make art` 流水线；目录/命名/ID/元数据 schema；变体/成长阶段/稀有度/季节/群系矩阵；注册表驱动 + CI 校验（漏图=构建失败）；⑨ 图标：由注册表派生（约 128+ → 400+），WCAG 对比（图形 3:1、文字 4.5:1）、色盲/24 px 测试；⑩ 验收：M-01…M-28 指标表 + 三道闸（静态检查/AI 只读审批/人工对照）+ 5 个自动测试。
- **结构与验收**：§0 定位、观感目标与「学原则不抄素材」→ §1 8 维观感与量化指标（M-01…M-28）→ §2 瓦片/角色/建筑/巨兽/图标尺寸规格表 → §3 调色板/明度/抖动/描边/光照规范 → §4 过渡帧（dual-grid 与计数）→ §5 动画状态表/帧率/事件帧/锚点 → §6 工具链（Aseprite/CLI/替代/打包）→ §7 许可与准入（白名单/禁例/五步法）→ §8 批量生产管线（模板/换色/部件/程序化变体/AI 草稿三道过滤/目录/ID/元数据 schema/PR 审查）→ §9 工作量与分级预算 → §10 注册表驱动 CI 校验 + 验收流程 → 四节。验收：M-01…M-28 可测；过渡帧总数 580 计算式；300 种帧数/工时估算表；许可白名单与禁例表；`make art` 步骤可执行；无「未核实外部尺寸」当事实（标 `[待验证]`）。
- **接口契约**：`ArtDef{template, palette_series, parts, scale, anims, hit_body}`；资产目录 `assets/...` + 元数据 RON（frame/rotated/trimmed/spriteSourceSize/sourceSize/duration/anchor/events）；`IconId`；`AnimState`/`AnimEvent` 与 10 一致；`palette` 64 色唯一；纹理预算 64/128 MiB 引用 13；与 10、11、20、26（截图/素材校验用例）、02。
- **禁止**：不写「默认 2× 高精度档」与基线矛盾；不照搬商业游戏原图/素材；不使用 CC-BY-SA/GPL/NC 素材作默认；不把 AI 生成图直接入库不登记；不写「每瓦片手绘高度图」而不给流程/工时；不把 64×48 当统一上限；不复制 10 的完整像素圣经（引用 10，本章补规格/管线/许可/验收）。

### 2.27 26-Demo与逻辑验证用例集（新增｜波次 4｜下限 5500 字）

- **文件**：`26-Demo与逻辑验证用例集.md`（新建）。**必改/遵守**：GAP-15、GAP-18；依赖全部章节的「验收与测试」节（波次 4 收口）。
- **必读**：R-SA §6.2–6.5、§7.5；R-HL §5.1–5.4（H-01…H-39、S0–S4）；R-WG §6（26 条用例、9 基准、7 回归种子、CI 门禁）；R-WX §2.9/§3.14/§4.8/§5.8/§7.5（60+ 用例）；R-CR §6.6；R-PL §6.4；专题 20（若落盘）；项目 13-widelands（`regression_test.py` 模式）、17-project-alice（`determinism_tests.cpp`/`headless_run`）、06-rim-rs（`--play`）、33-zhulu-rebuild（零依赖测试运行器）、23-thrive（benchmark）；`prototype/sim-core/results/run1.txt`（基准与校验项）；各章 R1 稿的「验收与测试」节。
- **必须吸收**：① 定位：本章是「可运行用例与 demo 剧本总索引 + 模板」，不重复各章理论；14 定策略/编号/门禁，26 放剧本与用例明细与执行入口；② demo 剧本定义：`wb_headless scenario <name> --seed <s> --ticks <n> --out <dir>` 输入 = 种子 + 命令序列（固定顺序）；输出 = trace + 事件日志 + 指标 JSON + 固定截图；V0 垂直切片门（先于广度）、V1 demo 剧本（投放→观察→神力→存档→读档）、V2 故事回归（火种→村落→国家 0→40,000 tick，S0–S4 逐阶段必发事件 + 不变量 + 指标）、V3 生态/火/灾害回归、V4 美术/截图/性能+跨平台（与 16 的 V0–V4 编号一致，若不一致以 16 为准并在本章映射表对齐）；「demo 通过 ↔ 文档更新」绑定；③ 用例编号总表：`T/L`（06/14/07 原编号保留）、`H-xx`（06/07/08）、`WG-xx`（03/04/19）、`WX-xx`（21）、`CR-xx`（20）、`SA-xx`（02/05/09/13/14 引用，不重编）、`AT-xx`/`M-xx`（25）、`EV-DEMO-xx`（demo）、`S-xx`（故事回归）；每例固定字段：`ID | 前置 | 操作（命令行/输入）| 期望（断言/事件/指标）| 三组类别（正/反/边界）| 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状（未运行/原型通过/实现后待跑）`；④ 必含用例子集：DA（确定性：双实例逐 tick、阶段 checksum、LOD 切换、观察者一致性）、SA（守恒：四本账/种群/物料/能量）、PF（性能：基准表 + 阈值 + 主机/配置 + content tier）、CN（内容校验门：L1/L2/L3）、ST（故事回归）、AR（截图矩阵 4 时段×3 缩放×6 视口）、FT（故障注入 8 种）；⑤ 基准用例表（引用 13 的 `bench_*`，含原型实测数字与 fixture，标 `[原型未迁移]`）；⑥ 覆盖矩阵：01 每条 MUST → 用例 ID；每个 GAP → 验收用例；每个新章 → ≥3 组三组测试；⑦ 失败诊断：`FirstDivergence`、输出目录结构、复现命令；⑧ 目录约定：`demos/`、`cases/`、`fixtures/`、`screenshots/`、`reports/bench/`；CI 命令与门禁；⑨ 现状诚实：未运行的一律 `[未运行]`，原型只跑过的标 `[原型通过]` + 路径；不得编造用例数/通过率。
- **结构与验收**：§0 定位与用法 → §1 demo 剧本（V0–V4 各含命令、输入、期望、输出、通过判据、当前状态）→ §2 用例总索引（大表：按章分组，可放 fusion-notes 并在主文件给摘要 + 链接）→ §3 覆盖矩阵（MUST/GAP/章节 → 用例）→ §4 基准与性能用例 → §5 截图回归矩阵 → §6 内容门禁用例 → §7 故障注入 → §8 输出格式（trace/事件/指标 JSON schema）→ §9 CI 入口与执行顺序 → §10 失败诊断与复现 → 四节。验收：每个 01 MUST 至少 1 个用例 ID；每个新章 ≥1 组三组测试登记；`wb_headless scenario` 命令名与 14 一致；无伪造通过状态。
- **接口契约**：用例 ID 命名；`ScenarioFile{rng_seed, commands[], ticks, assertions[], expect_events[], metrics[], screenshots[]}`；`MetricsReport` JSON schema；`TraceEvent`；目录路径；`wb_headless` 子命令；与 14/16/20/13/01/21/19。
- **禁止**：不重复抄各章理论；不把「测试数」当覆盖；不写「全部通过」而无运行记录；不新增与 14 冲突的编号体系；不把 `[未运行]` 写成通过；不遗漏 01 MUST 覆盖矩阵。

### 2.28 27-术语表与决策记录索引（新增｜波次 4｜下限 4500 字）

- **文件**：`27-术语表与决策记录索引.md`（新建）。**必改/遵守**：GAP-01、GAP-23、GAP-22；DR-01/DR-04。**依赖**：全部章节的「调研依据/决策记录/开放问题」节。
- **必读**：`synthesis/TERMINOLOGY_GLOSSARY.md`（T01–T158、K1/K2）；[裁决] 全文（A-01…A-03、DR-01…08、专题 06 C-01…04）；[预扫] §一 G01–G22、§二 C01–C31、§三 Top 30；[基线] §3.2 C-01…27、§4 GAP-01…24、§7 开放问题；各研究稿的修改建议与开放问题清单（R-WG WG/Q-WG、R-HL HC/Q-HC、R-CR CR/OQ、R-WX WX/Q、R-SA SA/Q、R-MM MM/O、R-PL PL/DR、X-SF SF、X-RA RD、X-AT AT/Q-AT、X-WS WS/Q-WS）；ART-B 修改清单；28 章 R1 稿的决策记录。
- **必须吸收**：① 定位：本章是全项目「术语总表 + 决策记录索引 + 冲突/GAP/建议 ID 台账」，00 §7/§8 只保留精简术语（≥40–80 条）与 owner 表并指向本章；② 术语总表：完整采用 [术语] T01–T158（统一词/英文/定义/别名/反例/owner 章），**不重排既有编号**，新增条目追加 T159+（候选：`ElemChunk`、`HeatSources/water/Burns` 桥、`CellFields`、`FlowDir/level/RiverClass`、`StageSeeds/gen_version`、`SPREAD_LUT`、`Wake::Path`、`PathRequest`、`LifeEventDef`、`MoodState`、`MemorySlots`、`Health`、`DeathCause` 统一、`Location::Consumed`、`Ledger`、`TerritoryField/ProminenceCell`、`Market/Price/Coin/Tax`、`Faith/Favor/Deity/Blessing/Doom`、`WeatherState/WeatherCell/Hazard`、`PowerOp/GodPower`、`HistoryEvent/ChronicleEntry/StoryPattern/StoryCard`、`NarrativeProposal/NarrativeLog/ExternalInput`、`ModOverlay/PatchOp/HookId`、`LOD L0–L3`、`inter-Field` 等）；每条带 owner 章与反例；③ 决策记录索引：D-xx（ADR 式：编号/决定/被否方案及最强论据/重访触发/影响章节/来源/状态 accepted/rejected/superseded），汇总 00 与各章 `## 决策记录`，不得只索引不写内容（至少给一句话决定 + 链接）；④ 冲突台账：C-01…C-27 + A-01…03 + 专题 06 C-01…04 + DR-01…08 → 裁决结果/owner 章/状态（已关闭/遗留）；⑤ GAP 认领矩阵：GAP-01…24 → 主责章/节/验收用例/状态（闭合/部分/不做+理由）；⑥ 研究修改建议台账：每个 ID 系列 → 章节 → 采纳/部分/否决 + 理由；⑦ 数字台账：只引用 `evidence-ledger.md` 的 EV-xx 与六档戳规则，不重复造数；⑧ 开放问题总表（跨章 [待裁决]）与维护协议（谁能改、何时升版、如何索引新 D/T 条目）；⑨ 与 00/17 的互链。
- **结构与验收**：§0 用法 → §1 术语总表（按 A–I 分组沿用 [术语]；新增区单列）→ §2 禁用词对（沿用 K2 并补新增）→ §3 决策记录索引 D-xx → §4 冲突裁决台账 C/A/DR → §5 GAP 认领矩阵 → §6 研究建议采纳台账 → §7 数字台账入口与六档戳速查 → §8 开放问题总表 → §9 维护协议与变更记录 → 四节（自身也遵守）。验收：脚本检查 D-xx 唯一、C/GAP 全有归属、每个术语有 owner；T 编号未重排；新增术语与各章用词一致（grep 反例）。
- **接口契约**：D-xx、Txx、C-xx、GAP-xx、EV-xx 编号规则；术语 owner 章；与 00 §2.1/§7/§8/§9、17 索引、各章决策记录、14/26 测试 ID、evidence-ledger。
- **禁止**：不改 [术语] 原文件（只索引 + 新增区）；不重排 T 编号；不丢 GAP（包括标「不做 + 理由」）；不把被否方案删掉；不重复定义字段/常量；不把未关闭的 C 写成已关闭。

---

## 3. R1 波次编排建议

### 3.1 前置条件（主进程，波次 0）

在派出任何 R1 子进程前，主进程应完成或明确授权口径：

1. 落盘 `synthesis/blueprint/DECISIONS-BASELINE.md`（或等价 R0 裁决）：确认 [裁决] 的 A-01、A-02、A-03、DR-01…08、专题 06 C-01…04 与 [基线] §3.2 的建议裁决（尤其 C-04、C-05、C-07、C-08、C-11、C-12、C-15、C-16、C-19、C-20、C-23、C-26）。
2. 建 `synthesis/blueprint/evidence-ledger.md`（EV 骨架，用 R-PL §4.2）与 `CHANGES-R1.md`/`iteration-log.md` 骨架。
3. 冻结四张表的最小版本：每格字段注册表（A-01）、`SystemId` 总表（C-08）、性能预算总表（13 §1.3 口径）、类型登记簿 owner 表（C-07）；统一确定性口径（C-02 案 A）。
4. 决定 Bevy 版本（C-24：0.20.1 或 `=0.18.1`）、内容规模数字（Q-04）、联机/LLM 定位（Q-06/Q-07，建议 SHOULD/可选）。
5. 决定是否启用 `exp/r1-<slug>` 实验分支；若启用，给出每章分支名与工作目录。

### 3.2 波次表（可并行组）

| 波次 | 章节（可并行） | 依赖与说明 |
|---|---|---|
| 波 0（主进程） | 前置 1–5 | 无子进程；冻结契约与口径 |
| 波 1（基座，6 并行） | 01、02、12、13、15、17 | 弱领域依赖；产出 X 系列、crate/类型登记簿、存档/SystemId/哈希、预算/分频、教训总账、证据索引；其他章先读这 6 章的骨架契约（可先发草案约定） |
| 波 2（领域主干，9 并行） | 03、04、05、06、07、08、09、10、11 | 03↔04 共享字段注册表/水文/风场；05↔06 共享 `Where/Presence`/需求尺度/`kill`；07↔08 共享物品/市场；10↔11 共享调色板/图层/图标；09 独立；必须引用波 1 契约，不重定义 |
| 波 3（新增第一批 + 依赖领域，7 并行） | 14、16、19、20、21、23、25 | 19 依 03/04/02/12/13；20 依 02/04/05/06；21 依 03/04/05/06/08/19（19 可先给接口）；23 依 02/12/13；25 依 10/11/20（20 可先给 `art` 字段）；14 汇总 02–13 测试节；16 汇总 01/13/14/15（14 可先给策略） |
| 波 4（依赖合成 + 索引，5 并行） | 22、24、26、27、00（+18 占位） | 22 依 06/08/16/12；24 依 12/22/23；26 依全部章节验收节；27 依全部决策记录/术语；00 最后改，汇总七张表/文档地图/变更记录；18 只做占位骨架（R4 定稿） |
| 波 5（主进程收口） | 汇总、差异报告、R2 派发 | 合并 CHANGES-R1、跑一致性脚本、生成 `synthesis/qa/R1-interface-diff.md` |

**同波并行注意**：同一波内不得互改文件；跨章接口以 owner 章现有草案 + 本任务书 §2 的「接口契约」条为准；若依赖章尚未产出，用接口占位（写 `见 NN 章 §x（R1 进行中）`），并在章内 `## 开放问题` 记「待对照」。若不启用分支，同波多子进程写同一草案目录不会文件冲突（每章只写自己的文件），但 [INBOX] 并发追加需谨慎。

### 3.3 与专题未完成的衔接策略

现状：03、06 已完成；01、04、07、10、12 有初稿但状态 dispatched；其余专题尚未落盘。策略：

1. **不等待**：R1 不阻塞于 20 专题全部完成；按 §1.1 降级读法使用研究稿 + 项目证据。
2. **三级证据**：专题 done → 直接引；专题初稿 → 标 `[专题初稿·待复核]`；无专题 → `research-*.md` + `reports/<id>/ESSENCE.md` + 必要 `REPORT.md`/`DEEP_DIVE` 节（禁止只用 SUMMARY 支撑参数/机制）。
3. **R1.5 专题回填**：专题完成后，主进程可派轻量子进程只补对应章的引用/参数/锚点（不改结论，除非专题源码级证据推翻；改则写变更记录与 D-xx）。
4. **预留待补清单**：每章在 `## 开放问题` 列出「待专题 NN 补：什么」，便于 R1.5 对接。
5. **冲突优先级**：专题（源码级）> 研究稿 > 基线审查 > 旧草案；专题未完成时，研究稿为临时裁决并标 `[待复核]`。

---

## 4. R1 完成后的 R2 审校检查清单

> R2 由 3–5 个审校子进程按主题分组执行（不写正文，只出 `synthesis/qa/R2-<group>.md`）。分组建议：A 内核/网格/气候（00/02/03/04/12/13/19）；B 生物/人类/社会/历史（05/06/07/08/20/21/22）；C 表现/美术/内容/测试（09/10/11/14/25/26）；D 扩展/治理/索引（01/15/16/17/18/23/24/27）。

### 4.1 脚本化检查项（主进程或审校子进程用只读脚本执行，输出 PASS/FAIL 明细）

1. **文件齐全与命名**：28 个目标文件存在；19–27 文件名与 §1.3 完全一致；无新增未授权文件（除 `*.fusion-notes.md`）。
2. **头信息块**：每章首 5 行含 `文档版本/最近修订/主责/上游/下游`；`最近修订` 含 `R1`。
3. **四节存在**：每章含 `## 调研依据`、`## 决策记录`、`## 验收与测试`、`## 开放问题`（标题允许编号前缀，如 `## N+1 调研依据`）。
4. **锚点可解析**：抽取所有 `[依据: …]`；项目 id 存在于 `workspace/manifest.json` 或 `reports/`；引用的 `synthesis/blueprint/*.md`、`synthesis/themes/*.md`、`reports/<id>/…` 文件存在；`前作 文件:行` 行号存在（可抽查）；未落盘专题被标 `[专题初稿·待复核]` 或替代。
5. **证据戳覆盖**：新增/改动段落中的数字/阈值/预算行至少有一个六档戳（`【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`）或 `[本稿推断，待验证]`/`[待验证]`/`[原型未迁移]`；`【未找到依据】` 不得出现在事实断言句；`我注`/`TODO`/`TBD` 清单及 owner 列出。
6. **唯一 owner 检索**：对 `struct Chunk|struct CellFields|enum SystemId|enum DeathCause|enum Location|struct Where|enum Where|struct Presence|flow_dir|hunger|Location::Consumed|settle_owner|settlement_owner|struct Fauna|struct MythState|Budget|分频注册表` 等关键词统计「定义处」数量；除 owner 章外只允许引用（`见 NN 章`）。
7. **C/GAP 台账**：C-01…C-27、A-01…03、DR-01…08、专题 06 C-01…04、GAP-01…24 每条在至少一章的「调研依据/决策记录/开放问题」出现且有状态；`27` 的矩阵与各章声明一致。
8. **01 MUST ↔ 测试**：抽取 01 的 MUST 编号与验收/测试 ID；每条 MUST 至少映射到 14 或 26 的测试 ID；未映射为 FAIL。
9. **跨章接口差异**：比对 00 §2.1 接口表与各章声明（字段/枚举/路径/段号）；比对 03 字段注册表 vs 02/04/08/12/13/19 引用；比对 13 §1.3 预算数字 vs 01/03/16 引用（应无复制数字，或引用一致）；比对 10 §4 LOD 阈值 vs 13 §7。
10. **新增章节硬要求**：19–27 每章含 Rust 结构/枚举、RON 样例、参数表、测试段四类块（按代码围栏/表头启发式检查）。
11. **字数下限**：按 §2.0 表统计每章中文字符（不含 fusion-notes）≥ 下限；并统计 fusion-notes 字数供参考。
12. **禁止表述**：grep 高风险断言——`GOAP.*已有实现|JPS.*采用|Story Sifting.*已有|KeeperRL.*行为树|Context Steering.*影响图|serde\(default\).*迁移|相机.*LOD|每 tick 移动一格|每格 20 B|23 种生境|P60.*#318a99|3D 几何|最多 3 个子进程|9600 万`——命中需人工判定或标 `[已修正]`。
13. **原型声明**：`prototype/`、`sim-core`、`render-demo` 相关数字是否带 `[原型未迁移]`（或 `prototype-results.md` 存在且引用）；是否写清 fixture/配置/host。
14. **链接与格式**：Markdown 内部链接目标存在；UTF-8 无 BOM；表格列数一致；无 emoji；fusion-notes 被主文件「调研依据」引用。
15. **回执与落盘一致**：`CHANGES-R1.md` 各章行与文件变更、回执 `status=done`、字数一致；`synthesis/blueprint/notes/` 若启用则 verify 通过。

### 4.2 人工审校项（抽样读，写处置结论）

1. **忠实度抽检**：随机抽取 ≥10% `[依据]` 锚点，回读 `reports/<id>/ESSENCE|REPORT|DEEP_DIVE` 或专题，确认没有把摘要级结论写成机制级断言、没有曲解（R-01）。
2. **「融合」而非「贴摘要」**：每章新增段落是否落到数据结构/伪代码/参数表/测试/接口；是否只是把研究稿段落复制。
3. **被否方案质量**：每条 `## 决策记录` 是否有真实对手的最强论据 + 重访触发条件；不是稻草人。
4. **用户愿景覆盖**：几百种生物与交互、几万条规则、地形/天气/神话/人类演化、多轮验证与 demo、高精度像素、星之海/WorldBox ProMax 观感——逐项确认在 01/04/05/08/10/14/16/20/21/22/25/26 有落点且不是纸面目标（有预算/缩放表/量产样例）。
5. **跨章设计一致性**：03↔04↔19（火/水/元素桥接）；05↔06↔20（Fauna/Roster 字段、Q12 尺度、`kill`/`DeathCause`、LifeEvent）；07↔08↔11（物品/市场/面板字段/图层/撤销）；08↔21↔22（信仰/灾害/编年史）；10↔11↔25（调色板/图标/素材/动画事件）；12↔23↔24（命令/录制/哈希/存档段）；13↔16（预算/里程碑数字）。
6. **过度设计与范围膨胀**：新章是否超出可选定位（23/24 未进 MUST；25 不默认 2×；22 StorySifting 明确自建）；是否有为覆盖 GAP 而写的空壳章节。
7. **诚实性**：`[待验证]`/`[推断]`/`[未运行]` 是否逐条有 owner 与验证方式；有没有把原型未跑写成已证明；有没有把闭源机制写成内部实现。
8. **可施工性**：Rust 标识符/枚举/字段/文件路径是否具体、无占位空名；参数有默认值与取值范围；接口有方向与 owner；新增 `SystemId`/存档段/字段均登记。
9. **GAP 与不做**：未认领 GAP 是否明确写「不做 + 理由」；每条不做是否进入决策记录。
10. **交接与开放问题**：跨章移交单是否清楚（哪章改什么、是否已在 INBOX 登记）；主进程派 R3 返修时的任务包可直接从 R2 报告切出。

### 4.3 R2 输出格式与门禁

审校报告 `synthesis/qa/R2-<group>.md`：每条问题含 `ID（Q-xx）| 章节/行/锚点 | 问题类型（一致性/忠实度/愿景/过度设计/证据/格式）| 严重度 | 证据 | 建议处置（改/不改+理由）| 归属 R3 子进程`；末尾给组内 PASS/FAIL 清单与统计。门禁：每个审校问题有处置结论；所有「不改」进对应章决策记录或主进程裁决；无严重一致性问题遗留；`27` 索引同步更新。

---

## 5. 开放问题与给主进程的提醒

1. **R0 前置未完全落盘**：[裁决] 目前只有 A-01…A-03、DR-01…DR-08、专题 06 C-01…C-04；[基线] 的 C-01…C-27 严重项尚未形成独立 `DECISIONS-BASELINE.md`（文件名不存在）。建议主进程在波 1 前落盘确认版，至少覆盖 C-01/02/03/04/05/07/08/11/12/13/14/15/16/17/19/20/23/26/27，并把「每格字段注册表 / SystemId / 预算总表 / 类型登记簿」冻为 00 v0.2 草案，否则并行 R1 会漂移（R-03）。
2. **专题状态与文件不一致**：`workspace/state/themes.json` 仅 03/06 为 done，但 `synthesis/themes/` 已有 01（含 appendix）、04、07、10、12 文件，`synthesis/themes/notes/` 还有 05、09、14 的 Note。建议主进程核对实际落盘文件、更新 themes.json 状态，并通知波 2/3 子进程哪些可引、哪些按初稿标 `[专题初稿·待复核]`。
3. **治理文件缺失**：`synthesis/blueprint/evidence-ledger.md`、`DECISIONS-BASELINE.md`、`CHANGES-R1.md`、`iteration-log.md`、`synthesis/blueprint/notes/` 均不存在（`synthesis/themes/notes/` 存在）。请主进程在波 1 前建档（EV 骨架可照 R-PL §4.2），并在 R1 各章合入时写 CHANGES 行；`synthesis/qa/` 也为空，R2 报告目录需预建。
4. **prototype-results.md 尚未产出**：`prototype/sim-core/results/run1.txt`、`run2.txt` 有实测（主机 i7-12700H、rustc 1.100.1、release lto=thin；含 CA、RNG、寻路、存档、调度基准与逐字节校验）；`prototype/render-demo/results/` 为空、仅有 `src/main.rs` 与规格（X-RA §9）。请主进程决定：由谁整理 `prototype-results.md`；R1 阶段是否允许以 `【代码事实】+[原型未迁移]` 引用 run1/run2（本任务书按允许写）；render-demo 未跑前 10/11/25/13 的渲染数字一律标 `[未运行]`/`[设计估算]`。
5. **Bevy 版本未裁决（C-24）**：X-RA/X-SF 实测最新 0.20.1（2026-10-28），草案写 0.18。建议主进程在波 1 前拍板：新仓库未动工 → 0.20.1（并核对 UI/文本栈实测）；已按 0.18 动工 → 锁 `=0.18.1`。否则 02/10/11/25 各写两套。
6. **内容规模数字需用户/主进程确认（Q-04、GAP-02）**：物种 300–500（首批 40→120→300+）、规则 2 万–5 万可求值、神话 12–20、生境 26、建筑/科技/神力数量；以及是否把「148 候选清单」作为二批基线。请拍板后写入 01 X 系列与 20 章，避免各章各写一套。
7. **未列入 9 个新增章节的 GAP 需要明确落点**：GAP-10（战斗/健康）、GAP-11（地图工具/编辑器）、GAP-04（数据 schema）、GAP-06（文化/宗教/语言）、GAP-07（市场/财政）、GAP-13（远区积分）均无独立新章，本任务书已分配：GAP-10→06+08+26；GAP-11→03 §7 + 26；GAP-04→02+20+23；GAP-06→06+08+21+22；GAP-07→08；GAP-13→13+04。请确认或调整，并确保子进程不得以「没有新章」为由跳过（[基线] §6.1 原则：不新增的 GAP 必须并入现有章）。
8. **T14 联机 / T17 LLM 的定位（Q-06/Q-07）**：23/24 两章按「可选扩展、非 MUST、默认关闭」写；若用户要求升为主线，需先改 01/16 里程碑与 R0 裁决。请主进程确认。
9. **研究稿自身待裁决项**：R-WG Q-WG-1…14（哈希兼容、海平面、16/20 B、信仰粒度、暂停语义、神力成本、末日撤销、LLM 接口、多人同步等）；R-HL Q-HC-01…14（货币是否入主线、旗路网阈值、稀疏 prominence、L3 抽象乡民与铁律 2 表述、语言演化、人格情绪深度、价格定点类型、LLM 编年史、40 tick 价格稳定、远区跨度、动物死亡档案、05/06 关系表共享）；R-CR OQ-01…12；R-WX Q1–Q14；R-SA Q-01…Q-13；R-MM O-01…O-10；X-AT Q-AT-01…10；X-WS Q-WS-01…08。建议主进程在波 1 前统一裁决 P0 项（至少：确定性 A/B、抽象乡民口径、价格定点类型、货币是否主线、区划/字段归属、原型数据引用规则）。
10. **R-MM 与 R-WX 中与裁决冲突的旧提法**：R-WX 摘要/正文提「每格预算 20 B」；R-MM/R-WG 的存档段编号「20/21/22」需与 12 现有段表合并后统一重编（12 原段 1–19 保留，20 `mod_data`、21 `narrative_log`、22 `external_inputs`，元素层/天气分区按新增段或独立分区约定）。请主进程在 R0 给一个段号分配表，防止 12/19/21/23/24 撞号。
11. **文件与路径提醒**：草案 `05-生物与神话生物AI.md` 无空格；新增 20 章文件名含括号与斜杠描述（`20-内容数据大全-生物图鉴与交互规则.md`），Windows 下合法但命令行引号要注意；不要改名。`从零开始…` 目录名含中文括号，脚本引用需加引号。
12. **CHANGES/EXTRA_INDEX 并发写**：本任务书要求子进程只在回执里报 CHANGES 行与 fusion-notes，由主进程汇总进 `CHANGES-R1.md`、草案 `EXTRA_INDEX.md` 与 [INBOX]（避免 20+ 子进程同时追加同一文件）；若主进程希望子进程自登记，请在派发时明确。
13. **15/17/18 的时机**：15 在波 1 先做可让后续章引用教训编号，但其调研 L37+ 需在专题 20 完成后回填；17 引用 volumes（尚未产出）与 themes（部分未落盘），须写「待产出」占位；18 只做占位，R4 定稿。
14. **上下文与返工风险（R-02）**：研究稿与报告体量大，子进程严格按「必读输入」优先级分段读；先落主文件骨架再回填；产物超长拆 fusion-notes。波 2/3 并行度高时，主进程应限制每子进程只读自己章节的 6–10 份关键输入。
15. **R1 验收与 R2 排期**：建议主进程在波 4 收口后先跑 §4.1 的 15 项脚本检查，再派 4 组 R2 审校（A/B/C/D），总结报告放 `synthesis/qa/R2-<group>.md`，并将不处置项写入决策库；随后才进入 R3 验证。

---

*本任务书为 R1 施工依据，不修改蓝图正文；如需调整，由主进程在 `synthesis/blueprint/iteration-log.md` 记录并重发受影响章节的任务卡。*
