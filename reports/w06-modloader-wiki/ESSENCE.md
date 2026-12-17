# w06-modloader-wiki 精华提炼卡（ESSENCE）

> 来源限定：`web_refs/w06-modloader-wiki/`（commit `401cc5f2954473aaa7425f27cc6f9a6e5bf0e6f1`，2023-12-24）。以下 12 条精华均出自 wiki 原文锚点，跨文档综合处标 `[归纳]`，对引擎实现的猜测标 `[推断]`；每条含机制、设计洞察、可迁移模式、适用边界与代价、对自研 WorldBox-like 的落点。

### 精华 1：Listener/Handler 事件枢纽——用“单注入点 + 处理器列表”替代多 Mod 抢补丁

- **机制**：`NeoModLoader.General.Event` 提供 `AbstractListener` 与 `AbstractHandler`；监听与处理一对多（一个处理只属于一个监听）；Listener 通过 HarmonyTranspiler 注入“依次调用各个处理器”的代码；Handler 为抽象类，继承实现抽象方法后经对应监听器的静态 `RegisterHandler` 注册（`Mod进阶教程2-监听与处理.md:8-16`）。内置七组：`CityCreateListener/CityCreateHandler`（城市创建）、`ClanCreateListener/ClanCreateHandler`（家族创建）、`CultureCreateListener/CultureCreateHandler`（文化创建）、`KingdomSetupListener/KingdomSetupHandler`（国家创建）、`PlotStartListener/PlotStartHandler`（事件开始）、`WarStartListener/WarStartHandler`（战争开始）、`WarEndListener/WarEndHandler`（战争结束）（`:22-28`）。扩展途径：继承 `AbstractListener` 自建，或 Issue/PR 并入核心（`:33-35`）。
- **为什么有效/设计洞察**：动机原文直指“解决部分常用事件的 HarmonyPatch 冲突问题，以及一般的 HarmonyPrefix、HarmonyPostfix 带来的性能问题”（`:3-4`）。`[归纳]` 它把扩展点从“N 个 Mod 各改一次游戏方法字节码”变成“每个事件点一次注入 + N 个处理器顺序回调”，冲突面与补丁数不再随 Mod 数量线性增长，且处理器是普通 C# 对象，便于统一异常处理/顺序控制（wiki 未写明顺序与异常隔离规则，需自研时补齐）。
- **可迁移模式**：`EventHub { Listener(single hook, ordered handler list) }`；`Handler { OnEvent(ctx) }`；`Listener.RegisterHandler(handler)` 静态注册；注入点转发到 `forEach(handler => handler.Handle(ctx))`。
- **适用边界与代价**：依赖运行时可改写方法体（HarmonyTranspiler / .NET MethodBody 替换）；非 .NET 引擎需换成原生事件钩子或脚本层拦截。只覆盖引擎预置事件点，新增事件需要提 PR 或自建 Listener（意味着要能访问并补丁游戏内部方法）。
- **对自研落点**：Must。事件总线由引擎提供“单注入点/事件队列 + 处理器注册表”，处理器按 `(eventId, priority, modId)` 登记；规定异常隔离（单处理器失败不影响后续）与主线程归属（wiki 未述，应按主线程顺序执行设计）。

### 精华 2：Asset 原型 + 实例 data 分离，内容扩展 = 往类型化注册表 Add

