# 13-widelands 精炼摘要

- 项目：Widelands | 来源：https://github.com/widelands/widelands | commit：`c8a9ea134ba99eda297cc38be7ef50e5a807e761`（2026-12-17） | 许可证：GPL v2+
- 技术栈：C++17（`CMakeLists.txt:389`）+ SDL2 + OpenGL + Lua（Eris/Luna 绑定，`src/scripting/lua_root.cc:943-960`）+ Asio 网络 | 规模：`src/` 约 302,434 行（725 个 .h/.cc）、`data/` 2,314 个 Lua 文件 113,493 行、5 个部落（amazons/atlanteans/barbarians/empire/frisians）
- 架构范式：确定性锁步 RTS 的“数据驱动内容（Lua 描述 + 程序 DSL） + 对象式模拟（Bob 任务栈 / Building / Economy） + 时间轮命令队列 + 双线程粗锁 + 单机/主机/客户端/回放统一控制器”的 OOP 混合架构
- 一句话定位：Settlers II 风格的开源即时战略游戏，以旗-路-搬运工经济、Lua 数据驱动部落、确定性同步/回放与社区 Add-on 生态为核心
- 成熟度：活跃（依据：commit 日期为 2026-12-17、`NEXT_STABLE_VERSION=1.4`、13 个 CI workflow 与多平台构建矩阵、每次提交翻译与预发布自动化；531 处 TODO 多为长期改进项而非半成品）

## 五大精华
1. **定长桶时间轮命令队列（唯一模拟推进器）**：`CmdQueue` 用 65536 桶的 `vector<priority_queue>` 按 `duetime % 65536` 落桶，`run_queue` 逐毫秒执行并写同步流 `kRunQueue`；`CmdAct` 驱动一切实体行动，`CmdCallEconomyBalance` 驱动经济，`CmdNetCheckSync` 驱动联机校验（`src/commands/cmd_queue.h:28-46`、`src/commands/cmd_queue.cc:73-129`、`src/commands/command.h:37-122`）。
2. **双经济 + 延迟分裂的旗路网**：每个对象挂 `wwWARE`/`wwWORKER` 两套 `Economy`；建路 `check_merge` 立即合并，拆路只记 `split_checks_` 等 200 ms 后的 `balance` 用 A*/Dijkstra 懒判定分裂；五阶段 `balance` 由 `GameLogicCommand` 在逻辑线程运行（无独立经济线程）（`src/economy/economy.h:57-110`、`economy.cc:127-220,723-736,1370-1390`）。
3. **Request/Supply/Transfer 三件套 + 优先级公式**：需求/供给/在途都可序列化；优先级 `weighting(priority) × max(1, 等待时长) × max(1, 30000 - cost)`，货物边权带拥堵惩罚，`Request` 被逐工人 18 s 黑名单；匹配用旗图多源 A*（`src/economy/request.cc:282-350`、`flag.cc:282-320,443-479`、`routeastar.h:102-169`）。
4. **Lua 描述两阶段懒加载 + 生产程序 DSL**：`register.lua` 只登记名字/属性，`init.lua` 首次用时才加载（`description_manager.cc:74-280`）；生产建筑以 Lua 指令（`consume=`、`produce=`、`callworker=`、`return=`）定义并经 `ProductionProgram` 解析为 C++ `Action` 执行（`production_program.cc:1231-1410`、`productionsite.cc:851-923`）；Add-on 有 `preload.lua`/`postload.lua`/`modify_unit`（`lua_root.cc:943-960`）。
5. **确定性工程与端到端测试**：`logic_rand()` 写同步流；`SyncWrapper` 以 32 段摘要缓冲求 MD5，主机周期发 `NETCMD_SYNCREQUEST`、比较 `NETCMD_SYNCREPORT`，不一致写 `.wse` 并暂停；`regression_test.py` 以随机 homedir 无头跑 `test/maps` 场景 Lua，支持 `Script requests save to:` 的存档-重启读档循环（`src/logic/game.h:67-107,477-509`、`gamehost.cc:2105-2180`、`regression_test.py:169-378`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **时间轮命令队列 + 三层命令契约**：把全部延迟工作收敛成可序列化命令，存档/回放/联机同步共用一条时间线（`src/commands/cmd_queue.h:28-96`、`command.h:37-122`）。
- [Must] **合并即时/分裂延迟 + 周期 balance 的区域经济**：避免大规模拆路卡顿，并让经济结算成为可同步的确定性事件（`src/economy/economy.cc:127-220,1370-1390`）。
- [Must] **数据定义（Lua）/ 行为解释（C++ Action）/ 任务栈（Bob::Task + signal）分离**：内容可 Mod、热点不进脚本 VM、异步事件用信号而非线程（`bob.h:77-211`、`production_program.cc:1231-1410`）。
- [Should] **节点内嵌寻路状态 + cycle/cookie + 多源 RouteAStar**：不另建图节点、O(1) 清状态、一次求最近供给；代价量化单位与游戏时间统一（`routeastar.h:30-197`、`map.cc:2027-2079`）。
- [Should] **Add-on 固定钩子点 + 覆盖策略属性**：`preload.lua`/`postload.lua` + `__skip_if_exists`/`__replace_if_exists`，把扩展接口收敛到可校验的两三个点（`description_manager.cc:132-180`、`editor_game_base.cc:300-330`）。

