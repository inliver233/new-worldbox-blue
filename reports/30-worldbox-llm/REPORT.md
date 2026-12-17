# 30-worldbox-llm 深度调研报告：HaveCake/worldbox

> 调研对象：`repos/30-worldbox-llm`（只读源码，未运行仓库代码与 LLM）。文中 `server.js` / `public/index.html` / `test/server.test.js` 均指该仓库根下对应文件；`路径:行号` 为 2026-12-17 快照行号。

## 0. 元信息与仓库速览

- 项目：HaveCake/worldbox（README 标题「🌍 WorldBox — 上帝模拟器」，`package.json:4` 自述「上帝模拟器 (God Simulator) - 极简文字游戏 MVP 后端」）
- 仓库 URL：https://github.com/HaveCake/worldbox ；本地路径：`repos/30-worldbox-llm`
- commit：`3d3c6916ea2a7ebdbaaaee5d90b145fe888ac742`（2026-08-29T14:44:55Z，`fix: hide custom-creativity panel unless 自定义 selected & polish mobile layout`）。本地存在 `.git/shallow`（浅克隆），历史只见 1 个提交；README 记录了多轮功能叠加（预设、自定义创造力、神谕强度、双 System 消息隔离、移动端适配），说明真实演进史更长 [推断]。
- 许可证：GPL-3.0（`LICENSE` 674 行；页脚 `public/index.html:323` 标 © 2026 HaveCake）
- 规模：非 `.git` 文件 13 个：代码/测试 3 个文件共 1,661 行（`server.js` 439 行、`public/index.html` 838 行、`test/server.test.js` 384 行），文档 `README.md` 252 行，`package.json` 18 行、`.env.example` 8 行、`.gitignore` 4 行、`LICENSE` 674 行、`package-lock.json` 870 行、`docs/screenshots/` 4 张 PNG。
- 技术栈：Node.js ≥18（`package.json:15-17`，依赖全局 `fetch` 见 `server.js:349`）+ Express 4.21.2 + cors 2.8.5 + dotenv 17.3.1（`package.json:10-14`）；前端零框架纯 HTML/CSS/JS 单文件；推理走任意 OpenAI 兼容 Chat Completions API（`server.js:349-356`）；测试用 Node 内置 `node:test`（`package.json:8`）。
- 一句话定位：LLM 驱动的极简文字上帝模拟器——玩家在浏览器里发神谕或等待定时 Tick，后端把「当前世界状态 JSON + 神谕」拼成提示词交给 LLM，LLM 直接输出一个新的两层嵌套数值 JSON 作为下一状态，前后端双份规范化后以卡片渲染。
- 成熟度：小型实验性 MVP / 在线演示站（README:7-9 提供在线体验）；单文件后端 + 单文件前端、52 个后端单测、无持久化无鉴权；按代码特征判断属于「可运行的最小闭环」而非生产系统 [归纳]。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

项目把「上帝模拟器」压缩到最小信息模型：世界不是格子地图、不是实体列表，而是一棵**两层嵌套的「大类 → 属性 → 数值」字典**（`server.js:16-19`）。一切"自然生态、人类社会、科技文明、魔法、宇宙"都是这棵树上的数字；每次推演只做一次 LLM 调用，把上一状态的数字变成下一状态的数字。由此派生出五个明确的设计目标（可从 README 功能特性与代码注释互证）：

1. **绝不中断推演**：任何不规范 LLM 输出都被规范化成合法可渲染状态（`README.md:42`、`server.js:222-227` 注释）。
2. **提示词与格式严格隔离**：用户自定义「世界提示词」与「输出格式约束」分属两条独立 System 消息（`README.md:49`、`server.js:130-150, 333-342`）。
3. **兼容任意 OpenAI 兼容接口**：API 地址自动补全、用户可填任意 base URL/Key/Model，服务端也可用 `.env` 兜底（`README.md:53-54`、`server.js:274-290`）。
4. **零依赖前端 + 轻后端**：仅 3 个 npm 依赖，前端无框架（`package.json:10-14`、`README.md:58-66`）。
5. **玩家可感知的推演反馈**：状态变化用闪动与升降箭头呈现、规范化告警可见、原始输出可对照（`public/index.html:87-92, 230-233, 310-318`）。

### 1.2 顶层模块图与数据流

```
┌──────────────────────────── 浏览器 public/index.html（838 行）────────────────────────────┐
│  state：currentState / previousState（纯内存）    调度：setInterval 1s 倒计时 + requesting 互斥  │
│  UI：世界状态卡片(renderState/createCard) · 神谕输入+强度滑杆 · 预设立方体 · 日志双标签页 · 设置弹窗 │
│  Config：localStorage["worldbox_cfg"] / ["worldbox_theme"]                                  │
│  Client 防御层：sanitizeState / safeNumber / coerceNumber（服务端的镜像）                      │
└───────────────────────────────────┬──────────────────────────────────────────────────────┘
                                    │ POST /evolve  (JSON: apiUrl,apiKey,model,creativity,temperature,
                                    │                    custom_prompt,oracle_strength,current_state,user_prompt)
                                    ▼
┌──────────────────────────── 后端 server.js（439 行，Express）──────────────────────────────┐
│  app.use(cors()) · express.json() · express.static(public)          （server.js:7-10）        │
│  /evolve：Env 默认值回退 → normalizeApiUrl → 选 persona（预设/Custom）→ 选 temperature        │
│           → describeOracleStrength → 组装 messages[system persona, system 约束, user 神谕+状态] │
│           → fetch(OpenAI 兼容 /chat/completions, response_format=json_object)                │
│           → extractJSON → sanitizeState(raw, current_state) → summarizeWarnings → {state,raw,warnings} │
│  无任何服务端状态/存储/定时器；纯无状态请求-响应代理                                              │
└───────────────────────────────────┬──────────────────────────────────────────────────────┘
                                    │ HTTPS POST Bearer apiKey，temperature，response_format json_object
                                    ▼
                       任意 OpenAI 兼容 Chat Completions 服务（OpenAI/Azure/本地模型…）
```

- 依赖方向单向：前端 → 后端 → 外部 LLM 服务。后端不反向调用前端、不持有世界状态（`server.js:286-390` 全在函数作用域内处理）。
- 入口文件：`server.js:423-428` 仅在 `require.main === module` 时 `app.listen(PORT||3000)`；被测试 require 时只导出 app 与纯函数（`server.js:430-439`）。
- 一次典型运行：浏览器加载 → `loadConfig()` 读 localStorage → 以 `INITIAL_STATE` 渲染 → `startCountdown()` 每秒递减 → 归零触发 `callEvolve("")` → 收 `{state,raw,warnings}` → 客户端再 sanitize → `previousState=clone(currentState)` → 替换 → 重新渲染并重启倒计时（`public/index.html:696-790, 829-835`）。

### 1.3 全模块覆盖表

| 模块/文件 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `server.js` 提示词层 | 输出约束、4 套创造力人格、自定义世界提示词、神谕强度分档 | `server.js:12-165` | 全文精读 | `SHARED_CONSTRAINTS` 文本契约；`CREATIVITY_PRESETS` 表（persona+temperature）；`buildCustomPrompt`；`describeOracleStrength` 4 档 | 内容/格式双 System 消息；「预设=人格+温度」绑定；滑杆数值转自然语言档位 |
| `server.js` 解析与规范化层 | 从 LLM 文本中抽 JSON、逐值强转、结构归一、告警汇总 | `server.js:167-272, 392-421` | 全文精读 | `extractJSON`（围栏/括号/直解析）；`coerceNumber`；`safeNumber`（钳制→继承旧值→0）；`sanitizeState`（两层不变量、flat 包装）；`summarizeWarnings` | 三级降级链；"任何脏输出都可渲染"；raw+warnings 诊断通道 |
| `server.js` HTTP 端点 | `POST /evolve` 编排、Env 默认值、URL 规范化、错误码 | `server.js:274-390` | 全文精读 | 无状态 BFF；`normalizeApiUrl`；错误码 400/502/500/透传上游状态 | 最小 LLM 代理契约；前后端兼容字段 |
| `public/index.html` | 单页 UI、世界状态持有、tick 计时器、客户端镜像校验、渲染/日志/设置 | 全文 838 行 | 全文精读 | `setInterval` 1 秒倒计时 + `requesting` 互斥；`callEvolve`；`renderState/createCard` 差分动画；localStorage 配置 | 用 ~50 行 JS 实现自动演化循环；状态差分反馈；客户端二次防御 |
| `test/server.test.js` | 后端单元与 HTTP 集成测试 | 全文 384 行 | 全文精读 | `node:test` 10 个 describe / 52 个 it；零 mock、零网络；env 回退用连接拒绝验证 | 纯函数导出即可测；不依赖 LLM 的解析/规范化回归 |
| `README.md` | 功能说明、API 文档、部署、结构 | 全文 252 行 | 全文精读 | 描述功能与 API 契约 | 对照发现文档与实现偏差（见 §12、§14） |
| `package.json` / `.env.example` / `.gitignore` | 依赖、脚本、服务端默认配置模板 | 18/8/4 行 | 全文精读 | `npm start`/`npm test`；`DEFAULT_API_URL/KEY/MODEL` | 服务端默认凭据回退设计 |
| `docs/screenshots/*.png` | README 截图（4 张） | 二进制 | 未查看内容 | — | 无 |
| `LICENSE` / `package-lock.json` | GPL-3.0 文本 / 依赖锁 | 674 / 870 行 | 未逐行（仅统计/头部） | 依赖版本锁定 | 无 |
| `.git` 元数据 | 浅克隆，仅 1 提交 | `.git/shallow` | 检索 | 无法观测完整演进史 | — |

