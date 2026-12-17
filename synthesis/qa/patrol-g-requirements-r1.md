# 常设架构/健康度巡检 G 线 · 第一轮：需求覆盖与可维护性 / 整体可玩性

> 任务：`patrol-g-requirements-r1`（对接 U36/D36、U37/D37、U38/D38、U40/D40；制度见 `synthesis/ops/ARCH_HEALTH_PATROL.md` §1 类别 G）
> 角色：独立只读巡检子进程（不改任何文件/代码、不 commit、不建 worktree；本报告与摘要为唯一交付）
> 观测窗口：2026-12-17 21:03–21:30（本地时间；项目文档内日期标注为 2026-12-18）；观测期间 `game` main 连续前进 8 次合并、`GAME_DEV_REQUIREMENTS.md` 由 `game-dev-requirements` 子进程从 v1 骨架扩写到 v2.0（1109 行 / 192,852 B / sha256 `2d59ee53972f613a` / mtime 2026-12-17 21:22:20）。
> 最终快照：`game` main = `d422a0c`（21:30，merge i1-wbedit）；未合分支 12 个；`game_merge_status.md` 仍为 20:57 版（记 main `e557e4f`）；`impl_tasks.csv` 21:27 版（28 行）。
> 权威依据：`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` v2.0（其自述权威顺序：蓝图 00–27 > `CONTRACTS-R0.md` v0.3.1 > PERF/AUDIO/ART/CONTENT > 本清单）、`从零开始的全新worldbox文档大全（也是最初的草案）/` 00/01/10/11/16/21/22/23/25/26、`CONTENT_ONBOARDING_TUTORIAL.md`、`AUDIO_PLAN.md`、`ART_CONTENT_PIPELINE_PLAN.md`、`game/docs/I*_REPORT.md`、`synthesis/qa/impl-review-*-SUMMARY.md`、`workspace/state/impl_tasks.csv`、`workspace/state/queue.md`、`synthesis/ops/game_merge_status.md`。全程未访问 `repos/`。

---

## 0. 结论摘要（TL;DR）

1. **需求总账本身已达到"可逐条验收"的形态**：v2.0 共 **362 条编号需求**（页面 `UI-SCR-01…31` 31 + 功能 `F-01…F-186` 186 + 美术 `ART-01…ART-40` 40 + 音频 `AUD-01…AUD-28` 28 + 玩法 `PLY-01…PLY-30` 30 + 非功能 `NFR-01…NFR-47` 47），另有 ARCH 6 条检查点、`T-next-01…16` 建议任务、G-1…G-10 来源缺口。首次具备"功能/页面/UI/画面/美术/音频/玩法循环"全类需求台账与双向覆盖矩阵（01 MUST 58 条 ↔ F ↔ 26 用例族）。
2. **但"通过验收（`[已实现]`）"的需求为 0 条**。口径统计：`[已实现-最小]`（main 有代码、未集成未验收）51 条（全部在 F）；`[待合]`（分支在审/待修/待合）84 条（F 46 + UI-SCR 5 + ART 4 + AUD 27 + PLY 2）；`[缺口]` 180 条（F 89 + UI-SCR 26 + ART 36 + AUD 1 + PLY 28）；NFR 47 条**无状态列**无法逐条判定（仅 §7.1 概称"约 18 条门禁已在 main 生效"）。
3. **按 U40/D40"真可玩闭环"8 步逐项检查：0/8 步端到端打通**——新游戏、生成世界、看到真实画面、时间流动、生物活动、玩家干预、存读档、连续游玩，全部只有模块/分支/测试，没有任何一步在 main 上由真实世界→模拟→视图主线跑通；`wb_app` 仅能渲染程序化 `DemoWorld`（128×128、160 假实体）截图，`wb_headless` 仅 `ToyDriver`。
4. **UI 页面层完全空白**：31 个 `UI-SCR` 页面 0 个编码；`wb_app` 的 Bevy feature 列表甚至**不含 `bevy_ui`/`bevy_text`**（`crates/wb_app/Cargo.toml` features 仅 sprite/render/window 等 15 项）；`wb_render::ui` 只有布局/字体度量纯类型；不存在任何 `UiPlugin`/页面模块/状态契约。
5. **本报告共发现 P0×8、P1×10、P2×6（G-R1-xx）**。Top 5 最应马上补齐：① V0 真可玩闭环集成（真实 SimDriver + `wb_app` 主循环/第一屏）；② P0 页面 MVP（至少 UI-SCR-01/02/03/04/05/06/08/12/15/17，并启用 Bevy UI features 与 UI 模块契约）；③ 玩家干预全链路（`CommandKind` 全变体、`PowerHandler` 实现、示范 12 神力、回执/撤销）；④ 内容与生物活动接线（`content/` 合 main + `wb_data` 运行时加载 + econ/life/ai/poli/story 装配）；⑤ 真实画面/音频资产 MVP（A1 美术 + kira 接入与首批音频）。
6. **优先级/资源错配**：观测期内合并节奏很快（21:13–21:30 连合 i5-wbrender、i3-wbnarrative、i6-audio、i3-wbai、i6-story、i1-wbedit 六个分支，方向正确），但仍存在：V0/T-next 未进 `impl_tasks.csv` 与 `queue.md` 正式看板；`content-batch2`（60 物种、151 文件）在 V0b 未关闭前推进内容广度（违 16 章 PL-12）；`i3-wbnet`（联机 P2）、`i6-baseline` 等低优先项占槽；`i6-realdriver` 等关键 WIP 只在 worktree 未提交、在看板不可见；状态文件（`game_merge_status.md`、`game_merge_status` 口径的 §7、16 §1.6）滞后于 main 8 个合并；`GAME_DEV_REQUIREMENTS.md` 尚未提交。

---

## 1. 巡检范围、方法与快照

### 1.1 范围
- **需求侧**：`GAME_DEV_REQUIREMENTS.md` v2.0 全文（§0 来源、§1 UI-SCR-01…31、§2 F-01…F-186、§3 ART-01…40、§4 AUD-01…28、§5 PLY-01…30、§6 NFR-01…47 + ARCH、§7 差距矩阵 + T-next-01…16、§8 追踪治理）、`GAME_DEV_REQUIREMENTS-SUMMARY.md`、`synthesis/qa/game-dev-requirements-log.md`、蓝图草案 00/01/10/11/16/21/22/23/25/26、`CONTENT_ONBOARDING_TUTORIAL` / `AUDIO_PLAN` / `ART_CONTENT_PIPELINE_PLAN` / `DEMO_VALIDATION_PLAN` 摘要、`CONTRACTS-R0.md` v0.3.1。
- **实现侧**：`E:/新worldbox项目调查/game`（只读 main + 分支头 + worktree 状态 + `docs/I*_REPORT.md` 存在列表 + `crates/*/Cargo.toml`/`lib.rs` 导出面）、`workspace/state/impl_tasks.csv`、`workspace/state/queue.md`、`synthesis/ops/game_merge_status.md`、`synthesis/qa/impl-review-*-SUMMARY.md`、`synthesis/qa/R2_ISSUES_REGISTRY-SUMMARY.md`、`synthesis/qa/r2-group-e-impl-readiness-SUMMARY.md`。

### 1.2 方法
1. 逐条解析 `GAME_DEV_REQUIREMENTS.md` 的表格行（正则去转义 `\|` 后分列），校验编号连续/重复/列数/状态分布/章节范围；
2. 用 `git log`/`git branch --no-merged`/`git worktree list`/`git status --short`/`git diff --name-only` 对 main、分支、worktree 做只读三方对照；
3. 用 `grep` 在 main 各 crate 源码中核对"是否有调用方/是否接线"（如 `wb_world::gen`、`tick_life`、`step_economy`、`SimDriver`、`CommandKind` 变体、`bevy_ui`、`PowerHandler` 实现）；
4. 对照 `impl_tasks.csv`、`queue.md`、`game_merge_status.md`、16 §1.6 与 git 事实；
5. 按 G 线六项任务（需求完整性、覆盖矩阵与 U40 闭环、优先级错配、可维护性/可替换性、问题清单、复检清单）组织结论。

### 1.3 重要过程事实（快照会变，需记录）
- 巡检期间 main 从 `7ccccd7`（21:06）→ `4122a55`（21:13，i5-wbrender）→ `ec15ce0`（21:16，i3-wbnarrative）→ `5bc164b`（21:20，i6-audio）→ `a74f142`（21:25，i3-wbai）→ `4d45329`（21:27，i6-story）→ `d422a0c`（21:30，i1-wbedit）。本报告所有"实现状态"以 **`d422a0c`** 为准，并在必要处注明分支/文件级证据。
- `GAME_DEV_REQUIREMENTS.md` 在 21:03–21:22 间由 13 KB 骨架扩写为 192,852 B v2.0；期间一度出现 `<!--APPEND-->` 中间态（F 只写到 F-74、F-180 计数与 F-186 标题不一致），最终版已完整（F-01…F-186 连续、无重号、8 列、ART/AUD/PLY/NFR 均连续）；但仍未 `git add/commit`（`git status`：`M GAME_DEV_REQUIREMENTS.md`、`?? GAME_DEV_REQUIREMENTS-SUMMARY.md`、`?? game-dev-requirements-log.md`）。
- 观测期结束时未合分支 12 个：`feat/content-batch2`、`feat/i1-wbhash`、`feat/i2-wbmod`、`feat/i3-wbnet`、`feat/i5-atlas`、`feat/i6-baseline`、`feat/i6-content`、`feat/i6-eco`、`feat/i6-pipeline-roundtrip`、`feat/i6-poli`、`feat/i6-timeline`、`feat/i6-wx`。已合（巡检窗口内）：i5-wbrender、i3-wbnarrative、i6-audio、i3-wbai、i6-story、i1-wbedit；此前已合：i1-wbapi、i1-wbworld、i1-wbelem、i1-wbblake3、i2-wbdata、i3-wbsim、i3-wbpath、i4-wbsave、i4-wbheadless、i6-worldgen、i6-econ、i6-life、fix-i0-contract、fix-toolchain。
- 现行 tag（`git tag`）：`impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`、`impl-i3-wbai-v1`、`impl-i3-wbnarrative-v1`、`impl-i5-wbrender-v1`、`impl-i6-audio-v1`。
- 巡检期间 `synthesis/ops/merge-*.md` 只有 8 份（缺 i6-story、i1-wbedit 合并报告，应为刚合并尚未落盘）；`synthesis/ops/patrols/` 目录与 `ARCH_HEALTH_PATROL_LEDGER.md` 均尚不存在（本轮为 G 线首轮，台账待建）。
- `synthesis/blueprint/V0_PLAYABLE_SLICE.md` 不存在（目录检索无此文件）；V0 仅以 `queue.md:66-70` 一条复选项存在。

---

## 2. 需求清单完整性审计（逐类判定）

判定口径：**已文档化且有验收** = 蓝图/总账有量化或可执行验收要点（测试 ID/门禁/用例）；**已文档化无验收** = 有需求描述但无量化判据或无可执行验收；**仅提及** = 只在某处一句话出现；**未文档化** = 无迹可寻。

### 2.1 十四类需求总览

