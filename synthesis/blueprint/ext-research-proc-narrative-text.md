# ext-research-proc-narrative-text（阶段存档·暂停待续）

> **状态**：⏸ **暂停存档**（2026-12-18，收到主进程「收尾」通知后立即停止）。本文是**完整、可读的阶段成果**，非半写文件；已完成约 25%，对照任务书：**范围 1–7 的外部核验未完成**（仅完成第一批 Rust 生态与语法/对话工具来源核实），`TX-01…` 仅给到初步 8 条（要求 ≥15），`Q-TX` 仅 5 条，正文约 3,000 汉字（目标 ≥5,000）。恢复后按 §7「待续清单」续写并升级为正式稿。
>
> 证据与标记：`[实证]`＝2026-12-18 经代理直接抓到的 crates.io / GitHub API 元数据；`[实证-本地]`＝本地蓝图/研究稿原文；`[推断]`＝由实证或本地材料外推、未实测；`[待验证]`＝需原型/实测/二次核对。
> 来源台账：`web_refs/ext-text/SOURCES.md`；原始件：`web_refs/ext-text/raw/`。
> 被调研对象：蓝图 22 章（编年史/模板叙事/观察者投影）、24 章（LLM 可选叙述层/说书人声音）、21 章（神话/预言/天谴文本）、I-05（B-lite 只读导演 + D-lite 圣典化/纪念日/口传失真 + C 说书人模板）、I-06（回放剪辑旁白）、`CONTENT_ONBOARDING`（toast/帮助文本）。

---

## 0. 已读本地材料与口径（完成）

