# w04-widelands-site 深度调研报告：Widelands 官网（Wiki / 百科 / 开发文档）

> 来源：https://www.widelands.org/ （官网首页、官方 Wiki、Encyclopedia 百科、Sphinx 开发者文档）。本报告是“网页设计意图”视角的补充材料，与源码深访 `reports/13-widelands/` 互为参照。全部页面事实均以 `web_refs/w04-widelands-site/page-NN.txt:行号` 或 `reports/w04-widelands-site/encyclopedia/*.md:行号` 标注锚点；`[自述]` 表示官网/作者的说明性表述，`[推断]`/`[归纳]` 为本报告的推论。抓取时间 2026-12-17 17:10–17:17（UTC+8），共 92 页快照，详见 `web_refs/w04-widelands-site/INDEX.md`。

## 0. 元信息与仓库速览

- 项目：Widelands（自由开源即时战略游戏，灵感来自 Settlers II™），官网 https://www.widelands.org/ ；当前稳定版为 **1.3.1**（2026-02-22 发布，修复 1.3 的多人 desync，`page-01.txt:159-161`），首页新闻显示站点于 2026-10 完成服务器升级（`page-01.txt:131-148`）。
- 本地快照：`web_refs/w04-widelands-site/` 共 92 个 HTML（约 2.83 MB）+ 92 个纯文本（约 1.06 MB，33 119 行）；抓取工具与解析脚本在 `reports/w04-widelands-site/tools/`；结构化百科表在 `reports/w04-widelands-site/encyclopedia/`。
- 许可证：GPL（`page-91.txt:127` 称 “open source (GPLed)”；`page-68.txt:279` 明确 Add-On 上传即同意以 **GPL v2** 发布）。
- 维护状态：活跃。官网 “The Widelands Project” 页称 2021 年 6 月发布首个稳定版，此前有 21 个 beta “builds”，之后约每年一个稳定版（`page-91.txt:153`）；Wiki 页面大量带 `Outdated` 标记（如 `page-15/16/18/22/31-37/52-54/56` 等），说明 Wiki 维护滞后于代码，但开发者蓝图/FAQ 仍有高参考价值。
- 一句话定位：一款以“旗—路—搬运工”物流网络为核心、五部落差异化经济、支持战役/多人/回放/地图编辑器/Add-On 的 RTS；官网文档提供了从玩法规则、经济网络、AI 训练、Lua 脚本、Add-On 规范到并行模拟确定性的完整“设计意图”说明。

**规模速览（由官网 Encyclopedia 列表页结构化提取，`reports/w04-widelands-site/encyclopedia/encyclopedia.json`）**

| 部落 | 建筑（含升级） | 货物 | 工人 | 备注（`page-09.txt`） |
|---|---:|---:|---:|---|
| Barbarians 野蛮人 | 51 | 40 | 33 | 经济 Easy，新手部落，最快伐木工（`:221-225`） |
| Empire 帝国 | 52 | 44 | 34 | 经济 Very easy，中后期发力（`:187`） |
| Atlanteans 亚特兰蒂斯 | 42 | 44 | 31 | 经济 Medium，矿半径大、工人无需经验（`:263-267`） |
| Frisians 弗里斯兰 | 57 | 50 | 37 | 经济 Hard，后期发力，可填海造陆（`:299-303`） |
| Amazons 亚马逊 | 40 | 41 | 26 | 经济 Medium，无需煤铁、园艺中心可改造土壤（`:345-359`） |
| 合计 | 242 | 219 | 161 | Add-On 部落 Europeans/Sumatrans 不在默认百科（`:365-400`） |

## 1. 项目定位与架构总览

### 1.1 设计目标（官网自述）

- “Widelands is a free, open source real-time strategy game with singleplayer campaigns and a multiplayer mode… inspired by Settlers II™ but has significantly more variety and depth… easy to get started through playable tutorials”（`page-01.txt:120`）[自述]。
- 核心玩法三点（`page-02.txt:133-143`）：① 你只是一个小氏族的摄政者，从总部（headquarters）起步，所有资源存于总部；② **道路系统是经济核心**——所有采集/加工的货物都必须由搬运工（carrier）沿道路从一座建筑运到下一座建筑，玩家的职责是“尽可能高效地铺设道路”（`:137`）；③ **委派而非微操**——居民可能有数千人（“there can be thousands of them”，`:139`），玩家只需下达“在某处建造”或“进攻某座兵营”的命令，建造者/士兵会自动前往（`:141`）。
- 可扩展性目标：“Widelands will be extensible”，可自定义部落/建筑/新世界甚至新类型世界（`page-02.txt:143`、`page-25.txt:129`）；官网 “The Widelands Project” 页列出当前特性：四套世界（Greenland/Winterland/Blackland/Desert）、五部落、战役、多人、存读档、军事与征服、航海殖民、地图编辑器、Add-On 系统（`page-91.txt:133-151`）。

### 1.2 文档站点结构（本报告对应的“架构”）

官网由四块组成，本报告据此组织材料：

```
www.widelands.org
├─ /wiki/            官方 Wiki（玩法手册、FAQ、蓝图、开发笔记）  → page-02..05, 09..60, 86..92
├─ /encyclopedia/    百科（5 部落 × 建筑/货物/工人，带内部名）    → page-06, 71..85
├─ /documentation/   Sphinx 开发文档（并行模拟、地图几何、Lua）  → page-07, 61..70
└─ /news/ /forum/ /maps/ /changelog/  新闻、论坛、地图库、更新日志（未抓取，见 §14）
```

### 1.3 一次典型运行的数据流（文档层面）[归纳]

玩家命令 → `Cmd_Queue` → 并行模拟在每台主机上确定性重演（`page-61.txt:24-40`）→ 经济层用 `Request / Supply / Transfer` 匹配货物与工人请求（`page-38.txt:187-197`）→ 搬运工沿“旗—路段”运输 → 生产建筑按“程序（program）”循环消耗输入并产出（`page-25.txt:133-137`、`page-66.txt:111-117`）→ 军事建筑驻军并向未占领地块扩张领土（`page-24.txt:239`）→ 关键状态写入 `syncstream` 哈希校验（`page-44.txt:131-141`）→ 存档/回放（`page-15.txt:177`、`page-22.txt:490-494`）。

