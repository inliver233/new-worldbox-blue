# 内容与 UI 文本审校（`content-ui-strings-audit`）

> 任务：`content-ui-strings-audit`（内容/UI 文本审校子进程；V0 第一屏/HUD/观察器/编年史/神力面板文本与 i18n 键；U40 可玩/画面；D42 MVP）。
> 交付：本报告 + `content-ui-strings-audit-SUMMARY.md` + `synthesis/blueprint/data/ui_strings.sample.ron` + `synthesis/blueprint/INBOX.md` 追加 1 条。**仅写这 4 个参考项目文件；`E:/新worldbox项目调查/game` 全程只读，未改任何文件、未做 git 写操作、未访问 `repos/`。**
> 快照：`game` main `b0eeaf6`（`merge(v0): V0-01 wb_api contract increment …`，2026-12-18 00:01 左右；审计期间 main 从 `1f5be7e`→`96a9a4a`→`b0eeaf6` 推进，收尾时又前进到 `9a12f0e`（仅 M-14 哈希单源/巡检修复，`wb_sim`/`wb_app`/`content` 文本面未变））。**本文所有「main」结论以 `b0eeaf6` 为准**；对未合分支的核对一律注明分支名/tip（`feat/v0-12-hud-panels`/`feat/i5-first-screen`、`feat/i6-powers-handlers`、`feat/v0-06-fauna-behavior`、`feat/v0-17-chronicle-feed`、`feat/v0-04-content-bundle`、`feat/content-registry-addendum`、`feat/i6-fonts-ui-assets`）。**V0 口径**：D42/D43 已裁「V0/M9 只做最少提示 + 最小键位；完整英文/伪本地化/无障碍全套归 V0b→V1」（`FHE_ONBOARDING_SPEC.md` §0.0），因此本文把 **中文可读、不显示裸 key/豆腐块** 定为 V0 硬门，英文补齐多数归 P1。

---

## 0. 结论摘要

**一句话**：`content/` 与部分代码里**已有相当数量的中文文案**（`onboarding.ron` 全量 12 步 / 52 神力 tooltip / 50 帮助 / 20 toast / 12 叙事模板均 **zh+en**；`lore/*` 13 域 122 条全部有 **name_zh**；`buildings/tech/jobs` 各 12 条有 `name_zh`；`wb_api::view` 已有 12 条动作 + 15 条原因的**中文**表），但**全仓没有一个可加载的本地化表（`lang/zh_cn.ron` / `en.ron`），没有 `loc` 键解析器，也没有 `OnboardingPack` 等文件的 Rust schema**——`content/` 大量条目只存 `loc: "<type>.<id>"` 间接键，运行时**找不到显示名**；物种 0/101、群系 0/26、物品 0/16 有名称；第一屏分支只有 57 条**英文** key；编年史 59 条模板只在未合分支且仅中文。结果是「**有数据、无表；有 zh、无 en；有 key、无解析**」。

**计数（P0/P1/P2）**：**P0 × 7、P1 × 10、P2 × 6**（明细见 §5）。
**V0 最小键集估算（8 页 + toast/提示条）**：**373 键**；其中 `content` 当前**直接可用双语 72 键**（toast 20 + 叙事 12 + 神力 tooltip 40，其中 40 条因无 schema/loader **尚不可达**）、**仅单语或仅在未合分支 118 键**、**完全新增 183 键**（分类、拒绝原因、观察器字段/枚举、存读档/错误、快捷键标签、事件分类等）。
**建议样本**：`synthesis/blueprint/data/ui_strings.sample.ron`，**327 键 zh/en**（`existing_content` 44 / `existing_code_zh` 27 / `existing_branch` 47 / `new` 209），逐键标注 `status` 与 `provenance`。

**最关键的 3 个事实**：
1. `content/powers.ron` 的 52 条神力**没有 name/desc**，只有 `loc: "power.<id>"`；全部 52 条中文名/英文名/描述/tip/warn 在 `content/onboarding.ron` 的 `power_tooltips`（51 条 + 1 条 `optional_power_tooltips`），但 `wb_data` **没有 `OnboardingPack` 类型**，`content/onboarding.ron` 不在 `wb_data::load_dir` 的加载范围内；且 main 上 `wb_sim::powers` 尚未合入（52 条 `PowerMeta.name_zh` 仅在 `feat/i6-powers-handlers`）。因此 main 上「52 神力按钮显示名」**链路上三处断开**。
2. 101 个物种**全部只有 `loc: "creature.<id>"`**，`content/` 内没有任何物种名称表（zh 0/101、en 0/101）；汉字名与英文名散落在蓝图 `CONTENT_BESTIARY_EXPANDED.md`（189 条 `中文名 / English` 列）、`content/tools/author/data_creatures.mjs`（仅 batch1 41 条 `zh:`）与 `game/content/creatures/*.ron` 头注释（如 `斑鹿 (deer)`）。**不补名称表，观察器/图鉴/提示条/编年史里所有物种只能是 id 或空。**
3. 唯一存在的「11 屏 i18n」是 `feat/v0-12-hud-panels`/`feat/i5-first-screen` 的 `crates/wb_app/src/ui/i18n.rs`：**57 条 key，全部英文，无中文**（`LANG = "en"`，注释说中文字体/本地化表未落盘）；`screens/mod.rs` 里还有硬编码英文（`1X`/`2X`/`4X`、`SEED {} SIZE {} STYLE {} LAND {}P`、`POP`/`ENT`/`DC`），且倍率写的是 1/2/4（规范为 1/2/5/10）。main 上 `wb_app` 只有 `DemoWorld` 占位，窗口标题硬编码 `新世界盒 wb_app (I5 wb_render)`。

---

## 1. 盘点方法与范围

- **读**：`GAME_DEV_REQUIREMENTS.md` §1（UI-SCR-01…31，重点 UI-SCR-01/02/03/04/05/06/09/12/15/17）、§3 ART（ART-19 图标/ART-30 字体/ART-36 字形覆盖）、§5 PLY-01/02/13/14/17/24/25、§8.6–8.7（D42/D43 MVP 分级）；`FHE_ONBOARDING_SPEC.md`（§0.0、§1.3 各段玩家所见/失败信号、§2 ONB-01…12 文案、§4 FHE-T）；`CONTENT_ONBOARDING_TUTORIAL.md` §5.8（12 个 `RefuseReason` 文案/key）、§6.2（29 键位）、§7（20 toast + 12 叙事模板）、§8（本地化 key 规范与长度上限）。
- **只读 `game` 仓**：`content/` 138 个 `.ron`（150 文件含 tools/README）逐类统计；`crates/wb_api/src/{view,power,session,chronicle,ui,content,ids}.rs`；`crates/wb_sim/src/{ai/rules.rs, ai/utility.rs, life/*, story/*, wx/*, session/host.rs, session/view_source.rs}`；`crates/wb_app/src/{lib,main}.rs`；`crates/wb_save/src/error.rs`；`crates/wb_data/src/{schema/*, validate.rs, lib.rs}`；`crates/wb_render/src/audio/{table.rs,cue.rs}`；`docs/{V0_01_WBAPI_CONTRACTS_REPORT.md, I6_CONTENT_REPORT.md…}`；`content/README.md`（偏差清单 D-01…D-21）。
- **只读核对未合分支（git show，不 checkout）**：`feat/v0-12-hud-panels` 与 `feat/i5-first-screen`（`wb_app/src/ui/i18n.rs`、`screens/mod.rs`、`state.rs`、`ui/mod.rs`）、`feat/i6-powers-handlers`（`wb_sim/src/powers/registry.rs`、`handlers.rs`）、`feat/v0-06-fauna-behavior`（`wb_sim/src/fauna/{state,events,view}.rs`）、`feat/v0-17-chronicle-feed`（`wb_sim/src/chronicle/{templates,recorder}.rs`）、`feat/v0-04-content-bundle`（`wb_sim/src/content/*`）、`feat/content-registry-addendum`（`content/registry.ron` 94 状态 + 2 别名）、`feat/i6-fonts-ui-assets`（`assets/ui/ui_text_corpus.txt`、`theme.ron`、`README.md`）。
- **方法**：Node 脚本做括号配平的条目切块统计（不是正则扫全文），逐类型统计 `loc`、`name_zh`、`name_en`、`text_zh`、`text_en` 出现数；对 52 神力做 4 方 id 集合比对（`powers.ron` / `onboarding.ron` / 分支 `registry.rs` / 12 示范 handler id）与名称比对；对 59 编年史模板解析 `DEFAULT_TEMPLATES`。
- **不做什么**：未运行 `cargo test`/构建；未改 game 仓；未访问 `repos/`；未对蓝图正文做回填（只给建议）。

---

## 2. 现有文本盘点（每个内容类型是否有 zh / en 名称与描述）

> 口径：`loc` = 间接本地化键（无同表文案时运行时无法显示）；`内联 zh/en` = 文件内直接可读字段；`代码表` = Rust `&'static str` 表。统计为 `content/` 现状（main `b0eeaf6`，`content/` 已合 main）。

### 2.1 总表

| 类型 | 条目数 | `loc` 键 | zh 名称/描述 | en 名称/描述 | 来源（文件:行） | 结论/缺口 |
|---|---:|---:|---|---|---|---|
| 物种 `CreatureDef` | **101**（batch1 41 + batch2 60） | 101/101 `creature.<id>` | **0/101**（名称只在蓝图/作者脚本/注释） | **0/101** | `content/creatures/batch1/01_deer.ron:7,10`、`batch1/41_person.ron:7-10`；`content/tools/author/data_creatures.mjs:19`（41 条 `zh:`）；`CONTENT_BESTIARY_EXPANDED.md:131`（189 条 `中文 / English`） | **P0**：无名称表；观察器/图鉴/提示条/编年史 `{species}`/`{predator}` 只能显示 id |
| 神力 `PowerDef` | **52**（41 + E10 + nuclear） | 52/52 `power.<id>` | 文件内 **0/52**；`onboarding.ron` tooltip **52/52**（name/desc/tip，warn 28 条非空） | 文件内 **0/52**；`onboarding.ron` **52/52** | `content/powers.ron:9,22…`；`content/onboarding.ron:319-773`；分支 `crates/wb_sim/src/powers/registry.rs:154+`（52 条 `name_zh`） | **P0**：52 名只在 `onboarding.ron`，无 schema/loader；main 无 registry |
| 群系 `BiomeDef` | **26**（16 陆 + 10 水/冰/湿地） | 26/26 `biome.<id>` | 文件内 **0/26**；蓝图 03 §4.10 表 26/26 中文名 | **0/26**（蓝图表有英文括注） | `content/biomes.ron:8-11…`；`草案 03-世界生成与地形.md:712-738`；`CONTENT_WORLD_LORE.md:103-133` | **P0**：无名称表；HUD/图层/图例/百科群系名 |
| 商品 `GoodDef` | **16** | 16/16 `item.<id>` | 文件内 **0/16**；蓝图 `CONTENT_BUILDINGS_ITEMS_TECH.md:139-165` 有 16 商品中文 | **0/16** | `content/goods.ron:7-22` | **P0**（V0 只在经济/观察器/百科间接用；可先补） |
| 配方 `RecipeDef` | **12** | **0/12** | 0/12（id 自身即名称） | 0/12 | `content/recipes.ron` | P1：无 `loc`、无名称；仓库/制作面板列名 |
| 建筑 `BuildingDef` | **12** | 12/12 `bld.<id>` | **12/12** `name_zh` | **0/12** | `content/buildings.ron:14,25…` | P1（en 缺）；zh 可用但无 schema 未加载 |
| 科技 `TechDef` | **12** | 12/12 `tech.<id>` | **12/12** `name_zh`（部分带 `names` 种族变体） | **0/12** | `content/tech.ron:15-…` | P1（en 缺 + 未加载） |
| 职业 `JobDef` | **12** | 12/12 `job.<id>` | **12/12** `name_zh` | **0/12** | `content/jobs.ron:13-…` | P1（en 缺 + 未加载） |
| 天气 `WeatherDef` | **13** | 0/13（用 `id`） | **13/13** `name`（晴/多云/…/沙尘暴） | **0/13**（`id` 英文=存档名，不是显示名） | `content/weather.ron:17-29`；`wb_sim/src/wx/params.rs:20-35`（`WeatherKind::name` 英文 id） | P1：天气显示名仅 zh、无 loc；与 v0-17 `label_zh` 用词漂移（见 §4） |
| 灾害 `HazardKindDef` | **14**（+9 参数类/2 event 类） | 0/14 | `name` 为英文 CamelCase（`Earthquake`…），`note` 是中文备注非显示名 | `name` 14/14 英文标识符 | `content/hazards.ron:15-28`；`wb_sim/src/wx/params.rs:752-766` | P1：无 `name_zh`；中文名在 v0-17 `recorder.rs:707-720`（地震/海啸/…） |
| 物种谱系 `_lineage` | 101 | — | 0 | 0 | `content/species/_lineage.ron` | P2：仅 `note` 中文说明 |
| 规则 `RuleFile` | 96 + 8 模板 | — | 规则无名称（只有 id `r01_…`） | 无 | `content/rules/*.ron` | P2：调试/规则浏览器可只显示 id |
| 状态效果（registry） | **94 + 2 别名**（main 39） | — | **0/94** | **0/94** | main `content/registry.ron:13`（39）；`feat/content-registry-addendum:content/registry.ron:13`（94+2）；蓝图 `CONTENT_ABILITIES_EFFECTS.md` §3（92 条中文名）；`abilities_effects.sample.ron`（30 条 `loc: status.<id>`） | **P1（样本/V1 需求；V0 观察器若要显示状态必须补）**：main 无 `status_effects.ron` 定义文件 |
| `onboarding.ron` 教学 | 12 步 | — | **12/12** title/body/hint/done/skip | **12/12** 同 5 字段 | `content/onboarding.ron:66-261` | 已有双语；无 schema/loader |
| `onboarding.ron` 神力 tooltip | 52（51+1） | — | **52/52** name/desc/tip；warn 28/52 | **52/52** 同 4 字段 | `content/onboarding.ron:319-773` | 已有双语；无 schema/loader |
| `onboarding.ron` 键位 | 29 动作 + 8 鼠标 + 5 触控 | — | **0**（只有 id + keys） | **0** | `content/onboarding.ron:262-314` | P1：无动作标签（帮助/设置/重绑页要） |
| `onboarding.ron` 帮助 | 8 节 50 条 | — | 节名 **8/8**；条目 `title_zh` 50/50、`body_zh` 50/50 | 节名 **8/8**；`title_en` **0/50**（缺！）、`body_en` 50/50 | `content/onboarding.ron:776-847` | P1：`title_en` 全缺（有 `title_key` 可补） |
| `onboarding.ron` toast 模板 | 20（6 类） | — | **20/20** | **20/20** | `content/onboarding.ron:850-871` | 已有双语（V0 可用；缺 schema/loader + 与真实 `Fact` 映射） |
| `onboarding.ron` 叙事模板 | 12 | — | **12/12** | **12/12** | `content/onboarding.ron:875-888` | 同上 |
| lore 13 域 | 122 条（era 7 / race 12 / faith 12 / deity 14 / blessing 12 / festival 8 / myth 8 / doom 5 / story_pattern 10 / chron_template 8 / name_base 8 / origin_myth 6 / power_narrative 12） | — | **全部有 zh 名称/文本**：eras 7、races 12、faiths 12、deities 14（名 + 尊号）、blessings 12、festivals 8、myths 8（名 + 传说）、dooms 5（名 + 预兆）、story_patterns 10、chron_templates 8（`text_zh`）、name_bases 8、origin_myths 6（title+summary_zh）、power_narratives 12、calendar 1（初火历/四季节气） | **仅 races 12/12 有 `name_en`**；其余 **0** | `content/lore/*.ron`；`content/lore/races.ron:14`；`lore/constants.ron:13-18` | P1（en 全缺）；zh 可用但无 schema 未加载 |
| UI 语料 `ui_text_corpus.txt` | 411 去重汉字/符号 | — | 中文词表（**不是 key→文案表**） | — | `feat/i6-fonts-ui-assets:assets/ui/ui_text_corpus.txt:1-21` | 只用于字形覆盖/字体子集，不能当 i18n 表 |
| 第一屏 i18n 表 | **57 key** | — | **0** | **57/57 英文** | `feat/v0-12-hud-panels:crates/wb_app/src/ui/i18n.rs:9-100` | P0（V0 中文）：全英文、`t()` 为函数表、不读 RON |
| 观察器代码表（动作/原因/动画） | 12 / 15 / 8 | — | **12/12 动作 + 15/15 原因**（zh）；动画无 zh | 0（有 12/15/8 稳定英文 key） | `crates/wb_api/src/view.rs:276,281,335,353,407`（V0-01 合入 main） | 中文已有；**无 en 表**；`wb_sim::fauna` 编码分支与之一致 |
| wb_sim 事件枚举 | `EventCategory` 32 / `EventKind` 144 | — | **0**（只有 32 类中文 doc 注释 + v0-17 `label_zh` 27 条） | 144 个 `as_str()` 英文标识符 | `wb_sim/src/story/event.rs:184,336,419,860` | P0/P1：编年史筛选/分类标签无名称表 |
| 生活事件 `LifeEventKind` | 16 | — | 0 | 16 个 `name()` 英文 | `wb_sim/src/life/events.rs:37,143` | P1：编年史/观察器「经历」分类 |
| 死因 `DeathCause` | 16+ | — | 0 | 无稳定字符串（Debug 枚举） | `wb_sim/src/life/health.rs:173` | P1：观察器/个人传「死于 {cause}」 |
| AI 规则效果/标志/特质/标签 | effects 11 / flags 13 / traits 8 / tags 16 / rule_tags 16 | — | 只在 Rust doc 注释里有中文 | 无稳定字符串表（位掩码） | `wb_sim/src/ai/rules.rs:66-210,784,865` | P2：调试/规则浏览器（非 V0 面板） |
| 音频 cue 表 | 270（ui_ 24、pwr_ 56…） | — | 0（`caption` 只 bool，无字幕文本） | cue id 英文（`ui_confirm` 等） | `wb_render/src/audio/table.rs:452-751`（UI 24 条） | P2：字幕（AUD-21）无文本表；toast `sound` 字段引用的 `ui_notify` 等均存在 |
| 错误诊断 | `LoadError` 8 类 + `InvalidKind`；`ContentDiagnostic` E-* 46 + W-* 18；`SessionError` 5 | — | **0**（`Display` 全英文；`ContentDiagnostic.message` 混合中英） | 英文 | `wb_save/src/error.rs:71-107`；`wb_api/src/session.rs:253-288`；`wb_data/src/validate.rs:122,245-281` | P1：存档面板/启动错误提示需人话映射 |

