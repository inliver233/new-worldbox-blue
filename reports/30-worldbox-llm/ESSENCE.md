# 30-worldbox-llm 精华提炼卡（ESSENCE）

> 共 10 条。每条含：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。
> 项目只有 3 个代码文件（`server.js` 439 行、`public/index.html` 838 行、`test/server.test.js` 384 行），以下只写该项目真正独特或值得警惕的东西。

---

### 精华 1：两层嵌套数值态——"最小可渲染世界"契约

- **机制**：世界唯一表示是 `{ "大类": { "属性": 整数 } }`，恰好两层，值域 `[0, 1_000_000]` 的有限整数（`server.js:16-23`）。服务端 `sanitizeState(state, prevState)` 把任意输入归一为满足该不变量的对象：根非对象→递归用旧状态或默认 `{"世界状态":{"稳定性":100}}`；`isNested` 检测——输出是扁平 `{属性:值}` 时自动包到 `"世界状态"` 下；大类值非对象时包成 `{"数值": n}`；叶子经 `safeNumber` 钳制（`server.js:228-272`）。数据来源完全是 LLM，初始态只是一个 3 数字常量（`public/index.html:391-394`）。
- **为什么有效/设计洞察**：把世界表示压到两层数字，等于同时定义了 UI 模型（分类卡片）、序列化格式（prompt 里的 `JSON.stringify(…, null, 2)`，`server.js:331`）、校验目标（`safeNumber`）和跨端接口（`public/index.html:560-583` 镜像）。没有实体/引用/嵌套结构要维护，最小闭环用 1,661 行即可跑通"世界演化"。代价是语义全在 LLM 脑子里：键没有注册表、别名、单位、类型或变化率约束。
- **可迁移模式**：
  ```text
  type WorldState = Record<category, Record<attr, int>>   // 不变量：两层、有限整数、[0, 1e6]
  sanitize(raw, prev):
    if !plainObject(raw): return prev ? sanitize(prev, null) : DEFAULT
    if flat(raw): raw = { "世界状态": raw }
    for cat, catVal in raw:
      if !plainObject(catVal): out[cat] = { "数值": safeNumber(catVal, prev[cat]) }
      else for attr, v in catVal: out[cat][attr] = safeNumber(v, prev[cat][attr])
  ```
- **适用边界与代价**：适合"零实体、主题可自由漂移"的叙事向世界模拟；不适合需要实体引用、空间关系、规则判定的场景。开放 schema 下模型可增/改/漏键（全量替换语义，`server.js:253-270`），长期推演易键膨胀、语义重复（示例中"食物"与"粮食产量"并存，`server.js:52, 55`）。
- **对自研 WorldBox-like 的落点**：可把这一契约当作"快照层"（每回合给玩家的数值面板 + LLM 上下文摘要），在其外加一层受控 schema（键白名单/别名表/`schemaVersion`）；若走 28/29 式规则引擎路线，此两层态可作为规则结算后的"对外展示投影"。

---

### 精华 2：内容与格式的双 System 消息隔离

- **机制**：`payload.messages` 固定三条：`system(personaContent)` → `system(SHARED_CONSTRAINTS)` → `user(神谕+状态)`（`server.js:333-344`）。`personaContent` 是预设人格或 `buildCustomPrompt(custom_prompt)` 的产物；用户自定义世界提示词只进入第一条，`buildCustomPrompt` 明确写「绝不能改变最终输出的 JSON 结构……都必须完全遵守紧随其后的【输出规范】」（`server.js:148-149`），但自身**不含**格式细则；格式细则只在 `SHARED_CONSTRAINTS` 里（`server.js:12-26`）。来源注释把意图写死：「用户自定义提示词只决定世界的内容与风格，永远无法放松规则」（`server.js:130-136`）。测试断言 `buildCustomPrompt` 产物不得包含「禁止在任何位置使用数组」「顶层必须是一个 JSON 对象」，同时必须包含「我的世界规则」和「输出规范」提醒（`test/server.test.js:370-378`）。
- **为什么有效/设计洞察**：把"用户可控文本"与"系统硬约束"从同一段字符串里拆到不同消息，让冲突时的优先级由消息角色与顺序承担，而不是靠模型"读懂哪句更重要"；且这一不变量可被单元测试机械锁定（检查函数输出里没有格式规则子串）。这是 prompt 工程里少见的"可回归测试的契约边界"。
- **可迁移模式**：
  ```text
  messages = [
    { role: "system", content: styleSystemPrompt(userStyleOrPresetPersona) }, // 只谈世界内容
    { role: "system", content: FORMAT_CONTRACT + RANGE_RULES },               // 只谈输出格式
    { role: "user",   content: oracleBlock? + "当前世界状态：\n" + prettyJSON(state) }
  ]
  // 测试不变量：styleSystemPrompt(x) 永不包含 FORMAT_CONTRACT 的任何句子
  ```