| # | 类别 | 主要出处 | 总账覆盖 | 判定 | 缺口/备注 |
|---|---|---|---|---|---|
| 1 | 核心玩法循环 | 01 §1/§8、16 M9/V0、26 §1.2、`CONTENT_ONBOARDING` FHE；总账 PLY-01…30 | PLY-01…12（D40 闭环/V0–V4 三剧本/长跑/回归/美术）、PLY-13…30（神力/生态/文明/编年史/时间机器/导演/Mod/联机/LLM/教程/帮助/本地化/无障碍/模式/玩家画像/长线/验收） | **已文档化且有验收** | 有 `v0_slice`/`first-minute`/`first-accident`/`first-year` 场景名与用例 ID；但全部 `[缺口]`，0 条通过。长线目标/胜负：PLY-29 + UI-SCR-18（末日/结局/结算）+ F-106；**没有"胜利条件"条目**（本作是沙盒上帝模拟，01 未定义 win/lose，属设计选择，但"目标感/阶段目标"仅有 FHE 节拍 B0–B9，缺中后期目标曲线） |
| 2 | 世界生成 | 03 章、16 M1、01 W1–W3；总账 F-01…F-14、PLY-04/05 | F-01…F-14（三档生成/17 步/地貌/26 生境/过渡/预热/金值/16B热层/编辑/资源/预览/种子DSL/元数据/4096² 门控） | **已文档化且有验收** | F-05/06/09/11/12/13/14 `[缺口]` 或 `[待合]`；`wb_world::gen` 已合 main 但未接线；F-37/F-38（开局模式/抽象人口）在 LIFE 组 `[缺口]` |
| 3 | 生态 / 生物行为 | 04/05/20 章、16 M2/M4、01 E1–E7；总账 F-23…F-36、F-28/29/30/31/32、F-108/110 | F-23…F-36（气候/风/火/水/演替/40 物种/食物链/关系/生态行为/神话/天气/eco-run/进化Lab/暖层）+ F-32/108/110 神话 | **已文档化且有验收** | 多数 `[缺口]`/`[待合]`；i6-eco 未合且 P1×3（含单 tick 5.3 ms@512² 尖峰）；生态运行期（2a/2b 气候/火/水/演替）无实现任务（仅 T-next-04 建议） |
| 4 | 文明 / 经济 / 政治 / 战争 | 07/08 章、16 M5/M6/M8、01 C1–C7/X4–X5；总账 F-75…F-95、F-46/61/62/181/182 | ECON F-75…82、POL F-83…95、LIFE 含 F-37…56、补充 F-181…186（建造四阶段/载具/编辑器/18A 压缩） | **已文档化且有验收** | **07 章劳动/建造/物流（custody/Job/Reservation/Blueprint/Stockpile/载具）0 实现、0 任务**（R2-E E2-07，主链最大空白）；poli 未合；文化/信仰/语言/王朝（F-90…93）`[缺口]`；市场/税收 T1/T3-lite 在 main `[已实现-最小]` |
| 5 | 神力 / 干预 | 21 章、01 PW1–PW6、11 §2.4/§5.3–5.4；总账 F-98…F-111、PLY-13/14、UI-SCR-05 | F-98（Command+resolve 四项输出）、F-99…103（A 地形6/B 天气10/C 灾变13/D 生命12/E 组10）、F-104 冷却限额、F-105 注册表与图标派生、F-106 信仰神话末日、F-111 示范 12 项 | **已文档化且有验收** | **0 实现**：`wb_api::command::CommandKind` 仅 `Power(PowerOp)` 一个变体（无 Pause/Step/Speed/Undo）；`PowerHandler` 仅 trait 无实现；`powers.ron` 52 条在未合 `feat/i6-content`；i6-wx（wx 系统）未合；`PowerOp`→effects 未接线 |
| 6 | 事件 / 编年史 / 叙事 | 22 章、16 M8、01 可定位性；总账 F-113…F-122、PLY-17/19、UI-SCR-09/17/30 | F-113 EventLog / F-114 因果链 / F-115 编年史分层 / F-116 观察者 / F-117 重要性 / F-118 12 故事模式 / F-119 故事卡 / F-120 Director / F-121 D-lite / F-122 first-year；story 模块已在 `4d45329` 合入 main | **已文档化且有验收** | PLY-17/19 与 UI-SCR-09/17/30 `[缺口]`；story 合入后仍无「谁调用/怎么进 UI」；`ObserverView` 数据接口在 main、面板未编码 |
| 7 | UI 页面（主菜单/新游戏/世界选择/HUD/神力/检查器/时间轴/编年史/设置/存档/教程/百科/暂停/结算…） | 11 章（仅游戏内 HUD/面板/图层/图标/主题/输入/无障碍）、`CONTENT_ONBOARDING`；总账 UI-SCR-01…31（每页 9 字段：目的/布局/控件/数据绑定/性能/状态/验收/里程碑） | 31 页全部有规格；新增 21 世界画廊、22 全局搜索、23 回放剪辑、24 成就、25 崩溃恢复、26 语言切换、27 无障碍、28 首次运行、29 开局模式、30 故事导演、31 地图编辑器 | **主规格已文档化且有验收；但 11 页"非游戏内页面"来源缺失（G-1）**——主菜单/新世界/存档/设置/Mod 管理/世界画廊/首次运行/崩溃恢复/语言/无障碍/成就无 11 章布局权威，验收要点多引推断；另有 G-2/G-3/G-4/G-6/G-7 待回填 | **实现 0/31**（26 `[缺口]` + 5 `[待合]` 仅数据/系统在分支）；`bevy_ui`/`bevy_text` 未在 wb_app feature 中启用；无 `UiPlugin`/页面状态契约 |
| 8 | 美术 / 动画 / 特效 / 光照 / 天气视觉 | 10 章（像素美术圣经）、25 章（M-01…M-28/ART-T01…T26/管线/许可）、11 章图标主题字体；总账 ART-01…ART-40、F-143…F-158 | 40 条量化指标：16 px/格、640×360、64 色（P60 `#ff3b30`）、10 fps/100 ms、T0–T3、Mythic ≤64×48、dual-grid 581 帧、纹理预算 16/64/128 MiB、单 pass 光照+自动法线、13 天气视觉、PF-01…24、72 张截图矩阵、AI≤30%/T0 0%、许可白名单、连续缩放/全景 | **已文档化且有验收**（量化门 `ART-T*`/`M-01…28`/`artqa`/`check_art`） | 实现：main 只有 `wb_render` 契约模块（camera/tiles/lighting/anim/palette/quality/shaders/atlas/instance/layer/ui/audio）+ `wb_app` `bevy_view` 截图（DemoWorld 程序化图集）；**全分支无 `assets/` 目录、无真实图集/字体/图标/精灵/动画帧/特效帧**；ART-01/03/04/05/06/07/08/09/12… 全 `[缺口]`；仅 ART-02/10/11/26/33 部分 `[待合]` |
| 9 | 音频（音乐/音效/cue/环境声） | AUDIO_PLAN（AUD-T01…24、AU-01…20）、总账 AUD-01…AU D-28、F-159…162 | 28 条：kira 0.27.1、4 总线 24 声部、16 曲+10 stinger+6 分层+238 SFX、48 kHz/-18 LUFS、许可/AI、`--audio-null`、字幕、性能、加载淡入、调试；AUD-26 明标"kira 后端接入 wb_app `[缺口]`" | **已文档化且有验收** | `wb_render::audio`（270 cue 表、39 测试、音频导演）已随 `5bc164b` 合 main，但**纯数据/状态机、无 kira 依赖、无 `assets/audio`、无调用方**（wb_app 未接）；27 `[待合]` + 1 `[缺口]`；真实资产 0。另注意 01 §5 SHOULD 写"音效（程序化合成优先）"，AUDIO_PLAN 以 CC0/OGG 素材白名单为主，属口径张力（P2 可接受） |
| 10 | 输入与手柄 / 键位 | 11 §7.1 鼠标/§7.2 触控/§7.3 键盘/§7.6 重绑、`CONTENT_ONBOARDING` §6（29 键位动作）、总账 F-166、UI-SCR-04/11/27 | 鼠标/触控/键盘/IME/重绑/冲突检测有；**手柄（gamepad）仅 `CONTENT_ONBOARDING` §6.4 一句"留待后续，不进入 v0.1"，蓝图 01/11 与总账均无手柄条目**（grep 无 `手柄/gamepad`） | **键鼠/触控：已文档化且有验收；手柄：仅提及（延后）** | 需在总账立"范围外/非目标（WON'T）"附录注明手柄延后；实现侧 0（输入/键位系统未编码） |
| 11 | 无障碍 / 本地化 | 11 §6.2–6.4、`CONTENT_ONBOARDING` §8（key 规范/zh-en/伪本地化 +30%/截断/WCAG）、总账 UI-SCR-26/27、PLY-25/26、NFR-45/46、ART-30/31 | zh-CN/en、字体回退链、对比度 4.5:1/3:1、色盲、减少动效、字号 100/125/150%、键盘重绑、IME、伪本地化、字幕（AUD-21） | **已文档化且有验收** | 实现 0：无 `lang/`、`help.ron`、`keymap.ron`、`theme.ron` 或 `assets/ui`；英文正文仅 key + 示例句（R4 全量未做）；OFFB-ADI 无障碍设置页无来源规格（G-7） |
| 12 | 性能 / 稳定性 / 存档兼容 | 13 章（预算唯一来源）、12 章、14/26 章、01 §3、R0 C-04；总账 NFR-10…24/33/38/39、F-132…F-142、F-172…176、F-185 | 单步 512²≤2/4ms、1024²≤4/8ms、2048²≤8/16ms、压力≤12/24ms；渲染 60/30 FPS；UI≤1 ms；内存/存档体积（默认档 1024²≤8 MiB）；确定性 L1–L3；`world_hash`/`StateHash` 节奏；跨平台；迁移与 18A 压缩；健壮性/不静默 | **已文档化且有验收** | 风险：**NFR 47 条无状态列**；GATE-03/05/06/08/09/10/11/12 未在 main 激活（依赖真实 driver 与集成）；`wb_save` 有核心模块但未接真实环节；F-133 自动存档时间轮未接、F-185 压缩未验证、F-134 样例档 CI 未建；`wb_data` 仍直接依赖 `blake3 = "=1.8.9"`，与 `wb_core::blake3` 单源口径冲突（M-14/NFR-24 未闭环） |
| 13 | 多人与 Mod / 创意工坊 | 23 章（联机/Mod/钩子 H01–H19）、24 章 LLM 可选；总账 PLY-20/21/22、F-128…131、UI-SCR-13/20、F-180 | 联机标准锁步（P2 SHOULD）；Mod overlay 五阶段/补丁/事务/`mod_data` 段 20/`patches` 段 19；热重载；LLM 仅叙述层默认关；**Steam 创意工坊明确列入"不做"（23 章 L1317）** | **已文档化且有验收（可选 P2）**；创意工坊=已文档化为不做 | 实现：`wb_mod`/`wb_net` 分别有未合分支（i2-wbmod P1×2 待修、i3-wbnet P1×3 待修/裁）；`wb_narrative` `[待合]`（已合 ec15ce0，LLM 可选）；创意工坊/大厅/账号为明确不做；需在总账 WON'T 附录登记 |
| 14 | 教学 / 新手引导 | `CONTENT_ONBOARDING_TUTORIAL`（FHE/ONB-01…12/帮助 8 节 50 条/toast 20 条/51 tooltips/12 NarrativeLog 模板/ONB-T01…T22）、总账 UI-SCR-14/15、F-168、PLY-02…04/23/24、NFR-46 | 12 步非模态引导、可跳过/重开、不冻结世界；帮助/toast/bark/提示条/拒绝原因文案；新手预设 1024²/3271/初火界/预热 150；FHE B0–B9 节拍 | **已文档化且有验收** | 全部 `[缺口]`；依赖 UI-SCR-14/15 与 `onboarding.ron`（在 `feat/i6-content` 分支）；ONB-T01…T22 全部 `[未运行]`；外部 5 人 FHE 试玩无记录（G-8） |

