# content-balance-review — 内容平衡 / 数据 QA（只读；U40 游戏性要好）

> 任务：`content-balance-review`（只读；不改 game 仓）。
> 快照：`game` main **`f67303a`**（读时由 `ed70654` 前进一拍；`content/` 自 `content-alignment-fix` 合入后未变）（`E:/新worldbox项目调查/game`）；`content` 141 文件 / 831,990 B。
> 方法：自写只读抽取脚本（复用 `content/tools/check_content.mjs` 的 mini-RON 解析器）把 101 物种全字段、52 神力、26 群系、104 规则、13 天气、14 灾害、16 商品、12 配方、12 建筑/科技/职业解析为 JSON 后做分位数/离群/增长率/DPS/生态位/栖息 forage 交叉；并精读 `crates/wb_sim/src/{fauna/species.rs, powers/{handlers,runtime,registry}.rs, session/{tick,host,bootstrap,systems}.rs, wx/{weather,hazard,params}.rs, econ/{goods,recipe}.rs, ai/rules.rs}`、`crates/wb_world/src/gen/{biomes,params}.rs`、`crates/wb_app/src/ui/powers.rs`、`crates/wb_headless/src/real_driver.rs`、`content/README.md`、`docs/{CONTENT_LAB_FIX_REPORT,I6_POWERS_HANDLERS_REPORT,V0_06_FAUNA_BEHAVIOR_REPORT}.md`；复跑 `content/tools/check_content.mjs`、`check_ron_balance.mjs`、`prototype/creature-interaction-lab`（对 main content，输出到临时目录）。
> 数字口径：除标注 `[实测]` 外均为文档/数据/源码静态推算；**未运行 wb_app / wb_headless / cargo**（只读、E 盘与并发约束）。

---

## 0. 结论摘要

**平衡成熟度评分：6.0 / 10**（数据底座扎实、生态图自洽；但"内容数值 → 运行期效果"的生效链与关键平衡收口尚未完成）。

| 维度 | 分 | 一句话 |
|---|---:|---|
| 物种数值曲线（HP/DPS/体型/繁殖/寿命） | 6.5 | 分层清楚（普通 76 / 神话 25），但普通层巨型种与 tiger、8 个爆炸繁殖种缺收敛；少数生态位/标签不自洽 |
| 神力（52 条 + 8 个 V0） | 4.0 | 数据分布齐、三源一致；但全 52 条 `cost_faith=0`、22 条 cd=0、40/52 占位，**V0 实跑链路中 8 个神力全部空转（只加湿）**；设计态 fire/meteor/rain 过强、fire 永不自灭 |
| 群系 / 天气 / 灾害 | 6.0 | 26 群系阈值规则自洽、天气/灾害参数完整；但群系无权重（非 1000‰ 口径）、biome.ron 高程单位与 worldgen 差 10×、`fire_mult` 与自然雷击未接线、自然灾害频率极低 |
| 商品 / 配方 / 物品词表 | 4.5 | 12 配方中 2 条价值倒挂（tool 0.47×、coin 0.80×）、7 条引用无定价物品；buildings/tech/jobs 用了 28 个未注册物品 id；goods 与 econ 价格 12/16 不一致 |
| 生态 / 规则 / 标签 | 7.5 | 142 捕食边 0 环 最大营养级 4，96 规则 0 死规则；但 27 条无主语 tag、21 条极窄规则、7 个可驯服种缺 `domesticable` |
| 8 内置 fauna ↔ content | 5.0 | hp 可被 `from_content_species` 覆盖但**未被调用**；速度/食性/猎物/栖息/寿命（龙）多处不一致；bootstrap 仍用 `rabbit`/`bird` 超集栖息表 |

**问题计数：P0 × 2 / P1 × 19 / P2 × 12**（详表 §8；另有 3 条随 P0/P1 附注）。
**Top 3 失衡**：① 神力在 V0 实跑链路空转（8 个 V0 神力全部=“加湿”），设计态与 tooltip 多处不符；② fire / meteor 点火面大且永不熄灭、无燃料消耗（接线即失控），而 rain 半径 45 > fire 最大 38、cd 仅 8 tick，灭火过强；③ 普通层巨型种 HP 1100–2600 且多无天敌、爆炸繁殖种 locust/bee/anchovy/shrimp 倍增 6–10 tick。
**8 神力强度一句话**：实跑**全部无效**（session `apply_world_command` 一律 `set_moist(strength/100)`）；设计态（`wb_sim::powers`）**fire≈190–2700 格点燃且不灭、meteor≈2300 格点燃+0.8 m 坑（过强且偏科）、rain 一秒 6362 格 +12 湿（偏强）、lightning_storm 仅 5 道雷无伤亡（偏弱）、quake 100 格半径只降 0.3–0.8 m（偏弱）、heal 只回血解咒、bless 无玩法效果、spawn_person 无 cd 无上限（偏强）**。

---

## 1. 数据口径与门禁实测（快照 `f67303a`）

**计数（`check_content.mjs`）**：creatures 101（batch1 41 + batch2 60；concrete 163 含 62 `pale` 变体）· rules 104（96 内容 + 8 模板）· biomes 26 · goods 16 · recipes 12 · powers 52 · weather 13 + 10 cells · hazards 14 kinds + 9 参数类 · buildings 12 / tech 12 / jobs 12 · lineage 101 · onboarding tooltips 52 / `v0_demo` 8 · tags 83 · forage 14。

| 门禁 | 结果 |
|---|---|
| `node content/tools/check_content.mjs` | `ok=true, errors=0, warnings=45`（控制台仅印前 40 条：8 `W-RULE-CONST`（模板）+ 27 `W-RULE-NO-SUBJECT-TAG` + 5 条 `lore/faiths` shrine 不在 `buildings.ron`；截断 5 条同为 shrine，共 **10 座**信仰圣地缺建筑） |
| `node content/tools/check_ron_balance.mjs` | 141 文件 / 831,990 B / 0 failed |
| `prototype/creature-interaction-lab`（对 main `content/` 复跑） | 6867 断言：**6864 通过 / 0 error / 3 warn**（孤儿 tag `frozen,optional_disabled`；`relations.explicit_channel` 无显式字段；`foodweb.isolated_none` 18 个孤立种）；prey 142 边 / 0 环 / 最大营养级 4 / 孤立 18 / 关系非中立 1971/5050 = 39.02% |
| 已知且在飞（不在本报告计数内） | 神力链路 V0 空转（`verify-v0-live-run`、`impl-review-simroot-bootstrap` A-P1-2、`impl-review-v0-08-slice-run` P1-5 已报）；27 条 `W-RULE-NO-SUBJECT-TAG` 与 shrine 悬空（`CONTENT_LAB_FIX_REPORT` / README §8 已登记）；`rabbit`/`bird` bootstrap（README §11 已挂账） |

## 2. 物种数值分布体检（101 物种）

### 2.1 分层与分位数

HP、DPS 呈明显双峰（普通 76 / 神话 25），**不能混在一起看分位数**，下表分层给出：

| 指标 | 层 | n | min | p25 | 中位 | p75 | p90 | max | max/中位 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| HP | 全样本 | 101 | 3 | 26 | 85 | 900 | 2600 | 9000 | 105.9 |
| HP | 普通（无 `mythic` tag） | 76 | 3 | 17.5 | 55 | 122.5 | 230 | 2600 | **47.3** |
| HP | 神话（`mythic`） | 25 | 30 | 900 | 2400 | 3200 | 7300 | 9000 | 3.8 |
| 单招 DPS（max） | 全样本 | 101 | 0 | 0.29 | 0.64 | 1.13 | 1.82 | 3.61 | 5.7 |
| 单招 DPS | 普通 | 76 | 0 | 0.21 | 0.51 | 0.76 | 1.00 | 1.80 | **3.5** |
| 单招 DPS | 神话 | 25 | 0.32 | 1.30 | 1.65 | 2.05 | 3.15 | 3.61 | 2.2 |
| 移速 run（格/tick） | 全样本 | 101 | 0 | 0.60 | 2.00 | 2.80 | 3.60 | 4.20 | 2.1 |
| 移速 fly（>0） | 飞行 28 种 | 28 | 1.5 | 2.4 | 3.1 | 3.8 | 4.2 | 5.2 | 1.7 |
| 寿命 max（天≈tick） | 普通 | 76 | 0 | 475 | 1400 | 2700 | 4250 | 9000 | 6.4 |
| 成熟 mature | 全样本 | 101 | 0 | 0 | 80 | 360 | 600 | 1500 | 18.8 |
| 窝产 litter 均值 | 全样本 | 101 | 0 | 0 | 1.5 | 3.5 | 11 | 20 | 13.3 |
| 全局上限 global_cap | 全样本 | 101 | 1 | 4 | 40 | 140 | 350 | 3000 | 75.0 |

- **HP 离群（普通层 >3× 普通中位 55）**：`whale` 2600、`megalodon` 2400、`giant_ape` 1400、`mammoth` 1300、`cave_worm` 1100、`sandworm` 1100、`treant` 420、`earth_elemental` 280、`shark` 180、`griffin` 180。前 6 个都是 Huge 且**除 whale(2)/megalodon(1) 外 0 天敌**，等于“无自然制约的局部 Boss”，但未标 mythic（仍可成群/常规刷新）。Huge 类内 `treant` 420 vs Huge 中位 1300 是反向离群（设计上像“植物巨兽”，可接受）。
- **体型 vs HP**（普通层中位）：Tiny 8 · Small 36 · Medium 80 · Large 145 · Huge 1300。Small 内离群：`dwarf` 120（3.3×）、`salmon` 12（0.33×）；Tiny 内离群 `fairy` 22（2.75×）。可接受为种族/特例，但若后续按 `body_class` 做碰撞/击退/经验缩放会放大。
- **速度**：run 最快 `tiger` 4.0、`wolf` 3.9、`hare/lynx/unicorn/kitsune/vampire` 3.8；fly 最快 `falcon` 5.2、`swallow/roc/griffin` 4.2；均无 >2.1× 离群。注意内容 `locomotion` 为“格/tick”（`CONTENT_BESTIARY_EXPANDED` §速查：1.2/3.0 = 走 4.8 / 跑 12 m/s），与 `wb_sim::fauna` 内置速度单位（移动点/tick，step_cost=10 → 每 2 tick 走 1 格 = 0.5 格/tick）相差约 4–8×（见 §2.7）。
- **寿命/年龄**：34 个物种 `lifespan_days=(0,0)` 且 `reproduce.mode=none`（24 个带 `myth` 块 + 其余亡灵/元素/恶魔/imp 等），语义为“不朽/不自然死亡”；48 个物种 `thirst_rate=0`（水生/神话/亡灵/恶魔），`hunger_rate` 最低 0.01（神话/亡灵/恶魔/imp 等 33 种）。`NeedKind` 枚举里没有 `Thirst`（只有 Hunger/Energy/Safety/Social/Sleep/Reproduction）→ `thirst_rate` 字段在 `needs` 中无对应项（疑似空转字段，P2-6）。

### 2.2 攻击 / DPS / 护甲 / 免疫

- 有效 DPS 口径：`avg = n*(sides+1)/2 + bonus`；`dps = avg × accuracy / cooldown`；多攻击取 `max`（单招上限）与 `sum`（轮转上限）。
- **普通层 DPS 离群（>2.5× 普通中位 0.51）**：`megalodon` 1.80（63/28t，HP 2400）、`giant_ape` 1.50（52.5/28t，HP 1400）、**`tiger` 1.30（pounce 30.5/20t）+ bite 1.01/16t → sumDps 2.31 为普通层最高**（HP 仅 140，Large 中位 145，寿命 900–1600 偏短，无天敌）。
- **全样本 DPS 最高**是 5 位 tier4 神（`solar_avatar` 3.61、`mountain_spirit` 3.33、`sea_god` 3.20、`river_god` 3.07、`forest_mother` 2.89；burst 102–125）与 tier3 神话（`demon_lord` 2.21、`leviathan` 2.05、`phoenix` 2.01、`black_dragon` 1.93、`blue_dragon` 1.89、`sea_serpent` 1.82、`dragon` 1.65），与普通层形成 3–6× 梯度，合理；但 `dragon`（HP 2600，3 招 sumDps 3.64）的 `bite` 62/30t 单招 DPS 1.65 被 `tiger` 1.30 逼近，靠 HP/多招维持强度。
- **护甲**：armorSum 中位 7、p75 52、p90 105、max 260（`wraith`）。15 个负护甲项为刻意弱点（`treant/ice_dragon/forest_mother` fire −20；`skeleton/zombie/ghoul/wraith/vampire/lich` holy −20、fire −20；`ice_elemental` fire −20）——设计自洽。
- **免疫（`myth.immune`，24 个物种有 myth 块）**：
  - `wraith`：hp 70，但 `immune: [Bash,Pierce,Cut,Poison]` + armor 物理 60/60/60 + magic 20 → **物理全免**，只能靠 fire(−20)/holy(−20)/magic/ice 打；在 V0（无伤害类型、无圣伤来源）里等同无敌。
  - `mountain_spirit`：hp 8000，`immune: [Bash,Poison,Ice]`，armor 15/15/15 + magic 10 + holy 15 → 仅 pierce/cut/fire 可伤。
  - `demon_lord` hp 2400 `immune: [Fire,Poison,Magic]` + armor 6/6/6 → 物理可伤，ok。
  - 其他（龙类、kraken、roc、jiao、vulture、hydra、元素等）广泛免疫 1–2 系并带 −20 弱点，自洽。

