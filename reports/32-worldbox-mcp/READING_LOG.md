# 32-worldbox-mcp 逐文件精读台账（READING_LOG）

> 仓库 `repos/32-worldbox-mcp`（187 文件，C# 11,507 行 / Python 3,496 行 / Markdown 3,236 行）。阅读方式：**全文** = 用 Read 从首行读至末行；**分段** = 只读部分行段；**检索** = 仅 grep/结构引用。本表登记 **88 行**，其中 **85 个文件为全文精读**（含源码、文档与工程配置），3 个为分段/检索。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `docs/game-api-notes.md` | 361 | 全文 | WorldBox 内部反编译笔记 | ①`MapBox.instance` 单例、`tiles_map[x,y]`、`width/height/seed`；②`AssetLibrary<T>` 统一契约与 `Asset.id`、模板过滤；③`CoreSystemManager` HashSet+IEnumerable（Meta 无 `getSimpleList`）；④11 条 gotcha（HttpListener/Parse/MonoBehaviour/ValueTuple/GetMethod/委托/NRE/依赖升级/deadline）；⑤笔刷机制与 10 档速度 | `:15-36`、`:70-115`、`:151-183`、`:203-267`、`:271-361` |
| `docs/architecture.md` | 154 | 全文 | 架构/线程/数据流 | 三地址空间、组件职责、9 步数据流、两个有界并发、主线程 await 陷阱 | `:37-76`、`:123-146` |
| `docs/command-reference.md` | 145 | 全文 | 29 工具参考 | 工具分类/参数/返回、错误码表、发现先行原则 | `:20-92`、`:95-145` |
| `docs/protocol.md` | 205 | 全文 | HTTP/JSON 协议 | `/health` `/cmd` `/capabilities`、Bearer/X-WB-Token、错误码→HTTP、准入与启动窗、稳定承诺（发现 `:130` 与代码不符） | `:5-40`、`:110-183` |
| `docs/multi-agent.md` | 263 | 全文 | 多智能体会话 | 4 场景预设、角色权限表、kingdom_claim 只 scope 读、迷雾规则、回合门、消息总线、objective 不评分 | `:31-41`、`:110-171`、`:173-221` |
| `docs/compatibility.md` | 27 | 全文 | 发布/兼容治理 | 0.6.0 🔵、0.4.0 ✅、0.3.x ❌ 的矩阵；每日 Steam build id 监控（基线 19962337） | `:3-20` |
| `docs/development.md` | 314 | 分段（1-150） | 构建/测试/文档生成 | 无游戏构建与测试、链接源码测试边界、`gen-docs.py` 生成区域与清单校验 | `:79-150` |
| `docs/index.md` | 48 | 全文 | 站点首页 | 29 工具按类清单、设计原则 | `:25-44` |
| `README.md` | 208 | 全文 | 项目总览（营销语不采信） | 工具类别、架构图、设计原则、兼容表、贡献入口 | `:157-188` |
| `CLAUDE.md` | 164 | 全文 | 协作约定 | 不变量清单、CI 特例、依赖/计数规则、`main` 领先 0.6.0 状态 | 全文 |
| `TODOS.md` | 247 | 全文 | 现状/债务/阻塞 | 5 个不得重做的论证、真机阻塞 4 项、10+ 条 Debt、未承诺想法 | `:6-125`、`:139-247` |
| `CHANGELOG.md` | 246 | 分段（1-90） | 版本记录 | 0.6.0 brush/pulse/radius、load_world 线程修复、0.5.0 破坏性权限收紧、0.4.0 功能列表 | `:11-90` |
| `mod/src/WorldBoxBridge/Plugin.cs` | 206 | 全文 | 插件入口/装配 | `Awake` 顺序装配；`OnDestroy` 故意忽略；`RegisterCommands` 28 命令全表 | `:34-133`、`:139-203` |
| `mod/src/WorldBoxBridge/Http/HttpBridge.cs` | 910 | 全文 | 传输/准入/调度/错误 | 手写 HTTP/1.1（无 keep-alive/chunked/压缩）；认证→路由→准入→回合门→双分支→60s 兜底；错误映射；`/capabilities` | `:20-34`、`:410-458`、`:496-729`、`:731-761` |
| `mod/src/WorldBoxBridge/Http/ErrorCode.cs` | 37 | 全文 | 错误契约 | 14 个错误码常量（含未文档化 `INTERNAL`） | `:15-37` |
| `mod/src/WorldBoxBridge/Commands/ICommand.cs` | 67 | 全文 | 命令契约 | 无默认 `RequiresMainThread`；true 仅保证第一线程，await 会绕开调度器 | `:13-67` |
| `mod/src/WorldBoxBridge/Commands/CommandRegistry.cs` | 35 | 全文 | 注册表 | 按名 Ordinal 字典、重复名抛异常、`All` 排序 | `:10-35` |
| `mod/src/WorldBoxBridge/Commands/TurnGate.cs` | 45 | 全文 | 回合门 | Action/Control 受限；`dismiss_window` 白名单；Meta/Discovery/Read/Bus 不受限 | `:27-44` |
| `mod/src/WorldBoxBridge/Commands/HealthCommand.cs` | 64 | 全文 | Meta/健康 | 线程池执行（`RequiresMainThread=false`），负载带版本/sha256/tick/session 信息 | `:41-63` |
| `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs` | 418 | 全文 | 反射核心 | MapBox/width/height/seed/管理器读取；`GetTileAt` 二维索引；`IEnumerable` 枚举；继承链缓存查找；`MapDimensions`/`TypeMemberKey` 自定义 struct | `:48-189`、`:216-257`、`:263-417` |
| `mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs` | 333 | 全文 | 资产发现 | `ListAssets/ListIds/Resolve/Suggest`；`$`/`_` 过滤；基础类型白名单；`LibraryView` 缓存 | `:46-180`、`:194-210`、`:217-332` |
| `mod/src/WorldBoxBridge/Reflection/BrushAccess.cs` | 195 | 全文 | 笔刷反射 | `Brush.get(radius,"circ_")` 克隆；构造 `circ_N` 不信任返回 id；每类型一次告警；`Config.current_brush` 写入 | `:62-109`、`:127-168`、`:170-194` |
| `mod/src/WorldBoxBridge/Reflection/GameRefs.cs` | 168 | 全文 | 反射缓存 | ConcurrentDictionary 缓存；`ResolveParameterless` 避免 AmbiguousMatch；缓存键不含 flags 缺陷 | `:27-167` |
| `mod/src/WorldBoxBridge/Reflection/GameUiAccess.cs` | 158 | 全文 | UI 反射 | ScrollWindow 窗口栈；有效暂停说明；`disable_startup_window` 可写性检查 | `:12-15`、`:42-98`、`:115-157` |
| `mod/src/WorldBoxBridge/Reflection/GameSpeedAccess.cs` | 63 | 全文 | 速度读取 | 按当前资产类型缓存 `id` 字段；双读取器合并 | `:31-62` |
| `mod/src/WorldBoxBridge/Reflection/VersionDetector.cs` | 65 | 全文 | 版本溯源 | 启动时算 `Assembly-CSharp.dll` SHA256；记录 Unity/WorldBox 版本 | `:25-65` |
| `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs` | 471 | 全文 | 主线程调度 | PlayerLoop 注入；30s 排队 deadline；32 动作/帧；32 per-frame job；JobSlots 泄漏风险；取消注册防泄漏 | `:42-116`、`:192-252`、`:280-351`、`:451-470` |
| `mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs` | 70 | 全文 | 并发闸 | 信号量有界；`TryEnterAsync`/`TryEnter`/`Exit`；非 IDisposable；不匹配 Exit 抛异常 | `:26-70` |
| `mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs` | 646 | 全文 | 神力动作核心 | 参数校验；委托解析/选择；笔刷设置恢复；单次/脉冲路径；四类停止守护；25s 预算；部分聚合 | `:38`、`:157-340`、`:342-425`、`:459-590` |
| `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs` | 95 | 全文 | 纯函数策略 | 委托选择矩阵；radius 1–50；与游戏内优先级一致 | `:27-94` |
| `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateFields.cs` | 112 | 全文 | 委托读取 | 按具体类型缓存 5 个委托字段；Snapshot readonly struct | `:46-111` |
| `mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs` | 46 | 全文 | 纯函数算法 | 1–200 脉冲；线性插值 Round | `:12-46` |
| `mod/src/WorldBoxBridge/Commands/Action/ActionPermissions.cs` | 39 | 全文 | 权限常量 | PaintTile/InvokePower=ActionGlobal；Spawn=ActionFaction\|ActionGlobal；漂移教训 | `:8-38` |
| `mod/src/WorldBoxBridge/Commands/Action/SpawnCommand.cs` | 285 | 全文 | 生成动作 | `spawnNewUnit` 8 参调用；重载按参数匹配；计数 1–100；资产预校验；全部失败报 GAME_REJECTED | `:104-269` |
| `mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs` | 254 | 全文 | 地形动作 | 欧氏圆盘逐格 `setTileType`/`setTopTileType`；最大半径 200；越界/空计 skipped | `:94-253` |
| `mod/src/WorldBoxBridge/Commands/Read/GetWorldStateCommand.cs` | 92 | 全文 | 世界快照 | 维度/seed/tick/暂停/管理器 Count/MapStats 终身计数 | `:37-91` |
| `mod/src/WorldBoxBridge/Commands/Read/GetTileCommand.cs` | 114 | 全文 | 瓦片读取 | `main_type/top_type/Height/_units`；描述声称的 kingdom/city 未返回 | `:70-109` |
| `mod/src/WorldBoxBridge/Commands/Read/ListKingdomsCommand.cs` | 118 | 全文 | 王国读取 | `isAlive`、`wild` 过滤、king/capital/cities/units 投影；不过滤迷雾 | `:59-117` |
| `mod/src/WorldBoxBridge/Commands/Read/ListCitiesCommand.cs` | 113 | 全文 | 城市读取 | `isRekt` 过滤；按 kingdom 迷雾过滤；buildings/units 计数 | `:70-111` |
| `mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs` | 248 | 全文 | 演员查询 | 全量扫描+race/kingdom/rect/alive 过滤+分页；limit 500/5000；迷雾 | `:92-247` |
| `mod/src/WorldBoxBridge/Commands/Read/GetUiStateCommand.cs` | 68 | 全文 | UI 状态 | 无权限门；聚合 UiStateReport | `:48-67` |
| `mod/src/WorldBoxBridge/Commands/Read/UiStateReport.cs` | 69 | 全文 | 纯逻辑 | effective_paused 的 coalesce 层级与最坏答案理由 | `:52-67` |
| `mod/src/WorldBoxBridge/Commands/Read/ScreenshotCommand.cs` | 183 | 全文 | 截图/渲染 | CaptureScreenshotAsTexture；RenderTexture Blit 降采样；立即 Destroy；`ReadAll` 门 | `:80-182` |
| `mod/src/WorldBoxBridge/Commands/Read/ScreenshotScaler.cs` | 83 | 全文 | 纯逻辑 | 等比 Fit 不放大；默认 1280/q80；格式归一 | `:45-83` |
| `mod/src/WorldBoxBridge/Commands/Control/PauseCommand.cs` | 96 | 全文 | 暂停控制 | `Config.paused` 读写；返回 previous；暂停/恢复分两个类 | `:41-96` |
| `mod/src/WorldBoxBridge/Commands/Control/SetSpeedCommand.cs` | 140 | 全文 | 速度控制 | 资产预校验列出全部合法 id；`Config.setWorldSpeed(string,bool)`；返回 multiplier/previous | `:88-129` |
| `mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs` | 149 | 全文 | 世界生成 | `setMapSize`+`generateNewMap`；zone 2–16、64 格；异步 scheduled | `:14-24`、`:96-147` |
| `mod/src/WorldBoxBridge/Commands/Control/SaveWorldCommand.cs` | 151 | 全文 | 存档 | 路径解析；Width>0 与 !worldLoading 预检；`saveWorldToDirectory` | `:89-149` |
| `mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs` | 222 | 全文 | 读档 | 唯一 false 且调游戏的命令；bytes_b64 优先；线程归属注释；异常到错误码映射 | `:40-56`、`:93-221` |
| `mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs` | 224 | 全文 | 安全读取 | stat-before-open；0 字节/256MiB 拒绝；撕裂读；分块读与 int 上限 | `:43-224` |
| `mod/src/WorldBoxBridge/Commands/Control/SavePathResolver.cs` | 210 | 全文 | 路径安全 | GetFullPath 解析后包含判定；不解析 symlink；map.wbox/wbax/json 顺序 | `:25-94`、`:112-202` |
| `mod/src/WorldBoxBridge/Commands/Control/GameSavePaths.cs` | 60 | 全文 | 启动采样 | persistentDataPath 主线程采样；volatile；测试重置 | `:23-56` |
| `mod/src/WorldBoxBridge/Commands/Control/DismissWindowCommand.cs` | 59 | 全文 | 窗口关闭 | AdvanceTime 门；WindowDismissal 结果映射 | `:37-58` |
| `mod/src/WorldBoxBridge/Commands/Control/WindowDismissal.cs` | 65 | 全文 | 纯逻辑 | 先读窗口 id 再 hideAll；DismissResult 三态 | `:10-65` |
| `mod/src/WorldBoxBridge/Commands/Discovery/ListPowersCommand.cs` | 132 | 全文 | 神力发现 | 附加字段；用 selector 探针推导 supports_radius/is_toggle；单项失败不影响列表 | `:22-29`、`:59-131` |
| `mod/src/WorldBoxBridge/Commands/Discovery/ListActorsCommand.cs` | 53 | 全文 | 演员发现 | 附加字段 race/subspecies/asset_type/base_health/base_damage/base_speed/water_walking | `:15-52` |
| `mod/src/WorldBoxBridge/Commands/Discovery/ListTilesCommand.cs` | 50 | 全文 | 瓦片发现 | 附加字段 color_hex/edge_color_hex/has_biome_tags/force_edge_variation | `:15-49` |
| `mod/src/WorldBoxBridge/Commands/Discovery/ListSpeedsCommand.cs` | 68 | 全文 | 速度发现 | 附加 multiplier/ticks/sonic/render_skip；返回 current | `:20-66` |
| `mod/src/WorldBoxBridge/Commands/Meta/ObjectiveStatusCommand.cs` | 117 | 全文 | 目标/记分板 | 返回声明目标+活王国指标；不评分；不过滤迷雾 | `:44-116` |
| `mod/src/WorldBoxBridge/Commands/Bus/SendMessageCommand.cs` | 123 | 全文 | 消息发送 | SendMessage 门；广播需 SendBroadcast；返回 seq/recipients | `:63-110` |
| `mod/src/WorldBoxBridge/Commands/Bus/RecvMessagesCommand.cs` | 102 | 全文 | 消息收取 | 默认 50/硬上限 500；非破坏；next_cursor | `:64-101` |
| `mod/src/WorldBoxBridge/Session/SessionLoader.cs` | 200 | 全文 | 会话加载 | agents.json 解析/回退；role 别名；kingdom_claim id:/auto:；objectives；partial_intel 默认按场景 | `:39-199` |
| `mod/src/WorldBoxBridge/Session/Session.cs` | 68 | 全文 | 会话 | 单例；自动建 MessageBus；turn_based 需 TurnOrder；ContextFor | `:14-68` |
| `mod/src/WorldBoxBridge/Session/Agent.cs` | 31 | 全文 | 代理 | Id/Token/Role/ClaimedKingdomId/Permissions/Objectives/LastSeenUtc | `:5-31` |
| `mod/src/WorldBoxBridge/Session/AgentRole.cs` | 26 | 全文 | 角色枚举 | God/FactionPlayer/Observer/Narrator + wire string | `:3-26` |
| `mod/src/WorldBoxBridge/Session/Permission.cs` | 60 | 全文 | 权限位 | 10 个位与角色默认组合 | `:5-60` |
| `mod/src/WorldBoxBridge/Session/RequestContext.cs` | 113 | 全文 | 请求上下文 | readonly struct；Require/RequireAnyOf；CanSeeKingdom 四层判断；Legacy 工厂 | `:15-113` |
| `mod/src/WorldBoxBridge/Session/AgentRegistry.cs` | 89 | 全文 | 鉴权 | 线性扫描 + FixedTimeEquals 常量时间；legacy 单 God | `:17-89` |
| `mod/src/WorldBoxBridge/Session/TurnOrder.cs` | 78 | 全文 | 回合轮转 | 单锁读写；Advance 取模；IsCurrentlyActive | `:19-77` |
| `mod/src/WorldBoxBridge/Session/MessageBus.cs` | 171 | 全文 | 消息总线 | 单锁；每箱 200 drop-oldest；总线级 seq；广播扇出；非破坏 Recv | `:20-171` |
| `mod/src/WorldBoxBridge/BridgeConfig.cs` | 117 | 全文 | 配置 | BepInEx ConfigFile；token 48 字符；loopback 断言；并发范围 1–32 | `:16-117` |
| `mod/src/WorldBoxBridge/AssetSuggester.cs` | 79 | 全文 | 纯逻辑 | Levenshtein 两行 DP；top-5 排序（距离、字典序） | `:12-78` |
| `mod/src/WorldBoxBridge/WorldBoxBridge.csproj` | 33 | 全文 | 构建 | net462；版本 0.6.0；Unity 参考程序集仅编译期 | `:1-33` |
| `mod/Directory.Packages.props` | 37 | 全文 | 依赖治理 | 版本钉死原因（Newtonsoft 13.0.2、Unity 2022.3.60、BepInEx 5.4.21） | `:7-35` |
| `mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj` | 55 | 全文 | 测试基建 | 不引用 Mod 工程；26 文件链接清单；net8 | `:9-52` |
| `server/src/worldbox_mcp/server.py` | 61 | 全文 | MCP 服务器 | MCPServer 工厂；instructions；6 类工具注册 | `:25-61` |
| `server/src/worldbox_mcp/client.py` | 129 | 全文 | HTTP 客户端 | httpx 异步；35s；Bearer；错误信封解码；token 覆盖 | `:25-129` |
| `server/src/worldbox_mcp/config.py` | 175 | 全文 | 配置发现 | 环境变量→Steam 候选目录→cfg 解析→默认；token 不默认快速失败 | `:29-175` |
| `server/src/worldbox_mcp/errors.py` | 77 | 全文 | 错误映射 | BridgeError/TransportError 继承 ToolError；did_you_mean 拼接 | `:21-77` |
| `server/src/worldbox_mcp/transport.py` | 41 | 全文 | 传输 | stdio 或 Streamable HTTP；关闭时 shield client.aclose | `:19-41` |
| `server/src/worldbox_mcp/__main__.py` | 113 | 全文 | CLI | --http/--self-check/--no-bridge-required；启动流程不调 capabilities | `:34-109` |
| `server/src/worldbox_mcp/tools/read.py` | 149 | 全文 | 读工具 | 7 个 read 工具 schema/描述；screenshot 返回 ImageContent+TextContent | `:27-149` |
| `server/src/worldbox_mcp/tools/action.py` | 128 | 全文 | 动作工具 | 3 原语薄封装与长描述 | `:21-128` |
| `server/src/worldbox_mcp/tools/control.py` | 120 | 全文 | 控制工具 | 7 个控制工具 | `:17-120` |
| `server/src/worldbox_mcp/tools/discovery.py` | 73 | 全文 | 发现工具 | 4 个 list 工具 | `:17-73` |
| `server/src/worldbox_mcp/tools/meta.py` | 105 | 全文 | Meta 工具 | health/capabilities/whoami/session_info/turn_advance/objective_status | `:17-105` |
| `server/src/worldbox_mcp/tools/bus.py` | 58 | 检索（核对 tool 名与 client.call） | Bus 工具 | worldbox_send_message/recv_messages 映射到 send_message/recv_messages | `:27`、`:44`、`:47`、`:58` |
| `examples/scenarios/ecology_smoke.py` | 174 | 全文 | 端到端演示 | 八阶段：观察→发现→造地形→生成→闪电→等待→统计→截图总结 | `:48-170` |

