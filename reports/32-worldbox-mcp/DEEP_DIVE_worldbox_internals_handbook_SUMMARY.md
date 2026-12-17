# DEEP DIVE 摘要：WorldBox 内部架构与扩展点手册

- 对应正文：`reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook.md`
- 证据基线：WorldBox 0.51.2（build 549）/ Unity 2022.3.60f1；仅汇编 31/32/33/34 四仓库一手源码、反编译笔记与 wiki 摘录，未改动任何主报告。

## 摘要

本手册把四个互不相关的 WorldBox Mod 仓库对游戏内部的观测合并为一份对象模型与扩展点全集。WorldBox 采用「静态 `Config` + `MapBox` 单例（别名 `World.world`）+ `AssetManager` 模板库 + `CoreSystemManager` 活体管理器 + Unity 帧内 `updateSimulation(float)`」的结构，活体与模板严格分离，靠 id 关联；模拟没有独立逻辑 tick，「年」只是 `updateObjectAge`/`Kingdom.updateAge` 的边界分支，`Config.paused` 还需与窗口激活、广告三条件或才是有效暂停。扩展面几乎全为 internal/private 与全局可变状态，于是四仓库走出四条路线：NML 以加载器公共化程序集、Harmony、Roslyn、资源重定向、资产 link、事务式启用计划与 `[Hotfixable]` IL 热更提供宿主设施；MCP 以 BepInEx 插件 + Unity PlayerLoop 主线程调度 + 纯反射 fail-soft 原语、GodPower 五委托矩阵、笔刷/脉冲与命令控制面外部驱动；逐鹿以 BasicMod 直引程序集、36 项补丁登记与回查、年边界 O(1) 入队 + 自建 Update 泵、读取侧修饰器管道和分区原子快照 v5 重写玩法；MP 以约 51 处写入口 Prefix 拦截、事件 + 100ms/500ms/1s/4s/30s 差分轮询、epoch/快照缓冲重放与 30s 基线修复做权威主机镜像。手册同时给出端到端调用链（MCP 神权→WorldTile、逐鹿年边界→修饰器、MP King→Follower）、字段/常量表、避坑清单与 68 条锚点索引，并对未观测项与冲突（如 NML 事件目录缺失、快照分区数 23 vs 25、`Village`=City、`Game` 类无证据）逐一标注。对自研 WorldBox-like 的核心建议：内建分层对象模型、带 world_id/epoch 的类型安全事件总线、写入口拦截器、能力发现命令面、带预算与 deadline 的主线程调度、显式 tick/年模型、分区存档注册表与原子写、以及让联机层消费写命令产出的变更集，从根上避免被迫反射与补丁。

## 10 条核心发现

1. 世界身份与生命周期：`tiles_map` 数组引用（或 `world_id`）是判「是否换世界」的可靠依据；`finishMakingWorld` 启动时也触发，`clearWorld` 每次读档/新世界都经过。
2. 双注册表：`AssetLibrary<T>`（`list/dict/get/has/add`，id 以 `$`/`_` 前缀过滤）与 `CoreSystemManager`（`_hashset`、`list` 仅为 `checkLists()` 重建的缓存、`getSimpleList()` 仅 SimSystemManager 有）。
3. 模拟单入口：`MapBox.updateSimulation(float)` 内按 ActorManager→statuses→building→city→drop/projectile→era 顺序推进；`updateBuildings` 是 debug-gated no-op。
4. 时间三源不等价：`Date.getCurrentYear()` 才是权威年份；`getCurWorldTime()` 与 `MapStats.world_time` 只是累计值；有效暂停是三条件或。
5. 速度档名实不符：10 档中 `x40` 的 `WorldTimeScaleAsset.multiplier` 实测为 20；改速度只替换 `Config.time_scale_asset`。
6. 地形唯一写入口：`WorldTile.setTileType(string)` 负责资产查找、脏标记、邻接墙重算与统计；`main_type` 直接赋值会绕过副作用。
7. GodPower 有五驱动委托（click/click_power/click_brush/click_power_brush/toggle）与不可驱动的 `click_special_action`；`Config.current_brush` 的 setter 才填充 `current_brush_data`，半径 1–50。
8. NML 扩展面：生命周期 `OnModLoad→Awake→OnEnable→Start→Update`，事务式 `ModEnablePlan`，`AssetLinker` 反射私有字段 `t`；`[Hotfixable]` 仅替换方法体、不支持签名/泛型/状态迁移；当前快照无 `general/event/` 监听目录（版本漂移）。
9. 逐鹿范式：年边界 Postfix 仅 O(1) 入队，`Main.Update` 以 4ms/8 国预算消费；`(base+ΣAdd)×ΠMult` 修饰器只在读取侧应用且可回滚；快照 v5 用 `.tmp`+`File.Replace`、gzip 魔数、`BackupDepth=3`、`world_id` 双写 `MapStats.custom_data`。
10. MP 范式：King 权威、Server 纯中继；写入口 Prefix 拦截 + epoch 门控 + 50000 条缓冲重放 + 30s 全量基线；`TryBuildActorState` 字段级 JSON patch 补轮询盲区；Follower 以 `PassiveSim` 冻结模拟只跑视觉/移动。
