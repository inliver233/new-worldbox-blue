# 10-project-porcupine 额外文档索引（EXTRA_INDEX）

> 格式：`相对路径 — 一句话内容 — 字数`。“字数”同时给出中文字符数（CJK）与总字符数（含代码/表格/英文标识符）。

## 主交付物

- `REPORT.md` — 14 章深度调研报告 + §1.5 全模块覆盖表 + §15 架构自测十问（每条结论带 `路径:行号` 锚点，含字段表/常量表/伪代码/端到端调用链/25 条避坑表） — 中文 13,063 字 / 总 83,801 字符
- `SUMMARY.md` — 供主进程快速扫描的导航摘要（固定模板：五大精华/可复用 Top5/避坑 Top3/独特亮点/启示/局限/路径/置信度） — 中文 1,263 字 / 总 5,858 字符

## 深度与结构化记录

- `READING_LOG.md` — 逐文件精读台账（主表 119 条：行数、阅读方式、覆盖子系统、精华要点、关键锚点；全文 98 条 / 分段 19 条；末尾列明未读文件与原因） — 中文 2,774 字 / 总 23,537 字符
- `ESSENCE.md` — 18 条精华提炼卡（每条：机制+锚点 / 设计洞察 / 可迁移模式 / 边界代价 / 对自研 WorldBox-like 落点；含 1 条反例精华与 1 条教学取舍精华） — 中文 5,142 字 / 总 21,651 字符
- `APPENDIX.md` — 详实附录 A–J：核心数据结构字段表、关键常量与参数表、7 段算法伪代码/公式、2 条端到端调用链、90 条证据锚点索引、术语/枚举速查、未验证清单、数据文件中文速查、公式补编、源码原文摘录 — 中文 4,538 字 / 总 51,105 字符
- `BUG_CATALOG.md` — 30 条缺陷/反例/坏味道目录（高/中严重度分表，逐条含位置、触发条件、证据、建议）+ 结构性未竟之处清单 — 中文 1,932 字 / 总 9,610 字符
- `DEEP_DIVE_JOBS_AND_AI.md` — 任务→角色状态机→寻路协作机制深读专题（全景流图、Key 源码节选 ≤30 行、GetJob 缺陷分析、两级寻路复杂度、失败模式与迁移建议、片段索引） — 中文 1,770 字 / 总 13,768 字符

## Agent Notes（write-notes-like-deepseek 规范，verify 通过）

- `notes/implemented/architecture/2026-12-17-data-driven-scripted-furniture-components.md` — 本项目最值得抄的架构决策：XML 原型 + 字符串参数树 + BuildableComponent 组合 + Lua 事件钩子四件套 — 中文 1,115 字 / 总 5,197 字符
- `notes/implemented/architecture/2026-12-17-room-floodfill-gas-thermal.md` — 房间泛洪 + 房间级气体与内能模型作为太空环境模拟底座的决策、替代方案与边界 — 中文 1,202 字 / 总 4,943 字符
- `notes/implemented/architecture/2026-12-17-mod-folder-runtime-script-loading.md` — StreamingAssets Mod 目录：同名追加/XML 覆盖 + MoonSharp/Mono.CSharp 双脚本运行时的决策与安全代价 — 中文 1,071 字 / 总 4,640 字符
- `notes/implemented/feature/2026-12-17-priority-jobqueue-state-machine.md` — 三路分流 JobQueue + 链式 State 的居民调度：设计、替代方案（Utility AI/私有任务表等）与已知缺陷 — 中文 1,196 字 / 总 4,889 字符
- `notes/rejected/architecture/2026-12-17-scan-dequeue-job-assignment.md` — 被否/踩坑路线：照抄“扫描即出队”的任务派工（丢任务、跳项、空引用、可重入风险与重提条件） — 中文 1,052 字 / 总 3,011 字符

## 其他

- `parts/` — 空目录（本次未产生中间稿，全部内容直接成稿）。

## 推荐阅读顺序

1. `SUMMARY.md`（5 分钟总览）→ 2. `ESSENCE.md`（提炼精华与迁移模式）→ 3. `REPORT.md`（完整论证与避坑）→ 4. `notes/`（决策级记录，先看“最值得抄”的 `2026-12-17-data-driven-scripted-furniture-components.md` 与 rejected 篇）→ 5. `APPENDIX.md` / `BUG_CATALOG.md` / `DEEP_DIVE_JOBS_AND_AI.md`（施工时查表）→ 6. `READING_LOG.md`（核对证据与未读范围）。