## 2. 核心模拟循环与时间调度

官网没有直接描述主循环 tick 频率，但从 Lua 脚本与确定性文档可以拼出调度模型：

- **命令队列驱动**：游戏逻辑只受三样东西影响——伪随机数生成器（完全由初始种子决定）、初始条件、送入 `Cmd_Queue` 的玩家命令序列；只要逻辑与配置不变、三者相同，结果必须相同（`page-61.txt:24-32`）。这既是多人并行模拟的基础，也是回放（savegame + 命令序列）的基础（`page-61.txt:34-44`）。
- **Lua 协程调度**：Lua 初始化脚本经 `Cmd_LuaScript` 入队（仅用于初始运行），此后一切经 `Cmd_LuaCoroutine` 执行；协程 yield 时返回“希望被再次唤醒的时间”，Widelands 把协程包成 `LuaCoroutine` 并入队 `Cmd_LuaCoroutine`，到期继续执行，结束时销毁（`page-70.txt:27-31`）。脚本层因此用 `sleep(毫秒)` 挂起、用 `run(fn)` 启动协程（`page-30.txt:443-470`、`page-64.txt:73` 的胜利条件示例 `sleep(5000)` 每 5 秒轮询）。
- **协程陷阱（官方明确警告）**：循环内不写 `sleep` 会卡死整个交互；协程状态随存档固化，改了脚本后旧存档仍跑旧逻辑，只能新开一局测试（`page-30.txt:470-476, 528-530`）。
- **AI 训练时的自动调速**：`--auto_speed` 实时调整游戏速度以把 FPS 维持在约 14（`page-27.txt:153`）——侧面说明模拟速率与帧率在旧版是耦合的。
- **暂停/加速/回放**：主菜单提供 “Watch Replay”（`page-15.txt:177`），回放要求观看端与录制端版本完全一致（`page-15.txt:265`）；多人局有 “Playing speed control” 与观众控制（`page-21.txt:390-392`）。回放文件里存有 syncstream 哈希，模拟哈希对不上即说明回放失效（`page-44.txt:131-133`）。

## 3. 世界生成与环境模拟

- **地图几何**：地图由三角形组成、顶点（node/vertex）与边（edge）构成图结构：每个顶点邻接 6 个三角形与 6 条边；每三角形 3 个顶点；每个顶点对应 2 个三角形与 3 条边。地图在二维上环绕，拓扑是**环面（torus）**（`page-62.txt:19`）。顶点存储高度和两个三角形 r（right）、d（down）；边目前无属性（`page-62.txt:21-27`）。
- **等距投影与高度**：视线与天顶夹角 `arccos(1/√3)`（`page-62.txt:36`）；高度只向上移动屏幕 y 坐标（高度恒正，海平面可取正值）；用 Gouraud 着色：三角形法线=两边叉积归一化，顶点法线=邻接三角形法线和归一化，亮度=顶点法线与光照方向点积，三角形内按顶点亮度插值（`page-62.txt:36-42`）。
- **鼠标拾取**：先确定所在红/白网格列，再按高度循环向下找所在 y 区间，最后用 `pdy * ldx > ldy * pdx`（ldx 编译期常量 64）判断点位于四条斜线中的哪个三角形（`page-62.txt:46-62`）。
- **地形与地表规则**：地形描述本身不决定规则，**规则取决于顶点周围 6 块地形**——节点是否可行走、可耕种、可采矿都由这 6 块地形决定；建筑、道路、树木、动物都放在“地形交界的边”上而非地形本身（`page-42.txt:213-217`）。地形贴图为 64×64 像素、索引色、无透明，按三角形切分，异种地形交界用 dithering 过渡（`page-42.txt:153-193`）；水域等地形可用序列帧 + `fps` 做动画（`page-42.txt:199`）；地形配置集中在 `world/terrains/init.lua`（`page-42.txt:207`）。
- **地图尺寸与编辑器生成**：新地图宽高 64–512、步长 16（`page-33.txt:163`）；随机地图可设水面/陆地/荒地百分比、是否岛屿、资源量、主地形与玩家数（`page-33.txt:165-177`）；高度默认 10，山体坡度有上限，抬高一块地会连带抬周边（`page-34.txt:169`）；Noise Height Tool 在最小/最大间随机取高度（`page-34.txt:171-173`）。
- **资源分布模型（蓝图，含公式）**：资源存于三角形，每三角形 12 bit：resource index(0..15)+capacity(0..15)+amount(0..15)（`page-39.txt:133`）；深度刻度 0..360360 = lcm(1..15)，用无符号 64 位整数；挖掘时间 ∝ `end_depth² − start_depth²`，即越深、越贫矿越慢；矿配置有效率指数（例 16）与最大工作时间、半径（radius 0 = 6 个三角形，radius 1 = 24 个，`page-39.txt:153-167`）。资源还有自然动态：seed migration（概率 ∝ 距离平方的倒数）与 animal migration（逐三角形随机游走，有记忆不回退，飞行动物无视地形）（`page-39.txt:191-207`）。
- **FAQ 给出的玩家侧数值**：矿石与鱼的最大资源量 20、水 50；“some”= 不超过一半，“a lot”= 超过一半；矿节点每格可采 1–10（some）或 11–20（a lot）单位；深层矿的“可采 X%”指占节点初始量而非最大量的百分比（`page-24.txt:255-259`）。地质学家在基旗周围 5 节点内最多随机探查 15 个点（`page-24.txt:251`）；矿井耗尽后仍有建筑相关的 5–10% 概率再找到资源（`page-23.txt:281`），水井（技术上是矿）耗尽后 65% 概率出水（`page-23.txt:285`）。

## 4. 实体、AI 与任务系统

### 4.1 实体与经济对象模型（文档可见部分）

