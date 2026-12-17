# 17-project-alice 精炼摘要

- 项目：Project Alice | 来源：https://github.com/schombert/Project-Alice | commit：`54f1003e2720ecd09144eccc2465008f06bf4e78`（浅克隆单提交，2026-12-13）| 许可证：GPLv3（`docs/about.md:22-27`）
- 技术栈：C++20 + CMake（MSVC/Clang 为主，GCC 兼容靠社区）；外部依赖 DataContainer（生成式 SoA 容器）、TBB/并发原语、`ve::` 向量库、LuaJIT、LLVM ORC（仅 `_WIN64` JIT，`src/scripting/fif.hpp:13-22`）、stb_image、glm、freetype、glew；自研 FIF 中间语言与解析器生成器 | 规模：约 1510 文件/302MB（任务简报统计）；核心 `src/` 约 20+ 子系统，`src/economy/economy.cpp` 6913 行、`src/gamestate/system_state.cpp` 6932 行、`src/military/military.cpp` 11450 行、`src/gamestate/dcon_generated.txt` 7490 行
- 架构范式：数据导向（SoA + schema 代码生成 + SIMD 块并行）+ 硬编码顺序 tick + 命令总线 + 脚本字节码/JIT 的数据驱动混合体
- 一句话定位：用现代 C++20 数据导向架构重写《维多利亚 2》级大战略引擎：一个 schema 定义整个世界，单线程固定阶段表保证确定性，并行与 SIMD 按 id 块展开，联机 lockstep 与存档共用同一状态定义。
- 成熟度：活跃（依据：完整经济/人口/军事/外交/联机/存档/无头仿真闭环、592 行确定性测试矩阵、最近提交仍在做 1.0 经济重写与省份瓦片；`Devlogs/v1.2.2` 与 `v1.2.3` 显示仍在迭代）

## 五大精华
1. **DataContainer schema 生成的 SoA 世界**：`src/gamestate/dcon_generated.txt`（54 对象/78 关系）为唯一真源，生成 `dcon::*_id`、`fatten()` 胖句柄、关系遍历/按 pair 查找、`execute_parallel_over_*`、序列化与校验和；存储策略三档 `contiguous/erasable/compactable` 决定句柄稳定性，字段 tag `scenario/save/keep_after_state_reload/mp_checksum_excluded` 直接控制存档与 OOS 校验范围。
2. **单线程固定顺序 tick + 三套 checksum**：`sys::state::single_game_tick()`（`src/gamestate/system_state.cpp:4937-5570`）按"日期→POP 月更并行块→`parallel_invoke` 主块→经济→建设→军事→宏观→AI/事件→周更修正→按日号月更→年更→Lua→自动存档"执行，步骤间依赖写在注释里；`get_save_checksum/get_mp_state_checksum/get_state_checksum`（`:5592-5627`）为存读与联机守门。
3. **市场—劳动力—价格—贸易路线闭环经济**：每州 `market`+`local_market` 1:1（`dcon_generated.txt:4891,5334-5350`），`trade_route.volume` 按商品数组（`:5353`）；价格由截断泰勒近似的供需反馈环更新（`src/economy/price.hpp:13-51`，商品速度 0.02/平滑 0.0075），置信度与中位价平滑震荡（`economy.cpp:5776-5787`）；劳动力 5 档（`economy_stats.hpp:12-19`），雇佣按期望利润梯度调整（`economy_production.cpp:2059+`）；`presimulate` 预跑 730 天（`economy.cpp:1051-1070`、`src/parsing/defines.hpp:773`）。
4. **POP 量化字段 + 两阶段缓冲 + 交错月更**：`uconsciousness/umilitancy/uliteracy` 压成 16 位、`uemployment` 8 位（`demographics.hpp:15-59`）；月更分"只读计算 7 路写 buffer → 并行应用 → 串行新增类"（`system_state.cpp:4957-5118`），按 `(day+offset)%days_in_month` 摊到每天（`:5274-5413`），`executions_per_block = 16/ve::vector_size`（`demographics.cpp:2113`）。
5. **双重基础设施：命令总线 lockstep + 确定性测试/无头仿真**：所有 UI/网络输入走带定长头与长度校验的命令队列（`commands_containers.hpp:10-178`、`commands.cpp:42-98,8350-8399`）；主机 `advance_tick`、客户端 `execute_advance_tick`（`:6120-6165`）比对 checksum，失配写 OOS 报告。`tests/determinism_tests.cpp` 双实例逐 tick 对照、`fill_unsaved_data` 幂等、1826 天存读等价、1846–1926 每 10 年存档回放；`src/headless_run.hpp:62-116` 可 `-headless -years N -dump DIR` 跑年并导出月度 `nations/prices/provinces.csv`。

