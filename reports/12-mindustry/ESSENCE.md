# 12-mindustry 精华提炼卡（ESSENCE）

> 说明：每条含【机制（锚点）】【设计洞察】【可迁移模式（数据结构/接口/伪代码）】【适用边界与代价】【对自研 WorldBox-like 的落点】五个字段。共 18 条 + 3 条“警示反例”。所有锚点基于 `repos/12-mindustry` commit `19a0f40d`。

### 精华 1：编译期“组件拼装实体” + 自动生成 IO/同步/池化（`@EntityDef/@Component`）

- **机制**：48 个 `@Component` 抽象类（`core/src/mindustry/entities/comp/`）通过 `@EntityDef({Unitc.class, Mechc.class})` 组合成约 50 个实体类（`core/src/mindustry/content/UnitTypes.java:34-93`、`core/src/mindustry/entities/comp/BuildingComp.java:52-53`）。注解处理器 `EntityProcess` 做三轮：生成 `Xxxc` 接口（`annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:65-229`）→ 合并字段与 `methodBlocks` 方法体、生成 `write/read/writeSync/readSync/interpolate`、池化 `create/reset`、组索引字段 `index__<group>`、`Groups` 与 `EntityMapping`（`231-430, 590-826`）→ 第 3 轮输出 `mindustry.gen.*` 类。
- **设计洞察**：把“实体有哪些字段、怎么序列化、网络怎么读、进哪些组、有没有对象池”全部收束到一个注解声明，字段冲突在编译期就报错（`EntityProcess.java:346-348`），不会出现“加了字段忘了写存档/忘了同步”的运行时漂移；网络 `classId` 用 `classids.properties` 只增不改（`748-767`）。
- **可迁移模式**：
  ```text
  interface Component { fields; methods(self); }
  interface EntityDef { components[]; pooled: bool; serialize: bool; genio: bool; }
  EntityGroupDef { name; include[]; exclude[]; spatial; mapping; collide; update; }
  codegen round1 -> ComponentInterface (getters/setters)
  codegen round2 -> EntityClass(fields + methods + IO + pool + index fields) + Groups + EntityMapping
  ```
- **适用边界与代价**：静态组合，不能运行时增删组件；方法冲突需手工 `@Replace/@Final`（`Annotations.java:8-16`）；依赖 javac 内部 API + javapoet（`gradle.properties:2-12` 大量 `--add-opens=jdk.compiler/...`），换编译器/语言需重写生成器。`@SyncField` 只支持 float（`EntityProcess.java:386-389`）。
- **对自研落点**：若自研用 C#，直接换成 Roslyn Source Generator 或 `[GenerateEntity]` 分部分类生成；目标不是 ECS 运行时，而是“编译期 ECS 组合 + 自动持久化/同步”。WorldBox-like 有生物、动物、建筑、子弹、特效、标记、商队等多类实体，这套收益最高（详见 `notes/implemented/architecture/` 的“最值得抄的架构决策”笔记）。

### 精华 2：由历史 revision JSON 驱动的字段级存档迁移

- **机制**：每个实体在 `annotations/src/main/resources/revisions/<TypeName>/<n>.json` 保存各版本“字段名+类型”排序列表（43 个实体、205 个文件）。`EntityIO` 构造时与当前字段列表比较，不等就自动写出新 revision 并告警（`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-80`）；生成的 `read` 以 `short REV = read.s()` 进入 `if(REV==0)...else if...else throw`，逐字段按旧表读取，当前类不存在的字段“读出来丢弃”（`98-123`）；`Revision.equal` 仅比较字段数、名与类型（`327-351`）。
- **设计洞察**：字段迁移知识成为**构建产物**而非手写 `if(version<=2)` 代码；任何字段增删都自动产生新版本，旧档永远可读；代价是每个实体都带一份不断增长的 switch 分支代码。
- **可迁移模式**：`revision = {version:int, fields:[{name,type}]}`；写：`write.short(currentRev); for f in current.fields: write(f)`；读：`rev=read.short(); for r in history: if rev==r.version: for f in r.fields: if present(f): readInto(f) else skip(f)`；读取顺序按字段名排序固定。
- **适用边界与代价**：只支持“加字段/删字段/改类型（需兼容读取器）”，不适合字段语义变化（如坐标系改变）；revision 按字段集合去重，若仅调整排序不会产生新 revision（已排序）；未知版本直接抛错，因此新版存档不能被旧客户端打开，需配合版本号拦截（`Version.build`）。
- **对自研落点**：世界模拟存档对象会随迭代频繁加字段（尤其是“生物属性/文明属性”），建议照搬“字段表即版本”的思路；用 JSON schema 或编译期反射记录历史字段；不要在业务代码手写迁移。

### 精华 3：单一 `Tile` 网格 + `TilePreChange/TileChange` 双事件驱动全部派生索引

