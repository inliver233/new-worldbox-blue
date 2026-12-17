# 29-phos 深度调研报告：Phos（OpenPaxHistoria）

## 0. 元信息与仓库速览

- 项目 / 仓库：Phos（代码内称 `OpenPaxHistoria`，FastAPI title 见 `backend/app/main.py:7`） / https://github.com/Ant3iros/Phos / 本地路径 `repos/29-phos`
- commit：`f0aaa4b746b38f3ee187171d57934e832340fbcb`，提交时间 `2026-07-05T21:00:48+02:00`，提交信息 "Refonte guerre progressive, cartes galaxie WH40k/Star Wars, petits États"。`git log --oneline` 仅 1 条记录（浅克隆或单提交导出），无法据提交历史判断迭代节奏。
- 许可证：MIT，版权 "Copyright (c) 2026 Ant3iros"（`LICENSE:1-3`）。
- 规模：共 79 个非 `.git` 文件；扩展名分布为 27 个 `.py`、16 个 `.json`、12 个 `.tsx`、6 个 `.ts`、2 个 `.js` 等。代码行约 12.1k：`backend/app` 3,623 行 Python，`scripts/` 2,530 行 Python，`frontend/src` 5,965 行 TS/TSX；另有约 15.6k 行 JSON 数据（场景、地区元数据、两张自定义地图、6 份会话快照）。`backend/app/data` 约 856 KB，`frontend/public/ne_admin1.json` 约 2.3 MB。
- 维护状态：活跃度无法从历史判断；仓库内自带 3 个会话目录的快照文件（`backend/app/data/sessions/*/turn_00001.json` 等），说明作者提交过实际运行产物；未发现 CI、测试目录、CHANGELOG。
- 一句话定位：一个"文本即玩法"的地缘政治叙事模拟器——玩家选一个国家，写自由行动文本、与 AI 扮演的他国/顾问对话，由 OpenAI 兼容的大模型（默认 Socle 托管 qwen3-235b，可切本地 Ollama/text-generation-webui 或 DeepSeek）生成世界事件、行动后果与外交反馈，确定性规则引擎负责数值结算、日历推进、经济复利、条约与战争/地区状态。README 自述"OpenSource game inspired by the game Pax Historia"（`README.md:3`）[自述]。

---

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

项目把"历史/地缘推演"做成单人回合制网页游戏：宏观状态用结构化数值表示（国家属性、稳定度、关系分、GDP、军力、战略指数、装备），"叙事与判断"交给 LLM（事件生成、行动裁定、外交对话、顾问建议、回合总结）[自述 `README.md:5,20-26`]，数值结算则全部显式写在 Python 引擎里。其核心设计取舍是：LLM 只输出"结构化增量/事件/文本"，引擎对所有数值做边界钳制后再写入状态——即"生成式内容 + 确定性约束结算"的混合范式 `[归纳]`。

### 1.2 顶层模块图

```
┌──────────────────────────── frontend (React 18 + Vite + Zustand) ───────────────────────────┐
│ Home.tsx(选场景/国家/读档)  Game.tsx(主界面: 行动队列/模拟日志/地图/面板)                      │
│ ScenarioEditor.tsx(建场景)  WorldMap.tsx(react-simple-maps)  Diplomacy/Advisor/Region Panel   │
│ api/client.ts(axios + 手写 SSE 读取; 把 API 配置放进 5 个请求头)  store/settingsStore.ts      │
└───────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                            │ /api/*  (vite proxy / nginx proxy_buffering off)
┌───────────────────────────────────────────▼─────────────────────────────────────────────────┐
│ backend (Python 3.11 + FastAPI)                                                             │
│ routers/: game.py(会话/动作队列/SSE 模拟/快照) diplomacy.py(单国+群聊 SSE) advisor.py(问答/简报/总结)│
│           scenarios.py  regions.py  maps.py  ai.py(sync-agent)                              │
│ services/: ai_service.py(988 行: 提示词构造/解析/OpenAI 兼容适配/记忆)                       │
│            game_engine.py(1264 行: 状态合并/时间推进/结算/战争/地区/持久化)                   │
│            scenario_loader.py(场景 JSON 目录+内存缓存)                                        │
│ models/: game.py(GameSession/WorldEvent/... ) country.py(Country/CountryState) scenario.py    │
│ data/: scenarios/{default_2016,starwars,warhammer40k}.json  custom_maps/*.json               │
│        regions_meta.json(294 区/9 国)  sessions/<sid>/turn_XXXXX.json(快照, 保留 10 份)       │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
```

目录职责表（以实际文件为准）：

| 目录/文件 | 职责 | 关键锚点 |
|---|---|---|
| `backend/app/routers/game.py` | 建会话、读状态、入队/删队、`/simulate` SSE 主循环、快照 | `game.py:111-275` |
| `backend/app/routers/diplomacy.py` | 与单国/群组（同盟或自定义组）对话；回复后调"裁判"LLM 结算 | `diplomacy.py:14-212` |
| `backend/app/routers/advisor.py` | 顾问问答、固定简报、回合总结（均 SSE） | `advisor.py:12-105` |
| `backend/app/routers/regions.py` | 手动占领/解放/独立/统一行政一级区 | `regions.py:39-70` |
| `backend/app/routers/maps.py` | 自定义 GeoJSON 上传/下载/删除 | `maps.py:24-77` |
| `backend/app/routers/scenarios.py` | 场景 CRUD（自定义场景落 `custom_scenarios/`） | `scenarios.py:12-51` |
| `backend/app/services/ai_service.py` | 全部提示词、LLM 客户端、解析器、socle 记忆 | `ai_service.py:19-987` |
| `backend/app/services/game_engine.py` | 所有数值规则、时间、战争、地区、快照 | `game_engine.py:66-1263` |
| `frontend/src/pages/Game.tsx` | 行动队列、模拟时长选择、流式日志、回合 diff | `Game.tsx:122-212, 431-709` |
| `frontend/src/components/Map/WorldMap.tsx` | 三层地图渲染、三视图、POI、地区着色 | `WorldMap.tsx:15, 379-430, 465-602` |
| `scripts/*.py` | 离线数据注入：补国家、补装备/部门/战略指数、写 nation_brief、生成银河地图 | `gen_country_data.py:1-186`, `gen_galaxy_maps.py:1-134` |

### 1.3 依赖方向与入口

- 入口：`backend/app/main.py:6-26` 创建 FastAPI 并挂载 7 个 router 于 `/api`；`frontend/src/App.tsx` 路由 Home 与 `/game/:sessionId`（以及场景编辑器路由）。
- 依赖方向严格单向：`routers → services (ai_service, game_engine, scenario_loader) → models (Pydantic) → data (JSON)`；`services` 之间只有 `game_engine` 导入 `scenario_loader`，`routers` 负责把两者串起来。`ai_service` 不直接读写会话，纯函数式接收 dict 返回文本/结构化 dict，因此可独立替换 `[归纳]`。
- 配置：`backend/app/config.py:5-27` 用 `pydantic-settings`，`env_prefix="PAX_"`，默认 `api_base_url=https://app.socle.ai/api/v1`、`model="MJ Phos"`（占位，实际由 `_llm_from_config` 回退为 `qwen3-235b-a22b-instruct-2507`，见 `ai_service.py:14,85-88`）。

### 1.4 一次典型运行的数据流

1. `POST /api/game/` → `create_session` 把场景里每个国家的初始 `stability/relations/at_war_with...` 复制为 `country_states`，写入首份快照（`game_engine.py:66-108`）。
2. 玩家在左侧文本框写行动 → `POST /api/game/{sid}/queue` 存 `PendingAction`（`game.py:74-81`），可多次入队。
3. 玩家点 "1 week / 1 month / 3 months / 6 months / 1 year"（`Game.tsx:122-128`）→ 前端 `fetch POST /api/game/{sid}/simulate` 并逐行解析 `data: {...}` SSE（`client.ts:130-167`）。
4. 后端 `simulate` 清空队列、把队列动作按 `i % total_units` 分配到各时间单元（`game.py:140-142`）；每个单元：按需调 LLM 生成世界事件 → 对分配到该单元的动作逐个调 LLM 裁定 → `apply_simulation_unit` 推进日历并依次结算事件/行动/延迟后果/稳定度危机/战争/条约/经济 → 若 `turn % 3 == 0` 调 LLM 刷新玩家 `dynamic_brief` → 通过 SSE 推 `month_start|week_start / world_event / action_result / domestic_event / poi_added`（`game.py:147-269`）。
5. 结束后保存快照并推 `done` 汇总（`game.py:271-273`）；前端 `refreshState()` 重新 `GET /api/game/{sid}` 取合并后的完整状态（`Game.tsx:200-205`）。