## 可复用设计 Top 5（Must/Should）
- [Must] **单一 schema 驱动存储/序列化/校验/并行**：加字段只改一处，`dcon_generated.txt` + 生成命令（`CMakeLists.txt:618-650`）；字段带持久化与校验标签是最省返工的设计。
- [Must] **固定顺序 tick 表 + 每日 checksum + 双实例确定性测试**：`single_game_tick`（`system_state.cpp:4937`）与 `compare_game_states`（`tests/determinism_tests.cpp:95-119`）；先保证可复现，再在块内并行。
- [Must] **无状态随机 hash(seed, key)**：`game_seed`（`system_state.hpp:890`）加调用方组合键（`events.cpp:559`、`ai_campaign.cpp:186-188`），`determinism_tests.cpp:12-28` 验证。
- [Should] **修正袋 X-Macro 元数据表**：61 省修正/159 国修正一处声明（`src/gamestate/modifiers.hpp:41-104,106-275`），`op`/`start_value` 驱动全量重建（`modifiers.cpp:429,923,989`）。
- [Should] **无头仿真 + 月度 CSV 基准**：`src/headless_run.hpp:62-116`（关自动存档 `:85`、年秒数统计 `:98-107`），调经济平衡与性能回归两用。

## 避坑与不要照抄 Top 3
1. **文档与代码的代差**：`docs/save_file_formats.md` 写 zlib 实际 Zstd（`serialization.cpp:114-140`）；`docs/economy_design.md` 是旧顺序式经济，与现行市场/劳动力/贸易路线实现脱节；`docs/rules.md`（1850 行）有约 28 处不确定措辞，是逆向研究笔记而非规格。读到文档先对代码。
2. **硬编码与隐性上限**：省 17000/POP 300000/工厂 100000/国家 2000 等容量写死在 schema；高级省建筑与服务硬编码在 `advanced_province_buildings.hpp:11-40`（注释自认未来应迁到内容文件）；`compactable` 表句柄删除即失效；`static` 局部缓冲（`politics.cpp:767`、`events.cpp:715`）与 `ugly_ui_game_interaction_hack`（`system_state.hpp:912`）是并发妥协。
3. **复杂 AI 逻辑缺测试与疑似缺陷**：`ai_campaign.cpp:91` 的宿敌选择条件 `min_str > self_str`（`min_str` 初值 0）几乎恒假，可能导致 AI 选不出宿敌，而科研偏向、结盟、影响力、宣战都读 `ai_rival`；此外单人 alt 人口并行路径与主路径并存（`system_state.cpp:5498-5510`）存在分叉风险。抄思路时别把未验证的 AI 条件一并抄走。

## 独特亮点（其他项目没有的）
- **LLVM JIT 为可选加速且保留解释器对拍**：FIF 中间语言把 POP 吸引力函数编译成 `pop_type_*_fns`（`system_state.cpp:4352-4442`），`CHECK_LLVM_RESULTS` 对照解释器结果（`demographics.cpp:2441-2456`），仅 `_WIN64` 启用。
- **完整的 OOS 取证链**：每日/每 tick checksum → 失配 `generate_full_oos_report` → 双方状态 bin（`tests/determinism_tests.cpp:95-119`、`network.cpp:1583`）；主机默认 30 天滞后减速、90 天踢出、掉线 AI 接管（`network_containers.hpp:53-65`）。
- **以"像素即世界"加载地图**：`map_data_loading.cpp:362-368,475-580` 直接读省份/地形/河流图构建 `province_id_map` 与 modifier。
- **函数指针表驱动 UI 场景**：8 个 `scene_properties`（`game_scene.hpp:110-320`）无虚继承，一眼看全场景行为。
- **预模拟求稳态**：`presimulate` 730 天（`economy.cpp:1051-1070`）抹平开局价格/就业震荡。
- **调平衡用的内置无头工具走主循环同一函数**（`headless_run.hpp:89-90`），保证与真实对局一致。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 先把"数据布局 + 存档 + 校验 + 并行遍历"收拢成一个 schema/生成层；即使规模小也先手写等价机制，后续换生成器。
- 从第一天就做：固定顺序日/周/月/年调度表、hash(seed,key) 无状态随机、每日 `state_checksum`、双实例逐 tick 对照与 `--headless --years --dump`；这是确定性、回归与调参的地基。
- 外部输入（玩家/上帝权力/AI/脚本）统一走命令对象与 `can_*`/`execute_*`，联机/回放/存档校验自然共路。
- 经济与人口不必追求精确均衡：平滑反馈环（供需比 → 小幅价格调整 + 置信度）+ 月更交错摊日 + 预模拟即可获得稳定可控的大规模模拟；批量实体用"只读计算→buffer→写回"两阶段。
- UI/场景用表驱动 + 队列/原子旗标通知渲染线程，避免多态框架与跨线程回调；同时把"事件/AI 候选排序执行"从并行评估中分离以保证确定性。

