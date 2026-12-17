# 内容 / 可玩性审校报告（`content-playability-review`）

> 任务：`content-playability-review`（U40 可玩性、`GAME_DEV_REQUIREMENTS.md` 内容相关 F/PLY/ART 需求、`V0_PLAYABLE_SLICE.md` V0 垂直切片所需内容、`FHE_ONBOARDING_SPEC.md` 首小时内容）。
> 只读范围：`E:\新worldbox项目调查\game`（`content/**`、`crates/wb_data/tests/content_pack.rs`、`crates/wb_world`、`crates/wb_render`、`docs/CONTENT_FIX_REPORT.md`、`docs/I6_CONTENT_REPORT.md`、`docs/CONTENT_BATCH2_REPORT.md`）+ 只读 `git show` 在飞分支 `feat/i6-powers-handlers`（`b65b427`）、`feat/i6-real-assets-a1`（`9061d24`）+ 只读查看 `game-worktrees/{v0-04-content-bundle,v0-05-session-bootstrap,v0-06-fauna-behavior,v0-17-chronicle-feed,i6-fonts-ui-assets}`；参考蓝图 `synthesis/blueprint/{GAME_DEV_REQUIREMENTS,V0_PLAYABLE_SLICE,FHE_ONBOARDING_SPEC,CONTENT_BESTIARY_EXPANDED,CONTENT_WORLD_LORE,CONTENT_ABILITIES_EFFECTS}.md`。
> 快照：`game` main `53b5d43`（`merge(arch): wb_sim::Simulation composition root`）；审校过程中主进程在 game 工作目录进行中的一次合并使 HEAD 推进到 `1f5be7e`（`git status` 有未提交改动与 `UU crates/wb_path/src/flow.rs`，**与本任务无关**；`git status -- content` 为空）。`content/` 自 `46f4fda`（merge content batch1+batch2）合并后未变更（`git diff 46f4fda..main -- content` 为空，最后一次触及 content 的提交为 `3652d11`/`5ca7839`）。本报告未修改 game 仓任何文件、未做任何 git 写操作；只读运行了 `cargo test -p wb_data --test content_pack`（`CARGO_TARGET_DIR=E:\rust\target`）与 `node content/tools/*.mjs content`。
> 证据标记：凡"实测"均给出命令/输出；凡"审校判断"为只读推演；`[设计]`/`[已知]` 引用作者文档自述。

---

## 0. 结论摘要

**一句话**：`content/` 内容包的数据质量与工程化程度**高**（真实 `wb_data` 加载 0 error、101 物种/104 规则/26 群系/52 神力/12 配方/122 条 lore 全部自洽解析；12 个示范神力与 content 神力 id/中英文名/分类/冷却/参数**逐条 0 差异**），**作为 V0 垂直切片的"数据底座"基本够用**；但**"内容 → 美术/渲染/运行期"的对齐层存在 4 个 P0 断裂**——生境索引错位（渲染/资产用旧 26 序 vs 世界生成/内容用 `BIOME_KEYS` 序）、物种 id 三源分裂（美术 45 个旧样例 id vs content 101 个 id vs V0-05/V0-06 内置 `rabbit`/`bird`）、V0 神力清单与 handler/onboarding 标记不一致（V0-P08 要的"闪电/投放兽"未实现，`v0_demo` 17 项中 12 项无 handler）、内容投影契约不足（`SpeciesView`/`PowerDefView` 缺 diet/prey_of/habitat/名称/描述/参数，`onboarding.ron` 未被 V0-04 加载）。**不修这 4 项，V0-P03/P06/P08/P12 只能靠硬编码假数据通过，违背 D40「单世界单真相」**。

| 维度 | 评分 | 简评 |
|---|---:|---|
| V0 内容就绪（物种/神力/群系/天气/灾害/模板） | 6.0 | 数据齐但 id/序/投影未对齐 V0 消费方；12 示范神力字段完全对齐；V0 编年史模板靠内置兜底 |
| 数据质量与一致性（101 物种 / 52 神力 / 26 群系） | 8.0 | 真实加载 0 error；prey_of 反向 142 边 0 失配 0 环；分类分布与 21 章一致；数值无离谱/重复；少量命名与文档漂移 |
| 引用完整性（规则 / lore / lineage） | 7.0 | wb_data 域内 0 悬空；扩展域 lore 悬空引用 6 类（神祇化身 3、种族起源 2、信仰圣地 9、建筑/科技/职业/配方 D-12 已登记）；4 个规则 tag 无物种携带 |
| 与美术/渲染对齐（V0-P03 / V0-13） | 4.0 | 资产 45 物种仅 15 与 content 重合、86 物种无精灵、无 `person`/无建筑；terrain 26 群系顺序错位；52 神力图标资产仅覆盖 17、35 缺且 16×16 未达 32×32 规范 |
| 工程化与可验证性 | 8.5 | `check_content`/`check_batch2`/`recompute_prey_of`/`content_pack.rs` 四道门；独立 Python 复核全部计数一致；文档详尽（但部分计数过时） |
| **总评** | **6.8 / 10** | **有条件通过**：内容本身可作 V0 底座；V0 出口前必须闭合 4 个 P0（主要为对齐层，工作量 S–M），P1 12 项中 V0 相关 4 项应进 V0 波次，其余进 C1/content-* 批次 |

**问题计数：P0 × 4 / P1 × 12 / P2 × 10**（详表见 §5）。

**实跑结果（只读）**：

| 检查 | 命令 | 结果 |
|---|---|---|
| Rust 真实加载门禁 | `cargo test -p wb_data --test content_pack --locked` | **3 passed / 0 failed**：101 文件解析、0 error；creatures defs 101 / concrete 163；rules 104；biomes 26；powers 52；goods 16；recipes 12；warnings 44（7 `W-UNKNOWN-FILE` + 8 `W-RULE-CONST` + 27 `W-RULE-NO-SUBJECT-TAG` + 2 `W-LINT-HP`） |
| 作者自检 | `node content/tools/check_content.mjs content` | `ok=true, errors=0, warnings=35`（27+8）；counts 与 manifest 一致 |
| batch2 专项 | `node content/tools/check_batch2.mjs content` | `OK (0 errors, 0 warnings)`；batch2 60 / 总 101 / 0 重复 |
| prey_of 反向 | `node content/tools/recompute_prey_of.mjs content --check` | 101 物种 / **142 条 prey 边** / 0 mismatch / 0 cycle（README 写 131 条，已过时） |
| RON 配平 | `node content/tools/check_ron_balance.mjs content` | 138 `.ron` / 633,370 B / 0 failed |
| 独立 Python 复核 | 自写解析（未用作者脚本） | 101 物种、104 规则（96+8 模板）、26 群系、52 神力、13 天气、14 灾害、12 建筑/科技/职业、12 配方、16 商品、101 谱系、122 lore 条目、52 tooltip；id 唯一；biomes/registry/wb_world 顺序逐项一致 |

---

## 1. ① V0 可玩性内容缺口（逐项）

### 1.1 初始物种与食物链（V0-05 / V0-06 / V0-P06 / PLY-07）

**结论：content 的生态数据足够驱动 V0-06 最小行为，但"哪只动物生在哪"的表缺失，且三处物种 id 不一致。**

1. **V0 需要的 8–12 种全部存在**：V0-P06/V0-13 列举的"鹿/狼/兔/羊/野猪/鱼/鸟/龙 + 人"在 content 中为 `deer`（斑鹿）、`wolf`（灰狼）、`hare`（白兔）、`sheep`（绵羊）、`boar`（野猪）、`fish`（银鳞鱼）、`swallow`/`eagle`/`gull`/`falcon`/`heron`/`owl`（鸟）、`dragon`（恶龙/赤龙）、`person`（人）。额外可用：`bison`、`reindeer`、`goat`、`panda`、`tiger`、`bear`、`croc`、`owl`、`spider` 等。
2. **diet/prey_of 可驱动最小行为（实测）**：
   - `deer`：`diet: [Plant("grass"), Plant("leaves"), Fruit]`，`habitat: [forest, grove, meadow]`，`lod_class: Stat`；`wolf`：`diet: [Prey("deer"), Prey("hare"), Prey("sheep"), Prey("boar"), Prey("reindeer"), Prey("moose")]`，`habitat: [pine, grove, savanna, tundra, forest]`，`lod_class: Individual`。**狼-鹿在 forest/grove 有栖息重叠，`prey_of` 反向一致**，可直接支撑 `first-accident` 狼追鹿最小子集。
   - 全包 101 物种 `prey_of` == `diet` 中 `Prey(...)` 的反向闭包（142 边、0 自指、0 未知、0 环；`content_pack.rs` 3 个测试 + `recompute_prey_of.mjs --check` 实测通过）。
   - 食性变体统计：Grazer 15 / Predator 53 / Omnivore 7 / mythic 20（作者口径）；`diet` 无空；`Plant(...)` 全部 ∈ `registry.forage`（14 项）；`habitat` 全部 ∈ 26 群系；`tags` 全部 ∈ `registry.tags`（83）。
