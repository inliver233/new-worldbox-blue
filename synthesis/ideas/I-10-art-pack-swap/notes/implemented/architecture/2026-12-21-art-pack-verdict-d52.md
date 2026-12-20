# Agent Note: I-10 Art Pack / Theme Swap 主进程裁决（D52）——adopted_partial：V0 最小替换、V1 Theme Overlay + validate、V2 门控

Status: implemented

## Problem

I-10 探索报告（[exploration.md](../../../exploration.md)，10,764 汉字）建议按 `adopted_B_staged` 推进「Art Pack / Theme Swap」：核心包 `assets/art` + `assets/ui` + `assets/fonts` 不迁移，新增 `artpack.ron` 唯一必需清单、Base/Theme/Overlay 三层、五级回退、V-01…V-16 校验与表现层 `artpack_hash`；V0 做「接口预留 + 校验脚本」，V1 做完整切换（`wb_render::atlas::pack` + `wb_app::artpack` + `WorldArt` 泛化 + 实体帧名间接层 + 设置界面下拉 + 运行时原子切换 + 演练 D-1 进合并门禁，7.5–11 人日 `[估算]`），V2 门控社区包。结构化辩论（[debate.md](../../../debate.md)，13,495 汉字）的裁判建议是收窄为 `adopted_partial`。若主进程不裁决，三处张力会持续悬空：

1. **范围与时点**：V1 已 142 条满载（V1a/V1b 门控，D48 要求 V1 在 V0/M9 关闭后执行），`V1_SCOPE_PLAN.md` §4.2 已把 F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法列为 CUT；探索 V1 的「设置页下拉 + 运行时原子切换 + 失败 toast」正面撞上该 CUT 面，而 V0 尚未可玩（`verify_v0` 0/14/3/1，U40 八步端到端 0/8）。
2. **双轨清单**：在飞分支 `feat/art-pack-swap`（基于 `app-three`，`crates/wb_app/src/art_pack.rs` 765 行、4 个单测）已落地更小的形态——`--art-pack <dir>` > `WB_ART_PACK` > 默认 `assets/`，同构目录 overlay，可选 `pack.json`（`name`/`version`/`license`/`credits`/`art_version`/`overrides`），缺文件/坏文件警告并单文件回退 core；这与探索的 `artpack.ron`（唯一必需、缺失即 Error 拒载）字段与失败语义不同，长期并存即第二套真相。
3. **边界未写死**：`artpack_hash` 与 `world_hash`/`content_hash` 的关系、remap 与 `art.lock.json` 的 `palette_hash` 语义、许可白名单按分发链分级、AI 字段「自报」的诚实性边界、low 档纹理预算余量（core 约 13.75 MiB + UI 图集 0.5 MiB，16 MiB 上限下余量 <2 MiB）都缺少正式口径。

不做裁决的后果：V0/V1 资源被提前占用、仓库出现两套包清单权威、`artpack_hash` 被误带进模拟哈希的风险无人拍板。

## Decision

主进程裁决 **D52（2026-12-21）**：采纳裁判建议，I-10 状态为 **`adopted_partial`（部分采纳）**，为探索 `adopted_B_staged` 的收窄版。裁决全文在 [verdict.md](../../../verdict.md)（`synthesis/ideas/I-10-art-pack-swap/verdict.md`），以下为现在生效的决定：

