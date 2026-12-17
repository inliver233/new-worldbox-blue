# empire 百科结构化表（抓取自 https://www.widelands.org/encyclopedia/empire/ ，原始页 page-74/75/76）

## 建筑（52）

| 建筑 | 内部名 | 分组 | 类型 | 建造成本 | 产出 | 存储 | 说明 |
|---|---|---|---|---|---|---|---|
| Headquarters | `empire_headquarters` | Headquarters | warehouse |  |  |  | Accommodation for your people. Also stores your wares and tools. |
| Headquarters Shipwreck | `empire_headquarters_shipwreck` | Headquarters | warehouse |  |  |  | Although this ship ran aground, it still serves as accommodation for your people. It also stores your wares and tools. |
| Blockhouse | `empire_blockhouse` | Small Buildings | military | 1 log, 2 planks |  |  | Garrisons soldiers to expand your territory. Can be enhanced to: Sentry |
| Fisher’s House | `empire_fishers_house` | Small Buildings | production | 1 granite, 1 log, 1 planks | fish |  | Fishes on the coast near the fisher’s house. |
| Forester’s House | `empire_foresters_house` | Small Buildings | production | 1 granite, 1 log, 1 planks |  |  | Plants trees in the surrounding area. |
| Hunter’s House | `empire_hunters_house` | Small Buildings | production | 1 granite, 1 log, 1 planks | meat |  | Hunts animals to produce meat. |
| Lumberjack’s House | `empire_lumberjacks_house` | Small Buildings | production | 2 log, 1 planks | log |  | Fells trees in the surrounding area and processes them into logs. |
| Quarry | `empire_quarry` | Small Buildings | production | 2 log, 1 planks | granite, marble |  | Cuts blocks of granite and marble out of rocks in the vicinity. |
| Scout’s House | `empire_scouts_house` | Small Buildings | production | 1 granite, 2 log |  | 2 ration | Explores unknown territory. |
| Well | `empire_well` | Small Buildings | production | 1 granite, 2 log, 1 marble | water |  | Draws water out of the deep. |
| Sentry | `empire_sentry` | Small Enhanced Buildings | military | 1 granite, 1 log, 1 planks |  |  | Garrisons soldiers to expand your territory. Can be enhanced from: Blockhouse |
| Armor Smithy | `empire_armorsmithy` | Medium Buildings | production | 2 granite, 2 log, 2 marble, 3 marble_column | armor, armor_chain, armor_gilded, armor_helmet | 8 cloth, 8 coal, 8 gold, 8 iron | Forges armor and helmets that are used for training soldiers’ health in the training camp. |
| Bakery | `empire_bakery` | Medium Buildings | production | 3 granite, 2 log, 2 planks | empire_bread | 6 flour, 6 water | Bakes bread for soldiers and miners alike. |
| Barracks | `empire_barracks` | Medium Buildings | production | 1 cloth, 3 granite, 1 log, 2 marble, 2 marble_column, 2 planks | empire_soldier | 8 armor_helmet, 8 spear_wooden | Equips recruits and trains them as soldiers. |
| Brewery | `empire_brewery` | Medium Buildings | production | 2 granite, 1 log, 2 planks | beer | 7 water, 7 wheat | Produces beer to keep the miners strong and happy. |
| Charcoal Kiln | `empire_charcoal_kiln` | Medium Buildings | production | 2 granite, 2 log, 2 marble | coal | 8 log | Burns logs into charcoal. |
| Ferry Yard | `empire_ferry_yard` | Medium Buildings | production | 2 cloth, 3 granite, 3 log, 2 planks |  | 3 cloth, 6 log | Builds ferries. |
| Mill | `empire_mill` | Medium Buildings | production | 3 granite, 3 log, 1 marble | flour | 6 wheat | Grinds wheat to produce flour. |
| Outpost | `empire_outpost` | Medium Buildings | military | 1 granite, 1 log, 1 marble, 1 planks |  |  | Garrisons soldiers to expand your territory. Can be enhanced to: Barrier |
| Sawmill | `empire_sawmill` | Medium Buildings | production | 1 granite, 2 log, 1 planks | planks | 8 log | Saws logs to produce planks. |
| Shipyard | `empire_shipyard` | Medium Buildings | production | 2 cloth, 3 granite, 3 log, 2 planks |  | 4 cloth, 2 log, 10 planks | Constructs ships that are used for overseas colonization and for trading between ports. |
| Smelting Works | `empire_smelting_works` | Medium Buildings | production | 4 granite, 1 log, 2 marble | gold, iron | 8 coal, 8 gold_ore, 8 iron_ore | Smelts iron ore into iron and gold ore into gold. |
| Stonemason’s House | `empire_stonemasons_house` | Medium Buildings | production | 1 granite, 1 log, 3 marble, 1 planks | marble_column | 6 marble | Carves marble columns out of marble. |
| Tavern | `empire_tavern` | Medium Buildings | production | 2 granite, 1 marble, 2 planks | ration | 5 empire_bread, 5 fish, 5 meat | Prepares rations to feed the scouts and miners. Can be enhanced to: Inn |
| Toolsmithy | `empire_toolsmithy` | Medium Buildings | production | 2 granite, 1 log, 2 marble, 1 marble_column | basket, bread_paddle, felling_ax, fire_tongs, fishing_rod, hammer, hunting_spear, kitchen_tools, pick, saw, scythe, shovel | 8 iron, 8 log | Forges all the tools that your workers need. |
| Tower | `empire_tower` | Medium Buildings | military | 4 granite, 2 log, 2 marble_column, 3 planks |  |  | Garrisons soldiers to expand your territory. |
| Vineyard | `empire_vineyard` | Medium Buildings | production | 1 granite, 2 marble, 2 marble_column, 2 planks | grape |  | Plants grapevines and harvests grapes. |
| Warehouse | `empire_warehouse` | Medium Buildings | warehouse | 2 granite, 2 log, 3 marble, 2 marble_column, 2 planks |  |  | Your workers and soldiers will find shelter here. Also stores your wares and tools. |
| Weapon Smithy | `empire_weaponsmithy` | Medium Buildings | production | 2 granite, 2 log, 2 marble, 3 marble_column | spear, spear_advanced, spear_heavy, spear_war, spear_wooden | 8 coal, 8 gold, 8 iron, 8 planks | Forges spears to equip the soldiers and to train their attack in the training camp. |
| Weaving Mill | `empire_weaving_mill` | Medium Buildings | production | 3 granite, 3 log, 1 marble | cloth | 6 wool | Weaves cloth out of wool. |
| Winery | `empire_winery` | Medium Buildings | production | 1 granite, 2 marble, 1 marble_column, 1 planks | wine | 8 grape | Produces wine. |
| Barrier | `empire_barrier` | Medium Enhanced Buildings | military | 2 granite, 2 log, 1 marble, 2 planks |  |  | Garrisons soldiers to expand your territory. Can be enhanced from: Outpost |
| Inn | `empire_inn` | Medium Enhanced Buildings | production |  | meal, ration | 6 empire_bread, 6 fish, 6 meat | Prepares rations for scouts and rations and meals to feed the miners in all mines. Can be enhanced from: Tavern |
| Arena | `empire_arena` | Big Buildings | training | 4 granite, 2 log, 5 marble, 2 marble_column, 5 planks | empire_soldier | 10 empire_bread, 6 fish, 6 meat | Trains soldiers in ‘Evade’. ‘Evade’ increases the soldier’s chance not to be hit by the enemy and so to remain totally unaffected. Can be enhanced to: Colosseum |
| Donkey Farm | `empire_donkeyfarm` | Big Buildings | production | 2 granite, 2 log, 1 planks | empire_donkey | 8 water, 8 wheat | Breeds cute and helpful donkeys for adding them to the transportation system. |
| Farm | `empire_farm` | Big Buildings | production | 2 granite, 2 marble, 2 marble_column, 2 planks | wheat |  | Sows and harvests wheat. |
| Fortress | `empire_fortress` | Big Buildings | military | 8 granite, 2 log, 2 marble, 2 marble_column, 5 planks |  |  | Garrisons soldiers to expand your territory. Can be enhanced to: Castle |
| Market | `empire_market` | Big Buildings | m | 2 cloth, 2 granite, 3 log, 3 marble, 1 marble_column, 2 planks |  |  | A market enables trading with other tribes. |
| Piggery | `empire_piggery` | Big Buildings | production | 2 granite, 2 log, 2 marble_column | meat | 7 water, 7 wheat | Breeds pigs for their meat. |
| Sheep Farm | `empire_sheepfarm` | Big Buildings | production | 2 granite, 2 log, 2 planks | wool | 7 water, 7 wheat | Keeps sheep for their wool. |
| Training Camp | `empire_trainingcamp` | Big Buildings | training | 2 cloth, 4 gold, 5 granite, 2 log, 5 marble, 3 marble_column, 4 planks | empire_soldier | 2 armor, 2 armor_chain, 2 armor_gilded, 2 armor_helmet, 10 empire_bread, 6 fish, 6 meat, 2 spear, 2 spear_advanced, 2 spear_heavy, 2 spear_war | Trains soldiers in ‘Attack’ and in ‘Health’. Equips the soldiers with all necessary weapons and armor parts. |
| Castle | `empire_castle` | Big Enhanced Buildings | military |  |  |  | Garrisons soldiers to expand your territory. Can be enhanced from: Fortress |
| Colosseum | `empire_colosseum` | Big Enhanced Buildings | training |  | empire_soldier | 8 empire_bread, 8 fish, 8 meat | Trains soldiers in ‘Evade’. ‘Evade’ increases the soldier’s chance not to be hit by the enemy and so to remain totally unaffected. Can be enhanced from: Arena |
| Coal Mine | `empire_coalmine` | Mines | production | 4 log, 2 planks | coal | 6 beer, 6 ration | Digs coal out of the ground in mountain terrain. Can be enhanced to: Deep Coal Mine |
| Gold Mine | `empire_goldmine` | Mines | production | 4 log, 2 planks | gold_ore | 6 ration, 6 wine | Digs gold ore out of the ground in mountain terrain. Can be enhanced to: Deep Gold Mine |
| Iron Mine | `empire_ironmine` | Mines | production | 4 log, 2 planks | iron_ore | 6 beer, 6 ration | Digs iron ore out of the ground in mountain terrain. Can be enhanced to: Deep Iron Mine |
| Marble Mine | `empire_marblemine` | Mines | production | 4 log, 2 planks | granite, marble | 6 ration, 6 wine | Carves marble and granite out of the rock in mountain terrain. Can be enhanced to: Deep Marble Mine |
| Deep Coal Mine | `empire_coalmine_deep` | Enhanced Mines | production |  | coal | 6 beer, 6 meal | Digs coal out of the ground in mountain terrain. Can be enhanced from: Coal Mine |
| Deep Gold Mine | `empire_goldmine_deep` | Enhanced Mines | production |  | gold_ore | 6 meal, 6 wine | Digs gold ore out of the ground in mountain terrain. Can be enhanced from: Gold Mine |
| Deep Iron Mine | `empire_ironmine_deep` | Enhanced Mines | production |  | iron_ore | 6 beer, 6 meal | Digs iron ore out of the ground in mountain terrain. Can be enhanced from: Iron Mine |
| Deep Marble Mine | `empire_marblemine_deep` | Enhanced Mines | production |  | granite, marble | 6 meal, 6 wine | Carves marble and granite out of the rock in mountain terrain. Can be enhanced from: Marble Mine |
| Port | `empire_port` | Ports | warehouse | 3 cloth, 2 gold, 4 granite, 3 log, 2 marble, 1 marble_column, 4 planks |  |  | Serves as a base for overseas colonization and trade. Also stores your soldiers, wares and tools. |

