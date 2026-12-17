# net-loopback-bench — 联机锁步 / 失步 / 重连原型结果（2026-12-17）

> 标记：`[原型实测·开发机]` `[原型未迁移]`。测试机 i7-12700H（14C/20T）、Win11 10.0.26100、15.8 GiB、rustc 1.100.1、release `opt-level=3, lto=thin, codegen-units=1`、**纯 std 零依赖**；3 次运行中位（`results/run1..3.txt` → `results/summary.txt`）。原型不是生产 `wb_net`：世界为 32×32（1024 格）+ 64 初始单位、哈希为自写 128-bit 混合、快照为 `WBSV` 子集、传输为进程内离散事件 loopback（逐帧 ack 可靠层）。
>
> - 代码与复现：`prototype/net-loopback-bench/`（`README.md` 含模块表、协议时序、与蓝图差异、测试清单）
> - 原始输出：`prototype/net-loopback-bench/results/{run1,run2,run3,summary,tests}.txt`；`.wbd` 样例：`results/wbd/desync-6287588029762633729-3050-{host,peer2}.json`
> - 测试：**42 项全过**（12 单测 + 14 集成 `tests/selftest.rs` + 16 集成 `tests/selftest2.rs`）

## 1. 原型覆盖范围（对照 23 章 / 12 章）

| 蓝图要素（23 章） | 原型实现 | 验证 |
|---|---|---|
| 主机排序确定性合作锁步、意图/命令分离（`IntentEnvelope` → `Command`） | `Host::process_intents`：校验 epoch/未知 peer/去重/权限 → 按 `(commit_tick, issuer_rank, client_seq, kind_tag)` 排序 → 赋 `seq` 与 `commit_tick = host.tick + D` → 广播 `CommandBatch` → 本 tick 应用 | t02/t03/t26 |
| `CommandBatch`/`BatchHeader{world_id, epoch, seq, prev_seq, commit_tick}` | `wire.rs` 手写编码 + `prev_seq + cmds.len() == seq` 强校验；`seq` 幂等去重 | t08/t09/t26 |
| 输入延迟（latency 0–5 tick）、抖动、丢包重传 | `Net`：链路延迟/抖动/丢包由确定性 `mix64` 派生；逐帧 `msg_id`+`TransportAck`+RTO 重传+去重；延迟 0–5 均测 | t03/t04/t05/S11 |
| 周期 `world_hash` + `PartsHash` + `SyncRing`（64 tick） | 每 H tick 双向比对（主机比客户端报告 + 客户端比主机报告；早到报告暂存）；`SyncRingEntry{tick, cmd_seqs, fact_digest}` | t01/t10/t11/t22 |
| `epoch` 门控 + `invalidate{Resync, Handover}` | `Invalidate{new_epoch, reason, from_tick}`；旧 epoch 意图 `RejectIntent{StaleEpoch}`、旧 epoch 批次丢弃；`Handover` 仅枚举预留 | t07/t08 |
| `invalidate::Resync`：失步端请求 → 快照 → 加载 → `epoch+1` → 缓冲重放 → 哈希一致 | `Desynced → ResyncRequest → SnapshotBegin/Chunk(≤2/tick)/End → 校验/解码 → Ack → 重放缓冲 → catch-up` | t10/t11/t12/t13/t25 |
| 断线重连 / 中途加入（快照 cut-over） | `Hello/Welcome/Invalidate/SnapshotBegin…/Ack`；断线期间主机继续；重连/加入走同一 `begin_cutover` | t14/t15 |
| 时间控制（暂停/加速同步） | `TimeCtrl{paused, speed, host_tick}`；帧驱动按 `speed` 推进 tick；非排序者 `SetPaused/SetSpeed` 被拒 | t17/t18/S6 |
| 失步注入 + `.wbd` 证据包 | `TamperKind::{Cell, UnitEnergy, UnitPos}`；host/peer 两端 JSON 摘要（`sync_ring`/`commands_tail`/`hash_reports`/`perf`） | t10/t11/t30 |
| 12 章 `world_hash`/`PartsHash`/`.wbd` 口径 | 全图 hash（tick/world_id/seed/rng/next_id/cells/units）+ 4 栏 PartsHash（roster/terrain/rng/clock）；`snap.tick`/`snap.seq` 约定 | 单测/t24 |

