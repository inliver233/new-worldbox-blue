# I3 wb_net 审校摘要（8dea2c6）

结论：**有条件通过**；8.6/10；**P0×0、P1×3、P2×14**。详版 `synthesis/qa/impl-review-i3-wbnet.md`。

复核：fmt / clippy（-p wb_net 与 --workspace `-D warnings`）/ test 全绿（59 单元 + 11 lockstep + 10 wire_codec = 80 测）；release bench 复跑尺寸/帧数/字节逐字节一致、耗时同量级（PeerBuffer 0.071µs/tick、两 peer 10k tick 21.3ms/107B/tick、Wbd 21399B 66.6/67.2µs、SyncRing 0.40–1.30ns）；零第三方依赖、`forbid(unsafe_code)`、库代码无 unwrap/panic/HashMap/浮点/墙钟；`merge-tree main feat/i3-wbnet` 零冲突（main 自 b210788 未触碰 wb_net/根 Cargo.toml/Cargo.lock 重叠行）。

P1-1（未披露）：消息来源 `from` 未绑定——Host 不校验 `from==env.client`/已注册（peer.rs:480-530,577-596；order.rs:393-410），可冒用他方 client_id 抢 client_seq；Client 不校验 `from==host_id`（peer.rs:865-939），任意端可伪造 Invalidate/CommandBatch。修法：加来源校验 + 两条反例测试。
P1-2（已披露 open）：批 seq 语义冲突——wb_net `head.seq=prev_seq+cmds.len()`（累计命令 seq）vs `wb_api::BatchHeader` 注释“批序号”与 main `wb_sim::CommandQueue::apply_batch` 的 `head.seq==prev_seq+1`（command.rs:14-18,233-303；main wb_sim command.rs:319-345）；I4 集成硬阻塞，需主进程裁决统一一侧。
P1-3（已披露）：时间控制走 `PlayerOp::Time`+`TimeCtrl` 立即生效、不占 seq、不进命令日志（order.rs:426-458；peer.rs:563-576,885-893），偏离 23 §2.2/§2.5 与 12 §5.3/§10.1 的 `Command+commit_tick` 路径；需主进程确认或改回 `CommandKind::{Pause,Step,Speed}`。

主要 P2：① PeerBuffer 暂存去重仅按 prev_seq，同 prev_seq 更长的合并重发批被丢（peer_buffer.rs:358-364）；② SyncRingEntry 字段与 23 §2.3/12 §10.3/原型不同且报告未列（hash.rs:343-364）；③ 失步“冻结命令应用”未实现且与 peer.rs:19-20 文档/23 §2.3 矛盾（peer.rs:969-978）；④ HostPeer::new 未强制 `D∈1..=4`（peer.rs:298-320）；⑤ hash_each_batch/due_on_event 未接入驱动（peer.rs:619,981）；⑥ invalidate 须在 step(now) 后调用未文档化（order.rs:556-583）；⑦ Resync 仅丢失批仍在 pending 时可恢复，已到刻丢失会循环待快照（order.rs:563-570）；⑧ WbdReport encode 不校验 diff_mask（wbd.rs:129-183）；⑨ Frame encode 不拒未知 flags、sync_hash.tick 未校验、world_id 未门控；⑩ 去重先于负载校验、seen 集合无上限；⑪ 报告口径：HashReport 关键帧 601/631B（写 602/632）、MP-T22 覆盖标注错位（实为快照校验）、原型尺寸差异解释不完整（批头 +56B、每命令 ~+21B 因 PowerOp 34B vs SetCell 5B；“原型定宽 u64 少”不成立）、MP-T23 测试弱；⑫ overflow-checks 未加；blake3 可立即用 main `wb_save::blake3::Hasher` 或待 `i1-wbblake3` 的 `wb_core::hash::Blake3Hasher`；⑬ epoch.wrapping_add、Host 忽略客户端 CommandBatch 无事件；⑭ 每 50 tick sync_hash 带全量 PartsHash 需明确只填增量/留空。

可合并性 PASS：零冲突可直接合并；建议同批修 P1-1（小改）；P1-2/P1-3 入 I4 前置裁决清单（未裁决前 wb_net 批不得送 wb_sim 队列）；合并后加 `[profile.release.package.wb_net] overflow-checks = true` 并复测；建议顺序 `feat/i3-wbnet` →（可选）`feat/i1-wbblake3` → 单独一次 BLAKE3 切换提交 → `i4-*`。
