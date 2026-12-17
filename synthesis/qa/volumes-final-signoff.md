# 分册 R2 后最终签核（volumes-final-signoff）

- 日期：2026-12-18｜性质：只读审校/收口；本报告 + `-SUMMARY.md` + `INBOX.md` 追加 1 条为唯一写入，未改动任何分册、附录、Note、EXTRA_INDEX 或契约。
- 审校对象：`synthesis/volumes/01…07`（含 `04-…appendix.md`）、`synthesis/volumes/notes/`（14 篇）、`synthesis/volumes/EXTRA_INDEX.md`。
- 权威对照：`synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（盘上最新，20:02 落盘；下文“R0 Lxxx”均指该文件行号）、`r0-v031-changes.md`、`SHARED_CONTEXT.md` §11–§14（M-08/M-09/M-10/M-11）、`TOOLCHAIN_DECISIONS.md` v1.0（及 SUMMARY）、`PERF_BUDGET.md` v1.1、`evidence-ledger.md` v1.2；基线：`volumes-review-round2.md`（P0=0、P1=4、P2=10）、`volumes-revision-spotcheck.md`、`volumes-review-round1-SUMMARY.md`。
- 时序：01 修订于 19:41（修 spotcheck 4 行）；05 修订于 19:59（R2 P1 修订，v1.1）；其余 02/03/04/06/07 仍为 19:22–19:30 首轮修订版；CONTRACTS-R0 v0.3.1 落盘 20:02。
- 分级沿用 Round 2：P0＝阻塞定稿/架构返工；P1＝与 R0 权威直接矛盾或事实性旧句，定稿前必须修；P2＝口径/格式/元数据小修。

---

## §0 总览表

| 册 | R2 评级 | **最终评级** | R2 P1 关闭 | R2-04（v0.3/v0.3.1 同步） | 残留 P1 / P2 | 汉字数 | 摘要汉字 | `〔R0〕` 引用 | 可冻结？ |
|---|---|---|---|---|---:|---:|---:|---:|---|
| 01 总论与参考架构 | A- | **A-** | R2-01 **PASS** | **PARTIAL**（PB/ledger 版本、render-demo/script-bench 状态） | 1 组 / 5 | 31,420 | 465 | 89 | 有条件（清 6 行文本后） |
| 02 网格·物理·气候 | A- | **A-** | — | **PARTIAL**（INTEGRATE 默认关、PB 版本） | 1 组 / 7 | 21,136 | 381 | 101 | 有条件（清 2 行后） |
| 03 时间·实体·AI·寻路 | A- | **A-** | — | **PARTIAL**（INTEGRATE 默认关、PB/ledger 版本） | 1 组 / 5 | 18,716 | 657 | 170 | 有条件（清 1–2 行） |
| 04 宏观·文明·经济·生态·叙事（+附录） | A- | **A-** | — | **PARTIAL**（`Price(i64)`、EVO 分区、版本） | 1 处 / 5 | 27,086 (+5,109) | 464 | 102+14 | 有条件（清 1 行类型） |
| 05 架构·性能·并发·GPU | B+ | **A-**（升） | R2-02/03 **PASS** | **PARTIAL**（仅 `world_hash` 采样 1 行） | 1 处 / 2 | 24,971 | 454 | 140 | 有条件（清 1 行后） |
| 06 数据·存档·Mod·工具链·逆向 | A- | **A-** | — | **PARTIAL**（SAVE-08 owner、INV-09、版本） | 2 处 / 4 | 21,940 | 364 | 136 | 有条件（清 2–3 行） |
| 07 工程化·避坑·项目矩阵 | A- | **A-** | — | **PARTIAL**（render-demo/script-bench 状态、版本） | 1 组 / 4 | 39,988 | 732 | 104 | 有条件（清 5 行文本） |

> 说明：
> - **汉字数**为实测 CJK 字符（05=24,971，与修订回执一致；01 由 31,347 增至 31,420）；摘要汉字 364–732 全部 ≤800（汉字口径）。
> - **评级口径**：A-＝仅有 P2 或单点 P1 可日清。七册均无新 P0、无结构/字数/摘要/引用体系硬伤；残留 P1 全部来自 Round 2 的合并条目 **R2-04（v0.3/v0.3.1 同步）**，且均为**一句话/一行式定点替换**，故七册维持/升至 **A-**。
> - **冻结结论**：按 Round 2 自定规则（“P1 必须定稿前修”），严格口径下**七册均“暂缓冻结”**——每册仍有 R2-04 的残留 P1；完成一次约 30 行定点文本同步（§4.3，预计 0.5–1 小时）后**七册全部可冻结**。若主进程明示“分册以 v0.2/v0.3 快照冻结、v0.3.1 差异由 R1 章按 R0 处理”豁免 R2-04，则 01–04/06/07 可即刻冻结（仅余 P2 勘误），**05 仍需改 1 行**（§4.2 F-05）后再冻结。

---

## §1 Round 2 P1 / P0 逐条关闭验证

### 1.1 P0（0 条）——PASS

本轮复核未见新增 P0：存档段 0–22、预算两列、16 B 热层 12 字段、crate 13+1、SystemId 74 行、时间轮 4096、`INTEGRATE/EVO` 默认关（05 已改写；02/03 见 §2）等结构硬门槛未被破坏。

### 1.2 四条 P1 关闭表

| 编号 | Round 2 问题 | 判定 | 行号证据（当前盘上） |
|---|---|---|---|
| R2-01 | 01:506 旧九行预算（2b 0.50–0.60、总 4.5–4.6、感知 1.00 等） | **PASS** | 01:506 已改为 R0 C-04 两列：“1024² 单步常规 2.32 ms / 峰值 4.00 ms（P99 ≤8 ms）；2a 0.30/0.60 + 2b 0.25/0.50（合计 0.55/1.10）；Perception 0.40/0.70；Planning 0.50/0.80（4u 0.20+4p 0.30；峰值 4u 0.30+4p 0.50）；Adjudicate 0.15/0.25；Move 0.25/0.40；Cycle 0.20/0.30；Event 0.10/0.15；Publish 0.15/0.25”，并明确“旧 PB §3.3 九行……已 deprecated（R0 v0.2/v0.3），本册不再使用”。01:505 PathQueue 已改“1.0 ms/tick P95 峰值上限/硬守卫、常规 0.20–0.40 ms 摊销，GATE-08”；01:656 范围闸门已改 I-01/I-02/I-03 已裁决措辞；01:36 已补 `state[3:2]` 冰。与 01:336–353 表及 R01 L650–670 一致 |
| R2-02 | 05:172–181 旧 `Command`/`Intent` 与 `CommandKind{Player,Mod,Narrative,Net}` | **PASS** | 05:173–180 已按 R0 TYPE-14/15/16 重写：`Command{seq,commit_tick,issuer,kind}`、`Issuer{Local,Player(PeerId),Mod(ModId),Narrative(NarrativeId),Replay}`、`Intent{actor,kind,target,priority_class,deadline_tick}`、`IntentKind` 白名单、`CommandBatch`/`BatchHeader`、`Job`（TYPE-31）、`ScheduledOp`（WHEEL-01）；05:189 明写“来源只由 `Issuer` 承载，不得再用 `CommandKind{Player,Mod,Narrative,Net}` 复制来源；不得新增 `Issuer::Host`（会话控制命令由 `Issuer::Player(host_peer)` 产生并广播）”；与 05:299–306、05:761 完全一致；`ScriptHost`/`PublishedFrame`/`ObservationView`/`Reach` 旧名 0 命中（05:211 已用 `HookHost`/`WorldView`/`FrameDelta`/`Observation`） |
| R2-03 | 05:201/659 `stream(…, ctr)` 与“ctr 计数器入档” | **PASS** | 全七册+附录 `\bctr\b` **0 命中**；05:209（CRATE-01）与 05:668–669（RNG）已改为 `derive_seed(seed, sys, entity, tick, salt)` / `stream(seed, sys, entity, tick, salt)`，“**`salt` 是固定标签，不是计数器**（常量枚举 `SaltTag as u64`）；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；**删除‘各系统 salt 计数器入档’（C-09）**”；与 R0 L436/HASH-01、L601（SAVE-05“无 salt 计数器”）一致 |
| R2-04 | v0.3 时序滞后（跨册，子项 a–i） | **PARTIAL** | 05 已按 v0.3 全部改写（见 §1.3）；但 01/02/03/04/06/07 仍有残留（见 §1.4）：`SAVE-08` owner 仍 06/16（06:271，R0 L604 为 06/22）；02/03 `INTEGRATE` 未标默认关（02:170/612、03:138）；04 仍 `price_q12: i32`（04:567，R0 L572 TYPE-35 为 `Price(i64)`）；06 未提 INV-09（06:169–200，R0 L159/L750）；01/07 仍称 render-demo 未出数 / script-bench 不存在（01:39/620/1039/1076/1144；07:405/1050/1065/1125/1221，实测已登记 EV-P17–P28）；01/02/03/06/07 仍把 PB v1.0 / ledger v1.1 / R0 v0.2 当现行；DetL1–3 别名注仅 05 有；04 Auto-Evo 仍称“离屏/区域级”未写 `Background/Periphery` 持久分区（04:790） |

### 1.3 05 的 v0.3/v0.3.1 对齐逐项验证（任务指定的 7 项）

| 检查项 | 判定 | 行号证据 |
|---|---|---|
| `FreqSpec` `sym/enabled` | **PASS** | 05:357：“`FreqSpec` 含 `sym: &'static str`、`phase_in_step`、`period`、`stagger`、`budget_key`、`enabled: bool`，RON 键 `sym/phase/budget`；加载期校验 `sys` 唯一 `(sys, variant)`……”（与 R0 §2.3 L345–354 一致） |
| `BlockPresence` 768 B/chunk | **PASS** | 05:499（16×u64/块/层×6 层＝**768 B/chunk** ⇒ 1024² 768 KiB、2048² 3 MiB；“更正 PB/13 旧 96 B/chunk 口径”）、05:534、05:934、05:966；旧 `96 B/chunk` 仅出现在“旧口径作废/更正”注（05:499/877/934） |
| 过绘分档 | **PASS** | 05:727（RENDER-04：可见 ≤5,000；**low/medium ≤2.5×、high ≤10×**，T-04）、05:729（RENDER-06）、05:854（GATE-12）；与 R0 L735/L726 一致 |
| `DetL1–3` | **PASS** | 05:659 标题“DetL1 / DetL2 / DetL3；旧称 L1/L2/L3”，05:665–669 三级表 + 命名约定（`DetL1/2/3`、`LOD0–LOD3`、`T0–T9`），并注明“GATE-03 含同线程数、1T vs 8T 为门禁子项”；05:845/910/929 一致 |
| GATE-12/13 | **PASS** | 05:854（render-demo 已实测 EV-P17–P24、RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy、`[原型未迁移]`；B4 内置 20k 未达/自研实例批次达；B10/B11 等仍 `[待实测 GAP-P02]`）；05:855（`wb_script` 保留未创建、核心调用计数==0；script-bench 已实测 EV-P25–P28，0.4 ms 仅为 M-05 P3 条件预留、`BUD-SCRIPT=0`） |
| `INTEGRATE` 默认关 | **PASS** | 05:363（`enabled=false` 默认关；DA-11 严格等价通过才启用；未通过 fallback=`DeferredSettlement`；误差界仅观测；`catch_up`）、05:463、05:846（GATE-04）、05:925（§11.2 条 4）；`EVO` 默认关 + `Background/Periphery` 见 05:375/763；`PATH-01`（256/64/384/512/2048/4096/8）见 05:441–455/850 |
| `StateHash@50 / world_hash@400` | **PARTIAL（残留 1 处 P1）** | 05 未写 `world_hash` 低频 400 tick/`HashCadence`；05:376 表仍写“`HASH` 每 50 tick”，**05:679 仍写“周期采样：每 50 tick 或每 20 tick 取一次 `world_hash`（可调）”**——与 R0 L253（SYS-0086：StateHash 50 tick/批次后、全图 world_hash 默认 400 tick 或命令驱动、**禁止每 50 tick 全图 world_hash**）及 L545（TYPE-17）直接冲突。05:665/777/845 的“每 50 tick `world_hash`/`StateHash`”系照抄 R0 L747 GATE-03 原文，可容忍。另 05:5/918/922/1085 版本号写“R0 v0.3”，盘上已 v0.3.1（P2） |

