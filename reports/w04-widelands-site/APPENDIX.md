# w04-widelands-site 附录（APPENDIX）

> 速查表 + 证据锚点索引 + 未验证项。锚点约定：`page-NN.txt:行号` 指 `web_refs/w04-widelands-site/page-NN.txt`；`encyclopedia_<tribe>.md:行号` 指 `reports/w04-widelands-site/encyclopedia/encyclopedia_<tribe>.md`。所有事实来自 2026-12-17 抓取的官网快照（92 页）。

## A. 官网端点 / 页面地图速查表

| 区块 | URL 模式 | 用途 | 本地快照 |
|---|---|---|---|
| 首页/新闻 | `/`、`/news/` | 版本公告、站点状态 | `page-01` |
| 官方 Wiki | `/wiki/<PageName>/` | 玩法手册、FAQ、蓝图、开发笔记 | `page-02..05, 08..60, 86..92` |
| Wiki 全部页面 | `/wiki/list/` | 页面清单（选题/查漏） | `page-08` |
| 百科索引 | `/encyclopedia/` | 5 部落入口 + 经济网络 PDF/GIF | `page-06` |
| 百科列表 | `/encyclopedia/<tribe>/{buildings,wares,workers}/` | 带内部名的结构化列表 | `page-71..85` |
| 百科详情 | `/encyclopedia/<tribe>/buildings/<internal>/`（同类 wares/workers） | 单条目详情（**未抓**，见 §G） | — |
| 开发文档 | `/documentation/` | Sphinx 索引 | `page-07` |
| 开发文档子页 | `/documentation/{development,geometry,lua_index,introduction,tutorial,reference,roadmap,add-ons,wlrichtext,implementation}/` | 并行模拟、地图几何、Lua、Add-On 规范 | `page-61..70` |
| Lua API 自动生成 | `/docs/wl/lua_index/`、`/docs/wl/autogen_*/` | API 逐类文档（只抓了目录 `page-66`） | — |
| 媒体/经济图 | `/wlmedia/wlhelp/network_graphs/<tribe>/<tribe>.pdf` | 经济网络图（未抓） | — |
| 论坛/地图库/日志 | `/forum/`、`/maps/`、`/changelog/`、`/developers/` | 社区与版本（未抓） | — |
| 反爬 | `/.within.website/x/cmd/anubis/api/pass-challenge` | Anubis v1.29 PoW 验证端点（GET: id/response/nonce/redir/elapsedTime） | `_anubis-main.mjs`、`_anubis-sha256.mjs` |

## B. Lua API / 对象模型速查表（来自页面引用，非完整 API）

| 符号 | 类型 | 语义 | 页面锚点 |
|---|---|---|---|
| `wl.Game()` | 全局函数 | 取当前游戏对象（`players`、`map`） | `page-30.txt:239`、`page-64.txt:67` |
| `wl.map.Map` | 类 | `width`、`get_field(x,y)`、`player_slots[]` | `page-30.txt:239-241`、`page-66.txt:65` |
| `Field` | 类 | `owner`（归属玩家）、`immovable`（其上建筑/物体） | `page-30.txt:456-466`、`page-64.txt:77-79` |
| `wl.game.Player` | 类 | `number`、`name`、`sees_field(f)`、`place_building(name, field, …)`、`place_flag`、`message_box()`、`send_to_inbox()` | `page-30.txt:277`、`page-70.txt:49-52` |
| `PlayerBase.place_building()` | 方法 | 按内部名放置建筑并返回建筑对象 | `page-30.txt:277` |
| `HasWares` | 混入类 | `set_wares(name,n)` / `set_wares{log=5,…}` / `get_wares(name)` | `page-30.txt:304-319`、`page-64.txt:78` |
| `HasWorkers` | 混入类 | `set_workers{empire_builder=5,…}` | `page-30.txt:323-329` |
| `HasSoldiers` | 混入类 | `set_soldiers({0,0,0,0}, 45)`（四个等级 + 数量） | `page-30.txt:331-333` |
| `run(fn)` / `sleep(ms)` / `wake_me()` | 辅助脚本 | 启动协程 / 挂起毫秒 / 唤醒 | `page-30.txt:466-470`、`page-66.txt:181-185` |
| `include("scripting/…lua")` / `include("map:scripting/…lua")` | 全局函数 | 引入官方脚本 / 地图内脚本 | `page-30.txt:227-232, 260` |
| `campaign_message_box{title=,body=}` | 辅助脚本 | 战役消息框；`p()`/`li()` 富文本函数 | `page-30.txt:365` |
| `hooks.custom_statistic` | 钩子 | 向统计菜单注册自定义统计（name/pic/calculator） | `page-64.txt:108-119` |
| `push_textdomain()` / `_()` / `ngettext()` / `pgettext()` | 全局函数 | 本地化 | `page-64.txt:45-50`、`page-66.txt:23-52` |
| `ticks()` / `get_build_id()` / `play_sound()` | 全局函数 | 时间/版本/音效 | `page-66.txt:40-52` |
| `wl.bases` / `wl.editor` / `wl.game` / `wl.map` / `wl.ui` / `styles` | 模块 | 建筑基类 / 编辑器 / 游戏 / 地图 / UI / 样式 | `page-66.txt:53-79` |
| 胜负条件表 | 数据 | `{name, description, peaceful_mode_allowed, func}` | `page-64.txt:59-102` |
| 地图生成器全局变量 | 数据 | `kClimate/kResourceAmount/kWater/kLand/kWasteland/kIslandMode/kRandomNumber/kMapID` | `page-68.txt:145-166` |

