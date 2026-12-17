# fix-r2-d 修订日志：R2 D 组（内容 / 美术 / 音频 / 可测试性 / 游戏性）

> 任务：`fix-r2-d`｜日期：2026-12-18｜工作根：`E:\新worldbox项目调查\参考项目`
> 依据（只读输入）：`synthesis/qa/r2-group-d-content-art-audio.md`（+ `-SUMMARY.md`；P0=0 本组新增，共享 P0 `D-A01`=C-04 由 `fix-r2-c` 负责不重复；P1×13、P2×14）、`CONTRACTS-R0.md` v0.3.2（含 v0.4 候选增量）、`SHARED_CONTEXT.md` §15、`AUDIO_PLAN.md`、`CONTENT_*`、11/14/16/20/25/26/27/29 章、`GAME_DEV_REQUIREMENTS.md`（对照）、`R2_ISSUES_REGISTRY.md/.json`。
> 性质：**精确字符串替换 / 受控小节追加**，不整章重写；未改 `repos/`、原始草案、`.agents/notes/`、`workspace/state/*`；不 push。
> 并发说明：编辑期间 `fix-r2-a`、`fix-r2-c`、`fix-r2-e`、`fix-r2-residuals`、`apply-ideas-verdicts-*`、`backfill-ext-civ-evolution` 等并行改 02/04/08/10/11/13/14/16/17/20/21/25/26/27 等章；每次编辑前重读目标行，他人已改/改得不同者以最新内容核对后精确合入（见 §4）。

## 0. 结果总览

| 维度 | 总数 | FIXED | CLOSED（已同步） | SKIPPED |
|---|---:|---:|---:|---:|
| P1（D-C01/C02/C03/C06；D-A03/A04；D-U01/U02/U03；D-T01/T02/T03/T04） | 13 | 13 | 0 | 0 |
| P2（D-C04/C05/C07/C08/C09；D-A02/A05/A06/A07；D-U04/U05；D-T05/T06/T07） | 14 | 14 | 0 | 0 |
| **合计（唯一）** | **27** | **27** | **0** | **0** |

- 共享 P0 `D-A01`（= C-04 的 10 §3.4 52 B）：已由 `fix-r2-c` 修（10 §3.4 已换 48 B `WbInstance`），本任务核对通过、**不重复计入**。
- 改动文件：章 15 份（00/02/04/08/10/11/14/16/17/20/21/25/26/27 + 03? 否；实际 00/02/04/08/10/11/14/16/17/20/21/25/26/27 = 14 章）＋ `AUDIO_PLAN.md`、`CONTENT_BESTIARY_EXPANDED.md`、`CONTENT_WORLD_LORE.md`、`CONTENT_BUILDINGS_ITEMS_TECH.md`、`26-*.fusion-notes.md`、`R2_ISSUES_REGISTRY.md/.json`、本日志。
- 文档校验：见 §6（`audit_reports.mjs` / `audit_blueprint.mjs --doc NN`）。

## 1. P1×13 闭合

