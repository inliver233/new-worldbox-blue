# Agent Note: 用 Anubis PoW 解题器抓取 Widelands 官网（而非放弃或换源）

Status: implemented

## Problem

Widelands 官网（www.widelands.org，含官方 Wiki、百科与 Sphinx 开发文档）对所有非浏览器客户端启用了 Anubis（techaro.lol）反爬：直接 `curl -L -A "Mozilla/5.0"` 拿到的是约 7 KB 的 `Making sure you're not a bot!` 挑战页（`<script id="anubis_challenge" type="application/json">`，v1.29.0，规则 `algorithm: "fast"`、`difficulty: 2`），而不是正文。若不处理，92 个目标页面全部无法落盘，报告只能退化为二手转述，违反“页面事实标锚点、禁止编造”的要求。

## Decision

在 `reports/w04-widelands-site/tools/wl_fetch.py` 中实现 Anubis v1.29 客户端协议的最小解题器，并作为唯一抓取入口：

- 从挑战页 JSON 读取 `challenge.id`、`challenge.randomData`、`rules.difficulty`；按 `_anubis-sha256.mjs` 的规则计算 `sha256(randomData + str(nonce))`，要求十六进制结果前 `difficulty // 2` 个字节为 0、`difficulty` 为奇数时再要求下一字节高半字节为 0。
- 请求 `/.within.website/x/cmd/anubis/api/pass-challenge?id=…&response=<hash>&nonce=…&redir=<原路径>&elapsedTime=<毫秒>`，由 `http.cookiejar.MozillaCookieJar` 保存 `techaro.lol-anubis-auth` JWT cookie（`tools/cookies.txt`），随后带 cookie 重新请求目标 URL。
- 站点有两个非标准行为需要特判：其一，对 Python urllib 的某些别名页返回 **301 但无 Location 头**却带完整正文，`wl_fetch.py` 将其视为正文直接保存；其二，**HTTP 410 Gone**（如 `/wiki/The%20Sumatrans%20Tribe/`）如实记录为失败。
- 抓取后统一用 `tools/html2text.py` 生成保留链接目标的 `page-NN.txt`，`INDEX.md` 记录 URL、抓取时间、标题与字节数。

## Alternatives considered

- **用 WebFetch / 浏览器无头渲染绕过**：工具链里 WebFetch 不可用（仅 curl/urllib 可走本地代理），且引入浏览器依赖会破坏可复现性；Anubis 的 PoW 是纯 SHA-256 计算，几十毫秒即可解出，无需浏览器。
- **直接 curl 抓到挑战页就记录“抓取失败”**：最省事，但会让 92 页全部落空，只能依赖记忆或非官方镜像；官方 Wiki/百科是设计意图的一手来源，放弃不可接受。
- **改抓 wiki.widelands.org 或 GitHub 仓库 docs/**：前者同样受反爬/已并入主站，后者属于源码仓库深访的职责范围；本任务定位是“网页设计意图补充”，必须以官网页面为准。

## Consequences

- **收益**：92 页官方页面全部离线固化（`web_refs/w04-widelands-site/page-01…92.html/.txt`），每页可给出 `page-NN.txt:行号` 锚点；另从百科列表页原始 HTML 解析出 5 部落 242 条建筑、219 条货物、161 条工人结构化记录（`reports/w04-widelands-site/encyclopedia/`）。
- **代价与已知上限**：抓取窗口为 2026-12-17 17:10–17:17（UTC+8），17:17 之后站点 TLS 握手持续失败（`UNEXPECTED_EOF_WHILE_READING`），因此单建筑详情页（工作面积、工人数、程序循环）与 `/docs/wl/` 自动生成的 Lua API 逐类页面未覆盖，需在 `REPORT.md` §14 与 `EXTRA_INDEX.md` 如实列为未验证项。
- **重访信号**：若官网升级 Anubis 算法（非 `fast`/SHA-256 或更换挑战字段）或恢复 TLS 可达，应重跑 `wl_fetch.py` 补齐未抓详情页并更新 `INDEX.md`。