## 2. 核心模拟循环与时间调度

**结论先行**：项目没有服务端模拟循环，也没有固定时间步长的世界 tick；「模拟循环」只是浏览器里一个 1 秒粒度的倒计时器，归零时发一次同步 HTTP 请求，把 LLM 返回的新状态整体替换旧状态（`public/index.html:773-790`、`server.js:286-390`）。

- **计时器结构**：`startCountdown()` 先 `stopCountdown()`，将 `countdown` 设为 `getTickSeconds()`，再 `setInterval(…, 1000)`；回调里若 `paused || requesting` 直接 `return`（不递减），否则 `countdown--`，显示 `Math.max(countdown,0)+"s"`，到 `<=0` 时 `stopCountdown()` → `callEvolve("").then(() => startCountdown())`（`public/index.html:777-790`）。
- **步长配置**：`getTickSeconds()` 用 `parseInt(cfgTick.value, 10)`，非正数回退 10 秒（`public/index.html:773-776`）；默认输入框 value=10（`public/index.html:342`）；`loadConfig` 缺省也回退 10（`public/index.html:504`）。Tick 间隔只在**下一次 `startCountdown()`** 时生效，请求中途改设置不影响当前周期（`public/index.html:497-536, 777-779`）。
- **暂停与手动触发**：暂停按钮只翻转 `paused`（`public/index.html:796-800`），不取消在途请求；「立即演变」先 `stopCountdown()` 再 `await callEvolve("")` 再 `startCountdown()`（`public/index.html:801-806`）；发送神谕同理（`public/index.html:809-817`）。
- **互斥与重入**：全局标志 `requesting`（`public/index.html:400`）在 `callEvolve` 入口置真、`finally` 置假（`public/index.html:702, 766-769`）；`setLoading` 同时禁用神谕与立即演变按钮（`public/index.html:688-693`）；倒计时回调与按钮点击均先检查 `requesting`（`public/index.html:782, 802, 811`）。
- **状态变更顺序（一次 tick）**：请求成功 → `sanitizeState(cleanedState, currentState)`（客户端再校验）→ 记录日志/告警 → `previousState = clone(currentState)` → `currentState = sanitized` → `tickCount++` 更新 UI → `renderState()` 依 previousState 差分（`public/index.html:751-759`）。失败路径（`!resp.ok`、非 JSON、网络异常）只写日志与状态栏并 `return false`，**不修改 currentState**（`public/index.html:724-740, 762-765`）。
- **关键缺失（对一致性有直接影响）**：
  1. 提示词里**没有轮次/日期/经过时间/每 tick 时长**——`userMessage` 只有可选「神谕」块加「当前世界状态」JSON（`server.js:326-331`），`tickCount` 仅在页面显示（`public/index.html:404, 757-758`）。LLM 无法区分这是第 1 步还是第 1000 步，也无法知道每步代表多少"时间"[归纳]。
  2. 无请求超时与取消：全仓无 `AbortController`/`timeout`（rg 零命中）；`fetch` 挂起会使 `requesting` 永久为真，此后倒计时回调永久 `return`、手动按钮也被 `disabled`，整个循环停摆直到刷新页面 [推断]（`public/index.html:702, 767, 782, 688-693`）。
  3. 失败无退避：`callEvolve` 返回 false 后 `startCountdown()` 照常重启（`public/index.html:787`），即每个 Tick 间隔重试一次。
  4. 多标签页 = 多个独立世界：世界状态只在各自内存，服务端无状态；配置共享同一份 localStorage（`public/index.html:395, 494`）。
  5. 服务端无队列、无限流、无并发上限；因为无状态，多个并发请求之间也不存在共享写冲突（`server.js:286-390`）。

**参数/常量表（时间调度相关）**

| 名称 | 值 | 位置 | 说明 |
|---|---|---|---|
| 默认 Tick 间隔 | 10 秒 | `public/index.html:342, 504, 775` | 输入框可改，最小在 HTML 上标 1（`341-343`） |
| 倒计时粒度 | 1000 ms | `public/index.html:781` | `setInterval` 固定 1 秒 |
| 暂停语义 | 冻结递减 | `public/index.html:782, 796-800` | 在途请求仍会完成并落地 |
| 强度滑杆 | 0–100，step 5，默认 50 | `public/index.html:245, 700` | 仅随神谕发送 |
| 默认创造力温度 | 0.7 / 1.0 / 1.3 / 1.7 | `server.js:37,60,81,103` | realistic/balanced/fantasy/chaotic |
| 自定义温度范围 | 0–2，默认 1.0 | `server.js:311-315`；`public/index.html:300` | 仅 custom 模式发送 |

## 3. 世界生成与环境模拟

**不适用（无程序化世界生成、无元胞自动机/物理/生态模拟）**：仓库中没有任何噪声、板块、水文、气候、地形、资源分布或格子模拟代码（全仓仅 3 个代码文件，`server.js` 与 `index.html` 中无相关符号）。所谓"世界"只是 LLM 在数字字典上的想象，代码只负责数值合法化。以下仍给出可核查的锚点事实：

1. **初始世界是一个 3 数字常量**：`INITIAL_STATE = { "自然生态": { "树木": 125, "环境质量": 100 }, "人类社会": { "人口": 50 } }`（`public/index.html:391-394`），页面初始化时 `currentState = JSON.parse(JSON.stringify(INITIAL_STATE))`（`public/index.html:395`），刷新页面即回到该状态（`public/index.html:830-834`）。初始态硬编码在前端而非服务端/场景文件，换开局要改 HTML [归纳]。
2. **"世界设定"由预设人格中的 Few-shot 示例塑造**：四套 persona 都给出「输入：{current_state…, user_prompt…} → 输出：{…}」示例，示例输出会引入不同主题的新键：写实示例产出「动物/食物/粮食产量」（`server.js:51-55`），奇幻产出「灵气浓度/魔力觉醒者/魔法/神秘能量/秘境数」（`server.js:94-95, 97-98`），疯狂产出「废土程度/幸存者基地/机械改造率/末世」（`server.js:116-120`）。也就是说，世界的"物种/元素清单"不是注册出来的，而是从 persona 示例里**涌现**出来的 [归纳]。
3. **世界边界与量纲**：唯一硬约束是「两层嵌套 `{大类:{属性:数值}}`，值为 0 到 1,000,000 的有限整数」（`server.js:16-23, 206, 210`；`README.md:203`）。没有单位、类型、范围分属性、引用关系或实体表；也没规定同一次推演的变化幅度（`safeNumber` 只钳边界，`server.js:202-219`），「疯狂」预设反而明确鼓励从个位跳到千级（`server.js:107`）。
4. **环境因果只存在于 LLM 隐式推理**：代码不参与任何"环境变化"计算；`summarizeWarnings` 也只看类型不看数值合理性（`server.js:392-421`）。因此生态/环境的连续性、守恒性没有机制保障，只能依赖模型对上一状态数字的遵循 [归纳]。

## 4. 实体、AI 与任务系统

**不适用（无实体、无 NPC/单位、无智能体 AI、无任务与寻路）**：仓库中不存在 entity/unit/agent/goal/plan/task/path 等任何对应结构（全仓仅 13 个文件）。此项目中"AI"指被调用的大模型本身，它一次无状态推理即完成整个"世界推演"。可核查的替代机制如下：

