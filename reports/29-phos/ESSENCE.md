# 29-phos 精华提炼卡（ESSENCE）

> 项目：Phos（OpenPaxHistoria）｜commit `f0aaa4b746b38f3ee187171d57934e832340fbcb`｜来源 https://github.com/Ant3iros/Phos
> 说明：每条 = 机制（真实锚点）+ 为什么有效/设计洞察 + 可迁移模式（数据结构/接口/伪代码）+ 适用边界与代价 + 对自研 WorldBox-like 的落点。共 14 条（≥8），只收该项目真正独特或值得警惕的东西。

---

### 精华 1：LLM 只出"结构化增量"，解析层 + 引擎层双重钳制

- **机制**：`process_player_action` 要求模型输出单一 JSON（`narrative/applicable/relation_changes/stability_delta/economy_delta/military_delta/domestic_events/map_poi/stat_deltas/equipment_changes/future_events`，`ai_service.py:485-529`）；`_parse_action_json` 逐字段归一化并钳制（`ai_service.py:603-701`）；`apply_action_result_to_session` 在写入状态时再次 clamp（稳定度 0–100、指数 0–120、装备 ≥0、关系 ±100，`game_engine.py:212-318, 702-709`）。LLM 永不直接改状态。
- **设计洞察**：把"不确定性"限制在"数值的选择"，而不是"状态的形状"。即使模型胡言，最坏后果也只是某个 delta 被 clamp 到边界，不会破坏不变量。失败时回退为全零（静默降级），保证流程可继续。
- **可迁移模式**：
  ```text
  interface ActionOutcome {
    narrative: string; applicable: boolean
    relation_changes: {[src]: {[dst]: int}}
    stability_delta: int(-30..30); economy_delta: float(-0.1..0.1); military_delta: float(-0.1..0.1)
    stat_deltas: 5 项 int(-10..10); equipment_changes: {[k]: int}
    domestic_events: Event[0..2]; future_events: Consequence[0..2]; map_poi: POI|null
  }
  parse(raw) -> clamp(parse) -> apply -> clamp(state)
  ```
- **适用边界与代价**：适合"标量国家状态 + 叙事"；不适合需要 LLM 决定拓扑/位置/多实体关系的系统（Phos 因此把 POI 坐标改为随机、战争入口缺失）。惰性回退会让失败无声无息，应加显式错误与重试。
- **对自研落点**：任何"LLM 驱动事件/政策"的 WorldBox-like 层都应采用该契约；建议把 schema 外置为 JSON Schema 并用 `response_format` 强制，再保留同样的 clamp 作为第二道防线。

### 精华 2：推迟后果队列（PendingConsequence）实现最小"因果回响"

- **机制**：动作 JSON 的 `future_events[0..2]`（`months_ahead` 1–4）被转为 `PendingConsequence(trigger_year, trigger_month, source_action, title, description, event_type, stability_impact, economy_impact)`（`models/game.py:85-94`, `game_engine.py:298-314`）；每单元 `_fire_pending_consequences` 对 `(year, month) >= trigger` 的条目生成 `WorldEvent(triggered_by_player=True)`、施加稳定度/经济并移除（`game_engine.py:745-771`）。
- **设计洞察**：用一条最小队列把"现在做的事"和"几个月后的后果"解耦，让 LLM 的叙事能力天然产生可玩的延迟反馈，而无需真正的剧情树。
- **可迁移模式**：`Consequence{trigger_date, source_action_id, event_type, effects{stability, economy}}`，每 tick 扫描到期项；扩展为事件 DAG 时加 `source_event_id` 并在触发时写 `caused_by`。
- **适用边界与代价**：仅月粒度比较、`source_action` 只存文本、无可见"待发生后果"预览；周模式下不乘 `scale` 会放大影响。复杂世界应改为按天/小时触发并防重复。
- **对自研落点**：可直接用于"政策/外交协议/建筑完工/叛乱酝酿"的定时触发，是上帝模拟中成本最低的"长线历史感"来源。

### 精华 3：`nation_brief + dynamic_brief` 的两级记忆前缀