### 2.2 总账自身的完整度与结构性问题（严格审计）
1. **覆盖完整性**：31 页 + 186 F + 40 ART + 28 AUD + 30 PLY + 47 NFR 均连续、无重号、列数一致（脚本核验：F 186 行 8 列、无缺号；ART 40、AUD 28、PLY 30、NFR 47 均连续）。共 362 条编号需求。
2. **章节标题范围错误（P2）**：§2.3 标题写 `ECO（F-23…F-40）`，实际表格 F-23…F-36（14 条；F-37…F-40 属 LIFE）；§2.8 标题写 `POL（F-83…F-96）`，实际 F-83…F-95（13 条；F-96 属 WX/PWR）。§2.x 汇总表本身是对的（ECO 14、POL 13），属标题笔误。
3. **NFR 表无状态列（P1）**：§6.1 表头为 `编号 | 类别 | 要求 | 来源 / 验收`，47 条均无状态/里程碑/证据列；与 §8.1"状态取值唯一 5 态、每行状态 ∈ 5 态"及 §8.2 建议门禁"解析本文件…每行状态 ∈ 5 态"矛盾（门禁对 NFR 不可执行）；§7.1 只给"约 18 条门禁已在 main 生效"的概述，无法逐条核验。
4. **§7.1 汇总与正文行状态不一致（P1）**：§7.1 写 UI `3 [已实现-最小] + 4 [待合] + 24 [缺口]`，但 §1 逐页统计为 `0 + 5 [待合] + 26 [缺口]`（06/12 正文标 `[缺口]`、08 标 `[待合]`）；ART §7.1 写 6 待合/34 缺口，正文逐行统计是 4 待合（02/10/11/26，ART-33 混合）/36 缺口。建议汇总计数由脚本从行生成而非手写。
5. **缺"明确不做 / 范围外（WON'T）"附录（P1）**：01 §4 WON'T（3D/透视、商业素材、模拟内核依赖渲染、联机/Mod/LLM 非 MUST 等）与 23 §1317 明确不做（Steam 创意工坊/大厅/账号/中继）、`CONTENT_ONBOARDING` §6.4 手柄留待后续、01 §5 MAY（云存档/成就）未在总账立"非目标/范围外"清单；后续审计或排期容易把"明确不做"误判为缺口，或把 MAy 当成必做。
6. **MUST/里程碑/多态用词**：F-183/F-184（SHOULD/MAY）与后置项多用 `[缺口]`，§8.1 定义的 `[延后]` 态几乎未用（只散在说明文字），状态词不统一。
7. **来源缺口待回填（G-1…G-10）**：G-1 影响 UI-SCR-01/02/03/11/12/13/21/22/24/25/26/27/28/29 共 14 页的布局权威；G-2 联机大厅无 UI 布局；G-4 故事导演卡无 UI 规格；G-5 `AnimEventKind` 缺 `Death`；G-6 图标/键位补录；G-8 实机试玩无记录；G-9 状态文件滞后；G-10 旧计数。已写 INBOX 1 条，但 owner 章未回填。
8. **文件治理**：v2.0 尚未提交入库；`GAME_DEV_REQUIREMENTS-SUMMARY.md`/`game-dev-requirements-log.md` 为未跟踪文件；巡检期间文件中间态（`<!--APPEND-->`）若被 `audit_blueprint` 打分可能产生噪声，需尽快 commit。

---

## 3. 覆盖矩阵与缺口（含 U40 真可玩闭环逐步检查）

### 3.1 需求族 × 实现状态 × 验收证据 × 缺口等级矩阵

缺口等级口径：**P0** 阻塞 V0 可玩闭环；**P1** V1 必备/可玩性加强；**P2** 打磨；**P3** 可选/后置。

说明：下表"实现状态"以 **main `d422a0c`（2026-12-17 21:30 快照）** 为准，括号内注明已合 commit 或未合分支；"验收证据"指 main 上可复跑或已留痕的证据。

| 需求族（条目） | 蓝图出处 | main 实现状态 | 分支/在飞 | 验收证据 | 缺口等级 |
|---|---|---|---|---|---|
| 世界生成 F-01…F-04/07/08/10（三档生成/17 步/生境/热层/金值/资源） | 03；01 W1–W2 | `[已实现-最小]`（`85801d1` wb_world::gen） | — | wb_world gen 测试/金值/bench；`I6_WORLDGEN_REPORT.md` | 已实现最小；**未接线 P0** |
| F-05 生境过渡渲染 / F-09 编辑 / F-11 预览 / F-12 种子 DSL / F-13 元数据 / F-06 预热 / F-14 4096² | 03；10 | `[缺口]`（F-09 已合 `d422a0c`）；F-11/12/13/06 缺口；F-14 延后 | i1-wbedit 已合；i6-seedshare-v2 worktree 未提交 WIP | 无 | F-05/F-06/F-11/F-13 **P0**；F-12 **P1**；F-14 **P3** |
| 元素/CA F-15…F-22 | 19；R0 | F-15…18/22 `[已实现-最小]`（`410b7f1`）；F-19 ElemOp / F-20 GPU 视觉 / F-21 元素视觉 `[缺口]` | — | wb_world::elem 测试；I1_WBELEM_REPORT | F-19/F-21 **P1**；F-20 **P2** |
| 气候/生态/演化 F-23…F-36 | 04；16 M2/M4 | F-23/24/25/26/32/34/35 `[缺口]`；F-27/28/29/31 `[待合]`（i6-eco 未合；i6-content 未审）；F-30/36 `[已实现-最小]` | i6-eco（P1×3）、i6-content（未审）、content-batch2（未审） | 仅分支测试/bench；`--eco-run` 不存在 | 运行期气候/火/水/演替 **P1**；eco-run/进化 Lab **P2** |
| 个体/家庭 LIFE F-37…F-56 | 06 | F-41/42/47/49…52 `[已实现-最小]`（`e557e4f`）；F-43/44 `[待合]`（i3-wbai 已合 `a74f142`，状态待更新）；F-54 `[部分待合]`；F-45/46/48/53/55/56 `[缺口]` | wb_sim::ai 已合；story 已合 `4d45329` | wb_sim life/ai 测试 | 感知/决策接线 **P0**；避险/健康-天气耦合 **P1**；外观变体 **P2** |
| AI/Job/调度 F-57…F-67 | 02/05/07；R0 | F-57/58/63/64/65 `[已实现-最小]`（`7fe50bf` 等）；F-59/60 已合 `a74f142`；F-61/62/66/67 `[缺口]` | — | wb_sim 单测；pipeline_smoke | F-61/62（Job/匹配）**P0**；F-66/67 LOD/积分 **P2** |
| 寻路 F-68…F-74 | 09 | 全部 `[已实现-最小]`（`a7c7d46`） | — | wb_path 测试/bench | 已实现最小；未接线 P0（同闭环） |
| 经济 F-75…F-82 | 07/08 | F-76/77/78/79 `[已实现-最小]`（`68ad7c2`）；F-75/80/81/82 `[缺口]` | i6-content（goods/recipes 表）未审 | wb_sim::econ tests/bench | F-75/F-80/F-82 **P1**；F-81 待裁 **P2** |
| 聚落/政权/外交/战争 F-83…F-95 | 08 | 主体 `[待合]`（`feat/i6-poli` `5fd73ee` P1×1 待修）；F-90…94 `[缺口]` | i6-poli 未合 | 仅分支测试 | F-83/85/86/95 **P1**；F-87…93 文化/信仰/王朝 **P2** |
| 天气/灾害/神力/神话 F-96…F-112 | 21 | 全部 `[缺口]` 或 `[待合/进行中]`（i6-wx `a8074d7` P1×2 待修；powers 52 条在 i6-content） | i6-wx、i6-content | 仅分支测试 | F-96…105/111 **P0**（玩家干预）；F-106…110 **P1** |
| 历史/叙事 F-113…F-122 | 22 | 已合 `4d45329`（story：EventLog/chronicle/observer/importance/Sift）；F-120/Director、F-121 D-lite `[缺口]` | — | wb_sim story 58 测试 | 数据已合；UI-SCR-09/17 未编码 **P1** |
| Mod/数据 F-123…F-131 | 23；20 | F-123/124 `[已实现-最小]`（`5e37b6e`）；F-125 `[待合]`（i6-content 未审）；F-128/130 `[待合]`（i2-wbmod P1×2 待修）；其余 `[缺口]` | i2-wbmod | wb_data 测试/bench；wb_mod 分支测试 | F-126/127 **P2**；F-128…131 **P2**（C6） |
| 存档/回放/确定性 F-132…F-142 | 12 | F-132/133/134/135/136/138/139/140 `[已实现-最小]`；F-137 撤销 `/` F-141 时间轴 / F-142 分支 `[缺口]` | i6-timeline（旧基线分支）；i6-pipeline-roundtrip（旧基线测试分支） | wb_save 测试；`d99793a` headless CLI（Toy） | F-133/135/185 **P1**；F-137/141/142 **P2** |
| 渲染/相机/缩放/光照/动画 F-143…F-158 | 10/25 | F-143/144/145/146/147/149/150/154 `[待合]`（`4122a55` 已合，状态待更新）；F-148/151/152/153/155/156/157/158 `[缺口]` | — | `tests/screenshots/i5_wbrender.png`（361,610 B，DemoWorld 128×128、991 实例、2 draw calls）；wb_render 94 测试 | F-148 缩放/全景 **P1**；F-151/152 天气/灾害视觉 **P2**；F-155 截图矩阵 **P1**；F-157 拾取 **P1** |
| 音频 F-159…F-162 | AUDIO_PLAN | 已合 `5bc164b`（wb_render::audio 纯数据/状态机）；**wb_app 未接 kira** | — | audio 39 测试/bench；`audio_run{1..3}.txt` | kira 接入与资产 **P1**；AUD-26 **P0 边缘（D40 画面/听觉完整度）** |
| UI/UX F-163…F-168 | 11 | 全部 `[缺口]` | — | 无 | **P0**（P0 页面）/ **P1**（P1 页面） |
| 无头/基准/CI F-169…F-174 | 14/26 | F-171/172/173 `[已实现-最小]`（仅 scenario/bench + ToyDriver）；F-169/170/174 `[缺口]` | i6-realdriver worktree 有未提交 `real_driver.rs` + 8 处改动 | `.github/workflows` 骨架；`I4_WBHEADLESS_REPORT` | 真实 driver + CLI 全集 + verify **P0** |
| 平台/发布 F-175…F-180 | 16 V4 | 全部 `[缺口]` | — | 无 | **P3**（V4 前） |
| 页面 UI-SCR-01…31 | 11；总账 §1 | 0 页编码；`wb_app` 仅 I5 DemoWorld 截图 | — | `tests/screenshots/i5_wbrender.png`（非真实世界） | P0 页面 10 个（01/02/03/04/05/06/08/12/15/17）；P1 页面 12 个；P2 页面 9 个 |
| 美术 ART-01…40 | 10/25 | 0 条实装；ART-02/10/11/26/33 部分待合（需同步状态） | — | 无真实资产 | A1 必要项（ART-01/03/04/08/16/19/22/30）**P0**；其余 **P1–P2** |
| 音频 AUD-01…28 | AUDIO_PLAN | 27 `[待合]`（数据/状态机在 main）；AUD-26 `[缺口]`（kira→wb_app） | — | `wb_render::audio` 39 测试 | AUD-26 **P0 边缘/P1**；真实资产 **P1** |
| 玩法 PLY-01…30 | 01/16/26/FHE | 0 条已通过；28 `[缺口]` + 2 `[待合]`（联机/LLM 可选） | — | 全部 `[未运行]` | PLY-01…09 **P0**；PLY-10…13/17/23/24/26/27 **P1**；其余 **P2** |
| 非功能 NFR-01…47 | 多章/R0 | 门禁在 main 部分生效（fmt/clippy/test/deps/unsafe 等）；**无逐条状态列** | — | `docs/TOOLCHAIN_COMPLIANCE_REPORT.md`；CI 骨架 | NFR-01/02/03/05/08/20/24/37/38 **P0–P1**；其余随功能 |

