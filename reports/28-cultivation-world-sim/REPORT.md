# 28-cultivation-world-sim 深度调研报告：Cultivation World Simulator（修仙世界模拟器）

## 0. 元信息与仓库速览

- 项目：Cultivation World Simulator（修仙世界模拟器，英文名 AI Cultivation World Simulator）
- 仓库 URL：https://github.com/4thfever/cultivation-world-simulator
- 本地路径：`E:\新worldbox项目调查\参考项目\repos\28-cultivation-world-sim`
- commit：`471fe745e7c3d582048d647257c74ae566cd235f`（2026-08-16，提交信息 `update: version to v4.2.1`；`static/config.yml:2` 的 `meta.version` 同为 `"4.2.1"`）
- 许可证：CC BY-NC-SA 4.0（`LICENSE:1`，知识共享 署名-非商业性使用-相同方式共享 4.0；前端 `web/package.json` 的 `license` 亦为 `CC-BY-NC-SA-4.0`）。对自研项目意味着只能吸收设计思路，不宜直接复制代码与素材。
- 规模：全仓 3618 个文件、约 367MB；扩展名分布中 `.png` 1601、`.py` 602、`.po` 534、`.ts` 194、`.txt` 176、`.json` 90、`.vue` 85、`.md` 76、`.csv` 61。排除美术与翻译资源后：`src/` 下 376 个 Python 文件共 51,293 行，`tests/` 下 164 个 Python 文件共 32,126 行，`tools/` 下 62 个 Python 文件；前端 `web/src/` 下 85 个 `.vue`（14,985 行）与 171 个 `.ts`（24,836 行）；`static/game_configs/*.csv` 共约 980 行数据表。
- 维护状态：活跃。仓库内置完整测试、Docker、桌面 Electron 打包（Epic/Steam/GitHub Release）、6 种语言与 i18n 流程；README 的功能清单几乎全部打勾，仅“远期展望”4 项未完成（`README.md:393-398`）。
- 一句话定位：一个以“天道（上帝视角）”观察的修仙世界模拟器——每个修士是一个由 LLM 做行为决策的独立 Agent，但所有数值、境界、行动可行性、战斗、宗门经济与势力演化都由确定性规则结算；LLM 负责“选什么动作、说什么话、写什么故事”，规则负责“能不能做、做成什么样”。技术栈为 Python 3.10+（FastAPI + uvicorn + WebSocket + asyncio）+ Vue 3/TypeScript/Pinia/PixiJS，数据以 CSV/YAML 配置为主、事件存 SQLite、存档为 JSON。

---

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

`README.md:40-48` 自述目标是“规则作为基石 + 全员 AI 驱动 + 涌现式剧情”。从源码看，其真正的工程命题可以归纳为三条：

1. **LLM 的输出必须被约束在可结算的游戏动作空间内**：每个角色每回合由 LLM 返回 JSON，其中 `action_name_params_pairs` 只能从本回合动态给出的动作清单里选（`src/classes/ai.py:76-105`、`src/classes/actions.py:39-58`）；动作在提交前还会再次执行 `can_start` 校验（`src/classes/core/avatar/action_mixin.py:99-116`）。
2. **“世界”是一个按月推进的异步状态机**：`Simulator.step()` 一次推进一个月，内部固定 29 个相位（`src/sim/simulator_engine/phase_registry.py:135-165`），每个相位可以 `await` 大量并行 LLM 调用。
3. **叙事是确定性事实的附加层**：所有业务先产生“事实事件”（`is_major`/`is_story` 区分长期记忆与 LLM 正文），再由 `StoryEventService` 按配置概率决定是否让 LLM 把小故事“扩写”出来（`src/classes/story_event_service.py:81-121`、`docs/specs/story-event-system.md`）。

### 1.2 顶层模块图与目录职责

```mermaid
flowchart TB
  subgraph Client[表现层 web/]
    Vue[Vue3 + Pinia + PixiJS<br/>GameCanvas/EventPanel/StatusBar]
  end
  subgraph Server[服务层 src/server]
    API[FastAPI /api/v1/query|command<br/>/api/settings /ws]
    RT[GameSessionRuntime<br/>mutation 串行锁]
    LOOP[GameLoopRunner<br/>每 1s 调 sim.step 并广播 tick]
    SVC[services: lifecycle/roleplay/save/query/command]
  end
  subgraph Sim[模拟层 src/sim + src/systems + src/classes]
    SIM[Simulator + 29 SimulationPhase]
    AI[LLMAI / single_choice / story / sect_decider]
    SYS[战斗/修炼/宗门/机会/秘密/聚会/命运]
    ENV[World / Map / Region / Avatar]
  end
  subgraph Infra[基础设施]
    LLM[utils/llm client 信号量+JSON重试]
    DB[(Events SQLite)]
    CFG[static/config.yml + CSV + PO 模板]
  end
  Vue <-->|REST + WebSocket| API
  API --> SVC --> RT --> SIM
  LOOP --> RT
  SIM --> AI & SYS & ENV
  AI --> LLM
  SYS --> DB
  ENV --> CFG
```

| 目录 | 职责 | 关键文件 |
|---|---|---|
| `src/classes/` | 领域模型：Avatar、World、Sect、Event、Action/MutualAction、物品、环境 Region/Tile、Effect、关系、Gathering、POI、WorldLore | `core/avatar/core.py`、`core/world.py`、`core/sect.py`、`action/action.py`、`event.py` |
| `src/systems/` | 规则系统：修炼、战斗、宗门决策/随机事件、奇遇/霉运、命格、机会、世界秘密、聚会、阵法、天劫、世界设定重写、背景板 NPC、单次选择 | `battle.py`、`cultivation.py`、`fortune.py`、`world_lore_rewrite/`、`background_npc/service.py`、`single_choice/engine.py` |
| `src/sim/` | 模拟编排：Simulator、phase 注册与运行、管理器（Avatar/Sect/Event/Mortal/Deceased）、角色初始化（约束求解）、存读档 | `simulator_engine/phase_registry.py`、`avatar_init/planning.py`、`save/`、`load/` |
| `src/server/` | HTTP/WS 服务、会话运行时、后台循环、业务服务（生命周期、角色扮演、存档、查询、命令）、对外 v1 API | `loop/runner.py`、`runtime/session.py`、`init_flow.py`、`services/roleplay_service.py` |
| `src/config/` | 只读静态配置、用户设置 schema（settings.json/secrets.json）、数据目录 | `settings_schema.py`、`data_paths.py` |
| `src/utils/llm/` | LLM 客户端（OpenAI/Anthropic 兼容）、任务→模型档位路由、JSON 解析、测试模式 fallback | `client.py`、`config.py`、`parser.py`、`test_mode_fallbacks.py` |
| `static/` | 配置与数据：`config.yml`、30+ CSV 表、官方地图预设、6 语言模板与 `.po` | `static/config.yml`、`game_configs/maps/*/map.json`、`locales/*/templates/*.txt` |
| `web/` | 前端：Vue3 + Pinia + PixiJS(vue3-pixi) + Naive UI | `docs/frontend.md`、`web/src/stores/`、`web/src/components/game/` |
| `tests/` | 164 个 pytest 文件；另有前端 vitest/playwright 测试 | `tests/test_backend_phase2_architecture.py` 等 |

### 1.2.1 全模块覆盖表（项目顶层目录/大型子系统，逐项核对）

