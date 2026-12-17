## 4. 实体、AI 与任务系统

### 4.1 实体标识：King 的 id 就是全局 id

WorldBox 的 `Actor` 有 `long id`（`BaseSystemData.id`），文档明确说游戏本地 `MapStats.getNextId` 分配 id、跨机必然冲突，因此“服务端/King 必须拥有 id 分配，客户端重映射”（`docs/ARCHITECTURE.md:104-107`）。代码的实际做法不是“重映射成新 id”，而是**让 Follower 用 King 的 id 创建对象**：

- King 广播 `SpawnMsg{SubId, SubspeciesJson, ActorJson, SubSapient}`，其中 `ActorJson` 是 `ActorData` 的 JSON，`loadObject(actorData)` 保留原 id（`src/Client/Mirror/MirrorManager.cs:390-431,1087-1129`）。
- Follower 维护 `Dictionary<long, Actor> _kingToLocal`，`Resolve(kingId)` 先查映射，再回退 `World.world.units.get(kingId)`（`MirrorManager.cs:38,1987-1991`）。因为 `loadObject` 用相同 id，映射只是加速表；快照加载后清空该表，后续 spawn 重新填充（`MirrorManager.cs:872`）。
- 晋级为 King（或离开房间）后，Follower 本地 `map_stats.id_*` 计数器从未推进，首个新对象会复用已有 id，导致 `addBuilding` 半失败、城市每 tick 抛异常世界冻结（`MirrorManager.cs:1994-2000` 注释）。修复在 `CheckLeftFollower → RaiseIdCounters()`：遍历 `MapBox` 上所有 `BaseSystemManager` 字段，按其 `type_id` 找 `MapStats.id_<type>`（`statuses` 特判为 `id_status`），把计数器推到该管理器 `dict` 最大 id + 1（`MirrorManager.cs:2004-2017,2121-2154`）。

### 4.2 生成、击杀、销毁的“最小状态转移”

- **生成**：两个钩子覆盖不同来源——`ActorManager.createNewUnit`（玩家/神迹生成）与 `ActorManager.createBabyActorFromData`（村庄生育，注释指出不钩它会导致 Follower 城市人口为 0）（`src/Client/Mirror/GameHooks.cs:56-65,490-503`）。King 的 spawn 被刻意**延迟一帧**：创建钩子触发时游戏尚未完成 subspecies/city/traits 赋值，立即发送的 `ActorData` 在 Follower 加载会 `sub=-1` 或缺 asset（`MirrorManager.cs:367-387`）。发送前调用 `actor.prepareForSave()` 填充只有存档时才填的 `asset_id/coordinates/equipment/profession/home` 等字段（`MirrorManager.cs:392-401`）；若同时携带子系统 `SubspeciesData` 就先 `subspecies.loadObject` 再 load Actor（`MirrorManager.cs:1093-1116`）。
- **死亡**：King 的 `Actor.die` postfix 只发 `DeathMsg{KingId}`（`GameHooks.cs:83-84,632-635`）。Follower **不调用完整 `die()`**，只调 `setAlive(false)` 并补 `BattleKeeperManager.addUnitKilled(a)`（为击杀图标/计数器）；原因是完整 `die()` 的退建筑、掉装备、王国/城市变更等副作用会在镜像状态上抛异常，造成“走动的尸体/blob”（`MirrorManager.cs:1167-1195`）。Follower 本地 `die()` 与 `getHit()` 都被 Prefix 拦截，除非处于 `ApplyingRemote` 回放神力的瞬间（`GameHooks.cs:76-84,687-702`）。
- **销毁**：King 的 `ActorManager.destroyObject`（尸体腐烂/清理）发 `ObjectRemove{ActorRemoveKind=10, id}`；Follower 走游戏自己的延迟销毁契约 `scheduleDestroyOnPlay` → `_to_destroy_objects`，由被动模拟的 `units.checkObjectsToDestroy` 执行完整清理（带 trait on-remove 与城市清理），而不是直接 `destroyObject`（`GameHooks.cs:121-126,638-641`；`MirrorManager.cs:1508-1529`）。

### 4.3 AI 抑制与表现驱动

