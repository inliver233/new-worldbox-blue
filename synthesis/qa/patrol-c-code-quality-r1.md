# 架构/健康度巡检 C 线（第一轮）：代码质量与规范 / 可维护性

> 任务：`patrol-c-code-quality-r1`（对应 U39/D39 常设巡检、U38：代码规范质量、结构清晰、可维护性、便于后期大量更新修改）。
> 巡检对象：`E:/新worldbox项目调查/game`（**全程只读**：未改任何文件、未 commit、未建 worktree；编译/检查只写仓库外 `CARGO_TARGET_DIR='E:\rust\target-patrol-c'`；未读 `repos/`）。
> 快照：任务书给出约 `3442e42`。巡检期间主进程持续合并，`main` 依次前进：`3442e42` → `899a1f5`（wb_mod）→ `6164961`（wb_sim::poli）→ `d7f7d78`（wb_world::hash）→ **`f888a23`（wb_save::timeline，最终指标冻结快照）**；报告撰写收尾时主线又前进到 `01bcad4`（巡检全程持续合并）。下文**行号与计数除特别注明外均以 `f888a23` 为准**；单点历史结论另注快照。下一轮 C 线必须重新核对数字（主线每数分钟即可能变化）。
> 工具/口径：Python 静态扫描脚本与中间数据在仓库外 `E:/rust/patrol-c-tools/`（`analyze.py` / `fnstats.py` / `deep.py` / `report*.json`）；`cargo fmt`、`cargo clippy`、`cargo tree`、`cargo test -- --list` 均只读运行。口径说明：
> - **LOC** = `crates/*/**/*.rs` 行数（含测试模块/集成测试/示例/bench）；**生产 LOC** = 按文件首个 `#[cfg(test)]` 截断并剔除 `tests.rs`/`tests/`/`benches/`/`examples/`/`bench.rs` 后的行数（启发式，用于相对比较）。
> - **pub 项** = `^\s*pub (fn|struct|enum|trait|type|const|static|mod|union)` grep 计数（含内联测试代码，已剔除 `tests` 目录）；**pub 字段** = 行首 `pub name:` 计数；**测试数** = `#[test]` 出现次数（grep 口径，不含 doctest）。
> - **文档覆盖率** = 公共项/公共字段前向回溯到 `///`/`#[doc` 的比例（跨 `#[...]` 属性行；未跨多行属性内部，故有少量漏判/误判）；**编译器口径**另见 §2.5/§3.1。
> - **生产 unwrap/expect/panic** = 剔除注释行、`tests/`、`examples/`、`tests.rs`、`#[cfg(test)]` 之后仍出现的 `.unwrap()`/`.expect(`/`panic!(` 行（含 `self.expect(...)` 方法调用误报，已人工甄别）。

---

## 0. 结论速览

**一句话结论**：代码质量“底线”很稳——`cargo fmt --check` 与 `cargo clippy --workspace --all-targets --locked -- -D warnings` 在全程快照上均通过，13/13 crate 均有 `#![forbid(unsafe_code)]` 且源码 0 处 `unsafe`，文档注释在编译器门禁下 100% 覆盖导出项，测试占约 39% LOC，无 `HashMap` 迭代序、无全局 RNG、无第三方重复版本；**但“可维护性上限”被五类问题压低**：① 生产库代码仍有 20 处 `unwrap/expect/panic` 行，其中 `wb_data::generator::serialize_ron` 是无 `# Panics` 的公共 API `expect`、`wb_data::index::try_smoke_scenarios` 注释称“不 panic”却含 `.unwrap()`，直接违反 `DEV_STANDARDS` §6/§11 红线；② `#[allow]` 治理失控（39 处中 31 处无 `// reason:`，含 crate 级放宽与疑似冗余）；③ 多真源重复严重（Q12 四套口径、`CHUNK_SIZE`/`CHUNK` 双定义、`mix64` 同名异义、3 套手写 JSON/Value 解析器、wb_data 本地 RNG 重复 SplitMix64、wb_data 仍直连第三方 `blake3` crate 且与“工作区只有一份 BLAKE3”的文档自相矛盾）；④ 体量与可见性失控（35 个生产文件 >800 行、14 个 >1200 行；162 个函数 >60 行、21 个 >200 行，最大 1,076 行；`pub fn` 2,300 个 vs `pub(crate) fn` 37 个，`pub` 字段 3,035 个，`wb_api` 仍有 6 处 `pub use module::*` 通配重导出）；⑤ 规范文档与工程现实多处脱节（`DEV_STANDARDS` 要求 thiserror/tracing/--log-level/clippy.toml，代码全未采用；CI 不 lint `bevy_view` feature；README 与部分 Cargo 描述仍标“I0 占位”；55 个 `crates/*/results/*.txt` 基准产物入库）。

**门禁与关键计数（`f888a23`）**：

| 项目 | 结果 | 证据/说明 |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS**（exit 0，0 行输出） | 在 `3442e42`/`899a1f5`/`d7f7d78`/`f888a23` 均通过；rustfmt 1.11.0-stable、rustc 1.100.1 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS**（exit 0，0 warning/error） | `f888a23` 增量 5–10s；首次在 `3442e42` 冷跑 22.64s（含 15 个第三方包编译） |
| 干净 `cargo build --workspace --locked` | 1m14s（`3442e42` 冷 target 实测；dev `opt-level=1`） | 未含 `bevy_view` feature（Bevy 闭包 264 包未编译） |
| crate 数 / 源文件数 / 总 LOC | 13 crate / 254 个 `*.rs` / 176,144 行 | 生产 107,090 行、测试 69,054 行（约 39.2%） |
| `#[test]` / `#[ignore]` / 集成测试文件 | 1,361 / 6 / 20 | 集成测试 20 文件分布 10 个 crate；6 个 ignore 均为带运行说明的手动 bench/GPU 截图回归 |
| `#![forbid(unsafe_code)]` 覆盖 | **13/13 crate**；源码 `unsafe` **0** 处 | 文本扫描 3 处命中均为注释（`rng.rs:5`、`audio/director.rs:3`、`wb_sim/ai/mod.rs:20` 的“无 `unsafe`”） |
| 生产 `unwrap/expect/panic` | 20 行（**实质 16**：2 `.unwrap()` + 13 `.expect(` + 1 `panic!`；另 4 处 `self.expect(b…)` 是解析器方法误报） | 见 §3.2 清单；其中 3 处带 `# Panics`/`// invariant:` 合规，13 处需处置或补注；C 线判为规范红线 |
| `#[allow(...)]` | 39 处：8 处有 `// reason:`，31 处无；32 处 `clippy::too_many_arguments` | 生产 35 处（27 无 reason）+ 测试 4 处 crate 级；见 §1.3 |
| `TODO/FIXME/HACK/XXX` | TODO 70 行 + XXX 2 行（`\uXXXX` 误报）；FIXME/HACK 0 | 41 处 `TODO(v0.3)`（wb_api）+ 24 处 `TODO(merge)`（wb_sim）+ 5 处其他 TODO；无 `todo!()`/`unimplemented!()` |
| 文档注释 | 公共项/字段 raw grep 97.8%（8,021/8,205）；**导出项受 `missing_docs=warn` + `-D warnings` 强制 100%**；`//!` 模块头 0 缺失 | 21 处 raw 未覆盖均为 `pub(crate)` 结构体字段或属性行跨行漏判 |
| 依赖树 | `cargo tree -d` 无重复版本；默认 feature 第三方 15 包全部在白名单 | `wb_data` 直连 `serde/ron/blake3`（精确锁）；`wb_app` 可选 bevy `=0.20.1` |
| 问题分级 | **P0 = 1，P1 = 10，P2 = 10** | 编号 `C-01 … C-21`，见 §5 |

---

## 1. 格式与 lint 规范

### 1.1 门禁命令与结果（命令输出摘要）

```
$ rustc --version                                   # rustc 1.100.1 (20ddd0171 2026-11-25)
$ cargo --version                                   # cargo 1.100.1 (3acc79c0c 2026-11-05)
$ rustfmt --version                                 # rustfmt 1.11.0-stable (20ddd01716 2026-11-25)
$ cargo fmt --all -- --check                        # exit 0，无输出（f888a23）
$ cargo clippy --workspace --all-targets --locked -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 9.52s   # exit 0，grep -cE '^(warning|error)' = 0
$ cargo tree --locked --offline --workspace -e normal -d    # warning: nothing to print.（无重复版本）
$ cargo tree --locked --offline --workspace -e normal --prefix none | awk 'NF{print $1}' | sort -u
    arrayvec bitflags blake3 cfg-if constant_time_eq cpufeatures proc-macro2 quote ron serde
    serde_core serde_derive syn typeid unicode-ident  + 13 个 wb_*（共 15 个第三方包）
```

> 说明：CI（`.github/workflows/ci.yml`）另有 `test`、`deps`（依赖方向 + 第三方白名单 + 保留名 `wb_script` + unsafe 文本兜底）、非阻断 `nextest-optional`。本次巡检与 D 线均实跑 fmt/clippy；D 线承担完整测试与稳定性实测，本报告不重复其故障注入。

### 1.2 `#![forbid(unsafe_code)]` 与 lint 继承覆盖

- 根 `Cargo.toml`：`[workspace.lints.rust] unsafe_code = "forbid"`、`missing_docs = "warn"`；全部 13 个成员的 `Cargo.toml` 均含 `[lints] workspace = true`（已逐一核对）。
- 每个 `crates/*/src/lib.rs` 均显式写 `#![forbid(unsafe_code)]`（`wb_api:40`、`wb_app:28`、`wb_core:64`、`wb_data:59`、`wb_headless:52`、`wb_mod:14`、`wb_narrative:45`、`wb_net:12`、`wb_path:42`、`wb_render:58`、`wb_save:66`、`wb_sim:40`、`wb_world:72`）。双保险齐备，且成员端没有反向 `deny/allow(unsafe_code)` 拆台。
- `missing_docs` 为 `warn`，但 CI/本地 `clippy … -- -D warnings` 会把 rustc 的 `warn` 级 lint 提升为错误——clippy 全绿即证明**对外可达的公共项无缺失文档**（这是比 grep 更强的证据）。`wb_app`/`wb_render`/`wb_save` 还在 crate 根重复写了 `#![warn(missing_docs)]`（冗余但无害）。
- **缺口**：`missing_docs` 不是 `deny`（本地 `cargo build` 只告警）；无 `#![deny(warnings)]`；`wb_data`/`wb_mod` 等 8 个 crate 根没有显式 `#![warn(missing_docs)]`（依赖 workspace lints，符合约定但不易见）。DEV_STANDARDS §3.1 建议的 `#![deny(clippy::disallowed_methods)]` 与 `clippy.toml` 均未落地（见 C-11）。

### 1.3 `#[allow(...)]` 全量清单与逐条判断

脚本统计 **39 处**（生产 35 + 测试 4），按 crate：`wb_mod 9`、`wb_world 9`、`wb_path 8`、`wb_sim 5`、`wb_data 3`、`wb_core 2`、`wb_render 2`、`wb_narrative 1`。按种类：`clippy::too_many_arguments` 32、`clippy::cloned_ref_to_slice_refs` 3（测试 crate 级）、`should_implement_trait` 1、`dead_code` 1（测试 helper）、`module_inception` 1、`module_name_repetitions` 1。**仅 8 处带 `// reason:`**（全部在生产：`wb_render/tiles.rs:591`、`wb_sim/freq.rs:317`、`wb_world/elem/step.rs:298/376/668/700/738`、`wb_world/elem/table.rs:1326`）。

DEV_STANDARDS §3.1 明文：“`#[allow(...)]` 仅允许局部使用且必须附 `// reason: <原因>`；禁止 `#![allow(warnings)]` 或 crate 级大范围放行”。与此冲突的清单（生产 35 处中 27 处缺 reason）：

| 位置 | allow 内容 | 判断与证据 |
|---|---|---|
| `wb_core/src/blake3.rs:70` | `#[allow(clippy::too_many_arguments)]`（`g(state,a,b,c,d,mx,my)` 7 参数） | 缺 reason；位于 `#[inline(always)]` 后、`fn g` 前；参数 7 个是否触发阈值需删一次验证（clippy 默认阈值 7=不告警）→ **疑似冗余** |
| `wb_core/src/fixed.rs:253` | `#[allow(clippy::should_implement_trait)]`（`Q12::div`） | 缺 reason；附有中文注释解释同时提供 `Div`；可接受但按规范应写 `// reason:` |
| `wb_data/src/generator.rs:404/1094` | `too_many_arguments`（`make_creature` 9 参数 / `make_rule` 7 参数） | 缺 reason；`make_rule` 7 参数（`rng,id,any_ids,prey_ids,reg,profile,…`）疑似冗余；建议上下文结构体 |
| `wb_data/src/validate.rs:440` | `too_many_arguments`（`check_in` 10 参数） | 缺 reason；属大校验器家族，应打包 `CheckCtx`/`FieldSpec` |
| `wb_mod/src/overlay.rs:512` | `too_many_arguments`（`register_id` 7 参数） | 缺 reason；7 参数在阈值边界，疑似冗余 |
| `wb_mod/src/overlay.rs:1147` | `too_many_arguments`（`register_base_content` **5 参数**） | 缺 reason 且**确定冗余**（5 参数不会触发 clippy）→ 滥用证据 |
| `wb_mod/src/overlay.rs:1247` | `too_many_arguments`（`register_mod_content` 8 参数） | 缺 reason；合理可保留但应补 reason |
| `wb_mod/src/overlay.rs:1333/1410` | `too_many_arguments`（`apply_list` 13 参数 / `apply_inner` 15 参数） | 缺 reason；15 参数为全仓最宽签名，应改 `ApplyCtx` 结构体 |
| `wb_mod/tests/deps_plan.rs:1`、`manager_reload.rs:1`、`overlay_pipeline.rs:1` | `#![allow(clippy::cloned_ref_to_slice_refs)]` ×3 | 缺 reason；三份测试文件各写一遍 crate 级 allow，应放 `tests/common/mod.rs` 统一或改写法 |
| `wb_mod/tests/common/mod.rs:2` | `#![allow(dead_code)]` | 缺 reason；测试公共夹具在部分测试 crate 未全用属常见，但应按规范注明 |
| `wb_narrative/src/gateway.rs:602` | `too_many_arguments`（`outcome` 9 参数） | 缺 reason；建议结果结构体 |
| `wb_path/src/flow.rs:261/285/335` | `too_many_arguments`（`build_step` 8 / `build` 9 / `new` 8） | 缺 reason；`FlowBuilder::new` 宽参数是已有设计，建议 `FlowConfig` |
| `wb_path/src/queue.rs:150` | `too_many_arguments`（`PathQueue::new` 8 参数） | 缺 reason；建议 `PathQueueConfig` |
| `wb_path/src/region.rs:396` | `too_many_arguments`（`compute_partition` 10） | 缺 reason |
| `wb_path/src/spatial.rs:548/605/624` | `too_many_arguments`（`for_each_in_rect` 8 / `rect_sorted` 8 / `for_each_in_radius` 6+self） | 缺 reason；`for_each_in_radius` 疑似冗余 |
| `wb_render/src/tiles.rs:591` | `too_many_arguments` + reason（`blob_mask` 8 个 bool） | ✅ 有 reason；但 8 个 bool 参数本身可读性差（bitmask/坐标结构体替代更佳） |
| `wb_render/src/audio/mod.rs:39` | `#![allow(clippy::module_inception)]` | **crate 内模块级 allow、无 reason**；源于 `audio` 模块内再套 `audio` 子模块，应重命名子模块（如 `audio/mix`、`audio/table`）而非放行 |
| `wb_sim/src/freq.rs:317` | `too_many_arguments` + reason（`make_spec` 8 参数） | ✅ 有 reason |
| `wb_sim/src/poli/mod.rs:35` | `#![allow(clippy::module_name_repetitions)]` | **crate 模块级 allow、无 reason**（新增于 `6164961`）；应局部化 |
| `wb_sim/src/story/causal.rs:163`、`chronicle.rs:549`、`sift.rs:1128` | `too_many_arguments`（8/8/8 参数） | 缺 reason |
| `wb_sim/src/econ/state.rs` 无 allow | — | 无问题 |
| `wb_world/src/edit/apply.rs:947` | `too_many_arguments`（`finalize_effect` 6 参数） | 缺 reason 且疑似冗余（6 参数） |
| `wb_world/src/edit/log.rs:70` | `too_many_arguments`（`from_parts` 12 参数） | 缺 reason；12 参数应改结构体/构造器 |
| `wb_world/src/elem/step.rs:298/376/668/700/738` | `too_many_arguments` + reason ×5 | ✅ 有 reason；但反映热路径函数参数传递过宽（9/8/8/8/9） |
| `wb_world/src/elem/table.rs:1326` | `too_many_arguments` + reason（`rx` 10 参数） | ✅ 有 reason |
| `wb_world/src/gen/climate.rs:149` | `too_many_arguments`（`base_temp` 9 参数） | 缺 reason |

**结论**：`#[allow]` 数量本身不算失控（35 生产处 / 17.6 万行），但**合规率 21%（8/39）**、存在 1 处确定冗余 + ≥4 处疑似冗余、2 处 crate/模块级 allow 无 reason、3 份测试重复 crate 级 allow。最小整改：补全 `// reason:`；删除冗余；把 crate 级 allow 全改为局部并登记白名单；CI 增加 allow 扫描。

### 1.4 工程配置一致性

