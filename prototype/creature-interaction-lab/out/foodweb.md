# 食物网 / 生态一致性摘要（creature-interaction-lab 自动生成）

- 内容包模式：`content`；物种数 N=101；捕食边 131 条（predator→prey）；文件：`E:\新worldbox项目调查\game-worktrees\i6-content\content`, `E:\新worldbox项目调查\game-worktrees\content-batch2\content`
- 强连通环（A 吃 B 且路径回到 A）：**0** 个；自食：0 个；DAG：是
- 最大营养级（最长路径，基础生产者=1）：**4**（20 章不变量：无环且 ≤6 → 通过）
- 生产者根（无 Prey 的物种）：50 个；无法回溯到生产者根的物种：0 个
- 食物网中完全孤立（无捕食者也无猎物）：28 个（vulture, hedgehog, squirrel, moose, panda, bee, locust, unicorn, treant, fairy, skeleton, wraith, fire_elemental, water_elemental, earth_elemental, air_elemental, ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother, imp, merfolk, glowmoth）

## 1. 营养级分布

| 营养级 | 物种数 | 物种 |
|---:|---:|---|
| 1 | 50 | deer, hare, sheep, boar, ibex, bison, reindeer, marmot, vole, jerboa, fish, salmon, turtle, shrimp, crab, urchin, clam, bat, blindfish, swallow, vulture, goat, hedgehog, squirrel, moose, panda, bee, locust, anchovy, unicorn, treant, fairy, skeleton, wraith, fire_elemental, water_elemental, earth_elemental, air_elemental, ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother, imp, merfolk, glowmoth |
| 2 | 26 | wolf, bear, lynx, fennec, shark, eel, octopus, salamander, eagle, gull, roc, person, piranha, tiger, owl, spider, griffin, kitsune, basilisk, whale, cave_worm, hellhound, elf, dwarf, orc, goblin |
| 3 | 23 | croc, heron, moray, falcon, dragon, kraken, cyclops, hydra, zombie, ghoul, vampire, lich, megalodon, blue_dragon, ice_dragon, black_dragon, wyvern, sea_serpent, fiend, balrog, demon_lord, mimic, sandworm |
| 4 | 2 | jiao, leviathan |

## 2. 环 / 自食 / 异常

- 未发现互食环（A→B→A）或自食。营养级为良定义 DAG，满足 20 章「营养级无环」不变量。

## 3. 关键种 / TOP 榜

### 3.1 捕食最多（出度 = 猎物种数）

1. `dragon` — 猎物 6
2. `wolf` — 猎物 5
3. `bear` — 猎物 4
4. `eagle` — 猎物 4
5. `hydra` — 猎物 4
6. `ice_dragon` — 猎物 4
7. `leviathan` — 猎物 4
8. `octopus` — 猎物 4
9. `person` — 猎物 4
10. `tiger` — 猎物 4

### 3.2 被吃最多（入度 = 捕食者种数）

1. `person` — 天敌 17
2. `sheep` — 天敌 14
3. `deer` — 天敌 13
4. `fish` — 天敌 13
5. `boar` — 天敌 9
6. `hare` — 天敌 9
7. `shrimp` — 天敌 6
8. `goat` — 天敌 4
9. `vole` — 天敌 4
10. `bat` — 天敌 3

### 3.3 连接度最高（degree = 猎物 + 天敌）

1. `person` — degree 21
2. `sheep` — degree 14
3. `deer` — degree 13
4. `fish` — degree 13
5. `boar` — degree 9
6. `hare` — degree 9
7. `bear` — degree 6
8. `dragon` — degree 6
9. `octopus` — degree 6
10. `shark` — degree 6

### 3.4 瓶颈 / 专性猎物（移除后使某捕食者失去全部猎物）

1. `person` — 是 7 个捕食者的唯一猎物（天敌数 17）
2. `hare` — 是 2 个捕食者的唯一猎物（天敌数 9）
3. `deer` — 是 1 个捕食者的唯一猎物（天敌数 13）
4. `boar` — 是 1 个捕食者的唯一猎物（天敌数 9）
5. `ibex` — 是 1 个捕食者的唯一猎物（天敌数 3）

### 3.5 中介中心性（无向食物网，Brandes）

1. `person` — betweenness 1086.02
2. `hare` — betweenness 744.01
3. `fish` — betweenness 629.1
4. `deer` — betweenness 454.33
5. `mimic` — betweenness 309.88
6. `wolf` — betweenness 287.65
7. `sheep` — betweenness 265.2
8. `owl` — betweenness 234.14

## 4. 每个物种的食物网指标