- **机制**：`_build_nation_context` 拼接静态 `nation_brief`（离线 147 国英文要点，3–6 条，平均 627 字符）与运行期 `dynamic_brief`（每 3 回合用最近 6 条事件标题调 LLM 生成 3–5 条 `[RECENT DEVELOPMENTS — Name]` bullet，`routers/game.py:231-249`, `ai_service.py:924-957`）；两者都空时退到 `description`（`ai_service.py:48-64`）。该前缀注入外交/顾问/行动裁定/事件/总结所有角色。
- **设计洞察**：静态知识写得再细也不会随游戏变化；让 LLM 定期把事件流压缩成 bullet，既控制上下文长度，又让角色"记得最近发生了什么"。每 3 回合刷新一次是成本/新鲜度的折中。
- **可迁移模式**：`context = static_brief + "\n\n" + summary_of(last_events)`；摘要器独立 prompt，输出定长 bullet，写入 state 并随存档保存。
- **适用边界与代价**：只对玩家维护 `dynamic_brief`（`country_states[player]`），他国仍是静态档案；摘要固定英文、质量未校验，可能累积错误（幻觉进摘要后反复注入）。模板里 `nation_brief` 与语言设置不同语言时可能混语。
- **对自研落点**：给每个阵营/文明维护"编年史摘要"，可按 N 回合或事件阈值刷新；摘要应带来源事件 ID 便于追溯，并支持按语言生成。

### 精华 4：外交"表演 / 裁判"双调用与效果回写

- **机制**：`get_country_response` 以角色 system prompt 流式生成回复（`ai_service.py:291-339`）；随后 `analyze_diplomatic_exchange` 作为"裁判"输出 `{agreement_reached, agreement_type, summary, relation_delta[-10,20], economy_delta[-0.02,0.03], domestic_events[≤1]}`（`ai_service.py:847-921`）；`apply_diplomatic_effects` 对称更新关系、只作用于玩家经济、写内生事件、达成协议则 `add_treaty`（`game_engine.py:580-639`）。前端 `DiplomaticEffectBadge` 立即显示数值后果（`DiplomacyPanel.tsx:23-42`）。
- **设计洞察**：把"沉浸表演"与"状态裁定"拆成两次调用，避免让角色模型既演戏又结算；裁判只需看双方消息，提示词短、输出小，可严格限定范围。
- **可迁移模式**：`reply = roleplay(country, history, msg)`；`effect = judge(player_msg, reply)`（仅当含协议/拒绝信号时调用）；`apply(effect)`。
- **适用边界与代价**：每次外交固定 2 次 LLM 调用（群聊最多 4 次）；裁判只看两条消息不看世界状态；枚举错配（`trade` vs `commercial`，`ai_service.py:868` vs `game_engine.py:624-625`）导致条约奖励失效——这是"多 prompt 契约"最典型的 bug。
- **对自研落点**：所有"对话即行动"的玩法（外交、交易、谈判、结盟）都可复用；必须把枚举集中定义并加测试，裁判应附加当前关系分/条约/战争上下文。

### 精华 5：规则说明书式 Prompt（把数值约束写成示例与禁令）

- **机制**：`process_player_action` 的 system prompt 用 100+ 行定义 JSON 模板、每个字段的取值范围与语义示例、8 种 domestic type、14 种 POI type 与 emoji、7 类装备键及中英对照、3 条装备变更示例，并用两句 "CRITICAL: Do NOT leave ... at 0"、"NEVER default all military equipment changes to 0" 对抗模型保守倾向（`ai_service.py:478-593`）。事件引擎同理给出 8 种 type 与影响范围（`725-751`）。
- **设计洞察**：LLM 对"范围与示例"敏感，把规则写进 prompt 比只给栏位名显著提高字段填充率；"不要全填 0"这类正面禁令是对模型默认行为的直接对抗。
- **可迁移模式**：prompt 模板 = 角色声明 + 输出格式骨架 + 字段范围表 + 类型枚举 + 2–3 个正例 + 反面禁令 + 动态上下文块；用测试样例定期回归字段填充率。
- **适用边界与代价**：提示词与引擎规则各写一份，极易漂移（§精华 4 的枚举错配、提示词写 ±0.05 而解析放宽 ±0.1）；长 prompt 在本地小模型上可能被截断或格式崩坏。
- **对自研落点**：规则手册式 prompt 仍是当前最稳的做法；建议从代码常量生成 prompt 中的枚举/范围文本，避免手写两份。

