# script-bench — 《新世界盒》脚本 VM 基准（Rhai vs wasmi vs wasmtime）

独立 Cargo 项目：用**同一段最小“生物决策”逻辑**（Rhai 脚本 vs 手写 WAT 模块）在三套候选运行时上实测调用开销、每 tick 批量、实例/内存与限额机制，为 I-01/I-03 辩论与蓝图 13/23 章的“可选脚本层”提供真实数字。不是游戏，不实现玩法。

- 完整结果（表格、口径、结论、`[待验证]`）：`synthesis/blueprint/prototype-results.md` 的「script-bench 脚本 VM 基准（2026-12-17）」一节
- 摘要：`synthesis/blueprint/prototype-results-SUMMARY.md`
- 原始日志：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`（完整 3 次）、`results/summary.txt`（3 次中位数汇总）、`results/probe.txt`（wasmi 燃料诊断）

## 环境与依赖

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1`、`x86_64-pc-windows-msvc`
- 测试机：12th Gen Intel(R) Core(TM) i7-12700H（14 核 / 20 逻辑线程，24 MiB L3）、15.8 GiB RAM、Windows 11 Home China 10.0.26100
- 依赖（crates.io 经代理 `127.0.0.1:7892` 下载成功，**未降级**）：
  - `rhai 1.27.0`（`default-features = false`, `features = ["std"]`；显式不启 `ahash/runtime-rng`；默认优化级别 Simple；默认 `Map` 为 BTreeMap）
  - `wasmi 2.0.6`（`default-features = false`, `features = ["std","stable","validate","wat"]`；`Config::consume_fuel(true)` + `Config::floats(false)`；默认 `CompilationMode::LazyTranslation`）
  - `wasmtime 51.0.1`（`default-features = false`, `features = ["cranelift","runtime","std"]`；`Config::consume_fuel(true)`）——**编译成功（约 4 分钟），未用 wasmi 替代，两者都测了**
  - `wat 1`（解析内联手写 WAT → wasm 字节，703 B）
  - `windows-sys 0.61`（仅 Windows：`GetProcessMemoryInfo` 读进程 `PrivateUsage`，用于每实例内存）
- 构建配置：`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1`
- 构建耗时：依赖全量编译（stub bin）**3 分 57 秒**；改用 WAT/特性后的 LTO 重链接 **4 分 39 秒–5 分 09 秒**（wasmtime+Cranelift 体积与链接成本；最终二进制 16.99 MB）。为此基准在 `Cargo.toml` 中直接依赖 wasmtime；若不想等待，可删掉 `wasmtime` 依赖与 `src/wasmtime_bench.rs`、`mod wasmtime_bench` 及 `main.rs` 中对应分支，只跑 Rhai/wasmi（构建会快很多）。

