# w04-widelands-site 全部产物索引（EXTRA_INDEX）

> 本目录所有文档与结构化产物登记（相对 `reports/w04-widelands-site/`，网页快照在 `web_refs/w04-widelands-site/`）。字数指中文字符数或总字符数（已注明）。

| 相对路径 | 一句话内容 | 字数 |
|---|---|---:|
| `REPORT.md` | 主报告：0–14 章，Widelands 官网/Wiki/百科/开发文档的设计意图深访（定位、经济、军事、AI、Lua、Add-On、确定性、可迁移清单、避坑） | 约 7 100 中文字（总 25 200 字符） |
| `SUMMARY.md` | 导航摘要：五大精华、可复用 Top 5、避坑 Top 3、独特亮点、启示、局限、关键路径 | 约 1 360 中文字 |
| `READING_LOG.md` | 92 个快照页面逐页登记（URL 路径、状态、内容摘要）+ 统计 + 未抓类别 | 106 行（约 4 800 字符） |
| `ESSENCE.md` | 20 条精华（设计哲学、旗路搬运工、Request/Supply/Transfer、工人晋升、确定性、syncstream、期望库存、战斗公式、资源模型、地图几何、死锁、Lua、Add-On、AI、海战、多人、统计、测试、部落辨识度） | 约 2 600 中文字 |
| `APPENDIX.md` | 附录：页面地图、Lua API/对象模型、经济/物流规则、部落、建筑/货物/工人样例、其他数值、40 条证据锚点、未验证项 | 约 2 940 中文字（总 20 700 字符） |
| `APPENDIX_LISTS.md` | 附录补充：五部落全量建筑清单（按百科分组）、全量货物清单、全量工人清单（含晋升） | 约 20 400 字符 |
| `encyclopedia/encyclopedia_barbarians.md` | 野蛮人百科结构化表（建筑 51 / 货物 40 / 工人 33） | 约 25 100 字符 |
| `encyclopedia/encyclopedia_empire.md` | 帝国百科结构化表（建筑 52 / 货物 44 / 工人 34） | 约 22 800 字符 |
| `encyclopedia/encyclopedia_atlanteans.md` | 亚特兰蒂斯百科结构化表（建筑 42 / 货物 44 / 工人 31） | 约 20 800 字符 |
| `encyclopedia/encyclopedia_frisians.md` | 弗里斯兰百科结构化表（建筑 57 / 货物 50 / 工人 37） | 约 26 600 字符 |
| `encyclopedia/encyclopedia_amazons.md` | 亚马逊百科结构化表（建筑 40 / 货物 41 / 工人 26） | 约 20 200 字符 |
| `encyclopedia/encyclopedia.json` | 五部落百科全量结构化 JSON（242 建筑 / 219 货物 / 161 工人，含成本/产出/存储/说明/晋升） | 约 224 000 字符 |
| `notes/implemented/process/2026-12-17-anubis-pow-fetch-pipeline.md` | Agent Note：用 Anubis PoW 解题器抓取官网（反爬机制、特判 301 无 Location、410、TLS 中断的取舍） | 约 1 200 中文字 |
| `notes/implemented/feature/2026-12-17-semi-autonomous-economy-baseline.md` | Agent Note：自研世界模拟“半自治经济”规则基线（旗路搬运工、Request/Supply/Transfer、目标库存、工人生成、晋升、持续影响哲学） | 约 1 500 中文字 |
| `notes/implemented/architecture/2026-12-17-determinism-and-lua-data-driven-redlines.md` | Agent Note：确定性三要素、禁用指针序、syncstream、Cmd_LuaScript/Cmd_LuaCoroutine、Lua/Add-On 数据驱动两条架构红线 | 约 1 600 中文字 |
| `tools/wl_fetch.py` | 抓取器：经本地代理解 Anubis v1.29 PoW 换 cookie 后保存 HTML（含 301 无 Location 特判） | 约 4 000 字符 |
| `tools/html2text.py` | HTML→纯文本转换器（保留链接目标、标题/列表结构） | 约 2 700 字符 |
| `tools/body.py` | 从 `page-NN.txt` 抽取正文（去站点导航/页脚）供阅读 | 约 1 800 字符 |
| `tools/extract_ency_html.py` | 从百科列表页原始 HTML 解析建筑/货物/工人为 Markdown 表 + JSON | 约 6 900 字符 |
| `tools/make_reading_log.py` | 生成 `READING_LOG.md`（92 页逐页摘要表） | 约 8 600 字符 |
| `tools/dbg.py` | 调试脚本：打印重定向状态与响应头（排查无 Location 的 301） | 约 800 字符 |
| `../../web_refs/w04-widelands-site/INDEX.md` | 抓取索引：92 页 URL/抓取时间/标题/字节数 + 失败记录 + 本地整理产物说明 | 约 14 700 字符 |
| `../../web_refs/w04-widelands-site/page-01…92.html/.txt` | 92 页官网快照（HTML 约 2.83 MB，纯文本约 1.06 MB / 33 119 行） | — |
| `../../web_refs/w04-widelands-site/_anubis-main.mjs`、`_anubis-sha256.mjs` | Anubis v1.29.0 客户端脚本（用于复核 PoW 协议，非页面快照） | 约 19 000 字符 |

## 阅读顺序建议

1. `SUMMARY.md` → 2. `REPORT.md` → 3. `ESSENCE.md` → 4. `APPENDIX.md` + `APPENDIX_LISTS.md` → 5. 需要原始数据时查 `encyclopedia/encyclopedia_<tribe>.md` 或 `web_refs/w04-widelands-site/page-NN.txt` → 6. 工程/设计决策见 `notes/implemented/*/`。
