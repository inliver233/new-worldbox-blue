# 实现审校报告：`fix-i0-contract`（commit `430f991`，分支 `fix/i0-contract`）

> 审校对象：`E:/新worldbox项目调查/game-worktrees/fix-i0-contract`（`fix/i0-contract` = `430f991`，基于 `main` `393da1a`；`git diff --stat main..fix/i0-contract` = 32 文件 +2986/−197）。
> 审校方式：只读审查全部 diff、`crates/wb_core/src/{slotmap,fixed,math,error,lib}.rs`、`benches/**`、`tests/**`、`docs/**`、`README.md`、`.github/workflows/ci.yml`、`rust-toolchain.toml`、根/成员 `Cargo.toml`、`Cargo.lock`、新增占位 crate；对照 `docs/I0_FIX_REPORT.md`、`synthesis/qa/impl-review-i0.md`、盘上 `参考项目/synthesis/blueprint/CONTRACTS-R0.md`（**盘上现为 v0.3**，见 P2-1）、`game/docs/DEV_STANDARDS.md`、`docs/TESTING.md`。未修改 game 代码，未做 git 写操作。
> 复核环境：`rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-fixi0`（未写 C 盘）。

---

## 0. 总体结论与评分

**结论：有条件通过（Conditional Pass）。** 原审校中归本分支的 P1/P2 项（docs/CRATE 13+1、工具链/CI、依赖门禁与 unsafe 扫描、`SlotMap` `compact`/`retain`/`capacity` 语义、Q12/math 修复、benches、属性测试）基本落实且**门禁全绿**：`cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`（100 单测 + 13 集成/属性 + 6 文档测试 = **119**，0 失败）、`cargo bench -p wb_core`（**28 项**全部输出）；本地按 `ci.yml` 脚本模拟 `deps` 门禁与 unsafe 扫描均通过（unsafe 命中 0；lock 仅 13 个 workspace 包；13 个 crate 直接依赖全在 R0 允许列）。FNV-1a 新增 4 组向量已用独立 Python 复算逐位吻合；117 项测试均为确定性，无时间敏感/flaky 断言。

**但发现 1 个 P1 正确性缺陷**：`SlotMap::compact()` 截断尾部槽位后，追加 `insert` 会把被截断下标的新槽世代重置为 `1`，使**压实前被搬移项的旧 `SlotKey`（下标 ≥ 新 len 且历史上世代为 1 者）在后续 `insert` 后重新变为有效**，指向新插入的值（ABA/旧键复活）。这与 `compact()` 文档承诺「被移动项旧键立即失效／空闲、已失效旧键保持无效」直接冲突，且 T-01 属性模型对同 `(index, gen)` 的旧键复活是盲的（不会报错）。修复局部但必须在后续 `wb_sim::Table` 复用 `compact` 之前闭合。另有 6 项 P2（文档 R0 版本漂移 v0.2→盘上 v0.3、`SystemId` 行数 70/71 误写、提交主题 >72 字符、修复报告测试数/基准数字小偏差、Q12 属性参考实现镜像生产实现、`compact` 复杂度/分配措辞）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 原审校 P1/P2 闭合度 | 8.5 | P1-1/2/3/5(API)/7/8 与 P2-1/3/5/6 的文档部分均落地；残余 P0/ids/rng/hash/sys 明确归 `feat/i1-wbapi`。 |
| 正确性（本分支改动范围） | 8.0 | `fixed.rs`/`math.rs` 修复正确；`SlotMap::compact` 存在旧键复活（P1-1）。 |
| 测试/基准质量 | 8.5 | 13 集成/属性测试覆盖 T-01/02/03/08–14，新增单测 13 项；28 项微基准零依赖可跑；T-01 盲区与 Q12 参考实现镜像实现为扣分点。 |
| 文档/CI 事实性 | 7.5 | crate 数 13+1、工具链 1.100.1、许可证 TBD、unsafe/依赖门禁均与盘上一致；R0 版本号仍写 v0.2（盘上 v0.3）、`SystemId` 行数写错。 |
| 可合并性 | 8.5 | 与 `feat/i1-wbapi` 仅 `crates/wb_core/src/lib.rs` 一处重叠（同为 2 行模块表 + sys 行文字冲突）；测试/基准 API 与 i1 改动兼容。 |

**问题计数：P0 × 0，P1 × 1，P2 × 6**（详见 §4）。

---

## 1. 复核门禁与实测