### 精华 6："分频 + 窗口"控制 LLM 成本与 token

- **机制**：事件生成周模式 `unit_i % 4 == 0`（`routers/game.py:149`）；`dynamic_brief` 每 3 回合（`231`）；外交历史 `[-6:]`（`ai_service.py:329`）、群聊 `[-10:]`（`381`）、行动裁定外交 `[-6:]` 每条截 120 字符（`467-473`）、顾问事件 `[-4:]`（`414`）、总结行动 `[-5:]`/事件 `[-6:]`（`806-811`）；`get_game_state` 只回传最近 10/20 条（`game_engine.py:164-168`）。
- **设计洞察**：在"每回合都调 LLM"的架构里，成本随模拟时长线性增长；节流世界事件、定期压缩记忆、截断历史是控制成本的三板斧。但也造成周模式（52 周=13 事件+17 brief）反而比月模式（12+4）更贵，说明节流策略没做统一预算。
- **可迁移模式**：为每类 LLM 调用定义 `frequency` 与 `context_window` 常数表；按"玩家可见/影响状态/纯装饰"分级，只给前两类付费。
- **适用边界与代价**：窗口截断会丢长期关系（例如 6 轮之前的外交承诺）；无 token 计数与预算控制；无本地/云端差异化成本策略。
- **对自研落点**：建统一 `LLMCallPolicy{table, window, max_tokens, trigger, cache_key}`；对摘要类调用做增量合并，对世界事件用"每 N tick 或重大事件触发"。

### 精华 7：多后端 OpenAI 兼容适配层与"每请求配置头"

- **机制**：`AsyncOpenAI(api_key, base_url)`；`provider=="socle"` 使用专有 Responses API：system 拼入首条 user 的 `[CONTEXTE]/[MESSAGE]`（`ai_service.py:148-170`），`previous_response_id` 链式记忆（`_memory`，`173-185`），`beta.assistants` 为每会话建 `{sid}-MJPhos` agent（`99-133`），一次性调用走 raw（`234-241`）；流式失败回退同步（`212-220`）。其他 provider（ollama/deepseek/textgen）走标准 `chat.completions`（`225-263`），无记忆。前端把 `apiKey/apiBaseUrl/model/provider/language` 存 localStorage 并随每请求 5 个头传递（`client.ts:7-26`, `dependencies.py:16-29`），设置面板 4 预设 + 10 语言（`SettingsModal.tsx:5-23`），并明示本地无跨轮记忆（`222`）。
- **设计洞察**：把"提供方差异"收敛到一个布尔（是否 socle）与两条路径；密钥不落服务端、每请求可切换模型/语言，用户无需 `.env` 即可玩。
- **可迁移模式**：后端只依赖 OpenAI 兼容协议；`AiConfig` 从请求头注入；能力差异（记忆/工具）显式降级为"滑窗历史 + 摘要记忆"。
- **适用边界与代价**：本地模型没有 Responses API 记忆，长对话只能靠 6/10 条历史切片；无超时/重试/并发；socle 路径依赖其专有 agent/response 接口与"Chat Completions 有服务端 bug"的工作区（`272-274`）；`_memory` 仅进程内，重启即丢失。
- **对自研落点**：保留 OpenAI 兼容 + 每请求配置的思路；把"记忆"做成与 provider 无关的会话摘要层，而不是依赖专有 API。

### 精华 8：渐进战争模型（无闪电战、按比例概率、按区/按百分比占领）