- **适用边界与代价**：多一条 system 消息增加少量 token；契约与人格分散两处，需维护同步；对不支持多 system 消息的端点需合并（合并时须保证格式契约在后且不被用户文本覆盖）。此外 `response_format` 仍需端点支持（`server.js:343`）。
- **对自研 WorldBox-like 的落点**：所有"玩家/Mod 可写的世界设定/剧情提示词"都应放独立消息或独立字段，绝不与工具 schema/输出格式拼在一起；把这条不变量写进回归测试，并在服务端做子串级防呆（拒绝 custom_prompt 含格式关键词或把格式契约剥离后注入）。

---

### 精华 3：三级降级解析链——"任何脏输出都变成可渲染数据" + 诊断通道

- **机制**：LLM 原始文本经过三层：① `extractJSON`：先取 ```json 围栏、再取第一个 `{…}`（贪婪）、最后直接 `JSON.parse`（`server.js:167-176`）；② `coerceNumber`：数字保留有限值、字符串去逗号与空白后 `Number()`、布尔转 1/0、其余 undefined（`server.js:182-196`）；`safeNumber`：有效则四舍五入并钳到 `[0,1e6]`，无效则继承旧值，再退 0（`server.js:202-219`）；③ `sanitizeState` 做结构归一（`server.js:228-272`），`summarizeWarnings(raw, sanitized)` 扫描原始对象中的字符串/布尔/数组/结构漂移并生成中文告警（`server.js:392-421`）。响应同时返回 `state`（清洗后）、`raw`（原始文本）、`warnings`（`server.js:382-386`）；前端把 warnings 显示为黄色告警条、把 raw 放进「原始输出」标签页与「规范化」对照（`public/index.html:647-681`）。
- **为什么有效/设计洞察**：这是"解析失败即 502"与"宽松吞掉一切"之间的中间路线：**结构上永不失败（总有可渲染 state），同时把失败痕迹显式暴露给调试者（warnings + raw）**。旧值继承让单点脏数据不会把世界清零；`raw` 保留了 prompt 调优所需的原始证据。它还把诊断从服务端日志搬进 UI，零日志基础设施也能排障。
- **可迁移模式**：伪代码与函数签名见 APPENDIX §C.1–C.3。关键设计点是"每层只做一件事且可单测"：`extractJSON(content) → unknown`；`sanitizeState(raw, prev) → WorldState`；`summarizeWarnings(raw, sanitized) → string[]`；HTTP 层只负责编排三者和状态码映射（`server.js:370-386`）。
- **适用边界与代价**：① `extractJSON` 的贪婪正则对"多个含花括号片段"会捕获过多而抛错→502（`server.js:172`）；② `json` 围栏大小写敏感（`server.js:169`）；③ 注释声称处理 `&#44;` 但没有实现（`server.js:168`）；④ warnings 只查类型不查数值越界/钳制/取整，且文案"重置为 0"与实际的"继承旧值"不符（`server.js:406-407` vs `209-210`）；⑤ 前后端两份 sanitize 已漂移（`server.js:257` vs `public/index.html:576`）；⑥ `safeNumber` 的 `fallbackKeys` 兄弟继承从未被调用（`server.js:212-217` 无调用方传参）。
- **对自研 WorldBox-like 的落点**：直接复用三件套响应 `{state, normalizations, raw}` 与"显著告警 UI"；把 sanitize 收敛为服务端单一实现、前端只做渲染兜底（防止双写漂移）；把 warnings 生成改为基于"raw 与 sanitized 的差分 + 变化规则"（越界钳制、取整、继承旧值、新增/删除键）而非仅类型扫描；发现"模型漏键"时以 prev 键并集回填而不是全量替换。

