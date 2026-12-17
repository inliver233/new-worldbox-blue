# Agent Note: R2 过渡期裁决 M-07/M-08：内容数据落盘、Demo/V 编号、StateHash/world_hash 分工与 Mod/D-23 采纳

Status: implemented

## Problem

R1 章节基本落盘、R2 审校启动后，2026-12-18 前后集中出现一批跨章口径冲突与上报项，若不裁决会带进 R2 修复与实现阶段：

- **内容数据第二批（M-07）**：content-buildings 上报与 content-data 交叉核对发现——08 章草案把 `Potion` 挤进 16 `Good` 核心商品（与 D-05 冻结的 16 商品表不符）；08 章草案 `learn_tick` 逐 tick 累加会使 20 点科技数刻完成；27 条战利品与 `drops.rare` 的槽位归属未定（是否进 `Luxury`）；T0 经济缺统一平衡锚；物品/建筑/配方/科技/职业/价表各自报数、缺少一份落盘总数。
- **R2 过渡期（M-08）**：
  - Demo 验证编号三套并存：16 章门禁别名 `V0–V4`、26 章剧本 `V1–V6`、14 章测试 ID `EV-DEMO-01…06`；14 章引用 26 章登记、16 章只挂接不另立，缺唯一归口。
  - mini-sim-demo 原型发现“每 50 tick 全图 FNV-1a”达 17.44 ms，远超 `STG-8` 0.15 ms，且使 `GATE-09` P99 必败；`save-bench` 实测全图 `world_hash`（blake3）1024² 约 23.2 ms、2048² 约 93.7 ms。`StateHash`（轻量增量）与 `world_hash`（全图事实哈希）被混写，14/26 章的确定性测试与 12 章的哈希节奏（50 tick vs 200 tick vs 400 tick）互相矛盾。
  - Mod 多父继承顺序两套：专题 13 C2 / 第 06 册“首父优先（SS14）”，而 23 章 D-23-08 与 R-MM §3.2.3 为“按声明序后者覆盖（last-wins）”。
  - 23 章 D-23 系列与 12 章存在四处分歧：新增 `Receipt::Rejected`、新增 `Issuer::Host`、诊断类 `Fact` 是否进 `world_hash`、`NarrativeCmd` 归 24 章定义并由主机广播。
  - 24 章 `NarrativeCmd` 的效果性变体默认是否启用未定；20 章 `CreatureDef` 的补丁字段与 23 章 `wb_mod` 闭集 `PatchOp` 同名不同义；M-03 纹理预算在 10/13/25 章被旧“3×2048²”表回潮；子进程改 `workspace/state` 与 `.claude` 破坏状态所有权。

## Decision

主进程于 2026-12-18 在 `SHARED_CONTEXT.md` §10（M-07）与 §11（M-08）落盘裁决，并在 `CONFLICT_ADJUDICATION.md` 留痕；下列口径为**当前生效**事实（详见 [SHARED_CONTEXT.md](../../../../synthesis/blueprint/SHARED_CONTEXT.md) §10/§11 与 [CONTRACTS-R0.md](../../../../synthesis/blueprint/CONTRACTS-R0.md)）：

### M-08 过渡期裁决（2026-12-18）

- **M-08-1 Demo/V 编号归口**：里程碑 V 系列**以 16 章 `V0–V4` 为唯一编号**（V0 垂直切片门、V1 demo 剧本、V2 数值/故事长跑、V3 性能/生态/灾害回归、V4 美术/截图/跨平台）；26 章旧 `V1–V6` 在 26 章内做“旧→新”映射表并注明；`EV-DEMO-xx` **仅** 作用例 ID 前缀，与 V 系列分离；14 章 EV-DEMO 用例引用 26 章登记。
- **M-08-2 `StateHash` ≠ `world_hash` 与哈希节奏**：
  - `StateHash`＝每 tick/每阶段可用的**轻量增量哈希**（确定性回归用）；`world_hash`＝**全图事实哈希**（覆盖世界事实，排除叙事/派生/诊断，对应 `C-01/INV-09` 懒层规范化口径），两者不得混写。
  - `world_hash` 全图**只在低频点计算**：存档、回放检查点、失步诊断等；默认**每 400 tick** 或命令驱动（`HashCadence` 配置）；实测 1024² 约 23.2 ms、2048² 约 93.7 ms；**禁止**每 50 tick 全图哈希造成帧尖峰（对应 `STG-8` 0.15 ms 与 `GATE-09` P99）。
  - **改变世界事实的 `Fact` 才进 `world_hash`**；叙事/诊断类 `Fact` 不进（与 D-23-15 一致）。12 章 owner 在 R2 写明口径并给出 `HashCadence` 配置；14/26 章确定性测试改用正确口径。
