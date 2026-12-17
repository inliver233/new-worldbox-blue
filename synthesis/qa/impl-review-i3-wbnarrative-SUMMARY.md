# I3 wb_narrative 审校摘要（3d7b3cf）

结论：**有条件通过**；总评 **7.5/10**；**P0×0、P1×4、P2×14**。详版 `synthesis/qa/impl-review-i3-wbnarrative.md`。

复核：worktree `fmt --check`、`clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 全绿；`wb_narrative` **24 单测+52 集成=76** 全过；零第三方依赖（`cargo tree` 仅路径依赖）、`forbid(unsafe_code)`、库内无墙钟/浮点/HashMap/线程/网络；重跑 release bench 同量级（[1]10.67µs、[2]2.94µs、[3]12.56µs、[4]162.1ms、[4b]312.4ms）；报告表值与 `run1..3.txt` 逐项吻合、中位计算正确、caveat 诚实。仅改 `crates/wb_narrative/**` + `docs/I3_WBNARRATIVE_REPORT.md`，根 Cargo 未改，无越界/误拼目录残留。6 任务、最小 JSON、`effects_enabled` 默认关 + 指令位拒绝、10 模板 + `StubNarrator`、录制键 7 域（`schema_hash`/值长度前缀已列 open）、回放逐字节一致 + miss fail-closed、模式 fail-closed、熔断/半开/预算通知一次、候选 ≤20、只读投影、`NotHashed` 标记均通过。

- **P1-1**：`LlmTaskKind` 判别值 `NameSuggest=4,LoreRewrite=5` 与 24 章 §2.3 草案（`LoreRewrite=4,NameSuggest=5`）相反（types.rs:23-36）。
- **P1-2**：`NarrativeRecord` 多出 `proposal_ref`/`facts_hash`（超出 R0 SAVE-21 九字段“不加不减”；types.rs:351-376），`locale` 为 String 非 LocaleId，报告 §10 未列偏差。
- **P1-3**：`ExternalInput` 实为录制行形态（types.rs:555-582），缺 R0 SAVE-22 的 `seq/kind/prompt_hash/body`，未披露字段集冲突。
- **P1-4**：预算只在重试循环前 `charge()` 一次（gateway.rs:959-974），重试 1–2 次不扣额度，`max_calls=400` 可放大到 ≤1200 次调用，违 24 §6.3“任何 provider 调用前扣减/重试计费”。

P2 重点：LoreRewrite 模板嵌入候选显示名可被禁词拒致 fallback 不完备（provider.rs:447-450+schema.rs:512）；裁决拒绝后重试当前提案违蓝图“不重试”（gateway.rs:1006-1011）；`test_mode` 调用注入 provider（provider_calls=6）而非零调用；缺 feedback/RejectHint≤3、migrate_narrative、SanitizeWarning、ChronicleBrief/NarrativeMeta、prompt 渲染/双 System 隔离、parse_with_repair 且未列 open；LoreRewrite 无 chunk 等长/ID 集合匹配；`domestic_events` 可选；engine 二次钳制经 adjudicate 不可达；`KeyBuilder::field` 两个 expect panic；无 NFC、候选硬截断、Recording 无 JSONL 读取器；单线程网关（测试为交错非并发）；测试/网络扫描缺口；报告 open 补全；基准共享机波动。

可合并性 **PASS**：`git merge-tree main HEAD` 干净，冲突文件无；`main` 仅动 `Cargo.lock/wb_path/wb_save/wb_world/docs`，`wb_api/wb_core` 未变。建议合并前/紧随补丁修 P1-1、P1-4（各数行），P1-2/P1-3 迁侧车或在报告 §10+INBOX 登记待 R2/R0 裁决，并补 §10 open 与 P2-1；合并后可用 `main` 已落盘的 `wb_save::blake3::hash` 替换 `digest32` 占位并重录金样/复测基准（影响录制键与存档哈希互认）。
