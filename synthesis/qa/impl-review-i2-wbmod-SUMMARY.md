# I2 wb_mod 审校摘要（f16f1d5）

结论：**有条件通过**；7.8/10；**P0×0、P1×2、P2×14**。详版 `synthesis/qa/impl-review-i2-wbmod.md`。

复核：worktree 内 fmt/clippy（`--workspace --all-targets -D warnings`）/`test --workspace` 全绿（wb_mod 20+12+8+25=65；wb_core 87；wb_data 51+1 doctest）；release 基准复跑吻合（resolve 0.002/0.013/0.100 ms 与报告一致；apply 2.060/1.939/2.109、validate 0.328/0.330/0.320、hash 2.205/1.851/2.069；`content_hash` 前 16 位 4 次运行一致）。依赖仅 wb_data+serde+ron，forbid unsafe，无 HashMap/墙钟；深嵌套 RON 由 ron 递归上限拦截不崩；11 模块 7,661 行、8 类 PatchOp/When/overlay_ops/五阶段/事务启用/热重载 T0-T2/段 17/19/20 编解码均真实。open 诚实（ModSysId/DefPatchOp/目标范围/WASM/mod_data 入档/freq/性能）。

- P1-1：`extract_overlay_ops` 文本扫描 `patch.rs:1933` 顶层非 ASCII 字符处 `text[i..]` 非 char boundary **panic**（探针实测 `inside '名'`，经 `build_pack`/`overlay.rs:848` 穿透）——必须修。
- P1-2：在飞 `feat/i2-wbdata` 修复带来 3 处编译错（`Layer→TraversalLayer` patch.rs:21；`PatchRecord` 新字段 overlay.rs:1829；ron0.12 `SpannedError.span` manifest.rs:510）+ `overlay_pipeline.rs:421` 被新 `W-RULE-NO-SUBJECT-TAG` 断言失败 + `ron="0.8"` 拉入 `base64` 不在修复后 CI 白名单（探针：3 处最小适配可编译、64/65 过）。
- P2 要点：`overrides` 对非 creature/rule 报误导性 `E-DUP-ID`（overlay.rs:1248-1322）；lax 下 Merge/Relative 半应用、账本 applied=false 无 origin；基准表 3/12 数字为 run3 非 3 次中位；`ron`/`serde` 未按 TOOLCHAIN 精确锁；`data_hash`/`content_hash` 分层与 23 §3.4 公式不同未披露；段 17 缺依赖图、段 19 未知 patch 报错、解码 `with_capacity(1M)` 预分配；ModManifest 缺 signature/模板字段被 deny；Patch RON 语法/模板 §4 偏差；嵌套 When 内层不入 when_results；补丁时机早于继承（与 wbdata 新 post-resolve 语义冲突待裁决）；reload 无策略门控。

合并：与 main(1736fc8) 冲突 4 文件（`Cargo.toml`、`Cargo.lock`、`crates/wb_mod/{Cargo.toml,src/lib.rs}` add/add）。顺序：**先提交并合 wbdata P1 修复 → wbmod 适配（3 编译点 + 依赖升 ron=`0.12.3`/serde=`1.0.230` + 断言 + 重录基准 + 修 P1-1）→ 合 main**；合并树 `--locked` 测试与 deps 门禁须复核（白名单去 base64）。

## 复验结论（`review-i2-wbmod-recheck`，对象 `1c89032` = `53094d3` 修复 + 合并 main `7ccccd7`）

**通过（可合并）**；P1 **2/2 闭合**；P2 **12/14 已修/处置**（P2-5/7 兼披露），**P2-8/P2-10 合理披露**；残留仅 P3 文档/接口小项。详版 `impl-review-i2-wbmod.md` §7。

- 逐条：P1-1 字节切片 `b[i..].starts_with(b"overlay_ops")` + 中文/emoji/畸形 RON 回归（直调+`build_pack`）通过，其余 `&str` 切片均在 ASCII 边界；P1-2 `TraversalLayer`/`span.end`/`PatchRecord{source_mod, content_hash}` 适配、`serde="=1.0.230"`/`ron="=0.12.3"`、lock 无 base64、闭包 17 包全在白名单、断言改 `err.errors()==3` 且全 `E-PATCH-*`；P2-1 overrides 全 6 类原位替换（biome 测试）；P2-2 tmp 副本原子提交（lax Merge 断言 hp 65/applied=false/origin none）；P2-3 12/12 中位数复核正确、content_hash `816ec044c4c264ac`/`12730f701a7008b8`/`1bb376be59898f6e` 复跑一致；P2-6 段 17 依赖图、段 19 Unknown+raw_op_kind、decode 不预分配、重复键报错、累计 64 MiB；P2-9 嵌套 When 全记录；P2-11 块注释；P2-12 Kahn；P2-13 ReloadPolicy+策略门控测试（残留：`#[default]` 在 SafeFields 与 23 默认 NewWorldOnly/文档不符）；P2-14 65→73 无删测。
- 门禁：fmt ✅、clippy `--workspace --all-targets --locked -D warnings` ✅、`test --workspace --locked` ✅；`wb_mod` 73（21+30+13+9）、`wb_data` 64+1 doctest；bench 复跑 `content_hash` 与报告一致（绝对计时因负载偏高）。
- 合并：`1c89032` 保留双方（wb_mod==53094d3，wb_data==e2a95d6，Cargo.lock 合并 main 的 wb_save→wb_world 与 wb_mod ron/serde/wb_data）；与当前 main（4122a55→d422a0c）merge-tree 仅 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 1 处文档冲突（分支 §5 vs main §7，保留两节），合并树临时 worktree 的 check/clippy/test/fmt/deps 模拟全过。
- 残留 P3：ReloadPolicy 默认值/文档不一致；报告 §0 计数与 P2-7 披露小笔误；`encode_mods_section` 需调用方备 deps 图（无 `DataPack` 访问器）、`ModsSection` 未重导出、段 17 `CODEC_VERSION` 仍 1；段 20 累计 64 MiB 整段上限偏严（23 为单 Mod 64 MiB）；P2-10/P2-5 待主进程裁决。
- 建议：`main` ← `feat/i2-wbmod`（`1c89032`），解决 1 处文档冲突后合并；复验临时 worktree 已清理，未改分支。
