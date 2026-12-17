# 30-worldbox-llm 逐文件精读台账（READING_LOG）

> 只读 `repos/30-worldbox-llm`；未运行仓库代码/测试。仓库极小（非 `.git` 文件 13 个），所有文本文件均全文精读，二进制文件未查看内容。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `server.js` | 439 | 全文（分段 Read 1–439） | 后端：提示词/解析规范化/HTTP 端点/导出 | ① 两层嵌套数值态契约 `SHARED_CONSTRAINTS` 与 4 套人格预设+温度；② `extractJSON→sanitizeState→summarizeWarnings` 降级链；③ 双 System 消息内容/格式隔离；④ 无状态 `/evolve`、Env 回退、`{state,raw,warnings}`；⑤ 死参数 `fallbackKeys`、过期 `&#44;` 注释、warnings 文案偏差 | `server.js:12-26, 35-165, 167-284, 286-390, 392-421, 423-439` |
| `public/index.html` | 838 | 全文（分段 Read 1–420、421–838） | 前端：SPA、tick 调度、状态持有、镜像校验、渲染、日志、配置 | ① 客户端 `setInterval` 倒计时 + `requesting` 互斥 + 三入口控节拍；② `previousState` 差分动画（▲▼/flash）；③ 镜像 `sanitizeState` 已与服务端漂移；④ localStorage 存配置含明文 apiKey；⑤ `file://` origin 判断失效；日志仅存最后一条响应 | `public/index.html:273-318, 391-418, 483-583, 590-666, 696-790, 796-834` |
| `test/server.test.js` | 384 | 全文（分段 Read 1–384） | 后端测试：`node:test` 10 describe / 52 it | ① 零 mock 零网络的纯函数+HTTP 测试策略；② env 回退用 `http://localhost:1` 连接拒绝验证；③ 隔离不变量测试（`buildCustomPrompt` 不含格式细则）；④ 未覆盖 200 成功路径与前端 sanitizer | `test/server.test.js:8-37, 28-92, 94-291, 293-384` |
| `README.md` | 252 | 全文 | 文档：定位/特性/配置/API/结构/测试 | ① 宣称"JSON Schema 约束""兼容任意 OpenAI 兼容接口（含 Ollama）""绝不中断推演"与实现存在偏差；② API 文档字段与错误码；③ 三处 legacy 兼容说明；④ API 请求体额外字段（creativity/custom_prompt/oracle_strength）未列入 API 参考表 | `README.md:37-55, 58-66, 108-155, 171-217, 221-247` |
| `package.json` | 18 | 全文 | 构建元数据：脚本/依赖/引擎 | 依赖仅 express/cors/dotenv；`npm test` = `node --test test/server.test.js`；engines node ≥18 | `package.json:4, 6-17` |
| `.env.example` | 8 | 全文 | 部署配置模板 | `DEFAULT_API_URL/KEY/MODEL` 三项服务端默认值 | `.env.example:6-8` |
| `.gitignore` | 4 | 全文（cat 查看） | 仓库忽略规则 | 忽略 `node_modules/`、`.env`、`.env.*` 但保留 `!.env.example` | `.gitignore:1-4` |
| `LICENSE` | 674 | 检索/头部（统计行数） | 许可证 | GPL-3.0 全文，未逐行细读 | 文件头；`README.md:251-253` |
| `package-lock.json` | 870 | 检索/统计（未逐行） | 依赖锁定 | 仅确认存在与行数（870 行）；依赖版本以 `package.json` 为准 | 文件级 |
| `docs/screenshots/home.png` | 二进制 | 未查看内容 | README 截图 | 主页（世界状态与创造力预设） | `README.md:19` |
| `docs/screenshots/custom-creativity.png` | 二进制 | 未查看内容 | README 截图 | 自定义创造力面板（温度+世界提示词） | `README.md:23` |
| `docs/screenshots/custom-world.png` | 二进制 | 未查看内容 | README 截图 | 自定义世界推演（蒸汽朋克示例） | `README.md:27` |
| `docs/screenshots/settings-modal.png` | 二进制 | 未查看内容 | README 截图 | 设置弹窗（API 配置） | `README.md:31` |
| `.git/`（shallow、HEAD、show --stat） | — | 检索（`git log`/`git show`/`ls .git/shallow`） | 版本元数据 | 仅 1 个提交 `3d3c691`（2026-08-29），浅克隆；13 文件 3,488 插入（含 lock/license/截图） | `.git/shallow`；`HEAD` |

## 统计

- 精读全文的文本/代码文件：**7 个**（`server.js`、`public/index.html`、`test/server.test.js`、`README.md`、`package.json`、`.env.example`、`.gitignore`），其中核心代码文件 3 个全部全文精读；台账行数 **14 行**（≥8）。
- 代码行覆盖：仓库手写代码 1,661 行（`server.js` 439 + `public/index.html` 838 + `test/server.test.js` 384）**100% 全文精读**；文档 `README.md` 252 行全文精读。
- 关联阅读：`reports/28-cultivation-world-sim/SUMMARY.md`、`reports/29-phos/SUMMARY.md`（仅摘要工件，用于 §16 谱系对照，未重读其源码仓库，遵守只读本项目源码的边界）。

## 未读文件与原因

- `LICENSE`（674 行）：GPL-3.0 标准法律文本，与架构分析无关，仅确认许可证类型。
- `package-lock.json`（870 行）：自动生成依赖锁，未逐行核对子依赖版本。
- `docs/screenshots/*.png`（4 张，共约 700KB）：二进制截图，未打开查看；仅从 README 图注知其内容。
- `.git/` 内部对象：浅克隆仅 1 提交，无更早历史可读。
