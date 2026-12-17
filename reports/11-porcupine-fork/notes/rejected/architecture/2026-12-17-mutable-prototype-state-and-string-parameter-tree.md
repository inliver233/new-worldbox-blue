# Agent Note: 把可变实例状态挂在静态原型单例上，并以字符串参数树与隐式脚本域路由

Status: rejected — 该路线已在本仓库造成多局不可隔离与存档参数丢失，仅作防重犯记录，不得在新代码沿用

## Problem

项目早期为让 Lua 脚本以最短路径访问数据（`World.Current`、`PrototypeManager.Quest`、`furniture.Parameters["x"]`、`EventActions.Trigger("OnUpdate", furniture)`），选择了三条省事设计：① 原型（`PrototypeMap<T>` 中的对象）既是模板也是实例状态的承载点（`Quest.IsAccepted/IsCompleted`、`QuestReward.IsCollected` 直接改在全局单例原型上，`Assets/Scripts/Models/Quest/Quest.cs:15-34`，`Assets/Scripts/Controllers/Events/QuestController.cs:35-80`）；② 所有运行时参数塞进全字符串的 `Parameter` 树（`Assets/Scripts/Models/Functions/Parameter.cs:15-244`）；③ 脚本函数名按域扁平注册，`EventActions.Trigger(name, params)` 用 `parameters[0].GetType().Name` 隐式决定 `FunctionsManager` 域（`Assets/Scripts/Models/Events/EventAction.cs:103-110`）。当项目从教学原型演进到带存档、Mod、多系统（房间/温室/任务/电网/工坊）时，这三条省事设计同时显露出状态泄漏、数据丢失与静默失效。

## Proposal

曾拟议保持现状并做局部修补，而不是重构：对 `Quest` 仅在 `QuestController` 轮询前手动重置 `IsCompleted=false`（Lua `Quest_Have_Furniture_Built` 已这么做，`Assets/StreamingAssets/LUA/Quest.lua:15-23`）；对 `Parameter` 继续用字符串并依赖 `float.TryParse` 与 `ToBool` 的宽松解析；对 `EventActions` 在 `Trigger` 里增加“若首参类型名找不到域再遍历全部域找同名函数”的兜底；对原型状态在 `World.ReadJson` 末尾加一段“重置全局原型可变字段”的清理函数。

## Alternatives considered

- **保持字符串参数树，仅修 `Parameter.ToJson` 的提前 `return`** — 最强论据是改动最小、不破坏现有 Lua 与 JSON 写入格式；但 `ToFloat()` 每次解析、`ChangeFloatValue` 用系统区域性拼字符串（`Parameter.cs:160-163`）、`this[key]` 读不存在键自动插入空参数（`:77-95`）等弱点仍在，且无法在加载期做类型校验，只能靠运行时才发现拼写错误。
- **只在 `World.ReadJson` 末尾重置原型可变字段** — 最强论据是无需改 `Quest`/`RoomBehavior` 结构即可让第二次读档“看起来正常”；但两局之间共享的静态原型无法支持“同一进程同时存在两个 world 的对话/测试”，`World.Current` 静态引用的 `TimeManager` 事件泄漏也无法解决，且任何新增带可变态的原型都要记得加入重置清单（脆弱约定）。
- **给 `EventActions.Trigger` 加“全域遍历找同名函数”兜底** — 最强论据是容忍首参类型名传错的情况、减少静默返回 null；但会掩盖真正的调用错误（本该报错的参数类型不匹配变成“碰巧找到同名函数”），并让同名函数在多个域时行为不可预测；正确做法是显式传域参数或每个 `EventActions` 记录自己的域。

## Risks

- 若重提“把实例/任务/进度状态放在原型单例上”或“字符串参数树 + 隐式脚本域路由”，会再次出现：多局/多存档状态串扰（Quest 完成度、原型 `health` 浅拷贝共享见 `Assets/Scripts/Models/Buildable/Furniture.cs:108`）、存档往返丢多键参数（`Parameter.cs:195-208` 只写首个子键）、场景往返后 `PrototypeManager.Initialize` 的 `isInitialized` 守卫导致原型不刷新（`Assets/Scripts/Models/Prototypes/PrototypeManager.cs:137-142`）、Lua 访问不存在的 C# 属性静默得到 nil（`Assets/StreamingAssets/LUA/Furniture.lua:599-603` 引用 `CurrentThreshold` 而 C# 侧已改名）。
- 仅当能保证单一世界、单存档、无 Mod、且不需要测试隔离时，该路线的低成本才成立；本仓库已超出该边界，故判定为 rejected。
