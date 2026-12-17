# Agent Note: 在线文档站（docs.spacestation14.com）的定位、与 docs 仓库及源码的版本差异处理

Status: implemented

## Problem

本项目同时存在三种关于 Space Station 14 / Robust Toolbox 的知识来源：① 在线 mdBook 文档站 https://docs.spacestation14.com ；② 其源仓库 `space-wizards/docs`（页面 HTML 内嵌的 git-repository-url 指向 `blob/master/src/en/...md`）；③ 游戏/引擎源码仓库（`space-station-14`、`RobustToolbox`）。三者更新节奏不同，在线站存在明确标注「Out of Date / Work in Progress / Placeholder / TODO」的页面，也存在内容仍在讲旧方案却未删的段落（如 ECS 页的「TODO: finish this」、UI 页的 StyleNano 旧写法）。调研必须记录：抓取了什么、哪些内容可信、与源码/仓库如何互证，否则下游会把过期文档当现行规范。

## Decision

1. **抓取范围与方式**：2026-12-17 以 curl（代理 127.0.0.1:7892）抓取首页与 82 个正文页，全部 HTTP 200；`sitemap.xml` 返回 404（mdBook 站点不提供），导航取自首页侧栏（325 条 .html 链接，保存于 `web_refs/w05-ss14-docs-site/all_links.txt`）。每页保存原始 HTML（`page-NN.html`）与去导航纯文本（`page-NN.txt`，首行 `TITLE:`），索引见 `web_refs/w05-ss14-docs-site/INDEX.md`。
2. **选页策略**：优先 Robust Toolbox 引擎章节（ecs、ioc、serialization、netcode、transform、toolshed、rendering、user-interface、modules、server-http-api 等全部 41 页）、SS14 By Example 全部 13 页、core-tech 全部 13 页、general-development 15 页，以及 core-design / round-flow。未抓 admin/maintainer meetings、departments、社区政策等非技术页面（列出原因：与引擎架构调研无关）。
3. **版本差异的记录规则**：在报告中对每一条机制结论标注页码锚点（`page-NN.txt:行`）；凡在线页自带过期/占位/TODO 标记的，一律在正文注明（如 page-29 User Interface 与 page-52 UI Survival Guide 标 Out of Date，page-12 Toolshed 标 Work in Progress，page-82 Roundflow 为 Placeholder，page-17 引用的 `page-29` 中的 StyleNano「1318 行」旧结构已被 page-50「Sheetlet 拆分」取代）。
4. **与源码互证的优先次序**：在线页是「设计意图与约定」的第一手材料；当在线页与源码/仓库冲突时，以在线页所述「当前约定」为线索再到源码验证（例如 ECS 页的 `Entity<T>`、`Resolve`、Dirty 约定可与 14-space-station-14 源码及 15-ss14-docs 仓库报告互证）。本子报告不直接读源码，只记录「在线版可印证的 API 名与规则」。
5. **内容可信度分级**：教程/By Example 类（page-42/43/45/47/49/53/54）与引擎参考类（page-01/03/09/49/71）为高置信；工具目录类（page-14..24）是命令签名清单，易随源码变动；哲学/FAQ 类（page-01 后半、page-81）为主张而非实现细节。

## 在线站结构与 docs 仓库的对应关系

- 站点由 mdBook 生成，左侧导航章节对应 `src/en/` 下目录：`robust-toolbox/`、`space-station-14/`、`ss14-by-example/`、`general-development/`、`community/`、`admin-meetings/`、`maintainer-meetings/`、`wizden-staff/`、`meta/` 等（`home.html` 侧栏）。
- 每页 HTML 内含「Edit this page」式源链接（如 `https://github.com/space-wizards/docs/blob/master/src/en/robust-toolbox/ecs.md`），说明在线站直接从 docs 仓库 master 构建，因此在线版≈抓取时刻 docs 仓库 master 的渲染结果；docs 仓库若有分支/滞后 commit，需以其实际 HEAD 比对（属 15-ss14-docs 调研范围的交叉项）。

## Alternatives considered

### 为什么不直接从 GitHub 拉 docs 仓库 markdown 而抓网页？
任务要求固化「在线文档」快照，且需要记录站点当前渲染状态（含导航、Out of Date 徽标、链接改写等网页特有信息）。抓 HTML 同时保留原文与证据；docs 仓库对照属于另一独立目标（15-ss14-docs）。

### 为什么不只用 WebSearch/摘要？
摘要会丢掉代码块、表格（如 page-09 物理组件字段、page-71 字段增量规则、page-38 版本兼容矩阵）与页码锚点，无法做可复核引用；且页面多为长教程，摘要极易误述约束。

### 为什么不对 404 的 sitemap 做绕行抓取？
站点为 mdBook，侧栏已完整列出全部 325 条页面链接，足够覆盖；sitemap 404 只作为事实记录。

## Consequences

- 收益：82 页离线快照 + 索引 + 逐页阅读日志，报告所有结论都能回溯到 `page-NN.txt:行`；过时页已显式标注，避免下游误用。
- 代价：仅覆盖技术文档，未抓社区/管理会议页（其内容与引擎架构关联弱）；页面中提到的 GitHub PR/issue 链接未逐一抓取，属未验证外部引用。
- 维护提示：在线文档随 docs 仓库 master 滚动，本快照仅代表 2026-12-17；若后续源码调研发现 API 改名（如某命令签名或类名更替），应以源码为准并回填差异。
