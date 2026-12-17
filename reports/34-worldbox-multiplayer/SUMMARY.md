# 34-worldbox-multiplayer 精炼摘要

- 项目：WorldBox True Multiplayer（WorldBox Multiplayer / WBMP） | 来源：https://github.com/AlizerUncaged/worldbox-true-multiplayer | commit：`547be84133d7c5d1329a7b421eb1c0688b260817`（2026-11-11，单提交快照） | 许可证：MIT
- 技术栈：客户端 = NeoModLoader 编译型 Mod（.NET Framework 4.8、Unity、HarmonyLib、Newtonsoft.Json、LiteNetLib 1.3.1）；服务端 = .NET 10 控制台（LiteNetLib UDP、Kestrel TCP、SQLite/MongoDB） | 规模：202 文件 / 5.06 MB；89 个 `.cs`，自有 C# 约 12,588 行，第三方 GLTFUtility 约 3,368 行；`MirrorManager.cs` 2,847 行、`GameHooks.cs` 978 行
- 架构范式：闭源 OOP 游戏 + Harmony AOP 钩子 + 中心 `MirrorManager` 协调器 + 通用 `MirrorMessage` 信封协议 + 无状态中继服务器；不是 ECS，也不是确定性帧同步
- 一句话定位：给闭源单机上帝模拟游戏 WorldBox 外挂一套“单权威主机（King/Owner）模拟、其余玩家（Follower）镜像表现”的实时联机层，中继服务器只管账号、房间、权限与转发
- 成熟度：Beta/持续开发中（依据：README 徽章 `status-beta`、`Protocol WBMP/4`、大量注释记录失败修复与待办；单提交无法看发布频率；存在明显未竟项如世界不持久化、晋升 epoch 隐患）

## 五大精华
1. **权威主机镜像而非服务端重模拟 / 锁定步**：服务端只做路由（King 消息→全员，Follower 消息→仅 King），King 跑唯一真实模拟，Follower 复用游戏对象与渲染但关闭 AI/伤害/建造/地形/火等写入口（`docs/ARCHITECTURE.md:23-32`；`src/Server/Net/GameServer.cs:327-349`；`src/Client/Mirror/GameHooks.cs:680-702`）。
2. **三层同步：事件 + 分档差分 + 30 秒对账**：离散变化用 Harmony 钩子即时发；无钩子的连续值按 100ms 动画、500ms 年龄/结构/时代、1s 体征+actor 记录补丁分档；30 秒清基线并发存活名单，客户端删多余、请求缺失实体（`src/Client/Mirror/MirrorManager.cs:2240-2245,2453-2517`）。
3. **Actor 记录字段级 Patch + 轮转预算**：旧版每秒全量 JSON 会打满通道、客户端落后数分钟；现每 actor 每 30 秒滚动全量、每秒最多轮转 60 个 actor、只发变化字段，stats 由 King 直接下发（`MirrorManager.cs:2310-2407,2429-2448`）。
4. **快照切换标记 + 分块缓冲重放**：King 用游戏存档管线 `SaveManager.currentWorldToSavedMap().toZip()` 生成 zlib JSON 世界，先在可靠流发 `SnapshotMark{transferId,target}`，再走独立 channel 1 分 48KB 块发送；Follower 重组后等 WorldLoader 空闲再整世界加载，期间把实时消息拷贝入缓冲并按序重放（`MirrorManager.cs:812-910,2657-2801`；`src/Shared/Protocol/Packets.cs:336-355`）。
5. **Follower 被动模拟与晋升自愈**：Follower 只跑移动插值/动画/建筑/掉落物/弹道/特效/云漂移/城市统计等视觉子集；晋升为 King 时执行 `RaiseIdCounters`、清理脏 zone 建筑、重置 AI、清销毁队列与悬空链接，避免 id 撞车导致世界冻结（`GameHooks.cs:786-861`；`MirrorManager.cs:1994-2017,2121-2154`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **单写者权威 + 意图/事件分离**：Follower 的上帝能力点击只发 GodPower 意图，King 执行后广播结果；冲突由单写者全序消解（`GameServer.cs:335-349`；`MirrorManager.cs:313-353,951-954`）。
- [Must] **世界代际 Epoch 门控**：同步包携带 `Epoch`，接收端丢弃不匹配消息，未加载快照前 `_appliedEpoch=0` 不应用任何镜像（`src/Shared/Protocol/Packets.cs:267-279`；`MirrorManager.cs:930-937`）。
- [Must] **快照与实时流分离 + 传输中缓冲重放**：快照走独立通道/独立重组状态，`SnapshotMark` 之后的实时消息暂存并在加载后重放（`NetProtocol.cs:25-35`；`MirrorManager.cs:878-910,2668-2693`）。
- [Should] **实体 id 权威分配 + 晋升时校正本地分配器**：Follower 以 King id 创建对象；晋升前 `RaiseIdCounters()` 扫描各 Manager 最大 id 推进 `MapStats.id_*`（`MirrorManager.cs:1087-1116,2121-2154`）。
- [Should] **服务端单线程状态 + 重活后台队列 + 管理面回投**：网络轮询线程独占总房间状态无需锁，PBKDF2/DB 在专用线程，Kestrel 管理调用经 `OnMain/OnDb` 排队（`src/Server/Net/GameServer.cs:36-38,74-82`；`GameServer.Admin.cs:58-71`）。