## 避坑与不要照抄 Top 3
1. **不要照抄“粗粒度 `kObjects` 帧锁 + 锁借用”**：`panel.cc:427-432` 的 TODO 自认锁过宽，且 Lua 入口必须严格按 `kObjects → kLua` 锁序，否则死锁；小项目用“逻辑快照/单线程 + 命令队列”更稳。
2. **不要让存档/自动保存依赖帧率与机器速度**：`src/logic/game.cc:878-881` 的 TODO 直言自动保存触发时机受 fps/机器影响，回归测试不得不 `stable_save()` 轮询 `last_save_gametime`（`test/scripting/stable_save.lua:5-37`）；应把保存排成固定 gametime 的 `GameLogicCommand`。
3. **不要退回全局 `priority_queue` 或让经济/寻路再开线程**：全局堆命令队列曾在大对局成瓶颈（`cmd_queue.h:30-46`）；经济平衡与寻路都在逻辑线程且写同步流，另开线程会破坏确定性与同步顺序（`economy.h:70-87`、`map.cc:2294` 的 `kPathfinding` 全局锁）。

## 独特亮点（其他项目没有的）
- **双经济模型**：每个网络两套经济，渡船天然只连货物经济，源码注释自述这是“最少代码重复”的方案（`economy.h:84-87`）。
- **延迟分裂 + 同步流记录的完整经济过程**：`kProcessRequests`/`kStartTransfer`/`kHandleActiveSupplies` 等事件进入 MD5 哈希，任何经济分叉可被 `.wss` 摘要定位（`game.h:67-107`、`economy.cc:894-989`）。
- **每节点 40 B 的六边形 `Field` + 原子 owner 位域 + 两遍 NodeCaps**：`field.h:55-303` 的 `static_assert` 与 `map.cc:1486-1725`。
- **回放=内嵌初始 `.wgf` 存档 + 命令日志 + 200 ms MD5**：`replay.cc:53-268`、`cmd_replay_sync_write.cc:27-32`。
- **AI 基因组 `AiPersistentState`（magic_numbers[200]/neuron_weights[80]/…）与 `.wai` 导入导出**：`player.h:170-205`、`ai_dna_handler.cc:25-127`。
- **“建筑自述式” AI hints**：建筑 Lua 里写 `aihints`，AI 不靠类型名硬编码（`ai_hints.h:30-104`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 从第一天起把延迟行为（AI 决策、经济结算、自动存档、事件触发、动画计时）接入单一时间轮命令队列，并给玩家命令带序列号；回放/调试/未来联机几乎免费。
- 任何“连通区域/势力范围/运输网”用“合并即时、分裂延迟、周期结算”的模式；每个区域存目标量而非逐个体决策，平衡结果写事件日志。
- 内容与行为彻底数据驱动：注册元数据与定义脚本分两阶段加载，Mod 只留 preload/postload 两个钩子；行为脚本用少量强类型指令由 C++ 解释执行，不在运行期 VM 跑热点。
- 测试从原型期就是“无头模式 + 脚本场景 + 随机隔离存档目录 + `--fail-on-errors` 式错误升级 + 独立进程读档往返 + 周期确定性哈希”。
- 不要把 Widelands 的双线程粗锁当模板；若需要 UI 与模拟分离，用“逻辑帧一帧只拿一次世界锁、UI 读快照、命令入队跨线程”。