## 货物（44）

| 货物 | 内部名 | 生产建筑 | 生产工人 | 说明 |
|---|---|---|---|---|
| Advanced Spear | `spear_advanced` | Weapon Smithy | Weaponsmith | This is an advanced spear with a steel tip. It is produced in a weapon smithy and used in a training camp – together with food – to train soldiers from attack level 1 to level 2. |
| Armor | `armor` | Armor Smithy | Armorsmith | Basic armor for Empire soldiers. It is produced in the armor smithy and used in the training camp – together with food – to train soldiers from health level 1 to level 2. |
| Basket | `basket` | Toolsmithy | Toolsmith | This basket is needed by the vine farmer for harvesting the grapes. It is produced by the toolsmith. |
| Beer | `beer` | Brewery | Brewer | This beer is produced in a brewery out of wheat and water. It is consumed by miners in coal and iron mines. |
| Bread | `empire_bread` | Bakery | Baker | The bakers of the Empire make really tasty bread out of flour and water. It is used in taverns and inns to prepare rations and meals. Bread is also consumed at the training sites (arena, colosseum, training camp). |
| Bread Paddle | `bread_paddle` | Toolsmithy | Toolsmith | The bread paddle is the tool of the baker, each baker needs one. Bread paddles are produced by the toolsmith. |
| Chain Armor | `armor_chain` | Armor Smithy | Armorsmith | The chain armor is a medium armor for Empire soldiers. It is produced in an armor smithy and used in a training camp – together with food – to train soldiers from health level 2 to level 3. |
| Cloth | `cloth` | Weaving Mill | Weaver | Cloth is needed to build several buildings. It is also consumed in the armor smithy. |
| Coal | `coal` | Charcoal Kiln, Coal Mine, Deep Coal Mine | Charcoal Burner, Miner, Miner, Master Miner | Coal is mined in coal mines or produced out of logs by a charcoal kiln. The fires of the Empire smelting works, armor smithies and weapon smithies are usually fed with coal. |
| Felling Ax | `felling_ax` | Toolsmithy | Toolsmith | The felling ax is the tool to chop down trees. Felling axes are used by lumberjacks and produced by the toolsmithy. |
| Fire Tongs | `fire_tongs` | Toolsmithy | Toolsmith | Fire tongs are the tools for smelting ores. They are used in the smelting works and produced by the toolsmith. |
| Fish | `fish` | Fisher’s House | Fisher | Besides bread and meat, fish is also a foodstuff for the Empire. Fish are used in taverns, inns and training sites (arena, colosseum, training camp). |
| Fishing Rod | `fishing_rod` | Toolsmithy | Toolsmith | Fishing rods are needed by fishers to catch fish. They are produced by the toolsmith. |
| Flour | `flour` | Mill | Miller | Flour is produced by the mill out of wheat and is needed in the bakery to produce the tasty Empire bread. |
| Gilded Armor | `armor_gilded` | Armor Smithy | Armorsmith | The gilded armor is the strongest armor an Empire soldier can have. It is produced in the armor smithy and used in the training camp – together with food – to train soldiers from health level 3 to level 4. |
| Gold | `gold` | Smelting Works | Smelter | Gold is the most valuable of all metals, and it is smelted out of gold ore. It is produced by the smelting works. Armor and weapons are embellished with gold in the armor smithy and the weapon smithy. |
| Gold Ore | `gold_ore` | Gold Mine, Deep Gold Mine | Miner, Miner, Master Miner | Gold ore is mined in a gold mine. Smelted in a smelting works, it turns into gold which is used as a precious building material and to produce weapons and armor. |
| Granite | `granite` | Marble Mine, Deep Marble Mine, Quarry | Miner, Miner, Master Miner, Stonemason | Granite is a basic building material. The Empire produces granite blocks in quarries and marble mines. |
| Grape | `grape` | Vineyard | Vine Farmer | These grapes are the base for a tasty wine. They are harvested in a vineyard and processed in a winery. |
| Hammer | `hammer` | Toolsmithy | Toolsmith | The hammer is an essential tool. Geologists, builders, weaponsmiths, armorsmiths and shipwrights all need a hammer. Make sure you’ve always got some in reserve! They are produced by the toolsmith. |
| Heavy Spear | `spear_heavy` | Weapon Smithy | Weaponsmith | This is a strong spear with a steel-tip and a little blade. It is produced in the weapon smithy and used in the training camp – together with food – train soldiers from attack level 2 to level 3. |
| Helmet | `armor_helmet` | Armor Smithy | Armorsmith | The helmet is the basic defense of a soldier. It is produced in an armor smithy. In combination with a wooden spear, it is the equipment to fit out young soldiers. Helmets are also used in training camps – together with food – to train soldiers from health level 0 to level 1. |
| Hunting Spear | `hunting_spear` | Toolsmithy | Toolsmith | This spear is light enough to be thrown, but heavy enough to kill any animal in one blow. It is only used by hunters. They are produced by the toolsmith. |
| Iron | `iron` | Smelting Works | Smelter | Iron is smelted out of iron ores. It is produced by the smelting works. Weapons, armor and tools are made of iron. |
| Iron Ore | `iron_ore` | Iron Mine, Deep Iron Mine | Miner, Miner, Master Miner | Iron ore is mined in iron mines. It is smelted in a smelting works to retrieve the iron. |
| Kitchen Tools | `kitchen_tools` | Toolsmithy | Toolsmith | Kitchen tools are needed for preparing rations and meals. They are produced in a toolsmithy and used in taverns and inns. |
| Log | `log` | Lumberjack’s House | Lumberjack | Logs are an important basic building material. They are produced by felling trees. Imperial lumberjacks fell the trees; foresters take care of the supply of trees. Logs are also used by the charcoal kiln, the toolsmithy and the sawmill. |
| Marble | `marble` | Marble Mine, Deep Marble Mine, Quarry | Miner, Miner, Master Miner, Stonemason | Marble is the beautiful stone which is cut out of the mountains or produced in a quarry. Marble is used as a building material and gets chiseled into marble columns in the stonemason’s house. |
| Marble Column | `marble_column` | Stonemason’s House | Stonemason | Marble columns represent the high culture of the Empire, so they are needed for nearly every larger building. They are produced out of marble at a stonemason’s house. |
| Meal | `meal` | Inn | Innkeeper | A real meal is made in inns out of bread and fish/meat. It satisfies the needs of miners in deep mines. |
| Meat | `meat` | Hunter’s House, Piggery | Hunter, Pig Breeder | Meat contains a lot of energy, and it is obtained from wild game taken by hunters. Meat can also be obtained as pork from piggeries. It is used in the inns and taverns to prepare lunch for the miners and is consumed at the training sites (arena, colosseum, training camp). |
| Pick | `pick` | Toolsmithy | Toolsmith | Picks are used by stonemasons and miners. They are produced by the toolsmith. |
| Planks | `planks` | Sawmill | Carpenter | Planks are an important building material. They are produced out of logs by the sawmill. They are also used by the weapon smithy. |
| Ration | `ration` | Inn, Tavern | Innkeeper, Innkeeper | A small bite to keep miners strong and working. The scout also consumes rations on his scouting trips. Rations are produced in a tavern out of fish or meat or bread. |
| Saw | `saw` | Toolsmithy | Toolsmith | This saw is needed by the carpenter. It is produced by the toolsmith. |
| Scythe | `scythe` | Toolsmithy | Toolsmith | The scythe is the tool of the farmers. Scythes are produced by the toolsmith. |
| Shovel | `shovel` | Toolsmithy | Toolsmith | Shovels are needed for the proper handling of plants. Therefore the forester and the vine farmer use them. They are produced by the toolsmith. |
| Spear | `spear` | Weapon Smithy | Weaponsmith | This spear has an iron spike. It is produced in a weapon smithy and used in a training camp – together with food – to train soldiers from attack level 0 to attack level 1. |
| War Spear | `spear_war` | Weapon Smithy | Weaponsmith | This is the best and sharpest weapon the Empire weaponsmith creates for the soldiers. It is used in the training camp – together with food – to train soldiers from attack level 3 to level 4. |
| Water | `water` | Well | Carrier | Water is the essence of life! Water is used in the bakery and the brewery. The donkey farm, the sheep farm and the piggery also need to be supplied with water. |
| Wheat | `wheat` | Farm | Farmer | Wheat is essential for survival. Wheat is produced by farms and used by mills and breweries. Donkey farms, sheep farms and piggeries also need to be supplied with wheat. |
| Wine | `wine` | Winery | Vintner | This tasty wine is drunk by the miners working the marble and gold mines. It is produced in a winery. |
| Wooden Spear | `spear_wooden` | Weapon Smithy | Weaponsmith | This wooden spear is the basic weapon in the Empire military system. It is produced in the weapon smithy. In combination with a helmet, it is the equipment to fit out young soldiers. |
| Wool | `wool` | Sheep Farm | Shepherd | Wool is the hair of sheep. Weaving mills use it to make cloth. |