**未实现（原型外）**：`content_hash`/`rule_hash` 握手与 `Reject{ContentMismatch}`、`net.max_cmds_per_sec` 限速与 payload 上限、`ModCmd`/`NarrativeCmd`/`ModChannel`、主机迁移（`Handover` 选举）、`pause_on_desync`、`wb_headless replay --compare` 离线复现、真实传输（QUIC/TCP/中继）、NWRP 落盘、完整 8 阶段 `step_world`。

## 2. 微基准 `[原型实测·开发机]` `[原型未迁移]`

世界 1024 格 + 64 单位（20,000 次 × 5 轮中位）：

| 项 | 中位 | 备注 |
|---|---|---|
| `world_hash` | **2.28 µs**（2.06–2.35） | 覆盖 tick/world_id/seed/rng/next_id/1024 格/64 单位（≈2.3 KB） |
| `parts_hash`（4 栏） | **2.26 µs**（2.09–2.35） | roster / terrain / rng / clock；生产 10 栏约 ×2.5 数据量 |
| `world_hash` @ 2,161 单位（S2 末） | **40.6 µs** | 随单位数线性（每单位 ≈18 ns） |
| `CommandBatch` 1 cmd（110 B）encode / decode | 0.148 / 0.159 µs | WBN1 头 22 B + 尾 8 B = 30 B 固定开销 |
| `CommandBatch` 4 cmd（226 B）encode / decode | 0.319 / 0.351 µs | |
| `CommandBatch` 16 cmd（690 B）encode / decode | 0.948 / 1.108 µs | |
| 帧尺寸 | Intent 65 B；IntentAck 55 B；HashReport（含 4×16 B parts）127 B（无 parts 63 B）；SnapshotChunk(512 B 数据) 554 B；Invalidate 47 B | 生产 10 栏 PartsHash 的 HashReport ≈ 127 + 96 = 223 B |
| 快照（2,258 B，64 单位）encode / decode | 2.84 / 3.94 µs | `WBSV` 子集；生产 1024² 快照 13.13 MiB/62.3 ms（save-bench） |

**对照 save-bench**：`world_hash` 1024²/20k 实体全图 23.2 ms、`PartsHash` 23.6 ms。原型 2.28 µs 仅说明轻量口径下开销可忽略；生产 1024² 上 `H=50` 全图哈希 = 每 tick 摊销 0.46 ms，**远超**命令阶段 `BUD-CMD` 0.05 ms 量级 → 见 §5 建议 3。

## 3. 场景实测（3 次中位）