## 局限与未验证项
- 全部结论来自静态源码阅读与仓库文件统计，**未编译、未运行、未做性能实测**；AI 为 CPU 热点、经济轮询为后期热点等标注 [推断] 的判断需运行剖析验证。
- `defaultai.cc` 580 行之后的评分/任务实现、`defaultai_seafaring.cc`、`ship_fleet.cc`/`shipping_schedule.cc` 调度、`production_program.cc` 的 `ActConstruct/ActTrain` 等未逐行读；`src/scripting/lua_game/map/ui.cc` 绑定 API 未枚举；其他 4 个部落数据未抽样对比。
- `SyncEntry` 的精确打包格式、`SYNCREPORT_INTERVAL` 数值、`RNG` 算法与 `RNG::write_state` 格式、`MapObjectSaver` 序号分配细节未逐行核对（`APPENDIX.md` §G 列出完整清单）。
- `doc/sphinx` 的 `implementation.rst` 含过时类名/文件名，`geometry.rst` 称边无属性，与代码有出入，已在 REPORT §14 记录。

## 关键源码路径
- `src/commands/cmd_queue.h:28-96` — 65536 桶时间轮、三类命令、旧全局堆性能史注释
- `src/commands/cmd_queue.cc:73-129` — `enqueue`/`run_queue` 与 `kRunQueue` 同步流
- `src/ui/basic/panel.cc:200-490` — 50 ms 逻辑线程、30 FPS 主循环、`kObjects` 过宽锁 TODO
- `src/logic/game.cc:614-889,976-1064` — `Game::run/think`、`send_player_command`、`logic_rand`、`report_desync`
- `src/economy/economy.h:57-110` — 双经济与延迟分裂设计注释；`economy.cc:127-220,723-1390` — 平衡五阶段
- `src/economy/flag.cc:282-320,443-479,711-801` — 拥堵权重、优先级、`call_carrier`
- `src/economy/request.cc:282-350` — 请求优先级与归一化公式；`routeastar.h:102-169` — 多源 A*
- `src/logic/map_objects/bob.h:77-211` — 任务栈契约；`bob.cc:153-360` — `act/schedule_act/send_signal`
- `src/logic/map_objects/tribes/production_program.cc:1231-1410` — 生产 DSL 动作；`productionsite.cc:851-1185` — 生产主循环
- `src/logic/map_objects/description_manager.cc:74-280` — 两阶段注册/懒加载；`lua_root.cc:831-960` — `new_*_type`/`modify_unit`
- `src/logic/field.h:55-303` — 紧凑 Field 布局；`src/logic/map.cc:1486-1725,2027-2079,2254-2410` — NodeCaps/寻路公式/A*
- `src/network/gamehost.cc:2105-2180` — 同步请求/报告/desync；`src/logic/game.h:67-107,477-509` — `SyncEntry`/`SyncWrapper`
- `regression_test.py:169-378` — 无头回归测试框架与存档往返；`src/logic/replay.cc:53-268` — 回放格式

## 置信度与推荐精读指数
- 置信度：高（核心 45 个文件 Read 全文、21 组核心文件分段精读、115 条证据锚点经脚本核验存在且行号未越界；未运行验证项已在 §14/APPENDIX §G 列明，推断均标注 [推断]/[归纳]） | 精读指数：★★★★★ | 原文报告：`reports/13-widelands/REPORT.md`（约 22,482 汉字；另有 `APPENDIX.md` 4,376 字、`ESSENCE.md` 20 条、`READING_LOG.md` 66 行、Agent Notes 7 篇）
