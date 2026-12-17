# Agent Note: 本项目最值得抄的架构决策——三原语动作 + 运行时资产发现 + 纯函数策略层

Status: implemented

## Problem

WorldBox 是一个内容量很大的沙盒：股票 0.51.x 约 20 种瓦片、322 个演员资产、339 个神力资产（`README.md:162`；`docs/command-reference.md:37-40`），且会随游戏更新和 Mod 继续增长。一个给 AI 用的控制接口如果按每个资产/每个动作手写命令（例如 `spawn_human`、`spawn_dragon`、`cast_meteor`、`trigger_plague`……）会立刻膨胀成数百个工具：模型难以选择，文档与参数校验要逐个维护，游戏更新新增资产时接口就过时。反过来，如果为了“少暴露”只写少量硬编码快捷动作，又无法覆盖完整玩法。另外，这些动作的调用语义并不统一：有的神力是单格点击，有的是笔刷区域，有的是全局开关，有的需要拖动或按住重复；把选择逻辑散落在命令与 HTTP 层会导致“发现工具报告支持某能力、真正调用却不支持”的漂移（项目曾因 `ActionPermissions` 分散在两个文件导致 FactionPlayer 越权调用 `invoke_power`，见 `mod/src/WorldBoxBridge/Commands/Action/ActionPermissions.cs:8-15`）。

## Decision

**动作只保留三个原语，参数用运行时发现的资产 id**：

- `invoke_power(power_id, x, y, radius?, pulses?, x2?, y2?)`：覆盖 `AssetManager.powers` 中所有 `GodPower`（生成类、灾害类、drops/bombs、笔刷工具、全局 toggles），通过解析资产后选择其点击/笔刷/切换委托之一调用（`mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:70-155`、`157-340`）。
- `spawn(entity_id, x, y, count, adult, spawn_height)`：覆盖 `AssetManager.actor_library` 中未被 GodPower 暴露的演员，直接反射 `MapBox.instance.units.spawnNewUnit(string id, WorldTile tile, ...)`（`mod/src/WorldBoxBridge/Commands/Action/SpawnCommand.cs:40-102`、`173-269`）。
- `paint_tile(x, y, tile_id?, top_id?, radius)`：直接写 `WorldTile.setTileType(string)` / `setTopTileType(TopTileType, bool)`（`mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:37-92`、`153-215`）。

**发现先于行动**：`list_tiles`、`list_actors`、`list_powers`、`list_speeds` 运行时枚举 `AssetManager` 的 `tiles`/`actor_library`/`powers`/`time_scales`，经 `AssetCatalog` 统一反射 `AssetLibrary<T>` 的 `list` 字段与 `Asset.id`、过滤 `$`/`_` 模板资产，并把基础类型附加字段投影为 JSON（`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-153`、`194-210`；`Commands/Discovery/ListActorsCommand.cs:15-24`；`ListPowersCommand.cs:22-29`）。错误 id 返回 `UNKNOWN_ASSET` 并附带基于 Levenshtein 距离的 top-5 `did_you_mean`（`mod/src/WorldBoxBridge/AssetSuggester.cs:12-78`；`AssetCatalog.cs:149-153`）。`worldbox_capabilities` 与 `GET /capabilities` 再把每个命令的实时 JSON-Schema、描述、`requires_main_thread` 暴露给调用方（`HttpBridge.cs:731-761`；`tools/meta.py:37-48`）。

**策略逻辑抽成纯函数并与发现共用**：`PowerDelegateFields` 按具体 power 类型缓存五个委托字段的读取（`PowerDelegateFields.cs:72-111`）；`PowerDelegateSelector.Select` 用一张决策矩阵决定走哪个委托、是否需要笔刷以及半径（`PowerDelegateSelector.cs:45-94`）；`invoke_power` 与 `list_powers` 都调用同一个 selector，`list_powers` 用 `radius=1` 探针推导 `supports_radius`、用 `radius=null` 探针推导 `is_toggle`（`ListPowersCommand.cs:66-116`）。笔刷半径通过 `Config.current_brush` 设置为 `circ_<radius>`（`Brush.get(int,string)` 会按需克隆），每次委托调用前后保存并恢复玩家原选择（`BrushAccess.cs:78-109`；`InvokePowerCommand.cs:342-425`）。