- **对象层次（Lua API 侧）**：`wl.Game()` 提供 players/map；`wl.map.Map` 有 `get_field(x,y)`、`width`、`player_slots[].starting_field`；`Field` 有 `owner`、`immovable`；`Player` 有 `sees_field()`、`place_building()`、`message_box()`；`HasWares`/`HasWorkers`/`HasSoldiers` 混入类提供 `set_wares/set_workers/set_soldiers/get_wares`（`page-30.txt:277-335`、`page-66.txt:53-70`、`page-64.txt:73-100`）。模块分为 `wl.bases`（建筑基类）、`wl.editor`、`wl.game`、`wl.map`、`wl.ui`、`styles`（`page-66.txt:35-70`）。
- **请求/供应/传输对象生命周期**（`page-38.txt:187-197`）：建筑创建 ware 的 `Request` → Economy 无法满足 → 伐木工产出 `WareInstance` 并生成描述自身的 `Supply` → Economy 匹配后建 `Transfer` 并挂到 `WareInstance` → 运达后 `Transfer` 销毁、经回调通知建筑、由 `WaresQueue` 移除 `Request`。工人/士兵的请求带 `Requirement`（MinMax 属性列表，士兵已有；文中建议加 `minQos` 表示最低经验/品质）（`page-38.txt:199-201`）。
- **工人晋升链**：工人按经验等级自动“变成”更高级工人（`becomes()`），如野蛮人 Blacksmith 12 级→Master Blacksmith、Miner 19 级→Chief Miner、Chief Miner 28 级→Master Miner（`encyclopedia_barbarians.md:107-115`、`page-38.txt:201`）；Atlanteans 工人**无需经验**（`page-09.txt:267`、`page-12.txt:175`），Frisians 有 10 条晋升/升级记录（`encyclopedia_frisians.md:120-157`），Amazons 有 Jungle Preserver→Jungle Master、Woodcutter→Master Woodcutter（`encyclopedia_amazons.md:94-119`）。
- **建筑实例数据**：百科每条建筑含内部名（如 `barbarians_barracks`、`atlanteans_dungeon`）、规模分组（Headquarters/Small/Medium/Big/Enhanced/Mines/Ports）、建造成本、产出、存储上限（`encyclopedia_barbarians.md:5-57`）。示例：Barracks 需 2 granite+4 grout+4 log+1 reed，消耗 8 ax 产出 `barbarians_soldier`（`:19`）；Training Camp 存储 10 份 pitta bread、6 fish、6 meat 以及各 2 件高级斧/头盔（`:44`）；Deeper Coal Mine 存储 6 份 meal（`:54`）。

### 4.2 工人分配与军队调配算法（蓝图）

- `WorkerDistribution` 蓝图指出当时“只发任意工人而不发指定工人”的问题（`page-38.txt:155`），主张把平衡决策放在 **Economy 层全局做**，理由是：建筑种类不统一、放建筑里会代码重复；玩家感知的是全局最优而非单建筑视角（`page-38.txt:173-183`）。
- 给出了“训练营换兵算法”：若训练营里最差的兵也比外面所有兵强就触发交换；优先从 HQ/仓库挑比营内最差兵更差的兵；若没有，则从只驻 1 人的军事建筑里挑；交换分“自由兵直接送训练营，到达后踢出最好的兵”与“非自由兵则先降容量踢人→以该兵规格发特殊请求→到达后回调踢出最差兵→恢复容量”两种（`page-38.txt:226-243`）。还给出“把高资质矿工调往低职位”的三步算法（`page-38.txt:245-249`）。该页标记 `archived`，属于设计提案而非现状。
- **库存优先级系统（StockLevels 蓝图）**：提出“期望库存（desired stock level）”统一解决物流与练兵：不是硬上限，而是决定资源流向；优先级顺序为“欠库存的军事住房 > 欠库存的训练营 > 满库存住房 > 满库存训练营 > 超库存住房 > 超库存训练营 > 仓库（期望为 0，永远超库存）> 含满级单位的训练设施”（`page-36.txt:216-232`）；两条硬约束：单位只从训练营流向“最强单位优于目标最弱单位”的住房，训练设施永不再接收满级单位（`page-36.txt:236-238`）。设计哲学：“玩家决策应产生**持续影响**而非即时影响”（`page-36.txt:145`）。该页 `outdated`，但从当前游戏已有 economy options 目标库存可见部分思想已落地。

### 4.3 AI

- 玩家可选的 AI 类型（旧页，`page-22.txt:233-245`）：Normal AI / Weak AI / Very weak AI（按建筑数量限制，如禁建训练营）/ No AI / Random AI；`page-15.txt:247` 另给出 aggressive / normal / defensive / none 四种风格图标。
- **遗传算法式“AI 训练”**：Build 19 及以前 AI 纯规则驱动，常数靠手工调参；之后改用 `wai` 文本文件存“DNA”（4 个整数数组，data 目录 4 个个体 + home 目录可 dump 初始化个体），启动时按变异率变异；`--ai_training` 开关启用 dump 并提高变异率，`--auto_speed` 调游戏速度保持约 14 FPS（`page-27.txt:135-161`）。**官方明确：并非游戏内实时学习**，只是“从随机生成的 AI 中挑最好的复制回 data 目录”供下一局使用（`page-27.txt:157`）。
- **Lua AI 蓝图（未采用）**：`AiLuaFramework` 设想仿 OpenTTD 用 Lua 写 AI 框架，但 2011 年开发者结论是“Lua 太慢、占 CPU，建议 CPU 密集函数写 C++，Lua 只定义主循环”（`page-28.txt:137`），页面标记 `outdated`。

### 4.4 军事与战斗