> 计数来源：§9 证据索引；物种/文明等统计由括号配平切块脚本得到（`name_zh: "..."`、`name_en:`、`text_zh:`、`text_en:`、`loc:` 出现数）。

### 2.2 物种（101）细项

- 每个 `CreatureDef` 的 `loc` 统一为 `creature.<id>`（如 `content/creatures/batch1/01_deer.ron:10`），**没有中文名/英文名/描述字段**。
- 名称来源可用：`CONTENT_BESTIARY_EXPANDED.md:131` 起 189 条总表 `中文名 / English`（101 个 content 物种均在其中，含 batch2 60 条，如 `merfolk 鱼人 / Merfolk`、`mimic 拟态怪 / Mimic`、`sandworm 沙虫 / Sandworm`）；`content/tools/author/data_creatures.mjs:19` 起 batch1 41 条 `zh`；`game/content/creatures/batch1/NN_<id>.ron:2` 注释（如 `[1] 斑鹿 (deer)`）；batch2 文件头注释（如 `[2] 拟态怪`，需抽查；以总表为准）。
- 建议正式落盘格式：`content/lang/zh_cn.ron` / `en.ron` 的 `LocTable`（见 §6），键：
  - `creature.<id>.name`、`creature.<id>.plural`（可选）、`creature.<id>.desc`（可选，V1 图鉴）。
  - 示例：`creature.deer.name = 斑鹿 / Deer`、`creature.person.name = 人 / Person`。
- 风险：物种 `loc` 只到 `creature.<id>`（前缀），没有 `.name` 后缀；而 `wb_api` 的 `LocaleKey` 文档写 `creature.<id>.name/plural/desc`（`crates/wb_api/src/content.rs:65`）。**必须约定派生规则**（`<loc>.name`）并在 loader 统一，否则 `creature.deer` 找不到 key。

### 2.3 神力（52）细项与 12 示范神力

- `content/powers.ron` 52 条只有 `id/loc/kind/base_radius/max_radius/default_strength/cost_faith/cooldown_ticks/params/tags`（`PowerFile` 头注释 `content/powers.ron:1-6` 明说「name/icon/enabled 见 content/onboarding.ron PowerTooltip」）。
- `onboarding.ron` 的 52 条 `PowerTooltip`：`name_key/name_zh/name_en/desc_key/desc_zh/desc_en/tip_key/tip_zh/tip_en/warn_key/warn_zh/warn_en/danger/icon/v0_demo/...` 全部齐备（`name/desc/tip/warn` 分别 52/52/52/52 字段；warn 非空 28 条 = danger ≠ none 的 28 条；`v0_demo: true` 17 条：`rain, lightning, fire, quake, volcano, tsunami, spawn_person, spawn_tribe, spawn_herd, spawn_tree, spawn_building, summon_myth, heal, harm, fund, mediate, undo`）。
- 12 示范神力（`feat/i6-powers-handlers` `handlers.rs` + `registry.rs`）：`raise / lower / rain / lightning_storm / fire / quake / meteor / spawn_person / heal / bless / curse / cancel_hazard`——**全部**能在 `content/powers.ron`、`content/onboarding.ron`（tooltips）与分支 `registry.rs` 找到对应（52/52/52/52 四集合两两一致，0 缺 0 多）；分支 `registry.rs` 的 52 条 `name_zh` 与 onboarding `name_zh` **0 条差异**。
- 12 示范神力名称（onboarding 权威）：抬升/Raise、下沉/Lower、降雨/Rain、雷暴/Thunderstorm、引火/Ignite、地震/Earthquake、陨石/Meteor、降生/Spawn Person、治愈/Heal、祝福/Bless、诅咒/Curse、消灾/Cancel Hazard。
- 分类：onboarding `category` 计数 `terrain 6 / weather 10 / cataclysm 14（含 nuclear）/ life 12 / faith 6 / control 4`；`group` 计数 `A 6 / B 10 / C 13 / D 12 / E 10 / optional 1`；分支 `PowerCategory` 6 类 `name_zh`：地形/天气/灾变/生命/信仰/控制（`registry.rs:76-83`）；`content/powers.ron` 的 `kind` 是 5 枚举（`Terrain/Weather/Disaster/Life/Divine`，`content/README.md` D-08）。**6 类 UI 分组名没有 `ui.power.category.*` key，且「生命」vs「生物·文明」vs「生物」用词不一致（见 §4）。**
- `content/lore/power_narratives.ron` 另有 12 条 `PowerNarrativeDef`（`power, name_zh, miracle_key, curse_key, …`）：抬升、降雨、落雷、干旱、地震、火山、瘟疫、降生、启智、治愈、召神话生物、祝福——与 onboarding 同名 id 的 `name_zh` 对得上（`lightning=落雷`、`inspire=启智`、`summon_myth=召神话生物` 等）；仅 12/52 覆盖。

### 2.4 群系（26）/ 商品（16）/ 配方（12）/ 建筑·科技·职业（各 12）

- **群系**：`content/biomes.ron` 26 条仅 `id, loc: "biome.<id>", tags, temp_c, moisture, elevation_m, forage`；`rocky_wasteland` 置首（`biomes.ron:8-11`）。蓝图 03 §4.10（`草案/03-世界生成与地形.md:712-738`）有 26 条 `English（中文）`：RockyWasteland 岩荒、Meadow 草甸、Grassland 草原、Savanna 稀树草原、Badlands 荒漠、Desert 沙漠、Grove 疏林、Forest 阔叶林、Rainforest 雨林、Pine 针叶林、Tundra 苔原、Beach 沙滩、Plateau 高原、Mountain 山地、Alpine 高山、Volcano 火山、ShallowSea 浅海、DeepSea 深海、Reef 珊瑚礁、Stream 溪、River 河、Falls 瀑布、Pond 塘、Lake 湖、Ice 冰面、Swamp 沼泽。**注意**：`CONTENT_WORLD_LORE.md:103-133` 的 26 表含 `estuary 河口`、不含 `rocky_wasteland`；03 §4.10 已裁「`estuary` 归 `shallow_sea` + `BRACKISH`、`rocky_wasteland` 为第 26 个 BiomeId」——**文案表必须用 03 §4.10 的 26 名单**，否则会多一条无主 `estuary`、少一条 `rocky_wasteland`。
- **商品**：`content/goods.ron` 16 条只有 `id, loc: "item.<id>", tier, category, base_value, stack_max, tags`；中文名在 `CONTENT_BUILDINGS_ITEMS_TECH.md:139-165`（谷物 面粉 面包 生肉/肉 鱼 皮革 原木 木板 石块 矿石 锭 工具 武器 布 币 奢侈品），英文可直译。`loc` 前缀 `item.<id>`，同样缺 `.name` 后缀约定。
- **配方**：12 条只有 `id/facility/inputs/outputs/work_ticks/spoil_ticks/tags`，无 `loc`/`name`；V0 可不显示（隐藏或显示 id），V1 再补 `recipe.<id>.name`。
- **建筑/科技/职业**：各有 `name_zh` + `loc: "bld|tech|job.<id>"`；**无 `name_en`、无 desc、无 schema（wb_data 尚未定义 `BuildingsPack/TechsPack/JobsPack`）**。V0 顶栏「建筑完工+在建」若显示建筑名，需要 `BuildingDef.name_zh` 的加载链（或先显示计数不显示名单）。

### 2.5 天气（13）/ 灾害（14）

- `weather.ron`：13 条 `WeatherDef(id, kind, name, …)`，`name` 为中文简称（晴/多云/阴/雾/雨/雪/暴风雪/雷暴/大风/干旱/寒潮/热浪/沙尘暴）；无 `loc`、无 en 显示名。
- `hazards.ron`：14 条 `HazardKindDef(code, name, in_list, param_class, note)`；`name` 是英文 CamelCase 标识符（Earthquake…Wildfire），`note` 为中文机制备注（非显示名）；`Blight`/`Wildfire` `in_list: false`（Blight 预留 v1，Wildfire 仅 Cue 投影）。
- `wb_sim/src/wx/params.rs` 的 `WeatherKind`(0..12)/`HazardKind`(0..13) 只有英文 `name()`/`id`；中文标签在 `feat/v0-17-chronicle-feed` 的 `chronicle/recorder.rs:587-603`（晴朗/多云/阴天/大雾/降雨/飞雪/暴风雪/雷暴/大风/干旱/寒潮/热浪/沙尘暴）与 `:707-720`（地震/海啸/洪水/火山喷发/龙卷风/飓风/陨石天降/瘟疫/蝗灾/雪崩/山体滑坡/大旱/…），**不是主表、无 en、且与 `weather.ron` 的 `name` 存在用词漂移**（如 晴 vs 晴朗、雨 vs 降雨、雾 vs 大雾、雪 vs 飞雪）。
- 结论：天气/灾害名需要一张权威双语表 `weather.<id>.name` / `hazard.<id>.name`，由内容/代码共用。

### 2.6 lore（13 域 122 条）

| 域 | 条数 | zh | en | 备注 |
|---|---:|---|---|---|
| eras | 7 | `name_zh` 7 | 0 | 石器时代… |
| races | 12 | `name_zh` 12 + 文化/社会描述 | **`name_en` 12/12** | 唯一自带英文名的域（炉民/Hearthfolk…） |
| faiths | 12 | `name_zh` 12 | 0 | 炉火先祖教… |
| deities | 14 | `name_zh` 14 + `epithet` 尊号 14 + `symbol` 14 | 0 | 灶母·薪媪… |
| blessings | 12 | `name_zh` 12 | 0 | 灶火之佑… |
| festivals | 8 | `name_zh` 8 | 0 | 火种迎新… |
| myths | 8 | `name_zh` 8 + `legend_zh` 8 | 0 | 赤龙、海怪、鹏… |
| dooms | 5 | `name_zh` 5 + `omen_text_zh` 5 + `counterplay` 中文串 | 0 | 诸神黄昏… |
| story_patterns | 10 | `name_zh` 10（`text_key: story.*`） | 0 | 无名者崛起…（故事卡文案本体缺：`text_key` 无对应模板表；20 模式名词是中文，模板句未落盘） |
| chronicle_templates | 8 | `text_zh` 8（`key: chron.*`） | 0 | 只有 8 条（蓝图 LORE §5.3 27 条中的 8 条），且 `key` 与 v0-17 27 条显式模板**不重叠**（见 §4） |
| name_bases | 8 | `name_zh` 8 + 音节/词素 | 0 | 命名数据，非 UI 直接显示 |
| origin_myths | 6 | `title` + `summary_zh` 6 | 0 | 火种说… |
| power_narratives | 12 | `name_zh` 12 + `miracle_key`/`curse_key` | 0 | 12/52 神力代表 |
| constants/calendar | 2 | `name_zh`（初火历）+ `seasons: [春耕,夏长,秋收,冬藏]` + 中文 `note` | 0 | 历法/季节显示名来源 |

- 结论：lore 中文名**齐全**（122 条），但 **en 仅 12 条（races）**；`wb_data` 对 lore 无 Rust schema（`content/README.md` D-11）；V0 必须的只有 `calendar` 季节名（可先用 `ui.season.*` 或 `春/夏/秋/冬`）与 `myths` 8 条名称（`summon_myth` / 神话提示）、`dooms` 5 条名称（末日预兆 toast）、`deities` 14 条（信仰/神迹 toast `{deity}`）。这些 `{deity}`/`{myth}`/`{doom}` 占位在 V0 toast（`toast.faith.curse`、`toast.myth.summoned`、`toast.myth.doom_omen`）中**会直接用到**——没有双语文案表时，toast 里只能拼 id。**这是一个被忽视的 P0 级联动**：toast 模板本身已有 zh/en，但占位填充 `{myth}`/`{deity}`/`{doom}`/`{place}`/`{hazard}`/`{power}` 的显示名来源分散在 lore/onboarding/代码表，未接通。

### 2.7 `onboarding.ron`

- 规模：`schema_version 1`、`pack_id "core_onboarding_v1"`、`locale_default "zh_cn"`、`locales ["zh_cn","en","qps_ploc"]`；`world_preset`（初火界 / 1024 / 3271 / 火种）；`string_budgets`（zh 长度上限与伪本地化 1300‰）；`tutorial_steps 12`；`keymap.actions 29` + `mouse 8` + `touch 5`；`power_tooltips 51` + `optional_power_tooltips 1`；`help_sections 8`；`help_entries 50`；`toast_templates 20`；`narrative_templates 12`（`content/onboarding.ron:22-889`）。
- 双语完整度：教学 12 步 5 对字段全 12/12；tooltip 52/52 的 name/desc/tip 双语 + warn 28 条双语（空串 24 条）；帮助节名 8/8 双语；帮助条目 `title_zh` 50/50、`body_zh` 50/50、`body_en` 50/50——**`title_en` 0/50（缺）**；toast 20/20 双语；叙事 12/12 双语。
- **不可加载**：`wb_data` 没有 `OnboardingPack` schema（`content/README.md` 3.4 与 D-13 明说「未 schema 化」）；`wb_data::load_dir` 不识别此文件（`E-UNREAD-FIELD`/`W-UNKNOWN-FILE` 域）。**当前没有任何 Rust 代码读取它**。
- 键名规范（蓝图 ONB 稿 §8.1）：教学 `ui.onboarding.step.NN.{title,body,hint,done,skip}`；神力 `power.<id>.{name,desc,tip,warn}`；帮助 `help.<section>.<item>.{title,body}`/`help.<section>.name`；toast `toast.<category>.<event>`；叙事 `log.<category>.<event>`；拒绝 `ui.refuse.<reason>`；快捷键 `keymap.<action>`/`ui.key.<action>`。`onboarding.ron` 的 key 命名与此一致（`title_key` 等），但帮助稿里另一处示例（§8.1 表）写 `help.basics.camera.title`——实际条目是 `help.basics.camera` 的 `title_key: "help.basics.camera.title"`，一致。

### 2.8 代码内的枚举/显示名表（main + 分支）

