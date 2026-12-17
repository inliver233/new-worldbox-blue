# Agent Note: 项目深访报告（REPORT.md）与精炼摘要（SUMMARY.md）双产物标准

Status: implemented

## Problem

43 个子智能体若各自决定报告结构，下游专题聚合就无法做横向对比（同一维度散落在不同章节名里），主进程也无法快速审查。反之，如果只要求产出简短摘要，又会丢失真正能指导自研世界模拟游戏的算法细节、数据结构与源码锚点。需要一套统一、可机械检查、且保留分层阅读路径的双产物标准：`REPORT.md` 面向深度读者与专题聚合的按需检索，`SUMMARY.md` 面向主进程审查与全量横向扫描。

## Decision

### 通用要求

- 语言：简体中文撰写正文（代码、标识符、文件名、命令、专有名词保留原文）。
- 证据：关键结论尽量给出 `相对路径:行号` 或明确符号名；无法确认的推断标 `[推断]`/`[归纳]`/`[自述]`，并在“局限与未验证项”列出。禁止编造不存在的类名、函数名、文件路径或数据。
- 不许把 README 营销话术当结论：摘要性描述必须来自源码/文档证据。
- 只读调研：不运行构建、不安装依赖、不修改仓库；允许 `rg`/`Read` 静态分析，不执行仓库内脚本。
- 产物只写两个文件：`reports/<project_id>/REPORT.md` 与 `reports/<project_id>/SUMMARY.md`（大型仓库允许中间稿放在 `reports/<project_id>/parts/`）。

### `REPORT.md` 规范章节（模板 `workspace/templates/REPORT_TEMPLATE.md`）

0. **元信息与仓库速览**；1. **项目定位与架构总览**；2. **核心模拟循环与时间调度**；3. **世界生成与环境模拟**；4. **实体、AI 与任务系统**；5. **宏观系统**；6. **关键数据模型与数据结构**；7. **架构范式与解耦机制**；8. **性能优化、并发与 GPU**；9. **存档、序列化、数据驱动与 Mod**；10. **表现层与交互/网络**；11. **可直接迁移到自研 WorldBox-like 的设计清单**（Must/Should/Nice）；12. **避坑、失败教训与未竟之处**；13. **关键源码导读路径**（8–20 条 `路径:行号 — 看点`）；14. **局限与未验证项**。不适用章节保留标题并写“不适用：<原因>”。

篇幅下限（中文字符）：tier-1 ≥ 9000；tier-2 ≥ 4500；tier-3 ≥ 2000；`web_refs` 类 ≥ 1200。鼓励 tier-1 在 9000–18000 字之间充分展开，不灌水。

> 该下限与“双产物”范围已被 [深度研究产物标准升级](2026-12-17-deep-research-output-standard.md) 上调并扩展（新增 READING_LOG/ESSENCE/APPENDIX/notes/EXTRA_INDEX、§15 架构自测、取消上限）；本篇的下限条款作历史基线，现行要求以该篇为准。

### `SUMMARY.md` 规范（模板 `workspace/templates/SUMMARY_TEMPLATE.md`）

固定头部字段（项目/来源/commit/许可证/技术栈/规模/架构范式/一句话定位/成熟度）与固定小节：`## 五大精华`、`## 可复用设计 Top 5（Must/Should）`、`## 避坑与不要照抄 Top 3`、`## 独特亮点（其他项目没有的）`、`## 对自研 WorldBox-like 的关键启示（≤5 条）`、`## 局限与未验证项`、`## 关键源码路径`、`## 置信度与推荐精读指数`。总长 1200–2800 字。

### 机械审查与人工审查

- `workspace/scripts/audit_reports.mjs --reports` 检查：文件存在、CJK 字数达标、14 个报告章节与 8 个摘要小节齐全、锚点计数，并把 `chars/cjk/summary_chars/anchors/audit_ok` 回写 `manifest.json`。
- 主进程审查时用 `node workspace/scripts/mark.mjs` 记录 `reviewed`，并对 tier-1 项目的“关键源码路径”做存在性抽检（在 `repos/<id>` 下 `rg`/文件存在性验证），发现问题打回 `rework`。

## Alternatives considered

- **只要求一份长报告，主进程自行截取摘要** — 最强论据是少一个产物、维护简单。但主进程会被 43 × 万字级文本淹没，且 SUMMARY 的结构化字段无法机械汇总，被否决。
- **只要求结构化摘要（不写长篇报告）** — 最强论据是速度快、成本低、更容易横向对比。但架构细节、算法公式、代码片段和数据布局正是自研世界模拟游戏最需要的“可施工知识”，且专题阶段需要按需回查原文，被否决。
- **用 JSON Schema 让子智能体填表** — 最强论据是机器可读、聚合脚本零解析成本。但源码洞察大量依赖叙述与代码片段，纯 JSON 会割裂上下文；改为 Markdown 固定小节 + 固定头部字段，由 `audit_reports.mjs` 做宽松校验，被否决。

## Consequences

- **收益**：所有项目产物可被同一脚本按同一口径审查、统计与横向扫描；专题子智能体可按标题/关键词精确定位任意报告小节；主进程只读 `SUMMARY.md` 即可做第一轮审查与冲突识别。
- **代价与已知上限**：字数下限可能诱导注水，需以“路径锚点数量 + 关键公式/数据 + 避坑清单 + 锚点抽检”作为质量抽查重点；tier-3 与 fork 项目内容天然较少，下限已分级下调；子智能体仍可能误读或幻觉符号，审查阶段对 tier-1 锚点抽检兜底。
- 触发重访的信号：超过 20% 产物在审查中因章节缺失或锚点虚假被打回，需收紧模板或加强任务书示例。

## Verification

- `workspace/templates/REPORT_TEMPLATE.md` 与 `SUMMARY_TEMPLATE.md` 存在并被 `AGENT_BRIEF_PROJECT.md` 引用。
- `node workspace/scripts/audit_reports.mjs --reports --update` 输出每项 `OK/WARN` 与 `cjk/min`、`anchors` 统计；`manifest.json` 中 `research.audit_ok` 反映审查结果。