---

## 2. 核心模拟循环与时间调度

### 2.1 没有"实时主循环"：时间由玩家触发的离散模拟单元推进

- 引擎没有 `tick/loop`。唯一的游戏时钟是 `GameSession.year/month/day`（`models/game.py:108-111`），由 `POST /api/game/{sid}/simulate` 驱动；`SimulateRequest` 用 `months` 或 `weeks` 描述时长，`is_week_mode = weeks > 0`，`total_units = weeks if week else max(1, months)`，`unit_days = 7 if week else 30`（`models/game.py:138-152`）。
- 每个时间单元的推进在 `apply_simulation_unit`（`game_engine.py:321-376`）：`day = session.day + days; while day > 30: day -= 30; month += 1; if month > 12: year += 1`，并 `turn += 1`（`game_engine.py:332-340`）。即引擎把每月硬编码为 30 天：月模式从 day=1 加 30 天正好回到下月 1 日；周模式从 day=1 起为 8、15、22、29、36→下月 6、13、20、27、34→再下月 4……日号逐月漂移，并非严格的自然周 `[归纳]`。这是简化的代价，迁移时应改成 `datetime`/`calendar` 或 4 周=1 月 的显式约定。
- 缩放因子 `scale = unit_days / 30.0`（`game.py:135`）：周模式下 `stability_delta`、`economy_delta`、`military_delta`、战略指数、`gdp_growth` 季度复利都按天数比例缩小（`game_engine.py:226-234, 254-267, 550, 740`）。但注意部分规则不随 scale 变化：战争损耗 `_apply_war_attrition`、`_fire_pending_consequences` 的 `stability/economy_impact`、`_check_stability_crisis` 均直接作用整月量（`game_engine.py:763-768, 888-896`）；周模式下会出现"每周结算一次整月战争损耗"的放大 `[推断]`。

### 2.2 系统/阶段执行顺序

`apply_simulation_unit` 内部顺序（`game_engine.py:342-376`）：

1. **推进时间**（算上文）。
2. **世界事件**：遍历 `events` 构造 `WorldEvent`（字段钳制：`stability_impact ∈ [-30,10]`、`economy_impact ∈ [-0.08,0.05]`，`game_engine.py:349-350`），追加到 `world_events` 并 `_apply_relation_changes`；只有当玩家在 `affected_countries` 内时才把稳定度/经济影响施加给玩家（`game_engine.py:356-365`）。
3. **行动结算**：`apply_action_result_to_session`（先于后续规则）——写关系变化、玩家稳定度/军力乘数、`economy_delta`、内生事件（`DomesticEvent`，最多 2 条）、战略指数、装备数量、地图 POI（最多 1 个，坐标由后端服务器生成）、未来事件（转成 `PendingConsequence`，最多 2 条，1–4 个月后触发）（`game_engine.py:212-318`）。
4. **延迟后果**：`_fire_pending_consequences` 对到期（`(year, month) >= trigger`）的 `PendingConsequence` 生成 `WorldEvent(triggered_by_player=True)` 并施加稳定度/经济影响，随后移除（`game_engine.py:745-771`）。
5. **稳定度危机**：`_check_stability_crisis`——若玩家稳定度 < 10 且 `random.random() <= 0.6`，追加一条 severity=3、`stability_impact=-10` 的内生事件并再扣 10（`game_engine.py:774-797`）。函数名写"coup/crisis"，但代码没有任何政变/换领导人逻辑，只是扣分与文本事件 `[归纳]`。
6. **战争推进**：`_progress_war_invasions`（`game_engine.py:929-1067`），见 §5.4。
7. **条约效果**：`_apply_treaty_effects`（`game_engine.py:561-577`）。
8. **经济 tick**：`_simulate_economic_tick`（`game_engine.py:712-742`）。
9. 更新 `updated_at` 并整份会话落盘。

顺序上的设计后果：行动的经济影响先于本单元的经济复利生效；先扣稳定度再做危机判定；事件影响只给玩家、关系影响却写给事件中列出的所有国家（`game_engine.py:357`）。另外**世界的其余 159 国没有任何逐月自主演化**（没有 AI 对 AI 的决策、没有独立经济 tick 之外的国内变化），除非 LLM 事件文本与 `relation_changes` 顺带提及——宏观世界本质上是"背景板 + 关系矩阵" `[归纳]`。

### 2.3 分频/节流

- 世界事件在周模式下每 4 个单元才生成一次：`generate_events = not req.is_week_mode or (unit_i % 4 == 0)`（`game.py:149`）；月模式每单元生成（即每月一次 LLM 调用）。
- `dynamic_brief` 每 3 回合更新一次（`game.py:231-249`），摘要内容包括本单元事件标题与内生事件标题，写回 `country_states[player]["dynamic_brief"]`，之后作为 nation context 前缀注入各提示词（`ai_service.py:48-64`）。
- 外交群聊每次最多让 2 个随机成员回复（`diplomacy.py:64`），逐条 `await` 流式输出。

### 2.4 暂停/加速/倍速

- 没有引擎内 temporal speed。所谓"倍速"就是一次请求多个单元（3/6/12 个月），每单元仍串行调 LLM。
- 前端 "Stop" 调用 `AbortController.abort()` 断开 fetch（`Game.tsx:214-220`, `client.ts:137,166`）。由于引擎在 `event_stream` 协程里逐单元 `await` 并 `_save_session`（`game_engine.py:376`），客户端断开后 Starlette 是否继续执行生成器取决于断开时机，已完成的单元不会回滚、未完成的单元可能停在半路；`_save_snapshot` 只在整段模拟结束调用（`game.py:271`），中途"暂停"不会留下中间快照 `[推断]`。
- 没有事件队列/后台任务/预约调度；唯一的"延迟"机制是 `PendingConsequence` 的 `(year, month)` 触发时间（`game_engine.py:745-771`），事件日期用月粒度比较，日粒度不参与。

---

## 3. 世界生成与环境模拟

### 3.1 不适用传统地形/气候模拟

Phos 的世界是**预置数据**而非程序生成：没有噪声地形、板块、侵蚀、水文、气温/气压/化学元胞自动机，也没有网格（grid）或空间索引。地图只是展示层：默认世界用 `frontend/public/ne_admin1.json`（Natural Earth admin-1 2.3 MB）绘制国家多边形并叠加 294 个一级行政区（`backend/app/data/regions_meta.json`，仅覆盖 AUS/BRA/CAN/CHN/IND/IDN/RUS/ZAF/USA 9 国，见 `data/regions.py:1,12`）。

### 3.2 数据生成管线（离线脚本 + JSON）

- 基线场景 `backend/app/data/scenarios/default_2016.json`：160 个国家、6 个同盟（NATO 26、EU 28、SCO 8、BRICS 5、ASEAN 10、GULF 6）、5 条 2016 年 1 月初始事件；每国有 flag、人口、政体、意识形态、领导人、经济（GDP、人均、增长率、通胀、失业、债务、部门占比）、军事（strength 1–10、现役、核武器、国防预算%、7 类装备数量）、35 项左右双边关系分（均值 9.65 条/国）、`personality_traits`、`color`、`initial_stability`、`national_stats`、`nation_brief`。
- 补充脚本：`scripts/add_africa_ca.py`、`add_caribbean.py`、`add_small_states.py` 逐国硬编码添加小国/缺失国；`scripts/gen_country_data.py` 为全部国家注入 `national_stats`（显式表 + 按人均 GDP/军力回退）、部门占比（`sectors_from_gdp_per_cap` 分档，`gen_country_data.py:70-77`）、装备（`EQUIPMENT_EXPLICIT` 显式表，或 `equipment_from_strength` 用 strength 查 `STRENGTH_BASES` 再乘 `sqrt(国防预算/50B)` 缩放，`gen_country_data.py:107-131`）；`scripts/inject_nation_briefs.py` 为 147 国写入 2016 年 1 月视角的 3–6 条要点 `nation_brief`（平均约 627 字符；与 README 的 "147 countries" 对应，而场景现为 160 国，13 国无 brief）。
- 银河地图生成脚本 `scripts/gen_galaxy_maps.py`：在经纬度平面以原点为中心的椭圆（`SX=0.90, SY=0.62`）上生成"扇环 wedge / 圆环 ring / 抖动圆盘 disc / 团块 blob"多边形，外弧用两频率正弦叠加扰动（`a1·sin(3t+p1)+a2·sin(7t+p2)`，`gen_galaxy_maps.py:36-75`），固定种子 `random.Random(40000)` / `Random(1977)`（`gen_galaxy_maps.py:23,117`），输出 14 个战锤 40K 星域多边形（`a40b0000-...json`）与 11 个星战区域多边形（`aa570000-...json`）。场景 `warhammer40k.json`（9 阵营）、`starwars.json`（6 阵营）通过 `initial_territories: {feature_id → faction_id}` 把多边形绑定给阵营（如 `deep_core→EMPIRE`）。
- 即：**世界生成 = 离线数据工程**，运行时只做加载、校验与展示 `[归纳]`。