## C. 经济/物流规则速查表

| 规则 | 内容 | 页面锚点 |
|---|---|---|
| 路段与搬运工 | 相邻旗之间为路段，每段 1 名搬运工；段数越多运力越大 | `page-16.txt:241`、`page-17.txt:145` |
| 道路坡度 | 绿=平、黄=陡、红=很陡，影响搬运速度 | `page-17.txt:145` |
| 路网前提 | 所有建筑（含在建）必须接入路网；建路需点旗→Build Road | `page-17.txt:145` |
| 旗距建议 | 每 2 个坐标一个旗；HQ/仓库最好 5 条路（至少 3 条） | `page-24.txt:227` |
| 运输加强 | 牛（Barbarians）/驴（Empire）/马（Atlanteans）；船可能快于陆运 | `page-24.txt:227` |
| 无需道路的建筑 | 护林员/巡林员、鱼苗场、猎场看守等运转后不需要道路 | `page-24.txt:227`、`page-10.txt:185`、`page-11.txt:191` |
| Request/Supply/Transfer | 建筑 `Request` → 产物 `Supply` → 匹配建 `Transfer` → 运达回调 `WaresQueue` | `page-38.txt:187-197` |
| 目标库存 | 每独立路网一张表；仓库量 < 目标 → 继续生产；> 目标 → 停工 | `page-16.txt:289`、`page-24.txt:209` |
| 定向供货（1.0+） | 给目标建筑设该货物的“very highest priority” | `page-23.txt:251` |
| 输入储量上限 | 生产建筑本地输入储量可降到 0 释放原料；储量大→近源建筑囤货 | `page-23.txt:253, 271-277` |
| 工人生成 | 仓库工具齐 + 存在请求 → 在仓库生成工人；人无限、工具是货物 | `page-24.txt:201` |
| 工人晋升 | 经验等级达阈值 `becomes()` 下一职业；高级建筑需高级工人 | `page-38.txt:201`、`page-24.txt:213` |
| 士兵征募 | Build 20 起在 Barracks 征募（武器/护甲见 §D） | `page-24.txt:207` |
| 地质学家 | 基旗周围 5 节点内最多随机探查 15 个点；需旗已连路 | `page-24.txt:251`、`page-17.txt:153` |
| 资源量 | 矿石/鱼 max 20、水 max 50；“some”≤半、“a lot”>半 | `page-24.txt:255` |
| 枯竭矿井 | 仍有 5–10% 概率再出；水井 65% | `page-23.txt:281-285` |
| 拆建筑回收 | 死锁通用解法：拆建筑拿回材料并送往目标工地 | `page-23.txt:213-233` |
| 效率/库存 | “无库存”= 仓库货物都被加工；默认有库存更稳 | `page-23.txt:259-267` |

## D. 部落速查表