| 材料 | 读到的节 | 对本调研的约束/输入 |
|---|---|---|
| 草案 22 章 | §1.2–1.7（`HistoryEvent`、事实/叙事分离、`text_key + args` 不存渲染句）、§3.1–3.6（五级编年史、十年裁剪、五索引）、§4.1–4.5（`ObserverView`、`RenderedText::Template|Observed`、1 跳传播、六类观察者）、§5（`importance` 0–100 / `Salience` Q12）、§6.3–6.9（`StoryPattern`/`StoryThread`/`StoryCard`、12 模式、增量匹配、模板变体 `variants ≤4` 用 `stream(seed, STORY_SIFT, thread_id, 0, SALT_STORY_VARIANT)`、LLM 边界）、§7.4–7.5（`Meaning → NameBase`、历法） | 编年史/故事卡只存 `text_key + args`；模板渲染按 locale 现场生成；叙事不入 `world_hash`；每 tick 文本成本走 `STORY_SIFT` 预算 ≤0.01–0.05 ms/tick 均摊 `[实证-本地]` |
| 草案 24 章 | §0–§2.3（三层分离、`INV-24-01…15`、`TaskSpec`/`template_fallback` 必有、默认关/`--no-llm`）、§4（`Adjudicator`、候选集 ≤20、双 System 隔离）、§5（录制键与四策略回放）、§6（六层阀门、预算 400 次/300k tokens、降级矩阵）、§7（安全与内容治理：注入、候选 `⊆`、AI 标识、可重生成）、§8.5（与 22 `StoryCard` 边界） | 说书人声音只是 24 章任务注册表内的任务（`StoryVoice`/`StoryExtend.tone`），模板 fallback 永远可读；`cited_fact_ids ⊆ 输入事件` `[实证-本地]` |
| 草案 21 章 | §5.2（神话数据驱动 schema）、§5.7（`Doom`/`DoomOmen`/`DoomAverted`、`omen_ticks`/`omen_text_zh`）、§7.2、§7.5、D-21-13（本章不含 LLM，只写 `Fact`）、D-21-12 | 预言/天谴文本属叙事/展示层（`omen_text_zh` 进编年史与「预兆」栏），21 章不写叙事文本；文本 owner 在 22/24 `[实证-本地]` |
| `CONTENT_WORLD_LORE.md` | §4.5（5 条末日预言表与 `counterplay`；`Doom.omen_text_zh`）、§5.3(a)-(c)（`ChronicleEntry` 字段、27 条起步模板 `chronicles.ron`、模板纪律：只含 `{arg}` 占位、数字一律占位、禁止句子进规则表）、§5.4（12 条 `story_patterns` 与故事卡示例模板）、§6.1–6.3（`Meaning → NameBase` 两步法、`gloss_zh`、12 套 `NameBase`） | 模板校验规则（key 唯一、占位与 `args_schema` 一一对应、tier/kind 合法、无数字字面量）与变体/口传失真模板应沿用同一纪律 `[实证-本地]` |
| `ext-research-llm-narrative-local.md`（摘要+§0/§6） | LN-01…22；LN-14 只承诺录制回放；LN-08 约束解码只保语法、仍须 `clamp→Adjudicator→重试≤2→模板`；LN-16 OWASP 2026；LN-17 数据最小化 | 本调研的 LLM 辅助文本安全结论与 LN 对齐，不重复选型；模板/本地确定性是主线 `[实证-本地]` |
| `synthesis/ideas/I-05-living-world-director/debate.md` | 推荐裁决：A(P0)+B-lite(P1)+D-lite(P1–P2)+C(P2 默认关)；不新 crate/SystemId/存档段；C-04 口传失真（14C 派生 `LegendEntry`、`legend_distortion.ron`、`stream(seed, RUMOR, subject, tick, SALT_LEGEND)`）、C-06 纪念日、C-07 多视角 `tone ∈ {Neutral, Glorify, Vilify, Piety, Grief}`、C-08 说书人、C-14 童谣谶语（`rhyme_templates.ron`） | 本调研为 I-05/I-06 的模板与失真操作符提供外部依据与可测试设计 `[实证-本地]` |
| `synthesis/ideas/I-06-world-time-machine/debate.md` | 辩题 7 裁决建议：反对内建/实时 LLM 旁白；字幕默认来自 `ChronicleEntry.text_key + args`/`StoryCard` 模板；只消费已录制 `NarrativeRecord`；前置实验：抽 100 条编年史做模板字幕可读性评估 | 旁白/字幕系统的设计约束：零网络、模板优先、可读性可评测 `[实证-本地]` |
| `CONTENT_ONBOARDING_TUTORIAL.md`（标题+要点） | toast 类别「图标+文字+形状」；`RefuseReason` 人类可读文案（12 变体封闭枚举）；50 条帮助目录；51 条神力 tooltip；教学 12 步 | toast/帮助文本是视图层、不写世界；文案 key 需支持本地化与占位插值 `[实证-本地]` |

---

## 1. 第一批已核实外部来源（2026-12-18 `[实证]`）

### 1.1 语法/组合式文本生成（Tracery 生态）

| 名称 | 来源 | 机制（实证要点） | 适用点 | 风险 | URL + 日期 |
|---|---|---|---|---|---|
| **Tracery**（Kate Compton） | GitHub `galaxykate/tracery`，★2,226，Apache-2.0，最近 push 2024-11-03 | 故事语法（symbol → 规则 → 递归展开），JS 实现；支持规则权重/修饰符/预定义 modifier（大写、复数等）`[推断：基于 README 通用描述]` | 童谣/谶语（C-14）、口传失真变体、说书人模板 fallback 的语法原型与内容编排格式参考 | 原作者实现为 JS；无内建 seed 语义；过生成导致语义不通；非确定性若用 `Math.random`（须自管 RNG） | https://github.com/galaxykate/tracery （2026-12-18） |
| **tracery-rs** | crates.io `tracery` 0.2.1（2021-04-24，MIT/Apache-2.0）；仓库 `caranatar/tracery-rs` ★6? （检索命中，维护弱）`[待验证 star]` | Rust 文本展开库；下载 18,840；2021 后无更新 | 仅作参考实现；不建议直接依赖 | 停更约 5 年、API 与 Tracery 2.0 可能不一致、RNG 注入与 `stream(seed, …)` 需改造 `[推断]` | https://crates.io/crates/tracery （2026-12-18） |
| **grammy**（AlmasB） | GitHub `AlmasB/grammy`，★22，Apache-2.0，push 2026-06-30 | 基于 tracery 思路的语法生成器（Kotlin/JVM 生态）`[推断]` | 语法 DSL 设计对照 | 非 Rust；社区小 | https://github.com/AlmasB/grammy （2026-12-18） |
| **TraceElements / twinecery / blackout** | GitHub `prosecconetwork/TraceElements` ★36（2019）；`mrfb/twinecery` ★37（2018）；`lizadaly/blackout` ★42 | 社区语法库与 Twine 集成、NaNoGenMo 生成实验 | 语法库组织方式（可复用词表结构）参考 | 无许可证/年久，不可直接搬内容 | 同 GitHub 各仓库页（2026-12-18） |