- **征兵**：士兵由兵营（Barracks）征募（Build 20 起，`page-24.txt:207`），需要武器/护甲：Barbarians 斧、Empire 木矛+头盔、Atlanteans 轻三叉戟+战袍、Frisians 短剑+毛皮衣（`page-24.txt:207`、`page-19.txt:137-144`）。军事建筑有士兵上限（可调低但不可为 0），显示 “Fortress 5 Soldiers (+3)” 表示缺 3 人（`page-19.txt:146-152`）。
- **训练**：训练营接收 HQ/仓库里的未受训士兵，训练完放回；训练营容量可调，容量大于现有待训士兵时会“造新兵”（例：训练营默认 12 人、库存只有 10 人则新征 2 人，`page-19.txt:154-162`）。训练建筑：Barbarians 训练营+战斗竞技场；Empire 训练营+竞技场+斗兽场（升级）；Atlanteans 地牢+迷宫（`page-19.txt:164-168`）。
- **四维等级与战斗公式**（`page-37.txt:137-189`）：士兵初始 0 级，四类属性 Attack(AT)/Defense(DE)/Evade(EV)/Health(HP)；Attack 是伤害区间随机值；Defense 按百分比减伤；Evade 是闪避百分比（无视攻防）；HP 是最大血量，受击后当前 HP 降到 0 死亡，驻军建筑越大回血越快。官方算例：野蛮人 AT2(29-33，取 31)、DE0(3，受伤 97%)、EV1(40%)、HP3(220) 对亚特兰蒂斯人 AT2(30.4-34.4，取 32.4)、DE1(14，受伤 86%)、EV1(47%)、HP0(135)：野蛮人先手命中概率 53%，伤害 `round_downwards(31*0.86)`，HP 135→109；随后亚特兰蒂斯人 60% 命中，`220 − round_downwards(32.4*0.97)`=189（`page-37.txt:167-181`）。等级数值**因部落而异**（如闪避 2 级野蛮人 55%、亚特兰蒂斯人 64%，`page-37.txt:187`）。
- **领土与攻击规则**：只有“会征服土地”的建筑可被攻击——全部军事建筑、HQ、港口（`page-24.txt:283-285`）；未完工或无兵的军事建筑不能被攻击，其周边也不算被占领（`page-24.txt:287-292`）；军事建筑完工且至少 1 名士兵即开始征服领土（`page-24.txt:239`）。GarrisonOnAttackables 蓝图（提议给可攻击建筑加最低驻军 `garrison` 并在低于驻军时计时失地）被官方标注 **decided not to implement**（`page-40.txt:127-147`）。

### 4.5 寻路与移动

官网未给出寻路算法；可见的移动约束是：道路段坡度分三档（绿=平、黄=陡、红=很陡）影响搬运速度（`page-17.txt:145`）；每段路一名搬运工，段数越多运力越大（`page-16.txt:241`）；地形是否可走由节点周围 6 块地形决定（`page-42.txt:213`）。海路方面：运输船与战舰可在港口免费互改（Refit），战舰可载兵、攻击港口/港口空间、舰对舰，士兵给战舰加攻击加成（英雄比新兵加成多），舰战必有一方沉没，受损船在港口回血，无舰船训练、无战斗动画（`page-20.txt:141-159`）。

## 5. 宏观系统

- **部落差异化经济**（`page-09.txt`、`page-10..14.txt`）：
  - Barbarians：最简单，基于“实用”——不造美丽但无用的货物与建筑；最快伐木工；新手兵征募快；缺点是很多建筑要升级、很多工人要经验、耗木多（`page-09.txt:221-231`）。
  - Empire：第二简单/Very easy，中后期发力，以大理石与木料见长（`page-09.txt:187-195`、`page-09.txt:203-205`）。
  - Atlanteans：学校好、工人不需师傅或经验；矿更大——半径 5 格、3 矿工一组；不食生肉生鱼、不饮酒，无酒馆，矿工直接由面包/熏鱼/熏肉供给（例：2 熏鱼/肉 + 2 面包 = 3 煤 或 3 铁 或 2 金 或 1 钻石 或 2 山晶）（`page-12.txt:175-181`）。
  - Frisians：经济最复杂、多步精炼、循环依赖易死锁；用回收中心从训练场丢弃的旧武器护甲中炼铁（`page-14.txt:173`、`encyclopedia_frisians.md:34, 105-111`）；Diker's House 可建防波堤填海造陆（`encyclopedia_frisians.md:48, 134`、`page-09.txt:303`）。
  - Amazons：无煤铁，用铁木（ironwood）、轻木（balsa）、橡胶、绳索等木基材料；依赖可再生的资源体系；部分生产建筑较慢、耗木多（`page-13.txt:161`、`page-09.txt:349-359`）；Gardening Center 可改良土壤（`encyclopedia_amazons.md:26`）。
- **仓储与物流**：仓库（Warehouse）/HQ/港口存储并集散；每段路一名搬运工；也可用牛/驴/马（Barbarians 牛、Empire 驴、Atlanteans 马）加强运输；建议“每两个坐标一个旗”（`page-24.txt:227`、`page-24.txt:251`）。HQ 与仓库最好有 5 条路（至少 3 条），且有些建筑（护林员、渔场、鱼苗场、猎场看守）运转后不再需要道路（`page-24.txt:227`）。
- **贸易**：Market 建筑说明为“A market enables trading with other tribes”（`encyclopedia_barbarians.md:43` 等五部落各一座）；RoadMap 页提到 Trading 被推迟到 Build 21（`page-56.txt:141`）。
- **胜利条件与开局**：`page-22.txt:326-438` 列出 Collectors（4 小时内仓库贵重货物积分最高，附 Barbarians/Empire/Atlanteans 武器护甲积分表，如野蛮人 Gold 3、Warriors Ax 10、Empire Plate Armor 8）、Wood Gnome（4 小时时领土上树最多）、Artifacts（Build 19 新增）、Territorial Time（占图过半并保持 20 分钟或 4 小时时最多）、Territorial Lord、Autocrat（灭掉所有对手）、Endless Game / Endless Game (no fog)。开局条件包括 Headquarters 与 Fortified Village（附赠建筑清单，`:268-318`），TODO 提到 Frisian 开局与 Poor Hamlet、Struggling Outpost、Discovery、New World 等新开局条件（`:322`）。
- **多人/团队**：同队玩家不能互攻、共享视野，但各有库存、只能控制自己的土地（`page-15.txt:243`）；多人可开观众模式（`page-15.txt:237`）、共享王国/同队（`page-24.txt:233`）；LAN 端口 7394/7395/7396（`page-21.txt:402`）；缺少地图时通过 P2P 分块传输（`page-21.txt:342`）；desync 多因版本/数据不一致（`page-21.txt:414-420`）。