### 3.3 自定义世界上传

`POST /api/maps/upload`（`routers/maps.py:24-60`）：解析 JSON，要求 `type ∈ {FeatureCollection, Feature}`；读取后做 50 MB 大小检查；`map_id = uuid4()`，`_safe_map_path` 用正则 `[0-9a-f\-]{36}` 防路径穿越（`maps.py:17-21`）；返回 `feature_count` 和首要素 properties 键列表。前端场景编辑器用 `ID_PRIORITY = ['id','ID','code','CODE','key','KEY','ref','REF','name','NAME','label','LABEL']` 自动猜测 territory key（`ScenarioEditor.tsx:117,123-133`），让用户在 map tab 把 feature 指派给阵营，形成 `initial_territories`（`ScenarioEditor.tsx:551-565`）。前端 `WorldMap.tsx:465-524` 对自定义地图按 feature 的 `featureIdProp` 查 `initialTerritories` 得阵营，再用关系/稳定度/阵营色着色。

### 3.4 底层"环境规则"

没有地形/资源流动；能称为"环境"的只有：
- 经济季度复利（§5.1）与玩家行动/事件带来的乘性冲击；
- 稳定度 0–100、五项战略指数（主权、粮食自给、能源自给、经济独立、国内安全，默认 50，上限 120）这类宏观标量（`models/country.py:5-10`, `game_engine.py:262-265`）；
- 战争中的"领土控制百分比"或 ADM1 区域占用状态（§5.4）；
- 地图 POI 仅作展示，坐标= `COUNTRY_CENTROIDS`（内置 49 国质心）加 ±4/±3 度随机抖动，未知国家落在 (0,0)（`ai_service.py:27-45, 67-72`）。

---

## 4. 实体、AI 与任务系统

### 4.1 实体表示

- 静态实体 `Country`（Pydantic，`models/country.py:34-54`）：`id`（ISO3 或自定义）、`name`、`flag`、`capital`、`continent`、`population`、`government_type`、`ideology`、`leader`、`alliances`、`economy`、`military`、`national_stats`、`relations: Dict[cid,int]`、`personality_traits`、`personality`、`description`、`nation_brief`、`color`、`initial_stability`。
- 动态状态 `CountryState`（`models/country.py:57-66`）：`stability`、`economy_modifier`、`military_modifier`、`relations`、`at_war_with`、`sanctions_by`、`active_events`；运行时实际存为裸 dict 并额外动态加入 `dynamic_brief`、`gdp/gdp_growth/gdp_per_capita`、`national_stats`、`equipment`、`sectors`、`last_gdp_update_turn`（`game_engine.py:75-84, 543-548, 730-742`），`CountryState` 模型基本只作文档。
- 场景国家与运行态分离：`game_state` 用 `merge_country(country, state)` 把 scenario 静态对象与 `country_states[cid]` 覆盖合并（`game_engine.py:675-699`）。独立地区新建的国家进入 `dynamic_countries`（完整国家 dict），在 `get_game_state` 中单独 overlay（`game_engine.py:136-152`）。
- 没有 ECS、Actor 或组件系统，全部是"国家属性表 + 全局会话对象"。

### 4.2 LLM 智能体角色

`ai_service.py` 定义了 6 类"角色"，本质上都是同一 `AiConfig` 客户端的不同 system prompt：

| 角色 | 函数 | 输入/上下文 | 输出 |
|---|---|---|---|
| 游戏主持人 "MJ Phos" | `_MJ_PHOS_INSTRUCTIONS`（`ai_service.py:19-24`），仅用于 socle agent 创建 | — | — |
| 他国外交代表 | `get_country_response`（`ai_service.py:291-339`） | nation_brief+dynamic_brief 前缀、政体/意识形态/领导人/特质/关系分、GDP、人口、同盟、personality、近 6 轮对话 | 流式文本（2–3 段） |
| 群聊成员 | `get_group_member_response`（`342-397`） | 上述 + 群名与成员列表 + 近 10 条群历史（带 `[CID]:` 前缀） | 流式文本（1–2 段） |
| 政治顾问 | `get_advisor_response`（`400-443`） | 玩家状态（稳定度、战争、GDP、同盟）+ 最近 4 条内生事件 + 战略指数说明要求 | 流式文本（多选项+风险） |
| 行动裁定者/事件引擎 | `process_player_action`（`446-600`）、`generate_turn_events`（`704-758`） | 玩家 nation context、当前日期、12 国稳定度摘要、近 6 条外交（仅 simulate 路径）、近 3 条玩家行动（事件引擎） | 严格 JSON |
| 裁判/书记/简报员 | `analyze_diplomatic_exchange`（`847-883`）、`generate_turn_summary`（`794-844`）、`update_dynamic_brief`（`924-957`） | 双方国名+玩家消息+对方回复；近 5 条行动与 6 条事件；近 6 条事件标题 | JSON / 流式文本 / 3–5 条 bullet |

### 4.3 提示词结构

所有角色共用三块拼装：
1. **国家语境前缀** `_build_nation_context`：优先 `nation_brief`（英文史实要点），再拼运行期生成的 `dynamic_brief`；两者都空才退回 `description`（`ai_service.py:48-64`）。这是把"静态世界知识"与"动态记忆摘要"注入系统提示的核心机制。
2. **结构化档案 bullet**：政体、意识形态、领导人、特质、与玩家关系分及文字标签 `_relation_label`（≥70 allied/≥30 friendly/≥-10 neutral/≥-50 hostile，否则 enemy，`ai_service.py:960-972`）、GDP、人口、同盟；外交/群聊还会拼 `personality`。
3. **语言强约束**：`"CRITICAL: You MUST write your response entirely in {config.language}..."` 以及 JSON 模板。语言由前端设置头 `x-api-language` 传入（默认 English，可选 10 种含中文），迫使叙事字段本地化而 schema 键保持英文（`ai_service.py:326, 482, 732, 863`）。

行动裁定提示词（`ai_service.py:478-593`）是一份 100+ 行的"规则说明书"，定义：必须输出单一 JSON；`applicable=false` 表示不可行；给出 `narrative / relation_changes / stability_delta / economy_delta / military_delta / domestic_events(0-2) / map_poi(null|1) / stat_deltas(5 项) / equipment_changes(7 类) / future_events(0-2)` 模板与逐字段范围说明；并用两段 "CRITICAL: Do NOT leave ... at 0" 与 "NEVER default all military equipment changes to 0" 对抗 LLM 的保守倾向（`ai_service.py:483, 545, 559`）——这是很实用的提示工程经验。

事件引擎提示词（`ai_service.py:725-751`）：生成 2–4 条月度事件，8 类 type；若给了近 3 条玩家行动，则额外要求 1–2 条 `reaction` 事件 + 1–2 条独立全球事件；`stability_impact/economy_impact` 仅在玩家出现在 `affected_countries` 时填。

### 4.4 输出解析与约束

