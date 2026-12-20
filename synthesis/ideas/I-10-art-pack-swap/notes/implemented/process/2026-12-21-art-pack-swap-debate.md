# Agent Note: I-10 Art Pack / Theme Swap 结构化辩论的裁判结论——部分采纳、V0 最小替换、V1 只做 Theme Overlay + validate、V2 门控

Status: implemented

## Problem

I-10 探索报告（`synthesis/ideas/I-10-art-pack-swap/exploration.md`，10,764 字，27 个来源 W10-01…W10-27）建议按 `adopted_B_staged` 推进「Art Pack / Theme Swap」：核心包 `assets/art` + `assets/ui` + `assets/fonts` 不迁移，新增 `artpack.ron` 唯一必需清单、Base/Theme/Overlay 三层、五级回退、V-01…V-16 校验、表现层 `artpack_hash`，以及 V0 接口预留 / V1 完整切换（含设置界面下拉、运行时原子切换、`WorldArt` 泛化、`wb_headless artpack validate`、演练 D-1 进合并门禁）/ V2 门控社区包。但这份计划与三条现实约束存在张力：① `V1_SCOPE_PLAN.md` 显示 V1 已 142 条满载（P0 67 / P1 62 / P2 13，13 刀预提交砍单，§5.1 R1 范围膨胀为高/高风险），§4.2 已把 F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法列为 CUT，D48 又要求 V1 在 V0/M9 关闭后才执行；② V0 尚不可玩（`verify_v0` 0/14/3/1，U40 八步端到端 0/8，`wb_app` 真实资产未绑定）；③ 并行在飞的 `feat/art-pack-swap`（基于 `app-three`）已用另一套更小的形态落地：`--art-pack <dir>` > `WB_ART_PACK` > 默认 `assets/`，同构目录 overlay，可选 `pack.json`，警告继续 + 单文件回退 core（`crates/wb_app/src/art_pack.rs` 736 行、4 个单测），与探索的 `artpack.ron`（唯一必需、Error 拒载）形成双轨风险。另外 `artpack_hash` 与 `world_hash`/`content_hash` 的边界、remap 与 `art.lock.json` 的 `palette_hash` 语义、许可白名单按分发链分级、low 档 16 MiB 纹理预算余量（core 7 页 ≈13.75 MiB + UI 图集 0.5 MiB，余量 <2 MiB）都未写死。需要一场结构化辩论（正方 / 反方 / 裁判）给出可裁决的结论建议。

## Decision

I-10 辩论的裁判结论（`synthesis/ideas/I-10-art-pack-swap/debate.md`，2026-12-21）建议主进程裁决为 **`adopted_partial`（部分采纳）**，即探索 `adopted_B_staged` 的收窄版，并给出以下现在生效的边界：