3. **缺口 A：没有 `biome → 初始动物` 生成表**。`content/` 无 `biome_fauna.ron` 或等价权重表（`docs/I6_CONTENT_REPORT.md:137` 把 `biome_fauna.ron` 列入 C2 后续）。V0-05 用内置 8 物种硬编码（`game-worktrees/v0-05-session-bootstrap/crates/wb_sim/src/session/bootstrap.rs:410-520`），且其栖息群系是超集：`deer` 内置含 `GRASSLAND/SAVANNA/PINE/TUNDRA/PLATEAU/SWAMP`，content `deer` 只有 `forest/grove/meadow`；`wolf` 内置含 `MEADOW/GRASSLAND/BADLANDS/PLATEAU`，content 无。V0-04 接入后动物分布会明显收缩（例如 seed 3271 的河谷若为 meadow/grassland，`deer` 只在 meadow 出现、`wolf` 不出现），**`first-accident` 狼版能否出现取决于生成群系**，需在 V0-04 接入时验证并可能补 `biome_fauna.ron`（见 P1-02）。
4. **缺口 B：V0-05/V0-06 内置物种 id 与 content 不一致**：
   - V0-05 `default_fauna_species()`：`deer`、`wolf`、**`rabbit`**、`sheep`、`fish`、**`bird`**、`boar`、`dragon`（`bootstrap.rs:414/430/446/479/506`）；V0-06 `species.rs:15-28` 常量 `SPECIES_DEER/WOLF/RABBIT/BIRD/FISH`，`name: "rabbit"`/`"bird"`（`species.rs:224/252`）。content 无 `rabbit`/`bird`（是 `hare` 与 `swallow/eagle/...`）。6/8 直接命中，2 个（rabbit→hare、bird→swallow 或 eagle）需改名或加别名表。
   - V0-05 报告自述"内置 8 物种对齐 V0-13 美术物种"（`docs/V0_05_SESSION_BOOTSTRAP_REPORT.md:93`）——但 V0-13 美术分支的 45 物种来自旧样例 `crates/wb_data/data/creatures/`（`wolf_grey`/`fish_school`/`red_dragon`/`hawk_storm`），与 content id 又不同（见 §3.7、P0-02）。
5. **缺口 C：V0-04 内容投影不暴露行为字段**。`feat/v0-04-content-bundle` 的 `SpeciesView` 只有 `{id, name_key, sprite, tags, hp}`（`crates/wb_api/src/content.rs:232-243`），**没有 `diet`/`prey_of`/`habitat`/`lod_class`/`locomotion`/`myth_tier`/`sapience`**。V0-06 适配层若只消费 `ContentBundle`，无法从 content 推导"谁吃谁、住哪、怎么动"；目前 V0-06 因此自带 5 物种内置表。要么扩 `SpeciesView`（建议），要么 V0-06 直接经 `wb_sim` 读 `wb_data::Loaded`（绕过 bundle，违背"单一内容门面"）。
6. **缺口 D：LOD 语义冲突**。V0-06/V0-13 把 `deer`/`hare`/`fish`/`swallow`/`sheep` 当作可观察个体与精灵渲染，但 content 中它们 `lod_class` 为 `Stat`（deer/hare/fish）或 `Herd`（sheep/swallow）；按 04/05 章口径 `Stat`=LOD0 纯统计、无个体行为。V0 的最小 `fauna` 事实上是"对全部 V0 物种按 LOD2 个体处理"的降级实现，需在 V0-06 报告里明示例外（或选 `Individual` 类：`wolf`/`boar`/`falcon`/`owl`/`bear`/`tiger`/`croc`）。**不阻塞**，但会影响后续 i6-eco 接入时的口径统一（P1-11）。

### 1.2 12 示范神力与 content `powers.ron` 对齐（逐条核对）

**结论：12 个示范 handler 的 id 全部真实存在于 `content/powers.ron`（52 条），中英文名、6 分类、半径、强度、冷却、信仰消耗、参数（名/上下界/默认）与 `content/onboarding.ron` 的 52 条 `PowerTooltip`、`feat/i6-powers-handlers` 的 `POWER_DEFS` 镜像三处 0 差异（独立 Python 比对，name/category/cooldown/params 全部相等）。**

| # | handler id | 中文 / English（tooltip） | 分类（21 章 6 类） | 半径 base/max | 强度 | 冷却 | 参数（默认/范围） | content 位置 |
|---:|---|---|---|---:|---:|---:|---|---|
| 1 | `raise` | 抬升 / Raise | terrain | 30 / 64 | 600 | 0 | `strength` 600/0–1000 | `powers.ron:14` |
| 2 | `lower` | 下沉 / Lower | terrain | 30 / 64 | 600 | 0 | `strength` 600/0–1000 | `powers.ron:27` |
| 3 | `rain` | 降雨 / Rain | weather | 45 / 64 | 700 | 8 | `ttl` 300/100–900 | `powers.ron:88` |
| 4 | `lightning_storm` | 雷暴 / Thunderstorm | weather | 55 / 64 | 600 | 40 | `count` 5/1–8 | `powers.ron:140` |
| 5 | `fire` | 引火 / Ignite | cataclysm | 10 / 38 | 600 | 0 | `intensity` 600/0–1000 | `powers.ron:218` |
| 6 | `quake` | 地震 / Earthquake | cataclysm | 64 / 64 | 700 | 60 | `magnitude` 700/0–1000、`radius` 100/70–225 | `powers.ron` |
| 7 | `meteor` | 陨石 / Meteor | cataclysm | 35 / 64 | 600 | 60 | `fall_ticks` 10/5–60、`ignites` 1/0–1 | `powers.ron` |
| 8 | `spawn_person` | 降生 / Spawn Person | life | 0 / 1 | 0 | 0 | `count` 1/1–16、`age` 1/0–2 | `powers.ron:387` |
| 9 | `heal` | 治愈 / Heal | life | 30 / 50 | 500 | 40 | `radius` 30/15–50 | `powers.ron` |
| 10 | `bless` | 祝福 / Bless | faith | 24 / 64 | 400 | 40 | `blessing_id` 0/0–63 | `powers.ron:543` |
| 11 | `curse` | 诅咒 / Curse | faith | 24 / 64 | 400 | 40 | `blessing_id` 0/0–63 | `powers.ron` |
| 12 | `cancel_hazard` | 消灾 / Cancel Hazard | control | 32 / 64 | 0 | 0 | `radius` 32/1–128 | `powers.ron:660` |

**但 V0 口径不一致（P0-03）**：

- `V0_PLAYABLE_SLICE.md` V0-P08 要求「点燃、降雨、**闪电**、创造生物（投放**人/兽**）、**祝福**（+可选陨石）」；`V0_PLAYABLE_SLICE.md:492` V0-07 也写 `lightning`（击点+起火/伤害）与 `spawn_herd`。而 `feat/i6-powers-handlers` 实现的是 `lightning_storm`（**`lightning` 为占位**，调用返回 `Refused(InvalidParams("power handler not implemented"))`）与 `spawn_person`（**`spawn_herd` 为占位**）。V0-P08 的 5 项中：点燃 ✓、降雨 ✓、闪电 ✗（只有雷暴）、投放人 ✓、投放兽 ✗、祝福 ✓、陨石 ✓。→ 要么把 V0-P08 的"闪电"改为"雷暴"、去掉"投放兽"或实现 `spawn_herd`（可复用 `spawn_person` 的 EntityOp 路径 + 物种参数），要么把 `lightning` 加入 handler。
- `content/onboarding.ron` 的 `v0_demo: true` 标了 **17 项**：`rain, lightning, fire, quake, volcano, tsunami, spawn_person, spawn_tribe, spawn_herd, spawn_tree, spawn_building, summon_myth, heal, harm, fund, mediate, undo`（`onboarding.ron:376/401/464/473/482/491/581/589/597/605/613/622/646/655/663/671/741`）。与 handler 12 项的交集只有 **5 项**（rain/fire/quake/spawn_person/heal）；`v0_demo` 中 12 项无 handler（lightning/volcano/tsunami/spawn_tribe/spawn_herd/spawn_tree/spawn_building/summon_myth/harm/fund/mediate/undo）；反过来 handler 已实现的 `bless`/`curse`/`meteor`/`raise`/`lower`/`lightning_storm`/`cancel_hazard` 未标 `v0_demo`。若 V0 神力面板按 `v0_demo` 过滤，玩家会看到 12 个"即将推出"按钮；若不按，则 V0 实际可用 12 项与文档不一致。必须由主进程统一一份 V0 神力清单（见 §6 建议②）。
- `bless`/`curse` 在 tooltip 的 `scope` 为 `target_or_area`，handler 实际为圆形半径 24 加 `Modifier(Bless/Curse)`；`blessing_id` 参数 0..63 与 `lore/blessings.ron` 12 条的 id 之间**无顺序映射表**（P2-08）。

### 1.3 UI 需要的图标 / 物种名（zh/en）/ 描述