> 05 其他验证：INV-09 已入 GATE-06（05:848）；`NET-01` 按档快照上限/超时/D 1–4/Authority 切换见 05:931（§11.2 条 9）、05:754、05:975（S11）；PB v1.1 / ledger v1.2 见 05:877/922/1085；I-02 B0 展开见 05:211/936（§11.2 条 14）；`SYS-ALIAS` 已改 `C-02/ALIAS`（R2-06 关闭）；旧类型名已清（R2-07 关闭）；R2-13/R2-14 关闭。

### 1.4 R2-04 子项 a–i 逐册状态

| # | 子项 | 状态 | 残留位置 |
|---|---|---|---|
| a | `SAVE-08` owner 06/22 | **OPEN** | 06:271 仍 `owner 06/16`（R0 L604 明示“原 06/16 的 16 系主题编号”已校正） |
| b | `INTEGRATE` 标默认关 + `DeferredSettlement` | **PARTIAL** | 05 已关；02:170/612、03:138 未标默认关/回退（02:612 仅写“必须等价或过 D9 测试；激活前 catch_up”） |
| c | `Price(i64)` | **OPEN** | 04:567 `MarketGood{ stock: i32, reserved: i32, price_q12: i32, ema_price_q12: i32 }`；R0 L572 TYPE-35 明示 `Price(i64)`（i64 Q12，范围 [1, 2^24]）；04 全文无 `Price(i64)` |
| d | `INV-09` 全零规范化 | **PARTIAL** | 05:848 已写入；06:169–200 覆盖表未列暖层/元素层全零规范化（仅地形行写“RLE 归一化后字节”），`06` 全文无 `INV-09`/“全零” |
| e | render-demo/script-bench 已实测/已登记 | **PARTIAL** | 05 已关（854/855/931/934）；01:39（“render-demo/script-bench/wb_headless bench 待实测”）、01:620、01:1039（“预留 EV-P17…P24 / EV-P25…P28”）、01:1076、01:1144；07:405（“render-demo 尚未出数、script-bench 不存在”）、07:1050（“render-demo 结果为空”）、07:1065、07:1125（状态表“results/ 为空；script-bench 不存在”）、07:1221 |
| f | `NET-01` 冻结 | **CLOSED** | 05:754、931、975（§11.2 条 9） |
| g | PB v1.1 / ledger v1.2 | **PARTIAL** | 05 已关（877/922）；01:39/170/1076/1144 仍 v1.0/v1.1；02:1034 仍 PB v1.0 + 本册引 R0 v0.2；03:892/1051–1052 仍 v1.0/v1.1；06:1134–1137 仍 R0 v0.2/PB v1.0/ledger v1.1；07:43/387/403/1167/1258–1261 仍 v1.1/v1.0/R0 v0.2 |
| h | `DetL1–3` 别名注 | **PARTIAL（P2）** | 仅 05 有（659/665–669/929）；01/02/03/04/06/07 仍写 L1/L2/L3 且无别名注 |
| i | `PATH-01` 与 `EVO` 持久分区 | **PARTIAL（P2）** | 05 已关（441–455/375/763）；04:790 仍写“仅对**离屏/区域级**”，未写 `Background/Periphery` 持久分区（04 全文 0 命中 `Background/Periphery`） |