| # | 文件:行（改后） | 改动摘要 | 状态 |
|---|---|---|---|
| D-C01 | `20-内容数据大全-生物图鉴与交互规则.md`:744（§6.5「扩展 id 登记」）；`21-天气灾害与神话神力.md`:131 | 20 登记 `dragonkin`（K 类扩展物种、与 06 Person 边界）+ `colossus`（H 类扩展神话、21 §3.5 地震唤醒），均不入 201；21:131 改「已登记」并删「R1 进行中」；`CONTENT_WORLD_LORE.md` O-LORE-04 关闭 | **FIXED** |
| D-C02 | `20`…:751（§6.5「种族 ↔ 物种映射表」）；`CONTENT_WORLD_LORE.md` §3 头注 / §3.12 / O-LORE-04 | 12 LORE 种族 ↔ 20 K 类 12 物种 + `human` 3 文化 + `dragonkin` 扩展逐行映射；`dark_elf/halfling/ratfolk/minotaur` 收口（201 保留；LORE variant 为 06 呈现）；LORE §3 与 20 §6.2/§6.5 互引 | **FIXED** |
| D-C03 | `04-气候与生态.md` §1.3 表行 / §9 批次注 / §10.3 样例；`20` §7.3 | 04 §1.3 补 `_lineage.ron` 权威 + 双向校验（M-04 Q-20-3 / INV-C06 / CN-L2-05）；04 样例 `template:pack_predator` → `template:canid_base`（`evolve_from: [("template:canid_base", 300)]` 与 20 §7.3 一致）；20 §7.3 补 04 侧同步注 | **FIXED** |
| D-C06 | `08-文明经济与政权.md`:1023–1046（§9.3）；`22` O-22-04；`27` T228 | `ChronKind` 扩展（DoomOmen… 30+ 变体对齐 22 §3.2，去重不重复定义）；`ChronicleEntry` 增 `calendar: CalendarId`、`faith: Option<FaithId>`、`deity: Option<DeityId>`、`era: u8`；写 `world_hash` 覆盖说明（结构字段入、text_key/LLM 文本不入）；Story Sifting 改引 22 §6；22 O-22-04 / 27 T228 更新 | **FIXED** |
| D-A03 | `25-美术素材规格与像素动画管线.md`:236–252（§2.3）、§2.2、§8.1、§8.3；`20`:266/310/353/358 | 25 增统一 Rust 类型 `PartRef{slot,id,offset}` / `ArtDef{template,palette_series,parts:Vec<PartRef>,scale,anims,hit_body:Vec<HitRect>}` / `HitRect{cx_q,cy_q,w_q,h_q}`（1/16 格）；§2.2/§8.1 模板白名单 = 9 基础 + 4 神话/神祇（`mythic_dragon/mythic_aquatic/mythic_bird/mythic_divine`）；`species_art.ron` 样例 `parts` 改 `["wolf_tail"]`（部件 id）、`palette_ramps` 才放 ramp；20 三份样板 `parts` 改 `[(slot,id,offset)]`、`hit_body` 改 `HitRect`（狼 11×8、龙 38×19）、`mythic_dragon` 入白名单；Q-25-04 关闭 | **FIXED** |
| D-A04 | `25` §13.4（L1150）；`26` §1.6/§4.2/§5；`16`:333；`14` §1.4/§12；`10`/`13`/`11` 已由 C 组回填核对 | 25 §13.4 引 EV-P74–P78（B5 0.188 / B8 0.281/2.027 / B11 0.009/+0.119 / B16 0.426 / B10 1.2141%、WARP 6.9513% / U24 ≤0.12）与 EV-P71–P73（4,060 帧 471 ms、2048² 47.5%、1024² 3 页 12 MiB）；26 §4.2 增 artqa-pipeline、render-ext 量级行（`[原型未迁移]`）；16 M9 删「results 为空」改已出数+集显 `[未能验证]`；14 改 ledger v1.3 | **FIXED**（shared C 同源） |
| D-U01 | `synthesis/blueprint/AUDIO_PLAN.md`（v1.1）§1.3/§1.6/§6.1/§6.2/§7.1 | 吸收 AA-01（Sonniss #GameAudioGDC 等条件白名单：EULA v2.0 禁再分发/禁 AI 训练、逐包审批）、AA-02（CC-BY 3.0-only 显式不入白名单）、AA-04（kira 0.12.6/cpal 0.18.2、`settings_loader` 字段 `file`→`asset`）、AA-05（kira 0.12.6 无 opus → OGG 一律 Vorbis；AUD-T03 增 `codec_name == "vorbis"`）、AA-09（BBC/FreePD/Pixabay/Purple Planet/Musopen/Abstraction 灰黑名单）；Q-AA-01/03/04 保留待主进程个别确认 | **FIXED** |
| D-U02 | `10`:348；`11`:715；`25` §15（新音频附录）；`26` §2.1/§2.2/§3.4/§14 O-26-16；`14` §1.3（L74） | 10 音频段扩为指向 AUDIO_PLAN v1.1/25 §15 的完整指引；11 §7.3 增 UI 音效/总线/字幕/AUD-T15 接口段；25 新增 §15 音频素材规格附录（规格/目录/许可/AUD-T/归属/工具）；26 与 14 登记 `AUD-T01…AUD-T24`（全 `[未运行]`，注明数据层已测项 ≠ 整机通过）；27 O-27-08 关闭（24 项非 38 项） | **FIXED** |
| D-U03 | `27`:1271–1272（§6 LN/AA 行）；`17` §2.4/§3.3；`00` §3.2/§13 | 27 LN/AA 行拆为 LN（`ext-research-llm-narrative-local.md` LN-01…22，24/17）与 AA（`ext-research-audio-assets.md` AA-01…24，随 AUDIO_PLAN/25 §15 吸收）；汇总 20→21 行；17 索引补 audio-assets/llm-narrative-local/multiscale-world-zoom/bevy-ui-stack 与 prototype 新项；00 §3.2 补 ONB/AUDIO_PLAN/ext 索引 | **FIXED** |
| D-T01 | `11`:709–715（§7.3）与 §5.4.2（L533）；`16`:337/343（M9）；`26`:17/74/118/129/140-147/262-266；`14` §1.3/§10.4（L736） | 11 §7.3 增 `P`/`I`/`T`/`F2`（29 动作 30 键位，ONB-K01…K04）；§5.4.2 增 `icon_power_cancel_hazard`（E 组第 10 项）并统一计数（52 绘制项 vs ONB 51 tooltip+1 nuclear）；16 M9 增「首小时/教学与帮助」交付与「首小时/教学验收（FHE→M9 挂点）」；26 §1.1 增 `wb_app --play onboarding_full.ron`、§1.4 增 `onboarding_full` 场景、§2.1/§2.2/§3.4 登记 `ONB-T01…T22`；14 §1.3/§10.4 同步 | **FIXED** |
| D-T02 | `14` §1.3（L52–75）、§14.4（L942）、§9.1 | §1.3 命名空间表补 `ONB-T01…22`、`AUD-T01…24`、`ART-T01…T27` + `artqa Q1–Q17`、`T-14-SHOT-01…07`；确认 `P-01…27`/`DA-01…28`/`CN-01…14`/`AR-01…23`/`T-MILE-01…09` 与 26 一致；§9.1 `GAP-15 → CN-01…CN-14`；§14.4 族表同步 | **FIXED** |
| D-T03 | `26` §1.6/§4.2/§11/§13.1/§13.3/§14；`14` §1.4（L85）/§11.2/§12/§15 O-14-09；`00` §13（L582）；`17` §2.4/§3.3；`27` §7.1/§7.2 | ledger v1.2→v1.3（EV-P01…P87，13 原型 52 行），`EV-P88+` 预留整机复测；26 §4.2 增 EV-P71–78 量级行；删「12 批未登记/预留 EV-P36+」旧口径（保留历史早期修订记录）；26 O-26-07/27 O-26-07 显示已关闭 | **FIXED**（shared C 同源） |
| D-T04 | `14` §7.2（L548–552）、§14.4；`26` §5（L321） | 14 §7.2 单句容差替换为分档：同机零差异；同 GPU 跨后端/驱动族 scene+lighting ≤2/0.5%/MAD≤2/maxΔE≤4，含 FX 帧 ≤4/2%/MAD≤1/maxΔE≤8（或 FX pass 排除）；`(gpu_name,backend,driver_version)` 三维目录键；WARP/软件渲染单列；ΔE76 诊断；`T-14-SHOT-01…07` 登记 14 §1.3/§14.4 与 26 §2.2；26 §5 同步分档 | **FIXED** |

