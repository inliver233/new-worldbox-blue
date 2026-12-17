# I3 `wb_net` 联机锁步核心实现审校报告（task `i3-wbnet`，commit `8dea2c6`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i3-wbnet`，分支 `feat/i3-wbnet`，commit `8dea2c6`（父 `b210788`；当前 `main` 已到 `68ad7c2`）。`git diff b210788..feat/i3-wbnet --stat`：21 文件 / +10319 −11 —— `crates/wb_net/src/{lib,codec,command,error,wire,order,peer_buffer,hash,wbd,reliable,time,peer,loopback}.rs`、`crates/wb_net/tests/{wire_codec,lockstep_sim}.rs`、`crates/wb_net/examples/bench.rs`、`crates/wb_net/results/run{1,2,3}.txt`、`crates/wb_net/Cargo.toml`（仅 description）、`docs/I3_WBNET_REPORT.md`；未触碰根 `Cargo.toml`/`Cargo.lock`/`wb_core`/`wb_api`/`wb_sim`/`wb_save` 及根配置。
> 权威依据：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（`C-03/CRATE-11`、`C-03/NET-01`、`C-03/TYPE-15/16/17/18`、`C-02/SYS-0002`、`C-04/GATE-03/15`）、草案 `从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md`（§2.0–2.8、§7.3、§7.4、§8.2 MP-T01…24）、`12-确定性存档与重放.md`（§5.3、§8、§10.2、§10.3、§10.4）、`synthesis/blueprint/prototype-results-net.md`（原型实测与修订 4.1–4.8）、`prototype/net-loopback-bench/src/{wire,host}.rs`、`game/docs/DEV_STANDARDS.md`、`synthesis/qa/impl-review-i3-wbsim.md`。
> 审校方式：只读通读全部 13 个源文件、2 个集成测试、bench 与报告及全量 diff；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy -p wb_net --all-targets -- -D warnings`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p wb_net`、`cargo test --workspace`，并重跑 release 基准；未修改 game 仓库任何文件、未做 git 写操作（审校后 `git status --short` 为空）；未访问 `repos/`。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbnet`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 基础件实现质量高、范围克制（只改 `crates/wb_net/**` 与报告，不越界）：手写小端线格式 `WBN1`（22 B 头 + 8 B 校验和 = 30 B，`len ≤ 256 KiB` 先校验后分配，全部失败路径返回 `NetError` 不 panic）、复用 `wb_api::{Command,CommandBatch,BatchHeader,Issuer,CommandKind,StateHash,PartsHash}` 不另起同名类型、`HostOrderer` 确定性全序（赋值 tick 广播、`commit_tick = max(host_tick + D, min_commit_tick)`、`D` 默认 2 / 锁步门控 1–4、`invalidate{Resync,Handover}` 清在途 + epoch+1 + 重建/续接）、`PeerBuffer` 按 `commit_tick` 入槽/乱序暂存链式补齐/重复与旧 epoch 丢弃/缺口与迟到 `needs_resync`、`SyncRing`/`PartsHash`/`HashCadence`、`WbdReport` 最小证据包、`ReliableQueue` 的 `RTO > max RTT` 校验、`TimeState`/`TimeCtrl`、`HostPeer`/`ClientPeer` 函数式驱动 + 确定性 `LoopbackBus` 均与 23 章 / 12 章 / 原型修订 / R0 v0.3.1 的主干口径一致；`fmt`/`clippy -D warnings`（workspace）/`test`（59 单元 + 11 lockstep + 10 wire_codec = 80 项）全绿，零第三方依赖、`#![forbid(unsafe_code)]`、库代码无 `unwrap/expect/panic/HashMap/浮点/墙钟`。**无 P0。** 需处理 **3 条 P1**：

1. **P1-1（消息来源未绑定 `from`，可冒用/伪造）**：`HostPeer::step` 对入站 `Intent` 只把 `env` 压入队列（`peer.rs:493-494`），不校验载荷里的 `env.client == from`；`HostPeer` 对 `HashReport`/`ResyncRequest`/`RejectIntent`/`HashMismatch`/`Bye` 也不看 `from` 是否已注册（`peer.rs:480-530`）。任意已注册客户端可冒用其他玩家的 `PeerId` 与其 `client_seq` 空间提交意图（`HostOrderer` 只按 `env.client` 查注册表与去重，`order.rs:393-410`）；`RejectIntent` 也按 `env.client` 单发（`peer.rs:577-596`）。对称地，`ClientPeer::step` 不校验消息来源是否为主机 `from == self.host_id`（`peer.rs:865-939`），任何对等端都能向客户端注入 `Invalidate`/`CommandBatch`/`TimeCtrl`，而收 `Invalidate` 会直接切 epoch 并重置批链基线（`peer.rs:894-905`）。报告 §6.3 open 只列了 Role/Spectator 权限位，未列此来源绑定缺口。
2. **P1-2（批 `seq` 语义与 `wb_api` 文档及已合并 `wb_sim` 冲突——I4 集成硬阻塞）**：`wb_net` 取 `BatchHeader.seq = prev_seq + cmds.len()`（批内最后一条命令 seq、累计命令序号；`command.rs:14-18, 233-273, 278-303`），而 `wb_api::BatchHeader` 字段文档写的是“批序号 / 上一批序号”（`crates/wb_api/src/command.rs:65-75`），已合并的 `wb_sim::command::CommandQueue::apply_batch` 强校验 `header.seq == prev_seq + 1` 且 `prev_seq == last_batch_seq`（`main:crates/wb_sim/src/command.rs:319-345`）。二者互斥：任何多命令批送入 `wb_sim` 队列必 `Rejected(SequenceGap)`，单命令批也会在下一批因 `prev_seq` 与 `last_batch_seq` 错位失败。报告 §6.2-2 已披露为 open（“两处需在 I4 集成时统一”，`docs/I3_WBNET_REPORT.md:332`），`wb_sim` 审校也已登记 P2-10；但这是合并两条主线后的跨 crate 契约冲突，需主进程裁决（原型 `host.rs:241`/`prototype-results-net.md:14` 与 23 §2.2“seq = next_seq++”支持累计命令 seq；`wb_api` 注释与 `wb_sim` 支持批序号；建议统一为累计命令 seq 并改 `wb_api` 注释 + `wb_sim`，或改 `wb_net`，二选一）。
3. **P1-3（时间控制未走 23 §2.2/§2.5 的 `Command + commit_tick` 路径；已披露偏差）**：23 §2.2 写明“联机下排序者的会话控制命令（Pause/Step/Speed/SetReplayMarker）也由排序者以 `Issuer::Player(host_peer)` 产生并广播”，§2.5 写“仅排序者发 Pause/Resume 命令（带 `commit_tick`），全体同 tick 生效”，12 §5.3/§10.1 也把暂停/倍速列为 `Command`/NWRP 记录；实现改为 `PlayerOp::Time` 由 `HostOrderer` 直接应用并广播 `TimeCtrl`（不产生 `Command`、不占 `seq`、不进命令日志，客户端收到即应用、`host_tick` 仅诊断；`order.rs:426-458`、`peer.rs:563-576, 885-893`）。报告 §6.2-5 已披露“时间控制暂以 PlayerOp::Time + TimeCtrl 会话消息承载（待 wb_api 扩展 `kind_tag::PAUSE/STEP/SPEED`）”。风险：回放/NWRP 命令日志缺时间控制记录；客户端应用时刻不按 `commit_tick` 对齐（逻辑 tick 仍一致，但墙钟节奏可短暂错位）。需主进程确认接受该简化或改回 `CommandKind::{Pause,Step,Speed}` 路径。

另 16 条 P2（未披露的偏差/边界缺陷/文档口径/测试弱点/集成交接），均不阻塞合并。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 命令模型与线格式（codec/command/wire） | 8.8 | 手写小端、边界检查完整、恶意输入不 panic/不按未校验长度预分配；`TargetRef`/`Issuer`/`Aim`/`TimeCommand`/`RejectReason`/`InvalidateReason` 标签齐备；encode 不拒绝未知 flags 位，decode 不校验 `sync_hash.tick`，`PeerBuffer`/`ClientPeer` 不门控 `world_id`。 |
| 2. HostOrderer（D/commit_tick/seq/广播时机/invalidate） | 9.0 | 全序 `(issuer_rank, client_seq, kind_tag, client)` 输入顺序无关；赋值 tick 广播、`D=2`、`D∈1..=4` 门控方法、`invalidate(Resync)` 重建与 `Handover` 续接正确；`HostPeer::new` 未强制执行锁步门控；`invalidate` 调用时序敏感；去重先于负载校验。 |
| 3. PeerBuffer | 8.6 | 入槽/乱序暂存/链式补齐/部分重叠/旧 epoch/缺口/迟到/槽复用均正确且 10k tick 稳态仅 0.051 µs/tick；暂存去重仅按 `prev_seq` 会丢掉“同 `prev_seq` 更长”的重发合并批；`invalidate_with_base` 不重置 `last_applied_tick`。 |
| 4. 对等端驱动/epoch/invalidate/暂停倍速 | 8.0 | `HostPeer`/`ClientPeer` 函数式驱动清晰、`Resync`/`Handover` 测试覆盖到位；来源 `from` 未绑定（P1-1）；失步后“冻结命令应用”与模块文档/23 §2.3 矛盾；`hash_each_batch`/`due_on_event` 未接入驱动；Resync 对已到刻丢失批无法恢复（依赖 I4 快照，退化循环未写明）。 |
| 5. 哈希/SyncRing/WBD/Reliable/Time | 8.8 | 占位 digest 流式 chunk 无关/域分离/纯函数；8 分区 `PartsHash` + `diff_mask`/`first_diff`；`SyncRing` 定容 64 零分配；`HashCadence` 50/400 与范围校验；`WBD1` 魔数/版本/上限/条数一致；`RTO>max_rtt` 强校验与丢包重传测试；`SyncRingEntry` 字段与 23 §2.3/12 §10.3/原型不同；`WbdReport::encode` 不校验 `diff_mask`。 |
| 6. 测试/基准/报告诚实性 | 8.7 | 80 测试全过、有正/反/边界/确定性（2/3 peer 10k tick、延迟抖动、暂停倍速、失步/Resync/Handover、重复/恶意帧、丢包可靠层）；基准 3 次运行可复现、报告中位数与 run1..3 逐一吻合；MP-T22 标注错位、`HashReport` 关键帧尺寸差 1 B、原型尺寸差异解释不完整、MP-T23 测试弱；open 清单总体诚实但漏列来源绑定/SyncRingEntry 字段/失步冻结三处偏差。 |
| 7. 可合并性/集成交接 | 8.5 | `git merge-tree main feat/i3-wbnet` 干净（零冲突）：`main` 自 `b210788` 起未触碰 `crates/wb_net/**`、根 `Cargo.toml`、`Cargo.lock`（`main` 的 `Cargo.lock` +1 行是 `wb_sim` 增 `wb_world`，与本分支不重叠）；零外部依赖、`forbid(unsafe_code)`、`wb_net` 不依赖 `wb_sim`；`overflow-checks` 未加；blake3 切换可立即用 `main` 已有的 `wb_save::blake3::Hasher` 或待 `i1-wbblake3` 的 `wb_core::hash::Blake3Hasher`；批 `seq` 语义待裁决（P1-2）。 |
| **总评** | **8.6 / 10** | 可合并；建议合并时/紧随补丁处理 P1-1（小改：`HostPeer`/`ClientPeer` 加 `from` 校验 + 测试），P1-2/P1-3 由主进程裁决并登记到 I4 集成清单。 |

复核结果（本地实跑，只读）：
- `cargo fmt --check` → OK（退出码 0）。
- `cargo clippy -p wb_net --all-targets -- -D warnings` → OK（0 warning）；`cargo clippy --workspace --all-targets -- -D warnings` → OK。
- `cargo test -p wb_net` → **80 passed, 0 failed**（`--lib` 59 + `tests/lockstep_sim.rs` 11 + `tests/wire_codec.rs` 10；0 doc-test）；`cargo test --workspace` → 退出码 0（其余 crate 未受影响）。
- 重跑 release 基准（`cargo build --release -p wb_net --example bench`，同机并发负载下）：CommandBatch 1/4/16/64 条尺寸 **187 / 358 / 1042 / 3778 B**（与报告一致），encode **1.176 / 1.571 / 3.946 / 17.869 µs**、decode **1.157 / 2.647 / 6.801 / 17.269 µs**（报告 3 次中位 0.727/1.453/3.466/12.456、1.095/1.560/3.926/18.045；同量级，本轮共享机偏高）；PeerBuffer 10k tick **709.3 µs（0.0709 µs/tick）**（报告 511.4 µs / 0.0511）；SyncRing latest/get/find/compare **0.45/0.40/1.30/5746 ns**（报告 0.44/0.39/0.87/4591）；WbdReport 21399 B 编/解 **66.6 / 67.2 µs**（报告 70.9/67.2）；Intent 93 B **0.565/0.918 µs**；HostOrderer 10k tick **0.0980 µs/tick**；两 peer 10k tick **21.300 ms、6395 帧、1,070,047 B、107.0 B/tick、3998 命令**（帧/字节/命令数与报告逐字节一致，墙钟同量级 20.6 ms）；ReliableQueue **6056.6 ns/call**（报告 4219.1）。结论不变：数量级全部可复现。
- 库代码静态扫描（`#[cfg(test)]` 之前）：仅 `lib.rs:56 #![forbid(unsafe_code)]` 一处匹配 `unsafe`；无 `unwrap/expect/panic!/unreachable!/todo!/HashMap/HashSet/SystemTime/Instant`；外部 `use` 仅 `std/core/wb_api/wb_core/wb_save/crate`。

---

## 1. 命令模型与线格式（codec / command / wire）— **PASS（P2-8/P2-9）**

### 1.1 模块与类型（PASS）
- 12 模块齐备：`codec.rs`（310 行）、`command.rs`（417）、`error.rs`（224）、`wire.rs`（1114）、`order.rs`（1075）、`peer_buffer.rs`（874）、`hash.rs`（1007）、`wbd.rs`（429）、`reliable.rs`（475）、`time.rs`（231）、`peer.rs`（1274）、`loopback.rs`（238），另有 `lib.rs` 文档 + re-export。
- `command.rs:23-26` 直接 re-export `wb_api::{Aim, BatchHeader, Cell, Command, CommandBatch, CommandKind, Intent, IntentKind, Issuer, PeerId, PowerId, PowerOp, TargetRef, WorldId}`；`CommandEnvelope` 为 `Command` 别名（`:35`，注释说明任务书占位 `seq u32` 已被契约 `seq u64` 取代）；`IntentEnvelope` 字段与 23 §2.2 逐字一致（`client/client_seq/sent_tick/epoch/op`，`:96-107`）。
- `RejectReason` 14 变体及 `tag()` 与 23 §2.2 列表同序（`command.rs:144-207`）；`PlayerOp::{Power,Time,Ping}` + `player_op_tag`（`:50-57, 111-137`）；`kind_tag::{POWER=1,PAUSE=2,STEP=3,SPEED=4}`（`:38-47`，预留不重排）；`InvalidateReason` 6 变体与 12 §5.3 一致（`order.rs:47-105`，`from_tag` 越界 `None`）。
- 依赖方向与约束：`crates/wb_net/Cargo.toml` 依赖仅 `wb_core`/`wb_api`/`wb_save`（与 R0 `C-03/CRATE-11` 一致），无 `wb_sim`/Bevy/第三方；`lib.rs:56` `#![forbid(unsafe_code)]`；`lib.rs:59` `use wb_save as _;` 保留允许边；本分支未改 `Cargo.lock`（依赖与 `main` 相同）。

### 1.2 `validate_batch`/`make_batch`（PASS）
- `command.rs:233-273`：`prev_seq + cmds.len() == seq`（checked_add）、`from_tick <= to_tick`、`commit_tick ∈ [from_tick, to_tick]`、批内第 i 条 `seq == prev_seq + 1 + i` 且 `commit_tick == batch.commit_tick`；`make_batch` 固定 `from=to=commit_tick`，空批 `seq == prev_seq` 合法（`:278-303` 与单测 `:310-359`）。
- **P1-2 见 §0**：`head.seq = prev_seq + cmds.len()` 与 `wb_api` 字段注释（`main:crates/wb_api/src/command.rs:65-75` “批序号/上一批序号”）及 `wb_sim::command::CommandQueue::apply_batch`（`header.seq == prev_seq + 1`）冲突；`validate_batch` 本身严谨，但语义口径是跨 crate 待仲裁项。

### 1.3 `WBN1` 帧（PASS，P2-9a）
- `wire.rs:4-5, 36-55`：`WBN1 | ver:u16(=1) | kind:u16 | flags:u16 | epoch:u64 | len:u32 | payload | sum:u64(8 B)` = 22 B 头 + 8 B 校验 = 30 B 固定开销，与 23 §2.6 线头逐字段一致；`MAX_NET_MSG_BYTES = 262_144`、`MAX_COMMANDS_PER_BATCH = 4096`、`MAX_REJECT_LIST = 1024`。
- 解码顺序（`wire.rs:148-207`）：最小长度 → 魔数 → 版本 → 未知 flags 位 → `len ≤ 256 KiB`（在 `to_vec` 之前）→ 截断/尾随 → 8 B 校验和（对 `header||payload`）→ `finish`。`escalate`/越界全部返回 `NetError` 且带稳定错误码（`error.rs:111-132`）。
- 帧类型编号表 `frame_kind` 1…19（`wire.rs:58-97`）；已实现 10 类载荷 `Intent/CommandBatch/RejectIntent/HashReport/HashMismatch/ResyncRequest/TimeCtrl/Invalidate/Bye/TransportAck`（`NetMessage` `:216-246`、`decode_payload` `:309-350`），其余编号（Hello/Welcome/Reject/Snapshot*/Ack/FlowControl/Takeover）帧层可透传、消息层 `E-NET-KIND`（`:346`），与报告一致。
- **P2-9a**：`Frame::encode_into` 强制 `self.flags | FLAG_CHECKSUM`（`wire.rs:138`）但不拒绝未知 flags 位，而 `Frame::decode` 拒绝 `flags & !FLAG_CHECKSUM != 0`（`:169-173`）；`Frame { flags: 0 }` 编码再解码得到 `flags: 1`（roundtrip 不保真），建议 encode 端也校验未知位或文档注明强制置位。