| 位置 | 内容 | zh | en | 备注 |
|---|---|---|---|---|
| `wb_api/src/view.rs:276-299` | `ACTION_KEYS[12]` / `ACTION_LABELS_ZH[12]` | 12/12：静止/移动/觅食/进食/逃跑/追击/攻击/休息/繁殖/死亡/回家/工作 | 只有 key | V0-01 已合 main；越界回退 `未知`/`unknown` |
| `wb_api/src/view.rs:335-356` | `REASON_KEYS[15]` / `REASON_LABELS_ZH[15]` | 15/15：无特殊原因/饥饿/吃饱/附近有捕食者/…/安全 | 只有 key | 同上 |
| `wb_api/src/view.rs:407-409` | `ANIM_KEYS[8]` | 无 zh | key：idle/walk/flee/eat/attack/rest/breed/die | 动画状态，不显示给玩家 |
| `wb_api/src/view.rs:198-226` | `EntityExtView` 字段 | — | — | 观察器数据源；含 `name_key`/`needs[4]`/`health_q12`/`sex`/`age_years`/`species`；`WorldView::resolve_name` 默认 `None`（`view.rs:514`），main 无实现（V0-05/06 未合） |
| `wb_sim/src/ai/rules.rs:132-155` | `effects` 11 个状态位 | doc 中文 | 只有常量名 | 与 94 状态表不同（这只是规则 DSL 的位掩码子集） |
| `wb_sim/src/life/events.rs:37,143` | `LifeEventKind` 16 | 0 | `name()` 16 个英文 key | 编年史映射用 |
| `wb_sim/src/life/roster.rs:67,100,111,162,194` | `Where`/`Presence`/`Sex`/`LifeStage`/`Activity` | 0 | 无字符串（枚举） | 观察器「位置/性别/成长阶段/活动」无显示名表 |
| `wb_sim/src/life/health.rs:93-330` | `WoundKind`/`DamageCause`/`EnvKind`/`HazardKind`/`DeathCause`/`DiseaseKind`/`LedgerColumn` | 0 | 无字符串 | 「死于 {cause}」无文案 |
| `wb_sim/src/life/relations.rs:30` | `RelKind` 8（Kin/Parent/Child/Sibling/Spouse/Friend/Rival/Mentor） | 0 | 无字符串 | 观察器「亲属」关系种类 |
| `wb_sim/src/life/needs.rs:78` / `ai/utility.rs:60,261,489` | `NeedKind`(8/6)、`CandidateKind`(8)、`ReasonCode`(7) | 0 | 英文 `name()` | 需求槽位/效用理由；`EntityExtView.needs` 用 4 槽约定（饥饿/体力/社交/安全） |
| `wb_sim/src/wx/params.rs:20,752` | `WeatherKind` 13 / `HazardKind` 14 | 0（main） | `name()` 英文 id | zh 标签仅在 `feat/v0-17-chronicle-feed` recorder |
| `wb_sim/src/wx/hazard.rs:52` | `HazardPhase` 7 | 0 | 英文名 | 灾害 FSM 阶段（toast/提示条「预警/活跃」） |
| `wb_sim/src/ai/rules.rs:784,865` | `Intent` 14 / `JobKind` 17 | 0 | 英文 `name()` | 动作/意图体系与 `ACTION_*` 12 条是**两套**（见 §4.3） |
| `wb_sim/src/story/event.rs:184,419` | `EventCategory` 32 / `EventKind` 144 | 0（doc 注释中文 + v0-17 27 条 `label_zh`） | `as_str()` 英文 | 编年史分类/事件名 |
| `wb_render/src/audio/table.rs` | 270 cue id | 0（无字幕文本） | 英文 id | 24 条 `ui_*`、56 条 `pwr_*` |
| `wb_save/src/error.rs:71-160` | `LoadError` 8 变体 + `code()` | 0 | 英文 | 存档面板错误文案要人话映射 |
| `wb_data/src/validate.rs:245-281` | E-* 46 码 + W-* 18 码 | message 混合 | 英文 | 启动/Mod 诊断 |

- **`feat/v0-06-fauna-behavior`**：`FaunaAction` 12 与 `FaunaReason` 15 的 `name()` 与 `wb_api` 的 `ACTION_KEYS`/`REASON_KEYS` 逐项同名（idle/move/forage/eat/flee/hunt/attack/rest/breed/die/go_home/work；none/hungry/…/safe）；`EntityExtView` 在 `fauna/view.rs` 填充。`FaunaEventKind` 6 个（spawned/born/died/predation/ate/migrated）、`FaunaDeathCause` 3 个（starvation/predation/old_age）无 zh 表。
- **`feat/v0-17-chronicle-feed`**：`SimChronicle` 实现 `ChronicleView`；`TemplateTable` 含 **59 条内置模板（27 条显式 + 32 条分类兜底）**，全部只有 `text_zh`（无 `text_en`），`key` 为 `chron.*`（可被内容覆盖）；`template_id` 28 个常量（4 世界/聚落 + 18 生命 + 2 神力 + 4 天气灾害，任务口径「28 种」）；`recorder.rs` 的 `label_zh` 覆盖 `ChronicleGroup` 7、`ChronicleEventKind` 27、`WeatherKind` 13、`HazardKind` 14、`RefuseReason` 12（`越界/需在陆地/…/此刻不可行/未知原因`）、`sex` 等；`FALLBACK_TEXT = "（无记载）"`。**该分支未合 main（main `b0eeaf6` 无 `SimChronicle`、无 `wb_sim/src/chronicle*`）**。
- **`feat/v0-12-hud-panels` / `feat/i5-first-screen`**：`ui/i18n.rs` 57 key（`menu.*` 11、`new.*` 11、`style.*` 4、`loading.*` 5、`hud.*` 14、`season.*` 4、`unit.*` 3 等，`ALL_KEYS` 单测校验无漏配）；`screens/mod.rs:234` 摘要 `"SEED {} SIZE {} STYLE {} LAND {}P"`（截图里出现错字 `LAND 52P` 而非 `52%`）、`:454-466` 速度按钮 `"1X"/"2X"/"4X"`（应为 1/2/5/10 与键 1/2/3/4）、`:311` 加载步骤名来自 `wb_world` 的英文 step 名并 `to_ascii_uppercase()`、`:363` 顶栏 `{size} {style_label}`、`:771-772` 单测断言 `POP 48`/`ENT 912  DC 3`。`state.rs:48-61` 的 `WorldStyle::i18n_key()` 返回 `style.*`，`label()` 调 `t(i18n_key())` 取英文显示名（`state.rs:57-59`）——**中文需补 `style.*` 的 zh 文案**。
- **`feat/i6-fonts-ui-assets`**：`assets/fonts/{fusion-pixel-12px.ttf, noto-sans-sc-subset.otf, bitmap8.*}` + `assets/ui/{theme.ron, atlas_ui.*, ui_slices.*, icons.*, ui_text_corpus.txt, preview/hud_mock_1280x720.png}`。`ui_text_corpus.txt` 是「8 个 V0 页面（boot/main menu/new world/HUD/powers/inspector/chronicle/save-load）的 411 个去重汉字/符号」——**它是字形覆盖语料，不是字符串表**；但它列出了 V0 页面应覆盖的词（如「观察 跟随 定位 图层 图钉 投放 人 动物 树 建筑 笔刷 神力 取消 撤销 重做」「检查器 观察器 姓名 性别 年龄 动作 原因 目标 需求 健康 位置 亲属 父母 配偶 子女 兄弟姐妹 经历 所知 事实 信念 证据 返回 下一亲属 不在视野 无目标 空手 未知 无」「存读档 存档 读档 保存 读取 删除 导入 导出 覆盖 自动存档 手动存档 槽位 缩略图 保存时间 大小 校验 损坏 迁移」），可作为 §3 的交叉校验。

### 2.9 编年史模板（两套 + 蓝图第三套）

1. **`feat/v0-17-chronicle-feed` 内置 59 条**（`chron.*`，仅 zh，27 显式 + 32 分类兜底）：如 `chron.birth = "{subject}出生于{place}，{sex}。"`、`chron.death`、`chron.marriage`、`chron.power_used = "神力「#{power}」降于{place}，波及{arg1}处。"`、`chron.power_refused = "神力「#{power}」未成：{reason}。"`、`chron.weather_change`、`chron.hazard_started`、`chron.hazard_ended`、`chron.world_created`、`chron.settlement_founded`、`chron.settlement_abandoned` 等；32 条分类兜底 `chron.cat.life_birth … chron.cat.custom`。占位符：`{subject}/{victim}/{killer}/{a}/{b}/{place}/{year}/{season}/{power}/{weather}/{hazard}/{sex}/{reason}` 等；`{power}` 目前按 **`#{power}` 数字**输出（`args[0]`），**不是神力名**——这是 V0 编年史可读性的一个具体缺陷（见 §3.5/§5 P1）。
2. **`content/lore/chronicle_templates.ron` 8 条**（`chron.realm_founded, chron.leader_changed, chron.dynasty_changed, chron.war_declared, chron.city_fallen, chron.faith_founded, chron.dragon_slain, chron.doom_started`；`text_zh` + `args` 槽类型；无 en）；由 `lore.sample.ron` 抽来，`content/README.md` 注明「wb_data 无 lore Rust 类型」。
3. **蓝图 `CONTENT_WORLD_LORE.md` §5.3 27 条**（键 `chron.realm_founded … chron.taboo`，含 8 条与 content 相同 + 其余 19 条）；另有 13 条 `chron.era.*` 与 5 条 `chron.doom_*` 在正文散见。
- 结论：**三套 key 家族不统一**：v0-17 的 27 条显式 key 与 content 的 8 条**零重叠**（例：v0-17 用 `chron.birth/death/settlement_founded/power_used/…`，content 用 `chron.realm_founded/faith_founded/…`）；V0 编年史面板/toast 要以 v0-17 的 59 条为主线（它覆盖 V0 `WorldCreated/PowerUsed/WeatherChange/HazardStarted/Birth/Death`），但仍需 en 文案与「{power}/{hazard}/{weather}/{reason} 显示名」；content 的 8 条可供 V1 文明叙事。**必须决定主 key 表**，否则同一个 `chron.*` 命名空间会出现两套语义。
4. **`EventCategory` 32 类**（`LifeBirth … Custom`）**无 zh/en 名称表**（中文只在 doc 注释与 v0-17 的 32 条 `chron.cat.*` 兜底句里）；编年史面板筛选 chips 需要 32 个分类名（建议 `event.cat.<snake>`）。**`EventKind` 144 个**只有英文 `as_str()`；V0 不逐个显示 144 个事件类型名（用模板句），但观察器「经历」时间线若要显示事件类型标签，至少需要 V0 用到的子集（`Birth/Death/Marriage/SettlementFounded/PowerUsed/WeatherChange/HazardStarted/…`）。

### 2.10 状态效果 94、错误与音频

- **94 个状态 id**：main `content/registry.ron:13` 只有 39 个 id（`burning…frenzied`）；`feat/content-registry-addendum:content/registry.ron` 扩到 **94 + 2 个过渡别名**（`trample`/`surprise`，deprecated；94 = 蓝图 §3 的 92 + 2 别名），未合 main。**`content/` 没有任何 `status_effects.ron` 定义/名称/描述**；蓝图 `CONTENT_ABILITIES_EFFECTS.md` §3 给 92 条中文名（如 `exhausted 力竭`、`last_stand 背水一战`、`necrosis 坏疽`、`sated 饱食`、`stunned 眩晕`、`panicked 惊慌`、`feared 恐惧`、`slowed 减速`、`blinded 致盲`、`calm 镇定`…），`abilities_effects.sample.ron` 仅 30 条且只写 `loc: "status.<id>"`（`loc` 无 `.name` 约定同前）。**en 名称在 game 仓内 0 条。**
- 观察器若要显示「状态效果」徽章（V0 可选：V0-06 观察器「健康」行只需 health 数值；但 V1 必须），需要 `status.<id>.name` 94 条 + `desc` 94 条（V1）。
- 错误：`wb_save::error::LoadError`（`UnsupportedVersion/ChecksumMismatch/DecodeLimit/Invalid/LedgerMismatch/MigrationFailed/Io` + `code()`）；`SessionError` 5 变体（`InvalidConfig/Content/Generation/Save/Unsupported`）`Display` 为英文模板（`invalid session config: …`）；`ContentDiagnostic` 46 个 E-* 码（`E-PARSE-*`/`E-REF-*`/`E-DUP-ID`/`E-UNKNOWN-FIELD`/`E-RULE-*`/`E-PATCH-*`/`E-LINT-*`/`E-SCHEMA-VERSION`/`E-EXTENDS-*`/`E-VARIANT-*`/`E-STAGE-COVER`）与 18 个 W-* 码；`SimError` 10 变体英文 `Display`。→ 启动屏/存档面板/Mod 诊断需要中文人话映射（至少 `LoadError` 8 类 + `SessionError` 5 类 + 常见 E-* 码；建议 `error.<code>.message` + `error.<code>.hint`）。
- 音频：270 cue（`table.rs`），**无 caption 文本表**（`CueDef.caption: bool`）；`onboarding.ron` toast 的 `sound` 字段引用了 `ui_notify`，`FHE` 提到 `ui_confirm/ui_error/ui_undo/pwr_rain_start/pwr_refuse/ui_notify` 等——已核对 `ui_notify`、`ui_confirm`、`ui_error`、`ui_undo`、`pwr_rain_start` 均存在于 `table.rs`（`ui_*` 24 条见 `table.rs:452-751`；`pwr_*` 56 条从 `:764` 起；**`pwr_refuse` 亦存在（`table.rs:1466`）**；`pwr_rain_start` 存在（无独立 `pwr_rain`）。

---

## 3. UI 所需文本清单（V0 最小 = UI-SCR-01/02/03/04/05/06/09/12 + toast/提示条）

> 逐项列：**现有来源（文件:行）｜zh｜en｜缺什么｜建议 key**。V0 的页面范围来自 `GAME_DEV_REQUIREMENTS.md` §8.7（MVP-V0 含 `UI-SCR 01/02/03/04/05/06/09/12 + HUD 子集 toast/提示条`）与 `FHE_ONBOARDING_SPEC.md` §0.0（「V0 只做最少提示与键位」）。

### 3.1 启动/加载（UI-SCR-01）与主菜单（UI-SCR-02）

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 游戏标题 | 分支 `i18n.rs:11` `"NEW WORLD BOX"`；main `main.rs:85` 窗口标题硬编码中文 | 仅窗口标题 | 分支有 | 菜单标题无中文 key | `ui.menu.title`（新世界盒 / New World Box） |
| 副标题 | 分支 `i18n.rs:12` `"A LIVING WORLD SIMULATION"` | 无 | 有 | 中文 | `ui.menu.subtitle` |
| 主菜单按钮：新世界/继续/设置/退出 | 分支 `i18n.rs:13-16`；蓝图 UI-SCR-02 还有读取世界/世界画廊/Mod/百科/关于 | 无 | 4/8 有 | 中文 + 缺 读取世界/世界画廊/百科/关于（V0 至少读取/继续） | `ui.menu.new/continue/settings/quit/load/gallery/encyclopedia/about` |
| 无存档禁用原因 | 分支 `i18n.rs:19-20` `"NO SAVE FOUND"/"SAVE FOUND"`；UI-SCR-02「无存档禁用并给原因」 | 无 | 有 | 「继续（无存档）」原因文案 | `ui.menu.no_save`、`ui.menu.continue_disabled`（「还没有存档」） |
| 快捷键提示 | 分支 `i18n.rs:18` `"ENTER: CONTINUE   N: NEW WORLD   ESC: BACK"` | 无 | 有 | 中文；且「无存档仍显 ENTER: CONTINUE」被审校列为 P2 | `ui.menu.hint` |
| 版本/构建戳 | 分支 `i18n.rs:19` `"V0.1  FIRST SCREEN"`；UI-SCR-01 要求版本/`git_sha`/`data_hash` 悬停 | 无 | 有 | 模板 `ui.boot.version`/`ui.boot.build_stamp` | `ui.boot.version`（`版本 {version}`）、`ui.boot.data_hash` |
| 加载阶段 | UI-SCR-01「初始化→加载内容→生成/读档→首帧」；分支只有 `loading.title/step/elapsed/tip/failed`（`i18n.rs:43-47`）；实际 `step_name` 来自 `wb_world` 英文步骤（`screens/mod.rs:311`） | 无 | 步骤名英文 | 4 个阶段中文/英文显示名；步骤名映射（17 步） | `ui.boot.stage.init/load_content/gen_world/first_frame`；`ui.boot.step.01…17`（V1 可只显示阶段） |
| 错误对话框（损坏/不兼容/安全模式） | `wb_save::LoadError` 8 类（`error.rs:71`）无文案；UI-SCR-01 浮层 | 无 | 无 | 人话中文/英文 + 按钮「安全模式启动」「恢复上次自动存档」 | `ui.boot.safe_mode`、`ui.boot.recover_autosave`、`error.save.unsupported_version/checksum/…` |
| 许可/关于入口 | UI-SCR-02 底「CREDITS/许可入口」 | 无 | 无 | V0 可只显示按钮文字 | `ui.menu.credits`、`ui.menu.license` |

### 3.2 新世界创建（UI-SCR-03）

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 标题/字段（种子/随机/尺寸/风格/预设/开始/返回） | 分支 `i18n.rs:25-37`：`new.title/seed/random/size/style/preset/preset_value/start/back/hint/bad_seed/size_512/size_1024`、`style.continent/watershed/archipelago/atoll` | 无 | 有（`bad_seed` 文案 "SEED MUST BE A U64"） | 中文；缺 `世界名`、`内容档`、`开局模式`（火种/空白/压力）、`重新预览`、`默认/新手/自定义`、`2048` 档（V0 使用 1024² 固定可先不暴露 2048） | `ui.new.world_name/seed/random/size/style/preset/start/back/bad_seed`、`ui.new.size.512/1024`、`ui.new.style.continent/watershed/archipelago/atoll`、`ui.new.mode.hearth/blank/pressure` |
| 摘要行 `SEED {} SIZE {} STYLE {} LAND {}P` | 分支 `screens/mod.rs:234` | 无 | 硬编码英文（且 `LAND 52P` 是 `%` 错字） | 改 key + 修 `%` | `ui.new.summary`（`种子 {seed} · 尺寸 {size} · 风格 {style} · 陆地 {land}%`） |
| 非法种子 | 分支 `i18n.rs:40`；输入校验 `seed_valid` | 无 | "SEED MUST BE A U64" | 中文「请输入 0–18446744073709551615 的整数」 | `ui.new.bad_seed` |
| 预设值 | 分支 `i18n.rs:32` `"DEFAULT  TEMPERATE  LAND 52%"`；内容 `onboarding.ron:28-53` `world_preset.world_name = "初火界"`、1024/3271/火种 | 世界名「初火界」在 onboarding | 有（简写） | 预设名/模式标签的统一 key；把「初火界」进 `lang` | `ui.new.preset.default`、`ui.new.preset.name_hearth`（初火界 / Firstfire World） |
| 生成/拒绝（`RefuseReason`：全海等） | UI-SCR-03 浮层；`RefuseReason` 见 §3.4 | 无 | 无 | 生成失败原因 | `ui.new.gen_failed`、`ui.new.refuse.all_water` |

