# 31-neomodloader 精炼摘要

- 项目：WorldBox NeoModLoader（NML） | 来源：https://github.com/WorldBoxOpenMods/ModLoader | commit：`b7f41407`（2026-12-12） | 许可证：MIT
- 技术栈：C# / .NET Framework 4.8 / Unity（WorldBox Mono）/ Roslyn 运行时编译 / Harmony + MonoMod Detour / Mono.Cecil / Steamworks / FMOD Core | 规模：283 文件、170 个 `.cs`、25,662 行 C#、约 31MB（DLL 占 30MB）、38 个语言包
- 架构范式：面向对象 + 插件宿主 + 运行时编译管线 + 依赖图/事务式启用计划 + 声明式特征 DAG + 资源覆盖树 + 运行时方法补丁（非 ECS）
- 一句话定位：闭源商业游戏 WorldBox 的社区 Mod 加载器与开发生态工具链，不改宿主源码即可完成"清单发现 → 依赖求解 → 运行时编译 → 资源/资产/本地化/UI 扩展 → Workshop 分发 → 开发者热重载"。
- 成熟度：活跃（2026-12 仍在提交；含 Mod Hub、AI 披露、编译缓存、IL 热重载等新特性；无独立测试工程）

## 五大精华
1. **事务式启用计划**：`ModEnablePlan` 保存 `RequestedRoots/AutoEnabledNodes/PlannedEnabledNodes/LoadOrder/DesiredEnabledSnapshot`（`services/ModEnablePlan.cs:5-20`），三色 DFS 检查环/互斥/缺失并自动拉起依赖（`services/ModDepenSolveService.cs:144-259`），成功 `CommitEnablePlan`、失败按快照 `RollbackEnablePlan`（`:84-109`）。
2. **运行时 Roslyn 编译 + 环境感知缓存**：源码 mod 在游戏内编译成 `CompiledMods/{UID}.dll`（`services/ModCompileLoadService.cs:1051-1071`），`ModCompilationCache` 记录依赖快照、平台/游戏版本环境签名与时间戳（`api/ModCompilationCache.cs:3-37`、`utils/ModInfoUtils.cs:715-790`）；拓扑分层后阶段内 `Parallel.ForEach(CPU-1)`（`services/ModCompileLoadService.cs:639-641`）。
3. **全链路资源与资产覆盖**：`ResourcesPatch` 用 `ResourceTree` + Harmony 补丁 `Resources.Load/LoadAll` 让 `GameResources` 覆盖宿主资源（`utils/ResourcesPatch.cs:157-245`、`:247-426`）；`AssetLinker` 按 `Link{TypeName}` 反射链接 Actor/Architecture/Trait/Kingdom 等资产（`utils/AssetLinker.cs:20-131`、`:133-714`），`AssetExtension.ForEach` 监听 `AssetLibrary<T>.add`。
4. **分阶段生命周期 + 特征 DAG**：`IMod` 生命周期 `OnLoad → Awake → OnEnable → Start → Update`（`api/IMod.cs:10-13`），`IStagedLoad.Init/PostInit` 由宿主全局两阶段栅栏调度（`WorldBoxMod.cs:180-196`）；mod 内功能块用 `IModFeature` + `RequiredModFeatures` 自动拓扑（`api/ModFeatureManager.cs:80-304`）。
5. **Mod Hub 与安全下载**：`WorkshopCatalog` 一次会话最多拉 40 页、本地过滤排序（`services/WorkshopCatalog.cs:32-186`、`services/ModListingQuery.cs:66-193`）；`WorkshopDownloadQueue` 主线程串行 250ms 轮询、90s/15s 超时、失败退订（`services/WorkshopDownloadQueue.cs:100-285`）；**新下载一律保存为禁用**并要求首次确认安全提示（`services/ModDownloadService.cs:204-227`、`ui/ModBrowserPage.cs:86-101`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **两段式加载 + 事务式启用计划**：计划阶段图计算不写盘，Commit/Rollback 管理启用意图（`services/ModDepenSolveService.cs:84-109`、`services/ModCompileLoadService.cs:480-554`）。
- [Must] **清单 Schema/State 配置合并**：默认配置只当 schema、用户配置只存值，类型变化宽松转换、越界夹取、原子保存（`api/ModConfig.cs:423-550`、`:759-786`）。
- [Must] **资源虚拟文件系统**：统一 `load(path)` + 路径树覆盖，mod 不需改游戏包（`utils/ResourcesPatch.cs:247-426`）。
- [Should] **可选依赖 = 编译引用 + 预处理符号 + 失败降级重试**（`services/ModCompileLoadService.cs:809-844`、`:978-989`）。
- [Should] **插件数据命名空间化嵌入宿主存档**：`SerializedCustomData{ModId,DataVersion,Data}` 存入 `BaseSystemData.custom_data_string`（`general/game/extensions/DataExtension.cs:18-103`）。
- [Should] **确定性排序**：拓扑/计划/根集合全部按 UID 排序，编译 `deterministic: true`（`utils/ModDependencyUtils.cs:247-304`、`services/ModCompileLoadService.cs:1055-1056`）。

