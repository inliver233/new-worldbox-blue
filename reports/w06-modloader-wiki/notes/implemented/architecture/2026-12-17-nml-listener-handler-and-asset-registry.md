# Agent Note: NML 插件系统的两条可迁移主线：Listener/Handler 事件枢纽与 Asset 注册表

Status: implemented

## Problem

评估 WorldBox 的 NeoModLoader 教程以服务自研引擎插件系统时，最容易被教程的章节清单（交互栏、按钮、文案、配置、上传）带偏，误以为插件系统的核心是 UI 包装；而真正决定“多个第三方插件能否长期共存、能否在游戏事件上安全扩展”的两项结构——事件扩展点与内容资产注册方式——散落在教程的进阶页与类介绍页中，不集中记录就会被后来的实现者重新讨论或遗漏。若不把这两条主线连同其证据与代价单独记下，迁移清单只能停留在功能罗列层面。

## Decision

把 NML 中与引擎解耦、可直接迁移的两条主线作为自研插件系统的默认起点，并在迁移清单中以 Must 优先级记录：

1. **事件扩展走 Listener/Handler 枢纽，而不是多点补丁。** NML 在 `NeoModLoader.General.Event` 提供 `AbstractListener` 与 `AbstractHandler`：监听与处理是一对多（一个处理只属于一个监听），Listener 通过 HarmonyTranspiler 注入“依次调用各处理器”的代码，处理器为抽象类并经由对应监听器的静态 `RegisterHandler` 注册；其公开动机是解决常用事件上 HarmonyPatch 的冲突问题与一般 Prefix/Postfix 的性能问题（`web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:3-4,8-16`）。内置监听覆盖城市创建、家族创建、文化创建、国家创建、Plot 开始、战争开始/结束七组（同文件 `:22-28`）。迁移到自研引擎时保留“单注入点 + 处理器列表”的结构，注入手段替换为引擎原生事件钩子或脚本层拦截。
2. **内容扩展走 Asset 原型 + 分类型注册表。** 游戏内容围绕 `Asset` 展开，生物由 `data`（当前血量、位置、等级等实例态）与 `asset`（种族、能否在山地行走等共享定义）组成，asset 以引用共享以省内存（`web_refs/w06-modloader-wiki/类介绍-Asset.md:3-11`）；Mod 添加内容即构造资产实例并 `Add` 到对应库，如 `AssetManager.traits`（`web_refs/w06-modloader-wiki/Mod制作教程6-特质.md:30`）与 `AssetManager.powers`（`PowerLibrary`，`web_refs/w06-modloader-wiki/类介绍-GodPower.md:5`）。自研引擎以稳定字符串 ID 的资产注册表作为唯一内容扩展面，UI 与行为入口（`GodPower` 一类“人为行为”对象，`类介绍-GodPower.md:3`）只是挂在资产之上的表现。

两条主线共同的前提约束（同样来自 wiki，写入迁移清单时必须继承）：`Actor` 直接持有 `ActorAsset` 引用，因此热替换或覆写资产不会自动更新既有实例引用，只能原地改字段或手动更新引用（`web_refs/w06-modloader-wiki/Mod进阶教程8-模组重载.md:21`）；`ItemAsset` 被五类库共用只靠 `id` 与 `base_stats` 通用，是反面教材（`web_refs/w06-modloader-wiki/Mod制作教程7-装备.md:5-8,19`）。

## Alternatives considered

- **每个 Mod 各自对游戏方法打 Harmony 补丁**：这是 NML 出现前的直路，实现成本最低、对游戏无侵入，且 NCMS 时代生态即如此（`Mod进阶教程9-NCMS与NML通用mod.md:7`）。NML 仍保留对 BepInEx 插件与 NCMS 模组的加载能力（`Home(English).md:9-14`）。但 wiki 明确指出常用事件上多补丁会冲突并带来性能问题（`Mod进阶教程2-监听与处理.md:3-4`），故只作为兼容层，不作为自研引擎的推荐扩展方式。
- **让每个 Mod 自带事件总线、引擎只提供生命周期回调**：解耦更彻底，引擎无需维护监听器目录。代价是事件命名与触发点无法统一、不同 Mod 无法声明依赖同一事件语义；而 NML 的事实表明内置有限事件集（7 组）就足以覆盖主要扩展需求，并通过 Issue/PR 让新监听器并入核心（`Mod进阶教程2-监听与处理.md:33-35`），因此选择引擎侧收敛。
- **把所有内容做成继承式 OOP 类（子类化 Actor/City）**：对 Mod 开发者门槛高且与 Unity 资产管线不亲和。NML 选择数据资产 + 注册表并由 `GodPower` 把“人为行为”也资产化（`类介绍-GodPower.md:3-5`），故不采继承式。

## Consequences

- **收益**：事件扩展点数量与性能开销从“Mod 数 × 事件点”收敛为“事件点数”；内容扩展只需注册表 `Add`，与表现层天然分离。
- **代价与已知上限**：wiki 未说明处理器调用顺序、异常隔离、线程归属（`Mod进阶教程2-监听与处理.md:22-28` 仅列名称），自研实现必须自行补齐这些契约；事件覆盖只到七类宏观对象，逐帧/世界 tick 钩子在 wiki 中无记载（`Mod进阶教程1-Harmony.md` 为占位）；NML 自身仍是运行时注入（HarmonyTranspiler）方案，非 .NET 引擎无法直接复用注入手段。若自研引擎尚无资产 ID 体系或原生事件钩子，应先补这两项基础设施再引入本决定。

## Verification

- 结构事实可在 `web_refs/w06-modloader-wiki/` 逐行复核：`Mod进阶教程2-监听与处理.md:3-4,8-16,22-28`、`类介绍-Asset.md:3-11`、`类介绍-GodPower.md:3-5`、`Mod制作教程6-特质.md:30`、`Mod进阶教程8-模组重载.md:21`。
- 产出落点：`reports/w06-modloader-wiki/REPORT.md` 第 1.4、4、7、11 章与 `APPENDIX.md` 的 API/对象模型速查表。