---

### 精华 4：无状态单端点 + 客户端拥有世界与时钟

- **机制**：后端只有 `POST /evolve`：读请求体→`apiUrl/apiKey/model` 与 `process.env.DEFAULT_*` 回退→`normalizeApiUrl`→选 persona→算 temperature→拼 messages→`fetch` LLM→解析/规范化→返回（`server.js:286-390`）。服务端不存世界、不计时、不排队；世界状态 `currentState`、计时器 `tickTimer`、轮数 `tickCount` 都在浏览器 IIFE 闭包内（`public/index.html:391-404`）；自动演化由 `setInterval(…, 1000)` 倒计时驱动（`public/index.html:777-790`）；暂停/立即演变/发送神谕三者都通过「停表→await 请求→重启表」控制节拍（`public/index.html:801-817`）；`requesting` 布尔锁避免重入（`public/index.html:400, 702, 782, 802, 811`）。
- **为什么有效/设计洞察**：把"会话状态"从服务端彻底移走，换来部署极简（单进程无会话、无锁、无并发写冲突）、水平扩展无压力、多标签页天然多世界；同时把"模拟循环"简化成"一次请求=一个时间步"，服务器只是 LLM 的安全代理（隐藏/回退 API Key、规范化输出、URL 归一）。
- **可迁移模式**：
  ```text
  // 服务端：f(request) -> {state, raw, warnings}；无状态、无存储
  // 客户端：
  startCountdown(): interval 1s → if paused||requesting: return
                    countdown-- → if <=0: stop(); callEvolve("").then(startCountdown)
  callEvolve(oracle): requesting=true; setLoading(true)
                      POST /evolve {cfg, creativity, oracle_strength, current_state, user_prompt}
                      on ok: sanitize → previousState=clone(current); current=sanitized; render
                      finally: requesting=false; setLoading(false)
  ```
- **适用边界与代价**：刷新页面即回 `INITIAL_STATE`（`public/index.html:395, 830-834`），无存档/无多端同步/无历史；服务端无法做全局限流、审计或跨用户配额；前端无超时与退避，挂起请求会永久锁死循环（`public/index.html:702, 767, 782`）；多标签页配置共享但世界隔离。合法适合单机自用/MVP，不适合作为持久化在线游戏的服务端骨架。
- **对自研 WorldBox-like 的落点**：保留"服务端=无状态 LLM 网关 + 规范化"的分层（便于替换模型/加配额/加审计）；但把世界状态与循环迁到服务端（或"服务端权威 + 客户端乐观渲染"），并立即加 AbortController 超时（如 20s）、失败指数退避、每用户速率/预算上限与存档快照；调度器仍可沿用"停表→请求→重启表"的简洁状态机。

---

### 精华 5：状态差分渲染——纯数字字典的可感知反馈

