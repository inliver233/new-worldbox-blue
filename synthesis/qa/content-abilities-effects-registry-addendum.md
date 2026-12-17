# content 侧待合入片段：abilities/effects registry 增补与迁移（content-abilities-effects-fix 交付）

> 对应文档：`synthesis/blueprint/CONTENT_ABILITIES_EFFECTS.md` §8.7（v1.1）。本文件只列**待合入 game 内容包**的增量；本子进程未修改 `game/` 与 `game-worktrees/content-batch2`（由 `content-batch2-fix` 独占）。
> 基线：`content-batch2 @ 4a60c5f`（`registry.ron`：tags 83 / status_effects 39 / events 43 / intents 25 / states 15 / items 54 / weather 13）。合入前请以 content-batch2-fix 的最新 `registry.ron` 为准做差集。

## 1. `registry.status_effects` 增补（53 项 + 2 过渡别名）

现有 39 项（`burning`, `bleeding`, `poisoned`, `plagued`, `panicked`, `feared`, `stunned`, `wet`, `freezing`, `blessed`, `cursed`, `sated`, `berserk`, `quenched`, `smoldering_light`, `parasitized`, `weakened`, `buffeted`, `intimidated`, `terrified_myth`, `travel_worn`, `scalded`, `pack_fervor`, `rot`, `blighted`, `exhausted`, `trampled`, `rally`, `stealthed`, `soothed`, `marked`, `sickened`, `enraged`, `surprised`, `wary`, `agitated`, `calm`, `confused`, `frenzied`）全部在 §3 92 表内。

需新增 53 项（92 − 39）：

```text
last_stand, necrosis, parasites, slowed, fractured, dazed, crippled, suffocating,
blinded, contested, confident, demoralized, awestruck, carrier_plague, fever, nauseated,
coughing, wasting, infected_wound, insomnia, chilled, heatstroke, overheated, electrified,
soot_covered, frostbite, blessed_land, rebirth_flame, regrowing, fertile_ground,
hearth_warmth, guardian_ward, swift_wind, corroded, corrupted, smitten, doomed_mark,
blood_debt, shattered_faith, gravecall, revealed, torpor, fogbound, quagmired, sandblasted,
buried, sunlit, stampede, swarmed, inspired, loyal, mutinous, renowned
```

过渡别名（deprecated，避免 `rules.sample.ron` R-36/R-49 旧写法在加载期报 `E-REF-STATUS`；R2 同步 `rules.sample.ron` 后可删）：

```text
trample   -> 规范 id trampled（被践踏；R-36 的自我施加语义改由 frenzied 承接，对齐 content-batch2 r39_war_beast_charge）
surprise  -> 规范 id surprised（惊愕）
```

## 2. `registry.tags` 增补（34 项；83 + 34 = 117 ≤ 128）

```ron
// 追加到 Registry(tags: [...])
"war_beast", "ambush", "constrictor", "spider", "vector", "rebirth", "corrupted", "beast",
"pack_animal", "engineer", "standard_bearer", "egg", "mimic", "crop", "corpse", "humanoid",
"venom_resist", "nest_guard", "sentinel", "herd_defender", "regenerator", "hibernator",
"summoner", "angel", "qilin", "unicorn", "hostile", "shapeshifter", "fear_immune",
"stun_immune", "construct", "cold_immune", "water_immune", "poison_immune"
```

> 注：`enemy`/`vessel` 不新增 tag——文档已改用 `Enemies(r)` 选择器与 `CanSenseTarget("vessel")`（`registry.targets` 已有 `vessel`/`enemy`）。`tags ≤ 128` 为 `u128` 位集硬上限（`validate_registry`），117 留 11 余量。

## 3. 其他 registry 类别

```ron
// intents（+4）
"stunned", "staggered", "immobilized", "track"

// states（+3）
"hibernate", "burrowed", "disguised"

// events（+17）
"healed", "attack", "cleaned", "freed", "damaged_fire", "dug_out", "swarm_dispersed",
"doom_averted", "left_settlement", "effect_conflict", "would_die", "dig", "forage",
"qilin_blessing", "lich_summon", "track", "migration_call"
```

- `weather`：无需新增（文档/样例统一用 content-batch2 13 天气：`rainstorm`→`thunderstorm`、`storm`→`gale`）。
- `items`：样例/法术/仪式只用既有 `grain`/`wood`/`cloth`/`herb_common`/`bread`/`luxury`/`stone`/`ingot`；待新增（总表已有、content 待落盘）：`potion_heal`、`herb_antidote`、`potion_fever`、`potion_antidote`（以及若保留旧 id 的 `log`）。
- 物种：样例只用既有 `fire_elemental`/`skeleton`/`locust`/`bat`/`lich`/`vampire`/`ice_elemental`/`jiao`/`treant`/`elf`；待新增物种 `mosquito`、`fly`、`flea`（带 `Tag("vector")`）、`slime`（仅 creatures.sample 有）、`steam_cloud`、`fire_burst`（VFX 占位，建议改为事件）；并给既有 `locust`、`bat` 补 `Tag("vector")`（对应验证工具 2 条 warning）。
- `jobs`：待新增 `healer`（总表 L1262 已有；`spell_mend_wounds`/`spell_ward_plague` 依赖）。
- `buildings`：待新增 8 座仪式建筑（总表已有定义）：`sun_altar`、`tide_shrine`、`grove_shrine`、`dragon_shrine`、`stone_ring`、`deep_pit`、`cemetery`、`rift_stone`。

## 4. 新增状态定义片段（供 content 侧 `data/status_effects.ron` / 注册表描述参考）

文档 §3 全表与 `synthesis/blueprint/data/abilities_effects.sample.ron` 已给出 30 条完整定义（含新增 6 条 `enraged`/`frenzied`/`soothed`/`marked`/`trampled`/`surprised`）；其余 62 条按 §3 表 + §2.7 拟议 schema 展开。content 侧若只做 id 登记（本阶段无 `StatusEffectDef` 数据文件），可先按第 1 节补 `status_effects` 列表。

## 5. 并发发现（需合并时处理）

- `content-batch2-fix` 已给 `content/registry.ron` 增加 `auras: [...]` 字段（第 22 行），而 `wb_data` main 的 `Registry` 结构体（`crates/wb_data/src/schema/content.rs`，`deny_unknown_fields`）尚无 `auras` → 当前 live registry 无法被 `wb_data::load::parse_registry` 解析。合并时需：wb_data 侧同步 `Registry`/`RegIdx`/`validate_registry` 增加 `auras`，或 content 侧回退该字段。
- `wb_data` main 尚无 `StatusEffectDef`/`AbilityDef`/`SpellDef`/`DiseaseDef`/`SpreadDef` 类型（文档 §2.7 拟议 R0 v0.4 候选）；在类型落地前，content 侧只需保证 registry 登记完整，样例以 `synthesis/qa/abilities_effects_verify` 校验。