| 部落 | 经济难度/发力 | 特长 | 弱点 | 士兵装备 | 训练建筑 | 矿 | 特色机制 |
|---|---|---|---|---|---|---|---|
| Barbarians | Easy / 前期（`page-09.txt:221-225`） | 最快伐木工、新兵征募快 | 多建筑需升级、多工人需经验、耗木 | 斧（`page-19.txt:140`） | Battle Arena、Training Camp | Coal/Gold/Granite/Iron + Deep/Deeper | 3 级矿升级；Gamekeeper/Ranger 补充猎物/树 |
| Empire | Very easy / 中后期（`page-09.txt:183-205`） | 大理石/木料、后期强 | 耗大理石、耗木 | 木矛+头盔（`page-19.txt:142`） | Arena、Training Camp、Colosseum | Coal/Gold/Iron/Marble + Deep | Arena→Colosseum 升级便宜练 Evade（`page-23.txt:293-299`） |
| Atlanteans | Medium（`page-09.txt:263-267`） | 矿半径大、工人无需经验、少一级训练 | 鱼与海岸依赖 | 轻三叉戟+战袍（`page-19.txt:144`） | Dungeon、Labyrinth | Coal/Gold/Iron/Crystal（4 座，半径 5 格、3 矿工） | 无酒馆；矿工直接吃面包+熏鱼/肉（`page-12.txt:179-181`） |
| Frisians | Hard / 后期（`page-09.txt:299-303`） | 填海造陆（Diker）、训练场废料回收 | 建筑多、建造慢、易死锁 | 短剑+毛皮衣（`page-24.txt:207`） | Training Camp、Training Arena | Coal/Gold/Iron/Rock + Deep | Recycling Center 回收旧武器→毛/金/铁（`encyclopedia_frisians.md:34`） |
| Amazons | Medium（`page-09.txt:345-359`） | 不需煤铁、园艺中心改良土壤 | 需海岸、需大量森林空间、耗木、部分建筑慢 | 木/石尖矛+木甲（`page-19.txt:140-144` 未列，见百科） | Warriors' Gathering、Training Glade | Gold Digger Dwelling、Stone Mine | 铁木/轻木/橡胶/绳索；可再生资源观（`page-13.txt:161`） |

士兵装备补充：Amazons 征募装备见百科货物表（`spear_stone_tipped`/`spear_hardened` 等）与 Training Glade 存储列表（`encyclopedia_amazons.md:44` 附近）；页面 `page-24.txt:207` 只列四族，属 Wiki 滞后。

## E. 建筑/货物/工人数据样例（百科结构化，全部见 `encyclopedia/`）

| 部落 | 建筑 | 内部名 | 分组 | 成本 | 产出 | 存储 | 锚点 |
|---|---|---|---|---|---|---|---|
| Barbarians | Barracks | `barbarians_barracks` | Medium | 2 granite, 4 grout, 4 log, 1 reed | `barbarians_soldier` | 8 ax | `encyclopedia_barbarians.md:19` |
| Barbarians | Training Camp | `barbarians_trainingcamp` | Big | 4 gold, 4 granite, 6 grout, 6 log, 3 reed | `barbarians_soldier` | 2×各高级斧/头盔, 10 bread, 6 fish, 6 meat | `encyclopedia_barbarians.md:44` |
| Barbarians | Coal Mine → Deep → Deeper | `barbarians_coalmine{,_deep,_deeper}` | Mines / Enhanced | 2 granite, 4 log（基础） | coal | 6 ration → 6 snack → 6 meal | `encyclopedia_barbarians.md:51, 54` |
| Barbarians | Port | `barbarians_port` | Ports | 3 blackwood, 2 gold, 5 granite, 2 grout, 2 iron, 3 log, 4 reed | — | — | `encyclopedia_barbarians.md`（Ports 行） |
| Empire | Marble Mine | `empire_marblemine` | Mines | 4 log, 2 planks | granite, marble | 6 ration, 6 wine | `encyclopedia_empire.md` |
| Atlanteans | Spider Farm | `atlanteans_spiderfarm` | Big | 2 granite, 2 log, 2 planks | `spider_silk` | 7 corn, 7 water | `encyclopedia_atlanteans.md:42` |
| Frisians | Recycling Center | `frisians_recycling_center` | Medium | 3 brick, 2 granite, 2 log, 2 reed | fur, gold, iron | 8 coal, 8 old fur garment, 8 scrap iron, 8 mixed scrap | `encyclopedia_frisians.md:34` |
| Amazons | Gardening Center | `amazons_gardening_center` | Medium | 2 granite, 4 log, 2 rope | — | 3 coal, 3 fish | `encyclopedia_amazons.md:26` |