- **M-08-3 Mod 多父继承**：**last-wins**——按拓扑/声明顺序，后声明父覆盖前父；同层同字段冲突报诊断。专题 13 C2 的“首父优先”标 superseded。
- **M-08-4 23 章 D-23 系列采纳**：
  - 不新增 `Receipt::Rejected`——排序者拒绝改用 `NetMsg::RejectIntent` + `RefuseReason`，规则拒绝沿用 `Receipt::Refused`（`Receipt` 保持封闭枚举）；
  - 联机会话控制命令（`Pause/Step/Speed/SetReplayMarker`）用 `Issuer::Player(host_peer)` 广播，**不新增** `Issuer::Host`；
  - `Diagnostic` 类 `Fact`（如 `ModFault/ModBudgetExceeded/...`）**不进 `world_hash`**（进 `file_hash`/段 14 诊断区）；
  - `NarrativeCmd` **归 24 章定义**，主机统一调用并广播 `NarrativeRecord`，H18 只读脱敏。
- **M-08-5 `effects_enabled`**：24 章 `NarrativeCmd` 的效果性变体首发**默认关闭**（`effects_enabled=false`，仅叙述/记录启用）。重访条件：回放测试通过且 08 章确认经济/外交无副作用。
- **M-08-6 命名消歧**：`PatchOp` **专指** `wb_mod` 的闭集补丁操作（23 章）；20 章 `CreatureDef` 内的补丁字段在 R2 改名为 `overlay_ops`/`mod_ops`，避免同名不同义。
- **M-08-7 纹理预算（重申 M-03）**：low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体）；high 主图集 `atlas_entities` 4096²，其余图集 ≤2048²；旧“3×2048²”标 deprecated。
- **M-08-8 `.claude` 与 `workspace/state` 纪律**：状态文件**仅主进程改**；子进程只写各自产物与报告。

### M-07 内容数据第二批（2026-12-18 初）

- **M-07-1 16 Good 口径**：`GoodMap` 槽位固定 **16 个核心商品**（D-05 不变），**不含 `Potion`**；药水/消耗品走 ext 槽（内容侧已用 8 个扩展槽解决），08/09 章 R2 统一表述；`butcher.tool_req="knife"` 映射到 `flint_knife` 工具 id。
- **M-07-2 科技研读节奏**：草案 08 的 `learn_tick` 逐 tick 累加改为 **40 tick 周期结算**（与账期月/经济周期一致），08 章 R2 修订。
- **M-07-3 战利品与稀有掉落**：27 条战利品与 `drops.rare` **1:1 对应**，**默认不进 `Luxury` 槽**。
- **M-07-4 平衡锚**：**1 农夫 ≈ 养 5–6 人**，与“成人 5–6 营养单位/年”一致，作为 T0 经济与人口平衡基准锚点。
- **M-07-5 内容规模落盘**：物品 271（244 主表 + 27 战利品，21 类目，16 Good 全覆盖）、建筑 105（11 类目）、配方 87（6 条生产链）、科技 55（E0–E6：7/9/8/10/8/7/6，13 文化变体）、职业 52（`JobKind` 28 桶、43 技能）、T0 价表 24 商品 + T1 参数；`synthesis/blueprint/data/items_buildings_tech.sample.ron` 71 条。

### 需回填的 owner 清单

| 章 | 回填内容 |
|---|---|
| 12 | 写明 `StateHash`/`world_hash` 口径与 `HashCadence` 配置；`Receipt` 不加 `Rejected`；诊断 Fact 排除哈希；`NarrativeCmd` 归 24 |
| 14/26 | 确定性测试用正确哈希口径；V 编号按 16 `V0–V4` 映射；`EV-DEMO` 仅用例 ID 前缀 |
| 16 | `V0–V4` 唯一编号；26 旧 `V1–V6` 映射表 |
| 23 | D-23 系列采纳；`PatchOp` 保持闭集；多父 last-wins；不增 `Issuer::Host` |
| 20 | `CreatureDef` 补丁字段改名 `overlay_ops`/`mod_ops` |
| 24 | `NarrativeCmd` 归 24 定义 + 主机广播；`effects_enabled` 默关闭；H18 只读脱敏 |
| 08/09 | 16 Good 不含 `Potion`（ext 槽）；`learn_tick` 40 tick 周期结算；战利品 1:1 且默认不进 `Luxury` |
| 13（专题 13） | C2“首父优先”标 superseded |
| 10/13/25 | 纹理预算重申 M-03，旧“3×2048²”deprecated |
| 02/27 | 类型登记（`overlay_ops`、`RejectIntent`）与 D/T 台账同步 |