1. **方向采纳（收窄）**：Art Pack / Theme Swap 的表现层独立包契约——核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`（`id: "core"` 固定），清单 + 校验 + 回退 + 许可/AI 字段，`artpack_hash` 只属表现层。
2. **V0 只做最小替换**：以在飞 `feat/art-pack-swap` 为唯一事实——`--art-pack <dir>` / `WB_ART_PACK` overlay 目录 + 可选 `pack.json`（`version` 缺失记 Warn）；只读校验脚本（`tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`，输出 `artpack_report.json`）；1 个 palette-swap 夹具包（`tests/fixtures/artpacks/`）；「同存档、同 tick 序列在 core 与夹具包下 `world_hash` 逐字节一致」单测。挂 V0 既有资产/字体/CI 任务，不新增 V0 页面、不新增 crate（D43）；V0 **不做** `artpack.ron` 完整 schema / `kind` / `extends`。
3. **V1 只做 Theme Overlay + validate**：`wb_render::atlas::pack`（std-only：清单最小 schema 解析/写出、V-01…V-16 的 V1 子集校验、回退表、`artpack_hash` 输入拼接——不读文件、不依赖 Bevy）+ `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、`ArtPackSet`、加载期 64 项索引→索引确定性 remap、`artpack_report.json`、警告/错误分级、CLI/环境变量切换、进程重启生效）+ `wb_headless artpack validate <dir>`（唯一权威校验器）+ 演练子集（core + palette-swap + slate-theme，只跑 4–8 张基准截图 + diff 报告，**不进 V1-P09 72 截图矩阵**）。定位为 V1b Iter-10 美术全量顺带项，**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**，约 2.5–4 人日 `[估算]`；V1 执行在 V0/M9 关闭后（D48）。V1 **不做**：设置界面下拉、运行时原子切换、`WorldArt` 泛化（`Arc<dyn WorldArt>`）、实体「帧名→索引」间接层、`wb_mod` 加载序集成、`ModManifest` 推荐外观包、模板基础体型回退（L1 只留「缺 16px LOD → 32px 最近邻缩放」与图标 `spec_alias`）。
4. **V2 门控**：运行时原子切换 + 设置页下拉（V2a）；逐帧/文件监听热重载、社区包本地导入/禁用、局部覆盖（`EditImage` 类）、AI 包审查流、探索的 `kind: Overlay`（改名 `ModPack`/`Patch`）与 `wb_mod` 加载序集成（V2b）。门控六条全部满足才启动：① V0/V1 可玩闭环稳定且 V1 发布；② V1 Art Pack 经历 ≥1 次真实替换（内部第二套 base 或 ≥3 套 theme/overlay 并实际用于审校/截图）；③ 架构巡检无 P0/P1 相关未关闭项；④ 路径穿越/zip 炸弹/超大页/坏 PNG/深嵌套 RON 负例测试全过（若支持 zip）；⑤ 有可测需求（内部走查或外部作者反馈记录，不用不可采集遥测）；⑥ 主进程新裁决。V2a 与 V2b 各自独立 go/no-go。
5. **明确驳回**：在线包市场/自动下载/账号评分；包内脚本/代码；美术包改内容定义（物种/规则/物品/群系）；运行时 hue-shift/像素重绘（除既有 `FirstAtlas` 回退，仅允许 64 项索引→索引加载期确定性查表 + 可选 62 色值替换、无浮点）；包签名/PKI 体系；AI Live-Generated（AI 只在离线制作期使用，映射 Steam Pre-Generated 披露）；V1 内做 `wb_mod` 式 Mod 分发与 Mod 管理页。
6. **开放问题落定**（裁判 Q-10-02…Q-10-08，随本裁决生效）：Q-10-02 V1 不做 `WorldArt` 泛化（保留 `&'static` + 重启切换）；Q-10-03 官方 base/theme 优先制作期预烘、加载期 remap 仅限 64 项 `u8→u8` 且计入 `artpack_hash`；Q-10-05 核心包 `id: "core"`；Q-10-06 清单 `ai` 块必填 + UI 徽标、`prompt_digests` 仅摘要；Q-10-07 V1 以 `wb_headless artpack validate` 为唯一权威、Node 脚本只作 V0 过渡/生成工具；Q-10-08 `font.png` 不主动删。Q-10-04 裁定 V1 不做联机，只留红线（联机握手「外观提示」字段随联机立项再议，UI-SCR-20 已 CUT）。

### 三条硬边界