| 检查 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check` | PASS（exit 0） |
| Clippy | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS（13 crate + benches/tests，0 警告） |
| 测试 | `cargo test --workspace --locked --offline` | PASS：`wb_core` 100 单测（error 3 / fixed 19 / hash 12 / ids 7 / math 12 / rng 14 / slotmap 22 / sys 5 / time 6）+ 集成/属性 13（hash 4、math 3、q12 2、slotmap 4）+ 文档测试 6 = **119**；其余 12 crate 0 测试；0 失败 |
| 微基准 | `cargo bench -p wb_core --locked --offline` | PASS：28 项全部输出（见下表） |
| 依赖门禁（模拟 ci.yml `deps` job） | `Cargo.lock` 白名单 + `cargo tree --locked --offline -p <crate> --depth 1` + 禁边 + `wb_script` | PASS：lock 仅 13 个 workspace 包；无 `crates/wb_script`；直接依赖逐一匹配 R0 §3.1 允许列；禁边无命中 |
| unsafe 扫描（模拟 ci.yml） | `grep -rnE '\bunsafe\b' crates/*/{src,benches,tests} --include='*.rs' \| grep -vE '(forbid\|deny\|allow)\(unsafe_code\)' \| grep -vE '^[^:]+:[0-9]+:[[:space:]]*//'` | PASS：0 行命中 |
| 工具链 | `rust-toolchain.toml` / `rustc --version` | PASS：`channel = "1.100.1"` + rustfmt/clippy；`rustc 1.100.1` |
| 独立复算 | Python 复算 FNV-1a 64/128 新增 4 组向量（`"x"`, `"1234567"`, `"0123456789abcdef"`, 字节 0..15） | PASS：与 `tests/hash_properties.rs:149-170` 逐位一致 |

### 1.1 微基准实测（本审校运行；Windows 11 / rustc 1.100.1 / 非隔离负载 / 3–5 轮最小；**非验收阈值**，状态戳 `【I0 微基准·开发机·审校复跑】`）

| bench | 本审校 ns/op | 报告 §3 ns/op | 备注 |
|---|---:|---:|---|
| `pcg32_next_u32` | 1.08 | 1.42 | 与 EV-P13（1.12 ns/u32）同量级 |
| `pcg32_next_u64` | 2.29 | 2.29 | 一致 |
| `splitmix64_next_u64` | 0.84 | 0.97 | |
| `splitmix64_next_u32` | 0.95 | 1.03 | |
| `rngstream_next_u64` | 0.85 | 0.87 | |
| `pcg32_below_1000` | 1.43 | 1.27 | |
| `rngstream_fork` | 1.32 | 1.48 | |
| `fnv1a_64_5mib` | 0.91 ns/B（4.79 ms） | 0.98 ns/B（5.14 ms） | 对照 EV-P14 5.52 ms/5.6 MB |
| `fnv1a_128_5mib` | 0.95 ns/B（4.99 ms） | 0.95 ns/B（4.99 ms） | |
| `wyhash_light_5mib` | 0.31 ns/B（1.60 ms） | 0.29 ns/B（1.51 ms） | |
| `statehasher_write_bytes_5mib` | 1.23 ns/B（**6.43 ms**） | 1.17 ns/B（6.12 ms） | 慢于 wyhash 4×；印证 DEV_STANDARDS「6.4 ms」口径 |
| `statehasher_write_u64_1m` | 9.51 | 9.7 | |
| `hash_u64_slice_100k` | 2.28 | 2.28 | 一致 |
| `mix64` | 0.70 | 0.71 | 一致 |
| `sin_cos_lut` | 1.50 | 1.55 | |
| `fast_exp2` | 4.43 | 4.49 | |
| `fast_ln` | 4.57 | 4.46 | |
| `isqrt_u64` | 28.0 | 26.1 | |
| `q12_mul` | 3.14 | 3.25 | |
| `q12_div` | 4.09 | 4.37 | |
| `q12_checked_div` | 5.73 | 6.29 | |
| `q12_sqrt` | 12.58 | 12.2 | |
| `q12_lerp` | 4.83 | 4.97 | |
| `slotmap_insert_1m` | 2.75 | 3.18 | |
| `slotmap_insert_remove_reuse_1m` | 7.51 | 8.86 | |
| `slotmap_iter_1m` | 1.06 | 1.03 | |
| `slotmap_lookup_1m` | 1.08 | 1.14 | |
| `slotmap_compact_1m_half_vacant` | 50.4 | 49.7 | 含半表删除 + `BTreeMap` 映射构建（冷路径） |

量级与报告一致；单项最大偏差约 25%（`pcg32_next_u32`/`slotmap_insert_1m`），符合「非空闲机、单次运行」说明。28 项数量与报告一致。

---

## 2. 逐项检查（检查项 1–5）

### 2.1 检查项 1：原审校闭合（`docs/I0_FIX_REPORT.md` 对照表 vs 真实代码/结果）