1. **唯一决策者是单次无状态 LLM 调用**：`POST /evolve` 内一次 `fetch(endpoint, {method:"POST", …})` 后返回（`server.js:349-356`），无多轮对话、无工具/函数调用、无反思循环、无流式。请求参数是 `{model, messages, response_format:{type:"json_object"}, temperature}`（`server.js:333-346`）。
2. **唯一的玩家指令通道是"神谕"**：自由文本经 `user_prompt` 字段进入 `userMessage` 模板：`神谕：${user_prompt}\n神谕强度：${strength.value}/100（${strength.level}）—— ${strength.desc}\n当前世界状态：\n${JSON.stringify(current_state, null, 2)}`（`server.js:326-331`）。神谕不做解析、不做白名单、不检查是否为空对象，仅 `user_prompt` 真值判断（`server.js:327`）。
3. **神谕强度是唯一的"指令幅度"控制**：`describeOracleStrength(v)` 把 0–100 映射为 4 档文字（微弱/普通/强烈/颠覆，边界 25/50/75，缺失或非数字回退 50 普通）（`server.js:156-165`；前端同边界 `STRENGTH_TIERS` 见 `public/index.html:413-418, 448-451`）。强度**只在有神谕时注入**（`server.js:323-330` 注释与逻辑）。
4. **"世界规则/人格"来自预设 persona 或用户自定义世界提示词**：`CREATIVITY_PRESETS` 四套人格分别规定数值幅度与可引入的主题（`server.js:35-122`）；`creativity==="custom"` 时用 `buildCustomPrompt(custom_prompt)` 生成人格，空串回退一句「均衡、自然、有逻辑」的兜底文本（`server.js:137-150, 306-308`）。未知/缺失 key 回退 balanced（`server.js:124-128`）。
5. **无任务分配、优先级、抢占、队列**：唯一的并发互斥是客户端布尔锁 `requesting`（`public/index.html:400, 702, 767`）；不排队——请求中再点按钮直接 `return`（`public/index.html:802, 811`）。

## 5. 宏观系统

**不适用（没有内置国家/文明/文化/宗教/经济/人口/战斗规则）**：所有宏观概念都是 LLM 自由命名的属性键，规则由 prompt 里的自然语言规定。项目刻意把宏观演化"外包"给 LLM，代码只做边界钳制。可核查要点：

1. **四种"世界演化动力学"由 persona 文本区分**：
   - 写实（温度 0.7）：变化温和、避免超自然新事物、非神谕时仅微演化（`server.js:36-56`）；
   - 均衡（温度 1.0，默认）：允许明显涨落、可引入新属性/大类但要自洽（`server.js:58-77`）；
   - 奇幻（温度 1.3）：魔法/龙族/灵气等可成大类，戏剧性涨落（`server.js:79-99`）；
   - 疯狂（温度 1.7）：允许极端跳跃与荒诞新事物（`server.js:101-121`）。
   每套都含两段 Few-shot（无神谕 / 有神谕）与「若 user_prompt 为空/不为空」的两分支推演规则（如 `server.js:46-48`）。
2. **自定义世界提示词**：`buildCustomPrompt` 把用户文本放进第一段 System 消息的【自定义世界提示词】块，并以固定条款要求「先结算神谕影响，再叠加该风格的演化」（`server.js:140-149`）；并在末尾提醒"紧随其后的【输出规范】不可改变"（`server.js:148-149`）。
3. **宏观数值无变化率约束**：没有 `delta` 上限、没有相关性/守恒约束；只有 `safeNumber` 的 [0, 1e6] 截断与四舍五入（`server.js:206`）。对比同谱系项目（28/29）普遍对 LLM 增量做 ± 区间钳制，本项目选择完全信任 LLM 的数值决策 [归纳]。
4. **没有时间轴与事件表**：宏观"历史"不存在结构化记录，只以当前数值水平隐含（如人口 50→54→59）；每 tick 把 `current_state` 全量作为新状态的来源，LLM 未输出的键直接消失（`server.js:263-269` 只遍历原始输出键）——这是**全量替换**而非增量合并或补丁语义（`server.js:228-272`）。
5. **宏观一致性只能靠 prompt 自洽约束**：例如均衡预设要求"同世界主题自洽，避免彻底跑偏"（`server.js:65`），没有任何代码检查。

## 6. 关键数据模型与数据结构

### 6.1 世界状态 `WorldState`（核心数据结构）

类型上为 `Record<category: string, Record<attribute: string, integer>>`，**仅两层**，值域 `[0, 1_000_000]` 的有限整数；不含数组/null/布尔/字符串/NaN/Infinity（契约见 `server.js:16-23`，实现见 `server.js:228-272`）。

| 字段/层级 | 类型 | 语义 | 布局/容器 | 备注 |
|---|---|---|---|---|
| 顶层 Key（大类） | string（自由文本，中文为主） | 领域分组，如"自然生态""人类社会""魔法""宇宙" | JS 普通对象（动态字符串键，V8 下通常处于字典模式）[推断] | 非法/缺失时兜底为 `"世界状态"`（`server.js:234, 248`） |
| 第二层 Key（属性） | string（自由文本） | 指标名，如"树木""人口""灵气浓度" | 同上 | 由 LLM 决定；无注册表、无别名、无单位 |
| 第三层值 | number（整数） | 指标数值 | — | 经 `Math.round(Math.max(0, Math.min(1000000, n)))`（`server.js:206, 210`） |
| 缺省兜底态 | object | 根非法且无旧态时的默认世界 | `{ "世界状态": { "稳定性": 100 } }` | `server.js:234`；客户端同（`public/index.html:562`） |
| flat 输入 | object | 旧格式/漂移格式 `{属性:值}` | 自动包一层 `"世界状态"` | `server.js:242-249` |
| 标量大类 | object | 大类值不是对象时的归一 | `{ "数值": n }`（服务端） | `server.js:254-259`；客户端行为不同，见 §12.5 |

**不变量（sanitizeState 后必须成立）**：① 根是普通对象（非数组/标量）；② 恰为两层；③ 叶子全是有限整数且 ∈[0,1e6]；④ 可直接 `JSON.stringify` 供前端渲染与下轮 prompt 使用（`server.js:222-227`）。

### 6.2 `/evolve` 请求与响应模型

| 字段 | 方向/类型 | 必填 | 语义 | 锚点 |
|---|---|---|---|---|
| `apiUrl` / `apiKey` / `model` | 请求 string | 条件必填 | 请求体为空时回退 `process.env.DEFAULT_API_URL/KEY/MODEL` | `server.js:288-290`；`.env.example:6-8` |
| `current_state` | 请求 object | 必填 | 当前世界状态（原样 pretty-print 进 prompt，且作为规范化时的旧值） | `server.js:291, 293-295, 331, 380` |
| `user_prompt` | 请求 string | 可选 | 神谕文本；空 = 自然演变 | `server.js:327` |
| `oracle_strength` | 请求 number | 可选 | 0–100，缺省 50；仅神谕存在时注入 prompt | `server.js:324, 156-165, 327-330` |
| `creativity` | 请求 string | 可选 | `realistic/balanced/fantasy/chaotic/custom`；未知回退 balanced | `server.js:124-128, 306-308` |
| `temperature` | 请求 number | 可选 | custom 模式钳到 [0,2]（默认 1.0）；预设模式显式覆盖**不钳制** | `server.js:310-321` |
| `custom_prompt` | 请求 string | 可选 | 仅 custom 模式使用，进入 persona System 消息 | `server.js:137-150, 306-308` |
| `state` | 响应 object | — | 规范化后的新世界状态 | `server.js:382-386` |
| `raw` | 响应 string | — | LLM 原始返回内容（未处理） | `server.js:384` |
| `warnings` | 响应 string[] | — | 规范化告警文案 | `server.js:385, 392-421` |
| 旧版响应 | 响应 object | — | 若顶层无 `state` 键，前端把整个响应视作状态 | `public/index.html:742-749`；`README.md:217` |

### 6.3 配置与预设结构

- `CREATIVITY_PRESETS[key] = { label, temperature, persona }`（`server.js:35-122`）；`getCreativityPreset(key)` 做 key 白名单+回退（`server.js:124-128`）。
- 前端 `PRESETS[key] = { label, temperature }`（`public/index.html:406-411`）——注意前端这份 `temperature` 仅用于旧配置迁移时找最近预设（`public/index.html:516-523`），实际请求在预设模式下**不发送 temperature**（`public/index.html:716`）。
- 前端持久化 `localStorage["worldbox_cfg"]`：`{apiUrl, apiKey, model, tick, creativity, customTemp?, customPrompt?, strength}`（`public/index.html:483-495`）；`localStorage["worldbox_theme"]`：`"dark"|"light"`（`public/index.html:458-467`）。
- 前端内存态：`currentState / previousState / paused / countdown / tickTimer / requesting / creativity / customTemp / customPromptText / tickCount`（`public/index.html:395-404`）。

