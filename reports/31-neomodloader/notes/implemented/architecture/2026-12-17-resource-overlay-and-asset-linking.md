# Agent Note: 资源覆盖树与按类型分派的资产链接

Status: implemented

## Problem

WorldBox 的地图贴图、图标、音效、窗口与大量玩法原型（`ActorAsset`、`ArchitectureAsset`、`SubspeciesTrait`、`KingdomAsset` 等）都从宿主 `Resources` 与 `AssetManager` 各库按字符串路径或 ID 读取。mod 需要替换既有 UI 贴图、添加新的精灵图、播放新音效，并新增成体系的原型资产，但不允许改游戏安装目录里的文件。若每个 mod 各自改文件或各自发明加载方式，资源会互相覆盖且无法在运行期统一生效；若只提供"预制体克隆"，则无法让新增原型进入宿主的 ID 查找与联动逻辑。需要一个集中的覆盖层，把"文件系统里的 mod 内容"映射为"宿主通过 `Resources.Load/LoadAll` 与 `AssetManager` 看到的内容"。

## Decision

资源覆盖由 `ResourcesPatch` 在启动时建立一棵 `ResourceTree`，并以 Harmony 补丁挂接 `UnityEngine.Resources.Load(string, Type)` 与 `Resources.LoadAll(string, Type)`（`utils/ResourcesPatch.cs:41-245`）。`Initialize()` 先初始化 `CustomAudioManager`，再把 `SpriteAtlasUI` 中的所有精灵以 `ui/special/{name}` 加入树，并反射调用 `InternalResourcesGetter` 内所有返回 `Sprite` 的无参方法预载 NML 内嵌图标（`utils/ResourcesPatch.cs:41-62`）。

mod 资源来自两个目录：`GameResources`（编辑器下 `Resources`）与 NCMS 兼容的 `GameResourcesReplace`（`constants/Paths.cs:118-123`、`services/ModCompileLoadService.cs:420-424`）。`ResourcesPatch.LoadResourceFromFolder` 递归枚举文件，经 `ResourceTree.AddFromFile` 分派：`.meta` 与 `sprites.json` 跳过；`.wav` 进入 `CustomAudioManager.AudioWavLibrary`（同名 `.json` 可提供 `WavContainer`，缺省 `Stereo3D`、音量 50）；`.asset` 与 `.trait` 只登记绝对路径给 `AssetLinker`；其余扩展名在 `LoadResourceFile` 中按扩展名判为图片（`png/jpg/jpeg` → `SpriteLoadUtils.LoadSprites`）或文本（`TextAsset`）（`utils/ResourcesPatch.cs:75-106`、`336-383`）。

图片加载由 `SpriteLoadUtils.LoadSprites` 处理三条分支：同目录 `.meta` 的 Unity `TextureImporter.spriteSheet`（YamlDotNet 解析，按 `rect/pivot/border` 切多张精灵）；否则沿目录向上找 `sprites.json`（`NCMSSpritesSettings`，含 `Alias/Border*/Pivot*/PixelsPerUnit/Rect*`）；否则整图生成单个 `Sprite`（`utils/SpriteLoadUtils.cs:68-111`、`113-175`、`186-266`）。`Resources.Load` 的 Prefix 归一化含 `..` 的路径（`utils/ResourcesPatch.cs:206-229`），Postfix 先查树、命中且类型匹配时返回 mod 对象（`utils/ResourcesPatch.cs:231-245`）；`Resources.LoadAll` 的 Postfix 把子树内同类型对象追加到宿主结果，并以 `name` 去重、宿主同名对象被替换前先移除（`utils/ResourcesPatch.cs:182-204`）。

`AssetBundle` 由 `LoadAssetBundlesFromFolder` 按平台子目录（`win/linux/osx/android|and/ios`）加载（`utils/ResourcesPatch.cs:126-155`）；`WrappedAssetBundle` 维护路径树 `AssetNode{children, resources_full_names}` 支持按前缀路径加载对象，`AssetBundleUtils.LoadFromFolder` 跳过 `.manifest` 文件（`utils/AssetBundleUtils.cs:10-48`、`112-194`、`250-273`）。

资产侧由 `AssetLinker` 负责：`AddAssets` 先反序列化登记的 `.asset/.trait`（`SerializableAsset.ToAsset`，类型名为扩展名并拼 `", Assembly-CSharp, Version=0.0.0.0, Culture=neutral, PublicKeyToken=null"`），再 `AddToLibrary`（遍历 `AssetManager._instance._list` 按库字段 `t` 的 `FieldType` 匹配并反射调用 `add`），最后 `LinkAssets`（`utils/AssetLinker.cs:20-131`）。`LinkAsset` 以运行时类型名反射查找静态方法 `Link{TypeName}`，找不到再查 `CustomLinkers`；已有链接器覆盖 Actor、Architecture、Phenotype、Equipment、ItemMod、Augmentation、SubspeciesTrait、BaseTrait、ActorTrait、ClanTrait、CultureTrait、Kingdom、Building、Biome、Spell、Status、Hotkey、WorldBehaviour 等（`utils/AssetLinker.cs:91-115`、`133-714`）。

