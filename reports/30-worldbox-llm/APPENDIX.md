# 30-worldbox-llm 详实附录（APPENDIX）

> 配套主报告 `REPORT.md`。所有锚点来自 `repos/30-worldbox-llm`（`server.js` 439 行、`public/index.html` 838 行、`test/server.test.js` 384 行、`README.md` 252 行、`package.json` 18 行、`.env.example` 8 行）；未运行代码。

## A. 核心数据结构字段表

### A.1 WorldState（世界状态）——`server.js:16-23, 228-272`；`public/index.html:391-418, 560-583`

| 字段/层级 | 类型 | 语义 | 布局/容器 | 约束与兜底 |
|---|---|---|---|---|
| `<category>` 顶层键 | string（自由中文文本） | 世界域分组（"自然生态""人类社会""魔法""宇宙"…） | JS 普通对象（动态字符串键） | 非对象根→用旧态或 `{"世界状态":{"稳定性":100}}`（`server.js:231-235`）；flat 输入→包到 `"世界状态"`（`server.js:242-249`） |
| `<attribute>` 二层键 | string（自由文本） | 指标名（"树木""人口""灵气浓度"…） | JS 普通对象 | 键集合完全由 LLM 输出决定，无注册表/别名/单位 |
| `<value>` 叶子 | number（整数） | 指标当前值 | 数值 | `coerceNumber` 后 `Math.round(Math.max(0, Math.min(1000000, n)))`（`server.js:206, 210`）；无效→旧值→0（`server.js:209-218`） |
| 标量大类归一 | object | 大类值不是对象时的输出 | `{ "数值": number }`（仅服务端） | `server.js:254-259`；客户端写标量（`public/index.html:575-577`）→ 已漂移 |
| 默认兜底态 | object | 根非法且无旧态 | `{ "世界状态": { "稳定性": 100 } }` | `server.js:234`；客户端同 `public/index.html:562` |
| 叶子被对象/数组污染 | number | 对象/数组/`null` 当值 | 强制降为数值 | `coerceNumber` 对 object/array/null 返回 undefined（`server.js:182-196`）→ 继承旧值→0 |
| 缺失键（新输出未含） | — | 全量替换语义：键直接消失 | — | `sanitizeState` 只遍历新输出键（`server.js:253-270`），不 merge 旧态键 |

**不变量清单（`sanitizeState` 返回后）**：① 根为普通对象；② 恰两层（大类→属性→数值）；③ 叶子为有限整数且 ∈[0, 1_000_000]；④ 可 `JSON.stringify` 并直接用于前端渲染与下一轮 prompt（`server.js:222-227`；`README.md:203`）。

### A.2 HTTP 接口模型——`server.js:286-390`

请求体（`public/index.html:711-721`；服务端解构 `server.js:288-291, 324`）：

| 字段 | 类型 | 必填 | 缺省/回退 | 锚点 |
|---|---|---|---|---|
| `apiUrl` | string | 条件 | `process.env.DEFAULT_API_URL` | `server.js:288` |
| `apiKey` | string | 条件 | `process.env.DEFAULT_API_KEY` | `server.js:289` |
| `model` | string | 条件 | `process.env.DEFAULT_MODEL` | `server.js:290` |
| `current_state` | object | 是 | —（缺失→400） | `server.js:291, 293-295` |
| `user_prompt` | string | 否 | `""` / undefined（=自然演变） | `server.js:327`；`public/index.html:720` |
| `oracle_strength` | number | 否 | 50（普通） | `server.js:156-157, 324` |
| `creativity` | string | 否 | `balanced` | `server.js:124-128, 306-307` |
| `temperature` | number | 否 | custom→1.0；preset→预设表值 | `server.js:310-321` |
| `custom_prompt` | string | 否 | 空→兜底句 | `server.js:137-142, 308` |

响应体（成功 200）：`{ state: WorldState, raw: string, warnings: string[] }`（`server.js:382-386`）。

| 状态码 | 触发 | 响应体 | 锚点 |
|---|---|---|---|
| 400 | 缺 apiUrl/apiKey/model/current_state | `{error:"Missing required fields…"}` | `server.js:293-295` |
| 400 | `normalizeApiUrl` 抛错（URL 非法） | `{error:"Invalid API URL…"}` | `server.js:297-302` |
| 上游非 2xx | LLM API 返回错误 | 透传状态码 + `{error:"LLM API error: …"}` | `server.js:358-361` |
| 502 | LLM 响应无 content | `{error:"No content in LLM response"}` | `server.js:366-368` |
| 502 | `extractJSON` 抛错 | `{error:"LLM returned invalid JSON", raw}` | `server.js:371-375` |
| 500 | fetch 异常等（catch） | `{error: err.message}` | `server.js:387-389` |