---

## §2 R0 v0.3.1 新口径滞后扫描（全量 grep，按册计数）

### 2.1 计数矩阵

> 口径说明：“命中”= 行级正则命中数；“可容忍”= 否定句/更正注/deprecated 标注/照抄 R0 GATE-03 原文；“P1/P2”= 有效残留。脚本全量扫描 8 个文件（含 04 附录），并逐条回读上下文。

| 扫描项（应改为） | 01 | 02 | 03 | 04 | 04a | 05 | 06 | 07 | 分类结论 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `96 B/chunk`（应 **768 B**） | 0 | 0 | 0 | 0 | 0 | **3** | 0 | 0 | 05:499/877/934 全为“旧 96 B 口径作废/更正”说明 → **可容忍**；无有效残留 |
| `ctr`（应 `salt` 固定标签） | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **PASS**（全 0） |
| `CommandKind` 旧枚举（`{Player,Mod,Narrative,Net}`） | 1 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 01:431、05:189/313/761 全为否定句（“不得再用/不得用”） → **可容忍** |
| `Issuer::Host` | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 05:189 为禁止句（“不得新增 `Issuer::Host`”） → **可容忍** |
| `每 50 tick world_hash`（应 StateHash@50 / world_hash@400） | 1 | 1+1 | 1 | 3 | 0 | 3+**1** | 1+2 | 7 | 照抄 R0 L747 GATE-03 的“每 50 tick `world_hash`/`StateHash`”共 17 行 → **可容忍**；**05:679 为 P1**（独立写“每 50 tick 或每 20 tick 取一次 `world_hash`”）；05:376“`HASH` 每 50 tick”、06:205/211“每 50 tick 比 `world_hash`”、02:853“`HASH`（50 tick）…每 50 tick 哈希” → **P2**（需注明 StateHash/world_hash 两档） |
| `H=50` / `H = 50` | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 06:511“联机相关参数（`D=2` tick、`H=50` tick…）”；与 R0 L496 NET-01“周期 `StateHash`（每 50 tick）”一致；`H` 非 R0 符号 → **可容忍（P2 建议注明＝StateHash 间隔）** |
| 未标注旧预算（4.5–4.6 / planning 1.00 / 0.60 / 0.40 / 2b 0.50–0.60 单列） | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 所有命中均在 deprecated 注（01:354/506、02:759、03:892、04:131、05:167/923、07:403/1259） → **PASS** |
| `3×2048²` / `3×2048` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **PASS**（全 0；M-08-7 旧“3×2048²”口径已清） |

