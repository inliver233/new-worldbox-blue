# I1 wb_api 实现审校摘要（cefa38b）

结论：**有条件通过**；总评 **8.8/10**；**P0×0、P1×2、P2×14**。详版 `synthesis/qa/impl-review-i1-wbapi.md`。

复核：worktree 内 `fmt --check`、`clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 全绿（`wb_core` 102 单测＋4 doctest；`wb_api` 12 单测＋1 集成）；独立 Python 复算 `derive_seed`/`stream`/`due` 向量逐位吻合；独立 Rust 探针 57 项 `size_of` 与报告 §5 一致；零第三方依赖、`forbid(unsafe_code)`、库代码无 unwrap/IO/HashMap/`seed^sys` 残留。**73 个核心 SystemId、69 条 DEFAULT_FREQ_SPECS、`due` 公式、5 参数 `derive_seed`/`stream`（`salt u64`、无 `seed^sys` 混叠）、`Pcg32::from_state`、`PermId`/12 域 ID/`Handle{idx,r#gen}` 8 B/`OrderKey`、wb_api TYPE-01..22/32/33 逐项对齐 R0 v0.2；混叠测试 `(135,raw4)` vs `(134,raw5)` 有效。**

- **P1-1**：盘上权威已升 `CONTRACTS-R0.md` **v0.3**（19:35，§2.3/`R0-DEC-19`），`FreqSpec` 新增 `sym: &'static str` 与 `enabled: bool`（`EVO`/`INTEGRATE` 显式 `false`）；实现仍为 v0.2 六字段（`sys.rs:131-145,494-662`，`size_report.rs:40`）。修法：补 2 字段、69 条填 `sym`/`enabled`、更新逐行测试与尺寸断言（约 56 B）及报告。
- **P1-2**：`Cell`/`ChunkCoord` 派生 `Ord` 为 x 优先（列主序，`wb_api/src/ids.rs:115-162`、`lib.rs:318-320`），与 R0 `SYS-008E` 的 `cell_rowmajor` 及 `ID-04`“格子按行列”不符，且 `view.rs:226` 文档写 `(y,x)`。修法：改为行主序 `Ord` 或移除并显式 `rowmajor_key()`，同步测试/注释。
- **主要 P2**：`RealmId/SettlementId(u64)` vs `TerrainView.owner:u32` 宽度口径；`SCRIPT.phase()`=`None` vs 表“1/4/6”；`SlotKey`↔`Handle` 未统一；`OrderKey` 公开字段可绕过 id=0；合并后 `ARCHITECTURE.md` 计数（53/71→74 行核心 73）；`Digest32` 与内容 ID 等未登记 R0；占位 API（`SmallVec→Vec`、`SaveError`、`apply/read_section` 等）在 I2–I4 前裁决；`splitmix64=mix64` 确认（O-02）。

open 20 项：无阻塞合并缺陷；O-01→P1-1、O-17 为合并程序项；O-02/04/05/06/07/11/12/13/16 须在 I2–I4 消费前裁决；其余可接受 TODO。

可合并性：仅 `crates/wb_core/src/lib.rs` 与 `fix/i0-contract` 重叠（保留 i1 的示例/re-export＋fix 的 slotmap 描述）；`feat/i1-wbworld` 等仅改 `crates/wb_world/**` 无文件冲突。建议顺序：`fix/i0-contract` → `feat/i1-wbapi` → `feat/i1-wbworld`；合并后更新 `ARCHITECTURE.md:213-214` 并重跑门禁。