- **机制**：每次成功更新前先 `previousState = JSON.parse(JSON.stringify(currentState))`（`public/index.html:755`）；`renderState` 把每个大类画成默认展开的 `<details>`（标题含类名与"N 项"），内部网格逐属性调用 `createCard(key, val, oldVal)`；`createCard` 依据 `oldVal` 判定：`undefined`→`flash-new`（黄色缩放）、`val>oldVal`→`flash-up`（绿色）+ `▲差值`、`val<oldVal`→`flash-down`（红色）+ `▼|差值|`（`public/index.html:590-644`）。所有键与值经 `escapeHtml`（`public/index.html:586-588`）。
- **为什么有效/设计洞察**：在没有事件流、没有历史记录的项目里，差分是把"两次快照"变成玩家可读"变化"的最便宜手段：只保留一个前态对象、一次全量重绘 + CSS 动画。它同时给出方向（升降）与幅度（差值数字），让玩家能把神谕与后果对应起来。
- **可迁移模式**：`renderDiff(prev, next)`：对每个 leaf 计算 `delta = next - prev`，产出 `{kind: new|up|down|same, delta}` 并映射到动画类；key 集合取并集可额外标出"消失"（本项目未做）。
- **适用边界与代价**：看不到被删除的键（只遍历新状态）与语义事件（"旱灾""龙降临"只体现为数值）；一步内剧烈变化时差值数字很大但无因果解释；整体 `grid.innerHTML=""` 全量重绘（`public/index.html:591`）在属性多时成本线性增长；动画不能区分"神谕导致"还是"自然演变"。
- **对自研 WorldBox-like 的落点**：保留差分卡片作为"面板层反馈"，但在其旁加 append-only 事件流（事件带来源=神谕/自发、目标键、delta、叙述），由前端把 delta 归因到事件；重绘改为按 key 局部更新；对"消失键"显示删除淡出。

---

### 精华 6：创造力 = (persona, temperature) 绑定预设 + 自定义世界提示词

- **机制**：`CREATIVITY_PRESETS` 四个条目：`realistic{label:"写实", temperature:0.7}`、`balanced{1.0}`、`fantasy{1.3}`、`chaotic{1.7}`，每个带一大段 persona（风格描述 + 【数值规范】 + 【推演规则】 + 2 段 Few-shot）（`server.js:35-122`）。`getCreativityPreset(key)` 对未知/缺失 key 回退 balanced（`server.js:124-128`）。`creativity==="custom"` 时走 `buildCustomPrompt(custom_prompt)`：把玩家文本放进【自定义世界提示词】块，空文本用兜底句（`server.js:137-150, 306-308`），温度由客户端传并钳到 [0,2] 默认 1.0（`server.js:311-315`）；预设模式显式 temperature 可覆盖预设默认但未钳制（`server.js:316-321`）。前端 `PRESETS`/按钮/自定义温度滑杆与世界提示词文本框（`public/index.html:273-307, 406-411, 439-445`），请求在预设模式不传 temperature（`public/index.html:716`）。测试锁定四预设温度单调递增 `[0.7,1.0,1.3,1.7]` 且每套 persona 都提到 `user_prompt`（`test/server.test.js:312-322`）。
- **为什么有效/设计洞察**：单独调 temperature 只改变采样随机性，不会让世界变成奇幻主题或允许极端跳变；把"主题/数值幅度/可引入新大类"写进 persona 并与温度成套绑定，才能让一个滑杆式的"创造力"真正有三档可感知的世界观。Few-shot 用具体的"输入→输出"示范了期望的数值变化幅度与可新增键的形态，比纯形容词更可执行。custom 模式允许用户用同构文本自造预设（"效果等同预设"，`README.md:48`）。
- **可迁移模式**：
  ```text
  Preset = { key, label, temperature, persona }        // 预设表为权威源
  selectPersona(body): body.creativity==="custom" ? buildCustomPrompt(body.custom_prompt)
                                                   : getPreset(body.creativity).persona
  temperature: custom → clamp(Number(body.temperature ?? 1.0), 0, 2)
               preset → body.temperature ?? preset.temperature   // 自研应同样 clamp
  ```
- **适用边界与代价**：前端 `PRESETS` 与后端 `CREATIVITY_PRESETS` 双写（前端那份 temperature 只用于旧配置迁移，`public/index.html:516-523`），可能漂移；预设模式未钳制温度与 README"0–2"不一致（`server.js:318-320`、`README.md:119`）；Few-shot 示例里的属性名（"食物/粮食产量/科技/农业""灵气浓度"等）会诱导模型键漂移；温度与风格耦合后无法"高奇幻但低随机"式独立调参。
- **对自研 WorldBox-like 的落点**：把"世界动力学预设"独立成**数据文件**（JSON/TS 表，前后端共享）：`{id, label, temperature, rules:{maxDelta, allowNewCategories, tone}, fewShot:[]}`；服务端按预设生成"数值幅度约束/新键策略"等结构化指令并 clamp 所有请求参数；前端只从同一份表渲染按钮。对自定义世界提示词，追加"键必须来自给定词表或显式声明新键"规则以抑制漂移。

