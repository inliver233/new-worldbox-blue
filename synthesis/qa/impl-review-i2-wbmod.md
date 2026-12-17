# I2 实现审校报告：`wb_mod` Mod 层（task `i2-wbmod`，commit `f16f1d5`，分支 `feat/i2-wbmod`，基于 `feat/i2-wbdata` `5c713d1`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i2-wbmod`，分支 `feat/i2-wbmod`，commit `f16f1d5`（`impl(I2): wb_mod manifest/deps plan, 5-stage overlay, 8 PatchOps, transactional enable, mod_data codec + benches`，父 `5c713d1`）。`git diff --stat 5c713d1..f16f1d5`：24 文件 / +9,522 —— `Cargo.toml`（+1 行 `crates/wb_mod` 成员）、`Cargo.lock`（+9 行）、`crates/wb_mod/{Cargo.toml, src/**（11 模块，7,661 行含内联单测）, tests/**（4 文件 1,455 行）, examples/bench_wbmod.rs, results/run{1,2,3}.txt}`、`docs/I2_WBMOD_REPORT.md`（193 行）。未触碰 `wb_data`/其他 crate。
> 权威依据：`CONTRACTS-R0.md` v0.3.1 §3.1 `C-03/CRATE-07`、`C-02/SYS-8000`、`C-03/SAVE-17/19/20`、§6（v0.3.1 对 mod 相关行无改动）；R1 第 23 章 §3（`ModManifest`/`ModEnablePlan`/overlay 五阶段/继承 last-wins/8 类 `PatchOp`/`When`/热重载三档/§6 版本与段 17/19/20）、fusion-notes §D/§F/§H；`game/docs/{MODDING_TEMPLATE,TESTING,DEV_STANDARDS}.md`；`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1、`synthesis/qa/impl-review-i2-wbdata.md`、`SHARED_CONTEXT.md` §11 M-08-3/M-08-6/M-05。
> 审校方式：只读审查全部 `wb_mod` 源码/测试/报告/基准与 diff；**未修改 game 仓库任何文件、未做 git 写、未访问 `repos/`**；在 worktree 内以 `CARGO_TARGET_DIR=E:\rust\target-review-wbmod` 独立运行 fmt/clippy/test/bench；另在仓库外临时副本（`E:\rust\probe-wbmod*`，审后已删）构造只读探针验证 panic/半应用/覆盖/预分配/深嵌套，并把 `f16f1d5` 的 `wb_mod` 对 `feat/i2-wbdata` **在飞 P1 修复（未提交工作区）**做编译/测试探针。

---

## 0. 结论与评分

**有条件通过**；总评 **7.8 / 10**；**P0×0、P1×2、P2×14**。
- **P1-1（必须修）**：`extract_overlay_ops` 的文本扫描器对顶层非 ASCII 字符切片越界 **panic**（`patch.rs:1933`，实测 `start byte index 22 is not a char boundary; it is inside '名'`），且可经 `build_pack`/`prepare_overlay` 被恶意/误写 RON 触发，违反「无 panic 路径（恶意 RON）」。
- **P1-2（合并阻塞/依赖适配）**：`feat/i2-wbdata` 正在进行的 P1 修复已引入 **3 处编译级 API 变化**（`Layer→TraversalLayer`、`PatchRecord` 新增 2 字段、ron 0.8→0.12.3 `SpannedError.position→span.end`）与 **1 处测试失败**（新增 `W-RULE-NO-SUBJECT-TAG` 警告使 `overlay_pipeline.rs:421` 断言失败），且 `ron="0.8"` 拉入的 `base64` 不在修复后的 CI 第三方白名单内。均已在临时副本实测复现（3 处最小改动即可编译，全部 65 测试中 64 过；1 处断言需放宽）。

核心结论：`wb_mod` 是一份**真实、完整度高的工程实现**，不是空壳——11 模块 7,661 行；`#![forbid(unsafe_code)]`、无 `HashMap`/`Instant`/`SystemTime`、全部 `BTreeMap`/`BTreeSet`/排序 `Vec`；`ModManifest`/`ModId`/`mod.ron`（`implicit_some`+`deny_unknown_fields`）、三色 DFS 依赖闭包/环路径/版本范围/互斥/可选依赖/拓扑分层/`load_after` 软约束、连续 `SystemId`（`0x8000+rank`）、`ModEnablePlan` + 事务式 `ModEnablePlan` 提交/失败回滚、五阶段 overlay（Register→Load→Patch→Finalize→Hash）、8 类 `PatchOp` + 8 种 `When` 条件 + `overlay_ops` 文本提取、多父 last-wins 经 `wb_data::resolve_creatures`、六层哈希、`ModData`/`ModPin`/段 17/19/20 字节编解码、热重载 T0/T1/T2 原子换包均为真实实现；**65 测试全绿**（20 单元 + 25 overlay_pipeline + 12 deps_plan + 8 manager_reload），fmt/clippy/test 独立复核全过；基准数字在我的复核运行中与 `results/run*.txt` 区间一致且 `content_hash` 前 16 位跨 4 次运行逐字节确定。主要问题集中在：**一个可触发的非 UTF-8 边界 panic**、**对 `feat/i2-wbdata` 在飞修复的适配缺口**、**`overrides` 仅对 creature/rule 生效（其余类型报误导性 `E-DUP-ID`）**、**lax 模式下 Merge/Relative 半应用**、**基准表 3/12 数字非所声称的 3 次中位**、**哈希分层公式与 23 章 §3.4 公式不一致且未标注**、以及若干与 23 章/`MODDING_TEMPLATE` 的语法/类型形状偏差。

| 检查项 | 结论 | 摘要 |
|---|---|---|
| 1. 与 23 章 / R0 `CRATE-07` 一致性 | **PARTIAL** | 清单/依赖/事务启用/五阶段/8 类 PatchOp/When/last-wins/`overlay_ops`/热重载三档/SystemId/命名空间诊断**主体对齐**；偏差：哈希分层公式（P2-5）、段 17 缺依赖图/段 19 不保留未知 patch（P2-6）、类型形状/模板字段（P2-7）、Patch RON 语法与 23 示例/模板 §4 不一致（P2-8）、`overrides` 非 creature/rule 失效（P2-1）、补丁-继承时机限制（P2-10，报告已披露大部分）、`When` 嵌套记录缺失（P2-9）；WASM deferred ✅ |
| 2. 依赖边界 / 健壮性 | **PARTIAL** | 依赖仅 `wb_data`+`serde`+`ron`（`cargo tree` 实测，无 `wb_sim`/`bevy`/`wb_core`；`#![forbid(unsafe_code)]`；无 HashMap/墙钟）✅；**P1-1 可达 panic**（非 char boundary）；深嵌套 RON 由 ron 递归上限拦截为 `E-PARSE-PATCH`（实测 depth 20,000 → Err，不崩）✅；段解码有界但 `Vec::with_capacity(n)` 预先按声明值分配（P2-6）；`ron="0.8"`/`serde="1"` 未按 TOOLCHAIN 精确锁（P2-4） |
| 3. 测试质量 + 报告诚实性 | **PASS（含 P2）** | 65 测试覆盖正/反/边界/事务回滚/last-wins/8 类 PatchOp/When 全条件/热重载失败回滚/mod_data round-trip/冲突诊断/空 mod/确定性；缺非 ASCII/overrides-非生物/lax-半应用/嵌套 When 回归（P2-14），`t1_patch_remove_list_clear_and_when_kind` 近空断言（P2-2 附）；open 诚实（ModSysId/DefPatchOp/目标范围/WASM/mod_data 入档/freq/性能 7 项如实）；**未披露**：panic、overrides 缺陷、基准中位口径、哈希公式偏差、模板语法偏差（P2-3/5/7/8） |
| 4. 基准复核 | **PARTIAL** | 复现性 ✅（我的 release 运行：resolve 0.002/0.013/0.100 ms 与报告逐一相同；apply 2.060/1.939/2.109、validate 0.328/0.330/0.320、hash 2.205/1.851/2.069，均在 run1–3 区间；`content_hash` 前 16 位 `e4335aea6df30e0f`/`5a30909d1735bfa4`/`021739e31349e2ab` 四次运行一致）；但报告 §11 标题称「3 次进程运行中位」，**12 个数中 3 个实为 run3/最小值**（P2-3） |
| 5. 依赖风险 / 合并 | **FAIL→需适配后 PASS** | 见 §4：4 个冲突文件（`Cargo.lock`、`Cargo.toml`、`crates/wb_mod/Cargo.toml`、`crates/wb_mod/src/lib.rs`，后两者 main 桩 vs 新实现 add/add）；对在飞 `wb_data` 修复 3 处编译错误 + 1 处测试断言失败 + `base64` 白名单缺口；建议顺序 `fix wbdata P1 → merge wbdata → 适配 wbmod（含 P1-1）→ merge wbmod` |
| 6. 独立门禁复核 | **PASS** | 见 §1 |
| 7. 可合并性 | **PARTIAL** | 自动合并冲突 4 文件（可解，保留 main 成员/配置 + 分支 `wb_mod` 实现）；合并后 CI `deps` 门禁依赖 wb_data 在飞 CI 白名单更新且须去 `base64` |

---

## 1. 独立复核记录

