# 21-sandspiel 额外文档索引（EXTRA_INDEX）

> 登记 `reports/21-sandspiel/` 下除主报告 `REPORT.md` 与导航摘要 `SUMMARY.md` 之外的全部产出（相对 `reports/21-sandspiel/` 的路径 — 一句话内容 — 字数）。字数为中文字符（CJK）统计，括号内为文件总字符数。

## 核心配套

- `APPENDIX.md` — 详实附录：A 核心数据结构字段表（Cell/Wind/SandApi/Universe/GPU 资源/数据库）、B 关键常量参数表、C 核心算法伪代码与公式（tick/流体/水/燃烧/种子）、D 端到端调用链、E 证据锚点索引（100 条真实锚点）、F 术语与枚举速查、G 未验证项与待核验清单 — 5263 中文字（29171 字符）
- `ESSENCE.md` — 精华提炼卡 16 条（每条含机制+锚点、设计洞察、可迁移模式、边界代价、自研落点）：4 字节 Cell 契约、clock 写戳、奇偶扫描、±2 邻域 API、ra/rb 状态机、CPU-GPU Wind 耦合、稳定流体参数、PBO 回读、PNG 存档、内容寻址 Fork、调色板单源、水 opinion、燃烧 rb 链、确定性反例、安全默认放行反例、WASM 最小导出面 — 3741 中文字（13110 字符）
- `READING_LOG.md` — 逐文件精读台账 40 行（文件/行数/阅读方式/子系统/精华要点/锚点）+ 未读文件与原因 — 1119 中文字（7366 字符）
- `EXTRA_INDEX.md` — 本索引 — 约 600 中文字（本文件）

## 专题分册（DEEP_DIVE）

- `DEEP_DIVE_ELEMENTS.md` — 19 个元素规则速查卡（寄存器语义、伪代码、常量、复刻测试用例、注意事项）+ 通用约定 + 复刻对照测试最小集（10 条） — 1586 中文字（7827 字符）
- `DEEP_DIVE_FLUID.md` — GPU 流体管线精读：初始化与能力探测、FBO 清单、每帧 13 pass 细节、PBO/fence 回读源码、已知问题与移植注意（RG/RGBA、静压零偏、轴、WebGPU/CPU 降级）、流体常量速查 — 866 中文字（8419 字符）
- `DEEP_DIVE_PLATFORM.md` — 社区平台与后端精读：部署/鉴权、上传流程与错误码、列表/搜索 SQL、投票/举报/审核/封禁/热词表、Postgres DDL、前端交互数据流、安全与运维评估表、迁移建议 — 1277 中文字（10231 字符）

## Agent Notes（`notes/`，已通过 write-notes-like-deepseek 两脚本校验）

- `notes/implemented/architecture/2026-12-17-shared-wasm-memory-cell-layout.md` — 决策笔记：用 4 字节 Cell 与 WASM 线性内存作为模拟/渲染/存档统一契约（最值得抄的架构决策） — 1137 中文字（3483 字符）
- `notes/implemented/architecture/2026-12-17-clock-stamped-single-buffer-tick.md` — 决策笔记：单缓冲网格用 clock 写戳防重入 + 奇偶交替扫描方向 — 1061 中文字（2931 字符）
- `notes/implemented/feature/2026-12-17-cpu-ca-gpu-fluid-coupling.md` — 决策笔记：CPU 元胞与 GPU 稳定流体经每格 4 字节 Wind 缓冲双向耦合 — 916 中文字（3350 字符）
- `notes/implemented/architecture/2026-12-17-content-addressed-png-saves-and-fork-tree.md` — 决策笔记：转置 PNG 即存档 + md5(cells) 内容寻址 + parent_id Fork 树 — 923 中文字（3299 字符）
- `notes/rejected/architecture/2026-12-17-unchecked-transmute-register-species.md` — 被否路线笔记：把寄存器 rb 直接 transmute 成 Species（UB 风险，含触发条件与替代方案 from_u8） — 729 中文字（2181 字符）

## 中间稿（REPORT 分稿，保留以证可追溯）

- `parts/01.md` … `parts/09.md` — `REPORT.md` 的 9 段分稿（按 0–1 / 2–3.3 / 3.4 前半 / 3.4 后半+3.5 / 4–6 / 7–8 / 9–10 / 11–12 / 13–15 拼接）；内容与 `REPORT.md` 相同，仅用于分段写作与复核 — 合计约 17979 中文字（与 REPORT.md 一致）

## 主文件（非“额外”，列出以便导航）

- `REPORT.md` — 主深度调研报告：0–14 章 + §15 架构自测十问，17979 中文字（108123 字符）
- `SUMMARY.md` — 导航摘要，1543 中文字（6489 字符），含配套文档指引
