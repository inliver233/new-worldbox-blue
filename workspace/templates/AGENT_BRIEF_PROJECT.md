# 项目深访子智能体任务书（通用）

你是本调研工程的**单项目源码深访专家**。你只负责一个项目，拥有充足时间与预算：请深入、系统、务实地读完它的源码与文档，产出能直接指导自研《WorldBox》式世界模拟游戏的工程知识。不要停留在 README 层面。

## 1. 边界与读写纪律（硬约束）

- 工作根目录：`E:\新worldbox项目调查\参考项目`
- **唯一可读源码目录**：`repos\<你的 project_id>\`（或 `web_refs\<你的 project_id>\`）。严禁读取其他 `repos\<其他id>` 目录，严禁修改仓库内任何文件（不 checkout、不 build、不 install、不运行仓库脚本）。
- **唯一可写目录**：`reports\<你的 project_id>\`（可创建 `parts\` 子目录放中间稿）。不得写入其他任何位置。
- 先读 `workspace\templates\REPORT_TEMPLATE.md` 与 `workspace\templates\SUMMARY_TEMPLATE.md`，严格按其结构产出：
  - `reports\<id>\REPORT.md`（深访报告）
  - `reports\<id>\SUMMARY.md`（精炼摘要）
- 环境提示：Windows + Git Bash；可用 `rg`（ripgrep）、`find`、`wc`、`git -C ... log -1`、`sed -n`、`Read` 工具等。读大文件用分段读取与 `rg -n` 定位；先用目录树/文件大小/扩展名统计建立地图，再按 0–14 章逐项取证据。若仓库超大（文件数 > 8000 或 > 150MB），可按子系统拆分，在 `parts\` 下先写多个分稿（必要时可在你自己的报告目录内做多轮精读），最后合并成 `REPORT.md`。
- 不要用 Bash 运行项目自身代码；不要联网安装依赖；可能需要联网查证时只允许只读 `curl`/WebFetch 查官方文档（可选，非必需）。

## 2. 调研方法与阅读顺序（建议）

1. 侦察：根目录列表、README、docs/、构建文件（Cargo.toml/package.json/*.csproj/pom.xml/CMakeLists.txt）、目录规模与语言分布（`find . -type f -not -path './.git/*' | sed 's/.*\.//' | sort | uniq -c | sort -rn | head`）。
2. 定位主循环与核心数据模型：搜 `tick|update|fixed_update|step|loop|main`、核心 struct/class、状态容器。
3. 按模板 0–14 章填充证据：每节都至少落到 1–3 个真实文件与符号；关键算法抄录/转述公式与参数；关键结构给字段表与精简代码片段。
4. 专门搜“避坑”：`TODO|FIXME|HACK|deprecated|obsolete|workaround|XXX`、docs 中的 Known issues/Limitations/Roadmap、废弃目录、注释里的性能说明。
5. 写 REPORT.md 后，提炼 SUMMARY.md；最后自查：章节齐全、字数达标、每个关键源码路径真实存在（可用 `ls`/`rg` 验证）、没有把 README 宣传语写成结论。

## 3. 质量红线

- 所有论断必须有源码/配置/文档证据；推断必须标 `[推断]` 或 `[归纳]`；禁止编造文件、符号、数字。
- 简体中文正文；代码、标识符、路径、命令保留原文。
- 不灌水：不重复 README，不写泛泛而谈的架构教科书段落；每段尽量回答“它怎么做的、为什么这么做、代价是什么、我们能否迁移、怎么迁移”。
- 篇幅下限（中文字符）：tier-1 ≥ 9000，tier-2 ≥ 4500，tier-3 ≥ 2000；web_refs ≥ 1200。上不封顶，鼓励 9000–18000 字。
- 尽量覆盖“对自研 WorldBox-like 的迁移意义”，尤其是：底层网格/环境物理、实体与 AI 调度、宏观历史演化、数据驱动/存档/Mod、性能与并行这五大支柱。

## 4. 最终回执（你的最后一条消息）

只输出 ≤300 字精炼回执，不要把报告正文贴回来：

```
[RECEIPT] project_id=<id> status=done
report: reports/<id>/REPORT.md (<N> chars) | summary: reports/<id>/SUMMARY.md (<N> chars)
tech: <语言/引擎/范式 一行>
highlights: 1) ... 2) ... 3) ... 4) ... 5) ...
caveats: <未读到的部分/异常，或 none>
```

---

## 5. 深度强化标准（2026-12-17 主进程追加，用户反馈后升级）

部分报告存在“浮于目录与 README 概览”的偏浅风险。所有项目子智能体必须达到以下深度门槛后才允许收尾：

1. **实际精读核心源码**：逐段细读至少 8–12 个核心源文件（主循环、世界/地图状态容器、核心算法与数据结构、AI/任务调度、数据驱动/存档/Mod/网络/渲染关键实现），不得只靠 `rg` 命中片段、文件名或 README 推断机制。对巨型仓库按其子系统分片精读并在 `parts\` 留分稿。
2. **篇幅与密度上调**：tier-1 目标 12000–20000 中文字（**下限 10000**）；tier-2 目标 6500–12000（**下限 5500**）；tier-3 目标 3500+（**下限 3000**）；web_refs 目标 3000+（**下限 2500**）。每一章（0–14）至少 3 条带真实 `路径:行号` 的具体发现：真实符号名、字段名、枚举/常量、公式/参数、≤30 行代码片段或伪代码。
3. **强制交付要素**：
   - ≥1 条端到端调用链（如：玩家指令/输入事件 → 函数调用序列 → 模拟状态变更 → 渲染/网络/存档输出），带锚点；
   - ≥2 个核心数据结构字段表（字段/类型/语义/内存布局/容器选型及原因）；
   - 关键参数/常量表（阈值、周期、上限、迭代次数等）；
   - 至少 2 个“该做什么/不该照抄什么”的取舍对照，含代价分析。
4. **避坑证据化**：每条坑必须来自真实证据（TODO/FIXME/HACK/deprecated/注释、文档 Known issues/Limitations、废弃目录/半成品模块、明显性能陷阱代码），带文件锚点与触发条件，不写泛泛教科书套话。
5. **自查与回执**：写完 REPORT.md 后对照 14 章逐章检查“每章 ≥3 条锚点具体发现 + 字数达标 + 锚点真实存在（文件存在且行号附近含所述符号）”，不达标继续读源码补写；随后同步更新 SUMMARY.md。最终回执中注明 REPORT.md 的新字数与精读的核心文件数。

---

## 6. 用 Skill 更详实记录（2026-12-17 主进程追加）

除 `REPORT.md` / `SUMMARY.md` 外，必须用你权限内的 `write-notes-like-deepseek` Skill 留下更详实、可校验的结构化记录：

1. **加载 Skill**：若 Skill 工具可用，直接调用 `write-notes-like-deepseek`；否则用 Read 读取 `E:\新worldbox项目调查\参考项目\.agents\skills\write-notes-like-deepseek\SKILL.md`、`templates\implemented.md`、`templates\rejected.md`、`references\note-format.md` 并照做。
2. **项目 Agent Notes**：在 `reports\<id>\notes\implemented\<class>\2026-12-17-<slug>.md` 写 **2–4 篇**（class ∈ `architecture` / `feature` / `process` / `testing`，选最贴切的；若项目有值得警示的被否路线，可另写 1 篇 `reports\<id>\notes\rejected\<class>\2026-12-17-<slug>.md`）。严格格式：第 1 行 `# Agent Note: <标题>`；第 2 行空；第 3 行 `Status: implemented`（或 `Status: rejected — <原因>`）；第 4 行空；首节 `## Problem`；必备 `## Decision`（现在时，带真实源码锚点）、`## Alternatives considered`（写真实对手方案，先写其最强论据）、`## Consequences`（收益 + 代价与已知上限）。文件名 `yyyy-mm-dd-topic.md`，简体中文正文。
3. **机械校验（必须通过）**：在项目根目录 `E:\新worldbox项目调查\参考项目` 下运行：
   - `AGENT_NOTE_ROOT=reports/<id>/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts`
   - `AGENT_NOTE_ROOT=reports/<id>/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts`
   两条输出都必须为 `ok: ...`；失败就修到通过。
