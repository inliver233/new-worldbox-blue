# I-10 议题辩论记录：「Art Pack / Theme Swap」——可替换美术包与主题系统（base + theme overlay + overlay、五级回退、V0/V1/V2）

> - 议题：I-10（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-21｜角色：正方（支持采纳，最强论据）/ 反方（质疑与风险，最强论据）/ 中立裁判（逐条交锋与结论建议）
> - 主要依据：`synthesis/ideas/I-10-art-pack-swap/exploration.md`（下称“探索”，10,764 字，27 个外部来源 W10-01…W10-27，方向 `adopted_B_staged`）；同目录 `notes/implemented/architecture/2026-12-21-art-pack-swap.md`（探索结论的 Agent Note 基线）；`synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md` §6（行 416–515：6.1 目录、6.3 预算、6.5 许可、6.6 AI 登记、6.7 版本锁）；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §3（ART-01…ART-40）与 §6（NFR-01…NFR-47 / ARCH）；`synthesis/blueprint/V1_SCOPE_PLAN.md`（V1 142 条；§4.1 十三刀预提交砍单；§4.2 冻结/CUT；§4.3 Ideas 门控；§5.1 R1 范围膨胀风险；D48 裁决）；`workspace/state/directives.csv` D38/D40/D42/D43/D44/D46/D47/D48/D49/D50/D51；`synthesis/ideas/I-09-arena-programming/{debate,verdict}.md`（门控与“不可采遥测”的先例）；实现仓库 `E:/新worldbox项目调查/game` 及在飞 worktree `game-worktrees/art-pack-swap`（`feat/art-pack-swap`，基于 `app-three` 的最小 `--art-pack` 实现，`crates/wb_app/src/art_pack.rs` 736 行、4 个单测，`pack.json` 可选、overlay 语义、警告/单文件回退）。
> - 口径：只使用有来源锚点的论据；推断/归纳/估算/待验证分别标 `[推断]`/`[归纳]`/`[估算]`/`[待验证]`；探索报告里的工期数字均为 `[估算]`，不得当作验收阈值；外部网页以 `web_refs/idea-i10-artpack/SOURCES.md` 的 2026-12-21 快照为准，仅作先例，不拷贝其代码/美术/数值。子进程只写本文件与 Agent Note，不改 `verdict.md`、不改任何代码与状态文件。

---

## 0. 裁判速览

### 0.1 一句话建议裁决

**建议主进程裁决：`adopted_partial`（部分采纳，即探索 `adopted_B_staged` 的收窄版）——采纳「Art Pack / Theme Swap」的契约方向与 V0 最小 `--art-pack` 替换（叠加目录 + 校验脚本 + 夹具/确定性测试），V1 只做 Theme Overlay + `validate` 的最小版本（作为 V1b 美术管线顺带项，不新增 V1-P 出口、不占 V1a 关键路径），V2 门控社区包 / 运行时切换 / 热重载 / 局部覆盖。** 明确驳回：在线包市场与自动下载、包内脚本、`artpack_hash` 进入任何模拟/存档/回放哈希、V1 内做 `wb_mod` 式 Mod 分发与 Mod 管理页（`V1_SCOPE_PLAN.md` §4.2 已把 F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法列为 CUT）、V1 内做设置界面下拉与 `WorldArt` 泛化/实体间接层。

### 0.2 三方立场与最锋利论据

**正方（Pro：值得采纳，探索方向基本成立）**

1. **直接落地 D38/D40，且不改模拟**：D38 要求「模块边界/接口 trait/适配层/内容与表现解耦、方便替换更新」（`directives.csv:39`），D40 要求「做好各层分离，任一局部被审出问题可快速敏捷替换修改」（`:41`）；现状是 `ArtBank` 认死 `assets/art/atlas/atlas.json` 与 `palette.json`（`feat/v0-app-three:crates/wb_app/src/assets.rs:31,809-870`）、`theme.ron` 写死 `ui/atlas_ui.png` 等相对路径（`assets/ui/theme.ron:26-29`）、字体目录为常量 `FONT_ASSETS_DIR = "assets/fonts"`（`wb_app/src/ui/font.rs:385`）。Art Pack 把「换风格/换皮肤 = 改代码/换文件」变成「切换数据包」，且 `world_hash`/`content_hash` 一字不动——这是低风险、高契合度的架构增强，不是玩法膨胀。
2. **V1 美术打磨的加速器**：V1-P09 要 26 生境完整 tileset + 40 T0 物种 + 图标注册表 ≥128 + 72 张截图矩阵 + `artqa` 0 hard fail，`V1_SCOPE_PLAN.md` §5.1 R3 已把「美术产能」列为最高风险之一；主题/调色板 remap 允许「一套图集、多套季节/色盲/阵营配色」零重绘（`wb_render::atlas::PaletteSwap` 既有语义），夹具包 + 截图 diff 能把「换了一套皮肤但世界坐标/布局变了」变成可自动拦截的回归；审查后局部皮肤返工只需出一个 theme overlay，不必等主包全量重出。
3. **成熟先例同构**：Minecraft Resource Pack（`pack.mcmeta` 唯一必需、`assets/<namespace>` 覆盖、`overlays/`、`supported_formats`）、Factorio Mod（`info.json`、依赖深度→内部名排序）、Stardew Content Patcher（`content.json` 的 `Load`/`EditImage`/`EditData` 分层）、RimWorld（统一加载器撞名警告、Versioned Folders）、Godot Mod Loader（`overwrites.gd`、禁用无痕、Profiles）、CDDA Tileset（`fallback` 图集与 expansion）都在解决「稳定寻址 + 统一解析 + 可解释回退」——本项目已有帧名规则 `frame_name`（`wb_render/src/atlas.rs:218`）、`IconRegistry`（`registry.rs:544`）与 `ui_icon_*`/`art_icon_*` 命名空间（D46），缺的只是「包」这一层：清单、版本兼容、校验、回退、许可/AI 披露。
4. **AI 资产与合规可数据化**：25 章已定许可白名单（CC0 / OGA-BY 3.0/4.0 / CC-BY 4.0 / OFL 1.1；禁 CC-BY-SA/GPL/NC）与 AI 登记字段（`ai_assisted`/`ai_tools`/`ai_prompt_digest`/`human_edit_note`，AI 直接像素 ≤30%，T0 轮廓 0%）（`ART_CONTENT_PIPELINE_PLAN.md:492-507`），Steamworks Content Survey 要求披露 Pre-Generated/Live-Generated（W10-27）。把 `license`/`ai` 写成包清单字段并由校验器把关，比散落在文档约定里可执行；AI 工具（PixelLab、Retro Diffusion，W10-25/W10-26）只作离线制作工具，不进运行时依赖。
5. **在飞实现已证明最小接缝存在**：`feat/art-pack-swap` 以 `--art-pack <dir>` > `WB_ART_PACK` > 默认 `assets/` 的优先级、同构目录 overlay（包内只放想替换的文件，其余自动回退 core）、可选 `pack.json`（`name`/`version`/`license`/`credits`/`art_version`/`overrides`）、坏文件单文件回退，736 行 + 4 个单测，只改 `wb_app`（`assets.rs` +166/−86、`main.rs` +6、`lib.rs`、`ui/font.rs` −23）——没有新 crate、没有碰 `wb_sim`/`wb_world`/`wb_save`，说明 V0 最小路径可行。

**反方（Con / 红队：方向可认，但探索版计划在 V0/V1 时点超载且多处口径会造第二套真相）**

1. **范围膨胀撞上 V1 满载**：V1 已是 142 条 + 相关 open 30+ 条（`V1_SCOPE_PLAN.md` R1：「V1 体量 ≈ V0 的 2–3 倍」），P0 67 / P1 62 / P2 13，还有 13 刀预提交砍单；D48 明确「V1 执行一律在 V0/M9 关闭后」且 V1 期间不新派。探索的 V1 清单（`wb_render::atlas::pack` + `wb_app::artpack` + `WorldArt` 泛化 + 实体间接层 + 设置界面下拉 + `wb_headless artpack validate` + CI 闸门 + 演练 D-1 进合并门禁）自估 7.5–11 人日 `[估算]`，相当于在已满的 V1b 里再塞一条中等支线；而 `V1_SCOPE_PLAN.md` §4.2 已把 F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法全部 CUT——探索的「设置界面美术包/主题下拉 + 运行时原子切换 + 失败回滚 toast」正是被 CUT 的功能面。V0 也还没可玩（`verify_v0` 0/14/3/1，U40 八步端到端 0/8，main 上 `wb_app` 仍走 `FirstAtlas`，真实资产未绑定），此时谈完整包系统是「给未开箱的车装配色系统」。
2. **三套清单、两种语义，正在造第二套真相**：仓库已有 `assets/art/manifest.json`（生成器产物，`asset_version`/`counts`/`files.sha256`/`content_species_map`，2,907 帧、7 页，`manifest.json:2`）、探索提出 `artpack.ron`（唯一必需、`kind: Base|Theme|Overlay`、`extends`、`fallbacks`、`budget`、`lock`），在飞实现又用 `pack.json`（可选、`overrides` 列表、overlay 语义、**警告不拒绝**）。三者字段与失败语义不同：探索是「缺失/越界 = Error 不激活」，在飞是「缺 overrides 文件/缺 license/art_version 不一致 = 警告并继续」；探索的 `kind: Overlay`（增量 Mod 包）与在飞文档里的「overlay 语义（单文件覆盖）」同名异义。若不先收敛为一种清单格式与一套 error/warn 分级，V1 必然出现「校验脚本绿、运行时红」或「两个包管理器各说各话」——这恰是 D46 单一真源精神最忌讳的。
3. **许可合规不能外包给一个自报字段**：白名单禁 CC-BY-SA/GPL/NC，但 25 章正文又写「仅独立 mod 包且主进程批准例外」（`ART_CONTENT_PIPELINE_PLAN.md:492-499`）——玩家本地自用包与官方/随游戏分发包适用不同规则；`ai.direct_pixel_ratio ≤30`、`t0_human_redrawn=true` 是清单自报，校验器无法从像素自动证明；Lospec 无全站许可（W10-24）意味着任何「来自 Lospec」的调色板登记都是不可靠的。校验器只能做字段自洽闸门，不能变成法律保证；若把它当「合规已解决」的叙事，反而放过真实的版权/署名风险。
4. **`artpack_hash` 与 remap 的边界比探索写的更细**：哈希不进 `world_hash`/`content_hash` 是红线，但「可进联机握手作外观提示」（探索 Q-10-04）需要联机面存在（UI-SCR-20 已 CUT），现在留字段容易日后被当成必需校验；`remap` 在加载期做（Q-10-03）会与 `art.lock.json` 的 `palette_hash`、`source_hash` 语义打架——同一张图集在不同 remap 下 `palette_hash` 相同但显示不同，截图/回归/调色板闭合校验的「真值」到底以哪个为准没写死；探索 §4.1 的演练步 4 还假设「UI 区域变化 = 0」，但字体栅格化与截图分辨率/平台相关，纯逐像素 diff 的稳定性 `[待验证]`。
5. **测试矩阵与验证成本被低估**：V1-P09 已有 72 张截图矩阵 + `artqa` + 独立美术审校 + `verify_v1` 全量；若「每包 × 每截图」，2 个替代包就是 144 张，且跨机容差（MAD ≤2/255、差异像素 ≤0.5%）下主题/字体变化会大面积越界，需要为「非 core 包」另立阈值与基线；探索只给了 fixture 包（palette-swap / slate-theme）与 D-1 七步，未给「包矩阵」的裁剪规则，其 V1 清单里的「替换演练 D-1 进合并门禁」会直接加长每个合并的验证链。
6. **运行时热切换是真实复杂度，不是改个指针**：`ArtBank` 把 7 页 PNG 合并为单一 `AtlasData`（帧矩形按页纵向偏移），Bevy 侧对应 `TextureAtlasLayout` 与所有实体的 `TextureAtlas` 索引；切换要重建图集/纹理/注册表并刷新实体索引，或引入实体侧「帧名→索引」间接层——后者的改动面是 `raster.rs`/`scene.rs`/`app_shell.rs` 的 `&FirstAtlas` 签名，D49 下还只在 `bevy_view` feature 中存在、默认构建无法测 UI 切换路径；在飞实现用「启动时 `--art-pack`」绕过了全部这些问题。探索自己也只承诺「帧边界原子切换 + 失败回滚」，不承诺逐帧热重载（W10-13/W10-15），那就更应把它放进 V2 门控而不是 V1 关键路径。
7. **社区包审核在单机离线项目里没有解**：没有服务器、没有审核团队、没有遥测；探索的 V2 门控第 5 条「≥3 个外部作者要局部覆盖或 ≥1 个 AI 辅助包要发行」在项目尚无 Workshop/Mod 社区前不可测（I-09 辩论已暴露同类问题：不可采集的指标不能做立项门）。能做的只有「本地目录 + 默认不启用 + 全量校验 + 路径穿越/zip 炸弹测试 + 来源徽标」，这不是「社区包系统」，只是「本地包导入工具」；把它包装成社区扩展会重演 I-09 曾警惕的「演示性大拼接」。
8. **性能/内存/体积没有实测**：low 档总纹理预算 ≤16 MiB（`ART_CONTENT_PIPELINE_PLAN.md` §6.3；NFR-11），而现有 core 世界图集 7 页粗算已 ≈13.75 MiB `[估算：terrain 1024²=4 + creatures 1024×2048=8 + icons 512²=1 + fx 256×512=0.5 + decor/icons16/font ≈0.25]`，加 UI 图集 1024×128=0.5 MiB 合计 ≈14.25 MiB，余量不足 1.75 MiB；探索的 `max_pages: 8` 对 core 的 7 页只余 1 页，替代 base 包若加页/加帧立刻超预算；「7 页 PNG 纯 Rust 解码数十 ms」「切换不丢帧」全是 `[估算]/[推断]`，`--soak` FPS P95、RSS ≤512 MiB 是硬门槛，没有实测不能写进 V1 验收。

