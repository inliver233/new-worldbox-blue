# V1 范围规划（V1_SCOPE_PLAN）—— V0/M9 之后到「首个可对外发布版本」的定义、8 Epic 清单、Iter-6…Iter-12 路线图与出口验收

> **主进程裁决（2026-12-21，D48）**：`D-V1-01…D-V1-08` 全部采纳本稿推荐 **A**：① V1a/V1b 分组门控（V1a 过 V1-P01 前不启 V1b 内容批量）；② V1 出口取 V1-P01…P14 共 14 条量化口径（V1-P14 合并可扩展性演练 + 发布就绪，不拆 V1-P15）；③ 神力 V1a ≥20 项 → V1b 41+10 全谱分阶段（40 占位以五套参数化 handler 工厂转正）；④ V1 守 40 T0 物种 + 26 生境完整 tileset，`content-batch2` 维持冻结（D43）；⑤ I-05 B-lite 提前通道 + I-06/07/08 P1 统一 V1 发布后 + R0 v0.4 + 原型门控；⑥ V1 只承诺 zh-CN + English 双语；⑦ 音频取 V1-P10 口径（Kira + ≥4 曲 + ≥40 SFX；16 曲/238 SFX 为 V1.x/V2 目标）；⑧ 发布形态只承诺 Windows 离线单包（Linux/macOS/Web 留 V4）。§6 五条建议：S-01…S-04 延后 V1（V0/M9 关闭后第一波），S-05 质量红线延续即刻生效。**本裁决只冻结 V1 口径，不改变 D43 的 V0 优先与 V0 期间不新派 V1 任务**；落盘见 `workspace/state/directives.csv` D48、`synthesis/blueprint/SHARED_CONTEXT.md` §17、`synthesis/blueprint/INBOX.md`（`from=v1-scope-plan` 条）。

> **主进程裁决（2026-12-21，D52/D53 IDEAS LAB）**：I-10 Art Pack / Theme Swap（D52）与 I-12 Logic Swap（D53）均为 `adopted_partial`——V0 只做最小替换/最薄可替换演练（D52：在飞 `--art-pack` + 校验脚本 + 夹具 + 确定性单测；D53：时间盒 1–2 子进程的 `PowerRegistry::replace_handler` + `wb_sim` 测试 + A/B 对照 + 可选 `impl_id`/`module_manifest` 最小接口）；V1 只做 Theme Overlay + `wb_headless artpack validate`（V1b Iter-10 美术顺带）与四端口 `DecisionPolicy`/`PathPlanner`/`WeatherModel`/`FaunaModel` + `wb_headless ab` + `ModuleManifest` 读档校验 + R0 v0.4 候选 `V04-LS-01`（归 V1-P14 / HB-025 门控）；V2 门控社区包/运行时切换/热重载/局部覆盖与运行期切换/dylib/WASM/经济·政治·生命端口；`artpack_hash`（域 `wb_artpack.v1`）与 `ModuleManifest` 永不进入 `world_hash`/`content_hash`/存档/回放哈希；不复活 `wb_script`（I-01 保持）。**不新增 V1-P 编号、不占 V1a 关键路径、不改 V1 142 条计数与 D48 口径**；详见 §8。

> 任务：`v1-scope-plan`（规划子进程；对应 U37/D37 目的导向、D42/D43 敏捷 MVP、D26/D29 质量红线、`AGILE_PLAY_PROTOCOL.md` PWP v1.1）｜日期：2026-12-18｜性质：**决策支持稿**（不改写 owner 文档；不新增/重排需求编号）。
> 只读依据：`MVP_SCOPE_TRIAGE.md`（372 条逐条分级：MVP-V0 174 / **V1 142** / V2 32 / CUT 24；Iter-0…Iter-5）、`GAME_DEV_REQUIREMENTS.md` v2.2（§1 UI-SCR-01…31、§2 F-01…196、§3 ART-01…40、§4 AUD-01…28、§5 PLY-01…30、§6 NFR-01…47、§7 T-next-01…16）、`V0_PLAYABLE_SLICE.md`（V0-P01…P18、**V1-P01…P14**、§5.3 V1 目标、§7.2 M10 出口 9 条）、`V0_INTEGRATION_WIRING_PLAN.md`（T1–T9 接线）、`V0_ACCEPTANCE_CHECKLIST.md`（V0-P 矩阵 / FHE-T 映射 / Iter DoD）、`FHE_ONBOARDING_SPEC.md`（FHE-T01…T20、ONB-01…12）、`synthesis/ops/AGILE_PLAY_PROTOCOL.md`（PWP v1.1：wave/砍单/10 问/决策闸）、`HARDENING_BACKLOG.md`（HB-001…HB-111，V1 波次 30 条）、`synthesis/ideas/I-05…I-09/verdict.md`、`workspace/state/queue.md`（D42/D43 冻结与迭代节拍）、`GAME_DEV_REQUIREMENTS.md` §7.5 T-next（V1 5 项：04/05/11/14/16）。
> 快照口径：`game` 仓只读 `git log --oneline --first-parent -40`（main HEAD = **`9933317`**，2026-12-18；`GAME_DEV_REQUIREMENTS.md` §0 记 **19 个未合分支**，T 波次 T2/T3/T4/T5/T6a/T7/app-three 在飞；**V0/M9 尚未关闭**——`verify_v0` 全量、≥8 张基线截图、独立可玩审校、U39 Deep 巡检与 `m9-v0-playable` tag 未完成）。已合 main 的 V0 关键件：V0-01 契约、V0-03 存档往返、V0-04 内容包、V0-05 火种 bootstrap、V0-06 fauna、V0-12 HUD/面板、V0-17 编年史生产者、V0-18 longrun/soak、`wb_sim::powers`（52 神力元数据 + **12 示范 handler + 40 占位**）、`wb_world::ecol`、真实像素资产（101 物种精灵/5 人形 base/135 图标/fx/7 页 2907 帧）、字体与 UI 资产（Fusion Pixel OFL/九宫格/调色板）。未合/在飞且与 V1 直接相关者：`feat/i6-audio-kira`（Kira 接入）、`feat/i6-evo-observatory-p0`（演化观察台 P0）、`feat/i6-perf-regress`（性能回归）、`feat/i3-m5-custody-jobs-build`（07 章 custody/Job/建造）、`feat/i0-verify-entry`、`feat/i6-baseline`、`feat/i6-headless-validate-content`、`feat/content-registry-addendum`。未读 `repos/`；未运行任何 cargo/verify（本稿为规划稿，所有「状态」均为只读快照）。

---

## 0. 一页结论（TL;DR）

1. **V1 一句话定义**：在 V0/M9「最小可玩垂直切片」之上，把《新世界盒》做成**「首个可对外发布的完整游戏」**——玩家能连续开 3 局不同种子、每局玩 20–30 分钟，看到不同的聚落/贸易/冲突/灾害/家族故事并愿意再开一局；神力 12–20 项（目标 41+10 全谱）、8+ 天气视觉与 4+ 可恢复灾害、≥12 物种可观察生态与食物网面板、故事卡/编年史/通知中心、设置/教学/帮助/小地图/时间轴只读回放、Kira 音频、双语与无障碍、多槽存档与画廊、性能/长跑门禁、离线单包与许可合规全部到位；**不是新造一套东西，而是把 V0 已搭骨架的广度与打磨逐 Epic 补齐**（D40「真可玩、非 demo 拼接」延续）。
2. **V1 清单口径**：沿用 `MVP_SCOPE_TRIAGE.md` 的 **V1 142 条**（UI-SCR 14 / F 66 / ART 17 / AUD 24 / PLY 12 / NFR 9），归入 **8 个 Epic（E1…E8）**，每条给唯一主 Epic + 优先级（**P0 67 / P1 62 / P2 13**）+ 估算规模 + 依赖 + 验收；另列**相关 open/P1 条目**（T-next V1 5 项、HB V1 波次 30 条、FHE V1 7 条、V0 子集→V1 全量约 26 条）不另计数、不重编号。
3. **Epic 分布**：E1 内容与玩法深度 43（P0 22/P1 20/P2 1）｜E2 UI 页面 14 个 15（9/5/1）｜E3 美术/动画/音频打磨 52（21/24/7）｜E4 引导与首小时体验 3（2/1/0，另含 V0 子集全量 + FHE V1 7 条）｜E5 系统打磨 13（5/5/3）｜E6 本地化/无障碍/设置 5（2/3/0）｜E7 稳定性/性能/兼容/Mod 基础 9（4/4/1）｜E8 平台/构建/发布 2（2/0/0）。
4. **V1 出口 14 条**：沿用并量化 `V0_PLAYABLE_SLICE.md` §1.3 的 **V1-P01…V1-P14**（V1-P14 合并「可扩展性演练 + 发布就绪」；若主进程要保留纯可扩展性口径可拆出 V1-P15 发布门，见 §5.2 D-V1-02）。
5. **迭代路线图**：**Iter-6…Iter-12 共 7 个迭代**——V1a 可玩深度（Iter-6 V0b 关闭 + 神力/灾害/天气扩谱 → Iter-7 文明/经济/劳动闭环 → Iter-8 UI 14 页 + 小地图/回放 → Iter-9 V1a 体验闭环 + V1-P01 3 种子试玩 + 5 人走查）；V1b 宽度与润色（Iter-10 美术/音频全量 → Iter-11 本地化/无障碍/长跑/性能/内容门禁 → Iter-12 发布收口 RC + M10 出口 + tag `m10-v1-playable`）。**V1a 过 V1-P01 前不启 V1b 内容批量**（调研 V0-G，见 D-V1-01）。
6. **V2/冻结对照**：预提交「V1 再砍进 V2」有序清单 13 刀（先砍 F-35、UI-SCR-22、ART-33/27/28/38/36、F-146/156、F-66/67/71、NFR-28，再砍宽度类：神话 18→12、音频 16 曲→4 曲、238→40 SFX、26 生境→13 核心、40 T0→26 T0、72 截图→30 主体等）；I-05 B-lite / I-06 P1 / I-07 P1 / I-08 P1 一律 **V1 发布后 + R0 v0.4 发布 + 原型门控**再解冻（I-05 B-lite 有一条 V1a 试玩证据触发的提前通道）；I-09 五道门控① 在 V1 发布后满足，仍不进 V1。
7. **Top 3 风险**：① V1 体量≈V0 的 2–3 倍导致广度先行/范围膨胀；② 神力 40 个占位 handler 与灾害/天气/文明/经济耦合的质量（预览=执行、冷却/撤销/存档、守恒）；③ 美术/音频产能与观感（26 生境 581 过渡帧、40 T0 物种、13 天气视觉、PF-24、图标 ≥128、72 截图、16 曲/238 SFX）。完整 5 大风险与缓解见 §5.1。
8. **需主进程提前裁决 8 条**（各带推荐）：D-V1-01 V1a/V1b 门控；D-V1-02 V1-P 口径；D-V1-03 神力 V1 范围（V1a 20 项 → V1b 全谱）；D-V1-04 内容规模与 batch2 冻结；D-V1-05 I-05/06/07/08 解冻时点；D-V1-06 本地化只承诺 zh-CN/en；D-V1-07 音频出口取 V1-P10 口径；D-V1-08 发布形态只承诺 Windows 离线单包。
9. **给主进程 5 条建议**（V0 完成后第一批 V1 任务怎么排）见 §6：先关 V0b（已在 V1 清单的 dragon/龙版 first-accident/first-year/12 神力/ONB-09…12）→ 同步开三条 V1 地基（神力 handler 模板化 / 美术管线全量 / Kira 真接线）→ 把 142 条 + 相关 open 写入 `impl_tasks.csv` 的 V1 波次组 → Iter-9 末就做 V1-P01 试玩与 5 人走查，用结果决定 V1b 宽度 → 质量红线与 `verify_v1` 延续到 CI。

---

## 1. V1 定义与目标

### 1.1 一句话定义（V1 = 首个可对外发布版本）

**V1**：玩家从 V0/M9 的「第一次真正能玩」走到**「可以拿出去给人玩、并且愿意再开一局」**的完整版本——在同一个 `GameSession` 单一真相、同一套 `wb_app`/`wb_headless` 前端之上，把 `GAME_DEV_REQUIREMENTS.md` 中全部 **V1 标签 142 条**与相关 open/P1 条目补齐到**可发布质量**：内容与玩法深度（三剧本、目标/胜负感、文明/经济/劳动/外交/战争/继承、神力 12–20 项并逐步到 41+10 全谱、神话 18 种与 dragon 示范、12 类可生成灾害与 13 天气视觉）、14 个 V1 UI 页面、美术/动画/音频全量打磨、完整新手引导与首小时体验、生态/气候/时间轴回放系统打磨、zh-CN/en 双语与无障碍、稳定性/性能/长跑/兼容/内容可扩展性门禁、以及 Windows 离线单包与许可合规。**V1 不引入新需求编号、不推翻 V0 契约；它只回答「V0 之后先做什么、做到什么程度算发布」**。

### 1.2 玩家必须获得的体验（V1 必须让玩家感受到的 8 件事）

1. **「每局都不一样，还想再来一局」**：不同种子的世界走出不同的聚落→村落→集镇、贸易/冲突/灾害/家族事件；一局 20–30 分钟能讲出一个属于自己的世界故事（V1-P01，核心 fun 检验）。
2. **「我在掌控一个活世界」**：12–20 项神力（V1b 目标 41+10 全谱）覆盖地形笔刷、天气与水气、灾变、生物/文明、信仰/控制；预览=执行、冷却/限额可见、撤销/重做可靠；灾害 4+ 类可触发可恢复、13 种天气中 ≥8 种有视觉表现，且与火/水/植被/生物耦合（V1-P04/P05）。
3. **「世界自己会讲故事」**：≥12 种动物有觅食/群聚/追逃/繁殖行为，生态观察台（种群曲线/食物网）可读；编年史/故事卡页可读、因果链 ≤3 次点击可查；事件通知中心能跳转定位；家庭/分家/迁居/生育/继承在观察器与编年史可追溯（V1-P02/P03/P06）。
4. **「完整、顺手、不卡人」的 UI 与引导**：主菜单/新世界/设置/教学 Overlay（ONB 最小 6 步→完整 12 步）/帮助（8 节 50 条）/通知中心/暂停结算/世界画廊/全局搜索/语言切换/无障碍设置/首次运行与许可/开局模式（14 个 V1 页面）；小地图与全景概览、连续缩放、图层切换 7 类、时间轴只读回放；toast 同屏 3→5 条（V1）、bark 对话条（V1-P08）。
5. **「画面像一款一流像素游戏」**：26 生境完整 tileset + 过渡（≈581 帧）、40 T0 物种 + 建筑/地貌精灵与动画、图标注册表派生 ≥128（目标 250–320+）、UI 主题一致、单 pass 光照 + 法线（high）、四时段 + 季节、13 天气视觉、灾害/元素视觉、PF-01…24 子集；artqa 自动闸 0 hard fail、独立美术审校 PASS、72 张截图矩阵主体通过容差（V1-P09）。
6. **「有声音、有反馈」**：Kira 后端真接线、4 总线/24 声部、≥4 首音乐 + ≥40 条 SFX（UI/神力/出生死亡/天气/火/环境）、-18 LUFS 响度、许可/AI 披露齐全、`--audio-null` 与开音频 `world_hash` 一致；关键信息永远有视觉通道（V1-P10）。
7. **「我的世界留得住、找得回、换台机器也能玩」**：多槽存档 + 自动存档 + 缩略图/元数据 + 损坏档拒载提示、世界画廊、读档续跑一致、存档 ≤8 MiB@1024²、字段级迁移样例库 CI；官方三入口 `first-minute`/`first-accident`（狼版+龙版）/`first-year` 与 `v1_first_power` 场景通过；Windows 离线单包双击可运行、许可/CREDITS/第三方声明齐全、干净机断网可玩（V1-P07/P11/P14）。
8. **「说中文/English 的人、色弱/低视力/不同分辨率的玩家都能玩；20,000 tick 不崩、不违例」**：zh-CN/en 全量 key + 伪本地化 +30% + 字形覆盖 CI；无障碍全套（字号缩放 100/125/150%、色盲模式、减少动效、按键全重绑、语义树、六视口）；1024² 1× 稳定 60 FPS、10× 稳定且实测倍率如实显示、20,000 tick ×3 种子长跑无崩溃/无守恒违例；内容可扩展性演练（新增物种 ≤4 文件 0 行 Rust、新增神力数据+注册、替换 UiBackend/Renderer/AudioBackend mock）（V1-P12/P13/P14）。

### 1.3 V1 与 V0/M9、M10、V1a/V1b 的关系（不另起编号）

- **V0/M9**（`V0_PLAYABLE_SLICE.md` §7.1 出口 11 条）：最小可玩垂直切片——「新游戏→看到→时间→生物→神力→编年史→存读档→继续」+ 真实像素美术最低线 + 10 分钟 soak + 独立可玩审校。V0 中明确移入「M9 收尾→M10 早期」的 V0b 关闭项（龙版 `first-accident`、`first-year`、12 神力、`dragon` 示范、ONB-09/10/11/12）**归 V1 第一批（Iter-6）**，并计入 V1-P11/P04/P06 的验收。
- **V1 = M10**（`V0_PLAYABLE_SLICE.md` §7.2 定义：「从最小可玩扩到可反复游玩的内容版」）：本稿把 M10 出口 9 条映射为 **V1-P01…V1-P14**（见 §1.4），并给出可执行、可度量的阈值与证据路径。**V1 不新设里程碑编号**，仍用 M10 / V1-P01…P14。
- **V1a / V1b 分组**（调研 V0-G，`MVP_SCOPE_TRIAGE.md` §8.2 D-11；只加分组不改编号）：**V1a（可玩深度，Iter-6…Iter-9）** = 神力 12–20 项、12+ 物种可观察生态、8+ 天气视觉、4+ 灾害、聚落/继承/经济/劳动/战争、故事卡/编年史页、教程/帮助最小、V0b 关闭 → 过 **V1-P01**；**V1b（宽度与润色，Iter-10…Iter-12）** = 40 T0 物种、26 生境全 tileset、13 天气视觉、PF-24、音频全量（≥4 曲 + ≥40 SFX，目标 16 曲/238 SFX）、设置/无障碍/多语言/回放只读全量、72 截图矩阵、长跑/性能门禁、发布收口。**门控**：V1a 过 V1-P01 之前不启动 V1b 内容批量（D-V1-01 待主进程确认）。
- **V1 与 V0 的边界**：V0 已做「骨架/最小集」的条目，在 V1 只补「全量/打磨」（`MVP_SCOPE_TRIAGE.md` 中标「V0 子集；其余 V1」的约 26 条，见 §2.9），不重复实现；V1 期间 V0 质量红线（fmt/clippy/test/确定性 L1/分层/审校/截图证据/许可）**不降级**（D26/D42/D43）。

### 1.4 V1 可量化出口（V1-P01…V1-P14，14 条验收项）

> 口径：沿用 `V0_PLAYABLE_SLICE.md` §1.3 的编号；每条给出「玩家可见判定 → 量化阈值/证据 → 负责 Epic/迭代」。未运行项一律记 `[未运行]`；阈值数字全部引用既有 owner（`V0_PLAYABLE_SLICE` §1.3/§7.2、`GAME_DEV_REQUIREMENTS`、`PERF_BUDGET`/R0 `C-04`、`AUDIO_PLAN`、`ART_CONTENT_PIPELINE_PLAN`），不造第二套。