### 2.3 食性 / 生态位 / 营养级 / 标签分布

- 生态位（`taxonomy.niche`，lab 实测）：Predator 29 · Apex 24 · Grazer 15 · Sapient 11 · Omnivore 7 · FilterFeeder 5 · Scavenger 4 · Symbiont 4 · Browser 2 = 101。
- **LOD**：Stat 13 · Herd 15 · Individual 52 · Hero 21（20.8%；README 已说明 Hero 偏高系定向补 batch2 H/I/J/D）。
- **神话层级**：T0 52 · T1 12 · T2 17 · T3 15 · T4 5。`mythic` tag 25 个 = T3(15)+T4(5)+5 个 T1/T2（`imp`、`hellhound`、`fiend`、`hydra`、`wyvern`）；**其余 24 个 T1/T2 物种无 `mythic` tag**（`unicorn/griffin/treant/fairy/kitsune/basilisk/skeleton/zombie/ghoul/wraith/vampire/5 元素/mammoth/whale/cave_worm/giant_ape/megalodon/mimic/sandworm/glowmoth`）。规则 `r12_mythic_roar / r75_myth_lowfly_fear / r82_roc_gale_soar / r83_cyclops_boulder / r86_mythic_retreat` 用 `Tag("mythic")`，`r85_vulture_fall` 用 `IsMythic`（tier≥1）→ 两套“神话”口径不一致（P2-7，需说明是否有意）。
- **阵营**：wild 54 · neutral 13 · hostile 12 · undead 6 · demon 5 · divine 5 · tribe 5 · player 1。
- **标签**（顶 20）：parent 67 · leader 58 · predator 37 · mammal 30 · carnivore 29 · prey 26 · flying 25 · mythic 25 · apex 21 · boss 21 · hunted 21 · aquatic_only 18 · territorial 17 · ambusher 16 · herbivore 16 · aquatic 14 · solitary 13 · rare 12 · nocturnal 10 · bird 10。注册表 83 个 tag 中 13 个无物种携带（`armory, carrion, flammable, frozen, immune_plague, material, optional_disabled, pack_mate, staple, tamed, wealth, young, zombie_of`，lab 仅报 `frozen,optional_disabled` 两条为“孤儿”，其余 11 个是给规则/物品/库用的语义 tag）。
- **生态位 ↔ 食性不一致（10 处）**：
  - `swallow`：niche=Predator、`insectivore`，但 `diet=[Plant:insects, Plant:seeds]`、0 攻击、0 Prey（标签无 predator/carnivore，故不算死规则，但分类自相矛盾）。
  - `skeleton`(Predator)、`wraith`(Predator)、`fire_elemental/water_elemental/earth_elemental/ice_elemental`(Predator)、`phoenix`(Apex) 均无 `Prey(...)`（食 Mana/Blood/Detritus/水果/木）；`air_elemental` 有 Prey:swallow。
  - `ghoul`(Scavenger) 有 Prey:person（可接受：食腐兼袭人）；`whale`(FilterFeeder) 有 Prey:anchovy,shrimp（滤食兼吞小型鱼群）。
  - 这些物种仍带攻击与攻击性，战斗上不空转；但若 AI 按 niche 决定捕猎/觅食模式，会把“Predator 但无猎物”的物种判成无目标（P1-13）。

### 2.4 繁殖率 / 寿命 / 容量（爆炸与永生）

简化增长率 `r = ln(平均窝产) / (gestation + mature)`（单位 1/tick；400 tick/年）；`倍增时间 = ln2 / r`。

| 物种 | 窝产 | gestation | mature | 寿命 | r×100 | 倍增(tick) | density_cap | global_cap | per_cell | 判定 |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| `locust` | 15–20 | 15 | 10 | 30–90 | **11.45** | 6 | 150 | 1200 | 0.06 | 爆炸 |
| `bee` | 10–20 | 20 | 14 | 60–180 | 7.96 | 9 | 150 | 800 | 0.05 | 爆炸 |
| `anchovy` | 20–20 | 20 | 20 | 100–260 | 7.49 | 9 | 300 | 1500 | 0.05 | 爆炸 |
| `shrimp` | 10–20 | 20 | 20 | 120–260 | 6.77 | 10 | 160 | 1000 | 0.05 | 爆炸 |
| `glowmoth` | 4–10 | 30 | 20 | 80–200 | 3.89 | 18 | 60 | 120 | 0.02 | 偏高 |
| `crab` | 8–16 | 25 | 40 | 200–400 | 3.82 | 18 | 40 | 300 | 0.02 | 偏高 |
| `fish` | 8–20 | 40 | 40 | 300–600 | 3.30 | 21 | 200 | **3000** | 0.05 | 偏高 |
| `spider` | 8–20 | 40 | 40 | 150–400 | 3.30 | 21 | 40 | 200 | 0.02 | 偏高 |
| `vole` | 3–6 | 21 | 25 | 200–400 | 3.27 | 21 | 60 | 600 | 0.03 | 偏高 |
| `blindfish` | 4–10 | 30 | 40 | 200–500 | 2.78 | 25 | 40 | 300 | 0.02 | 观察 |
| `urchin` / `jerboa` / `piranha` | — | — | — | — | 2.2–2.5 | 28–30 | 50–80 | 300 | 0.02 | 观察 |
| 最慢：`elf` 0.039 · `sandworm` 0.041 · `merfolk` 0.044 · `person` 0.045 · `dwarf` 0.045 · `cave_worm` 0.052 · `moose` 0.060 · `griffin` 0.061 | | | | | | | | | | 合理 |

- 前 4 个（locust/bee/anchovy/shrimp）倍增 6–10 tick（0.6–1 s 游戏内时间）且 global_cap 800–1500、per_cell 0.05–0.06；即使有密度上限，单格上限 0.05–0.06 意味着 1024² 图若生境连片可铺 5–6 万只（只受 global_cap 兜底），对 V0 `FaunaConfig.max_fauna=2048 / species_cap=512` 也是瞬间打满。**风险：只要规则/事件给一次爆发窗口（locust 灾害 ttl 600–1200、蜂群、鱼汛、虾群），局势不可逆**。
- `fish` global_cap 3000、per_cell 0.05：水生基础饵料，可以接受偏高但 3000 与 `fish` 6 HP 是“无限食物”源。
- 34 个不朽种（`lifespan 0-0` + `repro none`）不衰老、不繁殖，仅靠伤害/饥饿消失；`hunger_rate=0.01` + `hunger_start` 0.45 意味着它们要 55 个时间单位才会饿到 0（若无觅食行为），**实际=永久存在**；其中 `wraith`（物理全免）问题最大（见 §2.2）。

### 2.5 栖息 / forage / 温度 / 掉落

- **热适 vs 栖息群系温度**：0 个物种无交集（全部可活）。
- **群系 forage vs 物种 `Plant(...)`**：全局 0 缺口（`check_content` 口径）；按“每个物种自己的栖息群系并集”复核：**仅 2 个物种存在部分吃不到**（非饿死，仍有其它可食）：`goat` 缺 `leaves`（alpine/mountain/plateau/badlands 均无 leaves）、`locust` 缺 `leaves`（grassland/savanna/desert/badlands 无 leaves）。建议把 `leaves` 加进 `mountain`/`alpine`/`badlands` forage 或把两者的 diet 改掉（P2-5）。
- **群系栖息覆盖**（物种 `habitat` 引用数，降序）：mountain 34 · forest 29 · badlands 26 · swamp 25 · alpine 21 · shallow_sea 20 · grove/pine/plateau 16 · river 15 · meadow/grassland/lake 14 · deep_sea 13 · reef 12 · desert/volcano 11 · rainforest 9 · savanna/tundra 7 · beach/falls 5 · ice/stream/pond 3 · **rocky_wasteland 0**。`rocky_wasteland` 是 priority 0 的无条件兜底群系（干旱温带裸岩），**没有任何物种把其列为 habitat**；若初始动物按 content `habitat` 采样，该生境将无动物（P2-4）。
- **掉落**：22 个物种 `drops.meat=0`（蜂/蝗/树人/妖精/亡灵/元素/神/imp/夜蛾）；`meat/hp` 中位 0.15（salmon 0.42、jerboa 0.40、bear 0.34 最高；bee/locust 等 0）。rare drops 98 条 / 69 物种，含少量“消费品/货币”：`skeleton→weapon 0.3`、`mimic→coin 0.6/luxury 0.4/weapon 0.2`、`dwarf→tool 0.4/ale 0.5`、`lich→luxury 0.8/weapon 0.5`、`solar_avatar/demon_lord→luxury 0.8–0.9`、`balrog→ingot 0.4`、`hydra→fresh_water 0.4`、`fire_elemental→firewood 0.4`、`treant/forest_mother→wood 0.9`、`earth_elemental/mountain_spirit→stone/ore`——这些 9 类（coin/luxury/weapon/tool/ale/ingot/fresh_water/firewood/ore/stone/wood/grain）**不在 goods.ron 16 商品表**里，经济价值为 0 或按 registry 物品处理（见 §5.1，P2-8）。
- **XP/HP**：最高 `falcon` 0.56、`wolf/lynx/fennec/bee` 0.50；最低 `whale` 0.06、`megalodon/mammoth` 0.08、`giant_ape` 0.10、`cave_worm/sandworm/sheep/bison` 0.11。低 XP/HP 的巨型种意味着击杀奖励偏低（whale 160 xp vs 2600 hp），可接受但可上调。

### 2.6 生态矩阵（捕食/被捕食/竞争/孤立）

来源：`creature-interaction-lab` 对 main content 复跑（与历史结果一致，0 error / 3 warn）。