## 6. 关键数据模型与数据结构

- **三角形资源打包**：12 bit/三角形（index 4 bit + capacity 4 bit + amount 4 bit），3 字节/节点；局限：单三角形只能一种资源、不表达深度分布、量上限 15、每地形最多 16 种资源；index 与 capacity 静态、amount 动态（`page-39.txt:133-141`）。
- **顶点（Vertex）**：高度 + 2 个三角形指针（r、d）+（预留）3 条边（`page-62.txt:21-25`）。
- **Lua 对象绑定（Luna）**：C++ 类经 Luna 包装为 Lua 类，继承关系与 C++ 一致（如 `L_Immovable` 继承 `L_MapObject`）；每类定义 `className`、`Methods[]`、`Properties[]` 表（`METHOD`/`PROP_RO`/`PROP_RW`），并实现 `get_modulename`、两个构造器、`__persist`/`__unpersist`（`page-70.txt:33-61`）。
- **存档中的 Lua 环境**：用 Eris 把全局环境持久化到 `map/globals.dump`，除 Lua 内建函数与 `wl` 表等 C 函数外全部保存；协程随 `Cmd_LuaCoroutine` 持久化；`MapObject` 等需要序列号重新映射（`page-70.txt:65-75`）。
- **Add-On 元数据（`addons` ini）**：`[global]` 下 name/description/author/version/category/requires/min_wl_version/max_wl_version/sync_safe，可带 `_` 翻译标记与 richtext；可选 `icon.png`（≤64×64）（`page-68.txt:27-70`）。
- **地图生成器输入全局变量**：`kClimate`（summer/winter/wasteland/desert）、`kResourceAmount`(0..2)、`kWater`/`kLand`/`kWasteland`(0..100)、`kIslandMode`、`kRandomNumber`、`kMapID`；同一 `kMapID` 必须生成完全相同的图（`page-68.txt:140-170`）。
- **同步流格式样例**：`[sync:00008017 t=9952900] de ad 00` 是 `Cmd_Queue` 执行命令时插入的标记，随后是 duetime、命令 ID（`0x80` = `Cmd_Act`，见 `queue_cmd_ids.h`）、作用对象的序列号、`Bob::set_position` 写出的序列号与 X/Y 坐标（`page-44.txt:149-157`）。
- **胜负条件表（Lua）**：返回 `{name, description, peaceful_mode_allowed, func}` 表，`func` 内用 `sleep()` 轮询 `wl.Game().players` 与 `map.player_slots[p.number].starting_field.immovable:get_wares("log")`（`page-64.txt:39-102`）。初始条件同构（`page-64.txt:37`）。

## 7. 架构范式与解耦机制

- **数据驱动 + 脚本化内容**：部落与世界的单位用 `register.lua`+`init.lua` 声明（`page-68.txt:106-118`），生产建筑与工人的行为用 “programs” 描述（`page-25.txt:133-137`、`page-66.txt:110-130` 的 “Production Sites / Workers / Syntax / Actions”），胜负条件、初始条件、地图生成器、UI 插件、主题均为 Lua（`page-29.txt:129-135`、`page-68.txt:95-199`）。
- **引擎/脚本边界**：Lua 不负责重计算——AI 蓝图教训（`page-28.txt:137`）；C++ 暴露稳定 API 给 Lua，文档自动从源码生成（Sphinx，`page-29.txt:139`、`page-49.txt:139`）。
- **事件/钩子机制**：`hooks.custom_statistic` 允许脚本向统计菜单注册自定义统计（`page-64.txt:108-119`）；剧本逻辑通过 `run()` 启动协程 + `sleep()` 轮询 `field.owner`/`sees_field` 触发（`page-30.txt:440-520`）。
- **Add-On 修改已有单位的方式**：`postload.lua` 调 `Descriptions.modify_unit`；新描述必须声明 `__skip_if_exists` 或 `__replace_if_exists` 处理重名冲突（`page-68.txt:106-110`）。
- **解耦“谁来决定物流”**：设计上把全局平衡放在 Economy 层（`page-38.txt:173-183`），建筑只发请求、搬运工只执行 `Transfer`；玩家控制面是每经济独立的目标库存表（`page-16.txt:289`、`page-24.txt:209-223`）加 1.0 之后的建筑级优先级（`page-23.txt:251`）。

## 8. 性能优化、并发与 GPU

- **网络/并发模型**：并行模拟（每端全量模拟，只交换命令），主控校验命令合法性（`page-45.txt:131`、`page-61.txt:34-40`）；代价是本地拥有全图信息。`ClientServerDesign` 蓝图曾估算改为 C/S 的带宽：己方单位只发路径；他方单位用 “unit sighting” 小结构（首次出现时发类型/位置/速度/携带物/血量等），之后每换一条边发 24 bit 更新（1 bit 包类型 + 18 bit sighting ID + 3 bit 方向），按平均 1 秒走一条边估算 131 072 个敌方 sighting 需约 3 Mbit/s；可见性消失时双方自行释放，无需发包（`page-45.txt:133-141`）。该蓝图 `archived` 未采用。
- **确定性对容器的约束**：逻辑层禁用 `std::set<SomePointer*>` 等指针序结构（地址跨机器/跨运行不稳定），也“基本不要在决策中使用指针算术”（`page-61.txt:46-54`）。
- **AI 训练吞吐**：`--auto_speed` 把 FPS 稳在约 14 以尽量加速又不让 AI 因卡顿变差（`page-27.txt:153`）。
- **渲染侧**：地图等距投影 + 顶点高度 + Gouraud 着色（`page-62.txt:30-42`）；地形贴图 64×64 索引色、按三角形裁切 + dithering（`page-42.txt:153-193`）；玩家色用 `_pc.png` 掩膜在渲染时替换（`page-58.txt:137-139`）；Add-On 上传建议用 spritesheet 减少小文件数量（`page-68.txt:279`）。
- 官网未提供多线程/GPU/对象池等细节，需以源码深访为准（见 §14）。