## Alternatives considered

- **统一用 `world_hash`（或每 tick/每 50 tick 全图哈希）并取消 `StateHash`** — 最强论据是只有一个哈希概念、确定性断言最直观，不必维护两套口径。但 mini-sim-demo 实测每 50 tick 全图 FNV-1a 达 17.44 ms、`save-bench` 实测 1024² blake3 全图 `world_hash` 约 23.2 ms（2048² 约 93.7 ms），远超 `STG-8` 0.15 ms 且击穿 `GATE-09` P99；故保留轻量增量 `StateHash` 作每 tick/阶段校验，`world_hash` 只在存档/检查点/失步诊断等低频点按 `HashCadence`（默认 400 tick 或命令驱动）计算。
- **保留 26 章 `V1–V6`（或 16 章旧 `M0–M14`）作主线编号，16 章只做映射** — 最强论据是 26 章剧本编号已写进种子文档、改动面大。但 16 章的门禁别名 `V0–V4` 与 14 章测试引用 `V0–V4`，`EV-DEMO` 已是用例前缀；若以 26 章编号为准会让门禁/测试/剧本三处再分叉。故以 16 章 `V0–V4` 唯一编号、在 26 章内做旧→新映射，`EV-DEMO-xx` 与 V 系列分离。
- **Mod 多父继承采用“首父优先 + 显式 override”（SS14 规范，第 06 册 / 专题 13 C2）** — 最强论据是有 SS14 成熟先例、父顺序稳定、后加载 Mod 不易意外覆盖。但第 23 章 D-23-08 与 `research-multiplayer-mod-llm.md` §3.2.3 已按“声明/拓扑序 last-wins”设计，与“后声明覆盖前者”的直觉和 Mod 加载顺序一致，且同层同字段冲突仍报诊断；故采 last-wins，专题 13 C2 标 superseded。
- **为 23 章新增 `Receipt::Rejected`、新增 `Issuer::Host`，并让诊断类 Fact 进 `world_hash`** — 最强论据是枚举语义更直白、无需复用 `Player(host_peer)` 与 `NetMsg::RejectIntent`。但 `Receipt` 是 `CONTRACTS-R0` `C-03/TYPE-06` 封闭枚举，加变体会破坏全匹配与 ABI；`Issuer::Host` 与 `Player(host_peer)`（`issuer_rank=0`）重复且对端识别已有规则；诊断属于运营状态而非世界事实，进 `world_hash` 会让不同主机/重建历史产生不同哈希。故分别用 `RefuseReason`/`RejectIntent`、`Issuer::Player(host_peer)` 与“诊断 Fact 不进 `world_hash`”解决。
- **24 章 `NarrativeCmd` 效果性变体默认启用（`effects_enabled=true`）** — 最强论据是叙事直接驱动经济/外交事件，demo 更生动。但效果会改世界事实，未经回放验证与 08 章副作用确认前默认开启可能引入不可复现的叙事改动；故首发默认关闭，仅叙述/记录启用，重访条件为回放测试通过且 08 章确认经济/外交无副作用。
- **把 20 章 `CreatureDef` 的补丁字段也命名为 `PatchOp`，或反向重命名 23 章 `wb_mod::PatchOp`** — 最强论据是统一名称更省心。但前者造成同名不同义（Mod 闭集操作 vs 物种定义覆盖），后者改动 23 章公开 Mod API 与存档/热重载路径、代价更大；故 `PatchOp` 专指 `wb_mod` 闭集，20 章字段改名 `overlay_ops`/`mod_ops`。
- **M-07-1 将 `Potion` 纳入 16 Good 并挤掉一项核心商品** — 最强论据是幻想模拟中药水是高频消耗品。但 D-05 的 16 核心商品表已冻结经济模型与 `GoodMap` 槽位，内容侧已用 8 个 ext 槽承载药水/消耗品；故 16 Good 不含 `Potion`，走 ext 槽。
- **M-07-2 保留草案 08 的 `learn_tick` 逐 tick 累加** — 最强论据是与人个科技进度直觉一致、实现简单。但 20 点科技数刻即可完成，节奏失衡；改为 40 tick 周期结算与账期月/经济周期对齐。
- **M-07-3 把 27 条战利品默认归入 `Luxury` 槽** — 最强论据是省去单独分类、`Luxury` 容量已有。但战利品与 `drops.rare` 1:1 对应、多数为普通掉落物，归 `Luxury` 会扭曲 T1 奢侈品需求与经济；故默认不进 `Luxury`。
- **M-07 不设单一平衡锚、仅按各表独立调参** — 最强论据是各表自带数值、省一个锚点。但 T0 经济与人口缺统一基准会导致“农夫产量/成人营养/战利品收益”互相漂移；故取“1 农夫 ≈ 养 5–6 人”为基准锚并落盘总数与样本 RON。