环境：`rustc 1.100.1`；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-wbmod`（未写 C 盘）；worktree `git status` 干净。

| 命令（worktree 内） | 结果 |
|---|---|
| `cargo fmt --all -- --check` | ✅ exit 0 |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | ✅ exit 0（15.8 s；workspace 全 crate，含 `wb_mod` 的 lib/tests/examples） |
| `cargo test --workspace --offline` | ✅ exit 0：`wb_mod` 单元 **20** + `deps_plan` **12** + `manager_reload` **8** + `overlay_pipeline` **25** = **65**；`wb_core` 87 + 4 doctest；`wb_data` 17+6+7+6+15=51 + 1 doctest；其余 workspace 桩 0；全部 0 failed |
| `cargo run -p wb_mod --release --offline --example bench_wbmod`（1 次进程） | ✅ 见下表；`base raw_defs=53 (abstract=8 concrete=45) concrete_with_variants=64 rules=29 files=67 bytes=85865` 与报告一致 |
| `cargo tree -p wb_mod -e normal --depth 1` | `ron 0.8.1`、`serde 1.0.230`、`wb_data`；传递闭包 `arrayvec base64 bitflags blake3 cfg-if constant_time_eq cpufeatures proc-macro2 quote ron serde serde_core serde_derive syn unicode-ident wb_core wb_data` |

### 基准复核（release，本次 1 次运行 vs 报告 §11 表 / `results/run{1,2,3}.txt`）

| mods | resolve 本次 / 报告 / 3-run 中位 | apply 本次 / 报告 / 3-run 中位 | validate 本次 / 报告 / 3-run 中位 | hash 本次 / 报告 / 3-run 中位 | content_hash 前 16（历次一致） |
|---:|---|---|---|---|---|
| 1 | 0.002 / 0.002 / 0.002 | 2.060 / **2.896** / 2.896 | 0.328 / 0.374 / 0.374 | 2.205 / **1.802** / **2.346** | `e4335aea6df30e0f` |
| 10 | 0.013 / 0.013 / 0.013 | 1.939 / 2.187 / 2.187 | 0.330 / 0.387 / 0.387 | 1.851 / 1.976 / 1.976 | `5a30909d1735bfa4` |
| 50 | 0.100 / 0.100 / 0.100 | 2.109 / **2.040** / **3.176** | 0.320 / 0.571 / 0.571 | 2.069 / **1.817** / **2.753** | `021739e31349e2ab` |

- 原始数据：`crates/wb_mod/results/run1.txt`（1: 0.004/3.165/0.630/3.295；10: 0.024/3.032/0.579/3.428；50: 0.189/3.857/0.616/3.298）、`run2.txt`（0.002/2.896/0.353/2.346；0.013/2.187/0.327/1.929；0.100/3.176/0.571/2.753）、`run3.txt`（0.002/2.095/0.374/1.802；0.013/1.866/0.387/1.976；0.096/2.040/0.325/1.817）。
- 结论：**数字可复现、量级合理**（resolve 线性 ~2 µs/mod；apply/validate/hash 由 base 67 文件解析+继承展开+校验+双重规范化序列化主导，Windows 背景噪声 ±40%）；`content_hash` 跨 4 次运行确定性成立。但报告所填的 1-mod `hash=1.802`、50-mod `apply=2.040`、50-mod `hash=1.817` 是 **run3 数值（即最小值）而非 3 次中位（2.346/3.176/2.753）**，与 §11 标题「3 次进程运行中位」不符（P2-3）。另 `hash` 基准不含 `finalize_overlay` 中的 `Index::build`（报告口径写「六层哈希」，无误导，但非完整 Finalize 计时）。

### 只读探针（仓库外副本 `E:\rust\probe-wbmod`，基于 `f16f1d5` 原样）

| # | 探针 | 实测输出 | 结论 |
|---|---|---|---|
| 1 | `extract_overlay_ops("CreatureDef(id: \"x\", 名称: \"y\")")` | **panic** `start byte index 22 is not a char boundary; it is inside '名' (bytes 21..24)` at `patch.rs:1933:60` | P1-1 |
| 1b | 同上经 `build_pack`（mod creature 文件含中文字段名） | **panic 穿透 `build_pack`**（`overlay.rs:848`） | P1-1 |
| 2 | 中文仅在 `//` 注释与字符串内 | 正常返回，无误匹配 | 扫描器对合法 RON 可用 |
| 3 | lax 模式 `Merge(deer, {hp:70, locomotion:{run:4.5}})` | `ok=false, hp=Some(70), ledger[0].applied=false, origin_of(hp)=None` | P2-2 半应用 |
| 4 | `overrides:["base:pine"]` + `data/biomes/pine.ron` 定义 `base:pine` | 构建 **Err** `E-DUP-ID：群系 id pine 重复定义（另一处见 biomes/10_core_biomes.ron）` | P2-1 |
| 5 | `When(true, then: When(false, then: Replace))` | 字段未改；`when_results.len()==1`（仅外层）；账本 `applied=false` | P2-9 |
| 6 | `decode_mods_section` 17 字节头声明 1,000,000 pins | `Err`，30.9 µs（`Vec::with_capacity(1_000_000)` 先于首次读取；ModPin ~120 B ⇒ ~120 MB 虚拟预留） | P2-6 |
| 7 | `parse_patch_list` 20,000 层嵌套 `When` | `Err`（diags=1），71 µs，不崩 | 深嵌套 ✅（ron 递归上限） |
| 8 | `parse_patch_list` 20,000 层嵌套 `List([` | `Err`：`RON 解析/serde 失败: Exceeded recursion limit…` | 深嵌套 ✅ |

### 对在飞 `feat/i2-wbdata` 修复的编译/测试探针（仓库外副本 `E:\rust\probe-wbmod2` = i2-wbdata 工作区未提交状态 + `f16f1d5` 的 `wb_mod`）

- 未改动直接 `cargo check -p wb_mod --lib`：**4 errors / 3 处** ——
  1. `E0432 unresolved import wb_data::schema::Layer` → `crates/wb_mod/src/patch.rs:21`（连带 700–709、1305–1310 的 `Layer::*`）；
  2. `E0609 no field position on ron::error::SpannedError` ×2 → `crates/wb_mod/src/manifest.rs:510`；
  3. `E0063 missing fields content_hash and source_mod in initializer of PatchRecord` → `crates/wb_mod/src/overlay.rs:1829-1836`。
- 在副本中做 3 处最小适配（`TraversalLayer` 改名、`e.span.end.line/col`、`PatchRecord{source_mod: Some(..), content_hash: s.patch_hash, ..}`）后：`cargo test -p wb_mod` → 单元 20 ✅、deps_plan 12 ✅、manager_reload 8 ✅、overlay_pipeline 24/25 —— **`t1_patch_unknown_target_path_and_unsupported_kind` FAILED**（`overlay_pipeline.rs:421 assert!(err.diags.iter().all(|d| d.is_error()))`；实测 diags 多了 wb_data 新告警 `W-RULE-NO-SUBJECT-TAG` ×7）。
- 另：in-flight `wb_data` 的 CI 白名单（`.github/workflows/ci.yml` `normal_third_party`）含 `arrayvec bitflags blake3 cc cfg-if constant_time_eq cpufeatures find-msvc-tools proc-macro2 quote ron rustversion serde serde_core serde_derive shlex syn typeid unicode-ident`，**不含 `base64`**；而 `wb_mod` 的 `ron="0.8"` 树含 `base64 0.21.7` ⇒ 保持 0.8 则 `deps` 门禁必失败。

---

## 2. 逐项检查

### 2.1 检查项 1：`wb_mod` 与 23 章 / R0 `CRATE-07` 一致性 — **PARTIAL**

