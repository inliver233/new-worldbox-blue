# I-10 探索报告：Art Pack / Theme Swap —— 可热换美术包与主题系统

> - 议题：I-10（天马行空实验室）｜阶段：exploration｜日期：2026-12-21
> - 范围：把《新世界盒》的美术资产（世界图集 `assets/art`、UI 图集/九宫格/主题 `assets/ui`、字体 `assets/fonts`）彻底剥离为**可替换的「美术包（Art Pack）」+「主题（Theme）」**：换一套像素风格、图标、生物精灵、字体、UI 皮肤只需替换数据包或切换 pack 目录而不改代码；并且**可校验、可回退、可并行制作**（含程序化生成包、AI 辅助生成包、社区 mod 包）。本报告给出外部成熟做法、Art Pack 目录/清单格式、运行时加载与校验、热替换/开发时替换、与 `wb_render::atlas`/`wb_app`/`wb_mod` 的接口、回退 `FirstAtlas` 的策略、与 D46/D38/D40 的关系、替换演练验收、成本风险，以及采纳建议与 V0/V1/V2 路径。
> - 本地锚点（文档仓 `E:/新worldbox项目调查/参考项目`）：`synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md` §6（行 416–515：6.1 目录约定行 418、6.5 许可行 492、6.6 AI 登记行 500、6.7 版本锁行 508）；`synthesis/blueprint/ext-research-art-asset-sources.md`（许可白名单/调色板许可现实）；`workspace/state/directives.csv:39`（D38 分层可替换）、`:41`（D40 真可玩/局部快速替换）、`:43`（D42 敏捷可玩优先）、`:44`（D43 V0 冻结）、`:45`（D44 依赖白名单）、`:47`（D46 单一真源）、`:48`（D47 V0 接线计划）；`CLAUDE.md`（2026-12-21 版）D48（V1 范围裁决：Ideas P1 统一 V1 后，V1 执行在 V0/M9 关闭后）、D49（`wb_app` 默认 feature 为空、bevy 仅可选 feature `bevy_view`）、D50（并发口径）、D51（子进程授权最大化）；`synthesis/ideas/I-09-arena-programming/{exploration,verdict}.md`（独立隔离/门控写法）。
> - 本地锚点（游戏仓 `E:/新worldbox项目调查/game`）：`assets/art/manifest.json`（行 2 `asset_version`、行 9–18 palette、行 19–111 atlas 7 页、行 4326–4372 icons 命名空间、行 4619–4641 fonts 回退链、行 4653 regenerate）；`assets/art/README.md`；`assets/ui/README.md`；`assets/ui/theme.ron:1-36`；`crates/wb_render/src/atlas.rs`（行 44 `MAX_ATLAS_PAGES`、行 86 `AtlasFrame`、行 127 `frame_uv`、行 150 `AtlasBudget`、行 218 `frame_name`、行 331 `Dir`）；`crates/wb_render/src/atlas/{atlas_meta,anim,palette,artdef,registry}.rs`（`registry.rs:152` `SpriteRegistry`、`:544` `IconRegistry`、`:723` `missing_in_atlas`、`:757` `coverage`、`:799` `IconSources`）；`crates/wb_render/src/palette.rs`（P01–P64，P60=`#ff3b30`）；`crates/wb_app/src/atlas.rs`（行 28 `FirstAtlas`、行 94 `generate_first_atlas`、行 507 `first_atlas()`）；`crates/wb_app/src/ui/font.rs:385`（`FONT_ASSETS_DIR`）、`:393`（`WB_FONT_DIR`）；`crates/wb_mod/src/hash.rs:27-33`（`DOMAIN_OVERLAY/CONTENT/SHAPE/MOD`）；分支 `feat/v0-app-three:crates/wb_app/src/assets.rs`（行 31 `ART_DIR_REL`、行 699 `ArtBank`、行 809 `find_art_dir`、行 870 `ArtBank::load`、行 1551 `real_art`、行 1567 `world_art`）；`tools/art/{gen_assets,validate_assets}.mjs`、`tools/ui_assets/{gen_ui_assets,check_ui_assets}.mjs`；`docs/MODDING_TEMPLATE.md`、`docs/ARCHITECTURE.md`。
> - 外部资料：`web_refs/idea-i10-artpack/SOURCES.md`（2026-12-21 经代理只读抓取，27 项快照/摘录 W10-01…W10-27：Minecraft Wiki Resource pack / Pack format、Factorio Mod structure / Data lifecycle、Stardew Content Patcher author guide、Terraria Wiki Resource Pack、RimWorld Wiki Textures / Mod folder structure、Godot Mod Loader GitHub + Wiki（Mod Structure / Overwriting Game Resources）、Bevy `AssetPlugin` / `asset::processor` 文档与 `hot_asset_reloading`/`asset_loading` 示例、Godot Import process / Importing images、Aseprite CLI、TexturePacker Docs、CDDA `doc/TILESET.md`、OpenTTD NewGRF、WorldBox Steam 页、Lospec Palette List、PixelLab、Retro Diffusion、Steamworks Content Survey（AI 披露）；失败/未采用 12 条如实记录于 SOURCES.md §二）。未运行任何被调研项目。
> - 证据口径：蓝图/代码锚点写 `文件:行号` 或行内编号；网页写 URL + 抓取日期 2026-12-21 + 快照文件名；推断/归纳/估算/待验证分别标 `[推断]`/`[归纳]`/`[估算]`/`[待验证]`。全文采用《新世界盒》统一术语（逻辑刻 tick、帧预算、内容哈希 `content_hash`、世界哈希 `world_hash`、`FirstAtlas`、`ArtBank`、主题令牌、九宫格、图集锁 `art.lock.json` 等）。

---

## 0. 结论速览（先给判断，后文给证据）

### 0.1 一句话结论

**把美术资产做成「数据包 + 清单 + 锁 + 校验器」的 Art Pack v1 是值得做的、且与 D38/D40/D46 高度同向的架构增强；但它是表现层设施，不改变模拟确定性、不新增玩法，应按「V0 只留接口与校验脚本、V1 做切换与回退链、V2 门控社区包/AI 包/局部覆盖」分阶段采纳（建议裁决方向：`adopted_B_staged` 的 Art Pack 变体）。**

具体形态：**核心包（core pack）继续就是现有的 `assets/art` + `assets/ui` + `assets/fonts`**（D46 的单一真源路径不迁移，只加一个索引清单 `assets/artpack.ron` 把三者登记为一个 `kind: base` 的包）；任何替代美术包是一个同构目录（`artpacks/<pack_id>/`），用 `artpack.ron` 声明版本、兼容区间、调色板、图集/主题/字体清单、回退别名、许可与 AI 披露；运行时由**统一的包解析器**（`ArtPackResolver`）按「激活包 → 别名/模板回退 → 核心包 → `FirstAtlas` 程序化回退 → 占位诊断」五级链解析，经校验后**在帧边界原子切换**；任何时刻**旧包在新包完全校验通过前保持可用**，失败即回滚并给出 `Diagnostic`。

### 0.2 核心判断（十条）

1. **「换美术不改代码」的关键不是文件放哪，而是「稳定寻址 + 统一解析 + 原子切换」三件事。** 外部成熟做法（Minecraft 的 `assets/<namespace>` 覆盖 `minecraft` 命名空间，`web_refs/idea-i10-artpack/SOURCES.md` W10-01；Godot Mod Loader 的 `overwrites.gd` 资源覆盖，W10-12；RimWorld 的「所有 mod 纹理进入同一内容加载器，强烈建议加前缀或独立目录避免碰撞」，W10-08）都在解决同一问题：**代码只认语义 ID/帧名，不认路径和像素**。本项目已经有一半：帧名规则 `frame_name(entity_id, anim_tag, dir, frame)`（`wb_render/src/atlas.rs:218`）、图标 ID `IconId`/`IconRegistry`（`wb_render/src/atlas/registry.rs:544`）、命名空间隔离 `ui_icon_*` vs `art_icon_*`（`assets/art/manifest.json:4353`、D46 `directives.csv:47`）。缺的是**包这一层**：清单、版本、校验、切换、回退链。
2. **清单（manifest）是唯一入口，且必须「最小必需 + 显式格式版本 + 兼容区间」。** Minecraft 只有 `pack.mcmeta` 是必需文件（"This is the only mandatory file."，W10-01），用 `pack_format`/`min_format`/`max_format`/`supported_formats` 声明兼容范围，不匹配就标 `incompatible`（W10-02）；Factorio 只有 `info.json` 必需，带 `factorio_version` 与依赖表达式（W10-03）；Terraria 没有 `pack.json` 就不被识别（W10-07）；Stardew Content Patcher 用 `content.json` 的 `"Format": "2.9.0"`（W10-05）；Godot Mod Loader 做「游戏与 mod 版本兼容检查」（W10-10）。**Art Pack v1 必须有自己的 `pack_api`（宿主可读格式版本）与 `extends`（依赖的 base 包及版本区间），并在不兼容时「可读但不激活」而非崩溃。**
3. **覆盖语义要分层：整包替换（base）+ 主题叠加（theme）+ 增量补丁（overlay）。** 外部做法里，Minecraft 是「整文件替换 + 语言文件合并」混合（W10-01）；Stardew Content Patcher 区分 `Load`（整资产加载）、`EditImage`（改图像局部/透明叠加/扩尺寸）、`EditData`（改数据条目），且「Any number of content packs can edit the same image」（W10-05）；CDDA tileset 有 `fallback` 图集与「expansion from a mod」的扩展图集（W10-21）。本项目最该先做的是**整包替换 + 主题叠加**（成本最低、语义最清、可完全校验），局部 `EditImage` 式增量留到 V2 门控。
4. **主题（Theme）与美术包（Art Pack）应当正交，而不是把主题塞进美术包。** 本项目已有事实上的主题文件 `assets/ui/theme.ron`（9 令牌 + 玻璃渐变 + 字体句柄 + 图集路径 + 状态规则 + 预算，`game/assets/ui/theme.ron:4-36`），而世界调色板是 `wb_render::palette` 的 64 色常量与 `assets/art/palette.*`（`assets/art/manifest.json:9-18`）。建议：**Art Pack 提供完整资产与默认主题；Theme Overlay 只改调色板映射、UI 令牌/玻璃/状态规则、九宫格切片、字体链，不改语义 ID 集合**。这样「换一套 UI 皮肤但保留世界像素」「换一套世界调色板但保留 UI」都能做到，且各自可独立校验。
5. **加载顺序必须确定且可解释。** Factorio 的规则最干净：「先看依赖链深度（短的前），同深度按内部名自然排序」（W10-04）；Minecraft 是「最底下的包先加载，上面的替换或合并」（W10-01）。本项目应写死：**core（base）→ theme overlays（按 `priority` 升序、同优先级按 `id` 字节序）→ mod asset packs（按 `wb_mod` 的加载序 `(topo_layer, mod_id, path)`，与 `docs/MODDING_TEMPLATE.md` §0 的四条铁律一致）**；同一条目多包命中时「后者覆盖前者」，并把最终来源写进诊断（`source_pack`）。
6. **确定性红线：美术包永远不进模拟、不进 `world_hash`、不进 `content_hash`。** 本项目 `world_hash`/`StateHash` 节奏与 `wb_mod` 的 `overlay_hash`/`content_hash`/`shape_hash` 已固定（`wb_mod/src/hash.rs:27-33`）。美术包只影响表现层像素；它应有一个**独立的、仅表现层的** `artpack_hash`（域分隔 `wb_artpack.v1`，仿 `wb_mod` 域分隔写法），可写进截图/回放元数据与联机握手作为「外观提示」，但**不得**成为任何模拟哈希的输入。验收必须包含「同一存档/同一 tick 序列在两套美术包下 `world_hash` 逐字节一致」。
7. **回退链要分级且每级可观测。** 本项目已有第一级现实回退：`feat/v0-app-three` 的 `ArtBank` 读不到 `assets/art` 时由 `world_art()` 回退程序化 `FirstAtlas`（`assets.rs:1551-1575`；`wb_app/src/atlas.rs:94`）。Art Pack 把它推广为五级：**L0 激活包精确帧 → L1 包内别名/模板回退（如物种缺帧回退同模板基础体型、图标缺 16px LOD 回退 32px 缩放）→ L2 核心包同名帧 → L3 `FirstAtlas` 程序化（仅世界瓦片/树/人物/装饰）→ L4 占位（UI 洋红块/图标占位 + 诊断）**。每一级命中都计数并进 `artpack_report.json`；**不允许静默回退到「帧 0」**（`assets.rs` 已注明「不再回退帧 0=深海」）。
8. **「热替换」只承诺「帧边界原子切换 + 失败回滚」，不承诺「运行中逐像素热重载」。** Bevy 的 `AssetPlugin` 有 `watch_for_changes_override` 与 `meta_check`（W10-13），官方示例说明热重载是开发期特性（W10-15）；但本项目的 `ArtBank` 是把 7 页 PNG 合并为单一 `AtlasData` 的运行时结构（`assets.rs` 模块文档），切换意味着重建图集/注册表/纹理并刷新实体索引。因此：**开发期**用文件监听或 `WB_ART_PACK` 环境变量 + 重启/重载命令（成本低）；**运行时**只在设置界面或控制台命令里做「staging 加载 → 全量校验 → 帧边界 swap → 旧包延迟释放」。不做「一个包改了一张图就立刻上屏」的逐帧热重载（V2 视需求）。
9. **许可与 AI 披露必须做成清单字段 + 校验闸门，而不是文档约定。** 蓝图 25 章已规定许可白名单（CC0/OGA-BY/CC-BY 4.0/OFL；禁 CC-BY-SA/GPL/NC）与 AI 登记字段（`ai_assisted`、`ai_tools`、`ai_prompt_digest`、`human_edit_note`，AI 直接像素 ≤30%，T0 轮廓 0%）（`ART_CONTENT_PIPELINE_PLAN.md:492-507`）；Steam 要求开发者在 Content Survey 里披露 **Pre-Generated**（随游戏发行、开发期用 AI 工具生成的任何内容）与 **Live-Generated**（运行中由 AI 生成）并承诺不含侵权内容（W10-27）。Art Pack 让第三方包进入游戏后，**每个包都必须自带 `credits` 与 `ai` 块**，校验器对缺失/越界字段直接拒载或标红；AI 工具（PixelLab、Retro Diffusion 等，W10-25/W10-26）只作为**离线制作工具**，不成为运行时依赖。
10. **社区包是 V2 的事，且要「默认不信任」。** 外部教训：RimWorld 纹理全进同一加载器容易撞名（W10-08）；Godot Mod Loader 强调「禁用 mod 不留痕迹」与 Mod Profiles（W10-10）；本项目 I-09 已确立「社区数据包默认禁用、先无头试跑再启用」的教训。Art Pack 社区包在 V2 之前只允许本地目录、经 `artpack validate` 全量校验、默认不自动加载；不做在线商店、不做自动下载、不做包内脚本。