| 原项 | 报告自述 | 审校结论 | 证据 |
|---|---|---|---|
| P1-1 docs R0 状态 / crate 13+1 | 已修 | **PASS（附 P2-1/P2-2）** | 盘上 workspace 13 members（`Cargo.toml:4-18`），新增 `crates/wb_mod|wb_net|wb_narrative`（各自 `Cargo.toml` 依赖边 = R0 允许列）；`wb_script` 未建；docs/README 已删「尚未落盘」（grep 仅剩 `I0_REPORT.md:6,73` 历史说明与 `sys.rs:10`）；`ARCHITECTURE.md:13-17,140-142,203-231`、`DEV_STANDARDS.md:35,43,47` 写明 13+1、`wb_ui` 非独立、`wb_data` 名称冻结、差异表。**偏差**：全部仍写 R0 **v0.2**（盘上已 v0.3，P2-1）；`ARCHITECTURE.md:210` 写 §2.2「71 行（核心 70 + Mod 区间）」而盘上为 74 行（73 核心 + MOD，P2-2）；`sys.rs:10` 仍称 R0 未落盘（归 i1，合入后消失）。 |
| P1-2 工具链/CI 固定 | 已修 | **PASS** | `rust-toolchain.toml:1-3` channel 1.100.1 + rustfmt/clippy；`ci.yml:10,19-22,32-35,45-47,57-59` 四 job 均用 `env.RUST_TOOLCHAIN=1.100.1`；clippy/test 加 `--locked`（`:37,49`）；`Cargo.lock` 含 13 包且 `--locked` 通过。 |
| P1-3 CI 依赖门禁 + unsafe 误报 | 已修 | **PASS** | `ci.yml:51-134` 新 `deps` job（lock 白名单、`wb_script` 目录/树门禁、13 crate 直接依赖白名单、11 条 `forbid` 传递闭包检查）+ `:136-150` unsafe 独立词扫描并排除 `(forbid\|deny\|allow)(unsafe_code)` 与 `//` 注释；本地按同逻辑实测 `fail=0`、unsafe 命中 0；`ARCHITECTURE.md:95-120` 命令已同步修正。小注：`grep -q` 在 `pipefail` 下遇 SIGPIPE 的理论假阴性风险（当前输出仅十余行，不现实；可改 `grep -E ... >/dev/null` 或 `if ... ; then` 去 `-q`，非阻断）。 |
| P1-4 `Pcg32::from_state` | 归 i1 | **N/A（范围外，已核实未改 `rng.rs`）** | `git diff main..fix/i0-contract -- crates/wb_core/src/rng.rs` 为空。 |
| P1-5 SlotMap 压实 + `capacity()` | 已修 | **PARTIAL：API/文档 PASS，正确性 FAIL（P1-1）** | `capacity()`→`slots.capacity()`（`slotmap.rs:185-187`）；新增 `slot_count()`/`vacant_count()`（`:193-201`）、`compact()`（`:377-424`）、`retain()`（`:443-464`）、`shrink_to_fit()`（`:470-473`）、`Iter/IterMut/IntoIter` + 3 个 `IntoIterator`（`:476-578`）；模块/类型文档写明与 R0 `Handle/Table` 关系（`:22-35`）。**缺陷**：`compact()` 截断尾部后 `insert` 世代重置 1 → 旧键复活（见 §4 P1-1）。 |
| P1-6 StateHasher/blake3 口径 | 部分（文档已统一） | **PARTIAL（如自述；文档 PASS，`hash.rs` 归 i1）** | `DEV_STANDARDS.md:164`、`ARCHITECTURE.md:201-202`（禁止项 12）、`lib.rs` 文档均按口径更新；5 MiB 基准证实 `StateHasher` 6.43 ms > `fnv1a_64` 4.79 ms。合并 i1 后 `hash.rs` 文档亦闭合（i1 已改）。 |
| P1-7 微基准 | 已修（derive_seed/stream 待签名冻结） | **PASS** | `crates/wb_core/benches/{common/mod.rs,rng,hash,slotmap,q12,math}.rs`（零第三方 `Instant` harness，`harness=false` 5 个 `[[bench]]`）；28 项输出见 §1.1；`rng.rs:3-4` 注明 derive_seed/stream 待 i1。 |
| P1-8 属性/反例测试 ≥10 条 | 已修（rng/sys/ids 部分归 i1） | **PASS（附测试质量注记 P2-5）** | T-01（`slotmap_properties.rs:84-259`）、T-02（`:262-300`、`slotmap.rs:863-897`）、T-03（`slotmap.rs:1049-1078`）、T-08（`q12_properties.rs:90-162`，200,100 组）、T-09（`:165-270`）、T-10（`hash_properties.rs:40-127`，500 组随机分块 + 5 MiB）、T-11（`:130-241`，FNV 向量独立复算吻合）、T-12（`math_properties.rs:36-99`，256 索引 + 100k 随机）、T-13（`:102-238`）、T-14（`:241-267`）+ `compact/retain/IntoIterator/零世代/checked_mul/saturating/from_f64_checked/clamp` 新单测。未覆盖项 T-04/05/06/07/T-15 与报告归属一致。 |
| P2-1 Q12 API/math 口径 | 已修 | **PASS** | `fixed.rs`: `to_f32` 文档（`:21-23,158-163`）+ 测试（`:815-824`）、`checked_mul`（`:240-248`）、`saturating_add/sub/mul/div`（`:207-227`）、`from_f64_checked`（`:142-156`）、`clamp` `debug_assert!`（`:289`）+ `#[should_panic]`（`:826-831`）；`math.rs:38-39` 注释 + `SIN_LUT[128]=0.0`（`:169`）；`fast_ln` 文档按实测改写（`:408-410`）；`DEV_STANDARDS.md:153-160` 改为 256 项 f32 表 + 二阶泰勒实际口径。 |
| P2-2 hash 文档/哨兵 | 部分归 i1 | **PARTIAL（如自述）** | `hash_properties.rs:179-188` 显式钉住 `wyhash_light("",0)==0` 哨兵；i1 保持该实现不变，合入后断言仍成立；`write_i32/i64` 归 i1。 |
| P2-3 ids/slotmap/error | 部分已修 | **PASS（slotmap/error 部分）** | `error.rs:12-13` `#[non_exhaustive]` + 文档；`SlotMap` IntoIterator、`from_parts(_,0)`/`INVALID` 测试（`slotmap.rs:1081-1092,1095-1126`）；`OrderKey` 归 i1。 |
| P2-4 rng | 归 i1 | **N/A** | 未改 `rng.rs`。 |
| P2-5 时间常量命名 | 已修（文档） | **PASS** | `DEV_STANDARDS.md` 已无 `TICKS_PER_YEAR`，为 `TimeConsts::YEAR_TICKS`（grep 确认）；`time.rs` 未改、现有 6 测试通过。 |
| P2-6 提交规范/许可证 | 已修（规范与说明） | **PARTIAL（P2-3）** | `DEV_STANDARDS.md:239+` §9 白名单与本提交 `fix(I0)` 类型 + `Co-Authored-By` 符合、`Cargo.toml:25-26` 与 `ARCHITECTURE.md:219`/`DEV_STANDARDS.md:320` 许可证 TBD 说明一致；**但** `430f991` 主题 90 字符 > §9 自定 ≤72 限制（P2-3）。 |
| P2-7 占位 docs / DEV RNG 段 / 差异表 | 部分已修 | **PARTIAL（如自述）** | `DEV_STANDARDS.md:135` 删除 salt 计数器入档；`ARCHITECTURE.md:203-231` 差异表；其余占位 crate 文档归对应里程碑，边界诚实。 |
| P2-8 default-members/strip | 未做 | **N/A（建议保留，非 I0 门禁）** | 如自述。 |