| 场景 | 配置 | 关键结果 |
|---|---|---|
| S1 无输入基线 | 2 peer，latency 0，1000 tick | 2.7 ms；0.08 帧/tick、5.84 B/tick（仅每 50 tick HashReport 127 B×2 + ack）；一致 |
| S2 密集锁步 | 4 peer，10,000 tick，脚本每 5 tick/客户端（6,090 命令），latency 0，D=2，H=50 | **328.0 ms**；**6.29 帧/tick、354.6 B/tick**（数据 3.15 帧/326.2 B；ack 3.15 帧/28.3 B）；峰值 22 帧/1,449 B；**10.33 帧/命令、582 B/命令**；末 2,161 单位；host 内存 788 KB、peer 132.6 KB；0 重传；一致 |
| S3 丢包锁步 | 4 peer，10,000 tick，latency 1、jitter 1、loss 2%、RTO 5、D=12 | **333.6 ms**；5.98 帧/tick、343.5 B/tick；重传 1,226（2.009%）、丢弃 1,226、重复丢弃 609；**重同步 0**；一致 |
| S4 失步→Resync | 4 peer，5000 tick，latency 1，tamper(peer2, Cell)@3003，H=50 | 40.2 ms；**检出 tick 3050（延迟 47 tick）**；`diff_parts=["terrain"]`；快照 tick 3051、5,552 B、11 块（512 B/块、2 块/tick）；**Ack 延迟 7 tick**；epoch=1；peer1/3 0 mismatch；一致；`.wbd` 13,345 B（host）+ 13,376 B（peer2） |
| S5 中途加入+重连 | 3 peer 起步，5000 tick，latency 1；Join(3)@1200、Disconnect(2)@2000、Reconnect(2)@2300 | 36.2 ms；快照 2 次共 7,468 B/16 帧；peer3@1201：3,194 B、7 块、Ack 5 tick；peer2@2301：4,274 B、9 块、Ack 6 tick；peer1 0 mismatch；一致 |
| S6 时间控制不变性 | 4 peer，2000 tick；A=1×；B=10/20/5 倍速 + 50 帧暂停（2000 tick） | 最终哈希相同、命令日志逐字节相同、两端一致 |
| S7 规模扫描 | 2/3/4 peer × 10,000 tick，脚本每 10 tick/客户端（1,099/2,098/3,096 命令），latency 0，D=2 | **52.9 / 110.6 / 189.7 ms**；0.70/1.80/3.30 帧/tick；36.4/99.1/188.1 B/tick；peer 内存 60.8/71.0/91.7 KB；host 181/338/407 KB；一致 |
| S8 确定性双实例 | 4 peer，latency 1、jitter 1、loss 2%、RTO 5、D=12，3000 tick | 指纹 `5089f9b19007b5e684a2544d0dbc6499` 三次进程相同；2,685 条投递逐字节一致；命令日志/校验点日志一致 |
| S9 D 扫描 | 4 peer，3000 tick，latency 0，D=1/2/4 | 均一致；墙钟 ~20 ms 无差；感知延迟 ≈ D + 1 tick（假设单向 1 tick）：D=2 → 2–3 tick = 200–300 ms@1× |
| S10 协议行为 | 重复 `client_seq`×3；非排序者 `SetSpeed` | 2 次重复被幂等丢弃（仅 1 条命令）；`RejectIntent{NotSequencer}` 1 次 |
| S11 RTO 扫描 | 4 peer，2000 tick，latency 2、jitter 1、**0% 丢包**，RTO=4/5/6/7 | 重传 2,436 / 763 / **0** / 0（发送帧 11,422 / 8,076 / 6,551 / 6,551）；RTO ≤ 最大 RTT（2×(2+1)=6）产生大量虚假重传 |

**解读**：
- 带宽与实体数无关：4 peer 密集（0.61 命令/tick）仅 **354.6 B/tick ≈ 3.5 KB/s@10 Hz**；峰值 1,449 B/tick。每命令 582 B 中 ack 与 WBN1 头是主要固定成本（生产用 QUIC/TCP 流式可靠通道可去掉逐帧 ack，帧数约减半）。
- 丢包代价：2% 丢包（S3）下重传 1,226 次 ≈ 丢包率 2.009%；重复丢弃 609 ≈ 重传的一半（另一半为原帧丢失、重传帧首次到达）；帧数/字节/时延均与无丢包同量级，**0 次重同步**（D 覆盖 2 次连续丢包）。
- 失步检出延迟由 `H` 决定（最坏 H−1 tick）；tamper 3003 → 3050 是 47 tick（下一个 50 倍数）。
- 重连/加入成本由快照大小主导：原型 3–5.5 KB 快照 5–7 tick 完成；生产 1024² 快照 8–13 MiB 需另算（§5 建议 4）。

## 4. 对 23 / 12 / 13 章的修订与发现

### 4.1 必须修订：23 §7.3 主机伪代码的广播时刻（差异 1）