- **机制**：世界是 `Tiles`（`x + y*width`）的 `Tile` 数组，每格 `data/floorData/overlayData/extraData/build/x,y/block/floor/overlay`（`core/src/mindustry/world/Tile.java:34-45`）。`setBlock` 固定顺序：静态块 `recache()`→`preChanged()`（发 `TilePreChangeEvent`、旧建筑 `onRemoved/removeFromProximity`、多方块其他格手动清空并各自触发事件）→ `changeBuild()`→ 多方块两遍写代理→`changed()`（重算邻近贴靠、发 `TileChangeEvent`、静态块 recache、`block.blockChanged`）（`240-299, 609-705`）。订阅者：`BlockIndexer`（`BlockIndexer.java:56-80`）、`Pathfinder`（`Pathfinder.java:150-185`）、`ControlPathfinder`（`ControlPathfinder.java:236-...`）、`BlockRenderer`（`BlockRenderer.java:106-131`）。
- **设计洞察**：只要所有修改都经过 `Tile` 的统一入口，就能保证“渲染缓存、寻路位图、AI 索引、邻接关系”永远一致；`Pre` 事件用于**撤销旧值**（旧索引/旧邻居标志），`Change` 事件用于**建立新值**，比单事件 + 比较新旧更不容易漏。
- **可迁移模式**：`setTile(x,y,newVal): fire(PreChange{x,y,old}); apply; fire(Change{x,y,new}); recacheChunk(x,y);`；派生系统各自只订阅事件并做增量更新，禁止另建第二套世界数组。
- **适用边界与代价**：每次改动触发 4+ 个订阅者的同步工作，批量生成（如加载地图、程序化生成）必须用 `world.isGenerating()`/`world.setGenerating` 抑制事件（`Tile.java:673, 696`、`Logic.java:159-161`），否则生成 300×300 地图会因逐格事件极慢；此外多方块需要“中心格持有真实实体、其余格代理引用同一实体”的约定（`Tile.java:259-293`）。
- **对自研落点**：WorldBox-like 的地形修改（放火/挖洞/灾难/建筑）频率低于本作工厂，但“生物寻路网格 + 渲染缓存 + 区域危险度”同样需要派生索引；照搬双事件，并在批量阶段用 `generating` 开关静默。

### 精华 4：`EntityGroup` —— 连续数组 + 四叉树 + IntMap，交换删除 + 延迟池回收

- **机制**：`EntityGroup<T>`（`core/src/mindustry/entities/EntityGroup.java:18-62`）持 `Seq<T> array`、可选 `QuadTree<T>`（`spatial`）与 `IntMap<T> map`（`mapping`）；`removeIndex` 把末尾元素搬到被删位置并 `indexer.change(head, pos)` 修正索引、`map.remove(id)`、迭代游标 `if(index>=position) index--`（`297-327`）；生成实体的 `remove()` 在 `pooled` 时调用 `Groups.queueFree(this)`，下一帧开头 `Groups.updatePooling()` 统一 `Pools.free`（`EntityProcess.java:606-608, 697-718`）；ID 由静态 `nextId()` 分配，读档 `checkNextId` 抬高水位（`EntityGroup.java:36-44`）。
- **设计洞察**：**“数组位置即主索引、ID 映射即辅索引、四叉树即空间索引”三件套**同时保留，迭代用数组（快）、按 ID 引用用 IntMap（O(1)）、范围查询用四叉树；交换删除避免了 `ArrayList.remove` 的搬移；延迟回收解决了遍历中删除的经典问题。
- **可迁移模式**：
  ```text
  add(e): array.add(e); map.put(e.id, e); e.index__g = array.size-1
  removeIndex(e, i): head = array.last; array[i] = head; indexer.change(head, i); array.size--; map.remove(e.id); if(cursor>=i) cursor--
  destroy(e): removeFromGroups(e); if pooled: freeQueue.add(e)   // 下帧开头才真正 Pools.free
  ```
- **适用边界与代价**：AoS 布局（每个实体是一个带指针的对象），无法做 SoA 批处理/SIMD；`Groups.sync/unit/player` 开 `mapping` 但 `all/build` 不开，按 ID 查建筑要经 `world.build(pos)`；游标修正只保证单层遍历安全，嵌套遍历同组需小心 `[归纳]`。
- **对自研落点**：高并发实体（WorldBox 的小人/动物/粒子）可直接用此模式；若自研用 C#，用 `List` 交换删除 + `Dictionary<int,Entity>` + 四叉树/网格即可；池化 + 延迟释放是重点。

### 精华 5：服务端权威快照 + 客户端 `_TARGET_/_LAST_` 插值（非锁步确定性）

- **机制**：服务端 `NetServer.sync()`（`core/src/mindustry/core/NetServer.java:1310-1423`）按 `snapshotInterval` 发 `stateSnapshot` 与 `entitySnapshot`：每个 `Syncc` 实体写 `id(int) + classId&0xFF(byte) + beforeWrite() + writeSync(...)`，累计 > `maxSnapshotSize=800` 字节切包以**不可靠 UDP** 发出（`1153-1176, 1254-1259`）；`stateSnapshot` 带 `wave/wavetime/enemies/paused/gameOver/universe.seconds()/tps/rand.seed0/rand.seed1/每队核心物品`（`1130-1150`）。客户端 `readSyncEntity` 按 `Groups.sync.getByID(id)` 找实体，没有则 `EntityMapping.map(typeID).get()` 新建、`readSync`、`snapSync`、`add`（`NetClient.java:523-557`）。生成代码把同步字段写进 `_TARGET_` 并保存 `_LAST_`，`interpolate()` 计算 `alpha = min(timeSinceUpdate/updateSpacing, 2f)` 后 `lerp/slerp/clamp`（`EntityIO.java:131-231`）；`SyncComp.update()` 只在“客户端非本地实体 / 服务端远端玩家”上调用 `interpolate()`（`SyncComp.java:34-41`）。
- **设计洞察**：避开确定性锁步的苛刻条件（浮点一致、帧率一致、随机一致），用“权威状态 + 每字段插值”获得平滑表现；`_TARGET_/_LAST_` 两副本使任意时刻的插值都能以“上次值→本次目标”为基；带宽靠 800 字节切包与 15Hz 节奏控制。源码明确承认随机种子同步“far from a guarantee”（`NetClient.java:630-633`），说明作者清楚这不是确定性方案。
- **可迁移模式**：`syncFields` 只放需要平滑的 float 位置/旋转；非平滑状态（生命、队伍、搭载物）可整字段覆盖或走事件包；`alpha` 上限 2 允许短暂追赶；本地玩家用 `@SyncLocal` 自权威（`PosComp.java:16`）；删除用 `removed` 集合防复活（`NetClient.java:64-66, 553-556`）。
- **适用边界与代价**：大量实体时快照带宽线性增长，作者把方块同步降到 6 秒一次、血量 0.5 秒批量（`NetServer.java:41-44, 1103-1128, 1351-1377`）；`alpha` 外推与乱序丢弃（`snapshotID < lastReceived` 即丢，`NetServer.java:770`）在丢包时会有瞬移/抖动 `[归纳]`；客户端无法做确定性回放。
- **对自研落点**：WorldBox-like 多人若以“观战/合作/小规模”为主，这套“服务端权威 + 快照插值”比锁步更实际；若要做回放/单机存档确定性，核心模拟应固定步长（本作的 `fixedUpdate` 有接口未用，见 精华 19/警示）。