- 取 JSON：`_parse_action_json` 用 `re.search(r'\{.*\}', raw, re.DOTALL)` 贪婪截取首 `{` 到末 `}` 再 `json.loads`；事件列表用 `re.search(r'\[.*\]', ...)`（`ai_service.py:622-625, 761-764`）。**未使用** `response_format=json_schema`、function calling 或重试；解析失败只打 warning 并回退为空效果/原始文本 narrative（`ai_service.py:693-701, 789-791`）。README 也提醒 ≤7B 本地模型可能产出非法 JSON（`README.md:75`）。
- 逐字段归一化与钳制（解析层）：`_normalize_action_data` 把类型错误归零（`ai_service.py:603-619`）；`_parse_action_json` 钳制 `stability_delta ∈ [-30,30]`、`economy_delta ∈ [-0.1,0.1]`、`military_delta ∈ [-0.1,0.1]`、`stat_deltas ∈ [-10,10]`、domestic `severity ∈ [1,3]`、`stability_impact ∈ [-15,10]`、`future_events` 的 `months_ahead ∈ [1,4]`、`stability_impact ∈ [-20,15]`、`economy_impact ∈ [-0.05,0.05]`；只接受数值型装备增量；`relation_changes` 仅保留数值型 delta（`ai_service.py:643-692`）。`map_poi` 的坐标被后端忽略并重新随机生成（`ai_service.py:632-641`）。
- 引擎侧再钳制一次：`apply_action_result_to_session` 对稳定度 `[0,100]`、内生事件 `severity [1,3]`、`stability_impact [-15,10]`、战略指数 `[0,120]`、装备下限 0、未来事件 `stability_impact [-20,15]`、`economy_impact [-0.05,0.05]` 再裁一次（`game_engine.py:226-314`）；`_apply_relation_changes` 把关系分钳在 `[-100,100]`（`game_engine.py:702-709`）。形成"解析层裁剪 + 结算层钳制"的双保险 `[归纳]`。
- **缺少的校验**：`relation_changes` 的 key 未校验是否属于当前场景/动态国家；`_apply_relation_changes` 只检查 `country_id in session.country_states`，不检查 `other_id`，因此 LLM 可能给不存在的国家写出关系项（`game_engine.py:702-709`）；`equipment_changes` 接受任意字符串 key（`ai_service.py:657-662`），新 key 会写进装备表。也没有"如果稳定度/关系越界则拒绝"之外的一致性检查（如 action 声称开战但引擎 `at_war_with` 不变，见 §5.4）。

### 4.5 任务分配、队列与抢占

- 玩家行动是一个简单 FIFO 列表 `pending_actions`（`models/game.py:46-48, 122`），可增删（`game.py:74-89`）。开始模拟时整体清空并按**轮转**分配到各单元：`actions_by_unit[i % total_units].append(action)`（`game.py:140-142`）——即 3 个月模拟、5 条行动 → 单元 0 得 #0/#3、单元 1 得 #1/#4、单元 2 得 #2；每单元第一条通过 `apply_simulation_unit` 与时间推进一起结算，其余动作在用同一日期 `apply_action_result_to_session` 补结算（`game.py:218-226`）。没有优先级、截止期或抢占；同一单元的动作 LLM 串行处理。
- 外交请求不排队：单国消息一次流式回复后立刻同步调用裁判 LLM 结算（`diplomacy.py:167-210`）；群聊最多抽 2 个成员（`diplomacy.py:64`），每个成员"回复→裁判→写效果"串行（`diplomacy.py:87-145`）。
- 没有寻路、视野、群体/小队 AI、空间索引：所有"行动"是自然语言，所有效果是全局标量 delta。

---

## 5. 宏观系统

### 5.1 经济

- 季度复利：仅当 `month ∈ {3,6,9,12}` 且 `state["last_gdp_update_turn"] != session.turn` 时，`gdp *= 1 + (gdp_growth/4)/100 * scale`，人均同步取整，并记录 `last_gdp_update_turn` 防止同一 turn 重复（`game_engine.py:712-742`）。初始 `gdp/gdp_growth/gdp_per_capita` 从场景惰性写入 `country_states`（`game_engine.py:730-735`）。
- 增量式冲击：`_apply_economy_delta(session, cid, delta, scale)` 同时乘 `gdp`、`gdp_per_capita`、`gdp_growth`：`×(1 + delta*scale)`（`game_engine.py:528-558`）——注意它连"增长率本身"也乘法调整（+2% 的 delta 把 7.1% 的增长率变成 7.24%），是粗糙的"百分比增长"模型。
- 通胀、失业、债务、部门占比、财政平衡等字段只存在于场景数据与 UI 展示，不参与规则 `[归纳]`。
- `economy_modifier`（条约每月 `×(1 + economy_bonus/12)`，`game_engine.py:561-569`）在展示/结算接口（`done` 事件 `final_economy_modifier`）和独立地区继承时使用（`game_engine.py:1138`），但 `_simulate_economic_tick` / `_apply_economy_delta` 并不读取它——**对 GDP 无实际影响** `[归纳]`。

### 5.2 稳定度与战略指数

- 稳定度 `0–100`：来源为动作 `stability_delta`、内生事件 `stability_impact`、事件 `stability_impact`（仅玩家受影响时）、延迟后果、战争损耗、战败 -15、失地 -3、独立运动对母国 -10、稳定度危机 -10；全部在写入处 clamp（`game_engine.py:227, 244-252, 362, 765, 893-894, 907, 1020, 1208`）。
- 五项战略指数 `sovereignty/food_autonomy/energy_autonomy/economic_independence/security` 由 `stat_deltas` 推动，上限 120（`game_engine.py:254-267`）；不直接参与任何判定，仅展示与传递给 LLM 语境（顾问/总结模板未直接列数值）`[归纳]`。
- 装备 7 类（`chars_combat/avions_chasse/navires_guerre/sous_marins/helicopteres/artillerie/drones`）堆叠在 `country_states[player]["equipment"]`（`game_engine.py:269-283`），不参与战力和经济计算（`_get_military_power` 只看 `military.strength × military_modifier`，`game_engine.py:811-822`）——即装备是"叙事收藏品" `[归纳]`。

### 5.3 外交关系与外交机制

- 关系矩阵 `relations[cid][other] ∈ [-100,100]`：动作/事件 `relation_changes` 单向写入所列国家；外交 `apply_diplomatic_effects` 对玩家↔目标**对称**加 `relation_delta`（`game_engine.py:580-597`）；同盟成员关系与条约 bonus 见下。
- 单国对话流程（`diplomacy.py:14-212`）：读双方 `merge_country` 状态 → SSE 流式生成对方回复 → 存 `DiplomaticMessage(from=player,to=target,content=msg,response=full)` → 调 `analyze_diplomatic_exchange` 得 `{agreement_reached, agreement_type, summary, relation_delta, economy_delta, domestic_events}` → 若任一有效则 `apply_diplomatic_effects` → 推 `done` 含 `game_effect` 给前端显示徽章（`DiplomacyPanel.tsx:148-158`）。
- 条约：`agreement_reached && agreement_type` 时建 `Treaty`（`game_engine.py:621-636`），去重规则为同类型同国家对（`game_engine.py:495-506`）。但存在枚举错配：裁判提示词要求 `agreement_type ∈ "trade|military|diplomatic|cultural|humanitarian"`（`ai_service.py:868`），引擎却用 `"commercial"` 判经济奖励、用 `"diplomatique"/"militaire"` 判关系奖励（`game_engine.py:624-625`）——按提示词输出的 `trade/military/diplomatic` 永远拿不到 bonus，只会生成零加成的条约 `[归纳]`。
- 群聊：目标 id 形如 `group:{alliance_id}` 或 `group:{custom_group_id}`（`diplomacy.py:35-58`）；自定义组经 `POST /api/game/{sid}/custom-group` 创建，至少 2 名有效成员（`game.py:92-108`）；成员史过滤 `to_country == group_id`，回复带 sender_id 流式推送（`diplomacy.py:101-129`）。

### 5.4 战争与地区

`game_engine.py:800-1263` 实现了一套相当完整的"渐进战争"模型，注释称 "Refonte guerre progressive"（commit 主题）：