蓝图 §7.3 伪代码在 `commit_tick == host.tick` 当刻才 `take_while` 成批并广播 `CommandBatch`。在真实延迟下对端收到批次时自己的 tick 已 ≥ `commit_tick + 延迟`，按 §2.2 职责 6「`commit_tick < current_tick` → 进入 Desynced」必失步；原型 t21 实测 `D=0` 联网带输入必被检测为失步。**建议改写为**：

```text
host tick h:
  intents = drain_intents() → 校验/去重 → 排序 (commit_tick=h+D, issuer_rank, client_seq, kind_tag)
  → 赋 seq → 立即广播 CommandBatch(commit_tick=h+D)   // 赋值 tick 广播
  → 本 tick 应用 pending[commit_tick == h] → step_world → 校验点广播 HashReport
```

并写明约束：**`D ≥ 单向延迟 + 抖动`**；`D=0` 仅 `is_solo()`/无输入；`net.command_delay_ticks` 默认 2 只覆盖 LAN（单向 ≤2 tick）。延迟 5 + 抖动 1 需 D≥6（原型取 7 通过，t04）。

### 4.2 必须补充：RTO 与 D 的耦合（可靠层/丢包）

原型逐帧 ack 可靠层实测（S11，0% 丢包，L=2/J=1）：RTO=4 → 2,436 次重传（≈30% 帧）；RTO=5 → 763；**RTO=6 → 0**（= 最大 RTT = 2×(L+J)）；RTO=7 → 0。即 **RTO 必须 > 最大 RTT**。进一步，丢包下重传帧的到达时间 = 发送 tick + k×RTO + 单向延迟，故 **`D ≥ k × RTO + (L + J)`**（容忍 k 次连续丢包）：2% 丢包、RTO=5、D=12（k=2）→ 10,000 tick 重同步 0 次（S3）。生产若用 QUIC/TCP 可靠流，RTO 由传输层承担，但 `D` 仍需覆盖 RTT + 重传尾延迟，建议 `D = max(2, ceil(rtt_ticks) + 重传余量)` 可配自适应，并在 `Welcome.command_delay` 下发（已有字段）。

### 4.3 epoch bump 语义细化（差异 2）

`invalidate(Resync/Reconnect)` 对**已同步端**：保留已收到的在途命令（`seq` 全局连续，按原 `commit_tick` 应用），仅切换 `epoch` 使旧 epoch 的迟到消息被丢弃；主机在 bump 后 3 个 tick 内以新 epoch 重发未应用 pending 批次（接收端 `seq ≤ drained_seq` 幂等）。若按 §2.5「在途命令清空」字面实现，必须做全端屏障（`effective_tick = host.tick + D` 生效）否则同步端与主机在 `[bump, bump+D]` 窗口分叉。原型 t13 验证：新 epoch 重发 + 缓冲重放后 seq 严格 `1..=N`、主机与失步端 `applied_seq` 一致。

### 4.4 校验频率与开销（对 12 §8 / 13 预算）

- 原型 1024 格 + 64 单位：`world_hash` 2.28 µs、`parts_hash` 2.26 µs；单位增至 2,161 时 `world_hash` 40.6 µs（线性随单位数）；`HashReport` 127 B（4 栏）。
- 结合 save-bench：1024²/20k 实体全图 `world_hash` 23.2 ms、`PartsHash` 23.6 ms。`H=50` 时全图哈希摊销 0.46 ms/tick，**远超** `BUD-CMD` 0.05 ms；`H=400` 摊销 0.058 ms/tick 仍紧张。建议：① 12/23 明确 `HASH`（50 tick）只做**增量/分块/分部件**哈希或按块 Merkle，全图 `world_hash` 仅在 400 tick/存档/失步取证时做；② 或把 `net.hash_every_ticks` 默认从 50 提到 200–400（失步检出延迟从 ≤5 s 变 ≤20–40 s@1×），折中：50 tick 报轻量 `PartsHash`（或分块根），400 tick 报全图 `world_hash`；③ 13/23 的 `HASH` 行补「全图哈希不得每 50 tick 在 1024² 上跑」的预算说明。