### 2.2 有效残留（P1 / P2）

**P1（v0.3.1 直接矛盾/事实性旧句，定稿前必须修）**

| 编号 | 册:行 | 现状 | 应改为（R0 v0.3.1） |
|---|---|---|---|
| F-01 | 01:39、170、620、1039、1076、1144 | “PERF_BUDGET.md v1.0 / evidence-ledger v1.1（EV-P01…P16）”“render-demo/script-bench 待实测/预留 EV-P17…P28” | PB **v1.1**、ledger **v1.2**（EV-P01…P35）；render-demo EV-P17–P24、script-bench EV-P25–P28 已实测登记；仅 `wb_headless bench`/GAP-P18 仍待实测 |
| F-02 | 02:170、612 | `INTEGRATE` 列表未标默认关；612 无 fallback | 按 R0 L207 SYS-0018：**默认关闭（`enabled=false`）**；仅 DA-11 严格等价通过后启用；fallback=`DeferredSettlement`；误差界仅观测 |
| F-03 | 03:138 | `INTEGRATE` 列表未标默认关（仅“catch_up 等价测试”） | 同 F-02 |
| F-04 | 04:567 | `price_q12: i32`、`ema_price_q12: i32`（下方 `price_change_q12(cur: i32…)` 亦 i32） | 按 R0 L572 TYPE-35：**`Price(i64)`**（i64 Q12，范围 [1, 2^24]） |
| F-05 | 05:679、376 | 05:679“每 50 tick 或每 20 tick 取一次 `world_hash`（可调）”；05:376“`HASH` 每 50 tick” | 按 R0 L253/L545：**`StateHash` 轻量：50 tick/批次后；全图 `world_hash` 低频：默认 400 tick 或命令驱动 `HashCadence`；禁止每 50 tick 全图 `world_hash`**（实测 1024²≈23.2 ms、2048²≈93.7 ms，不计入 GATE-09 P99） |
| F-06 | 06:271 | `SAVE-08` `owner 06/16` | R0 L604：`owner 06/22`（v0.3 校正） |
| F-07 | 06:169–200 | `world_hash` 覆盖表未提 `INV-09` 全零规范化（暖层/元素层）与 `SPARE4/SPARE7` 恒 0 | 按 R0 L159/L750：已分配但全零的暖层/元素层块按未分配处理（或阶段 8 确定性压实）；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv` |
| F-08 | 07:405、1050、1065、1125、1221 | “render-demo 尚未出数/结果为空、script-bench 不存在/未出数” | 已实测登记：render-demo **EV-P17–P24**（RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy，`[原型未迁移]`；B4 内置 20k 未达、自研实例批次达）；script-bench **EV-P25–P28**（0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`）；仅 `wb_headless bench`/GAP-P18、B10/B11 等仍待实测 |