**已对齐（✅）**：
- **模块与职责**（`src/lib.rs:43-53`；11 模块：`deps/diag/hash/manager/manifest/moddata/overlay/patch/reload/sysid/version`）与 `C-03/CRATE-07` 列出的 8 项职责一一覆盖；`#![forbid(unsafe_code)]`（`lib.rs:41`）。
- **`ModId`/`ModManifest`/`mod.ron`**：`validate_mod_id_str` `[a-z0-9_-]+(\.[a-z0-9_-]+)*` ≤64 B、保留 `base`、拒空段（`manifest.rs:24-66`）；`ModManifest` 字段 `id/name/version/api_version(RangeExpr, 默认 ^1.0)/game_version(^0.1)/data_schema/save_schema/depends/optional_depends/incompatible_with/load_after/capabilities/content_hash/trust` 与 23 §3.2 `ModManifest` 对齐并新增 `schema_version/data_version/load_order/patches/optional/overrides`（`manifest.rs:323-384`，报告 §2.1 披露）；`parse_manifest` 用 `wb_data::load::ron_options()`（`implicit_some`）+ `deny_unknown_fields` + 行列诊断（`manifest.rs:503-523`）；`data_version_or_version`、`trust` 默认 `Unverified`。
- **依赖求解 / 环 / 版本 / 拓扑序 / last-wins / SystemId**（`deps.rs`）：三色 DFS 硬依赖闭包（灰遇灰输出 `a -> b -> a` 路径，`deps.rs:160-176`）、缺失 `E-DEP-MISSING`/版本 `E-DEP-VERSION`/互斥 `E-MOD-INCOMPATIBLE`/`api_version` `E-API-VERSION`/`data_schema` `E-MOD-SCHEMA-VERSION`/`game_version` 严格 `E-GAME-VERSION` 或非严格 `W-GAME-VERSION`（`deps.rs:349-394`）、可选依赖已安装且匹配则启用否则 `optional_missing` 不阻断（`deps.rs:225-240`）、`MAX_MODS=1024`、`base.core` 内置恒 `1.0.0` 不进 `load_order`/SystemId（`deps.rs:152-157, 179-182`）；拓扑分层 `layer=1+max(dep layer)`（`deps.rs:396-423`）；层内 `(load_order.unwrap_or(0), mod_id 字节序)` + 同层 `load_after` 软拓扑（成环按基础键序补齐不报错，`deps.rs:425-440, 478-517`）；SystemId 按 `load_order` 连续 `0x8000+rank`（`sysid.rs:73-99`，`E-SYSID-EXHAUSTED`）。确定性：全部 `BTreeMap`/排序 `Vec`，`resolve` 输入顺序无关（测试 `t2_resolve_determinism_and_system_ids_contiguous`）。
- **事务式启用**：`ModEnablePlan::build` 纯图计算 + `desired_snapshot/newly_enabled/newly_disabled`（`deps.rs:99-133`）；`ModManager::enable`→`resolve_enable`→`enable_plan` 先在内存 `build_pack` 全量校验，**全部成功才提交** `enabled/plan/pack/revision+=1`，失败 `Err(BuildFailure)` 且旧状态全保留（`manager.rs:94-124`；测试 `t3_enable_transactional_rollback_on_failure` 验证旧包/哈希/启用集/计划/修订号不变）；`enable(&[])` 回 base-only；`install` 默认禁用、重复 id `E-DUP-MOD-ID`（`manager.rs:52-66`）。
- **overlay 五阶段**（`overlay.rs:617-1145, 1768-1891`）：0 Register（base 文件字典序→Mod `load_order`→路径字典序；`register_id` 重复 `E-DUP-ID`；Mod 定义 `base:` 未声明 overrides → `E-NAMESPACE`，`overlay.rs:513-559, 579-603, 739-998`）→ 1 Load（解析生物/规则/群系/神力/反应/商品/配方/原型；缺失父记录 `deferred` 排序去重，`overlay.rs:1090-1109`）→ 2 Patch（顺序 `overlay_ops`→各 Mod `patches/*.ron`（load_order→路径→声明序）→全部 `interactions/*.ron` 恒最后，`overlay.rs:1014-1088`；`When` 加载期求值并记 `when_results`；每步 `FieldOrigin` + `PatchSummary`；之后 `wb_data::resolve_creatures` 做继承/多父 last-wins/变体展开）→ 3 Finalize（`validate_all`；strict 默认错误即 `Err(BuildFailure)`，lax 返回 `ok()==false` 包，`overlay.rs:1793-1804`）→ 4 Hash/Publish（`Index::build` + 六层哈希 + `DataPack`，`overlay.rs:1806-1879`）。
- **8 类闭集 `PatchOp`**（`patch.rs:174-304`）：`Replace/Merge/Append/Prepend/Remove/RemoveList/Relative/When`（`New` 由 `content/` 顶级定义承担，不计入 8 类，符合 23/fusion-notes §D.2）；`Relative` 固定 `(base+add)×mul`，Q12 位运算 + half-away-from-zero 舍入（`patch.rs:1652-1683, 454-473`；测试 `(1.4+0.1)*1.2=1.8`、规则 weight `3277×0.5→1639`）；`Append/Prepend` 全等去重与 Prepend 保序（`patch.rs:1686-1731`）；`Remove` 无匹配 / `RemoveList` 未删项 → `W-PATCH-REMOVE-MISSING` 警告不报错（`overlay.rs:1737-1750`，测试 `t1_patch_remove_and_missing_remove_warning`）；`Replace` 默认禁跨类型、`convert:true` 仅 Int↔Q12（`patch.rs:475-510`，测试 `t1_patch_convert_and_type_mismatch_error`）；`Merge` 递归（`Map` 或点路径键）且要求字段已存在非 None（`overlay.rs:1710-1727`，测试 inherited-None 报 `E-PATCH-PATH`）；目标不存在/类型不符/路径不存在 → `E-PATCH-TARGET/E-PATCH-TYPE/E-PATCH-PATH`。
- **`When` 条件**（`patch.rs:115-139, 1829-1844`）：`HasMod`（`base.core` 恒真）、`HasTag`、`FieldEq`（列表按包含）、`GameVersion`、`CapabilityExists`、`All`（空真）、`Any`（空假）、`Not`；结果进 `when_results`→`overlay_hash`→`content_hash`（测试 `t1_patch_when_hasmod_changes_data_hash_and_overlay_hash`、`t1_patch_when_cond_variants`）。
- **多父继承 last-wins（M-08-3）**：经 `wb_data::resolve_creatures` 展开（`overlay.rs:1110-1112`）；测试 `t1_inheritance_patch_propagates_and_multi_parent_last_wins` 验证 `[tpl_grazer_base, tpl_frost(33), tpl_alt(50)] → 50` 且父补丁传播到未覆盖子定义 ✅。
- **`overlay_ops` 字段接收（M-08-6）**：`extract_overlay_ops` 从 Mod 生物定义文本提取顶层 `overlay_ops:[PatchOp...]` 并从文本剥离（`patch.rs:1854-1994`；字符串/注释/末尾字段感知；单测 `t0_extract_overlay_ops_from_creature_text`），在 Patch 阶段先于该 Mod 的 patches 应用，账本 `patch_id` 带 `#overlay_ops.<ordinal>`（`overlay.rs:1014-1038, 1334-1340`；集成测试 `t1_mod_creature_and_rule_namespace_and_overlay_ops` 含裸 local 目标回退）。作为 `wb_data::CreatureDef` 尚未有字段的过渡方案，报告 §13.2 披露 ✅。
- **命名空间/冲突诊断**：`normalize_content_id`/`normalize_target_id`/`parse_qualified`（`manifest.rs:167-261`）；Mod 定义裸 local 自动加前缀、他人命名空间→`E-NAMESPACE`、`base:` 仅 `overrides` 显式声明才可（仅 creature/rule 实际生效，见 P2-1）；目标 `base:<id>`→裸 id、裸 local 回退 `mod_id:local`（`overlay.rs:1634-1655`）；诊断码 `E-MOD-*/E-DEP-*/E-PATCH-*/W-*` 与 `ContentDiagnostic` 双轨（`diag.rs:9-62, 64-117`；`overlay.rs:316-360`），`file:line:col` 由 `wb_data::load::parse_diag` 提供。
- **热重载三档最小**（`reload.rs:12-109`，`manager.rs:149-235`）：`classify_reload`：schema/`shape_hash` 变→T2；否则 `content_hash` 变→T1；否则 T0；`ModManager::reload` 候选克隆重建（不改 self）→ 失败 `Err(BuildFailure)` 旧包/源保留 → T2 `RestartRequired` 不改状态 / T0 `Unchanged` 提交源保留旧包/修订号 / T1 原子换包 `revision+=1`（测试 `t3_reload_*` 5 个）。`strip_hot_creature/strip_hot_rule` 白名单与 `SAFE_HOT_FIELDS` 一致（`hash.rs:108-221`，`reload.rs:44-68`）。
- **`SystemId` 0x8000+ 分配表**：`CORE_SYSID_MAX=0x7FFF`/`MOD_SYSID_MIN/MAX`/`COUNT=32768`（`sysid.rs:16-23`），`ModSysId` 区间约束、`ModSystemIdTable::{allocate,validate,encode,decode}`（连续/无重复/区间校验，`sysid.rs:91-211`），进入 `overlay_hash`（`hash.rs:73-77`）与 `DataPack.system_ids`/`pins`；`ModSysId` 本地占位待切 `wb_core::SystemId` 报告 §13.1 如实披露。
- **`mod_data` 编解码**（`moddata.rs`）：`ModData{schema_version,state:BTreeMap<String,Vec<u8>>}`、`ModDataStore` 未知命名空间保留（`moddata.rs:202-330`，测试 `t0_mod_data_roundtrip_and_unknown_namespace`、`t1_system_ids_and_mod_data_index_in_pack`）；段号常量 17/19/20；`ModPin{id,version,content_hash,enabled,trust,mode:Strict|DisplayOnly}`、flags 位保留位拒绝（`moddata.rs:395-420`）；`decode_*` 逐项边界检查 + `finish()` 禁尾随（`moddata.rs:113-190`），截断/错 magic/尾随/超大长度测试；`DataPack::mod_data_skeleton`（`overlay.rs:422-428`）。
- **WASM 明确 deferred**（I-01/M-05）：`lib.rs:37`、报告 §13.4；`wb_script` 未创建（workspace 无该成员）；`CapabilityExists` 已就绪。

**偏差 / 缺口（详见 §3）**：哈希分层公式（P2-5）；段 17 无依赖图与段 19 未知 patch 不保留（P2-6）；`ModManifest`/`ModEnablePlan`/`EnableError`/`DataPack` 形状与 23 的 Rust 片段差异及 `MODDING_TEMPLATE` §2 示例字段会被 `deny_unknown_fields` 拒绝（P2-7）；Patch RON 语法（`PatchValue` 包装、`fields` map、`Remove match` 全等、`RemoveList when_kind`）与 23 示例/`MODDING_TEMPLATE` §4 草案不一致（P2-8）；`overrides` 仅 creature/rule 生效（P2-1）；`When` 嵌套记录（P2-9）；补丁作用于继承展开前导致 `HasTag/FieldEq` 看不到继承标签、子定义未显式写入的继承字段不可补丁（P2-10，报告 §5/§13.3 披露了字段侧限制）；`reload` 无档位策略门控/Fact/epoch（P2-13）。

### 2.2 检查项 2：依赖边界与健壮性 — **PARTIAL**