| 编号 | 玩家可见判定（V1 出口） | 量化阈值 / 可复跑证据 | 负责 Epic / 迭代 |
|---|---|---|---|
| **V1-P01** | 连续开 **3 局不同种子**各玩 **20–30 分钟**：每局有不同的聚落、贸易/冲突/灾害/家族事件，**愿意再开一局** | 3 局冷启动试玩（≥3 名试玩者或 2 名 + 主进程走查）评分卡入 `synthesis/qa/playtest-v1-*.md`；每局 ≥1 条贸易/冲突/灾害/家族事件可读（`events.jsonl`/编年史）；「愿再开一局」≥2/3；无阻断级困惑；10 问 ≥7/10 | E1/E2/E5/E4；Iter-9（V1a 门） |
| **V1-P02** | 火种开局按规格（**2–4 处×3–6 户×2 成人**）；家庭/分家/迁居/生育/继承在观察器与编年史可追溯 | `wb_headless` 断言火种站点/户数/成人；观察器「关系/经历/个人传」tabs 可读；编年史含出生/婚姻/分家/迁居/继承/死亡各 ≥1 条；一人生平 ≤3 次点击定位 | E1（F-53/F-47/F-37）+E2（UI-SCR-06）；Iter-7 |
| **V1-P03** | 生态链可观察：**≥12 种动物**有觅食/群聚/追逃/繁殖行为；种群曲线与食物网面板（UI-SCR-10 最小）可读 | `--eco-run`/场景断言 ≥12 物种行为事件；`Ledger` 13 列恒等；UI-SCR-10 曲线/食物网截图 + 交互脚本；`F-189` 只读观察台不变式（不改世界/不入 `world_hash`） | E1（F-189/F-27）+E2（UI-SCR-10）+E5；Iter-8 |
| **V1-P04** | 神力 **12–20 项**可用（地形笔刷、风/雨/雪/雾、闪电、地震/火山/海啸/洪水、陨石、投放人/兽/树/建筑、治愈/祝福/诅咒）；预览=执行、冷却/限额可见、撤销可用 | ≥20 项 `Applied` 用例 + 越界/冷却/超限 `Refused` 用例；`preview.affected_est == resolve.affected`（确定性操作）；`Ctrl+Z` 撤销/重做；存档后冷却/限额保留；神力面板截图 | E1（F-99/F-103 + F-100/101/102 剩余）；Iter-6（V1b 补 41+10 全谱） |
| **V1-P05** | **13 种天气中 ≥8 种**有视觉表现；**12 类可生成灾害至少 4 类**可触发并可恢复；天气/灾害与火/水/植被/生物耦合 | `weather_visual.ron` 覆盖 13 种 + 截图 ≥8；灾害 4 类场景（fire/quake/volcano/flood 等）触发→恢复断言；耦合断言（雨灭火/风助火/旱减产/火灾伤生物）；`HazardKind` 14 判别值 | E1（F-97）+E3（ART-12/F-151）+E5（F-23/24）；Iter-6 |
| **V1-P06** | 编年史/故事卡页（UI-SCR-09）：世界史/文明史/个人传可读，因果链 **≤3 次点击**查到；事件通知中心（UI-SCR-17） | 截图 + 点击路径脚本；12 故事模式至少 4 模式实测命中可读故事卡（无 LLM 模板 fallback）；通知中心未读徽标/筛选/跳转；无裸 key | E1（F-118/F-119）+E2（UI-SCR-17）；Iter-8 |
| **V1-P07** | 存档多槽 + 自动存档 + 缩略图/元数据 + 损坏档拒载提示；读档续跑一致；**≤8 MiB@1024²** | DA-06 1024² save@N→load→续跑逐字节一致；1 字节损坏→`ChecksumMismatch` 且原档不变；多槽/画廊/导入导出；缩略图；字段级迁移样例库 CI | E2（UI-SCR-12 全量/21）+E7；Iter-8/Iter-11 |
| **V1-P08** | 设置页（画质/音量/键位/语言/分辨率）、教程 Overlay（ONB 最小 6 步）、帮助页（8 节）、小地图与全景概览、图层切换 7 类、时间轴只读回放 | 各页面截图 + 交互脚本；ONB 最小 6 步通过（Iter-6 起完整 12 步）；帮助 50 条可搜索；小地图点击/拖动跳转 + 全景概览；`layer_toggles_never_change_world_hash`；回放 scrub 校验（`StateHash@50`/`world_hash@400`）；设置持久化 | E2/E4/E6；Iter-8 |
| **V1-P09** | 美术达标：**26 生境完整 tileset + 过渡**、**40 T0 物种** + 建筑/地貌精灵与动画、图标注册表派生 **≥128**、UI 主题一致、单 pass 光照 + 法线（high）、四时段 + 季节、天气/灾害/元素视觉、**PF-01…24 子集**；艺术审校通过 | `artqa` 0 hard fail；`ART-T01…T26` 自动闸；72 张截图矩阵主体通过容差（同机逐像素；跨机 MAD ≤2/255、差异像素 ≤0.5%）；独立美术审校 PASS（「像游戏，不是色块占位」） | E3；Iter-10 |
| **V1-P10** | 音频：Kira 后端 + 1 首主题/环境 + **≥20 SFX**（UI/神力/出生死亡/天气/火）经 AudioDirector 事件驱动；`--audio-null` 与开音频 `world_hash` 一致 | `AUD-T01…T24` 子集；4 总线/24 声部/限频；-18 LUFS；`--audio-null` 哈希一致；AUD-26 接入；缺失资源静默回退；许可/AI 披露 | E3；Iter-6（接入）+Iter-10（全量 ≥4 曲 + ≥40 SFX） |
| **V1-P11** | 官方三入口 `first-minute` / `first-accident`（狼版+龙版）/ `first-year` 与 `v1_first_power` 场景通过（四产物齐全） | `wb_headless scenario` 4 场景 exit 0、断言全 PASS、双跑 `world_hash` 一致、四类产物（trace/events/metrics/截图或占位 + asserts/manifest）；V0b 关闭清单全过（dragon 6 状态、龙版、first-year、12 神力、ONB-09…12） | E1/E4；Iter-6 |
| **V1-P12** | 性能：1024² 1× 稳定 **60 FPS**，10× 稳定且实测倍率如实显示；**20,000 tick** 长跑无崩溃/无守恒违例（S-01…S-05 子集） | `wb_headless longrun --ticks 20000` ×3 种子 `audit_violations=0`；`wb_app --soak 600` FPS P95 ≥60（集显 ≥30 记 WARN）、step P95 ≤4 ms/P99 ≤8 ms、RSS ≤512 MiB；性能回归 harness（32 项阈值）进 CI 无退化 | E7/E5；Iter-11 |
| **V1-P13** | 内容门禁：`wb_data` 校验 **0 error**、未读字段审计通过、`content_hash` 稳定、图标/图集/调色板 `artqa` 通过 | `wb_headless validate-content` exit 0；`wb_data validate` 0 error（warning 0 或登记）；`content_hash` 金值稳定；`artqa` 0 hard fail；`palette_lint` 64 色闭合 | E7/E3；Iter-11 |
| **V1-P14** | 可扩展性演练：新增 1 个物种（≤4 文件 0 行 Rust）与 1 个神力（数据 + 注册）不改内核；替换 UiBackend/Renderer/AudioBackend 的 mock 演练通过。**+ 发布就绪**：Windows 离线单包双击可运行、许可/CREDITS/第三方声明、干净机断网 `first-minute` | 演练报告 + 新增物种/神力测试；12 端口替换演练记录；F-175 离线单包 + F-177 许可/CREDITS 产物；`cargo build --release` 可复现（NFR-44）；干净机断网启动通过 | E7/E8；Iter-11（演练）+Iter-12（发布） |

**V1 出口判定**：① V1-P01…V1-P14 全 PASS（独立审校逐条核对证据）；② `verify_v1` 全绿（见 §3.9：`verify_v0` + V1 场景 + 72 截图主体 + 音频 LUFS + l10n/a11y 矩阵 + 20k 长跑 + 性能回归）；③ 独立可玩性复审（「从能玩到想再玩一局」）+ 架构分层复审 PASS；④ U39 Deep 巡检 A–G P0=0、P1 全部 FIXED/WONTFIX/DEFERRED（有裁决与期限）；⑤ 技术债量化表（`FAKE:`/`[MVP 简化]`/mock 残留/缺测/性能差距/已知 P2）经主进程确认「M10 能吸收」；⑥ 状态回填 `GAME_DEV_REQUIREMENTS.md` §1/§2/§3/§4/§5/§7、`impl_tasks.csv`、`iteration-log.md`；⑦ tag `m10-v1-playable` + 双仓推送（D35）；⑧ V0b 正式关闭。

### 1.5 口径与统计（142 条分族 / 分 Epic / 分优先级）

**按需求族（与 `MVP_SCOPE_TRIAGE.md` §0.3 一致）**：

| 族 | V1 条数 | 条目清单 |
|---|---:|---|
| UI-SCR 页面 | **14** | 07、08、10、11、14、15、17、18、21、22、26、27、28、29 |
| 功能 F | **66** | F-05、12、17、19、23、24、26、27、32、34、35、38、40、46、48、53、56、61、62、66、67、71、75、76、77、78、79、80、82、83、84、85、86、87、88、89、95、97、99、103、108、110、118、119、122、126、134、141、146、148、149、151、156、158、159、160、161、162、165、171、174、175、177、182、187、189 |
| 美术 ART | **17** | 07、09、10、12、14、17、18、23、27、28、31、32、33、35、36、38、40 |
| 音频 AUD | **24** | 01、03、04、05、06、07、08、09、10、11、14、15、16、17、18、19、20、21、22、23、24、25、26、27 |
| 玩法 PLY | **12** | 03、07、08、09、13、15、18、23、25、26、27、28 |
| 非功能 NFR | **9** | 16、17、18、19、28、40、44、45、46 |
| **合计** | **142** | 与 `MVP_SCOPE_TRIAGE.md` 逐行标签一致（已脚本核对：UI 14 / F 66 / ART 17 / AUD 24 / PLY 12 / NFR 9） |

**按 Epic × 优先级（本稿分类，[估算]；每条只归一个主 Epic）**：

| Epic | 条目数 | P0（V1 必须） | P1（应该） | P2（可延后） |
|---|---:|---:|---:|---:|
| E1 内容与玩法深度 | 43 | 22 | 20 | 1 |
| E2 UI 页面 14 个 | 15 | 9 | 5 | 1 |
| E3 美术/动画/音频打磨 | 52 | 21 | 24 | 7 |
| E4 引导与首小时体验 | 3 | 2 | 1 | 0 |
| E5 系统打磨 | 13 | 5 | 5 | 3 |
| E6 本地化/无障碍/设置 | 5 | 2 | 3 | 0 |
| E7 稳定性/性能/兼容/Mod 基础 | 9 | 4 | 4 | 1 |
| E8 平台/构建/发布 | 2 | 2 | 0 | 0 |
| **合计** | **142** | **67** | **62** | **13** |

> 优先级定义：**P0 = 阻塞 V1-P01…V1-P14 任一出口**（不做完不能宣称 V1 发布）；**P1 = 应该做，V1 完整体验明显受益，但可在时间盒内降级/后移 V1.x 而不致出口 FAIL**；**P2 = 可延后到 V1.x/V2**（不阻塞出口；超时第一刀砍它们）。「估算规模」S ≈ ≤0.5–1 人日/1 子进程会话，M ≈ 1–3 人日，L ≈ ≥3 人日/跨 crate（沿用 HB 台账口径）。所有数字均为 `[估算]`，实际以主进程排期与实测为准。

---

## 2. V1 清单与优先级（8 Epics）

### 2.0 Epic 总览表

| Epic | 名称 | 条目数 | P0/P1/P2 | 一句话目标 | 主要依赖 | 出口映射 | 迭代 |
|---|---|---:|---|---|---|---|---|
| **E1** | 内容与玩法深度（剧本/胜负/文明/外交/事件/神力全谱/神话） | 43 | 22/20/1 | 神力 12–20→41+10 全谱、灾害 4+ 类、神话 18 种与 dragon、聚落/经济/劳动/战争/继承/故事卡/三剧本 | V0-02/07/05/06 契约；content batch1；`wb_sim::poli/econ/ai/story/wx` 已合数据层；`feat/i3-m5-custody-jobs-build` | V1-P01/02/04/05/06/11 | Iter-6/7/9 |
| **E2** | UI 页面 14 个（小地图/时间轴/生态观察台/设置/教学/帮助/通知/暂停结算/世界画廊/搜索/语言/无障碍/首次运行/开局模式） | 15 | 9/5/1 | 14 个 V1 页面全部可进可出可交互；小地图/全景概览、时间轴只读回放、图层 12+3 | `wb_app` AppSession 桥（V0-09/T8）；`wb_api::ui`；`UiBackend` | V1-P03/06/07/08 | Iter-8 |
| **E3** | 美术/动画/音频打磨（更多动画方向/动作、中文像素字体回退接线、音频素材接入/kira 真接线/LUFS、FX/粒子/四时段 tint/过绘分档） | 52 | 21/24/7 | 26 生境全 tileset + 过渡 581 帧、40 T0 物种、图标 ≥128、单 pass 光照/季节/13 天气视觉/PF-24、Kira + ≥4 曲 + ≥40 SFX | `tools/art`（pack_atlas/artqa/art.lock）；`wb_render`（lighting/anim/atlas）；`wb_render::audio` 270 cue；`bevy_kira_audio=0.27.1` 授予 | V1-P05/09/10/13 | Iter-6/10 |
| **E4** | 引导与首小时体验（ONB 实装、FHE 打磨、toast/帮助/快捷键） | 3（+V0 子集全量 + FHE V1 7 条） | 2/1/0 | ONB-01…12 完整 12 步、帮助 8 节 50 条、toast 5 条、bark、FHE 节拍 B0–B9、5 人走查 | UI-SCR-14/15（E2）、`assets/ui/{onboarding,help,toasts,keymap}.ron`、`LocBundle` | V1-P08/P11 + FHE-T06/13/14/17/19/20 | Iter-6/9 |
| **E5** | 系统打磨（生态/经济/工作/建造/战斗/编年史更多事件/时间轴回放播放） | 13 | 5/5/3 | 运行期气候/风/季节/火/水/演替、元素反应/ElemOp、字段迁移、时间轴回放核心、BenchReport、长跑、LOD/宏观积分/流场 | `wb_world::ecol`/`wx`/`elem`；`wb_save::timeline`（已合 `f888a23`）；`wb_headless` CLI | V1-P03/05/08/12 | Iter-6/8/11 |
| **E6** | 本地化/无障碍/设置 | 5 | 2/3/0 | zh-CN/en 全量 key + 伪本地化 +30% + 字形覆盖 CI；WCAG 2.1 / 六视口 / 字号缩放 / 色盲 / 重绑；图层 12+3 | `wb_data::loc`（LocBundle）；`theme.ron`/`keymap.ron`；`assets/fonts` 子集 | V1-P08 + NFR-45/46 | Iter-8/9/11 |
| **E7** | 稳定性/性能/兼容/Mod 基础 | 9 | 4/4/1 | 20k tick 长跑 ×3 种子、性能回归门禁、PathQueue/环境子预算、内容档缩放、内容可扩展性、安全沙箱、可复现 release、内容规模 40→120（P2） | `feat/i6-perf-regress`；`perf/sim-tick-spike`（已合 `8ac356d`）；`wb_headless longrun`；`wb_data` CLI | V1-P12/13/14 | Iter-11 |
| **E8** | 平台/构建/发布 | 2 | 2/0/0 | Windows 离线单包双击可运行；许可/CREDITS/第三方声明/AI 披露；干净机断网启动 | F-175/F-177；`CREDITS.csv`/`SOURCES.csv`；`LICENSES/` | V1-P14 | Iter-12 |

> 依赖总原则：**E1/E5 的系统深度决定 V1a（可玩）上限；E2/E4/E6 决定「完整游戏」的可用面；E3 决定「一流像素游戏」的观感与声音；E7/E8 决定「可发布」。** E3 与 E1/E2 可大并行（美术/音频资产子进程不与 Rust 代码抢热点文件）；E2 依赖 `wb_app` AppSession 桥（V0 T8d）合入；E1 的文明/经济/劳动依赖 `feat/i3-m5-custody-jobs-build`（T-next-05）合入。

---

### 2.1 E1 内容与玩法深度（43 条：P0 22 / P1 20 / P2 1）

**目标**：把 V0 的「最小内容」扩到「一局 20–30 分钟讲得出故事」的深度——神力全谱、灾害/天气耦合、神话与 dragon、三剧本与胜负/目标感、文明/经济/劳动/战争/继承/建造、故事卡/编年史/演化观察台、种子分享体验。

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收（最小可复跑） |
|---|---|---:|---|---|---|
| F-99 | 神力 A 地形画笔 6 项（raise/lower/flatten/smooth/paint_ground/forest） | P0 | M | F-98（V0）、`WorldMap::edit`（已合）、`PowerRuntime` 借用化 | 6 项 `Applied` + `rehydro` 分帧 + 撤销回滚；`T-PW-01`；越界 `Refused` |
| F-103 | 神力 E 组 10 项（bless/curse/consecrate/relic_grant/ruin_relic/doom_start + pause/step/speed/undo/combo/cancel_hazard） | P0 | M | F-98、`PowerState`、撤销页历史 | 各项 `Applied/Refused`；`doom_start` 不可撤销 `NotAllowedInState`；`cancel_hazard` 取消灾害；`combo` 连招 |
| F-97 | 统一灾害 FSM 9 类（12 可生成/14 判别值：野火/洪水海啸/火山/地震/龙卷飓风/陨石/干旱饥荒/瘟疫蝗灾/雪崩滑坡） | P0 | M | `wb_sim::wx`（已合 `096e541`）、F-25 火模型、F-23/24 气候风 | ≥4 类触发→Active→Waning→Recover→Done 场景断言；`TooManyHazards`/`hazard_budget_exceeded` 可观测；地形改动走 `WorldMap::edit` |
| F-110 | 示范 `dragon`（9 状态、6 状态可辨、龙过画宽 ≤2 s、山后的人继续干活） | P0 | M | V0-06 fauna（已合 `3474e3c`）、`sm_dragon.ron`、`summon_myth` | `sm_dragon.ron` 三组测试；`first-accident` 龙版断言；观察器可查因果链；V0b 关闭项 |
| F-118 | 故事筛选 SiftEngine（12 模式） | P0 | S | `wb_sim::story`（已合 `4d45329`，数据层在） | 12 模式至少 4 模式在 20k tick 内实测命中并出 `StoryCard`；`salience ≥2458`/top20 准入；预算 `sift_backlog` |
| F-119 | 故事卡模板叙事（`text_key + args`，无 LLM 可读） | P0 | M | F-118、`content/lore/stories.ron`、`LocBundle` | 模板 fallback 无裸 key；`variants ≤4` 确定性；`cited_event_ids ⊆ thread.events`；UI-SCR-09 故事卡截图 |
| F-122 | 官方入口 `first-year` | P0 | S | V0-08 真驱、F-113…117、F-53、F-46 | `first-year` 场景 exit 0、断言全 PASS、四产物齐全；名字/亲属/死亡/共同经历可追溯；账平 |
| F-189 | 演化观察台（I-08 P0，只读：谱系树/性状轨迹/种群消长/生态位/快照导出） | P0 | M | `feat/i6-evo-observatory-p0`（在飞 `536bb49`）、`wb_story`/`wb_eco`、UI-SCR-10 | 只读不变式（不改世界、不入 `world_hash`）；空数据/大数据边界；观察快照导出 |
| PLY-07 | 三剧本 `first-accident`（狼版+龙版） | P0 | M | V0-06/08、F-110、F-97 | 狼版短窗 + 龙版 6 状态可辨；暂停可查「刺激→感知→决定→目标→结果→失败理由→下一步」；龙过画宽 ≤2 s |
| PLY-08 | 三剧本 `first-year` | P0 | M | F-122、F-53、F-46、F-75…78 | 400 tick 场景；一生 ≤3 次定位到出生/婚姻/迁居/死亡及原因；食物/仓库账平 |
| PLY-09 | V1 demo 剧本 `v1_first_power` | P0 | S | V0-03/07、`wb_headless scenario` | 1,000 tick：默认火种→观察任一人→施放 1 次神力→存档→读档续跑；DA-06 一致；神力回执断言 |
| PLY-13 | 上帝神力玩法（41+10 全谱分组可用） | P0 | M | F-98…105、F-99/103、UI-SCR-05 | 分组网格 + 预览四件套 + 冷却/禁用原因 + 危险确认 + 撤销/重做；`R-17`；`T-PW-01…14` 子集 |
| F-53 | 生育/继承/遗产（孕期、继承法五选一、遗产守恒、继承危机、Dynasty 对接） | P0 | M | `wb_sim::life`（已合）、`wb_sim::poli`（已合 `6164961`） | 生育/继承场景断言；遗产守恒；继承危机事件入编年史；V1-P02 |
| F-46 | 劳动真实（custody/transfer/Job：走到→采集→搬运→回仓→入账；四本账每步成立） | P0 | L | `feat/i3-m5-custody-jobs-build`（T-next-05）、F-61 | `SA-01…08` 子集；长跑每 400 tick 对账；`FT-02` |
| F-61 | Job/JobStep/Reservation（两级 Job/Task、链式任务、级联失败、预留不变量） | P0 | L | F-46、`wb_sim::ai`（已合） | `SA-08`/`FT-09`/`FT-01…04`；预留不变量每步成立 |
| F-75 | 物品与库存（271 物品、Stockpile/AcceptFilter/earmarked、held/reserved/free） | P0 | M | content goods（已合）、`wb_sim::econ`（已合 `68ad7c2`） | `H-21/H-22`；`SA-02`；held+reserved+free == total |
| F-76 | 配方与生产链（87 配方、6 条生产链、eff 公式） | P0 | M | F-75、content recipes | `R-13`；`H-25`；配方效率与产出守恒 |
| F-77 | 市场与价格 T1（16 商品、Q12 定点供需、价格平滑） | P0 | M | F-75、`econ::market` | `bench_price_200x8`；`H-25/26/27` |
| F-78 | 贸易路线 T2-lite（商人领货→运输→交付→返程；交付才入账） | P0 | M | F-75/77、custody（F-46） | 31 组满仓样本不丢货；满仓拒绝有原因；`FT-02`；`S-04` |
| F-83 | 聚落派生（人口=名册去重、仓库/工单池/分工/设施） | P0 | S | `wb_sim::poli`（已合 `6164961`） | `settlement_count_derived_from_roster`；`H-13`；面板数字 == 名册派生 |
| F-88 | 战争闭环（动员/补给/接触战/围城/占领/吞并/分裂/灭亡；`RealmFell` 恰一条） | P0 | M | F-83/85/86/87、`poli` | `S-05`；`FT-03/04`；`T-HS-30`；`kill` 唯一死亡入口 `DeathCause::Battle` |
| F-95 | 聚落/政权面板数据（居民/仓库/工单/商路/政权/饥荒/税率/国库/稳定度/不满/叛乱/主信仰） | P0 | M | F-83/79/87、UI-SCR-06/面板 | `panel_fields_match_owner_08`；`S-04/S-05`；面板只读派生 |
| F-32 | 神话生物 12–20 种（18 种 = 12 新 + 原 6） | P1 | L | content、V0-06、F-108 | `R-16`；`CN-07`；`T-MY-07`；18 种 RON 状态表 + 3–5 规则 + 三组测试 |
| F-35 | 演化/进化 Lab（P0 观察台已由 F-189 承接；本项指 I-08 P1/P2 接口预留） | P2 | M | F-189、R0 v0.4（P1 实验档属 V2） | P0 只读观察台不变式；P1 门控入 V2；P2 门控 |
| F-38 | 开局模式（空白/压力；压力档抽象人口 HUD 显式标注） | P1 | M | V0-05 bootstrap（已合 `5d1bc45`） | `R-04`；`AR-11`；`FT-16`；`display_count_equals_roster` |
| F-40 | 技能/职业/经验（43 技能/52 职业/晋升链） | P1 | M | F-46、content jobs（已合） | 职业分配从聚落/名册派生；工作积累经验；`H-*` |
| F-48 | 避险（10 类灾种经 `Cue::Hazard` 感知，不直读 `Hazards` 表） | P1 | M | F-25、F-97、`wb_sim::ai` | `R-11`；`T-HZ-01…20` 子集；避险时处置手持货物 |
| F-56 | 健康/温度/疾病交互（体温/寒冷/饥饿减产；灾害/天气耦合） | P1 | M | F-23、`wb_sim::wx`、`life::health` | `T28`；`T-HZ-*`；寒冷/饥饿减产断言 |
| F-62 | 有界匹配（≤20×20 匈牙利/代价堆；先匹配后移除；抢占冷却 40 tick） | P1 | M | F-61、`wb_sim::ai` | `PF-17`；`bench_match_20x20`；与朴素等价 |
| F-79 | 税收/国库/稳定度 T3-lite | P1 | M | `econ::state`（已合） | `R-13`；`H-26/27`；`S-04/S-05` |
| F-80 | 开局经济预演 `presim_ticks=800` | P1 | M | `econ`、V0-05 | 确定性可复现；预演后价格/就业稳态；写 `save_header`/`gen_params` |
| F-82 | 消费品/营养/腐败磨损 | P1 | M | F-75、`econ`、`life` | `SA-04`；`R-09`；成人 5–6 营养单位/年 |
| F-84 | 科技 DAG（55 条、7 代、缺前置不可解锁、40 tick 周期） | P1 | M | `wb_sim::poli`、content tech | `R-12`；`S-04`；`CN-05/06` |
| F-85 | 政权 Realm 六条件（领袖/继承人/忠诚/密谋） | P1 | M | `poli`（已合） | `R-12`；`S-05`；`H-13` |
| F-86 | 领土两层（`Chunk.owner` 热层 + `TerritoryChunk.settlement_owner`） | P1 | M | `poli`、`wb_world` | `R-12`；`T-HS-*`；`Unowned`/声索 |
| F-87 | 外交与条约（附庸/朝贡/联姻/NAP/贸易/联盟；CasusBelli） | P1 | M | `poli` | `R-12`；`S-05`；`opinion_log` |
| F-89 | 人口迁徙/难民（`Demography` 五类迁徙；`InTransit/Homeless`） | P1 | M | `poli`、`life` | `SA-07`；`T-HS-21` |
| F-108 | 神话生物 18 种状态表（`sm_*.ron` + 类别模板 6 类 + `max_active`/冷却/`summon_myth`） | P1 | L | F-32、content、V0-06 | `R-16`；`CN-07`；无 `if kind == "dragon"` 代码分支 |
| F-182 | 建造四阶段（`BlueprintDef`；基座/框架/围护/屋顶；材料+工人到位才推进） | P1 | L | F-46/61、`wb_render` 工地外观 | `R-09`；`FT-01`；`S-02`；`L10` |
| F-12 | 世界种子 DSL/预设/种子卡（P0 SeedShare v2 已合 `1a8754d`；V1 做分享体验/种子卡 UI + `wb_headless seed` 接入） | P1 | S | `wb_world::gen::seed_share`（已合）、UI-SCR-03/29 | 参数卡复制/导入往返；缺/越界/未知字段拒绝；旧 `wb1` 兼容提示；UI 种子卡 |
| F-187 | SeedShare v2 完整参数卡（I-07 P0，已合 `1a8754d`） | P1 | S | 同上 | `T-WG-33`/`T-WG-41…43`；`GenParams↔分享卡↔WorldHeader↔gen_meta` 逐字段往返 |
| PLY-15 | 生态观察玩法（物种列表/食物网/种群曲线/图鉴/进化 Lab P0；`--eco-run` 可回放） | P1 | M | F-189、UI-SCR-10、`Ledger` | `R-14`；`CN-08`；UI-SCR-10 可读 |
| PLY-27 | 开局模式玩法差异（火种/空白/压力） | P1 | M | F-38、V0-05 | `R-03/04`；`AR-11`；`FT-16`；压力档不进默认面板/`LifeArchive` |