### 0.3 推荐路线（三档）

- **V0（随 V0 垂直切片，零新页面、最小改动）**：给核心资产加一个 `assets/artpack.ron` 索引清单（`kind: base`，`id: "core"`，`pack_api: 1`）；把 `find_art_dir()`/`WB_ART_DIR` 的解析泛化为 `WB_ART_PACK`（指向包目录，未设时走核心包，行为不变）；`theme.ron` 的 `assets.atlas` 等相对路径改为「相对包根」；补一个**只读校验脚本**（Node 或 Rust 测试）：清单 schema、文件 sha256 与 `manifest.json` 对账、`AtlasMeta::validate()`、调色板闭合、图标覆盖（复用 `IconRegistry::missing_in_atlas`/`coverage`，`registry.rs:723,757`）、字体回退链字段、许可/AI 字段；生成 1 个**测试夹具包**（只改调色板映射的 `palette-swap` 变体，放 `tests/fixtures/` 或 `tools/art/` 输出，不随发行包）。**不新增设置界面、不新增 crate、不改 `wb_sim`/`wb_world`。**
- **V1（V0 可玩闭环稳定后）**：`wb_render::atlas::pack`（std-only 清单/校验/回退解析）+ `wb_app::artpack`（发现/加载/暂存/原子切换/诊断）；`WorldArt` 从 `&'static dyn WorldArt` 泛化为可替换 `Arc<dyn WorldArt + Send + Sync>`；支持「base + 1 个 theme overlay + 至多 1 个本地 mod 包」；设置界面「美术包 / 主题」下拉（只列已校验通过的本地包）+ 失败回滚 toast；`wb_headless artpack validate <dir>` 与 `--art-pack <dir>`；CI 许可/AI 闸门；替换演练脚本（换包 → 截图 diff → 还原）进合并门禁。
- **V2（门控）**：社区包目录（本地浏览 + 导入 zip + 校验 + 启用/禁用，不联网）、包内局部覆盖（类似 Content Patcher `EditImage` 的「同尺寸局部替换/透明叠加」）、AI 辅助包的登记与审查工作流、按世界偏好指定外观包（仅 cosmetic 字段）、开发期文件监听热重载。**在线包市场、自动下载、包内脚本、运行时像素重绘一律不做。**

### 0.4 与既有裁决/约束的一致性

| 约束 | 关系 | 说明 |
|---|---|---|
| D38（分层/可替换，`directives.csv:39`） | 正向 | 美术包是「表现层可替换」的最直接落地：资产数据与代码解耦，换风格只换包 |
| D40（真可玩/局部快速替换，`:41`） | 正向 | 不改玩法与模拟；「哪块不好看只换哪块（主题/调色板/字体/图标包）」 |
| D42（敏捷可玩优先，`:43`） | 约束节奏 | V0 只做零成本接口预留与校验；完整切换 UI 放 V1 |
| D43（V0 冻结非 V0 新派，`:44`） | 约束范围 | 本设想**不申请** V0 新页面/新 crate；V0 清单只含「清单文件 + 路径参数化 + 校验脚本 + 夹具包」 |
| D44（依赖白名单，`:45`） | 正向 | 不新增 crate 依赖边；`wb_render::atlas::pack` 仍是 std-only；`wb_app` 加载层在 L4 |
| D46（单一真源，`:47`） | 兼容 | 核心包 = 现有 `assets/ui/atlas_ui.*` + `assets/fonts/` + `assets/art`；替代包在**同一接口**上整包替换，命名空间（`ui_icon_*`/`art_icon_*`）与回退链（Fusion Pixel → Noto 子集 → bitmap8）不变 |
| D47（V0 接线计划，`:48`） | 兼容 | 不影响 W1–W9 波次；V0 清单项可挂到既有资产/字体任务里顺带完成 |
| D48（V1 范围裁决，`CLAUDE.md` 2026-12-21） | 约束节奏 | Ideas 的 P1 统一放在 V1 之后、V1 执行在 V0/M9 关闭后——本设想 V1 档位与此一致，不提前占用 V0 资源 |
| D49（`wb_app` 默认 feature 为空，bevy 仅 `bevy_view`） | 兼容 | 切换界面/运行时热切换只在 `bevy_view` 可玩构建里提供；默认构建（无 bevy）只保留 `ArtBank`/`FirstAtlas` 数据加载与校验，不引入 Bevy 依赖 |
| I-03 内容 API | 正交 | 美术包不改内容定义（物种/规则/物品）；只把「内容 ID → 精灵/图标」的映射换掉；`content_hash` 不含美术包 |
| I-09（独立隔离/门控） | 借鉴 | 社区包默认禁用、门控、独立哈希域、不建新 crate 直到需要 |
| 25 章 §6（`ART_CONTENT_PIPELINE_PLAN.md:416-515`） | 继承 | 沿用 `src/data/build/atlas/licenses/preview` 分层、`art.lock.json`、许可白名单、AI 登记、`make art` 流水线；Art Pack 是这些约定的「包化外壳」 |
| M-14 哈希 / 确定性 | 红线 | `artpack_hash` 仅表现层，不入 `world_hash`/`content_hash`/`shape_hash` |

---

## 1. 外部调研：成熟做法与来源（2026-12-21）

### 1.1 对照总表

| 项目/引擎 | 机制 | 清单文件 | 覆盖粒度 | 版本兼容 | 加载顺序/回退 | 来源 |
|---|---|---|---|---|---|---|
| Minecraft Java | Resource Pack（文件夹/zip） | `pack.mcmeta`（唯一必需）+ 可选 `pack.png` | `assets/<namespace>/…` 整文件替换；语言文件合并；`overlays/` 版本目录 | `pack_format` → 25w31a 起 `min_format`/`max_format` + `supported_formats`；不匹配标 `incompatible` | 最底下的包先加载，上面的替换或合并；默认包内置不可取消；缺键回退低优先级 | W10-01、W10-02 |
| Minecraft Bedrock | Resource Pack | `manifest.json`、`.mcpack` | 同上（Bedrock 目录 `resource_packs`/`development_resource_packs`） | 支持 subpacks、custom settings | 内置 `vanilla` 包 | W10-01 |
| Factorio | Mod（文件夹/zip） | `info.json`（唯一必需） | `data.lua`/`data-updates.lua`/`data-final-fixes.lua` 三阶段原型定义；`locale/`、`thumbnail.png`（约 144×144） | `factorio_version` 单一主版本；依赖表达式 `! ? + (?) ~` + 版本比较 | 先依赖链深度（短的前），再内部名自然排序；依赖者后加载 | W10-03、W10-04 |
| Stardew Valley | Content Patcher 内容包 | `content.json`（`"Format": "2.9.0"`） | `Load` 整资产；`EditImage` 局部替换/透明叠加/扩尺寸；`EditData` 增删改数据条目；`Include`；Tokens/conditions/玩家配置/翻译 | `Format` 版本；每个 Action 文档化 | 多个内容包可编辑同一图像；更新频率（update rate）可配 | W10-05 |
| Terraria | Resource Pack | `pack.json`（必需；无则不被识别）+ 可选 `icon.png` | 覆盖 sprites、music、sound effects、translations；`ResourcePacks` 目录 + Images/Music/Sounds/Localization | `pack.json` 含 Name/Author/Description/Version | 资源包菜单启停；支持 Steam Workshop 订阅 | W10-07 |
| RimWorld | Mod 文件夹 | `About/`（必需）+ `LoadFolders.xml`（可选） | `Textures/` 纹理、`Defs/`、`Patches/`、`Languages/`、`Sounds/`；`Versioned Folders` | 版本化目录 + `LoadFolders.xml`；`ModIcon.png`（1.5，32/64 px） | 所有 mod 纹理进入同一内容加载器，**建议加前缀或独立目录防撞名** | W10-08、W10-09 |
| Godot（通用 mod 加载器） | Godot Mod Loader（zip 包） | manifest + `overwrites.gd` | `overwrites.gd` 声明资源覆盖/放置；建议只覆盖 Resource 子类（图像/音频）；支持脚本/场景 | 游戏与 mod 版本兼容检查；依赖与加载顺序 | 禁用 mod 不留痕迹；Mod Profiles；来源 Steam Workshop/Thunderstore/本地 `/mods` | W10-10、W10-11、W10-12 |
| CDDA | Tileset（gfx 目录） | `tileset.txt`、`tile_config.json`、`tile_info.json` | 图集分片 + `fallback` 回退图集（ASCII 字符精灵来源）；mod 可作 expansion 图集；性别/季节变体 | `tile_info.json` 版本字段；`compose.py` 合成 | 显式 `fallback` 图集；硬编码 ID/复杂 ID 映射 | W10-21 |
| OpenTTD | NewGRF | `.grf`（游戏目录 + 设置启用） | 替换精灵/音效/规则 | GRF 版本/兼容 | 在 NewGRF 设置里排序启用 | W10-22 |
| WorldBox | Steam Workshop（功能列表） | —（官方未文档化 mod 格式） | 社区 loader/内容包（`[待验证]`） | — | — | W10-23 |
| Bevy | AssetServer + AssetPlugin + asset processor | `.meta`（`meta_check`）、处理器输出到 `processed_file_path` | 资源热重载（`watch_for_changes_override`）；处理器「把美术源资产自动转成游戏需要的格式」 | 资产处理器可配置；`unapproved_path_mode` | 处理结果缓存；核心价值 Automatic/Configurable/Lossless/Deterministic | W10-13、W10-14、W10-15、W10-16 |
| Godot 引擎导入 | Import 管线 | `<asset>.import` 旁车文件（需入库） | 导入参数（压缩/过滤/mipmap） | 自动重导入；可忽略目录 | 导入产物进隐藏目录 | W10-17、W10-18 |
| Aseprite CLI | 导出管线 | 导出 JSON（`--data`）+ `--sheet` | `json-hash`（默认）/`json-array`；`--split-tags/layers/slices`；slices 的 `bounds/center/pivot`；帧 `duration` | CLI 参数 | 离线导出，无运行时 | W10-19 |
| TexturePacker | 图集打包 | JSON Hash / JSON Array 等 | "sprite positions, names, trimming, pivot points, 9-patch and other stuff" | 多引擎导出器 | 离线导出 | W10-20 |
| Lospec | 调色板库 | 下载 PNG/PAL/ASE/GPL/HEX/TXT | 4,578 个调色板；无全站统一许可，单条可自述 | — | — | W10-24 |
| PixelLab / Retro Diffusion | AI 像素素材工具 | —（生成器/API） | 图标、精灵、动画、调色板转换（Lospec included）、减色、描边 | — | 离线/制作期；Retro Diffusion FAQ：「You own your outputs」可商用 | W10-25、W10-26 |
| Steamworks | Content Survey | — | 披露 Pre-Generated / Live-Generated AI 内容；Live 需说明 guardrails | — | 发行审查按非 AI 内容同标准评估 | W10-27 |