**初步判断**：新世界盒**不应**引入 `tracery` crate 作为运行时依赖；应把「Tracery 风格语法」作为**内容作者格式**（`*.grammar.ron` 或受限子集），展开器自研（约 300–500 行：规则表 + 权重 + 递归深度上限 + 未经 `stream(seed, SystemId, entity, tick, salt)` 的确定性选择 + 深度/长度熔断），这样同时满足 22 章「模板只存 key+args」与 C-02 随机流纪律 `[推断，待原型]`。

### 1.2 叙事脚本/对话运行时（Yarn Spinner / ink）

| 名称 | 来源 | 机制（实证要点） | 适用点 | 风险 | URL + 日期 |
|---|---|---|---|---|---|
| **Yarn Spinner** | GitHub `YarnSpinnerTool/YarnSpinner`，★2,897，MIT，push 2026-12-15；核心编译器引擎无关 | 节点/选项/变量/条件/命令的对话脚本语言；编译器 + 运行时分离 | 若未来做「任务对话/教程对话」可参考其「节点 + 条件 + 变量存储」模型；**不是**本项目编年史/旁白主格式 | 叙事脚本 VM 与 I-01 裁决 B（不建 `wb_script`）冲突；引入 C#/新运行时成本高 | https://github.com/YarnSpinnerTool/YarnSpinner （2026-12-18） |
| **YarnSpinner-Rust** | GitHub `YarnSpinnerTool/YarnSpinner-Rust`，★300，Apache-2.0，push 2026-11-18 | Yarn Spinner 的 Rust 运行时/工具 `[实证：仓库描述]` | 若择 Yarn 路线时 Rust 侧可行方案；**仍属脚本 VM，不采纳为首版叙事层** | 与 24 章纯数据 `TaskSpec` + 模板 fallback 体系并行会形成第二套叙事运行时 `[推断]` | https://github.com/YarnSpinnerTool/YarnSpinner-Rust （2026-12-18） |
| **ink**（inkle） | GitHub `inkle/ink`，★5,148，MIT，push 2026-11-16；`inky` 编辑器 ★2,774 | 交互叙事脚本语言（分支、变量、编织/weave） | 仅作「分支叙事脚本」复杂度上界参考；新世界盒是涌现叙事，分支预写剧本不是主形态 | 无官方 Rust 运行时；`pjohansson/inkling`（★43，2021-12-04，limited Rust implementation）已停更 `[实证]` | https://github.com/inkle/ink ；https://github.com/pjohansson/inkling （2026-12-18） |

### 1.3 Rust 模板与本地化 crate（文本渲染层候选）