- **依赖边界**：`crates/wb_mod/Cargo.toml:12-15` 仅 `wb_data`（path）、`serde 1`、`ron 0.8`；`cargo tree` 实测无 `wb_core`/`wb_api`（CRATE-07 允许依赖是上界，子集不违规；分支上二者为 I0 旧版，待合并切换）、无 `wb_sim/wb_save/wb_render/bevy/wb_script`；`[lints] workspace = true` + `#![forbid(unsafe_code)]` 双保险；未依赖 `blake3` 直连（经 `wb_data::hash::blake3_32`）。**未按 TOOLCHAIN 精确锁**（`serde="1"` 解析到 1.0.230、`ron="0.8"` 解析到 0.8.1；DEV_STANDARDS §2.3/§2.4 授予表写 `ron =0.12.3`、`serde =1.0.230`，P2-4）。
- **确定性/无禁区 API**：`grep` 库内无 `HashMap/HashSet/Instant/SystemTime/unsafe`（`Instant` 仅在 `examples/bench_wbmod.rs`）；全部 `BTreeMap/BTreeSet`/排序 `Vec`。
- **panic 路径**：**P1-1 已证实** `find_overlay_ops_span`（`patch.rs:1933`）`text[i..]` 在顶层非 ASCII 字符的第 2 字节处非 char boundary 切片 panic，可经公开 API 与 `build_pack` 触发（探针 #1/#1b）。其余库内 `expect/unwrap` 均有前置不变量保护（`manifest.rs:306/309` 静态 range、`patch.rs:761` `len==1`、`overlay.rs:1759` `unreachable!` 由 `apply_inner` 分支保证、`deps.rs:507` 循环不变量、`manager.rs:123` 刚赋值、索引访问均经 `contains_key` 保证）。**深嵌套**：`ron` 递归上限将 20,000 层 `When`/`List` 转为 `E-PARSE-PATCH` 错误（探针 #7/#8），不栈溢出 ✅。**超长字段/畸形字节**：`ModDataStore::decode`/`decode_mods_section`/`decode_patches_section`/`ModSystemIdTable::decode` 全程 `Reader::take` 边界检查，截断/尾随/限制有测试 ✅；但 `Vec::with_capacity(n)` 以输入声明值（上限 1,000,000）预分配（`moddata.rs:461, 474, 516`；探针 #6 以 17 字节输入预留 ~120 MB 虚拟内存），与 23 §6.2.4「恶意声明长度不预分配」不符（P2-6）。`extract_overlay_ops` 内层 `overlay_ops` 值扫描未处理 `/* */` 块注释（仅 `//`，`patch.rs:1933-1987`）；外层扫描处理了 `/* */`（`patch.rs:1917-1924`）（P2-11）。
- **恶意 RON 其它面**：`PatchList` `ops` 无数量上限（`Vec<PatchOp>` 无 cap；`MAX_ENTRIES` 仅限解码）；未设 `MAX_MOD_FILES`/单文件字节上限（23 `ModConfig.max_files=4096` 为规划值）；`ModSource::from_dir` 读目录无界（依赖文件系统）；列出为 P2 建议（未在报告披露）。

### 2.3 检查项 3：测试 65 质量与报告 open 诚实性 — **PASS（含 P2）**

- **数量与分布复核**：`grep -c '#\[test\]'` 计 65；`src` 单元 20（version 3、manifest 3、sysid 2、moddata 3、patch 4、hash 2、overlay 2、deps 1）与报告 §10 一致；集成 `overlay_pipeline.rs` 25、`deps_plan.rs` 12、`manager_reload.rs` 8 逐条与报告对应且独立运行全过。
- **覆盖**：正向（Replace/Merge/Append/Prepend/Remove/RemoveList/Relative/When 全 8 类、规则 weight/priority/cooldown/tags、mod 生物/规则命名空间+`overlay_ops`、interactions 恒最后、文件/声明序与账本序、base-only 与 `wb_data::load_dir` 三层哈希一致且确定、空 Mod/空计划）；反向（缺失依赖/版本不符/环路径/自依赖/互斥/API/schema/manifest/game_version/未知根/重复清单/未知目标/路径/不支持目标类型/类型错/未声明 overrides 的 `base:`/重复 id/严格失败/热重载未知 Mod 与依赖破坏/无计划 reload/重复安装）；边界（可选依赖满足/版本不符/未安装、game_version 严格 vs 警告、`load_after`/`load_order` 提示/跨层/软环、空请求、`optional` 默认不启用、`base.core` 内置、convert、`When` 全条件变体、SystemId 连续与边界、mod_data 截断/尾随/超大长度、段 17/19/20 往返）；事务回滚（启用失败/热重载失败/旧源不污染）；last-wins；`t0_shape_hash_ignores_hot_fields...` 与 T0/T1/T2。
- **不足**：`t1_patch_remove_list_clear_and_when_kind`（`overlay_pipeline.rs:202-218`）仅断言 `build_ok` 且 `let _ = deer;`（语义由下一测试覆盖），近乎空测试；缺非 ASCII/畸形 RON 回归（P1-1）、`overrides` 非 creature/rule（P2-1）、lax 半应用（P2-2）、嵌套 `When`（P2-9）、段 19 未知 op_kind、`Overrides` 对 rule 的测试；无 proptest/fuzz（与 wb_data 同）；`extract_overlay_ops` 扫描器是天然 fuzz 目标（P2-14）。
- **报告 open 诚实性**：§13 七项如实列出并多数有代码证据——① `ModSysId` 本地占位待切 `wb_core::SystemId`（`sysid.rs:7-8`、报告 §13.1）；② `DefPatchOp` 改名待 `wb_data` 合并、`overlay_ops` 暂文本提取（报告 §13.2、`patch.rs:1848-1853`）；③ 补丁目标限 creature/rule + 继承字段未显式写入报 `E-PATCH-PATH`（报告 §13.3；实测 `E-PATCH-TARGET` 对 `biome:`）；④ WASM deferred（报告 §13.4）；⑤ 完整 `mod_data` 入档/段头/TOC/footer/迁移留 `wb_save`（报告 §13.5）；⑥ `freq.ron` overlay 未实现（§13.6）；⑦ 性能（§13.7）。**未披露**：P1-1 panic、P2-1 overrides 缺陷、P2-2 lax 半应用、P2-3 基准中位口径、P2-5 哈希公式与 23 偏差、P2-7/8 类型/语法偏差、P2-6 段 17 缺依赖图与解码预分配、P2-13 热重载策略门控缺失。

### 2.4 检查项 4：基准复核 — **PARTIAL**

见 §1 基准表。合理性与可复现：✅（resolve 与报告逐一吻合；其余在 run1–3 范围内；`content_hash` 4 次一致；样例口径 53=8+45、变体 64、规则 29、67 文件/85,865 B 与 `wb_data` 一致）。问题：报告表 3/12 数字是 run3 最小值而非 3 次中位（P2-3）；`apply` 波动 2.1–3.9 ms（±45%）说明单机 Windows 噪声大，报告已说明；`hash` 不含 `Index::build`（口径标签为「六层哈希」，可接受）；`bench_manifest` 不含 `data_version` 等，`bench_mod` 仅用 `Replace hp` 一条补丁、未覆盖 Merge/When/多 Mod 链式依赖等更重的场景（轻量场景，非缺陷，建议补充 P1 场景）。报告 §0 与 §11 一致地复制了同样 3 个非中位数字。

### 2.5 检查项 5：依赖风险、`wb_data` 修复后的适配与合并 — **FAIL→适配后 PASS**（详见 §4）

### 2.6 检查项 6：独立门禁复核 — **PASS**

见 §1：worktree 内 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 全绿（使用 `CARGO_TARGET_DIR='E:\rust\target-review-wbmod'`）；release 基准复跑吻合。

---

## 3. 问题清单

### P1（合并前必须修 / 阻塞）

- **P1-1 `extract_overlay_ops` 非 char boundary 切片 panic（可达）** — `crates/wb_mod/src/patch.rs:1933`（`find_overlay_ops_span`，循环内 `text[i..].starts_with("overlay_ops")`，`i` 按字节 `i += 1` 推进；遇到顶层非 ASCII 字符的第 2+ 字节且 `paren==1 && bracket==0 && brace==0` 时切片 panic）；调用点 `crates/wb_mod/src/overlay.rs:848`（每个启用的 Mod 生物内容文件在解析前调用），公共 API `wb_mod::extract_overlay_ops` 亦直接暴露。实测：`CreatureDef(id: "x", 名称: "y")` → `panicked at patch.rs:1933:60: start byte index 22 is not a char boundary; it is inside '名' (bytes 21..24 of string)`；经 `build_pack` 同样 panic 穿透（非诊断、无回滚）。影响：恶意或误写（中文字段名/全角标点/损坏文件）的 Mod 生物 RON 使加载器崩溃，违反评审硬项「无 panic 路径（恶意 RON）」与 23 §6.4「失败隔离→诊断而非崩溃」。修复：用字节切片比较（`let key = b"overlay_ops"; if i + key.len() <= b.len() && &b[i..i+key.len()] == key`）或 `text.get(i..).is_some_and(|s| s.starts_with("overlay_ops"))`，并加非 ASCII/畸形 RON 回归测试（顺带建议对 `find_overlay_ops_span` 做 fuzz/属性测试）。

- **P1-2 对 `feat/i2-wbdata` 在飞 P1 修复的编译/测试适配缺口（合并阻塞，非 `wb_mod` 逻辑错）** — 详情 §4。3 处编译错：`patch.rs:21`（`Layer`→`TraversalLayer`，连带 700–709、1305–1310）、`manifest.rs:510`（ron 0.12 `SpannedError.span.end` 替代 `.position`）、`overlay.rs:1829-1836`（`wb_data::patch::PatchRecord` 新增 `source_mod`/`content_hash`）；1 处测试失败：`tests/overlay_pipeline.rs:421` 对 wb_data 新告警 `W-RULE-NO-SUBJECT-TAG` 敏感；依赖：`crates/wb_mod/Cargo.toml:15` `ron="0.8"` 引入 `base64`，不在修复后 CI 白名单且版本不在授予表（同时 `serde="1"` 未精确锁）。实测最小适配 3 处可编译、64/65 过。建议在 `wb_data` 合入后由 `wb_mod` 任务或合并子进程一并修复（含 P1-1、P2-1/2/3 与基准重录）。

### P2（建议修 / 披露）

