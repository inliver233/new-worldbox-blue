# 食物网 / 生态一致性摘要（creature-interaction-lab 自动生成）

- 内容包模式：`content`；物种数 N=101；捕食边 142 条（predator→prey）；文件：`E:\新worldbox项目调查\game-worktrees\content-batch2\content`
- 强连通环（A 吃 B 且路径回到 A）：**0** 个；自食：0 个；DAG：是
- 最大营养级（最长路径，基础生产者=1）：**4**（20 章不变量：无环且 ≤6 → 通过）
- 生产者根（无 Prey 的物种）：45 个；无法回溯到生产者根的物种：0 个
- 食物网中完全孤立（无捕食者也无猎物）：18 个（bee, unicorn, treant, fairy, skeleton, wraith, fire_elemental, water_elemental, earth_elemental, ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother）

## 1. 营养级分布

| 营养级 | 物种数 | 物种 |
|---:|---:|---|
| 1 | 45 | deer, hare, sheep, boar, ibex, bison, reindeer, marmot, vole, jerboa, fish, salmon, turtle, shrimp, crab, urchin, clam, blindfish, swallow, goat, hedgehog, squirrel, moose, panda, bee, locust, anchovy, unicorn, treant, fairy, skeleton, wraith, fire_elemental, water_elemental, earth_elemental, ice_elemental, mammoth, giant_ape, phoenix, mountain_spirit, river_god, sea_god, solar_avatar, forest_mother, glowmoth |
| 2 | 29 | wolf, bear, lynx, fennec, shark, eel, octopus, bat, eagle, gull, roc, vulture, person, piranha, tiger, spider, griffin, kitsune, basilisk, air_elemental, whale, cave_worm, imp, hellhound, elf, dwarf, orc, goblin, merfolk |
| 3 | 25 | croc, heron, moray, salamander, falcon, dragon, kraken, cyclops, owl, hydra, zombie, ghoul, vampire, lich, megalodon, blue_dragon, ice_dragon, black_dragon, wyvern, sea_serpent, fiend, balrog, demon_lord, mimic, sandworm |
| 4 | 2 | jiao, leviathan |

## 2. 环 / 自食 / 异常

- 未发现互食环（A→B→A）或自食。营养级为良定义 DAG，满足 20 章「营养级无环」不变量。

## 3. 关键种 / TOP 榜

### 3.1 捕食最多（出度 = 猎物种数）

1. `dragon` — 猎物 6
2. `owl` — 猎物 6
3. `wolf` — 猎物 6
4. `tiger` — 猎物 5
5. `bear` — 猎物 4
6. `eagle` — 猎物 4
7. `hydra` — 猎物 4
8. `ice_dragon` — 猎物 4
9. `leviathan` — 猎物 4
10. `octopus` — 猎物 4

### 3.2 被吃最多（入度 = 捕食者种数）

1. `person` — 天敌 17
2. `sheep` — 天敌 15
3. `fish` — 天敌 14
4. `deer` — 天敌 13
5. `boar` — 天敌 9
6. `hare` — 天敌 9
7. `shrimp` — 天敌 6
8. `goat` — 天敌 4
9. `vole` — 天敌 4
10. `bat` — 天敌 3

### 3.3 连接度最高（degree = 猎物 + 天敌）

1. `person` — degree 21
2. `sheep` — degree 15
3. `fish` — degree 14
4. `deer` — degree 13
5. `boar` — degree 9
6. `hare` — degree 9
7. `wolf` — degree 7
8. `bear` — degree 6
9. `dragon` — degree 6
10. `octopus` — degree 6

### 3.4 瓶颈 / 专性猎物（移除后使某捕食者失去全部猎物）

1. `person` — 是 7 个捕食者的唯一猎物（天敌数 17）
2. `hare` — 是 2 个捕食者的唯一猎物（天敌数 9）
3. `sheep` — 是 1 个捕食者的唯一猎物（天敌数 15）
4. `deer` — 是 1 个捕食者的唯一猎物（天敌数 13）
5. `boar` — 是 1 个捕食者的唯一猎物（天敌数 9）
6. `ibex` — 是 1 个捕食者的唯一猎物（天敌数 3）
7. `swallow` — 是 1 个捕食者的唯一猎物（天敌数 3）
8. `glowmoth` — 是 1 个捕食者的唯一猎物（天敌数 2）
9. `locust` — 是 1 个捕食者的唯一猎物（天敌数 1）

### 3.5 中介中心性（无向食物网，Brandes）

1. `person` — betweenness 1236.99
2. `hare` — betweenness 1001.27
3. `fish` — betweenness 788.76
4. `deer` — betweenness 559.3
5. `owl` — betweenness 481.66
6. `wolf` — betweenness 463.9
7. `mimic` — betweenness 386.36
8. `sheep` — betweenness 381.93

## 4. 每个物种的食物网指标