- **捕食图**：142 边 · 0 自食 · 0 环 · DAG · 最大营养级 4（`jiao`、`leviathan`）· 营养级直方图 L1 45 / L2 29 / L3 25 / L4 2 · 45 个生产者根 · 0 无法回溯到根。
- **关系矩阵**（N=101，5050 无序对）：非中立 1971（**39.02%**）；predation 142 · competition 559 · fear 1304 · territorial 59 · domesticate 48 · symbiosis 57 · parasitism 6（`vampire→deer/sheep/boar/reindeer/person/goat` 6 host）；多关系对 195 对；conflicts 0。
- **孤立物种（18，17.8%，无捕食者也无猎物）**：`bee, unicorn, treant, fairy, skeleton, wraith, fire_elemental, water_elemental, earth_elemental, ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother`。其中 12 个仍有攻击/敌对能力；`bee/mammoth/giant_ape` 等偏“环境功能/装饰”。
- **无天敌（非 mythic，39/76）**：`lynx, fennec, heron, moray, salamander, eagle, falcon, piranha, tiger, owl, spider, unicorn, griffin, treant, fairy, kitsune, basilisk, skeleton, zombie, ghoul, wraith, vampire, 5 元素, mammoth, cave_worm, giant_ape, elf, dwarf, orc, goblin, merfolk, mimic, sandworm`。中层捕食者（lynx/fennec/heron/owl/spider/falcon/piranha）无任何上层制约，只受食物/密度上限约束；建议至少给 tiger→lynx/boar、wolf/moose、eagle/cave_worm 等补 2–3 条边（P2-3）。
- **关键瓶颈（移除某猎物使捕食者失去全部猎物）**：`person`（7 个捕食者的唯一猎物：zombie/ghoul/vampire/lich/fiend/balrog/demon_lord 等 + mimic 的一半）、`hare`（2 个：lynx、kitsune）、`sheep`（1：vulture）、`deer`（1）、`boar`（1）、`ibex`（1：cave_worm）、`swallow`（1：air_elemental）、`glowmoth`（1：bat）、`locust`（1：imp）。其中 9 个捕食者几乎专食 `person`（亡灵/恶魔链全部挂在人类上）——若 V0 人类人口崩盘，亡灵/恶魔将立刻失去食物源；`bat` 只吃 `glowmoth`（8 HP）且 `glowmoth` global_cap 仅 120。
- **准入度极窄的规则（subjects ≤ 3，21 条）**：单主语 13 条——`r17_herd_ring`(仅 bison)、`r20_swarm_defend`(仅 bee)、`r27_territory_howl`(仅 wolf)、`r30_season_migrate`(仅 reindeer)、`r52_cleaner_fish`(仅 shrimp)、`r53/r54_parasite_*`(仅 vampire)、`r55_pollination`(1 昆虫)、`r77/r78_kraken_*`、`r84_jiao_surge`、`r85_vulture_fall`、`r90_herd_stand`(仅 bison)。这些规则实质是“某物种专属技能”，可接受，但需知：只要该物种缺席，整条规则即永不触发；`r17`/`r90` 同时依赖 `large_prey`（仅 bison/moose）与 `herd`（moose 是 Solitary）→ 仅 bison 一条线。
- **规则规模**：96 内容规则（45 `Tick(every)` + 39 `Event` + 7 `Contact` + 3 `Enter` + 1 `Death` + 1 `StateEnter`）；subject×rule 可适用对 3047（平均 31.7 种/条）；`source`：Handwritten 82 · Derived 13 · Variant 1；priority 30–500；cd>0 84 条；0 死规则（lab 静态口径）。
- **标签缺口**：`domesticable` tag 仅 8 个（deer,sheep,boar,bison,reindeer,goat,bee,mammoth），但 `tame` 字段有 15 个——缺 tag 的 7 个：`ibex, wolf, falcon, hedgehog, owl, griffin, wyvern`。规则 `r35_feed_tame / r36_imprint / r41_mishandled_abandon / r89_domestic_bond / r93_tame_to_pet` 的 WHEN 含 `Tag("domesticable")` → 对这 7 个物种**永不触发**（数据给了 `tame.item/chance` 却无法驯服）。**改法：给 7 个物种补 `domesticable` tag（若设计允许驯狼/鹰/狮鹫/双足飞龙），或删掉其 `tame` 字段并明确不可驯**（P1-14）。
- 另有 4 个动态 tag 无物种静态携带（`flammable, immune_plague, pack_mate, young`，已有 CP-P1-06）；`plant_like` 仅 2 个（treant/forest_mother）；`tame` tag 无物种（作为状态由规则 AddTrait 写入，正常）。

### 2.7 8 内置 fauna 参数 ↔ content 对应物种（逐项对照）

内置表：`E:/新worldbox项目调查/game/crates/wb_sim/src/fauna/species.rs`（`FaunaSpeciesTable::builtin`，V0 8 种）；bootstrap 初始群：`session/bootstrap.rs::default_fauna_species`（顺序 deer,wolf,rabbit,sheep,fish,bird,boar,dragon，计数 3,1,4,2,4,2,2,1）。`from_content_species` **只覆盖 `hp`**（前提 `SpeciesView.hp` 合法），且全仓除测试外**没有任何调用点**（bootstrap 仍走 `default_fauna_species` + `InitialFauna` 静态计数；`FaunaSystem` 未注册进 `SimSession` 默认系统表）。

| 字段 | 物种 | content（权威） | 内置 V0（session/fauna） | 差异 |
|---|---|---|---|---|
| HP | deer / wolf / hare / swallow / fish / sheep / boar / dragon | 65 / 50 / 14 / 10 / 6 / 70 / 90 / 2600 | 40 / 60 / 12 / 8 / 10 / 35 / 45 / 300 | 8/8 不同；无调用 → 实际用内置值（dragon 差 8.7×） |
| 速度（语义不同） | 同上 | run 3.0/3.9/3.8/(fly4.2)/swim2.2/2.4/3.0/(fly3.2) 格/tick | speed 5/6/8/10/8/4/6/8（÷10=格/tick） | 内置约慢 2.4–7.7×（hare 3.8 vs 0.8；fish 2.2 vs 0.8；dragon 3.2 vs 0.8） |
| 寿命（tick） | 同上 | 1200–2200 / 1500–2600 / 500–900 / 300–600 / 300–600 / 900–1600 / 800–1400 / **0–0(不朽)** | 1600 / 1800 / 1000 / 900 / 1200 / 1400 / 1200 / **4000** | 多数取中值附近但 hare/swallow/fish 内置偏高 1.3–2.7×；**dragon 内置会老死、content 不朽** |
| 成年 | 同上 | 300 / 400 / 40 / 60 / 40 / 240 / 180 / 0 | 300 / 300 / 150 / 120 / 200 / 240 / 180 / 400 | wolf/ hare/swallow/fish/dragon 不同（hare 3.75×、swallow 2×、dragon 0 vs 400） |
| 攻击 | wolf / dragon | bite 11.0/cd12；龙 bite 62/cd30 + claw 33/cd20 + breath 46.5/cd60（sumDps 3.64） | wolf 15/8t（DPS 1.875）；龙 40/12t（DPS 3.33，单招） | wolf 内置 DPS 高 2.56×；龙总 DPS 接近但内置无前摇/招式差异 |
| 食性 | swallow / fish / boar | swallow 食虫+种子(无 Prey)；fish 滤食(Plankton+algae)；boar 杂食(无 Prey) | swallow Herbivore；fish Herbivore；boar Omnivore(无 prey, hunt_damage=0) | swallow/fish 类别不同；boar content 有 gore 14.5/cd16 攻击，内置 boar **不能攻击** |
| 猎物 | wolf / dragon | wolf: deer,hare,sheep,boar,reindeer,moose；dragon: deer,sheep,wolf,bear,boar,person | wolf: deer,hare；dragon: deer,sheep,boar | 内置缺 4 个 / 3 个猎物（不吃羊/野猪/狼/人 → 捕食压力集中在鹿兔） |
| 栖息 | 8 种 | deer→forest/grove/meadow；wolf→pine/grove/savanna/tundra/forest；swallow→meadow/river/lake/grassland；fish→shallow_sea/deep_sea/river/lake；boar→grove/forest/swamp；dragon→volcano/mountain/alpine；sheep→meadow/savanna/plateau/grassland；hare→meadow/grassland | bootstrap 超集：deer 9 群系（含 GRASSLAND/SAVANNA/PINE/TUNDRA/PLATEAU/SWAMP）；wolf 9；swallow 7（bird 旧 key）；fish 7（含 REEF/STREAM/POND/LAKE）；boar 6（含 RAINFOREST）；dragon 4（+PLATEAU）；sheep 4（含 TUNDRA 缺 SAVANNA） | 内置栖息普遍是 content 的超集；**bootstrap 仍用旧 key `rabbit`/`bird`**（`v005` 只做映射，bootstrap 本身未改） |
| 初始数量 | 8 种 | `capacity.global_cap` 180/120/400/300/3000/240/120/2 | bootstrap base_count/site 3/1/4/2/4/2/2/1 | 仅量级参考；未接内容上限 |
| 繁殖 | 8 种 | gestation+mature：480/463/70/80/80/390/295/0；窝产 1–3/2–6/2–5/2–5/8–20/1–3/2–6/0 | breed_cd 180/240/100/120/140/200/160/600；无窝产/无 gestation | 简化为一胎 1 只 + 冷却，无法体现 content 的窝产/成熟/密度上限 |

**结论**：V0 8 种表现层基本可用，但与 content 权威数据“**名对而值不对**”——HP 唯一可覆盖却未调用、速度单位差数量级、食性/猎物/栖息/寿命/成年多处不一致。建议 `content-balance-fix`（或 T3/T5 接线任务）落实：① bootstrap 与 `FaunaSpeciesTable` 统一从 `ContentBundle.species` 投影生成（`from_content_species` 扩为全字段映射：`speed=run*10` 取整、`max_age_ticks=lifespan[1]`（非 0 时）、`adult_age_ticks=mature_days`、`prey` 反推、`locomotion` 映射 Land/Water/Air、`diet` 由 diet 列表推导）；② 若暂不接线，至少把 `from_content_species` 设为 bootstrap 必经并修 `default_fauna_species` 的 8 组数值与 `rabbit/bird` key。

---

## 3. 神力（52 条）分布与 V0 8 神力实际强度

### 3.1 分布体检（`content/powers.ron` ↔ `wb_sim::powers::registry::POWER_DEFS` 逐项比对：id/半径/强度/冷却/参数 0 差异）

| 维度 | 结果 |
|---|---|
| 类别（5 枚举） | Terrain 6 · Weather 10 · Disaster 14 · Life 12 · Divine 10 |
| `cost_faith` | **52/52 全部 = 0**；`charge_max` 52/52 = 0；`PowerCostMode` 默认 Free → 无任何资源约束 |
| `cooldown_ticks` | **22 条 = 0**（Terrain 6 条全部；`fire`、`spawn_person`、`spawn_tribe`、`spawn_herd`、`spawn_tree`、`spawn_building`、`harm`、`fund`、`relic_grant`、`ruin_relic`、`doom_start`、`pause_step_speed`、`undo`、`combo`、见下）；30 条 > 0（4–300；中位 40；最长 `nuclear` 300、`hurricane/plague/summon_myth` 200） |
| `base_radius` | 18 条 = 0（点/全局类），其余 0–64；分布：1–10 格 21 条、11–24 格 8 条、25–40 格 13 条、41–60 格 9 条、64 格 1 条（quake） |
| `max_radius` | 全部 ≤ 64（schema 上限钳制） |
| `enabled` | 仅 `nuclear` = false（`optional_disabled`）；其余 51 可用 |
| 实现状态 | **Implemented 12**：`raise, lower, rain, lightning_storm, fire, quake, meteor, spawn_person, heal, bless, curse, cancel_hazard`；**Placeholder 40（76.9%）**，调用返回 `Refused(InvalidParams("power handler not implemented"))` |
| 特殊上限 | `max_active_per_kind` 默认 4（`tornado` 8、`plague` 2） |

**参数越界 / 矛盾（`check_content` 未拦）**：
- `quake.params.radius` = 70..225 默认 **100**，但 `base_radius=64 / max_radius=64`：handler 在 `op.radius==0` 时直接用 `params[1]`=100（**默认作用半径 100 > 声明的 max_radius 64**），显式 `op.radius=64` 反而比默认小；`hazards.ron` 的 `quake: QuakeHazard(radius:(70,225), default_radius:100)` 是同一套值。→ 预览/校验/实际三者口径不一致（P1-5）。
- `hurricane.params.radius` 60..120 默认 80 > max_radius 64；`volcano.params.radius` 15..65（上界 65 > 64）；`cancel_hazard.params.radius` 1..128 默认 32（handler 特判允许到 128）。
- `set_weather.params.kind` 0..13 默认 **13**，但 `WeatherKind` 仅 13 值（0..12）→ 默认越界（占位 handler，未来实现时必现 `InvalidParams`）。
- `spawn_herd.params.species` 0..63、`summon_myth.params.species` 0..63：101 物种需 0..100 索引（或 content id），上界 63 覆盖不全（species 64..100 不可选）。

### 3.2 实现状态与接线现状（**P0**）

| 层级 | 现状 | 证据 |
|---|---|---|
| `wb_sim::powers`（设计态） | 12 handler + `PowerRuntime`（冷却/充能/信仰/限额/Undo/火蔓延/灾害天气最小表）**存在且有单测**；40 占位 | `crates/wb_sim/src/powers/{handlers,runtime,registry}.rs` |
| `SimSession`（实跑路径） | 神力走 `PowerHost::apply_power` → 暂存 `pending_powers` → 阶段 1 `CommandKind::Power` → `apply_world_command`：**对所有 PowerId 一律 `SetMoist(old + strength/100)` + `FxKind(1)`**；不查 PowerId/不读参数/不接 `PowerRuntime`/不改地形火/不生成实体 | `session/tick.rs:430-476`、`session/host.rs:1475-1535`、`session/host.rs:1547` |
| `wb_app` UI | 12 个按钮（旧 id：`spawn_person, rain, fire, lightning, earthquake, volcano, tsunami, heal, harm, fund, mediate, undo`）只 toast `CAST: V0-07 PENDING`，不改世界；`"lightning"`/`"earthquake"` **不是 content powers.ron 的 id**（content 为 `lightning_storm`/`quake`），且含 6 个占位神力、缺 `bless`/`meteor` | `crates/wb_app/src/ui/powers.rs:99-210` |
| `wb_headless::real_driver` | 场景 `Power` 命令把 `power_name` 做 `fnv1a_16 % 4000 + 1` 当 `PowerId`，不读 content id 也不解析 `center:[x,y]` | `crates/wb_headless/src/real_driver.rs:80-110` |
| onboarding `v0_demo` | 8 项 = `fire, rain, lightning_storm, spawn_person, bless, heal, meteor, quake`（与 `wb_api::content::V0_DEMO_POWER_IDS` 一致；与 app 12 按钮表不一致） | `content/onboarding.ron`、`crates/wb_api/src/content.rs:582-591` |