- **P2-1 `overrides` 仅对 creature/rule 生效，其余内容类型报误导性 `E-DUP-ID`** — `overlay.rs:1248-1322`（`register_mod_content` 的 `accept` 对 `RegDecision::Replace` 与 `Insert` 一律 `content.biomes/powers/reactions/goods/recipes/prototypes.push(...)`，未替换旧项/未去重）→ Finalize 的 `wb_data::validate` 重复 id 检查报错（`validate.rs:3019`）。探针 #4：`overrides:["base:pine"]` + `data/biomes/pine.ron` → `E-DUP-ID：群系 id pine 重复定义`。creature（`creature_idx` 原位替换）与 rule（`rule_idx` 原位替换）正常（测试 `t1_duplicate_content_id_and_explicit_override` 仅测 creature）。建议：对其它类型按 id 查找原条目原位替换（或删旧插新），`overrides` 仅保留给 creature/rule 时在文档明确拒绝其它类型的覆盖；补测试。
- **P2-2 lax 模式下 `Merge`/`Relative` 多字段操作半应用** — `overlay.rs:1710-1727`（Merge 逐叶 `get` 检查→立即 `replace`，后续叶失败时前序已写入）、`overlay.rs:1751-1758`（Relative 同理）；`apply_inner` 仅在整个 `Ok` 时写 origins。探针 #3：lax 构建 `Merge(deer,{hp:70, locomotion:{run:4.5}})` 后 `hp=Some(70)` 但 `ledger[0].applied=false`、`origin_of(hp)=None`、`ok()==false`。严格模式失败不发布半成品（无外泄）；lax 包内容与账本/来源不一致。建议：先全量校验/计算到临时副本再提交，或失败时回滚目标。
- **P2-3 基准表 3/12 数字非「3 次进程运行中位」** — `docs/I2_WBMOD_REPORT.md:162-172`（1-mod `hash=1.802` 实为 run3、中位 2.346；50-mod `apply=2.040` 实为 run3、中位 3.176；50-mod `hash=1.817` 实为 run3、中位 2.753）。数值本身在可复现区间且确定性指纹正确，但口径声明与数据不符；建议改表为 3-run 中位+区间或改标题为「run3 单次」；同时在 `wb_data` 修复合入后重录（内容 hash 会变）。
- **P2-4 依赖版本未按 TOOLCHAIN 精确锁** — `crates/wb_mod/Cargo.toml:14-15`：`serde="1"`、`ron="0.8"`（DEV_STANDARDS §2.3/§2.4：`serde="=1.0.230"`、`ron="=0.12.3"`；`wb_mod` 授予表 `serde、ron=0.12.3、serde_ignored、serde_path_to_error、thiserror`）。`ron 0.8` 的传递依赖 `base64` 不在 in-flight CI 白名单；且与 `wb_data` 的 ron 0.12.3 双版本并存（`ron_options()` 返回 0.12 `Options`，`from_str::<T>` 本身跨版本可用，但错误类型与测试里 `ron::to_string/from_str` 用的是 wb_mod 自己的 0.8）。建议统一 `=0.12.3`/`=1.0.230`（或经 `wb_data` 再导出解析助手，避免 wb_mod 直依赖 ron）。
- **P2-5 哈希分层与 23 章 §3.4 公式/表不一致且未披露** — 23 §3.4：`data_hash = blake3("WBDH1" || 文件字节 || overlay_meta(load_order、system_ids、When 求值结果、data_schema))`，`content_hash = data_hash`；实现：`data_hash = wb_data::hash::data_hash_of(内容态)`（不含 overlay 元数据），`overlay_hash = blake3("wb_mod.overlay.v1"||load_order||system_ids||mod_infos||when_results)`，`content_hash = blake3("wb_mod.content.v1"||data_hash||overlay_hash)`（`hash.rs:59-106`、`overlay.rs:1808-1818`）。结果：`content_hash` 覆盖完整（握手可用、测试证明 When/版本/注释变化均反映），但字段名 `data_hash` 与 23 的公式及 `SAVE-04` 期望的「最终 overlay 的 data_hash（含 load_order/system_ids/When）」不同；后续 `wb_save`/`wb_net` 读档与握手需明确用 `content_hash` 还是 `data_hash`。另 `overlay_hash` 未含 base `schema_version`（`data_schema` 仅逐 Mod 进 `mod_infos`）。报告 §6 如实写了自身公式，但未列此偏差/未走 INBOX，建议补披露（或在 R2 以变更流程确认分层口径）。
- **P2-6 `mod_data`/段 17/19 与 R0 `SAVE-17/19/20` 对齐缺口** — `moddata.rs`：段 17 仅 `pins + load_order + SystemId 表`，**缺依赖图**（R0 `SAVE-17` 列「加载拓扑序、依赖图、SystemId 分配表」）；段 19 `decode_patches_section` 对未知 `op_kind` 直接报错（`moddata.rs:522-523`），不满足「未知 patch 保留」的前向兼容；段 20 解码时重复 state key 静默覆盖（`moddata.rs:312`）、无单 Mod 64 MiB `max_data_bytes` 总量上限（仅单 blob `MAX_BLOB_LEN=64 MiB`）、无 `ModDataError`/`migrate`/`HashedModSlot`（后两者报告 §13.5 承认留 `wb_save`/`wb_sim`）；`Vec::with_capacity(n)` 以声明值（≤1,000,000）预分配（`moddata.rs:461/474/516`，`sysid.rs:192` 上限 65,536）违背 23 §6.2.4「恶意声明长度不预分配」。建议：`with_capacity(n.min(remaining/min_entry))` 或小上限；补依赖图字段/预留；未知 op_kind 保留为原始字符串或 opaque 记录；报告 §7 补披露。
- **P2-7 类型形状与 `MODDING_TEMPLATE` 字段偏差** — `ModManifest`：`signature` 缺失（P3 可接受但模板/23 示例含 `signature: None`，`deny_unknown_fields` 下按 23/模板示例写 `mod.ron` 会被拒）；模板 §2 示例的 `authors/license/homepage/description` 亦被 `deny_unknown_fields` 拒绝；`content_hash: Option<String>`（64 hex）vs 23 `Option<[u8;32]>`。`ModEnablePlan`（`deps.rs:99-109`）字段嵌套在 `plan: LoadPlan` 而非 23 的平铺字段；`EnableError` 枚举未实现（改为 `Diag` 码，语义等价且与模板 §6 错误码一致，但与 23 Rust 片段不同）。`DataPack` 非 `Arc`/非不可变（`pub` 字段、`revision` 可变，`overlay.rs:363-389`），由 `ModManager` 持有并递增；`FieldOrigin`/`origin_of` 与 23 一致 ✅。建议至少在报告 §2/§13 列一张「相对 23 Rust 片段的形状偏差表」；并同步更新 `MODDING_TEMPLATE.md`（或在 `parse_manifest` 接受/忽略 `signature`/`authors/license/homepage/description` 可选字段）。
- **P2-8 Patch RON 语法与 23 示例/模板 §4 不一致** — 23/fusion-notes §D 示例：`Replace(target:"base:species/wolf", path:"diet", value:[Prey("boar")])`、`Merge(target:…, fields:( moves:( walk:1600 ) ))`、`Append(..., value:["pack_hunter"])`、`Remove(..., match:( kind:"FearIfArmed" ))`、`RemoveList(..., when_kind:"FearIfArmed")`；实现：`value: Int(..)/Q12(..)/Text(..)/List([..])/Map({..})` 显式包装（`patch.rs:32-46`）、`fields: {"hp": Int(..), "locomotion": Map({..})}`（`BTreeMap<String,PatchValue>`）、`Remove match` 全等比较（`value_matches`，无主键部分匹配）、`RemoveList when_kind: Option<String>`（`Some("plant")`）。`MODDING_TEMPLATE.md:119-151` §4 更旧（`PatchList([Patch(target, op: Merge, …)])`，`Relative (base+Σadd)×Πmul`），实现按 23 固定 `(base+add)×mul` ✅。二者均为草案/示意（fusion-notes 头注「字段命名以最终 schema 为准」），但报告 §5 只给自身语法、未标注偏差，且 `MODDING_TEMPLATE` §4 已被实现取代未同步。建议报告补偏差表、请文档 owner 更新模板 §4。
- **P2-9 嵌套 `When` 的内层条件不入 `when_results`** — `overlay.rs:1477-1505`：外层 `When` 调用 `apply_inner(..., record_when=true)`，对 `then` 递归时传 `false`，故内层 `When` 的 `cond`/结果不进 `when_results`→`overlay_hash`（若内层结果/条件文本变化而内容态不变，`overlay_hash` 不敏感）；账本仅外层一条 `When`（`applied` 折叠为最终结果）。探针 #5：`when_results.len()==1`。建议递归时也记录每个 `When` 节点（各自 cond 文本+结果）。
- **P2-10 补丁/`When` 作用于继承展开前（与 23「子显式字段/补丁覆盖父值」语义的差距）** — `overlay.rs:1014-1112`：Patch 在 `resolve_creatures` 前对原始定义生效，故对子定义未显式写入（继承自父）的字段 `Replace/Merge/Relative` 报 `E-PATCH-PATH`（测试 `t1_patch_merge_inherited_none_field_is_path_error` 把此行为锁定为预期），`When(HasTag/FieldEq)` 看不到继承并集标签；报告 §5 末与 §13.3 披露字段侧限制。23 §3.4 明确「继承展开时机：Patch 后 Finalize 前；子显式字段/补丁覆盖父值」，且 `wb_data` 在飞修复正把 `PatchMods/Interactions` 改到 `resolve_creatures` **之后**作用于 `CreatureSet`（可补丁继承字段/继承标签/变体 id）；合并后若沿用现状，两层的 Patch 时机语义相反（wb_data 的 `apply_patch_lists` 与 wb_mod 的 `PatchOp` 各有一套、时机不同）。需主进程/后续任务裁决：`wb_mod` 跟进为 post-resolve（需处理 `defs`/`concrete` 双镜像与变体 id 目标、继承字段 origin），或明确 `wb_mod` 只做 raw-def 覆盖并在 23/报告注明例外。
- **P2-11 `extract_overlay_ops` 内层值扫描不识别块注释** — `patch.rs:1947-1986`：内层 `overlay_ops: [...]` 扫描只跳过字符串与 `//` 行注释，不处理 `/* ... */`；若值内含带 `]` 的块注释会提前截断。外层扫描有 `/* */`（`1917-1924`）。随 M-08-6 切到 wb_data 原生字段后消除；短期可补 `/* */` 分支与测试。
- **P2-12 `deps` 拓扑分层最坏复杂度** — `deps.rs:401-423` 迭代松弛 `layer=1+max(dep)`，最坏 O(V·E·depth)（V≤1024）；实测正规图可忽略；建议改为 Kahn 分层（同 23/template 表述）或 memo DFS，并补 1024 长链/宽图边界测试。
- **P2-13 `reload` 未建模重载策略/多人语义** — `reload.rs:77-87`/`manager.rs:149-235`：无 `Off/NewWorldOnly/SafeFields` 策略门控（任何仅热字段变化都按 T1 自动应用）、无 `Fact::DataHotReloaded`、无 `epoch+1`/广播新 `content_hash`（23 §3.5 实施要点③④及 MM-23-08）；报告 §9 称「最小」但 §13 未列此项。建议补 §13 条目或最小策略参数（`ReloadPolicy::{None, NewWorldOnly, SafeFields}`，默认最保守）。
- **P2-14 测试弱点** — `overlay_pipeline.rs:202-218` 近空断言（`let _ = deer;`）；缺 P1-1 非 ASCII 回归、P2-1 overrides 非生物、P2-2 lax 半应用、P2-9 嵌套 When；无 fuzz/proptest（`find_overlay_ops_span`/`parse_patch_list`/解码器）；`ModManifest` 示例可考虑加 `signature` 缺省兼容测试。