**中立裁判（最锋利的一句）**

> 两方不在同一个问题上交锋：正方证明了「美术包契约在架构上可行、不碰模拟、方向正确」（**能力与方向问题**），反方证明了「探索版 V0/V1 清单在 V0 未可玩、V1 已满载的时点上是范围膨胀，且与在飞最小实现存在双轨风险」（**时机、边界与单一真源问题**）。所以结论既不是全盘采纳也不是驳回，而是**「采纳方向、收窄 V1、把运行时与社区整体推到 V2 门控」**：V0 只认在飞 `--art-pack` 最小替换 + 校验脚本；V1 只补 Theme Overlay + `validate` 的最小版本；V2 再谈切换 UI、热重载与社区包。

**最锋利的正方论据（一行）**：不改 `wb_sim`/`wb_world`/`wb_save`、不碰 `world_hash`，只把「美术根路径 + 清单 + 校验」收成一层数据契约，就能把 D38/D40 的「哪块不好看快速换哪块」和 V1 美术并行迭代从口号变成可执行、可回滚的工程能力。

**最锋利的反方论据（一行）**：V1 已 142 条满载、V0 尚未可玩，而探索的 V1 清单（运行时切换 + `WorldArt` 泛化 + 设置页 + 演练门禁）正面撞上 `V1_SCOPE_PLAN` 已 CUT 的热重载/Mod 管理功能面，还要再造一套与在飞 `pack.json` 不同语义的 `artpack.ron` 清单——先收敛格式、把 V1 缩到 theme overlay + validate，否则就是负债而非资产。

### 0.3 核心判断速览（供主进程裁决）