**结论**：在当前 main `f67303a` 的 V0 实跑链路里，**8 个 V0 神力全部为“无效神力”**——无论点哪一个，世界变化都只是 `moist += strength/100`（默认 5–7 级湿度），`PowerEffects` 全 0（`verify-v0-live-run` 已实测 8 次 Power 全 `Applied` 且 Fx 全 0）。这是 **P0-1**；修复归属 V0-07/T6（`SimSession` 接入 `PowerRuntime::step_command_phase`、`RealDriver` 用 `builtin_id`/content id 并解析坐标、`wb_app` 面板去 PENDING 并用 `V0_DEMO_POWER_IDS`/ContentBundle 派生按钮）。

### 3.3 设计态（`wb_sim::powers` handler）8 个 V0 神力强度逐项评估

> 以下均按默认参数（`op.radius=0`、`op.strength=0`、params=默认）在 1024² 正常陆地/草原假设下的静态估算；`fire`/`meteor` 的点燃格数按 `eff = intensity × (falloff‰ + 500)/1000`、圆内平均 falloff=500‰（平均点燃率=intensity‰）、圆面积 πr² 估算。

| 神力 | 默认参数（radius / strength / cd / params） | 实际效果（设计态） | 强度判定 |
|---|---|---|---|
| `fire` | r=10（max 38）· str 600 · **cd 0** · intensity 600 | 圆内随机点燃：r10≈314 格 × 平均 60% ≈ **190 格**；r38≈4536 格 ≈ **2700 格**；每 8 tick 每燃格向 4 邻以 `300‰ × (1−moist/128)` 概率蔓延；**PowerRuntime 从不把 fire 1→2（焦土）或熄灭、不耗燃料/植被、无燃烧时长** | **过强（P0-2/P1-3）**：无 cd + 可一次点 190–2700 格 + 永不自灭 → 一旦接线，一击可烧穿全图；且全图扫描 `spread_fire` 每 8 tick O(W×H) |
| `rain` | r=45（=6362 格）· str 700 · cd 8 · ttl 300 | 圆内每格 `moist += 12`（=自然降雨 14/40t 的 ~34 tick 量），燃格立即 `SetFire 0`，并生成 `WeatherCell(Rain) r45 ttl300`（按天气表再加 14/40t，300 tick 最多再 +~105） | **偏强（P1-2）**：cd 仅 8 tick（0.8 s），半径 45 > fire 最大 38，一次可把 6362 格湿度抬到饱和并覆盖任何火场；与 fire 形成“雨永远压火”的单调对局 |
| `lightning_storm` | r=55（≈9500 格）· str 600 · cd 40 · count 5 | 在圆内均匀抽 5 个格 `SetFire 1`（落水/已燃跳过）+ `WeatherCell(Thunderstorm) ttl300`；**不伤实体**、无持续落雷 | **偏弱（P1-3）**：约 2–4 个点燃点 vs `fire` 的 190–2700；cd 40 还比 fire 长；tooltip 写“连击约每 4 tick 一道”与“连续落雷”，实现为瞬时 5 道 |
| `quake` | r=**100**（param 默认，>max 64）· mag 700 · cd 60 | 半径 100 圆内每格下沉 `want = 1+(mag×(w+500)/1000)/150` → 中心 8 dm、中段 6 dm、边缘 3 dm（**0.3–0.8 m**）；push `Hazard(Earthquake) ttl 20`（PowerRuntime 的 hazards 只是最小记录表，无余震/倒树/伤亡/建筑伤害）；wx `QuakeHazard(max_jolt 12 dm, toppling 80‰, building_damage 45, people_damage 350‰, aftershocks 40/120/240)` 未接 | **偏弱 + 口径矛盾（P1-4/P1-5）**：0.3–0.8 m 凹陷 vs 世界高程范围 300 m（35 m 才算 plateau），几乎只看得出“轻微下沉”；无任何伤害；半径默认 100 绕过 max_radius 64 |
| `meteor` | r=35（≈3848 格）· str 600 · cd 60 · fall_ticks 10 · ignites 1 | 立即下沉弹坑 `2+str/100=8 dm`（**0.8 m**）+ 圆内 **~60% 陆格点燃（≈2300 格）** + `Hazard(Meteor) ttl 10`（无冲击伤害/延迟；`fall_ticks` 只当 hazard ttl） | **过强且偏科（P0-2/P1-3）**：实质是 r35 的超级引火（比 fire 默认强 12×），坑深却只有 0.8 m、无伤亡；tooltip 的“下落需要数 tick / 冲击伤亡”未实现 |
| `spawn_person` | r=0 · 单格 · **cd 0** · count 1（1..16）/ age 1 | `EntityOp::Spawn(Person)` × count（PowerRuntime 自己的 `PowerEntity` 表；**不在 `SimSession` 的 life roster 里**） | 偏高（P2-1）：无 cd、无上限、count 1..16；接入 session 后需映射到真实 `Person` 并设 cd（建议 20）与 count 上限 |
| `bless` | r=24 · duration 200 · cd 40 | 给半径内 Person/Agent 加 `Modifier(Bless)`（仅 `PowerEntity.modifiers` 标记，**无任何数值效果/无消费者**） | **无效（P1-7）**：好感/增产/士气等均未实现；curse 同（duration 400） |
| `heal` | r=30（param 15..50）· cd 40 | 半径内目标 `hp=max_hp` 并移除 Curse 修饰符；**不回饱食/温暖/不结束瘟疫**（tooltip 写了“恢复健康、饱食与温暖；对瘟疫聚落等于结束疫情”） | 中等（P1-7）：相对 harm（占位）很强，cd 40 合理；但覆盖面比文案窄 |

补充：`raise/lower`（非 V0 8 但同批 12 handler）：`base_dm = 1 + radius/8 + strength/250` → 默认 r30/str600 中心仅 **6 dm（0.6 m）**（边缘 3 dm）；半径 30 每次抬 0.6 m，造 35 m 高原需 ~58 次（cd 0 可连点）。四舍五入后单次地形改动量相对世界高度（−255..300 m，target peak 115–135 m）**偏小**，建议 ×3–4（P1-4）。

### 3.4 tooltip / 文案 vs 实现不符（4 处，P1-8）

| 神力 | `onboarding.ron` tooltip | handler 实现 |
|---|---|---|
| `lightning_storm` | “连击约每 4 tick 一道；注意风向”“连续落雷” | 瞬时落 `count` 道，无 4 tick 间隔、无持续、无风向 |
| `quake` | “余震最多 3 次；可能唤醒废墟巨像；倒树毁墙” | 仅下沉 + 空壳 hazard，无余震/巨像/倒树/毁墙 |
| `meteor` | “下落需要数 tick，期间可暂停观察”“撞击坑、火焰与冲击伤亡” | 即时弹坑 + 点燃，无延迟、无冲击伤亡 |
| `heal` | “恢复健康、饱食与温暖；对瘟疫聚落等于结束疫情” | 仅 hp 回满 + 移除 Curse |

---

## 4. 群系 / 天气 / 灾害

### 4.1 26 群系：没有“生成概率和 = 1000‰”这回事

- `content/biomes.ron` 的 26 条 `BiomeDef` **没有权重字段**（只有 `tags / temp_c / moisture / elevation_m / forage`），生成不是按概率加权抽样，而是 `wb_world::gen::biomes::BIOME_RULES` 的**阈值判定 + 后命中覆盖**（`priority 0,10,…,250`；`0=rocky_wasteland` 为无条件兜底；`ice(240)`/`swamp(250)` 最后求值）。因此“26 群系概率和=1000‰”不适用；若产品侧需要权重（如 `biome_fauna` 刷新权重），需另建表（当前无 `biome_fauna.ron`，由 `habitat` 反推）。
- **规则覆盖自洽**：26 条规则与 `BIOME_KEYS` 一一对应；`rocky_wasteland` 兜底覆盖“温带干地”（−4<temp<12 且 moist<60 等未被后规则接管的格）；`beach`(110) 覆盖海岸候选；`ice`/`swamp` 优先级最高。`eval_condition` 无不可达分支（每个 biome 至少有一组特征可命中；`volcano` 需 `global_peak ∧ elev≥1000 dm`，`alpine` elev≥1000 或 temp≤−8∧elev≥700，均在世界 elev 范围 0..3000 dm 内）。
- **单位矛盾（P1-18）**：`biomes.ron` 字段名 `elevation_m`（米）给出的范围远超世界实际：`mountain 600..2500 m`、`alpine 1000..4000 m`、`volcano 1000..4500 m`、`deep_sea -2000..-100 m`、`reef -80..0 m`；而 `wb_world::gen::params` 的 `ELEV_MAX_DM = 3000`（**分米**，上限 +300 m）、`ELEV_MIN_DM = −2550`（−255 m）、`target_peak_dm 1150–1350`（115–135 m）、`deep_sea_dm = 40`（4 m）。规则阈值（`elev≥350/600/1000`、`water≥40`）走的是 **dm**。即：按 `biomes.ron` 的米制范围，mountain/alpine/volcano/deep_sea/reef **永远不可能出现**；两套数只差一个 ×10 的单位。当前 `BiomeDef` 仅图鉴描述、不参与判定，故不致命，但若 C1 要做数据驱动群系分类，必须把 `elevation_m` 改 dm 或改规则阈值（P1-18）。
- **栖息分布偏斜**（栖居物种数）：mountain 34、forest 29、badlands 26、swamp 25、alpine 21、shallow_sea 20 居前；`rocky_wasteland 0`、`ice/stream/pond 3`、`beach/falls 5`、`savanna/tundra 7` 居后。物种多样性过度集中在山地/森林/沼泽/恶地，贫瘠群系无“居民”（P2-4）。
- **forage**：14 类 forage 被 26 群系引用；`volcano` 仅 `wood,fruit` 两项（火山不仅贫瘠还只有木头水果，略显不合理，P2）；`ice` 给 `grass,leaves,wood`（冰面产草，可为“冰下/岸边”解释，存疑）。
- 生物群系危险/资源：`biomes.ron` 无危险/资源字段（仅 forage），危险来自 `hazards.ron` 自然常年/灾害与 `weather.ron`；资源（矿/石）来自 `wb_world::gen` 规则（`ORE_MIN_ELEV_DM=300`），与群系无直接绑定。

### 4.2 天气（13 态 + 10 局部体）

- 季节权重 `season_odds`（春/夏/秋/冬，相对权重，**总和并非 100/1000**——130/139/147/137，符合“权重”用法但需在文档写明不做归一化假设）：各态春季和 130、夏 139、秋 147、冬 137；分布合理（冬季雪 26、暴雪 9；夏季雷暴 12、热浪 16、干旱 18；秋季雨 22、寒潮 8）。
- `fire_mult_permille`（clear 1000、dry/drought 2200、heatwave 1800、gale 1500、rain/snow/blizzard/thunderstorm 0）在 `wb_sim` 全仓**未被任何运行期代码消费**（grep 仅定义与字面量）→ 火险系数空转（P1-19）。
- 自然雷击：`wx::weather::apply_lightning` 会调用 `WeatherSink::lightning`，但 `impl WeatherSink for WorldMap` **保持默认空操作**（代码注释“04 火系统接线前不发火”）→ 雷暴天气目前不会点燃任何东西（P1-19）。
- 湿度增量（`moist_per_40t`）：rain +14、thunderstorm +18、snow +4（并 snow +10）、blizzard snow +18、drought −18、heatwave −12、sandstorm −10、coldwave −6、gale −2、clear −1、fog +1、cloudy/overcast 0 → 长期均值可正可负，气候平衡合理；`storm_freq_permille=60`、`natural_cell_cap=16`、`cover_chunk_cap=128`、`advect_permille=500` 正常。
- 局部天气体 10 个参数槽（kind 3..12；r 4..192；spawn_permille 多数 200，drought/heatwave/coldwave 为 2，ttl 120–2400）合理偏稀有（大范围气候体每 40 tick 2‰ 机会）。

### 4.3 灾害（14 类 + 9 参数类 + 2 事件类）