- 战争对由双方 `at_war_with` 对称展开得到（`game_engine.py:943-951`）；每条战争对维护 `{"months", "control_loss": {a: 0.0, b: 0.0}}`（`881-885`）。
- 每月双方 **战争损耗**：`stability -= 1`（≥6 个月后 -2）；`economy_delta = -(0.003 + 0.001 * min(6, months // 3))`（`888-896`）。
- **谁进攻**：按军力加权随机，`attacker = a if random() < a_pow/(a_pow+b_pow)`，其中 `_get_military_power = strength × military_modifier`（`811-822, 961-967`）。
- **进攻是否成功**：`ratio = atk/def`，`base_chance = min(0.40, 0.12 + 0.10*ratio)`，疲劳 `0.9 ** (months // 6)`，`random() > base_chance*fatigue` 则跳过（`969-974`）。
- **反攻优先**：若进攻方有被防守方占领的自有 ADM1 区，随机夺回其一（`976-997`）。
- **占领**：若防守方在 `SUPPORTED_COUNTRIES`（9 国、294 区），从尚未被占/未独立的区域随机取一个标记 `occupied`，防守方 -3 稳定、经济 -2%，检查同盟集体防御；若剩余自由区 ≤1 则结束战争（`999-1040`）。否则（无 ADM1 数据）直接累加 `control_loss += uniform(8,18)` 百分比，达 100% 结束战争（`1041-1067`）。
- **同盟集体防御** `_trigger_alliance_defense`：防守方所在同盟的非交战成员对进攻方关系 -15；若该成员对防守方关系 ≥60 则自动与进攻方互相加入 `at_war_with` 并生成 `Défense collective` 事件（`825-868`）。同盟内互相攻击不触发（`834-836`）。
- ** capitulation** `_end_war`：双方移除 `at_war_with`，败者稳定 -15、对胜者关系置 -80，生成事件（`899-926`）。
- 手动地区接口：`POST /regions/{sid}/occupy`、`DELETE .../occupy/{code}`、`POST .../independence`、`DELETE .../independence/{code}`（`regions.py:39-70`），文档字符串写明 "MJ manually occupies a region"（`game_engine.py:1078`），由前端 RegionPanel 手动触发（`RegionPanel.tsx:44-85`）。
- **独立** `declare_region_independent`（`game_engine.py:1110-1247`）：为新国家生成 3 字母 id（`data/regions.py:43-59`），继承母国约 15% 的人口/GDP/军力，继承关系分 -20（下限 -30）且对母国 -40，初始稳定 40、增长率 -1.5%、通胀 8%、`government_type="transition"`、`ideology="nationalisme"`，母国经济修正 ×(1-15%×0.8)、稳定 -10，写入 `dynamic_countries` 与 `region_state.independent[adm1]`；`reunify_region` 删除动态国家并清除独立标记（`1250-1263`）。

**关键断层**：整个仓库中没有任何代码把 `at_war_with` 写入初始战争（唯一写入点是 `_trigger_alliance_defense`，`game_engine.py:852-856`），而该函数只在 `_progress_war_invasions` 处理已经存在的战争对时被调用；LLM 行动 schema 与事件 schema 也没有 `war`/`at_war_with` 字段（`ai_service.py:486-529, 735-745`）。因此正常游玩路径下战争系统**不可达**（除非直接改会话 JSON 或未来补丁）`[推断]`。同理 `sanctions_by`、`active_events` 从未被写入（仅初始化/合并/读取）。这套代码高度暗示作者刚完成一轮战争规则重构但尚未接上"宣战入口"（提交信息 "Refonte guerre progressive"）。

### 5.5 事件与叙事系统

- `WorldEvent`（`models/game.py:16-28`）：标题、描述、`affected_countries`、`relation_changes`、`stability_impact`、`economy_impact`、年月日、`type`（diplomatic/economic/military/humanitarian/political/natural/reaction/consequence/general）、`triggered_by_player`。
- `DomesticEvent`（`51-59`）：玩家国内事件，`type` 8 类、`severity 1–3`、`stability_impact`。
- `PendingConsequence`（`85-94`）：承诺的"未来后果"，以 `(trigger_year, trigger_month)` 排队，`source_action` 记录来源，触发时转为玩家受影响的 WorldEvent 并施加数值。
- 前端 News Feed 只显示 `recent_events = world_events[-10:]`（`game_engine.py:164`），Simulation log 实时显示本轮流式事件；`GET /api/game/{sid}` 返回 `domestic_events[-20:]`、`diplomatic_history[-20:]`、`action_history[-10:]`（`165-168`）。
- 回合叙事：`generate_turn_summary`（`advisor.py:68-105`, `ai_service.py:794-844`）由玩家按键触发，拼近 5 条行动 + 6 条世界事件 + 当前稳定度/战争/经济修正，写 3–4 段"外交报告体"总结。

### 5.6 宏观—微观耦合

只有"玩家"是微观主动体；他国仅在两类时刻被 LLM 触及：(a) 玩家与其外交对话（按需）；(b) 月事件生成（`generate_turn_events`）。而 `generate_turn_events` 的 `world_state` 参数在函数体内**完全未使用**——提示词只含日期、语言、玩家 nation context、近 3 条玩家行动与玩家国 id（`ai_service.py:704-758`）；`process_player_action` 的 `world_state` 也仅截取 `list(world_state.items())[:12]` 的稳定度（`ai_service.py:459-462`），按 dict 插入顺序通常就是场景前 12 国。因此 LLM 的"世界视野"非常窄：事件与裁定很大程度上依赖预置 `nation_brief` 与模型自身世界知识，而非当前状态 `[归纳]`。这是可改进的最大杠杆（见 §11、§12）。

---

## 6. 关键数据模型与数据结构

### 6.1 核心结构

| 结构 | 位置 | 关键字段 |
|---|---|---|
| `Country` | `models/country.py:34-54` | id, name, flag, capital, continent, population, government_type, ideology, leader, alliances, economy(`CountryEconomy`), military(`CountryMilitary`), national_stats(`CountryNationalStats`), relations, personality_traits, personality, description, nation_brief, color, initial_stability |
| `CountryState` | `models/country.py:57-66` | stability, economy_modifier, military_modifier, relations, at_war_with, sanctions_by, active_events（实际以 dict 存储，额外挂 dynamic_brief/gdp*/national_stats/equipment/sectors/last_gdp_update_turn） |
| `Scenario` | `models/scenario.py:23-36` | id, name, description, start_year/start_month, map_style, custom_map_id, custom_map_feature_id_property, initial_territories, countries, alliances, initial_events, custom |
| `GameSession` | `models/game.py:103-126` | id, scenario_id, custom_groups, player_country_id, year/month/day, turn, country_states, dynamic_countries, region_state, diplomatic_history, action_history, world_events, domestic_events, map_pois, pending_actions, pending_consequences, treaties |
| `WorldEvent` | `models/game.py:16-28` | 见 §5.5 |
| `ActionResult` | `models/game.py:37-43` | action, consequences(str), world_events, relation_changes, year, month（旧路径残留） |
| `Treaty` | `models/game.py:73-82` | type, country_a/b, summary, year/month, economy_bonus, relation_bonus |
| `MapPOI` | `models/game.py:62-70` | name, type(14 种), country_id, coordinates, icon, year/month |
| `region_state` | `models/game.py:114-116` + `game_engine.py:802-808` | `occupied{adm1:{occupied_by,country_id,region_name}}`, `independent{adm1:{country_id,parent_id,region_name,since_year}}`, `wars{ "A|B": {months, control_loss} }` |

### 6.2 精炼代码片段

会话初始化（`game_engine.py:73-84`）：

```python
country_states: Dict[str, dict] = {}
for cid, country in scenario.countries.items():
    country_states[cid] = {
        "stability": getattr(country, "initial_stability", 50),
        "economy_modifier": 1.0,
        "military_modifier": 1.0,
        "relations": dict(country.relations),
        "at_war_with": [], "sanctions_by": [], "active_events": [],
        "dynamic_brief": "",
    }
```

时间推进与行动结算（`game_engine.py:332-340`）：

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

### 6.3 内存布局与容器选择

- 全量 JSON 兼容的 `dict/list`，AoS 形式，无 SoA、无句柄池、无固定容量数组。`country_states` 按 `Dict[str, dict]` 存 160 国，每国 `relations` 平均 ~10 个键（默认场景），整会话序列化约 50–100 KB（仓库内快照 `turn_00004.json` 为 60 KB），读写成本低，适合单机。
- 会话缓存 `_sessions: Dict[str, GameSession]` 为进程内全局字典（`game_engine.py:14`），场景缓存 `_cache: Dict[str, Scenario]`（`scenario_loader.py:10`）；无过期与锁。
- `region_state` 是"稀疏字典 + 派生"设计：只有被占/独立的区才有条目，战争对用排序后 `"A|B"` 字符串作键（`game_engine.py:881-885`），简单可靠。

---

## 7. 架构范式与解耦机制