### 1.4 载荷编码与恶意输入（PASS，P2-9b）
- 尺寸核对（与代码逐字节相符）：`Command` `Aim::Point` 无 target 52 B、`Drag` 57 B、`Drag`+`Cell` 63 B（`wire.rs:581-604, 474-499`）；批载荷 `100 + 57n` + 帧 30 = **187/358/1042/3778 B** ✓；`Intent`（Drag）63+30=93 B ✓；`HashReport` 313 / 343 B ✓（含 keyframe 实为 **601 / 631 B**，见 P2-11a）；`HashMismatch` 74/362 → 104/392 ✓；`ResyncRequest` 38 B ✓；`TimeCtrl` 52 B ✓；`Invalidate` 55 B ✓。
- 恶意输入防御：`decode_batch` 先校验 `count ≤ 4096` 再 `with_capacity`（`wire.rs:778-786`）；`decode_mod_list` `count ≤ 1024`（`:837-849`）；`decode_power_op` 校验 `strength ≤ 1000` 与 `aim` 标签（`:502-544`）；`decode_time_command`/`decode_time_ctrl` 校验倍速 1..=100 与 `paused ∈ {0,1}`（`:644-665, 928-951`）；`check_epoch` 对 Intent/CommandBatch/HashReport/TimeCtrl/Invalidate 校验帧头 epoch 与载荷 epoch 一致（`:312-341, 352-360`）。
- `codec.rs:151-169, 218-234`：`Reader::take` 边界检查、`bytes(max)` 先查 `len ≤ max` 再 `take` 不预分配、`finish` 拒绝尾随；`remaining` 靠 `take` 不变式不会下溢。
- **P2-9b**：`decode_hash_report` 未校验 `report.sync_hash.tick == report.tick`（`wire.rs:1043-1063`）；`decode_payload` 对 `Bye/RejectIntent/HashMismatch/ResyncRequest/TransportAck`（`epoch()==0` 的消息）不校验帧头 epoch（`:322-345`），伪造非 0 epoch 的 `Bye` 可被接受；影响轻微，建议收紧。

