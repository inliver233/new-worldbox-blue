# 30-worldbox-llm 精炼摘要

- 项目：HaveCake/worldbox（README 名「🌍 WorldBox — 上帝模拟器」） | 来源：https://github.com/HaveCake/worldbox | commit：`3d3c6916ea2a7ebdbaaaee5d90b145fe888ac742`（2026-08-29，浅克隆仅 1 提交） | 许可证：GPL-3.0
- 技术栈：Node.js ≥18 + Express 4 + cors + dotenv（后端 1 文件）；零框架纯 HTML/CSS/JS 单页（前端 1 文件）；任意 OpenAI 兼容 Chat Completions；Node 内置 `node:test` | 规模：13 文件，手写代码 3 文件 1,661 行（`server.js` 439、`public/index.html` 838、`test/server.test.js` 384），52 个后端单测
- 架构范式：无状态 BFF 代理 + 单端点 RPC + 声明式提示词配置表 + 纯函数规范化管道；无 ECS/Actor/规则引擎/数据库
- 一句话定位：LLM 驱动的极简文字上帝模拟器——玩家发神谕或等待客户端定时 Tick，后端把「当前世界状态 JSON + 神谕」拼成提示词交给 LLM，LLM 直接输出新的两层嵌套数值 JSON 作为下一状态，双端规范化后以卡片渲染
- 成熟度：小型实验性 MVP/在线演示站（单文件前后端、无持久化无鉴权、无 TODO/FIXME）

## 五大精华
1. **两层嵌套数值态 = 最小可渲染世界契约**：世界是 `{大类:{属性:0..1,000,000 整数}}`，服务端 `sanitizeState` 保证根为对象、恰两层、叶子有限整数（`server.js:12-26, 228-272`）；无实体、无地图、无种子。
2. **内容/格式双 System 消息隔离**：人格（预设或 `buildCustomPrompt`）与 `SHARED_CONSTRAINTS` 分属两条独立 system 消息，用户自定义世界提示词永远无法放松 JSON 契约，且被测试锁定（`server.js:333-344`、`test/server.test.js:370-378`）。
3. **三级降级解析链**：`extractJSON`（围栏→花括号→直解析）→ `sanitizeState`（`coerceNumber`/`safeNumber`：钳制→继承旧值→0，flat 自动包"世界状态"）→ `summarizeWarnings`，并回传 `raw` 与 `warnings` 供 UI 告警/对照（`server.js:167-272, 380-421`；`public/index.html:647-681`）。
4. **无状态单端点 + 客户端拥有世界与时钟**：`POST /evolve` 每次只做「拼 prompt→调 LLM→规范化」，无服务端状态；浏览器 `setInterval` 1 秒倒计时 + `requesting` 互斥驱动自动演化（`server.js:286-390`；`public/index.html:696-790`）。代价：刷新即回 `INITIAL_STATE`，无存档/历史/多端同步。
5. **创造力=(persona,temperature) 预设 + 神谕强度 4 档语义化**：写实/均衡/奇幻/疯狂四套人格配 0.7/1.0/1.3/1.7 温度，custom 模式温度 0–2 + 自定义世界提示词；`oracle_strength` 0–100 映射「微弱/普通/强烈/颠覆」描述注入（`server.js:35-165, 306-331`；`public/index.html:413-455`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 「钳制→继承旧值→0」的值兜底顺序：LLM 偶发脏值不致世界退化（`server.js:202-219, 240-269`）
- [Must] 双 System 消息内容/格式隔离 + 契约测试（`server.js:333-344`、`test/server.test.js:359-384`）
- [Must] 约 50 行客户端 tick 调度器：倒计时+互斥+暂停/立即演变/神谕三入口重置计时（`public/index.html:773-817`）
- [Must] `raw + warnings + 清洗后 state` 三件套响应契约，让规范化可观测（`server.js:380-386`、`public/index.html:647-681`）
- [Should] 预设表绑定 persona+温度、自定义世界提示词、神谕强度分档（`server.js:35-165`）；状态差分动画（`public/index.html:630-644`）；URL 规范化 + `.env` 默认凭据回退（`server.js:274-290`）