> **E1 的 P0 判定理由**：V1-P04（神力全谱/12–20 项）、V1-P05（灾害/天气耦合）、V1-P06（故事卡/编年史）、V1-P11（三剧本 + V0b 关闭）、V1-P01（贸易/冲突/家族事件）、V1-P02（继承/家庭）直接对应 F-99/103/97/110/118/119/122/189、PLY-07/08/09/13、F-53/46/61/75/76/77/78/83/88/95。P1 是「让世界更丰富」的文明/经济深水区（F-32/38/40/48/56/62/79/80/82/84/85/86/87/89/108/182/12/187、PLY-15/27），若 V1a 时间盒吃紧按 §4.1 有序后移 V1b/V1.x（保留 F-88 最小战争与 F-83/75/77/78 最小经济）。P2 仅 F-35（其 P0 部分已由 F-189 承接，P1 实验档本来 V2）。

---

### 2.2 E2 UI 页面 14 个（15 条：P0 9 / P1 5 / P2 1）

**目标**：`MVP_SCOPE_TRIAGE.md` §1.1 标为 V1 的 14 个页面全部落地可进可出可交互；小地图/全景概览、时间轴只读回放、图层 12+3 与 V1-P08 对齐。页面数据全部来自 `WorldView`/`ChronicleView`/`SaveStore` 只读投影，UI 状态只在 `wb_app`，不进存档/`world_hash`/回放（11 §1.3）。

| ID | 页面 | 优先级 | 规模 | 依赖 | 验收（最小可复跑） |
|---|---|---:|---|---|---|
| UI-SCR-07 | 小地图 / 全景概览（视口框/点击拖动跳转/概览态/符号层/图例） | P0 | M | F-148、ART-32、`SummaryPyramid`/`overview_chain` | 小地图点击/拖动跳转；全景态符号层；悬停 `ChunkSummary` 陈旧标注；`AR-21/22`；`DA-21…24` |
| UI-SCR-08 | 时间轴 / 回放观看（scrub、关键帧书签、因果链定位、回放速度、只读） | P0 | M | F-141、`wb_save::timeline`（已合 `f888a23`） | 拖动 scrub 后从最近 keyframe 重放并做 `StateHash@50`/`world_hash@400` 校验；回放中禁用神力/投放；不改原档；`DA-25…28` |
| UI-SCR-10 | 生态系统 / 物种观察台（物种列表/食物网/种群曲线/演化观察台 P0/图鉴） | P0 | M | F-189、`wb_world::ecol`、`Ledger` | 曲线/食物网可读；`species.ron`/图鉴；只读不变式；`R-14`/`CN-08`；`UI-SCR-10` 截图 |
| UI-SCR-11 | 设置（画质/缩放/音量 4 总线+master/键位重绑/语言/无障碍/调试） | P0 | M | `theme.ron`/`keymap.ron`/用户偏好；`Tier` 枚举 | 即改即用 + 持久化；分辨率切换提示；键位冲突检测；不进存档/`world_hash`；`R-18` |
| UI-SCR-14 | 教学 Overlay（ONB-01…12 非模态；V0 子集→V1 全量） | P0 | M | UI-SCR-15、`assets/ui/onboarding.ron`、FHE/ONB 稿 | 12 步可跳过/可重开/不冻结/不拦截；`--play onboarding_full.ron` 末态 `onboarding_step_reached=12`；`ONB-T01…T22` 子集 |
| UI-SCR-15 | 帮助 / 提示 / toast / 对话条（V0 子集：toast/提示条/RefuseReason → V1：帮助 8 节 50 条、bark、toast 上限 5 条） | P0 | M | `help.ron`/`toast.ron`/narrative templates；`Receipt`→toast | 帮助搜索/目录；toast 5 条上限（V1）、优先级 ≥4 停留 6 s；bark 对话条；12 个 `RefuseReason` 文案；`FHE-T07` |
| UI-SCR-17 | 事件 / 通知中心（按重要性排序、类别筛选、跳转定位、未读徽标） | P0 | M | `EventLog`/`HistoryEvent`/`ChronicleEntry`/`ImportanceScore` | 任意事件 ≤3 次点击定位到 tick/位置/当事人/因果链；筛选 chips；未读徽标；`N` 快捷键 |
| UI-SCR-26 | 语言与本地化切换（首次运行/设置内 zh-CN/en；即时刷新） | P0 | S | F-167、`lang/zh_cn.ron`/`en.ron`/`help.ron`/`onboarding.ron`、`LocBundle` | 切换 ≤1 帧；缺 key 回退 zh_cn 且不显示裸 key；字形覆盖 CI；`ONB-T*` 本地化用例 |
| PLY-18 | 时间机器（P0 只读回放观看 + 时间轴 UI；P1 分支/P2 剪辑归 V2/CUT） | P0 | M | F-141、UI-SCR-08、`wb_save::timeline` | 只读回放逐 tick 哈希校验；`FirstDivergence` 定位；不修改原档；`DA-25…28` |
| UI-SCR-18 | 暂停 / 结算 / 世界破坏 / 结局画面 | P1 | M | `CommandKind::Pause`、`Doom`/`RealmFell` 事件、编年史统计 | 暂停菜单（继续/设置/保存/读取/返回主菜单/退出）；末日/灭国结算卡；危险确认（长按/勾选）；`T-MY-11/12`；`S-05` |
| UI-SCR-21 | 世界选择 / 世界画廊（多世界网格/搜索/排序/导入/删除/继续） | P1 | M | UI-SCR-12、`wb_save` header/段 2/3、缩略图 | 卡片网格/搜索/排序/导入导出；损坏档只允许查看/导出；空态；`R-19`；`S2/S3`；`FT-08` |
| UI-SCR-27 | 无障碍设置（减少动效/字号缩放 100/125/150%/高对比/色盲/字幕/重绑/焦点/输入法） | P1 | M | UI-SCR-11、`theme.ron`/`keymap.ron`、`UiScale` | WCAG 2.1 SC 1.4.3/1.4.11；色盲模式；减少动效；字号缩放；`ART-T22`；`ONB-T*` |
| UI-SCR-28 | 首次运行 / 许可 / Credits / 关于（语言→无障碍→画质检测→完成；关于/许可页） | P1 | S | F-177、`CREDITS.csv`、版本/`git_sha`/`data_hash` | 首次运行向导；许可/第三方声明可滚动；构建戳复制；`ART-T20`；`R-19`（S5） |
| UI-SCR-29 | 开局模式与预设（火种/空白/压力；预设下拉；压力档「抽象」标注） | P1 | S | F-38、F-37、V0-05 | 模式卡 + 限制提示；`R-03/04`；`AR-11`；`FT-16`；`display_count_equals_roster` |
| UI-SCR-22 | 全局搜索 / 百科检索（`Ctrl+F`/`/` 命令面板：实体/事件/词条/地点/动作） | P2 | M | 名册/聚落/政权/`EventLog`/编年史/百科 | 去抖 150 ms、结果 ≤50 条、`Enter` 跳转 + 镜头 + 时间轴；空态；`R-07`；`OE-02/03` |

> **E2 的 P0 判定理由**：UI-SCR-07/08/10/11/14/15/17/26 + PLY-18 直接对应 V1-P08（设置/教学/帮助/小地图/时间轴）、V1-P03（生态观察台）、V1-P06（通知中心）。P1 是「完整游戏」的便利与包容页面（结算/画廊/无障碍/首次运行/开局模式），可在 V1a 末到 V1b 补齐；P2 仅全局搜索（可由编年史内搜索 + 通知中心替代）。注意 UI-SCR-15 的「帮助 8 节 50 条」在 V1-P08 明列，因此归 P0；toast 同屏 5 条（V1）与 bark 为 P1 细节。

---

### 2.3 E3 美术/动画/音频打磨（52 条：P0 21 / P1 24 / P2 7）

**目标**：画面从 V0 的 A1-lite 样本线走到 V1 的「26 生境完整 tileset + 过渡 581 帧、40 T0 物种、图标 ≥128（目标 250–320+）、单 pass 光照 + 法线（high）、四时段 + 季节、13 天气视觉、灾害/元素视觉、PF-01…24 子集、72 截图矩阵主体」；声音从 NullBackend 走到「Kira 后端 + ≥4 曲 + ≥40 SFX（目标 16 曲/238 SFX）+ -18 LUFS + 许可/AI 披露 + `--audio-null` 一致」。**管线先行**：`tools/art/{pack_atlas,artqa,fx_check,make_preview}` + `art.lock.json` + `CREDITS/SOURCES` 随资产入库（HB-098/ART-22/20/21）。

**美术 ART（17）**：

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| ART-12 | 13 种天气视觉（单 WGSL 全屏 pass；粒子上限 128/512/2048；<6 px/格 简化） | P0 | M | F-151、`weather_visual.ron`、WGSL | 13 种覆盖（V1-P05 要求 ≥8 种有视觉）；截图；`R10-WX-01`；`ART-T26` |
| ART-23 | 连续缩放与全景概览（I-04 P0：`ZoomLadder` 连续带、锚点漂移 ≤1 虚拟像素、<4 px/格 概览+符号层、摘要金字塔） | P0 | M | F-148、UI-SCR-07、`wb_render` | `AR-21 zoom_ladder_anchor_drift`；`AR-22 overview_region_mask`；`DA-21…24` |
| ART-32 | 小地图/缩略图/概览派生链（每 2×2 格主导生境色；脏时重烘；动态层 5 s 节流） | P0 | S | ART-23、UI-SCR-07 | `DA-23 overview_staleness_bound`；`AR-22`；小地图地形 1 s/覆盖层 100 ms |
| ART-07 | Mythic ≤64×48 / 8 神祇（18 神话 + 神祇 2–4 状态，`myth_tier 4` 恒 LOD3，全图 ≤6） | P1 | L | F-32/F-108/F-107、资产管线 | `ART-T02/T14`；`CN-07`；`AR-17/18` |
| ART-09 | 纹理预算 low ≤16 / medium ≤64 / high ≤128 MiB；利用率 ≥75%；POT；lock 一致 | P1 | S | `pack_atlas --report` | `ART-T19/T20`；`ART-T02` |
| ART-10 | 单 pass 2D 光照 + 自动法线（HDR→tonemap；elev dm + 材质高度 Sobel；emissive 不参与夜色乘法） | P1 | M | F-149、`wb_render::lighting`（已合 `4122a55`） | `ART-T24`；`R10-FC-01/02`；high 档截图对照 |
| ART-14 | 像素特效 PF-01…24（`fx.ron`/`FxDef`/`FxAct`；`fx_check` 9 条；≤2 MiB/≤32 帧/非全屏 one-shot） | P1 | M | F-153（V0 子集）、`tools/art/fx_check` | `fx_check` F1–F9；`ART-T26`；`PF-18`；V1-P09「PF-01…24 子集」 |
| ART-17 | 事件帧（fight 恰一 `hit` 帧；gather/build `impact`；dead 末帧 `corpse`；walk 2 个 `footstep`） | P1 | M | F-154（V0 子集）、`anim_map.ron` | `art_events_align_hit`；`event_frames_exist`；`ART-T03/T13` |
| ART-18 | 距离驱动步态（`phase = floor(dist/stride×N) mod N`；静止冻结；脚点漂移 ≤1 px） | P1 | M | F-45、F-154、`wb_render::anim` | `gait_phase_from_distance`；`foot_anchor_drift`；`ART-T04/T14`；`R-08` |
| ART-31 | 图标三类视觉语法 + 色盲可分（CVD 模拟下仍可分；图层 LUT 温度带明度梯度；疆域三档线型） | P1 | S | ART-19、`icon_check` | `icon_contrast_and_colorblind`（`ART-T22`）；色盲评审 |
| ART-35 | 染色/变体（`Instance.tint` 色系索引+强度；运行期 1D LUT/通道遮罩；变体确定性） | P1 | M | F-55、`wb_render` | `variant_whitelist_and_determinism`（`ART-T25`）；T0 ≤6/T2 ≤2 变体 |
| ART-40 | 画质档与降级视觉（High/Medium/Low/Minimal 资源参数；自动降档 P95 >1.25× 持续 3 s；只降视觉不改模拟） | P1 | M | F-158、`Tier` 枚举 | `PF-11/12`；`ART-T19`；`DEG-01…07`；截图对照 |
| ART-27 | 后处理边界（仅 high 档允许体积光/雾/极光/Bloom；全屏后处理 ≤1 pass；不改 L9 UI） | P2 | S | `wb_render` shaders | 截图/性能基准；`GATE-12` |
| ART-28 | 装饰与风摆（草簇/花/卵石位置 hash；同屏同变体 ≤8；风摆只作用 L1/L5 顶点） | P2 | M | `wb_render` tiles/deco | `detail_density`（M-17）；`ART-T23` |
| ART-33 | 当前渲染进展对照（状态对照项；随 V1 更新） | P2 | S | — | 更新对照表（非功能项） |
| ART-36 | 季节专属帧（4 阔叶树×4 季=64 帧 + 2 套草簇；雪盖 mask 4 级；色偏只作用 L0–L5） | P2 | M | ART-11（V0 子集）、`SeasonTint` | 春季截图（`AR-10`）；`ART-T08` |
| ART-38 | 画面信息密度（16×16 瓦片非透明率 55–85%、边密度 0.20–0.45、色簇 3–7；每生境基瓦 ≥4） | P2 | S | `artqa` | `density_and_detail_metrics`（`ART-T23`） |

**渲染/音频功能 F（11）**：

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| F-05 | 生境过渡混合 581 帧（dual-grid 16 帧/生境 + 3×47 blob + 高频 24） | P0 | L | ART-08（V0 子集）、`wb_render` tiles、资产管线 | `transitions_cover_biome_pairs`：`biomes.len()*16+141+24 == 总数`；`AR-08`；`ART-T08` |
| F-148 | 连续缩放与全景概览（`ZoomLadder` 连续带、锚点保持 `cam'=cam+s/z−s/z'`、<4 px/格 概览四边形 + 符号层 ≤350 实例、`SummaryPyramid`） | P0 | M | ART-23、UI-SCR-07、`wb_render::camera`（已合） | `AR-21/22`；`DA-21…24`；`R10-LOD-01`；锚点漂移 ≤1 虚拟像素 |
| F-151 | 13 种天气视觉（无状态 `f(display_time, view_hash)`；单 WGSL pass；同屏批次 ≤2） | P0 | M | ART-12、`wb_render` | `weather_visual.ron` 覆盖 13 种；`R10-WX-01`；`ART-T26`；V1-P05 ≥8 种截图 |
| F-159 | AudioDirector 总线与声部（4 总线+master、24 声部抢占、40 ms 淡出、80 m 桶合并、限频 12→24/s、事件驱动/真实时间/不随倍率变调/不进 `world_hash`） | P0 | M | `wb_render::audio`（已合 `5bc164b`）、AUD-01/26 | `AUD-T01…T24` 子集；`--audio-null` 哈希一致；`AUD-T13/14` |
| F-160 | 音乐状态机与曲库（16 首音乐九状态机 + 10 stinger + 6 分层；流式） | P0 | M | AUD-04/19、F-159 | `AUD-T01/02/03/04`；切歌/淡入淡出；V1 出口 ≥4 首（V1-P10） |
| F-161 | SFX 与 UI 声音（238 条：UI 24/神力 56/通用生物 16/特定生物 50/人类 31/文明 18/天气灾害 24/环境 19；环境声 7×7 参数化混合） | P0 | M | AUD-05/06/14…18、F-159 | `AUD-T09/10/11/12`；V1 出口 ≥40 条（V1-P10） |
| F-162 | 音频规格/许可/降级（48 kHz；WAV/OGG/FLAC；-18 LUFS；包体 ≤24/56/112 MB；许可白名单/AI 披露；缺失回退；`--audio-null`；无设备降级） | P0 | S | AUD-08/09/10/11/12/13/24 | `AUD-T15/17/18/19/20/21`；`--audio-null` 哈希一致 |
| F-149 | 单 pass 2D 光照（HDR `Rgba16Float`→tonemap；法线/阴影/太阳/环境/季节/昼夜/点光数组/天气乘子；Bloom 仅 high） | P1 | M | ART-10、`wb_render::lighting` | `R10-FC-01/02`；`ART-T26`；high 档截图 |
| F-158 | 渲染质量档与降级（`Tier { High, Medium, Low, Minimal }`；自动降档；只降视觉不改模拟） | P1 | M | ART-40、`wb_render::quality` | `PF-11/12`；`ART-T19`；`DEG-01…07` |
| F-146 | 48B 实例批次与合批（Y 序 48 B 单页图集 5 draw；可见实体 ≤5,000；过绘 low/medium ≤2.5×、high ≤10×） | P2 | M | `wb_render::instance`（已合）、性能实测 | `PF-11`；仅当 1024² 1× 实测 <60 FPS 或过绘超预算时启用（V0 用 Sprite/聚合） |
| F-156 | FrameContract 单一字段表（`frame_contract.ron` 生成 `RenderMirror`/`Invalidation`） | P2 | M | `wb_render` + `wb_api` | `frame_contract_covers_frame_delta`/`render_mirror_no_extra_fields`/`frame_contract_hash_stable`；V0 用 `EntityExtView` 过渡 |

**音频 AUD（24）**：

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| AUD-01 | `bevy_kira_audio =0.27.1` 选型（kira 0.12；关闭 Bevy 默认 audio feature；features ogg/flac/wav/spatial/settings_loader） | P0 | S | 依赖授予表（AUD-25）、`wb_app` | `cargo tree` 依赖门禁；`AUD-T24` |
| AUD-03 | 4 总线 + master（gain=level²）；24 声部按 `(priority+1)×heard` 抢占；40 ms 淡出；80 m 桶合并；限频 12→24/s（UI/prio5 豁免令牌桶） | P0 | M | F-159、HB-088 | `AUD-T06/07/08`；令牌桶/豁免/倍率输入 |
| AUD-07 | cue 表 270 条（事件→cue 映射、mood FSM、需要参数） | P0 | S | `wb_render::audio`（已合） | 36 测试；`AUD-T09`；`AudioEventSource` 接线 |
| AUD-08 | 格式（48 kHz；短音效 WAV 单声道；长音/音乐 OGG；FLAC 母带） | P0 | S | 资产管线 | 资源检查 A10 |
| AUD-09 | 响度（音乐 -18 LUFS-I；一次性 -22；UI -27；循环 -26；环境 -28；峰值 ≤-1 dBTP） | P0 | S | 资产 | `AUD-T15` 响度测量 |
| AUD-11 | 许可白名单/AI 披露（CC0/OGA-BY/CC-BY 4.0；禁 CC-BY-SA/GPL/NC/商业游戏音频；签名音 0% AI；直接条目 ≤30% 并披露；SOURCES/CREDITS/NOTICE） | P0 | S | 资产台账 | `AUD-T19/20/21` |
| AUD-14 | UI 声音 24 条（点击/悬停/确认/取消/拒绝/打字/开关面板/滑块）与 toast/禁用态联动 | P0 | S | F-161、UI-SCR-04/15 | `AUD-T09`；UI 走查 |
| AUD-23 | 验收套件 `AUD-T01…T24` | P0 | M | 全部音频项 | 覆盖/缺失/响度/循环缝/并发/`--audio-null`/哈希/CPU 内存/许可 |
| AUD-24 | 资产目录与登记（`assets/audio/{music,sfx,ambience,ui,licenses}`；SOURCES/CREDITS/lock；命名规范） | P0 | S | 资产管线 | 文件检查；CREDITS 生成 |
| AUD-25 | 第三方依赖授予（`bevy_kira_audio` 精确版本入根 `[workspace.dependencies]` 与依赖授予表/`TOOLCHAIN_COMPLIANCE_REPORT`） | P0 | S | `TOOLCHAIN_DECISIONS` | `cargo tree` 门禁 |
| AUD-26 | kira 后端接入 `wb_app`（audio plugin 装配、总线初始化、资源键加载、与 UI/速度条/暂停联动） | P0 | M | AUD-01、`feat/i6-audio-kira`（在飞 `3510428`）、V0-09/10/12 | 启动走查 + 截图/日志；`--audio-null` JSONL |
| AUD-04 | 16 首音乐（九状态机）+ 10 stinger + 6 首分层 | P1 | L | AUD-19、资产 | `AUD-T01…04`；V1 出口 ≥4 首，V1.x/V2 扩到 16 首 |
| AUD-05 | 238 条 SFX（UI 24/神力 56/通用生物 16/特定生物 50/人类 31/文明 18/天气灾害 24/环境 19） | P1 | L | F-161、资产 | `AUD-T09/10`；V1 出口 ≥40 条，V1.x/V2 扩到 238 条 |
| AUD-06 | 环境声 7×7 参数化混合（随群系/天气/时段/海拔/水/树林/人口/灾害） | P1 | M | 资产、`wb_render::audio` | `AUD-T11/12` |
| AUD-10 | 体积（包体 ≤24/56/112 MB；运行时音频内存 ≤32/56/88 MiB） | P1 | S | 资产 | `AUD-T17/18` 测量 |
| AUD-15 | 神力音效 56 条与 `PowerOp` 一一映射（起手/命中/持续/失败拒绝/结束） | P1 | M | F-161、F-98…103 | `AUD-T09`；`T-PW-*` 走查 |
| AUD-16 | 天气/灾害音 24 条与 13 天气/9 灾害映射；循环无缝 | P1 | M | F-161、F-97/F-151 | `AUD-T16` 循环缝 |
| AUD-17 | 生物/人类音（通用 16 + 特定 50 + 人类 31；`fx_events`/`Cue` 事件驱动；80 m 桶合并） | P1 | M | F-161、F-154 | `AUD-T05/07` |
| AUD-18 | 文明音 18 条（建造/拆除/战斗/和平/节日/科技/灭亡等） | P1 | S | F-161、F-88/182 | `AUD-T09` |
| AUD-19 | 音乐九状态机（标题/白昼/夜晚/战斗/灾害/庆典/暂停/结局/加载） | P1 | M | AUD-04、`wb_app` 状态 | `AUD-T03/04`；平滑交叉淡入淡出 |
| AUD-20 | 音频设置（4 总线 + master 滑条 0–100%、静音、持久化；`--no-audio`/`--audio-null`/F10 静音） | P1 | S | UI-SCR-11、AUD-03 | 设置走查；`AUD-T*` |
| AUD-21 | 字幕/无障碍（关键音效可选可见提示/字幕；无音频可完整游玩；音频不承担唯一通道） | P1 | S | UI-SCR-27、AUD-14…18 | 无障碍评审；`AUD-T*` |
| AUD-22 | 性能（独立音频线程/流式；CPU/内存预算；零卡顿/爆音；启动 3 秒内可播首帧） | P1 | M | AUD-03/10 | `AUD-T17/18` |
| AUD-27 | 加载期静默/淡入（开局与读档不爆音；读档后按当前状态重置音乐/环境） | P1 | S | AUD-19、`wb_app` 读档 | `AUD-T20/22` |