1. **神力名称/描述/提示**：`content/onboarding.ron` 的 52 条 `PowerTooltip` 齐全——`name_zh/name_en/desc_zh/desc_en/tip_zh/tip_en` 全非空，28 条带 `warn_*`，52 个 `icon_*` 唯一，与 `powers.ron` 52 条 id 一一对应（实测 52/52，无缺无多）。`desc_zh` 示例：「在局部降下一场雨，湿润土地并浇灭火焰。」文案质量合格，无中英混排错误（扫描 zh 字段：0 处半角逗号、0 处双空格；含拉丁字母的 26 条均为 `Ctrl+Z`/`tick`/`Mod` 等合理术语）。
2. **但 `onboarding.ron` 没有 Rust schema、未被 V0-04 加载**：`wb_data` 无 `OnboardingPack` 类型（`content/README.md:162-172`；`docs/I6_CONTENT_REPORT.md:9` 明示"check_content 未做 onboarding 全量解析，仅正则抽 52 tooltip id 与计数"）；`feat/v0-04-content-bundle` 的 `classify_content_path` 把 `onboarding.ron` 归入 `Other`/忽略（`crates/wb_data/src/source.rs` 路径桶只有 schema/registry/creatures/rules/biomes/powers/goods/recipes/chronicle_templates/other）。`PowerDefView` 也没有 `name/desc/icon/category(6 类)/params/enabled/undoable`（`crates/wb_api/src/content.rs:206-228`，只有 `kind: u8` 5 类 + 半径/强度/消耗/冷却/tags）。→ V0-12 神力面板若从 `ContentBundle` 派生，只能显示裸 id 或硬编码中文名（P0-04）。
3. **物种名/描述缺失（机器可读）**：`CreatureDef` 只有 `loc: "creature.<id>"` 与 `sprite: "<id>"`；101 个物种的中文名只存在于文件头注释（如 `// [1] 斑鹿 (deer)`，`content/creatures/batch1/01_deer.ron:2`），英文名不存在；**没有 `lang/zh_cn.ron`、`lang/en.ron` 或任何 `locales/` 表**（`docs/I6_CONTENT_REPORT.md:137` 把它列入 C2）。`lore/races.ron` 是唯一带 `name_en` 的 lore 域（12 条），其余 13 个 lore 域（deities 14、faiths 12、blessings 12、myths 8、eras 7、festivals 8、origin_myths 6、dooms 5 等）**只有 `name_zh`，无英文**。→ V0 观察器/悬停提示条对动物显示物种名、V0-P01"中文正常"、V0 图鉴都需要一张 `creature.<id>.name` 表（P1-01）。`person` 的姓名由程序化命名生成，不依赖此表。
4. **图标覆盖（资产分支）**：`feat/i6-real-assets-a1` 45 个 16×16 图标中与 52 个 tooltip `icon_*` 重合 **17 个**（13 个 `icon_power_*` + `icon_spawn_building/person/tree` + `icon_speed_pause`），**35 个缺失**（含 `icon_spawn_herd/tribe`、`icon_power_fund/harm/mediate/summon_myth/undo/doom/abundance/...`）；资产另有 `icon_power_smite`（content 无此神力）与 28 个非 tooltip 图标。V0-13 要求 32×32 网格/28×28 内容/2 px 留白/1 px `#2a1a12` 描边，资产是 16×16（作者报告已列为 open）。在飞 WIP `game-worktrees/i6-fonts-ui-assets` 有 39 个 32×32 `ui_icon_*`（`assets/ui/icons.json`，`spec_alias` 仅覆盖 3 个 tooltip 图标：`icon_power_cancel_hazard`、`icon_power_undo`、`icon_speed_pause`），尚未提交。→ V0 至少需要：5 个 V0 神力图标 + 6 个工具栏 + 导航（≥12），目前两分支合起来可凑但 id 体系未统一（P1-08）。

### 1.4 编年史模板（V0-P09 / V0-17 / FHE-T08）

- `content/lore/chronicle_templates.ron` 只有 **8 条**，全部是"宏大历史"级：`chron.realm_founded`、`chron.leader_changed`、`chron.dynasty_changed`、`chron.war_declared`、`chron.city_fallen`、`chron.faith_founded`、`chron.dragon_slain`、`chron.doom_started`（`chronicle_templates.ron:13-38`）；占位符与 `args` 一一对应（实测 8/8 无失配），文本质量良好。
- **V0 需要的类别全部不在其中**：世界创建（`WorldCreated`）、出生、死亡、神力使用/拒绝/撤销、天气变化、灾害开始/结束。V0-17（`feat/v0-17-chronicle-feed`）在 `crates/wb_sim/src/chronicle/templates.rs` 内置了 32 类兜底模板（`chron.world_created`、`chron.birth`、`chron.death`、`chron.power_used`、`chron.power_refused`、`chron.weather_change`、`chron.hazard_started`、`chron.hazard_ended` 等，`templates.rs:67-125`），且 `wb_sim::story::EventKind` 当前**没有** `WorldCreated`/`PowerUsed`/`PowerRefused`/`WeatherChange`/`HazardStarted`/`HazardEnded`（144 个枚举值实测无这些名字；powers 分支用 `Custom`/`DisasterStruck`/`MiracleWitnessed` 等近似映射，并在 `I6_POWERS_HANDLERS_REPORT.md` §9 建议追加）。→ **V0 可通过内置模板跑通**（V0-17 已覆盖），但 content 不是 V0 编年史文案的真源；应在 `chronicle_templates.ron` 补 10–15 条 V0 键（`chron.world_created`/`chron.birth`/`chron.death`/`chron.power_used`/`chron.weather_change`/`chron.hazard_started`/`chron.hazard_ended` 等），并让 `parse_chronicle_templates` 能读（P1-03）。
- `content/onboarding.ron` 的 12 条 `narrative_templates`（`log.person.born`/`log.person.died`/`log.hazard.fire`/`log.power.rain` 等，`onboarding.ron:875-888`）与 20 条 `toast_templates` 可作为 V0 toast/日志文案来源，但同样未加载、无 schema。

### 1.5 世界预设 / 火种 / 群系 / 天气 / 灾害 / 神话

| V0 需要 | content 状态 | 判定 |
|---|---|---|
| 新手预设 1024²/3271/火种/「初火界」/2–4 处×3–6 户×2 成人/预热 150/presim 800 | `onboarding.ron:28-52` `NewPlayerWorld` 全部有（`world_name: "初火界"`、`seed: 3271`、`hearth_sites 2–4`、`households 3–6`、`adults 2`、`spin_up_cycles: 150`、`presim_ticks: 800`、`start_races` 7 个均存在） | **有数据但未加载**（P0-04/P1-09）；V0-05 用代码默认值 |
| 26 群系与 `TerrainBase`/世界生成一一对应 | `content/biomes.ron` 顺序与 `wb_world::gen::biomes::BIOME_KEYS`（`biomes.rs:73-100`）**逐项一致**（0 `rocky_wasteland` … 25 `swamp`）；`registry.biomes` 同序；物种 `habitat` 0 越界 | **一致**（但渲染/资产侧错位，见 P0-01） |
| 天气 13 种 | `weather.ron` 13 条 id/kind 0–12 = `wb_sim::wx::WeatherKind` 0–12 逐项一致；`thunderstorm` 有 `storm: 255`；10 类 `CellParams` | **一致** |
| 灾害 14 种 | `hazards.ron` 14 条 code 0–13 与 `HazardKind` 0–13 一致；9 参数类 + 2 事件类 | **一致** |
| 神话（V0 龙） | `lore/myths.ron` 8 条（`red_dragon/kraken/roc/cyclops/phoenix/treant/solar_avatar/storm_avatar`）；`creatures` 有 `dragon`（`myth.state_table: Some("sm_dragon")`，`35_dragon.ron:34`）；**`sm_dragon` 等 23 张状态表只有 registry 里的 id，没有 `sm_*.ron` 定义文件**；`red_dragon` 是 `dragon` 的别名（已知 D-11）；`storm_avatar` 无 CreatureDef | **V0 部分缺**（P1-04）；V0-P08 不要求龙，ONB-10 可跳过；`first-accident` 龙版（PLY-07）与 F-110 需要 `sm_dragon.ron` 9 状态 |
| 火种开局建筑 | `buildings.ron` 有 `campfire`、`house_small`（`buildings.ron:11-35`）等 12 座；资产分支**无建筑精灵** | 数据够、美术缺（P1-08） |
| 玩家物种 `person` | `creatures/batch1/41_person.ron` 完整（hp 80、2 攻击、三阶段 child/adult/elder、`faction_kind: Player`） | **有**；资产分支无 `person` 精灵 |

---

## 2. ② 质量与一致性抽样

### 2.1 101 物种命名 / 属性 / 平衡

- **规模与构成**：batch1 41 + batch2 60 = 101 文件；101 base + 62 `pale` 变体 = 163 concrete；`lod_class` 分布 `Stat 13 / Herd 15 / Individual 52 / Hero 21`；`myth_tier` 分布 `0:52 / 1:12 / 2:17 / 3:15 / 4:5`；`brain.model`：`Utility 94 / StateTable 6 / Fsm 1`；`reproduce.mode`：`Sexual 65 / none 34 / Spores 1 / Asexual 1`。
- **数值平衡（独立扫描 101 条）**：
  - HP 范围：Stat 4–65（中位 8）、Herd 3–140（中位 20）、Individual 8–2600（中位 92.5）、Hero 600–9000（中位 2500）；`hp > 900` 且 `myth_tier == 0` 的为 **0**（高 HP 巨兽 `mammoth 1300`/`giant_ape 1400`/`megalodon 2400`/`cave_worm 1100`/`sandworm 1100` 均为 T2/T3）。
  - 攻击均值 > 自身 HP 的 **0**；`run < walk` 的 **0**；`walk > 1.6` 的 **0**（最快 `hellhound 1.6`）；`walk==0 && run==0` 的 16 种全部有 `swim` 且 `layers` 含 `Water`/`Bed`（鱼/鲸/海怪/贝类），移动不缺失；`fly>0` 与 `Air/Sky` 层一致（无"有 Air 层但 fly=0"或反之）。
  - 完全同 HP+攻击签名的仅 `clam` 与 `swallow`（均 hp 10、无攻击），但生态位（Bed 滤食 vs Air 捕食昆虫）不同，非重复。
  - 典型三角：`deer hp 65` / `wolf hp 50、bite 2d6+4（均 11）` / `person hp 80、strike 1d8+4（均 8.5）+ spear 1d10+6（均 11.5）` / `dragon hp 2600、bite 4d10+40（均 62）`——量级合理，无"离谱"项。