动态资产库用 `AssetExtension.ForEach<TAsset, TLibrary>` 扩展：先遍历当前 `pLibrary.list`，再以 Harmony Postfix 挂接 `AssetLibrary<TAsset>.add`，之后新加入库的资产继续触发回调（`general/game/extensions/AssetExtension.cs:18-64`）。mod 侧声明式入口是 `ModAssetFeature<TAsset>`（`Init` 成功后按 `AssetLibrary<TAsset>` 类型找到库并 `add`，`api/features/ModAssetFeature.cs:5-27`）与 `ModGodPowerButtonFeature`/`ModWindowButtonFeature`。

资源加载与加载管线的衔接点为 `TryLoadModResources` 与 `Linker.AddAssets()`（`services/ModCompileLoadService.cs:404-426`、`WorldBoxMod.cs:135-164`）；热重载时 `ReloadResources` 重建资源后再次 `AddAssets`（`services/ModReloadService.cs:59-69`）。加载管线本身见 [runtime-mod-pipeline-and-enable-plan](../architecture/2026-12-17-runtime-mod-pipeline-and-enable-plan.md)。

## Alternatives considered

- **给宿主提供公开的 Mod API，让 mod 走 `AssetManager.add` 等接口而非覆盖 `Resources`** — 最强论据是接口稳定、无需碰 Unity 静态方法与私有字段，宿主更新时不易碎。被否的原因是宿主是闭源商业游戏，不提供任何公开 API；NML 只能通过公共化程序集与运行时补丁接触内部成员。让所有资源访问统一收口到 `Resources.Load` 是最小侵入面——宿主自身与第三方 mod 的大量代码都走同一个 Unity API。
- **要求 mod 预打包 AssetBundle，并只通过 AssetBundle 提供资源** — 最强论据是 AssetBundle 是 Unity 官方格式，加载路径与平台差异由引擎处理，不必解析 `.meta`/`sprites.json`。被否的原因是 AssetBundle 需要 Unity 编辑器打包、对脚本级作者门槛高，且无法覆盖"路径级替换宿主原有 `Resources` 条目"这一最常见需求；NML 选择保留 AssetBundle 作为可选通道，同时支持直接放图片/文本按相对路径覆盖。
- **为每类资产手写 `if/else` 注册流程** — 最强论据是显式、可读、编译期可查。被否的原因是宿主资产类型有二十余种且引用关系各不相同（ID 解析、派生资产克隆、随机池、快捷位），逐一硬编码会让 `AssetLinker` 变成巨型分支；以 `Link{TypeName}` 反射分派加上 `CustomLinkers`，既覆盖已知类型又允许 mod 扩展未知类型。

## Consequences

- **收益**：mod 可以用"放文件"的方式替换贴图、文本与音效，并新增完整原型资产；NML 自身的 UI 图标也走同一覆盖机制；`.gitignore`/忽略目录规则同样作用于资源收集之外的上传与源码收集（`utils/GitIgnoreUtils.cs`）。
- **代价与已知上限**：覆盖依赖宿主所有资源访问都经过 `Resources.Load/LoadAll`；若宿主改用 `Resources.LoadAsync`、直接持有 `Texture2D` 引用或使用 `SpriteAtlas` 绑定，覆盖不会生效（`SpriteAtlasUI` 仅在启动时被读取加入树，没有对图集查询打补丁）。树以路径字符串为键，大小写与分隔符依赖统一小写与 `/` 归一化，路径命名冲突时后加载者覆盖前者。缺失 `.meta` 时整图 `Sprite` 的 `pixelsPerUnit=1` 与 pivot `(0.5,0.5)` 可能与宿主 UI 预期不一致（`utils/SpriteLoadUtils.cs:177-184`）。`AssetExtension.ForEach` 为每个 `(TAsset, TLibrary)` 组合各挂一次 `AssetLibrary<T>.add` Postfix（Harmony ID 为 `"NeoModLoader.ForEach"`），不同泛型实例互不覆盖但增加了补丁面；`AssetLinker.LinkAsset` 用类型名拼方法名，重构类型名会静默退化为警告日志。重访信号：宿主 UI 或资源加载路径变化导致覆盖失效；或 mod 数量增加后 `Link{TypeName}` 反射分派成为加载热点。