| # | 判断 | 建议 |
|---:|---|---|
| 1 | 方向是否采纳 | **采纳（部分）**：Art Pack / Theme 契约方向 + V0 最小 `--art-pack`（叠加目录）+ 校验脚本 + 夹具/确定性测试 |
| 2 | V0 做什么 | **只做**：`--art-pack`/`WB_ART_PACK` 最小替换（在飞 `art_pack.rs` 收敛合入）+ 只读校验脚本 + 1 个 palette-swap 夹具 + `world_hash` 一致单测；**不做** 核心 `artpack.ron` 完整 schema、不做新页面/新 crate、不占 V0 新派（挂现有资产任务） |
| 3 | V1 做什么 | **只做 Theme Overlay + validate**：`wb_render::atlas::pack`（清单解析/校验/回退表/哈希输入，std-only）+ `wb_app::artpack`（发现/加载/调色板 remap/报告）+ `wb_headless artpack validate` + 演练子集（4–8 张截图）；作为 V1b Iter-10 美术全量顺带项，**不新增 V1-P 编号、不占 V1a 关键路径**；不做设置下拉、运行时原子切换、`WorldArt` 泛化、实体间接层、`wb_mod` 加载序集成 |
| 4 | V2 门控什么 | 社区包本地导入/禁用、运行时切换 UI + 实体间接层、逐帧/文件监听热重载、局部覆盖（`EditImage` 类）、AI 包审查流；继承探索 5 条门控但把「≥3 外部作者」改为可测的内部使用数据 + 走查反馈 |
| 5 | 单一真源（D46） | 核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`（零迁移）；仓库内只允许**一套**包清单格式：V0 先认在飞 `pack.json`，V1 迁并为 `artpack.ron`（`pack.json` 作为其最小子集或直接废弃），`manifest.json` 仍是生成器产物；`ui_icon_*`/`art_icon_*` 命名空间与字体回退链不变 |
| 6 | 确定性 | `artpack_hash` 独立域 `wb_artpack.v1`，只属表现层，**永不进入** `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`；不进存档/回放校验；联机仅提示字段（V1 不做联机） |
| 7 | 许可/AI | 白名单与 AI 字段沿用 25 章 §6.5/§6.6 并写成清单字段 + 校验闸门（V-13/V-14 需修改后采纳）；明确「本地自用包 Warn/标红，官方/随包分发 Error」；AI 仅离线制作，映射 Steam Pre-Generated；校验器是字段闸门不是法律保证 |
| 8 | 回退与激活语义 | 沿用五级回退但**分级**：安全/清单/许可/图集非法 = Error 拒绝激活；单文件缺失/损坏 = 回退 core + 计数（在飞语义）；L4 占位 + error 诊断但不崩；禁止静默回退帧 0 |
| 9 | 不做 | 在线包市场/自动下载/账号评分、包内脚本/代码、美术包改内容定义（物种/规则/物品/群系）、运行时 hue-shift/像素重绘（仅 64 项索引→索引加载期查表）、`artpack_hash` 入任何模拟哈希、V1 内做 `WorldArt` 泛化与运行时切换、V1 内接 `wb_mod`/Mod 管理页 |

### 0.4 探索报告需收紧的五处口径

1. **V1 清单与 `V1_SCOPE_PLAN` §4.2 CUT 冲突**：探索 V1 的「设置界面下拉 + 运行时切换 + 失败 toast」属于已 CUT 的 F-130/UI-SCR-13 功能面 → 移到 V2 门控；V1 只保留「重启/CLI 切换」+ Theme Overlay + `validate`。
2. **`artpack.ron` 与在飞 `pack.json` 双轨**：探索把 `artpack.ron` 当「唯一必需清单」，在飞实现把 `pack.json` 当「可选清单」、overlay 语义、警告继续；裁决要求 V0 以在飞实现为唯一事实，V1 一次迁并，不得两套并行权威。
3. **`kind: Overlay` 与「overlay 语义」同名异义**：建议把探索的增量 Mod 资产包改称 `kind: ModPack`（或 `Patch`），`overlay` 一词专指在飞的文件覆盖语义。
4. **失败语义一刀切**：探索 V-16「任何 L4 命中使包不可激活」、V-13「许可不符 Error 拒载」与在飞「警告并继续/单文件回退」不一致 → 按 Error（安全/清单/许可声明缺失/图集非法）与 Warn（单文件缺失/损坏回退 core、art_version 不一致、L2 比例超阈）分级。
5. **V1 工时与门禁成本**：探索 V1 7.5–11 人日含 `WorldArt` 泛化与设置页；收窄后 V1 约 2.5–4 人日 `[估算]`（`atlas::pack` 1.5–2 + `wb_app::artpack` theme/remap/报告 0.5–1 + `wb_headless artpack validate` 0.5 + 演练子集 0.5）；「每包 × 每截图」改为「core 包跑 V1-P09 72 矩阵，替代/theme 包只跑 4–8 张基准子集 + diff 报告」。

---

## 1. 正方论证（最强论据）

### 1.1 对 D38/D40：美术资产可剥离、可快速切换

- D38（U38）要求「模块边界/接口 trait/适配层/内容与表现解耦、方便替换更新」，D40（U40）要求「做好各层分离，任一局部被审出问题可快速敏捷替换修改」（`directives.csv:39,41`）。NFR-07「可替换性」列出渲染后端、音频后端、存储 I/O、Mod 加载等适配层（`GAME_DEV_REQUIREMENTS.md` §6.1），但美术资产目前是**路径硬编码**：`ArtBank` 以 `assets/art` 为根（`assets.rs:31,809-870`），`theme.ron` 的 `assets` 是固定相对路径（`theme.ron:26-29`），字体目录是常量 `FONT_ASSETS_DIR`（`ui/font.rs:385`）。这使「换一套像素风格」的操作成本等于改代码/手工替换文件/重编译，既不可并行制作，也因失败后无回退而风险很高。
- 美术包把「包根」作为参数：`feat/v0-app-three` 的 `ArtBank::load(root)` 已经以 root 为参数，`find_art_dir()` 已支持 `WB_ART_DIR` 环境变量（`assets.rs:809-848`），`font.rs` 已有 `WB_FONT_DIR`（`:393`）——Art Pack 只是把这三个既有接缝统一为「包」这一层概念，并补上清单与校验。**没有新系统、没有新模拟概念、没有新 crate 必要**，是 D38/D40 最便宜的一次兑现。
- 与 D46 不冲突：核心包就是现有 `assets/art` + `assets/ui` + `assets/fonts`，单一真源路径不迁移（`assets/ui/atlas_ui.*` 仍是 UI 唯一权威，`art_icon_*`/`ui_icon_*` 命名空间不变，字体回退链 Fusion Pixel → Noto 子集 → bitmap8 不变，`manifest.json:4635-4640`）。替代包沿用同一接口与命名空间，查找代码不按包分支。

### 1.2 对 V1 美术打磨迭代速度

- `V1_SCOPE_PLAN.md` V1-P09 要求「26 生境完整 tileset + 过渡、40 T0 物种 + 建筑/地貌精灵与动画、图标注册表派生 ≥128、UI 主题一致、单 pass 光照 + 法线、四时段 + 季节、13 天气视觉、PF-01…24 子集、artqa 0 hard fail、独立美术审校 PASS、72 张截图矩阵主体通过容差」；§5.1 R3 把「美术/音频产能与观感不达标」列为高概率/中影响风险，并给出 `artqa-real-assets-r1` 的证据（84 项 PASS 49/FAIL 17、成熟游戏感 6.5）。在这种产能压力下，任何能让「主题/配色/图标/字体」独立于「世界图集主体」并行迭代、且不破坏主线的机制都有直接收益：
  - **Theme Overlay 正交**：探索 §3.1 把主题（调色板 remap、9 令牌、九宫格、字体链）从 base 包里独立出来，一套 base + 多套 theme 可并行制作、独立验收；「换 UI 皮肤但保留世界像素」「换世界配色但保留 UI」都能做到（探索事实：`theme.ron` 已是事实上的主题文件，9 令牌 + 玻璃渐变 + 字体句柄 + 图集路径 + `ui_budget`，`assets/ui/theme.ron:4-36`；`F-167`/`ART-39` 已把 9 令牌主题列为 V0/M9 范围）。
  - **零重绘换色**：`wb_render::atlas::PaletteSwap` 已有「只作用于调色板索引」的语义，`wb_render/src/atlas.rs:21-22` 规定 ramp 预生成、不做运行时 hue-shift；加载期 64 项 `u8→u8` 查表 remap 是确定性的、可复现的，能覆盖季节/昼夜/色盲/阵营配色等 V1 需求（V1-P08 无障碍「色盲模式」、V1-P09 四时段 + 季节）。
  - **可用 diff 做回归**：夹具包（palette-swap / slate-theme）+ 截图 diff 让「美术改动有没有改到不该改的层」（世界 vs UI）可自动检查；探索 §4.1 D-1 的七步（基线 → 夹具 → 激活 → diff → 换主题 → 坏包回滚 → 还原 diff=0）正是 V1 美术回归需要的闸门形态。

### 1.3 社区 / 主题扩展

- 外部成熟做法证明「纯数据包 + 显式格式版本 + 命名空间隔离 + 可解释回退」是长寿命美术生态的公共骨架：Minecraft `pack.mcmeta` 是唯一必需文件、`assets/<namespace>` 覆盖 `minecraft` 命名空间、默认包内置不可取消（W10-01）；`pack_format`→`min_format`/`max_format` + `supported_formats`，不匹配标 `incompatible` 而非崩溃（W10-02）；Factorio `info.json` 唯一必需 + 依赖表达式，加载顺序「依赖链深度短的前，同深度按内部名自然排序」（W10-03/W10-04）；Stardew Content Patcher 用 `content.json` 的 `"Format": "2.9.0"` 并以 `Load`/`EditImage`/`EditData` 区分整资产、局部图像、数据补丁（W10-05）；RimWorld 警告「所有 mod 纹理进同一加载器，强烈建议加前缀或独立目录避免碰撞」（W10-08）；Godot Mod Loader 提供 `overwrites.gd`、禁用 mod 不留痕迹、Mod Profiles（W10-10…W10-12）；CDDA Tileset 显式 `fallback` 图集与 mod expansion 图集（W10-21）；Terraria 无 `pack.json` 不被识别（W10-07）。
- 本项目已有稳定寻址的地基：帧名 `<species>_<anim>_<dir>_<NN>`（`atlas.rs:218`）、图标 ID 与 `IconRegistry`（`registry.rs:544`）、命名空间隔离（D46）。社区/主题扩展不需要现在就做社区包系统，但**把清单格式和版本号在 V0/V1 定清楚**，以后 V2 门控通过时才有可扩展的锚点；否则将来接社区包时仍要回头改核心读取路径。

### 1.4 AI 资产替换与许可合规

- 25 章 §6.6 已规定 AI 登记字段（`ai_assisted`、`ai_tools`、`ai_prompt_digest`、`ai_date`、`human_edit_note`、`human_redrawn`；红线：总 AI 直接输出像素占比 ≤30%，T0 关键轮廓 AI 直接像素 0%，发行按 Steam 内容调查表申报）（`ART_CONTENT_PIPELINE_PLAN.md:500-507`）；§6.5 规定许可白名单与五步核查法（留证、读许可字段、过白名单、登记 `SOURCES.csv`/`CREDITS.csv`、CI 验证）（`:492-499`）。Steamworks Content Survey 要求开发者披露 Pre-Generated（随游戏发行、开发期工具生成）与 Live-Generated（运行中生成）并承诺不含侵权内容（W10-27）；Retro Diffusion FAQ 自述「You own your outputs」可商用（W10-26），但工具条款不等于素材不侵权。
- 把这些字段收进包清单（`license`/`ai` 块）并让校验器在激活前检查，使「AI 辅助包」有了统一接入点：校验器检查字段自洽（`assisted=false` 时 `tools` 为空、`direct_pixel_ratio=0`；`assisted=true` 时 `tools` 非空、比例 ≤30、T0 重绘标记为真），从而让「AI 资产替换」可被登记、可被玩家识别、可被发行披露；AI 工具只在离线制作期使用，不引入运行时 AI 生成（Live-Generated 不做），符合 NFR-41 默认离线可玩。

### 1.5 审查后局部重写

- D40 的原话是「任一局部被审出问题可快速敏捷替换修改」。美术审校/走查中常见问题有固定形态：某类图标对比度不达标（ART-39 的对比度 ≥3:1/4.5:1）、某主题的九宫格切片拉伸、某字体缺字形或观感不对、某生境配色偏暗。Art Pack 让这些返工以「主题 overlay」或「小 overlay 目录」交付，不必重出整套 7 页世界图集、不必动 `wb_render`/`wb_app` 代码；在飞实现的「包内只放想替换的文件，其余自动回退 core」已经验证了这种局部返工路径（例如只覆盖 `art/atlas/icons16.png` 或 `ui/theme.ron`），且失败时单文件回退、不会整包崩。
- 同时，「可重写」不等于「可以跳过审校」：fixture 包、替代包都不能充当 V1-P09 的成品线（反方要点），但把返工变成「换包 + 截图 diff + 还原」可以把每次返工的验证成本降到可控。

---

## 2. 反方论证（质疑与风险，最强论据）

### 2.1 范围膨胀：V1 142 条已满，且 CUT 面已被占

- `V1_SCOPE_PLAN.md` 开宗明义：`MVP_SCOPE_TRIAGE.md` 372 条分级为 MVP-V0 174 / **V1 142** / V2 32 / CUT 24；V1 142 条归 8 Epic（E1 43 / E2 15 / E3 52 / E4 3 / E5 13 / E6 5 / E7 9 / E8 2），P0 67 / P1 62 / P2 13；§5.1 R1 把「范围膨胀/广度先行」列为高/高风险，证据是「V1 体量 ≈ V0 的 2–3 倍（142 条 + 相关 open 30+ 条）」，缓解第一条就是 V1a/V1b 分组门控（V1a 过 V1-P01 前不启 V1b 内容批量）与 13 刀预提交砍单表。D48 又明确「V1 执行一律在 V0/M9 关闭后」「V0 期间不新派 V1 任务」。
- `V1_SCOPE_PLAN.md` §4.2「冻结集（24 条 CUT）」里明确写着：**F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法 → CUT；`wb_mod` 内核保留不扩展；V1 只做 NFR-40 安全沙箱检查**。探索的 V1 清单包含：设置界面「美术包/主题」下拉（只列已校验本地包）、运行时原子切换与失败回滚 toast、`ModManifest` 可选推荐外观包、替换演练 D-1 进合并门禁、`wb_render::atlas::pack` + `wb_app::artpack` + `WorldArt` 泛化 + 实体间接层 + CI 许可/AI 闸门，自估 7.5–11 人日 `[估算]`。其中「运行时切换 UI」与「Mod 推荐外观包」直接落在 CUT 面，`WorldArt` 泛化会改动 `raster.rs`/`scene.rs`/`app_shell.rs` 的 `&FirstAtlas` 签名（探索 §3.9），属于典型的「中途改渲染接口」高回归风险项。
- V0 现状：D48 记录 `verify_v0` 最保守实测「V0-P01…P18 已满足 0 / 部分 14 / 未满足 3 / 未运行 1，U40 八步闭环端到端 0/8，overall=FAIL」；GAME_DEV_REQUIREMENTS §7.1 记录 UI 14/0/17、ART 18/0/22、PLY 8/1/21，`wb_app` 仍用程序化图集（真实资产未绑定，v0-10b/app-three 未合）。在 V0 闭环未走通时，把验证/审校/合并带宽投到 Art Pack 的包协议、设置页、热切换上，与 U40「真可玩、不是技术 demo 拼接」的优先级冲突。
- KDS：探索自己的 V0 清单（`assets/artpack.ron` 核心清单 + `WB_ART_PACK`/相对包根 + 只读校验脚本 + 两个夹具包 + 演练雏形 + `world_hash` 一致单测，1.5–2 人日 `[估算]`）虽「可挂既有任务」，但在飞 `feat/art-pack-swap` 已用另一套更小的形态实现同一目标（见 2.2）；如果两套都落地，V0 就多出一份维护面。

### 2.2 与 D46 单一真源 / 许可合规的冲突

- **D46 的核心是「唯一权威」**：UI 图标/九宫格/光标/令牌以 `assets/ui/atlas_ui.*` 为唯一权威，`assets/art` icons 仅世界/物种/物品并加 `art_` 前缀，字体以 `assets/fonts/` 为唯一真源、art 位图字体 deprecated（`directives.csv:47`）。Art Pack 本身与 D46 兼容，但**当前存在三种「清单真源」**：
  1. `assets/art/manifest.json`（现有，生成器产物：`asset_version: "art-v0.2.0-a1x"`、`counts`、`files.sha256`、`content_species_map`、`regenerate` 提示，`manifest.json:2,4653`）；
  2. 探索的 `artpack.ron`（包清单：`schema`/`pack_api`/`id`/`version`/`kind`/`extends`/`priority`/`palette`/`world_atlas`/`theme`/`fonts`/`fallbacks`/`license`/`ai`/`budget`/`lock`）；
  3. 在飞 `feat/art-pack-swap` 的 `pack.json`（可选：`name`/`version`/`license`/`credits`/`art_version`/`overrides`，`crates/wb_app/src/art_pack.rs:80-113`）。
  三者不是「一个是生成物、一个是清单」那么简单：在飞实现**读取 core 资产时不经过任何清单**（`ArtBank::load(root)` 仍读 `atlas/atlas.json` + `palette.json`），包清单 `pack.json` 只是可选的校验/声明；探索则要求 core 包也有 `artpack.ron` 且运行时按清单寻址。两套路径并存会出现「清单改了但运行时没读」「校验脚本读 ron、运行时读 json」的漂移——这正是 D46 要防的第二套真相。
- **许可冲突面**：25 章白名单默认禁 CC-BY-SA 3.0/4.0、GPL 2.0/3.0（括号注「仅独立 mod 包且主进程批准例外」）、CC-BY-NC、无许可/自定义不清（`ART_CONTENT_PIPELINE_PLAN.md:492`）。探索的 V-13 把「每个外部素材有 `source_id` 且许可 ∈ 白名单；禁 CC-BY-SA/GPL/NC」一律作 Error 拒载，这会把「玩家自己本地做/用的独立 mod 包」与「随游戏分发/官方包」混为一谈；反过来，如果允许 Warn 继续，又可能让不合规的包进入官方发行或产生误导。正确做法必须按「分发链」分级，而不是一个布尔 Error。
- **AI 披露不可验证**：`direct_pixel_ratio`、`t0_human_redrawn`、`prompt_digests` 由包作者自填；校验器只能检查「有没有填、数值是否自洽」，无法证明真实比例；`prompt_digests` 存摘要本是 25 章要求（不存全文），但「摘要不可逆」对审核者的实际帮助有限。把 `ai` 块当成合规闸门要写清「自报 + 抽检 + 发行披露」三件事，不能宣称自动合规。
- **AI 包对 V1-P09 的旁路风险**：如果替代包能被 72 截图/美术审校「接住」，可能出现用 AI 包/替代主题绕过主线成品线验收的诱惑；必须写死「V1-P09 只认 core 包渲染结果；替代/theme 包只做附加验收，不替代主线美术审校」。

### 2.3 `artpack_hash` 与确定性/存档/回放的边界

- 确定性红线本身好写：`wb_mod/src/hash.rs:27-33` 已有 `wb_mod.overlay.v1`/`content.v1`/`shape.v1`/`mod.v1` 四个域，`world_hash`/`StateHash` 节奏固定（NFR-20 DetL1；M-08-2），美术包只是像素，**不得**成为任何模拟哈希输入。探索提出的 `artpack_hash = blake3("wb_artpack.v1" || pack_id || pack_version || sorted(path || sha256))` 也明确仅表现层（红线 R-1、ART-PACK-T11）。
- 但边界细节有四处没写死：
  1. **截图/回放元数据**：探索说可写进截图/回放元数据与联机握手「作外观提示」。截图基线（V1-P09 跨机 MAD ≤2/255）与回放（`ReplayHeader` 概念、I-06）如果附带美术包 hash，跨玩家/跨包重放是否要求「同包才看同一回放」？应写明：回放重放只保证模拟一致，画面按当前激活包渲染；`artpack_hash` 仅作元数据标注，不参与「是否可播放」判定。
  2. **联机握手**：V1 不做联机（UI-SCR-20 CUT），现在留「外观提示」字段只会让后续子进程以为它已是契约；应推迟到联机立项时再议，或明确标注 `[预留·未启用]`。
  3. **remap 与 `art.lock.json`**：`art.lock.json` 有每帧 `palette_hash`、`source_hash`（25 章 §6.7，`ART_CONTENT_PIPELINE_PLAN.md:508-515`）。探索 Q-10-03 提议加载期 `remap: [u8; 64]`（索引→索引）做一次确定性查表并计入 `artpack_hash`——那 `palette_hash` 是原图集色板 hash 还是 remap 后色板 hash？校验 V-08 要求「世界层不透明像素 100% 落在该包声明的 64 色内」，remap 后是否仍以原图集 `palette.json` 计数？不写清会造成「core 的 lock 校验通过、theme 下色板闭合误报」。
  4. **哈希算法来源**：探索 §3.9 自己标了 `[待验证：crates/wb_core 是否导出 blake3 给 wb_render]`；NFR-24 已规定 `wb_core::blake3` 为唯一实现（`GAME_DEV_REQUIREMENTS.md` §6.1），`artpack_hash` 必须走同一实现与域分隔，不得另起一套。
- 另外，探索 §3.5 说世界层不透明像素要 100% 落在 64 色内，但校验成本高（解码所有 PNG、逐像素扫描）；V0 在校验脚本里做全量像素扫描会明显拖慢提交级检查（`make art-check` 每次提交，25 章 §7.1）。实际应分层：提交级只校验 `palette.json` 与 `art.lock.json` 的 `palette_hash` 对账，像素级扫描放到 `make art`/`wb_headless artpack validate --full`（V1）。

### 2.4 测试矩阵膨胀（每包 × 每截图）

- V1-P09 已要求 72 张截图矩阵主体通过容差（同机逐像素；跨机 MAD ≤2/255、差异像素 ≤0.5%）+ `artqa` 0 hard fail + 独立美术审校；V1-P11 还要四场景 × 四产物（trace/events/metrics/截图）+ 双跑 `world_hash` 一致；V1-P12 要 `--soak 600`、FPS P95 ≥60、step P95 ≤4 ms/P99 ≤8 ms、RSS ≤512 MiB；V1-P14 还要「12 端口替换演练」与可复现构建。`verify_v1` 已是多阶段重门禁，D26 质量红线不许降。
- 探索的「每包×每截图」没有裁剪规则：core + palette-swap + slate-theme 三套包若都跑 72 矩阵就是 216 张基线，每次美术改动都要维护三套基线；主题/字体会改变 UI 区域像素，跨机容差（≤0.5% 差异像素）对字体渲染几乎不可用。更合理的做法：**V1-P09 只对 core 包负责**；替代/theme 包只跑 4–8 张固定基准（主菜单、HUD、世界 z1、编年史、存档页、观察器）与探索 D-1 的 diff 报告，阈值按首次实测校准，不进 V1-P09 矩阵。
- 演练 D-1 七步里「还原后与基线 diff = 0（逐字节相等）」在无 Bevy 的默认构建、纯 Rust 截图路径下可行（在飞 `feat/art-pack-swap` 已有 `v0_10_*`/`v0_12_*` 截图与 metrics），但「UI 区域变化 = 0」的假设要改为「布局包围盒 diff = 0 + 文本区域除外」`[推断]`，探索 §4.1 也承认这一点，需要写进验收口径。

### 2.5 运行时热重载复杂度

- 探索 §3.8 区分「开发期替换（dev）」与「运行时替换（runtime）」：dev 用 `WB_ART_PACK`/`--art-pack` 重启；runtime 在设置界面下拉/控制台做 staging 构建 → 帧边界 swap → 旧 `Arc` 延迟释放。其 Bevy 侧要点 `[推断]` 承认：`ArtBank` 把 7 页合并为单一 `AtlasData`，切换 = 重建 `AtlasData` + `TextureAtlasLayout` + 重新计算实体 `Sprite`/`TextureAtlas` 索引（或持有一个「帧名→当前索引」间接层）；UI 侧 `Theme`/`UiSlices`/`IconRegistry`/字体句柄都是资源，需要整体替换并让 `UiScale`/`ui_budget` 重新生效。
- 这个「间接层」会改变渲染热路径的数据结构（实体只存稳定帧名/`AssetId`，切换时刷新映射表与纹理句柄），与 V1 性能红线（UI ≤1 ms/帧、渲染 60 FPS、零分配 `GATE-07`）叠加评估；`wb_app` 默认 feature 为空（D49），运行时切换只在 `bevy_view` 构建可用，默认构建无法测试切换路径，测试矩阵要分两套。Bevy 官方 `AssetPlugin.watch_for_changes_override`（W10-13）与热重载示例（W10-15）是引擎级能力，探索自己已结论「不做 Update 里逐帧检测文件变化并热替换」；既然热重载不做，剩下的「运行时原子切换」本质是「进程内重载一次包」，收益是玩家不重启就能换肤，成本是渲染接口改造 + 双构建测试 + 回滚验证——优先度明显低于 V1 的主线门禁，应放 V2。

### 2.6 社区包审核成本与信任

- 单机离线、无服务器、无账号、无遥测（NFR-41 默认离线可玩、无静默联网；T-20 调试面不入发布面），意味着没有「审核者」这个角色。能做的只有：本地目录/导入包默认不启用、全量校验、路径安全（包内相对路径禁 `..`/绝对路径/符号链接逃逸；V2 若支持 zip 还要 zip 炸弹/超大页/坏 PNG 测试）、来源徽标、UI 免责声明。探索 §6.4 的 V2 门控第 5 条「有真实需求（≥3 个外部作者要局部覆盖或 ≥1 个 AI 辅助包要发行）」在目前没有 Workshop/社区平台的情况下不可采集——I-09 辩论已把「不可采集遥测当门」列为教训（I-09 debate 辩题 13：止损采用「阶段评审 + 可测的技术 kill criteria」，不以不可采集的遥测数字为门槛）。建议改为可测的内部指标（完成 ≥1 套真实替代 base 包或 ≥3 套 theme 包的实际使用/审校记录 + 走查反馈 + 安全负例测试全过）。
- 包内脚本/代码一律不做（探索已明说），但这不意味着「数据包」就安全：超大图集页、超多页、深嵌套 RON、超长字符串（CREDITS/SOURCES）、路径穿越仍是攻击面，V0/V1 校验器就要把「路径只允许包根内相对路径、长度上限、页数/页尺寸上限」写成测试负例，而不是等到 V2 导入 zip 时才做。
- 在线市场、自动下载、评分体系明确驳回；社区包不做签名/PKI 体系（无在线账号时签名只能证明「我持有某私钥」，给玩家虚假安全感，同 I-09 对数据包签名的判断）。

### 2.7 性能 / 内存 / 体积

- 纹理预算：`ART_CONTENT_PIPELINE_PLAN.md` §6.3 给出 low 总纹理 ≤16 MiB、medium ≤64 MiB、high ≤128 MiB；NFR-11 引用同一口径。core 世界图集 7 页（terrain 1024²、decor 128×256、creatures 1024×2048、icons 512²、icons16 128²、fx 256×512、font 128²）RGBA8 占用约 13.75 MiB `[估算]`，加 UI 图集 1024×128（0.5 MiB）≈14.25 MiB；low 档只剩约 1.75 MiB。探索的 `max_pages: 8` 对 core 7 页只余 1 页、`max_png_bytes_per_page: 4 MiB` 对 creatures 页（1024×2048 的 PNG 若复杂可能 >2–3 MiB）也要实测；替代 base 包若增加页/帧/法线，预算需要按档位重算，不能写死「8 页」。
- 加载时间：纯 Rust inflate/PNG 解码 7 页 + `AtlasMeta::validate()` + 帧表构建的时间没有实测（探索「数十 ms 级」是 `[估算]`）；切换若在 staging 重建整包，旧 `Arc` 释放与新纹理上传的峰值显存/内存要 ≤ 对应档位预算（NFR-14 稳态内存 512² ≤192 MiB / 1024² ≤512 MiB / 2048² ≤1 GiB）并记录到基准报告；`--soak` 的 P95 FPS/step 不得回归。
- 体积：核心包 PNG 合计 >16 MiB 的重访信号、包体积膨胀、`oxipng` 无损压缩等要写进预算校验（V-07）；发行单包体积与 `cargo build --release` 可复现（NFR-44）不得因包工具链受影响。

### 2.8 在飞实现与探索方案的差距（最具体的实施风险）

- 在飞 `feat/art-pack-swap` 已实现：`--art-pack <dir>`（CLI 优先）> `WB_ART_PACK`（环境变量）> 默认 `assets/`；包目录与 `assets/` 同构，按单文件覆盖（`read_asset`：包目录 → 旧 `WB_ART_DIR`/`WB_FONT_DIR` → 默认资产根）；`pack.json` 可选；CLI 指定包不存在/`pack.json` 语法错误/缺 `name` → 退出码 2；`overrides` 文件缺失、包为空、`art_version` 与默认包不一致、缺 `license`/`credits` → 警告继续；包内 PNG 解码失败/尺寸不符/`atlas.json` 非法/`palette.json` 非法 → 单文件回退默认资产 + 警告；`ArtBank::load_art_with_log` 记录警告；4 个单测；`docs/ART_PACK.md` 引用（未在 worktree 中存在）。它没有：核心 `artpack.ron`、`kind/extends`、theme overlay 的 UI 令牌/切片校验、五级回退显式表、`artpack_hash`、`artpack_report.json`、许可白名单校验、AI 字段校验、`wb_headless artpack validate`、路径穿越测试。
- 差距本身说明两点：① 最小路径（V0）成本确实低，已在做且只改 `wb_app`，应把它作为 V0 的唯一事实；② 探索方案里的 `artpack.ron` 完整 schema 与在飞 `pack.json` 不能各做各的——V1 必须把 `pack.json` 迁并（或让 `artpack.ron` 成为唯一格式、`pack.json` 解析器作为兼容读入并给出 deprecation 警告），否则测试矩阵与校验脚本会出现两套输入。

---

## 3. 逐条交锋（对探索校验点、三层模型、五级回退、分阶段的「可接受/需修改/反对」）

### 3.1 对 V-01…V-16 校验点

| 编号 | 探索规则（摘要） | 裁判判定 | 理由与修改建议 |
|---|---|---|---|
| V-01 | `artpack.ron` 可解析、`schema == 1`、`id` 合法、`version` semver | **可接受（需修改）** | 字段与规则合理；但 V0 事实是 `pack.json`（`name` 必填，`version` 可选）→ V0 校验脚本先认 `pack.json` 并输出同一报告格式，V1 迁并 `artpack.ron` 时把 `id` 规则对齐 `wb_mod::ModId`；允许 `version` 缺失时记 Warn（V0）而不是拒载 |
| V-02 | `pack_api` 受支持；`game_version`/`content_api` 区间满足 → 不兼容不激活 | **可接受** | 与 Minecraft `pack_format`/`supported_formats`、Factorio `factorio_version` 同构（W10-02/03）；「可读但不激活」优于崩溃；V0 简化为 `schema`/`pack_api` 存在性校验 + `art_version` 警告，不强制 `game_version`/`content_api` |
| V-03 | `kind` 与必需字段匹配（Base 需 palette+world_atlas；Theme 需 theme+extends；Overlay 需 extends） | **需修改** | 与在飞 overlay（只放替换文件）冲突：最小包不应被迫填全 Base 字段。建议：`kind` 仅 V1 引入；默认最小形态就是「overlay 目录」（可缺省清单，缺省时按 `overrides`/全目录覆盖处理）；Base 的必需集限于清单 + 许可/AI 声明 + 可寻址的世界 atlas（其余可声明回退 core）；Theme 必须提供完整 9 令牌或声明整组替换 |
| V-04 | `extends` 的 base 存在且版本满足 range；依赖环拒绝 | **可接受（V0 不做）** | 逻辑正确（Factorio 依赖先例 W10-04）；但 V0/V1 只允许 `extends: core@^1` 单一 base，不开放任意多 base 依赖图；依赖环检测在 V2 多包叠加时启用 |
| V-05 | `lock` 逐文件 sha256 与磁盘一致；`source_hash` 与 `art.lock.json` 一致 | **可接受（需修改）** | V0 在飞没有 lock 字段（只有可选 `overrides` 列表）→ V0 校验脚本负责「若清单声明 `overrides`/文件列表则逐文件对账，否则报告目录清单 + 计算摘要」；lock 在 V1 才作为可选增强；对 `artpack_hash` 的输入以「实际文件集合 + 相对路径 + sha256」为准，不依赖作者自报 lock |
| V-06 | `AtlasMeta::validate()`：越界/重叠/gutter/重名/缺页/旋转/裁剪/锚点/时长/POT/方向 | **可接受** | 直接复用 `wb_render::atlas` 既有校验（`atlas_meta.rs`），core 包必须全过；替代包 `atlas.json` 非法 = 拒绝该包（激活前）或单文件回退 core + error 诊断（与在飞坏 `atlas.json` 回退一致，需在报告中区分「整包拒绝」与「单文件回退」） |
| V-07 | 页尺寸 POT、≤2048、单页 PNG ≤4 MiB、页数 ≤ `max_pages`、总纹理 ≤ `max_vram_mib` | **可接受（需修改）** | low 16 MiB 预算下 core 7 页 ≈13.75 MiB `[估算]`，加 UI 图集约 14.25 MiB，余量 <2 MiB；`max_pages: 8` 过紧且与「按纹理字节计」重复 → 改为以 VRAM 字节预算为主、页数为辅（按画质档位：low 16 / medium 64 / high 128 MiB）；`max_png_bytes_per_page` 对 1024×2048 页需实测校准；V0 只校验 core 与夹具包，V1 做全量校验 |
| V-08 | 64 色板：count=64、P60=`#ff3b30`、outline=`#2a1a12`、世界层像素 ∈ 包内 64 色、单帧色数上限、`palette_hash` 与 lock 一致 | **可接受（需修改）** | P60 与 outline 是 `wb_render::palette` 常量（P60=`#ff3b30`、outline 为 P02=`#2a1a12`），若允许替代 base 包改这两色就必须改 `wb_render` 代码 → 明确这两色为「语义保留色不可改」，替代包只能改其余 62 色的值（主题 remap 也不得把 P60/outline 映射走）；像素级闭合扫描放 `--full`/`make art`，提交级只对账 `palette.json` 与 `art.lock.json` 的 `palette_hash`；remap 后不得用原 `palette_hash` 冒充包声明色板（见 Q-10-03 裁决） |
| V-09 | 图标覆盖：`ui_icon_*` 覆盖必需集或声明 `UseCore`；`art_icon_*` 覆盖 `IconSources::placeholder(0)` 并集或声明回退；命名空间不混用 | **可接受（需修改）** | 复用 `IconRegistry::missing_in_atlas`/`coverage`（`registry.rs:723,757`）方向正确；V0 在飞 overlay 单文件替换无法表达 `fallbacks` 字段 → V0 校验器对 UI 必需图标集逐名比对 core，缺失即 Warn（并在报告列出）；V1 引入显式 `UseCore` 后缺失且未声明 = Error；`art_icon_*`/`art_icon16_*` 只来自世界图集，`ui_icon_*` 只来自 UI 图集，命名空间不变 |
| V-10 | 九宫格：slice 名覆盖或 `UseCore`；`left+right ≤ w`、`top+bottom ≤ h` | **可接受** | 直接对齐 `ui_slices.ron` 的现状（`panel_default = 10,10,10,10`、`button = 8,8,8,8`，`assets/ui/README.md`）；V0 对 gene 切片做同样边界检查 |
| V-11 | 主题：9 令牌齐全；`min_hit_*` 不低于 core；`ui_scale` 区间合法；`fonts` 引用可解析 | **可接受** | `theme.ron` 9 令牌 + `ui_budget` + `min_hit_desktop_px`/`min_hit_touch_px`（32/44，`theme.ron:35`）是现有真源；`min_hit` 不得低于 core 与 NFR-45 触控目标 ≥44 px 一致；加一条：字号缩放 100/125/150% 下令牌/九宫格不得破版（V1-P08 无障碍口径） |
| V-12 | 字体：声明字体文件存在；OFL 随包；`ui_text_corpus.txt` 字形覆盖或 `UseCore`；`fallback_chain` 至少含一个内置角色 | **可接受（需修改）** | 方向正确，但 V1 只承诺 zh-CN/en 双语（D-V1-06/D48），`ui_text_corpus.txt`（探索记 411 个去重汉字/符号）必须随 `LocBundle` 的 zh-CN/en 全量 key 同步扩展或由脚本从 LocBundle 派生，否则字形覆盖 CI（NFR-46/V1-P08）与 Art Pack 的 corpus 会漂移；OFL 文本随包；bitmap8 保留为内置回退角色 |
| V-13 | 许可：`license.spdx` ∈ 白名单；`credits_file`/`sources_file` 存在；每个外部素材有 `source_id` 且许可 ∈ 白名单；禁 CC-BY-SA/GPL/NC | **需修改（分级）** | 按分发链区分：官方/随游戏分发/占位发行包违规 = Error（拒载）；玩家本地自用 mod 包（GPL/CC-BY-SA 且主进程批准的独立 mod 例外，25 章 §6.5）= Warn + UI 红标 + 来源说明，不强制拒载；缺 `license`/`credits` 字段 = V0 在飞语义为 Warn（继续）→ V1 起对含第三方素材的包升级为 Error（无第三方素材的原创本地包可 Warn）；「Lospec 调色板」不作为许可来源，必须逐盘确认并登记 `SOURCES.csv`；明确校验器不是法律保证 |
| V-14 | AI 披露：`assisted=false` 时 `tools`/`direct_pixel_ratio` 为空/0；`assisted=true` 时 `tools` 非空、`direct_pixel_ratio ≤ 30`、T0 重绘 `t0_human_redrawn=true` | **可接受（需修改）** | 字段自洽校验可脚本化；但 `direct_pixel_ratio`/`t0_human_redrawn` 是自报，需写明「自报 + 抽检 + 发行披露」；`assisted=true` 包在 UI 标 AI 徽标（玩家可见）；`prompt_digests` 只存摘要（不存全文）；V0 只校验 `pack.json` 若含 AI 字段则自洽，V1 完整 `ai` 块 + `wb_headless artpack validate`；发行时按 Steam Content Survey 映射 Pre-Generated（W10-27），不引入 Live-Generated |
| V-15 | 回退声明合法：`fallbacks` 只引用内置策略（`UseCore`/`UseTemplateBase`/`UseCanonicalScaled`），不允许跨包任意路径 | **可接受（需加强）** | 补充路径安全：所有包内路径必须是相对路径、规范化后仍在包根内（禁 `..`、绝对路径、盘符、符号链接逃逸）；包内文件数/清单大小/字符串长度上限；V0 校验脚本就加「路径穿越负例」测试（在飞代码需核对 `read_asset` 是否拒绝 `..`） |
| V-16 | 运行时完整性：所有被内容引用的物种/图标/令牌解析后无 L4 命中；L2 命中比例 ≤20%（否则 Warn） | **需修改** | 「任何 L4 命中使包不可激活」与在飞「坏文件单文件回退 + 警告继续」冲突。建议：L4 命中 = Error 诊断 + 占位显示，但仅在 core 也缺失时发生；单文件缺失/损坏回退到 core 属 L2（可激活，记 Warn/计数）；L2 命中比例 >20% 记 Warn（包不完整提示，不阻止本地自用）；核心包永远不得有 L4；「无 L4」作为 core 包与官方发布包的门禁，而非所有本地包 |
| （新增）V-17 | 包清单/文件一致性：`artpack.ron`（或 `pack.json`）声明的 `overrides`/文件与实际目录一致；`art_version` 与 core `asset_version` 不一致提示 | **建议新增** | 在飞已有 `art_version` 警告（`art_pack.rs:320-324`）；`manifest.json:2` 的 `asset_version` 是版本锁锚点（25 章 §6.7），清单声明应与之兼容；避免「包按旧帧名覆盖、换版本后静默错位」 |
| （新增）V-18 | ABI/兼容：`pack_api`/`schema` 的兼容矩阵与迁移 | **建议新增（V1）** | Minecraft `pack_format`  секундарном金的教训（W10-02）；`pack_api` 只升不降，非破坏性变更只升次版本 |