- `natural_yearly_rolls`：`quake 1/2000`（0.05%/年）、`volcano 4‰`（0.4%/年）、`locust 2‰`（0.2%/年）、`hurricane 1/4000`（0.025%/年）。1 年 = 400 tick = 40 s → 30 分钟（1800 s = 45 年）内自然灾害期望：**火山 0.18 次、蝗灾 0.09 次、地震 0.02 次、飓风 0.01 次**——玩家基本见不到自然灾害（P2-9：若 V0 演示需要天气/灾害戏码，可调高 5–10× 或靠天气/神力脚本触发）。
- `crop_mult`：drought 500、locust 700、coldwave 600、flood 500、heatwave 700、blizzard 500（作物减产 30–50%）；`resilience_weights` 150–200（消防/粮仓/海堤/灌溉/医师/石构）合理。
- `param_classes` 齐全（volcano 15–65 / quake 70–225 default 100 / tornado 11–35 / meteor r 10–80 default 35、fall 5–60 default 10 / flood / tsunami / locust / slide / drought / wildfire ignite 1000、lightning 900、dragon 800 等），**参数本身是平衡的**；问题只在 `PowerDef.max_radius=64` 与 quake/hurricane 的参数上界冲突（§3.1）以及 `PowerRuntime` 最小 hazard 表没有接入 `wx::HazardTable`（设计态神力 quake/meteor 的伤害/余震/倒树均不会发生，属已知在飞合并项）。

---

## 5. 商品 / 配方 / 建筑 / 科技 / 物品词表

### 5.1 16 商品价格 vs `wb_sim::econ` 内置价（12/16 不一致，P1-17）

`goods.ron` 的 `base_value` 单位 = 0.01 粮（`100`=1.0 粮）；`crates/wb_sim/src/econ/goods.rs::BASE_PRICE_Q12` 是另一套 Q12 价。换算对照（粮当量）：

| 商品 | goods.ron | econ BASE_PRICE | 一致？ | | 商品 | goods.ron | econ BASE_PRICE | 一致？ |
|---|---:|---:|---|---|---|---:|---:|---|
| grain | 1.0 | 1.0 | ✓ | | ingot | 5.0 | 4.0 | ✗ |
| flour | 1.5 | 1.5 | ✓ | | tool | 5.0 | 8.0 | ✗ |
| bread | 2.5 | 2.5 | ✓ | | weapon | 14.0 | 12.0 | ✗ |
| meat | 0.9 | 2.0 | ✗ | | cloth | 1.2 | 4.0 | ✗ |
| fish | 0.7 | 1.5 | ✗ | | coin | 1.0 | 1.0 | ✓ |
| hide | 0.6 | 1.0 | ✗ | | luxury | 5.0 | 16.0 | ✗ |
| wood | 0.75 | 1.0 | ✗ | | ore | 1.4 | 1.5 | ✗ |
| plank | 0.8 | 2.0 | ✗ | | stone | 0.5 | 1.0 | ✗ |

- 现状：`goods.ron` / `recipes.ron` 只被 `wb_data` 解析校验，**未投影进 `ContentBundle`、未被 econ 消费**（`wb_api/src/content.rs:454` 注“goods/recipes 不在 V0”；econ 使用内置 16 价 + 14 配方 `econ/recipe.rs`）。两套同时存在，接线时必冲突（例如按 content 配方 + econ 价：`saw_plank` 2 wood(2.0)→3 plank(6.0) = 3.0×；按 content 价只有 1.6×）。**P1-17：在 C1 之前定一个真源**（建议 goods.ron 价格表为准，econ 的 `BASE_PRICE_Q12` 改为从 `GoodDef` 派生/单测对账）。

### 5.2 12 条配方的价值/耗时（内容价口径）

| 配方 | 投入（粮当量） | 产出（粮当量） | 毛利 | 倍数 | work_ticks | 毛利/tick | 问题 |
|---|---:|---:|---:|---:|---:|---:|---|
| `mill_flour` | 2 grain=2.00 | 2 flour=3.00 | +1.00 | 1.50× | 40 | 0.025 | ok |
| `bake_bread` | 2 flour=3.00 + firewood(缺价) | 3 bread=7.50 | +4.50 | 2.5× | 60 | 0.075 | 火木无价；偏高 |
| `saw_plank` | 2 wood=1.50 | 3 plank=2.40 (+straw 250‰) | +0.90 | 1.60× | 40 | 0.022 | ok |
| `tan_leather` | hide 0.60 + bark(缺价) | leather(缺价) | — | — | 50 | — | **输入/输出 2 物无 GoodDef** |
| `weave_cloth` | 2 hemp_fiber(缺价) | 2 cloth=2.40 | — | — | 40 | — | 输入无价 |
| `smelt_iron` | 2 ore=2.80 + charcoal(缺价) | 1 ingot=5.00 | +2.20 | 1.79× | 100 | 0.022 | 木炭无价；ok |
| `forge_iron_tool` | 2 ingot=10.00 + wood 0.75 | 1 tool=5.00 | **−5.75** | **0.47×** | 90 | −0.064 | **价值倒挂（P1-15）** |
| `forge_iron_sword` | 2 ingot=10.00 + leather(缺价) | 1 weapon=14.00 | +4.00 | 1.40× | 120 | 0.033 | 皮革无价；ok |
| `mint_coin` | 1 ingot=5.00 | 4 coin=4.00 | **−1.00** | **0.80×** | 60 | −0.017 | **价值倒挂（P1-15）** |
| `brew_ale` | 2 grain=2.00 + firewood(缺价) | 3 ale(缺价) | — | — | 60 | — | 输出无价 |
| `grow_grain` | seed_grain(缺价) | 8 grain=8.00 + 4 straw(缺价) | — | — | 100 | — | 种子无价（无成本） |
| `make_charcoal` | 3 wood=2.25 | 2 charcoal(缺价) | — | — | 50 | — | 输出无价 |

- **7/12 配方引用了不在 `goods.ron` 16 商品内的物品**：`firewood, bark, hemp_fiber, charcoal, leather, seed_grain, straw, ale`（8 个 id，均在 `registry.items` 55 项内但无 `GoodDef`/无 `base_value`）→ 经济系统无法给它们定价/扣成本（P1-15）。建议在 `goods.ron` 增补 8 条扩展商品（建议 `base_value`：firewood 50、charcoal 60、leather 120、bark 20、hemp_fiber 15、seed_grain 40、straw 10、ale 180），或把配方输入输出改回 16 商品内。
- **改值建议**：`goods.ron` 的 `tool` 500→**750**，同时 `recipes.ron` 的 `forge_iron_tool` 投入 `ingot×2`→`ingot×1`（成本 5.75→产 7.50 = **1.30×**）；`mint_coin` 产出 `coin×4`→`coin×5`（1 ingot 5.00 → 5 coin 5.00 = 1.00× 保值发行；或 coin 100→125 使 4 枚=5.00）；`bake_bread` 若 firewood=50：投入 3.50 → 7.50 = 2.14×，可把 `bread` 250→220 或产出 3→2。

### 5.3 建筑 / 科技 / 职业的物品与建筑词表双轨（P1-16）

- **物品 id 双轨**：`buildings.ron / tech.ron / jobs.ron` 共引用 38 个材料/产出 id，其中 **28 个不在 `registry.items`**：`log, ore_copper, ore_tin, ore_iron, coal, ingot_copper, ingot_tin, ingot_bronze, ingot_iron, ingot_steel, cake, timber_beam, seed_flax, seed_vegetable, flax, root_veg, berries, mushroom, fruit, hardwood, iron_sword, axe, pick, chainmail, linen, wool_cloth, felt, sailcloth`；而 `registry.items` 有 55 项，其中 **45 项（meat/fish/hide/wood/ore/ingot/tool/weapon/coin/luxury/leather/…几乎全部战利品）从未出现在建筑/科技/职业里**。同一概念两套命名：`wood ↔ log`、`ore ↔ ore_iron`、`ingot ↔ ingot_iron`、`plank ↔ timber_beam`、`weapon ↔ iron_sword`、`tool ↔ axe/pick`、`cloth ↔ linen/wool_cloth`。这是 batch1 作者数据（`data_world.mjs` 的 draft 词表）与 `registry.items`（batch1+2 战利品扩展）未对齐的遗留（P1-16）。
- **建筑引用悬空**：`upgrade_to` 指向 7 个不在 `buildings.ron` 的建筑：`house_large, warehouse_large, smithy, carpenter, library, temple, shipyard`；`tech.requires` 的 `learn.facility` 引用 `workshop, town_hall, mint, temple`（4/6 不在 buildings.ron）；12 个 `jobs` 的 `buildings` 引用 16 个建筑，其中 12 个不在 `buildings.ron`（`orchard, lumber_camp, minehead, ember_vault, smithy, weaver, library, shrine, temple, cathedral, storehouse, stockpile`）；`lore/faiths.ron` 10 座 shrine 不在 buildings.ron（check_content 10 条 warning，已登记）。
- 建议：C1 前不强制补齐全部建筑，但 `content-balance-fix` 至少给 `registry.items` 增补上述 28 个 id（或建立显式别名映射表 `log→wood` 等），让引用闭合、`check_content` 增加 item 引用校验；Tech 成本/工期（20–240 点，E0–E6）与建筑 `work_ticks` 20–320、`durability` 50–300、`salvage` 300–600‰ 均单调合理。

---

## 6. 可玩性 / 多样性（标签 × 生态 × 内容在 V0 的落地度）

- **物种层级与角色**：101 种 = 45 基础生产者（食草/滤食/食腐/食虫/魔力）+ 29 L2 中级（狼、熊、虎、人、哥布林、精灵……）+ 25 L3 顶级/神话 + 2 L4（jiao、leviathan）。普通 76 种中：16 herbivore tag、29 carnivore tag、8 omnivore、5 scavenger、3 insect、7 armored、8 domesticable、7 holy、6 sapient tag（实际 `sapience=Sapient` 6 个种族：person/elf/dwarf/orc/goblin/merfolk，`niche=Sapient` 11 个含 5 神/unicorn/kitsune 等）。
- **可驯服**：15 种有 `tame` 字段（chance 0.08–0.3；`plant_feed` 11 种、`meat_raw` 4 种：wolf/falcon/owl/griffin/wyvern 中 4 个肉食 + wolf）；`rideable` 字段全为 false（**内容层没有任何可骑乘物种**，但规则 `r37_mount/r44_ride_speed/r39_war_beast_charge` 用了 `Trait("ridden")`——需 `tame.rideable=true` 或规则由外部 Trait 注入）。建议至少 `mammoth/griffin/wyvern/unicorn` 的 `rideable` 设 true（P2-10，配 r37/r44）。
- **派系**：wild 54 / neutral 13 / hostile 12 / undead 6 / demon 5 / divine 5 / tribe 5 / player 1（person）。
- **群聚**：Solitary 59 / Herd 16 / Flock 7 / Pack 6 / Swarm 6 / Tribe 6 / Pair 1；`social.leader=true` 58 种全部带 `leader` tag（已修），`territorial=true` 17 种。
- **规则生态可用性**：96 规则 0 死规则；45 条周期规则每 400 tick 年触发 1530 次/生物（平均 3.83 次/tick/生物）；事件规则 51 条挂在 `sense/damaged/killed/fed_by/season_changed/mount/drink/ate/effect_expired/caravan_arrived/hazard/mythic_roar/ability:fire_breath/ability:cleanse/...`。**但 V0 中没有任何内容规则被求值器消费**：`SimSession` 的 AI 使用 `wb_sim::ai::rules::RULES`（44 条样例规则、独立 `RuleIndex`；源码注释 `TODO(merge)` 明确“正式内容由 wb_data 从 rules/<class>.ron 编译为 CompiledRule”），且 `FaunaSystem` 未接入 session（V0 只保留 `InitialFauna` 静态表）。因此当前 V0 可玩性实际由 8 物种 + 人 + 天气 + 经济（内置 14 配方）+ 叙事 6 系统构成，101 物种/96 规则的内容生态是 V1 才“活”。
- **V0 体验风险（游戏性）**：① 8 神力全空转（§3.2）；② 动物不 tick → 看不到捕食/逃逸/繁殖；③ 人类人口在实跑中出现 64→0 / 48→16 且无出生（`verify-v0-live-run` 实测）——属生命系统平衡/接线问题（非本任务内容数据，但影响 U40，建议转交 life/V0 任务）；④ 初始动物群用旧 `rabbit/bird` 超集栖息表，接入 content 后会出现物种分布收缩（CP-P1-02 已知）。

---

## 7. 确定性 / 性能数值