| 配置 | 现状 | 评价 |
|---|---|---|
| `rustfmt.toml` | `edition="2024"`, `max_width=100`, `newline_style="Unix"`, `use_field_init_shorthand`, `use_try_shorthand` | ✅ 与 edition 2024 一致；仅 stable 选项；`cargo fmt --all --check` 通过 |
| `clippy.toml` / `deny.toml` / `.cargo/config.toml` | **均不存在** | ⚠️ DEV_STANDARDS §3.1 建议用 `clippy.toml` + `disallowed_methods` 禁 `HashMap::iter/keys/values`；CI 注释提及 cargo-deny 需 `deny.toml` 未落盘 |
| `Cargo.toml [workspace.lints]` | 仅 `rust`：`unsafe_code=forbid`、`missing_docs=warn`；无 `[workspace.lints.clippy]` | ⚠️ 各 crate `[lints] workspace=true` 统一继承；但缺 clippy 段（如 `pedantic` 选择项、`dbg_macro`、`todo` 等可选） |
| `[workspace.package]` | version/edition 2024/rust-version 1.100/license `MIT OR Apache-2.0`/authors/repository 统一继承（13/13 成员均写 `*.workspace = true`） | ✅ edition/MSRV 一致；`rust-version="1.100"` 与 `rust-toolchain.toml` 1.100.1 匹配；repository 已于 `3442e42` 修正为 `new-worldbox-game`；license 注释仍写 “TBD … 确认后落盘 LICENSE”，**根目录无 LICENSE 文件**（C-21） |
| `[profile.*]` | `dev`: `opt-level=1`；`release`: `opt-level=3`、`lto="thin"`、`codegen-units=1`、`debug="line-tables-only"`、`panic="unwind"`；`release.package.*`：`overflow-checks=true` 覆盖 `wb_core/wb_api/wb_data/wb_path/wb_world/wb_sim/wb_save`（7 个） | ⚠️ 与 D 线一致：**漏了 `wb_mod`（新合入、7,169 生产行）与 `wb_narrative`**；两者均有整数/Q12/哈希逻辑，建议纳入（C-06） |
| `[workspace.dependencies]` | 仅 `bevy = "=0.20.1"` | ⚠️ 根注释写“第三方依赖集中声明”，但 `wb_data/Cargo.toml:23-26` 直接把 `serde = "=1.0.230"`、`ron = "=0.12.3"`、`blake3 = "=1.8.9"` 写在成员清单里 → 配置口径不一致（C-06） |
| feature 规范 | 全仓仅 1 个 feature：`wb_app` 的 `bevy_view = ["dep:bevy"]`（`default = []`）；`#[cfg(feature="bevy_view")]` 仅 `wb_app/src/main.rs:25/29/46` | ✅ 清晰、默认关；⚠️ CI 的 clippy/fmt/test 均不带 `--all-features`，`bevy_view` 路径（249 行 `main.rs` 的 Bevy 分支）不在 lint/测试门禁内（C-11） |
| 第三方依赖/重复 | `cargo tree -d` 空；`[dependencies]` 仅 `wb_data` 有 3 个第三方、`wb_app` 可选 bevy；**无 `dev-dependencies`/`build-dependencies`**（`wb_headless/build.rs` 用 std 生成 env） | ✅ 干净；第三方版本全部精确 `=x.y.z`；CI `deps` job 白名单与 `Cargo.lock` 对齐 |
| 未使用依赖 | 见下表：**13 条内部依赖边实际 0 引用**（靠 `use wb_x as _;` 保留编译边） | ⚠️ `cargo-machete` 未启用；声明图高估真实耦合（C-06） |

**零/低引用声明边（`grep -rn "wb_dep::"` 剔除注释与 `use as _` 后计数，`f888a23`）**：

| crate | 声明依赖 | 真实 `wb_x::` 引用数 | 结论 |
|---|---|---:|---|
| `wb_sim` | `wb_core` / `wb_api` / `wb_world` / `wb_path` / `wb_data` | 153 / 20 / **0** / **0** / **0** | 后三条占位（`wb_sim/src/lib.rs:95-97 use … as _;`） |
| `wb_headless` | `wb_core` / `wb_api` / `wb_world` / `wb_sim` / `wb_path` / `wb_data` / `wb_save` | 4 / **0** / **0** / **0** / **0** / **0** / **0** | 6 条占位（`wb_headless/src/lib.rs:84-89`），实际仍是 `ToyDriver` |
| `wb_save` | `wb_data`（4 条中） | **0** | 占位（`wb_save/src/lib.rs:70`）；另 `wb_save::timeline` 新增后仍未见消费 `wb_data` |
| `wb_mod` | `wb_core` / `wb_api` / `wb_data` | 1（仅注释）/ **0** / 37 | `wb_core`/`wb_api` 为由分支带过来的占位边（`sysid` 仍用本地 `ModSysId`，`wb_mod/src/sysid.rs:7-8`） |
| `wb_render` | `wb_core` / `wb_api` | **0** / 4 | `wb_core` 占位（`wb_render/src/lib.rs:118-119`） |
| `wb_app` | `wb_core` / `wb_api` / `wb_render` | **0** / 2 / 11 | `wb_core` 占位 |
| `wb_net` | `wb_core` / `wb_api` / `wb_save` | 0 / 0 / 0 | 占位 crate（17 行，见 C-19） |
| `wb_data` | `wb_core` / `wb_api` | 12 / 33 | 真实使用 |
| `wb_path`/`wb_world`/`wb_narrative`/`wb_core` | — | 21 / 27 / 6+10+3 / — | 真实使用 |

### 1.5 依赖与版本小结

- 第三方 normal 闭包 15 包：`blake3/serde/ron` 及其传递（`arrayvec bitflags cfg-if constant_time_eq cpufeatures proc-macro2 quote serde_core serde_derive syn typeid unicode-ident`）；Windows 构建期还可能带 `cc/find-msvc-tools/rustversion/shlex`（CI 白名单已列）。`cargo tree -d` 无重复版本。
- **`blake3` 第三方依赖是历史遗留**：`wb_data/src/hash.rs:45-46` 直接 `*blake3::hash(data).as_bytes()`，而 `wb_core::blake3` 已是权威实现、`wb_save/src/blake3.rs`（83 行）与 `wb_world/src/hash/blake3.rs`（47 行）都已改成薄重导出（头注明言“工作区现在只有一份 BLAKE3 实现：`wb_core::blake3`”）；`wb_data/Cargo.toml:21` 仍写“待 wb_core 提供统一 blake3 包装后可切换”。实际应切换并移除第三方依赖（C-07）。

<!-- APPEND-1 -->

---

## 2. 代码风格与一致性

### 2.1 命名一致性

- **函数/变量 snake_case**：扫描 3,621 个生产函数名（剔除 trait 实现固定名 `from/into/fmt/default/clone/...`），**非 snake_case 名称 0 个**；类型/枚举/常量命名抽查（`CreatureDef`、`WorldLayerHash`、`Q12_MAX`、`SALT_FLAT` 等）一致。
- **动词前缀分布（生产函数名，grep 计数）**：`is_` 137、`from_` 85、`set_` 80、`parse_` 77、`as_` 76、`with_` 67、`to_` 42、`apply_` 24、`has_` 13、`compute_` 10、`generate_` 8、`step_` 7、`try_` 6、`can_` 5、`new_` 3、`gen_` 1。**`set_*`/`cmd_*` 命名**：`cmd_` 前缀 0 个（命令相关用 `apply_*`/`enqueue_*`）；`set_*` 80 个多为字段修改器；整体一致，但 `gen_` 与 `generate_` 并存（`gen_` 1 个，`generate_` 8 个）属轻微不一致；`gen` 模块名使用 raw identifier `r#gen`（`wb_world/src/r#gen`，因 `gen` 是 Rust 2024 保留字）——可读性差，建议改名 `worldgen`。
- **缩写/简称**：`DEV_STANDARDS §3.3` 要求“不用无意义简称（`mgr`、`ctx2`）”。扫描函数名 token：`ctx` 2、`idx` 1、`buf` 1、`pos` 1、`acc` 1、`src` 1、`dst` 2、`def` 8、`args` 4、`err` 4、`vec` 4、`op(s)` 5、`tmp/val/cnt/mgr` 0 → 总体克制；但**类型名与字段名**中 `ctx`（`QueryCtx`/`EntityCtx`/`AppendCtx` 等）属领域缩写、可接受；`op`/`ops`/`def` 较多属约定俗成。
- **单位后缀**：Q12 相关大量 `_q12`、时间相关 `_ticks`、`_ms` 命名良好（`weight_mult_q12`、`cooldown_ticks`、`issued`）；但 `wb_sim/ai/mod.rs:72` 用裸 `i32` 的 `Q12_ONE`、`wb_sim/econ/goods.rs:64` 用 `i64` 的 `Q12`（见 2.3）。
- **布尔参数**：函数签名带 `bool` 参数者 54 个，其中 ≥2 个 bool 的 3 个（`wb_headless/src/driver.rs:117 with_flags`、`wb_world/src/elem/table.rs:1327 rx`、`wb_render/src/tiles.rs:593 blob_mask` 8 个 bool）；多数为 1 个 bool，可读性尚可，但 `rx(..., bool, ...)` 与 `blob_mask(8×bool)` 建议改枚举/位标志。§3.3 规定的 `is_/has_/can_/should_` 布尔命名在函数名层面执行较好。

### 2.2 模块/文件组织：超大文件 Top 15、god module

总 254 个 `*.rs`；**全文件 >800 行 73 个、>1500 行 29 个；生产 LOC（不含测试）>800 行 35 个、>1200 行 14 个**。DEV_STANDARDS §3.4 写“建议单文件 ≤ 800 行、单函数 ≤ 60 行（可读性经验值，不是硬门禁）”——当前是**系统性大幅超出**。

**Top 15 按总行数（含测试）**：

| 行数 | 生产行 | 文件 | 备注 |
|---:|---:|---|---|
| 5,030 | 0 | `crates/wb_sim/src/story/tests.rs` | 单一测试文件 5 千行 |
| 4,116 | 4,116 | `crates/wb_render/src/audio/table.rs` | 音频 cue/参数大表（数据表性质，可拆数据文件/子模块） |
| 4,056 | 3,978 | `crates/wb_data/src/validate.rs` | 校验全家桶；god module 级 |
| 3,908 | 0 | `crates/wb_world/src/edit/tests.rs` | 测试 |
| 3,303 | 2,515 | `crates/wb_sim/src/ai/rules.rs` | 规则 DSL/编译器/内置规则表 2.5k 生产行 |
| 2,433 | 0 | `crates/wb_sim/src/poli/tests.rs` | 新增于 `6164961` |
| 2,292 | 2,008 | `crates/wb_mod/src/patch.rs` | 8 类 PatchOp + 字段路径 + 应用 |
| 2,244 | 2,096 | `crates/wb_sim/src/story/event.rs` | HistoryEvent 模型/编解码/校验 |
| 2,232 | 55 | `crates/wb_sim/src/poli/mod.rs` | 53 行生产 + 2,177 行内联测试 |
| 2,156 | 0 | `crates/wb_narrative/tests/narrative.rs` | 集成测试 |
| 2,022 | 0 | `crates/wb_sim/src/life/tests.rs` | 测试 |
| 1,958 | 0 | `crates/wb_world/src/gen/tests.rs` | 测试 |
| 1,949 | 1,907 | `crates/wb_mod/src/overlay.rs` | 五阶段 overlay 引擎 |
| 1,926 | 1,624 | `crates/wb_headless/src/scenario_file.rs` | 自写场景文件 lexer/parser |
| 1,854 | 0 | `crates/wb_render/src/audio/tests.rs` | 测试 |

**Top 15 按生产行数**：`audio/table.rs 4116` → `wb_data/validate.rs 3978` → `ai/rules.rs 2515` → `story/event.rs 2096` → `wb_mod/patch.rs 2008` → `wb_mod/overlay.rs 1907` → `story/sift.rs 1771` → `headless/scenario_file.rs 1624` → `life/events.rs 1569` → `wb_data/load.rs 1559` → `wb_world/elem/table.rs 1544` → `wb_data/index.rs 1529` → `headless/report.rs 1525` → `audio/director.rs 1493` → `wb_data/generator.rs 1145`。

**god module 判定**：
- `wb_data/src/validate.rs`（3,978 生产行 + 1,078 测试行）：承载全部内容类型校验（creature/effect/condition/rule/recipe/biome/reaction/content），单文件近 4 千行且 `validate_creature` 单函数 1,076 行——最典型的 god module。
- `wb_sim/src/ai/rules.rs`（2,515 生产行）：解析、编译、查询、内置 100+ 条规则表混在一个文件。
- `wb_render/src/audio/table.rs`（4,116 行，纯大表）：可作为“数据表放独立文件/构建生成”的候选，非逻辑 god module 但同样拖慢编译与 review。
- `wb_mod/src/patch.rs`（2,008）+ `wb_mod/src/overlay.rs`（1,907）：overlay 引擎 + patch 执行放同一 crate 两个大文件，尚可分区但函数级已超长。
- `wb_headless/src/scenario_file.rs`（1,624）自带 Lexer+Parser，与 `wb_headless/src/json.rs`（582）职责重叠（见 2.3）。

### 2.3 函数长度、嵌套深度与参数宽度

- **函数 >60 行：162 个；>100 行：77 个；>200 行：21 个**（生产，解析口径 3,621 个函数；>40 行 296 个）。按 crate 的 >60 行函数数：`wb_sim 34`、`wb_world 30`、`wb_data 28`、`wb_headless 17`、`wb_mod 15`、`wb_save 12`、`wb_render 10`、`wb_narrative 7`、`wb_path 5`、`wb_app 3`、`wb_core 1`。
- **Top 10 最长函数**：`validate_creature` 1,076 行（`wb_data/src/validate.rs:960`）；`prepare_overlay` 529 行（`wb_mod/src/overlay.rs:617`）；`validate_effect` 528 行（`validate.rs:2359`）；`make_creature` 527 行（`wb_data/src/generator.rs:405`）；`creature_set` 448 行（`wb_mod/src/patch.rs:1109`）；`prepare_op` 313 行（`wb_world/src/edit/apply.rs:574`）；`validate_condition` 276 行（`validate.rs:2081`）；`generate_live` 269 行（`wb_narrative/src/gateway.rs:834`）；`resolve_creatures` 264 行（`wb_data/src/load.rs:1025`）；`write_outputs` 262 行（`wb_headless/src/runner.rs:565`）。其后还有 `validate_recipe 243`、`migrate_v0_to_v1 242`、`creature_get 241`、`adjudicate 236`、`resolve 234`。
- **嵌套深度 >5：62 个函数；>7：8 个**。最深：`find_overlay_ops_span` depth 11（`wb_mod/src/patch.rs:1893`，115 行）；`prepare_overlay` depth 10（`:617`）；`step13_resource` depth 10（`wb_world/src/gen/steps_final.rs:444`）；`prepare_op` depth 8（`wb_world/src/edit/apply.rs:574`）；`resolve_creatures` depth 8（`wb_data/src/load.rs:1025`）；`admit_new` depth 8（`wb_path/src/queue.rs:560`）；`parse_string` depth 8（`wb_narrative/src/value.rs:379`）；`RuleIndex::build` depth 8（`wb_sim/src/ai/rules.rs:1936`）。
- **参数宽度**：参数 ≥8 的函数 **27 个**（≥10 的 6 个，最大 15）：`wb_mod/src/overlay.rs:1411 apply_inner` 15、`overlay.rs:1334 apply_list` 13、`wb_world/src/edit/log.rs:71 from_parts` 12、`wb_path/src/region.rs:397 compute_partition` 10、`wb_data/src/validate.rs:441 check_in` 10、`wb_world/src/elem/table.rs:1327 rx` 10、`wb_data/src/generator.rs:405 make_creature` 9、`wb_world/src/elem/step.rs:739 gas_step` 9、`step.rs:299 conduct_with` 9、`wb_path/src/flow.rs:286 FlowBuilder::build` 9、`wb_world/src/gen/climate.rs:150 base_temp` 9、`wb_narrative/src/gateway.rs:603 outcome` 9；其余 8 参数包括 `register_mod_content`、`apply_reaction`、`FlowBuilder::new`、`for_each_in_rect`、`validate_header_body`、`schedule_event_with_origin`、`consume_spec`、`blob_mask`、`liquid_step`、`conduct_pair`、`powder_step`、`PathQueue::new`、`build_step`、`rect_sorted`、`make_spec`。多数宽参函数都被 `#[allow(clippy::too_many_arguments)]` 静默；建议以 `FlowConfig`/`PathQueueConfig`/`ApplyCtx`/`CheckCtx`/`ReactionCtx` 等结构体替代（约可消掉 30+ 处 allow 中的多数）。

### 2.4 重复代码块 / 多真源清单

以下按“同一概念/同一实现是否在多处定义”核对（`f888a23`）：