| 名称 | 版本/日期/许可（crates.io 实证） | 机制/定位 | 适用点 | 风险 | URL + 日期 |
|---|---|---|---|---|---|
| **fluent / fluent-bundle** | `fluent 0.17.0`（2025-05-23）；`fluent-bundle 0.16.0`（2025-05-22）；Apache-2.0 OR MIT；MSRV 1.67 | Project Fluent（Mozilla）本地化消息格式：placeable、`select` 变体（复数/性别/格）、引用其他消息、locale 回退 | **首选本地化消息语法**：编年史/故事卡/toast 的 `{arg}` 占位 + 中文/英文 plural/gender 变体（尤其「1 人/2 人」「他/她/TA」「已故/健在」） | 语法非简单 `{arg}`；内容校验器需适配 Fluent 解析（可先 `validate()` 限制为子集）；`unic-langid 0.9.6`（2025-05-09）配合 | https://crates.io/crates/fluent ；https://crates.io/crates/fluent-bundle （2026-12-18） |
| **minijinja** | `3.1.0`（2026-11-07），Apache-2.0，MSRV 1.70，下载 54,997,059 | Jinja2 风格模板引擎（运行时渲染） | 可作开发期内容预览/测试金样生成工装（构建期），不建议运行期直接暴露完整 Jinja（表达力过大，违背「模板不含逻辑」） | 运行期引入完整模板语言会带来「内容即程序」风险与性能不确定 `[推断]` | https://crates.io/crates/minijinja （2026-12-18） |
| **tinytemplate / upon / askama** | `tinytemplate 1.2.1`（2021-03-04，MIT/Apache-2.0）；`upon 0.11.0`（2026-07-25）；`askama 0.16.1`（2026-09-04，编译期） | 轻量 `{}` 插值 / 可配置分隔符 / 编译期模板 | 参考实现；`tinytemplate` 已停更（2021）；运行期自研 `{arg}` 渲染器更可控 | 缺 ICU 复数/性别能力，需自行补 | https://crates.io/crates/tinytemplate ；https://crates.io/crates/upon ；https://crates.io/crates/askama （2026-12-18） |
| **unic-langid** | `0.9.6`（2025-05-09），MIT/Apache-2.0 | BCP-47 语言标识解析 | 模板表按 locale 索引（`zh-CN` / `en`） | 无 | https://crates.io/crates/unic-langid （2026-12-18） |

### 1.4 确定性随机（模板变体/失真选择）

| 名称 | 版本/许可（实证） | 适用点 | 风险 | URL + 日期 |
|---|---|---|---|---|
| **rand_chacha** | `0.10.0`（2026-02-02），MIT OR Apache-2.0，MSRV 1.85 | 22 章 `stream(seed, sys, entity, tick, salt)` 的底层：ChaCha8/12/20Rng seeded from blake3(seed‖sys‖entity‖tick‖salt)；跨平台可复现 | 不允许用于世界规则随机之外的新全局流；须保持「同键同结果、消耗与分支无关」 | https://crates.io/crates/rand_chacha （2026-12-18） |
| **rand_pcg** | `0.10.3`（2026-11-18），MIT OR Apache-2.0 | `Pcg32/64` 轻量替代（若 `stream` 需极低开销，每条 bark 只取 1–2 个随机数） | 状态小但周期统计性质弱于 ChaCha；需一致性金样测试 | https://crates.io/crates/rand_pcg （2026-12-18） |

---

## 2. 基于已读材料与首批实证的初步机制分析

### 2.1 Bark/短句系统的初步数据模型（待外部核验补齐）

22 章已把「事件文本 = `text_key + args`」定为事实层的唯一文本表达；Bark（世界内人物短句/环境氛围句/toast）应复用同一纪律并新增「触发/候选/冷却/变体」四要素。初步最小 RON schema（`wb_data` 内容文件，建议 `barks.ron`，**首版仅展示层**，不入 `world_hash`）：

```ron
// 草案（[设计初值]，待与 22/11 章对齐后定稿）
BarkTable(
  version: 1,
  barks: [
    BarkDef(
      id: "bark.farmer.drought",              // 全局唯一 key 前缀
      text_key: "bark.farmer.drought",         // 消息表 key（Fluent/自研 {arg} 子集）
      args: [place: Place, subject: Person, year: u32],
      trigger: OnEvent(kind: "DroughtStarted") | Periodic { every_ticks: 2400 } | OnCommand("power.rain"),
      conditions: [ImportanceAtLeast(40), FaithIs("hearth"), NotInCooldown],
      weight: 100,                              // 同 trigger 下抽选权重
      cooldown_ticks: 1200,                     // 同 (bark_id, subject) 冷却
      global_cooldown_ticks: 100,               // 同 bark_id 全局冷却（防刷屏）
      variants: 3,                              // 变体数 ≤4；变体选择走 stream(seed, BARK, subject, tick, SALT_BARK)
      priority: Normal,                         // Low/Normal/High/Urgent（HUD 队列排序）
      channel: WorldToast | SpeechBubble | HelpPanel | ChronicleNote,
      speaker: Any | Role(Role) | Deity(DeityId),
      tone: Neutral | Ominous | Mournful | Jubilant,  // 与 I-05 C-07 tone 闭集对齐
      locale_overrides: {}                      // 可选；默认从 locale 表查
    ),
  ],
)
```

