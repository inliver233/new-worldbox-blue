# 15-ss14-docs 深度调研报告：Space Station 14 docs（Space Wizards 开发者文档站）

> 说明：本仓库是**文档仓库**（mdBook 站点），不含游戏/引擎的 C# 源码。文中所有路径均相对 `repos/15-ss14-docs/`；正文引用的 `Content.Shared/...`、`Robust.Shared/...` 等符号来自文档中的代码片段与叙述，并非本仓库内存在的文件。凡涉及实现细节而文档未展开处，均标 `[推断]`/`[归纳]`。本报告定位为对 14-space-station-14 / RobustToolbox 源码调研的“设计意图、工程规范与工作流”互补材料。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：Space Station 14 docs（Space Wizards Development Wiki） / https://github.com/space-wizards/docs / `repos/15-ss14-docs`
- commit：`e2497422b85f3e6f648234dd17439622642818ff`（提交时间 2026-12-14T16:23:04-08:00，提交信息 “Reorganize links”；本地为单提交浅克隆，历史不可用）
- 规模：611 个文件（含 `.git` 之外），其中 `src/` 下 Markdown 文档 340 个、约 49,313 行、约 416,976 个英文词；图片 218 张 PNG 加 5 个 GIF 等；`src/` 约 33MB。另有 93 篇 `maintainer-meetings`/`admin-meetings` 会议纪要；`src/ru/` 仅有 6 个俄语模板文件，说明多语言站点尚处起步（`src/SUMMARY.md` 中亦仅列出英文内容）。
- 主要语言与工具链：Markdown（Markdown + mdBook 预处理扩展）、少量 Python 测试脚本（`tests/test_summary.py`、`tests/test_image_links.py`）、SCSS/CSS、JS（`scripts/nav-additions.js`、mermaid.min.js）、Nix（`flake.nix`、`shell.nix`）与 GitHub Actions。
- 许可证：Mozilla Public License v2.0（`LICENSE`，README.md:30 声明）。
- 维护状态：活跃。最近提交 2026-12-14，`src/en/maintainer-meetings/` 的会议纪要一直记录到 `maintainer-meeting-2026-11-21.md`；CI 在每次 PR/push 上构建站点并跑链接检查（`.github/workflows/test.yml`、`test-summary.yml`、`test-image-links.yml`）。
- 一句话定位：Space Wizards 联邦旗下项目的官方开发者文档总站，覆盖 Robust Toolbox 引擎、Space Station 14 主体游戏、Launcher 与服务器运维，是理解 SS14 架构设计意图、编码规范、内容贡献流程与调试手段的一手“规范来源”。

