# 13-widelands 额外文档索引（EXTRA_INDEX）

> 主产物：`reports/13-widelands/REPORT.md`（755 行，22,482 汉字）与 `reports/13-widelands/SUMMARY.md`（66 行，1,573 汉字）。以下登记所有额外文档（相对 `reports/13-widelands/`）。字数按汉字（`[\u4e00-\u9fff]`）统计。

## 一、核心附加文档

| 相对路径 | 一句话内容 | 字数(汉字) |
|---|---|---:|
| `READING_LOG.md` | 66 行台账：45 个全文 Read 文件 + 21 组分段精读文件及未读原因、精读统计 | 1,581 |
| `ESSENCE.md` | 20 条精华卡：每条含机制、锚点、设计洞察、可迁移模式/伪代码、边界代价、对自研 WorldBox-like 落点 | 7,343 |
| `APPENDIX.md` | 详实附录 A–J：核心数据结构字段表、常量参数表、算法伪代码/公式、端到端调用链、115 条证据锚点索引、术语速查、未验证项、全模块普查、源码原文摘录、复现指南 | 4,391 |
| `EXTRA_INDEX.md` | 本索引，登记所有额外文档路径、一句话内容与字数 | — |

## 二、Agent Notes（7 篇，经 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 校验为 `ok`）

| 相对路径 | 一句话内容 | 字数(汉字) |
|---|---|---:|
| `notes/implemented/architecture/2026-12-17-command-queue-time-wheel.md` | **最值得抄的架构决策**：以 65536 桶时间轮命令队列作为唯一模拟推进器，统一实体行动/经济/同步/回放 | 1,427 |
| `notes/implemented/architecture/2026-12-17-flag-road-economy-lazy-split.md` | 旗-路-搬运工经济的双经济（ware/worker）与延迟分裂、五阶段 balance 与 Request/Supply/Transfer 匹配 | 1,879 |
| `notes/implemented/architecture/2026-12-17-two-thread-gross-lock-borrowing.md` | 逻辑线程与 UI 线程的粗粒度帧锁、四档重试间隔、锁借用与死锁检测 | 1,628 |
| `notes/implemented/architecture/2026-12-17-lua-description-lazy-registry.md` | Lua 描述的两阶段懒加载注册表、Add-on preload/postload 钩子与生产程序 DSL | 1,445 |
| `notes/implemented/testing/2026-12-17-headless-regression-test-pipeline.md` | 无头场景驱动回归测试：真实引擎跑 Lua 用例、随机隔离目录、存档往返循环与 ASan/LSan 扫描 | 1,397 |
| `notes/implemented/process/2026-12-17-path-filtered-ci-matrix.md` | 按变更路径裁剪的 CI 矩阵与预构建检查门（paths-filter、codecheck、文档、Lua 风格、翻译同步） | 1,239 |
| `notes/rejected/architecture/2026-12-17-global-priority-queue-command-scheduler.md` | **被否/踩坑路线**：全局 `priority_queue` 作为唯一命令调度器，因大对局性能瓶颈被定长桶时间轮替代 | 1,012 |

## 三、REPORT 分拆源文件（`parts/`，已拼接为 `REPORT.md`，保留以利单独维护）

| 相对路径 | 一句话内容 | 字数(汉字) |
|---|---|---:|
| `parts/part0.md` | 标题 + §0 元信息与仓库速览 + §1 定位/架构总览/全模块覆盖表 | 1,930 |
| `parts/part1.md` | §2 核心模拟循环与时间调度 + §3 世界生成与环境模拟 | 3,081 |
| `parts/part2.md` | §4 实体、AI 与任务系统 + §5 宏观系统 | 4,712 |
| `parts/part3.md` | §6 关键数据模型与数据结构 + §7 架构范式与解耦 + §8 性能、并发与 GPU | 2,989 |
| `parts/part4.md` | §9 存档/序列化/数据驱动与 Mod + §10 表现层与交互/网络 | 2,908 |
| `parts/part5.md` | §11 迁移清单 + §12 避坑 + §13 关键源码导读路径 + §14 局限 + §15 架构自测十问 | 6,862 |

## 四、校验记录

- 在项目根目录执行：
  - `AGENT_NOTE_ROOT=reports/13-widelands/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 7 note(s) tree and relative links verified`
  - `AGENT_NOTE_ROOT=reports/13-widelands/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 7 note(s) verified`
- `REPORT.md` 引用路径与行号曾用脚本核验：126 个不同文件路径无缺失，引用行号未越界（目录除外）。
- 全部文档字数统计命令：`python -X utf8 -c "import re,sys;t=open(sys.argv[1],encoding='utf-8').read();print(len(re.findall(r'[\u4e00-\u9fff]',t)))"`。