- **机制**：“WorldBox 中几乎所有游戏内容均围绕 Asset 展开”；一个 Asset 包含一类对象的共同信息；生物的主要恒久信息 = `data`（当前血量、位置、等级）+ `asset`（种族、能否在山地行走等）；“一般 asset 都是引用，而不是拷贝”以省内存、避免重复设置（`类介绍-Asset.md:3-11`）。`Actor` 直接引用 `ActorAsset` 实例（`Mod进阶教程8-模组重载.md:21`）。注册示例：`AssetManager.traits.Add(trait)`（`Mod制作教程6-特质.md:30`）；`AssetManager.powers` 为 `PowerLibrary`（`类介绍-GodPower.md:5`）；泛型库 `AssetLibrary<T>`（`Mod进阶教程8-模组重载.md:21`）。
- **设计洞察**：`[归纳]` 用共享不可变原型 + 每实例仅存差异字段，降低内存与配置重复；Mod 无需继承实体类，只要“建资产对象 → 注册表 Add”，扩展面收敛且天然数据驱动。另一面代价被 wiki 自己暴露：`Actor` 对 `ActorAsset` 是强引用，热替换资产对象不更新既有引用（精华 9）。
- **可迁移模式**：`AssetRegistry<T> : Dictionary<string, T>`；`Actor { data: hp, pos, level; assetRef: *const ActorAsset }`；`Add(asset)` 校验 `id` 唯一；实例只存 id 或不可变指针。
- **适用边界与代价**：要求资产在运行期基本不可变；若需热改字段，须约定只改字段不换对象，或引入句柄/索引间接层（`[推断]` 这是自研更优解）。
- **对自研落点**：Must。首批注册表：特质、神力/行为、物品、装备、生物类型、建筑；每个资产带 `id`、图标路径、`base_stats` 等可序列化字段；存档只存 `id` 引用。

### 精华 3：特质资产 `ActorTrait` 的结构与四个易错字段

- **机制**：`new ActorTrait{ id="example", path_icon="ui/icons/neomodloader", type=TraitType.Positive, birth=50f, group_id=TraitGroup.fun }`，`trait.base_stats[S.damage] = 10`，`AssetManager.traits.Add(trait)`（`Mod制作教程6-特质.md:20-30`）。规则：`oppositeArr` 单向——A 含 B 时加 A 移除 B，反之不然（`:12`）；`path_icon` 根目录起（`:13`）；locale 键 `trait_{id}`、`trait_{id}_info`（`:14`）；`birth` ∈ [0,100] 而非 [0,1]（`:15`）。
- **设计洞察**：`[归纳]` 特质以“属性增量字典 + 互斥列表 + 出生权重 + 分组”描述，行为逻辑不在资产字段中（或由引擎按 id 特判，wiki 未说明）；互斥单向是省一半配置的偷懒设计，代价是语义不对称易错。
- **可迁移模式**：`Trait { id, icon, kind, birthPercent: 0..100, group, stats: Map<StatId, f32>, opposes: [TraitId] }`；加载时校验量纲（百分比 vs 比率）与双向一致性。
- **适用边界与代价**：字段量纲不统一（birth 百分比、配置滑块 0–1）是跨表易错点；互斥单向适合“成对特质只配一边”的场景，但需工具或加载期校验。
- **对自研落点**：Should。特质表做成数据文件 + 注册表；统一比率量纲为 0..1 内部表示并在 JSON 层用百分比字段名区分；`opposes` 建议加载期自动补全双向。

### 精华 4：`GodPower` 把“人为行为”资产化，与 UI 按钮解耦

- **机制**：“`GodPower` 包含了几乎所有的人为行为，包括放置生物、修改地形、调整时间流速、调整显示内容(较为特殊)等等”；`GodPower` 继承 `Asset`，统筹于 `AssetManager.powers`（`PowerLibrary` 实例）；字段含义见 `WorldBoxDocument`（`类介绍-GodPower.md:3-7`）。按钮只是其表现：`PowerButtonCreator.CreateGodPowerButton("GodPowerId", iconSprite, customParent, customPosition)` 要求调用前已创建并添加对应 `GodPower`（`Mod制作教程4-按钮.md:26,31`）；开关按钮 `CreateToggleButton` 对应 `GodPower.toggle_action`，且不应自行添加 `PowerLibrary::toggleOption`（`:39,44`）。
- **设计洞察**：`[归纳]` “行为”（改地形、调时间、放生物）被资产化后，按钮、热键、脚本都可复用同一 `GodPower`；开关状态由 `PowerLibrary.toggleOption` 统一维护，避免每个开关按钮各写切换逻辑。这是自研引擎做“上帝模式/工具栏”的直接蓝本。
- **可迁移模式**：`GodPower : Asset { id, icon, toggle?: bool, toggleAction, onApply(world, pos/target, ctx) }`；`PowerLibrary.Add(power)` + `ToggleOption(id)`；UI 层只按 id 绑定按钮。
- **适用边界与代价**：wiki 未给出 `GodPower` 的字段全集（指向外部 `WorldBoxDocument`）与 `toggle_action` 签名；把行为做成资产会引入一层 id 间接，调试时需从 id 反查实现。
- **对自研落点**：Must。新玩法优先实现为 `GodPower` 式可注册行为资产（如“火山喷发”“降下陨石”“加速时间”），再由 UI/脚本/事件系统共同调用。