| 概念 | 定义处（证据） | 问题与影响 | 建议落点 |
|---|---|---|---|
| **Q12 定点** | ① `wb_core/src/fixed.rs:78 pub struct Q12(i32)`（832 行，完整算术/Display/checked）② `wb_data/src/q12.rs:18 pub struct Q12(pub i32)`（161 行，serde 版 + `to_core/from_core`）③ `wb_sim/src/ai/mod.rs:72 pub const Q12_ONE: i32 = 4096` 及 `q12_from_permille`(:76)/`need_to_q12`(:90)/`q12_mul`(:96)/`q12_div`(:108) 一套自写 Q12 助手 ④ `wb_sim/src/econ/goods.rs:64 pub const Q12: i64 = 4096`（与 struct 同名常量）⑤ `wb_sim/src/life/needs.rs:14` 与 `health.rs:16` 各定义一次 `pub const Q12_MAX: u16 = 4096` | 同一 crate 内 `Q12_MAX` 重复定义、`Q12` 常量同名遮蔽类型、AI 子系统另写一套 Q12 乘除舍入 → 舍入/饱和语义漂移风险（确定性 L1）；改造时四处都要改 | `wb_core::Q12` 为唯一算术真源；serde 通过 `wb_core` feature 或 newtype 适配层；删除 `Q12_ONE/Q12/Q12_MAX` 重复，统一引用 `wb_core::Q12` 常量 |
| **CHUNK 尺寸 32** | `wb_world/src/chunk.rs:35 pub const CHUNK: usize = 32`（`CHUNK_CELLS` :39）；`wb_render/src/tiles.rs:24 pub const CHUNK_SIZE: u32 = 32`（`CHUNK_CELLS` :26、`CHUNK_PX` :28） | 两 crate 各定义一份 32 与 CHUNK_CELLS（usize/u32 类型也不同），改块尺寸时必漏一处；`wb_render` 只依赖 `wb_core/wb_api`，无法引用 `wb_world` → 应放 `wb_api`（契约层）或 `wb_core` 统一常量 | `wb_api` 或 `wb_core` 定义 `CHUNK`/`CHUNK_CELLS`，各 crate 重导出 |
| **BLAKE3 / 32B 哈希** | `wb_core/src/blake3.rs`（1,365 行，唯一实现）；`wb_world/src/hash/blake3.rs`（47 行薄重导出）；`wb_save/src/blake3.rs`（83 行再重导出）；`wb_narrative/src/hash.rs:27` 委托 `wb_save::blake3::hash`；**`wb_data/Cargo.toml:22 blake3 = "=1.8.9"` + `wb_data/src/hash.rs:46 *blake3::hash(data)` 仍用第三方 crate**；`wb_world/src/gen/hash.rs:21 Hasher256` 为非密码学草案哈希（生成期专用）；`wb_mod/src/hash.rs:19` 经 `wb_data::hash::blake3_32` | `899a1f5` 时有 `wb_core`/`wb_save` 两份实现；`d7f7d78` 已收口为 `wb_core` 唯一实现 + 薄重导出（进展很好）。但 **wb_data 仍是例外**，与 `wb_save/src/blake3.rs:9` “工作区现在只有一份 BLAKE3 实现”直接矛盾，还拖住第三方 `blake3` + 构建依赖（cc 等） | `wb_data::hash::blake3_32` 改调 `wb_core::hash::hash_bytes`（签名同 `[u8;32]`），删 `blake3` 依赖并同步 CI 白名单/`TOOLCHAIN_COMPLIANCE_REPORT.md`；`wb_world/gen/hash.rs` 待正式切换（已有明示） |
| **`mix64` 同名异义** | `wb_core/src/hash.rs:49 pub const fn mix64(x: u64)`（**无** `+GAMMA`，`mix64(0)==0`）；`wb_data/src/index.rs:64 pub fn mix64(mut x: u64)`（**先** `wrapping_add(0x9E37_79B9_7F4A_7C15)` 再终混，注释称“与原型 index::mix64 一致”）；`wb_data/src/generator.rs:10 use crate::index::mix64` | 两 crate 同名函数、不同算法（差一个加性常数），跨 crate 误用即产生无法对拍的金值漂移；目前靠注释分辨 | 在 `wb_data` 改名 `mix64_gamma`（或直接改用 `wb_core::hash::mix64` 并重录金值）；`wb_core` 保留规范版 |
| **RNG** | `wb_core/src/rng.rs` `SplitMix64`(:97)/`Pcg32`(:155)/`RngStream`(:311)；`wb_data/src/generator.rs:101 struct Rng(u64)` 自写 `new/next/below/range/chance`（用 `index::mix64`，语义上≈带 GAMMA 的 SplitMix64）；`wb_sim/src/ai/mod.rs:145 AiRng`（合法包装 `wb_core::RngStream`，`:84` 注释已示明待切换）；`wb_world/src/gen/rng.rs` 已改为重导出 `wb_core`（正面） | `wb_data` 生成器另起一套 RNG，分布与 `wb_core::SplitMix64` 不同（基准数据期望同分布原型，属有意），但无“非生产/仅生成器”边界标注，且 RNG 实现重复 | 生成器 RNG 明确改名 `proto_mix64` 并注释“非模拟 RNG”；或迁入 `wb_data::generator` 私有并加测试钉住输出 |
| **JSON/Value 解析器** | ① `wb_headless/src/json.rs`（582 行，`JsonValue` + `JsonParser` + `parse_json` + 写出器）② `wb_narrative/src/value.rs`（560 行，`Value` + `Parser` + `parse_json` + Display/规范化）③ `wb_headless/src/scenario_file.rs`（1,926 行，自定 `Value` + `Lexer` + `Parser`，`// JSON 风格 \uXXXX`） | 3 套值模型/解析器（总计 ~3,000 行），都带 `MAX_DEPTH` 防护但实现各异；新增字段/错误信息/转义规则要修三处；`wb_headless::scenario_file::Value` 与 `json::JsonValue` 同 crate 同名异构 | 提取一个零依赖 `wb_core::json`（或 `wb_api` 旁路小模块）统一 lexer/escape/depth；`wb_narrative` 与 `wb_headless` 变为薄封装或删除重复解析 |
| **十六进制辅助** | `wb_data/src/hash.rs:81 pub fn to_hex`；`wb_world/src/hash/blake3.rs` 的 `blake3_hex`（`wb_save` 重导出 `hex`）；`wb_core/src/blake3.rs:1024` 测试内 `to_hex` | 命名 `to_hex`/`hex` 不一致，小重复；无大碍 | 统一 `wb_core::hash::hex` 并由各层重导出 |
| **错误 Display 手写模式** | 22 个错误类型多为“手写 Display + `impl std::error::Error {}`”（无 thiserror）；模式统一、无复制粘贴大段，仅个别未实现 Error（见 §3.2） | 可接受（零依赖选择），但 DEV_STANDARDS §6 仍写 thiserror → 文档与实现不一致 | 更新 DEV_STANDARDS §6 为“手写 Error 枚举（零依赖）规范”，或引入 thiserror（需依赖评审） |
| **`state_hash` 命名** | `state_hash` 在 8 个文件各自定义（`wb_headless/toy.rs`、`wb_save/fixture.rs`、`wb_save/replay.rs`、`wb_sim/ai/claim.rs`、`wb_sim/ai/life.rs`、`wb_sim/story/*`、`wb_sim/econ/*`、`wb_world/hash/state.rs` 等） | 各子系统自有状态哈希合理，但全部叫 `state_hash()` 且口径各异，易与 `wb_api::StateHash`/`wb_save::state_hash_light` 混淆（`wb_world/hash/mod.rs` 文档已澄清一部分） | 在 `wb_api` 或文档登记“各 `state_hash` 口径表”，命名区分如 `subsystem_state_hash` |

### 2.5 注释与文档：`//!` 覆盖、`///` 覆盖、TODO 清单 Top 30

- **模块文档 `//!`**：全部 190+ 个 `crates/*/src/**/*.rs` 文件前 30 行均含 `//!` 模块说明（脚本缺列表为空）；crate 根文档普遍含职责/允许依赖/禁止依赖/确定性等级/模块表（如 `wb_mod/src/lib.rs:1-41`、`wb_api/src/lib.rs:1-38`），文档密度在同规模 Rust 项目中属优秀。
- **公共项 `///`**：raw grep 口径 97.8%（8,021/8,205；按 crate 95.7%–100%，见表 §6）；剔除 `pub mod x;` 与宏模板行后 99.7%；剩余 21 行“未覆盖”经人工核对全部是 `pub(crate)` 结构体字段（`wb_world/src/gen/steps_terrain.rs:17-43` 的 `Mound/Belt/StylePlan` 17 个字段、`wb_save/src/container.rs:103-105` `RawSection` 3 个字段）或跨行 `#[serde(...)]` 属性漏判（`wb_data/src/schema/creature.rs:831` 实际有 `///` 于 :826）。**编译器口径**：`missing_docs=warn` + `clippy -D warnings` 通过 ⇒ 所有对外可达公共项文档 100% 齐备。
- **注释风格**：中文注释 + 代码标识符原文，与规范一致；文档章节 `# Errors`/`# Panics`/`# Determinism`/`# Safety` 在关键 API 有使用（如 `wb_sim/src/econ/state.rs:68-76` 的 `# Panics`、`wb_sim/src/ai/rules.rs:2004-2010` 的 `# Panics`）；但并非所有 panic 点都有 `# Panics`（见 C-01）。
- **TODO/FIXME/HACK/XXX**：共 72 行命中；真实 TODO 70 行（`TODO(v0.3)` 41、`TODO(merge)` 24、其他 5）+ `XXX` 2 行均为 `\uXXXX` 转义注释误报（`wb_headless/src/scenario_file.rs:636`、`wb_narrative/src/value.rs:406`）。**FIXME = 0，HACK = 0，`todo!()`/`unimplemented!()` = 0**，全部 TODO 均在注释/文档中，无代码级未实现宏。
- **归属分布**：`wb_api 42`（41 个 `TODO(v0.3)` + 1 个表内 TODO）、`wb_sim 28`（24 `TODO(merge)` + 4 其他，集中在 `ai/mod.rs`、`ai/claim.rs`、`ai/life.rs`、`ai/rules.rs`、`ai/step.rs`、`ai/utility.rs`、`command.rs`、`freq.rs`）、`wb_headless 1`（XXX 误报）、`wb_narrative 1`（XXX 误报）；`wb_core/wb_data/wb_world/wb_mod/wb_path/wb_render/wb_save/wb_app` **0 TODO**。

**TODO 清单 Top 30（按归属与影响）**：

| # | 位置 | 内容摘要与归属 |
|---:|---|---|
| 1 | `wb_api/src/command.rs:39` | `TODO(v0.3)` CommandKind 变体清单待 12 章定稿（契约层占位） |
| 2 | `wb_api/src/command.rs:156` | `TODO(v0.3)` 取值语义/范围待 05/12 章登记 |
| 3 | `wb_api/src/command.rs:166` | `TODO(v0.3)` `SmallVec` 待依赖评审后替换 |
| 4 | `wb_api/src/command.rs:280` | `TODO(v0.3)` 其余部件待 12 章追加 |
| 5 | `wb_api/src/command.rs:354` | `TODO(v0.3)` 变体与错误码映射待 12 章定稿 |
| 6 | `wb_api/src/command.rs:361` | `TODO(v0.3)` `SectionWriter` 段写出方法签名待定稿 |
| 7 | `wb_api/src/command.rs:387` | `TODO(v0.3)` `SaveSectionProvider` 读取签名参数表未给出 |
| 8 | `wb_api/src/content.rs:9` | `TODO(v0.3)` 归属 wb_api 还是 wb_data 待主进程裁决（禁止同名双定义） |
| 9 | `wb_api/src/ids.rs:54` | `TODO(v0.3)` `WorldId` 暂取 u32，待 23 章定稿 |
| 10 | `wb_api/src/ids.rs:64` | `TODO(v0.3)` `PeerId` 是否改驻留符号（暂 u16） |
| 11 | `wb_api/src/ids.rs:72` | `TODO(v0.3)` `FaithId` 12 个域 ID 待登记 |
| 12 | `wb_api/src/ids.rs:79` | `TODO(v0.3)` `Layer` 变体待 03/09 表定义 |
| 13 | `wb_api/src/ids.rs:177` | `TODO(v0.3)` `ChunkCoord` 暂用 (u16,u16) 块索引 |
| 14 | `wb_api/src/ids.rs:216` | `TODO(v0.3)` `Aabb` 坐标系/字段名待 11 章 |
| 15 | `wb_api/src/power.rs:84` | `TODO(v0.3)` `PowerEffects` 字段集待 21 章 |
| 16 | `wb_api/src/power.rs:119` | `TODO(v0.3)` `PowerPreview` 命中预览待定稿 |
| 17 | `wb_api/src/power.rs:132` | `TODO(v0.3)` `Resolution` 字段集待 21 章 |
| 18 | `wb_api/src/power.rs:154` | `TODO(v0.3)` `PowerHandler::apply` 完整参数表待定稿 |
| 19 | `wb_api/src/ui.rs:40` | `TODO(v0.3)` `FxKind` 英文变体名/判别值 0..=7 暂定 |
| 20 | `wb_api/src/ui.rs:100` | `TODO(v0.3)` `OverlayBlend` 混合模式枚举待 10/11 章 |
| 21 | `wb_api/src/ui.rs:138` | `TODO(v0.3)` `Tool` 变体其余待 11 章 |
| 22 | `wb_api/src/ui.rs:156` | `TODO(v0.3)` `PreviewState` 字段集待 11 章（当前零字段） |
| 23 | `wb_api/src/view.rs:93` | `TODO(v0.3)` `Cue` 完整清单待 05/07/20 章 |
| 24 | `wb_api/src/view.rs:212` | `TODO(v0.3)` 分页游标/页大小与 `settlement_summary` 语义未定 |
| 25 | `wb_sim/src/ai/mod.rs:40` | `TODO(merge)` 所有待裁决/未对齐汇总见 `docs/I3_WBAI_REPORT.md` §7 |
| 26 | `wb_sim/src/ai/claim.rs:24` | `TODO(merge)` 07 Reservation 的 `(owner, job_id)` 键/TTL 回收待合并 |
| 27 | `wb_sim/src/ai/life.rs:9` | `TODO(merge)` 08 文化/信仰与 12 存档登记后定字段归属 |
| 28 | `wb_sim/src/ai/rules.rs:24` | `TODO(merge)` 目标角色 `(subject, Option<target>)` 冷却键与 `wb_data::dsl::atoms` 单一真源待合并 |
| 29 | `wb_sim/src/ai/rules.rs:33` | `TODO(merge)` 掷骰待切 `stream(seed, PLANNING, subject, tick, …)` 共享流 |
| 30 | `wb_sim/src/ai/rules.rs:2251` | `TODO(merge)` `EffectQueue` 与阶段 6 执行器尚未落地 |

其余 `TODO(merge)` 分布在 `wb_sim/src/ai/rules.rs`（:264/:836/:862/:905/:1017/:1066/:1398/:2430）、`ai/step.rs`（:18/:57/:420）、`ai/utility.rs`（:408/:855）、`ai/life.rs`（:18/:20/:193/:195）、`ai/claim.rs:31`、`wb_sim/src/command.rs:17/26`、`wb_sim/src/freq.rs:677/688`。这些都标了归属报告/裁决编号，质量尚可；建议把 41 条 `TODO(v0.3)` 与 24 条 `TODO(merge)` 同步进 `workspace/state/tasks.csv` 或 git issue，避免文档与代码双台账失联（C-13）。

### 2.6 日志 / 调试残留

- **`dbg!` = 0**；`println!`/`eprintln!`/`print!` 扫描（剔除注释后）：生产库 crate（`wb_core/wb_api/wb_data/wb_world/wb_mod/wb_path/wb_sim/wb_save/wb_render/wb_narrative`）**0 处**；`wb_app/src/main.rs` 10 处、`wb_headless/src/cli.rs` 23 处（均为 CLI 输出/错误提示，属应用边界）；`wb_headless/build.rs` 4 处 cargo 指令；10 个 `examples/bench_*.rs` 为基准打印；`wb_data/src/lib.rs:31/34` 是文档代码示例（`//!`），非实际调用。`wb_render/audio/bench.rs` 等基准用 `Instant` 仅限 bench/示例。
- 结论：没有调试残留泄漏进库代码；**但“统一日志”完全缺失**——全仓无 `tracing`/`log` 依赖、无 `--log-level`、无结构化日志 sink（详见 C-10）。库侧诊断目前依靠返回类型 `Diag`/`ContentDiagnostic`/`FreqIssue`/`Assumption` 等值对象，设计上可行；但 `DEV_STANDARDS §7` 仍写“使用 tracing（及 tracing-subscriber）做结构化日志；wb_headless 支持 --log-level 与 --json”，需要么落地一个零依赖日志 trait（放 `wb_core`），要么修订规范。

<!-- APPEND-2 -->

---

## 3. API 规范

### 3.1 `pub` 面最小化（每 crate 统计）

| crate | `pub` 项 | `pub` 字段 | `pub use` 行 | `pub fn` | `pub(crate) fn` | 私有 `fn` | 评价 |
|---|---:|---:|---:|---:|---:|---:|---|
| `wb_api` | 108 | 112 | 7 | 3 | 0 | 64 | 纯类型/宏生成 newtype；`lib.rs:49-54` **6 处 `pub use module::*;`** |
| `wb_app` | 27 | 20 | 0 | 13 | 0 | 18 | 应用装配层，公开 `DEMO_*` 常量与 `SceneFrame` 等；`SceneFrame` 属渲染帧契约却位于 app 层（B 线亦提） |
| `wb_core` | 245 | 13 | 10 | 74 | 0 | 212 | 公共设施合理；存在若干仅内部用的 `pub fn` |
| `wb_data` | 378 | 433 | 12 | 172 | 0 | 111 | 大量 schema 字段本就是公开数据模型；但 `try_smoke_scenarios` 等测试辅助也 `pub` |
| `wb_headless` | 127 | 312 | 8 | 77 | 0 | 152 | CLI 报告结构大量 `pub` 字段（可序列化 DTO，合理）；`parse_args` 等边界函数 `pub` |
| `wb_mod` | 266 | 143 | 11 | 148 | 0 | 129 | 新合入；大量内部管线 fn 仍 `pub`（如 `build_pack`/`apply_inner` 家族） |
| `wb_narrative` | 310 | 102 | 9 | 131 | 0 | 98 | 同上 |
| `wb_net` | 0 | 0 | 0 | 0 | 0 | 0 | 占位 |
| `wb_path` | 279 | 91 | 8 | 163 | 0 | 118 | `pub(crate)` 为 0，内部工具全 `pub` |
| `wb_render` | 903 | 282 | 21 | 238 | 0 | 209 | 最大暴露面之一；渲染数据契约多可理解，但内部辅助函数未收窄 |
| `wb_save` | 441 | 220 | 19 | 214 | 3 | 123 | 含新增 timeline 模块；`SaveBuilder`/`SaveReader` 公共面较宽 |
| `wb_sim` | 1,613 | 872 | 46 | 647 | 2 | 580 | **pub 项/字段/函数均为全仓第一**（poli 合入后继续增长） |
| `wb_world` | 954 | 435 | 34 | 420 | 32 | 416 | 唯一较多用 `pub(crate)` 的 crate（32），其余 12 个 crate 合计仅 5 |
| **合计** | **5,651** | **3,035** | **185** | **2,300** | **37** | **2,259** | `pub(crate) fn` 仅占函数总数 0.8% |

**判断**：`DEV_STANDARDS §3.4` 明写“对外暴露面尽量窄，内部用 `pub(crate)`”。当前 **`pub fn` 2,300 : `pub(crate) fn` 37 ≈ 62:1**，绝大多数内部 helper、构建步骤、解析器中间类型都直接 `pub`，公共 API 实际是“整个 crate 全公开”。影响：① 后继重构（改签名/拆模块）随时构成 breaking change，难以判断谁在依赖；② 文档/IDE 自动补全噪声大；③ 无 API 快照门禁，`wb_api` 的“公共字段只增不改”只能靠人记。**正面项**：`#[non_exhaustive]` 属性 17 处集中用在契约枚举（`wb_api` 8 处、`wb_core::CoreError`、`wb_save` 错误/Core 类型、`wb_world::EditError` 等），减少了一部分扩展破坏；`wb_api` 顶层 `WB_API_VERSION = 1` 且有版本规则文档（`wb_api/src/lib.rs:57-60`）。
**附加问题**：`wb_api/src/lib.rs:49-54` 对 6 个模块全部 `pub use module::*;`（`command/content/ids/power/ui/view`）——通配重导出使公共命名空间边界不可见、后续新增同名项会静默冲突，也给 API diff 审阅带来噪声；`wb_world/src/lib.rs:119-121` 的 `pub mod worldgen { pub use crate::r#gen::*; }` 是 `r#gen` 的关键字别名模块（有意设计，有注释说明），不算缺陷，但同样让对外命名空间以通配方式展开。

### 3.2 错误类型与 `Option`/`Result` 一致性

**错误类型盘点（22 个自定义错误/错误别名）**：

