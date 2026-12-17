# R0 冻结契约摘要（CONTRACTS-R0 v0.2）

- 主文件：`synthesis/blueprint/CONTRACTS-R0.md`（**v0.2，2026-12-17**）。本摘要仅作导航，冲突以主文件为准；修订清单见 `r0-v02-changes.md`，裁决见 `CONFLICT_ADJUDICATION.md` §F。
- **权威优先级**：CONTRACTS-R0 是**字段/`SystemId`/阶段/分频/crate/存档段号/预算的唯一权威**；`DECISIONS-BASELINE.md` §4 已改为“见 CONTRACTS-R0 v0.2 §C-0x”的索引（不再并列另一套编号/偏移）。
- **四表规模（v0.2）**：C-01 每格字段（热层 12 字段/16B、暖/动态 6 项、派生 6 项、8 条不变量；布局与 v0.1 逐字节一致）；C-02 调度（8 阶段＋`Publish` I/O 子步、**74 行 `SystemId`**、`freq.ron` 与一致性检查、时间轮 4096 桶、`derive_seed`）；C-03 crate/类型（**13 active＋1 reserved**、`wb_api` 22 类＋补登记 `TYPE-23..34`、ID/句柄、存档段 0–22＋footer、Bevy/环境契约）；C-04 预算（4 档时间口径、1024² **常规/峰值**两列、内存/渲染表、15 项 CI 门禁、`DEG-01..07` 降级触发）。
- **v0.2 关键改动**：
  1. **SystemId 补登**：新增 `0x008B WIND`、`0x008C IGNITE`、`0x008D SPAWN`、`0x008E PATH_TIE`、`0x008F RUMOR`、`0x0090 CONTENT_GEN`、`0x0091 DOOM`、`0x0092 RELATION`、`0x0093 MOOD`、`0x0094 REPRO`（后三个来源 r1-ch06）；`BATTLE` 拆为 `COMBAT`（0x0052，阶段 6）＋`WAR`（0x006B，阶段 7）；别名映射 §2.2.1；`freq.ron` 一致性检查 §2.2.2（62 周期系统＋11 例外＋Mod 区间＝74）。
  2. **阶段统一**：8 阶段（`Phase` 1..=8）＋`Publish` I/O 子步；禁止写“9 阶段/9 步”；时间轮 **4096 桶**（覆盖 10.24 年，`C-02/WHEEL-01`）。
  3. **crate**：`wb_script` 保留名、不创建（I-01 B adopted，C-lite/D deferred；仅 `wb_api` 端口预留）；`wb_data` 不改名（I-03）；I-02 B0 权重表为数据机制、无新 crate；**Bevy 0.20.1**（`=0.20.1`，新仓库未动工、视觉层占位；触发条件：已有 0.18 动工/0.20.1 阻塞→`=0.18.1`）；工具链 Rust 1.100.1/edition 2024。
  4. **存档段**：统一 **0–22**；`jobs_ops` 归段 11（含 `ops` 窗口 W=4096/硬顶 65536）；`edit_log`→18D、天气/灾害→16C、信仰→16D、元素→18C；BL-C-26 的 23–28 与 BL-C-23 的段 26 作废；R-MM D9–D11 编号统一（映射见 `r0-v02-changes.md`）。
  5. **预算 GAP-P17（v0.2 关闭口径，主进程 19:11 终稿确认）**：1024² 单步 4.00 ms 上限；**常规负载 2.32 ms / 峰值负载 4.00 ms**；CA 全图最坏 1.79 ms 禁止常态（常规活跃块 0.3–0.6 ms，2a 常规 0.30/峰值 0.60）；**规划峰值 0.80 ms＝4u 0.30＋4p 0.50**；PathQueue **1.0 ms 为峰值上限/硬守卫**、常规 0.20–0.40 ms 摊销（超出节流/分帧）；AI/规则/规划共享预算（rules ≤0.30 ms；同 tick 达峰降级分帧）；墙钟仅验收/降级触发，逻辑调度用固定工作量。
  6. **其他裁决**：经济置信度 **+410 Q12/周期**（10 周期/年回满）；信仰结算 owner＝21 章 `FAITH`（`SYS-006E`）；`Location::Container`/`ToolItem` 等 `TYPE-23..34` 登记；新类型与 `Change`/`ChunkDelta`/`EntityDelta` 入 C-03；裁决登记 `R0-DEC-01..13`。
- **R2 必改**：13 章回改 planning 0.80/路径 0.50、时间轮 4096；09 章对齐路径口径；其余 R1 open 项见 `r0-v02-changes.md`“待 R2 裁决”。
- 数字均带 EV-P/推算/待实测戳；硬门禁与待激活门禁分开；R1 只能按 `〔R0:表/行〕` 引用。
