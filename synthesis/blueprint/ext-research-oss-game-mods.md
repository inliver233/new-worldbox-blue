# 扩展调研：成熟游戏的开源 Mod 生态（WorldBox / CDDA / DFHack / RimWorld / KeeperRL / Mindustry / Starsector / Songs of Syx / Stellaris / CK3）

> 调研日期：2026-12-17。范围：开源或可公开检索源码的游戏 Mod 与 Mod 框架，聚焦“内容如何组织、数据如何驱动、脚本/补丁/钩子如何挂接、天气/生物/地形/神力如何被 Mod 化、加载顺序/版本/校验/兼容/本地化/资产/治理如何运作”，最终落到《新世界盒》的 RON overlay + 数据 DSL + 受控钩子（无热编译）路线。
> 方法：① 浅克隆 4 个 ≤30 MB 的 WorldBox Mod 到 `repos/ext-mods/`（ModExample、ChineseName、PoliticalWorld、Cultivation-Way-Core）逐文件精读；② 在本地 `repos/18-cataclysm-dda`、`repos/35-dfhack`、`repos/07-keeperrl`、`repos/12-mindustry` 回读源码核对；③ 对 GitHub 上未克隆的 Mod/框架用 `raw.githubusercontent.com` 与 GitHub HTML 树页只读抓取（2026-12-17）；④ 抓取 RimWorld Wiki、DF Wiki、Bay 12 官方 modding guide、Songs of Syx 社区 modding 指南。所有 URL/日期/许可/版本/锚点见 `web_refs/ext-mods/SOURCES.md`（Sxx/Lxx 编号），原始抓取物在 `web_refs/ext-mods/raw/`。
> 证据口径：公开源码 > 官方文档 > 社区文档/第三方 Mod > 推断。推断处标 `[推断]`/`[归纳]`；社区文档处标 `[社区文档]`；闭源游戏内部机制只写“公开可见的接口/文件/报错”，不臆测内部实现。

---

## 0. 一句话结论与执行摘要

**结论：成熟 Mod 生态的共同骨架不是“脚本多强大”，而是“内容声明—补丁语义—加载顺序—校验报错—版本协商—存档归属”六件事全部有明确契约；脚本与代码补丁只是闭源宿主缺扩展点时的替代品。** WorldBox 生态（NML）在“插件宿主设施”上最全（事务启用、资源覆盖、本地化、热重载），但内容仍以 C# 代码为主、无版本范围、无法卸载；CDDA 与 KeeperRL 把“数据继承 + 显式补丁 + 多目录叠加”做到了教科书级；RimWorld 用 XPath 补丁 + `LoadFolders.xml` 解决了“多 Mod 改同一 Def”的冲突；Mindustry 用 `content/<type>/` 目录约定 + 严格引用报错 + `contentOrder` 把数据与脚本分开；Starsector/SoS/CK3/Stellaris 证明“版本目录 + 描述符文件 + 静态校验器”是商业游戏 Mod 生态的通用做法。

对《新世界盒》的直接结论（与既有裁决 C-04/D-09/I-01 一致，并补强）：

1. **把“补丁”做成闭集、可追踪来源的一等公民**（Replace/Merge/Append/Remove/Relative/When），并显式区分“整份替换”和“字段合并”，不要只靠“后加载同名覆盖”。CDDA 的 `extend/delete/relative`、KeeperRL 的 `inherit/append/modify append`、DF 的 `SELECT/CUT`、RimWorld 的 PatchOperation 是四种可对照范式。
2. **跨 Mod 条件补丁是一等需求**：CDDA 的 `mod_interactions/<mod_id>/` 与 RimWorld 的 `PatchOperationFindMod`、`LoadFolders.xml` 的 `IfModActive` 都说明“只在某 Mod 存在时生效的补丁”必须由加载器原生支持，而不是让作者写脚本猜。
3. **内容校验必须“加载期严格 + 未读字段审计 + 引用完整性 + 路径/文件名可定位”**（CDDA `report_unvisited`/`check_consistency`、Mindustry `No content found with name ...`、CK3 的 `ck3-tiger`、RimWorld 的 XML 校验经验）；同时保留“单个 Mod 失败不拖垮整局”的隔离与降级（KeeperRL 回退 vanilla、PoliticalWorld 事件回调逐订阅者 try/catch、ChineseName 逐个 Harmony 补丁失败即降级为原版命名）。
4. **版本协商至少四层**（游戏版本 / 宿主 API / 内容 schema / Mod 自身存档），并配“版本目录或版本字段”：RimWorld 的 `1.4/`、`LoadFolders.xml`，SoS 的 `V71/`、`_Info.txt` 的 `GAME_VERSION_MAJOR/MINOR`，KeeperRL 的 `version_info` 兼容 tag，Starsector 的 `gameVersion`，Mindustry 的 `minGameVersion`，CK3/Stellaris 的 `supported_version`——**没有一家只靠一个 `version` 字段**。WorldBox 的 NML 恰恰在这里是空白（依赖只有 UID，无版本范围），自研必须补。
5. **存档归属：Mod 状态要么进独立命名空间/旁路文件并带版本与迁移，要么进宿主 `custom_data` 但必须接受“时序不可靠、无迁移”的代价**。WorldBox 三个 Mod 分别走了三条路：ChineseName 写 `MapStats.custom_data`（键 `chinesename.rules.v1`，格式号不匹配即回退）、Cultivation-Way 写旁路 `cw_map.wbox/.wbax` 并在 `SmoothLoader` 的固定步骤插入读写、PoliticalWorld 提供 `Data/Migrations` 命名空间 API。这与既有裁决“存档段 20 `mod_data`”一致。
6. **内容数据的组织要“按类型分目录 + 文件名/ID 命名空间化 + 资产路径约定”**：Mindustry 的 `content/<ContentType 目录名>/<name>.hjson`、CDDA 的 `monsters/ monstergroups/ mapgen/ eoc/ dialogue/`、KeeperRL 的 `game_config/<表名>.txt`、RimWorld 的 `Defs/ Patches/ Languages/ Textures/`、SoS 的 `assets/init/<类别>/<ID>.txt`，都是“目录即类型、文件名即 ID 或可自由命名但 ID 在文件内声明”。对《新世界盒》建议采用 RON 的“目录=类型、文件内 `id` 必填且带命名空间 `mod_id:local`”，并允许作者自由拆文件（加载顺序不依赖文件名）。
7. **不把脚本/热编译作为内容扩展的主路径**：WorldBox 的 `IReloadable`+`[Hotfixable]` 只能改方法体、不能改签名；Cultivation-Way 的 `SaveVersionManager.convert_save_to_cur` 至今 `throw new NotImplementedException()`；ChineseName 的 `Tools/game.py` 需要拉起整个游戏跑 `.script` 测试。这些代价印证了既有 I-01 裁决：数据 DSL 优先、脚本只作 P3 可选沙箱、蓝图阶段不承诺热重载/卸载。

---

## 1. 调研对象、版本与证据强度

| 对象 | 形态/载体 | 版本/提交（2026-12-17） | 许可 | 本次取证方式 | 证据强度 |
|---|---|---|---|---|---|
| WorldBox + NeoModLoader 生态 | 闭源 Unity 游戏 + 开源加载器 + 社区 Mod | NML commit `b7f41407`；ChineseName v2.5.1（`0933726`）；PoliticalWorld 1.11.0/API 1.19.0（`7fa993b`）；Cultivation-Way-Core v1.1.5.6（`bde660d`）；ModExample（`000340d`）；AncientWarfare3.0 v1.2.7；PowerBox 1.5.1；WarBox 0.4.0；Diplomacy Overhaul 0.16.0 | 各 Mod 不同（MIT/GPL-3.0/未声明） | 4 个浅克隆逐文件精读 + GitHub 网页/raw 抓取 4 个 Mod + 既有 31/32/33 报告 | 强（Mod 侧源码）；宿主内部不可见 |
| Cataclysm: DDA | 开源 C++ 游戏 + 内置 Mod（48 个目录） | commit `45f787bc` | CC BY-SA 3.0 | 本地 `repos/18-cataclysm-dda` 源码 + `data/mods` | 强 |
| DFHack / 矮人要塞 raws | 开源插件框架 + 闭源游戏 raws | DFHack commit `1f5f5ba`；DF wiki v53.17 | Zlib 为主；DF wiki CC BY-SA | 本地 `repos/35-dfhack` + 官方/维基文档 | 强（框架/文档）；DF 内部机制靠文档 |
| RimWorld 开源框架 | Harmony / HugsLib / Vanilla Expanded Framework | Harmony 2.4；VEF `packageId=OskarPotocki.VanillaFactionsExpanded.Core`，supportedVersions 1.0–1.7 | MIT（Harmony、HugsLib、VEF 仓库） | GitHub raw + RimWorld Wiki | 强（框架源码/文档）；游戏本体闭源 |
| KeeperRL | 开源 C++ 游戏（付费数据不在仓库，`data_free` 在） | commit `95d2be4` | GPL-2.0 | 本地 `repos/07-keeperrl` 源码 + `data_free/game_config` | 强 |
| Mindustry | 开源 Java 游戏 | commit `19a0f40d` | GPL-3.0 | 本地 `repos/12-mindustry` 的 `mindustry/mod/*` | 强 |
| Starsector | 闭源 Java 游戏；开源 Mod/库 | LazyLib 3.1.0（`0.98.5a-RC9`）；Nexerelin 0.12.3d（`0.98.5a-RC10`） | MIT / 混合 | GitHub raw `mod_info.json` + 目录树 | 中强（Mod 文件结构）；加载器内部不可见 |
| Songs of Syx | 闭源 Java 游戏；社区 modding 指南 | 指南面向 V71；官方 `songsofsyx/documentation` 正文为空 | 社区仓库 MIT | GitHub raw 社区指南（S52）+ 官方仓库（S53） | 中（社区文档 `[社区文档]`） |
| Stellaris / CK3 | 闭源 Paradox 游戏；社区 Mod/模板 | CK3 RICE 1.8.0（`supported_version=\"1.20.*\"`）；Stellaris Planetary Diversity（`v4.6.*`） | 各 Mod 不同 | GitHub raw 描述符/事件/配置 + 目录树（Paradox 官方 wiki 被 JS 挑战拦截，未取正文） | 中强（Mod 文件与脚本实例） |

**未取到/限制**：① Paradox 官方 wiki 两个站点返回 “Client Challenge”，本次未引用其正文；② GitHub REST API 匿名配额在开工早期耗尽，仓库元数据改由 GitHub HTML 页面与 `raw.githubusercontent.com` 获取，故“星标数/提交历史”等只作参考不作论据；③ WorldBox 是闭源 Unity 游戏，NML 与各 Mod 只能证明“Mod 侧如何调用/如何失败”，不能证明宿主内部规则；④ 所有结论为静态阅读，未编译/未运行任何 Mod 或游戏。

---

## 2. WorldBox 开源 Mod 生态（NeoModLoader）

### 2.1 生态全貌：从官方模板到大型玩法重构

NeoModLoader（NML）是闭源 Unity 游戏 WorldBox 的社区加载器与工具链（已有 31 报告：清单发现→依赖求解→运行时 Roslyn 编译→资源/资产/本地化/UI 扩展→Workshop 分发→`[Hotfixable]` IL 热重载）。本次在其上挑了 8 个有代表性的 Mod/资源（4 个浅克隆 + 4 个网页取证），覆盖“官方示例—框架/SDK—数据包型—大型玩法重构—神力扩展—内容扩展—外交扩展—知识库”八种形态：

| Mod/资源 | 规模/形态 | 内容组织要点 | 数据/脚本混合方式 | 对《新世界盒》的价值 |
|---|---|---|---|---|
| `WorldBoxOpenMods/ModExample`（L01） | 240 KB，官方示例 | `content/*.cs` 注册内容、`content/handlers/` 事件处理器、`Locales/{en,cz}.json`+`*.csv`、`GameResources/` 贴图、`default_config.json`、`ui/` 窗口 | 纯 C#（NML 模板） | 展示 NML 约定：`BasicMod<T>`、Listener/Handler、配置 schema、物品/特质/神力/名称生成器/UI 各一例 |
| `WorldBoxOpenMods/ChineseName`（L02） | 9.6 MB，670 文件，v2.5.1 | `Source/`（C# 命名引擎）+ `Content/*.naming.json` 数据包 + `Examples/Packages/*.naming.json` + `ChineseNamePackages/` 词库 + `Addons/` 3 个子 Mod + `Tests/game/*.script` + `Tools/game.py` | C# 引擎 + JSON 数据包（含 `format`、`requires`、`ruleEdits` 补丁、`priority`、`supplemental`） | **本次看到的最接近“RON overlay + 数据 DSL”的 WorldBox 实践**：命名包格式、条件表达式、补丁、依赖版本、包迁移、按世界启用 |
| `Lous12/PoliticalWorld`（L03） | 9.3 MB，205 文件，Mod 1.11.0 / API 1.19.0 | `src/PoliticalWorld/API/*`（9 个 partial 文件）+ `Core/`、`Politics/`、`International/`、`Map/` + `examples/01…09` + `docs/en/*.md` | C# 框架 + 公开 Addon SDK（注册表、事件总线、命名空间数据、迁移、能力自检、诊断） | **框架治理样本**：AddonDefinition/RequiredCapabilities、校验码 `PW1xx`、事件分发异常隔离与递归深度上限、`WorldQuery` 上限、`GetWorldSessionId` 失效缓存 |
| `inmny/Cultivation-Way-Core`（L04） | 14 MB，v1.1.5.6 | `Code/`（Implementation 内容、Library 库、HarmonySpace 补丁、Save 旁路存档、AI 任务、UI 窗口）+ `GameResources/actors/races/<种族>/<单位>/sprites.json` + `Locales/*.json/*.csv` + `GameResources/cw_words_libraries/` | C# 为主，数据以 C# 库类/常量/词库文本承载；存档旁路 `cw_map.wbox` | 展示大型内容 Mod 的资产布局、精灵帧 `sprites.json`（Pivot/Rect）、`SmoothLoader` 步骤插入、`[Hotfixable]` 重载、能量网格层与子 Mod 基类 `CW_Addon<T>` |
| `monpai-lover/AncientWarfare3.0`（S01） | v1.2.7，2026-08 仍更新 | `Code/{content,core,ai,api,compat,patch,ui,utils}` + `ABPackages/`、`EmbededResources/`、`GameResources/`、`Locales/`；`Code/api/commands`、`Code/api/multiplayer` | C# + 资源包（内置字体 AssetBundle、中文词库并入）；`IncompatibleWith` 声明与中文名 Mod 冲突 | 大型文明 Mod 的“内容类注册 + 双文明档案 + 兼容/冲突声明 + 性能热点文档（`NON_RTS_PATH_PERFORMANCE_HOTSPOTS.md`）” |
| `WorldBoxOpenMods/PowerBox`（S02） | v1.5.1，`targetGameBuild: 719` | `Code/Features/{GodPowers,Buttons,Kingdoms,NameGenerators,Prefabs,Windows,…}`、`Code/Scheduling/`、`Locales/` 10 种语言 | C#；神力用 NML `ModAssetFeature<GodPower>`；自研 `Scheduler` | 神力注册范式（`GodPower{id,name,force_map_mode,select_button_action,click_special_action}`）；以及“墙钟时间片调度”作为反例 |
| `Erex147/WarBox`（S03） | v0.4.0，MIT | `Code/{Content,Behaviour,UI}`、`GameResources/`、`Locales/`、`default_config.json`、`mod.json` | C# | 中型内容 Mod 的最小完整骨架（含 `.github/workflows`） |
| `Lapis0x0/worldbox-diplomacy-overhaul`（S04） | v0.16.0，`targetGameBuild: 719` | `Code/{Borders,Core,Diplomacy,Economy,Government,Military,Perf,Powers,Situations,UI}`、`docs/`、`packages/performance-overhaul`、`default_config.json` | C#；`mod.json` 显式 `UsePublicizedAssembly: true` | 外交/经济/军事系统 Mod 的分层；公开化程序集依赖被显式声明 |
| `peigu666/worldbox-distillation`（S05，本地只读参照） | v1.0.2 | `原包/精选包/{api,environment,templates,tools}`、`third_party_api_extractor` | JSON/JSONL 知识包 + 模板工程 | 以“版本指纹（WorldBox 0.51.2 build 719 / NML 1.2.0.1 / Harmony 2.9.0.0、187 程序集 SHA-256）”约束 API 检索；与本次调研的“版本四层”相互印证 |

**生态观察**：① 中型 Mod 普遍采用 `mod.json + Code/ + GameResources/ + Locales/ + default_config.json` 的最小骨架（S03/S04/S02）；② 大型 Mod 会把内容拆成“Implementation/Library/Content 类”与“HarmonySpace/Patch 目录”，并额外维护 `docs/` 或性能说明；③ 中文社区贡献了多个 10+ 星项目（ChineseName、Cultivation-Way-Core、AncientWarfare、Diplomacy Overhaul），且普遍需要“中文本地化 + 中文命名 + 中文字体”；④ 兼容冲突通过 `mod.json` 的 `IncompatibleWith` 静态声明（AW3 声明与 `一米_中文名` 不兼容；ModExample 把 `一米.中文名` 列为 `OptionalDependencies`），而不是靠运行时探测。

### 2.2 清单（`mod.json`）字段与 NML 约定

各 Mod 的清单字段并不统一，NML 解析的是“大小写不敏感或别名”的一组键（由 31 报告与样例归纳）：

| 字段 | 出现样例 | 语义 | 自研对应 |
|---|---|---|---|
| `name` / `author` / `version` / `description` / `iconPath` | ModExample、CW、WarBox、PowerBox | 展示元数据 | `mod.ron` 的 `name/author/version/description/icon` |
| `GUID`（或 UID） | ChineseName `\"GUID\": \"ChineseName\"`；AW3 `\"GUID\": \"ANCIENTWARFARE3\"`；WarBox `Erex147WarBox`；Diplomacy `lapis0x0_diplomacy_overhaul` | 稳定 ID（依赖用它匹配） | `id`（强制反向域名/`author.mod` 风格，加载期校验 `[a-z0-9_.-]`） |
| `targetGameBuild` | CW `558`；PowerBox/Diplomacy `719`；PoliticalWorld 示例 `719` | 目标游戏 build；31 报告已证实 NML **未校验**该字段 | `game_version`（SemVer 范围）+ 计划期校验 |
| `UsePublicizedAssembly` | Diplomacy Overhaul `true` | 是否使用被 publicize 的宿主程序集（访问私有成员） | **自研禁止**：不提供私有反射面，改用 `wb_api` |
| `Dependencies` / `OptionalDependencies` / `IncompatibleWith` | ModExample：`OptionalDependencies: [\"一米.中文名\"]`；AW3 `IncompatibleWith: [\"一米_中文名\"]`；PoliticalWorld addon：`Dependencies: [\"Lous12.PoliticalWorld\"]` | 必需/可选/互斥；可选依赖在编译期生成宏 `INMNY_EXAMPLE_MOD`（`w06-modloader-wiki/Mod进阶教程6-模组依赖.md:47-55`） | `depends: [{id, version_range}]`、`optional_depends`、`incompatible_with`；**带版本范围** |
| `RepoUrl` | AW3、WarBox | 源码地址 | `homepage/source_url`（可选） |
| `minGameVersion` 类字段 | 本次未在 WorldBox 清单中见到（Mindustry 有） | — | 并入 `game_version` 范围 |

**要点**：NML 依赖项只写“作者.模组名”字符串，没有版本范围、没有 `loadBefore/loadAfter`；`targetGameBuild` 只是展示字段。这是既有 31 报告指出的“版本治理空白”，本次在 4 个克隆里再次确认：清单里不存在任何版本范围语法。自研 `mod.ron` 必须从第一天补齐（见 §8.3）。

### 2.3 内容打包格式：代码即内容，资产靠路径约定

WorldBox 没有“数据文件定义内容”的通用机制，内容几乎全部由 C# 在 `OnModLoad()` 里创建或克隆宿主 `AssetLibrary<T>`。本次看到的四种写法：

1. **克隆 + 改字段**（最常见）。Cultivation-Way `Code/Implementation/Actors.cs:13-60`：`AssetManager.actor_library.clone(Content_Constants.wu_id, SA.unit_human)` 得到 `ActorAsset`，再设置 `base_stats[CW_S.soul]`、`nameLocale`、`race`、`icon`、`color`、`body_separate_part_head`、`heads`、`useSkinColors`，随后 `AssetManager.actor_library.addColorSet(...)`、`loadShadow(asset)`、`FormatButtons.add_actor_button(asset.id, ButtonContainerType.RACE)`；婴儿资产用 `clone(id.Replace(\"unit\", \"baby\"), id)` 派生并设 `growIntoID`、`animation_idle`、`traits`。地形改造同理：`Code/Implementation/Terraforms.cs:5-14` 用 `AssetManager.terraform.clone(\"cw_fall_mountain\", \"meteorite\")` 复制陨石地形改造并改 `damage/shake/explode_and_set_random_fire/applyForce`。**代价**：字段名/枚举/资产库布局全部是宿主私有契约，版本升级即断。
2. **工厂 + 参数对象**。ModExample `content/ExampleItems.cs:26-115`：`ItemAssetCreator.CreateAndAddModifier(id, mod_type, mod_rank, translation_key, pools, rarity, equipment_value, quality, base_stats, …)`、`CreateWeaponMaterial(...)`、`CreateRangeWeapon(id, projectile, base_stats, materials, item_modifiers, name_class, name_templates, tech_needed, …)`，再用 `AssetManager.items_modifiers.clone(\"example_item_modifier2\", example_item_modifier.id)` 派生等级 2；词条/材质/装备通过 `pools`、`rarity`、`equipment_value`、`tech_needed` 等参数表达关联。**可迁移点**：把“内容创建”表达为带强类型参数的工厂调用，等价于 RON 里的 `CreatureDef{ base: \"human\", stats: {...}, grow_into: ... }`。
3. **声明式 Feature 类**。PowerBox `Code/Features/GodPowers/AllianceCreationPower.cs:7-20`：继承 NML 的 `ModAssetFeature<GodPower>`，在 `InitObject()` 里返回 `new GodPower{ id=\"powerbox_create_alliance\", name=…, force_map_mode=MetaType.Kingdom, select_button_action=…, click_special_action=… }`。**可迁移点**：NML 已有“特征（Feature）+ 资产（Asset）”的两段式注册，对应自研的 `Registry` + `AssetDef`；但它的行为仍写在 C# 委托里。
4. **库类 + 静态 `Add`**。Cultivation-Way `Code/Implementation/Elements.cs:9-27` 继承 `ExtendedLibrary<ElementAsset, Elements>`，构造函数里逐条 `Add(new ElementAsset(\"cw_water\", 100, 0, …))`；`Code/Library/CW_SpellLibrary.cs`、`CW_GodPowers.cs` 同构。**可迁移点**：用“库类 + 构造期注册”替代散落调用，便于统一校验与 UI 枚举；但仍然是代码而非数据。

