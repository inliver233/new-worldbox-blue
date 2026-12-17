# 蓝图融合 R1 逐章任务书总集（R1_CHAPTER_BRIEFS）

> **文档性质**：R1「初融」波次的逐章施工任务书总集，可整份下发，也可把 §2 的每张任务卡原样拆成 28 份子进程任务书。**本文件不改蓝图正文**。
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
| 19 | `19-元素与网格物理(CA/气压/热/化学).md` | 稀疏元素层、粗格空气/热场、相变与反应、桥接 |
| 20 | `20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md` | CreatureDef 分类学、Schema、规则 DSL、交互矩阵、148 候选清单、三层门禁 |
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