## 工人（34）

| 工人 | 内部名 | 工作地 | 晋升/升级 | 说明 |
|---|---|---|---|---|
| Armorsmith | `empire_armorsmith` | Armor Smithy |  | Produces armor for the soldiers. |
| Baker | `empire_baker` | Bakery |  | Bakes bread for workers. |
| Brewer | `empire_brewer` | Brewery |  | Produces beer. |
| Builder | `empire_builder` |  |  | Works at construction sites to raise new buildings. |
| Carpenter | `empire_carpenter` | Sawmill |  | Works in the sawmill. |
| Carrier | `empire_carrier` | Well |  | Carries items along your roads. |
| Charcoal Burner | `empire_charcoal_burner` | Charcoal Kiln |  | Burns coal. |
| Donkey | `empire_donkey` |  |  | Donkeys help to carry items along busy roads. They are reared in a donkey farm. |
| Donkey Breeder | `empire_donkeybreeder` | Donkey Farm |  | Breeds cute and helpful donkeys for adding them to the transportation system. |
| Farmer | `empire_farmer` | Farm |  | Plants fields. |
| Ferry | `empire_ferry` |  |  | Ships wares across narrow rivers. |
| Fisher | `empire_fisher` | Fisher’s House |  | Catches fish in the sea. |
| Forester | `empire_forester` | Forester’s House |  | Plants trees. |
| Geologist | `empire_geologist` |  |  | Discovers resources for mining. |
| Hunter | `empire_hunter` | Hunter’s House |  | The hunter brings fresh, raw meat to the colonists. |
| Innkeeper | `empire_innkeeper` | Inn, Tavern |  | Produces food for miners. |
| Lumberjack | `empire_lumberjack` | Lumberjack’s House |  | Fells trees. |
| Master Miner | `empire_miner_master` | Deep Coal Mine, Deep Gold Mine, Deep Iron Mine, Deep Marble Mine | Enhanced from: Miner (at experience level 19) | Works deep in the mines to obtain coal, iron, gold or marble. |
| Miller | `empire_miller` | Mill |  | Grinds wheat to produce flour. |
| Miner | `empire_miner` | Coal Mine, Deep Coal Mine, Gold Mine, Deep Gold Mine, Iron Mine, Deep Iron Mine, Marble Mine, Deep Marble Mine | At experience level 19 he will become: Master Miner | Works deep in the mines to obtain coal, iron, gold or marble. |
| Pig Breeder | `empire_pigbreeder` | Piggery |  | Breeds pigs. |
| Recruit | `empire_recruit` |  |  | Eager to become a soldier and defend his tribe! |
| Scout | `empire_scout` | Scout’s House |  | Scouts like Scotty the scout scouting unscouted areas in a scouty fashion. |
| Shepherd | `empire_shepherd` | Sheep Farm |  | Keeping sheep. |
| Shipwright | `empire_shipwright` | Ferry Yard, Shipyard |  | Works at the shipyard and constructs new ships. |
| Smelter | `empire_smelter` | Smelting Works |  | Smelts ores into metal. |
| Soldier | `empire_soldier` |  |  | Defend and Conquer! |
| Stonemason | `empire_stonemason` | Quarry, Stonemason’s House |  | Cuts blocks of granite and marble out of rocks in the vicinity. |
| Toolsmith | `empire_toolsmith` | Toolsmithy |  | Produces tools for the workers. |
| Trainer | `empire_trainer` | Arena, Barracks, Colosseum, Training Camp |  | Trains the soldiers. |
| Vine Farmer | `empire_vinefarmer` | Vineyard |  | Grows grapevines. |
| Vintner | `empire_vintner` | Winery |  | Produces wine. |
| Weaponsmith | `empire_weaponsmith` | Weapon Smithy |  | Produces weapons for the soldiers. |
| Weaver | `empire_weaver` | Weaving Mill |  | Produces cloth for ships and soldiers. |