## 局限与未验证项
- 外部库（DataContainer、TBB/并发原语、`ve::` 向量库、moodycamel、LLVM）源码不在仓库内，其内部调度细节为基于调用点的归纳。
- `ai_campaign.cpp:91` 疑似恒假条件、单人 alt 人口路径等价性未运行验证；`docs/rules.md` 规则与现行代码有代差。
- 未运行仓库脚本与程序，无实测性能数字；`tests/profiling_tests.cpp` 基准已注释；GUI/渲染/声音/字体子系统未逐文件精读。
- `assets/` 缺 Vic2 的 `common/`、`history/`、`map/` 数据文件，无法核对真实 goods/省模板数值；`launcher/`、`SaveEditor/`、`DbgAlice/` 未读源码。

## 关键源码路径
- `src/gamestate/dcon_generated.txt:1472,3983,4891,5353,5571,6207` — schema 核心对象与容量/策略
- `src/gamestate/system_state.cpp:4937,5701,5592,745,5200` — `single_game_tick`/`game_loop`/checksum/`render`/经济日更调用
- `src/gamestate/commands_containers.hpp:10-27,29-178` 与 `src/gamestate/commands.cpp:42-98,6120-6165,8350-8399` — 命令帧与 lockstep
- `src/gamestate/modifiers.hpp:41-104,106-275` 与 `src/gamestate/modifiers.cpp:429,923,989` — 修正袋
- `src/economy/price.hpp:13-51,59-99`；`src/economy/economy.cpp:1051-1070,5687-5789` — 价格与预模拟
- `src/economy/economy_production.hpp:51-59`；`src/economy/economy_production.cpp:2059`；`src/economy/economy_pops.cpp:525` — 生产/就业/消费
- `src/economy/demographics.cpp:2113-2137,2441-2456`；`src/economy/demographics.hpp:15-59` — POP 交错并行与量化
- `src/provinces/province_templates.hpp:174-322,470-574`；`src/provinces/province.cpp:101-200` — A*/Dijkstra/连通区
- `src/scripting/triggers.cpp:5914-5960`；`src/scripting/events.cpp:479-707`；`src/scripting/fif.hpp:13-22` — 脚本求值与 JIT 条件
- `src/ai/ai.cpp:33-100`；`src/ai/ai_campaign.cpp:91,117-200`；`src/ai/ai_influence.cpp:9-156`；`src/ai/ai_alliances.cpp:56-83,182-240` — AI 决策与疑似缺陷
- `src/network/network_containers.hpp:53-65,124-178`；`src/network/network.cpp:1583` — 联机状态与 OOS dump
- `src/headless_run.hpp:62-116`；`tests/determinism_tests.cpp:95-119,240-405` — 无头仿真与确定性测试
- 配套：`reports/17-project-alice/APPENDIX.md`（查表手册 A–G）、`ESSENCE.md`（16 条精华卡）、`READING_LOG.md`（逐文件台账）、`notes/`（5 篇 Agent Notes）。

## 置信度与推荐精读指数
- 置信度：高（核心结论有 100+ 条已核对 `路径:行号` 锚点，全文精读 40+ 源/测试/文档文件；未验证项已集中列出） | 精读指数：★★★★★（数据导向大战略引擎与确定性/联机工程的教科书级样本；建议至少精读 `dcon_generated.txt`、`system_state.cpp`、`price.hpp`、`demographics.cpp`、`determinism_tests.cpp`、`headless_run.hpp`） | 原文报告：`reports/17-project-alice/REPORT.md`（约 15400 中文字）