### 精华 6：把玩家输入合并进 `clientSnapshot`，服务端统一校验并驳回

- **机制**：客户端每 66ms（`NetClient.java:42`）调用 `Call.clientSnapshot(lastSent++, uid, dead, x, y, aimX, aimY, rotation, baseRotation, velx, vely, mineTile, boosting, shooting, chatting, building, selectedBlock, selectedRotation, plans, camera.x, y, w, h)`（`NetClient.java:760-781`）。服务端 `clientSnapshot`（`NetServer.java:755-903`）：① `snapshotID < con.lastReceivedClientSnapshot` 丢弃（`770`）；② NaN/Inf 归零（`773-780`）；③ 建造计划逐条 `admins.allowAction` 校验，通过则入 `player.unit().plans()`，失败 `Call.removeQueueBlock` 通知移除并记入 `rejectedRequests`（`810-841`）；④ 位置：`elapsed = min(now-lastTime, 1500ms)`，`maxMove = elapsed/1000*60*maxSpeed*1.1`，非严格模式直接采纳客户端坐标，严格模式限速移动且偏离 > `correctDist=tilesize*14` 时 `Call.setPosition(con,newx,newy)` 纠正（`848-880`）；⑤ 把 `rotation(+baseRotation)+newx+newy` 写入复用 `FloatBuffer fbuffer`（容量 20）并 `unit.readSyncManual(fbuffer)`（`882-895`）。
- **设计洞察**：一个包承载输入、预测位置、建造意图、视野（用于迷雾裁剪），减少包数与时序耦合；“客户端先预测、服务端后校验/纠正”的模式对 RTS 友好。
- **可迁移模式**：`ClientSnapshot{seq, unitId, pos, vel, aim, actions[], viewRect}`；服务端维护 `lastSeq` 去乱序、`rejected[]` 反馈；动作校验走统一 `allowAction(player, ActionType, target)` 钩子（便于 Mod/管理插件加规则）。
- **适用边界与代价**：非严格模式（单机/信任房主）直接信任位置，只对 `admins.isStrict() && headless` 开启严格校验（`782`）；`snapshotID` 单调比较对 int 回绕未做处理；计划校验在 `clientSnapshot` 里同步执行，计划很多时增加服务端负担 `[推断]`。
- **对自研落点**：若自研有“上帝手指”操作，可定义为 `Action{type, targetX, y, powerId}` 走同样校验与驳回通道，而不是信任客户端直接改世界。

### 精华 7：世界流直接复用存档格式 + 内容名重映射（同一套 `SaveVersion` 管线）

- **机制**：`NetworkIO.writeWorld/loadWorld`（`core/src/mindustry/net/NetworkIO.java:30-118`）用 `SaveIO.getSaveWriter()` 写/读 `dataPatches → rules JSON → mapLocales → tags → wave/wavetime/tick/rand seeds → player → content header → map → entityMapping → team plans → world entities（可带迷雾过滤）→ markers → custom chunks`；`SaveIO` 的域名区段机制（`core/src/mindustry/io/SaveVersion.java:64-88`）与 `content header`（每类型名字列表，`627-676`）同时服务本地存档与联机世界传输。加载时 `content.setTemporaryMapper(map)`，`ContentLoader.getByID` 优先用它（`ContentLoader.java:242-259`）。
- **设计洞察**：**存档即网络快照（慢照）**，只维护一套序列化/版本/内容映射代码，减少“本地能读、联机不能读”的分叉；内容按**名字**而非 ID 绑定，Mod 增删内容或版本更新后旧地图/旧存档仍能对应。
- **可迁移模式**：`writeWorld(player, stream)` 先 `writeDataPatches`（因为规则可能引用被补丁内容，`NetworkIO.java:47-48`）；`writeEntityMapping` 让 Mod 自定义 classId 跨端对齐（`SaveVersion.java:449-455`）；玩家加入时按 `!u.inFogTo(player.team())` 过滤单位（`NetworkIO.java:68`）。
- **适用边界与代价**：每来一个玩家就重写一份完整世界（大存档加入慢、带宽高），无增量同步；`readWorldEntities` 中缺失 `classId` 的实体直接跳过（`SaveVersion.java:503-506`），意味着缺 Mod 时单位静默消失而非报错 `[归纳]`。
- **对自研落点**：WorldBox-like 若支持“多人进入同一世界/存档分享”，用同一套二进制 + 名字映射是低成本路线；但大世界需改为分区下发（本作按星球扇区拆成独立 `.msav`，可借鉴 `Sector.saveInfo`）。

### 精华 8：后台线程预算制流场寻路 + 完成副本发布

