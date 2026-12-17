# w02-stella-dei-itch 额外文档索引（EXTRA_INDEX）

> 路径相对 `reports/w02-stella-dei-itch/`；字数统计口径：中文字符（`[\u4e00-\u9fff]`）。全部为本目标子智能体产出。

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `REPORT.md` | 0–14 章深度调研报告：项目定位、架构、模拟循环、世界生成、实体 AI、宏观系统、数据模型、解耦、性能、存档、交互、可迁移清单、避坑、源码导读、局限 | 6,591 中文字（全文约 27.8k 字符） |
| `SUMMARY.md` | 精炼导航摘要：五大精华、可复用 Top5、避坑 Top3、独特亮点、启示、局限、关键路径、置信度 | 769 中文字（混排约 1,000 词） |
| `APPENDIX.md` | 附录：状态/枚举/常量速查表、公式单位换算、文件符号职责表、页面→代码对应表、40 条证据锚点索引、12 项未验证清单、失败抓取记录、中文机制详解补注 | 3,065 中文字（全文约 20k 字符） |
| `ESSENCE.md` | 20 条可迁移精华（拓扑、量纲、两档精度、水循环、0 维大气、温室拟合、植被耦合、兔子 AI、神力闭环、时间调度反例、存档 schema、渲染耦合、并行、SIMD、路线图、营销落差、文档漂移、视觉超额、公开开发范式） | 1,791 中文字（混排约 2,285 词） |
| `READING_LOG.md` | 逐页阅读日志：itch 6 页、GitHub 快照 15 项、外部搜索/失败抓取 4 项、源码 22 个文件、未覆盖说明 | 1,043 中文字（74 行） |
| `notes/implemented/architecture/2026-12-17-spherical-field-simulation.md` | Agent Note：ico-sphere 六邻域 + SoA 双缓冲 + 固定阶段顺序的决策与备选（UV 球、Fibonacci、Navier-Stokes、OpenCL） | 约 1,300 中文字 |
| `notes/implemented/architecture/2026-12-17-time-scale-and-dual-clocks.md` | Agent Note：时间倍率、渲染/模拟双时钟与 `gameTime += updateTime*timeScale` 缺陷 | 约 1,100 中文字 |
| `notes/implemented/feature/2026-12-17-dimensioned-climate-model.md` | Agent Note：带量纲“每点一柱”气候模型（Fourier、Stefan-Boltzmann、温室拟合、两档精度）与备选 | 约 1,300 中文字 |

## 配套网页/源码快照（不在本目录，见 `web_refs/w02-stella-dei-itch/INDEX.md`）

- `web_refs/w02-stella-dei-itch/page-1..6 {.html,.txt}` — itch 主页与 4 篇 devlog。
- `web_refs/w02-stella-dei-itch/page-7..21` — GitHub 仓库页、README、API（repo/tree/commits/releases/branches/issues/wiki）、失败抓取（homepage 404、Reddit 403）与搜索结果。
- `web_refs/w02-stella-dei-itch/page-src-*` — 22 个 GitHub raw 源码/着色器只读快照（master@006940ad）。
