# barbarians 百科结构化表（抓取自 https://www.widelands.org/encyclopedia/barbarians/ ，原始页 page-71/72/73）

## 建筑（51）

| 建筑 | 内部名 | 分组 | 类型 | 建造成本 | 产出 | 存储 | 说明 |
|---|---|---|---|---|---|---|---|
| Headquarters | `barbarians_headquarters` | Headquarters | warehouse |  |  |  | Accommodation for your people. Also stores your wares and tools. |
| Headquarters | `barbarians_headquarters_interim` | Headquarters | warehouse |  |  |  | Accommodation for your people. Also stores your wares and tools. |
| Fisher’s Hut | `barbarians_fishers_hut` | Small Buildings | production | 4 log | fish |  | Fishes on the coast near the fisher’s hut. |
| Gamekeeper’s Hut | `barbarians_gamekeepers_hut` | Small Buildings | production | 1 granite, 4 log |  |  | Releases animals into the wild to steady the meat production. |
| Hunter’s Hut | `barbarians_hunters_hut` | Small Buildings | production | 1 granite, 4 log | meat |  | Hunts animals to produce meat. |
| Lumberjack’s Hut | `barbarians_lumberjacks_hut` | Small Buildings | production | 3 log | log |  | Fells trees in the surrounding area and processes them into logs. |
| Quarry | `barbarians_quarry` | Small Buildings | production | 4 log | granite |  | Cuts raw pieces of granite out of rocks in the vicinity. |
| Ranger’s Hut | `barbarians_rangers_hut` | Small Buildings | production | 4 log |  |  | Plants trees in the surrounding area. |
| Scout’s Hut | `barbarians_scouts_hut` | Small Buildings | production | 1 granite, 2 log |  | 2 ration | Explores unknown territory. |
| Sentry | `barbarians_sentry` | Small Buildings | military | 2 blackwood |  |  | Garrisons soldiers to expand your territory. |
| Well | `barbarians_well` | Small Buildings | production | 4 log | water |  | Draws water out of the deep. |
| Bakery | `barbarians_bakery` | Medium Buildings | production | 2 blackwood, 2 granite, 2 log, 2 reed | barbarians_bread | 6 water, 6 wheat | Bakes pitta bread for soldiers and miners alike. |
| Barracks | `barbarians_barracks` | Medium Buildings | production | 2 granite, 4 grout, 4 log, 1 reed | barbarians_soldier | 8 ax | Equips recruits and trains them as soldiers. |
| Barrier | `barbarians_barrier` | Medium Buildings | military | 5 blackwood, 2 grout |  |  | Garrisons soldiers to expand your territory. |
| Charcoal Kiln | `barbarians_charcoal_kiln` | Medium Buildings | production | 2 grout, 3 log, 2 reed | coal | 8 log | Burns logs into charcoal. |
| Ferry Yard | `barbarians_ferry_yard` | Medium Buildings | production | 2 blackwood, 2 cloth, 3 granite, 3 log |  | 3 cloth, 6 log | Builds ferries. |
| Lime Kiln | `barbarians_lime_kiln` | Medium Buildings | production | 1 blackwood, 2 granite, 4 log | grout | 3 coal, 6 granite, 6 water | Processes granite to make ‘grout’, a substance that solidifies and so reinforces masonry. |
| Metal Workshop | `barbarians_metal_workshop` | Medium Buildings | production | 1 blackwood, 2 granite, 1 grout, 1 log, 1 reed | bread_paddle, felling_ax, fire_tongs, fishing_rod, hammer, hunting_spear, kitchen_tools, pick, scythe, shovel | 8 iron, 8 log | Forges all the tools that your workers need. Can be enhanced to: Ax Workshop |
| Micro Brewery | `barbarians_micro_brewery` | Medium Buildings | production | 2 blackwood, 3 granite, 3 log, 2 reed | beer | 8 water, 8 wheat | Produces beer of the lower grade. This beer is a vital component of the snacks that inns and big inns prepare for miners in deep mines. Can be enhanced to: Brewery |
| Reed Yard | `barbarians_reed_yard` | Medium Buildings | production | 2 granite, 5 log | reed |  | Cultivates reed that serves two different purposes for the Barbarian tribe. |
| Shipyard | `barbarians_shipyard` | Medium Buildings | production | 2 blackwood, 2 cloth, 3 granite, 3 log |  | 10 blackwood, 4 cloth, 2 log | Constructs ships that are used for overseas colonization and for trading between ports. |
| Smelting Works | `barbarians_smelting_works` | Medium Buildings | production | 1 blackwood, 1 granite, 1 grout, 3 log, 2 reed | gold, iron | 8 coal, 8 gold_ore, 8 iron_ore | Smelts iron ore into iron and gold ore into gold. |
| Tavern | `barbarians_tavern` | Medium Buildings | production | 2 blackwood, 1 granite, 3 log, 1 reed | ration | 4 barbarians_bread, 4 fish, 4 meat | Prepares rations to feed the scouts and miners. Can be enhanced to: Inn |
| Tower | `barbarians_tower` | Medium Buildings | military | 7 blackwood, 4 granite, 1 log |  |  | Garrisons soldiers to expand your territory. |
| Warehouse | `barbarians_warehouse` | Medium Buildings | warehouse | 2 blackwood, 2 granite, 3 grout, 3 log, 1 reed |  |  | Your workers and soldiers will find shelter here. Also stores your wares and tools. |
| Wood Hardener | `barbarians_wood_hardener` | Medium Buildings | production | 1 granite, 3 log | blackwood | 8 log | Hardens logs by fire into blackwood, which is used to construct robust buildings. |
| Ax Workshop | `barbarians_ax_workshop` | Medium Enhanced Buildings | production |  | ax, ax_broad, ax_sharp | 8 coal, 8 iron | Produces axes, sharp axes and broad axes. Can be enhanced from: Metal Workshop Can be enhanced to: War Mill |
| Big Inn | `barbarians_big_inn` | Medium Enhanced Buildings | production |  | meal, ration, snack | 4 barbarians_bread, 4 beer, 4 beer_strong, 4 fish, 4 meat | Prepares rations for scouts and rations, snacks and meals to feed all miners. Can be enhanced from: Inn |
| Brewery | `barbarians_brewery` | Medium Enhanced Buildings | production |  | beer_strong | 8 water, 8 wheat | Produces beer to keep the miners strong and happy. Can be enhanced from: Micro Brewery |
| Inn | `barbarians_inn` | Medium Enhanced Buildings | production |  | ration, snack | 4 barbarians_bread, 4 beer, 4 fish, 4 meat | Prepares rations for scouts and rations and snacks to feed the miners in the basic and deep mines. Can be enhanced from: Tavern Can be enhanced to: Big Inn |
| War Mill | `barbarians_warmill` | Medium Enhanced Buildings | production |  | ax, ax_battle, ax_broad, ax_bronze, ax_sharp, ax_warriors | 8 coal, 8 gold, 8 iron | Produces all the axes that the Barbarians use for warfare. Can be enhanced from: Ax Workshop |
| Battle Arena | `barbarians_battlearena` | Big Buildings | training | 4 gold, 4 granite, 6 grout, 6 log, 3 reed | barbarians_soldier | 8 barbarians_bread, 8 beer_strong, 6 fish, 6 meat | Trains soldiers in ‘Evade’. ‘Evade’ increases the soldier’s chance not to be hit by the enemy and so to remain totally unaffected. |
| Cattle Farm | `barbarians_cattlefarm` | Big Buildings | production | 1 blackwood, 2 granite, 2 log | barbarians_ox | 8 water, 8 wheat | Breeds strong oxen for adding them to the transportation system. |
| Farm | `barbarians_farm` | Big Buildings | production | 1 blackwood, 3 granite, 4 log | wheat |  | Sows and harvests wheat. |
| Fortress | `barbarians_fortress` | Big Buildings | military | 9 blackwood, 4 granite, 2 grout, 5 log |  |  | Garrisons soldiers to expand your territory. Can be enhanced to: Citadel |
| Helm Smithy | `barbarians_helmsmithy` | Big Buildings | production | 1 blackwood, 2 granite, 2 grout, 3 log, 3 reed | helmet, helmet_mask, helmet_warhelm | 8 coal, 8 gold, 8 iron | Forges helmets that are used for training soldiers’ health in the training camp. |
| Market | `barbarians_market` | Big Buildings | m | 3 blackwood, 5 granite, 3 grout, 3 log, 4 reed |  |  | A market enables trading with other tribes. |
| Training Camp | `barbarians_trainingcamp` | Big Buildings | training | 4 gold, 4 granite, 6 grout, 6 log, 3 reed | barbarians_soldier | 2 ax_battle, 2 ax_broad, 2 ax_bronze, 2 ax_sharp, 2 ax_warriors, 10 barbarians_bread, 6 fish, 2 helmet, 2 helmet_mask, 2 helmet_warhelm, 6 meat | Trains soldiers in ‘Attack’ and in ‘Health’. Equips the soldiers with all necessary weapons and armor parts. |
| Weaving Mill | `barbarians_weaving_mill` | Big Buildings | production | 2 granite, 5 log, 2 reed | cloth | 8 reed | Weaves cloth out of reed. |
| Citadel | `barbarians_citadel` | Big Enhanced Buildings | military |  |  |  | Garrisons soldiers to expand your territory. Can be enhanced from: Fortress |
| Coal Mine | `barbarians_coalmine` | Mines | production | 2 granite, 4 log | coal | 6 ration | Digs coal out of the ground in mountain terrain. Can be enhanced to: Deep Coal Mine |
| Gold Mine | `barbarians_goldmine` | Mines | production | 2 granite, 4 log | gold_ore | 6 ration | Digs gold ore out of the ground in mountain terrain. Can be enhanced to: Deep Gold Mine |
| Granite Mine | `barbarians_granitemine` | Mines | production | 2 granite, 4 log | granite | 8 ration | Carves granite out of the rock in mountain terrain. |
| Iron Mine | `barbarians_ironmine` | Mines | production | 2 granite, 4 log | iron_ore | 6 ration | Digs iron ore out of the ground in mountain terrain. Can be enhanced to: Deep Iron Mine |
| Deep Coal Mine | `barbarians_coalmine_deep` | Enhanced Mines | production |  | coal | 6 snack | Digs coal out of the ground in mountain terrain. Can be enhanced from: Coal Mine Can be enhanced to: Deeper Coal Mine |
| Deep Gold Mine | `barbarians_goldmine_deep` | Enhanced Mines | production |  | gold_ore | 6 snack | Digs gold ore out of the ground in mountain terrain. Can be enhanced from: Gold Mine Can be enhanced to: Deeper Gold Mine |
| Deep Iron Mine | `barbarians_ironmine_deep` | Enhanced Mines | production |  | iron_ore | 6 snack | Digs iron ore out of the ground in mountain terrain. Can be enhanced from: Iron Mine Can be enhanced to: Deeper Iron Mine |
| Deeper Coal Mine | `barbarians_coalmine_deeper` | Enhanced Mines | production |  | coal | 6 meal | Digs coal out of the ground in mountain terrain. Can be enhanced from: Deep Coal Mine |
| Deeper Gold Mine | `barbarians_goldmine_deeper` | Enhanced Mines | production |  | gold_ore | 6 meal | Digs gold ore out of the ground in mountain terrain. Can be enhanced from: Deep Gold Mine |
| Deeper Iron Mine | `barbarians_ironmine_deeper` | Enhanced Mines | production |  | iron_ore | 6 meal | Digs iron ore out of the ground in mountain terrain. Can be enhanced from: Deep Iron Mine |
| Port | `barbarians_port` | Ports | warehouse | 3 blackwood, 2 gold, 5 granite, 2 grout, 2 iron, 3 log, 4 reed |  |  | Serves as a base for overseas colonization and trade. Also stores your soldiers, wares and tools. |

