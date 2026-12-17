# w04-widelands-site 逐页阅读日志（READING_LOG）

- 说明：共 92 个快照页面（`web_refs/w04-widelands-site/page-NN.html` + `page-NN.txt`），每页一行；行号锚点均指 `page-NN.txt`。抓取时间 2026-12-17 17:10–17:17（UTC+8）。
- 状态：精读 = 正文逐段阅读并写入报告；结构化 = 由 `tools/extract_ency_html.py` 解析为 `encyclopedia/encyclopedia_<tribe>.md` 并抽查；浏览 = 只读标题/目录用于索引；登记 = 失败或空页。

| # | 页面（URL 路径） | 状态 | 内容摘要 |
|---|---|---|---|
| 01 | `/` | 精读 | 官网首页：定位（开源 RTS、受 Settlers II 启发）、1.3.1 发布新闻、站点导航 |
| 02 | `/wiki/Description/` | 精读 | 玩法三原则：道路-搬运工核心、委派而非微操（居民数千）、可扩展性 |
| 03 | `/wiki/Game%20Manual/` | 精读 | 游戏手册索引：教程、基础/局内帮助、经济/军事、部落页、多人、FAQ |
| 04 | `/wiki/The%20Tribes/` | 登记 | 空页（“This article does not exist”），记录为失败链接 |
| 05 | `/wiki/Creating%20Game%20Content/` | 精读 | 内容创作入口：地图编辑器、GameCustomizing、Lua 脚本、战役、Add-On |
| 06 | `/encyclopedia/` | 精读 | 百科索引：5 部落 × 建筑/货物/工人 + 经济网络 PDF/GIF |
| 07 | `/documentation/` | 精读 | Sphinx 开发文档目录：Parallel Simulation、Map Geometry、Lua Scripting、Add-Ons |
| 08 | `/wiki/list/` | 浏览 | Wiki 全部页面清单（用于选题与查漏） |
| 09 | `/wiki/TheTribes/` | 精读 | 五部落对比表（经济难度、特长、弱点、位置、战役）+ Europeans/Sumatrans Add-On 部落 |
| 10 | `/wiki/BarbariansPage/` | 精读 | 野蛮人：历史、经济网络说明、Ranger/Gamekeeper 不直接产货、兵种合成示例 |
| 11 | `/wiki/EmpirePage/` | 精读 | 帝国：历史、经济网络、Forester 说明、帝国士兵需木矛+头盔 |
| 12 | `/wiki/AtlanteansPage/` | 精读 | 亚特兰蒂斯：工人无需经验/成本高、矿半径 5 格 3 矿工、食物配比公式、无酒馆 |
| 13 | `/wiki/AmazonsPage/` | 精读 | 亚马逊（重定向自 The Amazons Tribe）：铁木/轻木/橡胶/绳索、无金属冶炼、可再生资源观 |
| 14 | `/wiki/FrisiansPage/` | 精读 | 弗里斯兰：复杂经济、循环依赖死锁、木炭/回收、frisians-economy-ultra.wad |
| 15 | `/wiki/GameHelpbasicInterface/` | 精读 | 主菜单/单人/多人/重放/观众/队伍/共享王国/设置（部分 Outdated） |
| 16 | `/wiki/GameHelpInGame/` | 精读 | 局内 UI：七按钮、四类统计、Buildhelp 图标、经济选项、地质学家、快捷键 |
| 17 | `/wiki/GameHelpquickstart/` | 精读 | 快速上手：道路坡度三档、每段一搬运工、地质学家标记颜色、经济系统/军事入口 |
| 18 | `/wiki/GameHelpbuildingANewEconomy/` | 精读 | 两种开局策略（King of the Hill / 激进扩张），Outdated |
| 19 | `/wiki/GameHelpmilitaryAndWarfare/` | 精读 | 军事建筑与士兵上限（+N）、训练营容量与造新兵、进攻发起 |
| 20 | `/wiki/Naval%20Warfare%20Quickstart%20Guide/` | 精读 | 1.2 实验性海战：战舰 Refit、载兵、舰战、入侵港口、armadas、fleet target |
| 21 | `/wiki/GameHelpMultiplayer/` | 精读 | 多人：metaserver/LAN、端口 7394-7396、P2P 传图、观众、desync 说明 |
| 22 | `/wiki/GameHelpSinglePlayer/` | 精读 | 单人：AI 类型、部落、队伍、开局条件、胜利条件与积分表、战役、读档（Outdated） |
| 23 | `/wiki/Tips%20and%20Tricks/` | 精读 | 死锁与解法、库存策略、输入储量、矿井/水井枯竭概率、便宜练兵、森林墙 |
| 24 | `/wiki/WidelandsFaqPlaying/` | 精读 | 玩法 FAQ：缺货/缺工人原因、地质学家 15 点、资源量 20/50、可攻击建筑、运输拥堵 |
| 25 | `/wiki/GameCustomizing/` | 精读 | 自定义入口：生产建筑程序参考、工人程序、Lua 脚本文档 |
| 26 | `/wiki/Add-Ons/` | 精读 | Add-On 管理器（1.1 起）、10 类 category、上传需另设密码、审核 |
| 27 | `/wiki/Ai%20Training/` | 精读 | AI 遗传式训练：wai 文件（4 整数数组）、--ai_training、--auto_speed（~14 FPS） |
| 28 | `/wiki/AiLuaFramework/` | 精读 | Lua AI 蓝图（Outdated）：Lua 太慢，仅适合做主循环壳 |
| 29 | `/wiki/LuaScripting/` | 精读 | Lua 用途：剧本、初始条件、胜利条件；文档在 /docs/wl/ 由源码生成 |
| 30 | `/wiki/Scenario%20Tutorial/` | 精读 | 剧本教程：init.lua/starting_conditions.lua/mission_thread.lua、协程 run/sleep、set_wares/set_soldiers、F6 控制台 |
| 31 | `/wiki/EditorHelpHelp/` | 浏览 | 编辑器底部菜单九按钮与快捷键（Outdated） |
| 32 | `/wiki/EditorHelp/` | 浏览 | 编辑器入口：New/Random/Load/Continue Editing（Outdated） |
| 33 | `/wiki/EditorHelpMainMenu/` | 精读 | 编辑器主菜单：地图尺寸 64-512 步长 16、随机地图参数、Map Options（Outdated） |
| 34 | `/wiki/EditorHelpToolMenu/` | 精读 | 编辑器工具：Height/Noise Height/Terrain/Immovable/Animals/Resources/Port space（Outdated） |
| 35 | `/wiki/EditorHelpPlayerOptions/` | 浏览 | 编辑器玩家选项：数量、名字、部落、起始点（Outdated） |
| 36 | `/wiki/StockLevels/` | 精读 | 蓝图：期望库存（desired stock）替代容量，持续影响哲学，军事优先级与限制（Outdated） |
| 37 | `/wiki/SoldierLevels/` | 精读 | 士兵四维等级 AT/DE/EV/HP 与战斗算例、部落差异（Outdated，缺 Frisians/Amazons） |
| 38 | `/wiki/WorkerDistribution/` | 精读 | 蓝图：Economy 层全局工人/士兵平衡算法、Request/Supply/Transfer 生命周期、minQos、becomes() |
| 39 | `/wiki/ResourceMining/` | 精读 | 蓝图：12 bit/三角形资源、360360 深度刻度、挖掘时间 ∝ end²−start²、迁移模型（archived） |
| 40 | `/wiki/GarrisonOnAttackables/` | 精读 | 蓝图（决定不实现）：可攻击建筑 garrison 最低驻军与失地计时 |
| 41 | `/wiki/GenericMovementSuggestions/` | 浏览 | 通用/职业/部落动作清单（archived，美术向） |
| 42 | `/wiki/HelpTerrains/` | 精读 | 地形实现：64×64 索引色贴图、三角裁切、dithering、动画、节点 6 地形判定规则 |
| 43 | `/wiki/Terminology%20Correspondence%20Table/` | 精读 | 旧称→新称对照表；未来术语 Barracks（Casern）、Garrison |
| 44 | `/wiki/DebuggingDesyncs/` | 精读 | desync 调试：syncstream 哈希、样例格式、--record=desync.rec、diff 日志 |
| 45 | `/wiki/ClientServerDesign/` | 精读 | 蓝图（archived）：C/S 架构 unit sighting 24 bit 带宽估算 |
| 46 | `/wiki/SeafaringImplementation/` | 精读 | 航海蓝图：划艇水运/探险/殖民/海上进攻、美术规格、实施状态 |
| 47 | `/wiki/RegressionTests/` | 精读 | 回归测试：codecheck、regression_test.py、--fail-on-lua-error、lua_testsuite.wmf |
| 48 | `/wiki/StatisticsSavedOnMetaServer/` | 精读 | 蓝图：对局统计上报 metaserver、积分计算公式（30 分钟门槛、x² 联盟加成） |
| 49 | `/wiki/AboutSourceCodeDocumentation/` | 浏览 | 代码文档规范：Doxygen、Lua 文档用 Sphinx 从 .cc 提取 |
| 50 | `/wiki/Development/` | 精读 | 开发者入口：程序/内容创作者页面清单（含多份草案） |
| 51 | `/wiki/DevelopmentgameContent/` | 浏览 | 内容开发索引：部落与剧情页（含 Northmen 旧称） |
| 52 | `/wiki/BlueprintFreshMeat/` | 精读 | 蓝图（Outdated）：肉/鱼差异化、meat2 大动物、渔夫产出与每小时产量、water works |
| 53 | `/wiki/BlueprintRegions/` | 精读 | 蓝图（Outdated）：编辑器/游戏区域（regions）与 Lua 集成、editor_*.lua |
| 54 | `/wiki/BlueprintMenus/` | 精读 | 蓝图（Outdated）：货物/工人/建筑菜单六主题分类（已实现） |
| 55 | `/wiki/BlueprintSoldiersNotFromWarehouse/` | 精读 | 蓝图（archived）：士兵改由兵营（casern）征募（后被 Build 20 实现） |
| 56 | `/wiki/RoadMap/` | 精读 | 路线图（Outdated）：Build 20 计划（缩放、Barracks、Trading 推迟到 21） |
| 57 | `/wiki/AboutAudio/` | 浏览 | 音频规范：Ogg、码率、音乐命名（intro/menu/ingame_xx）、音效同步 |
| 58 | `/wiki/AboutColors/` | 精读 | 玩家色：_pc.png 掩膜在渲染时替换 |
| 59 | `/wiki/Dither_Layers/` | 浏览 | 各出货地形与 Add-On 的 dither_layer 数值表 |
| 60 | `/wiki/WidelandsGoingCMake/` | 浏览 | SCons→CMake 迁移历史记录（不再维护） |
| 61 | `/documentation/development/` | 精读 | 并行模拟三要素（种子 RNG/初始条件/Cmd_Queue）、禁用 std::set<Foo*> |
| 62 | `/documentation/geometry/` | 精读 | 地图几何：环面三角形网格、顶点表示、arccos(1/√3) 视角、Gouraud、拾取判据、区域 |
| 63 | `/documentation/lua_index/` | 浏览 | Lua 文档目录：Introduction/tutorial/reference/core/map_objects/themes/auxiliary/roadmap/add-ons/richtext/implementation |
| 64 | `/documentation/introduction/` | 精读 | Lua 用于剧本/初始条件/胜利条件；win condition 示例（Harvest logs）；hooks.custom_statistic；调试控制台 |
| 65 | `/documentation/tutorial/` | 精读 | Sphinx 教程：.wmf 目录结构、scripting/init.lua、Hello World、Lua 基础与调用约定 |
| 66 | `/documentation/reference/` | 浏览 | 脚本参考目录：wl.bases/editor/game/map/ui、Programs（Production Sites/Workers）、Auxiliary |
| 67 | `/documentation/roadmap/` | 精读 | Lua API 未实现清单（construction sites、busy roads、forbid worker types、bobs） |
| 68 | `/documentation/add-ons/` | 精读 | Add-On 规范：*.wad、addons ini、10 类、tribes/world/script/maps/map_generator/campaign/win/starting/ui_plugin/theme、快捷键、验证、国际化、上传 |
| 69 | `/documentation/wlrichtext/` | 精读 | 富文本系统 <rt>…</rt> 与标签、Lua 便捷函数 |
| 70 | `/documentation/implementation/` | 精读 | Lua 实现：Cmd_LuaScript/Cmd_LuaCoroutine、Luna 类、Eris 持久化 globals.dump |
| 71 | `/encyclopedia/barbarians/buildings/` | 结构化 | 野蛮人建筑百科（51 条：内部名/成本/产出/存储） |
| 72 | `/encyclopedia/barbarians/wares/` | 结构化 | 野蛮人货物百科（40 条：生产建筑/工人） |
| 73 | `/encyclopedia/barbarians/workers/` | 结构化 | 野蛮人工人百科（33 条：工作地/晋升） |
| 74 | `/encyclopedia/empire/buildings/` | 结构化 | 帝国建筑百科（52 条） |
| 75 | `/encyclopedia/empire/wares/` | 结构化 | 帝国货物百科（44 条） |
| 76 | `/encyclopedia/empire/workers/` | 结构化 | 帝国工人百科（34 条） |
| 77 | `/encyclopedia/atlanteans/buildings/` | 结构化 | 亚特兰蒂斯建筑百科（42 条） |
| 78 | `/encyclopedia/atlanteans/wares/` | 结构化 | 亚特兰蒂斯货物百科（44 条） |
| 79 | `/encyclopedia/atlanteans/workers/` | 结构化 | 亚特兰蒂斯工人百科（31 条） |
| 80 | `/encyclopedia/frisians/buildings/` | 结构化 | 弗里斯兰建筑百科（57 条） |
| 81 | `/encyclopedia/frisians/wares/` | 结构化 | 弗里斯兰货物百科（50 条） |
| 82 | `/encyclopedia/frisians/workers/` | 结构化 | 弗里斯兰工人百科（37 条） |
| 83 | `/encyclopedia/amazons/buildings/` | 结构化 | 亚马逊建筑百科（40 条） |
| 84 | `/encyclopedia/amazons/wares/` | 结构化 | 亚马逊货物百科（41 条） |
| 85 | `/encyclopedia/amazons/workers/` | 结构化 | 亚马逊工人百科（26 条） |
| 86 | `/wiki/The%20Amazons%20Tribe/` | 浏览 | 亚马逊部落页（与 AmazonsPage 同内容，无重定向提示） |
| 87 | `/wiki/The%20Barbarians%20Tribe/` | 浏览 | 野蛮人部落页（重定向别名，同 BarbariansPage） |
| 88 | `/wiki/The%20Empire%20Tribe/` | 浏览 | 帝国部落页（重定向别名，同 EmpirePage） |
| 89 | `/wiki/The%20Atlanteans%20Tribe/` | 浏览 | 亚特兰蒂斯部落页（重定向别名，同 AtlanteansPage） |
| 90 | `/wiki/The%20Frisians%20Tribe/` | 浏览 | 弗里斯兰部落页（重定向别名，同 FrisiansPage） |
| 91 | `/wiki/The%20Widelands%20Project/` | 精读 | 项目现状：GPL、SDL、四世界、五部落、航海、编辑器、Add-On；2021-06 首个稳定版 |
| 92 | `/wiki/The%20Europeans%20Tribe/` | 浏览 | Europeans Add-On 部落（1.1+，需 europeans_tribe.wad），未完成 |

## 统计

- 总页数：92；精读 58 页；登记 1 页；浏览 18 页；结构化 15 页
- 失败/空页：page-04（`/wiki/The%20Tribes/` 空页）；计划中的 page-93（Sumatrans 部落页，HTTP 410）与 page-94（百科单建筑详情页样例，站点 TLS 失败）未保存，详见 `web_refs/w04-widelands-site/INDEX.md`。
- 未抓取但已知存在的页面类别：论坛 `/forum/`、新闻归档 `/news/`、地图库 `/maps/`、更新日志 `/changelog/`、开发者列表 `/developers/`、战役剧情 `BarbarianStory*`/`EmpireStory*`/`AtlanteanStory`/`FrisiansStory`、`/docs/wl/` 自动生成 Lua API 逐类页、`/wlmedia/wlhelp/network_graphs/*.pdf`、Wiki 其余蓝图（AboutBattle、LandUsagePlans、AiImprovements、EditorPlans、ImmovableProgramReference 等，`page-50.txt` 有链接）。
- 结构化产物：`reports/w04-widelands-site/encyclopedia/encyclopedia_{barbarians,empire,atlanteans,frisians,amazons}.md` 与 `encyclopedia.json`（242 建筑 / 219 货物 / 161 工人）。