1. **采纳方向**：Art Pack / Theme Swap 的表现层独立包契约（核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`，`id: "core"` 固定，D46 路径与命名空间零迁移；清单 + 校验 + 回退 + 许可/AI 字段；`artpack_hash` 只属表现层）。
2. **V0 只做最小替换**：以在飞 `feat/art-pack-swap` 为唯一事实——`--art-pack <dir>` / `WB_ART_PACK` overlay 目录 + 可选 `pack.json`（`name`/`version`/`license`/`credits`/`art_version`/`overrides`）+ 只读校验脚本（`tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`，输出 `artpack_report.json`）+ 1 个 palette-swap 夹具包（`tests/fixtures/artpacks/`）+ 「同存档同 tick 序列 core 与夹具包下 `world_hash` 逐字节一致」单测。挂在 V0 既有资产/字体任务上，不新派 V0 页面、不新增 crate，不做 `artpack.ron` 完整 schema / `kind` / `extends`（D43）。
3. **V1 只做 Theme Overlay + validate**：`wb_render::atlas::pack`（std-only：清单最小 schema 解析/写出、V-01…V-16 的 V1 子集校验、回退表、`artpack_hash` 输入拼接——不读文件、不依赖 Bevy）+ `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、`ArtPackSet`、调色板索引 remap 加载期查表、`artpack_report.json`、警告/错误分级，CLI/环境变量切换、进程重启生效）+ `wb_headless artpack validate <dir>`（唯一权威校验器）+ 演练子集（core + palette-swap + slate-theme，只跑 4–8 张基准截图 + diff 报告，**不进 V1-P09 72 截图矩阵**）。定位为 V1b Iter-10 美术全量顺带项，**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**；工時约 2.5–4 人日 `[估算]`。**不做**：设置界面下拉、运行时原子切换、`WorldArt` 泛化（`Arc<dyn WorldArt>`）、实体「帧名→索引」间接层、`wb_mod` 加载序集成、`ModManifest` 推荐外观包。
4. **V2 门控**：运行时原子切换 + 设置页下拉、逐帧/文件监听热重载、社区包本地导入/禁用、局部覆盖（`EditImage` 类）、AI 包审查流。门控 = ① V0/V1 可玩闭环稳定且 V1 发布；② V1 Art Pack 经历 ≥1 次真实替换（内部第二套 base 或 ≥3 套 theme/overlay 并实际用于审校/截图）；③ 架构巡检无 P0/P1 相关未关闭项；④ 路径穿越/zip 炸弹/超大页/坏 PNG/深嵌套 RON 负例测试全过（若支持 zip）；⑤ 有可测需求（内部走查或外部作者反馈记录，不用不可采集遥测）；⑥ 主进程新裁决；运行时切换（V2a）与社区包导入（V2b）各自独立 go/no-go。
5. **明确驳回**：在线包市场/自动下载/账号评分、包内脚本/代码、美术包改内容定义（物种/规则/物品/群系）、运行时 hue-shift/像素重绘（除既有 `FirstAtlas` 回退，仅允许 64 项索引→索引加载期确定性查表）、`artpack_hash` 进入任何模拟/存档/回放哈希、V1 内做 `wb_mod` 式 Mod 分发与 Mod 管理页、包签名/PKI 体系。

## 关键边界条件（五条）

1. **确定性红线**：`artpack_hash` 使用独立域 `wb_artpack.v1`（`wb_core::blake3`，NFR-24），只属表现层，**永不进入** `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`，不进存档段/回放校验/联机匹配；验收必须含「同一存档、同一 tick 序列在 core 包与替代包下 `world_hash` 逐字节一致」（ART-PACK-T11）；`wb_sim`/`wb_world`/`wb_save` 不知道包存在（D44 依赖方向不变）。联机握手「外观提示」字段随联机立项再议（UI-SCR-20 已 CUT）。
2. **单一真源（D46）与一种清单格式**：核心三目录路径与命名空间零迁移（`ui_icon_*`/`art_icon_*` 边界、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 不变）；V0 认在飞 `pack.json`，V1 迁并为 `artpack.ron` 唯一格式（`pack.json` 作为兼容读入并给 deprecation 警告或直接废弃），`manifest.json` 仍是生成器产物；仓库内不得长期并存两套包清单权威；替代包沿用同一语义 ID，不得重命名物种/群系/图标/令牌 ID；探索的 `kind: Overlay`（增量 Mod 包）改名 `kind: ModPack`（或 `Patch`），`overlay` 一词专指在飞的文件覆盖语义。
3. **范围与时点边界**：V0 不新增页面/crate、不申请 V0 新派（D43）；V1 只做 Theme Overlay + validate，不新增 V1-P 出口编号、不占 V1a 关键路径、不触碰 `V1_SCOPE_PLAN.md` §4.2 的 CUT 面（F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法）；社区包/运行时切换/热重载/局部覆盖一律 V2 门控。
4. **许可/AI 分级与诚实性**：校验器是字段闸门不是法律保证；白名单（CC0/OGA-BY/CC-BY 4.0/OFL；禁 CC-BY-SA/GPL/NC）按分发链分级——官方/随游戏发行包 Error 拒载，玩家本地自用独立 mod 包 Warn + UI 红标（沿用 25 章 §6.5「独立 mod 包且主进程批准例外」）；AI 字段必填、`direct_pixel_ratio ≤30`、T0 关键轮廓人工重绘、`prompt_digests` 仅摘要、Steam Pre-Generated 披露；AI 只在离线制作期使用，不引入 Live-Generated；`direct_pixel_ratio`/`t0_human_redrawn` 明确为「自报 + 抽检」；Lospec 调色板无全站许可（W10-24），须逐盘确认并登记 `SOURCES.csv`；替代/AI 包不得替代 V1-P09 成品线验收（V1-P09 只认 core 包渲染结果）。
5. **回退与激活分级 + 路径安全**：Error（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活；Warn（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中比例 >20%、缺可选字段）= 可激活 + 诊断 + 报告；L4（占位 + error 诊断）只在 L0–L3 全失败（core 也缺）时发生且禁止静默回退帧 0；core 包与官方发行包禁止任何 L4；包内路径必须为包根内相对路径（禁 `..`/绝对路径/盘符/符号链接逃逸）；V0 校验脚本即含路径穿越负例测试。