## 9. 存档、序列化、数据驱动与 Mod

- **存档**：单机/多人均可存读（`page-91.txt:141`）；开发版存档跨版本可能无法读取，建议同版本打完（`page-22.txt:490-494`）；存档默认压缩为 zip，可在 Options→Saving 取消 “Compress widelands datafiles” 以纯目录保存（`page-65.txt:25-29`、`page-30.txt:215`）。
- **回放**：主菜单 “Watch Replay”（`page-15.txt:177`），由 savegame + 命令序列构成，依赖并行模拟确定性（`page-61.txt:42-44`）；回放内带 syncstream 哈希（`page-44.txt:131-133`）；`./widelands --record=desync.rec` 可录制触发 desync 的对局再回放（`page-44.txt:173`）。
- **Lua 持久化**：Eris 序列化全局环境到 `map/globals.dump`，`__persist/__unpersist` 协议 + 序列号重映射（`page-70.txt:65-75`）；协程状态随存档保存（`page-30.txt:528`）。
- **地图与剧本文件**：`.wmf` 是 zip 目录，取消压缩后为纯目录；剧本入口 `scripting/init.lua`（`page-65.txt:23-59`）；地图也可 `--scenario=path/to/map.wmf` 从命令行启动（`page-65.txt:53-57`）；调试版有脚本控制台（F6 于 Wiki 教程 `page-30.txt:886`；Ctrl+Shift+Space 于 Sphinx 文档 `page-64.txt:123`，两者不一致，见 §14）。
- **Add-On 系统**：1.1 起有游戏内 add-on manager（`page-26.txt:143`）；10 类 category：maps / map_generator / campaign / world / win_condition / starting_condition / tribes / script / ui_plugin / theme（`page-26.txt:147-169`、`page-68.txt:22-35`）；目录 `*.wad`，放于 home 下 `addons/`，名称唯一（`page-68.txt:22-26`）；1.3 起支持 `shortcuts.lua` 自定义快捷键（`page-68.txt:202-215`）；上传须用游戏内管理器并以 GPL v2 发布，含代码的 add-on 需审核（`page-26.txt:171-185`、`page-68.txt:270-285`）；官方维护 `sync_safe` 标记与质量评级，默认只显示已验证且质量 Good 以上的（`page-68.txt:56, 241`）；翻译走 Transifex，服务器独立分发 `.mo`（`page-68.txt:257-265`）。世界 add-on 必须含 `editor.lua`（即使不加新单位），随机地图生成器暂不支持 add-on（`page-68.txt:114-122`）。
- **脚本可扩展点**：`data/scripting/win_conditions/*.lua` 风格胜负条件（`page-64.txt:39-102`）；`starting_conditions`（`page-64.txt:37`）；`hooks.custom_statistic`（`page-64.txt:108-119`）；Richtext 系统 `<rt>…</rt>` + `<p>/<font>/<div>/<img>/<link>`（`page-69.txt:21, 57-95`）。

## 10. 表现层与交互/网络

- **UI 控件与快捷键**：游戏内 7 个底部按钮（Options/Statistics/Minimap/Buildhelp/Ware Help/Objectives/Message box，`page-16.txt:175-179`）；buildhelp 用图标区分可建旗/小/中/大建筑/港口/矿（`page-16.txt:235-255`）；经济选项窗口在点击旗子的 “Configure economy” 打开（`page-16.txt:289`）；快捷键表（`page-16.txt:309-345`：Space 建造帮助、C 建筑名、S 统计、M 小地图、N 消息、G 定位、F 切窗口/全屏、Home 回 HQ、Ctrl+0..9 设地标、0..9 跳地标等）。
- **统计系统**：四类统计——General（土地/工人/货物/军力…）、Ware（产量/消耗/经济健康=产−耗/库存）、Building（平均生产率、数量、在建数，可跳转到同类型建筑）、Stock（经济内与仓库内货物/工人数；经济内货物不一定可取用）（`page-16.txt:203-227`、`page-24.txt:267-279`）。
- **教程/战役**：四个教程（基础、军事、航海殖民、经济设置概览，`page-15.txt:191`）；战役按部落解锁（`page-15.txt:219`、`page-22.txt:454-488`）。
- **观战与消息**：观众可看全图与所有建筑内容、可聊天但不能参与（`page-15.txt:237`）；消息盒按类别归档、可定位跳转（`page-16.txt:285`）。
- **网络**：LAN/Direct IP 与 metaserver 大厅（`page-21.txt:187-193`）；昵称冲突自动加数字后缀（`page-21.txt:197`）；密码以 sha1 哈希存储/传输（`page-21.txt:201`）；大厅聊天与 IRC `#widelands` 互通（`page-21.txt:272`）；观众在客户端列表中以不同图标表示（`page-21.txt:328`）；游戏内聊天独立于大厅（`page-21.txt:350-356`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（必做）

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 确定性三要素（种子 RNG + 初始状态 + 命令队列） | 多人/回放/调试的共同地基 | 所有随机走同一可序列化 RNG；逻辑只经命令队列改状态；禁止地址序容器 | `page-61.txt:22-54` | 中：需从第一行代码就约束 |
| 旗—路—搬运工/运力段模型（可聚合化） | 空间布局即物流玩法，瓶颈可见 | 路网为图，边有坡度系数；每边运力=搬运工数；世界模拟可把“每段 1 人”抽象为边容量 | `page-02.txt:137`、`page-17.txt:145`、`page-16.txt:241` | 中 |
| Request/Supply/Transfer 三对象匹配 | 把“谁需要什么”和“谁在运”解耦 | 建筑发 Request（货物/工人/士兵，带数量与品质）；产物注册 Supply；经济层撮合 Transfer 并回调 | `page-38.txt:187-201` | 低 |
| 目标库存（每经济独立）+ 建筑优先级 | 半自治控制的唯一玩家入口，避免微操 | 经济表 `target[ware]`；生产判断“仓库量<目标”；建筑输入上限与优先级；1.0 的“very highest priority”定向供货 | `page-16.txt:289`、`page-23.txt:251-253`、`page-24.txt:209-223` | 低 |
| 工人=仓库工具+请求合成，带经验晋升链 | 让“人”成为产能增长的约束 | 工具齐→在仓库生成工人；经验等级→becomes 下一职业；高级建筑要求高级工人 | `page-24.txt:197-223`、`page-38.txt:201`、`encyclopedia_barbarians.md:115` | 中 |

