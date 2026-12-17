# w04-widelands-site 精华（ESSENCE）

> 每条带锚点（`page-NN.txt:行号` 指 `web_refs/w04-widelands-site/page-NN.txt`；`encyclopedia_*.md:行号` 指 `reports/w04-widelands-site/encyclopedia/`）。`[自述]` 为官网原文，`[归纳]` 为本报告推论。

## 1. 设计哲学：引导（guiding）而非微操（micromanaging）

- [自述] “the player's decisions should generally have continuous consequences rather than immediate consequences… Controls with immediate consequences correspond to micromanaging. Controls with continuous consequences correspond to guiding.”（`page-36.txt:145-147`）
- 落地形态：目标库存（economy options，每个独立路网一张表，`page-16.txt:289`、`page-24.txt:209`）、建筑级货物优先级与输入储量上限（`page-23.txt:251-253`）、军事建筑容量/驻军（`page-19.txt:146-152`）。
- 对自研启示：玩家旋钮应全部是“持续影响型”（目标值/优先级），绝不提供“把 10 个煤搬到这里”这类即时指令。[归纳]

## 2. 旗—路—搬运工：空间物流即核心玩法

- [自述] “a system of roads plays a central role in your economy: all the goods… must be transported from one building to the next. This is done by carriers, and those carriers always walk along the roads. It is your job to lay out the roads as efficiently as possible.”（`page-02.txt:137`）
- 规则细节：相邻旗之间为一“路段”，每段常驻 1 名搬运工，段数越多运力越大（`page-16.txt:241`）；建路时用颜色显示坡度：绿=平、黄=陡、红=很陡（`page-17.txt:145`）；所有建筑（含在建）必须接入路网（`page-17.txt:145`）。
- 玩家侧最佳实践：旗距不超过 2 个坐标、可建多条通往同一目的地的路、HQ/仓库最好 5 条路（至少 3 条）（`page-24.txt:227`）。
- 对自研启示：长时段世界模拟可保留图结构，但把“每段 1 人”聚合为边容量/流速，以适配成千上万聚落。[归纳]

## 3. Request / Supply / Transfer：把“需求”与“运输”解耦

- [自述] 生命周期：建筑创建 ware 的 `Request` → Economy 找不到货 → 生产建筑产出 `WareInstance` 并生成 `Supply` → Economy 匹配后建 `Transfer` 挂到 `WareInstance` → 运达后 `Transfer` 销毁、经回调通知建筑、由 `WaresQueue` 移除 `Request`（`page-38.txt:187-197`）。
- 工人/士兵请求带 `Requirement`（MinMax 属性列表），文中建议加 `minQos` 表示最低经验/品质（`page-38.txt:199-201`）。
- 工人晋升用 `becomes()`：矿工的经验等级达到阈值即可当更高级矿工用（`page-38.txt:201`）。
- 对自研启示：三类对象（Request/Supply/Transfer）足以支撑货物、工人、士兵的统一匹配。[归纳]

## 4. 工人由“仓库 + 工具 + 请求”合成；经验晋升链是产能约束

- [自述] “All workers are 'produced' when the necessary wares are in a warehouse (including the headquarters and ports) and there is a request for this worker… People are always available in unlimited numbers in all warehouses, but tools are wares…”（`page-24.txt:201`）
- 士兵：Build 20 起由兵营（Barracks）征募，需武器/护甲：野蛮人斧、帝国木矛+头盔、亚特兰蒂斯轻三叉戟+战袍、弗里斯兰短剑+毛皮衣（`page-24.txt:207`、`page-19.txt:137-144`）。
- 晋升链样例（百科工人表）：Blacksmith 12 级→Master Blacksmith；Miner 19 级→Chief Miner；Chief Miner 28 级→Master Miner（`encyclopedia_barbarians.md:107-115`）；Frisians 10 条晋升/升级（`encyclopedia_frisians.md:120-157`）；Amazons Jungle Preserver 13 级→Jungle Master（`encyclopedia_amazons.md:94-119`）；**Atlanteans 工人无需经验**（`page-09.txt:267`、`page-12.txt:175`）。
- 对自研启示：若想让“人”成为增长约束，就保留工具/装备门槛 + 经验等级；否则居民只是数字。[归纳]

## 5. 确定性三要素与并行模拟