- **范式占比**：OOP 仅用于 Pydantic 数据模型；业务逻辑是过程式函数（`game_engine.py` 30+ 顶层函数）+ 无状态 AI 服务函数；前端是函数组件 + Zustand 全局 store（`gameStore.ts`, `settingsStore.ts`）。没有 ECS、没有事件总线、没有插件系统 `[归纳]`。
- **解耦手段**：
  1. `ai_service` 只接收纯 dict（`merge_country` 后的国家数据）与 `AiConfig`，不依赖 `GameSession`；提示词与规则解析集中在单文件，便于替换模型或改写提示 `[归纳]`。
  2. `game_engine` 的规则函数都以 `GameSession` 为唯一可变状态，结算函数（`_apply_relation_changes`、`_apply_economy_delta`、`_apply_treaty_effects`、`_progress_war_invasions`、`_simulate_economic_tick`）彼此通过会话对象组合，时间推进编排集中在 `apply_simulation_unit`。
  3. 前端与后端只通过 `GameState` 一个聚合响应 + SSE 事件流交互；`client.ts` 手写读取 `data: ` 行（未用 EventSource，因需 POST 与自定义头）。
  4. 配置外置：场景、地图、地区元数据均为 JSON；`Scenario` 用 `custom_map_id / feature_id_property / initial_territories` 三个通用字段支持任意题材（星战/战锤 40K 无需改代码即可跑）。
- **"系统爆炸"如何避免**：规则总量不大（1264 行引擎），主要靠固定阶段顺序而非系统注册表；扩展新规则需要直接改 `apply_simulation_unit`。对自研项目，当规则超过数十条时这里会变成大函数堆叠，应拆成显式 system 列表（见 §11）。
- **数据驱动 vs 硬编码**：场景数据充分驱动（国家、事件、同盟、地图）；但运行规则的参数（钳制范围、战争概率、条约 bonus、独立继承比例）大量硬编码在 `game_engine.py` 与 `ai_service.py`，调参需改代码 `[归纳]`。

---

## 8. 性能优化、并发与 GPU

- **并发**：没有任何线程池/多进程/任务队列。所有 LLM 调用 `await` 串行：一个 12 个月模拟最多产生 12 次事件 + N×动作 + 4 次 brief，全在同一 SSE 生成器里顺序执行（`game.py:147-249`）；群聊 2 个成员的回复也串行（`diplomacy.py:87-145`）。对本地 Ollama 这类单并发推理后端反而合适（不会打爆显存），但对云端 API 是明显的延迟瓶颈 `[归纳]`。
- **缓存**：场景与地区元数据内存缓存（`scenario_loader.py:10-19`, `data/regions.py:8-25`）；`_agent_cache` 缓存 socle agent id（`ai_service.py:17,112-131`）；`_memory` 缓存 Responses API `response.id`（`ai_service.py:11,175-185`）。`load_scenario` 在 `_apply_economy_delta` / `_simulate_economic_tick` 每国循环里被反复调用，但命中内存缓存，开销可忽略。
- **持久化 I/O**：每个时间单元结尾 `_save_session` 全量 JSON 原子写（词法上 `ascii=False` 无缩进，60–100 KB），月模式 12 单元=12 次写；快照仅保存最近 10 份（`MAX_SNAPSHOTS = 10`，`game_engine.py:12,42-52`）。无 WAL/增量。
- **性能陷阱**：
  - `get_game_state` 每次都 `merge_country` 全部 160 国并 `model_dump`，并且 `get_game_state`/`_apply_economy_delta`/`_progress_war_invasions` 内部 `load_scenario`（有缓存，可接受）；响应体约 60 KB/次，前端每次模拟结束整包刷新。
  - 全局 `_sessions` 无锁、进程内；生产若启多 worker（Docker CMD 单 worker 未指定 `--workers`，`backend/Dockerfile:13`，默认 1）尚可；一旦多 worker 会出现同会话状态分裂/覆盖 `[归纳]`。
  - 同一 session 可并发发起两个 `/simulate`（前端只是按钮禁点，后端无锁），两个协程会交错读写同一个 `GameSession` 并各自落盘，存在丢更新风险 `[推断]`。
- **GPU/SIMD/分块/LOD**：无。全部性能问题被"单玩家 + 小状态"规模掩盖。

---

## 9. 存档、序列化、数据驱动与 Mod

- **存档格式**：每个会话一份 `<sid>.json`（`_sessions` 内存 + 磁盘镜像），另有 `<sid>/turn_{turn:05d}.json` 回合快照（`game_engine.py:19-52`）。写入用 `tempfile.NamedTemporaryFile(dir=..., delete=False)` + `json.dump(ensure_ascii=False)` + `os.replace` 原子替换（`27-34`），避免崩溃写坏文件。
- **快照**：仅 `create_session` 与 `simulate` 结束、旧 `advance_turn` 保存（`game_engine.py:107,423`, `game.py:271`）；保留最近 10 份（按文件名排序删旧）。恢复 `restore_snapshot(session_id, turn)` 读取 JSON、`GameSession(**data)`、覆盖 `_sessions[session_id]` 并写回主文件（`433-443`）；前端列出快照并点击恢复（`Game.tsx:96-114`）。
- **恢复一致性局限**：
  1. 只恢复 `GameSession` 数据，不恢复 Python `random` 状态、不恢复 `ai_service._memory`（socle 的 Responses API 链式记忆）/不恢复 `dc_brief` 之外的模型上下文；恢复后 LLM 可能沿用"被撤销未来"的对话记忆 `[推断]`。
  2. 快照以"回合结束"为粒度，无法回退到本轮中途；周模式下若中途断线，快照仍是旧 turn，但主会话文件已被每单元写入（`game_engine.py:376`），形成"主档前进、快照落后"。
  3. 快照分页/列表依赖 `data["updated_at"]` 等键；旧版本快照（仓库内 `sessions/9f56.../turn_00001.json`）缺少 `treaties`、`pending_consequences`、`day` 字段，靠 Pydantic 字段默认值加载（`models/game.py:109-124`）——隐式迁移，无 `schema_version`。
- **确定性**：并不确定。`_check_stability_crisis`、`_progress_war_invasions`、`declare_region_independent`、`_poi_coordinates`、群聊 `random.sample` 使用未播种的 `random`（`game_engine.py:776-781, 940-973, 1151`; `diplomacy.py:64`; `ai_service.py:70-71`）；LLM 采样本身也非确定。因此同输入重放无法精确复现；快照是唯一的"可回滚点"。
- **数据驱动与 Mod**：场景目录 `data/scenarios/`（内置）+ `data/custom_scenarios/`（用户，`scenario_loader.py:7-8,60-70`）；自定义地图 `data/custom_maps/`；场景编辑器支持双模式：`real-world`（读默认场景做草稿、编辑领导人/意识形态/颜色/初始稳定度/战略指数/经济与军力数值）与 `custom`（上传 GeoJSON、建阵营、设置 `initial_territories`）（`ScenarioEditor.tsx:149-193, 459-565`）。`POST/PUT /api/scenarios/` 直接 `Scenario(**scenario_data)` 校验后写文件（`routers/scenarios.py:25-44`, `scenario_loader.py:60-70`）。没有 Lua/JS 脚本规则、没有插件钩子、没有 Mod 清单/加载器；所有扩展都是"新增数据文件"。

---

## 10. 表现层与交互/网络

- 技术栈：React 18 + TypeScript + Vite 5 + Tailwind + Zustand（persist 设置）/ `react-simple-maps` 3（d3-geo）+ `react-markdown`（`frontend/package.json:10-24`）。前后端分离，开发经 Vite proxy `/api→localhost:8000`（`vite.config.ts:12-19`），生产由 nginx 反代并把 `proxy_buffering off`、`proxy_read_timeout 300s` 以支持 SSE（`frontend/nginx.conf:6-14`）。Docker Compose 暴露后端 8000、前端 5173→80（`docker-compose.yml:4-26`），挂载 `backend/app/data` 持久化。
- 地图渲染（`WorldMap.tsx`）：
  - 默认世界：`geoMercator`（center `[10,20]`、scale 130）+ `ZoomableGroup`，底下 `ne_admin1.json` 的国家多边形按 `NUMERIC_TO_ALPHA3` 映射到游戏国家（`15-18, 446-452, 526-566`）；第二层 admin-1 覆盖层按 `adm1_code` 给被占/独立区着色并显示 tooltip（`568-602`）。
  - 三种视图 `relations / stability / ideology`：关系用玩家视角 `playerCountry.relations[alpha3]` 映射色阶（`getRelationColor`，`321-327, 395-399`）；稳定度三档蓝（`329-334`）；意识形态用国家 `color`。非游戏国家固定中性色（`388-391`）。
  - 自定义地图：以 `customMapUrl` 加载 GeoJSON，按 `featureIdProp` 查 `initialTerritories` 得阵营；玩家/选中高亮，其余按关系/稳定度/阵营色填充（`465-524`）。
  - 叠加 POI（`ArcMarker` 圆点 + emoji，`654-671`）、首都标记（`626-652`）、地区标签（`605-625`）；加载时按玩家是否为大国自动定初始缩放（`369-375`）。
