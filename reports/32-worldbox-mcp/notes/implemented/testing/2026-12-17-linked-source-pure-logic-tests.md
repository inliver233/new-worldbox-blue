# Agent Note: 纯逻辑抽离 + 链接源码的无游戏测试，加真机兼容矩阵

Status: implemented

## Problem

桥的核心代码运行在 Unity 2022.3 Mono（net462）与 BepInEx 5 宿主中，CI 与开发机没有安装 WorldBox，却需要验证大量容易出错的决策逻辑：神力委托选择优先级、半径/脉冲边界、回合门、权限常量、存档路径包含性、有界读取、截图缩放、消息总线、角色/权限默认值等。如果测试工程直接引用 Mod 项目，就必须有 `UnityEngine`、`BepInEx` 与游戏程序集，CI 无法在裸机运行；如果因为“没有游戏”就不测这些分支，像 0.1.0 的 `MetaSystemManager` 计数为 0、FactionPlayer 被误放行 `invoke_power`（`mod/src/WorldBoxBridge/Commands/Action/ActionPermissions.cs:8-15`）、存档路径前缀规则两次漏判（`mod/src/WorldBoxBridge/Commands/Control/SavePathResolver.cs:25-47`）这类缺陷就只能靠真机暴露。

## Decision

**测试项目不引用 Mod 项目，改为链接纯逻辑源文件**：`mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj` 目标 `net8.0`，用 `<Compile Include="..\..\src\WorldBoxBridge\...">` 显式链接 26 个没有任何 Unity / BepInEx / Newtonsoft 依赖的源文件，形成 15 个测试类（`WorldBoxBridge.Tests.csproj:9-52`；当前测试文件包括 `PowerDelegateSelectorTests.cs`、`PulsePathTests.cs`、`SavePathResolverTests.cs`、`SaveFileReaderTests.cs`、`TurnGateTests.cs`、`TurnOrderTests.cs`、`MessageBusTests.cs`、`AgentRegistryTests.cs`、`ConcurrencyGateTests.cs`、`ScreenshotScalerTests.cs` 等）。为让逻辑可链接，项目把分支决策从命令/HTTP 层剥离成独立类型：`PowerDelegateSelector`、`PulsePath`、`TurnGate`、`UiStateReport`、`WindowDismissal`/`DismissResult`、`ActionPermissions`、`SavePathResolver`、`SaveFileReader`、`GameSavePaths`、`ScreenshotScaler`、`ConcurrencyGate`、`AssetSuggester`、`BridgeRejectionException`、`ErrorCode`、`Permission`/`AgentRole`/`Agent`/`AgentRegistry`/`RequestContext`/`Session`/`TurnOrder`/`MessageBus`/`Objective`（`WorldBoxBridge.Tests.csproj:26-51`）。约定新类若要可测，必须不含 Unity/BepInEx 类型（`docs/development.md:86-88`）。

**接口缝隔离 Unity 访问**：`IGameUiAccess` 把 `ScrollWindow` 反射访问抽成接口，`GameUiAccess` 为其实现，`GetUiStateCommand` 依赖接口，`UiStateReport` 可脱离 Unity 测试（`mod/src/WorldBoxBridge/Reflection/IGameUiAccess.cs`；`Commands/Read/GetUiStateCommand.cs:18-67`；`Commands/Read/UiStateReport.cs:52-67`）。`ConcurrencyGate` 从 `MainThreadDispatcher` 中独立出来正是为了让帧任务上限可在 net8 上被测试（`docs/development.md:88`）。

**服务端用假桥做集成测试**：`server/tests/integration/` 用纯 Python（`aiohttp`）起一个实现桥 HTTP 契约的 fake bridge，验证客户端认证、信封解码与错误映射；e2e 套件（需真实游戏）默认由 CI 跳过（`docs/development.md:104-125`；`server/tests/integration/test_health_against_fake_bridge.py`）。

**真机验证状态进矩阵**：`docs/compatibility.md` 用 ✅/🔵/⚠️/❌ 逐版本记录“是否在真实游戏上跑过”。0.3.0–0.3.3 因发布 DLL 无法加载标 ❌，0.5.0/0.6.0 只有静态测试证据标 🔵，最后一次真机 ✅ 是 0.4.0；该矩阵由每日 GitHub Actions `compat-check.yml` 对比 Steam public build id（基线 `.github/worldbox-build-baseline.txt` 为 `19962337`）与发布流程维护（`docs/compatibility.md:3-20`）。

## Alternatives considered

- **测试项目直接引用 Mod csproj 并下载 Unity/BepInEx 参考程序集跑测试** — 可行（Mod 本身通过 `UnityEngine.Modules` NuGet 编译），但测试会绑定 net462 或需要模拟 Unity 运行时，裸 CI 上无法执行依赖帧循环/反射游戏的路径，而且引用整项目后反射访问代码会被拉起；链接纯逻辑源文件让测试保持快速、纯 .NET 8、无宿主依赖（`mod/Directory.Packages.props:16`）。
- **只靠服务端 fake bridge 与 e2e，不写 C# 单测** — fake bridge 验证的是 Python 客户端而非 C# 逻辑，覆盖不到委托选择、路径安全、有界读取等纯算法；本项目有 224 个 xUnit 用例且大多数不依赖游戏（`TODOS.md:10-11`）。
- **为了让类可测而引入 Mock 框架模拟 Unity 类型** — 需要为 `MonoBehaviour`/`ScreenCapture` 等伪造类型或改用接口包装所有 Unity 调用，侵入性高；项目只对确实需要分支测试的 UI 访问抽 `IGameUiAccess`，其余反射层以真机 e2e 验证。
- **不标 🔵，只记录“已发布”** — 会让 0.3.0–0.3.3 这种“DLL 根本不加载”的版本看起来与可用版本一样；项目明确 🔵 表示“已发布、未经真机验证”，并在矩阵说明中写道，空行会像绿色行一样掩盖问题（`docs/compatibility.md:20`）。

## Consequences

- **收益**：核心决策逻辑（半径 1–50、脉冲 1–200、TurnGate 的 Action/Control 白名单、路径逃逸、256 MiB 上限、撕裂读、消息游标、权限位）可在无游戏机器上回归；评审者可以在 `WorldBoxBridge.Tests.csproj` 一眼看到“可测边界”清单；真机缺口以 🔵 显式暴露而非隐藏。
- **代价与已知上限**：需要手工维护链接清单，新增纯逻辑文件必须同步加入 csproj 否则测试静默不覆盖；`WorldBoxBridge.Tests.csproj` 注释说明测试无法触碰任何 Unity 类型，所以反射路径、UI、截图、存档真实读写、`MainThreadDispatcher` 本体仍只能真机验证；`SavePathResolver` 的 `PathTooLongException` 分支因 net462 与 net8 路径长度限制不同在测试中不可达（`SavePathResolver.cs:79-82` 注释）；`TODOS.md:141-152` 记录 `SaveFileReader` 的拒绝逻辑只在 Linux/.NET 8 探针上验证过，与插件实际 Mono net462 运行时不同。
- **必须重访的信号**：当 CI 具备真实 WorldBox 安装或可信的无头宿主时，应把 🔵 翻成 ✅ 或 bug；若测试工程开始需要引用 Unity 类型，说明纯逻辑边界被破坏，应把分支重新下沉为可链接类型。