### A.3 预设与强度结构——`server.js:35-165`；`public/index.html:406-418`

| 结构 | 字段 | 类型 | 说明 |
|---|---|---|---|
| `CREATIVITY_PRESETS[key]` | `label` | string | 中文名（写实/均衡/奇幻/疯狂） |
| | `temperature` | number | 0.7 / 1.0 / 1.3 / 1.7 |
| | `persona` | string | 多段中文 system 提示（风格+数值规范+推演规则+2 段 Few-shot） |
| `STRENGTH_TIERS[i]`（前端） | `max`, `label` | number, string | 25→微弱、50→普通、75→强烈、100→颠覆（`public/index.html:413-418`） |
| `describeOracleStrength(v)`（后端） | `value`, `level`, `desc` | number, string, string | 四档：≤25 微弱 / ≤50 普通 / ≤75 强烈 / >75 颠覆（`server.js:156-165`） |
| `PRESETS[key]`（前端副本） | `label`, `temperature` | string, number | 仅用于旧配置最近邻迁移（`public/index.html:406-411, 516-523`） |

### A.4 前端内存态与持久化——`public/index.html:391-404, 458-495`

| 变量/键 | 类型 | 语义 | 位置 |
|---|---|---|---|
| `INITIAL_STATE` | object | `{"自然生态":{"树木":125,"环境质量":100},"人类社会":{"人口":50}}` | `public/index.html:391-394` |
| `currentState` | object | 当前世界状态（仅内存） | `public/index.html:395` |
| `previousState` | object | 上一状态，仅用于差分渲染 | `public/index.html:396, 755` |
| `paused` | boolean | 暂停倒计时（不取消在途请求） | `public/index.html:397, 796-800` |
| `countdown` | number | 剩余秒数 | `public/index.html:398, 779-785` |
| `tickTimer` | timerId\|null | `setInterval` 句柄 | `public/index.html:399, 781, 792` |
| `requesting` | boolean | 请求互斥锁 | `public/index.html:400, 702, 767, 782` |
| `creativity` | string | 当前预设 key 或 `"custom"` | `public/index.html:401, 422` |
| `customTemp` / `customPromptText` | number / string | 自定义模式参数 | `public/index.html:402-403, 439-445` |
| `tickCount` | number | 仅 UI 显示，不发往服务端 | `public/index.html:404, 757-758` |
| `localStorage["worldbox_cfg"]` | JSON | `{apiUrl, apiKey, model, tick, creativity, customTemp?, customPrompt?, strength}` | `public/index.html:483-495` |
| `localStorage["worldbox_theme"]` | string | `"dark"` / `"light"` | `public/index.html:458-467` |

## B. 关键常量与参数表

| 名称 | 值 | 位置 | 作用/备注 |
|---|---|---|---|
| 属性数值范围 | 0 – 1,000,000（整数） | `server.js:23, 206, 210` | 唯一硬数值约束 |
| 嵌套深度上限 | 2 层 `{大类:{属性:数值}}` | `server.js:18` | 契约文本约束；`sanitizeState` 结构实现 |
| 默认世界 | `{"世界状态":{"稳定性":100}}` | `server.js:234`；`public/index.html:562` | 根非法且无旧态兜底 |
| 初始世界 | 树木 125、环境质量 100、人口 50 | `public/index.html:391-394` | 前端硬编码 |
| 预设温度 | 0.7 / 1.0 / 1.3 / 1.7 | `server.js:37, 60, 81, 103` | realistic / balanced / fantasy / chaotic |
| 自定义温度 | 0–2，step 0.1，默认 1.0 | `server.js:311-315`；`public/index.html:300` | 仅 custom 模式发送 |
| 神谕强度 | 0–100，step 5，默认 50 | `public/index.html:245, 700`；`server.js:157` | 档位边界 25/50/75 |
| Tick 间隔 | 默认 10 秒（合法最小 1） | `public/index.html:342, 504, 773-776` | 只在下次 `startCountdown` 生效 |
| 倒计时步长 | 1000 ms | `public/index.html:781` | `setInterval` |
| 输入框最大高度 | 120 px | `public/index.html:240-241, 826` | 神谕 textarea 自动增高 |
| 日志显示上限 | 仅最近 1 条（cleaned/raw） | `public/index.html:648, 661-664` | `lastLog` 覆盖式 |
| 告警显示 | warnings 非空才显示 | `public/index.html:669-681` | 黄色告警条 |
| 服务端端口 | `process.env.PORT || 3000` | `server.js:424` | — |
| 默认环境变量 | `DEFAULT_API_URL/KEY/MODEL` | `server.js:288-290`；`.env.example:6-8` | 请求体值优先 |
| 响应格式参数 | `response_format: {type:"json_object"}` | `server.js:343` | 无 `max_tokens`、无 `timeout` |
| 模型请求字段 | model/messages/response_format/temperature | `server.js:333-346` | 仅此四项 |
| HTTP 状态码 | 400 / 500 / 502 / 透传 | `server.js:293-302, 358-375, 387-389` | 见 A.2 |
| Express JSON 体上限 | 默认 100KB | Express 默认值 [推断] | 未显式配置（`server.js:9`） |
| 可执行文件行数 | server.js 439；index.html 838；test 384 | `wc -l` | 总计 1,661 行 |

