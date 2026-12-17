# Agent Note: 补丁治理层：登记—隔离—屏蔽—回查四件套（最值得抄的架构决策）

Status: implemented

## Problem

逐鹿以 Harmony 寄生在 WorldBox v0.51.2（build 549）+ NeoModLoader 上，全工程有 31 个属性式补丁项（嵌套类按「外层+内层」计）加 5 个手工 `Mount` 项，`Purposes` 共 36 条登记（`Scripts/Core/ZhuluPatchRegistry.cs:56-109`）。旧实现是「反射扫描 + 5 处散落的手工 `Mount`」，能装上，但回答不了三个运维问题：一共装了多少补丁、哪个失败了、线上某功能失效时能不能只关它来定位。

代价已经真实发生：F1（玩家改名捕获补丁）因 `AccessTools.Method(typeof(Actor), "setName", new[] { typeof(string) })` 参数个数写错（实际是 `setName(string, bool)` 两参）恒返回 null，补丁从未挂载却无任何告警，潜伏整整一年，表现为「改名后立刻被覆盖回权威名」（`Scripts/Naming/ZhuluChineseNamePatches.cs:22-32`）。另一条教训是 v3 用字符串类型名 `[HarmonyPatch("Docks", ...)]`，在 NML 动态程序集环境下被 Harmony 解析到 0Harmony 程序集触发 `TypeLoadException`，五个守卫全部挂载失败，船坞 NRE 每帧炸断 `CityManager.update` 城市队列，人口从 3000 跌到 300（`Scripts/Adapters/DegenerateCityGuardPatch.cs:9-17`）。

只要补丁失败是静默的，「功能时灵时不灵」就无法与代码逻辑错误区分；没有稳定 Id 就无法做线上二分；没有回查就无法区分「Harmony 返回成功」与「补丁真的登记进了方法」。

## Decision

全工程补丁只有一份清单、一个安装入口：`ZhuluPatchRegistry`（`Scripts/Core/ZhuluPatchRegistry.cs:25-300`）。它由四件事组成。

### 1. 登记（BuildEntries）

`BuildEntries()` 反射扫描当前程序集里带 `[HarmonyPatch]` 的类或方法，按 `FullName` 排序（保持确定性安装顺序），Id 取「外层+内层」——`IdOf` 对嵌套类返回 `外层+内层`，避免多个 `Postfix` 内层类撞名（`ZhuluPatchRegistry.cs:115-119, 136-157`）。5 个手工项（`warfare`、`year_driver`、`save_sync`、`chinese_name`、`no_heir`）在同一函数末尾以显式 Id + 安装委托追加，顺序与旧 `Main.OnModLoad` 一致（`ZhuluPatchRegistry.cs:161-176`；`Scripts/Main.cs:83-96`）。`Purposes` 字典为每个 Id 登记一句话用途（`ZhuluPatchRegistry.cs:56-109`，36 条），新增补丁类必须在此追加一行，由 `Tests/PatchRegistryTests.cs:38-105` 强制：未登记、Id 重复、手工项不齐、登记集合与程序集实际补丁类型不一致、用途为空，任一命中即测试失败。

### 2. 隔离（InstallAll）

`InstallAll(harmony, runtimeDir)` 先 `BuildPlan` 再逐项安装：手工项调 `Install(harmony)`，属性式补丁走 `harmony.CreateClassProcessor(type).Patch()`；每项包在独立 `try/catch` 里，单项失败不牵连其余，最终产出 `InstallReport{Total, Installed, Failed, Skipped, Failures, SkippedIds}`，有失败时逐项点名写 `LogError`，无失败写一行 `Summary`（`ZhuluPatchRegistry.cs:44-50, 258-298`）。`BuildPlan` 与 `InstallAll` 分离，治理层本身能在无游戏运行时环境被单测验证（`ZhuluPatchRegistry.cs:209-253`）。

### 3. 屏蔽（patch_mask.txt）

`<mod>/.runtime/patch_mask.txt` 每行一个 Id，`#` 开头为注释、空行忽略、大小写不敏感；命中的补丁本次不安装，并在 `InstallReport.SkippedIds` 记账。写了但登记表里不存在的 Id 归入 `UnknownMaskIds` 并告警（多半是拼错或补丁已删）。屏蔽清单是「人为诊断操作」，用 Info 而非 Warning 记录（`ZhuluPatchRegistry.cs:183-207, 236-253`）。测试覆盖「无屏蔽全装 / 命中已登记 Id / 未知 Id 归未知 / 全部屏蔽后待装为空」四条路径（`Tests/PatchRegistryTests.cs:78-104`）。

### 4. 回查（ZhuluCompatibilityReport）