### 6.4 关键片段（≤30 行）

```js
// server.js:202-219 —— safeNumber：钳制 → 继承旧值 → 兄弟继承(实际未用) → 0
function safeNumber(value, prevValue, fallbackKeys) {
  const n = coerceNumber(value);
  if (n !== undefined) {
    return Math.round(Math.max(0, Math.min(1000000, n)));
  }
  const p = coerceNumber(prevValue);
  if (p !== undefined) return Math.round(Math.max(0, Math.min(1000000, p)));
  if (fallbackKeys && typeof fallbackKeys === "object") {
    for (const key of Object.keys(fallbackKeys)) {
      const f = coerceNumber(fallbackKeys[key]);
      if (f !== undefined) return Math.round(Math.max(0, Math.min(1000000, f)));
    }
  }
  return 0;
}
```

## 7. 架构范式与解耦机制

- **范式判定**：无状态 BFF（Backend-for-Frontend）代理 + 单端点 RPC + 声明式提示词配置表 + 纯函数管道；非 ECS/Actor/OOP 体系，无事件总线、无依赖注入、无插件系统、无数据驱动规则文件（`server.js` 全文 439 行，没有任何类与继承）。
- **解耦手段 1：内容与格式分离的两条 System 消息**。`payload.messages = [ {system: personaContent}, {system: SHARED_CONSTRAINTS}, {user: userMessage} ]`（`server.js:333-344`）。persona 决定"世界该怎么演化"，`SHARED_CONSTRAINTS` 决定"输出必须长什么样"；自定义世界提示词只进第一条，永远不合并进格式契约（`server.js:130-136`，测试锁定 `test/server.test.js:370-378`）。
- **解耦手段 2：职责在浏览器与服务端之间的切分**。浏览器拥有世界状态与时钟（`public/index.html:395-404, 773-790`）；服务端只做「拼 prompt → 调 LLM → 解析规范化」的一次性变换（`server.js:286-390`）。服务端因此可水平扩展、无会话、无并发写问题；代价是世界不可持久化、不可多端共享（详见 §9、§12）。
- **解耦手段 3：纵深防御（defense in depth）**。服务端 `sanitizeState`（`server.js:226-272`）与客户端同功能镜像（`public/index.html:538-583`）；服务端返回 `warnings` 与 `raw`，前端用告警条与"原始输出"标签页呈现（`public/index.html:669-681, 647-666`）。注释明说前端镜像用于兼容旧后端与双保险（`README.md:217`、`server.js:226`）。
- **解耦手段 4：配置来源优先级**。请求体显式值 > 服务端 `.env` 默认值 > 缺省（`server.js:288-290`）；预设温度默认值在服务端表里，请求可覆盖（`server.js:310-321`）。
- **重复来源与漂移点（架构隐患）**：
  1. 创造力预设定义两处：`server.js:35-122`（权威） vs `public/index.html:406-411`（副本）；
  2. 神谕强度档位边界两处：`server.js:161-164` vs `public/index.html:413-418`；
  3. `sanitizeState` 两份实现已出现行为分叉（`server.js:257` 包 `{数值:n}` vs `public/index.html:576` 直接写标量）；
  4. 初始世界只在 `public/index.html:391-394`。
- **扩展点（无正式注册机制）**：加预设 = 在 `CREATIVITY_PRESETS` 加一项并在前端 `PRESETS`/按钮列表补条目（`public/index.html:276-297`）；改输出契约 = 改 `SHARED_CONSTRAINTS`（`server.js:12-26`）；加请求字段 = 改 `/evolve` 解构与 `userMessage` 组装并同步前端 `callEvolve` 请求体（`server.js:291, 326-331`；`public/index.html:711-721`）。

## 8. 性能优化、并发与 GPU

**不适用（无本地模拟计算，故无 SIMD/多线程/分块/对象池/GPU 需求）**：整个服务的计算量只有字符串拼接与 JSON 遍历（`server.js:228-272`），Node 单进程足以处理。但项目在**外部成本与运行时鲁棒性**上存在明确的性能/成本特征与缺口：

1. **每 tick 的 token 成本 = 两条固定 System 消息 + 全量当前状态 JSON（缩进 2 空格）**（`server.js:326-346`）。由于**不发送任何历史**，单次请求体积只取决于状态键数量，不随轮数线性增长——这是"无记忆"换来的恒定成本特性 [归纳]。但 `SHARED_CONSTRAINTS`（~1KB 级中文）+ 预置 persona（每套含 2 段 Few-shot，`server.js:35-122`）每次都要重发；且状态键没有数量上限（LLM 可无限新增大类/属性），状态体积会单调增长，项目没有任何截断、裁剪或键数上限代码 [推断]。
2. **无 `max_tokens`、无请求超时/取消**：全仓 `grep -rnE "max_tokens|timeout|AbortSignal|AbortController"` 零命中；`payload` 只设了 `model / messages / response_format / temperature`（`server.js:333-346`）。后果：单次调用成本上限不可控；慢响应或挂起请求会通过 `requesting` 锁死客户端循环（`public/index.html:702, 767, 782`）[推断]。
3. **无重试/退避/熔断**：上游失败直接透传状态码（`server.js:358-361`）或 500（`server.js:387-389`），前端在下一次倒计时归零时自然重试（`public/index.html:787`）；没有指数退避、没有最大失败次数。
4. **无服务端限流/鉴权/并发信号量**：`app.use(cors())` 全开（`server.js:8`），`/evolve` 无任何鉴权、无速率限制；若管理员配置了 `DEFAULT_API_KEY`，任何能访问该服务的人都能以 `current_state:{}` 触发调用消耗该 key（`server.js:288-295`）[推断]。README 仅用一句"适用于自用或给受信任用户使用"作口头约束（`README.md:133`）。
5. **前端渲染**：每次更新整体清空重绘 `grid.innerHTML = ""`（`public/index.html:591`），按大类创建 `<details>` 与卡片，复杂度 O(类别×属性)；在当前量级（示例仅 3 个属性）无感，若 LLM 持续新增属性会线性变慢 [推断]。
6. **服务端并发模型**：每个请求独立异步 `fetch`，无共享状态因而无锁；`express.json()` 使用默认 100KB 请求体上限（Express 默认值）[推断]。
7. **网络请求模式**：同步 HTTP 请求-响应（非 SSE/WebSocket），一次 tick 一次完整往返；`requesting` 使同一页面同一时间最多 1 个在途请求（`public/index.html:400, 702, 782`）。

## 9. 存档、序列化、数据驱动与 Mod

**不适用（无世界存档/读档/快照/回放/Mod 系统）**。项目只有"配置持久化"与"旧版兼容"两类轻量机制：

1. **世界无持久化**：`currentState` 是闭包内的普通变量（`public/index.html:395`），没有写入 localStorage/服务端/文件；刷新或关闭页面即回到 `INITIAL_STATE`（`public/index.html:830-834`）。无导出/导入、无快照、无回放、无分支、无撤销（`previousState` 仅用于一次渲染的差分，下一步即被覆盖，`public/index.html:755`）。
2. **配置持久化**：`saveConfig()` 把 `{apiUrl, apiKey, model, tick, creativity, customTemp?, customPrompt?, strength}` 写入 `localStorage["worldbox_cfg"]`（`public/index.html:483-495`）；主题写入 `localStorage["worldbox_theme"]`（`public/index.html:458-467`）。注意 **API Key 明文保存在浏览器 localStorage**（`public/index.html:493-494`）并随每次 `POST /evolve` 上送后端（`public/index.html:712-714`）——单机自用尚可，公共设备/公开部署有泄露面。
3. **旧版/漂移兼容（四处软迁移）**：
   - 旧配置只有 `temperature` 没有 `creativity`：按温度差值最近邻映射到某预设（`public/index.html:516-523`）；
   - 请求缺失 `creativity`：服务端回退 balanced（`server.js:124-128`）；
   - 旧后端直接返回状态对象（无 `state` 包裹）：前端识别并兼容（`public/index.html:742-749`；`README.md:217`）；
   - 旧/漂移的扁平状态 `{属性:值}`：服务端自动包到 `"世界状态"` 下（`server.js:242-249`）；根非法时回退上一状态或默认 `{"世界状态":{"稳定性":100}}`（`server.js:231-235`）。
   没有版本号字段，也没有迁移脚本；兼容逻辑分散在两端 [归纳]。