---

## 4. 依赖风险：`wb_data` API 依赖点、在飞修复影响、合并冲突与顺序

### 4.1 `wb_mod` 对 `wb_data` 的公开 API 依赖点（`f16f1d5`）

| 类别 | 依赖项（调用点） | 在飞 `wb_data` 修复影响 |
|---|---|---|
| `schema` | `CONTENT_SCHEMA_VERSION, ContentSchema, Registry, RegIdx, ContentDefs, CreatureDef, RuleDef, RuleEntry, Resolved, LocomotionDef, Perception, Social, Reproduce, NeedDef, Armor, AttackDef, BodyClass, BrainModel, Diet, FactionKind, GroupKind, LodClass, Niche, ReproMode, Sapience, Season, Layer`（`patch.rs:20-23`, `overlay.rs:45-48`, `hash.rs:21-24`）；大量 `CreatureDef`/`RuleDef` 字段直读直写（`patch.rs:861-1551, 1561-1600`）；`strip_hot_creature` 对 `LocomotionDef/Perception/Social/Reproduce/AttackDef/NeedDef` 的**结构体字面量重建**（`hash.rs:130-211`） | **`Layer` 已改名 `TraversalLayer`**（`schema/mod.rs` 不再导出 `Layer`）→ 编译错（`patch.rs:21`，使用 700–709、1305–1310）；其余被 `strip_hot_creature` 重建的结构体字段在本次 diff 中未变（若后续加字段会破字面量） |
| `load` | `SourceSet`（`schema/registry/creatures/rules/biomes/powers/reactions/goods/recipes/prototypes/other/all_files/bytes`）、`read_dir`、`read_ron_dir`、`ron_options`、`parse_diag`、`parse_schema`、`parse_registry`、`parse_creature_file`、`parse_rule_file`、`parse_biome_file`、`parse_power_file`、`parse_reaction_file`、`parse_good_file`、`parse_recipe_file`、`parse_prototype_file`、`resolve_creatures`、`CreatureSet{defs,concrete,by_id}` | 签名均未变；`SourceSet.all_files()` 现含 `other`；`CreatureSet` 新增 `concrete_by_id`（wb_mod 不构造，仅读，兼容）；`parse_diag` 行/列口径改 `span.end`；`ron_options` 将返回 ron 0.12 `Options`；`resolve_creatures` 仍为预合并入口，但 `wb_data::patch::apply_patch_lists` 改为 post-resolve 作用于 `CreatureSet` |
| `hash` | `SIM_VERSION, compute_core_constants_hash, blake3_32, normalize_newlines, source_hash_of_files, data_hash_of, rule_hash_of, to_hex`（`hash.rs:19`, `overlay.rs:36-39, 431-437, 1812-1818`） | 签名/语义未变；`to_hex/blake3_32` 仍在 `wb_data::hash`（无 `wb_core` 切换要求） |
| `CI` 需 `wb_core/wb_api` | 不直接依赖；`wb_data` 修复后自身依赖 `wb_core`+`wb_api`（传递） | 直接依赖门禁 `check_direct_deps wb_mod "wb_core wb_api wb_data"` 允许但非必需；合并后可把 `ModSysId` 切到 `wb_core::SystemId`（main 已合入 I1） |
| `validate` | `validate_all`, `ContentDiagnostic::{error, warning, is_error, render, hint/line/col}`, `codes::{E_PARSE_PATCH, W_SCHEMA_VERSION_MISSING, E_SCHEMA_VERSION, E_REQUIRED, W_UNKNOWN_FILE, ...}`（`overlay.rs:49`, `patch.rs:366-397`, `overlay.rs:632-688`） | 签名未变；新增 `W-RULE-NO-SUBJECT-TAG`（`codes`，`validate.rs:275`）→ 样例集 7 条告警进入 `diags`，使 `overlay_pipeline.rs:421` 的「全部 diag 均为 error」断言失败；`pack.ok()` 只看 error 不受影响 |
| `patch` | `wb_data::patch::PatchRecord { file, patch_id, target, op_kind, path, applied }`（`overlay.rs:1821-1838`） | **新增 `source_mod: Option<String>` 与 `content_hash: [u8;32]`** → 编译错（E0063） |
| 顶层 | `wb_data::{Loaded, Index, ContentHashes, Q12}`（`overlay.rs:50, 1840-1856`；`patch.rs:19`；`hash.rs:17`） | `Loaded` 字段集合未变（`patch_ledger: Vec<PatchRecord>` 仍同型，仅元素多字段） |

**其它行为影响**：in-flight `wb_data` 更新了 `data/recipes/10_core_recipes.ron`（`RecipeDef` schema 对齐）→ base 内容/`data_hash`/`source_hash`/bench `content_hash` 指纹将变化（基准须重录）；`schema/content` 的 `Reaction→ElemReaction` 别名、`schema/creature` 的 `TraversalLayer` 改名对 wb_mod 的影响见上表；`patch_path_valid` 去掉 `attack[0]/[1]` 特判对 wb_mod 自有路径模型无影响。

### 4.2 `wb_data` 修复落地后 `wb_mod` 需要的适配（最小集合，已在临时副本验证）

1. **编译**（3 处）：`patch.rs:21` 改用 `TraversalLayer`（及 700–709、1305–1310）；`manifest.rs:510` 改 `e.span.end.line/col`；`overlay.rs:1829-1836` `PatchRecord` 增 `source_mod: Some(s.source_mod.clone())`、`content_hash: s.patch_hash`（或补丁规范化文本 blake3）。
2. **依赖**：`crates/wb_mod/Cargo.toml`：`serde = "=1.0.230"`、`ron = "=0.12.3"`（消除 `base64`、对齐 in-flight CI 白名单与 TOOLCHAIN；0.8 与 0.12 双版本避免并存）；可选切 `wb_core::SystemId` 删除本地 `ModSysId`、`wb_core` 哈希包装。
3. **测试**：`tests/overlay_pipeline.rs:421` 改为只断言 `E-PATCH-*` 错误/或过滤 warning（新 `W-RULE-NO-SUBJECT-TAG` 属 base 规则）；`t1_base_only_pack_matches_wb_data_load_and_is_deterministic` 在适配后仍过（实测 24/25 过）。重录 `results/run{1,2,3}.txt` 与报告 §11（`content_hash` 前缀会变）。
4. **语义决策（需主进程/后续任务）**：是否随 `wb_data` 把 overlay Patch 移到 `resolve_creatures` 之后（P2-10）：若采纳，`PatchTarget` 需同时改 `defs`/`concrete` 双镜像、支持变体 id 与 `when(HasTag)` 合并后标签，`origin_of` 需为继承字段记来源；若维持 pre-resolve，需在 23/报告记录例外并调整与 wb_data 阶段表的一致性口径。另 `wb_data::apply_patch_lists` 的 `ContentPatch` 闭集（`Append/Override/Remove`、仅 tags+白名单路径）与 wb_mod 8 类 `PatchOp` 是两套并存模型，后续应明确 wb_data 内嵌 `PatchList` 只服务 base/fixture、`wb_mod` 为 Mod 唯一 overlay 入口（或合并）。
5. **P1-1 修复 + P2-1/2/3/5/6/7/8 报告披露**（见 §3）。

### 4.3 与 `main`（`1736fc8`）的合并冲突与顺序建议