- **AI 决策抑制**：`Actor.b6_updateAI` Prefix 在 Follower 上返回 false（`GameHooks.cs:226-227,680-685`）；`Actor.updateStats` 在 Follower 上也被抑制，因为 Follower 的 subspecies 基因组不完整，自行计算会得到 `stats["health"]≈0 → maxHealth=1`，把同步来的血量钳到 1（`GameHooks.cs:278-283,768-774`）。
- **移动**：King 钩 `Actor.moveTo(WorldTile)` 的 postfix，把每 tile 步进收集进 `_pendingMoves`，`Pump` 每帧编成一批 `MoveMsg{KingId,X,Y}` 发送（`GameHooks.cs:102-104,505-508`；`MirrorManager.cs:145-148,291-297,2210-2215`）。Follower `ApplyMoveBatch` **不是**调 `moveTo`，而是把目标 tile 追加进 actor 的 `current_path`，必要时 `updatePathMovement()` 起步，使游戏 `updatePathMovement` 连续走节点；注释记录了早期 `moveTo` 逐 tile 回放导致“冲到一格就停、等下一包、看起来极慢”的失败（`MirrorManager.cs:1131-1165`）。
- **战斗表现**：`Actor.getHit` 在 King 上发 `HealthMsg{Id,Health}`，Follower 只写 `ActorData.health`（`GameHooks.cs:118-119,526-529`；`MirrorManager.cs:1215-1221`）。`Actor.spawnSlash` 在 King 上按帧批处理发 `SlashMsg`，Follower 调 `a.spawnSlash(...)` 并反射 `punchTargetAnimation` 做朝向后仰/翻转（`GameHooks.cs:270-276,725-731`；`MirrorManager.cs:300-309,1751-1774`）。
- **动画与任务**：Follower AI 被抑制后 `ai.task`/`ai.action`/`timer_jump_animation` 不会自然变化，因此 King 每 100ms 扫描所有存活单位，只对 `anim/task/jumping` 变化者发 `AnimMsg`（跳跃只发上升沿）；Follower 把共享的 `AssetManager.tasks_actor` 资产塞回 `ai.task`（驱动镐/斧/锤等手工具叠层），把缓存的合成 `BehaviourActionActor`（`force_animation=true; force_animation_id=...`）塞到 `ai.action`，并仅在 actor 的 `animation_container.sprites` 真含该动画时才设置，避免 `calculateMainSprite` 的 `KeyNotFound` 渲染风暴（`MirrorManager.cs:2248-2308,1678-1747`）。
- **弹道**：King 钩 `ProjectileManager.spawn` 广播 `ProjectileMsg`（若处于 `InGodPower` 则跳过，因神力回放会自行生成）（`GameHooks.cs:229-243,733-741`；`MirrorManager.cs:547-563`）。Follower `ApplyProjectile` 重新 `projectiles.spawn`，并保证有非空 `kingdom`（`updateProjectiles` 用 kingdom 作字典键，`checkCollision` 解引用 `kingdom.asset`，空会异常风暴），找不到就用 `AnyKingdom()` 兜底（`MirrorManager.cs:1629-1667`）。Follower 的 `Projectile.checkHitOnNearbyUnits` 被替换为纯高度判定（空中 `Continue`，落地 `Miss`），不产生本地伤害/格挡（`GameHooks.cs:743-753`）。
- **状态效果/装备/改名/特质**：`addStatusEffect` 与 `StatusManager.removeObject` 双钩（注释说明只在 `finishStatusEffect` 钩会漏掉自然到期，导致怀孕等状态卡在 Follower 上、晋升后一次性分娩数百婴儿）；`ActorEquipment.setItem` 发 `ItemJson`；`NanoObject.setName` 发 `RenameMsg`；`addTrait/removeTrait` 发 `TraitMsg`（`GameHooks.cs:67-70,128-142,520-524,544-553,608-616`；`MirrorManager.cs:1241-1258,1260-1273,1798-1806,1820-1826`）。不存在的 actor 的状态消息进 `_pendingStatuses` 最多等 5 秒重试，因为 King 的 spawn 晚一帧而出生状态立即发出（`MirrorManager.cs:1223-1239`）。
- **磁铁拖拽**：`Magnet.magnetAction` 读本地鼠标，无法用 `clickedFinal` 回放；Follower 本地继续跑磁铁做即时反馈，同时每 50ms 节流上报 `MagnetDrag`，King 的 `RemoteMagnet` 按发送者维护会话：3 格半径拾取（最多 80 单位）、每帧绕目标旋转收拢、0.45 秒无消息自动放下并施加 `magnetized` 状态（`GameHooks.cs:44-48,475-482`；`RemoteMagnet.cs:25-27,47-63,92-158`）。