## C. 核心算法伪代码/公式

### C.1 值规范化 `coerceNumber` + `safeNumber`（`server.js:182-219`）

```text
coerceNumber(value):
  if typeof value == "number": return isFinite(value) ? value : undefined
  if typeof value == "string":
    t = trim(value); if t == "": return undefined
    cleaned = t.replace(/,/g, "").replace(/[ \t]/g, "")
    n = Number(cleaned); return isFinite(n) ? n : undefined
  if typeof value == "boolean": return value ? 1 : 0
  return undefined

safeNumber(value, prevValue, fallbackKeys?):
  n = coerceNumber(value)
  if n != undefined: return round(clamp(n, 0, 1_000_000))
  p = coerceNumber(prevValue)
  if p != undefined: return round(clamp(p, 0, 1_000_000))
  if fallbackKeys is object:                     // 注意：生产调用从不传此参数 → 死分支
    for k in keys(fallbackKeys):
      f = coerceNumber(fallbackKeys[k]); if f != undefined: return round(clamp(f, 0, 1e6))
  return 0
```

注：`Number("0x10")=16`、`Number("1e3")=1000` 会被当作合法数字；带单位字符串（"100棵"）返回 undefined（`server.js:186-193`）。

### C.2 结构归一 `sanitizeState(state, prevState)`（`server.js:228-272`）

```text
sanitizeState(state, prevState):
  if !state or typeof state != "object" or isArray(state):
      if prevState and !isArray(prevState): return sanitizeState(prevState, null)
      return { "世界状态": { "稳定性": 100 } }
  prev = plainObject(prevState) ? prevState : {}
  isNested = any(v in values(state): typeof v == "object" and v != null and !isArray(v))
  if !isNested:                                   // flat 状态
      flat = {}
      for (attr, val) in entries(state): flat[attr] = safeNumber(val, prev[attr])
      return { "世界状态": flat }
  out = {}
  for (category, rawVal) in entries(state):
      if rawVal == null or typeof rawVal != "object" or isArray(rawVal):
          n = safeNumber(rawVal, (plainObject(prev[category]) ? prev[category] : undefined))
          out[category] = { "数值": n }            // 客户端版本：out[category] = safeNumber(...)（不包对象）
          continue
      prevCat = plainObject(prev[category]) ? prev[category] : {}
      catObj = {}
      for (attr, attrVal) in entries(rawVal):
          catObj[attr] = (typeof attrVal == "object" && attrVal != null)
                         ? safeNumber(attrVal, prevCat[attr])   // 对象/数组塌缩为数值
                         : safeNumber(attrVal, prevCat[attr])
      out[category] = catObj
  return out
```

嵌套判定陷阱：若所有大类值都是标量/数组（如 `{"生态":[1,2]}`），`isNested=false` → 走 flat 分支（`{"世界状态":{"生态":0}}`）[推断自 `server.js:240-249`]。

### C.3 告警汇总 `summarizeWarnings(raw, sanitized)`（`server.js:392-421`）

