# Agent Note: 零 mock、零网络的 node:test 解析/规范化回归测试

Status: implemented

## Problem

后端真正容易被模型输出打坏的地方集中在解析、强制类型转换、结构归一、预设选择、强度分档与 URL 补全，这些都是纯函数；而 `/evolve` 的成功路径依赖外部 LLM 服务，若不联网就无法端到端验证。在没有测试框架依赖、没有 LLM 凭证的条件下，需要一套可离线、可重复的测试守住这些边界，并证明参数校验/Env 回退/格式隔离等 HTTP 层不变量。

## Decision

- **测试框架**：使用 Node 内置 `node:test` 与 `node:assert/strict`，不引入 jest/vitest/supertest；`npm test` 直接 `node --test test/server.test.js`（`package.json:8`；`test/server.test.js:1-3`）。
- **被测入口**：`server.js` 仅在 `require.main === module` 时 `app.listen`（`server.js:423-428`），并以 `module.exports = app` 加挂 9 个纯函数导出（`extractJSON`、`normalizeApiUrl`、`coerceNumber`、`safeNumber`、`sanitizeState`、`summarizeWarnings`、`getCreativityPreset`、`describeOracleStrength`、`buildCustomPrompt`，`server.js:430-439`），供测试直接 require（`test/server.test.js:5-6`）。
- **HTTP 集成**：`before` 里 `app.listen(0, done)` 由系统分配端口、`after` 关闭（`test/server.test.js:31-37`）；用 `node:http` 手写 `request(server, method, path, body)` 辅助函数返回 `{status, body, headers}`（`test/server.test.js:8-26`）。覆盖缺席必填字段 400、空请求体 400、CORS `*`、非法 URL 400（`test/server.test.js:39-65`）。
- **Env 默认回退不 mock fetch**：临时写入 `DEFAULT_API_URL=http://localhost:1`、`DEFAULT_API_KEY=sk-default`、`DEFAULT_MODEL=default-model`，发只含 `current_state` 的请求，断言 `res.status !== 400`（说明已越过缺参守卫），随后手动恢复原 env（`test/server.test.js:67-91`）。
- **纯函数用例分布**（共 10 个 describe、52 个 `it`）：`extractJSON` 4（`94-115`）、`normalizeApiUrl` 7（`117-148`）、`coerceNumber` 6（`150-183`）、`safeNumber` 3（`185-201`）、`sanitizeState` 8（`203-264`）、`summarizeWarnings` 5（`266-291`）、`getCreativityPreset` 5（`293-323`）、`describeOracleStrength` 5（`325-357`）、`buildCustomPrompt` 4（`359-384`）。
- **契约型断言**：例如自定义提示词"不含格式细则"的否定断言（`test/server.test.js:370-378`）、预设温度单调递增（`312-315`）、强度边界 25/26/50/51/75/76（`337-346`）。

## 前提与边界

- 全仓不触网、不 mock LLM；因此 `POST /evolve` 的 200 成功路径、`response_format` 行为、`raw/warnings` 端到端串联没有自动覆盖。
- 前端内联脚本没有测试；客户端镜像 `sanitizeState` 的漂移未被测试发现（见 `server.js:257` 与 `public/index.html:575-577`）。

## Alternatives considered

- **引入 jest/vitest + supertest 并 mock `fetch` 测成功路径** — 最强论据：能覆盖 200、502、上游透传等全部 HTTP 分支，并断言 payload 内容；但项目坚持"测试用内置 `node:test`，无需额外安装依赖"（`README.md:243-247`、`package.json:6-9`），为了零测试依赖放弃了成功路径的自动覆盖。
- **启动真实 LLM 的集成测试** — 最强论据：能验证提示词质量与真实输出分布；但非确定、慢、需要密钥与费用，不适合作为常规回归，故不做。
- **不写测试，靠手工联调** — 最强论据：MVP 只有 3 个代码文件、节奏快；但规范化与降级分支众多（52 个用例所覆盖的边界），手工难以回归，作者选择了覆盖纯函数的密集单测。

## Consequences

- **收益**：52 个用例把解析、类型转换、钳制/继承、结构归一、告警、预设回退、强度分档、URL 补全与格式隔离全部锁成可离线重复的回归；零测试依赖，`node --test` 即可运行。
- **代价与已知上限**：成功路径与 `warnings` 响应契约没有自动测试；env 回退测试修改全局 `process.env` 且依赖 `localhost:1` 连接被拒绝（不同环境下行为需留意）；`safeNumber` 的 `fallbackKeys` 分支未被测试也未在生产使用；前端 sanitizer 无测试导致双端漂移未被发现。**重访信号**：更换 LLM SDK/适配器、拆分前端模块、或需要在 CI 中做端到端回归时，补注入式 transport 替身与共享 sanitizer 测试向量。

## Verification

- 运行 `npm test`（等价 `node --test test/server.test.js`，`package.json:8`）；当前快照共 10 个 `describe`、52 个 `it`（`grep -c "  it(" test/server.test.js` = 52）。
- 关键断言锚点：`test/server.test.js:39-91`（HTTP）、`94-148`（提取与 URL）、`150-291`（数值与结构规范化）、`293-384`（预设/强度/自定义提示词隔离）。
- 本次调研未执行测试（遵守只读与不运行仓库脚本的边界），以上通过性为静态核对。
