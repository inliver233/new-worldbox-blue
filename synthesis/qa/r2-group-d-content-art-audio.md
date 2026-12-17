# R2 全量审校 · D 组：内容 / 美术 / 音频 / 可测试性 / 游戏性（r2-group-d-content-art-audio）

> 审校角色：R2 全量审校 **D 组**子进程（只读 + 报告；未改任何章节正文 / 内容底稿 / 契约 / 分册 / 实现代码）。
> 范围：R1 全部 29 章 `00–27`（19/20 已在审校期间由嵌套路径平铺为 `19-元素与网格物理.md`、`20-内容数据大全-生物图鉴与交互规则.md`）+ `CONTENT_BESTIARY_EXPANDED.md` / `CONTENT_WORLD_LORE.md` / `CONTENT_BUILDINGS_ITEMS_TECH.md` / `CONTENT_ONBOARDING_TUTORIAL.md` / `AUDIO_PLAN.md` / `ART_CONTENT_PIPELINE_PLAN.md` / `ext-research-{art-asset-sources,audio-assets,ai-pixel-art-2d-presentation,pixelfx}.md` + `prototype/artqa-pipeline`、`prototype/render-demo(+ext)` + `prototype/audio` 落盘（`game/crates/wb_render/src/audio/`）。
> 基线：`CONTRACTS-R0.md` v0.3.1、`SHARED_CONTEXT.md` §9–§15（M-01…M-14）、`evidence-ledger.md` **v1.3**（20:59，EV-P01…P87）、`PERF_BUDGET.md` v1.2、`r2-group-a-contracts.md` / `r2-group-c-perf.md` / `r2-group-f-links-index.md`（跨组去重）、`ext-research-audio-assets.md`（AA-01…AA-24）。
> **快照**：2026-12-17 **21:10**（盘上章节处于并发修订：10/11/13/14/25/26/22/21/00/27 于 20:39–21:06 被更新；19/20 已平铺改名；`game` 在 21:20 合入 `i6-audio`（`5bc164b`），`wb_render::audio` 已落盘）。行号以 21:10 盘上版为准；审计复跑（21:05）`audit_blueprint.mjs --doc NN` 28 章全 **0 error**、警告合计 **249**（00=23、01=3、02=14、03=14、04=16、05=7、06=5、07=1、08=6、09=3、10=6、11=2、12=7、13=18、14=6、15=34、16=6、17=10、18=2、19=12、20=4、21=4、22=1、23=2、24=1、25=2、26=7、27=33）。
> 严重度口径（同 A 组）：**P0** = 契约/事实/算术硬错（会被直接照抄进实现或验收）；**P1** = 重要不一致/缺口（影响 R2 出口或 I2–I6）；**P2** = 表述/格式/滞后项。与 A/C/F 组同源的问题标 `shared`，不重复计入本组严重度。

---

## §0 统计与结论

### 0.1 问题计数

| 严重度 | 数量 | 编号 |
|---|---:|---|
| **P0（本组新增）** | **0** | —（1 项与 C 组同源：`D-A01` = C-04 的 10 §3.4 52 B 结构体，**不重复计**） |
| **P1** | **13** | D-C01、D-C02、D-C03、D-C06；D-A03、D-A04†；D-U01、D-U02、D-U03；D-T01、D-T02、D-T03†、D-T04 |
| **P2** | **14** | D-C04、D-C05、D-C07、D-C08、D-C09；D-A02、D-A05、D-A06、D-A07；D-U04、D-U05；D-T05、D-T06、D-T07 |
| 合计（唯一） | **27** | + 1 项 shared P0（D-A01） |

> † `D-A04` 与 C 组 C-05/C-06/C-14/C-20 同源（渲染实测未回填）、`D-T03` 与 C 组「EV-P36–87 已登记但章内 ~93 处占位」同源、`D-U03` 的索引缺口部分与 F 组同源；已标 `shared`，主进程合并计数时可按 §5 去重。

### 0.2 最严重 3 条

1. **D-T01（P1）ONB/FHE 未接入 11/14/16/26** — `CONTENT_ONBOARDING_TUTORIAL.md`（12 步教学 `ONB-01…12`、51+1 tooltip、50 帮助、29 键位、22 条 `ONB-T01…T22`、首小时 FHE）在 29 章中 **0 处引用**（`ONB/FHE/onboarding` 在 11/14/16/26/25 命中均为 0）；11 §7.3 键盘表仍缺 `P/I/T/F2`（ONB 新增 4 动作）、11 §5.4.2 扩展图标缺 `icon_power_cancel_hazard`（21 §4.2 E 组 10 项含 `cancel_hazard`，ONB 5.6 写明"建议新增"）；26 §2.1/§6 未登记 `ONB-T01…T22`；14 §1.3 命名空间无 ONB 族；16 M9 卡验收项无"首小时/教学"。ONB 单方面映射到 M9/V0b/V1，但 owner 章无回链 → 「可玩闭环 FHE→M9」缺可验收挂点。
2. **D-U02（P1）音频方案未进正文 + 未吸收 ext-audio** — `AUDIO_PLAN.md` v1.0 在 11/14/25/26 中 **0 处 `AUDIO/AUD-T/AU-xx` 引用**（10:334 仅一行"音频（简述）"）；27:1247 自认"未进 R1 1–26 正文"，27:1554 `O-27-08` 仍 `[待裁决]`；`AUD-T01…T24` 未登记 26/14。同时 AUDIO_PLAN.md（19:5x）**未吸收** `ext-research-audio-assets.md`（20:10 INBOX）的 AA-01（Sonniss 条件白名单）/AA-02（CC-BY 3.0-only 显式排除）/AA-04（`settings_loader` RON `file`→`asset`）/AA-05（kira 0.12.6 无 Opus → OGG 仅 Vorbis，AUD-T03 断言）。（`wb_render::audio` 数据层已于 21:20 落盘，实核与 AUDIO_PLAN 数值一致，见 D-U05。）
3. **D-A03（P1）`ArtDef` 20↔25 仍未真正对齐** — 25:232 称"20 章 R2 早期小修已统一：`CreatureDef.art: ArtDef`（同 `{template, palette_series, parts, scale, anims, hit_body}`）"，但 20 三份样板（20:264/308/351）的 `parts` 是字符串表 `["antler:male"]` / `["wing_l","wing_r","tail"]`，25 §2.3/§8.1 的 `Art`/`SpeciesArt` 约定 `parts: [(slot, id, offset)]`（12 槽白名单）；20:351 用 `template: "mythic_dragon"`，不在 25 §2.2/§8.1 的 **9 类体型模板**闭集内（25 全文 0 次 `mythic_dragon`）；25:241 `species_art.ron` 样例 `parts: ["fur_wolf","eye_amber"]` 填的是 ramp 名而非 `parts.ron` 部件 id；`hit_body` 20 注"格×10 整数"、25 `SpeciesArt` 为 1/16 格定点 `HitRect(cx_q…)`。`〔R0:C-03/TYPE-59〕` 伪引用为 A 组 `A2-01`（P0，同源，本组不重复）。

### 0.3 总评与 PASS 清单