---

### 精华 7：神谕强度——把连续滑杆离散成模型可理解的语义档位

- **机制**：`describeOracleStrength(v)`：`null/undefined/""` → `{50,"普通"}`；`Number(v)` 非有限 → 50；四舍五入后钳 [0,100]；`<=25` 微弱（"神谕仅带来细微的影响，世界大体维持原状"）、`<=50` 普通（"明显但克制"）、`<=75` 强烈（"大范围连锁反应"）、否则颠覆（"以压倒性力量重塑世界格局"）（`server.js:156-165`）。仅在 `user_prompt` 非空时以 `神谕强度：${value}/100（${level}）—— ${desc}` 形式拼进 user 消息（`server.js:326-330`）。前端滑杆 min 0 max 100 step 5 默认 50，实时显示「50 · 普通」（`public/index.html:245-246, 448-455`）；`STRENGTH_TIERS` 边界与后端一致（`public/index.html:413-418`）。测试锁定四档边界 25/26/50/51/75/76、-5→0、150→100、49.6→50、空值→50（`test/server.test.js:325-357`）。
- **为什么有效/设计洞察**：LLM 对裸数字"强度=50"的解释方差很大；改写成"普通——神谕带来明显但克制的影响"把控制量翻译成模型训练分布里常见的自然语言量级描述，稳定且可测试。滑杆仍给玩家连续手感，但真正进入 prompt 的是离散档位+说明。边界收入服务端函数而非前端，保证直调 API 与 UI 行为一致。
- **可迁移模式**：
  ```text
  describeStrength(v) -> {value: clamp(round(Number(v)??50),0,100), level, desc}
  tiers: [(-∞,25,"微弱",desc1), (25,50,"普通",desc2), (50,75,"强烈",desc3), (75,∞,"颠覆",desc4)]
  // prompt 注入只在 oracle 存在时发生： "神谕：…\n神谕强度：50/100（普通）—— 神谕带来明显但克制的影响"
  ```
- **适用边界与代价**：仅 4 档，难以表达"对人口强、对环境弱"的定向强度；边界与文案在前端硬编码（`STRENGTH_TIERS` 只有标签无描述），改档位需两端同步；非数值入参回退 50 可能掩盖调用方 bug；强度只进入文字描述，无代码侧的数值变化幅度约束（模型仍可忽略）。
- **对自研 WorldBox-like 的落点**：保留"数值档位→带语义描述文本"的做法，并扩展为结构化档位表（支持定向/范围/副作用说明）；把档位表生成前端与 prompt 文本（单一数据源）；若自研有确定性引擎，把档位同时映射为数值上限（如 微弱=≤5% 变化），让 LLM 描述与规则钳制互相对齐。

---

### 精华 8：三处无版本号的"软迁移"兼容