## 货物（40）

| 货物 | 内部名 | 生产建筑 | 生产工人 | 说明 |
|---|---|---|---|---|
| Ax | `ax` | Ax Workshop, War Mill | Blacksmith, Blacksmith, Master Blacksmith | The ax is the basic weapon of the Barbarians. All young soldiers are equipped with it. |
| Battle Ax | `ax_battle` | War Mill | Blacksmith, Master Blacksmith | This is a dangerous weapon the Barbarians are able to produce. It is produced in the war mill. Only trained soldiers are able to wield such a weapon. It is used – together with food – in the training camp to train soldiers from attack level 3 to 4. |
| Beer | `beer` | Micro Brewery | Brewer | Beer is produced in micro breweries and used in inns and big inns to produce snacks. |
| Blackwood | `blackwood` | Wood Hardener | Lumberjack | This fire-hardened wood is as hard as iron and it is used for several buildings. It is produced out of logs in the wood hardener. |
| Bread Paddle | `bread_paddle` | Metal Workshop | Blacksmith | The bread paddle is the tool of the baker, each baker needs one. Bread paddles are produced in the metal workshop like all other tools (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Broad Ax | `ax_broad` | Ax Workshop, War Mill | Blacksmith, Blacksmith, Master Blacksmith | The broad ax is produced by the ax workshop and the war mill. It is used in the training camp – together with food – to train soldiers with a fundamental fighting knowledge from attack level 1 to attack level 2. |
| Bronze Ax | `ax_bronze` | War Mill | Blacksmith, Master Blacksmith | The bronze ax is considered a weapon that is hard to handle. Only skilled soldiers can use it. It is produced at the war mill and used in the training camp – together with food – to train soldiers from attack level 2 to level 3. |
| Cloth | `cloth` | Weaving Mill | Weaver | Cloth is needed for Barbarian ships. It is produced out of reed. |
| Coal | `coal` | Charcoal Kiln, Coal Mine, Deep Coal Mine, Deeper Coal Mine | Charcoal Burner, Miner, Miner, Chief Miner, Miner, Chief Miner, Master Miner | Coal is mined in coal mines or produced out of logs by a charcoal kiln. The fires of the Barbarians are usually fed with coal. Consumers are several buildings: lime kiln, smelting works, ax workshop, war mill, and helm smithy. |
| Felling Ax | `felling_ax` | Metal Workshop | Blacksmith | The felling ax is the tool to chop down trees. Felling axes are used by lumberjacks and produced in the metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Fire Tongs | `fire_tongs` | Metal Workshop | Blacksmith | Fire tongs are the tools for smelting ores. They are used in the smelting works and produced by the metal workshop (but they cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Fish | `fish` | Fisher’s Hut | Fisher | Besides pitta bread and meat, fish is also a foodstuff for the Barbarians. It is used in the taverns, inns and big inns and at the training sites (training camp and battle arena). |
| Fishing Rod | `fishing_rod` | Metal Workshop | Blacksmith | Fishing rods are needed by fishers to catch fish. They are one of the basic tools produced in a metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Gold | `gold` | Smelting Works | Smelter | Gold is the most valuable of all metals, and it is smelted out of gold ore. Only very important things are embellished with gold. It is produced by the smelting works and used as a precious building material and to produce different axes (in the war mill) and different parts of armor (in the helm smithy). |
| Gold Ore | `gold_ore` | Gold Mine, Deep Gold Mine, Deeper Gold Mine | Miner, Miner, Chief Miner, Miner, Chief Miner, Master Miner | Gold ore is mined in a gold mine. Smelted in a smelting works, it turns into gold which is used as a precious building material and to produce weapons and armor. |
| Granite | `granite` | Granite Mine, Quarry | Miner, Stonemason | Granite is a basic building material. The Barbarians produce granite blocks in quarries and granite mines. |
| Grout | `grout` | Lime Kiln | Lime-Burner | Granite can be processed into grout which provides a solid, non burning building material. Grout is produced in a lime kiln. |
| Hammer | `hammer` | Metal Workshop | Blacksmith | The hammer is an essential tool. Geologists, builders, blacksmiths, helmsmiths and shipwrights all need a hammer. Make sure you’ve always got some in reserve! They are one of the basic tools produced at the metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Helmet | `helmet` | Helm Smithy | Helmsmith | A helmet is a basic tool to protect soldiers. It is produced in the helm smithy and used in the training camp – together with food – to train soldiers from health level 0 to level 1. |
| Hunting Spear | `hunting_spear` | Metal Workshop | Blacksmith | This spear is light enough to be thrown, but heavy enough to kill any animal in one blow. It is only used by hunters. Hunting spears are produced in the metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Iron | `iron` | Smelting Works | Smelter | Iron is smelted out of iron ores. It is produced by the smelting works and used to produce weapons and tools in the metal workshop, ax workshop, war mill and helm smithy. |
| Iron Ore | `iron_ore` | Iron Mine, Deep Iron Mine, Deeper Iron Mine | Miner, Miner, Chief Miner, Miner, Chief Miner, Master Miner | Iron ore is mined in iron mines. It is smelted in a smelting works to retrieve the iron. |
| Kitchen Tools | `kitchen_tools` | Metal Workshop | Blacksmith | Kitchen tools are needed for preparing rations, snacks and meals. Be sure to have a metal workshop to produce this basic tool (but it ceases to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Log | `log` | Lumberjack’s Hut | Lumberjack | Logs are an important basic building material. They are produced by felling trees. Barbarian lumberjacks fell the trees; rangers take care of the supply of trees. Logs are also used in the metal workshop to build basic tools, and in the charcoal kiln for the production of coal. The wood hardener refines logs into blackwood by hardening them with fire. |
| Mask | `helmet_mask` | Helm Smithy | Helmsmith | A mask is an enhanced armor for Barbarian soldiers. It is produced in the helm smithy and used in the training camp – together with food – to train soldiers from health level 1 to level 2. |
| Meal | `meal` | Big Inn | Innkeeper | A meal is made out of pitta bread, strong beer and fish/meat in a big inn. This substantial food is exactly what workers in a deeper mine need. |
| Meat | `meat` | Hunter’s Hut | Hunter | Meat contains a lot of energy, and it is obtained from wild game taken by hunters. Meat is used in the taverns, inns and big inns to prepare rations, snacks and meals for the miners. It is also consumed at the training sites (training camp and battle arena). |
| Pick | `pick` | Metal Workshop | Blacksmith | Picks are used by stonemasons and miners. They are produced in the metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Pitta Bread | `barbarians_bread` | Bakery | Baker | The Barbarian bakers are best in making this flat and tasty pitta bread. It is made out of wheat and water following a secret recipe. Pitta bread is used in the taverns, inns and big inns to prepare rations, snacks and meals. It is also consumed at training sites (training camp and battle arena). |
| Ration | `ration` | Big Inn, Inn, Tavern | Innkeeper, Innkeeper, Innkeeper | A small bite to keep miners strong and working. The scout also consumes rations on his scouting trips. Rations are produced in a tavern, an inn or a big inn out of fish or meat or pitta bread. |
| Reed | `reed` | Reed Yard | Gardener | Reed is produced in a reed yard and used to make the roofs of buildings waterproof. |
| Scythe | `scythe` | Metal Workshop | Blacksmith | The scythe is the tool of the farmers. Scythes are produced by the metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Sharp Ax | `ax_sharp` | Ax Workshop, War Mill | Blacksmith, Blacksmith, Master Blacksmith | Young soldiers are proud to learn to fight with this powerful weapon. It is heavier and sharper than the ordinary ax. It is produced in ax workshops and war mills. In training camps, it is used – together with food – to train soldiers from attack level 0 to level 1. |
| Shovel | `shovel` | Metal Workshop | Blacksmith | Shovels are needed for the proper handling of plants. Therefore the gardener and the ranger use them. Produced at the metal workshop (but cease to be produced by the building if it is enhanced to an ax workshop and war mill). |
| Snack | `snack` | Big Inn, Inn | Innkeeper, Innkeeper | A bigger morsel than the ration to provide miners in deep mines. It is produced in an inn or a big inn out of fish/meat, pitta bread and beer. |
| Strong Beer | `beer_strong` | Brewery | Brewer, Master Brewer | Only this beer is acceptable for the soldiers in a battle arena. Some say that the whole power of the Barbarians lies in this ale. It helps to train the soldiers’ evade level from 0 to 1 to 2. Strong beer is also used in big inns to prepare meals. |
| Warhelm | `helmet_warhelm` | Helm Smithy | Helmsmith | This is the most enhanced Barbarian armor. It is produced in a helm smithy and used in a training camp – together with food – to train soldiers from health level 2 to level 3. |
| Warrior’s Ax | `ax_warriors` | War Mill | Blacksmith, Master Blacksmith | The warrior’s ax is the most dangerous of all Barbarian weapons. Only a few soldiers ever were able to handle this huge and powerful ax. It is produced in a war mill and used – together with food – in a training camp to train soldiers from attack level 4 to level 5. |
| Water | `water` | Well | Carrier | Water is the essence of life! Water is used in the bakery, the micro brewery and the brewery. The lime kiln and the cattle farm also need to be supplied with water. |
| Wheat | `wheat` | Farm | Farmer | Wheat is essential for survival. Wheat is produced by farms and consumed by bakeries, micro breweries and breweries. Cattle farms also need to be supplied with wheat. |

## 工人（33）

| 工人 | 内部名 | 工作地 | 晋升/升级 | 说明 |
|---|---|---|---|---|
| Baker | `barbarians_baker` | Bakery |  | Bakes pitta bread for the miners, soldiers and scouts. |
| Blacksmith | `barbarians_blacksmith` | Ax Workshop, Metal Workshop, War Mill | At experience level 12 he will become: Master Blacksmith | Produces weapons for soldiers and tools for workers. |
| Brewer | `barbarians_brewer` | Brewery, Micro Brewery | At experience level 10 he will become: Master Brewer | Produces beer to keep the miners strong and happy. |
| Builder | `barbarians_builder` |  |  | Works at construction sites to raise new buildings. |
| Carrier | `barbarians_carrier` | Well |  | Carries items along your roads. |
| Cattle Breeder | `barbarians_cattlebreeder` | Cattle Farm |  | Breeds strong oxen for adding them to the transportation system. |
| Charcoal Burner | `barbarians_charcoal_burner` | Charcoal Kiln |  | Burns coal. |
| Chief Miner | `barbarians_miner_chief` | Deep Coal Mine, Deeper Coal Mine, Deep Gold Mine, Deeper Gold Mine, Deep Iron Mine, Deeper Iron Mine | At experience level 28 he will become: Master Miner; Enhanced from: Miner (at experience level 19) | Works deep in the mines to obtain coal, iron, gold or granite. |
| Farmer | `barbarians_farmer` | Farm |  | Plants fields. |
| Ferry | `barbarians_ferry` |  |  | Ships wares across narrow rivers. |
| Fisher | `barbarians_fisher` | Fisher’s Hut |  | Catches fish in the sea. |
| Gamekeeper | `barbarians_gamekeeper` | Gamekeeper’s Hut |  | The gamekeeper makes sure that the natural population of animals never drops too low. |
| Gardener | `barbarians_gardener` | Reed Yard |  | Plants and harvests reed fields. |
| Geologist | `barbarians_geologist` |  |  | Discovers resources for mining. |
| Helmsmith | `barbarians_helmsmith` | Helm Smithy |  | Forges helmets for soldiers. |
| Hunter | `barbarians_hunter` | Hunter’s Hut |  | The hunter brings fresh, raw meat to the colonists. |
| Innkeeper | `barbarians_innkeeper` | Big Inn, Inn, Tavern |  | Produces food for miners. |
| Lime-Burner | `barbarians_lime_burner` | Lime Kiln |  | Mixes grout out of granite, water and coal in the lime kiln. |
| Lumberjack | `barbarians_lumberjack` | Lumberjack’s Hut, Wood Hardener |  | Fells trees. |
| Master Blacksmith | `barbarians_blacksmith_master` | War Mill | Enhanced from: Blacksmith (at experience level 12) | Produces weapons for soldiers and tools for workers. |
| Master Brewer | `barbarians_brewer_master` | Brewery | Enhanced from: Brewer (at experience level 10) | Produces the finest ales to keep soldiers strong and happy in training. |
| Master Miner | `barbarians_miner_master` | Deeper Coal Mine, Deeper Gold Mine, Deeper Iron Mine | Enhanced from: Chief Miner (at experience level 28) | Works deep in the mines to obtain coal, iron, gold or granite. |
| Miner | `barbarians_miner` | Coal Mine, Deep Coal Mine, Deeper Coal Mine, Gold Mine, Deep Gold Mine, Deeper Gold Mine, Granite Mine, Iron Mine, Deep Iron Mine, Deeper Iron Mine | At experience level 19 he will become: Chief Miner | Works deep in the mines to obtain coal, iron, gold or granite. |
| Ox | `barbarians_ox` |  |  | Oxen help to carry items along busy roads. They are reared in a cattle farm. |
| Ranger | `barbarians_ranger` | Ranger’s Hut |  | Plants trees. |
| Recruit | `barbarians_recruit` |  |  | Eager to become a soldier and defend his tribe! |
| Scout | `barbarians_scout` | Scout’s Hut |  | Scouts like Scotty the scout scouting unscouted areas in a scouty fashion. |
| Shipwright | `barbarians_shipwright` | Ferry Yard, Shipyard |  | Works at the shipyard and constructs new ships. |
| Smelter | `barbarians_smelter` | Smelting Works |  | Smelts ores into metal. |
| Soldier | `barbarians_soldier` |  |  | Defend and Conquer! |
| Stonemason | `barbarians_stonemason` | Quarry |  | Cuts raw pieces of granite out of rocks in the vicinity. |
| Trainer | `barbarians_trainer` | Barracks, Battle Arena, Training Camp |  | Trains the soldiers. |
| Weaver | `barbarians_weaver` | Weaving Mill |  | Produces cloth for ships’ sails. |