### 1.2 十条可迁移规律

1. **单一清单入口 + 最小必需文件**：Minecraft `pack.mcmeta`、Factorio `info.json`、Terraria `pack.json`、Content Patcher `content.json`、Godot Mod Loader manifest——都是「没有它就不认这个包」。
2. **显式格式版本 + 兼容区间 + 不兼容可读但不激活**：`pack_format`/`min_format`/`max_format`/`supported_formats`（W10-02）、`factorio_version`（W10-03）、`"Format": "2.9.0"`（W10-05）。版本号分主/次：非破坏性变更只升次版本（W10-02 归纳）。
3. **命名空间/前缀隔离防撞名**：`assets/<namespace>` 覆盖 `minecraft`（W10-01）；RimWorld 明确警告「全部纹理进同一加载器，建议加前缀或独立目录」（W10-08）。本项目已有 `ui_icon_*` / `art_icon_*` 两命名空间（D46）。
4. **覆盖粒度分层**：整文件替换是基线（Minecraft、Terraria）；局部图像编辑（Content Patcher `EditImage`）、数据补丁（`EditData`）、扩展图集（CDDA expansion）、版本覆盖目录（Minecraft overlays、RimWorld Versioned Folders）是进阶能力，按需逐级加。
5. **加载顺序确定、可解释、按依赖/优先级**：Factorio「依赖链深度 → 内部名」（W10-04）；Minecraft「底 → 顶」（W10-01）；Godot Mod Loader「加载顺序/依赖」（W10-10）。
6. **替换与合并的语义分开写清**：Minecraft 纹理整替、语言合并（W10-01）；Art Pack 必须逐类声明「替换 / 追加 / 合并 / 回退」。
7. **回退是一等公民**：CDDA `fallback` 图集（W10-21）；本项目 `FirstAtlas` 已是程序化回退（`wb_app/src/atlas.rs`）。回退要可观测、可计数、不静默。
8. **资源必须经统一解析器**：Godot Mod Loader 用 `overwrites.gd` 统一声明（W10-12）；Bevy 用 asset processor 把源资产转成运行时格式（W10-14）；本项目已有 `ArtBank` 合并图集 + `SpriteRegistry`/`IconRegistry` 查表（`assets.rs:699`、`registry.rs:152,544`）——Art Pack 只需让它们接受「包根」参数。
9. **分发与信任分级**：Workshop/Thunderstore/本地目录/zip（W10-10、W10-07、W10-23）；「禁用 mod 不留痕迹」（W10-10）。社区包默认不信任、校验后启用。
10. **许可与 AI 披露数据化**：Steam Content Survey 的 Pre-Generated/Live-Generated 定义（W10-27）+ 素材许可白名单（`ART_CONTENT_PIPELINE_PLAN.md:492`）+ AI 工具条款（Retro Diffusion「You own your outputs」W10-26；Lospec 单条自述许可、无全站许可 W10-24）→ 清单必须带 `credits`/`ai` 块并由校验器把关。

### 1.3 对本项目最有价值的五个先例

- **Minecraft Resource Pack**：证明「纯数据、整包替换、版本区间、overlays、不匹配仅警告」能支撑十余年、数千个社区包；也说明**格式版本号必须显式**（否则每次大版本都碎包）。
- **Stardew Content Patcher**：证明「`content.json` + Action 列表 + Tokens/conditions + 玩家配置」可以在不改游戏文件的前提下做局部替换与数据补丁；但它的 Action 语义复杂，本项目只借「Action 分层」思想，不在 V1 实现 `EditImage`。
- **CDDA Tileset**：与本项目最像的「图集分片 + 配置 + fallback 图集 + mod expansion + compose 脚本」模型；其 `fallback` 图集与「硬编码 ID/复杂 ID」映射可直接对照本项目的 `frame_name` 与 `content_species_map`（`assets/art/manifest.json:357` 起）。
- **Godot Mod Loader**：与本项目技术栈最像的「zip 包 + manifest + 覆盖声明 + 禁用无痕 + Profiles」；其 `overwrites.gd` 是「资源路径 → 目标位置」的显式映射，适合作为 V2「局部覆盖」的参考。
- **Bevy asset processor / AssetPlugin**：证明「源资产 + 处理步骤 = 可重建的运行时资产」「处理是构建系统、确定性、无损保留源」；本项目的 `tools/art/gen_assets.mjs` + `validate_assets.mjs` + `art.lock.json` 已经等价于一条自研 asset pipeline（`assets/art/manifest.json:4653` `regenerate`），Art Pack 不需要引入 Bevy 处理器。

---

## 2. 本项目现状与约束

### 2.1 资产现状（核心包的事实）

| 资产域 | 路径 | 事实（锚点） | 可替换性现状 |
|---|---|---|---|
| 世界图集 | `assets/art/` | `asset_version: "art-v0.2.0-a1x"`（`manifest.json:2`）；7 页：terrain 1024²、decor 128×256、creatures 1024×2048、icons 512²、icons16 128²、fx 256×512、font 128²；2,907 帧；`atlas.json`/`atlas.ron`/`art.lock.json`；64 色板 `palette.{json,gpl,png,ron}`；`licenses/{SOURCES,CREDITS}.csv`；`preview/`；`reports/validation_report.*` | 生成器 `tools/art/gen_assets.mjs` 可重生成；`ArtBank` 以 `assets/art` 为根读取（`feat/v0-app-three:crates/wb_app/src/assets.rs:31,870`） |
| UI 图集/主题 | `assets/ui/` | `atlas_ui.png` 1024×128（102 帧：39 图标 + 32 九宫格 + 4 光标 + 9 令牌色块 + 角饰/分隔/徽章/控件/噪点）；`atlas_ui.{json,ron}`；`ui_slices.{json,ron}`；`icons.{json,ron}`；`palette_ui.json`；`theme.ron`（9 令牌 + 玻璃 + 字体句柄 + 图集路径 + UiScale + 预算，行 4–36） | 生成器 `tools/ui_assets/gen_ui_assets.mjs`；校验 `check_ui_assets.mjs`；`theme.ron` 内路径目前是固定相对路径（`ui/atlas_ui.png` 等，行 26–29） |
| 字体 | `assets/fonts/` | `fusion-pixel-12px.ttf`、`noto-sans-sc-subset.otf`、`bitmap8.{png,json,ron}`、`CREDITS.md`、`SOURCES.csv`、`OFL.txt`、`LICENSES/` | `wb_app/src/ui/font.rs:385` `FONT_ASSETS_DIR = "assets/fonts"`；`:393` `WB_FONT_DIR` 环境变量可覆盖；回退链 `Fusion Pixel → Noto 子集 → bitmap8 →（legacy）ui_font_ascii_*`（`manifest.json:4635-4640`） |

### 2.2 代码现状（接口面）

- **`wb_render::atlas`（数据层，std-only，无渲染后端依赖）**：`AtlasMeta`/`FrameMeta`/`AtlasPage` 解析与 `validate()`（`crates/wb_render/src/atlas/atlas_meta.rs:160,181`）；`AnimDefPlayer`（累计整数毫秒取帧、事件、循环，`atlas/anim.rs`）；`Palette`/`PaletteSwap`（只作用于调色板索引，不提供运行时 hue-shift，`atlas/palette.rs`）；`ArtDef`（模板/色系/部件/缩放，`atlas/artdef.rs`）；`SpriteRegistry`/`IconRegistry`/`IconSources`（`registry.rs:152,544,799`）。**关键事实：这个 crate 不做 IO、不读 PNG、不依赖 Bevy**（`crates/wb_render/src/atlas.rs:10-37` 模块文档）——非常适合承载「清单 schema + 校验 + 回退解析」。
- **`wb_app::atlas::FirstAtlas`（程序化回退）**：512×512 RGBA8，26 生境×4 变体 + 7 装饰帧 + 16 人物（`crates/wb_app/src/atlas.rs:14-24,94`），全部由确定性噪声与 64 色板派生；`first_atlas()` 进程内 `OnceLock` 缓存（行 507）。它只覆盖世界层的一小部分，**不覆盖 UI/字体/图标**。
- **`feat/v0-app-three` 的 `wb_app::assets::ArtBank`（真实资产加载）**：`find_art_dir()` 顺序为 `WB_ART_DIR` 环境变量 → 编译期 `CARGO_MANIFEST_DIR/../../assets/art` → cwd 及上级（最多 5 级）→ 可执行文件上级（最多 7 级），取首个含 `atlas/atlas.json` 的目录（`assets.rs:809-848`）；`ArtBank::load(root)` 读 `atlas/atlas.json` + `validate()` + 7 页 PNG（纯 Rust inflate/PNG 解码，零第三方依赖）+ `palette.json`（逐项与 `wb_render::palette::PALETTE` 对账）+ 可选 `manifest.json` 的 `asset_version`（行 870 起）；`real_art()`/`world_art()` 有真实资产用 `ArtBank`，否则回退 `FirstAtlas`（行 1551-1575）。**它已经把「包根」作为参数**——这是 Art Pack 的最小接缝。
- **UI/字体加载**：`wb_app/src/ui/font.rs:385-393`（`FONT_ASSETS_DIR`、`WB_FONT_DIR`）；`assets/ui/README.md` 给出建议接法（`Theme::from_ron_str` + `AtlasMeta::from_json_str` + `UiSlices::from_ron_str` + `icons.ron`），目前是「路径写死相对仓库」。
- **工具链**：`tools/art/gen_assets.mjs`（确定性生成，无墙钟/随机）、`tools/art/validate_assets.mjs`（12 组检查，写 `reports/validation_report.*`）、`tools/ui_assets/gen_ui_assets.mjs` / `check_ui_assets.mjs`（写 `ui_assets_report.*`）、`tools/ui_assets/gen_bitmap_font.mjs`。
- **Mod 层 `wb_mod`**：`ModManager`/`DataPack`/`LoadPlan`（`crates/wb_mod/src/manager.rs`）；哈希域 `wb_mod.overlay.v1`/`wb_mod.content.v1`/`wb_mod.shape.v1`/`wb_mod.mod.v1`（`hash.rs:27-33`）；`docs/MODDING_TEMPLATE.md` 已有 `assets/` + `assets.ron` 声明的占位（「精灵/图标/音频等素材 + assets.ron 声明（可选）」），但**没有美术包格式**——Art Pack 正好补这个空，并且**不通过 `wb_mod` 的 overlay 哈希**。