### 3.2 对三层模型（Base / Theme Overlay / Overlay）

- **Base Art Pack**：**可接受（需修改）**。核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`、`id: "core"` 固定（Q-10-05 同意），D46 路径零迁移。替代 Base 包成本高（要出全量 64 色 + 世界图集 + UI 图集 + 字体/主题），V1 不应把「替代 Base 包」作为验收前置；可先只允许「以 core 为 Base + Theme/overlay 叠加」。替代 Base 的完整校验（V-01…V-16）在 V2 真实第二套 Base 需求出现时再做。
- **Theme Overlay**：**可接受（V1 核心）**，需修改两点：① Theme 只改「参数面」——调色板 remap（索引→索引，可再补 62 色值）、9 令牌/玻璃/状态规则、九宫格、字体链、UI 图集替换 —— 不得增删语义 ID（物种/图标 ID/slice 名/令牌名）；② V1 的 theme overlay 以「目录 + 可选 `theme.toml/ron` 声明」最小形态落地，字段校验复用 `Theme::from_ron_str`/`UiSlices::from_ron_str`/`IconRegistry::coverage`，不要求一次上完整 `artpack.ron` 的 `Theme` 块（V1 可将 `artpack.ron` 定为可选索引，字段最小集 = `schema`/`id`/`version`/`kind`/`theme`/`license`/`ai`）。「只覆盖部分 UI 图标」必须声明 `UseCore`（Q-10-01 同意）。
- **Overlay（增量 Mod 资产包）**：**需修改 + 术语改名**。① 术语：在飞「overlay」= 文件覆盖语义，探索 `kind: Overlay` = 增量 Mod 包 → 改名 `kind: ModPack`（或 `Patch`），并把「overlay」一词保留为「包目录覆盖 core 文件」的文件层语义；② `extends` 与 `wb_mod` 加载序 `(topo_layer, mod_id, path)` 的集成放到 V2 门控——`V1_SCOPE_PLAN` §4.2 已 CUT F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法，V1 不做 `wb_mod` 集成、不做 Mod 管理页；③ V1 只支持「本地目录 `--art-pack`」；Mod 声明「推荐外观包」字段 V2 再议。

### 3.3 对五级回退（L0→L4）

| 级别 | 判定 | 理由/修改 |
|---|---|---|
| L0 激活包精确帧 | **可接受** | 正常路径 |
| L1 包内别名/模板回退 | **需修改** | 「物种缺帧 → 同 archetype 模板基础体型」需要 species→archetype 映射与包内模板帧，V1 只保留「缺 16px LOD → 32px 最近邻缩放（`UseCanonicalScaled`）」与图标别名 `spec_alias`；模板基础体型回退放 V2 评估（避免隐式把错物种的体型画给新物种）；L1 命中计数入报告 |
| L2 核心包同名帧 | **可接受** | 与在飞「单文件回退默认资产」完全一致；V0 即可实现；必须记 `fallback_l2` 计数与 `source_pack=core` |
| L3 `FirstAtlas` 程序化回退 | **可接受** | 已存在（`wb_app/src/atlas.rs:14-24,94`，仅 26 生境×4 变体 + 7 装饰 + 16 人物；不覆盖 UI/字体/图标）；保持其只覆盖世界层，不扩张 |
| L4 占位 + 诊断 | **需修改** | 保留「禁止静默回退帧 0」「UI 洋红块 + 诊断」原则（`assets.rs` 已注明不再回退帧 0=深海）；但触发条件改为「L0–L3 全部失败」：core 也缺时才 L4；L4 是 Error 诊断（占位显示、不崩），本地包若仅个别文件 L4 仍可激活但 UI 标「素材缺失」，官方/随包发行包任何 L4 拒绝发布 |
| 加载期建表 O(1) | **可接受（V1 做，V0 不承诺）** | V1 `ArtPackResolver` 在加载期建 `frame_name → (page, rect, anchor, source_pack, fallback_level)` 表；V0 在飞逐文件查找足以，不写性能承诺 |
| 回退可观测 | **可接受（加强）** | `artpack_report.json` + 启动日志 + 诊断 toast 三处可见；L2 比例 >20% Warn；任何 L4 必列清单 |

### 3.4 对 V0 / V1 / V2 分阶段

| 阶段 | 探索方案 | 裁判判定 | 收窄后的边界 |
|---|---|---|---|
| **V0** | `assets/artpack.ron` 核心清单 + `WB_ART_PACK`/相对包根 + 只读校验脚本 + 2 个夹具包 + 演练雏形 + `world_hash` 一致单测（1.5–2 人日 `[估算]`） | **可接受（收窄）** | **V0 只做在飞 `--art-pack` 最小替换 + 校验脚本**：① 在飞 `feat/art-pack-swap`（`art_pack.rs` + `assets.rs`/`font.rs`/`main.rs` 改动）作为 V0 唯一实现合入（挂资产任务，不新派 V0 页面/新 crate，符合 D43）；② 只读校验脚本（Node 或 Rust 测试，放在 `tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`）：校验 `pack.json`（可选）与目录一致性、`art_version`、palette 64 色、7 页 atlas、`AtlasMeta::validate()`、UI 必需图标/切片基本覆盖、许可/AI 字段存在性（Warn/Error 分清）、路径穿越负例；③ 1 个夹具包（`fixture-palette-swap`，只 remap 调色板）放 `tests/fixtures/artpacks/`，不进发行包；④ 单测：同存档同 tick 序列在 core 与夹具包下 `world_hash` 逐字节一致（如 V0 渲染路径尚不可跑完整场景，可先跑无头 `world_hash` 对比断言）；⑤ **不做** `assets/artpack.ron` 完整 schema、不做 `kind/extends`、不做设置页/新 crate |
| **V1** | `wb_render::atlas::pack` + `wb_app::artpack` + `WorldArt` 泛化 + 设置界面下拉 + `wb_headless artpack validate` + CI 闸门 + 演练 D-1 进合并门禁（7.5–11 人日 `[估算]`） | **需修改（大幅收窄）** | **V1 只做 Theme Overlay + validate**：① `wb_render::atlas::pack`（std-only：清单最小 schema 的解析/写出、`validate` V-01…V-16 的 V1 子集、回退表、`artpack_hash` 输入拼接；不读文件、不依赖 Bevy）；② `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、清单读取、`ArtPackSet`、调色板 remap 加载期查表、`artpack_report.json`、警告/错误分级；**CLI/环境变量切换，进程重启生效**）；③ `wb_headless artpack validate <dir>`（无头、可进 CI；作为唯一权威校验器，Node 脚本只留生成用途）；④ 演练子集：core + palette-swap + slate-theme 三套，只跑 4–8 张基准截图 + diff 报告，不进 V1-P09 72 矩阵；⑤ 挂 V1b Iter-10 美术全量（E3）顺带项，**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**；工时约 2.5–4 人日 `[估算]`；⑥ **不做** 设置界面下拉、运行时原子切换、`WorldArt` 泛化（`Arc<dyn WorldArt>`）、实体间接层、`wb_mod` 加载序集成、`ModManifest` 推荐外观包。若 V1b 美术产能吃紧，V1 也可只交付 §①②③ 中的校验器与 theme 数据支持，演练子集后移 |
| **V2（门控）** | 社区包导入/禁用、局部覆盖（`EditImage` 类）、AI 审查流、开发期文件监听；在线市场/自动下载/脚本/运行时重绘不做 | **可接受（门控改写）** | 保留「在线市场/自动下载/包内脚本/运行时像素重绘不做」；门控 = ① V0/V1 可玩闭环稳定且 V1 发布（V1-P01…P14 通过）；② V1 Art Pack 经历至少 1 次真实替换（内部制作第二套 base 或 ≥3 套 theme/overlay 并实际用于审校/截图）；③ 架构巡检无 P0/P1 与 Art Pack 相关未关闭项；④ 路径穿越/zip 炸弹/超大页/坏 PNG/深嵌套 RON 安全负例测试全过（若支持 zip）；⑤ 有可测需求（内部走查或外部作者反馈，≥3 个外部作者或 ≥1 个 AI 辅助包要发行——用记录到的反馈替代遥测）；⑥ 主进程新裁决。门控内再分：运行时切换/热重载（V2a）与社区包导入（V2b）各自独立 go/no-go |