### 2.2 检查项 2：正确性（本 diff 范围）

- **`slotmap.rs` `retain` / `clear` / `insert` / `remove`：PASS。** `bump_generation` 回绕跳过 0（`:582-585`）；`retain` 升序回调、世代加一、LIFO `free.push`（`:443-464`）；`clear` 对占用槽加一、全部入 `free`（`:303-317`）；`insert` 复用 LIFO，容量上限 `u32::MAX-1`（`:208-234`）；与现有 `lib.rs` 及其它模块无耦合破坏（clippy/test 全 workspace 通过）。
- **`slotmap.rs` `compact`：FAIL（P1-1，见 §4）。** 其它方面验证通过：原地搬移不 drop 存活值（`compact_remaps_live_keys_and_releases_memory` 计数断言）、稠密恒等映射、`remap` 覆盖全部旧活键、`slot_count()==len()`、`vacant_count()==0`、目标槽沿用其"下一世代"（删除/搬离时已 bump，旧指向目标槽的键继续失效）。推进到失败的机制仅在「截断后重新追加」。
- **`fixed.rs` Q12：PASS。** `checked_mul`/`checked_div` 与 `round_div` 同规则（半数远离零；`checked_div` 除零/商越界→`None`）；`saturating_*` 与固有 `add/sub/mul/div` 等价；`from_f64_checked` 对 NaN→`InvalidArgument`、±∞/越界→`Overflow`、`round(4096·v)` 边界正确；`to_f32` 仅显式 `i32→f32` 一次最近舍入且文档/测试一致；`clamp` debug 断言 + release 确定分支；`sqrt` 上界安全（最大 radicand ≈ 2^43，root ≈ 2.97e6 < i32::MAX）。
- **`math.rs`：PASS。** `SIN_LUT[128] ∈ 0.0`（`:169`），`sin_cos_lut(0x8000_0000)==(0.0,-1.0)` 精确；`SIN_LUT[64]==1.0`、`SIN_LUT[192]==-1.0`；`fast_ln` 实现未改、文档按实测（近 1 绝对误差、`f32::MAX` 3.4e-9）修订；`fast_exp2`/`isqrt_u64` 未改，全部边界/随机属性测试通过。
- **`error.rs`：PASS。** `#[non_exhaustive]` 仅限制下游穷举 `match`，不阻止构造现有变体；`feat/i1-wbapi` 中仅 `Err(CoreError::InvalidArgument(..))` 构造（同 crate `ids.rs` 内），无外部穷举 match，合入无编译风险。
- **`ids.rs`/`rng.rs`/`hash.rs`**：本 diff 未改（归 `feat/i1-wbapi`），按要求不重复审；其中 `ids.rs`/`rng.rs` 已有 P0 项仍在 `main`，合并计划见 §5。

### 2.3 检查项 3：测试/基准质量