**资产与本地化约定**（WorldBox 生态的“事实标准”）：
- 贴图放在 `GameResources/` 下按宿主资源路径镜像：如 ModExample 的 `GameResources/actors/races/items/w_example_range_item_example_item_material.png`、`GameResources/ui/icons/items/icon_…png`；Cultivation-Way 的 `GameResources/actors/races/Wu/unit_male_1/{walk_0.png, walk_0_head.png, walk_0_item.png, swim_0.png, …}`，同目录 `sprites.json:1-20` 为每帧声明 `Path/PivotX/PivotY/RectX/RectY`（例：`walk_0_head.png` → `PivotX=4, RectX=0, RectY=-2, PivotY=6`），说明**帧锚点与绘制偏移是逐帧数据**而非统一常量；另有 `GameResources/effects/<effect>/`、`GameResources/cw_words_libraries/<category>/*.txt`（每行一词，如 `fox_yao_postfix.txt` 首行 `狐`）。
- 本地化放在 `Locales/`：`<lang>.json`（键值对，如 ChineseName `Locales/onomastics.csv` 的键 `onomastics_clone_last_subname` → `词组复制器`；CW `Locales/cz.json` 中 `cw_water_element: 水`、`cw_fire_element: 火`、`cw_wood_element: 木`、`cw_iron_element: 金`、`cw_ground_element: 土`），也支持 `*.csv`（CW `Locales/common.csv:1-2` 首行 `key,cz,en,ru`，值里含 `$main_blood_name$` 变量占位）。**注意**：NML 的 `cz` 表示简体中文、`ch` 表示繁体中文（`w06-modloader-wiki/Mod制作教程3-语言文件.md`），并非标准 BCP-47；自研应改用 `zh-Hans/zh-Hant/en/...` 并做缺失回退。
- 配置放在 `default_config.json`：如 CW `default_config.json:1-12` 定义 `worldlaw_energy_grid` 下 `Id/Type(INT_SLIDER)/IconPath/IntVal/MinIntVal/MaxIntVal`；ModExample 的 `default_config.json` 同构。这是 31 报告所述“默认配置即 schema、用户配置只存值”的实例。
- 内容命名空间：Cultivation-Way 用 `Constants.Core.mod_prefix` 给所有自定义元素/种族/法术加前缀（`cw_water`、`cw_fire`）；ChineseName 用 `Ids.Qualified` 强制 `namespace:local`（`Source/Naming/Contracts.cs:300-308`：`\\A[a-z][a-z0-9_.-]{0,63}\\z`，`Qualified` 必须恰好两段）；PoliticalWorld 用 `IsSafeAddonId` + `IsOwnedContentId` 拒绝“别人拥有的内容 ID”（`PoliticalWorldAPI.cs:493-522`；`docs/en/common-mistakes.md`）。

### 2.4 数据驱动的苗头：三个可对照的“数据包/框架”样本

#### 2.4.1 ChineseName：命名包的格式、补丁、依赖与按世界启用

ChineseName 是本次最完整的“数据包”样本。其 `NamingPack` 模型（`Source/Naming/Configuration.cs:9-32`）字段为：`Format`（常量 `CurrentFormat = 1`）、`Id`（必须 `Qualified`）、`Version`（≥1）、`Priority`、`Supplemental`、`Requires: Dictionary<string,int>`（**依赖包 ID → 最低版本**）、`RuleEdits`、`Pools`、`LanguageBases`、`CultureBases`、`PoolRenames`、`PartRenames`、`Credits` 等。一个真实数据包 `Content/NamingPacks/place-history.naming.json:1-30` 的开头是：

```json
{
  "format": 1,
  "id": "chinesename:place-history",
  "label": "沿革地名",
  "credits": ["中文名项目 · 命名排列整理"],
  "useAsLanguageDefault": true,
  "requires": { "chinesename:classic": 1 },
  "arrangements": {
    "worldbox:city": [
      { "id": "from-settlers",
        "expression": { "children": [ { "field": "source-city", "test": "Present" } ] },
        "cards": { "enabled": true, "template": "0|0:新" } },
      { "id": "from-region",
        "expression": { "children": [ { "field": "region-name", "test": "Present" } ] },
        "cards": { "enabled": true, "template": "0|0:城" } }
    ]
  }
}
```

配套机制（全部有源码锚点）：
- **校验**：`Configuration.cs:429-478` 对 `Format != CurrentFormat`、非 `Qualified` 的 ID、`Version < 1`、非法 `credits`、非法依赖（`Requires` 的 key 非 `Qualified` 或值 <1）、重复/非法词条、非法池名、循环 ID 迁移（`\"Invalid or circular naming ID migration\"`）、非法语言/规则/排列逐项抛 `FormatException` 并带包 ID。
- **补丁语义**：`RuleEdit`/`PartEdit`（`Tests/game/packages.script:11-20` 展示 `RuleEdits[\"worldbox:book/default\"] = new RuleEdit{ Fields = { [\"suffix\"] = new PartEdit{ Operation = new Part{ Id=\"suffix\", Literal=\"录\" } } } }`），即“按 类型/规则 ID 定点改字段”；`Supplemental` 包必须依赖基础包，并按 `Priority` 分组叠加（`Configuration.cs:584-585, 759-777`）。
- **包迁移**：`PackageMigrations.cs:10-45` 处理 `PoolRenames`/`PartRenames`：收集重命名声明、检测同一旧 ID 指向多个新 ID 的冲突（`\"rename-conflict:\" + kind + \"/\" + key`）、沿链解析到存在的 ID、报告 `missing-rename-target`。这是“内容 ID 迁移”的罕见实例。
- **按世界启用**：`WorldNaming`（`Configuration.cs:54-59`）含 `Format` 与 `EnabledPacks`；`WorldNamingStore.cs:249-276` 把世界级草稿写进 `MapStats.custom_data`（`DraftKey`），`SaveKey = \"chinesename.rules.v1\"`（`:13`），读回时若 `saved?.Format != 1` 即回退（`:257-259`）；`Tests/game/packages.script:31-42` 明确验证“装包不启用、启用只影响新世界、切换世界不继承、移除包不删已存引用”。**这正是 31/33 报告提醒的 `custom_data` 路线**：简单，但读档时序与迁移全靠作者自觉。
- **回退与诊断**：`NameResult` 带 `GenerationStatus{Success,UnknownType,InvalidInput,NoRule,Exhausted,ContextError}`、`NameFailureReason` 12 项、`Failures[]`（ruleId/arrangementId/reason/reference）与 `Diagnostics`（含 `\"中文规则回退\"`）（`Contracts.cs:9-16,184-237`；`NamingService.cs:423-428`）。
- **扩展 API**：`NamingService.RegisterCategory(NamingCategory)` / `ExtendCategory(NamingCategoryExtension)`（`NamingService.cs:199-215`）与静态门面 `NamingApi`（`:637`），README 明确要求其他 Mod 在清单声明 `CHINESENAME` 依赖后用 `NameRequest` 接入。
- **测试方式**：`Tests/game/*.script` 是 C# 脚本（如 `packages.script`），由 `Tools/game.py` 拉起隔离的 WorldBox + DebugToolbox 运行（`Tools/game.py:1-30`，`ENTRIES=(\"Source\",\"Content\",\"Locales\",\"GameResources\",\"Examples/Packages\",\"mod.json\",\"icon.png\",\"LICENSE\")`，还支持 `--culture-exonyms/--history-events/--surname-branches/--cultiway` 组合）。**代价**：必须启动游戏本体，无法在 CI 纯无头跑；自研应提供 `wb_headless` 的无头数据包测试。
- **子 Mod（Addons）**：`Addons/CultureExonyms/mod.json`、`Addons/HistoryEvents/mod.json`、`Addons/SurnameBranches/mod.json` 各自是独立 NML Mod，共享 `Content/*.naming.json` 与 `Source/*.cs`；README 说明“外称和史书共装时，史书可引用作者文化的外称”，即**可选依赖 + 能力协商**的社区写法。
- **补丁安装的容错**：`Source/ModClass.cs:15-53` 把约 60 个 Harmony 补丁类放进数组逐个 `harmony.CreateClassProcessor(patch).Patch()`，每个 `try/catch` 失败只 `LogWarning(\"ChineseName could not install \" + patch.Name + \". That entry uses vanilla naming.\")` 并继续。**设计洞察**：对闭源宿主，逐补丁降级比整体崩溃可用；对自研，等价物是“单个内容定义/单个 Mod 校验失败只禁用该项并告警”。

#### 2.4.2 PoliticalWorld：把“框架契约”写进公开 API

PoliticalWorld 的 `docs/en/` 与 `API_VERSIONING.md`、`KNOWN_RISKS.md` 是本次看到的最成体系的 Mod 框架治理文档：

- **Addon 定义与能力协商**：`PoliticalWorldAPI.cs:53-70` 的 `AddonDefinition{Id,Name,Version,Description,Author,RequiredApiMajor,RequiredApiMinor,RequiredCapabilities[]}`；注释明确“能力缺失（另一 Addon 声称的 `magic.mana` 等）只是警告，不是硬注册失败，这样加载顺序不会让 Addon 消失”。`API_VERSIONING.md` 要求 Addon 声明“实际需要的最低版本”（示例 `IsCompatible(1, 6)` 可运行在 1.19.0 上），**不要把当前版本当最低版本**；并区分“公开契约 `PoliticalWorldAPI`”与“实现细节 `Main/ScenarioBridge/Harmony patches/UI internals`”。
- **校验与稳定错误码**：`ValidateAddon`（`PoliticalWorldAPI.cs:493-522`）给出 `PW100`（定义为空）、`PW101`（缺 Id）、`PW102`（Id 字符/长度不合法：3–96、只允许字母数字 `._-`、首尾字母数字）、`PW103`（保留给核心）、`PW104`（重复注册）等；`docs/en/validation-diagnostics.md` 说明 `ValidationResult.Issues` 含稳定码、消息、`IsError`，警告不阻断、错误阻断；注册方法自身也会校验。`Framework.CheckRequirements(definition)` 校验版本与能力；`LogDiagnosticsReport(addonId)` 与 `GetSupportReport(addonId)` 输出注册数、订阅数、回调错误、警告/错误。
- **事件总线**：`PoliticalEventBus.cs:319-392` 的 `InternalEmitAddonEvent`：① 发布者必须已注册且事件已登记，否则返回 false；② “无订阅者也算成功发布”（保持生产者不依赖加载顺序/消费者是否存在）；③ `_eventDispatchDepth >= MaxEventDispatchDepth` 时报 `\"Event dispatch depth limit reached for '…'. A callback may be causing a recursive event loop.\"` 并拒绝；④ 先发给精确订阅者再发给通配 `Events.All`；`DispatchToSubscribers`（`:520-574`）先复制订阅列表快照再遍历，逐个 `try/catch`，失败记 `InternalRecordCallbackError` 并 `LogError(\"[Political World API] Addon '…' callback failed for '…': …\")`，**不中断其他订阅者**；回调收到的是 `CloneEventData(data)` 副本。
- **命名空间数据/标签与迁移**：`docs/en/data-storage.md` 规定 `PoliticalWorldAPI.Data.GetInt/SetInt/GetString/SetString/GetBool/SetBool/GetFloat/SetFloat(obj, AddonId, key, default)` 作用于 `Actor/City/Kingdom`，键由 `AddonId` 命名空间化；`Tags.Add/Has(obj, AddonId, tag)` 为私有标签，`AddKingdomTag` 等为“共享约定”；`Migrations.RegisterKingdom(AddonId, fromVersion, toVersion, handler)` + `Migrations.Apply(obj, AddonId)` 是**惰性迁移**（不自动扫描全世界），版本号存在同一命名空间；文档同时承认“Actor/City 数据用 vanilla 对象的数据容器，Kingdom 数据走 PW 的存档辅助”，并警告“不要把运行时对象引用当稳定持久 ID”。
- **世界生命周期与有界查询**：`docs/en/world-lifecycle.md` 给出 `Lifecycle.IsWorldAvailable/IsWorldReady/GetWorldSessionId/GetWorldYear` 与事件 `WorldChanged/WorldReady/WorldUnavailable`；`WorldQuery.GetKingdoms(64)` 等**显式上限快照**（“谓词不会把查询变成无限扫描”）；`GetWorldSessionId()` 变化时使旧会话缓存失效；明确“`IsWorldReady` 不代表其他 Mod 的恢复步骤已完成”。
- **常见错误清单**（`docs/en/common-mistakes.md`）：Addon 放在 PW 文件夹内会被 NML 递归编译；缺 `\"Dependencies\": [\"Lous12.PoliticalWorld\"]` 编译/加载顺序不保证；跳过 `RegisterAddon`；ID 未命名空间化（校验会拒绝别人拥有的内容）；硬编码遗留 `ukiol_*` ID；每帧全量扫描；把 `WorldQuery.IsReady` 当作“存档已完全恢复”；用共享标签存私有状态；保存运行时引用；改持久化数据不加迁移；为 UI 去 Harmony 补丁私有窗口（应先找公开 UI 表面）；`ForceWar` 绕过外交拦截只能当“特性”用。
- **`KNOWN_RISKS.md` 的十条“小清理大破坏”地图**：遗留 `ukiol_*` ID（存档兼容）、持久化与读档（读档后重复状态/静默重置/运行时引用被当稳定 ID/读档中模拟先于恢复触发）、动态国名（显示名被当成下一轮 base 再包一层）、原生 UI Tab、联盟/集团同步、战争与外交 Harmony 补丁（游戏更新后核对签名）、Public API 1.x、性能（每帧全量扫描/热循环反射/每刷新重建 UI/重复计算派生数据）、本地化（缺翻译优雅降级、新语言键不得成为核心逻辑必需）、以及“最危险的一句话：this looks redundant, let's delete it”。这些条目对自研蓝图 23 章的“兼容与冲突/存档迁移/API 稳定”几乎逐条可抄。

#### 2.4.3 Cultivation-Way-Core：大型内容 Mod 的工程化与“旁路存档”

- **启动与帧循环**：`Code/CW_Core.cs:24` 声明 `BasicMod<CW_Core>, IReloadable`；`OnModLoad()`（`:271-278`）只做 `initialize()` + 反射调用 `Implementation.Manager.init`（注释说明“为了保证 Implementation 可拆卸，通过反射调用”）；`initialize()`（`:161-240`）创建 `EffectManager/SpellManager/Library Manager/CW_EnergyMapManager`，向 `World.world.mapLayers` 添加 `[layer]Energy Layer`（`sortingOrder=1`），初始化 `Factories/Fonts/Prefabs/FastVisit/HarmonySpace.Manager/library_manager/CWTab`，并**新开两个线程**：一个按 `Thread.Sleep(500 / max(timeScale,1))` 调 `energy_map_manager.update_per_year()`，另一个无限循环 `PrepareRedraw()`（仅当 `!World.world.isPaused() && all_initialized`）。**风险**：无同步地读 `World.world`、无退出条件、纯墙钟轮询，与既有 D-02/D-03（确定性、模拟线程独占）直接冲突，是“不要照抄”的反例。
- **每帧 Update 的“帧计数 + 年份差分”**：`Update()`（`:50-117`）在 `all_initialized` 后检查 `World.world.tilesMap` 尺寸变化→`energy_map_manager.reset(w,h)`；比较 `World.world.mapStats.getCurrentYear()` 与 `_last_year` 触发 `update_year()`；每帧执行 `for i < max(1, Config.timeScale)` 次 `spell_manager.deal_all(Time.deltaTime)`；每 256 帧回收物品/周期更新，每 `256*1024` 帧 `recycle_memory()`。**可迁移点**：慢系统用“年份/回合边界差分”而非每帧；**不可迁移点**：用渲染帧计数驱动模拟、按 `timeScale` 倍增而非固定 tick。
- **热重载**：`[Hotfixable] public void Reload()`（`:120-147`）重新读取 `Locales/*.json/*.csv` 并 `LM.ApplyLocale()`、重建物品/修炼体系动作、对全部存活 `Actor` 调 `setStatsDirty()`。**限制**：只能改方法体（`w06-modloader-wiki/Mod进阶教程8-模组重载.md`），且 `AssetLibrary<T>::Add` 覆写不会更新已有 `Actor` 对 `ActorAsset` 的引用。
- **旁路存档**：`Code/HarmonySpace/H_SaveManager.cs:11-84` 用 `[HarmonyPostfix]` 挂 `SaveManager.getMapFromPath`（读 `cw_map.wbox` 压缩或 `cw_map.wbax` 明文，反序列化为 `EmptySavedData` 后按 `cw_save_version` 分派到 `SavedDataVer1`/`SavedDataVerCur`）、`SaveManager.loadData`（调用 `CW_SaveManager.PatchLoadMethods`）、`SaveManager.saveMapData`（保存到 `cw_map.wbox/.wbax`）。`Code/Save/CW_SaveManager.cs:11-43` 在 `SmoothLoader._actions` 中按 `action_container.id` 命中 `\"Clearing World\"`/`\"Setting Map Size\"`/`\"Loading Cultures\"`/`\"Finishing up...\"`，把 `BeforeAll/clear_cw_world/LoadWorld/AfterAll` 插入到对应阶段前后——**这是“在宿主加载管线命名步骤处插入钩子”的实例**，也说明宿主若没有稳定阶段枚举，Mod 只能靠字符串匹配。`Code/Save/AbstractSavedData.cs:6-28` 带 `cw_save_version` 与 `origin_save_version`；但 `SaveVersionManager.convert_save_to_cur` 目前 `throw new NotImplementedException()`（`SaveVersionManager.cs:7-12`），`docs/contents_index/save.md` 也自述“目前阶段尚不推荐开始制作”，**迁移链是空壳**。
- **子 Mod 协议**：`Code/Addon/CW_Addon.cs:5-16` 定义 `CW_Addon<T> : BasicMod<T>`，`Awake()` 置 `initialized=true`，`OnModLoad()` 把自身加入 `CW_Core.mod_state.addons`；`CW_Core.Update()` 在 `addons_initialized` 前等待所有 `CW_Addon` 的 `initialized` 字段为真，然后才 `CWTab.post_init()`、`library_manager.post_init()`、`energy_map_manager.init(256,256)`。**可迁移点**：主 Mod 暴露“扩展基类 + 收集表 + 两阶段栅栏”；**改进点**：不要用反射读字段 `initialized`（`:58-60`），应是显式 `trait`/注册回调。
- **内容与数值库**：`Elements.cs` 17 个五行元素资产（水/火/木/金/土 + 两两组合 + `common`/`uniform`，含权重与系数）；`Code/Library/EnergyLibrary.cs`、`ElementLibrary.cs`、`CW_SpellLibrary.cs`、`CultibookLibrary.cs`、`ElixirLibrary.cs` 等以 C# 库类注册；`GameResources/cw_words_libraries/creatures/*.txt` 为命名词库；`Locales/cz.json`、`common.csv` 为本地化。**没有独立数据文件**——这是 WorldBox 生态的普遍现状，也是《新世界盒》要避免的。

### 2.5 Listener/Handler 与 Harmony：单注入点、事件枢纽与补丁

- **NML 的 Listener/Handler 一对多**（`w06-modloader-wiki/Mod进阶教程2-监听与处理.md:3-16`）：为解决多 Mod 对同一方法各自 Harmony Prefix/Postfix 的冲突与性能问题，NML 在 `NeoModLoader.General.Event` 提供 `AbstractListener`/`AbstractHandler`；Listener 用 HarmonyTranspiler 注入“依次调用各处理器”的代码；已内置 `CityCreate/ClanCreate/CultureCreate/KingdomSetup/PlotStart/WarStart/WarEnd` 七组（如 `CityCreateListener.RegisterHandler(new ...)`）。ModExample 的 `content/ExampleEventHandlers.cs:1-11` 注册 `WorldLogMessageListener.RegisterHandler(new ExampleWorldLogMessageHandler())` 与 `PlotStartListener.RegisterHandler(new ExamplePlotStartLogHandler())`；`content/handlers/ExampleWorldLogMessageHandler.cs:8-16` 重写 `Handle(ref WorldLogMessage pMessage, ref string pText, ref Color pColor, ref bool pColorField, bool pColorTags)`，按 `pMessage.text` 分支替换 `$name$/$plot_type$` 占位符并做富文本着色。**这几乎是 C-6/C15“单注入点 + 有序处理器 + 异常隔离”的 WorldBox 版**：事件目录是有限的 7 个，处理器按注册顺序调用（文档未承诺顺序以外的优先级）。
- **Harmony 直挂**：ChineseName 用 `harmony.CreateClassProcessor(patch).Patch()` 批量挂约 60 个类（逐类 try/catch）；Cultivation-Way 用 `Code/HarmonySpace/{H_SaveManager,H_Actor,H_City,H_MapBox,H_WorldLaws,H_WindowCreatureInfo,…}.cs`；AW3 `Code/patch` 用“扫描本程序集所有 `[HarmonyPatch]` + `PatchHarmonyByClass()`”；Diplomacy Overhaul 在 `Code/Core` 等目录内挂补丁。33 报告已给出教训：字符串类型名补丁会静默空枪、必须 `typeof` + 精确签名 + `Harmony.GetPatchInfo` 回查。
- **PoliticalWorld 的自建事件总线**是“框架层对 Harmony 的替代”：业务代码只 `Subscribe(addonId, eventId, handler)`，由 PW 在内部状态变化时 `InternalEmitCoreEvent/InternalEmitAddonEvent` 派发（支持自定义事件登记 `InternalRegisterCustomEvent`，要求 `IsOwnedContentId(owner, wanted)`）。**对自研的启示**：核心事件必须由模拟侧显式 `Fact` 派发，Mod 只订阅；补丁/反射只是闭源宿主的移植期手段。

### 2.6 常见 API 与限制（WorldBox 生态）

1. **宿主内部全靠 publicized 程序集与反射**：Diplomacy Overhaul 在 `mod.json` 声明 `UsePublicizedAssembly: true`；AW3 直接用 `AssetManager.actor_library`、`World.world.mapStats`、`SmoothLoader._actions` 等内部字段；31 报告已指出 NML 依赖 publicized 程序集且无 ABI 契约。**自研不可照抄**：`wb_api` 必须稳定、版本化、只暴露纯类型。
2. **无法卸载、热重载受限**：31 报告 `InstalledMod.cs:76-85`；`[Hotfixable]` 只能改方法体、匿名函数可热更、`AssetLibrary<T>::Add` 覆写不更新既有引用（`w06-modloader-wiki/Mod进阶教程8-模组重载.md`）；Cultivation-Way 的 `Reload()` 必须手动 `setStatsDirty()` 遍历所有存活单位。**自研**：热重载默认 `NewWorldOnly`，`SafeFields` 白名单 + `DataRevision` 失效派生缓存，不承诺运行期卸载。
3. **每帧 Update 与自建线程**：Cultivation-Way 在 `Update()` 里按帧计数推进法术/能量网格并开两个后台线程；PowerBox 用 `Update()` 调 `Scheduler.Instance.Run()`，其 `Scheduler.Run()`（`Code/Scheduling/Scheduler.cs:11-27`）以 `Environment.TickCount` 为预算循环执行 `Schedule` 的动作队列直到超过 `MaxBlockingTime`。**风险**：墙钟预算导致同输入不同机器完成不同工作量（与 theme-11 的“工作量预算”裁决冲突）；自研应固定工作量（条数/节点数），墙钟只做遥测。
4. **UI 依赖宿主私有窗口/预制体**：NML 的 `TabManager` 有 `0.51.0/0.51.1+` 分支与空 Tab 保护（31 报告）；PoliticalWorld `KNOWN_RISKS.md` 把“原生 CityWindow/KingdomWindow Tab、ScrollRect 状态、反复切换”列为高风险。**自研**：UI 扩展走声明式面板/槽位注册（`wb_api::Tool/Pickable/DebugPanel/OverlayLayer`），禁止 Mod 直接操作视图树。
5. **存档依赖宿主容器或旁路文件**：ChineseName 写 `MapStats.custom_data`；Cultivation-Way 写 `cw_map.wbox/.wbax` 并往 `SmoothLoader` 插步骤；PoliticalWorld 提供命名空间 `Data/Migrations` 但底层仍混用 vanilla 数据容器与自有存档辅助。**自研**：固定存档段 20 `mod_data`（`ModId → {schema_version, state}`，未知命名空间原样保留，影响模拟的字段进 `world_hash`），与既有 F3/专题 13 裁决一致。
6. **依赖/版本治理缺失**：清单无版本范围、`targetGameBuild` 未校验（31 报告）；PoliticalWorld 用 `RequiredApiMajor/Minor` + `RequiredCapabilities` 在 Addon 层补了一部分；ChineseName 用 `Requires{id: minVersion}` 在包层补了一部分。**自研**：`depends[{id, range}]` + 计划期求解 + 四层版本（见 §8.6）。
7. **测试成本高**：ChineseName 的 `.script` 测试必须拉起真实游戏（`Tools/game.py`）；WorldBox 生态普遍没有无头单测。**自研**：`wb_headless` 直接加载 Mod 目录跑 `validate`/场景/回放/哈希，这是相对 WorldBox 的结构性优势。
8. **资产覆盖靠“镜像路径 + 资源覆盖树”**：NML 用 `ResourcesPatch` 让 `GameResources/` 覆盖宿主 `Resources.Load`（31 报告）；Mod 的贴图必须按宿主资源路径镜像（`GameResources/actors/races/...`），否则不生效。**自研**：统一 VFS `load(path)`，按 `(mod, path)` 解析覆盖优先级并记录来源。
9. **兼容冲突靠静态声明 + 作者自律**：`IncompatibleWith` 只是清单字段；AW3 与中文名 Mod 的冲突靠作者在 README/清单声明；没有运行时“补丁目标存在性检查”的通用机制（33 报告靠 `ZhuluPatchRegistry` 自建）。**自研**：加载器在计划期检查 `patch.target` 是否存在、`requires_capability` 是否满足，并生成冲突/降级报告。

