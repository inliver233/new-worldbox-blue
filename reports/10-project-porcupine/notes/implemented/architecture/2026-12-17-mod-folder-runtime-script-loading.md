# Agent Note: StreamingAssets 的 Mod 目录：同名文件追加 + XML 覆盖 + MoonSharp/Mono 双脚本运行时

Status: implemented

## Problem

一个以教程和社区协作为目标的 Unity 项目，需要让玩家与 Mod 作者在**不重新编译工程**的前提下：新增或覆盖家具/瓦片/需求等原型、追加或覆盖脚本行为、替换图片与音频、增加本地化。Unity 自带的 AssetBundle/场景方式门槛高、不适合文本 diff 与 PR；而所有内容散落在各 C# 文件与 Resources 目录又无法被 Mod 替换。

## Decision

Project Porcupine 把全部玩法数据与脚本放到 `StreamingAssets`，用 `ModsManager` 统一做“基础目录 + 若干 Mod 目录”的顺序加载（`Assets/Scripts/Models/InputOutput/ModsManager.cs:17-31`）：

- **Mod 目录约定**：`StreamingAssets/Data/Mods/<ModName>/`（`ModsManager.cs:63-66`），每个 Mod 内部镜像主目录结构（`Furniture.xml`、`Furniture.lua`、`Images/`、`Audio/`、`Localization/` 等，见 `Assets/StreamingAssets/Data/Mods/README.md`）。
- **统一加载原语**：`LoadTextFile(directoryName, fileName, readText)` 先读 `StreamingAssets/<目录>/<文件>`，再遍历每个 Mod 目录找同名文件逐个回调读取（`ModsManager.cs:204-221`）；`LoadDirectoryAssets` 对基础与各 Mod 的目录调用 `SpriteManager.LoadSpriteFiles` / `AudioManager.LoadAudioFiles`（`ModsManager.cs:228-244`）。
- **原型覆盖语义**：XML 走 `LoadPrototypes(file, loader)`（`ModsManager.cs:169-179`），加载器是 `PrototypeManager.X.LoadPrototypes` → `PrototypeMap<T>.LoadPrototypes`：每个 `<元素>` new 一个 `T` 调 `ReadXmlPrototype`，最后 `Set(proto)` 以 `Type` 为键写入字典（`Assets/Scripts/Models/Prototypes/PrototypeMap.cs:147-190`）；`Set` 直接覆盖，`Add` 遇重名打警告后覆盖（`PrototypeMap.cs:124-141`）。因此 Mod 的同名 `type` 原型覆盖基础版，新 `type` 追加。
- **双脚本运行时**：`LoadFunctions(fileName, functionsName)` 按扩展名选 `LUA/`（`.lua`）或 `CSharp/`（`.cs`）目录，读文本交给 `FunctionsManager.Get(functionsName).LoadScript(text, name, type)`（`ModsManager.cs:135-162`）。`Functions` 持 `List<IFunctions> FunctionsSets`（`Assets/Scripts/Models/Functions/Functions.cs:18-29`）：Lua 由 `LuaFunctions` 用 MoonSharp `new Script()` 执行 `script.DoString(text)`，构造函数里 `UserData.RegisterAssembly()` 并 `RegisterGlobal(typeof(World))` 等（`Assets/Scripts/Models/Functions/LuaFunctions.cs:19-47`、`59-73`）；C# 由 `CSharpFunctions` 用 `Mono.CSharp.Evaluator` 引用当前 AppDomain 全部程序集（跳过 `System.Core`）编译脚本文本 + 一个占位 struct，再反射其全部 `public static` 方法进 `Dictionary<string, MethodInfo> methods`（`Assets/Scripts/Models/Functions/CSharpFunctions.cs:63-114`、`182-191`）。调用时 `Functions.GetFunctions(name)` 线性找第一个声明该函数的集合（`Functions.cs:143-154`）——先加载者优先。
- **主场景加载清单**：`LoadMainSceneFiles` 固定列出 9 个 Lua（Furniture/Utility/RoomBehavior/Need/GameEvent/Tiles/Quest/ScheduledEvent/Overlay）与 2 个 C#（FurnitureFunctions/OverlayFunctions）脚本，15 个 XML 原型，以及 `CharacterNames.txt`、`Images`、`Audio`（`ModsManager.cs:68-103`）；`LoadSharedFiles` 加载 DevConsole/Settings/PerformanceHUD 脚本与原型（`ModsManager.cs:111-128`）；本地化由 `LocalizationLoader` 用同样的“基础目录 + 各 Mod 目录”方式扫描 `*.lang` 与 `config.xml`（`Assets/Scripts/Localization/LocalizationLoader.cs:26-74`）。
- **脚本能力示例**：C# 热脚本 `FurnitureFunctions.cs` 是 `public static class` 静态方法（被 `GetProgressInfo` 调用，`Assets/StreamingAssets/CSharp/FurnitureFunctions.cs:1-33`）；Lua 侧可通过 `ModUtils.GetPlugablePowerConnectionForTile(tile)` 访问 C# 组件（`Assets/Scripts/Utilities/ModUtils.cs:142-150`、`Assets/StreamingAssets/LUA/Overlay.lua:30-46`）。