### 2.3 关键约束汇总

1. **表现层隔离**：`wb_render` 不读文件；`wb_app`（L4）负责文件、PNG 解码与 Bevy 资源；`wb_sim`/`wb_world`/`wb_save` 不知道美术包存在（D44，`directives.csv:45`）。
2. **D46 单一真源**（`:47`）：核心包里 UI 图标/九宫格/光标/令牌只在 `assets/ui/atlas_ui.*`；`assets/art` 的 icons 仅 `art_icon_*`/`art_icon16_*`；字体只在 `assets/fonts/`，`assets/art/atlas/font.png` 是 deprecated 回退。**Art Pack 不能破坏这个边界**：替代包沿用同样的命名空间与角色划分。
3. **25 章流水线**（`ART_CONTENT_PIPELINE_PLAN.md:416-515`）：`src`（可编辑源）/`data`（手写注册表）/`build`（中间产物）/`atlas`（入包产物）/`licenses`/`preview` 分层；禁止手改生成物；`art.lock.json` 逐帧 hash；`make art-check` 每次提交、`make art` 每次 content drop；许可白名单与 AI 登记（6.5/6.6）；`art-vX.Y` tag。
4. **确定性**：`world_hash`/`content_hash`/`overlay_hash`/`shape_hash` 的输入不含美术包；表现层时钟 `DisplayClock` 与模拟 tick 分离（25 章 §2.1）。
5. **V0 冻结**（D43，`:44`）：不新增 V0 页面/新派任务；任何 Art Pack 工作要么挂到既有资产/字体/CI 任务里，要么进 V1 待派清单。
6. **bevy 默认关**（D49，`CLAUDE.md` 2026-12-21）：`wb_app` 默认 features 为空，bevy 仅可选 feature `bevy_view`；因此 Art Pack 的**数据层/校验/加载**必须能在无 bevy 构建下工作与测试（与 `wb_render::atlas` 的 std-only 定位一致），「切换 UI / 帧边界 swap / 实体间接层」只属于 `bevy_view` 构建。

---

## 3. Art Pack + Theme 设计

### 3.1 概念模型：三个正交层

```mermaid
flowchart LR
  subgraph PACKS["包空间（磁盘，只读）"]
    CORE["core 包（kind=base）\nassets/art + assets/ui + assets/fonts\nartpack.ron 索引"]
    THEME["主题包（kind=theme）\ntheme.ron / ui_slices / palette_ui\n可叠加在任意 base 上"]
    MODP["Mod 资产包（kind=overlay）\n仅新增/覆盖条目\nextends base@^1"]
  end
  subgraph RESOLVE["ArtPackResolver（纯函数，std-only）"]
    ORDER["排序：core → theme(priority,id) → mod(load_order)"]
    MERGE["合并条目表\nframe/icon/slice/font/token → 来源包"]
    FALLBACK["回退链 L0→L4"]
    VALID["校验：schema/hash/atlas/palette/coverage/budget/license/ai"]
  end
  subgraph RUNTIME["wb_app 表现层"]
    BANK["ArtBank / UiTheme / FontStack\n（Arc 不可变快照）"]
    SWAP["帧边界原子 swap\n失败回滚"]
    FIRST["FirstAtlas 程序化回退"]
  end
  CORE --> ORDER
  THEME --> ORDER
  MODP --> ORDER
  ORDER --> MERGE --> FALLBACK --> VALID --> BANK
  BANK --> SWAP
  FALLBACK -. "L3 仅世界层" .-> FIRST
```

- **Base Art Pack（`kind: base`）**：自洽、可独立运行的完整资产集（调色板 + 世界图集 + UI 图集 + 字体 + 主题默认值 + 许可/AI 清单）。**核心包就是一个 base 包**。
- **Theme Overlay（`kind: theme`）**：只含主题相关条目：调色板重映射（索引→索引，或直接替换 64 色值）、UI 令牌/玻璃/状态规则、九宫格切片、字体链与字体文件、图标重绘（必须覆盖全部被引用 ID 或声明回退）。`extends: "core@^1"` 或任意 base。
- **Mod Asset Pack（`kind: overlay`）**：增量包，只含新增/覆盖的帧、图标、切片、字体；`extends: "<base_id>@^1"`；加载序跟随 `wb_mod` 的 `(topo_layer, mod_id, path)`。

> 设计取舍：**为什么把 Theme 独立出来？** 因为「换 UI 皮肤」与「换世界像素风格」是两种不同频率的需求（前者常做、后者成本高），且主题是纯参数（颜色/切片/字体），校验规则与图像不同。把主题做成 overlay，可以让「一套 base + 多套 theme」并行制作、独立验收（§4）。

### 3.2 目录布局（Art Pack v1）

核心包保持 D46 路径不动，只加索引文件：

```text
assets/
├── artpack.ron                 # 核心包索引（kind: base, id: "core"）
├── art/                        # 世界图集（现状不动）
│   ├── manifest.json           # 现有（asset_version、counts、files.sha256、licenses…）
│   ├── palette.{json,gpl,png,ron}
│   ├── atlas/{atlas.json, atlas.ron, art.lock.json, terrain.png, decor.png, creatures.png, icons.png, icons16.png, fx.png, font.png}
│   ├── licenses/{SOURCES.csv, CREDITS.csv}
│   ├── preview/  reports/  README.md
├── ui/                         # UI 图集/主题（现状不动）
│   ├── atlas_ui.{png,json,ron}  icons.{json,ron}  ui_slices.{json,ron}
│   ├── palette_ui.json  theme.ron  ui_text_corpus.txt
├── fonts/                      # 字体（现状不动）
│   ├── fusion-pixel-12px.ttf  noto-sans-sc-subset.otf  bitmap8.{png,json,ron}
│   ├── CREDITS.md  SOURCES.csv  OFL.txt  LICENSES/
```

替代包（任意 `artpacks/<pack_id>/`，或用户目录 `artpacks/`）：

```text
artpacks/<pack_id>/
├── artpack.ron                 # 清单（唯一必需文件）
├── pack.png                    # 缩略图（建议 256×256，可选）
├── palette/                    # 世界 64 色板（base 必需；theme 可选=重映射）
│   ├── palette.json  palette.gpl  palette.png  palette.ron
├── atlas/                      # 世界图集（base 必需）
│   ├── atlas.json  atlas.ron  art.lock.json
│   └── <page>.png …            # 页文件名由 atlas.json 的 pages[].file 指定
├── theme/                      # 主题（base 可带默认；theme 包必需）
│   ├── theme.ron  ui_slices.ron  icons.ron  palette_ui.json
│   └── atlas_ui.{png,json,ron}
├── fonts/                      # 字体（可选；缺省用 core 的字体链）
│   ├── fonts.ron               # 字体清单（role→file、sizes、fallback_chain）
│   └── *.ttf / *.otf / bitmap8.*
├── data/                       # 可选：物种→精灵映射/别名（V1 可只读 core 的）
│   └── species_art.ron  icon_registry.ron
├── licenses/                   # base/含第三方素材的包必需
│   ├── SOURCES.csv  CREDITS.csv  THIRD_PARTY_NOTICES.txt  LICENSES/<source_id>/
├── preview/                    # 可选：contact sheet（不参与运行时）
└── artpack.lock.json           # 可选：逐文件 sha256（由 pack 工具生成）
```

**与 25 章 §6.1 的关系**：包的**制作期**仍是 `src/ → build/ → atlas/` 分层（`ART_CONTENT_PIPELINE_PLAN.md:418-450`）；包的**分发期**只带 `atlas/` + `palette/` + `theme/` + `fonts/` + `licenses/` + `artpack.ron`（`src/` 不进包，`build/` 不进包）。

### 3.3 清单格式 `artpack.ron`（ArtPack v1）

```ron
// artpack.ron — Art Pack 清单（唯一必需文件）
ArtPack(
  schema: 1,                              // 本清单格式版本（宿主按此解析）
  pack_api: 1,                            // 宿主 ArtPack API 版本（不兼容则「可读但不激活」）
  id: "core",                             // 稳定 ID：小写字母/数字/下划线/点（同 wb_mod::ModId 规则）
  name: "新世界盒·核心美术包",
  version: "0.2.0",                       // semver；展示与依赖匹配用
  kind: Base,                             // Base | Theme | Overlay
  extends: None,                          // Theme/Overlay 必填：Some(PackDep(id: "core", range: "^0.2"))
  priority: 0,                            // Theme/Overlay 叠加序（小者先；同值按 id 字节序）
  game_version: ">=0.1.0, <0.2.0",        // 可选：宿主游戏版本区间
  content_api: 1,                         // 可选：期望的内容 API（I-03）版本
  description: "64 色原创程序化像素美术（art-v0.2.0-a1x）",
  authors: ["New WorldBox Team"],
  thumbnail: Some("pack.png"),

  // —— 世界层 ——
  palette: PaletteRef(
    id: "p01-p64",                        // 调色板 ID（core 的 ID 固定为 "p01-p64"）
    file: "art/palette.json",             // 64 色数组 + outline + p60 + ramps
    count: 64,
    p60: "#ff3b30",                       // 必须等于 #ff3b30（校验 V-08）
    outline: "#2a1a12",                   // 必须等于 P02（校验 V-08）
    remap_from: None,                     // Theme 包可选：Some("p01-p64")，索引→索引重映射
  ),
  world_atlas: Some(AtlasRef(
    meta: "art/atlas/atlas.json",         // AtlasMeta 兼容（wb_render::atlas::AtlasMeta）
    ron: Some("art/atlas/atlas.ron"),
    lock: Some("art/atlas/art.lock.json"),
    pages: ["art/atlas/terrain.png", "art/atlas/decor.png", "art/atlas/creatures.png",
            "art/atlas/icons.png", "art/atlas/icons16.png", "art/atlas/fx.png", "art/atlas/font.png"],
    max_pages: 8,                         // 预算（见 budget）
  )),

  // —— UI 层 / 主题 ——
  theme: Some(ThemeRef(
    file: "ui/theme.ron",                 // 9 令牌 + glass + fonts + assets + states + ui_budget
    slices: Some("ui/ui_slices.ron"),
    icons: Some("ui/icons.ron"),
    ui_atlas: Some(AtlasRef(
      meta: "ui/atlas_ui.json",
      ron: Some("ui/atlas_ui.ron"),
      pages: ["ui/atlas_ui.png"],
      max_pages: 1,
    )),
    ui_palette: Some("ui/palette_ui.json"),
  )),
  fonts: Some(FontsRef(
    file: "fonts/fonts.ron",              // role→file、sizes、fallback_chain、glyph_coverage
    chain: ["fusion-pixel-12px", "noto-sans-sc-subset", "bitmap8"],   // 语义角色，不是绝对路径
  )),

  // —— 回退与别名（缺帧时用；不得指向其他包之外）——
  fallbacks: Fallbacks(
    species: [ (species: "*", missing: UseTemplateBase) ],            // 缺帧 → 同 archetype 模板基础体型
    icons:   [ (icon: "*", missing: UseCore) ],                       // 缺图标 → 核心包同名图标
    lod16:   UseCanonicalScaled,                                      // 缺 16px → 32px 最近邻缩到 16px
    slices:  UseCore,                                                 // 缺九宫格 → 核心包
    fonts:   UseCore,                                                 // 缺字形 → 核心字体链
  ),

  // —— 许可与 AI 披露（必填；校验 V-12/V-13）——
  license: PackLicense(
    spdx: "CC0-1.0",                      // 包自身内容许可（白名单：CC0-1.0 / OGA-BY-3.0 / OGA-BY-4.0 / CC-BY-4.0 / OFL-1.1）
    sources_file: "licenses/SOURCES.csv", // 第三方来源清单（无第三方可写空表）
    credits_file: "licenses/CREDITS.csv",
    notices_file: Some("licenses/THIRD_PARTY_NOTICES.txt"),
    drm_waived: false,
  ),
  ai: PackAi(
    assisted: false,                      // 是否含 AI 辅助内容
    tools: [],                            // 例：["pixellab:…@2026-12", "retrodiffusion:rd-core@2026-12"]
    direct_pixel_ratio: 0,                // AI 直接输出像素占比（0..=100；>30 拒载，V-14）
    prompt_digests: [],                   // 仅哈希摘要，不存 prompt 全文（25 章 §6.6）
    human_edit_note: "",
    t0_human_redrawn: true,               // T0 关键轮廓必须人工重绘（V-14）
  ),

  // —— 预算与锁 ——
  budget: PackBudget(
    max_pages: 8,                         // 图集页数上限
    max_vram_mib: 16,                     // 低档 16 MiB（与 25 章 §6.3 low 档一致）
    max_png_bytes_per_page: 4_194_304,    // 单页 PNG ≤4 MiB
    max_frame_px: [64, 48],               // 单帧画布上限（MAX_CREATURE_CANVAS）
  ),
  lock: Some("artpack.lock.json"),        // 逐文件 sha256；artpack_hash 由它派生
)
```