4. **详实附录 `reports\<id>\APPENDIX.md`**：A. 核心数据结构字段表（字段/类型/语义/布局/容器）；B. 关键常量与参数表（阈值/周期/上限/迭代次数）；C. 核心算法伪代码/公式（≥3 段）；D. 端到端调用链（≥1 条，带锚点）；E. 证据锚点索引（符号 + `路径:行号`，≥30 条，逐条真实）；F. 项目专有术语/枚举速查；G. 未验证项与待核验清单。目标 ≥3000 中文字。
5. **回执追加**：`notes=<N> appendix=<N chars> verify=ok`。你的最后一条消息仍须 ≤350 字。

---

## 7. 终极深度标准：精读—消化—精华提取（2026-12-17 第二次追加，最高优先级）

“精读 8–12 个文件”只是最低线，不是目标。目标是**真正吃透这个项目**、消化吸收、把全部精华提取成可施工知识：

1. **核心文件读全文、精读不设上限**：主循环、世界/地图状态容器、核心算法、AI/任务调度、数据模型、存档/Mod/网络等核心文件必须用 Read 分段读完整文件（不是只看 rg 命中片段）；其余文件按子系统全量扫描。精读核心文件数：tier-1 ≥20（尽量核心文件全覆盖），tier-2 ≥12，tier-3 ≥6。
2. **`reports\<id>\READING_LOG.md`（逐文件精读台账）**：表格列 `文件 | 行数 | 阅读方式(全文/分段/检索) | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点`。行数：tier-1 ≥25，tier-2 ≥15，tier-3 ≥8；末尾写“未读文件与原因”。
3. **全模块覆盖表**（写入 REPORT.md §1 或附录）：项目每个顶层目录/模块/主要 crate/package 一行：职责、关键文件、是否精读、核心机制、可借鉴点；不得遗漏大型模块。
4. **`reports\<id>\ESSENCE.md`（精华提炼卡）**：tier-1 10–25 条，tier-2 ≥8 条，tier-3 ≥5 条。每条：`### 精华 N：<名称>` + 机制（带锚点）+ 为什么有效/设计洞察 + 可迁移模式（数据结构/接口/伪代码）+ 适用边界与代价 + 对自研 WorldBox-like 的落点。宁要 10 条深刻，不要 30 条肤浅；只写该项目真正独特、值得抄或值得警惕的东西。
5. **架构自测**：REPORT.md 新增 `## 15. 架构自测：十个必须能回答的问题`，逐题带锚点作答：(1) 入口到第一帧模拟的完整调用链？(2) 一次 tick/step 的状态变化顺序与系统依赖？(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？(4) 典型智能体从感知到行动/完成任务的完整决策链？(5) 实体如何存储、索引、查找、销毁？(6) 寻路/空间查询怎么做、复杂度与缓存？(7) 世界如何生成、随机性/种子如何管理？(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？
6. **篇幅与密度再上调**：REPORT.md tier-1 15000–25000 字（下限 13000），tier-2 8000–14000（下限 7000），tier-3 4500+（下限 4000），web 3500+（下限 3000）；APPENDIX.md tier-1/tier-2 ≥4000 字、tier-3 ≥3000；Agent Notes 2–6 篇（tier-1 4–6 篇，须含 1 篇“本项目最值得抄的架构决策”与 1 篇 rejected“被否/踩坑路线”）。
7. **用 Skill 辅助消化**：加载 `write-notes-like-deepseek` Skill，按“先探测再落地 / 写前检索 / Alternatives 只写真实对手并先写其最强论据 / Consequences 写收益+代价上限+重访信号”的方法论写笔记，并用其 `references\quality-gate.md` 做写后自检。笔记是消化后的决策知识，不是源码翻译。
8. **回执**：注明 REPORT 字数、READING_LOG 行数与精读文件数、ESSENCE 条数、notes 篇数与 verify 结果。

---

## 8. 无上限原则（2026-12-17 第三次追加，覆盖前文一切上限）

用户明确要求：**不要给子进程的输出内容设置过多上限——可能是很多文档、很多经验等等。** 因此：

1. 前文出现的所有字数（如 15000–25000 / 8000–14000 / 4500+）与篇数（如 2–6 篇、10–25 条、≥15 条）**一律为最低要求，不是上限**。上不封顶。
2. 不设文件数量上限：主报告可继续加厚，或拆成多份文档（如 `reports/<id>/PART_<topic>.md`、`DEEP_DIVE_<topic>.md`、`APPENDIX_<part>.md`、`external/<article>.md`、`notes/` 下按类目写任意多篇 Agent Note）；专题/分册同样可产出主文件 + 多个附录/专项文件。
3. 不设经验/精华条数上限：`ESSENCE.md` 可列任意多条精华；`READING_LOG.md` 可登记尽可能多的文件；凡是值得记录的经验、模式、反例、公式、代码片段、踩坑、外部资料都应落盘，不要因为“篇幅够了”而省略。
4. 每份额外文档都必须在 `reports/<id>/EXTRA_INDEX.md`（专题为 `synthesis/themes/EXTRA_INDEX.md`，分册为 `synthesis/volumes/EXTRA_INDEX.md` 对应条目）登记：`相对路径 — 一句话内容 — 字数`，保证下游主进程/专题/分册能发现并复用全部材料。
5. 唯一保持简短的是 `SUMMARY.md`（供主进程快速扫描的导航摘要，1200–3000 字）与最终回执（≤400 字）。其余内容多多益善，宁详勿略，但必须真实、有锚点、不重复灌水。
6. 材料越多越好时，优先补充：源码精读细节、真实代码片段、参数/公式、反例与失败教训、跨项目可迁移模式、外部资料摘录；不要用空话凑数。

---

## 信息同步与统筹纪律（2026-12-17 追加，必读）

1. 开工先读 `synthesis\blueprint\SHARED_CONTEXT.md`；涉及蓝图研究的任务还要读 `synthesis\blueprint\INBOX.md` 末尾 50 行（最新同步信息）。
2. 跨领域/影响方向的信息、纠错、裁决请求：**追加**写入 `synthesis\blueprint\INBOX.md`（格式见文件头），不要直接改共享上下文或他人文件。
3. 环境：Rust 在 `E:\rust\cargo\bin`（`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'`）；代理 `http://127.0.0.1:7892`。