## 共享契约：加载顺序即优先级

- 同名原型：后加载的 Mod 覆盖前者（谁后加载谁生效，取决于 `DirectoryInfo[] mods` 的枚举顺序，无显式排序）。
- 同名脚本函数：**先加载者**命中（基础脚本先于 Mod），后加载的同名函数成为不可达代码 [归纳：`GetFunctions` 返回首个包含该名的集合]。
- 加载失败不阻断：XML 解析异常打日志后仍 `Set(prototype)`（`PrototypeMap.cs:176-190`）；脚本文件不存在仅 `LogError`（`ModsManager.cs:152-160`）；原型/函数缺失直到调用时才暴露（`Functions.cs:123-141`）。

## Alternatives considered

- **全部逻辑编译进 Unity 程序集，Mod 只允许换美术** — 最强论据：性能最好、类型安全、无运行时编译开销。为何没选：直接违背“社区共同开发 + 高度可定制家具”的初衷；新增一个车间或事件不该等重新构建与发包。
- **只支持 Lua，不引入 C# 热脚本** — 最强论据：MoonSharp 沙箱更安全、跨平台、启动快，无需 Mono 编译器依赖。为何没选：部分逻辑（如覆盖层数据 `OverlayFunctions.PowerGridAt`、进度文本）直接访问强类型 C# 结构更自然、更快，且项目已随包携带 `Mono Compiler/mcs.dll`；作者把两类脚本放在同一 `IFunctions` 抽象下（`Assets/Scripts/Models/Functions/IFunctions.cs`）混合调用。
- **使用 JSON 原型替代 XML** — 最强论据：与现代工具链更契合、嵌套结构表达力强。为何没选：当时（Unity 5.4 时代）`XmlSerializer + XmlReader` 是 C# 现成工具，且存档已用 JSON（`ModsManager` 只额外依赖 Newtonsoft 做存档与设置）；改格式并非当时的痛点 [推断：从代码未见迁移动机]。
- **用 Unity AssetBundle / ScriptableObject 做 Mod 载体** — 最强论据：官方管线、可做资源依赖与校验。为何没选：二进制资产不便代码评审与文本 diff，教程也不希望 Mod 作者必须装 Unity 编辑器。

## Consequences

- **收益**：Mod = 一个镜像目录，即可覆盖原型、追加 Lua/C# 函数、替换贴图/音频/本地化；项目自带 `ModDialogBox` 与 `ModsManager.GetModsFiles`（`ModsManager.cs:36-40`）；数据与代码分离使编辑器测试无需启动游戏即可解析 XML（`BuildableComponentTest.cs:21-45`）。
- **代价与已知上限**：C# 热脚本在进程内编译并反射调用，**无沙箱、无签名**，任何 Mod 都拥有完整进程权限；Lua 也通过 `RegisterGlobal` 暴露了 `WorldController/Settings/Scheduler` 等对象；同名 Lua 函数被遮蔽形成死代码；加载顺序依赖文件系统枚举；无 Mod 版本/依赖/冲突检测；原型“失败仍注册”；清单存在拼写错误（`LoadFunctions("PerfanceHUDCommands.lua", "PerformanceHUD")`，实际文件为 `PerformanceHUDCommands.lua`，`ModsManager.cs:127`）。
- **重访信号**：Mod 数量增长、出现兼容性事故，或需要上架平台的安全要求时，应补 `mod.json` 清单（依赖、版本、加载顺序）、加载期函数存在性校验、C# 脚本的隔离/禁用开关，以及 Lua 沙箱白名单。