> **说明**：`artpack.ron` 与现有 `assets/art/manifest.json` 不是替代关系——`manifest.json` 是**生成器产物/统计**（`generated_by`、`counts`、`files.sha256`、`content_species_map`），`artpack.ron` 是**包清单**（身份、版本、依赖、回退、许可、预算）。核心包在 V0 只增加 `artpack.ron`，生成器与校验脚本继续读写 `manifest.json`。`[推断]` 若未来 `wb_data` 引入通用 RON schema 校验（I-03），`artpack.ron` 可复用同一套 `ContentDiagnostic` 输出。

### 3.4 命名与寻址规范（沿用现状，包不得破坏）

| 对象 | 规则 | 锚点/示例 |
|---|---|---|
| 生物/人物帧名 | `<species>_<anim>_<dir>_<NN>`；`dir ∈ {e,n,s}`，`w` 运行时水平翻转不落盘 | `wb_render/src/atlas.rs:218` `frame_name`；`manifest.json:4508` |
| 地形帧 | `tile_<biome>_v<00..03>`；角块 `tile_<biome>_corner_<01..15>`（mask 00 透明不落盘）；`grid_frame = 104 + biome*15 + (mask-1)` | `manifest.json:130-132`；`README.md` 帧命名节 |
| 装饰/特效 | `decor_<kind>_v<NN>`、`fx_<name>_<NN>`、天气 `wx_*`、覆盖层 `select_ring` 等 | `assets/art/README.md` |
| 世界/内容图标 | `art_icon_<cat>_<id>`（32×32）、`art_icon16_<cat>_<id>`（16×16 LOD） | `manifest.json:4327-4328`；D46 |
| UI 图标/九宫格/光标 | `ui_icon_*`、`ui_panel_*`/`ui_button_*`/…、`ui_cursor_*`（只在 `assets/ui/atlas_ui.*`） | `assets/ui/README.md`；`manifest.json:4353` |
| 9-slice | `ui_slices.ron` 每帧 `[left,top,right,bottom]` + `content_padding`；例 `panel_default = 10,10,10,10`、`button = 8,8,8,8` | `assets/ui/README.md` |
| 字体 | 语义角色 `pixel`（Fusion Pixel 12/24）、`sans`（Noto 子集 13/16）、`fallback_bitmap`（bitmap8）；`fallback_chain` | `assets/ui/theme.ron:19-25`；`manifest.json:4635-4640` |
| 资产 ID（跨包稳定寻址） | `art:<species>/<anim>/<dir>/<frame>`、`tile:<biome>/<variant>`、`icon:<cat>/<id>`、`ui:icon/<id>`、`slice:<name>`、`font:<role>@<size>`、`token:<name>` | `[推断]` 建议新增，仅用于诊断/别名/锁定，不替代现有帧名 |
| 别名 | 现有 `icons.json` 的 `spec_alias`（11 章规范 ID ↔ `ui_icon_*`）；`assets.rs` 的 `icon_*` → `art_icon_*` 兼容别名 | `assets/ui/README.md`；`feat/v0-app-three:crates/wb_app/src/assets.rs` 模块文档 |

**规则**：替代包**不得重命名内容 ID**（物种 ID、群系 ID、图标语义 ID）；它只能提供「同一 ID 的另一套像素」。若某个包想新增物种/图标，那是 `wb_mod` 内容 overlay 的事，美术包只负责为它提供资产（`data/species_art.ron` 在 V1 可只读）。

### 3.5 调色板与主题机制

1. **世界调色板契约（硬约束）**：任何 base 包必须声明完整 64 色（`count: 64`），`p60` 必须是 `#ff3b30`、`outline` 必须是 `#2a1a12`（`wb_render/src/palette.rs` 常量；`ART_CONTENT_PIPELINE_PLAN.md` §1.3）。替代包可以换 64 色里的**其他颜色值**（例如换一套更冷的草地/更暖的沙地），但：
   - 世界层不透明像素必须 100% 落在该包声明的 64 色内（校验 V-08：扫描图集页，或至少校验 `palette.json` 与 `art.lock.json` 的 `palette_hash`）；
   - 每帧色数上限不变（瓦片 ≤8、生物/装饰/图标/特效 ≤16；25 章 §1.3）；
   - **禁止运行时 hue-shift / 颜色公式**（`wb_render/src/atlas.rs:21-22` 已声明「ramp 一律预生成」）；换色由制作期工具（`gen_variants` 式脚本或 Retro Diffusion 的 Palette Converter 等离线工具，W10-26）**预烘进图集**。
2. **Theme Overlay 的调色板重映射**：允许 `remap_from: Some("p01-p64")` + `remap: [u8; 64]`（索引→索引），由 `ArtPackResolver` 在**加载期**对世界图集页做一次确定性索引重映射（纯查表、无浮点、可复现，对应 `wb_render::atlas::PaletteSwap` 的既有语义）；`artpack_hash` 计入重映射表。这给「同一套图集、多套季节/色盲/阵营配色主题」提供零重绘路径。
3. **UI 主题令牌**：`theme.ron` 现有字段全部保留（`colors` 9 令牌、`glass`、`radius`/`gap`/`grid_px`、`ui_scale`、`fonts`、`assets`、`states`、`ui_budget`，`game/assets/ui/theme.ron:4-36`）。Theme 包必须提供**完整**的 9 令牌（不能只改一个），并声明 `name`（如 `enamel-glass-brass-parchment` 的替代主题 `slate-mint-paper`）。`states` 的选中描边/悬停/禁用/焦点环可换，但**最小点击尺寸 `min_hit_desktop_px`/`min_hit_touch_px` 不得低于 core 值**（32/44，`theme.ron:35`；校验 V-11）。
4. **九宫格**：Theme 包的 `ui_slices.ron` 必须覆盖所有被 core 引用的 slice 名（或声明 `fallbacks.slices = UseCore`）；每个 slice 的 `left+right ≤ frame_w`、`top+bottom ≤ frame_h`（校验 V-10）；`content_padding` 可换。
5. **字体链**：`fonts.ron` 声明 role→file 与 `fallback_chain`（语义角色名，不写绝对路径）。替换包必须包含其声明字体的许可文件（OFL 随包附 OFL 文本）；字形覆盖必须通过 `ui_text_corpus.txt`（411 个去重汉字/符号）的覆盖检查（校验 V-12），否则缺字形回退到 core 字体链（`Fusion Pixel → Noto 子集 → bitmap8`）。`assets/art/atlas/font.png` 的 94 字形 8×8 ASCII 集保持 deprecated 回退角色（D46）。
6. **图标**：Theme/Overlay 包若提供 `ui_icon_*`，必须覆盖「UI 必需图标集」（39 个 V0 操作图标，`assets/ui/README.md`），或声明 `fallbacks.icons = UseCore` 让缺失者回退 core；**不允许只覆盖一部分而不声明回退**（校验 V-09，用 `IconRegistry::missing_in_atlas`/`coverage`，`registry.rs:723,757`）。

### 3.6 回退链与降级策略（五级）

| 级别 | 名称 | 触发条件 | 覆盖范围 | 可观测性 |
|---|---|---|---|---|
| **L0** | 激活包精确帧 | 激活包提供该帧名/图标 ID/slice/字形 | 全部 | 正常 |
| **L1** | 包内别名/模板回退 | 激活包声明了 `fallbacks`（物种缺帧→同 archetype 模板基础体型；缺 16px LOD→32px 最近邻缩放；图标别名→`spec_alias`） | 世界层 + 图标 LOD | 诊断计数 `fallback_l1` |
| **L2** | 核心包同名帧 | 激活包缺该条目且声明 `UseCore`，或 Theme 包未覆盖 | 全部 | 诊断计数 `fallback_l2` |
| **L3** | `FirstAtlas` 程序化回退 | 核心包也不可用（无 `assets/art`）或 V0 世界层未接真实资产 | 仅 26 生境瓦片、树/石/灌木/芦苇/花、16 种人物（`wb_app/src/atlas.rs:14-24`） | 诊断计数 `fallback_first_atlas` |
| **L4** | 占位 + 诊断 | 以上都失败（如 UI 图标缺且 core 也缺） | UI 图标/九宫格显示洋红占位块；文本回退内置 5×7/bitmap8 | 诊断 `error` 级；**禁止静默**；`artpack_report.json` 列出全部命中 |

**规则**：
- L0→L4 的解析在**加载期一次性建表**（`frame_name → (page_idx, rect, anchor, source_pack, fallback_level)`），运行期只做 O(1) 查表；不允许每帧做回退搜索。
- 若某帧在 L0/L1 命中，但尺寸/锚点与 core 不一致（如替换包把 16×24 人物画成 24×32），**允许**——锚点/画布来自包自身 `atlas.json` 的 `anchor`/`source_size`（`ArtBank::frame_anchor` 已处理 `effective_anchor()` 缺失时的兜底），但 `max_frame_px` 预算校验（≤64×48）必须过。
- **回退不等于免费**：L2 命中比例超过阈值（如 >20%）时校验器输出 `warn`（包不完整）；L4 任何一条都是 `error`，包**不可激活**（或激活后首帧前拒绝）。

### 3.7 运行时加载、校验与哈希（伪代码）

