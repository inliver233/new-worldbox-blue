# EXTRA_INDEX — 04-songs-of-foss 额外文档登记

> 格式：`相对路径 — 一句话内容 — 字数`（字数为汉字数，由 `python -I` 正则 `[\u4e00-\u9fff]` 统计；位于 `reports/04-songs-of-foss/` 下）。

## 主交付物

- `REPORT.md` — 主报告：16 章（0–15，含 §1.5 全模块覆盖表与 §15 架构自测十问），21,915 字 — 21,915
- `SUMMARY.md` — 导航摘要（固定模板：五大精华/复用 Top5/避坑 Top3/启示等），1,702 字 — 1,702

## 深度支撑文档

- `APPENDIX.md` — 附录 A–K：数据结构、常量、伪代码 ≥3、端到端链、锚点索引、术语、未验证项、阶段 I/O 表、代码片段、作者原话、阅读清单 — 4,652
- `ESSENCE.md` — 20 条精华提炼卡（机制/洞察/可迁移模式与伪代码/边界代价/自研落点） — 5,436
- `READING_LOG.md` — 95 行逐文件阅读台账（64 行标记全文精读 + 分段/检索 + 未读原因） — 2,270

## Agent Notes（6 篇，verify=ok）

- `notes/implemented/architecture/2026-12-17-ffi-soa-layered-worldgen.md` — 最值得抄的架构决策：FFI SoA 定长数组 + 固定顺序分层世界生成管线 — 1,030
- `notes/implemented/architecture/2026-12-17-longitude-staggered-tick-scheduling.md` — 经度错峰月度槽位 + 帧预算限流的运行期调度 — 897
- `notes/implemented/feature/2026-12-17-coarse-climate-grid.md` — 256×256 粗格气候场 + 双线性上采样 + 4.3℃/km 递减 — 939
- `notes/implemented/feature/2026-12-17-elevation-ordered-hydrology.md` — 按高程降序单趟多流向汇流 + 动态湖泊 + 河网拓扑 — 988
- `notes/implemented/testing/2026-12-17-single-tile-hydrology-golden-tests.md` — 单格水文黄金值对拍（use_original/align_rng 三件套） — 827
- `notes/rejected/architecture/2026-12-17-realtime-per-tile-climate-erosion.md` — 被否路线：运行期逐格实时气候/侵蚀 — 723

## 分章草稿（REPORT.md 的拼装源件，内容已被 REPORT.md 吸收）

- `parts/p01.md` — 第 0–2 章：概览、统计、架构范式与模块划分 — 2,680
- `parts/p01b.md` — §1.5 顶层模块逐个覆盖表 — 854
- `parts/p02a.md` — 第 3.1–3.3 章：世界生成总管线、FFI/SoA 数据层、DLL 阶段 — 2,247
- `parts/p02b.md` — 第 3.4–3.8 章：岩性/气候/水文/冰川/土壤阶段细节 — 3,945
- `parts/p03.md` — 第 4–6 章：生态与群系、经济/人口、AI 决策与事件 — 2,652
- `parts/p04.md` — 第 7–10 章：时间调度、持久化、渲染/投影、调试工具 — 3,151
- `parts/p05.md` — 第 11–14 章：性能、移植/测试、避坑清单、迁移建议 — 4,587
- `parts/p06.md` — 第 15 章：架构自测十个必须能回答的问题（逐题带锚点） — 1,799
- `parts/appendix_extra.md` — 附录增补 H–K 节（阶段 I/O 表、代码片段、作者原话、阅读清单） — 1,200

## 备注

- `parts/*.md` 为过程文件，与 `REPORT.md`、`APPENDIX.md` 内容重复，不计入主交付字数；若空间紧张可整目录删除，不影响 `REPORT.md`/`APPENDIX.md` 独立完整性。
- 校验命令（项目根目录执行）：
  - `AGENT_NOTE_ROOT=reports/04-songs-of-foss/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 6 note(s) tree and relative links verified`
  - `AGENT_NOTE_ROOT=reports/04-songs-of-foss/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 6 note(s) verified`