- **规模口径（M-01）PASS**：`C0/C1/C2 = 40/150/300+`、门槛 `40→≥120→300–500`、规则 `20k–50k`（C2 基准 ≥10k、终验 20k）在 01:127/175–176/277/340–341、13:67–73/602–603/953、16:39/339–351、20:18–26/947、26:211/331、27:297/565/974、00:54/137 逐字一致。
- **内容数据计数 PASS**（脚本复算）：`CONTENT_BESTIARY_EXPANDED` 189 行、12 类 A–L = 50/9/22/25/8/9/8/15/10/9/12/12、LOD 15/37/108/29、189 id 唯一；`rules.sample.ron` 96 条 = 9 `Derived` + 87 `Handwritten`（`tpl_contagion 3 / tpl_graze 2 / tpl_predation 2 / tpl_fear 1 / tpl_scavenge 1`）、R-01…R-96 无缺号、22 类合计 96；`_lineage.ron` 66 边 / 78 节点（11 `template:*` + 67 物种）/ 同父出边权重和 max 850 ≤ 1000 / 无重复边；`CONTENT_WORLD_LORE`：7 时代、18 时代事件、12 种族、12 信仰、14 神祇、24 神话生物（14 tier3 + 8 tier4 + treant 2/3 + colossus 扩展；✅ 10 = 6 神话 + 4 神使，与 21:914、LORE §4.4 完全一致）、5 末日、27 编年史模板、12 故事模式、12 套 NameBase、41 项 PowerOp（编号 1–41）+ E 组 10；`CONTENT_BUILDINGS_ITEMS_TECH`：物品 244 主表 + 27 战利品 = 271（21 类目）、建筑 105（11 类目）、配方 87（7 组）、科技 55（7/9/8/10/8/7/6）、职业 52、T0 价表 24 商品；`data/*.ron` 样例 62 生物 / 96 规则 / 71 条（16+12+12+12+12+7）/ lore 124 条（有意的精简子集，文件头已声明）/ onboarding 12+52+50+29+20+12。
- **ONB 计数 PASS**：12 步 / 52 tooltip（51 = 41 必装 + E 组 10，`nuclear` 另列）/ 50 帮助 / 29 键位 / 8 帮助节 / 12 RefuseReason（与 R0 `C-03/TYPE-07` 12 变体逐字一致）/ 20 toast / 12 NarrativeLog 模板；ONB 51 个神力 id 与 21 §4.2 的 51 行**逐一相等**（仅多 `nuclear`）；11 §5.4.1 的 41 个 icon id 与 21 A–D 41 项归一后逐一相等。
- **16 Good 无 Potion PASS**：08:261–270（`GoodId` 16 个，注释"不含 Potion（ext 槽）"、扩展槽上限 24）、00:441、27:571（M-07-1）、CONTENT_BUILDINGS §6.3 第 17 行 `ext Potion` 一致。
- **`learn_tick` 40 PASS**：08:424/434–446（`learn_cycle` 每 40 tick 由阶段 7 `ECONOMY` 调用，注释 M-07-2）、08:1276/1299、27:571；全 28 章 `learn_tick` 仅剩 27 的 M-07 记录一处，无逐 tick 残留。
- **美术规格 PASS**（详见 §2）：16 px/格、640×360（480×270 回退）、64 色唯一 P60=`#ff3b30`、10 fps/100 ms、T0–T3（≤40/≤80/180/余量）、Mythic 主体 ≤64×48（神祇 64×64）、dual-grid 581 = 26×16 + 141 + 24、纹理预算 low ≤16 / medium ≤64 / high ≤128 MiB（high 仅 `atlas_entities` 4096²、其余 ≤2048²）、自动法线为默认（AP-01）、AI ≤30% + T0 关键轮廓 0%、许可白名单 CC0/OGA-BY 3.0+/CC-BY 4.0/OFL（CC-BY 3.0-only 盘外、CC-BY-SA/GPL 主线禁、NC/商业素材禁、Zpix 商用 USD 1000 不采用、Lospec 无统一许可字段、Fusion Pixel 12/24 px）——在 10/11/25/13/26/17 中一致。
- **render-demo(+ext) 原型数字核对 PASS**：`prototype/render-demo/results/render-ext-summary.md` 与台账 v1.3 EV-P74–P78 一致——B5 48 B `WbInstance` 20k GPU 合计 P95 **0.188 ms**（`size_of==48` 断言）；B8 640×360 20k 全场景串行 **1.494 / 2.027 ms**、GPU 0.281 ms；B9 500 标签 UI 构建+提交 **0.426 ms**（GPU 0.025 ms，字体图集 1 页 0.188 MiB）；B11 光照 pass 0.009 ms / 含 MRT 增量 **+0.119 ms**；B12 天气 0.009–0.010 ms；U24 缩放 0.25×–8× RT GPU 合计 **≤0.118 ms（≤0.12）**、锚点吸附漂移 1.070 虚拟像素；B10 同 GPU 同后端 0 差异、Vulkan vs DX12 含 FX 1.2141% 超阈值（FAIL 默认 0.5% 判据）、WARP 6.95%。**但 10 章 §3.4 的 52 B 片段未修（D-A01）**，且 10/13/25/26 未回填 EV-P74–78（D-A04）。
- **26 诚实性 / 覆盖矩阵 PASS**：全部正式用例与 V0–V4 剧本 `[未运行]`；`[原型通过]` 仅限 sim-core/render-demo/script-bench/content-schema/pixelfx（EV-P01…P35），未把未登记原型写成通过（旧 V-31 已闭合）；01 需求 ID（W/P/H/C/E/PW/U/S/X）与 `GAP-01…24` **0 缺项**；`CN-01…CN-14` 门级映射 + 20 章 `CN-L1/L2/L3/SMOKE/DA/REL/PERF` 细项；`V0–V4` 映射与 14 §10.3、16 §1.4 一致；`EV-DEMO-01…06` 口径统一（M-08-1）。
- **25 M-01…M-28 / 14 策略门禁 PASS**：25 §1.3 M-01…M-28 表完整且带门槛与工具；14 分层 L0–L9、`DetL1–3`（R0-DEC-19）、GATE-01…15 映射、CI 阶段、DoD、L1/L2/L3 内容门（§9.2）与 20 §8.2/§11、26 §6 一致。

---

## §1 内容规模与内容数据

### 1.1 问题清单