```rust
// 1) 发现（wb_app::artpack，L4，负责 IO）
fn discover(roots: &[PathBuf]) -> Vec<ArtPackCandidate> {
    // 根目录：显式 --art-pack / WB_ART_PACK → <exe>/artpacks/ → <cwd>/artpacks/ → 内置 assets/（core）
    // 每个候选目录读 artpack.ron；解析失败 → Diagnostic(Error)，跳过
}

// 2) 解析与合并（wb_render::atlas::pack，std-only，无 IO、无 Bevy）
fn resolve(active: &ArtPackManifest, available: &BTreeMap<PackId, ArtPackManifest>) -> Result<ArtPackIndex, Vec<Diagnostic>> {
    // a. 版本闸门：schema == 1；pack_api 在宿主支持集合 {1} 内；game_version/content_api 满足区间；
    //    不满足 → Err(Incompatible)，旧包保持激活（可读但不激活）
    // b. 依赖闸门：extends 的 base 必须存在且版本满足 range（同 Factorio「依赖者后加载」）
    // c. 排序：core → theme(priority asc, id asc) → overlay(wb_mod load order)
    // d. 逐类合并（语义写死）：
    //    palette   : 后包覆盖；Theme 的 remap 在加载期查表应用
    //    atlas     : 帧名整替（不允许同包内重名）；缺帧 → fallbacks → L2 core → L3 FirstAtlas → L4
    //    icons     : 命名空间隔离（ui_icon_* 只来自 ui 图集；art_icon_* 只来自世界图集）；缺 → fallbacks
    //    slices    : 按 name 整替；缺 → core
    //    fonts     : 按 role 整替；glyph 缺 → 下一个 fallback 角色 → core 链
    //    tokens    : Theme 必须整组提供 9 令牌；缺 → Err
    // e. 校验（全部通过才返回 Ok）
    let diags = validate(&merged);          // 见下表 V-01…V-16
    if diags.iter().any(|d| d.severity == Error) { return Err(diags); }
    Ok(ArtPackIndex::build(merged, diags))
}

// 3) 哈希（仅表现层；域分隔仿 wb_mod/src/hash.rs:27-33）
fn artpack_hash(lock: &PackLock) -> [u8; 32] {
    // blake3("wb_artpack.v1" || pack_id || pack_version || sorted(file_path || sha256(file)))
    // 不进 world_hash / content_hash / overlay_hash / shape_hash
}

// 4) 暂存与原子切换（wb_app）
fn try_activate(cand: ArtPackCandidate, current: Arc<ArtPackSet>) -> Result<Arc<ArtPackSet>, Vec<Diagnostic>> {
    let bank   = ArtBank::load_from_manifest(&cand)?;   // 复用现有纯 Rust PNG 解码 + AtlasMeta::validate()
    let theme  = Theme::from_ron_str(&read(cand.theme_file)?)?;
    let slices = UiSlices::from_ron_str(&read(cand.slices_file)?)?;
    let icons  = IconRegistry::from_atlas(&ui_atlas);    // 校验覆盖
    let fonts  = FontStack::load(&cand.fonts)?;          // 缺字形 → 回退链
    let set    = Arc::new(ArtPackSet { bank, theme, slices, icons, fonts, hash: artpack_hash(&cand.lock) });
    // 调用方在帧边界（两次 render 之间）执行：active.store(set)；
    // 若任何一步 Err → 返回 Err，current 不动，旧包继续用 + 显示诊断 toast
    Ok(set)
}
```

**校验规则表（ArtPack v1，建议编号 V-01…V-16）**：

| 编号 | 检查 | 级别 | 复用/来源 |
|---|---|---|---|
| V-01 | `artpack.ron` 可解析、`schema == 1`、`id` 合法、`version` 为 semver | Error | 新（仿 `wb_mod::ModId` 规则，`wb_mod/src/manifest.rs:104`） |
| V-02 | `pack_api` 受宿主支持；`game_version`/`content_api` 区间满足 | Error（不激活） | 新（Minecraft `pack_format`、Factorio `factorio_version`） |
| V-03 | `kind` 与必需字段匹配（Base 需 palette+world_atlas；Theme 需 theme+extends；Overlay 需 extends） | Error | 新 |
| V-04 | `extends` 的 base 存在且版本满足 range；依赖环拒绝 | Error | 新（Factorio 依赖） |
| V-05 | `lock` 逐文件 sha256 与磁盘一致；`atlas.json` 的 `source_hash` 与 `art.lock.json` 一致 | Error | 现有 `art.lock.json`、`manifest.json:110` |
| V-06 | `AtlasMeta::validate()`：越界/重叠/gutter/重名/缺页/旋转/裁剪/锚点/时长/POT/方向 | Error | `wb_render::atlas::atlas_meta.rs` |
| V-07 | 页尺寸 POT、≤2048、单页 PNG ≤4 MiB、页数 ≤ `max_pages`、总纹理 ≤ `max_vram_mib`（low 16 / medium 64 / high 128） | Error | `AtlasBudget`（`wb_render/src/atlas.rs:150`）；25 章 §6.3 |
| V-08 | 64 色板：count=64、P60=`#ff3b30`、outline=`#2a1a12`、世界层像素色 ∈ 包内 64 色、单帧色数上限、`palette_hash` 与 lock 一致 | Error | `wb_render/src/palette.rs`；`tools/art/validate_assets.mjs` |
| V-09 | 图标覆盖：`ui_icon_*` 覆盖必需集（或声明 `UseCore`）；`art_icon_*` 覆盖 `IconSources::placeholder(0)` 并集或声明回退；命名空间不混用 | Error/Warn | `IconRegistry::missing_in_atlas`/`coverage`（`registry.rs:723,757`）；D46 |
| V-10 | 九宫格：slice 名覆盖或 `UseCore`；`left+right ≤ w`、`top+bottom ≤ h` | Error | `ui_slices.ron` |
| V-11 | 主题：9 令牌齐全；`min_hit_*` 不低于 core；`ui_scale` 区间合法；`fonts` 引用可解析 | Error | `theme.ron` |
| V-12 | 字体：声明的字体文件存在；OFL 文件随包；`ui_text_corpus.txt` 字形覆盖（或 `UseCore`）；`fallback_chain` 至少含一个内置角色 | Error/Warn | `assets/fonts/`；`tools/ui_assets/check_ui_assets.mjs` |
| V-13 | 许可：`license.spdx` ∈ 白名单；`credits_file`/`sources_file` 存在；每个外部素材有 `source_id` 且许可 ∈ 白名单；禁 CC-BY-SA/GPL/NC | Error | 25 章 §6.5（`ART_CONTENT_PIPELINE_PLAN.md:492`）；`ext-research-art-asset-sources.md` |
| V-14 | AI 披露：`ai.assisted=false` 时 `tools`/`direct_pixel_ratio` 必须为空/0；`assisted=true` 时 `tools` 非空、`direct_pixel_ratio ≤ 30`、T0 关键轮廓 `t0_human_redrawn=true` | Error | 25 章 §6.6（`:500`）；Steamworks Content Survey（W10-27） |
| V-15 | 回退声明合法：`fallbacks` 只引用内置策略（`UseCore`/`UseTemplateBase`/`UseCanonicalScaled`），不允许跨包任意路径 | Error | 新 |
| V-16 | 运行时完整性：所有被内容引用的物种/图标/主题令牌解析后无 L4 命中；L2 命中比例 ≤20%（否则 Warn） | Error/Warn | 新 |

### 3.8 热替换与开发时替换

**两种模式，成本与承诺分开：**

| 模式 | 触发 | 机制 | 适用 | 承诺 |
|---|---|---|---|---|
| **开发期替换（dev）** | 改 `WB_ART_PACK` / `--art-pack <dir>` 后重启；或 `wb_app` 的调试快捷键（V1，重载当前包） | 重新走 `discover → resolve → try_activate`；不监听文件（V1 可选文件监听，V2） | 美术迭代、替换演练 | 秒级（加载 7 页 PNG 约数十 ms 级 `[估算]`，见 §5） |
| **运行时替换（runtime）** | 设置界面「美术包 / 主题」下拉（V1）或控制台命令 | 在 UI 线程先 `try_activate` 到 staging（不阻塞渲染帧以外的逻辑；可显示加载指示），完成后在帧边界 `swap`；旧 `Arc` 在无引用后释放；失败保留旧包 + 诊断 toast | 玩家切换主题/皮肤 | 帧边界原子；失败回滚；不中断模拟 |

**Bevy 侧要点（`[推断]`，基于 `feat/v0-app-three` 的 `ArtBank` 合并图集结构）**：
- `ArtBank` 把 7 页合并为单一 `AtlasData`（帧矩形按页纵向偏移，`assets.rs` 模块文档），Bevy 侧用 `TextureAtlasLayout` 一一对应；切换 = 重建 `AtlasData` + `TextureAtlasLayout` + 重新计算所有实体的 `Sprite`/`TextureAtlas` 索引（或持有一个「帧名 → 当前索引」间接层，切换时只换表）。**推荐后者**（间接层在 V1 做）：实体只存稳定帧名/`AssetId`，切换时刷新映射表与纹理句柄，避免遍历 ECS 重写索引。
- UI 侧：`Theme`、`UiSlices`、`IconRegistry`、字体句柄都是资源；切换时整体替换资源，`UiScale` 与 `ui_budget` 重新生效。
- **不做**：不在 `Update` 系统里逐帧检测文件变化并热替换（Bevy `AssetPlugin.watch_for_changes_override` 是引擎级能力，但本项目图集是合并结构，收益低、风险高，W10-13/W10-15）。
- **回滚**：`try_activate` 是纯函数式构建（新对象全部构建成功才 swap），任何一步失败都不触碰 `current`；因此「回滚」= 什么都不做 + 诊断。

### 3.9 与 `wb_render::atlas` / `wb_app` 的接口

**分层（保持 D44 依赖方向）**：

```mermaid
flowchart TD
  subgraph L4["wb_app（L4 表现层：IO / PNG 解码 / Bevy 资源 / 切换）"]
    AP["artpack.rs\nArtPackLoader / ArtPackSet / try_activate / swap"]
    AB["assets.rs\nArtBank（现有，改为接受包根 + 清单）"]
    WA["atlas.rs\nWorldArt trait（可替换） / FirstAtlas"]
    UI["ui/theme.rs · ui/font.rs\nTheme / UiSlices / FontStack"]
  end
  subgraph L3["wb_render（数据层，std-only，无 IO）"]
    PACK["atlas::pack（新，V1）\nArtPackManifest / resolve / validate / fallback / artpack_hash"]
    META["atlas::atlas_meta\nAtlasMeta / validate"]
    REG["atlas::registry\nSpriteRegistry / IconRegistry"]
    PAL["atlas::palette · anim · artdef\nPalette / PaletteSwap / AnimDefPlayer / ArtDef"]
  end
  AP --> PACK
  AP --> AB
  AB --> META
  AP --> UI
  PACK --> META
  PACK --> REG
  PACK --> PAL
  AB --> REG
  AB --> PAL
  WA --> AB
```

- **`wb_render::atlas::pack`（V1 新增，std-only）**：只放纯数据与纯函数——`ArtPackManifest`（解析 `artpack.ron`/JSON 最小子集，风格对齐 `atlas_meta.rs` 的 JSON 解析器）、`resolve()`、`validate()`、`fallback` 解析、`artpack_hash()`（或仅输入拼接、哈希由 `wb_core::blake3` 做——注意 `wb_render` 只依赖 `wb_core`/`wb_api`，`wb_core` 有 blake3 `[待验证：crates/wb_core 是否导出 blake3 给 wb_render]`）。**不做 IO、不读 PNG、不依赖 Bevy**（与 `wb_render::atlas` 现状一致，`crates/wb_render/src/atlas.rs:10-37`）。
- **`wb_app::artpack`（V1 新增）**：发现、读取文件、调用 `ArtBank` 的 PNG 解码、构建 `ArtPackSet`、帧边界切换、写 `artpack_report.json`。
- **`WorldArt` trait**：`feat/v0-app-three` 已有 `world_art() -> &'static dyn WorldArt`（`assets.rs:1567`）与 `FirstAtlas`/`ArtBank` 两个实现。V1 改为 `Arc<dyn WorldArt + Send + Sync>` 存在 `ArtPackSet` 中，`ArtBank` 与 `FirstAtlas` 都实现它；实体渲染通过 `&dyn WorldArt` 查询，不直接引用 `FirstAtlas` 类型（`wb_app/src/raster.rs:261,318`、`scene.rs:60` 的 `&FirstAtlas` 参数改为 `&dyn WorldArt` 或泛型）。
- **`ArtBank::load(root)` → `ArtBank::load_pack(pack: &ArtPackManifest, root: &Path)`**：`load(root)` 保留为兼容入口（等价于 core 包）；新入口读清单指定的 `world_atlas.meta`/`pages`/`palette.file`，不再硬编码 `atlas/atlas.json`、`palette.json` 文件名。
- **`wb_app::ui::font`**：`FONT_ASSETS_DIR`/`WB_FONT_DIR` 保留；`FontStack` 由 `fonts.ron` + `fallback_chain` 构建（core 包的 `fonts.ron` 由现有 `assets/fonts/` 与 `theme.ron:19-25` 生成，字段一一对应）。
- **`theme.ron` 的 `assets` 字段**（`ui/atlas_ui.png` 等）语义改为「相对包根」；core 包根是 `assets/`，所以现有值不变（零迁移）。