> **E3 的 P0 判定理由**：V1-P09 要求 26 生境过渡（F-05）、单 pass 光照/天气视觉（ART-12/F-151）、连续缩放概览（ART-23/F-148/ART-32）；V1-P10 要求 Kira 真接线（AUD-01/26 + F-159…162 + AUD-03/07/08/09/11/14/23/24/25）。P1 是「全量观感与曲库/SFX 铺开」；P2 是后处理/风摆/季节帧/信息密度/实例批/FrameContract——按 §4.1 最先可砍，但**注意**：V1-P09 明列「季节」与「PF-01…24 子集」，因此 ART-11（V0 四时段→V1 季节）与 ART-14（PF 子集）在验收口径上需保留最小实现（ART-14 列 P1，Iter-10 完成子集）。

---

### 2.4 E4 引导与首小时体验（3 条：P0 2 / P1 1；另含 V0 子集→V1 全量与 FHE V1 7 条）

**目标**：V0 的「最少提示 + 最小键位」升级为完整 FHE：ONB-01…12 完整 12 步（含 ONB-09 灾害与救援 / ONB-10 龙来了 / ONB-11 时间会记住一切 / ONB-12 世界交给你了）、帮助 8 节 50 条 + 搜索、toast 20 条（同屏 5 条 V1）、bark 对话条、`NarrativeLog` 模板 12 条、FHE 节拍 B0–B9 全段、5 人 FHE 走查（FHE-T17）与 3 人内测记录闭合 G-8；首小时承诺「3 次点击内看到活着」「不打断/不空转/不越界」保持。

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| PLY-03 | FHE 节拍 B0–B9（好奇→发现→掌控→惊喜→牵挂→拥有感→叙事与分享；映射 FHE-S1…S5） | P0 | M | PLY-02（V0）、UI-SCR-14/15/17、FHE 稿 | 5 段时间线人工/脚本走查表；每段成功信号可观察；`FHE-T01…T20` 全量 |
| PLY-23 | 教程 ONB-01…12（非模态、可跳过/可重开、不教 Mod/LLM/联机/脚本） | P0 | M | UI-SCR-14、`assets/ui/onboarding.ron`、`profile/onboarding.ron` | `ONB-T01…T22`；`--play onboarding_full.ron` 末态 12；教学开/关 2,000 tick `world_hash` 一致 |
| PLY-28 | 玩家画像与节奏（时间换算 10 tick/s、400 tick/年、100/季、40/账期月、240/昼夜日；首小时跨 5–30 模拟年） | P1 | S | 设计校验/走查 | 人工走查记录；`OE-*`；文档口径一致（NFR-34） |

**E4 相关（不计入 142）**：`FHE-T06`（口径 B 三操作组）、`FHE-T13`（`onboarding_full` 12 步链）、`FHE-T14`（`onboarding_full`/`first-year` 完整场景汇总）、`FHE-T17`（5 人可用性走查，V0b 前完成）、`FHE-T18`（真音频后端/资产，与 V1-P10 同批）、`FHE-T19`（六视口/伪本地化/字号缩放/无障碍全套）、`FHE-T20`（全量汇总）；`HB-104`（ONB-09…12 + 50 条帮助 + toast 5 条 + 5 人走查）；V0 子集→V1 全量：F-168（三剧本+ONB-12 步）、UI-SCR-14/15、PLY-24（帮助/提示/toast/bark/模板）。**FHE-T17 5 人走查**排在 Iter-9（V1a 末），3 人内测在 V0/M9 前完成（D43 ④）。

---

### 2.5 E5 系统打磨（13 条：P0 5 / P1 5 / P2 3）

**目标**：运行期世界「真的在演化」——气候/风/季节/火/水/演替、元素反应与 ElemOp 队列、字段级存档迁移、时间轴回放核心、BenchReport 四档基准、长跑与报告、模拟 LOD/宏观积分/流场（P2）。生态/气候是 V1-P03/P05 的底座；长跑/基准是 V1-P12 的底座。

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| F-23 | 粗格气候场（运行期 `ClimateGrid` 128²/256² + 双线性 + 海拔递减 + 雨影） | P0 | M | `wb_world` 生成期气候已有；`feat/i6-eco` 已合 `f7b8e3d`；T-next-04 | `T-WG-14/15`；`T-ECO-*`；运行期气候循环断言 |
| F-24 | 风场与季节（`WIND` 场、季节相位 100 tick/季、`climate-season` 场景） | P0 | M | F-23、`wb_world` | `T-WG-14/15`；`T-WX-01`；季节分布断言 |
| F-27 | 植被演替（`state.stage` + 暖层 `recover` 最大 20 季度；火烧尽后留种恢复） | P0 | M | `wb_world::ecol`（已合）、F-25 火模型 | `T-HZ-02`；`R-14`；演替场景断言；V1-P03 生态链 |
| F-141 | 时间轴回放核心（I-06 P0：`ReplayCheckpoint`/`KeyframeRef`/`cursor_tick`；从最近 keyframe 重放到精确 tick 并校验 `StateHash@50`/`world_hash@400`） | P0 | S | `wb_save::timeline`（已合 `f888a23`）、UI-SCR-08 | `DA-25…27`；`AR-23`；只读不改原档 |
| F-174 | 长跑与报告（`wb_headless longrun --ticks 20000` ×3 种子、`--ticks 32000 --genealogy`、`--eco-run`；长跑报告 JSON + 不变量 + 事件摘要；`audit_violations=0`） | P0 | M | `wb_headless` longrun（V0-18 已合 `cf199bf`）、V0-08 真驱 | `ST-08/09`；`SA-01…14`；`CN-08`；V1-P12 |
| F-17 | 元素反应/热-水-汽交互（热/冷/水/汽/熔岩/酸/油/泥/沙 反应表；`ElemLayer::step` 增量步；活跃上限与 `elem_backlog`） | P1 | M | `wb_world::elem`（已合）、F-19、HB-084 | `T-ELEM-*`；`PF-05`；活跃上限 8k–12k/tick + 轮转 |
| F-19 | ElemOp 写入队列（熔岩/酸/沙/烟/蒸汽经 `ElemOp` 入 `PendingElemOps`；`ELEM_OP_CAP_PER_TICK=8`/`ELEM_OP_CELLS_CAP=4096`；超限 `elem_op_backlog`） | P1 | M | `wb_sim::wx`、`wb_world::elem` | `T-ELEM-*`；`T-HZ-*`；超限可观测不静默丢 |
| F-26 | 水枯荣/冰封/连通（`state` 冰位；`flow_dir` 低 5 位；分流守恒） | P1 | M | F-23/24、`wb_world::eco` | `T-ECO-*`；分流守恒 |
| F-134 | 字段级迁移（`migrate.rs`、`schema_version`/`data_hash` 校验、样例档库 + CI `migrate_all_samples`） | P1 | S | `wb_save::migrate`（已合 `1736fc8`） | `DA-09`；`M-12-06/07`；旧档可读或明确拒绝 |
| F-171 | BenchReport 与四档基准（`wb_headless bench --profile all --content C0/C1/C2 --json`；3 次取 P95 中位；回归门槛退化 >10%/alloc 0→非 0/`unknown_rate >5%`） | P1 | M | `wb_headless` bench（V0 骨架）、`feat/i6-perf-regress` | `PF-01…17`；`T-PF-01`；`R-20`；BenchReport 必填字段 |
| F-66 | 模拟 LOD 0–3（LOD0 统计/LOD1 群代理/LOD2 完整个体/LOD3 英雄级；由持久分区决定，不由相机决定） | P2 | L | 分区 `Loaded/Settled/Periphery/Background` | `AR-12`；`DA-07`；`lod_expands_to_ids`；V1 可先只做 0/2/3 |
| F-67 | 宏观积分与观察者一致（`INTEGRATE` 默认关闭；`DA-11` 严格等价；`observer_consistency_100t`） | P2 | L | I-04、F-66 | `DA-08/11`；`T-PERF-13…18`；多尺度（D27）后续 |
| F-71 | 流场（多目标寻路；缓存上限 8 场；过期校验；默认 1 片/tick） | P2 | M | `wb_path::flow`（已合）、HB-082 | `PF-04`；`FT-11`；V1 用局部 A* 已够（V0 原型 9.3–10.3 ms 待优化） |

---

### 2.6 E6 本地化/无障碍/设置（5 条：P0 2 / P1 3）

**目标**：zh-CN/en 双语全量 key + 伪本地化 +30% + 字形覆盖 CI；WCAG 2.1（正文 ≥4.5:1、非文字 ≥3:1）、六视口不重叠/不截断、字号缩放 100/125/150%、色盲（deuteranopia/protanopia）可分、减少动效、按键全重绑、焦点环、IME 过滤；图层总表 12+3。

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| PLY-25 | 本地化 zh-CN/en（文本 key 规范与长度上限、伪本地化 +30%、中文截断规则、缺 key/缺字形 CI 拦截；`help.ron`/`onboarding.ron`/`lang/*.ron`） | P0 | M | `wb_data::loc`（已合）、UI-SCR-26、字体子集 | 缺 key/缺字形 CI 0；伪本地化矩阵不破版；`ONB-T*` 本地化用例；`ART-T36` 字形覆盖 |
| NFR-46 | 本地化（NFR）：zh-CN/en 全量 key；字形覆盖 CI；伪本地化 +30%；数字千分位/等宽 | P0 | S | PLY-25 | `CONTENT_ONBOARDING` §8；11 §6.2；`ART-T36` |
| PLY-26 | 无障碍（WCAG 2.1 对比度、色盲可分、减少动效、字号缩放、焦点可见、语义树、按键全重绑、IME 过滤） | P1 | M | UI-SCR-27、F-167 | 11 §9.4/§9.5；`ART-T22`；`ONB-T08/12/13/14` |
| NFR-45 | 可访问性（NFR）：WCAG 2.1 SC 1.4.3/1.4.11；六视口不重叠/不裁剪（4 时段×3 缩放×6 视口矩阵）；触控目标 ≥44 px | P1 | M | PLY-26、UI-SCR-11/27 | `AR-10`；`R-18`；`hud_does_not_overlap_in_six_viewports`；`FHE-T19` |
| F-165 | 图层总表 12+3（12 `LayerId` + 疆域 3 子模式；`LayerState` 仅视图；图层切换 `world_hash` 不变；LUT 烘焙 64/256 色；`OverlayLegend`；调试数据视图 13 项仅 debug） | P1 | M | `wb_render::overlay`、UI-SCR-04、V0 子集 2–3 图层 | `layer_toggles_never_change_world_hash`；`AR-20`；V1-P08「图层切换 7 类」 |

> 相关（V0 子集→V1 全量，不计入 142）：F-167（主题/字体/无障碍：9 令牌主题 + Fusion Pixel 12/24 + Noto 子集 13/16 + 缺字回退链 + 对比度/焦点/语义树/减少动效/色盲/字号缩放）、F-166（输入/暂停/撤销 UI/快捷键：全键位可重绑 + 冲突检测 + IME）、F-163（工具栏/图标注册表全量派生 ≈250–320+）、F-164（面板字段全量注册）。E6 的硬门是 **V1-P08 的语言切换 + NFR-46**；无障碍全量按 V1-P08 的「设置页（含语言/键位）」与 V1b 的「六视口/伪本地化/字号缩放」在 Iter-11 收口。

---

### 2.7 E7 稳定性/性能/兼容/Mod 基础（9 条：P0 4 / P1 4 / P2 1）

**目标**：把 V1 新系统（生态/气候/元素/神力/文明/音频/UI 页面）纳入稳定性与性能红线：20,000 tick ×3 种子长跑无崩溃/无守恒违例；性能回归 harness（32 项阈值）进 CI；PathQueue/环境/天气/灾害子预算与内容档缩放有门禁；内容可扩展性（`wb_data validate → lint → smoke` CLI、新增物种 ≤4 文件 0 行 Rust）与替换演练制度化；安全/沙箱（Mod 仅数据 overlay、debug bridge 仅 feature、发布构建不链接 egui、LLM 默认关）；可复现 release；内容规模 40→120（P2，batch2 冻结）。

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| NFR-19 | 性能·回归门禁（P95 退化 >10%、`alloc_per_step.p95` 0→非 0、`unknown_rate >5%`、`rules_evaluated_per_tick` 异常放大 → CI 失败；3 次取 P95 中位；附 `git_sha`/`data_hash`/`content_hash`/`rule_hash`/主机） | P0 | M | `feat/i6-perf-regress`（在飞 `036b4bd`）、F-171 | `PF-15`；`T-PF-*`；CI `perf-regression` job 有报告无 regression |
| NFR-44 | 体量/构建（单二进制/安装包；启动 ≤冷启动预算；`cargo build --release` 可复现 `lto=thin`/`codegen-units=1`；不写 C 盘构建缓存） | P0 | M | 打包脚本、`CARGO_TARGET_DIR` | release 构建可复现；体积预算；启动时间实测带状态戳 |
| F-34 | 无人大世界长跑 `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns`：`balance_ok=true`、桶溢出 0、`closing==census`、无 panic；三种子 20,000 tick 不爆炸/不全灭 | P0 | M | `wb_headless --eco-run`、F-23/24/26/27、`wb_world::ecol` | `CN-08`；`v3_eco_smoke`；`--eco-run` 报告 |
| F-126 | 内容可扩展性（新增 1 普通物种 ≤4 文件/0 行 Rust/≤0.5 人日；1 规则 ≤2 文件/≤1 小时；1 建筑 ≤3 文件/≤1 人日；`wb_data validate → lint → smoke creature:<id>`） | P0 | M | `wb_data` CLI（`feat/i6-headless-validate-content` 在飞 `f0ad109`）、content schema | `R-24`；`CN-14`；演练报告；V1-P14 |
| NFR-16 | 性能·寻路（`PathQueue` 1.0 ms/tick P95 峰值上限、常规 0.20–0.40 ms 摊销；固定工作量配额） | P1 | S | `wb_path::queue`（已合）、HB-082 | `PF-04`；`GATE-08`；`path_ms_p95` 在预算内 |
| NFR-17 | 性能·环境/天气/灾害（2a 0.30/0.60 ms、2b 0.25/0.50 ms；天气子帽 ≤0.13 ms；活跃元素 ≤64k/tick；`elem_backlog`/`weather_cover_blocked`/`hazard_budget_exceeded` 可观测） | P1 | M | F-17/19/23/24/97、HB-084 | `PF-05/06`；`STG-*`；预算内或登记差距 |
| NFR-18 | 性能·内容档缩放（`rules_evaluated_per_tick`/`ai_evals_per_tick` 随实际求值线性；C0/C1/C2 = 40/150/300+ 物种） | P1 | M | `wb_data::dsl`、F-124、HB-085 | `PF-07`；`CN-13`；C0 基准；C1/C2 登记 |
| NFR-40 | 安全/沙箱（Mod 仅数据 overlay；`debug_bridge` 仅 feature 且 127.0.0.1+token；发布构建不链接 egui；LLM 仅叙述层、防提示注入双 System 隔离） | P1 | S | `wb_mod`（已合）、`wb_narrative`（已合）、`wb_app` features | 23 §5.5；24 §4.4；11 §1.6；发布构建依赖检查 |
| NFR-28 | 内容规模（40→120→300–500；可求值规则 20,000–50,000；C1/C2 基准） | P2 | L | HB-093（content-batch2 60 物种修复/审校）、R0 v0.4 | `CN-13`；`R-21`；**维持 D43 冻结**：V1 守 40 T0 物种，batch2 仅数据不接运行时；解冻需主进程裁决 |

> 相关 open/P1（HB V1 波次 30 条中属 E7 者）：HB-009（`wb_render` 职责收窄/feature 化）、HB-024（R0 v0.3.2 勘误承接：18C 三子块/16B `ecology_state`/段 10 游标/`StageSeeds[16]`）、HB-025（替换演练制度化）、HB-048（长跑/压力/边界测试补齐）、HB-068（覆盖率/变异测试）、HB-070（GATE-03/05/06/08/09/10/11/12 激活路线）、HB-081（ecol 5.3 ms 尖峰切片）、HB-082（流场 1 片/tick）、HB-083（worldgen 526 ms 预算/并行）、HB-084（元素 CA 活跃上限+轮转）、HB-085（AI 规则/JobClaim 门控）、HB-086（存档 ≤8 MiB 需 zstd/lz4）、HB-087（bench 整机基线 EV-P88+）、HB-088（音频限频令牌桶）、HB-089（渲染 P2 批）、HB-110（原型性能资产迁移）——逐条归属见 §2.9。

---

### 2.8 E8 平台/构建/发布（2 条：P0 2 / P1 0 / P2 0）

**目标**：Windows 离线单包双击可运行（无网络依赖、`--no-llm` 默认、模板 fallback）；许可/CREDITS/第三方声明/AI 披露齐全；干净机断网 `first-minute` 通过；版本/`git_sha`/`data_hash` 可见。

| ID | 名称（简） | 优先级 | 规模 | 依赖 | 验收 |
|---|---|---:|---|---|---|
| F-175 | 离线可运行单包（单二进制/安装包 + assets；离线双击可运行；无 Key 可跑模板 fallback） | P0 | M | NFR-44、`wb_app` 发布构建、资产打包 | `R-19`；`OE-01`；`EV-DEMO-05`；干净机断网启动 `first-minute` |
| F-177 | 许可与合规（`CREDITS.csv`、`THIRD_PARTY_NOTICES.txt`、`SOURCES.csv`、AI 辅助资产汇总/Steam/itch 披露表；`art-vX.Y` 标签与 lock 冻结） | P0 | S | 资产台账（ART-20/21、AUD-11/24、HB-040） | `ART-T20/T21`；`license_compliance_and_credits`；CREDITS 屏文本测试 |

> 不属 V1（V2/V4）：F-176 跨平台一致性报告、F-178 文档随包、F-179 多平台目标、NFR-21/22/31/47（详见 §4）。

---

### 2.9 相关 open/P1 条目归属（不计入 142，但不做就过不了 V1 出口）

**(a) T-next V1 5 项**（`GAME_DEV_REQUIREMENTS.md` §7.5；`MVP_SCOPE_TRIAGE.md` §1.7）：

| 任务 | 名称 | 对应 Epic | 备注 |
|---|---|---|---|
| T-next-04 | `i3-m2-climate-eco`：运行期 `ClimateGrid`/`WIND`/季节/火 `SPREAD_LUT`/水枯荣冰封/演替 | E5（F-23/24/26/27） | Iter-6 关键路径；依赖 `i6-eco` 已合（`f7b8e3d`）与 P1 尖峰修复（HB-081） |
| T-next-05 | `i3-m5-custody-jobs-build`：custody/Job/Reservation/有界匹配/四阶段建造/载具 | E1（F-46/61/62/182）+E7 | 在飞 `256dbb5`；V1a Iter-7 关键路径；载具 F-181 属 V2 |
| T-next-11 | `i5-ui-minimap-overview`：小地图 + 全景概览 + `SummaryPyramid` + 连续缩放 | E2/E3（UI-SCR-07、F-148、ART-23/32） | Iter-8；HB-102 |
| T-next-14 | `i6-audio-kira-merge`：Kira 接入 + 首批音频资产 | E3（AUD-26/01、F-159…162） | 在飞 `3510428`（`feat/i6-audio-kira`）；HB-100；Iter-6 接入 + Iter-10 全量 |
| T-next-16 | `i6-onboarding-l10n-a11y`：双语/首次运行/设置/无障碍/崩溃恢复/模式页 | E2/E4/E6（UI-SCR-11/26/27/28/29、PLY-25/26/27） | Iter-8/9/11；HB-103/104 |

**(b) HB V1 波次 30 条**（`HARDENING_BACKLOG.md` §1；按 Epic 归属）：