### 2.7 小结：WorldBox 生态给《新世界盒》的“正/反”清单

- **值得抄**：`mod.json` 的“清单 + 依赖/可选依赖/互斥”骨架；`GameResources/` 路径镜像 + 逐帧 `sprites.json`（Pivot/Rect）表达锚点；`Locales/` 键值本地化 + 变量占位；`default_config.json` 作为 schema；NML 的 `Listener/Handler` 单注入点事件；ChineseName 的“数据包 `format/id/version/requires/priority/supplemental` + `RuleEdits` 补丁 + `PackageMigrations` + 按世界启用 + 失败原因枚举”；PoliticalWorld 的 `AddonDefinition/RequiredCapabilities`、`PW1xx` 校验码、事件总线深度上限与逐订阅者隔离、`WorldQuery` 上限、`GetWorldSessionId`、`Data/Tags/Migrations` 命名空间化、`KNOWN_RISKS`/`common-mistakes` 文档；Cultivation-Way 的 `SmoothLoader` 阶段插入（等价物：显式加载阶段枚举）与子 Mod 两阶段栅栏。
- **不要照抄**：代码即内容（`AssetLibrary.clone` 满天飞）；publicized 程序集/私有反射；无版本范围依赖；`custom_data` 当权威存档；每帧 `Update` 轮询 + 墙钟时间片 + 自建线程；`targetGameBuild` 不校验；`SmoothLoader._actions` 字符串匹配；`AssetLibrary<T>::Add` 覆写不更新引用；测试必须拉起游戏。

---

## 3. Cataclysm: DDA 的 Mod 体系

CDDA 是“开放数据 + 单一工厂 + 延迟继承 + 显式扩展/删除”的代表。本地 `repos/18-cataclysm-dda/data/mods/` 下共 48 个条目（46 个 Mod 目录，含 `dda` 核心数据、`TEST_DATA` 等，另加 `default.json` 与 `folder_info.txt`）；`default.json` 用 `MOD_INFO{id:\"dev:default\", obsolete:true, dependencies:[\"dda\",\"no_npc_food\",\"personal_portal_storms\"]}` 表示“开发者推荐集合”，并用 `obsolete:true` 让它不出现在主列表（`data/mods/default.json:1-13`）。

### 3.1 目录结构与 `modinfo.json`

CDDA 的 Mod 没有强制的子目录名，**任何子目录都可放任意 `type` 的 JSON**（`items/`、`monsters/`、`monstergroups/`、`mapgen/`、`mapgen_palettes/`、`eocs/`、`effect_on_conditions/`、`dialogue/`、`recipes/`、`itemgroups/`、`furniture_and_terrain/`、`mutations/`、`missions/`、`mod_interactions/`、`doc/`、`loading_screens/`、`migration/`、`obsolete/` 等是社区惯例）。本次抽查的 9 个内置 Mod：

| Mod | `id` / `category` | 依赖/冲突 | 文件数 | 特点 |
|---|---|---|---|---|
| Magiclysm | `magiclysm` / `content` | deps `dda`,`no_npc_food` | 375 | 法术/附魔/物品/地形/怪物/EOC/`migration_and_obsoletion`/`mod_interactions`；modinfo 内混放 `EXTERNAL_OPTION`（`PLAYER_MAX_STR_VALUE` 等） |
| Xedra_Evolved | `xedra_evolved` / `content` | deps `dda`,`no_npc_food`；conflicts `sorcerer`,`aftershock_exoplanet` | 563 | 大型都市奇幻；`dialogue/`、`eocs/`、`encounters/`、`enchantments/`；`loading_images` |
| MindOverMatter | `mindovermatter` / `content` | deps `dda`；conflicts `aftershock_exoplanet` | 357 | 灵能；`dimensions/{mycus_world,shoggothed_world}`、`effectoncondition/` |
| DinoMod | `DinoMod` / `creatures` | deps `dda` | 192 | `monsters/`、`monstergroups/`、`monster_special_attacks/`、`mapgen/{,map_extras,nested}/`、`obsolete/` |
| Megafauna | `megafauna` / `creatures` | deps `dda`；`obsolete:false` | 20 | 用同 id 重新定义 `GROUP_DOMESTIC`/`GROUP_SAFE` 等怪物群组（`monstergroups/misc.json:1-25`） |
| aftershock_exoplanet | `aftershock_exoplanet` / `total_conversion` | deps `dda`,`no_npc_food`；conflicts 12 项（`mindovermatter`,`generic_guns`,`skyisland`,`backrooms`,`innawood`,`xedra_evolved`,…）；`disable_other_loading_screens:true` | 586 | 全面转换；大量 `extend` 改 vanilla itemgroup；`maps/mapgen/`、`maps/nested/` |
| innawood | `innawood` / `total_conversion` | deps `dda`；conflicts 7 项 | 183 | 去文明化；`mapgen/`、`mapgen_palettes/`、`migration/`、`mining/` |
| Sky_Island | `skyisland` / `total_conversion` | deps `dda`；conflicts 3 项；`version:\"0.4.0\"` | 92 | 空岛玩法；`missions/`、`effectoncondition/`、`mod_interactions/{classic_zombies,innawood,magiclysm,mindovermatter,tropicata}/` |
| Sorcerer | `sorcerer` / `rebalance` | deps `dda`,`magiclysm`；conflicts `xedra_evolved` | 22 | modinfo 内直接内联 EOC；`generated_code/`、`Spells/`、`bloodlines/` |

`mod_manager.cpp:253-331` 是权威字段表：`type` 必须为 `\"MOD_INFO\"`；`id` 不能含 `#`（否则 `debugmsg(\"Mod id %s contains illegal '#' character.\")`）；`name`、`category`（必须命中 `get_mod_list_categories()`，否则清空归入未分类）、可选 `path`（`modfile.path = path / mod_json_path`）、`authors`、`maintainers`、`description`、`version`、`dependencies`、`conflicts`、`core`、`obsolete`、`loading_images`、`disable_other_loading_screens`；自依赖会 `jo.throw_error_at(\"dependencies\", \"mod specifies self as a dependency\")`；重复 `id` 只 `debugmsg` 并丢弃后一个（`// TODO: change this to make unique ident ...`）。注意 `src/init.cpp:463` 把 `MOD_INFO` 注册为 `load_ignored_type`，即数据加载器不把它当普通 JSON 处理，而由 `mod_manager` 单独读取；modinfo 内可混放其它 `type`（如 `EXTERNAL_OPTION`、`effect_on_condition`）会被正常加载。

### 3.2 加载顺序、`mod_interactions` 与缺失 Mod 处理

- **加载顺序由世界的 `active_mod_order` 决定**（玩家在“世界→Mod”里勾选并排序）；核心 `dda` 是基础。`src/init.cpp:553-584` 的 `load_mod_data_from_path` 递归收集 `.json` 时用 `get_files_from_path_with_path_exclusion(\".json\", \"mod_interactions\", path, true, true)` **显式排除 `mod_interactions`**，所以它不会随普通 Mod 数据一起加载。
- **`mod_interactions/<目标 mod id>/` 是条件跨 Mod 补丁目录**（`src/init.cpp:586-625`）：加载器遍历 `mod_interactions/` 下的子目录，把目录名当作 `mod_id`，只有当该 `mod_id` 在 `active_mod_order` 中已加载时才收集其中所有 `.json`，并用 `std::multimap<mod_id, cata_path>` 按“被交互的 Mod”分组，源码标记写成 `src#target_mod_id`。**含义**：补丁紧跟它要改的那个 Mod 之后加载，且不依赖目标 Mod 是否在你之后。实例：`data/mods/Sky_Island/mod_interactions/magiclysm/constructions.json`（给 Magiclysm 增加 `construction_group`/`construction`）、`eoc_human.json`（`EOC_CONDITION_SKY_ISLAND_TRIFFID_MERCHANT`）、`items.json`、`recipes.json`、`eocs_healing.json`；以及 `mindovermatter/{eocs_healing.json,location_overrides.json,professions.json,ter_transform.json}`。这是**比“后加载覆盖”更精确的跨 Mod 协作原语**，对《新世界盒》的 `when: { mod_loaded: \"x\" }` 补丁有直接参考价值。
- **缺失/迁移 Mod**：`mod_manager.cpp:477-526` 的 `check_mods_list` 在加载世界前遍历 `active_mod_order`：若 `mod_id` 已失效，先查 `migrated_mods` 做替换；否则查 `removed_mods` 给出“已被移除，原因 …”提示，或“未在 mods 目录找到”，由玩家选择移除/保留/中止（`throw std::runtime_error(\"Player aborted load.\")`），有改动则 `save_mods_list(world)` 回写。**要点**：Mod 列表随世界存档保存，而不是全局开关；缺失 Mod 是“玩家可见、可恢复”的显式流程。

### 3.3 覆盖/扩展/删除语法：`copy-from`、`extend`、`delete`、`relative`

CDDA 的继承与补丁语义集中在 `src/generic_factory.h`：

1. **`copy-from` + `abstract` + 延迟队列**（`:245-298`）：`handle_inheritance` 先查 `map`（已加载的具体对象），再查 `abstracts`；命中则 `def = copy_from`（或调用类型的 `handle_inheritance` 特化）；都找不到则 `def.was_loaded = false; deferred.emplace_back(jo, src); return false;` 等 `finalize` 重放。`abstract` 与 `id` 不能同时出现（`throw_error(..., \"cannot specify both '%s' and '%s'\")`）。**设计要点**：父定义可以后出现；最终校验集中到 `finalize`。
2. **`relative` / `proportional`**（`:888-907`）：仅当成员类型 `supports_relative` 时可用，语义为 `member += adder`（如数值增量）；否则 `debugmsg(\"Member %s of type %s does not support relative\")`。
3. **`extend` / `delete`**（`:909-948`）：仅对实现 `handle_extend/handle_delete` 的容器成员生效；否则 `warn_disabled_feature(jo, \"extend\", name, \"does not use reader\")`（或 `\"no copy-from\"`，当对象不是继承而来时，`optional()` 在 `:952-955` 发出警告）。`generic_typed_reader` 的注释（`:1435-1475`）给出精确语义：新对象只读给定成员；已有对象且成员存在则整体赋值；成员不存在时 `extend` 追加、`delete` 精确匹配删除——示例 `{f:[a,b,c]}` 再读 `{delete:{f:[c,x]}, extend:{f:[h]}}` 得 `{a,b,h}`。
4. **真实用法**：`aftershock_exoplanet/itemgroups/item_groups.json:1-30` 用 `\"extend\": {\"items\": [[\"afs_bio_linguistic_coprocessor\", 8], …]}` 向 vanilla 物品组追加条目（另有 `entries` 形式）；`Megafauna/monstergroups/misc.json` 则直接用相同 `id` 重新声明 `GROUP_DOMESTIC`、`GROUP_SAFE` 的完整 `monsters[]`（含 `weight`、`pack_size:[5,10]`、`cost_multiplier`），即“整份替换”而非 `extend`——**同一游戏里两种语义并存，作者必须知道目标类型是否支持 extend**。

**对《新世界盒》的映射**：`copy-from` → `base: \"ns:id\"`（延迟解析）；`abstract` → `abstract: true`（不可实例化）；`relative` → 闭集 `Patch::Relative`；`extend/delete` → `Patch::Append`/`Patch::Remove`（仅对列表/集合字段，标量报错而非静默）；`mod_interactions` → 补丁的 `when.mod_loaded`。区别：自研默认“未读字段审计 + 严格失败”，不会像 CDDA 那样对不支持的 `extend` 只发 warning 后继续。

### 3.4 EOC / 对话 / 效果：数据 DSL 的成熟形态

CDDA 的 `effect_on_condition`（EOC）是“条件树 + 效果列表 + 变量/数学”的数据 DSL，本次看到两类用法：

- **事件驱动 EOC 内联在 modinfo**（`data/mods/Sorcerer/modinfo.json:13-30`）：`\"type\":\"effect_on_condition\", \"id\":\"EOC_give_sorcerer_class\", \"eoc_type\":\"EVENT\", \"required_event\":\"game_start\", \"condition\":{\"and\":[{\"not\":{\"u_has_trait\":\"SORCERER\"}}]}, \"effect\":[{\"math\":[\"u_exp_to_sorcerer_level = 100\"]},…,{\"open_dialogue\":{\"topic\":\"TALK_SORCERER_MENU_MAIN\"}},{\"u_message\":\"…\"},{\"u_add_trait\":\"SORCERER\"}]`——开局条件触发、设置 `u_` 变量、打开对话、加特质。
- **条件分支与命名数学**（`data/mods/Magiclysm/effect_on_conditions/attunement_choices.json:3-30, 512-530`）：`\"effect\":[{\"math\":[\"u_required_attunement_spell_count = 12\"]}, {\"if\":{\"or\":[{\"and\":[{\"math\":[\"u_spell_count('school': 'ANIMIST') >= u_required_attunement_spell_count\"]},…]}}}]`；条件用 `u_has_trait`/`not`/`and`/`or`/`u_has_any_trait` 组合。注释还记录了变量作用域陷阱：`\"These need to be u_variables because they don't carry down into the EoC-selector's options otherwise\"`（`:5`）。

**启示**：① 把“事件→条件→效果列表”做成数据，能覆盖开局/获得特质/对话/任务等大量玩法；② 变量命名空间（`u_` 角色、`npc_`、全局）与作用域是作者最容易踩的坑，自研 DSL 应在 schema 里把作用域写成显式字段并校验；③ EOC 与对话/效果共享同一套解释器，避免每个系统各写一套表达式。

### 3.5 地图生成与怪物群组的 Mod 化

- **地图生成**：Mod 用 `\"type\":\"mapgen\"` 定义新地图（Magiclysm 有 164 个 `mapgen` 条目，另有 `forest_biome_mapgen` 2 个、`region_settings_forest_mapgen` 1 个）；用 `\"type\":\"mapgen\", \"update_mapgen_id\":\"…\", \"object\":{…}` 对**既有地图做增量更新**（`aftershock_exoplanet/maps/nested/road.json:2-33` 定义 `mx_wraitheon_droneswarm`、`mx_reaver_bandits` 两个 `update_mapgen_id`，内部用 `place_monster` + `x/y` + `repeat:[6,10]` + `spawn_data.patrol` 巡逻点）；`mapgen_palettes/` 复用调色板；`nested/` 支持嵌套地图片段（DinoMod `mapgen/nested/`、innawood `mapgen/nested/`、innawood `mapgen/ore_veins/`）。
- **怪物群组**：`\"type\":\"monstergroup\"` 带 `id/default/is_animal/is_safe/monsters[{monster,weight,cost_multiplier,pack_size}]`；Mod 化方式要么整份重定义同 id（Megafauna `GROUP_DOMESTIC`/`GROUP_SAFE`），要么用 `extend`（若该类型 reader 支持）；还有 `GROUP_EGG_*` 这类只含单一幼体的组。**对《新世界盒》的启示**：生态刷怪表应作为独立数据表（`SpawnGroupDef`）支持“整份替换/追加/按权重相对修正/条件启用”，并把 `pack_size`、`cost_multiplier` 这类“群组内参数”显式建模；地图生成应区分“新地图”与“对既有地图的增量更新（update_mapgen）”两种原语。

### 3.6 校验、报错与版本迁移

- **未读字段审计**：`JsonObject::report_unvisited` 用访问位图在析构时报告未读成员（18 报告 `src/flexbuffer_json.cpp:249-288`）；`check_consistency()` 汇总（`src/init.cpp:955-960`）。
- **错误定位**：`jo.throw_error_at(\"dependencies\", …)`、`FormatException` 类信息带字段路径；`debugmsg` 用于重复 id、非法字符。
- **迁移**：`migrated_mods`（旧 mod id → 新 id）、`removed_mods`（带原因的移除说明）；另有 `migration_and_obsoletion/`、`migration/`、`obsolete/` 目录约定（Magiclysm、innawood、DinoMod）。
- **加载顺序事实**：`load_mod_data_from_path` 注释（`init.cpp:559-563`）写明“假设每个文件夹自身一致，且与此前已加载文件夹一致：核心提供 `frame-x`，先加载的 Mod 可提供使用它的载具，反之不行”——**即“只能引用已加载的内容”，没有延迟跨 Mod 引用**；这与 `copy-from` 的延迟队列只解决“同类型父定义后到”，不是通用前向引用。

### 3.7 CDDA 的避坑与启示

- 不要把“同名同 id 重定义”当补丁用：整份替换会丢掉其他 Mod 对同一对象的修改（Megafauna 的 `GROUP_DOMESTIC` 即整份替换）；能用 `extend/delete/relative` 就用，且必须知道目标类型是否支持（不支持时 CDDA 只 warning，静默失效）。
- `extend/delete` 只在“有 `copy-from` 且成员不存在”时生效（`optional()` 的 `was_loaded` 分支）；自研应把这一点写进 DSL 规范并在校验期报错。
- `mod_interactions` 的“按目标 Mod 分组”很聪明，但它要求目录名精确等于目标 `mod_id`；自研可用显式 `when: { mod_loaded: \"id\" }` 避免目录名与 ID 耦合。
- 数据工厂的 `string_id` 缓存在每次 `insert` 时整体失效，加载期最坏近似 O(n²)（18 报告）；自研原型库应按类型分表 + 延迟队列 + 一次性 finalize，避免热路径查表。
- CDDA 的“世界级 Mod 列表 + 缺失 Mod 玩家确认 + 迁移 id”值得照抄：Mod 启用状态属于世界而不是全局；缺失时给可恢复选项。

---

## 4. 矮人要塞：DFHack 脚本/插件与 raws Mod

矮人要塞有两条互不替代的扩展路线：**raws Mod**（游戏自带，声明式对象与图形）与 **DFHack**（进程内 C++ 插件 + Lua 5.3 脚本，已有 35 报告）。官方 modding guide（Bay 12，v50.01+，S23）明确：每个 Mod 是 zip 或文件夹，含 `info.txt` 与 `objects/` 或 `graphics/`（或两者）；Mod 在**创建世界时**安装并选择加载顺序（“没有更多信息就放在 vanilla 之后”）；Mod 不再随存档保存，必须在每台加载该存档的机器上安装；上传 Workshop 需在 `info.txt` 加 `STEAM_TITLE/STEAM_DESCRIPTION/STEAM_TAG/STEAM_KEY_VALUE_TAG/STEAM_METADATA/STEAM_CHANGELOG`，上传后游戏追加 `[STEAM_FILE_ID:…]` 供后续覆盖更新。

### 4.1 raws Mod：目录、`info.txt` 与 `SELECT/CUT`

DF Wiki “Modding guide / Best practice”（S24）给出的推荐目录与 `info.txt`：

```
Mod Name
├ graphics
├ objects
├ scripts
│ └ init.lua
├ sound
├ info.txt
└ preview.png

[ID:my_first_mod]
[NUMERIC_VERSION:1]
[DISPLAYED_VERSION:1.0.0]
[EARLIEST_COMPATIBLE_NUMERIC_VERSION:1]
[EARLIEST_COMPATIBLE_DISPLAYED_VERSION:1.0.0]
[AUTHOR:Your Name Here]
[NAME:My First Mod]
[DESCRIPTION:A cool mod I made!]
```

规则与坑（S24/S25/S26 原文要点）：
- `NUMERIC_VERSION` 必须是整数且 `>= EARLIEST_COMPATIBLE_NUMERIC_VERSION`（`1`/`1` 合法；`1.05`/`1.0`、`1`/`5005` 都不合法）；mod 目录放在 `mods/` 根而不是 `mod_upload/`（后者只用于上传 Workshop）。
- 对象文件有**文件名前缀约定**：`creature_*` 放生物、`entity_*` 放文明、……；文件首行是文件名注释，随后 `[OBJECT:CREATURE]` 等类型头；否则“mod 加载了但生物/植物/文明不出现”。
- 世界创建时游戏把启用的 Mod 复制到 `data/installed_mods/`，之后只读 `installed_mods`；改了 `mods/` 里的文件不会自动生效，需删除旧副本或递增版本号；52.01 起默认非便携存储，会把已安装 Mod 复制到 AppData。**每世界启用后不可关闭**；缺失/更新时读档弹窗让玩家选择更新/继续用旧版/返回标题。
- **`SELECT` vs `CUT`**：`[SELECT_CREATURE:X]` 表示“在已存在对象上追加/修改 token”，`[CUT_CREATURE:X]` 表示“切除后重建”；同理 `SELECT_ITEM/CUT_ITEM`、`SELECT_ENTITY/CUT_ENTITY`、`SELECT_REACTION/CUT_REACTION`、`SELECT_MATERIAL`/`PLUS_MATERIAL`/`REMOVE_MATERIAL`、`SELECT_TISSUE`/`REMOVE_TISSUE`、`SELECT_CASTE`/`SELECT_ADDITIONAL_CASTE` 等。Wiki 的 best practice 原话是：**优先 `SELECT`，其次 `CUT`，最后才是卸载（冲突于）vanilla raws**；如果 A Mod 用 `CUT` 且排在 B Mod 之后，会**整体替换掉 B 对同一对象的编辑**；除了生物可用 creature variation tokens 移除/替换部分标签外，不 `CUT` 就无法删除标签；多个 token 叠加时是“追加还是覆盖”取决于具体 token。
- 常见坑（S25）：文明出现 “Nothing hamlets/fortresses” 是忘了 `[NAME]`（文明用 `[NAME]` 而非 `[CASTE_NAME]`）；重复生物/材料是因为改 vanilla 对象没用 `CUT`/`SELECT`；`errorlog.txt` 在游戏根目录；`graphics/` 文件名不重要且可任意嵌套子目录。