`ZhuluCompatibilityReport.Run()` 在所有补丁安装完成后由 `Main.OnModLoad` 调用（`Scripts/Main.cs:92`）。它用 `AccessTools.Method`/`CheckMethodWithFallback`/`CheckDynamicMethod` 核对关键原生 API 是否存在，再用 `Harmony.GetPatchInfo(method)` 检查 `Owners` 或 Prefix/Postfix/Transpiler/Finalizer 列表里是否有本 Mod 的 HarmonyId `zhulu.rebuild.kingdom_tabs`——只认自己的补丁，防其他 Mod 误报（`Scripts/Core/ZhuluCompatibilityReport.cs:29-129, 211-233`）。`PATCHED`/`FOUND` 降为 Info，`MISSING`/`UNPATCHED` 升为 Error 并逐项点名汇总（`ZhuluCompatibilityReport.cs:84-123`）。同一课也写进了手工挂载点：`NoHeirSuccessionPatch.Mount` 在 `harmony.Patch` 之后立刻 `Harmony.GetPatchInfo(execute)` 回查 owner，未登记即报 Error（`Scripts/Adapters/NoHeirSuccessionPatch.cs:39-77`）。

### 契约与红线

- 属性式补丁仍交给 Harmony 的 `CreateClassProcessor`，治理层只做登记、隔离、统计、可屏蔽，不改存量补丁类。
- 目标可能是 `internal`/非 public 的方法必须手工 `Mount`（`AccessTools.Method` + `harmony.Patch`），因为属性方式对 internal 目标匹配失败会静默跳过（`Scripts/Adapters/ZhuluSavePatch.cs:14, 31-60`）。
- 补丁目标一律 `typeof` 强引用，禁止字符串类型名（`DegenerateCityGuardPatch.cs:9-17`）。
- 新增补丁类 = 写补丁类 + 在 `Purposes` 登记一行；漏登记会被测试拦住，不需要改 `Main`。

## Alternatives considered

- **维持「反射扫描 + 5 处散落手工 Mount」的旧实现** — 最强论据：零维护成本，新增补丁无需同步任何表；它已经能装上全部补丁。被否：它无法回答「装了多少 / 哪个失败 / 能否只关它」，F1 补丁静默失效一年正是缺这层可观测性；散落安装也没有汇总的失败报告。
- **字符串类型名 `[HarmonyPatch("Docks", "buildBoatFromHere")]`** — 最强论据：不依赖编译期引用，原版类型改名或程序集边界变化时不至于编译失败。被否：NML 动态程序集环境下 Harmony 把字符串解析到 0Harmony 程序集，触发 `TypeLoadException`，五个守卫全部挂载失败成空枪并引发连锁 NRE（`DegenerateCityGuardPatch.cs:9-17`）；因此改为 `typeof` 强引用，对 internal 目标则手工 `Mount`。
- **把全部补丁改成一张手工 `Mount` 清单（不要反射扫描）** — 最强论据：显式、可按依赖排序、无隐式发现。被否：要重写三十余个存量属性式补丁类，违背「尽量不动存量代码」的约束；而且手工清单同样会漏项，反射扫描 + 测试逐一比对能把「漏登记」变成确定性失败。

## Consequences

- **收益**：安装结果变成一行可读的 `Summary` 与结构化 `InstallReport`；线上排障可写一个 Id 到 `patch_mask.txt` 二分定位，无需改代码重编译；`ZhuluCompatibilityReport` 把「游戏更新导致目标方法消失」与「补丁没挂上」分开点名；`PatchRegistryTests` 把登记完整性钉成契约，漏登记即失败。
- **代价与已知上限**：`Purposes` 表要随补丁增删同步维护（测试兜底但不自动生成）；`Harmony.GetPatchInfo` 只能证明 Harmony 登记了 owner，不能证明 IL 行为正确——F1 这种参数写错在「登记前」就失败了，靠的是 `CompatibilityReport` 的 `AccessTools.Method` 精确签名检查与 `NoHeirSuccessionPatch` 式挂后回查，不是登记表本身。自检里的分区数仍是硬编码（`ZhuluCompatibilityReport.cs:41-44` 写死期望 23，实际已注册 25），说明「注册表 + 手写期望值」并存会漂移，下一步应改为从注册表读取期望。屏蔽清单是手动文件，不校验语义依赖（屏蔽 A 可能导致依赖 A 的 B 失效）。
- **何时重访**：补丁数继续增长、或出现多个 Mod 共用同一 HarmonyId 时，需要按 owner 拆分自检；`ZhuluCompatibilityReport` 的硬编码计数应改为派生值。

## Verification

- `Tests/PatchRegistryTests.cs:38-105`（TestRunner 套件「补丁治理层（登记完整性/唯一性/结构）」，`Tests/TestRunner.cs:75`）：断言全部补丁已登记、Id 唯一、手工项恰为 5 个、属性式补丁与程序集实际类型逐一相等、用途非空、屏蔽清单四条路径。
- `Scripts/Core/ZhuluCompatibilityReport.cs:29-129`：启动时对关键原生方法做存在性与 owner 回查。
- `Scripts/Core/ZhuluPatchRegistry.cs:56-109`：当前 36 条用途登记；`Scripts/Core/ZhuluPatchRegistry.cs:258-298`：逐项隔离安装。