| Epic | HB 条目 | 摘要 |
|---|---|---|
| E1/E5 内容与系统 | HB-091（能力/效果四类 Def + `SpreadDef` 进 `wb_data`）、HB-092（registry 增量登记 status_effects 53/tags 34/intents 4/states 3/events 17）、HB-093（content-batch2 83 条断言失败修复 + 60 物种审校，**冻结，V1 恢复**）、HB-095（阶段 2a 运行期气候/风/季节/火/水/演替并入 Simulation） | Iter-7/11；HB-093 受 D43 冻结约束（V1 可只做数据修复不接运行时） |
| E3 美术/音频 | HB-097（美术资产全量：季节帧/事件帧/距离步态/26 生境过渡 581 帧/40 物种全套/13 天气视觉/PF-01…24/72 截图矩阵）、HB-098（美术管线原型迁移：artqa-pipeline/pixelfx/render-ext）、HB-099（`AnimEventKind` 缺 `Death` 等 G-5 + 图标注册表）、HB-100（Kira 0.27.1 后端接入 `wb_app` + 首批资产）、HB-101（音频 cue 表 RON 数据化 `sound_defs.ron`/`sfx_map.ron` + `AudioEventSource`）、HB-110（原型性能资产 `[原型未迁移]` 迁入正式基准） | Iter-6/10/11；HB-088（音频限频令牌桶）与 HB-089（渲染 P2 批）归 E7/E3 交界 |
| E2/E4/E6 V1 功能 | HB-102（小地图/全景概览/连续缩放/SummaryPyramid）、HB-103（双语 en + 无障碍全量 + 首次运行/画廊/全局搜索/设置页）、HB-104（完整 12 步教学 ONB-09…12 + 50 条帮助 + toast 5 条 + 5 人 FHE 走查）、HB-106（回放只读 UI UI-SCR-08 + 时间轴只读）、HB-107（多神力完整 12/41+10 项 + 13 天气视觉 + 9 灾害 + 40 物种规则内容广度） | Iter-6/8/9/10/11 |
| E7 架构/测试/性能 | HB-009（`wb_render` 职责收窄 audio/atlas feature 化 + `RenderBackend` 契约）、HB-024（R0 v0.3.2 勘误承接）、HB-025（替换演练制度化）、HB-048（长跑/压力/边界测试）、HB-068（覆盖率/变异测试）、HB-070（GATE 激活路线）、HB-081（ecol 尖峰切片）、HB-082（流场 1 片/tick）、HB-083（worldgen 预算/并行）、HB-084（元素 CA 活跃上限）、HB-085（AI 规则/JobClaim 门控）、HB-086（存档 ≤8 MiB zstd/lz4）、HB-087（bench 整机基线） | Iter-6/11 |
| 音频性能 | HB-088（音频限频令牌桶 + UI/prio-5 豁免 + 倍率输入） | Iter-6/10 |

**(c) FHE V1 7 条**：`FHE-T06`（口径 B 三操作组）、`FHE-T13`（`onboarding_full` 12 步链）、`FHE-T14`（官方场景汇总 + 新手预设 1024²/3271/火种/初火界/预热 150/presim 800）、`FHE-T17`（5 人可用性走查）、`FHE-T18`（真音频后端/资产）、`FHE-T19`（六视口×字号/伪本地化/无障碍全套）、`FHE-T20`（全量汇总）→ 归 E4（Iter-6/9/11）。

**(d) V0 子集→V1 全量（约 26 条，不计入 142，但属 V1 范围）**：F-100/101/102（神力 B/C/D 从 V0 子集扩到 10/13/12 项全量）、F-33/96（13 天气全谱）、F-29（生态 13 列账全量）、F-31（全行为组）、F-21（24 元素视觉全量）、F-45（动作表现事件帧）、F-55（全 ramp 变体）、F-92（12 套命名语言）、F-150（季节/点光/阴影）、F-152（灾害/元素全表）、F-153（PF 全量）、F-154（事件帧/AnimLod）、F-155（72 张矩阵）、F-163（图标注册表全量）、F-164（面板字段全量）、F-166（全键位重绑）、F-167（完整无障碍）、F-168（三剧本 + ONB-12 步）、F-169（`wb_headless` 全 13 子命令）、UI-SCR-05（51 项全谱）、UI-SCR-09（故事卡/百科/搜索）、UI-SCR-12（画廊/导入导出）、UI-SCR-14（12 步）、UI-SCR-15（帮助 50 条/bark）、ART-06（40 种全量）、ART-08（581 帧）、ART-11（季节/点光）、ART-13（全表）、ART-15（72 张）、ART-19（全注册表）、ART-30（字体子集）、ART-34（全 tag）——这些在 §2 的 Epic 表里以「依赖/相关」出现，验收归入对应 V1-P 条目，不再单列计数。

---

## 3. V1 迭代计划（Iter-6…Iter-12）

### 3.0 节拍总则（沿用 `AGILE_PLAY_PROTOCOL.md` PWP v1.1 与 `MVP_SCOPE_TRIAGE.md` §4）

- **每迭代 1 个可运行可玩 build 增量** + 迭代末冷启动试玩 10 问（`synthesis/qa/playtest-v1-iter-N.md`，≥7/10 且无阻断级困惑 = 过；5–6 = 有条件过；≤4 或阻断 = 不过，下一迭代不加新功能先修）+ 复盘（`synthesis/qa/retro-v1-iter-N.md`）。
- **每个 wave**：`T+1.5` 冻结派发、`T+2` 验收；合并列车 1 列（每列 ≤5 PR）、合一个验一个；WIP 限参考 PWP §8（Builder ≤16、审校队列 ≤8、内容/美术预备 ≤4、Steward/巡检 1–3、冷启动试玩 1–2、备用 2–4；热点同 crate ≤2）。
- **质量红线不降**（D26/D42/D43）：`fmt` / `clippy -D warnings` / `cargo test --workspace --locked` / 确定性 L1（双跑 + DA-06）/ 依赖方向 `cargo tree` 门禁 / `#![forbid(unsafe_code)]` + 新增零生产 `unwrap/expect` / 独立审校（含架构分层 + D40 贡献）/ 截图与带状态戳证据 / 内容校验与 `artqa` / 许可合规 / 性能稳定红线；存量债入 HB 台账、新增零容忍。
- **`verify_v1` 两档**（建议，见 §3.9）：`verify_v1 --lite`（≤4 分钟：fmt/clippy/test 快筛 + `v1_slice` 场景 + 双跑 + DA-06 + 截图冒烟 + 指标对比）每合并/每 wave 末；`verify_v1` 全量（= `verify_v0` 全量 + V1 场景 + 72 截图主体 + 音频 LUFS + l10n/a11y 矩阵 + 20k 长跑 + 性能回归）每迭代末（Iter-8 起）。
- **并行任务数**：按 D34 现行 37 槽位口径估算（含主进程外子进程 37）；每迭代列「建议并行数（Builder+Reviewer+合并+试玩+Steward）」，实际由主进程按在飞清单调配。
- **预提交砍单**：每迭代的「可砍项」按 §4.1 有序清单执行；**永不砍**（沿用 PWP §3.2）：① 单一 `GameSession` 真相与真实渲染绑定；② 存读档往返一致 + 确定性双跑；③ 性能/稳定红线；④ 观察器 + 事件/编年史最小集 + toast/拒绝原因；⑤ 真实像素美术最低线（成品线，不砍成占位）。

### 3.1 Iter-6「V0b 关闭 + 神力/灾害/天气扩谱」（V1a-1；V1 第一迭代）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | ① V0b 正式关闭（dragon 6 状态、`first-accident` 龙版、`first-year`、12 神力、ONB-09…12）；② 神力从 12 项扩到 **≥20 项**（A 地形 6 + B 天气 10 + C 核心 8 + D 核心 8 + E 核心 6，覆盖 V1-P04）；③ 灾害 4+ 类可触发可恢复、13 天气 ≥8 种有视觉表现；④ 通知中心 + 故事卡首版（4 模式）；⑤ Kira 真接线（`--audio-null` 一致）+ 首批 SFX。 |
| **包含条目** | F-110、PLY-07、PLY-08、PLY-09、F-122、F-99、F-103、F-97、F-23、F-24、F-27、F-151、ART-12、UI-SCR-17、F-118、F-119、AUD-01、AUD-26、F-159、F-160、F-161、F-162、F-168（全量）、UI-SCR-14/15（全量）、PLY-03、PLY-23、HB-104、HB-088、HB-100、HB-081、T-next-04、T-next-14（接入段）；V0 子集→全量：F-100/101/102 剩余、F-33/96 全谱、F-152 全表、F-153 子集 |
| **依赖** | V0/M9 关闭；`wb_sim::powers`（`b4563fb`）与 40 占位 handler 模板化；`wb_sim::wx`（已合）；`feat/i6-eco`（已合 `f7b8e3d`）与 HB-081 尖峰修复；`feat/i6-audio-kira`（在飞 `3510428`）合入；V0-08 真驱（T7）用于 `first-accident`/`first-year` 场景 |
| **并行任务数** | **12–14**：神力 handlers 3（A/B/C/D/E 模板化）、灾害/天气/气候/生态 2、天气/灾害视觉 2、编年史/故事卡/通知中心 2、FHE/ONB 2、Kira 音频 1、资产/审校/合并 2 |
| **DoD（出口检查）** | ① V1-P04 PASS（≥20 项神力，preview==resolve、冷却/撤销/存档保留）；② V1-P05 PASS（≥8 天气视觉截图 + ≥4 类灾害触发→恢复 + 耦合断言）；③ V1-P11 PASS（`first-minute`/`first-accident` 狼+龙/`first-year`/`v1_first_power` 四场景 exit 0、断言全 PASS、双跑 hash 一致）；④ V0b 关闭清单全过；⑤ `verify_v1 --lite` 绿；⑥ 冷启动试玩 10 问 ≥7/10；⑦ 独立审校 PASS（D40 贡献 + 架构分层）。 |
| **可砍项** | E 组 `doom_start`/`combo` → V1b；C 组 `tornado`/`hurricane`/`locust`/`avalanche` 等 → V1b；故事卡 12 模式先 4 模式；dragon 只做最小 6 状态；`first-accident` 龙版可缩为「dragon 存在 + 6 状态可辨 + 因果可查」；`first-year` 先跑通 400 tick 场景（不扩长）；Kira 先 Null + 首批 10 SFX。 |
| **出口检查** | `playtest-v1-iter-6.md`（10 问 ≥7/10）；`verify_v1 --lite`；V1-P04/P05/P11 证据入 `evidence-ledger`；V0b 关闭记录入 `iteration-log.md` |

### 3.2 Iter-7「文明/经济/劳动闭环」（V1a-2）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | 世界有「社会」：人真的去采集/搬运/回仓/入账（custody/Job/Reservation/有界匹配）；物品/库存/配方/市场/贸易；聚落派生/政权/战争/继承/迁徙/建造四阶段/技能职业；玩家在 20–30 分钟里看到聚落从营地→村落→冲突→贸易→继承事件，观察器能读关系/经历/个人传，编年史能追一人生平（V1-P02）。 |
| **包含条目** | F-46、F-61、F-62、F-75、F-76、F-77、F-78、F-83、F-88、F-53、F-95、F-40、F-182、F-79、F-84、F-85、F-86、F-87、F-89、F-80、F-82、F-48、F-56、F-26、F-17、F-19、F-38、PLY-27、F-12、F-187、HB-095、T-next-05；V0 子集→全量：F-29 13 列账、F-31 全行为组、F-92 命名 |
| **依赖** | Iter-6 出口；`feat/i3-m5-custody-jobs-build`（在飞 `256dbb5`）合入；`wb_sim::econ/poli/life/ai`（均已合数据层）；`wb_headless` 真驱（T7）；`content/` 商品/配方/建筑/科技/职业表（已合 `46f4fda`，含 registry-addendum 待合 `c5ac439`） |
| **并行任务数** | **10–12**：custody/Job/匹配 2–3、经济 2、聚落/政权/战争 2、继承/家庭 1、建造/技能 1、观察器 tabs + 编年史 1、审校/合并 2 |
| **DoD** | ① **V1-P02 PASS**（火种规格 + 家庭/分家/迁居/生育/继承在观察器与编年史可追溯，一人生平 ≤3 次点击定位）；② **V1-P01 提前版试玩**（3 种子各 10–15 分钟）出现不同的聚落/贸易/冲突/家族事件；③ F-46/61/75/77/78/88 场景断言 + 长跑 400 tick 对账 `audit_violations=0`；④ 观察器「关系/经历/个人传」tabs 截图；⑤ 冷启动试玩 10 问 ≥7/10；⑥ 独立审校 PASS。 |
| **可砍项** | F-84 科技 DAG、F-85/86/87 政权/领土/外交（保留 F-88 最小战争：动员→接触战→胜负→`RealmFell`）、F-182 建造四阶段、F-40 技能、F-62、F-48、F-56、F-79、F-80、F-82、F-89（→ V1b/V1.x）；F-17/19 元素反应先做火/水/熔岩 3 类。 |
| **出口检查** | `playtest-v1-iter-7.md`；V1-P02 证据；V1-P01 提前版评分卡；`verify_v1 --lite` |

### 3.3 Iter-8「UI 页面 14 个 + 小地图/回放/生态观察台」（V1a-3）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | 14 个 V1 页面全部可进可出可交互（07 小地图/08 时间轴/10 生态观察台/11 设置/14 教学/15 帮助/17 通知/18 暂停结算/21 画廊/22 搜索/26 语言/27 无障碍/28 首次运行/29 开局模式）；小地图 + 全景概览 + 连续缩放 + 图层 12+3 + 时间轴只读回放 + 生态观察台（种群曲线/食物网/演化观察台 P0）落地；故事卡 12 模式与编年史页可读（V1-P06）。 |
| **包含条目** | UI-SCR-07、08、10、11、14、15、17、18、21、22、26、27、28、29、PLY-18、F-148、F-141、F-165、ART-23、ART-32、F-189、PLY-15、HB-102、HB-106、HB-103（首段）、T-next-11、T-next-16（首段）；V0 子集→全量：UI-SCR-05 全 51 项、UI-SCR-09 故事卡/百科/搜索、UI-SCR-12 画廊/导入导出、F-166、F-167 |
| **依赖** | Iter-7 出口；`wb_app` AppSession 桥（V0 T8d）；`wb_api::ui`；`wb_save::timeline`（已合）；`feat/i6-evo-observatory-p0`（在飞 `536bb49`）；`LocBundle` |
| **并行任务数** | **10–12**：页面 6–8（可 2–3 页/子进程）、小地图/概览/连续缩放 1–2、时间轴回放 1、生态观察台 1、审校/合并 2 |
| **DoD** | ① **V1-P03 PASS**（≥12 物种行为 + UI-SCR-10 曲线/食物网可读）；② **V1-P06 PASS**（编年史/故事卡页 + 通知中心；因果链 ≤3 次点击；12 模式 ≥4 命中）；③ **V1-P08 页面部分 PASS**（设置/教学/帮助/小地图/概览/图层 7 类/时间轴只读回放；六视口不重叠；`layer_toggles_never_change_world_hash`；UI ≤1 ms/帧）；④ 14 页面截图入仓；⑤ 冷启动试玩 10 问 ≥7/10；⑥ 独立审校 PASS。 |
| **可砍项** | UI-SCR-22 全局搜索、UI-SCR-18 结算画面（先暂停菜单）、UI-SCR-21 画廊（先多槽列表）、UI-SCR-27 无障碍设置（先子集）、UI-SCR-28 Credits 屏（先许可文本）、UI-SCR-29 开局模式（先火种+空白）、故事卡 12→4 模式。 |
| **出口检查** | `playtest-v1-iter-8.md`；V1-P03/P06/P08 证据；`verify_v1`（首次全量含截图基线） |

### 3.4 Iter-9「V1a 体验闭环 + V1-P01 试玩 + 5 人走查」（V1a-4；V1a 门）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | V1a 完成——**V1-P01 通过**：3 个种子各玩 20–30 分钟有不同聚落/贸易/冲突/灾害/家族事件且愿意再开一局；FHE 完整节拍 B0–B9；ONB-01…12 完整 12 步 + 帮助 50 条 + 5 人 FHE 走查（FHE-T17）；en 关键路径文案；主进程据试玩结果裁决 V1b 宽度（40 物种/26 生境/16 曲/238 SFX 是否全量）。 |
| **包含条目** | PLY-03、PLY-23、PLY-28、FHE-T06、FHE-T13、FHE-T14、FHE-T17、FHE-T19、FHE-T20、PLY-25（en 关键路径）、UI-SCR-14/15/26（完整）、F-168（全量）；V1-P01 试玩（3 种子×20–30 分钟 + 5 人走查）；V1-P02/P03/P04/P05/P06/P08/P11 复验 |
| **依赖** | Iter-8 出口；可玩 build（`wb_app` 发布构建）；5 名首次接触测试者（FHE-T17 模板见 `FHE_ONBOARDING_SPEC.md` §4） |
| **并行任务数** | **6–8**：冷启动试玩 2–3（3 种子 + 5 人走查记录）、修复 2–3、en 关键路径 1、审校/合并 2 |
| **DoD** | ① **V1-P01 PASS**（3 局评分卡 + 「愿再开一局」≥2/3 + 无阻断级困惑）；② 5 人走查产物 `docs/evidence/walkthrough/fhe_5p_*.md`（≥4/5 5 min 内完成 ①–③、≥4/5 无需帮助完成 ④、≥3/5 15 min 内完成 ⑤）；③ FHE-T06/13/14/17/19/20 PASS；④ V1a 出口评审：V1-P01…P06/P08/P11 全绿；⑤ 主进程裁决 V1b 宽度（全量/子集/砍单表落盘）；⑥ 技术债量化表 v1。 |
| **可砍项** | V1b 宽度项按主进程裁决缩减（40 T0→26 T0、26 生境→13 核心生境、16 曲→4 曲、238 SFX→40 条、72 截图→30 主体、PF-24→子集 12）；F-35/UI-SCR-22 等 P2 入 V1.x/V2 |
| **出口检查** | `playtest-v1-iter-9.md`（3 种子）；`docs/evidence/walkthrough/fhe_5p_*.md`；V1a gate 评审记录；`verify_v1` |

### 3.5 Iter-10「美术/音频全量」（V1b-1）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | 画面与声音达到「一流像素游戏」发布线：26 生境完整 tileset + 过渡 581 帧；40 T0 物种 + 建筑/地貌精灵与动画（含事件帧/距离步态/变体）；图标注册表派生 ≥128（目标 250–320+）；单 pass 光照 + 法线（high）；四时段 + 季节；13 天气视觉；灾害/元素视觉；PF-01…24 子集；Kira 全接线 + ≥4 曲 + ≥40 SFX（-18 LUFS、许可/AI 披露）；72 张截图矩阵主体过容差；独立美术审校 PASS。 |
| **包含条目** | ART-07、09、10、12、14、17、18、23、27、28、31、32、33、35、36、38、40、F-05、F-146、F-149、F-151、F-156、F-158、AUD-01、03、04、05、06、07、08、09、10、11、14、15、16、17、18、19、20、21、22、23、24、25、26、27、F-159…162、HB-097、HB-098、HB-099、HB-100、HB-101、HB-089、HB-110；V0 子集→全量：ART-06（40 种）、ART-08（581 帧）、ART-11（季节/点光）、ART-13（全表）、ART-15（72 张）、ART-19（全注册表）、ART-30（字体子集）、ART-34（全 tag）、F-150、F-154、F-155 |
| **依赖** | Iter-9 出口（V1a 过 V1-P01 + 主进程 V1b 宽度裁决）；`tools/art` 管线（pack_atlas/artqa/fx_check/art.lock）；`wb_render` lighting/anim/atlas；`wb_render::audio`；`bevy_kira_audio` 授予 |
| **并行任务数** | **12–14**：美术资产 6–8 子进程（tileset/过渡、40 物种、建筑/地貌、图标、fx/天气、光照/季节）、音频 2（曲库/SFX/环境）、渲染接线 2、审校/美术审校 2 |
| **DoD** | ① **V1-P09 PASS**（artqa 0 hard fail、ART-T01…T26 自动闸、72 截图主体过容差、独立美术审校 PASS）；② **V1-P10 PASS**（≥4 曲 + ≥40 SFX + 4 总线/24 声部 + LUFS + `--audio-null` 一致）；③ **V1-P13 内容门禁**（validate-content 0 error、content_hash 稳定、palette_lint）；④ 冷启动试玩 10 问 ≥7/10；⑤ 独立审校 PASS。 |
| **可砍项** | ART-36 季节专属帧、ART-27 后处理边界、ART-28 装饰风摆、ART-38 信息密度、ART-33 渲染进展对照、F-146 48B 实例批、F-156 FrameContract；音频 16 曲→≥4 曲、238→≥40 条、环境 7×7→3 组；PF-24→12 子集；截图 72→30 主体；物种 40→26（若 Iter-9 裁决）。 |
| **出口检查** | `playtest-v1-iter-10.md`；V1-P09/P10/P13 证据；`verify_v1` 全量 |

### 3.6 Iter-11「本地化/无障碍/长跑/性能/内容门禁」（V1b-2）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | 让 V1 可发布且可维护：zh-CN/en 全量 key + 伪本地化 +30% + 字形覆盖 CI；无障碍全套（字号缩放/色盲/减少动效/重绑/语义树/六视口）；20,000 tick ×3 种子长跑 + 性能回归 harness（32 项阈值）进 CI；存档迁移样例库 CI；内容可扩展性演练（新增物种/神力/UI 页面/替换 Backend）；内容门禁全绿；GATE 激活路线推进。 |
| **包含条目** | PLY-25、PLY-26、NFR-45、NFR-46、F-165、NFR-16、NFR-17、NFR-18、NFR-19、NFR-40、NFR-44、F-34、F-126、F-134、F-171、F-174、F-66、F-67、F-71、HB-081…HB-087、HB-091、HB-092、HB-093、HB-095、HB-068、HB-070、HB-048、HB-009、HB-024、HB-025、HB-103（全量）、T-next-16（全量）、T-next-04/05（收尾）；V0 子集→全量：F-169（全 13 子命令）、F-92（12 套命名语言） |
| **依赖** | Iter-10 出口；`feat/i6-perf-regress`（在飞 `036b4bd`）；`wb_headless longrun`（V0-18）；`wb_data` CLI（`feat/i6-headless-validate-content` 在飞 `f0ad109`） |
| **并行任务数** | **10–12**：性能 3–4、l10n/a11y 2、长跑/迁移/扩展性演练 2、内容门禁 1–2、审校/合并 2 |
| **DoD** | ① **V1-P12 PASS**（20k tick ×3 种子 `audit_violations=0`；`wb_app --soak 600` 在预算内或登记差距；性能回归 CI 无退化）；② **V1-P13 PASS**（validate-content 0 error、content_hash 稳定、artqa/palette_lint）；③ **V1-P14 演练部分 PASS**（新增物种 ≤4 文件 0 行 Rust、新增神力数据+注册、12 端口替换演练）；④ l10n/a11y 矩阵（六视口×字号 100/125/150%、伪本地化 +30%、色盲）通过；⑤ 冷启动试玩 10 问 ≥7/10；⑥ 独立审校 PASS。 |
| **可砍项** | NFR-28 内容规模 120（P2，维持冻结）、HB-068 覆盖率、F-66/67/71（P2）、HB-084/085（若实测预算内）、F-156、HB-083 并行优化（先上调预算并登记）、伪本地化矩阵可缩为关键页面。 |
| **出口检查** | `playtest-v1-iter-11.md`；V1-P12/P13/P14 证据；`verify_v1` 全量；技术债量化表 v2 |

### 3.7 Iter-12「发布收口 + M10 出口」（V1b-3；发布门）