## 避坑与不要照抄 Top 3
- **不要把周期性全量快照当兜底**：每次快照是整世界重载，破坏性大到作者直接把 `PeriodicSnapshotSeconds` 设为 0，仅在入房/手动/换世界时发送（`MirrorManager.cs:155-159`）。
- **不要在 Follower 上“只关 AI”而保留其他模拟写入口**：本地溺水/饿死/爆炸/火/地形会让世界分叉；必须逐入口用 Prefix 拦截（`GameHooks.cs:618-625,687-702`；`MirrorManager.cs:1171-1175`）。
- **不要直接复用游戏 JSON 设置做补丁合并，也不要用 `string.GetHashCode()` 当稳定指纹**：前者会把缺省字段重置、给列表翻倍（需 `Replace+Include`），后者只适合同进程基线（`MirrorManager.cs:1871-1893,731-734`）。

## 独特亮点（其他项目没有的）
- **不改闭源游戏也能同步“几乎一切”**：通过约 94 处 Harmony patch 覆盖生成、生育、移动、战斗、地形、建筑、王国/城市/文化/宗教/家庭/军队、法律、天气、时代、日志与弹道，并用反射注册表 `ObjReg` 把 12 类结构对象统一成 Data JSON + 游戏自身 `loadObject/setData/loadCity`（`MirrorManager.cs:578-632`；`GameHooks.cs:24-391`）。
- **把“自愈”做成同步协议的一部分**：PendingStatuses/PendingMembers、每秒 `RelinkActorsFromData`、`LinkObjectRefs`、`ClearDanglingLinks`、30 秒 Roster 对账与 `ActorRequest` 补发（`MirrorManager.cs:1223-1239,1333-1505,1405-1420,2474-2528`）。
- **面向第三方 Mod 的 King-Authority SDK**：`WbmpApi.IsAuthority/ApplyingRemote` 与命名通道，通道消息只做 King→Followers / Follower→King 的单向路由，不自动广播 Follower 原始请求（`src/Client/Api/WbmpApi.cs:23-122`）。
- **双开实例自动化验证基建**：Debug 构建每实例绑定 8750+ REST 控制桥，可在主线程驱动生成/神力/建房，并读取 `/actors /meta /traffic` 做 King/Follower 对比（`src/Client/Dev/DevRestServer.cs:20-58`；`docs/wiki/Extending-the-Mod.md:94-116`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 确定性帧同步要求每端重放全部模拟与随机数，闭源/复杂模拟很难保证；对自研上帝模拟，**“单权威模拟端 + 事件镜像 + 按需增量快照”**是更稳妥的第一阶段路线，后期可演进为服务端权威。
- 世界状态同步不要按帧全量轮询；应把**离散事件（变化时发）与连续标量（按档差分）分开**，并为每条通道设预算上限（如每帧批量、每秒轮转 N 个实体）。
- 入房/重同步的正确性关键不是快照本身，而是**快照期间的实时变更如何不丢不乱序**：需要“切换标记 + 缓冲 + 加载完重放 + epoch 门控”四件套。
- 权威主机模式必须配套**主机迁移协议**：id 分配器、AI 状态、脏引用、待销毁队列、时钟/epoch 都要能接管；仅把角色置为 Owner 还不够。
- 自研若做正式公网服务，应把本项目缺的部分补上：**世界持久化、服务端命令合法性校验、登录/建房限流、协议版本协商与自动化双端一致性测试**。

## 局限与未验证项
- 仓库不含 WorldBox 本体源码/程序集；游戏内部 AI、寻路、世界生成、反射方法签名仅能信任 `docs/ARCHITECTURE.md` 与 `docs/EVENTS.md` 的反编译自述，未独立复验。
- 未构建/运行；带宽、延迟、1000+ 单位与弱网表现未实测；作者注释中的性能数字（MB/s、落后数分钟）为自述。
- 文档与代码有漂移（`docs/ARCHITECTURE.md` 写 net8/Mongo、实际 net10/SQLite；`EVENTS.md` 大量 `[planned]` 已实现）；官方默认地址为 csproj 中 `:50001`，README 写 40441。
- 房主继承后 `_epoch` 未继承 `_appliedEpoch`，[推断] 原 King 换过世界后新 King 的广播会被其它 Follower 丢弃；世界不持久化、无服务端防作弊、无登录限流、无自动化测试工程。

## 关键源码路径
- `docs/ARCHITECTURE.md:23-32` — 权威主机/中继拓扑总纲
- `src/Server/Net/GameServer.cs:327-349` — `OnMirror` King 路由与冲突收束
- `src/Server/Rooms/RoomManager.cs:147-181` — 房主离开继承
- `src/Shared/Protocol/Packets.cs:267-279` — `MirrorMessage` 信封
- `src/Shared/Protocol/Enums.cs:31-183` — `MirrorKind` 0–37
- `src/Client/Mirror/GameHooks.cs:786-861` — 被动模拟子集
- `src/Client/Mirror/MirrorManager.cs:390-431` — Spawn 全量 ActorData 广播
- `src/Client/Mirror/MirrorManager.cs:2310-2448` — 轮转 Patch/Vitals 预算
- `src/Client/Mirror/MirrorManager.cs:2657-2801` — 分块快照与加载切换
- `src/Client/Mirror/MirrorManager.cs:1994-2154` — 晋升自愈与 id 计数器
- `src/Client/Api/WbmpApi.cs:23-122` — 第三方 Mod 联机 SDK

## 置信度与推荐精读指数
- 置信度：高（协议、服务端、客户端同步主链路与 UI 入口均读全文并有精确行号；仅闭源游戏内部为未复验的下游依赖） | 精读指数：★★★★★ | 原文报告：`reports/34-worldbox-multiplayer/REPORT.md`（中文约 16,000 字）