- **命名与描述**：101 个中文名均在文件头注释，无重复；`sprite == id` 101/101。**不一致点**：`dragon` 注释为「恶龙」（`35_dragon.ron:2`），`lore/myths.ron:15` 与 `onboarding.ron:809` 为「赤龙」；`vulture` 注释「峰巅鹫」（`40_vulture.ron:2`），与总表常见译名「秃鹫」不同；`grain_mother` 同时是 `faiths.ron:85` 的 Faith id 与 `deities.ron:61` 的 Deity id（不同命名空间，但若 UI 建全局 id 索引会冲突）（P2-03）。
- **与 189 条设计总表对账**：`CONTENT_BESTIARY_EXPANDED.md` 189 条中，content 覆盖 **88 条**（含 5 个别名：`croc↔crocodile`、`dragon↔red_dragon`、`gull↔seagull`、`boar↔wild_boar`、`wolf↔wolf_grey`、`fish↔fish_school`），**101 条未落盘**：A 35、B 2、C 10、D 17、E 2、F 4、G 3、H 3、I 5、J 4、K 7、L 9（与 README §10.2 表基本一致）。另有 batch1 的 11 个 id 不在 189 总表（`clam/crab/eel/heron/moray/person/salamander/salmon/shrimp/swallow/urchin`，来自 04 §9 首批表），属两套清单口径差（P1-10/P2-07）。

### 2.2 52 神力分类分布与三处真源

- 分布：A 6 + B 10 + C 13 + D 12 + E 10 + `nuclear` 1 = 52，**与 21 章 §4.2 完全一致**；tooltip 的 `group`/`category` 计数：`A6/B10/C13/D12/E10/optional1`，`category`：`terrain 6 / weather 10 / cataclysm 14（含 nuclear）/ life 12 / faith 6 / control 4`；`powers.ron` 的 5 类 `PowerKind`：Terrain 6 / Weather 10 / Disaster 14 / Life 12 / Divine 10。
- 三处真源比对（`content/powers.ron` ↔ `onboarding.ron` tooltip ↔ `feat/i6-powers-handlers` 的 `POWER_DEFS` 镜像）：52 条 id 集合相同、顺序相同；**name_zh / category(5→6 映射) / cooldown_ticks 0 差异**；12 示范项的参数（名/上下界/默认）与半径/强度 0 差异。风险：三处靠人工同步，无自动校验（`PowerDef` 无 category/enabled/undoable/handler/icon/name 字段，`content/README.md` D-08 已登记），后续改 content 容易漂移（P2-10）。
- `nuclear` 以 tag `optional_disabled` 标记而非 `enabled: false`；`pause_step_speed` 合并了 pause/step/speed 三项（与 tooltip id 一致，但 21 章为 3 项）；`undo` 作为神力条目为占位、实际走 `CommandKind::Undo`（handler 分支已注明）。

### 2.3 26 群系：content ↔ `wb_world` ↔ `wb_render` ↔ 资产

| 来源 | 索引 0 | 索引 1 | 索引 12 | 索引 16 | 与 content 一致？ |
|---|---|---|---|---|---|
| `content/biomes.ron`（`biomes.ron:10` 起） | `rocky_wasteland` | `meadow` | `plateau` | `shallow_sea` | — |
| `content/registry.ron:8` | `rocky_wasteland` | `meadow` | `plateau` | `shallow_sea` | ✅ |
| `wb_world::gen::biomes::BIOME_KEYS`（`biomes.rs:73-100`） | `rocky_wasteland` | `meadow` | `plateau` | `shallow_sea` | ✅ 逐项同序 |
| `wb_render::tiles::BIOME_BASE_COLORS`（`tiles.rs:371-398`） | `deep_sea`（深海） | `ocean`（海洋） | `meadow`（草原） | `hills`（丘陵） | ❌ **完全不同的一套旧 26 序** |
| `feat/i6-real-assets-a1` terrain 瓦片 `biome_order`（`manifest.json` `terrain_layout`） | `deep_sea` | `ocean` | `meadow` | `hills` | ❌ 跟随 `wb_render` 旧序 |

`wb_render` 的旧序（`deep_sea, ocean, shallow_sea, reef, lake, river, icecap, sea_ice, tundra, pine, boreal, temperate_forest, meadow, savanna, desert, beach, hills, mountain, snow_peak, swamp, wetland, rainforest, badlands, volcanic, wasteland, alpine`）既不是 `BIOME_KEYS`，也没有任何映射函数（全仓 grep `BIOME_KEYS`/`biome_order` 无桥接）。`wb_render::tiles::biome_base_color(biome)` 与 `wb_app` 第一屏（`feat/i5-first-screen` `crates/wb_app/src/atlas.rs:100-110`，`biome*4+variant` 帧）都按此旧序消费 `TerrainBase.biome`。→ 真实世界 `BiomeId 0 = rocky_wasteland` 会被画成 `deep_sea` 的颜色/瓦片，`meadow(1)` 画成 `ocean`，等等（P0-01）。

### 2.4 规则 104 条（语法 / 引用）

- 9 文件：`00_templates.ron` 8 条 + `10_predation 12 / 20_defense_fear 12 / 30_group_territory 10 / 40_tame_labor 10 / 50_disease_symbiosis 16 / 60_element_habitat 14 / 70_myth_undead 12 / 80_culture_combat 10` = 96 内容 + 8 模板；id 唯一（104/104）。
- 真实 `wb_data` 解析 **0 error**；8 条模板触发 `W-RULE-CONST`（预期）；27 条 `W-RULE-NO-SUBJECT-TAG`（`r13_fire_fear`、`r25_boids_separate`、`r33_sated_rest`、`r37_mount`、`r38_pack_labor`、`r39_war_beast_charge`、`r42_pet_follow`、`r43_tamed_guard`、`r44_ride_speed`、`r45_plague_contact`、`r47_waterborne`、`r49_recover_immunity`、`r50_caravan_spread`、`r51_cleanse`、`r58_immune_calm`、`r59_blight_spread`、`r62_lightning_wet`、`r63_fire_spread`、`r64_rain_extinguish`、`r65_fire_water_steam`、`r66_freeze_water`、`r67_heat_exhaust`、`r72_fire_immune_bold`、`r73_frost_torpor`、`r75_myth_lowfly_fear`、`r86_mythic_retreat`、`r89_domestic_bond`）。
- 引用闭包（独立脚本）：`Derived(from: "tpl_*")` 8 个目标全部存在；规则用到的 `Tag`/`TagOf` 全部 ∈ `registry.tags`；`Event(...)` 全部 ∈ `registry.events`；`ApplyEffect`/`HasEffect` 30 个效果全部 ∈ `registry.status_effects`（39）；`Trait` 11 个 ∈ `registry.traits`；`PushIntent` 20 个 ∈ `registry.intents`；`Biome` 10 个 ∈ 26 群系；`Weather` 10 个 ∈ 13 天气；`Produce/Consume` 3 个 ∈ `registry.items`；`SetState` 3 个 ∈ `registry.states`；`SpawnCorpseVariant("zombie_of")` 是 tag；`Variant(def: "wolf")` 物种存在。
- **缺口**：规则 `Tag`/`TagOf` 引用了 4 个**没有任何物种携带**的 tag：`flammable`、`immune_plague`、`pack_mate`、`young`（`registry.tags` 有登记但 101 物种 `tags` 无；`leader`/`parent`/`host`/`parasite` 等有物种携带）。若求值器只读静态 `tags`，这些规则永不触发（`young` 本应由成长阶段派生、`pack_mate` 由群组派生——需在规则求值/运行时补动态 tag，或在物种补 tag）（P1-06）。
- 规则编号 `r01_…r96_` 与 `rules.sample.ron` 的 R-01…R-96 非一一对应（README D-18 已如实，C1 重排）（P2-09）。

### 2.5 lore / lineage 引用完整性（全量，非抽样）