工人晋升样例：Barbarians `Blacksmith`(exp 12)→`Master Blacksmith`、`Miner`(19)→`Chief Miner`、`Chief Miner`(28)→`Master Miner`（`encyclopedia_barbarians.md:107-115`）；Frisians `Baker`(13)、`Blacksmith`(18)、`Brewer`(15)、`Miner`(26)、`Seamstress`(14)（`encyclopedia_frisians.md:120-157`）；Amazons `Jungle Preserver`(13)、`Woodcutter`(15)（`encyclopedia_amazons.md:94-119`）；Empire `Miner`(19)→`Master Miner`；Atlanteans 无晋升。

## F. 规则/数值速查表（其他）

| 主题 | 规则/数值 | 锚点 |
|---|---|---|
| 士兵四维 | AT（区间随机伤害）、DE（%减伤）、EV（%闪避）、HP（最大血量） | `page-37.txt:137-157` |
| 战斗顺序 | 进攻方先手，交替直到一方 HP=0；`round_downwards(AT × (1−DE%))` | `page-37.txt:167-181` |
| 等级部落差异 | EV2：野蛮人 55%、亚特兰蒂斯人 64% | `page-37.txt:187` |
| 军事建筑上限 | 可调低不可为 0；显示 “Fortress 5 Soldiers (+3)” | `page-19.txt:146-152` |
| 训练营造新兵 | 容量 12、库存仅 10 → 新征 2 | `page-19.txt:154-162` |
| 可攻击建筑 | 军事建筑、HQ、港口；未完工/无兵不可攻击 | `page-24.txt:283-292` |
| 领土扩张 | 军事建筑完工且≥1 士兵即占地，范围随建筑类型 | `page-24.txt:239` |
| 胜利条件 | Collectors(4h)、Wood Gnome(4h)、Artifacts、Territorial Time(20min/4h)、Territorial Lord、Autocrat、Endless、Endless(no fog) | `page-22.txt:326-438` |
| 开局条件 | Headquarters / Fortified Village（附赠建筑清单）；新：Poor Hamlet、Struggling Outpost、Discovery、New World（TODO） | `page-22.txt:268-322` |
| 地图尺寸 | 64–512，步长 16 | `page-33.txt:163` |
| 高度 | 默认 10；坡度上限；Noise 工具 min–max | `page-34.txt:169-173` |
| 视角 | `arccos(1/√3)` 自天顶 | `page-62.txt:36` |
| 资源打包 | 12 bit/三角（index/capacity/amount 各 4 bit） | `page-39.txt:133` |
| 挖掘时间 | ∝ `end_depth² − start_depth²`；深度 0..360360 | `page-39.txt:153-167` |
| 矿半径 | radius 0=6 三角，radius 1=24 三角 | `page-39.txt:167` |
| AI DNA | `wai` 文件 4 个整数数组；`--ai_training`、`--auto_speed`（~14 FPS） | `page-27.txt:143-161` |
| 网络端口 | LAN 7394、7395、7396 | `page-21.txt:402` |
| 同步流标记 | `de ad 00` + duetime + 命令 ID（`0x80`=Cmd_Act） | `page-44.txt:149-157` |
| Add-On 元数据 | name/description/author/version/category/requires/min_wl_version/max_wl_version/sync_safe | `page-68.txt:29-57` |
| Add-On 类别 | tribes/world/script/maps/map_generator/campaign/win_condition/starting_condition/ui_plugin/theme | `page-68.txt:104-198` |
| 地图生成器参数 | `kClimate`∈{summer,winter,wasteland,desert}、`kResourceAmount` 0..2、`kWater/kLand/kWasteland` 0..100、`kIslandMode`、`kRandomNumber`、`kMapID` | `page-68.txt:145-166` |
| 单位 sighting 带宽 | 24 bit/次更新（1+18+3）；131072 sighting ≈ 3 Mbit/s | `page-45.txt:137` |
| 积分规则 | 至少 2 人、≥30 分钟；胜者 0–100；联盟 ≥3 人加 `x²`（3→1, 4→4, 5→9…） | `page-48.txt:203-243` |
| 渔夫产出 | 亚特兰蒂斯 29s/条≈124.1 条/小时；野蛮人 31s≈116；帝国 30s≈120 | `page-52.txt:245, 287, 333` |