### 3.2 U40「真正能玩」闭环八步逐项缺口表

| 步骤 | D40 判据 | main 现状（证据） | 缺什么（P0 缺口） | 等级 |
|---|---|---|---|---|
| ① 新游戏 | 启动 → 主菜单 → 新世界创建（种子/尺寸/模式） | `wb_app` 无菜单/新游戏页；`parse_args` 只有 `--screenshot/--frames/--zoom/--seed/--smoke`（`crates/wb_app/src/lib.rs`、`main.rs`）；UI-SCR-01/02/03/29 `[缺口]` | 页面模块、参数→生成意图、预设/模式（F-37/38）、`wb_data` 预设加载 | **P0** |
| ② 生成世界 | 新游戏触发 `wb_world::gen` 17 步并进入 WorldView | `wb_world::gen` 在 main（`85801d1`），但 `wb_headless` 无 `gen`/`map-preview` 子命令（`cli.rs` USAGE 只有 scenario/bench/list/version）；`wb_app` 用 `DemoWorld` 128×128 程序化地形，不依赖 `wb_world`；无火种开局布置（F-37）、无 spin-up 150（F-06） | 生成入口接线、开局布置、预览、错误/拒绝提示 | **P0** |
| ③ 看到画面 | 真实生成世界渲染 + 相机缩放/平移 + HUD | `wb_app` `bevy_view`（默认关）渲染 DemoWorld 128×128：程序化 512² 图集、991 实例（900 瓦片+91 实体）、2 draw calls、过绘 1.051×；截图 `tests/screenshots/i5_wbrender.png`；无输入处理、无 `bevy_ui`、无字体、无真实图集 | 真实地形/精灵/图集/字体、HUD 骨架、相机/输入、"第一屏"接真实 WorldView | **P0** |
| ④ 时间流动 | 模拟 8 阶段在真实世界跑起来，固定步驱动 | main **没有任何装配入口**：无 `Simulation`/`WorldSim`/`GameWorld` 结构；`wb_sim` 只有 Scheduler/econ/life/ai/story 模块；`wb_headless` 仍 `ToyDriver`（`driver.rs:3-5` "待 wb_sim 合并后新增适配器"）；`i6-realdriver` worktree 有未提交 `real_driver.rs`（8 处改动）未进任何分支/任务表 | 真实 `SimDriver`、世界+sim 装配、`wb_app` 固定步/快照桥（与 `wb_api::ViewSource` 对接） | **P0** |
| ⑤ 生物活动 | content/ 生物 + AI 在画面中可见活动 | `content/` 不在 main（i6-content `0f4eb17` 未审、content-batch2 `6aeb924` 60 物种未审）；main 无 `content/` 目录；`wb_data` 无 CLI、无运行时调用方（`wb_headless` 仅 `use wb_data as _;`）；`wb_sim::econ/life/ai` 无调用方；`wb_world::ecol` 在未合分支；`wb_app` 实体为 160 个 demo 个体 | content 加载与校验接入、sim/world 装配、渲染真个体与动画（F-154/F-104/F-45） | **P0** |
| ⑥ 玩家干预 | 至少一个神力/命令生效并有可见反馈（预览/回执/动画/声音） | `CommandKind` 只有 `Power(PowerOp)`（`wb_api/src/command.rs:43-46`；无 Pause/Step/Speed(n)/Undo/Spawn 变体）；`PowerHandler` 仅 trait，无实现；`powers.ron` 52 条在 i6-content 分支；i6-wx 未合；无 UI 神力面板（UI-SCR-05）；无回执 toast/FxEvent 消费 | 命令变体补全、`PowerHandler` 实现、`resolve` 预览=执行、示范 12 神力、`Receipt`/`RefuseReason`/撤销、UI 面板与反馈 | **P0** |
| ⑦ 存读档 | wb_save 往返 + 读回继续跑 | `wb_save` 核心在 main（TOC/迁移/replay/world_hash/hash）；但 `wb_headless` 仅 `use wb_save as _;`，无引用；无自动存档时间轮接入；无 UI-SCR-12/21；无真实 driver 往返；i6-pipeline-roundtrip 只有旧基线测试分支 | driver 层 save/load 接入、自动存档（`SYS-0078`）、存档/读档页与世界画廊、18A 压缩验证 | **P0**（UI/接线）/ **P1**（压缩/样例 CI） |
| ⑧ 连续游玩循环 | 可反复游玩、不崩、哈希一致、可截图/录屏 | 目前不存在"一次完整游玩"：无主循环、无真实世界、无 UI、无存档往返证据；V0–V4 全部 `[未运行]`（26 §1.2、PLY-05/30） | V0 垂直切片集成分支 + 端到端场景（`v0_slice`/`first-minute`/`first-accident`/`first-year`）+ 截图矩阵 + 审校"整体可玩"判定 | **P0** |

**结论**：8/8 步均未打通；其中"步骤 ④ 时间流动"与"步骤 ① 新游戏"是两个最根本的断点（没有装配者/没有入口），"步骤 ② 生成世界"与"步骤 ③ 看到画面"是"有零件没接上"，"步骤 ⑤/⑥/⑦"同时缺内容加载、交互与 UI，且依赖未合分支。

### 3.3 "只有模块/demo/bench、未接入游戏主循环"清单（demo-not-integrated）

**main 上已合但无游戏主循环调用方的模块（以 `d422a0c` grep 证据为准）**：
1. `wb_world::gen`（17 步生成，`85801d1`）—— `wb_headless/src`、`wb_app/src` 中无 `wb_world::gen`/`generate(` 调用；`wb_headless` 仅 Cargo 依赖声明；只被自身 examples/tests/bench 调用。
2. `wb_world::edit`（`d422a0c`，i1-wbedit）—— 刚合入，`wb_app`/`wb_headless` 未调用。
3. `wb_sim::econ`（`68ad7c2`）、`wb_sim::life`（`e557e4f`）、`wb_sim::ai`（`a74f142`）、`wb_sim::story`（`4d45329`）—— `wb_headless/src`、`wb_app/src` 中无 `step_economy`/`tick_life`/`ai::` 调用（grep 0 命中）；无 `Simulation` 装配者。
4. `wb_sim` 调度件（`budget`/`schedule`/`timewheel`/`command`/`freq`）—— 只在自身测试/bench 运行。
5. `wb_path`（`a7c7d46`）—— 无外部调用方；只被自身 tests/bench 使用。
6. `wb_data`（`5e37b6e`）—— 仅在自身 examples/bench 加载示例数据；`wb_headless` 仅 `use wb_data as _;`；main 上 `content/` 为空/不存在；无 `validate-content` CLI。
7. `wb_save`（`1736fc8`）—— `wb_headless` 仅 `use wb_save as _;`；`wb_sim`/`wb_app` 不依赖/不调用；`ReplaySim` trait 只有测试实现。
8. `wb_narrative`（`ec15ce0`）—— 无调用方（wb_app/wb_headless 不依赖）。
9. `wb_render`（`4122a55`；含 13 模块 + audio `5bc164b`）—— 仅 `wb_app::DemoWorld` 用到 `camera/tiles/instance/layer/palette/lighting/shaders` 子集；`anim/quality/ui/atlas/audio` 在 `wb_app` 中无引用（`wb_render::ui` 的 `UiLayout` 等在 `wb_app/src` grep 0 命中）；audio 无 `AudioBackend` 真实实现（只有 `NullBackend` 记录型占位）；无 kira/`bevy_kira_audio` 依赖。
10. `wb_app` 自身—— `bevy_view` 为可选 feature（默认关），仅渲染 `DemoWorld`（128×128、160 假实体、程序化图集）并保存截图；无输入系统、无 `bevy_ui`/`bevy_text`、无模拟线程、无存档/读档、无音频。

**未合分支上的模块（不算"主循环内"，也不能计入可玩进度）**：`feat/i6-eco`（`wb_world::ecol` 生态）、`feat/i6-poli`（`wb_sim::poli`）、`feat/i6-wx`（`wb_sim::wx` 天气/灾害）、`feat/i6-content`（`content/` 内容包）、`feat/content-batch2`（60 物种）、`feat/i2-wbmod`（`wb_mod`）、`feat/i3-wbnet`（`wb_net`）、`feat/i1-wbhash`（`wb_world::hash`）、`feat/i5-atlas`（`wb_render::atlas`）、`feat/i6-timeline`（`wb_save::timeline`）、`feat/i6-pipeline-roundtrip`（整链集成测试）、`feat/i6-baseline`（基准文档）。

**只存在于 worktree 未提交的 WIP（看板/报告不可见，风险最高）**：`i6-realdriver`（`crates/wb_headless/src/real_driver.rs` 未跟踪 + 8 处改动，是 V0 的关键依赖）、`i6-seedshare-v2`（`crates/wb_world/src/gen/seed_share/` 未跟踪）、`i6-perf-regress`（`tests/perf_regression.rs` + `docs/benchmarks/` 未跟踪）、`i1-wbhash`（171 处脏改动）。