```text
summarizeWarnings(raw, sanitized):
  warnings = []
  if !raw or typeof raw != "object" or isArray(raw):
      warnings.push("LLM 输出不是有效的嵌套对象，已使用上一状态或默认值重建"); return warnings
  visit(node, path):
    if !node or typeof node != "object" or isArray(node): return
    for (k, v) in entries(node):
      if v == null or typeof v != "object":
          if typeof v == "string" and v.trim() != "" and isNaN(Number(v.replace(/,/g,"").trim())):
              warnings.push(`属性 "${path}${k}" 收到非数值内容 "${v}"，已被忽略/重置为 0`)
          else if typeof v == "boolean":
              warnings.push(`属性 "${path}${k}" 收到布尔值，已转为 0/1`)
      else if !isArray(v): visit(v, path + k + ".")
      else: warnings.push(`属性 "${path}${k}" 收到数组，已重置`)
  visit(raw, "")
  return warnings
```

未覆盖：数值越界钳制、小数取整、数字字符串转数字、对象/数组叶子、缺失键、新键。

### C.4 三级 JSON 提取 `extractJSON(text)`（`server.js:167-176`）

```text
extractJSON(text):
  m = /```json([\s\S]*?)```/.exec(text)
  if m: return JSON.parse(m[1].trim())
  m = /\{[\s\S]*\}/.exec(text)        // 贪婪：首 { 到末 }
  if m: return JSON.parse(m[0])
  return JSON.parse(text)
```

### C.5 神谕强度分档 `describeOracleStrength(v)`（`server.js:156-165`）

```text
if v == null or v == "": return {value:50, level:"普通", desc:"神谕带来明显但克制的影响"}
n = Number(v); if !isFinite(n): n = 50
n = max(0, min(100, round(n)))
if n <= 25: {n, "微弱", "神谕仅带来细微的影响，世界大体维持原状"}
if n <= 50: {n, "普通", "神谕带来明显但克制的影响"}
if n <= 75: {n, "强烈", "神谕引发大范围的连锁反应，世界显著改变"}
else:       {n, "颠覆", "神谕以压倒性的力量重塑世界格局，天地为之剧变"}
```

### C.6 API 地址归一 `normalizeApiUrl(rawUrl)`（`server.js:274-284`）

```text
url = trim(rawUrl).replace(/\/+$/, "")
validate via new URL(url) else throw "Invalid API URL format"
if url endsWith "/v1/chat/completions": return url
if url endsWith "/v1": return url + "/chat/completions"
return url + "/v1/chat/completions"
```

### C.7 客户端倒计时循环（`public/index.html:773-790`）

```text
getTickSeconds(): v = parseInt(cfgTick.value,10); return (v && v>0) ? v : 10
startCountdown():
  stopCountdown(); countdown = getTickSeconds(); cdDisplay = countdown + "s"
  tickTimer = setInterval(1000ms):
    if paused or requesting: return
    countdown--; cdDisplay = max(countdown,0) + "s"
    if countdown <= 0: stopCountdown(); callEvolve("").then(() => startCountdown())
```

## D. 端到端调用链

### D.1 链 A：定时 Tick 自动演变（无神谕）→ 状态落地与差分渲染

1. `public/index.html:830-834`（初始化）：`loadConfig()` → `setLogMode("cleaned")` → `previousState={}` → `renderState()` → `startCountdown()`。
2. `public/index.html:777-790`：`setInterval` 每秒递减；`countdown<=0` 时 `stopCountdown()` → `callEvolve("")`。
3. `public/index.html:696-703`：`requesting=true`；`setLoading(true,"🔄 正在推演世界…")`（禁用按钮、显示 spinner，`688-693`）。
4. `public/index.html:705-722`：`backendUrl = location.origin + "/evolve"`；`fetch POST`，body 含 `apiUrl/apiKey/model/creativity/temperature?/custom_prompt?/oracle_strength/current_state/user_prompt:""`。
5. `server.js:288-295`：`apiUrl/apiKey/model` 取请求值或 `process.env.DEFAULT_*`；缺任一或 `current_state` → 400。
6. `server.js:297-302`：`normalizeApiUrl(apiUrl)` 补全 `/v1/chat/completions`；非法 → 400。
7. `server.js:306-321`：`creativity` 选 preset/custom；`temperature` 生效（custom 钳 [0,2]；preset 缺省用预设值）。
8. `server.js:324-331`：`strength = describeOracleStrength(body.oracle_strength)`；`userMessage = "当前世界状态：\n" + JSON.stringify(current_state, null, 2)`。
9. `server.js:333-346`：`messages=[system(persona), system(SHARED_CONSTRAINTS), user(userMessage)]`；`response_format={type:"json_object"}`；`temperature=effectiveTemperature`。
10. `server.js:349-356`：`fetch(endpoint,{POST, Authorization: Bearer apiKey, body: JSON.stringify(payload)})`。
11. `server.js:358-361`：非 2xx → `res.status(response.status).json({error:"LLM API error: "+text})`。
12. `server.js:363-368`：`data.choices?.[0]?.message?.content`；无 → 502。
13. `server.js:370-375`：`extractJSON(content)`；抛错 → 502 `{error, raw}`。
14. `server.js:380-386`：`sanitizeState(newState, current_state)` → `summarizeWarnings(newState, sanitized)` → `res.json({state, raw, warnings})`。
15. `public/index.html:724-749`：`resp.text()` → `JSON.parse`；`!resp.ok` → 日志+状态栏+`return false`；成功则识别 `{state,raw,warnings}` 或旧裸状态。
16. `public/index.html:751-759`：`sanitizeState(cleanedState, currentState)` → `appendDebugLog/showWarnings` → `previousState=clone(currentState)` → `currentState=sanitized` → `tickCount++` → `renderState()`（差分动画 `590-644`）。
17. `public/index.html:766-769`：`finally` 置 `requesting=false`、`setLoading(false)`；`.then(()=>startCountdown())` 重启计时（`787`）。