## 对探索 V-01…V-16 的逐条裁判

- **可接受**：V-02（版本闸门，V0 简化）、V-06（`AtlasMeta::validate()`）、V-10（九宫格边界）、V-11（9 令牌与 `min_hit_*` ≥32/44，补字号缩放 100/125/150% 不破版）、V-04（`extends` 仅 V1 起、V0/V1 只允许 `extends: core@^1`）、V-15（补路径安全与长度/文件数上限）。
- **需修改**：V-01（V0 先认 `pack.json`，V1 迁并 `artpack.ron`，V0 允许 `version` 缺失记 Warn）、V-03（最小形态默认是 overlay 目录，不强迫填全 Base 字段；`kind` V1 才引入）、V-05（在飞无 lock 字段，V0 校验脚本以「`overrides`/文件列表对账 + 实际文件 sha256」为准）、V-07（以 VRAM 字节预算为主：low 16 / medium 64 / high 128 MiB，取代 `max_pages: 8` 硬计数）、V-08（P60=`#ff3b30`/outline=`#2a1a12` 为语义保留色不可改；像素级闭合扫描放 `--full`/`make art`，提交级只对账 `palette_hash`；remap 后不得用原 `palette_hash` 冒充包声明色板，单列 `remap_hash`/`effective_palette_hash`）、V-09（V0 缺 UI 必需图标只 Warn 并列出；V1 起未声明 `UseCore` 的缺失 = Error）、V-12（`ui_text_corpus.txt` 由 zh-CN/en `LocBundle` 派生/同步，避免字形覆盖 CI 漂移）、V-13（按分发链分级，见边界 4）、V-14（自报 + 抽检 + 发行披露，UI 标 AI 徽标）、V-16（L4 仅 core 也缺时发生；单文件缺失回退 core 属 L2 可激活 + Warn；L2 >20% Warn；「无 L4」是 core 包与官方发布包门禁）。
- **新增建议**：V-17 清单/目录一致性与 `art_version` 对账（在飞已有警告）；V-18 `pack_api`/`schema` 兼容矩阵与迁移（仿 Minecraft `pack_format`）。

## 三层模型、五级回退、分阶段的裁判

- **三层**：Base 可接受但 V1 不以「替代 Base 包」为验收前置（先「core 为 Base + Theme/overlay」）；Theme Overlay 为 V1 核心（只改参数面，不增删语义 ID，部分覆盖必须声明 `UseCore`，V1 用最小目录 + 可选索引落地）；Overlay（增量 Mod 包）改名 `ModPack`/`Patch`，`wb_mod` 加载序集成放 V2。
- **五级回退**：L0、L2（=在飞单文件回退 core）、L3（`FirstAtlas`，仅世界层，不扩张）可接受；L1 只保留「缺 16px LOD → 32px 最近邻缩放（`UseCanonicalScaled`）」与图标 `spec_alias`，模板基础体型回退放 V2；L4 按上述 Error 分级；加载期建表 O(1) 是 V1 承诺，V0 不写性能承诺。
- **分阶段**：V0 收窄为在飞最小替换 + 校验脚本 + 夹具 + 确定性单测；V1 收窄为 Theme Overlay + validate（V1b 顺带）；V2 门控见 Decision 第 4 条。
- **开放问题**：Q-10-02 裁定 V1 不做 `WorldArt` 泛化（保留 `&'static` + 重启切换）；Q-10-03 官方 base/theme 优先制作期预烘，加载期 remap 仅限 64 项 `u8→u8` + 可选 62 色值替换、无浮点、计入 `artpack_hash`；Q-10-04 V1 不做联机，只留红线；Q-10-05 同意 `id: "core"`；Q-10-06 清单 `ai` 块必填 + UI 徽标，`prompt_digests` 仅摘要；Q-10-07 V1 以 `wb_headless artpack validate` 为唯一权威，Node 脚本只作 V0 过渡/生成工具；Q-10-08 `font.png` 不主动删。