| 编号 | 级 | 位置（21:10 快照） | 问题 | 建议 owner 与修法 |
|---|---|---|---|---|
| **D-C01** | **P1** | 21:131、914、1190；20 全文 0 次 `dragonkin/colossus`；LORE:1179（O-LORE-04）、LORE:1205 | `dragonkin`（LORE 第 12 种族）与 `colossus`（LORE §4.4 扩展神话）**未在 20 章登记**：21:131/914/1190、LORE O-LORE-04 均写"交 20 章登记/确认"，20 的 201 清单与 §6 无二者；21:131 仍写"20 §6（**R1 进行中**）"；`every_registry`/`validate()`（引用 `species.ron`）会在 21 启用 `colossus`（21:436 震后唤醒）时找不到 id。 | 20 owner：在 §6.4/§6.5 增"扩展 id 登记"两条（`dragonkin` K 类扩展、`colossus` H 类扩展或注明不入 201 由 21 `Ruins` 表承载），并给 LOD/art/`dragonkin` 与 06 Person 的边界；21:131 改"已登记"并删"R1 进行中"；关 O-LORE-04。 |
| **D-C02** | **P1** | LORE:308–507（12 races）；20:67/346–357（K 类 12）；BEST §2.11；LORE §3.12 后注（dark_elf/halfling/ratfolk 为 variant） | **两套"12"未对账**：LORE 12 种族 = `human_hearth/human_nomad/human_dune/dwarf/elf/orc/goblin/merfolk/lizardfolk/centaur/giantborn/dragonkin`；20/BEST K 类 12 物种 = `elf/dark_elf/dwarf/orc/goblin/halfling/centaur/merfolk/lizardfolk/ratfolk/giantborn/minotaur`（交集仅 8：elf/dwarf/orc/goblin/centaur/merfolk/lizardfolk/giantborn）。LORE 把 dark_elf/halfling/ratfolk 声明为 variant、以 3 个人类文化 + dragonkin 凑 12；BEST 把 dark_elf/halfling/ratfolk/minotaur 作为独立物种（201 清单在列），LORE 却无 minotaur、20 无 human_*/dragonkin；21:131 "`CreatureDef`…20 登记"只覆盖后者。 | 主进程裁 `RaceId ↔ SpeciesId` 映射（建议：`races.ron` 的 RaceId 与 `species.ron` 解耦；在 20 §6.5 增"种族↔物种映射表"列明 human_hearth/nomad/dune 对应 06 人类文化、dark_elf/halfling/ratfolk 为 variant 或独立物种、minotaur 归 K、dragonkin 扩展）；LORE §3 与 20 §6.2/§6.5 互引。 |
| **D-C03** | **P1** | 04:905、1045（`evolve_from`）；20:809–845、904、1087（`_lineage.ron` 双向校验）；04 全文 0 次 `_lineage` | **M-04 Q-20-3 的 04 侧未落**：`_lineage.ron` 为权威且须与 `SpeciesPrototype.evolve_from` 双向校验，只有 20 章写了；04 §1.3/§9 仍只有 `evolve_from` 字段且 04:1045 示意 `[("template:pack_predator", 700)]` 不在 `_lineage.ron` 的 11 个 template 根内；INV-C06 的"边集 ↔ 每个物种 `evolve_from` 一致"无 04 侧声明。 | 04 owner：§1.3/§9 补引 `assets/species/_lineage.ron` 与双向校验（M-04 Q-20-3）；04:1045 示意改 `template:canid_base` 之类合法根；20 与 04 交叉注。 |
| **D-C06** | **P1** | 08:1026–1034（`ChronicleEntry`/`ChronKind`）；22:399/1044/1387（O-22-04）；LORE §5.3/§8.2；27:331（T228） | **08 编年史未合入 22/LORE 的 4 个内容字段**：`ChronicleEntry` 仍无 `calendar/faith/deity/era`；`ChronKind` 仍缺 `DoomOmen/DoomStarted/DoomEnded/DoomAverted/Prophesy/KinSlain/DragonSlain/HeroFeast/HeroFell/DisasterStruck/DisasterSurvived/PlagueStarted/PlagueEnded/DynastyFounded/RealmFell/Usurped/Exiled/FaithFounded/…`；22 §6.6 的 12 条故事模式（22:809–834）与 LORE 27 条编年史模板依赖这些字段/kind。O-22-04 仍开。 | 08 owner：§9.3 增 4 字段 + `ChronKind` 扩充清单（与 22 §3.2/§6.6 对齐），并写 `world_hash` 覆盖说明；关 O-22-04；27 T228 同步"已合入"。 |
| **D-C04** | P2 | 20:812；BEST:19、BEST §5.2 | "**9 条谱系**"与代码块实际 **11 个** `template:*` 根（deer/bovine/equine/canid/reptile/serpent/bird/fish/octopus/sapient/undead）不符；`bear`/`whale` 为无父物种根（无 template 父边），未说明；78 节点 = 11 模板 + 67 物种（其余 134 个 201 物种 `evolve_from` 为空=顶端）宜注明。 | 20/BEST owner：改"11 模板根（按注释分 9 组）"或统一口径；注明 `bear`/`whale` 顶端；`_lineage.ron` 注释同步。 |
| **D-C05** | P2 | BEST:13（"新增 41 条"）vs BEST:124/1177、20:689（45 条）；BEST:801/1018（"36 条 Derived + 60 手写"）vs `rules.sample.ron` 9+87；BEST:19（"最多 24 种"）/871（"最丰富 lake/river/forest/meadow 17–22 种"）vs BEST §5.1 表（badlands 61、forest 60、mountain 54、swamp 49、grassland 48）与 20:807 | **内容底稿自相矛盾 3 组**：① 新增 41 vs 45（148−4+45=189）；② 36/60 vs 实测 9/87（20 O-20-10 已提请勘误但 BEST 未改）；③ 群系物种数要点与自身矩阵/20:807 不一致。 | 内容资产 owner 一轮勘误（BEST §0.1/§4.3/§5.1/§6.1/§12）；20 已正确，不回改；关 O-20-10。 |
| **D-C07** | P2 | LORE:850（§6.3 标题"十一套"）vs 表 12 行 / LORE §9.2"12" / 22:941"12 套" | 标题"十一套语言风格"与表 12 行（`nb_hearth_zh … nb_common_lat`）不一致。 | LORE owner：标题改"十二套"；SUMMARY 已写 12。 |
| **D-C08** | P2 | 20:737/1214（O-20-08）；04:960–975、978 | 04 §9 首批 40 仍列 `moray`/`salamander`（BEST 已合并/移出，20 保留为 `batch1_legacy` 201）与别名 `croc/gull/dragon`（20 §6.5 有映射，04 未注）；04:978 "顶层 `CreatureDef` ≈150（148 候选+模板）"与 201 口径不一致。 | 04 owner：在 §9 注 12 `batch1_legacy` + 3 别名 + "201 正式清单见 20 §6.1"；O-20-08 关闭。 |
| **D-C09** | P2 | CONTENT_BUILDINGS_ITEMS_TECH:1640–1642 | 文末"待主进程/下游确认"仍把已裁决的 ① `learn_tick` 频率（M-07-2 已裁 40 tick 周期）② 16 Good 是否保留 `Potion`（M-07-1 已裁不含）列为待确认。 | 内容资产 owner：改为"已由 M-07-1/M-07-2 关闭"，指向 08/27。 |

### 1.2 交叉核对结论（PASS 细节）

- `CONTENT_BESTIARY_EXPANDED` 与 20 §6/§7：189 / 201（189+12 legacy）两口径在 20 §6.1/§6.5 已解释，20:807 的群系 min/max（stream 8、badlands 61）与 BEST §5.1 表一致。
- `evolve_from`/`_lineage.ron` 规则：仅 Auto-Evo-lite 默认关（`eco.auto_evo.enabled=false`，`EVO` 400 可选，`SYS-0076`）在 20:842 与 04 D-07 一致；出边权重和 max 850；无环（DFS 可判）。
- `dragonkin`（LORE 第 12 种族）与 `colossus`（LORE §4.4 扩展）见 D-C01；`16 Good 无 Potion`、`learn_tick 40` 见 §0.3。

---

## §2 美术规格 / 管线 / 原型

### 2.1 问题清单