- 交互：左侧 Government decisions（行动队列 + 回车入队、5 个模拟时长按钮、Stop 中止、模拟日志逐条渲染事件/行动/内生事件/POI/错误）；右侧 Advisor / Dashboard / News 三 Tab；Dashboard 展示关系分、稳定度条与 sparkline（`CountryDashboard.tsx:202-214`）、战略指数、经济、军力与装备、条约、外交史；选中国家可进入 RegionPanel 做占领/独立/统一（`RegionPanel.tsx:38-85`）；右上可开 Settings、历史快照。
- API 配置与隐私：设置仅存浏览器 `localStorage`（key `pax-api-settings`，`settingsStore.ts:40`），每次请求经 5 个自定义头传递：`x-api-key / x-api-base-url / x-api-model / x-api-provider / x-api-language`（`client.ts:7-15`），后端 `get_ai_config` 读 header 回退到服务端默认（`dependencies.py:16-29`），密钥不落盘。预设 4 家：Socle、DeepSeek、Ollama（`host.docker.internal:11434/v1`）、TextGen（`:5000/v1`），另有 10 种回复语言（`SettingsModal.tsx:5-23`）。
- 网络：纯单机单人，无多人同步/预测回滚/房间；"实时感"来自 SSE 逐 token 推送（外交、顾问、总结）和逐单元推送（模拟）。

---

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

1. **"LLM 只出 JSON 增量，引擎钳制后结算"的双层契约** — 为什么：把不确定生成与确定数值解耦，避免模型胡写破坏状态；落地：Pydantic/dataclass 定义 `ActionOutcome` schema（narrative、relation_changes、stability_delta、economy_delta、stat_deltas、domestic_events、future_events），解析后逐字段 clamp、引擎结算再 clamp；来源 `ai_service.py:622-701`, `game_engine.py:212-318`；适配代价：低（直接复用，建议改用 `response_format`/JSON Schema 并加 1 次重试）。
2. **推迟后果队列 `PendingConsequence`** — 为什么：让玩家行动具有 1–4 个月后的因果回响，是历史模拟"事件链"的最小可用实现；落地：`{trigger_year, trigger_month, source_action, title, description, event_type, stability_impact, economy_impact}`，每单元 `(year,month) >= trigger` 触发转 `WorldEvent`；来源 `models/game.py:85-94`, `game_engine.py:298-314, 745-771`；代价：低，可扩展 `source_event_id` 形成因果图。
3. **场景/阵营/地图全数据驱动 + 自定义 GeoJSON 绑定 `initial_territories`** — 为什么：同一引擎零代码跑 2016 现实、星战、战锤 40K；落地：`Scenario{custom_map_id, custom_map_feature_id_property, initial_territories}` + 前端 ID 属性探测 + UUID 文件存储；来源 `models/scenario.py:23-36`, `routers/maps.py:24-60`, `ScenarioEditor.tsx:117-147`；代价：中（需统一地图投影/多边形规范）。
4. **回合快照 + 原子写** — 为什么：LLM 游戏最需要"后悔药"；落地：`tempfile + os.replace`，每回合 JSON 快照保留 N 份，恢复即整会话替换；来源 `game_engine.py:27-52, 433-443`；代价：低；建议补 RNG seed、LLM 记忆摘要一起快照。
5. **用 `nation_brief + dynamic_brief` 做分层记忆前缀** — 为什么：既给模型史实背景，又每 3 回合用 LLM 把新事件压缩成 3–5 条 bullet 注入后续提示，控制上下文长度；来源 `ai_service.py:48-64`, `routers/game.py:231-249`, `ai_service.py:924-957`；代价：低。

### Should

6. **外交"言行分离"：回复用角色模型，结算用独立裁判模型** — 角色对话追求沉浸，裁判只输出 `{agreement_reached, agreement_type, relation_delta, economy_delta}`，避免让对话模型直接改状态；来源 `diplomacy.py:167-210`, `ai_service.py:847-921`；代价：中（每次外交多 1 次 LLM 调用，可只对含协议关键词的消息触发）。
7. **渐进式战争模型（逐月损耗 + 比例概率 + 疲劳 + 逐区占领 + 同盟防御）** — 适用于任何"抽象领土"的 WorldBox-like 宏观层；落地：不照搬 30 日月历，改成 `war = {months, control_loss}` 与区间占领表，并以"宣战意图"字段（`declare_war`/`war_targets`）接上 LLM 输出或 UI 按钮；来源 `game_engine.py:825-1067`；代价：中，且必须补入口与一致性校验。
8. **小区域独立/统一的动态国家生成** — 为什么：为静态场景提供"版图会变"的长线演化；落地：继承比例 15%、关系继承 -20、母国惩罚、`dynamic_countries` overlay、3 字母 id 生成；来源 `game_engine.py:1110-1263`, `data/regions.py:43-59`；代价：中（需要人口/GDP 守恒与边境数据）。
9. **OpenAI 兼容多后端 + 每请求配置头** — 为什么：本地 Ollama/TextGen 与云端共用一套 SDK，用户密钥只在浏览器；落地：`AsyncOpenAI(api_key, base_url)`，`provider` 分支仅区分 socle Responses API 与 chat completions，流式失败回退同步；来源 `ai_service.py:75-88, 173-263`, `client.ts:7-15`；代价：低；注意本地无 Responses API 时应显式做"滑窗历史 + 摘要记忆"。
10. **事件/行动/内生事件统一 `WorldEvent` 结构 + 前端类型徽章与过滤** — 便于调试与模组化；来源 `models/game.py:16-28`, `EventsFeed.tsx:14-38`；代价：低。

### Nice

11. **`SimulateRequest` 的周/月双粒度 + `scale=days/30`** — 为短周期决策提供"周推进"，但需修月长 30 天漂移与部分规则不随 scale 缩放的问题；来源 `models/game.py:138-152`, `routers/game.py:133-149`；代价：低。
12. **回合结束 diff 卡片**（稳定度/经济/军力/战略指数/装备前后对比 + 叙事总结）— 提升"看见变化"的反馈；来源 `Game.tsx:431-558`；代价：低。
13. **顾问/事件/日志三类 LLM 调用加并发与超时/重试**（当前完全串行）；来源 `routers/game.py:147-249`；代价：中。
14. **群聊多角色轮转回复** — 用 `group:{id}` 伪国家 id 复用单国对话通道，随机抽 2 名成员；来源 `diplomacy.py:35-152`；代价：低，但建议改"按议题相关性选人"而非随机。

---

## 12. 避坑、失败教训与未竟之处