- **机制**：战争对由 `at_war_with` 展开（`game_engine.py:943-951`）；每单元双方损耗稳定度（-1，6 个月后 -2）与经济（`-0.003 - 0.001*min(6, months//3)`，`888-896`）；进攻方按 `power/(a+b)` 加权随机（`965`）；成功率 `min(0.40, 0.12+0.10*ratio) × 0.9**(months//6)`（`970-974`）；有被占区先反攻（`976-997`）；对 9 个有 ADM1 数据的国家每次随机占一个区（-3 稳定、-2% 经济，`999-1040`），其他国家每次 +8–18% 控制度直到 100（`1041-1067`）；同盟成员关系 -15，与防守方关系 ≥60 自动参战（`825-868`）；败者稳定 -15、关系 -80（`899-926`）。
- **设计洞察**：用概率+损耗+疲劳替代"兵力对比一次性结算"，让强弱双方都有机会、战争会拖长并反馈到国内稳定度；ADM1 逐区占领把"地图变化"做得非常轻量。
- **可迁移模式**：
  ```text
  for war in active_wars:
      attrition(a); attrition(b)
      attacker = weighted_pick(a, b by power)
      if rand() < min(0.40, 0.12 + 0.10*ratio) * 0.9**(months//6):
          if attacker has occupied own regions: retake one
          elif defender has adm1: occupy random free region; defender.stab -= 3; defender.eco -= 2%
          else: control_loss[defender] += uniform(8,18)
          trigger_alliance_defense(attacker, defender)
  ```
- **适用边界与代价**：**没有宣战入口**（`at_war_with` 只在同盟防御中写入），正常游玩下整套系统不可达；不看邻接/距离/地形；无和平谈判与领土归属结算（占领区只停留在 `occupied`）；`control_loss` 与 ADM1 两条路径不互通。这套代码是"重构到一半"的典型。
- **对自研落点**：可作为抽象领土战争层的公式蓝本；落地时必须补 `declare_war` 入口、邻接限制、停战/割地与占领区归属。

### 精华 9：行政一级区的稀疏状态 + 动态国家继承

- **机制**：294 个 ADM1 元数据（9 国，`data/regions.py:12`, `regions_meta.json`）；`region_state = {occupied:{adm1:{occupied_by,country_id,region_name}}, independent:{adm1:{country_id,parent_id,region_name,since_year}}, wars:{}}`（`game_engine.py:802-808`）；`declare_region_independent` 继承 15% 人口/GDP/军力、关系 `v-20`（≥-30）、对母国 -40、母国经济修正 `×(1-0.12)` 与稳定 -10、生成 3 字母 ID、写 `dynamic_countries` 并在读状态时 overlay（`1110-1247`, `136-152`）；`reunify_region` 删除（`1250-1263`）。
- **设计洞察**：不为每个区建对象/数组，只存"异常状态"（被占/独立）；动态国家复用完整国家结构，因此外交、经济、AI 角色无需区分"原生/新生"。
- **可迁移模式**：`RegionState = sparse overlay maps` + `DynamicEntity = full entity dict in side table`；读取时 `merge(base, overlay)`。
- **适用边界与代价**：只覆盖 9 国；新国家 `national_stats` 缺 `security`；销毁时不清理他国 `relations` 与 `treaties` 引用；无人口/GDP 守恒（母国只乘修正、不扣数值）；独立需要玩家在 UI 手动点。
- **对自研落点**：适合"文明分裂/殖民地独立/占领区"的轻量版图演化；自研需补引用清理与资源守恒，并把触发接入 AI 事件或规则（如稳定度低 + 地区不满）。

### 精华 10：数据驱动的世界定义与场景编辑器（含领地绑定协议）

- **机制**：`Scenario` JSON 定义国家、同盟、初始事件、起始年月、地图（`custom_map_id` + `custom_map_feature_id_property` + `initial_territories`，`models/scenario.py:23-36`）；`maps.py` 接收 GeoJSON 并返回首要素属性名（`24-60`）；前端 `ID_PRIORITY` 自动猜 ID、`extractFeatures` 提取 feature 列表（`ScenarioEditor.tsx:117-145`）；保存时 real-world 模式覆盖底稿字段，custom 模式把阵营映射成 `Country`（`459-565`）。
- **设计洞察**：用三个通用字段把"任意多边形世界"接到同一国家模型上，使星战/战锤 40K 零代码可玩；编辑器把"写 JSON"变成可视化操作。
- **可迁移模式**：`Scenario{ countries: Map<id, Country>, map?: {url, idProp, territories: Map<featureId, factionId>} }`；契约仅要求 GeoJSON FeatureCollection 与一个可作 key 的属性。
- **适用边界与代价**：编辑器保存时清空 `alliances` 与 `initial_events`（`515`）；无邻接图；底图运行时依赖 jsdelivr CDN（`WorldMap.tsx:14`）；`alliances` 无 UI；自定义场景与演示会话落盘在 `data/` 并被 `.gitignore` 部分忽略。
- **对自研落点**：这是"上帝模拟/历史模拟"里成本最低的 Mod 入口；自研应把邻接、资源、初始外交、脚本化事件都纳入同一场景 schema，并保证编辑器不丢字段。