### 4.2 DFHack Mod 结构：`scripts_modactive` / `scripts_modinstalled`

DFHack 的 `docs/guides/modding-guide.rst:38-98` 给出“raws + 脚本混合 Mod”的标准结构：

```
info.txt
graphics/...
objects/...
blueprints/...
scripts_modactive/example-mod.lua
scripts_modactive/internal/example-mod/...
scripts_modinstalled/...
README.md (optional)
```

- `objects/`、`graphics/`：raws 与图形；`blueprints/`：quickfort 蓝图（可只含 `info.txt` + 蓝图）；`scripts_modactive/`：控制脚本与“仅当该 Mod 对当前世界激活时才可用”的命令；`scripts_modactive/internal/` 放私有 Lua 模块，避免出现在命令补全里；`scripts_modinstalled/`：**无论 Mod 是否激活都可用**（标题界面也能跑）的脚本；`info.txt` 建议加 `STEAM_TAG:dfhack`。
- 文件去向：`mods/<mod>/`（玩家放入或 Workshop 订阅）→ 首次选为激活时复制到 `data/installed_mods/`；`scripts_modinstalled/` 的脚本无论是否激活都会被 DFHack 发现。
- 开发期免拷贝：在 `dfhack-config/script-paths.txt` 写 `+/path/to/mymods/example-mod/scripts_modinstalled`，`+` 表示优先于 `hack/scripts` 与其他目录搜索（`:142-163`）。

### 4.3 脚本生命周期、事件与自定义 raw token

- **脚本头注解**：`--@ module=true`、`--@ enable=true`（支持 `enable <script>`/`disable <script>`）；帮助块 `--[====[ … Tags: fort | gameplay … ]====]` 供 `help`/`gui/launcher` 展示（`:577-610`）；入口用 `utils.processArgs({...}, validArgs)` 解析参数（`scripts/bodyswap.lua:1-13`）。`scripts/AGENTS.md:1-5` 提醒仓库内有陈旧/未维护脚本，引用前先看对应 `.rst` 是否标 “unavailable”。
- **启用/禁用协议**：脚本实现 `isEnabled()`，在 `do_enable()/do_disable()` 中注册/清理事件钩子；`dfhack.onStateChange[GLOBAL_KEY]` 监听 `SC_MAP_UNLOADED`/`SC_MAP_LOADED`，在世界加载后从 `dfhack.persistent.getSiteData(GLOBAL_KEY, default_state)` 读回状态并与默认值合并（“merge with default state so config saved from previous versions can pick up newer defaults”，`:280-320`）；`dfhack.persistent.saveSiteData(GLOBAL_KEY, state)` 写入当前世界存档的旁路持久化。
- **全局配置 vs 世界状态**：全局（非世界）状态放 `scriptmanager.getModStatePath('mymodname')` 返回的目录，用 `json.open(path .. 'settings.json')` 读写；Mod 自带数据文件用 `scriptmanager.getModSourcePath(GLOBAL_KEY)` 读取，**Mod 目录视为只读**（不被备份）（`:239-338`）。
- **事件**：`repeat-util.scheduleEvery(GLOBAL_KEY, 1000, 'ticks', fn)` 做定时（可按 frames/ticks/days/months/years）；`eventful` 是“事件发生才回调”的模块，如 `eventful.onProjItemCheckMovement[GLOBAL_KEY] = function(projectile) … end`、`eventful.onReactionComplete[GLOBAL_KEY] = handler`；文档明确警告“不要无节制地每 tick 检查，回调太频繁会显著拖慢游戏”，且“同一 key 只能注册一个回调；多个回调之间不保证调用顺序”（`:344-402`）。
- **自定义 raw token**（`:404-470`）：raws 里写自定义 token（如 `[SIEGE_CROSSBOW_MOD_FIRE_RATE_MULTIPLIER:2]`），脚本用 `local customRawTokens = require('custom-raw-tokens')` 读取 token 值，再用 `eventful.onReactionComplete` 在反应完成时执行逻辑。**这是“声明式 raws + 脚本解释自定义 token”的桥**：数据作者在 raws 里声明意图，DFHack 脚本在事件点读取并实现行为——与自研“数据 DSL 声明 + 引擎内建解释器/受控钩子”同构。
- **C++ 插件与虚拟表拦截**：35 报告已详述 `VTableInterpose` 优先级链（`library/VTableInterpose.cpp:418`）、`CoreSuspender` 协作式锁、`EventManager` 轮询差分；本次不重复，仅强调其结论：显式事件点优于轮询启发式，闭源内存布局依赖不可照抄。
- **twbt 的 overrides**（S27 `README.md:65-120`）：`data/init/overrides.txt` 中用 `[TILESET:font.png:fullscreenfont.png:Id]` 注册 tileset，用 `[OVERRIDE:Tile:Kind:Id:Type:Subtype:Tileset:NewTile:NewFg:NewBg:MatFlag:Mat1:Mat2:Mat3]` 覆盖物品/建筑图块（`Kind` 为 `B`/`I`，`NewTile` 支持 `R/A/S:NumTiles:...` 的随机/随机动画/同步动画多帧集，材质限定如 `INORGANIC:IRON`/`PLANT:MANGO:WOOD`）；**带 `MatFlag`/`Mat1:Mat2:Mat3` 的规则必须排在不带材质的同类规则之前**，否则不生效。这是“按属性匹配 + 顺序敏感”的图形覆盖规则表，对自研“图块/精灵覆盖规则”有参考价值（但应改为显式优先级字段，不依赖行序）。
- **`df-ai`**（S28）：DFHack 插件（`enable df-ai` 启动，`dfhack-config/df-ai.json` 配置，Wiki 列控制台命令），自述“不处理已开局的堡垒，但可接管 df-ai 存档与新 embark”——典型的“插件 + 配置文件 + 显式启用 + 已知边界”分发形态。
- **`df-structures`**（S29）：用 XML 结构 IDL（字段顺序即布局，仅绝对地址在 `symbols.xml`）取代手写 offset，被 DFHack 用来生成 C++/Lua 反射——是“元数据单一事实源”的另一实证（35/36 报告已深挖）。

### 4.4 DFHack/raws 的避坑与启示

- **raws 没有“字段级补丁”**：只有“追加 token（SELECT）”与“切除重建（CUT）”，且 token 的叠加语义不统一；跨 Mod 编辑同一对象极易互相覆盖。自研不能只提供“整份覆盖/追加 token”两种粒度，必须有字段级 `Merge/Replace/Append/Remove`。
- **Mod 是世界的属性且不可关闭**：DF 在创建世界时固化 Mod 列表并复制到 `installed_mods`；改文件要删副本或升版本号——对自研的启示是“世界存档记录 mod 列表 + content_hash；读档时校验，不匹配给出显式修复流程（更新/继续/移除）”，而不是静默加载。
- **“脚本 Mod 是否激活”与“raws Mod 是否激活”分离**（`scripts_modinstalled` vs `scripts_modactive`）：自研可借鉴为“全局扩展（UI/工具/调试）随 Mod 安装即可用”与“世界扩展（内容/规则）随世界启用”两级。
- **自定义 raw token + 事件**是 DFHack 最值得抄的模式：数据声明意图、脚本在事件点读取；自研应把 token 白名单化（schema 校验）并由引擎内建解释器执行，而不是让脚本任意解析 raws。
- **开发期 script-paths `+` 前缀**：自研可用 `--mod-path <dir>` 覆盖搜索路径，无需复制到 Mod 目录即可调试（比 WorldBox 的 Roslyn 运行时编译安全得多）。

---

## 5. RimWorld 开源 Mod/框架

RimWorld 本体闭源，但它的 Mod 规范与开源框架（Harmony、HugsLib、Vanilla Expanded Framework）公开且成熟，是“XML Def + XML Patch + C# 程序集”三件套的典范。

### 5.1 目录结构、`About.xml` 与版本目录

RimWorld Wiki “Mod folder structure”（S34）给出的标准目录：

```
Mods/MyModFolder
├ About/            # About.xml（必需）、Preview.png（建议 640×360、<1 MB）、ModIcon.png（1.5+，32/64）
├ Assemblies/       # 预编译 DLL，自动加载
├ Defs/            # 所有 XML Def；子目录与文件名随意
├ Languages/        # 本地化（含程序化命名词库）
├ Patches/          # PatchOperations XML
├ Sounds/
└ Textures/
```

- **`About/About.xml`** 是唯一必需文件；核心字段在 VEF 的实例（`raw/vef_about.xml`）中可见：`<name>`、`<author>`、`<description>`、`<packageId>OskarPotocki.VanillaFactionsExpanded.Core</packageId>`、`<supportedVersions><li>1.0</li>…<li>1.7</li></supportedVersions>`、`<modDependencies><li><packageId>brrainz.harmony</packageId><displayName>Harmony</displayName><downloadUrl>…</downloadUrl><steamWorkshopUrl>…</steamWorkshopUrl></li></modDependencies>`、`<loadAfter><li>Ludeon.RimWorld</li>…<li>brrainz.harmony</li></loadAfter>`、`<incompatibleWith><li>hatena.RangeAnimalFramework</li></incompatibleWith>`、`<modIconPath IgnoreIfNoMatchingField=\"True\">UI/VELogo</modIconPath>`。HugsLib README（S31）进一步示范了 `<loadAfter><li>UnlimitedHugs.HugsLib</li></loadAfter>` 与 `modDependencies` 同时声明。
- **版本目录**：在 Mod 根放 `1.4/`、`1.3/`… 与 `Common/`，每个版本目录可含 `Assemblies/Defs/Languages/Sounds/Patches/Textures`；RimWorld 1.1+ 加载“第一个与当前版本兼容的版本目录”+ `Common/` + 根目录直系文件夹；**同一相对路径的文件会互相覆盖，最具体的版本目录优先**（`Defs/MyFile.xml`、`Common/Defs/MyFile.xml`、`1.4/Defs/MyFile.xml` 只有最后一个被读）。Wiki 明确建议“不要声明你没有逐版本实测过的 supportedVersions”。
- **`LoadFolders.xml`**（可选，放 Mod 根）用 `<loadFolders><v1.4><li>/</li><li>1.4</li><li IfModActive=\"Ludeon.RimWorld.Ideology\">Ideology/1.4</li><li IfModActive=\"CETeam.CombatExtended\">CombatExtended/1.4</li></v1.4>…` 显式列出每个游戏版本要加载的目录，并可按 `IfModActive` / `IfModNotActive` 条件加载 DLC 或其它 Mod 的兼容目录。**这是“版本 × 已装 Mod”二维目录选择**，与 CDDA 的 `mod_interactions` 是同一需求的两个解法。

### 5.2 XML Def 继承与 PatchOperations

**Def 继承**（VEF `1.6/Defs/TerrainDefs/TerrainDefs.xml`，`raw/vef_terraindefs.xml`）：`<TerrainDef Name=\"VEF_DevTerrainBase\" Abstract=\"True\">` 定义抽象基；`<TerrainDef ParentName=\"VEF_DevTerrainBase\"><defName>VEF_NullTerrain</defName>…</TerrainDef>` 继承；`<TerrainDef Name=\"VEF_PrefabBorderBase\" ParentName=\"VEF_DevTerrainBase\" Abstract=\"True\">` 多级抽象；子 Def 可覆盖父字段（`tags`、`texturePath`、`color`）。列表字段默认“继承父列表 + 追加”；要**替换**继承来的列表须写 `Inherit=\"False\"`（RimWorld Wiki PatchOperations “Tips and Tricks”段）。

**PatchOperations**（S33）：补丁文件放 `Patches/`，根为 `<Patch>`，每条 `<Operation Class=\"PatchOperationXxx\">` 用 `<xpath>`（XPath 针对“解析后的 XML 文档结构”，不是文件路径）定位，`<value>` 给新节点。Wiki 列出的操作类型：

| 类别 | 操作 | 语义/注意 |
|---|---|---|
| 节点 | `PatchOperationAdd` | 把 `value` 作为**子节点**加入（默认 `Append`，可 `<order>Prepend</order>`）；不会覆盖已有同名节点，若在非列表节点上重叠会加载报错 |
| 节点 | `PatchOperationInsert` | 把 `value` 作为**兄弟节点**插到目标节点之前（默认 `Prepend`，可 `Append`）；极易与 Add 混淆 |
| 节点 | `PatchOperationRemove` / `PatchOperationReplace` | 删除/替换选中的节点（可用 `/text()` 只替换文本、保留属性） |
| 属性 | `PatchOperationAttributeAdd/Set/Remove` | 增（仅当不存在）/设（覆盖）/删属性 |
| 组合 | `PatchOperationSequence` | 依次执行 `operations`，**任一失败即中止** |
| 条件 | `PatchOperationFindMod`（`mods` + `match/nomatch`）、`PatchOperationConditional`（`xpath` + `match/nomatch`）、`PatchOperationTest` | 按“某 Mod 是否存在 / 某节点是否存在”分支；`FindMod` 用 Mod 显示名匹配 |
| 特殊 | `PatchOperationAddModExtension`、`PatchOperationSetName`、自定义 `Class` | 给 Def 加 `ModExtension` 挂 C# 数据；改名；可继承 `PatchOperation` 写自定义操作 |

**执行时机**（Wiki 原文）：补丁在**所有 XML Def 载入内存之后、按 Mod 列表顺序**执行；**在 Def 继承展开之前**执行——因此不能直接 XPath 定位“从父 Def 继承来的标签”，但改父 Def 会影响所有子 Def。VEF 的两个真实补丁展示了条件与顺序写法：`StatPatches.xml`（`raw/vef_statpatches.xml`）用 `PatchOperationConditional` 判断 `Defs/StatDef[defName=\"RangedWeapon_Cooldown\"]/parts` 是否存在：存在则 `match` 里向 `parts` 追加 `<li Class=\"VEF.Weapons.StatPart_Ammo\" />`，不存在则 `nomatch` 里先建 `parts` 再放同一个 `li`；`TerrainTagPatches.xml`（`raw/vef_terraintagpatches.xml`）用 `PatchOperationFindMod`（mods=`Vanilla Factions Expanded - Insectoids 2`）的 `nomatch` 分支包住 `PatchOperationSequence`，序列内再用 `PatchOperationConditional` 逐个检查 `Defs/TerrainDef/tags[li=\"VFEI2_Creep\"]` 等标签是否存在，存在才向 `Defs/PawnKindDef[@Name=\"InsectKindBase\"]/moveSpeedFactorByTerrainTag` 追加 `<li><key>…</key><value>4.75</value></li>`——注释说明“只在相关地形标签存在时打补丁，避免别的 Mod 复用该标签时误伤；这样不用去改 VFE-I2”。

**常见坑**（S33 “Common Issues / Troubleshooting”）：XPath 与 XML 节点**大小写敏感**，建议复制 `defName`；畸形 XML（未闭合/错配）会让解析器整体崩溃，表现为启动黑屏或 “Recovered from a fatal error” 并**移除所有活动 Mod**；`Insert` 是加兄弟、`Add` 是加子节点；除 `<li>` 外同级节点必须唯一，重复 `Add/Insert` 会红字报错并导致该 Def 加载失败；多目标用 `or` 谓词优于写多条操作。

### 5.3 代码框架：Harmony、HugsLib、Vanilla Expanded Framework

- **Harmony**（S30，v2.4）：运行时对 .NET/Mono 方法打补丁的库，支持 Prefix/Postfix/Transpiler/Finalizer/IL 处理器，**保留原方法、多补丁可共存、运行时生效且不改文件**（依赖 MonoMod.Core）。RimWorld 中 Harmony 本身作为一个独立 Mod（`brrainz.harmony`）被依赖；WorldBox 的 NML 与逐鹿/中文名也用它。**对自研**：Harmony 解决的是“不能改宿主源码”的问题；自研有源码，应把扩展点做成一等接口（既有 F5 裁决）。
- **HugsLib**（S31）：面向 RimWorld 的共享库，README 强调“必须由玩家单独安装，库程序集不要随你的 Mod 分发；依赖 Harmony”。提供：① `BaseMod` 基类与生命周期事件 `Initialize, DefsLoaded, Tick, Update, FixedUpdate, OnGUI, WorldLoaded, MapGenerated, MapComponentsInitializing, MapLoaded, MapDiscarded, SceneLoaded, SettingsChanged`；② 持久化 Mod 设置（存用户目录，接入原版 Mod Settings 菜单）；③ Mod 更新公告（每版本一次，支持图片与格式）；④ 日志发布（Ctrl+F12 上传日志，**附带运行中的 Mod 列表/版本与全部活动 Harmony 补丁清单**）；⑤ `UtilityWorldObjects`：README 明言“自 A16 起 MapComponents 不再是可靠的存档数据存放方式，UWO 是替代品”；⑥ 自定义 tick 调度（支持延迟回调与**非标准间隔的周期 tick，并把周期 tick 均匀分散到时间轴上以降低性能尖峰**）；⑦ 语言切换后自动重启游戏等工具。**可迁移点**：生命周期事件命名、把“已加载 Mod + 补丁清单”纳入诊断报告、周期任务均匀错峰（对应自研“按实体/按国分帧”）。
- **Vanilla Expanded Framework（VEF）**（S32）：RimWorld 最大的开源 Mod 框架之一，`About.xml` 的 `packageId` 为 `OskarPotocki.VanillaFactionsExpanded.Core`，依赖 `brrainz.harmony`，`loadAfter` 列出原版与 DLC；仓库按 `1.0…1.7/` 版本目录组织，每个版本目录含 `Assemblies/Defs/Patches/Textures`，根有 `About/`、`Languages/English/Keyed`、`Source/`、`Textures/`。README 提醒“1.6 做了大量命名空间变更，许多依赖它的 XML 与 C# Mod 会坏”，并指向 wiki 的 `16Changes` 清单——**框架自身的大版本破坏性变更必须有迁移说明**。VEF 的 Defs 覆盖 `Abilities/ApparelLayerDefs/DamageDefs/HediffDefs/JobDefs/MentalStateDefs/PawnRenderTreeDefs/RulePackDefs/Scenarios/Sites/StatDefs/StorytellerDefs/TerrainDefs/ThingDefs_*/ThinkTreeDefs/WorkGiverDefs/WorldObjectDefs…`，Patches 覆盖 `AnimalBehaviours/AnimalGenes/Biotech/Core/CustomSettlementGeneration/Ideology/MVCF/Misc/Royalty`——**“Defs 按内容类型分目录、Patches 按被补丁对象分目录”**的规模化管理范式。

### 5.4 RimWorld 生态的避坑与启示

- **补丁 ≠ 覆盖**：RimWorld 的 PatchOperation 让多个 Mod 可以安全地改同一个 Def；但“补丁在继承展开前执行”意味着作者必须理解 Def 继承与补丁的先后（自研应把“继承展开”与“补丁应用”的顺序写进规范，并提供 `patch` 可针对 `resolved` 字段的显式阶段）。
- **XML 畸形会导致“全 Mod 被移除”**：这是最贵的报错方式；自研的 RON 解析必须逐文件隔离错误，并给 `(mod, file, line, col)`，绝不因一个文件错误清空全部 Mod。
- **`LoadFolders.xml` 的 `IfModActive/IfModNotActive` 是跨 Mod 兼容的标准答案**：比 CDDA 的目录名匹配更灵活，且可按游戏版本切换；自研可在 `mod.ron` 里用 `load_if` 列表表达。
- **HugsLib 的“日志附 Mod 与 Harmony 补丁清单”**应成为自研诊断报告的默认内容（对应 PoliticalWorld 的 `GetSupportReport`）。
- **VEF 的大版本命名空间变更**提醒：框架 API 必须 SemVer，破坏性变更要有迁移文档与兼容层（PoliticalWorld 的 `API_VERSIONING.md` 是正面样本）。

---

## 6. KeeperRL / Mindustry / Starsector / Songs of Syx / Stellaris / CK3

### 6.1 KeeperRL：文本 DSL 与二进制存档同构 + 目录叠加 Mod

- **Mod 位置与元数据**：`main.cpp:360` 把 `modsDir` 设为用户目录下的 `game_config` 子目录；每个 Mod 是 `modsDir` 下的一个子目录，内含与 `data_free/game_config/` 同名的文本配置（`creatures.txt`、`spells.txt`、`biomes.txt`、`buffs.txt`、`items.txt`、`furniture.txt`、`technology.txt`、`names.txt`…，共 38 个文件）以及 `translations/`；元数据是 `version_info`（三行：`steamId`、`version`、`compatibilityTag`）与 `details.txt`（`author`、`description`），外加 `preview.png`（`main_loop.cpp:536-568, 648-668`）。
- **硬版本兼容**：`getLocalModVersionInfo`（`main_loop.cpp:536-546`）读取 `version_info`，仅当 `compatibilityTag == modVersion`（`appconfig.txt` 中 `\"mod_version\" \"Alpha37\"`）才返回有效信息，否则返回 `none`——**不兼容的 Mod 在列表里直接不可见**，而不是加载后报错。这是“硬 tag 兼容”的最激进形态；自研可取其“显式不兼容判定”，但应给出原因（类似 `RefuseReason`）。
- **目录叠加与合并**：`MainLoop::getGameConfig(modNames)`（`main_loop.cpp:921-924`）返回 `GameConfig(concat({getVanillaDir()}, mods 目录…))`，`GameConfig::readObject`（`game_config.h:52-69`）对每个配置名 `X.txt` 收集所有目录中存在的同名文件路径，交给 `PrettyPrinting::parseObject` → `PrettyInputArchive` 把所有文件拼成一个输入流（`pretty_archive.cpp:271-284`，非空文件名列表时外层包 `{ }`）再整体解析。**语义**：后出现的目录（Mod）可以覆盖或 `append` 前者的定义；同名定义按 `Def` 规则合并。
- **文本 DSL**（`pretty_archive.cpp` + `data_free/game_config` 实例）：`#` 到行尾为注释（引号外）；字符串用双引号；`key = value` 与 `{ … }` 块；`Def NAME args … End` 宏（`parseDefs`，`:130-165`：不允许嵌套定义、重复定义报 `\"… defined more than once\"`、缺 `End` 报 `\"Definition lacks an End token\"`）；继承与追加：`\"FOREST\" inherit \"GRASSLAND\" { … wildlife = append { count = { 6 } } }`（`biomes.txt:83-105`）、`\"MOUNTAIN\" inherit \"GRASSLAND\"`（`:132`）、`\"structure\" inherit \"structure_without_reinforce\" append` 与 `\"structure\" modify append Stairs()`（`build_menu.txt:45-63, 91-92`）；错误消息如 `\"Can't append to value that wasn't inherited\"`、`\"Value defined twice: \\\"…\\\"\"`、`\"No member named \\\"…\\\" in structure\"`、`\"Field \\\"…\\\" not present\"`（`:378-430`）；`KeyVerifier` 记录跨表引用键并在解析后统一核对（`content_factory.cpp:329-360`）。法术/效果是可组合的表达式 DSL：`\"healing\" { symbol = \"❤️\" effect = Heal { FLESH } cooldown = {10 31} sound = \"SPELL_HEALING\" }`，`\"advanced healing\" { upgrade = \"healing\" effect = Name SPELLS_ADVANCED_HEALING_EFFECT Heal { FLESH } range = 1 targetSelf = true … }`，`\"group healing\" { effect = Name … Area 2 Filter Not Enemy Heal { FLESH } … }`（`spells.txt:1-40`）。**同一 `serialize()` 同时服务文本配置与二进制存档**（既有 07 报告），结构体即 schema，零漂移。
- **失败处理**：`createContentFactory`（`main_loop.cpp:926-953`）在 Mod 数据加载出错时 `USER_INFO << \"Error loading mod \\\"…\\\": \" << *err << \"\\n\\nUsing vanilla game data\"`，然后回退到 vanilla；Release 下 vanilla 加载失败才 `USER_FATAL`。**取舍**：对玩家友好（不炸游戏），但会静默丢弃 Mod（仅有日志）；自研的 `--mods.lax` 可参考这种“告警 + 回退”，默认仍应严格。
- **启示**：KeeperRL 证明“文本配置与存档同构 + 目录叠加 + inherit/append”可以用很少的机制支撑 268 生物/284 家具/153 物品/117 法术的内容量（07 报告统计）；其 `Def…End` 宏与 `KeyVerifier` 对自研 RON DSL 的“跨表引用校验”有直接参考价值；但“不兼容 Mod 直接不可见”“失败回退 vanilla”都缺可解释性，自研应输出原因与修复建议。