### Should（应做）

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 持续影响型控制（desired stock / desired garrison）而非即时操作 | 官方设计哲学：guiding 而非 micromanaging | 建筑存“期望值”而非“容量”；优先级排序自动调动 | `page-36.txt:145-238` | 中 |
| 可死锁的循环依赖（新手保护可关） | 制造策略深度与“拆建筑回收”的应急手段 | 明确哪些建筑回收何种材料；允许拆建筑返还货物 | `page-23.txt:189-255` | 低 |
| 军事建筑=领土扩张器（驻军≥1 才占地） | 把军事与经济/物流耦合 | 每座军事建筑有征服半径与驻军上限；兵来自兵营+装备 | `page-24.txt:219, 241-243`、`page-19.txt:146-152` | 中 |
| 四维士兵属性+部落差异表 | 训练有取舍、部落有辨识度 | AT 区间随机、DE 百分比减伤、EV 百分比闪避、HP 上限；数值按部落表 | `page-37.txt:137-189` | 低 |
| 资源=节点上的 (type, capacity, amount) 三字段 + 深度公式 | 低成本表达富矿/深矿 | 12 bit 打包或更宽字段；开采时间 ∝ end²−start²；枯竭后小概率再出 | `page-39.txt:133-167`、`page-23.txt:281-285` | 低 |
| 数据驱动内容包（Lua/JSON）+ 元数据声明（category/requires/version） | Mod 与内容迭代 | `addons` 式 ini + `register/init/postload` 钩子 + 重名策略声明 | `page-68.txt:22-118` | 中 |
| 地理“节点看周围 6 格”的地形判定 | 用少量顶点数据推出可建/可走/可采 | 规则挂在顶点（周围 6 三角），地形仅描述外观与默认资源 | `page-42.txt:213-217` | 低 |

### Nice（可选）

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 协程脚本（`run`/`sleep` + 时间轮唤醒） | 事件触发器写起来像顺序代码 | 脚本任务入命令队列，带唤醒时间；存档一并序列化 | `page-70.txt:27-31`、`page-30.txt:440-476` | 中 |
| AI 参数“DNA”外置为文本并离线变异筛选 | 避免手工调参，可复现 | 每套 AI 参数 4 个整数数组；启动时变异；离线脚本按得分筛选 | `page-27.txt:135-161` | 低 |
| 资源自然动态（种子迁移/动物迁移） | 让生态可恢复、地图有变化 | 概率 ∝ 距离平方倒数；动物逐三角游走带记忆、飞行无视地形 | `page-39.txt:191-207` | 中 |
| 战争迷雾的“unit sighting”压缩更新 | 若将来做 C/S 架构省带宽 | 敌方单位以 18 bit ID + 3 bit 方向更新；离开视野双方自行释放 | `page-45.txt:133-141` | 高 |
| 地图生成器按 `kMapID` 确定性生成 | 联机同图、地图可分享 | 参数→ID；同 ID 必须同图；生成器输入 climate/water/land/wasteland/resource/island 等全局变量 | `page-68.txt:140-170` | 低 |
| 回放 + syncstream 哈希自检 | 回归测试与 desync 定位 | 关键逻辑写同步流→哈希→存回放；不一致即报错 | `page-44.txt:131-157` | 中 |

## 12. 避坑、失败教训与未竟之处

- **不要照抄“指针序”做逻辑**：`std::set<Foo*>` 及指针算术做决策会导致跨机器不一致（`page-61.txt:46-54`）——自研引擎里对应的是“用对象地址/迭代顺序决定随机或优先级”。
- **循环依赖死锁是双刃剑**：Frisians 的 Reed Farm 需要 Reed 才能建、Atlanteans 的蜘蛛布链（spidercloth→spider silk→corn→farm 需要 spidercloth）、Amazons 的 rubber/rope 互锁——官网 Tips 页给出的唯一解法是“拆建筑回收材料，并确保回收物送到正确的工地”（`page-23.txt:189-255`）。对自研的启示：新手教程/开局资源包必须覆盖“启动闭环”；或提供“回收/熔毁”通用兜底。
- **“无库存”是高手玩法而非默认**：官方明确“Every ware that lies in your warehouses is wasted” 是误解；有库存才能平滑波动与防死锁（`page-23.txt:257-267`）。
- **生产建筑输入储量过大导致“富者愈富”**：离源近/快的消费者会囤积原料，导致远处建筑缺料；应降低所有消费者的本地储量再调优先级（`page-23.txt:271-277`）。
- **Lua 协程不 sleep 会卡死**、协程状态随存档固化导致改脚本后旧档无效（`page-30.txt:470-476, 528-530`）；**Lua 做重计算太慢**（`page-28.txt:137`）。
- **被否决/未实现的蓝图**：GarrisonOnAttackables（`page-40.txt:127`）；ClientServerDesign（`page-45`）；AiLuaFramework（`page-28`）；BlueprintSoldiersNotFromWarehouse 曾被标记 archived（`page-55`），但后续 Build 20 实际加入了 Barracks 征兵（`page-24.txt:207`、`page-56.txt:141`）——说明“archived 蓝图”不等于永久否决。
- **文档过时与自相矛盾**：Wiki 多页带 `Outdated`（`page-15/16/18/22/31-37` 等）；游戏内/文档快捷键不一致（F6 vs Ctrl+Shift+Space）；`page-15.txt:241` 玩家设置仍只列三个部落（缺 Frisians/Amazons）；`page-24.txt:207` 说士兵在兵营征募，而同页 FAQ 其余段落仍写“在仓库生成”；`page-22.txt:322` 自认开局条件段过时；`page-19.txt:160` 写着 “Rev 5269” 的古老版本号。→ 自研项目应把“规则文档与实现一致性检查”纳入 CI。
- **AI 的“训练”只是离线筛选**：不要误以为游戏内会实时学习（`page-27.txt:157`）。
- **不要照抄 Widelands 的体量**：242 座建筑/219 种货物/161 条工人记录（`encyclopedia.json`），对 WorldBox-like 过重；应保留机制骨架，数据表另建。