| crate | 错误类型（位置） | Display | `std::error::Error` | 备注 |
|---|---|---|---|---|
| `wb_api` | `SaveError(pub &'static str)`（`command.rs:356`） | ❌ | ❌ | 仅承载静态码；契约层可接受但无 trait 集成 |
| `wb_core` | `CoreError`（`error.rs:14`，`#[non_exhaustive]`） | ✅ | ✅ | 规范 |
| `wb_world` | `WorldError`（`error.rs:11`）、`GenError`（`gen/mod.rs:116`）、`EditError`（`edit/op.rs:810`，`#[non_exhaustive]`）、`StampError`（`edit/op.rs:933`） | ✅✅✅❌ | ✅✅✅❌ | `StampError` 仅 `impl StampError` 辅助方法，无 Display/Error |
| `wb_data` | 无统一 Error 枚举；校验用 `ContentDiagnostic`（诊断列表），patch/load 用 `Result<_, String>` | — | — | `apply_patch -> Result<(), String>`（`load.rs:962`） |
| `wb_path` | 无 Error 枚举（查询/构建返回 Option/哨兵） | — | — | 可接受（热路径零分配） |
| `wb_sim` | `BoardError`（`ai/claim.rs:72`）、`RuleIndexError`（`ai/rules.rs:1705`）、`FreqTableError`（`freq.rs:476`）、`LifeAuditError`（`life/mod.rs:1485`）、`StoryError`（`story/mod.rs:90`）、`WheelError`（`timewheel.rs:118`）、`CondError = &'static str`（`ai/rules.rs:403`） | ✅✅✅✅✅✅ alias | ✅✅✅**❌**✅✅ — | `LifeAuditError` 有 Display 但**无 `std::error::Error` impl**；`CondError` 为字符串别名 |
| `wb_save` | `LoadError`、`BuildError`（`error.rs:71/269`，`#[non_exhaustive]`）、`ReplayError`（`replay.rs:736`） | ✅✅✅ | ✅✅✅ | 规范；且携带期望/实际/偏移上下文 |
| `wb_mod` | `Diag`（`diag.rs:119`）、`DecodeError`（`moddata.rs:42`）、`BuildFailure`（`overlay.rs:354`） | ✅✅✅ | ✅✅✅ | 规范；`version::SemVer::parse/RangeExpr::parse -> Result<Self, String>`（`version.rs:36/194`） |
| `wb_narrative` | `GatewayError`、`ProviderError`（`gateway.rs:100`/`provider.rs:91`）、`ParseError`（`value.rs:256`） | ✅✅✅ | ✅✅✅ | 规范 |
| `wb_render` | `AnimError`（`anim.rs:182`） | ✅ | ✅ | 规范 |

**结论**：主链路错误类型质量高（带上下文、`#[non_exhaustive]`、实现 `Error`）；**不一致点**：① 3 个错误类未接入标准 Error/Display（`wb_api::SaveError`、`wb_world::StampError`、`wb_sim::LifeAuditError`），1 个为 `&'static str` 别名（`CondError`）；② **`Result<_, String>` 共 67 处**（`wb_headless 52`、`wb_data 8`、`wb_world 4`、`wb_mod 2`、`wb_app 1`、`wb_sim 1`）；其中 `wb_headless`/`wb_app` 属 CLI/应用边界（DEV_STANDARDS §6 允许汇总展示，但仍有 11+1 个 `pub fn` 暴露 String 错误），而库内部/库公共 API 用 String 错误的有：`wb_data::load::apply_patch`（`load.rs:962`）、`wb_mod::version::{SemVer::parse, RangeExpr::parse}`（`version.rs:36/194`）、`wb_sim::econ::state::check_conservation`（`econ/state.rs:167`）、`wb_data::index::try_smoke_scenarios`（`index.rs:1379`）；③ DEV_STANDARDS §6 仍要求 `thiserror`，而实现选择“零第三方、手写 Display+Error”未回写规范（属于 C-05/C-12）。④ `Option`/`Result` 混用：`Q12::from_f64 -> Option`（`wb_core`）、`wb_data::Q12::from_f64 -> Option`、`try_* -> Result` 约定总体一致；`Q12::from_f64(...).expect(...)` 是把可恢复 Option 直接变 panic 的典型点（`wb_data/src/generator.rs:123`）。

**生产 `unwrap()`/`expect()`/`panic!()` 全量清单（20 行，人工甄别）**：

| 位置 | 形态 | 上下文与判断 |
|---|---|---|
| `wb_core/src/blake3.rs:302` | `.expect("while 条件保证 input.len() > BLOCK_LEN")` | 循环不变式；缺 `// invariant:` 字样（规范要求）→ 可补注释或用 `split_first_chunk` 替代 |
| `wb_data/src/generator.rs:123` | `Q12::from_f64(v).expect("valid Q12")`（私有 `q(v)` 助手） | 常量/生成器输入；失败会 panic；宜 `unwrap_or(Q12::ZERO)` 或返回 Result |
| **`wb_data/src/generator.rs:157`** | **`pub fn serialize_ron<T>(v:&T)->String` 内 `ron::ser::to_string_pretty(...).expect("serialize")`** | **公共 API 可 panic、无 `# Panics` 文档 → 红线（C-01）**；应返回 `Result<String, ron::Error>` 或文档化 + 永不触发的证明 |
| `wb_data/src/index.rs:1399` | `s.hunger = Q12::from_f64(0.6).unwrap()` | 位于 `pub fn try_smoke_scenarios`（`:1379`，文档承诺“不 panic”）；虽 0.6 恒成功，但违反红线且是生产库里的烟测辅助（C-01/C-09）→ 改 `Q12::from_f64(0.6).unwrap_or(Q12::ZERO)` 或常量 `Q12(2458)` |
| `wb_mod/src/deps.rs:521` | `.find(...).expect("non-empty remaining")` | 软环回退分支；图非空不变式，缺 `// invariant:` |
| `wb_mod/src/manager.rs:123` | `self.pack.as_ref().expect("pack set above")` | 刚 `Some(pack)` 赋值后；不变式清晰，缺 `// invariant:` 注释 |
| `wb_mod/src/manifest.rs:306/309` | `RangeExpr::parse("^1.0"/"^0.1").expect("static range")` | 静态字符串应恒可解析；更好是 `const`/单元测试钉住 |
| `wb_mod/src/patch.rs:766` | `m.iter().next().expect("len==1")` | 前置 `if m.len()==1` 守卫；缺 `// invariant:` |
| `wb_narrative/src/value.rs:380/457/482/496` | `self.expect(b'"')?` ×4 | **误报**：这是 `Parser` 的方法名 `expect`，不是 Option::expect；建议改名 `expect_byte` 避免扫描/阅读歧义 |
| `wb_path/src/flow.rs:366` | `region.local_index(g).unwrap()` | 目标集构建时已校验区域内；热路径 unwrap 失败即 panic；建议 `let Some(i)=… else { continue }` 或带入集断言 |
| `wb_path/src/queue.rs:707` | `self.slots.get_mut(&entity).expect("picked entity exists")` | `pick_next` 刚返回的实体；不变式，缺 `// invariant:` |
| `wb_save/src/fixture.rs:271` | `.expect("invariant: TestSim dimensions must be non-zero multiples of 32")` | `TestSim` 是 `pub mod fixture`（生产库公开 API），`expect` 有 `invariant:` 字样但无 `# Panics` 节；且测试夹具不应在生产库（C-09） |
| `wb_save/src/fixture.rs:538` | `.expect("invariant: TestSim state is always encodable")` | 同上 |
| `wb_sim/src/ai/rules.rs:2010` | `Self::build(RULES).expect("built-in RULES table must be valid")` | `from_builtin` 文档有 `# Panics` + 注释 `// invariant:`，且有单测钉住 → **合规** |
| `wb_sim/src/ai/step.rs:331` | `panic!("AiState::new: {err}（n_slots=…）")` | `AiState::new` 文档有 `# Panics` 且建议改调 `JobBoard::try_new`（`:236-240`）→ **合规（文档化编程错误）**；仍建议提供 `try_new`（C-13 备注） |
| `wb_sim/src/econ/state.rs:77` | `.expect("FREQ_TABLE 缺少 …")` | `spec_for` 有 `# Panics` 文档 → **合规** |

合计：实质 `Option::unwrap` **2 处**（`index.rs:1399`、`flow.rs:366`）、实质 `Option::expect` **13 处**（其中公共 API 且无 `# Panics` 的：`generator.rs:157`；另有 `manifest.rs:306/309` 两处）、`panic!` **1 处**（已文档化）、误报 4 处（`Parser::expect`）。16 处实质命中中 **3 处合规**（`ai/rules.rs:2010`、`ai/step.rs:331`、`econ/state.rs:77`，均有 `# Panics`/`// invariant:` 或单测钉住），**其余 13 处**需改写为 `?`/`let … else`/`unwrap_or`，或按 §6 补 `// invariant: <理由>` 与 `# Panics`。相比 D 线只聚焦“可达崩溃”，C 线判定的问题是**多数不变量 expect 缺规范要求的 `// invariant:` 标注，且 `serialize_ron` 把可失败序列化变成无文档 panic**。

### 3.3 签名规范：参数个数、布尔参数、过长签名

- 参数 ≥8 的 27 个函数见 §2.3；最大 15 参数（`apply_inner`），其次 13（`apply_list`）、12（`from_parts`）。`#[allow(clippy::too_many_arguments)]` 32 处与之对应。**最小修法**：把“映射/集合/配置/输出槽”等 3 个以上相关参数收拢为借用结构体（`ApplyCtx<'a>{creatures,creature_idx,rules,rule_idx,meta,enabled,capabilities,game_version}`、`CheckCtx`、`FlowConfig`、`PathQueueConfig`、`ReactionCtx`），预计可消掉 32 处 allow 中至少 20 处并提升可读性。
- **布尔参数**：54 个函数含 bool 参数（仅 3 个 ≥2 个）：`blob_mask(8×bool)` 建议改 `u8` bitmask 或 `[bool;8]`；`rx(…, bool, bool, …)`（`wb_world/src/elem/table.rs:1327`）与 `with_flags`（`wb_headless/src/driver.rs:117`）建议具名枚举以避免“魔法 bool”。
- 过长签名（按行宽）主要由 `pub fn try_smoke_scenarios` 等格式化折行控制；无单行 >100 字符（rustfmt 保证）。函数签名返回类型一致使用 `Result<T, E>`/`Option<T>`；没有返回裸哨兵 `-1` 的公共 API（抽查）；`wb_path::PassGrid::stand` 等返回 `Option` 合理。

### 3.4 trait 命名、文档、`must_use`、`#[non_exhaustive]`、版本注释

- **trait 共 22 个**：`wb_api` 7（`HookHost`、`SectionWriter`、`SnapshotSource`、`SaveSectionProvider`、`PowerHandler`、`ViewSource`、`WorldView`）、`wb_core` 1（`Digest32`）、`wb_headless` 1（`SimDriver`）、`wb_narrative` 1（`NarratorProvider`）、`wb_path` 1（`PassGrid`）、`wb_render` 1（`AudioBackend`）、`wb_save` 1（`ReplaySim`）、`wb_sim` 4（`FreqSpecExt`、`FaithProjection`、`SystemExecutor`、`PhaseObserver`）、`wb_world` 4（`EditObserver`、`BridgeSink`、`TileRead`、`HotSource`、`HashPart`）——合计 7+1+1+1+1+1+1+4+5 = **22**，与 `grep 'pub trait '` 计数一致。命名均为 `<角色>` 无 `I` 前缀/`Trait` 后缀；`#[must_use]` 176 处、`#[non_exhaustive]` 属性 **17 处**（另有 6 处 `finish_non_exhaustive()` 调用，非属性）。**不足**：`#[must_use]` 覆盖不均——纯查询型 `pub fn`（如 `FlowField::hash`、`Cell::at`、`PassGrid::*` 默认实现）未逐一标注（无法从 grep 证明全无，但抽查存在缺失）；契约枚举 `wb_sim`/`wb_world` 的公共错误/状态枚举多数未加 `#[non_exhaustive]`（只有 `EditError` 等少数）；建议 CI 用 `clippy::must_use_candidate` 检查（需 `-- -W clippy::must_use_candidate` 试跑后选择性加 allow/标注，不是直接启用）。
- **版本/兼容注释**：`wb_api/src/lib.rs:57-60` 定义 `WB_API_VERSION=1` 并注明“公共字段/枚举变体只做加法”；`wb_save` 格式头有 `FORMAT_MAJOR/MINOR`；`wb_mod` 有 `SemVer`/`RangeExpr`。但公共类型上未见逐项“自 vX 新增”的版本注释（TBD 阶段可接受，属 P2 观察项）。

<!-- APPEND-3 -->

---

## 4. 可维护性 / 演进

### 4.1 crate 级文档、模块 README、文档目录

- **crate 根文档**：13/13 crate 的 `lib.rs` 首 30 行有 `//!` 说明职责、允许/禁止依赖、确定性等级；`wb_api`、`wb_data`、`wb_sim`、`wb_mod`、`wb_render`、`wb_save` 还带模块表或“未闭合项”清单（如 `wb_mod/src/lib.rs:31-41`、`wb_data/src/lib.rs:52-56`）。这是维持大规模协作的关键资产。
- **每 crate README**：`find crates -iname 'README*'` = **0**；所有说明集中在 `game/README.md`（150 行）+ `docs/`（共 32 份 `.md`：`ARCHITECTURE.md` 232 行、`DEV_STANDARDS.md` 408 行、`TESTING.md` 348 行、`GLOSSARY_LINKS.md`、`MODDING_TEMPLATE.md`、`SCHEMA_CREATURE_RULES_DRAFT.md`、`TOOLCHAIN_COMPLIANCE_REPORT.md`、`PATROL_D_FIX_REPORT.md` 及 24 份 `I*` 报告/修复报告，含新增 `I6_POLI_REPORT.md`/`I6_TIMELINE_REPORT.md`/`I2_WBMOD_REPORT.md`）。缺 crate 级 README 对新人（或后续子进程）定向一个 crate 不够友好，但有集中文档 + `//!` 兜底，属 P2。
- **文档漂移（C-12）**：`README.md:68-73` 仍把 `wb_world`/`wb_sim`/`wb_path`/`wb_data` 写成“I0 占位（I1/I2/I3）”，与 `f888a23` 实际 1.8 万–4.7 万行实现严重不符；`README.md:61` 仍称 `wb_mod`/`wb_narrative` 为占位；`crates/wb_narrative/Cargo.toml:3` 描述仍带“（CONTRACTS-R0 C-03/CRATE-12；占位）”（已 8,214 行实现）；`crates/wb_headless/Cargo.toml:3` 描述列 `longrun/bench/replay/dump`，而 `cli.rs:668-680` 实际子命令仅 `scenario, bench, list, version, help`；`wb_data/Cargo.toml:21` 与 `wb_data/src/hash.rs:16` 的“待 wb_core blake3 切换”注释已过期；`wb_world/src/hash/mod.rs:21` 一边说“本模块过渡唯一副本…待合并后改为重导出”，同目录 `blake3.rs:1-13` 已声明完成切换——同一模块内自相矛盾。
- **代码-文档耦合**：多个 crate 头注明言“开放项见 `docs/I*_REPORT.md` §X”，这类引用在快速合并中容易失效（上面即两例）；建议在 CI 加“文档路径/锚点存在性”检查（可检查 `docs/<name>.md` 文件存在；锚点检查成本高可先文件级）。

### 4.2 ADR / 决策记录与代码耦合

- `E:/新worldbox项目调查/参考项目/.agents/notes/` 共 23 篇（implemented 19、proposed 1、rejected 3），其中仅 3 篇 process note 明确涉及 game 仓（`2026-12-17-concurrency-and-implementation-workflow.md`、`2026-12-17-github-backup-policy.md`、`2026-12-18-cleanup-deletion-and-version-discipline.md`）；game 仓 `docs/` 无 ADR 目录/编号（`DEV_STANDARDS §13` 自述“ADR 编号待 `DECISIONS-BASELINE.md` 定稿后对齐”）。
- 实践上 `docs/I*_REPORT.md` 的“未闭合项/open 项”与代码内 `TODO(v0.3)`/`TODO(merge)`/头注“见 I*_REPORT”承担了 ADR 功能；对当前高速迭代足够，但存在**三方不同步**风险（报告、TODO 注释、Cargo 描述/README 各自漂移，已在 C-12 出现）。建议：在 `game/docs/` 建轻量 `docs/adr/NNNN-*.md`（或把 `.agents/notes` 中与 game 相关条目的摘要复制/链接进 `game/docs/DECISIONS.md`），每个非平凡决定一条；巡检脚本检查“头注引用 `docs/xxx.md` 存在”。（C-18）

### 4.3 测试命名与组织规范