4. **序列化与确定性**：全链路 JSON（请求 `public/index.html:711-721`；响应 `server.js:382-386`；prompt 内 `JSON.stringify(current_state, null, 2)` `server.js:331`）。无随机种子、无事件日志、无状态哈希；同一输入两次调用因 LLM 采样与温度不同结果不可复现（`server.js:346`），故不支持确定性回放。
5. **数据驱动/Mod**：无外部规则文件、无 Mod 加载、无内容包；"内容"完全由 prompt 与 LLM 生成（`server.js:12-150`）。唯一可算"数据表"的是代码内 `CREATIVITY_PRESETS`（`server.js:35-122`）。
6. **服务端默认配置**：`dotenv.config()`（`server.js:1`）读取 `.env` 的 `DEFAULT_API_URL/KEY/MODEL`（`.env.example:6-8`），`server.js:288-290` 做回退；三者均可留空，全部缺失且请求未填时 `/evolve` 返回 400（`server.js:293-295`；`README.md:154`）。

## 10. 表现层与交互/网络

- **技术形态**：单文件 SPA `public/index.html`，内联 CSS（`public/index.html:7-197`，含深/浅两套 CSS 变量主题）与内联 `<script>` IIFE（`public/index.html:350-836`）；页面分为左列（世界状态、告警、神谕输入、状态行）与右列（控制台、创造力预设、运行日志）（`public/index.html:218-320`），960px 以下单列（`public/index.html:56-59`）。
- **状态面板渲染**：`renderState()` 清空 `#stateGrid` 后，若嵌套则每个大类生成一个默认展开的 `<details class="category">`（标题含类名与"N 项"计数），内部 `.grid` 卡片；否则（flat 状态）直接渲染一组卡片（`public/index.html:590-628`）。`createCard(key, val, oldVal)` 做差分：`oldVal === undefined` → `flash-new` 黄色动画；数值上升 → `flash-up` 绿色动画 + `▲差值`；下降 → `flash-down` 红色动画 + `▼|差值|`（`public/index.html:630-644`）。键与值均经 `escapeHtml`（`public/index.html:586-588`）。
- **日志面板**：两个标签页「规范化 / 原始输出」（`public/index.html:310-318, 647-666`），通过 `lastLog = {cleaned, raw}` 保存并切换显示（`public/index.html:648, 661-664`）。**注意它只保存最近一次响应**（`appendDebugLog` 每次覆盖），名为"运行日志"实为"最近响应查看器" [归纳]。
- **告警条**：`showWarnings(warnings)` 仅在数组非空时显示黄色告警框，逐条列出服务端返回的规范化说明（`public/index.html:96-99, 229-233, 669-681`）。
- **交互控件**：神谕输入框（Enter 发送、Shift+Enter 换行、自动增高至 120px，`public/index.html:818-827`）；强度滑杆实时显示「数值 · 档位」（`public/index.html:448-455`）；创造力预设区 5 个按钮（四预设 + 自定义，自定义时才展开温度滑杆与世界提示词文本框，`public/index.html:273-307, 420-430`）；顶部胶囊显示当前预设——**点击却是打开设置弹窗**（`public/index.html:210, 435-437`），与 title「当前创造力预设」语义不一致；设置弹窗（`public/index.html:328-348`）含 URL/Key/Model/Tick，保存按钮与点击遮罩都会 `saveConfig()` 并关闭（`public/index.html:469-480`）。
- **网络层**：`callEvolve(userPrompt)` 向 `${backendUrl}/evolve` 发 `POST`（`public/index.html:696-722`）；`backendUrl` 由 `(location.origin.includes("file://") ? "http://localhost:3000" : location.origin) + "/evolve"` 计算（`public/index.html:705`）。响应先 `resp.text()` 再手动 `JSON.parse`，便于把非 JSON 原始体写入日志（`public/index.html:724-733`）；非 2xx 时显示 `data.error` 或 `HTTP <status>`（`public/index.html:735-740`）；成功时按「新格式 `{state,raw,warnings}` / 旧格式裸状态」分流（`public/index.html:742-749`）。无 SSE/WebSocket/轮询同步，无离线缓存。
- **主题与服务端静态托管**：Express `static(public)`（`server.js:10`）直接托管该单页；主题偏好由 localStorage 恢复（`public/index.html:458-467`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（直接抄骨架即可用）

1. **「两层嵌套数值态」作为最小可渲染世界契约** — 为什么：无需实体/网格即可起步，任何分类都能进卡片 UI；落地：`WorldState = Record<category, Record<attr, int>>`，约定 `[0, 1_000_000]` 与两层上限 — 来源 `server.js:12-26, 228-272` — 代价：开放 schema 会导致键漂移，需在自研中补"键白名单/别名表"（本项目缺）。
2. **LLM 输出的三级降级解析链**：`extractJSON → sanitizeState → summarizeWarnings`，并保留 `raw` 供对照 — 为什么：LLM 设备/模型输出不可控，规范化保证 UI 永不崩；落地见 §6.4 与 APPENDIX §C — 来源 `server.js:167-272, 380-421`；`public/index.html:751-753` — 代价：静默修正会掩盖模型问题，必须配合 warnings/raw 可见化（本项目已做，但文案不精确）。
3. **内容与格式分离的双 System 消息**：人格/世界观提示词一条，输出硬约束另一条且固定在后 — 为什么：用户自定义文本无法放松 JSON 契约；落地：`messages=[system(persona), system(FORMAT_CONTRACT), user(oracle+state)]` — 来源 `server.js:333-344`，测试 `test/server.test.js:370-378` — 代价：多一条消息的 token；契约文字需自行维护同步。
4. **客户端 tick 调度器（约 50 行）**：1 秒倒计时 + `requesting` 互斥 + 暂停/立即演变/神谕三入口重置计时 — 为什么：零服务端状态即可跑"自动演化"体验；落地：`setInterval` + `countdown` + `stopCountdown()` 三函数 — 来源 `public/index.html:773-817` — 代价：必须补超时（AbortController）、失败退避、页面隐藏暂停，否则一次挂起即锁死。
5. **输出值的「钳制→继承旧值→0」兜底顺序**：无效/缺失值优先沿用上一状态同键值，保证数值连续性 — 为什么：LLM 偶发漏键/写坏字符时世界不退化为 0 — 来源 `server.js:202-219, 240-269` — 代价：旧值继承只在同键存在时有效；本项目**只遍历新输出键**，模型漏掉整个类别时不会补回（`server.js:253-270`），自研应补"prev 键并集合并"。

### Should（显著提升质量）

6. **「预设 = (label, persona, temperature) 绑定」+ 自定义世界提示词**：把创造力旋钮从一维温度升级为有语义的世界动力学档位，并允许用户写风格 — 来源 `server.js:35-150, 306-321` — 代价：预设需人工写 Few-shot；前端/后端预设副本要避免双写（本项目已双写）。
7. **神谕强度 4 档 → 自然语言描述注入**：将 0–100 滑杆离散成带语义的强度说明（50 默认普通） — 来源 `server.js:156-165, 324-330`；`public/index.html:245, 448-455` — 代价：仅 4 档粒度；如需 7 档应保证单表生成前后端。
8. **状态差分反馈（flash + 趋势箭头 + 新增闪烁）**：用 `previousState` 克隆对比生成 `▲/▼/新增` 视觉 — 来源 `public/index.html:630-644, 755-759` — 代价：看不到被删除的键与语义化事件，需在自研中补事件流。
9. **API URL 规范化 + 服务端 `.env` 默认凭据回退**：用户可只填 base URL 或全留空 — 来源 `server.js:274-290`；`.env.example:6-8` — 代价：不支持带 query 的端点（如 Azure 风格）且无鉴权/限流，公共部署前必须加访问控制。
10. **三处 legacy 兼容（旧配置/缺失预设/旧响应格式/flat 状态）**：软迁移而非报错 — 来源 `public/index.html:516-523, 742-749`；`server.js:124-128, 242-249` — 代价：无版本号、逻辑分散，建议自研引入 `schemaVersion` 字段集中迁移。

### Nice（小而美）

11. **HTTP 错误码语义化**：400 参数/URL 错误、502 LLM 无内容/非 JSON（附 `raw`）、500 网络异常、上游非 2xx 状态透传（`server.js:293-302, 358-375, 387-389`）。
12. **`<details>` 分类折叠 + "N 类 / N 项"计数 + 空世界提示**（`public/index.html:593-621`）。
13. **原始输出/规范化双标签日志 + 告警条**（`public/index.html:310-318, 647-681`）。
14. **无框架单文件 UI + CSS 变量双主题**（`public/index.html:12-26, 458-467`），适合 MVP 与内网工具。

