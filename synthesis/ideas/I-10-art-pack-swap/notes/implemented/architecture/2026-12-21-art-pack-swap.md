# Agent Note: Art Pack / Theme Swap —— 可替换美术包与主题系统（I-10 探索结论）

Status: implemented

## Problem

《新世界盒》的美术资产已经是真实像素资产（`assets/art` 7 页 / 2,907 帧、`assets/ui` 102 帧图集 + 九宫格 + `theme.ron`、`assets/fonts` 字体链），但它们是**以固定路径硬编码**被读取的：`wb_app::assets::ArtBank` 认 `assets/art/atlas/atlas.json` 与 `palette.json`（`feat/v0-app-three:crates/wb_app/src/assets.rs:31,809-870`），UI 的 `theme.ron` 里写着 `ui/atlas_ui.png` 等相对路径（`game/assets/ui/theme.ron:26-29`），字体目录是常量 `FONT_ASSETS_DIR = "assets/fonts"`（`crates/wb_app/src/ui/font.rs:385`）。结果是：想换一套像素风格、调色板、图标、字体或 UI 皮肤，必须改代码/改目录/手工替换文件，既不能并行制作多套主题，也无法在切换前校验、失败时回退，更无法让程序化生成包、AI 辅助包或社区包以「数据包」形式接入。

用户与 D38/D40 要求「把整个美术资产剥离，觉得不好看可以快速切换美术资产图标/生物」（`workspace/state/directives.csv:39,41`）；D46 又要求 UI 图标/九宫格/令牌与字体保持单一真源（`:47`）；D43 冻结了 V0 的非 V0 新派（`:44`）；D49 要求 `wb_app` 默认 feature 为空、bevy 仅可选 `bevy_view`（`CLAUDE.md` 2026-12-21）。缺少的是一层**包契约**：清单、版本兼容、校验、回退、原子切换与许可/AI 披露——不补这一层，美术资产无法真正「剥离成可替换数据包」。

## Decision

I-10 探索结论（2026-12-21，`synthesis/ideas/I-10-art-pack-swap/exploration.md`）建议主进程裁决方向为 **`adopted_B_staged`（Art Pack v1 分阶段）**，并确定以下架构事实作为后续辩论/裁决与实现的基线：

