# EXTRA_INDEX — w05-ss14-docs-site 全部文档登记

格式：相对路径 — 一句话内容 — 字数（中文字符数）

- `reports/w05-ss14-docs-site/REPORT.md` — 主报告：0–14 章在线文档站深访（82 页锚点） — 5297 中文字（总字符 25040）
- `reports/w05-ss14-docs-site/SUMMARY.md` — 导航摘要（固定小节，五大精华/Top5/避坑/亮点/启示/局限） — 710 中文字（总字符 3453）
- `reports/w05-ss14-docs-site/APPENDIX.md` — 速查表 A–F + 规则/阈值表 I + 反模式 J + 术语表 K + 证据锚点索引 30 条 + 未验证项 — 3152 中文字（总字符 24189）
- `reports/w05-ss14-docs-site/READING_LOG.md` — 逐页阅读日志（page-01..82）与未覆盖说明 — 765 中文字（总字符 6173）
- `reports/w05-ss14-docs-site/ESSENCE.md` — 16 条精华（机制名+锚点+迁移提示） — 988 中文字（总字符 4132）
- `reports/w05-ss14-docs-site/notes/implemented/architecture/2026-12-17-ecs-entitysystem-eventbus-contract.md` — Agent Note：ECS 契约（组件纯数据/System 持逻辑/事件总线） — 1129 中文字（总字符 3991）
- `reports/w05-ss14-docs-site/notes/implemented/architecture/2026-12-17-netcode-prediction-pvs-components.md` — Agent Note：网络契约（组件状态/PVS/预测） — 1386 中文字（总字符 4537）
- `reports/w05-ss14-docs-site/notes/implemented/process/2026-12-17-docs-site-online-vs-docs-repo.md` — Agent Note：在线站定位、抓取策略与版本差异处理 — 892 中文字（总字符 2922）

## 外部快照与索引（web_refs）

- `web_refs/w05-ss14-docs-site/INDEX.md` — 82 页 URL/标题/抓取时间索引 + 首页/sitemap 记录
- `web_refs/w05-ss14-docs-site/home.html` — 首页快照（2026-12-17）
- `web_refs/w05-ss14-docs-site/page-01..82.html/.txt` — 82 个正文页 HTML 与纯文本
- `web_refs/w05-ss14-docs-site/all_links.txt`、`urls.txt`、`urls2.txt`、`pages_meta.tsv` — 抓取辅助清单

## 脚本

- `reports/w05-ss14-docs-site/scripts/extract.py` — HTML→纯文本抽取脚本（BeautifulSoup）
- `reports/w05-ss14-docs-site/scripts/count.py` — 中文字符计数脚本