**设计要点（初步）**：
1. **触发二分**：事实事件驱动（`OnEvent`，只读 `Fact`/`HistoryEvent`，零 LLM、零随机对世界的影响）+ 周期抽样式（`Periodic`，走 `stream(seed, BARK, …)`，受 `QueryBudget` 与每 tick 预算封顶）。不提供「每 tick 每人」触发。
2. **四道闸**：`trigger → conditions → cooldown（subject 级 + 全局级）→ priority 队列（每 tick 最多 N 条，丢弃/合并低优先级）`，保证「通知疲劳」可控、可测。
3. **变体池**：`variants ≤4`，确定性选择（同 22 §6.8 的 `SALT_STORY_VARIANT` 模式）；去重靠「最近使用环（ring buffer 长度 = variants）」避免短期重复。
4. **本地化**：`text_key` 进 locale 表（`barks.zh-CN.ftl` 等）；规则表/内容文件不含句子；`validate()` 校验 `text_key` 存在、`args` 与占位一一对应、数字不写字面量（与 `chronicles.ron` 同规则）。
5. **成本**：触发时查表 + 格式化（O(args)）；每 tick 抽样式仅查 0–1 次并受预算；`Periodic` 表按 `every_ticks` 分桶（tick % 周期 == 0 的桶），避免全表扫描 `[推断]`。

> 待续：需要外部核验 Valve L4D `ResponseRules`/Vocalize（Elan Ruskin GDC 2012/2016）的「规则数据库 + 条件匹配 + 权重 + 冷却」工程细节、Blizzard/Hades/RimWorld 的 bark 与文本池组织，来校正上述字段与调度参数。

### 2.2 模板引擎选型的初步结论

- **运行期**：自研极简 `{arg}` 渲染器（与 22 章 `RenderedText::{Template, Observed}` 对齐，不引入通用模板引擎）；为多语言复数/性别预留「消息表用 Fluent 语法子集，Rust 侧用 `fluent-bundle`」可选项（`[待验证]`：需评估中文多数无复数、`fluent` 在 WASM/无 alloc 场景的体积与性能；结论缺省：首版只用 `{arg}` + 少量 `select` 类别）。
- **构建期/测试**：用 `minijinja` 或纯 Rust golden 测试生成金样；**不**把 Jinja 暴露给 Mod 作者。
- **语法生成（童谣/口传）**：借鉴 Tracery 的「规则集 + 权重 + 修饰符」，但自研展开器并强制注入 `stream(seed, SystemId, entity, tick, salt)`、深度上限（≤8）、总长度上限（如 ≤120 字符）、展开次数上限（防指数爆炸）`[推断]`。
- **不采纳**：`ink`/`Yarn Spinner`/`tracery` crate 作为运行时（与 I-01 裁决 B 不建 `wb_script` 冲突、引入第二套运行时/停更/非确定性风险）。

### 2.3 口传失真（D-lite）的初步操作符设想（待外部核验）

