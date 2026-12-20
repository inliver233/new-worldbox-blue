# I-10 裁决 — Art Pack / Theme Swap（可替换美术包与主题系统）

- **裁决编号**：D52
- **裁决日期**：2026-12-21
- **裁决人**：主进程（Master Orchestrator）
- **状态**：`adopted_partial`（部分采纳）
- **输入**：`exploration.md`（10,764 汉字 / 643 行；外部来源 W10-01…W10-27；方向 `adopted_B_staged`：V0 接口预留 + 校验脚本、V1 完整切换、V2 门控社区包）、`debate.md`（13,495 汉字 / 321 行；正方 / 反方 / 裁判；裁判建议 `adopted_partial`）、`notes/implemented/architecture/2026-12-21-art-pack-swap.md`（探索结论基线）、`notes/implemented/process/2026-12-21-art-pack-swap-debate.md`（辩论裁判结论）
- **关联**：在飞分支 `feat/art-pack-swap`（worktree `game-worktrees/art-pack-swap`，基于 `app-three`；`crates/wb_app/src/art_pack.rs` 765 行、4 个单测；`--art-pack <dir>` > `WB_ART_PACK` > 默认 `assets/`；同构目录 overlay、可选 `pack.json`、单文件回退 core）；**D38**（分层/可替换）、D40（真可玩）、D42（敏捷可玩）、D43（V0 冻结）、D44（依赖白名单）、**D46**（单一真源：UI/字体）、D48（V1 范围裁决）、**D49**（`wb_app` 默认 feature 为空、bevy 仅 `bevy_view`）；I-09（门控 / 驳回写法先例）；`synthesis/blueprint/V1_SCOPE_PLAN.md` §4.2/§4.3、`synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md` §6、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §3/§6

## 一、裁决结论（逐项）

| 方向 | 内容 | 裁决 | 阶段 / 时点 | 说明 |
|---|---|---|---|---|
| **方向** | Art Pack / Theme Swap 的表现层独立包契约（核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`，`id: "core"` 固定；清单 + 校验 + 回退 + 许可/AI 字段；`artpack_hash` 只属表现层） | **采纳（收窄版）** | V0 → V2 分阶段 | 探索 `adopted_B_staged` 的收窄版，即裁判建议 `adopted_partial` |
| **V0（最小替换）** | 以在飞 `feat/art-pack-swap` 为唯一事实收敛合入：`--art-pack <dir>` / `WB_ART_PACK` overlay 目录 + 可选 `pack.json`（`name`/`version`/`license`/`credits`/`art_version`/`overrides`）；只读校验脚本（`tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`，输出 `artpack_report.json`）；1 个 palette-swap 夹具包（`tests/fixtures/artpacks/`）；「同存档同 tick 序列 core 与夹具包下 `world_hash` 逐字节一致」单测 | **采纳** | V0，挂 V0 既有资产/字体/CI 任务；不新派 V0 页面/新 crate（D43） | **不做** `artpack.ron` 完整 schema、`kind`、`extends`；不做设置界面、不新增 crate |
| **V1（Theme Overlay + validate）** | `wb_render::atlas::pack`（std-only：清单最小 schema 解析/写出、V-01…V-16 的 V1 子集校验、回退表、`artpack_hash` 输入拼接——不读文件、不依赖 Bevy）+ `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、`ArtPackSet`、加载期 64 项索引→索引 remap 查表、`artpack_report.json`、警告/错误分级、CLI/环境变量切换、进程重启生效）+ `wb_headless artpack validate <dir>`（唯一权威校验器）+ 演练子集（core + palette-swap + slate-theme，只跑 4–8 张基准截图 + diff 报告，**不进 V1-P09 72 截图矩阵**） | **采纳（收窄版）** | V0/M9 关闭后（D48）；V1b Iter-10 美术全量顺带项；**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**；约 2.5–4 人日 `[估算]` | `pack.json` 迁并为 `artpack.ron` 唯一格式（`pack.json` 兼容读入 + deprecation 警告，或直接废弃）。**不做**：设置界面下拉、运行时原子切换、`WorldArt` 泛化（`Arc<dyn WorldArt>`）、实体「帧名→索引」间接层、`wb_mod` 加载序集成、`ModManifest` 推荐外观包 |
| **V2a（运行时切换）** | 运行时原子切换（staging 全量构建 → 帧边界 swap → 旧包延迟释放，失败保留旧包 + 诊断 toast）+ 设置页「美术包 / 主题」下拉 | **延后（V2 门控）** | V2 | 撞 `V1_SCOPE_PLAN` §4.2 CUT 面（F-130 热重载三档、UI-SCR-13 Mod 管理）且需 `WorldArt` 泛化/实体间接层；D49 下仅在 `bevy_view` 构建可测 |
| **V2b（社区包 / 局部覆盖 / 热重载）** | 社区包本地导入/禁用（不联网）、局部覆盖（`EditImage` 类）、AI 包审查流、逐帧/文件监听热重载、探索 `kind: Overlay`（改名 `ModPack`/`Patch`）与 `wb_mod` 加载序集成 | **延后（V2 门控）** | V2 | 六条门控全过才启动；V2a 与 V2b 各自独立 go/no-go |
| **在线市场 / 包内脚本 / 改内容定义** | 在线包市场与自动下载/账号评分；包内脚本/代码；美术包改内容定义（物种/规则/物品/群系）；包签名/PKI 体系；AI Live-Generated | **驳回** | — | 与 I-01「不建 `wb_script`」、I-09「在线/赛季驳回」一致；美术包是纯数据 |