| 模块 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/classes/` | 全部领域对象与静态模型 | `core/avatar/core.py`、`core/world.py`、`action/action.py`、`event.py`、`relation/relations.py` | 部分全文精读（avatar/action/event/relation 全文） | dataclass+Mixin 富对象；动作注册表；事件不可变事实 | 动作空间声明式元数据；双轨关系；事件事实/故事分离 |
| `src/systems/` | 规则系统集合 | `battle.py`、`cultivation.py`、`fortune.py`、`sect_decider.py`、`world_lore_rewrite/` | 部分全文精读（battle/cultivation 核心段、story、rewrite runner/validation） | 确定性数值公式 + 少量 LLM 决策/文本，按 `StoryEventKind` 概率控故事 | 战斗公式；分块重写+校验+fallback；背景板 NPC 零成本层 |
| `src/sim/` | 模拟编排、管理器、初始化、存读档 | `simulator_engine/phase_registry.py`、`save/`、`load/`、`avatar_init/planning.py` | 主循环/存读档全文精读 | 29 相位顺序执行；`StepContext` 快照；section 化存档 | 相位管线；存档 section 注册顺序；两阶段关系重建 |
| `src/sim/simulator_engine/` | 单步管线实现 | `simulator.py`、`phase_runner.py`、`finalizer.py`、`phases/*` | 全文精读 | reset 中断、事件集中入库、月度推进 | 编排与业务分离；可中断 step |
| `src/server/` | FastAPI 服务、运行时、循环、业务服务 | `loop/runner.py`、`runtime/session.py`、`init_flow.py`、`services/roleplay_service.py` | 全文精读核心 6 文件 | runtime mutation 锁；WS 增量 tick；初始化 7 阶段；扮演决策边界 | 单锁串行世界写；prepare/LLM/commit 三段式不持锁 IO；稳定 v1 query/command |
| `src/config/` | 设置 schema 与数据目录 | `settings_schema.py`、`data_paths.py`、`settings_service.py` | schema/data_paths 全文 | Pydantic 三层配置；`CWS_DATA_DIR` 持久化 | 静态/用户/单局三层配置分离，密钥只落 `secrets.json` |
| `src/utils/llm/` | LLM 网关 | `client.py`、`config.py`、`parser.py`、`test_mode_fallbacks.py` | 全文精读 | 信号量+线程池 urllib；task 分档；JSON5 重试；测试模式封闭 | 统一任务名路由 + 确定性 fallback + 未知任务失败封闭 |
| `src/utils/` | 通用工具 | `config.py`、`df.py`、`strings.py` | 全文/分段 | OmegaConf 静态配置；CSV 说明行解析与 i18n 注入 | CSV 两行表头（字段+说明）适合策划维护 |
| `src/run/` | 地图/静态数据加载与快照 | `load_map.py`、`map_source.py`、`map_snapshot.py`、`static_catalog.py` | 分段 | region_rows→tile 推导；全量地图快照 | region 为语义真源、地图可快照回放 |
| `src/i18n/` | 翻译与模板解析 | `__init__.py`、`template_resolver.py`、`story_styles.py` | 检索 | `.po`→`.mo`，按 locale 选择模板目录 | 运行期生成内容的提示词也走 locale 模板 |
| `static/` | 配置、数据表、模板、locale | `config.yml`、`game_configs/*.csv`、`maps/*/map.json`、`locales/*/templates/*.txt` | config.yml 全文 | 30+ CSV + 3 张官方地图 + 28 个模板/语言 | 数值与文案完全数据驱动 |
| `web/` | Vue3 前端表现层 | `stores/world.ts`、`socketMessageRouter.ts`、`components/game/*`、`api/*` | stores 全文，组件按文档/检索 | Pinia + shallowRef + PixiJS；revision 去重增量合并 | 服务端权威 + 增量 tick + DTO mapper 收口 |
| `tests/` | 后端自动化测试 | 164 个 `test_*.py`、`conftest.py` | 抽样（conftest/test_llm_test_mode） | mock LLM 与 `test_mode` 双保险；架构约束测试 | 架构分层测试（phase2-4）与规则模式集成测试 |
| `tools/` | 构建/地图/i18n/打包脚本 | `map_creator/`、`map_presets/`、`i18n/`、`package/` | 仅目录盘点 | 地图校验/预览、`.mo` 构建、桌面/Steam/Epic 发布 | 地图“可看预览再定稿”的编辑流程 |
| `docs/` | 设计与维护文档 | `specs/*.md`、`frontend.md`、`map-design-notes.md` | 重点 6 篇 | spec 记录“当前已落地实现”，含非目标清单 | 每系统一份“当前结论 + 非目标 + 限制”文档 |
| `deploy/`、`desktop/`、`desktop-eos-helper/` | Docker 与 Electron 桌面壳 | `deploy/Dockerfile.*`、`desktop/` | 未读（仅 README/文档） | 前端 nginx 反代 + 后端容器；Electron 启后端 | Docker 健康检查覆盖代理链路 |
| `.cursor/` | 仓库级 AI 规则/技能/命令 | `.cursor/rules/*.mdc`、`skills/` | 经 `AGENTS.md` 摘要 | 硬约束清单进入 AGENTS.md 供代理读取 | 把架构约束写成 agent 可执行的规则文件 |
| `assets/` | 美术/音频资源 | 1601 个 PNG、5 个 mp3 等 | 忽略（目录统计） | 无业务逻辑 | 不适用 |

### 1.3 依赖方向与入口

- 后端入口 `src/server/main.py:1-198`：创建全局 `game_instance = create_default_game_state()` 与 `runtime = GameSessionRuntime(game_instance)`（`src/server/main.py:175-177`），随后由 `src/server/host_app.py` 装配路由并启动 uvicorn。
- 领域层不依赖 `server`；唯一例外是通过 `world.runtime` 上的 `DecisionBoundaryGateway` 协议让“角色扮演暂停”反向作用到模拟相位（`src/sim/runtime_capabilities.py:18-27`、`src/classes/action` 无关），这是有意的端口-适配器边界。
- LLM 调用必须走 `src.utils.llm.client`（`AGENTS.md` 3.1 的 `llm-integration.mdc`），模板路径由 `CONFIG.paths.templates` 决定，随内容语言切换（`src/utils/config.py:54-80`）。
- 前端入口 `web/src/App.vue` 按 `useAppShell` 的 `scene + overlay` 状态机渲染（`docs/frontend.md` 3.3-3.4）。

### 1.4 一次典型运行的数据流

1. 玩家在开局面板提交 `RunConfig`（`src/config/settings_schema.py:91-114`：`init_npc_num`、`sect_num`、`world_lore`、`map_id`、`world_secret_id`、`test_mode` 等）→ `POST /api/v1/command/game/start`。
2. `perform_game_initialization` 按 7 个阶段推进（`src/server/init_flow.py:208-310`）：0 扫描资源/重置静态数据 → 1 加载地图 + 建立 SQLite 事件库 + 王朝 → 2 生成世界设定重写（LLM，可跳过）→ 3 随机抽选启用宗门 → 4 生成初始 NPC → 5 为每个角色生成长期目标与身世（LLM 并发）→ 6 暂停状态下跑一次 `sim.step()` 产出初始事件 → `ready`。
3. 后台 `GameLoopRunner.run_forever()` 每 1 秒执行一次 `run_once()`（`src/server/loop/runner.py:35-72`）：若未暂停且在 `ready` 状态，则在 `runtime.run_mutation()` 互斥锁内 `await sim.step()`，随后通过 WebSocket 广播 `tick` 负载（`src/server/loop_runtime.py:87-113`）。
4. 前端 `worldStore.handleTick(payload)` 合并增量角色状态、追加事件、更新天象（`docs/frontend.md` 3.2）。
5. 玩家通过 REST 命令（暂停、设定长期目标、调整角色、存档、扮演等）修改世界，所有写入同样走 `runtime.run_mutation()` 串行化（`src/server/runtime/session.py:252-289`）。

---

## 2. 核心模拟循环与时间调度

### 2.1 时间模型

- 时间粒度是“月”：`MonthStamp` 是一个 `int` 子类，`0年1月=0`，每月 +1；`get_month()` 为 `self % 12 + 1`，`get_year()` 为 `self // 12`（`src/systems/time.py:28-45`）。开局年份来自 `static/config.yml:58` 的 `start_year: 100`。
- 没有“固定 step 秒数/变速倍率”的游戏内时间概念：真实时间上后台循环固定 1 秒一次尝试推进 1 个月（`src/server/loop/runner.py:39-41`），实际速度由 LLM 调用耗时决定；`is_paused` 与角色扮演的 `roleplay_auto_paused` 共同决定是否跳过本次 step（`src/server/runtime/session.py:201-202`、`src/server/loop/runner.py:45-46`）。未见 2x/4x 倍速实现，[推断]“倍速”只能通过“暂停→继续”或降低模型档位间接影响。

### 2.2 单步 29 相位

`Simulator.step()` 注释列出 20 条流程，实际注册表为 29 个 `SimulationPhase`（`src/sim/simulator_engine/phase_registry.py:135-165`），由 `SimulationPhaseRunner.run()` 顺序执行、自动 `await` 可等待结果，并在每个相位后检查 `reset_requested`（`src/sim/simulator_engine/phase_runner.py:29-43`）。顺序与作用：

| # | 相位 | 作用 | 同步/异步 |
|---|---|---|---|
| 1 | `update_perception_and_knowledge` | 按观察半径刷新 `known_regions`，无洞府者自动占据无主修炼区 | 同步 |
| 2 | `long_term_objective_thinking` | 全员检查是否需要刷新 5–10 年长期目标（LLM） | 并发 async |
| 3 | `process_gatherings` | 拍卖会/秘境/武道会/宗门传道（开局年不触发） | async |
| 4 | `decide_actions` | 对“空闲且无计划”的角色批量 LLM 决策生成行动链 | 并发 async |
| 5 | `commit_next_plans` | 将计划队列首个动作提交为 `current_action`（触发 `start`） | 同步 |
| 6 | `execute_actions` | 逐角色 `tick_action()`；若 tick 中无缝换新动作，同月最多补跑至 `max_action_rounds_per_turn=3` 轮 | async |
| 7 | `check_opportunities` | 机缘到期/抵达目标结算 | async |
| 8 | `world_secret_discovery` | 世界秘密碎片发现（按区域/城市/顿悟概率） | async |
| 9 | `handle_interactions_first` | 按事件处理交互（第一轮） | 同步 |
| 10 | `evolve_relations` | 关系演化相位 | async |
| 11 | `resolve_death` | HP≤0 或寿元耗尽结算死亡，原地移除 `living_avatars` | 同步 |
| 12 | `treasure_lifecycle` | 宝物 POI 生命周期 | 同步 |
| 13 | `discover_pois` | 角色发现 POI | 同步 |
| 14 | `update_age_and_birth` | 年龄、凡人清理、觉醒、出生 | 同步 |
| 15 | `backstory_generation` | 为无身世角色生成身世（LLM，一次性） | 并发 async |
| 16 | `passive_effects` | 丹药过期、蛊效果、临时效果、奇遇/霉运/命格、机缘生成 | 并发 async |
| 17 | `autonomous_custom_creation` | 角色自主触发“自创功法/装备”（LLM，低概率） | 并发 async |
| 18 | `random_minor_events` | 小型随机事件（LLM，每人 0.01 概率） | 并发 async |
| 19 | `background_npc_events` | 模板化“背景板 NPC”事件（不调用 LLM） | 同步 |
| 20 | `sect_random_event` | 宗门随机事件（0.03/月，LLM 生成原因片段） | async |
| 21 | `sect_wars` | 交战宗门成员相遇即结算战斗 | async |
| 22 | `nickname_generation` | 达到大事 3/小事 25 门槛者生成绰号（LLM） | 并发 async |
| 23 | `update_celestial_phenomenon` | 天地灵机切换（每年 1 月检查到期） | 同步 |
| 24 | `update_city_population` | 城市人口 logistic | 同步 |
| 25 | `update_dynasty_and_officials` | 皇帝继位/死亡、官员声望衰减 | 同步 |
| 26 | `handle_interactions_second` | 第二轮交互（消费本轮新事件） | 同步 |
| 27 | `update_calculated_relations` | 计算型二阶关系 | 同步 |
| 28 | `annual_maintenance` | 仅 1 月：榜单、宗门更新、宗门决策/思考、清理长期死者与过期 POI | async |
| 29 | `finalize_step` | 记录指标、事件去重、为大事追加“亲密关系观察者”、集中入库、日志、`month_stamp + 1` | 同步 |

排序原因在源码注释中可见：先“感知→目标→决策→提交→执行”形成当月行动闭环，再结算交互/死亡/年龄/被动事件，第二轮交互消费新产生的事件，最后年度维护与统一入库（`src/sim/simulator_engine/simulator.py:22-48`）。`SimulationStepContext` 在每步开始时抓一次 `living_avatars` 快照，后续只允许各相位显式修改（如死亡相位原地 `remove`），事件统一用 `ctx.add_events()` 收集（`src/sim/simulator_engine/context.py:11-40`）。

### 2.3 动作多轮与“新动作补跑”

`execute_actions` 首轮让所有角色各 `tick_action()` 一次；若某动作在 `step` 中通过抢占切换了 `current_action`，`_new_action_set_this_step` 会置真并进入重试集合，同月最多补跑 `max_action_rounds_per_turn` 轮（`src/sim/simulator_engine/phases/actions.py:50-102`、`src/classes/core/avatar/action_mixin.py:169-184`）。这保证“逃跑失败→立刻反击”“接受攀谈→进入 Conversation”这类链式反应在同月完成。

### 2.4 事件队列与交付

- 运行期没有独立消息总线/延迟任务队列；唯一“队列”是角色身上的 `planned_actions`（`ActionPlan` 列表，含 `priority/expiry_month/max_retries` 字段但当前提交逻辑未使用优先级）与 `_pending_events`（`src/classes/action_runtime.py:43-77`、`src/classes/core/avatar/action_mixin.py:74-124`）。
- 每步结束 `finalize_step` 以 `event.id` 去重，把 `is_major=True` 且非 `is_story`、非特殊类型的事件，为其 `related_avatars` 的直系/亲密关系人追加 `EventObservation`（`propagation_kind="close_relation_major"`），再逐条写入 `EventManager`（SQLite），最后推进月份（`src/sim/simulator_engine/finalizer.py:16-56`）。
- 注意：本月事件要在 `finalize_step` 才入库，因此同一 step 内后续相位（如关系演化、第二轮交互）读取 `event_manager` 时看到的是截至上月的事件，这是“月结算”语义的自然结果，[推断] 若未来需要日内因果传播需显式扩展。

### 2.5 暂停与重置

- 暂停由 `runtime.is_effectively_paused()` 控制，角色扮演在决策边界自动置 `roleplay_auto_paused=True`（`src/server/runtime/session.py:195-217`）。
- 重置/读档/开局通过 `request_reset()` 置标志，`SimulationPhaseRunner` 在每个相位后抛出 `SimulationStepAborted` 提前结束，避免半途状态污染（`src/sim/simulator_engine/phase_runner.py:24-43`、`src/server/runtime/session.py:152-159`）。

---

## 3. 世界生成与环境模拟

### 3.1 没有程序化地形：官方预设 + 区域优先

本项目**不是** WorldBox 式的元胞自动机/噪声地形模拟器。`docs/map-design-notes.md` 明确写道：“地图第一版不做动态生成，也不做复杂地理沙盒……官方地图预设 + 地图快照”。当前只有 3 张固定尺寸（84×60）的官方地图：`classic`（九州中土）、`island_seas`（沧海诸洲）、`mountain_frontier`（万山边境），见 `static/game_configs/maps/` 与 `src/run/map_presets.py`。

地图真源是 `map.json`（schema v2）：`region_rows` 是 `height × width` 的整数矩阵，`-1` 表示荒野（使用 `wilderness_tile`），其余为 region id；`region_overrides` 给特定地图覆盖区域名与描述；`landmarks` 指定大型图像位置（`docs/specs/region-first-map-system.md`）。运行时先用 `derive_tile_rows_from_region_rows` 从 region 矩阵 + `region_tile.csv` 推导出 tile 类型矩阵，再创建 `Tile`（`src/run/load_map.py:30-118`、`src/run/map_source.py`）。

### 3.2 区域与地块模型

- `TileType` 共 22 种（`PLAIN/WATER/SEA/MOUNTAIN/FOREST/CITY/DESERT/RAINFOREST/GLACIER/SNOW_MOUNTAIN/VOLCANO/GRASSLAND/SWAMP/CAVE/RUIN/FARM/SECT/ISLAND/BAMBOO/GOBI/TUNDRA/MARSH`，`src/classes/environment/tile.py:9-31`），但仅作视觉/语义标签，**无地形动力学**（无水/热/气压/侵蚀）。
- `Map` 用 `dict[(x,y) -> Tile]` 存储地块，另有 `regions`（唯一真源）、按类型分类索引、`landmarks`、`region_formations`、`region_cors`（`src/classes/environment/map.py:10-48`）。
- `Region` 四类：`NormalRegion`（动物/植物/矿脉列表，可狩猎/采集/采矿）、`CultivateRegion`（单一五行灵气类型 + 密度，可被角色占为洞府）、`CityRegion`（商店物品、人口）、`SectRegion`（宗门总部，本门弟子修炼等效灵气密度 5）（`src/classes/environment/region.py:104-300`、`src/classes/action/respire.py:69-86`）。
- 资源静态配置：`normal_region.csv` 19 行、`cultivate_region.csv` 8 行、`city_region.csv` 6 行、`sect.csv` 15 行、`region_tile.csv` 44 个 region 映射（wc -l 减表头说明行）。
- 官方在地图规模与语义上做了明确取舍：三张图统一尺寸、不新增 region、不新增地块类型，只改形状与位置（`docs/map-design-notes.md`），以换取“社会模拟”的开发预算。

### 3.3 唯一的“环境动态”

- **天地灵机（`CelestialPhenomenon`）**：世界级 buff/debuff，开局生成、每年 1 月检查持续年数到期后随机切换，并产出公开事件注入所有角色 prompt 的 `world_info`（`src/sim/simulator_engine/phases/world.py:152-196`、`src/classes/core/world.py:88-96`）。
- **城市人口**：标准 logistic 月度增长 `dP = r·P·(1 - P/K)`，`r=0.03`（`MONTHLY_GROWTH_RATE`），钳制在 `[0, capacity]`（`src/classes/environment/region.py:244-268`、`src/sim/simulator_engine/phases/world.py:199-203`）。
- **感知与探索**：观察半径按境界 3/5/7/9（练气→元婴）+ `extra_observation_radius`，用曼哈顿距离、包围盒剪枝扫描，观察到新 region 就写入 `known_regions`（`src/classes/observe.py:11-30`、`src/sim/simulator_engine/phases/world.py:32-92`）。这构成**信息隔离**：LLM prompt 里的世界地图信息只包含 `known_regions` 内的区域并附带“距离/预计月份”（`src/classes/environment/map.py:93-129`、`region.py:78-86`）。
- **资源再生**：未见到植物/矿脉的存量或再生模型，采集/狩猎/采矿直接按 CSV 权重产出材料（[归纳] 资源是静态表 + 概率掉落，不是生态模拟）。

---

## 4. 实体、AI 与任务系统

### 4.1 实体表示：dataclass + Mixin 的富对象

`Avatar` 是一个 `@dataclass`，通过多重继承组合 `AvatarSaveMixin`、`AvatarLoadMixin`、`EffectsMixin`、`InventoryMixin`、`ActionMixin`（`src/classes/core/avatar/core.py:63-70`）。主要字段（`core.py:75-161`）：

| 类别 | 字段 |
|---|---|
| 身份 | `id`(str uuid)、`name`、`birth_month_stamp`、`age`、`gender`、`race`、`root`（灵根）、`personas`（3 个，`config.yml:143`） |
| 位置 | `pos_x/pos_y`、`tile`、`known_regions:set[int]`、`owned_regions` |
| 修行 | `cultivation_progress`、`technique`、`weapon`/`auxiliary`/`weapon_proficiency`、`hp`、`magic_stone`、`materials` |
| 社会 | `relations:dict[Avatar, RelationState]`、`archived_relations`、`computed_relations`、`sect`/`sect_rank`/`sect_contribution`、`alignment`、`official_rank`/`court_reputation` |
| AI | `current_action: ActionInstance`、`planned_actions:list[ActionPlan]`、`thinking`、`short_term_objective`、`long_term_objective`、`emotion`、`backstory`、`nickname`、`fate_revelation`、`goldfinger` |
| 效果 | `elixirs:list[ConsumedElixir]`、`temporary_effects`、`persistent_effects` → `recalc_effects()` 聚合为 `effects` dict |
| 其他 | `world_secret_knowledge`、`metrics_history`（上限 1200 条≈100 年）、`children:list[Mortal]`、`born_region_id`、`cultivation_start_month_stamp` |

对象之间以**内存引用**相连（`avatar.tile`、`avatar.sect`、`relations` 的 key 是 Avatar 对象），但序列化只写 ID 或由加载器重建（`src/sim/save/avatar_save_mixin.py`、`src/sim/load/avatar_load_mixin.py`）。`__hash__` 基于 `id`，所以 Avatar 可作为 dict key（`core.py:671-675`）。

### 4.2 动作系统：注册表 + 声明式元数据 + 动态参数选项

- 继承体系：`Action`（抽象基类）→ `DefineAction`（`execute()` 负责长动作计时并调 `_execute`）→ `InstantAction`（一次完成）/`TimedAction`（`duration_months`，按月执行 `_execute` 并在末月 `COMPLETED`）；`LLMAction` 标记“仅社会后果、无需规则反应”的动作（`src/classes/action/action.py:47-283`）。
- **实际可执行动作**必须实现 `ActualActionMixin` 的 `can_start/start/step/finish`，并通过 `@register_action(actual=True)` 注册进 `ActionRegistry`（`src/classes/action/registry.py:5-57`、`action.py:206-255`）。当前 `src/classes/action/` 共 48 个 Python 文件、`mutual_action/` 14 个文件（含 Attack/Confess/Conversation/DualCultivation/Gift/Impart/Occupy/Play/Spar/SwearBrotherhood/Talk 等）。
- 每个动作类声明多语言 ID（`ACTION_NAME_ID/DESC_ID/REQUIREMENTS_ID`）、`EMOJI`、`PARAMS`（参数类型）、`PARAM_OPTION_SOURCES`（动态可选值来源）、`ACTION_CD_MONTHS`、`IS_MAJOR`（是否进入长期记忆）（`action.py:54-98`、`mutual_action/mutual_action.py:42-77`）。
- **动态参数选项是防幻觉的关键**：`build_param_options()` 根据 `ParamOptionSource` 枚举（城市商店物品、可赠物品、可观察角色、已知区域、洞府、材料境界、方向、蛊、阵法、已知 POI/墓碑/宝藏）生成最多 20 个合法候选（`MAX_PARAM_OPTIONS=20`），随动作描述一起放进 prompt（`src/classes/action/param_options.py:12-40`、`src/classes/actions.py:22-58`）。
- **prompt 裁剪**：`get_action_infos(avatar)` 会实例化每个动作并调用 `can_possibly_start()`，把“绝对不可能”的动作（如未到瓶颈时的 Breakthrough、道统不允许的 Respire）从清单剔除，减小 prompt（`src/classes/actions.py:39-52`、`action/breakthrough.py:46-47`、`action/respire.py:32-37`）。
- **校验与容错**：`commit_next_plan()` 对每个计划依次 `create_action → 参数必须是 dict → can_start(...)`，任一失败记 warning 并跳到下一个计划；全部失败则角色本月无动作（`src/classes/core/avatar/action_mixin.py:74-124`）。计划项 `ActionPlan` 还带 `priority/expiry_month/max_retries/attempted`，但提交逻辑目前未消费这些字段（[归纳] 属于为后续调度预留的空壳）。

### 4.3 LLM Agent 工作流：单次结构化 JSON，而非工具调用

这是本项目最值得注意的架构事实：**没有 function calling / ReAct / 多轮工具循环**。`LLMAI._decide()` 为每个待决策角色并发构造一个字典，填进中文模板 `ai.txt`，要求模型一次性返回：

```json
{ "<avatar_name>": {
    "avatar_thinking": "...", "current_emotion": "平静",
    "short_term_objective": "...",
    "action_name_params_pairs": [["MoveToRegion", {"region_name": "..."}], ...] } }
```

实现见 `src/classes/ai.py:50-120` 与模板 `static/locales/zh-CN/templates/ai.txt:1-41`。要点：

1. **输入状态注入**（`ai.py:55-77`）：
   - `world_info`：仅角色已知区域（含灵气描述、距离/预计月份）+ `world_info.csv` 静态世界知识 + 当今天象；
   - `world_lore`：本局世界观与历史文本（可由玩家输入，并在开局用它重写地名/宗门/功法/装备文案）；
   - `general_action_infos`：当前可用动作的 JSON（描述、条件、参数 schema、动态 `param_options`、冷却）；
   - `avatar_info`：`get_expanded_info(detailed=True)` 的文本化信息——属性、灵根、功法、装备、性格、宗门、关系摘要（最多 8 行）、**最近 10 条大事 + 10 条小事**（`config.yml:148-150` `major_event_context_num/minor_event_context_num: 10`，`src/classes/core/avatar/info_presenter.py:497-540`）、近邻最多 8 人；
   - `avatar_ai_context`：结构化专用上下文 `build_avatar_prompt_context()`，含 `self_profile`（种族行为优先级、境界、HP、灵石、当前动作、情绪、长短期目标、外挂、机缘、世界秘密知识）、`sect_context`（宗门规则、是否处于战争、交战宗门列表与战争月数）、`local_world`（所在区域信息 + 附近角色 id/姓名/境界/宗门）、`recent_memory`（大事 4 条 + 小事 4 条）、`decision_hints`（HP<50% 优先自保、战争优先宗门职责）（`src/classes/core/avatar/prompt_context.py:9-120`）；
   - `player_command`：常规决策恒为空串（`ai.py:73`），只有角色扮演模式主动提交指令时才填入（见 §10）。
2. **输出解析与容错**（`ai.py:83-120`）：兼容 `[[name, params], ...]` 与 `[{action_name, action_params}]` 两种形态，`null` 参数转 `{}`；无有效动作则跳过该角色（保持无动作，下回合再决策）；`current_emotion` 非法值回退 `CALM`；`avatar_thinking/short_term_objective` 写入角色。
3. **动作链**：一次可返回多个动作按序入队（`load_decide_result_chain`），后续月份逐个提交，避免空闲角色每月都调 LLM（`src/classes/core/avatar/action_mixin.py:41-66`、`src/sim/simulator_engine/phases/actions.py:19-24` 只给“无 current_action 且无计划”的角色补决策）。
4. **JSON 解析**：`parse_json` 先用正则提取 markdown 代码块（json/json5），再退化为整体 `json5.loads`，失败抛 `ParseError`，`call_llm_json` 按 `ai.max_parse_retries=3`（`config.yml:34-35`）重试整次调用（`src/utils/llm/parser.py:8-50`、`src/utils/llm/client.py:437-458`）。
5. **互动动作的“异步回复 + 按月轮询”**（精读 `src/classes/mutual_action/mutual_action.py:358-388`）：`MutualAction.step()` 首次调用时用 `loop.create_task(self._call_response_resolution(target))` 发起 LLM 响应任务并立刻返回 `ActionStatus.RUNNING`，之后每个月的 `tick_action()` 检查 `task.done()`，完成则取回结果调用 `_handle_response_result()`（写入对方 `thinking`、执行 `_settle_response`，如接受攀谈则把 `Conversation` 以 `prepend=True` 入队并立刻 `commit_next_plan()`，见 `src/classes/mutual_action/talk.py:50-77`）并返回 `COMPLETED`。这意味着一次“对方是否接受”的 LLM 调用可跨多个月份而不阻塞整个世界循环；代价是任务句柄 `_response_task` 在动作被抢占/发起者死亡/被替换时没有取消逻辑（全文件仅 `:118`、`:367-380` 引用，无 `cancel()`），[推断] 会留下完成后无人消费的孤儿 Task。

### 4.4 记忆系统：SQLite 事件表 + 观察者传播

- `Event` 字段：`month_stamp/content/related_avatars/related_sects/is_major/is_story/event_type/render_key/render_params/subject_snapshots/id/created_at/observations`（`src/classes/event.py:14-59`）。
- SQLite schema（`src/classes/event_storage.py:91-150`）：`events` 主表、`event_avatars(event_id, avatar_id)`、`event_sects`、`event_observations(id, event_id, observer_avatar_id, subject_avatar_id, propagation_kind, relation_type)`，对 `month_stamp`、`is_major`、`avatar_id`、`observer_avatar_id` 等建索引；单连接 + `RLock` 串行化（`event_storage.py:74-76`）。
- 记忆读取：`get_major_events_by_avatar` / `get_minor_events_by_avatar`（`memory_scope=MAJOR/MINOR`，`audience=OBSERVED`）只返回“本人相关或作为观察者收到”的事件；若命中 `observations`，用 `render_observed_event` 把内容改写为观察者视角（“你得知 {subject} 被 {killer} 所杀”）（`src/sim/managers/event_manager.py:116-167`、`src/classes/event_renderer.py:10-40`）。
- **事件传播**：重大事件（死亡、击杀、结为道侣/师徒/义兄弟及普通 `is_major` 事件）只向“亲密关系人”传播一次：`get_close_relation_links` 按权重 90/70（父母/子女/道侣 90，义兄弟/师徒 70）选取观察者，追加 `EventObservation`，不入对方 `related_avatars`（`src/classes/close_relation_event_service.py:15-21,39-90`、`src/sim/simulator_engine/finalizer.py:27-47`）。击杀还会让死者亲友对凶手友好度 -70/-90（`close_relation_event_service.py:92-103`）。没有多跳传播，[推断] 信息基本限制在“自身 + 1 跳亲密关系”。
- 记忆的“压缩”只靠条数上限（大事/小事各 10 条、关系间各 10 条），没有摘要/向量检索。

### 4.5 其他 LLM 决策点：统一“有限选择”框架

当决策空间是有限枚举时，项目回避开放式 JSON，统一走 `single_choice`：`SingleChoiceRequest`（情境、选项 key/title/description、`fallback_policy`）→ `decide_single_choice()` 调 LLM 返回 `choice`，用 `normalize_choice_key` 校验，非法或异常则按 `FallbackPolicy`（如 `FIRST_OPTION`）兜底，且返回 `source=LLM/FALLBACK/PLAYER_ROLEPLAY`（`src/systems/single_choice/engine.py:14-79`、`142-148`）。使用方包括：互动动作的对方响应（`Talk/Confess/Spar/Gift` 等，`src/classes/mutual_action/mutual_action.py:166-222`）、宗门招人（`sect_decider.py:317-336`）、机缘装备换装（`src/systems/opportunity/outcomes.py:71-97`）、世界秘密是否公开（`src/systems/world_secret.py:355-430`）。玩家扮演时，目标角色若被玩家接管，`_maybe_wait_for_roleplay_choice` 会把 `asyncio.Future` 挂起等待玩家通过 API 选择（`engine.py:92-139`）。

### 4.6 关系系统：数值 + 身份双轨

- `RelationState` 维护 `friendliness`（-100..100）与 `identity_relations` 集合（师徒/父母/子女/道侣/义兄弟等）；`NumericRelation` 由阈值分级（敌人 -60、厌恶 -25、朋友 25、挚友 60，`config.yml:147-169`），带迟滞阈值 `transition_hysteresis=10` 与 12 个月冷却，且每年向 0 回归 2 点（有身份关系时 1 点）（`config.yml:151-161`、`src/classes/relation/relations.py`）。
- 增量来源两轨：① 固定表 `fixed_deltas` 按动作结局写死（表白接受 +35/+25、拒绝 -20/-8、双修 +12、结拜 +22、攻击 -25/-35 等，`config.yml:172-216`、`relation_delta_service.py:40-46`）；② 配置为 `llm` 的动作（conversation/talk/gift/spar/gathering/random_minor_event）调用 `relation_delta` 让 LLM 返回 `delta_a_to_b/delta_b_to_a`，**强制钳制在 [-6, 6]**（`config.yml:163-171`、`relation_delta_service.py:49-81`）。
- 身份关系的改变由 `RelationResolver.resolve_pair()` 通过 LLM 判定 `changed/change_type/relation/reason`，用枚举名解析后调用语义化方法（如 `become_lovers_with`），并支持 `ADD/REMOVE` 与批量 `run_batch()`（`src/classes/relation/relation_resolver.py:62-181`）。**但本轮精读确认：`RelationResolver.run_batch/resolve_pair` 在 `src/` 内没有任何调用点**（`rg` 仅命中定义、`tests/conftest.py:257` 的 mock 与单测），相位 9/26 的 `phase_handle_interactions` 已是空壳（仅把事件 id 记入 `processed_ids`，`src/sim/simulator_engine/phases/social.py:7-14`），`phase_evolve_relations` 只调用 `ensure_numeric_relation_state()` 刷新数值关系档位（`social.py:17-23`）。因此当前身份关系的产生来自动作结算（表白、结拜、收徒等）与初始化，而不是 LLM 自动判定——`relation_resolver` 任务、`relation_update.txt` 模板及其 `fast` 档位配置均属于历史遗留死路径。
- 关系的年度维护在 1 月的 `phase_update_calculated_relations` 完成：每人执行 `regress_yearly_friendliness()`（有身份关系每年回归 1、否则 2，并在归零时清档）+ `update_second_degree_relations()`（由父母/子女/师徒关系推导兄弟姐妹、祖孙、师兄弟姐妹、师祖/师孙等二阶关系）+ 刷新数值档位（`src/sim/simulator_engine/phases/social.py:26-33`、`src/classes/relation/relations.py:151-196`、`440-457`）。数值档位切换有 12 个月冷却与 10 点迟滞阈值（`relations.py:109-141`），身份关系对友好度设下限（道侣 20、义兄弟 20、师徒 10，`config.yml:170-173`、`relations.py:317-323`；代码内默认值 30/20/10 只在配置缺失时生效）。
- `Relation` 枚举把旧 `IS_FRIEND_OF/IS_ENEMY_OF` 标为“Deprecated compatibility aliases. New code should use friendliness-derived NumericRelation.”（`src/classes/relation/relation.py:23-25`），`set_relation()` 仍把二者转写为 ±35/±70 的友好度（`relations.py:224-231`），`get_possible_new_relations()` 仍会把它们列为候选（`relations.py:199-217`），说明新旧双轨尚未收干净。

### 4.7 寻路与空间

没有 A* 或网格寻路。移动是“按月按步长沿曼哈顿距离直线逼近”：`Move` 用 `clamp_manhattan_with_diagonal_priority` 在当前月步长（境界 2/3/4/5 + `extra_move_step`）内优先斜向移动（`src/classes/action/move.py:24-45`、`move_helper.py:4-45`、`src/systems/cultivation.py:146-151`）；`MoveToRegion` 等高级动作逐月推进 `Move`（未读全部实现，[推断] 以 `clamp` 逼近目标中心）。没有障碍物/地形通行代价。空间查询一律线性扫描 O(N)（`src/classes/observe.py:44-52` 注释明言）。

---

## 5. 宏观系统

### 5.1 宗门与势力

- `Sect` 字段：成员 dict、功法列表、`magic_stone`、`war_weariness`(0–100)、`total_battle_strength`、`influence_radius`、`orthodoxy_id`、`rule_id`、`accept_yao`、`periodic_thinking`、`last_decision_summary`（`src/classes/core/sect.py:41-94`）。
- 战力聚合用 log-sum-exp：`total_strength = max(s) + ln(Σ exp(s - max(s)))`，然后 `influence_radius = int(total_strength) // divisor + bias`（默认 divisor 8、bias 1，`config.yml:124-131`；`src/sim/managers/sect_manager.py:61-82`）。
- 领土由 `SectManager` 按中心点/距离权重/战力权重/噪声权重做格点归属与边界统计（`config.yml:128-133`、`sect_manager.py` 的 `SectTerritorySnapshot`）。`update_sects()` 每年 1 月刷新并结算灵石收入/成员维护（`member_upkeep_by_realm` 15/30/60/120，`config.yml:140-142`）。
- **宗门意志 AI**：每 `decision_interval_years=3` 年 1 月，对每个启用宗门构造 `SectDecisionContext`（基础/身份/实力/领土/经济/门规/外交目标/战争/可招募候选/成员候选/关系/历史摘要）→ `SectDecider.decide()` 调 LLM 产出计划（宣战/求和/招募/逐出/奖励功法/支援灵石），解析时用上下文中的合法 ID 集合白名单过滤（`src/classes/sect_decider.py:65-141`、`197-245`）；LLM 不可用或失败时 `plan=None`，各处理函数走“默认规则执行”。每 `thinking_interval_years=5` 年再调 `SectThinker` 生成 30–100 字的宗门“周期思考”仅作展示（`src/classes/sect_thinker.py:23-65`、`src/sim/simulator_engine/phases/annual.py:74-185`）。
- **宗门战争**：`World.sect_diplomacy` 维护外交关系修正、战争状态与战斗记录（`src/classes/core/world.py:129-214`、`src/classes/sect_diplomacy_state.py`）；`phase_handle_sect_wars` 每月遍历交战双方的可见角色对，相遇即用统一 `decide_battle` 结算，败者未死则传送回宗门总部，双方增加战争疲劳，胜者获得贡献（`src/sim/simulator_engine/phases/sect_war.py:32-134`）。
- 宗门随机事件：每月 0.03 概率，CSV 驱动（关系±、灵石±、收入± 带持续月数），LLM 仅生成“原因片段”文本（`src/systems/sect_random_event.py:22-150`、`config.yml:134`）。

### 5.2 修炼与战斗（全确定性）

- 修炼：4 大境界（练气/筑基/金丹/元婴）× 3 小阶段 × 10 级，共 120 级；每级所需经验 `100 + (next_level-1)*50 + realm_index*1000`；在 30/60/90/120 级进入瓶颈必须突破（`src/systems/cultivation.py:143-193`、`206-300`）。吐纳 `Respire` 持续 10 个月，经验按“洞府/宗门总部匹配灵根灵气密度 × 100，否则 50”结算（`src/classes/action/respire.py:26-102`）。
- 突破：成功率 = 基础 + `extra_breakthrough_success_rate` + 阵法加成，钳制 [0,1]；失败永久折寿并可致死；成功最大 HP 提升（`src/classes/action/breakthrough.py:49-114`）；筑基/金丹突破附带“天劫”小故事（`ALLOW_STORY_FROM_REALMS`，`breakthrough.py:16-21`）。
- 战斗公式借自《文明6》思路（`src/systems/battle.py:20-43`）：战斗力 = 境界基础(10/20/30/40) + 小阶段(0/2.5/5) + 效果加成 + 阵法 + 克制 3 点；胜率 `sigmoid(0.15 × 战力差)` 钳制 [0.01, 0.99]；伤害取 `randint(24,36) × 几何均值HP尺度 × ratio`（`ratio = 1.1·e^{0.04|diff|}`，保证胜者受伤严格更少）；暗杀成功率 10% ± 5%/境界差。战斗结果产生 `battle_result/battle_kill` 大事事件，可触发战斗小故事与“杀人夺宝”（`battle.py:116-184`、`253-350`）。

### 5.3 凡人与王朝

- `MortalManager` 管理凡人（`src/sim/managers/mortal_manager.py`），结婚生育有 `birth_rate_per_month=0.005`、每对至多 2 孩，每月出生/觉醒为修士（`config.yml:102-103`、`src/sim/simulator_engine/phases/lifecycle.py:67-84`）。
- 王朝只有极简模型：生成 `Dynasty` 与皇帝（规则随机姓名/寿命），皇帝老死则新皇继位并产出 major 事件；官员系统有品级与声望衰减（半年未理事开始掉声望可降级）（`src/sim/simulator_engine/phases/world.py:206-297`、`src/classes/official_rank.py`）。

### 5.4 大型聚会（Gathering）

`GatheringManager.check_and_run_all` 在每月相位 3 遍历注册的聚会类，满足 `is_start(world)` 则一次性 `execute` 结算（`src/classes/gathering/gathering.py:13-90`）：
- `Auction`（拍卖会）：后台“流通”中售出物品数达 `auction_trigger_count=5` 触发；先对参与者分批（每批 5 人）请求 LLM 给出对各物品的“需求分”（`auction_need.txt`，最高价者得），再产出事件与 100% 必出的聚会故事（`src/classes/gathering/auction.py:17-130`、`config.yml:105-107`）。
- `HiddenDomain`（秘境）：CSV 驱动（境界、危险概率、掉血比例、掉落概率、CD、开启概率），规则结算伤害/掉落。
- `Tournament`（天下武道会）：每 10 年 1 月，按天/地/人三榜取战力前 4 名两两按 `decide_battle` 淘汰赛，发放灵石奖励。
- `SectTeaching`（宗门传道）：每月 0.05 概率。
- 聚会固定 100% 追加 `is_story=True` 故事事件（`story_event_service.py:36-38`、`123-152`）。

### 5.5 随机世界事件与“叙事填充”

- **奇遇/霉运**：`fortune_probability/misfortune_probability=0.005`/月，每人可配置且可被角色效果修正；奇遇类型 6 种（兵器/辅助/功法/拜师/灵石/修为），规则随机产出物品/关系，再按 `world_fortune/world_misfortune` 概率（0.50/0.35）追加故事（`src/systems/fortune.py:28-45`、`314-340`、`585-600`、`config.yml:60-61`、`110-121`）。
- **机缘（Opportunity）**：概率 0.01，持续 60 月、冷却 12/60 月；目标 70% 指向区域、30% 指向角色；结果权重 装备 35 / 增益 35 / 空 20 / 受伤 10；到达目标后结算，经 `single_choice` 决定是否换装（`config.yml:63-77`、`src/systems/opportunity/phases.py:15-85`、`outcomes.py:20-33`）。
- **命格（FateRevelation）**：概率 0.005，一生一次；LLM 生成“触发文本 + 48 字内谶语”，用禁用词表（“预示/意味着/系统/属性/概率/飞升/必死…”）与标点黑名单校验，不合格直接丢弃（`src/systems/fate_revelation.py:19-70`）。
- **世界秘密**：CSV 定义秘密与碎片，区域 4%、城市 5%、顿悟 0.3% 月概率发现碎片；集齐可经 `single_choice` 决定公开或保密；角色只知道自己已获知的碎片，并注入 prompt 的 `world_secret_knowledge`（`src/systems/world_secret.py:36-38`、`161-180`、`355-430`）。
- **小型随机事件**：概率 0.01，CSV 定义类型（单人/双人、语气、关系倾向），LLM 生成 `event_text` 并钳制双方关系变化（`src/systems/random_minor_event_service.py:28-38`、`50-121`）。
- **背景板 NPC**：`background_npc_event.csv` 预先写好凡人市井场景文本（含触发条件、区域标签、权重、CD、月上限），按 `region_tick_prob=0.25`、`avatar_witness_prob=0.03`、`action_echo_prob=0.15` 触发，**不调用 LLM、不修改世界状态**（`src/systems/background_npc/service.py:30-99`、`static/game_configs/background_npc_event.csv`）。这是“低成本的群体感”方案。
- **其他**：阵法（7 种，CSV 覆盖默认参数，`src/systems/formation.py:34-112`）、蛊、天劫、外挂（Goldfinger）、POI（墓碑/宝藏，`src/classes/poi/`）、绰号、关系二阶计算等。

### 5.6 宏观与微观的耦合点

- 宗门每年根据成员战力/领土/灵石更新宏观实力；宏观“战争状态”又反向注入每个成员的 prompt 上下文（`prompt_context.py:52-87`）并驱动 `sect_wars` 的微观战斗。
- 聚会的宏观触发条件（如售出物品数、年份）驱动对全体角色的微观结算。
- 每年 1 月统一做年度维护，避免随机宏观逻辑散落在每月相位（`src/sim/simulator_engine/phases/annual.py:32-71` 注释）。

---

## 6. 关键数据模型与数据结构

### 6.1 World

`World` 是 `@dataclass`，字段（`src/classes/core/world.py:32-71`）：`map`、`month_stamp`、`avatar_manager`、`mortal_manager`、`event_manager`、`deceased_manager`、`poi_manager`、`current_phenomenon`/`phenomenon_start_year`、`dynasty`、`circulation`、`gathering_manager`、`world_lore`/`world_lore_snapshot`、`world_secret`、`start_year`、`ranking_manager`、`playthrough_id`、`sect_diplomacy`、`opportunity_manager`、`_sect_context`。工厂 `World.create_with_db()` 绑定 SQLite 事件库（`world.py:231-266`）。

```python
# src/classes/core/world.py:32-45（节选）
@dataclass
class World():
    map: Map
    month_stamp: MonthStamp
    avatar_manager: AvatarManager = field(default_factory=AvatarManager)
    mortal_manager: MortalManager = field(default_factory=MortalManager)
    event_manager: EventManager = field(default_factory=EventManager)
    deceased_manager: DeceasedManager = field(default_factory=DeceasedManager)
    poi_manager: POIManager = field(default_factory=POIManager)
    current_phenomenon: Optional["CelestialPhenomenon"] = None
    ...
```

### 6.2 事件与存储

`Event` 见 §4.4；SQLite 三张关联表 + 观察表（`src/classes/event_storage.py:91-150`）。查询契约 `EventQuery(avatar_ids, audience, memory_scope, sect_id, cursor, limit)` 在 SQLite 与内存两种后端保持同语义，游标分页（`src/sim/managers/event_manager.py:144-250`、`src/classes/event_query.py`）。

### 6.3 动作运行时

```python
# src/classes/action_runtime.py:25-52（节选）
@dataclass
class ActionResult:
    status: ActionStatus          # RUNNING/COMPLETED/FAILED/CANCELLED/INTERRUPTED
    events: List[Any]
    payload: Optional[Dict[str, Any]] = None
    next_action: Optional[tuple[str, Dict[str, Any]]] = None

@dataclass
class ActionPlan:
    action_name: str
    params: Dict[str, Any]
    priority: int = 0
    expiry_month: Optional[int] = None
    max_retries: int = 0
    attempted: int = 0
```

动作步骤支持“抢占”：`step()` 内可把新动作写入 `current_action`，`tick_action` 通过比较实例引用避免清掉新动作（`action_mixin.py:132-184`）。

### 6.4 枚举与配置表

- `Realm`/`Stage`（`src/systems/cultivation.py:6-141`）、`Alignment`、`EmotionType`、`Root`（五行灵根）、`Race`（人/狐/狼/鸟/蛇/龟等，`static/game_configs/race.csv`）、`TechniqueAttribute/Grade`、`WeaponType`。
- 数据表：`game_configs/` 下 30+ CSV（`sect.csv`、`technique.csv`(53 条)、`persona.csv`(88 条)、`race.csv`、`elixir.csv`、`weapon.csv`、`auxiliary.csv`、`fortune.csv`、`misfortune.csv`、`goldfinger.csv`、`world_secret.csv`、`hidden_domain.csv`、`formation.csv`、`random_minor_event.csv`、`background_npc_*.csv` 等），统一由 `src/utils/df.py:6-80` 读取（自动跳过第 2 行说明行、按 `name_id/title_id` 注入当前语言翻译）。
- 容器选型：以 `dict[str|int, Obj]` 索引为主，`set` 存 `known_regions`，`dict[Avatar, RelationState]` 存关系；无 SoA/ECS/句柄池。规模假设很小（默认 9 个初始 NPC、3 个宗门，`settings_schema.py:85-87`），[归纳] 因此线性扫描与 Rich OOP 完全够用，但把 NPC 数放大到数百/数千会首先在 LLM 成本与 O(N²) 的宗门战争/关系演化上遇到瓶颈。

### 6.5 核心字段表（字段 / 类型 / 容器与内存布局）

**（1）World（`src/classes/core/world.py:32-71`，AoS 富对象，单例引用图根节点）**

| 字段 | 类型 | 容器/布局与说明 |
|---|---|---|
| `map` | `Map` | `tiles: dict[(x,y), Tile]`、`regions: dict[int, Region]`（唯一语义真源，另有 `normal_regions/cultivate_regions/city_regions` 分类索引） |
| `month_stamp` | `MonthStamp(int)` | 不可变 `int` 子类，`year=stamp//12`，`month=stamp%12+1` |
| `avatar_manager` | `AvatarManager` | `avatars: dict[str, Avatar]`（含死者直到清理）、`dead_avatars`、`newly_born/newly_dead/removed` 增量集；`get_living_avatars()` 被每步快照 |
| `mortal_manager` / `deceased_manager` | `MortalManager` / `DeceasedManager` | 凡人列表与已故档案列表，按 ID/月份清理 |
| `event_manager` | `EventManager` | 持有 `EventStorage`（SQLite 单连接 + `RLock`）或内存列表（测试） |
| `poi_manager` | `POIManager` | `dict` 存墓碑/宝藏 POI，月度增量 `pop_updates()` 推前端 |
| `current_phenomenon` | `Optional[CelestialPhenomenon]` | 静态 CSV 对象引用 + `phenomenon_start_year` |
| `sect_diplomacy` | `SectDiplomacyState` | 关系修正列表、战争列表，按 `sect_a_id/sect_b_id` 规范化 key |
| `circulation` / `gathering_manager` | `CirculationManager` / `GatheringManager` | 售出物品流通池；聚会实例列表（类注册表生成） |
| `world_lore` / `world_lore_snapshot` | `WorldLore` / `dict` | 文本 + 重写前后快照（存档/还原用） |
| `opportunity_manager` | `OpportunityManager` | `active: dict[avatar_id, OpportunityRecord]` + 冷却表 |
| `sect_context` | `SectContext`（惰性属性） | `active_sect_ids: set[int]`，过滤 `existed_sects` |

**（2）Event 与 EventObservation（`src/classes/event.py:14-59`、`event_observation.py:9-16`、`event_storage.py:91-150`）**

| 字段 | 类型 | 存储/索引 |
|---|---|---|
| `id` | `str`（uuid4） | `events.id TEXT PRIMARY KEY`，`INSERT OR IGNORE` 幂等 |
| `month_stamp` | `int` | `INTEGER NOT NULL`，索引 `idx_events_month_stamp DESC`，游标为 `"{month_stamp}_{rowid}"` 复合键（`event_storage.py:398-408`） |
| `content` | `str` | `TEXT NOT NULL` |
| `related_avatars` | `Optional[list[str]]` | 拆到 `event_avatars(event_id, avatar_id)` 复合主键 + `idx_event_avatars_avatar_id` |
| `related_sects` | `Optional[list[int]]` | 拆到 `event_sects(event_id, sect_id)` + 索引 |
| `is_major` / `is_story` | `bool` | `BOOLEAN DEFAULT FALSE`；`is_major=True` 进长期记忆，`is_story=True` 只做正文展示不进长期记忆索引 |
| `event_type` / `render_key` / `render_params` | `str` / `str?` / `dict?` | `render_params` 以 JSON 文本落库，供前端模板渲染与观察者视角重写 |
| `subject_snapshots` | `dict[str, str]` | JSON 文本，人物被清理后事件仍可显示名字（旧库自动 `ALTER TABLE ADD COLUMN`，`event_storage.py:152-156`） |
| `observations` | `list[EventObservation]` | 运行时挂载，落库到 `event_observations(id, event_id, observer_avatar_id, subject_avatar_id, propagation_kind, relation_type)`；`related_avatars` 中每人自动补 `self_direct` 行（`event_storage.py:236-263`） |

**（3）RelationState（`src/classes/relation/relation.py:115-184`，每人 `relations: dict[Avatar, RelationState]`）**

| 字段 | 类型 | 语义 |
|---|---|---|
| `blood_relation` | `Relation | None` | 血缘关系单值（parent/child/sibling/kin/grand_*），互逆写入 |
| `identity_relations` | `set[Relation]` | 身份关系集合（师徒/道侣/义兄弟），可并存 |
| `friendliness` | `int` | -100..100，每次 `add/set_friendliness` 后 clamp 并套身份下限 |
| `last_numeric_relation` | `NumericRelation` | 档位缓存（敌人/厌恶/陌生/朋友/挚友），带迟滞与冷却 |
| `last_numeric_relation_change_month` | `int | None` | 上次切档月份，用于 12 个月冷却 |

存档布局：`relations` 以 `dict[str, dict]`（`other_id -> RelationState.to_save_dict()`）序列化，`materials` 为 `dict[int, int]`，武器/辅助装备只存 `weapon_id + weapon_special_data`，加载时对原型 `copy.copy()` 后回填 `special_data`（`src/sim/save/avatar_save_mixin.py:27-54`、`src/sim/load/avatar_load_mixin.py:110-130`），关系网络在全部 Avatar 加载完后由 Membership 阶段二阶段重建（`src/sim/load/avatar_load_mixin.py:234-236`、`src/sim/save/sections/load_restore.py:22-27`）。

---

## 7. 架构范式与解耦机制

- **主导范式：数据驱动 OOP + Mixin + 注册表 + 阶段式管线**，不是 ECS，也不是 Actor 模型。`Avatar` 是可变对象，系统函数直接读写字段；`Simulator` 只是相位编排器（`src/sim/simulator_engine/simulator.py:10-48`）。
- **避免“系统爆炸”的手段**：
  1. 新系统优先实现为 `simulator_engine/phases/*.py` 中的独立函数，`step()` 只做编排，共享状态走 `SimulationStepContext`（`AGENTS.md` 的 `simulator-logic.mdc`、`phase_registry.py` 索引）。
  2. 动作/聚会/自定义内容都走类注册表 + 装饰器，新增只需建类并在 `__init__.py` 导入（`action/registry.py`、`gathering/gathering.py:60-65`、`classes/custom_content.py:30-100`）。
  3. 事件统一“结果事件先行，故事后置”：`StoryEventService.maybe_create_story()` 是唯一故事入口，概率集中在 `config.yml:110-122`（`docs/specs/story-event-system.md`）。
  4. 服务端分 runtime / services / api 三层，mutation 统一走 `runtime.run_mutation()`（`src/server/runtime/session.py:252-289`、`docs/specs/external-control-api.md`）。
  5. 配置三层分离：静态只读 `static/config.yml`（`src/utils/config.py:1-63`）、用户设置 `settings.json/secrets.json`（`src/config/settings_service.py`、`data_paths.py`）、单局快照 `RunConfig`（`settings_schema.py:91-115`，随存档保存）。
  6. 可玩性/可测性：`RunConfig.test_mode` 用 `ContextVar` 作用域 + 每任务确定性 fallback，未知任务必须失败封闭，保证测试/演示不触网（`src/utils/llm/runtime_mode.py:1-28`、`test_mode_fallbacks.py:35-77`、`docs/specs/rule-based-test-mode.md`）。
- **依赖注入**：服务端使用 `HostDependencies`、`GameCommandDependencies`、`GameQueryDependencies` 等 dataclass 传参（`src/server/app_factory.py`、`services/game_command_service.py`），但领域层大量使用模块级全局注册表（`sects_by_id`、`techniques_by_id`、`game_configs`、`CONFIG`），测试靠 reload/上下文隔离。

---

## 8. 性能优化、并发与 GPU

### 8.1 LLM 并发与限流

- 所有 LLM 请求经 `call_llm()`：先取全局 `asyncio.Semaphore`（上限来自用户设置 `max_concurrent_requests`，默认 10、范围 1–50，`settings_schema.py:42-50`；`client.py:281-293`），再用 `asyncio.to_thread()` 在线程里用**原生 `urllib.request`** 同步请求（OpenAI 兼容 `/chat/completions` 与 Anthropic `/v1/messages`，超时 120s），避免阻塞事件循环（`client.py:296-434`）。
- 相位内用 `asyncio.gather` 全量并发：决策（`ai.py:80-81`）、长期目标/身世/绰号（`lifecycle.py:93-107`）、奇遇/霉运/命格（`world.py:103-109`）、小事件（`world.py:116-120`）、宗门思考（`annual.py:150-184`）。
- **模型分档控成本**：`config.yml:8-32` 给每个 task 配 `normal/fast`：`relation_delta/story_teller/backstory/random_minor_event/sect_thinker` 等走 `fast`，`action_decision/long_term_objective/sect_decider/world_lore_*` 走 `normal`；支持 `use_separate_fast_config` 独立 fast 端点/密钥（`src/utils/llm/config.py:24-58`）。未配置 task 默认 `NORMAL`（`config.py:74-85`）。
- 提示词体积控制：动作清单剔除不可执行项、参数候选项截断 20 条、近邻 8 人、记忆各 10 条、大事/小事上下文各 4 条（`prompt_context.py:28`、`info_presenter.py:524-525`、`param_options.py:15`）。
- 调用日志：每次调用记录模型名、prompt 与结果（`client.py:433`，`log_llm_call`），便于排查与估算成本（[推断] 日志可能包含完整 prompt，量大时注意磁盘）。

### 8.2 重计算的异步化与预算

- `world_lore` 重写有全局预算：`total_timeout_seconds=240`、单任务 60s、重试预算 20s、`max_parse_retries=1`、分块 10/6/10 行，按并发窗口（`max(8, concurrency*2)`）分批执行，超时/失败降级为模板 fallback（`config.yml:37-56`、`src/systems/world_lore_rewrite/runner.py:31-70`、`95-148`）。
- 初始化阶段的重活（随机生成 NPC、连通性探测）放 `asyncio.to_thread`，LLM 连通性检测放后台任务，不阻塞 `ready`（`init_flow.py:70-80`、`136-164`）。

### 8.3 数据与前端性能

- 事件存 SQLite + 索引 + 游标分页，避免把全量事件塞进内存或存档（存档仅带最近 1000 条 `save.max_events_to_save`，`config.yml:221-222`、`save_sections.py:137-145`）。
- 没有多线程模拟本体；世界状态由 asyncio 单线程 + 互斥锁串行修改（`session.py:252-289`），LLM 线程只做纯网络调用，不回写状态。
- 前端：`shallowRef` 存大地图、Pixi 对象禁止进 Vue 深层响应式、静态地块 Sprite 一次构建、水面用 `PIXI.Ticker` 驱动、区域标签碰撞避让用空间桶（`docs/frontend.md` 3.7、`docs/vue_performance.md`）；tick 增量只推新增/死亡角色 + 前 50 个存活角色位置（`AVATAR_POSITION_UPDATE_LIMIT = 50`，`src/server/loop_runtime.py:12-84`）。
- 无 GPU 计算；GPU 仅用于 PixiJS 2D 渲染。

### 8.4 关键常量参数表（选定，均可在配置或源码直接核对）

| 常量/配置 | 值 | 位置 | 作用 |
|---|---|---|---|
| `world.start_year` | `100` | `static/config.yml:58` | 开局年份；`MonthStamp` 以 0 年 1 月为原点 |
| 后台循环间隔 | 1.0 秒 / step | `src/server/loop/runner.py:39-41` | 每秒尝试推进 1 个月，实际受 LLM 耗时与暂停影响 |
| `llm.default_modes` | 23 个任务 normal/fast 映射 | `static/config.yml:8-32` | 任务级模型档位；未列任务默认 NORMAL（`src/utils/llm/config.py:74-85`） |
| `ai.max_parse_retries` | `3` | `static/config.yml:34-35` | JSON 解析失败后整次重试次数（`client.py:443-455`） |
| `max_concurrent_requests` | 默认 `10`，范围 1–50 | `src/config/settings_schema.py:42-50` | 全局 LLM 并发信号量上限（`client.py:281-293`） |
| HTTP 超时 | `120` 秒 | `src/utils/llm/client.py:325`、`:380` | urllib 单次请求超时（含 OpenAI 与 Anthropic 路径） |
| `world_lore` 预算 | 总 240s / 单任务 60s / 重试预算 20s / chunk 10,6,10,10,10 | `static/config.yml:37-56` | 开局重写的超时与分块（`world_lore_rewrite/planner.py:27-46`） |
| `max_action_rounds_per_turn` | `3` | `static/config.yml:104` | 同月动作补跑轮数上限（`phases/actions.py:81-100`） |
| 初始人口默认 | `init_npc_num=9`、`sect_num=3` | `src/config/settings_schema.py:85-87` | 新局默认规模 |
| 观察半径 | 练气 3 / 筑基 5 / 金丹 7 / 元婴 9（曼哈顿） | `src/classes/observe.py:11-17` | 交互范围、机缘抵达判定、known_regions 发现 |
| 移动步长 | 2 / 3 / 4 / 5（按境界） | `src/systems/cultivation.py:146-151` | 每月最大移动曼哈顿距离 |
| 境界/等级 | 4 境界 × 30 级，瓶颈 30/60/90/120 | `src/systems/cultivation.py:143-163`、`:276-300` | 突破与修炼上限 |
| 战斗参数 | 基础战力 10/20/30/40，小阶段 +0/2.5/5，克制 +3，`K=0.04`，`β=0.15`，胜率夹 [0.01,0.99]，伤害 24–36 | `src/systems/battle.py:20-43`、`:116-128`、`:136-168` | 确定性战斗结算 |
| 关系阈值/迟滞 | 敌人 -60 / 厌恶 -25 / 朋友 25 / 挚友 60；迟滞 10；冷却 12 月；年回归 2/1；LLM delta ∈ [-6,6] | `static/config.yml:151-171` | 数值关系（`relations.py:69-141`、`relation_delta_service.py:49-81`） |
| 事件记忆上下文 | 大事 10、小事 10；AI 专用近邻 8 人、记忆 4+4 | `static/config.yml:148-150`、`prompt_context.py:28`、`info_presenter.py:524-533` | prompt 裁剪 |
| 故事触发概率 | combat 0.4 / relationship_major 0.6 / cultivation_major 0.40 / crafting 0.10 / daily_social 0.08 / sect_mission 0.4 / world_fortune 0.50 / world_misfortune 0.35 / opportunity 0.50 / gathering 1.0 | `static/config.yml:110-122` | LLM 故事预算（`story_event_service.py:36-68`） |
| 随机事件概率 | 奇遇 0.005 / 霉运 0.005 / 命格 0.005 / 小事件 0.01 / 机缘 0.01 / 宝物 0.005 / 宗门随机事件 0.03 / 自创内容 0.001 / 出生 0.005 | `static/config.yml:59-104`、`:134`、`:138` | 月度事件密度 |
| 背景板 NPC | 区域 0.25（月上限 1）/ 见证 0.03（上限 2）/ 动作回声 0.15（上限 2） | `static/config.yml:94-101` | 零 LLM 事件密度上限（`background_npc/service.py:68-99`） |
| LLM 增量钳制 | 关系 delta [-6, 6] | `static/config.yml:163-166`、`relation_delta_service.py:79-81` | 防 LLM 数值越权 |
| 宗门周期 | 决策 3 年、思考 5 年、招募 500 灵石、支援 300 | `static/config.yml:135-139` | `SectDecider`/`SectThinker` 频率与成本 |
| 存档事件上限 | `1000` 条 JSON | `static/config.yml:221-222` | `EventsSection` dump 量（完整历史在 SQLite） |
| 前端位置增量上限 | `50` 个存活角色/ tick | `src/server/loop_runtime.py:12,62-83` | WebSocket 负载控制 |

---

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档结构

- 存档是 `saves/<name>.json` 加同目录 `<name>_events.db`：保存时若事件库路径变化则 `shutil.copy2` 复制 SQLite 文件；JSON 由 7 个 section 按序 dump：`meta`、`run_config`、`custom_content`、`world`、`avatars`、`events`（最近 1000 条）、`simulator`（`src/sim/save/save_game.py:82-121`、`src/sim/save/sections/registry.py:14-30`、`save_sections.py:33-152`）。
- `world` section 包含：`month_stamp`、`map_snapshot`（全量地图快照）、启用宗门 ID、王朝、天象、洞府归属、城市人口、阵法、流通、`world_lore` 与 `world_lore_snapshot`、世界秘密、宗门运行时状态（灵石/活跃/思考/效果/战争疲劳）、外交修正与战争、机缘、已故档案、POI（`save_sections.py:74-127`）。`avatars` 为每个 Avatar 的 `to_save_dict()`；设计要求“只存 JSON 基础类型，跨对象引用只存 ID”（`AGENTS.md` 的 `save-load-serialization.mdc`）。
- 读档按固定顺序恢复：`RunConfig → WorldCore → SectRuntime → Avatars → RegionRuntime → Membership → Events → Simulator`（`src/sim/save/sections/load_restore.py:11-30`）；地图优先用 `map_snapshot`，无则按 `map_id` 重新加载官方地图（`load_world_core.py:24-33`）。
- Avatar 序列化边界（精读 `src/sim/save/avatar_save_mixin.py:21-151`、`src/sim/load/avatar_load_mixin.py:26-269`）：只存 JSON 基础类型；静态引用（功法/材料/武器/辅助/宗门/性格/外挂/丹药）存 ID，加载时从全局 `*_by_id` 字典取回；`weapon/auxiliary` 存 `id + special_data`，加载时对原型 `copy.copy()` 并回填实例级 `special_data`（注释明确避免 `deepcopy` 递归崩溃，`:110-130`）；动作的实例级状态通过 `action.get_save_data()/load_save_data()` 存取（如 `start_monthstamp`），无法重建的动作被容错置空（`:214-233`）；`known_regions` 存 list、加载转回 set；`metrics_history` 仅在启用追踪时保存。`current_action` 与 `planned_actions` 都进存档，所以读档后角色会接着做上月未完成/已排队的动作。
- 事件库写入语义（精读 `src/classes/event_storage.py:178-263`、`:406-430`）：`add_event` 用 `INSERT OR IGNORE` 保证幂等，单事件一个事务，异常回滚并仅记日志返回 `False`（不向上抛）；对 `related_avatars` 中每个角色自动生成 `propagation_kind="self_direct"` 的 `event_observations` 行，再并入事件自带的 `observations` 并按 `(event_id, observer, propagation_kind)` 去重；分页游标是 `month_stamp_rowid` 字符串复合键（`_parse_cursor/_make_cursor`），保证同一月份内多条事件翻页稳定。
- 版本与迁移：`meta.version` 写入但 `check_save_compatibility()` 明确“当前开发阶段不做严格版本阻断”（`src/sim/load/load_game.py:72-79`），`AGENTS.md` 的 `development-phase.mdc` 也规定原则上不做向后兼容。**没有确定性回放**：全局 `random` 未固定种子，LLM 输出非确定，`playthrough_id` 仅用于区分单局（`world.py:66`）。
- 运行时状态（扮演会话、pending_request、对话原文）明确不进存档，并在 `load/reinit/reset/start` 后清空（`AGENTS.md` 硬约束 34、`src/server/runtime/session.py:127-150`）。

### 9.2 数据驱动与“LLM 重写数据”

- 规则数值几乎全部来自 `static/config.yml` 与 `static/game_configs/*.csv`，改平衡不必改代码；CSV 第 2 行是说明行，便于策划维护（`src/utils/df.py:28-36`）。
- **开局世界观重写（World Lore Rewrite）**：若玩家在 `RunConfig.world_lore` 输入设定，开局阶段 2 会用 LLM 对全部非宗门区域的名称/描述、宗门名/描述、功法、兵器、辅助装备做**分块批量改写**（`src/systems/world_lore_rewrite/planner.py:94-140`、`runner.py:31-70`）。输出有严格校验：条目数必须与输入一致、ID 必须匹配且不重复、名称 ≤40 字、描述 ≤260 字、描述不得包含“玩家/系统/游戏/机制/攻击力/+ /%”等机制词（`validation.py:13-23`、`73-115`）；失败或超时逐块回退为 `fallback_job`（保留原名或模板化名）。改写直接修改全局静态对象并同步 `by_name` 索引（`apply.py:15-60`），因此必须靠 `world_lore_snapshot` 存档并在读档时 `apply_world_lore_snapshot` 还原（`save_sections.py:118-119`、`load_world_core.py:48-50`）。这实际上是“用 LLM 做主题化数据包”而非运行时生成。
- **玩家自定义内容（近似 Mod 的最小形态）**：玩家可让 LLM 生成新功法/兵器/辅助装备/外挂草稿，服务端校验后注册进 `CustomContentRegistry`（ID 段 900001/910001/920001/930001 起，随存档保存与恢复）（`src/classes/custom_content.py:22-30`、`src/server/services/custom_content_service.py:334-406`）。效果校验极严格：效果键必须在 `ALL_EFFECTS` 白名单内且不在禁用集合，值只能是 bool/int/float（字符串必须能解析成数字，且禁止 `avatar.` 与 `eval(`），不允许 list（`custom_content_service.py:247-282`），并给出“是否想输入 X”的模糊匹配建议。
- 没有正式 Mod 加载器/插件 API；数据扩展途径就是改 CSV / 加动作类 / 调自定义内容 API。语言资源由 `static/locales/<lang>/{modules,game_configs_modules}/*.po` 维护、`tools/i18n/build_mo.py` 合并（`AGENTS.md`）。

---

## 10. 表现层与交互/网络

### 10.1 服务端 API

- 稳定命名空间：只读 `/api/v1/query/*`，写入 `/api/v1/command/*`，统一 `{ok, data}` / 结构化错误（`README.md:159-203`、`src/server/api/public_v1/command.py:12-115`、`docs/specs/external-control-api.md`）。命令覆盖开局、暂停/恢复、重置、设定长期目标、创建/删除/调整角色、生成/创建自定义内容、设置天象、清理事件、存读档、扮演模式全部操作。
- 实时推送：`/ws` 只做连接管理 + ping/pong + 首次配置失败提示（`src/server/api/websocket.py:16-37`）；模拟推送由 `ConnectionManager.broadcast()` 发出 `tick`/`toast`/`llm_config_required` 消息（`src/server/loop/runner.py:62`、`src/server/serialization.py`）。`tick` 含年月、事件、增量角色、`removed_avatar_ids`、`world_revision`、`poi_updates`、天象、秘境（`loop_runtime.py:87-113`）。
- 自动存档：默认关闭；开启后在 `year % 10 == 0 && month == 1 && year > start_year` 触发，写盘在线程中执行（`loop_runtime.py:116-122`、`runner.py:64-69`）。
- 设置与密钥：`/api/settings*`；密钥存 `secrets.json` 不回传前端（`settings_schema.py:38-82`、`AGENTS.md` 硬约束 16）。

### 10.2 前端

- 技术栈：Vue 3 + TypeScript + Vite + Pinia + Naive UI + PixiJS 8 / vue3-pixi + vue-i18n（`web/package.json`）。
- 架构约定（`docs/frontend.md`）：根层 `useAppShell` 统一 `boot/splash/initializing/game` 场景 + overlay；socket 消息只经 `stores/socketMessageRouter.ts` 分发；DTO 映射集中在 `web/src/api/mappers/`；复杂面板业务下沉 composable；`ness` Pixi 对象不进深层响应式。
- 事件日志：`EventPanel` 走分页拉取 + 实时追加；增量角色更新驱动 `EntityLayer` 位移动画插值。
- 资源预加载：初始化轮询到 `phase_name` 达到 `TEXTURES_READY` 即提前触发 Pixi `Assets` 预加载，利用缓存让 Loading 结束时“秒进”（`docs/frontend.md` 第 7 节）。
- 状态同步细节（精读 `web/src/stores/socketMessageRouter.ts:22-84`、`web/src/stores/world.ts:69-93`、`:184-200`、`web/src/stores/avatar.ts:15-48`）：`routeSocketMessage()` 只分发 5 类消息 `tick / avatar_delta / toast / llm_config_required / game_reinitialized`；`worldStore.handleTick()` 在 `isLoaded` 为假时直接丢弃，先 `applyAvatarDelta(payload)` 合并角色，再更新时间/POI/事件/天象/秘境并异步刷新宗门领土；`applyAvatarDelta()` 以 `world_revision` 做单调性保护（`payload.world_revision < lastWorldRevision` 则整包丢弃），保证 REST 命令产生的 `avatar_delta`（`game_command_service.py:201-220`）与模拟 tick 乱序到达时不会回退状态。`avatarStore.avatars` 用 `shallowRef<Map<string, AvatarSummary>>`，每次增量都 `new Map(old)` 后替换引用以触发 Vue 更新，同时避免深层响应式代理（`avatar.ts:10-38`）。

### 10.3 角色扮演模式（上帝视角下的单角色接管）

设计文档 `docs/specs/avatar-roleplay-mode.md`（1308 行）与 `AGENTS.md` 硬约束 33–36 规定：默认仍是上帝视角，扮演态只是对单个角色的“接管”，**只在决策边界暂停**，runtime 状态不入存档。
- `phase_decide_actions` 开头调用 `gateway.before_ai_decision(world)`：若被控角色已无动作且无计划，则置 `status="awaiting_decision"`、`roleplay_auto_paused=True` 并返回 `WAITING_FOR_PLAYER`；同时该角色从批量 LLM 决策中排除（`src/sim/runtime_capabilities.py:50-79`、`src/sim/simulator_engine/phases/actions.py:11-27`）。
- 玩家提交自然语言指令 `POST .../roleplay/decision`：服务端先把 `player_command` 填入 `ai.txt` 模板，调用 `action_decision` 让 LLM 把意图翻译为合法动作链，再 `load_decide_result_chain`（`src/server/services/roleplay_service.py:293-413`）。LLM I/O 期间不持有世界互斥锁（prepare/commit 两段式），失败回滚到等待状态。
- 有限选择：当被控角色是某个 `single_choice` 的目标（如被表白、被邀请），`resolve_single_choice` 走 `_maybe_wait_for_roleplay_choice`，用 `Future` 挂起等待玩家选项（`src/systems/single_choice/engine.py:92-139`）。
- 自由对话：依附 `Conversation` 动作，玩家输入一侧、目标角色由 LLM 回复（`roleplay_conversation_service.py:30-62`）；结束时只把 LLM 摘要/关系提示/故事提示写回事件，原始聊天最多在 runtime 保留 24 条历史（`roleplay_service.py:33`、`roleplay_conversation_service.py:88-127`、`AGENTS.md` 硬约束 36）。精读 `roleplay_service.py:480-617` 可见“用户消息 → LLM 回复 → 写回 session”被拆成 `_prepare_*`（拿锁改 session 状态为 `submitting` 并返回消息副本）→ 锁外 `await` LLM → `_commit_*`（再拿锁写回 `messages/pending/status`），异常时 `_restore_roleplay_conversation_wait` 回滚到 `conversing`；对话原文只存在 `session["conversation_session"]["messages"]` 与 `pending_request.messages`，结束对话的 `_commit_end_roleplay_conversation` 只保存 `summary/relation_hint/story_hint` 并解除自动暂停（`roleplay_service.py:644-683`）。

### 10.4 端到端调用链：一次“攀谈 → 接受 → 对话”的完整轨迹

以角色 A 对角色 B 发起 `Talk`、B 接受并进入 `Conversation` 为例，串联输入、状态变更、同步、渲染与存档：

1. **决策（月 N，相位 4）**：`phase_decide_actions()` 选出空闲的 A → `LLMAI._decide()` 把 `world_info/general_action_infos/avatar_info/avatar_ai_context` 填入 `ai.txt` 并发请求 → 模型返回 `[["Talk", {"target_avatar": "B"}]]` → `avatar.load_decide_result_chain()` 只把动作写成 `ActionPlan` 入队（`src/classes/ai.py:55-118`、`src/classes/core/avatar/action_mixin.py:41-66`）。B 未在范围内时 `can_start` 失败，计划被丢弃并记 warning（`action_mixin.py:99-116`）。
2. **提交（相位 5）**：`commit_next_plan()` 校验参数和 `can_start` 通过后调用 `Talk.start(target)`，返回“A 向 B 发起攀谈”的开始事件并写入 `ctx.events`；`current_action = ActionInstance(Talk, {"target_avatar": "B"})`（`action_mixin.py:117-123`、`src/classes/mutual_action/mutual_action.py:334-356`）。
3. **执行（相位 6）**：`tick_action()` 调 `Talk.step()` → 首次仅 `loop.create_task(_call_response_resolution(B))` 并返回 `RUNNING`；该协程内部走 `resolve_single_choice(SingleChoiceRequest(options=[Talk, Reject], fallback=FIRST_OPTION))` → `call_llm_with_task_name("single_choice", single_choice.txt)`（`mutual_action.py:358-388`、`:166-222`、`single_choice/engine.py:48-79`）。
4. **跨月结算（月 N+1，相位 6）**：`tick_action()` 发现 task 已完成 → `_handle_response_result()` 把 B 的 `thinking` 写入角色，`Talk._settle_response()` 在 B 接受时以 `prepend=True` 写入 `[("Conversation", {"target_avatar": "A"})]` 并立刻 `B.commit_next_plan()`（`talk.py:50-77`）→ `_new_action_set_this_step` 使 A 在同月补跑一轮（`phases/actions.py:91-100`）。
5. **收尾入库（相位 29）**：`finalize_step()` 用 `event.id` 去重，为 `is_major` 事件给亲密关系人追加 `EventObservation`，逐条 `EventManager.add_event()` → `EventStorage.add_event()` 在单事务内写 `events` + `event_avatars` + `event_observations(self_direct)`，失败仅记日志返回 False（`finalizer.py:16-56`、`event_storage.py:178-263`），随后 `month_stamp += 1`。
6. **同步与渲染**：`GameLoopRunner.run_once()` 拿到本步事件，`TickPayloadBuilder.build()` 组装 `tick` JSON（事件 + 增量角色[上限 50] + 移除 ID + `world_revision` + POI/天象/秘境），经 `ConnectionManager.broadcast()` 推给所有 WebSocket（`src/server/loop/runner.py:59-62`、`loop_runtime.py:87-113`）。前端 `socketMessageRouter.routeSocketMessage()` 的 `tick` 分支调用 `worldStore.handleTick()` → `applyAvatarDelta()` 以 `world_revision` 去重后 `avatarStore.updateAvatars()` 产生新 Map → `EntityLayer` 检测坐标/动作字段变化播放移动/动作动画，`eventStore.addEvents()` 让 `EventPanel` 滚动追加，选中对象变化时 `uiStore.refreshDetail()` 重新拉取详情（`web/src/stores/socketMessageRouter.ts:22-27`、`world.ts:69-93`、`avatar.ts:15-38`、`docs/frontend.md` 3.2）。
7. **存档**：任意时刻保存走 `GameCommandService.save_game()` → `save_game()` 复制当前 `_events.db` 到 `<save>_events.db` 并 dump 7 个 section：`avatars` 里 A/B 的 `current_action`（仅存动作类名+参数+`get_save_data()`）、`planned_actions`、`relations`（以对方 ID 为键）、`world` 里全量 `map_snapshot` 与事件库路径元信息（`src/server/services/game_command_service.py:291-298`、`src/sim/save/save_game.py:82-121`、`src/sim/save/avatar_save_mixin.py:43-55`、`save_sections.py:74-152`）。读档按 `RunConfig→WorldCore→SectRuntime→Avatars→RegionRuntime→Membership→Events→Simulator` 顺序恢复，其中 Membership 阶段按 ID 重建 `relations` 双向图（`src/sim/save/sections/load_restore.py:11-30`）。

---

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

1. **“LLM 只提案、规则做裁决”的两段式 Agent**
   - 机制：LLM 输出带枚举校验的“动作名 + 参数”或“有限选项 key”；规则层在提交前再做存在性、参数类型、`can_start` 校验，非法项丢弃并降级。
   - 为什么：这是本项目防幻觉/防崩溃的核心——LLM 不知道数值细节也能安全失败，世界状态永远由代码修改。
   - 落地要点：`ActionPlan{action_name, params}` → `commit_next_plan()` 校验循环；有限决策统一 `SingleChoiceRequest{options, fallback_policy}` → `normalize_choice_key` + fallback（`src/classes/core/avatar/action_mixin.py:74-124`、`src/systems/single_choice/engine.py:48-79`）。
   - 来源锚点：`src/classes/ai.py:83-105`、`src/classes/action/action.py:206-255`、`src/classes/sect_decider.py:197-245`。
   - 适配代价：低。任何 LLM 驱动的模拟器都应先做这一层。

2. **双层事件记忆表（事实/故事分离 + 观察者传播）**
   - 机制：所有状态变化的产物是结构化 `Event`（含 `is_major` 长期/`is_story` 正文/`event_type`/`related_avatars`/`observations`）；写入 SQLite，角色 prompt 只读与自己相关的最近 N 条，重大事件按关系权重 1 跳传播给亲友，并按观察者视角重写文本。
   - 为什么：天然解决“每个 Agent 的记忆上下文如何裁剪”“不同角色对同一事件的认知不同”“LLM 生成故事不污染事实”。
   - 落地要点：`events/event_avatars/event_observations` 三表 + `propagation_kind`（`src/classes/event_storage.py:91-150`、`src/classes/close_relation_event_service.py:65-93`、`src/classes/event_renderer.py:10-40`）。
   - 适配代价：中（需设计关系权重与传播规则）。

3. **动作注册表 + 动态合法参数候选**
   - 机制：动作类声明 `PARAMS` 与 `PARAM_OPTION_SOURCES`，每次决策按当前角色状态生成最多 20 个真实可解析的候选值随 prompt 下发；同时 `can_possibly_start()` 剔除不可能动作以压缩 prompt。
   - 为什么：把“世界状态→合法动作空间”的映射交给代码，LLM 只做选择，参数幻觉率大幅下降。
   - 落地要点：`ParamOptionSource` 枚举 + `build_param_options()`（`src/classes/action/param_options.py:12-40`、`src/classes/actions.py:22-58`）。
   - 适配代价：中（动作越多维护成本越高，需像本项目一样用规则文档和测试约束）。

4. **LLM 网关：统一入口 + 任务分档 + 并发信号量 + JSON 重试 + 测试模式**
   - 机制：`call_llm_with_task_name(task, template, infos)`；task→`normal/fast` 路由；全局 semaphore（可配置 1–50）；`json5` 解析 + 有上限重试；每任务确定性 fallback，未知任务失败封闭。
   - 为什么：成本、吞吐、可测试性三件事在一个点上解决；`test_mode` 让集成测试不花钱、不联网。
   - 落地要点：`src/utils/llm/client.py:281-496`、`src/utils/llm/config.py:61-85`、`src/utils/llm/test_mode_fallbacks.py:35-77`。
   - 适配代价：低-中。

5. **按月分相位推进 + 单步事务锁**
   - 机制：世界时间离散化为月；每步固定相位顺序，共享 `StepContext`（快照 `living_avatars`、汇总事件、去重集）；后台循环与外部命令都经同一 `asyncio.Lock` 修改世界；reset 用标志在相位间中断。
   - 为什么：LLM 调用是长延迟 I/O，相位化让并发点在“相位内”而非“世界状态间”，避免读写竞态，也让顺序可推理、可测试。
   - 落地要点：`phase_registry.py:135-165`、`phase_runner.py:29-43`、`server/runtime/session.py:252-289`。
   - 适配代价：低。

6. **背景板 NPC：零 LLM 成本的“人群密度”**
   - 机制：CSV 预写凡人场景事件（角色画像、区域标签、触发类型、权重、CD、月上限），按概率挂到区域/角色动作/见证事件上，只产出文本事件不改状态。
   - 为什么：全员 LLM 的成本随人口线性上升；用模板化“路人”撑起世界烟火气。
   - 落地要点：`src/systems/background_npc/service.py:30-99`、`static/game_configs/background_npc_event.csv`、`config.yml:94-101`。
   - 适配代价：低。

### Should

7. **关系双轨与 LLM 增量硬性钳制**：数值友好度（-100..100，阈值+迟滞+年度回归）与身份关系分离；LLM 只给 ±6 的微调并 clamp，身份关系由确定性动作（表白/结拜/收徒）与 `single_choice` 响应写入（`relation_delta_service.py:49-81`、`src/classes/relation/relations.py:301-323`、`src/classes/mutual_action/mutual_action.py:166-222`、`config.yml:147-216`）。代价：中。
8. **LLM 输出的文本守门员**：长度上限、禁用词、标点黑名单、条目数与 ID 完整性校验，失败即丢弃或回退（`world_lore_rewrite/validation.py:73-115`、`fate_revelation.py:19-57`、`sect_thinker.py:80-94`）。代价：低。
9. **故事生成按类型分层概率与预算**：事实先行、故事后置，配置概率 0.08–1.0 按事件类型；高成本事件（聚会）才 100% 出长故事；故事不进记忆索引（`story_event_service.py:16-68`、`config.yml:110-122`）。代价：低。
10. **信息隔离（观察半径 + known_regions + 距离估计）**：把“角色知道什么”显式建模，prompt 只注入已知区域与附近角色，倒逼探索动作有意义（`observe.py:11-30`、`map.py:93-129`、`prompt_context.py:24-36`）。代价：中。
11. **角色扮演的单角色接管与决策边界暂停**：只在“需要新指令/有限选择/对话”三个边界暂停世界，runtime 状态不入存档，对话只留摘要事件（`runtime_capabilities.py:50-124`、`roleplay_service.py:293-413`、`roleplay_conversation_service.py:88-127`）。代价：中-高（状态机与并发等待）。
12. **存档：JSON 快照 + 独立事件库 + 地图/数据快照**：全量 map_snapshot 与 world_lore_snapshot 保证静态数据被 LLM 重写后仍能还原；存档 section 化便于扩展（`save_sections.py:74-152`、`load_world_core.py:14-60`）。代价：低。

### Nice

13. **开局“世界观→数据包”分块批量重写**：带全局超时、并发窗口、逐块 fallback（`world_lore_rewrite/runner.py:31-148`、`planner.py:27-46`）。代价：中；适合做主题皮肤。
14. **玩家自定义内容（LLM 生成 + 白名单效果 DSL）**：效果键白名单 + 类型校验 + 模糊建议，ID 分段注册，随存档保存（`custom_content_service.py:247-282`、`custom_content.py:22-30`）。代价：中。
15. **有限状态“机缘/秘密”**：概率触发 → 目标/碎片状态机 → 抵达/集齐结算 → 冷却；把长期追求变成可观察的 prompt 提示（`opportunity/phases.py:15-85`、`world_secret.py:36-38`、`355-430`）。代价：中。
16. **规则型轻量战斗公式**：文明6式 `sigmoid(β·diff)` 胜率 + 对称指数伤害比，参数少、可读、无 LLM（`battle.py:20-184`）。代价：低。

---

## 12. 避坑、失败教训与未竟之处

1. **无工具调用、无反思闭环，失败动作被静默丢弃**
   `commit_next_plan()` 对 `can_start` 失败只打 warning 然后继续下一个计划（`src/classes/core/avatar/action_mixin.py:99-116`）；LLM 若连续给出非法动作，角色本月就“空转”，LLM 下月也不会知道自己上次错了（因为失败没有写入事件记忆）。代码里没有把校验失败回灌给模型的机制。[推断] 表现为角色“发呆”，排查只能看日志。建议自研时把“计划被拒原因”作为一条短事件注入下次 prompt，或做一次轻量自修复重试。

2. **LLM 调用绕过统一 task 路由的两处“漏网”**
   `Auction.get_needs()` 用 `call_llm_with_template(...)` 不传 mode（默认 `NORMAL`，`src/classes/gathering/auction.py:102-105`），`sect_random_event._generate_reason_fragment` 同样直接调用（`src/systems/sect_random_event.py:126`）。而 `config.yml:24` 明明为 `sect_random_event_reason` 配了 `fast`。这意味着成本分档配置对这两处无效，且 task 级统计/测试 fallback 也绕过了 task 名（[归纳] `test_mode` 里这两处用 `is_test_mode_enabled()` 单独兜底）。另外 `config.yml:18` 的 `history_influence: normal` 在 `src/` 中找不到任何 `call_llm_with_task_name("history_influence", ...)` 调用，属于死配置。自研时应强制“任务名即路由键”，并在 CI 校验配置表中的 task 都有调用点、调用点都在配置表中。

3. **全局静态注册表 + LLM 原地改写**
   `world_lore_rewrite/apply.py` 直接改 `sects_by_id`/`techniques_by_id`/`weapons_by_id` 的名字与描述（`apply.py:24-60`）。这些是进程级全局对象。虽然服务端一次只跑一局，但同一进程若并发多局、或新增/读档后未还原 `world_lore_snapshot`，不同局会互相污染。设计上靠 `WorldLoreManager` 只在开局调用、读档 `apply_world_lore_snapshot` 兜底、`CustomContentRegistry` 全局。自研多存档/多局并存时必须把可变数据挂到 World 实例而非模块全局。

4. **模板路径在 import 时绑定，切语言后可能指向旧 locale**
   `RelationDeltaService.TEMPLATE_PATH = CONFIG.paths.templates / "relation_delta.txt"` 是类定义时求值的 Path（`relation_delta_service.py:25`），`RelationResolver.TEMPLATE_PATH` 同理（`relation_resolver.py:24`）；而 `update_paths_for_language()` 是替换 `CONFIG.paths.templates`（`src/utils/config.py:54-80`）。`AGENTS.md` 硬约束 31 明确提醒配置要在调用时读取；`StoryTeller`/`SectDecider` 已改成运行时 `_get_template_path()`，但上述两处仍是静态绑定，[推断] 运行中切换内容语言后这两类调用仍读旧语言模板（或文件缺失时报错）。自研时应统一 `resolve_template(name)` 函数。

5. **事件“当月不可见”与 pending 缓冲**
   所有相位产出的事件在 `finalize_step` 才入库，而角色 prompt 中的记忆来自 `event_manager`。所以第 6 相位执行的动作产物，第 10 相位关系演化、第 26 相位交互都可能读不到。另外 `_pending_events` 若动作异常中断需 `_tick_action_round` 捕获（`actions.py:64-75`）避免泄漏。自研时若需要“同月连锁反应”，要明确是接受月粒度延迟还是维护一个 step 内事件视图。

6. **大量“声明了但未使用”的调度字段**
   `ActionPlan` 有 `priority/expiry_month/max_retries/attempted`，但 `commit_next_plan` 只按 FIFO `pop(0)`（`action_mixin.py:80-81`）；`ActionPlan` 的 `to_dict/from_dict` 也未见被存档加载链调用（[归纳] 角色当前动作/计划由 `AvatarSaveMixin` 单独序列化，见 `src/sim/save/avatar_save_mixin.py`）。这会让阅读者误以为已有优先级抢占调度。

7. **中文硬编码散落，与 i18n 约束冲突**
   `src/sim/simulator_engine/phases/sect_war.py:73-77` 直接拼中文战斗叙述；`src/classes/ai.py` 模板已外置，但部分事件文案（如 `lifecycle.py:49` 的 `f"{avatar.name}{death_reason}"`）依赖 `DeathReason.__str__` 翻译。`AGENTS.md` 硬约束 14 也承认运行期生成文本与 UI 语言不联动。多语言项目自研时尽早把“规则文案”也 key 化。

8. **LLM 调用成本随人口线性增长，缺少批处理**
   每个角色每轮决策是一次独立 LLM 请求（`ai.py:80-81`）；身世、绰号、随机小事件、奇遇/霉运/命格也是逐人调用。只有拍卖会按 5 人一批、世界设定按 10 实体一批。默认 9 个初始 NPC 尚可，若按 WorldBox 式数百居民，成本不可接受。可迁移的缓解手段：长期目标/身份等低频化（5–10 年一次）、背景板 NPC 覆盖路人、故事概率化、fast 模型档位；[归纳] 本项目的真正规模上限由 LLM 预算而非 CPU 决定。

9. **“失败即静默”的异步任务**
   `phase_runner` 直接 `await` 每个相位，若某相位内部某个 `gather` 成员未捕获异常会中断整步；作者已在多处用 `try/except` + 日志保护（`actions.py:64-75`、`annual.py:115-122`、`world_lore_rewrite/runner.py:124-140`），但 `StoryTeller.tell_story()` 注释写“移除了 try-except，允许异常冒泡，以便 Fail Fast”（`story_teller.py:108`），其调用链若在未被捕获的相位里触发会中止当月结算（[推断] 目前多数调用点位于有异常保护的动作/聚会路径，但这是脆弱点）。

10. **未竟/明确未做**
    README 远期展望仍未勾选：飞升上界、开宗立派/成为皇帝、历史小说化/图片化/视频化、“Skill agent 化，修士自行规划、分析、调用工具、决策”（即真正的工具调用 Agent）、“将自己的 Claw 配入修仙世界”（`README.md:393-398`）。另外地图文档明确未做随机地图生成、道路河网、高度气候、战争灾害地貌（`docs/specs/region-first-map-system.md`）；无 Mod 加载器；无回放/确定性重演；事件只存最近 1000 条进 JSON（完整历史在 SQLite）。

11. **历史遗留的“僵尸 LLM 路径”与空壳相位（本轮 `rg` 验证）**
    触发条件：以为改 `config.yml` 里的 `relation_resolver` 档位或改 `relation_update.txt` 模板能影响角色关系演化。实际上 `RelationResolver.resolve_pair/run_batch` 在 `src/` 中零调用（仅 `tests/conftest.py:257` 把它 mock 掉，制造了“仍在运行”的假象），`phase_handle_interactions` 是空函数（`src/sim/simulator_engine/phases/social.py:7-14`，但相位表 9/26 仍每步调用两次），`phase_evolve_relations` 只刷新数值关系档位（`social.py:17-23`）。同理 `config.yml:18` 的 `history_influence` 无调用点。后果：配置项/模板/测试 mock 三处都“看起来存在”，却对运行时零影响，后续维护者极易改错地方。自研时应为“配置中的 task 名”与“代码中的调用点”建立 CI 双向核对。

12. **互动动作的异步 Task 不会取消**
    触发条件：A 对 B 发起 `Talk/Confess/Spar` 等互动后，A 死亡、动作被抢占或读档/重置，而 B 的 `single_choice` LLM 请求尚未返回。`MutualAction` 把协程挂在 `self._response_task = loop.create_task(...)`（`src/classes/mutual_action/mutual_action.py:367-374`），`preempt_avatar()` 只是 `avatar.current_action = None`（`src/classes/action/targeting_mixin.py:55-58`），全类没有 `cancel()` 调用点。任务会跑完、结果无人消费；在重置/读档场景还可能对旧的 World 对象执行回写逻辑（[推断] 结果是内存中旧对象被改、无 UI 影响，但会浪费一次 LLM 调用并可能产生“幽灵事件”被旧 World 的挂起引用持有）。

13. **共享原型的浅拷贝边界**
    触发条件：若未来代码在运行时修改 `weapons_by_id[id]` 原型对象自身的字段（而非 `special_data`），所有持有该 `weapon_id` 的角色会同时变化。`avatar_load_mixin.py:110-130` 只对 `weapon`/`auxiliary` 做 `copy.copy()` 并单独回填 `special_data`，其余字段与原型共享引用；`world_lore_rewrite/apply.py:50-60` 也确实会在开局原地修改这些全局原型的 `name/desc`。当前数值字段未被运行时改写，故未出事；这是迁移到多局并存/联机时必须先消除的全局状态。

14. **`target_avatar` 等参数在交互动作中的“名字而非 ID”**
    触发条件：两个角色同名（生成器允许同名吗？未验证）或角色改名后旧计划仍引用旧名。`MutualAction` 的 `PARAMS = {"target_avatar": "Avatar"}`，`param_options` 给 LLM 的候选由 `_avatar_options()` 生成，执行时 `_get_target_avatar()` 先按字符串 `find_avatar_by_name`（`src/classes/mutual_action/mutual_action.py:297-300`、`:61-64`），而 `personal` 动作链路中 `Talk` 的 `PARAMS` 也写 `AvatarName`（`src/classes/mutual_action/talk.py:25`）。`MAX_PARAM_OPTIONS=20` 还可能截断候选（`param_options.py:15`），[推断] 角色很多时 LLM 只能从截断后的前 20 个名字里选，社交对象分布会向列表头部偏置。自研时应让 LLM 选稳定 ID，并在显示层做名称映射。

---

## 13. 关键源码导读路径

1. `src/sim/simulator_engine/phase_registry.py:135-165` — 29 个相位的权威顺序表 `SIMULATION_PHASES`。
2. `src/sim/simulator_engine/phase_runner.py:14-43` — 相位执行、await 与 reset 中断。
3. `src/sim/simulator_engine/phases/actions.py:11-102` — 决策对象筛选、计划提交、动作 tick 与同月补跑轮。
4. `src/classes/ai.py:45-122` — `LLMAI._decide`：单次 JSON 决策的 prompt 组装与解析容错。
5. `src/classes/core/avatar/prompt_context.py:9-120` — 给 LLM 的结构化状态注入（自我/宗门/本地/记忆/决策提示）。
6. `src/classes/core/avatar/action_mixin.py:41-184` — 行动链入队、`commit_next_plan` 校验、`tick_action` 抢占语义。
7. `src/classes/action/action.py:16-283` — 动作基类、`InstantAction`/`TimedAction`/`ActualActionMixin`。
8. `src/classes/action/param_options.py:12-110` — 动态合法参数枚举 `ParamOptionSource`。
9. `src/utils/llm/client.py:281-496` — 信号量、OpenAI/Anthropic 调用、JSON 重试、任务路由入口。
10. `src/utils/llm/test_mode_fallbacks.py:35-77` — 规则测试模式的每任务确定性 fallback。
11. `src/classes/event_storage.py:85-150` — SQLite 事件/角色/宗门/观察表 schema。
12. `src/sim/managers/event_manager.py:159-213` — 大事/小事记忆查询与游标分页。
13. `src/classes/close_relation_event_service.py:15-105` — 亲密关系权重、重大事件传播、击杀仇恨。
14. `src/classes/story_event_service.py:16-152` — 故事类型、概率、统一入口；模板 `static/locales/zh-CN/templates/story_single.txt`。
15. `src/systems/battle.py:20-184` — 文明6式胜负与成对伤害公式。
16. `src/classes/sect_decider.py:65-245` — 宗门年度 LLM 决策与 ID 白名单解析。
17. `src/systems/world_lore_rewrite/runner.py:31-148` + `validation.py:73-115` — 开局世界观重写的超时/重试/校验/回退。
18. `src/systems/single_choice/engine.py:48-147` — 统一有限决策与扮演等待。
19. `src/server/runtime/session.py:195-289` — 暂停语义与 mutation 串行锁。
20. `src/server/loop/runner.py:35-72` + `src/server/loop_runtime.py:87-122` — 后台 1 秒模拟循环、tick 负载与自动存档。

---

## 14. 局限与未验证项

- 未逐行阅读的大文件/子系统：`src/classes/event_storage.py` 的 `query_page` 后半与清理 SQL（前 420 行已读）、`src/classes/action/*` 48 个动作中的大多数实现（精读 Respite/Breakthrough/Move/Talk/MutualAction 及其基类，其余按模式抽样）、`src/classes/mutual_action/*` 其余 12 种、`src/classes/gathering/*` 的 Auction 后半与 HiddenDomain/SectTeaching 完整结算、`src/sim/avatar_init/*` 的约束规划与关系生成、`src/classes/effect/*` 与物品系统、`src/systems/formation.py`/`gu.py`/`tribulation.py` 细节、`src/server/services/game_queries.py`、前端组件（已全文读 `socketMessageRouter.ts`/`world.ts`/`avatar.ts`，其余按 `docs/frontend.md` 与检索）。详见 `READING_LOG.md`。
- 推断项：LLM 调用成本量级、故障传播路径（StoryTeller 异常是否被上层全部捕获）、切语言后模板静态绑定的实际影响、资源无再生的判断，均已标 [推断]/[归纳]，未运行仓库验证。
- 文档与代码可能的出入：`README.md:366-372` 称“协程化决策机制，异步运行，多线程加速 AI 决策”，实际是 asyncio 并发 + `asyncio.to_thread` 包同步 `urllib` 调用（受全局信号量约束），并非自建线程池或多进程；`README.md:41-46` 称“全员 AI 驱动”“每个 NPC 都独立基于 LLM 驱动”，实际每回合只有空闲且无计划的角色才调 LLM，沐浴、拾取、背景板 NPC、战斗、宗门招人响应外的多数结算均为确定性规则。`config.yml:18` 的 `history_influence` 无调用点；`config.yml:14` 的 `relation_resolver` 任务在 `src/` 亦无调用方（仅测试 mock）。
- 未验证：Epic/Steam/桌面打包链路、Docker 健康检查、前端 e2e 测试、实际 LLM 输出质量与稳定性（无 API Key，且任务禁止运行仓库代码）。测试共 164 个 Python 文件表明后端自动化覆盖较广，但未执行。
- 规模边界提醒：默认初始 NPC 仅 9 人、3 个宗门、地图 84×60，所有性能与并发假设建立在这一尺度上；迁到 WorldBox 式数百实体网格时，需要重做实体存储、空间索引与 LLM 批处理层。

---

## 15. 架构自测：十个必须能回答的问题

1. **入口到第一帧模拟的完整调用链？**
   `src/server/main.py:175-177` 创建 `game_instance`/`GameSessionRuntime` → `host_app.py` 装配 FastAPI 与 `GameLoopRunner` 后台任务 → 启动后循环先 `wait_for_initialization()`（`src/server/loop/runner.py:23-33`）轮询 `init_status`；玩家 `POST /api/v1/command/game/start` → `GameCommandService.start_game()`（`game_command_service.py:117-124`）→ `start_game_lifecycle` → `perform_game_initialization()`（`src/server/init_flow.py:176-319`）完成 0–6 阶段并置 `ready`；循环随后每 `sleep(1.0)` 调 `run_once()` 执行 `sim.step()` 并广播首帧 `tick`（`runner.py:35-72`）。前端 `useGameInit` 轮询 ready 后 `worldStore.initialize()` 拉初始快照（`web/src/stores/world.ts:115-140`），收到首个 `tick` 即第一帧模拟。

2. **一次 tick/step 的状态变化顺序与系统依赖？**
   29 相位定序见 `phase_registry.py:135-165`：感知/占洞府(1) → 长期目标(2) → 聚会(3) → 决策(4) → 提交计划(5) → 执行动作含补跑(6) → 机缘结算(7) → 世界秘密(8) → 交互一(9，现为空操作) → 关系档位(10) → 死亡(11) → 宝物/POI(12-13) → 年龄/觉醒/出生(14) → 身世(15) → 被动效果/奇遇/机缘生成(16) → 自创内容(17) → 小事件(18) → 背景板(19) → 宗门随机事件(20) → 宗门战争(21) → 绰号(22) → 天象(23) → 城市人口(24) → 王朝官员(25) → 交互二(26) → 年度二阶关系/回归(27) → 年度维护(28) → 集中入库+月份+1(29)。依赖关系：相位 14 移除/新增角色会改写共享的 `ctx.living_avatars` 供后续相位使用（`context.py:22-30`、`lifecycle.py:16-64`）；相位 28 仅在 1 月执行（`annual.py:40-41`）。

3. **新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
   ① 新动作：建 `src/classes/action/<name>.py` 继承 `InstantAction/TimedAction` 或 `MutualAction`，声明 `ACTION_NAME_ID/DESC_ID/REQUIREMENTS_ID/EMOJI/PARAMS/PARAM_OPTION_SOURCES`，加 `@register_action()`，在 `src/classes/action/__init__.py` 导入，补 po 文案与测试（`action/registry.py:51-57`、`AGENTS.md` 硬约束 1-3）。② 新功法/兵器/丹药/材料/性格/种族/宗门：在 `static/game_configs/*.csv` 加行（第 2 行说明行），引用对象按 ID 由 `df.py` 载入全局 `*_by_id` 字典；宗门功法关联由 `technique.csv` 的 `sect` 列决定（`sect.py:45-72`、`utils/df.py:6-80`）。③ 新事件类型：产出 `Event(event_type=..., is_major=..., render_params=...)`，字段需落入 `event_storage.py:91-100` 已有列；若要 LLM 扩写，加入 `StoryEventKind` 与 `config.yml:110-122` 概率（`story_event_service.py:16-68`）。④ 新地图区域：改 `static/game_configs/maps/<id>/map.json` 的 `region_rows` 与 `region_override`，并在对应 region CSV 与 `region_tile.csv` 登记（`docs/specs/region-first-map-system.md`）。⑤ 新 LLM 任务：`call_llm_with_task_name("task", ...)` + `config.yml llm.default_modes` + `test_mode_fallbacks.py` 注册 fallback，否则测试模式失败封闭（`AGENTS.md` 硬约束 15）。

4. **典型智能体从感知到行动/完成任务的完整决策链？**
   感知：每步相位 1 按观察半径刷新 `known_regions`，`world.get_info(avatar=...)` 仅输出已知区域与距离（`observe.py:11-30`、`map.py:93-129`）。上下文：`LLMAI._decide()` 组装 `world_info + world_lore + general_action_infos(已剔除 can_possibly_start=False 的动作、含 param_options) + avatar_info + avatar_ai_context(自评/宗门/附近/记忆/提示)`（`ai.py:55-77`、`actions.py:39-58`、`prompt_context.py:9-120`）。决策：单次 LLM 返回 thinking/emotion/short_term/action 链（`ai.txt`），解析为 `ActionPlan` 列表（`ai.py:83-118`）。执行：每月 `commit_next_plan` 校验首个计划并 `start`，`tick_action` 推进 `step/finish`；互动动作再发 `single_choice` LLM 求对方响应并可抢占对方动作（`action_mixin.py:74-184`、`mutual_action.py:358-388`）。结果：事件入 `_pending_events`，`finalize_step` 去重入库并传播观察者，形成角色下一次 prompt 的记忆（`finalizer.py:16-56`）。

5. **实体如何存储、索引、查找、销毁？**
   `AvatarManager.avatars: dict[str, Avatar]` 为权威表，`get_avatar(id)`/`get_living_avatars()` 线性过滤；关系由双方 `relations: dict[Avatar, RelationState]` 双向对象引用维护；死亡时 `handle_death()` 置 `is_dead`、移出宗门、释放洞府、关系转 `archived_relations`（`core/avatar/core.py:376-410`、`relations.py:402-405`），`phase_resolve_death` 从 `living_avatars` 原地移除（`lifecycle.py:59-62`）。长期死亡由 1 月年度维护 `cleanup_long_dead_avatars` 清理（`annual.py:53-71`）；事件里保存 `subject_snapshots` 保证清理后仍能显示名字（`event_manager.py:72-84`）。无 ID 池/对象池/空间索引；查找一律 O(N) 遍历。

6. **寻路/空间查询怎么做、复杂度与缓存？**
   无寻路，移动按月步长沿曼哈顿方向 `clamp_manhattan_with_diagonal_priority` 直线逼近（`move.py:24-45`、`move_helper.py:4-45`）；交互/观察用曼哈顿半径 3/5/7/9（`observe.py:11-30`）；感知新区域用包围盒 + 曼哈顿裁剪 O(r²)（`phases/world.py:48-65`）；`get_observable_avatars` 线性扫描 O(N)（`observe.py:44-52`）；宗门战争每步 O(N²) 两两配对但用 `engaged_avatar_ids` 提前剪枝（`sect_war.py:38-109`）。缓存：每步 `living_avatars` 快照、`SectTerritorySnapshot`（`sect_manager.py:17-26`）、宗门中心缓存；无空间网格索引。

7. **世界如何生成、随机性/种子如何管理？**
   世界地图不生成，来自 3 张官方 `map.json` 预设（`load_map.py:17-29`、`docs/map-design-notes.md`）；世界“内容”在开局生成：CSV 配置表 + `generate_dynasty()/generate_emperor()`（`init_flow.py:240-241`）、随机抽选宗门（`init_flow.py:21-28`）、`make_avatars()` 做受约束的人口规划（`avatar_init/planning.py` 拓扑排序约束求解等级/关系/宗门）、可选 LLM 重写地名/宗门/物品文案（`world_lore.py:21-45`）、角色长期目标与身世 LLM 并发（`init_flow.py:98-133`）。随机性统一用 Python `random` 模块，**无显式 seed/可复现回放**；运行时随机包括概率触发、战斗 `random.random()`、`random.randint` 伤害、`uuid4` 事件 ID（`battle.py:150`、`event.py:35`）。测试模式（`RunConfig.test_mode`）只去掉 LLM 非确定性，不固定随机种子。

8. **存档/读档/版本迁移覆盖哪些状态、如何一致？**
   存档 = JSON（`meta/run_config/custom_content/world/avatars/events/simulator` 7 sections）+ 同目录 `_events.db` 副本（`save_game.py:82-121`、`registry.py:14-30`）。覆盖：地图全量快照、全部 Avatar（含 `current_action/planned_actions/relations/world_secret_knowledge/metrics` 等，`avatar_save_mixin.py:66-151`）、宗门运行时、天象、外交战争、机缘、POI、死者档案、世界秘密、世界设定快照、自定义内容注册表、最近 1000 条事件（完整历史在 SQLite）。读档固定 8 段顺序，Avatar 两阶段加载后用 Membership 段按 ID 重建双向关系（`load_restore.py:11-30`、`avatar_load_mixin.py:234-236`）。版本：`meta.version` 仅展示，`check_save_compatibility()` 不阻断（`load_game.py:72-79`）；开发规则明确不保证旧档兼容（`AGENTS.md` development-phase）。不做回放/确定性校验。

9. **最大性能瓶颈在哪、作者用什么手段解决（证据）？**
   瓶颈是 LLM 调用延迟与费用，而非 CPU：每角色每轮决策、身世、绰号、小事件、奇遇/霉运/命格都是独立请求（`ai.py:80-81`、`phases/world.py:103-120`），且世界状态单线程串行。作者手段：① 全局 `asyncio.Semaphore(max_concurrent_requests≤50)` + `asyncio.to_thread(urllib)` 并发（`client.py:281-434`）；② 任务分档 `fast/normal` 及独立 fast 端点（`config.yml:8-32`、`llm/config.py:24-58`）；③ 动作链一次决策多步执行、只给空闲无计划角色调 LLM（`phases/actions.py:19-24`）；④ 背景板 NPC 预写模板零 LLM（`background_npc/service.py:30-99`）；⑤ 故事概率化 + 事件层级（`config.yml:110-122`）；⑥ 互动响应跨月轮询不阻塞（`mutual_action.py:358-388`）；⑦ 开局重写 240s 总预算/分块/fallback（`world_lore_rewrite/runner.py:31-70`）；⑧ 事件 SQLite 分页与存档只留 1000 条（`event_storage.py`、`config.yml:221-222`）；⑨ 前端增量 tick 限制 50 个角色更新（`loop_runtime.py:12`）。CPU/内存侧未见优化：O(N) 感知与 O(N²) 宗门战争在小规模（默认 9 NPC）下未构成问题。

10. **若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
    ① 世界级干预：在 `src/server/services/world_control.py` 加语义命令 + `public_v1/command.py` DTO + `GameCommandService` 经 `runtime.run_mutation()` 落地，前端加状态栏面板（现有先例：`set_phenomenon`、`create_avatar`、`set_long_term_objective`，`game_command_service.py:150-276`）。② 新动作玩法：加动作类 + 注册 + po 文案，无需改主循环；需要新状态就挂 `Avatar` 字段并在 `avatar_save_mixin.py/avatar_load_mixin.py` 补序列化。③ 新世界随机事件：在 `phases/world.py` 新增 phase 函数并插入 `phase_registry.py` 索引 + `config.yml` 概率。④ 新 UI 面板：`web/src/components/game/panels/` + composable + `stores/ui.ts`，数据走 `/api/v1/query/*` 与 socket router 新消息类型。⑤ 外部 Agent 控制：直接调 `/api/v1/command/*` 与 `/api/v1/query/*`（`docs/specs/external-control-api.md`）。注意所有写操作必须走 `runtime.run_mutation()`，否则会与 `Simulator.step()` 并发写 world。