### 精华 11：离线数据工程脚本（把历史知识编译成场景 JSON）

- **机制**：`add_africa_ca.py`/`add_caribbean.py`/`add_small_states.py` 补国家；`gen_country_data.py` 注入 `national_stats`、部门占比、7 类装备（`STRENGTH_BASES × sqrt(预算/50)`，`107-131`）；`inject_nation_briefs.py` 注入 147 份 2016 年 1 月视角 brief；`gen_galaxy_maps.py` 用固定随机种子生成星战/战锤多边形（`36-134`）。
- **设计洞察**：把"可信世界数据"写成一次性脚本与字典，而不是运行时抓取或手工维护 UI；历史知识（brief）与数值（GDP/军力）解耦，模型只按字段读取。
- **可迁移模式**：`scripts/` 作为"世界编译器"：原始表 → 校验（对称关系、目标存在、非空 brief）→ 场景 JSON；生成器缓存种子保证可复现。
- **适用边界与代价**：**数据质量无校验**：实测 1544 条关系 714 不对称、38 悬空目标（`UAE/CHI/ALG/EU/KUR/YEM_houthis` 等）、13 国无 brief、160 国 `personality` 全空；`add_africa_ca/add_caribbean` 不镜像关系而 `add_small_states` 镜像，导致策略不一致；README 的 147 国即 brief 数而非国家数。
- **对自研落点**：离线编译世界是正确方向；必须配构建期 lint（外键、对称、枚举、范围、覆盖率），否则 LLM 与界面都会被脏数据带偏。

### 精华 12：原子存档 + 回合快照 + 聚合读接口

- **机制**：`_atomic_write` 用临时文件 + `os.replace`（`game_engine.py:27-34`）；主档 `sessions/<sid>.json` 每单元保存（`37-39, 376`）；快照 `sessions/<sid>/turn_{turn:05d}.json` 保留 10 份（`12, 42-52`），在 `create_session` 与 `simulate` 结束时写（`107`, `routers/game.py:271`）；`restore_snapshot` 整会话替换（`433-443`）；`get_game_state` 返回合并后的全量视图 + 最近事件/历史（`120-175`）；前端快照列表与恢复（`Game.tsx:96-114, 266-303`）。
- **设计洞察**：无数据库的单机游戏用"整份 JSON + 原子替换 + 有限快照"就够，简单、可备份、可迁移。
- **可迁移模式**：`save(session) -> tmp -> replace`；`snapshot(turn)` 保留最近 N；`restore(turn)` 覆盖内存与主档；响应 = 聚合投影而非分散查询。
- **适用边界与代价**：快照不含 RNG 状态与 LLM 记忆（`ai_service.py:11, 175-185`）；只在整段模拟结束保存快照，与每单元保存的主档不一致；无 `schema_version`，靠 Pydantic 默认值隐式兼容；每单元全量写 60KB 级；全局 `_sessions` 无锁。
- **对自研落点**：保留原子写与快照思路；补齐 RNG seed、LLM 摘要、关键事件日志与 schema 版本；长模拟改为任务化并在每单元快照。

### 精华 13：三视图地图（关系/稳定度/意识形态）+ ADM1 覆盖 + 自定义地图

