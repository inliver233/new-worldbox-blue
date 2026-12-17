# net-loopback-bench — 《新世界盒》联机锁步 / 失步 / 重连原型

独立 Cargo 项目（**纯 std，零外部依赖**，`#![forbid(unsafe_code)]`），用最小但真实的代码验证蓝图 23 章（R1 `23-多人联机与Mod架构.md` P2：主机排序确定性合作锁步、`commit_tick = host_tick + D`、`CommandBatch`、`invalidate{Resync,Handover}`、周期 `world_hash` + `PartsHash` + `SyncRing`、`.wbd` 证据包、快照 cut-over 重连、`epoch` 门控、时间控制同步）与 12 章（`world_hash` / `PartsHash` / 回放哈希口径 / `.wbd`）的可实现性与实测开销。**不是生产 `wb_net`，不是游戏。**

- 结果与结论：`synthesis/blueprint/prototype-results-net.md`（`prototype-results.md` 末尾有链接小节）
- 摘要：`synthesis/blueprint/prototype-results-SUMMARY.md`；发现与建议：`synthesis/blueprint/INBOX.md` 末尾
- 原始输出：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`；中位汇总 `results/summary.txt`；单测 `results/tests.txt`；`.wbd` 证据包样例 `results/wbd/desync-*.json`
- 标记约定：`[原型实测·开发机]`、`[原型未迁移]`

## 环境与构建

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1` / `x86_64-pc-windows-msvc`
- 测试机：12th Gen Intel Core i7-12700H（14 核 / 20 逻辑线程）、Windows 11 Home China 10.0.26100、15.8 GiB RAM
- 依赖：**无**（不连 crates.io）。哈希为自写 128-bit 混合（**仅供原型**），RNG 为 splitmix64 派生，线协议手写二进制。
- 构建配置：`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1`；独立 target（不写 C 盘）：

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-net'
cd prototype/net-loopback-bench
cargo test --release        # 42 项测试（12 单测 + 14 + 16 集成）
cargo run --release         # 全量基准 + 场景（约 1.6 s，stdout）；或直接运行 target-net/release/net-loopback-bench.exe
cargo run --release > results/runN.txt
python tools/summarize.py   # 3 次运行取中位 → results/summary.txt
```

## 模块

| 文件 | 内容 | 正确性校验 |
|---|---|---|
| `src/world.rs` | 最小确定性世界：32×32 环形网格（1024 格 terrain `u8`）+ 初始 64 单位（id/位置/pop/energy，整数）；`step(tick, &[Command])`（Phase::Command 应用命令 → 地形 fire/lava 演化 + 每 8 tick 回草 → 单位 PRNG 移动/进食/繁殖/饿死 → `tick += 1`）；`world_hash()`（全图，自写 128-bit 混合）；`parts_hash()`（4 栏：`roster/terrain/rng/clock`，12 §8 的 10 栏原型子集）；`Command`/`Issuer`/`CommandKind`/`PlayerOp`/`IntentEnvelope`；简化快照 blob `encode_snapshot`/`decode_snapshot`（`WBSV` 子集 + 校验和） | 单测：同种子双实例、哈希/分部件敏感度、快照往返+篡改、命令应用、排序键全序 |
| `src/wire.rs` | `WBN1` 手写线格式：`WBN1(4) \| ver:u16 \| kind:u16 \| flags:u16 \| epoch:u64 \| len:u32 \| payload \| sum:u64`（头 22 B + 尾 8 B = 30 B 固定开销）；16 种消息（`Intent/IntentAck/RejectIntent/CommandBatch/HashReport/HashMismatch/ResyncRequest/SnapshotBegin/Chunk/End/Ack/TimeCtrl/Invalidate/Hello/Welcome/Bye`）；小端 + 显式 tag + 长度前缀 + 8 B 校验截断（原型，非 BLAKE3） | 单测：全部消息往返、篡改/截断/坏版本/未知 kind 拒绝、帧头布局 |
| `src/net.rs` | 确定性离散事件 loopback 网络（**不 sleep**）：链路 `(from,to)` 延迟/抖动/丢包由 `mix64(seed ^ from ^ to ^ counter)` 派生；传输层可靠通道（逐帧 `msg_id` + `TransportAck` + RTO 重传 + 去重）；`set_peer_online` 断线（丢弃在途/未确认/去重表）；帧/字节/丢弃/重传/重复/快照统计 | 单测：零丢包恰一次有序、40% 丢包重传+去重、抖动确定有界、离线丢弃与恢复 |
| `src/wbd.rs` | `SyncRingEntry`（64 tick 环：tick、`cmd_seqs`、`fact_digest`）、`DesyncEvent`、`.wbd` 风格 JSON 摘要生成（meta 字段、`diff_parts`、`sync_ring`、`commands_tail`、`hash_reports`、`perf`） | 由集成测试 t10/t11/t30 检查字段 |
| `src/peer.rs` | 对端会话状态机：`Connecting/Synced/Desynced/AwaitingSnapshot/Disconnected`；epoch 门控、乱序重排（按 `prev_seq` 链）、`commit_tick` 应用、seq 连续性/迟到命令检测、周期 `HashReport` 双向比对、失步→落 `.wbd`→`ResyncRequest`、快照分块校验/重组/加载/缓冲重放、`Ack`、`catch_up_to` 追帧、`TimeCtrl`、`IntentAck`/`RejectIntent` 记录 | 集成测试 t07–t16、t28 |
| `src/host.rs` | 排序者：意图校验（epoch/未知 peer/去重/时间控制权限）→ 按 `(commit_tick, issuer_rank, client_seq, kind_tag)` 排序 → 赋 `seq` 与 `commit_tick = host.tick + D` → 广播 `CommandBatch` → 本 tick 应用 → 步进 → 周期 `HashReport` 广播与客户端报告比对（含早到报告暂存）；`ResyncRequest`/`Hello` → `begin_cutover`（`epoch+1`、`Invalidate`、快照分块 ≤2/tick、`SnapshotEnd`、`Ack` 恢复）；`reissue_pending`（bump 后以新 epoch 重发未应用批次 3 tick） | 集成测试 t01–t14、t25、t26 |
| `src/sim.rs` | 确定性离散事件驱动 `Sim`：脚本化意图（按 tick）、注入（篡改/断线/重连/中途加入）、帧驱动时间控制（暂停/加速调度）、指纹与 `SimReport` 统计 | 集成测试 t15–t29 |
| `src/bench.rs` / `src/main.rs` | 微基准 + S1–S11 场景 + `.wbd` 落盘 | `results/run1..3.txt` |

## 协议与语义（原型口径）

### 1. 锁步时序（与 23 §7.3 伪代码的关键差异）

```
client tick t:  IntentEnvelope{client, client_seq, sent_tick, epoch, op} ──▶ host（可靠）
host  tick h:   校验/去重/排序 → seq=next_seq++，commit_tick = h + D
                立即广播 CommandBatch{head{epoch, seq, prev_seq, commit_tick}, cmds} 到所有 peer（含发送者）
                本 tick 应用 pending[commit_tick == h] → step_world → (h+1) % H == 0 时广播 HashReport