### 4.4 寻路与空间查询

寻路/空间索引本体在 WorldBox 程序集内，本仓库不含其算法。可验证的只是同步侧接口：King 以 `moveTo` 的逐格提交作为移动事件源（`GameHooks.cs:102-104`），Follower 复用游戏的 `current_path` + `updatePathMovement`（`MirrorManager.cs:1144-1159`）；磁铁拾取用圆形半径扫描 `World.world.GetTile(x,y)` 再 `tile.doUnits`（`RemoteMagnet.cs:66-89`）。[推断] 完整路径规划与 actor 可见性批处理仍由游戏原代码在 King 上执行，Follower 的 `calculateVisibleActors` 只是渲染所需；同步层不缓存也不干预寻路结果。

### 4.5 本章关键发现（锚点）

1. **实体身份由权威主机的 id 唯一决定**，Follower 用 `loadObject` 以原 id 重建，并在晋级时用 `RaiseIdCounters()` 校正本地 id 计数器（`MirrorManager.cs:1087-1116,1994-2017,2121-2154`）。
2. **King 的 AI 与随机决策只跑一份**，Follower 通过 `b6_updateAI`/`updateStats`/`die`/`getHit` Prefix 切断所有会分叉的本地决策与伤害入口（`GameHooks.cs:680-702,768-774`）。
3. **移动与战斗是事件驱动的“每帧批量”**，而非每 tick 位置轮询；早期逐 tile `moveTo` 回放导致卡顿的失败已写进代码注释并改为喂 `current_path`（`MirrorManager.cs:1131-1165`；`Enums.cs:57-62`）。

## 5. 宏观系统

### 5.1 通用结构对象注册表（12 种结构对象 + ActorRemove 子类）

WorldBox 的王国/城市/战争/同盟/阴谋/宗教/文化/语言/建筑/氏族/家庭/军队等系统对象都带一个可序列化的 `*Data`，并在各自 Manager 里由 `loadObject(data)` 创建。同步层构建了 `ObjReg` 注册表（`MirrorManager.cs:127-133,578-632`）：

| Kind | 对象 / Data | Manager 来源 | 首次创建钩子 | 原地更新方式（已存在时） |
|---|---|---|---|---|
| 1 | `Kingdom` / `KingdomData` | `World.world.kingdoms` | `KingdomManager.makeNewCivKingdom` | `Kingdom.setData(data)`（避免 `load2` 用旧 kingID 重链） |
| 2 | `City` / `CityData` | `World.world.cities` | `CityManager.newCity` | `City.loadCity(data)`（重放领地 zones/名/统计） |
| 3 | `War` / `WarData` | `World.world.wars` | `WarManager.newWar` | `MetaObject.loadData(data)` |
| 4 | `Alliance` / `AllianceData` | `World.world.alliances` | `AllianceManager.newAlliance` | `loadData` |
| 5 | `Plot` / `PlotData` | `World.world.plots` | `PlotManager.newPlot` | `loadData` |
| 6 | `Religion` / `ReligionData` | `World.world.religions` | `ReligionManager.newReligion` | `loadData` |
| 7 | `Culture` / `CultureData` | `World.world.cultures` | `CultureManager.newCulture` | `loadData` |
| 8 | `Language` / `LanguageData` | `World.world.languages` | `LanguageManager.newLanguage` | `loadData` |
| 9 | `Building` / `BuildingData` | `World.world.buildings` | `BuildingManager.addBuilding(BuildingAsset,…)` 重载 | 跳过（从不重发） |
| 20 | `Clan` / `ClanData` | `World.world.clans` | `ClanManager.newClan` | `loadData` |
| 21 | `Family` / `FamilyData` | `World.world.families` | `FamilyManager.newFamily` | `loadData` |
| 22 | `Army` / `ArmyData` | `World.world.armies` | `ArmyManager.newArmy` | `loadData` |
| 10 | 特殊 `ActorRemoveKind`（仅用于 `ObjectRemove`） | — | — | 与结构 Kind 共用编号空间，`Reg` 禁止冲突 |

> 说明：代码实际注册 12 类结构对象（Kind 1–9 与 20–22，`MirrorManager.cs:602-631`），`MemberKind` 1–8（`Enums.cs:188-199`）与 `KingdomPropKind` 1–3（`Enums.cs:201-207`）是另一层子类型，不占结构 Kind。