**P2（可同批日清或定稿后勘误）**

| 编号 | 册:行 | 问题 |
|---|---|---|
| F-09 | 01:365 | `OrderKey.priority: i16`，R0 L583 ID-04 为 `u16` |
| F-10 | 01:432、434 | `〔R0:TYPE-14〕`、`〔R0:TYPE-01〕` 缺 `C-03/` 表前缀；01:9 `C-0x/…`、01:266 `C-03/CRATE-xx` 为占位写法（建议标“示例/…范围”） |
| F-11 | 01:1076；02:929；03:894 | 内容档仅写 C0/C1/C2 容量，未并注 M-01 门槛（40→≥120→300–500；可求值规则 20k–50k；01:485 已补） |
| F-12 | 02:695 | `STAGE-2B` 非 R0 行号（应为 `C-04/STG-2B`） |
| F-13 | 02:26、1010；03:185/422/482/499/795/876/892/953×2/988 | `〔R0-DEC-09〕`/`〔R0-DEC-12/13/11〕` 缺 `R0:` 前缀（共 12 处；内容正确） |
| F-14 | 04:137/289/296/1207/1325/1326、附录:296/323 | 在 `〔R0:…〕` 括号内混入 `F-06`/`F-07`（应移出或标 `CONFLICT_ADJUDICATION §F`） |
| F-15 | 04 附录:333 | 标题“合计约 100 条”，实际 155 条（附录:510 与 EXTRA_INDEX:13 均 155） |
| F-16 | 04:637 | “抽象乡民的迁徙只改聚落 `Demography`…”——与 04:70 统一口径（默认档“统计群体（单位）”，仅压力档“抽象人口”）不一致，应改“统计群体（单位）的迁徙…” |
| F-17 | 04:5 | 一致性声明仍写“按 R0 v0.2（2026-12-17 19:11 终稿）对齐” |
| F-18 | 02:941、1034；03:892、953、1051–1052；06:49、82、1134–1137；07:403、43、387、1167、1258–1261 | 旧版本引用：R0 v0.2、`PERF_BUDGET.md` v1.0、`evidence-ledger.md` v1.1（盘上：R0 v0.3.1 / PB v1.1 / ledger v1.2；另 01:9/266 已注“盘上最新 v0.3”，可一并改 v0.3.1） |
| F-19 | 05:5、918、922、1085 | 版本标签“CONTRACTS-R0.md v0.3（2026-12-17，最小修订）”，盘上为 v0.3.1（2026-12-18）；内容已含 v0.3.1 各项，仅版本号滞后 |
| F-20 | 02:853；06:205、211、215 | `HASH` 50 tick 表述未区分 StateHash（50 tick）/world_hash（400 tick/HashCadence）；06:211“每 50 tick 比 `world_hash`”建议改“比 `StateHash`（world_hash 每 400 tick/检查点）”；06:511 `H=50` 建议注明“=StateHash 间隔” |
| F-21 | 01/02/03/04/06/07 确定性分级处 | 仍写 L1/L2/L3 未加 `DetL1–3` 别名注（R0 v0.3 L15；05:659/665–669 已做） |
| F-22 | 04:790 | Auto-Evo“仅对离屏/区域级”，未写 `Background/Periphery` 持久分区（R0 L244 SYS-0076；05:375 已写） |
| F-23 | 07:1054 | Q-09 标题仍“内容规模 300+ 物种 / 万级规则 / 148 候选生物”，建议按 M-01 同步（40→≥120→300–500；规则 20k–50k） |
| F-24 | EXTRA_INDEX:11、19 | 两条旧描述：L11“十主 crate + 可选外围 crate”；L19“16 crate 依赖图与 profile”（现行：13 active + 1 reserved） |
| F-25 | 03:894（可选） | C2（300+/10,000+）可补 M-01 门槛一行（同 F-11） |