## 2. P2×14 闭合（14/14）

| # | 文件:行（改后） | 改动摘要 | 状态 |
|---|---|---|---|
| D-C04 | `20`:839（§7.3 头注）；`CONTENT_BESTIARY_EXPANDED.md` §0.1 | 「9 条谱系」→「11 个 `template:*` 根（按注释分 9 组）、78 节点=11 模板+67 物种、66 边；`bear`/`whale` 为无父物种根；其余 134 个 201 物种顶端」；BEST §0.1 同步 | **FIXED** |
| D-C05 | `CONTENT_BESTIARY_EXPANDED.md` §0.1/§4.3/§5.1/§12 | 新增 41→45；Derived 36+Handwritten 60 → 9+87（各处含展开公式与 §12 对照）；§5.1 物种数改 badlands 61/forest 60/mountain 54/swamp 49/grassland 48、最稀 stream 8/ice 9；20 O-20-10 关闭 | **FIXED** |
| D-C07 | `CONTENT_WORLD_LORE.md` §6.3 | 标题「十一套语言风格」→「十二套语言风格」 | **FIXED** |
| D-C08 | `04-气候与生态.md` §9；`20` O-20-08 | 04 批次注补 12 条 `batch1_legacy` + 3 别名 + `migration.ron` +「201 正式清单见 20 §6.1」；顶层 CreatureDef「≈150」口径改 201；20 O-20-08 关闭 | **FIXED** |
| D-C09 | `CONTENT_BUILDINGS_ITEMS_TECH.md` 文末 | learn_tick 频率（M-07-2=40 tick）、Potion（M-07-1 不含）改为「已关闭」并引 08/27；其余待确认项保留 | **FIXED** |
| D-A02 | `25`:691（§6.6 Q17）、§5.10/§13.4；`26` §2.1/§2.2/§3.4 | 25 §6.6 增 `Q17 manifest↔files/动画帧数`（原型新增硬门，注明 ART-T18 三向仍为注册表门）；25/26 `Q1–Q16`→`Q1–Q17`；25 §13.4 引 EV-P71–73 | **FIXED** |
| D-A05 | `25` §8.2（L807）/§8.3/§9.2/§14 Q-25-06（L1176） | Q-25-06 关闭（主进程已裁首版 6 神话 + 4 神使，其余 M4/C3）；「4 神祇/8 神祇」→「4 神使/8 神使」；§9.2 注首版 10 只 / 全量 22 两档工时 | **FIXED** |
| D-A06 | `11` §5.4 表（L506）、§5.4.2（L533–545）、§12 M-11-07/M-11-12、§13 开问 #3 | 神力图标计数统一：52 绘制项 = 41 必装 + E 组 8 绘制（6 信仰/神话 + combo + cancel_hazard）+ undo + cursor + nuclear；时控复用 `icon_speed_*`；与 ONB 51 tooltip（41+E 10）+ nuclear 对账；`cancel_hazard` 入册；M-11-12 键位补 `P/I/T/F2` | **FIXED** |
| D-A07 | `25` 全文、`26` §2.1/§2.2/§3.4、`14` §1.3 | `ART-T01…T26`→`ART-T01…T27`；26 族表/AR 行/25 行与 14 命名空间含 `ART-T27 overview_symbol_contract` | **FIXED** |
| D-U04 | `27` §14 O-27-08 | 「38 项 AUD-T」→「24 项 `AUD-T01…AUD-T24`」并关闭 O-27-08 | **FIXED** |
| D-U05 | `AUDIO_PLAN.md` §0.3/§7.1；`02`:84（CRATE-13）；`10`:348；`26` §2.2 AUD 行 | 归属统一为数据层 `wb_render::audio`（`game/crates/wb_render/src/audio/`，i6-audio 已落盘）+ 真后端 `wb_app::audio::KiraBackend`；注明数据层已测项 T06/T07/T09/T16/T22 ≠ 整机通过，真后端/资产/基准待测 | **FIXED** |
| D-T05 | `26` §1.6/§2.2/§4.2/§14 O-26-16；`27` §7.2/§8.2 O-26-07；`26-*.fusion-notes.md` §3.3 | 统一 13 原型清单（含 multiscale-pyramid EV-P85–P87、render-ext EV-P74–78），删「12 批未登记」；26 FN §3.3 改已登记表（13 原型 52 行量级） | **FIXED** |
| D-T06 | `26`:285（§4.1 PF-07） | `--rules 1000|5000|20000` → `1000|5000|10000|20000`（10k=C2 基准抽检档，20k=终验达标线；引 13 §8.1 O-13-10） | **FIXED** |
| D-T07 | `14` §1.4/§12/§15；`17` §2.4/§3.3（L199–210/269–270/710/712）；`00`:209/210/582 | 14 改 ledger v1.3 + 18 原型节；17 原型索引/来源表改 EV-P01…P87、补 render-ext/artqa/ecosystem/multiscale 与 ext-research 新稿、CONTRACTS v0.3.1 / PB v1.2 / ledger v1.3；00 同步 | **FIXED** |