### 3.10 与 `wb_mod` / D46 / 许可合规的关系

1. **美术包不是 `wb_mod` 数据 overlay**：`wb_mod` 管内容定义（物种/规则/物品/群系）与 `overlay_hash`/`content_hash`（`wb_mod/src/hash.rs:27-33`、`docs/MODDING_TEMPLATE.md`）；美术包管表现资产，有独立 ID（`ArtPackId`）与独立哈希域 `wb_artpack.v1`。两者只在一个方向耦合：`ModManifest`（V1 可选字段）可声明 `art_pack: "base@^1"` 或 `art_pack: Some("mytheme")` 作为「推荐外观包」，缺失时仅提示。
2. **存档只记内容哈希，不记美术包**：存档里 `content_hash` 不变；玩家的美术包选择存**用户设置**（全局），可选的世界级 `preferred_art_pack` 只作 cosmetic 提示、不参与读档校验（不同玩家用不同包读同一存档必须成功）。联机握手可交换 `artpack_hash` 仅用于提示「外观不一致」（不进 `content_hash`）。
3. **D46 的边界在包内继续成立**：核心包里 `assets/ui/atlas_ui.*` 是 UI 图标/九宫格/光标/令牌的唯一权威；`assets/art` 的 icons 仅 `art_icon_*`/`art_icon16_*`；字体只在 `assets/fonts/`。替代包里，UI 资产放 `theme/`（对应 `assets/ui` 角色），世界图标放 `atlas/`（对应 `assets/art` 角色），字体放 `fonts/`；**命名空间规则不变**，所以 `wb_app` 的查找代码（`ui_icon_*` 优先 UI、`art_icon_*` 用于世界内容）不需要按包分支。
4. **许可合规**：核心包 = 项目原创（`manifest.json:6`「Original project-owned procedural pixel art… ai_assisted: false」）；替代包必须自带 `license`/`ai` 块与 `licenses/` 文件。白名单与禁例沿用 25 章 §6.5：CC0 1.0、OGA-BY 3.0/4.0、CC-BY 4.0、OFL 1.1 允许；CC-BY-SA 3.0/4.0、GPL、CC-BY-NC、无许可/自定义不清的包禁止随包分发（社区本地包也应在 UI 上标红提示「许可未声明」）。署名格式 `<asset name> by <author> licensed <license>: <url>`，CC-BY 4.0 必注是否修改（`ART_CONTENT_PIPELINE_PLAN.md:492-499`）。**Lospec 调色板无全站许可**（W10-24），所以任何替代包的调色板要么原创、要么逐条确认单盘许可并登记 `SOURCES.csv`，不能写「来自 Lospec」了事（与 `ext-research-art-asset-sources.md` §6.1 的结论一致）。
5. **AI 披露**：包清单 `ai` 块字段对齐 25 章 §6.6（`ai_assisted`、`ai_tools`、`ai_prompt_digest`、`human_edit_note`，加 `direct_pixel_ratio`、`t0_human_redrawn`）；工具（PixelLab、Retro Diffusion 等）只允许在**制作期**使用，API key 不入库、不进构建依赖；发行时按 Steamworks Content Survey 把含 AI 辅助的包映射为 **Pre-Generated** 披露（W10-27）；不引入任何运行时 AI 生成（Live-Generated 不做）。Retro Diffusion 的 FAQ 自述「You own your outputs」可商用（W10-26），但**工具条款不等于素材不侵权**——仍要求 `prompt_digests` 留痕、人工重绘关键帧、登记 `human_edit_note`（版权留痕证据链）。

---

## 4. 替换演练与验收

### 4.1 演练剧本 D-1：「换一套 pack → 截图 diff → 还原」

| 步 | 动作 | 期望 | 证据 |
|---|---|---|---|
| 1 | 基线：`wb_app --screenshot` 跑既有 V0 场景（`tests/screenshots/v0_10_*`、`v0_12_*` 等），记录 `world_hash`/tick 指标 JSON | 基线截图 + 指标落盘 | `tests/screenshots/*.png`、`*_metrics.json` |
| 2 | 生成夹具包 `artpacks/fixture-palette-swap/`（只含 `artpack.ron` + `palette/palette.json` 的 `remap`：例如把草地/沙地色族对调；其余 `fallbacks` 全部 `UseCore`） | `artpack validate` 通过（V-01…V-16 全绿，L2 命中 0） | `artpack_report.json` |
| 3 | 激活：`WB_ART_PACK=artpacks/fixture-palette-swap wb_app --screenshot`（或 `--art-pack`） | 启动日志出现 `artpack=fixture-palette-swap hash=…`；`fallback_l2=0` | 日志/报告 |
| 4 | 截图 diff：与基线逐像素比较（世界区域应有大面积变化；UI 区域若未改主题则应为 0 变化）；同时比较指标 JSON | **期望**：世界区域变化像素比例 > 阈值（如 ≥10%）；UI 区域变化 = 0；实体数/坐标/指标逐项相等；`world_hash` 逐字节相等 | `artpack_drill_report.json`（含 diff 图） |
| 5 | 换主题：`WB_ART_PACK=artpacks/fixture-slate-theme`（theme overlay：9 令牌 + 九宫格 + 字体链），重复步 4 | 世界区域变化 = 0（主题不动世界）；UI 区域变化 > 阈值；布局包围盒（面板/按钮矩形）不变 | 同上 |
| 6 | 失败回滚：构造坏包（缺 `creatures.png` / 色板缺色 / 许可字段缺失 / AI 比例 40%），激活 | 拒绝激活 + `Diagnostic` 明确指向规则号；旧包继续渲染；无崩溃 | 日志 + 报告 |
| 7 | 还原：取消 `WB_ART_PACK` 重跑基线，与步 1 的截图 diff = 0（逐字节相等） | 还原干净 | `artpack_drill_report.json` |

> 说明：步 4 的「UI 区域变化 = 0」依赖截图分辨率与 UI 布局确定；若字体渲染受系统影响，可将 UI 区域改为「布局包围盒 diff = 0 + 文本区域除外」`[推断]`。步 4/5 的 diff 工具复用现有截图测试设施（`tests/screenshots/` 已存在）；阈值按首次实测校准，不拍脑袋写死。

### 4.2 验收测试（建议编号 ART-PACK-T01…T14）

| 编号 | 测试 | 类型 | 通过条件 |
|---|---|---|---|
| ART-PACK-T01 | `artpack.ron` 往返解析/写出（`ArtPackManifest::to_ron`/`from_ron_str`） | 单测（wb_render） | 字段逐项相等；未知字段报错或忽略策略明确 |
| ART-PACK-T02 | 版本闸门：`schema`/`pack_api`/`game_version` 不匹配 | 单测 | 返回 `Incompatible`，不激活；旧包保留 |
| ART-PACK-T03 | 依赖解析：`extends` 缺失/版本不符/成环 | 单测 | Error 诊断，排序稳定（`BTreeMap`，无 `HashMap` 迭代） |
| ART-PACK-T04 | 哈希：篡改任一页 PNG/清单 → V-05 失败；`artpack_hash` 只随包内容变 | 单测 | 失败/一致 |
| ART-PACK-T05 | 图集校验：复用 `AtlasMeta::validate()` 的坏样本（越界/重叠/旋转/裁剪） | 单测（wb_render） | 与现有 `atlas_meta` 测试一致地报错 |
| ART-PACK-T06 | 调色板：缺色/P60 错/像素越界/单帧色数超限 | 工具（Node 或 Rust） | Error；夹具包通过 |
| ART-PACK-T07 | 图标覆盖：缺 UI 图标且未声明回退 → Error；声明 `UseCore` → L2 命中计数正确 | 单测 + 夹具 | 与 `IconRegistry::coverage` 一致 |
| ART-PACK-T08 | 九宫格/主题：缺令牌、切片越界、`min_hit` 降低 | 单测 | Error |
| ART-PACK-T09 | 字体链：缺字形回退顺序 `pixel → sans → bitmap8`；OFL 缺失 | 单测 + 工具 | 回退顺序与 `theme.ron:24` 一致 |
| ART-PACK-T10 | 许可/AI 闸门：禁例许可、缺 `credits`、`direct_pixel_ratio=40`、`t0_human_redrawn=false` | 工具 | Error |
| ART-PACK-T11 | 确定性：同一存档/同一 tick 序列在 core 包与夹具包下 `world_hash` 一致；`artpack_hash` 不同 | 无头集成测试 | 逐字节一致 |
| ART-PACK-T12 | 原子切换与回滚：坏包激活失败后当前 `ArtPackSet` 指针不变、渲染继续 | 单测（wb_app） | 指针/哈希不变 |
| ART-PACK-T13 | 替换演练 D-1（步 1–7） | 脚本 + 截图 | diff 报告符合期望 |
| ART-PACK-T14 | 性能：core 包 + 夹具包加载时间、切换时间、纹理内存 ≤ 预算 | 基准（报告数字，不设死线） | 记录基线；切换不丢帧（`[推断]` 以实测为准） |

---

## 5. 成本、风险与边界

### 5.1 成本估算

| 项 | V0（最小） | V1 | V2（门控后） | 说明 |
|---|---|---|---|---|
| `artpack.ron` 核心清单 + 校验脚本 | 0.5–1 人日 | — | — | 纯数据 + 复用现有 `validate_assets.mjs` 检查项 |
| 路径参数化（`WB_ART_PACK`、`theme.ron` 相对包根、`FontStack`） | 0.5 人日 | — | — | 复用 `ArtBank::load(root)` 现有接缝 |
| 夹具包（palette-swap / slate-theme） | 0.5 人日 | — | — | 由脚本生成，不手画 |
| `wb_render::atlas::pack`（清单/解析/校验/回退/哈希） | — | 2–3 人日 | — | 纯数据层，单测为主 |
| `wb_app::artpack`（发现/加载/暂存/原子切换/报告） | — | 1.5–2 人日 | — | 复用 `ArtBank` PNG 解码 |
| `WorldArt` 泛化 + 实体间接层（帧名→索引） | — | 1–2 人日 | — | 影响 `raster.rs`/`scene.rs`/`app_shell.rs` 的 `&FirstAtlas` 参数 |
| 设置界面「美术包 / 主题」+ 失败 toast | — | 1–2 人日 | — | 新增 1 个设置分区，非新页面 |
| `wb_headless artpack validate` + CI 闸门 | — | 1 人日 | — | 复用 `wb_headless` 子命令框架 |
| 替换演练脚本 + diff 工具 | — | 1 人日 | — | 复用截图测试 |
| 社区包导入/禁用、局部覆盖、AI 审查流、开发期文件监听 | — | — | 3–6 人日 | 门控后 |
| **合计** | **≈1.5–2 人日** | **≈7.5–11 人日** | **≈3–6 人日** | `[估算]`，不含美术内容制作 |

### 5.2 风险表

