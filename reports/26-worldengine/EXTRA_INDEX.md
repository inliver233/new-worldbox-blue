# 26-worldengine 额外文档索引（EXTRA_INDEX）

- 项目：26-worldengine（WorldEngine，commit `3b9113e`）
- 路径约定：下表的相对路径均相对于本文件所在目录 `reports/26-worldengine/`。
- 字数口径：`中文字符数 / 总字符数`（用 Python 统计 `[\u4e00-\u9fff]` 与全文长度）。

## 主文档（导航用）

- `REPORT.md` — 0–15 章深度调研主报告（含端到端调用链、字段表、常量表、14 章 + 架构自测十问） — 15056 中文字符 / 105597 总字符
- `SUMMARY.md` — 1200–3000 字导航摘要（含五大精华、Top 5 设计、Top 3 避坑、配套文档导航） — 1432 中文字符 / 6037 总字符

## 额外文档

- `READING_LOG.md` — 逐文件精读台账（37 行登记，覆盖核心源码 23 个全文 + 测试/文档/构建配置，末尾列未读文件与原因） — 1186 中文字符 / 7577 总字符
- `ESSENCE.md` — 12 条精华提炼卡（每条：机制+锚点 → 洞察 → 可迁移模式/伪代码 → 边界与代价 → 对自研 WorldBox-like 落点） — 3467 中文字符 / 12417 总字符
- `APPENDIX.md` — 详实附录：全模块覆盖表、数据结构字段表、常量参数表、4 段公式/伪代码、端到端调用链、44 条证据锚点索引、术语速查、未验证清单、关键源码片段逐段解读、5 组取舍对照、0–15 章锚点密度自查 — 5094 中文字符 / 37788 总字符
- `notes/implemented/architecture/2026-12-17-offline-stage-pipeline-with-frozen-subseeds.md` — Agent Note：离线分阶段生成管线与冻结子种子表（最值得抄的架构决策） — 1114 中文字符 / 4662 总字符
- `notes/implemented/architecture/2026-12-17-layered-world-and-dual-serialization.md` — Agent Note：`World.layers` 图层字典、阈值/分位包装与 protobuf/HDF5 双格式存档 — 948 中文字符 / 4866 总字符
- `notes/implemented/feature/2026-12-17-two-axis-holdridge-and-percentile-climate-bands.md` — Agent Note：两轴 Holdridge 生命带与分位阈值气候分级（含 7×8 映射与元类注册） — 1097 中文字符 / 5009 总字符
- `notes/implemented/feature/2026-12-17-river-erosion-and-droplet-watermap.md` — Agent Note：河流侵蚀五步与雨滴水量图双轨水文（常量、复杂度与迁移建议） — 1355 中文字符 / 5212 总字符
- `notes/implemented/testing/2026-12-17-blessed-images-simplex-golden-and-rng-lock.md` — Agent Note：blessed 图像、噪声金值与 RNG 序列锁的生成回归测试策略 — 1102 中文字符 / 3846 总字符
- `notes/rejected/architecture/2026-12-17-pickle-world-serialization.md` — Agent Note（rejected）：用 pickle 保存世界状态——0.19 已移除，跨语言/版本/安全均不满足 — 484 中文字符 / 1712 总字符

## 校验状态

- Agent Notes 目录校验：`AGENT_NOTE_ROOT=reports/26-worldengine/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 6 note(s) tree and relative links verified`
- Agent Notes 格式校验：`... verify-agent-note-format.ts` → `ok: 6 note(s) verified`
- 统计：额外文档 9 份（含 6 篇 Agent Note：5 implemented + 1 rejected）；精读核心文件（全文）23 个；READING_LOG 登记 37 行；ESSENCE 12 条；APPENDIX 锚点索引 44 条。