### 6.2 Mindustry：`content/<type>/` + `scripts/` + `patches/` 的三段式

Mindustry 的 Mod 目录与加载器（`core/src/mindustry/mod/Mods.java`、`Mod.java`、`Scripts.java`、`ContentParser.java`）是“数据、脚本、补丁”分层的清晰样本：

- **清单**：`metaFiles = {\"mod.json\", \"mod.hjson\", \"plugin.json\", \"plugin.hjson\"}`（`Mods.java:36`），根目录含其一才被识别为 Mod（`:519`）。`ModMeta`（`:1411-1440`）字段：`name`（去颜色后的显示名）、`internalName`（小写、空格转 `-`）、`minGameVersion`（默认 `\"0\"`）、`displayName`、`author`、`description`、`subtitle`、`version`（默认 `\"0\"`）、`main`（Java 主类）、`repo`、`dependencies`、`softDependencies`、`hidden`（仅服务端/客户端、不能加内容）、`java`、`iosCompatible`、`texturescale`、`pregenerated`、`contentOrder`（按内容名指定加载顺序）、`legacyCompatible`；另有 `isBlacklisted()` 对已知问题 Mod 做名字/版本黑名单（`:1436-1440`）。
- **依赖与顺序**：`orderedMods()`（`:610-620`）只取已启用 Mod，`resolveDependencies(...).orderedKeys()` 给出拓扑顺序；缺失依赖记入 `missingDependencies` 并在 UI 弹窗提示（`:591-601, 725-733`）。
- **目录约定**：`specialFolders = {\"bundles\", \"sprites\", \"sprites-override\", \".git\"}`（`:48`）；其余目录进入文件树。`content/<ContentType 目录名>/`（同时兼容旧的复数目录名，如 `weather`/`weathers`、`status`/`statuses`）放 `.json`/`.hjson`；`scripts/` 放 JS；`patches/` 放数据补丁；`bundles/bundle*.properties` 放本地化；`sprites/` 与 `sprites-override/` 放贴图（打包进图集，按路径分页：`blocks/environment`、`rubble`、`ui`、其余 main；带 `bleed`；若路径已以类别前缀开头如 `block-modname-content-full` 则不再加 Mod 前缀，`:384-452`）。
- **加载阶段**（`:803-956`）：① `loadScripts()`：每个启用 Mod 若有 `scripts/`，仅一个 `.js` 就用它，否则用 `scripts/main.js`；`content.setCurrentMod(mod)` 后 `scripts.run(mod, main)`，异常 `Log.err(\"Error loading main script @ for mod @.\")` 或 `\"No main.js found for mod @.\"`；② `loadContent()`：先让类 Mod 的 `mod.main.loadContent()`（`hidden` 跳过），再扫描所有 `content/<type>/` 的 json/hjson，`contentOrder` 指定的文件先加载，其余 `LoadRun` 按 `mod.name` 再 `file.name` 排序；③ `loadModPatches()`：每个 Mod 的 `patches/*.json|hjson` 排序后交给独立的 `DataPatcher` 应用，失败 `Log.err(\"Failed to apply patches from mod …\")`；④ `buildFiles()` 合并 `bundles/bundle*.properties` 到 `I18NBundle` 链（按 locale 与父 bundle 依次 `PropertiesUtils.load`，失败逐文件 `Log.err(\"Error loading bundle: …\")`）。
- **脚本沙箱**：`Scripts.java:19-46` 用 Rhino `Context` + `ImporterTopLevel`，`require` 以 `.setSandboxed(true).createRequire(context, scope).install(scope)` 安装；先执行内置 `scripts/global.js`；`run(mod, file)` 设置全局 `modName`/`scriptName` 后把脚本包进 `(function(){'use strict'; … })();` 执行（`:94-100`）；`hasErrored()` 让 UI 提示 “@mod.scripts.disable”。**注意**：沙箱只是 `require` 层面的，脚本仍与游戏同进程（无内存/时间上限）；这与既有“脚本只作 P3 可选、必须限时限调用”的裁决一致——Mindustry 的 JS 沙箱不可直接照抄为安全边界。
- **Java 侧扩展点**：`Mod` 抽象类（`Mod.java:8-50`）提供 `getConfigFolder()/getConfig()`（`mods/<name>/config.json`）、`init()`、`loadContent()`、`packSprites(MultiPacker)`、`registerServerCommands/registerClientCommands`。类 Mod 与脚本 Mod 可并存；`contentOrder` 解决“同一 Mod 内内容互相引用时的声明顺序”。
- **严格引用报错**：`ContentParser.java:498-515` 在解析内容引用时先按 `prefix + name` 找、再按裸 `name` 找，找不到就抛 `\"No content found with name '…'.\\nMake sure '…' is spelled correctly, and that it really exists!\\nThis may also occur because its file failed to parse.\"`——**把“拼错”与“目标文件解析失败”都写进错误信息**，这是数据驱动引擎报错文案的范本。
- **内容 ID 空间**：既有 12 报告指出 `ContentType` 枚举顺序即内容 ID 空间（源码注释 “Do not rearrange, ever!”），内容资产以 32 字节 SHA-256 哈希随地图/存档/联机按需下发（`NetworkIO.java:120-133`）；`DataPatcher` 作者自述“awful/POC”。自研应使用稳定字符串 ID + 内容哈希，不复制枚举下标 ID。

### 6.3 Starsector：`mod_info.json` + `data/` 镜像目录 + `jars/`

Starsector 闭源，但 Mod 目录与描述符公开（S50/S51）：

- `mod_info.json`：`id`、`name`、`author`、`version{major,minor,patch}`、`description`、`gameVersion`（精确到游戏版本号，如 `0.98.5a-RC10`）、`totalConversion`、`jars`（相对路径的 jar 列表）、`dependencies:[{id,name}]`、`modPlugin`（Java 入口类全名）；库型 Mod 用 `utility: \"true\"`（LazyLib）。文件里允许 `#`/`#//` 行内注释（LazyLib 实例）。Nexerelin 的 `jars:[\"jars/ExerelinCore.jar\"]`、`modPlugin:\"exerelin.plugins.ExerelinModPlugin\"`、`dependencies` 指向 `lw_lazylib` 与 `MagicLib`。
- 目录：`data/` 下按内容类型分 `hulls/`、`weapons/`、`variants/`、`world/factions/`、`config/`（`settings.json`、`modSettings.json`、`LunaSettingsConfig.json`、`sounds.json`、`planets.json` 等）、`strings/`、`campaign/`、`characters/`、`hullmods/`、`lights/`、`shipsystems/`、`console/`；另有 `jars/`、`graphics/`、`sounds/`。**`data/` 与游戏本体的 `data/` 同构**（镜像目录），加载器把各 Mod 的 `data/` 合并；CSV/JSON 表（如 `data/world/factions/default_ship_roles.json`、`data/strings/strings.json`）按行/键合并或覆盖。**加载器内部合并语义未在本次取证范围内**（闭源，标注 `[未验证]`），可确认的只有文件组织与描述符字段。

### 6.4 Songs of Syx：版本目录 + `_Info.txt` + “整文件覆盖 / 单键覆盖 / `_IgnoreVanilla`”

官方文档仓库 `songsofsyx/documentation` 的 readthedocs 正文为空（S53），实际可用的公开资料是社区维护的 V71 指南（S52，`[社区文档]`）：

- **目录**：`Mod Name/{V71/{assets, campaigns, examples, saves, script}, _Info.txt}`；`V71` 必须是游戏主版本（大写 V，`v71` 不行）；自 71.92 起可用 `V71_92` 形式的小版本目录，一个 Mod 可同时含 `V68/V69/V71/V71_92`。`assets/` 镜像游戏 `base/data.zip/data` 的结构（`assets/init/race/HUMAN.txt`、`assets/init/room/...`、`assets/sprite/...`、`assets/text/...`）。
- **`_Info.txt`**：`VERSION: \"1.0.0\", GAME_VERSION_MAJOR: 70, GAME_VERSION_MINOR: 32, NAME: \"…\", DESC: \"…\", AUTHOR: \"…\", INFO: \"…\",`，可选 `TEXTURE_CACHE_SIZE`（指南称默认 4069 bytes、最大 16384）；文件名必须精确 `_Info.txt`（Windows 隐藏扩展名易写成 `_Info.txt.txt`）。
- **三种覆盖粒度**：① **整文件覆盖**：同相对路径放同名文件并在其中写 `__OVERWRITE: true,`（V71 起必需）；② **单键覆盖**：同相对路径放一个只含被改键的文件，如 `CANTOR.txt` 里只写 `PLAYABLE: true,`；③ **新增**：放新文件（如 `YOUR_RACE.txt`）。另可在某目录放 `_IgnoreVanilla.txt` 让游戏忽略该目录下全部 vanilla 文件（“只留我的种族”）。**这是本次看到的最简洁的“字段级覆盖 + 目录级排除”设计**，与 RON overlay 的 `Replace/Merge` 与 `when` 非常接近。
- **配置语法**：`KEY: value,`；嵌套 `POPULATION:{ CLIMATE:{ COLD: 1.0, }, },`；键用 `.` 表示层级（`POPULATION.CLIMATE.COLD`）；`BOOST: { RELIGION_CRATOR>ADD: -1.0, PHYSICS_RESISTANCE_COLD>MUL: 2.0, }`，即 `{BOOSTER_KEY}>{ADD|MUL}: 数值`；社区文档为每个键给出类型/必填/默认/最小/最大/说明（`doc/config/race.md`、`general.md`）。**启示**：`ADD/MUL` 后缀式修正器值得在自研的数值补丁里采用（`Patch::Relative{op: Add|Mul}`），比“覆盖成最终值”更利于多 Mod 叠加。
- **脚本**：Java；实现 `script.SCRIPT` 的类会被加载并在新游戏“Scripts”列表中出现，须提供 `SCRIPT.SCRIPT_INSTANCE`；`initBeforeGameInited()` 里可 `IDebugPanel.add(\"Copy Stuff\", () -> …)` 注册开发者工具命令；日志用 `GAME.Notify`、`LOG.ln`、`LOG.err`。`script/` 目录放 `*.jar`。**启示**：Mod 的代码入口是显式接口 + 显式注册表（不是扫描所有类），且“是否启用该脚本”由玩家在新游戏时选择——与自研 `wb_script` 的“按世界启用、显式注册”一致。

### 6.5 Stellaris 与 CK3：Paradox 脚本生态

**Stellaris**（S56/S57）：
- 描述符 `descriptor.mod`：`name`、`version`、`tags={ \"Gameplay\" … }`、`picture=\"thumbnail.png\"`、`supported_version=\"v4.6.*\"`、`path=\"mod/…\"`、`remote_file_id=\"819148835\"`（Workshop ID）。模板仓库另有 `OVERRIDE.txt` 记录版本本地化键与额外本地化文件（`extra_loc_files_to_update={…}`、`version_loc_key=\"test_mod_version\"`）供部署 Action 自动改版本号。
- Mod 目录：`common/`、`events/`、`gfx/`、`interface/`、`localisation/<language>/`（`english/ simp_chinese/ french/ …`）、`sound/`、`thumbnail.png`。事件脚本是 Paradox 脚本：`namespace = planet_destruction`；`carrier_event = { id = planet_destruction.500 hide_window = yes is_triggered_only = yes immediate = { from.owner = { country_event = { id = planet_destruction.501 } } if = { limit = { OR = { … } } … } } }`（`raw/stellaris_event_sample_PD.txt`）。本地化是 `localisation/<lang>/*.yml`（`l_english:` 键值）。Planetary Diversity 的 events 目录里可见 `!vanilla_*_fix.txt` 这类以 `!` 开头的文件名（如 `!_vanilla_planet_destruction_events_fix.txt`），`[推断]` 用于让补丁文件排在 vanilla 同名/同命名空间之前并覆盖原事件；社区常用文件名前缀（`!`、`zz_`）控制加载顺序——**这是“用文件名排序当加载顺序”的典型，可读性差，自研不应采用**。
- 开发工具：CWTools（VS Code 插件，基于游戏路径的 schema 校验）与 AMPL 语法高亮（S56 模板 README 推荐）。

**CK3**（S54/S55）：
- 描述符 `descriptor.mod`：`version=\"0.0.0\"`、`supported_version=\"1.18.0.*\"`、`name=\"My CK3 Mod\"`、`tags={ \"Gameplay\" \"Fixes\" }`；发布用 `<mod>.mod`（RICE：`version=\"1.8.0\"`、`supported_version=\"1.20.*\"`、`path=\"mod/RICE\"`、`remote_file_id=\"2273832430\"`）。
- 目录（RICE 实例）：`common/`、`events/`、`gfx/`、`gui/`、`history/`、`localization/`、`map_data/geographical_regions/`、`music/`、`descriptor.mod`、`thumbnail.png`、`ck3-tiger.conf`。`ck3-mod-base` 的文档（S54）把仓库分为 `mod/`（新内容与元数据，永远覆盖 `base/game/`、不参与 vanilla 合并）与 `base/game/`（对 vanilla 文件的修改，可随 CK3 更新自动合并，只打包改动文件）——**“新内容”与“改 vanilla”在仓库层分开**，对自研的“官方内容仓库 vs Mod 仓库”有启发。
- 事件脚本（`raw/ck3_event_sample_RICE.txt`）：`namespace = RICEmisc`；`RICEmisc.0010 = { type = character_event title = RICEmisc.0010.t desc = { triggered_desc = { trigger = { root = scope:host } desc = RICEmisc.0010.desc.host } desc = RICEmisc.0010.desc.not_host } theme = faith override_background = { reference = terrain } left_portrait = { character = root animation = bored } immediate = { scope:activity.activity_host = { save_scope_as = host } capital_province = { save_scope_as = home } } option = { name = RICEmisc.0010.a show_as_tooltip = { current_travel_plan = { cancel_travel_plan = yes } } } }`。**特点**：事件、触发条件、作用域、选项与本地化键全部是脚本；`ck3-tiger.conf`（`raw/ck3_tiger.conf`）是社区静态校验器 ck3-tiger 的配置文件，用 `filter { show_vanilla = no show_loaded_mods = no trigger { severity >= Warning confidence >= Reasonable NAND { key = missing-item text = \"…\" } … } }` 过滤误报——**“可配置的误报抑制”是大型脚本 Mod 能持续通过静态检查的关键**，对自研校验器的“误报白名单/按规则抑制”有直接参考。
- Paradox 官方 wiki 本次被 JS 挑战拦截（S58），故加载顺序、错误日志（`error.log`）等细节未取证，不写结论。

### 6.6 六个“非 WorldBox”生态的横向一句话

| 生态 | 内容载体 | 补丁/覆盖 | 版本机制 | 脚本/代码 | 最值得抄的一点 |
|---|---|---|---|---|---|
| KeeperRL | 同名文本配置按目录叠加 | `inherit`/`append`/`modify append` | `version_info` 硬 tag | 无 VM（C++ 内置 Effect 组合子） | 文本配置与存档同构 + `KeyVerifier` 跨表校验 |
| Mindustry | `content/<type>/*.hjson` | `patches/` + `DataPatcher` | `minGameVersion` + `legacyCompatible` + 黑名单 | Rhino JS（沙箱 `require`）+ Java `Mod` | 目录即类型、严格引用报错、`contentOrder` |
| Starsector | `data/` 镜像目录 JSON/CSV | 合并/覆盖（内部未验证） | `gameVersion` 精确匹配 | Java `modPlugin` + `jars` | 描述符 + `data/` 镜像 + 依赖 `{id,name}` |
| Songs of Syx | `V71/assets/init/...` 文本 | 整文件 `__OVERWRITE` / 单键覆盖 / `_IgnoreVanilla` | `V71`/`V71_92` + `GAME_VERSION_MAJOR/MINOR` | Java `SCRIPT`/`SCRIPT_INSTANCE` | 字段级覆盖与目录级排除的极简语法；`>ADD/>MUL` 修正器 |
| Stellaris | `common/ events/ localisation/` | 文件覆盖 + 文件名前缀排序 | `supported_version` 通配 | 无（脚本即数据） | `descriptor.mod` 的 `remote_file_id`/`path`；CWTools |
| CK3 | `common/ events/ localization/ gfx/ gui/ history/` | 文件覆盖 | `supported_version` 通配 | 无（脚本即数据） | `ck3-tiger` 可配置静态校验；仓库分 `mod/` 与 `base/game/` |

---

## 7. 横向提炼：十二个维度的成熟做法与适用性判定

下表把 10 个生态按同一组维度对齐；最后一列给出对《新世界盒》的判定：**采用**（直接进入蓝图）/ **改造**（保留思想换实现）/ **不采用**（记录为反例）。

### 7.1 内容类型与文件布局

| 生态 | 布局规律 | 文件名是否即 ID | 优点 | 代价 | 对《新世界盒》 |
|---|---|---|---|---|---|
| WorldBox/NML | `Code/`（C#）+ `GameResources/` 镜像宿主路径 + `Locales/` + `default_config.json`；内容类型由 C# 库类决定 | 否（ID 写在 C# 字符串里） | 灵活、可写任意逻辑 | 内容即代码、无法静态校验、合并困难 | **不采用**（仅保留 `GameResources`/`Locales` 的路径约定思想） |
| CDDA | 任意子目录放任意 `type` 的 JSON；社区按 `items/ monsters/ monstergroups/ mapgen/ eoc/ dialogue/` 分 | 否（文件内 `id`/`abstract`） | 作者可自由拆分；类型由 `type` 字段分派 | 目录结构不约束，查找靠 `type` 与 `id` | **改造**：RON 用 `目录=类型` 为主、`kind` 字段兜底；允许自由拆文件 |
| DF raws | `objects/` + `graphics/`；文件前缀约定（`creature_*`、`entity_*`） | 否（`[CREATURE:ID]`） | 极简、文本可读 | token 语义不统一；无字段级补丁 | **不采用**（记录为“只有 token 追加/切除”的反例） |
| DFHack | `info.txt` + `graphics/objects/blueprints/` + `scripts_modactive[/internal]` + `scripts_modinstalled[/internal]` | 否 | 明确区分“世界激活脚本”与“安装即用脚本”；`internal/` 隐藏私有模块 | Lua 全权访问进程内存，无沙箱（仅禁部分库） | **改造**：Mod 内分 `global/`（工具/UI）与 `world/`（内容/规则）；私有模块目录不进命令面 |
| RimWorld | `About/ Assemblies/ Defs/ Patches/ Languages/ Sounds/ Textures/` + 版本目录 `1.4/`、`Common/` + `LoadFolders.xml` | 否（`defName`） | 目录语义清晰；补丁独立于 Def；版本/DLC 目录可切换 | 补丁用 XPath，学习成本高；畸形 XML 代价大 | **采用**：`defs/ patches/ lang/ assets/` 分离 + `load_if` 条件目录 |
| KeeperRL | 每个配置表一个同名 `.txt`（`creatures.txt`…），Mod 目录按同名文件叠加 | 否（`\"id\" { … }`） | 零学习成本；与存档同构 | 整表解析；同名文件合并顺序敏感 | **改造**：一类一文件可读性好，但自研用 RON 多文件 + 延迟解析 |
| Mindustry | `content/<ContentType 目录名>/<name>.hjson|json`、`scripts/`、`patches/`、`bundles/`、`sprites/`、`sprites-override/` | 是（文件名=内容名，可加 Mod 前缀） | 目录即类型、文件即 ID；可枚举可校验 | 同一 Mod 内需 `contentOrder` 解决互相引用 | **采用**：`content/<type>/<id>.ron`，ID 仍以文件内 `id` 为准（文件名仅建议） |
| Starsector | `data/{hulls,weapons,variants,world/factions,config,strings}` + `jars/` + `graphics/` | 否（文件内 `id`） | 与游戏本体数据目录同构，便于对照 | 合并语义不透明（闭源） | **改造**：提供 `wb dump-vanilla` 让作者看到与官方同构的目录 |
| Songs of Syx | `V71/assets/init/<类别>/<ID>.txt`（`race/ room/ resource/ …`） | 是（文件名=对象 ID，如 `HUMAN.txt`） | 极简；单键覆盖只需同名文件 | 键名靠文档表；无类型校验 | **采用**：`content/creatures/human.ron` 之类，文件名即建议 ID |
| Stellaris/CK3 | `common/<类别>/`、`events/`、`localisation/<lang>/`、`gfx/`、`gui/`、`history/` | 否（脚本内 `id`/`namespace.NNNN`） | 事件/本地化/界面分区清晰 | 脚本即数据，缺少 schema；靠外部 linter | **改造**：事件用数据 DSL 而非自由脚本；本地化按 `lang/` 分目录 |

**归纳**：成熟生态的目录设计只有两条主线——“**按内容类型分目录**”（Mindustry、CDDA 惯例、RimWorld Defs、KeeperRL 表文件）与“**按加载阶段/职责分目录**”（RimWorld 的 Defs/Patches、Mindustry 的 content/scripts/patches、DFHack 的 scripts_modactive/installed）。《新世界盒》应同时采用：`content/`（数据）、`patches/`（补丁）、`lang/`（本地化）、`assets/`（贴图/音频）、`rules/`（行为 DSL）、`ui/`（声明式界面，可选）、`global/`（仅工具类扩展，P3）。

### 7.2 继承/覆盖/补丁语法

| 生态 | 继承 | 字段级补丁 | 列表追加/删除 | 条件补丁 | 备注 |
|---|---|---|---|---|---|
| CDDA | `copy-from` + `abstract` + 延迟队列 | `relative`/`proportional`（数值增量/比例） | `extend`/`delete`（仅容器、仅已有 `copy-from`） | 无原生条件；用 `mod_interactions/<mod>` 目录 | 不支持时只 warning，易静默失效 |
| DF raws | 无（靠 `SELECT` 追加 token） | 无 | `SELECT` 追加 token / `CUT` 重建 | 无 | `CUT` 会覆盖别的 Mod 编辑 |
| RimWorld | `Name/Abstract/ParentName`；`Inherit=\"False\"` 覆盖列表 | `PatchOperationReplace/AttributeSet` | `PatchOperationAdd/Insert/Remove` | `FindMod`/`Conditional`/`Test` + `Sequence` | XPath 强但脆弱；补丁在继承展开前 |
| KeeperRL | `inherit \"X\"` | 字段赋值即覆盖 | `append`/`modify append` | 无（靠 Mod 目录顺序） | 不支持 `append` 非继承值时报错 |
| Mindustry | 无继承（内容对象字段默认值 + `ContentParser`） | `patches/` + `DataPatcher`（作者自述 POC） | 取决于补丁实现 | 无 | 补丁能力弱于其内容系统 |
| Songs of Syx | 无（同文件覆盖） | 同名文件只写改动键 | 无（整键替换） | `_IgnoreVanilla.txt` 目录排除 | 极简但不支持列表增量 |
| Stellaris/CK3 | 无（脚本即数据） | 文件覆盖 | 脚本内可 `add_…` 但非通用补丁 | 脚本 `trigger` | 无统一补丁语义 |
| **WorldBox/NML** | `AssetLibrary.clone`（C#） | 无（改字段靠 C#） | 无 | 无（靠代码 `if`） | 无数据层补丁 |
| **《新世界盒》目标** | `base` 单父/`mixins` 多父 + `abstract` | 闭集 `Patch{Replace,Merge,Append,Remove,Relative,When}` | `Append`/`Remove` 仅对列表/集合；标量报错 | `when: {mod_loaded, capability, field_eq, game_version}` | 每字段记来源；严格模式未知字段报错 |