### D.2 链 B：玩家发送神谕（含强度）

`btnOracle` 点击或 Enter（`public/index.html:809-823`）→ 空文本/`requesting` 则忽略 → 清空输入框 → `stopCountdown()` → `callEvolve(text)`（`696-770`，body `user_prompt:text`、`oracle_strength:Number(strengthSlider.value)`）→ 服务端 `server.js:324-331`：`userMessage = "神谕：" + user_prompt + "\n神谕强度：" + value + "/100（" + level + "）—— " + desc + "\n当前世界状态：\n" + pretty(state)` → 其余同链 A → `startCountdown()`。状态栏显示 `"⚡ 神谕已生效 — <时间>"`（`public/index.html:760`）。

### D.3 链 C：失败路径（错误响应/非 JSON/网络异常）

- 非 JSON 响应体：`public/index.html:726-733` 切到 raw 标签页写 `{raw_response: raw}`，状态栏红字「响应解析失败」，`return false` → `finally` 释放锁 → `.then` 重启倒计时重试（`787`）。
- HTTP 非 2xx：`public/index.html:735-740` 写 `{http_status, body}`，显示 `data.error` 或 `HTTP <status>`，状态不变。
- 网络异常（fetch reject）：`public/index.html:762-765` 写 `{error: err.message}`，显示「网络错误」，状态不变；`finally` 释放锁。
- 后端：上游非 2xx 透传（`server.js:358-361`）；无 content → 502（`366-368`）；解析失败 → 502+raw（`371-375`）；fetch 异常 → 500（`387-389`）。

## E. 证据锚点索引（≥30 条，逐条真实）