| 物种 | 营养级 | 猎物数 | 天敌数 | 专性猎物于 | 中介中心性 | 环 | 猎物 | 天敌 |
|---|---:|---:|---:|---:|---:|---|---|---|
| deer | 1 | 0 | 13 | 1 | 454.33 |  | — | basilisk, bear, croc, dragon, elf, hellhound, hydra, orc, person, roc, tiger, wolf, wyvern |
| hare | 1 | 0 | 9 | 2 | 744.01 |  | — | basilisk, eagle, fennec, goblin, kitsune, lynx, mimic, owl, wolf |
| sheep | 1 | 0 | 14 | 0 | 265.20 |  | — | bear, black_dragon, blue_dragon, cyclops, dragon, griffin, hellhound, hydra, ice_dragon, person, roc, sandworm, wolf, wyvern |
| boar | 1 | 0 | 9 | 1 | 165.07 |  | — | bear, black_dragon, cyclops, dragon, dwarf, orc, person, tiger, wolf |
| ibex | 1 | 0 | 3 | 1 | 72.01 |  | — | cave_worm, griffin, roc |
| bison | 1 | 0 | 1 | 0 | 0.00 |  | — | tiger |
| reindeer | 1 | 0 | 2 | 0 | 5.53 |  | — | ice_dragon, wolf |
| marmot | 1 | 0 | 2 | 0 | 0.58 |  | — | eagle, lynx |
| vole | 1 | 0 | 4 | 0 | 92.22 |  | — | eagle, lynx, owl, spider |
| jerboa | 1 | 0 | 2 | 0 | 1.53 |  | — | eagle, fennec |
| wolf | 2 | 5 | 1 | 0 | 287.65 |  | boar, deer, hare, reindeer, sheep | dragon |
| bear | 2 | 4 | 2 | 0 | 68.73 |  | boar, deer, salmon, sheep | dragon, ice_dragon |
| lynx | 2 | 3 | 0 | 0 | 73.68 |  | hare, marmot, vole | — |
| fennec | 2 | 2 | 0 | 0 | 31.35 |  | hare, jerboa | — |
| croc | 3 | 3 | 1 | 0 | 101.41 |  | deer, eel, fish | jiao |
| fish | 1 | 0 | 13 | 0 | 629.10 |  | — | blue_dragon, croc, eel, heron, hydra, jiao, kraken, leviathan, moray, person, piranha, sea_serpent, shark |
| salmon | 1 | 0 | 2 | 0 | 20.98 |  | — | bear, shark |
| shark | 2 | 3 | 3 | 0 | 89.22 |  | fish, salmon, turtle | kraken, leviathan, megalodon |
| turtle | 1 | 0 | 3 | 0 | 1.00 |  | — | kraken, megalodon, shark |
| shrimp | 1 | 0 | 6 | 0 | 207.87 |  | — | eel, gull, heron, octopus, piranha, whale |
| crab | 1 | 0 | 2 | 0 | 25.41 |  | — | gull, octopus |
| eel | 2 | 2 | 3 | 0 | 77.72 |  | fish, shrimp | croc, heron, jiao |
| heron | 3 | 3 | 0 | 0 | 22.75 |  | eel, fish, shrimp | — |
| urchin | 1 | 0 | 1 | 0 | 0.00 |  | — | octopus |
| clam | 1 | 0 | 1 | 0 | 0.00 |  | — | octopus |
| octopus | 2 | 4 | 2 | 0 | 228.02 |  | clam, crab, shrimp, urchin | moray, sea_serpent |
| moray | 3 | 2 | 0 | 0 | 15.95 |  | fish, octopus | — |
| bat | 1 | 0 | 3 | 0 | 203.38 |  | — | falcon, owl, salamander |
| blindfish | 1 | 0 | 1 | 0 | 0.00 |  | — | salamander |
| salamander | 2 | 2 | 0 | 0 | 71.00 |  | bat, blindfish | — |
| swallow | 1 | 0 | 2 | 0 | 28.95 |  | — | falcon, spider |
| eagle | 2 | 4 | 0 | 0 | 113.36 |  | hare, jerboa, marmot, vole | — |
| gull | 2 | 2 | 1 | 0 | 162.54 |  | crab, shrimp | falcon |
| falcon | 3 | 3 | 0 | 0 | 152.03 |  | bat, gull, swallow | — |
| dragon | 3 | 6 | 0 | 0 | 20.13 |  | bear, boar, deer, person, sheep, wolf | — |
| kraken | 3 | 3 | 0 | 0 | 25.66 |  | fish, shark, turtle | — |
| cyclops | 3 | 3 | 0 | 0 | 1.63 |  | boar, person, sheep | — |
| roc | 2 | 3 | 0 | 0 | 91.88 |  | deer, ibex, sheep | — |
| jiao | 4 | 3 | 0 | 0 | 0.00 |  | croc, eel, fish | — |
| vulture | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| person | 2 | 4 | 17 | 7 | 1086.02 |  | boar, deer, fish, sheep | balrog, black_dragon, blue_dragon, cyclops, demon_lord, dragon, fiend, ghoul, hydra, ice_dragon, lich, mimic, sandworm, sea_serpent, vampire, wyvern, zombie |
| goat | 1 | 0 | 4 | 0 | 40.23 |  | — | basilisk, griffin, sandworm, tiger |
| hedgehog | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| squirrel | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| moose | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| panda | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| bee | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| locust | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| piranha | 2 | 2 | 0 | 0 | 22.75 |  | fish, shrimp | — |
| anchovy | 1 | 0 | 1 | 0 | 0.00 |  | — | whale |
| tiger | 2 | 4 | 0 | 0 | 82.02 |  | bison, boar, deer, goat | — |
| owl | 2 | 3 | 0 | 0 | 234.14 |  | bat, hare, vole | — |
| spider | 2 | 2 | 0 | 0 | 36.63 |  | swallow, vole | — |
| unicorn | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| griffin | 2 | 3 | 0 | 0 | 51.26 |  | goat, ibex, sheep | — |
| hydra | 3 | 4 | 0 | 0 | 44.25 |  | deer, fish, person, sheep | — |
| treant | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| fairy | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| kitsune | 2 | 1 | 0 | 0 | 0.00 |  | hare | — |
| basilisk | 2 | 3 | 0 | 0 | 121.54 |  | deer, goat, hare | — |
| skeleton | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| zombie | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| ghoul | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| wraith | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| vampire | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| lich | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| fire_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| water_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| earth_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| air_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| ice_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| mammoth | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| whale | 2 | 2 | 2 | 0 | 107.47 |  | anchovy, shrimp | leviathan, megalodon |
| cave_worm | 2 | 1 | 0 | 0 | 0.00 |  | ibex | — |
| giant_ape | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| megalodon | 3 | 3 | 1 | 0 | 17.66 |  | shark, turtle, whale | leviathan |
| blue_dragon | 3 | 3 | 0 | 0 | 19.11 |  | fish, person, sheep | — |
| ice_dragon | 3 | 4 | 0 | 0 | 39.84 |  | bear, person, reindeer, sheep | — |
| black_dragon | 3 | 3 | 0 | 0 | 1.63 |  | boar, person, sheep | — |
| wyvern | 3 | 3 | 0 | 0 | 0.94 |  | deer, person, sheep | — |
| leviathan | 4 | 4 | 0 | 0 | 115.66 |  | fish, megalodon, shark, whale | — |
| sea_serpent | 3 | 3 | 0 | 0 | 199.44 |  | fish, octopus, person | — |
| phoenix | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| mountain_spirit | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| river_god | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| sea_god | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| solar_avatar | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| forest_mother | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| imp | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| hellhound | 2 | 2 | 0 | 0 | 0.94 |  | deer, sheep | — |
| fiend | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| balrog | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| demon_lord | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| elf | 2 | 1 | 0 | 0 | 0.00 |  | deer | — |
| dwarf | 2 | 1 | 0 | 0 | 0.00 |  | boar | — |
| orc | 2 | 2 | 0 | 0 | 1.75 |  | boar, deer | — |
| goblin | 2 | 1 | 0 | 0 | 0.00 |  | hare | — |
| merfolk | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| mimic | 3 | 2 | 0 | 0 | 309.88 |  | hare, person | — |
| sandworm | 3 | 3 | 0 | 0 | 31.99 |  | goat, person, sheep | — |
| glowmoth | 1 | 0 | 0 | 0 | 0.00 |  | — | — |

## 5. 与关系矩阵的交叉核对

- 关系矩阵：N=101，无序对 5050，非中立 2304（45.6%）；捕食对 131，竞争对 538，共生对 30，寄生对 0，恐惧对 1691，领地 59，驯化 48。
- 食物网边（有向捕食）131 条；关系矩阵 ordered predation 方向数 = 131（应与食物网边数一致，含 tag 简写展开）。
- 推导↔显式冲突 138 条：diet_without_prey_of=59，leader_field_vs_tag=58，prey_and_predator_tag=5，predator_no_prey=10，prey_tag_no_predator=4，large_prey_unused=2