### 3.3 主游戏 HUD（UI-SCR-04）

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 顶栏：世界名、种子 | 分支 `screens/mod.rs:360-363`（`{world_name} {seed}`、`{size} {style_label}`） | 无 | 英文标签 | 中文标签；世界名来自 onboard preset（zh） | `ui.hud.world_name`、`ui.hud.seed` |
| 顶栏：年/季/日/时:分 | 分支 `ui/mod.rs:world_clock` 用 `season.spring…`；`i18n.rs:66-71` `season.*`、`unit.year/day/ms` | 无 | 有（SPRING…） | 中文季节；`ui.hud.year/season/day/time` 标签；建议直接 `{year}年 {season} {day}日 {hour}:{minute}` | `ui.season.spring/summer/autumn/winter`、`ui.hud.year/season/day/time` |
| 顶栏：人口/建筑/动物/物种 | 分支 `screens/mod.rs:385-387` `POP {n}`、`ENT … DC …`；UI-SCR-04「人口/统计/建筑完工+在建/动物/物种」；UI 语料含「人口 统计 建筑 完工 在建 动物 物种」 | 无 | 有简写 | 5 个区块标签（V0 至少要 人口/建筑/动物） | `ui.hud.population`、`ui.hud.buildings`、`ui.hud.buildings_done`、`ui.hud.buildings_building`、`ui.hud.animals`、`ui.hud.species` |
| 速度条（暂停/播放/逐步/1×/2×/5×/10×） | 分支 `screens/mod.rs:454-466` 硬编码 `1X/2X/4X`；`i18n.rs:49-50,57` `hud.pause`、`hud.paused`、`hud.speed`；规范 §8.7/ONB §6.1：`1/2/5/10×`，键 `1`–`4` | 无 | 有部分（且 4X 与规范冲突） | 中文；把 4X 改 5X、补 10X；`ui.speed.*` | `ui.speed.pause`、`ui.speed.play`、`ui.speed.step`、`ui.speed.x1/x2/x5/x10`、`ui.hud.paused` |
| 实测倍率与健康色 | UI-SCR-04「实测 37.2×」「玉≥0.8×/金 0.5–0.8×/珊瑚<0.5× + 原因」；UI 语料「倍率 实测 健康 正常 偏低 过高 原因」 | 无 | 无 | 模板 + 3 档健康度词 + 原因 | `ui.hud.speed_measured`（`实测 {x}×`）、`ui.hud.health_ok/low/high` |
| 工具栏 3 组：观察/投放/神力 | UI-SCR-04；UI 语料「观察 跟随 定位 图层 图钉 投放 人 动物 树 建筑 笔刷 神力 取消 撤销 重做」 | 无 | 无 | 3 组 + 观察 5 + 投放 5 的按钮标签 | `ui.tool.observe`、`ui.tool.observe.view/follow/locate/layers/pin`、`ui.tool.spawn`、`ui.tool.spawn.person/animal/tree/building/brush`、`ui.tool.power`、`ui.tool.power.cancel`、`ui.tool.undo`、`ui.tool.redo` |
| 禁用态原因 | UI-SCR-04「不可用工具去饱和 60% + alpha 0.45 + 原因（需选中/冷却中 N tick）」 | 无 | 无 | `ui.tool.disabled.*` 模板 | `ui.tool.disabled.need_select`、`ui.tool.disabled.on_cooldown`（`冷却中 {n} tick`）、`ui.tool.disabled.reason`（`不可用：{reason}`） |
| 悬停提示条「姓名 · 动作 · 原因」 | FHE-S1、`EntityExtView` + `ACTION_LABELS_ZH`/`REASON_LABELS_ZH`（`wb_api/src/view.rs:276-356`） | 动作/原因词有 zh（12/15） | 仅 key | 拼接模板 `{name} · {action} · {reason}`；`name` 依赖 `resolve_name`（main 无实现） | `ui.hud.hover_line`（`{name} · {action} · {reason}`）、`ui.hud.hover_unknown` |
| 左下提示条 | FHE-S1 文案「拖动看看四周 · 滚轮缩放 · 点一下那个人」；分支 `i18n.rs:56` `"WASD/DRAG: PAN …"` | **有原句（蓝图）** | 有英文 | 未入表 | `ui.hud.hint.start`（= FHE 原句） |
| 小地图/图例/比例尺 | UI-SCR-07（P1 范围）、UI 语料「小地图 图例」 | 无 | 无 | V0 小地图框 label 至少「全景/比例尺」 | `ui.hud.minimap`、`ui.hud.overview`、`ui.hud.scale` |
| toast 示例（成功/拒绝/撤销） | FHE-S2：`投放成功`、`已撤销：{power}`、`冷却中`；`onboarding.ron:850-871` 20 条系统事件 toast | 模板 20/20 有 zh+en | 20/20 | 缺「操作回执类」toast（Applied/Refused/Undone/Duplicate）；`已撤销：{power}` 在 FHE §4 有但不在 onboarding.ron | `ui.toast.applied`（`已生效：{power}`）、`ui.toast.undone`（`已撤销：{power}`）、`ui.toast.refused`（`未生效：{reason}`）、`ui.toast.duplicate` |
| 暂停菜单（继续/设置/保存/读取/返回主菜单/退出） | UI-SCR-18（M9 范围）；FHE-S5 | 无 | 无 | V0 暂停菜单 6 项 | `ui.pause.title/resume/settings/save/load/main_menu/quit` |
| 空态/未知 | UI-SCR-06「无/—/无目标/未知/空手」「不在视野」；UI 语料「不在视野 无目标 空手 未知 无」 | 无 | 无 | 统一空值文案 | `ui.common.none`（无）、`ui.common.dash`（—）、`ui.common.unknown`（未知）、`ui.common.no_target`（无目标）、`ui.observer.not_in_view`（不在视野） |

### 3.4 神力面板（UI-SCR-05）与拒绝原因

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 6 个分类名（地形/天气/灾变/生物·文明/信仰/控制） | 分支 `registry.rs:76-83`（地形/天气/灾变/生命/信仰/控制）；`onboarding.ron` `category` 6 值；`GAME_DEV_REQUIREMENTS` UI-SCR-05 写「A 地形 6 / B 天气与水气 10 / C 灾变 13 / D 生物文明 12 / E 信仰控制 10」；UI 语料「地形 天气 水气 灾变 生物 文明 信仰 控制」 | 代码表 6 个 zh（不在 content） | 无 | 统一命名 + key | `ui.power.category.terrain/weather/cataclysm/life/faith/control` |
| 52 神力名（V0 示范 12 个必显示） | `onboarding.ron:319-773`（52/52 双语，见 §2.3） | 52/52 | 52/52 | **运行时不可达**（无 schema/loader）；`content/powers.ron` 只有 loc | `power.<id>.name`（如 `power.raise.name`=抬升/Raise） |
| 52 神力 desc | 同上 `desc_zh/desc_en` | 52/52 | 52/52 | 同上 | `power.<id>.desc`（如 `power.rain.desc`） |
| 52 神力 tip | 同上 `tip_zh/tip_en` | 52/52 | 52/52 | 同上 | `power.<id>.tip` |
| warn（28 条非空，危险神力必带） | 同上 `warn_zh/warn_en`，danger∈{medium,high,irreversible} 28 条 | 28/28 | 28/28 | 同上；V0 示范神力中 fire/meteor/quake 等有 warn | `power.<id>.warn`（如 `power.fire.warn`） |
| 参数标签（半径/强度/范围/命中/合法/估算/失败） | UI-SCR-05「浮层参数条（半径/强度/笔刷滑条 + 命中提示 + 合法范围 + 影响估算 + 失败原因）」；UI 语料「强度 半径 范围 命中 合法 估算 失败」 | 无 | 无 | 浮层标签 | `ui.power.param.radius/strength`、`ui.power.preview.hit`、`ui.power.preview.valid_range`、`ui.power.preview.affected`（`影响约 {n} 处`）、`ui.power.preview.refuse`、`ui.power.cooldown_ring` |
| 危险确认/不可撤销 | FHE-S3「doom_start 标不可撤销」；UI 语料「应用 取消 确定 确认 取消操作」 | 无 | 无 | 确认模态三按钮 + 警示 | `ui.common.confirm/cancel`、`ui.power.danger.warn`、`ui.power.danger.confirm`（`仍要施放{power}吗？`）、`ui.power.danger.irreversible`（`不可撤销`） |
| **RefuseReason 12 变体** | 蓝图 ONB 稿 §5.8 已给 key + 示例文案（`ui.refuse.out_of_bounds` 等）；v0-17 `recorder.rs:762-778` 有 zh 短标签（越界/需在陆地/…/此刻不可行） | **内容中 0**；分支代码 12 zh 短词 | 无 | 需要 12 条完整句（zh/en）+ `{n}`/`{detail}` 占位；且 `InvalidParams(&str)` 的 `detail` 需映射表（V0 示范 handler 会返回 `InvalidParams("...")`，如 `power handler not implemented`——直接显示英文内部串会漏） | `ui.refuse.out_of_bounds`（落点超出世界边界。/ Out of bounds.）、`not_on_land`、`not_on_water`、`too_close`、`on_cooldown`（`冷却中，还需 {n} tick。`）、`too_many_hazards`、`no_target`、`target_not_visible`、`faith_too_low`、`no_charges`、`invalid_params`（`参数不合法：{detail}。`）、`not_allowed_in_state` |
| 12 示范神力名（验收用） | onboarding 权威（见 §2.3 列表） | 12/12 | 12/12 | 需在 `lang` 表落盘 + loader | `power.raise.name` 等 12 条；`power.cancel_hazard.name`=消灾/Cancel Hazard |

### 3.5 观察器 / 检查器（UI-SCR-06）

首屏七问（FHE-T11 断言）：**姓名 / 性别 / 年龄 / 动作 / 原因 / 目标 / 健康 / 位置**（另加 需求/物种/亲属/经历 见 UI-SCR-06）。

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 面板标题「观察器」 | UI-SCR-06；UI 语料「检查器 观察器」 | 无 | 无 | — | `ui.observer.title`（观察器 / Observer） |
| 字段标签：姓名/性别/年龄/动作/原因/目标/需求/健康/位置/物种 | UI-SCR-06 控件列表「字段行（label/value/来源/格式/空值）」；UI 语料一行列全 | 无 | 无 | 10 个字段标签 | `ui.observer.name/sex/age/action/reason/target/needs/health/position/species` |
| 其它字段：亲属/父母/配偶/子女/兄弟姐妹/经历/所知/事实/信念/证据 | UI-SCR-06；UI 语料「亲属 父母 配偶 子女 兄弟姐妹 经历 所知 事实 信念 证据 返回 下一亲属 不在视野 无目标 空手 未知 无」 | 无 | 无 | 标签 + 关系名（见下） | `ui.observer.kin`、`ui.rel.parent/spouse/child/sibling/friend/rival/mentor`、`ui.observer.history`、`ui.observer.belief`、`ui.observer.fact`、`ui.observer.back`、`ui.observer.next_kin` |
| 按钮/快捷键 | `F` 跟随 / `G` 定位 / 关闭 `Esc` / `Tab` 下一亲属 | 无 | 无 | 键帽标签 | `ui.observer.follow`、`ui.observer.locate`、`ui.observer.close`、`ui.common.close` |
| 性别 | `Sex::{Male,Female}`（`roster.rs:111`）；`EntityExtView.sex` 0/1/2（`view.rs:232-237`） | 代码无 zh | 无 | 男/女/未知 | `ui.sex.male/female/unknown` |
| 成长阶段 | `LifeStage::{Infant,Child,Adolescent,Adult,Elder}`（`roster.rs:162`） | 无 | 无 | 婴幼儿/儿童/少年/成年/老年 | `ui.lifestage.infant/child/adolescent/adult/elder` |
| 需求 | `EntityExtView.needs[4]`：饥饿/体力/社交(动物=威胁)/安全（`view.rs:172-190`）；`life::needs::NeedKind` 8 项（饥饿 体力 健康 社交 安全 卫生 娱乐 居所） | 无 | 无 | 4 个 V0 槽标签（动物 2 槽）；V1 再 6 项 | `ui.needs.hunger/energy/social/safety/threat` |
| 动作 12 | `ACTION_KEYS`/`ACTION_LABELS_ZH`（`wb_api/src/view.rs:276,281`） | **12/12**：静止 移动 觅食 进食 逃跑 追击 攻击 休息 繁殖 死亡 回家 工作 | 无（仅 key） | 英文表；建议 key `action.<key>` | `action.idle/move/forage/eat/flee/hunt/attack/rest/breed/die/go_home/work` |
| 原因 15 | `REASON_KEYS`/`REASON_LABELS_ZH`（`view.rs:335,353`） | **15/15**：无特殊原因 饥饿 吃饱 附近有捕食者 附近有猎物 受到攻击 体力低 正在休息 适合繁殖 附近没有食物 目标丢失 饿死 被捕食 年老 安全 | 无（仅 key） | 英文表 | `reason.none/hungry/full/predator_nearby/prey_nearby/attacked/low_energy/resting/ready_to_breed/no_food/target_lost/starvation/predation/old_age/safe` |
| 动画通道 8 | `ANIM_KEYS`（`view.rs:407`） | 无（不直接显示） | key | —（V1 调试/动画绑定用） | `anim.idle/walk/flee/eat/attack/rest/breed/die` |
| 死亡原因（观察器/个人传） | `DeathCause` 16+（`health.rs:173`）；`NarrativeLog` 模板 `log.person.died` 占位 `{cause}`；v0-17 `chron.death` 不含死因 | 0 | 无（枚举无字符串） | 死因名（饿死/年老/被捕食/疾病/事故/战死/处决/溺水/环境/未知…） | `death.starved/aged/predated/disease/accident/violence/drowning/environment/execution/unknown` |
| 状态效果（94） | 见 §2.10；`onboarding` 无；蓝图 `CONTENT_ABILITIES_EFFECTS.md` §3 有 92 条中文 | 0（content） | 0 | V1 需要；V0 若在观察器显示 health/状态需先补高频 15–20 条 | `status.<id>.name`（如 `status.burning.name`=燃烧/Burning） |
| 不在视野/空值 | `EntityExtView` 无；UI-SCR-06 要求超视野显示 `—` 并注「不在视野」 | 无 | 无 | 3 条 | `ui.observer.not_in_view`、`ui.common.none`、`ui.common.unknown` |
| 原因展开（为什么） | ONB-03「点「为什么」展开依据」；`Explanation` 字段 `reason: ReasonCode`（`ai/utility.rs:489,541`） | 无 | 无 | 展开按钮 + `reason.*`/`need.*` 词汇 | `ui.observer.why`、`ui.observer.why_hint`、`ui.reason_code.hunger/energy/health/social/safety/warmth/base` |