| # | 符号/事实 | 路径:行号 |
|---|---|---|
| 1 | `dotenv.config()` | `server.js:1` |
| 2 | `app.use(cors()); app.use(express.json()); app.use(express.static(...))` | `server.js:8-10` |
| 3 | `SHARED_CONSTRAINTS` 两层嵌套/禁数组null布尔/整数范围 | `server.js:12-26` |
| 4 | `CREATIVITY_PRESETS` 四预设定义 | `server.js:35-122` |
| 5 | 预设温度 0.7 / 1.0 / 1.3 / 1.7 | `server.js:37, 60, 81, 103` |
| 6 | `getCreativityPreset` 未知回退 balanced | `server.js:124-128` |
| 7 | `buildCustomPrompt` 内容/格式分离注释与兜底句 | `server.js:130-150` |
| 8 | `describeOracleStrength` 四档边界与描述 | `server.js:156-165` |
| 9 | `extractJSON` 围栏→花括号→直解析 + 过期 `&#44;` 注释 | `server.js:167-176` |
| 10 | `coerceNumber` 字符串/布尔/对象处理 | `server.js:182-196` |
| 11 | `safeNumber` 钳制 [0,1e6]、继承旧值、死参数 `fallbackKeys` | `server.js:202-219` |
| 12 | `sanitizeState` 根兜底 `{"世界状态":{"稳定性":100}}` | `server.js:231-235` |
| 13 | `sanitizeState` flat 检测与包装 | `server.js:240-249` |
| 14 | `sanitizeState` 标量大类包 `{数值:n}` | `server.js:254-259` |
| 15 | `sanitizeState` 只遍历新输出键（全量替换） | `server.js:253-270` |
| 16 | `normalizeApiUrl` 三分支 | `server.js:274-284` |
| 17 | `app.post("/evolve")` 入口 | `server.js:286` |
| 18 | Env 默认凭据回退与 400 守卫 | `server.js:288-295` |
| 19 | custom 温度钳 [0,2] vs preset 不钳制 | `server.js:310-321` |
| 20 | `userMessage` 模板（神谕+强度+状态 JSON） | `server.js:326-331` |
| 21 | `payload.messages` 双 system + `response_format` | `server.js:333-344` |
| 22 | `fetch` 调用（Bearer apiKey） | `server.js:349-356` |
| 23 | 上游非 2xx 透传 | `server.js:358-361` |
| 24 | 无 content → 502；非法 JSON → 502+raw | `server.js:366-375` |
| 25 | 响应 `{state, raw, warnings}` | `server.js:380-386` |
| 26 | `summarizeWarnings` 类型扫描与文案 | `server.js:392-421` |
| 27 | `require.main === module` 守卫 + 导出 9 个符号 | `server.js:423-439` |
| 28 | `INITIAL_STATE` 三数字 | `public/index.html:391-394` |
| 29 | 前端内存态 `currentState/previousState/paused/countdown/requesting/…` | `public/index.html:395-404` |
| 30 | 前端 `PRESETS` 副本与 `STRENGTH_TIERS` | `public/index.html:406-418` |
| 31 | `setPreset` 切换按钮/胶囊/自定义面板显隐 | `public/index.html:420-430` |
| 32 | 预设胶囊点击打开设置弹窗 | `public/index.html:210, 435-437` |
| 33 | `saveConfig` 写 `localStorage["worldbox_cfg"]`（含 apiKey） | `public/index.html:483-495` |
| 34 | `loadConfig` legacy `temperature`→最近邻预设 | `public/index.html:497-536`（`516-523`） |
| 35 | 客户端镜像 `coerceNumber/safeNumber/isNestedState/sanitizeState` | `public/index.html:539-583` |
| 36 | 客户端标量大类直接写标量（与服务端不一致） | `public/index.html:575-577` 对照 `server.js:257` |
| 37 | `renderState` 清空重绘、`<details>` 分类 | `public/index.html:590-628` |
| 38 | `createCard` 差分（flash-new/up/down + ▲▼） | `public/index.html:630-644` |
| 39 | 日志双标签 `lastLog` 单条覆盖 | `public/index.html:647-666` |
| 40 | `showWarnings` 告警条 | `public/index.html:669-681` |
| 41 | `callEvolve` 与 `backendUrl`（`file://` 判断） | `public/index.html:696-722`（`705`） |
| 42 | 响应非 JSON / HTTP 错误 / legacy 裸状态兼容 | `public/index.html:724-749` |
| 43 | 状态替换顺序（clone→替换→tickCount++→render） | `public/index.html:751-759` |
| 44 | `finally` 释放 `requesting` 与按钮 | `public/index.html:766-769` |
| 45 | `getTickSeconds/startCountdown/stopCountdown` | `public/index.html:773-793` |
| 46 | 暂停/立即演变/神谕发送三入口 | `public/index.html:796-823` |
| 47 | 初始化 `loadConfig→renderState→startCountdown` | `public/index.html:830-834` |
| 48 | 测试 `request` helper + `app.listen(0)` | `test/server.test.js:8-37` |
| 49 | `/evolve` 5 例（缺参/空体/CORS/坏 URL/env 回退） | `test/server.test.js:28-92` |
| 50 | env 回退用 `http://localhost:1` 且断言 `!== 400` | `test/server.test.js:67-91` |
| 51 | `extractJSON` 4 例、`normalizeApiUrl` 7 例 | `test/server.test.js:94-148` |
| 52 | `coerceNumber` 6 例、`safeNumber` 3 例 | `test/server.test.js:150-201` |
| 53 | `sanitizeState` 8 例、`summarizeWarnings` 5 例 | `test/server.test.js:203-291` |
| 54 | 预设温度单调 `[0.7,1.0,1.3,1.7]` + persona 含 `user_prompt` | `test/server.test.js:312-322` |
| 55 | `describeOracleStrength` 边界/取整/空值 5 例 | `test/server.test.js:325-357` |
| 56 | `buildCustomPrompt` 隔离断言（不含格式细则） | `test/server.test.js:370-378` |
| 57 | README 功能特性（双重校验/JSON Schema/few-shot/隔离/URL） | `README.md:37-55` |
| 58 | README 称温度 0–2；服务端配置"受信任用户" | `README.md:119, 133` |
| 59 | README API 文档（请求字段/响应/错误码/旧后端兼容） | `README.md:171-217` |
| 60 | 依赖与脚本（express/cors/dotenv；start/test；engines ≥18） | `package.json:6-17` |
| 61 | 服务端默认配置模板 | `.env.example:6-8` |
| 62 | 页脚 © 2026 HaveCake / GPL-3.0 | `public/index.html:323`；`README.md:251-253` |