### 3.4 缺口统计（按等级）
- **P0 缺口族（阻塞 V0 可玩）**：V0 集成/真实 driver/第一屏/新游戏+生成入口/神力全链路/内容加载与 sim 装配/07 章劳动建造物流/真实美术与音频 MVP/页面 MVP/`verify` 与 CLI 全集（约 9 族，覆盖 60+ 条 F/UI/ART/AUD/PLY/NFR 条目）。
- **P1 缺口族**：观察器/面板/图层/图标注册表/帮助 toast；小地图/全景/连续缩放；存读档 UI/世界画廊/自动存档/18A；音频资产与 kira 接入；运行期气候/风/季节/火/水/演替；编年史/百科页与通知中心；设置/无障碍/本地化/首次运行/崩溃恢复；新手引导；状态台账与文档同步；WON'T/范围外附录。
- **P2**：Mod 管理/调试面板/时间轴+分支/多人大厅/剪辑/成就/编辑器；聚落文化信仰语言王朝内容与结算；截图矩阵 72 张全量；发布打包；NFR 缺项。
- **P3/后置**：4096² 大档评估、If-世界 P1、回放剪辑 P2、云存档/成就 MAY、手柄（明确留待后续）、Steam 创意工坊（明确不做）。

---

## 4. 优先级与资源错配（对照 U37/U40）

### 4.1 当前在飞/计划任务盘点（快照 21:30）
- `impl_tasks.csv`（21:27 版，28 行）：merged 17、review_conditional 4（i1-wbhash、i2-wbmod、i6-poli；另 i3-wbai 行已于 21:25 更新为 merged `a74f142`）、done_pending_review 3（i1-wbedit→已合 `d422a0c`、i6-eco、i6-content）、in_progress 1（i6-wx，但分支已有 `a8074d7` 实现与审校）、done 2（I0-docs、review-i0）。
- `queue.md`：末段有「2026-12-18 待办登记（U38/D38 架构分层与扩展性审计/门禁）」「常设巡检（U39/D39）」「V0 垂直切片（U40/D40）」三节；**V0 是唯一一条复选项**，无任务编号、无 owner、无依赖拆解、无验收脚本；`T-next-01…16` 未出现在 `queue.md`/`impl_tasks.csv`（grep 0 命中）。
- `game_merge_status.md`（20:57 版）：main 记 `e557e4f`、未合 17 个——与快照 `d422a0c`、未合 12 个严重滞后（8 次合并未反映，见 G-R1-P1-01）；且其 `§1 未合分支` 把 i5-atlas、i6-timeline、i6-pipeline-roundtrip 记为"已合并/占位"，实为基于旧基线的未合分支（各自 1 个独特 commit）。
- worktree：32 个中 5 个脏（`i1-wbhash` 171、`i1-wbedit` 11（已合后的残留）、`i6-realdriver` 8、`i6-seedshare-v2` 2、`i6-perf-regress` 2）。其中 `i6-realdriver` 是实现 V0 闭环最直接的代码，却未提交、未入分支、未入任务表。

### 4.2 一致的部分（肯定）
- 巡检窗口 21:13–21:30 连续合并 6 个分支（i5-wbrender、i3-wbnarrative、i6-audio、i3-wbai、i6-story、i1-wbedit），方向与 V0 所需模块吻合：`wb_render`+`wb_app` 骨架（第一屏基础）、`wb_sim::ai`（决策）、`story`（编年史/观察者数据）、`wb_world::edit`（神力地形笔刷基础）、`wb_narrative`（可选）。
- 总账 §7.5 的 `T-next-01…16` 排序基本符合 D40（P0 优先：verify 入口、哈希单源、生成预热+预览、M2 气候生态、M5 劳动建造物流、wx+神力、poli+story 合并、第一屏、A1 美术、V0 场景；P1：HUD、检查器、小地图、存档 UI、kira、本地化/无障碍）。

### 4.3 错配与偏离（建议主进程裁决）
1. **`content-batch2`（`190b6b1`/`6aeb924`，60 物种、151 文件）在 V0b 未关闭前推进内容广度**——违反 16 章 PL-12"V0b 未关闭前不得进入全量内容广度"，且 i6-content batch1 尚未审校/合并、游戏里一个生物都看不到。**建议：暂停/冻结 batch2 的进一步扩表与审校排期，槽位让给 T-next-01/03/08/15；待 V0b 关闭后再恢复 C1 扩表。**
2. **`i3-wbnet`（联机 P2，仍需修 P1×1 + 裁 P1×2）与 `i6-baseline`（基准文档）排在 V0 关键路径之前**——联机在 01 X8/23 章为 SHOULD/可选 P2，V0 判据不含联机。**建议：降级为 V0 之后批次。**
3. **`i6-realdriver`、`i6-seedshare-v2`、`i6-perf-regress` 是 worktree 未提交 WIP**：`i6-realdriver` 是 V0 第 ④ 步（时间流动）与第 ⑦ 步（存读档）的直接前置，却不在 `impl_tasks.csv`、`queue.md`、`game_merge_status.md` 中。**建议：立刻登记任务、提交 WIP 到分支并按 runbook 派审校/合并。**
4. **`T-next-01…16` 尚未转成 `impl_tasks.csv` 正式 id 并派发**：总账 §7.5 只有建议表；`queue.md` 的 V0 仅一条复选框。**建议：把 T-next-01/02/03/08/15（闭环 P0）作为第一批正式任务派发，并在 `impl_tasks.csv` 建立 `T-next-*` 行与验收字段。**
5. **低性价比/可降级**：`i6-timeline`（旧基线 WIP，F-141/142 均为 P2/门控）、`i5-atlas`（旧基线、无审校、需人工确认）、`i6-pipeline-roundtrip`（旧基线测试分支，其价值可并入 T-next-15 的 V0 场景测试）、`feat/i6-baseline`（文档）。`content-batch2` 同理。这些可在 V0 之前不占审校/合并槽。
6. **被遗漏的高价值需求（总账已列但无任务/无派发）**：
   - UI 页面 P0 10 页（01/02/03/04/05/06/08/12/15/17）——无任何任务；
   - 新世界/开局模式与火种布置（F-37/38、UI-SCR-03/29、PLY-04）——无任务；
   - 神力全链路（CommandKind 变体、PowerHandler、示范 12 项、回执/撤销）——无任务（`i6-wx` 只含天气/灾害）；
   - 07 章劳动/建造/物流（F-46/61/62/181/182）——无任务（E2-07 已连续两轮报告）；
   - 真实美术资产 A1 与 `pack_atlas`/`check_art`/`artqa`——无任务；
   - 音频 kira 后端接入 + 首批音频——无任务（只有数据层已合）；
   - 教程/ONB/帮助/toast/本地化/无障碍/崩溃恢复——无任务；
   - `verify` 一键脚本与 CI 10 阶段（F-172/NFR-37）——无任务（`.github/workflows` 骨架在，无 `scripts/`）。
   - 以上恰是 T-next-01/03/06/08/09/10/12/13/14/16 的内容——说明"总账已提出，但派发链尚未闭合"。

---

## 5. 可维护性 / 可替换性需求（NFR/ARCH）审计

### 5.1 已覆盖（好）
- **分层与依赖单向**：NFR-05/06/07、ARCH §6.2 依赖方向（`wb_core ← wb_api ← wb_data/wb_world ← wb_sim ← wb_save/wb_headless/wb_render/wb_app`）与 R0 `C-03/CRATE-*`/`GATE-02` 一致；实测 main 的 `wb_sim`/`wb_render`/`wb_app` Cargo 依赖未越界（`wb_render` 仅 `wb_core`/`wb_api`；`wb_app` 仅 `wb_core`/`wb_api`/`wb_render` + 可选 bevy）；`wb_sim` 不含 bevy/wb_net/wb_mod/wb_narrative。
- **接口/适配层 trait 已有**：`wb_api::{WorldView, ViewSource, PowerHandler, HookHost, SectionWriter, SnapshotSource, SaveSectionProvider}`、`wb_render::audio::backend::AudioBackend`、`wb_narrative::provider::NarratorProvider`、`wb_save::replay::ReplaySim`。渲染后端无单独 trait（Bevy 只在 `wb_app` optional feature），存储 I/O/Mod 加载无 trait。
- **数据驱动与内容解耦**：NFR-04/06、ARCH 内容/表现解耦；`wb_data` 已合 main 且 RON 加载/校验/索引/`content_hash` 有测试；`content/` 不在 main（i6-content 未合），`wb_mod` 未合。
- **代码质量门禁**：NFR-03/26/27/35/42、`#![forbid(unsafe_code)]`、默认 feature 零第三方依赖、fmt/clippy/test 在 main 门禁通过（`TOOLCHAIN_COMPLIANCE_REPORT.md`、各 merge report）。
- **追踪/治理**：总账 §8（编号规则、状态 5 态、双向覆盖矩阵、更新协议、G-1…G-10）、`ARCH_HEALTH_PATROL.md` 7 类巡检制度、`queue.md` 架构审计/审校门禁待办。

### 5.2 缺口（P1/P2）
1. **NFR 无逐条状态与证据列**（P1）：47 条 NFR 不可逐条判定；§8.2 的"每行状态∈5态"脚本对 NFR 不可用。建议给 §6.1 增 `状态 | 证据 | 里程碑` 三列（至少对可门禁化的 NFR-03/10…24/26/27/36…38/45/46/47），并在 §7.1 用脚本统计。
2. **UI 模块契约/可替换契约缺失**（P1）：ARCH 写"页面各自独立 `UiPlugin`/资源/状态机，只读快照 + 唯一 Command 通道；新页面不需改模拟内核"，但 `wb_api`/`wb_render::ui` 中**没有** `UiScreen`/`UiPage`/`UiPlugin` trait、页面状态机契约、页面间路由/生命周期/焦点/模态栈/热重载接口。`wb_render::ui` 只有 `UiRect/Anchor/SafeArea/UiScale/UiLayout/PixelFontMetrics/UiInstance`（几何与字体度量）+ 预算常量；`wb_app` 无任何 `bevy_ui` 实现。结果是"便于后期大量更新修改与 UI 模块/接口维护替换"（U38 原话）目前**没有任何代码级验收物**。建议在 T-next-09 前先定义 `wb_api`/`wb_render::ui` 的页面契约（最小：`UiPage { id, enter/exit, layout, handle_input, view_model }` + 注册表 + 只读快照类型 + `UiIntent→Command` 适配器），并可加一个"替换/新增一个页面不改内核"的验收样例（对应 queue.md 架构审计待办第 3 项）。
3. **集成装配层（facade）未定义**（P1）：R0 `C-03/CRATE-13` 允许 `wb_app` 依赖 `wb_sim`（"启动/驱动单模拟线程"），但 `crates/wb_app/src/lib.rs` 头注释写"禁止依赖：`wb_sim` 内部类型、`wb_world`、`wb_save`"，且 `wb_app/Cargo.toml` 未列 `wb_sim`/`wb_save`/`wb_data`；`wb_headless` 依赖全但只有 `ToyDriver`。也就是说"谁把 `wb_world::gen`、`wb_data` 加载、`wb_sim` 线程/调度、`wb_save`、`wb_narrative`、`wb_mod` 接给 `wb_app`"没有架构裁决与边界契约。需要主进程/ARCH 审校明确：是在 `wb_app` 内新增 `fb`/`app` 装配模块并扩展依赖白名单（更新 R0 与 `GATE-02`），还是新建"装配层"模块（非独立 crate）统一做 `SimFacade`/`GameSession`。这是 V0 集成的**前置架构决策**，否则 T-next-08 会撞依赖门禁。
4. **渲染/音频/存储/Mod 可替换接口不全**（P2）：渲染后端无 trait（仅可选 feature）；存档 I/O 无存储抽象（`ReplaySim` 是测试用，不是存储 trait）；Mod 加载无 `ModLoader` trait；LLM 有 `NarratorProvider` 但无替换演练；`AudioBackend` 有 trait 但只有 `NullBackend`。NFR-07 要求"替换演练/适配层存在性检查"，尚无任何演练记录/验收脚本。
5. **NFR 缺项（建议补条目）**（P2）：
   - 测试覆盖率目标/变异测试（现只有分层与门禁绿，无量化覆盖率或"核心模块 ≥X%"门槛）；
   - 存档向后兼容窗口（如"最近 2 个正式版本可读/自动迁移，更旧明确拒绝"）——F-134 有字段级迁移与样例库，但无兼容窗口策略；
   - 模块规模/复杂度/依赖自动化治理（除 `GATE-02` 方向外，无文件行数/函数复杂度/`cargo-machete`/`cargo-deny` 类门禁）；
   - 日志/错误码/诊断包/崩溃报告规范（UI-SCR-25 有页面，无 NFR 支撑）；
   - 文案外置率/硬编码字符串扫描（NFR-46 提到字体字形覆盖与伪本地化，但无"代码中禁止硬编码 UI 文案"的静态门禁）；
   - ADR/`write-notes-like-deepseek` 决策记录的入库门禁纳入 `verify`（NFR-42 提及，但无门禁脚本）。