- **机制**：`Pathfinder`（`core/src/mindustry/ai/Pathfinder.java`）：瓦片状态打包进独立 `int[] tiles`（`95, 221-278`）；守护低优先级线程 `Thread.sleep(updateInterval=33ms)` 循环（`284-292, 324-355`）；每个 `Flowfield` 用 `updateFrontier(path, maxUpdate=12ms)` 扩展前沿（`82, 498-548`），完成时发布 `completeWeights`；主线程 `getNextTile` 仅做 8 邻域比较 `weights + avoidance`（`382-437`）；`getField(team, costType, fieldType)` 按需创建场并入 `TaskQueue`（`357-369`）；tile 变更使 `needsRefresh`，主线程每 100ms 才把全部场标脏（`111, 187-213`）；敌核场在 `WorldLoadEvent` 预计算（`132-143`）。
- **设计洞察**：把“图的拓扑变化少、目标集合少、查询极多”的寻路场景（虫群/波次扑向核心）用**多源 Dijkstra 流场**一次算好、全员 O(1) 查表；时间预算保证不卡主线程；完成副本避免读到半成品。
- **可迁移模式**：`Flowfield{team,cost,targets[],weights[],searches[],completeWeights[],frontier(heap),dirty,search}`；更新循环 `if(dirty && frontier.empty){updateTargets(); dirty=false;}`；`PathfindQueue` 用 `int[] queue + float[] weights` 零分配二叉堆（`PathfindQueue.java:10-145`）。
- **适用边界与代价**：每个 (队伍×代价×目标类型) 一个全场，内存 O(V)；作者自认“任何 tile 变更都触发全场刷新”很慢（`Pathfinder.java:201` TODO）；场是按目标集合（敌核）而非任意点，点到点寻路需另一个系统（`ControlPathfinder`）。
- **对自研落点**：WorldBox-like 的“怪物攻城/军队行军/动物迁徙”都是少数目标、海量个体 → 流场极合适；可把“刷新合并到一个 tick 末统一重算”并只对受影响代价类型重算。

### 精华 9：HPA* 分层 A* 控制寻路 + 直线 raycast 快路径 + 请求缓存

- **机制**：`ControlPathfinder`（`core/src/mindustry/ai/ControlPathfinder.java`）把地图切成 `clusterSize=12` 簇（`88`、`clusters[256][][]:113`），后台线程 30FPS 预算 12ms 维护簇内边/簇间连接与局部流场（`1558-1627`）；`getPathPosition`（`1130-1212`）先以 `lastRaycastTile/world.tileChanges` 缓存直线可达性，能直达就返回目标（`1170-1192`）；否则以 `FieldIndex.get(destPos, costId, team)` 为键查 `LongMap<FieldCache> fields`（`128-130, 1196`），由 `addFlowCluster` 逐簇展开，1 秒失效检查时把旧场保留为 `oldCache` 供请求平滑过渡（`1583-1627`）。
- **设计洞察**：玩家手动控制单位需要“任意目标点”寻路，HPA* 用层次化把搜索限制在少量簇上；raycast 快路径覆盖大多数直线可达的指令；失效降级避免单位在重建瞬间“卡顿”。
- **可迁移模式**：代价常量表外置（`costGround/costHover/costLegs/costNaval`，`28-62`：近固 6/近液 8/深水 6000/伤害 50）；`FieldCache` 只对单目标单单位组有效，过期即淘汰；请求 1 秒内最多重算 2 次（`1199-1202`）。
- **适用边界与代价**：源码自述 `fields` 被主线程读、寻路线程写，是危险用法（`126-130, 1205-1210` TODO rare crash）；簇边维护复杂、内存较大；移动端性能是否达标未验证。
- **对自研落点**：若自研有“玩家指挥小队/使徒移动”，可采用“局部 A* + 流场缓存”组合，但把跨线程共享表换成单线程发布或并发安全结构。

### 精华 10：宏观“回合结算”与微观实时模拟分层（`Universe.runTurn`）

- **机制**：`Universe.update()` 非联机时累加 `turnCounter`，达到 `turnDuration = 2 * Time.toMinutes`（`core/src/mindustry/Vars.java:127`）就 `runTurn()`，每过 10 秒自动 `save()`（`core/src/mindustry/game/Universe.java:63-97`）。`runTurn()`（`151-267`）：① 对 `legacyLaunchPads` 星球先按 `sector.info.export.mean * newSeconds` 把物品转给 `destination` 扇区；② 对每个有基地且未被攻击的扇区把 `production.mean * newSeconds` 加进 `info.items`（上限 `storageCapacity`）；③ `minutesCaptured += turnDuration/3600`，`isAttacked` 时清零；④ 入侵：`count = near().count(hasEnemyBase && !hasBase && ...)`，`Mathf.chance(baseInvasionChance * (0.8f + (count-1) * 0.3f))`（`baseInvasionChance = 1/100`，`Vars.java:129`），`waveMax = max(当前波, winWave) + Mathf.random(2,4)*5`，正在游玩的扇区直接改 `state.rules` 并 `Call.setRules`，否则写 `sector.info`；⑤ 发 `TurnEvent` 并 `save()`。扇区状态单独存 `Core.settings` JSON（`Sector.java:101-103`）。
- **设计洞察**：不模拟每个扇区的微观过程，而是用**速率统计（`WindowedMean`：`production/export/import`）+ 回合步进**推出宏观库存与事件；玩家进入某扇区时才用同一套实时模拟运行；这正是 WorldBox-like “世界在你看不见处继续演化”的工程翻版。
- **可迁移模式**：每区域保存 `production[item].mean / export.mean / storageCapacity / items / threat / minutesCaptured`；`turn()` 每 N 分钟：库存 += 速率×Δt（截断上限）；按邻接敌区数量掷骰触发袭击事件；被袭击区域冻结计时并在进入时改为实时战场。
- **适用边界与代价**：宏观模型粗糙（产出是线性平均、入侵概率只看邻接敌基数），对“历史叙事”深度有限；`runTurn` 写 `Core.settings` 项较多，扇区多时设置文件会膨胀 `[推断]`。
- **对自研落点**：可直接作为 WorldBox-like 的“文明/国家/经济离线演化”骨架：区域 = 扇区，production = 资源产出率，invasion = 战争/叛乱事件，玩家聚焦区域进入实时模拟。

### 精华 11：`Consume` 组合式消耗 + 两级效率取最小值