| 项 | 内容 |
|---|---|
| **目标（一个可玩增量）** | V1 发布候选（RC）：Windows 离线单包双击可运行；许可/CREDITS/第三方声明/AI 披露齐全；干净机断网 `first-minute` 通过；**V1-P01…V1-P14 全 PASS**（独立审校逐条核对）；M10 出口 9 条（`V0_PLAYABLE_SLICE.md` §7.2）；U39 Deep 巡检 A–G P0=0；tag `m10-v1-playable` + 双仓推送；状态回填；发布说明。 |
| **包含条目** | F-175、F-177、NFR-44（发布构建）；E8 全部；全部 P0 未关闭项收尾；P1 收尾/登记 V1.x；V1-P01…P14 汇总证据；`GAME_DEV_REQUIREMENTS.md` 状态回填（V1 条目 `[已实现-最小]→[已实现]`）；`impl_tasks.csv`/`iteration-log.md`；tag/双仓推送；5 人走查复核（如需） |
| **依赖** | Iter-11 出口；独立可玩性复审 + 架构分层复审；U39 Deep 巡检；`verify_v1` 全绿；打包脚本 |
| **并行任务数** | **6–8**：打包/发布 1、独立审校 2、Deep 巡检 1–2、回填/推送 1、修复 2 |
| **DoD** | ① V1-P01…V1-P14 全 PASS（证据可复跑，带状态戳）；② `verify_v1` 全绿；③ 独立可玩性复审（「从能玩到想再玩一局」）+ 架构分层复审 PASS；④ U39 Deep 巡检 P0=0、P1 全部 FIXED/WONTFIX/DEFERRED（有裁决与期限）；⑤ 离线单包在干净机断网启动 `first-minute`；CREDITS/SOURCES/AI 披露齐全；⑥ 技术债量化表经主进程确认「M10 能吸收」；⑦ 状态回填完成；⑧ tag `m10-v1-playable` + 双仓推送（D35，token 只从 `.secrets/gh_token.txt` 读入）；⑨ V0b 正式关闭记录。 |
| **可砍项** | 所有 P2 入 V1.x/V2；F-178 文档随包/跨平台报告留 V4；非阻塞 P1 登记 V1.x 并写 `WONTFIX/DEFERRED` 期限；不砍任何 V1-P。 |
| **出口检查** | M10 出口评审记录；`verify_v1` 全量 JSON；Deep 巡检报告；tag + 推送记录 |

### 3.8 迭代节奏一览表

| 迭代 | 可玩增量（一句话） | 主要 Epic | 进入条件 | 出口 DoD（关键） | 并行数 | 可砍项（首刀） |
|---|---|---|---|---|---|---|
| **Iter-6** | V0b 关闭 + 神力 ≥20 项 + 4+ 灾害 + ≥8 天气视觉 + 故事卡首版 + Kira 接线 | E1/E3/E4/E5 | V0/M9 关闭；powers/wx/eco/audio 分支就绪 | V1-P04/P05/P11；V0b 关闭；10 问 ≥7/10 | 12–14 | E 组非核心/部分 C 组/故事卡 12→4/音频首批 10 SFX |
| **Iter-7** | 文明/经济/劳动闭环：采集→搬运→入仓、市场/贸易、聚落/战争/继承/建造 | E1/E5 | Iter-6；`i3-m5-custody-jobs-build` 合入 | V1-P02；V1-P01 提前版试玩；长跑对账 0 违例 | 10–12 | 科技 DAG/政权/领土/外交/建造/技能 → V1b |
| **Iter-8** | 14 个 V1 页面 + 小地图/全景/连续缩放/图层 12+3/时间轴回放/生态观察台 | E2/E3/E6 | Iter-7；`wb_app` AppSession 桥 | V1-P03/P06/P08；14 页截图；六视口不重叠 | 10–12 | 全局搜索/结算/画廊/无障碍子集/Credits/故事卡 12→4 |
| **Iter-9** | **V1a 门**：3 种子 20–30 分钟各不同故事、愿再开一局；FHE 完整；ONB 12 步 + 5 人走查 | E4/E1/E2 | Iter-8；可玩 build | **V1-P01 PASS**；FHE-T06/13/14/17/19/20；V1a 出口评审 | 6–8 | V1b 宽度（40→26 物种、26→13 生境、16→4 曲、238→40 SFX、72→30 截图） |
| **Iter-10** | 美术/音频全量：26 生境 581 过渡帧、40 T0 物种、图标 ≥128、光照/季节/13 天气视觉/PF 子集、Kira ≥4 曲 + ≥40 SFX、72 截图主体 | E3 | Iter-9（V1a 过 + V1b 裁决） | V1-P09/P10/P13；artqa 0 fail；美术审校 PASS | 12–14 | 季节帧/后处理/风摆/信息密度/实例批/FrameContract；音频 16→4 曲、238→40 条；PF 24→12 |
| **Iter-11** | 双语全量 + 无障碍全套 + 20k 长跑 + 性能回归 CI + 迁移样例库 + 扩展性演练 + 内容门禁 | E6/E7/E5 | Iter-10 | V1-P12/P13/P14；长跑 0 违例；性能回归无退化 | 10–12 | 内容规模 120/覆盖率/模拟 LOD/宏观积分/流场/部分 GATE |
| **Iter-12** | 发布收口：离线单包 + 许可/CREDITS + 干净机断网 + V1-P01…P14 全绿 + M10 出口 + tag/push | E8/全部 | Iter-11 | V1-P01…P14 全 PASS；Deep 巡检 P0=0；tag `m10-v1-playable` | 6–8 | P2 全部入 V1.x/V2；文档随包/跨平台留 V4 |

### 3.9 `verify_v1` 建议（自动可玩门禁 v1；供主进程/合并 runner 采纳）

- **`verify_v1 --lite`**（≤4 分钟，每合并/每 wave 末）：① `fmt --check` + `clippy -D warnings` + `cargo test --workspace --locked` 快筛；② `wb_headless scenario v1_slice --seed 3271 --size 1024 --ticks 1000 --driver real` 退出 0、四产物齐全、断言全 PASS、双跑 `world_hash`/`state_hash` 一致；③ `save@N → load → 续跑` 与连续跑 `world_hash` 一致（DA-06）；④ `wb_app --screenshot-script v1_smoke`（主菜单→新世界→神力→观察器→编年史→保存→退出→继续）≥4 张截图无 panic；⑤ `metrics.json` 对比上一 wave（step P95、`speed_achieved`、pop、events、RSS）。
- **`verify_v1` 全量**（每迭代末，Iter-8 起；Iter-12 为 M10 出口）：在 `verify_v0` 全量（阶段 A–G）之上追加：**H. V1 场景**（`first-minute`/`first-accident` 狼+龙/`first-year`/`v1_first_power`/`v1_slice` 四产物 + 断言 + 双跑）；**I. 截图矩阵**（72 张主体或裁决子集，同机逐像素 / 跨机 MAD ≤2/255、差异像素 ≤0.5%）；**J. 音频**（`--audio-null` 哈希一致 + AUD-T 子集 + LUFS + 缺失回退）；**K. 本地化/无障碍**（缺 key/缺字形 0、伪本地化 +30%、六视口×字号 100/125/150% 不溢出/不重叠、色盲模拟）；**L. 长跑**（`longrun --ticks 20000` ×3 种子 `audit_violations=0`；`--eco-run` `balance_ok=true`）；**M. 性能回归**（`thresholds.json` 32 项无退化）；**N. 内容/美术门禁**（`validate-content` 0 error、`content_hash` 稳定、`artqa` 0 hard fail、`palette_lint`）。
- **输出**：`out/v1/v1_acceptance.json` + `.html` + 日志；退出码 0/1/2；与 `verify_v0` 共享脚本骨架（`scripts/verify_v1.mjs` 薄封装/扩展 `verify_v0.mjs`）。**注意**：`verify_v0` 脚本在 V0 收口时应已合 main（V0-16），`verify_v1` 以它为基座追加 H–N 阶段；阈值全部引用 R0 `C-04`/`GATE-*`/`PERF_BUDGET`，不造第二套。

---

## 4. V2 / 冻结对照与门控解冻

### 4.1 V1 可再砍进 V2 的条目（预提交有序砍单表；超时按序砍，砍到仍保留 V1 出口）

> 规则：与 PWP §3.2 同构——「decide in advance what you will cut when — not if — you run out of time」。每刀由主进程在迭代验收时确认并记入 `iteration-log.md`/Wave Facts；砍后降级版仍须满足 V1-P 的玩家可见/可验证要求；已砍项标「下次重评点」（V1.x / V2）。

| 序 | 可砍项（从尾部砍） | 从 V1 移到 | 砍后降级为 | 影响 | 对应条目 |
|---:|---|---|---|---|---|
| 1 | F-35 演化 Lab（P1/P2 接口） | V2 | 只保留 F-189 只读观察台 | 无（P1 实验档本来 V2） | F-35（E1 P2） |
| 2 | UI-SCR-22 全局搜索 | V1.x/V2 | 编年史内搜索 + 通知中心筛选 | 便利性略降 | UI-SCR-22（E2 P2） |
| 3 | ART-33 渲染进展对照 | V2 | 文档状态表 | 无 | ART-33（E3 P2） |
| 4 | ART-27 后处理边界、ART-28 装饰风摆、ART-38 信息密度、ART-36 季节专属帧 | V1.x/V2 | 仅 high 档最小 Bloom/四时段+季节 tint（ART-11 保留）；装饰用静态 | 观感略降，不破成品线 | ART-27/28/38/36（E3 P2） |
| 5 | F-146 48B 实例批、F-156 FrameContract | V2 | V0 的 Sprite/聚合 + `EntityExtView` | 仅当实测性能/过绘不达标才提前 | F-146/156（E3 P2） |
| 6 | F-66 模拟 LOD 0–3、F-67 宏观积分、F-71 流场 | V2 | 局部 A* + 现有 LOD 三档 | 多尺度/大世界后续 | F-66/67/71（E5 P2） |
| 7 | NFR-28 内容规模 40→120/300–500（batch2 解冻） | V2 | V1 守 40 T0 物种；batch2 仅数据不接运行时 | 内容量少 60 种 | NFR-28（E7 P2） |
| 8 | 神话 18 种 → 12 种（F-32/F-108 各减 6） | V1.x/V2 | 12 种神话（含 dragon）+ 8 神祇美术留后 | 内容广度略降 | F-32、F-108、ART-07 |
| 9 | 文明深水区：F-84 科技 DAG、F-85/86/87 政权/领土/外交、F-182 建造、F-40 技能、F-62、F-48、F-56、F-79、F-80、F-82、F-89 | V1b/V1.x | 保留 F-83 聚落 + F-88 最小战争 + F-75/76/77/78 最小经济 + F-53 继承 | 聚落深度下降但仍「有贸易/冲突/家族」 | E1 P1 |
| 10 | UI-SCR-18 结算画面、UI-SCR-21 世界画廊、UI-SCR-27 无障碍设置、UI-SCR-28 首次运行/Credits | V1.x | 暂停菜单最小、多槽存档列表、无障碍子集（对比度/焦点/减少动效）、许可文本页 | 页面完整度略降 | E2 P1 |
| 11 | 音频全量：16 曲→≥4 曲、238 SFX→≥40 条、环境 7×7→3 组、AUD-15…22 逐条 | V1.x/V2 | V1-P10 口径（≥4 曲 + ≥40 SFX + 4 总线/24 声部 + LUFS） | 曲库/音效密度下降 | E3 P1（AUD-04/05/06/10/15…22） |
| 12 | 美术全量：26 生境→13 核心生境 tileset、40 T0→26 T0、72 截图→30 主体、PF-24→12 子集 | V1.x | V1-P09 子集（须过 artqa 与独立美术审校） | 内容量下降，成品线不降 | E3 P0 内子集（F-05/ART-12/ART-14 等） |
| 13 | HB-110 原型性能资产迁移、HB-068 覆盖率、HB-048 边界测试、HB-070 部分 GATE | V1.x/V2 | 保留已激活 GATE 与性能回归 harness | 工程债 | E7 P1 |

> **不可砍（V1 出口红线）**：V1-P01…V1-P14 任一条目；E1 的 P0（F-99/103/97/110/118/119/122/189、PLY-07/08/09/13、F-53/46/61/75/76/77/78/83/88/95）；E2 的 P0（UI-SCR-07/08/10/11/14/15/17/26、PLY-18）；E3 的 P0（F-05/148/151/159/160/161/162、ART-12/23/32、AUD-01/03/07/08/09/11/14/23/24/25/26）；E4 的 P0（PLY-03/23）；E5 的 P0（F-23/24/27/141/174）；E6 的 P0（PLY-25/NFR-46）；E7 的 P0（NFR-19/44、F-34/126）；E8（F-175/177）。**若时间盒吃紧，先砍 §4.1 尾部、再砍 P1 文明深水区，绝不砍 V1-P 红线与质量红线（PWP §5）**。

### 4.2 冻结集（24 条 CUT）与 V1 的边界（V1 期间维持 D43 冻结）

| 冻结项 | 状态 | V1 期间处置 |
|---|---|---|
| I-09 竞技场 F-192…F-196 | CUT/V2 门控 | 不排主线、不占槽位；P0 离线 spike 不建 crate；巡检 A 线复查未误带入 `wb_sim`/`wb_world` |
| I-08 P2 物种铸造器 F-191 | CUT | 不排期 |
| I-05 D-lite F-121 | CUT | 不排期（先原型） |
| 4096² F-14 | CUT | 不承诺；V1 只 512²/1024²/2048²（2048² 低配警告） |
| F-127 内容规模阶梯（batch2/3 扩展） | CUT（冻结） | V1 守 40 T0 物种；batch2（60 物种）仅数据不接运行时；解冻需主进程裁决 + R0 v0.4 + 质量门（HB-093） |
| F-183 SHOULD / F-184 MAY 扩展 | CUT | 不排期 |
| F-129 钩子 H01–H19、F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法 | CUT | `wb_mod` 内核保留不扩展；V1 只做 NFR-40 安全沙箱检查 |
| UI-SCR-20 联机大厅、PLY-21 多人合作 | CUT | `wb_net` 内核保留；V1 不接 |
| PLY-22 LLM 叙述 | CUT | `wb_narrative` 内核保留；`--no-llm` 默认；模板 fallback 在 V1 必须可读（F-119） |
| UI-SCR-23 回放剪辑、UI-SCR-24 成就/统计/世界档案 | CUT | 不排期（截图 F2 可留） |
| UI-SCR-31 地图/场景编辑器、F-186 编辑器接口 | CUT | 不排期 |
| F-81 货币 Coin（待裁） | CUT | 不排期；OQ-01-05 待裁 |
| F-12 P2（每日种子/搜索等） | CUT | 不排期 |

> V1 的「非 CUT」但属 V2 的 32 条（I-05 B-lite F-120/UI-SCR-30、I-06 P1 F-142/UI-SCR-19、I-07 P1 F-188、I-08 P1 F-190、F-90/91/93/94/106/107/109、F-128/131、F-142、F-176/178/179、F-181、NFR-21/22/31/47、UI-SCR-16 调试面板、UI-SCR-25 崩溃恢复、AUD-28 等）**V1 不启动**，只在门控满足后按 §4.3 解冻。
>
> **D52/D53 注（2026-12-21）**：Art Pack 非 Mod 分发——F-129/F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法**维持 CUT**；V1 的 Art Pack（Theme Overlay + `wb_headless artpack validate`）不接 `wb_mod`、不触碰本节 CUT 面；Logic Swap（D53）同样不碰 `wb_mod` 代码路径、不新增 `SystemId`。详见 §8。

### 4.3 I-05 / I-06 / I-07 / I-08 / I-09 门控与解冻时点（2026-12-21 起含 I-10 / I-12，见 §8）

| Idea | 裁决摘要（`synthesis/ideas/*/verdict.md`） | V1 内做什么 | V2/门控项 | 解冻条件（全部满足才启动） | 解冻时点 |
|---|---|---|---|---|---|
| **I-05 活世界导演** | A(P0) 22 章主干 + B-lite(P1) 只读 Director + D-lite(P1–P2) 文化内生 + C(P2 默认关) LLM 说书人；驳回 B-full/D-deep 直接进主线 | **A 主干**：F-118 SiftEngine + F-119 故事卡模板 + UI-SCR-09 故事卡页（V1-P06） | B-lite（F-120/UI-SCR-30 只读导演推送）；D-lite（F-121 → CUT，先原型）；C（LLM 说书人 → V2 默认关） | B-lite：① V1 发布（V1-P01 通过）；② 只读无 R0 改动（不新增 `SystemId`，如需 `0x0095` 走 R0 变更）；③ 试玩证据显示「中后期目标感缺失」（V1a 试玩 Q10「愿再玩」<2/3 且 Top 困惑=「不知道还能做什么」）→ **可提前到 V1b**（Iter-10…12，只读、不进 `world_hash`）。D-lite：先原型 + 可能 R0 变更 + V1 后 | V2（B-lite）；CUT（D-lite 先原型）；V2 默认关（C） |
| **I-06 世界时间机器** | P0 只读回放 + 时间轴 UI；P1 If-世界分支（需 R0 v0.4 + prototype 门控）；P2 剪辑延后；驳回实时倒带/内嵌编码器 | **P0**：F-141 时间轴回放核心 + UI-SCR-08 + PLY-18（V1-P08） | P1 If-世界分支（F-142/UI-SCR-19）；P2 剪辑（UI-SCR-23 → CUT） | P1：① V1 发布；② R0 v0.4 发布（`branch_id`/派生 seed/增量快照/TOC 扩展）；③ `prototype/time-machine-branch` 实测通过（单分支增量 < 全量快照 50% 且恢复 ≤200 ms）；否则回退为「仅 P0 回放观看 + 导出快照文件」 | V2（V1 发布后 + R0 v0.4） |
| **I-07 世界种子 DSL** | B 分阶段：P0 SeedShare v2（零契约改动，已合 `1a8754d`）；P1 WorldSeedDoc/RulePack/Genesis/本地种子库（需 R0 v0.4）；P2 D-lite/每日种子/回执/搜索（默认关）；C 脚本 DSL 延后；LLM 自由生成驳回 | **P0 体验**：F-187/F-12 种子卡 UI + `wb_headless seed` 接入（E1 P1，Iter-7） | P1 WorldSeedDoc/RulePack/种子库（F-188/F-12 P1）；P2（→ CUT/V2） | P1：① V1 发布；② R0 v0.4 发布（`gen_meta` 可选字段 `rule_pack_id`/`genesis_spec_hash`/`seed_schema`、槽 16 `GEN_HISTORY`、`TYPE-36`、段 1 `passport`）；③ 闭集校验器与 `data_hash`/`world_hash` 口径测试通过 | V2（V1 发布后 + R0 v0.4） |
| **I-08 演化实验室** | B 分阶段：P0 只读观察台（可立即做）；P1 条件实验档 LabProfile（需 R0 v0.4）；P2 物种铸造器延后门控；维持 EVO 默认关；驳回开放演化 | **P0**：F-189 演化观察台 + UI-SCR-10（V1-P03） | P1 条件实验档（F-190）；P2 铸造器（F-191 → CUT，V2+ 门控） | P1：① V1 发布；② R0 v0.4 发布（`lab_profile_id`/独立命名空间/独立存档槽）；③ 与 I-06 P1 分支能力（或独立种子命名空间）对齐；④ 隔离性测试（实验不影响主线 `world_hash`） | V2（V1 发布后 + R0 v0.4） |
| **I-09 可编程竞技场** | **不进 V1 主线**；P0 离线 spike（不建 crate/不排主线）；P1 五道门控通过后才进入 V2 候选；C（wasm）延后；D 仅离线解说 P2；在线/赛季/云排行驳回 | **无**（V1 零任务；巡检 A 线复查未误带入主线 `wb_sim`/`wb_world`） | P0 离线 spike（设计稿/原型，不占主线资源）；P1 五道门控 → V2 候选 `wb_arena`；P2 本地 ELO/观战/解说 | 五道门控全部满足：① **V0/V1 可玩闭环已达成且稳定（V1 发布后满足）**；② R0 v0.4 已发布且明确竞技场类型/命名空间/3 个哈希角色；③ 闭集规则语言与内容沙箱通过审校（不复活 `wb_script`）；④ 性能配额/确定性回放/共享包内容哈希测试通过；⑤ 主进程新裁决 + 架构巡检无 P0 | V2（五道门控全过；门控① 在 V1 发布后满足） |
| **I-10 Art Pack / Theme Swap** | `adopted_partial`（D52）：V0 仅做在飞 `--art-pack` 最小替换（`--art-pack <dir>` / `WB_ART_PACK` overlay + 可选 `pack.json`）+ 只读校验脚本 + palette-swap 夹具 + 确定性单测；V1b 美术顺带 Theme Overlay + `wb_headless artpack validate`；`artpack_hash` 独立域 `wb_artpack.v1` 永不进入 `world_hash`/`content_hash`/存档/回放哈希；D46 零迁移、一种清单格式（V0 `pack.json` → V1 迁并 `artpack.ron`）；在线市场/包内脚本/改内容定义驳回 | **V1b Iter-10 美术全量顺带项**（V0/M9 关闭后）：Theme Overlay（`wb_render::atlas::pack` std-only + `wb_app::artpack`）+ `wb_headless artpack validate` + 演练子集（core + palette-swap + slate-theme，4–8 张基准截图 + diff 报告，不进 V1-P09 72 截图矩阵）；**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**；V1-P09 只认 core 包渲染结果 | 社区包本地导入/禁用、运行时原子切换 + 设置页「美术包/主题」下拉、逐帧/文件监听热重载、局部覆盖（`EditImage` 类）、AI 包审查流、`wb_mod` 加载序集成；`artpack_hash` 入模拟哈希明确驳回 | V2 六条门控全部满足：① V0/V1 可玩闭环稳定且 V1 发布；② V1 Art Pack 经历 ≥1 次真实替换（内部第二套 base 或 ≥3 套 theme/overlay 实际用于审校/截图）；③ 架构巡检无 P0/P1 相关未关闭项；④ 路径穿越 / zip 炸弹 / 超大页 / 坏 PNG / 深嵌套 RON 负例测试全过（若支持 zip）；⑤ 有可测需求（内部走查或外部作者反馈记录，不用不可采集遥测）；⑥ 主进程新裁决。V2a（运行时切换）/ V2b（社区包·热重载·局部覆盖）各自独立 go/no-go | V2（门控全过才启动；V1 内不碰 §4.2 CUT 面：F-130 / F-180 / UI-SCR-13 / PLY-20 维持 CUT，不接 `wb_mod`） |
| **I-12 Logic Swap** | `adopted_partial`（D53）：槽位 + 对象安全端口 trait + 默认实现 + 替代实现 + `ModuleManifest` 指纹 + A/B 三档验收（T0 逐字节等价 / T1 不变量+行为指标 / T2 预算）；只认 LS-L1 源码级 / LS-L2 装配期端口 / LS-L3 编译期 feature；`ModuleManifest` 永不进入 `world_hash`；不复活 `wb_script`（I-01 保持）；`wb_mod` 不加载代码；运行期同存档热切换驳回 | **V0 关闭前时间盒 1–2 子进程的最薄可替换演练**：`PowerRegistry::replace_handler`（或等价）+ `wb_sim` 测试证明替换 handler 不改内核即可生效 + A/B 对照（`state_hash`/行为指标一致）+ `SimSystem::impl_id`/`SimSession::module_manifest` 最小接口（若成本低）；零 R0 改动、不改存档、不改 `wb_api` 公开语义。**V1（归 V1-P14 / HB-025 门控，不新增 V1-P、不占 V1a）**：`DecisionPolicy`（AI）/ `PathPlanner`（寻路）/ `WeatherModel`（天气灾害）/ `FaunaModel`（动物生态）四端口（默认实现=内置、T0 零变化）+ `wb_headless ab` + `ModuleManifest` 读档校验（不符即拒）+ R0 v0.4 候选 `V04-LS-01`（`module_hash` 仅作前置校验、不参与 `world_hash`）；`StorySelector`/`EcologyModel` 与 `PowerDef.handler` 为 V1b 可选低优先；每端口十条合同 + ≥3 Mutant | 运行期同档热切换、动态库（`abi_stable`/`hot-lib-reloader`）、WASM（Extism/wasmi）、Mod 代码模块（驳回）、经济/政治/生命周期/生成管线/调度端口、跨构建模块等价（DetL2）；`ModuleManifest` 入 `world_hash` 驳回 | V2 六条门控全部满足：① V0/V1 可玩闭环稳定且 V1 发布；② V1 四端口中至少 2 个经过「真实替代实现」的 A/B 验收，且 `wb_headless ab` 已进入 V1 回归流程；③ 架构巡检无 P0/P1 相关未关闭项；④ T2 bench 实测 `Box<dyn Port>` 批量虚调用不使阶段子预算退化 >10%；⑤ 有可测需求且不涉及闭源/独立分发第三方逻辑（后者须新裁决 + 安全/确定性评审）；⑥ 主进程新裁决。V2a（动态库/WASM/运行期切换）/ V2b（经济·政治·生命端口）各自独立 go/no-go | V2（门控全过；V0 最薄演练见 §8） |