### 3.5 对探索开放问题（Q-10-01…Q-10-08）的裁判建议

| # | 问题 | 裁判建议 |
|---|---|---|
| Q-10-01 | Theme 是否允许只覆盖部分 UI 图标？ | 必须显式声明 `UseCore` 回退，不允许隐式部分覆盖；V0 校验器缺图标只 Warn 并列出缺失清单，V1 起「未声明回退的缺失」= Error |
| Q-10-02 | `WorldArt` 泛化（`Arc<dyn WorldArt>`）V1 做还是保留 `&'static`+重启切换？ | **V1 不做**，保留 `&'static` + `--art-pack`/重启切换（在飞形态）；`Arc<dyn WorldArt>` + 实体帧名间接层放 V2 门控（与运行时切换 UI 同批） |
| Q-10-03 | 调色板 remap 加载期做还是制作期预烘？ | **两者都可，但语义写死**：官方 base/theme 包优先制作期预烘（`art.lock.json` 的 `palette_hash` 指向预烘产物）；加载期 remap 仅限 64 项 `u8→u8` + 可选 62 色值替换（P60/outline 不可换），确定性查表、无浮点，结果计入 `artpack_hash`；`art.lock.json` 不改，报告里单列 `remap_hash`/`effective_palette_hash`，避免与 `palette_hash` 冲突 |
| Q-10-04 | `artpack_hash` 是否进联机握手（仅提示）？ | V1 不做联机（UI-SCR-20 CUT）→ 只保留「`artpack_hash` 为表现层独立域 `wb_artpack.v1`、不入任何模拟/存档/回放哈希」红线；联机握手提示字段等联机立项再议，且必须只作提示、不做匹配/拒连条件 |
| Q-10-05 | 核心包 `id` 是否固定 `"core"`？ | 同意固定 `"core"`，供 `extends: "core@^1"` 引用；ID 规则同 `wb_mod::ModId`（小写字母/数字/下划线/点） |
| Q-10-06 | AI 辅助包的披露粒度？ | 清单 `ai` 块必填、玩家 UI 展示 `assisted` 徽标与工具名；`prompt_digests` 只存摘要（不存全文），不要求公开完整 prompt；发行按 Steam Pre-Generated 披露；`direct_pixel_ratio` 自报 + 抽检，明确不自动证明合规 |
| Q-10-07 | Node/Rust 两套校验器漂移？ | V1 以 `wb_headless artpack validate`（Rust、std-only 规则层 + wb_app IO）为唯一权威；Node 脚本仅保留生成/开发期工具与 V0 过渡脚本，输出 schema 对齐 `artpack_report.json`；CI 只跑 Rust 权威校验器 |
| Q-10-08 | `assets/art/atlas/font.png`（deprecated 8×8 ASCII）是否移出核心包？ | 不主动删（D46 已标 deprecated），留字体任务裁决；Art Pack 校验中保留其为 legacy 回退角色 |

