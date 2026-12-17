# I2 wb_mod 审校摘要（f16f1d5）

结论：**有条件通过**；7.8/10；**P0×0、P1×2、P2×14**。详版 `synthesis/qa/impl-review-i2-wbmod.md`。

复核：worktree 内 fmt/clippy（`--workspace --all-targets -D warnings`）/`test --workspace` 全绿（wb_mod 20+12+8+25=65；wb_core 87；wb_data 51+1 doctest）；release 基准复跑吻合（resolve 0.002/0.013/0.100 ms 与报告一致；apply 2.060/1.939/2.109、validate 0.328/0.330/0.320、hash 2.205/1.851/2.069；`content_hash` 前 16 位 4 次运行一致）。依赖仅 wb_data+serde+ron，forbid unsafe，无 HashMap/墙钟；深嵌套 RON 由 ron 递归上限拦截不崩；11 模块 7,661 行、8 类 PatchOp/When/overlay_ops/五阶段/事务启用/热重载 T0-T2/段 17/19/20 编解码均真实。open 诚实（ModSysId/DefPatchOp/目标范围/WASM/mod_data 入档/freq/性能）。

- P1-1：`extract_overlay_ops` 文本扫描 `patch.rs:1933` 顶层非 ASCII 字符处 `text[i..]` 非 char boundary **panic**（探针实测 `inside '名'`，经 `build_pack`/`overlay.rs:848` 穿透）——必须修。
- P1-2：在飞 `feat/i2-wbdata` 修复带来 3 处编译错（`Layer→TraversalLayer` patch.rs:21；`PatchRecord` 新字段 overlay.rs:1829；ron0.12 `SpannedError.span` manifest.rs:510）+ `overlay_pipeline.rs:421` 被新 `W-RULE-NO-SUBJECT-TAG` 断言失败 + `ron="0.8"` 拉入 `base64` 不在修复后 CI 白名单（探针：3 处最小适配可编译、64/65 过）。
- P2 要点：`overrides` 对非 creature/rule 报误导性 `E-DUP-ID`（overlay.rs:1248-1322）；lax 下 Merge/Relative 半应用、账本 applied=false 无 origin；基准表 3/12 数字为 run3 非 3 次中位；`ron`/`serde` 未按 TOOLCHAIN 精确锁；`data_hash`/`content_hash` 分层与 23 §3.4 公式不同未披露；段 17 缺依赖图、段 19 未知 patch 报错、解码 `with_capacity(1M)` 预分配；ModManifest 缺 signature/模板字段被 deny；Patch RON 语法/模板 §4 偏差；嵌套 When 内层不入 when_results；补丁时机早于继承（与 wbdata 新 post-resolve 语义冲突待裁决）；reload 无策略门控。

合并：与 main(1736fc8) 冲突 4 文件（`Cargo.toml`、`Cargo.lock`、`crates/wb_mod/{Cargo.toml,src/lib.rs}` add/add）。顺序：**先提交并合 wbdata P1 修复 → wbmod 适配（3 编译点 + 依赖升 ron=`0.12.3`/serde=`1.0.230` + 断言 + 重录基准 + 修 P1-1）→ 合 main**；合并树 `--locked` 测试与 deps 门禁须复核（白名单去 base64）。