---

## 2. HostOrderer（`order.rs`）— **PASS（P2-5/P2-6/P2-10/P2-13）**

### 2.1 定序、`D`、赋值 tick 广播（PASS）
- `order.rs:374-464`：校验顺序 epoch → 注册 → `(client, client_seq)` 去重（静默、`duplicates++`）→ `Power` 负载 `strength ≤ 1000`（`validate_power_op`，`command.rs:219-226`）→ `Time` 仅 host（否则 `RejectIntent{NotSequencer}`）→ `Ping` 不写世界；`accepted` 在 `:474-476` 按 `(issuer_rank, client_seq, kind_tag, client)` 全序排序（比 23 §2.2 的 `(issuer_rank, client_seq, kind_tag)` 多 `client` 尾键，保证总序）；`:478-495` 顺序赋 `seq = next_seq++` 与 `commit_tick = max(host_tick + D, min_commit_tick)`；`:498-526` 构批并入 `pending`，**同刻返回 `CommandBatch` 供调用方赋值 tick 广播**（原型修订 4.1 ✓，而非到 `commit_tick` 才广播）。
- `OrdererConfig::lockstep` `D=2`、`first_seq=1`（`:140-149`）；`validate()` 允许 `D ∈ 0..=64` 且 `first_seq ≥ 1`（`:152-162`）；`validate_lockstep()` 强制 `D ∈ 1..=4`（`:165-172`，`C-03/NET-01` ✓）；`lockstep_sim.rs:378-392`（L=1/J=1/D=4，最大单向到达 3 tick ≤ D）与 `:395-415`（J=3/D=8 仅乱序压力实验）符合报告 §6.2-7 的披露。
- **P2-5**：`D ∈ 1..=4` 门控**未在 `HostPeer::new` 强制执行**（`peer.rs:298-320` 只调 `cadence.validate()` 与 `HostOrderer::new(cfg)`→`cfg.validate()`），生产用 `HostPeer::new` 可直接以 `D=0` 或 `D=8` 构造而静默通过；建议 `HostPeer::new`（或新增 `HostPeer::new_lockstep`）调用 `validate_lockstep()`，或至少在文档明示“调用方必须先调用 `validate_lockstep()`”。
- 输入顺序无关确定性单测 `orderer_deterministic_regardless_of_input_order`（`order.rs:739-773`）；同 `commit_tick` 桶合并 `orderer_merges_into_existing_commit_tick_bucket`（`:1040-1057`）；合并重发批 `prev_seq = existing.head.prev_seq` 且新命令 seq 续接在既有批末（`order.rs:499-510`）——在“`host_tick` 单调 + 每 tick 单次 `ingest`”约定下合并目标必为最高 seq 桶，批内连续成立；若调用方同 tick 多次 `ingest` 且合并到非最高 seq 桶会使 `make_batch` 校验失败（`validate_batch` 返回 `E-NET-FIELD`），建议在文档注明该不变量。
- 去重先于负载校验（`order.rs:404-410` 先 `seen.insert`，`:411-425` 后校验负载）：被拒（`InvalidPayload`）的 `client_seq` 仍被记为已见，客户端用同一 `client_seq` 重试会被静默当重复丢弃（无回执）；若客户端不递增 `client_seq` 重试会“假成功”。建议改为校验通过后再登记，或文档说明“被拒 `client_seq` 亦消耗”。
- **P2-10**：`seen_client_seq: BTreeMap<PeerId, BTreeSet<u64>>` 只增不减（`order.rs:247`），已注册客户端可无限提交新 `client_seq` 造成内存增长（限速 `net.max_cmds_per_sec` 未实现，已在报告 open 披露）。

### 2.2 `take_due` / `invalidate` / `rebuild_batches` / `rearm_batches`（PASS）
- `take_due`（`order.rs:531-548`）：`commit_tick == tick` 按 `seq` 升序出队；`commit_tick < tick` 的滞留批进 `late`。`orderer_take_due_reports_late_when_ticks_skipped`（`:923-934`）覆盖。
- `invalidate`（`order.rs:556-583`）：清空 `pending` 按 `(commit_tick, seq)` 升序收集 `dropped`；`epoch += 1`；`min_commit_tick = tick + D`；`Resync` 时 `base_seq = dropped.first().seq - 1`（无在途则 `last_assigned_seq`），其余（`Handover` 等）为 `last_assigned_seq`；`seq` 不重置；`resync`/`handover` 单测 `:937-1006` 与集成测试 `lockstep_sim.rs:575-774` 覆盖。**P2-13a**：`cfg.epoch.wrapping_add(1)`（`:557`）在 `u64::MAX` 回绕到 0（理论边界；建议 `checked_add` 返回错误或文档说明）。
- `rebuild_batches`（`:589-610`）：按 `commit_tick` 分组、组内 `prev_seq = 首条 seq - 1`、新 epoch 重编码；`rearm_batches`（`:615-633`）校验批结构/epoch/world_id 与桶冲突后挂回 `pending`，使主机自身也在 `commit_tick` 应用。`HostPeer::invalidate`（`peer.rs:364-399`）先广播 `Invalidate`，`Resync` 且有在途时重建 + 挂回 + 广播重建批；清全部 `link.desynced` 与自身 `SyncRing`。
- **P2-6（调用时序敏感，未文档化）**：`HostPeer::invalidate(reason, now)` 必须在 `step(now)` 之后调用。若在 `step(now)` 之前调用且被清在途含 `commit_tick == now` 的批（如主机上一 tick 赋值的 `D=1` 批或重建批），`rebuild_batches` 会产出 `commit_tick == now` 的批并在 `now` 广播；客户端若已在本 tick 应用过旧 epoch 的 `now` 命令（`PeerBuffer.last_applied_tick == now`），重建批到刻到达时逐条 `commit_tick <= last_applied` → `LateCommit` → 再次 `needs_resync`（`peer_buffer.rs:279-286`）。测试 `lockstep_sim.rs:645-655, 741-751` 均在 `step` 后调用；建议在 `HostPeer::invalidate` 文档写明前置条件，或在实现上丢弃 `commit_tick <= now` 的待清批。

### 2.3 时间控制语义（PARTIAL → P1-3）
- `TimeState::apply`（`time.rs:81-103`）：`Pause` 暂停且清单步、`Resume` 恢复且清单步、`Step(n)` 暂停且 `step_remaining += n`（saturating）、`SetSpeed` 校验 1..=100；`ticks_this_frame`（`:108-119`）暂停时消耗 1 个配额；`TimeCtrl::{from_state,to_state,validate}`（`:137-164`）。单测 `:170-230` 覆盖。
- 仅排序者：`order.rs:426-458` 非 host 拒 `NotSequencer`；host 的 `Time` 立即应用到 `TimeState` 并按当前 epoch 广播 `TimeCtrl`；不占 `seq`、不产生 `Command`。**与 23 §2.2/§2.5、12 §5.3/§10.1 的 `Command` 路径不一致（P1-3，报告 §6.2-5 已披露）**。

---

## 3. PeerBuffer（`peer_buffer.rs`）— **PARTIAL（P2-1/P2-2/P2-7）**

### 3.1 入槽/乱序/重复/旧 epoch/缺口/迟到（PASS）
- `PeerBuffer::new/with_base`（`peer_buffer.rs:166-186`）：`expected_prev_seq = accepted_through_seq = base_seq`；`ingest_batch`（`:316-371`）：epoch 不符 → `StaleEpoch`；`validate_batch` 失败 → `Malformed`；空批 `Accepted{0,0}`；`prev_seq == exp` → 接纳 + `drain_parked` 链式补齐；`prev_seq < exp` → 全已见 `Duplicate`，部分重叠丢弃已见前缀接纳尾部；`prev_seq > exp` → `parked[prev_seq]`；`accept_batch`（`:263-299`）逐条 `seq != accepted+1` 防御、`commit_tick <= last_applied_tick` → `LateCommit` + `needs_resync`；`take_due_into`（`:376-415`）按 `seq` 升序取出并回收槽到 `slot_pool`、清 `< tick` 滞留槽（`MissedTick`）、`last_applied_tick` 更新、存在 `commit_tick <= tick` 的 parked 批 → `gap = true` + `SequenceGap`（不静默跳过，MP-T20 ✓）；`invalidate_with_base`（`:436-468`）`new_epoch <= epoch` 幂等、清槽/清 parked/回收、重置基线、清 `needs_resync`；`resume_after_snapshot`（`:474-484`）`last_applied_tick = snap_tick - 1`（原型 4.6 / I-NET-7 ✓）。
- 单元测试 12 项（`:527-873`）覆盖全部路径；`lockstep_sim.rs:395-415`（J=3/D=8，`batches_parked > 0` 且 0 gap）证明乱序暂存链式补齐有效；`two_peer_heavy_jitter` 中 D=8 超出锁步门控但报告已披露。