> 一句话：**V1 只交付各 Ideas 的 P0 部分（I-05 A 故事卡、I-06 P0 只读回放、I-07 P0 SeedShare v2 体验、I-08 P0 只读观察台）；I-05 B-lite、I-06 P1、I-07 P1、I-08 P1 的钥匙是「V1 发布 + R0 v0.4 + 原型门控」；I-09 不进 V1，门控① 由 V1 发布满足；I-10 只在 V1b Iter-10 美术顺带做 Theme Overlay + `artpack validate`（不新增 V1-P、不占 V1a）；I-12 的 V0 最薄可替换演练（时间盒 1–2 子进程）在 V0 关闭前可做，V1 四端口 + `wb_headless ab` 归 V1-P14 / HB-025 门控（不新增 V1-P、不占 V1a），V2 门控运行期切换/动态库/WASM/经济·政治·生命端口。**

---

## 5. 风险与依赖

### 5.1 V1 的 5 大风险与缓解

| # | 风险 | 概率/影响 | 具体表现（证据/依据） | 缓解（可执行） |
|---|---|---|---|---|
| **R1** | **范围膨胀 / 广度先行**：V1 体量 ≈ V0 的 2–3 倍（142 条 + 相关 open 30+ 条），容易重演「宽度先行、可玩没跟上」 | 高/高 | 调研 V0-G（`ext-research-agile-mvp-playable.md` §V0-G）；`MVP_SCOPE_TRIAGE.md` §8.2 D-11；V1 同时塞内容+美术+音频+系统+可扩展演练 | ① **V1a/V1b 分组**：V1a 过 V1-P01 前不启 V1b 内容批量（D-V1-01）；② P0/P1/P2 分级（67/62/13）+ 预提交砍单表（§4.1，13 刀有序）；③ 每迭代 1 个可玩增量 + 冷启动试玩 10 问，≤4/10 或阻断即停新功能；④ 进度只按 V1-P 通过数与可玩分钟数计，不按模块/文档/合并数；⑤ 每 wave `T+1.5` 冻结、禁止口头延期；⑥ 主进程只看 1 页 Wave Facts + 阻断问题 |
| **R2** | **神力/灾害/天气/文明耦合质量**：`wb_sim::powers` 现为 12 示范 handler + **40 占位**；`preview=resolve`、冷却/限额/撤销/存档、灾害 FSM 耦合、经济/劳动守恒、V1 新系统入 `world_hash` 都易出系统性错误 | 高/高 | 提交 `b4563fb`（52 元数据、12 handler、40 placeholders）；`V0_INTEGRATION_WIRING_PLAN.md` §2.5/§4.3（`PowerRuntime` 自带 `WorldMap/EditState` 需借用化）；HB-084/085（元素 CA 4.96 ms、AI 规则超 1.22×）；`V0_ACCEPTANCE_CHECKLIST.md` §5.2（假存档/假神力红线） | ① handler **模板化 + 数据驱动**：按 A/B/C/D/E 组做 5 套参数化 handler 工厂 + 通用 `resolve`（单一真源），40 占位批量转正；② 先 20 项（V1-P04）→ 再全谱，按闭环难度排序（点燃/降雨/投放/治愈→地震/火山/海啸/陨石→地形笔刷/祝福/诅咒/末日）；③ 每项必带 5 类断言：`Applied`/`Refused(reason)`、preview==resolve、冷却/限额、`Ctrl+Z` 撤销、save→load 后冷却保留；④ 耦合测试：雨灭火/风助火/旱减产/火灾伤生物/饥荒→战争；⑤ 守恒不变量每 400 tick 对账（`audit_violations=0`）+ 四本账（人口/物料/物种/营养）；⑥ 所有写入走 `Command`/`PowerOp`/`WorldMap::edit`，禁止直写；⑦ 独立审校必查「是否第二套真相/是否绕过守恒」 |
| **R3** | **美术/音频产能与观感不达标**：26 生境 581 过渡帧、40 T0 物种全套、13 天气视觉、PF-01…24、图标 ≥128、72 截图、16 曲/238 SFX——量大且「成品线」不能降 | 高/中 | `artqa-real-assets-r1`：84 项 PASS 49/FAIL 17，视觉综合 6.9/10（成熟游戏感 6.5、瓦片/水体 5.8），双网格 390/581、图标 16×16 非 32×32、T0 帧数 13/种（应 34–44）；`HARDENING_BACKLOG.md` HB-097/098/100/101/110；`AGILE_PLAY_PROTOCOL.md` §2.1（切片成品质量只覆盖窄样本） | ① **管线先行**：`tools/art/{pack_atlas,artqa,fx_check,make_preview}` + `art.lock.json` + `CREDITS/SOURCES` 在 Iter-6 前就绪（HB-098）；② T0 窄样本 100% 成品线 + T1/T2 模板复用（五轴复用：9 模板×5 阶 ramp×部件×缩放×阶段），不做「全量手绘」；③ 资产子进程并行（每 wave 2–4 个预备支线，Iter-10 集中 6–8）；④ `artqa` 自动闸（64 色板/alpha/锚点/脚线/24 px 可辨/图标三哈希/图集边界/纹素预算）+ 独立美术审校；⑤ 出口口径分层：V1-P09 明确「72 截图主体 + PF 子集 + ≥128 图标」，产能不足时按 §4.1 第 12 刀砍数量不砍成品线；⑥ 音频先做 V1-P10 口径（≥4 曲 + ≥40 SFX），16 曲/238 条列 P1 |
| **R4** | **性能/确定性/存档回归**：V1 新系统（运行期气候/ecol 5.3 ms 尖峰、元素 CA 4.96 ms、worldgen 526 ms 超预算、存档 >8 MiB、AI 4096 规则 183.5 ns/query 超 1.22×、10× 倍率、20k tick 长跑守恒、V1 新系统入 `world_hash` 导致金值漂移） | 中/高 | `HARDENING_BACKLOG.md` HB-081…HB-090；`V0_INTEGRATION_WIRING_PLAN.md` §5.2（每次合并对 `state_hash`/`world_hash` 影响评估）与 §5.3 R8（`TerrainDigestCache` 命中率）；`PERF_BUDGET.md`/R0 `C-04`；`GATE-03/05/06/08/09/10/11/12` 仅 GATE-01/02 持续执行（HB-070） | ① Iter-6 即合 `feat/i6-perf-regress`（`036b4bd`）+ 阈值 harness 进 CI（HB-056 在 V0 后第一波）；② HB-081（ecol 按月切片 40 tick/8 片或后台 Job）、HB-082（流场 1 片/tick）、HB-083（预算上调 550/250 + 并行）、HB-084（活跃上限 8k–12k + backlog 轮转）、HB-085（4u 配额 + JobClaim 门控）、HB-086（RLE+zstd/lz4 实测 ≤8 MiB）按 V1 波次排；③ `verify_v1` 阶段 F/G/L/M 每迭代跑（soak/longrun/性能回归/预算）；④ 不达标走降级并登记差距（不静默、不写成通过，NFR-35）；⑤ 每碰模拟/存档/渲染/UI 的合并跑确定性 L1 + DA-06；⑥ `world_hash` 口径变更统一记入 `V0_INTEGRATION_WIRING_PLAN.md` §5.2 并在报告重录金值 |
| **R5** | **本地化/无障碍/音频/发布合规与发布就绪**：en 全量 key/字形覆盖/伪本地化 +30%/字号缩放/色盲；Kira 许可/音频 AI 披露/LUFS；OFL/CREDITS/第三方声明；离线单包干净机断网 | 中/中 | `FHE_ONBOARDING_SPEC.md` §5.2 FHE-R12；HB-103/104/040/109；`GAME_DEV_REQUIREMENTS` NFR-30/45/46；`AUDIO_PLAN.md` §7；`ART-20/21` | ① **V1a 起所有新 UI 文案走 `LocaleKey`**（CI 硬编码文案扫描 GR-42；`LocBundle` 已在 `wb_data::loc`）；② 字体子集 + 字形覆盖 CI 在 Iter-6 前建（Fusion Pixel 12/24 + Noto 子集 13/16）；③ 许可台账随资产入库（`SOURCES.csv`/`CREDITS.csv`/`THIRD_PARTY_NOTICES.txt`/`LICENSES/`；AI 披露表）；④ Kira 在 Iter-6 接入并同步 `AUD-T` 子集 + LUFS；⑤ Iter-11 末做一次发布预演（打包/干净机/断网/许可），Iter-12 正式 RC；⑥ 只承诺 zh-CN/en 与 Windows 单包（D-V1-06/08），其余留 V2/V4 |

**依赖总表（V1 启动前必须就绪/已合）**：V0/M9 关闭（`m9-v0-playable` tag、`verify_v0` 全绿、≥8 张截图基线、独立可玩审校 PASS、Deep 巡检 P0=0）；`wb_api::session` 契约稳定（已合 `b0eeaf6`）；`wb_app` AppSession 桥（V0 T8d，V1-E2 前置）；`wb_headless` 真驱 + `v0_slice`/`first-minute` 场景（V0 T7，V1-P11 前置）；`wb_sim::powers` 借用化（`PowerRuntime` 去内嵌 `WorldMap/EditState`，V1-E1 前置）；`feat/i3-m5-custody-jobs-build`（V1-E1 Iter-7 前置）；`feat/i6-audio-kira`（V1-E3 Iter-6 前置）；`feat/i6-evo-observatory-p0`（V1-E1/E2 Iter-8 前置）；`feat/i6-perf-regress`（V1-E7 Iter-11 前置）；`wb_sim::wx`/`wb_world::ecol`（已合 `096e541`/`f7b8e3d`）；`content/` 101 物种/26 群系/52 神力/13 天气/14 灾害（已合 `46f4fda`）；真实像素资产与字体（已合 `7241d83`/`767dedc`）。

### 5.2 需主进程提前裁决的事项（8 条；各给推荐）

> **主进程裁决（2026-12-21，D48）**：下表 8 条全部采纳推荐 **A**（详见文首裁决注）。

| 编号 | 事项 | 选项 | 推荐 | 理由 |
|---|---|---|---|---|
| **D-V1-01** | 是否采纳 V1a/V1b 分组门控（V1a 过 V1-P01 前不启 V1b 内容批量；只加分组不改 V1-P 编号） | A 采纳 / B 不分组整体排 | **A 采纳** | 调研 V0-G；避免 V1 重演「宽度先行」；V1a 以「3 种子 20–30 分钟愿意再开」为 fun 检验，早暴露问题 |
| **D-V1-02** | V1 出口口径：是否采纳本稿 V1-P01…P14 的量化重述（V1-P14 合并「可扩展性演练 + 发布就绪」）；或把发布门拆为 V1-P15 | A 采纳 14 条 / B 拆 V1-P15 发布门（15 条） | **A 采纳 14 条**（若主进程坚持原 V1-P14 纯可扩展性，则 B 拆 V1-P15，成本极低） | 保持与 `V0_PLAYABLE_SLICE.md` §1.3 编号一致；发布就绪（F-175/177/NFR-44）必须有出口挂点 |
| **D-V1-03** | 神力 V1 范围：V1a 做 ≥20 项（V1-P04 口径）→ V1b 补 41+10 全谱；40 个占位 handler 以「数据驱动模板 + 通用 resolve」批量转正 | A 分阶段（20→全谱）/ B V1a 直接全谱 | **A 分阶段** | 20 项已满足 V1-P04 且覆盖 5 大类；全谱是广度，放 V1b 风险低；模板化后 40 个转正成本可控 |
| **D-V1-04** | 内容规模：V1 守 40 T0 物种 + 26 生境完整 tileset（V1-P09 口径）；`content-batch2`（60 物种）维持 D43 冻结（仅数据不接运行时）；解冻需 R0 v0.4 + 质量门（HB-093） | A 维持冻结 / B V1b 解冻 batch2 | **A 维持冻结**；若 V1a 试玩/产能不足，按 §4.1 第 12 刀砍为 26 T0 + 13 核心生境并登记 V1.x | 遵守 D43/PL-12；batch2 有 83 条数据断言失败与 6 类冲突待修（HB-093） |
| **D-V1-05** | I-05 B-lite / I-06 P1 / I-07 P1 / I-08 P1 解冻时点：一律「V1 发布后 + R0 v0.4 发布 + 原型门控」；I-05 B-lite 若 V1a 试玩 Q10「愿再玩」<2/3 且 Top 困惑=「不知道还能做什么」可提前到 V1b（只读、无 R0 改动） | A 统一 V1 后 + I-05 提前通道 / B I-05 也一律 V1 后 | **A** | 保持 Ideas 裁决边界；I-05 B-lite 只读、不进 `world_hash`，风险低且直接服务 V1-P01 的「愿再玩」；其余 P1 均需 R0 v0.4，V1 期间发布 v0.4 即可 |
| **D-V1-06** | 本地化范围：V1 只承诺 zh-CN + English 双语（全量 key + 伪本地化 +30% + 字形覆盖 CI）；第三语言/社区翻译留 V2 | A 双语 / B 多语言 | **A 双语** | `GAME_DEV_REQUIREMENTS` PLY-25/UI-SCR-26 口径即 zh-CN/en；多语言是 V2 扩展 |
| **D-V1-07** | 音频出口口径：V1 取 V1-P10（Kira + ≥4 曲 + ≥40 SFX + 4 总线/24 声部 + -18 LUFS + `--audio-null` 一致）；16 曲/238 SFX 为 V1.x/V2 目标（P1） | A V1-P10 口径 / B 16 曲 + 238 SFX 全量进 V1 | **A** | V1-P10 与 `V0_PLAYABLE_SLICE` §7.2 M10 出口「≥4 首 + ≥40 SFX」一致；全量音频资产是产能风险（R3），留 P1 |
| **D-V1-08** | 发布形态与平台：V1 只承诺 Windows 离线单包 + 许可/CREDITS + 干净机断网启动；Linux/macOS/Web/跨平台报告/文档随包留 V4（V2 标签） | A Windows 单包 / B 多平台 | **A** | NFR-31/F-179 本就是 V2/V4；F-176/178/179 为 V2；V1 不承诺跨平台 |

---

## 6. 给主进程的 5 条建议（V0 完成后第一批 V1 任务怎么排）

1. **V0 关闭即打 `m9-v0-playable`，第一批 V1 任务直接派「V0b 关闭包」**（F-110 dragon、PLY-07 龙版 `first-accident`、PLY-08 `first-year`、F-122、12 神力收口、ONB-09…12 全量、F-168 全量、UI-SCR-14/15 全量、PLY-23/24）：它们已在 V1 清单里且是 M10 出口前置（`V0_PLAYABLE_SLICE` §7.2 #1「V0b 正式关闭」），**避免 V1a 重新开题**；同时让 V1 的第一迭代（Iter-6）就能产出「V0b 关闭 + 神力 ≥20 项 + 4+ 灾害 + ≥8 天气视觉 + 故事卡首版」的可玩增量。
2. **同步开三条「V1 地基」支线（不阻塞 V1a 关键路径，但决定 V1b 上限，越早越好）**：① **神力 handler 模板化**（A/B/C/D/E 五套参数化 handler 工厂 + 通用 `resolve`，把 40 个占位批量转正；`PowerRuntime` 借用化已在 T6a）；② **美术管线 V1 全量**（`tools/art/{pack_atlas,artqa,fx_check,art.lock}` + 26 生境过渡 581 帧 + 13 天气视觉 + PF-01…24 + 40 T0 物种帧表；HB-097/098）；③ **Kira 音频真接线**（合 `feat/i6-audio-kira` + AUD-26/01 + 首批 ≥4 曲/≥40 SFX 的资产样带；HB-100/101）。这三条与 Rust 主路径热点不冲突，适合填满 Iter-6 的 12–14 槽位。
3. **把 142 条 + 相关 open（T-next 04/05/11/14/16、HB V1 30 条、FHE V1 7 条、V0 子集→全量约 26 条）写入 `impl_tasks.csv` 的 V1 波次组，每迭代出一张 Wave 计划**（目标句 ≤3、任务书 ≤WIP 限、预提交砍单顺序确认、Appetite S/M、MUST ≤5、WON'T ≥3、降级阶梯）；并把 `verify_v1 --lite` 纳入合并门禁、`verify_v1` 全量纳入每迭代末（§3.9）；V1 启动前先做一次「V0 技术债量化表」与 V1 预备台账（HB-081…089 性能债、HB-091…095 内容债、HB-097…104 美术/音频/V1 功能债）。
4. **不要等 V1 全部做完才做第一次 V1-P01 试玩**：Iter-7 末做「V1-P01 提前版」（3 种子各 10–15 分钟），Iter-9 末做正式 3 种子×20–30 分钟 + **5 人 FHE 走查（FHE-T17，闭合 G-8）**；用试玩结果（10 问 + 「愿再开一局」）决定 V1b 宽度（40 T0/26 生境/16 曲/238 SFX/72 截图是否全量或按 §4.1 第 11–12 刀缩减），并把「中后期目标感」证据作为 I-05 B-lite 是否提前到 V1b 的判据（D-V1-05）。
5. **质量红线与证据纪律延续 V0，V1 不降级**：每合并 `fmt/clippy/test --locked` + 确定性 L1 + 依赖门禁 + 无 unsafe/新增零生产 unwrap + 独立审校（含架构分层 + D40 贡献）+ 截图/指标带状态戳；`artqa`/`palette_lint`/`validate-content` 随内容与资产合并；性能回归 harness（32 项）进 CI；每迭代 `GAME_DEV_REQUIREMENTS.md` 状态列回填（V1 条目 `[已实现-最小]→[已实现]` 需附证据）；`FAKE:`/`[MVP 简化]` 必须建 HB 条目并标 `stage_due`；V1 发布前 U39 Deep 巡检 A–G P0=0、P1 全关或书面裁决。

---

## 7. 自检、诚实性与局限

- **未运行声明**：本稿为规划/决策支持文档，未执行任何 cargo/verify/playtest；所有「已合/在飞/缺口」状态来自 2026-12-18 只读快照（`game` main `9933317`、`git log --oneline --first-parent -40`、`GAME_DEV_REQUIREMENTS.md` §0、`queue.md`、`HARDENING_BACKLOG.md`、`MVP_SCOPE_TRIAGE.md`、`V0_ACCEPTANCE_CHECKLIST.md`、`V0_INTEGRATION_WIRING_PLAN.md`、`FHE_ONBOARDING_SPEC.md`、`AGILE_PLAY_PROTOCOL.md`、`synthesis/ideas/I-05…I-09/verdict.md`）；分支头与 main 会继续前进，派发前以 `git log -1 main`/`git branch --no-merged main` 复核。
- **计数口径**：142 条 V1 = 与 `MVP_SCOPE_TRIAGE.md` §0.3 逐行标签一致（已脚本核对：UI-SCR 14 / F 66 / ART 17 / AUD 24 / PLY 12 / NFR 9）；每条只归一个主 Epic；P0 67 / P1 62 / P2 13 为**本稿分类 `[估算]`**，非 owner 文档既有标签；「估算规模」S/M/L 为 `[估算]`，沿用 HB 台账口径；迭代并行数与 wave 数为 `[估算]`，依赖 D34 现行 37 槽位口径，若槽位/优先级变化需重排。
- **已知局限**：① V0/M9 尚未关闭，`V0_ACCEPTANCE_CHECKLIST.md` 的 V0-P 状态快照（`1f5be7e` 时 0/18 已满足）已落后于当前 main（V0-03/04/05/06/12/17/18、powers、eco、assets 等已合），本稿不重算 V0-P，只以「V0/M9 关闭后」为 V1 进入条件；② `game` main 上的 V0b 关闭项与 V1 第一批有重叠（F-110/PLY-07/PLY-08/F-122/ONB-09…12 同时是 V0b 收尾与 V1-P11 前置），本稿把它们统一放进 Iter-6 并计入 V1-P11，不重复计费；③ 相关 open/P1 条目（HB V1 30 条、FHE V1 7 条、T-next V1 5 项、V0 子集→全量约 26 条）不计入 142，但 §2.9 已给出归属；若主进程要求「一条目一 Epic 不可跨」，按 §2 主 Epic 为准；④ `verify_v1` 为建议（脚本名/阶段 H–N 为 `[建议]`），需合并 runner/verify 维护者采纳并校准与 `verify_v0` 的重叠；⑤ 未改任何 owner 文档（`GAME_DEV_REQUIREMENTS.md`、`MVP_SCOPE_TRIAGE.md`、`V0_PLAYABLE_SLICE.md`、`queue.md`、`impl_tasks.csv` 等）；未读 `repos/`。
- **写入范围**：仅新增 `synthesis/blueprint/V1_SCOPE_PLAN.md`、`synthesis/blueprint/V1_SCOPE_PLAN-SUMMARY.md`、`synthesis/qa/v1-scope-plan-log.md`，并在 `synthesis/blueprint/INBOX.md` 末尾追加 1 条。

