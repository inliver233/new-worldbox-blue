# 29-phos 逐文件精读台账（READING_LOG）

- 项目：Phos（OpenPaxHistoria），来源 `https://github.com/Ant3iros/Phos`，commit `f0aaa4b746b38f3ee187171d57934e832340fbcb`
- 阅读日期：2026-12-17；阅读方式说明：`全文` = 用 Read 工具分段读完整文件；`分段` = 读关键区间并用检索补全；`检索` = 仅 rg 定位；`统计` = 程序只读解析统计（不运行仓库代码）。
- 本表共 46 行（含未精读说明），精读核心文件（全文/近全文）30 个。

| 文件 | 行数 | 阅读方式(全文/分段/检索) | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `backend/app/services/game_engine.py` | 1,264 | 全文 | 主循环/结算/战争/地区/存档 | 1) `apply_simulation_unit` 固定 9 阶段顺序；2) 动作结果解析层+引擎层双重钳制；3) 渐进战争公式与独立国家继承比例 15% | `game_engine.py:321-376, 212-318, 929-1067, 1110-1247` |
| `backend/app/services/ai_service.py` | 988 | 全文 | LLM 提示词/解析/多后端/记忆 | 1) 9 类角色提示词与 `_build_nation_context` 分层记忆；2) `_parse_action_json` 贪婪正则+钳制+静默回退；3) socle Responses API 链式记忆 vs 本地 chat completions 无记忆；4) 事件生成未用 `world_state` | `ai_service.py:48-64, 446-600, 622-701, 704-758, 148-286` |
| `backend/app/routers/game.py` | 309 | 全文 | HTTP/SSE 编排 | 队列按 `i % total_units` 轮转分配；周模式每 4 单元生成事件；每 3 回合刷新 brief；结束才快照；旧 `/action` 坏路径 | `game.py:111-275, 140-149, 231-249, 278-284, 54-71` |
| `backend/app/routers/diplomacy.py` | 242 | 全文 | 外交编排 | 单国"流式回复→裁判→效果"；群聊抽 2 人串行；群组 id `group:` | `diplomacy.py:35-152, 154-212` |
| `backend/app/routers/advisor.py` | 105 | 全文 | 顾问/总结 | 简报用固定法语问题；总结用近 5 行动+6 事件 | `advisor.py:12-105` |
| `backend/app/routers/maps.py` | 77 | 全文 | 地图上传 | UUID 正则防穿越；先读后检 50MB；返回首个 feature 属性列表 | `maps.py:17-60` |
| `backend/app/routers/regions.py` | 70 | 全文 | 地区操作 | 占领/解放/独立/统一的 HTTP 包装 | `regions.py:39-70` |
| `backend/app/routers/scenarios.py` | 51 | 全文 | 场景 CRUD | PUT 仅允许 custom；无 schema 校验外的业务校验 | `scenarios.py:25-44` |
| `backend/app/routers/ai.py` | 13 | 全文 | socle agent 同步 | 非 socle 返回 skipped | `ai.py:8-13` |
| `backend/app/models/game.py` | 166 | 全文 | 数据模型 | `GameSession` 聚合根 17 字段；`WorldEvent` 9 类 type；`SimulateRequest` 周/月粒度 | `models/game.py:16-28, 103-126, 138-152` |
| `backend/app/models/country.py` | 66 | 全文 | 数据模型 | `Country` 静态档案；`CountryState` 只是文档（实际用 dict）；五项战略指数默认 50 | `models/country.py:5-10, 34-54, 57-66` |
| `backend/app/models/scenario.py` | 45 | 全文 | 数据模型 | 场景通用化字段 `custom_map_id/feature_id_property/initial_territories` | `models/scenario.py:23-36` |
| `backend/app/services/scenario_loader.py` | 79 | 全文 | 场景加载 | 双目录+内存缓存；`custom_<hex8>` id；只在 custom 目录删除 | `scenario_loader.py:17-79` |
| `backend/app/data/regions.py` | 59 | 全文 | 行政区注册表 | 294 区/9 国；3 字母 ID 生成回退 `X+parent+hash%9` | `data/regions.py:12, 43-59` |
| `backend/app/dependencies.py` | 29 | 全文 | 请求配置 | 5 个 header 映射 `AiConfig`，provider 默认 socle | `dependencies.py:7-29` |
| `backend/app/config.py` | 27 | 全文 | 服务配置 | `PAX_` 前缀；默认 socle 地址与占位模型 `MJ Phos`；`sessions_dir` 未被用 | `config.py:5-27` |
| `backend/app/main.py` | 35 | 全文 | 应用入口 | 7 个 router 挂 `/api`；`/api/health` 暴露 base_url/model | `main.py:6-35` |
| `scripts/gen_country_data.py` | 185 | 全文 | 离线数据注入 | 装备公式 `sqrt(预算/50)` 缩放 `STRENGTH_BASES`；部门按人均 GDP 7 档 | `gen_country_data.py:70-77, 107-131` |
| `scripts/gen_galaxy_maps.py` | 134 | 全文 | 虚构地图生成 | 极坐标 wedge/ring/disc 正弦扰动多边形；固定种子 40000/1977 | `gen_galaxy_maps.py:19-134` |
| `scripts/add_africa_ca.py` | 666 | 分段（首尾+结构） | 离线补国 | 硬编码国家 dict；`eq()/sec()/ns()`；不镜像关系 | `add_africa_ca.py:1-20, 末尾写回` |
| `scripts/add_caribbean.py` | 278 | 分段（首尾+结构） | 离线补国 | 加勒比 7 国；不镜像关系 | `add_caribbean.py:1-50, 末尾写回` |
| `scripts/add_small_states.py` | 220 | 分段（首尾+结构） | 离线补国 | `country()` 工厂；唯一镜像关系写回对方国家 | `add_small_states.py:12-40, main()` |
| `scripts/inject_nation_briefs.py` | 1,047 | 分段（头部+尾部+统计） | 离线 brief | 147 份英文要点；缺失写空串（13 小岛国） | `inject_nation_briefs.py:1-12, main()` |
| `frontend/src/pages/Game.tsx` | 874 | 全文（分 3 段+补读 240-300） | 主界面 | 5 档模拟时长；`AbortController` 暂停；回合 diff 卡片；事件"React to"回填 | `Game.tsx:122-212, 431-558, 560-709` |
| `frontend/src/pages/ScenarioEditor.tsx` | 1,368 | 分段（100-340, 445-565+检索） | 场景编辑 | 双模式；ID 属性探测 `ID_PRIORITY`；保存时 `alliances:{}`、`initial_events:[]` | `ScenarioEditor.tsx:117-145, 236-271, 459-565` |
| `frontend/src/pages/Home.tsx` | 313 | 全文 | 首页 | 场景/国家选择；继续游戏卡片；无认证 | `Home.tsx:35-112, 157-307` |
| `frontend/src/components/Map/WorldMap.tsx` | 749 | 分段（1-340, 325-440, 445-602, 520-740） | 地图渲染 | 世界底图来自 CDN；三视图；ADM1 覆盖；自定义地图按领地绑定着色；缩放 0.8–12 | `WorldMap.tsx:14-15, 321-333, 379-430, 465-602` |
| `frontend/src/components/Dashboard/CountryDashboard.tsx` | 457 | 全文 | 国家面板 | GDP 展示乘 `economy_modifier`；装备未知键兜底；关系/稳定度阈值着色 | `CountryDashboard.tsx:197-233, 247-260, 306-355` |
| `frontend/src/components/Diplomacy/DiplomacyPanel.tsx` | 510 | 分段（1-60, 60-220, 220-420+检索） | 外交流 | 同盟/自定义组伪造成虚拟 Country；效果徽章；历史仅保存在组件 state | `DiplomacyPanel.tsx:23-42, 64-160, 280-388` |
| `frontend/src/components/Regions/RegionPanel.tsx` | 301 | 全文 | 地区交互 | 9 大国硬编码重复；占领需输入国家 ID；独立需输入国名 | `RegionPanel.tsx:8, 38-88, 114-298` |
| `frontend/src/components/Advisor/AdvisorPanel.tsx` | 228 | 全文 | 顾问 UI | 空态 6 个建议问题；简报按钮；流式 Markdown | `AdvisorPanel.tsx:14-21, 39-123` |
| `frontend/src/components/UI/SettingsModal.tsx` | 266 | 全文 | 设置 | 4 预设 10 语言；本地模型无跨轮记忆提示；保存触发 socle sync-agent | `SettingsModal.tsx:5-23, 30-43, 66-82, 214-223` |
| `frontend/src/components/UI/EventsFeed.tsx` | 115 | 全文 | 新闻流 | 9 类 type 过滤；`triggered_by_player` 高亮 | `EventsFeed.tsx:14-38, 40-114` |
| `frontend/src/api/client.ts` | 295 | 全文 | 网络 | axios 拦截器+apiHeaders 注入 5 头；手写 SSE 逐行解析（跨 chunk 行会丢） | `client.ts:7-26, 130-202, 204-295` |
| `frontend/src/store/gameStore.ts` | 73 | 全文 | 状态 | Zustand：load/refresh/endTurn | `gameStore.ts:24-72` |
| `frontend/src/store/settingsStore.ts` | 42 | 全文 | 设置 | persist key `pax-api-settings`；本地 provider 仅需 baseUrl | `settingsStore.ts:4-42` |
| `frontend/src/types/index.ts` | 265 | 全文 | 类型 | 手写后端接口副本；SimEvent 联合类型 | `types/index.ts:30-55, 129-165, 196-217` |
| `frontend/vite.config.ts` | 21 | 全文 | 构建 | `/api` 代理 8000 | `vite.config.ts:12-19` |
| `frontend/nginx.conf` | 22 | 全文 | 部署 | `proxy_buffering off` 支持 SSE | `nginx.conf:6-14` |
| `docker-compose.yml` | — | 全文 | 部署 | 挂载 `backend/app/data`；`host.docker.internal` 访问本地模型 | `docker-compose.yml:4-26` |
| `backend/requirements.txt` / `frontend/package.json` | — | 全文 | 依赖 | pydantic>=2.5、openai>=1.66；React 18、react-simple-maps 3 | 两文件全文 |
| `backend/app/data/scenarios/default_2016.json` | 444KB | 统计（python 只读） | 世界数据 | 160 国；147 brief；1544 关系条目 714 不对称 38 悬空；6 同盟；5 初始事件；personality 0/160 | 场景 JSON 字段 `countries/alliances/initial_events` |
| `backend/app/data/regions_meta.json` | 42KB | 统计（抽查） | 行政区数据 | 294 条（RUS 85、USA 51、IND 36、IDN 33、CHN 31、BRA 27、CAN 13、AUS 9、ZAF 9） | `regions_meta.json` |
| `backend/app/data/sessions/*/turn_*.json` | 6 份 | 统计（结构） | 运行时快照 | 60KB 级；周模式日期漂移；`dynamic_brief` 实例；旧格式缺 `treaties/day` | `sessions/445a.../turn_00004.json`, `9f56.../turn_00001.json` |
| `backend/app/data/custom_maps/*.json` | 2 份 | 统计（抽查） | 自定义地图 | 星战 11 特征、战锤 14 特征；properties `{id,name}` | `aa570000-...json`, `a40b0000-...json` |
| `README.md` / `LICENSE` / `.gitignore` / `.env.example` | — | 全文 | 文档 | 147 国/战锤 in preparation 滞后；`.env.example` 旧地址；`.gitignore:26` `apikeyforclaude` | `README.md:14-26, 75`; `.gitignore:26`; `.env.example:3` |

**未精读文件与原因**

- `frontend/src/pages/ScenarioEditor.tsx:565-1368`：重复的表单 JSX（real-world 与 custom 两套结构相同的输入控件），其保存载荷与字段映射（459–565）已精读，未逐行读控件不影响结论。
- `scripts/inject_nation_briefs.py` 的 147 份国家 brief 正文：抽样读了 USA/CHN/RUS/DEU/FRA/GBR/JPN 与尾部 ZWE，其余仅做数量/长度统计（平均 627 字符），史实内容不在本调研目标内。
- `scripts/add_africa_ca.py`、`add_caribbean.py`、`add_small_states.py` 的全部国家数值条目：读了头部/尾部与结构，未逐国核对；关键结论（不镜像关系 vs 镜像关系、装备公式）已由代码结构证实。
- `frontend/public/ne_admin1.json`（2.3MB GeoJSON）与 `doc/` 下 4 张截图：前者是第三方 Natural Earth 数据的静态拷贝，后者是 README 展示图，均无逻辑。
- 其它：`frontend/src/components/Map/WorldMap.tsx` 的 `NUMERIC_TO_ALPHA3`/`CAPITALS`/`WORLD_NAMES` 映射表（18–274 行）按行读过但未逐条核对每个 ISO 码。