**V2 六条门控（全部满足才启动）**：① V0/V1 可玩闭环稳定且 V1 发布；② V1 Art Pack 经历 ≥1 次真实替换（内部第二套 base 或 ≥3 套 theme/overlay 并实际用于审校/截图）；③ 架构巡检无 P0/P1 相关未关闭项；④ 路径穿越 / zip 炸弹 / 超大页 / 坏 PNG / 深嵌套 RON 负例测试全过（若支持 zip）；⑤ 有可测需求（内部走查或外部作者反馈记录，**不用不可采集遥测**）；⑥ 主进程新裁决。

**一句话裁决**：**`adopted_partial`（部分采纳）**——V0 只做在飞 `--art-pack` 最小替换 + 校验脚本 + 夹具 + 确定性单测；V1 只做 Theme Overlay + `wb_headless artpack validate`（V1b 美术顺带、不新增 V1-P、不占 V1a）；V2 门控社区包 / 运行时热切换 / 热重载 / 局部覆盖；在线市场、包内脚本、`artpack_hash` 入模拟哈希明确驳回。

## 二、三条硬边界

1. **确定性红线——`artpack_hash` 独立域 `wb_artpack.v1`**：`artpack_hash = blake3("wb_artpack.v1" ‖ pack_id ‖ pack_version ‖ sorted(path ‖ sha256))`，复用 `wb_core::blake3`（NFR-24，不新增哈希实现），**只属表现层，永不进入 `world_hash` / `content_hash` / `overlay_hash` / `shape_hash`，不进存档段 / 回放校验 / 联机匹配**；`wb_sim` / `wb_world` / `wb_save` 不知道包存在（D44 依赖方向不变）。验收必须含「同一存档、同一 tick 序列在 core 包与替代包下 `world_hash` 逐字节一致」（ART-PACK-T11）。remap 后不得用原 `palette_hash` 冒充包声明色板（单列 `remap_hash` / `effective_palette_hash`，remap 计入 `artpack_hash`；仅允许 64 项 `u8→u8` 加载期确定性查表 + 可选 62 色值替换、无浮点）。联机握手「外观提示」字段随联机立项再议（UI-SCR-20 已 CUT）。
2. **D46 零迁移 + 一种清单格式**：核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`（`id: "core"` 固定，路径、`ui_icon_*` / `art_icon_*` 命名空间、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 **零迁移**）；替代包沿用同一语义 ID，不得重命名物种/群系/图标/令牌 ID；`assets/art/manifest.json` 仍是生成器产物（校验器只读，不互相替代）。**V0 只认在飞 `pack.json`**（可选；`version` 缺失记 Warn），**V1 一次迁并为 `artpack.ron` 唯一权威**（`pack.json` 兼容读入带 deprecation 警告或直接废弃），仓库内不得长期并存两套清单权威；探索 `kind: Overlay` 改名 `ModPack` / `Patch`，`overlay` 一词专指在飞的文件覆盖语义。
3. **范围与时点边界——V1 不碰 `V1_SCOPE_PLAN.md` §4.2 CUT 面**：V0 不新增页面/crate、不申请 V0 新派（D43），挂在飞 `feat/art-pack-swap` 同批收敛；V1 只做 Theme Overlay + validate，不新增 V1-P 出口编号、不占 V1a 关键路径、V1 执行在 V0/M9 关闭后（D48）；**F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法维持 CUT**，V1 不接 `wb_mod`；数据/校验/加载在默认 features（无 bevy，D49）可工作，帧边界切换 / 设置界面只属 `bevy_view` 且留 V2；社区包 / 运行时切换 / 热重载 / 局部覆盖一律 V2 门控；替代/AI 包不得替代 V1-P09 成品线验收（V1-P09 只认 core 包渲染结果）。

**附：许可 / AI / 回退分级（裁判边界 4/5 并入验收）**
- 许可白名单（CC0 / OGA-BY 3.0、4.0 / CC-BY 4.0 / OFL 1.1；禁 CC-BY-SA / GPL / NC）按分发链分级：官方 / 随游戏发行包 **Error 拒载**；玩家本地自用独立 mod 包 **Warn + UI 红标**（沿用 25 章 §6.5「独立 mod 包且主进程批准例外」）。校验器是字段闸门，不是法律保证；Lospec 调色板无全站许可（W10-24），须逐盘确认并登记 `SOURCES.csv`。
- AI 字段必填：`ai_assisted` / `ai_tools` / `direct_pixel_ratio ≤ 30` / `t0_human_redrawn`（T0 轮廓人工重绘）/ `prompt_digests`（仅摘要）/ `human_edit_note`；明确为「自报 + 抽检」；AI 只在离线制作期使用（映射 Steam Pre-Generated 披露），不引入 Live-Generated。
- 回退与激活分级：**Error**（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活；**Warn**（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中比例 >20%、缺可选字段）= 可激活 + 诊断 + 报告；L4（占位 + error 诊断）只在 L0–L3 全失败（core 也缺）时发生且禁止静默回退帧 0；core 包与官方发行包禁止任何 L4；包内路径必须为包根内相对路径（禁 `..` / 绝对路径 / 盘符 / 符号链接逃逸）。

## 三、回填动作（待回填清单；本 verdict 只列清单，不改蓝图正文）

| 文档 | 回填内容 | 状态 |
|---|---|---|
| `synthesis/blueprint/V1_SCOPE_PLAN.md` | §4.3 增补 **I-10 行**：裁决摘要 `adopted_partial`；V1 内做 = V1b Iter-10 美术顺带项（Theme Overlay + `wb_headless artpack validate` + 演练子集，不新增 V1-P、不占 V1a）；V2/门控项 = 社区包 / 运行时切换 / 热重载 / 局部覆盖；解冻条件 = 六条门控。§4.2 冻结集注「Art Pack 非 Mod 分发：F-130 / F-180 / UI-SCR-13 / PLY-20 维持 CUT，V1 不接 `wb_mod`」。文首时间线/版本号更新 | 待回填 |
| `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md` | §6 增补 **6.8 Art Pack 清单/校验/回退**（与 §6.1 目录约定、§6.5 许可、§6.6 AI 登记、§6.7 版本锁交叉引用）：核心包不迁移；`pack.json` → `artpack.ron` 迁并；V-01…V-16（含 V-17 清单/目录一致性与 `art_version` 对账、V-18 `pack_api`/`schema` 兼容矩阵）与 Error/Warn 分级；五级回退与 L4 条件；VRAM 预算 low 16 / medium 64 / high 128 MiB 取代 `max_pages: 8` 硬计数；`artpack_hash` 域 `wb_artpack.v1`；许可按分发链分级 | 待回填 |
| `GAME_DEV_REQUIREMENTS.md` §3 / §6 | §3 新增 **ART-41**（或 ART-39 注记）：美术包/主题可替换契约（`--art-pack` / `WB_ART_PACK`、Theme Overlay、`artpack validate`、`artpack_hash` 只属表现层、V1b 顺带、V2 门控）；§6.1 NFR-07 注记 Art Pack 适配层口径，NFR-30 注记按分发链分级与 AI 自报 + 抽检，NFR-40 注记美术包非 `wb_mod` 数据 overlay、无包内脚本；§6.2 ARCH 增补「表现层美术包接口：`wb_render::atlas::pack`（std-only）+ `wb_app::artpack`（L4 IO），下层不依赖」；§7.1 状态同步 | 待回填 |
| 次要文档 | `docs/MODDING_TEMPLATE.md`（`assets/` 占位指向 `docs/ART_PACK.md`，V1）；`assets/art/README.md` / `assets/ui/README.md` 增 Art Pack 节；`docs/ART_PACK.md` 补全（在飞 worktree 未见该文件）；`SHARED_CONTEXT.md` 同步一条；`workspace/state/ideas.json` 记 I-10 verdict（`adopted_partial`，2026-12-21）；`workspace/state/directives.csv` 追加 D52 行 | 待回填 |
| 本次已落盘 | `synthesis/ideas/I-10-art-pack-swap/verdict.md`（本文件）；`synthesis/ideas/IDEAS_REGISTRY.md` I-10 行 status=`adopted_partial`；Agent Note `synthesis/ideas/I-10-art-pack-swap/notes/implemented/architecture/2026-12-21-art-pack-verdict-d52.md` | 已完成 |

## 四、验收条目（AC-1…AC-5，供回填 V1_SCOPE_PLAN / GAME_DEV_REQUIREMENTS）

1. **AC-1（V0 替换与还原）**：`--art-pack tests/fixtures/artpacks/fixture-palette-swap`（或 `WB_ART_PACK`）可启动；与基线相比，世界区域截图变化像素比例 ≥ 首次实测校准阈值，UI 布局包围盒 diff = 0（文本区域除外）；取消包重跑与基线 diff = 0（逐字节）；`artpack_report.json` 含 `pack_id` / `source_pack` / `fallback_l2` / `artpack_hash`。
2. **AC-2（确定性与隔离）**：同一存档、同一 tick 序列在 core 包与夹具包下 `world_hash` 逐字节一致，`artpack_hash` 不同且不出现在任何模拟/存档/回放哈希字段/段中；`cargo tree -p wb_sim` / `wb_world` / `wb_save` 不出现任何 artpack 依赖；默认 features（无 bevy，D49）下可加载并校验数据。
3. **AC-3（校验器与负例）**：V0 校验脚本 / V1 `wb_headless artpack validate` 对 core 包 0 error；负例各 ≥1 条被正确分级：非法清单、缺 `name`、缺许可、AI 比例 40%、T0 未重绘、调色板缺色或 P60/outline 被改、图集越界/重叠、路径穿越 `../` → Error（本地自用独立 mod 包许可类按分发链 Warn + 红标）；单文件缺失或损坏、`art_version` 不一致 → Warn + 回退 core + 计数；退出码与报告字段稳定可断言。
4. **AC-4（D46 与单一格式）**：`assets/art`、`assets/ui`、`assets/fonts` 路径零迁移；`ui_icon_*` / `art_icon_*` 命名空间与字体回退链不变；仓库内只有一种包清单权威（V0 `pack.json`，V1 起 `artpack.ron`，`pack.json` 兼容读入带 deprecation 警告）；`manifest.json` 仍由生成器写出且校验器对其只读。
5. **AC-5（性能与不回归）**：low 档纹理 ≤16 MiB、medium ≤64、high ≤128 MiB（NFR-11）；core 包下 V1-P09 72 截图矩阵与 `artqa` 不回归（0 hard fail）；演练子集（4–8 张）不含 V1-P09 基线；`--soak` FPS/step/RSS 不因包层回退（NFR-14）；在飞 `feat/art-pack-swap` 未设 `--art-pack` / `WB_ART_PACK` 时与现状逐字节一致（零行为变化）。

## 五、理由（要点）

1. **方向正确、不碰模拟**：`ArtBank` 认死 `assets/art/atlas/atlas.json` 与 `palette.json`、`theme.ron` 写死相对路径、字体目录是常量，换风格必须改代码/换目录；美术包契约只落在表现层（`wb_render::atlas::pack` std-only + `wb_app::artpack` L4），`world_hash` / `content_hash` 一字不动，是 D38/D40「哪块不好看快速换哪块」的直接落地。
2. **V0 未可玩、V1 已 142 条满载**：探索版 V1 清单（设置页下拉、运行时原子切换、`WorldArt` 泛化、实体间接层、演练 D-1 进合并门禁，7.5–11 人日 `[估算]`）正撞 `V1_SCOPE_PLAN` §4.2 已 CUT 的热重载 / Mod 管理功能面；D48 又要求 V1 在 V0/M9 关闭后执行。收窄为「V0 最小替换 + V1 Theme Overlay/validate（V1b 顺带）」不占关键路径而保留大部分收益。
3. **在飞实现证明最小接缝存在**：`feat/art-pack-swap` 736→765 行、只改 `wb_app`（`art_pack.rs`、`assets.rs`、`lib.rs`、`main.rs`、`ui/font.rs`），没有新 crate、没有碰 `wb_sim` / `wb_world` / `wb_save`。V0 以它为唯一事实，避免「校验脚本绿、运行时红」的双轨。
4. **单一真源与确定性优先**：三套清单（`manifest.json` / `artpack.ron` / `pack.json`）与两套失败语义并存会造第二套真相；`artpack_hash` 若进入 `content_hash` 会破坏「不同皮肤读同一存档」与联机兼容。三条边界把这两类风险写死。
5. **反方意见吸收**：许可合规不能外包给自报字段（改为「字段闸门 + 按分发链分级 + 自报/抽检/发行披露」）；测试矩阵膨胀（改「core 跑 V1-P09 72 矩阵，替代/theme 包只跑 4–8 张子集」）；「≥3 外部作者」不可采集（改为可测的内部使用数据 + 走查反馈）；纹理预算 low 档余量 <2 MiB（以 VRAM 字节预算为主、以实测为准）。

## 六、重访信号与止损

- **重访信号（任一触发主进程复核）**：任何把 `artpack_hash` 写入 `world_hash` / `content_hash` / `overlay_hash` / `shape_hash` 或存档/回放校验的提案；出现第二套 `ui_icon_*` 权威或第二套包清单格式长期并存；L2 回退命中 >20% 的包流入发布；替代/AI 包被用于替代 V1-P09 成品线验收；实测 low 档纹理 >16 MiB 或切换丢帧/超 1 帧；社区包导入前未完成路径穿越 / zip 炸弹测试；Steam 审查或社区投诉涉及 AI/第三方素材许可。
- **止损**：若 V1b 美术全量排期吃紧，Art Pack V1 最小版可再降级为「只做 palette remap 加载 + 校验脚本」，演练子集后移 V1.x；在飞 `feat/art-pack-swap` 合入后若出现回归，以「未设 `--art-pack` / `WB_ART_PACK` 时与现状逐字节一致」为准。

## 七、开放问题（转后续）

- **已由裁判落定、随本裁决生效**：Q-10-02 V1 不做 `WorldArt` 泛化（保留 `&'static` + 重启切换）；Q-10-03 官方 base/theme 优先制作期预烘、加载期 remap 仅限 64 项 `u8→u8`；Q-10-05 核心包 `id: "core"`；Q-10-06 清单 `ai` 块必填 + UI 徽标、`prompt_digests` 仅摘要；Q-10-07 V1 以 `wb_headless artpack validate` 为唯一权威、Node 脚本只作 V0 过渡/生成工具；Q-10-08 `font.png` 不主动删。
- **待后续核对**：`wb_core::blake3` 是否可直接供 `wb_render` 使用（若不可，拼接输入放 `wb_render::atlas::pack`、哈希计算留 `wb_app`/`wb_core`，不新增哈希实现）；在飞 `ArtPack::read_asset` 是否已拒绝 `..` 路径穿越（列为 V0 负例）；V1 迁并 `artpack.ron` 时 `pack.json` 兼容读入期长度。