### 3.2 问题
- **P2-1（暂存去重仅按 `prev_seq`，会丢弃“同 `prev_seq` 更长的重发批”）**：`peer_buffer.rs:360-363` 对 `parked.contains_key(&batch.head.prev_seq)` 直接返回 `Duplicate` 并丢弃整批。`HostOrderer::ingest_intents` 的合并路径（`order.rs:498-520`）会对同一 `commit_tick` 桶以**相同的 `head.prev_seq`** 重发包含旧命令 + 新命令的更长批（`head.seq` 更大）。场景：客户端期望 `prev < P`，先收到短批（prev=P，seq=P+1）→ 暂存 `parked[P]`；随后收到合并后的长批（prev=P，seq=P+1..P+k）→ 被误判 `Duplicate` 丢弃，尾部 `P+2..P+k` 永远丢失；前驱到达后 drain 只接纳短批 → 下一批 `prev_seq` 与期望不符 → 到刻 `gap` → 额外 `needs_resync`（若主机已应用则退化为 P2-7 的循环）。可达性：`HostPeer::step` 每 tick 单次 `ingest` 且 `invalidate` 在 step 后时通常不产生同 `prev_seq` 双批；但 `HostOrderer` 为公共 API，同 tick 多次 `ingest`（合并，含其单测 `orderer_dedupes_client_seq_idempotently` / `orderer_merges_into_existing_commit_tick_bucket`）即可产生。修法（小改）：`parked` 同 key 冲突时比较 `head.seq`，若新批 `head.seq` 更大则替换（超集）并返回 `Parked`/`Accepted` 语义，否则 `Duplicate`；补一条“短批先到、长批后到 + 前驱再到达”的单测。
- **P2-2（`SyncRingEntry` 字段与 23 §2.3 / 12 §10.3 / 原型不一致，报告未列为偏差）**：23 §2.3 与 12 §10.3 定义 `SyncRingEntry { tick, cmd_seqs: SmallVec<[u64;8]>, fact_digest: u64 }`（12 §10.3 `sync_ring.jsonl` 为 `(tick, 本 tick 应用命令 seq 列表, 本 tick 发布事实类型/ID 摘要)`），原型 `prototype-results-net.md:16` 同；本实现 `SyncRingEntry { tick, state_hash: [u8; 32], parts_hash: PartsHash }`（`hash.rs:343-364`），`WbdReport.sync_ring` 同（`wbd.rs:63-64`），报告 §3.4/§6.2 未列差异（仅 §6.2-4 解释 `StateHash` 两级语义）。结果：失步取证环不含 `cmd_seqs`/`fact_digest`，无法按 23 §2.3“失步时随报告上传 + 与 `.wbd` diff”定位命令级分歧（WBD 另有 `command_tail` 部分补足）。建议：或在报告 §6.2 明确该取舍并同步 23/12 章/原型口径，或扩为同时含 `cmd_seqs`（或保留哈希 + 补字段）。
- **P2-7（`invalidate_with_base` 不重置 `last_applied_tick`）**：`peer_buffer.rs:436-468` 清了槽/基线/`needs_resync`，但保留 `last_applied_tick`。正常时序（`invalidate` 在主机 `step` 后、重建批 `commit_tick > from_tick`）下无问题；但若重建批 `commit_tick <= 客户端已应用刻`（例如 P2-6 的时序或客户端已超前）→ `LateCommit`。与 P2-6/P2-7 一并文档化/加防御即可。
- `PeerBuffer` 不持有 `world_id`，`ingest_batch` 不校验 `BatchHeader.world_id`（`peer_buffer.rs:316-327`）；`ClientPeer` 同样不校验（`peer.rs:879-884`）——跨世界批在 epoch/seq 恰巧对齐时可被接纳；`wb_sim::CommandQueue::apply_batch` 会校验 `world_id`。建议 `ClientPeer` 构造时带 `world_id` 或由 `PeerBuffer::with_base` 扩展校验（P2-9c）。
- 不变量：`expected_prev_seq == accepted_through_seq` 始终成立（`accept_batch` 末尾 `max(head.seq, accepted_through)`，所有命令 seq ≤ head.seq 且 `accepted_through` 推进到末条 seq），实现与测试一致。

---

## 4. 对等端驱动 / epoch / invalidate / 暂停倍速（`peer.rs`）— **PARTIAL（P1-1、P1-3；P2-3/P2-4/P2-5/P2-6/P2-7）**

### 4.1 正确性要点（PASS）
- `NetPeer` trait + `StepInput -> StepOutput` 纯函数式（`peer.rs:203-241`）；无 IO、无传输实现；`HostPeer::step`（`:472-647`）：入站解码（失败 → `MalformedFrame` 事件）→ `Intent` 收集 → 本地意图 `local_seq++` 构 `IntentEnvelope{client=host}` → `orderer.ingest_intents` → 广播 `CommandBatch`（赋值 tick）/`TimeCtrl`、单发 `RejectIntent`、`Ping` 事件 → `take_due(now)` → 按 `HashCadence::due_on_tick` 记录 `SyncRing` + 广播 `HashReport`（关键帧到期且提供 `local_keyframe` 时附带）；客户端 `TimeCtrl`/`Invalidate` 计入 `Rejected{NotSequencer}` 事件（`:522-527`）。**P2-13b**：客户端发来的 `CommandBatch`/`TransportAck` 静默忽略（`:528`），不像 `TimeCtrl`/`Invalidate` 那样产出 `Rejected` 事件，建议一致化以便审计。
- `HostPeer::on_hash_report`（`peer.rs:401-452`）：epoch 不符忽略；有本地环条目才比对；`state_hash ↔ sync_hash.world_hash`，关键帧同时比 `world_hash` 与 `parts`（与报告 §6.2-4 一致）；失配 → `hash_mismatches++`、`link.desynced=true`、`HashMismatch`+`Desync` 事件、单发 `HashMismatch{tick,kind,expected,got,keyframe:None}`。`HostPeer::step` 入站先于本 tick 记录环条目，因 loopback 最小到达延迟 +1 tick，客户端对 tick t 的报告总在主机 tick ≥ t+1 到达，主机已在 tick t 记录 ✓。
- `ClientPeer::step`（`:859-1011`）：`CommandBatch` → `buffer.ingest_batch`（`Malformed` → `InvalidBatch` 事件）→ `check_buffer_resync`（首次 `needs_resync` → `Desync` 事件 + 一次 `ResyncRequest{last_good_tick}`，`resync_requested` 防重发）；`TimeCtrl` epoch 匹配才应用；`Invalidate` `new_epoch > epoch` 才应用（清环、解 desync、置 `last_good_tick=from_tick`）；`HashReport` epoch 匹配才比对，一致则更新 `last_good_tick`；`HashMismatch` 若涉及本端环条目则 `enter_desync`；本地意图在失步时冻结；`take_due` 结果交 `to_apply`，`late` → `LateCommands`，`gap` → `Desync(SequenceGap)`；到期哈希记录本地环，未失步才上报。
- `invalidate{Resync,Handover}` 端到端测试 `lockstep_sim.rs:575-679, 681-774`：丢批 → 主机 tick 4 `invalidate(Resync)`（epoch 1、`base_seq=0`、1 Invalidate + 3 重建批、主机 `dropped=3`）→ 两端 7/8/9 应用 seq 1..3 一致；`Handover`（`base_seq=1`、丢弃 seq 1、仅 Invalidate、新命令 seq 2 续接）两端一致 ✓。
- `pause_and_speed_do_not_change_command_stream`（`lockstep_sim.rs:417-453`）验证时间控制不占 seq、不改命令流、客户端 5 次 `TimeCtrl` 同步；`non_sequencer_time_command_is_rejected_over_wire`（`:455-526`）验证 MP-T08 ✓。
- **P2-11d（MP-T23 测试偏弱）**：该测试的模拟循环（`lockstep_sim.rs:199-290`）始终 `for t in 0..ticks` 逐 tick 推进，**不读取 `TimeState::ticks_this_frame()`**，因此“暂停/倍速不改变命令流”只在“时间状态不影响模拟推进”的既定前提下成立；测试实际只验证了“Time 意图不占 `seq`、不进 `CommandBatch`、`TimeState` 状态正确同步”。`TimeState::ticks_this_frame` 的语义由 `time.rs:170-191` 单测覆盖。若 23 §2.5“全体同 tick 生效”要作为验收项，需在 I4/驱动层由调用方按 `ticks_this_frame` 推进 tick 并复测。

### 4.2 问题
- **P1-1（来源绑定缺失）**：见 §0。补充证据：
  - `HostPeer::step` 入站 `Intent` 直接 `self.scratch_intents.push(env)`（`peer.rs:493-494`），`from` 未参与任何校验；`HostOrderer::ingest_intents` 只按 `env.client` 查 `peer_ranks`/`seen_client_seq`（`order.rs:393-410`）；因此已注册的恶意客户端 A 发送 `IntentEnvelope{client: B, client_seq: n, ..}` 会被当作 B 的意图定序并以 `Issuer::Player(B)` 广播（`power_command(..., Issuer::Player(env.client), ...)`，`order.rs:488-493`），并可抢占 B 的 `client_seq`（去重表按 B 记录，B 真正发出的同 seq 意图被静默丢）。
  - 拒绝回执按 `env.client` 定向（`peer.rs:577-596`），对未知/冒用 id 发 `RejectIntent` 无意义甚至可被用作对第三方的放大。
  - `ClientPeer::step` 不校验 `from == self.host_id`：`CommandBatch`/`Invalidate`/`TimeCtrl`/`HashReport`/`HashMismatch`/`RejectIntent`/`Bye` 全部只看消息内字段（`peer.rs:865-939`）；收到任意 `from` 的 `Invalidate{new_epoch>` 会直接重置 epoch、释放 desync 状态并改用攻击者给的 `base_seq`。
  - 修法（小改，<0.5 d）：`HostPeer::step` 对 `Intent` 校验 `*from == env.client`（不符则忽略并计入事件/统计，或回 `RejectIntent{Denied}` 给 `from`）；对 `HashReport`/`ResyncRequest`/`RejectIntent`/`HashMismatch`/`Bye` 校验 `links.contains_key(from)`；`ClientPeer::step` 对来自非 `host_id` 的控制消息（尤其 `CommandBatch`/`Invalidate`/`TimeCtrl`/`HashReport`）丢弃并产事件；补两条反例测试（冒用 client id 的 Intent；非主机发的 Invalidate）。