站点构建配置 `book.toml:1-60` 给出完整工具链：`mdbook` 0.4.36 + 预处理插件 `mdbook-mermaid`、`mdbook-admonish`（3.0.1）、`mdbook-emojicodes`、`mdbook-template`、`mdbook-embedify`、`mdbook-linkcheck`（`warning-policy = "ignore"`，因绝对链接与 LaTeX 误报太多）；HTML 输出启用 `mathjax-support = true`、`fold level = 1`、摘要可折叠、`playground.runnable = false`（注释调侃 “sorry we arent rustpilled :(”）；`edit-url-template` 指向 `space-wizards/docs` 的 master 分支，`git-repository-url` 指向 `space-wizards/space-station-14`（`book.toml:22-27`）。`book.toml:38-75` 维护了从旧 Wiki.js 迁移到 mdBook 的几十条重定向表，用 `.../index.html` 模拟旧链接以避免“死链地狱”，这是老项目文档迁移的实用做法。CI 在 `.github/workflows/test.yml` 中先装 Rust，再用 `taiki-e/install-action` 精确钉住 `mdbook@0.4.36,mdbook-admonish@1.14.0,mdbook-linkcheck@0.7.7,mdbook-mermaid@0.12.6,mdbook-template@1.1.0,mdbook-emojicodes@0.3.0,mdbook-embedify@0.2.11`，随后 `mdbook build` 并上传 `./book/html` 产物。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

README.md:3-17 说明本站是“所有 Space Wizards 项目的基于 mdBook 的开发者文档”，服务对象包括 mapper、spriter、活跃/潜在贡献者、想复用引擎的自研项目、fork 开发者等；其自述优势为“一等公民的 git 支持、人人可改、mdBook 广为人知、无需登录与额外托管、添加/修改页面摩擦极低、可深度定制、最终支持本地化”。`src/en/meta/docs-are-for-discoverability.md` 与 `guide-to-editing-docs.md:1-11` 强调“Web 编辑是受鼓励的”，与主代码仓库禁止纯网页编辑 PR 的政策相反，体现“降低文档贡献门槛”的组织取向。

从内容看，文档站的“设计目标”不是 API 自动生成，而是：① 把 SS14/RobustToolbox 中容易踩坑的约定写清楚（如 ECS 边界、网络预测、YAML 继承）；② 给新贡献者一条从环境搭建到第一个 PR 的路径（`ss14-by-example` 系列）；③ 沉淀管理员、维护者、服务器运营的流程政策（`wizden-staff/`、`server-hosting/`、`community/admin/`）。

### 1.2 顶层模块图与目录职责表

```mermaid
flowchart TD
    ROOT[src/] --> IDX[index.md 入口/导航]
    ROOT --> SUM[SUMMARY.md 目录树]
    ROOT --> EN[en/]
    EN --> GEN[general-development 入门/规范/调试/构建]
    EN --> EXAM[ss14-by-example 教程: ECS/网络/预测/本地化/UI/测试]
    EN --> RT[robust-toolbox 引擎设计文档]
    EN --> SS14[space-station-14 玩法/部门/核心系统]
    EN --> SRV[server-hosting 运维部署]
    EN --> COM[community 管理员/基建]
    EN --> STAFF[wizden-staff 维护者/版主流程]
    EN --> LAUNCH[other-projects/launcher]
    EN --> SPEC[specifications 规范: RSI/Generic Attribution]
    EN --> META[meta 文档站自身说明]
    EN --> TPL[templates 文档模板/admonish]
    EN --> GALLERY[assets 图片资源]
    EN --> MEET[maintainer-meetings + admin-meetings 会议纪要]
    ROOT --> RU[ru/ 俄语模板(未完整)]
```

目录职责可据 `src/SUMMARY.md`（全书目录）与文件分布归纳：

| 目录 | 职责 | 代表文件 |
|---|---|---|
| `src/en/general-development/` | 开发环境、代码库组织、编码规范、调试工具、YAML/配置速成、翻译贡献 | `codebase-info/conventions.md`、`codebase-info/codebase-organization.md`、`tips/debugging-tools.md`、`tips/yaml-crash-course.md` |
| `src/en/ss14-by-example/` | 手把手教程：用 ECS 做一个自行车喇叭、动态图标、YAML 继承、网络、预测、Fluent 本地化、UI、集成测试 | `prediction-guide.md`、`basic-networking-and-you.md`、`fluent-and-localization.md`、`your-first-integration-test.md` |
| `src/en/robust-toolbox/` | 引擎级概念：ECS、IoC、序列化、原型与部分原型、网络实体的连接序列、Toolshed 控制台、物理/网格、渲染与光照、沙箱、版本兼容、HTTP API | `ecs.md`、`serialization.md`、`partial-prototypes.md`、`transform/physics.md`、`transform/grids.md`、`toolshed.md` |
| `src/en/space-station-14/` | 游戏层：核心设计支柱、各核心系统（身体、化学、建造、可破坏、设备网络、节点网络、NPC/HTN、行星地图光照）、部门与提案、规则/世界观 | `core-design.md`、`core-tech/npcs.md`、`core-tech/construction.md`、`core-tech/device-network.md` |
| `src/en/server-hosting/` | 服务器托管、CDN、OAuth、回放、锁死排查 | `server-hosting/server-replay-recording.md`、`maintenance/debugging-server-lockups.md` |
| `src/en/wizden-staff/` | WizDen 维护者/版主政策、代码所有者、内容评审、发布流程 | `maintainer/content-review-procedure.md`、`release-procedure.md` |
| `src/en/community/`、`src/en/admin-meetings/`、`src/en/maintainer-meetings/` | 社区规则、管理工具、基础设施参考、会议纪要（93 篇，2021-09 至 2026-11） | `admin/admin-tooling.md`、`infrastructure-reference/wizards-den-infrastructure.md` |

### 1.3 模块依赖方向、分层边界与入口

文档站在内容层面反复强调**三层程序集边界**（`codebase-organization.md:5-16`）：`Client`（仅客户端：UI 等）、`Server`（仅服务端：大气、植物等权威逻辑）、`Shared`（双方共用：网络预测代码与网络消息）；依赖方向严格为 `Client/Server → Shared`，**Shared 只能访问 Shared**。文档站自身作为内容体系的“入口”是 `src/index.md:1-40`（开发者警告、Discord/FAQ/论坛、贡献入口、Getting Started 链接、仓库列表）与 `src/SUMMARY.md`（全站目录，约 495 行）。

对自研项目而言，这个“文档/教程/规范/例会纪要”四层结构与内容分类方式本身值得借鉴：机制说明、操作手册（新人教程）、规范（conventions）、决策记录（meeting notes）各自独立成区，避免把“为什么”淹没在 API 手册里。`src/en/templates/` 提供 `proposal.md`、`design-doc`、`porting.md`、`stub.md`、`wip.md`、`legacy.md`、`outdated.md`、`toolshed-command-head.md` 等模板，配合 `mdbook-template` 预处理（`book.toml:16-17`），使文档可按统一格式标注“过时/移植/提案”。

## 2. 核心模拟循环与时间调度

文档站不含引擎主循环源码，但多篇文档给出了 SS14/RobustToolbox 的调度语义与更新约定，是自研固定步长模拟的重要参考：

1. **tick 与属性更新**：`basic-networking-and-you.md:323` 不具名提到“多线程 PVS 足够快到支撑 20 ticks-per-second 下 >250 名玩家”，可推知 SS14 服务器 tick 率为 20 TPS `[自述]`。系统可按 tick 执行 `Update(float frameTime)` 遍历 `EntityQueryEnumerator<T>`（`prediction-guide.md:414-431`）。
2. **事件驱动优先**：`conventions.md:533-534` 明确要求“能用事件响应就不要每 tick 更新”，理由是单系统可能仅占 0.5% CPU，但“100 个系统都这么干”就是不必要开销。更新循环只应留给确实需要周期性工作的系统。
3. **定时循环的推荐写法**：`prediction-guide.md:433-507` 对比两种写法——旧式累加 `Accumulator += frameTime`（每 tick 改字段，会令预测网络同步代价巨大）与推荐写法“在组件里保存 `TimeSpan NextUpdate`（`[DataField(customTypeSerializer: typeof(TimeOffsetSerializer))]`、`[AutoNetworkedField, AutoPausedField]`），每 tick 只在 `CurTime` 越过时间点后 `NextUpdate += UpdateInterval` 并 `Dirty`”。文中特别指出**不要写 `NextUpdate = curTime + interval`**，因为“每次更新会吃掉余量”，长时程下产生累积误差（`prediction-guide.md:493-497`）；同时为了持久化（读档时不同游戏时间不改变结果）必须用 `TimeOffsetSerializer`，防止存档时间漂移（`prediction-guide.md:448-452`）。
4. **暂停与实体暂停**：`[AutoGenerateComponentPause]` + `[AutoPausedField]` 让组件内 `TimeSpan` 在实体被暂停/恢复时自动平移，否则“暂停后所有更新循环会瞬间全部触发”（`prediction-guide.md:446-447`、`conventions.md:640-665`）；对绝对时间字段统一推荐 `TimeOffsetSerializer`（`conventions.md:667-684`）。
5. **模拟内/模拟外（in-simulation vs out-of-simulation）**：`conventions.md:797-833` 以“如果管理员暂停游戏，这段逻辑该不该停”作为判据：实体交互、物理、大气、IC 聊天、回合状态属于模拟内，用 `EntitySystem`、`IGameTiming.CurTime`、网络化实体事件；OOC、AHelp、投票、数据库/Webhook 属于模拟外，用 IoC 管理器、`IGameTiming.RealTime`/`Stopwatch`/`DateTime`、自定义 `NetMessage`。该表（`conventions.md:828-832`）几乎是“模拟层与元服务分层”的判定标准。文档还提到服务器在无玩家时会自动暂停以节省资源（`conventions.md:820-822`）。
6. **大气设备更新顺序问题**：`departments/atmos/atmos-design-choices.md:85-120` 记录了“设备排队逐个更新”导致的顺序依赖：串联的 Filter 若按 F1→F2→F3 更新，同样 n mol 气体一 tick 内穿三级；顺序不同则需多等一个 atmostick，玩家难以复现。文档将其列为应当消除的“实现细节泄露”，并指向“大规模气网模拟”这一公开难题。这提示自研世界模拟若有“管道/传送/物流”链式更新，必须注意更新顺序带来的不公平与不确定性。
7. **异步编码的禁令**：`conventions.md:508-512` 要求 DoAfter 等“永远用事件而不用 async”，因为“async 对模拟代码极具传染性、不可序列化、代码丑陋”。进度条/延迟行为以事件与可序列化状态表达，这是保证存档/预测/回滚一致的关键。
8. **网络连接的固定序列**：`netcode/connection-sequence.md:5-68` 用序列图完整列出客户端接入步骤：Lidgren 连接 → 登录握手（可选鉴权：`MsgLoginStart` → `MsgEncryptionRequest` → 客户端 POST `/api/session/join` → `MsgEncryptionResponse` → 服务器 `GET /api/session/hasJoined`）→ `Connecting` 事件（内容可拒绝）→ `MsgLoginSuccess` → 双方建 `NetChannel` → StringTable 握手（`MsgMapStrServerHandshake` 等）→ `NetManager.Connected` → 客户端上发 `MsgConVars`/`MsgConCmdReg` → 服务端 `PlayerManager.NewSession` 与 `UploadedContentManager` 并行上传资源与原型（`NetworkResourceUploadMessage`、`GamePrototypeLoadMessage`）→ 会话状态依次置为 `Connected`/`InGame` → 开始发送游戏状态。对自研多人游戏，这份“握手-同步-进入”阶段划分是现成的状态机清单。

## 3. 世界生成与环境模拟

本仓库不是程序源码，**没有世界生成管线（噪声/板块/侵蚀/水文/气候/群系）的算法描述**——这部分“不适用”。但与“环境模拟”相关的设计文档有三类：

1. **行星地图（planetmap）渲染管线**：`space-station-14/core-tech/planet.md:1-45` 描述行星地图的光照实现步骤：先取放大光照目标（为模糊保留屏外像素）→ 在“屋顶（rooves）”瓦片及其上实体画屋顶色（通常黑色）→ 画瓦片发光（tile emissions）→ 做比默认更强的模糊 → 对屏上每个实体取其组件里存的“shadow points”，沿太阳阴影方向挤出成多边形（典型六点菱形）并用模板缓冲（stencil）画到屏幕，避免重复绘制；文档还坦白“写文档时忘了清理旧清屏色”。这属于渲染层，不构成地表模拟。
2. **大气设计取向（“太空是冷的”是戏剧化而非物理）**：`departments/atmos/atmos-design-choices.md:9-45` 明确“追求准真实而非 1:1 模拟”；举例说理想气体自由膨胀本不降温，SS14 特意让气体在真空中冷却以营造“被太空抽空的站内很冷”的戏剧效果；宇航服散热在现实中是难题，游戏里反而让暴露在太空的玩家变冷，以把太空活动变成“要付出装备准备”的挑战。这是“**可读性/戏剧性优先于物理正确性**”的典型设计声明，对 WorldBox 式世界模拟的“环境规则该做到多真”很有参考价值。
3. **大气网络/电力求解的文档化设计**：`departments/engineering/pow3r.md:5-9` 的 TL;DR：不再用大电池“无限兜底”，电网在大波动下可能欠压，电池需要时间“爬坡（ramp up）”；`pow3r.md:65-85` 对比两种求解策略 `GraphWalkSolver`（树/有向无环图遍历，复杂且对非树图不友好）与 `BatteryRampPegSolver`（SS13/MC 模型的改进：把电池输出爬坡的下限设为电池输入，使电力“穿堂而过”；其对电池加载侧的功率需求取上游未满足需求，从而隐式向上传播需求），最终倾向实现后者，并自评“O(n)，简单得多”，同时承认大波动下会出现尖峰/双稳态，甚至笑称“call it a feature”。文档 `pow3r.md:11-63` 还细化了欠压时不同用电器（模拟电机减速、数字设备断电约 5 秒后自检重试、白炽灯按缺口线性变暗、荧光灯按频率闪烁、粒子加速器等按曲线降低射速）的行为，以及 APC 按电量切断设备(30%)/照明(15%)通道的旧规则和“平均分配通道”的新想法。
4. **化学/代谢的模块化**：`core-tech/chemistry/metabolism.md:3-44` 对比 SS13 每个试剂一个 `on_mob_life` 过程，SS14 改为“器官即实体”（`MechanismComponent` + `MetabolizerComponent`），“代谢组（metabolism groups）”决定器官处理哪些类别（如胃处理 Food/Drink），`maxReagents: 3` 限制同时处理的试剂量以避免 SS13 中“叠一堆毒药比一瓶浓缩毒药伤害更高”的问题；物种差异用器官类型（`OrganType` 条件）而不是全局种族表，所以“换了大猩猩心脏就按大猩猩方式代谢”。`core-tech/chemistry/reactions.md:3-45` 展示反应原型字段：`reactants`（含 `amount` 与可选 `catalyst`）、`products`、`effects`（如 `ExplosionReactionEffect` 的 `devastationRange/heavyImpactRange/lightImpactRange/flashRange/scaled/maxScale`）。这些是“数据驱动环境反应”的范式。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：ECS，组件只存数据，系统承载逻辑

`robust-toolbox/ecs.md:11-142` 是本仓库最具方法论价值的文档之一：
- 反对深继承树（`ecs.md:18-59` 用 Mermaid 展示 `GameObject → BaseDamageable → BaseMob → …` 的困境：borg 既要战力又要拉电，只能复制代码），主张**组合**（`ecs.md:61-111`：人类/Borg/撬棍/椅子/咖啡机各由组件拼装，共享 `Damageable`、`PowerReceiver`、`Buckle`、`PlayerControllable` 等）。
- 批判“把数据和逻辑混在组件里”的 E/C 架构：`StackComponent` 虽是公开字段，但正确交互必须走 `StackSystem.Use/Split`，因为需要“dirty 组件以便网络同步、设置 appearance 值、触发 `StackCountChanged` 事件”（`ecs.md:120-122`）。组件仅是数据容器或标记，长远看“可以全部变成 struct 以提高性能”（`ecs.md:134-142`）。
- 实体本质是 id，理想情况下“其组件按类型分数组存储（SoA）”，系统不知道实体本身、只知道它操作的组件；组件基本等同于“可配置数据的 tag”（`ecs.md:422-431`）。当前 SS14 实现是否已完全 SoA 化，文档没有明说 `[推断：更可能是句柄+稀疏集合的混合]`。

### 4.2 系统生命周期、依赖、事件订阅

- 系统是自动创建的单例；**服务端系统生命周期≈程序周期，客户端系统在连接时创建初始化、断开时 shutdown 并移除**，故客户端系统必须谨慎做关闭清理（`ecs.md:258-268`）。
- 系统之间用 `[Dependency]` 注入字段（与 IoC 相同），优先于手写查找并缓存（`ecs.md:270-308`）；系统内还能注入 IoC 管理器接口。
- 事件订阅在 `Initialize()` 中用 `SubscribeLocalEvent<TComp, TEvent>` / `SubscribeLocalEvent<TEvent>` 完成（`ecs.md:153-174`）。
- 两种事件通道（`ecs.md:313-331`）：**定向事件**（对特定实体 raise，匹配该实体上组件类型的订阅者，更高效、支持组件生命周期事件，通常更推荐）与**广播事件**（所有订阅系统都收到）。两者都支持“排序事件”：在订阅时声明哪些系统类型应在自己之前/之后处理，但“排序路径更慢，非必要不用”。
- 事件模式（`ecs.md:333-403`）：不可变事件（生命周期事件 `ComponentAdd/Init/Startup/Shutdown/Remove` 只能由引擎产生且总是定向；信息类事件）；可变事件（可取消的 `CancellableEntityEventArgs`、单一处理者的 `HandledEntityEventArgs`、`Ensuring` 模式——利用“定向先于广播”先处理定向订阅，若无人处理再由广播订阅补组件并手动调用定向处理、Method Event——**明确警告默认不要用**，99.9% 情况应改用系统公开方法）。文档还保留了“2021 年反方法事件革命”等历史梗，说明团队曾刻意清理滥用 method event 的旧代码（`ecs.md:386-389`）。
- 事件最佳实践（`ecs.md:405-409`）：类名必须以 `Event` 结尾；广播事件须携带实体字段；输入参数在构造函数中设置；注释标明 input/output。

### 4.3 NPC 与 AI：HTN + 黑板 + 时间切片

`space-station-14/core-tech/npcs.md` 是 AI 部分最完整的文档：
- **分层任务网络（HTN）**：参考 GameAIPro 第 12 章；入门三步：建复合任务 → 给 NPC 加 `HTNComponent` → 给根复合任务（`npcs.md:3-12`）。
- **黑板**：`NPCBlackboard` 是 `Dictionary<string, object>`；规划期间黑板的改动存在临时字典中并可在失败时回滚，例如“规划时移动了实体但发现不可行”（`npcs.md:14-19`）。
- **规划算法**：反复分解复合任务直到只剩合法原始任务，用 `List<int>` 记录每个复合任务选了哪个分支（“分支遍历序列”类似 semver，越小越优）；无效则回滚到上一个已分解复合任务并尝试下一分支，必要时递归上溯（`npcs.md:21-30`）。规划是**时间切片**的，可跨多 tick；“目前不是多线程”（`npcs.md:30`）。
- **任务结构**：复合任务有 n 个分支，每分支有可选前置条件与 n 个子任务；原始任务有前置条件、仅在规划期使用的 `Plan` 方法（可失败并可触发进一步分支遍历）、以及执行期真正运行的 `operator`（`npcs.md:32-47`）。任务完全可复用且是单例/无状态，状态都在黑板上；NPC 不会某动作就忽略该分支试下一个（如异形拿枪）。`npcs.md:49-107` 用 `htnCompound`/`htnPrimitive` 的 YAML（`operator: !type:PickRandomRotationOperator`、`targetKey`、`preconditions: !type:KeyExistsPrecondition`）完整示范了炮塔“优先射击，否则随机转向待机”的行为树。
- **更新**：多数 NPC 由 `HTNOperator` 驱动；需要 NPC 间协调的复杂系统应交给专门系统+组件，也便于调试（`npcs.md:109-110`）。
- **碰撞规避——Context Steering**：围绕 NPC 取 n 个方向（写作时 12 个），每个方向维护 Interest 与 Danger 两个数组，`Danger` 从 `Interest` 中扣除后决定移动方向；靠近目标权重 1，障碍为负权重；还复用 Danger 来做“避免 NPC 堆叠”与近战冷却时的后撤（`npcs.md:112-120`）。
- **寻路**：`PathfindingSystem`，请求可异步或通过实体事件发出，延迟到下一 `Update` 并**并行**执行，完成后同步派发（`npcs.md:122-125`）。当前仅支持网格（grids）；图更新按需由事件触发入队，每个脏图**串行**更新、图内各脏 chunk **并行**更新，刷新间隔约 0.45 秒（“更新很贵”）。每块瓦片细分为 4×4“面包屑（breadcrumbs）”迷你节点，再按属性合并成多边形（如墙 1 个、带两扇风门的瓦片 3 个），与旧数据比对，相同则跳过、不同则清空并使涉及节点的路径失效；节点间互连形成图（`npcs.md:127-135`）。不同多边形通过“Portal”连接（不一定真是传送门，例如对接端口可跨图），由其他系统增删（`npcs.md:137-138`）。寻路用 A* 到目标、BFS 向外扩展，按实体的 `pathflags`（是否会撬门等）给节点不同代价，请求路径时可传 flags（`npcs.md:140-143`）。调试命令 `npc`、`showhtn`（`npcs.md:145-147`）。

### 4.4 实体表（Entity Tables）：可递归的组合式随机生成

`core-tech/entity-tables.md:3-19` 说明实体表用于容器填充与生成器；`EntityTableSystem.GetSpawns` 接受 `EntityTableSelector` 和可选 `System.Random` 以支持**确定性**；主要被 `EntityTableContainerFillComponent`（替代 `ContainerFillComponent`）与 `EntityTableSpawnerComponent`（替代 `RandomSpawnerComponent`）使用。选择器类型（`entity-tables.md:66-146`）：`EntSelector`（唯一可省略 `!type:` 的类型）、`NoneSelector`、`AllSelector`（全选子项）、`GroupSelector`（按权重选一个，可嵌套调概率，配合 `Rolls` 可做随机池）、`NestedSelector`（引用另一实体表原型减少 YAML 重复）；公共字段 `rolls/weight/prob`；数值选择器 `ConstantNumberSelector`、`RangeNumberSelector`（闭区间）。自定义选择器继承 `EntityTableSelector` 并重写 `GetSpawns(System.Random, IEntityManager, IPrototypeManager)`，但**不能使用依赖注入**，需要系统时从参数里的 `IEntityManager` 取（`entity-tables.md:194-201`）。这是“数据驱动、可嵌套、可种子化随机”的漂亮设计，对 WorldBox 式战利品/建筑/事件生成器很有移植价值。

## 5. 宏观系统

本仓库对宏观系统的覆盖以设计文档、提案与部门指南为主，而非源码级规则：

1. **核心设计支柱**（`space-station-14/core-design.md:10-86`）：明确 WizDen“做精致原版体验，重代码质量与系统设计胜过内容数量”，三原则 Vanilla / Stability / Mechanics Over Rules；五条玩法支柱：混乱而值得铭记的叙事、自选身份与角色、团队合作优先于单打独斗、由互联系统涌现的不可预测世界、怪诞黑色幽默。`core-design/design-principles.md:1-3` 顶部 admonish 标注“Outdated!”，旧原则文档（Chaos、Seriously Silly、Dynamic Environment、Intuitive and Inter-Connected Simulation、Player Interaction、Player Agency）仅存档。这说明设计文档本身也有“版本演进与废弃机制”。
2. **游戏区域设计文档模板**（`general-development/game-area-design-doc.md:3-31`）：Concept / Intended Experience / Responsibilities / Desired Gameplay / Undesired Gameplay，定位为“方向性文档而非实现文档”，PR 应对齐、维护者评审时按它判断。各部门目录下大量 `proposals/`（如 `game-director.md`、`station-ecosystem.md`、`turf-war.md`）是“先设计再实现”的流程体现。
3. **回合流程与管理员**：`round-flow.md:1-5` 与 `admin-tools.md:1-5` 仅为占位符（“Placeholder, pending a design-doc being created by the related work-group”），说明文档并非面面俱到。
4. **发布与多服务器治理**：`general-development/codebase-info/releases.md:3-25` 描述滚动发布：每月在“第四个周六”的周末部署 `stable`，两天前从 `master` 切 `staging` 由维护者审查变更，发布日恰逢维护者例会；紧急热修复可从 `stable` 夜间推送或立即上线，**非紧急热修需 3 名维护者签字**；`master` 是开发分支、内容未定稿可能回滚，`stable` 供开服/做上游，`staging` 仅发布前使用。`wizden-staff/maintainer/content-review-procedure.md` 给出 PR 评审分级（1 个或 2 个批准及适用范围，如“预测系统”的 PR 属需 2 批准的重型变更）与评审礼仪。`wizden-staff/` 还包含代码所有者政策、triage 流程、审判维护者制度等组织规则。

对自研 WorldBox-like 的启示在于“宏观系统”不仅是游戏内国家/经济/生态，也包括**内容治理与发布节奏的宏观流程**：以设计文档约束内容方向、用分支模型隔离稳定与实验内容、用分级评审控制风险。游戏内的经济/贸易/人口并没有专门算法文档，仅见 `departments/cargo/proposals/*`、`round-flow/proposals/departmental-economy.md` 等提案 `[归纳：本仓库不能提供宏观数值模型源码级材料]`。

## 6. 关键数据模型与数据结构

1. **实体与组件（ECS）**：`EntityUid` 是唯一整数标识；`Entity<T?>` 包装“实体 + 强类型组件”（`ss14-by-example/adding-a-simple-bikehorn.md:9-36`、`ecs.md:177`）。组件类需 `[RegisterComponent]`、`sealed partial`；YAML 中组件名是去掉 `Component` 后缀的类名（如 `PlaySoundOnUseComponent` → `PlaySoundOnUse`，`adding-a-simple-bikehorn.md:160-174`）。数据字段用 `[DataField]` 标记，可指定 YAML 键名（建议不指定时用 camelCase 自动推导，`serialization.md:104-133`）。
2. **数据定义（DataDefinition）**：任何带 `[DataDefinition]` 的类/结构体，或实现/继承带 `[ImplicitDataDefinitionForInheritors]` 的接口/基类者，或带 `[MeansDataDefinition]` 注解（如 `[Prototype]`）的类，都会成为可序列化的数据定义（`serialization.md:52-102`）；必须有**无参构造函数**（`DataRecords` 除外）；必须 `partial` 以配合源码生成器做 Copy（`serialization.md:55-62`）。`[IncludeDataField]` 表示把整个 MappingDataNode 与当前对象合并（写入时最后序列化、已有键不覆盖，`serialization.md:135-141`）；`[AlwaysPushInheritance]` 用于像实体原型 `components` 那样“即使映射也要把条目传给子类”，`[NeverPushInheritance]` 则禁止继承（如 `abstract` 属性，`serialization.md:200-205`）。
3. **类型序列化器与标志**：`[DataField(customTypeSerializer: typeof(ConstantSerializer<DrawDepthTag>))]` 把 int 映射为具名常量；`FlagSerializer<CollisionLayer>` 把 int 位掩码映射为具名标志（`serialization.md:157-198`）。`[ImplicitDataDefinitionForInheritors]`、`[ByRefEvent]`、`[Access(typeof(SomeSystem))]`、`[Friend(...)]`、`[NetworkedComponent]`、`[AutoGenerateComponentState]`、`[AutoNetworkedField]`、`[AutoGenerateComponentPause]`、`[AutoPausedField]` 等属性构成 SS14 的“声明式数据模型”。
4. **原型（Prototype）与继承**：原型是 YAML 中 `- type: entity` 等条目，`type` 是原型种类、`id` 唯一（PascalCase）、`parent` 单/多父、`abstract` 标记不可生成（`yaml-inheritance-guide.md:116-133`）。继承规则（`yaml-inheritance-guide.md:116-130`）：多父时组件与字段各自继承；**字段取自第一个在 YAML 中设置了该字段的父原型**（vampire：`parent: [ParentC, TestItem1]` 时 rsi 取自 `ParentC`）；子原型重设字段即整体替换，**列表不合并而是替换**（除非字段带 `AlwaysPushInheritance`，此时 List/HashSet/Dictionary 合并，但代价是无法在子类删除条目，`yaml-inheritance-guide.md:256-279`）；**不能删除继承来的组件**，只能另建不含该组件的抽象父原型（`yaml-inheritance-guide.md:123`）。`abstract: true` 的原型不可被任何方式生成、不出现在 F5 生成菜单、且被集成测试忽略；只想从生成菜单隐藏但仍可被代码生成，用 `categories: [HideSpawnMenu]`（`yaml-inheritance-guide.md:132-185`）。自定义原型类型若要可继承，需实现 `IInheritingPrototype`，并提供 `[ParentDataField(typeof(AbstractPrototypeIdArraySerializer<T>))]` 与 `[NeverPushInheritance][AbstractDataField]`（`yaml-inheritance-guide.md:187-239`）。
5. **部分原型（Partial Prototypes）**：`/Resources/PartialPrototypes/partialPrototypes.yml` 列出要合并的目录/文件，顺序决定 fork-of-fork 的应用次序（`partial-prototypes.md:13-21`）。YAML 节点规则：Mapping 按键增/改，支持 `key: !Remove`（删键）、`key: !Remove 1`（值匹配才删）、`dict: !Clear`（清空后再加）；Sequence 默认追加，支持 `!Index:0`/`!Index:-1` 插入、`!CombineIndex:0` 合并索引项（不推荐依赖索引，`partial-prototypes.md:59-120`）；值与序列混合时按序列处理（适用于 `parent`，建议始终写成列表并酌情 `!Clear`，`partial-prototypes.md:131-207`）。特殊处理：实体的 `components` 在内部按字典处理，故可用 `- !Remove type: MyComponent` 删除组件、`- type: MyComponent` 追加、给出字段则合并修改（`partial-prototypes.md:209-239`）。标签：`!PartialOnly`（无原始原型时不会凭空创建；`IPrototypeManager.ValidateDirectory(partialNoOriginalError)` 可让“悬空 partial”报错，Content.YAMLLinter 中可开启，默认关闭）、`!Partial:0`（在标记目录外也视作部分原型）、`!Clear`、`!Remove`、`!Index:0`、`!CombineIndex:0`、`!PartialModified`（引擎内部用，禁止手写，`partial-prototypes.md:241-251`）。可用于任意原型类型、支持 YAML 热重载、支持原型变体 `!type:CreateVariants`、支持 fork of fork，但**不能删除整个原型**（`partial-prototypes.md:263-316`）。这是上游内容与下游 fork 共存的关键机制，极大减少合并冲突。
6. **YAML 解析语义**：SS14 在 YAML 上叠加了自定义数据模型，解析库 `YamlDotNet` 的 YAML-to-LINQ API 把标量一律当字符串，数字/布尔由 C# 代码按目标类型现场解析（`yaml-crash-course.md:5-7,151-155`）。这既是灵活性的来源，也被文档自承为“additional complexity and fragility”。
7. **坐标模型**：`EntityCoordinates` = `EntityUid + X + Y`，相对父实体（不绑定具体网格），无父时相对自身偏移 0；进入储物柜/椅子后坐标变为相对新父实体（通常 (0,0)）；网格实体自身调用 `GetGridId()` 恒为 `GridId.Invalid`；太空中的实体也无网格父；多数 `EntityCoordinates` 方法要求显式传 `IEntityManager`/`IMapManager` 以免热路径 IoC 解析（`transform/entity-coordinates.md:1-22`）。网格（tilemap）按 chunk（16×16）存在以 chunk 左下角为键的 hashmap 中，更新只影响对应 chunk，无需复制整个巨型数组（`transform/grids.md:3-5`）。
8. **网络数据模型**：`EntityUid` 不可网络序列化（NetSerializer 会抛异常），必须经 `EntityManager.GetNetEntity/TryGetEntity/EnsureEntity<T>` 在 `EntityUid ↔ NetEntity` 间转换；不要在组件中长期存 `NetEntity`，且它不会序列化到 YAML（`net-entities.md:11-42`）。网络组件状态自动生成：`[NetworkedComponent, AutoGenerateComponentState]` + 字段 `[AutoNetworkedField]`，`Dirty` 后下 tick 生成状态并发送；需要先设置字段再跑逻辑时用 `[AutoGenerateComponentState(true)]` 并订阅 `AfterAutoHandleStateEvent`；引用类型字段若需预测克隆要 `[AutoNetworkedField(true)]` 并实现 `IRobustCloneable` 深拷贝（`basic-networking-and-you.md:17-44`、`prediction-guide.md:633-636`）。手工状态则实现 `ComponentState` 子类并订阅 `ComponentGetState`（服务端填 `args.State`）/`ComponentHandleState`（客户端读 `args.Current`）（`basic-networking-and-you.md:46-138`）。
9. **设备网络/节点网络的数据结构**：`DeviceNetworkComponent` 字段含 `deviceNetId`（Private/Wired/Wireless/Apc/AtmosDevices 等隔离子网）、`receiveFrequency`/`transmitFrequency` 及 *Id 原型引用、`address`/`customAddress`/`prefix`（地址持久化以支持存读档；`prefix` 如 `Vnt-` 加随机十六进制）、`receiveAll`（嗅探）、`autoConnect`、`sendBroadcastAttemptEvent`；连接类型由独立组件决定（`WirelessNetworkConnection{range}`、`ApcNetworkConnection`、`WiredNetworkComponent`、`StationLimitedNetwork{allowNonStationPackets}`、`DeviceNetworkRequiresPower`）（`core-tech/device-network.md:31-193`）。包载荷 `NetworkPayload` 实为 `Dictionary<string, object>`，以 `DeviceNetworkPacketEvent` 定向事件投递，另定义 `BeforeBroadcastAttemptEvent`（可改收件人集合、置空即取消广播）与 `BeforePacketSentEvent`（`device-network.md:195-285`）。节点网络则把“连接点”抽象为 `Node` 子类（方向性 `PipeNode`、`AdjacentNode` 等）+ `NodeContainer` 组件 + `INodeGroup`（连通分量的行为，由 `NodeGroupID` 经 `NodeGroupFactory` 反射映射到实现，如 `ApcNetNodeGroup`、`PowerNetNodeGroup`），`Node` 的 `NodeGroupID` 决定兼容性，`GetReachableNodes` 负责发现、`RefreshNodeGroup` 手动刷新（`node-networks.md:6-73`）。

## 7. 架构范式与解耦机制

- **ECS + 事件总线为主，IoC 依赖注入为辅，数据驱动（YAML 原型）承载内容**。ECS 的“逻辑只在系统、组件只存数据”是硬规则（`conventions.md:381-383`）；IoC 用于引擎/服务级单例依赖，`IoCManager` 是静态类，注册在启动时手动完成（`Program.cs`、`SS14UnitTest.cs`，`ioc.md:17-55`）；`[Dependency]` 字段注入在构造函数之后统一完成，然后若实现 `IPostInjectInit` 则调用 `PostInject()`，文档提醒“多数时候仍应有显式初始化调用，避免竞态”（`ioc.md:73-105`）。字段注入也会自动作用于动态实例化的组件、系统与 `IDynamicTypeFactory` 创建的对象（`ioc.md:105`）。
- **依赖规则**：Shared 只能依赖 Shared（`codebase-organization.md:15`）；系统内依赖其他系统用 `[Dependency]` 而非 `IoCManager.Resolve`（`conventions.md:446-459`）；禁止在 `EntityUid`/组件/系统上写扩展方法，应提供系统公共方法（`conventions.md:442-444`）；事件用 `EventBus` 而不是 C# event，因为组件生命周期会令 C# event 泄漏；C# event 仅用于 UI 等模拟外场景且必须退订（`conventions.md:502-506`）。
- **避免“系统爆炸”**：通过事件（信息事件/尝试事件/确保事件）、可复用任务（HTN 任务无状态在 NPC 间共享）、数据选择器（EntityTables）、原型继承与 partial 原型，尽量以“组合 + 数据”替代新增代码。文档也给出反模式：需要 A、B 两个组件协作时，优先避免这种关系，其次建第三个 `ABSystem` 处理 `(A,B)` 元组（`ecs.md:433-436`）。对物体系用 `SoundSpecifier`/`SpriteSpecifier`、`SoundCollectionSpecifier` 等“规格对象”而非裸路径，用 `ProtoId<T>` 静态字段引用原型 ID（`conventions.md:27-33,220-232,236-300`）。
- **原型/配置/依赖注入/插件钩子**：YAML 原型 + 部分原型 + manifest（`Content.Manifest` 的 `modules`/`assemblyPrefix`/`clientAssemblies` 等，`content-manifests.md:3-13`）+ Robust 模块（如 `Robust.Client.WebView`，按“不高于引擎版本的最新模块版本”由启动器匹配，`robust-modules.md:1-28`）构成数据与扩展层。沙箱（`sandboxing.md:7-45`）说明客户端可下载来自服务器的内容程序集，因此先校验 IL 可验证性，再把所有引用成员与白名单比对；禁用 `System.Activator`（用 `IDynamicTypeFactory.CreateInstance`/`ISandboxHelper.CreateInstance` 替代）与 `stackalloc`（`localloc` 永远不可验证）。这是“用户/服务器提供 mod 代码”若要安全运行时必须考虑的最低成本方案（静态白名单），代价是禁用部分合法 C# 特性。
- **原型优先于枚举**：`conventions.md:229-232` 明确“游戏内类型应尽量用原型而不是 enum”（例如工具种类），让内容可扩展而不改代码。
- **字段访问控制**：组件数据全 public，但用 `[Access(typeof(System))]`、`[Friend(...)]` 限制只有配套系统能改，且 setter 中不允许逻辑（需逻辑则写系统 setter 方法并 `Dirty`）（`conventions.md:362-379`、`prediction-guide.md:625`）。这是 C# 属性在 ECS 下的一种“软封装”替代方案。

## 8. 性能优化、并发与 GPU

文档中不少数字与策略值得记录：

1. **网络带宽**：PVS 默认仅向客户端实体周围 25×25 方格内实体同步状态；离开 PVS 的实体会在客户端暂停更新循环并移入 nullspace，重新进入时恢复（`prediction-guide.md:511-518`）。PVS 是分块的、多线程的，“足够支撑 20 TPS 下 250+ 玩家”（`basic-networking-and-you.md:312-325`）。默认组件状态只发给 PVS 内所有客户端，敏感信息（叛徒身份、违禁品）会落进客户端内存，故提供 `SendOnlyToOwner`（仅所有者）与 `SessionSpecific`（逐玩家触发 `ComponentGetStateAttemptEvent` 可取消，但有性能开销，典型用例是革命者系统）（`prediction-guide.md:532-540`）；还有 `netsync: false` 完全关闭组件网络同步（`prediction-guide.md:587-590`）。PVS 覆盖：`AddSessionOverride`（单玩家始终可见，如巫师召回）、`AddGlobalOverride`（所有玩家始终可见，如奇点）、`AddViewSubscriber`（让玩家看到某实体 PVS 内的全部实体，如摄像头）（`prediction-guide.md:525-530`）。
2. **字段增量（field deltas）**：`AutoGenerateComponentState(fieldDeltas: true)` + `DirtyField(uid, comp, nameof(...))` 只发送变化字段；经验法则“3 个以上字段且经常各自独立变化就用”，文档称对多字段组件可降网络流量 80–90%（`conventions.md:587-630`、`prediction-guide.md:35,509`）。
3. **避免高频 dirty**：不要在更新循环里每 tick 改字段并 dirty；示例：饥饿值/电池电量不反复发数值，而是发“某时间点的值 + 变化率”让客户端自行推算（`prediction-guide.md:604`）；设置字段前先比较旧值再 `Dirty`（`prediction-guide.md:606-623`）；`Dirty` 代价高（`prediction-guide.md:604`）。
4. **物理**：RobustToolbox 物理源自 Box2D（经 Farseer C# 移植），接触求解与流形生成**内部多线程**，宽相位为自定义（仍用 b2DynamicTree 结构）（`transform/physics.md:3-10`）。管线：物理控制器（玩家输入、俯视角瓦片摩擦等外力）→ 逐图步进：宽相位找接触 → 剔除不再重叠者 → 窄相位（`ManifoldManager`，昂贵，起止重叠触发 `StartCollideEvent/EndCollideEvent`）→ 对清醒刚体构建“岛（island）”→ 逐岛求解 → 写回 `TransformComponent` 并统一发 `MoveEvent`（`physics.md:13-20`）。按岛求解是为了“堆栈休眠稳定性”，必须整岛同时休眠（`physics.md:145-146`）；休眠由 `sleepallowed`、`angsleeptol`、`linsleeptol` 控制（`physics.md:32-42`）。注意事件**不递归**：父实体移动而坐着的子实体相对静止不会收到 `MoveEvent`（`physics.md:102`）。无需连续碰撞检测 CCD（`physics.md:28-30`）。性能组件：`CollideOnAnchorComponent`（锚定状态变化时开关碰撞）、`CollisionWakeComponent`（睡眠且无关节的网格上实体关闭碰撞，针对 SS14）（`physics.md:84-88`）；`VirtualControllers` 在物理步开始/结束施加连续外力，一次性冲量可直接 `ApplyLinearImpulse`（`physics.md:90-93`）。`PreventCollideEvent` 只用于阻止单个实体对碰撞，阻止两组应使用 layer/mask（`physics.md:116-117`）。
5. **网格**：chunk 化存储避免整体拷贝（`grids.md:5`）；为 chunk 生成 fixture 并尽量合并成大块（16×16 全满则 1 个 fixture），每个 chunk 独立生成、不跨 chunk 合并（`grids.md:7-14`）。网格分裂检测不是逐瓦片寻路，而是“同 chunk 的瓦片连通块作为节点”，仅在邻接 chunk 找邻居，然后对脏节点泛洪：全部连通则不会分裂，否则把各组节点变成新网格（新建网格继承位置/速度，搬瓦片、重新锚定/重挂实体、清空旧网格瓦片）（`grids.md:17-29`）。
6. **渲染与光照/FOV**：SS14 用 3D 深度投影在 2D 算阴影/FOV（灵感来自 Godot）：为每个光源/视野源绘制遮挡几何体，将深度写入 1D 极坐标阴影图（每像素对应一个角度；GL3 用 2 通道浮点，GLES2 用 RGBA8 模拟），极坐标环绕跨边界问题通过检测面跨度是否超过 180° 并在顶点着色器生成额外几何、两趟绘制解决；片段着色器手动做透视校正（`rendering/lighting-and-fov.md:23-39`）。灯光先渲染到离屏浮点 HDR 帧缓冲（可按画质降分辨率），应用阴影、光遮罩后叠加 FOV，再对光照缓冲做多轮高斯模糊“漏”到墙上（墙背光因 FOV 先应用而不会泄光）（`lighting-and-fov.md:59-84`）。部分使用 VSM（非光源软阴影而是抗锯齿/偏置），最终 FOV 用常规深度比较以避免 VSM 从墙后严重渗漏（`lighting-and-fov.md:41-57`）；软阴影采样垂直于光源轴的 7 个点按距离调高斯权重（`lighting-and-fov.md:47`）；最终 FOV 用正面剔除版本遮掉剩余漏光与无视光照的机械，但陡角仍可能从墙背透出，软 FOV 未实现（`lighting-and-fov.md:91-97`）。性能自评“总体相当不错，最大开销可能是墙漏光的高斯模糊”（`lighting-and-fov.md:99-109`）。其他已知问题：低墙角落阴影、逐光源遮挡几何体的未来方向（`lighting-and-fov.md:111-151`）。
7. **并发与线程**：物理接触求解/流形多线程、PVS 多线程、寻路请求并行执行而图更新逐图串行+图内 chunk 并行、HTN 规划**尚未多线程**（`npcs.md:30`、`physics.md:7`、`npcs.md:122-131`）。文档对 IoC 的提醒：静态 `IoCManager.Resolve` 不应在类型序列化器中使用，因为“序列化器可能运行在未初始化 IoC 上下文的另一线程”（`serialization.md:215`）。
8. **.NET 层面**：隐藏的 GC 建议——集成测试建议开启 server GC（`COMPlus_gcServer=1`），可把集成测试时间“减半”（`debugging-tools.md:57-74`）；编码规范要求类必须 `sealed/abstract/static/[Virtual]`、避免 lambda 变量捕获（用带 `TState` 的委托重载）、优先迭代器方法但注意其分配、热路径用 struct iterator、`DataField` 字符串比较用 `TimeSpan` 等（`conventions.md:520-585,632-684`）。`[ByRefEvent]` 结构体事件按引用传递，避免 class 事件分配（`conventions.md:492-500`、`basic-networking-and-you.md:90`）。

## 9. 存档、序列化、数据驱动与 Mod

- **序列化 API**：`SerializationManager` 提供 Read/Write/Validate/Copy/Composition 的泛型与装箱版本（`serialization.md:2-50`）。Read 可传 `instanceProvider` 复用实例（“绝不可返回 null”）；Write 可传 `alwaysWrite` 强制写出等于默认值的字段；Copy 分 `CopyTo`（失败时以 `CreateCopy` 覆盖目标）与 `CreateCopy`；Composition 按类型定义把 DataNode 合并（`serialization.md:22-50`）。公共参数 `notNullableOverride`（由分析器强制）、`SerializationContext`、`skipHook`（计划废弃，`serialization.md:6-21`）。`ISerializationContext`（如地图加载时的 `MapContext`）可注册自定义类型序列化器（`serialization.md:217-220`）。
- **存档相关的稳定时间**：运行时修改的绝对 `TimeSpan` 字段必须用 `TimeOffsetSerializer`，否则读档结果会随“何时读档”变化；实体暂停时以暂停时刻为基准；同时防止映射时把时间偏移写进地图（原型总是序列化为零）（`conventions.md:667-684`、`prediction-guide.md:448-450`）。这是数据驱动模拟中很容易被忽略的确定性细节。
- **确定性**：`EntityTableSystem.GetSpawns` 支持传入 `System.Random` 以确定性生成（`entity-tables.md:8-9`）。预测随机用 `SharedRandomExtensions.PredictedRandom(_timing, GetNetEntity(uid))`（以实体 `NetEntity` id + 当前 tick 播种，同 tick 内多个随机数应复用实例），并提醒：知道 `NetEntity` 的作弊者可能通过卡时机影响随机结果，因此“随机物品生成、商店折扣、反派/目标选择等重大优势应保持不预测”（`prediction-guide.md:542-570`）。
- **内容加载与分发（Mod/CDN 视角）**：ACZ（Automatic Client Zip）让服务器自行分发游戏文件，启动器无需额外基建即可直连服务器（`acz.md:3-37`）：Magic ACZ（开发环境直接从开发目录打包，`IStatusHost.SetMagicAczProvider` 可替换）、Hybrid ACZ（读取服务器可执行文件旁的 `Content.Client.zip`）、Full Hybrid ACZ（在 Hybrid 基础上允许内容在启动后追加文件，如 OpenDream 把引擎文件放 zip、其代码库资源运行时叠加）；全部基于 Asset Packaging 系统。
- **数据驱动与 Mod**：Robust 模块按 manifest `modules` 列表加载（启动器检测并安装）；`clientAssemblies` 限定客户端从 `/Assemblies/` 加载的程序集（`content-manifests.md:5-13`）。客户端可下载服务器内容并运行，受沙箱保护（`sandboxing.md:9`）。版本兼容：SemVer 风格，主版本无保证、次版本内不保证 ABI 稳定（可能需要重编译）也不保证网络兼容（客户端/服务器需同次版本），补丁版本间一般网络与 ABI 兼容，启动器可把客户端引擎前滚到更高补丁（`versioning-compatibility.md:5-35`）。partial 原型与 `!PartialOnly` 是 fork/下游 mod 覆盖上游内容而不冲突的官方机制（`partial-prototypes.md:3-5,263-290`）。本地化方面，Fluent `.ftl` 文件放在 `Resources/Locale/<lang>/`，代码与原型中不出现人类可读文本（`fluent-and-localization.md:4-14`），语言包通过编辑 `Shared/EntryPoint.cs` 挂接（`fluent-and-localization.md:205`）——这是“内容即数据”在文本层的延伸。
- **配置（CVar）与用户数据目录**：`config-file-reference.md` 提到 TOML 配置与 CVar（`debugging-tools.md:90-97` 显示可用 `game.lobbyenabled` 配置大厅）；`user-data-directory.md` 区分 Server/Client/Integration Tests 的用户数据目录（`%appdata%/space station 14/data` 等，`debugging-tools.md:102`）。

## 10. 表现层与交互/网络

- **表现与模拟解耦**：`AppearanceComponent` + `VisualizerSystem` 模式——服务端只发“外观数据”（`Dictionary<object, object>`，键只支持 enum 或 string，推荐 enum 防冲突），客户端 `VisualizerSystem<T>` 在 `OnAppearanceChange` 里改 `SpriteComponent` 的层状态/可见/颜色（`making-a-sprite-dynamic.md:5-68`）。理由：省带宽、把可视化工作卸载给客户端、解耦视觉与逻辑、为将来照片/回放铺路（`making-a-sprite-dynamic.md:13-18`）。简单映射用 `GenericVisualizer` 的 YAML（外观键→精灵层键→值→层数据）代替自写 visualizer（`making-a-sprite-dynamic.md:70-92`）。精灵以 `layers` 组合而非多张整图（门示例），层可用 `map: ["enum.DoorVisualLayers.Base"]` 绑定枚举以便按名字操作；层可 `shader: unshaded` 不受光照影响（仍会被 FOV 遮挡）；`netsync: false` 表示服务器不直接改客户端精灵（`making-a-sprite-dynamic.md:95-146`）。
- **UI 体系**：引擎自带 `Control` 树 + 自动布局（`DesiredSize`、`HorizontalAlignment/VerticalAlignment`、`BoxContainer` 等；`HorizontalExpand` 被作者吐槽为“如果 UI 系统更成熟本不该存在”，`user-interface.md:11-50,165`）。XAML 是“把 .NET 对象写成 XML”，`RobustXamlLoader.Load(this)` 在构造函数加载，`[GenerateTypedNameReferences]` 生成代码隐藏字段，XAML 在编译期转为 IL 以便运行时高效构造（`user-interface.md:245-381`）。规范要求尽量用 XAML 而非纯 C# UI（`conventions.md:514-518`）；样式体系在 `ss14-by-example/ui-and-you.md`（`FancyWindow`、`StyleClass`、`Sheetlet`、`ColorPalette`、`ISheetletConfig`、泛型 Sheetlet、禁止硬编码样式）中详述。
- **UI 与预测（BUI 预测）**：`BoundUserInterface` 传统上用 `BoundUserInterfaceState` 单独同步；若组件字段已网络化，可直接删除 BUI 状态、客户端用 `TryComp` 读组件，并在开启 `raiseAfterAutoHandleState` 的 `AfterAutoHandleStateEvent` 回调里更新界面；客户端按钮消息用 `SendPredictedMessage` 而非 `SendMessage`；共享层留空虚方法 `UpdateUi` 由客户端重写（`prediction-guide.md:592-599`）。
- **网络事件 vs 本地事件**：`RaiseLocalEvent`/`SubscribeLocalEvent` 只在本端生效；`RaiseNetworkEvent`/`SubscribeNetworkEvent` 只走网络，不能定向到实体，客户端→服务端的事件必须视为不可信并做权限校验（示例：AHelp/Bwoink 校验发件人是否为该 ticket 的用户或管理员，并转义文本，`basic-networking-and-you.md:140-310`）。协议底层是 `NetMessage`，通常不需要直接使用（`basic-networking-and-you.md:148`）。连接阶段 `Connecting` 事件允许内容层拒绝连接（`connection-sequence.md:29`）。
- **预测（Prediction）体系**（`prediction-guide.md` 是全网最详细的预测文档之一）：
  - 机制：客户端本地按输入立即模拟，收到服务端状态时“回溯到过去 tick → 应用服务端状态 → 重放本地输入重新模拟到现在”，服务端持有权威状态，通常只发每 tick 的差异（`prediction-guide.md:15-25`）；只有本地玩家输入可被预测，他人结果仍需网络同步（`prediction-guide.md:25`）。
  - 要求：上游要求“所有新代码只要可能就必须可预测”（大气、电力等例外），大量旧代码仍在清理；共享系统必须存在，否则客户端不运行；依赖需先可预测（`prediction-guide.md:11,28-38,637-670`）。共享抽象系统需在服务端/客户端各有非抽象子类，客户端子类哪怕是空类也要有；不推荐共享抽象组件，直接把整个组件放 Shared（`prediction-guide.md:637-670`）。
  - 已放弃/不确定行为：预测实体生成（`PredictedSpawnAtPosition/AttachedTo`）目前客户端临时实体不与服务端状态和解，客户端实体不可交互、动画会在替换时重置（待引擎 “Entity spawn prediction v2”，`prediction-guide.md:310-315`）；预测删除将客户端实体先移入 nullspace 假删除（`PredictedDeleteEntity`/`PredictedQueueDeleteEntity`，否则报 `[ERRO] Predicting the deletion of a networked entity`）（`prediction-guide.md:317-321`）；预测代码在客户端会执行 10+ 次，这是正常重放（`prediction-guide.md:48-50`）。
  - `IGameTiming.IsFirstTimePredicted`（首次运行 true，后续重放 false，服务端恒 true）只应用于纯视听保护，**文档明确它被“整个代码库滥用”来掩盖 mispredict**（`prediction-guide.md:323-328`）；`ApplyingState` 用于在客户端应用服务端状态阶段跳过逻辑，因为容器/装备/伤害/溶液等事件在服务端未预测时仍会随状态同步于客户端触发（列举了 `EntInsertedIntoContainerMessage`、`GotEquippedHandEvent`、`SolutionChangedEvent` 等常见事件，`prediction-guide.md:330-387`）。
  - 限制：预测音效/弹窗 API（`PlayPredicted`/`PopupPredicted`/`PopupClient`）要求显式传入 `user`，不能在 `Update` 循环或容器事件中用，服务端调用共享代码时也不能按非预测方式走（否则服务端以为用户已预测，玩家看不到/听不到）（`prediction-guide.md:292-306`）；预测随机已知缺陷；`WeakEntityReference` 问题（自动网络化的 `EntityUid` 字段若指向已删除实体，服务器读取 `MetaDataComponent` 报错，WizDen 服务器每天 >20000 条此类错误，需引擎提供弱引用或关系系统，当前靠手动置 null+标记组件+样板代码，`prediction-guide.md:572-585`）；共享预测循环中缓存溶液实体引用在离开 PVS 时触发 debug assert 的 workaround（`prediction-guide.md:672-691`）；`[NetworkedComponent]` 误加到纯服务端/客户端组件会“静默破坏其他组件网络化”（`prediction-guide.md:693-697`）。
  - 调试：`sudo cvar net.fakelagmin 0.5` 增大假延迟；两开客户端窗口；`quickinspect` 同时开服务端/客户端 ViewVariables 对照字段并开启自动刷新（`prediction-guide.md:40-46`）。
- **调试与可观测工具**：`~` 调试控制台、`F3` 调试叠加、`F5` 实体生成、`F6` 瓦片生成、`B` 沙盒、`Shift+F4` 隐藏 UI（`debugging-tools.md:3-9`）；View Variables（`vv`、`vvread/vvwrite/vvinvoke`，`vv <EntityUid>` 同时开客户端与服务端，`vv SE<System>` 服务端系统等，`debugging-tools.md:11-24`）；`devwindow` 提供第二控制台与 UI 树视图（`debugging-tools.md:26-31`）；YAML Linter（`dotnet run --project Content.YAMLLinter`，尝试反序列化并校验每个原型与字段，`debugging-tools.md:33-37`）；集成测试 `dotnet test --filter`（`debugging-tools.md:39-55`）；`csi`/`scsi` C# 交互 REPL（发布客户端禁用，服务端需 host 权限）与 `watch` 逐帧观察表达式（`debugging-tools.md:76-84`）；常用命令 `guidump`、`showrays`、`showbb`、`physics shapes`、`dumpentities`、`debugai`、`pathfinder`、`togglelight`、`net_graph`、`aghost`、`restartroundnow`、`launchauth`、`deadmin`（`debugging-tools.md:109-127`）；`--cvar` 与 `+command` 做可复现的 run configuration（`debugging-tools.md:129-135`）。
- **Toolshed**：Robust 三大内置调试工具之一（另两个是 `scsi` 与 View Variables），是“管道式 shell”，命令可串联（`entities with Item count` 等价于 `entities | with Item | count`），支持子命令 `comp:get/add/rm/ensure`、`help`/`explain` 自描述签名（管道输入类型/参数名/输出类型均为 C# 方法元数据生成）、常量（`i/f/b/s/ent`）、数学与向量运算、范围/序列操作（`to/iota/rep/take/select`）与终结符 `|`/`;`（`toolshed.md:3-181`）。`explain` 只对合法命令有效；错误会打印带 `^^^^` 定位与类型信息的报错（`toolshed.md:91-126,175-209`）。`cmd:list search "awn"` 搜索命令、`types:consumers` 查可接收某类型的命令（`toolshed.md:211-222`）。可在 (S)CSI 中用 `tsh(...)` 调用，且在 C# 脚本中无视权限（等同于服务端控制台）（`toolshed-and-scsi.md:1-13`）。对自研引擎/游戏，这种“类型化管道控制台 + 签名自省”是高回报的调试基础设施。
- **服务器 HTTP API**：`server-http-api.md` 定义 `GET /status`（公共）、`GET /info`（含 tag 体系如 `18+`、`lang:`、`rp:none/low/med/high`、`region:` 以及标签推断），以及 Watchdog 专用 `POST /shutdown`、`POST /update`，供服务器列表与运维集成。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

**Must（高价值、低到中等代价）**

1. **ECS 硬边界：组件纯数据 + 系统纯逻辑 + `[Access]` 约束** — 为什么要：避免“组件间强耦合的面条代码”，让行为可被事件/系统复用、让组件未来可 SoA 化；落地要点：实体用整数句柄+稀疏组件集合 `[推断方案]`，所有修改入口在系统 setter，修改后统一置脏；来源：`ecs.md:119-142`、`conventions.md:362-383`；适配代价：中，需要团队纪律与代码审查。
2. **事件总线分层（定向/广播、可取消尝试事件、ByRef 结构体事件）** — 为什么要：系统间解耦、允许内容扩展拦截行为；落地要点：按引用传结构体事件、用 `TryXxxEvent` 可取消模式、事件命名 `XxxEvent`、处理器 `OnXxxEvent`；来源：`ecs.md:313-409`、`conventions.md:461-511`；适配代价：中。
3. **“时间戳 + 比较 CurTime”取代帧时间累加，暂停自动平移 + 存档时间偏移序列化** — 为什么要：确定性、精度、可预测、读档不漂移；落地要点：组件存 `NextUpdate: TimeSpan` 用 `TimeOffsetSerializer`，暂停/恢复平移，`NextUpdate += Interval` 而非 `= CurTime + Interval`；来源：`prediction-guide.md:433-507`、`conventions.md:632-684`；适配代价：低。
4. **数据驱动原型体系 + 多父继承 + 抽象父原型 + 下游 partial 覆盖** — 为什么要：内容与代码解耦、下游 mod 不冲突；落地要点：YAML 原型带 `type/id/parent/abstract/components`，字段继承“首父优先、整体替换”，列表需合并时显式标注；提供 `!Remove/!Clear/!Index` 等部分合并标签；来源：`yaml-inheritance-guide.md:116-293`、`partial-prototypes.md:59-290`；适配代价：中（需要自研 YAML 数据模型）。
5. **可嵌套、可种子化的随机选择器（EntityTable 风格）** — 为什么要：确定性生成、可复用组合、避免写死随机代码；落地要点：`AllSelector/GroupSelector/EntSelector/NestedSelector` + `Constant/RangeNumberSelector`，入口接受 `Random`；来源：`entity-tables.md:3-146`；适配代价：低。
6. **模拟内/模拟外分层判据** — 为什么要：暂停/倍速/断线重连/存档边界清晰；落地要点：模拟内逻辑只读 `CurTime`、只通过实体事件/系统 API 交互；OOC/数据库/网络管理用独立 manager；来源：`conventions.md:797-833`；适配代价：低（架构约定）。
7. **外部化文本（Fluent 或同类）+ 实体属性化本地化** — 为什么要：多语言、避免代码内英文串；落地要点：`MessageId` 即数据，实体名/描述由 `ent-<Id>` 与 `.desc` 属性自动解析，带 `GENDER/SUBJECT/CONJUGATE` 等语法函数与复数选择器；来源：`fluent-and-localization.md:4-205`；适配代价：中。

**Should（提升工程质量与运维）**

1. **类型化管道调试控制台 + ViewVariables + 自省帮助**（Toolshed 思路）：`help` 从 C# 方法签名生成语法，`explain` 展示命令流中间类型；来源 `toolshed.md:29-126`、`debugging-tools.md:11-24`；代价：中高（反射/元编程）。
2. **可见性/兴趣管理（PVS）与按会话裁剪（SendOnlyToOwner/SessionSpecific）**：WorldBox 式大世界若做多人，按区块/屏幕范围同步实体状态可大幅省带宽并减少“透视外挂”；来源 `basic-networking-and-you.md:312-325`、`prediction-guide.md:511-540`；代价：高（可与 ECS 查询/空间索引结合）。
3. **自动网络状态生成 + 字段级增量 + 只在值变化时 Dirty**：避免样板 `GetState/HandleState` 与无谓带宽；来源 `basic-networking-and-you.md:17-44`、`conventions.md:587-630`；代价：中（C# source generator；非 C# 可用代码生成/宏）。
4. **确定性的可预测随机（按实体 ID + tick 播种）**：多人预测或回放回滚时的必需品；来源 `prediction-guide.md:542-570`；代价：低。
5. **集成测试框架：可复用服务端/客户端池 (`PoolManager`/`TestPair`)、`Dirty` 标记、失败可复现**：来源 `your-first-integration-test.md:166-201`、`debugging-tools.md:39-55`；另加“原型 YAML 全量校验器”（YAML Linter）与“文档/目录一致性脚本”（`tests/test_summary.py`、`tests/test_image_links.py`）作为 CI 门禁；代价：中。
6. **内容治理：设计文档模板 + PR 分级评审 + 月度稳定分支/热修分支**：来源 `game-area-design-doc.md:3-31`、`releases.md:3-25`、`content-review-procedure.md`；代价：低（流程）。
7. **NPC：HTN 分层任务 + 黑板 + 时间切片规划 + Context Steering 局部避障 + A*+BFS 网格寻路（4×4 面包屑合并多边形）**：来源 `npcs.md:3-147`；对 WorldBox 式大量单位可先做简化版（HTN 或行为树 + 流场寻路）；代价：高。
8. **数据变更的 DRY 规则：禁止 magic 值、原型 ID 用强类型 `ProtoId<T>` 静态字段、尽量用原型替代 enum**：来源 `conventions.md:27-33,220-232`；代价：低。
9. **网格 chunk 化 + 按 chunk 合并碰撞体 + 节点图分裂检测**：若自研世界以瓦片为主，直接借鉴 chunk 存储与“chunk 内连通块为节点、只跨 chunk 找邻居”的分裂算法；来源 `grids.md:3-29`、`physics.md:44-118`；代价：中。

**Nice（按需）**

1. **施工图系统（Construction Graph）**：节点=状态、边=步骤（工具/材料/组件/标签/MultiTags）+ 条件 + 动作；节点可切换实体原型并转移容器；来源 `construction.md:23-180`；适合建筑/合成/科技树混合场景；代价：中高。
2. **可破坏阈值系统**：`Damageable`+`Destructible{thresholds:[{trigger: !type:DamageTrigger, behaviors: [...]}]}`，触发器实现 `IThresholdTrigger`，行为实现 `IThresholdBehavior`；来源 `destructible.md:3-76`；代价：低。
3. **设备网络/节点网络抽象**：按子网 ID 隔离 + 频率 + 地址 + 包事件 + 距离/同电网/同站约束；节点图（Node/NodeGroup）表达管道/电线连通分量；来源 `device-network.md:5-285`、`node-networks.md:6-73`；代价：中。
4. **Appearance + Visualizer 表现解耦**：服务端只发少量外观枚举键值，客户端 visualizer 重建视觉；来源 `making-a-sprite-dynamic.md:5-146`；代价：低。
5. **HTN/实体表/施工图均可 YAML 化并支持 “operator: !type:XxxOperator”** 的数据驱动扩展点；来源 `npcs.md:49-107`、`entity-tables.md:31-64`；代价：中。
6. **文档站工程化**：mdBook + 预处理（mermaid/admonish/template）+ 链接检查 + 自定义模板（outdated/wip/legacy/proposal）+ 上传构建产物供审阅 + 旧链接重定向表；来源 `book.toml:1-75`、`.github/workflows/test.yml`、`tests/test_summary.py`；代价：低。
7. **玩家可见的“无黑箱”原则**：大气设计文档把“反应配方不透明导致玩家靠维基/源码/口口相传”列为明确反模式（`atmos-design-choices.md:47-71`）；WorldBox 式模拟应把规则（如温度/传播/反应条件）通过图鉴/提示可查询，并把“设备更新顺序影响结果”等实现细节从玩法中消除（`atmos-design-choices.md:85-120`）。

## 12. 避坑、失败教训与未竟之处

文档中直接自述或可归纳的“坑”：

1. **ECS 文档自身处于半成品**：`ecs.md:113` “TODO: finish this”、`ecs.md:116` “Edit all this text into something proper for a doc... Sigh”；`serialization.md:207-209` DataRecords 一节仅 “TODO”；`build-configurations.md:36`、`toolshed/development.md:358-362`、`shaders.md:71-75`、`making-a-sprite-dynamic.md:150`（Animations）均是 TODO。
2. **过时/占位页**：`round-flow.md:1-5`、`admin-tools.md:1-5` 为 Placeholder；`core-design/design-principles.md:1-3` 被标记 Outdated；`robust-toolbox/user-interface.md:3` 顶部模板 `outdated.md`；`robust-toolbox/toolshed.md:3` 为 `wip.md`。大量 `proposals/` 顶部标注 outdated/WIP，说明提案不是最终规范，阅读时必须以标题警告为准。
3. **文档中的显式 bug/陷阱清单**（非常适合作为自研避坑）：
   - 仅对共享组件用 `[NetworkedComponent]`，否则静默破坏其它组件的网络化（`prediction-guide.md:693-697`）。
   - `IRobustCloneable` 未实现时，引用类型字段预测重置只换引用不深拷贝，导致 mispredict 甚至严重图形故障（`prediction-guide.md:633-636`）。
   - `IsFirstTimePredicted` 被滥用来遮盖 mispredict，“不要信任现有代码”（`prediction-guide.md:328`）。
   - 自动网络化包含 `EntityUid` 的字段指向已删除实体会每帧报错，当前无弱引用（`prediction-guide.md:572-585`）。
   - 预测随机直接用 `RobustRandom` 会导致客户端每 tick 结果不同；且预测随机可能被卡时机的作弊者利用（`prediction-guide.md:542-570`）。
   - 预测实体生成（v1）不和解，动画重置、不可交互（`prediction-guide.md:310-315`）。
   - 共享代码依赖不可预测系统时，用“共享空虚方法 + 服务端重写”桥接（如 `SharedExplosionSystem.TriggerExplosive`，`prediction-guide.md:272-290`）。
   - 溶液实体离开 PVS 触发 debug assert 的 workaround（`prediction-guide.md:672-691`）；`UdderSystem` 命名由此而来。
   - `EntityCoordinates` 在网格实体上 `GetGridId()` 恒为 Invalid、无父实体相对自身、方法不缓存 `IEntityManager` 会伤性能（`entity-coordinates.md:10-22`）。
   - 物理 `MoveEvent` 不递归、陡角可能墙后透光、软 FOV 未实现、无 CCD（`physics.md:102,28-30`、`lighting-and-fov.md:91-97`）。
   - 网格分裂需要寻路但按 chunk 节点化以避免“逐瓦片寻路贵到离谱”（`grids.md:20`）。
   - 大气设备顺序导致吞吐不一致（`atmos-design-choices.md:85-120`）。
   - YAML 继承常见误区：列表不合并而是整体覆盖（tags 最易踩），子原型新增 tag 时要重复列出全部；不能删除父组件；部分原型 `parent` 未 `!Clear` 可能导致同一 parent 出现两次而“卡在加载”（`yaml-inheritance-guide.md:122-130`、`partial-prototypes.md:312-314`）。
   - `partial-prototypes` 不应依赖 `!CombineIndex` 修改上游列表索引（上游顺序变化即坏），且 `!Clear` 会屏蔽上游未来新增项（`partial-prototypes.md:253-261`）。
   - `Sandbox` 禁用 `System.Activator` 与 `stackalloc`，泛型 `new T()` 会隐式引用 `Activator.CreateInstance`（`sandboxing.md:15-45`）。
   - 序列化器不要用静态 `IoCManager.Resolve`（可能无 IoC 上下文的多线程环境，`serialization.md:215`）。
   - `[Dependency]` 注入 + `IPostInjectInit` 的“伪构造函数”易有竞态，仍需显式初始化（`ioc.md:77`）。
   - 测试若不手动清理 nullspace 实体或标记 `Dirty` 会污染后续测试（`your-first-integration-test.md:166-182`）。
   - `.NET` 性能：lambda 捕获分配、类必须 sealed/abstract/static/[Virtual]、属性 setter 不放逻辑、避免 `Enum.ToString()` 直接展示、热路径用 struct iterator（`conventions.md:103-125,520-585`）。
   - 代码评审中“不要拷贝粘贴”“不要 magic 字符串/数字”（`conventions.md:19-33`）；单系统 0.5% CPU × 100 系统就是问题（`conventions.md:533-534`）。
4. **“不要照抄的部分”**：
   - 文档里大量“现有代码的坏味道”仅供识别，不要学：旧式 `Accumulator += frameTime` 更新循环（`prediction-guide.md:388-433` 明说 “A lot of old code is accumulating frametime... This is bad for prediction”）；`IsFirstTimePredicted` 遮盖 mispredict；纯 C# 手写 UI（规范要求 XAML）；共享抽象组件（“Some ancient code is still doing this”，`prediction-guide.md:670`）；用 `enum` 表示游戏内类型；缓存原型（应每次按 ID 从 `PrototypeManager` 取，`conventions.md:223`）；在组件属性 setter 里做逻辑。
   - 历史设计叙述（ECS 文档中“E/C 如何被抛弃”、SS13 对比）属于动机说明，不是当前实现契约。
   - 不要把 `design-principles.md` 当现行原则（顶部已标 Outdated）。
   - 文档含幽默与自嘲（如 “God have mercy” 的 CEF 体积、“Oof” 的连接序列），应只取事实性内容，不把玩笑当设计目标。

## 13. 关键源码导读路径

以下按“文档仓库在线阅读”给出锚点（路径相对 `repos/15-ss14-docs/`，行号为本仓库当前版本）：

1. `src/en/robust-toolbox/ecs.md:144-256` — ECS 完整示例：`FooSystem : EntitySystem`、`[Dependency]`、`SubscribeLocalEvent<FooComponent, InteractUsingEvent>`、`Resolve`、`RaiseLocalEvent`、`[RegisterComponent]` 组件与 `EntityEventArgs`。
2. `src/en/robust-toolbox/ecs.md:263-331` — 系统生命周期（客户端随连接创建/断开销毁）、跨系统依赖、定向 vs 广播事件与排序事件。
3. `src/en/robust-toolbox/ecs.md:333-440` — 事件模式（Cancellable/Handled/Ensuring/Method Event）、命名最佳实践与 ECS FAQ（SoA 理想、组件=tag）。
4. `src/en/robust-toolbox/ioc.md:17-105` — `IoCManager.Register<TInterface,TImpl>`、`Resolve<T>`、`[Dependency]` 字段注入与 `IPostInjectInit`。
5. `src/en/robust-toolbox/serialization.md:52-141` — DataDefinition 声明、`[ImplicitDataDefinitionForInheritors]`、`[MeansDataDefinition]`、`[DataField]`、`[IncludeDataField]`。
6. `src/en/robust-toolbox/serialization.md:200-220` — `AlwaysPushInheritance`/`NeverPushInheritance`、类型序列化器与线程注意。
7. `src/en/ss14-by-example/yaml-inheritance-guide.md:116-293` — 多父继承规则、`abstract`/`HideSpawnMenu`、`IInheritingPrototype`、`AlwaysPushInheritance` 对 List/HashSet/Dictionary 的合并。
8. `src/en/robust-toolbox/partial-prototypes.md:209-290` — 实体 `components` 的 `!Remove`/覆盖/追加、全部 partial 标签与 `!PartialOnly` 语义。
9. `src/en/ss14-by-example/basic-networking-and-you.md:17-148` — `[AutoGenerateComponentState]`/`[AutoNetworkedField]` 自动同步与手动 `ComponentGetState`/`ComponentHandleState`。
10. `src/en/ss14-by-example/basic-networking-and-you.md:140-325` — `RaiseNetworkEvent/SubscribeNetworkEvent`、服务端权限校验实例、PVS 原理与 250 玩家/20 TPS 数据。
11. `src/en/ss14-by-example/prediction-guide.md:27-50` — 预测改造清单与 `net.fakelagmin`/`quickinspect` 调试法。
12. `src/en/ss14-by-example/prediction-guide.md:292-387` — `PlayPredicted/PopupPredicted` 限制、预测生成/删除、`IsFirstTimePredicted` 与 `ApplyingState` 陷阱。
13. `src/en/ss14-by-example/prediction-guide.md:433-570` — 预测友好的更新循环（`NextUpdate += Interval`、`AutoPausedField`、`TimeOffsetSerializer`）、PVS/nullspace/覆盖、按会话裁剪、预测随机。
14. `src/en/ss14-by-example/fluent-and-localization.md:61-205` — Fluent 选择器、`GENDER/SUBJECT/CONJUGATE-*` 函数、原型属性 `ent-<Id>`/`.desc` 本地化。
15. `src/en/ss14-by-example/your-first-integration-test.md:39-201` — `InteractionTest` 基类、`SpawnTarget`、`Comp<T>`、`Assert.That`、`Dirty` 与 `PoolManager`/`TestPair`。
16. `src/en/general-development/codebase-info/conventions.md:362-511` — 组件访问控制、`Resolve` 公共 API 签名、禁止扩展方法、Method Event 禁令、struct by-ref 事件。
17. `src/en/general-development/codebase-info/conventions.md:587-684` — 字段增量 `DirtyField` 与 `AutoGenerateComponentState(fieldDeltas: true)`、`AutoGenerateComponentPause`/`AutoPausedField`/`TimeOffsetSerializer`。
18. `src/en/general-development/codebase-info/conventions.md:797-833` — in-simulation vs out-of-simulation 判据表。
19. `src/en/general-development/tips/debugging-tools.md:11-127` — ViewVariables、`devwindow`、YAML Linter、集成测试、`csi/scsi`、常用控制台命令。
20. `src/en/robust-toolbox/toolshed.md:29-126` — 子命令、`help` 签名语法、`explain` 命令流解释。
21. `src/en/robust-toolbox/transform/physics.md:13-20` — 物理管线七步；`physics.md:44-118` — PhysicsComponent/Fixtures/事件。
22. `src/en/robust-toolbox/transform/grids.md:7-29` — chunk fixture 合并与网格分裂算法。
23. `src/en/robust-toolbox/rendering/lighting-and-fov.md:11-97` — 光照/FOV 七步管线、极坐标阴影图、墙漏光。
24. `src/en/space-station-14/core-tech/npcs.md:32-147` — HTN 规划与任务 YAML、Context Steering、网格寻路（4×4 面包屑/多边形/Portal/A*+BFS）。
25. `src/en/space-station-14/core-tech/device-network.md:5-285` — 设备网络组件字段、连接组件、包事件与 `NetworkPayload`。
26. `src/en/space-station-14/core-tech/construction.md:23-180` — 施工图节点/边/步骤/动作与 `constructionGraph` YAML。
27. `src/en/space-station-14/core-tech/entity-tables.md:31-146` — 实体表选择器 YAML 与 `GetSpawns` 确定性设计。
28. `src/en/space-station-14/core-tech/destructible.md:3-76` — `Destructible` 阈值/触发/行为与 C# 扩展接口。
29. `src/en/space-station-14/departments/engineering/pow3r.md:65-85` — 电网两种求解器设计与 `BatteryRampPegSolver`。
30. `book.toml:1-75` + `tests/test_summary.py:1-90` — 文档站构建配置、插件链与 CI 目录覆盖检查。

## 14. 局限与未验证项

- **性质局限**：本仓库是文档站，**没有可执行源码**；所有关于主循环、组件内存布局（是否 SoA）、对象池、存档格式（如是否使用 Zstd/MessagePack 等）、服务器权威同步实现细节，均无法在此验证；报告中的 C# 代码片段来自文档示例，可能与当前 SS14/RobustToolbox 实际代码存在版本漂移。
- **未覆盖的子系统**：`space-station-14/` 下大量部门提案、`server-hosting/` 运维细节（discord 集成、CDN、watchdog、OAuth、dump）、`community/` 管理工具（admin command cookbook、scripting）、`mapping/` 指南与 `art.md`、`specifications/`（RSI 格式、Generic Attribution）、93 篇会议纪要均未逐篇精读，仅作结构统计；`ui-and-you.md`、`ui-and-ui-survival-guide.md`、`porting-appearance-visualizers.md` 仅读标题/部分内容。
- **文档与实现不一致/待验证**：
  - 文档称 ECS 可“全部变 struct”仅为方向性表述，当前实现是否为 SoA 未证实 `[推断]`。
  - PVS 默认 25×25（`prediction-guide.md:512`）与“chunks 分块”在文档中并存，具体 alignment 与 chunk 大小（网格文档提到 16×16 瓦片 chunk，`grids.md:10`）关系未说明。
  - `basic-networking-and-you.md:323` 的“>250 玩家、20 TPS”是作者陈述，无基准报告佐证 `[自述]`。
  - `releases.md` 的月度发布节奏与 `maintainer-meetings/` 到 2026-11 的时间线一致，但当前实际服务器版本未验证。
  - 多处 `TODO/Placeholder/Outdated` 表明文档本身不完整（如 DataRecords、动画、构建配置、回合流程、管理员工具），这些领域的设计意图无法从本仓库获得。
- **来源标注**：README 中“Benefits of the current docs site infrastructure”为项目自述，未作为结论依据；正文所有结论均落到具体文档段落或其明确陈述的代码片段。会议纪要仅是高频引用文件（93 篇、约 20 万行量级），未纳入正文证据链 `[归纳]`。