- **lineage**：`content/species/_lineage.ron` 101 条，与 101 物种 id 完全双向对齐（缺 0/多 0）；`evolve_from` 父全部存在；无环（P1 无）。`branch` 12 类。
- **lore 122 条**（14 域）：id 在各自域内唯一；文本占位符与 `args` 0 失配；zh 文本 0 半角逗号/双空格。
- **悬空引用（独立全量扫描）**：
  1. `deities.ron` `avatar_species`：3 个不存在于 101 物种——`harvest_guardian`（`:66`）、`plague_avatar`（`:84`）、`storm_avatar`（`:36`）；其余 5 个（`solar_avatar`/`forest_mother`/`sea_god`/`mountain_spirit`/`river_god`）存在。
  2. `races.ron` `origin_myth`：2 个不存在于 `origin_myths.ron`（6 条）——`origin_starfall`（`:53`、`:224`）、`origin_deep_sleeper`（`:72`、`:129`、`:148`、`:167`、`:205`）。
  3. `lore/myths.ron`：`red_dragon`（`:15`）不是 CreatureDef id（对应 `dragon`，已知别名）；`storm_avatar`（`:43`）既无 CreatureDef 也无其他定义；`state_table` 引用的 8 张 `sm_*` 均在 `registry.state_tables`（23）内。
  4. `faiths.ron` `shrine`：9 个不在 `buildings.ron`（12 座）——`deep_pit`、`dragon_shrine`、`granary_altar`、`grove_shrine`、`rift_stone`、`stone_ring`、`sun_altar`、`tide_shrine`、`totem`。
  5. `buildings/tech/jobs/recipes` 悬空（README D-12 已登记）：`buildings.tech` 缺 5（`academy/fire_ritual/fishing/permanent_housing/walled_town`）；`buildings.upgrade_to` 缺 7；`buildings.jobs` 缺 5；`jobs.buildings` 缺 12；`recipes.facility` 缺 6（`brewery/kiln/mint/smithy/tannery/weaver`）；`tech.requires` 闭包内（0 缺）；`races` 的 `buildings`/`units` 引用大量未定义 id；`eras.tech_showcase` 15 个不在 12 科技中。
  6. `lore/story_patterns.ron` 的 `Event(kind)` 29 个中 27 个在 `EventKind` 直接命中，`DoomStarted`/`DoomEnded` 经别名可解析（`event.rs:1009`）；`chronicle_templates` 8 个 `kind` 全部命中 `EventKind`。
  7. `lore/dooms.ron`、`power_narratives.ron` 引用的 `power` 全部 ∈ 52 神力（0 缺）；`blessings` 的 `cures` 全部在 12 祝福内；`faiths` 的 `deity`/`culture`/`miracle_threshold` 全部有效。
- 结论：**wb_data 校验域内 0 悬空；扩展域（无 Rust schema）悬空集中在 lore 的化身/起源/圣地与 D-12 的 C1 全量表**（P1-05）。

### 2.6 生态细节与文本质量

- **群系 `forage` vs 物种 `Plant(...)` 食性**：104 个 (物种, 群系) 组合存在"该物种吃的东西不在该群系 forage 列表"（如 `deer` 在 forest 吃 `grass` 而 forest forage 无 grass；`swallow` 在 meadow 吃 `insects` 而 meadow forage 无 insects；`person` 在 meadow/forest 吃 `grain`/`roots` 均无）；其中 3 个物种在**全部**栖息群系都零交集：`fennec`（roots 不在 desert/badlands）、`fire_elemental`（wood 不在 volcano/badlands/desert）、`orc`（grain 不在 grassland/mountain/badlands/savanna）。若运行期放牧严格按 biome `forage` 判定，这 3 种会饿死、其余多数只能吃到部分食物（P1-07）。V0 的 `deer` 在 meadow（grass✓/Fruit✓）、forest/grove（leaves✓/Fruit✓）至少有 1 项可吃，不阻塞 V0。
- **文本**：lore 109 条 zh 文本、onboarding 12 步/50 帮助/20 toast/52 tooltip 扫描无半角逗号、无双空格、无 `TODO/TBD`（`manifest.ron` 的 sha256 `"TBD"` 除外）；中文名 2–4 字；英文 `name_en` 仅 `races` 12 条（其余 lore 0），`onboarding.ron` 的 52 tooltip 有 `name_en/desc_en/tip_en/warn_en`（部分为空是设计：`warn` 仅 28 条）。**英文覆盖不完整是 V1 本地化项**（V0 不要求双语）。

### 2.7 美术 / 资产覆盖（45 / 101？）

- `feat/i6-real-assets-a1`（`9061d24`）`manifest.json` 的 `species_map` 45 个 id 全部来自旧样例 `crates/wb_data/data/creatures/*.ron`（45 个非模板物种），**不是 content 101**：
  - 与 content 101 交集 **15 个**：`bison, deer, demon_lord, fire_elemental, griffin, hare, imp, kraken, lich, mammoth, reindeer, roc, sheep, unicorn, water_elemental`。
  - 资产独有 **30 个**（content 无此 id）：`bear_brown, bee_swarm, bone_dragon, cleaner_wrasse, crocodile, dwarf_iron, elf_wood, fairy_wisp, feral_vampire, fish_school, fox_red, giant_whale, goblin_scout, hawk_storm, lion, orc_grunt, red_dragon, shark_great, skeleton_warrior, slime_green, snake_viper, steam_cloud, steam_wisp, stone_golem, storm_wisp, sun_god, treeman, wild_boar, wolf_grey, zombie_walker`。
  - content 独有 **86 个**无精灵（含 V0 必需的 `person`、`wolf`、`fish`、`dragon`、`boar`、`swallow`、`eagle`、`gull`、`falcon`、`heron`、`boar` 等；`deer`/`hare`/`sheep` 命中）。
  - 动画仅 `idle 4f / walk 4f / hurt 2f / dead 3f`、仅 `e` 向（`w` 翻转），无 `work/fight/eat/rest/swim/fly`、无 `n/s`；V0-13 要求人形 `idle4/walk6/work4` 三向 + 8 物种 idle+walk。
  - 无建筑帧（仅 `icon_spawn_building` 图标）；V0-13 要求 10 建筑。
  - terrain 104 基瓦 + 390 角块按旧群系序（见 P0-01）；64 色板与 `wb_render::palette::PALETTE` 逐项一致（审校 `impl-review-i6-real-assets-a1` 已复核）。
- 该分支已有独立审校 `synthesis/qa/impl-review-i6-real-assets-a1.md`（P1×4 已含"物种映射过时""图标 16×16""V0-13 人形与 T0 动画未达"）；**本报告从内容侧补充的结论是**：修复方向应统一到 **content 101 id + `BIOME_KEYS` 序**，而不是继续给旧样例补图（否则 `content` 永远是第二套 id）。

---

## 3. ③ 内容阶段结论：V0 垂直切片够不够？

| 类别 | 内容 | 结论 |
|---|---|---|
| **V0 够用（数据层）** | 101 物种（含 deer/wolf/hare/sheep/boar/fish/鸟/龙/person）、diet+prey_of 自洽、26 群系与 worldgen 同序、13 天气/14 灾害与 wx 枚举一致、52 神力（12 handler 字段全对齐）、16 商品/12 配方/12 建筑/12 科技/12 职业、122 lore、101 谱系、12 步教学/52 tooltip/29 键位/50 帮助/20 toast/12 叙事模板、8 编年史模板 | 可作 V0 数据底座；`cargo test -p wb_data --test content_pack` 3/3 通过 |
| **V0 必须补（对齐层，P0）** | ① 渲染/资产群系序对齐 `BIOME_KEYS`；② 资产/V0-05/V0-06 物种 id 对齐 content（`hare`、`swallow`/`eagle`、`wolf`、`fish`、`dragon`、`person` + 8 个 V0 物种精灵 + 10 建筑 + 32×32 图标）；③ V0 神力清单四方统一（V0-P08/V0-07/onboarding `v0_demo`/handler 12）；④ 内容投影扩字段（`SpeciesView` 加 diet/prey_of/habitat/lod/locomotion/myth_tier；`PowerDefView` 加 name/desc/params/6 分类/icon；加载 `onboarding.ron` 或 `lang` 名称表） | 工作量 S–M，不改内容数据本体；不补则 V0 UI/渲染只能硬编码 |
| **V0 建议补（P1，可与 V0 并行）** | ① `lang/zh_cn.ron`（至少 creature/biome/power 名称）+ 英文 key 骨架；② `biome_fauna.ron`（群系→物种权重，或从 `habitat` 派生规则）；③ `chronicle_templates.ron` 补 V0 类别 10–15 条；④ `sm_dragon.ron`（9 状态，F-110）；⑤ 规则 4 个动态 tag 的运行时约定；⑥ 群系 forage 补全 | V0 可先用内置兜底，但应在 V0 出口前补 content 模板/名称/sm_dragon，避免"内容包是第二真源" |
| **可 V1 / C1** | 189 总表剩余 101 种（batch3）、18 神话全量、lore 子集补满（power_narratives 12/52、story_patterns 10/12、festivals 8/16、name_bases 8/12、origin_myths 6/8、myths 8/18）、abilities/effects 61 条落盘（`status_effects.ron`/`abilities.ron`/`spells.ron`/`diseases.ron`，registry 增补 92 状态/72 能力在飞 `content-registry-addendum` 未提交）、lore 悬空引用收口、buildings/tech/jobs/recipes 全量表、英文全量 | 不影响 V0；按 C1/C2 计划推进 |
| **缺的能力/状态（abilities_effects 61 条）** | `CONTENT_ABILITIES_EFFECTS.md` 配套样例 61 条（StatusEffectDef 30 / AbilityDef 16 / SpellDef 4 / DiseaseDef 4 / SpreadDef 7）**只在 `synthesis/blueprint/data/abilities_effects.sample.ron`**，`content/` 中无对应文件、无 `StatusEffectDef`/`AbilityDef`/`SpellDef`/`DiseaseDef` Rust 类型；`registry.status_effects` 当前 39（规则引用 30 个 + 9 个未用）；`content-registry-addendum` worktree 未提交的改动已把 registry 扩到 tags 117 / status_effects 94 / intents 29 / states 20 / events 60 / items 59，并给 `bat`/`locust`/`mammoth` 加 tag、改 rules/buildings/jobs —— 属**在飞**，未合入 main | **待 addendum 合入 + C1 落盘**；V0 不需要 |

---

## 4. ④ 问题清单

### P0（阻塞 V0 可玩 / 引用断裂）