## 运行

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target'
cd prototype/script-bench
cargo build --release                                  # 首次约 4–5 分钟（主要在 wasmtime/Cranelift + LTO 链接）
E:/rust/target/release/script-bench.exe                # 全量：三引擎，约 70–90 s，打印到 stdout
E:/rust/target/release/script-bench.exe --only rhai    # 只跑一个引擎：rhai | wasmi | wasmtime
E:/rust/target/release/script-bench.exe > results/run1.txt 2>&1   # 保存原始输出
E:/rust/target/release/probe.exe                       # wasmi 燃料异常诊断（约 1 s）
python tools/summarize.py                              # 汇总 results/run{1,2,3}.txt → results/summary.txt
```

> 说明：`cargo run --release -- --only wasmi` 与 `cargo run --release --bin probe` 亦可（本仓库把 `CARGO_TARGET_DIR` 指向 `E:\rust\target`，二进制不在项目目录内；若自行设置其他 target 目录，用 `cargo run --release` 即可）。`results/run{1,2,3}.txt` 即用上述命令完整运行 3 次得到；`results/summary.txt` 为 3 次运行中位数与派生容量。

## 被测逻辑（`src/logic.rhai` 与 `src/logic.wat` 逐位一致）

输入（只读事实，i32，小端 96 B = 24 个 i32）：`hunger, health, near_prey, near_pred, prey_dist, pred_dist, energy, tick_phase` + 8 组邻居 `(kind, dist)`；`kind`：0 空、1 猎物/食草、2 捕食者、3 同类、4 食物/植物。逻辑：8 次邻居遍历循环（累计威胁/猎物分、方向打分、最近捕食者方向）+ 5 路分支（生命低/威胁高→逃跑；饥饿且有猎物→追猎；时段早且能量足→游荡；近处有捕食者→逃跑；否则吃草/闲逛），输出 `(action << 3) | dir`。全程整数/定点（4096 = 1.0），无浮点、无除法舍入。Rhai 通过 `call_fn` 传 8 个 i64 + 16 元素 `Array`；WASM 通过 `memory.write` 写 96 B 后调用导出 `think(ptr) -> i32`。模块另导出 `nop()`（空函数，量纯调用开销）与 `spin()`（忙循环，验证燃料/操作数上限）。

**正确性校验**：`gen_inputs(1 << 17)` 固定种子生成 131,072 条输入覆盖所有分支；三引擎输出与 Rust 参考实现 `reference_think` 逐条比较，全部 0 不一致（`CHECK ... mismatches=0`）。Rhai 另验证 `Scope` 变量跨刻持久且两 Scope 互不干扰（`STATE ... pass=true`）。

## 结果摘要（3 次运行中位数；详见 `prototype-results.md`）

| 项 | Rhai 1.27 | wasmi 2.0.6 | wasmtime 51.0.1 |
|---|---|---|---|
| 单次 think 均值（主口径：`max_operations=50k` / fuel reset 20k 每调用） | **≈16.2–16.4 µs**（不限 16.2 µs；≈21 ns/op，最大 ≈744 ops） | **0.42 µs**（nofuel 0.40 µs） | **0.13–0.15 µs**（nofuel 0.13 µs） |
| 空函数调用（`nop`） | 0.104 µs | 0.074 µs | 0.014 µs |
| 每 tick N=100 | 1.66 ms（4 ms 的 42%） | 0.049 ms（1.2%） | 0.0118 ms（0.3%） |
| 每 tick N=1000 | 16.78 ms（419%） | 0.445 ms（11%） | 0.123 ms（3.1%） |
| 每 tick N=4000 | 73.50 ms（1837%） | 1.474 ms（37%） | 0.573 ms（14%） |
| 0.4 ms 子预算可服务调用数 | ≈22–25 次/tick | ≈810–1,080 次/tick | ≈2,800–3,400 次/tick |
| Engine / 编译 | Engine 0.18 ms；compile 74 µs（2378 B） | Engine 0.1 µs；Module 6.75 µs（首次 178 µs；Eager 45–57 µs） | Engine 4.3 µs；Module 2.58 ms（首次 4.4 ms） |
| 每实例创建（Store+Instance / Scope） | `Scope`+4 变量 200 ns | 32.4 µs | 10.3 µs |
| 每实例内存 | ≈0.5 KiB（Scope+4 个 i64 变量，10k 实例实测） | 69.6 KiB（1 页 64 KiB + ≈5.5 KiB） | 79.2 KiB（1 页 64 KiB + ≈15 KiB） |
| think 限额消耗 | 最大路径 ≈744 ops | 稳态 745–883 fuel（**首调另 +2905**，见下） | 658–784 fuel |
| 超限中止（`spin`，限 10k / 50k） | `ErrorTooManyOperations`：0.21 ms / 1.08 ms | `OutOfFuel` trap：4.6 µs / 23.7 µs | `Trap::OutOfFuel`：3.3 µs / 11.1 µs |
| 正常 think 在 10k/50k 上限下 | 0/131072 失败 | 0/131072 失败 | 0/131072 失败 |

### 关键发现

1. **Rhai 比 wasm 慢约 40×（vs wasmi）/ 120×（vs wasmtime）**：成本几乎全在解释器（≈21 ns/操作，744 ops → ≈16 µs）；视图编码（Rhai 构造 16 元素 Array 0.13 µs、wasm 写 96 B 内存 6 ns）可忽略。0.4 ms 子预算下 Rhai 只能服务 ≈22–25 次调用/tick。
2. **规模/竞技场应选 wasm**：wasmi（纯 Rust 解释器，0.42 µs/调用，可 `floats(false)`）覆盖默认档 200 实体 `think_rate=10`（8.9 µs/tick）、大档 800 实体（36 µs/tick）、竞技场 1000 单位/刻（0.445 ms）；wasmtime（JIT，0.13 µs/调用）再快约 3×（4000 次/tick 仅 0.57 ms），但模块编译 2.6–4.4 ms、构建/二进制成本大。
3. **Rhai 只适合点缀档**：40 个脚本实体 `think_rate=5`（8 次/tick）→ 0.13 ms 可接受；200 实体 `think_rate=10`（20 次/tick）→ 0.33 ms 已占满 0.4 ms 子预算的 83%；800 实体（80 次/tick）→ 1.33 ms 超子预算 3.3×。
4. **每实体一个 wasm 实例不可行**：最小 1 页 64 KiB 线性内存 → 4000 实例 ≈272 MiB（wasmi）/ 309 MiB（wasmtime），且实例创建 32 µs / 10 µs 不能进 tick 热路径。可行方案：每 worker/分区 1 个 Store+Instance + 每实体固定状态区（本逻辑 64 B；4000 实体 = 256 KiB），把状态偏移传给 `think`；只有少量英雄/神话实体才各建实例（40–200 个 ≈ 2.8–15.8 MiB）。Rhai 的每实例 `Scope` 仅 ≈0.5 KiB、200 ns，但受解释速度限制。
5. **wasmi 首次调用的燃料坑（本项目 probe 发现）**：默认 `CompilationMode::LazyTranslation` 把函数首次翻译计入燃料——每个 `Engine` 的首次成功调用额外消耗 **+2905 fuel**（本 703 B 模块）。若每调用燃料上限设得紧（如 1000，稳态只需 794），首调会以 `ResumableOutOfFuel{required_fuel:2905}` 失败，且失败会持续到某次给足燃料；之后跨实例/跨进程逐输入燃料一致。修复：`Config::compilation_mode(CompilationMode::Eager)`（加载 45–57 µs，首调=稳态=794）或加载后预热调用一次。wasmtime 无此问题（复跑输出与燃料完全一致）。
6. **限额机制都可用且确定性中止**：Rhai `max_operations` 10k/50k 对正常 think 零影响、耗时 +≤2%，忙循环按上限耗时线性中止（≈21 ns/op）；wasmi/wasmtime fuel 在 10k/50k 下均在微秒级中止。注意：wasmi 与 wasmtime 的 fuel 单价不同、不可互比；外部 host 函数在 Rhai 中只计 1 op，需另设 host 调用配额。燃料/操作数是每调用预算，每 tick 全局预算仍由宿主按稳定 ID 累加 used 并提前截断。
7. **确定性**：整数/定点下三引擎对 131,072 输入与 Rust 真值 0 不一致；应只暴露整数/定点 API，禁用浮点/墙钟/未受控随机；Rhai 默认 BTreeMap（键序确定）、本构建关闭 `ahash/runtime-rng`；wasmi 可用 `floats(false)`（本基准已启用）。wasmtime JIT 跨平台/跨 CPU 逐位一致与真实 `WorldView` 构造开销未测 `[待验证]`。

## 目录与文件

| 文件 | 内容 |
|---|---|
| `src/logic.rs` | 公共输入生成（131,072 条，xorshift64 固定种子）、Rust 参考实现 `reference_think`、统计（均值/中位/p95/p99、逐次分布、每 tick 批量）与 `private_bytes()` |
| `src/logic.rhai` | Rhai 决策脚本：`think`、`nop`、`spin`、`think_stateful`（Scope 跨刻状态） |
| `src/logic.wat` | 同语义 WAT 模块（703 B wasm）：`think(ptr)`、`nop`、`spin`，1 页内存 |
| `src/rhai_bench.rs` | Rhai：Engine/AST/Scope 成本与内存、正确性、状态、操作数阈值二分、10k/50k 上限、调用/批量延迟 |
| `src/wasmi_bench.rs` | wasmi：Module/实例成本与内存、正确性+燃料、spin/think 燃料上限、4 种调用模式、批量 |
| `src/wasmtime_bench.rs` | wasmtime：同上（Cranelift 编译、Trap::OutOfFuel） |
| `src/bin/probe.rs` | 诊断：定位 wasmi 首调 +2905 fuel 异常、验证 Eager 模式、拆分 Rhai Array 构造与 wasmi 内存写入开销 |
| `src/main.rs` | 硬件信息、输入生成、`--only` 选择引擎、输出格式 |
| `tools/summarize.py` | 解析 `results/run{1,2,3}.txt`，输出 3 次中位数与派生容量到 `results/summary.txt`（仅标准库） |
| `results/run{1,2,3}.txt` | 完整运行原始 stdout（114 行/次） |
| `results/summary.txt` | 汇总与派生容量（每调用 µs、0.4 ms/4 ms 内可服务调用数） |
| `results/probe.txt` | probe 原始输出 |

## 口径与局限

- **微基准**：只测“单个几乎无状态函数 + 96 B 视图”的调用。真实成本还包括 `WorldView` 构造（感知过滤、10–100 条可见实体）、Intent 校验/合并、状态序列化、host 导入函数（rng/log/emit_intent）跨界调用、脚本调度与错误回退；这些未测 `[待验证]`。
- **单线程**：所有测量单线程串行；多线程分区（每分区独立 Store/实例）与固定归约顺序下的确定性未测。
- **计时粒度与负载**：本机 `Instant` 粒度实测 100 ns，wasmtime 的逐次 median/p95 被量化为 100–200 ns，**以批量循环均值为准**；测试期间机器有其他后台负载（run3 多数指标慢 10–40%，如 wasmi N=4000 为 1.474/1.460/2.009 ms），表中取 3 次中位数并标 `[波动]`。正式基线应在空闲机器上按《13》§12 复测。
- **燃料/操作数只验证了本模块本逻辑**：数值（≈744 ops、wasmi 745–883 fuel、wasmtime 658–784 fuel）随源码/wasm/运行时版本与配置变化，不能直接当作其他脚本的常量；换运行时版本后需重新标定上限并写入回放元数据。
- **未测运行时**：Luau（`mlua`）、Lua 5.4、LuaJIT、QuickJS、V8/Node、Python 等未纳入本原型；结论只在 Rhai / wasmi / wasmtime 三者之间成立。
- **未测场景**：脚本跨平台逐位一致、跨 CPU 的 wasmtime JIT 差异、NaN 规范化（本原型无浮点）、`on_progress` 全局预算中止、Rhai 的字符串/Map 重量级路径、`grain` 字节码特性、wasmi `deterministic` 特性。
- **OS 字符串**：`HW` 行的中文 OS 名称在 GBK 控制台下显示为乱码（不影响数据）；硬件信息为 `Microsoft Windows 11 Home China 10.0.26100`。