- **规模与分布**：`#[test]` 1,361 个（grep；较 `3442e42` 的 1,145 增加约 19%）；测试 LOC 69,054（39.2%）；集成测试 20 个文件分布在 10 个 crate（`wb_api/tests/size_report.rs`、`wb_app/tests/screenshot_regression.rs`、`wb_core/tests/{hash,math,q12,slotmap}_properties.rs`、`wb_data/tests/{hash_and_dsl,index_match,patch_and_content,pipeline}.rs`、`wb_headless/tests/cli.rs`、`wb_mod/tests/{common/mod,deps_plan,manager_reload,overlay_pipeline}.rs`、`wb_narrative/tests/narrative.rs`、`wb_save/tests/save_contract.rs`、`wb_sim/tests/pipeline_smoke.rs`、`wb_world/tests/{property,terrain_contract}.rs`）；`#[ignore]` 6 个均写明运行命令（5 个手动 release 微基准 + 1 个 GPU 截图回归）；`wb_core/benches` 5 组 + `wb_path/benches/path_bench.rs`；10 个 `examples/bench_*.rs`。
- **组织**：以“内联 `#[cfg(test)] mod tests`（文件尾）”为主 + 必要集成测试；`wb_mod` 抽了 `tests/common/mod.rs` 复用夹具，其余 crate 的集成测试各自复制加载路径（`wb_data/tests/*.rs` 4 处重复 `Path::new(env!("CARGO_MANIFEST_DIR")).join("data")`：`hash_and_dsl.rs:10`、`index_match.rs:14`、`patch_and_content.rs:11`、`pipeline.rs:15`；`wb_mod/src/hash.rs:272` 单测、`wb_mod/tests/common/mod.rs:10` 也各写一遍）→ 建议各 crate `tests/common` 或 `wb_testkit`（开发规范禁止清单 #16 已提到 `wb_testkit` 但尚未创建）。
- **命名**：无 `test_` 强制前缀（仅 3 个 `fn test_`）；主流为“主题前缀 + `_t0_`/场景”——`wb_sim` 163 个 `t0_`、13 个 `t1_`；`wb_render` 94 个 `t0_`；`wb_data` 42 个 `t0_`、21 个 `t6_`；`wb_save` 63 个 `t0_`；`wb_path` 55 个 `t0_`；`wb_mod` 30 `t1_`/21 `t0_`/13 `t2_`/9 `t3_`；`wb_headless` 以 `cli_/bench_/ron_` 等场景名为前缀；`wb_core` 按模块主题命名；`wb_world` 以 `set_/rehydro_/reaction_/proptest_` 等前缀。风格大致“模块内主题_行为”，但 `t0_/t1_/t6_` 这类层级/任务编号前缀语义未在 `docs/TESTING.md` 文档化，跨 crate 不一致（`wb_narrative`/`wb_headless` 不用）→ 属 P2，建议 `TESTING.md` 写清命名约定或统一去掉 tN 前缀。
- **超巨型测试文件**：`wb_sim/src/story/tests.rs` 5,030 行、`wb_world/src/edit/tests.rs` 3,908、`wb_sim/src/poli/tests.rs` 2,433、`wb_sim/src/life/tests.rs` 2,022、`wb_world/src/gen/tests.rs` 1,958、`wb_render/src/audio/tests.rs` 1,854、`wb_world/src/elem/tests.rs` 1,819、`wb_narrative/tests/narrative.rs` 2,156、`wb_headless/tests/cli.rs` 1,617、`wb_world/src/hash/tests.rs` 1,643；测试文件体量已接近/超过生产 god module，建议按子场景拆 `tests/<topic>/mod.rs`（或保留在 `tests/` 目录下多文件），降低单文件编辑冲突与 review 负担（C-15）。
- **特性**：无 `proptest`/`insta` 依赖（`CI` 环境变量预留但未启用，与 TOOLCHAIN 决策一致）；`wb_core/tests/*_properties.rs`、`wb_world/tests/property.rs` 是手写确定性属性/随机测试；`wb_app/tests/screenshot_regression.rs` 因需 GPU/窗口默认 `#[ignore]`；`wb_world/src/hash/tests.rs` 1,643 行含官方向量与金值测试。正面项：测试数量与覆盖面是当前工程最扎实的部分，且 `#[ignore]` 使用纪律良好（全部带原因与命令）。

### 4.4 依赖注入 / 可替换性 / 全局状态

- **全局状态**：生产库仅 1 处进程级可变/懒初始化状态——`wb_app/src/lib.rs:469-473 pub fn default_atlas() -> &'static AtlasData { static ATLAS: OnceLock<AtlasData> = OnceLock::new(); ATLAS.get_or_init(generate_atlas) }`（视图/应用层，非模拟内核，可接受；且另有 `build_scene_with_atlas(camera, world, tick, atlas)` 显式注入版本，可测性尚可）。库 crate 中无 `thread_local!`、`lazy_static`、`static mut`；`static` 其余 4 处均为不可变常量表：`wb_render/src/audio/event.rs:158 EVENT_SAMPLES`、`wb_sim/src/econ/recipe.rs:44 RECIPES`、`wb_sim/src/story/sift.rs:730 STORY_PATTERNS`、`wb_world/src/elem/table.rs:1466 REACTION_TABLE`——确定性友好。`wb_headless/src/cli.rs:895-898`、`wb_app/src/main.rs:216-218` 有 `std::fs`（边界层合理）；`wb_data/src/load.rs` 7 处 `fs`（I/O 集中在加载模块，可替换性尚可但无 `ContentSource` trait）。
- **对具体实现的直接依赖**：`wb_sim` 通过 `use wb_x as _;` 声明 `wb_world/wb_path/wb_data` 但目前并不调用（§1.4）；`wb_headless` 仅调 `wb_core`（4 处 ref）其余 6 边占位，仍用 `ToyDriver`；`wb_save` 与 `wb_world` 直接耦合 `TerrainBase`/`ChunkHot` 字节布局（B 线已述）；`wb_mod` 的 `ModSysId` 本地占位待切 `wb_core::SystemId`（`sysid.rs:7-8`）。这些“半接线”状态让“替换实现/接入真实内核”时必须同时改依赖清单与占位注释，建议为每条占位边加 `// PLACEHOLDER-EDGE(task-id)` 并纳入自动检查（禁止长期残留）。
- **可替换性正面**：`wb_api` 提供 22 个 trait（`ViewSource`/`WorldView`/`PowerHandler`/`SimDriver`/`PassGrid`/`ReplaySim`/`NarratorProvider`/`AudioBackend`/`SystemExecutor`/`PhaseObserver`/`EditObserver`/`BridgeSink`/`TileRead`/`HotSource`/`HashPart`/`Digest32` 等），其中 `wb_headless::SimDriver` 让无头 runner 有望替换 `ToyDriver`；`wb_save::ReplaySim` 泛型允许夹具 `TestSim` 或真实 sim 注入；`wb_render::AudioBackend` 为后续 kira/bevy_kira 留口。不足是 `wb_sim` 内部直接 `use super::…` 具体类型较多，没有聚合根 `Simulation`（B 线已述，属跨线共性）。

### 4.5 feature flag 清晰度

- 全仓唯一 feature：`wb_app/Cargo.toml:41 bevy_view = ["dep:bevy"]`，`default = []`；`#[cfg(feature = "bevy_view")]` 仅 3 处 `wb_app/src/main.rs`（25/29/46）。注释解释充分（启用命令、最小 Bevy 特性集、`wb_render` 零 Bevy 约束）。
- 风险：CI 的 `fmt`/`clippy`/`test` 均不启用该 feature，`bevy` 依赖是否仍兼容 `=0.20.1` API、feature 分支是否产生 warning 未被门禁覆盖；`cargo clippy --all-features` 会拖 264 个 Bevy 包（可接受作为可选 CI job 或按周自托管）。其余 12 crate 无 feature、无 `cfg(target_*)`（仅 `wb_core/wb_data` 有 4 处 `#[cfg(target_pointer_width = "64")]` 的测试/指针宽度守卫，合理）。

### 4.6 Cargo workspace 布局合理性

- 13 active crate（`wb_core, wb_api, wb_data, wb_path, wb_world, wb_mod, wb_render, wb_sim, wb_save, wb_net, wb_narrative, wb_app, wb_headless`）+ 保留名 `wb_script` 不创建；无循环依赖（`cargo tree` 与 CI `deps` job 校验）；依赖方向合理（`wb_render` 零第三方；Bevy 只在 `wb_app` 可选；`wb_sim` 不依赖 `wb_save`/`wb_render`）。
- 体量分布（`f888a23`，总 LOC / 生产 LOC）：`wb_sim` 47,580/24,766（27.0%）、`wb_world` 32,312/18,181（18.3%）、`wb_render` 18,673/13,888（10.6%）、`wb_data` 15,068/12,478（8.6%）、`wb_save` 14,550/8,413（8.3%）、`wb_mod` 9,736/7,169（5.5%）、`wb_headless` 9,350/6,000（5.3%）、`wb_core` 9,503/4,148（5.4%）、`wb_narrative` 8,214/5,237（4.7%）、`wb_path` 7,810/4,527（4.4%）、`wb_api` 2,157/1,401（1.2%）、`wb_app` 1,174/865（0.7%）、`wb_net` 17/17（0.01%）。`wb_sim`/`wb_world` 两 crate 占 45%；随 poli/timeline/hash 合入仍增长，建议内部模块边界定期盘点（B 线负责分层，C 线提示文件级拆分）。
- **职责重叠（可维护性视角）**：哈希相关逻辑出现在 5 个 crate（`wb_core::blake3/hash`、`wb_world::hash`、`wb_save::world_hash` 与 re-export、`wb_data::hash`、`wb_mod::hash`、`wb_narrative::hash`）——经 `d7f7d78` 收口后方向正确，但文档/依赖仍需同步；Q12 在 3 个 crate；JSON 值模型在 2 个 crate 3 处；`wb_headless` 里 `report`/`json`/`scenario_file` 三个大文件互相引用（`report.rs` 1,525 生产行）。`wb_render` 同时含渲染数据 + 音频（11k 行）+ UI 布局 + 图集元数据（B 线建议拆 audio 子 crate，C 线认同从“写代码的人一次要理解多少”角度应拆分）。
- **开发规范偏差**：`DEV_STANDARDS §3.4` 的 800 行/60 行建议值与实际严重偏离（35 文件 prod>800、162 函数>60 行）；建议不是硬堵（会窒息迭代），而是**基线冻结 + 新增 ratchet**：禁止允许清单之外的新文件/新函数超阈、每阶段拆分 Top 10。
- **基准产物入库（C-20）**：`crates/*/results/*.txt` 共 **55 个文件、167,321 字节**已被 git 跟踪（`git ls-files 'crates/*/results/*' | wc -l = 55`），分布 wb_core/wb_data/wb_headless/wb_mod/wb_narrative/wb_path/wb_render/wb_save/wb_sim 等；`wb_sim/poli/bench.rs:414` 与 `wb_save/timeline` 会向 `CARGO_MANIFEST_DIR/results` 写新结果。建议移入 `docs/evidence/`/`reports/` 或 `.gitignore`（仅保留签名的结果摘要），避免每次跑 bench 污染工作区与 merge 冲突。

### 4.7 构建时间粗测

- 在 `3442e42`（150k LOC 时）用全新 `CARGO_TARGET_DIR='E:\rust\target-patrol-c-build'` 跑 `cargo build --workspace --locked`：**real 1m14.06s**（`Finished dev profile [optimized + debuginfo]`；`dev.opt-level=1` 增加编译成本但利于测试速度）。
- 增量：`cargo clippy --workspace --all-targets --locked` 在已编译 target 上 3.23s–9.52s；冷 clippy（`3442e42`，仅 15 个第三方包）22.64s。`f888a23` 规模增长约 17% 后预计冷构建 ~85–90s，仍属健康；`wb_render/src/audio/table.rs`（4,116 行数据）与 `wb_sim` 巨型文件是主要编译单元耗时来源，拆分/生成大表可降低并行粒度浪费。

<!-- APPEND-4 -->

---

## 5. 问题清单（P0 / P1 / P2）

> 分级口径按任务书：**P0** = 违反红线（unsafe、公共 API panic、明显 bug 级质量问题）；**P1** = 影响可维护性/易导致后续大规模修改出错，需 1–2 个迭代内处理；**P2** = 规范/整洁度改进。每条给出证据、影响、最小修法与建议子任务切分。行号以 `f888a23` 为准；主线仍会移动，修复前先 `git pull --ff-only` 复核。

### P0（1 条）

**C-01 [P0] 生产库代码 `unwrap/expect` 违纪（含 2 处公共 API：无 `# Panics` 的 `expect` 与承诺“不 panic”的 `.unwrap()`）**
- 证据：
  - `crates/wb_data/src/generator.rs:155-157`：`pub fn serialize_ron<T: Serialize>(v: &T) -> String { ron::ser::to_string_pretty(v, pretty()).expect("serialize") }` —— 公共 API，无 `# Panics`，无 `Result`。
  - `crates/wb_data/src/index.rs:1379-1399`：`pub fn try_smoke_scenarios(...) -> Result<Vec<SmokeScenario>, String>`，文档注释（:1378）写“所需具体生物缺失时返回 `Err`（不 panic）”，但函数体内 `s.ctx.hunger = Q12::from_f64(0.6).unwrap()`（:1399）。
  - 其余生产不变量 `expect`：`wb_data/src/generator.rs:123`（私有 `q(v)`）、`wb_mod/src/deps.rs:521`、`wb_mod/src/manager.rs:123`、`wb_mod/src/manifest.rs:306/309`、`wb_mod/src/patch.rs:766`、`wb_path/src/flow.rs:366`（`.unwrap()`）、`wb_path/src/queue.rs:707`、`wb_save/src/fixture.rs:271/538`、`wb_core/src/blake3.rs:302` —— **均未按 `DEV_STANDARDS §6` 写 `// invariant: <理由>`**；`wb_mod/src/manifest.rs:306/309` 可用常量替代；`wb_save/src/fixture.rs` 本身是测试夹具却编入生产库（见 C-09）。`wb_narrative/src/value.rs:380/457/482/496` 的 `self.expect(b'…')?` 是方法名，属误报（见下“最小修法”改名）。
  - 对照条款：`docs/DEV_STANDARDS.md §6`（“`unwrap()`/`expect()` 禁止出现在库代码的可恢复路径…`expect()` 仅用于‘加载期已校验、构造后不可违反’的不变量，并写 `// invariant: <理由>`”）与 §11 禁止清单 #2。
- 影响：a) `serialize_ron` 在极端输入下可能把可恢复错误变进程崩溃，且调用方无法得知；b) `try_smoke_scenarios` 是生产导出 API，文档与实现自相矛盾，并硬编码 `"wolf_grey"`/`"bison"` 等示例 id；c) 大量无标注 expect 让“是否真不变量”只能靠人逐行审计，后续合并/重构时极易变成真 panic（主线高速合并下这是现实风险）；d) 当前唯一理由“它不会失败”没有测试/类型约束保护。
- 最小修法：
  1. `serialize_ron` 改签名 `pub fn serialize_ron<T: Serialize>(v:&T) -> Result<String, String>`（或 `ron::Error`）；调用方（`generator.rs` 内 2 处 + 测试）`?`/`unwrap_or_default()`；补 `# Errors` 文档。若坚持不失败，则改为 `match` 回退 + `debug_assert!` 并加 `# Panics` 与单测证明。
  2. `index.rs:1399` 改 `Q12(2458)`（`0.6*4096=2457.6→2458`，与 `q12` 舍入一致）或 `Q12::from_f64(0.6).unwrap_or(Q12::ZERO)`；更彻底：把 `try_smoke_scenarios` 与 `SmokeScenario` 移出生产 `index.rs` 到 `#[cfg(test)]`/`tests/`（见 C-09）。
  3. 其余 13 处：能改 `?`/`let Some(..) else`/`unwrap_or` 的改掉（`flow.rs:366`、`generator.rs:123`）；不能改的按规范逐处补 `// invariant: …` 并在函数文档加 `# Panics`（`blake3.rs:302`、`deps.rs:521`、`manager.rs:123`、`patch.rs:766`、`queue.rs:707`、`fixture.rs:271/538`）；`manifest.rs:306/309` 改为 `static`/`OnceLock` 预解析或常量表达式；`wb_narrative/src/value.rs` 的 `Parser::expect` 建议改名 `expect_byte` 消除扫描误报。（`ai/rules.rs:2010`、`ai/step.rs:331`、`econ/state.rs:77` 已合规，保留。）
- 子任务切分：`C-01a` wb_data serialize_ron + q() + try_smoke_scenarios 迁移（1 个子进程，改动<100 行 + 测试）；`C-01b` wb_mod/wb_path/wb_core 不变量 expect 清理与注释（1 个子进程）；`C-01c` 上线“生产 unwrap/expect/panic 扫描”到 `verify_all.mjs`/CI（见 §5 自动检查项）。

### P1（10 条）

**C-02 [P1] `#[allow]` 治理不合规（39 处中 31 处无 `// reason:`；≥1 处确定冗余；2 处模块/crate 级；3 处测试重复）**
- 证据：§1.3 全量清单。`wb_mod/src/overlay.rs:1147` 的 `#[allow(clippy::too_many_arguments)]` 挂在 5 参数函数 `register_base_content` 上（确定冗余）；`register_id` 7 参数（:512）、`wb_data/generator.rs:1094 make_rule` 7 参数、`wb_path/spatial.rs:624 for_each_in_radius` 6 参数+self、`wb_world/edit/apply.rs:947 finalize_effect` 6 参数 —— 疑似冗余；`wb_render/src/audio/mod.rs:39 #![allow(clippy::module_inception)]`、`wb_sim/src/poli/mod.rs:35 #![allow(clippy::module_name_repetitions)]` 为模块级无 reason；`wb_mod/tests/{deps_plan,manager_reload,overlay_pipeline}.rs:1` 各写一次 crate 级 `cloned_ref_to_slice_refs`。8 处有 reason 的集中在 `elem/step.rs` 等，说明团队知道规范但执行不齐。
- 影响：allow 成为隐藏“设计债”的遮羞布（32 处都是函数过宽）；无 reason 的放行在升级 clippy/改代码后无法判断能否删除；违背 `DEV_STANDARDS §3.1` 硬要求；审计成本高。
- 最小修法：① 删除 1 处确定冗余 + 逐处删除验证 4 处疑似冗余；② 全部 allow 补 `// reason: …`（或 `#[allow(..., reason = "…")]`，需确认 MSRV/工具链 1.100 支持——Rust 1.81+ 稳定支持 `reason =`，推荐直接用，机器可查）；③ crate 级 allow 改局部：`audio` 内层模块改名、`poli` 允许点局部化、3 份测试 allow 收到 `tests/common/mod.rs`；④ 宽参数函数逐步改结构体（与 C-08 联动）。
- 子任务切分：`C-02a` 一次性 allow 清理（reason 补齐 + `reason =` 语法 + 删除冗余 + 模块级改局部，1 个子进程，逐个 crate 跑 clippy）；`C-02b` CI/verify 脚本 allow 白名单门禁（§5 自动检查 #4）。