### 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-18 | 首版（任务 `v1-scope-plan`）：V1 定义与 8 项玩家体验；V1-P01…V1-P14 量化出口；142 条 V1 清单归 8 Epic（E1 43 / E2 15 / E3 52 / E4 3 / E5 13 / E6 5 / E7 9 / E8 2；P0 67 / P1 62 / P2 13）+ 相关 open/P1 归属（T-next V1 5、HB V1 30、FHE V1 7、V0 子集→全量约 26）；Iter-6…Iter-12 七个迭代（目标/包含条目/并行数/DoD/可砍/出口检查）+ `verify_v1` 建议；V2/冻结对照 13 刀有序砍单表 + I-05…I-09 门控解冻表；5 大风险与 8 条待裁决（带推荐）；5 条主进程建议。未改 owner 文档；未运行任何命令。 |
| v1.1 | 2026-12-21 | 主进程裁决 D48：`D-V1-01…D-V1-08` 全部采纳推荐 A（口径签字）；§6 建议 S-01…S-04 延后 V1、S-05 即刻生效；不改变 D43 的 V0 优先与 V0 期间不新派 V1 任务。 |
| v1.2 | 2026-12-21 | 追加 §8「D52/D53 IDEAS LAB 裁决注（2026-12-21）」：I-10 Art Pack / Theme Swap（D52，`adopted_partial`）与 I-12 Logic Swap（D53，`adopted_partial`）；§4.2 冻结集加 D52/D53 注（Art Pack 非 Mod 分发，F-129/F-130/F-180/UI-SCR-13/PLY-20 维持 CUT）；§4.3 增补 I-10 / I-12 两行与一句话；**不改 V1 142 条计数、不新增 V1-P 编号、不改 D48 的 V1 口径**。回填子进程 docs-backfill-d52-d53；未 commit/push。 |

---

## 8. D52/D53 IDEAS LAB 裁决注（2026-12-21）

> 依据：`synthesis/ideas/I-10-art-pack-swap/verdict.md`（D52）与 `synthesis/ideas/I-12-logic-swap/verdict.md`（D53）；`workspace/state/directives.csv` D52/D53；`synthesis/blueprint/SHARED_CONTEXT.md` §18。**本节只追加口径，不改本稿 §1–§7 的 V1 142 条清单、优先级计数、V1-P01…P14 编号与 D48 签字；I-10/I-12 均不新增 V1-P 编号、不占 V1a 关键路径、不进 V1 142 条计数**（若后续要进 V1 清单，由主进程另裁并同步 `MVP_SCOPE_TRIAGE.md`）。

### 8.1 I-10 Art Pack / Theme Swap（D52，`adopted_partial`）

| 阶段 | 裁决内容 | 本稿对应位置 / 约束 |
|---|---|---|
| **V0（最小替换）** | 以在飞 `feat/art-pack-swap` 为唯一事实收敛合入：`--art-pack <dir>` / `WB_ART_PACK` overlay 目录 + 可选 `pack.json`（`name`/`version`/`license`/`credits`/`art_version`/`overrides`）；只读校验脚本（`tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`，输出 `artpack_report.json`）；1 个 palette-swap 夹具包（`tests/fixtures/artpacks/`）；「同存档同 tick 序列 core 与夹具包下 `world_hash` 逐字节一致」单测。**不新派 V0 页面/新 crate（D43）**，不做 `artpack.ron` 完整 schema/`kind`/`extends`、不做设置界面 | 挂 V0 既有资产/字体/CI 任务；未设 `--art-pack`/`WB_ART_PACK` 时与现状逐字节一致（零行为变化） |
| **V1（Theme Overlay + validate）** | `wb_render::atlas::pack`（std-only：清单最小 schema 解析/写出、V-01…V-16 的 V1 子集校验、回退表、`artpack_hash` 输入拼接，不读文件、不依赖 Bevy）+ `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、`ArtPackSet`、加载期 64 项索引→索引 remap 查表、`artpack_report.json`、警告/错误分级、CLI/环境变量切换、进程重启生效）+ `wb_headless artpack validate <dir>`（唯一权威校验器）+ 演练子集（core + palette-swap + slate-theme，只跑 4–8 张基准截图 + diff 报告，**不进 V1-P09 72 截图矩阵**） | **V1b Iter-10 美术全量顺带项**（V0/M9 关闭后，D48）；**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**（约 2.5–4 人日 `[估算]`）；**V1-P09 只认 core 包渲染结果**，替代/AI 包不得替代 V1-P09 成品线验收。**不做**：设置界面下拉、运行时原子切换、`WorldArt` 泛化（`Arc<dyn WorldArt>`）、实体「帧名→索引」间接层、`wb_mod` 加载序集成、`ModManifest` 推荐外观包 |
| **V2 门控** | V2a 运行时原子切换（staging 全量构建 → 帧边界 swap → 旧包延迟释放，失败保留旧包 + 诊断 toast）+ 设置页「美术包/主题」下拉；V2b 社区包本地导入/禁用（不联网）、局部覆盖（`EditImage` 类）、AI 包审查流、逐帧/文件监听热重载、`kind: Overlay` 改名 `ModPack`/`Patch` 与 `wb_mod` 加载序集成 | 六条门控全过才启动（见 §4.3 I-10 行）；V2a / V2b 各自独立 go/no-go；D49 下运行时切换仅在 `bevy_view` 构建可测 |
| **驳回** | 在线包市场/自动下载/账号评分；包内脚本/代码；美术包改内容定义（物种/规则/物品/群系）；包签名/PKI；AI Live-Generated；`artpack_hash` 进入任何模拟/存档/回放哈希 | 与 I-01「不建 `wb_script`」、I-09「在线/赛季驳回」一致；美术包是纯数据 |

**三条硬边界（写入验收）**：① **确定性红线**——`artpack_hash = blake3("wb_artpack.v1" ‖ pack_id ‖ pack_version ‖ sorted(path ‖ sha256))`（复用 `wb_core::blake3`，不新增哈希实现），**只属表现层，永不进入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`，不进存档段/回放校验/联机匹配**；`wb_sim`/`wb_world`/`wb_save` 不知道包存在（D44 依赖方向不变）；remap 后不得用原 `palette_hash` 冒充包声明色板（单列 `remap_hash`/`effective_palette_hash`，仅 64 项 `u8→u8` 加载期确定性查表 + 可选 62 色值替换、无浮点）。② **D46 零迁移 + 一种清单格式**——核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`（`id: "core"` 固定，路径、`ui_icon_*`/`art_icon_*` 命名空间、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 零迁移）；替代包沿用同一语义 ID、不得重命名物种/群系/图标/令牌 ID；`assets/art/manifest.json` 仍是生成器产物（校验器只读）；**V0 只认在飞 `pack.json`，V1 一次迁并为 `artpack.ron` 唯一权威**（`pack.json` 兼容读入带 deprecation 警告或直接废弃），仓库内不得长期并存两套清单权威；`overlay` 一词专指在飞的文件覆盖语义。③ **范围与时点边界**——V0 不新增页面/crate、不申请 V0 新派（D43）；V1 不碰 §4.2 CUT 面（F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法维持 CUT，V1 不接 `wb_mod`）；数据/校验/加载在默认 features（无 bevy，D49）可工作，帧边界切换/设置界面只属 `bevy_view` 且留 V2。

**许可/AI/回退分级**：许可白名单（CC0 / OGA-BY 3.0、4.0 / CC-BY 4.0 / OFL 1.1；禁 CC-BY-SA / GPL / NC）按分发链分级——官方/随游戏发行包 **Error 拒载**；玩家本地自用独立 mod 包 **Warn + UI 红标**；校验器是字段闸门、不是法律保证。AI 字段必填（`ai_assisted`/`ai_tools`/`direct_pixel_ratio ≤ 30`/`t0_human_redrawn`/`prompt_digests` 仅摘要/`human_edit_note`），「自报 + 抽检」，AI 只在离线制作期使用。**Error**（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活；**Warn**（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中比例 >20%、缺可选字段）= 可激活 + 诊断 + 报告；L4（占位 + error 诊断）只在 L0–L3 全失败（core 也缺）时发生且禁止静默回退帧 0，core 与官方发行包禁止 L4；包内路径必须为包根内相对路径（禁 `..`/绝对路径/盘符/符号链接逃逸）。

**验收条目 AC-1…AC-5（摘要；全文见 `I-10-art-pack-swap/verdict.md` §四）**：AC-1 V0 替换与还原（`--art-pack` 可启动、截图变化 ≥ 首次实测校准阈值、UI 布局包围盒 diff=0、取消包重跑与基线逐字节一致、`artpack_report.json` 含 `pack_id`/`source_pack`/`fallback_l2`/`artpack_hash`）；AC-2 确定性与隔离（core 与夹具包 `world_hash` 逐字节一致，`artpack_hash` 不同且不出现在任何模拟/存档/回放哈希字段/段；`cargo tree -p wb_sim`/`wb_world`/`wb_save` 无 artpack 依赖；默认 features 可校验）；AC-3 校验器与负例（core 0 error；非法清单/缺 `name`/缺许可/AI 比例 40%/T0 未重绘/调色板缺色或 P60·outline 被改/图集越界重叠/路径穿越 `../` → Error；单文件缺失或损坏、`art_version` 不一致 → Warn + 回退 core + 计数）；AC-4 D46 与单一格式（路径零迁移、命名空间与字体回退链不变、一种清单权威）；AC-5 性能与不回归（low ≤16 / medium ≤64 / high ≤128 MiB；core 包 V1-P09 72 截图矩阵与 `artqa` 不回归；演练子集不含 V1-P09 基线；`--soak` 不因包层回退；未设包时与现状逐字节一致）。**重访信号/止损**：任何把 `artpack_hash` 写入模拟/存档/回放哈希的提案、第二套 `ui_icon_*` 权威或第二套清单长期并存、L2 命中 >20% 的包流入发布、替代/AI 包替代 V1-P09 验收、low 档纹理 >16 MiB 或切换丢帧超 1 帧、社区包导入前未完成路径穿越/zip 炸弹测试——任一触发主进程复核；V1b 排期吃紧时 V1 最小版可再降级为「只做 palette remap 加载 + 校验脚本」。

### 8.2 I-12 Logic Swap（D53，`adopted_partial`）

| 阶段 | 裁决内容 | 本稿对应位置 / 约束 |
|---|---|---|
| **V0（最薄可替换演练）** | V0 关闭前、**时间盒 1–2 个子进程**，只做：① `PowerRegistry::replace_handler`（或等价 handler 注册替换）；② 一个 `wb_sim` 测试证明替换 handler **不改内核**即可生效；③ A/B 对照（同一 seed / 同一命令序列 → `state_hash` 或行为指标一致）；④ `SimSystem::impl_id` / `SimSession::module_manifest` 最小接口（**若成本低**）。替代实现仅测试专用（`cfg(test)` / 测试文件内），默认不发布 | 零 R0 改动、不改存档、不改 `wb_api` 公开类型语义；探索 V0 的 `wb_headless scenario --module` 与报告 `module_manifest` 字段（LS-T03）**不在 V0**，并入 V1 的 `wb_headless ab`；可并入现有修复波次，不占 V0 关键路径（D43） |
| **V1（四端口 + ab + 清单校验）** | ① 首批 4 端口：`DecisionPolicy`（AI 决策，`wb_sim::ai`）、`PathPlanner`（寻路，`wb_api::path` + `wb_path` 实现）、`WeatherModel`（天气/灾害，`wb_sim::wx`，复用 `WeatherSink`/`HazardSink`）、`FaunaModel`（动物生态，`wb_sim::fauna`，复用 `FaunaHabitat`），默认实现即现有内置、T0 逐字节零变化；② `wb_headless ab`（A/B 差分命令，T0/T1/T2 判定 + 首处分歧定位）；③ `ModuleManifest` 读档校验（不符即拒 `ModuleMismatch`，不静默回退）；④ R0 v0.4 候选 **`V04-LS-01`**（存档 meta / 检查点记录模块清单指纹 `module_hash`，不参与 `world_hash`） | V0/M9 关闭后（D48）；归 **V1-P14 / HB-025** 门控内；**不新增 V1-P 编号、不占 V1a 关键路径**；`StorySelector`（只读纯函数、不进哈希）与 `EcologyModel`（`wb_world::ecol`，端口归属待分层裁决）作为 V1b 低成本追加；`wb_data::PowerDef.handler` 字段为 V1 可选低优先；每端口十条合同（`exploration.md` §5.9）+ ≥3 Mutant |
| **V2 门控** | 运行期同档热切换、动态库加载（`abi_stable`/`hot-lib-reloader`）、WASM 逻辑沙箱（Extism/wasmi）、Mod 代码模块、经济/政治/生命周期/生成管线/调度端口、跨构建模块等价（DetL2） | 六条门控全过才启动（见 §4.3 I-12 行）；V2a（动态库/WASM/运行期切换）/ V2b（经济·政治·生命端口）各自独立 go/no-go；经济/政治/生命保留 `SimSystem` 粗粒度槽位但**现在不提取专门端口** |
| **驳回** | 运行期同存档热切换（LS-L4，破坏 `world_hash` 连续性与重放等式；需求由 I-06 检查点分叉承担）；`wb_mod` 加载代码模块（违背 NFR-40）；复活 `wb_script` / 公开 ABI（I-01 裁决 B 保持）；`ModuleManifest` 指纹进入 `world_hash` | 不建新 crate、不新增 `SystemId`/阶段、不改存档格式、不改 `SimConfig` 字段 |

**五条硬边界（写入验收）**：① **确定性红线——槽位名就是哈希域，清单指纹不进世界哈希**：替换实现必须复用槽位名（`SimSystem::name()`）、阶段、排序键，另以 `impl_id`/`impl_version` 区分；`state_hash()` 纯函数、规范字段序；随机只经既有 `stream(seed, sys, entity, tick, salt)`，禁墙钟/环境随机/`HashMap` 迭代序/浮点入裁决；`ModuleManifest`/`module_fingerprint`/`module_hash` **永不进入** `world_hash`/`state_hash`/`PartsHash`/`content_hash`/`data_hash`/`rule_hash`；T0 只承诺**同构建**逐字节（每 50 tick `StateHash`、每 400 tick `world_hash`、`PartsHash`、事件/回执序列、`audit_violations == 0`、双方 `--dual` 通过），跨构建只做 T1/T2。② **替换层级与依赖方向**：只认 LS-L1 源码级 / LS-L2 装配期端口（V1 主推）/ LS-L3 编译期 feature（仅实验/对照构建，**默认 feature 永远只含 builtin**）；端口一律每 tick / 每批一次的批量调用，热路径零堆分配（`alloc_per_step.p95 == 0`，GATE-07）；跨 crate 共享的端口 trait 只放 `wb_api`（纯类型、对象安全、无泛型方法，`wb_api` 改动走 `[CONTRACT-CHANGE]` 与 `WB_API_VERSION` 流程），`wb_sim` 内部端口放 `wb_sim`；`wb_sim` 不得依赖 `wb_mod`/`wb_net`/`wb_narrative`/`bevy_*`（D44 方向不变）。③ **范围与时点边界**：V0 关闭前只看时间盒 1–2 个子进程的最薄演练（不做四端口、不做 `wb_headless ab`、不做 `ModuleManifest` 读档校验、不做 `wb_headless --module`、不做演练制度化清单）；V1 归 V1-P14 / HB-025 门控内；替代实现默认 `cfg(test)`/测试专用，被采纳的替代实现**替换**内置实现而非长期并存。④ **读档/回放不静默退化**：V0 替代实现仅用于新会话测试，不用于读档；V1 起替代实现必须在读档/回放路径被同样装配（模块工厂/清单注入）或由 `ModuleManifest` 指纹前置校验——不符返回 `ModuleMismatch` 并**拒绝读档**，绝不静默回退 builtin、不 panic、不覆盖原档；`system_as::<T>()` 对已替换槽位返回 `None` 是合法语义（调用方不得 panic/静默跳过，`ports.rs` 文档写明并以测试断言）。⑤ **预算与门禁纪律**：端口合同必须携带 `BudgetGuard`/固定工作量配额（超额记 `deferred`，可见、不静默丢）；`PathQueue` 1.0 ms 硬守卫与 `PATH-01` 配额、`STG-4U ≤0.30 ms`、`STG-4P ≤0.50 ms`、天气子帽 ≤0.13 ms 属端口合同；T2 判据 1024² `step_ms.p95 ≤ 4.00`/`p99 ≤ 8.00`、`alloc_per_step.p95 == 0`、相对 A 的 P95 退化 ≤10%；替换实现与普通 PR 同门禁；每端口 ≥3 个 Mutant（确定性/语义/预算分配）必须被 T0/T1/T2 抓出，否则该端口验收无效。

**验收条目 AC-1…AC-5（摘要；全文见 `I-12-logic-swap/verdict.md` §四）**：AC-1 V0 最薄演练——`replace_handler` 单测（替换成功返回旧 handler、越界返回 `None` 且表不变、元数据不变、`builtin()` 行为零变化）+ 一个 `wb_sim` 测试用替代 handler 替换 12 个示范神力之一后同一 `PowerOp` 序列 `preview`/`resolve` 走替代实现生效 + A/B 对照（语义等价过 T0；故意改行为过 T1 且差异被记录可定位）；`cargo test -p wb_sim`、`--dual`、`fmt`/`clippy` 全绿。AC-2 V0 最小接口（若成本低）——`SimSystem::impl_id()` 默认 `"builtin"`（可选 `impl_version()` 默认 1）+ `SimSession::module_manifest()`（+ 可选 `replace_system()`）；单测断言默认全 builtin、替换后清单含替代 `impl_id`、`system_as::<T>()` 返回 `None` 不 panic；`ModuleManifest` 不进 `state_hash`/`world_hash`；不往 `SimConfig` 加字段、旧存档 `restore_from_bytes` 仍成功。AC-3 V1 四端口默认实现 T0 等价 + 每端口 ≥3 Mutant + T2 预算。AC-4 `wb_headless ab --scenario <name> --ticks N --seeds <…> --a builtin --b <slot>=<impl> --profile t0|t1|t2 --report <json>`；报告含 `module_manifest`、`module_fingerprint`、`a`/`b` 摘要、`first_divergence`、`verdicts: {t0, t1, t2}`；3 个 golden 场景（`v0_slice` 1000 tick / `year10` 4000 tick / `path_stress`）；T1 阈值在 ≥5 个种子上判定；T2 3 次取 P95 中位；默认构建只含 builtin。AC-5 V1 `ModuleManifest` 读档校验（不符返回 `ModuleMismatch`，不 panic、不覆盖原档、不静默回退 builtin）+ `CONTRACTS-R0.md` §8 候选节登记 `V04-LS-01`（现行权威仍 v0.3.2）；`wb_mod` 不加载代码、无新 crate/新 `SystemId`、不复活 `wb_script`；`cargo tree -p wb_sim` 无 `wb_mod`/`wb_script`/wasm 依赖。**重访信号/止损**：`ModuleManifest`/`impl_id` 写入 `world_hash` 等哈希、批量 `dyn` 使 `STG-4U`/`STG-4P` 退化 >10%、V1 前读档切到分段型编码需重审 `encode_state/decode_state`、出现闭源/独立分发第三方逻辑需求、某端口出现第二个长期并存实现、经济/政治/生命出现具体重写需求、以「替换实现」为名绕过审校或触碰 `wb_mod`、`debate.md` 落盘提出相反新证据——任一触发主进程复核；V0 时间盒内 `replace_handler` 演练因在飞 `PowerRuntime` 接口变化无法落地时，V0 降级为「仅 `replace_handler` + 单测」；V1 排期吃紧时 `wb_headless ab` 可先降级为 `wb_sim` 集成测试对照器。

### 8.3 对 V1 清单、计数与回填的影响（不改既有编号）

- **V1 142 条计数不变**：I-10（D52）与 I-12（D53）均不新增 `V1-P` 出口编号、不进 V1 142 条计数、不占 V1a 关键路径；I-10 的 V1 工作 = V1b Iter-10 美术全量顺带项（Theme Overlay + `wb_headless artpack validate` + 演练子集）；I-12 的 V1 工作 = V1-P14（可扩展性演练）/ HB-025 替换演练门控内的逻辑侧延伸（四端口 + `wb_headless ab` + `ModuleManifest` 读档校验 + `V04-LS-01` 候选）。
- **V0 内唯一可做项**：I-12 的 V0 最薄可替换演练（时间盒 1–2 子进程，`PowerRegistry::replace_handler` 或等价 + `wb_sim` 测试 + A/B 对照 + 可选 `impl_id`/`module_manifest` 最小接口）；I-10 的 V0 工作 = 在飞 `feat/art-pack-swap` 收敛合入 + 只读校验脚本 + 夹具 + `world_hash` 一致单测（挂 V0 既有资产/字体/CI 任务，不新派 V0 页面/新 crate）。
- **回填指针**：`ART_CONTENT_PIPELINE_PLAN.md` §12「Art Pack 接口预留（D52）」（V-01…V-16 校验点、Error/Warn 分级、五级回退、VRAM 预算、`artpack_hash` 域、许可按分发链分级）；`GAME_DEV_REQUIREMENTS.md` §3 末尾「ART 注记（D52/D53）」与 §6.1 NFR-07 注记、§8.5 变更记录 v2.4；`SHARED_CONTEXT.md` §18；`workspace/state/directives.csv` D52/D53。**未改** `GAME_DEV_REQUIREMENTS.md` 既有编号（ART-01…ART-40 / NFR-01…NFR-47 / F-01…F-196）与状态计数；**未改** `CONTRACTS-R0.md`（`V04-LS-01` 候选登记、`ARCHITECTURE_LAYERING_GUIDELINES.md` §9 逻辑模块替换演练节、`queue.md`/`impl_tasks.csv` 任务登记为 D53 遗留待办）。
- **后续待办（交主进程/state steward）**：`ARCHITECTURE_LAYERING_GUIDELINES.md` 增补「Logic Swap 约定」与 §9 第 6 条逻辑模块替换演练；`CONTRACTS-R0.md` §8 候选节登记 `V04-LS-01`（不改版本号）；`workspace/state/ideas.json` 记 I-10 / I-12 verdict；`queue.md` / `impl_tasks.csv` 登记 V0 时间盒任务（LS-T01 + 演练测试 + 可选 LS-T02 的 `impl_id`/`module_manifest` 部分）与 V1 待派（LS-T05…LS-T08）；I-12 `debate.md` 待辩论子进程落盘后原位归档（不改 D53 结论）。