- `git merge-tree $(git merge-base main feat/i2-wbmod) main feat/i2-wbmod`（只读）：**2 个 `changed in both` + 2 个 `added in both` = 4 文件冲突**：
  - `Cargo.toml`（`changed in both`）：main 有 13 members（含 `wb_net/wb_narrative`、`[workspace.dependencies]` 注释、`profile.release.package.* overflow-checks`、`panic` 配置等）；分支仅从 `393da1a` 加 `"crates/wb_mod",` 一行 → 取 main 版（已含 `wb_mod` 成员）。
  - `Cargo.lock`（`changed in both`）：取 main + 合并后 `cargo update`/离线重锁（并入 ron 0.12.3/serde 1.0.230 等）。
  - `crates/wb_mod/Cargo.toml`（`added in both`）：main 为 I0 桩（`wb_core/wb_api/wb_data` 无第三方）；分支为实现（`wb_data/serde/ron`）→ 取分支版并做 §4.2-2 依赖修正。
  - `crates/wb_mod/src/lib.rs`（`added in both`）：main 19 行占位（`use wb_api as _; use wb_core as _; use wb_data as _;`）vs 分支 88 行门面 → 取分支版（可选加 `use wb_core as _; use wb_api as _;` 待切 SystemId 后）。
  - 其余 124 个分支改动（`crates/wb_data/**`、`crates/wb_mod/{src,tests,examples,results}`、`docs/I2_WBMOD_REPORT.md`）与 main 无路径重叠（main 的 `wb_data` 仍是 I0 桩未变，分支的 wb_data 来自 `feat/i2-wbdata` 的 5c713d1，若先合 wbdata 再合 wbmod 则无 wb_data 冲突）。
- **CI 门禁**：main 的 `ci.yml` `normal_third_party=""`（当前为空）；`feat/i2-wbdata` 在飞工作区已把 `ci.yml` 白名单扩为 19 个包（含 ron 0.12.3 闭包，**不含 `base64`**）。因此：
  - 仅合 `wb_mod`（保留 ron 0.8）→ `deps` 门禁因 `base64` 等未授予失败；
  - 合 `wbdata` 修复 + `wbmod`（ron 升级 0.12.3）→ 白名单覆盖；仍须 `Cargo.toml` 内 `=x.y.z` 精确锁与 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 同步（wbdata 在飞已改该报告，wbmod 需追加其授予登记）；`forbid wb_mod` 禁止边 `bevy|winit|wgpu|wb_sim|wb_world|wb_save|wb_path|wb_render|wb_app|wb_headless|wb_script` 当前实现全部满足（仅 `wb_data` + 第三方）。
- **顺序建议**：
  1. 在 `i2-wbdata` worktree 提交并合入 `feat/i2-wbdata` P1 修复（含 CI 白名单、ron 0.12.3、schema 改名、`PatchRecord`、`W-RULE-NO-SUBJECT-TAG`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`；其自身 `--locked` 测试全绿后）；
  2. `feat/i2-wbmod` rebase/merge 新 `feat/i2-wbdata`（或 main 合 wbdata 后 merge main），完成 §4.2 的 3 处编译适配 + 依赖升级 + 测试断言放宽 + 重录基准；
  3. 修复 P1-1 与 P2-1/2/3（最少：P1-1、P2-3 报告口径、P2-1/2 缺陷或披露）+ 报告升版（补偏差表/未披露项/依赖升级说明）；
  4. 过 `cargo fmt --check`、`clippy --workspace --all-targets -D warnings`、`cargo test --workspace --locked`、`cargo run -p wb_mod --release --example bench_wbmod`；复跑合并树 `--locked` 测试与依赖门禁脚本；
  5. 合入 main（解决 4 文件冲突：`Cargo.toml` 取 main、`Cargo.lock` 重锁、`wb_mod/{Cargo.toml,src/lib.rs}` 取分支适配版），再评估 `ModSysId→wb_core::SystemId` 切换（可同提交或 `fix/i2-wbmod-adapt` 后续小提交）。

---

## 5. 亮点

- 事务式启用的「先全量构建校验、成功才提交」落实干净（`manager.rs:109-124`），并有哈希/修订号/启用集不变的反例断言。
- 8 类 `PatchOp` 的语义与边界（类型错、范围、half-away 舍入、去重、Prepend 保序、无匹配警告、`convert`）写得扎实且单元/集成双层覆盖；`Relative` 的整数/Q12 两条路径与 23 公式一致。
- `interactions` 恒最后 + 字段来源 `origin_of` + 段 19 账本顺序全序有专门测试；确定性排序（层→提示→字节序→软 `load_after`→路径→声明序）与「输入清单顺序无关」均有断言。
- `strip_hot_creature/strip_hot_rule` + `shape_hash` 实现「仅热字段变化 → T1、拓扑变化 → T2」，并有热字段不变/拓扑变敏感的双向测试。
- `ModDataStore` 未知命名空间逐字节保留、段 17/19/20 往返、`ModPin` flags 保留位拒绝、解码全边界检查 + 截断/尾随/超大长度测试。
- 报告 §13 的 7 项未闭合项总体诚实、可与代码一一对应；`docs` 同步及时。

---

## 6. 给主进程的裁决建议

1. **先合 `feat/i2-wbdata` 的 P1 修复**（提交其工作区），再让 `feat/i2-wbmod` 适配（§4.2）；不要按 `f16f1d5` 现状直接合 main（编译失败 + CI deps 门禁失败 + 1 测试败）。
2. 在 `wb_mod` 合并前**必须修 P1-1**（行内 5 行内可修，附回归测试）；同时修/裁决 P2-1、P2-2、P2-3（其余 P2 可合并后补丁，但报告须补披露 P2-5/7/8 与 P2-6）。
3. 由主进程/R2 裁决 **overlay Patch 与继承时机**（P2-10，与 wbdata 的 post-resolve Patch 对齐与否）和 **`data_hash`/`content_hash` 分层口径**（P2-5，关系到 `wb_save` 段 4 与 `wb_net` 握手字段名）。
4. 合并后建议小任务：`ModSysId→wb_core::SystemId`、`DataPack` 换 `Arc`/只读、`reload` 策略门控、`freq.ron` overlay、段 17 依赖图/未知 patch 保留。

> 审后清理：仓库外临时探针副本 `E:\rust\probe-wbmod`、`E:\rust\probe-wbmod2` 及 `E:\rust\target-probe-wbmod*` 已删除；`E:\rust\target-review-wbmod` 保留（含本次复核构建产物）。

---

## 7. 复验结论（`review-i2-wbmod-recheck`，只读复验，2026-12-17/18）

> 复验对象：`feat/i2-wbmod` @ `1c89032`（worktree `E:/新worldbox项目调查/game-worktrees/i2-wbmod`；`53094d3` = 合并 `feat/i2-wbdata` `e2a95d6` + 审校修复，`1c89032` = 合并 main `7ccccd7`）。只读、未合并、未改任何分支/worktree 源码；临时 detached worktree `_recheck-i2-wbmod-merge` 已清理（`git commit-tree` 测试留下的悬空对象 `911d057` 未挂任何引用，不影响分支）。
> 环境：rustc 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-recheck-mod`；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`。

### 7.1 结论

**通过（可合并）**：**P1 2/2 闭合**；**P2 12/14 已修/处置**（其中 P2-5、P2-7 为「已修/披露」），**P2-8、P2-10 为合理披露**（待主进程裁决，不阻塞）；残留仅 P3 文档/接口小项（§7.4），不阻塞合并。

### 7.2 P1/P2 逐条核对

| 编号 | 复验结果 | 证据 |
|---|---|---|
| **P1-1** | **闭合** | `patch.rs:1938` 改为字节切片比较 `b[i..].starts_with(b"overlay_ops")`（`b = text.as_bytes()`）；全函数唯一 `&str` 切片 `patch.rs:1863` `&cleaned[val_start..val_end]` 与 `replace_range(del_start..del_end)` 的边界均取自 ASCII 字节（`[`/`]`/`,`/空白/键首字母）位置，不会落在多字节字符中间。回归：`t1_extract_overlay_ops_non_ascii_and_malformed_no_panic`（`"CreatureDef(id: \"x\", 名称: \"y\")"` 直调返回原文本+空 ops；中文/emoji 字符串与注释后仍能提取；经 `build_pack` 报诊断错误而非 panic）与 `t1_extract_overlay_ops_block_comments_in_value` 均通过；外部调用点仅 `overlay.rs:848`。 |
| **P1-2** | **闭合** | `TraversalLayer`（`patch.rs:22,705`）、`e.span.end.{line,col}`（`manifest.rs:525`）、`PatchRecord{source_mod: Some(..), content_hash: s.patch_hash}`（`overlay.rs:1843-1850`）；`crates/wb_mod/Cargo.toml` 精确锁 `serde="=1.0.230"`、`ron="=0.12.3"`（与 `wb_data` 完全一致），`Cargo.lock` 为 ron 0.12.3 / serde 1.0.230、**无 `base64`**；`cargo tree -p wb_mod -e normal` 闭包 17 包全落在 `ci.yml` 19 包白名单内（本地模拟白名单门禁通过）；`overlay_pipeline.rs:431` 断言改为 `err.errors() == 3` 且错误诊断均为 `E-PATCH-*`。 |
| **P2-1** | **闭合** | `register_mod_content` 宏对 `RegDecision::Replace` 按 id 原位替换（biome/power/reaction/good/recipe/prototype 共用）；`t1_overrides_non_creature_content_type`：未声明 overrides → `E-NAMESPACE`，声明 `overrides: ["base:pine"]` 后仅 1 条 `pine` 且 `temp_c=(-5,20)`；creature/rule 原路径未改。 |
| **P2-2** | **闭合** | `apply_inner` 对 creature/rule 先克隆 `def`/`rule` 到 tmp 副本，仅 `Ok` 时提交；`origins` 与删除警告只记在成功分支；`t1_lax_merge_failure_is_atomic`：lax Merge 第二叶 `E-PATCH-PATH` → `hp` 保持 65、`ledger[0].applied=false`、`origin_of("creature","deer","hp")=None`。 |
| **P2-3** | **闭合** | 脚本复核 `run{1,2,3}.txt` 逐项中位 == 报告 §11 表 12/12（1: 0.004/2.427/0.609/2.541；10: 0.016/2.469/0.345/2.344；50: 0.120/2.704/0.585/2.305）；本次 release 复跑 `content_hash` 前 16 位 `816ec044c4c264ac`/`12730f701a7008b8`/`1bb376be59898f6e` 与 `bytes=86315` 逐一吻合（本次绝对计时偏高：apply 4.630/3.890/4.434、hash 3.782/3.599/4.274 ms，背景负载所致；量级与确定性成立）。 |
| **P2-4** | **闭合** | 精确锁 + `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` §5 补记；`--locked` 全绿。 |
| **P2-5** | **已修/披露** | `compute_overlay_hash` 增 `schema_version` 输入（`hash.rs:67`、`overlay.rs:1817`、bench 同步传 `CONTENT_SCHEMA_VERSION`）；报告 §6 明列公式偏差并建议 `wb_save`/`wb_net` 统一用 `content_hash`（口径待 R2/主进程确认）。 |
| **P2-6** | **闭合** | 段 17 编码/解码依赖图（`moddata.rs:440-536`，`ModsSection` 4 元组；单元与 `manager_reload` 段 17 往返含 deps）；段 19 未知 `op_kind` → `PatchOpKind::Unknown` + `raw_op_kind` 原样重编码（`t0_patches_unknown_op_kind_preserved_and_dup_state_key_rejected`）；`ModDataStore::decode` 重复 state 键报错、累计 `MAX_TOTAL_DATA_BYTES=64 MiB`；`pins/load_order/deps/patches/sysid` 全改 `Vec::new()`（全 crate `with_capacity` 复核仅剩基于已校验长度的内部向量）。 |
| **P2-7** | **部分修/部分披露** | `ModManifest` 新增可选 `signature/authors/license/homepage/description`（`#[serde(default)]`，不参与求解/哈希，§2.1 列出）；但 §14 称 `ModEnablePlan`/`EnableError`/`DataPack` 形状差异「在 §2/§13 披露」——正文只在 §3/§4 描述形状，`EnableError` 未在 §13 出现、`DataPack` 非 `Arc` 与可变性未列条目 → 残留 P3 文档项。 |
| **P2-8** | **披露合理** | 报告 §5 增语法偏差段（`PatchValue` 包装 / `fields` map / 全等 `match` / `when_kind`；模板 §4 待文档 owner 更新），与代码一致。 |
| **P2-9** | **闭合** | `apply_inner` 递归 `then` 时 `record_when=true`（`overlay.rs:1496`）；`t1_nested_when_records_all_conditions`：外真内假 → `when_results.len()==2`、`[true,false]`、cond 分别含 `HasMod`/`HasTag`；外真内真 → hp 91 且两条均 true。（外层假时内层不求值不记录，属合理短路。） |
| **P2-10** | **披露合理** | 报告 §5「继承时机说明」+ §13.3：维持 pre-resolve 口径，写明与 `wb_data` e2a95d6 post-resolve 内嵌 Patch 的两套模型并存及字段侧限制，待主进程裁决。 |
| **P2-11** | **闭合** | 内层 `overlay_ops` 值扫描补 `/* */` 分支（`patch.rs:1979-1986`）+ `t1_extract_overlay_ops_block_comments_in_value`。 |
| **P2-12** | **闭合** | 拓扑分层改 Kahn O(V+E)（`deps.rs:396-440`，`BTreeSet` 队列确定序）+ `t2_resolve_long_chain_and_wide_graph`（64 长链层号=位置、SystemId 连续；256 宽图全 layer 0 且字节序）。 |
| **P2-13** | **基本闭合（残留 P3）** | 新增 `ReloadPolicy{Off,NewWorldOnly,SafeFields}` 与 `ModManager::reload_with_policy`（`manager.rs:163-254`；非 SafeFields 且 tier≠T0 → `RestartRequired{tier}` 不改状态；T0 → `Unchanged`）；`t3_reload_policy_gating` 通过。残留：`#[default]` 在 `SafeFields`（`reload.rs:51-52`），而 23 §3.5/报告 §9 称默认最保守 `NewWorldOnly`，`reload.rs:43` 注释自相矛盾；`Off` 与 `NewWorldOnly` 行为相同；`Fact`/`epoch`/广播已在 §13.7 列为 `wb_sim`/`wb_net` 待办。 |
| **P2-14** | **闭合** | 测试 65→73（新增 8 条、无删除）；`t1_patch_remove_list_clear_and_when_kind` 改为语义断言（`diet==Some(vec![])`、tags 列表、ledger 3 条/`op_kind`/`path`/`applied`）；8 条新测试逐条通过。 |