---

## 4. 裁判结论建议

### 4.1 裁决建议

**`adopted_partial`（部分采纳）**：
- **采纳方向**：Art Pack / Theme Swap 的架构方向（表现层独立包契约、核心包 = 现有三目录不迁移、清单 + 校验 + 回退 + 许可/AI 字段、`artpack_hash` 只属表现层）。
- **采纳 V0 最小实现**：`--art-pack <dir>` / `WB_ART_PACK` 最小替换（在飞 `feat/art-pack-swap` 收敛合入，overlay 语义 + 可选 `pack.json`）+ 只读校验脚本 + 夹具包 + `world_hash` 一致单测；挂 V0 既有资产任务，不新派 V0 页面/新 crate。
- **采纳 V1 收窄版**：Theme Overlay + `validate` 最小版本（`wb_render::atlas::pack` + `wb_app::artpack` 的 theme/remap/报告 + `wb_headless artpack validate` + 演练子集），作为 V1b Iter-10 美术全量顺带项，**不新增 V1-P 编号、不占 V1a 关键路径**；不做运行时切换 UI、`WorldArt` 泛化、实体间接层、`wb_mod` 集成。
- **V2 门控**：运行时原子切换/设置页下拉、逐帧/文件监听热重载、社区包本地导入/禁用、局部覆盖（`EditImage` 类）、AI 审查流——全部门控通过才启动。
- **明确驳回**：在线包市场/自动下载/账号评分、包内脚本/代码、美术包改内容定义、运行时 hue-shift/像素重绘（除既有 `FirstAtlas` 回退）、`artpack_hash` 入任何模拟/存档/回放哈希、V1 内做 `wb_mod` 式 Mod 分发与 Mod 管理页、签名/PKI 体系。