### 3.6 编年史 / 传说 / 百科（UI-SCR-09）、通知中心与 toast

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 面板标题/tab（世界史/文明史/个人传/故事/物种/图鉴/帮助/百科） | UI-SCR-09；UI 语料「编年史 传说 百科 搜索 筛选 全部 故事 条目 事件 因果 时间轴 回放 跳转 复制 暂无条目 世界史 文明史 个人传 物种 图鉴 帮助」 | 无 | 无 | 标题 + tab + 筛选 | `ui.chronicle.title`、`ui.chronicle.tab.world/realm/person/story/species/bestiary/help`、`ui.chronicle.search`、`ui.chronicle.filter`、`ui.chronicle.empty`（暂无条目） |
| 分类筛选 chips（32 类） | `EventCategory` 32（`story/event.rs:184`）无 zh 名表；v0-17 `chron.cat.*` 兜底句 32 条 | 仅在 doc 注释/v0-17 句 | 英文 `as_str()` | 32 个分类名（可先覆盖 V0 常见 12 类） | `event.cat.<snake>`（如 `event.cat.life_birth`=出生/孕育、`event.cat.life_death`=死亡/断代、`event.cat.war_declare`=宣战、`event.cat.disaster_natural`=自然灾害、`event.cat.world_creation`=世界/开局 …） |
| 编年史模板（V0 常用） | v0-17 `templates.rs` 59 条（仅 zh，未合 main）；content `lore/chronicle_templates.ron` 8 条（仅 zh，未加载）；蓝图 LORE §5.3 27 条 | 59 zh（分支）+ 8 zh（content） | **0** | ①入 main；②en；③`{power}/{hazard}/{weather}/{reason}` 显示名；④统一 key 家族 | `chron.world_created`、`chron.settlement_founded`、`chron.birth`、`chron.death`、`chron.marriage`、`chron.power_used`、`chron.power_refused`、`chron.weather_change`、`chron.hazard_started`、`chron.hazard_ended`；分类兜底 `chron.cat.*` |
| toast 20 条 | `onboarding.ron:850-871`（6 类：eco/hazard/war/faith/famine/myth） | 20/20 | 20/20 | 运行时不可达（无 loader）+ 真实 `Fact` 映射；`{species}/{place}/{hazard}/{power}/{deity}/{faith}/{myth}/{doom}` 显示名来源 | `toast.eco.extinct`、`toast.hazard.quake`、`toast.war.declared`、`toast.faith.curse`、`toast.famine.started`、`toast.myth.summoned`、`toast.myth.doom_omen` 等（20 条） |
| NarrativeLog 12 条 | `onboarding.ron:875-888` | 12/12 | 12/12 | 同上 + `{cause}`/`{age}`/`{crop}`/`{building}` 显示名 | `log.creature.hunt` … `log.power.rain` |
| 操作回执 toast（新增） | FHE-S2/S4 要求：投放成功、已撤销、拒绝原因、自动存档提示 | 无 | 无 | 4–6 条 | `ui.toast.applied/undone/refused/duplicate`、`ui.toast.autosaved`（`已自动存档`）、`ui.toast.saved` |
| 空态/搜索 | UI-SCR-09「暂无条目」；UI 语料「暂无条目」 | 无 | 无 | 2 条 | `ui.chronicle.empty`、`ui.chronicle.no_result` |
| LLM 标注（V1） | UI-SCR-09 `ui_label_llm_text` | 无 | 无 | P2 | `ui.label.llm_text`（由 AI 生成 / AI-generated） |

### 3.7 存读档面板（UI-SCR-12）/ 错误 / 设置（V0 最小）

| 文本 | 现有来源 | zh | en | 缺什么 | 建议 key |
|---|---|---|---|---|---|
| 面板标题/按钮（保存/读取/删除/导入/导出/返回/覆盖/新建） | UI-SCR-12；UI 语料「存读档 存档 读档 保存 读取 删除 导入 导出 覆盖 自动存档 手动存档 槽位 缩略图 保存时间 大小 校验 损坏 迁移」 | 无 | 无 | 12 条 | `ui.save.title`、`ui.save.save/load/delete/import/export/back/overwrite/new_slot/autosave/manual/empty` |
| 槽位元数据标签 | 世界名/种子/日期/人口/大小/版本/校验状态 | 无 | 无 | 6–7 条 | `ui.save.meta.world/seed/date/population/size/version/checksum` |
| 保存/读取回执 | UI-SCR-12「保存成功 toast、自动存档提示」 | 无 | 无 | 3 条 | `ui.save.saved`（`已保存`）、`ui.save.loaded`、`ui.save.failed` |
| 读档错误（`LoadError` 8 类） | `wb_save/src/error.rs:71-107`（`UnsupportedVersion/ChecksumMismatch/DecodeLimit/Invalid/LedgerMismatch/MigrationFailed/Io`） | 无 | 无 | 人话中文/英文 | `error.save.unsupported_version`（`存档版本不兼容（文件 {major}.{minor}，支持 {supported}）`）、`error.save.checksum`（`存档校验失败，文件可能损坏`）、`error.save.decode`、`error.save.migration`、`error.save.ledger`、`error.save.io`、`error.save.invalid` |
| 生成/会话错误（`SessionError` 5 类） | `wb_api/src/session.rs:253-288` | 无 | 英文 | 5 条 | `error.session.invalid_config`、`error.session.content`、`error.session.generation`、`error.session.save`、`error.session.unsupported` |
| 内容诊断（启动/Mod） | `wb_data/src/validate.rs` 46 E-* / 18 W-* | message 混合 | 英文 | V0 启动失败至少给 `E-PARSE-*`/`E-REF-*`/`E-DUP-ID`/`E-SCHEMA-VERSION` 中文一句话 + 文件:行 | `error.content.<code>.message`、`error.content.<code>.hint`（由 `ContentDiagnostic.code` 映射） |
| 暂停菜单 | 见 §3.3 | 无 | 无 | 6 条 | `ui.pause.*` |
| 设置（V1） | UI-SCR-11 全页 | 无 | 无 | 归 V1（`ui.settings.*`） | 见 §5 P2 |

### 3.8 快捷键说明（29 动作）

- 现状：`content/onboarding.ron:262-314` 有 **29 个 `KeyAction`**（`camera.pan_up/down/left/right`、`camera.zoom_in/out/fullmap/follow/locate`、`hud.toggle`、`speed.pause/step/set_1…set_7`、`panel.power/inspector/timeline/help`、`system.screenshot/debug_overlay/cancel`、`edit.undo/redo/redo_alt`）——**只有 id + keys + scope + source，没有任何 `label_zh`/`label_en`**；`mouse 8`、`touch 5` 只有 `note` 中文备注。
- 需要：`keymap.<action>`（或 `ui.key.<action>`）29 条 zh/en 标签（帮助页/设置重绑页/键帽 tooltip）；V0 最少需要 帮助/暂停/逐步/倍率/投放/神力/撤销/重做/取消/全图 10 个。
- 示例：`ui.key.speed.pause`=暂停/暂停时间（Pause）、`ui.key.speed.step`=逐步（Step）、`ui.key.panel.power`=神力面板（Powers）、`ui.key.panel.inspector`=观察器（Inspector）、`ui.key.panel.timeline`=时间轴（Timeline）、`ui.key.panel.help`=帮助（Help）、`ui.key.edit.undo`=撤销（Undo）、`ui.key.edit.redo`=重做（Redo）、`ui.key.system.cancel`=取消（Cancel）、`ui.key.camera.fullmap`=全图（Full map）。

### 3.9 V0 最小键集统计（估算）

| 页面/组 | 建议键数 | `content` 已有双语（可用/不可达） | 仅单语/分支/代码 zh | 完全新增 |
|---|---:|---|---|---|
| A 启动/主菜单/新世界 | 25 | 0 | 15（分支 en-only） | 10 |
| B HUD + 速度 + 工具栏 + 提示条 + 暂停菜单 | 43 | 0 | 17（分支 en-only，含 4X 需改） | 26 |
| C 神力面板（V0 示范 12 名/desc/tip/warn + 6 分类 + 12 refuse + 参数/确认） | 66 | 40（onboarding 双语但**不可达**） | 0 | 26 |
| D 观察器（10 字段 + 关系/按钮/性别/阶段/需求 + 动作 12 + 原因 15 + 空值） | 65 | 0 | 27（`wb_api` zh-only：动作 12 + 原因 15） | 38 |
| E 编年史/toast（32 分类 + 59 模板 + 20 toast + 12 叙事） | 123 | 32（toast 20 + 叙事 12，**不可达**） | 59（v0-17 zh-only） | 32 |
| F 存读档/错误/回执 | 22 | 0 | 0 | 22 |
| G 快捷键 29 动作标签 | 29 | 0 | 0 | 29 |
| **合计** | **373** | **72（全部需 loader 才能用；当前 0 可达）** | **118** | **183** |

> 说明：本表是「V0 最小文本」的**估算**（按 UI-SCR 页面必需控件与 FHE/ONB 验收条目汇总，不含图鉴长描述、94 状态全量、设置页、无障碍文案）；「缺 key」口径 = **完全新增 183 + 仅单语/未接线 118 = 301 键需要补/接**，其中 183 个是新建 key（zh+en），118 个已有单语（中文或英文）需补另一语并入表。`content` 已有双语的 72 条因 `content/onboarding.ron` 无 schema/loader，**当前运行时可达数为 0**。

---

## 4. 一致性核对（同一概念在 content / wb_sim 枚举 / wb_app 硬编码 / 编年史模板中的命名）

### 4.1 神力 id 与 12 示范神力（一致 ✓）

- 比对脚本结果（`content/powers.ron` × `content/onboarding.ron` × 分支 `wb_sim/src/powers/registry.rs` × 12 示范 handler id）：`52 / 52 / 52 / 52`，`powers not in tooltips: []`、`tooltips not in powers: []`、`powers not in registry: []`、`registry not in powers: []`、`demo not in powers: []`、`demo not in tooltips: []`——**id 层面 100% 对齐**；registry `name_zh` 与 tooltip `name_zh` **0 条差异**。
- `content/lore/power_narratives.ron` 的 12 条 `power` 均能在 52 条中找到；`lightning`、`inspire`、`summon_myth` 等名称与 onboarding 一致。
- 小问题：`onboarding.ron` 的 52 条 tooltip 中 `category` 6 类计数 `terrain 6 / weather 10 / cataclysm 14 / life 12 / faith 6 / control 4`，而 `power_narratives.ron` 用 `group: A…E`；`content/powers.ron` 用 5 枚举 `kind`（`Terrain/Weather/Disaster/Life/Divine`）。**三套分类（5 kind / 6 category / A–E group）并存**，UI 面板分组只能按 onboarding 的 `category`（6 类）或 `group`（A–E，E 含 faith+control），需要文档/代码统一说明；建议 UI 用 `ui.power.category.*` 6 类，`group` 仅作 legacy。

### 4.2 命名漂移（需统一）

| 概念 | 来源 A | 来源 B | 来源 C | 建议统一 |
|---|---|---|---|---|
| 神力 `fire` | onboarding `name_zh`=引火 / Ignite | UI 语料「点燃」；FHE 文案「点燃」 | 编年史模板/`pwr_fire_start` | 面板/按钮用 onboarding「引火」；FHE 描述句可保留「点燃」动词；在术语表登记同义 |
| 神力 `inspire` | onboarding「启智」 | UI 语料「启迪」 | — | 取「启智」（onboarding 权威） |
| 神力 `cancel_hazard` | onboarding「消灾」 | UI 语料「消除灾害」 | 编年史 `hazard_ended` | 取「消灾」 |
| 神力 `summon_myth` | onboarding「召神话生物」 | UI 语料「召唤 神话生物」 | FHE「召神话生物」 | 取「召神话生物」 |
| 神力 `tornado`/`tornado_swarm` | onboarding「龙卷」/「龙卷群」 | UI 语料「龙卷风」；v0-17 `HazardKind::Tornado`=「龙卷风」 | `weather.ron` 无 tornado | 灾害取「龙卷风」，神力取 onboarding「龙卷/龙卷群」可接受，但需在术语表登记 |
| 神力 `spawn_person` | onboarding「降生」/「Spawn Person」；FHE 投放组「人」 | `GAME_DEV_REQUIREMENTS`「投放：人」；`registry.rs` handlers 注释「降生」 | UI 语料「人」 | 底栏投放按钮=「投放 · 人」；神力面板=「降生」；两者不同入口，文案上可区分，但帮助/提示需写清 |
| 神力 `spawn_herd` | onboarding「放牧群」 | FHE 文案「投放兽群/动物」 | — | 面板「放牧群」，帮助「投放一个兽群」保留 |
| 神力分类 `life` | `registry.rs` `name_zh`=生命 | GAME_DEV UI-SCR-05「生物文明」；UI 语料「生物 文明」 | onboarding category `life` | UI 分组名建议「生物·文明」（en: Life & Civilization）或「生物」；`PowerCategory::name_zh` 需同步 |
| 天气 `clear/rain/snow/fog` | `weather.ron` `name`：晴/雨/雪/雾 | v0-17 `label_zh`：晴朗/降雨/飞雪/大雾 | `HazardKind` 无 | 用 `weather.<id>.name` 统一：晴/雨/雪/雾（短标签）或编年史用完整词；**同一 id 两块字符串必须同源** |
| 天气 `drought` | `weather.ron`「干旱」（天气） | `HazardKind::Drought` v0-17「大旱」（灾害） | `hazards.ron` name "Drought" | 天名称「干旱」，灾害名「大旱」，需 `weather.drought.name` 与 `hazard.drought.name` 分开 |
| 灾害 `Earthquake…` | `hazards.ron` name 英文 CamelCase | v0-17 `label_zh`：地震/海啸/… | `wb_sim::wx::HazardKind::name` 英文 | 内容表增加 `loc` + lang 表 `hazard.<id>.name`（zh/en）；`hazards.ron.name` 只作 id/英文显示 |
| 物种 `red_dragon` vs `dragon` | `lore/myths.ron` id `red_dragon`（赤龙），`state_table sm_dragon` | `creatures/batch1/*` id `dragon`（`content/README.md` D-11 登记：04 §9 为 `dragon`，20 章候选 `red_dragon`） | `onboarding` `summon_myth`、FHE「召赤龙」 | 已有回归 `lore.myth[].creature_id` 字段建模时收口；V0 toast `{myth}` 需要用显示名「赤龙」而非 id |
| 群系 26 名单 | `content/biomes.ron`/`registry.ron`：`rocky_wasteland`（无 `estuary`） | `CONTENT_WORLD_LORE.md:103-133` 表：`estuary`（无 `rocky_wasteland`） | 03 §4.10 已裁：`rocky_wasteland` 为第 26、`estuary` 归 `shallow_sea` | 文案表以 03 §4.10 为准（26 名），不要用 LORE 表 |
| 状态效果数量 | main `registry.ron` 39 | 分支 `content-registry-addendum` 94 + 2 别名 | 蓝图 `CONTENT_ABILITIES_EFFECTS.md` 92 条 | 合并 addendum；别名 `trample`/`surprise` 不在 UI 显示（deprecated） |
| 速度档位 | 分支 first-screen：`1X/2X/4X`（`screens/mod.rs:454-466`）、`UiAction::HudSpeed(4)` | `wb_api::session::SPEED_LEVELS = [1,2,5,10]`、FHE/ONB：`1/2/5/10×`（键 `1`–`4`） | 蓝图 11 §1.4：`1/2/5/10/25/50/100×`（键 `1`–`7`） | 分支改 `1×/2×/5×/10×`（其余 25/50/100 归 V1，按 keymap `speed.set_1…7`） |
| 加载长度上限 | `onboarding.ron` `string_budgets` 有值 | 无验证器读取 | 蓝图 ONB §8.2 表 | 随 `lang` 表校验（缺 key/超长/占位不匹配即 lint 失败） |
| `onboarding.ron` 键示例 | `title_key: "ui.onboarding.step.01.title"` 等 | 蓝图 ONB §8.1 同 | v0-17 编年史 key `chron.*` | 一致；建立统一 key registry 后做 CI 校验 |
| 帮助条目标题英文 | `content/onboarding.ron` 每条 `HelpEntry` 有 `title_zh` + `title_key`，**无 `title_en`** | `body_en` 有 50/50 | 蓝图 ONB §4.2 表有中英标题 | 补 50 条 `title_en`（或由 `lang/en.ron` 用 `title_key` 提供） |
| 编年史 key 家族 | v0-17：`chron.world_created/settlement_founded/birth/death/…`（27 显式 + 32 `chron.cat.*`） | content lore：`chron.realm_founded/leader_changed/dynasty_changed/war_declared/city_fallen/faith_founded/dragon_slain/doom_started`（8） | 蓝图 LORE §5.3：27 条（上述 8 条 + `chron.battle/plague_started/…/chron.taboo`） | **零重叠**：建议以 v0-17 为 V0 主表，content 8 条纳入同一 `chron.*` registry 作 V1 文明事件模板；禁止同 key 双语义；v0-17 的 `{power}` 从 `#{n}` 改为显示名占位 |
| 动作/意图两套 | `wb_api::view::ACTION_KEYS` 12（idle/move/forage/eat/flee/hunt/attack/rest/breed/die/go_home/work） | `wb_sim::ai::rules::Intent` 14（hunt/flee/fight/graze/rest/work/socialize/drink/warm_up/wander/lead_away/mate/patrol/idle） | `fauna::FaunaAction` 12（与 ACTION_KEYS 同名） | V0 观察器只显示 `ACTION_LABELS_ZH` 12 条；`Intent` 为 AI 内部值（不直接给玩家）；保留映射注释，避免把 `Intent` 词当 UI 文案 |
| 编辑器/面板英文 | 分支 `i18n.rs`（57 key） | 蓝图 ONB §8.1 key 规范 | `ui_text_corpus.txt` 中文词表 | 把分支 57 key 映射到 §3 建议 key，或直接废弃重写；统一 `ui.*` 命名空间 |
| 文本语料用词 | `ui_text_corpus.txt`「启迪/召唤/消除灾害/龙卷风/点燃」 | onboarding「启智/召神话生物/消灾/龙卷/引火」 | — | 以 onboarding 为 UI 控件权威；语料仅作字形覆盖 |

### 4.3 关键 key 约定风险