| 编号 | 级 | 位置（21:10 快照） | 问题 | 建议 owner 与修法 |
|---|---|---|---|---|
| **D-A01** | **P0（shared=C-04）** | 10:201–208（`pub struct Instance`：pos[2] 8 + uv[4] 16 + tint[4] 16 + flip 4 + key 4 + pad 4 = **52 B**，无 `size`/`layer`/`flags`，无 `size_of==48` 断言） | 10 §3.4 题"自研 48 B 实例"的 Rust 片段实为 **52 B**；render-ext B5 `WbInstance`（EV-P74，`size_of==48` 编译断言，pos/size/uv/palette/page/flags/key）已定稿，prototype-results-render-ext §回写建议①"10 §3.4 修正 48 B 字段表"未执行。**任务问题"10 章 §3.4 片段 52B 是否已修"→ 未修（21:10 盘上仍 52 B）。** | 10 owner：照 25 §2.3/EV-P74 `WbInstance` 48 B 字段表替换，去 `pad`，加 `size`/`page`/`flags`/`palette[4]` 与 `size_of` 断言；C 组 C-04 已报 P0，本组仅确认。 |
| **D-A03** | **P1** | 20:100/133/207/264/308/351/356；25:147/165/225/228/232/241；02:307（TYPE-59） | **`ArtDef` 20↔25 细节不一致**（见 §0.2③）：`parts` 元素类型（20 字符串 vs 25 `(slot,id,offset)` 结构）、`template: "mythic_dragon"` 不在 25 九模板闭集、25 `species_art.ron` 样例 `parts` 填 ramp 名（`fur_wolf/eye_amber`，应 `parts.ron` 部件 id）、`hit_body` 单位口径（20 格×10 vs 25 `SpeciesArt.hit: HitRect` 1/16 格）。`〔R0:C-03/TYPE-59〕` 伪引用 = A 组 A2-01（P0，同源不重复）。 | 25/20 联合一次会签：25 §2.3/§8.1 给 `PartRef{slot,id,offset}`、9+mythic/divine 模板白名单、`HitRect` 单位；20 三份样板与 `data/creatures.sample.ron` 同步；关 Q-25-04。 |
| **D-A04** | **P1（shared=C）** | 10 §9.4（仅 EV-P17–P24 旧表：0.933 / 0.151 / 光照 0.125）；13:766（"B9/B10 完整/B11 交互吸附仍待实测"）；25:991/1132（仅 `render-demo` selftest 7/7、`EV-P17…P24`、v1.2；`artqa/fx_check/artgen` 全部 `[未运行]` 未引 EV-P71–73）；26 §4.2 仅 EV-P17/P23 行、§1.6 render-demo 行仍"B3/B9/B10 完整/B11 待实测"；16:332、10:1192、11:1201 仍写"`render-demo/results/` 为空 / B9 未跑 / EV-P17…24 未登记" | **render-ext（EV-P74–78）与 artqa-pipeline（EV-P71–73）已登记 ledger v1.3（20:59），但 10/13/25/26 未回填**：B5 0.188 ms、B8 1.49/2.03 ms（GPU 0.281）、B9 0.426 ms（1 页 0.188 MiB）、B11 0.009/+0.119 ms、B12 0.009 ms、U24 ≤0.12 ms、WARP 381–410 ms、跨后端 FX 1.21%；artqa-pipeline 4,060 帧（gen 68.9 / PNG 190.2 / artqa 107.4 / skyline 87.0 ms；2048² 1 页 47.5% 16 MiB；1024² 3 页 12 MiB ≤ low 16；4096² 11.9%）。10/13/16 的"results 为空"与台账 v1.3/实际结果矛盾。 | 10/13/25/26/16/11 owner 各自回填（或主进程发一次统一"v1.3 同步批"）：10 §9.4 增 EV-P74–78 表；13 §7 渲染色改 R0 T-04 分档 + EV-P74–78 + 集显 `[未能验证]`；25 §10.4/§13.4 引 EV-P71–73/74–78；26 §1.6/§4.2 增行并删"未登记"；删三处"results 为空"。与 C 组 C-05/C-06/C-14/C-20 同源。 |
| **D-A02** | P2 | 25:651/1017/1042/1065/1083（`Q1–Q16`）；26:117/260（`Q1–Q16`）；artqa-pipeline `artqa.mjs` Q1–Q17；ledger EV-P71 | **artqa 原型实装 Q1–Q17，章内/台账仍只写 Q1–Q16**：Q17（manifest↔files / anim 帧数 vs `manifest.anims`，硬门）是原型新增；`EV-P71–P73`（artqa-pipeline）未被 25/26 引用。 | 25 owner：§6.6 增 Q17 行（或注明"Q17 由 ART-T18 三向覆盖承载，原型 Q17 仅 manifest↔files"）；25:1042/1065/1083、26:117/260 改 `Q1–Q17`；25 §13.4 引 EV-P71–73 标 `[原型通过]`/`[原型未迁移]`（生产 `tools/artqa` 仍 `[未运行]`）。 |
| **D-A05** | P2 | 25:1155（Q-25-06）、25 §8.3/§9.2；21:914；LORE §4.4 | 25 Q-25-06 仍写"首版 6 神话 + 4 **神祇**"待裁；21:914 已"主进程采纳 6 神话 + 4 **神使**"，LORE §4.4 已标 ✅ 10 条（6 神话 + 4 神使），25 §8.3 仍按"14 神话 + 8 神祇/神使"全量计工时（22 项 + 扩展）。 | 25 owner：关 Q-25-06（首版 6 神话 + 4 神使，其余 M4/C3）；"4 神祇"改"4 神使"；§8.3/§9.2 注明首版/全量两档工时。 |
| **D-A06** | P2 | 11:506（"神力 51：41 必装 + 7 信仰/神话/组合 + 2 光标/撤销 + 1 可选 nuclear"）；11 §5.4.2（7 项 E 组 + undo/cursor + nuclear）；ONB §5.6（"E 组 10 项"含 `cancel_hazard`、时控 1 项）；21 §4.2 E 组 10 项 | **两个"51"是不同集合**：11 的 51 图标 = 41 + 7（bless/curse/consecrate/relic_grant/ruin_relic/doom_start/combo）+ 2（undo/cursor）+ nuclear；ONB 的 51 tooltip = 41 + E 组 10（6 + 时控 1 + undo/combo/cancel_hazard），nuclear 另列 52。11 §5.4.2 **无 `icon_power_cancel_hazard`**，11 有 cursor 而 21 E 组无。 | 11 owner：§5.4.2 增 `icon_power_cancel_hazard`（E 组第 10 项）/ 明确 cursor 归属与计数；11:506 行与 ONB 5.6 统一口径（"41 必装 + E 10 + cursor + nuclear"=53 图标 或 单列）；21:718/ONB 互注。 |
| **D-A07** | P2 | 25:324（`ART-T27`）、25:1042/1132；26:117/260 | I-04 回填新增 `ART-T27 overview_symbol_contract`，但 25:1042/1132 与 26:117/260 仍写 `ART-T01…T26`，26 §2.1 未登记 ART-T27。 | 25/26 owner：改 `ART-T01…T27`，26 §2.2/§3.4 增 ART-T27 行（I-04 回填）。 |

### 2.2 规格一致性核对（PASS 细节）