- **机制**：`Block.consumers[]` 拆为 `nonOptionalConsumers / optionalConsumers / updateConsumers`（`core/src/mindustry/world/Block.java:415`）；`BuildingComp.updateConsumption()`（`core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`）：对每个非可选消耗者 `efficiency(self())` 取最小值得 `efficiency`（同时若某非电力消耗效率≈0 则 `shouldConsumePower=false`），可选消耗者另算 `optionalEfficiency`（只能降低不抬高）；`shouldConsume() && productionValid()` 为假时把效率置 0；`updateEfficiencyMultiplier()` 允许方块再乘倍率（如超速）；只有 `update && efficiency>0` 才对 `updateConsumers` 调 `cons.update(self())` 真正扣料。`Consume.trigger/update` 与 `efficiency` 分工明确（`core/src/mindustry/world/consumers/Consume.java:8-62`）。
- **设计洞察**：把“需要哪些投入、投入够不够、缺了多快停”统一成“效率 ∈ [0,1]”，生产方块只需 `progress += edelta()/craftTime`，即可自动支持“部分供给、按比例降速、缺电停机、加速倍率、可选增益（冷却液/超速）”。
- **可迁移模式**：`Consume{optional, booster, multiplier, efficiency(build):float, update(build), trigger(build)}`；`updateConsumption: eff=1; for c in nonOptional: eff=min(eff,c.efficiency(b)); if !canWork: eff=0; for c in updateConsumers: if eff>0 c.update(b);`。
- **适用边界与代价**：效率取最小值意味着“只要一种投入不足就整体降速”，没有优先级/配比优化；动态配方需 `ConsumeItemDynamic` 等特殊子类；`Block.consumers` 被多次重排到 4 个数组（在方块 init 时分类）。
- **对自研落点**：用于生产建筑、农场、工坊；扩展到“居民需求”也可把食物/燃料/工具建模为 consume，满意度=效率。

### 精华 12：电力网络 —— 每连通分量一个 `PowerGraph`，BFS 合并/拆分 + 百分比电池

- **机制**：`PowerGraph`（`core/src/mindustry/world/blocks/power/PowerGraph.java`）持 `producers / consumers / batteries / all` 四个数组（`15-18`），自身作为 `PowerGraphUpdater` 实体加入 `Groups.powerGraph` 每帧 `update()`（`31-35`，`Logic.java:487`）。`update()`（`216-257`）：`needed = Σ requestedPower(throttled? 按 shouldConsumePower 与 delta())`、`produced = Σ getPowerProduction()*delta()`；缺口 `useBatteries(needed-produced)` 按 `stored` 比例整体缩减每个电池 `status`，盈余 `chargeBatteries` 按缺失比例增加；`distributePower`（`185-213`）算全局 `coverage = min(1, produced/needed)` 写入非缓冲消费者 `power.status`，缓冲消费者按速率累加。建/拆方块时 `PowerModule.graph.checkAdd()`（`BuildingComp.add()` `164-168`），`PowerGraph.add` 合并小图进大图（`259-275`），`remove(tile)` 对每个不再属于本图的邻居 BFS 建新图并立刻 `graph.update()` 让无源用户失电（`342-377`），`reflow(tile)` 以 FIFO BFS 重建整个连通图（`316-330`）。
- **设计洞察**：电网不是每帧搜连通，而是“拓扑变化时重构图、每帧只在一张图上做聚合算术”；电池用**全局百分比**分配（缺电时所有电池按同一比例掉电，充电时按缺失比例补），避免顺序偏差；`powerBalance` 保留 60 样本 `WindowedMean` 给 UI。
- **可迁移模式**：`PowerModule{status:float, graph, links[]}`；`PowerGraph.update: needed, produced = aggregate(); if needed>produced: produced += useBatteries(needed-produced); else charged=chargeBatteries(produced-needed); coverage=min(1, produced/needed);`。
- **适用边界与代价**：`coverage` 是全局平均，不能表达线路损耗/局部拥堵；Consumer 的 `shouldConsumePower` 由非电力消耗者是否满足决定（`BuildingComp.java:1979-1981`），因此“有电但不工作”的机器不计入需求；图重建是 O(连通块)，频繁拆建大电网有尖峰。
- **对自研落点**：用于“魔力网络/道路连通/贸易网”等任意连通图服务，模式完全可复用：数据字段统一 `status`（0..1 满足度），图更新只做聚合。

### 精华 13：建筑休眠（idle sleep）+ 延迟池回收，把“空转方块”从每帧循环里摘掉

- **机制**：`BuildingComp.sleep()`：`sleepTime += Time.delta; if(!sleeping && sleepTime >= timeToSleep(60f)){ remove(); sleeping = true; sleepingEntities++; }`，`noSleep()` 反之（`BuildingComp.java:56, 655-672`）。传送带在无物品且未变速时 `sleep(); return;`（`Conveyor.java:258-263`），一旦有物品/被倾倒/被读取 `noSleep()`；通用工厂只要 `efficiency>0` 等活跃路径就会调用 `noSleep()`（`GenericCrafter.updateTile` 等 `[归纳]`）。生成实体的 `remove()` 统一入 `Groups.freeQueue`，下帧开头 `Pools.free`（`EntityProcess.java:606-608, 697-718`）。
- **设计洞察**：在工厂游戏里 80% 的方块长期空闲；把“是否值得更新”交给方块自己判断并移出更新组，等价于一个零成本的“活跃集合”。配合 `update` 组用 `Seq` 连续数组，活跃块迭代非常缓存友好。
- **可迁移模式**：`if(idle()){ sleep(); return; } noSleep();` + 全局 `updatePooling()` 每帧初释放；`sleepingEntities` 统计便于调试。
- **适用边界与代价**：每个可能唤醒休眠块的路径都必须 `noSleep()`，否则“睡眠区块不醒”的 bug 很难查（例如邻居变化、逻辑控制、炮弹落点等）；`timeScale` 改变时 `Conveyor` 的条件 `Mathf.equal(timeScale,1f)` 能防止变速时休眠，但 `timeScaleDuration` 到期后不会自动 `noSleep()`（`BuildingComp.java:2273-2275`），存在边界风险 `[推断]`。
- **对自研落点**：WorldBox-like 的农田/房屋/工坊/传送带都可加“空闲休眠”；必须配 `wakeUp()` 入口被 `setTile/事件` 显式调用。