创建统一走 `PatchCreate`：在 Manager 中找方法名且返回类型为对应对象的重载打 postfix，再调 `OnKingObject(obj)`（`GameHooks.cs:145-167,395-406,559-563`）。删除统一走 `PatchRemove(manager.removeObject(type))`；建筑另有 `Building.startDestroyBuilding` 钩子覆盖炸弹/灾害/火烧毁路径，因为那条路径不走 `removeObject`（`GameHooks.cs:169-187,565-575`）。

序列化前必须调用对象的 `prepareForSave()`、`getData()` 或 `save()`：注册表注释指出城市/王国没有 `prepareForSave/getData`，领地和人口在 `save()` 里才写入 `CityData`，不调 `save()` 时 Follower 的城市 `zones` 为空、无领土/旗帜（`MirrorManager.cs:586-600,710-717`）。

### 5.2 成员关系、城市易主、王国属性与战争

- **成员关系**：`Actor.joinKingdom/setReligion/setCulture/joinLanguage/joinCity/setClan/setFamily/setArmy` 后置发 `MemberMsg{ActorId,Kind,TargetId}`（`GameHooks.cs:189-208`, `PatchMember` 431-439；`MirrorManager.cs:756-769,1559-1588`）。Follower 找不到 actor 或目标对象时把消息存入 `_pendingMembers` 最多 30 秒，待新对象落地时 `RetryPendingMembers()` 重试（`MirrorManager.cs:1405-1420,1559-1563`）。
- **城市易主**：`City.joinAnotherKingdom(Kingdom,bool,bool)` postfix 发 `CaptureMsg{CityId,KingdomId,Captured,Rebellion}`；Follower 调同一方法（`GameHooks.cs:210-212,582-586`；`MirrorManager.cs:1590-1599`）。
- **王国属性**：`setKing`/`setCapital`/`setColorID` 发 `KingdomPropMsg`（King→actor id；Capital→city id；Color→color id）；Follower 对 King/Capital 调 `setKing(a,false)`/`setCapital(c)`，颜色只能靠 `KingdomData` 重发（代码注释：颜色不是 granular setter）（`GameHooks.cs:214-220,588-601`；`MirrorManager.cs:778-788,1601-1617`）。
- **战争结束**：`WarManager.endWar` postfix 发 `WarEndMsg{WarId,Winner}`；Follower 调 `wars.endWar(war, (WarWinner)winner)`（`GameHooks.cs:222-224,603-606`；`MirrorManager.cs:790-795,1776-1784`）。
- **原地变更的 MarkDirty**：`City.addZone/removeZone/setCulture/setLanguage/setReligion`、`Kingdom.setCulture/setLanguage/setReligion` 以及非 Actor 的 `NanoObject.setName` 调 `MarkDirty`，当帧 flush 一次、序列化相同则跳过（`GameHooks.cs:196-208,418-429,520-524`；`MirrorManager.cs:668-691,695-743`）。
- **变更检测扫描**：没有方法可钩的原地字段（城市人口/统计等）由 `SendLongPoll` 调 `RefreshStructural`：每 2 秒扫城市/王国，每 5 秒扫文化/宗教/语言/氏族/家庭/军队/同盟/战争/阴谋；通过 `OnKingObject(o, onlyIfChanged: true)` 对序列化 JSON 的 `GetHashCode()` 与上次发送指纹对比；每 30 秒清指纹确保漏发可自愈（`MirrorManager.cs:2540-2585,2635-2655,668-671,731-737`）。注意 `RefreshStructural` 枚举的是 Manager 本身（`CoreSystemManager.GetEnumerator` 走 `_hashset`），不是其 `list` 字段（该字段由游戏 `checkLists()` 重建，Follower 上可能陈旧）（`MirrorManager.cs:2635-2653`）。
- **Follower 链接自愈**：`ApplyObject`/`LinkObjectRefs` 在重建或原地更新后补跑 `Kingdom.load2()`（链接首都/国王并设 King 职业）或 `City.loadLeader()`，并 `LinkMeta` 把 culture/language/religion 的 live 引用指向 `*Data` 中的 id；只在 live 引用确实陈旧时执行，因为 `load2/setLeader` 会 `setProfession → clearGraphicsFully`，每 500ms 执行会抖动渲染（`MirrorManager.cs:1333-1403`）。此外每秒 `RelinkActorsFromData` 遍历存活单位，按 ActorData 的 id 重新对齐 `culture/religion/language/clan/family/army/kingdom` 8 类链接并 `ClearDanglingLinks`（`MirrorManager.cs:1422-1505`）。