## 3. 登记验收条目汇总（任务③）

| 族 | 条目数 | 定义 owner | 登记位置 | 现状 |
|---|---:|---|---|---|
| `ONB-T01…ONB-T22` | 22 | `CONTENT_ONBOARDING_TUTORIAL.md` §9（不改号） | 14 §1.3（L74）、26 §2.1（族表）/§2.2（摘要行）/§3.4/§1.4/§1.1、16 M9 卡、26 FN §2.25 | 全部 `[未运行]` |
| `AUD-T01…AUD-T24` | 24 | `AUDIO_PLAN.md` §7.1（不改号） | 14 §1.3（L75）、26 §2.1/§2.2/§3.4、26 FN §2.26、25 §15、11 §7.3 接口段 | 全部 `[未运行]`（数据层 T06/T07/T09/T16/T22 已测 ≠ 整机通过） |
| `ART-T27` | 1（I-04 回填） | 25 §2.4 | 25/26/14 已含 | `[未运行]` |
| `T-14-SHOT-01…T-14-SHOT-07` | 7 | 14 §7.2/附录 | 14 §1.3、14 §14.4、26 §2.2 | `[未运行]` |
| `Q1–Q17`（artqa） | 17（原型） | 25 §6.6 | 25 §6.6/§5.10/§13.4、26 §2.1/§3.4、14 §1.3 | 原型 Q1–Q17；生产 `tools/artqa` `[未运行]` |