### 精华 14：分块渲染缓存（30×30 地块 `ChunkMesh` + 建筑 `SpriteCache`）+ 集中 `Layer` 层序

- **机制**：`FloorRenderer`（`core/src/mindustry/graphics/FloorRenderer.java:20-58`）：`chunksize=30`，每块每 `CacheLayer` 生成一个 `ChunkMesh`（顶点数组 `maxSprites=30*30*9` 复用），`Tile.recache()` 只把所在块标脏（`Tile.java:357-360` → `FloorRenderer.recacheTile:106-116`），`drawFloor` 遍历可见块、只重建脏块（`122-155`）。`BlockRenderer`（`core/src/mindustry/graphics/BlockRenderer.java:30, 152-232, 522-706`）：`chunkSize=30`、`maxSpritesPerCacheTile=6`，每块每 `BuildingCacheLayer`（`under/normal`）一个 `SpriteCache`（容量 `16382 - 16382 % required`），`TileChangeEvent` 标脏、绘制时 `SpriteCache.begin(false); draw(id); end()` 批量绘制。`Layer`（`core/src/mindustry/graphics/Layer.java`）集中定义全部 z 序（`floor=0, block=30, turret=50, groundUnit=60, power=70, flyingUnitLow=90, bullet=100, effect=110, light=140, fogOfWar=155, end=220`），`Renderer.draw()` 严格按层调用（`Renderer.java:335-443`）。
- **设计洞察**：**“不动的全缓存、动的逐个画”**——地块与静态方块占屏幕绝大多数像素，用分块顶点/着色缓存把它们压成每块每层 1 次 draw；30×30 是“重缓存代价 vs 批次数”的折中（作者注释 `todo 32?`，`FloorRenderer.java:37`）。
- **可迁移模式**：`Chunk[chunkX][chunkY][layer] -> Mesh/Cache`；`markDirty(x,y)`；`rebuild(chunk)` 仅当 `dirty`；层 z 用常量枚举而非散落数字。
- **适用边界与代价**：依赖 OpenGL 网格/SpriteCache；动态方块（`drawCached=false`）仍逐个画；缓存重建会在大规模改地形/拆建时集中耗 CPU；帧缓冲/着色器/Intel GPU 兼容坑在 `ClientLauncher.java:56-75` 有记录。
- **对自研落点**：WorldBox-like 的地表/植被/建筑也可用“分块静态缓存 + 动态对象逐个画”，层序常量集中在 `Layer` 枚举；若用 2D 引擎/Canvas，可用离屏 tilemap 分块替代 `ChunkMesh`。

### 精华 15：四层后台物理 + `begin()/end()` 夹逼，主线程只搬运位移

- **机制**：`AsyncCore`（`core/src/mindustry/async/AsyncCore.java:12-91`）固定线程池大小为 `processes.size`（当前 2：`PhysicsProcess`、`AvoidanceProcess`），`begin()` 同步调各进程 `begin()` 后提交任务，`end()` 先 `future.get()` 再 `end()`。`PhysicsProcess`（`core/src/mindustry/async/PhysicsProcess.java:19-31`）：4 个互不交互的碰撞层 `ground/legs/flying/underwater` 各一个 `PhysicsWorld` 在 `Vars.mainExecutor` 上并行 `world.update()`；每轮 `tree.fill(bodies)` 重建四叉树、对 `body.local` 的圆-圆碰撞按质量反比推开并 `/scl(1.25)`（`186-251`）。主线程 `begin()`（`52-120`）：等待旧 futures → 用 `body.x - startX` 调 `entity.move(dx,dy)` 回写 → 重置 `startX/Y = entity.x/y` 与 `body.x/y` → 重新提交。客户端只把本地单位设 `local=true`（`94, 203-204`）。
- **设计洞察**：“后台只读写自己的拷贝 `PhysicsBody`，主线程统一搬运结果”，把并发风险降到最小；`startX/startY` 记录的是“本帧开始的位置”，所以后台算的是**相对位移**而非绝对状态，即使主线程期间有其他系统移动了单位也不会丢位移 `[归纳]`。
- **可迁移模式**：`AsyncProcess{begin(); process(); end(); shouldProcess();}`；主线程 `begin(): waitPrev(); integrate(prevDelta); snapshotStart(); submit();`；`PhysicsWorld.update(): for iter: rebuildTree(); resolvePairs();`。
- **适用边界与代价**：`desktopIterations = mobileIterations = 1`（`19`）单迭代，堆叠单位可能未被完全分开；`begin()` 内等待上帧 futures 的耗时被 `PerfCounter.unitPhysicsWait` 记录（`58-66`），若一帧物理超时主线程会卡在 `future.get()`；`AvoidanceProcess` 只在有请求时懒初始化（`AvoidanceProcess.java:23-34`）。
- **对自研落点**：WorldBox-like 的“粒子/单位碰撞/群体推挤”可用分层后台副本 + 主线程回写；“以位移而非绝对坐标回写”是避免丢更新的关键细节。

### 精华 16：可编程逻辑块 —— 单步 VM、算力上限、指令与文本经注解生成互转

