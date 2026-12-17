# fix-wave34-batch 修订日志（R2 早期小修 · 波次 3/4 补修）

> 范围（仅本任务独占的 6 章）：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 **18、20、21、22、24、25** 章（就地小修）+ 各自 `synthesis/blueprint/r1-changes/CH-NN.md` 追加「R2 早期小修（2026-12-17/18，fix-wave34-batch）」节。未改 23/14/16/19/09/08/02/13/00/26/27，未改 `workspace/state/`、`CONTRACTS-R0.md`、`SHARED_CONTEXT.md`。
> 依据：`synthesis/qa/r2-early-review-wave34.md`、`synthesis/qa/r2-early-review-wave34b.md`（仅取尚未被 owner 修复的 P1/P2）；`SHARED_CONTEXT.md` §9–§14（M-01…M-11）；`CONTRACTS-R0.md` **v0.3.1**；`fix-r2-batch2-log.md`、`fix-r0v03-residuals-log.md`（避免重复）；盘上 `00-总纲要.md` v0.3-R1、`16-里程碑路线图.md` §1.6、`23`/`12`/`13`/`19` 现行稿。
> 日期：2026-12-18。子进程：fix-wave34-batch。

## 0. audit 前后（`node workspace/scripts/audit_blueprint.mjs --doc NN`）

| 章 | 修前 E/W | 修后 E/W | 字数 | 锚点（有效/失效） | 说明 |
|---|---|---|---|---|---|
| 18 | 1E / 2W | **0E / 2W** | 9,347 | 0/0 | L317 问句 `not_found_as_fact` 误报消除 |
| 20 | 0E / 4W | **0E / 4W** | 20,802 | 72（0 失效） | 仅改文本/样板/引用 |
| 21 | 2E / 4W | **0E / 4W** | 23,789 | 129（0 失效） | 2 个失效锚点修复 |
| 22 | 0E / 1W | **0E / 1W** | 19,419 | 5（0 失效） | — |
| 24 | 0E / 1W | **0E / 1W** | 16,938 | 90（0 失效） | — |
| 25 | 0E / 2W | **0E / 2W** | 23,914 | 26（0 失效，修前 0） | 补 26 条锚点 |

## 1. 18-启动提示词.md

| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头注 | 版本 v0.2；最近修订加 `/ R2 早期小修（wave34）` | 修订记录 |
| §2.1 读文档 2/5、§2.1 表行 4/5/9、§3.2 注、§4-4、§7 证据表 | 13 改「基准执行与引用 owner：预算唯一权威 `〔R0:C-04/*〕`、分频 `FD-01…FD-73`+`〔R0:C-02/FREQ〕`（R0 v0.3.1 `R0-DEC-21`）」；`L1/L2/L3`→`DetL1–3`；`StateHash`≠低频 `world_hash`；`CONTRACTS-R0 v0.2`→v0.3.1；证据表 `SHARED_CONTEXT` §5–§12、M-01…M-09 | X-32、V-21、V-29 |
| §1.2 并行上限行、§4-11、O-18-02 | 写清 00 §6（R1 v0.3）现文「实现期每里程碑 ≤3 人且写作用域不重叠；调研/融合期 20–32」，与 16 §1.5(4) 一致；旧“最多 9 个”已不在 00 §6；O-18-02 → `[已同步·00 R1 §6；R4 复核]` | X-33 |
| §3.1 crate 行/工具链行/I1+ 行、表后注 | `R0 v0.2`→v0.3.1；I1+ 进度刷新为 2026-12-18 `impl_tasks.csv` 只读观测（`i1-wbapi`/`i1-wbworld` 并入 main `a07f3d9`、`i3-wbsim` fixed+merged `5988ad2`、`i2-wbdata` review_conditional、`i3-wbpath`/`i4-wbsave`/`i4-wbheadless`/`i6-worldgen`/`fix-toolchain` pending review、`i1-wbelem`/`i3-wbai`/`i5-wbrender`/`i2-wbmod`/`i6-*` dispatched）；注「快照时点 2026-12-18，最新以 CSV 为准」 | V-30 |
| §1.1 L46、O-18-01/03/05 | I↔M 映射改「以 16 §1.6 为权威（M-09 T-24）」；O-18-01 改 00 R1 已落盘（v0.3-R1）；O-18-03 改 26/27 v0.1 已落盘；O-18-05 改 `[已裁决·T-24]`；§2.2 表 26/27 状态与 §2.1 第 5 行同步 | T-24；落盘事实 |
| O-18-08 | 改「M-01 已裁；13 §1.4 已落 M-01 注；仅剩 01/16/20 正文核对（R2）」 | V-30；M-01 |
| 读完必须能回答 6 | `【未找到依据】` 字面量改为「“查无依据”类戳记」，消除 audit `not_found_as_fact` | wave34b §4（audit 1E→0E） |
| D-18-08、MUST-18-08 | `R0 v0.2`→v0.3.1 | 版本统一 |