**C-03 [P1] 多真源重复：Q12 四套口径、`CHUNK` 双定义、`mix64` 同名异义、3 套 JSON/Value 解析器、wb_data 本地 RNG**
- 证据：见 §2.4 表。关键：`wb_core::fixed::Q12`（`fixed.rs:78`）vs `wb_data::q12::Q12`（`q12.rs:18`，serde 版）vs `wb_sim::ai` 自写 `Q12_ONE/q12_from_permille/need_to_q12/q12_mul/q12_div`（`ai/mod.rs:72-…`）vs `wb_sim::econ::goods.rs:64 pub const Q12: i64 = 4096`；`Q12_MAX` 在 `wb_sim/src/life/needs.rs:14` 与 `health.rs:16` 重复；`CHUNK=32`（`wb_world/chunk.rs:35`）vs `CHUNK_SIZE=32`（`wb_render/tiles.rs:24`）；`mix64` 语义分叉（`wb_core/hash.rs:49` 无 GAMMA vs `wb_data/index.rs:64` 带 GAMMA）；JSON/Value 解析 3 套（`wb_headless/json.rs` 582 行、`wb_narrative/value.rs` 560 行、`wb_headless/scenario_file.rs` 1,926 行）；`wb_data/generator.rs:101 struct Rng(u64)`；`state_hash` 8 处同名。
- 影响：Q12 舍入/饱和差异会让经济/AI/需求的数值对拍在跨模块迁移时漂移（L1 确定性隐患）；`mix64` 同名异义是“调用错函数金值全变”的暗雷；CHUNK 改尺寸必漏一处；三套解析器让转义/depth/错误语义三分，每加一功能改三处；长此以往后期大量更新修改成本线性放大。
- 最小修法：① `wb_core::Q12` 提供 `serde` 支持（feature `serde` 或由 `wb_data` 保留 newtype 但用 `#[repr(transparent)]` + `to_core/from_core` 仅做边界），禁止新代码写自算 `q12_mul`；`wb_sim` 删本地 Q12 助手改用 `wb_core::Q12`（或至少改名 `q12_*` 并在模块头标注“待切换”）；删除重复 `Q12_MAX`/`Q12_ONE`/`Q12` 常量。② `CHUNK`/`CHUNK_CELLS` 上收 `wb_api::ids` 或 `wb_core`，`wb_world`/`wb_render` 重导出。③ `wb_data/src/index.rs:64 mix64` 改名为 `mix64_gamma`（或切 `wb_core::hash::mix64` 后重录金值）。④ 在 `wb_core` 增加一个极小的零依赖 JSON 模块（`Value` + `parse` + `to_string` + `MAX_DEPTH`），`wb_headless::json` 与 `wb_narrative::value` 改为薄封装/删除重复，`scenario_file` 复用 lexer；或至少在 `docs/` 写“允许的解析器清单 + 各自边界”。⑤ `generator.rs::Rng` 改名 `proto_mix64` 注释为生成期专用。
- 子任务切分：`C-03a` Q12 统一（wb_sim 删本地助手 + 常量去重，1 个 worktree，需重录受影响金值）；`C-03b` CHUNK 上收 + mix64 改名（1 个 worktree）；`C-03c` JSON 解析器统一（可拆 2 个子任务：core 模块 + 两处迁移）；`C-03d` 生成器 RNG 标注/收拢。

**C-04 [P1] 公共 API 暴露面未最小化（`pub fn` 2,300 : `pub(crate) fn` 37；pub 字段 3,035；`wb_api` 6 处通配重导出）**
- 证据：§3.1 表；`wb_api/src/lib.rs:49-54` `pub use command::*; … pub use view::*;`；`wb_sim` 1,613 pub 项 / 872 pub 字段 / 647 pub fn；`wb_path`/`wb_render`/`wb_narrative`/`wb_mod` 的 `pub(crate) fn` 均 0；`wb_world/src/lib.rs:119-121` 的别名模块仍用 `pub use crate::r#gen::*;` 通配（有意别名，可保留）。
- 影响：后继重构（改内部 helper 签名/拆文件）随时破坏外部调用；无 API 边界就无“私有可自由重构”的安全区；文档与 IDE 噪声大；通配重导出使命名冲突不可见、semver diff 噪声大。对照 `DEV_STANDARDS §3.4`“对外暴露面尽量窄，内部用 `pub(crate)`”。
- 最小修法：① 各 crate 先做“模块内部可见性审计”：仅供本 crate/父子模块调用的 `pub fn/struct` 改 `pub(crate)` 或私有（优先 `wb_sim::ai/story/econ`、`wb_mod::overlay/patch`、`wb_path::astar/flow/queue` 内部 helper、`wb_data::load/validate/index` 内部阶段函数、`wb_headless::report/scenario_file` 内部函数）；② 把 `wb_api` 6 个 glob 改为显式命名列表（`pub use command::{Command, Issuer, …};`），`wb_world` 的 `worldgen` 别名模块保留但注释说明用途（可选把通配展开）；③ 在 CI 生成 `cargo public-api` 快照/差异预算（或 `cargo-semver-checks`），把“新增 public 项”变成显式评审；④ 给核心 crate 的 lib.rs 加 `#![warn(unreachable_pub)]`（可由 clippy/rustc 检查无效 `pub`）。
- 子任务切分：按 crate 分 3–4 个 worktree（`wb_sim` 最大单独一个；`wb_data+wb_path+wb_world`；`wb_mod+wb_narrative+wb_render`；`wb_headless+wb_app`），每个子任务只改可见性 + 编译修复 + 跑 clippy/test；`wb_api` glob 替换单独小任务。

**C-05 [P1] 错误类型/错误返回风格不统一，与 DEV_STANDARDS §6（thiserror）冲突未裁决**
- 证据：§3.2 表。`wb_api::SaveError(pub &'static str)`（`command.rs:356`）无 Display/Error；`wb_world::edit::op::StampError`（`edit/op.rs:933`）无 Display/Error；`wb_sim::life::LifeAuditError`（`life/mod.rs:1485`）有 Display 无 `std::error::Error`；`wb_sim::ai::rules.rs:403 pub type CondError = &'static str`；`Result<_, String>` 67 处（wb_headless 52、wb_data 8、wb_world 4、wb_mod 2、wb_app 1、wb_sim 1），库公共 API 至少 4 个返回 String 错误（`wb_data::load::apply_patch` load.rs:962、`wb_mod::version` version.rs:36/194、`wb_sim::econ::state::check_conservation` state.rs:167、`wb_data::index::try_smoke_scenarios` index.rs:1379）。DEV_STANDARDS §6 原文要求 thiserror + 上下文；实际全仓零 thiserror（零第三方取舍）。
- 影响：调用方无法统一 `?`/`source()`/错误匹配；String 错误丢结构（机器不可读、测试易脆）；规范与代码不一致会让后续子进程各写各的。
- 最小修法：① 政策裁决先行：在 `docs/DEV_STANDARDS.md §6` 写明“零第三方阶段：手写 `Display + std::error::Error` 枚举；应用边界可用 String/汇总报告；库公共 API 禁止 `Result<_, String>`（逐步清零）”，并给出模板；② 补齐 `StampError`/`LifeAuditError` 的 Display+Error，`SaveError` 加 `Display`（或改 enum），`CondError` 改小型枚举；③ 将 4 个库公共 String 错误改为已有/新增枚举（`wb_data` 可扩 `ContentDiagnostic`/`PatchError`；`wb_mod::version` 加 `VersionError`；`wb_sim::econ` 加 `ConservationError`），headless CLI 的 52 处按“应用边界”豁免但统一收敛到 `CliError`。
- 子任务切分：`C-05a` 规范裁决 + 补齐 3 个错误类型 impl（小）；`C-05b` wb_data/wb_mod/wb_sim 库公共 API String→枚举（1 worktree）；`C-05c` headless CLI 错误统一（可选 P2 级）。

**C-06 [P1] 未使用/占位依赖 13 条 + workspace 配置漂移（`[workspace.dependencies]` 名不副实；release overflow-checks 漏 wb_mod/wb_narrative）**
- 证据：§1.4 表（`wb_sim→wb_world/wb_path/wb_data` 0 refs；`wb_headless→wb_api/wb_data/wb_path/wb_save/wb_sim/wb_world` 0 refs；`wb_save→wb_data` 0；`wb_mod→wb_core` 仅注释、`→wb_api` 0；`wb_render→wb_core` 0；`wb_app→wb_core` 0；全仓 `use wb_x as _;` 共 15 行，`crates/wb_net/src/lib.rs:15-17` 另 3 行）；`Cargo.toml` 根 `[workspace.dependencies]` 只有 `bevy = "=0.20.1"`，而 `wb_data/Cargo.toml:23-26` 直接写 serde/ron/blake3 版本；`[profile.release.package.*] overflow-checks = true` 仅 7 crate，遗漏 `wb_mod`（7,169 生产行，含哈希/整数运算）与 `wb_narrative`（5,237 生产行，含解析/裁决）；CI 中 cargo-machete/deny/audit 全部注释未启用。
- 影响：编译图与实际耦合不一致（误导依赖审计、拖慢编译、`deps` 门禁形同虚设）；配置说明与实现不一致会让新子进程照错做法；release 溢出行为在 wb_mod/wb_narrative 与内核不一致，潜在静默 wrapping 差异。
- 最小修法：① 逐边决定“保留并把依赖接线任务排期”或“暂时移除该依赖 + `use as _`”，避免长期占位；给保留的边加 `// PLACEHOLDER-EDGE(task)`；② 把 `serde/ron/blake3` 移到根 `[workspace.dependencies]`（`wb_data` 用 `{ workspace = true }`），或把根注释改为“仅 bevy 集中声明，其余在成员”；③ `[profile.release.package]` 增补 `wb_mod`、`wb_narrative`；④ CI 增 `cargo machete`（需 dev 工具）或自写脚本校验“每条声明依赖必须在 src 中被真实引用（`wb_x::` 且非 `as _`）”。
- 子任务切分：`C-06a` 依赖清单清理/集中声明 + 清理 `use as _`（1 worktree，小步）；`C-06b` profile overflow-checks 增补 + 配置注释修正（极小）。

**C-07 [P1] `wb_data` 仍直连第三方 `blake3`，与“工作区只有一份 BLAKE3 实现”文档矛盾，相关注释过期**
- 证据：`wb_data/Cargo.toml:22 blake3 = "=1.8.9"`、`wb_data/src/hash.rs:45-46 pub fn blake3_32(data:&[u8])->[u8;32] { *blake3::hash(data).as_bytes() }`；`wb_save/src/blake3.rs:9-10` 与 `wb_world/src/hash/blake3.rs:11` 宣称“工作区现在只有一份 BLAKE3 实现：`wb_core::blake3`”；`wb_data/src/hash.rs:16` 仍写“待 wb_core 提供统一 blake3 包装后再切换”；`wb_world/src/hash/mod.rs:21` 仍写“本模块过渡唯一副本…待 i1-wbblake3 合并后改为重导出”。
- 影响：两份 BLAKE3 实现（自研 `wb_core::blake3` + 官方 crate）并存，依赖树多出 `blake3` 及 `cc/find-msvc-tools/rustversion/shlex` 构建链，CI 白名单必须为此保留条目；文档自相矛盾降低可信度；后续若切换 SIMD 实现要改两处。
- 最小修法：`wb_data/src/hash.rs::blake3_32` 改 `wb_core::hash::hash_bytes(data)`（同为 `[u8;32]`，输出已通过官方向量/金值验证）；删 `wb_data/Cargo.toml` 的 `blake3` 依赖；同步 CI `normal_third_party` 白名单、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`、`docs/I2_WBDATA_REPORT.md` 未闭合项；修正上述过期注释。补充：若担心性能，`wb_core` 已提供 `Blake3Hasher`/`hash_bytes`，可对其做一次 bench 对比（hash 场景多在加载期）。
- 子任务切分：1 个 worktree（<1 小时）：改调用 + 删依赖 + 跑 wb_data/wb_mod 金值测试 + 更新白名单/文档。

**C-08 [P1] 超大文件/超长函数/深层嵌套/宽参数系统性超阈**
- 证据：§2.2/§2.3：生产 >800 行文件 35（>1200 行 14）；>60 行函数 162（>100 行 77、>200 行 21），最大 `validate_creature` 1,076 行（`wb_data/src/validate.rs:960`）、`prepare_overlay` 529 行（`wb_mod/overlay.rs:617`）、`validate_effect` 528、`make_creature` 527、`creature_set` 448；depth>5 62 个（max 11 `patch.rs:1893`）；≥8 参数 27 个（max 15 `overlay.rs:1411`，32 处 too_many_arguments allow）。
- 影响：单文件/单函数过大导致 a) 后续 AI/人工并行修改冲突面大、review 难以逐行审查；b) 局部变量生命周期长、`unwrap`/越界/遗漏分支风险高；c) 新增规则/内容类型往往要在 God 函数里加 `match` 分支，跳不过 `validate_*` 巨型函数；d) 编译并行度差（单 crate 巨型单元）。
- 最小修法：建立“阈值治理”而非一刀切：① 冻结基线清单（脚本生成 `docs/quality/baseline_large.txt`），CI 仅阻断**新增/变大**的超阈文件与函数；② 按收益排序逐批拆分：`validate.rs` 按内容类型拆 `validate/{creature,rule,effect,condition,recipe,biome,reaction}.rs` 并把 `validate_creature` 拆成“必填/数值范围/引用完整性/继承/标签/词表”子函数（目标每段 ≤120 行）；`prepare_overlay` 拆 `register/apply/finalize` 阶段函数；`ApplyCtx`/`CheckCtx`/`FlowConfig`/`PathQueueConfig` 收拢宽参；③ 新代码规则写进 `CLAUDE.md`/任务书：新增函数 ≤60 行、参数 ≤7（超出需 allow+reason）。
- 子任务切分：`C-08a` wb_data::validate 拆分（大任务，独立 worktree，需全量内容测试+金值核对）；`C-08b` wb_mod overlay/patch 拆分 + ApplyCtx；`C-08c` wb_path flow/queue/spatial 配置结构体化；`C-08d` 阈值脚本与 baseline 门禁。

**C-09 [P1] 测试夹具/烟测辅助泄漏进生产库 + 生产代码硬编码内容 ID**
- 证据：`wb_save/src/lib.rs:80 pub mod fixture;`、`:97 pub use fixture::TestSim;` —— `TestSim`（测试模拟器，含 2 处 `expect`、硬编码 32 倍数约定）无条件编入生产库并公开导出（D 线 D-18 亦提 `fixture`/`generator` 进生产库）；`wb_data/src/index.rs:1379-1420 pub fn try_smoke_scenarios` + `SmokeScenario`（5 个手工烟测场景）位于生产 `index.rs`，硬编码 `"wolf_grey"`、`"bison"`、`"pine"`、`"clear"`、`"fire"`、`Q12(4*4096)` 等数据；`wb_data/src/generator.rs`（1,145 行压力数据生成器，`lib.rs:63 pub mod generator`）同样用于基准/测试却常驻生产库并 `pub`；`wb_mod/src/hash.rs:272` 单测用 `env!("CARGO_MANIFEST_DIR")/../wb_data/data` 读真实资产。
- 影响：生产库 API/二进制体积被测试工件污染；`try_smoke_scenarios` 的 `.unwrap()` 红线与硬编码 id 使内容改名即破测试且让 API 文档出现非产品接口；`TestSim` 的 `expect` 也计入生产规范审计噪声；与 `DEV_STANDARDS` 禁止清单 #16“夹具集中 `wb_testkit`”方向相反。
- 最小修法：① 将 `fixture`、`generator`、`SmokeScenario` 相关代码迁到独立 `wb_testkit` crate（只在 `[dev-dependencies]` 引用）或至少加 `#[cfg(any(test, feature = "testkit"))]` + 默认关闭 feature；② `try_smoke_scenarios` 迁入 `wb_data/tests/` 或 `wb_testkit`，生产 `index.rs` 只留通用 `EntityCtx` 构造器；③ 测试中对 `wb_data/data` 的相对路径统一走一个 `wb_testkit::sample_data_dir()` 助手（去掉 6 处重复 `CARGO_MANIFEST_DIR` 拼路径）。
- 子任务切分：`C-09a` 建 `wb_testkit`（或 feature 门控）+ 迁移 fixture/TestSim（会触碰 wb_save 公共导出，需同步 `docs/I4_WBSAVE_REPORT` 与 Cargo 布局/CI deps 白名单）；`C-09b` 迁移 try_smoke_scenarios/SmokeScenario + 测试路径助手（小）。

**C-10 [P1] 日志/诊断规范未落地，与 DEV_STANDARDS §7 不符**
- 证据：全仓无 `tracing`/`tracing-subscriber`/`log` 依赖（`Cargo.toml`/`cargo tree`），无 `--log-level` 参数（`wb_headless/src/cli.rs` 选项仅 `--scenario/--bench/--out/--threads/--json/...`，`grep log-level` 0 命中）；CLI 输出用 33 处 `println!/eprintln!`（`wb_app/src/main.rs` 10、`wb_headless/src/cli.rs` 23）；库侧诊断靠值对象（`Diag`/`ContentDiagnostic`/`FreqIssue`/`Assumption`/`FirstDivergence`），没有统一 logger trait/sink，库代码也无任何可配置的告警汇总出口；错误文本中虽含可读上下文，但无机器可读 `code` 字段之外的限频/去重设施（`wb_mod::Diag` 有 code，框架级无）。
- 影响：后续接入真实模拟/游戏运行时，各模块会各自 `println!` 或自造诊断，难以做 `--json`/限频/级别过滤；规范与实现不一致会误导新人；无统一日志也让“热路径误打日志”难自动检测。
- 最小修法：两条路二选一（建议 A）：A）零依赖方案——在 `wb_core` 加极简 `log` trait（`Level + Sink`）或沿用值对象 `Diagnostic`，`wb_headless` 实现 `--log-level` 并汇总到 JSON；修订 DEV_STANDARDS §7 去掉 tracing 硬性要求（或标“待依赖评审后启用”）；B）若主进程决定引入 `tracing`，先走依赖授予表评审并写入 `docs/TOOLCHAIN_DECISIONS.md`/CI 白名单，再在 `wb_headless`/`wb_app` 接线。同时用自动检查禁止库 crate 内 `println!/eprintln!`。
- 子任务切分：`C-10a` 规范裁决（主进程/文档任务）；`C-10b` 实现最小日志 sink + `--log-level`（1 worktree）；`C-10c` 自动检查 #11。

**C-11 [P1] 门禁与 lint 配置缺口（clippy.toml/disallowed_methods 缺位；CI 不覆盖 `bevy_view`；无 `cargo doc -D warnings`；大量质量维度未自动检查）**
- 证据：根目录无 `clippy.toml`/`deny.toml`/`.cargo/`；`.github/workflows/ci.yml` 中 clippy 步为 `cargo clippy --workspace --all-targets --locked -- -D warnings`（无 `--all-features`），fmt 仅 `cargo fmt --all -- --check`，无 `cargo doc`/rustdoc 检查、无 `cargo machete`、无公开 API diff、无文件/函数大小/allow/TODO/println/生产 unwrap 扫描；`missing_docs` 为 `warn` 非 `deny`；`wb_app` 的 `bevy_view` 分支 249 行 `main.rs` 未被任何 CI job 编译（`nextest-optional` 同样默认 feature）；`docs/` 引用（`I*_REPORT`）无存在性检查。
- 影响：C-01/C-02/C-04/C-06 这些问题能存在，根因是门禁只挡住了编译器能看到的；规则退化为“靠自觉”，大规模并行派子进程后必然回潮。
- 最小修法：见 §5“自动可检查项清单”：分批把这些检查加进 `verify_all.mjs`/CI（先 warn 建立基线，再 ratchet 为 fail）；`clippy.toml` 可先添加 `disallowed-methods = [{ path = "std::collections::HashMap::iter", reason = "确定性：禁止 HashMap 迭代序", replacement = "BTreeMap 或排序 Vec" }, …]` 并由 `#![deny(clippy::disallowed_methods)]` 在 crate 根（或 `[workspace.lints.clippy]`）启用；新增一个 weekly/可选 CI job `cargo check -p wb_app --features bevy_view`（或 `cargo clippy -p wb_app --features bevy_view -- -D warnings`，缓存 Bevy 依赖）。
- 子任务切分：`C-11a` 脚本套件（verify_all 增量 + 基线文件，1 个子进程）；`C-11b` clippy.toml + disallowed_methods + 修现有命中（可能撞到注释/文档示例，需按 lint 范围核）；`C-11c` CI `bevy_view` job + rustdoc job。