- [自述] 游戏逻辑只受 `pseudo RNG（初始种子完全决定）`、`starting conditions`、`送入 Cmd_Queue 的玩家命令序列` 影响；三者相同结果必须相同（`page-61.txt:24-32`）。
- 用途：①多人并行模拟（各端全量模拟，只交换命令，主控校验合法性）；②回放 = savegame + 命令序列（`page-61.txt:34-44`）。
- 铁律：逻辑层不得用 `std::set<SomePointer*>` 等指针序容器或指针算术做决策（`page-61.txt:46-54`）。
- 对自研启示：任何要做联机/回放的世界模拟，第一天就应锁定这三条。[归纳]

## 6. syncstream：用哈希流自检同步

- [自述] 关键逻辑写 `syncstream`，数据被哈希后在各端交换并写入回放文件；哈希不一致即 desync（`page-44.txt:131-133`）。
- 格式样例：`[sync:00008017 t=9952900] de ad 00` 是 `Cmd_Queue` 执行命令的标记，随后是 duetime、命令 ID（`0x80`=`Cmd_Act`，见 `queue_cmd_ids.h`）、作用对象序列号、`Bob::set_position` 的序列号与 X/Y（`page-44.txt:149-157`）。
- 调试：`--record=desync.rec` 录制触发 desync 的对局再回放；日志按 `[sync] Reset` 切分后 diff（`page-44.txt:163-173`）。
- 对自研启示：把“同步流哈希”做成调试开关，是成本最低的确定性回归测试。[归纳]

## 7. 目标库存与期望驻军（StockLevels 蓝图）

- [自述] 期望库存不是硬上限，而是决定资源流向；优先级：欠库存住房 > 欠库存训练营 > 满库存住房 > 满库存训练营 > 超库存住房 > 超库存训练营 > 仓库（期望为 0，永远超库存）> 含满级单位的训练设施（`page-36.txt:216-232`）。
- 两条约束：单位只从训练营流向“最强优于目标最弱”的住房；训练设施永不接收满级单位（`page-36.txt:236-238`）。
- 对自研启示：用同一套“期望值 + 优先级”同时管物流与练兵，可消灭大部分微操 UI。[归纳]

## 8. 士兵四维属性与战斗公式

- [自述] 四类属性：Attack（伤害区间随机值）、Defense（百分比减伤）、Evade（百分比闪避，无视攻防）、Health（最大 HP）（`page-37.txt:137-157`）。
- 算例：野蛮人 AT2(29-33→31)、DE0(3，受伤 97%)、EV1(40%)、HP3(220) 先手对亚特兰蒂斯人 AT2(30.4-34.4→32.4)、DE1(14，受伤 86%)、EV1(47%)、HP0(135)：命中率 53%，`135 − round_downwards(31*0.86)=109`；反击命中率 60%，`220 − round_downwards(32.4*0.97)=189`（`page-37.txt:167-181`）。
- 等级数值**因部落而异**（闪避 2 级：野蛮人 55%、亚特兰蒂斯人 64%，`page-37.txt:187`）。
- 对自研启示：四维 + 区间伤害已足够产生训练取舍，无需复杂技能系统。[归纳]

## 9. 12-bit 三角形资源模型与深度公式

- [自述] 每三角形 12 bit：resource index(0..15)+capacity(0..15)+amount(0..15)（3 字节/节点）；局限：单格只能一种资源、不表达深度分布、量≤15、每地形≤16 种资源（`page-39.txt:133-141`）。
- 深度刻度 0..360360 = lcm(1..15)；开采时间 ∝ `end_depth² − start_depth²`（`page-39.txt:153-167`）；矿配置有效率指数（例 16）、最大工作时间、半径（radius 0=6 三角，radius 1=24 三角）（`page-39.txt:167`）。
- 玩家侧：矿石/鱼最大 20、水 50；“some”≤一半、“a lot”>一半（`page-24.txt:255`）；枯竭矿井仍有 5–10% 概率再出，水井 65%（`page-23.txt:281-285`）。
- 对自研启示：用 (type, capacity, amount) 三字段即可表达“贫矿/富矿 + 越挖越慢”。[归纳]

## 10. 地图几何：环面三角形网格

- [自述] 地图由三角形构成图：顶点邻接 6 三角/6 边，三角 3 顶点/3 边，每顶点对应 2 三角 3 边；二维环绕→拓扑为环面（`page-62.txt:19`）。
- 顶点存高度 + 两个三角形 r/d +（预留）3 条边（`page-62.txt:21-27`）。
- 视角 `arccos(1/√3)`；高度只影响屏幕 y；Gouraud 着色（法线=边叉积，顶点法线=邻接三角形法线和，亮度=法线·光照，三角内插值）（`page-62.txt:30-42`）。
- 拾取判据：`pdy * ldx > ldy * pdx`（ldx=64 编译期常量）（`page-62.txt:58`）。
- 对自研启示：若采用菱形/三角混合网格，这套“顶点看 6 邻格”的规则判定可显著简化可建/可走判定。[归纳]