## F. 项目专有术语/枚举速查

| 术语/枚举 | 含义 | 取值 | 锚点 |
|---|---|---|---|
| 大类（category） | 世界状态顶层分组键 | 自由文本（示例：自然生态/人类社会/科技文明/魔法/宇宙/异世界/末世/龙族） | `server.js:16, 52, 95, 117` |
| 属性（attribute） | 第二层指标键 | 自由文本（树木/环境质量/人口/食物/科技/灵气浓度/废土程度…） | `server.js:52, 73, 95, 117` |
| 神谕（oracle / user_prompt） | 玩家自然语言指令；空=自然演变 | 任意文本 | `server.js:327`；`public/index.html:240` |
| 神谕强度（oracle_strength） | 神谕影响幅度档位 | 微弱(≤25)/普通(≤50)/强烈(≤75)/颠覆(>75)，默认 50 | `server.js:156-165` |
| 创造力（creativity） | 世界演化风格预设或自定义 | `realistic` / `balanced` / `fantasy` / `chaotic` / `custom` | `server.js:35-122, 306` |
| 预设标签 | 中文显示名 | 写实 / 均衡 / 奇幻 / 疯狂 / 自定义 | `server.js:37, 60, 81, 103`；`public/index.html:423` |
| 世界提示词（custom_prompt） | 自定义模式下的世界风格 system 文本 | 任意文本，空则兜底句 | `server.js:137-150, 142` |
| Tick / 倒计时 | 客户端自动演变间隔 | 秒，默认 10 | `public/index.html:773-790` |
| 规范化（sanitize） | 把任意 LLM 输出归一为合法世界态 | `sanitizeState`（前后端各一份） | `server.js:228-272`；`public/index.html:560-583` |
| 告警（warnings） | 规范化问题说明数组 | string[] | `server.js:392-421`；`public/index.html:669-681` |
| raw | LLM 原始返回文本 | string | `server.js:384` |
| 运行日志「规范化 / 原始输出」 | 最近一次响应两种视图 | 两个 tab | `public/index.html:310-318, 647-666` |
| 平面态（flat） | 一层 `{属性:值}` 的旧/漂移格式 | 自动包到"世界状态" | `server.js:242-249` |
| legacy 兼容 | 旧配置/旧后端响应兼容路径 | `cfg.temperature` 最近邻；无 `state` 键视为裸状态 | `public/index.html:516-523, 742-749` |
| `DEFAULT_API_*` | 服务端 `.env` 默认凭据 | URL/KEY/MODEL | `server.js:288-290`；`.env.example:6-8` |

## G. 未验证项与待核验清单

| # | 未验证/待核验项 | 原因/方式 | 影响判断 |
|---|---|---|---|
| 1 | 52 个测试是否全部通过 | 按任务纪律未运行 `npm test` | 测试断言按源码逐行核对，通过性未实测 |
| 2 | `/evolve` 成功路径（fetch 200）端到端 | 未联网、无 LLM Key | 只能静态核对；成功路径无自动测试 |
| 3 | `response_format: json_object` 在不支持该参数的端点（部分 Ollama/本地服务）上的行为 | 未实际调用 | README「兼容任意 OpenAI 兼容接口」「支持 Ollama」可能不成立 [推断] |
| 4 | Azure OpenAI 风格 URL（带 `?api-version=`）经 `normalizeApiUrl` 的结果 | 静态推断会错误追加 `/v1/chat/completions` | 兼容性缺口 [推断] |
| 5 | `location.origin` 在 `file://` 下为 `"null"` 导致 `backendUrl` 失效 | 浏览器规范推断，未实测 | 双击打开 HTML 不可用 [推断] |
| 6 | 贪婪正则 `/\{[\s\S]*\}/` 在含多个花括号片段时的失败率 | 未用真实模型输出压测 | 502 风险 [推断] |
| 7 | LLM 长期推演下键漂移/键膨胀速率、token 增长曲线 | 未运行多轮 | 成本与一致性的核心未知量 |
| 8 | 无超时挂起行为（`requesting` 锁死循环） | 未模拟慢/挂起服务 | 循环停摆 [推断] |
| 9 | `body.apiUrl` 非字符串等畸形请求体导致的 500 | 未发实际请求 | Express 默认错误处理 [推断] |
| 10 | Express 默认 JSON 体上限 100KB | 未实测，基于 Express 默认值 | 状态超大时可能 413 [推断] |
| 11 | 安全面：`DEFAULT_API_KEY` 被公共实例借用、localStorage 明文 Key | 代码静态事实；未做渗透测试 | 部署前必须处理 |
| 12 | 4 张 README 截图内容（home/custom-creativity/custom-world/settings-modal） | 未打开图片 | 不影响代码结论 |
| 13 | 浅克隆之前的提交历史与是否有过存档/历史模块 | `.git/shallow`，仅 1 提交 | 演进史不可考 |
| 14 | 28/29 对照的源码级细节 | 仅读取其 `SUMMARY.md` 报告工件，未重读源码仓库 | 对照属模式层面 [归纳] |
| 15 | `LICENSE` / `package-lock.json` 逐行内容 | 仅统计行数/头部 | 依赖锁版本未核 |