## 12. 避坑、失败教训与未竟之处

以下每条均来自源码/文档证据；无 TODO/FIXME/HACK 标记（全仓 `grep` 零命中），未竟处需从代码与注释里读出。

1. **死参数 `fallbackKeys`**：`safeNumber(value, prevValue, fallbackKeys)` 在 `server.js:202` 定义，内部做了"兄弟属性继承"（`server.js:212-217`），但全部调用点（`server.js:246, 256, 263-267`）只传 2 个参数，测试（`test/server.test.js:185-201`）也未覆盖该分支——这是一段**从未生效的兜底逻辑** [归纳]。
2. **过期注释**：`extractJSON` 顶部注释写「Handle legacy HTML-escaped commas artifacts (e.g. "tree&#44;s") before parsing」（`server.js:168`），但函数体内没有任何反转义代码，`grep "&#44;"` 仅此一处——要么工作区被回退，要么注释是遗留承诺；模型真吐出 `&#44;` 时 `JSON.parse` 会抛错→502 [推断]。
3. **贪婪括号提取**：`/\{[\s\S]*\}/`（`server.js:172`）从首个 `{` 贪到最后一个 `}`；若模型在 JSON 前后夹带含花括号的说明（或输出两个 JSON 片段），捕获串非法导致 502 [推断]。
4. **围栏正则大小写敏感**：`/```json([\s\S]*?)```/`（`server.js:169`）不匹配 ```JSON；此时会走括号提取（通常仍成功），但若模型输出的是无花括号的围栏内容则会失败 [推断]。
5. **双端 sanitize 已漂移**：服务端对标量大类包成 `{ "数值": n }`（`server.js:254-259`），客户端却直接写标量 `out[cat] = safeNumber(val, prev[cat])`（`public/index.html:575-577`）；与 `server.js:226` 注释「Behaviour is identical to the client-side sanitizer」及 README「双重防御性校验」宣传不完全一致。目前因服务端已先归一，客户端差异只在旧后端响应路径触发 [推断]。
6. **warnings 文案与真实行为不符**：`summarizeWarnings` 对非数值字符串报「已被忽略/重置为 0」（`server.js:406-407`），但 `safeNumber` 实际优先继承旧值（`server.js:209-210`）；同时数值越界钳制、小数四舍五入、字符串数字转数字均**不生成任何警告**（`summarizeWarnings` 只检查类型，`server.js:402-417`）。
7. **无超时/无取消**：`fetch` 无 `AbortSignal`（`server.js:349-356`），客户端 `callEvolve` 也无超时（`public/index.html:708`）；挂起请求使 `requesting` 永真，自动演化停摆（`public/index.html:702, 767, 782`）。
8. **无成本上限**：未传 `max_tokens`（`server.js:333-346` 无该字段）；状态键无上限导致 prompt 持续膨胀；失败每个 Tick 重试（`public/index.html:787`）可能放大失败成本 [推断]。
9. **公共部署即"共享 Key 消耗器"**：`cors()` 全开、无鉴权/限流（`server.js:8, 286`）；配置了 `DEFAULT_API_KEY` 后任意调用者省略 `apiKey` 即可借用（`server.js:288-290`）。README 仅在「配置」节口头限定"自用或给受信任用户使用"（`README.md:133`）。
10. **API Key 明文 localStorage**（`public/index.html:493-494`）并随每次请求在 JSON body 中传输（`public/index.html:712-714`）；任何 XSS/浏览器插件/同源脚本都可读。
11. **世界无持久化**：刷新即回 `INITIAL_STATE`（`public/index.html:395, 830-834`）；"运行日志"只留最后一条响应（`public/index.html:648, 661-664`），既无历史回看也无事件编年史。
12. **`file://` 回退判断失效**：`location.origin.includes("file://")`（`public/index.html:705`）在 `file:` 页面中 `location.origin` 为字符串 `"null"`（浏览器规范行为），条件恒假，`backendUrl` 变成 `"null/evolve"`，直接双击打开 HTML 无法使用 [推断]。
13. **温度校验不一致**：custom 模式钳 [0,2]（`server.js:311-315`），预设模式显式 `temperature` 未做数值/范围校验（`server.js:316-321`，甚至可为 `NaN`/字符串）；而 README 宣称温度范围 0–2（`README.md:119, 184`）。前端只在 custom 模式发送 temperature（`public/index.html:716`），故影响面限于直接调 API 的调用方。
14. **README 与实现的三处偏差**：
    - README 称「系统提示词采用严格 JSON Schema 约束」（`README.md:43`），实际只有自然语言文本契约 + `response_format:{type:"json_object"}`（`server.js:12-26, 343`），无 `json_schema`/`tools`；
    - README 称「兼容任意 OpenAI 兼容接口…支持…本地部署模型（如 Ollama）」（`README.md:54, 72`），但强制 `response_format` 且要求非空 `apiKey`（`server.js:293, 343`），对不实现 JSON mode 或不需要鉴权的本地端点不友好 [推断]；
    - README 称「绝不中断推演」（`README.md:42, 207`），但 LLM 返回不可解析 JSON 时 `/evolve` 返回 502（`server.js:373-375`），该 tick 丢失（客户端保旧态、等下个 tick 重试）——准确说是"不崩溃"，不是"不中断"。
15. **状态语义为全量替换而非合并**：`sanitizeState` 只遍历 LLM 新输出中的键（`server.js:253-270`），模型漏写上一轮存在的属性/大类时它们直接消失；键改名（"食物"→"粮食产量"，预设示例里两种写法混用，见 `server.js:52, 55`）会被当成新键，旧键丢失。无别名/同义词归一 [推断]。
16. **UI 语义小错位**：顶部预设胶囊 `title="当前创造力预设"` 点击打开的是设置弹窗（`public/index.html:210, 435-437`）；「运行日志」实为单条响应查看器（上文 11）。
17. **边界输入健壮性**：`body.apiUrl.trim()` 等直接假定字符串，非字符串请求体会抛 TypeError 落进 Express 默认错误处理（`server.js:288-291` 在 try 之外）[推断]；`normalizeApiUrl` 对带 query 的 URL（如 `?api-version=`）会错误追加 `/v1/chat/completions`（`server.js:274-284`）[推断]。
18. **不要照抄清单**：不要照抄"无持久化 + 无历史 + 无鉴权 + 无超时/无 max_tokens + 无限流"的部署形态；不要把同一份规范化/档位表逻辑在前后端各写一遍；不要把用户可控的世界提示词与格式契约混在一条消息。

## 13. 关键源码导读路径

1. `server.js:12-26` — `SHARED_CONSTRAINTS`：两层嵌套数值态的唯一格式契约（自然语言版）。
2. `server.js:35-122` — `CREATIVITY_PRESETS`：四套「人格 + 温度 + Few-shot」完整示例。
3. `server.js:124-128` — `getCreativityPreset`：key 白名单与未知回退 balanced。
4. `server.js:137-150` — `buildCustomPrompt`：自定义世界提示词与格式分离的落脚点。
5. `server.js:156-165` — `describeOracleStrength`：0–100 → 4 档语义描述。
6. `server.js:167-176` — `extractJSON`：围栏 → 括号 → 直解析三级提取（含过期注释）。
7. `server.js:182-219` — `coerceNumber` / `safeNumber`：字符串逗号、布尔 0/1、钳制、旧值继承（及死参数）。
8. `server.js:228-272` — `sanitizeState`：两层不变量、flat 包装、标量类别 `{数值:n}`。
9. `server.js:274-284` — `normalizeApiUrl`：三种 URL 写法归一。
10. `server.js:286-346` — `POST /evolve` 前半：Env 回退、preset/custom、温度、强度、messages 组装、`response_format`。
11. `server.js:349-390` — `/evolve` 后半：fetch、上游错误透传、502 分支、响应 `{state,raw,warnings}`、500。
12. `server.js:392-421` — `summarizeWarnings`：结构/类型漂移告警（及其文案偏差）。
13. `public/index.html:391-418` — `INITIAL_STATE`、内存态清单、前端 `PRESETS`/`STRENGTH_TIERS`。
14. `public/index.html:483-583` — `saveConfig/loadConfig`（legacy 温度迁移）与客户端镜像 sanitizer。
15. `public/index.html:590-666` — `renderState/createCard` 差分动画与「规范化/原始输出」日志标签页。
16. `public/index.html:696-770` — `callEvolve`：请求体、legacy 响应兼容、状态替换顺序、错误处理。
17. `public/index.html:773-827` — 倒计时循环、暂停/立即演变、神谕发送与快捷键。
18. `test/server.test.js:67-91` — 用 `http://localhost:1` 连接拒绝验证 Env 默认回退的"零 mock"集成测试。
19. `test/server.test.js:203-291` — `sanitizeState` 8 例 + `summarizeWarnings` 5 例（规范化回归核心）。
20. `test/server.test.js:359-384` — `buildCustomPrompt` 4 例，其中 370-378 锁定「格式规则不进自定义提示词」。