1. **确定性红线——`artpack_hash` 独立域 `wb_artpack.v1`**：`artpack_hash = blake3("wb_artpack.v1" ‖ pack_id ‖ pack_version ‖ sorted(path ‖ sha256))`，复用 `wb_core::blake3`（NFR-24，不新增哈希实现），**永不进入** `world_hash` / `content_hash` / `overlay_hash` / `shape_hash`，不进存档段 / 回放校验 / 联机匹配；`wb_sim` / `wb_world` / `wb_save` 不知道包存在（D44 依赖方向不变）。remap 后不得用原 `palette_hash` 冒充包声明色板，单列 `remap_hash` / `effective_palette_hash`。验收必须含「同一存档、同一 tick 序列在 core 包与替代包下 `world_hash` 逐字节一致」（ART-PACK-T11）。
2. **D46 零迁移 + 一种清单格式**：核心三目录路径、`ui_icon_*` / `art_icon_*` 命名空间、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 **零迁移**；替代包沿用同一语义 ID，不得重命名物种/群系/图标/令牌 ID；`assets/art/manifest.json` 仍是生成器产物（校验器只读）。**V0 只认在飞 `pack.json`；V1 一次迁并为 `artpack.ron` 唯一权威**（`pack.json` 兼容读入带 deprecation 警告，或直接废弃），仓库内不得长期并存两套清单权威；`overlay` 一词专指在飞的文件覆盖语义，探索的 `kind: Overlay` 改名 `ModPack` / `Patch`。
3. **范围与时点边界——V1 不碰 `V1_SCOPE_PLAN.md` §4.2 CUT 面**：V0 不新增页面/crate、不申请 V0 新派（D43）；V1 不新增 V1-P 出口编号、不占 V1a 关键路径、不接 `wb_mod`；F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法维持 CUT；数据/校验/加载在默认 features（无 bevy，D49）下可工作，帧边界切换与设置界面只属 `bevy_view` 且留 V2；替代/AI 包不得替代 V1-P09 成品线验收（V1-P09 只认 core 包渲染结果）。

### 许可 / AI / 回退分级

- **许可按分发链分级**：白名单 CC0 / OGA-BY 3.0、4.0 / CC-BY 4.0 / OFL 1.1；禁 CC-BY-SA / GPL / NC。官方/随游戏发行包违规或声明缺失 = **Error 拒载**；玩家本地自用独立 mod 包 = **Warn + UI 红标**（沿用 25 章 §6.5「独立 mod 包且主进程批准例外」）。校验器是字段闸门，不是法律保证；Lospec 调色板无全站许可（W10-24），须逐盘确认并登记 `SOURCES.csv`。
- **AI 字段必填**：`ai_assisted` / `ai_tools` / `direct_pixel_ratio ≤ 30` / `t0_human_redrawn`（T0 轮廓人工重绘）/ `prompt_digests`（仅摘要）/ `human_edit_note`；明确为「自报 + 抽检」，不引入 Live-Generated。
- **回退与激活分级**：**Error**（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活；**Warn**（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中比例 >20%、缺可选字段）= 可激活 + 诊断 + 报告；L4（占位 + error 诊断）只在 L0–L3 全失败（core 也缺）时发生且禁止静默回退帧 0；core 包与官方发行包禁止任何 L4；包内路径必须为包根内相对路径（禁 `..` / 绝对路径 / 盘符 / 符号链接逃逸）。
- **预算口径**：VRAM 字节预算为主——low 16 / medium 64 / high 128 MiB，取代探索的 `max_pages: 8` 硬计数。

### 回填与验收口径