> 编号冲突核对：现有 `T-*` 族最大编号——14 元测试 `T-14-31`、21 `T-PW-14`/`T-MY-14`/`T-HZ-20`、22 `T-HS-40`、09 `P-27`、06 `T30`（`T31` 保留）；ONB/AUD/ART-T27/T-14-SHOT 均按各自前缀独立族，无重号。

## 4. 并发与跳过记录

- 已由并行修订先落、本任务仅核对/补充：10 §3.4（48 B `WbInstance`，C-04）、10 §9.4/13 §7/11:1201（EV-P74–78/EV-P76，C-05/C-06/C-14）、26 §1.1/§2.1 部分（fix-r2-a 契约/接口）、27 §7.2（EV-P 清单）、北 14 §1.3 部分族（fix-r2-residuals）。均按最新盘上文本核对后合入，无冲突跳过项（SKIPPED=0）。
- 观察到 16/20/25/26/27 在编辑期间被并发修改（磁盘时间 21:42–21:49），所有编辑均用重读后的精确匹配/受控追加；未做整章重写。

## 5. 跨组去重

- `D-A01`（10 §3.4 52 B）= C-04（`fix-r2-c` 已修，不重复）。
- `D-A04`/`D-T03` 与 C 组同源（EV-P 回填/台账 v1.3）：本任务补 25/26/16/14/00/17/27 侧，与 `fix-r2-c` 的 10/13/11 侧互补。
- `D-U03` 的 17/00 索引缺口与 F 组同源：本任务补 audio-assets/llm-narrative-local/multiscale/bevy-ui-stack/ONB 索引。

## 6. 文档校验

- 运行：`node workspace/scripts/audit_reports.mjs`；`node workspace/scripts/audit_blueprint.mjs --doc NN`（改动章 00/02/04/08/10/11/14/16/17/20/21/25/26/27）；结果见回执（error=0，无新增断链/锚点失效；与改前基线一致）。
- 说明：`audit_reports.mjs` 为只读审计；本任务未改 `CONTRACTS-R0.md`、`evidence-ledger.md`、`PERF_BUDGET.md`。

## 7. 未闭合/遗留

- 无未闭合 D 组条目。遗留为外部依赖而非条目缺口：① `wb_render::audio` 真后端/资产管线与 `AUD-T02–T05/T11–T14/T17–T21/T23/T24` 待实现/实测（不写通过）；② `ONB-T01…T22` 全 `[未运行]` 待 M9/I6 实现；③ `artqa` Q17 只由原型提供，生产 `tools/artqa` 待迁移；④ 真实 CJK 字体图集/R3 截图跨驱动族采样待验证；⑤ Q-AA-01/03/04 个别由主进程在 R4 前确认。