### 5.3 世界规则与时代宏观状态

- **世界法律**：`WorldLaws.setAgeEnabled` postfix 发 `WorldLawMsg{Id,Value}`；Follower 反射取 `MapBox.world_laws` 并调 `setAgeEnabled`（`GameHooks.cs:106-107,510-513`；`MirrorManager.cs:571-576,1808-1818`）。
- **时代**：见 §3.3；King 推 `WorldAgeMsg`（`MapStats` 的 age_id/slot/progress/duration/speed/paused/slots），Follower 写回并 `loadAge()`（`MirrorManager.cs:2587-2633`）。
- **世界日志**：`WorldLogMessageExtensions.add` postfix 发 `AnnounceMsg`（13 个字段逐字段传，因为 `WorldLogMessage` 的 `Vector2` 属性 `.normalized` 会自引用而不能 JSON）；Follower `new WorldLogMessage{...}.add()` 重建（`MirrorManager.cs:503-545`；`MirrorCodec.cs:81-90`）。

### 5.4 本章关键发现（锚点）

1. **宏观结构对象走“通用注册表 + Data JSON + 游戏自身 loadObject/setData/loadCity”**，新增一种元系统只需注册 `ObjReg` 并补创建/删除/成员钩子，而不是新增协议分支（`MirrorManager.cs:578-632`；`docs/wiki/Extending-the-Mod.md:82-85`）。
2. **原地可变字段靠哈希差分的定期结构扫描兜底**（2 s/5 s/30 s 重置基线），事件钩子只负责即时性（`MirrorManager.cs:2540-2585,2461-2469`）。
3. **Follower 的引用完整性是显式自愈系统**：PendingMembers、每秒重链、`LinkObjectRefs`、`ClearDanglingLinks` 四处共同保证“对象/成员/引用”最终一致（`MirrorManager.cs:1333-1505,1559-1588`）。

## 6. 关键数据模型与数据结构

### 6.1 协议层核心结构

**`MirrorMessage`（所有世界同步的通用信封）**（`src/Shared/Protocol/Packets.cs:267-279`）：

| 字段 | 类型 | 语义 | 布局/注意点 |
|---|---|---|---|
| `Kind` | `byte` | `MirrorKind` 0–37 | 追加新值不得重编号；旧客户端会误读未知 Kind |
| `SenderId4` | `string` | 发送者外部 Guid；C2S 被服务端覆写为 `s.Id4` | 服务端在 `OnMirror` 内 `msg.SenderId4 = s.Id4`（`GameServer.cs:331`） |
| `Epoch` | `byte` | 世界代际；0 = 尚未同步世界 | 1–255 循环，King 换世界时自增；Follower 丢弃不匹配消息（`MirrorManager.cs:930-937`） |
| `Payload` | `byte[]` | 按 Kind 由 `MirrorCodec` 编解码的不透明载荷 | `PutBytesWithLength` 前缀长度；NetPacketProcessor 单实例复用，缓存必须拷贝（`MirrorManager.cs:915-920`） |

**`MirrorKind` 分组**（`src/Shared/Protocol/Enums.cs:31-183`）：

- 操作/基础：`GodPower=0`、`SpawnUnit=1`、`Terrain=2`、`SimControl=4`、`Death=5`、`Fire=6`、`Trait=7`、`Move=8`、`WorldLaw=9`、`Time=10`、`Rename=11`、`Health=12`、`Status=13`、`Equip=14`。
- 宏观/结构：`Object=15`、`ObjectRemove=16`、`Member=17`、`Capture=18`、`KingdomProp=19`、`WarEnd=20`、`Disaster=21`。
- 轮询/纠偏：`ShortPoll=23`、`LongPoll=24`、`ExtraLongPoll=25`、`ActorResync=26`、`WorldAge=27`、`Anim=28`。
- 表现/附属：`Projectile=29`、`Slash=30`、`Plugin=31`、`Announce=32`、`Weather=33`、`MagnetDrag=34`。
- 快照/收敛：`SnapshotMark=35`、`ActorRoster=36`、`ActorRequest=37`。
- 保留：`GoTo=22`（注释 `(reserved / unused)`）、`EntityState=3`（注释说被 `Move` 取代，但服务端路由仍对 `EntityState` 用 `Sequenced`，`GameServer.cs:338-339`；`OnMirror` 没有 `EntityState` 分支，[推断] 为弃用残留）。