1. **三层正交模型**：`Base Art Pack`（自洽完整资产，核心包 `id: "core"` 就是现有 `assets/art` + `assets/ui` + `assets/fonts`，D46 路径不迁移）+ `Theme Overlay`（只改调色板重映射、UI 令牌/玻璃/状态规则、九宫格切片、字体链，不改语义 ID 集合）+ `Overlay`（增量 Mod 资产包，`extends` 某个 base，加载序跟随 `wb_mod` 的 `(topo_layer, mod_id, path)`）。
2. **唯一必需清单 `artpack.ron`（ArtPack v1）**：`schema`、`pack_api`、`id`、`version`（semver）、`kind: Base|Theme|Overlay`、`extends: Option<PackDep>`、`priority`、`game_version`/`content_api`、`palette`（64 色、P60=`#ff3b30`、outline=`#2a1a12`、可选 `remap_from` 索引重映射）、`world_atlas`（`AtlasMeta` 兼容）、`theme`（`theme.ron`/`ui_slices`/`icons`/`atlas_ui`/`palette_ui`）、`fonts`（语义角色 + `fallback_chain`）、`fallbacks`、`license`（SPDX 白名单 + `licenses/{SOURCES,CREDITS}.csv`）、`ai`（`assisted`/`tools`/`direct_pixel_ratio`/`prompt_digests`/`human_edit_note`/`t0_human_redrawn`）、`budget`、`lock`。`assets/art/manifest.json` 仍是生成器产物，二者不互相替代。
3. **加载顺序写死且确定**：`core → theme overlays（priority 升序、同值按 id 字节序）→ overlay packs（`wb_mod` 加载序）`；同一条目后者覆盖前者，最终来源写入诊断（`source_pack`）。
4. **五级回退链**：L0 激活包精确帧 → L1 包内别名/模板回退（物种缺帧→同 archetype 模板基础体型；缺 16px LOD→32px 最近邻缩放）→ L2 核心包同名帧 → L3 `FirstAtlas` 程序化回退（仅 26 生境瓦片、树/石/灌木/芦苇/花、16 种人物；`crates/wb_app/src/atlas.rs:14-24,94`）→ L4 占位 + `error` 诊断（UI 洋红块；**禁止静默回退到帧 0**）。回退在加载期一次性建表，运行期 O(1) 查表；L2 命中比例 >20% 记 `warn`，任何 L4 命中使包不可激活。
5. **校验规则 V-01…V-16**：清单/版本/依赖/锁与 sha256/`AtlasMeta::validate()`/页与纹理预算（low 16 MiB、medium 64、high 128；复用 `AtlasBudget`，`crates/wb_render/src/atlas.rs:150`）/调色板闭合与单帧色数上限/图标覆盖（复用 `IconRegistry::missing_in_atlas` 与 `coverage`，`crates/wb_render/src/atlas/registry.rs:723,757`）/九宫格/主题 9 令牌与 `min_hit_*` 下限（32/44）/字体字形覆盖 `ui_text_corpus.txt` 与 OFL/许可白名单（CC0、OGA-BY 3.0/4.0、CC-BY 4.0、OFL 1.1；禁 CC-BY-SA/GPL/NC）/AI 披露（`direct_pixel_ratio ≤ 30`、T0 轮廓人工重绘）/回退声明/运行时无 L4。
6. **确定性红线**：美术包只影响表现层；`artpack_hash = blake3("wb_artpack.v1" || pack_id || pack_version || sorted(path || sha256))`，**永不进入** `world_hash`、`content_hash`、`overlay_hash`、`shape_hash`（`wb_mod/src/hash.rs:27-33` 的既有域不变）。存档只记内容哈希；玩家美术包选择存用户设置（可选世界级 cosmetic 提示），不同包读同一存档必须成功。
7. **分层接口**：`wb_render::atlas::pack`（V1 新增，std-only：清单解析/`resolve`/`validate`/回退解析/哈希输入）不读文件、不依赖 Bevy；`wb_app::artpack`（V1 新增，L4）负责发现、读文件、调用现有纯 Rust PNG 解码、构建不可变 `ArtPackSet`、帧边界原子 swap 与回滚、写 `artpack_report.json`；`WorldArt` 由 `&'static dyn WorldArt` 泛化为可替换 `Arc<dyn WorldArt + Send + Sync>`；`ArtBank::load(root)` 保留为兼容入口，新入口按清单读取。D49 下无 bevy 构建仍可加载与校验数据，切换 UI 与帧边界 swap 仅属于 `bevy_view` 构建。
8. **热替换承诺边界**：开发期用 `WB_ART_PACK`/`--art-pack`（或重启/重载命令）；运行时只在设置界面/控制台做「staging 全量构建 → 帧边界 swap → 旧包延迟释放」，失败保留旧包 + 诊断 toast。不做逐帧文件监听热重载、不做运行时 hue-shift/像素重绘（换色预烘；`wb_render/src/atlas.rs:21-22`「ramp 一律预生成」）。
9. **与 `wb_mod`/D46 的边界**：美术包不是 `wb_mod` 数据 overlay（独立 `ArtPackId` 与哈希域）；`ModManifest` 只可选声明推荐 `art_pack`；核心包内 D46 继续成立——`assets/ui/atlas_ui.*` 是 UI 图标/九宫格/光标/令牌唯一权威，`assets/art` icons 仅 `art_icon_*`/`art_icon16_*`，字体只在 `assets/fonts/`；替代包沿用同一命名空间与回退链（Fusion Pixel → Noto 子集 → bitmap8），因此查找代码不按包分支。
10. **分阶段与门控**：V0（零新页面，可挂既有资产/字体/CI 任务）只做 `assets/artpack.ron` 核心清单、`WB_ART_PACK` 与 `theme.ron` 相对包根、只读校验脚本、`tests/fixtures/artpacks/` 夹具包（`fixture-palette-swap`、`fixture-slate-theme`）、演练脚本雏形与 `world_hash` 一致性单测；V1（V0/M9 关闭后）做 `wb_render::atlas::pack` + `wb_app::artpack` + `WorldArt` 泛化 + 设置下拉 + `wb_headless artpack validate` + CI 闸门 + 替换演练 D-1 进合并门禁；V2 门控社区包导入/禁用、局部覆盖（Content Patcher `EditImage` 类）、AI 包审查流、开发期文件监听。明确不做：在线包市场/自动下载、包内脚本、包改内容定义、`artpack_hash` 入模拟哈希。

外部依据：Minecraft Resource Pack / Pack format（`pack.mcmeta` 唯一必需、`assets/<namespace>` 覆盖、`overlays`、`supported_formats`）、Factorio Mod structure / Data lifecycle（`info.json`、依赖表达式、依赖深度→内部名排序）、Stardew Content Patcher（`content.json` `Format 2.9.0`、`Load`/`EditImage`/`EditData`）、Terraria Resource Pack（`pack.json`）、RimWorld 纹理/Mod 目录（统一加载器撞名警告、Versioned Folders、`LoadFolders.xml`）、Godot Mod Loader（zip、`overwrites.gd`、禁用无痕、Profiles）、CDDA Tileset（`fallback` 图集、expansion、`tile_info.json`）、Bevy `AssetPlugin`/`asset::processor`（处理=资产构建系统、确定性、无损）、Aseprite CLI / TexturePacker（图集与 pivot/9-patch）、Lospec（调色板无全站许可）、PixelLab / Retro Diffusion（AI 工具、输出归属自述）、Steamworks Content Survey（Pre-Generated / Live-Generated 披露）。全部 2026-12-21 抓取，快照见 `web_refs/idea-i10-artpack/SOURCES.md`（W10-01…W10-27）。