- **内容规模基准（`creature-interaction-lab/results/median.txt`，Node 24 单进程，3 次中位，含并发负载）**：加载解析 143.6 ms；建索引 24.9 ms；关系全量 N=101 24.4 ms（合成）/ 58.2 ms（真实，**4.83 µs/无序对**）；规则匹配 **0.487–0.505 µs/query**；500 事件/tick → **0.252 ms/tick**；6867 断言 49.1 ms；食物网 9.0 ms；heap 43.9 MiB / RSS 147.2 MiB。这是 JS 原型的上限估计；Rust 同等索引应 ≤ 0.1 ms/tick 量级。
- **101 物种 × 104 规则的真实规模**：不应写成“每 tick 遍历 101 物种 × 104 规则”。96 内容规则中 45 条为周期规则，按 `every` 分桶后每生物每 tick 期望仅 **3.83 次**条件求值（每 400 tick 年 1530 次）；事件规则由事件触发。若不用索引硬扫：1000 生物 × 45 周期规则 = **45,000 次/tick**；用周期桶+tag 倒排位集（lab 已实现，`RuleIndex` 位集）→ **3,826 次/tick**（1000 生物）；10,000 生物 ≈ 38k 次/tick，仍轻。Rust `wb_sim::ai::rules::RuleIndex` 已是同类位集结构（44 条样例），**接入 96 条内容规则时必须复用该索引**（不要 per-tick 全表扫描）；`r25_boids_separate`（every 2）和 `r04_ambush_strike`（every 4）是最频繁的两条，贡献 600/400 tick·year，可延迟/分片。
- **确定性**：内容数据层无随机；规则用 `Chance` 原子（确定性 RNG 流）；`wb_sim::powers` 的 `resolve` 仅用 `mix64(tick,power,center,salt)`（可复现）；`spread_fire` 用 `mix64(salt ^ x<<32 ^ y ^ tick)`（可复现）。无浮点、无 `HashMap` 迭代序（lab/源码一致性检查通过）。
- **性能隐患（接线后）**：
  1. `PowerRuntime::spread_fire` **每 8 tick 全图扫描** `for y in 0..h { for x in 0..w }`（1024²=1.05M 格 / 2048²=4.2M 格；即使 0 个燃格也照扫，扫描在燃烧前判断）。建议维护 `burning_cells: BTreeSet<(u16,u16)>`（或 chunk 级 burning flag），仅在非空时扩展边界，避免 O(W·H)；且燃格数无上限增长（不熄灭 → 集合只增不减）。
  2. `fire`/`meteor` 单次解析在 r38–r64 时生成上万个 `TerrainOp` 与 `EditOp` 批（r64 圆 12,868 格；meteor r35 3,848 格），`execute_resolution` 逐格写 + `EditState::apply_batch_with_effects` 分批（`EDIT_BATCH_MAX`）——2048² 下 r64 操作约 1.3 万格，单次可接受（毫秒级），但配合每 8 tick 全图火蔓延与 40 个占位 handler 无压力；建议给 `fire`/`meteor` 面积做上限（见改值）。
  3. `1000+` 实体时 `PowerRuntime` 的 `entities.iter_mut().find` 是 O(N) 线性（Heal/Bless 半径 30 对 1000 人 ~ 1000 次查找 × 目标数），对 V0（≤ 64 人）无影响，V1 需换索引。
- **存档/回放**：`PowerState`（冷却/favor/charges）尚未被 sessions 保存路径覆盖（`state-hash-coverage-audit` 已记录）；一旦神力接入 session，需把 `last_used/charges/favor` 纳入 `world_hash` 16H 子区，否则同种子读档后冷却不一致（确定性风险，转交 T2/T6）。

---

## 8. 问题清单（P0 / P1 / P2）

> 归属缩写：`content` = `game/content/**`；`sim` = `crates/wb_sim/**`；`world` = `crates/wb_world/**`；`app` = `crates/wb_app/**`；`headless` = `crates/wb_headless/**`；`V0-07/T6` 等为在飞任务。改值均为**建议值**。

### P0（破坏 V0 可玩 / 接线即失控）— 2 项

| ID | 问题 | 证据 | 建议改值/改法 | 影响 | 归属 |
|---|---|---|---|---|---|
| P0-1 | **8 个 V0 神力在实跑链路全部空转**：`SimSession::apply_world_command` 对任意 `PowerId` 一律 `SetMoist(+strength/100)`；`RealDriver` 用 `fnv1a_16%4000+1` 造 PowerId 且不解析坐标；`wb_app` 面板只 toast PENDING 且 `V0_POWERS` 是旧 id（`lightning/earthquake`）+6 占位 | `sim/session/tick.rs:430-476`；`session/host.rs:1547`；`headless/real_driver.rs:80-110`；`app/ui/powers.rs:99-210`；`verify-v0-live-run` 实测 8 次 Power 全 Applied/Fx=0 | `SimSession` 持有 `PowerRuntime`，阶段 1 改调 `PowerRuntime::step_command_phase`；`RealDriver` 改用 `builtin_id(power_name)` 并读 `x/y/radius`；`wb_app` 按 `V0_DEMO_POWER_IDS`（8 项）从 ContentBundle 派生按钮并接 `PowerHost::apply_power`；`V0_POWERS` 旧 id 删除或改 `lightning→lightning_storm`、`earthquake→quake`（app 表 12 项含 6 占位、缺 `bless/meteor`，与 `onboarding v0_demo` 8 项并存 → 统一为 `V0_DEMO_POWER_IDS` 并由 ContentBundle 投影） | V0-P08 全灭；U40 可玩性“神力”维度为 0；`verify_v0` 无法通过 | V0-07 / T6 / T7 / app（已在飞，需排期优先） |
| P0-2 | **fire / meteor 无熄灭、无燃料、无燃烧时长、fire 无冷却且面积大**：`spread_fire` 每 8 tick 每燃格 30% 向 4 邻蔓延（湿度线性降低），但没有任何代码把 `fire=1 → 2(焦土)` 或 `→0`；不检查 `veg/tree` 燃料；`fire` 无 cd、r10 默认≈190 格（r38≈2700 格），`meteor` r35≈2300 格点燃；`PowerRuntime` 灾害是最小空壳表 | `sim/powers/runtime.rs:616-681`（`spread_fire`）；`handlers.rs:449-530`（fire）/`:583-669`（meteor）；`content/powers.ron` fire cd=0 | `spread_fire`：每个燃格每 8 tick 以 `300‰` 概率成熟 `state=2`（焦土）；只点燃 `veg>0 || tree>0` 的陆格；`burning` 用 `BTreeSet` 边界集，取消全图扫描；`fire`：`cooldown_ticks 0→20`、`default_strength 600→450`、`max_radius 38→24`；`meteor`：`max_radius 64→40`、`ignites` 默认保持 1 但点燃率 `strength*0.6`（≈1380 格）；`rain` 灭火保留；加 `max_burning_cells` 上限（如 4096，超出只成熟不扩散） | 不修则 V0 演示中玩家点一次 fire/meteor，地图持续烧到水面/湿润边界，永不恢复；帧耗时随燃格数增长 | sim/powers + content |

### P1（明显失衡 / 数值 bug / 一致性）— 19 项

