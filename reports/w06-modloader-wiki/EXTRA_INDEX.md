# w06-modloader-wiki 额外文档索引（EXTRA_INDEX）

> 登记 `reports/w06-modloader-wiki/` 下除主报告/摘要外的全部产出；字数按中文字符（CJK）计，附总字符数。

| 相对路径 | 一句话内容 | 中文字数 | 总字符 |
|---|---|---|---|
| `reports/w06-modloader-wiki/REPORT.md` | 主报告（0–15 章，含端到端调用链、字段表、常量表、避坑速查表、十问自测） | 12429 | 40417 |
| `reports/w06-modloader-wiki/SUMMARY.md` | 导航摘要（固定小节） | 1807 | 6476 |
| `reports/w06-modloader-wiki/APPENDIX.md` | 附录：API/对象模型速查、44 页逐篇索引、41 条证据锚点、术语、未验证项、常量表、伪代码/公式、调用链、模块覆盖表 | 5260 | 25107 |
| `reports/w06-modloader-wiki/READING_LOG.md` | 逐文件精读台账：44 个 wiki md 逐页登记（行数/阅读方式/子系统/要点/锚点） | 1737 | 7385 |
| `reports/w06-modloader-wiki/ESSENCE.md` | 精华提炼卡：12 条（机制+锚点+洞察+可迁移模式+边界代价+自研落点） | 4140 | 12056 |
| `reports/w06-modloader-wiki/notes/implemented/architecture/2026-12-17-nml-listener-handler-and-asset-registry.md` | Agent Note：NML 两条可迁移主线（Listener/Handler 事件枢纽与 Asset 注册表） | 1195 | 2765 |
| `reports/w06-modloader-wiki/notes/implemented/process/2026-12-17-wiki-anchor-and-stub-disclosure.md` | Agent Note：wiki 调研产出的锚点/占位披露/证据分级门禁 | 914 | 1865 |
| `reports/w06-modloader-wiki/notes/rejected/architecture/2026-12-17-cross-source-backfill-from-gitbook.md` | Agent Note（rejected）：以 GitBook 与源码回填占位页（超边界被否） | 381 | 1168 |

## 备注

- 本目录未拆分 `PART_*.md`/`DEEP_DIVE_*.md`：全部正文集中在 REPORT.md 与 APPENDIX.md，精华在 ESSENCE.md，台账在 READING_LOG.md。
- 所有结论锚点限定于 `web_refs/w06-modloader-wiki/`（commit `401cc5f2954473aaa7425f27cc6f9a6e5bf0e6f1`）；未抓取外部页面，未读取 `repos/` 下任何源码仓库。
- Agent Note 已通过 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（AGENT_NOTE_ROOT=reports/w06-modloader-wiki/notes）。