- **覆盖度：PASS。** 119 项与报告一致（100 单测 + 13 集成 + 6 文档）；新增 13 个单测（fixed +5、slotmap +8）与 13 个集成测试函数；报告的 T-01/02/03/08–14 均可一一对应；rng/sys/ids 部分明确未覆盖并归属 i1，无夸大。
- **flaky/时间敏感：PASS。** 全部测试使用固定种子 SplitMix64 采样/固定向量，无 `sleep`/墙钟断言；单测+集成测试总耗时约 0.04 s（dev profile `opt-level=1`）；Q12 200k、`math` 100k 等随机量均为确定性伪随机。
- **基准：PASS（有非阻断注记）。** 28 项全部输出；手写 `Instant` harness 取多轮最小，`black_box` 防止消除；报告数字与本机复跑同量级（见 §1.1）；`cargo bench` 还会跑 lib 测试二进制（bench profile 下 `debug_assertions` 关，`clamp_panics` 等 1 项被 `cfg` 排除 → 99 ignored），无失败；属正常 Cargo 行为。
- **质量注记（P2-5）：** ① `slotmap_properties.rs` 的 T-01 对旧键复活的盲区（§4 P1-1）；② `q12_properties.rs` 的「independent i128 reference」（`round_div_ref`/`mul_ref`/`div_ref`/`checked_*_ref`）与生产 `round_div`/`mul`/`div` 逐行同构，验证的是 Q12 包装与饱和路径的转写，而非舍入规则本身的独立正确性（仍可接受为 spec oracle，但建议换成不同分解的参考或注明）；③ 单测 `fixed.rs` 的 `clamp_panics_in_debug_when_bounds_reversed` 仅在 debug 断言开启时运行（CI `cargo test` dev profile 下会运行，合理）。

### 2.4 检查项 4：文档/CI 事实性

| 事实点 | 盘上/实测 | 文档 | 结论 |
|---|---|---|---|
| workspace 成员数 | 13（`Cargo.toml:4-18`；`Cargo.lock` 13 包） | 13 active + 1 保留（`wb_script` 不创建）、`wb_ui` 非独立 | PASS |
| crate 依赖边 | 13 crate 直接依赖全在 R0 允许列；无禁边 | `ARCHITECTURE.md:71-91,100-120`、`DEV_STANDARDS.md:35-47`、`ci.yml:69-128` | PASS |
| 工具链版本 | `rustc 1.100.1`；`rust-toolchain.toml` `1.100.1` + rustfmt/clippy；`rust-version="1.100"`、edition 2024、resolver 3 | README/DEV/I0_REPORT 一致 | PASS |
| 许可证 TBD | `Cargo.toml:25-26` `MIT OR Apache-2.0` + TBD 注释，无 LICENSE 文本 | `ARCHITECTURE.md:219`、`DEV_STANDARDS.md:320` 明示 TBD | PASS |
| R0 版本 | 盘上 `CONTRACTS-R0.md:3` 为 **v0.3**（2026-12-17，mtime 19:35，晚于提交 19:32）；§6 记录 v0.2→v0.3 | 47 处引用 v0.2（README/ARCHITECTURE/DEV/GLOSSARY/I0_REPORT/I0_FIX_REPORT/lib.rs/Cargo.toml） | **P2-1** |
| `SystemId` 行数 | R0 v0.2/v0.3 §2.2 共 **74 行**（核心 73 常量 `SYS-0001..0094` 含空号 + `SYS-8000 MOD`；changelog v0.2 明写「总表 74 行」）；`feat/i1-wbapi` `sys.rs` `ALL: [Self; 73]` | `ARCHITECTURE.md:210` 写「§2.2 71 行（核心 70 + Mod 区间）」；`lib.rs:17` 写「核心 70 项 + Mod 区间」 | **P2-2** |
| 测试数 119 | 100 + 13 + 6 = 119 | I0_FIX_REPORT、I0_REPORT、README 一致 | PASS（报告 P1-5「新增单测 7 项」少计 1：实为 8 个） |
| 基准数字 | 本机复跑见 §1.1；StateHasher 6.43 ms | 报告 6.12 ms；DEV_STANDARDS `:164` 6.4 ms | **P2-4（小偏差）** |
| 提交规范 | 主题 90 字符；正文 `Co-Authored-By` 齐全；类型 `fix(I0)` 合法 | DEV_STANDARDS §9 自定 subject ≤72 字符 | **P2-3** |
| CI 可运行性 | YAML 结构正确（`on.push.branches/on.pull_request`、4 job、`env` 上下文用于 step `with` 在 GitHub Actions 合法；`dtolnay/rust-toolchain@master` + `toolchain`/`components` 输入有效）；`deps`/unsafe 本地等价脚本通过；`--offline` 零依赖可行 | — | 本地可模拟部分 PASS；GitHub 首次实际运行需推送后确认（与报告一致） |

### 2.5 检查项 5：可合并性（与 `feat/i1-wbapi`）