## Alternatives considered

- **保持现状，只靠脚本整体替换 `assets/` 目录** — 最强理由：零代码改动，美术迭代已经能靠 `gen_assets.mjs` 重生成。否定原因：无法表达版本兼容、依赖、回退与许可/AI 披露；无法在同一构建里并存多套主题；失败时没有校验闸门与回滚；社区/程序化/AI 包无法以数据包形式接入——不满足 D38/D40「快速切换、可并行制作」的目标。
- **把美术包塞进 `wb_mod` 数据 overlay（复用 `overlay_hash`/`content_hash`）** — 最强理由：复用现有 `ModManager`/`DataPack`/加载序，不用新概念。否定原因：美术包只影响表现层，若进入 `content_hash`/`overlay_hash` 会破坏确定性红线与联机/存档兼容（不同皮肤的玩家无法握手/读同一存档）；且 `wb_mod` 管的是内容定义而非像素资产，语义不同；需要独立 `wb_artpack.v1` 哈希域与 `ArtPackId`。
- **引入 Bevy asset processor / 文件监听做运行时逐帧热重载** — 最强理由：引擎自带、改图即见（Bevy `AssetPlugin.watch_for_changes_override`、`asset::processor` 文档）。否定原因：本项目 `ArtBank` 是 7 页合并的单一 `AtlasData`（`assets.rs` 模块文档），逐帧热重载需要重建图集/纹理/实体索引，收益低风险高；D49 下默认构建无 bevy；且替换演练需要的是「全量校验 + 原子切换 + 回滚」，不是「单文件热重载」。开发期用 `WB_ART_PACK` 重启/重载命令即可。
- **直接照搬 Stardew Content Patcher 的 `EditImage`/`EditData` 局部补丁作为 V1 能力** — 最强理由：局部覆盖省磁盘、允许多包叠加编辑同一图（`author-guide` 原文）。否定原因：局部编辑让校验（色板闭合、单帧色数、图标覆盖）与回退链复杂化；V1 先做整包替换 + 主题叠加即可满足「换一套风格/皮肤」；局部覆盖留 V2 门控。
- **在运行时用 `PaletteSwap`/hue-shift 动态换色，不预烘** — 最强理由：同一图集可出无限配色，包体积最小。否定原因：`wb_render/src/atlas.rs:21-22` 已声明「不提供运行时 hue-shift 公式，ramp 一律预生成」；运行时重绘不可校验、可能破坏单帧色数与描边规则；本报告只允许**索引→索引的确定性查表重映射**（加载期一次）或制作期预烘。

## Consequences

- **收益**：美术资产获得与内容数据同级的「清单 + 版本 + 校验 + 回退 + 许可/AI 披露」契约；换风格/换皮肤从「改代码/改目录」变成「切换数据包」；核心包路径与 D46 单一真源零迁移；主题与 base 可正交、并行制作与独立验收；社区包/程序化包/AI 包有统一接入点；`world_hash`/`content_hash` 不受影响。
- **代价与已知上限**：新增一个包概念与 `artpack.ron` 清单，核心包也要维护索引；V1 需把 `WorldArt` 从 `&'static` 泛化为可替换 `Arc`，触及 `raster.rs`/`scene.rs`/`app_shell.rs` 签名（`[估算]` 1–2 人日）；V1 合计约 7.5–11 人日、V0 约 1.5–2 人日（不含美术制作）；不做运行时逐帧热重载与在线包市场；`wb_core` 是否向 `wb_render` 导出 blake3 待核对；`feat/v0-app-three` 的 `assets.rs` 尚未合入 main，合并后需按实际签名微调。
- **重访信号**：任何把 `artpack_hash` 写入 `world_hash`/`content_hash` 的提案；出现第二套 `ui_icon_*` 权威（破坏 D46）；L2 回退命中 >20% 的包流入发布；社区包导入（V2）前未完成路径穿越/zip 炸弹测试；实测切换卡顿 >1 帧或显存超预算；Steam 审查/社区投诉涉及 AI 或第三方素材许可。

## Verification

- 探索报告 `synthesis/ideas/I-10-art-pack-swap/exploration.md`（10,764 汉字）与外部来源清单 `web_refs/idea-i10-artpack/SOURCES.md`（W10-01…W10-27，2026-12-21）已落盘；登记行在 `synthesis/ideas/IDEAS_REGISTRY.md`（I-10，status=exploring）。
- 本笔记为探索/裁决前置的决策记录；V0 实现落地后，以 ART-PACK-T01…T14（探索报告 §4.2）与替换演练 D-1（§4.1：换包 → 截图 diff → 还原）作为可执行验证：`WB_ART_PACK=tests/fixtures/artpacks/fixture-palette-swap wb_app --screenshot` 与基线 diff、还原 diff=0、两套包下 `world_hash` 逐字节一致。