## 要回填的文档与验收标准

- **回填**：`synthesis/blueprint/V1_SCOPE_PLAN.md`（§4.3 增补 I-10 行：V1b 顺带、不新增 V1-P、V2 门控六条；§4.2 注明 Art Pack 非 Mod 分发，F-130/F-180/UI-SCR-13/PLY-20 维持 CUT）；`synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md`（§6 增补 6.8 Art Pack 清单/校验/回退，与 §6.1/§6.5/§6.6/§6.7 交叉引用）；`GAME_DEV_REQUIREMENTS.md` §3（新增 ART-41 或 ART-39 注记）与 §6（NFR-07/NFR-30/NFR-40 注记 + §6.2 ARCH 表现层美术包接口）；次要：`docs/MODDING_TEMPLATE.md`、`assets/art/README.md`、`assets/ui/README.md`、`docs/ART_PACK.md`、`IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json`（状态 `exploring`→`debating`→`adopted_partial`，由主进程写）、`verdict.md`（主进程）。
- **验收标准**：AC-1 V0 替换与还原（`--art-pack` 夹具可启动；世界区域变化 ≥ 首次实测校准阈值，UI 布局包围盒 diff=0（文本区域除外）；还原后与基线 diff=0；`artpack_report.json` 含 `pack_id`/`source_pack`/`fallback_l2`/`artpack_hash`）；AC-2 确定性与隔离（core 与夹具包下 `world_hash` 逐字节一致，`artpack_hash` 不同且不出现在任何模拟/存档/回放哈希字段；`cargo tree -p wb_sim/wb_world/wb_save` 无 artpack 依赖；默认 features 无 bevy 可加载校验）；AC-3 校验器与负例（core 0 error；非法清单/缺 name/缺许可/AI 40%/T0 未重绘/调色板缺色或保留色被改/图集越界/路径穿越 → Error；单文件缺失或损坏、`art_version` 不一致 → Warn + 回退 core + 计数）；AC-4 D46 与单一格式（核心三目录零迁移、命名空间与字体回退链不变、只有一种清单权威）；AC-5 性能与不回归（low ≤16 / medium ≤64 / high ≤128 MiB；core 包 V1-P09 72 矩阵与 `artqa` 0 hard fail 不回归；演练子集不含 V1-P09 基线；`--soak` FPS/step/RSS 不因包层回退）。

## Alternatives considered

- **全盘采纳探索的 `adopted_B_staged`（V1 完整切换含设置页、`WorldArt` 泛化、实体间接层、演练 D-1 进合并门禁）** — 最强理由：一次把「稳定寻址 + 统一解析 + 原子切换」做齐，避免 V2 返工，且外部先例（Minecraft/Factorio/Content Patcher/Godot Mod Loader）都支持完整包系统。否定原因：V1 已 142 条满载且 §4.2 已 CUT 热重载/Mod 分发/Mod 管理面；`WorldArt` 泛化改动 `raster.rs`/`scene.rs`/`app_shell.rs` 签名并在 D49 下只存在于 `bevy_view` 构建；7.5–11 人日 `[估算]` 在 V0 未可玩时是与 U40 冲突的资源挪用；先做 Theme Overlay + validate 能拿到大部分收益而不碰这些。
- **驳回 I-10、维持现状（只靠 `gen_assets.mjs` 手工重生成或直接换目录）** — 最强理由：零新概念、零清单格式、零测试矩阵膨胀，V0/V1 资源全留给主线。否定原因：在飞 `feat/art-pack-swap` 已证明最小替换成本极低（736 行、只改 `wb_app`、不改模拟）；没有清单/校验/回退/许可字段，D38/D40 的「快速替换、失败可回退、可并行制作主题」无法兑现，美术返工只能整体重出；AI/许可披露仍散落在文档约定里。
- **把美术包做成 `wb_mod` 数据 overlay（复用 `overlay_hash`/`content_hash` 与 `ModManager`）** — 最强理由：复用现有 Mod 加载器与加载序，不新增概念。否定原因：美术包只影响表现层，进入 `content_hash`/`overlay_hash` 会破坏确定性红线与「不同皮肤的玩家读同一存档/联机」；且 `V1_SCOPE_PLAN.md` §4.2 已 CUT Mod 分发与 Mod 管理页；必须独立 `ArtPackId` 与 `wb_artpack.v1` 域。
- **以探索 `artpack.ron` 为唯一 V0 清单，废弃在飞 `pack.json`** — 最强理由：格式一次到位，避免迁并；探索 schema 覆盖 `kind`/`extends`/`fallbacks`/`license`/`ai`/`budget`/`lock`。否定原因：在飞实现已合入路径且是 V0 可挂靠的最小事实（可选清单 + overlay + 警告/单文件回退），要求 V0 即上完整 schema 违反 D43 冻结与 D42 敏捷可玩；V1 一次迁并即可（`pack.json` 兼容读入带 deprecation 警告）。
- **在 V1 就做设置界面「美术包/主题」下拉 + 运行时原子切换** — 最强理由：玩家不重启即可换肤，完整体验。否定原因：撞上 `V1_SCOPE_PLAN.md` §4.2 的 CUT 面（F-130 热重载三档、UI-SCR-13 Mod 管理）、需要 `WorldArt` 泛化与实体间接层、默认无 bevy 构建无法测切换路径、显存/帧预算未实测；应放 V2 门控。