6. **文档同步治理**（P1）：`GAME_DEV_REQUIREMENTS.md` v2.0 未提交；`game_merge_status.md` 滞后 8 个合并；16 §1.6 过期（E2-03）；`impl_tasks.csv` 缺 11+ 在飞任务（E2-04）且缺 worktree/branch/review/tag 列；`merge-i6-story`/`merge-i1-wbedit` 报告未落盘；`ARCH_HEALTH_PATROL_LEDGER.md` 与 `synthesis/ops/patrols/` 未创建。建议把这些纳入每轮 state-steward 的必跑清单与 `verify` 一致性脚本（见 §7）。
7. **其他口径注意**：`wb_data` 仍直依赖 `blake3 = "=1.8.9"`（`crates/wb_data/Cargo.toml:22`），`wb_save::blake3`、`wb_world::gen::hash` 仍为独立实现，与 NFR-24（哈希单源 `wb_core::blake3`，M-14）冲突——属 F/G 线交叉项，已记录待 T-next-02 关闭；`wb_world::gen::hash` 注释称"零外部依赖、待替换 blake3 并重录金值"。

---

## 6. 问题清单（P0 / P1 / P2）

> 编号 `G-R1-xx`；证据给到文件/行/commit/分支；影响与建议验收方式并列。

### 6.1 P0（8 条）

| 编号 | 问题 | 证据 | 影响 | 建议补的需求条目 / 派发任务 | 验收方式 |
|---|---|---|---|---|---|
| G-R1-P0-01 | **真可玩闭环 0/8 步打通**：main 无世界+模拟装配入口，无真实 SimDriver，`wb_app` 仅 DemoWorld，`wb_headless` 仅 ToyDriver | `crates/wb_headless/src/driver.rs:3-5`（"wb_sim/wb_save 尚未合并…ToyDriver"）；`crates/wb_app/src/lib.rs:8-15,41-44,185-196`（DemoWorld 128×128、160 实体）；grep main 无 `pub struct Simulation`；`impl-review-i4-wbheadless`；`GAME_DEV_REQUIREMENTS.md` E-2/P0 表 §7.4 | 无法证明"游戏能玩"；D40 红线失守；所有 V0–V4 用例 `[未运行]` | 新增需求/任务 `i6-v0-slice`（T-next-15）+ `i6-realdriver` 提交与审校（worktree 已有 `real_driver.rs`）；PLY-01/05 挂到具体任务 | 一条命令产出 `trace/events/metrics/screenshots/asserts/manifest`；30 分钟连续游玩录屏；独立审校"整体可玩"签字 |
| G-R1-P0-02 | **UI 页面 0/31 编码；wd_app 未启用 bevy_ui/bevy_text；无 UiPlugin/页面契约** | `GAME_DEV_REQUIREMENTS.md` §1（31 页：26 `[缺口]` + 5 `[待合]` 仅数据侧）；`crates/wb_app/Cargo.toml` features 列表无 `bevy_ui`/`bevy_text`；`wb_app/src/main.rs` grep `bevy_ui\|UiLayout\|HUD\|Panel` 0 命中；`wb_render/src/ui.rs` 仅几何/字体度量 | 玩家不能新游戏/操作/查看；可玩性=0；画面要求高无从谈起 | 派 T-next-08/09/10/12（第一屏+HUD+检查器/帮助+存档 UI）；补 UI 页面契约（见 G-R1-P1-09）；在 `wb_app` 增 `bevy_ui`/`bevy_text`（按 TOOLCHAIN 授予表登记） | 截图矩阵 P0 页面可交互；`hud_does_not_overlap_in_six_viewports`；六视口截图；`R-18/19/20` |
| G-R1-P0-03 | **玩家干预链路无实现**：`CommandKind` 仅 `Power(PowerOp)`；`PowerHandler` 无实现；`powers.ron` 在未合分支；i6-wx 未合 | `crates/wb_api/src/command.rs:43-46`；`wb_api/src/power.rs:140`（trait only）；grep `impl PowerHandler` 0；`feat/i6-content`/`feat/i6-wx` 未合 | 第 ⑥ 步"玩家干预"无法发生；UI-SCR-05 无数据；F-98…111、PLY-13 全 `[缺口]` | T-next-06（wx+PowerOp）、T-next-03（放置）；扩 `CommandKind` 变体 `Pause/Step/Speed(n)/Undo(n)` 等并同步 R0 变更；实现示范 12 神力 | `T-PW-01…14` 子集；预览=执行同源单测；`Receipt`/`RefuseReason` 断言；截图/回放 |
| G-R1-P0-04 | **世界生成→游戏未接线**：`wb_world::gen` 在 main 但无调用方；`wb_headless` 无 `gen`/`map-preview`；火种开局/预热/spin-up 无实现 | `crates/wb_headless/src/cli.rs:71-125`（USAGE 仅 scenario/bench/list/version）；grep `wb_world::gen\|generate(` in headless/app 0；F-06/11/37/38 `[缺口]` | 第 ①② 步"新游戏→生成世界→看到"缺失；V0 三剧本无法起跑 | T-next-03（`m1-gen-spinup-preview`）；PLY-04/06；F-06/11/37/38 | `wb_headless gen --seed 3271 --size 1024` 出金值+预览 PNG；火种布置 DNA 断言；`R-01/03/04` |
| G-R1-P0-05 | **内容/生物活动链路断**：`content/` 不在 main；`wb_data` 无运行时加载/CLI；`wb_sim::econ/life/ai/story` 无调用方；`wb_world::ecol` 未合 | `git ls-tree main -- content` 空；`crates/wb_headless/src/lib.rs:85`（`use wb_data as _;`）；grep `step_economy\|tick_life\|wb_sim::ai` in headless/app 0；`feat/i6-content`（未审）、`feat/i6-eco`（未合）；F-28/125 `[待合]` | 第 ⑤ 步"生物活动"不可见；"数百生物×数万规则"目标无落地入口 | 先审校合并 i6-content（batch1 41 物种+52 神力+规则+onboarding）；T-next-03/05/15；定义 `wb_data` 加载→sim 的装配布线 | `wb_headless validate-content --content C0` 输出 errors=0；`--eco-run --seed 135 --ticks 10000` 无 panic/`balance_ok`；截图见生物 |
| G-R1-P0-06 | **07 章劳动/建造/物流整章无实现无任务**（custody/Job/Reservation/Blueprint/Stockpile/载具/沉没撤港） | R2-E `E2-07`（`synthesis/qa/r2-group-e-impl-readiness.md`）；`GAME_DEV_REQUIREMENTS.md` F-46/61/62/181/182 全 `[缺口]`；§7.4 P0 表"07 章劳动/建造/物流"；无任何分支/worktree 做此章 | RimWorld/DF 式"采集→搬运→入仓→建造"核心循环缺失；M5 主链断；H5/C2/C3 必做项无实现 | T-next-05（`i3-m5-custody-jobs-build`）；拆 custody / Job+Reservation / 匹配 / Blueprint / 载具 子任务 | `R-09`；`SA-01…08`；`FT-01/02/09`；`S-02` 四阶段首房 |
| G-R1-P0-07 | **画面与音频无真实资产**：全分支无 `assets/`、字体、图标、精灵、动画帧、音频；wb_app 仅程序化图集；kira 未接入 | `git ls-tree -r --name-only` 各分支 `assets` 0 文件；`wb_app/src/lib.rs` `generate_atlas` 程序化 512²；`crates/wb_app/Cargo.toml` 无 kira；AUD-26 `[缺口]`；ART-01/03/04/05… `[缺口]` | D40"画面要求高…不以技术占位替代可视成品"不满足；A1 未起步 | T-next-13（A1 美术 MVP：palette/字体/人形/12 物种/2 生境/10 建筑/30 图标/6 fx + `pack_atlas`/`check_art`）、T-next-14（kira 接入+首批音频） | `palette_lint` 64 色；`art_report.html`；`tests/screenshots` 真实世界截图；`AUD-T01…T24` 子集；`--audio-null` 哈希一致 |
| G-R1-P0-08 | **V0 垂直切片没有任务化/规格化**：`queue.md` 仅 1 条复选框，无 task id/owner/拆分/验收脚本；无 `V0_PLAYABLE_SLICE.md`；`T-next-01…16` 未进看板 | `queue.md:66-70`；`impl_tasks.csv` grep `T-next\|v0-slice\|i5-first` 0；`synthesis/blueprint/V0_PLAYABLE_SLICE.md` 不存在 | 主进程无法按 D33 只看回执/看板调度；无进度度量；"每合并服务整体可玩闭环"无验收锚点 | 建 `synthesis/blueprint/V0_PLAYABLE_SLICE.md`（步骤×任务×验收命令×截图清单×DoD），把 T-next-01/02/03/08/15 注册进 `impl_tasks.csv` | 每个 V0 子任务在 `impl_tasks.csv` 有行、有 `evidence`、有合并 commit；V0 验收脚本可作为 `verify` 子命令运行 |

### 6.2 P1（10 条）