- **文件重叠仅 1 个**：`comm -12` 结果是唯一文件 `crates/wb_core/src/lib.rs`（i1 另改 `wb_core/src/{hash,ids,rng,sys}.rs`、增 `wb_api/**` 与 `docs/I1_WBAPI_REPORT.md`；均与本分支无交集）。`Cargo.toml`/`Cargo.lock`/`error.rs`/`fixed.rs`/`math.rs`/`slotmap.rs`/`tests/**`/`benches/**`/docs 无重叠。
- **冲突内容**：两侧都改 `lib.rs` 模块表——本分支改 `slotmap` 行（`:12`）与 `sys` 行（`:17`）；i1 改 `ids`（`:11`）、`rng`（`:13`）、`hash`（`:14`）、`sys`（`:17`）行、示例（`:48-49`）与 re-export（`:76-85`）。`:17` 双方同改必有文本冲突，`:11-14` 相邻行嵌套变更可能连带冲突；均是纯文档表行，手工合并即可。
- **语义兼容性**：① i1 的 `hash.rs` 仅改文档、加 `Digest32`、加测试，`wyhash_light`/`hash_u64_slice`/`StateHasher` 算法未变 → 本分支 `hash_properties.rs`（含哨兵 `wyhash_light("",0)==0`、空切片非零、雪崩）合并后仍应通过（已比对 i1 文件内容）；② i1 的 `rng.rs` 保留 `SplitMix64::new/next_u32/next_u64`、`Pcg32::new/next_u32/next_u64/below`、`RngStream::from_seed/next_u64/fork/state` → `benches/rng.rs` 与 `math.rs` 单测（用 `crate::rng::SplitMix64` 采样）编译通过；③ i1 的 `ids.rs` 保留 `EntityId` 别名/`OrderKey`；`slotmap.rs`/`fixed.rs`/`error.rs` 不依赖 ids/sys/rng 语义；④ `CoreError` 加 `#[non_exhaustive]` 对 i1 无影响（无外部穷举 match）；⑤ 两侧测试不重名/不冲突（i1 仅在 `wb_api/tests/size_report.rs` 加测试）。
- **合并建议**：**先合 `feat/i1-wbapi`，再把 `fix/i0-contract` rebase/merge 到其上**（i1 承担 P0 契约重写、体积大且是 I1 阻断项；本分支是 docs+wb_core 清理）。解决 `lib.rs` 时：保留 i1 的 `ids`/`rng`/`hash`/`sys` 行、示例与 re-export，并把本分支 `slotmap` 行的 `compact`/`retain`/`shrink_to_fit` 文案并入 i1 的 slotmap 行；**不要**让本分支的 `sys` 行「核心 70 项」覆盖 i1 的「73」口径（统一写「R0 v0.3：核心 73 项 + Mod 区间」）。合并后同步把 docs 的 v0.2 改为 v0.3、修正 `SystemId` 行数，重跑 fmt/clippy/test/bench + `deps`/unsafe 门禁。若必须先合本分支也可以（仅 docs/新 API，无破坏），但 i1 rebase 时同样需手工合并 `lib.rs`，且仓库在合入 i1 前仍带 P0-1..3 旧实现。

---

## 4. 问题清单

### P0（无）

无。

### P1（1 项）

| ID | 严重度 | 位置 | 问题 | 修复建议 |
|---|---|---|---|---|
| **P1-1** | 高（正确性/文档契约） | `crates/wb_core/src/slotmap.rs:377-424`（`compact` 的 `truncate` 在 `:419`；`insert` 新槽世代固定 `1` 在 `:223-233`）；文档承诺 `:351-354`、`:189-191`；测试盲区 `crates/wb_core/tests/slotmap_properties.rs:179-197,247-257` | **`compact()` 后旧 `SlotKey` 可复活（代际 ABA）**：`compact` 把存活项搬到 `0..len` 后 `slots.truncate(write)`，被截断下标（`len..old_len`）的世代记忆被丢弃；之后 `insert` 追加到这些下标时 `generation = 1`。凡压实前这些下标曾以世代 1 被分配（几乎必然），其旧键 `SlotKey(index, 1)` 就与追加的新键**逐位相同**，从「已失效」变为有效并指向新值。反例（即 `compact` 的文档测试 `slotmap.rs:358-376` 再加一步）：`a=(0,1), b=(1,1), c=(2,1)`；`remove(b)`；`remap=compact()` 后 `c` 失效、`remap[&c]=(1,2)`；再 `insert(100)` 得到 `SlotKey(2,1) == c`，此时 `map.get(c) == Some(&100)`（且 `map.remove(c)` 会删掉新值）。同理对任何被搬移且在 `>= new_len` 下标的旧键成立。这违反类型文档「被移动项旧键立即失效」「空闲/已失效旧键保持无效」「之后 insert 追加新槽位（世代从 1 开始）」三者不能同时成立，也削弱 `SlotMap` 的代际安全（若 `wb_sim::Table` 复用 `compact` 并按文档持有旧键，会静默指向新实体）。T-01 属性模型按 `(index,gen)` 比较键，复活键与模型新键相等，因此测不出。 | ① `compact()` 截断前保留被截断尾部的「下一世代下界」（例如 `gen_floor: Vec<u32>` 或 `BTreeMap<u32,u32>`，记录 `write..old_len` 每个下标的下一世代，来源就是截断前这些 `Vacant{generation}` 已 bump 的值）；`insert` 追加新槽时若该下标有 floor 则使用它并移除条目（没有则 `1`），保证世代对同一下标**全局单调**、不重复发放。② 或者在结构上保留被截断槽位的世代水位（4 B/槽的 `Vec<u32>` 或按区间存储），在 `compact` 间合并。③ 增加回归测试：`compact()` 后对被搬移旧键（尤其下标落在新 `len..old_len` 区间、世代 1）断言 `!is_valid`/`get==None`，再 `insert` 后重新断言旧键仍无效且 `remove(old)` 不触碰新值；T-01 模型同样补「压实后对旧历史键全量复查（含之后追加）」；修复文档「之后 insert 世代从 1 开始」为「从该下标未发放过的新世代开始」。 |

