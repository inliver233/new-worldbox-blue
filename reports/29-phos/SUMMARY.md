# 29-phos 精炼摘要

- 项目：Phos（代码内名 OpenPaxHistoria） | 来源：https://github.com/Ant3iros/Phos | commit：`f0aaa4b746b38f3ee187171d57934e832340fbcb`（2026-07-05，单提交） | 许可证：MIT（Copyright 2026 Ant3iros）
- 技术栈：后端 Python 3.11 + FastAPI + Pydantic v2 + openai SDK（OpenAI 兼容，socle/DeepSeek/Ollama/text-gen-webui）；前端 React 18 + TypeScript + Vite 5 + Zustand + react-simple-maps（SVG）+ Tailwind；无数据库（JSON 文件 + 内存缓存） | 规模：79 文件，约 12.1k 行代码（backend/app 3,623 行 Py、scripts 2,530 行、frontend/src 5,965 行 TS/TSX），数据约 15.6k 行 JSON（默认场景 444KB）
- 架构范式：无 ECS/Actor/事件总线；过程式规则引擎（`game_engine.py`）+ 无状态 LLM 提示词服务（`ai_service.py`）+ FastAPI 路由编排 + SSE 流式；全状态为可 JSON 序列化 dict/AoS
- 一句话定位：玩家选一国，用自由文本写政府决策、与 AI 扮演的他国/同盟/顾问对话，由 LLM 生成月事件、裁定行动、结算外交，确定性引擎负责数值钳制、日历、经济复利、条约与（未接线的）战争/地区系统
- 成熟度：实验/半成品（依据：仅 1 提交、无测试/CI、README 与数据漂移、旧 `/action` 路径坏、战争等状态无写入入口、仓库含演示会话与疑似密钥文件名 `.gitignore:26`）

## 五大精华