I-05 debate 已给 `LegendEntry { source_event_ids, subject, distortion_kind, generation, confidence, text_key+args }` 与 `legend_distortion.ron`、`SALT_LEGEND`。本调研拟补「**可测试文本级失真操作符**」清单（闭集、纯函数、每个带输入/输出夹具）：
`Exaggerate(×1.5/×2/round_to十百千)`、`SwapRole(hero↔villain / killer↔victim)`、`Apotheosize(凡人→半神→神祇)`、`DropDetail(max_args)`、`Conflate(merge_two_events)`、`ShiftEra(+/-N 年)`、`AddOmens(超自然归因)`。每个算子进出都保持 `source_event_ids` 不变、只换 `text_key/args`，且 `is_fact=false`、UI 水印。
> 待续：需要外部核验 Daley-Kendall / Maki-Thompson 谣言传播模型、iterated learning / Chinese whispers 失真实验、以及游戏内 rumor/gossip 实现（DF rumors、Sims gossip、Shadows of Doubt 等）来定参数与采样策略。

---

## 3. 初步修改建议（TX-01…TX-08，**初步**；目标 ≥15 条，暂停时仅 8 条）

| 编号 | 落点 | 建议 | 级别 | 依据 |
|---|---|---|---|---|
| `TX-01` | 22 章 §6.8 / I-05 P0 | 为 `stories.ron` 增加 `tone` 视角模板族（闭集 `Neutral/Glorify/Vilify/Piety/Grief`），同一 `StoryCard` 只换 `text_key/args`，不改 `cited_event_ids`；与 06 §6.3「读取时重写」合并为单一 `render_event(ev, observer, tone)` 入口 | Should | I-05 debate C-07；22 §4.2 `RenderedText::Observed` `[实证-本地]` |
| `TX-02` | 22 章 §3.2 / `chronicles.ron` | 编年史模板校验追加「词形/占位子集」规则：只允许 `{arg}`、`{arg:plural}`、`{arg:gender}` 三类占位；禁止条件/循环/算术；`validate()` 报错带 `file:line:col + did_you_mean` | Must | LORE §5.3(c) 模板纪律；Fluent 子集 `[实证]` |
| `TX-03` | 22 章 §9.6 / `STORY_SIFT` | 模板变体选择保持 `stream(seed, STORY_SIFT, thread_id, 0, SALT_STORY_VARIANT)`，但增加「变体环」状态：最近 `variants` 次不重复（仅展示层，不读全局 RNG） | Should | 22 §6.8；rand_chacha `[实证]` |
| `TX-04` | 新增 `barks.ron`（22 owner，视图层） | 建立 Bark 表：`trigger/conditions/weight/cooldown(主体+全局)/variants/priority/channel/speaker/tone`；每 tick 最多输出 N 条；与 toast/教学提示共用 `text_key` 命名空间 `bark.*`/`ui.*` | Should | 22 事件模型；`CONTENT_ONBOARDING` 视图层纪律 `[实证-本地]` |
| `TX-05` | I-05 D-lite C-14 | 童谣/谶语采用 Tracery 风格语法子集（`rhyme_templates.ron`），自研展开器：深度 ≤8、长度 ≤120 字、确定性 seed、`cite_event_ids` 必填、`is_fact=false` 水印 | Should | Tracery 生态实证；I-05 C-14 `[实证]` |
| `TX-06` | I-05 D-lite C-04 | `legend_distortion.ron` 用闭集失真操作符（7 个：Exaggerate/SwapRole/Apotheosize/DropDetail/Conflate/ShiftEra/AddOmens），每个算子纯函数 + 夹具；事实账本永不改写；UI 强制「民间传说（与史实不符）」水印并可一键对照史实 | Should | I-05 C-04；待补外部谣言模型 `[待验证]` |
| `TX-07` | 21 章 §5.7 / `dooms.ron` | 末日预言文本拆为 `omen_text_key + args`（替代 `omen_text_zh` 直写句子）与「预兆栏」展示模板；`DoomOmen`→`DoomStarted`→`DoomEnded|DoomAverted` 四态各配模板变体（含「预言落空」文本），全部走 22 模板纪律 | Should | 21 §5.7；LORE §4.5；22 §1.7 模板键纪律 `[实证-本地]` |
| `TX-08` | I-06 辩题 7 / 回放字幕 | 影片/高光字幕一律用 `ChronicleEntry.text_key+args`/`StoryCard` 模板；若启用 24 章旁白，仅消费已录制 `NarrativeRecord`（段 21），导出不联网、不重调模型；新增「字幕可读性评测」夹具（100 条 Permanent/Important 编年史人工 1–5 分） | Should | I-06 debate 辩题 7 `[实证-本地]` |