| ID | 问题 | 证据 | 建议改值 | 影响 | 归属 |
|---|---|---|---|---|---|
| P1-1 | 8 内置 fauna vs content 多字段不一致（HP 覆盖函数未调用；速度单位差 4–8×；full prey 缺 4/3 个；bootstrap `rabbit/bird` 与栖息超集；龙寿命 4000 vs 不朽；hare/swallow/fish 成年/寿命） | §2.7 表；`fauna/species.rs:240-440`；`session/bootstrap.rs:412-520` | 从 `ContentBundle.species` 全字段生成：`speed=round(run*10)`、`max_age=lifespan[1]`（0→极大值）、`adult=mature_days`、`prey`=diet Prey、`locomotion`=layers、`diet`=diet 推导；bootstrap habitat 改 content `habitat`；删 `rabbit/bird` 旧 key（或留别名映射） | V0 动物行为与图鉴数值对不上；接 content 后动物分布突变 | fauna / session / content |
| P1-2 | `rain` 过强：默认 r45（6362 格）瞬时 `moist += 12` + 熄火 + 300t 雨体，`cd=8` tick；半径大于 fire 最大值 | `handlers.rs:326-388`；`powers.ron` rain cd=8 | `cooldown_ticks 8→40`；`add = strength*18/1000 → strength*10/1000`（默认 700 → +7）；`ttl` 默认 300→200；`max_radius 64→48` | 玩家可每 0.8 s 全图加湿/灭火，气候与火险被一键抹平 | content/sim |
| P1-3 | 引火类强度倒挂：`fire`（无 cd，190–2700 点燃）≫ `lightning_storm`（cd40，5 道≈2–4 点燃、0 伤害）；`meteor` 同源 ≈2300 点燃 | `handlers.rs:396-447`（lightning_storm）、`:449-530`（fire）、`:583-669`（meteor）；`powers.ron` | lightning_storm：`count 5→8`，每 4 tick 落 1 道（按 tooltip），落点 1 格内实体 `25% max_hp` 伤害；或额外带 `Thunderstorm` 持续落雷（接 weather）；fire 按 P0-2 收窄；meteor 按 P0-2 | 强神力选 fire 就够，lightning_storm 沦为装饰 | sim/content |
| P1-4 | 地形神力幅度过小：raise 默认中心 6 dm（0.6 m）；quake 0.3–0.8 m；meteor 坑 0.8 m；相对世界 300 m（plateau 35 m、mountain 60 m、alpine 100 m） | `handlers.rs:238-252, 531-552, 596-618`；`world/gen/params.rs:56` | `raise/lower`：`base_dm = 3 + radius/4 + strength/100`（r30/600 → 16.5 dm ≈ 1.65 m，×2.75）；或对 `delta` 统一 ×3；`quake`：`want = 1 + mag*(w+500)/1000/50`（×3 ≈ 0.9–2.4 m）；`meteor`：`base_depth = (2 + strength/100) * 3`（2.4 m） | 地形神力“点不痛”，做不出山/裂谷；与玩法预期不符 | sim/powers |
| P1-5 | 半径参数与 `max_radius=64` 矛盾：`quake params.radius 70..225 默认 100`（handler 绕过 max_radius 直接用 100）；`hurricane 60..120 默认 80`；`volcano 15..65`；`cancel_hazard 1..128`；显式 `op.radius=64` 反而比默认 100 小 | `powers.ron`；`handlers.rs:528-545`；`hazards.ron quake.radius(70,225)` | 统一口径二选一：① `quake`：`base_radius 64→96`、`max_radius 64→120`、`params.radius 48..120 默认 80`（`hazards.ron` 同步）；`hurricane`：`params.radius 40..64 默认 60`（或 max_radius→120）；`volcano params.radius 15..64`；`cancel_hazard params.radius 1..64`。② 或者 handler 一律走 `normalized_radius` 并钳制 param 到 64 | 预览圆与实际范围不一致；UI 滑块上限与效果矛盾 | content + sim |
| P1-6 | 神力无经济：52/52 `cost_faith=0`、`charge_max=0`、22 条 cd=0；`PowerCostMode` 默认 Free | `powers.ron`；`registry.rs`；`runtime.rs:697-716` | 给 V0 8 + 常用条设 cd/faith（默认 `PowerCostMode::Faith` 或保持 Free 但 cd 必设）：`fire` cd20/faith5；`rain` cd40/5；`lightning_storm` cd60/15；`quake` cd90/30；`meteor` cd90/40；`heal` cd60/15；`bless` cd60/10；`spawn_person` cd20/5；`raise/lower/flatten/smooth` cd0/1；`harm` cd30/10；`spawn_tribe` cd120/20；`summon_myth` 保持 200/60；`nuclear` 300/200 | 无任何资源压力，玩家可无限刷高危神力；信仰/神恩系统无落点 | content / sim |
| P1-7 | `bless/curse` 只写 `PowerEntity.modifiers` 标记、无任何玩法消费者；`heal` 只回满血+移除 Curse，与 tooltip（饱食/温暖/瘟疫）不符 | `runtime.rs:1240-1305`；`api/power.rs:418-424`；`onboarding.ron` heal/bless | bless：+10% 产出/士气/恢复（在 life/econ 读取 modifier）；curse：−10% 士气/产出、+10% 疾病易感；heal：`EntityOp::Heal` 补 `hunger=0/energy=full`，若附近聚落有 plague 则 `cure_plague` | 信仰类神力按下去看不出区别 | sim + content（或改 tooltip 对齐现状） |
| P1-8 | tooltip ↔ handler 语义不符 4 处（lightning_storm 间隔/持续、quake 余震/巨像/毁墙、meteor 延迟/冲击伤亡、heal 覆盖面） | §3.4 表；`onboarding.ron` 对应条 | 按 tooltip 补实现，或把 tooltip 改成现状（低成本）：建议优先补 `lightning_storm` 每 4 tick 一道、`meteor` 延迟 `fall_ticks` 后落地 + 范围伤害、`quake` 接 `wx::HazardTable` 余震；heal 改文案 | 玩家预期落差（“说好的地震毁墙呢”） | sim/content |
| P1-9 | 繁殖爆炸种 8+：locust r×100=11.45（倍增 6 tick，cap 1200/0.06）、bee 7.96（cap 800）、anchovy 7.49（cap 1500）、shrimp 6.77（cap 1000）、glowmoth 3.89、crab 3.82、fish 3.30（cap 3000）、spider 3.30、vole 3.27 | §2.4 表；各物种 `reproduce`/`capacity` | 建议值（改后 r×100）：`locust` litter 15-20→8-10、gest 15→60、mature 10→40、global_cap 1200→400、per_cell 0.06→0.03 → r=2.20（倍增 32）；`bee` litter→4-8、gest 20→40、mature 14→30、cap 800→300 → 2.56；`anchovy` litter→8-12、gest 20→50、mature 20→40、cap 1500→600 → 2.56；`shrimp` litter→5-9、gest 20→45、mature 20→40、cap 1000→400 → 2.29；`fish` litter→4-10、gest 40→70、cap 3000→800 → 1.77；`glowmoth` litter→2-5、gest 30→45、cap 120→60 → 1.93；`crab` litter→4-8、gest 25→35、cap 300→200 → 2.39；`spider` litter→4-8、gest 40→50、cap 200→120 → 1.99 | 一次虫害/鱼汛/蜂群事件即可打满实体上限；生态在数秒内被单物种淹没 | content |
| P1-10 | 普通层巨型种离群且多无天敌：whale 2600（2 天敌）、megalodon 2400（1）、giant_ape 1400（0）、mammoth 1300（0）、cave_worm 1100（0）、sandworm 1100（0）；且 megalodon/giant_ape 的 DPS 1.80/1.50 为普通层最高 | §2.1/§2.2；各物种 `hp`、`capacity` | 建议：`whale` hp 2600→1500；`megalodon` 2400→1500、bite `Dice(6,10,30)`→`Dice(4,10,24)`（63→46）、ram `Dice(4,10,20)`→`Dice(3,10,16)`；`giant_ape` 1400→900、slam 52.5→38（`Dice(4,10,20)`）；`mammoth` 1300→900；`cave_worm` 1100→650；`sandworm` 1100→650；或把这些种标 `mythic` tag + `capacity.global_cap=1` 并纳入 Tier2 阵容 | 它们实为“无神话 tag 的 Boss”，在不吃神话规则的同时有 Boss 体量 | content |
| P1-11 | `tiger` 普通层 DPS 最高（sumDps 2.31；pounce 30.5/20t=1.30，bite 19/16t=1.01），hp 140、无天敌、寿命 900–1600 短、mature 400 | `creatures/batch2/10_tiger.ron` | `pounce`：`Dice(3,10,14)`→`Dice(2,10,10)`（avg 21）、`cooldown 20→24`（dps 0.74）；或 bite cooldown 16→20。改后 maxDps≈1.01、sumDps≈1.75 | tiger 在普通层“有 Boss 的输出、普通的身板”，且无任何天敌 | content |
| P1-12 | 物理免疫 / 高免疫过强：`wraith` hp70 但 `immune:[Bash,Pierce,Cut,Poison]` + armor 60/60/60 → 物理全免，仅火/圣/魔/冰可伤；`mountain_spirit` hp8000 `immune:[Bash,Poison,Ice]` + armor 15 三系 | `creatures/batch2/23_wraith.ron`、`43_mountain_spirit.ron` | `wraith`：`immune` → `[Bash, Poison]`，`armor.pierce 60→24`、`armor.cut 60→24`（保留 fire/holy −20 弱点）；`mountain_spirit`：`immune` → `[Poison, Ice]`（保留 bash armor 15） | 在 V0（无伤害类型、无圣伤来源）wraith 等同无敌；即便后续接线，也会成为无法处理的卡点 | content |
| P1-13 | niche ↔ diet 不一致 10 处：swallow(Predator 无 Prey/0 攻击)、skeleton/wraith/4 元素/冰元素(Predator 无 Prey)、phoenix(Apex 无 Prey)、whale(FilterFeeder 有 Prey)、ghoul(Scavenger 有 Prey) | §2.3；对应 creature 文件 `taxonomy.niche`/`diet` | `swallow.niche` Predator→Grazer（或 Omnivore）；`skeleton/wraith` → Scavenger；`fire/water/earth/air/ice_elemental`、`phoenix` → Symbiont；`whale` 保留 FilterFeeder（滤食兼食小鱼可解释）或改 Omnivore；`ghoul` 改 Predator（袭人） | 规则/AI 按 niche 分派时“Predator 找不到猎物”，行为空转 | content |
| P1-14 | `tame` 字段 15 种 vs `domesticable` tag 仅 8 种：缺 tag 的 7 个（ibex, wolf, falcon, hedgehog, owl, griffin, wyvern）→ `r35/r36/r41/r89/r93` 永不触发 | §2.6；`creatures/**` tags | 给 7 个物种 `tags += "domesticable"`（若允许驯狼/鹰/狮鹫/飞龙）；或删除它们的 `tame` 字段并收窄 bestiary 描述 | 数据给了驯化概率却无法驯服；驯化规则覆盖少 7 种 | content |
| P1-15 | 配方价值倒挂：`forge_iron_tool` 2 ingot+wood(10.75)→tool 5.0 = **0.47×**；`mint_coin` 1 ingot 5.0→4 coin 4.0 = **0.80×**；另 7/12 配方引用无 GoodDef 的物品（firewood/bark/hemp_fiber/charcoal/leather/seed_grain/straw/ale） | `goods.ron`、`recipes.ron`；§5.2 | `goods.ron`：`tool` 500→750；`recipes.ron`：`forge_iron_tool` inputs `ingot×2`→`ingot×1`（成本 5.75→产 7.50=1.30×）；`mint_coin` outputs `coin×4`→`coin×5`（1.00×）；新增 GoodDef（建议值）：firewood 50、charcoal 60、leather 120、bark 20、hemp_fiber 15、seed_grain 40、straw 10、ale 180；`bake_bread` bread 250→220 或产出 3→2（现 2.14–2.5× 偏高） | 生产工具/铸币会造成净亏损（经济 AI 不会做/越做越穷） | content |
| P1-16 | 物品词表双轨：buildings/tech/jobs 引用 38 个 id 中 **28 个不在 registry.items**（log/ore_iron/ingot_iron/brick/clay/cut_stone/paper/seed_flax/…），registry.items 45/55 未被建筑使用；upgrade_to 7 个、tech facility 4 个、jobs building 12 个建筑不存在 | §5.3；`buildings.ron`/`tech.ron`/`jobs.ron` | 在 `registry.items` 增补 28 个 id（或建 `log→wood`、`ore_iron→ore`、`ingot_iron→ingot`、`plank↔timber_beam` 别名表并在 `check_content` 校验 item 引用）；C1 再补 `workshop/town_hall/mint/temple` 等建筑 | 引用不闭合，C1 经济/建筑系统落地时必返工 | content |
| P1-17 | goods.ron 与 econ `BASE_PRICE_Q12` 12/16 不一致（meat 0.9 vs 2.0、fish 0.7 vs 1.5、plank 0.8 vs 2.0、luxury 5 vs 16…）；goods/recipes 未投影进 ContentBundle，econ 用内置 14 配方 | §5.1；`econ/goods.rs:80-97`；`econ/recipe.rs:40-160` | 以 `goods.ron` 为单一真源：econ `BASE_PRICE_Q12` 改为从 `GoodDef.base_value`（centi-grain → Q12：×4096/100）构造并加对账测试；`recipes.ron` 改 feed econ 内置配方表 | 接线时出现“图鉴价 ≠ 市场价”，套利/亏损随真源切换抖动 | sim/econ + wb_data 投影 |
| P1-18 | `biomes.ron` `elevation_m`（米）与 worldgen `elev`（分米、上限 3000 dm=300 m）差 10×：mountain 600–2500 m、alpine 1000–4000、volcano 1000–4500、deep_sea −2000..−100、reef −80..0 永不可达；当前仅描述用 | §4.1；`biomes.ron`；`world/gen/params.rs:56` | 将 `elevation_m` 改名为 `elev_dm` 并把数值 ÷10（或 ×10 世界海拔上限——不建议）；对齐 `BIOME_RULES` 阈值（350/600/1000 dm、water≥40 dm） | 若 C1 用 BiomeDef 做数据驱动分类，山/雪峰/深海/礁石将“不存在” | content |
| P1-19 | `fire_mult_permille` 未被任何运行期代码消费；自然雷击 `WeatherSink::lightning` 对 `WorldMap` 是空操作（`apply_lightning` 调用后无效果） | `wx/params.rs:143`；`wx/weather.rs:1813,1865-1870` | 三选一：① 把 `fire_mult` 用于火蔓延概率（乘 `fire_mult/1000`）；② 实现 `WorldMap::lightning` → `world.set_fire(x,y,1)`（需 EditState）；③ 明确标为 C1 占位并在 doc 注明 | 雷暴/干旱不会引发自然火，火险天气字段空转 | sim/wx |

### P2（打磨 / 低优先）— 12 项

| ID | 问题 | 建议 |
|---|---|---|
| P2-1 | `spawn_person` cd=0、count 1..16、无上限（P2 因在 PowerRuntime 且未接 session）；`spawn_tribe/spawn_herd/spawn_tree/spawn_building/summon_myth` 均占位 | `spawn_person` cooldown 0→20、count max 16→8；占位神力列入 V1 排期 |
| P2-2 | `set_weather.params.kind` 0..13 默认 13 越界（WeatherKind 0..12）；`spawn_herd/summon_myth.params.species` 0..63 < 101 物种 | `set_weather.kind` 0..12 默认 0（或定义 13=auto 并在文档/schema 注明）；species 0..63→0..100（或改为 content id 字符串参数） |
| P2-3 | 生态矩阵：18 个孤立种；39 个非神话种无天敌；9 个捕食者专食 person；bat 仅 glowmoth、imp 仅 locust、air_elemental 仅 swallow、cave_worm 仅 ibex | 补 3–5 条边（如 `tiger→lynx`、`eagle→cave_worm` 幼体、`wolf→giant_ape` 否；优先给 `bat` 加 `Prey:swallow`、`cave_worm` 加 `Prey:deer`、`imp` 加 `Prey:goblin`? 需生境重叠）——至少打破“单猎物链” |
| P2-4 | `rocky_wasteland` 0 物种；`ice/stream/pond` 3、`beach/falls` 5；`volcano` forage 仅 `wood,fruit` | 给 `rocky_wasteland` 补 2–3 种（如 `imp`、`sandworm`、`spider`）；`volcano` forage 补 `seeds,roots` 或说明熔岩生境特例 |
| P2-5 | `goat`/`locust` 的 `Plant:leaves` 在其全部栖息群系 forage 中不存在 | 把 `leaves` 加入 `mountain/alpine/badlands` forage，或删这两物种 diet 中的 `leaves` |
| P2-6 | `thirst_rate` 字段无对应 `NeedKind::Thirst`（48 物种为 0）；`needs` 只有 Hunger/Energy/Safety/Sleep/Social/Reproduction | 文档写明 `thirst_rate` 仅兜底/保留字段，或把饮水并入 Hunger 的 rate；避免读者误以为有独立渴值 |
| P2-7 | `myth_tier≥1` 的 24 个物种无 `mythic` tag，而 `r12/r75/r82/r83/r86` 用 `Tag("mythic")`、`r85` 用 `IsMythic`；`vulture` 作为 T3 神话 Boss（蛙鸟/食腐）观感突兀 | 统一“神话”口径（`IsMythic` 或全部 tier≥2 补 `mythic` tag）；`vulture` 可在 bestiary 说明为“峰巅鹫·食腐领主”或下调为 tier2 |
| P2-8 | rare drops 含 goods 类物品（coin/luxury/weapon/tool/ale/ingot/fresh_water/wood/ore/stone/grain/firewood）——其中 12 个不在 goods 16 商品内，掉落价值记账不清（mimic 掉 coin/luxury/weapon；hydra 掉 fresh_water） | 在 drops 文档里注明物品价值按 registry.items 处理；若要进经济，补齐 goods/GoodDef 或改为专属物品名（如 `mimic_coin`） |
| P2-9 | 自然灾害概率极低：30 min（45 游戏年）期望 volcano 0.18 / locust 0.09 / quake 0.02 / hurricane 0.01 次；weather `season_odds` 权重和 130–147（非 100/1000） | 若 V0 演示要灾害戏码：`natural_yearly_rolls` 提高 5–10×（如 volcano 20‰、locust 10‰、quake 1/400、hurricane 1/1000）；文档写明 `season_odds` 为相对权重 |
| P2-10 | `tame.rideable` 15 种全 false，但 `r37_mount/r44_ride_speed/r39_war_beast_charge` 依赖 `Trait("ridden")` | 给 `mammoth/griffin/wyvern/unicorn` 等 `rideable: true`（同步 UI/资产），或规则改由事件注入 |
| P2-11 | 已知告警：27 `W-RULE-NO-SUBJECT-TAG`（缺顶层主语 tag：r13/r25/r33/r37–39/r42–45/r47/r49–51/r58/r59/r62–67/r72/r73/r75/r86/r89）；10 座 faiths shrine 不在 buildings.ron；8 `W-RULE-CONST`（模板） | 给这些规则补顶层 `Tag(...)`（如 burning 规则补 `Not(Tag("undead"))` 不需要，而是主语 `Tag("mammal")`/`Tag("prey")` 等）；C1 补建筑 |
| P2-12 | 产出/经验离群：22 种 `meat=0`；`whale` xp 160/hp 2600（0.06）、`megalodon` 0.08、`mammoth` 0.08；`falcon` xp/hp 0.56、`wolf/lynx/fennec/bee` 0.50；34 不朽种 hunger_rate 0.01 实际永不饿死 | whale xp 160→400、megalodon 200→450、mammoth 110→260、giant_ape 140→300；`meat=0` 元素/亡灵/神可接受（注明“不可食”）；不朽种 hunger_rate 0.01→0.02 或标明“不饥” |