- **`loc` 语义不统一**：`CreatureDef.loc = "creature.deer"`（前缀，无 `.name`）；`PowerDef.loc = "power.raise"`（前缀）；`BiomeDef.loc = "biome.meadow"`；`GoodDef.loc = "item.grain"`；`BuildingDef.loc = "bld.campfire"`（缩写 `bld` 而非 `building`）；`TechDef.loc = "tech.fire_keeping"`；`JobDef.loc = "job.forager"`；而 `wb_api::content.rs:65` 的 `LocaleKey` 示例是 `creature.<id>.name/plural/desc`，`onboarding.ron` tooltip 的 `name_key` 是 `power.<id>.name`。**必须定一条派生规则**：`loc` 是「前缀」还是「完整 key」；建议：`loc` = 前缀，所有显示名 = `loc + ".name"`，描述 = `loc + ".desc"`；并在 `wb_data` 校验 `loc` 存在对应 `.name`。
- **`bld` 前缀**与 `creature/biome/item/power/tech/job/status` 不一致；若用派生规则需登记 `bld` 或改为 `building.<id>`（mod 兼容成本低，越早越好）。
- **占位符规范**：ONB §8.1 要求 `{name}` 且 `args` 一一对应、禁止字符串拼接；`onboarding.ron` 的 toast/narrative 遵守；v0-17 模板用 `{arg0}/{p0}/{subject}/{reason}` 混用，且 `{#power}` 用数字——建议 `lang` 表校验器只允许白名单占位。
- **复数/性别**：英文用中性句式（ONB §8.1）；`creature.<id>.plural` 可选。

---

## 5. 缺口清单与建议（P0 / P1 / P2）

> 级别定义：**P0** = 阻塞 V0 面板显示 / 中文乱码 / 找不到名（含 V0 8 页 + toast/提示条 + 观察器首屏七问）；**P1** = 不阻塞 V0 中文最小闭环，但 V0b→V1 必需或当前已明显削弱可读性/一致性的问题；**P2** = 打磨 / 后置 / 大批量内容。
> 「由谁补」= 建议的最小任务归属（主进程可派子进程）：`content-ui-strings`（新任务，内容+表）、`wb_data`（schema/校验）、`wb_app/ui`（i18n loader/UI）、`wb_sim`（枚举显示名/编年史）、合并（merge runner 先合分支）。

### 5.1 P0（7 项）

| ID | 缺口 | 证据（文件:行/快照） | 影响（V0） | 建议（由谁补 / 最小数据格式） |
|---|---|---|---|---|
| **P0-01** | **没有本地化表与解析链**：`content/` 无 `lang/zh_cn.ron`/`en.ron`；`wb_data` 无 `LocTable`/`OnboardingPack` schema 与 loader；`wb_api::LocaleKey` 只是 `String` newtype；`wb_mod` 把 `locales/` 当 `Ignore`；`loc` 是前缀还是完整 key 未定（`creature.deer` vs `creature.deer.name`） | `crates/wb_api/src/content.rs:65`；`crates/wb_data/src/schema/{content,creature}.rs` 只有 `loc: Option<String>`；`crates/wb_mod/src/overlay.rs:181,193`；`docs/examples/mods/example_mod/locales/*.ron` 是唯一 `LocTable` 样例；`content/README.md` 3.4/D-13 | 所有 `loc`-only 条目运行时**无法显示名**（裸 key 或空）；V0 8 页全受影响 | `wb_data`：加 `LocTable(lang, entries)` 解析 + `OnboardingPack` schema + `loc → <loc>.name/.desc` 派生 + `E-LOC-MISSING` 校验；`content-ui-strings`：落 `content/lang/zh_cn.ron`/`en.ron`（与 `content/lang/manifest`）；`wb_app/ui`：`I18n::load(dir)` + 缺 key 回退友好文案（绝不显示裸 key）。格式见 §6 |
| **P0-02** | **101 物种 0/101 有 zh/en 名称**：只有 `loc: "creature.<id>"`；名称只散落在蓝图/作者脚本/注释 | `content/creatures/batch1/01_deer.ron:10`、`batch1/41_person.ron:10`、`batch2/*.ron`（全部 101 `loc`）；`content/tools/author/data_creatures.mjs:19`（41 条 `zh:`）；`CONTENT_BESTIARY_EXPANDED.md:131+`（189 条 `中文 / English`） | 观察器「物种」行、图鉴/百科、悬停提示条、toast `{species}/{predator}/{prey}`、编年史 `{victim}` 等**只能显示 id 或空** | `content-ui-strings`：从 `data_creatures.mjs`（batch1 41）+ `CONTENT_BESTIARY_EXPANDED.md`（101 条 zh/en；batch2 60 条按 bestiary 总表）生成 `creature.<id>.name` ×101 zh + ×101 en（可加 1 行 `creature.<id>.plural` 可选、desc 归 V1）；落 `content/lang/{zh_cn,en}.ron` 或 `content/creatures/locales`；门禁断言 101/101 |
| **P0-03** | **神力名称/描述运行时不可达**：`content/powers.ron` 52 条只有 `loc: "power.<id>"`，无 `name/desc`；52 条双语在 `content/onboarding.ron` `power_tooltips`，但 `onboarding.ron` 无 schema、`wb_data` 不加载；main 无 `wb_sim::powers` registry（仅在 `feat/i6-powers-handlers`） | `content/powers.ron:1-6`（头注释自述 name/icon/enabled 见 onboarding）；`content/onboarding.ron:319-773`；`content/README.md` D-08/D-13；`feat/i6-powers-handlers:crates/wb_sim/src/powers/registry.rs:154+`（52 `name_zh`，仅分支） | 神力面板 52 按钮无名/无 tooltip；V0 示范 12 神力与 `cancel_hazard` 无法显示中文名/描述；预览浮层只能显示 id | ① 合并 `feat/i6-powers-handlers` 并把 `registry.rs` 的 `name_zh` 改为从 `lang` 表取（或同时提供 `name_en`）；② `content-ui-strings` 将 onboarding 52 条 `power.<id>.{name,desc,tip,warn}` 原样抽到 `lang/zh_cn.ron`+`en.ron`（40 键/语，V0 示范 12 条 + 5 个高危 warn 为最低集），`onboarding.ron` 只留 key 引用；③ `wb_data` 加 `PowerDef.loc → power.<id>.name` 校验；④ 勿让 `registry.rs` 与 `lang` 双源：以 `lang` 为唯一显示源 |
| **P0-04** | **群系 26 / 商品 16 / 配方 12 名称空缺**：`biomes.ron`/`goods.ron` 只有 `loc`；`recipes.ron` 连 `loc` 都没有；蓝图有 zh 可搬（26 群系在 03 §4.10；16 商品在 `CONTENT_BUILDINGS_ITEMS_TECH.md:139-165`） | `content/biomes.ron:8-11`；`content/goods.ron:7-22`；`content/recipes.ron`；`草案 03-世界生成与地形.md:712-738`（RockyWasteland 岩荒…Swamp 沼泽）；`CONTENT_WORLD_LORE.md:103-133`（旧 26 表，含 estuary，不可直接用）；`CONTENT_BUILDINGS_ITEMS_TECH.md:139-165` | HUD/图层/图例/群系名、存读档/经济/百科物品名、观察器「位置（群系）」等显示 id；`locale` 字形语料也有物种/群系词但无映射 | `content-ui-strings`：`biome.<id>.name` ×26 zh + ×26 en（按 03 §4.10 名单，**含 `rocky_wasteland` 荒岩/岩荒、不含 `estuary`**；zh 取 03 表：岩荒/草甸/草原/稀树草原/荒漠/沙漠/疏林/阔叶林/雨林/针叶林/苔原/沙滩/高原/山地/高山/火山/浅海/深海/珊瑚礁/溪/河/瀑布/塘/湖/冰面/沼泽）；`item.<id>.name` ×16 zh+en（谷物 Grain/面粉 Flour/面包 Bread/肉 Meat/鱼 Fish/皮革 Hide/原木 Wood/木板 Plank/石块 Stone/矿石 Ore/锭 Ingot/工具 Tool/武器 Weapon/布 Cloth/币 Coin/奢侈品 Luxury）；`recipe.<id>.name` 12 条（V1 可用 id 兜底）；同时给 `wb_data` 加对应校验 |
| **P0-05** | **第一屏/HUD 中文缺失且英文表不完整**：main `wb_app` 仍是 `DemoWorld` 占位；唯一 UI 分支 `i18n.rs` 57 key **全英文**（`LANG="en"`），无 zh；`screens/mod.rs` 硬编码 `1X/2X/4X`、`SEED…LAND {}P`（`52P` 错字）、`POP/ENT/DC`；中文字体资产在 `feat/i6-fonts-ui-assets` 未合 main；速度 4× 与 `SPEED_LEVELS=[1,2,5,10]` 冲突 | `feat/v0-12-hud-panels:crates/wb_app/src/ui/i18n.rs:1-100`（57 key）；`screens/mod.rs:234,311,363,454-466,771-772`；`crates/wb_api/src/session.rs:449`；`feat/i6-fonts-ui-assets:assets/fonts/*`；main `crates/wb_app/src/main.rs:85`、`crates/wb_app/src/lib.rs`（无 UI） | FHE-S1「中文可读、无豆腐块/裸 key」失败；V0 首屏/主菜单/新世界/加载/HUD 全英文或空 | `wb_app/ui`（合并 `i5-first-screen`/`v0-12-hud-panels` + `i6-fonts-ui-assets`）：把 `i18n.rs` 的 57 key 迁到 `lang/zh_cn.ron`+`en.ron`（补 zh 57 条 + §3 新增 key），`screens/mod.rs` 硬编码全部走 key；速度改 `1×/2×/5×/10×`（键 1–4）；修 `LAND {n}%`；`main` 放中文字体与 `theme.ron`；V0 门禁：`wb_app --screenshot-script` 断言界面文本无 `?`/裸 key/豆腐块 |
| **P0-06** | **编年史/事件文本链未接入**：main 无 `SimChronicle`/`wb_sim/src/chronicle*`（仅在 `feat/v0-17-chronicle-feed`）；59 条模板仅 zh；`EventCategory` 32 无显示名；`content/lore/chronicle_templates.ron` 8 条无 schema；v0-17 `{power}` 输出 `#{n}` 数字；`onboarding.ron` 20 toast/12 叙事双语但无 loader；`{species}/{place}/{hazard}/{weather}/{reason}` 显示名缺 | `feat/v0-17-chronicle-feed:crates/wb_sim/src/chronicle/{templates,recorder}.rs`（`DEFAULT_TEMPLATES` 59 条：27 显式 + 32 兜底；`recorder.rs:728-778` 标签）；`crates/wb_sim/src/story/event.rs:184,336,419`；`content/lore/chronicle_templates.ron`；`content/onboarding.ron:850-888`；`crates/wb_api/src/chronicle.rs`（V0-01 已合 main 的 `ChronicleView` 端口，main 无实现） | V0-09/编年史面板/toast 无可读事件句或显示 `#12`/裸 id；FHE-T08、ONB-11/ONB-T19 失败 | `wb_sim` + 合并：合 `v0-17`，`TemplateTable` 改从 `lang` 表取 `chron.*` 文案（zh+en），`{power}` 改 `{power_name}` 或由宿主用 `power.<id>.name` 填；`content-ui-strings`：补 `chron.*` 59 条 en；`event.cat.<snake>` 32 条 zh+en（见样本）；`wb_app`：`Common::t()` 查表；toast 走 `toast.*`（20 条已双语）+ 新增回执 4 条 |
| **P0-07** | **观察器字段/枚举显示名缺口**：`wb_api::view` 只有动作 12 + 原因 15 中文表；**无字段标签**（姓名/性别/年龄/动作/原因/目标/需求/健康/位置/物种）、无性别/成长阶段/需求槽/死因/关系/状态名；`EntityExtView` 观察器数据在 main 无生产者（V0-05/06 未合）；`resolve_name` 默认 `None`（无姓名表） | `crates/wb_api/src/view.rs:198-226,276-382,514`；`wb_sim/src/life/roster.rs:67,100,111,162,194`；`life/health.rs:173,93-330`；`life/relations.rs:30`；`life/needs.rs:78`；`wb_sim/src/ai/utility.rs:60,489`；`feat/v0-06-fauna-behavior:fauna/{state,view}.rs`；`crates/wb_api/src/view.rs` `ACTION_LABELS_ZH`/`REASON_LABELS_ZH` | V0 观察器首屏七问（FHE-T11）无法以中/英文显示；面板只能显示数字码或空；状态效果无法展示 | `content-ui-strings` + `wb_api`：把 `ACTION_LABELS_ZH`/`REASON_LABELS_ZH` 改为 zh+en 表（或 `lang` 表 `action.*`/`reason.*`），补 `ui.observer.*` 10 字段 + `ui.sex.*` + `ui.lifestage.*` + `ui.needs.*` + `ui.rel.*` + `death.*`（V0 用不到的先列 P1）；合并 `v0-06`/`v0-05` 接通 `EntityExtView` 与 `resolve_name`（姓名表）；观察器空值统一 `—/未知/不在视野` |

### 5.2 P1（10 项）