### 4.2 关键边界条件（3–5 条，写进裁决文本）

1. **确定性红线（不可谈判）**：`artpack_hash` 使用独立域 `wb_artpack.v1`（`wb_core::blake3`，NFR-24），只属表现层；**永不进入** `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`，不进存档段/回放校验/联机匹配；验收必须含「同一存档、同一 tick 序列在 core 包与替代包下 `world_hash` 逐字节一致」（ART-PACK-T11）。美术包只影响像素，`wb_sim`/`wb_world`/`wb_save` 不知道包存在（D44 依赖方向不变）。
2. **单一真源（D46）与一种清单格式**：核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`（路径与命名空间零迁移；`ui_icon_*`/`art_icon_*` 边界、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 不变）；V0 认在飞 `pack.json`，V1 迁并为 `artpack.ron` 唯一格式（`pack.json` 作为兼容读入并给 deprecation 警告，或直接废弃），`manifest.json` 仍是生成器产物；仓库内**不得**长期并存两套包清单权威；替代包沿用同一语义 ID，不得重命名物种/群系/图标/令牌 ID。
3. **范围与时点边界**：V0 不新增页面/crate、不申请 V0 新派（D43）；V1 只做 Theme Overlay + validate，不新增 V1-P 出口编号、不占 V1a 关键路径、不触碰 `V1_SCOPE_PLAN` §4.2 的 CUT 面（F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法）；社区包/运行时切换/热重载/局部覆盖一律 V2 门控。
4. **许可/AI 分级与诚实性**：校验器是字段闸门，不是法律保证；白名单（CC0/OGA-BY/CC-BY 4.0/OFL；禁 CC-BY-SA/GPL/NC）按分发链分级：官方/随游戏发行包 Error，玩家本地自用独立 mod 包 Warn + UI 红标（沿用 25 章「独立 mod 包且主进程批准例外」）；AI 字段必填、`direct_pixel_ratio ≤30`、T0 人工重绘、`prompt_digests` 仅摘要、Steam Pre-Generated 披露；AI 只在离线制作期使用，不引入 Live-Generated；`direct_pixel_ratio`/`t0_human_redrawn` 明确为「自报 + 抽检」。
5. **回退与激活分级 + 路径安全**：Error（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活；Warn（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中比例 >20%、缺少可选字段）= 可激活 + 诊断 + 报告；L4（占位 + error 诊断）只在 L0–L3 全失败（core 也缺）时发生且禁止静默回退帧 0；core 包与官方发行包禁止任何 L4；所有包内路径必须为包根内相对路径（禁 `..`/绝对路径/盘符/符号链接逃逸）。

### 4.3 要回填的文档

| 文档 | 回填内容 |
|---|---|
| `synthesis/blueprint/V1_SCOPE_PLAN.md` | §4.3 增补 **I-10 行**：裁决摘要 `adopted_partial`；V1 内做 = V1b Iter-10 美术顺带项（Theme Overlay + `wb_headless artpack validate` + 演练子集，不新增 V1-P、不占 V1a 关键路径）；V2/门控项 = 社区包/运行时切换/热重载/局部覆盖；解冻条件 = 六条门控；并在 §4.2 冻结集注明「Art Pack 非 Mod 分发：F-130/F-180/UI-SCR-13/PLY-20 维持 CUT，V1 不接 `wb_mod`」；文首时间线/版本号更新 |
| `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md` | §6 增补 **6.8 Art Pack 清单/校验/回退**（与 §6.1 目录约定、§6.5 许可、§6.6 AI、§6.7 版本锁交叉引用）：核心包不迁移；`pack.json`→`artpack.ron` 迁并；V-01…V-16（含 V-17/V-18）与 Error/Warn 分级；五级回退与 L4 条件；VRAM 预算（low 16 / medium 64 / high 128 MiB）替代 `max_pages: 8` 的硬计数；`artpack_hash` 域 `wb_artpack.v1` |
| `GAME_DEV_REQUIREMENTS.md` §3 / §6 | §3（ART-01…ART-40）新增/注记一条 `ART-41`（或 ART-39 注记）：美术包/主题可替换契约（`--art-pack`/`WB_ART_PACK`、Theme Overlay、`artpack validate`、`artpack_hash` 只属表现层、V1b 顺带、V2 门控）；§6.1 NFR-07 注记 Art Pack 适配层口径，NFR-30 注记按分发链分级与 AI 自报+抽检，NFR-40 注记美术包非 `wb_mod` 数据 overlay、无包内脚本；§6.2 ARCH 增补「表现层美术包接口：`wb_render::atlas::pack`（std-only）+ `wb_app::artpack`（L4 IO），下层不依赖」；§7.1/§7.3 状态同步（若 V0/V1 落地后） |
| 其他（次要） | `docs/MODDING_TEMPLATE.md` 的 `assets/` 占位指向 `docs/ART_PACK.md`（V1）；`assets/art/README.md` / `assets/ui/README.md` 增「Art Pack」节（V0/V1）；`docs/ART_PACK.md`（在飞已引用，补全）；`IDEAS_REGISTRY.md` + `workspace/state/ideas.json` 状态改为 `debating`→裁决后 `adopted_partial`（由主进程写）；`synthesis/ideas/I-10-art-pack-swap/verdict.md`（主进程）；`SHARED_CONTEXT.md` 同步一条 |

### 4.4 验收标准（3–5 条，供回填 V1_SCOPE_PLAN / GAME_DEV_REQUIREMENTS）

1. **AC-1（V0 替换与还原）**：`--art-pack tests/fixtures/artpacks/fixture-palette-swap`（或 `WB_ART_PACK`）可启动；与基线相比，世界区域截图变化像素比例 ≥ 首次实测校准阈值（`[推断]` ≥10%），UI 布局包围盒 diff = 0（文本区域除外）；取消包后重跑与基线 diff = 0（逐字节）；`artpack_report.json` 含 `pack_id`/`source_pack`/`fallback_l2`/`artpack_hash`。
2. **AC-2（确定性与隔离）**：同一存档、同一 tick 序列在 core 包与夹具包下 `world_hash` 逐字节一致，`artpack_hash` 不同且不出现在任何模拟/存档/回放哈希字段/段中；`cargo tree -p wb_sim`/`wb_world`/`wb_save` 不出现任何 artpack 依赖；默认 features（无 bevy，D49）下可加载并校验数据。
3. **AC-3（校验器与负例）**：`wb_headless artpack validate`（V0 可先由校验脚本承担）对 core 包 0 error；负例各 ≥1 条被正确分级：`pack.json`/`artpack.ron` 非法（Error）、缺 `name`/缺许可/AI 比例 40%/T0 未重绘（Error 或按分发链 Warn）、调色板缺色或 P60/outline 被改（Error）、图集越界/重叠（Error）、路径穿越 `../`（Error）、单文件缺失/损坏（Warn + 回退 core + 计数）、`art_version` 不一致（Warn）；退出码与报告字段稳定可断言。
4. **AC-4（D46 与单一格式）**：`assets/art`、`assets/ui`、`assets/fonts` 路径零迁移；`ui_icon_*`/`art_icon_*` 命名空间与字体回退链不变；仓库内只有一种包清单权威（V0 `pack.json`，V1 起 `artpack.ron`，`pack.json` 兼容读入带 deprecation 警告）；`manifest.json` 仍由生成器写出且校验脚本对其只读。
5. **AC-5（性能与 V1 不回归）**：包加载/切换耗时与纹理占用有实测记录；low 档纹理 ≤16 MiB、medium ≤64、high ≤128 MiB（NFR-11）；core 包下 V1-P09 72 截图矩阵与 `artqa` 不回归（0 hard fail）；演练子集（4–8 张）不含 V1-P09 基线；`--soak` FPS/step/RSS 不因包层回退（NFR-14）。

### 4.5 重访信号与止损

- **重访信号（任何一条触发主进程复核）**：任何把 `artpack_hash` 写入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash` 或存档/回放校验的提案；出现第二套 `ui_icon_*` 权威或第二套包清单格式长期并存；L2 回退命中 >20% 的包流入发布；替代/AI 包被用于替代 V1-P09 成品线验收；实测 low 档纹理 >16 MiB 或切换丢帧/超 1 帧；社区包导入前未完成路径穿越/zip 炸弹测试；Steam 审查或社区投诉涉及 AI/第三方素材许可。
- **止损**：若 V1b 美术全量排期吃紧，按 §4.1 砍单顺序，Art Pack V1 最小版（theme overlay + validate）可降级为「只做 palette remap 加载 + 校验脚本」，演练子集后移 V1.x；若在飞 `feat/art-pack-swap` 合入后出现回归，以 `--art-pack` 缺省路径零行为变化为准（未设包时与现状逐字节一致）。