## 2. 20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md

| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头注 | 版本 v0.2；加 R2 小修；新增「文件落盘形态说明」：规划名含 `/` 被拆为嵌套目录 `20-…(数百种生物/` → `几万条规则).md`，audit 按 `blueprint.json` 字符串可读，改名去 `/` 待主进程 O-18-04 | wave34 §4；任务 |
| §2.1 标题/表/合并语义、§2.2 J、§2.4 结构体、§2.5 三样板、§2.6、§8.1/8.2/8.3、§9.3、§14.2 GAP-04 | `patch: [PatchOp]`→`overlay_ops: [OverlayOp]`（Variant/Stage 同步；路径白名单补 `art.palette_series.*`、诊断改 E-OVERLAY-APPLY）；注「`PatchOp` 专指 23 章 `wb_mod`（M-08-6）」 | V-23/X-23；M-08-6 |
| §1.3 分工、§2.2 A、§2.4 注、§2.5 三样板与差异注、§14.2 M-06 | `art: ArtRef`→`art: ArtDef`；三样板删 `sprite:`/`palette:` 字段，`art` 写全 `ArtDef(template, palette_series{body,fur,accent}, parts, scale, anims[], hit_body[])`（deer/wolf/red_dragon 按 25 §8.3 动画集）；变体换色用 `overlay_ops: [ReplaceStr(art.palette_series.fur, …)]`；物种细目（tier/rarity/canvas/anchor/anims）归 25 `species_art.ron` `SpeciesArt` 双向校验 | X-24/V-26；TYPE-59；25 §2.3 |
| §1.2 LOD2 行 | 「05 九阶段循环」→「05 八阶段循环（+ `Publish` 子步）/9 类记录生命周期」 | X-32/V-25 |
| §2.2 C 组、§2.2 注、§2.1 第 4 条、§7.5 lint | `Reproduce.mode` 统一 `None|Sexual|Asexual|Spawn`；`mode: None` 豁免 gestation/litter/density_cap 范围；`extends` 允许具体物种父但 warning、abstract 不可实例化（语义不再自相矛盾）；lint 补豁免 | N-16 |
| §2.5 三样板、§2.2 I、§2.5 差异注 | `tool_req: Some("knife")`→`Some("flint_knife")`（M-07-1；加载器对别名归一）；注战利品默认不进 `Luxury`（M-07-3，`pelt_white` 归属交 07/08 内容表） | V-28 |
| L154、L509、L1035、L1109、L1129、L1203 | 嵌套 `〔R0〕` 拆为 4 个独立 `〔R0:…〕`；删伪节号 `§3.1.1`/`§4.2` 改表行 `CRATE-03`/`STG-SUM,STG-4U,GATE-09,DEG-05`；`CONTRACTS-R0 v0.2`→v0.3.1；`../20-....fusion-notes.md`→`20-内容数据大全-生物图鉴与交互规则.fusion-notes.md`；O-20-04 改 13 已按 R0 回改（0.80=4u0.30+4p0.50；规则子预算由 O-13-10 跟踪） | N-15/N-21；13 现状 |
| §8.3 标题、§10.2 标题 | 标 `evidence-ledger.md` v1.2 **EV-P29…EV-P32**（content-schema） | V-29/N-11 |
| 规则查询性能（§4.4/§10.2/§10.5） | 复核如实（ev_index 无选择性、位集仅滤 41%、44.6 µs 折算 22–32 ms `[推断]`、0.35–0.7 ms/P99 1.5 ms 仅 `[设计估算]`）；未改 | N-19 |

## 3. 21-天气灾害与神话神力.md

| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头注、L5、L8、§7.3/§7.4、§11/§13/§14/§15、D-21-06、M-21-14 | `CONTRACTS-R0 v0.2`→v0.3.1；修订摘要加第 ⑦ 条；预算引用改 v0.3.1（2b 0.25/0.50 补入） | 任务；R0 v0.3.1 |
| §1.4 新段、§7.2 表后 | 新增 `FreqSpec` 口径：`sym`/`phase_in_step`/`budget_key`/`enabled`（`freq.ron` v3；`EVO`/`INTEGRATE` 显式 false，本章 9 个周期系统 enabled=true，phase 对齐 R0 §2.2） | R0 v0.3.1 FREQ |
| §1.5 04 行、§2.5 雷击注释 | `IgniteCause`/`ExtinguishReason` owner=04（04 §4.2 变体全集 Power/Lightning/Lava/Meteor/Ember/Dragon/Human；ExtinguishReason 6 值）；21 只引用 `IgniteCause::Lightning`、不另定义/不新增 | X-28；19 §8.4 |
| §7.1 原型实测表与注 | 核对 weather-elem 数字与源一致（dense 64k 4.956/5.987；16k 1.487/1.731；粗格 16k 0.260/0.321、64k 1.055/1.348；scattered 8.78/10.42；天气 P95 0.135 ms；灾害 0.060/0.120、20 个 0.191/0.296；确定性 0/600、哈希 `0xd90cc1b67cbb9f67`），均 `[原型实测·开发机][原型未迁移]`；EV 号改「v1.2 未含，待主进程分配 EV-P36+」；2b 不达标注「R0 变更前仍按 ENV-02、不得 64k 常态（19 O-19-01/13 O-13-13）」 | N-12；prototype-results-weather-elem |
| L902（信仰传播锚点） | `25-fantasy-map-generator reports/...:216-232` → `25-fantasy-map-generator:REPORT.md:216-232`；`01-ashfolk reports/...:301` → `01-ashfolk:REPORT.md:301-307` | audit 2E→0E |
| §7.4 存档 16C/16D | 复核与 R0 v0.3.1 `SAVE-16` 的 16C（WeatherState/WeatherCell[]/Hazards/Embers/ScheduledOp/PowerState）与 16D 一致；`SnowPack`/`GroundMods` 作为 Hazards 子字段入 16C 并含于 world_hash（未改，核对记录） | 任务；R0 SAVE-16 |

## 4. 22-宏观历史与涌现叙事.md

| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头注 | 版本 v0.2；加 R2 小修 | — |
| §1.2 `HistoryEvent` | 去 `Copy`（含 `SmallVec` 不可 Copy） | V-24 |
| §2.3 预约事件 | 不再自建 `ScheduledOp`/`ScheduledOpKind`；引用 21 owner 类型 `ScheduledOp{due_tick, category: u8, serial, payload: OpPayload}`（16C，21 D-21-15/§7.4）；`schedule_event` 薄封装；`cause_event_id`/`salt_tag` 记 CONTRACT-CHANGE（22→21 待合入）；`ScheduleCategory` 归 21/08；SCH-02/03 排序键改 `(due_tick, serial)` | X-27 |
| §1.4 表、§2.x 状态链、§3.2、§7.6、§8.6、§14、O-22-04 | `DoomStart`/`DoomEnd`→`DoomStarted`/`DoomEnded`（与 21 一致；§6.6 原本已是新名） | X-30 |
| §3.3 晋升伪代码 | 改 `importance ≥ 70 → tier = Permanent（默认；按 08 归 Important 者 Important）`，与 §5.1 分档表一致 | V-23 |
| §7.1 随机行、§7.2 第 1 步、O-22-01 | 按 R0 §2.4：`stage_seed = derive_seed(world_seed, WORLDGEN, 16, Tick(0), GEN_STAGE_SALT)`；`attempt_seed = derive_seed(stage_seed, WORLDGEN, attempt, Tick(0), GEN_HISTORY_ATTEMPT_SALT)`（固定标签）；O-22-01 标仍开（R0 v0.3.1 槽 0–15 固定/16–31 预留，`GEN_HISTORY` 未登记），`〔R0:C-02/§2.4〕`→`〔R0:C-02/SYS-0001〕` | V-25/X-34 |
| §8.4 | 补 12 现行段 14「`Fact` 分页、事件账本、编年史索引」与 14A/14B 语义一致；14C 派生区待 12 确认（O-22-03） | X-26 |
| §8.5 对齐注 | 追加 ⑤：`NarrativeCmd` 归 24 定义（M-08-4）、本章不定义/不写；`effects_enabled` 默认关（M-08-5）；`ChronicleBrief`/`NarrativeMeta` 不入 world_hash、`NarrativeNotice` 非 Fact 既有 | 任务；M-08-4/5 |
| §9.1 时间轮、O-22-02/O-22-16 | 删「13 §5 仍写 1024 桶」旧注，改「13 已改 4096（O-22-02 已关闭）」；O-22-16 标部分关闭（槽 16 并入 O-22-01） | V-26 |
| §5.3 注释、§7.5 `WorldDate`、§11.2 T-HS-14/28、L7/L659/L885、§1.3 映射 | salience 六常数和 4097 按 `clamp(0,4096)`（T-HS-14 加全权重 1.0 边界）；`WorldDate.year: u32→i32`（与 08 `ChronicleEntry.year: i32` 一致）；T-HS-28 改「常规 ≤0.10/峰值 ≤0.15 ms」；「42 份」→「42/43 份可检索材料」；补 06/22 `tags`/`actors`/`payload` 会签待定（O-06-06） | N-13/14/15/16；X-25 |
| §12 证据表 | `CONTRACTS-R0.md v0.2`→v0.3.1（补 TYPE-59、v0.3.1 M-09 勘误） | V-29 |