## 13. 关键源码导读路径（网页锚点版）

> 网页调研没有源码行号，这里给出“网页快照:行号”的导读顺序，便于回查原文；括号内为对应源码线索（来自页面自述）。

1. `page-02.txt:133-143` — Description：玩法三原则（道路核心、委派、可扩展）。
2. `page-09.txt:183-400` — TheTribes：五部落经济难度/特长/弱点对比表。
3. `page-12.txt:175-181` — Atlanteans 经济细节（矿半径 5 格、3 矿工、食物配比公式）。
4. `page-17.txt:145` + `page-16.txt:235-255, 285-289` — 道路坡度、旗/路段、经济选项。
5. `page-38.txt:187-201` — Request/Supply/Transfer 生命周期、`becomes()`、`minQos`（对应 `WareInstance`/`Transfer`/`WaresQueue`）。
6. `page-24.txt:197-233` — 工人合成、工具需求、运输拥堵对策。
7. `page-37.txt:137-189` — 士兵四维属性与战斗算例（数值表在 `SoldierLevels` 图）。
8. `page-19.txt:137-168` — 征兵、训练营容量与“造新兵”规则。
9. `page-61.txt:22-54` — 并行模拟三要素与 `std::set<Foo*>` 禁令（对应 `Cmd_Queue`、`syncstream`）。
10. `page-44.txt:131-173` — syncstream 格式与 `--record=desync.rec`（对应 `src/game.cc`、`queue_cmd_ids.h`、`Cmd_Act`）。
11. `page-70.txt:27-75` — `Cmd_LuaScript`/`Cmd_LuaCoroutine`、Luna 类、Eris 持久化 `globals.dump`（对应 `scripting/scripting.h`、`scripting/luna*`）。
12. `page-64.txt:39-119` — 胜负条件 Lua 模板、`hooks.custom_statistic`。
13. `page-68.txt:21-170` — Add-On 结构、`addons` ini、地图生成器全局变量。
14. `page-39.txt:133-167` — 三角形 12-bit 资源模型与挖掘时间公式。
15. `page-62.txt:19-62` — 地图几何（环面、顶点/三角形、投影角度、拾取判据）。
16. `page-36.txt:145-238` — StockLevels 蓝图：期望库存优先级与持续影响哲学。
17. `page-27.txt:135-161` — AI DNA（`wai` 文件）与 `--ai_training`/`--auto_speed`。
18. `page-23.txt:189-285` — 死锁与对策、矿井/水井枯竭概率。
19. `encyclopedia_barbarians.md:19-54` — 建筑成本/产出/存储样例（Barracks、Training Camp、Deep/Deeper Mine）。
20. `page-91.txt:133-153` — 项目现状特性清单与版本史。

## 14. 局限与未验证项

- **未抓到的页面**：抓取窗口 17:10–17:17（UTC+8）之后站点 TLS 握手持续失败，导致 ① 单建筑/货物/工人详情页（例 `/encyclopedia/barbarians/buildings/barbarians_lumberjacks_hut/`，计划 page-94）未抓取，因此**工作面积、工人数、生产程序循环时间、建造时间**等字段缺失；② `/docs/wl/` 自动生成的 Lua API 逐类页（`autogen_*`，`page-66.txt` 只抓到目录）；③ 论坛帖、`/maps/`、`/changelog/`、`/developers/`、战役剧情页（`BarbarianStory*` 等）、经济网络图 PDF（`/wlmedia/wlhelp/network_graphs/*.pdf`）。详见 `web_refs/w04-widelands-site/INDEX.md` 的失败记录。
- **站点不可达期间的如实登记**：`/wiki/The%20Tribes/` 是空页（正文 “This article does not exist”，`page-04.txt:117`）；`/wiki/The%20Sumatrans%20Tribe/` 返回 HTTP 410 Gone（Add-On 部落，未抓）。
- **文档与实现可能不一致**：Wiki 多页自标 `Outdated`（`page-15/16/18/22/31-37/52-54/56`）；快捷键 F6 与 Ctrl+Shift+Space 不一致（`page-30.txt:886` vs `page-64.txt:123`）；`page-15.txt:241` 仍只列三部落；`page-24.txt:207`（兵营征兵）与同页旧表述（仓库生成）并存；`page-19.txt:160` 的 Rev 5269 为极旧版本。这些均需回源码深访 `reports/13-widelands/` 核对。
- **未覆盖的设计领域**：主循环 tick 频率与分频更新、寻路算法（A*/流场）、线程模型、对象池、存档二进制格式与版本迁移细节、网络协议包格式（除 `unit sighting` 估算与 syncstream 样例）、AI 决策树/规则细节——官网均未展开，属源码深访范围。
- **推断项**：§1.3 的“典型数据流”与 §11 的“适配代价”为本报告 `[归纳]`/`[推断]`，非官网原文；`encyclopedia/*.md` 的“类型”列由 HTML 行 class `type-W/P/M/T` 映射而来（Market 的 class 为小写 `m`，本报告归入“其他”）。
- **反爬与可复现性**：本报告所有页面依赖 Anubis PoW 解题器抓取（`tools/wl_fetch.py`，见 `notes/implemented/process/2026-12-17-anubis-pow-fetch-pipeline.md`）；若站点策略变化，重抓可能失败。快照为抓取时刻内容，官网后续改版不在本报告范围内。