## 避坑与不要照抄 Top 3
- **无持久化/无历史/无超时**：刷新归零（`public/index.html:395, 830-834`）；"运行日志"只存最后一条响应（`public/index.html:648, 661-664`）；无 `max_tokens`/`AbortController`（全仓零命中），挂起请求会经 `requesting` 锁死循环（`public/index.html:702, 767, 782`）。
- **公共部署=共享 Key 消耗器**：`cors()` 全开、`/evolve` 无鉴权限流，配置 `DEFAULT_API_KEY` 后任意调用者可省略 `apiKey` 借用（`server.js:8, 288-295`）；API Key 明文 localStorage 并每请求上送（`public/index.html:493-494, 712-714`）。
- **双份逻辑漂移 + 死代码**：服务端/客户端 `sanitizeState` 对标量大类处理不一致（`server.js:257` vs `public/index.html:576`）；`safeNumber` 第三参 `fallbackKeys` 从未被传（`server.js:202, 212-217`）；`extractJSON` 注释承诺的 `&#44;` 处理不存在（`server.js:168`）；warnings 文案称"重置为 0"实际继承旧值（`server.js:407` vs `209-210`）。

## 独特亮点（其他项目没有的）
- 把"任何脏输出都可渲染"做成显式不变量与 UI 可见的告警/原始输出双通道，在三个 LLM 世界模拟项目里容错链路最轻量完整。
- 神谕"影响强度"滑杆→4 档自然语言描述注入，把连续数值变成模型可稳定理解的语义档位。
- 预设=人格+温度绑定，把一维 temperature 升级为有主题语义的世界动力学旋钮；自定义提示词以独立 system 消息与格式契约并存。
- 差分卡片动画（▲/▼/新增闪烁）让纯数字字典也有可读反馈；三处无版本号的 legacy 软兼容（旧配置温度→最近邻预设、缺失 creativity→balanced、旧裸状态响应/flat 态）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 起步骨架可借 30：保留两层数值态 + 三级降级解析 + 双 System 隔离 + 客户端调度器，先做到"能跑、不崩、可调试"。
- 立即补 30 缺的四件套：超时/取消、`max_tokens`、鉴权/限流、`schemaVersion`；并把 tick 编号/时间注入 prompt（当前 `userMessage` 只有神谕+状态，`server.js:326-331`）。
- 开放 schema 必有代价：把"全量替换"改为"prev 键并集合并 + 别名表 + delta 钳制"，否则键膨胀与失忆（对比 28/29 的注册表/白名单/双层 clamp）。
- 前后端只保留一份契约与档位表（生成或共享模块），不要像本项目双写预设/边界/sanitizer。
- 历史与因果在 30 中为零：下一步应加 append-only 事件日志与轻量摘要（呼应 29 的 `dynamic_brief`/`PendingConsequence` 与 28 的事件表）。

## 局限与未验证项
- 未运行代码/测试/LLM，运行时行为均为静态推断（file:// 回退失效、贪婪正则失败、挂起锁死、Ollama/Azure 兼容性等已标 `[推断]`）。
- 未查看 4 张截图；`LICENSE`/`package-lock.json` 仅统计；浅克隆仅 1 提交，无法核对演进史。
- README 与实现有偏差："JSON Schema 约束"实为自然语言契约 + `response_format:json_object`（`README.md:43` vs `server.js:343`）；"支持 Ollama"但强制 `response_format` 与非空 apiKey（`server.js:293, 343`）；"绝不中断推演"在非 JSON 时返回 502（`server.js:373-375`）。
- 28/29 对照取自其 `SUMMARY.md` 报告工件（未重读源码），仅作模式归纳。

## 关键源码路径
- `server.js:12-26` — `SHARED_CONSTRAINTS` 输出格式契约
- `server.js:35-122` — `CREATIVITY_PRESETS` 四套人格+温度+Few-shot
- `server.js:137-165` — `buildCustomPrompt`、`describeOracleStrength`
- `server.js:167-272` — `extractJSON`/`coerceNumber`/`safeNumber`/`sanitizeState`
- `server.js:286-390` — `POST /evolve` 全流程
- `server.js:392-421` — `summarizeWarnings`
- `public/index.html:391-418` — `INITIAL_STATE`、前端预设/档位副本
- `public/index.html:483-583` — `saveConfig/loadConfig` 与客户端镜像 sanitizer
- `public/index.html:590-666` — 差分渲染与日志标签页
- `public/index.html:696-790` — `callEvolve` 与倒计时循环
- `test/server.test.js:203-291` — `sanitizeState`/`summarizeWarnings` 回归
- `test/server.test.js:359-384` — 自定义提示词与格式隔离测试

## 置信度与推荐精读指数
- 置信度：高（6 个文本文件全文精读、52 个测试逐条核对、所有结论带 `路径:行号`；仅未运行与 4 张截图未看） | 精读指数：★★☆（工程范式可借鉴，规则/持久化需重做） | 原文报告：`reports/30-worldbox-llm/REPORT.md`（约 10,600 中文字；配套 `ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`EXTRA_INDEX.md`、`notes/` 4 篇、`DEEP_DIVE_lineage_28_29_30.md`）