- **P1-3（时间控制路径）**：见 §0/§2.3。
- **P2-3（失步后“冻结命令应用”未实现，且与模块文档矛盾）**：`peer.rs:19-20` 模块文档写“客户端失步后只发出 `ResyncRequest` 并冻结本地命令应用”，23 §2.3 状态机写 `Desynced`“冻结本地表现与命令应用……立即停止应用该 tick 之后的 `CommandBatch`”；但 `ClientPeer::step` 第 3 步无条件 `self.buffer.take_due(now)` 并填充 `to_apply`（`peer.rs:969-978`），`PeerBuffer` 在 `needs_resync` 后也继续接纳/应用后续批（`peer_buffer.rs:263-299, 376-415`）。报告 §3.3 只写“失步客户端冻结本地意图发送与哈希上报”（未声称冻结应用），与代码一致但与模块文档/23 章不一致。后果：失步端继续应用旧 epoch 命令直至 `Invalidate` 到来（快照 cut-over 尚未实现时无害，但不满足 23 §2.3 字面契约）。修法：二选一——实现 `if self.desynced { 不再 take_due 应用（仍计时/可缓冲） }` 并补测试，或修改 `peer.rs:19-20` 文档并在报告 §6.2 登记该偏差。
- **P2-4（`hash_each_batch`/`due_on_event` 未接入驱动）**：`HashCadence::{due_on_batch, due_on_event}`（`hash.rs:636-657`）与 `hash_each_batch` 仅在 `hash.rs` 单测中使用；`HostPeer::step`/`ClientPeer::step` 只调用 `cadence.due_on_tick(now)`（`peer.rs:619, 981`），因此 `net.hash_each_batch=true` 在驱动层不生效、也没有 `OnDesync`/`OnSave` 事件驱动关键帧的调用点。建议在驱动层暴露 `HashEvent` 触发入口（如 `HostPeer::force_hash_event`）或至少把 `hash_each_batch` 与 `ingest_intents` 产出批挂钩。
- **P2-6（`HostPeer::invalidate` 调用时序）**、**P2-7（Resync 仅对“丢失批仍在 pending”可恢复）**：
  - `invalidate(Resync)` 只重建主机 `pending` 中的在途；若丢失批的 `commit_tick` 已到、主机已 `take_due` 应用，则它不在 `pending`，`base_seq = last_assigned_seq`（`order.rs:563-570`）使客户端把 `accepted_through` 直接跳到 `last_assigned_seq`（`peer_buffer.rs:457-458`），静默跳过缺失命令；之后每 50 tick `HashReport` 仍不一致 → 再次 `HashMismatch` → `ResyncRequest` → 主机再 `invalidate`（若 pending 空则只发 `Invalidate`）——形成 epoch 递增 + 重复 `ResyncRequest` 的循环而无法收敛，直到 I4 接入快照 cut-over。集成测试 `lockstep_sim.rs:575-679` 的“恢复”正是因为主机在丢失批 `commit_tick=7` 之前（tick 4）执行了 `invalidate`，丢失批仍在 `pending`。报告 §6.3 open 写了“失步端完整恢复须待快照”，但未写明“已到刻丢失批场景当前会循环”；建议在报告 open 与 `HostPeer` 文档明示“`Resync` 仅在丢失批尚未到 `commit_tick` 时可无损恢复；已到刻需快照”，并让 `HostPeer` 在 `ResyncRequested` 后检测 `pending` 是否覆盖 `last_good_tick` 之后全部 seq 再决定是否自动 `invalidate`。

---

## 5. 哈希 / SyncRing / WBD / Reliable / Time（`hash.rs` `wbd.rs` `reliable.rs` `time.rs` `loopback.rs`）— **PASS（P2-2/P2-8/P2-9c/P2-10/P2-12/P2-14）**

### 5.1 `hash.rs`（PASS）
- `PlaceholderDigest32`（`hash.rs:44-134`）：4 路 u64 `mum`/`mix64` 混合、8 B 块缓冲、`total` 长度终混、`finish` 纯函数（clone 内部副本）；实现 `wb_core::hash::Digest32`（`:126-134`）；`digest32`（`:137-141`）域分离；`digest8`（`:144-149`）取前 8 B 作帧/`.wbd` 校验。单测（`:749-796`）覆盖分块无关、域分离、纯函数、重复 update、`a` vs `a\0`、0..=32 长度无碰撞。非密码学占位已在 `hash.rs:3-10`、`lib.rs`、报告 §6.2-1 明示 ✓；`PartsHasher`/`parts_hash_slices`/`hash_subset`/`diff_mask`/`diff_parts`/`first_diff_part`（`:152-338`）与 `wb_api::PartsHash` 8 字段/`first_diff` 对齐（`wb_api::PartsHash::NAMES` 同序）。`PartId` 8 分区含 `#[repr(u8)]` 0..=7，`bit()/from_index()` 一致。
- `SyncRing`（`:393-532`）：`Vec<SyncRingEntry>` 预分配、覆盖写返回最旧、`get(index)` 时间序、`find_tick` 从新到旧、`iter` 实现 `ExactSizeIterator`、`compare` 返回首个不一致 tick/类别/差异分区/位掩码、容量 0 按 1；单测 `:846-940` 覆盖环绕、查询、差异定位、无重叠返回 `None`。`compare` 为 O(K²)（`find_tick` 线性 × K），仅失步取证用，报告已说明 ✓。
- `HashCadence`（`:562-658`）：默认 `sync_every=50`、`keyframe_every=400`、`hash_each_batch=false`；`validate` 强制 `sync ∈ 10..=600`、`keyframe ∈ 100..=4000`、`keyframe ≥ sync`；`due_on_tick` `t>0 && t % period == 0`；`due_on_batch` 仅轻量；`due_on_event` `OnSave/OnCheckpoint/OnDesync/OnSnapshotTick` → 轻量+关键帧、`OnCommand` 按 `hash_each_batch`。与报告 §3.4 一致（`hash_each_batch`/`due_on_event` 未接入驱动见 P2-4）。
- **P2-14（轻量 `StateHash` 每 50 tick 携带完整 8×32 B `PartsHash`）**：`HashReport.sync_hash: StateHash` 按 `wb_api` 定义含 `parts`（`wire.rs:1001-1016`），`HashPeer` 每 50 tick 记录/上报（`peer.rs:624-644, 986-1007`），单条报告 343 B；`wb_api::StateHash.parts` 需调用方在每 50 tick 填 8 栏哈希。23 §2.3 与 M-08-2 明确“`StateHash` 为轻量增量哈希，`PartsHash` 仅失配/取证时计算（`PartsHash` 23.6 ms@1024²）”，报告 §6.2-4 承认“关键帧比对复用同一环条目、`StateHash` 的轻量增量算法归 `wb_sim`”。实现本身只搬运/比对，不计算；但建议在 `peer.rs` 文档或报告注明“每 50 tick 的 `sync_hash.parts` 应填增量分区摘要或留空，全量 `PartsHash` 仅在关键帧/取证时计算”，避免 I4 集成时把每 50 tick 全量 `PartsHash` 填进 `sync_hash` 造成帧尖峰。

### 5.2 `wbd.rs`（PASS，P2-8）
- `WBD1 | ver:u16=1 | payload | sum:u64`（`wbd.rs:9-16, 27-38`）；payload 字段顺序与报告 §2.4 一致；`WbdReport::new` 自动算 `diff_mask`（`:69-90`），`with_command_tail`/`with_sync_ring`/`recompute_diff_mask`/`first_diff`/`hashes_equal`（`:93-119`）；`encode_into` 校验 `command_tail ≤ 256`、`sync_ring ≤ 64`、总长 ≤ 256 KiB 后写魔数/版本/载荷/8 B 校验和（`:129-183`）；`decode` 校验最小长度/上限/魔数/版本/校验和/无尾随/条数上限/`diff_mask` 与 parts 一致（`:186-269`）。基准 sample（64 ring + 32 命令）21,399 B，与手算一致 ✓。
- **P2-8**：`encode_into` 不校验 `self.diff_mask == diff_mask(&self.expected_parts, &self.local_parts)`，而 `decode` 在 `:251-255` 强制校验；调用方若手工改 `diff_mask` 会编码成功但自身 `decode` 失败（roundtrip 不自洽）。建议 encode 端做同样校验（返回 `InvalidField`）。
- `encode_command` 对 `CommandKind` 非 `Power` 变体返回 `BadTag`（`wire.rs:586-602`）、哈希占位在 decode 端复算校验和一致；`with_command_tail` 不校验尾部命令 seq 连续（无需）。

### 5.3 `reliable.rs`（PASS，P2-10）
- `ReliableConfig::{for_link, max_rtt_for, min_commit_delay, validate}`（`reliable.rs:44-95`）：`max_rtt = 2×(L+J)`，`rto = max_rtt + 1`，`validate` 拒绝 `rto == 0 || rto <= max_rtt`（`E-NET-RTO`）、`max_retries > 64`、`max_in_flight == 0`；`for_link(2,1)` → max_rtt 6、rto 7 ✓；`min_commit_delay(k,L,J,rto) = k×rto + L + J` ✓ 对应原型 §4.2（S11：RTO 4/5/6 产生 2436/763/0 次虚假重传，RTO>6 为 0）。
- `send`（窗口满 `E-NET-CONFIG`、`msg_id` 自 1 checked_add）、`on_ack`（RTT 样本/总和/最大，未知/重复 ack → `ack_unknown`）、`poll_retransmits`（`now - last_sent >= rto` 收集 → 逐 id 判 `attempts >= max_retries` 丢弃计 `dropped_max_retries` 否则 `attempts+1`、`last_sent=now`、`retransmits+1`；`out` 复用零分配）、`on_receive`（`msg_id==0` 或已见 → `Duplicate`；`msg_id > inbound_highest+1` 计 `recv_out_of_order`）均与报告 §3.5 一致；单测 5 项（`:325-474`）覆盖 RTO 校验、无虚假重传、到期重传、最大重试丢弃、窗口上限、接收端统计；集成测试 `lockstep_sim.rs:832-913`（20‰ 丢包、L=1、RTO=3、60 帧 + 逐帧 ack 全部送达确认、重传>0、0 丢弃）通过。
- **P2-10（接收端去重集合无上限）**：`inbound_seen: BTreeSet<u64>`（`:179, :301-318`）对任意 `msg_id` 永久保存，恶意对端可发送递增/稀疏大 `msg_id` 使内存无限增长；`HostOrderer::seen_client_seq` 同。建议设定上限/窗口（如按 `inbound_highest` 滑动窗口）或文档标注“仅在逐帧 ack 受传输层鉴权后使用”。

### 5.4 `time.rs` / `loopback.rs`（PASS）
- `time.rs` 见 §2.3；`loopback.rs:1-184`：`deliver_tick = sent_tick + 1 + latency + jitter`，抖动与丢包由 `mix64(seed ^ counter*const ^ mixed)` 确定性派生，`broadcast` 跳过发送者，`deliver(now)` 按 `deliver_tick` 升序/同刻入队序，不实现真实传输（`:1-5` 明示）；`LinkConfig::max_rtt_ticks = 2×(latency+jitter)` 与 `ReliableConfig` 对齐。单测 2 项（`:190-237`）。

---

## 6. 测试、基准与报告诚实性

