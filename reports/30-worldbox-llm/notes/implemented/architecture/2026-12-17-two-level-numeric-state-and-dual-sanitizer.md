# Agent Note: 两层嵌套数值世界态与前后端双份规范化

Status: implemented

## Problem

在本项目中，世界的下一状态完全由 LLM 自由生成：模型可能返回非对象、数组、null、布尔、字符串、NaN/Infinity、三层以上嵌套，或者把「大类」写成标量。前端渲染与下一轮提示词都假定世界状态是「大类 → 属性 → 数值」的两层结构；任何一次脏输出如果直接进入 `currentState`，卡片渲染会崩、后续 prompt 也会被污染，推演随之中断。需要一个"无论模型吐出什么，都能产出可渲染世界状态"的不变量与归一管道。

## Decision

世界状态被固定为两层嵌套的整数字典，并经前后端两份实现做纵深防御：

- **契约**：`SHARED_CONSTRAINTS` 规定顶层为「大类」、第二层为「属性」、叶子必须是有限数字，结构只允许两层，禁止数组/null/布尔/字符串，数值范围 0 到 1,000,000（`server.js:12-26`）。
- **服务端归一管道**：`extractJSON`（围栏 → 花括号 → 直接解析，`server.js:167-176`）→ `sanitizeState(state, prevState)`（`server.js:228-272`）：
  - 根非普通对象时递归使用 `prevState`，否则返回默认 `{"世界状态":{"稳定性":100}}`（`server.js:231-235`）；
  - `Object.values(state).some(v => typeof v === "object" && v !== null && !Array.isArray(v))` 判定嵌套/扁平；扁平态整体包到 `"世界状态"` 下（`server.js:240-249`）；
  - 大类值为标量/数组时包成 `{数值: n}`（`server.js:254-259`）；
  - 叶子经 `safeNumber(value, prevValue)`：`coerceNumber` 接受有限数字、去逗号/空白的数字字符串、布尔→1/0；有效则 `Math.round(Math.max(0, Math.min(1000000, n)))`，无效则继承同键旧值，再退 0（`server.js:182-219`）。
- **告警与原始输出**：`summarizeWarnings(newState, sanitized)` 生成中文告警数组（`server.js:392-421`）；响应固定为 `{state, raw, warnings}`（`server.js:380-386`）。
- **客户端镜像**：`public/index.html` 内保留同构的 `coerceNumber/safeNumber/isNestedState/sanitizeState`（`public/index.html:539-583`），对响应再洗一遍后才替换 `currentState`（`public/index.html:751-759`）；告警条与「规范化/原始输出」双标签页呈现诊断信息（`public/index.html:647-681`）。
- **逐值告警**：非数字字符串、布尔、数组分别生成告警文案（`server.js:402-417`）。

## 前提与边界

- 这是**全量替换**语义：`sanitizeState` 只遍历新输出的键，模型本轮漏写的属性/大类直接消失，旧值继承只对"同键存在但值非法"生效（`server.js:253-270`）。
- 键名完全开放：没有注册表、别名归一、单位或变化率约束；示例中已出现"食物/粮食产量"并存的同义键（`server.js:52, 55`）。

## Alternatives considered

- **严格 schema 校验，不合规就拒绝并报错** — 最强论据：数据最干净、不会静默漂移，模型问题暴露得最直接；但项目目标写明"任何不规范输出都被规范化成合法状态，绝不中断推演"（`README.md:42`、`server.js:222-227`），拒绝会让一次抽风直接中断体验，因此选择事后规范化而非事前拒绝。
- **只输出单层扁平 `{属性: 数值}`** — 最强论据：结构更简单、token 更少、解析更容易；但 UI 用大类做折叠分组卡片（`public/index.html:598-621`），且真实请求体是两层结构，因此保留两层；同时把扁平输入作为兼容形态包装成 `{"世界状态": …}`（`server.js:242-249`），而不是彻底拒绝。
- **只做服务端规范化，前端信任后端契约** — 最强论据：单一数据源，不会出现两份实现漂移；但前端还要兼容"旧后端直接返回状态对象"的响应格式（`README.md:217`、`public/index.html:742-749`），且作者选择纵深防御，于是在两端各写了一份（`server.js:226` 注释自述与客户端行为一致）。

## Consequences

- **收益**：LLM 的任何结构/类型漂移都会落成合法两层数值态，卡片 UI 与下一轮 prompt 都不会因数据问题崩溃；`warnings` 与 `raw` 让规范化可观测、可与原始输出逐条对照；旧状态继承避免单点脏值把世界清零。
- **代价与已知上限**：两份实现已经分叉——服务端对标量大类包 `{数值: n}`（`server.js:257`），客户端直接写标量（`public/index.html:575-577`），与 `server.js:226` 注释"行为一致"不符；`safeNumber` 的第三参 `fallbackKeys` 在所有调用点都未被传入，是死分支（`server.js:202, 212-217`）；告警只查类型不查数值越界/取整/继承，且"已重置为 0"文案与实际继承旧值不符（`server.js:406-407` 对照 `server.js:209-210`）；全量替换 + 开放键导致漏键即丢、改名即新键。**重访信号**：出现键漂移/同义键膨胀、或引入存档/多端一致时，必须收敛为服务端单一实现并补 prev 键并集合并与别名表。

## Verification

- `test/server.test.js:203-264`（`sanitizeState` 8 例：非对象根、旧态回收、字符串数字/负值/乱码/null/数组、有限数保证、旧值继承、flat 包装、标量大类 `{数值:0}`）。
- `test/server.test.js:150-201`（`coerceNumber` 6 例、`safeNumber` 3 例：NaN/Infinity、逗号、布尔、钳制、回退）。
- `test/server.test.js:266-291`（`summarizeWarnings` 5 例）。
- 执行入口：`npm test` = `node --test test/server.test.js`（`package.json:8`）。前端镜像无自动测试。