**关键取舍**：RimWorld 的 XPath 补丁表达力最强但作者必须懂 XPath 且对 XML 结构敏感；CDDA/KeeperRL 的“在对象内写 `extend/append`”更直观但不能独立成补丁包（不能由第三方 Mod 单独发补丁）。**自研建议“对象内继承（`base`）+ 独立补丁文件（`patches/*.ron`，按 `target` 定位）”双轨**：前者用于内容派生，后者用于跨 Mod 修改；`target` 用稳定 ID（`\"ns:id\"`）而不是路径表达式，避免 XPath 式脆弱。

### 7.3 加载顺序与依赖

| 生态 | 顺序决定 | 依赖声明 | 循环/缺失 | 条件加载 |
|---|---|---|---|---|
| WorldBox/NML | 启用计划拓扑 + UID 排序（31 报告） | `Dependencies`/`OptionalDependencies`（仅 UID，无版本） | 三色 DFS 查环；缺依赖阻断 | 可选依赖→编译宏；无运行时条件 |
| CDDA | 世界 `active_mod_order` 列表 | `dependencies`/`conflicts`/`core` | 缺失/迁移 id 弹窗；冲突仅声明 | `mod_interactions/<mod_id>/` 按已加载 mod 决定 |
| DF raws | 世界创建时玩家排序（建议放 vanilla 之后） | 无字段（README 说明） | 无 | 无 |
| DFHack | 脚本目录搜索顺序（`script-paths` `+` 优先） | 无 | 无 | `scripts_modactive` 仅世界激活时可用 |
| RimWorld | Mod 列表顺序 + `loadAfter/loadBefore` + `LoadFolders.xml` | `modDependencies`（`packageId`） | 由社区 Mod 管理器提示 | `IfModActive/IfModNotActive` 目录 |
| KeeperRL | `modsDir` 子目录名列表（玩家启用） | 无 | 兼容 tag 不符直接隐藏 | 无 |
| Mindustry | `orderedMods()` 依赖拓扑 | `dependencies`/`softDependencies` | 缺失记 `missingDependencies` 弹窗 | `hidden` 仅端侧 |
| Starsector | 启动器排序 + `dependencies` | `{id,name}` | 启动器提示 | `totalConversion` 等 |
| Stellaris/CK3 | 启动器排序 + 文件名前缀（`!`/`zz_`） | 描述符/启动器 | 启动器提示 | 无 |
| **目标** | 计划期拓扑（`depends` 版本范围求解）+ 同层按 `id` 字典序 | `depends:[{id, range}]`、`optional_depends`、`incompatible_with` | 计划期报错 + 回滚；缺可选依赖只禁用相关能力 | `load_if` / 补丁 `when.mod_loaded` |

**启示**：依赖图 + 事务式启用计划是 NML 的强项（31 报告），版本范围求解是自研新增；条件加载要学 RimWorld/CDDA，但用显式字段而非目录名/文件名前缀。

### 7.4 版本兼容

| 生态 | 游戏版本 | 宿主 API | 内容 schema | Mod 存档 |
|---|---|---|---|---|
| WorldBox/NML | `targetGameBuild`（未校验）；环境签名触发重编 | 无 ABI；publicized 程序集 | 无 `format` 字段（ChineseName 包自带 `format`/`version`/`requires`） | 无（`custom_data` 或旁路文件，CW 有 `cw_save_version`） |
| CDDA | `core` 标记；Mod 无 game version 字段 | — | `migrated_mods`/`removed_mods` 处理 id 迁移 | 世界保存 active mods 列表；旧档金样测试（18 报告） |
| DF raws | `NUMERIC_VERSION` ≥ `EARLIEST_COMPATIBLE_NUMERIC_VERSION` | — | 版本号变更触发重新安装副本 | Mod 不随存档；读档提示更新/缺失 |
| DFHack | 插件 `plugin_abi_version` 强校验（35 报告） | 插件 ABI | — | `persistent.saveSiteData` 无版本字段（35 报告） |
| RimWorld | `supportedVersions` + 版本目录 + `LoadFolders.xml` | Harmony 程序集绑定 | `Inherit=\"False\"` 等语义随版本变化 | `UtilityWorldObjects`/`MapComponents` 变更史 |
| KeeperRL | `version_info.compatibilityTag == modVersion` 硬匹配 | — | — | `save_version` 全局；Mod 数据随存档 |
| Mindustry | `minGameVersion` + `legacyCompatible` + 黑名单 | 类 Mod 编译期绑定 | revision JSON 字段级迁移（12 报告） | `SaveVersion.addCustomChunk` 自定义块 |
| Starsector | `gameVersion` 精确匹配 | `modPlugin` 类名 | — | — |
| Stellaris/CK3 | `supported_version` 通配 | — | — | 存档与 Mod 列表由启动器管理 |
| **目标（四层）** | `game_version` SemVer 范围 | `api_version` 范围 + `required_capabilities` | `data_schema` + `migrations` | `save_schema` + 段 20 `mod_data` |

**启示**：没有一家只写一个 `version`；**“Mod 自身存档版本”最容易被忽略**（DFHack 旁路数据无版本字段、CW 的迁移函数是 `NotImplementedException`、PoliticalWorld 才补了 `Migrations`），自研必须把 `save_schema` 写进清单与 `mod_data` 段。

### 7.5 校验与报错

| 生态 | 加载期校验 | 未读/未知字段 | 错误定位 | 失败策略 |
|---|---|---|---|---|
| WorldBox/NML | C# 运行时异常；NML 配置合并 | 无 | `LogService` 日志（游戏内） | 单 Mod 编译失败阻断启用计划；补丁失败靠 try/catch |
| CDDA | `check_consistency()`；类型工厂校验 | `JsonObject::report_unvisited` 访问位图 | `(file, path)`；`throw_error_at` | 数据错误抛异常中止；不支持的 extend 只 warning |
| DF raws | `errorlog.txt`；文件头/前缀检查 | 无 | `errorlog.txt`（无行号保证） | 忽略无效对象；CUT 冲突静默覆盖 |
| DFHack | `plugin_abi_version`、`KeyVerifier` 类 | 无 | 脚本错误行；`errorlog` | 脚本报错不拖垮游戏；文档明示部分脚本陈旧 |
| RimWorld | 无官方全量 linter；XML 解析器 | 未知节点通常被忽略（除重复节点红错） | 红字 + `Player.log`；畸形 XML 致全 Mod 被移除 | 单 Def 失败不影响其他；畸形 XML 代价极大 |
| KeeperRL | `KeyVerifier` 跨表键；必填字段检查 | 未知成员报 `\"No member named …\"` | 带文件名/位置 `PrettyException` | Mod 加载失败回退 vanilla（仅日志） |
| Mindustry | 内容解析 + 引用检查 | 未知字段按 `ObjectMap` 宽松处理（`[推断]`） | `\"No content found with name …\"` + 解析失败提示 | 单内容错误记录并禁用该项（`markError`） |
| Starsector | 启动器/游戏日志 | — | 日志 | — |
| Stellaris/CK3 | 游戏自带 `error.log` + 社区 CWTools/ck3-tiger | 脚本未知 token 报错/可抑制 | `error.log`（含文件/行）；tiger 报告 | 单事件失败不影响其他 |
| **目标** | `wb_data::validate()` 全量：ID 唯一/命名空间、继承环、引用可达、范围单位、`schema_version`、未读字段审计 | 默认 `deny_unknown_fields`；`--mods.lax` 降级告警 | `(mod_id, file, line, col, json_path, 期望/实际)` | 严格模式启动失败并列全部错误；单 Mod 失败隔离并回滚启用计划 |

### 7.6 脚本钩子与扩展点

| 生态 | 扩展面 | 注入方式 | 隔离 | 热重载 |
|---|---|---|---|---|
| WorldBox/NML | 生命周期、7 组 Listener/Handler、Harmony、资源覆盖、UI | Harmony 注入 / Transpiler 单注入点 | 弱（同进程，无沙箱） | `[Hotfixable]` 方法体级；不能卸载 |
| CDDA | EOC/对话/效果 DSL；活动 actor（C++ 多态） | 数据驱动，无 Mod 脚本 | — | 数据重载靠重启 |
| DFHack | Lua 脚本 + C++ 插件 + `eventful` + `repeat-util` + 自定义 raw token | 事件回调 / `onStateChange` / VTable | Lua 禁部分库，仍同进程 | `reload` 脚本；插件不可热换 |
| RimWorld | C# DLL（Harmony）+ XML Def/Patches + `ModExtension` | Harmony / XML | 无 | 无（重启） |
| KeeperRL | 无脚本；`Effect`/`Predicate` 组合子 DSL | 数据 | — | 无 |
| Mindustry | Rhino JS + Java `Mod` 子类 + `@Remote` 等注解 | `scripts/main.js`、`loadContent()` | `require` 沙箱（弱） | 重载需重启（`requiresReload`） |
| Stellaris/CK3 | 脚本即数据（事件/触发器/效果） | 引擎解释 | 无 | 无 |
| **目标（C-04/D-09）** | 命令 `Issuer::Mod`、只读 `WorldView`、`Fact` 事件流、`HookDispatch` 注册表、`AssetRegistry`+`capabilities`、`wb_script`（P3） | 注册回调（决策点 `OnThink/OnEvent/OnSpawn/OnDeath`） | 只读快照 + 派生 RNG + 限时限调用 + 失败回退原生 AI | 默认 `NewWorldOnly`；`SafeFields` 白名单；不承诺卸载/热编译 |

### 7.7 本地化

| 生态 | 格式 | 位置 | 缺失回退 | 备注 |
|---|---|---|---|---|
| WorldBox/NML | JSON 键值 + CSV（`key,cz,en,ru`）；`cz`=简中、`ch`=繁中 | `Locales/<lang>.json|csv` | 缺键显示键名（`LocalizedTextManager` 报错） | 非标准语言码；值可含 `$var$` |
| CDDA | JSON（`name`/`description` 可为对象按语言） | 各数据文件内 | 回退英文 | 数据与翻译同文件 |
| DF | `language_*.txt` / `language_words.txt`；`[TRANSLATION]` | `objects/` | — | raws 级 |
| RimWorld | XML `<LanguageData>` + Keyed；`Languages/<lang>/` | `Languages/` | 回退英文/键名 | 程序化命名词库也在 Languages |
| KeeperRL | `translations/` 目录 | Mod 目录下 `translations/` | — | 与 `GameConfig` 同构 |
| Mindustry | `bundles/bundle*.properties` | `bundles/` | `I18NBundle` 父链回退 | 逐文件错误日志 |
| Starsector | `data/strings/strings.json` 等 | `data/strings/` | — | — |
| Stellaris/CK3 | `localisation/<lang>/*.yml`（`l_english:`） | `localisation/<lang>/` | — | 键命名 `namespace.NNNN.t` |
| **目标** | RON/TOML 或 `lang/<bcp47>.ron` 键值；变量占位强类型 | `lang/` | 回退 `en` → 键名；缺失键计数入报告 | 语言码用 BCP-47；**缺翻译不得成为逻辑必需**（PoliticalWorld `KNOWN_RISKS` §9） |

### 7.8 资产规范

| 生态 | 贴图组织 | 锚点/帧数据 | 覆盖方式 | 打包 |
|---|---|---|---|---|
| WorldBox/NML | `GameResources/` 镜像宿主路径（`actors/races/<race>/<unit>/<anim>_<i>[_head|_item].png`） | Cultivation-Way `sprites.json` 逐帧 `PivotX/PivotY/RectX/RectY` | 资源树同名覆盖 | 宿主图集 |
| CDDA | `tilesets/` + `gfx/`；JSON 映射 tile | 瓦片 ID 映射 | 整文件/追加 | 外部 tileset |
| DF raws | `graphics/`（任意嵌套） | `graphics_*.txt` 的 tile page | 同名覆盖 | 游戏内 | 
| RimWorld | `Textures/`；Def 里 `texturePath` 引用 | 无逐帧锚点（由渲染树 Def 决定） | 同名相对路径后者覆盖 | 引擎自动 |
| Mindustry | `sprites/` 与 `sprites-override/`；路径决定 atlas 页与命名前缀 | 无逐帧锚点（方块/单位按命名约定） | `sprites-override/` 覆盖同名 | 运行时打包 + bleed |
| KeeperRL | `images/` + `tiles.txt` 定义 | tile 定义表 | 目录叠加 | 引擎 |
| Starsector | `graphics/` | JSON 里引用路径 | — | 引擎 |
| Songs of Syx | `assets/sprite/...`；`_Info.txt` 的 `TEXTURE_CACHE_SIZE` | 精灵表+图标路径（`32->race->Human->0`） | 同名覆盖 | 缓存 |
| Stellaris/CK3 | `gfx/` + `.gfx` 定义 + `interface/` | 由 `.gfx` 精灵类型定义 | 同名覆盖 | 引擎 |
| **目标** | `assets/sprites/<entity>/<state>/<dir>_<i>.png` + `assets/sprites/<entity>/sprite.ron` | RON 逐帧 `{file, pivot, rect, duration_ms, events}`（参考 CW `sprites.json` 与 AT 报告 10 fps 默认） | `Patch` 覆盖或 `assets/` 同名覆盖（记录来源） | 离线 `pack_atlas` 工具（不在运行时热打包） |

### 7.9 社区治理与分发

| 生态 | 分发 | 新装默认状态 | 信任/审核 | 冲突治理 | 诊断/测试 |
|---|---|---|---|---|---|
| WorldBox/NML | Steam Workshop + Mod Hub | **新下载默认禁用 + 首次安全确认**（31 报告） | 发布者角色/组织分级（`Unverified Mod`）；AI 内容披露徽章 | 清单 `IncompatibleWith` + 作者文档 | 日志队列；无测试工程；ChineseName 自建游戏内脚本测试 |
| CDDA | 内置 `data/mods` + 社区仓库 | 世界创建时勾选 | 维护者字段 `maintainers`；`obsolete` 标记 | `conflicts` 字段 + 玩家排序 | 启动 `check_consistency`；旧档金样测试 |
| DF | Steam Workshop / DFFD；`mod_upload/` 上传 | 世界创建时选择并复制到 `installed_mods` | `[STEAM_TAG:dfhack]` 等标签 | 玩家排序；文档提醒“放在 vanilla 之后” | `errorlog.txt`；wiki pitfalls 页 |
| RimWorld | Steam Workshop + Mod 管理器 | 启动器启用 | 社区 Mod 管理器 | `loadAfter/loadBefore` + `PatchOperationFindMod` | 红字 + `Player.log`；HugsLib 日志发布含补丁清单 |
| KeeperRL | 游戏内 Mod 浏览器（Steam/HTTP 上传下载） | 显式启用 | `version_info`/`details.txt` | 版本 tag 不符隐藏 | 加载错误日志 + 回退 vanilla |
| Mindustry | Steam Workshop / GitHub | 显式启用 | 黑名单 `isBlacklisted()`；`hidden` | `dependencies` 拓扑 | 内容错误列表弹窗；脚本错误提示 |
| Stellaris/CK3 | Paradox 启动器/Workshop | 显式启用 | `remote_file_id`、缩略图 | 启动器排序 + 文件名前缀 | `error.log`；CWTools / ck3-tiger（可配置过滤） |
| **目标** | 本地目录优先；P3 再做索引/分发 | **默认不启用 + 显式确认 + 失败回滚** | `permissions` 位（内容/脚本/网络/文件）+ 签名（P3） | 计划期依赖求解 + 冲突报告 + `when.mod_loaded` | `wb_headless validate/test/replay`；诊断报告含 Mod 列表、版本、内容哈希、补丁来源、钩子注册表 |

### 7.10 适用性判定矩阵（采用 / 改造 / 不采用）

| 做法 | 来源 | 判定 | 理由 |
|---|---|---|---|
| RON 强类型原型 + 延迟继承 + 未读字段审计 | 18/14 + 自研裁决 | **采用** | 已在专题 13 定稿；CDDA 证明可支撑数千定义 |
| 闭集 Patch（Replace/Merge/Append/Remove/Relative/When） | 综合 CDDA/KeeperRL/SoS/RimWorld | **采用** | 可追踪来源、可校验、可冲突报告 |
| 跨 Mod 条件补丁 `when.mod_loaded` | CDDA `mod_interactions` / RimWorld `FindMod` | **采用** | 原生支持“兼容补丁”，避免脚本猜 |
| 版本目录/`load_if`（按游戏版本或 DLC 选目录） | RimWorld `LoadFolders.xml` / SoS `V71` | **改造** | 自研用清单 `load_if` 而非物理目录名（或两者都支持） |
| `content/<type>/` 目录约定 + 严格引用报错 | Mindustry | **采用** | 与 RON 文件布局天然契合 |
| 模板目录 + `format`/`version`/`requires`/`priority`/`supplemental` + `ruleEdits` | ChineseName | **改造** | 包格式思想极好；字段改 RON 强类型；`requires` 带 SemVer 范围 |
| `PackageMigrations`（ID 重命名链 + 冲突报告） | ChineseName | **采用** | 内容 ID 迁移的稀缺样本，纳入 `wb_data` |
| AddonDefinition + `RequiredCapabilities` + 校验码 + 诊断报告 | PoliticalWorld | **采用** | 直接映射 `mod.ron` 的 `required_capabilities` 与 `wb_mod` 校验 |
| 事件总线（深度上限、逐订阅者隔离、快照复制、通配） | PoliticalWorld | **采用** | 与 C-6/C15 `Fact` 流一致；`HookDispatch` 按此实现 |
| `WorldQuery` 显式上限 + `GetWorldSessionId` | PoliticalWorld | **采用** | 防止 Mod 全量扫描；会话 ID 失效缓存 |
| 命名空间 `Data/Tags/Migrations`（惰性迁移） | PoliticalWorld | **改造** | 改为存档段 20 `mod_data` 的强类型视图，不依赖宿主容器 |
| `SmoothLoader` 阶段字符串插入 | Cultivation-Way | **不采用** | 自研提供显式 `LoadPhase` 枚举与 `save.before/load.after` 钩子 |
| 自建线程 + 每帧 `Update` 轮询 + 墙钟 `Scheduler` | Cultivation-Way / PowerBox | **不采用** | 违反确定性与单模拟线程；改为阶段事件 + 固定工作量分帧 |
| `AssetLibrary.clone`/publicized 程序集/私有反射 | NML 生态 | **不采用** | 闭源宿主权宜；自研用 `wb_api` 稳定契约 |
| Harmony/IL 热补丁与运行时 C# 编译 | NML/逐鹿 | **不采用** | 既有 F1/F5 裁决；仅作“若必须寄生闭源宿主”的参考 |
| 脚本沙箱（Rhino `require` 沙箱 / Lua 同进程） | Mindustry / DFHack | **不采用**（作为 P3 WASM 的反面参照） | 同进程无资源上限；P3 若要脚本须 WASM + fuel + 禁 WASI |
| `>ADD`/`>MUL` 修正器语法 | Songs of Syx | **采用** | 映射 `Patch::Relative{Add|Mul}`，利于多 Mod 叠加 |
| `KeyVerifier` 跨表键核对 | KeeperRL | **采用** | `wb_data::validate` 的引用可达检查 |
| `ck3-tiger` 式“可配置误报抑制” | CK3 | **采用** | 校验器支持 `allow` 规则（按 `(rule_id, mod_id, target)` 抑制并留痕） |
| XPath 补丁 / 文件名前缀排序（`!`、`zz_`） | RimWorld / Stellaris | **不采用** | 用稳定 ID 定位 + 显式 `order` 字段替代 |
| `custom_data` 当权威存档 | ChineseName / NML | **不采用** | 既有 F3 裁决；只允许存展示性小数据 |
| 硬 tag 版本兼容（不匹配即隐藏） | KeeperRL | **改造** | 判定保留，但要给出 `RefuseReason` 与修复建议 |
| 整文件 `__OVERWRITE` / 单键覆盖 / `_IgnoreVanilla` | Songs of Syx | **改造** | 对应 `Patch::Replace`（整份）、`Patch::Merge`（字段）、`remove_vanilla`（列表过滤） |

---

## 8. 对《新世界盒》的落地设计：Mod 模板、Manifest/Schema 草案与管线

> 本节是 `[设计]` 草案，遵循既有裁决：RON 强类型原型库 + 闭集 Patch + 内建命令/只读视图/事实流/钩子（专题 13）、`wb_data`/`wb_mod`/`wb_api` 分层（D-03）、存档段 20 `mod_data`（F3）、`wb_script` 只作 P3（I-01/D-09）、不热编译/不承诺卸载（F4）。

### 8.1 六条设计原则（从生态提炼）

1. **数据与行为分离**：内容（生物/地形/天气/神力/规则）全部是可校验的 RON 数据；行为用闭集 `ActionSpec` 规则 DSL 在加载期编译成强类型 `Action` 向量；只有 P3 的低频任意逻辑才进 WASM 沙箱。
2. **继承与补丁双轨**：内容内部用 `base`/`mixins` 派生；跨 Mod 修改用独立 `patches/*.ron`，按稳定 ID 定位、闭集操作、逐字段记录来源（`SourceTrace`）。
3. **目录即类型、文件可自由拆**：`content/<type>/` 下任意文件名，ID 在文件内声明且强制 `mod_id:local` 命名空间；加载顺序不依赖文件名。
4. **加载期严格 + 可定位报错 + 单 Mod 隔离**：`validate` 汇总全部错误后失败；`--mods.lax` 仅降级告警；单个 Mod 加载失败不拖垮整局并回滚启用计划。
5. **条件加载原生支持**：`load_if`（游戏版本/已启用 Mod/能力）与补丁 `when`（`mod_loaded`/`capability`/`field_eq`）由加载器求值，不靠目录名或文件名前缀。
6. **版本四层 + 内容哈希 + 存档归属**：`game_version`/`api_version`/`data_schema`/`save_schema` 分离；`content_hash` 进联机握手与存档校验；Mod 状态进段 20，未知命名空间原样保留。

### 8.2 可借鉴的 Mod 模板目录结构