## 5. 24-LLM叙述层可选架构.md

| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头注、L14、§11、§13 对齐表 | 版本 v0.1→v0.2；加 R2 小修；`R0 v0.3`→v0.3.1；`CONTRACTS-R0.md v0.3.1 §1–§4` | 任务 |
| L117、L284、L814、L931、L985、L1001 | 23 节号：`§2.5`→§2.2（NarrativeCmd 占位/排序者独占）、`§2.8`→§2.7（SharedNarrative）、`§5.1`→§5.2（H18）、`§2.6`→§2.2 | X-31 |
| §14 开放项 1/2 | 项 1：删「22 §8.4 写 D9」旧判断，改「22 §8.4 已按 12 D-12-10 写 D11（R2 核对）」；项 2：23 节号改 §2.2/§2.7/§5.2；项 8 保持 `[已裁决 2026-12-18（M-08-5）]` | V-30；22 现状 |
| 复核（已齐，未改） | `StateHash` 每 50 tick ≠ `world_hash`（M-08-2、`HashCadence` 低频、1024² 23.2/2048² 93.7 ms、禁 50 tick 全图）；`FreqSpec` `sym/enabled`（`NARRATIVE` 事件驱动不生成周期条目）；`effects_enabled=false` 默认关（M-08-5）；段 21/22 与 R0 v0.3.1 §3.4 一致（侧车未登记待 R2/O-24-03）；D11 引用（`replay_llm_recorded`） | 任务；M-08-2/4/5 |

## 6. 25-美术素材规格与像素动画管线.md

| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头注 | 版本 v0.2；加 R2 小修；L12 `CONTRACTS-R0 v0.2`→v0.3.1 | 任务 |
| §9.4 标题/表/映射、§1.2 #2、§2.1/§2.2、§4.2、§6.5、§7.5、§9.2/§9.3、§10.4、§12 D-25-01/12、§14 Q-25-05/09/10/13、§11 ART 计划行 | 美术阶段 `M0–M6`→`ART-P0…ART-P6`（含所有“M5 评估/M1 前/M2 后/M4 计划/M6 之后”引用）；加编号口径注（16 章 M0–M9 唯一，grep 白名单仅 25/10 的 ART-P*） | X-26 |
| §5.2 表 | `StateMachineDef`→`StateTableDef`（05 §6.2） | X-34 |
| §2.3 差异注、§14 Q-25-04 | 20 已对齐：`CreatureDef.art: ArtDef`（同 6 字段）+ 三样板删 `sprite`/`palette`，`species_art.ron` `SpeciesArt` 双向校验，`tier`/`size_cells` 归 `SpeciesArt`；`overlay_ops` 归 20、25 不定义（M-08-6） | 任务；20 R2 对齐稿 |
| §7.1 表/Lospec 注、§11 证据表 | 新增 `CC-BY 3.0-only` 默认盘外行（anti-DRM、Q-APK-01）；Lospec 非 CC0 → 世界盘 P01–P64 自建；Fusion Pixel 12/24、白名单 CC0/OGA-BY 3.0+/CC-BY 4.0 与 `ART_CONTENT_PIPELINE_PLAN`/`APK` 一致 | 任务；APK；TOOLCHAIN_DECISIONS |
| §10.3 测试现状、§11 证据表、§13.4 | 删「未入 prototype-results/EV-P」旧句；标 `evidence-ledger.md` v1.2 **EV-P17…P24**（render-demo）、**EV-P29…P32**（content-schema）、**EV-P25…P28**（script-bench）、**EV-P33…P35**（pixelfx），均 `[原型未迁移]`；新增 content-schema/script-bench/APK 三行证据；锚点 0→26（全部校验通过） | V-29/N-22 |
| §9.3 / Q-25-01 / Q-25-14 | 复核 low16/medium64/high128 MiB、high 主图集 `atlas_entities` 4096²、其余 ≤2048²（Q-25-01 已关）；Q-25-14 标已关闭（11 已改 `assets/art/atlas/` 与 `assets/art/atlas/art.lock.json`） | M-03/M-08-7；11 现状 |

## 7. 跨章照会 / 遗留（不在本批写权限）

1. **20/19 文件嵌套名（O-18-04）**：仍在盘上为嵌套目录；本章 20 已加说明；是否改名去 `/`（并同步 `blueprint.json`/17/00/26/27）待主进程裁决。
2. **08 未合入 22 的 `ChronicleEntry` 4 字段与 `ChronKind` 追加**（O-22-04 仍开）；`Story Sifting 预留` 措辞仍在 08 §9.3；21 的 `IgniteCause`/`ExtinguishReason` 枚举定义在 04 §4.2/§4.4 仍以裸变体名出现（04 R2 owner 落枚举）。
3. **12 章段 14** 未列 14A/14B/14C 名；14C 派生区待 12 确认（O-22-03）；R0 `SAVE-14` 仍只写「`Fact` 分页、事件账本、编年史索引」。
4. **R0 槽 16 `GEN_HISTORY`** 未登记（O-22-01 仍开；R0 v0.3.1 §2.4 16–31 预留）；本章按 R0 公式+attempt 显式派生式暂用。
5. **`IMPLEMENTATION_PHASE_PLAN.md` §一/§五与 `COLLAB_WORKFLOW.md` §一/§二/§五仍指 `new-worldbox-blue` 的 game 分支（X-31）**；`game/Cargo.toml repository` 同；18 已按 `new-worldbox-game` 写，待主进程改流程文件。
6. **`R1_CHAPTER_BRIEFS`/`16` 的 `M-*` 里程碑与 `ART-P*` grep 白名单**：25 已改 ART-P*；10 章仍用 M0–M6（10 owner）；16 MUST-16-01 白名单待 16 owner/主进程确认。
7. **`24` 侧车（`briefs`/`meta`）** 与 `NarrativeCmd` 新类型入 02 登记簿仍待 R0 owner/主进程（O-24-03）。
8. **`pelt_white` 战利品 `Luxury` 槽冲突**（M-07-3）交 07/08 内容表 owner；20 只加注。
9. **未做**：未改 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`workspace/state/`、`INBOX.md`；未访问 `repos/`；未做 git 操作。

## 8. 自检

- 逐章 audit：18 **0E/2W**、20 **0E/4W**、21 **0E/4W**、22 **0E/1W**、24 **0E/1W**、25 **0E/2W**；无新增 error；6 章锚点全部有效（20 72/0、21 129/0、22 5/0、24 90/0、25 26/0）。
- grep 残留：20 无 `PatchOp` 字段定义/`ArtRef`/`sprite:`/`palette:`/`knife`；21 无 `R0 v0.2`；22 无 `DoomStart`/`DoomEnd`（新名）、无自建 `ScheduledOp` 结构体；24 无 `23 §2.5/§2.8/§5.1` 错节号；25 无美术阶段 `M0–M6` 裸引用（仅编号口径注与种子稿历史说明）。
- 已追加 6 份 `r1-changes/CH-NN.md` 节；未改任何非任务章文件。
