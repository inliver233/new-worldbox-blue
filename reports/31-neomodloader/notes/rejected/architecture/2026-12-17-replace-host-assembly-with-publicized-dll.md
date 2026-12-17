# Agent Note: 直接替换宿主 Assembly-CSharp 为公共化程序集来开放私有成员

Status: rejected — 直接改写宿主程序集把加载器与单一游戏构建绑死，且分发受签名与文件完整性约束，NML 改为"编译期引用公共化副本 + 运行时 Harmony/Detour"。

## Problem

WorldBox 的 `Assembly-CSharp.dll` 把大部分字段、方法与类型设为 `private`/`internal`，而 mod 需要读写 `PowersTab._power_buttons`、`ScrollWindow._all_windows`、`LocalizedTextManager.instance._localized_text`、`AssetManager` 内部库等成员。C# 编译器在编译期会拒绝跨程序集访问非公开成员；即使强行编译出来，运行时的 Mono JIT 也可能因可见性检查抛出 `FieldAccessException`/`MethodAccessException`。如果不解决可见性，mod 作者就只能写大量反射字符串，既慢又易错。

## Proposal

把随 NML 分发的 `Assembly-CSharp-Publicized.dll`（由工具把所有成员改为 public 的宿主程序集副本）放到加载器的 `NML/` 目录下，并让宿主启动时改为加载这份公共化程序集，或用它与系统原有 `Assembly-CSharp.dll` 互换；mod 与 NML 自身直接编译引用公共化副本并直接调用私有成员，不再依赖运行时反射。这样所有 mod 源码可以像写游戏内部代码一样强类型访问宿主成员，开发体验最佳。

## Alternatives considered

- **全部通过反射（`AccessTools`/`GetField`/`GetMethod` + 表达式树缓存）访问宿主私有成员** — 最强论据是不改动宿主程序集、对游戏更新更稳健，且 NML 已经具备 `RF` 表达式树缓存（`general/RF.cs:39-257`、`utils/ReflectionHelper.cs:28-162`）与 NCMS 兼容层 `Reflection` 扩展。被否的原因是每个 mod 都要为宿主成员手写反射样板并承担类型不匹配风险，且无法直接声明"继承宿主的 `MonoBehaviour` 子类并访问 protected 成员"等模式；于是 NML 只把反射用于加载器自身的小部分逻辑（如 `AssetLinker.AddToLibrary`、`ModWorkshopService.Init` 的 `RF.GetStaticField`）与兼容层。
- **只把公共化副本作为编译引用，运行时仍绑定宿主原版 `Assembly-CSharp`，由 Mono 运行时放行可见性** — 这是 NML 实际采用的方案（`NeoModLoader.csproj:73-75` 引用 `assembly-dependencies/Assembly-CSharp-Publicized.dll`；`ModCompileLoadService.cs:713-714`、`962-965` 默认 `UsePublicizedAssembly=true`；`WorldBoxMod.cs:294-326` 解包到 `NML/Assembly-CSharp-Publicized.dll`）。最强论据是编译期获得强类型访问、运行期不触碰宿主安装文件，且不必承担替换系统程序集的分发复杂度；代价是它依赖 WorldBox 当前 Mono 原生 mod 加载机制不对 mod 程序集的可见性做严格检查，且对游戏内部签名的变化没有任何编译期保障——每次游戏更新要靠公共化副本同步重建与运行期报错暴露问题。
- **发布官方 SDK/源码级补丁（要求宿主提供公开 API）** — 最强论据是长期最稳定、最安全。被否的原因是不可行：WorldBox 为闭源商业游戏，社区无法修改其构建；NML 只能在不改宿主源码/安装文件的约束内工作。

## Acceptance criteria（否决时的原始验收设想）

- mod 源码在不使用反射的情况下可直接访问宿主非公开字段/方法并成功运行；
- 不修改游戏安装目录中原始 `Assembly-CSharp.dll` 的字节；
- 游戏小版本更新导致宿主私有成员改名时，加载器能以明确日志定位到失败 mod，而不是崩溃整个游戏。

## Risks（否决时的原始风险清单）

- 公共化副本与宿主实际版本不一致时，mod 可以编译通过但在运行时触发 `MissingFieldException`/`TypeLoadException`；
- 替换宿主程序集可能与 Steam 文件校验、反作弊或平台完整性检查冲突，并影响其他依赖原版程序集的 mod 加载器（如 BepInEx）；
- 将游戏私有实现细节变成事实上的 mod API，形成"越私有越常用"的路径依赖，长期抬高游戏更新成本。