## H. 白话解读与施工提示（给自研团队）

1. **这个项目到底做了什么**：它把"上帝模拟器"做成了三段式最简闭环——浏览器里一个数字字典 + 一个倒计时；后端一个接口把「字典 + 玩家一句话 + 风格设定」拼成提示词发给大模型；模型回一份新字典，前后端各自"洗一遍"后画成卡片。没有地图、没有小人、没有规则引擎、没有存档，所有"世界演化"都由模型自由发挥，代码只负责不让脏输出把页面弄崩。
2. **为什么值得读**：它的价值不在模拟深度（几乎没有），而在把"LLM 直接当状态转移函数"这条最激进路线的**工程边界**做清楚了：哪些不变量必须由代码守住（两层嵌套、有限整数、根对象）、哪些只能交给提示词（风格、幅度、主题）、哪些必须显式暴露给调试者（warnings 与 raw）。这正好是 28/29 两个更重的项目没有走的那一端。
3. **最小抄法（半天工作量）**：照抄 `SHARED_CONSTRAINTS` 的契约结构 + `sanitizeState/safeNumber/coerceNumber` 三函数 + `buildCustomPrompt` 的双消息隔离 + 前端的 `setInterval` 倒计时与 `requesting` 互斥 + `renderState/createCard` 差分卡片。做完就有一个不崩的 LLM 文字世界原型。
4. **别照抄的五处**：不要没有 `AbortController` 超时；不要没有 `max_tokens`；不要把 API Key 存在 localStorage 后原样透传；不要开放无鉴权的 `/evolve` 却配 `DEFAULT_API_KEY`；不要让前后端各写一份规范化逻辑。
5. **先补的三件事（按收益排序）**：① 把世界状态与历史迁到服务端（至少每 tick 快照落盘，可用 localStorage + 导出导入过渡）；② 给 `userMessage` 加 `tick`、时间步长与最近 K 条事件/延迟后果摘要，让"时间"和"因果"进入模型视野；③ 把"开放键"收成"受控键表 + 允许显式声明新键 + 别名归一"。
6. **测试怎么补**：现有 52 例只覆盖纯函数与参数校验，缺 200 成功路径、502 上游错误、legacy 响应分支、前端 sanitizer 一致性。建议用可注入的 transport 替身跑成功/失败/超时/非法 JSON 四类用例，并用同一组样例同时喂给服务端与前端 sanitizer 断言输出一致（当前已漂移，见主报告 §12.5）。
7. **成本预算怎么估**：每 tick 一次调用，单次输入 ≈ 两条 system 文本（约 2–4KB 中文，取决于预设）+ 状态 JSON（随键数增长），输出 = 一份完整新状态 JSON。若每分钟一次 tick、一天 1440 次调用，长期成本取决于所选模型单价与状态键数；无 `max_tokens` 时最坏情况由模型自行停笔决定，这是自研必须加硬上限的地方。
8. **与 28/29 的分工**：把 30 当"最薄可运行核"与"容错/提示词隔离的参考实现"；把 29 当"LLM 增量 + 双层钳制 + 延迟后果 + 记忆摘要"的中间形态；把 28 当"规则裁决 + 事件表 + 存档"的完整形态。自研若目标是 WorldBox 式有实体、有地图、有历史的游戏，30 只能当外壳起点，核心必须来自 28/29 那一端的设计。