### 精华 5：交互栏“页签→栏目列→按钮”三级布局与本地化键契约

- **机制**：`var tab = TabManager.CreateTab("TabId", "TabDisplayName's Key", "TabDescription's Key", iconSprite)`；`iconSprite = SpriteTextureLoader.getSprite("ui/icons/iconKingdomZones")`；`tab.SetLayout(new List<string>{ "mod_info", "creatures", "tile_brush" })` 定义三个从左到右、带分割线的子栏目（名字仅作分组）；`tab.AddPowerButton("creatures", spawnHumanPowerButton)` 多次挂按钮；`tab.UpdateLayout()` 使布局生效（`Mod制作教程2-交互栏.md:9-46`）。按钮本地化键：`"ButtonId"`、可选 `"ButtonId Description"`，窗口按钮另需 `"WindowId Title"`（`Mod制作教程4-按钮.md:17-18`）。
- **设计洞察**：`[归纳]` 布局与创建分离（先声明栏目顺序，再逐项挂按钮，最后统一 `UpdateLayout`），允许多个 Mod 往同一或各自页签分栏挂按钮而不改原 UI 代码；ID 全局唯一 + 键名派生规则让本地化可机械推导。
- **可迁移模式**：`TabManager.CreateTab(id, nameKey, descKey, icon)`；`Tab.SetLayout(columns: [string])`；`Tab.AddButton(column, button)`；`Tab.Commit()`；本地化键自动派生 `{id}`, `{id} Description`, `{windowId} Title`，缺键时启动期报错。
- **适用边界与代价**：依赖游戏 UI 层提供页签/按钮扩展点；wiki 无窗口内容创建 API（`Mod制作教程25-窗口.md` 占位）、无布局持久化说明。
- **对自研落点**：Should。工具栏采用“页签→栏目→按钮”三级模型，栏目名只作分组键，按钮统一绑定 `actionId`（指向 `GodPower` 或 `Window`）；缺 locale 时开发期直接失败（`LocalizedTextManager` 抛错，`Mod制作教程3-语言文件.md:3`）。

### 精华 6：声明式模组清单 + 必需/可选依赖 + 编译期宏

- **机制**：`mod.json` 字段 `name/author/version/description/RepoUrl/iconPath`（`RepoUrl` 可省，`iconPath` 从模组文件夹起算）（`Mod制作教程主页.md:59-74`）；依赖分 `Dependencies`（必需）与 `OptionalDependencies`（可选），均为模组 ID 数组，ID 格式 `{作者名}.{模组名}` 如 `"Inmny.Example-Mod"`（`Mod进阶教程6-模组依赖.md:5-7`）。必需依赖“当且仅当所有必需依赖的模组都存在且被正确编译时(不保证正确运行)”才加载本模组（`:11`）；dll 取自 `worldbox_Data/StreamingAssets/mods/NML/CompiledMods`，也可直接引用依赖项目 `.csproj`（`:24-26`）。可选依赖存在且正确编译时，编译器定义宏 `{大写作者名}_{大写模组名}`（非字母数字→`_`，示例 `INMNY_EXAMPLE_MOD`），用 `#if` 条件调用，IDE 需手动加 `<DefineConstants>`（`:47-55,73-78`）。
- **设计洞察**：`[归纳]` 用“编译期符号”而非运行时反射探测可选依赖，调用点静态安全、可被编译器剔除；同时暴露局限：IDE 需手工同步宏，依赖只保证编译不保证运行语义。
- **可迁移模式**：`mod.json { id: "author.name", deps: [...], optionalDeps: [...] }`；构建脚本为每个存在的可选依赖注入 `AUTHOR_NAME=1` 预处理宏；加载器按依赖拓扑排序加载，缺失必需依赖则跳过并给出原因。
- **适用边界与代价**：运行期无法判断可选依赖的版本兼容性；宏名由作者/模组名派生，改名即破坏兼容；编译成功≠运行正确（`:11`），需运行时容错。
- **对自研落点**：Must。插件清单支持 `dependsOn`/`optionalDependsOn`，提供编译期/加载期两套“存在性”判定；可选依赖调用必须走能力探测或版本约束。