**`SnapshotChunk`（分块世界快照）**（`Packets.cs:336-355`）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `TargetId4` | `string` | 目标外部 id；空串 = 广播 resync（所有 Follower） |
| `TransferId` | `int` | 传输序号；新传输覆盖同受众未完成旧传输 |
| `Epoch` | `byte` | 快照代表的世界代际 |
| `Index` / `Count` | `int` | 当前块下标与总块数 |
| `TotalBytes` | `int` | 重组缓冲大小与进度显示 |
| `Data` | `byte[]` | 每块最大 `SnapshotChunkSize = 48 * 1024` 字节（`NetProtocol.cs:31-35`） |

**`SpawnMsg` / `ActorStateMsg` / `ActorStateMode` / `PollKind`**（`src/Shared/Protocol/MirrorCodec.cs:15-51`）：

- `SpawnMsg{SubId:long, SubspeciesJson:string, ActorJson:string, SubSapient:bool}`：一次创建携带完整 `ActorData` 与可选 `SubspeciesData`；`SubSapient` 是 King 对 `isSapient()` 的强制覆盖，因为基因组不同步（`MirrorManager.cs:20-22,1099-1107`）。
- `ActorStateMsg{Id:long, Mode:byte, Json:string, StatsJson:string}`：`Mode=Full(0)` 携带整份 `ActorData`，`Patch(1)` 仅携带与上次发送相比变化的字段；`StatsJson` 为 King 算好的 `Dictionary<string,float>`（`MirrorCodec.cs:31-36`）。
- `PollKind`：`Age=0(已改用 Overgrowth)`、`Health=1`、`Nutrition=2`、`Happiness=3`、`Stamina=4`、`Mana=5`、`Overgrowth=6`；注释说明 raw `age_overgrowth` 优先于派生 Age，因为发送派生年龄在跨年边界会有 1 年漂移（`MirrorCodec.cs:38-51`）。

### 6.2 客户端/服务端运行时结构

| 结构 | 字段/类型 | 语义与容器选择 | 锚点 |
|---|---|---|---|
| `Session` | `NetPeer Peer`、`string Id4`、`string Username`、`bool AuthPending`、`Room CurrentRoom`、`DateTime LastResyncRequestUtc`、`string Ip`、`DateTime ConnectedAtUtc` | 每连接状态；`GameServer._sessions` 用 `Dictionary<NetPeer, Session>`，单线程访问 | `src/Server/Net/Session.cs:7-36`；`GameServer.cs:30` |
| `Room` | `ShareableId/Name/Visibility/PasswordHash/KingId4/IsPermanent/MaxPlayers`；`Dictionary<string,Member> _members`；`LinkedList<LogEntry> _log`（`MaxLog=300`） | 成员按 id4 字典 O(1) 查；日志用链表头删保持固定 300 条；全部无锁单线程 | `src/Server/Rooms/Room.cs:30-74` |
| `Member` | `Session Session`、`RoomRole Role`；只读代理 `Id4/Username` | 房间成员与角色；角色 `Player=0/Admin=1/King=2` | `Room.cs:12-21`；`Enums.cs:4-14` |
| `RoomManager` | `Dictionary<string,Room> _rooms`（`OrdinalIgnoreCase`）、`_proc`、`_log`、`RoomSettings` | 4 位共享码；永久大厅 `0000` 起；`MaxRooms=200`、`MaxPlayersPerRoom=16` 默认 | `src/Server/Rooms/RoomManager.cs:10-52`；`appsettings.json:24-30` |
| `NetClient` | `_server:NetPeer`、`State/LoggedIn/Id4/Username/RoomId/RoomName/MyRole/Roster/RoomList/Logs`、`_rejoinRoomId/_rejoinPassword`、`_suppressAutoLogin` | 客户端会话单一实例；UI 通过事件订阅（`OnStateChanged/OnAuth/OnRoomJoined/OnRosterChanged/OnMirror/...`） | `src/Client/Net/NetClient.cs:20-87` |
| `PingHud` 静态传输状态 | `_transferPct`、`_transferLabel`、`TransferStatus` | 跨 MonoBehaviour 的静态进度条状态，供 UI 与 Dev REST 读取 | `src/Client/UI/PingHud.cs:27-28,130-147` |
| `MirrorManager` 映射/基线 | `_kingToLocal:Dictionary<long,Actor>`、`_sentObjHash:Dictionary<long,int>`、`_sentActorJson:Dictionary<long,JObject>`、`_sentStatsHash`、`_sentVitals:Dictionary<long,int[]>`、`_sentOvergrowth`、`_lastAnim`、`_pendingMoves/_pendingSlashes`、`_postSnapshotBuffer:List<MirrorMessage>` | 全部在主线程访问；`HashSet<object> _dirtyObjects` 按对象引用去重；缓冲上限 50,000 | `MirrorManager.cs:38-40,147-203,668-676,816-819,2256-2260,2320-2334` |