> 非问题备忘：02/03/04/06/07 对 `wb_engine`/`wb_replay`/`wb_testkit`/`wb_script` 的出现均为“无/不设/保留名、不创建”等否定语境；旧 SystemId 名（`WorldGen/Elem/BATTLE/LIFE/Rule`）0 有效命中；`1024 桶` 仅 02:1078（Widelands 直方图）与作废注；`季=120` 仅作废说明；反例/闸门（GAP-P17 已关闭）均正确。

---

## §3 跨册一致性复核

### 3.1 一致性矩阵

| 项目 | 结论 | 证据（抽检） |
|---|---|---|
| crate 13 active + 1 reserved（`wb_script` 不创建；无 `wb_engine/wb_replay/wb_testkit`；`wb_ui` 非独立 crate） | **一致** | 01:40/266；02:157；03:285（“活动 crate 13 个”+保留名）；04:93；05:205（13 active + 1 reserved = 14 编号）；06:92（引用完整表）；07:14/106/164 |
| SystemId 74 行（全大写 R0 名；`COMBAT`+`WAR`；`WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM/RELATION/MOOD/REPRO`） | **一致** | 01:992；02:158–175（表）；03:133–146；04:104–118；05:120/355–376（74 行）；06:162；07:155；旧名/自造名 0 有效命中 |
| 存档段 0–22 + footer + 子区 16A–16E/18A–18D（`jobs_ops`=11；20–22=mod_data/narrative_log/external_inputs） | **一致** | 06:259–285（唯一权威引用表）；01:1001；04:137/1207/1325；07:1059；04 附录:145–159；旧 23–28 仅“作废”出现 |
| 预算两列（1024² 常规 2.32/峰值 4.00；512² 2.00；2048² 8.00；规划峰值 0.80＝0.30+0.50；PathQueue 1.0 峰值上限/常规 0.20–0.40） | **一致** | 01:336–353/506；02:843–855；03:90–103；04:131–146；05:167；07:403；01:505 |
| 时间轮 4096 桶＋溢出 | **一致** | 01:167/504；02:39；03:153–158；05:390–393/951；06:1087；07:157/413 |
| M-01 内容规模门槛（40→≥120→300–500；可求值规则 20k–50k） | **部分**（P2 F-11/F-23） | 01:485 完整（+20k–50k）；04:53/729/844 完整；02:929 仅 40/300–500；03:894 未注；07:1054 标题旧 |
| 历法（400/100/40/240；10 tick/s；1 格=4 m） | **一致** | 01:162；02:49；03:38–44；04:45；05:321；06:122；07:311 |
| 群系“后者覆盖”（priority 升序、命中继续、后匹配覆盖、`rocky-wasteland` 首位） | **一致** | 02:541–560/970；04:870；01:618；无“命中即 break”有效命中 |
| 人口术语（默认档“统计群体（单位）”；仅压力档“抽象人口”） | **一致**（仅 04:637 残留，P2 F-16） | 01:485/502；02:41/840；03:224–225；04:48/70/1327；05:510/929；07:312；07:985 为 V1 历史事实（可容忍） |
| 确定性分级 L1 / DetL1–3 | **小差**（P2 F-21） | 05 全册 `DetL1–3` + 别名注；其余六册仍 `L1/L2/L3`（语义一致：同构建×同平台×同种子×同命令×同线程数×同 `data_hash`；1T vs 8T 门禁子项） |
| `Token` 摘要汉字口径 ≤800 | **通过** | 465/381/657/464/454/364/732 |

### 3.2 `〔R0:…〕` 引用计数与抽检 20 条

- 计数（全量提取 `〔…〕` 内含 R0 的括号）：01=89、02=101、03=170、04 主文=102、04 附录=14、05=140（修订后 +29）、06=136、07=104；合计 **856**（05/R2 后新增引用全部可解析）。
- 唯一性扫描：有效行号 token 均可解析；坏 token 残留 1 个：02:695 `STAGE-2B`（P2 F-12）；占位写法 01:9/266（P2 F-10）；表前缀缺失 01:432/434（P2 F-10）；非 R0 号混入 04 的 `F-06/F-07`（P2 F-14）；`〔R0-DEC-…〕` 缺前缀 12 处（P2 F-13）。05:120 `SYS-ALIAS` 已修（现为 `C-02/ALIAS`）。
- 随机抽样 23 条（每册 3 条、04 附录 2 条，种子 20261218；下表列 20 条）：**20/20 可解析**。