```
my_mod/
├── mod.ron                      # 清单（唯一必需文件）
├── icon.png                     # 256×256（可选；模板默认占位）
├── README.md
├── content/                     # 数据：目录=类型，文件可自由拆分
│   ├── creatures/
│   │   ├── _base.ron            # abstract 基类（命名以 _ 开头仅作约定）
│   │   ├── fox.ron
│   │   └── frost_wolf.ron
│   ├── terrains/
│   ├── biomes/
│   ├── weathers/
│   ├── powers/                  # 神力（含目标类型、半径、费用、效果）
│   ├── spawn_groups/            # 对应 CDDA monstergroup / 生态刷怪表
│   ├── items/
│   ├── buildings/
│   ├── cultures/                # 命名/文化/宗教（可选）
│   └── events/                  # 事件/编年史模板
├── rules/                       # 闭集行为 DSL（ActionSpec/条件/权重）
│   ├── fox_foraging.ron
│   └── frost_wolf_howl.ron
├── patches/                     # 独立补丁（可只含本目录做“兼容补丁 Mod”）
│   ├── 01_vanilla_balance.ron
│   └── compat_some_mod.ron
├── lang/                        # 本地化（BCP-47）
│   ├── zh-Hans.ron
│   └── en.ron
├── assets/
│   ├── sprites/
│   │   ├── fox/
│   │   │   ├── sprite.ron       # 逐帧 {file,pivot,rect,duration_ms,events}
│   │   │   └── idle_0.png …
│   │   └── terrain/frost_grass.png
│   ├── audio/
│   └── fonts/                   # 可选；须声明许可
├── ui/                          # 可选：声明式面板/调试页（不直接操作视图树）
│   └── fox_codex.ron
├── tests/                       # 可选：wb_headless 场景/断言
│   ├── load.ron
│   └── scenario_frost.ron
└── migrations/                  # 可选：ID 重命名与 schema 迁移
    ├── ids.ron                  # old_id -> new_id（链式解析、冲突报错）
    └── save_v1_to_v2.ron
```

**目录说明**：`content/` 与 `patches/` 是 P0 必备；`rules/` 在 P2 启用（加载期编译为 `Action`）；`ui/` 只允许通过 `wb_api` 的 `Tool/Pickable/DebugPanel/OverlayLayer` 注册；`tests/` 由 `wb_headless` 直接执行；`migrations/` 参考 ChineseName `PackageMigrations`（重命名链 + `rename-conflict` 诊断）。

### 8.3 示例 Manifest（`mod.ron` 草案）

```ron
ModManifest(
    // —— 身份 ——
    id: "example.frostlands",              // 反向域名风格；[a-z0-9_.-]，3..96，首尾字母数字
    name: "霜原扩展",
    version: "1.2.0",                      // SemVer（Mod 自身）
    authors: ["Example Team"],
    description: "Adds frost creatures, weather and a terrain family.",
    icon: "icon.png",
    license: "CC-BY-4.0",                  // 声明式；资产许可另在 assets/LICENSE 说明

    // —— 四层兼容（缺一不可）——
    game_version: ">=0.1.0, <0.3.0",       // 语义化版本范围，加载器用 semver 求解
    api_version: "^1.0",                   // 依赖的 wb_api 主版本
    data_schema: 1,                        // 本 Mod 内容使用的 schema 代
    save_schema: 1,                        // 段 20 中本 Mod 状态的 schema 代

    // —— 依赖与能力 ——
    depends: [ { id: "core.vanilla", range: ">=0.1.0" } ],
    optional_depends: [ { id: "example.chinesename", range: ">=2.0.0" } ],
    incompatible_with: [ "other.frost_overhaul" ],
    required_capabilities: [ "world.query", "events.subscribe", "power.register" ],
    provides_capabilities: [ "frost.weather" ],   // 供其他 Mod 的 optional 补丁探测

    // —— 权限（默认最小；P3 才执行强制）——
    permissions: [ "content", "assets", "lang" ], // 可选: "script" "ui" "net" "fs"

    // —— 条件加载（RimWorld LoadFolders / CDDA mod_interactions 的显式化）——
    load_if: [
        { game_version: ">=0.2.0", roots: ["compat/0_2"] },
        { mod_loaded: "other.seasons", roots: ["compat/seasons"] },
    ],

    // —— 入口 ——
    content_roots: [ "content" ],
    rule_roots: [ "rules" ],
    patch_roots: [ "patches" ],
    lang_roots: [ "lang" ],
    asset_roots: [ "assets" ],
    test_roots: [ "tests" ],
    migrations: "migrations/ids.ron",
)
```

**字段说明**：`id` 强制命名空间；`depends[].range` 为 SemVer 范围（自研新增，补 NML 空白）；`required_capabilities`/`provides_capabilities` 借鉴 PoliticalWorld `AddonDefinition.RequiredCapabilities`（缺失只警告/禁用相关功能，不阻断整 Mod 注册）；`load_if.roots` 借鉴 `LoadFolders.xml` 的 `IfModActive` 但以数据字段表达；`permissions` 为 P3 预留。

### 8.4 示例内容与 Schema 草案

#### 8.4.1 生物 `CreatureDef`（`content/creatures/frost_wolf.ron`）

```ron
CreatureDef(
    id: "example.frostlands:frost_wolf",
    base: "core:wolf",                     // 单父；多父用 mixins: ["core:predator", "example:frostborn"]
    tags: ["beast", "cold_adapted", "example.frostlands"],
    schema_version: 1,

    name_key: "creature.frost_wolf.name",
    desc_key: "creature.frost_wolf.desc",

    body: BodyDef( size: "medium", mass_g: 45000, legs: 4 ),
    stats: StatsDef( hp: 85, attack: 12, defense: 4, speed_mps: 5.5, vision_m: 40 ),
    diet: DietDef( kind: "carnivore", prey_tags: ["herbivore", "small"] ),
    habitat: HabitatDef( biomes: ["core:snowfield", "core:taiga"], temp_c: (-40, 8), moisture: (0.2, 0.9) ),
    climate_tolerance: ClimateDef( cold_resist: 0.8, heat_resist: 0.1 ),

    // 相对修正（借鉴 SoS >ADD/>MUL 与 CDDA relative）
    stat_modifiers: [
        StatMod( stat: "speed_mps", op: Add, value: 0.5 ),      // 在 base 结果上 +0.5
        StatMod( stat: "hp", op: Mul, value: 1.10 ),
    ],

    abilities: [ AbilityRef( id: "example.frostlands:howl", cooldown_ticks: 240 ) ],
    loot: [ LootEntry( item: "core:wolf_pelt", min: 1, max: 2, chance: 0.9 ) ],
    spawn: SpawnRef( group: "example.frostlands:arctic_predators", weight: 8, pack: (1, 3) ),

    sprite: "assets/sprites/frost_wolf/sprite.ron",
    audio: AudioDef( idle: "assets/audio/frost_wolf_idle.ogg" ),
    ai: AiProfile( think_interval_ticks: 10, rules: ["core:predator_hunt", "example.frostlands:howl_when_hungry"] ),
)
```

#### 8.4.2 地形与群系 `TerrainDef` / `BiomeDef`

```ron
TerrainDef(
    id: "example.frostlands:frost_grass",
    tags: ["land", "grass", "cold"],
    walk_cost: 1.1,
    fertility: 0.25,
    fire_fuel: 0.3,
    temp_offset_c: -2,                     // 对气候温度的局部修正（整数/定点）
    sprite: "assets/sprites/terrain/frost_grass.png",
    transitions: TransitionDef( family: "grass", edge_group: "cold" ),
    harvest: [ HarvestEntry( item: "core:frozen_berry", season: "autumn", chance: 0.2 ) ],
)

BiomeDef(
    id: "example.frostlands:snowfield",
    priority: 50,                          // 数值越大越优先；取代“文件名顺序”隐式语义
    when: [ BiomeCond( temp_c_max: 0, moisture_min: 0.2, elev_min: 200 ) ],
    base_terrain: "example.frostlands:frost_grass",
    vegetation: [ VegEntry( species: "core:pine", density: 0.3 ), VegEntry( species: "core:lichen", density: 0.6 ) ],
    spawn_groups: [ "example.frostlands:arctic_predators", "core:deer_herd" ],
    weather_weights: [ { weather: "example.frostlands:blizzard", weight: 3 }, { weather: "core:snow", weight: 7 } ],
)
```

#### 8.4.3 天气 `WeatherDef`（只改 `moist` 与雪位/温度修正，遵循 A-01/A-02）

```ron
WeatherDef(
    id: "example.frostlands:blizzard",
    duration_ticks: (2400, 4800),          // 10 tick/s → 4–8 分钟
    intensity: 0.7,
    effects: [
        WeatherEffect( kind: "precip", precip: "snow", rate: 0.04 ),        // 每 tick 概率门（见 A-03 换算）
        WeatherEffect( kind: "temp_delta_c", value: -6 ),
        WeatherEffect( kind: "wind", dir: "from_north", strength: 1.4 ),
        WeatherEffect( kind: "visibility_m", value: 12 ),
    ],
    suppress: [ "core:wildfire" ],         // 互斥/压制标签
    audio_loop: "assets/audio/blizzard_loop.ogg",
    ui: UiHint( icon: "weather_blizzard", tint: (0.75, 0.85, 1.0) ),
)
```

#### 8.4.4 神力 `PowerDef`

```ron
PowerDef(
    id: "example.frostlands:freeze_ground",
    name_key: "power.freeze_ground.name",
    desc_key: "power.freeze_ground.desc",
    target: Brush( radius_cells: (1, 12), shape: Circle, allowed: ["land", "water"] ),
    cost: PowerCost( mana: 20, cooldown_ticks: 120 ),
    preview: PreviewDef( overlay: "frost", undo: true ),   // PowerOp 命令化可回滚（D-03）
    effect: [
        PowerEffect( op: "apply_state", state: "ice", chance: 0.35, duration_ticks: 1800 ),
        PowerEffect( op: "temp_delta_c", value: -8, radius: 2 ),
        PowerEffect( op: "fx", fx: "frost_burst" ),
    ],
    when: [ PowerCond( biome_any: ["example.frostlands:snowfield", "core:ice_sheet"] ) ],
    tags: ["weather", "terrain", "example.frostlands"],
)
```

#### 8.4.5 规则 DSL `RuleDef`（P2 启用；加载期编译为 `Action` 向量）

```ron
RuleDef(
    id: "example.frostlands:howl_when_hungry",
    applies_to: "example.frostlands:frost_wolf",
    trigger: OnThink(interval_ticks: 40),
    when: [
        Cond( hunger: Gt(0.6) ),
        Cond( nearby_entities: Count( tag: "prey", within_m: 25, gte: 1 ) ),
        Cond( cooldown_ready: "howl" ),
    ],
    weight: 0.8,
    action: Seq([
        Act( play_anim: "howl" ),
        Act( emit_fact: FactTemplate( kind: "creature.howl", target: "self", payload: { "radius_m": 30 } ) ),
        Act( apply_effect: EffectRef( id: "example.frostlands:call_pack", duration_ticks: 120 ) ),
        Act( set_cooldown: "howl" ),
    ]),
)
```

> 规则只允许闭集 `Cond`/`Act` 枚举（对应 C-04“脚本只扩展四类”：条件纯函数、权重/曲线数据、事务 Effect 回调、元数据注册）；加载期 `wb_data` 把 `Act` 编译成强类型 `Action`，每 tick 热路径不解释字符串。

#### 8.4.6 补丁文件 `patches/compat_some_mod.ron`

```ron
// 只在该 Mod 已启用时生效；不生效不算错误（但记入报告）
PatchFile(
    id: "example.frostlands:compat_other_seasons",
    when: [ When( mod_loaded: "other.seasons" ) ],
    patches: [
        Patch(
            target: "other.seasons:autumn_harvest",        // 稳定 ID，不用 XPath
            ops: [
                Op( path: "stats.yield", kind: Replace, value: 14 ),
                Op( path: "stat_modifiers", kind: Append, value: StatMod( stat: "speed_mps", op: Mul, value: 0.9 ) ),
                Op( path: "tags", kind: Remove, value: "legacy" ),
            ],
        ),
        Patch(
            target: "core:wolf",
            ops: [
                Op( path: "stats.hp", kind: Relative, value: Rel( op: Add, value: 5 ) ),
            ],
        ),
    ],
)
```

**补丁语义（闭集）**：`Replace` 整值替换；`Merge` 仅对象字段递归合并（列表不合并）；`Append` 仅列表追加（标量报错）；`Remove` 仅列表删除指定元素或删除可选字段（必需字段报错）；`Relative` 仅数值（`Add`/`Mul`，定点/整数）；`When` 条件不满足则跳过并记录 `skipped_by_when`。每条 op 记录 `(mod_id, file, line, target, path, kind)` 供冲突报告与“最终值来源”查询（`wb mod trace <id> <path>`）。

#### 8.4.7 本地化与精灵帧

```ron
// lang/zh-Hans.ron
LangPack(
    locale: "zh-Hans",
    entries: {
        "creature.frost_wolf.name": "霜狼",
        "creature.frost_wolf.desc": "栖息于雪原的群居掠食者，${cold_resist} 的耐寒让它能在暴风雪中狩猎。",
        "power.freeze_ground.name": "冻结地面",
    },
)

// assets/sprites/frost_wolf/sprite.ron
SpriteSheet(
    frame_size: (16, 16),
    frames: [
        Frame( file: "idle_0.png", pivot: (8, 14), rect: (0, 0, 16, 16), duration_ms: 100, events: [] ),
        Frame( file: "walk_0.png", pivot: (8, 14), rect: (0, 0, 16, 16), duration_ms: 100, events: ["step"] ),
        // … 参考 Cultivation-Way sprites.json 的 PivotX/PivotY/RectX/RectY 与 AT 报告 10 fps 默认
    ],
    animations: { "idle": [0, 1, 2, 3], "walk": [4, 5, 6, 7] },
)
```

### 8.5 加载 / 校验 / 补丁 / 钩子管线（阶段 0–7）

```text
stage 0  Discover     扫描 mods 目录：读 mod.ron（未知字段报错）；生成 ModId；拒绝保留 ID
stage 1  Plan         依赖图：SemVer 范围求解 + optional/incompatible + load_if 条件求值
                      三色 DFS 查环；按拓扑层 + id 字典序生成 LoadOrder；不写盘
stage 2  Commit/Rollback  提交启用意图；任何阶段失败按快照回滚（借鉴 NML ModEnablePlan）
stage 3  Register     只登记 (id, kind, file, source) 与 abstract/base 声明；不解析交叉引用
stage 4  Resolve      延迟队列：base/mixins 未到则 deferred；finalize 重放直到稳定；
                      环/缺失父 → 错误列表（带 (mod,file,line,col,path)）
stage 5  Patch        按 LoadOrder 应用 patches：when 求值 → 定位 target → 闭集 op；
                      逐字段写 SourceTrace；记录 skipped_by_when / missing_target（可配严格/宽松）
stage 6  Validate     引用可达（Item/Sprite/Audio/Lang/Rule/SpawnGroup）、范围与单位、
                      命名空间唯一、未读字段审计、schema_version、migrations 链完整；
                      失败→列出全部错误并中止（--mods.lax 仅告警）；计算 content_hash
stage 7  Bind         Lang 回退链（locale → en → key）；Asset 清单哈希；
                      构建只读 DataPack（ArcSwap）；DataRevision=1；钩子注册表按 capability 过滤
```

**伪代码（关键判定）**：

```text
fn apply_patch(pack, patch, order_idx) -> Result<Trace, PatchError>:
    if !eval_when(patch.when, enabled_ids, capabilities, game_version): return Skipped
    target = pack.lookup(patch.target)                 # 稳定 ID；不存在 → MissingTarget
    for op in patch.ops:
        field = target.schema.field(op.path)           # 路径须存在于 schema，否则 UnknownField
        match op.kind:
            Replace  => field.set(op.value)            # 整值
            Merge    => field.merge_object(op.value)   # 仅对象；列表不合并
            Append   => field.expect_list()?.push(op.value)   # 非列表 → 类型错误
            Remove   => field.expect_list()?.remove_eq(op.value) # 必需字段 → 错误
            Relative => field.expect_number()?.apply(op.value)   # Add/Mul（定点）
        trace.record(patch.mod_id, patch.file, op.path, op.kind)
    return Applied
```

**来源追踪**：`DataPack` 为每个字段保存 `SourceTrace{base_mod, patches:[(mod_id, op_kind, file)]}`；`wb mod trace` 可回答“这个霜狼的 `hp=85` 最终来自哪个 Mod 的哪一行”，这是 CDDA/RimWorld 都做不到而自研可以做到的差异化能力（RimWorld 仅靠加载顺序推断，CDDA 的 `mod_tracker::assign_src` 只记对象来源，既有 13 报告已指出其覆盖链不完整）。

### 8.6 版本四层、存档段 20 与联机握手

- **四层**：`game_version`（SemVer 范围，加载器/启动器校验）→ `api_version`（`wb_api` 契约，破坏性变更升主版本）→ `data_schema`（内容字段代；`migrations` 链把旧 schema 迁移到新 schema）→ `save_schema`（段 20 内本 Mod 状态；`migrate(from,to)` 钩子）。四层不匹配分别给出 `RefuseReason`：`GameVersionUnsatisfied`/`ApiIncompatible`/`DataSchemaUnsupported`/`SaveSchemaTooNew`。
- **存档段 20 `mod_data`**：`BTreeMap<ModId, ModData{ schema_version: u32, state: Vec<u8> }>`；未知 `ModId` 原样保留（读档不丢、写回不丢）；影响模拟的 Mod 状态进 `world_hash`，纯展示（如 UI 偏好）不进；写入只在 `save.before`/`load.after` 钩子内进行；Mod 的 `migrations/` 在 `load.after` 按 `schema_version` 惰性应用（参考 PoliticalWorld `Migrations.Apply`）。**禁止**把 `custom_data` 或旁路文件作为权威源（ChineseName/CW 的路线仅作反例）。
- **联机握手**：连接时交换 `(game_version, data_hash, enabled_mods[{id, version}])`；`content_hash` 不一致拒绝加入并列出差异 Mod（RimWorld/Stellaris 靠启动器提示，自研由协议强制）；回放/录制的 `data_hash` 不匹配则拒绝重放或标注为“外部输入”。

### 8.7 安全与治理（P3 之前的最小集）

- 本地 Mod 目录**默认不启用**；首次启用弹出权限清单（`permissions` 字段）与内容哈希；加载失败回滚启用计划（借鉴 NML `ModEnablePlan` 与 `ModDownloadService` 的新下载默认禁用）。
- 校验器支持“可配置误报抑制”（借鉴 `ck3-tiger.conf`）：`allow` 规则按 `(rule_id, mod_id, target)` 抑制并在报告中留痕，不得全局关闭规则。
- 诊断报告默认包含：游戏/内核版本、`data_hash`、已启用 Mod 与版本、每个 Mod 的校验结果/补丁应用数/跳过数、钩子注册表、最近 N 条 `Fact`（借鉴 PoliticalWorld `GetSupportReport` 与 HugsLib 日志发布）。
- 脚本（P3）：仅 WASM（WIT host imports）、fuel 计量、内存上限、禁 WASI fs/net/env；默认联机禁用；`wb_script` 只依赖 `wb_core + wb_api`（D-09）。
- 内容许可：`license` 字段 + `assets/LICENSE` 清单；`validate` 检查 `license` 存在性（P2 可做 SPDX 白名单告警）。

---

## 9. 避坑清单：来自真实 Mod 的 26 条设计要点

> 每条给出“现象/证据 → 根因 → 对策 → 《新世界盒》落点”。证据锚点见 §11 与 `web_refs/ext-mods/SOURCES.md`。