| ID | 问题 | 证据（文件:行 / id） | 影响 | 最小修法 | 归属任务 |
|---|---|---|---|---|---|
| **CP-P0-01** | **生境索引错位**：`wb_render` 与资产 terrain 用旧 26 序（0=`deep_sea`），`wb_world`/`content` 用 `BIOME_KEYS` 序（0=`rocky_wasteland`），无映射 | `crates/wb_render/src/tiles.rs:371-398`；`crates/wb_world/src/gen/biomes.rs:73-100`；`content/biomes.ron:10`；`content/registry.ron:8`；资产 `assets/art/manifest.json` `terrain_layout.biome_order`（`feat/i6-real-assets-a1`）；`feat/i5-first-screen` `crates/wb_app/src/atlas.rs:100-110` | 真实 1024² 地图每格颜色/瓦片全错（`rocky_wasteland` 画成深海、`meadow` 画成海洋…），V0-P03 失败且"截图像游戏"不成立 | 把 `BIOME_BASE_COLORS` 重排为 `BIOME_KEYS` 序（26 行常量），资产 `gen_assets.mjs` 的 `BIOME_ORDER` 同步改序并重生成 terrain.png；`wb_render` 测试补 `biome_base_color(i)` ↔ `BIOME_KEYS[i]` 对账；`TerrainArt` 帧序不变 | V0-10 / V0-13；建议并入新增 `content-art-align`（§6①） |
| **CP-P0-02** | **物种 id 三源分裂**：美术 45 个旧样例 id（仅 15 与 content 重合）、V0-05/V0-06 内置 `rabbit`/`bird`（content 无）、content 101 用 `hare`/`swallow`/`eagle`/`wolf`/`fish`/`dragon`/`person` | `feat/i6-real-assets-a1` `assets/art/manifest.json` `species_map`（45）；`docs/I6_REAL_ASSETS_A1_REPORT.md:74/171`（源为 `crates/wb_data/data/creatures/*.ron`）；`game-worktrees/v0-05-session-bootstrap/crates/wb_sim/src/session/bootstrap.rs:410-520`（`"rabbit"`/`"bird"`）；`v0-06` `crates/wb_sim/src/fauna/species.rs:15-28,224,252`；`content/creatures/batch1/02_hare.ron:7` | V0-13 的 8 物种（鹿/狼/兔/羊/鱼/鸟/龙）仅 3 个（deer/hare/sheep）有精灵；`person` 无图；V0-05 初始动物用 `rabbit`/`bird` 与 content 对不上；观察器/图鉴 id 断裂；86 个 content 物种无精灵 | 以 content id 为准：V0-05/V0-06 内置表 `rabbit→hare`、`bird→swallow`（或 `eagle`）；资产生成器 `SPECIES` 表改用 content id（优先 V0 8 种 + `person` + batch1），`species_map` 源改为 `content/creatures/**`；补 `person` 16×24 人形 base 与 10 建筑 | V0-05 / V0-06 / V0-13 / `i6-real-assets-a1` follow-up；并入 `content-art-align` |
| **CP-P0-03** | **V0 神力口径不一致**：V0-P08 要"闪电/投放兽"，handler 只实现 `lightning_storm`/`spawn_person`；onboarding `v0_demo: true` 17 项中 12 项无 handler，handler 12 项中 7 项未标 `v0_demo` | `V0_PLAYABLE_SLICE.md:41`（V0-P08）、`:492`（V0-07）；`content/onboarding.ron:395,401,592,597`（`lightning`/`spawn_herd` v0_demo=true）；`feat/i6-powers-handlers` `crates/wb_sim/src/powers/registry.rs`（`lightning`/`spawn_herd` = `Placeholder`）、`docs/I6_POWERS_HANDLERS_REPORT.md` §3.1/§4 | V0-P08 的"闪电/投放兽"点下去会被 `Refused(InvalidParams)`；按 `v0_demo` 过滤的 UI 显示 12 个灰按钮；验收断言与实现互斥 | 主进程裁一份 V0 神力清单（建议 5–8 项，全部取已实现 handler）：`fire`、`rain`、`lightning_storm`（V0 文案改"雷暴/落雷"）、`spawn_person`、`bless`、`heal`、`meteor`、`quake`；同步改 `V0_PLAYABLE_SLICE.md` V0-P08/V0-07、`onboarding.ron` 的 `v0_demo` 标记（content 小修）、`wb_sim::powers` 若需 `lightning` 则加 1 个 handler 或 id 别名 | `i6-powers-handlers` / V0-07（在飞）+ content 标记小修 |
| **CP-P0-04** | **内容 → 运行期投影缺口**：`SpeciesView` 只有 `{id,name_key,sprite,tags,hp}`（无 diet/prey_of/habitat/lod/locomotion/myth_tier）；`PowerDefView` 无 name/desc/icon/6 分类/params/enabled/undoable；`onboarding.ron` 未被 V0-04 加载；V0-05/V0-06 因此硬编码 | `feat/v0-04-content-bundle` `crates/wb_api/src/content.rs:206-243`；`crates/wb_data/src/source.rs` `classify_content_path`（`onboarding.ron`→`Other`/忽略）；`v0-05` `bootstrap.rs:410-520`；`v0-06` `species.rs:160-260` | V0-06 无法从 content 驱动"谁吃谁/住哪"；V0-12 神力面板无法从 `ContentBundle` 得到中文名/描述/图标/参数，只能硬编码 → 违背 D40 单真相；V0-P08 tooltip/V0-P12 观察器名称缺失 | 扩 `SpeciesView`（+`diet: Vec<DietView>`、`prey_of`、`habitat: Vec<u8>`、`lod_class`、`locomotion`、`myth_tier`、`sapience`）；扩 `PowerDefView`（+`name_key/desc_key/icon/category6/params/enabled/undoable/scope/danger`，数据来自 `onboarding.ron` 或给 `PowerDef` 扩字段）；`build_bundle` 加载 `onboarding.ron`（至少 `power_tooltips`/`keymap`/`help`/`toasts`/`narrative_templates`）与 `lang/zh_cn.ron` | V0-04（在飞，扩契约）+ V0-06/V0-12；可并入 `content-v0-projection`（§6②） |

### P1（削弱 V0 体验 / 一致性 / 验收链）