- **机制**：`LogicBlock`（`core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48, 256-263, 556-571`）默认 `instructionsPerTick=1`、最多储备 `maxInstructionScale(5)*ipt`、`maxInstructionsPerTick=40`；每帧 `accumulator += edelta()*ipt`，`while(accumulator >= 1f){ executor.runOnce(); if(executor.yield){...} accumulator--; }`。`LExecutor.runOnce()` 越界回绕到 0 后执行一条 `instructions[counter++].run(this)`（`core/src/mindustry/logic/LExecutor.java:110-121`）；`maxInstructions=1000` 限程序长度（`40`）。`LStatement` 子类用 `@RegisterStatement("read")` 注册（`core/src/mindustry/logic/LStatements.java` 共 54 处），`LogicStatementProcessor` 生成 `LogicIO` 的 `allStatements` 与文本 `write/read`（`annotations/src/main/java/mindustry/annotations/misc/LogicStatementProcessor.java:13-60`）。指令操作世界时走统一 `sense/control` 接口（`BuildingComp.java:2099-2171`）与 `BlockIndexer`。
- **设计洞察**：**玩家可编程自动化 = 低算力保证的确定性 VM + 数据驱动指令表 + 自动生成的文本/对象互转**；算力上限按“每方块”而非全局计费，避免恶意逻辑拖垮服务器。`LogicBuild.updateTile` 本身没有 `net.client()` 守卫（`LogicBlock.java:481-571`），两端都会推进 `LExecutor`，但会改变世界状态的指令内部各自有 `if(net.client()) return;` 防护（如 `core/src/mindustry/logic/LExecutor.java:520, 1586, 1633, 1767, 2024, 2174`），即“纯计算/显示两端跑、副作用只在服务端生效”`[推断]`。
- **可迁移模式**：`Instruction{run(exec)}`；`exec.runOnce: if counter>=len: counter=0; instructions[counter++].run(this);`；`Block.step: acc=min(acc+edelta()*ipt, maxScale*ipt); while(acc>=1 && guard--): runOnce(); acc--;`。
- **适用边界与代价**：VM 是解释执行（每条指令对象+分支），每秒 60×ipt 步；`logic` 权限受 `Rules.logicUnitControl/logicUnitBuild/disableWorldProcessors` 控制（`Rules.java:101-111`）；`LogicBlock.LExecutor` 代码 2425 行 + 指令 2598 行，是该作最大的单体子系统之一。
- **对自研落点**：适合作为“玩家脚本/庙宇祝福/魔法阵”的引擎内自动化：给每个脚本实体一个固定指令预算，不要允许无限循环。

### 精华 17：数据补丁（DataPatch）+ 内容资产按哈希随存档/网络下发

- **机制**：`DataPatcher`（`core/src/mindustry/mod/DataPatcher.java:31-41`，作者自评原型）允许地图/存档/Mod 用 JSON 修改/增删内容字段；补丁与外部资产随存档写入 `patches` 区段（`SaveVersion.java:604-625`，内嵌资产字节或只写 SHA-256 哈希），联机世界流首先写该区段（`NetworkIO.java:47-48`）。`NetServer.sendAssetRequirements` 发送需求哈希列表（每个 32 字节，`NetworkIO.writeRequiredAssets:120-133`）；客户端对比 `assetCache.has(hash)` 后 `Call.requestAssets(missing short[])`（`NetClient.java:156-166`）；服务端异步打包 `AssetStream`（`incremental()==true`，`Packets.java:82-86`）增量流式返回，客户端在守护线程写入缓存后 `Call.requestWorld`（`NetClient.java:187-214`，`NetServer.java:962-996`）。
- **设计洞察**：把“内容修改”也当作可版本化、可随地图分发的数据；资产以内容哈希寻址，自动去重/缓存，不必全量下发；只有缺失的资产才请求。
- **可迁移模式**：`AssetRequirementStream{count, hash[32]*}` → `requestAssets(short[] missingIdx)` → `AssetStream{for each: len, bytes}`（增量）；缓存目录以哈希命名。
- **适用边界与代价**：补丁系统实现粗糙（反射+字段路径）、错误处理弱；资产缓存会增长且无显式淘汰；客户端必须在收到世界前完成资产下载，慢网下加入世界时间长。
- **对自研落点**：若 WorldBox-like 支持创意工坊/Mod 地图，可借鉴“哈希寻址 + 按需拉取”；但补丁系统应重新设计为 schema 化。

### 精华 18：蓝图即内容 —— 用玩家/社区建造的 `Schematic` 反向生成敌方基地

- **机制**：`Schematic` 是 `Seq<Stile>`（`Block + short x,y + Object config + byte rotation`）+ `tags` + 宽高（`core/src/mindustry/game/Schematic.java:15-140`），以 Base64/二进制分享（`Schematics.writeBase64/readBase64`，`Schematics.java:454-458, 553-555`）。`BaseRegistry` 在启动时加载蓝图并切分成可拼接的 `BasePart`（`core/src/mindustry/ai/BaseRegistry.java`）；`BaseGenerator.generate()` 按 `difficulty` 拼基地：`baseChance = lerp(0.7,2.1,difficulty)`、`passes = difficulty<0.4?1:difficulty<0.8?3:5`、`wallAngle=70` 仅朝出生点方向筑墙、按资源点放对应部件、核心按难度选蓝图并塞满物品（`core/src/mindustry/maps/generators/BaseGenerator.java:47-100`），最后 `Astar.pathfind(tile, spawn, ...)` 铺一条走廊（`157`）。
- **设计洞察**：程序化生成不必从零写形状，**用人类造的好例子作为“生成语料”**：把玩家蓝图切件、按难度加权组合，再用寻路保证可通行。这让“生成内容质量”随玩家社区增长。
- **可迁移模式**：`Schematic -> BasePart[]`；`generateBase(difficulty, coreTile, spawn): placeCoreSchematic(); for pass in passes: pass(tile -> maybePlace(resourcePart | randomPart)); addWallsToward(spawn); pathfindToSpawn();`
- **适用边界与代价**：依赖内置/社区蓝图库（`bases.cores.isEmpty()` 时直接 return，`BaseGenerator.java:51-53`）；拼装只保证存活性与朝出生点有墙，不保证美观/连通性完美；`passes` 逐格遍历较慢（地图生成时一次性）。
- **对自研落点**：WorldBox-like 的“遗迹/村庄/城市布局”可用同样思路：收集模板/蓝图 + 程序化选择 + 连通性修正；或直接用本作地图文件当模板。

### 精华 19：把规则做成数据（`Rules`）与波次表（`Waves/SpawnGroup`），一个引擎多种模式