| # | 现象与证据 | 根因 | 对策 | 落点 |
|---|---|---|---|---|
| 1 | ChineseName 约 60 个 Harmony 补丁逐个 `try/catch`，失败只 `LogWarning(\"… uses vanilla naming\")`（`repos/ext-mods/ChineseName/Source/ModClass.cs:39-50`） | 闭源宿主方法签名/程序集随版本漂移，整批失败不可接受 | 逐个补丁独立安装与降级；启动后 `GetPatchInfo` 回查 | 自研：单内容定义/单 Mod 失败隔离；`validate` 逐项报错不“一错全停” |
| 2 | Cultivation-Way 用 `[HarmonyPostfix]` 挂 `SaveManager`，按字符串 `action_container.id`（`\"Clearing World\"` 等）向 `SmoothLoader._actions` 插入步骤（`Code/Save/CW_SaveManager.cs:11-43`） | 宿主无稳定阶段枚举，只能匹配内部字符串 | 显式 `LoadPhase` 枚举 + `save.before/load.after` 钩子 | 23 章：钩子清单固定、版本化 |
| 3 | CW `SaveVersionManager.convert_save_to_cur` 直接 `throw new NotImplementedException()`（`Code/Save/SaveVersionManager.cs:7-12`）；`docs/contents_index/save.md` 自述“尚不推荐开始制作” | 迁移链被推迟，旧档无法升级 | 迁移从第一版就写；旧档金样测试；`migrate(from,to)` 返回 `Result` | 12/23 章：`mod_data` 自带 `schema_version` 与迁移钩子 |
| 4 | CW 在 `initialize()` 新开两个无限循环线程读写 `World.world`（`Code/CW_Core.cs:210-239`） | 用线程解决性能问题，无同步/无退出 | 单模拟线程 + 阶段内固定工作量分帧；禁止 Mod 自建线程写世界 | 13/23 章：C-06/D-03 |
| 5 | PowerBox `Scheduler.Run()` 以 `Environment.TickCount` 循环到 `MaxBlockingTime`（`Code/Scheduling/Scheduler.cs:11-27`） | 墙钟预算 → 不同机器完成不同步数 | 固定工作量预算（条数/节点数/瓦片数），墙钟只做遥测 | 13 章：工作量预算 vs 墙钟 |
| 6 | ChineseName 把世界级启用包写进 `MapStats.custom_data`，靠 `Format != 1` 回退（`Source/Naming/Game/WorldNamingStore.cs:13,249-276`） | 宿主容器读档时序不可靠、无迁移 | 段 20 `mod_data`；未知命名空间保留；写经钩子 | 12/23 章：F3 |
| 7 | NML 依赖只写 UID 字符串、`targetGameBuild` 未校验、`ParseVersion` 无调用者（31 报告） | 版本治理空白 | `depends[{id, range}]` + 计划期 SemVer 求解 + 四层版本 | 23 章：GM-13 |
| 8 | AW3 在 `mod.json` 声明 `IncompatibleWith: [\"一米_中文名\"]`；ModExample 把 `一米.中文名` 放 `OptionalDependencies`（两处命名还不一致） | 没有运行时能力探测，只能静态声明与编译宏 | 能力字段 `provides/required_capabilities` + 计划期冲突报告 | 23 章：GM-14 |
| 9 | CDDA 对不支持的 `extend/delete/relative` 只 `warn_disabled_feature`（`src/generic_factory.h:909-955`）；`extend` 只在“有 `copy-from` 且成员不存在”时生效（`:952-955, 1435-1475`） | 类型系统不支持时的静默降级 | 闭集 op 对字段类型/存在性严格校验并报错；`lax` 模式才告警 | 20/23 章：Patch 语义 |
| 10 | Megafauna 用同 `id` 整份重定义 `GROUP_DOMESTIC/GROUP_SAFE`（`data/mods/Megafauna/monstergroups/misc.json:1-25`） | 该类型没有字段级补丁，只能整份覆盖 | 刷怪表支持 `Append/Remove/Relative`；整份覆盖须显式 `Replace` | 20 章：`SpawnGroupDef` |
| 11 | RimWorld：畸形 XML 导致解析器崩溃、黑屏或 “Recovered from a fatal error” 并移除所有活动 Mod（S33） | 全量解析无隔离 | 逐文件解析 + 错误定位 + 单 Mod 隔离；绝不因一文件清空全部 | 20/23 章：校验 |
| 12 | RimWorld：`Insert`（兄弟）与 `Add`（子节点）混淆；XPath 大小写敏感；重复非 `<li>` 节点红错并致 Def 加载失败（S33） | XPath/XML 语义隐晦 | 用稳定 ID + 闭集 op，不用 XPath；`Append` 仅对列表 | 23 章：Patch |
| 13 | RimWorld：补丁在“全部 Def 载入后、继承展开前”执行，不能 XPath 定位继承字段（S33） | 阶段顺序未在 DSL 中显式 | 明确 `stage 4 Resolve → stage 5 Patch`；文档写死并测试 | 23 章：管线 |
| 14 | KeeperRL：`compatibilityTag != modVersion` 的 Mod 直接不可见（`main_loop.cpp:536-546`）；Mod 数据错误时 `\"Using vanilla game data\"` 静默回退（`:926-953`） | 兼容判定与失败策略都缺可解释性 | 拒绝时给 `RefuseReason`；回退仅在 `lax` 模式且高亮告警 | 23 章：版本/错误 |
| 15 | KeeperRL `append` 到非继承值报 `\"Can't append to value that wasn't inherited\"`；重复键/未知成员均报错（`pretty_archive.cpp:378-430`） | 文本 DSL 无 schema 时只能运行期报错 | 加载期强类型 schema + 未读字段审计 | 20 章：`wb_data` |
| 16 | Mindustry：内容引用找不到时报 `\"No content found with name '…'. Make sure '…' is spelled correctly… This may also occur because its file failed to parse.\"`（`ContentParser.java:498-515`） | 拼错与目标解析失败难以区分 | 错误文案同时给“拼写/目标解析失败/文件:行”三类提示 | 20 章：报错文案 |
| 17 | Mindustry：Rhino `require` 仅 `setSandboxed(true)`（`Scripts.java:32`），脚本与游戏同进程无资源上限；脚本错误只置 `hasErrored()` 并提示禁用（`:40-46, 803-830`） | JS 沙箱不是安全边界 | 脚本默认不做；P3 用 WASM + fuel/内存上限 + 禁 WASI | 23 章：脚本边界 |
| 18 | Mindustry：`ContentType` 顺序即内容 ID 空间（既有 12 报告 “Do not rearrange, ever!”）；`DataPatcher` 作者自述 POC（13 报告） | 数组下标 ID / 反射路径补丁 | 稳定字符串 ID + 内容哈希；补丁用闭集 op | 20/23 章 |
| 19 | DF：`CUT` 且排在别的 Mod 之后会整体替换前者的编辑；不 `CUT` 无法删标签；token 叠加语义不统一（S24/S25） | 只有“追加 token/切除重建”两种粒度 | 字段级 `Merge/Replace/Append/Remove` + 来源追踪 | 23 章：Patch |
| 20 | DF：世界创建时复制 Mod 到 `installed_mods`，改 `mods/` 不生效；Mod 启用后不可关闭；缺失/更新弹窗（S25/S26） | Mod 集合是世界的不可变属性 | 存档记录 Mod 列表 + `content_hash`；读档校验并给修复流程 | 12/23 章 |
| 21 | DFHack：`eventful` 同一 key 只能注册一个回调、多回调不保证顺序；`repeat-util` 高频回调显著拖慢游戏（`docs/guides/modding-guide.rst:344-402`） | 回调注册表无优先级/合并 | 单注入点 + 有序处理器 + 预算；订阅按 `(mod, handler_id)` 唯一 | 23 章：钩子 |
| 22 | DFHack：`reportStr.find(\"severed part\")` 未与 `npos` 比较，条件疑似恒真（35 报告 `EventManager.cpp:1306`）；轮询差分事件会误报 | 无回调宿主的启发式推断 | 核心事件显式 `Fact` 派发，不依赖轮询 | 23 章：事件 |
| 23 | PoliticalWorld：Addon 放在 PW 文件夹内会被 NML 递归编译；缺 `Dependencies` 编译顺序不保证；`ukiol_*` 遗留 ID 已在存档里不能批量改名（`docs/en/common-mistakes.md`；`KNOWN_RISKS.md`） | 目录即编译单元；ID 即存档兼容 | Mod 目录独立；ID 迁移表 + 迁移函数；`validate` 检查保留 ID | 23 章：目录/ID |
| 24 | PoliticalWorld：每帧全量扫描/热循环反射/每刷新重建 UI 被列为高风险（`KNOWN_RISKS.md` §8）；`WorldQuery` 显式上限且“谓词不会变成无限扫描”（`docs/en/world-lifecycle.md`） | 无界查询与热路径开销 | `WorldQuery` 上限 + 事件驱动 + 缓存 + 会话 ID 失效 | 23 章：GM-16 |
| 25 | 中文名测试必须拉起游戏（`Tools/game.py`），WorldBox 生态无无头单测；ChineseName 包迁移/包启用行为靠 `.script` 在游戏内验证（`Tests/game/packages.script`） | 宿主不可无头运行 | `wb_headless validate/test/replay` + 数据包 fixture 测试 | 14/16 章：测试 |
| 26 | VEF README：1.6 命名空间大改导致许多 XML/C# Mod 损坏；HugsLib 徽章只到 1.3；DFHack 部分脚本“stale/unmaintained”（`scripts/AGENTS.md`） | 框架/工具会随宿主演进腐化 | 框架 SemVer + 迁移文档 + 弃用标记 + CI 兼容矩阵；文档与代码不一致时以代码为准 | 23 章：治理 |

**补充三条“设计要点”（非坑）**：① ChineseName 的 `GenerationStatus`/`NameFailureReason`/`Failures[]` 证明“失败原因枚举 + 诊断列表”应成为内容生成的标配；② PoliticalWorld 的“无订阅者也算成功发布”保证生产者不依赖消费者加载顺序；③ Songs of Syx 的 `_IgnoreVanilla.txt` + 单键覆盖 + `__OVERWRITE` 三粒度，是“目录级排除 + 字段级合并 + 整份替换”最简表达，可直接映射到 `Patch::Remove/Merge/Replace`。

---

## 10. 对蓝图 13/20/23/25 章的修改建议（GM-xx）与开放问题

### 10.1 对第 13 章《性能工程与基准》的建议

- **GM-01（P0）**：在“预算口径”小节明确：Mod 相关的一切可裁决预算（补丁应用条数、校验定义数、`WorldQuery` 扫描对象数、事件回调数）一律用**固定工作量**，墙钟（如 PowerBox `MaxBlockingTime`、SS14 3 ms、Mindustry 8 ms）只作遥测/UI 守卫。引用反例：`repos/ext-mods/PowerBox` 的 `Scheduler.Run()`（`Environment.TickCount`）与 `Cultivation-Way-Core` 的两个后台线程。
- **GM-02（P1）**：新增“Mod 加载期与热重载预算”条目：`validate` 全量定义 N 条的耗时上限、`content_hash` 计算方式（流式/分块）、`DataRevision` 递增后派生缓存重建的预算；未实测前标 `[待实测]` 并进 `PERF_BUDGET` 的 GAP 列表。
- **GM-03（P2）**：把“事件/钩子回调预算”写进 13 章：单事件订阅者上限、每 tick 钩子调用上限（建议只允许决策边界，不设每 tick 通用钩子）、超限时的降级（禁用该订阅并记 `Fact::HookBudgetExceeded`）。

### 10.2 对第 20 章《内容数据大全：生物图鉴与交互规则》的建议

- **GM-04（P0）**：在 §2“数据与登记字段”补 `DefBase` 公共字段：`id`（强制 `mod_id:local`）、`abstract`、`base`（单父）、`mixins`（多父，显式顺序）、`tags`、`schema_version`、`source`（只读，由加载器填）。给出 RON 样例（可直接用 §8.4.1 的 `CreatureDef`）。
- **GM-05（P0）**：目录与文件命名约定写成规范：`content/<type>/` 为类型目录，文件名自由但建议 `snake_case`；**禁止**用文件名决定加载顺序（与 Stellaris 的 `!`/`zz_` 前缀、KeeperRL 的目录顺序相反）。
- **GM-06（P1）**：新增“数值修正器”小节：`StatMod{stat, op: Add|Mul, value}`（借鉴 SoS `>ADD/>MUL`、CDDA `relative/proportional`），并规定叠加顺序 `result = (base + ΣAdd) × ΠMul`（与逐鹿 `ModifierPipeline` 的 `(base+ΣAdd)×ΠMul` 一致，33 报告）。
- **GM-07（P1）**：为天气/地形/神力各加一份 schema 草案（可直接采用 §8.4.2–8.4.4）：`WeatherDef` 只允许改 `moist`/雪位/温度修正/风/能见度/互斥标签（与 A-01/A-02 一致）；`PowerDef` 用 `target: Brush` + `cost` + `preview(undo: true)` + 闭集 `PowerEffect`；`TerrainDef` 带 `temp_offset_c`、`fire_fuel`、`walk_cost`、`transitions`。
- **GM-08（P1）**：新增“内容 ID 迁移”小节：`migrations/ids.ron` 支持 `old → new` 链式解析与冲突报告（借鉴 ChineseName `PackageMigrations.cs` 的 `rename-conflict`/`missing-rename-target` 诊断），并规定 `schema_version` 升级时旧档/旧 Mod 的迁移路径。
- **GM-09（P2）**：为生物/物品/建筑加“精灵帧元数据”引用：`sprite` 指向 `SpriteSheet`（`frame_size`、`frames[{file,pivot,rect,duration_ms,events}]`、`animations`），与 25 章共享同一 schema（参考 CW `sprites.json` 的 Pivot/Rect 字段与 AT 报告的 10 fps 默认）。
- **GM-10（P2）**：本地化键命名规范：`<kind>.<id>.<field>`（如 `creature.frost_wolf.name`），语言码用 BCP-47，`zh-Hans`/`zh-Hant` 明确区分（修正 NML 的 `cz/ch`）；缺翻译回退 `en → key` 且缺键计数进校验报告。

### 10.3 对第 23 章《联机与 Mod》的建议

- **GM-11（P0）**：用 §8.3 的 `ModManifest` 替换/补强 23 章现有清单草案，必须包含：`id` 命名空间、`depends[{id, range}]`、`optional_depends`、`incompatible_with`、`required_capabilities`/`provides_capabilities`、`load_if`、`game_version/api_version/data_schema/save_schema` 四层、`permissions`、`migrations`；并写明“NML 的版本治理空白不可引用为先例”（呼应 INBOX 2026-12-17T22:05 theme-13 correction）。
- **GM-12（P0）**：补丁语法写成闭集规范：`Patch{target, ops:[Replace|Merge|Append|Remove|Relative], when}`；`target` 为稳定 ID；每条 op 记 `SourceTrace`；提供 `wb mod trace` 查询“最终值来自哪”；冲突报告列出 `MissingTarget`/`SkippedByWhen`/`UnknownField`/`TypeMismatch`。对比表保留 CDDA/KeeperRL/RimWorld/SoS 四范式（§7.2）。
- **GM-13（P0）**：存档部分与 F3 对齐：段 20 `mod_data`（`ModId → {schema_version, state}`，未知保留，影响模拟者进 `world_hash`，写经 `save.before/load.after`）；把 ChineseName `MapStats.custom_data` 与 CW `cw_map.wbox` 旁路列为反例，并注明 CW 迁移函数 `NotImplementedException` 的教训。
- **GM-14（P1）**：钩子/事件小节补：`Fact` 显式派发；`HookDispatch` 订阅按 `(mod_id, handler_id)` 唯一；单事件递归深度上限（借鉴 PoliticalWorld `MaxEventDispatchDepth`）；逐订阅者 `try/catch` 隔离并记错误计数；`WorldQuery` 显式上限 + `GetWorldSessionId` 失效缓存；禁止每帧全量扫描（`docs/en/world-lifecycle.md`、`KNOWN_RISKS.md` §8）。
- **GM-15（P1）**：热重载三档（`Off`/`NewWorldOnly`/`SafeFields`）与“不承诺卸载/不热编译”写死；列出 NML `[Hotfixable]` 与 `AssetLibrary<T>::Add` 覆写不更新引用的证据（`w06-modloader-wiki/Mod进阶教程8-模组重载.md`）作为“为什么不做”。
- **GM-16（P1）**：校验与诊断小节补：`validate` 错误格式 `(mod_id, file, line, col, json_path, 期望/实际)`；可配置误报抑制（借鉴 `ck3-tiger.conf` 的 `filter` 规则）；诊断报告默认字段（借鉴 PoliticalWorld `GetSupportReport`、HugsLib 日志附 Mod 与补丁清单）；`--mods.lax` 仅告警且禁入多人严格房。
- **GM-17（P2）**：联机握手补 `(game_version, data_hash, enabled_mods[{id,version}])` 三元组；`content_hash` 不一致拒绝并列出差异 Mod；回放 `data_hash` 不匹配拒绝或标外部输入（与 D-04、F4 一致）。
- **GM-18（P2）**：分发与治理补“默认不启用 + 显式确认 + 失败回滚 + 权限清单 + 内容哈希”（借鉴 NML `ModDownloadService` 新下载禁用与 `ModEnablePlan` 事务回滚）；签名/商店索引列为 P3 并给出重访触发条件。

### 10.4 对第 25 章《美术素材规格与像素动画管线》的建议

- **GM-19（P1）**：把 `SpriteSheet`（§8.4.7）定为 20/25 章共享的资产元数据 schema：`frame_size`、逐帧 `pivot/rect/duration_ms/events`、`animations` 映射；默认 10 fps（100 ms），事件帧与 05/20 章的 `Act(play_anim)` 对齐。
- **GM-20（P1）**：资产路径规范：`assets/sprites/<entity_id>/...`、`assets/audio/...`、`assets/fonts/...`；覆盖规则用 `Patch` 或同名覆盖并记来源；Mod 前缀命名空间由加载器强制（参考 Mindustry `sprites/` 与 `sprites-override/` 的“覆盖层”思想，但不用其运行时打包）。
- **GM-21（P2）**：`assets/LICENSE` + `mod.ron` 的 `license` 字段；`validate` 对缺失许可做告警；中文字体等大体积资产（AW3 内置 `FZbeiwei` AssetBundle 的做法）须在 25 章标注体积/许可风险与子集化要求。
- **GM-22（P2）**：离线 `pack_atlas` 与 `assets/manifest.ron`（文件 + SHA-256 + 尺寸）纳入 25 章工具链；`content_hash` 包含资产清单哈希，但不把二进制资产塞进 RON。

### 10.5 开放问题（拟转投 `INBOX.md`）

- **Q-GM-01**：`content/<type>/` 的类型清单由谁维护？建议 20 章给一份权威表（creature/terrain/biome/weather/power/item/building/spawn_group/culture/event/rule/sprite/audio），`wb_data` 按表注册；新增类型是否允许 Mod 自带 `type`？（建议 P2 前不允许，避免 schema 失控。）
- **Q-GM-02**：`Patch::Relative` 的 `Mul` 在整数/定点下的舍入规则（向零/四舍五入/银行家舍入）与叠加顺序（`Add` 先于 `Mul` 还是按文件顺序）需在 20/23 章定死并配等价测试。
- **Q-GM-03**：`load_if` 是否允许按 DLC/资料片（类似 RimWorld `IfModActive` 的官方 DLC）与按“能力”条件？建议只允许 `game_version`/`mod_loaded`/`capability` 三种，保持可枚举。
- **Q-GM-04**：Mod 的 `permissions` 在 P0–P2 只是声明还是要做强制？建议 P0–P2 只做展示与诊断，P3 随 `wb_script`/网络/文件权限一起强制。
- **Q-GM-05**：`WorldQuery` 的上限默认值（如 `GetKingdoms(64)`、`GetActors(512)`）与超限行为（截断 + 告警 vs 报错）需与 13 章预算、D-06 空间索引对齐。
- **Q-GM-06**：`mod_data` 段 20 中“影响模拟”的边界由谁判定？建议由字段 schema 标注 `#[sim_state]`，`world_hash` 只含带标记者；展示性字段（UI 偏好、已读提示）不入哈希。
- **Q-GM-07**：是否支持“纯补丁 Mod”（只有 `patches/`，无 `content/`）？建议支持，并在 `wb_mod` 计划期把它排在所有被它 `target` 的 Mod 之后（参考 CDDA `mod_interactions` 的“紧跟目标”语义）。
- **Q-GM-08**：Mod 资产覆盖是“同名相对路径后者胜”（RimWorld/SoS）还是必须显式 `Patch`？建议**内容定义必须显式 Patch，纯资产（贴图/音频/字体）允许同名覆盖并记来源**，兼顾安全与易用。

---

## 11. 证据锚点索引（摘要）

**本地克隆（`repos/ext-mods/`）**
- `ModExample/mod.json:1-13`；`ModExample/content/ExampleEventHandlers.cs:1-11`；`ModExample/content/handlers/ExampleWorldLogMessageHandler.cs:8-16`；`ModExample/content/ExampleItems.cs:26-115`；`ModExample/Locales/items_lang.csv`；`ModExample/default_config.json`
- `ChineseName/Source/ModClass.cs:15-53`；`Source/Naming/Contracts.cs:9-16,184-237,258-298,300-308`；`Source/Naming/Configuration.cs:9-32,54-59,429-478,584-585,759-777`；`Source/Naming/PackageMigrations.cs:10-45`；`Source/Naming/NamingService.cs:199-215,423-428,637`；`Source/Naming/Game/WorldNamingStore.cs:13,249-276,308-328`；`Content/NamingPacks/place-history.naming.json:1-30`；`Locales/onomastics.csv:1-3`；`Tests/game/packages.script:1-65`；`Tools/game.py:1-30`；`Addons/*/mod.json`
- `PoliticalWorld/src/PoliticalWorld/API/PoliticalWorldAPI.cs:53-70,493-522,660-668`；`src/PoliticalWorld/API/Events/PoliticalEventBus.cs:300-317,319-392,520-574`；`API_VERSIONING.md`；`KNOWN_RISKS.md`；`docs/en/{data-storage,validation-diagnostics,common-mistakes,world-lifecycle}.md`；`examples/01_First_Addon/{mod.json,Main.cs}`；`examples/08_World_Data/Main.cs:31-58`
- `Cultivation-Way-Core/Code/CW_Core.cs:24,50-117,120-147,161-240,271-278`；`Code/Save/{CW_SaveManager.cs:11-43,SaveVersionManager.cs:7-12,AbstractSavedData.cs:6-28}`；`Code/HarmonySpace/H_SaveManager.cs:11-84`；`Code/Addon/CW_Addon.cs:5-16`；`Code/Implementation/{Actors.cs:13-60,Terraforms.cs:5-14,Elements.cs:9-27}`；`Code/Library/CW_GodPowers.cs:23-80`；`GameResources/actors/races/Wu/unit_male_1/sprites.json:1-20`；`Locales/{cz.json:1-10,common.csv:1-2}`；`docs/contents_index/save.md`

**本地其他仓库（`repos/`）**
- `18-cataclysm-dda/src/mod_manager.cpp:253-331,477-526`；`src/init.cpp:463,553-584,586-625`；`src/generic_factory.h:245-298,869-955,1435-1475`；`data/mods/{default.json,Magiclysm/modinfo.json,Xedra_Evolved/modinfo.json,Megafauna/monstergroups/misc.json,aftershock_exoplanet/itemgroups/item_groups.json,aftershock_exoplanet/maps/nested/road.json,Sky_Island/mod_interactions/magiclysm/constructions.json,Magiclysm/effect_on_conditions/attunement_choices.json,Sorcerer/modinfo.json}`
- `35-dfhack/docs/guides/modding-guide.rst:38-98,142-163,239-330,344-402,404-470,577-650`；`35-dfhack/scripts/AGENTS.md:1-5`；`35-dfhack/scripts/bodyswap.lua:1-30`
- `07-keeperrl/main_loop.cpp:536-568,921-924,926-953`；`game_config.h:52-69`；`pretty_archive.cpp:130-165,271-284,378-430`；`data_free/game_config/{biomes.txt:83-105,132,spells.txt:1-40,build_menu.txt:45-63,91-92}`
- `12-mindustry/core/src/mindustry/mod/Mods.java:36,48,519,591-620,725-733,803-830,836-900,940-956,1411-1440`；`Mod.java:8-50`；`Scripts.java:19-46,88-100`；`ContentParser.java:498-515`

**网页/文档（`web_refs/ext-mods/SOURCES.md`）**
- S01 AW3；S02 PowerBox；S03 WarBox；S04 Diplomacy Overhaul；S05 worldbox-distillation；S08 w06 wiki；S21–S29 DFHack/DF；S30 Harmony；S31 HugsLib；S32–S34 RimWorld/VEF；S40–S43 KeeperRL/Mindustry；S50–S58 Starsector/SoS/Stellaris/CK3

---

## 12. 局限与未验证项

1. **未运行/未编译**：4 个克隆与本地仓库均只做静态阅读；`mod.ron`/schema/RON 片段是 `[设计]` 草案，未经过 `serde`/RON 解析器与 `wb_data` 校验器验证。
2. **WorldBox 宿主内部不可见**：NML 与 Mod 只能证明“Mod 侧如何调用/如何失败”；宿主 `AssetManager`/`SmoothLoader`/`MapStats.custom_data` 的内部实现依赖第三方观察（32 报告已标注不可见项）。
3. **GitHub 元数据不完整**：REST API 配额耗尽，未取得完整星标/提交历史/Release 信息；部分仓库许可仅据 GitHub 页面或仓库 LICENSE 文件，AW3/PowerBox/ModernBox 等未声明许可，本报告不为其做法律判断。
4. **Paradox 官方 wiki 被 JS 挑战拦截**（S58），Stellaris/CK3 的加载顺序、错误日志格式等未引用官方文档；Starsector 加载器的合并/覆盖内部语义未验证（`[未验证]`）。
5. **Songs of Syx 官方 modder 文档仓库正文为空**（S53），`V71` 细节来自社区指南（S52，`[社区文档]`），未在游戏内实测；`TEXTURE_CACHE_SIZE` 的“4069 bytes”按原文照录，未核验。
6. **RimWorld 本体闭源**：PatchOperations 与 LoadFolders 语义来自社区 Wiki（S33/S34），非 Ludeon 官方规范；Harmony/HugsLib/VEF 为开源仓库但未逐一读源码，结论限于 README/About.xml/示例 XML。
7. **待核验**：① ChineseName 的 `MapStats.custom_data` 在 WorldBox 存档中的具体持久化时机（仅见 `WorldNamingStore` 写入与 `packages.script` 的读档行为断言）；② `Mindustry` 的 `contentOrder` 与旧目录名兼容在真实 Mod 中的使用率；③ `CDDA` 的 `monstergroup` 是否支持 `extend`（本次只看到整份重定义与 item_group 的 `extend`）；④ `Stellaris` 的 `!` 前缀文件是否确实覆盖 vanilla 事件（仅据 Planetary Diversity 文件名 `[推断]`）。
8. **未覆盖的生态**：本次未深入 Stardew Valley（SMAPI）、Terraria（tModLoader）、Minecraft（Fabric/Forge）、Factorio、Oxygen Not Included 等成熟 Mod 生态；若后续需要“脚本/沙箱/数据驱动”的更多对照，建议补 SMAPI（C# + Content Patcher 的 JSON 补丁）与 Factorio（Lua 数据阶段/控制阶段分离）两个样本。