- **机制**：四个兼容点共同保证"老客户端/老服务端/旧配置"不炸：① 前端 `loadConfig` 遇旧配置（无 `creativity` 但有 `temperature`）按温度差值最近邻映射到预设（`public/index.html:516-523`）；② 服务端 `getCreativityPreset` 对缺失/未知 `creativity` 回退 `balanced`（`server.js:124-128`）；③ 前端 `callEvolve` 判断响应是否含 `state` 键——含则新格式，否则把整个响应当状态（旧后端直接返回状态对象），`README.md:217` 明说兼容旧后端（`public/index.html:742-749`）；④ 服务端 `sanitizeState` 检测到 flat 状态时自动包进 `"世界状态"`，根非法时回退旧状态或默认态（`server.js:231-249`）。
- **为什么有效/设计洞察**：在一个单人快速迭代的小项目里，作者用"猜测旧格式并向下兼容"替代显式 schema 版本与迁移脚本：每个兼容点都遵循"能识别旧形态→无损转换→继续运行"，无需用户清缓存或服务端停机迁移。对公开演示站（README:7-9）尤其重要，因为浏览器缓存旧版配置/旧版前端很常见 [归纳]。
- **可迁移模式**：`readConfig(raw)`：能识别 `creativity` → 直接用；否则用 `temperature` 做到预设表的最近邻；`unwrapResponse(data)`：`"state" in data ? data : {state:data}`；`normalizeRoot(raw, prev)`：flat→包一层、非对象→上一状态。
- **适用边界与代价**：没有 `schemaVersion` 字段、没有集中迁移函数，兼容逻辑散落前后端与多处函数；最近邻映射在预设表变化后会悄悄换世界风格；旧格式兼容路径难以测试（无对应单测，52 个后端用例未覆盖 legacy 响应）；"软迁移"不等于"数据迁移"——世界本身本来就没有持久化，配置迁移是唯一有存量数据的地方。
- **对自研 WorldBox-like 的落点**：若自研要长期在线演化，必须用显式 `schemaVersion` + 迁移器（`migrate(vN→vN+1)`），并对旧格式兼容写测试；30 的"读取端多形态兼容"思路可保留为降级兜底（例如导入/Mod 数据解析），但不应替代版本管理。

---

### 精华 9：无历史的恒定成本上下文——省钱，但失忆且没有时间

- **机制**：每次 `/evolve` 的 `userMessage` 只有可选的「神谕 + 强度」块与 `当前世界状态：\n${JSON.stringify(current_state, null, 2)}`（`server.js:326-331`）；没有 chat history、没有上次响应、没有事件日志、没有 tick 编号/日期/间隔，也没有 `max_tokens`（`server.js:333-346`）。因此单次输入 token 量 ≈ 固定两条 system 消息（`SHARED_CONSTRAINTS` + 一套含 2 个 Few-shot 的 persona，`server.js:12-26, 35-122`）+ 状态字典的 pretty-print，与轮数无关（O(状态键数)）。
- **为什么有效/设计洞察**：这是"用记忆换成本可预测"的极端设计：不管玩家玩第 10 轮还是第 1000 轮，单次请求大小都不随回合累积，不需要摘要/裁剪/向量检索等记忆基础设施，也不需要服务端保存任何对话。"历史"被压缩进当前数值本身，模型只需做 `S_t → S_{t+1}` 的马尔可夫式转移。项目的全部状态共享也只需一个定长 JSON。
- **可迁移模式**：`prompt = [personaSystem, formatContract, "神谕(可选)+强度\n当前世界状态：\n"+pretty(state)]`；若需时间感，加 `tick`/`date`/`dt` 字段但不必加历史；若需因果感，加"最近 N 条事件摘要"的固定预算槽位（O(预算) 而非 O(轮数)）。
- **适用边界与代价**：① 模型无法区分第 1 步与第 1000 步、不知道每步经过多少"年"，"自然演变"缺少时间尺度；② 无法表达跨回合因果链/延迟后果（如"瘟疫下月爆发"）；③ 键无上限时状态本身会膨胀，成本仍可能单调上升；④ 数值水平无法编码"曾经发生过什么"，玩家看不到编年史；⑤ 没有 `max_tokens`/超时，成本与延迟仍不可硬控。对照：29-phos 用 `nation_brief`+`dynamic_brief`+`PendingConsequence` 以固定预算换长期记忆，28 用事件表+观察者投影 [归纳]。
- **对自研 WorldBox-like 的落点**：采用"定长预算上下文"原则：固定槽位 = [风格/规则摘要] + [世界快照] + [最近 K 条重大事件或延迟后果队列] + [当前时间/回合]；用 LLM 定期把事件压成 3–5 条摘要（每 M 回合一次）控制成本；绝不让上下文随轮数线性增长，但必须显式给模型时间与因果线索。

---

### 精华 10：零依赖的解析/规范化回归测试策略（52 例、零 mock、零网络）

