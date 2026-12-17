# 29-phos 深度调研报告：Phos（OpenPaxHistoria）

## 0. 元信息与仓库速览

- 项目 / 仓库：Phos（FastAPI 应用标题写作 `OpenPaxHistoria`，`backend/app/main.py:7`） / https://github.com/Ant3iros/Phos / 本地路径 `repos/29-phos`
- commit：`f0aaa4b746b38f3ee187171d57934e832340fbcb`，提交时间 `2026-07-05T21:00:48+02:00`，提交信息 "Refonte guerre progressive, cartes galaxie WH40k/Star Wars, petits États"（法语：渐进战争重构、星战/战锤40K银河地图、小国）。`git log --oneline` 仅 1 条记录，无法从历史判断迭代节奏与是否归档。
- 许可证：MIT，`Copyright (c) 2026 Ant3iros`（`LICENSE:1-3`）。
- 规模：79 个非 `.git` 文件；扩展名 27 `.py`、16 `.json`、12 `.tsx`、6 `.ts`、2 `.js`、2 `.jpg`、2 `.jpeg` 等。代码约 12.1k 行：`backend/app` 3,623 行 Python（其中 `game_engine.py` 1,264 行、`ai_service.py` 988 行）；`scripts/` 2,530 行 Python；`frontend/src` 5,965 行 TS/TSX（`ScenarioEditor.tsx` 1,368 行、`Game.tsx` 874 行、`WorldMap.tsx` 749 行）。数据约 15.6k 行 JSON：`default_2016.json` 444 KB、`starwars.json` 16 KB、`warhammer40k.json` 25 KB、`regions_meta.json` 42 KB、两张自定义地图 24–27 KB、3 个会话目录共 6 份快照（40–61 KB/份）；`frontend/public/ne_admin1.json` 2.3 MB。
- 维护状态：无 CI、无测试、无 CHANGELOG、无 `docs/`（仅 `doc/` 下 4 张截图）；README 提到 147 国、战锤 40K "in preparation"，与仓库现状（160 国、战锤/星战场景与地图已存在）不一致，说明文档滞后于一次较大重构。仓库内直接提交了本机会话快照（`backend/app/data/sessions/*/turn_*.json`），说明数据目录被当作演示资产一并提交。
- 一句话定位：单人网页端"文本即玩法"的地缘政治叙事模拟器——玩家选定一个国家，以自由文本写政府决策、与他国/同盟/顾问对话；OpenAI 兼容的大模型（默认 Socle 托管的 `qwen3-235b-a22b-instruct-2507`，可切本地 Ollama、text-generation-webui 或 DeepSeek）负责生成世界事件、裁定行动后果、扮演他国与顾问；确定性 Python 引擎负责日期推进、数值钳制与结算、经济复利、条约、战争与地区状态、快照存档。README 自述 "OpenSource game inspired by the game Pax Historia"（`README.md:3`）[自述]。

---

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

Phos 把"历史/地缘推演"抽象为三层：**结构化的宏观国家状态**（稳定度、关系矩阵、GDP、军力、五项战略指数、装备、领土状态）、**LLM 生成的叙事与判断**（事件、行动裁定、外交回复、顾问建议、回合总结）、**显式规则结算**（钳制、日历、经济复利、条约、战争/地区）。设计目标是让玩家能"像治国一样写决定"，同时用确定性代码兜底，使 LLM 的文本只以"受约束的数值增量/事件记录"形式进入状态 `[归纳]`。这一取舍决定了全仓结构：`ai_service.py` 只产出文本或结构化 dict，所有状态修改集中在 `game_engine.py`，`routers` 负责编排与流式传输。它不模拟地形、气候、生态、人口流动与个体居民，宏观层只有"国家"一个粒度（外加 9 个大国的一级行政区）——这是与《WorldBox》式上帝模拟最本质的差异 `[归纳]`。

### 1.2 顶层模块图