- **调色板**：10:708–728（P22 与 P60 旧重复 `#318a99` 已改 P60 `#ff3b30`，64 唯一）；11:603、25:344、26:156、27 T242 一致。
- **帧率/时长**：10:528（10 fps = 100 ms/帧，33/50/67/83/100/167/250 推荐，12 fps 漂移只作可选）；25:523 同；M-12 `40–300 ms`、idle/walk 80–250 一致；`PF-08` 特效 30 fps 分轨一致。
- **T0–T3**：10:590–595 表（T0 ≤40 / T1 ≤80 / T2 180 / T3 余量）与 25:882–886 同；**注意**两处 T2 行的小差异 10:594 写 `idle 2、walk 4、fight 3、hurt 1、dead 1`（合计 11 帧却标"≈7 帧"），25 §5.2 的 T2 为 `idle 2/walk 4/run 4/fight 3/hurt 1/dead 1`（15 帧）而 §9.1 写"约 7（idle 2 + walk 4 + dead 1）"——**帧数算术与 4,060 总计疑点**，并入 D-A02 的 25 owner 一轮校正（不单列号）。T1：10:592 列 6 tag（24 帧）却标"≈18 帧"，25 §9.1 同（4+6+6+4+2+2=24 ≠ 18）；按 18/7 算才能得 4,060，建议 25 §9.1 明示"只计核心 tag"或改合计。
- **Mythic**：10:674/683、25:133/803（主体 ≤64×48、仅神祇 64×64、专属图标 32×32）；25:777/905（14 神话 + 8 神祇/神使）与 LORE 24 条（14 tier3 + 8 tier4 + treant + colossus）口径差 2，见 §5。
- **dual-grid**：10:142（每生境 16 帧 4-bit 掩码）、25:388–391（26×16 = 416 + blob 141 + 高频 24 = 581）、26:154 一致。
- **纹理预算**：10:312–314 / 10 §9.5；13:553–567（low ≤16 / medium ≤64 / high ≤128 MiB；high 仅 `atlas_entities` 4096² 其余 ≤2048²；自动法线默认、关键资产手绘；M-03/M-08-7）；11:1082；25:95（M-21）一致。
- **渲染原型数值**：见 §0.3（render-ext 源数据实核）；14:967–991 附录的 0.426/0.009/0.12/14.72 MiB/1.070 虚拟像素/19 精灵/206 三角形与 `render-ext-summary.md`、EV-P74–P78 一致；仅缺 `EV-P` 号（D-A04）与 14 §7.2 未并表（D-T04）。
- **许可**：25 §7.1（CC0 / OGA-BY 3.0–4.0 / CC-BY 4.0 / OFL；CC-BY 3.0-only 默认盘外；CC-BY-SA、GPL 主线禁；CC-BY-NC、无许可禁；商业游戏素材连下载/描摹/喂 AI 都禁；itch 免费包逐包读正文）；11:626（Zpix 商用 USD 1000 不使用）；17:375/456（Zpix/Lospec 无统一许可字段）；10:863 / 11:623–624 / 25:379（Fusion Pixel 12/24 + Ark/Cubic/Noto 回退）一致。
- **AI 红线**：25:39/100（M-26）/863/868（ART-T21）、10:864–868/1107/1112、27 D-10-17 一致（总 AI 直接输出像素 ≤30%、T0 关键轮廓 0%、登记 100%）。

---

## §3 音频

### 3.1 问题清单

| 编号 | 级 | 位置（21:10 快照） | 问题 | 建议 owner 与修法 |
|---|---|---|---|---|
| **D-U01** | **P1** | `AUDIO_PLAN.md`:80/96–102/162/232/841–853；`ext-research-audio-assets.md`:14/17/391–393/585–590；`INBOX.md`:979–983 | **AUDIO_PLAN v1.0（19:5x）未吸收 ext-audio AA-xx**：① §6.1 无"CC-BY 3.0-only 不入白名单"显式行（仅 847 提到"避免 CC-BY 3.0 反 DRM 歧义"）；② Sonniss #GameAudioGDC 仍"默认不进白名单"（851），未按 AA-01 列"条件白名单（EULA v2.0，禁再分发素材包、禁 AI 训练，主进程逐包审批，Q-AA-01 待裁）"；③ 未写 kira 0.12.6 无 opus feature → OGG 一律 Vorbis、AUD-T03 增 `codec_name=="vorbis"`（AA-05）；④ 未写 `settings_loader` RON 字段 0.27.0 由 `file`→`asset`（AA-04）；⑤ 缺 BBC Sound Effects / Pixabay 等黑名单行（AA-09）。 | 主进程先裁 Q-AA-01/03/04 → AUDIO_PLAN owner 一轮合入 AA-01/02/04/05/09；AUD-T03 增 Vorbis 断言；§1.3 注 `asset` 字段。 |
| **D-U02** | **P1** | 10:334（仅一行"音频（简述）"）；11/14/25/26 全文 0 处 `AUDIO_PLAN/AUD-T/AU-`；27:1247/1554（O-27-08 仍 `[待裁决]`）；26 §2.2/§1.3 无 `AUD-T01…24`；14 §1.3 无 AUD-T 族；17:271/373（仅索引一行） | **音频方案未进 R1 正文**：10/25 无音频小节/附录（25 §3–§5 无音频）；26 未登记 `AUD-T01…T24`；14 §1.3 命名空间无 AUD-T；27 §6 AUD 行标"部分/待 R4 吸收"；O-27-08 未决。与 `CONTENT_ONBOARDING` 引用 `AUDIO_PLAN §4.A/§4.B` 的音频 cue 名（`ui_power_select`/`pwr_rain_start` 等）脱节。 | 主进程裁落点（建议：10 增"音频"小节 ≤80 行引 AUDIO_PLAN；25 增附录；26 登记 AUD-T01…24 一行；14 §1.3 补 `AUD-T*`），或明示转 R4/实现侧并关 O-27-08；`wb_render::audio` 已落盘可作接口锚（D-U05）。 |
| **D-U03** | **P1** | 27:1248（LN/AA 行："无独立研究稿…`AA-xx` 无公开编号条目"）；27:1507/1219；17:33/178–185；00 §3.2 | **27 的 LN/AA 行事实错误**：`ext-research-audio-assets.md`（19:50）定义 **AA-01…AA-24**、`ext-research-llm-narrative-local.md`（19:51）定义 **LN-01…LN-22**，均早于 27 落盘（20:15/21:06）；27 §6 采纳台账、17 的 E-* 扩展调研表、00 §3.2 均未索引这两份 + `ext-research-multiscale-world-zoom.md`（20:22，`I-04` 已在 27:399 引用 verdict 但未列研究稿）、`ext-research-bevy-ui-stack.md`（进度稿）。 | 27 owner：LN/AA 行改为 `AA-01…24 / LN-01…22` 并引两文；§6.1 补 4 行；17/00 补索引（F 组已报索引缺口，本组补 27:1248 事实错误与 AA/LN 编号）。 |
| **D-U04** | P2 | 27:1554（"38 项 AUD-T 验收未登记 26"）vs 27:1247（`AUD-T01…T24`）与 AUDIO_PLAN §7.1（AUD-T01…T24 = 24 项） | 27 章内自相矛盾：AUD-T 是 **24** 项不是 38 项。 | 27 owner：改"24 项 AUD-T（AUD-T01…T24）"。 |
| **D-U05** | P2 | `game/crates/wb_render/src/audio/`（12 文件，21:20，merge `5bc164b`，`docs/I6_AUDIO_REPORT.md` v1.1、`impl-review-i6-audio.md` 20:49）；AUDIO_PLAN §0.3:37、§1.3:88–103；02:84/551；10:334 | **`wb_render::audio` 已落盘，核心参数与 AUDIO_PLAN 一致**：4 子总线 + Master、默认 `[80,70,80,60,50]`、`gain=level²`（Q12）；24 一次槽（if ≤4 + fx ≤20）+ 6 循环槽 + 6 音乐流；270 条 = 16 曲 + 10 stinger + 6 分层 + 238 SFX（24/56/16/50/31/18/24/19 逐条取自 §4.A–4.H）；9 `MusicMood`；无浮点/无 `HashMap` 序/不进 `world_hash`；mod.rs 已对照 AA-04/AA-05（kira 0.12.6 无 Opus、OGG 仅 Vorbis、`settings_loader` 字段 `asset`）。**偏差**：AUDIO_PLAN §0.3/§7 把 `wb_app::audio::AudioDirector` 定为"视图模块"、02 CRATE-13 说 `wb_app` 负责音频，实现将 `AudioDirector` 数据层放 `wb_render::audio`（`wb_app::audio` 作上层/真后端 KiraBackend）；另 AUD-T02–T05/T13/T14/T20/T21 等资产/真后端项仍未测（报告 §6 自陈，仅数据层 T06/T07/T09/T16/T22 等已测）。 | AUDIO_PLAN/02/10 同步归属措辞（数据层 `wb_render::audio` + 真后端 `wb_app::audio::KiraBackend`）；26 登记 AUD-T 时注明"数据层已测项 vs 待测项"；不得把 AUD-T02–T05 等写成已过。 |