### 精华 7：配置系统——`default_config.json` 落盘合并 + 延迟提交 + 类型化控件

- **机制**：非 BasicMod 模组需实现 `IConfigurable` 并通过 `GetConfig` 提供 `ModConfig`；BasicMod 只需在模组目录放 `default_config.json`（`Mod制作教程5-模组配置.md:7-10`）。`default_config.json` 提供默认值，加载后写入玩家长期数据；新增项自动加入玩家长期数据（`:12-13`）。解析为 `Dictionary<string, List<ModConfigItem>>`：键为 `groupId`，列表顺序即界面从上到下（`:19`）。`ModConfigItem` 字段：`Id`、`Type`（`SWITCH|SLIDER|TEXT`）、`IconPath`（`Resources.Load`，根目录起）、`TextVal`/`FloatVal`/`BoolVal`、`MinFloatVal`（默认 0）、`MaxFloatVal`（默认 1）、`Callback`（`Type:Method` 形式，`:23-31,40`）。窗口修改在关闭后统一应用（`:59`）。取值示例 `GetConfig()["Default"]["WhatToSay"].GetValue() as string`（`Mod进阶教程6-模组依赖.md:63`）。
- **设计洞察**：`[归纳]` “默认 JSON → 合并进玩家持久字典”是一种天然的配置迁移机制：老版本玩家无新键时补默认值，模组升级无需写迁移脚本；关闭后统一应用避免回调风暴/半提交状态。
- **可迁移模式**：`configSchema: { groupId: [ConfigItem] }`；`playerConfig = deepMerge(defaults, saved)`；UI 编辑草稿副本，确认关闭时 `apply(draft)` 并触发有变化的 `Callback`。
- **适用边界与代价**：回调签名文档自相矛盾（文本称静态 `:33`，示例为实例方法 `:51`）；只有 SWITCH/SLIDER/TEXT 三种控件，无枚举下拉/颜色/按键绑定；只把默认值合并进“玩家长期数据”，不同存档是否共享未说明。
- **对自研落点**：Should。默认配置合并进玩家 profile（全局设置）或存档二选一并明示；回调支持按值类型绑定并做异常隔离；新增控件类型（选择/键位）时保持向后兼容。

### 精华 8：资源约定式自动加载与元数据继承覆盖（`.meta` > `sprites.json`）

- **机制**：NML 自动加载 `GameResources` 文件夹下所有资源，取消 `GameResourcesReplace` 加载，不自动加载 `.` 开头的文件/文件夹（`Mod制作教程6-资源加载.md:3-5`）。类型映射：`.png/.jpg/.jpeg` → `Sprite`（支持 `.meta` 与 `sprites.json`，`.meta` 优先，推荐 UnityEditor 生成，`:9,17-21`）；`.ab` → `AssetBundle`（`:10`）；其余非 `.meta`/`sprites.json` 文件 → `TextAsset`（`:11`）。`sprites.json` 源自 NCMS，解析为 `NCMSSpritesSettings`（`utils/SpriteLoadUtils.cs`），作用于同目录及子目录图片并覆盖上级配置（`:27-31`）；`Default` 全局默认、`Specific[]` 按 `Path`（相对 `sprites.json`）命中；参数 `PixelsPerUnit`（默认 1）、`PivotX/PivotY`（默认 0.5,0.5）、`RectX/RectY`（默认 0,0）（`:35-66`）；目录示例见 `:68-82`。
- **设计洞察**：`[归纳]` 约定大于配置：Mod 作者把文件丢进目录即可用；元数据按目录树继承（子目录覆盖父目录），一份 `sprites.json` 管一片目录；旧 NCMS 格式平滑兼容并与新 `.meta` 共存，优先级明确。
- **可迁移模式**：`Scanner { root: "GameResources", ignoreDotfiles: true }`；`meta = nearest sprites.json (Specific[path] else Default)`，若同名 `.meta` 存在则覆盖；未识别扩展名降级为 `TextAsset` 以便脚本/数据表读取。
- **适用边界与代价**：wiki 未说明扫描顺序、重名资源/跨模组同名冲突如何裁决、`.ab` 加载后如何绑定；隐藏文件规则会误伤有意保留的点文件；`.meta` 依赖 Unity 工具链。
- **对自研落点**：Should。资源目录 + 元数据就近继承是低成本高收益的 Mod 资源方案；自研引擎应在加载清单中记录“来源目录 + 覆盖优先级”，避免跨 Mod 同名歧义。