| # | 册:行 | 引用 | R0 v0.3.1 定义行 | 结果 |
|---:|---|---|---:|---|
| 1 | 01:514 | `C-04/TIER-03` | L638（TIER 表行） | OK |
| 2 | 01:37 | `C-02/WHEEL-01` | L430（时间轮冻结段） | OK |
| 3 | 01:862 | `C-03/CRATE-03` | L472（CRATE 表行） | OK |
| 4 | 02:281 | `C-01/K-01` | L28（K 表行） | OK |
| 5 | 02:325 | `C-02/HASH-01` | L436（§2.4 标题） | OK |
| 6 | 02:39 | `C-02/WHEEL-01` | L430 | OK |
| 7 | 03:843 | `C-03/SAVE-12` | L608（SAVE 表行） | OK |
| 8 | 03:229 | `C-03/SAVE-07` | L603（SAVE 表行） | OK |
| 9 | 03:992 | `C-03/CRATE-03` | L472 | OK |
| 10 | 04:732 | `C-02/HASH-01` | L436 | OK |
| 11 | 04:1207 | `C-03/SAVE-21` | L617（SAVE 表行） | OK |
| 12 | 04:736 | `C-01/H-07` | L69（H 表行） | OK |
| 13 | 04:303 | `C-04/TIER-01` | L636（TIER 表行） | OK |
| 14 | 04:167 | `C-01/W-03` | L114（W 表行） | OK |
| 15 | 05:276 | `C-02/STAGE-01` | L177（STAGE 表行） | OK |
| 16 | 05:474 | `C-02/HASH-01` | L436 | OK |
| 17 | 06:259 | `C-03/SAVE-FOOTER` | L619（SAVE 表行） | OK |
| 18 | 06:92 | `C-03/CRATE-01` | L470（CRATE 表行） | OK |
| 19 | 07:7 | `C-04/GATE-03` | L747（GATE 表行） | OK |
| 20 | 07:106 | `C-03/CRATE-14` | L483（CRATE 表行） | OK |

> 另 3 条抽样（05:669 `C-02/HASH-01`→L436；06:515 `C-04/GATE-15`→L759；07:155 `C-03/ID-04`→L583）亦 OK。R0 定义行按“表格首列行 / 小节标题”定位；`C-02/HASH-01` 首次字面出现于 L736 仅因他行引用，定义为 §2.4（L436）。

### 3.3 notes verify 与 EXTRA_INDEX

- **notes verify（实跑）**：`AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 14 note(s) tree and relative links verified`；`…verify-agent-note-format.ts` → `ok: 14 note(s) verified`。14 篇 Note 文件全部存在（01/02/03/04/05/06/07 各 2 篇）。
- **EXTRA_INDEX 完整性 22/22**：22 条登记＝01–07 主文 7 + 04 附录 1 + Note 14；22 个路径 `os.path.exists` 全部存在。仅 L11、L19 两条描述文字旧（P2 F-24，R2-12 未清）。
- 分册内相对 Markdown 链接：02（2 条）、06（1 条，代码样例 `…w, &mut assumed` 假阳性）、07（2 条）均可解析，无断链。

---

## §4 最终评级、冻结结论与定点小修清单

### 4.1 最终评级

| 册 | R2 → Final | 依据 |
|---|---|---|
| 01 | A- → **A-** | R2-01 关闭；R2-04 残留 1 组（6 行版本/状态）+ 5 P2；单点可日清 |
| 02 | A- → **A-** | R2-04 残留 1 组（2 行 INTEGRATE）+ 7 P2 |
| 03 | A- → **A-** | R2-04 残留 1 组（1 行 INTEGRATE）+ 5 P2 |
| 04 | A- → **A-** | R2-04 残留 1 处（Price i32）+ 5 P2 |
| 05 | B+ → **A-** | R2-02/R2-03 关闭；R2-04 仅 1 处（`world_hash` 采样行）+ 2 P2；其余 05 对齐项全 PASS |
| 06 | A- → **A-** | R2-04 残留 2 处（INV-09 缺注、SAVE-08 owner）+ 4 P2 |
| 07 | A- → **A-** | R2-04 残留 1 组（5 行实测状态）+ 4 P2 |

### 4.2 冻结结论

- **严格口径（按 R2 规则：P1 必须定稿前修）**：**七册均“暂缓冻结”**，但全部为**定点文本同步级**（无 P0、无结构/字数/引用/一致性硬伤）；完成 §4.3 一次约 30 行替换（0.5–1 小时）后**七册全部可冻结**。优先级：**05（1 行）→ 04（1 行）→ 02/03（INTEGRATE 各 1–2 行）→ 06（2–3 行）→ 07（5 行）→ 01（6 行）**。
- **豁免口径（若主进程拍板“分册作为 v0.2/v0.3 快照定稿、v0.3.1 差异由 R1 章按 R0 处理”）**：01/02/03/04/06/07 可**即刻冻结**（残留 P1 转为 R1 阶段勘误清单 §2.2/F-01…F-08）；**05 仍建议先改 05:679（1 行）再冻结**（否则把“每 50 tick 全图 world_hash”写进已宣称 v0.3 对齐的册内，与 R0 L253 直接冲突）。
- **建议**：选严格口径做一次机械同步 pass（成本极低，且 05 已是 v0.3 口径，统一后七册口径一致，便于 R1 章直接引用）；冻结后如再发现与 R0 冲突，一律以 R0 v0.3.1 为准走 `[CONTRACT-CHANGE]`，不回写分册。