```
┌─────────────────────────── frontend (React 18 + Vite 5 + Zustand + Tailwind) ───────────────────────┐
│ pages/Home.tsx(选场景/国家/读档)  pages/Game.tsx(行动队列/模拟时长/流式日志/回合 diff/三栏面板)      │
│ pages/ScenarioEditor.tsx(real-world 改参 / custom 上传 GeoJSON 建阵营)                               │
│ components/Map/WorldMap.tsx(react-simple-maps: 国家层 + ADM1 层 + 自定义 GeoJSON + POI + 首都)       │
│ components/Diplomacy|Advisor|Dashboard|Regions|UI/...  (Panel 组件)                                 │
│ api/client.ts(axios + 手写 fetch SSE 读取；把模型配置放进 5 个请求头)  store/settingsStore.ts(持久化)│
└───────────────────────────────────────────┬─────────────────────────────────────────────────────────┘
                                            │ /api/*（vite proxy；nginx proxy_buffering off）
┌───────────────────────────────────────────▼─────────────────────────────────────────────────────────┐
│ backend（Python 3.11 + FastAPI，main.py 挂 7 个 router）                                             │
│ routers/game.py       建会话、读状态、动作队列、POST /simulate（SSE 主循环）、快照恢复、删档            │
│ routers/diplomacy.py  单国外交 / 群聊（同盟或自定义组）SSE：角色回复 → 裁判 LLM → 效果结算             │
│ routers/advisor.py    顾问问答、固定简报、回合叙事总结（均 SSE）                                       │
│ routers/scenarios.py  场景 CRUD（写 data/custom_scenarios/）                                          │
│ routers/regions.py    手动占领/解放/独立/统一 ADM1 区                                                  │
│ routers/maps.py       自定义 GeoJSON 上传/下载/删除                                                    │
│ routers/ai.py         POST /ai/sync-agent（仅 socle：重建 agent）                                      │
│ services/ai_service.py     988 行：全部提示词、OpenAI 兼容客户端、JSON 解析与钳制、socle 记忆           │
│ services/game_engine.py   1264 行：状态合并、日历推进、动作/事件/稳定度/战争/地区/条约/经济、持久化       │
│ services/scenario_loader.py 场景目录读取与内存缓存                                                     │
│ models/{game,country,scenario}.py  Pydantic 数据模型                                                    │
│ data/ scenarios/*.json  custom_maps/*.json  regions_meta.json（294 区/9 国）  sessions/<sid>/turn_*.json │
└───────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

目录职责与代表文件：

| 目录/文件 | 职责 | 关键锚点 |
|---|---|---|
| `backend/app/routers/game.py` | 建会话、读合并状态、队列入删、`/simulate` SSE 主循环、快照列表/恢复、`/end-turn` 兼容壳 | `game.py:12-31, 74-108, 111-275, 278-301` |
| `backend/app/routers/diplomacy.py` | 单国/群组对话、历史查询；回复后调"裁判"LLM 结算 | `diplomacy.py:14-152, 154-212, 215-242` |
| `backend/app/routers/advisor.py` | 顾问问答、固定法文简报、回合总结 | `advisor.py:12-50, 53-65, 68-105` |
| `backend/app/routers/regions.py` | 手动占领/解放/独立/统一 | `regions.py:39-70` |
| `backend/app/routers/maps.py` | GeoJSON 上传校验、UUID 路径、删除 | `maps.py:17-21, 24-60, 63-77` |
| `backend/app/services/ai_service.py` | 提示词、多后端适配、流式/同步回退、解析与钳制、记忆 | `ai_service.py:11-17, 48-88, 148-286, 446-701, 704-957` |
| `backend/app/services/game_engine.py` | 时间、动作结算、经济、条约、外交效果、战争、地区、快照 | `game_engine.py:66-375, 561-742, 745-1067, 1110-1263` |
| `frontend/src/pages/Game.tsx` | 行动队列、模拟时长、流式日志、回合 diff 卡片、面板切换 | `Game.tsx:122-212, 431-709` |
| `frontend/src/components/Map/WorldMap.tsx` | 三层地图、三视图、关系/稳定度着色、POI、缩放、图例 | `WorldMap.tsx:14-15, 321-333, 379-430, 446-602, 654-671` |
| `frontend/src/components/Dashboard/CountryDashboard.tsx` | 国家面板：稳定度/指数/经济/军力/装备/条约/外交史 | `CountryDashboard.tsx:151-159, 197-233, 247-260, 306-355` |
| `scripts/*.py` | 离线数据注入：小国、装备/部门/战略指数、nation_brief、银河多边形 | `gen_country_data.py:70-131`, `gen_galaxy_maps.py:36-134`, `inject_nation_briefs.py:14, 1021-1046` |

### 1.3 依赖方向与入口

- 入口：`backend/app/main.py:6-26` 创建 FastAPI 并把 `game/diplomacy/advisor/scenarios/regions/maps/ai` 7 个 router 挂到 `/api`，另有 `/api/health` 返回 `api_base_url` 与 `model`（`main.py:29-35`，注意会暴露服务端默认模型名与配置）。前端入口 `frontend/src/main.tsx` → `App.tsx` 路由。
- 依赖方向严格单向：`routers → services (ai_service, game_engine, scenario_loader) → models (Pydantic) → data (JSON)`；`services` 之间只有 `game_engine` 导入 `scenario_loader`。`ai_service` 不直接读写会话，只接收 dict 与 `AiConfig` 返回文本/结构化 dict，因此可独立替换模型或改写提示 `[归纳]`。
- 配置：`backend/app/config.py:5-27` 用 `pydantic-settings`，`env_prefix="PAX_"`，默认 `api_base_url="https://app.socle.ai/api/v1"`、`api_key="sk-change-me"`、`model="MJ Phos"`（占位，实际由 `_llm_from_config` 回退为 `DEFAULT_SOCLE_MODEL="qwen3-235b-a22b-instruct-2507"`，`ai_service.py:14, 85-88`）。`backend/.env.example:3` 仍写旧地址 `https://api.socle.ai/v1`，与 `config.py:7` 不一致。
- 请求期的 AI 配置来自请求头而非会话：`dependencies.py:7-29` 的 `get_ai_config` 读取 `x-api-key / x-api-base-url / x-api-model / x-api-provider / x-api-language`，`provider` 缺省 `"socle"`，`language` 缺省 `"English"`；前端 `client.ts:7-15` 每次 axios 请求、`apiHeaders()`（`client.ts:17-26`）每次 fetch 都把 localStorage 中的设置塞进这些头。

### 1.4 端到端调用链（输入 → 状态变更 → 流式渲染 → 存档）

以"玩家在 2016 场景扮演中国，入队一条行动，点击 1 month 模拟"为例，逐步追踪真实代码：

1. **输入与入队**：玩家在 `Game.tsx:729-751` 的 textarea 回车 → `queueAction()`（`Game.tsx:130-135`）→ `gameApi.queueAction` → `POST /api/game/{sid}/queue`（`client.ts:66-67`）→ `routers/game.py:74-81` → `game_engine.queue_action` 追加 `PendingAction(content=...)` 到 `session.pending_actions` 并整份 `_save_session`（`game_engine.py:190-198`）→ 前端 `refreshState()` 重拉状态。
2. **触发模拟**：玩家点击 "1 month"（`Game.tsx:753-766`，`SIM_DURATIONS` 定义于 `122-128`）→ `startSimulation()` 先记录 `preSimSnapshot`（稳定度/经济/军力修正/五项指数/装备，用于回合 diff，`Game.tsx:155-173`）→ `streamSimulation(sid, {months:1}, ...)`（`Game.tsx:181-211`）→ `client.ts:130-167` 发起 `POST /api/game/{sid}/simulate` 并用 `res.body.getReader()` 逐行解析 `data: ` 前缀 JSON。
3. **服务端准备**：`routers/game.py:111-135` 校验会话/场景/玩家，取出 `pending = [a.content for a in session.pending_actions]` 并**立即清空队列**（`130-131`），`total_units = max(1, months)=1`、`unit_days = 30`、`scale = 1.0`。
4. **事件生成**：`event_stream()` 把队列动作按 `actions_by_unit[i % total_units]` 分配（`game.py:140-142`）；`generate_events = True`（月模式，`149`）；构造 `pc_data = merge_country(player_country, player_state)` 与 `pnc = _build_nation_context(pc_data, ps)`（`157-159`），`await ai_service.generate_turn_events(...)`（`160-168`）→ `ai_service.py:704-758` 拼 system 提示词 → `chat()` → 因 `provider != socle` 走 `_chat_completions`（`ai_service.py:225-231, 268-275`）→ 返回原始文本 → `_parse_events_json` 正则取 `[...]`、逐条校验 type/钳制数值（`ai_service.py:761-791`）。
5. **行动裁定**：对每条动作，`merge_country` 刷新玩家数据并取最近 4 条外交作为 `recent_diplomacy`（`game.py:178-181`），`await ai_service.process_player_action(...)`（`game.py:188-198`）→ 模型输出 JSON 文本 → `_parse_action_json` 正则取 `{...}` → `_normalize_action_data` → 逐字段钳制并组装 `narrative/applicable/relation_changes/stability_delta/economy_delta/military_delta/domestic_events/map_poi/stat_deltas/equipment_changes/future_events`（`ai_service.py:603-701`）。
6. **时间与规则结算**：`apply_simulation_unit(session, first_action, events, days=30, scale=1.0)`（`game.py:219-220` → `game_engine.py:321-376`）：先 `day+30` 推月/年并 `turn+=1`；创建 `WorldEvent` 并应用关系与（当玩家在 affected 时）稳定度/经济（`343-365`）；调 `apply_action_result_to_session` 写动作增量（`367-368` → `212-318`）；`_fire_pending_consequences`（`370`）；`_check_stability_crisis`（`371`）；`_progress_war_invasions`（`372`）；`_apply_treaty_effects`（`373`）；`_simulate_economic_tick`（`374`）；最后 `_save_session(session)` 原子写文件（`375-376`）。
7. **动态记忆**：若 `session.turn % 3 == 0`（`game.py:231`），取本单元事件与新生 `DomesticEvent` 标题，调 `update_dynamic_brief`（`236-243`）并写回 `brief_ps["dynamic_brief"]` 再保存（`244-247`）；失败静默（`248-249`）。
8. **SSE 推送与渲染**：`yield` 一条 `month_start`（含 year/month/day/turn），随后逐条 `world_event`、`action_result`（含 narrative 与各 delta）、`domestic_event`、`poi_added`（`game.py:254-269`）。前端 `setSimEvents` 累积并按类型着色渲染 Simulation log；`poi_added` 同时进入 `streamingPois` 叠加到地图（`Game.tsx:184-197, 560-709`）。
9. **收尾与持久化**：整段模拟结束调用 `_save_snapshot(session)`（`game.py:271`），`yield done` 携带 `final_stability/final_economy_modifier/final_military_modifier/world_event_count/action_count/treaty_count`（`272-273`）；前端收到 `done` 后 `refreshState()` 重新 `GET /api/game/{sid}`（`game_engine.py:120-175`：合并 160 国 + 动态国家，附最近 10 条世界事件、20 条内生、20 条外交、10 条行动、POI、条约、地区状态），刷新右上回合 diff 卡片（`Game.tsx:431-558`）、Dashboard、地图着色与新闻流。
10. **读档/回滚**：玩家打开快照列表 `GET /api/game/{sid}/snapshots`（`game.py:287-301`）→ `restoreSnapshot(turn)` → `POST /api/game/{sid}/restore/{turn}` → `game_engine.restore_snapshot` 读 `turn_XXXXX.json`、`GameSession(**data)`、覆盖 `_sessions[sid]` 并回写主文件（`game_engine.py:433-443`）。

### 1.5 数据流小结

`JSON 场景（静态国家） + 会话 country_states（动态标量）` 在读取时经 `merge_country` 合成"国家视图" → 作为 LLM 上下文；LLM 输出的结构化增量经解析层与引擎两层钳制 → 写入 `country_states / world_events / domestic_events / pending_consequences / map_pois / treaties` → 整份会话 JSON 落盘（主档 + 回合快照）→ 前端通过一次 `GET` 聚合响应 + 模拟时的 SSE 增量渲染。叙事（文本）与状态（数值）之间唯一的回写通道就是这些结构化字段，没有让 LLM 直接改写任意状态 `[归纳]`。

### 1.6 全模块覆盖表（精读状态）

| 模块/文件 | 行数 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|
| `backend/app/services/game_engine.py` | 1,264 | 全文分段 | 时间、动作结算、经济、战争、地区、快照 | 双层钳制、延迟后果、渐进战争、独立继承 |
| `backend/app/services/ai_service.py` | 988 | 全文分段 | 9 类提示词、解析钳制、socle/本地适配、记忆 | 分层 brief、规则说明书 prompt、裁判分离 |
| `backend/app/routers/game.py` | 309 | 全文 | 队列、`/simulate` SSE 主循环、快照 | 队列轮转分配、事件节流、SSE 协议 |
| `backend/app/routers/diplomacy.py` | 242 | 全文 | 单国/群聊外交流水线 | 回复→裁判→结算、伪群组 id |
| `backend/app/routers/advisor.py` | 105 | 全文 | 顾问/简报/总结 SSE | 提示词上下文切片 |
| `backend/app/routers/{maps,regions,scenarios,ai}.py` | 77/70/51/13 | 全文 | 上传校验、地区操作、场景 CRUD | UUID 守卫、稀疏地区状态 |
| `backend/app/models/{game,country,scenario}.py` | 166/66/45 | 全文 | Pydantic 模型 | 会话聚合根与事件结构 |
| `backend/app/services/scenario_loader.py` | 79 | 全文 | 场景读写与缓存 | 双目录（内置/自定义） |
| `backend/app/data/regions.py` | 59 | 全文 | 294 区注册表、3 字母 ID | 轻量行政区表 |
| `backend/app/{main,config,dependencies}.py` | 35/27/29 | 全文 | FastAPI、设置、请求头配置 | 每请求 API 配置头 |
| `scripts/gen_country_data.py` | 185 | 全文 | 注入指数/部门/装备 | strength→装备公式 |
| `scripts/gen_galaxy_maps.py` | 134 | 全文 | 极坐标噪声地图 | 无资产虚构地图 |
| `scripts/{add_africa_ca,add_caribbean,add_small_states,inject_nation_briefs}.py` | 666/278/220/1047 | 分段/首尾 | 离线补国、brief | 数据工程流水线 |
| `frontend/src/pages/Game.tsx` | 874 | 近全文（240–300 补读） | 三栏游戏界面、模拟流、回合 diff | 流式中止、diff 卡片 |
| `frontend/src/pages/ScenarioEditor.tsx` | 1,368 | 分段+检索 | 双模式场景编辑、GeoJSON 上传 | ID 属性探测、领地绑定 |
| `frontend/src/pages/Home.tsx` | 313 | 全文 | 场景/国家/读档选择 | 继续游戏卡片 |
| `frontend/src/components/Map/WorldMap.tsx` | 749 | 分段近全文 | 三层地图与着色 | 自定义地图/ADM1 叠加 |
| `frontend/src/components/Dashboard/CountryDashboard.tsx` | 457 | 全文 | 国家面板 | sparkline/阈值着色 |
| `frontend/src/components/Diplomacy/DiplomacyPanel.tsx` | 510 | 分段 | 外交聊天、群组伪国家 | 效果徽章、groupId |
| `frontend/src/components/Regions/RegionPanel.tsx` | 301 | 全文 | 占领/独立操作 | 区级交互 |
| `frontend/src/components/{Advisor,UI}/*` | 228/266/115 | 全文 | 顾问、设置、新闻 | 配置仅存 localStorage |
| `frontend/src/{api/client,store/*,types/index}.ts` | 295/73/42/265 | 全文 | SSE 解析、Zustand、类型 | 手写 SSE 行读取、持久化设置 |
| `docker-compose.yml`/`Makefile`/`Dockerfile`/`nginx.conf`/`requirements.txt`/`package.json` | — | 全文 | 部署与依赖 | nginx SSE 关缓冲、host-gateway |

---

## 2. 核心模拟循环与时间调度

### 2.1 没有实时主循环：时间由玩家触发的离散"模拟单元"推进

- 引擎没有 `tick/loop/fixed_update`。唯一时钟是 `GameSession.year/month/day`（`models/game.py:108-111`），由 `POST /api/game/{sid}/simulate` 驱动；旧接口 `/end-turn` 只是 `simulate(session_id, SimulateRequest(months=1))` 的兼容壳（`routers/game.py:278-284`）。
- `SimulateRequest`（`models/game.py:138-152`）：`months: int = 0`、`weeks: int = 0`；`is_week_mode` 为 `weeks > 0`；`total_units = weeks if is_week_mode else max(1, months)`；`unit_days = 7 if is_week_mode else 30`。注意 `months=0, weeks=0` 时 `max(1,0)=1`，仍会推进 1 个月；`weeks` 与 `months` 同时非零时周模式优先。
- 每次推进的核心代码（`game_engine.py:332-340`）：

```python
day = getattr(session, 'day', 1) + days
while day > 30:
    day -= 30
    session.month += 1
    if session.month > 12:
        session.month = 1
        session.year += 1
session.day = day
session.turn += 1
```

  即每月硬编码 30 天。月模式从 day=1 加 30 天回到下月 1 日；周模式从 day=1 起依次为 8、15、22、29、36→下月 6、13、20、27、34→再下月 4……日号逐月漂移，并非严格自然周 `[归纳]`。仓库内会话 `445a2da1-.../turn_00001.json ~ turn_00004.json` 正是这一行为的实证：turn 1 = 2016-01-01，turn 2 = 2016-01-08，turn 3 = 2016-02-08（29+7=36→2 月 6 日？实测文件显示 2 月 8 日，说明该次运行由 1 月 1 日经 4 个周单元到 1 月 29 日后再 +7=36→2 月 6 日，与快照日期 2 月 8 日差 2 天；无论细节如何，月边界不贴自然月是确定事实），turn 4 = 2016-02-15，同时 `day` 字段为旧快照补齐后的默认值。
- 缩放因子 `scale = unit_days / 30.0`（`routers/game.py:135`）：周模式下 `stability_delta`、`economy_delta`、`military_delta`、战略指数、GDP 季度复利均按天数比例缩小（`game_engine.py:226-234, 254-267, 550, 740`）。但部分规则**不随 scale 变化**：战争损耗 `_apply_war_attrition`、延迟后果 `_fire_pending_consequences` 的 `stability/economy_impact`、稳定度危机 `_check_stability_crisis`、条约 relation bonus 均直接施加整月量（`game_engine.py:561-577, 763-768, 888-896`）。因此周模式下每周都会吃一次整月战争损耗与条约效果，量级被放大 4 倍左右 `[推断]`。
- 单元数量与 LLM 调用是线性关系：每次 `/simulate` 请求在一个 SSE 生成器里串行处理 `total_units` 个单元（`routers/game.py:147-270`），没有后台任务、任务表或断点续跑；请求断开即中止协程（见 §2.5）。

### 2.2 系统/阶段执行顺序

`apply_simulation_unit` 内部顺序（`game_engine.py:342-376`）是整套"确定性规则"的骨架：

| 顺序 | 阶段 | 函数/锚点 | 关键行为与参数 |
|---|---|---|---|
| 1 | 推进时间 | `game_engine.py:332-340` | `day += days`，30 天进月、12 月进年，`turn += 1` |
| 2 | 世界事件 | `game_engine.py:343-365` | 构造 `WorldEvent`，钳制 `stability_impact ∈ [-30,10]`、`economy_impact ∈ [-0.08,0.05]`；追加 `world_events`；对事件列出的国家写 `relation_changes`；仅当玩家在 `affected_countries` 时施加稳定度/经济 |
| 3 | 行动结算 | `apply_action_result_to_session`，`212-318` | 写 `action_history` 之外的全部动作增量：关系、玩家稳定度（±30 解析钳制、0–100）、`military_modifier`、`economy_delta`、内生事件（≤2，每条再扣稳定度）、战略指数、装备、POI（≤1）、延迟后果（≤2） |
| 4 | 延迟后果到期 | `_fire_pending_consequences`，`745-771` | `(year, month) >= trigger` 的 `PendingConsequence` 转 `WorldEvent`（`affected=[player]`，`triggered_by_player=True`），施加稳定度/经济后移除 |
| 5 | 稳定度危机 | `_check_stability_crisis`，`774-797` | 玩家稳定度 < 10 且 `random.random() <= 0.6`（即 60%）→ 追加 severity=3、`stability_impact=-10` 的 `DomesticEvent` 并再扣 10；无政变逻辑 |
| 6 | 战争推进 | `_progress_war_invasions`，`929-1067` | 遍历 `at_war_with` 战争对：损耗、选进攻方、按概率占领 ADM1 区或加控制百分比、触发同盟防御、可能投降 |
| 7 | 条约效果 | `_apply_treaty_effects`，`561-577` | 玩家参与且 `economy_bonus` 非零 → `economy_modifier *= (1 + bonus/12)`；`relation_bonus` → 双向关系 `+= bonus`（上限 100） |
| 8 | 经济 tick | `_simulate_economic_tick`，`712-742` | 仅 `month ∈ {3,6,9,12}` 且本 turn 未更新过 → GDP/人均按 `gdp_growth/4` 复利 |
| 9 | 保存 | `game_engine.py:375-376` | `updated_at` 更新并 `_save_session` 原子写 |

顺序带来的设计后果：行动的经济冲击先于本单元季度复利生效；先扣稳定度再做危机判定；事件的关系变化写给所有受影响国，但稳定度/经济只作用于玩家（`game_engine.py:357-365`）；其余 159 国没有独立的逐单位国内演化、建设或 AI 决策，世界演化完全来自 LLM 事件文本与关系 delta `[归纳]`。

### 2.3 分频更新与节流

- **世界事件**：`generate_events = not req.is_week_mode or (unit_i % 4 == 0)`（`routers/game.py:149`）——月模式每单元（每月）1 次 LLM 调用；周模式每 4 周 1 次（即每 2–3 个自然月一次，随漂移变动）。仓库会话快照可证：turn 2 时事件从 5 条初始增至 9 条（生成 4 条），turn 3、turn 4 事件数保持 9（未生成）。
- **`dynamic_brief`**：每 3 回合（`session.turn % 3 == 0`）更新一次（`routers/game.py:231-249`），把最近 6 条事件标题总结为 3–5 条英文 bullet 写入 `country_states[player]["dynamic_brief"]`；`_build_nation_context` 每次拼在 `nation_brief` 之后（`ai_service.py:48-64`）。仓库会话 `445a.../turn_00003.json` 中可见 `[RECENT DEVELOPMENTS — People's Republic of China]` 摘要与 "Political stability remains low at 33/100..."。
- **外交群聊**：每次玩家发言最多随机抽 2 名成员回复（`diplomacy.py:64`），逐名串行"流式回复 → 裁判 → 写效果"（`diplomacy.py:87-145`）；单国对话固定 2 次 LLM 调用（回复 + 裁判，`diplomacy.py:173-207`）。
- **关系/事件滚动窗口**：`get_game_state` 只回传 `world_events[-10:]`、`domestic_events[-20:]`、`diplomatic_history[-20:]`、`action_history[-10:]`（`game_engine.py:164-168`），而会话文件保留全量历史，磁盘随回合单调增长。

### 2.4 暂停/加速/倍速

- 没有引擎内的速度控制。所谓"加速"就是一次请求多个单元（前端提供 1 周、1 月、3 月、6 月、1 年五档，`Game.tsx:122-128`），每单元仍然串行等待 LLM；"3 个月"= 连续 3 次事件生成 + 动作裁定 + 结算。
- "Stop" 通过 `AbortController.abort()` 断开 fetch（`Game.tsx:214-220`、`client.ts:137,166`），`pauseSimulation` 仅前端把 `isSimulating=false, simDone=true` 并刷新状态。服务端生成器在被取消时已完成的单元已逐单元 `_save_session`（`game_engine.py:376`），但快照只在整段模拟结束才 `_save_snapshot`（`routers/game.py:271`），因此中断后主档是部分推进、快照仍是旧回合 `[推断]`。
- 无预约事件队列/协程调度；唯一的"延迟任务"是 `PendingConsequence(trigger_year, trigger_month, ...)`（`models/game.py:85-94`），以月粒度比较触发（`game_engine.py:752`），日字段不参与。

### 2.5 关键常量参数表（时间、调度与持久化）

| 常量/参数 | 值 | 位置 | 作用 |
|---|---|---|---|
| 每月天数 | `30`（硬编码 `while day > 30`） | `game_engine.py:333` | 日历进位 |
| 月/周单元天数 | 月 `30`，周 `7` | `models/game.py:150-152` | `SimulateRequest.unit_days` |
| 单元数 | `weeks` 或 `max(1, months)` | `models/game.py:146-148` | 一次请求的循环次数 |
| 动作缩放 | `scale = unit_days / 30.0` | `routers/game.py:135` | 缩放部分 delta 与季度增长 |
| 事件生成节流 | 月模式每单元；周模式 `unit_i % 4 == 0` | `routers/game.py:149` | 控制 LLM 调用数 |
| 动态摘要频率 | `session.turn % 3 == 0` | `routers/game.py:231` | 更新 `dynamic_brief` |
| 快照保留数 | `MAX_SNAPSHOTS = 10` | `game_engine.py:12, 50-52` | 删除最旧快照 |
| 快照文件名 | `turn_{turn:05d}.json` | `game_engine.py:46` | 按回合排序与恢复 |
| 会话目录 | `services/../data/sessions`（硬编码） | `game_engine.py:11` | 注意 `config.py:22` 的 `sessions_dir` 未被使用 |
| 前端模拟档位 | 1 周 / 1 月 / 3 月 / 6 月 / 1 年 | `Game.tsx:122-128` | 用户可选时长 |
| 最近事件窗口 | world `[-10:]`、domestic `[-20:]`、diplomacy `[-20:]`、action `[-10:]` | `game_engine.py:164-168` | `get_game_state` 输出裁剪 |
| 顾问/总结/行动上下文窗口 | 事件 `[-4:]` / `[-6:]`、行动 `[-5:]`、外交 `[-6:]` 或 `[-4:]` | `ai_service.py:414, 467, 716, 806-811` | 提示词截断 |
| 默认模型名 | `DEFAULT_SOCLE_MODEL = "qwen3-235b-a22b-instruct-2507"` | `ai_service.py:14` | socle 默认 LLM |

---

## 3. 世界生成与环境模拟

### 3.1 不适用传统地形/气候模拟

Phos 的世界是**预置数据**而非程序生成：没有噪声高度图、板块、侵蚀、水文、气温/气压/化学元胞自动机，也没有空间网格或空间索引。地图只存在于展示层：默认世界底图由前端从 CDN 拉取 `https://cdn.jsdelivr.net/npm/world-atlas@2/countries-50m.json`（`WorldMap.tsx:14`），本地 `frontend/public/ne_admin1.json` 提供 2.3 MB 的一级行政区多边形作覆盖层（`WorldMap.tsx:15, 569`）。后端只存 294 个 ADM1 区的元数据（`backend/app/data/regions_meta.json`，字段 `country_id/name/name_fr/lat/lon`，仅覆盖 AUS(9)、BRA(27)、CAN(13)、CHN(31)、IDN(33)、IND(36)、RUS(85)、USA(51)、ZAF(9) 九国，`data/regions.py:1,12`）。因此"世界模拟"的底层环境只是标量状态与经济复利，不存在《WorldBox》式的地块/生态/流体模拟 `[归纳]`。

### 3.2 数据生成管线（离线脚本 → JSON 场景）

场景格式由 `Scenario` 模型定义（`models/scenario.py:23-36`）：`id/name/description/start_year/start_month/map_style/custom_map_id/custom_map_feature_id_property/initial_territories/countries/alliances/initial_events/custom`。`default_2016.json` 实测含 160 国、6 同盟（NATO 26、EU 28、SCO 8、BRICS 5、ASEAN 10、GULF 6）、5 条初始事件、0 条 `initial_territories`。生成/补全流程全部是离线一次性脚本：

1. **骨架与大国数据**：初始场景手写（作者身份为法语母语者，字段值大量法语，如意识形态 `libéral_démocratie`、部门键 `industrie`）。
2. **补小国**：`scripts/add_africa_ca.py`（中美洲 HND/SLV/NIC + 缺失非洲国，文件内定义 `eq()/sec()/ns()` 辅助函数生成装备/部门/战略指数，写入 `data['countries'][cid] = country`，末尾 `print Total countries`）；`scripts/add_caribbean.py`（加勒比 7 国）；`scripts/add_small_states.py`（小岛国/微型国家，用 `country(...)` 工厂函数构造；且**只在此脚本**里做了"把新国关系镜像写回对方国家"的循环：`other.setdefault("relations", {}).setdefault(cid, score)`）。
3. **注入派生字段**：`scripts/gen_country_data.py` 为全部国家注入 `national_stats`（`NATIONAL_STATS` 显式表 100+ 国，缺省时按 `mil_s*4`、人均 GDP 估算）、`economy.sectors`（`SECTORS_EXPLICIT` 或 `sectors_from_gdp_per_cap` 按人均 GDP 分 7 档，`70-77`）、`military.equipment`（`EQUIPMENT_EXPLICIT` 显式表，否则 `equipment_from_strength(strength, gdp, budget_pct)`：`STRENGTH_BASES` 6 类基础量 × `sqrt(max(0.1, gdp*budget_pct/100/50))`，`107-131`）。
4. **注入 `nation_brief`**：`scripts/inject_nation_briefs.py`（1,047 行，147 份英文要点，`NATION_BRIEFS` 字典，每份 3–6 条：政治格局/主要挑战/地区紧张/经济/战略资产/2016 语境）。脚本把所有国家都写入 `nation_brief`，缺失的写空字符串——实测 160 国中 147 国有非空 brief，缺的 13 国（COM、CPV、MUS、SYC、STP、MDV、MLT、SGP、BHR、BRN、FJI、PNG、TLS）恰好是 `add_small_states.py` 加的小岛国，与 README 的 "147 countries" 同源。
5. **自定义题材场景**：`scripts/gen_galaxy_maps.py` 生成两张 GeoJSON 地图与对应 `custom_maps/<uuid>.json`；`starwars.json`（6 阵营、1 同盟、3 初始事件、11 条领地映射：`deep_core/core_worlds/colonies/inner_rim/expansion_region/mid_rim → EMPIRE`、`outer_rim → REBELS`、`hutt_space → HUTTS`、`corporate_sector → CSA`、`mandalore_sector → MANDO`、`unknown_regions → CHISS`）、`warhammer40k.json`（9 阵营、2 同盟、3 初始事件、14 条领地映射，起始年 `40999`）为手写；装备键改为题材键（`destroyers_stellaires`、`chasseurs_TIE`、`stormtroopers`、`titan_engines` 等），因为装备键是自由字符串（`ai_service.py:657-662`），引擎不校验。

**运行时不生成世界**：`scenario_loader.load_scenario` 只从 `data/scenarios/` 与 `data/custom_scenarios/` 读同名 JSON 并 `Scenario(**data)` 校验、缓存（`scenario_loader.py:17-30`）；`create_session` 把 `scenario.countries[cid]` 的初始字段复制到 `country_states`（`game_engine.py:73-84`）。所有地图边界、疆域、资源都在离线阶段写死。

### 3.3 银河地图生成的几何算法

`gen_galaxy_maps.py` 用极坐标在经纬度平面构造多边形（`gen_galaxy_maps.py:19-75`）：椭圆压缩 `SX=0.90, SY=0.62`；`_pt(theta,r)` 把极坐标转成 `[r·cosθ·SX, r·sinθ·SY]`；`wedge(theta0,theta1,r0,r1)` 画扇环——外弧按 3° 步长逆时针递减并施加正弦扰动 `rr = r1 * (1 + a1·sin(3t+p1) + a2·sin(7t+p2))`，内弧为规则圆弧，最后首尾闭合；`ring` 是 `wedge(0.4, 359.6, r0, r1)` 留一道细缝；`disc` 用 3° 步长、半径扰动 `1.6*a1·sin(3t+p1)+1.6*a2·sin(6t+p2)`；`blob(theta,dist,radius)` 把圆盘平移到极坐标位置。噪声参数由 `random.Random` 固定种子抽取（`rng = random.Random(40000)` 用于战锤、`1977` 用于星战，`23, 117`），保证可重复。代码片段：

```python
def _noise_params():
    return (rng.uniform(0.03, 0.07), rng.uniform(0, 6.28),
            rng.uniform(0.015, 0.035), rng.uniform(0, 6.28))

def wedge(theta0, theta1, r0, r1, organic=True):
    a1, p1, a2, p2 = _noise_params() if organic else (0, 0, 0, 0)
    step = 3.0
    pts = []
    t = theta1
    while t >= theta0 - 1e-9:                      # 外弧顺时针
        rr = r1 * (1 + a1 * math.sin(3 * math.radians(t) + p1)
                     + a2 * math.sin(7 * math.radians(t) + p2))
        pts.append(_pt(t, rr)); t -= step
    t = theta0
    while t <= theta1 + 1e-9:                      # 内弧逆时针
        pts.append(_pt(t, r0)); t += step
    pts.append(pts[0])
    return pts
```

这是"虚构世界观零美术资产快速出地图"的实用做法：只需 ID 与名称，多边形几何由代码生成；缺点是无拓扑约束（相邻区域可能重叠或留白，`blob` 直接叠在 `wedge` 上，靠 SVG 绘制顺序覆盖，`gen_galaxy_maps.py:103-112` 注释 "Pockets (drawn on top of the segmentum wedges)"），也没有接邻关系数据 `[归纳]`。

### 3.4 自定义地图上传与领地绑定

- `POST /api/maps/upload`（`routers/maps.py:24-60`）：`json.loads(content)` 失败返回 400；`type` 必须为 `FeatureCollection` 或 `Feature`；读取完整文件后检查 `len(content) > 50*1024*1024` 返回 413（先读后检，内存峰值可达 2 倍大小）；`map_id = str(uuid.uuid4())`，`_safe_map_path` 用 `re.fullmatch(r"[0-9a-f\-]{36}", map_id)` 防路径穿越；返回 `feature_count`、首要素 properties 键（含 `_feature_id` 标记）。
- 前端 `handleFileChange`（`ScenarioEditor.tsx:236-265`）先用 `FileReader` 本地解析，`autoDetectIdProp` 按 `ID_PRIORITY = ['id','ID','code','CODE','key','KEY','ref','REF','name','NAME','label','LABEL']` 猜领地键（`117, 123-131`），`extractFeatures` 取 ID 与显示名（`133-145`），同时上传后端拿 `map_id`；用户把 feature 指派给阵营后保存为 `initial_territories: {feature_id: faction_id}`（`ScenarioEditor.tsx:551-565`）。
- `WorldMap` 对自定义地图用 `<Geographies geography={customMapUrl}>` 读取（`WorldMap.tsx:465-524`），按 `featureIdProp` 取 `factionId`：玩家亮橙、选中蓝、有阵营则按 `viewMode` 着色（关系/稳定度/阵营色），无阵营深灰、不可点击（`481-521`）。
- 限制：默认世界与自定义地图都只做视觉着色，**没有邻接图/边数据**；战争与独立只看 `at_war_with` 与 ADM1 元数据，不检查是否接壤 `[归纳]`。

### 3.5 底层"环境规则"（可迁移部分）

没有地块/资源流；能称"环境"的只有以下标量规则：
- 经济季度复利与动作/事件乘性冲击（§5.1）；
- 稳定度 0–100、五项战略指数（默认 50，归零上限 120，`game_engine.py:262-265`）；
- 战争中的领土控制百分比或 ADM1 区占用字典；
- 装备数量（7 类地球装备键 + 题材自定义键，上限无约束）；
- 地图 POI 仅作展示：坐标由 `_poi_coordinates(country_id)` 在 `COUNTRY_CENTROIDS`（内置 49 国质心，`ai_service.py:27-45`）基础上加 `random.uniform(-4,4)` 经度、`random.uniform(-3,3)` 纬度；未知国家基准 `[0.0, 0.0]`（`ai_service.py:67-72`）。LLM 如果返回了坐标也不会被使用（`ai_service.py:632-641` 直接覆盖为随机坐标），仓库内置的 160 国中约 111 国无质心，POI 会落在大西洋 `[归纳]`。

### 3.6 场景数据质量实测（关系到 LLM 行为与界面正确性）

对 `default_2016.json` 的只读统计：

| 指标 | 实测值 | 影响 |
|---|---|---|
| 国家数 | 160 | README 仍写 147 |
| 有 `nation_brief` | 147 / 160 | 13 个小岛国在 LLM 语境中只有 `description` 或空 |
| `personality` 非空 | 0 / 160（星战、战锤阵营国家多数有） | 外交提示词 `personality_block` 在默认场景恒为空 |
| `relations` 有向条目 | 1,544 条，均值 9.65 条/国 | 关系矩阵稠密度低 |
| 悬空目标键 | 38 条，26 种（`UAE`(5)、`CHI`(4)、`BIH`(3)、`ALG`(2)、`EU`(2)、`LAO`(2)、`KUR`、`YEM_houthis`、`LBN_hezb` 等） | 指向不存在的国家/非国家行为体，读取时无法匹配；`_apply_relation_changes` 不校验目标，会继续写 |
| 不对称关系 | 714 / 1,544 条（46%） | A 国 `relations[B]` 存在但 B 国无反向条目；地图按玩家视角读取尚可，AI 扮演 B 时看不到对 A 的关系分 |
| 初始事件 | 5 条（沙特断交伊朗、俄乌冲突、叙利亚危机与移民、南海紧张、朝鲜核试） | 只作为 `WorldEvent` 注入历史，不参与关系/稳定度结算 |
| 同盟关系成员 | NATO 26 / EU 28 等 | `_trigger_alliance_defense` 用成员名单，但同盟本身无条约或经济规则 |

这些不一致都能在运行时被放大：例如外交成功加 `relation_delta` 时 `apply_diplomatic_effects` 会同时写双向（`game_engine.py:592-597`），未涉及的悬空键则永久残留。

---

## 4. 实体、AI 与任务系统

### 4.1 实体表示

- 静态实体 `Country`（Pydantic，`models/country.py:34-54`）：`id`（ISO3 或自定义）、`name`、`flag`、`capital`、`continent`、`population`、`government_type`、`ideology`、`leader`、`alliances`、`economy: Optional[CountryEconomy]`、`military: Optional[CountryMilitary]`、`national_stats: Optional[CountryNationalStats]`、`relations: Dict[str, int]`（-100..+100）、`personality_traits: List[str]`、`personality: str`、`description`、`nation_brief`、`color`、`initial_stability: int = 50`。
- 动态状态 `CountryState`（`models/country.py:57-66`）：`id`、`stability=50`、`economy_modifier=1.0`、`military_modifier=1.0`、`relations`、`at_war_with`、`sanctions_by`、`active_events`。**实际运行时并不实例化该类**：`country_states` 是 `Dict[str, dict]`，初始化只放 8 个键（`game_engine.py:73-84`），后续按需惰性加入 `dynamic_brief`（`83`）、`gdp/gdp_growth/gdp_per_capita`（`543-548, 730-735`）、`national_stats`（`261-266`）、`equipment`（`276-283`）、`sectors`（仅在 `merge_country` 读取）与 `last_gdp_update_turn`（`742`）。`CountryState` 模型只作文档。
- 场景国家与运行态分离：读接口 `get_game_state` 用 `merge_country(country, state)`（`game_engine.py:675-699`）把场景 Pydantic 对象 `model_dump()` 后按运行态覆盖 `stability/economy_modifier/military_modifier/relations/at_war_with/sanctions_by/active_events`，再可选覆盖 `national_stats/sectors/equipment/gdp/gdp_growth/gdp_per_capita`。动态国家（独立地区产生）存 `session.dynamic_countries[cid]` 为完整国家 dict，在 `get_game_state` 中单独 overlay（`136-152`），不经过 `merge_country`。
- 没有 ECS、Actor、组件、句柄池；"实体"就是国家 ID 字符串。前端 `frontend/src/types/index.ts:30-55` 手写了一份 `Country` TS 接口（含运行态字段），与后端模型重复维护。

### 4.2 LLM 智能体角色

`ai_service.py` 没有"智能体框架"，所有角色都是同一 `AiConfig` 客户端 + 不同 system prompt 的函数：

| 角色 | 函数（锚点） | 输入上下文 | 输出与约束 |
|---|---|---|---|
| 游戏主持人 "MJ Phos" | `_MJ_PHOS_INSTRUCTIONS`（`ai_service.py:19-24`）；仅用于 socle `beta.assistants.create`（`126-130`） | — | 系统指令：现实、一致、有记忆 |
| 他国外交代表 | `get_country_response`（`291-339`） | nation_brief+dynamic_brief 前缀、政体/意识形态/领导人/特质、与玩家关系分+文字标签、GDP、人口、同盟、personality、近 6 轮对话 | 流式文本 2–3 段，强制 `config.language` |
| 群聊成员 | `get_group_member_response`（`342-397`） | 上述 + 群名/成员列表 + 近 10 条群历史（`[CID]:` 前缀） | 流式文本 1–2 段 |
| 政治顾问 | `get_advisor_response`（`400-443`） | 玩家稳定度、战争、GDP、同盟、最近 4 条内生事件 | 流式文本：多选项+利弊+风险 |
| 行动裁定者 | `process_player_action`（`446-600`） | 玩家 nation context、日期、`list(world_state.items())[:12]` 稳定度、近 6 条外交（simulate 路径） | 单 JSON 块，字段见 §4.3 |
| 世界事件引擎 | `generate_turn_events`（`704-758`） | 日期、玩家 nation context、近 3 条玩家行动、玩家国 id；**`world_state` 参数未使用** | JSON 数组 2–4 条事件 |
| 外交裁判 | `analyze_diplomatic_exchange`（`847-883`） | 双方国名、玩家消息、对方回复 | JSON：`agreement_reached/type/summary/relation_delta/economy_delta/domestic_events` |
| 回合编年史 | `generate_turn_summary`（`794-844`） | 近 5 条行动、近 6 条世界事件、当前稳定度/战争/经济修正 | 流式 3–4 段叙事 |
| 上下文更新器 | `update_dynamic_brief`（`924-957`） | 6 条近期事件标题、当前稳定度/战争/经济修正 | 3–5 条英文 bullet，格式 `[RECENT DEVELOPMENTS — Name]` |

### 4.3 提示词结构

所有角色共用三段拼装：

1. **国家语境前缀** `_build_nation_context(country_data, country_state)`（`ai_service.py:48-64`）：按顺序取 `nation_brief`、`dynamic_brief` 以 `\n\n` 拼接；两者都空才用 `description` 包在 `[CONTEXT — Name]` 中。这是"静态史实 + 动态摘要"两级记忆注入的核心。
2. **结构化档案 bullet**：外交代表模板（`312-326`）列出 `Government/Ideology/Leader/Diplomatic traits/Relations with X: {score}/100 ({label})/GDP/Population/Alliances` 与可选 `personality_block`；`_relation_label` 阈值 ≥70 allied、≥30 friendly、≥-10 neutral、≥-50 hostile、否则 enemy（`960-972`）。顾问模板（`420-434`）列出稳定度、交战对象、GDP、同盟、最近事件。
3. **语言与格式强约束**：`"CRITICAL: You MUST write your response entirely in {config.language}. Do not write in French unless the target language is French."` 反复出现在各角色（`326, 378, 434, 482, 732, 837, 863`）；语言来自请求头 `x-api-language`（`dependencies.py:21,28`），可选 10 种（`SettingsModal.tsx:12-23`，含 `Chinese`）。schema 键与枚举保持英文，叙事字段本地化。

行动裁定提示词（`ai_service.py:478-593`）是"规则说明书"式长 prompt，结构伪代码：

```
system = nation_context_prefix +
  "You are the geopolitical simulation engine and game master of Phos..." +
  "Analyze the player's action and respond ONLY with a single valid JSON block..."
  JSON 模板 {narrative, applicable, relation_changes, stability_delta, economy_delta,
             military_delta, domestic_events[0..2], map_poi|null, stat_deltas(5),
             equipment_changes(7 类), future_events[0..2]}
  通用规则：applicable=false 条件；relation_changes 示例；各字段范围
  装备规则：7 个键的中英对照 + 3 个示例 + "NEVER default all ... to 0"
  domestic_events 规则：8 种 type 的含义；severity 1-3；stability_impact -15..+10
  map_poi 规则：14 种 type + emoji + 名称用英文
  future_events 规则：months_ahead 1..4；stability -20..+15；economy -0.05..+0.05
  [Geopolitical Simulation Context] 当前日期、玩家国 (ID)、政体/意识形态、
  "Other Countries:" 前 12 国稳定度 + 近 6 条外交摘录（各 120 字符）
messages = [system, "user: {player} action: {action}"]
```

事件引擎提示词（`725-751`）：生成 2–4 条本月事件、8 种 type；给出 `reaction` 规则（若近 3 条玩家行动存在，额外 1–2 条受影响国的 `reaction` + 1–2 条独立全球事件）；`stability_impact/economy_impact` 只有在玩家出现在 `affected_countries` 时才填。

### 4.4 输出解析与约束（两层钳制）

- **提取**：`_parse_action_json` 用 `re.search(r'\{.*\}', raw, re.DOTALL)` 贪婪取首 `{` 到末 `}`，`_parse_events_json` 用 `re.search(r'\[.*\]', ...)`（`ai_service.py:625, 764`）；**不使用** `response_format`、JSON Schema、function calling 或自动重试；异常仅 `logger.warning` 后回退（`693-701, 789-791`）。对 action 回退为 `narrative=raw` 且所有 delta 为 0；对 events 回退为空列表——失败是"静默降级"。
- **解析层钳制（`_parse_action_json`，`622-692`）**：

| 字段 | 规则 |
|---|---|
| `narrative` | 非空字符串，否则回退原始文本（`603-606`） |
| `applicable` | 非 bool 则 True（`607-608`） |
| `relation_changes` | 仅保留 `{str: {str: int}}` 数值 delta；不校验国家存在性（`663-668`） |
| `stability_delta` | `int`，clamp `[-30, 30]`（`684`） |
| `economy_delta` / `military_delta` | `float`，clamp `[-0.1, 0.1]`（`685-686`；提示词写 ±0.05，解析放宽到 ±0.1） |
| `domestic_events` | 最多 2 条；`severity∈[1,3]`；`stability_impact∈[-15,10]`（`643-651`） |
| `map_poi` | 仅当 dict 且有 `name`；坐标由 `_poi_coordinates(player_id)` 重新随机，忽略模型给的 coordinates（`632-641`） |
| `stat_deltas` | 5 个固定键，各 `[-10,10]`（`652-656`） |
| `equipment_changes` | 任意字符串键，值转 `int`（`657-662`） |
| `future_events` | 最多 2 条；`months_ahead` 必须为 int，clamp `[1,4]`；`stability_impact∈[-20,15]`；`economy_impact∈[-0.05,0.05]`（`669-679`） |

- **事件解析钳制（`_parse_events_json`，`761-791`）**：type 不在 9 值集合内则 `"general"`；`stability_impact∈[-30,10]`；`economy_impact∈[-0.08,0.05]`；title/description 必须为 str。
- **外交裁判解析（`_parse_diplomatic_effect`，`886-921`）**：`agreement_reached=bool(...)`，`agreement_type=="null"` 转 None，`relation_delta∈[-10,20]`，`economy_delta∈[-0.02,0.03]`，`domestic_events` 最多 1 条。
- **引擎层再钳制（`game_engine.py:212-318`）**：稳定度 `[0,100]`、`military_modifier *= 1 + delta*scale`、内生事件 `severity∈[1,3]`、`stability_impact∈[-15,10]`、战略指数 `[0,120]`、装备下限 0、未来事件 `stability_impact∈[-20,15]`、`economy_impact∈[-0.05,0.05]`、关系 `[-100,100]`（`702-709`）。世界事件在 `apply_simulation_unit`（`349-350`）与 `_fire_pending_consequences`（`763-768`）也做边界处理。
- **缺失的校验**：`relation_changes` 只检查源国 `country_id in session.country_states`，不检查目标国（`game_engine.py:702-709`）；`equipment_changes` 任意键都写入；没有"声称开战但无 war 字段"的一致性校验；没有"同回合动作互相矛盾"的校验。

### 4.5 任务分配与队列

- 玩家行动是 FIFO `pending_actions` 列表（`models/game.py:46-48, 122`），可增删（`routers/game.py:74-89`）。模拟开始时整体取出并清空（`130-131`），按 `i % total_units` 轮转分配到各单元（`140-142`）：例 3 月模拟、5 条行动 → 单元 0 得 #0/#3，单元 1 得 #1/#4，单元 2 得 #2。每个单元的第一条动作随 `apply_simulation_unit` 结算并推进时间，其余动作在同一日期以 `apply_action_result_to_session(..., save=False)` 补结算（`218-226`），最后一次性保存。没有优先级、期限、抢占或失败重试（LLM 异常时构造全零回退 dict 继续，`199-212`）。
- 外交无队列：单国消息一次流式回复后立即调裁判并写效果（`diplomacy.py:167-210`）；群聊抽 2 名成员逐名串行（`64, 87-145`）。
- 没有寻路、视野、小队行为、空间索引；世界地图只是渲染层。

### 4.6 记忆与多后端适配（本地模型 vs API）

- `stream_chat` / `chat` 按 `provider` 分流（`ai_service.py:79-80, 268-286`）：
  - **socle**：`stream_chat` 走 `_stream_responses`（`188-220`）：转 `Responses API` 格式（system 被拼进第一条 user 消息的 `[CONTEXTE]/[MESSAGE]` 块，`148-170`），带 `previous_response_id` 链式记忆（`_memory[memory_key]`，key 为 `advisor:{sid}` 或 `diplomacy:{sid}:{cid}`，`11, 173-185`），流式事件取 `response.output_text.delta`；模型 id 通过 `_resolve_model` 在 socle 上创建/更新 `beta.assistants`（名字 `{session_id}-MJPhos`，`99-133`），缓存于 `_agent_cache`（`17`）。流式失败回退到同步 `responses.create`（`212-220`）。**一次性调用**（行动裁定、事件生成、裁判、brief）用 `chat()` → `_chat_responses_raw`（`234-241, 271-274`）：`store=False`、无 agent、无记忆（注释：Socle Chat Completions 有 `tools` 未定义的服务端 bug，`272-274`）。
  - **非 socle**（ollama/deepseek/textgen/任何 OpenAI 兼容）：`_chat_completions` / `_stream_completions`（`225-231, 244-263`），纯 `chat.completions.create`，流式异常回退同步；**无跨请求记忆**，只能靠每次提示词里手工拼接的历史切片（外交近 6 条、群聊近 10 条）。前端设置面板明确写出这一点："Conversation memory between turns is not available locally (no Responses API)."（`SettingsModal.tsx:222`）。
- 提示词里的历史切片：单国 `diplomatic_history[-6:]`（`ai_service.py:329`），群聊 `[-10:]`（`381`），行动裁定 `recent_diplomacy[-6:]` 各截 120 字符（`467-473`）。
- `refresh_state` 每次模拟结束重拉聚合状态；前端 `AdvisorPanel`/`DiplomacyPanel` 的消息历史仅保存在组件 state，切页即失去显示（可从 `diplomatic_history` 重建外交记录，见 `DiplomacyPanel.tsx:64-87`）。

---

## 5. 宏观系统

### 5.1 经济

- 季度复利 `_simulate_economic_tick`（`game_engine.py:712-742`）：仅当 `session.month in (3, 6, 9, 12)` 且 `state.get("last_gdp_update_turn") != session.turn` 时执行 `gdp *= 1 + (gdp_growth / 4) / 100 * scale`、`gdp_per_capita = int(gdp_per_capita * (1 + quarterly_growth * scale))`，并写 `last_gdp_update_turn = session.turn`。这既保证"每季度一次"，也让反复调用幂等（同 turn 内不会重复增长）。`scale` 在周模式下为 7/30，即每周按 1/4 月计的 7/30 折算。
- 增量冲击 `_apply_economy_delta(session, country_id, delta, scale=1.0)`（`528-558`）：惰性初始化 `gdp/gdp_growth/gdp_per_capita` 后 `gdp = round(gdp*(1+delta*scale),2)`、`gdp_per_capita = int(gdp_per_capita*(1+delta*scale))`、`gdp_growth = round(gdp_growth*(1+delta*scale),2)`。注意增长率也被乘法缩放（+2% 的 delta 把 7.1% 变 7.24%），是粗糙近似。
- `economy_modifier`：条约每月 `*= (1 + economy_bonus/12)`（`561-569`）、独立时母国 `*= (1 - ratio*0.8)`（`1207`）；读取处只有 `declare_region_independent` 计算母国 GDP 基数（`1138`）、`merge_country` 原样回传（`681`）以及前端 Dashboard 展示 `eco.gdp * economy_modifier`（`CountryDashboard.tsx:250`）与回合 diff 的 `final_economy_modifier`（`routers/game.py:273`）。**经济 tick 与 `_apply_economy_delta` 都不读它**，故它对实际 GDP 增长无影响，主要是展示用乘数 `[归纳]`。
- 通胀、失业、债务、财政平衡、部门占比、货币等字段只在场景与 UI 展示，不参与任何规则（`CountryDashboard.tsx:268-302` 只读）。`military.strength`（1–10）参与战争判定，`defense_budget_pct` 不参与（只在场景生成脚本里用于推导装备）。

### 5.2 稳定度、战略指数与装备

- 稳定度 `0–100` 的所有写入点：动作 `stability_delta`（`game_engine.py:225-227`）；内生事件 `stability_impact`（`244-252`）；世界事件若玩家受影响（`359-363`）；延迟后果（`763-766`）；稳定度危机 -10（`796`）；战争损耗 `-1` 或 ≥6 个月 `-2`（`888-896`）；战败 -15（`907`）；失地 -3（`1020, 1047`）；独立/统一对母国 -10（`1208`）。上限 100、下限 0 在写入处统一 clamp。
- 稳定度危机（`774-797`）：玩家稳定度 `< 10` 时 `if random.random() > 0.6: return`——实际 60% 概率触发（不是 40%，因为 `>` 为早退），每次触发再扣 10 并写一条 `DomesticEvent(type="military", severity=3, stability_impact=-10)`。无政变/更换领导人/叛军机制；文档字符串中的 "coup/crisis" 只体现在文本。
- 五项战略指数 `sovereignty/food_autonomy/energy_autonomy/economic_independence/security`：来源为场景 `national_stats`（默认 50，`CountryNationalStats` 字段默认值 `models/country.py:5-10`），运行期由动作 `stat_deltas` 调整，范围 `[0,120]`（`game_engine.py:262-265`）；只在 UI 展示（`CountryDashboard.tsx:218-233`，进度条 max 100 或 120）和提示词模板说明中提及，不参与判定。
- 装备 7 类地球键（`chars_combat/avions_chasse/navires_guerre/sous_marins/helicopteres/artillerie/drones`）存 `country_states[player]["equipment"]`（`game_engine.py:269-283`），允许任意键（题材可自定义，星战/战锤即用 `destroyers_stellaires` 等）；`_get_military_power` 计算 `strength × military_modifier`（`811-822`），装备不参与任何公式——纯叙事收藏品 `[归纳]`。

### 5.3 外交关系与条约

- 关系矩阵 `relations[cid][other] ∈ [-100,100]`（`game_engine.py:702-709` clamp）。
- 外交效果 `apply_diplomatic_effects`（`580-639`）：`relation_delta` 双向写入（`592-597`）；`economy_delta` 只作用于玩家（`599-601`）；`domestic_events[:1]` 写 `DomesticEvent` 并对玩家稳定度叠加（`603-619`）；若 `agreement_reached && agreement_type` 建条约（`621-636`）。
- 条约效果（`561-577`）：`economy_bonus` 仅当条约涉及玩家时乘到 `player.economy_modifier`；`relation_bonus` 双向 `+=`（上限 100）。条约去重：同 type 同国家对则忽略新条约（`495-506`）。
- **枚举错配（真实缺陷）**：裁判提示词要求 `agreement_type` 为 `"trade|military|diplomatic|cultural|humanitarian|null"`（`ai_service.py:868`），引擎却判断 `agreement_type == "commercial"` 给 `economy_bonus=0.005`、判断 `agreement_type in ("diplomatique","militaire")` 给 `relation_bonus=1`（`game_engine.py:624-625`）。按提示词输出的英文 `trade/military/diplomatic` 均不命中，条约创建但奖励恒为 0 `[归纳]`。
- 群聊：目标 id 形如 `group:{alliance_id}` 或 `group:{custom_group_id}`（`diplomacy.py:35-58`）；前端把同盟与自定义组伪造成虚拟 `Country`（`government_type: 'alliance'` 或 `'custom_group'`，`DiplomacyPanel.tsx:288-303, 329-344`），后端从 `scenario.alliances` 或 `session.custom_groups` 取成员（`diplomacy.py:43-58`），`members_to_respond = [m for m in members if m != player]`，`random.sample(..., min(2, n))`（`60-64`）；历史只取 `to_country == group_id` 的消息并加 `[CID]:` 前缀（`67-74`），每名成员回复后追加到 `group_history`（`126-129`）再裁判、`apply_diplomatic_effects`（`132-145`）。
- 自定义组创建校验：成员必须存在于场景或 `dynamic_countries`，且至少 2 人（`routers/game.py:92-108`）；同名组覆盖成员（`game_engine.py:514-520`）。
- 同盟的运行时作用只有战争的集体防御条款（`_trigger_alliance_defense`，`825-868`）；`Country.alliances` 是字符串列表，与 `scenario.alliances` 的 id 对应，但没有任何"加入/退出同盟"玩法。

### 5.4 战争与地区（参数表）

`game_engine.py:800-1263` 实现"渐进战争"模型（commit 主题 "Refonte guerre progressive"）。核心参数：

| 参数/规则 | 值或公式 | 锚点 |
|---|---|---|
| 参战展开 | 由双方 `at_war_with` 对称去重成 `(min,max)` 对 | `943-951` |
| 战争状态 | `rs["wars"]["A|B"] = {"months": 0, "control_loss": {a: 0.0, b: 0.0}}` | `881-885` |
| 战争损耗（每单元） | 稳定度 `-1`（`months < 6`）否则 `-2`；经济 `-0.003 - 0.001 * min(6, months // 3)` | `888-896` |
| 军力 | `strength × military_modifier`（无数据默认 1.0） | `811-822` |
| 本月进攻方 | `attacker = a if random() < a_pow/(a_pow+b_pow) else b` | `965` |
| 进攻成功概率 | `base_chance = min(0.40, 0.12 + 0.10 * ratio)`；`fatigue = 0.9 ** (months // 6)`；`random() > base_chance*fatigue` 则无进展 | `970-974` |
| 反攻优先 | 进攻方被占的己方 ADM1 区中随机夺回一个 | `976-997` |
| ADM1 占领（9 国） | 从 defender 未被占/未独立的区随机取一个；defender 稳定 -3、经济 -2%；触发同盟防御；自由区 ≤1 则战争结束 | `999-1040` |
| 非 ADM1 国 | `control_loss[defender] += uniform(8, 18)`（上限 100）；defender 稳定 -3、经济 -2%；≥100 结束 | `1041-1067` |
| 同盟集体防御 | 同盟中非交战成员对 attacker 关系 -15；若对 defender 关系 ≥60 则自动双向加 `at_war_with` 并生成事件；同盟内互攻不触发 | `825-868` |
| 投降 `_end_war` | 双方移除 `at_war_with`；败者稳定 -15、对胜者关系置 -80；战争对删除；写事件 | `899-926` |
| 手动占领/解放 | `occupy_region` / `liberate_region` 直接改 `rs["occupied"]` | `1077-1107` |
| 独立 `declare_region_independent` | 继承比例 `ratio = 0.15`（人口/GDP/军力）；关系继承 `v-20` 下限 -30、对母国 -40；新国稳定 40、增长 -1.5%、通胀 8%、失业 12%、债务 45%、`government_type="transition"`、`ideology="nationalisme"`、`military.strength=max(1,int(parent_mil*0.15))`；母国 `economy_modifier *= (1 - 0.15*0.8)`、稳定 -10 | `1110-1247` |
| 统一 `reunify_region` | 删除 `dynamic_countries` 与 `country_states` 条目，清 `independent` 标记 | `1250-1263` |

**关键断层**：全仓没有任何代码把 `at_war_with` 写入初始战争；唯一写入点是 `_trigger_alliance_defense`（`852-856`），而它只在 `_progress_war_invasions` 遍历既有战争对时被调用；LLM 行动 schema（`ai_service.py:486-529`）与事件 schema（`735-745`）都没有 war 字段。因此正常游玩下战争系统**不可达**（除非手改会话 JSON 或未来补丁），而 RegionPanel 却显示 "Regions can be automatically captured during simulation."（`RegionPanel.tsx:110`）并提醒 "Active conflicts"（`107-112`）`[推断]`。同理 `sanctions_by`、`active_events` 从未被写入。

### 5.5 事件与叙事系统

- `WorldEvent`（`models/game.py:16-28`）字段：`id`、`title`、`description`、`affected_countries`、`relation_changes: Dict[str, Dict[str, int]]`、`stability_impact`、`economy_impact`、`year/month/day`、`type`（9 类）、`triggered_by_player`。`DomesticEvent`（`51-59`）：`title/description/type(8 类)/severity(1-3)/stability_impact/year/month`。`PendingConsequence`（`85-94`）：`trigger_year/trigger_month/source_action/title/description/event_type/stability_impact/economy_impact`。`MapPOI`（`62-70`）：`name/type(14 类)/country_id/coordinates/icon/year/month`。
- 初始事件：`create_session` 把 `scenario.initial_events` 转成 `WorldEvent` 并放到 `world_events`（`game_engine.py:86-95`），不结算任何效果，只作历史背景。
- 前端 News Feed 只呈现 `recent_events = world_events[-10:]`（`game_engine.py:164`），支持 9 类 type 过滤（`EventsFeed.tsx:14-38`）；Simulation log 渲染当前模拟流：`month_start/week_start`、`world_event`（按 type 给图标）、`action_result`（narrative Markdown + stability/economy/military/stat_deltas/equipment_changes 变化条）、`domestic_event`（按 severity 换边框颜色）、`poi_added`、`error`（`Game.tsx:560-709`）。世界事件条目旁有 "React to: {title} — " 按钮，一键把事件标题填入行动输入框（`Game.tsx:596-602`），形成"看到事件→回应"的交互闭环。
- 回合总结：玩家点击 "AI narrative summary" → `POST /api/advisor/{sid}/summary`（`client.ts:248-262`, `routers/advisor.py:68-105`）→ `generate_turn_summary`（`ai_service.py:794-844`），拼近 5 条行动 + 6 条事件 + 稳定度/战争/经济修正生成 3–4 段报告。
- 读取时的历史裁剪见 §2.5 表；磁盘保留全量。

### 5.6 宏观—微观耦合

只有玩家是"微观主动体"；他国只在 (a) 玩家与其外交时、(b) 月事件生成时被 LLM 触及。而 `generate_turn_events` 的 `world_state` 参数在函数体内未使用（`ai_service.py:704-758`）；`process_player_action` 仅用 `list(world_state.items())[:12]` 的稳定度（`459-462`，按 dict 插入顺序即场景前 12 国）；顾问与总结只看到本国的少量字段。结论：LLM 的"世界视野"非常窄，事件与裁定高度依赖预置 `nation_brief` 与模型自身知识，而非当前关系/战争/经济状态；这是最容易导致"叙事与数值脱节"的地方 `[归纳]`。

---

## 6. 关键数据模型与数据结构

### 6.1 核心数据结构字段表（一）：`Country` 静态档案与 `CountryState` 运行态

| 结构.字段 | 类型 | 默认/范围 | 读方 | 写方 | 布局/说明 |
|---|---|---|---|---|---|
| `Country.id` | `str` | 必需 | 全系统主键 | 场景 JSON / `generate_country_id` | 字典 key，AoS |
| `Country.name/capital/flag/continent` | `str` | "" | 提示词、UI、事件文本 | 场景 | 同上 |
| `Country.population` | `int` | 0 | 提示词、独立继承、UI | 场景 | 无动态人口增长 |
| `Country.government_type/ideology/leader` | `str` | 默认值 | 提示词、UI | 场景/ScenarioEditor | 自由字符串，无枚举 |
| `Country.alliances` | `List[str]` | [] | 提示词、UI、独立国家置空 | 场景 | 与 `Scenario.alliances` id 对应 |
| `Country.economy` | `Optional[CountryEconomy]` | None | 提示词、tick、UI | 场景/运行态 gdp 覆盖 | 见下 |
| `Country.economy.gdp/gdp_per_capita` | `float/int` | 必需 | tick、独立继承、UI | 场景→`country_states` | 运行期惰性复制到 state |
| `Country.economy.gdp_growth` | `float` | 0.0 | 季度复利 | 场景、`_apply_economy_delta` | 单位：年化 % |
| `Country.economy.inflation/unemployment/debt_pct_gdp/budget_balance_pct_gdp` | `float` | 2.0/5.0/50.0/-2.0 | 仅 UI | 场景 | 装饰性 |
| `Country.economy.sectors` | `Dict[str,float]` | {} | 仅 UI | `gen_country_data.py` | 键 `agriculture/industrie/services`（法语） |
| `Country.military.strength` | `int` | 必需 1–10 | 战争 `_get_military_power`、UI | 场景 | 无自动成长 |
| `Country.military.equipment` | `Dict[str,int]` | {} | 仅 UI、独立继承（清空） | 动作 `equipment_changes` | 任意键 |
| `Country.national_stats.*` | 5 个 `float` | 默认 50 | 提示词说明、UI | 场景/动作 `stat_deltas` | 上限 120 |
| `Country.relations` | `Dict[str,int]` | {} | 提示词、UI 着色、战争/同盟防御 | 场景/事件/动作/裁判 | 有向；初始 46% 不对称 |
| `Country.personality_traits/personality/description/nation_brief` | `List[str]/str` | []/"" | 提示词前缀/档案 | 场景/离线脚本 | 默认场景 personality 全空 |
| `Country.initial_stability` | `int` | 50 | `create_session` | 场景/编辑器 | 运行期改 `stability` |
| `state.stability` | `int` | 50，0–100 | 危机判定、提示词、UI、战争 | 见 §5.2 | 裸 dict |
| `state.economy_modifier` | `float` | 1.0 | 展示、独立继承 | 条约/独立 | 不参与 tick |
| `state.military_modifier` | `float` | 1.0 | 战争军力 | 动作 `military_delta` | — |
| `state.relations` | `Dict[str,int]` | 场景复制，-100..100 | 同 Country.relations | 事件/动作/裁判/条约 | 运行期以 state 为准 |
| `state.at_war_with/sanctions_by/active_events` | `List[str]` | [] | 战争/UI/提示词 | 仅 `at_war_with` 由同盟防御写 | 后两者无写入 |
| `state.dynamic_brief` | `str` | "" | `_build_nation_context` | 每 3 回合 LLM 摘要 | 仅玩家 |
| `state.gdp/gdp_growth/gdp_per_capita` | `float/int` | 场景值 | tick、UI | `_apply_economy_delta`/tick | 惰性初始化 |
| `state.last_gdp_update_turn` | `int` | 无 | tick 幂等 | tick | 仅在季度写 |
| `state.national_stats/equipment/sectors` | `dict` | 无 | `merge_country` | 动作/独立 | 覆盖场景值 |

### 6.2 核心数据结构字段表（二）：`GameSession` 聚合根与事件/后果/条约/POI

| 字段 | 类型 | 默认 | 语义与读写 | 容器/布局 |
|---|---|---|---|---|
| `GameSession.id` | `str` (uuid4) | 自动 | 会话主键，目录/文件名 | 内存 `_sessions` 字典 |
| `scenario_id` | `str` | 必需 | 指向场景 JSON | 不内嵌场景，读取时再 `load_scenario`（缓存） |
| `custom_groups` | `List[CustomGroup]` | [] | 自定义群聊组 `{id,name,members}` | 列表 |
| `player_country_id` | `str` | 必需 | 玩家国家 ID | — |
| `year/month/day` | `int` | 场景起始/1 | 日历；`day` 1–30 | — |
| `turn` | `int` | 1 | 回合计数，驱动 brief 频率、快照命名 | — |
| `country_states` | `Dict[str, dict]` | 160 项 | 每国运行态（见 6.1）；含动态国家 | 哈希字典，键 ISO3/3 字母自定义 |
| `dynamic_countries` | `Dict[str, dict]` | {} | 独立地区新建的完整国家数据（扁平的 Country 风格 dict） | 哈希字典 |
| `region_state` | `dict` | `{"occupied":{},"independent":{}}` | 由 `_ensure_region_state` 补 `wars:{}`；稀疏字典 | 嵌套字典，key 为 `adm1_code`；战争 key 为 `"A|B"` 排序拼接 |
| `diplomatic_history` | `List[DiplomaticMessage]` | [] | 单国与群聊消息；群聊 `to_country=group:...`、回复 `from_country=成员` | 追加列表，读时 `[-20:]` |
| `action_history` | `List[ActionResult]` | [] | 旧 `/action` 用；simulate 动作不写入（见 §12） | 列表，读时 `[-10:]` |
| `world_events` | `List[WorldEvent]` | 初始事件 | 全部世界事件，磁盘保留全量 | 列表，读时 `[-10:]` |
| `domestic_events` | `List[DomesticEvent]` | [] | 玩家国内事件 | 列表，读时 `[-20:]` |
| `map_pois` | `List[MapPOI]` | [] | 行动/建造产生的地点（最多 1 个/动作） | 列表，全量返回 |
| `pending_actions` | `List[PendingAction]` | [] | 下轮待处理行动队列，simulate 开始清空 | 列表，FIFO |
| `pending_consequences` | `List[PendingConsequence]` | [] | 延迟后果队列，按 `(year,month)` 触发后删除 | 列表，线性扫描 |
| `treaties` | `List[Treaty]` | [] | 已签条约；同 type+国家对去重 | 列表 |
| `created_at/updated_at` | `datetime` | utcnow | 会话时间戳，用于快照列表/首页排序 | 序列化为 ISO 字符串 |

### 6.3 内存布局与容器选型

- 全部状态可 JSON 序列化：`dict/list` 嵌套，AoS 形式，无 SoA、无固定容量数组、无对象池。160 国 `country_states` 整份快照约 40–61 KB（仓库快照实测 47,657 B 到 60,661 B），单次 `json.dump` 无缩进 < 若干毫秒，适合单机低延迟存档。
- `_sessions: Dict[str, GameSession]` 进程内缓存（`game_engine.py:14`），未命中从磁盘读并回填（`111-117`）；`_cache: Dict[str, Scenario]`（`scenario_loader.py:10`）；`_agent_cache`、`_memory`（`ai_service.py:11,17`）。四者均无过期、无淘汰、无锁。
- `region_state` 采用稀疏字典而非为 294 区建数组：只记录被占/独立的区，战争对用 `"A|B"`（排序后）字符串做 key，避免重复状态与双向同步问题（`game_engine.py:881-885`）。
- 前端 `statHistory` 在内存中保留最近 20 个 `StatSnapshot` 画 sparkline（`Game.tsx:75-94`），不落盘。

### 6.4 关键代码片段（≤30 行）

`merge_country`（`game_engine.py:675-699`，节选）：

```python
def merge_country(country, state: dict) -> dict:
    if not country:
        return {}
    d = country.model_dump() if hasattr(country, "model_dump") else dict(country)
    if state:
        d["stability"] = state.get("stability", 50)
        d["economy_modifier"] = state.get("economy_modifier", 1.0)
        d["military_modifier"] = state.get("military_modifier", 1.0)
        d["relations"] = state.get("relations", d.get("relations", {}))
        d["at_war_with"] = state.get("at_war_with", [])
        d["sanctions_by"] = state.get("sanctions_by", [])
        d["active_events"] = state.get("active_events", [])
        if state.get("national_stats"):
            d["national_stats"] = state["national_stats"]
        if state.get("sectors") and d.get("economy"):
            d["economy"]["sectors"] = state["sectors"]
        if state.get("equipment") and d.get("military"):
            d["military"]["equipment"] = state["equipment"]
        if d.get("economy"):
            d["economy"]["gdp"] = state.get("gdp", d["economy"]["gdp"])
            d["economy"]["gdp_growth"] = state.get("gdp_growth", d["economy"]["gdp_growth"])
            d["economy"]["gdp_per_capita"] = state.get("gdp_per_capita", d["economy"]["gdp_per_capita"])
    return d
```

`_progress_war_invasions` 核心判定（`game_engine.py:961-974`，节选）：

```python
a_pow = max(0.1, _get_military_power(session, a_id))
b_pow = max(0.1, _get_military_power(session, b_id))
attacker, defender = (a_id, b_id) if random.random() < a_pow / (a_pow + b_pow) else (b_id, a_id)
atk_pow = a_pow if attacker == a_id else b_pow
def_pow = b_pow if attacker == a_id else a_pow
ratio = atk_pow / def_pow
base_chance = min(0.40, 0.12 + 0.10 * ratio)
fatigue = 0.9 ** (war["months"] // 6)
if random.random() > base_chance * fatigue:
    continue
```

---

## 7. 架构范式与解耦机制

### 7.1 范式占比

- **OOP** 仅用于 Pydantic 数据模型（`models/*.py`）与 FastAPI 路由类装饰；**过程式函数**构成全部业务逻辑（`game_engine.py` 约 35 个顶层函数、`ai_service.py` 约 25 个）；**前端**为函数组件 + 两个 Zustand store（`gameStore.ts` 管理会话状态，`settingsStore.ts` 持久化 API 配置）。没有 ECS、Actor、事件总线、依赖注入容器、插件注册表、资源管理或场景树 `[归纳]`。
- "事件"是数据记录（`WorldEvent/DomesticEvent`），不是可订阅/派发的总线；系统间通信靠直接函数调用与可变 `GameSession` 对象。

### 7.2 解耦机制

1. **AI 与引擎的边界**：`ai_service` 的函数签名只接收 dict（`merge_country` 后）与 `AiConfig`，返回 `AsyncGenerator[str]` 或结构化 `dict/list`（`ai_service.py:291-957`）；不知道 `GameSession`、不写状态。`game_engine` 不导入 `openai`。这条边界使"换模型/改提示/换语言"与"改规则"互不影响 `[归纳]`。
2. **路由只做编排**：`routers/game.py:111-275` 负责取队列、调 `ai_service`、调 `game_engine`、把结果编码为 SSE；`diplomacy.py` 负责取历史、调角色、调裁判、调 `apply_diplomatic_effects`。规则参数没有暴露到配置，全部写死在引擎中。
3. **配置外置为数据**：场景、地图、地区元数据都是 JSON；`Scenario` 用 `custom_map_id / custom_map_feature_id_property / initial_territories` 三个通用字段让星战、战锤 40K 零代码运行（`models/scenario.py:23-36`，`starwars.json`、`warhammer40k.json` 实测可加载）。
4. **前端聚合读取**：`get_game_state` 一次返回完整可渲染状态（`game_engine.py:154-175`），SSE 只做增量事件；`client.ts` 手写 SSE 行解析而非 `EventSource`，因为需要 POST 体与自定义请求头（`client.ts:130-202`）。
5. **记忆与配置不落服务端**：API Key/BaseURL/Model/Language 存在浏览器 localStorage（key `pax-api-settings`，`settingsStore.ts:27-42`）并随每个请求经 5 个 header 传入（`client.ts:7-26`, `dependencies.py:16-29`）；后端 `.env` 只作缺省。

### 7.3 强耦合点与重复定义

- `Scenario` 数据被多处按"固定字段名"读取：`game_engine.py:1137-1183`（独立国家继承 `economy.gdp/population/military.strength/active_personnel` 等），若自定义场景缺 `economy/military` 则走 `None` 分支的默认值（100 GDP、50M 人口、strength 3），但新国家 dict 的 `national_stats` 少了 `security` 键，与 `CountryNationalStats` 五字段不完全一致（`1184-1189`），靠 Pydantic 默认值补 50。
- 前后端重复维护常量：关系色阶阈值两端各写一套（后端 `_relation_label`：70/30/-10/-50，`ai_service.py:960-972`；前端 `getRelationColor`：60/20/-20/-60，`WorldMap.tsx:321-327`，`RelationBadge` 同 `CountryDashboard.tsx:54-60`）；地图"游戏中"国家集合 `GAME_COUNTRY_IDS`（160 个 ISO3，`WorldMap.tsx:291-319`）与 `NUMERIC_TO_ALPHA3`（约 174 映射，`18-59`）、`CAPITALS`（约 190 个首都坐标，`105-274`）硬编码在 TSX 里，新增国家必须改前端；RegionPanel 的 `SUPPORTED_IDS` 9 国（`RegionPanel.tsx:8`）与后端 `SUPPORTED_COUNTRIES`（`data/regions.py:12`）重复。
- 前端 `types/index.ts` 手写全量接口，与 Pydantic 模型无代码生成/校验；字段漂移（如 `CountryState` 的 `security` 可选性）靠人工维护。
- `game_engine.py` 与 `ai_service.py` 中存在大量内联魔法数（±30、±0.1、±15、0.005、15% 等），改平衡需改代码并重启；无热重载配置。

### 7.4 扩展点评估（要加新玩法该动哪里）

| 想加的东西 | 最小改动路径 | 侵入度 |
|---|---|---|
| 新国家/新题材 | 加 `data/scenarios/<id>.json`（+ 可选地图 JSON 与 `initial_territories`）；前端 `GAME_COUNTRY_IDS` 若不改，非地图国家仍可玩但不显示在地图 | 低 |
| 新 LLM 产出字段（如 `war_declarations`） | 在 `process_player_action` 提示词模板与 `_parse_action_json` 增加键 → 在 `apply_action_result_to_session` 消费它写 `at_war_with` | 低–中 |
| 新规则系统（如贸易/科研） | 在 `GameSession` 加状态字段 → 新函数 → 挂到 `apply_simulation_unit` 阶段序列（`game_engine.py:370-374`） | 中 |
| 新 AI 角色 | 在 `ai_service` 加 prompt 函数 → 在 `routers` 加端点 | 低 |
| 新前端面板/地图图层 | `components/` 新组件 + `Game.tsx` 三栏状态扩展；地图需改 `WorldMap.tsx` | 中 |
| 独立数据驱动规则（不写代码） | 现无此能力；只能通过 `scenario` 初始值与 `nation_brief` 文本间接影响 LLM `[归纳]` | 高 |

---

## 8. 性能优化、并发与 GPU

### 8.1 并发模型与串行瓶颈

- 后端为单进程 asyncio（`backend/Dockerfile:13` 启动 `uvicorn app.main:app`，未指定 workers，默认 1），无后台线程池/任务队列。所有 LLM 调用在 SSE 生成器内 `await` 串行：一个 12 月模拟最多 12 次事件 + 动作数 + 4 次 brief（`routers/game.py:147-249`）；群聊 2 名成员串行"回复+裁判"（`diplomacy.py:87-145`）。对本地 Ollama 这类通常单并发推理的后端反而避免显存争用；对云端 API 则是纯延迟叠加 `[归纳]`。
- 共享可变全局：`_sessions`（`game_engine.py:14`）在 `get_session/queue_action/simulate/restore` 等直接读写；`_agent_cache`、`_memory`（`ai_service.py:11,17`）进程内字典。没有会话级锁或版本号：同一 session 并发两次 `/simulate` 会同时拿到同一 `session` 对象并交错 `await`、各自 `_save_session`，可能丢更新 `[推断]`。前端只是按钮禁用（`Game.tsx:155-156`），后端无防重。
- 流式取消：前端 `AbortController` 仅断开连接；生成器里每次 `await` 后才检查连接，已完成的单元不会回滚（见 §2.4）。

### 8.2 缓存与重复计算

- 场景缓存 `_cache`（`scenario_loader.py:10-28`），地区元数据首次访问加载并常驻（`data/regions.py:8-25`）；`_agent_cache` 缓存 socle agent id（`ai_service.py:17, 112-131`）；`_memory` 存 `previous_response_id`（`11, 175-185`）。`load_scenario` 在 `_apply_economy_delta`、`_simulate_economic_tick`、`_progress_war_invasions` 等每国/每战争循环中反复调用，命中缓存后为字典查找，开销可忽略。
- 无增量/脏标记：`get_game_state` 每次 `merge_country` 全部国家并 `model_dump`；`list_sessions` 启动时逐个读取会话 JSON 并 `load_scenario` 取国名/旗帜（`game_engine.py:642-670`）；首页刷新即 O(会话数 × 文件大小)。规模（单机几十会话）下可接受。

### 8.3 LLM 调用预算（按代码推算）

| 场景 | 调用次数 | 依据 |
|---|---|---|
| 1 个月模拟（无队列动作） | 1（事件）+ 可能 1（若 turn%3==0 brief） | `game.py:149, 231` |
| 1 个月 + k 条行动 | 1 + k + 可能 1 brief | `game.py:184-198` |
| 1 年（12 单元）+ 0 行动 | 12 + 4 brief = 16（月模式） | `game.py:147-249` |
| 1 年用 52 周（周模式）+ 0 行动 | 13 次事件（`unit_i%4==0`，0..48 共 13）+ 17 brief（turn%3）+ 13 brief？实际 brief 也在每 3 单元触发一次 → 约 17 | `game.py:149, 231` |
| 单国外交 1 轮 | 2（回复流式 + 裁判） | `diplomacy.py:173-207` |
| 群聊 1 轮 | 2 × min(2, 成员数-1) = 最多 4 | `diplomacy.py:64, 87-145` |
| 顾问提问 / 简报 / 总结 | 各 1 | `advisor.py:36-46, 53-65, 68-105` |

周模式反直觉地比月模式**更贵**（52 周 = 13 次事件 + 17 次 brief > 12 次月事件 + 4 次 brief），而"3 个月"= 3 单元 = 3 次事件 + 1 次 brief。`dynamic_brief` 的成本在 1 年模拟中占比约 25%，而它只影响后续提示词质量 `[归纳]`。

### 8.4 I/O 与序列化成本

- 每个时间单元结束 `_save_session` 全量 JSON（60 KB 级）原子写：主档 `<sid>.json`（`game_engine.py:37-39, 376`）；`simulate` 结束再写快照（`routers/game.py:271`）。1 年模拟=12 次主档写 + 1 次快照写；`_save_session` 被 `add_diplomatic_message`、`queue_action`、`remove_queued_action`、`apply_diplomatic_effects`、`occupy_region` 等每个小操作触发（`game_engine.py:198, 209, 390, 639, 1094` 等）。
- `merge_country` 每次外交/动作/顾问都对整个国家 `model_dump`；`get_game_state` 对 160 国全量合并并返回约 60 KB 响应体，前端每次模拟结束、每次入队/删队都整包刷新（`Game.tsx:134, 204`）。
- 快照清理每次 `_save_snapshot` 都 `sorted(os.listdir(...))` 后删旧文件（`game_engine.py:50-52`），最多 11 个文件，成本可忽略。

### 8.5 GPU / SIMD / 分块 / LOD

无。没有多线程、SIMD、缓存友好布局、分块、脏标记、对象池、GPU 计算或渲染；渲染由 `react-simple-maps` 在 SVG 中为全部国家/ADM1 多边形生成 `<Geography>` 路径（`WorldMap.tsx:527-600`），约 160 国 + 294 区，桌面端可接受，缩放与鼠标事件直接绑定在每路径上（`546-561`）。

### 8.6 性能陷阱与真实证据

- **`socle` 双层链路**：每次流式调用都要先 `_resolve_model`（首次会 `beta.assistants.list()` 分页拉取全部 agent，`ai_service.py:117-124`），失败流式回退同步会重复请求一次（`212-220`）。
- **事件生成忽略状态但花费 token**：`generate_turn_events` 复制了 nation_brief（约 600+ 字符）进 system 每次调用（`723` 的 `nation_prefix`），12 个月就是 12 次重复长前缀；无缓存/前缀复用。
- **无超时与重试**：`AsyncOpenAI` 默认超时由 SDK 控制，代码未设置 `timeout/max_retries`；本地模型卡死会挂起 SSE 直到连接断开 `[推断]`。
- **请求断开后状态不一致**：见 §2.4、§9.2。

---

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式与原子写

- 主档：`backend/app/data/sessions/<sid>.json`，内容为 `GameSession.model_dump(mode="json")`（`game_engine.py:37-39`）。写入用 `tempfile.NamedTemporaryFile('w', dir=dir_, suffix='.tmp', delete=False, encoding='utf-8')` → `json.dump(data, f, ensure_ascii=False)` → `os.replace(tmp, path)`（`27-34`），避免崩溃写半截。
- 快照：`sessions/<sid>/turn_{turn:05d}.json`，同样原子写；每次保存后 `snaps = sorted(...); for old in snaps[:-MAX_SNAPSHOTS]: os.remove(...)`（`42-52`）；`MAX_SNAPSHOTS = 10`（`12`）。
- 仓库内 `sessions/` 有 3 个演示会话：`445a2da1-...`（default_2016、玩家 CHN、4 份快照 turn 1–4，含 `dynamic_brief`）、`9f56f19b-...`（旧格式：147 国、无 `treaties/pending_consequences/day/custom_groups` 字段）、`ce4d987d-...`（warhammer40k、玩家 TAU、1 份）。旧快照依靠 Pydantic 默认值加载（`models/game.py:109-124`），说明无显式迁移也兼容了字段增加。

### 9.2 快照、恢复与一致性

- 保存时机：`create_session`（`game_engine.py:107`）、`simulate` 结束（`routers/game.py:271`）、旧 `advance_turn`（`game_engine.py:423`，已无调用者）；**不是**每个单元保存。主档则每单元保存（`376`）。
- 恢复：`restore_snapshot(session_id, turn)` 读 `turn_{turn:05d}.json` → `GameSession(**data)` → `_sessions[session_id] = session` → `_save_session(session)`（`433-443`）。前端快照列表显示 `turn/year/month/saved_at`，当前回合的条目标灰不可点（`Game.tsx:266-303`）。`list_snapshots` 直接读每个快照 JSON 的 `turn/year/month/updated_at`（`446-463`）。
- **一致性缺口**：
  1. RNG 状态（Python `random` 全局实例，未 seed）与 LLM 记忆（`ai_service._memory`、socle 服务端 response 链）不在快照内，回滚后不可复现、且对话记忆可能保留"被撤销分支"的内容（`ai_service.py:11, 175-185`）`[推断]`。
  2. 会话键 `_memory` 仅在进程内存；重启后 socle 的记忆丢失，只剩提示词里的历史切片。
  3. 中途停止/断线：主档已推进到中间单元，快照仍在旧回合；从快照恢复会丢弃中间进度，但没有自动提醒 `[推断]`。
  4. 快照文件名 `turn_{turn:05d}` 以回合为键：周模式下同一 turn 只能存一份，`simulate` 仅在结束时写，故不会冲突；但若未来每单元快照则需改用序号。

### 9.3 版本迁移与确定性

- 无 `schema_version` 字段；兼容靠"给新字段加默认值"（如 `day: int = 1`、`treaties: List[Treaty] = []`、`pending_consequences = []`、`templates` 等）。字段语义变更（如某字段从 int 改 float）没有迁移工具。
- 非确定性来源：未播种的 `random` 用于 `_check_stability_crisis`（`776-781`）、`_progress_war_invasions`（`940-1063`）、`_poi_coordinates`（`ai_service.py:70-71`）、群聊抽人（`diplomacy.py:64`）、独立国家颜色（`1151`）；LLM 采样本身非确定。因此同输入重放无法复现，快照是唯一回滚手段，而不是确定性回放。若要迁移到自研，应把 RNG 作为会话状态持久化（每会话独立 `random.Random(seed)`），并把 LLM 摘要/记忆摘要一起快照。

### 9.4 数据驱动：场景、编辑器与自定义世界

- `scenario_loader`：内置目录 `data/scenarios/` 与自定义目录 `data/custom_scenarios/`（启动时可能不存在，`_ensure_custom_dir` 在列表/保存时创建，`scenario_loader.py:7-8, 13-14`）；`list_scenarios` 读取每个 JSON 的 `id/name/description/start_year/countries` 计数并标 `custom`（`33-57`）；`save_custom_scenario` 无 id 时生成 `custom_<8位hex>`，强制 `custom=True`，`model_dump()` 后 `indent=2` 写盘（`60-70`）；`delete_custom_scenario` 只删 `custom_scenarios/`（`73-79`）。
- ScenarioEditor（`ScenarioEditor.tsx`）两种模式：
  - `real-world`：以第一个非 custom 场景（通常 `default_2016`）为底稿载入全部国家为 `CountryDraft`（`cToCountryDraft`，`281-319`），可改领导人、意识形态、颜色、初始稳定度、五项指数、GDP 及增长/通胀/失业/债务/财政、三大部门占比、现役人数、核武器、国防预算、装备键值、`personality_traits/personality`；保存时保留 `rawBase`（原始 JSON）并覆盖这些字段（`466-508`）。
  - `custom`：上传 GeoJSON（自动探测 ID 属性）、建阵营（自定义 id 经 `slugify` 限制为小写字母数字下划线 ≤20 字符，`119-121, 445-456`）、在 map tab 把 feature 指派给阵营；保存时阵营字段映射到 `Country` 结构：`economy.gdp_per_capita = round(gdp*1e9/population)`（对 `population=0` 除零风险，代码有 `population > 0 ?` 保护，`ScenarioEditor.tsx:534`），`military.strength = max(1, round(active_personnel/100000))`（`540`），`alliances: []`、`initial_events: []`、`relations: {}`（`515, 554`）——**同盟与初始事件不会从编辑器写入**，自定义场景默认无同盟关系；`payload` 带 `custom_map_id/custom_map_feature_id_property/initial_territories`（`551-565`），`POST` 或 `PUT`。
- 后端 `POST /api/scenarios/` 直接 `save_custom_scenario(scenario_data)`，`PUT` 仅允许 `existing.custom`（`routers/scenarios.py:25-44`）；`GET /api/scenarios/{id}` 返回 `model_dump()` 全量（含各国档案，前端 Home 只用 id/name/flag/continent）。
- **图/内容扩展只靠 JSON**：没有 Mod 清单、依赖、版本、加载顺序、脚本钩子；`.gitignore` 忽略 `backend/app/data/sessions/*.json` 与 `backend/app/data/custom_scenarios/*.json`（`.gitignore:16-17`），但不忽略 `custom_maps/` 与 `sessions/<sid>/` 子目录。

### 9.5 对外持久化与网络边界

- 会话文件与自定义场景/地图都写在 `backend/app/data/`（Docker Compose 挂载 `./backend/app/data:/app/app/data`，`docker-compose.yml:13-14`），容器重建不丢档。
- `maps.py` 的 `_safe_map_path` 仅校验 UUID 格式；`scenarios` 路由的 `scenario_id` 直接拼路径 `os.path.join(directory, f"{scenario_id}.json")`（`scenario_loader.py:22`）无路径穿越校验——但 `load_scenario` 只在 GET/PUT/DELETE 时用，且无认证，属于本地单人工具可接受风险 `[归纳]`。
- `.gitignore:26` 有一行 `apikeyforclaude`（疑似本地密钥文件名被写进忽略规则），提示仓库作者曾把 API Key 文件保存在仓库根附近；演示会话数据也一并入库（`.gitignore` 只忽略 `sessions/*.json` 不忽略子目录 `sessions/<sid>/turn_*.json`，`backend/app/data/sessions/` 下的快照因此进入 git）。

---

## 10. 表现层与交互/网络

### 10.1 技术栈、构建与部署

- 前端：React 18.3、TypeScript 5.4、Vite 5.3、Tailwind 3.4、Zustand 4.5、`react-simple-maps` 3（基于 d3-geo）、`react-markdown` 9、`axios` 1.7、`lucide-react`（`frontend/package.json:10-24`）。路由在 `App.tsx`（`/`、`/game/:sessionId`、`/scenario-editor`）。
- 开发：`vite.config.ts:12-19` 把 `/api` 代理到 `http://localhost:8000`；生产：`frontend/nginx.conf:6-14` 反代 `http://backend:8000/api/`，显式 `proxy_buffering off; proxy_cache off; proxy_read_timeout 300s;` 支持 SSE 长连接。Docker：后端 `python:3.11-slim` + `uvicorn app.main:app --host 0.0.0.0 --port 8000`（`backend/Dockerfile:1-13`）；前端 builder `node:20-alpine` → `nginx:alpine`（`frontend/Dockerfile:1-10`）；`docker-compose.yml` 暴露 8000、5173→80，`extra_hosts: host.docker.internal:host-gateway` 让容器访问宿主机 Ollama/TextGen（`docker-compose.yml:4-26`）。
- `GET /api/health` 返回 `api_base_url` 与 `model`（`main.py:29-35`），可用于探活但也暴露默认配置。

### 10.2 地图渲染（`WorldMap.tsx`）

- **底图来源**：默认世界的主多边形来自远端 CDN `https://cdn.jsdelivr.net/npm/world-atlas@2/countries-50m.json`（`WorldMap.tsx:14`），`/ne_admin1.json` 来自本地静态文件（`15`）。即离线内网环境下默认世界地图将无法渲染国家层（仅叠加层/标签），README 未说明 `[归纳]`。
- **投影与视口**：`<ComposableMap projection="geoMercator" projectionConfig={{ scale: 130, center: [10, 20] }}>`（`WorldMap.tsx:446-447`），外包 `ZoomableGroup`；初始缩放按玩家是否大国取 1.8/2.5/3.5（`369-375`），缩放按钮范围 0.8–12 倍（`679, 686`），重置回中心 `[10,20]`（`693`）。
- **国家层着色**（`getFillColor`，`379-400`）：`NUMERIC_TO_ALPHA3[numericId]` 映射失败 → `#1e293b`；玩家 → 橙 `#f59e0b`；选中 → 蓝 `#60a5fa`；不在 `GAME_COUNTRY_IDS` → 灰蓝 `#283548`（非游戏国家不可点，`550, 560`）；`viewMode=relations` 用玩家视角 `getRelationColor(relations[alpha3] ?? 0)`（≥60 绿、≥20 浅绿、≥-20 灰、≥-60 橙、否则红，`321-327`）；`stability` 用 `getStabilityColor`（≥70 深蓝、≥40 蓝、否则暗蓝，`329-333`）；`ideology` 用国家 `color`。
- **ADM1 覆盖层**（`569-600`）：第二层 `<Geographies geography={GEO_ADMIN1_URL}>` 按 `properties.adm1_code` 查 `regionState.occupied/independent`；被占区按关系着 `occupied_by` 的色或国家色，独立区用新国家色（默认 `#7c3aed`）（`getAdmin1Fill`，`402-417`）；tooltip 显示 "🚩 region — Occupied by X" 或 "🆓 region → NewName (independent since Y)"（`419-430`）；点击已激活区选中占有国/新国家（`589-595`）。
- **自定义地图**（`465-524`）：`customMapUrl` 存在时只渲染该 GeoJSON；`featureIdProp` 缺省 `id`；有阵营则按视图着色，无阵营 `#1e293b`，不可点。
- **叠加层**：11 个大区文字标签（`REGIONS`，`276-288, 605-623`）、约 190 个首都圆点（`CAPITALS`，`105-274, 626-652`）、POI 圆点 + emoji（`654-671`，半径 `4/zoom` 保持视觉恒定）、tooltip（`702-709`）、关系图例（`712-745`）。
- **性能**：SVG 一次性渲染 ~160 国 + 294 ADM1 路径，hover 仅更新 `tooltip` state 触发整张 `WorldMap` memo 组件内部重渲染？组件用 `memo` 包裹（`360`），但 `tooltip` 是内部 state，每次移动都会重渲染整棵树，属于潜在卡顿点 `[推断]`（`548-557`、`587-588`）。

### 10.3 交互面板与状态

- `Game.tsx` 三栏：左栏 Actions/Diplomacy 切换（`leftTabs` 250-253），右栏 Advisor/Stats/News（`rightTabs` 255-259），中栏地图。Actions 面板：待处理队列列表（可删除）、模拟完成后的回合 diff 卡片（`431-558`：稳定度前后值、经济/军力修正百分比变化、五项指数变化、装备数量逐项 diff、事件/动作/条约计数、`AI narrative summary` 按钮与流式 Markdown 摘要）、模拟日志（`560-709`）、稳定度 < 20 警告（`718-724`）、行动输入框（回车入队，`729-751`）、5 个时长按钮（`753-766`）、运行时 Stop 按钮（`768-775`）。
- 回合 diff 的条约计数实现有缺陷：`(gameState.treaties ?? []).filter(t => t.year > preSimSnapshot.turn || t.year === gameState.year)`（`Game.tsx:442-444`）把 `year` 与 `turn` 比较，属于错位逻辑（仅影响展示数字）`[归纳]`。
- `CountryDashboard`：稳定度条与 sparkline（`202-214`）；战略指数 5 条（`218-233`，`max=100/120`，value>100 绿色高亮 `PercentBar 86-96`）；经济卡片（GDP 显示 `eco.gdp * economy_modifier`，`250`；GDP/capita、通胀、失业、债务、财政平衡阈值着色 `268-294`；部门堆叠条 `SectorsChart 108-149`）；军力（`strength * military_modifier`，`316`；装备清单 `328-354`，未知键兜底显示 `key.replace(/_/g,' ')` `343-351`）；人口、同盟、交战列表、玩家条约（`400-419`）、外交摘录（`422-447`）、描述。
- `DiplomacyPanel`：无目标时显示同盟预设群组（`group:<alliance_id>`）、自定义组、国家搜索列表（对每个国家显示玩家视角关系分与颜色阈值 ≥20 / >-20 / ≤-20，`367-388`）；有目标时显示聊天，流式 chunk 带 `sender_id` 追加/切换气泡（`104-124`），`done` 时刷新状态并在最后一条气泡上挂 `DiplomaticEffectBadge`（`148-158`：协议摘要、Relations ±、Economy ±%）。
- `AdvisorPanel`：空态提供 6 个建议问题与 `Situation briefing` 按钮（`14-21, 146-176`），流式 Markdown 渲染。
- `RegionPanel`：9 大国标签页、区列表、占用/独立/解放/统一操作（`RegionPanel.tsx:8, 38-88, 114-298`），占用需输入占领国 ID（datalist 提示全部国家），独立需输入新国名。
- `EventsFeed`：按 9 类 type 过滤，`triggered_by_player` 事件用蓝色边框区分（`EventsFeed.tsx:40-114`）。
- 设置：`SettingsModal` 4 个预设（Socle / DeepSeek / Ollama / TextGen，`5-10`）、10 种语言（`12-23`）、API Key 显示密码可切换、仅存 localStorage 提示（`154`）、Ollama/TextGen 无需 Key（`isValid` `81-82`）、保存后若 socle 且有关键则非阻塞 `POST /api/ai/sync-agent`（`30-43, 66-76`）。注意 `syncAgent` 没有传 `x-api-provider` 头（`31-39`），后端 `get_ai_config` 默认 `"socle"` 恰好成立。

### 10.4 SSE 协议（手写解析）

- 模拟：服务端每条 `data: {json}\n\n`；事件 `type ∈ {month_start, week_start, world_event, action_result, domestic_event, poi_added, done, error}`（`routers/game.py:254-273`，前端类型 `types/index.ts:129-165`）。前端按 `\n` 切分、`startsWith('data: ')` 后 `JSON.parse(line.slice(6))`（`client.ts:147-161`）；未处理跨 chunk 的行拼接——若一条 SSE 帧被网络拆成两次 `reader.read()`，`JSON.parse` 失败会被 `catch { /* skip */ }` 静默丢弃（`client.ts:158-159`）`[推断]`（取决于代理/分块，nginx 已关 buffering 但仍可能分片）。
- 外交/顾问/总结：`{chunk, sender_id?}`、`{done}`、`{error}`、`done` 附带 `game_effect`（`diplomacy.py:115, 147, 208`）；`readSSEStream`（`client.ts:169-202`）与 `streamDiplomacy`（`204-246`）同样的行解析逻辑。
- 单机单玩家，无多人同步/预测/回滚；"实时"= LLM token 流。

### 10.5 隐私与模型访问

- API Key 只在浏览器 localStorage（`pax-api-settings`，`settingsStore.ts:40`）与每个请求的 `x-api-key` 头中传递；后端不落盘、不记日志（`ai_service` 只在异常日志里截取模型输出 `%.200s`，`ai_service.py:694, 790, 917`）。风险：`x-api-key` 在 HTTP 明文（本地/局域网）下传输；`/api/health` 暴露默认 base_url/model；若按 Docker 暴露到公网，任何能访问 8000 端口的人可用自己的 key 调你的后端并读写 `data/` `[归纳]`。

---

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

1. **"LLM 只出结构化增量，引擎双层钳制结算"** — 为什么：把随机生成与确定状态解耦，LLM 无法直接越界写状态；落地：定义 `ActionOutcome` schema（narrative、applicable、relation_changes、stability_delta、economy_delta、military_delta、stat_deltas、domestic_events、map_poi、future_events），解析层与结算层各钳制一次；来源 `ai_service.py:622-701`, `game_engine.py:212-318`；改进：用 `response_format=json_schema` + 解析失败重试 1 次 + 显式报错而非静默归零；代价：低。
2. **推迟后果队列 `PendingConsequence`** — 为什么：给玩家行动 1–4 个月的因果回响，是"事件链"的最小实现；落地：`{id, trigger_year, trigger_month, source_action, title, description, event_type, stability_impact, economy_impact}`，每单元 `(year,month) >= trigger` 触发转世界事件；来源 `models/game.py:85-94`, `game_engine.py:298-314, 745-771`；扩展：加 `source_event_id`/`caused_by` 形成因果 DAG；代价：低。
3. **场景 + 地图 + 领地绑定的全数据驱动** — 为什么：一套引擎零代码跑 2016 现实、星战、战锤；落地：`Scenario{custom_map_id, custom_map_feature_id_property, initial_territories}`，GeoJSON 上传 + 前端属性探测 + `feature_id→faction_id` 映射；来源 `models/scenario.py:23-36`, `routers/maps.py:24-60`, `ScenarioEditor.tsx:117-145, 551-565`；代价：中（需补邻接图与多边形简化）。
4. **回合快照 + 原子写 + 最近 N 份** — 为什么：LLM 游戏必须有后悔药，且崩溃不坏档；落地：`tempfile` + `os.replace`，每回合 `turn_{:05d}.json`，保留 10 份，恢复即整会话替换；来源 `game_engine.py:27-52, 433-443`；改进：把 RNG seed 与 LLM 记忆摘要纳入快照，每单元/关键节点快照；代价：低。
5. **`nation_brief + dynamic_brief` 分层记忆前缀** — 为什么：既提供世界知识又控制上下文长度；落地：静态 brief（离线撰写）+ 每 3 回合由 LLM 用最近事件生成 3–5 条 `[RECENT DEVELOPMENTS]` 摘要，写入 state 并在后续所有提示词前拼接；来源 `ai_service.py:48-64, 924-957`, `routers/game.py:231-249`；代价：低（摘要为英文时若语言设为中文可改为跟随语言）。
6. **外交"表演/裁判"双模型分离** — 为什么：角色对话追求沉浸与自适应，裁判只输出结构化协议判定与关系/经济小幅增量；落地：`get_country_response` 流式回复后调 `analyze_diplomatic_exchange` → `{agreement_reached, agreement_type, summary, relation_delta[-10,20], economy_delta[-0.02,0.03], domestic_events[≤1]}` → `apply_diplomatic_effects`；来源 `diplomacy.py:167-210`, `ai_service.py:847-921`, `game_engine.py:580-639`；代价：中（每次外交多 1 次调用，可按关键词触发）。

### Should

7. **渐进战争模型（逐月损耗 + 比例概率 + 疲劳 + 逐区占领 + 同盟防御）** — 可直接搬进任何抽象领土的宏观层；落地：战争对状态 `{months, control_loss}`、进攻概率 `min(0.40, 0.12+0.10*ratio)*0.9**(months//6)`、ADM1 逐区或百分比占领、同盟成员关系 -15 且关系 ≥60 自动参战；**必须**补"宣战"入口（LLM 结构化字段或 UI 按钮）并校验；来源 `game_engine.py:825-1067`；代价：中。
8. **小区域独立/统一的动态国家生成** — 为静态场景提供版图演化；落地：继承 15% 人口/GDP/军力、关系 `v-20`、对母国 -40、母国稳定 -10、3 字母 id 生成、`dynamic_countries` overlay；来源 `game_engine.py:1110-1263`, `data/regions.py:43-59`；代价：中（需人口/GDP 守恒与边境/邻接数据）。
9. **OpenAI 兼容多后端 + 每请求配置头** — 本地 Ollama/TextGen 与云端一套 SDK；落地：`AsyncOpenAI(api_key, base_url)`，`provider` 仅区分 socle Responses API/agent/记忆 与 chat completions，流式失败回退同步；本地无 Responses API 时显式使用"滑窗历史 + 摘要记忆"；来源 `ai_service.py:75-88, 148-286`, `client.ts:7-26`；代价：低。
10. **"回复 → 裁判 → 状态效果"统一事件回写与前端效果徽章** — 让玩家立刻看到外交的数值后果；来源 `game_engine.py:580-639`, `DiplomacyPanel.tsx:23-42, 148-158`；代价：低。
11. **周/月双粒度模拟 + `scale` 天数折算** — 为短周期决策提供周推进；必须先修 30 天月历漂移与"部分规则不随 scale 缩放"；来源 `models/game.py:138-152`, `routers/game.py:135,149`；代价：低–中。
12. **回合 diff 卡片 + AI 叙事总结** — 把数值变化"讲出来"；来源 `Game.tsx:431-558`, `ai_service.py:794-844`；代价：低。

### Nice

13. **顾问/事件/日志三类 LLM 调用并发化与超时/重试**（现完全串行，`routers/game.py:147-249`）；代价：中。
14. **群聊多角色按议题相关性选人**（代替 `random.sample` 2 人，`diplomacy.py:64`）；代价：低。
15. **银河/虚构地图极坐标噪声生成器**（`gen_galaxy_maps.py:36-75`），作为自研地图编辑器的"程序化草稿"功能；代价：低。
16. **关系矩阵/摘要/国家档案的一致性校验脚本**（针对 46% 不对称、38 条悬空键、13 国缺 brief），迁移为构建期 lint；代价：低。

### 不该照抄（取舍对照）

- **不该照抄**："所有国家常驻提示词"或"完全不把世界状态放进提示词"这两端。Phos 选了后者（`generate_turn_events` 不用 `world_state`，`ai_service.py:704-758`；行动裁定只看 12 国稳定度，`459-462`），换来低 token 与简单，但事件容易与当前战争/关系/经济脱节；正确做法是按相关性检索（涉及国家、同盟、交战方、最近事件、待触发后果）并设 token 预算 `[归纳]`。
- **不该照抄**：把 12 个月模拟塞进一个同步 SSE 请求且在结束时才快照（`routers/game.py:271`）；应改为任务化（提交任务 → 轮询/订阅），每单元快照，支持真正断点续跑。
- **不该照抄**：用字符串枚举自由文本对接 LLM 与引擎而不做集中常量与双向校验（`ai_service.py:868` vs `game_engine.py:624-625`）；应把枚举定义在单一 schema，解析层做归一化与映射，并有测试。

---

## 12. 避坑、失败教训与未竟之处

### 12.1 真实证据型避坑表（触发条件 → 后果 → 修法）

| # | 证据锚点 | 问题 | 触发条件 | 后果 | 修法 |
|---|---|---|---|---|---|
| 1 | `routers/game.py:54-71`, `models/game.py:37-43` | 旧 `/action` 把 `process_player_action` 返回的 dict 作为 `ActionResult.consequences: str` 传入；`apply_action_result`（`game_engine.py:178-187`）只写关系与事件不结算 | 调用 `POST /api/game/{sid}/action` | Pydantic v2 校验失败（500/422）或即使通过也不生效；`requirements.txt:4` 为 `pydantic>=2.5.0` | 删除旧端点或改为写 `PendingAction` |
| 2 | `ai_service.py:868` vs `game_engine.py:624-625` | 裁判输出 `trade/military/diplomatic/...`，引擎按 `commercial/diplomatique/militaire` 给奖励 | 外交达成协议且 `agreement_reached=true` | 条约创建但 `economy_bonus/relation_bonus` 恒 0 | 统一英文枚举常量并在解析层映射 |
| 3 | `game_engine.py:852-856, 943-951`；`ai_service.py:486-529, 735-745` | `at_war_with` 无任何写入入口（除不可达的同盟防御）；LLM schema 无 war 字段 | 玩家在文本里"宣战" | 只有 `narrative` 与 `relation_changes`，战争系统（`_progress_war_invasions`）永不运行 | 在 action/event schema 加 `declare_war_on/at_war_with`，或在 UI 加按钮 |
| 4 | `ai_service.py:704-758`（`world_state` 未用）, `459-462`（仅前 12 国稳定度） | 事件生成不看世界状态；行动裁定世界视野极窄 | 每次月事件生成/行动裁定 | 事件可能与战争、关系、经济现状矛盾；前 12 国之外完全不可见 | 相关性检索注入（关系/战争/临近事件），并传入所有受影响国摘要 |
| 5 | `ai_service.py:625, 764, 693-701, 789-791` | 贪婪正则截 JSON；失败无重试、静默归零/空列表 | 小模型输出含多余说明、多 JSON 块、方括号或格式错误 | 行动裁定全部 delta 丢失、事件消失，玩家无感知；README 自认 ≤7B 可能非法 JSON（`README.md:75`） | `response_format`/JSON Schema + 截取平衡括号 + 重试 + 失败显式错误 |
| 6 | `game_engine.py:332-340, 763-768, 888-896`；`models/game.py:150-152` | 每月 30 天；周模式下战争损耗、延迟后果、条约关系奖励不乘 `scale` | 选择 "1 week" 或 "1 year" 周模式（前端仅提供 1 week，API 可传任意 weeks） | 日期与自然月漂移；战争/后果影响被放大 | 统一以天为单位用 `datetime`；所有 delta 定义单位并统一乘 `scale` |
| 7 | `game_engine.py:561-569`；`CountryDashboard.tsx:250`；`game_engine.py:730-742` | `economy_modifier` 只在 UI 乘 GDP 展示与独立继承，不进入经济 tick | 签商业条约或地区独立后 | 玩家看到 GDP 变化但世界 GDP 增长不体现；数值只存在于派生显示 | 明确 modifier 语义并纳入 `_simulate_economic_tick` |
| 8 | `ai_service.py:70-71, 632-641`；`COUNTRY_CENTROIDS` 仅 49 国（`27-45`） | POI 坐标随机抖动生成，未知国家基准 (0,0) | 行动创建地铁/大学等 POI | 160 国中约 111 国设施落到大西洋；同一设施位置每次随机 | 模型给经纬度并校验/用城市坐标表 |
| 9 | `ai_service.py:11, 175-185`；`game_engine.py:433-443` | 快照不含 RNG 与 LLM 记忆；快照只在整段模拟结束写（`routers/game.py:271`），主档每单元写（`game_engine.py:376`） | 恢复旧快照或中途 Stop | 回滚后不可复现，外交/顾问记忆残留；主档与快照不同步 | 快照 RNG seed/记忆摘要；每单元或关键节点快照；主档指向最新快照 |
| 10 | `game_engine.py:14`；`ai_service.py:11, 17`；`scenario_loader.py:10`；`backend/Dockerfile:13` | 全局内存字典无锁、单 worker；同 session 并发 simulate 无防重 | 两个标签页同玩一会话、或多 worker 部署 | 状态交错、丢更新；重启丢记忆与缓存 | 会话锁/版本号 + 外部存储；幂等键 |
| 11 | `game_engine.py:774-797` | "coup/crisis" 只是扣分与文本，无政变/换领导人；触发概率 60% | 玩家稳定度 < 10 | 与 UI 提示 "Risk of coup"（`Game.tsx:718-724`）不符 | 实现政变状态机或改文案 |
| 12 | `deploy` 相关：`WorldMap.tsx:14` | 世界底图依赖 jsdelivr CDN 运行时加载 | 离线/内网环境 | 国家层不显示 | 打包 world-atlas JSON 到 `public/` |
| 13 | `ScenarioEditor.tsx:515, 551-565` | 场景编辑器保存时写 `alliances: {}`、`initial_events: []` | 在 real-world 模式编辑并保存、或 custom 建世界 | 自定义场景丢失同盟与初始事件；无法在 UI 维护同盟 | 保留底稿 alliances/initial_events，加同盟编辑 |
| 14 | `data/relations`（实测）：`default_2016.json` | 1544 条有向关系 714 条不对称、38 条悬空目标（`UAE/CHI/ALG/EU/YEM_houthis/KUR` 等） | 外交/同盟防御/地图着色读取 | 对方 AI 看不到关系分；悬空键无效残留 | 构建期对称化 + 校验目标存在 |
| 15 | `README.md:21` vs `default_2016.json`（160 国、147 有 brief）；`backend/.env.example:3` vs `config.py:7` | 文档/示例与代码漂移 | 部署或阅读 | 误导配置 | 将统计与示例生成化、纳入 CI |
| 16 | `.gitignore:26` `apikeyforclaude`；`data/sessions/*/turn_*.json` 入库 | 仓库卫生：疑似密钥文件名痕迹、演示运行数据入 git | 公开仓库 | 信息泄露与仓库噪声 | 清理并强制忽略会话子目录 |

### 12.2 未使用/死代码（真实证据）

- `game_engine.advance_turn`（`393-430`）无调用者（`/end-turn` 已改调 `simulate`，`routers/game.py:283-284` 注释 "Kept for backward compat"）；`apply_simulation_month`（`379-381`）注释 "Backward-compat wrapper" 无调用者；`ai_service._chat_responses`（`173-185`）无调用者；`CountryState` 模型仅定义；`config.settings.sessions_dir`（`config.py:22`）未被 `game_engine.py:11` 使用；`routers/game.py:209` 的异常回退 dict 缺 `security` 键；`_progress_war_invasions` docstring 用 "grignote/lancer" 等法语混入英文注释（`936-937`）。
- `.env.example` 中 `PAX_API_BASE_URL=https://api.socle.ai/v1`（缺失 `/api` 路径，`config.py` 默认 `https://app.socle.ai/api/v1`）。

### 12.3 不要照抄清单（速览）

1. 旧 `/action` 半废弃路径与"dict 传 str"的兼容壳；
2. 提示词与引擎各写一份不共享的枚举/阈值（`agreement_type`、关系标签 70/30/-10/-50 vs 60/20/-20/-60）；
3. `world_state` 入参却不用、只取 `[:12]` 稳定度的"假上下文"；
4. 仅展示不参与规则的字段堆（通胀/失业/债务/部门/装备/`economy_modifier`/战略指数）；
5. 灾难性"同步 12 个月 + 结束才快照"的长请求；
6. 前后端硬编码重复的国家集合/首都/大区（`GAME_COUNTRY_IDS`、`CAPITALS`、`SUPPORTED_IDS`）；
7. 运行时依赖第三方 CDN 的离线不可用设计；
8. 无 schema 版本、无 RNG 快照、无锁的全局会话容器。

---

## 13. 关键源码导读路径

1. `backend/app/services/game_engine.py:321-376` — `apply_simulation_unit`：一单元 9 个阶段的唯一编排点。
2. `backend/app/services/game_engine.py:212-318` — `apply_action_result_to_session`：LLM 动作写入状态的全部字段与钳制。
3. `backend/app/services/game_engine.py:528-577` — `_apply_economy_delta` 与 `_apply_treaty_effects`：乘法经济冲击与条约规则。
4. `backend/app/services/game_engine.py:712-797` — 季度复利 `_simulate_economic_tick`、延迟后果 `_fire_pending_consequences`、稳定度危机。
5. `backend/app/services/game_engine.py:825-1067` — 同盟集体防御 + 渐进战争/占领/投降的完整规则。
6. `backend/app/services/game_engine.py:1110-1263` — `declare_region_independent` / `reunify_region`：动态国家继承与版图演化。
7. `backend/app/services/game_engine.py:27-52, 433-463` — 原子写、快照保留与恢复、快照列表。
8. `backend/app/services/ai_service.py:446-600` — `process_player_action`：行动裁定的"规则说明书"式提示词全文。
9. `backend/app/services/ai_service.py:622-701` — `_parse_action_json`：容错解析、范围钳制与失败回退。
10. `backend/app/services/ai_service.py:704-791` — `generate_turn_events` 与 `_parse_events_json`：月事件生成、解析与未使用的 world_state。
11. `backend/app/services/ai_service.py:847-921` — 外交裁判提示词与 `_parse_diplomatic_effect`（注意枚举错配）。
12. `backend/app/services/ai_service.py:48-64, 924-957` — `_build_nation_context` 与 `update_dynamic_brief`：分层记忆。
13. `backend/app/services/ai_service.py:75-286` — 多后端适配（socle Responses API/agent/`previous_response_id` vs chat completions 流式回退）。
14. `backend/app/routers/game.py:111-275` — `/simulate` SSE 主循环：队列轮转、事件节流、brief 刷新、SSE 事件协议。
15. `backend/app/routers/diplomacy.py:14-212` — 单国/群聊外交的"回复→裁判→结算"流水线。
16. `backend/app/models/game.py:103-152` — `GameSession`、`SimulateRequest` 全字段与时间单位定义。
17. `backend/app/data/regions.py:1-59` — 294 个 ADM1 区注册表与 3 字母国家 ID 生成。
18. `backend/app/routers/maps.py:17-21, 24-60` — GeoJSON 上传校验、UUID 路径守卫与属性探测。
19. `scripts/gen_galaxy_maps.py:36-134` — 极坐标噪声多边形生成（虚构世界地图的轻量做法）。
20. `scripts/gen_country_data.py:107-131` — 由 `strength` + 国防预算推导装备数量的公式。
21. `frontend/src/components/Map/WorldMap.tsx:14-15, 321-333, 379-430, 465-602` — 地图数据源、着色、自定义地图、ADM1 覆盖层。
22. `frontend/src/pages/Game.tsx:122-212, 431-558` — 模拟时长、流式中止、回合 diff 卡片。
23. `frontend/src/components/Diplomacy/DiplomacyPanel.tsx:64-160, 280-388` — SSE 外交渲染、效果徽章、同盟/自定义群组伪国家。
24. `frontend/src/pages/ScenarioEditor.tsx:117-145, 236-271, 459-565` — GeoJSON 属性探测、上传、双模式保存载荷。

---

## 14. 局限与未验证项

- **未运行验证**：按纪律未安装依赖、未启动服务、未调用任何 LLM；所有"会/不会报错"的判断（`/action` 的 Pydantic 校验失败、并发 simulate 丢更新、中止后生成器继续执行、CDN 不可达导致地图空白、Poisson/分块丢 SSE 帧）均为静态代码推断，文中已标 `[推断]`/`[归纳]`。
- **未精读部分**：`ScenarioEditor.tsx`（1,368 行）精读了 100–340、445–565 与关键 grep，其余 JSX 表单重复结构未逐行读；`Game.tsx` 240–300（加载态/快照弹窗）已补读，其余已读；`WorldMap.tsx` 基本全文分段读完；`DiplomacyPanel.tsx` 读 1–60、220–420 与 60–220，420–510 的输入区未逐行；`Home.tsx` 全文读完；`scripts/add_africa_ca.py`（666 行）、`add_caribbean.py`（278 行）、`add_small_states.py`（220 行）只读首尾与结构，未逐国核对数值史实；`inject_nation_briefs.py`（1,047 行）未通读 147 份 brief；`regions_meta.json` 仅抽查与分布统计；`ne_admin1.json` 未解析。它们不影响本报告的架构/规则结论。
- **同类对比（28/30）**：按任务边界禁止访问其他 `repos/<id>`，无法做基于源码的横向对比；仅在范式层面归纳：以"JSON 场景 + 自由文本行动 + LLM JSON 裁定 + 规则钳制"构成的历史模拟器，普遍会遇到四类问题——世界状态未充分进提示词、LLM 与引擎的枚举契约漂移、战争等结构性动作缺少写入入口、快照不包含随机性与记忆状态；四项均在 Phos 中被实见，可作为审阅同类项目的检查表 `[归纳]`。
- **文本来源与语言**：作者为法语母语者（大量法语注释/提示词/事件/字段值），文档为英文，部分枚举与部门键法英混用（`industrie` 与 `trade/military`），阅读时需留意字符串字面量而非变量名语义。
- **关于 commit/维护**：仅 1 条提交，无法判断项目活跃度；README 提到 Warhammer 40k "in preparation" 与 147 国，实际仓库已含战锤场景与地图、160 国（147 有 brief），README 滞后。
- 本报告中文正文约 16,400 字（含代码/路径锚点与表格），置信度：中高（核心后端约 2,300 行与前端核心约 4,000 行已分段通读，规则、提示词、数据结构与关键 UI 行为均有直接行号证据；LLM 实际输出质量与前端交互细节未运行验证）。

---

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
浏览器 → `frontend/src/main.tsx` → `App.tsx` 路由 → `pages/Home.tsx` 选场景/国家 → `gameApi.create`（`client.ts:39-42`）→ `POST /api/game/`（`routers/game.py:12-18`）→ `game_engine.create_session`（`game_engine.py:66-108`，复制 `country_states`、注入初始事件、写主档与首份快照）→ 跳转 `/game/:sessionId` → `Game.tsx:61-65` `loadGame` → `GET /api/game/{sid}` → `get_game_state`（`game_engine.py:120-175`）合并国家并返回 → `WorldMap`/`CountryDashboard`/`EventsFeed` 首帧渲染。第一帧"模拟"（不是 UI 帧）则由 `Game.tsx:155-212` `startSimulation` → `POST /api/game/{sid}/simulate`（`routers/game.py:111-275`）→ 第一个时间单元 `apply_simulation_unit`（`game_engine.py:321-376`）→ SSE `month_start` 回传渲染。中间无后台进程、无 WebSocket。

**(2) 一次 step 的状态变化顺序与系统依赖？**
见 §2.2 表与 `game_engine.py:332-376`：时间推进 → 世界事件（关系 + 玩家稳定度/经济）→ 动作（关系→稳定度/军力→经济→内生事件→战略指数→装备→POI→延迟后果入队）→ 到期后果（稳定度/经济）→ 稳定度危机（<10 且 60%）→ 战争推进（依赖 `at_war_with`，产出 `region_state.occupied/wars`、稳定度/经济、新 `at_war_with`）→ 条约（`economy_modifier`、关系）→ 经济 tick（读取 `gdp_growth`，写 `gdp/gdp_per_capita/last_gdp_update_turn`）。依赖方向：事件/动作/后果/战争写稳定度，危机/战争/条约/经济都读稳定度或 GDP，条约写的关系会被后续单元的世界事件/外交读取；经济 tick 最先受动作经济影响。全流程无并发，顺序即语义。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么数据流程？**
Phos 没有元素/物种/物品/建筑的实体模拟，只有"国家 + 事件 + POI"。新增一个**地图 POI 类型**（建筑）需改：`models/game.py:62-70` 注释枚举、`ai_service.py:573-576`（提示词的 `map_poi` type/icon 列表）、`GAME_COUNTRY_IDS`/`WorldMap.tsx`（若需专属图标）——新类型本身会以自由字符串入库，前端按 emoji 渲染（`WorldMap.tsx:654-671`），无注册表。新增**事件类型**需改 `_parse_events_json` 的 `valid_types`（`ai_service.py:769`）、`ai_service.py:729` 提示词、`EventsFeed.tsx:14-38` 与 `Game.tsx:586-593` 的图标映射、`models/game.py:27` 注释。新增**国家/阵营**只需场景 JSON（+ 可选 GeoJSON 与 `initial_territories`）及前端 `GAME_COUNTRY_IDS`/`CAPITALS`/`NUMERIC_TO_ALPHA3`（`WorldMap.tsx:18-59, 105-274, 291-319`）。新增**动态国家**走 `declare_region_independent`（`game_engine.py:1110-1247`），无需注册。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
本项目没有自主智能体循环。最接近的是"他国外交代表"：感知 = 玩家消息 + `diplomatic_history` 近 6 条 + 自身 `merge_country` 档案（政体/关系分/经济/军事/`nation_brief`/`dynamic_brief`/`personality`）（`diplomacy.py:165-184` → `ai_service.py:291-339`）→ 决策 = LLM 文本生成（system prompt 约束角色、语言、2–3 段）→ 输出 = 流式文本，**不直接改状态** → 后置裁判 `analyze_diplomatic_exchange`（`ai_service.py:847-921`）把它压缩成 `{agreement_reached, relation_delta, economy_delta, domestic_events}` → `apply_diplomatic_effects`（`game_engine.py:580-639`）写关系/经济/事件/条约。玩家侧的"感知→行动"是：`get_game_state` + SSE 日志/新闻 → 玩家写行动入队 → `/simulate` 调 `process_player_action`（`ai_service.py:446-600`）→ `apply_action_result_to_session`（`game_engine.py:212-318`）。没有目标、计划、记忆检索或工具调用。

**(5) 实体如何存储、索引、查找、销毁？**
- 国家：静态 `Scenario.countries: Dict[str, Country]`（`models/scenario.py:33`，按 ISO3/自定义 id 哈希索引）；运行态 `GameSession.country_states: Dict[str, dict]`（`models/game.py:112`）；动态国家 `dynamic_countries: Dict[str, dict]`（`113`）。查找一律 `dict.get(cid)`（如 `get_game_state` 128, 133；`merge_country` 675）。销毁：`reunify_region` 从 `dynamic_countries` 与 `country_states` 删除（`game_engine.py:1259-1260`），并从 `region_state.independent` 移除（`1256`）；没有其他国家销毁路径。
- 事件/POI/条约：列表追加，无索引；按 `[-N:]` 切片或遍历查找（`_apply_treaty_effects` 遍历全部条约，`561-577`；`add_treaty` 线性查重，`500-503`；`_fire_pending_consequences` 线性扫描，`751-771`）。
- 地区：`region_state.occupied/independent` 以 `adm1_code` 为键的字典（`game_engine.py:1087-1092, 1225-1231`），战争以 `"A|B"` 为键（`881-885`）。
- 会话：`_sessions: Dict[str, GameSession]` 进程内缓存 + `sessions/<sid>.json` 磁盘（`game_engine.py:14, 19-20`），`delete_session` 同时删内存、主档与快照目录（`466-477`）。
- 没有 ID 池、对象池、回收站或引用计数；删除操作不做跨引用清理（例如 `reunify_region` 不清理其他国家对已删除新国的 `relations` 键、`treaties` 中以其为一方的条约）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
没有。没有网格、图、邻接表、四叉树或 KD-tree。地图交互在浏览器端由 `react-simple-maps`/SVG 路径完成（命中测试由浏览器做，`WorldMap.tsx:536-561`）；后端空间相关只有 ADM1 元数据的 `lat/lon`（`regions_meta.json`，未用于距离计算）与 `COUNTRY_CENTROIDS`（`ai_service.py:27-45`，用于 POI 随机坐标）。战争不看地理邻接（`_progress_war_invasions` 直接对任何 `at_war_with` 战争对生效，`943-951`），事件 `affected_countries` 也是 LLM 自由给出并原样采用（`596`）。若自研需要"邻接/距离/寻路"，必须从零引入（例如从 GeoJSON 拓扑求邻接、或手写 `neighbors: Dict[str, List[str]]` 并放进场景数据）。

**(7) 世界如何生成、随机性/种子如何管理？**
运行时世界不生成：`default_2016.json`、`starwars.json`、`warhammer40k.json` 为离线数据（离线脚本见 §3.2）；自定义世界由用户上传 GeoJSON 并在编辑器指派阵营（`ScenarioEditor.tsx:236-271, 551-565`）。虚构地图多边形由 `scripts/gen_galaxy_maps.py` 用固定种子 `random.Random(40000)` / `Random(1977)` 生成（`23, 117`），离线可复现。**运行时随机性无种子管理**：`_poi_coordinates`（`ai_service.py:70-71`）、`_check_stability_crisis`（`game_engine.py:776`）、`_progress_war_invasions`（`940, 965, 973, 982, 1011, 1043`）、群聊抽样（`diplomacy.py:64`）、独立国颜色（`game_engine.py:1151`）都直接调用模块级 `random`，不可配置、不随会话保存、不随快照恢复。LLM 采样由服务端控制，同样不可控。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
存档 = `GameSession` 全部字段（`models/game.py:103-126`）：场景 id、自定义组、玩家国、日历/回合、`country_states`（160 国 + 动态国）、`dynamic_countries`、`region_state`（occupied/independent/wars）、外交/行动/世界事件/内生事件/POI/待处理行动/延迟后果/条约、时间戳（`game_engine.py:37-47`）。不含：RNG 状态、`ai_service._memory`（socle 对话链）、`_agent_cache`、前端 `statHistory`/聊天 UI 状态、`scenario` 本体（单独 JSON，按 `scenario_id` 重载，若场景被改/删会影响旧档）、自定义地图文件与 `regions_meta.json`（外部静态文件，按 ID 引用）。一致性靠：原子写（`27-34`）、`os.replace`、每会话一份主档 + 最多 10 份回合快照、`GameSession(**data)` 校验；版本迁移无 `schema_version`，只靠新增字段默认值（旧快照 `9f56.../turn_00001.json` 缺 `treaties/pending_consequences/day` 仍可加载，实测）。不一致来源：§9.2 的 RNG/记忆/中途停止/场景漂移。

**(9) 最大性能瓶颈在哪、作者用什么手段解决？**
最大瓶颈是 **LLM 串行调用延迟与 token 成本**（`routers/game.py:147-269` 逐单元 `await`；每年 16+ 次调用见 §8.3），其次是 **每单元全量 JSON 落盘 + 每请求全量 `merge_country`**（`game_engine.py:376, 60 KB` 级；`120-175`）；前端层面是 **SVG 全量重渲染 + tooltip state 触发整图重算**（`WorldMap.tsx:548-557` 与 `memo` 包裹但内部 state 变化）。作者采用的手段：事件按周节流（`game.py:149`）、`dynamic_brief` 每 3 回合才更新（`231`）、提示词只截少量历史与 12 国摘要（`ai_service.py:414, 459-462, 467`）、场景/地区/agent 内存缓存（`scenario_loader.py:10`，`data/regions.py:8`，`ai_service.py:17`）、`previous_response_id` 复用服务端记忆（`175-185`）、流式输出降低感知延迟（SSE）、原子写保证安全而非性能。**没有**：并行 LLM 调用、超时/重试、增量存档、分页/懒加载、状态 diff。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
- **加一个"宣战"上帝按钮**（改动最小、收益最大）：前端在 `Game.tsx` 行动区/国家面板加按钮 → 新端点或复用 `queue_action` 加结构化字段 → `game_engine` 新函数 `declare_war(session, a, b)` 双向写 `at_war_with`、关系 -60、写 `WorldEvent` → 已有 `_progress_war_invasions`/`_trigger_alliance_defense`/`_end_war` 自动接管（`game_engine.py:929-1067`）。约 2 个文件 + 1 个路由，不动 AI。
- **给某个国家加"上帝事件"**：直接复用 `WorldEvent` + `_apply_relation_changes`，或写新函数在 `apply_simulation_unit` 阶段 2 之前注入。
- **加"天灾/资源/人口"系统**：在 `country_states[cid]` 加标量字段，在 `merge_country` 输出，在 `apply_simulation_unit` 阶段 2/8 之间插新函数；提示词模板在 `ai_service.py` 对应字段说明；前端 Dashboard 加卡片。
- **加新 AI 角色/新交互**：`ai_service.py` 新 prompt 函数 + `routers` 新 SSE 端点 + `client.ts` 新 `streamXxx`（复制 `readSSEStream` 模式）+ 前端面板。
- **加数据驱动 Mod**：当前没有钩子，最小改造是把 `apply_simulation_unit` 的阶段列表与提示词模板外置为可插拔注册表；`region_state`/`dynamic_countries` 的 JSON 结构可直接作为 Mod 数据格式的起点。
- 不建议侵入的点：`get_game_state` 与 `_sessions` 全局缓存（改存储需同步改 5 处读写/删档/快照）。

---

## 16. 阅读覆盖核对

> 全模块覆盖表已置于正文 §1.6。逐文件精读台账见同目录 `READING_LOG.md`，精华卡见 `ESSENCE.md`，详细字段/常量/伪代码/锚点索引见 `APPENDIX.md`，额外文档索引见 `EXTRA_INDEX.md`，决策笔记见 `notes/`（由 `write-notes-like-deepseek` Skill 校验）。

| 汇总项 | 数值 |
|---|---|
| 精读核心文件（全文/近全文） | 30+（后端 18、前端 12、脚本/配置 4） |
| 分段阅读的重要文件 | `ScenarioEditor.tsx`、`WorldMap.tsx`、`DiplomacyPanel.tsx`、`add_africa_ca.py`、`inject_nation_briefs.py` |
| 只做统计/抽查的数据文件 | `default_2016.json`、`regions_meta.json`、`ne_admin1.json`、`custom_maps/*.json`、`sessions/*/turn_*.json` |
| 未精读 | `ScenarioEditor.tsx` 565–1368 的重复表单 JSX、147 份 `nation_brief` 正文、`doc/` 截图、`ne_admin1.json` 几何 |
| 未运行验证 | 全部运行时行为（未安装依赖/未启动服务/未调用 LLM） |