### 精华 9：有限热重载（`IReloadable` + `[Hotfixable]`）与它的三个硬边界

- **机制**：主类实现 `IReloadable`，在 `Reload` 实现重载逻辑，为需热更/添加的函数加 `Hotfixable` 特性，然后在模组列表点重载按钮（`Mod进阶教程8-模组重载.md:12-16`）。限制：只能修改函数内部代码、不可修改函数定义；添加函数为实验性（`:7-8`）。警告：`Reload` 勿重复 `Dictionary::Add`，尽量覆写（`:20`）；`AssetLibrary<T>::Add` 覆写并非完全安全，尤其 `ActorAsset`——`Actor` 直接引用 `ActorAsset` 实例，覆写不会更新 `Actor` 引用，必须手改引用或只改 `ActorAsset` 字段（`:21`）；`Hotfixable` 可在运行时增删，匿名函数亦可热更但同样需该特性（`:22-23`）。
- **设计洞察**：`[归纳]` 把热更新做成“显式声明 + 方法粒度”而非全量重启：作者必须自己标 `Hotfixable`，且文档坦白覆写引用的陷阱——这提示热重载的难点不在换代码而在“对象图引用一致性”。
- **可迁移模式**：`Reloadable { reload() }`；`@hotfixable` 方法级注解或白名单表；`Reload` 约定幂等（upsert 而非 append）；对资产更新一律“原地改字段”，或让实例通过 `assetId` 查表而非直引对象。
- **适用边界与代价**：不支持新增函数/改签名（实验性）；匿名函数需特性；依赖运行时方法体替换技术；对带状态的静态字段、事件订阅、引用旧原型对象者易出隐蔽 bug。
- **对自研落点**：Nice。若做脚本层 Mod（Lua/C# Roslyn），可“重载脚本单元 + 原地更新资产字段 + upsert 注册表”；把“不能加函数/不能改签名”写进开发文档并用工具校验。

### 精华 10：`ItemAsset` 反面教材——一个类型服务五个库导致字段冗余与语义不一致

- **机制**：`ItemAsset` 被 `ItemAccessoryMaterialLibrary`（饰品材料）、`ItemArmorMaterialLibrary`（防具材料）、`ItemLibrary`（物品）、`ItemModifierLibrary`（装备词条）、`ItemWeaponMaterialLibrary`（武器材料）同时使用（`Mod制作教程7-装备.md:5-6`）；作者评价“看似巧妙，实际上导致了大量的语义不一致和字段冗余”（`:8`）。跨五库真正有用的字段只有 `id` 与 `base_stats`（`:19`）。属性公式：完整装备属性 = 装备自身 `base_stats` + 材料 `base_stats` + 所有词条 `base_stats`（`:25`）；`Actor` 有效属性加成 = 其各种装备与词条的 `base_stats` 之和（`:23`）。不想逐库解释的读者直接看 `ItemAssetCreator`，其参数即各库有效字段（`:12-13`）。
- **设计洞察**：`[归纳]` 用统一类型复用能快速堆功能，但字段语义随库变化且没有类型约束，导致“哪些字段有效”只能靠源码/构造器参数反推；同时属性系统采用“读取时求和”的派生模型，天然支持装备/材料/词条组合。
- **可迁移模式**：反面：不要 `struct ItemAsset { /* 所有库的字段并集 */ }`；正面：拆 `MaterialDef{ stats }` / `ItemDef{ base, material, modifiers[] }` / `ModifierDef{ stats }`，并提供一个组合器 `computeStats(item, material, modifiers) -> stats = sum(...)`。
- **适用边界与代价**：拆分后需要更多资产库与引用关系；属性求和规则若涉及乘区/百分比，需要明确顺序（wiki 只给加法）。
- **对自研落点**：Must（避坑）。装备/词条/材料分表建模；提供 `ItemAssetCreator` 式工厂把“有效字段”显式化并文档化；属性合成用可测试的纯函数。