## 未读文件与原因

- `mod/tests/WorldBoxBridge.Tests/*Tests.cs`（15 个测试类）：只读 csproj 与测试文件名/用例数，未逐个读测试体；测试体是纯逻辑断言，报告结论已由源码本身支撑。
- `docs/install/*`（8 篇）、`docs/contributing.md`、`docs/changelog.md`：安装/贡献说明，对自研架构价值低；`docs/development.md` 仅读到 150 行（后续为发布/生成流程细节）。
- `scripts/*.py|ps1|sh`（`gen-docs.py`、安装脚本等）：只通过文档与 CLAUDE.md 了解职责，未读实现；报告未对其内部算法下结论。
- `.github/workflows/*.yml`、`dependabot.yml`、issue 模板：未逐行读；CI/兼容监控行为仅引用 `CLAUDE.md` 与 `docs/compatibility.md` 的自述并已标注。
- `examples/prompts/*`、`examples/scenarios/multi-agent/*`、`examples/client-configs/*`：未读（示例素材，非核心实现）。
- `server/tests/*`、`mod/tests` 各测试文件：只确认存在与用途；未读断言细节。
- `mod/src/WorldBoxBridge/Commands/Meta/{WhoAmICommand,SessionInfoCommand,TurnAdvanceCommand}.cs`、`Session/Objective.cs`、`Http/ErrorEnvelope.cs`、`Commands/Action/BridgeRejectionException.cs`：通过清单/调用点了解职责，未逐行读全文。
- `mod/Directory.Build.props`、`mod/NuGet.config`、`mod/WorldBoxBridge.sln`、`mkdocs.yml`、`release-please-config.json`、`LICENSE`（仅确认 MIT）、`CONTRIBUTING.md`、`SECURITY.md`：构建/仓库杂项，未精读。
- 原因：这些文件不属于本次目标（WorldBox 内部对象模型、反射桥/线程/工具设计、自研可迁移设计）的核心证据；未读不代表其无价值，已在 REPORT §1.6 与 §14 标注覆盖状态。