| ID | 问题 | 证据 | 影响 | 最小修法 | 归属任务 |
|---|---|---|---|---|---|
| **CP-P1-01** | 无机器可读名称/描述表：物种名仅注释；`lang/zh_cn.ron`/`en.ron` 不存在；仅 `races.ron` 有 `name_en`（12），其余 lore 无英文 | `content/creatures/batch1/01_deer.ron:2`（`// [1] 斑鹿 (deer)`）；`content/creatures/**` 无 `name_zh` 字段；`docs/I6_CONTENT_REPORT.md:137`；`lore/races.ron` 12 处 `name_en` vs 其他 lore 0 | 观察器/悬停条/图鉴/编年史填词无法从 content 取物种/群系/物品名；V0-P07/FHE-T11 只能靠注释解析或硬编码 | 新增 `content/lang/zh_cn.ron` + `en.ron`（至少 `creature.<id>.name` 101、`biome.<id>.name` 26、`item.<id>.name` 16、`power.<id>.*` 52、`bld/tech/job` 各 12），由 `content/tools` 从注释/现有字段生成并纳入 manifest；V0-04 加载 | 新增 `content-v0-projection` 或 `content-lang` |
| **CP-P1-02** | 无 `biome → 初始动物` 表；V0-05 内置栖息群系是 content `habitat` 的超集 | `docs/I6_CONTENT_REPORT.md:137`（`biome_fauna.ron` 列 C2）；`v0-05` `bootstrap.rs:410-520` vs `content/creatures/batch1/01_deer.ron:25`（`habitat: [forest, grove, meadow]`）、`11_wolf.ron:24` | V0-04 接入后动物分布收缩，`first-accident` 狼版可能不出现；V0-05 与 content 两套栖息地 | 在 content 增 `biome_fauna.ron`（群系→物种→权重/上限，26 行）或明确"由 `habitat` 反推"的规则；V0-05 改为消费 content `habitat`；seed 3271 验证 deer/wolf 共现 | V0-05（在飞）+ content 小修 |
| **CP-P1-03** | `lore/chronicle_templates.ron` 仅 8 条宏大模板，缺 V0 类别（world_created/birth/death/power_used/weather/hazard） | `content/lore/chronicle_templates.ron:13-38`；`feat/v0-17-chronicle-feed` `crates/wb_sim/src/chronicle/templates.rs:67-125`（内置 32 类兜底） | V0 可跑但 content 非真源；V0-P09/FHE-T08 文案不可由 content 配置/本地化 | 在 `chronicle_templates.ron` 追加 10–15 条 V0 键（与内置同 key：`chron.world_created`/`chron.birth`/`chron.death`/`chron.power_used`/`chron.power_refused`/`chron.weather_change`/`chron.hazard_started`/`chron.hazard_ended` 等），`text_zh` 与 `args` 对齐 `EventKind` | V0-17（在飞）或 content 小修 |
| **CP-P1-04** | 23 张 `sm_*` 神话状态表只有 registry id，无定义文件；`dragon` 引用 `sm_dragon`；`red_dragon` 为 `dragon` 别名；`storm_avatar` 无物种 | `content/registry.ron:16`；`content/creatures/batch1/35_dragon.ron:34`；`content/lore/myths.ron:15,43`；`content/README.md:251`（D-11） | F-110 `sm_dragon.ron` 9 状态缺失 → `first-accident` 龙版 6 状态不可辨；`summon_myth` 占位 | 新增 `content/state_tables/sm_dragon.ron`（9 状态）及 registry 引用校验；`myths.ron` 增加 `creature_id` 字段或统一 `red_dragon→dragon`；`storm_avatar` 补 CreatureDef 或从 deities/myths 移除 | C1（V0 可只做 `sm_dragon`） |
| **CP-P1-05** | lore 悬空引用：神祇化身 3、种族起源 2、信仰圣地 9、建筑/科技/职业/配方 D-12 悬空 | `lore/deities.ron:36,66,84`；`lore/races.ron:53,72,129,148,167,205,224`；`lore/faiths.ron`（9 个 `shrine`）；`content/README.md:251` D-12 | 信仰/神话/建筑面板与事件填词可能出现"未知实体"；V1 信仰系统（F-91）无法闭合 | 优先补 `harvest_guardian`/`plague_avatar`/`storm_avatar` 物种或改为 `None`；`origin_myths` 补 2 条；`buildings` 补 9 座圣地（C1 全量表）；加一条 node 引用检查到 `check_content.mjs` | C1 / `content-consistency-c1` |
| **CP-P1-06** | 规则引用 4 个无物种携带的 tag（`flammable`/`immune_plague`/`pack_mate`/`young`）；27 条无 subject tag | `content/rules/` 全量扫描；`content/creatures/**` tags；`content_pack.rs` 警告计数 | 相关规则永不触发；`young`/`pack_mate` 需运行时派生；规则覆盖失真 | 明确动态 tag 约定（阶段→`young`、群组→`pack_mate`、材料→`flammable`、免疫→`immune_plague`）并写进 `content/README.md`；或给对应物种补静态 tag；27 条 `W-RULE-NO-SUBJECT-TAG` 在 C1 重排 | C1 / `content-consistency-c1` |
| **CP-P1-07** | 群系 `forage` 与物种 `Plant` 食性不匹配：104 个 (物种,群系) 组合缺食物；3 种零交集（`fennec`/`fire_elemental`/`orc`） | `content/biomes.ron` `forage` 26 条；`content/creatures/**` `diet` | 若运行期放牧按 biome forage 判定，3 种饿死、多数只能吃部分 | 扩 26 群系 `forage`（至少补 grass/leaves/roots/grain/insects 的常见群系）或运行时按物种 `diet` 放宽；把该检查加入 `check_content.mjs` | C1 / `content-consistency-c1` |
| **CP-P1-08** | 图标/精灵覆盖与规格：52 tooltip 图标 vs 资产 17 覆盖（35 缺）；资产 16×16 vs V0-13 32×32；无 `person`、无建筑；UI 图标 WIP 仅 39 个且仅 3 个 tooltip 别名 | `feat/i6-real-assets-a1` `atlas.json` 45 icons；`content/onboarding.ron` 52 `icon_*`；`game-worktrees/i6-fonts-ui-assets/assets/ui/icons.json`（39，`spec_alias` 17） | V0 工具栏/神力面板图标缺；`icon_spawn_herd`/`icon_power_fund` 等 7 个 v0_demo 图标缺；V0-13 验收不达 | 资产 follow-up 按 `onboarding.ron` 52 图标清单出 32×32；V0 先保 12 个（5 神力 + 6 工具栏 + 1 导航）；与 `i6-fonts-ui-assets` 合并去重 | V0-13 / `i6-fonts-ui-assets`（在飞） |
| **CP-P1-09** | 扩展域无 Rust schema：`lore/*`（14 文件）、`weather/hazards/buildings/tech/jobs/onboarding/lineage/manifest` 仅 node 正则校验，`wb_data` 不加载不校验 | `content/README.md:162-172`；`crates/wb_data/tests/content_pack.rs`（7 `W-UNKNOWN-FILE`）；`feat/v0-04` `source.rs`（只读 `chronicle_templates`） | V0-04 只加载 6 类 + 模板；天气/灾害/建筑/教学/谱系数据无法进运行期；扩展域错误只能靠 node 脚本发现 | 优先补 `OnboardingPack`、`WeatherTable`、`HazardsTable`、`LineageFile`、`ChronicleTemplates` schema（R0 v0.4 候选）；C1 补 lore/buildings/tech/jobs | C1 / `wb_data` 增补 |
| **CP-P1-10** | 图鉴 101/189 覆盖：88 覆盖（含别名）、101 缺；batch1 11 个 id 不在 189 表 | `CONTENT_BESTIARY_EXPANDED.md` §2（189）；`content/creatures/**`（101）；`content/README.md:318-336` | V1-P03「≥12 种动物行为 + 食物网」与 189 图鉴目标未达；V0 不受影响 | 按 README §10.6 的 batch3 49 条清单推进（E/F/G/H/I/J/K/L/D/C/A/B 分配）；先补 `storm_avatar`/`harvest_guardian`/`plague_avatar` 闭合 lore | C1 batch3 |
| **CP-P1-11** | V0 物种 LOD 语义冲突：`deer/hare/fish`=`Stat`、`sheep/swallow`=`Herd` 被 V0-06/V0-13 当个体 | `content/creatures/batch1/01_deer.ron` `lod_class: Stat`；`16_fish.ron` `Stat`；`03_sheep.ron` `Herd`；`V0_PLAYABLE_SLICE.md` V0-06/V0-13 | V0 最小 fauna 与 04/05 章 LOD 口径不一致；i6-eco 接入时冲突 | V0-06 报告明示"V0 对所有 V0 物种按 LOD2 个体处理"；或把 V0 观察对象改为 `Individual` 类（`wolf/boar/falcon/owl/bear/tiger/croc`）+ `deer`（人工指定为 V0 特例） | V0-06（在飞）+ 文档注 |
| **CP-P1-12** | abilities/effects 61 条样例未进 content；`registry.status_effects` 39 vs 设计 92；无 abilities/spells/diseases 文件；`content-registry-addendum` 未提交 | `CONTENT_ABILITIES_EFFECTS.md` §0；`synthesis/blueprint/data/abilities_effects.sample.ron`；`game-worktrees/content-registry-addendum` `git status`（9 文件未提交）；`content/registry.ron:10` | 状态/能力/法术/疾病数据无真源；规则 30 个效果有登记但无定义（时长/修饰/冲突） | 合入 `content-registry-addendum`（tags 117/status_effects 94/intents 29/states 20/events 60/items 59）；C1 增 `content/status_effects.ron` 等 4 文件 + wb_data schema；`vector` tag 已补 `bat`/`locust` | `content-registry-addendum`（在飞）+ C1 |

### P2（打磨 / 文档 / 后置）

| ID | 问题 | 证据 | 最小修法 |
|---|---|---|---|
| **CP-P2-01** | 文档/报告计数漂移：prey 边 131→142；lineage 41→101；`state_tables` 10→23；batch2 别名数；资产报告 45/45 未提 content 101 | `content/README.md:251,353,392`；`content/creatures/README.md:31`；`content/README.md:396`（"lineage 仍 41"） | 更新 README/报告计数（prey 142、lineage 101、state_tables 23），重跑 `check_content` 记录 |
| **CP-P2-02** | `manifest.ron` 138 条 `sha256: "TBD"` | `content/manifest.ron:33+` | 由 `build_manifest.mjs` 填实（或声明仅作占位、运行期 `wb_data` 计算 `data_hash`） |
| **CP-P2-03** | 命名不一致：`dragon` 注释「恶龙」vs lore/onboarding「赤龙」；`grain_mother` 同时为 faith/deity id；`vulture`「峰巅鹫」 | `35_dragon.ron:2` vs `myths.ron:15`；`faiths.ron:85` vs `deities.ron:61`；`40_vulture.ron:2` | 统一中文名（建议 `dragon` 显示名「赤龙」）；faith/deity id 加域前缀或允许同名并文档化 |
| **CP-P2-04** | `hydra` 为 `Hero` 但 `myth_tier: 2`；Hero 21/101（20.8%）高于总表 29/189（15.3%） | `content/creatures/batch2/15_hydra.ron`；`content/README.md:343` | 统一 myth_tier（hydra→3）或说明 Hero 可 tier2 |
| **CP-P2-05** | lore 子集计数：power_narratives 12/52、story_patterns 10/12、festivals 8/16、name_bases 8/12、origin_myths 6/8、myths 8/18 | `docs/I6_CONTENT_REPORT.md:100-106` | C1 补满；V0 不依赖 |
| **CP-P2-06** | `onboarding.ron` 106 KB 未全量 RON 解析（仅正则抽 52 id/计数） | `docs/I6_CONTENT_REPORT.md:9`；`content/tools/check_content.mjs` | 补 `OnboardingPack` schema 或全量 mini-RON 校验 |
| **CP-P2-07** | batch1 11 个 id 不在 189 总表（`clam/crab/eel/heron/moray/person/salamander/salmon/shrimp/swallow/urchin`）；`moray`/`salamander` 在 189 修订中被合并/移除 | `CONTENT_BESTIARY_EXPANDED.md` §2.0；`content/creatures/batch1/` | 文档注明 04 §9 与 20 章两套清单口径；C1 对账 |
| **CP-P2-08** | `bless`/`curse` tooltip `scope: target_or_area` vs handler 圆形半径 24；`blessing_id` 0..63 与 12 条 blessings 无顺序映射 | `content/onboarding.ron` bless/curse 块；`lore/blessings.ron`；`I6_POWERS_HANDLERS_REPORT.md` §4 | 约定 `blessing_id` 顺序表（或改字符串 id）；tooltip `scope` 改为 `point_circle` 或实现 target 路径 |
| **CP-P2-09** | 规则编号与 `rules.sample.ron` 非一一对应（已知 D-18），约 30+ 样例主题缺失 | `content/README.md:251` D-18；`synthesis/qa/impl-review-i6-content.md` P1-2 | C1 重排/补规则；V0 不依赖 |
| **CP-P2-10** | 三处神力真源（`powers.ron` / `onboarding.ron` tooltip / `POWER_DEFS` 镜像）靠人工同步，当前 0 diff 但无自动校验；`PowerDef` 缺 category/enabled/undoable/handler/icon/name | `content/README.md` D-08；`feat/i6-powers-handlers` `registry.rs` `POWER_DEFS` | `content_pack.rs` 或 node 脚本加"三处 52 条 id/名/冷却/参数一致"断言；C1 扩 `PowerDef` 字段 |

