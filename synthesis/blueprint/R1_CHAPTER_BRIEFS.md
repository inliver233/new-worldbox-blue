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