## G. 证据锚点索引（≥15 条，实际 40 条）

1. `page-01.txt:159-161` — Widelands 1.3.1（2026-02-22）修复多人 desync。
2. `page-01.txt:120` — 官网定位（免费开源 RTS、受 Settlers II 启发）。
3. `page-02.txt:137` — 道路-搬运工是经济核心。
4. `page-02.txt:139-141` — 居民数千、委派而非微操。
5. `page-02.txt:143` — 可扩展性（自定义部落/世界）。
6. `page-09.txt:183-400` — 五部落对比表。
7. `page-12.txt:175-181` — 亚特兰蒂斯工人无需经验、矿半径 5 格 3 矿工、食物配比公式。
8. `page-13.txt:161` — 亚马逊铁木/轻木/橡胶/绳索与可再生观。
9. `page-14.txt:173` — 弗里斯兰复杂经济、死锁、回收旧武器。
10. `page-15.txt:237-247` — 观众、部落/开局设置、AI 风格、队伍规则。
11. `page-16.txt:203-227` — 四类统计。
12. `page-16.txt:241` — 旗/路段/搬运工。
13. `page-16.txt:289` — 经济选项（目标库存）。
14. `page-17.txt:145` — 道路坡度三档、每段 1 搬运工、路网前提。
15. `page-19.txt:137-168` — 征兵装备、士兵上限、训练营容量与造新兵、训练建筑清单。
16. `page-20.txt:139-167` — 战舰 Refit、舰战、入侵港口。
17. `page-21.txt:342, 402, 414-420` — P2P 传图、LAN 端口、desync 说明。
18. `page-22.txt:326-438` — 胜利条件与 Collectors 积分表。
19. `page-23.txt:189-255` — 各族死锁与解法。
20. `page-23.txt:251-253` — 1.0 最高优先级定向供货、输入储量归零。
21. `page-23.txt:281-285` — 枯竭矿井 5–10%、水井 65%。
22. `page-24.txt:201-213` — 工人合成、士兵兵营征募、经验工人。
23. `page-24.txt:227` — 运输拥堵对策（旗距 2 格、5 条路、牲畜）。
24. `page-24.txt:251-259` — 地质学家 15 点、资源量 20/50、深层矿百分比。
25. `page-24.txt:283-292` — 可攻击建筑与不可攻击条件。
26. `page-27.txt:135-161` — AI DNA（`wai`）、`--ai_training`、`--auto_speed`。
27. `page-28.txt:137` — Lua 太慢的结论。
28. `page-30.txt:443-476` — 协程 `run()`/`sleep()` 与不 sleep 卡死。
29. `page-36.txt:145-238` — 持续影响哲学、期望库存优先级与约束。
30. `page-37.txt:137-189` — 四维士兵属性、战斗算例、部落差异。
31. `page-38.txt:187-201` — Request/Supply/Transfer、minQos、becomes()。
32. `page-39.txt:133-167` — 12-bit 资源模型、深度公式、矿半径。
33. `page-42.txt:213-217` — 节点看 6 地形决定可走/可耕/可采。
34. `page-44.txt:131-157` — syncstream 与样例格式。
35. `page-45.txt:131-141` — unit sighting 带宽估算。
36. `page-61.txt:24-54` — 并行模拟三要素、禁用 `std::set<Foo*>`。
37. `page-62.txt:19-62` — 环面三角形网格、视角、Gouraud、拾取判据。
38. `page-64.txt:39-119` — 胜负条件 Lua 模板、hooks.custom_statistic。
39. `page-68.txt:21-170` — Add-On 规范、地图生成器全局变量。
40. `page-70.txt:27-75` — Cmd_LuaScript/Cmd_LuaCoroutine、Luna、Eris、globals.dump。