peer  tick t:   仅在 epoch 匹配且 Synced 时接受；按 prev_seq 链并入 pending_cmds；tick==commit_tick 时按 seq 应用
```

- **差异 1（广播时刻）**：23 §7.3 伪代码把 `batch = pending.take_while(commit_tick == host.tick)` 在 `commit_tick` 当刻才广播；任何非零回程延迟都会让命令迟到（`commit_tick < peer.tick`）。原型按 §1.2/§2.2 的"赋 `seq`/`commit_tick` → 广播"语义，在**赋值 tick** 广播、在 `commit_tick` 应用。由此得到硬约束：**`D ≥ 单向回程延迟 + 抖动`**（延迟 5 + 抖动 1 → D≥6，取 7 通过，t04）；`D = 0` 仅单机可用，联网带输入必被检测为失步（t21）。
- **差异 2（epoch bump 时已同步端的在途命令）**：`Invalidate{new_epoch}` 到达已同步端时，**已收到的在途命令保留**（`seq` 全局连续，按原 `commit_tick` 应用），旧 epoch 的迟到消息仍被 epoch 门控丢弃；主机在 bump 后 3 个 tick 内以新 epoch 重发尚未应用的 pending 批次（接收端按 `seq ≤ drained_seq` 幂等去重）。若按蓝图字面"在途命令清空"，则必须做全端屏障（例如 `effective_tick = host.tick + D`）否则同步端会与主机分叉。
- **排序全序**：同一 `commit_tick` 内 `(issuer_rank, client_seq, kind_tag)`；`issuer_rank`：Host=0、Player(p)=1+p（按加入序）。到达时间/墙钟/随机不进排序（t26）。
- **去重**：`(client, client_seq)` 幂等——同一 tick 内重复与跨 tick 重复都只产生一条 `Command`，重复者收到重发 `IntentAck`（t06）；旧 epoch 意图 → `RejectIntent{StaleEpoch}`（t07）；非排序者 `SetPaused/SetSpeed` → `RejectIntent{NotSequencer}`（t18）。
- **时间控制**：`Pause/Resume/Speed` 不改变规则与哈希（t17/S6：1× 全程 vs 10/20/5 倍速 + 50 帧暂停，最终哈希与命令日志逐字节一致）；`TimeCtrl{paused, speed, host_tick}` 广播到各端。

### 2. 可靠传输与延迟/丢包预算（实测发现）

原型可靠层是逐帧 ack：数据帧带 `msg_id`，接收端去重并回 `TransportAck`，发送端每 `retransmit_ticks`（RTO）重传未确认帧。由此：

- **RTO 必须 > 最大 RTT = 2 ×（延迟 + 抖动）**。S11（延迟 2、抖动 1、0% 丢包）：RTO=4 → 2436 次重传 / 11422 帧（≈30% 虚假重传）；RTO=5 → 763 / 8076；RTO=6 → **0** / 6551；RTO=7 → 0 / 6551。
- **D 必须覆盖最坏重传尾延迟**：容忍 k 次连续丢包需 `D ≥ k × RTO + 单向延迟 + 抖动`。S3（延迟 1、抖动 1、丢包 2%、RTO=5、D=12 → 覆盖 2 次连续丢包）：10,000 tick 重传 1226（= 丢包率 2.009%）、重复丢弃 609、**重同步 0 次**、哈希一致。
- 若生产改用 QUIC/TCP 等可靠有序流（23 §2.7 的 Control lane），逐帧 ack 开销消失（原型 ack 帧占近半帧数），RTO 由传输层处理，但 `D` 仍应覆盖 RTT + 重传尾延迟并可按 RTT 估计自适应，而不是固定 2。

### 3. 校验、`PartsHash`、`SyncRing`、`.wbd`

- 每 `H` tick（默认 50）各端计算 `world_hash` + `PartsHash`（4 栏）；客户端 `HashReport` 上报主机，主机广播自己的 `HashReport`；**双向比对**：主机侧在收到客户端报告时比（早到报告暂存，待主机哈希算出后补比），客户端侧在算出哈希或收到主机报告时比。`HashReport` 帧 127 B（含 4×16 B PartsHash；生产 10 栏约 +96 B）。
- 失步检出在**下一个校验点**：tamper tick 3003 → 检出 tick 3050（延迟 47 tick；最坏 H−1 tick，H=50 时 ≤5 s@1×）。
- `PartsHash` 定位到栏：篡改格子 → `["terrain"]`（t10/S4）；篡改单位能量 → `["roster"]`（t11）。原型 4 栏为 `roster/terrain/rng/clock`（生产 10 栏见 12 §8）。
- `SyncRing` 每端保留最近 64 tick：`{tick, cmd_seqs, fact_digest}`（`fact_digest` 原型由本 tick 命令 seq 与 tick 派生，生产为 `(kind,id)` 事实摘要）。
- `.wbd` 证据包（原型 JSON 摘要，落盘 `results/wbd/desync-<world_id>-<tick>-{host,peer2}.json`，13.3 KB）：`proto/world_id/seed/tick/peer/detected_by/reason/expected_hash/got_hash/diff_parts/sync_ring[64]/commands_tail[≤64]/hash_reports[≤16]/perf{world_hash_us,parts_hash_us}`。生产为 zip（`meta.json`/`a.state`/`b.state`/`sync_ring.jsonl`/`commands.bin`/`hash_reports.jsonl`/`perf.json`，12 §10.3）。
- 失步后：失步端进入 `Desynced`（冻结应用、清 pending/reorder、落 `.wbd`、发 `ResyncRequest{last_good_tick}`）→ 主机 `begin_cutover`：`epoch += 1`、广播 `Invalidate{new_epoch, reason=Resync}`、`SnapshotBegin{tid, tick, seq, total_bytes, hash, chunk_count, chunk_bytes}` → `SnapshotChunk` ≤2/tick（`Lane::Snapshot`）→ `SnapshotEnd{tid, hash}`；期间实时命令进缓冲（`AwaitingSnapshot`），上限 `snapshot_buffer_max`（原型默认 50,000，t28 用小上限 2 验证超限中止并重请求）；失步端校验块数/总长/哈希 → `decode_snapshot`（临时世界，失败不 swap）→ `Ack{tid, tick, seq}` → 重放缓冲：丢弃 `commit_tick < snap.tick`、要求 `seq` 连续（`prev_seq == drained_seq`）→ `catch_up_to(host.tick)` → 下一次校验点哈希一致。`Ack` 后主机才恢复对该 peer 的 `HashReport` 比对（`resume_tick = snap.tick`，I-NET-6）。

### 4. 快照 blob 与 `seq`/`tick` 约定

- 快照 = `WBSV` 子集：`magic(4) | ver:u16 | epoch:u64 | tick:u64 | seq:u64 | world_id/seed/rng/next_id | n_cells+cells | n_units+units | checksum(16)`；2258 B（64 单位）~ 5552 B（2,000+ 单位），编码 ≈2.6 µs、解码 ≈3.1 µs。
- **`snap.tick` = 快照世界时钟（刻开始状态）**：已应用 `commit_tick < snap.tick` 的命令；`snap.seq` = 已应用的最后一个批次 seq。重放规则：丢弃 `commit_tick < snap.tick`，按 `seq` 连续重放 `commit_tick ≥ snap.tick` 的批次。主机在 `ResyncRequest`/`Hello` 被处理的 tick `T`（`host.tick == T`）拍快照，并在随后 `host.tick(T)` 重发 `pending`（含 `commit_tick == T` 的批次），因此快照与重放无缝衔接（t13：128 B/块、1 块/tick、传输期间每 5 tick 持续命令流入，最终 `all_equal`、主机命令日志 seq 严格 `1..=N`、`peer.applied_seq == host.applied_seq`）。
- **简化**：Resync/重连时主机**保留**未应用 pending 并在新 epoch 重发；若未来改为"清空 pending"，需同步回退 `next_seq = applied_seq + 1`（各端一致）。

## 与蓝图的差异 / `[原型未迁移]` 清单

| 项 | 原型 | 生产（蓝图） |
|---|---|---|
| 哈希 | 自写 128-bit 混合（非密码学），4 栏 PartsHash | `wb_save::world_hash`（BLAKE3）+ 10 栏 `PartsHash`（12 §8） |
| 世界规模 | 32×32 = 1024 格 + 64–2,161 单位 | 1024²/2048²、数万实体、完整 8 阶段 `step_world` |
| 快照 | `WBSV` 子集（2.2–5.5 KB），未压缩 | 完整 `wb_save` 字节（段 0–22，1024² 约 13 MiB 实测，见 save-bench） |
| 传输 | 进程内离散事件 + 逐帧 ack 可靠层；延迟/抖动/丢包确定性派生 | QUIC/TCP 中继等（O-23-01）；`Transport` trait + `Lane::{Control,Snapshot,State}` |
| 广播时刻 | 赋值 tick 广播（见差异 1） | 建议同步修订 23 §7.3 伪代码 |
| 失步恢复 | 仅 Resync/Reconnect（`Invalidate` 已带 `Handover` 枚举值但未做选举测试） | + 主机迁移、`pause_on_desync`、`wb_headless replay --compare` 离线复现 |
| 会话治理 | 无 `content_hash`/`rule_hash` 握手、无限速（`max_cmds_per_sec`）、无 payload 上限、无 Mod/Narrative 出箱 | 23 §2.2/§2.6/§6 全部 |
| 命令日志 | 内存 `Vec<Command>`（host）+ 64 条尾部（peer） | NWRP v1 落盘 + 段 5 `clock_rng_root` |
| 单位/地形规则 | 极简（fire→soil、lava→fire、soil→grass、单位随机走/吃/繁殖/饿死） | 03/06/20 章规则 |

## 测试清单（42 项 = 12 单测 + 14 + 16 集成）

单测（`src/world.rs` 5、`src/wire.rs` 3、`src/net.rs` 4）：`world_step_same_seed_identical`、`world_hash_and_parts_sensitive_to_state`、`snapshot_roundtrip_and_tamper`、`commands_are_applied_in_order`、`order_key_is_total_and_deterministic`、`wire_roundtrip_all_messages`、`wire_rejects_corruption_and_bad_frames`、`wire_header_layout_is_stable`、`net_zero_loss_delivers_exactly_once_in_order`、`net_loss_triggers_retransmit_and_dedup`、`net_jitter_is_deterministic_and_bounded`、`net_offline_peer_drops_and_recovers`。

集成（`tests/selftest.rs`、`tests/selftest2.rs`，对应 23 §8.2 用例）：

| 测试 | 场景 | 对应 MP-T |
|---|---|---|
| t01 | 2 peer 无输入 1000 tick 哈希一致 | MP-T01 |
| t02 | 4 peer 有输入 3000 tick 哈希一致 | MP-T01 |
| t03 | 延迟 2 + 抖动 1（D=4）一致 | MP-T02 |
| t04 | 延迟 5 + 抖动 1（D=7）一致 | MP-T02 |
| t05 | 2% 丢包 + 重传（RTO 5、D=12）一致，重传>0 | MP-T02 |
| t06 | 重复 `client_seq` 幂等（只 1 条命令） | MP-T09 |
| t07 | 旧 epoch 意图被拒 `StaleEpoch` | MP-T07 |
| t08 | 旧 epoch `CommandBatch` 被门控丢弃 | MP-T07 |
| t09 | seq 缺口 → `Desynced` + `.wbd` + `ResyncRequest` | MP-T20 |
| t10 | 篡改格 → 下一校验点检出，`diff_parts=[terrain]`，Resync 后一致 | MP-T06 |
| t11 | 篡改单位能量 → `diff_parts=[roster]`，Resync 后一致 | MP-T06 |
| t12 | Resync 恢复；其他端 0 mismatch；ack 延迟 ≤15 tick；epoch=1 | MP-T06/T18 |
| t13 | 慢速快照传输期间命令持续流入 → 缓冲重放不重不漏（seq 连续） | MP-T05 |
| t14 | 断线 200 tick 后重连 → 快照 cut-over，哈希一致 | MP-T03 |
| t15 | 中途加入（tick 800）→ 快照 cut-over，Ack 后参与校验 | MP-T04 |
| t16 | 快照坏哈希/重复块被拒，不 swap 世界 | MP-T22 |
| t17 | 暂停/加速不变性 + `TimeCtrl` 同步 | MP-T23 |
| t18 | 非排序者时间控制被拒 `NotSequencer` | MP-T08 |
| t19 | 单 peer solo D=0 与直接 `step_world` 等价（commit_tick == 当前 tick） | MP-T24 |
| t20 | 2 peer D=0 无输入一致（边界） | — |
| t21 | 2 peer D=0 有输入 → 必检测失步（不静默跳过） | MP-T20 |
| t22 | 空命令：无 `CommandBatch`，HashReport 计数精确（6×3） | — |
| t23 | 双实例（丢包+抖动）指纹/投递日志/命令日志/校验点日志逐字节一致 | MP-T01 确定性 |
| t24 | 模拟器快照字节往返 = 主机世界 | — |
| t25 | 单次失步无级联（host mismatch=1、resync=1） | MP-T06 |
| t26 | 同 tick 多客户端排序全序 `(issuer_rank, client_seq, kind_tag)` | MP-T19 |
| t27 | 统计/内存合理性（wire_errors=0、bytes/tick<2000、seq 连续） | — |
| t28 | 快照缓冲超限（上限 2）→ 中止并重请求 | MP-T21 |
| t29 | solo D=0 无输入 == 4 peer D=2 无输入（同一 `step_world`） | MP-T24 |
| t30 | host 与 peer 两端都落 `.wbd` 且字段齐全 | MP-T06 |

## 实测结果（`[原型实测·开发机]` `[原型未迁移]`；3 次运行中位，i7-12700H/Win11，release lto=thin）

微基准（世界 1024 格 + 64 单位，20,000 次迭代 × 5 轮中位）：

| 项 | 数值 |
|---|---|
| `world_hash` | **2.28 µs**（2.06–2.35） |
| `parts_hash`（4 栏） | **2.26 µs**（2.09–2.35） |
| `world_hash` @ 2,161 单位（S2 末） | **40.6 µs**（随单位数线性） |
| `CommandBatch` 1 cmd（110 B）encode / decode | 0.148 µs / 0.159 µs |
| `CommandBatch` 4 cmd（226 B）encode / decode | 0.319 µs / 0.351 µs |
| `CommandBatch` 16 cmd（690 B）encode / decode | 0.948 µs / 1.108 µs |
| 帧尺寸：Intent / IntentAck / HashReport（含 4 栏 parts）/ 无 parts / SnapshotChunk(512 B) / Invalidate | 65 / 55 / 127 / 63 / 554 / 47 B；WBN1 固定开销 30 B |
| 快照（2,258 B，64 单位）encode / decode | 2.84 µs / 3.94 µs |

场景（3 次中位）：

| 场景 | 配置 | 结果 |
|---|---|---|
| S1 无输入基线 | 2 peer，latency 0，1000 tick | 2.7 ms；0.08 帧/tick、5.84 B/tick（仅 HashReport+ack）；一致 |
| S2 密集 4 peer × 10,000 tick | 脚本每 5 tick/客户端（6,090 命令），latency 0，D=2，H=50 | **328.0 ms**；**6.29 帧/tick、354.6 B/tick**（数据 3.15 帧 / 326.2 B/tick）；峰值 22 帧 / 1,449 B；10.33 帧/命令、582 B/命令；末 2,161 单位；host 内存 788 KB、peer 133 KB；一致 |
| S3 丢包 4 peer × 10,000 tick | latency 1、jitter 1、loss 2%、RTO 5、D=12 | **333.6 ms**；5.98 帧/tick、343.5 B/tick；重传 1,226（2.009%）、丢弃 1,226、重复 609；**重同步 0**；一致 |
| S4 失步注入→Resync | 4 peer，5000 tick，latency 1，tamper(peer2,Cell)@3003 | 40.2 ms；**检出 tick 3050**（延迟 47 tick）；`diff_parts=["terrain"]`；快照 tick 3051、5,552 B、11 块（512 B/块、2 块/tick）、**ack 延迟 7 tick**；epoch=1；peer1/3 0 mismatch；一致；`.wbd` 13.3 KB×2 |
| S5 中途加入 + 断线重连 | 3 peer 起步，Join(3)@1200、Disconnect(2)@2000、Reconnect(2)@2300，5000 tick | 36.2 ms；快照 2 次共 7,468 B / 16 帧；peer3@1201：3,194 B/7 块/ack 5 tick；peer2@2301：4,274 B/9 块/ack 6 tick；peer1 0 mismatch；一致 |
| S6 时间控制不变性 | 4 peer，2000 tick；A=1×，B=10/20/5 倍速 + 50 帧暂停 | 最终哈希相同、命令日志逐字节相同、一致 |
| S7 规模扫描（10,000 tick，每 10 tick/客户端） | 2 / 3 / 4 peer | **52.9 / 110.6 / 189.7 ms**；0.70 / 1.80 / 3.30 帧/tick；36.4 / 99.1 / 188.1 B/tick；peer 内存 60.8 / 71.0 / 91.7 KB；host 181 / 338 / 407 KB；一致 |
| S8 确定性双实例 | 4 peer，latency 1、jitter 1、loss 2%、RTO 5、D=12，3000 tick | 指纹 `5089f9b19007b5e684a2544d0dbc6499` 三次相同；2,685 条投递逐字节一致；命令日志/校验点日志一致 |
| S9 D 扫描（latency 0，3000 tick） | D=1 / 2 / 4 | 均一致；墙钟 ~20 ms 无差；感知延迟 ≈ D + 1 tick（假设单向 1 tick；D=2 → 2–3 tick = 200–300 ms@1×） |
| S10 协议行为 | 重复意图 / 非排序者时间控制 | 重复 2 次仅 1 条命令；`NotSequencer` 1 次 |
| S11 RTO 扫描（latency 2、jitter 1、0% 丢包，2000 tick） | RTO=4 / 5 / 6 / 7 | 重传 2,436 / 763 / **0** / 0（帧数 11,422 / 8,076 / 6,551 / 6,551） |

## 发现与建议（摘要；完整版见 `prototype-results-net.md` 与 `INBOX.md`）

1. **修订 23 §7.3 主机伪代码**：`CommandBatch` 必须在**赋值 tick** 广播（`commit_tick = host.tick + D`），各端在 `commit_tick` 应用；并写明 `D ≥ 单向延迟 + 抖动`、`D=0` 仅单机/无输入；`net.command_delay_ticks` 范围 0–10 的上界 10 只覆盖 LAN（单向 ≤5）；公网/丢包需按 RTT 与重传尾延迟自适应。
2. **可靠层 RTO 与 D 的耦合**：RTO 必须 > 最大 RTT（2×(L+J)）；否则 0% 丢包也会虚假重传（RTO=4、L=2/J=1 时 30% 重传）。D 需覆盖 k 次连续丢包的尾延迟（2% 丢包、RTO=5 → D=12 覆盖 2 次，0 重同步）。
3. **校验频率与开销**：原型 1024 格 world_hash 2.28 µs（H=50 摊销 0.046 µs/tick）；但单位数到 2,161 时 40.6 µs；结合 save-bench（1024² 全图 23.2 ms），H=50 全图哈希在 1024² 上不可行（50 tick 摊销 0.46 ms/tick）→ 保留 `PartsHash` 分栏定位 + 低频全图/按块 Merkle/分帧，并明确 `HASH`（50 tick）与"每 400 tick 全图"两档口径。
4. **失步检测延迟 ≤ H tick**（H=50 时最多 5 s@1×）；Resync 时长由快照大小/块速决定（原型 5.5 KB → ack 7 tick）；生产 1024² 快照 8–13 MiB 在 2×48 KiB/tick（≈0.96 MiB/s@10 Hz）下需 8–14 s，与 MP-T04 <10 s 冲突 → 提高 `snapshot_chunks_per_tick` 或快照 lane 用流控而非固定块速，并重估 8 MiB 上限。
5. **epoch bump 语义**：已同步端应保留已收到的在途命令（或做全端 `effective_tick` 屏障）；主机以新 epoch 重发未应用 pending 批次并靠 `seq` 幂等去重。
6. **带宽结论成立**：4 peer 密集 6,090 命令/10k tick 仅 354.6 B/tick（≈3.5 KB/s @10 Hz）；与实体数无关；ack 帧占近半帧数（生产用流式可靠传输可省）。

## `[待验证]`

- 生产规模（1024²/2048²、2,000+ 具名实体、10 万物品）快照编码耗时/大小、缓冲重放成本、重连总时长（MP-T04 <10 s）。
- 真实传输（QUIC/TCP/中继）RTT 分布与重传尾延迟 → `D` 自适应策略；原型为逐帧 ack 模拟。
- `net.max_cmds_per_sec` 限速、`max_cmd_bytes`/`max_net_msg_bytes` 上限、`content_hash`/`rule_hash` 握手与 `Reject{ContentMismatch}`、Mod/Narrative 出箱丢弃、主机迁移（`Handover` 选举与 `seq` 续接）、`pause_on_desync` 全房取证。
- 50,000 条 `snapshot_buffer_max` 与 120 s 超时在真实快照时长下的触发；`snapshot_max_bytes` 512 MiB 上限路径。
- 多线程/真实 I/O 下模拟线程与 `wb_net` 线程归属（C-06）与 `encode_snapshot` 5 ms 阈值。
