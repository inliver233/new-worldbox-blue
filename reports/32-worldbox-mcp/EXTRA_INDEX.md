# 32-worldbox-mcp 额外文档索引（EXTRA_INDEX）

> 所有文件位于 `reports/32-worldbox-mcp/`。字数列为**中文字符数（CJK）**，括号内为总字符数；“路径 — 一句话内容 — 字数”。

## 主交付物

- `REPORT.md` — 15 章深度调研报告：元信息、三地址架构、推断的 WorldBox 内部架构图、主线程调度/时间控制、网格/地形模型、Actor/王国/城市字段、双层数据结构表、常量表、端到端调用链、并发/性能、存档/Mod、29 工具、迁移清单 Must/Should/Nice、11 条 gotcha、源码导读、架构自测十问 — 中文字符 15,881（总 95,548，738 行）
- `SUMMARY.md` — 1200–3000 字导航摘要（五大精华、Top5 可复用设计、Top3 避坑、独特亮点、启示、局限、关键路径、置信度）— 中文字符 1,575（总 8,032）

## 额外文档

- `APPENDIX.md` — 详实附录：A 核心数据结构字段表（WorldBox 侧 30+ 行 + 桥侧 15 行）、B 关键常量参数表、C 算法伪代码/公式（6 段：帧调度、委托选择/脉冲/笔刷、资产枚举、Levenshtein、截图缩放/路径包含/有界读取）、D 端到端调用链 2 条、E 证据锚点索引 90 条、F 术语/枚举速查、G 未验证项、H 额外 20 条工程经验与反例、I 阅读复用路径 — 中文字符 4,433（总 41,711，428 行）
- `ESSENCE.md` — 15 条精华提炼卡（每条含机制+锚点、设计洞察、可迁移模式、适用边界与代价、对自研落点；末条为反例清单）— 中文字符 4,655（总 17,482，131 行）
- `READING_LOG.md` — 逐文件精读台账（88 行表格、其中 85 个文件全文精读：文件/行数/阅读方式/子系统/精华要点/锚点）+ 未读文件与原因 — 中文字符 1,879（总 13,691，107 行）
- `EXTRA_INDEX.md` — 本索引 — 中文字符 602（总约 2,000）

## Agent Notes（write-notes-like-deepseek 格式，6 篇，verify 通过）

- `notes/implemented/architecture/2026-12-17-most-worth-copying-decision-three-primitives-and-discovery.md` — 本项目最值得抄的架构决策：三原语动作 + 运行时资产发现 + 纯函数策略层（含真实备选与代价上限）— 中文字符 1,099（总 4,394）
- `notes/implemented/architecture/2026-12-17-playerloop-main-thread-dispatcher.md` — PlayerLoop 注入的主线程调度器为何取代 MonoBehaviour：有界队列、排队 deadline、per-frame job 与阻塞 I/O 禁忌 — 中文字符 1,030（总 3,796）
- `notes/implemented/architecture/2026-12-17-two-registry-asset-vs-live-manager.md` — 资产模板库 vs 活体管理器的双注册表，统一 `IEnumerable` 遍历与 MetaSystemManager 缺 `getSimpleList` 的教训 — 中文字符 885（总 3,853）
- `notes/implemented/testing/2026-12-17-linked-source-pure-logic-tests.md` — 纯逻辑抽离 + 链接源码的无游戏测试策略，与真机兼容矩阵（✅/🔵/⚠️/❌）— 中文字符 989（总 3,831）
- `notes/implemented/process/2026-12-17-pinned-deps-compat-matrix-doc-generation.md` — 依赖钉死宿主版本、构建 SHA256 溯源、gen-docs 单一事实来源与真机验证流程 — 中文字符 983（总 3,470）
- `notes/rejected/architecture/2026-12-17-main-thread-save-read-relying-on-queue-deadline.md` — 被否路线：把存档读取/路径解析放进主线程等待 30s 排队 deadline（deadline 不中断已开始 I/O，会冻住游戏）— 中文字符 722（总 2,230）

## 复核命令

- 笔记结构/格式校验（项目根目录执行，均输出 `ok`）：
  - `AGENT_NOTE_ROOT=reports/32-worldbox-mcp/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts`
  - `AGENT_NOTE_ROOT=reports/32-worldbox-mcp/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts`