### 4.5 失步检测与重同步时长

- 检出延迟 ≤ `H` tick（最坏 H−1）；`H=50`@1× = 最多 5 s。
- Resync 时长（原型）：tamper→检出 47 tick；检出→快照开始 1 tick（ResyncRequest 到达）；快照 11 块/2 块每 tick → End 2 tick 后；Ack 再 2 tick；总 7 tick（含 1 tick 传播）。`Ack` 延迟含加载+重放。
- 生产换算：1024² 快照 8 MiB（上限）～13.13 MiB（save-bench 实测 1024²/20k）在 `snapshot_chunks_per_tick=2 × 48 KiB`、10 Hz 下 = 0.96 MiB/s → **8.3–13.7 s**，与 MP-T04「<10 s」及 `snapshot_timeout_s=120` 的余量冲突。建议：① `net.snapshot_chunks_per_tick` 默认 2 改为「按字节预算/帧」或快照 lane 不做 tick 限速（独立流控，避免队头阻塞即可）；② 重估 1024² 快照 ≤8 MiB 上限（save-bench GAP-P13 已证 RLE 单独不足）；③ 断线重连前可缓存最近存档（复用 `wb_save` 字节，I-NET-1）省编码时间。

### 4.6 缓冲重放与快照不变量（I-NET-1…7）

- 原型验证：`snap.tick` = 快照世界时钟（刻开始状态），已应用 `commit_tick < snap.tick`；重放丢弃 `commit_tick < snap.tick`、按 `seq` 连续重放 `commit_tick ≥ snap.tick`。t13（128 B/块、1 块/tick、传输 18+ tick、期间每 5 tick 命令流入）最终 `all_equal`、`seq` 连续、`peer.applied_seq == host.applied_seq`。
- I-NET-3/5/6：非法 `total_bytes`/`chunk_count` 拒绝（`SnapshotBegin` 校验）；坏哈希/重复块/越界块中止整次传输且不 swap 世界（t16）；`Ack` 前忽略该 peer 的 HashReport（`SessionState::Cutover`），`Ack` 后 `resume_tick = snap.tick`（t12/t25 单次失步无级联）。
- 缓冲上限（MP-T21）：t28 用小上限（2）验证超限 → 丢弃快照/缓冲、重发 `ResyncRequest`。50,000 条/120 s 真实触发 `[待验证]`。
- 建议 12 §10.3 / 23 §2.3 把「`commit_tick <= snap.tick` 不重放」改写为「`commit_tick < snap.tick` 不重放（`snap.tick` 为刻开始/快照世界时钟）」，或明确快照取「tick 末」时 `snap.tick = T+1`。

### 4.7 带宽与内存口径（供 13/23 引用）

- 4 peer、0.61 命令/tick：354.6 B/tick（6.29 帧/tick，含 ack）；0.1 命令/tick（S7 4 peer）：188.1 B/tick（3.30 帧/tick）；无输入：5.84 B/tick（0.08 帧/tick，仅 HashReport+ack）。
- 固定成本：WBN1 头 30 B/帧；Intent 65 B；IntentAck 55 B；CommandBatch = 110 B + 80 B/额外命令（1→4→16 cmd：110/226/690 B）；HashReport 127 B；Invalidate 47 B。
- 内存：4 peer 10k tick 稀疏（3,096 命令，H=50）：peer 91.7 KB、host 406.5 KB；密集（6,090 命令，2,161 单位）：peer 132.6 KB、host 788.1 KB（其中 `command_log` 6,090×~48 B ≈ 0.3 MB + 容量增长）。`hash_history`（BTreeMap，200 条）与 `sync_ring`（64 条）合计 <30 KB。生产需对 command_log 分段/落盘（NWRP）并截断 `hash_history`。

### 4.8 时间控制与排序