---

## 5. 与既有决议/契约的冲突核查

| 已有决议/约束 | 关键口径 | 本辩论建议如何遵守 | 冲突？ |
|---|---|---|---|
| D38（`directives.csv:39`） | 分层、接口/适配层、内容与表现解耦、方便替换更新 | 表现层独立包契约；核心包不迁移；`wb_render::atlas::pack` std-only + `wb_app::artpack` L4 IO | 不冲突（正向） |
| D40（`:41`） | 真可玩、局部快速替换 | V0 不占新派；V1 只做 V1b 顺带项；局部替换走 overlay/theme 目录 + 截图 diff | 不冲突（受 V0/V1 节奏约束） |
| D42（`:43`） | 敏捷可玩优先、MVP 优先 | 采用在飞最小实现；收窄 V1；不追求一次完整包系统 | 不冲突 |
| D43（`:44`） | V0 冻结非 V0 新派 | V0 挂在飞资产任务，不新增页面/新 crate/清单 schema 大改 | 不冲突（需主进程确认挂靠） |
| D44（`:45`） | 依赖白名单/分层 | 不新增 crate；不新增依赖边；不改 `wb_sim`/`wb_world`/`wb_save` | 不冲突 |
| D46（`:47`） | 单一真源：UI/字体 | 核心三目录零迁移；命名空间与字体回退链不变；一套包清单格式、`manifest.json` 仍为生成物 | 不冲突（但必须落实「一种格式」边界） |
| D47（`:48`） | V0 接线计划 W1–W9 | Art Pack 不影响波次；V0 项可挂既有资产/字体任务 | 不冲突 |
| D48（V1 范围裁决，`CLAUDE.md`） | V1 142 条、V1a/V1b 门控、V1 在 V0/M9 关闭后 | V1 仅 V1b Iter-10 顺带、不新增 V1-P、不占 V1a | 不冲突（需回填 V1_SCOPE_PLAN） |
| D49（bevy 默认关） | `wb_app` 默认 features 为空，bevy 仅 `bevy_view` | 数据/校验/加载在无 bevy 构建可工作；运行时切换仅属 V2 `bevy_view` | 不冲突（运行时切换移 V2） |
| D26 质量红线 | 各维实现/原型/验收/独立审校闭环 | 美术包不替代 V1-P09 成品线；校验器/演练进审校；AI/许可诚实披露 | 不冲突（需写明不旁路） |
| 确定性（NFR-20/23/24、M-08-2、M-14） | DetL1、`world_hash`/`StateHash`、`wb_core::blake3` 单源 | `artpack_hash` 独立域、不入模拟；验收含两包 `world_hash` 一致 | 不冲突（红线写死） |
| 许可（NFR-30、25 章 §6.5/§6.6、T-28） | 白名单、AI 披露、禁商业素材 | 清单字段 + 按分发链分级；AI 离线制作；Pre-Generated 披露 | 不冲突（需分级修改 V-13/V-14） |
| `V1_SCOPE_PLAN` §4.2 冻结集 | F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法 = CUT | V1 不接 `wb_mod`、不做 Mod 管理页、不做热重载；V2 门控 | **探索 V1 清单曾触碰 CUT 面** → 收窄后不冲突 |
| `V1_SCOPE_PLAN` §5.1 R3 美术风险 | 美术产能不足、成品线不能降 | Theme Overlay 加速并行迭代但不替代成品线；72 截图矩阵只对 core 包 | 不冲突 |
| 在飞 `feat/art-pack-swap` | `--art-pack`/`WB_ART_PACK`、overlay、`pack.json` 可选、警告/单文件回退 | V0 以它为唯一事实；V1 迁并 `artpack.ron` | 不冲突（需处理迁并） |
| I-09 裁决/先例 | 不进 V1、门控、不可采遥测不作门、独立哈希域 | Art Pack 同样不进 V1a 关键路径；V2 门控改用可测指标；独立哈希域 | 不冲突（借鉴） |

---

## 6. 证据锚点索引与局限声明

### 6.1 本项目锚点（精选）

- `synthesis/ideas/I-10-art-pack-swap/exploration.md`（§0.1–§0.4、§1 对照总表/十条规律/五个先例、§2 现状与约束、§3.1–§3.10 设计、§4 演练与 ART-PACK-T01…T14、§5 成本/风险/不做、§6 采纳建议与 V0/V1/V2 清单、§7 来源与局限）。
- `synthesis/ideas/I-10-art-pack-swap/notes/implemented/architecture/2026-12-21-art-pack-swap.md`（探索结论 Agent Note）。
- `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md`：6.1 目录约定（行 418 起）、6.3 图集打包与大小预算（low 16 / medium 64 / high 128 MiB；禁 pngquant；POT/2 px gutter/禁旋转）、6.5 许可与 credits（行 492 起）、6.6 AI 生成素材登记（行 500 起）、6.7 版本/锁/变更（行 508 起）、§7 验收测试与三道闸。
- `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`：§3 ART-01…ART-40（含 F-167 主题/字体/无障碍、ART-39 UI 主题视觉）、§6.1 NFR-02/05/06/07/08/11/14/20/24/30/40/45/46、§6.2 ARCH、§7.1 状态总览。
- `synthesis/blueprint/V1_SCOPE_PLAN.md`：文首 D48 裁决、§1.3 V1-P01…P14、§4.1 十三刀、§4.2 冻结/CUT、§4.3 Ideas 门控、§5.1 R1/R3/R4、§5.2 D-V1-01…08、§6 建议。
- 实现仓库 `E:/新worldbox项目调查/game`：`crates/wb_render/src/atlas.rs`（`:21-22` ramp 预生成、`:44 MAX_ATLAS_PAGES`、`:86 AtlasFrame`、`:127 frame_uv`、`:150 AtlasBudget`、`:218 frame_name`、`:331 Dir`）；`crates/wb_render/src/atlas/{atlas_meta,anim,palette,artdef,registry}.rs`（`registry.rs:152 SpriteRegistry`、`:544 IconRegistry`、`:723 missing_in_atlas`、`:757 coverage`、`:799 IconSources`）；`crates/wb_render/src/palette.rs`（P01–P64，P60=`#ff3b30`，outline=`#2a1a12`）；`crates/wb_app/src/atlas.rs`（`:14-24` FirstAtlas 覆盖范围、`:28 FirstAtlas`、`:94 generate_first_atlas`、`:507 first_atlas()`）；`feat/v0-app-three:crates/wb_app/src/assets.rs`（`:31 ART_DIR_REL`、`:699 ArtBank`、`:809-848 find_art_dir`、`:870 ArtBank::load`、`:1551 real_art`、`:1567 world_art`）；`crates/wb_app/src/ui/font.rs`（`:385 FONT_ASSETS_DIR`、`:393 WB_FONT_DIR`）；`crates/wb_mod/src/hash.rs:27-33`；`assets/art/manifest.json`（`:2 asset_version`、`:9-18 palette`、`:4326-4372 icons`、`:4635-4640 fonts fallback`、`:4653 regenerate`）；`assets/ui/theme.ron:4-36`（`min_hit` 32/44 在行 35）；`assets/art/README.md`、`assets/ui/README.md`、`docs/MODDING_TEMPLATE.md`。
- 在飞 worktree `E:/新worldbox项目调查/game-worktrees/art-pack-swap`（`feat/art-pack-swap`，基于 `app-three`）：`crates/wb_app/src/art_pack.rs`（736 行；`PACK_MANIFEST_FILE = "pack.json"`、`ENV_ART_PACK = "WB_ART_PACK"`、`ENV_ART_DIR = "WB_ART_DIR"`、`ENV_FONT_DIR = "WB_FONT_DIR"`、`PackSource::{Cli,Env,None}`、`PackManifest{name,version,license,credits,art_version,overrides}`、`ArtPack::read_asset`/`load_art_with_log`、`configure_cli_art_pack`；4 个 `#[test]`）；改动 `assets.rs`、`lib.rs`、`main.rs`、`ui/font.rs`；`docs/ART_PACK.md` 在模块文档引用。
- `workspace/state/directives.csv`（D38:39、D40:41、D42:43、D43:44、D44:45、D46:47、D47:48）；`CLAUDE.md`（D48/D49/D50/D51）。

### 6.2 外部来源（2026-12-21 快照，`web_refs/idea-i10-artpack/SOURCES.md`）

W10-01/02 Minecraft Wiki Resource pack / Pack format；W10-03/04 Factorio Mod structure / Data lifecycle；W10-05/06 Stardew Content Patcher；W10-07 Terraria Resource Pack；W10-08/09 RimWorld Textures / Mod folder structure；W10-10…12 Godot Mod Loader GitHub + Wiki；W10-13…16 Bevy AssetPlugin / asset::processor / hot_asset_reloading / asset_loading；W10-17/18 Godot Import；W10-19 Aseprite CLI；W10-20 TexturePacker；W10-21 CDDA TILESET；W10-22 OpenTTD NewGRF；W10-23 WorldBox Steam；W10-24 Lospec；W10-25 PixelLab；W10-26 Retro Diffusion；W10-27 Steamworks Content Survey。失败/未采用 12 条见 `SOURCES.md` §二。

### 6.3 局限声明

1. 本辩论未运行任何被调研项目、未修改代码、未实测加载/切换耗时或显存；所有工期（V0 1.5–2 人日、V1 收窄后 2.5–4 人日、V2 3–6 人日）与纹理占用（≈13.75/14.25 MiB）均为 `[估算]`，须以实测替换。
2. 在飞 `feat/art-pack-swap` 的 `docs/ART_PACK.md` 在 worktree 中未见，`read_asset` 是否已拒绝 `..` 路径穿越未核对（已列为 V0 负例与待验证项）。
3. `wb_core::blake3` 是否可直接供 `wb_render` 使用沿用探索的 `[待验证]`；按 NFR-24 应以 `wb_core::blake3` 为唯一实现，若 `wb_render` 不直接依赖 `wb_core` 的哈希 API，`artpack_hash` 的拼接输入可放 `wb_render::atlas::pack`、哈希计算留 `wb_app`/`wb_core`，不新增哈希实现。
4. 外部先例只作制度比较（清单/版本/回退/许可披露），其具体 schema 字段与数值未逐字核对；不代表本项目的玩家需求已被验证。
5. 本辩论为子进程建议，主进程裁决为准；`verdict.md`、`IDEAS_REGISTRY.md`、`ideas.json` 与蓝图回填由主进程/后续任务完成。

---

*（本辩论记录完。字数统计见回执；建议主进程裁决关键词：**I-10 `adopted_partial`——V0 只做 `--art-pack` 最小替换 + 校验脚本；V1 只做 Theme Overlay + validate（V1b 美术顺带、不新增 V1-P）；V2 门控社区包/运行时切换/热重载/局部覆盖；`artpack_hash` 永不入模拟哈希；一套清单格式与 D46 零迁移为硬边界**。）*
