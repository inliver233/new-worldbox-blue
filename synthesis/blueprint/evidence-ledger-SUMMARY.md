# evidence-ledger 摘要（v1.1，2026-12-17，R1 进行中）

- 产出：`synthesis/blueprint/evidence-ledger.md` v1.1（EV-01…EV-30 编号/主判不变；只改台账、本摘要与 INBOX）。
- ① **§7 合入真实 EV-P01…EV-P16**：对应 `PERF_BUDGET.md` §2.1/§2.4；来源 `prototype-results.md` §sim-core（L7–L78）与 `run{1,2,3}.txt`；硬件 i7-12700H/20T·Win11、rustc 1.100.1 release、3 次中位、约 50% 后台负载、`[波动]` 只按量级；戳 `【原型实测·开发机】`。明示“非目标机保证/验收阈值”，未附 fixture+test 须标 `[原型未迁移]`；§7.5 给 13/05/02/11 等章引用规则。
- ② **§1.2.1** 定稿第七类原型戳与 EV-R 辅助戳（【契约给定】/【设计推断·待实测】/【研究给定·待核】/【待实测】）及六档映射。
- ③ **新增 §8 R1 新增数字登记规则（EV-R-xx）**：适用于裁决/契约/研究给定、非原型实测的数字；含 7 列格式、选戳顺序、RACI（章 owner→维护者→R3→R2→主进程）、候选草表 C1–C8（四档 P95、8 阶段预算、16 B 热层、渲染预算、脚本预算、实体内存、内存/存档上限、门禁）。未创建 `evidence-ledger-additions.md`（超出可写范围），替代通道见 §8.6。
- ④ **§4** 标注 12/13/14/15“R1 处理中”（13 v0.4、15 v0.2、12 v0.2 已初融；14 仍 v0.1）。⑤ §6 正则/规则增 EV-R 与原型越界检查；§9 增一致性核对与 16 项待核验。
- **一致性结论**：EV-23/24/25–30、EV-05、两套 bench 与卷 01/05/06 无实质冲突；主要差异：EV-P 被外称“§8”实为 §7.2；script-bench 已实测未登记 EV-P（PERF_BUDGET 仍称不存在）；render-demo 结果已落盘未入 PR；GAP-P17 已由 R0 §4.2.1 裁（planning 1.00）但 PERF_BUDGET §3.3 未同步、Move 0.40<EV-P09 1 万移动≈0.47 ms；卷 05 仍称 PERF_BUDGET 缺失；EV-P 缺逐项 fixture/test 绑定。
- 待办：v1.2 分配 EV-R、登记 script-bench/render-demo EV-P、同步预算冲突与 §8/§7 引用。