## Consequences

- **收益**：以最小代价把 D38/D40 的「美术可剥离、快速替换」落成可执行契约；Theme Overlay 让主题/配色/字体/九宫格独立于世界图集并行迭代（服务 V1-P09 美术产能风险 R3）；在飞实现成为 V0 唯一事实，不做两套并列；确定性红线、D46 单一真源与 V1 范围三者同时守住；V2 门控与回填清单清晰，后续子进程不需要重新论证。
- **代价与风险**：V1 收窄后「运行时切换 + 设置页 + 局部覆盖 + 社区包」整体推迟到 V2，玩家侧的「一键换肤」体验在 V1 内只能靠 `--art-pack`/`WB_ART_PACK` 重启切换；`artpack.ron` 迁并（V1）仍有一次性改动面与 deprecation 警告期；纹理预算 low 档余量 <2 MiB，主题/替代包若不预烘或增页会超预算（以实测为准）；`direct_pixel_ratio`/`t0_human_redrawn` 自报无法自动证明，只能靠抽检与发行披露；在飞 `feat/art-pack-swap` 的 `read_asset` 是否拒绝 `..` 路径穿越待核对（已列为 V0 负例）。
- **重访信号**：任何把 `artpack_hash` 写入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash` 或存档/回放校验的提案；出现第二套 `ui_icon_*` 权威或第二套包清单格式长期并存；L2 回退命中 >20% 的包流入发布；替代/AI 包被用于替代 V1-P09 成品线验收；实测 low 档纹理 >16 MiB 或切换丢帧；社区包导入前未完成路径穿越/zip 炸弹测试；Steam 审查或社区投诉涉及 AI/第三方素材许可。
- **止损**：V1b 美术全量排期吃紧时，Art Pack V1 最小版可再降级为「只做 palette remap 加载 + 校验脚本」，演练子集后移 V1.x；在飞 `feat/art-pack-swap` 合入后，未设 `--art-pack`/`WB_ART_PACK` 时须与现状逐字节一致（零行为变化）。

## Verification

- 辩论全文 `synthesis/ideas/I-10-art-pack-swap/debate.md`（≥2500 字，含正方/反方/逐条交锋/裁判结论/回填与验收）已落盘；本笔记为其决策记录，同目录另有探索基线笔记 [`../architecture/2026-12-21-art-pack-swap.md`](../architecture/2026-12-21-art-pack-swap.md)。
- 本笔记通过 `write-notes-like-deepseek` 的 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=synthesis/ideas/I-10-art-pack-swap/notes`）校验。
- 后续可执行验证以 AC-1…AC-5 与探索 ART-PACK-T01…T14 为准：`WB_ART_PACK=tests/fixtures/artpacks/fixture-palette-swap` 截图 diff、还原 diff=0、两包 `world_hash` 逐字节一致、`wb_headless artpack validate` 负例退出码与报告字段。
