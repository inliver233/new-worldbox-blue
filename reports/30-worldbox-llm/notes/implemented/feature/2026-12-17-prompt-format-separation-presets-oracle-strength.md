# Agent Note: 内容/格式双 System 消息隔离 + 创造力预设与神谕强度

Status: implemented

## Problem

玩家需要能定制"世界是什么味道"（写实、奇幻、疯狂，或自己写一段世界设定），同时 LLM 必须稳定输出合法 JSON 才能驱动状态更新。如果把玩家可控的世界提示词与输出格式约束写进同一段 system 文本，用户文本就可能覆盖、稀释或改写格式要求；另外，单靠 temperature 滑杆无法让世界从写实变成奇幻（温度只改采样随机性），而裸数字「神谕强度 50」对模型也不稳定。需要同时解决：可定制的世界风格、不可放松的输出契约、以及可理解的影响幅度。

## Decision

- **两条独立 System 消息的固定布局**：`payload.messages = [{role:"system", content:personaContent}, {role:"system", content:SHARED_CONSTRAINTS}, {role:"user", content:userMessage}]`（`server.js:333-344`）。
  - 第一条只讲世界内容与风格：预设 persona 或 `buildCustomPrompt(custom_prompt)`；后者把玩家文本放入【自定义世界提示词】块，空文本用兜底句，并在文末提醒"紧随其后的【输出规范】不可改变"（`server.js:137-150`）。
  - 第二条 `SHARED_CONSTRAINTS` 只讲输出格式与数值范围（`server.js:12-26`），永远位于自定义文本之后且是独立消息。
  - 第三条 user 消息承载「神谕 + 强度 + 当前世界状态 JSON」（`server.js:326-331`）。
- **创造力预设 = (label, temperature, persona) 绑定**：`CREATIVITY_PRESETS` 含 `realistic(0.7)/balanced(1.0)/fantasy(1.3)/chaotic(1.7)` 四套人格，每套含风格、【数值规范】、【推演规则】与两段 Few-shot（`server.js:35-122`）；`getCreativityPreset` 对未知或缺失 key 回退 `balanced`（`server.js:124-128`）。
- **自定义模式**：`creativity === "custom"` 时使用 `buildCustomPrompt(custom_prompt)`，温度由客户端提供并钳到 [0,2]、默认 1.0（`server.js:306-315`）；预设模式下显式 `temperature` 覆盖预设默认值（`server.js:316-321`）。前端在预设模式不发送 `temperature`（`public/index.html:716`），只发 key。
- **神谕强度语义化**：`describeOracleStrength(v)` 把 0–100 四舍五入并钳制后映射为四档——`<=25` 微弱、`<=50` 普通、`<=75` 强烈、否则颠覆；缺失/空/非有限值回退 50 普通（`server.js:156-165`）。仅当 `user_prompt` 非空时，以 `神谕强度：${value}/100（${level}）—— ${desc}` 注入 user 消息（`server.js:326-330`）。前端滑杆 0–100、step 5、默认 50（`public/index.html:245, 448-455`），档位表 `STRENGTH_TIERS` 与后端边界一致（`public/index.html:413-418`）。
- **JSON 模式**：请求带 `response_format: {type:"json_object"}`（`server.js:343`）。

## 前提与边界

- 前端另有一份 `PRESETS` 标签/温度副本（`public/index.html:406-411`），仅用于旧配置迁移时按温度找最近预设（`public/index.html:516-523`），权威预设与温度仍在服务端。
- 强度仅有四档，且只作为文字进入 prompt，没有代码侧的数值变化幅度约束；档位边界在前后端各写一份。

## Alternatives considered

- **把自定义世界提示词与格式约束合并进同一条 System 消息** — 最强论据：少一条消息、模型注意力集中、减少"跨消息遵守不同指令"的不确定性；但合并后用户文本可覆盖或放松格式规则（提示词冲突），项目用注释写明"kept as its OWN system message, separate from SHARED_CONSTRAINTS … so a user prompt can never loosen the rules"（`server.js:130-136`），并用测试锁定 `buildCustomPrompt` 不包含格式细则（`test/server.test.js:370-378`），因此拒绝。
- **用 JSON Schema / function calling 强约束输出** — 最强论据：结构化输出由服务端校验保证，不必依赖自然语言约束和事后清洗；但项目定位"兼容任意 OpenAI 兼容接口"（`README.md:54`），选择更通用的 `response_format: json_object` + 文本契约 + 事后规范化（`server.js:12-26, 343`）；代码中没有任何 `json_schema`/`tools` 字段。README 把这条路线描述为"JSON Schema 约束"（`README.md:43`），属宣传口径与实现的偏差。
- **只用一个 temperature 旋钮表达创造力，不绑定 persona** — 最强论据：参数最少、无需维护多套提示词；但温度只改变采样随机性，无法让世界允许魔法/龙族或极端数值跳跃，因此每个预设都配了专属 persona 与 Few-shot（`server.js:35-122`）。预设模式对显式 temperature 未做 [0,2] 钳制（`server.js:316-321`）是该路线的残留妥协。
- **把强度数值 0–100 原样塞给模型，不做分档** — 最强论据：信息无损、无需维护档位文案；但模型对裸数字解释方差大，项目将其离散为带语义描述的档位（`server.js:156-165`），前端也只显示四档标签。

## Consequences

- **收益**：玩家自定义世界风格不会击穿 JSON 输出契约，且该不变量有回归测试；`creativity` 一个 key 即可切换四套有主题语义的世界动力学；未知/旧请求自动回退 `balanced`；神谕强度对模型是可解释的自然语言量级；四档边界可单测。
- **代价与已知上限**：预设与档位边界在前后端各有一份，改档位需两端同步；自定义提示词进入 system 消息，仍是模型可读的受控文本，无子串级防注入校验；Few-shot 示例自身诱导属性键漂移（"食物"与"粮食产量"并存，`server.js:52, 55`）；预设模式显式温度未钳制，与 README"0–2"不一致；未设 `max_tokens`。**重访信号**：切换到支持 `json_schema` 的端点、或需要按地区/国家动态拼上下文与更强改名控制时，重审本决定并同步修正文档口径。

## Verification

- `test/server.test.js:293-323`（预设查找、未知/缺失回退、四预设温度 `[0.7,1.0,1.3,1.7]` 单调、persona 均提到 `user_prompt`）。
- `test/server.test.js:325-357`（强度四档边界 25/26/50/51/75/76、钳制、取整、默认 50、描述非空）。
- `test/server.test.js:359-384`（自定义提示词包含用户文本、空值兜底、**不包含格式细则**、返回字符串）。
- 运行：`npm test`（`package.json:8`）。