- **机制**：`test/server.test.js` 用 `node:test` + `node:assert/strict`，`server.js:423-428` 的 `require.main === module` 守卫让 `require("../server")` 不启动监听，`server.js:430-439` 导出 9 个纯函数供直接测试（`test/server.test.js:1-6`）。10 个 describe、52 个 it 全打在纯逻辑与 HTTP 边界上：`/evolve` 参数校验/CORS/env 回退（`28-92`）、`extractJSON` 4 例（`94-115`）、`normalizeApiUrl` 7 例（`117-148`）、`coerceNumber` 6 例（`150-183`）、`safeNumber` 3 例（`185-201`）、`sanitizeState` 8 例（`203-264`）、`summarizeWarnings` 5 例（`266-291`）、`getCreativityPreset` 5 例（`293-323`）、`describeOracleStrength` 5 例（`325-357`）、`buildCustomPrompt` 4 例（`359-384`）。HTTP 集成不启外部端口：`app.listen(0, done)` + 用 `node:http` 手写 `request(server, method, path, body)` helper（`test/server.test.js:8-37`）。"env 默认值回退"测试不 mock `fetch`：临时设置 `DEFAULT_API_URL=http://localhost:1` 等 env，断言响应 `status !== 400`（即越过了缺参守卫；随后连接拒绝得到非 400 状态），再手动恢复 env（`test/server.test.js:67-91`）。
- **为什么有效/设计洞察**：这份测试选择测"确定性的本地逻辑"，把"LLM 会回什么"交给规范化层吸收——52 例里没有一条依赖模型质量，因此可离线、稳定、快。`listen(0)` + 原生 `http` 让集成测试零测试依赖；`require.main` 守卫是让单文件 Express 应用可测的关键一行。env 回退测试用"连接被拒绝"作为"已越过参数校验"的探针，是零 mock 策略下的务实折中（弱点也明显：200 成功路径完全没有自动测试）。
- **可迁移模式**：
  ```text
  // server.js 尾部
  if (require.main === module) app.listen(PORT, ...)
  module.exports = app; module.exports.extractJSON = extractJSON; ...
  // 测试：node:test，import {describe,it,before,after} from "node:test"
  // 纯函数直测；HTTP 用 app.listen(0) + node:http；env 回退用不可达地址 + 断言非 400
  ```
- **适用边界与代价**：LLM 成功路径（fetch 200→解析→响应）无覆盖，需手工/联调；env 测试改全局 `process.env` 且依赖端口 1 拒绝（环境差异下脆弱）；前端 sanitizer 完全无测试，已与服务端漂移（`server.js:257` vs `public/index.html:576`）；`safeNumber` 的 `fallbackKeys` 分支未被测试（`test/server.test.js:185-201`）。无覆盖率工具、无 CI 配置。
- **对自研 WorldBox-like 的落点**：把"LLM 不可控输出"全部隔离进纯函数并建立同样密集的字节级回归（含 regex 误匹配、围栏大小写、多 JSON 片段、钳制/继承/取整的 warnings）；用依赖注入/可替换 transport（但保持零真实网络）测试 200/502/上游错误三条路径；前后端共享一份 sanitize 模块（或至少同一组测试用例驱动两端），消除双写漂移；把 env/时间等外部依赖改为显式参数注入。

---

## 五大支柱映射（供下游专题聚合）

| 支柱 | 本项目覆盖度 | 对应精华/证据 |
|---|---|---|
| 底层网格/环境物理 | 无（纯数值字典，无地图/物理/元胞） | §3；`public/index.html:391-394` |
| 实体与 AI 调度 | 无实体/NPC；"调度"= 客户端 tick 计时器 + 无状态 LLM 调用 | 精华 4、7；`public/index.html:773-817` |
| 宏观历史演化 | 无历史/无事件/无时间；历史隐在数值中 | 精华 9；`server.js:326-331` |
| 数据驱动/存档/Mod | 无存档/无 Mod；仅配置 localStorage + 代码内预设表 | 精华 6、8；`public/index.html:483-495` |
| 性能与并行 | 本地无瓶颈；瓶颈在 LLM 延迟/成本与无超时保护 | §8、§12；`server.js:333-356` |