### P2（6 项）

| ID | 位置 | 问题 | 建议 |
|---|---|---|---|
| **P2-1** | `README.md:7,60,127,136,141`；`docs/ARCHITECTURE.md:5,7,13,86,105,122,140,149,183,203-231`；`docs/DEV_STANDARDS.md:35,135-137,153-164`；`docs/GLOSSARY_LINKS.md:3,37,74-75`；`docs/I0_REPORT.md:6`；`docs/I0_FIX_REPORT.md:6`；`crates/wb_core/src/lib.rs:17`；`Cargo.toml:3`；`ci.yml:60,86,134`（共 47 处 `v0.2`） | 契约版本号漂移：盘上 `CONTRACTS-R0.md` 现为 **v0.3**（mtime 19:35，晚于本提交 19:32；§6 变更记录 v0.2→v0.3 闭合 P0×4+P1×10）。v0.3 未改 crate 13+1、`C-03/ID-*`、`C-02/SYS-*` 编号表，故 I0 代码/依赖门禁不受影响；但 docs 全部以 v0.2 为「唯一权威」且未体现 v0.3 delta（`INTEGRATE` 默认关 + `DeferredSettlement` 回退、`EVO` 改为 `Background/Periphery` 持久分区、`world_hash` 懒层规范化 `C-01/INV-09`、`Price(i64)`、`C-04/PATH-01`、`C-03/NET-01`、`DetL1–3`/`LOD0–3`），STG 预算与类型口径也可能在 I1 起被引用。 | 统一改为「R0 v0.3（当前盘上权威）」或写「v0.2 引入、v0.3 沿用的 §3.1/ID/SystemId 口径」；在 `ARCHITECTURE.md §5` 差异表补一行 v0.3 delta 对 I0 无影响、归各里程碑的说明；`GLOSSARY_LINKS.md` 版本表同步。 |
| **P2-2** | `docs/ARCHITECTURE.md:210`；`crates/wb_core/src/lib.rs:17` | `SystemId` 表行数写错：文档写「§2.2 71 行（核心 70 + Mod 区间）」/「核心 70 项 + Mod 区间」；R0 v0.2/v0.3 §2.2 实为 **74 行 = 核心 73 常量 + `SYS-8000 MOD` 区间**（v0.2 新增 `SYS-008B..0094` 共 10 项；v0.2 changelog 明写「总表 74 行」；`feat/i1-wbapi` 的 `sys.rs` 为 `ALL: [Self; 73]`）。 | 两处改为「核心 73 项 + Mod 区间（总表 74 行）」；`lib.rs` 若与 i1 合并则直接采用 i1 行文案并保留 slotmap 行。 |
| **P2-3** | 提交 `430f991` 主题 | 主题 `fix(I0): slotmap compaction, math/fixed fixes, docs/CI/deps gates, benches & property tests` 共 **90 字符**，超过 `docs/DEV_STANDARDS.md` §9 自定的 subject ≤72 字符限制——而本提交 P2-6 正是宣称修复提交规范。类型 `fix(I0)` 与 `Co-Authored-By` 尾注合法。 | 后续提交把主题压到 ≤72 字符（细节入正文）；不要求改写已提交历史，记录即可。 |
| **P2-4** | `docs/I0_FIX_REPORT.md:33`（「新增单测 7 项」）、`:34,64,67` 与 §3 表；`docs/DEV_STANDARDS.md:164` | 报告小偏差：① P1-5 写「新增单测 7 项」，实际新增 **8** 个 `slotmap` 单测（`slotmap.rs` 14→22；`fixed.rs` 14→19 新增 5；合计 87→100 即 +13），报告把 `into_iterator_impls_match_iter` 与 `iterators_size_hint_is_bounded_by_slots` 并成一项而写成 7；② 基准报告数字与本审校复跑存在 5%–30% 偏差（`pcg32_next_u32` 1.42 vs 1.08 ns、`fnv1a_64` 5.14 vs 4.79 ms、`StateHasher` 6.12 vs 6.43 ms、`isqrt` 26.1 vs 28.0 ns、`slotmap_insert` 3.18 vs 2.75 ns），且 `DEV_STANDARDS.md:164` 写 6.4 ms 与报告 6.12 ms 不一致。报告已声明单次非隔离、非阈值，属可接受波动，但文档口径宜统一。 | 报告改为「新增 8 项单测（slotmap +8、fixed +5，共 +13）」；`DEV_STANDARDS.md:164` 与报告统一为「≈6.1–6.4 ms（单次运行）」或写区间并注明非阈值。 |
| **P2-5** | `crates/wb_core/tests/q12_properties.rs:30-87` | T-08 声称「与独立 `i128` 参考实现逐位对拍」，但 `round_div_ref`/`mul_ref`/`div_ref`/`checked_div_ref`/`checked_mul_ref` 与生产 `fixed.rs:52-64,240-281` 同一公式、同一分支顺序（含除零饱和符号分支），独立性较弱：能捕捉 Q12 包装、饱和边界与 `i128` 移位错误，但若 `round_div` 的舍入规则本身有系统偏差，参考实现会同错。 | 可保留为 spec oracle，但建议在注释/文档定位为「独立转录的规格参考」；或改用不同分解的参考（如按 `|raw|` 商余分解 `q=n/d, r=n%d; 2r>=d → 远离零进位`）避免与实现同构。 |
| **P2-6** | `crates/wb_core/src/slotmap.rs:356,377-424,419-422` | `compact()` 文档措辞与实现细节不完全一致：称复杂度 `O(slot_count)`，但内部构建 `BTreeMap` 映射为 `O(n log n)`（冷路径可接受）；称「除返回的映射外不额外分配」，但 `shrink_to_fit` 可能重分配（且不保证归还内存），返回映射本身也分配节点。另建议在文档中明确「压实时被截断尾部的下标不会在之后被低世代复用」（依赖 P1-1 修复）。 | 文案改为 `O(n log n)`（含映射构建）/「除返回映射外至多由 `shrink_to_fit` 触发一次重分配」；与 P1-1 一并修。 |