## H. 未验证项 / 已知缺口

| 缺口 | 原因 | 影响 | 建议补法 |
|---|---|---|---|
| 百科单条目详情页（工作面积、工人数、生产程序循环、建造时间、升级费用） | 17:17 后站点 TLS 握手失败（`UNEXPECTED_EOF_WHILE_READING`） | 报告只能引用列表页的“成本/产出/存储/一句话说明” | 恢复可达后抓 `/encyclopedia/<tribe>/{buildings,wares,workers}/<internal>/`；或直接读源码 `data/tribes/` |
| `/docs/wl/autogen_*` Lua API 逐类页 | 同上（只抓到目录 `page-66`） | API 仅能给出页面引用的符号（§B） | 抓 `/docs/wl/autogen_wl_game/` 等，或读 `src/scripting/` |
| 论坛/地图库/changelog/战役剧情页/经济网络 PDF | 未尝试/超出本次窗口 | 缺玩家讨论与版本细节 | 后续按需补抓 |
| 主循环 tick 频率、分频更新、寻路、线程模型、存档二进制、网络包格式 | 官网未展开 | 报告只能给设计意图与线索 | 以源码深访 `reports/13-widelands/` 为准 |
| 百科条目类型 `m`（Market） | 页面 HTML 行 class 为小写 `m`，非 W/P/M/T 之一 | 结构化表“类型”列显示 `m` | 视为“贸易/其他”即可 |
| Wiki 过时内容 | 多页标 `Outdated`；快捷键 F6 vs Ctrl+Shift+Space；`page-15.txt:241` 只列三部落；`page-24.txt:207` 兵营征兵与旧表述并存；`page-19.txt:160` 的 Rev 5269 | 个别规则可能已变 | 与源码深访交叉核对 |
| 失败/空页 | `/wiki/The%20Tribes/` 空页（page-04）；Sumatrans 页 HTTP 410；别名页 301 无 Location（已特判） | 无实质影响 | 见 `INDEX.md` |
| 抓取可复现性 | 站点 Anubis PoW 反爬（v1.29.0，difficulty=2） | 换环境需重解 PoW | 见 `notes/implemented/process/2026-12-17-anubis-pow-fetch-pipeline.md` 与 `tools/wl_fetch.py` |

## I. 术语表（中文 ↔ 英文 ↔ 内部名/说明）