### 精华 11：发布链路——隐藏手势触发上传、创意工坊 `FileId`、身份分级

- **机制**：运行正常后在模组列表连续点击模组图标**恰好 8 次**（每次点击间隔不高于 1 秒），等待 3 秒弹出上传窗口；上传新模组上栏留空，编辑已上传模组填创意工坊 URL 中的 `FileId`，下栏更新日志选填；新模组需验证身份：拥有 Discord 的 Modder role 或已加入 GitHub 组织 `WorldBoxOpenMods`；若 Discord 客户端在运行且有 role 大概免验证；仍要上传可点最右侧按钮跳过验证，但模组被归类为 `Unverified Mod`（`Mod制作教程N-上传.md:5-25`）。
- **设计洞察**：`[归纳]` 把分发做进游戏内模组管理器（直连创意工坊），并用隐藏手势降低误触；同时用外部身份（Discord/GitHub）区分可信/未验证来源，是一种轻量信任分级。
- **可迁移模式**：`ModManager UI → (easter-egg gesture) → UploadDialog{ fileId?, changelog? }`；`publisher trust level: verified | unverified`；服务端记录 `FileId ↔ modId` 映射。
- **适用边界与代价**：依赖 Steam 创意工坊与 Discord/GitHub OAuth 等外部平台；隐藏手势可发现性差（仅作者口口相传）；信任分级仅分类显示，未说明安全审核（wiki 未提代码审计/权限隔离）。
- **对自研落点**：Nice。若做创意工坊/Mod 平台，内置上传 + 来源标记（verified/unverified）可借鉴；但需补充签名校验与沙箱评估（wiki 无）。

### 精华 12：NCMS 兼容与“把旧生态当兼容层”的迁移策略

- **机制**：NML 同时支持 native `IMod`、BepInEx 插件、NCMS 模组三种格式（`Home(English).md:9-16`）；“直接继续按照 NCMS 的来写，反正 NML 也支持加载，只是用不了新特性罢了”；并称该前提在下一次游戏大版本更新后大抵消失（`Mod进阶教程9-NCMS与NML通用mod.md:7-9`）。双兼容通用解法：NCMS 仅加载 `Code` 文件夹下的文件为代码，把 NML 额外代码放在该范围之外（`:13`）。暴力解法：不兼容 NCMS（`:16`）。
- **设计洞察**：`[归纳]` 新加载器在旧生态仍占主流时先做“可加载旧格式”的兼容层，换取作者不流失、逐步迁移；兼容层生命周期被明确预期为有限（随游戏大版本结束），避免永久维护两套 API。
- **可迁移模式**：`ModLoader.detectFormat(folder) -> { NativeIMod | BepInExPlugin | LegacyNCMS }`；旧格式走降级适配器，不暴露新 API；新能力仅 native 格式可用。
- **适用边界与代价**：兼容层限制旧 Mod 无法使用 Listener/配置/热重载等新特性；目录布局耦合（`Code` 文件夹）是脆弱的兼容手段；维护两套加载路径增加测试面。
- **对自研落点**：Nice/Should。若自研引擎替代旧插件系统，先兼容旧清单格式跑通存量内容，再以新接口引导迁移；兼容层设退出条件（如首个大版本）。