<!-- APPEND-5a -->

### P2（10 条）

**C-12 [P2] 文档/元数据过期（README、Cargo 描述、头部注释）**
- 证据：`README.md:61`（`wb_mod`/`wb_narrative` 仍称占位）、`README.md:68-73`（`wb_world/wb_sim/wb_path/wb_data` 标“I0 占位”但已分别 18,181/24,766/4,527/12,478 生产行）；`crates/wb_narrative/Cargo.toml:3` 描述带“占位”；`crates/wb_headless/Cargo.toml:3` 列出未实现的 `longrun/replay/dump`（`cli.rs:668-680` 只有 `scenario/bench/list/version/help`）；`wb_data/src/hash.rs:16`、`wb_world/src/hash/mod.rs:21` 与现状矛盾（见 C-07）；`wb_data/src/hash.rs:29-34` 的 `SIM_VERSION`/核心常量占位注释仍未更新。
- 影响：新人/子进程若以 README/Cargo 描述为准会误判模块状态与命令集；评审时增加疑问成本。最小修法：给 README 增加“状态由 `docs/<latest>_REPORT.md`/`git log` 为准”的时效声明，并顺带更新 crate 状态表；Cargo 描述去“占位”；`wb_headless` 描述与实际子命令对齐；过期注释修正（可与 C-07 同批）。子任务：1 个文档小任务（或合并入 C-07）。

**C-13 [P2] TODO 预算与归属管理**
- 证据：70 条 TODO（41 `TODO(v0.3)` 全在 `wb_api`；24 `TODO(merge)` 全在 `wb_sim`；5 其他：`wb_api/lib.rs:22` 表内 TODO、`wb_sim/command.rs:17/26`、`wb_sim/freq.rs:677/688` 等）。无 `todo!()`/`FIXME`/`HACK`。`wb_api` 42 条中 21 条直接在 `///` 公共项文档上（会出现在 rustdoc 里）。
- 影响：TODO 与 `tasks.csv`/报告 open 项三处台账并存；没有到期/责任字段，高速合并后 `TODO(v0.3)` 可能长期悬空（R0 v0.3 已定稿？实际 wb_api 仍留 v0.3 标记，说明标记语义未随版本更新）。最小修法：CI 设 TODO 预算（不增）；建议把 `TODO(v0.3)` 更新为当前 R0 版本或指向 `tasks.csv` 条目；`TODO(merge)` 在合并完成后清理（AI 合并项仍有 24 条）。子任务：脚本预算 + 一轮 TODO 归类清理（小）。

**C-14 [P2] 视图层全局 `OnceLock` 图集缓存应显式化**
- 证据：`wb_app/src/lib.rs:469-473 default_atlas()` 用 `static ATLAS: OnceLock<AtlasData>`；已有 `build_scene_with_atlas` 注入版。位于 `wb_app`（表现层），不污染内核；但 `build_scene(camera, world, tick)` 隐式依赖进程全局，多线程测试/多图集并行时共享状态。
- 影响：低（测试可用 `*_with_atlas`）；但作为未来 AppState/资源系统接入点，应在文档里写明或迁入 `AppState` 资源。最小修法：保留但加注释/改名为 `default_atlas_cached`；后续 Bevy 资源化时删除。

**C-15 [P2] 测试组织与命名一致性**
- 证据：§4.3。巨型测试文件（`story/tests.rs` 5,030、`edit/tests.rs` 3,908、`poli/tests.rs` 2,433、`life/tests.rs` 2,022、`narrative.rs` 2,156、`gen/tests.rs` 1,958、`audio/tests.rs` 1,854、`elem/tests.rs` 1,819）；路径拼写重复 6 处（`wb_data/tests/*.rs` 4 处 + `wb_mod/src/hash.rs:272` + `wb_mod/tests/common/mod.rs:10`）；`tests/common` 仅 wb_mod 有；`t0_/t1_/t6_` 前缀语义未文档化且跨 crate 不一致；3 个 `fn test_` 残留。
- 影响：测试维护成本随测试占比（39%）线性增长；重复的样例数据加载会在数据布局变动时多点修改。最小修法：在 `docs/TESTING.md` 写测试命名/组织规范（含 tN 前缀含义或废弃）；拆超大测试文件；建 `wb_testkit::sample_data_dir()` 与 `sample_registry()`（与 C-09a 合并）。子任务：一个测试基建任务。

**C-16 [P2] `#[must_use]` / `#[non_exhaustive]` 覆盖不均**
- 证据：`#[must_use]` 176 处（`grep -rn '#\[must_use'`）；`#[non_exhaustive]` 属性 17 处集中 `wb_api`（`command.rs:41`、`ui.rs:101/116/139`、`view.rs:19/94/165` 等）+ `CoreError` + `wb_save` 错误/假设 + `EditError`；大量纯查询 API（如 `FlowField::hash`、`PassGrid::*`、`wb_data::Index::query` 家族）没有 `#[must_use]`；`wb_sim`/`wb_world`/`wb_mod` 公共错误/结果枚举大多未标 `#[non_exhaustive]`，但 `wb_api` 契约约定未来只增不减。
- 影响：忽略返回值（尤其 `Result`/查询结果）时编译器不提醒；公共枚举新增变体将直接破坏下游穷尽匹配（当前下游同仓可一起改，但 Mod/外部 API 场景会痛）。最小修法：先对 `Result`-like 与纯查询自由函数补 `#[must_use]`（或临时启用 `clippy::must_use_candidate` 生成清单人工筛）；公共错误枚举与状态枚举按“未来会扩展”标准补 `#[non_exhaustive]` 并登记。

**C-17 [P2] 魔数与单位常量散落**
- 证据：生产非 `const` 行中 ≥16 的整数常量字面量统计：`32`×213、`16`×184、`4096`×150、`1000`×135、`40`×119、`64`×100、`50`×88、`20`×86、`60`×74、`400`×58、`300`×48、`120`×48、`2048`×45、`1024`×43、`80`×38、`255`×36、`256`×29、`500`×27（多为数据表/测试构造，需人工甄别）。具体“应命名却裸写”的例子：`wb_path/src/queue.rs:523 let goal = u32::from(req.to.y) * 65_536 + u32::from(req.to.x);`（缺 `COORD_STRIDE`/`WORLD_MAX_SIDE` 命名常量且无溢出注释）；`wb_data/src/index.rs:878-881` 的默认需求 `Q12(1024)`、`Q12(2458)`、`Q12(2048)` 无命名/无来源注释；`wb_sim/src/ai/mod.rs:72-110` 的 `4096/1000/500/2048` 直接写进 Q12 助手；`wb_world/src/gen/steps_terrain.rs` 等生成步骤中的 `intensity`/`scale` 常量部分命名、部分裸写。正面范式：`wb_core::sys` 用 `FreqSpec` 宏表统一周期（`:455-485` 的 400/100 等带注释）、`wb_render/tiles.rs:24-30` 定义 `CHUNK_SIZE/CHUNK_CELLS/CHUNK_PX/CORNER_GRID`、`wb_world/src/chunk.rs:35-39` 定义 `CHUNK/CHUNK_CELLS`、`wb_app/src/lib.rs:42-58` 定义 `DEMO_*`。
- 影响：散落的 `4096`/`32` 等与 Q12/块尺寸强耦合，改单位/尺寸时无法 grep 到所有点（尤其与 C-03 叠加时）。最小修法：优先把 C-03 涉及的常量化；对热路径/协议/打包 stride 等提取具名常量并注释来源（EV/章节/蓝图号）；数据表内数值豁免。

**C-18 [P2] ADR/决策记录与代码耦合弱**
- 证据：§4.2。`参考项目/.agents/notes` 23 篇（implemented 19 / proposed 1 / rejected 3）中仅 3 篇 process note 涉及 game；`game/docs/` 无 `adr/` 或 `DECISIONS.md`；决策散落在 `docs/I*_REPORT.md` 的“未闭合项/裁决”段落与代码 `TODO(v0.3)/(merge)` 中；`wb_mod` 的 `ModSysId` 占位说明与 `wb_saver` 等报告条目易过期。
- 影响：后来者（或压缩后的子进程）难以追溯“为什么这样设计/哪些选项已被否决”，维护时容易推翻既有裁决或重复讨论。最小修法：在 `game/docs/` 建 `DECISIONS.md`（索引链接到 `.agents/notes` 对应篇 + `docs/I*_REPORT` 裁决段），新决策走编号模板；巡检脚本检查代码头注引用的 `docs/*.md` 文件存在。子任务：1 个文档任务（低优先级）。

**C-19 [P2] `wb_net` 仍为占位 crate（17 行）且带 3 条占位依赖**
- 证据：`crates/wb_net/src/lib.rs` 仅 17 行（`#![forbid(unsafe_code)]` + 3 行 `use wb_x as _;` + 模块文档）；0 测试、0 pub 项；`Cargo.toml` 声明 3 条依赖边。属计划内（I0 占位，联机在 23 章后）。影响：指标表中拉低“每 crate 平均”；依赖声明占位需在 C-06 统一处理。最小修法：在指标/巡检报告中显式标注占位，不纳入测试/覆盖率分母；实现时按 R0 契约接 `wb_api`/`wb_save`。

**C-20 [P2] 基准结果产物入库：`crates/*/results/*.txt` 55 个文件 167 KB 被 git 跟踪**
- 证据：`git ls-files 'crates/*/results/*' | wc -l = 55`，覆盖 `wb_core/wb_data/wb_headless/wb_mod/wb_narrative/wb_path/wb_render/wb_save/wb_sim` 等；如 `crates/wb_save/results/timeline_run1..3.txt`（`f888a23` 新增）、`crates/wb_render/results/audio_run1..3.txt`、`crates/wb_data/results/run1..3.txt`；`wb_sim/src/poli/bench.rs:414` 默认写到 `CARGO_MANIFEST_DIR/results`；`wb_headless/tests/cli.rs:16` 默认输出到 `../../target/tmp-wb-headless`（在仓库 `target/`，已被 `.gitignore` 忽略）。
- 影响：每次跑 bench 产生脏工作区/合并冲突/噪声 diff；评审被数值文本淹没；而 `PERF_BUDGET` 真正需要的是结构化、带状态戳的摘要（可放 `docs/evidence/`）。最小修法：`.gitignore` 增加 `crates/*/results/`（如仍需留档，移到 `docs/evidence/bench/` 并在变更时显式提交摘要）；bench 脚本默认输出到 `target/bench-results/` 或环境变量指定路径。子任务：1 个小任务（改 gitignore + 迁移/删除 55 个文件 + bench 输出路径）。

**C-21 [P2] 根目录缺 LICENSE 文件、许可元数据 TBD**
- 证据：`Cargo.toml` 写 `license = "MIT OR Apache-2.0"` 但注释“TBD：许可证最终选择待主进程确认…确认后落盘 LICENSE 文本”；仓库根 `ls LICENSE*` 无文件（`README` 亦无 License 节）；`DEV_STANDARDS §12` 专门讨论代码许可。影响：对外/私有仓库合规与依赖审计（cargo-deny licenses）无法闭合；开发者/贡献者不清楚授权。最小修法：主进程确认许可后落盘 `LICENSE-MIT` + `LICENSE-APACHE`（或单 `LICENSE`）；若暂不决定，至少在 `Cargo.toml` 把 `license` 改为 `publish = false` 下允许的临时状态并在 README 标明“内部开发中，许可待定”。子任务：主进程 1 分钟决定 + 文档提交。

### 5.1 Top 5 最值得马上做的质量整改

1. **C-01 红线清零**：修 `wb_data::generator::serialize_ron`（Result 或文档化）、`index.rs:1399`、迁移 `try_smoke_scenarios`，给 13 处不合规生产 unwrap/expect 补 `// invariant:`/改 `?`。工作量最小（<半天），直接消除唯一 P0，且把生产 `unwrap/expect` 扫描纳入 CI，避免高速合并回潮。
2. **C-02 allow 治理**：一次机械但高收益的清理——全部 allow 加 `reason`（建议用 Rust 1.81+ `#[allow(..., reason = "…")]` 让编译器/脚本可查）、删冗余、模块级 allow 局部化；同步落地 allow 白名单门禁。它同时暴露 30+ 宽参数函数的拆分清单（驱动 C-08）。
3. **C-03+C-07 多真源收口（第一阶段）**：`wb_data` 切 `wb_core::blake3` 并删第三方 `blake3` 依赖（1 个 worktree、低风险、直接删掉 4 个传递构建依赖与文档矛盾）；随后 `Q12` 去重（删 `Q12_MAX` 重复、`wb_sim::ai` 切 `wb_core::Q12` 或至少改名+标注）、`mix64` 改名、`CHUNK` 上收。
4. **C-04 API 收口**：`wb_api` 通配重导出改显式；对 `wb_sim/wb_mod/wb_path/wb_data/wb_render` 做可见性审计把内部 helper 改 `pub(crate)`；接入 `cargo public-api` 快照或自写 `pub` 增长预算。这项对“后期大量更新修改”的杠杆最大：私有面越大，后续改动越自由。
5. **C-08 拆分 Top 3 god module**：`wb_data/validate.rs`（`validate_creature` 1,076 行）→ 子校验器；`wb_mod/overlay.rs`（`prepare_overlay` 529 行 + 15 参数 `apply_inner` + 5 处 allow）→ 阶段函数 + `ApplyCtx`；`wb_path/flow.rs`/`queue.rs` → `FlowConfig`/`PathQueueConfig`。配合“新增文件 ≤800 行 / 函数 ≤60 行”的 ratchet 门禁，防止边拆边长。

> 并列第 6（若槽位允许）：**C-09 迁移测试夹具**（`wb_save::fixture`、`wb_data::index::try_smoke_scenarios`、`wb_data::generator`）到 `wb_testkit`/feature 门控，同时消掉 C-01 中 3 处生产 expect 与硬编码 id。

### 5.2 自动可检查项清单（可进 `verify_all.mjs` / CI）

| # | 检查项 | 阈值/规则（建议先基线后 ratchet） | 伪代码（Node/JS 风格） |
|---:|---|---|---|
| 1 | 格式 | 0 差异 | `execSync('cargo fmt --all -- --check')` |
| 2 | clippy（全 target + 锁定） | 0 warning | `execSync('cargo clippy --workspace --all-targets --locked -- -D warnings')` |
| 3 | clippy `bevy_view`（可选 job/每周） | 0 warning | `execSync('cargo clippy -p wb_app --features bevy_view --locked -- -D warnings')`（带 cache） |
| 4 | `unsafe` 双保险 | 源码独立 `\bunsafe\b`（非注释/非 `unsafe_code` 属性）== 0；13/13 `lib.rs` 含 `#![forbid(unsafe_code)]`；每 crate `Cargo.toml` 含 `[lints] workspace = true` | `for f of rsFiles: lines = stripComments(f); assert(!/\bunsafe\b/.test(lines))` |
| 5 | crate 根 lint 属性 | 禁止出现 `#![allow(warnings)]` / `#![allow(clippy::all)]` / 任何 `#![allow(clippy::…)]`（crate 级白名单除外） | 正则扫描 `lib.rs` 顶部；白名单文件需 `// reason:` |
| 6 | allow 治理 | 每处 `#![allow`/`#[allow` 必须含 `reason`；禁止 `allow(warnings)`；允许的 lint 名白名单：`clippy::too_many_arguments`（需 reason）、`clippy::should_implement_trait`（需 reason）；现有 31 处无 reason 记为基线，新增违规 fail；计数不增 | `for hit of grepAllow(): assert(hasReason(hit)); assert(ALLOW_LINT_WHITELIST.includes(lintName(hit)))` |
| 7 | 生产 `unwrap/expect/panic` | 非注释、非 `tests`/`examples`/`bench`/`#[cfg(test)]` 区段的 `.unwrap()`、`.expect(`、`panic!(`、`todo!()`、`unimplemented!(` 计数 == 0（或冻结基线 + 白名单 `file:line + reason`，`self.expect(` 排除） | 解析/按文件 cfg(test) 切分 → 正则 → 与 `quality-baseline.json` 比较，只增则 fail |
| 8 | `TODO/FIXME/HACK` 预算 | 总数 ≤ 基线（当前 TODO 70 / FIXME 0 / HACK 0 / `todo!()` 0）；新增 TODO 必须带 `owner:` 或 `issue:` 编号（如 `TODO(merge#123)`） | `grep -rnE 'TODO|FIXME|HACK' crates/*/src` 计数；对比基线；正则校验新行带编号 |
| 9 | 文档覆盖率 | `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked` 通过；强制 `missing_docs = "deny"`；每个 `src/**/*.rs` 前 30 行含 `//!`；`pub mod`/`pub use` 均允许 | `execSync cargo doc`; `assert(hasModuleDoc(file))` |
| 10 | 超大文件/函数阈值 | 生产 LOC >800 的文件仅允许存在于 `baseline_large_files.txt`；单函数 >60 行仅允许基线内且不得增大；新增/修改文件禁止新超阈（按 `git diff` 范围判定）；嵌套 >5 / 参数 >7 同样对新增阻断 | 解析函数起止（brace/indent）→ 与基线 JSON 比较；`git diff --name-only` 仅检查变更文件 |
| 11 | 公共 API 快照/可见性 | `cargo public-api`（或自写 `pub` 计数）生成快照并 diff；`pub fn : pub(crate) fn` 比例不得继续恶化；`pub use *` 计数 == 0；`pub(crate) fn` 基线 37 → 逐阶段提升目标（如 200+） | `if (globPubUse > 0) fail; if (pubCount > baseline + allowance) fail` |
| 12 | 依赖门禁 | `cargo tree -d` 无重复版本；所有内部声明边在 `src` 中真实引用 ≥1（`wb_x::` 非 `as _`），`use wb_x as _;` 计数 == 0（或登记 PLACEHOLDER 基线递减）；`cargo machete`（可选）；`wb_data` Cargo.toml 不得再出现 `blake3`；第三方锁精确 `=x.y.z` | 解析 Cargo.toml 依赖 → 对 `crates/<c>/src` grep `\bdep::`；`assert(!hasAsUnderscore(crate))` |
| 13 | 常量/类型唯一性 | `pub struct Q12` 定义数 == 1（或白名单 2 且转换有测试）；`blake3` 实现模块数 == 1；`const CHUNK`/`CHUNK_SIZE` 定义数 == 1；`pub const Q12_MAX` 无重复；`mix64` 命名不带 GAMMA 语义版本须唯一 | 正则 `pub (struct|const) (Q12|CHUNK|Q12_MAX|mix64)` 计数断言 |
| 14 | 日志/调试残留 | 库 crate（非 `wb_app/main.rs`、`wb_headless/cli.rs` 白名单）源码 0 `println!/eprintln!/dbg!/print!`；`dbg!` 全仓 0；`#[ignore]` 必须带原因字符串 | 正则 + 白名单路径 |
| 15 | 测试与产物 | `cargo test --workspace --locked` 通过；`#[test]` 计数不得下降（基线 1,361，grep 口径）；`crates/*/results/` 无未忽略文件 / 禁止入库；bench 默认输出到 `target/` | `execSync('cargo test ...')`; `assert(!tracked('crates/*/results/*'))` |
| 16 | 元数据/合规 | 根 `LICENSE*` 存在（或 `Cargo.toml` `license` 为 `TBD` 且 README 标明）；`LICENSE` 定稿后 `license` 字段非占位；`README` 状态表最新（人工/子进程每里程碑核对） | 文件存在性断言 + 里程碑 checklist |