1. **旧路径 `/game/{sid}/action` 是坏的**：`submit_action` 把 `ai_service.process_player_action` 返回的 dict 当作 `ActionResult.consequences (str)` 传入（`routers/game.py:54-71`, `models/game.py:37-43`），在 `pydantic>=2.5` 下会直接校验失败；且 `apply_action_result` 只写关系与事件、不结算稳定度/经济（`game_engine.py:178-187`）。真正的路径是"入队 + `/simulate`"。自研时不要保留这种半废弃入口。
2. **枚举语言不一致导致规则失效**：裁判提示词输出英文 `trade/military/diplomatic/...`（`ai_service.py:868`），引擎按法语/旧值 `commercial/diplomatique/militaire` 判 treaty bonus（`game_engine.py:624-625`），条约奖励永远为 0。教训：提示词里只要出现枚举，必须用代码常量双向生成并在解析层做映射/校验。
3. **战争/制裁/国内法案等状态字段"只读不写"**：`at_war_with` 无任何入口（§5.4），`sanctions_by`、`active_events` 无写入；`economy_modifier` 对 GDP tick 无影响（§5.1）；装备、通胀、失业、债务、部门不参与规则。结果是 UI 展示很多、真正驱动模拟的只有一个子集。自研时应为每个字段标注"谁写、谁读、影响什么"，否则会形成"装饰性状态"。
4. **世界事件生成不看世界状态**：`generate_turn_events` 的 `world_state` 未进提示词（`ai_service.py:704-758`）；行动裁定只看前 12 国稳定度（`459-462`）。LLM 容易生成与当前战争/关系矛盾的事件。迁移时必须把"相关国家的当前关系、战争、最近事件、待触发后果"按相关性喂给模型（带 token 预算的检索式上下文）。
5. **LLM JSON 解析过于宽松/粗糙**：贪婪正则 `\{.*\}`/`\[.*\]` 在文本里带多个 JSON 片段或方括号时可能取错（`ai_service.py:625, 764`）；无重试、无 `response_format`、无 schema 校验、失败静默为空效果。对小模型尤其危险（README 自认 `README.md:75`）。建议：结构化输出 + 校验失败重试 + 失败降级为"仅叙事不结算"并显式告知玩家。
6. **日历与周粒度不一致**：每月硬编码 30 天（`game_engine.py:332-339`）；周模式下月边界漂移、战争损耗/延迟后果未按 `scale` 缩放（§2.1）。建议统一用"天"为最小单位、`date` 库计算，所有 delta 以"每天/每月"明确单位并统一乘 `scale`。
7. **快照不完整**：不保存 RNG 状态与 LLM 记忆（`_memory` 仅进程内 `ai_service.py:11`），恢复后不可复现且外交/顾问记忆会"记得被撤销的未来"；`_save_snapshot` 仅在整段模拟结束后执行（`routers/game.py:271`），中途停止可能主档前进而快照落后。建议每单元一快照或改为"主档=最新快照指针"。
8. **单进程内存态与无锁**：`_sessions`、`_agent_cache`、`_memory`、`_cache` 都是全局字典（`game_engine.py:14`, `ai_service.py:11-17`, `scenario_loader.py:10`）；重启后 socle 记忆丢失；多 worker/多请求并发会竞态。自研若需横向扩展，应把会话状态放外部存储、加会话级锁/版本号。
9. **稳定度危机概率写法易误读**：`if random.random() > 0.6: return` 实际是 60% 概率触发（`game_engine.py:780-781`），且没有任何政变/领导人更替逻辑；`_end_war` 的"败者关系置 -80"会覆盖原本关系（`game_engine.py:909`）。
10. **未使用/死代码**：`advance_turn`（`game_engine.py:393-430`）、`apply_simulation_month`（`379-381`）、`_chat_responses`（`ai_service.py:173-185`）、`CountryState` 模型、`CountryCentroids` 仅 49 国、`generate_turn_events` 的 `world_state` 参数。`routers/game.py:209` 的错误回退 dict 缺少 `security` 键。
11. **仓库卫生**：`.gitignore:21` 出现 `apikeyforclaude` 一行（疑似作者本地密钥文件名被误写进忽略规则），提示曾把密钥文件放在仓库根目录附近；提交产物里还带着 3 个本地会话目录（含模型生成的 French 事件，如 `sessions/445a.../turn_00004.json`）。自研项目应把会话数据与密钥彻底移出仓库。
12. **文档漂移**：README 写 "147 countries"（`README.md:21`）而场景实为 160 国（仅 147 国有 `nation_brief`）；README 称"East Asia 通用 OpenAI 端点"，但代码里 socle 走的是专有 `client.responses` + `client.beta.assistants`，且注释自认 Socle Chat Completions 有服务端 bug（`ai_service.py:272-274`）。README 的 "Real-time diplomacy" 实为请求-等待流式，不是实时并发。
13. **不要照抄的部分**：向 LLM 索要 `personality` 再全程依赖它的写法（默认场景 160 国 `personality` 全为空，只有星战/战锤 4 国有，`default_2016.json` 实测 0/160 有该字段）；把 12 个月模拟做成一个同步 HTTP 请求（应当可断点续跑、任务化）；把 POI 坐标交给前端/后端随机抖动（应用真实地理编码或 LLM 给经纬度+校验）。

---

## 13. 关键源码导读路径

1. `backend/app/services/game_engine.py:321-376` — `apply_simulation_unit`：一单元内 8 个结算阶段的唯一编排点。
2. `backend/app/services/game_engine.py:212-318` — `apply_action_result_to_session`：LLM 动作结果写入状态的全部字段与钳制。
3. `backend/app/services/game_engine.py:929-1067` — `_progress_war_invasions`：渐进战争/占领/同盟防御/投降的完整规则。
4. `backend/app/services/game_engine.py:1110-1263` — `declare_region_independent` / `reunify_region`：动态国家继承与版图演化。
5. `backend/app/services/game_engine.py:675-699, 712-742` — `merge_country` 与 `_simulate_economic_tick`：静态+动态状态合并与季度复利。
6. `backend/app/services/ai_service.py:446-600` — `process_player_action`：行动裁定的"规则说明书"式提示词全文。
7. `backend/app/services/ai_service.py:622-701` — `_parse_action_json`：容错解析、范围钳制与失败回退。
8. `backend/app/services/ai_service.py:704-791` — `generate_turn_events` 与 `_parse_events_json`：月事件生成与解析。
9. `backend/app/services/ai_service.py:847-921` — 外交裁判提示词与解析（注意枚举错配）。
10. `backend/app/services/ai_service.py:48-64, 924-957` — `_build_nation_context` 与 `update_dynamic_brief`：分层记忆注入。
11. `backend/app/services/ai_service.py:75-286` — 多后端适配（socle Responses API/agent/previous_response_id vs chat completions 流式回退）。
12. `backend/app/routers/game.py:111-275` — `/simulate` SSE 主循环：队列轮转分配、事件节流、brief 刷新、SSE 事件协议。
13. `backend/app/routers/diplomacy.py:14-212` — 单国/群聊外交的"回复→裁判→结算"流水线。
14. `backend/app/models/game.py:103-152` — `GameSession`、`SimulateRequest` 全字段与时间单位定义。
15. `backend/app/data/regions.py:1-59` — 294 个 ADM1 区注册表与 3 字母国家 ID 生成。
16. `scripts/gen_galaxy_maps.py:36-134` — 极坐标噪声多边形生成（虚构世界地图的轻量做法）。
17. `scripts/gen_country_data.py:107-131` — 由 `strength`+国防预算推导装备数量的公式。
18. `frontend/src/components/Map/WorldMap.tsx:379-430, 465-602` — 关系/稳定度着色、自定义地图、ADM1 覆盖层。
19. `frontend/src/pages/Game.tsx:122-212, 431-558` — 模拟时长、流式中止、回合 diff 卡片。
20. `frontend/src/components/Diplomacy/DiplomacyPanel.tsx:64-160` — SSE 外交消息渲染与效果徽章。

---

## 14. 局限与未验证项

- **未运行验证**：按纪律未安装依赖、未启动服务、未调用任何 LLM；所有"会/不会报错"的判断（如 `/action` 的 Pydantic 校验失败、并发 simulate 丢更新、中止后生成器继续执行）均为静态代码推断，已在文中标 `[推断]`/`[归纳]`。
- **未读部分**：`ScenarioEditor.tsx`（1,368 行）只读了状态结构与保存逻辑，未逐字段读 UI 表单；`add_africa_ca.py` 等数据脚本只读头部与结构，未逐国核对数值准确性；`regions_meta.json` 仅抽查 1 条与分布；`scripts/inject_nation_briefs.py` 未通读全部 147 份 brief；前端 `CountryDashboard.tsx`、`RegionPanel.tsx` 仅按 grep 定位关键行。它们不影响本报告关于架构/规则的结论。
- **同类对比（28/30）**：按任务边界禁止访问其他 `repos/<id>`，因此无法做基于源码的横向对比；仅在范式层面指出：以"JSON 场景 + 自由文本行动 + LLM JSON 裁定 + 规则钳制"构成的历史模拟器，通常都会遇到"世界状态未充分进提示词、枚举契约漂移、战争等结构性动作无入口、快照不含随机/记忆状态"四类问题（本文均在 Phos 中实见），可作为审阅同类项目时的检查表 `[归纳]`。
- **文本来源与语言**：项目作者为法语母语者（大量法语注释/提示词/事件），文档为英文，部分规则枚举混用法/英（§12.2），阅读时需留意字符串字面量而非变量名语义。
- **关于 commit/维护**：仅 1 条提交，无法判断项目是活跃、停滞还是导出快照；README 提到的 Warhammer 40k "in preparation" 实际场景/地图已随仓库存在（`warhammer40k.json`, `a40b0000-...json`），README 版本滞后于代码。
- 本报告中文正文约 9,000 字（含代码/路径锚点），置信度：中高（核心 1,900 行后端源码已通读，规则与提示词有直接行号证据；LLM 实际输出质量与前端交互细节未运行验证）。