| ID | 缺口 | 证据 | 建议 | 级别 |
|---|---|---|---|---|
| **P1-01** | **全量英文缺失**：content 内仅 `races` 12 条有 `name_en`；buildings/tech/jobs（36）无 en；lore 其余 110 条无 en；weather 13/hazards 14/biomes 26/goods 16/species 101 无 en；`onboarding.ron` 例外（help `title_en` 缺 50）；`action/reason` 无 en；两套编年史模板无 en | §2.1 表；`content/onboarding.ron:788-847`（`title_en` 0/50） | `content-ui-strings` 按 V1 计划补 `lang/en.ron`：先 V0 373 键 → 其后全量（lore/weather/hazards/buildings/tech/jobs/goods/biomes/species/status 94）。D43：V0b→V1 不做 V0 门禁 | P1 |
| **P1-02** | **状态效果 94 无名称/描述**：main registry 39（分支 addendum 94+2 别名未合）；content 无 `status_effects.ron`；蓝图 92 条中文名在 `CONTENT_ABILITIES_EFFECTS.md` §3（`abilities_effects.sample.ron` 30 条只 `loc`）；en 0 | `content/registry.ron:13`（39）；`feat/content-registry-addendum:content/registry.ron`（94+2）；`CONTENT_ABILITIES_EFFECTS.md:284+`；`abilities_effects.sample.ron:36+` | 合并 addendum；`content-ui-strings` 从蓝图 §3 抽 `status.<id>.name` ×92 + 2 别名（`trample`/`surprise` 可标 deprecated 不显示），en 名按语义译；V0 观察器若显示状态，先补高频 15–20 条（燃烧/流血/中毒/染疫/惊慌/恐惧/眩晕/潮湿/冻结/祝福/诅咒/饱食/狂暴/力竭/狂怒/被寄生/减速/致盲/镇定/警戒） | P1 |
| **P1-03** | **快捷键 29 动作无显示标签**：`onboarding.ron:262-314` 只有 id/keys，无 label；鼠标 8/触控 5 只有中文 `note` | `content/onboarding.ron:262-314` | `content-ui-strings`：补 `ui.key.<action>`（或 `keymap.<action>`）29 条 zh+en（样本给 10 个 V0 必备）；`wb_app` 帮助页/设置页/键帽 tooltip 用 | P1 |
| **P1-04** | **编年史模板 key 家族分叉**：v0-17 27 显式（`chron.birth/death/settlement_founded/power_used/…`）+32 `chron.cat.*`；content lore 8 条（`chron.realm_founded/faith_founded/…`）**与 v0-17 零重叠**；蓝图 LORE §5.3 27 条；三套并存；v0-17 `{power}` 用数字 `#{n}`；`chron.death` 无死因 | §2.9；`feat/v0-17-chronicle-feed:templates.rs`；`content/lore/chronicle_templates.ron`；`CONTENT_WORLD_LORE.md:711-771` | 主进程/`wb_sim`+`content-ui-strings`：定「V0 主表 = v0-17 59 条」；content 8 条并入同一 `chron.*` registry 作 V1 文明事件（不改 27 条 key 语义）；`{power}` 改显示名；`chron.death` 增 `{cause}`（见 P1-05）；同 key 冲突 CI 拦截 | P1 |
| **P1-05** | **命名漂移 / 双源**：fire「引火」vs「点燃」；inspire「启智」vs「启迪」；cancel_hazard「消灾」vs「消除灾害」；life「生命」vs「生物·文明」；tornado「龙卷」vs「龙卷风」；`weather.ron name`（晴/雨/雾/雪）vs v0-17 `label_zh`（晴朗/降雨/大雾/飞雪）；`hazards.ron name` 英文 CamelCase；`red_dragon` vs `dragon`；biome 26 名单 `estuary` vs `rocky_wasteland`；`bld.` 前缀 vs `building.` | §4.2/§4.3 表 | 主进程出一页「UI 术语表（TERM）」：以 onboarding 的 52 神力名 + GAME_DEV UI-SCR 分组名为准；weather/hazard 各建单一 `lang` 条；`PowerCategory` 6 类名统一；biome 按 03 §4.10；`red_dragon` 用 `lore.myth[].creature_id` 收口（本轮至少在 toast 用显示名「赤龙」）；`bld` 前缀改/登记 | P1 |
| **P1-06** | **内容扩展域无 schema 未加载**：`biomes/powers/goods/recipes` 根文件需 `load_dir` 子目录/根支持（D-14）；`weather/hazards/buildings/tech/jobs/lore/onboarding/lineage/manifest` 均无 `wb_data` Rust 类型，运行时无法读取名称/文案 | `content/README.md` 3.4、D-09/D-10/D-11/D-12/D-13/D-14；`crates/wb_data/src/schema/content.rs`（仅 `BiomeDef/PowerDef/GoodDef/RecipeDef`）；`feat/v0-04-content-bundle:wb_sim/src/content/*`（仅投影 powers/species/biomes/chronicle_templates） | `wb_data` 分批加 schema（V0 必须：`OnboardingPack`+`LocTable`+`WeatherTable`/`HazardsTable`/`ChronicleTemplate` 的只读投影；V1：lore/buildings/tech/jobs）；`wb_sim::content::build_bundle` 视图增加 `weather/hazard/onboarding/lore` 只读投影；`content` 根文件加 `load_dir` 兼容 | P1 |
| **P1-07** | **本地化门禁缺失**：无 `lang/*.ron` 解析器/校验器；无缺 key/占位不匹配/超长（`string_budgets`）/字形覆盖（ART-36）/伪本地化（ONB-T12）/六视口矩阵；帮助 `title_en` 0/50 | `content/onboarding.ron:55-64`（budgets 已定义无消费者）；`CONTENT_ONBOARDING_TUTORIAL.md` §8；`feat/i6-fonts-ui-assets:ui_text_corpus.txt`（只是语料）；`ART-30/36` | `wb_data` 加 `LocTable` 校验（key 语法 `<域>.<子域>.<条目>.<字段>`、zh/en key 集合一致、占位符一致、长度上限、`E-LOC-MISSING`/`W-LOC-EXTRA`）；CI 加 `lang` 门禁 + `ui_text_corpus` 字形覆盖（V0 只需 zh 覆盖语料 411 字）；伪本地化/六视口归 V1（ONB-T12/13/14） | P1 |
| **P1-08** | **错误信息无中文人话**：`LoadError` 8 类、`InvalidKind`、`SessionError` 5 类、`SimError` 10 类 `Display` 全英文；`ContentDiagnostic` 46 E-* + 18 W-* 码混合；`InvalidParams(&str)` 的 detail 直接透传英文内部串（如 `"power handler not implemented"`、`"missing param …"`） | `wb_save/src/error.rs:71-160`；`wb_api/src/session.rs:253-288`；`wb_sim/src/session/host.rs:194-228`；`wb_data/src/validate.rs:122,245-281`；`feat/i6-powers-handlers:handlers.rs:110` | `content-ui-strings`：`error.save.*` 8+ 条、`error.session.*` 5 条、`error.content.*`（V0 常见 10–15 个 E-* 码）、`ui.refuse.invalid_params` 的 detail 映射表（把 handler 的固定英文串映射到 `ui.refuse.detail.<key>`，未登记 detail 用通用「参数不合法」不直出英文）；`wb_app` 错误框/存档面板/toast 用 key | P1 |
| **P1-09** | **观察器动作/原因/动画表只有 zh、无 en；且与 AI `Intent`/`CandidateKind`/`FaunaAction` 多套**：`ACTION_KEYS` 12 与 `Intent` 14、`CandidateKind` 8、`FaunaAction` 12 三套相近不同名；`ReasonCode` 7；`FaunaReason` 15 与 `REASON_KEYS` 15 同名但代码不同源 | `crates/wb_api/src/view.rs:276-382`；`wb_sim/src/ai/rules.rs:784`；`ai/utility.rs:261,489`；`feat/v0-06-fauna-behavior:fauna/state.rs:208-314` | `wb_api`/`lang`：`action.*` 12 + `reason.*` 15 统一为 zh+en（样本）；`Intent` 不直接给 UI；`FaunaAction` 保持与 `ACTION_KEYS` 同值同键；`ui.reason_code.*` 7 给「为什么」展开（V1） | P1 |
| **P1-10** | **操作回执 toast / 字幕文本缺口**：`onboarding.ron` 20 toast 只覆盖 6 类世界事件，缺「Applied/Refused/Undone/Duplicate/已保存/自动存档」等操作回执；音频 270 cue 无字幕文本（`caption: bool` 无文案） | `content/onboarding.ron:850-871`；FHE §4 `FHE-T12`（toast「已撤销：{power}」）；`wb_render/src/audio/table.rs`（`CueDef` 无 caption 文本） | `content-ui-strings`：新增 `ui.toast.applied/undone/refused/duplicate/autosaved/saved` 6 条 zh+en（样本已给）；字幕 `a11y.caption.<cue_id>` 归 V1（AUD-21） | P1 |

### 5.3 P2（6 项）

| ID | 缺口 | 建议 |
|---|---|---|
| **P2-01** | 配方 12 无 `loc`/name；建筑/科技/职业 36 条无 en、无 desc；`wb_data` 无 schema | V1：`content-ui-strings` 补 `recipe.*`、`building.*`、`tech.*`、`job.*` 的 en + desc；`wb_data` 加 `BuildingsPack/TechsPack/JobsPack` schema |
| **P2-02** | 状态效果 desc 94、能力 72 / 法术 24 / 疾病 12 名称（蓝图 `CONTENT_ABILITIES_EFFECTS.md` 有设计表）、`DiseaseKind` 4 | V1–V2：按能力/法术表抽 `ability.<id>.name/desc` 等；V0 不做 |
| **P2-03** | 故事卡 10 模式 `text_key: story.<id>` 无模板文本表（`story_patterns.ron` 只有 `name_zh`）；`StoryCardView.text` 需 SimChronicle 填词 | V1（I-05/故事卡）：补 `story.*` 模板 zh/en（10 模式 × variants 2–3） |
| **P2-04** | 百科词条/长描述（物种/群系/神话/信仰/神祇/种族）、`ui.label.llm_text`、Credits/许可文本 | V1/V4：内容侧 `encyclopedia.*` + `ui.label.llm_text`；R4 定稿 |
| **P2-05** | 伪本地化 `qps_ploc`、六视口×字号 100/125/150% 文本矩阵、对比度/语义树、字幕（ONB-T12/13/14 全 `[未运行]`） | V1：`content-ui-strings` 出 `lang/qps_ploc.ron` 生成器 + `wb_app` UI 测试；D43 归 V1 |
| **P2-06** | 调试面板/规则浏览器的枚举名（`effects` 11 / `flags` 13 / `traits` 8 / `tags` 16 / `rule_tags` 16 / `Intent` 14 / `JobKind` 17 / `NeedKind` 8）；`bld.` 前缀清理；`recipes` 命名 | V1/C6 或调试任务：仅开发者可见，不进 V0；`bld` 前缀在 schema 稳定前改/登记 |

---

## 6. 建议字符串表样本（`synthesis/blueprint/data/ui_strings.sample.ron`）

- **文件**：`synthesis/blueprint/data/ui_strings.sample.ron`（本任务产出；参考项目 `synthesis/blueprint/data/` 下，与 `onboarding.sample.ron` 等并列）。
- **用途**：作为「正式 `content/lang/zh_cn.ron` + `en.ron`」的 **seed/建议表**，不是加载文件；每键带 `key / zh / en / status / provenance`。
- **`status` 取值**：
  - `existing_content`：zh+en 已在 `content/`（当前为 `onboarding.ron` 的 tooltip/toast/narrative；其中 help/onboarding 的 key 尚未进 `lang` 表，故运行时仍需 loader）；
  - `existing_branch`：仅在未合分支（v0-17 编年史模板仅 zh；first-screen i18n 仅 en）；
  - `existing_code_zh`：中文在 main 代码常量表（`wb_api::view` 的 `ACTION_LABELS_ZH`/`REASON_LABELS_ZH`），英文为新增建议；
  - `new`：新增建议（zh+en 均为本表草案文案，按蓝图 ONB §5.8/§8.2 长度上限与 `ui_text_corpus.txt` 用词）。
- **规模**：**327 键**（`existing_content` 44、`existing_code_zh` 27、`existing_branch` 47、`new` 209；脚本校验：括号/引号配平 0 误差、无重复 key、无空字段）。分布：`ui.menu.*` 16、`ui.boot.*` 12、`ui.new.*` 24、`ui.hud.*` 25、`ui.tool.*` 19、`ui.season.*` 4、`ui.speed.*` 7、`ui.pause.*` 7、`ui.power.category.*` 6、`ui.power.{param,preview,danger}.*` 8、V0 示范 12 神力 `power.*` 36、`ui.refuse.*` 13、`ui.observer.*` 23、`ui.sex.*` 3、`ui.lifestage.*` 5、`ui.needs.*` 5、`ui.rel.*` 7、`ui.common.*` 7、`action.*` 12、`reason.*` 15、`status.*` 15、`toast.*` 6（content 原句）、`ui.toast.*`（操作回执）5、`chron.*` 9、`event.cat.*` 10、`ui.key.*` 13、`ui.onboarding.*` 2、`ui.help.*` 1、`ui.chronicle.*` 2、`ui.save.*` 6、`error.*` 4。
- **正式落盘建议**：
  - 方案 A（推荐）：`content/lang/zh_cn.ron` / `content/lang/en.ron`，沿用 `docs/examples/mods/example_mod/locales/*.ron` 的 `LocTable(lang, entries: { "key": "text" })` 形态；`content/lang/qps_ploc.ron`（V1 生成）。优点：与 Mod locales 兼容、key→text 单一映射。
  - 方案 B：单文件 `content/lang/strings.ron`，每条 `UiString(key, zh, en, status)`（如本样本），加载后拆成两表。优点：审校友好、zh/en 并排。
  - 无论 A/B：`wb_data` 校验 zh/en key 集合一致 + 占位符集合一致 + 长度上限 + `loc` 派生键存在（`<loc>.name`）；`wb_app` 的 `t(key)` 查表，缺 key 回退 zh 并 debug 告警，**禁止显示裸 key**。
- **与现有分支的关系**：`feat/v0-12-hud-panels` 的 `i18n.rs` 57 个英文 key（`menu.*/new.*/style.*/loading.*/hud.*/season.*/unit.*`）建议**直接映射**：`menu.title→ui.menu.title` 等（迁移表在样本 `provenance` 中标注，如 `next(i18n.rs)`）；不要保留两套 `menu.` 与 `ui.menu.` 前缀。
- **样本中已抽自 content 的原文**（逐字）：52 tooltip 中 12 示范神力的 `name/desc/tip/warn`、`toast.hazard.quake/volcano/tsunami/wildfire/cancelled` 等 6 条、`log.*` 选录；`existing_code_zh` 的 12 动作/15 原因逐字来自 `wb_api::view`；`existing_branch` 的 9 条 `chron.*` 逐字来自 v0-17 `templates.rs`（中文），英文为本表新拟。**注意：`onboarding.ron` 的帮助 50 条 body_en 已有但 `title_en` 缺 50 条，样本未全量收录（详见 P1-01/P1-07）。**

---

## 7. 给主进程的 3 条建议

1. **派 `content-ui-strings` 任务（P0，先 zh 后 en）落表并接 loader，不要等 UI 面板编码再补**：① `wb_data` 加 `LocTable` + `OnboardingPack`（只读投影即可）+ `loc→<loc>.name/.desc` 派生 + `E-LOC-MISSING` 校验；② `content-ui-strings` 以本样本为 seed 产出 `content/lang/zh_cn.ron`（V0 373 键：72 条从 `onboarding.ron` 迁、118 条补单语/迁分支、183 条新建）+ `en.ron`（V1 全量）；③ 物种 101、群系 26、商品 16 的中文名分别从 `data_creatures.mjs`/`CONTENT_BESTIARY_EXPANDED.md`、03 §4.10 表、`CONTENT_BUILDINGS_ITEMS_TECH.md` 机械抽取（一次脚本可生成，不靠手写）；④ 验收：`cargo test` 断言 101/101 物种、26/26 群系、16/16 商品、52/52 神力、12/12 拒绝原因、12/12 动作、15/15 原因在 `zh_cn.ron` 有非空值，且 `en.ron` key 集合一致。`content/onboarding.ron` 继续作为「示例/预算/教学结构」来源，不删；但显示文案以 `lang` 表为唯一运行时源。

2. **合并顺序与门禁**：先合 `feat/i6-fonts-ui-assets`（中文字体 + `ui_text_corpus` 411 字）与 `feat/v0-12-hud-panels`/`feat/i5-first-screen`（把 57 英文 key 映射进统一 `ui.*` 命名空间并补 zh），再合 `feat/i6-powers-handlers`（`registry.rs` 的 52 `name_zh` 改查 `lang` 表或删除，避免双源）、`feat/v0-17-chronicle-feed`（`chron.*` 模板改查 `lang` 表，`{power}` 改显示名）、`feat/content-registry-addendum`（94 状态并入）、`feat/v0-06-fauna-behavior` + `feat/v0-05-session-bootstrap`（`EntityExtView`/姓名表接通观察器）。在合并门禁加 4 条文本项：① 无裸 key/无 `?` 回退（`t()` 未命中即测试失败）；② `zh_cn`/`en` key 集合一致 + 占位符一致；③ `ui_text_corpus` 全覆盖（V0 zh）；④ 禁止在 `screens/*.rs` 出现硬编码可见文案（除 `#[cfg(test)]` 与图标短符号）。**`content/README.md` 的 D-08/D-13/D-14 与 `Cargo`/schema 一起更新。**

3. **统一术语与 key 家族（一次小裁决，避免后续反复改）**：请主进程/内容 owner 裁 6 件事并写进 `TERMINOLOGY`/本表：① 神力 6 类 UI 名（`terrain/weather/cataclysm/life/faith/control`，其中 `life` 用「生物·文明」还是「生物」）；② `fire` 用「引火」（onboarding 权威）而 FHE 动词「点燃」保留，`inspire`=「启智」、`cancel_hazard`=「消灾」；③ 天气/灾害名以 `weather.ron`/`hazards.ron` 的 id 为键建 `lang` 单源（删/停用 v0-17 recorder 的 `label_zh` 重复）；④ 编年史 `chron.*` 主表 = v0-17 的 59 条（V0），content lore 8 条并入同 namespace 作 V1 文明事件，蓝图 LORE §5.3 其余 19 条作 V1 补齐；⑤ `red_dragon`（lore）↔ `dragon`（CreatureDef）在 `lore.myth[].creature_id` 收口，toast `{myth}` 显示「赤龙」；⑥ `loc` 前缀约定统一（`loc` = 前缀，显示键 = `loc + ".name"`；`bld` 改 `building` 或登记例外）。**同时修正蓝图 ONB §8.1 中 `toast`/`log` 与实际 `onboarding.ron` 的细节差（如 `title_en` 缺 50、`toast` 20 条缺操作回执、角色 `{cause}` 需死因表）。**

---

## 8. 自检、诚实性与局限

- **快照移动**：审计期间 `game` main 从 `1f5be7e` → `96a9a4a`（短暂含 `wb_sim/powers`）→ `b0eeaf6`（V0-01 合入，`powers/` 不在该树）。本文按 `b0eeaf6` 写 main 事实；`feat/i6-powers-handlers`（`registry.rs`/`handlers.rs`）、`feat/v0-17-chronicle-feed`、`feat/v0-12-hud-panels`、`feat/v0-06-fauna-behavior`、`feat/content-registry-addendum`、`feat/i6-fonts-ui-assets` 均按 `git show` 的 tip 只读核对；若合并后路径/行号变化，以合并后的 `git log -1` 复核。
- **未运行**：未执行 cargo/测试/构建/截图；`stats` 为脚本统计（括号配平 + 字段出现数），物种/群系等「0/101」是**文件内显式字段**口径（不含蓝图与注释）；`help title_en=0/50`、`warn` 28、`v0_demo` 17、`toast 20/narrative 12/tutorial 12/keymap 29/help 50` 均为精确切块统计；`EventCategory` 32、`EventKind` 144、`LifeEventKind` 16 为源码枚举计数；59 模板 = 27 显式 + 32 分类兜底（`DEFAULT_TEMPLATES` 解析），28 为 `template_id` 常量口径。
- **口径说明**：V0 最小键集 373 与「缺 key 数」（新建 183 / 单语 118）是**审校估算**（按 UI-SCR 页面控件与 FHE/ONB 验收点汇总），不是既有 CSV 的正式指标；样本键数见文件实际 `keys` 长度。
- **未做**：不改蓝图正文与总账；不替 `wb_data`/`wb_app` 写代码；不验证字体字形真实覆盖（`ui_text_corpus.txt` 是分支产物，未在 main）；不访问 `repos/`；未核对 `reports/`。
- **诚实性**：`ui_text_corpus.txt` 是字形语料不是文案表；`onboarding.ron` 的英文完整不等于运行时可用（schema 缺）；`content/README.md` 的 `total_ron_files 138` 与 `content/manifest.ron` 对账是内容包自述，本文未重跑 `check_content.mjs`（只读）。