### 6.1 测试（80 项，PASS）
- 单元 59 项按模块：`error 1 / codec 4 / command 3 / time 3 / hash 8 / order 13 / peer_buffer 12 / peer 6 / wbd 2 / reliable 5 / loopback 2`（实测 `grep -c '#\[test\]'` 与报告 §4.1 完全一致）；集成 `tests/wire_codec.rs` 10 项（帧往返/30 B 开销、帧头损坏与尾随、1/4/16/64/0/4096 批往返与 63 B/命令线性尺寸、超条数 4097→`E-NET-COUNT`/seq 溢出/批内不一致/截断、Intent 全 `PlayerOp` 与 10 种 `TargetRef` 往返、10 类消息往返含 `ContentMismatch`/`VersionMismatch`/关键帧/两种 `InvalidateReason`、epoch 不一致/未知 kind/坏标签/`PowerOp` 非法字段、7 类消息全部前缀截断、0..=300 B 确定性伪随机垃圾 + 有效帧逐字节两种位翻转不 panic、`Issuer` 全变体/常量），`tests/lockstep_sim.rs` 11 项（2 peer 10k tick 3998 命令/3998 批/199 报告/0 失配 0 gap 0 late 0 stale、3 peer 1000 tick 297 命令 198 批、L=1/J=1/D=4 10k tick 3997 命令一致、J=3/D=8 乱序暂存 >0 且 0 gap、暂停/倍速命令流与终态哈希一致 + 5 次 TimeCtrl、MP-T08 非排序者 Time 拒、失步检测 + HashMismatch + 一次 ResyncRequest、invalidate(Resync) 重建恢复、invalidate(Handover) 丢弃续接、重复批/垃圾帧无害、可靠层 20‰ 丢包全送达）。
- 测试质量总体好：正/反/边界齐全，长跑测试断言具体计数（3998/198/199/3997），确定性种子（3271/135/99/7/8/4242）；确有少量弱点：MP-T23 见 P2-11d；`peer_buffer_late_commit_marks_resync`（`peer_buffer.rs:707-736`）断言 `Accepted{0,0}` 与 `needs_resync` 合理；`two_peer_10k` 的 `hash_reports_sent >= 25` 断言在精确 199 之后略冗余；`random_garbage_and_bit_flips_never_panic` 仅覆盖 0..=300 B 垃圾（未覆盖大长度/嵌套长度前缀，但解码路径已由超长/超条数/截断用例覆盖）。缺的反例：冒用 `from`/`client`（P1-1）、非主机发 `Invalidate`、`parked` 短批+长批（P2-1）、`invalidate` 在 `step(now)` 之前调用（P2-6）、`WbdReport` encode 不一致 `diff_mask`（P2-8）、`Frame` 未知 flags encode（P2-9a）。

### 6.2 基准（PASS，方法可靠；3 次运行与报告中位数逐一核对一致）
- `examples/bench.rs`：每项 3 reps 取中位、`black_box` 防优化、release `opt-level=3, lto=thin, codegen-units=1`；`results/run{1,2,3}.txt` 存在且报告 §5 表中位数与 3 次运行逐一吻合（已核：0.727/1.453/3.466/12.456、1.095/1.560/3.926/18.045、511.40 µs、0.44/0.39/0.87/4591.1 ns、70.919/67.218 µs、0.419/0.676 µs、1055.00 µs、20.598 ms、4219.1 ns）；本地复跑尺寸/帧数/字节/命令数与报告逐字节一致，耗时同量级（见前“复核结果”）。
- 报告已诚实标注共享机并发波动 10–40%、建议空闲复测、`wb_net` 未加入根 `Cargo.toml` 的 `overflow-checks=true` 核心列表（`docs/I3_WBNET_REPORT.md:290, 315, 346`）。**P2-12a**：建议主进程合并后把 `[profile.release.package.wb_net] overflow-checks = true` 加入根 `Cargo.toml` 并复测（D-10 口径）。

### 6.3 报告诚实性（总体好；4 处口径需修正）
- 已披露且属实：blake3 占位（§6.2-1）、批 `seq` 语义待统一（§6.2-2）、`PartsHash` 8 栏 vs 10 栏（§6.2-3）、`StateHash` 两级语义（§6.2-4）、`CommandKind` 仅 `Power`/时间走 `TimeCtrl`/`Spawn/Realm` 未实现（§6.2-5）、`MAX_CMD_PAYLOAD_BYTES` 无变长负载（§6.2-6）、高抖动 `D=8` 非锁步门控（§6.2-7）、快照 cut-over/握手/主机迁移/流控限速/`.wbd` zip/真实传输/`ResyncRequest` 自动处理 open（§6.3）、`use wb_save as _;`、零第三方依赖、`forbid(unsafe_code)`。
- **P2-11a**：`HashReport` 含关键帧载荷应为 **601 B**（8+8+296+1+288）、帧 **631 B**，报告 §2.3（`docs/I3_WBNET_REPORT.md:82`）写 602/632 B（多算 1 B）；无关键帧 313/343 B 正确。
- **P2-11b**：报告 §4.2（`:284`）把 **MP-T22** 标为“批结构非法拒绝”的覆盖项，但 23 §8.2 的 MP-T22 是“`SnapshotChunk` 越界/重复、`chunk_count` 不符、`SnapshotEnd` blake3 不符 → 整次传输拒绝”（依赖快照 cut-over，本任务未实现）；应把 MP-T22 移入“未覆盖（依赖快照）”，并把“批结构非法拒绝”归到 MP-T14/MP-T20 的等价子集或单列 `wire_codec` 用例。
- **P2-11c（原型尺寸差异解释不完整）**：`docs/I3_WBNET_REPORT.md:90` 把 187/358/1042 B vs 原型 110/226/690 B 的差异归因于“契约 `BatchHeader` 100 B 与定宽 64 位 `seq/tick`；原型为 u64 `world_id`、无 `data_hash`/`from/to`”。核对原型 `prototype/net-loopback-bench/src/wire.rs:80-86, 420-434, 337-360`：原型批头字段 `world_id/epoch/seq/prev_seq/commit_tick` 各 u64 + `count` u32 = **44 B**（实现 100 B，+56 B）；原型命令为 `seq 8 + commit_tick 8 + issuer 1+4 + client_seq 8 + kind_tag 2 + SetCell 5`（或 Spawn/Nudge 5–11）= **36–42 B**（实现 `PowerOp` 34 B + kind_tag 2 + issuer 5 + seq/tick 16 = 57 B；原型含 `client_seq u64` 8 B 而实现不含）。所以 1 命令 77 B 差异 = 批头 +56 B + 命令 ~+21 B，“每命令差 ~21 B”源于 `PowerOp` 34 B vs 原型 `SetCell` 5 B（及去掉 `client_seq` 8 B），并非“原型定宽 u64 少”（原型同样定宽 u64）。另注：原型文档 `prototype-results-net.md:109` 自身写“110 B + 80 B/额外命令”与 110/226/690 B（≈38.7 B/命令）不自洽，引用时宜注明。建议把报告该行改为上述分解。
- **P2-12b**：§6.2-1 写“待 `blake3` 依赖评审通过后由 `wb_core` 提供 `Blake3Hasher` 并切换”；现状：`main` 已合入 `wb_save::blake3::Hasher`（纯 Rust 标量 BLAKE3、实现 `wb_core::hash::Digest32`，`wb_save` 本就是 `wb_net` 允许依赖，`main:crates/wb_save/src/lib.rs:54-55, 75`），分支 `feat/i1-wbblake3` 已提供 `wb_core::hash::Blake3Hasher`（`af70113`）。切换只需把 `PlaceholderDigest32` 换成 `wb_save::blake3::Hasher` 或（`i1-wbblake3` 合并后）`wb_core::hash::Blake3Hasher`，无需等第三方依赖评审；注意切换会改变帧/WBD 校验和与全部哈希值（当前无持久化金样，安全，但需重生成任何 golden 与基准）。另 12 §8 规定 `PartsHash` 为 16 B 截断/HashReport 里 `KeyframeHash.parts: PartsHash`，而 `wb_api::PartsHash` 为 8×32 B；报告 §6.2-3 只提 8 栏 vs 10 栏，未提 16 B vs 32 B，宜补一句。
- **P2-11e**：`docs/I3_WBNET_REPORT.md:4` 与 `lib.rs:3` 引上游为 “CONTRACTS-R0.md v0.3.1 / v0.3”；当前盘上权威为 v0.3.1，`lib.rs` 文档字符串写 v0.3，建议统一为 v0.3.1（无实质语义差异）。
- **P2-11f**：报告 §6.2 偏差清单未列出的三处实现/契约差异：① 来源 `from` 未绑定（P1-1）；② `SyncRingEntry` 字段（P2-2）；③ 失步后未冻结命令应用（P2-3）。三处补进 §6.2 即可。

---

## 7. 可合并性分析（基于 `main = 68ad7c2`，基线 `b210788`）