| 物种 | 营养级 | 猎物数 | 天敌数 | 专性猎物于 | 中介中心性 | 环 | 猎物 | 天敌 |
|---|---:|---:|---:|---:|---:|---|---|---|
| deer | 1 | 0 | 13 | 1 | 559.30 |  | — | basilisk, bear, croc, dragon, elf, hellhound, hydra, orc, person, roc, tiger, wolf, wyvern |
| hare | 1 | 0 | 9 | 2 | 1001.27 |  | — | basilisk, eagle, fennec, goblin, kitsune, lynx, mimic, owl, wolf |
| sheep | 1 | 0 | 15 | 1 | 381.93 |  | — | bear, black_dragon, blue_dragon, cyclops, dragon, griffin, hellhound, hydra, ice_dragon, person, roc, sandworm, vulture, wolf, wyvern |
| boar | 1 | 0 | 9 | 1 | 211.63 |  | — | bear, black_dragon, cyclops, dragon, dwarf, orc, person, tiger, wolf |
| ibex | 1 | 0 | 3 | 1 | 80.01 |  | — | cave_worm, griffin, roc |
| bison | 1 | 0 | 1 | 0 | 0.00 |  | — | tiger |
| reindeer | 1 | 0 | 2 | 0 | 7.26 |  | — | ice_dragon, wolf |
| marmot | 1 | 0 | 2 | 0 | 0.58 |  | — | eagle, lynx |
| vole | 1 | 0 | 4 | 0 | 137.85 |  | — | eagle, lynx, owl, spider |
| jerboa | 1 | 0 | 2 | 0 | 1.73 |  | — | eagle, fennec |
| wolf | 2 | 6 | 1 | 0 | 463.90 |  | boar, deer, hare, moose, reindeer, sheep | dragon |
| bear | 2 | 4 | 2 | 0 | 78.64 |  | boar, deer, salmon, sheep | dragon, ice_dragon |
| lynx | 2 | 3 | 0 | 0 | 89.21 |  | hare, marmot, vole | — |
| fennec | 2 | 2 | 0 | 0 | 34.35 |  | hare, jerboa | — |
| croc | 3 | 3 | 1 | 0 | 122.38 |  | deer, eel, fish | jiao |
| fish | 1 | 0 | 14 | 0 | 788.76 |  | — | blue_dragon, croc, eel, heron, hydra, jiao, kraken, leviathan, merfolk, moray, person, piranha, sea_serpent, shark |
| salmon | 1 | 0 | 2 | 0 | 23.15 |  | — | bear, shark |
| shark | 2 | 3 | 3 | 0 | 98.36 |  | fish, salmon, turtle | kraken, leviathan, megalodon |
| turtle | 1 | 0 | 3 | 0 | 1.00 |  | — | kraken, megalodon, shark |
| shrimp | 1 | 0 | 6 | 0 | 255.24 |  | — | eel, gull, heron, octopus, piranha, whale |
| crab | 1 | 0 | 2 | 0 | 34.09 |  | — | gull, octopus |
| eel | 2 | 2 | 3 | 0 | 89.97 |  | fish, shrimp | croc, heron, jiao |
| heron | 3 | 3 | 0 | 0 | 27.91 |  | eel, fish, shrimp | — |
| urchin | 1 | 0 | 1 | 0 | 0.00 |  | — | octopus |
| clam | 1 | 0 | 2 | 0 | 6.10 |  | — | merfolk, octopus |
| octopus | 2 | 4 | 2 | 0 | 216.52 |  | clam, crab, shrimp, urchin | moray, sea_serpent |
| moray | 3 | 2 | 0 | 0 | 11.88 |  | fish, octopus | — |
| bat | 2 | 1 | 3 | 0 | 269.53 |  | glowmoth | falcon, owl, salamander |
| blindfish | 1 | 0 | 1 | 0 | 0.00 |  | — | salamander |
| salamander | 3 | 2 | 0 | 0 | 79.00 |  | bat, blindfish | — |
| swallow | 1 | 0 | 3 | 1 | 108.49 |  | — | air_elemental, falcon, spider |
| eagle | 2 | 4 | 0 | 0 | 134.09 |  | hare, jerboa, marmot, vole | — |
| gull | 2 | 2 | 1 | 0 | 225.84 |  | crab, shrimp | falcon |
| falcon | 3 | 3 | 0 | 0 | 235.14 |  | bat, gull, swallow | — |
| dragon | 3 | 6 | 0 | 0 | 28.22 |  | bear, boar, deer, person, sheep, wolf | — |
| kraken | 3 | 3 | 0 | 0 | 28.82 |  | fish, shark, turtle | — |
| cyclops | 3 | 3 | 0 | 0 | 2.28 |  | boar, person, sheep | — |
| roc | 2 | 3 | 0 | 0 | 102.13 |  | deer, ibex, sheep | — |
| jiao | 4 | 3 | 0 | 0 | 0.00 |  | croc, eel, fish | — |
| vulture | 2 | 1 | 0 | 0 | 0.00 |  | sheep | — |
| person | 2 | 4 | 17 | 7 | 1236.99 |  | boar, deer, fish, sheep | balrog, black_dragon, blue_dragon, cyclops, demon_lord, dragon, fiend, ghoul, hydra, ice_dragon, lich, mimic, sandworm, sea_serpent, vampire, wyvern, zombie |
| goat | 1 | 0 | 4 | 0 | 56.12 |  | — | basilisk, griffin, sandworm, tiger |
| hedgehog | 1 | 0 | 1 | 0 | 0.00 |  | — | owl |
| squirrel | 1 | 0 | 1 | 0 | 0.00 |  | — | owl |
| moose | 1 | 0 | 1 | 0 | 0.00 |  | — | wolf |
| panda | 1 | 0 | 1 | 0 | 0.00 |  | — | tiger |
| bee | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| locust | 1 | 0 | 1 | 1 | 0.00 |  | — | imp |
| piranha | 2 | 2 | 0 | 0 | 27.91 |  | fish, shrimp | — |
| anchovy | 1 | 0 | 1 | 0 | 0.00 |  | — | whale |
| tiger | 2 | 5 | 0 | 0 | 168.35 |  | bison, boar, deer, goat, panda | — |
| owl | 3 | 6 | 0 | 0 | 481.66 |  | bat, glowmoth, hare, hedgehog, squirrel, vole | — |
| spider | 2 | 2 | 0 | 0 | 71.30 |  | swallow, vole | — |
| unicorn | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| griffin | 2 | 3 | 0 | 0 | 58.76 |  | goat, ibex, sheep | — |
| hydra | 3 | 4 | 0 | 0 | 63.39 |  | deer, fish, person, sheep | — |
| treant | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| fairy | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| kitsune | 2 | 1 | 0 | 0 | 0.00 |  | hare | — |
| basilisk | 2 | 3 | 0 | 0 | 159.86 |  | deer, goat, hare | — |
| skeleton | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| zombie | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| ghoul | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| wraith | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| vampire | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| lich | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| fire_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| water_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| earth_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| air_elemental | 2 | 1 | 0 | 0 | 0.00 |  | swallow | — |
| ice_elemental | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| mammoth | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| whale | 2 | 2 | 2 | 0 | 120.57 |  | anchovy, shrimp | leviathan, megalodon |
| cave_worm | 2 | 1 | 0 | 0 | 0.00 |  | ibex | — |
| giant_ape | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| megalodon | 3 | 3 | 1 | 0 | 19.19 |  | shark, turtle, whale | leviathan |
| blue_dragon | 3 | 3 | 0 | 0 | 28.87 |  | fish, person, sheep | — |
| ice_dragon | 3 | 4 | 0 | 0 | 41.37 |  | bear, person, reindeer, sheep | — |
| black_dragon | 3 | 3 | 0 | 0 | 2.28 |  | boar, person, sheep | — |
| wyvern | 3 | 3 | 0 | 0 | 1.69 |  | deer, person, sheep | — |
| leviathan | 4 | 4 | 0 | 0 | 126.17 |  | fish, megalodon, shark, whale | — |
| sea_serpent | 3 | 3 | 0 | 0 | 185.28 |  | fish, octopus, person | — |
| phoenix | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| mountain_spirit | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| river_god | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| sea_god | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| solar_avatar | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| forest_mother | 1 | 0 | 0 | 0 | 0.00 |  | — | — |
| imp | 2 | 1 | 0 | 0 | 0.00 |  | locust | — |
| hellhound | 2 | 2 | 0 | 0 | 1.69 |  | deer, sheep | — |
| fiend | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| balrog | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| demon_lord | 3 | 1 | 0 | 0 | 0.00 |  | person | — |
| elf | 2 | 1 | 0 | 0 | 0.00 |  | deer | — |
| dwarf | 2 | 1 | 0 | 0 | 0.00 |  | boar | — |
| orc | 2 | 2 | 0 | 0 | 1.75 |  | boar, deer | — |
| goblin | 2 | 1 | 0 | 0 | 0.00 |  | hare | — |
| merfolk | 2 | 2 | 0 | 0 | 38.88 |  | clam, fish | — |
| mimic | 3 | 2 | 0 | 0 | 386.36 |  | hare, person | — |
| sandworm | 3 | 3 | 0 | 0 | 34.00 |  | goat, person, sheep | — |
| glowmoth | 1 | 0 | 2 | 1 | 0.00 |  | — | bat, owl |

## 5. 与关系矩阵的交叉核对

- 关系矩阵：N=101，无序对 5050，非中立 1971（39.0%）；捕食对 142，竞争对 559，共生对 57，寄生对 6，恐惧对 1304，领地 59，驯化 48。
- 食物网边（有向捕食）142 条；关系矩阵 ordered predation 方向数 = 142（应与食物网边数一致，含 tag 简写展开）。
- 推导↔显式冲突 0 条：无