| # | 风险 | 影响 | 缓解 | 重访信号 |
|---|---|---|---|---|
| R-1 | 美术包影响确定性 | 回放/联机分叉 | 红线：`artpack_hash` 不入 `world_hash`/`content_hash`；ART-PACK-T11 门禁 | 任何把包信息写进模拟/存档哈希的提案 |
| R-2 | 切换卡顿/显存峰值 | 体验 | 暂存后帧边界 swap；旧包延迟释放；页数/显存预算 V-07；low 档 ≤16 MiB（25 章 §6.3） | 实测切换 > 1 帧或显存超预算 |
| R-3 | 包体积膨胀 | 发行/下载 | 单页 PNG ≤4 MiB；POT；`oxipng -o 4` 无损；索引色可选（禁有损量化，25 章 §6.3） | 核心包 PNG 合计 > 16 MiB |
| R-4 | AI 资产许可/版权 | 发行合规 | `ai` 块必填 + V-14；Pre-Generated 披露映射；prompt 摘要留痕；T0 人工重绘 | Steam 审查或社区投诉 |
| R-5 | 内容 ID 漂移 | 换包后实体显示错 | 包不得重命名内容 ID；`species_art` 只做映射；L2/L4 诊断 | 出现「换包后某物种空白」 |
| R-6 | 与 D46 单一真源冲突 | UI/字体重复权威 | 核心包 = 现有三目录；替代包沿用命名空间与回退链；V-09/V-12 | 出现第二套 `ui_icon_*` 权威 |
| R-7 | 热替换半途状态 | 崩溃/闪烁 | `try_activate` 全量构建成功才 swap；失败保留旧包；帧边界切换 | 任何「就地改 `AtlasData`」实现 |
| R-8 | 社区包信任 | 崩溃/恶意路径 | 本地目录 + 校验 + 默认不加载；路径只允许包根内相对路径（禁 `..`/绝对路径）；V-15 | 开放导入 zip 之前必须先有路径穿越测试 |
| R-9 | 范围膨胀（包商店/脚本/在线） | 拖慢主线 | 明确「不做」清单（§5.3）；V2 门控 | 任何「下载即启用」提案 |
| R-10 | 美术制作成本被低估 | 包「换皮」不完整 | V-09/V-12 覆盖检查 + L2 命中比例告警；主题包优先（成本低） | L2 命中 >20% 的包流入发布 |

### 5.3 明确不做（not doing）

- 不做在线包市场、自动下载、账号/订阅、评分体系；
- 不做包内脚本/代码（美术包纯数据；与 I-01/I-09 的「不建 `wb_script`」一致）；
- 不做运行时像素重绘/程序化 hue-shift（除 `FirstAtlas` 既有回退）；换色一律预烘；
- 不做美术包改内容定义（物种/规则/物品/群系）——那是 `wb_mod` 的事；
- 不做逐帧文件监听热重载（开发期重载/重启足够，V2 再议）；
- 不把 `artpack_hash` 写进 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`；
- 不改变 D46 的路径与命名空间（`assets/ui/atlas_ui.*`、`assets/fonts/`、`ui_icon_*`/`art_icon_*`）；
- 不在 V0 新增设置页面或新 crate。

---

## 6. 采纳建议与 MVP 路径

### 6.1 采纳建议

**建议主进程裁决：`adopted_B_staged`（Art Pack v1 分阶段）**——
- **方向采纳**：Art Pack（base + theme overlay + overlay）+ `artpack.ron` 清单 + 五级回退 + 表现层 `artpack_hash` + 许可/AI 闸门；
- **V0 只做「接口预留与校验」**（清单索引 + 路径参数化 + 只读校验脚本 + 夹具包 + 演练脚本雏形），挂到既有资产/字体/CI 任务顺带完成，不新派 V0 页面/新 crate；
- **V1 做完整切换**（`wb_render::atlas::pack` + `wb_app::artpack` + `WorldArt` 泛化 + 设置界面下拉 + `wb_headless artpack validate` + CI 闸门 + 演练 D-1 进合并门禁）；
- **V2 门控**：社区包导入/禁用、局部覆盖（EditImage 类）、AI 包审查流、开发期文件监听——门控条件见 §6.4。

### 6.2 V0 清单（零新页面；可挂到现有任务）

1. 新增 `assets/artpack.ron`（`kind: Base`、`id: "core"`、`schema: 1`、`pack_api: 1`、`version: "0.2.0"`、`palette`/`world_atlas`/`theme`/`fonts` 指向现有路径、`license`/`ai` 如实填写）。
2. `wb_app` 资产根解析增加 `WB_ART_PACK`（优先于 `WB_ART_DIR`；未设时走现有逻辑，行为不变）；`theme.ron` 的 `assets` 路径按「相对包根」解释（core 包根=`assets/`，现有值零改动）。
3. 只读校验脚本 `tools/art/validate_artpack.mjs`（或并入 `validate_assets.mjs`）：V-01/V-03/V-05/V-06/V-07/V-08/V-13/V-14 的 core 包版本；输出 `artpack_report.json`。
4. 夹具包生成（`tools/art/gen_artpack_fixtures.mjs`）：`fixture-palette-swap`（仅 `remap`）+ `fixture-slate-theme`（仅主题令牌/切片/字体链），输出到 `tests/fixtures/artpacks/`，不进发行包。
5. 演练脚本雏形：`WB_ART_PACK=tests/fixtures/artpacks/fixture-palette-swap wb_app --screenshot` 与基线 diff、还原 diff=0。
6. 单测：`world_hash` 在 core 与夹具包下一致（ART-PACK-T11 的 V0 版）。

### 6.3 V1 清单

1. `wb_render::atlas::pack`（清单解析/写出、`resolve`、`validate` V-01…V-16、回退解析、`artpack_hash`）+ 单测 T01–T10。
2. `wb_app::artpack`（`discover`/`ArtPackSet`/`try_activate`/帧边界 swap/`artpack_report.json`）+ `WorldArt` 泛化与帧名间接层。
3. 设置界面「美术包 / 主题」下拉 + 失败回滚 toast；`--art-pack` CLI 与 `WB_ART_PACK`。
4. `wb_headless artpack validate <dir>`（无头、可进 CI）；许可/AI 闸门接入 CI。
5. 替换演练 D-1 全流程（步 1–7）进合并门禁；截图 diff 报告模板。
6. 文档：`assets/art/README.md` / `assets/ui/README.md` 增加「Art Pack v1」节；`docs/MODDING_TEMPLATE.md` 的 `assets/` 占位指向 Art Pack 规范。

### 6.4 V2 门控（全部满足才启动）

1. V0/V1 可玩闭环稳定，且 V1 的 Art Pack 至少经历 1 次真实替换（内部制作第二套 base 包或 3 套 theme 包）；
2. 架构巡检无 P0/P1 与 Art Pack 相关未关闭项；
3. 社区包导入的路径穿越/zip 炸弹/超大页/坏 PNG 安全测试通过；
4. 许可与 AI 闸门在 CI 连续通过，且 `artpack_report.json` 在玩家反馈中可用；
5. 有真实需求（如 ≥3 个外部作者要局部覆盖或 ≥1 个 AI 辅助包要发行）。

### 6.5 开放问题（转后续辩论/裁决）

- Q-10-01：Theme Overlay 是否允许「只覆盖部分 UI 图标」？本报告建议必须声明 `UseCore` 回退，不允许隐式部分覆盖。
- Q-10-02：`WorldArt` 泛化（`Arc<dyn WorldArt>`）会改动 `raster.rs`/`scene.rs`/`app_shell.rs` 的签名，是否值得在 V1 一并做，还是先保留 `&'static` + 进程重启切换？
- Q-10-03：调色板重映射（`remap`）在加载期做还是制作期预烘？本报告建议加载期做（零重绘、可组合），但需确认对 `art.lock.json` 的 `palette_hash` 语义无冲突。
- Q-10-04：`artpack_hash` 是否进联机握手（仅提示）？本报告倾向「可进、仅提示、不入 `content_hash`」。
- Q-10-05：核心包 `artpack.ron` 的 `id` 是否固定为 `"core"`（供 `extends: "core@^1"` 引用）？
- Q-10-06：AI 辅助包在「社区包」阶段的披露粒度（是否强制公开 `prompt_digests`？）——本报告建议包清单必填、玩家界面展示 `assisted` 标记。
- Q-10-07：是否把 `tools/art/validate_assets.mjs` 的检查逐步迁到 Rust（`wb_headless artpack validate`），避免 Node/Rust 两套校验器漂移？
- Q-10-08：`assets/art/atlas/font.png`（deprecated 8×8 ASCII）是否在 V1 彻底移出核心包？D46 已标 deprecated，本报告不主动删，留待字体任务裁决。

---

## 7. 来源与局限

**外部来源（全部 2026-12-21 抓取，详见 `web_refs/idea-i10-artpack/SOURCES.md` 与 `web-fetch-notes.md`）**：
- Minecraft Wiki：<https://minecraft.wiki/w/Resource_pack>（W10-01）、<https://minecraft.wiki/w/Pack_format>（W10-02）
- Factorio：<https://lua-api.factorio.com/latest/auxiliary/mod-structure.html>（W10-03）、<https://lua-api.factorio.com/latest/auxiliary/data-lifecycle.html>（W10-04）
- Stardew Valley Content Patcher：<https://raw.githubusercontent.com/Pathoschild/StardewMods/develop/ContentPatcher/docs/author-guide.md>（W10-05）、<https://github.com/Pathoschild/StardewMods/tree/develop/ContentPatcher>（W10-06）
- Terraria Wiki：<https://terraria.wiki.gg/wiki/Resource_Pack>（W10-07）
- RimWorld Wiki：<https://rimworldwiki.com/wiki/Modding_Tutorials/Textures>（W10-08）、<https://rimworldwiki.com/wiki/Modding_Tutorials/Mod_folder_structure>（W10-09）
- Godot Mod Loader：<https://github.com/GodotModding/godot-mod-loader>（W10-10）、<https://wiki.godotmodding.com/guides/modding/mod_structure/>（W10-11）、<https://wiki.godotmodding.com/guides/modding/overwriting_game_resources/>（W10-12）
- Bevy：<https://docs.rs/bevy/latest/bevy/asset/struct.AssetPlugin.html>（W10-13）、<https://docs.rs/bevy/latest/bevy/asset/processor/index.html>（W10-14）、<https://raw.githubusercontent.com/bevyengine/bevy/main/examples/asset/hot_asset_reloading.rs>（W10-15）、<https://raw.githubusercontent.com/bevyengine/bevy/main/examples/asset/asset_loading.rs>（W10-16）
- Godot 引擎：<https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/import_process.html>（W10-17）、<https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_images.html>（W10-18）
- Aseprite CLI：<https://www.aseprite.org/docs/cli/>（W10-19）；TexturePacker：<https://www.codeandweb.com/texturepacker/documentation>（W10-20）
- Cataclysm: DDA `doc/TILESET.md`：<https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/TILESET.md>（W10-21）
- OpenTTD NewGRF：<https://wiki.openttd.org/en/Manual/NewGRF>（W10-22）；WorldBox Steam：<https://store.steampowered.com/app/1206560/WorldBox_-_God_Simulator/>（W10-23）
- Lospec：<https://lospec.com/palette-list>（W10-24）；PixelLab：<https://www.pixellab.ai/>（W10-25）；Retro Diffusion：<https://www.retrodiffusion.ai/>（W10-26）；Steamworks Content Survey：<https://partner.steamgames.com/doc/gettingstarted/contentsurvey>（W10-27）

**局限**：
1. Minecraft Wiki / Lospec 通过 WebFetch 读取（curl 403/JS 壳），摘录为要点转录而非逐字全文；具体 `pack.mcmeta` 完整 JSON schema 未逐字段核对（由 W10-01/W10-02 的摘要覆盖）。
2. Stardew Wiki 页面 403，Content Patcher 以官方 author-guide 为准；Factorio 的 `graphics/` 覆盖细节（prototype API 的 sprite 定义）未深入抓取，只用了 mod 结构与生命周期文档。
3. WorldBox 官方 mod 格式未文档化（Steam 页仅列 Steam Workshop 功能）；社区 loader 细节标 `[待验证]`，未作为设计依据。
4. 未运行任何被调研项目，也未在本仓库写实验代码；所有性能/工期数字均为 `[估算]`，需在 V0/V1 用实测替换。
5. `wb_core` 是否向 `wb_render` 导出 blake3 未核对（标 `[待验证]`）；`feat/v0-app-three` 的 `assets.rs` 尚未合入 main，本报告按其接口设计，合并后需按实际签名微调。
6. 本报告只探索，不做裁决；V0 清单是否被 D43 允许挂靠既有任务，由主进程裁决。