---

## 9. 证据索引（文件:行）

**参考项目（只读）**
- `GAME_DEV_REQUIREMENTS.md:33-260`（UI-SCR-01…31）、`:724-770`（ART）、`:810-846`（PLY）、`:1164-1177`（D42/D43 MVP 分级）。
- `FHE_ONBOARDING_SPEC.md:10-24`（§0.0 V0 口径）、`:89-142`（FHE-S1…S5 玩家所见/失败信号）、`:172-198`（ONB-01…12 文案）、`:257-303`（FHE-T）。
- `CONTENT_ONBOARDING_TUTORIAL.md:549-568`（§5.8 12 个 `RefuseReason` key/文案）、`:570-627`（快捷键）、`:629-690`（toast/叙事）、`:692-758`（§8 本地化 key 规范/长度/伪本地化/无障碍）。
- `CONTENT_BESTIARY_EXPANDED.md:131+`（189 条 `中文名 / English`）、`:1089`（中文命名规范）。
- `CONTENT_WORLD_LORE.md:97-133`（26 群系旧表，含 `estuary`）、`:711-771`（27 条 `chron.*`）、`:1206`（27 条变更记录）。
- `CONTENT_BUILDINGS_ITEMS_TECH.md:139-165`（16 商品中文）。
- `CONTENT_ABILITIES_EFFECTS.md:284-420`（92 状态全表中文名）、`:1076-1100`（AE-T22/23、locales）。
- `synthesis/qa/content-abilities-effects-registry-addendum.md:4-22,80`（registry 39→94+2 别名）。
- `草案 03-世界生成与地形.md:706-740`（03 §4.10 26 群系 `English（中文）` 表）。
- `docs/examples/mods/example_mod/locales/{zh-CN,en}.ron`（`LocTable` 格式样例——此路径在 game 仓，见下）。
- 快照 commit 证据：`workspace/state` 不在本任务范围；本文直接以 `git show` 读取分支。

**game 仓（只读，main `b0eeaf6` 除注明外）**
- `content/powers.ron:1-6`（头注释）、`:9,22`（`PowerDef`）；`content/biomes.ron:8-11`；`content/goods.ron:7-22`；`content/recipes.ron`；`content/buildings.ron:14,25`；`content/tech.ron:15+`；`content/jobs.ron:13+`；`content/weather.ron:17-29`；`content/hazards.ron:15-28`；`content/registry.ron:13`（`status_effects` 39）；`content/creatures/batch1/01_deer.ron:7,10`、`batch1/41_person.ron:7-10`；`content/lore/*.ron`（races 12 `name_en`、其余 zh-only）；`content/lore/chronicle_templates.ron:11-33`（8 条）；`content/tools/author/data_creatures.mjs:19+`（41 `zh:`）。
- `content/onboarding.ron:22-31`（pack/ locales）、`:55-64`（`string_budgets`）、`:66-261`（12 步 §tutorial）、`:262-314`（keymap 29+8+5）、`:319-773`（52 tooltips）、`:776-847`（8 节 50 条）、`:850-871`（20 toast）、`:875-888`（12 叙事）。`content/README.md` §2/§3.4/§7（D-01…D-21）/§9/§10；`content/manifest.ron:21-31`（counts）。
- `crates/wb_api/src/view.rs:172-190`（`EntityExtView` 字段契约）、`:198-226`（结构体）、`:276-299`（`ACTION_KEYS`/`ACTION_LABELS_ZH`）、`:335-356`（`REASON_KEYS`/`REASON_LABELS_ZH`）、`:407-409`（`ANIM_KEYS`）、`:514`（`resolve_name` 默认 `None`）。
- `crates/wb_api/src/power.rs:54-81`（`RefuseReason` 12 变体）、`:97`（`Receipt`）；`crates/wb_api/src/content.rs:65`（`LocaleKey` 例 `creature.<id>.name`）；`crates/wb_api/src/session.rs:82,166,185,253,449`（`StartMode`/`SessionPhase`/`SessionEvent`/`SessionError`/`SPEED_LEVELS`）；`crates/wb_api/src/chronicle.rs:52-169`（`ChronicleView` 端口）。
- `crates/wb_sim/src/story/event.rs:184,336`（`EventCategory` 32 + `as_str`）、`:419,860`（`EventKind` 144 + `as_str`）；`crates/wb_sim/src/life/events.rs:37,143`；`crates/wb_sim/src/life/health.rs:93,110,133,148,173,293`；`crates/wb_sim/src/life/roster.rs:67,100,111,162,194`；`crates/wb_sim/src/life/needs.rs:78`；`crates/wb_sim/src/life/relations.rs:30`；`crates/wb_sim/src/life/mood.rs:372,397`；`crates/wb_sim/src/ai/rules.rs:66-210,635,784,865`；`crates/wb_sim/src/ai/utility.rs:60,261,489`；`crates/wb_sim/src/wx/params.rs:20,752`；`crates/wb_sim/src/wx/hazard.rs:52`；`crates/wb_sim/src/session/host.rs:194-228`。
- `crates/wb_app/src/main.rs:85`（窗口标题硬编码）；`crates/wb_app/src/lib.rs:61`（`USAGE`）；`crates/wb_save/src/error.rs:71-160`；`crates/wb_data/src/validate.rs:122,245-281`；`crates/wb_data/src/schema/content.rs:169,234,347,494`、`schema/creature.rs:849`（`loc`）；`crates/wb_render/src/audio/table.rs:452-751`（`ui_*` 24）、`:764+`（`pwr_*` 56）、`:1466`（`pwr_refuse`）、`:3548-3553`（`CUE_COUNT=270`）；`crates/wb_save/src/error.rs:71`（`LoadError`）。
- 分支只读：`feat/v0-12-hud-panels:crates/wb_app/src/ui/i18n.rs:9-100`（57 key）、`screens/mod.rs:234,311,363,454-466,771-772`、`state.rs:48-61`；`feat/i6-powers-handlers:crates/wb_sim/src/powers/registry.rs:154+`、`handlers.rs:10-21,110`；`feat/v0-06-fauna-behavior:crates/wb_sim/src/fauna/state.rs:153-314`、`events.rs:24-101`、`view.rs`；`feat/v0-17-chronicle-feed:crates/wb_sim/src/chronicle/templates.rs`（`DEFAULT_TEMPLATES` 59）、`recorder.rs:151-171,293-313,587-603,707-778`；`feat/v0-04-content-bundle:crates/wb_sim/src/content/*`；`feat/content-registry-addendum:content/registry.ron:13`；`feat/i6-fonts-ui-assets:assets/ui/{theme.ron,ui_text_corpus.txt,README.md}`、`assets/fonts/*`。

---

*报告完（content-ui-strings-audit，2026-12-18，快照 game main `b0eeaf6`；只读审校；未改 game 仓）。*


---

## 10. 修复复核（`content-lang-pack`，2026-12-18）

> 复核对象：game 分支 **`feat/content-lang-pack`**，commit **`445e16d`**（基于 `main@9a12f0e`；worktree `E:/新worldbox项目调查/game-worktrees/content-lang-pack`；**未 push、未合 main**）。详报：`game/docs/CONTENT_LANG_PACK_REPORT.md`。本节由实现子进程 append（审计全文未改）。

**一句话**：落盘 `content/lang/zh_cn.ron` + `en.ron`（各 **1398 键**，键集/占位符完全一致）与 `wb_data::loc`（`LocTable`/`LocBundle`/`parse_loc_file`/`load_lang_dir`/`validate_tables`，`SourceSet.lang` → `Loaded.loc`，6 个 `E-LOC-*` 诊断码）；真实内容包加载 **errors=0、warnings 不变**（`W-UNKNOWN-FILE` 仍 7）；新增 24 测试（11 单测 + 13 集成）全过；`wb_data` 103 测试全过；`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`check_content.mjs`、`check_ron_balance.mjs` 通过。

**覆盖（每语 1398 键）**：物种 101/101（zh 内容注释 + en bestiary 85 + 新拟 16）· 群系 26/26（03 §4.10，含 `rocky_wasteland`）· 商品 16/16 · 建筑/科技/职业/配方各 12/12 · 神力 name/desc/tip 52/52 + warn 28 · 状态 name+desc 94/94（92 + `trample`/`surprise` 旧别名）· 动作 12 · 原因 15 · 死因 15 · 编年史 67（v0-17 27 显式 + 32 `chron.cat.*` + lore 8，零碰撞）· 事件分类 32 · 天气 13 · 灾害 14 · lore 显示名 95 · 教学 59 键（12 步）· 帮助 8 节 + 50×title/body（**`title_en` 0/50 → 50/50**）· 快捷键 29 · toast 20 · 叙事 12 · 操作回执 `ui.toast.{applied,undone,refused,duplicate,autosaved,saved}` · 错误 129 键（`LoadError` 7+hint、`SessionError` 5+hint、50 个 E-* 码 message+hint、`error.content.summary`、`ui.error.*`、`ui.refuse.detail.*` 4）· `ui.*` 243 键（`ui_strings.sample.ron` 327 键全部并入 + 扩充 `ui.speed.x5/x10`、`ui.new.summary`、`death.*` 等）。

**缺口状态对照**：

| 审计项 | 状态 | 证据/说明 |
|---|---|---|
| P0-01 本地化表与解析链 | **已修**（`OnboardingPack` schema 仍 open） | `content/lang/{zh_cn,en}.ron`；`wb_data::loc`（`LocTable`/`LocBundle`、`get` 回退 请求 locale→zh_cn→en、`t` 再兜底 key、`display_name` 派生 `<loc>.name` 且 `bld.`→`building.`）；`load_dir` 识别 `lang/` 桶；重复 key/缺字段/缺键/占位符/locale 重复 → `E-LOC-*` |
| P0-02 101 物种 0/101 | **已修** 101/101 zh+en | `creature.<id>.name`；测试 `t03/t04`；16 个 batch1 id 无英文源（新拟，O-1） |
| P0-03 神力不可达 | **文本已修；运行链 open** | `power.<id>.{name,desc,tip,warn}` 52/52/52/28（onboarding 逐字，`t05` 锁一致）；`registry.rs`/`OnboardingPack` 合并后改查 lang |
| P0-04 群系/商品/配方 | **已修** | 26/16/12 zh+en（+天气 13、灾害 14）；`t04` 遍历 `Loaded` 全部 `loc` 均可 `display_name` |
| P0-05 第一屏/HUD 中文 | **文案已备；wb_app 代码未改** | `ui.*` 243 键（sample 327 并入、`ui.speed.x5/x10`、`ui.new.summary`、`ui.season.*`）；`wb_app` 分支 i18n/硬编码 `1X/2X/4X`、`LAND 52P` 待合并期迁移（O-6） |
| P0-06 编年史/事件文本链 | **文本已备；运行链 open** | `chron.*` 67 双语、`event.cat.*` 32 双语、toast 20、叙事 12；main 仍无 `SimChronicle`；`{power}` 仍 `#{n}` 待 v0-17 合并改显示名（O-4） |
| P0-07 观察器字段/枚举 | **文本已修** | `ui.observer.*` 23、`ui.sex.*`/`ui.lifestage.*`/`ui.needs.*`/`ui.rel.*`、`action.*` 12/12、`reason.*` 15/15（en 补齐）、`status.*` 94 name+desc、`death.*` 15 |
| P1-01 全量英文 | **大部分已修；lore 长文本 open** | 上列全部双语；lore 仅 name（O-3）、状态 desc 新撰（O-2） |
| P1-02 状态 94 | **已修** | `status.<id>.name` + `.desc` 94×2 |
| P1-03 快捷键 29 标签 | **已修** | `ui.key.<action>` 29×2 |
| P1-04 `chron.*` key 分叉 | **表已统一；代码侧 open** | 主表 = v0-17 27 显式 + 32 `chron.cat.*`；content lore 8 条无冲突并入；`{power}` 数字占位待改（O-4） |
| P1-05 命名漂移 | **文案侧已裁；代码侧 open** | 报告 §5 权威/别名表：引火/启智/消灾/召神话生物/生物·文明/干旱 vs 大旱/恶龙 vs 赤龙/`rocky_wasteland`/`bld.` 别名/冰冻；`registry.rs`、`recorder.rs label_zh` 待合并期删双源 |
| P1-06 扩展域 schema | **部分**（仅 `LocTable`） | `OnboardingPack/WeatherTable/...` 仍 open（O-5） |
| P1-07 本地化门禁 | **部分** | key 集/占位符/重复/空 key/locale 重复已进 `wb_data` 加载期；`string_budgets` 长度、`qps_ploc`、字形覆盖 411 字未做（O-8） |
| P1-08 错误中文人话 | **已修** | `error.save.*` 7+hint、`error.session.*` 5+hint、50 E-* `.message/.hint`、`error.content.summary`、`ui.error.*`、`ui.refuse.detail.*` 4（W-* 与更多 handler detail 待补 O-9） |
| P1-09 action/reason en | **已修** | `action.*` 12、`reason.*` 15 双语；`Intent` 未入 UI 表 |
| P1-10 操作回执 toast | **已修**（文案） | `ui.toast.applied/undone/refused/duplicate/autosaved/saved`；字幕文本归 V1 |

**与样本的差异**：`ui_strings.sample.ron` 327 键全部并入；4 条被权威表覆盖：`status.freezing.name` 冻结→**冰冻**（蓝图 §3）、`event.cat.{tech_discovery,myth_deity,disaster_natural}` en 微调（`Tech & Discovery` / `Miracles, Doom & Wrath` / `Natural Disasters`）。

**门禁与既有失败**：
- ✅ `cargo fmt --check`；✅ `cargo clippy --workspace --all-targets -- -D warnings`；✅ `cargo test -p wb_data`（103 passed：lib 33 含 loc 11、lang_pack 13、content_pack 3、其余 56 + doc 1）；✅ `check_content.mjs` / `check_ron_balance.mjs`（140 files / 815,783 bytes）；✅ `content_pack.rs` 原有 `errors=0` / `W-UNKNOWN-FILE=7` 断言不变。
- ⚠️ `cargo test --workspace --locked` 有 **3 个既有失败**（**非本分支引入**）：`wb_headless::full_stack::t01_worldgen_512_seed135_gold_and_invariants`（`full_stack.rs:583` 期望 `gen_version=2`，实际 3，因 `wb_world::gen::rng` 已升 `GEN_VERSION=3` 而金值未重录）、`wb_world::gen::progress::progress_tests::p11_golden_not_regressed`（v2 金值 `5fc84003…` vs v3 `1c49dd3e…`）、`wb_world::gen::seed_share::tests::t17_unicode_and_overlong_inputs`（`tests.rs:1329` 期望 Err 实际 Ok）；其余 `--exclude wb_headless` 全过（wb_api/wb_app/wb_core/wb_data/wb_mod/wb_narrative/wb_net/wb_path/wb_render/wb_save/wb_sim）；`wb_headless` 的 `cli` 33 过、`full_stack --skip t01` 15 过 2 ignored。旁证：任务开始时 main 主工作树 `git status` 恰有 `wb_headless/tests/full_stack.rs`、`wb_world/src/gen/{progress_tests.rs,seed_share/tests.rs}`、`wb_world/tests/gen_golden.rs`、`wb_world/results/*` 未提交改动（M-14 哈希单源 GEN_VERSION 2→3 在飞），本分支从 `9a12f0e` 干净检出故复现。
- 环境注记：E: 盘在任务中途写满（0 MB，后回升 ~250 MB），cargo 目标目录改用 `D:\rust-target-lang`（未写 C 盘、未删他人产物）。

**仍 Open（主进程可派后续）**：O-1 16 个 batch1 物种 en 名新拟待审；O-2 新撰 en 文案（帮助标题 50、状态简述 94、配方 12、快捷键、lore en、错误）术语审校；O-3 lore 长文本 en / `story.*` / 图鉴 `desc/plural`；O-4 v0-17 编年史渲染改查 lang 并改显示名占位（`{power}/{weather}/{hazard}/{reason}`）；O-5 `OnboardingPack`/weather/hazards/buildings/tech/jobs/lore schema；O-6 `wb_app` I18n 接入 `Loaded.loc` 并替换硬编码/`1X/2X/4X`/`LAND 52P`；O-7 Mod `locales/` overlay；O-8 `qps_ploc`/`string_budgets`/字形覆盖门禁；O-9 `W-*` 错误映射与更多 handler `InvalidParams` detail；O-10 `weather.ron` 短名 vs v0-17 长名收口（代码双源）；O-11 生成脚本未入库；O-12 `source_hash` 现含 `lang/*.ron`（`data_hash`/`rule_hash` 不变）。

*修复复核完（content-lang-pack · `445e16d` · 2026-12-18）。*