## 11. 地形规则挂在节点（周围 6 块地形），不挂在地形本身

- [自述] “most of the calculation in widelands do not depend on terrains, they depend on the nodes where the terrains adjoin. Every node has 6 terrains around it. Depending on this terrains the node becomes f.e. walkable, arable or mineable.”（`page-42.txt:213`）
- 建筑、道路、树、动物都放在“地形交界的边”上（`page-42.txt:215-217`）。
- 贴图 64×64、索引色、无透明，按三角形切分 + dithering；动画地形用序列帧 + `fps`；配置在 `world/terrains/init.lua`（`page-42.txt:153-207`）。
- 对自研启示：把“规则属性”集中在节点/格心，地表贴图只做表现，能避免大量组合爆炸。[归纳]

## 12. 循环依赖死锁与解法

- [自述] 经典死锁：野蛮人“无煤无灰浆→无法建炭窑”（`page-23.txt:195-205`）；亚特兰蒂斯“蜘蛛布→蜘蛛丝→玉米→农场需蜘蛛布”（`page-23.txt:209-213`）；弗里斯兰“砖/芦苇/橡胶绳索”互锁（`page-23.txt:217-233`）；全族“无原木→无法建伐木场/护林屋”（`page-23.txt:237-241`）。
- 唯一通用解法：拆建筑回收材料，并确保回收物送到目标工地（`page-23.txt:213, 225, 233`）；或开局优先建“启动建筑”（如 Reed Farm 应最先建，`page-23.txt:227`）。
- 对自研启示：开局资源包必须覆盖启动闭环；或提供“回收/熔毁”通用兜底；也可把“可死锁”作为高难部落特性。[归纳]

## 13. Lua 脚本：入口、协程、持久化

- 地图 `.wmf` 是 zip 目录，取消压缩（Options→Saving 取消 “Compress widelands datafiles”）后为纯目录，剧本入口 `scripting/init.lua`（`page-65.txt:23-59`、`page-30.txt:215`）。
- 协程：`run(fn)` 启动后立即返回；`sleep(毫秒)` 挂起，不写 sleep 会卡死；协程状态随存档保存，改脚本后旧档仍跑旧逻辑（`page-30.txt:443-476, 528-530`）。
- 实现：`Cmd_LuaScript` 仅用于初始运行，之后全走 `Cmd_LuaCoroutine`（yield 返回下次唤醒时间）；调试控制台直接 `interpret_string`（仅本机，联机会 desync）（`page-70.txt:27-31`）。
- 持久化：Eris 序列化全局环境到 `map/globals.dump`；Luna 类实现 `__persist`/`__unpersist`（`page-70.txt:65-75`）。
- 对自研启示：脚本任务调度器可做成“带唤醒时间的命令队列”，与确定性模型天然兼容。[归纳]

## 14. Add-On 协议与数据驱动

- [自述] Add-On 是目录 `*.wad`（不能压缩），放于 home 的 `addons/`；`addons` ini 的 `[global]` 有 name/description/author/version/category/requires/min_wl_version/max_wl_version/sync_safe（`page-68.txt:21-70`）。
- 10 类 category：tribes/world/script/maps/map_generator/campaign/win_condition/starting_condition/ui_plugin/theme（`page-68.txt:95-199`、`page-26.txt:147-169`）。
- tribes 类：新单位用 `register.lua`+`init.lua`，改已有单位用 `postload.lua` 的 `Descriptions.modify_unit`；每个描述必须声明 `__skip_if_exists` 或 `__replace_if_exists`（`page-68.txt:104-110`）。
- map_generator 类：前端注入全局变量 `kClimate/kResourceAmount/kWater/kLand/kWasteland/kIslandMode/kRandomNumber/kMapID`，同一 `kMapID` 必须生成同一张图（`page-68.txt:140-170`）。
- 1.3 起支持 `shortcuts.lua` 自定义快捷键（`page-68.txt:202-215`）；上传须 GPL v2，官方维护 `sync_safe` 与质量评级（`page-68.txt:56, 241, 279`）。
- 对自研启示：Mod 协议里“重名策略声明 + 版本区间 + 确定性约束”三件套最值得照搬。[归纳]

