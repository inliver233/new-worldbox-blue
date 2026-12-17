# 15-ss14-docs 深度调研报告：Space Station 14 docs（Space Wizards 开发者文档站）

> 阅读范围与证据约定：本仓库是**文档仓库**（mdBook 站点），不含游戏/引擎的 C# 源码。本报告定位为“设计意图、规范与工作流”的深访，对 14-space-station-14 / Robust Toolbox 源码调研形成互补。文中路径均相对 `repos/15-ss14-docs/`；正文提到的 `Content.Shared/...`、`Robust.Shared/...`、`Content.Server/...` 等符号来自文档内的代码片段、堆栈或叙述，并非本仓库内存在的文件。凡文档未展开而由现有证据推导的内容，标注 `[推断]`/`[归纳]`/`[自述]`。本次调研逐段精读了 40 余个核心文档（清单见 `READING_LOG.md`），包括 `ecs.md`、`ioc.md`、`serialization.md`、`partial-prototypes.md`、`yaml-inheritance-guide.md`、`yaml-crash-course.md`、`basic-networking-and-you.md`、`prediction-guide.md`、`fluent-and-localization.md`、`conventions.md`、`codebase-organization.md`、`adding-a-simple-bikehorn.md`、`making-a-sprite-dynamic.md`、`porting-appearance-visualizers.md`、`ui-and-you.md`、`ui-survival-guide.md`、`toolshed.md` 及 `toolshed/` 子目录多篇、`transform/physics.md`、`transform/grids.md`、`transform/entity-coordinates.md`、`rendering/lighting-and-fov.md`、`rendering/shaders.md`、`rendering/sprites-and-icons.md`、`coordinate-systems.md`、`npcs.md`、`entity-tables.md`、`construction.md`、`device-network.md`、`node-networks.md`、`destructible.md`、`planet.md`、`server-http-api.md`、`server-replay-recording.md`、`debugging-server-lockups.md`、`robust-station-image.md`、`robust-generic-attribution.md`、`delta-updates-and-manifests.md`、`content-bundles.md`、`server-hosting-tutorial.md` 等。配套材料：`APPENDIX.md`（速查表与证据索引）、`ESSENCE.md`（精华提炼卡）、`READING_LOG.md`（逐文档台账）、`notes/`（Agent Notes）。

## 0. 元信息与仓库速览

### 0.1 仓库事实
- 项目 / 仓库 URL / 本地路径：Space Station 14 docs（Space Wizards Development Wiki） / https://github.com/space-wizards/docs / `repos/15-ss14-docs`。
- commit：`e2497422b85f3e6f648234dd17439622642818ff`（提交时间 2026-12-14T16:23:04-08:00，提交信息 “Reorganize links”；本地为单提交浅克隆，`git log` 只有 1 条，历史不可用）。
- 规模：611 个文件（不含 `.git` 内容），其中 `src/` 下 Markdown 文档 340 个、约 49,313 行、约 416,976 个英文词；PNG 218 张、GIF 5 个、JPG 3 个；`src/` 约 33MB。另有 93 篇 `maintainer-meetings`/`admin-meetings` 会议纪要（2021-09 至 2026-11）；`src/ru/` 仅 6 个模板类文件，说明多语言站点尚未铺开（`src/SUMMARY.md` 只列英文条目）。
- 语言与工具链：Markdown + mdBook 预处理插件；Python 校验脚本（`tests/test_summary.py`、`tests/test_image_links.py`）；SCSS/CSS（`scss/`、`theme/`）；JS（`scripts/nav-additions.js`、`scripts/mermaid-init.js`、`scripts/mermaid.min.js`）；Nix（`flake.nix`、`shell.nix`）；GitHub Actions。
- 许可证：Mozilla Public License v2.0（`LICENSE`；`README.md:30` 声明）。
- 维护状态：活跃。最近提交 2026-12-14；会议纪要到 2026-11-21；PR 上自动构建站点并跑链接检查；但站内有多处 TODO/Placeholder/Outdated（见第 12 章）。

