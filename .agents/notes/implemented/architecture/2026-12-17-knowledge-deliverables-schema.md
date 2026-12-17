# Agent Note: 知识体系交付物结构与可追溯性契约

Status: implemented

## Problem

本工程交付的不是代码库而是一套“架构与经验知识体系”。如果没有固定的交付物结构、ID 规则、置信度分级与追溯链，最终文档会出现：同名不同义（如 “tick”“chunk”“region”“LOD” 在不同项目含义不同）、结论无出处、索引与文件不对应、读者无法从总纲下钻到具体源码证据。需要把知识产物当作一等架构对象来定义其结构与契约。

## Decision

### 交付物树与 ID

```text
reports/<project_id>/{REPORT.md, SUMMARY.md, parts/}
synthesis/
├── themes/NN-<slug>.md          # NN = 01..20；slug 为英文短名（登记于 workspace/state/themes.json）
├── volumes/NN-<slug>.md         # NN = 01..07
├── CONFLICT_ADJUDICATION.md     # 主进程冲突裁决记录
└── MASTER_ARCHITECTURE_BIBLE.md # 总纲与总索引
.agents/notes/{implemented,rejected}/<class>/<yyyy-mm-dd>-<topic>.md
```

- `project_id` 永远使用 `manifest.json` 的 ID（`01-ashfolk` … `37-procgen-links`、`w01-gleba-itch` … `w06-modloader-wiki`）。
- 源码证据引用格式：`` `<project_id>:<repo 相对路径>:<行号>` `` 或 `` `path/to/file:line` ``（在单项目报告内可省略 project_id 前缀，在专题/分册/总纲内必须带 `project_id:` 前缀）；跨文档引用使用相对 Markdown 链接。
- 专题与分册文件名 slug 在启动前登记到 `workspace/state/themes.json`，避免漂移。

### 置信度与证据分级

| 级别 | 含义 | 写法 |
|---|---|---|
| A | 直接读到的源码/官方文档/配置，带路径或符号 | 正常陈述 + 锚点 |
| B | 由多处代码/文档合理归纳，未在单一位置显式写明 | 标注 `[归纳]` |
| C | 推断、推测或二手材料（博客/README 声称/网页自述） | 标注 `[推断]` 或 `[自述]`，进入“未验证项” |

C 级不得写成 A 级语气；冲突证据必须并列呈现。

### 统一术语表（所有层级共用，最终在总纲校准）

- **tick / 步 (step)**：一次逻辑更新；区分“逻辑 tick 间隔”与“分频周期（每 N tick）”。
- **chunk / block / submap / region**：空间分块的不同粒度；引用时注明项目原词。
- **LOD / 抽象层级**：离屏或宏观尺度下用统计/聚合代理替代逐个实体模拟。
- **确定性模拟**：相同初始状态 + 相同输入序列 → 相同状态序列（与“帧同步”区分：后者是多人实现手段）。
- **数据驱动 / 原型 (prototype) / 规则 (RAWs)**：行为由外部数据文件定义而非硬编码。
- **定向事件 (directed event)**：带明确目标实体的总线事件（SS14 术语）。
- **批处理/阶段顺序**：一次 tick 内固定的系统执行顺序与可见性边界。
- **Story Sifting（故事筛选）**：从模拟日志/事件史中按模式检索涌现叙事（Neighborly/DF 术语）。
- **LOD 聚合 / 离屏模拟**：`rtsim`（Veloren）、世界历史模拟（Worlds）等后台模拟形态。

### 交付验收门

1. 结构与链接检查：`npm run verify-notes` 通过；`node workspace/scripts/audit_reports.mjs --all --update` 报告全部报告/专题/分册的字数、章节与锚点统计。
2. 锚点抽检：对 tier-1 项目的关键路径锚点做存在性验证（每项目至少 3 条）。
3. 索引一致：总纲中每个索引项对应真实文件；`reports/` 与 `synthesis/` 产物均被总纲或分册引用。
4. 决策笔记：核心技术路线在 `.agents/notes/implemented/architecture/` 中可查，每条都有 `## Alternatives considered` 与 `## Consequences`。

## Alternatives considered

- **不预设结构，按各子智能体自由发挥** — 最强论据是尊重内容差异、避免削足适履。但 40+ 产物的格式漂移会让机械校验、交叉聚合与索引维护失效，读者也无法横向比较，被否决。
- **使用数据库（SQLite/JSONL）存所有知识再导出文档** — 最强论据是查询能力强、字段严格。但交付物是供人阅读的中文长篇技术文档，维护双份数据源成本高，且代码片段/图示不适合结构化存储；仅用 `workspace/state/*.json` 登记元数据，正文以 Markdown 为准，被否决。

## Consequences

- **收益**：任何结论可从总纲 → 分册 → 专题 → 项目报告 → 源码锚点逐级下钻；术语与置信度统一；审查脚本可机械发现缺章、缺字与未完成项。
- **代价与已知上限**：模板约束可能压制离题但高价值的发现，各报告/专题保留“独特亮点/开放问题”自由节吸收；行号锚点会随浅克隆版本漂移，要求同时写符号名，且 `manifest.json` 记录 clone 时的 commit 以便复核；锚点抽检是抽样而非全量验证。
- 触发重访的信号：发现某类项目（如 web_refs、fork）不适配 0–14 章模板，需要单独模板变体。

## Verification

- `npm run verify-notes` 通过；`workspace/scripts/audit_reports.mjs` 的章节/字数检查与 `workspace/state/themes.json` 登记一致。
- 笔记中的相对链接在 `verify-agent-note-tree` 中校验为有效。