---

## 5. ⑤ 新增 `content-*` 任务建议（≤3 条）

1. **`content-art-align`（P0，S–M，最高优先）**：统一"内容 id/序 → 渲染/美术/内置表"。
   - `wb_render::tiles::BIOME_BASE_COLORS` 与 `feat/i6-real-assets-a1` `gen_assets.mjs` 的 `BIOME_ORDER` 重排为 `wb_world::gen::BIOME_KEYS` 序并重生成 terrain 图集；`wb_render` 加 `BIOME_KEYS[i]` 对账测试。
   - 资产 `SPECIES` 表/`species_map` 源从 `crates/wb_data/data/creatures` 改为 `content/creatures`；优先出 V0 8 物种（`deer/wolf/hare/sheep/boar/fish/swallow`（或 `eagle`）/`dragon`）+ `person` 人形 16×24（idle4/walk6/work4，e/n/s）+ 10 建筑 + 32×32 图标（52 tooltip 清单，至少 V0 12 个）。
   - V0-05/V0-06 内置表 `rabbit→hare`、`bird→swallow`（或 `eagle`），栖息群系改用 content `habitat`（或等 `biome_fauna.ron`）。
   - 验收：`content_pack.rs` 加"每个 `content` 物种在资产 `species_map` 有帧"的 V0 子集断言（8+1 种 0 缺）；截图 `rocky_wasteland` 显示岩荒而非深海。
2. **`content-v0-projection`（P0/P1，S–M，与 V0-04 并行）**：把 V0 需要的名称/行为/模板投影进 `ContentBundle`。
   - 扩 `wb_api::content::{SpeciesView, PowerDefView, BiomeView}`：`SpeciesView + diet/prey_of/habitat/lod_class/locomotion/myth_tier/sapience`；`PowerDefView + name_key/desc_key/icon/category6/params/enabled/undoable/scope/danger`；`BiomeView + forage`。
   - `build_bundle` 加载 `content/onboarding.ron`（`power_tooltips`/`keymap`/`help`/`toasts`/`narrative_templates`/`world_preset`）与 `content/lang/zh_cn.ron`（新生成：creature 101 / biome 26 / item 16 / power 52 / bld/tech/job 各 12 的 `name`，从注释与现有字段生成）。
   - 在 `content/lore/chronicle_templates.ron` 追加 V0 键 10–15 条（`chron.world_created`/`chron.birth`/`chron.death`/`chron.power_used`/`chron.power_refused`/`chron.weather_change`/`chron.hazard_started`/`chron.hazard_ended` 等，与 V0-17 内置 key 对齐）；补 `content/state_tables/sm_dragon.ron`（9 状态）。
   - 验收：`cargo test -p wb_sim --test content_bundle` 断言 SpeciesView 含 `deer.diet`/`wolf.prey_of`/`deer.habitat`、PowerDefView 含 `rain.name_key`、`bundle.chronicle_templates` 含 `chron.birth`；V0-05 用 content `habitat` 跑 seed 3271 得到 deer/wolf 共现。
3. **`content-consistency-c1`（P1，M，可与 C1 合批）**：清掉扩展域引用与缺口。
   - 修 lore 悬空：deities 化身 3、races 起源 2、faith 圣地 9（或改为 `None`/补 9 座圣地）；`myths.ron` 增 `creature_id`（`red_dragon→dragon`）或改名；`storm_avatar` 补物种。
   - 规则动态 tag 约定（`young`/`pack_mate`/`flammable`/`immune_plague`）写入 README 并在求值器/物种侧落地；`check_content.mjs` 增"规则 tag 无携带者"告警。
   - 扩 `biomes.ron` `forage`（消除 104 组合缺口与 3 种零交集）；同步 `content/registry.ron` 与 `content-registry-addendum`（92 状态/117 tags）；落盘 `status_effects.ron`/`abilities.ron`/`spells.ron`/`diseases.ron`（61 条样例 → content）。
   - 更新 README/报告计数（142 prey 边、101 lineage、23 state_tables）、`manifest.ron` sha256 填实；`check_content.mjs` 增加 `onboarding.ron` 全量解析与扩展域引用检查。

### 给主进程的 3 条建议

1. **裁决"内容单一真源"**：以 `content/creatures` 的 101 个 id 与 `wb_world::gen::biomes::BIOME_KEYS` 的 26 序为唯一标准；美术/渲染/V0-05/V0-06/`wb_data` 样例数据一律对齐，**禁止再以 `crates/wb_data/data/creatures`（45 旧 id）或 `wb_render::BIOME_BASE_COLORS`（旧 26 序）为源**。这直接决定 V0-P03/P06/P07/P13 是否真实成立，且返工成本随时间指数上升（当前只在美术分支和两个 WIP worktree 里，越早改越便宜）。
2. **收敛 V0 神力清单并写回 4 处文档**：建议 V0 可用神力 = 已实现 handler 的子集 `fire`、`rain`、`lightning_storm`（V0 文案统一为"雷暴/落雷"）、`spawn_person`、`bless`、`heal`、`meteor`、`quake`（8 项，覆盖 V0-P08 的点燃/降雨/闪电/投放人/祝福/可选陨石 + 治愈/地震）；`V0_PLAYABLE_SLICE.md` V0-P08/V0-07 去掉 `spawn_herd` 或把 `spawn_herd` 加进 handler（复用 `spawn_person` 的 EntityOp + `species` 参数）；`content/onboarding.ron` 的 `v0_demo` 标记同步为这 8 项；`spawn_tribe/spawn_tree/spawn_building/summon_myth/harm/fund/mediate/volcano/tsunami/lightning` 标 `v0_demo: false`，留给 V1。
3. **V0-04 合入前先扩内容投影，并把内容对齐修复打包为一个 `content-*` 子任务**：`V0-04` 当前只加载 6 类 + 8 条编年史模板，`SpeciesView`/`PowerDefView` 字段不足以支撑 V0-06/V0-12 的"按内容驱动"；若等 V0-12 编码时再补，UI/观察器/神力面板会先硬编码一套中文名与 id，后续再拆成本高。建议 `content-art-align` + `content-v0-projection` 与 V0-04 同批或紧随；`content-consistency-c1` 进 C1，不占 V0 槽位（D43 例外已登记：batch2 60 物种已合，本报告不要求回退）。

---

## 6. 自检、诚实性与局限

- **已实跑**：`cargo test -p wb_data --test content_pack --locked`（3 passed）；`node content/tools/check_content.mjs content`（0 error/35 warning）；`check_batch2.mjs`（0/0）；`recompute_prey_of.mjs --check`（101/142/0/0）；`check_ron_balance.mjs`（138/0）；独立 Python 全量解析与引用/计数/平衡扫描（未调用作者脚本）；`git show` 只读分支 `feat/i6-powers-handlers`、`feat/i6-real-assets-a1`；只读查看 5 个 worktree（`v0-04-content-bundle`、`v0-05-session-bootstrap`、`v0-06-fauna-behavior`、`v0-17-chronicle-feed`、`i6-fonts-ui-assets`）。
- **未运行 / 未验证**：未运行 `wb_app`/`wb_headless`/渲染截图（V0 尚无真实世界渲染）；未在真实 1024² seed 3271 上验证 `deer`/`wolf` 栖息共现（P1-02 的结论来自静态群系表推演）；未验证 `i6-real-assets-a1` 资产的像素观感（已有独立审校 `impl-review-i6-real-assets-a1`）；`content-registry-addendum` worktree 未提交改动只读了 diff，未运行其校验。
- **局限**：① `V0-05`/`V0-06`/`V0-04`/`V0-17` 均为在飞 worktree，行号/字段可能随提交前进；本报告以审校时盘上内容为准（`v0-05 @ 4efbb70`、`v0-06` 未提交、`v0-04 @ 0ff9303 + 未提交`、`v0-17 @ 45353a2 + 未提交`）；② "物种 id 三源"中 `i6-real-assets-a1` 已有独立审校 P1-1，本报告从内容/可玩性视角重述并给出统一到 content 的修法，非重复计账；③ `i6-powers-handlers` 的 12 项 handler 为只读审阅其报告与 registry，未实跑该分支测试；④ 审计期间 game 工作目录处于主进程合并中（HEAD 由 `53b5d43` 推进到 `1f5be7e`，`git status` 有无关改动），所有内容读取均在 `content/` 干净状态下完成（`git status -- content` 为空）。
- **未修改**：未改 `game/` 任何文件、未改 `content/`、未改蓝图/状态文件；仅新增本报告、`-SUMMARY.md` 并追加 `INBOX.md` 1 条；未访问 `repos/`。
