# Agent Note: 内容门禁——源码生成、分析器、YAML Linter 与真实实例集成测试

Status: implemented

## Problem

SS14 的内容规模是 316 个 Server 系统、776 个 Shared 系统、778 个使用自动网络状态的组件文件、11,537 个实体原型与 2,218 个原型 YAML 文件，且贡献者众多。没有机器门禁时，任何约定（事件按引用传递、系统命名规则、组件字段访问权限、原型字段拼写、原型 ID 引用）都会在数千次 PR 后腐化，最终把成本转嫁给运行期与代码评审。需要一个“约定即编译器/CI 错误”的体系，同时降低样板代码量。

## Decision

把内容约定拆成四层机器门禁，并与源码生成配合：

1. **Roslyn 源码生成器（减少样板、统一模式）**：
   - `Robust.Shared.EntitySystemSubscriptionsGenerator` 扫描带 `[SubscribeLocalEvent]`/`[SubscribeNetworkEvent]` 等特性的方法，生成 `AutoSubscriptions()` 覆盖（`RobustToolbox/Robust.Shared.EntitySystemSubscriptionsGenerator/EntitySystemSubscriptionGenerator.cs:15` 起），已覆盖 439 个文件约 1,464 处（如 `Content.Shared/Metabolism/MetabolizerSystem.cs:39`）。
   - `Robust.Shared.CompNetworkGenerator` 为 `[AutoGenerateComponentState]` + `[AutoNetworkedField]` 生成 `_AutoState/_AutoDeltaState` 与状态处理器（`RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs:15`；注释自述当前非增量生成器，`:12`），覆盖 778 个文件；`Robust.Serialization.Generator` 生成数据定义的复制/暂停时间平移代码（`RobustToolbox/Robust.Serialization.Generator/ComponentPauseGenerator.cs:20` 起）。
2. **Roslyn 分析器（把约定变成编译错误/消息）**：`[ByRefEvent]` 必须按 `ref` 订阅与抛出（`RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17`、`:27`、`:37`）；`EntitySystem` 命名规则（`RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:15` 到 `:23`）；`[Access]` 限定字段可被哪些系统读写（`RobustToolbox/Robust.Shared/Analyzers/AccessAttribute.cs:53`，配合 `DamageableComponent.Damage` 这类标注）；另有 `MustCallBase`、`Dependency` 空值、`ObsoleteInheritance` 等 30 余个分析器位于 `RobustToolbox/Robust.Analyzers/`。
3. **数据校验**：`Content.YAMLLinter` 用 `PoolManager.GetServerClient` 启动真实服务端/客户端实例，对 `/Prototypes` 与 `/EnginePrototypes` 调用 `ValidateDirectory` 校验字段/类型/引用，再用 `ValidateStaticFields` 校验 C# 静态字段中的原型 ID（`Content.YAMLLinter/Program.cs:23`、`:81`、`:90`、`:91`、`:104` 附近）；CI 在 Release 构建上运行（`.github/workflows/yaml-linter.yml:47` 到 `:48`），另有地图/RSI 校验工作流。
4. **单元/集成测试与基准**：`Content.Tests`（纯数据/算法）与 `Content.IntegrationTests`（310 个测试文件，起真实 server/client 配对并池化，`Content.IntegrationTests/PoolManager.cs:75`；如 `Content.IntegrationTests/Tests/Linter/StaticFieldValidationTest.cs:16` 起）在 PR CI 中依次运行（`.github/workflows/build-test-debug.yml:53` 到 `:61`）；`Content.Benchmarks` 用真实地图与真实实例度量组件查询、PVS、大气反应等（`Content.Benchmarks/PvsBenchmark.cs:28` 起）。
5. **配置与构建约束**：Release 构建 `TreatWarningsAsErrors=true`（`MSBuild/Content.props`），`Nullable=enable`，LangVersion 14；PR 模板要求测试计划与 changelog（`.github/PULL_REQUEST_TEMPLATE.md`）；`CONTRIBUTING.md:1` 指向文档站规范。

## Alternatives considered

- **只靠 Code Review 与文档约定**：最强论据是零工具成本、灵活、不阻碍早期探索。但面对上千贡献者与上万原型，评审无法稳定发现类型/字段/引用错误；SS14 在保留文档规范的同时把可机器化的部分全部下沉到分析器、生成器与 Linter。
- **把原型校验做成纯静态 JSON Schema（不启动游戏）**：最强论据是快、无需构建完整游戏实例。SS14 的 `Content.YAMLLinter` 选择起真实实例，因为原型包含多态组件、类型序列化器、继承合并与 C# 静态字段交叉引用，只有真实 `IPrototypeManager` 才能完整校验；代价是 CI 更慢、构建更重。
- **让组件状态全部手写 `ComponentGetState/HandleState`**：最强论据是显式、可优化字段增量。生成器提供 `fieldDeltas` 与 `[AutoNetworkedField]` 并在 778 个文件中成为默认写法；手写仍保留给复杂状态（如 `DamageableComponentState`、`MapGridComponentState` 及其增量）。

## Consequences

- **收益**：约定冲突在编译期/PR 阶段失败；新组件默认获得网络状态、暂停处理与自动订阅；原型数据错误无法合入；集成测试覆盖真实 tick 与原型加载。`StaticFieldValidationTest` 还反向测试校验器本身，防止门禁失效。
- **代价与已知上限**：生成器增加编译时间与“魔法代码”（如 `ComponentNetworkGenerator.cs:12` 自述非增量、`ComponentFactory.cs:199` 到 `:207` 的 32 个网络字段上限）；YAML Linter 与集成测试需要起真实实例、CI 超时设置为 30 分钟量级；测试环境中对象按引用拷贝催生了 `#if !DEBUG` 特判（`Content.Shared/DoAfter/DoAfterComponent.cs:35` 到 `:50`）；被 `[Obsolete]` 标记的旧事件/API 仍在迁移（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:307`）。当生成器耗时或 Linter 时长成为瓶颈时，应重访并做增量生成与静态/动态分层校验。

## Verification

- 生成器与分析器源码位于 `RobustToolbox/Robust.Shared.EntitySystemSubscriptionsGenerator/`、`RobustToolbox/Robust.Shared.CompNetworkGenerator/`、`RobustToolbox/Robust.Serialization.Generator/`、`RobustToolbox/Robust.Analyzers/`，并在 `Content.Shared/Content.Shared.csproj`、`Content.Server/Content.Server.csproj` 通过 `Robust.*Generator.targets` 导入。
- CI 入口：`.github/workflows/yaml-linter.yml:48` 与 `.github/workflows/build-test-debug.yml:53` 到 `:61`。