---

## 9. Top 10 平衡建议汇总表（可直接派给 `content-balance-fix`）

| # | 优先级 | 动作 | 具体改值（文件:字段） | 预期效果 | 工作量 |
|---:|---|---|---|---|---|
| 1 | P0-1 | **接通神力单链**：`SimSession` 接 `PowerRuntime`；`RealDriver` 用 `builtin_id`+坐标；`wb_app` 用 `V0_DEMO_POWER_IDS` 8 项 | `sim/session/{host,tick}.rs`；`headless/real_driver.rs`；`app/ui/powers.rs`（删 `V0_POWERS` 12 项旧表） | 8 个 V0 神力从“加湿”变为真实效果；V0-P08 可验收 | M（跨 3 crate，已有 `PowerRuntime` 可直接调 `step_command_phase`） |
| 2 | P0-2 | **火/陨石生命周期**：燃格 8 tick 后 30% 变焦土（state=2）；只点燃 `veg>0||tree>0`；`burning` 集合替代全图扫描；上限 4096 燃格；`fire` cd 0→20 / strength 600→450 / max_radius 38→24 | `sim/powers/runtime.rs:616-681`；`sim/powers/handlers.rs:449-530,583-669`；`content/powers.ron` fire/meteor | 火不再无限扩散/永久燃烧；`spread_fire` 去 O(W·H)；火成为可控灾变 | S–M（约 120 行 + 测试） |
| 3 | P1-6 + P1-2 + P1-3 + P1-5 | **神力经济与参数收敛**：给 V0 8 + 高频神力设 cd/faith；`rain` cd 8→40、+12→+7、max_r→48；`quake` base/max r=96/120、params.radius 48..120 默认 80（hazards 同步）；`hurricane`/`volcano`/`cancel_hazard` 参数钳到 ≤max_radius；`lightning_storm` count 5→8 + 每 4 tick 一道 + 落点 25% 伤 | `content/powers.ron`（52 条中 20+ 条）；`sim/powers/handlers.rs:326-447,528-545`；`content/hazards.ron:quake.radius` | 消除“雨永远压火”“fire 无成本”；预览=实际=校验 | M |
| 4 | P1-1 | **8 内置 fauna 对齐 content**：`from_content_species` 扩为全字段映射并作为 bootstrap 必经；`default_fauna_species` 的 `rabbit/bird` 改 content id、栖息由 content `habitat` 生成、hp/speed/lifespan/mature/prey/diet 按 §2.7 表 | `sim/fauna/species.rs:470-505`；`sim/session/bootstrap.rs:412-520` | V0 物种与 101 图鉴同源；狼/龙会吃羊/野猪/人 | M |
| 5 | P1-9 | **爆炸繁殖种收口**（改后 r×100）：locust 11.45→2.20（litter 8-10、gest 60、mature 40、cap 400、per_cell 0.03）；bee→2.56（litter 4-8、gest 40、mature 30、cap 300）；anchovy→2.56（litter 8-12、gest 50、mature 40、cap 600）；shrimp→2.29（litter 5-9、gest 45、mature 40、cap 400）；fish→1.77（litter 4-10、gest 70、cap 800）；glowmoth→1.93（litter 2-5、gest 45、cap 60）；crab→2.39；spider→1.99 | batch2 `06_bee.ron / 07_locust.ron / 09_anchovy.ron / 12_spider.ron / 60_glowmoth.ron`；batch1 `16_fish.ron / 20_shrimp.ron / 21_crab.ron` | 消除 6–10 tick 倍增；单次虫害/鱼汛不再打满实体上限 | S（纯数据） |
| 6 | P1-10 + P1-11 | **普通层 Boss 体量收敛**：whale 2600→1500；megalodon 2400→1500、bite 6d10+30→4d10+24、ram 4d10+20→3d10+16；giant_ape 1400→900、slam→`Dice(4,10,20)`；mammoth 1300→900；cave_worm/sandworm 1100→650；tiger pounce `Dice(3,10,14)`→`Dice(2,10,10)`、cd 20→24（或 bite cd 16→20） | batch2 `31_mammoth.ron / 32_whale.ron / 33_cave_worm.ron / 34_giant_ape.ron / 35_megalodon.ron / 59_sandworm.ron / 10_tiger.ron` | 普通层 HP 中位 55 / p90 230 不再被 6 个 1100+ 物种拉爆；tiger 回到 L2 顶层而非越级 | S |
| 7 | P1-15 + P1-17 + P1-16 | **经济/物品单一真源**：`tool` 500→750 + `forge_iron_tool` ingot×2→×1；`mint_coin` coin×4→×5；补 8 个 GoodDef（firewood 50/charcoal 60/leather 120/bark 20/hemp_fiber 15/seed_grain 40/straw 10/ale 180）；econ `BASE_PRICE_Q12` 改由 `GoodDef.base_value` 派生；registry.items 补 28 个建筑/科技/职业 id（或建别名映射） | `content/goods.ron`、`recipes.ron`、`registry.ron`；`sim/econ/goods.rs:80-97` | 配方全部有正/零毛利；图鉴价=市场价；建筑/科技/职业引用闭合 | M |
| 8 | P1-4 + P1-7 + P1-8 | **神力效果与文案对齐**：地形 delta ×3（raise `3+r/4+str/100`；quake 除数 150→50；meteor `(2+str/100)*3`）；bless/curse 接真实数值效果（±10% 产出/士气/恢复/疾病易感）；heal 补饱食/温暖/瘟疫；tooltip 改写为现状（若暂不实现 quake 余震/陨石延迟） | `sim/powers/handlers.rs:238-252,531-552,596-618,1240-1305`；`content/onboarding.ron` | 神力“按下去看得出变化”；文案不再画饼 | M |
| 9 | P1-12 + P1-13 + P1-14 | **物种标签/免疫/生态位一致性**：wraith `immune`→`[Bash,Poison]` + pierce/cut 24；mountain_spirit `immune`→`[Poison,Ice]`；swallow niche→Grazer、skeleton/wraith→Scavenger、5 元素+phoenix→Symbiont；7 个有 `tame` 物种补 `domesticable` tag | batch2 `20_skeleton.ron / 22_ghoul.ron / 23_wraith.ron / 26–30_*_elemental.ron / 42_phoenix.ron / 43_mountain_spirit.ron / 32_whale.ron / 02_hedgehog.ron / 11_owl.ron / 14_griffin.ron / 39_wyvern.ron`；batch1 `05_ibex.ron / 11_wolf.ron / 31_swallow.ron / 34_falcon.ron` | 消除物理无敌种；驯化规则多覆盖 7 种；niche 与 diet 自洽 | S |
| 10 | P1-18 + P1-19 + P2-9 | **群系/天气数值接轨**：`biomes.ron elevation_m` → `elev_dm` 并 ÷10（对齐 `ELEV_MAX_DM=3000`）；`fire_mult_permille` 接进火蔓延/点燃概率（或明确 C1 占位）；`WorldMap::lightning` 实现 `set_fire`；自然灾害自然概率 ×5–10（volcano 20‰、locust 10‰、quake 1/400、hurricane 1/1000） | `content/biomes.ron`；`sim/wx/{params,weather}.rs`；`content/hazards.ron` | 数据驱动群系可落地；雷暴/干旱真正影响火险；30 min 内可见 1–2 次自然事件 | M |

> 若 `content-balance-fix` 只能做数据类改动（不改 Rust），可先落 **#5 #6 #7（数据侧） #9 #1 的 content 部分（powers.ron cd/faith、quake 半径参数）**；#2 #3 #8 #10 需 `sim` 侧代码任务配合（建议与 V0-07/T6 同批）。

---

## 10. 结论评分

**平衡成熟度：6.0 / 10**（分项：物种数值 6.5 · 神力 4.0 · 群系天气灾害 6.0 · 经济物品 4.5 · 生态规则 7.5 · 一致性 7.0）。

- **强项**：① 101 物种 / 142 捕食边 0 环 / 四级营养级，食性、栖息、热适、prey_of 环绕 101 个文件全自洽（0 error / 3 warn）；② 52 神力 × 三源（powers.ron / onboarding / POWER_DEFS）逐字段 0 差异；③ 26 群系阈值规则覆盖无空洞、天气湿度增量与灾害参数设计专业；④ 内容规模性能轻（101 物种关系 24 ms、规则 0.5 µs/query）。
- **短板**：① **“内容 → 运行期”断裂**：V0 实跑 8 神力全部空转、8 内置 fauna 不接 content、96 规则不被求值、goods/recipes 不被 econ 消费——本报告中的“神力强度/生态平衡”在设计态成立，但当前玩家实际体验到的是“加湿一切 + 静态动物”。② **数值收口**：普通层 6 个 1100+ HP 无天敌巨型种、tiger 输出越级、9 个爆炸繁殖种、wraith 物理免疫、2 条配方价值倒挂。③ **资源/经济设计缺失**：神力无成本无冷却，物品词表三套（registry.items / goods.ron / buildings- tech- jobs 的 draft 词表）。
- **判断**：作为“数据底座”可给 7.5/10；作为“现在就能玩且平衡”的内容包给 4.5/10；加权 6.0/10。按 §9 的 #1–#6 修完（约 3–4 个 S–M 任务）可到 8.0/10。

---

## 11. 局限与未做

- **未运行** `cargo test` / `wb_app` / `wb_headless` / 任何真实模拟：① 所有神力“效果强度”为按 `handlers.rs`/`runtime.rs` 源码公式的静态估算（点燃格数 = 圆面积 × 平均强度‰；地形 delta 从未截断限幅前公式取 r30/str600 默认参数）；② 繁殖增长率用简化 `r=ln(avg litter)/(gestation+mature)`，未计密度上限/食物/捕食/季节的实际阻滞；③ DPS 未计护甲/命中后的效果（bleeding/poison 等每秒额外伤害未计入）。
- **未含** `feat/*` 在飞分支的内容（`feat/v0-T7-real-scenario`、`feat/v0-T6a-powerruntime-borrow`、`feat/content-registry-addendum` 等）；只读 `main f67303a`（读时由 `ed70654` 前进一拍；`content/` 未变）。
- **未做** 模拟实测（如用 `wb_headless` 跑 seed 3271 看 101/8 物种与神力实际落地）；未验证 `wb_sim::powers` 单测是否当前全绿（读报告称 1792 passed）；未审计 `lang/` 1398 键的数值文案一致性（如 tooltip 与数值）。
- 规则“可适用性”用 `creature-interaction-lab` 静态口径（`subjects/targets`）；动态 tag（young/pack_mate 等）与运行时事件注入未计入。

---

*报告生成：2026-12-18 · content-balance-review（只读）· 证据脚本与中间 JSON 在 `workspace/tmp_content_balance/`（可复跑，已按 D20 清理）。*