- **机制**：`WorldMap` 用 `react-simple-maps` 叠三层：世界国家多边形（CDN world-atlas）、本地 `ne_admin1.json` 行政区覆盖层（被占/独立着色，`WorldMap.tsx:569-600`）、自定义 GeoJSON（`465-524`）；三视图 `relations/stability/ideology`（`Game.tsx:329-342`）按玩家视角关系分色阶（`WorldMap.tsx:321-327`）、稳定度三档蓝（`329-333`）、阵营色；POI 圆点/emoji、首都、大区标签、图例、缩放 0.8–12。地图点击选中国家进入 Dashboard，事件可"React to"回填行动输入框。
- **设计洞察**：不画复杂地形，只用"国家多边形 × 一个语义色阶"表达外交态势，信息密度高又无需美术；ADM1 覆盖把版图变化可视化；自定义地图复用同一套着色逻辑。
- **可迁移模式**：`MapLayer = BasePolygons + SparseOverlay(codes→state) + Markers(POI/Capital) + Legend`；色阶阈值集中在 `getRelationColor` 一处（但后端还有一套 70/30/-10/-50）。
- **适用边界与代价**：底图来自 CDN（离线不可用）；SVG 全量渲染，tooltip state 触发整图重算；前后端关系阈值不一致（60/20/-20/-60 vs 70/30/-10/-50）；无缓存。
- **对自研落点**：先用"国家/省多边形 + 语义视图"快速做出可玩的宏观地图，再逐步加地形层；自研地图数据必须本地化并统一阈值常量。

### 精华 14：已被验证的失败/踩坑路线（反面精华）

- **机制/证据**：① 旧 `/game/{sid}/action` 将 `process_player_action` 的 dict 传入 `ActionResult.consequences: str`（`routers/game.py:54-71`, `models/game.py:37-43`），在 pydantic v2 下不可用且 `apply_action_result` 不结算数值（`game_engine.py:178-187`）。② 枚举错配导致条约奖励恒 0（`ai_service.py:868` vs `game_engine.py:624-625`）。③ 战争/制裁/active_events 无写入入口，展示层却提示"会自动占领"（`RegionPanel.tsx:107-112`, `game_engine.py:852-856`）。④ 事件生成忽略 `world_state`（`ai_service.py:704-758`），行动裁定只看前 12 国稳定度（`459-462`）。⑤ `economy_modifier` 仅装饰（`CountryDashboard.tsx:250` vs `game_engine.py:712-742`）。⑥ 30 天月历漂移与部分规则不随 `scale` 缩放（`game_engine.py:332-340, 888-896`）。⑦ SSE 行解析不处理跨 chunk 帧（`client.ts:147-159`）。⑧ `.gitignore:26` `apikeyforclaude`。
- **设计洞察**：这套项目证明"LLM 生成 + 规则钳制"能快速搭出可玩的原型，但**规则契约、状态入口、上下文注入、数据校验**四件事一旦缺位，就会出现"展示很丰富、实际不生效"的假系统。最典型的是战争系统：代码很完整，却因为少一个 `at_war_with` 写入入口而整体空转。
- **可迁移模式**：为每个状态字段建立"写者/读者/触发/测试"清单；每次新增 LLM schema 字段，同步新增解析、引擎消费与自动化测试；对 UI 上展示的每个数字标注它是否驱动规则。
- **适用边界与代价**：这是"警示卡"而非可直接复用的正向模式；照抄其中任何半成品路径都会把缺陷带进自研。
- **对自研落点**：在架构评审时以这 8 条为检查表；特别要求"每个宣称可玩的功能都有状态写入入口 + 端到端测试"。

---

## 附：精华与自研 WorldBox-like 五大支柱映射

| 支柱 | 相关精华 | 说明 |
|---|---|---|
| 底层网格/环境物理 | 无 | Phos 不涉及；只借"数据驱动地图/行政区"（精华 9、10、13） |
| 实体与 AI 调度 | 精华 1、4、5、6、7 | 增量契约、表演/裁判分离、规则说明书 prompt、分频窗口、多后端适配 |
| 宏观历史演化 | 精华 2、3、8、9、11 | 延迟后果、编年史摘要、渐进战争、地区独立、离线数据编译 |
| 数据驱动/存档/Mod | 精华 10、12 | 场景/地图/领地绑定；原子写+快照+聚合读 |
| 性能与并行 | 精华 6、12、14 | 分频省调用但无并发/任务化；全量写；无锁 |