### 3.2 AUDIO_PLAN 与 11/25/14/26/27 一致性核对（PASS 细节）

- **选型**：`bevy_kira_audio =0.27.1`（kira 0.12.x / 0.12.6，cpal 0.18.2）+ 关闭 Bevy 0.20.1 默认 `audio` feature；features `ogg/flac/wav/spatial/settings_loader`——AUDIO_PLAN:6/80–103、02:46/551、10:334、17:373 一致。
- **内容量**：16 曲（`mus_menu_overture … mus_arcade_whimsy`）+ 10 stinger（S1–S10）+ 6 分层曲目（medium 3 / high 6）+ 238 SFX = 24+56+16+50+31+18+24+19（§4.A–4.H 计数核对行）——脚本实算 16/10/238 与 `table.rs` 270 一致。
- **响度/格式/预算**：48 kHz；音乐 -18 LUFS-I、一次性 -22、UI -27、循环 -26、环境 -28；峰值 ≤ -1 dBTP；包体 ≤24/56/112 MB；运行时 ≤32/56/88 MiB——AUDIO_PLAN §2.2–§2.5 与 SUMMARY 一致。
- **许可/AI**：白名单 CC0/OGA-BY 3.0+/CC-BY 4.0；禁 CC-BY-SA/GPL/NC 与商业游戏音频（含 Ashfolk ElevenLabs）；AI 仅草稿、签名音 0%、AI 直接音频 ≤30% 并披露——AUDIO_PLAN:27–28/§6 与 25 §7.1/§9 同口径。
- **`wb_render::audio`**：见 D-U05（已落盘并实核；仅归属措辞与未测项需同步）。

---

## §4 可测试性与游戏性

### 4.1 问题清单

| 编号 | 级 | 位置（21:10 快照） | 问题 | 建议 owner 与修法 |
|---|---|---|---|---|
| **D-T01** | **P1** | `CONTENT_ONBOARDING_TUTORIAL.md` §1.6/§3/§5.6/§6/§9/§10；11:529–540（§5.4.2）、11:691–704（§7.3）；14 §1.3；16:315–334（M9 卡）；26 §1.2/§2.2/§6 | **ONB/FHE 未接入任何章节**（11/14/16/26/25 中 `ONB/FHE/onboarding` 0 命中）：① 11 §7.3 键盘表无 `P/I/T/F2`（ONB 新增 4 动作，总 29 动作；11 现 25 动作）；② 11 §5.4.2 缺 `icon_power_cancel_hazard`（见 D-A06）；③ 26 §2.1/§6 未登记 `ONB-T01…T22`，14 §1.3 无 ONB-T 族；④ 16 M9 卡交付物/验收无"首小时 FHE / 12 步教学 / 帮助页 / keymap 冲突校验"，ONB §10.1 单方面映射 M9/V0b/V1；⑤ ONB 22 条验收全 `[未运行]`，但 14/26 无登记即可被忽略；⑥ `--play onboarding_full.ron`（ONB §11）未在 26 §1.1 协议中登记。 | 主进程裁：11 采 `P/I/T/F2` + `icon_power_cancel_hazard`（并改 §5.4 计数）；16 M9 卡增"首小时/教学（ONB-01…12）"交付与验收条目；26 §2.2 横切表 + §1.2 场景登记 `ONB-T01…T22` 与 `--play`；14 §1.3 增 `ONB-T*` 行；00/17/27 索引 ONB（F 组同报索引缺口）。 |
| **D-T02** | **P1** | 14:58/63/64/65/71、586；26:116–121/128/137/143 | **14 §1.3 测试 ID 命名空间表与 26 实际登记脱节**：`P-01…P-24`→26 已 `P-01…P-27`；`DA-01…DA-15`→26 已 `DA-01…DA-28`；`CN-01…CN-12`→26 已 `CN-01…CN-14`（14:586 同）；`AR-01…AR-16`→26 已 `AR-01…AR-23`；`T-MILE-01…08`→26 已 `T-MILE-01…09`；缺 `SA-*`、`ONB-T*`、`AUD-T*`、`ART-T27`、`T-14-SHOT-01…07`、`Q1–Q17`。26:128 自注"14 §1.3 命名空间待同步"。 | 14 owner：§1.3 表按 26 现状一次性更新（P-27/DA-28/CN-14/AR-23/T-MILE-09 + SA/ONB/ART-T27/T-14-SHOT/AUD-T 行）；14:586 改 CN-01…CN-14。 |
| **D-T03** | **P1（shared=C）** | 26:97/302/431/514（"未登记原型……12 批……预留 EV-P36+"、`evidence-ledger v1.2`）；26:95–97/§4.2；14:79/967（v1.2）；00:209（v1.2 EV-P36+ 预留）；17:268/270/709（v1.1/v1.2）；27:1272（EV-P36+ 预留）；12/13/19/21/08/09 仍 `[EV-P 待分配: …]` | **台账 v1.3（20:59）已分配 EV-P01…P87（13 原型 52 行：path EV-P36–40 / weather-elem 41–45 / save 46–49 / ai 50–55 / economy 56–60 / worldgen 61–64 / lod 65–67 / net 68–70 / artqa 71–73 / render-ext 74–78 / mini-sim 79–81 / ecosystem 82–84 / multiscale 85–87），但 26/14/00/17/27 仍写"未登记/待分配/预留 EV-P36+"**；26 §1.6 仍把 render-demo 行写"B3/B9/B10 完整/B11 待实测"、§4.2 未增 EV-P71–78 行；12/13/19/21/08/09 正文数字标 `[EV-P 待分配]` 但未升号。C 组已报"约 93 处占位、PB 仍 v1.1"（PB 已于 21:05 升 v1.2）。 | 主进程发一次"ledger v1.3 同步批"：26 §1.6/§4.2/§11、14 §1.4、00:209、17:268/709、27:1272 改 v1.3；26 §4.2 增 EV-P71–78 行（数字从台账抄，标 `[原型未迁移]`）；各章 `[EV-P 待分配]` → `EV-Pxx`（与 C 组同一批）。 |
| **D-T04** | **P1** | 14:531–534（§7.2 单句容差）；14:967–991（附录"待 R2 并入 §7.2/§9"未并）；26:308（单句容差）；render-ext B10 表（Vulkan vs DX12 含 FX 1.2141% > 0.5%、WARP 6.95%） | **14 §7.2 容差未并入 render-ext 分档表**：现文"跨机每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255"对含程序化 FX 的帧必然 FAIL（B10 实测 1.21% / WARP 6.95%）；附录建议的"scene+lighting 阶段 ≤2/0.5%/MAD≤2/maxΔE≤4；含 FX 阶段 ≤4/2%/MAD≤1/maxΔE≤8 或分阶段排除；`(gpu,backend,driver)` 三维目录键；软渲染单列"尚未写进 §7.2 与 26 §5；附录 `T-14-SHOT-01…07` 未登记 14 §1.3/26。 | 14 owner：把附录分档表并入 §7.2 正文（替换单句）、§7.1 补缩放 3.5/14/48 与滞回带 `set_lod_tier` 说明、登记 `T-14-SHOT-01…07`；26 §5 容差同步改分档（含 FX 阶段/ΔE76 诊断/三维目录键）。 |
| **D-T05** | P2 | 26:97/302/514（"12 批"）；`evidence-ledger.md` v1.3（13 原型 52 行；含 multiscale-pyramid、bevy-ui-stack 相关） | 26/27 的"12 批未登记原型"清单与台账 v1.3 的 13 原型不一致（少 `multiscale-pyramid` EV-P85–87；且 `render-demo 扩展` 现为 5 行 EV-P74–78）。 | 26/27 owner：随 D-T03 同步批改为"13 原型"并补名。 |
| **D-T06** | P2 | 26:276（PF-07 `--rules 1000|5000|20000`）vs 13:602–603/622、13:953（O-13-10：`--rules 10000` C2 基准抽检 + `--rules 20000` 终验） | PF-07 的 C2 档只列 20000，漏 10k 基准抽检档（M-01："C2 基准 ≥10k、20k 达标线"）；26:274/279 PF-05/06/10 的 `--elem/--weather/--save` 未在 13 §8.2 登记（26 已自注）。 | 26 owner：PF-07 改 `1000|5000|10000|20000`（标"10k 基准抽检 / 20k 终验"）；13 owner 决定是否在 §8.2 登记专用开关。 |
| **D-T07** | P2 | 14:79（"原型数字已登记（ledger v1.2）…"）、14:967（来源写 render-ext 但无 EV 号）；17:268/270/709（v1.1/v1.2 与 prototype-results 旧清单）；17:205/270/709 缺新原型（artqa-pipeline/render-ext/lod/net/ecosystem/multiscale/time-machine） | 版本/清单滞后（非内容错误，但与台账 v1.3 冲突）：17 的 prototype 索引只列到 `worldgen/economy/mini-sim`；14 §1.4 只写到 EV-P35。 | 17/14 owner：随 D-T03 同步批更新（版本号 + 清单 + 新增 prototype-results-*.md/prototype 目录）。 |

