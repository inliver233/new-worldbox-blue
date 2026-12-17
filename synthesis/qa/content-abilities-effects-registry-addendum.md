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

## 6. 合入结果（`content-registry-addendum`，2026-12-18）

> 游戏仓分支 `feat/content-registry-addendum`（worktree `game-worktrees/content-registry-addendum`，基线 main `46f4fda`）commit **`c5ac439`**；报告 `game/docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md`。**未 push / 未 merge main**；本 docs 仓文件未提交（由 state steward 统一提交）。

### 6.1 已合入（现有 `wb_data::Registry` schema，无新字段 / 无 Rust 改动）

| 类别 | 结果 | 备注 |
|---|---|---|
| `status_effects` | 39 → **94**（+53 §3 表 + 2 过渡别名 `trample`/`surprise`） | 全部 §3 92 表状态 + 2 别名已登记 |
| `tags` | 83 → **117**（+34，含 **`vector`**；≤128 余量 11） | `enemy`/`vessel` 未新增 |
| `intents` | 25 → **29**（+4） | `stunned`/`staggered`/`immobilized`/`track` |
| `states` | 17 → **20**（+3） | `hibernate`/`burrowed`/`disguised` |
| `events` | 43 → **60**（+17） | 与 §8.7 逐项一致 |
| `items` | 55 → **59**（+4） | `potion_heal`/`herb_antidote`/`potion_fever`/`potion_antidote`；`goods.ron` 仍 16（M-07-1） |
| `auras` | 10（无改动） | `Registry.auras` 已在 main 与 `wb_data` 同步（`registry_auras.rs` 4 测试） |
| 物种 | `locust`/`bat` 补 `Tag("vector")` | 消除 `abilities_effects_verify` 2 条 warning 根因 |
| 规则/生物引用 | `r03_pack_hunt_large` +`ApplyEffectTo(Other, "marked", 0.4, 120)`；`r04_ambush_strike` +`ApplyEffectTo(Other, "surprised", 0.8, 60)`；`mammoth.trample` +`ApplyEffect("trampled", 0.8, 20)` | 6 个漂移状态全部已登记且被引用；content 被引用状态 36/36 命中 registry |
| 职业 | `jobs.ron` 12 → **13**：+`healer`（`JobKind Heal`，§5 L1262） | 支撑 `Job("healer")`（`spell_mend_wounds`/`spell_ward_plague`） |
| 建筑 | `buildings.ron` 12 → **20**：+8 仪式建筑（`sun_altar`/`tide_shrine`/`grove_shrine`/`dragon_shrine`/`stone_ring`/`deep_pit`/`cemetery`/`rift_stone`） | 信仰/种族/群系引用既有 id；成本中 `clam_pearl` 用 registry 既有 id |
| 脚本/清单 | `check_content.mjs` 断言更新（buildings 20 / jobs 13 / registry 增补计数）；`manifest.ron` 重生成（138 files / 642,451 B）；`data_world.mjs`/`build_pack.mjs`/`data_creatures.mjs` 同步 | `check_batch2`/`check_ron_balance`/`recompute_prey_of` 无需改 |

### 6.2 加载与门禁（实测）

- `wb_data` 真实加载 `content/`：**errors 0 → 0**；**warnings 44 → 44**（7 `W-UNKNOWN-FILE` + 8 `W-RULE-CONST` + 27 `W-RULE-NO-SUBJECT-TAG` + 2 `W-LINT-HP`；逐类持平、无新增；27 条规则 lint 属语义重排、模板/HP/扩展域为预期或 C1，如实保留）。
- `content_pack` 测试 **4 passed**（新增 `t6_content_registry_addendum_entries_and_vector_tags`；锁定 117/94/60/29/20/59/10、53+2 状态、34 tags、4 intents、3 states、17 events、4 items、10 auras、`locust`/`bat` vector、6 漂移状态、warnings=44）。
- `cargo fmt --all --check` OK；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` OK；`cargo test --workspace --locked` **1317 passed / 0 failed / 9 ignored**（41 组）。
- `check_content.mjs` OK（errors=0, warnings=35）；`check_batch2.mjs` OK（0/0）；`check_ron_balance.mjs` OK（138 files, 642,451 B）；`recompute_prey_of --check` OK（101 species / 142 edges / 0 cycles）。

### 6.3 未合入 / 待办（对应 §3–§5）

1. **待新增物种**：`mosquito`/`fly`/`flea`（带 `Tag("vector")`）、`slime`、`steam_cloud` 未落盘（属新 `CreatureDef` 设计批次，会改 101 计数/lineage/prey_of/manifest）；`fire_burst` 建议改事件（样例已用 `fire_elemental`）。
2. **`Event("cough")`**：`abilities_effects.sample.ron` `plague_air` 触发引用，仅存在于 `wb_data` 原型 registry，不在 §8.7 的 17 事件清单；建议下轮 addendum 补登记或 R2 统一样例事件。
3. **`log` 旧 id**：未保留（本包用 `wood`；`log` 仅扩展域 jobs/buildings 文本，C1 对齐）。
4. **扩展域悬挂引用**：`healer.buildings`（`infirmary`/`temple`）、8 建筑 `tech`（`organized_shrine`/`oral_tradition`）与成本物品（`obsidian`/`marble`/`volcanic_glass`/`crystal`）同 D-12，待 C1 全量表。
5. **R0 v0.4**：`StatusEffectDef`/`AbilityDef`/`SpellDef`/`DiseaseDef`/`SpreadDef` 五类类型 + `remove_events`/`trigger_events`/`SpreadTrigger` 仍为候选；落地后 `abilities_effects.sample.ron`（61 条）进入真实 `wb_data` 加载（AE-T01），并新增 `data/status_effects.ron` 等。其余 58 个仅登记状态（56 表内 + 2 别名）待规则/能力数据引用。
6. **验证工具**：`synthesis/qa/abilities_effects_verify` 仍以 content-batch2 `4a60c5f` 快照为基线（确定性，本次未改）；其 2 条 `Vector` warning 的根因已由本分支 `locust`/`bat` 的 `vector` 标签消除，合入 main 后如更新快照/切 live content 可复跑为 0 warning。