## 14. 局限与未验证项

- **未运行**：未 `npm install`/`npm start`/`npm test`，未真实调用任何 LLM；本文所有运行时行为（`/evolve` 成功路径、上游状态透传、502 分支、前端动画、多标签页行为）均为静态阅读推断；52 个测试的存在与断言内容是逐行读出的，但未执行验证其通过。
- **未查看内容**：`docs/screenshots/*.png` 4 张截图未打开；`LICENSE` 与 `package-lock.json` 仅做了行数/头部统计，未逐行阅读。
- **浅克隆**：`.git/shallow` 存在，只见 1 个提交，无法从 git 历史核对功能演进顺序与是否曾有过被删的存档/历史模块；README 所述历史能力仅按现状核对。
- **28/29 对照来源**：§16 的跨项目对照基于 `reports/28-cultivation-world-sim/SUMMARY.md` 与 `reports/29-phos/SUMMARY.md` 两份报告工件（未重读其源码仓库，遵守只读本项目源码的边界），属模式层面的 [归纳]，不作源码级引用。
- **推断项汇总**：V8 字典模式内存布局、`file://` origin 为 `"null"`、贪婪正则失败、无超时导致循环停摆、模拟键膨胀导致 token 增长、Ollama/Azure 兼容性、Express 默认 100KB body 上限、非字符串字段抛 500——均已在正文标 `[推断]`/`[归纳]`。
- **文档与代码不一致**：见 §12 第 5/6/13/14/15/16 条。
- **无性能实测数字**：仓库无基准、无 token 统计、无成本数据；§8 只做结构化推断。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
浏览器加载 `public/index.html` → IIFE 依次 `loadConfig()`（读 `localStorage["worldbox_cfg"]`，失败/无值则 `setPreset("balanced")`，`public/index.html:497-536, 830`）→ `setLogMode("cleaned")`（`public/index.html:831`）→ `previousState = {}` → `renderState()` 以 `INITIAL_STATE` 画首帧卡片（`public/index.html:391-395, 590-628, 832-833`）→ `startCountdown()` 启动 1 秒定时器（`public/index.html:777-790, 834`）。服务端侧入口为 `node server.js` → `dotenv.config()`（`server.js:1`）→ 中间件 `cors/json/static`（`server.js:8-10`）→ `app.listen(3000)`（`server.js:423-428`）；首个"模拟帧"在倒计时归零后由 `callEvolve("")` → `POST /evolve` → `fetch` LLM → 规范化 → 渲染产生（`public/index.html:696-770, 785-788`）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
依赖链：**客户端计时器 → HTTP `/evolve` → 外部 LLM → 服务端规范化 → 客户端再规范化 → 状态替换 → 差分渲染**。具体：`setInterval` 递减 `countdown`（`public/index.html:781-785`）→ `stopCountdown()` → `callEvolve("")`（置 `requesting=true`、禁用按钮，`public/index.html:702-703`）→ 请求体取 `currentState/creativity/customTemp/customPrompt/strength`（`public/index.html:711-721`）→ 服务端 Env 回退、选 persona、算 temperature、拼 3 条 messages（`server.js:288-346`）→ LLM 返回 → `extractJSON` → `sanitizeState(newState, current_state)` → `summarizeWarnings` → 响应（`server.js:363-386`）→ 客户端 `sanitizeState(cleanedState, currentState)` → 写 lastLog/告警（`public/index.html:751-753`）→ `previousState = clone(currentState)` → `currentState = sanitized` → `tickCount++` → `renderState()`（`public/index.html:755-759`）→ `finally` 释放 `requesting` 与按钮（`public/index.html:766-769`）→ `.then(startCountdown)` 重开计时（`public/index.html:787`）。系统依赖：只有浏览器、本服务、LLM API 三者，无数据库/队列/后台任务。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
本项目**没有元素/物种/建筑/物品/事件的注册表或数据流程**——这些东西不是代码对象，只是 LLM 生成的状态键（`server.js:16-19` 允许任意大类/属性名）。可操作的等价路径有四种：① 想让某主题成为"默认世界内容"，写进预设 persona 的【数值规范】与 Few-shot 示例（`server.js:35-122`），自定义主题则走 `custom_prompt`（`server.js:137-150`）；② 新增一个创造力预设：在 `CREATIVITY_PRESETS` 加 `{label, temperature, persona}`（`server.js:35-122`），并同步前端 `PRESETS` 与 `.qp-btn` 按钮（`public/index.html:276-297, 406-411`）；③ 新增一种"玩家操作"：走神谕文本（`server.js:327`）或新增请求字段并在 `userMessage` 中注入、前端 `callEvolve` 请求体同步（`server.js:326-331`；`public/index.html:711-721`）；④ 想真正新增确定性机制（如建筑/事件对象）：需要在客户端持有额外状态并改写 `sanitizeState`/`renderState` 以及服务端契约，现有代码不提供扩展点——最小侵入点是前端 `currentState` 旁加一个独立对象（见问题 10）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
不适用：项目没有任何实体智能体、感知、目标或行动（全仓无对应符号）。最接近的"决策链"是：**玩家神谕/定时触发 → 服务端构造 LLM 请求 → LLM 依据 persona 与当前状态生成新状态 → 规范化 → 落地**（`public/index.html:696-770`；`server.js:286-390`）。没有"感知→计划→执行"分层，也没有失败重规划；唯一反馈回路是下一 tick 看到的新数值。

**(5) 实体如何存储、索引、查找、销毁？**
不适用：无实体表、无 ID、无索引。世界状态是嵌套对象（`server.js:228-272`），"实体"只体现为第二层属性键（如"人口""魔力觉醒者"）。查找 = 对象键访问（渲染时 `Object.keys` 遍历，`public/index.html:598-627`）；"新增" = LLM 输出一个新键（旧值为 `undefined` → 渲染 `flash-new`，`public/index.html:634-635`）；"销毁" = 下一轮输出不再包含该键（全量替换语义，`server.js:263-270`），无显式删除操作、无墓碑、无历史。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
不适用：没有网格/坐标/地图（`INITIAL_STATE` 仅 3 个数值，`public/index.html:391-394`）；无寻路、无空间索引、无缓存层。唯一"遍历"是 `sanitizeState` 对输出对象的两层 `Object.entries`（O(类别+属性)，`server.js:245-270`）与渲染的 O(类别×属性)（`public/index.html:598-627`）。