| 中文 | 英文（官网用语） | 内部名/说明 | 锚点 |
|---|---|---|---|
| 总部 | Headquarters | `*_headquarters`；`*_headquarters_interim` 为过渡版 | `encyclopedia_barbarians.md:5-6` |
| 仓库 | Warehouse | `*_warehouse`；存储并集散货物/工人 | `encyclopedia_barbarians.md`（Warehouse 行） |
| 港口 | Port | `*_port`；海外殖民与贸易基地，可驻军 | `encyclopedia_barbarians.md`（Ports 行） |
| 旗 | Flag | 路网节点；相邻旗之间为路段 | `page-16.txt:241` |
| 路段 | road section | 每段 1 名搬运工；坡度三档 | `page-16.txt:241`、`page-17.txt:145` |
| 搬运工 | Carrier | `*_carrier`；沿道路运货 | `encyclopedia_barbarians.md`（Carrier 行） |
| 渡船 | Ferry | `*_ferry`；跨窄河运货（Ferry Yard 建造） | `encyclopedia_barbarians.md`（Ferry 行） |
| 经济（路网） | economy | 一张独立路网及其目标库存表 | `page-24.txt:209` |
| 经济选项 | economy options | 点旗→Configure economy；设每货物目标库存 | `page-16.txt:289` |
| 目标库存 | target (stock) level | 仓库中某货物的期望数量 | `page-16.txt:289` |
| 期望库存 | desired stock level | StockLevels 蓝图提出（替代容量上限） | `page-36.txt:169-177` |
| 请求 | Request | 建筑对货物/工人/士兵的需求对象 | `page-38.txt:187` |
| 供应 | Supply | 产物/可用工人对外发布的供给描述 | `page-38.txt:191` |
| 传输 | Transfer | 匹配成功后挂在对象上的运输任务 | `page-38.txt:193` |
| 工人队列 | WaresQueue | 建筑输入货物的队列，运达回调后移除 Request | `page-38.txt:197` |
| 品质（经验） | minQos | 蓝图建议的 Requirement 属性：最低经验/品质 | `page-38.txt:199` |
| 晋升 | becomes() | 工人经验达阈值后变成的更高职业 | `page-38.txt:201` |
| 生产程序 | program（Production Site） | 生产建筑/工人的脚本化行为序列 | `page-66.txt:111-117` |
| 建造者 | Builder | 工地施工；需要锤子 | `page-24.txt:201` |
| 地质学家 | Geologist | 探查矿/水，5 节点内最多 15 点 | `page-24.txt:251` |
| 矿工 | Miner / Chief Miner / Master Miner | 经验 19/28 级晋升 | `encyclopedia_barbarians.md:115` |
| 士兵 | Soldier | 由兵营征募；四维等级 | `page-24.txt:207`、`page-37.txt:137` |
| 兵营 | Barracks | Build 20 起征募士兵的建筑 | `page-24.txt:207`、`page-56.txt:141` |
| 训练营 | Training Camp / Arena / Colosseum / Dungeon / Labyrinth | 训练士兵四维属性 | `page-19.txt:164-168` |
| 军事建筑 | military site | 驻军并向未占领地块扩张领土 | `page-24.txt:239` |
| 征服半径 | conquer radius | 由建筑规模/类型决定 | `page-24.txt:239` |
| 可攻击建筑 | attackable | 会占地的建筑：军事建筑、HQ、港口 | `page-24.txt:283-285` |
| 强化/升级 | enhance | 基础建筑→强化建筑（成本另计、可能需高级工人） | `page-24.txt:203`、`page-24.txt:295-303` |
| 胜利条件 | win condition | Lua 脚本：Collectors/Wood Gnome/Artifacts/… | `page-22.txt:326-438` |
| 开局条件 | starting condition | Lua 脚本：Headquarters/Fortified Village/… | `page-22.txt:268-322`、`page-64.txt:33-37` |
| 剧本 | scenario | 带 `scripting/init.lua` 的地图 | `page-65.txt:23-59` |
| 战役 | campaign | 多剧本串联，按部落解锁 | `page-15.txt:219`、`page-22.txt:454-488` |
| 回放 | replay | savegame + 命令序列；需同版本 | `page-15.txt:265`、`page-61.txt:42-44` |
| 同步流 | syncstream | 逻辑写入并哈希比对的校验流 | `page-44.txt:131-133` |
| 并行模拟 | parallel simulation | 各端全量模拟，只交换命令 | `page-61.txt:37`、`page-45.txt:131` |
| 命令队列 | Cmd_Queue | 玩家命令的确定性执行队列 | `page-61.txt:30` |
| 元服务器 | metaserver | 联机大厅与游戏列表 | `page-21.txt:187-193` |
| 附加包 | Add-On（`*.wad`） | 目录式内容包，10 类 category | `page-68.txt:21-35` |
| 地图生成器 | map_generator | Lua 生成器，按 `kMapID` 确定性生成 | `page-68.txt:138-170` |
| 富文本 | richtext（`<rt>`） | 消息/说明文本的 HTML 式标记 | `page-69.txt:21` |
| 世界（图块集） | world / tile set | Greenland、Winterland、Blackland、Desert | `page-91.txt:133` |

## J. 关键原文摘录（英文原文 + 中文要点）

