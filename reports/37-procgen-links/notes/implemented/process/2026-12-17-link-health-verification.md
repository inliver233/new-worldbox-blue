# Agent Note: 用“可达性 + 正文可读性 + 主题相关性”三指标核查链接清单的可用性

Status: implemented

## Problem

本项目 `37-procgen-links` 的全部内容是一份 42 条 URL 的单文件清单（`repos/37-procgen-links/README.md:1-56`）。对链接清单类资料，若直接按“清单里有什么”做综述，会把大量已经失效、被拦截、或只剩首页摘要的条目当成有效资料；下游自研团队照着读会浪费时间，专题汇总也会把不可达来源当证据。因此需要在“提炼内容”之前先有一套可复现的可用性判定：哪些 URL 真能拿到正文，哪些只能拿到页面壳，哪些必须找快照，哪些要明确标为不可读。

## Decision

本报告对 42 条 URL 逐条执行 `curl -sS -L -m 30 -A <Mozilla UA> -o external/_raw/<idx>.body -w '%{http_code}\t%{size_download}\t%{content_type}\t%{url_effective}'`（脚本 `tools/check_one.sh:1-12`），把结果写入 `external/_status.tsv`，再以 `tools/extract.py:1-130`（BeautifulSoup + lxml，按 `article/main/.entry-content/body` 顺序取最大正文）抽取到 `external/_extracted/<idx>.md`，并把最终判定写入 `external/_status.md:1-56`。

判定分三档，而不是只分“成功/失败”：

1. **URL 可达**：HTTP 200 或重定向后 200；`README.md:37` 直连 TLS 握手失败（curl exit 35，`SEC_E_ILLEGAL_MESSAGE`），改用 Wayback 快照 `web.archive.org/web/20241202151131/...` 得 200，仍记为可达但注明快照来源（`external/05-extremelearning-fibonacci-sphere.md:5`）。
2. **正文可读且与主题相关**：需同时满足抽取文本量足以支撑摘要，且内容确为该条目的主题。据此 `README.md:9`（Pinboard 验证码页，`external/_extracted/9.md:3`）、`README.md:14`（Nick's Blog 为 JS 动态页，抽取仅 25 字符，`external/_extracted/14.md:1-3`）、`README.md:18`（mewo2 已改为个人主页，`external/_extracted/18.md:4-12`）三条从“可读”中剔除。
3. **不可读**：`README.md:8`（重定向到 nikiv.dev/wiki，HTTP 402 “Payment required”，`external/_status.md:12`）与 `README.md:51-56` 的 6 条 Shadertoy（HTTP 403，11 字节，Cloudflare 拦截 curl，`external/_status.md:46-51`）。

最终汇总为：HTTP 200 = 34，HTTP 402 = 1，TLS 失败转 Wayback 成功 = 1，HTTP 403 = 6；按“URL 可达”计 35/42，按“正文可读且与主题相关”计 32/42（`external/_status.md:55`）。每份资料卡固定带“抓取状态”字段（如 `external/11-davidar-sim-glsl.md:5`），且正文中的每个引用都落在已抽取文件的真实行号上。

## Alternatives considered

- **只记 HTTP 状态码（成功/失败二分）** — 这是最省事的做法，也最能保住“42 条中 35 条 200”的漂亮数字。但它会把验证码页、JS 空壳、已改名站点和主题不符的首页都算成“成功”，下游按清单读到的只是空内容；因此被否，改为把“状态码可读性”与“主题相关性”分开记录并单列剔除原因。
- **抓不到就跳过，只写能抓到的部分** — 跳过 403/402/TLS 失败可以避免解释失败原因，让报告更“干净”。但这样读者无法判断遗漏是“不重要”还是“抓不到”，会把“没写”误读为“没有价值”；因此被否，改为失败逐条留痕（`external/_status.md:12,33,46-51`），能走 Wayback 的补抓并标明快照日期。
- **用 Wayback 快照冒充原站正文** — 快照页往往是最早或最晚的一版，可能与当前内容不同（本报告抓到的 Experilous 快照就是停更公告而非星球生成文，`external/_extracted/48.md:3-11`）。因此没有把快照默认当作原站，只有 `README.md:37` 因站点 TLS 不可达而采用快照并在卡片中显著标注；`README.md:48` 则以“内容与主题不符”据实记录。

## Consequences

- **收益**：把“42 条链接”变成可核对的硬事实（34/1/1/6 及 35/42、32/42 两个口径），下游可据此决定哪些条目该深读、哪些改找替代来源或一手资料（例如 Dwarf Fortress/Tarn Adams 相关核查直接给出“本清单没有”，见 `external/27-dwarf-fortress-tarn-adams-in-repo.md:15-21`）。
- **代价与已知上限**：状态是 2026-12-17 的时点快照，链接会变；curl 直连对 Cloudflare 站点（Shadertoy）无效，未尝试浏览器自动化或 cookie；抽取依赖 HTML 结构，Blogspot/WordPress 首页只能拿到最新一篇（`external/14-heredragonsabound-home.md:32-34`），部分短抽取可能漏掉图片内文字（`external/13-forhinhexes-tectonics-rain.md:39-40`）。重访信号：若下游发现某条“可读”条目实际无正文，或某条“不可读”已恢复访问，需更新 `external/_status.md` 与该卡。
- **可迁移**：任何“链接合集/资料清单”类调研都可先跑 `tools/check_one.sh` 式健康检查再写内容卡；字段至少包含 `line,url,http_status,size,content_type,effective_url,extracted_chars,verdict`。