### 7.3 门禁、测试与合并复核

| 项 | 结果 |
|---|---|
| worktree 状态 | `i2-wbmod` @ `1c89032`，`git status` 干净 |
| `cargo fmt --all -- --check` | ✅ exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | ✅ exit 0 |
| `cargo test --workspace --locked --offline` | ✅ exit 0（全部 crate 0 failed） |
| `cargo test -p wb_mod -p wb_data --locked --offline` | ✅ `wb_mod` **73**（单元 21 + `overlay_pipeline` 30 + `deps_plan` 13 + `manager_reload` 9）；`wb_data` 64 + 1 doctest |
| `cargo run -p wb_mod --release --locked --offline --example bench_wbmod` | ✅ 见 P2-3；`base raw_defs=53 (abstract=8 concrete=45) concrete_with_variants=64 rules=29 files=67 bytes=86315` |
| 依赖边界 | `cargo tree -p wb_mod -e normal --depth 1` = `ron 0.12.3`、`serde 1.0.230`、`wb_data`；全闭包 17 包 + wb_mod 全在白名单；Cargo.lock 无 `base64`；`#![forbid(unsafe_code)]`；`src` 无 `HashMap/HashSet/Instant/SystemTime/unsafe` |
| 合并提交 `1c89032`（合 main `7ccccd7`） | `wb_mod` 树与 `53094d3` 完全一致；`wb_data` 树 == `e2a95d6` == `7ccccd7`；`Cargo.toml` == main；`Cargo.lock` = main 的 + `wb_mod` 依赖改为 `ron/serde/wb_data` + main 的 `wb_save→wb_world`；双方功能均保留 ✅ |
| 与当前 main 兼容（`4122a55`；复验期间 main 已推进至 `d422a0c`） | `git merge-tree 1c89032 main`：**仅** `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 内容冲突（分支 §5 wb_mod 补记 vs main §7 I5 Bevy 补记，保留两节即可）；`Cargo.lock`/`Cargo.toml`/源码自动合并。以合并树（4122a55）建临时 detached worktree：`cargo check --workspace --all-targets --locked`、`cargo clippy -p wb_mod -p wb_data --all-targets --locked -- -D warnings`、`cargo test -p wb_mod -p wb_data --locked`、`cargo fmt --check`、deps 白名单模拟全部通过。`4122a55..d422a0c` 未触及 `wb_data`/`wb_mod`/`Cargo.toml`/`ci.yml`，`d422a0c` 复核仍仅同 1 处文档冲突 |

> 备注：复验中一度出现「单测失败 / wb_data 测试失败」假警报，原因是共享 `CARGO_TARGET_DIR` 跨 worktree 复用了同 package hash 的测试二进制（`env!("CARGO_MANIFEST_DIR")` 指向已删除的临时 worktree）；`cargo clean -p wb_mod -p wb_data` 重建后全部通过，非代码问题。

### 7.4 残留项（均 P3，不阻塞）

1. **`ReloadPolicy` 默认值/文档不一致**：`#[default]` 在 `SafeFields`，与 23 §3.5、`ReloadPolicy` 自身注释（「默认最保守 `NewWorldOnly`」）及报告 §9 不一致；建议把 `#[default]` 移到 `NewWorldOnly`（`ModManager::reload` 继续显式用 `SafeFields` 兼容旧测试）或修正文档。
2. **报告小笔误**：§0「已修 13 项，1 项仅披露」应为 12 项已修/处置（含 P2-5/P2-7 兼披露）+ 2 项仅披露（P2-8/P2-10）；§14 P2-7 称形状差异在 §2/§13 披露，实际 §13 无 `EnableError`/`DataPack` 形状条目。
3. **接口体验**：`encode_mods_section` 需调用方自备 `BTreeMap<ModId, Vec<ModDep>>`（`DataPack`/`LoadPlan` 无 deps 图访问器，`wb_save` 接入时需从清单构造）；`ModsSection` 未在 `lib.rs` 重导出（可从 `wb_mod::moddata` 取）；段 17 格式已变但 `CODEC_VERSION` 仍为 1（尚未持久化，无兼容包袱）。
4. **`MAX_TOTAL_DATA_BYTES=64 MiB` 为段 20 整段累计上限**，严于 23 §7 `mods.max_data_bytes`（单 Mod 64 MiB）；多 Mod 大状态时需在 `wb_save` 接入前参数化/放宽。
5. **待主进程裁决（已披露，不阻塞）**：P2-10 继承时机（pre-resolve vs post-resolve）与 P2-5 哈希分层口径（建议 `wb_save`/`wb_net` 统一 `content_hash`）。

### 7.5 可合并性

**可合并**。建议 `main` ← `feat/i2-wbmod`（`1c89032`）；唯一冲突 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 保留分支 §5 与 main 的 I5 节（合并后可顺手重排节号）；合并后复跑 `cargo test --workspace --locked` 与 `cargo fmt --check` 即可。

> 复验清理：临时 detached worktree `_recheck-i2-wbmod-merge` 已 `git worktree remove`；未改任何分支或 worktree 源码；`E:\rust\target-recheck-mod` 保留构建产物。