**(7) 世界如何生成、随机性/种子如何管理？**
世界初始态是前端硬编码 `INITIAL_STATE`（`public/index.html:391-394`），无生成器、无噪声、无种子；刷新即重置为该常量（`public/index.html:395, 830-834`）。随机性的**唯一来源**是 LLM 采样：预设温度 0.7/1.0/1.3/1.7（`server.js:37, 60, 81, 103`），自定义 0–2（`server.js:311-315`）；服务端不注入任何随机数，代码里无 PRNG、无 `seed` 字段、无日志回放，因此**不可复现、不可分支、不可比较反事实** [归纳]。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
**世界状态完全没有存档/读档**（`public/index.html:395` 内存变量，无持久化代码；§9）。只有配置存档：`localStorage["worldbox_cfg"]` 保存 `apiUrl/apiKey/model/tick/creativity/customTemp/customPrompt/strength`（`public/index.html:483-495`），`localStorage["worldbox_theme"]`（`public/index.html:461`）。"版本迁移"以三种软兼容实现：前端旧配置 `temperature`→最近邻预设（`public/index.html:516-523`）；后端缺失 `creativity`→balanced（`server.js:124-128`）；前端兼容旧后端裸状态响应（`public/index.html:742-749`）；后端把 flat 状态包一层（`server.js:242-249`）。一致性没有版本号或校验和，仅靠"尽量解析、失败回退旧值"。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
本项目瓶颈不在本地计算（仅 JSON 遍历，`server.js:228-272`），而在**外部 LLM 调用的延迟与成本**以及**无保护导致的循环停摆**。作者用的手段（证据）：① 不发送历史，每 tick 仅发当前状态（`server.js:326-331`），单次 prompt 体积与轮数无关；② 客户端 `requesting` 互斥 + 按钮禁用防止并发重复请求（`public/index.html:400, 688-693, 702`）；③ 状态值强转整数 + 两级降级，避免因脏数据引入重试（`server.js:182-272`）；④ 单次同步调用、无重试循环（`server.js:348-389`）。**未做**的手段（证据）：无 `max_tokens`/超时/AbortController（rg 零命中）、无键数上限、无服务端缓存/限流/队列、无退避（`public/index.html:787` 直接重开倒计时）。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
按侵入度从低到高：① **改神谕强度档位/描述**：改 `describeOracleStrength` 与前端 `STRENGTH_TIERS`/滑杆（`server.js:156-165`；`public/index.html:413-418, 245`）；② **加/改世界观档位**：在 `CREATIVITY_PRESETS` 加表项 + 前端按钮（`server.js:35-122`；`public/index.html:276-297`）或直接复用 custom 模式；③ **加一类"神谕"结构化参数**（如目标大类、作用范围）：在 `/evolve` 解构并拼进 `userMessage`，前端 `callEvolve` 请求体补字段（`server.js:291, 326-331`；`public/index.html:711-721`）；④ **加确定性"上帝权力"（如直接给某属性 +N、删键、触发灾难）**：因为世界状态在客户端且服务端无状态，最小侵入点是在前端对 `currentState` 做一次本地 mutation 后走 `renderState()` 与 `previousState` 差分（仿照 `public/index.html:751-759` 的更新序列），完全不改后端；若要持久化/多端，则必须新增服务端状态存储（现有架构没有）；⑤ **加事件日志/历史**：前端在 `callEvolve` 成功分支追加 append-only 数组（替换 `lastLog` 单条覆盖，`public/index.html:648, 661-664`），并决定是否回灌 prompt（`server.js:326-331`）——这是成本与连续性的第一权衡点。

## 16. LLM 世界模拟谱系对照：30 与 28 / 29

> 说明：本节 28/29 一栏的事实取自 `reports/28-cultivation-world-sim/SUMMARY.md` 与 `reports/29-phos/SUMMARY.md` 两份已完成报告工件（未重读其源码仓库，遵守只读本项目源码的边界），用于模式提炼，属 [归纳]。

### 16.1 三项目定位对照

| 维度 | 28 cultivation-world-sim | 29 phos | **30 worldbox-llm（本项目）** |
|---|---|---|---|
| 规模 | 3,618 文件；`src/` 376 个 py 约 51k 行 + 32k 行测试 | 79 文件约 12.1k 行代码 + 15.6k 行 JSON | **13 文件；手写代码 1,661 行（3 文件）** |
| 状态表示 | 强类型领域对象（修士/宗门/功法…）+ SQLite 事件表 | 会话 JSON dict + 显式事件/外交/地区字段 | **两层嵌套 `{大类:{属性:整数}}` 开放 schema，无实体** |
| 谁做状态转移 | LLM 从"合法动作+合法参数"里选；规则引擎裁决结算 | LLM 产出结构化增量（narrative/relation_changes/future_events…）；确定性引擎复利/钳制/日历 | **LLM 直接产出完整新状态；除类型与 [0,1e6] 钳制外无任何规则** |
| 输出契约与容错 | 动作注册表 + 参数候选白名单 + `can_possibly_start/can_start` 二次校验；失败只丢计划 | 单块 JSON + 字段归一化 + 双层 clamp；失败静默归零 | **自然语言文本契约 + `response_format:json_object` + `extractJSON→sanitizeState→warnings` 三级降级** |
| 历史/记忆 | SQLite 事件表 + 观察者 1 跳传播 + 事实/故事分层 | `nation_brief`（静态史实要点）+ 每 3 回合 LLM 压缩的 `dynamic_brief` + `PendingConsequence` 延迟后果队列 | **无历史、无记忆：每 tick 只发当前数值快照** |
| 持久化/存档 | SQLite + 按 section 的存档/读档 | JSON 文件 + 最近 10 份回合快照 + 原子写 | **无世界存档；仅 localStorage 配置** |
| 确定性/随机 | `test_mode` 下确定性 fallback，可整局离线跑 | 无种子/回放（有固定种子地图生成脚本） | **仅 LLM temperature（0.7–1.7 / custom 0–2）；无种子/回放/分支** |
| 成本控制 | 统一 LLM 网关（任务档位、全局信号量默认 10、重试 3 次、测试模式不触网）+ 背景板 NPC 零 LLM 层 | 控制 LLM 调用频率（摘要每 3 回合、事件按需） | **几乎无：未设 `max_tokens`/超时/限流；靠"无历史"把单次请求控制在"2 条 system + 1 份状态"** |
| 测试 | 完整测试体系 | 无测试 | **52 个后端 `node:test` 单测（解析/规范化/预设/强度/URL），零 mock、零网络** |
| 主要缺口 | 死代码/死配置、孤儿异步任务、全局静态状态 | 战争/制裁等状态不可达、枚举契约漂移、大量"只显示不生效" | **无持久化/无历史/无鉴权/无超时与成本上限/开放 schema 键漂移/双端逻辑漂移** |

### 16.2 谱系中的位置与共性模式

- **位置**：30 是这一谱系的"零点/最纯样本"——**把 LLM 当成整个世界的转移函数 `S_{t+1} = LLM(S_t, oracle_t, persona)`**，不做规则裁决、不做事件层、不做持久化；因此它用约 1.7k 行代码换来了 28/29 用数万行换不到的两个属性：**任何情况下 UI 可渲染（纵深规范化）**与**世界内容/styles 可零代码扩展（prompt 即内容）**。反过来，28/29 用数万行解决的正是 30 没做的三件事：**规则裁决与合法性**、**历史/记忆与因果**、**持久化与可复现** [归纳]。
- **共性模式 A（LLM 输出永远不可信 → 结构化契约 + 解析容错 + 降级）**：三者都先给 LLM 一个结构化输出契约，再用代码兜底：30 时间级 `sanitizeState`+旧值继承（`server.js:228-272`）；29 解析层与引擎层双重 clamp；28 动作白名单 + `can_start` 二次校验 + `test_mode` fallback。
- **共性模式 B（状态可 JSON 序列化 + 前后端分离 + 单入口编排）**：30 的 `/evolve` 与 29 的 `/simulate`/`/action`、28 的相位管线一样，都是"入口 → 拼上下文 → LLM → 解析 → 落地"的单一漏斗；差别在于 30 把"落地"放在浏览器内存。
- **共性模式 C（把随机性交给 LLM 参数而非 PRNG）**：30 只有 temperature 预设；29 无种子回放；28 仅测试模式确定。确定性/回放在这一谱系普遍缺失，是可迁移的空白点。
- **30 独有的有效核**：① 两条 System 消息的"内容/格式隔离"与可测性（`server.js:333-342`、`test/server.test.js:370-378`）；② 告警+原始输出双通道诊断（`public/index.html:310-318, 647-681`）；③ 神谕强度语义化档位注入（`server.js:156-165`）；④ 状态差分动画让"纯数字字典"也具备可读的反馈（`public/index.html:630-644`）。这四点 28/29 的报告中均未以同等轻量的形式出现。
- **30 独有的风险**：因为世界态 schema 完全开放，LLM 可任意新增/改名/遗漏键（§12.15），长期推演易出现"键膨胀与失忆"；而 28/29 都在用注册表/白名单/字段归一化对抗同类漂移——30 恰好在这一点上最脆弱 [归纳]。

### 16.3 对自研路线的组合建议（基于三者模式）

1. **起步骨架借 30**：无状态单端点 + 两层数值态契约 + 三级降级解析 + 双 System 消息隔离 + 客户端 tick 调度器，先把"可运行、不崩、可调试"做到（`server.js:167-272, 333-346`；`public/index.html:696-790`）。
2. **第一层加固借 29**：在 30 的 sanitize 之上补"结构性不变量"——字段/键白名单、别名归一、缺键回填、delta 钳制、`PendingConsequence` 延迟后果与 `brief` 记忆摘要，并把 tick 编号/时间注入 prompt（30 目前缺失，`server.js:326-331`）。
3. **第二层演化借 28**：当世界需要真正的多实体/宏观规则时，把"LLM 自由产出新状态"降级为"LLM 从合法动作/参数里选或产出受限增量、规则裁决"，同时上线事件表 + 存档快照 + 确定性种子/测试模式。
4. **部署侧三项目共缺，必须自补**：超时/取消/`max_tokens`/限流/鉴权（30 全缺，§8、§12.7-10）、`schemaVersion` 集中迁移、前后端共享单一契约源（避免 30 的双写漂移）。