- **机制**：`Rules`（`core/src/mindustry/game/Rules.java:25-165`）包含全部整局参数（波次、PvP、迷雾、AI、倍率、环境、逻辑权限、地图限制等），随存档 JSON（`SaveVersion.java:114-152`）与联机世界流（`NetworkIO.java:50`）传递，运行时各处直接读 `state.rules.*`（如 `Build.validPlaceIgnoreUnits`、`Logic.checkGameState`、`Logic.update`）。波次表 `Waves.get()` 是 `Seq<SpawnGroup>`（`core/src/mindustry/game/Waves.java:13-40`），每项配置 `begin/end/unitScaling/unitAmount/spacing/max/shields/shieldScaling/effect`，运行时 `WaveSpawner.spawnEnemies()` 用 `group.getSpawned(wave-1)` 计算数量（`WaveSpawner.java:71-73`）。
- **设计洞察**：模式差异（战役/沙盒/PvP/编辑器）都落在数据上而不是分支爆炸；联机两端只需同步 `Rules` 即可保证规则一致（`Call.setRules`）。
- **可迁移模式**：`Rules` 按“开关 / 倍率 / 集合 / 枚举”分组；`@Nullable` 仅用于真正可选；默认值集中在构造器；序列化用 JSON/字段反射。
- **适用边界与代价**：`Rules` 成为 400+ 行的大杂烩，字段之间隐含约束（如 `waves` 与 `attackMode`、`pvp` 与 `buildAi` 互斥，`Logic.java:563` 的 `!state.rules.pvp`），缺少校验；新增规则要同时照顾存档、网络、UI 三个消费方。
- **对自研落点**：WorldBox-like 的“沙盒/挑战/上帝模式”参数也可数据化；建议做成带 schema 的分组配置对象，并在加载时做交叉校验。

### 精华 20：`PerfCounter` 常驻分段计时 —— 把性能可观测性做进主循环

- **机制**：`Logic.updateEntities()` 给每段打点（`PerfCounter.bulletUpdate/unitUpdate/powerUpdate/buildingUpdate/entityUpdate/entityMisc/stateUpdate/frame`，`core/src/mindustry/core/Logic.java:464-500`），`ClientLauncher.update()` 每帧把未计入的时间扣到 `PerfCounter.other`（`ClientLauncher.java:272-282`）；字段 `latestValueNs` 作为 `stateUpdate.end(entityUpdate.latestValueNs())` 的参数（`Logic.java:620`）显示细分耗时。
- **设计洞察**：不依赖外部 profiler，游戏自带“每帧各子系统毫秒数”的滑动统计，开发与玩家反馈都能定位瓶颈（例如“厕所/电网卡”）。
- **可迁移模式**：`PerfCounter.begin()/end()` 用 `System.nanoTime` 累加；每帧末计算 total-others 得 other；UI 可开关显示。
- **适用边界与代价**：打点粒度粗（按阶段），不能定位到具体方块/单位；每帧多次 `nanoTime` 有微小开销。
- **对自研落点**：强烈建议起步就加；WorldBox-like 的“生物 AI/寻路/环境/渲染”分段统计极其有用。

---

### 警示反例 A：跨线程无锁共享 `LongMap`（不要照抄）

- **机制/证据**：`ControlPathfinder.fields` 注释自述“TODO: very dangerous usage; it is accessed from the main thread; it is written to on the pathfinding thread”（`core/src/mindustry/ai/ControlPathfinder.java:126-130`）；`getPathPosition` 读取时 `catch(Exception ignored)` 并附“TODO fix this, rare crash due to remove() elsewhere”（`1205-1210`）。
- **洞察**：这是在高并发实体 + 寻路下的真实踩坑：为了性能让主线程直接读后台 Map，代价是偶发崩溃被吞掉。**正确做法**：主线程独占一张“已发布缓存表”，后台完成时投递新版引用（copy-on-publish/双缓冲）；或 `ConcurrentHashMap` + 不可变值。
- **落点**：自研若做后台寻路，不允许读线程碰写线程的数据结构。

### 警示反例 B：把“同步随机种子”当确定性帧同步

- **机制/证据**：`stateSnapshot` 每次把 `GlobalVars.rand.seed0/seed1` 写入并让客户端覆盖（`NetServer.java:1148-1149`，`NetClient.java:630-633`），注释自认“far from a guarantee … syncing will only make much of a difference when rand() is called infrequently”。`Team.java:49-59` 用 `setSeed(8)` + 手动调用 3 次 `Mathf.random()` 来抵消新增队伍导致的随机序列偏移，说明全局 RNG 调用次数本身就是脆弱的隐式契约。
- **洞察**：全客户端/服务端各自跑模拟并靠同步种子对齐，只在“随机调用位置完全一致”时成立；一旦帧率、delta、包时序差异导致调用次数不同即分叉。该作最终选择“服务端权威快照”而非锁步确定性。
- **落点**：WorldBox-like 若需要多人/回放确定性：固定步长、每个系统用独立命名 RNG 流（`hash(worldSeed, entityId, tick, systemId)`），不要共享全局 RNG。

### 警示反例 C：固定步长基础设施闲置、模拟与渲染帧率耦合

- **机制/证据**：`EntityGroup.fixedUpdate(int targetUps, int maxUpdatesPerFrame)` 已实现（`core/src/mindustry/entities/EntityGroup.java:101-145`），但全 `core/src` 没有调用者（`rg fixedUpdate\(` 仅定义处命中）；`Time.delta` 被夹到 `<=4`（`ClientLauncher.java:84-87`）。
- **洞察**：游戏逻辑用变步长 `delta` 乘速率，低帧率时模拟变慢而非精确补步；对“塔防/工厂”这种节奏不敏感的游戏可接受，对“世界历史演化/回放/多人确定性”不可接受。
- **落点**：自研把物理、经济、AI 调度放固定步长（如 20–30Hz），渲染用插值；`fixedUpdate` 这类工具应有明确调用者并写进测试。