## 4. 初步开放问题（Q-TX）

| 编号 | 问题 | 建议 | 状态 |
|---|---|---|---|
| `Q-TX-01` | 消息表格式：纯 `{arg}` 自研 vs Fluent 子集（`fluent-bundle`）？ | 首版纯 `{arg}` + 可选 `select`；若多语言（英/日）需要复数/性别时再切 Fluent | 待主进程/R2 |
| `Q-TX-02` | Bark 是否入档？ | 不入 `world_hash`；「最近使用环」可入 profile 或不入档（读档后允许重复一条，避免新增状态） | 待 12/22 |
| `Q-TX-03` | 说书人任务名：`StoryVoice` 新任务 vs `StoryExtend.tone` 扩展？ | 优先扩 `StoryExtend` 的 `tone/style_id` 参数（复用录制键/预算/审核），若输出格式差异大再立新任务 | 待 24 owner |
| `Q-TX-04` | 失真算子的随机消耗与 `SALT_LEGEND` 派生流是否每条 `LegendEntry` 固定 k 个随机数（分支无关）？ | 是：每条目固定 3 个抽样（是否失真/算子/参数档），保证「消耗与分支无关」 | 待 22/06 |
| `Q-TX-05` | TTS 语音 Bark 是否首版做？ | 首版不做（体积/许可/合规/本地化成本）；仅保留 `bark.voice_key` 预留字段 | 待主进程 |

## 5. 待续清单（恢复后按序完成）

1. **外部核验（范围 1）**：Valve L4D `ResponseRules`/Vocalize（Valve Developer Community Wiki、Elan Ruskin GDC 2012「Rule Databases for Contextual Dialog and Game Logic」、GDC 2016「AI-driven Dynamic Dialog through Fuzzy Pattern Matching」）；Hades/Bastion 叙事语音（Supergiant 访谈/GDC）；RimWorld `InteractionDef`/`RulePack` 语法系统与 `Tale` 系统；DF 事件文本与 Steam 版生成诗歌/书籍；Paradox 本地化命令（CK3/Vic3 `[GetTitleByKey]`、条件本地化）；Kingdom Come（若资料不足则标 `[待验证]` 并降权）。
2. **外部核验（范围 3）**：DF Legends/DFHack；CK3 chronicle/legends；Wildermyth「comic panels」；Caves of Qud 历史生成（Jason Grinblat 演讲）；Versu/Praxis（Richard Evans）；Markov/grammar-based NLG 对比。
3. **外部核验（范围 2/5/6）**：离线 TTS 选型（Piper/Kokoro/Kitten TTS 的许可证与中文支持）；AI 声线合规（EU AI Act Art.50、中国《人工智能生成合成内容标识办法》2025-09-01、Tennessee ELVIS Act）；谣言传播/Daley-Kendall/iterated learning 失真实验；LLM 事实保持校验（FActScore、SelfCheckGPT、NLI faithfulness、数字/实体保持规则）。
4. 把 TX 扩到 ≥15 条、Q-TX 扩到 ≥8 条；正文补到 ≥5,000 汉字；补 `SOURCES.md` 全部条目（名称/来源/机制/适用点/风险/URL+日期 2026-12-18）；向 `INBOX.md` 追加 1 条（待正文定稿后，避免半成品污染）。
5. 自检：检查 `ext-research` 命名与编号不与 LN/其他 ext 冲突；核对 22/24/21 章引用行号；复核 `CONTENT_WORLD_LORE` §4.5/§5.3/§5.4/§6 一致性。

---

*阶段存档结束。恢复时请直接读取本文件 §5 待续清单与 `SOURCES.md`；无需重读本文已列本地材料。*