- 暂停/加速不改 `world_hash`（S6/t17：1× vs 10/20/5 倍速 + 50 帧暂停 → 哈希与命令日志逐字节相同）；`TimeCtrl` 广播同步到各端；非排序者 `SetPaused/SetSpeed` → `RejectIntent{NotSequencer}`（t18）。
- 排序全序 `(issuer_rank, client_seq, kind_tag)` 由 t26 验证：同 tick 4 条命令（peer1×2、peer2、peer3）→ 顺序 P1(cs1) → P1(cs2) → P2 → P3，`seq` 连续。
- 重复 `client_seq` 幂等：同 tick 内 3 份只产生 1 条 `Command`（t06）；旧 epoch 意图 `StaleEpoch`（t07）、旧 epoch 批次丢弃（t08）、seq 缺口/迟到命令进入 `Desynced` 并落 `.wbd`（t09/t21）。

## 5. 对蓝图的具体回写建议

1. **23 §7.3 伪代码 + §1.2/§2.2**：改为赋值 tick 广播；写明 `D ≥ 单向延迟 + 抖动`、`D=0` 仅单机；`command_delay` 建议由 `Welcome` 下发且按 RTT/重传自适应（`net.command_delay_ticks` 范围 0–10 注明仅 LAN）。
2. **23 §2.4/§2.5**：补充 epoch bump 的已同步端语义（保留在途命令或全端屏障）与主机新 epoch 重发 pending；`D` 与 RTO 的耦合（`RTO > 2×(L+J)`、`D ≥ k×RTO + L + J`）。
3. **12 §8 / 23 §2.3 / 13**：`HASH`（50 tick）改为轻量/增量/分块或 `PartsHash`，全图 `world_hash` 降频（400 tick/存档/取证）；`PartsHash` 保留 10 栏（原型 4 栏可定位）。
4. **23 §2.4 表① / 12 §13.3**：`snapshot_chunks_per_tick=2` 与 1024² 快照 8–13 MiB 不相容（8–14 s）；改为字节预算或独立流控；重估 8 MiB 上限；可复用最近 `wb_save` 字节省编码。
5. **23 §2.4 I-NET-7 / 12 §10.3**：重放丢弃条件写为 `commit_tick < snap.tick`（明确 `snap.tick` 为刻开始世界时钟）。
6. **23 §8.2 测试**：本原型 42 项覆盖 MP-T01/02/03/04/05/06/07/08/09/13(部分)/18/19/20/21/22/23/24 的可运行子集；MP-T10（慢端流控）、MP-T11/T12/T14/T15/T16/T17 未覆盖，待生产 `wb_net` 补。
7. **13/23 带宽与内存**：可引用 §4.7 的原型数字（标注 `[原型实测·开发机]` `[原型未迁移]`，实体数/快照尺寸远小于生产）。

## 6. 未覆盖 / `[待验证]`

- 生产规模（1024²/2048²、2,000+ 具名实体、10 万物品）：快照编码耗时/大小、缓冲重放成本、重连总时长（MP-T04 <10 s）；原型快照仅 2.2–5.5 KB。
- 真实传输（QUIC/TCP/中继）的 RTT 分布与重传尾延迟 → `D` 自适应；原型为逐帧 ack 模拟（ack 占近半帧数，数字偏保守）。
- `content_hash`/`rule_hash` 握手、`Reject{ContentMismatch}`、`max_cmds_per_sec` 限速、`max_cmd_bytes`/`max_net_msg_bytes` 上限、Mod/Narrative 出箱丢弃、主机迁移（`Handover` 选举 + `seq` 续接）、`pause_on_desync` 全房取证、`snapshot_buffer_max=50,000`/`snapshot_timeout_s=120` 真实触发、`snapshot_max_bytes=512 MiB` 路径。
- 真实多线程/模拟线程与 `wb_net` 线程归属（C-06）、`encode_snapshot` 5 ms 阈值、`wb_headless replay --compare` 对 `.wbd` 的离线复现。
- 空闲机复测（本轮有并发子进程负载；微基准与墙钟在 3 次间波动约 10–25%）。