## 15. AI：遗传式离线调参（不是游戏内学习）

- [自述] Build 19 及以前 AI 纯规则+手工常数；之后用 `wai` 文本文件存 DNA（4 个整数数组），data 目录 4 个个体，启动时按变异率变异；`--ai_training` 启用 dump 并提高变异率；`--auto_speed` 把 FPS 稳在约 14（`page-27.txt:135-161`）。
- 官方明确：“No, no actual training or learning is taking place… picking best AI from a group of randomly generated AIs, and copying it to the data folder”（`page-27.txt:157`）。
- 旧版 AI 类型：Normal/Weak/Very weak（按建筑数量限制）/No AI/Random（`page-22.txt:233-245`）。
- 对自研启示：把 AI 数值参数外置为可序列化文本 + 离线筛选，是低成本进化式调参。[归纳]

## 16. 航海与海战（1.2 实验特性）

- [自述] 运输船与战舰可在港口免费 Refit 互转；战舰可驻兵（英雄比新兵加成多）、舰对舰必有一方沉没、受损在港口回血、无舰船训练/无战斗动画；战舰发现港口空间（不论归属）即可发动入侵，陆战队登陆后自动征服周边军事建筑/港口/HQ（`page-20.txt:141-165`）。
- 相关：仓库与港口可设驻军（Soldiers 页签）；探险增强可设目的地为港口/其他船/水面标记/已发现港口空间；可编 armadas；船厂可设 fleet target 数量（`page-20.txt:169-179`）。
- 航海蓝图（`page-46.txt:135-157`）：划艇走“water way”跨河；探险船自动沿岸线；殖民需港口+建造者+材料；海上进攻（当时待讨论）。
- 对自研启示：海路与陆路若共用“请求—传输”模型，可显著降低新增载具的复杂度。[归纳]

## 17. 多人、回放与观众

- [自述] 同队玩家不能互攻、共享视野，但各有库存、只能控制自己的土地（`page-15.txt:243`）；观众可看全图与所有建筑内容、可聊天不能参与（`page-15.txt:237`）；LAN 端口 7394/7395/7396（`page-21.txt:402`）；缺图时 P2P 分块传输（`page-21.txt:342`）；大厅聊天与 IRC `#widelands` 互通（`page-21.txt:272`）；desync 多因版本/数据不一致（`page-21.txt:414-420`）。
- 回放要求观看端与录制端版本完全一致（`page-15.txt:265`）。
- 对自研启示：团队共享视野但库存独立，是“合作但不合并经济”的简单实现。[归纳]

## 18. 统计、消息与观战 UI

- 四类统计：General（土地/工人/货物/军力）、Ware（产/耗/经济健康=产−耗/库存）、Building（平均生产率/数量/在建数，可跳转）、Stock（经济内与仓库内，经济内货物不一定可取用）（`page-16.txt:203-227`、`page-24.txt:267-279`）。
- 消息盒按类别归档、可定位跳转（G）、Del 归档（`page-16.txt:269-275`）。
- 对自研启示：把“经济健康=产−耗”与“库存”并列展示，是玩家诊断物流瓶颈的最低成本工具。[归纳]

## 19. 测试与工程纪律

- [自述] 回归测试 `./regression_test.py -b ./widelands`（可 `-r=关键词` 过滤）；单测直跑 `./widelands --datadir=data --datadir_for_testing=. --fail-on-lua-error --scenario=… --script=…`；`lua_testsuite.wmf` 特殊处理；ASan 构建需 `-i` 忽略第三方内存泄漏（`page-47.txt:179-205`）。
- codecheck 在 debug 构建时自动运行（`page-47.txt:155-173`）。
- 对自研启示：用“脚本驱动场景 + `--fail-on-lua-error`”做回归，适合模拟类游戏。[归纳]

## 20. 各部落经济辨识度（一句话）

- Barbarians：最简单、实用主义、最快伐木工、新兵征募快（`page-09.txt:221-231`）；Empire：Very easy、中后期、大理石/木料（`page-09.txt:183-205`）；Atlanteans：工人无需经验但贵、矿半径 5 格、不食生肉生鱼不饮酒无酒馆（`page-12.txt:175-181`、`page-09.txt:263-267`）；Frisians：最复杂、多步精炼、回收旧武器、填海造陆（`page-14.txt:173`、`page-09.txt:299-303`）；Amazons：无煤铁、铁木/轻木/橡胶/绳索、可再生资源观、园艺中心改良土壤（`page-13.txt:161`、`page-09.txt:345-359`）。