### 4.3 定点小修清单（建议同一批完成）

**P1（8 条，均为一行式）**

1. **F-05（05）**：`05:679` 改为“`StateHash` 每 50 tick 或批次后；全图 `world_hash` 低频（默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图）”；`05:376` 表“`HASH` 每 50 tick”改为“`HASH`（`StateHash` 50 tick / `world_hash` 400）”。
2. **F-04（04）**：`04:567` `price_q12`/`ema_price_q12`（及相关函数参数）改 `Price(i64)`（i64 Q12，[1, 2^24]），引 `〔R0:C-03/TYPE-35〕`。
3. **F-02（02）**：`02:170` 表格 `INTEGRATE` 行加“**默认关闭 `enabled=false`**；fallback=`DeferredSettlement`”；`02:612` 补“默认关；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`”。
4. **F-03（03）**：`03:138` 同 F-02 加默认关/回退。
5. **F-06（06）**：`06:271` `owner 06/16` → `owner 06/22`。
6. **F-07（06）**：`06:169–200` 哈希覆盖表补一行：“已分配但全零的暖层/元素层块按未分配处理（或阶段 8 确定性压实）；`SPARE4/SPARE7` 恒 0（`〔R0:C-01/INV-09〕`；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`）”。
7. **F-01（01）**：`01:39/170/620/1039/1076/1144` 统一改“PB v1.1 / ledger v1.2（EV-P01…P35）；render-demo EV-P17–P24、script-bench EV-P25–P28 已实测登记（`[原型未迁移]`）；`wb_headless bench`/GAP-P18 待实测”。
8. **F-08（07）**：`07:405/1050/1065/1125/1221` 同步为“render-demo EV-P17–P24 已登记、script-bench EV-P25–P28 已实测（`[原型未迁移]`）；仅 B10/B11/集显/端到端呈现/UI 中文/真实阴影与 `wb_headless bench` 待实测”。

**P2（可同批或冻结后勘误，F-09…F-25）**：见 §2.2 表；优先顺手：`02:695 STAGE-2B→C-04/STG-2B`；`01:365 i16→u16`；`04:637 抽象乡民→统计群体（单位）`；`04 附录:333 约 100 条→155 条`；`04:137/289/296/1207/1325/1326+附录:296/323` 的 `F-06/F-07` 移出 `〔R0:…〕`；`02/03` 的 12 处 `〔R0-DEC-…〕` 加 `R0:` 前缀；`01:432/434` 加 `C-03/` 前缀；版本号统一（R0 v0.3.1 / PB v1.1 / ledger v1.2）；`EXTRA_INDEX:11/19` 两条描述；`07:1054` Q-09 标题；`DetL1–3` 别名注（六册各加一句）；04:790 补 `Background/Periphery` 持久分区。

---

## §5 方法与命令摘要

```bash
cd "E:/新worldbox项目调查/参考项目/synthesis/volumes"
# 1) 旧口径/新口径全量扫描（Python，按册计数并回读上下文）
#    扫描项：96 B/chunk、\bctr\b、CommandKind{Player..}、Issuer::Host、每 50 tick world_hash、
#            H=50、4.5–4.6/planning 1.00/感知 1.00/提交 0.60 等旧预算、3×2048²、
#            R0-DEC 前缀、STAGE-2B、SYS-ALIAS、ScriptHost/PublishedFrame/ObservationView、F-06/F-07 in 〔R0〕
# 2) 引用计数与可解析性：提取 856 个含 R0 的 〔…〕 括号，逐 token 对照 CONTRACTS-R0 v0.3.1（L1–L960）；
#    随机抽样 23 条定位定义行（seed 20261218）→ 23/23 OK
# 3) 跨册一致性矩阵：crate 13+1、SystemId 74、SAVE 0–22+16/18 子区、预算 2.32/4.00 与 0.80、
#    4096 桶、M-01、历法、群系后者覆盖、人口术语、L1/DetL1–3
# 4) notes verify：
AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
#    → ok: 14 note(s) tree and relative links verified / ok: 14 note(s) verified
# 5) EXTRA_INDEX：22 条路径逐条 os.path.exists → 22/22 OK；分册内相对链接抽检无断链（仅 1 处代码样例假阳性）
# 6) CJK/摘要字数统计：01 31,420 / 02 21,136 / 03 18,716 / 04 27,086 (+5,109) / 05 24,971 / 06 21,940 / 07 39,988；
#    摘要汉字 465/381/657/464/454/364/732
```

> 审校纪律：只读七册与附录、notes、EXTRA_INDEX、契约；未改动任何分册正文。唯一写入：本报告、`volumes-final-signoff-SUMMARY.md`、`synthesis/blueprint/INBOX.md` 追加 1 条（F-01…F-08 残留 P1）。
>
> 结束。请主进程二选一：① 按 §4.3 做一次 ~30 行机械同步后冻结七册（推荐）；② 明示 R2-04 豁免并把 F-01…F-08 转为 R1 勘误清单，其中 05:679 仍建议先修 1 行。