- **待回填清单**（本裁决只列清单，蓝图正文由后续回填任务改）：`V1_SCOPE_PLAN.md` §4.3 增补 I-10 行（V1b 顺带、不新增 V1-P、V2 六条门控）+ §4.2 注「Art Pack 非 Mod 分发，F-130/F-180/UI-SCR-13/PLY-20 维持 CUT」；`ART_CONTENT_PIPELINE_PLAN.md` §6 增补 6.8「Art Pack 清单/校验/回退」（与 6.1/6.5/6.6/6.7 交叉引用）；`GAME_DEV_REQUIREMENTS.md` §3 新增 ART-41（或 ART-39 注记）+ §6 NFR-07/NFR-30/NFR-40 注记 + §6.2 ARCH 表现层美术包接口；次要：`docs/MODDING_TEMPLATE.md`、`assets/art/README.md`、`assets/ui/README.md`、`docs/ART_PACK.md`（在飞 worktree 未见该文件）、`SHARED_CONTEXT.md`、`workspace/state/ideas.json`、`workspace/state/directives.csv`（D52 行）。
- **验收条目 AC-1…AC-5**（细则见 verdict §四）：AC-1 V0 替换与还原（夹具 pack 可启动；世界区域变化 ≥ 首次实测校准阈值；UI 布局包围盒 diff=0（文本区域除外）；还原后与基线 diff=0；`artpack_report.json` 含 `pack_id`/`source_pack`/`fallback_l2`/`artpack_hash`）；AC-2 确定性与隔离（core 与夹具包下 `world_hash` 逐字节一致、`artpack_hash` 不同且不入任何模拟/存档/回放哈希；`cargo tree -p wb_sim/wb_world/wb_save` 无 artpack 依赖；默认 features 无 bevy 可加载校验）；AC-3 校验器与负例（core 0 error；非法清单/缺 name/缺许可/AI 40%/T0 未重绘/调色板缺色或保留色被改/图集越界/路径穿越 → Error；单文件缺失或损坏、`art_version` 不一致 → Warn + 回退 core + 计数）；AC-4 D46 与单一格式（核心三目录零迁移、命名空间与字体回退链不变、只有一种清单权威）；AC-5 性能与不回归（low ≤16 / medium ≤64 / high ≤128 MiB；core 包 V1-P09 72 矩阵与 `artqa` 0 hard fail 不回归；演练子集不含 V1-P09 基线；`--soak` FPS/step/RSS 不因包层回退；在飞分支缺省未设包时与现状逐字节一致）。

## Alternatives considered

- **全盘采纳探索 `adopted_B_staged`（V1 完整切换：设置页下拉、运行时原子切换、`WorldArt` 泛化、实体间接层、演练 D-1 进合并门禁）** — 最强理由：一次把「稳定寻址 + 统一解析 + 原子切换」做齐，避免 V2 返工，外部先例（Minecraft/Factorio/Content Patcher/Godot Mod Loader）都支持完整包系统。否定原因：V1 已 142 条满载且 §4.2 已 CUT 热重载/Mod 分发/Mod 管理面；`WorldArt` 泛化改动 `raster.rs`/`scene.rs`/`app_shell.rs` 签名且在 D49 下只存在于 `bevy_view` 构建；7.5–11 人日 `[估算]` 在 V0 未可玩时是与 U40 冲突的资源挪用；先做 Theme Overlay + validate 能拿到大部分收益而不碰这些。
- **驳回 I-10、维持现状（只靠 `gen_assets.mjs` 手工重生成或直接换目录）** — 最强理由：零新概念、零清单格式、零测试矩阵膨胀，V0/V1 资源全留给主线。否定原因：在飞 `feat/art-pack-swap` 已证明最小替换成本极低（只改 `wb_app`、不改模拟）；没有清单/校验/回退/许可字段，D38/D40 的「快速替换、失败可回退、可并行制作主题」无法兑现，AI/许可披露仍散落在文档约定里。
- **把美术包做成 `wb_mod` 数据 overlay（复用 `overlay_hash`/`content_hash` 与 `ModManager`）** — 最强理由：复用现有 Mod 加载器与加载序，不新增概念。否定原因：美术包只影响表现层，进入 `content_hash`/`overlay_hash` 会破坏「不同皮肤的玩家读同一存档/联机」；且 §4.2 已 CUT Mod 分发与 Mod 管理页；必须独立 `ArtPackId` 与 `wb_artpack.v1` 域。
- **以探索 `artpack.ron` 为唯一 V0 清单、废弃在飞 `pack.json`** — 最强理由：格式一次到位、避免迁并；探索 schema 覆盖 `kind`/`extends`/`fallbacks`/`license`/`ai`/`budget`/`lock`。否定原因：在飞实现是最小事实（可选清单 + overlay + 警告/单文件回退），V0 即上完整 schema 违反 D43 冻结与 D42 敏捷可玩；V1 一次迁并即可。
- **在 V1 就做设置界面「美术包/主题」下拉 + 运行时原子切换** — 最强理由：玩家不重启即可换肤，体验完整。否定原因：撞 §4.2 CUT 面（F-130、UI-SCR-13），需要 `WorldArt` 泛化与实体间接层，默认无 bevy 构建无法测切换路径，显存/帧预算未实测；放 V2 门控。

