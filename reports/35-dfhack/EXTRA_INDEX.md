# EXTRA_INDEX：35-dfhack 额外文档索引

> 本文件登记 `reports/35-dfhack/` 下除任务书必交的 `REPORT.md` 与 `SUMMARY.md` 之外的全部调研产物，供主进程/专题/分册快速发现与复用。字数均为脚本统计的 CJK 汉字数（`[\u4e00-\u9fff]`），随后附总字符数；统计基准日 2026-12-17，commit `1f5f5ba`。相对路径均相对 `reports/35-dfhack/`。

## 一、核心交付物（必交，登记备查）

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `REPORT.md` | 主报告 0–15 章：DFHack 架构、双线程与钩子、世界生成与数据模型、事件、持久化、性能、迁移经验与架构自测十问（约 501 个锚点、929 行） | 22658 CJK（120019 字符） |
| `SUMMARY.md` | 主进程导航摘要：五大精华、可复用 Top 5、避坑 Top 3、对自研 WorldBox-like 启示、局限 | 1565 CJK（5901 字符） |

## 二、深度调研配套文档（§6–§8 新增）

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `APPENDIX.md` | 附录 A–G：5 个核心结构字段表、常量参数表、5 段伪代码/公式、3 条端到端调用链、147 条证据锚点索引（脚本校验 0 越界）、术语枚举、12 项未验证清单 | 4507 CJK（42140 字符） |
| `ESSENCE.md` | 20 条精华提炼卡，每条含机制+锚点、设计洞察、可迁移模式、边界代价、对自研落点 | 4925 CJK（17376 字符） |
| `READING_LOG.md` | 逐文件精读台账：81 行文件记录（25 全文 / 50 分段 / 6 检索）+ 未读文件与原因清单 | 1900 CJK（15596 字符，98 行） |
| `EXTRA_INDEX.md` | 本索引文件，登记所有额外文档与字数 | 856 CJK（3521 字符） |

## 三、Agent Notes（write-notes-like-deepseek 格式，7 篇，均已通过 verify 脚本）

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `notes/implemented/architecture/2026-12-17-most-worth-copying-structure-idl-reflection.md` | 本项目最值得抄的架构决策：XML 结构描述作单一事实源，编译期生成 C++ 与 Lua 反射，运行时只解析符号地址 | 812 CJK（2435 字符） |
| `notes/implemented/architecture/2026-12-17-cooperative-core-suspend-lock.md` | 协作式核心锁 `CoreSuspender`：每帧固定让出点串行化外部访问，登记 `toolCount` 防饿死，最外层释放清 Lua 栈 | 805 CJK（2230 字符） |
| `notes/implemented/architecture/2026-12-17-vtable-interpose-priority-chain.md` | VTableInterpose 按优先级链注入虚表方法并自动传播到子类，替代二进制补丁 | 753 CJK（2270 字符） |
| `notes/implemented/feature/2026-12-17-polling-event-manager.md` | 轮询事件管理器：高水位 ID + 快照差分 + freq 节流，从闭源模拟循环推导 15 类事件 | 757 CJK（2455 字符） |
| `notes/implemented/feature/2026-12-17-sidecar-persistent-data.md` | 旁路持久化：存档旁 JSON 侧车文件，`(entity_id, key)` 索引，负数伪 ID 借用位图空间 | 749 CJK（2632 字符） |
| `notes/implemented/feature/2026-12-17-timestream-timeskip-counter-compensation.md` | timestream 时间跳跃 + 计数器补偿，质数触发表与 `%50` 覆盖钳制防止漏扫 | 806 CJK（2453 字符） |
| `notes/rejected/architecture/2026-12-17-pgo-lto-luajit-for-dfhack.md` | 被否路线：PGO/LTO 与 LuaJIT/LLVM-JIT 会破坏 vtable 拦截所依赖的代码生成假设且语义不兼容 | 612 CJK（1790 字符） |

验证命令（在项目根目录运行，输出均含 `ok`）：

```
AGENT_NOTE_ROOT=reports/35-dfhack/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
AGENT_NOTE_ROOT=reports/35-dfhack/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
```

结果：`ok: 7 note(s) tree and relative links verified`、`ok: 7 note(s) verified`。

## 四、分册草稿（parts/，REPORT.md 的合并来源）

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `parts/p1.md` | REPORT §0–§4 草稿：元信息、定位与架构总览、核心模拟循环、世界生成与环境、实体/AI | 7081 CJK（39279 字符） |
| `parts/p1b.md` | REPORT §1.5 草稿：全模块覆盖表（每个顶层模块一行） | 1027 CJK（6226 字符） |
| `parts/p2.md` | REPORT §5–§9 草稿：宏观系统、关键数据模型、架构范式、性能优化、存档与序列化 | 6170 CJK（32937 字符） |
| `parts/p3.md` | REPORT §10–§14 草稿：表现层、可直接迁移、避坑、关键源码导读、局限与未验证 | 5766 CJK（25885 字符） |
| `parts/p4.md` | REPORT §15 草稿：架构自测——十个必须能回答的问题 | 2614 CJK（15692 字符） |

> `parts/` 为写作过程中的分块原稿，已合并进 `REPORT.md`；保留原稿是为了便于主进程按章抽取与 diff。与 REPORT.md 重复内容不计入独立知识增量。

## 五、复用指引

1. **只要结论**：读 `SUMMARY.md`（1565 字）→ `ESSENCE.md` 对应条目。
2. **要证据与行号**：`REPORT.md` 各章末尾的“锚点与证据”，或 `APPENDIX.md §E` 的 147 条锚点索引。
3. **要字段/常量/公式**：`APPENDIX.md §A–§D`。
4. **要决策记录与取舍**：`notes/` 下 7 篇 Agent Note（6 篇 implemented + 1 篇 rejected）。
5. **要核查覆盖度与未读范围**：`READING_LOG.md` 与 `REPORT.md §1.5` 全模块覆盖表、`APPENDIX.md §G`。
6. **要全部文件的字数复核**：重跑 `python` 统计脚本（CJK 正则 `[\u4e00-\u9fff]`）与 `audit_reports.mjs`（`workspace/scripts/audit_reports.mjs`）。
