# Ideas 裁决回填日志（apply-ideas-verdicts，2026-12-18）

> 任务：把 I-04/I-05/I-06 三份 verdict 回填到相关章节（R2 修订口径，小改动，不破坏既有编号）。
> 依据（只读）：`synthesis/ideas/I-04-multiscale-world-zoom/verdict.md`（2026-12-18，部分采纳 D′）、`synthesis/ideas/I-05-living-world-director/verdict.md`（A(P0)+B-lite(P1)+D-lite(P1–P2)+C(P2 默认关)）、`synthesis/ideas/I-06-world-time-machine/verdict.md`（路线 B 分阶段 P0/P1/P2）、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1、`synthesis/blueprint/SHARED_CONTEXT.md` §13–§14（M-10/M-11）。
> 未修改：`CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`workspace/state/*`、`synthesis/ideas/I-0*/verdict.md`、`IDEAS_REGISTRY.md`。`CONFLICT_ADJUDICATION.md` §E 是否并入 I-04…06 由主进程处理。

## 1. 改动总表（章 / 节 / 改什么 / 依据 verdict 行）

| 章 | 节 | 改什么 | 依据（verdict 行） |
|---|---|---|---|
| 10 渲染与像素美术 | 新增 §4.6「连续缩放与全景概览（M-10/M-11；I-04 裁决回填）」 | ① `ZoomLadder` 连续缩放参数域 `[p_full,128]`、显示层连续/采样档离散+滞回 ±10%、锚点保持与像素完美公式、漂移 ≤1 虚拟像素；② 远景 `<4 px/格` 全景概览只画 1 四边形 + 符号层（≤350 实例），`ppc<1` 概览采样；③ `SummaryPyramid`/`ChunkSummary` 96 B/chunk、错相刷新、**派生不入档/不入 `world_hash`/不参与裁决**、`summary_tick`；④ `overview_chain` 级 k=1..4、覆盖优先+调色板量化、计入 13 §7 纹理预算、与小地图同源、已发现掩码；⑤ 4096² 延后门控引用（13 §4.6）+ 宇宙可玩层驳回 | I-04 verdict L8–L14, L17–L18, L20–L21, L30 |
| 11 UI 与图标设计规范 | §2.5 小地图表新增一行；新增 §4.7「全景概览、时间轴与回放入口」 | ① 小地图/全景概览与 10 章 `overview_chain`+`SummaryPyramid` 同源（派生、不入档/不入哈希）；② 概览/全景入口（图层/点击符号定位/`ChunkSummary` 悬停/已发现掩码）；③ 时间轴抽屉（事件刻度/年季日标尺/100 tick 缩略图、`TimelineCursor.cursor_tick` 仅 UI 状态、松手重放+`StateHash`@50/`world_hash`@400 校验、`[`/`]` 书签、UI ≤1 ms）；④ 分支入口仅 R0 v0.4 后开放（置灰/水印/AB 只读 diff） | I-04 verdict L8–L9, L21；I-06 verdict L7–L8, L11–L13, L16 |
| 12 确定性存档与重放 | 新增 §10.5「时间轴/分支所需接口提案（需 R0 v0.4 登记，未冻结）」 | ① P0：`KeyframeRef` 提案、`TimelineCursor` 仅 UI 会话状态、沿用 §10.2 校验/§10.3 `.wbd`；② P1：`BranchId`/`BranchMeta`、`saves/branches/<branch_id>.wbsv`、独立 `seq`/`epoch`、原分支字节不变、段 1 meta 或 TOC 新段（**未冻结**、不得擅占 0–22）、`encode_branch_delta` 增量快照提案与门控；③ 4 条测试指向 14 §5.6/26 `DA-25…DA-28` | I-06 verdict L7–L8, L11–L13, L16 |
| 13 性能工程与基准 | 新增 §4.6「摘要金字塔、概览重建成本与 4096² 档位门控」；§7 渲染预算表新增一行 | ① `SummaryPyramid` 内存/刷新、`overview_chain` 内存/更新重烘成本口径（均 `【推算】`/`[待实测]`，不新增 `PB-*`）；② 观察一致性测试族（`zoom_ladder_worldhash_invariance`/`summary_pyramid_equals_full_recompute`/`overview_staleness_bound`/`overview_symbols_deterministic`，承接 §4.4；误差 ≤1.64% 仅观测不替代逐字节相等，D-02r/GATE-04；`StateHash`@50/`world_hash`@400）；③ 4096² 五条 go/no-go 门控（标注待实测；未过不承诺）；④ §7 表新增「概览 mip 链/摘要金字塔（派生）」行 | I-04 verdict L9–L14, L17–L18, L21 |
| 14 测试与验证策略 | 新增 §5.6「多尺度与时间轴用例族」 | `DA-21…DA-24`/`AR-21…AR-22`（多尺度/缩放一致性）与 `DA-25…DA-28`/`AR-23`（时间轴回放/分支 diff）断言表，全部 `[未运行]`；沿用 26 DA/AR 横切族不新起编号族；P1 分支门控与 `INTEGRATE` 默认关重申 | I-04 verdict L8–L11, L23；I-06 verdict L7–L8, L13, L16 |
| 21 天气灾害与神话神力 | 新增 §5.9「D-lite 文化内生与 Faith/Favor/Doom 的衔接」 | 圣典化 `ScriptureEntry`（`tenets ≤4` 不动）、纪念日 `MemorialFestival`（纯展示+复用 08/06 节日钩子）、口传失真/传闻扭曲（`LegendEntry`/`StoryReach` 基于 `RUMOR`/`Belief`）；首版 14C 派生、不写 16D、不入 `world_hash`；`Favor`/`DoomRun` 不读传说（铁律 4）；D-deep 延后；权威版走 R0 变更 | I-05 verdict L9, L11, L14–L15 |
| 22 宏观历史与涌现叙事 | 新增 §6.10、§6.11 | ① §6.10 B-lite 只读 Director：`DirectorState`/`director_pick` 纯函数提案（≤1 条/tick、≤5 条/次、2000 tick 冷却）、14C 派生不入 `world_hash`、不新增 `SystemId`（`0x0095` 仅提案）、B-full 驳回、5 条测试；② §6.11 D-lite：圣典化/纪念日/口传失真/传闻扭曲（14C 派生、`scripture_rules.ron`/`legend_distortion.ron`、事实账本不改写、不读传说）、D-deep 延后、与预言/末日事实消费衔接 | I-05 verdict L8–L9, L11, L14–L15 |
| 23 多人联机与 Mod 架构 | 新增 §2.9「I-06 时间机器（P0 回放观看/时间轴只读；P1 分支命名空间提案，未冻结）」 | P0：回放观看/时间轴只读、不新增网络消息、`cursor_tick` 仅 UI 状态；P1：分支命名空间/独立存档文件/独立 `seq`/`epoch`/元数据不入 `world_hash`/不引入跨分支锁步（**需 R0 v0.4，未冻结**）；P2 延后与实时倒带/内嵌编码器驳回；`DA-25…DA-28`/`AR-23` 用例指引 | I-06 verdict L7–L13, L16 |
| 24 LLM 叙述层可选架构 | §1.3 默认策略后新增 C 说书人条目 | `StoryVoice`（`LlmTaskKind::StoryVoice` 或 `StoryExtend` 的 `style_id`）：1 张 `StoryCard` + ≤4 `cited_event_ids`、`style_pack.ron` 仅入消息 1 风格位、模板 fallback `story.<id>.style.*`、默认关 + `effects_enabled=false`、录制键含 `style_id`/`template_hash`、沿用 §6 预算；不得当导演/筛选/改事件；5 条测试 | I-05 verdict L10–L11, L14 |
| 25 美术素材规格与像素动画管线 | 新增 §2.4「多尺度素材规格：全景符号与概览色块」 | 多尺度资产分层（远景 = 概览色块 + 符号层，不画精灵）；符号规格（聚落徽记 8×8/16×16、政体/首都 16×16、事件钉 8×8、选中/焦点环 16×16；复用 11 §5 图标规范/`icon_registry.ron`，不扩 T0–T3 工作量）；概览色块「覆盖优先+调色板量化」、不进 `art.lock.json`、计入 13 §7 运行时纹理口径；`ART-T27 overview_symbol_contract`（`[未运行]`） | I-04 verdict L8–L10, L21, L23 |
| 26 Demo 与逻辑验证用例集 | §2.1 横切行；§2.2 新增两行；§14 `O-26-15` 更新 | `DA-01…28`/`AR-01…23` 范围；新增用例族「多尺度/缩放一致性」(`DA-21…DA-24`/`AR-21…AR-22`) 与「时间轴回放/分支 diff」(`DA-25…DA-28`/`AR-23`)，全部 `[未运行]`，引用 DA/AR 子族扩展；`O-26-15` 由「待 R3」改为「已回填·待 FN 落表」 | I-04 verdict L10, L23, L27；I-06 verdict L7–L8, L13, L16 |
| 27 术语表与决策记录索引 | 文首速览；§1.3 标题 + 新增 §1.3.7；§3.1.5；§6 注；M-27-01；D-27-09；§9.4 | T281–T292 共 12 条新增术语（SummaryPyramid/ChunkSummary、ZoomLadder、OverviewChain、SymbolLayer、Director、LegendEntry/StoryReach、ScriptureEntry/MemorialFestival、StoryVoice、BranchId/BranchMeta、TimelineCursor/KeyframeRef、4096² 门控、观察一致性测试族），注明 owner/状态；§3.1.5 扩为 I-01…I-06 并补 I-04/I-05/I-06 裁决行（含被否/重访/状态/落点）；计数更新；D-27-09；§9.4 回填记录 | I-04 verdict L5–L30；I-05 verdict L5–L17；I-06 verdict L5–L17 |
| 00 总纲要 | §9 变更记录新增一行 `R2 方向注（Ideas 裁决）` | 仅一行方向注：I-04/I-05/I-06 已裁决结论摘要 + 指向 27 §3.1.5/§1.3.7 与各章；未改其它正文 | I-04 verdict L5–L18；I-05 verdict L5–L11；I-06 verdict L5–L13 |

## 2. CH 变更记录

已向 13 份 `synthesis/blueprint/r1-changes/CH-NN.md` 末尾追加「## Ideas 裁决回填（2026-12-18，apply-ideas-verdicts）」节：CH-00、CH-10、CH-11、CH-12、CH-13、CH-14、CH-21、CH-22、CH-23、CH-24、CH-25、CH-26、CH-27（含项/位置/改什么/依据 verdict 行 + audit 前后）。

## 3. audit_blueprint 前后（`node workspace/scripts/audit_blueprint.mjs --doc NN`）

| 文档 | 改前 E/W | 改后 E/W | 行数前→后 | 说明 |
|---|---|---|---|---|
| 00 | 0/23 | 0/23 | 680→686 | 仅 §9 一行 |
| 10 | 0/6 | 0/6 | 1218→1228 | §4.6 |
| 11 | 0/2 | 0/2 | 1218→1228 | §2.5 行 + §4.7 |
| 12 | 0/7 | 0/7 | 742→759 | §10.5 |
| 13 | 0/17 | 0/18 | 959→975 | §4.6 + §7 行；+1 为无戳数字 warning，无 error |
| 14 | 0/6 | 0/6 | 978→992 | §5.6 |
| 21 | 0/4 | 0/4 | 1311→1321 | §5.9 |
| 22 | 0/1 | 0/1 | 1399→1424 | §6.10–6.11 |
| 23 | 0/2 | 0/2 | 1468→1477 | §2.9（中途曾因 12 §10.5 未落盘出现 1 个 broken_cross_ref，补 12 §10.5 后归零） |
| 24 | 0/1 | 0/1 | 1026→1028 | §1.3 条目 |
| 25 | 0/2 | 0/2 | 1176→1185 | §2.4 |
| 26 | 0/7 | 0/7 | 532→540 | §2.1 行 + §2.2 两行 + O-26-15 |
| 27 | 0/31 | 0/33 | 1530→1567 | §1.3.7 + §3.1.5 等；+2 为无戳数字 warning（含并行 R2 早期修订），无 error |

- 结论：13 章 **error 前后均为 0**（无新增 error）；`crossrefs_broken` 均为 0；warning 仅 13/27 各 +1（新增行的无戳数字提示，属 warning）。

## 4. 并发与遗留

- 编辑期间 00 §9 `R2 占位` 行、26 章与 27 章被并行 R2 早期修订（fix-r2-0026）改动；本任务在其上增量插入，未覆盖并行改动（`O-26-15` 已存在，故改为更新其状态而非新增重复行；27 文首计数行已被并行修订合并为 T 134 条 / 全局裁决 65 项（I×6、M×11、R0-DEC×23），本任务 §9.4 行相应注明合算口径）。
- 遗留（交主进程）：
  1. `CONFLICT_ADJUDICATION.md` §E 是否并入 I-04/I-05/I-06（27 §3.1.5 已索引，待主进程合并）。
  2. I-04/I-05/I-06 原型/门控项（`render-ext` P-A、`prototype/time-machine-branch`、D-lite 原型）尚未实现，相关成本/门控均标 `[待实测]`/`[未运行]`，不得当已通过。
  3. `DA-21…DA-28`/`AR-21…AR-23` 的 26 fusion-notes 全量字段行待补（O-26-15）；I-06 P1 分支接口待 R0 v0.4 登记（12 §10.5 明确未冻结）。
  4. 13 §13.1 MUST 表未新增 MUST 行（本轮仅测试族引用，不改变既有 `MUST-13-*` 编号）；27 的 T281–T292 需 `T27-01` 脚本下次运行按 `1..292` 复核。