## 避坑与不要照抄 Top 3
- **硬编码宿主 UI 路径/预制体名**（`general/ui/tab/TabManager.cs:23-48`、`general/PowerButtonCreator.cs:282-296`）：已有"0.51.0/0.51.1+"分支与空 Tab 保护（`general/ui/tab/WrappedPowersTab.cs:34-44`）；自研引擎应提供稳定 UI 注册 API。
- **依赖 publicized 程序集 + 补丁私有成员而没有 ABI 契约**（`NeoModLoader.csproj:73-75`、`api/ModDeclare.cs:256-257`）：每次宿主更新都可能静默失效；且**无法卸载已加载 mod**（`services/InstalledMod.cs:80-84`），禁用仅下次启动生效。
- **未被验证的遗留/注释陷阱**：`IncompatibleWith` 注释说不支持但已实现（`api/ModDeclare.cs:225` vs `services/ModDepenSolveService.cs:202`）；`TargetGameBuild` 未生效；`IUnloadable` 已废弃（`api/IUnloadable.cs:6`）；`ReconstructedVanillaTab.Init` 提前 `return`（`:20-23`）；`DebugService` 构造把 `Transpiler` 误赋 `Postfix`（`services/DebugService.cs:69`）。

## 独特亮点（其他项目没有的）
- **`[Hotfixable]` 方法级 IL 热重载**：Mono.Cecil 对旧/新方法体做 IL 指纹、收集编译器生成被调方法、`DynamicMethod` 重发射并解析回旧运行期成员以保持静态状态，再用 `MonoMod.RuntimeDetour.Detour` 替换入口，明确降级泛型/async/闭包（`utils/ModReloadUtils.cs:804-866`、`:1070-1265`、`:1501-1518`）。
- **NCMS 源码级兼容层**：语法树检测 `[ModEntry]` 后向 mod 编译单元注入全局 `Mod` 类（`ncms_compatible_layer/NCMSCompatibleLayer.cs:17-131`、`services/ModCompileLoadService.cs:1019-1047`）。
- **移动端 PC 输入模拟**：Harmony 拦截 Unity `Input.GetKey*`，用可拖拽虚拟键 + `MouseSystem` 触摸状态机模拟键鼠（`services/PCInputSystem.cs:11-183`、`:360-566`）。
- **AI 内容披露闭环**：manifest 字段 → 描述正则更新 → 缩略图徽章合成 → Workshop 标签 → 商店过滤（`services/ModWorkshopService.cs:131-371`、`services/ModListingQuery.cs:34-48`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 初始化/依赖用**图 + 事务计划 + 分阶段栅栏**；运行期事件用引擎一等事件/钩子，不要靠补丁猜。
- 资源与资产必须**从第一天统一入口**（`load(path)`、`load→register→link` 三段），否则 mod 覆盖与数据驱动无从做起。
- 给插件提供**版本化公开 API 与稳定 ABI**；"publicized 私有成员"只适合不可改宿主的移植期，不能作为长期契约。
- 插件**下载默认禁用、显式启用、失败回滚、状态可解释**；安全边界（签名/权限/沙箱）应在加载器层设计。
- 开发体验（热重载、可观测日志队列、配置 schema 迁移、确定性排序）决定生态活跃度，可后置但不能缺失。

## 局限与未验证项
- 全部结论来自静态阅读（未编译/未运行/未进游戏）；仓库无测试工程与基准数据。
- 宿主 `Assembly-CSharp` 内部（`SmoothLoader`、`AssetManager` 泛型库、publicized 可见性放行机制）不在仓库源码内，相关为 `[推断]`。
- Workshop/Steamworks、BepInEx 自动安装与 `mklink runas`、Linux/macOS/Android/iOS 分支、热重载运行时降级均未实测。
- 版本治理空白：依赖只有 UID 无版本约束，`targetGameBuild` 未校验；`ParseVersion` 无调用者。

## 关键源码路径
- `WorldBoxMod.cs:68-212` — 入口与 SmoothLoader 分阶段初始化
- `services/ModCompileLoadService.cs:619-691`、`:930-1107` — 阶段并行编译与 Roslyn 编译核心
- `services/ModDepenSolveService.cs:144-259` + `services/ModEnablePlan.cs:5-20` — 三色 DFS 与事务计划
- `utils/ModDependencyUtils.cs:247-311` — Kahn 拓扑分层
- `utils/ModInfoUtils.cs:715-790` — 重编判定
- `api/ModDeclare.cs:15-138` — 清单模型
- `api/BasicMod.cs:102-171` — 生命周期与配置加载
- `api/ModFeatureManager.cs:175-304` — 特征 DAG
- `api/ModConfig.cs:423-550` — schema/state 迁移
- `utils/ResourcesPatch.cs:157-245` — 资源覆盖补丁
- `utils/AssetLinker.cs:91-131` — 资产链接分派
- `general/LM.cs:285-354` — 本地化覆写与补丁
- `general/ui/tab/TabManager.cs:23-267` — Tab 重建与补丁
- `utils/ModReloadUtils.cs:1070-1265` — 热重载
- `services/WorkshopCatalog.cs:32-186` + `services/WorkshopDownloadQueue.cs:69-301` — Workshop 浏览/下载
- `services/ModDownloadService.cs:204-227` — 新下载禁用
- `ui/ModHubWindow.cs:10-68`、`ui/ModBrowserPage.cs:86-186` — Mod Hub UI
- `ncms_compatible_layer/NCMSCompatibleLayer.cs:17-131` — NCMS 兼容

## 置信度与推荐精读指数
- 置信度：高（核心 30+ 文件全文精读、1,041 条 `路径:行号` 锚点全部核对存在；行为性结论未实测，宿主内部实现为推断）
- 精读指数：★★★★★（对"商业游戏插件系统/自研 Mod 生态"极有参考价值）
- 原文报告：`reports/31-neomodloader/REPORT.md`（约 15,200 中文字；另见 `APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`notes/` 6 篇 Agent Notes、`EXTRA_INDEX.md`）