## Consequences

- **收益**：12/14/16/26 章获得唯一编号与唯一哈希口径，确定性与回放测试不再因 50/200/400 tick 或无差别全图哈希互相矛盾；`world_hash` 频率受控后 `STG-8`/`GATE-09` 的 P99 不再被哈希 tick 击穿；Mod 多父继承与 `D-23-15`/`RejectIntent`/`Player(host_peer)` 让 12/23/24 在命令、回执、诊断与哈希上收敛到同一套契约；`effects_enabled` 默认关降低首发叙事副作用风险；`PatchOp` 与 `overlay_ops` 消歧让 20/23 章类型不打架；M-07 使 08/09 经济与科技节奏、战利品归属和内容总数有可核对清单（271/105/87/55/52）。
- **代价与已知上限**：`world_hash` 仍为 23.2/93.7 ms 量级，`HashCadence` 需 12 章 owner 明确配置，回放检查点频率受 400 tick 默认值约束；诊断 Fact 排除 `world_hash` 后，诊断一致性依赖 `file_hash`/段 14 校验；`effects_enabled` 默认关意味着首发 demo 不能展示叙事驱动效果；专题 13 C2 的旧“首父优先”文字需在 R2 才能全部改净；M-07 落盘数字是当前内容快照（`content_hash` 金样矩阵 `R0-OPEN-07` 仍待补）；纹理预算仍是 `[待实测 GAP-P02]`，M-08-8 的状态文件纪律靠任务书约束，无独立机械门禁。
- **触发重访的信号**：`wb_headless bench`/`save-bench` 实测推翻 400 tick 节奏或 `StateHash`/`world_hash` 成本；回放测试通过且 08 章确认经济/外交无副作用（开启 `effects_enabled`）；Mod 生态要求首父优先或出现继承冲突临床病例；内容规模/manifest 变化使 271/105/87/55 总数或 T0 锚点失效；子进程越界改 `workspace/state`/`.claude` 事故。

## Verification

- 裁决存档：`synthesis/blueprint/SHARED_CONTEXT.md` §10（M-07-1…5）、§11（M-08-1…8）；`synthesis/blueprint/CONTRACTS-R0.md` v0.3 已同步 `world_hash` 懒层规范化（`C-01/INV-09`）、固定工作量配额（`C-04/PATH-01`）、`DeferredSettlement`（`C-02/SYS-0018`）与 16 Good / `Price(i64)`（`C-02/SYS-0068`、`C-03/TYPE-35`）。
- 依据：`prototype/save-bench` 实测（1024² `world_hash` 23.2 ms、2048² 93.7 ms、每 400 tick 回放校验 0.476 ms/tick）、mini-sim-demo 发现（每 50 tick 全图哈希 17.44 ms）、第 06 册上报（多父继承/salt/哈希命名）、23 章 INBOX 上报（D-23-08/15、`RejectIntent`、`Player(host_peer)`、`NarrativeCmd`）、24 章 INBOX 上报（`effects_enabled`）、content-buildings/content-data 上报、`synthesis/blueprint/data/items_buildings_tech.sample.ron`（71 条）。
- 关联笔记：[R1 主进程裁决 M-01…M-06](2026-12-17-r1-master-rulings-content-biome-art-script.md)、[R0 跨章四表契约](2026-12-17-r0-contracts-v02-cross-chapter-registry.md)、[实现 worktree 审校合并政策](../process/2026-12-17-concurrency-and-implementation-workflow.md)、[IDEAS LAB 裁决](2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)；`npm run verify-notes` 全绿。