## Consequences

- **收益**：以最小代价把 D38/D40 的「美术可剥离、快速替换」落成可执行契约；Theme Overlay 让主题/配色/字体/九宫格独立于世界图集并行迭代（服务 V1-P09 美术产能风险 R3）；在飞实现成为 V0 唯一事实，不做两套并列；确定性红线、D46 单一真源与 V1 范围三者同时守住；V2 门控与回填清单明确，后续子进程无需重新论证。
- **代价与已知上限**：V1 收窄后「运行时切换 + 设置页 + 局部覆盖 + 社区包」整体推迟到 V2，V1 内玩家侧换肤只能靠 `--art-pack`/`WB_ART_PACK` 重启切换；`artpack.ron` 迁并（V1）仍有一次性改动面与 deprecation 警告期；纹理预算 low 档余量 <2 MiB，主题/替代包若不预烘或加页会超预算（以实测为准）；`direct_pixel_ratio`/`t0_human_redrawn` 自报无法自动证明，只能靠抽检与发行披露；在飞 `ArtPack::read_asset` 是否已拒绝 `..` 路径穿越未核对（列为 V0 负例）；`wb_core::blake3` 是否可直接供 `wb_render` 使用待核对（若不可，拼接输入放 `wb_render::atlas::pack`、哈希计算留 `wb_app`/`wb_core`）。
- **重访信号**：任何把 `artpack_hash` 写入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash` 或存档/回放校验的提案；出现第二套 `ui_icon_*` 权威或第二套包清单格式长期并存；L2 回退命中 >20% 的包流入发布；替代/AI 包被用于替代 V1-P09 成品线验收；实测 low 档纹理 >16 MiB 或切换丢帧/超 1 帧；社区包导入前未完成路径穿越/zip 炸弹测试；Steam 审查或社区投诉涉及 AI/第三方素材许可。
- **止损**：若 V1b 美术全量排期吃紧，Art Pack V1 最小版可再降级为「只做 palette remap 加载 + 校验脚本」，演练子集后移 V1.x；在飞 `feat/art-pack-swap` 合入后，未设 `--art-pack`/`WB_ART_PACK` 时须与现状逐字节一致（零行为变化）。

## Verification

- 裁决文件 `synthesis/ideas/I-10-art-pack-swap/verdict.md`（D52，2026-12-21，`adopted_partial`）已落盘；`synthesis/ideas/IDEAS_REGISTRY.md` I-10 行状态为 `adopted_partial`，含 verdict 路径与日期（2026-12-21）。
- 前置记录：[探索基线笔记](2026-12-21-art-pack-swap.md)、[辩论裁判笔记](../process/2026-12-21-art-pack-swap-debate.md)、`exploration.md`、`debate.md` 同目录在位。
- 本笔记通过 `write-notes-like-deepseek` 校验（`AGENT_NOTE_ROOT=synthesis/ideas/I-10-art-pack-swap/notes`）：`verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 均输出 ok。
- 后续可执行验证以 AC-1…AC-5 为准：V0 校验脚本对 core 包 0 error 与负例退出码；`WB_ART_PACK=tests/fixtures/artpacks/fixture-palette-swap` 截图 diff 与还原 diff=0；core 与夹具包下 `world_hash` 逐字节一致；V1 `wb_headless artpack validate <dir>` 报告字段（`pack_id`/`source_pack`/`fallback_l2`/`artpack_hash`）。