1. “Widelands is a free, open source real-time strategy game with singleplayer campaigns and a multiplayer mode. The game was inspired by Settlers II™ but has significantly more variety and depth to it.”（`page-01.txt:120`）——官网首页定位。
2. “all the goods that are harvested and processed by the tribe must be transported from one building to the next. This is done by carriers, and those carriers always walk along the roads. It is your job to lay out the roads as efficiently as possible.”（`page-02.txt:137`）——道路-搬运工是经济核心。
3. “There is no need to tell every single one of your subjects what to do - that would be impossible, because there can be thousands of them!”（`page-02.txt:139`）——委派式指挥。
4. “The game logic is supposed to be affected only by the following factors: the pseudo RNG (which is completely determined by the initial seed), the starting conditions, the sequence of player commands sent to the Cmd_Queue.”（`page-61.txt:22-30`）——并行模拟三要素。
5. “std::set<Foo*> uses pointer comparisons to sort the set. Pointers aren't system-independent… Basically, never use pointer arithmetics for decision-making.”（`page-61.txt:50-54`）——确定性铁律。
6. “A helpful universal principle is that the player's decisions should generally have continuous consequences rather than immediate consequences… Controls with immediate consequences correspond to micromanaging. Controls with continuous consequences correspond to guiding.”（`page-36.txt:145-147`）——半自治经济哲学。
7. “The desired stock level is not a hard limit. Items can become overstocked or understocked. The desired stock level determines where resources flow.”（`page-36.txt:173`）——期望库存语义。
8. “All workers are 'produced' when the necessary wares are in a warehouse (including the headquarters and ports) and there is a request for this worker… People are always available in unlimited numbers in all warehouses, but tools are wares…”（`page-24.txt:201`）——工人合成规则。
9. “most of the calculation in widelands do not depend on terrains, they depend on the nodes where the terrains adjoin. Every node has 6 terrains around it.”（`page-42.txt:213`）——规则挂节点。
10. “No, no actual training or learning is taking place. The learning here is just picking best AI from a group of randomly generated AIs, and copying it to the data folder…”（`page-27.txt:157`）——AI 训练实为离线筛选。
11. “Since Widelands version 1.3, add-ons can define custom keyboard shortcuts.”（`page-68.txt:202`）——Add-On 快捷键。
12. “Map generators are required to produce exactly the same map for the same map ID every time.”（`page-68.txt:170`）——地图生成器确定性。
13. “Widelands is an economy based strategy game and is meant to take some time until a working economy is up and running, so there should be a min value of time a game has to take to be counted (30 minutes).”（`page-48.txt:209`）——积分门槛。
14. “Empty mines still have a building-dependent chance of typically 5-10% of finding more resources.”（`page-23.txt:281`）与 “Wells… have a chance of 65% of producing water when depleted”（`page-23.txt:285`）——枯竭概率。
15. “In Widelands 1.0 or newer, just give the target building the very highest priority for a specific ware.”（`page-23.txt:251`）——定向供货。

## K. 抓取与解析方法说明（可复现性）

- **反爬**：站点使用 Anubis（techaro.lol）v1.29.0，挑战页内嵌 `<script id="anubis_challenge" type="application/json">`（`rules.algorithm="fast"`、`difficulty=2`、`challenge.randomData`、`challenge.id`）；`tools/wl_fetch.py` 计算 `sha256(randomData + str(nonce))` 前 `difficulty//2` 字节为 0（奇数时再查半字节），向 `/.within.website/x/cmd/anubis/api/pass-challenge` 提交 `id/response/nonce/redir/elapsedTime`，保存 `techaro.lol-anubis-auth` JWT cookie 后重新请求。
- **站点怪癖**：部分别名页（`The Barbarians Tribe` 等）对 Python urllib 返回 **301 无 Location** 但带完整正文，`wl_fetch.py` 将其视为正文保存；`/wiki/The%20Sumatrans%20Tribe/` 返回 **410 Gone**（如实记录）；`/wiki/The%20Tribes/` 返回 200 但正文为“This article does not exist”（page-04）。
- **文本化**：`tools/html2text.py` 把 HTML 转为保留链接目标的 `page-NN.txt`（去 script/style/注释，块级元素换行，标题加 `#`，列表加 `- `）。
- **百科结构化**：`tools/extract_ency_html.py` 按 `<table class="help">` 的 `<caption>` 分组、`<tr class="... type-X" id="内部名">` 解析建筑；货物按 `id="<内部名>-row"` 分段后解析内嵌 `At:/By:` 表；工人按 `id="<内部名>"` 分段解析工作地与 `<li>` 晋升说明；输出 `encyclopedia_<tribe>.md` 与 `encyclopedia.json`。
- **校验**：对 `REPORT.md` 中所有 `page-NN.txt:行号` 锚点做了脚本化抽查（起始行非空且内容匹配主题）；`READING_LOG.md` 与 `EXTRA_INDEX.md` 由脚本/手工登记，`verify-agent-note-tree.ts`/`verify-agent-note-format.ts` 对 3 篇 Agent Note 返回 `ok`。