> 实施建议：新增脚本放 `workspace/scripts/verify_code_quality.mjs`（或并入 `verify_all.mjs`），输出 JSON 报告 + 基线文件 `workspace/state/quality_baseline.json`（文件/函数/allow/TODO/unwrap/直接依赖边/pub 计数）；先在 `continue-on-error` 观察 1–2 个合并波次，再切阻断；基线更新需在评审中显式批准（防“基线漂移”式绕过）。

<!-- APPEND-6 -->

---

## 6. 复检指标表（C 线下一轮对比基线）

快照：`f888a23`（2026-12-17/18，主进程持续合并窗口内）。对比历史：`3442e42` 时 208 文件 / 150,302 LOC / `#[test]` 1,145 / 合并前 13 crate 中 wb_mod、wb_net 为占位；`899a1f5` 时 224 文件 / 160,019 LOC / 1,218 tests；`f888a23` 254 文件 / 176,144 LOC / 1,361 tests（主线仍在增长，下轮须以新 HEAD 重算并记录 SHA）。

| crate | 文件数 | LOC（总 / 生产） | `#[test]` 数 | `pub` 项 | `pub` 字段 | `pub fn` / `pub(crate) fn` | 生产 unwrap/expect（含误报）/ panic | `#[allow]`（有 reason） | `TODO` / `XXX` | 文档注释覆盖率（raw grep） |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `wb_api` | 8 | 2,157 / 1,401 | 13 | 108 | 112 | 3 / 0 | 0 / 0 | 0 (0) | 42 / 0 | 96.8% |
| `wb_app` | 3 | 1,174 / 865 | 7 | 27 | 20 | 13 / 0 | 0 / 0 | 0 (0) | 0 / 0 | 100% |
| `wb_core` | 21 | 9,503 / 4,148 | 149 | 245 | 13 | 74 / 0 | 1 / 0 | 2 (0) | 0 / 0 | 95.7% |
| `wb_data` | 21 | 15,068 / 12,478 | 64 | 378 | 433 | 172 / 0 | 3 / 0 | 3 (0) | 0 / 0 | 98.0% |
| `wb_headless` | 12 | 9,350 / 6,000 | 80 | 127 | 312 | 77 / 0 | 0 / 0 | 0 (0) | 0 / 1* | 98.0% |
| `wb_mod` | 17 | 9,736 / 7,169 | 73 | 266 | 143 | 148 / 0 | 5 / 0 | 9 (0) | 0 / 0 | 97.2% |
| `wb_narrative` | 12 | 8,214 / 5,237 | 89 | 310 | 102 | 131 / 0 | 4* / 0 | 1 (0) | 0 / 1* | 97.8% |
| `wb_net` | 1 | 17 / 17 | 0 | 0 | 0 | 0 / 0 | 0 / 0 | 0 (0) | 0 / 0 | —（占位） |
| `wb_path` | 9 | 7,810 / 4,527 | 64 | 279 | 91 | 163 / 0 | 2 / 0 | 8 (0) | 0 / 0 | 98.1% |
| `wb_render` | 26 | 18,673 / 13,888 | 134 | 903 | 282 | 238 / 0 | 0 / 0 | 2 (1) | 0 / 0 | 98.2% |
| `wb_save` | 27 | 14,550 / 8,413 | 124 | 441 | 220 | 214 / 3 | 2 / 0 | 0 (0) | 0 / 0 | 97.7% |
| `wb_sim` | 51 | 47,580 / 24,766 | 336 | 1,613 | 872 | 647 / 2 | 2 / 1 | 5 (1) | 28 / 0 | 98.2% |
| `wb_world` | 46 | 32,312 / 18,181 | 228 | 954 | 435 | 420 / 32 | 0 / 0 | 9 (6) | 0 / 0 | 96.7% |
| **合计** | **254** | **176,144 / 107,090** | **1,361** | **5,651** | **3,035** | **2,300 / 37** | **19 / 1**（实质 15 / 1） | **39 (8)** | **70 / 2** | **97.8%** |

口径注：
- `*` `wb_narrative` 的 4 处是 `Parser::expect(b'…')` 自定义方法（非 `Option::expect`）；`wb_headless`/`wb_narrative` 各 1 个 `XXX` 为 `\uXXXX` 转义注释误报。实质生产 `unwrap/expect/panic` 共 16 处（`unwrap` 2、`expect` 13、`panic!` 1），其中 3 处按规范合规（`rules.rs:2010`、`ai/step.rs:331`、`econ/state.rs:77`），13 处需处置/补注（见 C-01）。
- 文档覆盖率为 raw grep 口径（含 `pub mod` 声明与属性跨行漏判）；按编译器 `missing_docs=warn` + `clippy -D warnings` 口径，对外可达公共项覆盖率等价 100%；全量 `src/**/*.rs` 的 `//!` 模块头 0 缺失。
- 测试 LOC 69,054（39.2%）；集成测试 20 文件/10 crate；`#[ignore]` 6 个（均带运行说明）；`cargo test --workspace --locked -- --list` 在 `6164961` 曾列出 1,282 条 + doctest（测试口径与 grep `#[test]` 略有差异，下轮对比请用同一脚本/同一命令）。
- 复检命令（只读，写仓库外 target）：`PYTHONIOENCODING=utf-8 python E:/rust/patrol-c-tools/analyze.py`、`fnstats.py`、`deep.py`；`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo tree --locked --offline --workspace -e normal -d`；`grep -rn '#\[allow(' crates --include='*.rs' | wc -l`；`grep -rh '#\[test\]' crates --include='*.rs' | wc -l`；`git ls-files 'crates/*/results/*' | wc -l`。
- 巡检结束时 `main` 已到 `f888a23`（`merge(I6): wb_save::timeline …`）；若报告交付后主线继续合并，表中 wb_save/wb_sim/wb_world 等数字会偏小，但主要问题（C-01…C-21）的代码位置在未改动文件中仍可按 `file:行` + 符号名检索。

---

## 7. 附：正面项与复检提示

**正面项（值得保留的工程习惯）**：
1. 门禁意识强：`rustfmt.toml` + `rust-toolchain.toml`（固定 1.100.1）+ CI 的 fmt/clippy/test/deps/unsafe 文本扫描五件套；`[workspace.lints]` 继承到全部成员且 `#![forbid(unsafe_code)]` 双保险，13/13 零 `unsafe`。
2. 零第三方依赖的内核策略执行到位：`wb_core`/`wb_api`/`wb_world`/`wb_sim`/`wb_save`/`wb_path`/`wb_render` 均零第三方；`wb_data` 仅精确锁 3 项；Bevy 严格关在 `wb_app` 可选 feature；`cargo tree -d` 无重复版本。
3. 文档与模块头纪律：全部源文件有 `//!` 模块说明；公共项 100% 文档（编译器强制）；关键 API 有 `# Panics`/`# Errors`/`# Determinism`；对 `TODO(v0.3)`/`TODO(merge)` 有明确归属报告。
4. 测试投入高且有纪律：1,361 个测试、39% LOC；`#[ignore]` 全部带原因/命令；无 `todo!()`/`unimplemented!()`；`wb_core`/`wb_path` 有独立 bench；`wb_world/tests/property.rs` 等确定性属性测试。
5. 确定性友好编码风格：无 `HashMap` 迭代序、无全局 RNG/墙钟、`BTreeMap`/排序 `Vec` 为主；`f888a23` 前 `wb_save`/`wb_world` 的 BLAKE3 重复实现已收口为 `wb_core::blake3` 单一实现（说明团队对 DRY 有自我纠偏能力，值得在 C-03/C-07 继续推进）。
6. 大型重构在有测试护网下进行：`wb_mod`（9.7k 行）、`poli`、`timeline`、`wb_world::hash` 在数小时内连续合并且 fmt/clippy 仍全绿。

**主要风险提示（给主进程）**：
- 主线合并节奏极快（本巡检 ~1.5 小时内 `main` 前进 4 个合并提交、+2.5 万行），**任何“逐行 line 引用”都会很快漂移**；建议评测/巡检任务固定 `git rev-parse HEAD` 写进报告头，并在修复任务里先 rebase 再复核行号。本报告已按此执行。
- 当前最影响“便于后期大量更新修改”的不是某一处 bug，而是 **API 几乎全公开（pub(crate) 37） + 多套同构数值/解析实现 + `allow` 遮住 32 个宽参函数 + 巨型文件/函数** 的组合：它让“改一处要确认 N 处同源、每次重构都可能破外部 API、每个审查要读千行函数”的边际成本持续上升。建议把 C-04（API 收口）+ C-03（去重）+ C-01/C-02（红线/allow 门禁）作为 I 阶段并行支线，每项 1 个 worktree、独立审校，不与主线大 merge 冲突（以新增/重构私有面为主）。
- 与 B 线/D 线的交叉：`wb_save::fixture`/`wb_data::generator`/`try_smoke_scenarios`（C-09 与 D-18 同源）、`wb_api` glob 与 thin contract（B 线）、生产 unwrap/expect 与 D 线 panic 清单（C-01 取规范视角，更强调未标注不变量与公共 API `serialize_ron`）。建议下一轮各线报告互相引用编号，避免重复派发。

<!-- END -->

---

## 8. 修复复核（任务 `fix-m14-hash-patrol-c`，2026-12-18）

> 修复 worktree：`E:/新worldbox项目调查/game-worktrees/fix-m14-hash-patrol-c`（分支 `fix/m14-hash-patrol-c`，基线 `main @ 01bcad4`），commit **`c2c985b`**；详细逐项见 `game/docs/FIX_M14_HASH_PATROL_C_REPORT.md`。下列“已修/部分修/未改”以该 commit 为准（行号已按 `01bcad4` 重新定位，与上文 `f888a23` 快照行号可能不同）。

| 编号 | 状态 | 复核证据（commit `c2c985b`） |
|---|---|---|
| C-01 [P0] 生产 unwrap/expect/panic | **已修** | 实质 16 处：13 处违规全部去 panic（`serialize_ron→Result`、`generate/generate_with→Result`、`q()` `unwrap_or`、`index.rs` `Q12(2458)`、`blake3.rs` `split_first_chunk`、`deps.rs` match/break、`manager.rs` `Option::insert`、`manifest.rs` `unwrap_or_else(any)`×2、`patch.rs` `let-else`、`flow.rs`/`queue.rs` `let-else`、`TestSim::new→Result`、`encode_snapshot` `match+debug_assert`）；4 处 `Parser::expect` 误报改名 `expect_byte`；3 处合规项保留（`ai/rules.rs:2010`、`ai/step.rs:331`、`econ/state.rs:77`）。复扫 `crates/*/src`（`#[cfg(test)]` 前）现仅余这 3 处合规项 |
| C-02 [P1] `#[allow]` 治理 | **已修** | 全仓 36 处 allow 100% 带 `reason = "..."`（含原 8 处 `// reason:` 统一为属性）；删除 6 处冗余（`blake3.rs g`、`generator.rs make_rule`、`overlay.rs register_id/register_base_content`、`spatial.rs for_each_in_radius`、`edit/apply.rs finalize_effect`）；删 `wb_render/audio/mod.rs` 冗余 `module_inception`；`wb_sim/poli/mod.rs` 模块级 allow 局部化到 5 个 `Poli*` 类型；4 处测试 crate 级 allow 补 reason |
| C-03 [P1] 多真源 | **部分修** | `CHUNK/CHUNK_SHIFT/CHUNK_CELLS/CHUNK_SIZE` 上收 `wb_core::grid`（`wb_world::chunk`、`wb_render::tiles` 重导出/派生）；`Q12_ONE`/`Q12_MAX` 上收 `wb_core::fixed`（`wb_sim::ai`/`life` 重导出，`econ::goods::Q12` 派生）；`mix64` 带 GAMMA 版收口 `wb_core::hash::mix64_gamma`（`wb_data::index` 重导出更名）；生成器 `Rng` 标注生成期专用。**未做**：3 套 JSON 解析器统一、`wb_data::Q12` serde 包装 |
| C-04 [P1] API 暴露面 | **部分修** | `wb_api` 6 条 `pub use module::*;` 改为显式命名列表；**未做**：各 crate `pub fn→pub(crate)` 审计、public-api 快照 |
| C-05 [P1] 错误类型 | **部分修** | `wb_api::SaveError`、`wb_world::edit::op::StampError` 补 `Display + Error`；`wb_sim::life::LifeAuditError` 补 `Error`；**未做**：`CondError` 枚举化、库公共 `Result<_,String>` 清零 |
| C-06 [P1] 依赖/配置 | **部分修** | `[profile.release.package.wb_mod] overflow-checks = true`；`serde`/`ron` 集中根 `[workspace.dependencies]`（`wb_data`/`wb_mod` 用 `workspace = true`）；**未做**：13 条占位依赖边清理 |
| C-07 [P1] wb_data 第三方 blake3 | **已修** | 删除 `wb_data` 的 `blake3 = "=1.8.9"`；`wb_data::hash::blake3_32` 委托 `wb_core::hash::hash_bytes`（输出不变）；`wb_narrative` 改 `wb_core::blake3` 并移除当前未用 `wb_save` 依赖；CI `normal_third_party` 收紧为 11 包（无 `blake3`）；`wb_save::blake3`/`wb_world::hash::blake3` 保留薄重导出；`wb_world::gen::hash::Hasher256` 改为 `wb_core::blake3` 编码兼容层 + `GEN_VERSION` 2→3 + 重录金值/`results/gen_*.txt`/`docs/I6_WORLDGEN_REPORT.md`（M-14 同步闭合） |
| C-08 [P1] 超大文件/函数 | **未改（open）** | 留后续拆分任务（`validate.rs`/`overlay.rs`/`flow.rs` 等）；本批 allow 已补 reason 并标注待重构 |
| C-09 [P1] 夹具泄漏 | **部分修** | `TestSim::new→Result`、`encode_snapshot` 去 expect、`try_smoke_scenarios` 去 unwrap；**未做**：迁 `wb_testkit`/feature 门控 |
| C-10 [P1] 日志规范 | **未改（open）** | 待主进程裁决零依赖 log trait vs tracing |
| C-11 [P1] 门禁缺口 | **部分修** | CI 依赖白名单收紧；**未做**：`clippy.toml`/`disallowed_methods`、CI `bevy_view`/rustdoc job、自动质量脚本 |
| C-12 [P2] 文档/元数据过期 | **已修** | `README.md` 状态表/依赖说明、`wb_headless`/`wb_narrative` Cargo 描述、`wb_data`/`wb_world::hash` 过期注释更新 |
| C-14 [P2] `default_atlas` 全局缓存 | **已修（文档）** | 补充 `OnceLock` 说明与注入版路径 |
| C-17 [P2] 魔数散落 | **已修** | `queue.rs` `COORD_STRIDE`；`index.rs` 默认需求 `DEFAULT_*_Q12` 常量 |
| C-18 [P2] ADR/决策耦合 | **已修** | 新增 `game/docs/DECISIONS.md`（D-001…D-012 索引） |
| C-13/C-15/C-16/C-19/C-20/C-21 | **未改（open）** | 按原报告后续排期；C-19/C-21 在 README/`DECISIONS.md` 已登记 |

**门禁复核（commit `c2c985b`，`CARGO_TARGET_DIR=E:\rust\target-m14c`）**：
- `cargo fmt --all -- --check`：PASS。
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`：PASS（0 warning）。
- `cargo test --workspace --locked --offline`：**1407 passed / 0 failed / 7 ignored**（47 个测试二进制/文档测试；较基线新增 21 个 `#[test]`）。
- `node workspace/scripts/check_layering.mjs --path <worktree>`：**P0=0**（WARN=48；M-14 `wb_data:blake3` 过渡项已消除；无漂移告警）。
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`：**FAIL（既有断链，非本批引入）**——`wb_core/sys.rs:211`、`wb_narrative/types.rs:584`、`wb_render/{lib.rs:16,audio/mod.rs:15,audio/event.rs:3,audio/cue.rs:6}`、`wb_world/{lib.rs:13/27/28,edit/mod.rs:18/20/21,edit/op.rs:112/232/760/1065/1066,elem.rs:23,elem/step.rs:823}` 等；建议单列 rustdoc 修复任务。
- **金值**：`wb_world::gen` 生成期金值因 `GEN_VERSION 2→3` + BLAKE3 全部重录（`5fc84003…` 等作废，新值见 `docs/I6_WORLDGEN_REPORT.md` §5）；`wb_data`/`wb_mod`/`wb_save`/`wb_narrative` 金值不变（`wb_save` 金样/容器字节未改即通过）。
- **待主进程同步**：`参考项目/workspace/scripts/check_layering.mjs` 中 `wb_data: ["serde","ron","blake3"]` 与 M-14 过渡白名单（`wb_data:blake3`）需从文档仓移除（本 worktree 只含 game 仓）。