**动作语义封装为地址可组合参数**：`radius`（1–50）把圆盘范围交给游戏自己的笔刷机制（`docs/game-api-notes.md:203-236`）；`pulses`（1–200）+ `x2/y2` 把“按住/拖动”表达为每 Unity 帧一次委托调用与线性插值路径（`PulsePath.cs:35-45`；`InvokePowerCommand.cs:459-590`）。

## Alternatives considered

- **按资产手写专用工具（例如每个种族/灾害一个工具）** — 对模型来说参数更直观，但 339 个神力 + 322 个演员会产生数百个工具，超出上下文与选择能力，且每次 WorldBox 更新或 Mod 新增内容都要改 Python/C# 两侧；当前方案让工具表面固定为 29 个，内容扩展零代码改动（`README.md:157-170`；`docs/index.md:25-34`）。
- **只提供少量“预设法术”快捷方式（召唤陨石、召唤龙等）** — 实现快、演示友好，但覆盖面取决于维护者枚举了哪些，无法表达 339 个神力中的笔刷/开关/组合行为，也违反“100% 覆盖通过三原语”的目标（`docs/command-reference.md:131-145`）。
- **把资产数据在 Python/C# 中静态硬编码成表** — 可以做到启动快与类型安全，但游戏更新/Mod 会立刻导致 id 漂移，且无法适应 0.51.x 不同构建；运行时反射枚举让 catalog 始终等于当前运行进程的真实内容（`docs/game-api-notes.md:43-66`；`AssetCatalog.cs:10-22`）。
- **把“哪个委托、是否支持半径”写成静态清单** — 需要人工维护 339 项，且容易与真实调用路径分叉；项目改为 discovery 与 invoke 共用同一个 `PowerDelegateSelector`，从结构上消除漂移（`ListPowersCommand.cs:74-116`）。

## Consequences

- **收益**：工具数量固定且小（29 个），模型只需理解“发现→选 id→调用”的模式；新增 tile/actor/power 由游戏资产注册即可自动可用；`supports_radius`/`is_toggle` 与实际调用永远一致；笔刷、脉冲、拖动对调用方是参数而不是新工具。
- **代价与已知上限**：通用原语牺牲了类型安全与专属校验——参数错误只能在运行时以 `BAD_ARGS`/`UNKNOWN_ASSET`/`GAME_REJECTED` 暴露，模型必须多走一次发现调用（`docs/command-reference.md:131-145`）；并非所有神力可驱动：`click_special_action` 未接入，依赖实时鼠标状态（如 `finger` 读 `player_control.first_pressed_type`）会被 `GAME_REJECTED`（`InvokePowerCommand.cs:389-408`；`docs/game-api-notes.md:314-316`）；笔刷返回 id 未完全确认，`BrushAccess` 构造 `circ_<radius>` 且只告警不一致（`BrushAccess.cs:62-109`；`TODOS.md:188-197`）；`paint_tile` 半径 200 的圆盘会逐格反射调用，单帧开销由调用方控制 [推断]（`PaintTileCommand.cs:153-203`）。
- **必须重访的信号**：若游戏把 `GodPower` 委托字段改名/改类型，`PowerDelegateFields.AnyFieldPresent` 会变 false 让 `invoke_power` 报 `GAME_REJECTED`（`InvokePowerCommand.cs:264-270`）；若需按势力作用域执行神力，应新增能表达 kingdom 参数的命令而不是放宽 `ActionGlobal`（`ActionPermissions.cs:24-30`；`docs/multi-agent.md:138-157`）。