| 编号 | 问题 | 证据 | 建议 |
|---|---|---|---|
| G-R1-P1-01 | 状态文件滞后于 main：`game_merge_status.md` 记 main `e557e4f`/17 未合，实际 `d422a0c`/12 未合（8 次合并未反映）；缺 `merge-i6-story`、`merge-i1-wbedit` 报告；16 §1.6 过期（E2-03）；`impl_tasks.csv` 缺 i6-story、i5-atlas、i6-timeline、i6-pipeline-roundtrip、i6-realdriver、i6-seedshare-v2、i6-perf-regress 等行 | `stat game_merge_status.md` 20:57；`git log main` 21:30；`ls synthesis/ops/merge-*.md` 8 份；`impl_tasks.csv` 28 行；E2-03/04 | state-steward 每轮合并后自动刷新；`impl_tasks.csv` 重建为 12 列（id,milestone,title,worktree,branch,agent,status,commit,review,merged_at,tag,notes）；补合并报告；16 §1.6 随合并更新 |
| G-R1-P1-02 | 总账 v2.0 未提交、内部不一致：`§0/§7` 基线 `7ccccd7`/18 未合已过时；§7.1 计数与逐行状态不一致（UI 3/4/24 vs 0/5/26；ART 6/34 vs 4/36）；§2.3/§2.8 标题 F 范围错（F-23…F-40→F-36；F-83…F-96→F-95） | `git status`（M + ?? SUMMARY/log）；脚本统计；`GAME_DEV_REQUIREMENTS.md:424,509,443,527` | 立即提交 v2.0；修标题；§7.1 由脚本生成；把 §8.2 解析门禁脚本落到 `workspace/scripts/` 并纳入 `verify` |
| G-R1-P1-03 | NFR-01…47 无状态列/证据列，§8.1 五态规则不可执行；§7.1 "约 18 条门禁已生效"无逐条依据 | `GAME_DEV_REQUIREMENTS.md:825-871`（4 列）；§7.1 行 | §6.1 加 `状态/证据/里程碑` 列（至少门禁类 NFR）；§7.1 脚本统计 |
| G-R1-P1-04 | 总账缺"明确不做/范围外（WON'T）"附录：01 §4、23 §1317（创意工坊/大厅/账号不做）、ONBOARDING §6.4（手柄留待后续）、云存档/成就 MAY 未登记 | 01 §4；23:1317；CONTENT_ONBOARDING:622；总账 grep `创意工坊/手柄` 0 | 在总账加 §9「范围外与非目标」（含 3D/商业素材/手柄/Steam 创意工坊/云存档/成就/脚本 VM），防止误判缺口/误排期 |
| G-R1-P1-05 | 新手体验与可玩性证据缺失：ONB-01…12/帮助/toast/FHE 依赖未实现的 UI-SCR-14/15；ONB-T01…22 全 `[未运行]`；无 5 人 FHE 走查（G-8） | `CONTENT_ONBOARDING_TUTORIAL-SUMMARY.md`；总账 UI-SCR-14/15 `[缺口]`；PLY-02…04/30；G-8 | T-next-10/16；补人工走查脚本与 `docs/evidence/walkthrough/` 产物；首小时可玩性验收 |
| G-R1-P1-06 | 存档闭环未验证：自动存档时间轮未接（F-133 部分）、18A 压缩≤8 MiB@1024² 未验证（F-185 `[缺口]`）、样例档迁移 CI 未建（F-134）、无存档 UI（UI-SCR-12/21）；`wb_save` 无调用方 | 总账 F-133/134/185；grep `wb_save` in headless `use wb_save as _;`；无 `save_bytes` 基准 | T-next-12；F-133/F-185 纳入 M7 门禁（`GATE-11`）；DA-06 端到端 |
| G-R1-P1-07 | 合并队列仍是单点瓶颈与风险项：12 未合分支中 i1-wbhash（P1×5 + 171 脏文件）、i2-wbmod（P1×2）、i3-wbnet（P1×3）、i6-poli（P1×1）、i6-eco（P1×3，含 5.3 ms@512² 单 tick 尖峰）、i6-wx（P1×2）、i6-content（未审）；哈希双口径/`wb_data` 直依赖 blake3 未闭环 | `synthesis/qa/impl-review-*-SUMMARY.md`；`git worktree list` 脏状态；`wb_data/Cargo.toml:22`；NFR-24；SHARED_CONTEXT §15 M-14 | 主进程优先裁决哈希单源（T-next-02）；对各分支"3–5 行修复"优先于新任务；i6-eco 单 tick 分摊刷新作为合并前条件 |
| G-R1-P1-08 | 低性价比/偏离 V0 主线占用资源：content-batch2（60 物种，违 PL-12）、i3-wbnet（P2 联机）、i6-baseline、i5-atlas/i6-timeline/i6-pipeline-roundtrip（旧基线）在 V0 未关闭前仍占审校/合并/槽位 | `feat/content-batch2` 190b6b1/6aeb924（151 文件）；16 章 PL-12；`impl_tasks.csv`/分支清单；GAME_DEV `§7.3` 表 | 按 D40/PL-12 冻结 content-batch2 与联机；把 i6-baseline/i5-atlas 延后；V0 关闭后再恢复 C1/联机 |
| G-R1-P1-09 | 集成/可替换契约缺口：app 装配层（谁持有 sim 线程/save/data/audio/mod）无裁决，wb_app Cargo 与 R0 CRATE-13 冲突；UI 页面契约（UiPlugin/UiScreen）缺失；存储/Mod/渲染后端无适配 trait；替换演练 0 次 | R0 `C-03/CRATE-13` L483 vs `wb_app/src/lib.rs:8`；`wb_api` trait 清单；grep `UiPlugin` 0；`wb_render::ui.rs` 仅几何；NFR-07 | 在 T-next-08 前发 1 个架构裁决任务：定义 `GameSession/SimFacade` 与 `UiPage` 契约、更新 R0/GATE-02；做 1 次"新增页面不改内核 + 替换音频后端"演练并留证据 |
| G-R1-P1-10 | 可验证性缺口：`wb_headless` 缺 `gen/map-preview/longrun/replay/validate-content/fault/chaos/eco-run/--screenshot-script`；`verify` 一键与 CI 10 阶段未落地；截图仅 1 张（DemoWorld）；验收证据无法自动判定状态 | `cli.rs:71-125` USAGE；`.github/workflows` 骨架；`tests/screenshots/i5_wbrender.png` 唯一；F-169/172 `[缺口]`；E2-06 | T-next-01（`i0-verify-entry`）；每个 F 条目状态升级 `[已实现]` 必须附可复跑命令/测试 ID/截图；`verify` 对状态变更做校验 |

### 6.3 P2（6 条）

| 编号 | 问题 | 证据 | 建议 |
|---|---|---|---|
| G-R1-P2-01 | NFR 缺项：测试覆盖率/变异测试目标；存档兼容窗口（N-1/N-2）；模块规模/复杂度/依赖自动门禁；日志/诊断/错误码；硬编码文案扫描；ADR/notes 进 verify | 总账 §6.1 47 条缺上述；`ARCH_HEALTH_PATROL.md` §1 类别 C/E | 在 §6.1 追加 NFR-48…（或修订现有条目），并在 `verify` 增脚本 |
| G-R1-P2-02 | §8.2 建议的需求解析门禁脚本未落盘（编号连续/状态∈5态/F 必填列/覆盖矩阵 58 行/T-next 验收非空） | 总账 §8.2 末段（"建议纳入 verify"）；`workspace/scripts/` 无对应脚本 | 新增 `workspace/scripts/audit_requirements.mjs`，在每次总账更新/合并前跑，FAIL 阻断 |
| G-R1-P2-03 | 需求/实现口径张力：`wb_data` 仍直接依赖 blake3（与 NFR-24 单源冲突）；旧倍率口径 1×2×4× 已在 v2.0 纠正但 01/11 历史引用仍在；`AnimEventKind` 缺 `Death`（G-5） | `wb_data/Cargo.toml:22`；`wb_world/src/gen/hash.rs:3-6`；G-5 | 跟随 T-next-02 关闭；10 章 R2 补枚举或统一映射 |
| G-R1-P2-04 | 状态词不统一：F-183/F-184（SHOULD/MAY）与 4096² 等后置项用 `[缺口]` 而非 `[延后]`；`[延后]` 在 §8.1 定义但极少使用 | 总账 F-183/184/14；§8.1 | 统一使用 `[延后]`/`[范围外]`，门禁脚本校验 |
| G-R1-P2-05 | 来源缺失 G-1…G-10 未由 owner 章回填：G-1 影响 14 页布局权威、G-2/3/4/5/6/7/8 均未见回填 | 总账 §8.4；INBOX 1 条 | 派 11/23/22/10 章定点小修补（约 40–60 行），随 R2 收口 |
| G-R1-P2-06 | 手柄/控制器无正式需求条目（仅 `CONTENT_ONBOARDING` §6.4"留待后续，不进入 v0.1"）；创意工坊仅 23 章"不做" | `CONTENT_ONBOARDING:622`；`23:1317`；总账 grep 0 | 进 WON'T 附录（G-R1-P1-04），如需手柄另立 MAY 条目与验收 |

### 6.4 Top 5 最应马上补齐的需求缺口（主进程优先派发）
1. **V0 真可玩闭环集成**（G-R1-P0-01/04/08）：先派 `i6-realdriver` 提交+审校 + `i6-v0-slice` 集成任务（T-next-15），并建 `V0_PLAYABLE_SLICE.md`。
2. **UI P0 页面 MVP + Bevy UI 启用 + UiPage 契约**（G-R1-P0-02 / P1-09）：T-next-08/09/10/12；先裁决 app 装配层与 UI 契约。
3. **玩家干预全链路**（G-R1-P0-03）：CommandKind 全变体 + PowerHandler 实现 + 示范 12 神力 + 回执/撤销；先合 i6-content（52 神力）与 i6-wx。
4. **内容加载与 sim 装配（生物活动可见）**（G-R1-P0-05/06）：审校合并 i6-content / i6-eco / i6-poli / i6-wx；派 T-next-05（07 章 custody/Job/建造）。
5. **真实画面与音频 MVP**（G-R1-P0-07）：T-next-13（A1 资产 + 管线最小）与 T-next-14（kira 接入 + 首批音频）；同步合 i6-wx 握天气视觉数据。

---

## 7. 复检清单（下一轮 G 线必查指标与自动化建议）

### 7.1 复检指标（逐项带数值/状态，可对比）
1. **需求总账状态指标**：`GAME_DEV_REQUIREMENTS.md` 版本/commit/行数；362 条编号需求的状态分布（`[已实现-最小]/[待合]/[缺口]/[已实现]/[延后]/[范围外]`）；`[已实现]` 数（首轮 = 0，目标 V0 后有 >0）；NFR 是否已有状态列。
2. **需求条目与实现/任务一致性**：每条 `[已实现-最小]/[待合]/[已实现]` 是否对应 `impl_tasks.csv` 行 + `merge-*.md` + main commit（三方一致率）；`§7.3 未合分支表` 与 `git branch --no-merged main` 是否一致；`§7.1 计数` 与逐行脚本统计是否一致；16 §1.6 是否仍有过期行（E2-03）。
3. **V0 闭环 8 步进度**：逐步 PASS/FAIL 及证据（命令、截图、产物路径）；`v0_slice`/`first-minute`/`first-accident`/`first-year` 退出码与产物是否入 `docs/evidence/screens/`；独立审校"整体可玩"是否签字。
4. **P0 缺口关闭数**：本轮 P0 8 条（G-R1-P0-01…08）逐条状态（OPEN/FIXING/FIXED/WONTFIX/DEFERRED）与复验证据；关闭率目标 V0b 前 P0=0。
5. **demo-not-integrated 清单变化**：§3.3 十项（gen/edit/econ/life/ai/story/sched/path/data/save/narrative/render/audio/app）中"已接入游戏主循环"的数量；新增未接线模块数；worktree 未提交 WIP（real_driver/seed_share/perf_regression）是否已提交入分支。
6. **UI 页面数**：0/31 → 已编码页数、P0 10 页完成数、`bevy_ui` feature 是否启用、UiPage 契约是否落地、`tests/screenshots` 数量与矩阵覆盖。
7. **资产/音频**：`assets/art`/`assets/audio` 文件数；`palette_lint`/`art_report`/`AUD-T*` 结果；`wb_app` kira 接入状态。
8. **低优先/偏离项**：`content-batch2` 是否冻结（不新增内容）；`i3-wbnet`/`i6-baseline`/`i5-atlas`/`i6-timeline` 是否延后或清理；V0 是否被封为最高优先。
9. **可维护性/架构**：NFR 状态列、WON'T 附录、UiPage/SimFacade 契约、替换演练记录、`audit_requirements` 脚本是否落地并进 `verify`。
10. **台账与门禁**：`ARCH_HEALTH_PATROL_LEDGER.md` 是否建册并登记本轮 G-R1-xx；`verify_all.mjs`/`verify` 是否包含需求总账解析与 T-next 一致性检查。