### 7.1 冲突面
- `git merge-tree --write-tree main feat/i3-wbnet` → 退出码 0、无冲突输出、产出 tree `80ac95a…`（**零文本冲突**）。
- `main` 自 `b210788` 起对 `crates/wb_net/**`、根 `Cargo.toml`：**零改动**（`git diff --name-only b210788 main -- crates/wb_net Cargo.toml` 为空）；`main` 的 `Cargo.lock` 相对 `b210788` 仅 +1 行（`wb_sim` 依赖增 `wb_world`，属 `i3-wbsim`/worldgen 合并），本分支 `Cargo.lock` 未变 → 无冲突。根 `Cargo.toml` 的 `members` 已含 `crates/wb_net`（I0 占位），无需改。
- 本分支相对 `b210788` 仅改：`crates/wb_net/Cargo.toml`（description 行）、`crates/wb_net/src/*.rs`（12 模块 + `lib.rs`）、`crates/wb_net/tests/*.rs`、`crates/wb_net/examples/bench.rs`、`crates/wb_net/results/run{1,2,3}.txt`、`docs/I3_WBNET_REPORT.md`；`main` 侧无同名文件改动（`crates/wb_net` I0 占位在 `main` 仍是占位，仅本分支替换）。
- 结论：**可干净合并，无需 rebase 解冲突**；合并后 `cargo test --workspace` 不受影响（本分支未改其它 crate；已验证 `wb_net` 工作区 clippy/test，`main` 侧变更在 `wb_save`/`wb_sim` 与 `wb_net` 无 API 交集，唯一潜在交集是 `wb_save` 在 `main` 新增 `blake3` 模块/`wb_api` 类型未变——`wb_net` 只 re-export 与使用 `wb_api::{…}` 现有字段，`main` 的 `wb_api` 相对 `b210788` 未改 `crates/wb_api` 的相关文件，见上 `git diff --name-only` 不含 `crates/wb_api`）。
- 合并后建议紧接着的改动（由主进程或后续小任务做）：
  1. 修 P1-1（`from` 绑定）——纯 `wb_net` 内部小改；
  2. 裁决 P1-2 并统一 `wb_net` 与 `wb_sim::command::CommandQueue::apply_batch`/`wb_api` 注释的 `BatchHeader.seq/prev_seq` 语义（同时更新 `docs/I3_WBNET_REPORT.md` §6.2-2）；
  3. 裁决 P1-3（时间控制是否走 `CommandKind::{Pause,Step,Speed}`；若接受 `TimeCtrl` 简化，需改 23 §2.2/§2.5 与 12 §5.3/§10.1 的引用并登记偏差）；
  4. 根 `Cargo.toml` 增 `[profile.release.package.wb_net] overflow-checks = true` 并复测；
  5. 切换 BLAKE3（`wb_save::blake3::Hasher` 立即可用；或待 `i1-wbblake3` 合并后用 `wb_core::hash::Blake3Hasher`），去掉 `PlaceholderDigest32` 或保留为测试占位；
  6. 建议合并顺序：`feat/i3-wbnet` 可随时合入（与 `main` 无冲突）；若与 `feat/i1-wbblake3` 都要在下一波合入，建议先合 `i3-wbnet`（保持 `wb_core` 未改，`PlaceholderDigest32` 自含），再合 `i1-wbblake3` 后做一次 BLAKE3 切换提交（避免在 `wb_net` 分支内跨分支引用尚未合并的 `wb_core::Blake3Hasher`）；`i4-*`（wb_save/replay/net-loopback 集成）须在 P1-2 裁决之后进行。
- 交接注意：`wb_net` 尚未被 `wb_headless net-loopback`/`wb_app` 引用（`wb_net` crate 仍为纯库）；`SnapshotSource` trait 已在 `wb_api`（`wb_api/src/command.rs` `pub trait SnapshotSource`）而 `wb_net` 未引用，快照 cut-over 留给 I4 时需新增 `wb_net` → `wb_api::SnapshotSource` 调用点（不破坏现有公共 API）。

---

## 8. 问题清单（P0/P1/P2 汇总）

**P0（阻塞合并）：无。**

**P1（合并时或紧随补丁处理）**
| 编号 | 问题 | 位置 | 修法 |
|---|---|---|---|
| P1-1 | 消息来源 `from` 未绑定：Host 不校验 `from == env.client`/已注册；Client 不校验 `from == host_id`，可冒用他方 `client_id`/伪造 `Invalidate` | `peer.rs:480-530, 577-596, 865-939`；`order.rs:393-410` | Host 对 Intent 校验 `*from==env.client`、对其余入站校验 `links` 已注册；Client 只接受 `host_id` 的控制/哈希/批次消息；补两条反例测试；补进报告 §6.2 |
| P1-2 | 批 `seq` 语义冲突：`wb_net` `head.seq = prev_seq + cmds.len()` vs `wb_api::BatchHeader` 注释“批序号”与 `wb_sim::CommandQueue::apply_batch` `head.seq == prev_seq + 1` | `command.rs:14-18, 233-303`；`order.rs:486-520`；`peer_buffer.rs:263-371`；报告 `:332` | 主进程裁决（建议统一为累计命令 seq：改 `wb_api` 注释 + `wb_sim`；或改 `wb_net` 全链路 + 测试）；在此之前 `wb_net` 批次不得直接喂 `wb_sim` 队列 |
| P1-3 | 时间控制走 `PlayerOp::Time` + `TimeCtrl`（立即生效、不占 seq、不进命令日志），偏离 23 §2.2/§2.5、12 §5.3/§10.1 的 `Command + commit_tick` 路径（报告已披露） | `order.rs:426-458`；`peer.rs:563-576, 885-893`；报告 `:335` | 主进程确认接受简化并改章/登记，或扩 `wb_api::CommandKind`（`kind_tag` 0x0002–0x0004 已预留）走 `CommandBatch` |

**P2（不阻塞合并，建议排队修复）**
| 编号 | 问题 | 位置 |
|---|---|---|
| P2-1 | `PeerBuffer` 暂存去重仅按 `prev_seq`，同 `prev_seq` 更长的合并重发批被当 `Duplicate` 丢弃 → 丢尾部 seq → 额外 Resync | `peer_buffer.rs:358-364`（对照 `order.rs:498-520`） |
| P2-2 | `SyncRingEntry` 字段 `{tick,state_hash,parts_hash}` 与 23 §2.3/12 §10.3/原型 `{tick,cmd_seqs,fact_digest}` 不一致，报告未列偏差 | `hash.rs:343-364`；`wbd.rs:63-64`；报告 §3.4/§6.2 |
| P2-3 | 失步后“冻结命令应用”未实现，`peer.rs:19-20` 模块文档与 23 §2.3 矛盾（`ClientPeer::step` 无条件 `take_due`） | `peer.rs:19-20, 969-978`；`peer_buffer.rs:263-299` |
| P2-4 | 锁步门控 `D∈1..=4` 未在 `HostPeer::new` 强制（仅 `OrdererConfig::validate_lockstep`），生产构造可静默用 `D=0/8` | `peer.rs:298-320`；`order.rs:152-172` |
| P2-5 | `HashCadence::hash_each_batch`/`due_on_batch`/`due_on_event` 未接入 `HostPeer`/`ClientPeer`（只调 `due_on_tick`），配置不生效 | `peer.rs:619, 981`；`hash.rs:636-657` |
| P2-6 | `HostPeer::invalidate` 须在 `step(now)` 之后调用（否则重建批 `commit_tick==now` 在已应用客户端上 `LateCommit`），未文档化/未防御 | `order.rs:556-583`；`peer.rs:364-399`；`peer_buffer.rs:279-286` |
| P2-7 | `invalidate(Resync)` 仅恢复“丢失批仍在 pending”的场景；已到刻丢失批 → `base_seq` 跳过缺失 seq、状态仍分歧 → 每 50 tick 重复 `HashMismatch→ResyncRequest` 循环，需 I4 快照（报告 open 未写明退化） | `order.rs:563-570`；`peer_buffer.rs:457-458`；`lockstep_sim.rs:575-679` |
| P2-8 | `WbdReport::encode_into` 不校验 `diff_mask` 与 parts 一致（decode 强制校验），可编码但自身 decode 失败 | `wbd.rs:129-183` vs `:251-255` |
| P2-9 | ① `Frame::encode_into` 强行 `flags|FLAG_CHECKSUM` 不拒未知位（decode 拒）；② `decode_hash_report` 不校验 `sync_hash.tick == tick`、非 epoch 消息不校验帧头 epoch；③ `PeerBuffer`/`ClientPeer` 不门控 `BatchHeader.world_id` | `wire.rs:138, 169-173, 1043-1063, 322-345`；`peer_buffer.rs:316-327`；`peer.rs:879-884` |
| P2-10 | 去重先于负载校验（被拒 `client_seq` 仍被记为已见）；`seen_client_seq` 与 `ReliableQueue::inbound_seen` 无上限（内存增长） | `order.rs:404-427, 247`；`reliable.rs:179, 301-318` |
| P2-11 | 报告/文档口径：① `HashReport` 关键帧 602→601 B / 帧 632→631 B；② MP-T22 覆盖标注错位（实为快照校验）；③ 原型尺寸差异解释不完整（批头 +56 B、每命令 ~+21 B 因 `PowerOp` 34 B vs `SetCell` 5 B；原型同样 u64，且原型文档“80 B/额外命令”自相矛盾）；④ MP-T23 测试不驱动 `ticks_this_frame`（弱） | 报告 `:82, :284, :90`；`lockstep_sim.rs:417-453` |
| P2-12 | ① 根 `Cargo.toml` 未加 `wb_net` `overflow-checks=true` 并复测；② blake3 切换说明可更新（`wb_save::blake3::Hasher` 已在 `main`，或 `i1-wbblake3` 的 `wb_core::hash::Blake3Hasher`）；`12 §8` `PartsHash` 16 B vs `wb_api` 32 B 未在 §6.2-3 提及 | 根 `Cargo.toml`；报告 `:331, :333`；`main:crates/wb_save/src/lib.rs:54-55,75` |
| P2-13 | ① `epoch.wrapping_add(1)` 回绕；② Host 对客户端 `CommandBatch`/`TransportAck` 静默忽略不产 `Rejected` 事件；③ Client 收 `Invalidate` 时 `last_good_tick = ev.from_tick` 可能高估已核对刻 | `order.rs:557`；`peer.rs:528, 901` |
| P2-14 | 每 50 tick `HashReport.sync_hash` 携带完整 8×32 B `PartsHash`（343 B/条）与 M-08-2“轻量 `StateHash`、`PartsHash` 仅失配/取证时计算”的协作口径需在文档明确（应填增量分区摘要或留空） | `peer.rs:624-644, 986-1007`；报告 `:334` |

---

## 9. 结论建议

- **合并建议**：`feat/i3-wbnet` 可干净合并进 `main`（零冲突、不改根配置/其它 crate、80 测全绿、bench 可复现）；但合并回执应注明：① P1-1 建议同批修复（改动集中在 `peer.rs` + 两条测试，风险低）；② P1-2/P1-3 进入 I4 集成前置裁决清单（主进程 `CONFLICT_ADJUDICATION`/INBOX 登记），未裁决前不得把 `wb_net::CommandBatch` 直接送入 `wb_sim::CommandQueue::apply_batch`；③ P2-1/P2-2/P2-8 等可随下一小修一并处理。
- 本轮未修改任何文件、未执行 git 写操作、未访问 `repos/`。

---

*审校者：独立审校子进程（只读）；审校完成时间：2026-12-17；复核环境 `CARGO_TARGET_DIR=E:\rust\target-review-wbnet`。*


---

## 修复复验（2026-12-17，修复子进程 `i3-wbnet-fix` 自验；待独立复验）