### 0.2 文档站自身的工程化（可借鉴点）
- **构建与插件链**：`book.toml:9-20` 声明 `mdbook-mermaid`、`mdbook-admonish`（`assets_version = "3.0.1"`）、`mdbook-emojicodes`、`mdbook-template`（`before = ["mermaid","admonish","emojicodes"]`，因为模板可能包含这些块）、`mdbook-embedify`。`book.toml:22-44` 启用 `mathjax-support = true`、`curly-quotes = true`、`no-section-label = true`、`[output.html.fold] enable = true level = 1`、`playground.runnable = false`（注释调侃 “sorry we arent rustpilled :(”）。`book.toml:45-51` 的 `mdbook-linkcheck` 设 `warning-policy = "ignore"`，注释说明绝对链接与 LaTeX 误报太多。`book.toml:54-75` 维护从旧 Wiki.js 到 mdBook 的几十条重定向（用 `/index.html` 模拟旧链接），是长寿命文档站迁移的实用方案。
- **CI 门禁**：`.github/workflows/test.yml` 在 PR 上安装 Rust 与精确钉版本的 `mdbook@0.4.36,mdbook-admonish@1.14.0,mdbook-linkcheck@0.7.7,mdbook-mermaid@0.12.6,mdbook-template@1.1.0,mdbook-emojicodes@0.3.0,mdbook-embedify@0.2.11`，`mdbook build` 后上传 `./book/html` artifact 供审阅；`.github/workflows/deploy.yml` 在 push 到 `master` 时通过 GitHub Pages 部署（`permissions: pages: write, id-token: write`，部署并发不取消进行中的发布）。`.github/workflows/test-summary.yml` 跑 `python tests/test_summary.py`；`test-image-links.yml` 跑 `python tests/test_image_links.py`。
- **两个自研校验脚本**：`tests/test_summary.py:17-23` 定义要检查的 `src/en` 与豁免目录 `src/en/assets`、`src/en/templates`，扫描所有 `.md` 并要求每个都在 `src/SUMMARY.md` 中被链接（`tests/test_summary.py:72-82`，缺失即返回 1）；`tests/test_image_links.py:19-21` 只允许 `spacestation14.com`、`hedgedoc.spacestation14.com` 作为外链主机，其余外链图片报错，要求资源自托管到 assets（`:46-61`）。这是“文档可发现性/可离线构建”两道廉价门禁。
- **文档模板与状态标签**：`src/en/templates/` 提供 `proposal.md`、`porting.md`、`stub.md`、`wip.md`、`outdated.md`、`legacy.md`、`toolshed-command-head.md`、`department-design-template.md`；`src/en/templates/outdated.md:2` 文案为“The information in this page is likely outdated and may no longer be relevant.”，`wip.md:2` 为“This page is a work in progress!”。`src/en/meta/docs-example-page.md:17-93` 展示 mdbook-template、13 种 admonish、LaTeX、mermaid 的用法。
- **写作理念**：`src/en/meta/docs-are-for-discoverability.md:5-33` 明确“**Docs are for discoverability!**”：文档应解释系统间如何配合、有哪些工具与入口，而不是罗列易变的 API 签名或字段清单（那些交给 IDE 与源码检索）；并坦言“很多页面非常老，不保证遵守”。`src/en/meta/guide-to-editing-docs.md:5-11` 鼓励网页直接编辑 PR（与主代码仓库禁止网页编辑相反），`:17-68` 给出技术写作风格、本地构建、PR artifact 验证、评审要求。

### 0.3 一句话定位与成熟度判断
一句话定位：Space Wizards 联邦官方开发者文档总站，覆盖 Robust Toolbox 引擎、Space Station 14 主体、Launcher、服务器托管与维护者/版主流程；是理解 SS14 体系“为什么这样设计、怎样写才算合规、怎样调试”的一手规范来源。成熟度：活跃，内容在持续增补与整理，但部分页面处于占位、WIP 或过时状态（第 12 章逐条列出）。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标
本站不是 API 自动生成文档，而是围绕三类读者组织：① 新贡献者（环境搭建 → 第一个 ECS 组件/系统 → 第一个集成测试）；② 内容与系统开发者（原型、本地化、网络预测、UI、调试约定）；③ 引擎/运维/社区管理者（Robust 概念、服务器发布与监控、维护者评审与发布节奏）。`README.md:3-17` 自述的站点收益包括“一等公民 git 支持、开源可改、mdBook 广为人知、无需登录与额外托管、增改页面摩擦低、可深度定制、最终本地化”；这些是营销性自述，实际可验证的对应物是 `book.toml` 的插件链、CI artifact 与 Guides。

### 1.2 顶层目录职责表（全模块覆盖）

| 目录 | 职责 | 关键文件 | 是否精读 | 核心机制/可借鉴点 |
|---|---|---|---|---|
| `src/en/general-development/` | 开发环境、代码库组织、编码规范、调试工具、YAML/TOML 配置、翻译贡献、PR 指南 | `codebase-info/conventions.md`、`codebase-info/codebase-organization.md`、`tips/debugging-tools.md`、`tips/yaml-crash-course.md`、`tips/config-file-reference.md` | 是 | 三层程序集边界、ECS 编码规范、时间/暂停/字段增量规则、模拟内外分层判据表 |
| `src/en/ss14-by-example/` | 教程系列：自行车喇叭、动态精灵、YAML 继承、网络、预测、Fluent 本地化、UI、集成测试、旧身体迁移 | `prediction-guide.md`、`basic-networking-and-you.md`、`fluent-and-localization.md`、`your-first-integration-test.md`、`ui-and-you.md` | 是 | 端到端教学；预测改造清单与陷阱；BUI/Appearance 预测；测试池 |
| `src/en/robust-toolbox/` | 引擎级：ECS、IoC、序列化、部分原型、网络连接序列、Toolshed、网格/物理、渲染/光照/Shader、沙箱、ACZ、版本兼容、HTTP API | `ecs.md`、`serialization.md`、`partial-prototypes.md`、`toolshed.md`、`transform/physics.md`、`transform/grids.md`、`rendering/lighting-and-fov.md` | 是 | 组件纯数据、事件模式、原型继承、管道式调试控制台、chunk 物理、极坐标阴影 |
| `src/en/space-station-14/` | 游戏层：核心设计支柱、核心系统（身体/化学/建造/可破坏/设备网络/节点网络/NPC/行星光照）、部门设计文档与提案、地图规范 | `core-design.md`、`core-tech/npcs.md`、`core-tech/construction.md`、`core-tech/device-network.md`、`core-tech/entity-tables.md` | 是（核心系统与部分提案） | HTN+Context Steering、施工图、实体表、设备/节点网络、反应与代谢原型 |
| `src/en/server-hosting/` | 开服、回放录制、锁死排查、Watchdog/Admin/CDN/OAuth/Discord 集成、端口转发 | `server-replay-recording.md`、`maintenance/debugging-server-lockups.md`、`oauth.md` | 部分 | 回放 CVar 与存储拓扑；Watchdog 15s 心跳与 core dump 调试 |
| `src/en/other-projects/launcher/` | Launcher 的内容分发：ContentDB、摘要清单、增量更新、分发包 | `delta-updates-and-manifests.md`、`content-bundles.md` | 是 | BLAKE2b blob 去重、manifest 协议 v1、ContentBundle 与侧载防护 |
| `src/en/specifications/` | 资源与归属规范 | `robust-station-image.md`、`robust-generic-attribution.md` | 是 | RSI `meta.json` 结构与排序；`attributions.yml` 许可/来源字段 |
| `src/en/engine-development/` | 引擎开发：CEF 更新、对着 Launcher 测试 | `updating-cef.md`、`testing-against-launcher.md` | 否（检索） | 引擎侧运维说明，与游戏模拟关系较弱 |
| `src/en/community/`、`src/en/admin-meetings/`、`src/en/maintainer-meetings/` | 社区规则、管理工具与命令手册、基础设施参考、93 篇会议纪要 | `admin/admin-tooling.md`、`infrastructure-reference/grafana-dashboards.md` | 否（统计/抽样） | 组织治理与运维观测，非模拟架构 |
| `src/en/wizden-staff/` | 维护者/版主政策、代码所有者、内容评审、发布、热修、triage | `maintainer/content-review-procedure.md`、`release-procedure.md` | 部分 | 1/2 批准分级评审、三分支发布节奏 |
| `src/en/meta/`、`src/en/templates/`、`src/en/assets/` | 文档站自身说明、模板、图片 | `docs-example-page.md`、`templates/*` | 是 | 文档贡献与状态标签体系 |
| `src/ru/`、`src/index.md`、`src/SUMMARY.md`、`src/404.md` | 入口、目录树、俄语占位 | `SUMMARY.md` | 是 | 全站导航与多语言起步 |

### 1.3 分层边界、入口与典型数据流
- **程序集边界**（文档反复强调，`codebase-organization.md:5-16`）：`Client`（仅客户端：UI、visualizer 等）、`Server`（仅服务端：大气、植物等权威逻辑）、`Shared`（双方共用：网络预测代码、网络消息）；依赖方向严格为 `Client/Server → Shared`，Shared 只能访问 Shared。`conventions.md:381-383` 要求游戏逻辑永远在 EntitySystem，组件只存数据。
- **入口**：站点入口 `src/index.md:1-40`（开发者警告、Discord/FAQ/论坛、贡献入口、Getting Started、仓库列表）；目录 `src/SUMMARY.md`（约 495 行，按 General Development / SS14 By Example / Robust Toolbox / Space Station 14 / Server Hosting / Other Projects / Specifications / Community / Maintainer Meetings / Admin Meetings 分节）。
- **一次“添加自行车喇叭”的典型数据流**（`ss14-by-example/adding-a-simple-bikehorn.md:44-307`）：YAML 原型 `ClownHorn` 继承 `BaseItem`，声明 `Sprite` 与 `PlaySoundOnUse` 组件 → C# `PlaySoundOnUseComponent : Component`（`[RegisterComponent]`，`[DataField] public string Sound`，`:155-206`）→ `PlaySoundOnUseSystem : EntitySystem`，`[Dependency] private SharedAudioSystem _audio`，`[SubscribeLocalEvent]` 标注的 `OnUseInHand(Entity<PlaySoundOnUseComponent> ent, ref UseInHandEvent args)` 经构建期代码生成注册（`:233-292`）→ 触发时 `_audio.PlayPvs(ent.Comp.Sound, ent.Owner)`（`:289-292`），由 `PlayPvs` 按 PVS 距离过滤播放给范围内客户端（`:295-307`）。
- **文档站自身的“数据流”**：Markdown 源（含 `{{#template ...}}` 与 admonish/mermaid 块）→ `mdbook build`（按 `book.toml` 预处理链展开）→ `book/html` 静态站 → CI 上传 artifact；PR 上同时跑 SUMMARY 覆盖与图片外链检查。

## 2. 核心模拟循环与时间调度

> 本章说明：本仓库无引擎源码；以下为文档中对主循环、tick、时间与调度语义的明确陈述与堆栈证据。

### 2.1 tick、更新与事件驱动约定
- 服务器 tick 率在文档中可见两个数字：`basic-networking-and-you.md:323` 的“多线程 PVS 足够在 **20 ticks-per-second** 下支撑 >250 玩家” `[自述]`；`server-hosting-tutorial.md:72-75` 的推荐配置 `[net] tickrate = 30`，注释称“把 tickrate 降到 30 几乎不可察觉，但显著降低服务器、客户端与网络负载”。两者并不矛盾：前者描述默认/设计目标性能，后者是开服者可选调优。
- **更新循环形态**：系统可重写 `Update(float frameTime)` 并用 `EntityQueryEnumerator<T>` 遍历组件（`prediction-guide.md:412-431`）；但 `conventions.md:533-534` 明确要求“尽量用事件而不是每 tick 更新”——单个系统也许只占 0.5% CPU，100 个系统都这么干就不可接受。`ecs.md:326-331` 指出排序事件走较慢路径，非必要不用。
- **推荐的定时循环（带证据）**：`prediction-guide.md:433-507` 先给反例——“很多旧代码累加 `frameTime` 到 `Accumulator`，判断是否到 `UpdateInterval` 再执行”，这在预测下每 tick 改字段会导致昂贵的网络同步；再给推荐实现：组件字段 `public TimeSpan NextUpdate` 配 `[DataField(customTypeSerializer: typeof(TimeOffsetSerializer))]`、`[AutoNetworkedField, AutoPausedField]`，系统 `Update` 中每帧只取一次 `curTime = _timing.CurTime`，对 `comp.NextUpdate < curTime` 的实体执行并 `comp.NextUpdate += UpdateInterval; Dirty(uid, comp);`（`:481-505`）。关键细节：**不要写 `NextUpdate = curTime + UpdateInterval`**，因为会逐步吃掉余量导致长期偏慢（`:493-497`）；`MapInitEvent` 里初始化 `NextUpdate = CurTime + UpdateInterval`，否则首帧到“追上时间”前会每 tick 触发（`:473-479`）。
- **暂停语义**：`[AutoGenerateComponentPause]` + `[AutoPausedField]` 在实体暂停/恢复时自动平移 `TimeSpan` 字段，避免“解除暂停瞬间所有更新循环一起触发”（`conventions.md:640-665`、`prediction-guide.md:446-450`）；`TimeOffsetSerializer` 让绝对时间按当前游戏时间相对序列化，读档不漂移，地图保存时原型总是序列化为零（`conventions.md:667-684`、`prediction-guide.md:448-450`）。`conventions.md:632-636` 还要求用 `TimeSpan` 而非 `float` 表示周期，并且更新循环比较 `CurTime` 而不是累积 `frametime`。

### 2.2 主循环与网络输入：来自真实堆栈的调用链 `[自述/堆栈]`
`server-hosting/maintenance/debugging-server-lockups.md` 给出了一次由 `scsi` 执行 `while (true) { }` 造成锁死时 Watchdog 抓取的 .NET 托管堆栈（`:103-137` Linux lldb 版、`:190-221` WinDBG 版），自底向上可还原服务端主循环调用链：

```
Robust.Server.Program.Main(string[])
  -> Robust.Server.Program.Start(...)
  -> Robust.Server.Program.ParsedMain(CommandLineArgs, bool, ServerOptions)
  -> Robust.Server.BaseServer.MainLoop()
  -> Robust.Shared.Timing.GameLoop.Run()
  -> Robust.Server.BaseServer.Input(in FrameEventArgs)
  -> Robust.Shared.Network.NetManager.ProcessPackets()
  -> Robust.Shared.Network.NetManager.DispatchNetMessage(in Lidgren.Network.NetIncomingMessage)
  -> <RegisterNetMessage lambda>(NetMessage)
  -> Robust.Server.Scripting.ScriptHost.ReceiveScriptEval(MsgScriptEval)
  -> Microsoft.CodeAnalysis.Scripting ... -> Submission#0 (用户脚本)
```

证据要点：堆栈表明服务端是 `GameLoop.Run()` 驱动 `BaseServer.Input(FrameEventArgs)`，网络包与脚本求值都在该输入帧路径内被同步派发（`debugging-server-lockups.md:124-136`）；同页还展示 Watchdog 日志顺序：`[WARN] net.ent: Got late MsgEntity!`、`[WARN] eng: MainLoop: Cannot keep up!` → `timed out, killing` → `making on-kill process dump of type Normal` → `createdump` 写出 minidump → `killing process...` → 退出码 137 → 重启（`:21-36`）。文档同时提醒那两条 WARN “不是根因”（`:38-40`）。
- **Watchdog 心跳**：游戏服务器每 **15 秒**（当前不可配置）向 Watchdog 发送 ping，Watchdog 要求至少每个 `TimeoutSeconds`（实例配置）收到一次，否则判定锁死并杀进程重启（`debugging-server-lockups.md:9-11`）；默认会在杀掉前抓 core dump，`TimeoutDumpType` 可调 dump 类型（`:42-44`）。
- **锁死/卡顿的崩溃容错开关**：预处理器 `EXCEPTION_TOLERANCE` 会在各处插入 try-catch 让游戏更抗崩，而 debug 构建故意保持脆弱以鼓励修 bug（`preprocessor-defines.md:9-22`）；`DEBUG` 启用 `DebugTools.Assert()`，`TOOLS` 启用开发工具，`FULL_RELEASE`/`DEVELOPMENT`、`CLIENT_SCRIPTING`（发布版禁用）、`USE_SYSTEM_SQLITE` 等均在 `:13-23` 列出。

### 2.3 调度与事件定序
- **事件先后次序**：定向事件（对某实体 raise）与广播事件都可订阅；排序事件通过“在订阅时声明哪些系统类型在自己之前/之后”实现，但 `ecs.md:326-331` 指出排序订阅走更慢路径，只在确实需要时用。“Ensuring 事件”模式依赖“定向上事件总是先于广播事件”这一保证：定向订阅先处理并置 `Handled`，广播订阅若发现未处理再补组件并手动调用定向处理（`ecs.md:369-375`）。
- **时间切片**：HTN 规划可跨多个 tick（`npcs.md:30`）；寻路请求延迟到下一 `Update` 并行执行，完成后同步派发（`npcs.md:122-125`）。网格图更新约每 0.45 秒一次、逐脏图串行而图内 chunk 并行（`npcs.md:128`）。
- **模拟内/模拟外**：`conventions.md:797-832` 用“若管理员暂停游戏，这段逻辑是否应停止”作为边界判据，并给出对照表（`:828-832`）：默认单例代码在模拟内用 `EntitySystem`、模拟外用 IoC 管理器并挂到 `EntryPoint`；计时在模拟内用 `IGameTiming.CurTime`，模拟外用 `RealTime`/`Stopwatch`/`DateTime`；自定义网络消息在模拟内用“网络化实体事件”，模拟外用 `NetMessage`。文档称服务器在无玩家时会自动暂停以节省资源（`:820-822`）。
- **连接/时序协议**：`netcode/connection-sequence.md:5-68` 用 Mermaid 序列图给出握手全序：Lidgren 连接尝试/批准 → `MsgLoginStart`（服务器决定是否鉴权）→ 可选 `MsgEncryptionRequest` / 客户端 POST `/api/session/join` / `MsgEncryptionResponse` / 服务器 `GET /api/session/hasJoined` → `Connecting` 事件（内容层可否决）→ `MsgLoginSuccess` → 双方建 `NetChannel` → 序列化器握手（`MsgMapStrServerHandshake` / `MsgMapStrClientHandshake` / 可选 `MsgMapStrStrings`）→ `NetManager.Connected`（此后允许非握手消息）→ 客户端发 `MsgConVars`、`MsgConCmdReg`，同时服务端 `PlayerManager.NewSession` 与 `UploadedContentManager` 并行：`MsgSyncTimeBase`、`MsgConVars`、上传资源 `NetworkResourceUploadMessage`、上传原型 `GamePrototypeLoadMessage` → 会话由 Connecting → Connected → InGame → 开始发送游戏状态。
- **大气更新顺序带来的调度问题**：`atmos-design-choices.md:85-120` 详细分析设备“排队逐个更新”导致的顺序依赖（串联 Filter F1→F2→F3 可在同一 atmostick 通过 n mol 气体；若处理顺序变成 F1→F3→F2 则需多等一个 atmostick），并将其定性为玩家不应被迫了解的“实现细节”，应改进到与顺序无关。

### 2.4 端到端调用链（输入/事件 → 状态变更 → 渲染/同步/存档）
以预测教程（`ss14-by-example/prediction-guide.md:168-267`）与外观文档（`making-a-sprite-dynamic.md:22-68`）为蓝本，完整链路如下：

1. **输入**：玩家在客户端点击物品/按激活键，产生 `ActivateInWorldEvent`（或右键动词 `GetVerbsEvent<Verb>` 的 `Act` 回调；或手中使用触发 `UseInHandEvent`，`adding-a-simple-bikehorn.md:141`）。
2. **共享系统处理**（预测路径）：事件在客户端与服务端都触发 `Shared` 中的 `EntitySystem` 订阅者（如 `PredictionExampleSystem.OnActivate(Entity<PredictionExampleComponent> ent, ref ActivateInWorldEvent args)`，`prediction-guide.md:211-240`）。
3. **状态变更**：系统修改组件数据字段并 `Dirty(ent)`（`prediction-guide.md:243-259`）；若改外观则调用 `AppearanceSystem.SetData(ent, ItemCabinetVisuals.IsOpen, boolValue, appearanceComp)`（`making-a-sprite-dynamic.md:26-35`）。
4. **网络同步/自动组件状态**：服务端下 tick 为被标脏的组件生成 `ComponentState`（来源：手工 `ComponentGetState` 事件填 `args.State`，或 `[AutoGenerateComponentState]` 源码生成器；`basic-networking-and-you.md:9-44,67-92`），按 PVS 范围发给客户端；需要先设字段再执行副作用时用 `[AutoGenerateComponentState(true)]` 并订阅 `AfterAutoHandleStateEvent`（`basic-networking-and-you.md:25`）。
5. **客户端应用状态**：客户端触发 `ComponentHandleState`（手工）或由生成代码写入字段并触发 `AfterAutoHandleStateEvent`（`basic-networking-and-you.md:96-117`、`prediction-guide.md:593`）；预测回放时该过程会被反复执行以重新模拟（`prediction-guide.md:21,48-50`）。
6. **表现层**：外观数据驱动客户端 `VisualizerSystem<T>.OnAppearanceChange`（或 YAML `GenericVisualizer`），调用 `args.Sprite.LayerSetState(...)`/`LayerSetVisible(...)`（`making-a-sprite-dynamic.md:43-68,70-92`；迁移细节见 `porting-appearance-visualizers.md:117-166`）；音频走 `PlayPredicted`（预测）/`PlayPvs`（PVS 范围，`adding-a-simple-bikehorn.md:289-307`）或 `PlayPvs`；UI 的 BUI 可在 `AfterAutoHandleStateEvent` 中 `TryGetOpenUi` 后 `Reload()`（`ui-and-you.md:469-486`）。
7. **存档/时间一致性**：组件里绝对时间字段用 `TimeOffsetSerializer` + `[AutoPausedField]`，修改后 `Dirty`，从而读档与暂停恢复都保持一致（`prediction-guide.md:444-454,481-505`；`conventions.md:640-684`）。

非预测的服务器权威路径类似，但客户端在收到组件状态前不会先执行逻辑；`docs` 强调“把代码放进 Shared 并不等于被预测，事件必须在客户端也会被 raise”（`prediction-guide.md:627-631`）。

## 3. 世界生成与环境模拟

> 本章说明：本仓库**没有**世界生成管线（噪声/板块/侵蚀/水文/气候/群系/资源分布）的算法或源码；以下是与环境模拟相关的全部可证文档内容，覆盖渲染、大气设计、电力求解、化学/代谢/溶液、身体器官。

### 3.1 行星地图（planetmap）渲染与太阳阴影
`space-station-14/core-tech/planet.md:1-45` 描述行星地图的光照/阴影叠加流程：
1. 先取“放大的光照目标”（enlarged light target），用于屋顶与瓦片发光，并为模糊保留屏外像素；用默认清屏色清空（`:5-9`）。
2. 屋顶：把指定屋顶颜色（通常黑色）画到被标记为屋顶的瓦片及其上“被视为屋顶”的实体（`:11-15`）。
3. 瓦片发光（tile emissions）：与屋顶类似但无逐瓦片数据，对屏上每个带组件实体绘制（`:17-21`）。
4. 模糊：在上述叠加之后做一次比默认更强的模糊（`:23-27`）。
5. 太阳阴影：对屏上每个实体取其组件中存储的“shadow points”，沿太阳阴影方向挤出成多边形（通常六点菱形），以对应颜色画入 stencil 缓冲以避免重复着色与 overdraw（`:29-41`）。
6. 作者注：“写文档时忘了清理旧清屏色”（`:43-45`）。

### 3.2 大气设计：戏剧化准真实、可解释性与更新顺序
- **准真实优先于 1:1 物理**：`departments/atmos/atmos-design-choices.md:9-45` 明确机械设计不应以“复刻现实”为存在理由；以“太空是冷的”为例：物理上太空是绝佳绝缘体、人体失压更应先因气压伤（barotrauma）致死，但游戏中让真空中的气体冷却以营造“被抽空的房间很冷”，并让暴露在脚手架/太空的玩家变冷，以把太空行走变成需要装备准备的玩法障碍。文档直言这样“让模拟更具戏剧性与参与感”。
- **反对黑箱与依赖外部的学习**：`atmos-design-choices.md:47-71` 将“气体反应条件/配比/参数不向玩家公开、只能查维基/听口口相传/看源码”列为明确反模式（以当前气体反应为例，玩家要么查攻略、要么在沙盒实验、要么读上游源码，且参数一改就震怒），主张应让玩家知道反应存在及其速率/浓度等参数。
- **反对实现细节泄露**：`atmos-design-choices.md:73-120` 用串联过滤器例子说明“设备逐个更新顺序不同 → 吞吐不同”会让玩家依赖隐藏实现细节，必须消除；文档称这是“非常难的问题（gas networks simulation）”，有多种思路。

### 3.3 电力求解（Pow3r）与低电行为
- **总纲**：`departments/engineering/pow3r.md:5-9` 的 TL;DR 指出不再用大电池无限兜底，电网在大波动下会欠压；电池需“爬坡（ramp up）”才能满足需求，掉电后站内灯会闪几下，由 SMES/APC 逐步补洞。
- **不同用电器欠压行为**（`pow3r.md:11-26`）：模拟设备（电机/充电器）减速但继续运行；数字设备会断电约 5 秒再自检重试；白炽灯按功率缺口线性变暗；荧光灯按缺口频率闪烁（实现时建议加随机、别闪太快）；粒子加速器/发射器按输入功率降射速或靠内部电容器蓄能（防止“脉冲式吃电”meta）。
- **两种求解策略**（`pow3r.md:65-85`）：`GraphWalkSolver`（把电网视为树/多树/有向无环图，自下而上汇总负载、自上而下推功率；实现复杂，对非树图处理不佳）；`BatteryRampPegSolver`（在 SS13/MC 模型上把电池输出爬坡的“地板”设为其输入，使功率可“穿堂而过”；把电池加载侧需求设为上游未满足需求，从而隐式向上传播需求，改善负载分配均匀性）。作者倾向后者，理由是实现简单、O(n)（每个网络遍历一次），并称其在大波动下会出现尖峰/双稳态，但“自调节极佳”，甚至认为“wackiness may be desirable”。
- **APC 通道**：`pow3r.md:51-59` 记录旧规则（SS13 中 APC 按电量切断：设备 30%、照明 15%）与作者新想法（APC 在各启用通道间平均分配可用功率，仍按电池百分比切断通道，可能产生振荡）。

### 3.4 化学、反应、代谢与溶液
- **反应原型**（`core-tech/chemistry/reactions.md:3-45`）：`type: reaction`、`id`（PascalCase）、`reactants`（每项有 `amount`，可标 `catalyst: True` 否则被消耗）、`products`（按量生成，若容器有空间）、`effects`（实现 `IReactionEffect` 的 C# 类）。示例 `PotassiumExplosion` 使用 `ExplosionReactionEffect`，字段 `devastationRange: 0.05`、`heavyImpactRange: 0.1`、`lightImpactRange: 0.15`、`flashRange: 0.2`、`scaled: true`、`maxScale: 30`（按钾/水量等比放大，30+30 封顶）；另一示例 `PolytrinicAcid` 显示氯为催化剂、硫酸 1 + 钾 1 → 3 单位产物。
- **代谢**（`core-tech/chemistry/metabolism.md:3-44`）：对比 SS13 每个试剂一个 `on_mob_life`，SS14 把器官做成实体（`MechanismComponent` + `StomachComponent`/`CirculatorComponent`/`RespiratorComponent` 等），代谢由 `MetabolizerComponent` 承担：示例 `OrganHumanStomach` 配 `maxReagents: 3`、`metabolizerTypes: [Human]`、`groups: [Food, Drink]`；限制同时处理试剂数是为避免 SS13 中“堆叠多种毒药远强于单一高浓度毒药”；代谢速率定义在器官上、通常每秒一次、试剂取自血液；物种差异用器官的“organ types”（`OrganType` 条件），因此移植器官会改变代谢方式（如巧克力中的 theobromine 对动物器官有毒而人类无影响，`:27-44`）。
- **溶液容器**（`core-tech/chemistry/solution-containers.md:3-43`）：实体加 `SolutionContainerManager`，`solutions` 是“名称 → Solution”映射，`Solution` 字段 `maxVol`（容量上限）、`reagents`（默认试剂列表，每项 `ReagentId` 与 `Quantity`，后者为 `FixedPoint2` 两位小数定点数）；一个实体可有多个命名溶液，因此用一组“能力组件”（`DrainableSolutionComponent`、`DrawableSolutionComponent`、`ExaminableSolutionComponent`、`FitsInDispenserComponent`、`InjectableSolutionComponent`、`RefillableSolutionComponent`）各自带字符串 `solution` 字段指明目标溶液，取代旧的 Capabilities 标志；`DrinkComponent`/`FoodComponent` 默认寻找 `drink` 等约定名称。
- **溶液示例**：`Stomach` 空溶液 `maxVol: 200`；`DrinkColaCan` 的 `drink` 溶液默认含 `ReagentId: Cola, Quantity: 20`、`maxVol: 20`（`solution-containers.md:4-21,48-64`）。

### 3.5 身体系统（Body）与器官事件中继
`core-tech/body.md:3-7` 顶部警告 BodySystem 仍处婴儿期，依赖手术的下游切换会出问题；`body.md:21-33` 说明一个实体要承载多个“各有自己行为与系统”的子实体，为此引入 `BodyComponent`/`VisualBodyComponent`，核心是**事件中继**：对 body 抛出的事件被转发给其器官，器官上的组件/系统处理；插入/移除器官也触发事件。身体由 `body_organs` 容器管理（`:29`），大部分逻辑在器官而非 BodyComponent 上。可视化由 `VisualBodyComponent` 在器官增删或标记变化时查询器官重建精灵；每个产图器官带 `VisualOrganComponent`，标记由 `VisualOrganMarkingsComponent` 自包含管理（含精灵、层级、按装备物品隐藏，`:35-45`）。以呼吸为例：`Inhale()` 取环境混合气体 → 对 body 抛事件 → 传至器官 → 器官把气体存入自己的混合气并处理 → 肺部代谢提高 `RespiratorComponent` 饱和度防窒息（`:52`）。文档指出当前最大缺口是缺少“器官关系系统”来定义结构与校验行为（`:56-58`）。

### 3.6 本章小结
本仓库能证明的是：SS14 的环境模拟采用“**每类系统一个数据驱动/实体化子系统**”而非统一元胞自动机：大气按气体网络与设备队列、电力按网络求解、化学按反应原型+溶液容器+器官代谢、身体按器官事件中继、行星地图只提供渲染层的光照/阴影。设计取向是“可解释、可言说、戏剧化准真实、避免实现细节与黑箱”。对 WorldBox-like 的迁移价值主要在范式（原型化反应、器官化模块、避免更新顺序依赖），而非具体公式。
## 4. 实体、AI 与任务系统

### 4.1 实体表示：ECS，组件只存数据、系统承载全部逻辑
- **反对深继承，采用组合**：`robust-toolbox/ecs.md:18-111` 用 Mermaid 展示 `GameObject → BaseDamageable → BaseMob → …` 继承树的两个死结（borg 既要 `BaseMob`/`BaseSilicon` 又要像机器一样拉电；想让马与 borg 可被骑乘却不想让所有 mob 继承 `BaseBuckleable`），然后给出组合方案：人类 = Damageable+Buckleable+PlayerControllable；Borg = Damageable+PlayerControllable+Buckle+PowerReceiver；咖啡机 = Damageable+PowerReceiver+SolutionContainer+SolutionProducer。
- **组件与系统的职责**：`ecs.md:134-142` 要求“移除组件里的全部逻辑，组件只作数据容器或标记（markers）”，并指出长远可全部变 struct 以提升性能 `[方向性表述]`；`ecs.md:120-122` 以 `StackComponent`/`StackSystem` 为例：直接改 `amount` 字段不够，必须走 `StackSystem.Use/Split` 来“dirty 组件以同步、设置 appearance、raise `StackCountChanged` 事件”，因此逻辑必须由系统提供。`conventions.md:362-379` 进一步规定组件数据全 public、setter 不允许逻辑、用 `[Access(typeof(System))]`/`[Friend(...)]` 约束只有配套系统可改。
- **实体本质**：`ecs.md:422-431` FAQ：“理想的实体只是一个标识符，其组件按类型存在别处（最高效的布局是每个组件类型一个数组，实体 id 是索引）”；组件相当于“带数据的 tag”。文档未断言当前 SS14 已完全 SoA `[推断：当前更可能是实体句柄 + 稀疏组件存储，源码调研需核实]`。
- **生命周期**：`ecs.md:258-268` 系统是自动创建的单例；服务端系统生命周期≈进程；客户端系统在连接服务器时创建并初始化、断开时 shutdown 并移除，因此客户端系统必须做好关闭清理。
- **依赖**：`ecs.md:270-308` 系统间用 `[Dependency]` 字段注入；`ioc.md:73-105` 说明字段注入发生在所有构造函数之后、随后调用 `IPostInjectInit.PostInject()`，并提醒“多数情况仍应有显式初始化调用，避免竞态”。

### 4.2 事件模式与扩展点
- 事件通道：定向事件优先（更高效、支持组件生命周期事件），广播事件用于无实体绑定；排序事件通过 `before`/`after` 系统类型数组定义，但走较慢路径（`ecs.md:313-331`）。
- 事件类型谱系（`ecs.md:333-403`）：不可变事件（生命周期 `ComponentAdd/Init/Startup/Shutdown/Remove` 只能由引擎产生且总是定向；信息事件）；可变事件（`CancellableEntityEventArgs`=尝试事件，`HandledEntityEventArgs`=单处理器事件，Ensuring 事件=定向先行处理+广播兜底补组件，Method Event=可带 input/output 字段但除非确有必要禁用）。文档还记录了“2021 年反方法事件革命”，说明曾经清理过对 method event 的滥用（`ecs.md:386-389`）。
- 最佳实践（`ecs.md:405-409`）：类名以 `Event` 结尾；广播事件必须带实体字段；输入参数在构造函数设置；注释注明 input/output。`conventions.md:485-511`：事件一律 struct + `[ByRefEvent]` 按 `ref` 抛出（`var ev = new MyEvent(); RaiseLocalEvent(ref ev);`），处理器名 `OnXxxEvent`，模拟内不用 C# event（会随组件增删泄漏），DoAfter 等一律用事件不用 async（“async 对模拟代码极具传染性、不可序列化、代码丑陋”）。

### 4.3 NPC 的 HTN 规划器与决策链
`space-station-14/core-tech/npcs.md` 给出了从感知/数据到行动的完整结构：
- **组成**（`:3-12`）：HTN（Hierarchical Task Network，参考 GameAIPro 第 12 章）；最短路径是：创建 compound task → 给 NPC 挂 `HTNComponent` → 指定根任务（必须为 compound）。
- **黑板**（`:14-19`）：`NPCBlackboard` 是 `Dictionary<string, object>`；规划期间对黑板的修改写入临时字典、失败可回滚（例如规划时移动了实体但发现不可行）。
- **规划算法**（`:21-30`）：把 compound task 分解到只剩有效 primitive task；用 `List<int>` 记录每个 compound task 选了哪个分支（分支遍历序列，类似 semver，越小越优）；若计划无效则回滚到上一个已分解 compound task 试下一分支，必要时递归上溯。`Plan` 方法可返回 effects，在更新期由同一操作符按需复用或丢弃。规划**时间切片**，可跨 tick，“目前不是多线程”。
- **任务结构**（`:32-47`）：compound task 有 n 个分支，每分支可有前置条件与 n 个子任务；primitive task 可有前置条件、规划期 `Plan` 方法（可失败并触发进一步分支遍历）、执行期的 operator；任务完全可复用、是单例、不存状态（状态在黑板），这样 NPC 做不了某动作（如异形不会拿枪）时只忽略该分支并尝试下一分支。
- **YAML 示例**（`:49-107`）：`htnCompound`（`id: TurretCompound`，`branches:` 下 `tasks:` 列表，首个分支是 `PickRangedTargetPrimitive` + `RangedAttackTargetPrimitive`，第二分支进入 `IdleSpinCompound`）；`htnPrimitive`（`operator: !type:PickRandomRotationOperator` + `targetKey: RotateTarget`；`RandomOperator` 用 `targetKey/minKey/maxKey`；`WaitOperator` 用 `key`；`preconditions: !type:KeyExistsPrecondition {key: IdleTime}`）。任务分支号按嵌套层级组合（如 `IdleSpinCompound` 是 `TurretCompound` 的 branch 1，其子分支为 1,0 / 1,1）。
- **更新**：多数 NPC 由 `HTNOperator` 更新；需要 NPC 间协调的复杂系统应交给专门系统+组件，便于调试（`:109-110`）。
- **局部避障——Context Steering**（`:112-120`）：围绕 NPC 取 n 个方向（写作时 12 个），每个方向维护 `Interest` 与 `Danger` 数组，`Danger` 从 `Interest` 扣除后决定最终移动方向；朝目标方向权重 1，朝障碍为负；还复用 Danger 做“避免堆叠”和近战冷却时的后撤。参考 GameAIPro2 第 18 章。
- **寻路**（`:122-143`）：请求走 `PathfindingSystem`，可异步或通过实体事件，推迟到下一个 `Update` 并**并行**运行，完成后同步派发。仅支持网格；静态实体生成等事件会把相关 chunk 标脏入队，每个脏图**串行**更新、图内脏 chunk **并行**更新，刷新间隔约 **0.45 秒**（“更新很贵”）。图更新步骤：每瓦片细分为 **4×4** 的“面包屑”迷你节点（带碰撞掩码、是否有气闸、是否可破坏等数据）→ 瓦片内相同数据的迷你节点合并为多边形（墙=1 个；带两扇风门=3 个）→ 与旧数据比对，相同则不变，不同则清空旧数据并使经过该节点的路径失效 → 互连成图。不同图/多边形间通过 Portal 连接（不一定真是传送门，如对接端口），由其他系统增删。寻路用 A* 到目标、BFS 向外扩展，按实体 `pathflags`（能否撬门等）给节点不同代价，请求时可传 flags。调试：`npc`、`showhtn`。

### 4.4 实体表（Entity Tables）：可嵌套的随机组合
- **入口与确定性**：`core-tech/entity-tables.md:8-19`：`EntityTableSystem.GetSpawns` 只接受一个 `EntityTableSelector` 和可选 `System.Random`（用于确定性）；组件 `EntityTableContainerFillComponent` 替代 `ContainerFillComponent`，`EntityTableSpawnerComponent` 替代 `RandomSpawnerComponent`（后者只有表和偏移，旧的独立列表与 chance 由嵌套 `GroupSelector` + `prob` + `weight` 表达）。
- **语法**：`entity-tables.md:21-64`：选择器需 `!type:[类名]`，唯一例外是 `EntSelector`（直接写 `id` 即可）；示例 `LockFillTable` = `AllSelector`{`ClothingMaskBreath`，`GroupSelector`{`EmergencyOxygenTankFilled`(weight 1)，`OxygenTankFilled`(weight 2)}，`ToolboxEmergencyFilled`(prob 0.5)}；内联示例 `EntityTableContainerFill` 的 `containers.entity_storage` 使用 `AllSelector` + `NestedSelector{tableId}` + `amount: !type:ConstantNumberSelector {value: 3}` / `RangeNumberSelector {range: 2, 6}`。
- **选择器一览**（`:66-146`）：所有选择器公共字段 `rolls`（执行次数）、`weight`（在 `GroupSelector` 中被选中的权重）、`prob`（0–1 概率）；`EntSelector{id, amount}`、`NoneSelector`（返回空，可配合 `GroupSelector` 调概率）、`AllSelector{children}`、`GroupSelector{children}`（按权重选一个，可嵌套当抽奖池；根为 GroupSelector 时调大 `rolls` 即多次抽）、`NestedSelector{tableId}`（引用 `entityTable` 原型，减少重复）；数值选择器 `ConstantNumberSelector{value}`、`RangeNumberSelector{range}`（双闭区间）。
- **自定义选择器**（`:194-201`）：继承 `EntityTableSelector` 重写 `GetSpawns(System.Random, IEntityManager, IPrototypeManager)`；可加 `[DataField]`，但**不能依赖注入**，需要系统时从参数中的 `IEntityManager` 取（可另建 EntitySystem 暴露选择 API）。数值选择器同理继承 `NumberSelector`。

### 4.5 其他“任务/状态机”式系统：施工图、可破坏、设备网络、节点网络
- **施工图（Construction Graph）**（`core-tech/construction.md:23-81,89-325,329-413`）：把任意复杂建造定义为状态图，节点=实体当前状态（可有 `entity` 原型、到达时按顺序执行 `IGraphAction` 列表，如 `PlaySound`、`PopupUser`、`SetAnchor`、`SnapToGrid`、`SpawnPrototype`、`SpriteChange`、`VisualizerDataInt`、`DeleteEntity` 等）；边连接节点，含 `completed` 动作、`conditions`（实现 `IEdgeCondition`：`ComponentInTile{component,hasEntity}`、`ContainerEmpty{container}`、`EntityAnchored{anchored}`、`WirePanel{open}`）、`steps`（`material`+`amount`+`store`、`tool`+`doAfter`、`component`、`prototype`、`tag`、`allTags`/`anyTags` 组合、可带 `doAfter`/`completed`/`name`/`icon`）。节点指定了不同实体原型时，旧实体被删除并在原地生成新原型，且旧实体的容器（`ConstructionComponent` 拥有的）全部转移给新实体（`:47-51,81`）。配方原型 `type: construction` 指定 `graph/startNode/targetNode/category/objectType(Structure|Item)/placementMode/conditions`（如 `LowWallInTile`、`NoWindowsInTile`）（`:329-385`）。初始建造（从菜单或 ghost 开始）会找从起始节点到目标节点的路径，此阶段**不允许 tool 步骤、不检查边条件**，completed 动作在成功时一次性执行（`:387-391`）。
- **可破坏系统**（`core-tech/destructible.md:3-76`）：实体加 `Damageable`（带 `resistances`）+ `Destructible`；`Destructible.thresholds` 列表每项有 `trigger`（实现 `IThresholdTrigger`，如 `!type:DamageTrigger {damage: 300}` 在总伤害 ≥300 触发）与 `behaviors`（实现 `IThresholdBehavior`，如 `!type:SpawnEntitiesBehavior {spawn: {Girder: {min: 1, max: 1}}}`、`!type:DoActsBehavior {acts: ["Destruction"]}`）。示例 C# 扩展：`PlaySoundBehavior` 用 `SoundSystem.Play(Filter.Pvs(pos), Sound, pos, AudioHelpers.WithVariation(0.125f))`（`:57-76`）。
- **设备网络**（`core-tech/device-network.md:5-28,31-193,195-285`）：见第 6 章字段表；事件 `BeforeBroadcastAttemptEvent`（可改 `ModifiedRecipients`，置 null 取消广播）、`BeforePacketSentEvent`（可阻止发送）、`DeviceNetworkPacketEvent(netId, address?, frequency, senderAddress, sender, NetworkPayload data)`；方法 `QueuePacket(uid, address?, data, frequency?, network?, device?)`；`NetworkPayload` 是字符串键字典，约定用 `DeviceNetworkConstants.COMMAND` 等常量。
- **节点网络**（`core-tech/node-networks.md:6-73`）：`Node`（连接点，子类如 `PipeNode` 有方向、`AdjacentNode` 连所有相邻同组节点）、`NodeContainer`（实体上的组件）、`INodeGroup`（连通分量及其行为）三者构成“连接层”；`NodeGroupID` 决定兼容性，`NodeGroupFactory`（`INodeGroupFactory.MakeNodeGroup`）按 `[NodeGroup(NodeGroupID.Pipe)]` 等属性反射映射实现；`GetReachableNodes` 控制发现，`RefreshNodeGroup` 手动刷新；同一实体内的节点不会自动互连（除非连接行为使其发生，如玩家把泵接到自己）；调试/参考实现为 `BasePumpComponent`。示例：`NodeContainer.nodes` 放两个 `!type:AdjacentNode {nodeGroupID: Apc}` 与 `{nodeGroupID: WireNet}`。

## 5. 宏观系统

> 本章说明：文档仓没有国家/文明/人口/经济等模拟的算法级文档；可证内容集中在“宏观设计治理”与少量系统提案。以下为本章 3+ 条具体发现。

### 5.1 核心设计支柱与治理原则
- `space-station-14/core-design.md:10-22` 给出 WizDen 的三条工程/产品原则：**Vanilla**（坚持 SS14 原版体验，不做空白画布，但允许为 WizDen 增加内容与平衡）、**Stability**（作为多数 fork 的上游，代码与内容应稳定可维护；自动化测试保障系统可用，明确损坏/无计划/无人维护的内容应移除）、**Mechanics Over Rules**（尽量用机制而非规则/管理员解决问题）。
- 五条玩法支柱（`core-design.md:35-86`）：Chaotic and Memorable Storytelling（混乱服务于叙事，避免玩家被逼入唯一最优解）、Be whoever/whatever you want to be（鼓励自我表达、桌面 RPG 式沉浸）、Teamwork is fun（团队玩法与跨部门互动优先于单人奖励）、An unpredictable world of Interconnected systems（玩法来自系统间涌现交互而非脚本结果，玩家可用模拟元素当拼图）、A richly detailed immersive experience（世界观自洽、不要求读设定但奖励读设定的人）以及 Surreal Dark Comedy（冷漠但不残酷的宇宙、荒诞情境被认真对待）。
- 旧原则文档 `core-design/design-principles.md:1-3` 顶部 admonish 标为 **Outdated!**（已被 core-design 取代，仅存档）：旧六原则为 Chaos（“nothing is perfect”，避免完美解与“必然混乱”）、Seriously Silly、Dynamic Environment（“机制不能依赖特定地点或回合开始后无法获得的物品”）、Intuitive and Inter-Connected Simulation（“直观比真实更重要；若完全真实却需要博士才能懂，是大问题”）、Player Interaction（不奖励纯单人且不受他人影响的机制；若涉及 NPC 尽量让真人替代）、Player Agency（避免 meta 与“假选择”）。

### 5.2 设计文档模板与提案流程
- `general-development/game-area-design-doc.md:3-31`：游戏区域设计文档是“方向性文档而非实现文档”，应写目标与边界、玩法与玩家应获得的“感觉”；新 PR 应对齐文档，维护者评审时按文档判断。模板五节：`Concept`（1–2 段摘要）、`Intended Experience`（简短高层的感受短语）、`Responsibilities`（该区域负责的游戏/机制/职责，例如是否为资源提供者）、`Desired Gameplay`（高层玩法概念，每条一句概括+1–2 段说明）、`Undesired Gameplay`（应避免的坑与方向）。
- 部门与提案目录：`src/en/space-station-14/` 下大量 `departments/*/proposals/` 与 `round-flow/proposals/`（如 `game-director.md`、`station-ecosystem.md`、`turf-war.md`、`paradox-clone.md`、`departmental-economy.md`），且 19 个提案/页面在搜索中带 Outdated/WIP 类 admonish（如 `atmos/proposals/atmos-rework.md`、`engineering/proposals/power-generation.md`、`round-flow/proposals/game-director.md`、`security/proposals/genpop-prisoners.md`）。`templates/department-design-template.md:35-38` 还保留 `Mechanic_Placeholder1/2 (Not Implemented Yet)` 占位。
- 占位与未完成：`space-station-14/round-flow.md:1-5` 与 `admin-tools.md:1-5` 仅为 Placeholder（“pending a design-doc being created by the related work-group”）。

### 5.3 发布节奏、分支模型与评审分级
- **滚动发布**（`general-development/codebase-info/releases.md:3-23`）：`master` 为开发分支，内容未定稿、可能被回滚；`stable` 为发布分支（WizDen 服务器运行、fork 应使用的上游），只直接合入 bugfix PR；`staging` 仅在发布前启用。每月（通常第四个周六的周末）发布：提前 2 天从 `master` 切出 `staging`，维护者审查即将发布的变更并可在 staging 修改/回滚，发布日与维护者例会重合（半天用于审阅发布内容），由会议决定照常发布/修改/延期；发布后 2 天内可按热修流程上线平衡/小修复。**非紧急热修需 3 名维护者签字**（`:17-19`），`master` 上的普通 PR 按常规评审合入。
- **评审分级**（`wizden-staff/maintainer/content-review-procedure.md:64-81`）：1 个批准：轻量清理、小范围 bugfix（**不触及主要热路径或关键代码路径**，括号点名 Atmospherics、Reagents、Physics、Movement、HTN 等）、小影响玩家向改动（指南书、重命名、本地化、库存填充、容器尺寸、装载项等）；2 个批准：大规模清理/重构、公开方法废弃、**系统预测化（Prediction of systems）**、关键 bugfix（触及热路径或关键路径）、以及未列出的其他情况默认 2 个批准。维护者不能自我批准只需 1 个批准的 PR；有专长的维护者可单独处理预测类 PR（`:46-60`）。
- **ACZ/内容分发与服务器治理联动**：`server-hosting-tutorial.md:198-232` 的 `[build]` 配置（`fork_id`、`version`、`engine_version`、`download_url`、`hash`）与 `build.json` 共同决定 Launcher 下载哪一版客户端与引擎；`server-http-api.md:147-156` 的标签推断（`[18+]`、`[NRP/LRP/MRP/HRP]`、`[EN]/[RU]` 自动加 tag，`no_tag_infer` 关闭）与标准 tags（`lang:`、`rp:none/low/med/high`、`region:` 等，`:89-145`）构成服务器列表筛选的宏观协议。

## 6. 关键数据模型与数据结构

### 6.1 ECS 数据模型：实体、组件、数据定义
- **实体与包装**：`EntityUid` 是唯一整数 id；`Entity<T?>` 包装“实体 id + 强类型组件（可空）”，公共 API 约定实体与 `Entity<T?>` 参数在前、方法体首行 `Resolve`（`conventions.md:407-440`）。`Resolve` 在 DEBUG 校验组件确属该实体，缺失时默认记录错误，可用 `logMissing: false` 关闭；有 2/3/4 组件重载（`conventions.md:434-440`）。
- **组件定义**：继承 `Component`、`[RegisterComponent]`、`sealed partial`；YAML 中组件名=去掉 `Component` 后缀的类名（`PlaySoundOnUseComponent` → `PlaySoundOnUse`，`adding-a-simple-bikehorn.md:160-174`）。`[NetworkedComponent]` 仅用于共享组件（否则静默破坏网络层，`prediction-guide.md:693-697`）；`[AutoGenerateComponentState]` + 字段 `[AutoNetworkedField]` 自动网络化；`fieldDeltas: true` 改字段改走 `DirtyField`（`conventions.md:587-630`）。
- **DataDefinition / DataField**（`serialization.md:52-141`）：标 `[DataDefinition]` 的类或 struct；继承/实现带 `[ImplicitDataDefinitionForInheritors]` 的类型自动成为数据定义；被带 `[MeansDataDefinition]` 的标注（如 `[Prototype]`）标记的类自动成为数据定义。必须有无参构造函数（`DataRecords` 除外）、必须 `partial`（供源码生成器 Copy）。`[DataField]` 可带可选 YAML 键名（不指定时自动 camelCase；建议不指定）；`[IncludeDataField]` 把整个 MappingDataNode 与对象合并（写入时最后序列化，已有键不覆盖）；`[AlwaysPushInheritance]`/`[NeverPushInheritance]` 控制继承，前者用于 `components` 等映射字段的条目级继承，后者用于 `abstract` 等禁止下推的字段（`serialization.md:200-205`）。`[DataField(customTypeSerializer: typeof(ConstantSerializer<DrawDepthTag>))]` 把 int 映射为具名常量；`FlagSerializer<CollisionLayer>` 把 int 位掩码映射为命名标志（`serialization.md:157-198`）。

### 6.2 核心字段表 A：DataField / 原型继承与网络属性（横切所有组件）

| 属性/字段 | 作用对象 | 语义 | 默认/取值 | 来源锚点 |
|---|---|---|---|---|
| `[DataField]` | 组件/数据定义字段或属性 | 声明可序列化字段；不写键名时用 camelCase | 无 | `serialization.md:104-133` |
| `[DataField("key")]` | 同上 | 覆盖 YAML 键名；不必要时不写 | 无 | `serialization.md:121-133` |
| `[IncludeDataField]` | 数据定义 | 以整个 MappingDataNode 读写，不是某键；写入最后且不覆盖已有键 | 无 | `serialization.md:135-141` |
| `[AlwaysPushInheritance]` | 数据字段 | 映射字段中的条目也下推继承；List/HashSet/Dictionary 合并而非覆盖 | 不可在子类删除条目 | `serialization.md:200-205`、`yaml-inheritance-guide.md:256-279` |
| `[NeverPushInheritance]` | 数据字段 | 字段值不向子原型下推（如 `abstract`） | 子类回退 C# 默认值 | `serialization.md:200-205`、`yaml-inheritance-guide.md:281-291` |
| `abstract: true` | 原型 | 不可被生成、不进 F5 菜单、被集成测试忽略 | 默认 false | `yaml-inheritance-guide.md:132-138` |
| `categories: [HideSpawnMenu]` | 原型 | 仅隐藏于生成菜单，仍可代码生成 | 默认无 | `yaml-inheritance-guide.md:167-185` |
| `parent` | 原型 | 单值或列表多父；多父时字段取“第一个在 YAML 中设置该字段的父” | 可无 | `yaml-inheritance-guide.md:116-130` |
| `[NetworkedComponent]` + `[AutoGenerateComponentState]` | 共享组件 | 自动生成 ComponentState；`(true)` 时额外 raise `AfterAutoHandleStateEvent` | 无 | `basic-networking-and-you.md:21-27`、`prediction-guide.md:593` |
| `[AutoNetworkedField]` | 共享组件字段 | 标记随 Dirty 同步的字段；`(true)` 用于需预测克隆的引用类型 | 无 | `basic-networking-and-you.md:23-27` |
| `[AutoGenerateComponentPause]` + `[AutoPausedField]` | 组件 + TimeSpan 字段 | 实体暂停/恢复时自动平移字段 | 无 | `conventions.md:640-665` |
| `TimeOffsetSerializer` | TimeSpan DataField | 相对当前游戏时间序列化；暂停时以暂停时刻为基准；映射时原型写零 | `customTypeSerializer` 传入 | `conventions.md:667-684` |
| `[ByRefEvent]` | 事件 struct | 按 ref 抛出、避免分配；处理器用 `ref T` | 无 | `conventions.md:492-500` |
| `[Access(typeof(SomeSystem))]` / `[Friend(...)]` | 组件/类型 | 限定可读写修改的类型/友元 | 无 | `conventions.md:362-379`、`conventions.md:418-420` |
| `netsync`（继承自 Component 的 datafield） | 组件 | 设为 `false` 关闭网络同步；dirty 无效 | 默认 true | `prediction-guide.md:587-590` |
| `SendOnlyToOwner` / `SessionSpecific` | 组件 | 仅发给实体所有者 / 逐会话按 `ComponentGetStateAttemptEvent` 裁剪 | 默认 false | `prediction-guide.md:532-540` |

### 6.3 核心字段表 B：`DeviceNetworkComponent`（设备网络）

来源：`space-station-14/core-tech/device-network.md:41-93`。

| 字段 | 类型（YAML/语义） | 默认 | 语义与注意点 |
|---|---|---|---|
| `deviceNetId` | 枚举 `Private|Wired|Wireless|Apc`（另有 `AtmosDevices`） | 0 (`Private`) | 子网隔离（性能/组织/防误交互）；不决定物理连接方式 |
| `receiveFrequency` | `uint?` | null | 监听频率；不监听则保持 null 以省性能（如全员服装传感器只发不收） |
| `receiveFrequencyId` | `string?`（`FrequencyPrototype`） | null | 非空则在 mapinit 用原型频率覆盖 `receiveFrequency` |
| `transmitFrequency` | `uint?` | null | 默认发送频率（发送方法的默认参数） |
| `transmitFrequencyId` | `string?` | null | 同 `receiveFrequencyId`，用于发送 |
| `address` | `string` | 首次连网自动生成 | 设备在网络中的地址；预填且冲突时重生成 |
| `customAddress` | `bool` | false | 地址是否人工指定（自定义地址不会被自动地址覆盖） |
| `prefix` | `string` | 空 | 随机地址（十六进制）前缀，如通风口 `Vnt-` |
| `receiveAll` | `bool` | false | 为 true 时接收该频率全部包（嗅探），否则只收广播或发给自己的包 |
| `autoConnect` | `bool` | true | map init 是否自动入网；被显式断开的设备应设 false |
| `sendBroadcastAttemptEvent` | `bool` | false | 广播前是否向发送者抛 `BeforeBroadcastAttemptEvent` 以过滤收件人 |

连接类型由独立组件表达：`WirelessNetworkConnection{range}`（发送/接收范围）、`ApcNetworkConnection`（同 APC 网络；文档标 danger：映射时难控制、可能未来移除）、`WiredNetworkComponent`（当前只检查同网格，未来实现）、`StationLimitedNetwork{allowNonStationPackets}`、`DeviceNetworkRequiresPower`（无电不收包）。`NetworkPayload` = `Dictionary<string, object>`，用 `DeviceNetworkConstants.COMMAND` 等约定键，收包方订阅 `DeviceNetworkPacketEvent` 并按 `args.Data.TryGetValue(...)` 分派（`device-network.md:195-379`）。

### 6.4 核心字段表 C：`PhysicsComponent` / `FixturesComponent` 与物理状态
来源：`robust-toolbox/transform/physics.md:44-82,101-117`。

| 字段/概念 | 语义 | 备注 |
|---|---|---|
| `Mass` / `InvMass` | 总质量 / 逆质量（各 fixture 之和） | 求解器内部用 InvMass 更快 |
| `Inertia` / `InvI` | 转动惯量 / 逆转动惯量 | 旋转求解用 |
| `LocalCenter` | 质心（基于所有 fixture 相对位置、无旋转假设） | `physics com` 可视化 |
| `FixedRotation` | 锁定角速度变化 | bool |
| `LinearDamping` / `AngularDamping` | 每 tick 线/角速度减少比例（0.2 表示 20%） | 与接触摩擦不同 |
| `Restitution` | 弹性（1 全弹，0 不弹），两体接触时混合 |  |
| `Friction` | 接触摩擦，两体混合；不等于俯视角的“人工瓦片摩擦” |  |
| `FixturesComponent` | 存储 fixtures（实体的子刚体/形状集合） | 非 `hard` fixture 不产生硬碰撞但仍抛碰撞事件（可做滑地） |
| `layer` / `mask` | fixture 所属碰撞层 / 碰撞掩码 | A 与 B 碰撞当且仅当 A.mask 与 B.layer 相交；层定义见 `Content.Shared/Physics/CollisionGroup.cs`（文档引用） |
| `JointsComponent` | 仅当实体有关节时存在（如 DistanceJoint） | 通过 `JointSystem` 创建 |
| `CollideOnAnchorComponent` | 锚定状态变化时开关碰撞 | 性能组件 |
| `CollisionWakeComponent` | 睡眠且无关节且在网格上时关闭碰撞 | 性能组件，针对 SS14 |
| 事件 | `MoveEvent`（坐标/局部位置变化，含父级变化）、`RotateEvent`、`EntParentChangedMessage`、`CollisionChangeEvent`、`PreventCollideEvent` | 事件不递归；`PreventCollideEvent` 只用于单实体对单个实体，组间用 layer/mask |

### 6.5 其他关键容器/结构速览
- **网格存储**（`transform/grids.md:3-5`）：瓦片图以 chunk 存储，chunk 以“左下角原点”为键放入 **hashmap**，瓦片更新只影响该 chunk，网格扩展时无需拷贝大数组（chunk 大小示例 16×16，`grids.md:10`）。
- **EntityCoordinates**（`transform/entity-coordinates.md:1-22`）：`EntityUid + X + Y`，相对父实体；无父时相对自身偏移 0；进入储物柜/椅子后相对新父（常为 (0,0)）；网格实体自身 `GetGridId()` 恒为 `GridId.Invalid`；太空实体同样 Invalid；多数方法要求显式传 `IEntityManager`/`IMapManager`，应缓存依赖（热路径 IoC 解析代价高）。
- **坐标系与单位**（`coordinate-systems.md:10-14,36-37`）：公制；1 格瓦片 = 1 m²；1 m = 32 texels（沿用 SS13 32px 瓦片）；世界为 2D 右手系（+X 东、+Y 北、+Z 朝屏幕外，绕 Z 逆时针旋转）；世界坐标相机的默认视图矩阵无旋转、缩放 0.5（2 倍放大），以客户端附着实体为中心；UI 为左手系（左上原点，+Y 向下，顺时针旋转）。投影为正交。
- **HTN 数据结构**（`npcs.md:14-47`）：`NPCBlackboard : Dictionary<string, object>`；计划路径 `List<int>`（每层 compound task 的分支选择）；任务为单例无状态（仅依赖与所需 datafields）；operator 在规划期返回 effects、执行期复用/丢弃。`NPCBlackboard` 规划时用临时字典支持回滚。
- **RSI（Robust Station Image）**（`specifications/robust-station-image.md:3-65,98-113`）：一个 `.rsi` 文件夹，含 `meta.json` 与每个 state 对应的同名 PNG。`meta.json` 字段：`version`（整数）、`size{x,y}`（裁切单元尺寸，不是 PNG 尺寸）、`states`、`license`（必填 SPDX）、`copyright`（必填）、`load`（如 `srgb` 默认 true）、`metaAtlas`（默认 true，大而罕见的 RSI 应关闭）。每个 state：`name`（仅小写字母/数字/`_-`）、`flags`（暂未使用）、`directions`（1/4/8）、`delays`（可选，按方向分组的秒数列表）。方向顺序固定：South, North, East, West, South East, South West, North East, North West；同一 state 的 PNG 内精灵按“先方向组内顺序、再方向”横向优先排列，行列尽量均匀且行优先更长。设计目标：无二进制元数据、可直接在 GitHub diff、不膨胀 git 历史、One PNG One Image。
- **ContentDB（Launcher）**（`other-projects/launcher/delta-updates-and-manifests.md:27-35`）：SQLite（WAL 模式）存 blob；`Content` 表按**内容 BLAKE2b 哈希**索引实际资源 blob（可选 ZSTD 压缩）；`ContentVersion` 表存每个已下载内容版本的完整 manifest（文件路径 → Content blob）与 manifest 哈希（可选 zip SHA-256 兼容旧模式）；`ContentEngineDependency` 表记录每个版本所需 Robust 版本与模块精确版本；同一内容版本配不同引擎版本时复制版本/manifest 并重解析模块版本。去重粒度跨版本、跨 fork。
- **列表/字典选型归纳**：`AppearanceComponent` 数据是 `Dictionary<object, object>`（键只支持 enum 或 string，推荐 enum 防冲突，`making-a-sprite-dynamic.md:20`）；`NetworkPayload` 是 `Dictionary<string, object>`；HTN 黑板是 `Dictionary<string, object>`；`EntityTable` 是递归选择器树而非平坦权重表 `[归纳]`；组件存储是“每实体一句柄 + 按类型的稀疏集合” `[推断]`。

## 7. 架构范式与解耦机制

### 7.1 范式配比与硬规则
- **ECS + 事件总线为主轴，IoC 注入服务级单例，YAML 原型承载内容**。`ecs.md:120-131` 直接说“E/C 架构不会被本代码库接受，今后只使用 ECS 架构”；组件无逻辑，系统提供行为。`ioc.md:6-19`：`IoCManager` 是静态类，依赖在启动时手动注册（`Program.cs`、`SS14UnitTest.cs`、`ClientIoC.cs`、`ClientContentIoC.cs` 等），`Register<TInterface, TImplementation>(bool overwrite = false)` 要求实现有无参构造且 `TImplementation : class, TInterface, new()`，接口只能有一个实现。
- **依赖规则**：Shared 只能依赖 Shared（`codebase-organization.md:15`）；系统内优先 `[Dependency]` 注入系统而非 `IoCManager.Resolve`（`conventions.md:446-459`）；禁止在 `EntityUid`、组件、系统上写扩展方法（`conventions.md:442-444`）；类必须 `sealed`/`abstract`/`static`/`[Virtual]`（`conventions.md:528-531`）。
- **“系统爆炸”的规避**：以事件（信息事件/尝试事件/确保事件）、可复用无状态任务（HTN）、数据选择器（EntityTable）、原型继承/partial 覆盖来表达变化，而非为每个组合新增类；若 A、B 两组件需协作，优先避免这种关系，其次新建 `ABSystem` 处理 `(A,B)` 元组（`ecs.md:433-436`）。`conventions.md:229-232` 要求用原型而非 enum 表示游戏内类型；`conventions.md:220-232` 不缓存原型（按 ID 从 `PrototypeManager` 取），原型 ID 字段用 `ProtoId<T>` 静态字段以避免 magic string。
- **内容扩展点**：`content-manifests.md:3-13` 的 `/manifest.yml` 指定 `modules`（如 `Robust.Client.WebView`）、`assemblyPrefix`、`windowIconSet`、`splashLogo`、`defaultWindowTitle`、`multiWindow`、`clientAssemblies`（限制客户端从 `/Assemblies/` 加载的程序集名单）；`robust-modules.md:1-28` 说明模块因体积巨大不随引擎捆绑，启动器选“不高于当前 Robust 版本的最新模块版本”（模块版本号与引擎版本一致）。`ioc.md:105` 字段注入也自动作用于动态实例化对象（组件、系统、`IDynamicTypeFactory` 创建者）。

### 7.2 沙箱与客户端可下载内容的信任边界
- `robust-toolbox/sandboxing.md:7-45`：客户端从服务器下载内容程序集，因此必须先校验其 IL **可验证**，再把所有引用的方法/字段成员与白名单比对；所有可能逃逸的 API 被拒绝。常见违规：泛型 `new T()` 会编译成 `Activator.CreateInstance(typeof(T))`，故禁用 `System.Activator`，改用 `IDynamicTypeFactory.CreateInstance` 或 `ISandboxHelper.CreateInstance`（校验类型定义在 content 中）；`stackalloc` 产生的 `localloc` 永远不可验证，只能不用。
- `acer` 分发：`robust-toolbox/acz.md:3-36`：ACZ 让服务器自己分发游戏文件（启动器无需额外基建直连）；Magic ACZ（开发环境直接从开发目录取资源与客户端程序集，`IStatusHost.SetMagicAczProvider()` 可替换，无 `Content.Client.zip` 时自动使用）、Hybrid ACZ（读服务器可执行文件旁的 `Content.Client.zip`）、Full Hybrid ACZ（在 Hybrid 上允许内容在启动后通过 `IStatusHost.SetFullHybridAczProvider()` 追加文件，仅当存在该 zip 时生效，两者可同时设置）；均基于 Asset Packaging（`asset-packaging.md:3-7` 仅指向 `Robust.Packaging.AssetProcessing.AssetPass` 的文档注释与“asset graph”并行处理，内容极简）。
- `content-bundles.md:3-55`：Launcher 可直接启动自包含 zip “内容包”（最初用于回放）：zip 内容挂到游戏 VFS 根；可用 `rt_content_bundle.json` 指定 `engine_version` 与 `base_build`（`fork_id/version/download_url/hash/manifest_*`）；base build 内容优先级高于 bundle，不能覆盖；为防侧载作弊，manifest 的 `clientAssemblies` 可限制只加载服务器提供的程序集，且 bundle 运行时认证被禁用，无法连需要认证的服务器。

### 7.3 版本兼容与代码规范
- `versioning-compatibility.md:5-35`：SemVer 风格 `major.minor.patch`；主版本无兼容保证，次版本不保证 ABI（可能需重编译）与网络兼容（客户端/服务器须同次版本），补丁版本一般网络与 ABI 兼容；启动器可把客户端引擎前滚到更高补丁（如为兼容新版 .NET）。
- **规范要点**（`conventions.md`）：不要复制粘贴代码、不要 magic 字符串/数字（`:19-33`）；注释解释“为什么”（含大气分压公式推导示例，`:35-101`）；人类可读文本与标识符不互用（`:103-125`，`gender.ToString()` 反例 vs `Loc.GetString($"gender-{gender}")`）；成员排列先字段/自动属性后方法（`:139-175`）；文件顶部 using、file-scoped namespace（`:181-188`）；常量与 CVar 区分（`:213-218`）；`sealed` 类、避免 lambda 变量捕获、用带 `TState` 的委托重载（`:520-585`）；`.NET` 迭代器分配注意与 struct iterator（`:520-531`）。
- **YAML 规范**（`conventions.md:702-781`）：组件列表无空行、原型之间一空行；name/description 除必要标点否则不加引号；抽象原型/父原型不指定贴图；原型块字段顺序 `type > abstract > parent > id > categories > name > suffix > description > components`；categories 用行内列表，其余用普通列表；`components:` 下 `- type` 不额外缩进；更通用/引擎组件放前面；PascalCase 用于 ID 与组件名，其余（含 prototype type 名）camelCase；禁止 `prefix.Something` 形式 ID；本地化 ID 一律 kebab-case 且尽量具体（`:783-795`）。

## 8. 性能优化、并发与 GPU

### 8.1 网络带宽与可见性
- **PVS**：`prediction-guide.md:511-518`：服务器只同步客户端附着实体周围默认 **25×25** 方格内的实体；实体离开范围会在客户端被暂停（更新循环不再运行）并移入 **nullspace**，重新进入才恢复。`basic-networking-and-you.md:312-325` 解释 PVS 基于 chunk，减少带宽并防作弊（黑客物理上收不到远处实体数据），是分块、多线程的，速度“远快于 BYOND 等价物”，足以 20 TPS 下支撑 250+ 玩家 `[自述]`。nullspace 用于无位置的抽象实体（反派目标、mind/mind role 等），玩家只对自己的 mind 实体获得 PVS 覆盖，使依赖自身 mind 的预测交互可行、但不能预测依赖他人 mind 的信息（`prediction-guide.md:520-523`）。PVS 覆盖 API：`AddSessionOverride`（单玩家始终可见，例：巫师召回）、`AddGlobalOverride`（全体始终可见，例：奇点扭曲覆盖范围）、`AddViewSubscriber`（玩家可见以某实体为中心 PVS 内实体，例：摄像头）（`:525-530`）。
- **按会话裁剪**：默认 PVS 内所有客户端会收到所有网络组件与字段完整信息，可能泄露反派身份/违禁品；`SendOnlyToOwner` 仅发给实体所有者（例 `PacifiedComponent`）；`SessionSpecific` 逐玩家触发 `ComponentGetStateAttemptEvent` 可取消（例革命者系统只让革命者与管理员知道彼此身份），但有显著事件开销，API 笨重（`prediction-guide.md:532-540`）。
- **字段增量**：`AutoGenerateComponentState(fieldDeltas: true)` + `DirtyField(uid, comp, nameof(...))` 只同步变化字段；文档经验法则：3 个以上字段且各自独立变化时使用，对多字段组件可减少 80–90% 网络流量（`conventions.md:587-630`）。
- **减少 dirty 频率**：不要在更新循环每 tick 改字段并 dirty，发送开销大；饥饿/电池等用“时间戳 + 变化率”让客户端推算（`prediction-guide.md:604`）；setter 前比较旧值再 `Dirty`（`:606-623`）；`[Access]` 限制访问确保不忘记 dirty（`:625`）。
- **连接/资源下载**：manifest 协议用 HTTP OPTIONS 协商 `X-Robust-Download-Min/Max-Protocol`（当前 **协议版本 1**），再用 POST（`application/octet-stream`）发送一串 **32 位小端、基于 0 的 manifest 索引**（不发 32 字节哈希以省带宽）；请求/响应支持 `Accept-Encoding` 的 zstd/brotli/gzip/deflate；响应体格式 `<stream header>{int32 LE flags(bit0=pre-compress ZSTD)}` 后逐个文件 `<file header>{int32 LE 原始大小；若 pre-compress 再 int32 LE 压缩大小，0 表示未压缩}` + 内容；manifest 文本格式 `Robust Content Manifest 1` + 每行“大写十六进制 BLAKE2b-256 哈希 + 空格 + 路径”，按路径 ordinally 排序、LF 换行，整个 manifest 的 BLAKE2b 哈希作为资源包唯一真值（`delta-updates-and-manifests.md:43-127`）。SS14 资源包约 **13k 文件**，manifest 压缩后仍 450+ KiB，作者设想 Merkle Tree 将小改动降到个位数 KB（`:43,145-149`）。耗时/体积：zip 用 SHA-256（兼容），其余用 BLAKE2b（快）（`:25,94-108`）。

### 8.2 物理与网格
- **物理**：RobustToolbox 物理基于 Box2D（源自 Farseer C# 移植）并修改：C# 语义、接触约束求解与流形生成**多线程**、宽相位大幅自定义（仍用 `b2DynamicTree` 结构）（`transform/physics.md:3-10`）。管线七步（`:13-20`）：① 跑所有物理控制器（玩家输入移动、俯视瓦片摩擦等外力）；② 各物理图步进：宽相位找接触（按 layer/mask、`PreventCollideEvent`、关节等过滤）；③ 剔除宽相位不再重叠的接触；④ 窄相位（`ManifoldManager`，昂贵；开始/停止重叠抛 `StartCollideEvent`/`EndCollideEvent`）；⑤ 对每个图上的清醒刚体构建“岛”（取一个清醒体，沿接触与关节尽量走遍，重复至覆盖）；⑥ 逐岛求解；⑦ 把数据写回每个刚体的 `TransformComponent` 并统一发 `MoveEvent`。按岛求解是为堆栈休眠稳定（必须整岛同时休眠，`:145-146`）。休眠由 `sleepallowed`、`angsleeptol`、`linsleeptol`（`:32-42`）控制。无 CCD（`:28-30`）。
- **网格**：chunk 存瓦片（哈希表按左下角原点），更新局部化（`grids.md:3-5`）；每个 chunk 生成 fixtures 并挂到网格刚体，瓦片更新时重生成该 chunk 全部 fixture，尽量合并到大块（16×16 全填则 1 个 fixture，同一 fixture 不跨 chunk）（`:7-14`）。分裂检测：不逐瓦片寻路，而是“chunk 内泛洪成节点”→ 仅在相邻 chunk 查邻接（同 chunk 必有同一节点）→ 对脏节点集泛洪判断连通；若剩余节点，迭代分组 → 每组建新网格（继承旧网格位置与物理数据如速度、设置瓦片、重新锚定实体、重挂非锚定实体、清空旧网格瓦片）（`:17-29`）。调试命令 `showchunkbb`、`showgridnodes`（`:31-39`）。
- **EntityCoordinates 性能建议**：多数方法要传 `IEntityManager`/`IMapManager`，因为低层方法内做 IoC 解析很贵，应缓存（`entity-coordinates.md:22`）。**物理事件不递归**（父移动而子相对静止时不发子 `MoveEvent`），是性能取舍（`physics.md:102`）。

### 8.3 渲染、光照与着色器
- **光照/FOV 管线**（`transform` 无关，`rendering/lighting-and-fov.md:11-22`）：① 生成遮挡几何；② 投影阴影与 FOV 深度；③ 画带阴影的光源进光照缓冲；④ 将 FOV 叠加到光照缓冲；⑤ 模糊光照缓冲“漏”到墙上；⑥ 正常地图渲染时采样光照缓冲；⑦ 对最终帧缓冲再应用 FOV。
- **极坐标阴影图**（`:23-39`）：对每个光源/FOV 源绘制可见遮挡几何，把距离写入 1D 阴影图（每像素一个角度）；GL3 用 2 通道浮点（深度+VSM），GLES2 用 RGBA8 模拟。原版 4 个透视投影 draw call，现在极坐标 2 个 draw call（跨 180° 的面由顶点着色器检测并生成额外几何，两趟处理环绕）；透视校正硬件对环形渲染无效，片段着色器手动做轴对齐线/射线求交；GLES2 无 `gl_FragDepth` 导致内部深度 Z 不精确但实践中可忽略。光照在遮挡面处停止（不“进入”墙），FOV 用双面剔除计算（背面剔除版用于遮罩光照缓冲，正面剔除版用于最终 FOV 覆盖主画面以便能看到墙上但看不到墙后）；灵感来自 Godot 的 3D 深度投影做 2D 阴影。
- **VSM 与软阴影**（`:41-57`）：部分使用 VSM（光源与光照 FOV）以解决阴影锯齿/偏置/acne，而非软阴影；作者试过 VSM 软阴影但“阴影在拐角处疯狂裁剪”放弃；软阴影做法：沿垂直光源轴取 **7 个**等距采样点，取最近遮挡距离，再按距离调整高斯权重（越近中心权重越高）；最终 FOV 不用 VSM（用常规偏置深度比较）以免 VSM 从墙后严重渗漏。
- **光照帧缓冲与墙漏光**（`:59-97`）：所有光源先画到离屏浮点 HDR 帧缓冲（分辨率可随画质降低以减轻低端 GPU 负载），应用阴影、光遮罩与近似指数衰减函数；FOV 叠加到光照缓冲，使看不见区域的光“不存在”；墙漏光通过多轮高斯模糊只作用于有遮挡的空间（FOV 先应用所以墙另一侧的隧道保持黑暗）；APC 灯等直接忽略光照缓冲以“跳出来”；最终 FOV 用正面剔除版遮住残余漏光与无视光照机械，但陡角仍可能从墙背渗出，软 FOV 未实现。性能自评“GPU/CPU 都算便宜，最大开销可能是墙漏光的高斯模糊”；未来方向：多光源同 draw call、逐光源自定义遮挡几何（CPU 生成更好看但更贵）。
- **Shader 与 SWSL**（`rendering/shaders.md:6-110,181-197`）：shader 是 YAML 原型（`Resources/Prototypes/Shaders`）：`type: shader`、`id`、`kind: canvas|source`；canvas 类似 Godot `CanvasItemMaterial`（`blend_mode: mix|add|subtract|multiply|premultiplied_alpha`；`light_mode: normal|unshaded|light_only`）；source 用 SWSL（基于 Godot 着色语言，必须给 `float/vec3` 等加 `highp|lowp` 精度限定，避开保留字），只写 `fragment()`；可用变量 `FRAGCOORD`、`COLOR`、`lightMap`、`modulate`、`SCREEN_PIXEL_SIZE`、`TIME`（`projectionMatrix/viewMatrix/UV/Pos/TEXTURE` 仍是 TODO）。支持 stencil 参数（`ref/op/func/readMask/writeMask`，默认 `Keep`/`Always`/全 1）。Overlay（C# 继承 `Overlay`）加载 shader 原型并画全屏（如 `BlindOverlay` 用 `GreyscaleFullscreen` + `CircleMask`，`RequestScreenTexture = true`、`Space = OverlaySpace.WorldSpace`，`Draw` 中用 `handle.DrawRect(viewport, Color.White)`，注意用 `WorldBounds` 而非未调旋转的 `WorldAABB`）；用 `_overlayMan.AddOverlay` 注册。调试：`--cvar display.compat=true` 兼容模式必须测；`/rldshader` 热重载；编译错误会 dump `error.glsl` 可喂给 glslang。
- **渲染与显示**：`SpriteComponent` 用多层（列表顺序即绘制顺序，后者在上），每层可设 `texture/sprite/state/shader/scale/rotation/visible`；主原型可设 `sprite/state/texture`（主 `sprite` 为未指定层的回退）、`scale/rotation/offset/drawdepth/color/directional/visible`；`drawdepth` 映射 `DrawDepth` 枚举，高者恒在低者上；`directional` 为 true 时精灵随东/南/西/北切换 RSI 方向（子弹等顶部旋转精灵设为 false）（`rendering/sprites-and-icons.md:27-64`）。`IconComponent` 用于生成菜单等，`texture` 与 `sprite+state` 互斥（`:15-25`）。

### 8.4 服务器/工具链层面的性能与可观测性
- **.NET 运行与测试**：`debugging-tools.md:57-74` 推荐集成测试开启 server GC（Rider 设 `COMPlus_gcServer=1`，`dotnet test -e COMPlus_gcServer=1`），作者称可把集成测试时间“减半”。`server-hosting-tutorial.md:171-185` 推荐生产环境启用完整动态 PGO：`DOTNET_TieredPGO=1`、`DOTNET_TC_QuickJitForLoops=1`、`DOTNET_ReadyToRun=0`；“大幅提升性能，代价启动略慢”；AVX 开关 `ROBUST_NUMERICS_AVX=true` 在合适 CPU 上提升（尤其大气）性能、否则可能更慢。
- **数据库**：默认 SQLite（`database.sqlite_dbpath = "preferences.db"`，路径相对服务器数据目录而非磁盘路径），支持 PostgreSQL（`database.engine = "postgres"` 等），启动时自动迁移（`server-hosting-tutorial.md:242-267`）。
- **可观测性**：Prometheus 指标 `[metrics] enabled=true host port 44880`，可被 1s 间隔抓取（`server-hosting-tutorial.md:269-295`）；直接向 Loki 推结构化日志（`[loki] enabled/address/name/username/password`，无需 Promtail，`:297-316`）；WizDen Grafana 面板文档 `community/infrastructure-reference/grafana-dashboards.md`（5,515 行，本报告未读）；`server-http-api.md:3-6` HTTP API 默认与游戏 UDP 共用端口，可由 `status.*` CVar 修改。
- **回放**：服务器可自动把每回合录成单个 zip 回放，`replay.auto_record=true`；`replay.max_compressed_size` 默认 **256 MB**（超限自动停录）；`replay.directory` 默认 `replays/`；`replay.auto_record_name` 默认 `{year}_{month}_{day}-{hour}_{minute}-round_{round}.zip`；`replay.auto_record_temp_dir` 可先写临时目录、回合结束再移动（WizDen 写 NFS 临时目录，再由 systemd path unit + Python 脚本移到只读永久目录，避免直播中可下载，`server-replay-recording.md:13-65`）。回放依赖完整 build 配置/CDN，否则旧回放无法下载对应客户端而失效（`:7-9`）。
- **Toolshed**：`ToolshedEnvironment` 创建极昂贵，应按系统缓存，少用默认环境；官方建议不要滥用反射访问 internal/private 命令（`toolshed/environments.md:4-7`）。

### 8.5 并发与线程证据汇总表

| 场景 | 并行方式 | 证据锚点 |
|---|---|---|
| 物理接触约束求解 / 流形生成 | 内部多线程 | `transform/physics.md:7` |
| PVS | 分块、多线程；“20 TPS >250 玩家” `[自述]` | `basic-networking-and-you.md:318-323` |
| 寻路请求 | 延迟到下一 Update，并行执行；完成后同步派发 | `space-station-14/core-tech/npcs.md:122-125` |
| 网格图更新 | 脏图之间串行；图内 chunk 并行；周期约 0.45s | `npcs.md:128-131` |
| HTN 规划 | 时间切片；当前非多线程 | `npcs.md:30` |
| 网格分裂 | 节点级泛洪，非逐瓦片寻路 | `transform/grids.md:20` |
| 资源打包 | “asset graph”并行处理（细节仅指向代码注释） | `robust-toolbox/asset-packaging.md:5-7` |
| 类型序列化器线程注意 | 静态 `IoCManager.Resolve` 不可用（可能无 IoC 上下文线程） | `robust-toolbox/serialization.md:215` |
| 集成测试 | 复用服务端/客户端池，并行跑测试 | `ss14-by-example/your-first-integration-test.md:168-170,194-198` |
## 9. 存档、序列化、数据驱动与 Mod

### 9.1 序列化管理器 API 与语义
- **API 面**（`robust-toolbox/serialization.md:2-50`）：`SerializationManager` 除 Composition 外每个 API 都有泛型与装箱版本，并对 TypeInterface 提供“传入实例”与“按类型取实例”两种重载。公共参数：`notNullableOverride`（因 C#/CIL 泛型引用类型无法判断可空标注；设为 true 表示不返回 null，现由分析器强制检查）、`SerializationContext`、`skipHook`（跳过 `ISerializationHook` 实现；计划废弃，Write/Validate/Composition 无此参数，`:6-21`）。
- **Read/Write/Validate/Copy/Composition**：Read 需类型与 DataNode，可选 `instanceProvider` 复用实例（绝不可返回 null，debug 会抛异常）；Write 可传 `alwaysWrite` 强制写出等于默认值的字段，否则省略默认值；Validate 返回 `ValidationNode`；Copy 分 `CopyTo`（失败时用 `CreateCopy` 覆盖目标）与 `CreateCopy`；Composition 依据类型定义合并 DataNode，目前可定制点有限（`:22-50`）。文档明确 `DataRecords` 一节仍是 TODO（`:207-209`）。
- **类型序列化器**：实现一个或多个类型序列化器接口即可，需要时指定期望节点类型；希望全局默认使用可标 `[TypeSerializer]`，否则作为 `[DataField(customTypeSerializer: ...)]` 传入；`ConstantSerializer<TTag>` 与 `FlagSerializer<TTag>` 处理具名常量/标志（`serialization.md:143-198,211-215`）。`SerializationContext` 通过实现 `ISerializationContext` 提供，用于注册类型序列化器，当前用于地图加载的 `MapContext`（`:217-220`）。

### 9.2 存档与时间一致性
- 运行时被其他系统修改的 `DataField TimeSpan`（计时器、冷却）**必须**用 `[AutoGenerateComponentPause]` + `[AutoPausedField]`，使实体暂停/恢复时字段自动平移（`conventions.md:640-665`）；表示绝对时间而非时长的字段必须用 `TimeOffsetSerializer`，其行为：按当前游戏时间偏移序列化/反序列化；暂停时以暂停时刻为基准；阻止映射时把时间偏移写进地图（原型总是序列化为零）（`conventions.md:667-684`）。
- 与预测的耦合：把绝对时间戳可预测地网络化，客户端回滚/重放时同一字段被 `Dirty` 重置回旧值并重新模拟，从而不 mispredict（`prediction-guide.md:444-505`）。
- 网络/序列化约束：`EntityUid` 不再 `NetSerializable`（尝试序列化抛异常），需 `GetNetEntity/TryGetEntity/EnsureEntity<T>` 转换；`NetEntity` 不序列化到 YAML，不应长期存储在组件里；迁移期可同时存 `EntityUid`（标 `[NonSerialized]`）与 `NetEntity`（`net-entities.md:18-42`）。自动网络化 `EntityUid` 字段引用已删除实体会报错（已知问题，`:572-585`）。

### 9.3 原型继承、部分原型与 Mod 兼容
- **继承规则**（`yaml-inheritance-guide.md:116-130`）：① 单父或多父；② 未在 YAML 设置的字段取 C# 默认值；③ 多父时组件与其字段分别继承；④ 字段取“第一个在 YAML 中设置了该字段的父”；⑤ 子原型重设字段可覆盖；⑥ 被覆盖时**整个值被重新赋值**，List/HashSet/Dictionary 不合并而替换（除非字段带 `AlwaysPushInheritance`，`:256-279`，代价是无法删除条目）；⑦ **不能删除继承来的组件**，需另建无该组件的抽象父。文档点名常见错误：tag 列表常被遗漏——子原型重写 `tags` 时要列出全部继承 tag（`:125-130`）。
- **可继承自定义原型**（`yaml-inheritance-guide.md:187-239`）：实现 `IInheritingPrototype`，提供 `[ParentDataField(typeof(AbstractPrototypeIdArraySerializer<T>))] string[]? Parents`、`[NeverPushInheritance][AbstractDataField] bool Abstract`，并标 `[Prototype]`、`[IdDataField]`。
- **部分原型（Partial Prototypes）**（`partial-prototypes.md:13-21,59-120,131-207,209-251,253-290,300-316`）：在 `/Resources/PartialPrototypes/partialPrototypes.yml` 按顺序列出目录/文件（fork of fork 依序应用，支持 `IPrototypeManager.PartialFile/PartialDirectory(index)`，index 小者先应用）。节点规则：Mapping 默认加/改键，`key: !Remove` 删键，`key: !Remove 1` 值匹配才删，`dict: !Clear` 清空后加；Sequence 默认追加，`!Index:0`/`!Index:-1` 插入，`!CombineIndex:0` 合并索引项（不推荐依赖索引，上游排序变动即坏）；值与序列混合按序列处理（主要用于 `parent`，建议统一写成列表并酌情 `!Clear`）。特例：实体的 `components` 内部按字典处理，可用 `- !Remove type: MyComponent` 删除、`- type: MyComponent` 追加、给字段则合并修改。标签：`!PartialOnly`（若不存在原始非 partial 原型则不创建该原型，且不受 `partialNoOriginalError` 影响）、`!Partial:0`（目录外也当 partial）、`!Clear`、`!Remove`、`!Index:0`、`!CombineIndex:0`、`!PartialModified`（引擎内部，禁止手写）。支持任意原型类型、YAML 热重载、原型变体 `!type:CreateVariants`、fork of fork；**不能删除整个原型**（可用 abstract 批量隐藏）；若 `parent` 未 `!Clear` 导致同一父出现两次可能“卡在加载”。
- **动态加载/Mod 边界**：`manifest.yml` 的 `modules`/`clientAssemblies`（`content-manifests.md:5-13`）；Robust 模块按“≤引擎版本的最新模块版本”匹配（`robust-modules.md:26-28`）；客户端内容下载+沙箱（`sandboxing.md:9`）；`clientAssemblies` 防止 ContentBundle 侧载额外程序集（`content-bundles.md:47-51`）。

### 9.4 内容分发与版本化（Launcher/服务器）
- `/info` 返回 `connect_addrees`（原文如此拼写，udp URI；缺省用 status 同端口）、`auth.mode`（Optional/Required/Disabled）+ `auth.public_key`（libsodium sealed box）、`build`、`desc`、`links`（图标名 discord/forum/github/web/wiki）、`privacy_policy{link,identifier,version}`（`server-http-api.md:34-61,80-87`）。`/status` 返回 `name/players/soft_max_players/tags`（`:19-28`）。Watchdog API 需 `WatchdogToken` 请求头匹配 `watchdog.token` CVar；`POST /shutdown` 立即优雅关闭，`POST /update` 通知有更新并尽快（对 SS14 为当前回合结束后）重启（`:68-78`）。
- Launcher 内容模式：zip-based（旧模型，无增量，校验 SHA-256）与 manifest-based（按 BLAKE2b 哈希增量下载，当前协议 v1）；manifest 哈希是资源包唯一身份；ContentDB 按 blob 去重跨版本/跨 fork（`delta-updates-and-manifests.md:9-43,94-137`）。隐私政策首次连接弹窗：拒绝则中止且只发生过一次 `GET /info`；接受后按 identifier+version 存 Launcher 数据库，版本号变化会再次提示（`server-hosting-tutorial.md:318-359`）。
- **配置系统**：TOML 配置文件（服务器默认 `server_config.toml` 同目录，客户端 `client_config.toml` 在用户数据目录）；CVar 即配置变量，可来自配置文件、`cvar` 命令运行时修改（并非全部支持热改）、`--cvar foo.bar=123` 启动参数（覆盖配置文件）、`ROBUST_CVARS` 环境变量（分号分隔）、`ROBUST_CVAR_` 前缀环境变量（`__` 替换为 `.`）；`net.port` 对应 `[net] port`（`tips/config-file-reference.md:4-36`）。

## 10. 表现层与交互/网络

### 10.1 表现与模拟解耦：Appearance + Visualizer
- 动机（`making-a-sprite-dynamic.md:5-20`）：与其把整个 `SpriteComponent` 状态发给每个客户端，不如服务端只发“外观数据”（是否打开/锁定/有电、溶液颜色等），由客户端 `VisualizerSystem` 重建外观；收益是带宽更低、把可视化工作卸载给客户端、解耦视觉与逻辑，并“为将来的截图/回放留路”。
- 数据面：`AppearanceComponent` + `AppearanceSystem.SetData(ent, Key, Value, appearanceComp)`（服务端）/`TryGetData(Key, out value)`（客户端），内部 `Dictionary<object, object>`，键只支持 enum 或 string，推荐 enum 防碰撞（`making-a-sprite-dynamic.md:20,24-37`）。
- 逻辑面：客户端系统继承 `VisualizerSystem<T>`，重写 `OnAppearanceChange(Entity<T>, ref AppearanceChangeEvent args)`，用 `args.Component.TryGetData` 取数据并修改 `SpriteComponent` 的层（`LayerSetState`/`LayerSetVisible` 等），`args.Sprite` 可直接用（`making-a-sprite-dynamic.md:41-68`；迁移版签名见 `porting-appearance-visualizers.md:117-166`）。服务端对应 `ItemCabinetSystem.UpdateAppearance` 在状态变化时 `SetData`。
- 通用化：`GenericVisualizer` 用 YAML 映射“外观键 → 精灵层键 → 值(ToString 结果，如 True/False/Off) → 层数据(sprite/state/texture/shader/scale/rotation/offset/visible/color)”替代手写 visualizer；`GenericVisualizerSystem` 取代旧 `GenericEnumVisualizer`，仅需动画或复杂逻辑时才自定义（`making-a-sprite-dynamic.md:70-92`、`porting-appearance-visualizers.md:208-230`）。
- 旧 `AppearanceVisualizer` 迁移步骤（`porting-appearance-visualizers.md:38-206`）：① 数据拆到新组件、逻辑拆到新系统；② ECS 化组件（私有字段改 public、去属性、改命名、必要时加 datafield、把 `VisualLayers` 枚举移入组件类）；③ ECS 化逻辑（`OnChangeData` → `OnAppearanceChange`，`InitializeEntity` → `ComponentInit` 处理器，依赖改注入，`IEntityManager` 解析改代理或 `EntitySystem.EntityManager`，`TryGet` `SpriteComponent` 改 `args.Sprite`）；④ 更新 YAML（**保留 `- type: Appearance`**，把原 `visuals:` 块反缩进改为新组件，示例见 `:187-204`）并把仅客户端组件名加入 `Content.Server/Entry/IgnoredComponents.cs` 列表（`:170-183`，否则服务器反序列化 YAML 时报未知组件）。

### 10.2 UI 体系：XAML、Control 树、Sheetlet 与 BUI
- **引擎 UI**（`robust-toolbox/user-interface.md:11-50,68-76,245-381,391-499`）：游戏 UI 由大量 `Control` 组成树；布局用 `BoxContainer` 等容器，每个控件有 `DesiredSize`（内容决定的最小尺寸）、父容器“安排/给予空间”，控件用 `HorizontalAlignment`/`VerticalAlignment`（默认 `Stretch`，可 `Center/Left/Top/Right/Bottom`）与 `HorizontalExpand`/`VerticalExpand`；文档吐槽后者“如果 UI 系统更成熟本不该存在”，提醒不要不懂就用。XAML 本质是把 .NET 对象写成 XML（`<Button />` 即 `new Button()`；命名空间 URI `https://spacestation14.io` 等）；XAML 编译为 IL 运行期高效构造；`FooControl.xaml` + `FooControl.xaml.cs`，构造函数 `RobustXamlLoader.Load(this)`，代码隐藏需 `partial` + `[GenerateTypedNameReferences]`，或用 `x:Class` 指定。`UIController` 由 `UserInterfaceManager` 自动实例化为单例；IoC 服务/控制器用 `[Dependency]`，**实体系统用 `[UISystemDependency]`**（`user-interface.md:391-411`）；示例 `ActionUIController : UIController, IOnSystemChanged<ActionsSystem>, IOnStateEntered<GameplayState>`；提供 `IOnStateChanged<T>`/`IOnSystemChanged<T>` 回调（`:491-499`）。
- **SS14 UI 规范**（`ss14-by-example/ui-and-you.md`）：优先 `FancyWindow` 而非 `DefaultWindow`（`:22-36`，stylesheets：`Nanotrasen` 默认玩家向，`System` 管理/沙盒向“currently not implemented”）；`StyleClass` 静态类集中管理样式类名（`:37-64`）；样式规则由 selector（`Type`、`StyleClasses` 必须全含、`StyleIdentifier`、`PseudoClasses`、`.ParentOf(...)`）与属性构成，越具体优先级越高（`:116-146`）；辅助 API `StylesheetHelpers` 的 `E<T>().Class(...).Prop(...)`（`:151-191`）。**Sheetlet 体系**（`:82-114,264-390`）：样式表由多个 `[CommonSheetlet]` 小片聚合，取代曾 1600 行、让 IDE 语法高亮崩溃的 `StyleNano.cs`；分通用 Sheetlet（`Content.Client/Stylesheets/Sheetlets`，用 `.Class` 选择、`GetTextureOr` 并给回退根、不硬编码类/资源）与特定 Sheetlet（与 XAML 同目录，偏好 `.Identifier`，可较宽松硬编码）；`ISheetletConfig` 通过泛型约束 `where T : PalettedStylesheet, ICheckboxConfig` 复用配置并作为依赖检查（不满足会记录 error）；颜色用 `ColorPalette`（`Primary/Secondary/Positive/Negative/Highlight`；按亮度层级 `+0 Text/Base`、`-1 TextDark/Element`、`-2 BackgroundLight/PressedElement`、`-3 Background`、`-4 BackgroundDark/DisabledElement`，方法名表达意图而非数组下标，`:200-232`）；新样式用 OKLAB/OKLCH 感知均匀色彩空间（`:394-416`）。UI 代码组织（`:437-461`）：`Content.Server/MyThing/Systems`、`Content.Shared/MyThing/{Components,Systems,SharedMyThing.cs}`、`Content.Client/MyThing/{Ui,Systems}`，消息/UI 状态定义在 Shared。`ui-survival-guide.md:3` 标有 outdated，但仍提供了 `FancyWindow` 替换片段与旧 `StyleNano`（1318 行）的阅读指引（`:12-98`）。
- **BUI 与预测**（`ui-and-you.md:463-524`、`prediction-guide.md:592-599`）：首选把 BUI 状态迁到组件状态，客户端系统在 `AfterAutoHandleStateEvent` 里 `TryGetOpenUi<...>` 后 `Reload()`（示例 `JukeboxSystem`）；按钮消息用 `SendPredictedMessage` 取代 `SendMessage`；共享代码尽量 `TryOpenUi`；优先收 `EntityUid` 而非 `ICommonSession` 以便未来 NPC 也能交互；控件应在 `EnteredTree`/`ExitedTree` 中生成/删除实体控件而非 `Dispose`；新控件需处理原型热重载与组件消失；`ui-and-you.md:420-425,465-470` 明言 “Writing C# for UI”与 “Bound User Interfaces” 两节仍是 TODO/引用 Discord 笔记。

### 10.3 网络事件、连接与安全
- 本地事件 `RaiseLocalEvent/SubscribeLocalEvent` 仅限本端；网络事件 `RaiseNetworkEvent/SubscribeNetworkEvent` 只走网络、无法定向实体，服务器处理客户端事件时**必须校验权限并转义文本**（AHelp/Bwoink 示例：校验发送者是该 ticket 用户或管理员，`FormattedMessage.EscapeText` 转义，再把同一条消息转发给所有在线管理员与相关玩家，`basic-networking-and-you.md:140-310`）；低层 `NetMessage` 仅在明确知道做什么时使用（网络事件底层也是它，`:148`）。网络事件结构体需 `[Serializable, NetSerializable]`（示例 `BwoinkTextMessage` 与 `AmbientSoundComponentState`，`:52-63,156-179`）；`ref ComponentGetState`/`ref ComponentHandleState` 的 `ref` 不可省（值类型按引用传递，`basic-networking-and-you.md:90,113`）。
- 连接握手见 2.3 节；`content-manifests.md`/`server-http-api.md` 见 9.4；认证见 `oauth.md`（未精读）。

### 10.4 预测（Prediction）体系与限制
- **机制**（`prediction-guide.md:15-25`）：无预测时输入先到服务器，客户端只看到延迟后的结果；有预测时客户端按本地输入立即模拟，服务器持有权威状态；收到服务器状态时由于延迟它属于过去 tick，客户端需**回卷到该 tick → 应用服务器状态 → 重放本地输入 → 重新模拟到当前 tick**，纠正预测分歧（例如“别人已杀死你，你的交互应取消”）；为省流量服务器通常只发每 tick 的差异；客户端只能预测自己输入及其结果。
- **改造清单**（`:27-38`）：把相关组件/系统从 `Content.Server` 移到 `Content.Shared`；给组件加 `NetworkedComponent`、`AutoGenerateComponentState`，给需要变化且客户端必需的字段加 `AutoNetworkedField`（原型中永不变化的值不必网络化）；系统要么是 Shared 中单个非抽象系统，要么 Shared 抽象系统 + Server/Client 各一个子类（**客户端子类哪怕是空的也要存在**，否则不预测）；依赖必须已可预测；每次改字段都要 `Dirty`；大组件或变化频率差异大时用字段增量 `DirtyField`；使用预测 API：`PopupPredicted`/`PopupClient`、`PlayPredicted`、`PredictedSpawnAtPosition`/`PredictedSpawnAttachedTo`、`PredictedDeleteEntity` 等；随机要可预测；在游戏中测试。
- **预测 API 限制**（`:292-306,310-321`）：`PopupPredicted`/`PlayPredicted` 必须传入预测该交互的 `user`；不能在 `Update` 循环中预测弹窗/音效（没有单一用户）；不能在 `EntInsertedIntoContainerMessage` 等容器事件中预测（事件不提供触发用户）；服务端也不能以非预测方式调用共享预测代码（否则服务端认为用户已预测而不显示/播放）。预测生成（`PredictedSpawnAtPosition/AttachedTo`）目前不与服务端状态和解：客户端临时实体不能交互、动画在替换时会重置（待引擎 “Entity spawn prediction v2”）；预测删除（`PredictedDeleteEntity/Queue`）先把客户端实体移入 nullspace 假隐藏，再等服务端真实删除并同步（否则报 `[ERRO] Predicting the deletion of a networked entity`）。
- **守卫与陷阱**（`:323-387,542-570,572-585,633-636,672-697`）：`IGameTiming.IsFirstTimePredicted` 首次执行 true、后续重放 false、服务端恒 true，仅用于视听/UI 防重复，文档明言“整个代码库在滥用它来掩盖 mispredict，不要信任现有代码”；`ApplyingState` 在客户端回卷应用服务端状态时为 true，用于跳过会被同状态再次同步的逻辑（因为容器/装备/伤害/溶液事件会在状态应用时在客户端触发，`EntInsertedIntoContainerMessage`、`GotEquippedHandEvent`、`SolutionChangedEvent` 等是常见受害者，`GlueSystem` 示例用 `if (_timing.ApplyingState) return;`）；`IRobustCloneable`：未实现时引用类型字段回卷只改引用不深拷贝，导致 mispredict 甚至严重图形故障（`Solution` 实现了它）；预测随机用 `SharedRandomExtensions.PredictedProb/PredictedRandom(_timing, GetNetEntity(uid))`（实体 `NetEntity` id + 当前 tick 播种，同 tick 复用实例），否则客户端每 tick 随机结果不同，且可能被卡时机的作弊者利用；`WeakEntityReference` 缺失导致自动网络化 `EntityUid` 字段指向已删除实体时服务端每天产生 >20000 条报错（需手动置 null + 标记组件 + 样板代码，待引擎弱引用/关系系统）；`[NetworkedComponent]` 误加在非共享组件上会“静默破坏其他组件网络化”；共享预测循环中 `ResolveSolution` 缓存溶液实体在离开 PVS 时触发 debug assert，需在 `EntRemovedFromContainerMessage` 中清空缓存（`UdderSystem` 示例）。
- **预测调试**（`:40-50`）：两开客户端窗口、`sudo cvar net.fakelagmin 0.5` 加大假延迟、`quickinspect` 同时打开服务端/客户端 ViewVariables 并右键刷新开启自动刷新对比字段；若客户端立即变化而服务端稍后一致则正常，若客户端跳变或自行纠正则 mispredict。预测代码在客户端会执行 10+ 次是正常回放。

### 10.5 调试工具与可观测交互
- **快捷键与面板**（`general-development/tips/debugging-tools.md:3-9`）：`~` 调试控制台、`F3` 调试叠加（网络/渲染/实体信息）、`F5` 实体生成、`F6` 瓦片生成、`B` 沙盒、`Shift+F4` 隐藏 UI。
- **View Variables**（`:11-24`）：`vv <path>`、`vv <IoC 接口>`、`vv S<IoC>` 服务端 IoC、`vv CE<System>`/`vv SE<System>` 客户端/服务端系统、`vv <EntityUid>` 同时开客户端与服务端、`vv guihover`；亦可用 `vvread/vvwrite/vvinvoke`。
- **devwindow 与 YAML Linter**（`:26-37`）：`devwindow` 提供第二调试控制台与 UI 树视图；`dotnet run --project Content.YAMLLinter` 尝试反序列化并校验每个 `.yml` 原型与字段（对 typo 与隐蔽继承问题尤其有用）。
- **集成测试**（`:39-55`、`ss14-by-example/your-first-integration-test.md`）：`Content.IntegrationTests` 是短时迷你模拟，PR 自动运行；`dotnet test --filter` 单跑；建议 server GC；与 `Content.Tests`（单元测试）区分。教程给出：继承 `InteractionTest`（提供玩家 mob、单手、辅助方法），`private static readonly EntProtoId _humanPrototype = "MobHuman";`，`await SpawnTarget(_humanPrototype)`，`var comp = Comp<InteractionPopupComponent>(urist)`，`Assert.That(comp.LastInteractTime, Is.Default)` → `await Interact()` → `Assert.That(..., !Is.EqualTo(previous))`（`:89-161`）。底层 `PoolManager` 静态管理服务端/客户端模拟对，`TestPair` 提供 Client/Server 实例、CVar 设置、依赖解析与地图管理；测试后 `TestPair` 删除测试地图与实体，但 nullspace 实体需手动跟踪删除（`GameTest.SSpawn`），大规模回合变更可设 `PoolSettings { Dirty = true }` 让池丢弃重建（`:166-201`）。
- **C# 交互脚本**（`debugging-tools.md:76-84`）：`csi`（客户端）/`scsi`（服务端）是游戏内 C# Interactive REPL，`watch` 逐帧显示命令列表输出；发布客户端禁用（体积与安全），服务端需 host 权限；默认全局在 `IScriptGlobals`（客户端有 `vv`，有 `res<T>()` 等）。锁死案例正是 `scsi` 里 `while (true) { }` 卡住主循环（`debugging-server-lockups.md:15-17`）。
- **常用控制台命令**（`debugging-tools.md:99-127`）：`sudo`（以服务端控制台执行，需 `+HOST`）、`exec <file>`（执行用户数据目录脚本，如 `lobby` 脚本 `sudo cvar game.lobbyenabled 1` + `restartroundnow`）、`guidump`、`showrays`、`showbb`、`physics shapes`、`dumpentities`、`debugai`（头顶提示 thinking/pathfinder）、`pathfinder`（图/路线/节点，JPS 用）、`togglelight`、`net_graph 1/0`、`tp`、`aghost`、`restartroundnow`/`restartround`/`restart`、`launchauth`、`deadmin`。
- **Toolshed 详解**（`robust-toolbox/toolshed.md`）：是管道 shell（`|` 可省略），子命令冒号分组（`comp:get/has/add/rm/ensure`）；`help` 从 C# 方法签名生成用法（管道输入类型、参数名、输出类型；可选参数用 `[]`、可变参数用 `...`），`explain` 只对合法命令展示具体实现类型；常量 `i/f/b/s/ent/fpi/dpi`；数学与位运算（`|` 被管道占用故按位或用 `bitor`）；序列工具 `count/to/iota/rep/append/join/first/take/select`；终结符 `;` 丢弃管道值以串联不兼容命令；错误会打印带 `^^^^` 定位与“接受的类型”列表的提示（`:29-25,91-222`）。
- **Toolshed 开发面**（`toolshed/development.md`）：命令类继承 `ToolshedCommand`、类名以 `Command` 结尾、标 `[ToolshedCommand]`、实现方法标 `[CommandImplementation]`（方法名无关；命令名默认由类名去 `Command` 得，可 `[ToolshedCommand(Name="foo")]`；`snake_case` 项目配置下避免连续大写缩写如 `GetNPCCommand`，宜 `GetNpcCommand`，`:8-30`）；返回值即输出，参数按 `TypeParser<T>` 解析并生成补全提示（`[PipedArgument]` 表示管道输入，`[CommandInverted]` 支持 `not` 前缀，`IInvocationContext` 提供 `ReadVar/WriteVar/WriteLine/WriteMarkup/WriteError`，`:32-134`）；命令类支持 `[Dependency]` 注入系统/管理器，基类已提供 `ToolshedManager`、`ILocalizationManager`、`IEntityManager` 与常用代理；同名命令+相同管道输入类型必须唯一，多实现需不同管道类型或用子命令 `[CommandImplementation("ent")]`（一旦有命名实现则所有实现都要命名），`:145-211`；泛型可用 `[TakesPipedTypeAsGeneric]` 从管道值推断 `T`（包括从 `IEnumerable<T>` 提取；复杂嵌套泛型可能失败），也可重写 `TypeParameterParsers` 显式声明类型参数（类级属性，所有实现需同数量类型参数，自动推断的类型参数须放最后），`:213-287`；自动转换：期望 `IEnumerable<T>` 可接收单个 `T`（包成单元素列表），实现 `IAsType<T>` 的类型可隐式转换（如 `Entity<T>` → `EntityUid`），`:289-293`；自定义解析器继承 `CustomTypeParser<T>`，`:295-333`；SS14 权限：所有命令必须声明权限并由集成测试 `AdminTest.AllCommandsHavePermissions` 检查，引擎命令权限在 `/Resources/toolshedEngineCommandPerms.yml`，内容命令用 `AnyCommandAttribute`/`AdminCommandAttribute`，权限不能按子命令区分（`:336-343`）；本地化键：描述 `command-description-<name>`（非 ASCII 名用类名，如 `command-description-AddCommand`）、帮助 `command-help-<name>`、参数提示 `command-arg-hint-<cmd>-<arg>`（`:345-353`）；`Error Reporting` 与 `Command Blocks` 两节仍为 TODO（`:356-362`）。
- **Toolshed 类型/变量/块/环境**：强类型（输出是真实 C# 类型如 `int`/`EntityUid`/`IEnumerable<T>`，签名随管道类型变化；`i 1 + 1.5` 报 “1.5 is not a valid Int32”，`toolshed/types.md:4-43`）；单值自动视为长度 1 列表、集合皆 `IEnumerable<T>`、赋值时 `IEnumerable<T>` 被装箱为 `List<T>` 以便重复使用、多协变/逆变参数不做复杂兼容检查、`IAsType<T>` 隐式转换（`:74-91`）；类型参数 `comp:get<T>`（`:45-72`）；块 `{ ... }` 可替换参数（`i 2 * { i 3 + 4 }`），`map`/`sortby` 强制块，可嵌套，块可有局部变量（`blocks.md:1-49`）；变量 `=>` 赋值、`var $x` 读取、`val <type> $x` 显式类型、`vars` 列出、`$self`（当前玩家实体）与 `$more`（大输出分页）为 shell 特殊变量、SS14 有 `$marked` 与 `marked` 命令（`variables.md:3-56`）；`emplace` 为每个输入提供只读局部变量（实体：`$value/$wx/$wy/$proto/$name/$desc/$paused`；会话：`$ent/$name/$userid`），`do` 对内联命令做字符串替换（`$ID/$PID/$WX/$WY/$LX/$LY/$SELF`）以兼容非 Toolshed 命令（`commands/emplace.md:3-30`）；`IInvocationContext` 最佳实践：块级临时变量用包装上下文而非污染原上下文；`CheckInvokable` 是安全边界不得随意重写；不要吞错误（`invocation-contexts.md:1-7`）。命令目录：实体 `entities/ent/spawn:at/on/attached/with/prototyped/paused/nearby/named/comp:has/pos/mappos/delete/replace/tp:*/comp:add/ensure/rm`（`commands/entity-control.md:7-155`）；通用 `iota/to/where/unique/take/select/sort*/isempty/isnull/count/iterate/first/rep/bin/map/reduce`（`commands/general.md:19-159`）；示例：`ent 12345 replace PlushieBee`、`entities actor:controlled select 5 tp:to $self`、`entities named ".*cable"`（`toolshed-examples.md:27-120`），以及管理员 ghost 自定义脚本（`exec /admin` 执行客户端数据目录无扩展名脚本，`:170-191`）。

### 10.6 调试契约：来自 `debugging-tools.md` 的边界
- 默认服务器无大堂模式，连上直接进入游戏；启用大堂设 `game.lobbyenabled=true`（配置文件、`--cvar`、`cvar` 均可），`golobby` 可结束回合并进入 pregame 大堂，`forcepreset sandbox` 跳过计时（`debugging-tools.md:86-97`）。
- Rider 调试默认对所有程序集（包括 BCL）禁用优化，会明显变慢，可在 Settings → Build, Execution & Deployment → Debugger 取消勾选（`:137-142`）。
- 外部工具推荐 renderdoc 调渲染与 shader（`:144-146`，与 `shaders.md:199-200` 一致）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（高价值、低到中等代价）
1. **ECS 硬边界：组件纯数据 + 系统纯逻辑 + `[Access]` 软封装** — 为什么：避免组件耦合与“面条代码”，使行为可组合、可事件化、可 SoA 化；落地：实体句柄 + 按类型组件存储 `[推断方案]`，修改统一走系统 setter 并在值变时置脏；锚点：`src/en/robust-toolbox/ecs.md:119-142`、`conventions.md:362-383`；代价：中（团队纪律/评审）。
2. **事件总线：定向优先 + 广播兜底 + ByRef struct 事件 + 尝试事件** — 为什么：系统解耦、内容可拦截；落地：`XxxEvent`/`OnXxxEvent` 命名、结构体按 ref、可取消/单处理者模式、Ensure 模式利用“定向先于广播”；锚点：`ecs.md:313-409`、`conventions.md:461-511`；代价：中。
3. **时间戳更新循环 + 暂停平移 + 存档时间偏移序列化** — 为什么：精度、确定性、读档与暂停一致；落地：`NextUpdate: TimeSpan`，`NextUpdate += Interval` 而非 `= CurTime + Interval`，`[AutoPausedField]` + `TimeOffsetSerializer`；锚点：`prediction-guide.md:433-507`、`conventions.md:632-684`；代价：低。
4. **YAML/JSON 原型体系：多父继承 + 抽象父原型 + 部分覆盖** — 为什么：内容与代码解耦、下游 mod 不冲突；落地：字段“首父优先、整体替换”，需要合并的列表显式标注；`!Remove/!Clear/!Index/!PartialOnly` 覆盖机制；锚点：`yaml-inheritance-guide.md:116-293`、`partial-prototypes.md:59-290`；代价：中。
5. **可嵌套、可种子化的随机选择器（EntityTable 风格）** — 为什么：确定性生成、组合复用、免写死随机；落地：`All/Group/Ent/NestedSelector` + `Constant/RangeNumberSelector`，入口接受 `Random`；锚点：`entity-tables.md:3-146`；代价：低。
6. **模拟内/模拟外分层判据** — 为什么：暂停/倍速/断线重连/存档边界清晰；落地：模拟内只读 `CurTime`、只经实体事件/系统 API；OOC/数据库/网络管理用独立 manager；锚点：`conventions.md:797-832`；代价：低（架构约定）。
7. **文本外部化（Fluent 或同类）+ 实体属性化本地化** — 为什么：多语言、代码无人类文本；落地：`.ftl`/消息文件按语言目录，代码 `Loc.GetString("id", ("var", value))`，函数 `GENDER/SUBJECT/CONJUGATE-*` 与选择器处理语法；实体名/描述用 `ent-<Id>` 与 `.desc` 属性自动解析；锚点：`fluent-and-localization.md:4-205`；代价：中。
8. **数据变更纪律：无 magic 值、原型 ID 强类型静态字段、原型替代 enum、不缓存原型** — 为什么：编译期/校验期保证一致，避免内容扩展改代码；锚点：`conventions.md:19-33,220-232`；代价：低。

### Should（显著提升工程质量与运维）
1. **类型化管道调试控制台 + ViewVariables + `help/explain` 自省**（Toolshed 思路）— 为什么：调试与运维效率的决定性工具；落地：命令=带 `[CommandImplementation]` 的方法，管道类型即 C# 类型，`help` 由签名生成，`explain` 展示类型流；锚点：`toolshed.md:29-126`、`toolshed/development.md:8-25,345-353`；代价：中高（反射/源生成/解析器）。
2. **PVS/兴趣管理 + 按会话裁剪（SendOnlyToOwner/SessionSpecific）** — 为什么：多人/大世界省带宽、防透视；落地：按 chunk/兴趣范围同步组件状态，离开范围暂停实体并移入 nullspace，敏感组件按所有者/事件裁剪；锚点：`basic-networking-and-you.md:312-325`、`prediction-guide.md:511-540`；代价：高。
3. **自动组件状态生成 + 字段增量 + 仅在值变化时 Dirty** — 为什么：消灭 GetState/HandleState 样板并降低带宽；锚点：`basic-networking-and-you.md:17-44`、`conventions.md:587-630`；代价：中（非 C# 需宏/代码生成）。
4. **确定性预测随机（实体 ID + tick 播种）与预测随机安全边界** — 为什么：预测/回滚一致，同时避免重大随机可被卡时机利用；锚点：`prediction-guide.md:542-570`；代价：低。
5. **集成测试基建：可复用服务端/客户端池 + Dirty 标记 + 原型全量 Linter + 文档/目录一致性脚本** — 为什么：高频回归防线且测试跑得快；锚点：`your-first-integration-test.md:166-201`、`debugging-tools.md:33-55`、`tests/test_summary.py:17-82`、`tests/test_image_links.py:19-61`；代价：中。
6. **NPC：HTN 分层任务 + 黑板 + 时间切片 + Context Steering 局部避障 + 网格多边形寻路** — 为什么：可复用无状态任务降低行为编写成本，局部避障解决堆叠；落地：先做简化版（HTN 或行为树 + 流场/多边形 A*）；锚点：`npcs.md:3-147`；代价：高。
7. **网格 chunk 存储 + chunk 级合并碰撞体 + 连通块分裂检测** — 为什么：大世界局部更新、避免整图拷贝与逐瓦片寻路；锚点：`grids.md:3-29`、`physics.md:44-118`；代价：中。
8. **Appearance + Visualizer 解耦表现** — 为什么：网络只发小数据，客户端重建视觉，为回放/截图留路；锚点：`making-a-sprite-dynamic.md:5-146`；代价：低。
9. **设计文档模板 + 分级评审 + 发布/热修分支模型** — 为什么：约束内容方向、降低大改动风险；锚点：`game-area-design-doc.md:3-31`、`releases.md:3-23`、`content-review-procedure.md:64-81`；代价：低（流程）。
10. **开服/运维指标：Prometheus + 结构化日志 + 看门狗心跳与 core dump** — 为什么：长跑服务器可观测与可恢复；锚点：`server-hosting-tutorial.md:269-316`、`debugging-server-lockups.md:9-44`；代价：中。

### Nice（按需）
1. **施工图（Construction Graph）**：节点=状态、边=步骤+条件+动作，节点可切换原型并转移容器；适合建筑/合成/科技树；锚点：`construction.md:23-180`；代价：中高。
2. **阈值可破坏系统**：`Damageable` + `Destructible{thresholds:[{trigger, behaviors}]}`，C# 实现 `IThresholdTrigger`/`IThresholdBehavior`；锚点：`destructible.md:3-76`；代价：低。
3. **设备网络（子网/频率/地址/包事件）+ 节点网络（连通分量/节点组）**：适合机械/电路/管道/物流；锚点：`device-network.md:5-285`、`node-networks.md:6-73`；代价：中。
4. **溶液/试剂容器与反应原型**：`SolutionContainerManager`（多个命名溶液 + 能力组件指向目标溶液）、`reaction` 原型 reactants/catalyst/products/effects；锚点：`solution-containers.md:3-43`、`reactions.md:3-45`；代价：中。
5. **器官化身体/事件中继**：`body_organs` 容器、事件转发、可视化器官与标记；锚点：`body.md:21-58`；代价：中高。
6. **WYSIWYG 式数据文档站**：mdBook 多插件 + 模板状态标签 + 链接/覆盖/外链检查 + PR artifact；锚点：`book.toml:9-75`、`tests/test_summary.py`、`.github/workflows/test.yml`；代价：低。
7. **玩家可见“无黑箱”原则**：把关键反应/规则参数做成图鉴/提示可查，并消除设备更新顺序等实现细节；锚点：`atmos-design-choices.md:47-120`；代价：设计取舍。
8. **资源格式规范（RSI/RGA）**：元数据与图片分离、可 diff、无二进制元数据；锚点：`robust-station-image.md:3-112`、`robust-generic-attribution.md:5-39`；代价：低。
## 12. 避坑、失败教训与未竟之处

### 12.1 文档中真实存在的 TODO/FIXME/Placeholder/Outdated 清单
| 位置 | 标记 | 内容 | 处理建议 |
|---|---|---|---|
| `src/en/robust-toolbox/ecs.md:113,116` | TODO | “TODO: finish this” / “Edit all this text into something proper for a doc...” | 该页前半为草稿+后补长文，阅读时区分动机叙述与规范 |
| `src/en/robust-toolbox/serialization.md:20,207-209` | 计划废弃 / TODO | `skipHook` 参数“due to be deprecated”；`DataRecords` 整节 TODO | 不要依赖 `skipHook` 设计新功能 |
| `src/en/robust-toolbox/build-configurations.md:36`、`toolshed/development.md:358-362` | TODO | 构建配置、Toolshed 错误报告/命令块未写 | 需看源码或 CI 配置 |
| `src/en/robust-toolbox/rendering/shaders.md:70-76` | TODO（HTML 注释） | `projectionMatrix/viewMatrix/UV/Pos/TEXTURE` 未文档化 | 写 shader 时仅依赖已列变量 |
| `src/en/ss14-by-example/making-a-sprite-dynamic.md:148-150` | TODO | Animations 一节为空 | 动画系统需另查源码 |
| `src/en/space-station-14/core-tech/construction.md:10,327,393-413` | TODO ×7 | 图动作/条件列表、菜单说明、start 节点示例、初始建造、物品合成图等 | 施工图只以现有 YAML 示例为准 |
| `src/en/robust-toolbox/user-interface.md:3` | `outdated.md` 模板 | 顶部宣告可能过时 | 与 `ui-and-you.md` 交叉验证 |
| `src/en/robust-toolbox/toolshed.md:3` | `wip.md` 模板 | “This page is a work in progress!” | 以 `toolshed/development.md` 与示例页补充 |
| `src/en/ss14-by-example/ui-and-you.md:420-425,465-470` | TODO | “Writing C# for UI”与 BUI 节不完整，引用 Discord 笔记 | BUI 规范以 `prediction-guide.md:592-599` 为补充 |
| `src/en/ss14-by-example/ui-survival-guide.md:3` | `outdated.md` | 旧 `StyleNano` 体系说明 | 新样式以 `ui-and-you.md` Sheetlet 为准 |
| `src/en/space-station-14/core-design/design-principles.md:1-3` | Outdated admonish | 旧六原则仅存档，被 `core-design.md` 取代 | 不要作为现行评审依据 |
| `src/en/space-station-14/round-flow.md:1-5`、`admin-tools.md:1-5` | Placeholder admonish | 等待相关工作组设计文档 | 这两领域无文档级信息 |
| `src/en/space-station-14/core-tech/body.md:3-7` | 警告 | BodySystem 仍处婴儿期；手术等下游迁移会坏；行为可能变 | 不宜照搬为稳定接口 |
| `src/en/other-projects/launcher/content-bundles.md:3-5` | 警告 | “In progress, not final yet” | 格式/安全说明可能变更 |
| `src/en/robust-toolbox/versioning-compatibility.md:13` | 自述 | `1.2.3-pvstest` 等实验版本不保证稳定且“probably isn't semver compatible” | 不要依赖实验版本 |
| 19 个提案/页面 | Outdated/WIP admonish | 例如 `atmos/proposals/atmos-rework.md`、`power-generation.md`、`game-director.md`、`genpop-prisoners.md`、`xenoarch-redux.md`、`signaller-rework.md`、`pda-messaging.md`、`plant-genetics.md`、`turf-war.md`、`rogue-drones.md`、`pizza-delivery-critter.md`、`cleanup-crew-gamemode.md`、`game-director.md`、`statpanels.md`、`antagonists.md`、`thief.md`、`process` 中的 design-doc 说明等 | 提案≠已实现规范，读前先看顶部提示 |

### 12.2 文档明示的技术陷阱（带锚点与触发条件）
1. **`Accumulator += frameTime` 式更新循环**：触发条件=把循环放进预测环境且每 tick 修改并 `Dirty` 组件字段；后果=网络每 tick 发送状态、预测回卷反复 dirty；正确做法=时间戳 `NextUpdate += Interval`（`prediction-guide.md:388-433,493-501`）。
2. **`NextUpdate = CurTime + Interval` 吃掉余量**：触发条件=每次按当前时间重置而非累加；后果=长时程下更新频率略低于设定、产生精度漂移（`prediction-guide.md:493-497`）。同理 `[AutoPausedField]` 缺失会在解除暂停时“全部循环瞬间触发”（`:446-447`）。
3. **`IsFirstTimePredicted` 滥用**：触发条件=用它包裹游戏逻辑来“修” mispredict；后果=掩盖真正的预测错误、等于禁用预测；文档称代码库中广泛滥用（`prediction-guide.md:328`）。
4. **`[NetworkedComponent]` 加错位置**：触发条件=给仅在 Server/Client 的组件加该属性；后果=不报错但静默破坏其他组件网络化，引发 mispredict 与 UI 不填充（`prediction-guide.md:693-697`）。
5. **引用类型网络字段未深拷贝**：触发条件=自定义引用类型字段（如字典/列表/溶液）配 `AutoNetworkedField` 但未实现 `IRobustCloneable` 或未用 `AutoNetworkedField(true)`；后果=预测回卷只换引用，出现 mispredict 甚至严重图形故障（`prediction-guide.md:633-636`）。
6. **预测随机直接 `RobustRandom`**：触发条件=共享预测代码调用 `_random.Prob/NextDouble`；后果=服务器与每个预测 tick 结果不同（例如尸体器官乱跳）；即使改用 `NetEntity+tick` 播种，仍要避免用于高价值随机（商店折扣、目标选择等）以防卡时机作弊（`prediction-guide.md:542-570`）。
7. **自动网络化的 `EntityUid` 引用已删除实体**：触发条件=组件字段持有指向被吞噬/回收/肢解/合成消耗实体的 `EntityUid` 且未置 null；后果=服务端 `GetNetEntity` 读 `MetaDataComponent` 报错，WizDen 每天 >20000 条；当前无 `WeakEntityReference`（`prediction-guide.md:572-585`）。
8. **预测实体生成/删除误区**：触发条件=共享代码用 `Spawn/SpawnAtPosition` 生成实体（导致客户端多出永不消失的重复体）或对网络实体调用 `DeleteEntity/QueueDeleteEntity`（报错）；应用 `PredictedSpawn*` 与 `PredictedDeleteEntity*`，且知悉 v1 生成不和解、动画重置、不可交互（`prediction-guide.md:307-321`）。
9. **`ApplyingState` 缺失**：触发条件=在会被随状态一并触发的本地事件（`EntInsertedIntoContainerMessage`、`GotEquippedHandEvent`、`SolutionChangedEvent` 等）里修改本应已由状态应用的状态；后果=同状态重复应用导致 mispredict（如 `GlueSystem` 掉落时误加 `Unremoveable`），需 `if (_timing.ApplyingState) return;`（`prediction-guide.md:330-387`）。
10. **预测音效/弹窗用错 API 或场景**：触发条件=在共享预测代码中使用 `PopupEntity/PlayEntity/PlayPvs`、不传 user、放进 `Update` 循环或容器事件；后果=弹窗/音效重复 10 次或完全不显示/不播放（`prediction-guide.md:292-306`）。
11. **服务端未校验客户端网络事件**：触发条件=直接信任 `SubscribeNetworkEvent` 收到的数据；后果=权限绕过/注入/冒充；应校验身份与权限并对文本转义（`basic-networking-and-you.md:144-148,236-248`）。
12. **YAML 继承的列表覆盖与不可删组件**：触发条件=子原型重写 `tags` 等列表只写新增项，或期望在子原型移除父组件；后果=此前继承的 tag/条目丢失（tags 常见错误）或组件仍在；正确做法=列出全部或改用 `AlwaysPushInheritance`（但仍有不可删条目代价）、需要删组件时另建抽象父（`yaml-inheritance-guide.md:118-133,256-291`）。多父顺序也反向影响取值：`parent: [A, B]` 中字段取 A 若 A 已设置（`yaml-inheritance-guide.md:62-78,119-121`）。
13. **部分原型误用**：触发条件=用 `!CombineIndex` 改上游列表某索引（上游重排即坏）；用 `!Clear` 清空列表（会吞掉上游未来新增项）；修改 `parent` 未 `!Clear`（可能同一 parent 出现两次导致加载卡住）；期望 partial 删除整个原型（不支持）；`!PartialOnly` 缺原版时不报错但需在 YAMLLinter 打开 `partialNoOriginalError` 才能发现悬空 partial（`partial-prototypes.md:253-316`）。
14. **YAML/解析语义陷阱**：触发条件=想当然认为 YAML 数字/布尔被解析为原生类型或列表合并；实际 `YamlDotNet` 的 YAML-to-LINQ 把标量全当字符串，类型由 C# 目标类型现场解析；自定义数据模型“灵活但更复杂、脆弱”（`yaml-crash-course.md:5-7,151-155`）。
15. **序列化器中使用静态 IoC**：触发条件=类型序列化器调 `IoCManager.Resolve`；后果=序列化器可能运行在无 IoC 上下文的另一线程（`serialization.md:215`）。
16. **沙箱中的隐式 `Activator` 与 `stackalloc`**：触发条件=泛型 `new T()` 或使用 `stackalloc`；后果=前者编译出 `System.Activator.CreateInstance` 引用触发沙箱违规（应改 `IDynamicTypeFactory.CreateInstance`/`ISandboxHelper.CreateInstance`），后者产生永远不可验证的 `localloc`（`sandboxing.md:15-45`）。
17. **物理/坐标坑**（`transform/physics.md:102,28-30,116-117`、`transform/entity-coordinates.md:10-22`、`grids.md:20`）：`MoveEvent` 不递归（父移动子静止时不发子事件）；无 CCD；`PreventCollideEvent` 只用于单实体对单实体，阻止两组应用 layer/mask；网格实体与太空实体的 `GetGridId()` 恒为 `Invalid`；无父实体 `EntityCoordinates` 指向自身；`EntityCoordinates` 方法内 IoC 解析昂贵需缓存；网格分裂必须避免逐瓦片寻路（按 chunk 节点化）。
18. **物理调参经验**（`transform/physics.md:123-138`）：移动变慢=多半 `TileFrictionController` 在 `MoverController` 之后跑（瓦片摩擦被加到 mob）；撞墙穿过/橡皮筋/只能走一点/输入延迟，本质都是客户端与服务端对硬碰撞判断不一致的 mispredict。
19. **大气更新顺序与黑箱**：触发条件=串联设备按不同顺序处理，或气体反应参数只存在于代码/攻略；后果=吞吐随顺序变化、玩家依赖外部资料与实现细节；应让顺序无关并公开参数（`atmos-design-choices.md:47-71,85-120`）。
20. **代码规范/性能陷阱**（`conventions.md:19-33,103-125,520-585`）：复制粘贴、magic 字符串/数字、把 `Enum.ToString()` 当 UI 文本、在组件属性 setter 写逻辑、lambda 捕获分配、每 tick 更新代替事件、未 `sealed` 的类、缓存原型对象（应按 ID 查 `PrototypeManager`）、在 `EntityUid`/组件上写扩展方法。
21. **集成测试污染**（`your-first-integration-test.md:166-182`）：触发条件=在 nullspace 生成实体未清理或执行大规模回合变更却不标 `Dirty`；后果=泄漏行为到后续测试或状态不一致；用 `GameTest.SSpawn` 跟踪清理，必要时 `PoolSettings { Dirty = true }`（代价是池重建、测试变慢）。
22. **服务器托管坑**（`server-hosting-tutorial.md:15-17,39-41,373-395`）：预打包服务器 zip 不应拿来加自定义内容（只能改 `server_config.toml`，否则大概率坏且无支持）；UDP 1212 为主游戏、TCP 1212 为 HTTP 状态 API（缺前者客户端连不上，缺后者启动器连不上）；Watchdog 每 30 秒重启多为 `BaseUrl` 配错导致无法通信；`dotnet publish` 不带 `-r linux-x64` 会漏 `Mono.Posix.NETStandard.dll` 导致 Watchdog 在 Linux/macOS 无法设置可执行位。
23. **锁死排障坑**（`debugging-server-lockups.md:38-48`）：`Got late MsgEntity`/`MainLoop: Cannot keep up!` 两条 WARN 不是根因；core dump 可能含数据库密码等敏感信息，不要给不可信的人；core dump 最好在产生它的同一系统、文件未变动时调试。

### 12.3 “不要照抄”清单
- 旧式 `Accumulator += frameTime` 更新循环（`prediction-guide.md:388-433`）与 `IsFirstTimePredicted` 包裹游戏逻辑（`:328`）。
- 共享抽象组件/“古老代码”（`prediction-guide.md:670` 明说“Some ancient code is still doing this”）。
- 纯 C# 手写 UI（规范要求优先 XAML，`conventions.md:514-518`）；`DefaultWindow`（SS14 推荐 `FancyWindow`，`ui-and-you.md:22-36`）；巨型 `StyleNano.cs` 式单一样式表（`ui-and-you.md:91-95` 明令不要再发生）。
- 旧 `AppearanceVisualizer` 类（`porting-appearance-visualizers.md:3-5` 说明已改为组件+系统）。
- 用 enum 表示游戏内种类（`conventions.md:229-232`）。
- 以 `README` 营销语、会议纪要口吻、作者的玩笑/自嘲（如 “God have mercy”、“Oof”、“call it a feature”）当设计结论。
- 把 `design-principles.md` 旧六原则、`ui-survival-guide.md`、各 Outdated 提案当现行规范。

## 13. 关键源码导读路径

> 以下均为 `repos/15-ss14-docs/` 内真实文档路径与行号（阅读时行号可能因版本略有偏移，符号名以正文为准）。

1. `src/en/robust-toolbox/ecs.md:18-142` — 为何组合优于继承；`StackSystem` 必须封装的原因；组件只存数据。
2. `src/en/robust-toolbox/ecs.md:144-256` — 完整 `FooSystem : EntitySystem` 示例：`[Dependency]`、`SubscribeLocalEvent<FooComponent, ComponentInit>`、`SubscribeLocalEvent<FooComponent, InteractUsingEvent>`、`SubscribeLocalEvent<MoveEvent>`、`Resolve`、`TryComp<AppearanceComponent>`、`RaiseLocalEvent`、`[RegisterComponent] FooComponent`、`FooInteractCounterChangedEvent`。
3. `src/en/robust-toolbox/ecs.md:258-331` — 系统生命周期（客户端随连接创建/断开移除）、`[Dependency]`、定向 vs 广播、排序事件慢路径。
4. `src/en/robust-toolbox/ecs.md:333-439` — 事件模式全谱（Lifestage/Cancellable/Handled/Ensuring/Method）、命名规范、ECS FAQ（SoA 理想、组件=tag、ABSystem）。
5. `src/en/robust-toolbox/ioc.md:17-105` — `IoCManager.Register<TInterface,TImpl>`、`Resolve<T>`、`[Dependency]` 字段注入、`IPostInjectInit`、`InjectDependencies`。
6. `src/en/robust-toolbox/serialization.md:52-141` — `[DataDefinition]`、`[ImplicitDataDefinitionForInheritors]`、`[MeansDataDefinition]`、`[DataField]`、`[IncludeDataField]`。
7. `src/en/robust-toolbox/serialization.md:143-220` — `customTypeSerializer`（`ConstantSerializer<DrawDepthTag>`/`FlagSerializer<CollisionLayer>`）、`Always/NeverPushInheritance`、类型序列化器线程注意、`SerializationContext`。
8. `src/en/ss14-by-example/yaml-inheritance-guide.md:116-293` — 七条继承规则、`abstract` vs `HideSpawnMenu`、`IInheritingPrototype`、`AlwaysPushInheritance` 合并语义。
9. `src/en/robust-toolbox/partial-prototypes.md:58-120,131-207,209-290` — Mapping/Sequence/Value 合并、`!Remove/!Clear/!Index/!CombineIndex`、实体 `components` 特例、全部 partial 标签与限制。
10. `src/en/ss14-by-example/basic-networking-and-you.md:17-148` — 自动组件状态（`NetworkedComponent/AutoGenerateComponentState/AutoNetworkedField`）与手工 `ComponentGetState/ComponentHandleState`（注意 `ref`）。
11. `src/en/ss14-by-example/basic-networking-and-you.md:140-325` — 网络事件、Bwoink 权限校验案例、PVS 原理与 250 玩家/20 TPS。
12. `src/en/ss14-by-example/prediction-guide.md:27-50` — 预测改造清单、双窗/`net.fakelagmin 0.5`/`quickinspect` 调试法。
13. `src/en/ss14-by-example/prediction-guide.md:168-267` — 从 `Content.Server` 到 `Content.Shared` 的完整预测化示例。
14. `src/en/ss14-by-example/prediction-guide.md:272-387` — 不可预测系统的虚方法桥接、`PopupPredicted/PlayPredicted` 限制、预测生成/删除、`IsFirstTimePredicted`/`ApplyingState`、事件清单。
15. `src/en/ss14-by-example/prediction-guide.md:433-570` — `NextUpdate += UpdateInterval`、`AutoGenerateComponentPause`、`TimeOffsetSerializer`、PVS/nullspace/覆盖、`SendOnlyToOwner/SessionSpecific`、`PredictedProb/PredictedRandom`。
16. `src/en/ss14-by-example/prediction-guide.md:572-697` — `WeakEntityReference` 缺失、`NetSync`、BUI 预测、`IRobustCloneable`、共享系统约定、`UdderSystem` workaround、`NetworkedComponent` 误用。
17. `src/en/ss14-by-example/fluent-and-localization.md:4-205` — Fluent `.ftl` 目录、变量/选择器/`GENDER/SUBJECT/CONJUGATE-*`、`ent-<Id>`/`.desc` 属性、缩进空格与 ID 前缀约定。
18. `src/en/ss14-by-example/adding-a-simple-bikehorn.md:44-174,195-307` — 原型→组件→`[SubscribeLocalEvent]` 生成→`PlayPvs` 全流程与组件命名规则。
19. `src/en/ss14-by-example/making-a-sprite-dynamic.md:5-146` — Appearance/`VisualizerSystem`、`SetData/TryGetData`、`GenericVisualizer` YAML、`SpriteComponent.layers` 与 `unshaded`/`netsync`。
20. `src/en/ss14-by-example/making-a-sprite-dynamic/porting-appearance-visualizers.md:38-230` — 旧 `AppearanceVisualizer` 迁移四步、`IgnoredComponents.cs`、保留 `Appearance` 组件。
21. `src/en/ss14-by-example/ui-and-you.md:20-64,82-191,200-232,394-416,437-524` — `FancyWindow`、`StyleClass`、`Sheetlet`、选择器与辅助方法、`ColorPalette`、OKLAB、UI 文件布局、BUI 笔记。
22. `src/en/robust-toolbox/user-interface.md:11-76,245-381,391-499` — `Control`/`DesiredSize`/对齐/Expand、XAML 与 `RobustXamlLoader.Load`、`UIController` 与 `[UISystemDependency]`。
23. `src/en/ss14-by-example/your-first-integration-test.md:39-201` — `InteractionTest`/`SpawnTarget`/`Comp<T>`/`Assert.That`、`Dirty`、`PoolManager`/`TestPair`。
24. `src/en/general-development/codebase-info/conventions.md:362-511` — `[Access]`、`Resolve` 公共 API 签名、禁止扩展方法、Method Event 禁令、struct by-ref 事件。
25. `src/en/general-development/codebase-info/conventions.md:587-684` — fieldDeltas/`DirtyField`、`AutoGenerateComponentPause`/`AutoPausedField`、`TimeOffsetSerializer`。
26. `src/en/general-development/codebase-info/conventions.md:797-832` — 模拟内/外判据表；`:702-795` YAML 与本地化 ID 规范。
27. `src/en/general-development/tips/debugging-tools.md:11-127` — VV、`devwindow`、YAML Linter、集成测试、server GC、`csi/scsi`、常用控制台命令。
28. `src/en/robust-toolbox/toolshed.md:3-222` — 管道 shell、`help/explain`、常量/数学/序列、终结符、错误提示、`cmd:list search`。
29. `src/en/robust-toolbox/toolshed/development.md:8-353` — 命令定义/参数解析/管道/反井/上下文/子命令/泛型/类型参数/隐式转换/自定义解析器/权限/本地化键。
30. `src/en/robust-toolbox/toolshed/types.md:4-91`、`blocks.md:1-49`、`variables.md:3-56`、`commands/emplace.md:3-30` — Toolshed 类型系统与语言特性。
31. `src/en/robust-toolbox/transform/physics.md:3-118` — Box2D 派生、多线程、七步管线、休眠/岛、`PhysicsComponent/FixturesComponent` 字段、事件不递归、调参诊断。
32. `src/en/robust-toolbox/transform/grids.md:3-39` — chunk 哈希表、fixture 合并、网格分裂节点算法、调试命令。
33. `src/en/robust-toolbox/transform/entity-coordinates.md:1-22`、`coordinate-systems.md:10-37` — 相对坐标与坑、单位/坐标系/默认视图矩阵。
34. `src/en/robust-toolbox/rendering/lighting-and-fov.md:11-151` — 七步光照管线、极坐标阴影图、VSM/软阴影、墙漏光、性能与未实现项。
35. `src/en/robust-toolbox/rendering/shaders.md:6-110,181-197` — canvas/source shader、SWSL 规则与变量表、stencil、Overlay、调试工具；`sprites-and-icons.md:15-64` — `IconComponent`/`SpriteComponent` 属性。
36. `src/en/space-station-14/core-tech/npcs.md:3-147` — HTN 黑板/规划/任务/操作符 YAML、Context Steering、网格多边形寻路与 Portal。
37. `src/en/space-station-14/core-tech/entity-tables.md:8-146,194-201` — `GetSpawns`、选择器语义、`Constant/RangeNumberSelector`、自定义选择器。
38. `src/en/space-station-14/core-tech/construction.md:23-180,329-413` — 施工图节点/动作/边/条件/步骤、`construction` 配方原型、初始建造限制与 TODO。
39. `src/en/space-station-14/core-tech/device-network.md:5-285` — 设备网络子网/频率/地址表、连接组件、三事件、`QueuePacket`、`NetworkPayload` 示例。
40. `src/en/space-station-14/core-tech/node-networks.md:6-73` — `Node/NodeContainer/INodeGroup/NodeGroupFactory` 与 `AdjacentNode` 示例。
41. `src/en/space-station-14/core-tech/destructible.md:3-76` — `Damageable`+`Destructible` 阈值/触发/行为与 C# 接口。
42. `src/en/space-station-14/core-tech/chemistry/reactions.md:3-45`、`metabolism.md:3-44`、`solution-containers.md:3-64` — 反应原型、器官代谢、`SolutionContainerManager` 与能力组件。
43. `src/en/space-station-14/departments/atmos/atmos-design-choices.md:9-120` — 戏剧化准真实、反对黑箱、设备更新顺序问题。
44. `src/en/space-station-14/departments/engineering/pow3r.md:5-85` — 低电行为、`BatteryRampPegSolver` vs `GraphWalkSolver`、APC 通道。
45. `src/en/space-station-14/core-design.md:10-86` — WizDen 三原则与五/六条玩法支柱；`core-design/design-principles.md:1-3` 标注 Outdated。
46. `src/en/general-development/codebase-info/releases.md:3-23`、`wizden-staff/maintainer/content-review-procedure.md:64-81` — 发布节奏与评审分级。
47. `src/en/general-development/setup/server-hosting-tutorial.md:39-88,159-185,198-316` — 端口、tickrate、PGO/AVX、`[build]`、DB、Prometheus/Loki、隐私政策。
48. `src/en/robust-toolbox/server-http-api.md:15-156` — `/status`/`/info`/Watchdog API/tags/标签推断。
49. `src/en/other-projects/launcher/delta-updates-and-manifests.md:9-149` — ContentDB、manifest 文本格式与哈希、协议 v1、增量更新设想。
50. `src/en/specifications/robust-station-image.md:3-112`、`robust-generic-attribution.md:5-39` — RSI 格式与 `attributions.yml` 字段。
51. `src/en/server-hosting/server-replay-recording.md:13-65` — 回放 CVar 与 NFS/systemd 存储拓扑；`maintenance/debugging-server-lockups.md:9-44,103-137` — Watchdog 心跳、core dump、主循环堆栈。
52. `book.toml:1-75`、`tests/test_summary.py:1-90`、`tests/test_image_links.py:1-65`、`.github/workflows/*.yml` — 文档站构建/校验/部署。

## 14. 局限与未验证项

1. **文档仓库无源码**：主循环精确 tick 实现、实体存储是否 SoA、对象池、GC 压力、存档具体二进制/二进制序列化格式（文档只说 YAML/地图序列化与时间偏移）、网络层 Lidgren 消息格式、预测回卷缓冲结构等，本仓库无法验证；报告中相关代码片段可能落后于当前 SS14/RobustToolbox。
2. **证据间接处**：
   - 主循环调用链来自 `debugging-server-lockups.md:103-137,190-221` 的守护进程抓取堆栈（`[自述/堆栈]`），文件名与行号指向 RobustToolbox 源码（如 `BaseServer.cs @ 686`、`GameLoop.cs @ 135`），不是本仓库文件。
   - “20 TPS 下 >250 玩家”、PVS 默认 25×25、网格 16×16、寻路 0.45s、Context Steering 12 方向、7 点软阴影采样等数字来自文档叙述，无独立基准；作者也注明 PVS “quite slow but multithreaded”。
   - ECS“全部可变 struct”是方向性表述；`[推断]` 当前实现更接近句柄 + 按类型容器。
   - `toolshed/development.md` 提到的 `Content.Shared/...` 路径、`IgnoredComponents.cs`、`EntryPoint.cs`、`CollisionGroup.cs`、`CCVars` 等均为文档中引用的 SS14 源码路径，本仓库内不存在。
3. **未精读的模块**：`server-hosting/` 中 Discord 集成、Robust CDN、SS14 Admin、Watchdog 安装、OAuth、端口转发细节；`community/` 的管理员命令手册、脚本、政策、Grafana（5,515 行）；`maintainer-meetings`/`admin-meetings` 93 篇；`mapping/` 指南与 `art.md`、`combat.md`、各部门指南与大部分提案；`specifications` 已读两份；`engine-development/` 两篇；`meta/docs-are-for-discoverability`、`docs-example-page` 已读部分。这些可能包含更多可迁移细节，但非模拟/架构主干。
4. **文档自身缺口**：第 12.1 节列出的 TODO/Placeholder/Outdated 是文档级缺口；此外世界生成（噪声/气候/生物群系）在文档中完全缺席；宏观系统（国家/经济/人口）只有设计原则与提案，无机制级描述。
5. **未验证项**：`content-bundles.md` 明说系统 in progress；`ui-survival-guide.md`/`design-principles.md`/`user-interface.md` 标注过时；`robust-station-image.md` 与 `yaml-inheritance-guide.md` 中若干 YAML 示例被文档自己标注为“仅为语法演示，不代表当前 SS14 原型”。

## 15. 架构自测：十个必须能回答的问题

> 说明：因本仓库为文档仓，以下答案以“文档能证明什么”为界，并给出锚点；涉及源码内部而文档未写的明确标 `[推断]`/`未验证`。

**Q1. 入口到第一帧模拟的完整调用链？**
服务端入口：`Robust.Server.Program.Main` → `Program.Start` → `Program.ParsedMain` → `BaseServer.MainLoop` → `GameLoop.Run()` → `BaseServer.Input(FrameEventArgs)`（在该输入帧内 `NetManager.ProcessPackets` → `DispatchNetMessage` 处理网络消息）；这是 `debugging-server-lockups.md:124-136,210-221` 堆栈证据。客户端启动与握手：`connection-sequence.md:5-68`（Lidgren → 登录/鉴权 → `NetChannel` → StringTable 握手 → `Connected` → 会话 Connected/InGame → 开始接收游戏状态）。首帧之前客户端由 Launcher 准备内容（`delta-updates-and-manifests.md:37-43`、`acz.md:3-36`），并通过 `connection-sequence.md:46-67` 的 `MsgSyncTimeBase`、`MsgConVars`、`MsgPlayerList`、`UploadedContentManager`（资源/原型上传）完成初始化。文档未给出 `GameLoop.Run` 内部 tick 顺序的源码级细节 `未验证`。

**Q2. 一次 tick/step 的状态变化顺序与系统依赖？**
事件与系统层：`Initialize()` 中订阅事件（`ecs.md:153-174`）；事件触发时定向事件先于广播事件（`ecs.md:369-375`），有排序需求的订阅可声明 before/after（慢路径，`ecs.md:326-331`）；系统间通过 `[Dependency]` 取依赖，注入在构造后并调用 `IPostInjectInit.PostInject`（`ioc.md:73-105`）；系统更新在 `Update(float frameTime)` 中自行查询组件（`prediction-guide.md:414-431`），但规范要求能用事件就不要每 tick 更新（`conventions.md:533-534`）。物理步顺序：控制器 → 宽相位 → 剔除 → 窄相位（`ManifoldManager`，抛 `StartCollideEvent/EndCollideEvent`）→ 构建岛 → 逐岛求解 → 写回 `TransformComponent` 并统一抛 `MoveEvent`（`transform/physics.md:13-20`）。大气设备按队列逐个更新，顺序影响吞吐（`atmos-design-choices.md:85-120`）。客户端预测下，一次输入会经历“本地执行→`Dirty`→收服务端状态→回卷→重放”循环（`prediction-guide.md:15-25`）。

**Q3. 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
以“自行车喇叭”为例（`adding-a-simple-bikehorn.md:90-307`）：① 在 `Resources/Prototypes/Entities/.../clown_horn.yml` 新建 `type: entity` 原型（`parent: BaseItem`、`id`、`name`、`description`、`components` 列表）；② 新建 `Content.Server/Sound/PlaySoundOnUseComponent.cs`：`[RegisterComponent] public sealed partial class ... : Component` + `[DataField]`；③ 新建 `Content.Server/Sound/PlaySoundOnUseSystem.cs`：继承 `EntitySystem`，`[Dependency]` 依赖其他系统，`[SubscribeLocalEvent]` 标注处理器 `OnUseInHand(Entity<PlaySoundOnUseComponent> ent, ref UseInHandEvent args)`；④ 若需共享/预测，按 `prediction-guide.md:27-38` 把组件/系统移到 `Content.Shared` 并加 `[NetworkedComponent, AutoGenerateComponentState]` 与 `[AutoNetworkedField]`、提供空客户端系统；⑤ 若新内容是物种：`converting-oldbody-to-nubody.md`（未精读）与 `body.md:21-58` 表明需器官实体、`VisualBodyComponent`、`VisualOrganComponent` 等；⑥ 若新原型种类：C# `[Prototype]` 类 + YAML `- type: <name>`，可继承需实现 `IInheritingPrototype`（`yaml-inheritance-guide.md:187-239`）；⑦ 仅客户端视觉组件名需加入 `Content.Server/Entry/IgnoredComponents.cs`（`porting-appearance-visualizers.md:170-183`）；⑧ 新事件：类名 `XxxEvent`、`[ByRefEvent]` struct（或继承 Cancellable/Handled），通过 `RaiseLocalEvent` 发出（`conventions.md:485-511`、`ecs.md:333-409`）；⑨ 新本地化：在 `.ftl` 加消息并用 `Loc.GetString`（`fluent-and-localization.md:16-59`）；⑩ 新数据表/随机表：`entityTable` 原型 + `!type:` 选择器（`entity-tables.md:31-146`）。

**Q4. 典型智能体从感知到行动/完成任务的完整决策链？**
HTN：NPC 挂 `HTNComponent` 和根 compound task（`npcs.md:5-12`）；规划器读取/回滚 `NPCBlackboard`（`Dictionary<string, object>`）与各任务前置条件（`:14-30`），递归分解 compound task 的分支直至 primitive task 序列，记录分支遍历序列 `List<int>`（标量化优先），失败则回滚上层试下一分支（`:21-30,32-47`）；primitive task 的 `operator` 在规划期 `Plan`（可失败/返回 effects）与执行期运行（如 `PickRandomRotationOperator`、`WaitOperator`，YAML 见 `:49-107`）；规划可跨 tick 时间切片（`:30`）；每 tick 的 `HTNOperator` 推进状态（`:109-110`）；移动由 Context Steering 的 12 方向 `Interest - Danger` 阵列决定局部方向（`:112-120`），需要寻路时通过 `PathfindingSystem` 异步请求 A*+BFS 路径（`:122-143`）。复杂跨 NPC 协调应抽到独立系统+组件（`:110`）。

**Q5. 实体如何存储、索引、查找、销毁？**
文档口径：实体是唯一 id（`EntityUid`），组件是“带数据的 tag”；理想实现为每组件类型一数组、实体 id 作索引（SoA），系统只按组件查询（`ecs.md:422-431`）。实际 API：`EntityQueryEnumerator<T>` 遍历含某组件的实体（`prediction-guide.md:414-431`）；`TryComp<T>`/`Resolve`/代理方法（`Name(uid)`、`Transform(uid)`，`conventions.md:385-405`）；`Entity<T?>` 包装（`conventions.md:407-415`）；网络 id 通过 `EntityUid ↔ NetEntity` 转换（`net-entities.md:11-42`）；nullspace 用来存放无位置抽象实体（`prediction-guide.md:520-523`）；预测删除先将客户端实体移入 nullspace 假删除，服务端真正删除后再网络同步（`prediction-guide.md:317-321`）；实体删除后引用它的自动网络化 `EntityUid` 字段会报错，需手动处理（`:572-585`）。`[推断]` 具体内部容器（稀疏集/字典/原型回收）文档未给出，需查源码。

**Q6. 寻路/空间查询怎么做、复杂度与缓存？**
寻路（`npcs.md:122-143`）：仅网格，`PathfindingSystem` 请求可异步/事件方式，延迟到下一个 `Update` 并行执行、完成后同步派发；图更新约每 0.45 秒，脏图串行、图内 chunk 并行；每瓦片 4×4 面包屑节点合并为多边形，数据未变则跳过；A* 寻目标 + BFS 扩展，按 `pathflags` 设代价；多边形经 Portal 跨图/跨岛连接。空间查询：PVS 按 chunk、默认 25×25 方格（`prediction-guide.md:511-518`；`basic-networking-and-you.md:316-323`）；Toolshed `nearby <range>` 用于调试查询（`entity-control.md:65-70`）；Context Steering 是局部 12 方向代价（`npcs.md:112-120`）；物理宽相位使用动态树 `b2DynamicTree` 结构（`transform/physics.md:8`）。缓存：网格 chunk 哈希表支持局部更新（`grids.md:3-5`）；`EntityCoordinates` 依赖需由调用方缓存（`entity-coordinates.md:22`）；物理岛按需构建（`physics.md:18-19`）；见图更新缓存（`npcs.md:131-135`）。复杂度文档未给大 O（`未验证`）。

**Q7. 世界如何生成、随机性/种子如何管理？**
本仓库没有世界生成管线的文档（`未验证`）。可证的随机性管理：`EntityTableSystem.GetSpawns(selector, System.Random?)` 接受随机源以保证确定性（`entity-tables.md:8-9`）；预测随机用 `SharedRandomExtensions.PredictedProb/PredictedRandom(_timing, GetNetEntity(uid))`，以实体 `NetEntity` id 与当前 tick 播种（同一 tick 可复用 `System.Random` 实例），并警告知道 `NetEntity` 的作弊者可卡时机影响结果，重大随机应保持不预测（`prediction-guide.md:542-570`）；使用 `IRobustRandom` 在共享代码会因服务器/客户端及每个重放 tick 不同而 mispredict（`:543-549`）。地图/网格数据来自地图文件与原型（`connection-sequence.md:54-60` 的 `UploadedContentManager`、`Map` 与网格概念见 `grids.md:3-5`），具体生成算法无文档。

**Q8. 存档/读档/版本迁移覆盖哪些状态、如何一致？**
序列化：`SerializationManager` 读写 YAML/DataNode、Validate/Copy/Composition（`serialization.md:22-50`）；`MapContext` 作为 `ISerializationContext` 提供地图加载的自定义类型序列化器（`serialization.md:217-220`）；原型数据定义必须可无参构造（`serialization.md:55`）；网络组件通过组件状态增量同步（`basic-networking-and-you.md:9-44`）。时间一致性：`AutoGenerateComponentPause`/`AutoPausedField` 处理暂停平移，`TimeOffsetSerializer` 使绝对时间相对当前游戏时间序列化、防止读档漂移并阻止地图写偏移（`conventions.md:640-684`）。版本迁移：数据库启动自动迁移（`server-hosting-tutorial.md:267`）；Robust 版本 SemVer-ish 与兼容保证（`versioning-compatibility.md:5-35`）；原型热重载支持（`partial-prototypes.md:306-307`）。客户端/服务器状态以服务端为权威、客户端回卷重放（`prediction-guide.md:15-25`）；回放是录制成 zip，依赖对应 build 才能加载（`server-replay-recording.md:3-9`）。具体存档二进制格式、版本号字段、迁移脚本 `未验证`。

**Q9. 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
- 网络：dirty/组件状态是主要开销，反复 dirty 会发大量状态（`prediction-guide.md:604`）；手段：PVS（25×25、chunk 分块、多线程）、nullspace、字段增量（80–90% 降幅）、按时间戳+变化率同步、按会话裁剪、值不变不 dirty、增量 manifest（`basic-networking-and-you.md:312-325`、`conventions.md:587-630`、`prediction-guide.md:511-540,604-623`、`delta-updates-and-manifests.md:139-149`）。
- 物理：接触求解/流形多线程、宽相位定制、岛式求解与休眠、`CollideOnAnchorComponent`/`CollisionWakeComponent`、不递归 `MoveEvent`（`transform/physics.md:3-10,13-20,84-102`）。
- 寻路/网格：图更新节流 0.45s、脏图串行+chunk 并行、4×4 面包屑合并多边形、增量失效、网格 chunk 哈希表、chunk 级 fixture 合并且网格分裂按节点泛洪（`npcs.md:128-135`、`grids.md:3-29`）。
- 渲染：光照离屏帧缓冲可按画质降分辨率、极坐标 2 draw call 阴影图、墙漏光仅模糊遮挡像素、VSM 仅用于抗锯齿（作者称整体便宜，最大开销可能是墙漏光高斯模糊）（`lighting-and-fov.md:27-39,59-109`）。
- 运行时：server GC 将集成测试时间减半、TieredPGO 环境变量、AVX（`ROBUST_NUMERICS_AVX`）可选（`debugging-tools.md:57-74`、`server-hosting-tutorial.md:171-185`）；文档工具 `ToolshedEnvironment` 昂贵需缓存（`toolshed/environments.md:5`）。
- 常被引用为性能敏感的系统：Atmospherics、Reagents、Physics、Movement、HTN（`content-review-procedure.md:68,81`）。

**Q10. 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **数据/内容层**：新增或覆盖 YAML 原型（Entity/Location/Reaction/Construction/EntityTable/HTN 任务/Shader 等），下游用 partial 原型与 `!Remove/!Clear` 改上游（`partial-prototypes.md:3-5,209-290`）；原型的 listeners/组件组合直接获得既有系统行为（`ecs.md:107-111`）。
- **行为层**：只为新能力写 Component + EntitySystem，订阅已有事件（如 `ActivateInWorldEvent`/`UseInHandEvent`/`GetVerbsEvent<Verb>`，`prediction-guide.md:105-107`、`adding-a-simple-bikehorn.md:270-292`），避免改既有系统；需要跨系统状态时抛新事件（`ecs.md:313-331`）；可取消事件允许现有系统拦截（`ecs.md:357-362`）。
- **管理/调试层**：Toolshed 命令（`[ToolshedCommand]` + `[CommandImplementation]`，声明权限与本地化键）即可注入任意实体/组件操作、批量执行，甚至通过 `emplace`/`do`/`vvwrite` 组合（`toolshed/development.md:8-25,336-353`、`toolshed-examples.md:124-191`）；`csi`/`scsi` 可直接在运行中跑 C#（`debugging-tools.md:76-84`）；ViewVariables 可直接改任意字段（`debugging-tools.md:11-24`）；管理员命令如 `aghost`、`makeghostrole`、`forcepreset`（`debugging-tools.md:109-127`、`toolshed-examples.md:126-147`）。
- **事件/规则层**：游戏规则（gamemode）与目标以实体/组件系统实现 `[归纳：文档以“实体也包括规则或目标”陈述，见 adding-a-simple-bikehorn.md:11]`；`round-flow/proposals/game-director.md`、`antagonists/*` 等给出扩展方向的提案 `[提案，可能 outdated]`。
- **最小侵入原则**：优先数据驱动（原型、表、施工图、HTN 任务、Shader、本地化）→ 其次新增独立系统监听事件 → 最后才改共享抽象与引擎；`conventions.md:11-13` 提醒旧代码可能不符合新规范，新代码应遵循规范。
<!--APPEND-->