### 4.2 可玩闭环 FHE→M9 评估

- **路径存在但验收链未闭合**：ONB §1.6 把首小时（3 次点击见活物 → 投放 → 下雨 → 观察 → 存读档 → 赤龙）映射到 `M9 / V0b / V1 / I5+I6`，§10.1/§10.2 给了首批 vs R4 的覆盖切分与 22 条 `ONB-T01…T22`；16 M9 卡定义了 `v0_slice` + `first-minute/first-accident/first-year`（OE-01…03）与 12 项 V0 神力、`dragon` 1 种神话；26 §1.2 有对应的场景卡（`v0_slice` 7/512²/240t、`first-minute` 3271/1024²/240t、`first-accident` 600–2,400t、`first-year` 400t）且全部 `[未运行]`。
- **缺口**：① 16 M9 交付/验收没有"教学/首小时/FHE"条目 → V0b 关不关都与 ONB 无关；② 26 无 ONB-T 场景/前缀登记，`--play onboarding_full.ron` 未进 26 §1.1 协议；③ 11 缺 4 个新增键位与 `cancel_hazard` 图标；④ 14 §1.3 无 ONB-T 族，§10.4 官方三剧本未引 ONB 断言。以上并入 D-T01。
- **总体判断**：FHE→M9 的**功能路径清晰**（投放/观察/神力/存档/读档 + 3-click 指标 + 12 步破冰 + V0/V1 剧本同构），**可验收性不足**（缺 owner 章落点与测试登记）——建议主进程按 D-T01 一次性闭合后即可作为 V0b 出口体验门的一部分。

---

## §5 待主进程裁决 / 交接

| # | 事项 | 关联 | 建议 |
|---|---|---|---|
| R-D1 | **ONB/FHE 落点**：11 是否采 `P/I/T/F2` 与 `icon_power_cancel_hazard`（E 组第 10 项）；16 M9 是否增"首小时/教学"验收；26 是否登记 ONB-T01…22；`--play onboarding_full.ron` 是否进 26 协议 | D-T01、D-A06 | 全部**采纳**：11/16/26/14 各 ≤15 行回填；ONB 已有 50 help/51+1 tooltip/29 键位/12 RefuseReason 文案，成本低。 |
| R-D2 | **音频方案落点**（O-27-08）与 **ext-audio AA 采纳**（Q-AA-01 Sonniss 条件白名单、Q-AA-03 联系作者升 CC-BY 4.0、Q-AA-04 Incompetech 作 M1 temp） | D-U01、D-U02、D-U05 | ① 采纳 AUDIO_PLAN 并入 10（音频小节）/25（附录）/26（AUD-T 登记一行）；② AA-01 条件白名单 + AA-02 CC-BY 3.0-only 排除 + AA-04 `asset` 字段 + AA-05 Vorbis 断言一并落入 AUDIO_PLAN；③ 归属措辞统一为 `wb_render::audio` 数据层 + `wb_app::audio::KiraBackend`。 |
| R-D3 | **`RaceId ↔ SpeciesId` 映射与扩展 id 登记**：`dragonkin`/`colossus`（D-C01）、LORE 12 种族 vs 20 K 类 12 物种（D-C02）、`minotaur`/`dark_elf`/`halfling`/`ratfolk` 的 variant vs 独立物种 | D-C01、D-C02、D-C08 | 在 20 §6.5 增"种族↔物种映射表"（20 owner）；LORE §3.12/§4.4 与 20/21 交叉引；`colossus` 明确归 21 实体（`Ruins`表）或 20 扩展物种二选一，避免 `species.ron` 悬空引用。 |
| R-D4 | **`ArtDef` 会签口径**：`parts` 类型/12 槽白名单、mythic/divine 模板 id（`mythic_dragon` 等 4 个）、`hit_body` 单位（格×10 vs 1/16 格）、`SpeciesArt.parts` 用部件 id | D-A03、D-A05 | 由 25 出最终 Rust 类型定义（`PartRef`/`HitRect`/`TemplateId` 闭集含 9+mythic/divine），20 三份样板与 sample 同步；Q-25-04/06 关闭。 |
| R-D5 | **台账 v1.3 同步批**（26/14/00/17/27/12/13/19/21/08/09）与 **EV-P36–87 引用口径** | D-T03、D-T05、D-T07、D-A04 | 主进程发一次机械批：版本号→v1.3；`[EV-P 待分配]`→EV-Pxx；26 §4.2 增 EV-P71–78 行；10/13/25 引 EV-P74–78；17 补新原型/新 ext-research。与 C 组同一批执行。 |
| R-D6 | **截图容差分档并入 14 §7.2 / 26 §5**（含 FX 阶段、WARP 单列、三维目录键、ΔE76 诊断） | D-T04、D-A04 | 采纳 14 附录表（由 14 owner 并入并登记 `T-14-SHOT-01…07`）；26 §5 同步。 |
| R-D7 | **08 `ChronicleEntry` 4 字段 + `ChronKind` 扩展**（O-22-04，22 §6.6 依赖） | D-C06 | 08 owner 合入（08 §9.3 增字段与 kind），22/27 T228 同步；同时确认 12 段 14/22 字段表与 `world_hash` 覆盖。 |
| R-D8 | **神话数量口径对齐**：LORE 24（14 tier3 + 8 tier4 + treant + colossus）/ 05 18 状态表 / 25「14 神话 + 8 神祇/神使」22 / BEST H15+I10=25 | §2.2、LORE §4.4、05 §6.4、25 §8.3、16 C3 | 建议 27 出 1 行对照表（18 状态表 = 首版 6 + 后续 12；美术"14 神话 + 8 神使"= tier3 14 含骨龙/九头蛇/巫妖/树精等 + tier4 8；LORE 24 含 treant 与 colossus 扩展）并在 25 Q-25-06 关闭时引用。 |
| R-D9 | **LORE §6.3 标题 / BEST 勘误 / CONTENT_BUILDINGS 待确认清理** | D-C05、D-C07、D-C09 | 内容资产 owner 一轮文字勘误（0 契约影响）。 |
| R-D10 | **`artqa` Q17 与 25 §6.6 的归属**（原型 Q1–Q17 vs 章内 Q1–Q16） | D-A02 | 建议 25 §6.6 增 Q17（manifest↔files/animation frame counts）并注明 ART-T18 覆盖注册表三向；或原型改标 Q16+ART-T18。 |