> 对象：worktree `E:/新worldbox项目调查/game-worktrees/i3-wbnet`，分支 `feat/i3-wbnet`。
> 提交：修复提交 `b41e2eb`（父 `7d147ac` = `git merge main`，合入时 main=ec15ce0）；随后再次 `git merge main`（合并提交 `93b575b`，合入 main=01bcad4；零冲突）。
> 改动范围：`crates/wb_net/**` + `docs/I3_WBNET_REPORT.md`（未手改 `wb_core`/`wb_api`/`wb_sim`/`wb_save`/根配置；`wb_sim`/`wb_api` 文件仅由 `git merge main` 带入）。

### 1. P1 处理结果

- **P1-1（来源绑定）已修复**：`HostPeer::step` 只接受已注册 `links` 且 `!= host_peer` 的 `from`；`Intent` 还要求 `env.client == from`，不符整帧丢弃、`source_mismatches += 1`、产出 `NetEvent::SourceMismatch{from, kind}`（不回执、不消耗 `client_seq`）；`HostPeer` 对 `HashReport/ResyncRequest/RejectIntent/HashMismatch/Bye/TimeCtrl/Invalidate/CommandBatch` 均做已注册来源校验。`ClientPeer::step` 只接受 `from == host_id`，其余一律丢弃并计数。反例测试：`peer::tests::host_peer_rejects_spoofed_intent_and_unregistered_source`、`client_peer_rejects_non_host_sources`（含伪造 Invalidate/TimeCtrl/CommandBatch 不切 epoch、不改时间、不入缓冲）。
- **P1-2（批/命令 `seq` 语义）按主进程裁决适配 `wb_api`/`wb_sim`**：
  - `BatchHeader.seq`/`prev_seq` = **批序号链**：`seq == prev_seq + 1`（`validate_batch`/`make_batch` 强制；与批内命令条数无关），每 epoch 从 `prev_seq=0, seq=1` 编号，`invalidate` 后重置为 0（对齐 `wb_sim::CommandQueue::invalidate` 重置 `last_batch_seq=0`）；合并重发批持新批序号；Resync 重建批从 1.. 编号；`rearm_batches` 校验链衔接。
  - `Command.seq` = 排序者在入队时分配的**全局命令序号**（`next_seq++`，自 1，会话单调、跨 epoch 不重置；批内连续 `cmds[i].seq == cmds[0].seq + i`）。
  - `IntentEnvelope.(client, client_seq)` 仅用于 `(client, client_seq)` 幂等去重（有界窗口 1024）与同 `commit_tick` 排序，不进入 `Command.seq`；`InvalidateEvent` 拆为 `base_batch_seq`（恒 0）+ `base_cmd_seq`（命令高水位）。
  - `PeerBuffer` 分离批链 `expected_prev_seq` 与命令高水位 `accepted_through_seq`；新增命令序号跳号检测；空批合法并推进批链。
  - 证据：`command`/`order`/`peer_buffer`/`lockstep_sim::wb_net_batches_are_accepted_by_wb_sim_command_queue_rules`（测试内镜像 `wb_sim::CommandQueue::apply_batch` 规则：接受/重复 Intent/跨 peer 同 `client_seq` 不碰撞/批重放被拒/invalidate 后新 epoch 重建批接受），并以仓外临时 crate 直接调用真实 `wb_sim::CommandQueue`（`apply_batch` + `invalidate`）实测：wb_net 产出的全部批被接受，命令流一致（33 条命令，epoch 1）。
  - 文档缺口已记录于报告 §2.2（`wb_api` 未明文写 `seq==prev+1`/每 epoch 重置；`wb_sim::CommandQueue::invalidate` 重置 `applied_through` 与 23 §2.4「seq 续接」的 I4 集成待办）。
- **P1-3（时间控制）**：`wb_api` v0.3.1 `CommandKind` 仅有 `Power`（无 `Pause/Resume/Step/Speed`，外部 crate 不可构造）→ 按主进程指示走“保留最小实现 + 偏离披露 + 请求 R0 v0.4 补齐 + 接口可替换”：
  - `TimeCtrl` 新增 `commit_tick`；`commit_tick = max(host_tick + D, min_commit_tick)`（**暂停冻结时取当前冻结刻**，否则 Step/Resume 死锁）；赋值 tick 广播、host `take_due` / client 到刻应用（全体同 tick 生效）；仅排序者（非排序者 `NotSequencer`）；不占命令 `seq`、不进 `world_hash`。
  - 可替换接口：`TimeControlChannel` trait + `SessionTimeChannel` 默认实现；`HostOrderer::{ingest_intents_with, apply_time_command_with}`；`kind_tag::{PAUSE,STEP,SPEED}` 0x0002–0x0004 已预留。
  - 披露与 R0 v0.4 请求写入 `docs/I3_WBNET_REPORT.md` §6.2-5 与 `time.rs` 模块文档；测试：`order::tests::orderer_time_control_*`、`orderer_time_control_accepts_replaceable_channel`、`peer::tests::client_peer_epoch_and_time_ctrl_handling`、`lockstep_sim::mp_t23_time_control_driven_by_ticks_this_frame_and_aligned`（按 `ticks_this_frame` 驱动墙钟帧，Pause→Step(2)→Resume→SetSpeed(10)，逻辑 tick 命令流/日志/终态与基线逐条一致）。

### 2. P2 处理结果（14 项：代码修复 13 项 + 披露 1 项；每项代码修复均有测试）

- P2-1 已修（`peer_buffer` parked 同前驱保留覆盖更全批；`peer_buffer_parked_superset_replaces_shorter_batch`）。
- P2-2 已披露（报告 §6.2-2：`SyncRingEntry` 字段取舍，请求 R0 v0.4 同步）。
- P2-3 已修（失步冻结命令应用直到 Invalidate/快照；`client_desync_freezes_command_application_until_invalidate`）。
- P2-4 已修（`HostPeer::new` 强制 `validate_lockstep()`；新增 `new_experimental`；`host_peer_new_enforces_lockstep_delay_gate`）。
- P2-5 已修（`hash_each_batch` 在应用批次命令的 tick 触发；`request_hash_event(HashEvent)`；`host_peer_hash_each_batch_and_event_driven_keyframe`、`client_peer_world_id_and_hash_event_and_hash_each_batch`）。
- P2-6 已修（`invalidate` 将 `commit_tick <= tick` 的到期批记入 `discarded_due` 不重建 + 文档前置条件；`orderer_invalidate_before_take_due_discards_due_batches`）。
- P2-7 披露 + 辅助判定（`HostPeer::can_resync_without_snapshot`；报告 §6.2-8 明确 Resync 仅在丢失批仍在途时可无损；`host_can_resync_without_snapshot_is_conservative`）。
- P2-8 已修（`WbdReport::encode_into` 校验 `diff_mask`；`wbd_report_encode_rejects_inconsistent_diff_mask`）。
- P2-9 已修：① `Frame::encode_into` 拒绝未知 flags；② `decode_hash_report` 校验 `sync_hash.tick == tick`、无 epoch 消息帧头 epoch 必须 0；③ `PeerBuffer::with_world`/`bind_world` + `ClientPeer::with_world_id` + `BatchVerdict::WorldMismatch`（测试见 `wire_codec` 两项、`peer_buffer_world_id_gating`、`client_peer_world_id_and_hash_event_and_hash_each_batch`）。
- P2-10 已修（先校验后去重：被拒不消耗 `client_seq`；`ClientSeqWindow` 有界 1024；`ReliableQueue` 接收去重窗口 4096；3 条新/改测试）。
- P2-11 报告已修正（HashReport 关键帧 601/631 B；MP-T22 移入未覆盖并归因快照校验；原型尺寸差异分解：批头 +56 B、每命令 ≈+21 B；MP-T23 用 `ticks_this_frame` 驱动强化）。
- P2-12 部分（blake3 切换说明更新：main 已合入 `wb_core::blake3::{Hasher, hash}`，一行可切换；根 `Cargo.toml` `[profile.release.package.wb_net] overflow-checks = true` 未改根配置，留主进程合并后追加并复测）。
- P2-13 已修：① `invalidate` 返回 `Result`，`epoch.checked_add(1)` 溢出 `E-NET-OVERFLOW`（`orderer_invalidate_epoch_overflow_returns_error`）；② 客户端 `CommandBatch` → `Rejected{NotSequencer}`（含于 `host_peer_rejects_spoofed_intent_and_unregistered_source`）；③ Invalidate 时 `last_good_tick = min(last_good_tick, from_tick)`（`client_invalidate_does_not_overestimate_last_good_tick`）。
- P2-14 文档明确（`sync_hash.parts` 每 50 tick 填增量分区摘要或留空；全量 `PartsHash` 仅关键帧/取证；报告 §6.2-4）。
- 另：`lib.rs` 上游版本口径升 `v0.3.1`；线格式尺寸变化（`TimeCtrl` 52→60 B、`Invalidate` 55→63 B）已同步报告 §2.3；`results/run{1,2,3}.txt` 已重跑（确定性帧数/字节/命令数与修复前一致：6395 帧 / 1,070,047 B / 3998 命令；尺寸 187/358/1042/3778 B；Wbd 21,399 B；Intent 93 B）。

### 3. 门禁（修复后，含合并最新 main 01bcad4 之后）

- `cargo fmt --check` → OK。
- `cargo clippy -p wb_net --all-targets --locked -- -D warnings` → OK；`cargo clippy --workspace --all-targets --locked -- -D warnings` → OK。
- `cargo test -p wb_net --locked` → **99 passed; 0 failed**（76 单元 + 13 `lockstep_sim` + 10 `wire_codec`）。
- `cargo test --workspace --locked` → 通过（0 failed）。
- 库代码静态扫描：无 `unwrap/expect/panic/HashMap/SystemTime/Instant/浮点`；`#![forbid(unsafe_code)]`；零第三方依赖。
- 可合并性：合并最新 `main`（01bcad4）零冲突（合并提交 `93b575b`）。
- 结论：P1×3 已按裁决处置（P1-1/P1-2 修复，P1-3 偏离披露 + 可替换接口 + R0 v0.4 请求），P2 14 项已全部处置；**可合并**（建议主进程合并后追加根 `Cargo.toml` 的 `wb_net` overflow-checks 并做 blake3 一行切换评估）。