### 6.3 精炼代码片段：服务端 King 权威路由

```csharp
// src/Server/Net/GameServer.cs:327-349
private void OnMirror(MirrorMessage msg, NetPeer peer)
{
    var s = SessionOf(peer); if (s == null || s.CurrentRoom == null) return;
    var room = s.CurrentRoom;
    msg.SenderId4 = s.Id4;
    LogMirror(s, msg);
    var method = (MirrorKind)msg.Kind == MirrorKind.EntityState
        ? DeliveryMethod.Sequenced : DeliveryMethod.ReliableOrdered;
    if (room.KingId4 == s.Id4)
        room.BroadcastExcept(_proc, s.Id4, msg, method);   // 权威事件 → 其余所有人
    else
    {
        var king = room.GetKing();
        king?.Session.Peer.Send(_proc, msg, method);       // 玩家意图 → 仅 King
    }
}
```

**为什么这么做**：路由只需比较 `room.KingId4 == s.Id4`，服务端不理解载荷，因此新增同步类型无需改服务端；单条广播复用同一 `NetDataWriter` 写出（`Room.BroadcastExcept`，`Room.cs:131-140`），避免每成员重复序列化。

### 6.4 本章关键发现（锚点）

1. **协议信封是 `byte Kind + SenderId4 + byte Epoch + byte[] Payload`**，载荷由共享的 `MirrorCodec` 编解码，服务端对绝大多数 Kind 只转发不理解（`Packets.cs:267-279`；`MirrorCodec.cs:102-499`）。
2. **快照分块结构携带 `TransferId/Epoch/Index/Count/TotalBytes`**，可靠有序传输即可靠计数重组（`Packets.cs:336-355`；`MirrorManager.cs:199-203,2762-2801`）。
3. **所有“上次发送基线”都在 King 内存的字典里**（对象哈希、actor JSON、stats 哈希、五项体征、overgrowth、动画状态），用于差分；这些字典在快照与 30 秒重置（`MirrorManager.cs:2530-2538,2400-2405`）。

## 7. 架构范式与解耦机制

### 7.1 范式组合

这不是 ECS 项目，而是四层混合：

1. **闭源 OOP 游戏主体**（WorldBox 的 Actor/Kingdom/Manager 层次，本仓库只通过 Harmony 切面接触）；
2. **AOP 式事件采集（Harmony Prefix/Postfix/Finalizer）**：`GameHooks.Apply` 一次性 patch 数十个方法（文件内 patch 调用点 94 处，含 `PatchCreate/PatchRemove/PatchDirty/PatchMember` 辅助调用；运行日志会输出实际 `patched` 计数，`GameHooks.cs:386-388`），每个钩子只做转发，逻辑集中到 `MirrorManager.OnKing...`/`MarkDirty`；
3. **中心协调器（Facade）**：`MirrorManager` 2,847 行，同时承担采集入口、发送调度、接收分发、`ApplyX`、快照传输、自愈与错误隔离；
4. **中继服务器 + 无状态信封协议**：服务端只维护账号/房间/权限，镜像消息按角色路由。

### 7.2 解耦机制与不变量