---

## §6 建议 R2 修订分派（owner × 问题 × 动作）

| owner | 问题 | 动作（均为局部编辑） | 级 |
|---|---|---|---|
| **20** | D-C01、D-C02、D-C03（04 协同）、D-C04、D-A03（25 协同） | §6.4/§6.5 增 `dragonkin`/`colossus` 登记与"种族↔物种映射表"；§7.3 改"11 模板根（9 组）"并注 `bear`/`whale` 顶端；三份样板 `parts`/`template`/`hit_body` 按 25 会签结果统一；§6.5 注 04 `batch1_legacy` 口径 | P1×3, P2×2 |
| **04** | D-C03、D-C08 | §1.3/§9 引 `_lineage.ron` 双向校验（M-04 Q-20-3）；§9 注 12 legacy + 3 别名 + "201 见 20 §6.1"；04:1045 样例 template 改合法根 | P1×1, P2×1 |
| **08** | D-C06 | §9.3 增 `calendar/faith/deity/era` 4 字段 + `ChronKind` 扩展清单；关 O-22-04 | P1 |
| **11** | D-T01、D-A06 | §7.3 增 `P/I/T/F2` 4 动作（→29）；§5.4.2 增 `icon_power_cancel_hazard`（E 组第 10 项）；§5.4 计数行与 ONB 口径统一（含 cursor/nuclear 归属） | P1×1, P2×1 |
| **16** | D-T01、D-A04（shared C） | M9 卡增"首小时/教学（ONB-01…12、ONB-T01…22）"交付与验收；删 16:332 "results/ 为空"旧语；C 组 C-20 的 16:86 同步 | P1×1 |
| **26** | D-T01、D-T02（协同）、D-T03、D-T05、D-T06、D-A02/A04/A07 | §2.2 横切表增 `ONB-T01…22`/`ART-T27`/`AUD-T01…24`（或引 10/25）；§1.2 增 `--play onboarding_full.ron`；§1.6/§4.2/§11 按 ledger v1.3 回填 EV-P71–78、删"未登记 12 批/预留 EV-P36+"；PF-07 加 10000 档；容差随 D-T04 改分档 | P1×2, P2×4 |
| **14** | D-T02、D-T04、D-T07、D-A04（shared） | §1.3 命名空间全量对表 26（P-27/DA-28/CN-14/AR-23/T-MILE-09 + SA/ONB/AUD/ART-T27/T-14-SHOT）；§7.2 并入 render-ext 分档表；§1.4 改 ledger v1.3；附录 T-14-SHOT-01…07 登记 | P1×2, P2×1 |
| **10** | D-A01（shared C-04）、D-A04、D-A06（协同）、D-T01（P/I/T/F2 消费） | §3.4 换 48 B `WbInstance`（C-04 同一处）；§9.4 增 EV-P74–78 表；删 Q10-03"results 为空/EV-P17–24 未登记"；音频小节（R-D2） | P0(shared)×1, P1×1 |
| **13** | D-A04（shared C） | §7 渲染色回 R0 T-04 分档 + EV-P74–78 + 集显 `[未能验证]`（C-05/C-14 同源） | shared P1 |
| **25** | D-A02、D-A03（20 协同）、D-A05、D-A07、D-A04（部分） | §6.6 增 Q17；§8.1/§2.3 定 `PartRef`/`TemplateId`/`HitRect` 并同步 20；关 Q-25-06 并改"4 神使"；`ART-T01…T27`；§10.4/§13.4 引 EV-P71–73/74–78 | P1×1, P2×3 |
| **27** | D-U03、D-U04、D-T05、D-C07（协同） | LN/AA 行改 `AA-01…24 / LN-01…22` 并引 ext-audio/ext-llm；§6.1 补 4 份 ext-research；O-27-08 "38 项"→"24 项（AUD-T01…T24）"；EV-P36+ 行按 v1.3 更新；查 LORE §6.3 标题 | P1×1, P2×2 |
| **17 / 00** | D-U03（索引）、D-T03、D-T07 | 17 的 E-* 表与 prototype 索引补 audio-assets/llm-narrative-local/multiscale/bevy-ui-stack 与新原型；00:209/17:268 版本→ledger v1.3/PB v1.2 | P2 |
| **内容资产 owner**（BEST / LORE / CONTENT_BUILDINGS） | D-C05、D-C07、D-C09 | 勘误 41→45、36/60→9/87、§5.1 要点；LORE §6.3"十二套"；删 CONTENT_BUILDINGS 末尾已关闭待确认项 | P2×3 |
| **AUDIO_PLAN owner** | D-U01、D-U02、D-U05 | 合入 AA-01/02/04/05/09；改归属措辞（数据层 `wb_render::audio` + 后端 `wb_app`）；与 10/25/26 落点一致 | P1×2, P2×1 |
| **主进程** | R-D1…R-D10 | 逐项裁定；发 D-T03/D-A04 同步批；与 C 组去重 | — |

---

## 附：方法与局限

- 只读：全部证据来自 21:10 盘上章节/底稿/原型结果/台账（21:10）与 `game` 仓库（21:20 `i6-audio` 合入后）文件读取与 Node/Python 只读脚本（计数、ID 对比、矩阵求和）；未修改任何章节、底稿、契约、分册、状态文件或实现代码。
- 审校期间章节与台账在并发更新（20:39–21:20）：本报告以 21:10 快照为准；若主进程在合并时行号漂移，以"路径 + 符号/标题"检索。
- 限制：① `CONTENT_ONBOARDING_TUTORIAL.md` 未被任何组写入章节，其 22 条 ONB-T 无执行记录（全部 `[未运行]`）；② `prototype/artqa-pipeline` 为 JS 原型（非 Rust 工具），其结果只作量级证据（EV-P71–73，`[原型未迁移]`）；③ `wb_render::audio` 真后端（kira/bevy_kira_audio）与资产管线（AUD-T02–T05/T13/T14 等）尚未实现/实测，不据其数据层基准推断整机音频指标；④ `AUDIO_PLAN.md` v1.0 未含 AA-xx，是否采纳以主进程裁决为准；⑤ 未逐条核验 19 个专题原文与 7 分册（非本组范围）。
