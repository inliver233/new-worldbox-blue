# 19-citybound 额外文档索引（EXTRA_INDEX）

> 登记 `reports/19-citybound/` 下除 `REPORT.md`、`SUMMARY.md` 之外的所有附加文档。字数为中文字符数（CJK 统计，脚本 `re.findall(r'[\u4e00-\u9fff]')`），括号内为总字符数（含标识符/锚点/代码）。

## 主报告配套文档

| 相对路径 | 一句话内容 | 字数（中文字符 / 总字符） |
|---|---|---|
| `READING_LOG.md` | 逐文件精读台账（70+ 行：文件/行数/阅读方式/子系统/精华要点/锚点），含未读文件与原因、精读统计 | 2,127 / 20,196 |
| `ESSENCE.md` | 16 条精华提炼卡（机制+锚点+设计洞察+可迁移模式+边界代价+对自研落点），并给出总体迁移判断 | 3,924 / 17,998 |
| `APPENDIX.md` | 详实附录 A–H：核心数据结构字段表、常量参数表、≥5 段算法伪代码/公式、4 条端到端调用链（含锚点）、90 条证据锚点索引、术语/枚举速查、未验证项、中文设计观察与逐章复核要点 | 5,068 / 52,068 |
| `EXTRA_INDEX.md` | 本索引文件 | — |

## Agent Notes（`write-notes-like-deepseek` 格式，已通过 tree/format 校验）

| 相对路径 | class / lifecycle | 一句话内容 | 字数（中文 / 总） |
|---|---|---|---|
| `notes/implemented/architecture/2026-12-17-most-worth-copying-hash-diff-planning.md` | architecture / implemented | **最值得抄的架构决策**：以内容哈希原型为纽带的声明式规划差分管线（撤销/预览/同步/施工/外部注入五合一）及其必须守住的不变量 | 1,042 / 4,572 |
| `notes/implemented/architecture/2026-12-17-declarative-plan-diff-pipeline.md` | architecture / implemented | 声明式规划历史经纯函数推导与内容哈希差分生成建造动作（PlanHistory→calculate_result→actions_to→Construction） | 1,058 / 4,910 |
| `notes/implemented/architecture/2026-12-17-lane-aggregated-microtraffic.md` | architecture / implemented | 车道 Actor 聚合车辆值数组、IDM 跟驰、按实例错峰与跨车道障碍物推送（车不是 Actor） | 1,042 / 5,611 |
| `notes/implemented/architecture/2026-12-17-server-authoritative-wasm-ui-sync.md` | architecture / implemented | 服务端权威模拟 + 浏览器 WASM 同构 UI Actor + KnownState 增量同步 + 客户端程序化几何 | 1,111 / 7,174 |
| `notes/implemented/process/2026-12-17-kay-codegen-and-pinned-toolchain.md` | process / implemented | 用 kay_codegen 在构建期生成 Actor 胶水并锁定 nightly-2020-03-10 / cargo-web 0.6.24 工具链及其代价 | 734 / 4,562 |
| `notes/rejected/architecture/2026-12-17-per-lane-thread-sharding.md` | architecture / rejected | 被否路线：把每车道 Actor 单线程运行时直接扩展为按车道多线程分片；列明单线程/static mut/实例取模/线程随机等重提条件 | 787 / 3,174 |

## 校验记录

- `AGENT_NOTE_ROOT=reports/19-citybound/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 6 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=reports/19-citybound/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 6 note(s) verified`
- 锚点校验：`REPORT.md` 185 条、`APPENDIX.md` 159 条、`ESSENCE.md` 37 条、`SUMMARY.md` 34 条、`READING_LOG.md` 5 条、6 篇 Note 共 188 条，全部指向存在的文件且行号不超过文件行数（脚本逐条核对）。