1. **"LLM 只出结构化增量 + 解析层与引擎层双重钳制"**：`process_player_action` 要求单块 JSON（narrative/relation_changes/stability_delta/.../future_events），`_parse_action_json`（`ai_service.py:622-701`）逐字段归一化并 clamp，`apply_action_result_to_session`（`game_engine.py:212-318`）写入前再 clamp；LLM 永不直接改状态，失败静默归零。
2. **延迟后果队列 `PendingConsequence` + 两级记忆前缀**：`future_events`（1–4 月后）入队并在到期转世界事件（`game_engine.py:745-771`）；`nation_brief`（离线 147 份史实要点）与 `dynamic_brief`（每 3 回合由 LLM 用近 6 条事件生成的 3–5 条摘要，`routers/game.py:231-249`、`ai_service.py:924-957`）经 `_build_nation_context`（`ai_service.py:48-64`）注入所有提示词。
3. **外交"表演/裁判"双调用**：角色模型流式回复后，独立裁判只输出 `{agreement_reached, agreement_type, relation_delta[-10,20], economy_delta[-0.02,0.03], domestic_events[≤1]}`（`ai_service.py:847-921`），`apply_diplomatic_effects` 对称改关系并生成条约（`game_engine.py:580-639`）。
4. **渐进战争模型（完整但不可达）**：逐月损耗（稳定 -1/-2，经济 -0.003-0.001·min(6,m//3)）、按军力加权选进攻方、成功率 `min(0.40, 0.12+0.10·ratio)·0.9**(months//6)`、ADM1 逐区占领或 `uniform(8,18)%` 控制度、同盟关系 ≥60 自动参战、败者稳定 -15（`game_engine.py:825-1067`）。但全仓无 `at_war_with` 写入入口（仅 `852-856` 在既有战争中触发），正常游玩永不启动。
5. **数据驱动世界 + 离线编译脚本**：`Scenario` 用 `custom_map_id / custom_map_feature_id_property / initial_territories` 零代码跑 2016/星战/战锤 40K（`models/scenario.py:23-36`）；`scripts/` 完成补国、装备公式、`nation_brief`、极坐标噪声银河地图（固定种子，`gen_galaxy_maps.py:36-134`）；但实测 1544 条关系 714 不对称、38 悬空、13 国缺 brief。

## 可复用设计 Top 5（Must/Should）

- [Must] LLM 增量契约 + 双层钳制：模型只提变化，代码守不变量（`ai_service.py:622-701`, `game_engine.py:212-318`）
- [Must] `PendingConsequence` 延迟后果队列：最低成本的历史因果回响（`models/game.py:85-94`, `game_engine.py:745-771`）
- [Must] `nation_brief + dynamic_brief` 记忆前缀：静态世界知识 + 定期 LLM 摘要压缩上下文（`ai_service.py:48-64, 924-957`）
- [Must] 场景 + 自定义 GeoJSON + `initial_territories` 营地绑定，换题材零代码（`models/scenario.py:23-36`, `routers/maps.py:24-60`）
- [Should] 原子写 + 最近 10 份回合快照 + 聚合读接口（`game_engine.py:27-52, 433-443`）；外交表演/裁判分离（`diplomacy.py:167-210`）

## 避坑与不要照抄 Top 3

- **旧 `/game/{sid}/action` 是坏的**：把 dict 传入 `ActionResult.consequences: str`（`routers/game.py:54-71`, `models/game.py:37-43`），Pydantic v2 下校验失败且不结算数值；真实路径是入队 + `/simulate`。
- **枚举契约漂移**：裁判提示词输出 `trade/military/diplomatic`（`ai_service.py:868`），引擎按 `commercial/diplomatique/militaire` 给条约奖励（`game_engine.py:624-625`）→ 奖励恒 0；关系阈值前后端也各写一套（70/30/-10/-50 vs 60/20/-20/-60）。
- **大量"只展示、不生效"的状态**：战争/`sanctions_by`/`active_events` 无写入入口；`economy_modifier` 不参与经济 tick（仅 UI `CountryDashboard.tsx:250`）；装备/通胀/失业/债务不参与规则；事件生成忽略传入的 `world_state`（`ai_service.py:704-758`），行动裁定只看前 12 国稳定度（`459-462`）。

## 独特亮点（其他项目没有的）

- 把"延迟后果队列"直接藏进行动裁定 JSON（`future_events`），让 LLM 叙事自然产生跨月回响，而不是靠预写剧情树。
- 用每 3 回合 LLM 压缩出来的 `dynamic_brief` 当作角色长期记忆一遍遍注入，成本低且随存档持久化。
- 外交"回复→裁判→状态效果→前端徽章"的完整闭环，以及把同盟/自定义组伪装成 `group:` 虚拟国家复用单国聊天通道。
- `region_state` 稀疏字典（occupied/independent/wars `"A|B"`）+ 独立地区 15% 继承生成动态国家，用极小状态实现版图变化。
- 固定种子极坐标噪声地图生成脚本，零美术资产产出星战/战锤多边形。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 把 LLM 放在"提出变化"的位置，用 schema + 双层 clamp + 显式重试兜底，绝不让模型直接写状态。
- 每个状态字段必须有唯一写入入口与端到端测试；规则写完却没入口（如 Phos 战争）等于没做。
- 给 LLM 的上下文按相关性检索（涉及国家、战争、关系、待触发后果）而非固定 12 国稳定度；枚举/范围从代码常量生成 prompt 文本。
- 用"定时后果队列 + 编年史摘要"做长线历史感；把随机种子、记忆摘要、schema 版本纳入快照。
- 世界内容离线编译 + 构建期 lint（外键、对称、覆盖率、范围）；地图与邻接关系本地化，不依赖运行时 CDN。

## 局限与未验证项

- 未运行任何代码/服务/LLM，所有运行时判断（`/action` 报错、并发丢更新、SSE 分片丢帧、离线地图空白）为静态推断。
- 未精读 `ScenarioEditor.tsx` 565–1368 表单 JSX、147 份 brief 正文、`ne_admin1.json` 几何；未访问其他 repos 做 28/30 源码对比（仅范式归纳）。
- 项目无测试，数据质量与文档一致性存在明显问题；README "147 国"是 brief 数，实际 160 国。

## 关键源码路径

- `backend/app/services/game_engine.py:321-376` — `apply_simulation_unit` 九阶段编排
- `backend/app/services/game_engine.py:212-318, 712-771, 825-1067, 1110-1263` — 动作结算、经济/后果、战争、地区独立
- `backend/app/services/ai_service.py:446-701` — 行动裁定提示词与解析钳制
- `backend/app/services/ai_service.py:48-64, 148-286, 924-957` — 记忆前缀、多后端适配、动态摘要
- `backend/app/routers/game.py:111-275` — `/simulate` SSE 主循环
- `backend/app/routers/diplomacy.py:14-212` — 单国/群聊外交流水线
- `frontend/src/pages/Game.tsx:122-212, 431-558` — 模拟时长/流式日志/回合 diff
- `frontend/src/components/Map/WorldMap.tsx:14-15, 379-430, 465-602` — 地图数据源、着色、自定义地图、ADM1 叠层

## 置信度与推荐精读指数

- 置信度：高（后端 `game_engine.py`/`ai_service.py` 全文、全部 router/model 与前端核心文件均逐段精读；数据质量由只读统计核实；仅运行时行为未实测） | 精读指数：★★★（规则与 Prompt 工程可抄，数据与接线需重做） | 原文报告：`reports/29-phos/REPORT.md`（约 16,500 中文字；配套 `APPENDIX.md` 约 4,600 字、`ESSENCE.md` 3,987 字、`READING_LOG.md` 44 行、`notes/` 4 篇）