---

## 5. 对合并/主进程的建议

1. **P1-1 合入前修复**（改动局限在 `slotmap.rs` 的 `compact`/`insert` + 1 条回归测试 + T-01 模型补强），这是本分支唯一阻塞项；修后重跑 `cargo test -p wb_core`、`clippy`、`fmt` 与 `bench slotmap`。
2. **P2-1/P2-2 随修复一并改文档**（成本低；版本号与行数属于「文档事实性」门禁），P2-3..P2-6 可记录或顺手修。
3. **合并顺序：`feat/i1-wbapi` → `fix/i0-contract`（rebase 后合并）**；唯一冲突文件 `crates/wb_core/src/lib.rs`：保留 i1 的 ids/rng/hash/sys 行、示例与 re-export，并入本分支 slotmap 行文案；`sys.rs:10` 的旧「尚未落盘」由 i1 重写消除；合并后跑全量门禁 + `cargo bench -p wb_core --locked` 复核一次（i1 的 rng 改动可能轻微影响 `benches/rng.rs` 数字，属预期）。
4. 不阻塞事项：`SlotMap` 与 R0 `Handle/Table` 的定位已在文档明确（通用 arena；`wb_sim::Table<T>` 自行实现 `alive` 位与阶段 8 压实，可复用 `compact`——复用前务必完成 P1-1 修复）；许可证仍 TBD，待主进程裁决后落盘 `LICENSE*`。
5. P0-1/P0-2/P0-3、P1-4、T-04..07/T-15、`OrderKey` NONE 约束、`Pcg32::from_state`、`salt` 宽度等继续由 `feat/i1-wbapi` 审校覆盖（不在本分支范围）。

---

## 6. 复核记录（只读命令与结果）

| 命令（在 `E:/新worldbox项目调查/game-worktrees/fix-i0-contract`） | 结果 |
|---|---|
| `git log --oneline -5` / `git show --stat 430f991` / `git diff --stat main..fix/i0-contract` | 2 提交（`393da1a`、`430f991`）；32 文件 +2986/−197；工作树干净 |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0，0 警告 |
| `cargo test --workspace --locked --offline` | wb_core：100 单测 + 13 集成 + 6 文档 = 119 全过；其余 12 crate 0 测试；0 失败 |
| `cargo bench -p wb_core --locked --offline` | 28 项输出（§1.1） |
| CI `deps` 脚本本地等价（lock 白名单 / 直接依赖 / 禁边 / `wb_script`） | 通过：lock 13 包；无 `crates/wb_script`；依赖树无 `wb_script`；各 crate 直接依赖均在允许列 |
| CI unsafe 扫描本地等价 | 0 命中 |
| `rustc --version && cargo --version` | `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1` |
| `git diff --name-only main..feat/i1-wbapi` 交集 `main..fix/i0-contract` | 仅 `crates/wb_core/src/lib.rs`；并核对 i1 的 `hash.rs`/`rng.rs`/`ids.rs`/`sys.rs` API 与解读兼容性 |
| Python 独立复算 | FNV-1a 64/128 4 组新增向量与 `hash_properties.rs:149-170` 逐位吻合 |
| 盘上权威核对 | `CONTRACTS-R0.md` 版本行 = v0.3；§2.2 `C-02/SYS-*` 去重后 74 行（含 `SYS-8000`）；v0.2 changelog「总表 74 行」；crate 13 active + 1 reserved |
| 局限 | 未在 GitHub 上实际跑 CI（无网络/推送权限）；未实际编译运行 `feat/i1-wbapi`（仅读其 diff/API 做兼容性推断）；P1-1 反例由代码路径推演（`compact` 文档测试示例 + 一步 `insert` 即可复现），未改动代码写入测试。 |