- **“是否权威”统一由 `WbmpApi.IsAuthority` / `MirrorManager.IsKing` 判断**：`IsAuthority` 在单机为 true，联机仅 Owner 为 true；第三方 Mod 只写一个 `if (!WbmpApi.IsAuthority) return;` 即可避免各端各自改世界（`src/Client/Api/WbmpApi.cs:28-37`；`PLUGINS.md:23-36`）。
- **应用回环标志**：`ApplyingRemote`、`ApplyingSpawn`、`_applyingMove/_applyingSlash/_applyingStatus/_applyingEquip/_applyingObject/_applyingMember/_applyingCapture/_applyingKProp/_applyingLaw/_applyingRename/_applyingWeather/_applyingProjectile/_applyingDisaster/_applyingAnnounce`，以及 `InGodPower`。它们让同一个钩子在“本地真实变化”与“远端回放”两种语境下行为不同（`MirrorManager.cs:32-36,134-135,147-151,571,804`；`GameHooks.cs:456-468`）。
- **世界代际门控（Epoch）**：每个 `MirrorMessage` 带 epoch，`OnMirror` 在入口丢弃不匹配消息；新 Follower 的 `_appliedEpoch=0`，在首个快照前什么都不应用，避免污染菜单态世界（`MirrorManager.cs:163-174,930-937`）。
- **快照切换协议（SnapshotMark + 缓冲重放）**：King 序列化快照后立刻在可靠镜像流上发 `SnapshotMark{transferId,target}`，再在 channel 1 发块；Follower 收到 Mark 后把后续实时消息暂存（拷贝），快照加载完成后按序重放，期间 `_replaying=true` 绕过缓冲判断（`MirrorManager.cs:812-830,878-910,2681-2686`）。
- **插件扩展面**：`WbmpApi.RegisterChannel(channelId, handler)` / `Send(channelId, payload)` 把第三方状态包进 `MirrorKind.Plugin`；服务端仍按角色路由（King→Followers，Follower→King），`OnMirror` 里 `DispatchInternal(pm, !IsKing)`——注释强调“No automatic relay: that used to re-broadcast raw follower requests to everyone flagged as if the owner had sent them”（`WbmpApi.cs:69-122`；`MirrorManager.cs:1039-1047`）。这是一条真实被修掉的踩坑记录。
- **服务端并发模型**：主轮询线程独占房间/会话状态；数据库与 PBKDF2 在 `wbmp-auth` 单线程；管理 HTTP 线程通过 `OnMain/OnDb` 回投；没有 `lock`（`GameServer.cs:16-23,36-38`；`GameServer.Admin.cs:12-16,58-71`）。单独线程的代价是必须拷贝请求字段，因为 `NetPacketProcessor` 复用了请求实例（`GameServer.cs:188-209` 的 `string user = req.Username` 注释）。

### 7.3 新增同步项的扩展配方（代码自述）

`docs/wiki/Extending-the-Mod.md:72-92` 给出并可从代码验证的流程：

- 离散事件：追加 `MirrorKind`（只追加不重编号）→ 在 `MirrorCodec` 加载荷结构 + 编解码 → 在 `GameHooks` 加 postfix 调 `OnKingX` → `OnKingX` 只在 `Active && IsKing && !_applyingX` 时发 → `OnMirror` 加 case 与 `ApplyX`（进入时置 `_applyingX`，`finally` 复位）→ 若不兼容旧客户端则升级 `NetProtocol.ConnectKey`。
- 元系统：在 `BuildObjectRegistry` 调 `Reg(...)`（避开已占用的 1–9、10、20–22）→ `GameHooks.Apply` 里加 `PatchCreate/PatchRemove/PatchMember` → Follower 侧自动走 `ApplyObject/LinkObjectRefs/ApplyObjectRemove`。
- 无钩子的连续值：在 King 侧做“上次发送值”差分（参考 `SendVitals`、`TryBuildActorState`、`RefreshStructural`），不要周期发送未变化数据（`Extending-the-Mod.md:87-89`）。

### 7.4 本章关键发现（锚点）

1. **可扩展性的核心是“一个 Kind 一个 Codec + 一个 OnKing/Apply 对称对 + 回环标志”**，协议与服务端不需要随实体种类扩张（`Enums.cs:31-183`；`MirrorManager.cs:912-1052`；`Extending-the-Mod.md:72-80`）。
2. **结构对象进一步用反射注册表消掉重复代码**：`ObjReg` 缓存 Data 字段/方法/Manager 工厂，统一 `OnKingObject` 与 `ApplyObject`（`MirrorManager.cs:127-133,578-632,695-743,1275-1330`）。
3. **服务端通过“角色路由”天然把冲突收束到单写者**：Follower 发来的任何 `MirrorMessage` 只到 King，King 回放后的结果再广播；服务端不做载荷校验也不模拟（`GameServer.cs:327-349`）。