### 7.2 自动化建议（可直接派给子进程实现）
- `workspace/scripts/audit_requirements.mjs`：
  1) 解析 `GAME_DEV_REQUIREMENTS.md`（处理 `\|` 转义）校验 `UI-SCR/F/ART/AUD/PLY/NFR` 编号连续、无重、列数正确、每行状态 ∈ 五态（NFR 补列后）；
  2) 对 §7.1 汇总表与逐行统计做 diff，不一致即 FAIL；
  3) 校验 01 MUST 58 行每条在覆盖矩阵有 ≥1 F 与 ≥1 用例 ID；T-next 每行验收非空；
  4) 读取 `impl_tasks.csv` 与 `git log main`，校验状态为 `merged` 的行其 `merge_commit` 是 main 祖先、未合分支列表与 §7.3 一致、worktree 脏文件清单与报告一致；
  5) 产出 `synthesis/qa/requirements-audit.json` + `-SUMMARY.md`，输出 P0/P1/P2 计数。
- `workspace/scripts/audit_patrol_ledger.mjs`：校验 `ARCH_HEALTH_PATROL_LEDGER.md` 存在且每条巡检问题有 id/category/severity/scope/finding/suggestion/owner/status/recheck，连续 5 轮无巡检/里程碑无深度巡检即 FAIL（制度 §3.7）。
- 建议纳入 `verify`/CI：`audit_requirements`、`audit_patrol_ledger`、`wb_headless scenario --run v0_slice`（占位时显式 `[未运行]` 而非通过）、`cargo run -p wb_app --features bevy_view -- --screenshot` 比对基线。
- 自动化"demo-not-integrated"检测：对 main 各 crate 的 `pub` 入口符号做反向引用扫描（`wb_world::gen::generate`、`step_economy`、`tick_life`、`wb_save::container` 等），在 `wb_app`/`wb_headless`/新集成层入口无引用即列入清单，输出 JSON 供 G 线复核。
- 建议每轮合并后自动刷新 `synthesis/ops/game_merge_status.md`（从 `git log main` + `impl_tasks.csv` + `merge-*.md` 生成）、`16 §1.6` 映射表与 `GAME_DEV_REQUIREMENTS.md §7.1/§7.2/§7.3` 状态，消除本轮 G-R1-P1-01/02 这类漂移。

---

## 8. 附录：证据索引

### 8.1 文件与行号
- `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` v2.0（192,852 B / 1109 行 / 21:22:20 / sha256 `2d59ee53972f613a`）：§0 L17–27（基线 `7ccccd7`、18 未合）、§1 L30–386（UI-SCR 01…31 + 优先级表 L378–384）、§2 L388–680（F-01…186；分组表 L657–679）、§3 L694–742（ART-01…40）、§4 L743–779（AUD-01…28）、§5 L780–818（PLY-01…30）、§6 L819–890（NFR-01…47 L823–873；ARCH L875–883；门禁 L884–890）、§7 L892–990（7.1 状态总览 L897–907；7.2 已合 L908–921；7.3 未合分支 L922–944；7.4 缺口汇总 L945–966；7.5 T-next L967–990）、§8 L992–1109（治理/覆盖矩阵/更新协议/G-1…G-10/变更记录）。
- `synthesis/blueprint/GAME_DEV_REQUIREMENTS-SUMMARY.md`（4,194 B，未跟踪）；`synthesis/qa/game-dev-requirements-log.md`（未跟踪）。
- `synthesis/ops/game_merge_status.md`（11,425 B，mtime 20:57；L4/L12 记 main `e557e4f`）。
- `synthesis/ops/merge-*.md` 8 份（i1-wbblake3、i2-wbdata、i3-wbai、i3-wbnarrative、i5-wbrender、i6-audio、i6-econ、i6-life；缺 i6-story、i1-wbedit）。
- `workspace/state/impl_tasks.csv`（21:27，28 行；merged 17 / review_conditional 3 / done_pending_review 2 / in_progress 1 / done 2 —— i3-wbai 行已 merged `a74f142`，i1-wbedit 仍 done_pending_review 但已合 `d422a0c`，i6-wx 仍 in_progress 但分支已有 `a8074d7` 与 impl-review）。
- `workspace/state/queue.md` L57–70（常设巡检/V0 待办）与 L42–56（U38 架构审计/门禁/替换演练待办）。
- `synthesis/ops/ARCH_HEALTH_PATROL.md` §1（G 线定义）、§2–§5（节奏/闭环/台账）。
- `synthesis/qa/r2-group-e-impl-readiness-SUMMARY.md` 与 `r2-group-e-impl-readiness.md`（E2-03/04/06/07、M5 无任务）。
- `synthesis/qa/impl-review-i5-wbrender-SUMMARY.md`、`impl-review-i6-audio-SUMMARY.md`、`impl-review-i6-eco-SUMMARY.md`、`impl-review-i6-story-SUMMARY.md`、`impl-review-i6-wx-SUMMARY.md`、`impl-review-i6-poli-SUMMARY.md`、`impl-review-i1-wbedit-SUMMARY.md`、`impl-review-i1-wbhash-SUMMARY.md`、`impl-review-i2-wbmod-SUMMARY.md`。

### 8.2 game 仓（只读）证据
- main 快照 `d422a0c`（21:30）；日志：`4122a55`(21:13 i5-wbrender)、`ec15ce0`(21:16 i3-wbnarrative)、`5bc164b`(21:20 i6-audio)、`a74f142`(21:25 i3-wbai)、`4d45329`(21:27 i6-story)、`d422a0c`(21:30 i1-wbedit)；tags：`impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`、`impl-i3-wbai-v1`、`impl-i3-wbnarrative-v1`、`impl-i5-wbrender-v1`、`impl-i6-audio-v1`。
- 未合 12：`feat/content-batch2`、`feat/i1-wbhash`、`feat/i2-wbmod`、`feat/i3-wbnet`、`feat/i5-atlas`、`feat/i6-baseline`、`feat/i6-content`、`feat/i6-eco`、`feat/i6-pipeline-roundtrip`、`feat/i6-poli`、`feat/i6-timeline`、`feat/i6-wx`。
- `crates/wb_app/Cargo.toml`：features 15 项，无 `bevy_ui`/`bevy_text`；依赖 `wb_core`/`wb_api`/`wb_render` + optional `bevy = workspace`（`=0.20.1`）。
- `crates/wb_app/src/lib.rs`：`DEMO_CELLS = 128`、`DEMO_ENTITIES = 160`、`DemoWorld` 实现 `WorldView`、`generate_atlas` 程序化 512²、`run_smoke`；头注释 L8 写"禁止依赖：`wb_sim` 内部类型、`wb_world`、`wb_save`"。
- `crates/wb_app/src/main.rs`：`bevy_main::run`（`App::new()` + `Startup`/`Update` 两系统、`Camera2d`、`Sprite`、`--screenshot`），无输入/无 UI 系统。
- `crates/wb_headless/src/cli.rs` L71–125 USAGE（仅 scenario/bench/list/version/help）；`driver.rs` L3–5 "wb_sim/wb_save 尚未合并…ToyDriver"；`lib.rs` L83–87 `use wb_save as _;`、`use wb_data as _;`；grep `wb_world::gen|step_economy|tick_life|ai::` in `crates/wb_headless/src`/`crates/wb_app/src` 0 命中；`wb_headless/src/toy.rs:126 impl SimDriver for ToyDriver` 唯一实现。
- `crates/wb_api/src/command.rs` L43–46：`CommandKind` 仅 `Power(PowerOp)`；`crates/wb_api/src/power.rs:140 pub trait PowerHandler`（无任何 impl）。
- `crates/wb_render/src/lib.rs` L61–73：`anim/atlas/audio/camera/instance/layer/lighting/palette/quality/shaders/tiles/ui/vec`（13 模块）；`wb_render/src/audio/backend.rs:19 trait AudioBackend`（仅 `NullBackend`）；`wb_render/src/ui.rs` 仅布局/字体度量/常量。
- `crates/wb_data/Cargo.toml:22`：`blake3 = "=1.8.9"` 仍为外部直依赖；`crates/wb_world/src/gen/hash.rs:3-6` 注释"当前零外部依赖、待替换 blake3 并重录金值"。
- `crates/wb_sim/src/lib.rs` 模块（`d422a0c`）：ai/budget/command/econ/freq/life/phase/schedule/timewheel；无 `Simulation` 结构；`wb_world` 模块：chunk/eco/elem/error/gen/grid/terrain。
- 无 `assets/`、无 `content/`、无 `scripts/` 在 main；`tests/screenshots/i5_wbrender.png` 361,610 B 为 main 唯一截图；`docs/I*_REPORT.md` 存在 I0/I1_WBAPI/I1_WBBLAKE3/I1_WBELEM/I1_WBWORLD/I2_WBDATA/I3_WBPATH/I3_WBSIM/I4_WBHEADLESS/I4_WBSAVE/I6_ECON/I6_LIFE/I6_WORLDGEN（i6-eco/content/story/wx/poli/timeline 报告未合入 main）。
- 脏 worktree（`git -C ../game-worktrees/<n> status --short | wc -l`）：`i1-wbhash` 171、`i1-wbedit` 11、`i6-realdriver` 8（含未跟踪 `crates/wb_headless/src/real_driver.rs`，分支 `feat/i6-realdriver` 仍是 main 祖先 = 未提交新工作 → 实际为 worktree 未提交）、`i6-seedshare-v2` 2（`crates/wb_world/src/gen/seed_share/`）、`i6-perf-regress` 2（`crates/wb_headless/tests/perf_regression.rs`、`docs/benchmarks/`）。

### 8.3 局限与未核验项
- 巡检窗口内 `game` main 与 `GAME_DEV_REQUIREMENTS.md` 均在并发变更；本报告是对 `d422a0c` + v2.0（sha256 前缀 `2d59ee53972f613a`）的快照，若主进程继续合并，请以 §7.1 复检指标为准重新核对。
- 未运行 `cargo test`/bench/门禁（本轮为只读 G 线，代码门禁由 C/D/E 线负责），实现状态以 git/文件/报告为准。
- 未访问 `repos/`；未改任何文件（本报告与摘要除外）。
- 需求条目的 P0/P1/P2/P3 分级由本报告依据总账 §1.x/§7.4 与 D40 闭环推导，属巡检判定，最终以主进程裁决为准。
