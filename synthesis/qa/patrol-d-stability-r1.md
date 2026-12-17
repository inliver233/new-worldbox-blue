# D 线（稳定性与健壮性）第一轮严格巡检报告 — `patrol-d-stability-r1`

> 任务：`patrol-d-stability-r1`（对应 U39/D39 常设架构/健康度巡检、U38/D38 质量四维）。
> 巡检对象：游戏仓 `E:/新worldbox项目调查/game`（**只读 main 工作树**，未改任何代码、未建 worktree、未碰 git 写操作）。
> 巡检时间：2026-12-17 21:00–21:40（本地）。
> 工具：Rust 1.100.1 / cargo 1.100.1（`CARGO_TARGET_DIR='E:\rust\target-patrol-d'`）；自写只读扫描器 `E:/rust/patrol-d-tools/scan.py`（去注释/字符串/`#[cfg(test)]` 块后按 crate 统计，输出 `scan.json`）；`wb_headless.exe` 实测（来自上述 target 目录）。
> 交付：本报告 + `patrol-d-stability-r1-SUMMARY.md`。未改他人正文/代码，未写台账（由主进程登记 `ARCH-20261217-Dnn`）。
>
> **快照说明（重要）**：巡检期间主干处于高频合并窗口，HEAD 连续前进：
> `5e37b6e`(21:03) → `7ccccd7`(21:06) → `4122a55`(21:14) → `ec15ce0`(21:17) → `8c0b857/5bc164b`(21:20) → `4d45329/a74f142` → `d422a0c`(21:33)。
> 代码规模从 146 文件 / 91,326 行增长到 **208 文件 / 150,302 行**（13 个 crate，含 wb_render::audio、wb_narrative、wb_sim::ai、wb_sim::story、wb_world::edit 等新合并模块）。
> 本报告的计数与行号以 **`d422a0c`（2026-12-17 21:33）** 为最终快照；门禁在 `5bc164b` 与 `d422a0c` 各实跑一次（见 §7）。合并窗口内曾观察到一次瞬时 doctest 失败（`ec15ce0` 时 `wb_render --doc` 报 `encountered diff marker`，下一次合并即恢复），说明门禁必须在**合并提交**上跑并记录 SHA。

---

## 0. 结论摘要

| 维度 | 结论 | 关键数字 |
|---|---|---|
| `#![forbid(unsafe_code)]` / `unsafe` | **PASS** | 13/13 crate 根 `lib.rs` 均有（wb_headless 另有 `main.rs`+`build.rs`，wb_app 另有 `main.rs`）；crates 内 `unsafe` 词元 0 处（除 forbid 属性与文档） |
| `cargo fmt --check` | **PASS** | exit=0（d422a0c） |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS** | exit=0（d422a0c） |
| `cargo test --workspace --locked` | **PASS** | 44 suites，**1,155 passed / 0 failed / 5 ignored**（5 个均为手跑 bench，带运行说明） |
| 生产代码 `unwrap()`/`expect()`/`panic!`/`unreachable!`/`todo!`/`unimplemented!` | 低面但非零 | 生产 unwrap **2**、expect **8**（真实；wb_narrative 的 4 个为正则误报）、panic **1**（已文档化）、unreachable **2**、todo!/unimplemented! **0** |
| HashMap/HashSet 使用 | **PASS** | 生产代码 0 处（仅注释提及）；全量 `BTreeMap`/排序 `Vec` |
| 浮点分布 | **PASS（按白名单）** | wb_sim / wb_path / wb_api 生产 0 处 f32/f64；wb_world 仅 `gen/*` 138 处 f64（无 powf/exp/ln/sin/cos，仅 `+ - * / floor round sqrt`）；wb_core `math.rs` 33 处 f32 LUT/exp/ln（未进 sim，仅 `isqrt_u64` 被 wb_sim 用）；wb_render 275 处 f32（表现层允许） |
| 墙钟/线程/随机 | 1 处偏差 + 2 处提示 | wb_path `queue.rs:682` 每 tick 调 `Instant::now()`（遥测，默认不影响裁决）；无 `rand`；生产代码无 `thread::spawn`；无原子类型 |
| 资源上限（存档/内容/CLI） | 大体良好，有缺口 | wb_save 容器/段/实体/事件/地形/回放均有显式上限；**缺口：wb_headless 场景解析器无递归深度上限（已实测栈溢出）**、wb_data 目录读取无大小/深度/symlink 防护、`WorldMap::new` 无边长上限 |
| 并发 | **1 个 P0 竞态** | wb_data `Index::pair_cache` 跨两次加锁的 TOCTOU：`contains_key` 后重锁再 `&cache.map[&key]`，并发 `clear_pair_cache()` 可致 panic |
| release `overflow-checks` | 核心 7 crate 有；**缺 wb_narrative** | wb_core/wb_api/wb_data/wb_path/wb_world/wb_sim/wb_save = true；wb_narrative（新核心逻辑）未列入 |
| 依赖/审计 | 离线受限 | 默认 feature 第三方 15 个（直依赖仅 serde/ron/blake3）；`Cargo.lock` 412 包（Bevy 0.20.1 仅 `wb_app` optional `bevy_view`，闭包 264 包）；`cargo-audit`/`cargo-deny` 未安装（离线未跑） |
| 风险分级 | **P0 = 2，P1 = 7，P2 = 11** | 详见 §8 |

**最值得马上做的 5 条整改**：① `wb_headless` 场景/JSON 解析器加递归深度上限（D-01，已实测可被 4 KB 输入打崩）；② `wb_data::Index::pair_cache` 改为单锁 `get()` 查找（D-02）；③ `wb_data::load::read_dir` 停止静默吞 IO/UTF-8 错误（D-03）；④ `wb_path::PathQueue` 遥测与确定性分离（D-04）；⑤ 公共构造器加边长/面积上限：`WorldMap::new`、`EcoLayer::new`、`FlowBuilder::new`（D-05）。

---

## 1. Panic 面（生产代码，已剔除 `tests/`、`benches/`、`examples/`、`tests.rs`、`bench.rs` 与 `#[cfg(test)]` 块）

### 1.1 每 crate 生产代码计数（快照 `d422a0c`）

| crate | 生产行 | 测试行 | `unwrap()` | `expect(` | `panic!` | `unreachable!` | `todo!`/`unimplemented!` | `assert!`（生产） |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| wb_api | 2,113 | 52 | 0 | 0 | 0 | 0 | 0 | 0 |
| wb_app | 1,115 | 62 | 0 | 0 | 0 | 0 | 0 | 0 |
| wb_core | 7,699 | 1,702 | 0 | 1 | 0 | 0 | 0 | 1（const 布局断言） |
| wb_data | 12,208 | 2,881 | 1 | 2 | 0 | 0 | 0 | 0 |
| wb_headless | 7,161 | 2,201 | 0 | 0 | 0 | 0 | 0 | 0 |
| wb_mod | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| wb_narrative | 5,784 | 2,442 | 0 | 4* | 0 | 0 | 0 | 0 |
| wb_net | 18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| wb_path | 7,022 | 797 | 1 | 1 | 0 | 0 | 0 | 0 |
| wb_render | 16,039 | 2,660 | 0 | 0 | 0 | 0 | 0 | 25（全为 const 布局断言） |
| wb_save | 8,957 | 1,070 | 0 | 2 | 0 | 0 | 0 | 0 |
| wb_sim | 29,769 | 10,153 | 0 | 2 | 1 | 0 | 0 | 0 |
| wb_world | 18,669 | 9,916 | 0 | 0 | 0 | 2 | 0 | 57（55 const 布局断言 + `chunk.rs:279` const + `grid.rs:305` 运行时断言） |
| **合计** | **116,574** | **33,936** | **2** | **8（真实）** | **1** | **2** | **0** | **83（其中 81 const）** |

\* wb_narrative 的 4 个 `expect(` 命中是 `crates/wb_narrative/src/value.rs:380/457/482/496` 中解析器自定义方法 `self.expect(b'"')?`，**不是** `Option::expect` 崩溃点；该 crate 生产 unwrap/expect/panic 实际为 0。

> 方法学说明：扫描器先按 Rust 词法剥离 `//`、嵌套 `/* */`、字符串/原始字符串/字节串/字符字面量（修复了 `'"'` 导致的大段误剥离），再按花括号配平移除 `#[cfg(test)]` 项；行号以保留换行的剥离文本对齐。宏展开代码（`macro_rules!` 生成）不计入，属已知盲区。测试文件内 `unwrap` 378 / `expect` 342 / `assert` 1,171，属测试代码，未计入。

### 1.2 生产 panic 面全量清单与分类

**A. 合理不变量（构造/静态表保证，不可能由外部输入触发）**

| 位置 | 内容 | 判定 |
|---|---|---|
| `wb_core/src/blake3.rs:302` | `.first_chunk::<BLOCK_LEN>().expect("while 条件保证 input.len() > BLOCK_LEN")` | `while input.len() > BLOCK_LEN` 紧邻条件保证；合理 |
| `wb_data/src/generator.rs:123` | `Q12::from_f64(v).expect("valid Q12")` | 仅内部常量调用；合理（但属 `pub mod generator` 的生产模块） |
| `wb_data/src/generator.rs:157` | `ron::ser::to_string_pretty(v, pretty()).expect("serialize")` | 泛型 `pub fn serialize_ron<T: Serialize>`，**自定义 `Serialize` 返回 Err 时会 panic**；建议返回 `Result`（D-20） |
| `wb_data/src/index.rs:1399` | `Q12::from_f64(0.6).unwrap()` | 常量 0.6 合法；建议 `Q12(2458)` 或 `expect`（D-20） |
| `wb_path/src/queue.rs:707` | `self.slots.get_mut(&entity).expect("picked entity exists")` | `pick_next` 取自 `queued.values()`，`queued` 与 `slots` 在 admit/evict/cancel/完成路径同步维护；合理（缺 `// invariant:` 注释；建议改 `let Some(slot) = ... else { break }` 防御） |
| `wb_path/src/flow.rs:366` | `region.local_index(g).unwrap()` | 上一步 filter 已判 `region.contains(g)`；合理（受 `Rect::contains` 溢出影响，见 D-15） |
| `wb_save/src/fixture.rs:271`、`:538` | `TestSim` 尺寸/编码 expect | 测试夹具不变量；但 `fixture` 模块编入生产库，建议 feature 隔离（D-18） |
| `wb_sim/src/econ/state.rs:77` | `spec_for` 对 `FREQ_TABLE` 的 expect | 内置表常量，`# Panics` 已文档化；合理 |
| `wb_sim/src/ai/rules.rs:2010` | `Self::build(RULES).expect("built-in RULES table must be valid")` | 内置规则表 + `// invariant:` 注释 + `# Panics` 文档 + 单测 `t0_rules_builtin_table_valid`；合理 |
| `wb_sim/src/ai/step.rs:331` | `Err(err) => panic!("AiState::new: {err}…")` | `AiState::new` 的 `# Panics` 已文档化（`n_slots > MAX_SLOTS(65534)` 编程错误），并提供 `JobBoard::try_new`；合理但需在 CLI/适配层保证不把外部 `--persons/--slots` 直接传入（D-16 提示） |
| `wb_world/src/eco.rs:363`、`elem/layer.rs:233` | `unreachable!("ensure_block invariant")` | 紧邻分支刚写入 `Some`；合理 |
| `wb_sim/src/timewheel.rs:167` | `assert!(N > 0, "TimingWheel 桶数 N 必须大于 0")` | const 泛型构造期编程错误，`# Panics` 已文档化；合理 |
| `wb_world/src/grid.rs:305` | `WorldMap::cell` 的 `assert!(x < width && y < height)` | `# Panics` 已文档化且提供 `try_cell`；合理（热路径调用方需自证坐标；当前无越界调用证据） |
| `wb_world/src/chunk.rs:279`、各 crate `const _: () = assert!(size_of/offset_of …)` | 布局断言（wb_world 56 处、wb_render 25 处、wb_core 1 处） | 编译期；合理 |
| `wb_world/src/elem/step.rs:100`、`table.rs:1477`、`chunk.rs`/`eco.rs`/`elem.rs` 的 52 处 `debug_assert!` | 局部下标/分母不变量 | 仅 debug；release 无 panic；合理 |

**B. 可由外部/调用方输入触发或行为不一致（需修，见 §8）**

| 位置 | 触发条件 | 级别 |
|---|---|---|
| `wb_headless/src/scenario_file.rs:848/946/1002/1041`、`wb_headless/src/json.rs:281/332/357` | 恶意/畸形场景文件深嵌套 → **栈溢出（进程 abort，实测 exit=127）** | **P0（D-01）** |
| `wb_data/src/index.rs:1273→1280` | 并发 `clear_pair_cache()` 与 `match_event()` → `&cache.map[&key]` 索引 panic | **P0（D-02）** |
| `wb_world/src/elem/layer.rs:320/343` | `kind >= 24`：debug 构建 `debug_assert!(false)` **panic**，release 静默 `Ok(())` 无操作（debug/release 不一致） | **P1（D-06）** |
| `wb_world/src/gen/noise.rs:57/66` | `pub fn bilinear_i16(grid, l=0, …)` → `l - 1` 下溢 panic（wb_world release 开了 overflow-checks）；`grid.len() < l*l` 时索引越界 panic | P2（D-15） |
| `wb_path/src/types.rs:169` | `Rect { x0, w }` 由 pub 字段/`Rect::new` 任意构造，`x0 + w` 溢出 → debug 与 wb_path release（overflow-checks=true）均 panic | P2（D-15） |
| `wb_save/src/terrain.rs:445` | 18A 载荷 14 字节声明 4096×4096 → `WorldMap::new` 先分配约 258 MiB 再因载荷不足报错（有界 256 MiB，需通过容器哈希） | P2（D-10） |
| `wb_data/src/generator.rs:157` | 任意 `T: Serialize` 失败即 panic（`serialize_ron` 公开） | P2（D-20） |

### 1.3 `#![forbid(unsafe_code)]` 与 lint 配置

- 根 `Cargo.toml`：`[workspace.lints.rust] unsafe_code = "forbid"`、`missing_docs = "warn"`；13/13 成员 crate 的 `Cargo.toml` 均有 `[lints] workspace = true`（双保险）。
- 逐 crate 核对 `#![forbid(unsafe_code)]`：wb_api(`lib.rs:40`)、wb_app(`lib.rs:13`、`main.rs:4`)、wb_core(`lib.rs:63`)、wb_data(`lib.rs:59`)、wb_headless(`lib.rs:52`、`main.rs:3`、`build.rs:6`)、wb_mod(`lib.rs:14`)、wb_narrative(`lib.rs:45`)、wb_net(`lib.rs:12`)、wb_path(`lib.rs:42`)、wb_render(`lib.rs:58`)、wb_save(`lib.rs:66`)、wb_sim(`lib.rs:36`，另 `econ/mod.rs:47`、`life/mod.rs` 文档)、wb_world(`lib.rs:70`，另 `gen/mod.rs:54`、`gen/bench.rs:12`)。**全部 13 个 crate 均覆盖。**
- `unsafe` 词元全仓 grep：除 `forbid(unsafe_code)` 属性/文档/测试注释外 **0 处**；无 `get_unchecked`、无 `unwrap_unchecked`、无 `no_mangle`。
- 其他 lint：仅 `wb_save`、`wb_render` 有 crate 级 `#![warn(missing_docs)]`；其余靠 workspace `missing_docs = "warn"` + clippy `-D warnings` 兜底（clippy 通过 ⇒ 当前无缺失文档告警）。**没有** `clippy.toml`，**没有** `#![deny(clippy::disallowed_methods)]`（DEV_STANDARDS §3.1/§4.2 的推荐项，D-14）。
- `#[allow(...)]`：crates 内 22 处，21 处为 `clippy::too_many_arguments`（1 处 `should_implement_trait`）。其中带 `// reason:` 的仅 8 处（wb_render/tiles.rs:591、wb_sim/freq.rs:317、wb_world/elem/step.rs:298/376/668/700/738、table.rs:1326）；其余约 14 处（wb_core/blake3.rs:70、fixed.rs:253、wb_data/generator.rs:404/1094、validate.rs:440、wb_path/flow.rs:261/285/335、queue.rs:150、region.rs:396、spatial.rs:548/605/624、wb_world/gen/climate.rs:149）缺 `// reason:`（DEV_STANDARDS §3.1 要求），P2（D-14）。无 `#[allow(warnings)]`、无 `#[expect]`。

---

## 2. 索引 / 切片 / 算术

- **切片索引**：热点路径大量使用 `get`/`get_mut`（如 `wb_save` `Reader`、`wb_path` `astar`/`queue`、`wb_world` `chunk`/`eco`/`elem`）。`wb_data::index::match_event` 内 `index.need_subject[i]`、`index.weight[i]`、`index.compiled[i]`（`index.rs:1239-1255`）的 `i` 来自 `ev_buckets`/`rule` 下标的冻结索引，与 `rules` 等长，属不变量；`ev_buckets[slot as usize]`（`:1293`）的 `slot` 来自 `ev_lookup`，安全。
- **`as` 截断**：生产代码 `as usize/u32/i32/u64/u16/u8/i64` 总计约 1,500 处（wb_world 232+129+86+…、wb_data 71+55+…、wb_save 37+53+…、wb_path 110+46+…、wb_sim 48+48+62+…）。抽查结论：
  - 绝大多数是「已知域内小整数」或「已在上游做 `clamp`/范围校验后的转换」（如 wb_save `terrain.rs` `u32::try_from(index)` 失败返回 `BadCount`；`decode_18a` 维度先校验再 `as`；wb_world `gen` 中 `round().clamp(...) as i8/u8/i16`）。
  - **未校验的截断点**：`wb_path/src/types.rs:72 Cell::at(x: u32, y: u32, …)` 直接 `x as u16`/`y as u16`（>65535 静默回绕，P2/D-15）；`wb_path/src/types.rs:188 cell_at` `(self.x0 + lx as u32) as u16`；`wb_path/src/queue.rs:523 order_key` `y*65536 + x` 对 u16 坐标恰好不溢出（65535×65536+65535 = u32::MAX），**安全**；`wb_headless/runner.rs:818` `as_micros() as u64` 实际不会溢出。
- **算术溢出**：`checked_*` 19 处、`saturating_*` 140 处、`wrapping_*` 61 处（按扫描计数；saturating 主要集中在 wb_sim/wb_path/wb_world 热路径，使用习惯良好）。release `overflow-checks` 已对 7 个核心 crate 开启（wb_core/wb_api/wb_data/wb_path/wb_world/wb_sim/wb_save），因此 release 下溢出会 panic 而非静默回绕——这是**有意的 fail-fast**，但意味着上述 `Rect::contains`（`types.rs:169` `self.x0 + self.w`）等未校验算术在 release 也会 panic（D-15）。`wb_world` 的 `gen/*` 全部 f64 运算 + `round() as iN` 已由 `clamp` 约束（抽查 `steps_terrain.rs:304/585`、`climate.rs:128/172`、`steps_climate.rs:114/212`），未发现可溢出的 i32 中间量；`wb_sim/life/mod.rs:720` `delta * ticks as i32`（`ticks` 为 40 tick 子步、`delta` 由 `health_delta_per_tick` 返回的限幅值）与 `needs.rs:387` 同理，风险低。
- **`try_into`/`try_from`**：生产 15 处（wb_save 2、wb_sim 3、wb_headless 6、wb_data 其余在测试），使用偏少但关键解析路径（`Reader::read_varint_usize`、`terrain.rs:579`）均有；建议新解析代码优先 `try_from` 而非 `as`（P2 提示）。
- **`unwrap_or` 兜底**：生产 `unwrap_or` 约 104 处、`unwrap_or_else` 19 处、`unwrap_or_default` 24 处。抽查未发现掩盖 `Result` 错误的（绝大多数作用在 `Option`：缺省样式/缺省字段/`ev_lookup.get()` 等）；`wb_data/src/load.rs` 的 `if let Ok(...)`/`unwrap_or_default()` 是真正的「吞 IO 错误」（D-03，P1），`wb_sim/schedule.rs:254/261` 的 `let _ = observer.phase_begin(...)` 是设计上忽略 checksum 返回值（非错误），`wb_sim/econ/state.rs:398` 的 `let _ = run_due_cycles(...)` 丢弃的是计数而非 `Result`。
- **`unsafe` 零容忍**：通过（见 §1.3）。

---

## 3. 资源上限与 DoS 面

### 3.1 `wb_save`（反序列化对损坏/截断/恶意数据的处理）— **整体强**

已实现且可核查的上限与校验：

| 项 | 常量/位置 | 说明 |
|---|---|---|
| 段原始字节上限 | `container.rs:67` `MAX_SECTION_RAW = 256 MiB` | `SaveReader::open` 逐段检查（`:656`） |
| meta JSON 上限 | `container.rs:69` `MAX_META_BYTES = 4 MiB` | 头部与段 0 双重检查（`:592`、`:971`） |
| 段数上限 | `container.rs:71` `MAX_SECTION_COUNT = 256` | `:603` |
| 容器校验 | `container.rs:568-700` | magic→版本→flags→TOC 范围/连续/无重叠/有序/去重→`file_len`→逐段 BLAKE3→整档 `file_hash`→段 0/1 一致性；`checked_add`/`checked_mul` 防算术溢出 |
| 实体/事件上限 | `entities.rs:20/22` `MAX_ENTITIES = 1_000_000`、`MAX_EVENTS = 4_000_000` | 解码先查 `count ≤ MAX` 且 `count × 记录长 ≤ remaining` 再 `Vec::with_capacity`（`:206-221`、`:284-299`），**分配前有界** |
| 地形维度 | `terrain.rs:95/97` `MAX_TERRAIN_EDGE = 4096`、`MAX_TERRAIN_CHUNKS = 16384` | 在任何分配前校验（`:429-443`） |
| RLE 平面 | `terrain.rs:330-371` | `runs == 0` 拒绝；`runs × 2 ≤ remaining` 下界；`len > CHUNK_CELLS - pos` 只做减法比较防 u64::MAX 溢出；填满 1024 字节才通过 |
| 18B 暖层 | `terrain.rs:558-620` | `count ≤ block_count`；索引 `u32::try_from` + 升序 + 越界拒绝；`has_aux ≤ 1` |
| TLV 子区 | `sections.rs:413-425` | `read_bytes(len)` 边界检查；重复 tag 拒绝 |
| 回放 | `replay.rs:443-620` | magic/version/flags/header_hash/记录长度（≥17、≤remaining）/tick 单调/END 唯一/flag 与记录种类互验；`MAX_REPLAY_TICK_GAP = 1_000_000` 防近似无限循环（`:84`、`:918`） |
| 迁移 | `migrate.rs:211-240` | 旧格式段数必须恰为 20；各段 `read_bytes` 边界检查；BLAKE3 校验 |
| varint | `codec.rs:225-252` | 拒绝 >10 字节、第 10 字节 low>1、非规范尾 0；`usize::try_from` |

**已覆盖的测试**：`save_contract.rs:174`（逐区域损坏检测 + 明确错误码）、`:295`（版本拒绝/次版本前向）、`:342`（段表越界/未知段）、`container.rs:1276`（单 bit 篡改 9 类）、`:1356`（重算哈希后的 RLE 损坏仍被解码器拒绝）、`:1449`（容器层拒绝恶意 18A 维度）、`terrain.rs:927`（巨大 run 长度不 panic）、`:973`（超限维度）、`:1010`（**18A fuzz 风格：逐长度截断 + 400 次确定性变异 + 手工恶意头，断言不 panic**）、`replay.rs:1245/1452`（篡改/截断/tick gap）、`migrate.rs:654/687`（损坏旧档/短头）。

**缺口**：
1. **18A 分配先于载荷下界检查**（`terrain.rs:445`）：14 字节载荷声明 4096×4096 即先 `WorldMap::new` 分配约 258 MiB，再因首平面截断返回 `Truncated`。攻击者需构造通过 BLAKE3 段哈希与整档哈希的存档（可行但成本低），构成**有界（≤256 MiB）内存放大 ~18 万倍**。最小修法：在 `WorldMap::new` 之前检查 `rd.remaining() ≥ chunk_count × TERRAIN_PLANES × 3`（每平面最小 mode+RLE 头/最短 run 下界），不满足直接 `Truncated`（D-10，P2）。
2. **fuzz 风格测试只覆盖 18A**；容器头/TOC/meta/实体/事件/18B/18D/回放/迁移的解码器只有定向篡改用例，缺「逐长度截断 + 确定性字节变异不 panic」的全覆盖（D-11，P2）。
3. `ReplayFile::decode` 无显式总记录数/总字节上限（记录最小 21 字节，内存与输入成正比，可接受；建议加 `MAX_REPLAY_RECORDS` 文档化，P2 提示）。

### 3.2 `wb_data`（内容/RON 解析）

- **RON 递归深度**：`ron 0.12.3` 的 `Options::default()` 自带 `recursion_limit = Some(128)`（见 `E:/rust/cargo/registry/src/.../ron-0.12.3/src/options.rs:62`）；`wb_data/src/load.rs:82-84` 的 `ron_options()` 只加 `IMPLICIT_SOME`、**未调用 `without_recursion_limit()`** → 深嵌套 RON 返回 `Err` 而非栈溢出。**但这是依赖默认值，未显式固定**，建议 `.with_recursion_limit(64)` 显式化并加测试（D-12，P2）。
- **目录读取**：`read_dir`（`load.rs:400-450`）中 `schema.ron`/`registry.ron` 的 `if let Ok(text)`（`:402/:406`）、`read_ron_dir(&dir).unwrap_or_default()`（`:412`）、其他 `.ron` 的 `if let Ok(text)`（`:443`）**静默吞掉权限错误/非 UTF-8/读失败**；`read_ron_dir`（`:367-397`）用 `fs::read_dir` + `p.is_dir()`（`:379`，跟随 symlink）做无 visited 集合、无深度/条目上限的 BFS → 符号链接环可导致**死循环/内存增长**；文件整读入内存，无单文件/总大小上限。→ D-03（P1）、D-08（P1）。
- **分配**：`generator::generate(reg, n_creatures, n_rules, seed)` 的 `Vec::with_capacity(n_concrete/n_rules/…)`（`generator.rs:179/211/283/313`）由调用方入参决定——属基准/测试生成器，非外部输入；建议文档化上限（P2 提示）。
- **pair_cache**：`PAIR_CACHE_LIMIT = 4096`（`index.rs:36`），满后不再插入；`Index::clone`/`stats`/`clear` 均用 `unwrap_or_else(PoisonError::into_inner)` 容忍中毒（好习惯）；`Mutex<PairCache>` 使 `Index: Sync + Send`。**但 `match_event` 的两次独立加锁存在 TOCTOU（见 D-02，P0）**。
- **校验/诊断**：`validate.rs` 4,056 行，统一 `ContentDiagnostic`（含文件/行列/字段路径/建议），`data/invalid/` 有 8 个反例夹具，`pipeline.rs` 17 个测试覆盖循环继承/缺父/重复 ID/未知内容/版本不匹配等；`try_smoke_scenarios` 缺物种返回 `Err` 不 panic（`index_match.rs:578`）。
- **无 panic 面**：生产 unwrap 1（常量）、expect 2（内部常量/序列化）、无 panic/unreachable/todo。

### 3.3 `wb_headless`（CLI / 场景 / JSON）

- **CLI 非法参数实测**（`wb_headless.exe`，debug 构建，来自 `E:/rust/target-patrol-d/debug`）：未知子命令→exit 1；`--ticks -1`/`10000001`→exit 1；`--threads 0`→exit 1；`--size 4096`→exit 1；未知 flag→exit 1；缺值→exit 1；`--out .`→exit 1（`validate_safe_path` 拒绝 `.`/`..`/根/空）；空参数→exit 1。全部为受控错误信息，无 panic。`--out` 的文件名全部固定（`metrics.json` 等），场景名经 `sanitize_name` 仅保留 `[A-Za-z0-9_-]`（`runner.rs:285-300`）用于截图路径，路径逃逸风险已封堵。
- **P0：解析器无递归深度上限**。`scenario_file.rs` 的 `Parser::parse_value`（`:848`）经 `parse_list`（`:946`）、`parse_fields_until`（`:1002`）、`parse_paren_body`（`:1041`）互相递归，**无深度参数/计数**；`json.rs` 的 `JsonParser::parse_value`（`:281`）→ `parse_object`（`:313/:332`）/`parse_array`（`:348/:357`）同理，且 `parse_json` 由 `wb_headless/src/lib.rs:66` 公开导出。**实测**：用 `ScenarioFile(name: ` + `[`×N + `]`×N + `)` 构造 `--scenario-file`：
  - N=500、1000 → exit 1（正常报错，未崩）；
  - **N=2000、3000、5000、20000、200000 → `thread 'main' has overflowed its stack`，exit=127**（Rust 栈溢出为进程 abort，不可捕获）；
  - 纯 JSON 风格 `{"name":[[[…]]]}` N=5000 → exit=127。
  对照：`wb_narrative/src/value.rs:293` 已有 `MAX_DEPTH = 32` 与 `if depth > MAX_DEPTH { Err("nesting too deep") }`（`:326`），说明同仓已有正确范式，wb_headless 属遗漏。
- **文件读取无上限**：`cli.rs:688 read_text` 直接 `fs::read_to_string`，场景/命令/断言文件无大小上限（D-16，P2）。
- **`--threads`/`--batch` 无上界**：`parse_threads`（`cli.rs:178-183`）只拒 0，实测 `--threads 4294967295 --ticks 1` 被接受（exit 0）；当前仅记录到报告（`runner.rs:497-498`、`cli.rs:555-558`），未派生线程，暂不构成 DoS，但接入真实并行后会成为资源参数隐患（D-09，P1）。
- `json.rs` 的 `parse_number` 对浮点做 `is_finite` 检查、对整数拒绝前导零/溢出（`:442-510`）；`report.rs:1501` 对 `WB_GIT_SHA` 做 40 位十六进制校验；`unix_millis_now`（`report.rs:1519`）为 `pub` 但全仓无调用者（死代码，D-18）。

### 3.4 `wb_path` / `wb_world` / `wb_sim` / `wb_narrative` / `wb_render`

- `wb_path::FlowBuilder::new`（`flow.rs:336-350`）：`let n = region.w as usize * region.h as usize; vec![u32::MAX; n]; vec![NO_DIR; n]`，`Rect` 为 pub 字段无校验 → 超大 region 直接巨量分配；`Rect::contains`（`types.rs:169`）`x0 + w` 溢出。→ D-05/D-15。
- `wb_path::PathQueue`：`set_max_pending`/`set_slices_per_tick`/`set_slice_expansions` 均 `.max(1)` 防 0；`set_expansions_per_tick` 的 `div_ceil(self.slice_expansions)` 因 `slice_expansions` 默认 `SLICE_EXPANSIONS`（64）且 setter 下限 1，无除零；`order_key` 无溢出；`admit_new` 队列满时拒低优先级/抢占逻辑有界；`tick` 循环 `while expansions_left > 0 && slices_left > 0`，`Poll::Pending` 至少记 `slice` 消耗（`slice ≥ 1`），必终止。
- `wb_world::WorldMap::new`（`grid.rs:138-152/168`）：只校验「非 0 且为 32 的倍数」+ `chunk_count.checked_mul`，**无边长上限**；`WorldMap::new(65536, 65536)` 将尝试 4M 块 × ~16.5 KB ≈ 66 GB 分配（OOM abort）；`EcoLayer::new`（`eco.rs:225-241`）同样只查非 0 与 `checked_mul`，`vec![None; block_count]` 无上限。当前从不可信输入到该 API 的路径均已被上游限制（`wb_save::decode_18a` 限 4096；`wb_world::gen::GenParams` 限 64..=2048，`gen/mod.rs:156/278`；`wb_headless` 场景 size 只允许 512/1024/2048，`scenario_file.rs:257`），因此属**纵深防御缺口**（D-05，P1）。
- `wb_world::edit`（新合并）：`STAMP_MAX_DIM`/`STAMP_MAX_CELLS` 校验（`apply.rs:790`）、`EDIT_LOG_CAP` 限幅（`log.rs:334` `clamp(1, EDIT_LOG_CAP)`），`log.rs:299-300` 用 `unwrap_or(&zero)` 处理 None（语义为「无 before/after」），无 panic 面。`elem/step.rs` 多处 `let _ = elem.set_cell(...)` 丢弃 `Result`（`:413-416/471/621/802-809` 等，坐标来自已校验邻域，但无 `debug_assert!(res.is_ok())`；D-17，P2）。
- `wb_sim::ai`（新合并）：`AiState::new` 对 `n_slots > 65534` panic（已文档化 `# Panics`，`:239-242`），`JobBoard::try_new` 提供 `Result`；`JobBoard::new`/`from_positions` 有 `assert!`（已文档化）；无外部输入直连路径（wb_headless 仍是 `ToyDriver`，未接 wb_sim）。`wb_sim::story`/`econ`/`life` 的 `saturating_*` 使用充分，无生产 unwrap/expect 除上述 2 处。
- `wb_narrative`：`value::parse_json` 有 `MAX_DEPTH = 32`（正面样板）；`context.rs` 候选 ≤20 / 最近事件 ≤8 / brief ≤5 条 ×60 字符 / last_rejected ≤3；`gateway.rs` 重试 ≤3、预算 `saturating_add`、熔断冷却；无浮点、无 HashMap、无墙钟、无线程、零网络 I/O；生产 panic 面为 0。
- `wb_render`：生产 25 处 `assert!` 全为 `const _: () = assert!(size_of/offset_of …)` 布局断言；f32 仅表现层（相机/动画/光照/UI/顶点），audio 子模块无浮点（仅 `audio/bench.rs` 基准含 f32/f64）；无 unwrap/expect/panic；`let _ = played.push(cue);`（`audio/director.rs:1050`）是丢弃 `Vec::push` 返回值（非错误）。

---

## 4. 确定性 / 回放健壮性

- **HashMap/HashSet**：全仓生产代码 **0 处**（`grep -rn "HashMap\|HashSet" crates --include='*.rs'` 仅命中 10 条注释/文档声明）；使用 `BTreeMap`（wb_data 47、wb_sim 71、wb_narrative 32、wb_path 24、wb_save 16、wb_world 10、wb_render 5、wb_core 3、wb_headless 2）与排序 `Vec`。`wb_data::hash::source_hash_of_files`/`data_hash_of` 对文件、抽象/具体生物、规则、各内容表全部排序后哈希；`wb_path` 队列全序键 `(priority, goal 行主序, dist, issued, req_id)` 写死；`wb_sim` 调度 `canonical_key` 排序；`wb_save` 段表有序、实体/事件严格升序校验。**PASS**。
- **浮点非确定性**：见 §0 与 §1 表。`wb_world/src/gen/*` 的 f64 仅用白名单运算（grep 未发现 `.powf/.powi/.ln/.log/.exp/.sin/.cos/.tan/.atan2/.hypot/.cbrt` 于生产 `gen` 代码；`.sqrt()` 仅 `steps_terrain.rs:160/225`，属白名单），且每步立即量化到 `i16/i8/u8`；`wb_world/src/gen/hash.rs:88 write_f64` 仅用于参数指纹（不用于热层列）。`wb_core::math`（`sin_cos_lut` 256 项 f32 表、`fast_exp2`、`fast_ln`）为「同构建×同平台逐位一致」L1 实现，文档明确；当前仅 `isqrt_u64`（纯整数）被 `wb_sim/src/ai/life.rs:37` 使用，f32 超越近似**未进入** sim 裁决路径。`wb_sim` 生产 0 处 f32/f64（仅 `econ/bench.rs`、`ai/life.rs` 测试段出现）。**结论：符合 DEV_STANDARDS §4.4；跨平台 L2 仅影响世界生成（已登记 `gen_version`），属已接受设计。**
- **时间/随机/环境依赖**：
  - `wb_core/wb_world/wb_sim/wb_data/wb_save` 生产代码无 `std::time`（`Instant`/`SystemTime` 仅在 benches/examples/测试）。
  - `wb_path/src/queue.rs:25` `use std::time::Instant`，`tick()` 在 `:682` **无条件** `Instant::now()`，`:818` 写入 `TickStats.elapsed_us` 并据此置 `over_soft_budget`；`with_wall_guard()`/`set_respect_wall_budget(true)` 时用墙钟截断分片（`:686-700`），会改变完成量。默认 `respect_wall_budget = false`（文档标注 CI/基准专用），但 `TickStats` 派生 `PartialEq`/`Eq` 且含 `elapsed_us`/`over_soft_budget`/`hard_cap_hit`——任何对 `TickStats` 整体做等值比较的测试/断言都会随机失败，且与 DEV_STANDARDS §4.1「墙钟不得进入 wb_path 规则路径」存在偏差（D-04，P1）。
  - `wb_headless`：`runner.rs:370/377` `Instant`（elapsed_ms/ticks_per_sec 写入 metrics/summary，不入 hash/trace；确定性测试比对 hash 与 trace 而非 metrics，可接受但应在文档明确「metrics.json 含墙钟字段」）；`report.rs:4/1520` `SystemTime`（仅 `unix_millis_now`，未使用）；`std::env`（`main.rs:6`、`report.rs:41-42/1501`）；`std::thread::available_parallelism`（`report.rs:38`）。`runner.rs` 的 `threads` 仅记录，未派生线程。
  - 无 `rand` crate 依赖，无 `DefaultHasher`、无地址哈希、无 `thread_rng`。
- **并发/线程**：生产代码无 `std::thread::spawn`（`wb_data/tests/index_match.rs:570-571` 是测试）；无 `Atomic*`；`wb_path/src/flow.rs:514/636/651` 用 `Arc<FlowField>` 做只读共享缓存（无锁）；`wb_api/src/view.rs:82` `Arc<dyn WorldView>` 为契约签名；`wb_data/src/index.rs:478` `Mutex<PairCache>` 是唯一生产锁——其 TOCTOU 见 D-02（P0）。`wb_save`/`wb_headless` 单线程。
- **回放健壮性**：`wb_save::replay` 的 `ReplayFile::decode` 校验 header_hash、记录长度、tick 单调、END 唯一、flag 与记录种类互验、外部输入记录体长度受 `read_bytes` 限制；`verify` 对篡改命令/状态哈希/截断报告 `FirstDivergence`（`replay.rs:1188/1245/1310/1452`）。`wb_narrative::recording` 的录制键与回放逐字节一致由单测覆盖。`wb_sim::ai`/`wb_world::edit` 的确定性由各自测试覆盖（`edit/tests.rs` 3,908 行）。**结论：回放层健壮；风险集中在 D-02 与 D-04。**

---

## 5. 错误处理与 API 健壮性

- **错误类型统一性**：各库 crate 采用「自定义枚举 + `Display` + `std::error::Error`」：`wb_core::CoreError`（`error.rs:14`）、`wb_world::WorldError`（`error.rs:11`）/`GenError`（`gen/mod.rs:116`）、`wb_save::LoadError`/`BuildError`（`error.rs:71/269`）、`ReplayError`（`replay.rs:736`）、`wb_sim::FreqTableError`/`WheelError`/`LifeAuditError`/`BoardError`、`wb_render::AnimError`、`wb_narrative::GatewayError`/`ProviderError`/`ParseError`。**没有** `thiserror`/`anyhow` 依赖——符合「零第三方依赖阶段」与依赖授予表，但偏离 DEV_STANDARDS §6 的文字（「一律使用 thiserror」），需主进程在工具链合规报告中登记为阶段性豁免或授予 dev/正常依赖（P2 提示，不单独编号）。
- **`Result<_, String>` 使用**：生产代码 77 处 `Result<_, String>`（`wb_headless` 的 CLI/场景/JSON/runner 工具层为主；`wb_data` 的 `apply_patch`/`patch_*`/`try_smoke_scenarios` 局部辅助；`wb_narrative` 18 处）。工具层用 `String` 可接受；`wb_data::load::apply_patch`（`load.rs:962`）与 `try_smoke_scenarios`（`index.rs:1378`）属库 API，建议后续收敛为诊断类型/枚举（P2 提示）。
- **静默丢错（DEV_STANDARDS §6 禁止 `if let Ok(_)` 丢弃错误）**：
  - `wb_data/src/load.rs:402/406/412/443`：读 `schema.ron`/`registry.ron`/子目录/其它 `.ron` 失败静默忽略 → 内容静默缺失且 `content_hash` 变化无任何诊断。**P1（D-03）**。
  - `wb_world/src/elem/layer.rs:320/343`：`kind >= ELEM_KIND_COUNT` 时 debug `debug_assert!(false)` panic、release `Ok(())` 静默丢弃 → debug/release 语义不一致。**P1（D-06）**。
  - `wb_world/src/elem/step.rs` 多处 `let _ = elem.set_cell/set_temp_cx10/mark_moved(...)`（`:274/280/320/323/413-416/437/471/475/621/802-809`）；`wb_save/src/fixture.rs:233/236/240/378/410/414/444/450`；`wb_app/src/main.rs:216/218`（`create_dir_all`/`remove_file` 忽略失败）。均为 P2（D-17）。
  - 合理的 `let _ =`：`wb_headless` 对 `String` 的 `write!/writeln!`（不可失败，20 处）、`wb_sim/schedule.rs:254/261`（忽略 `Option<u64>` checksum）、`wb_sim/econ/state.rs:398`（忽略计数）、`wb_path/queue.rs:637 let _ = tick;`（保留参数）、`wb_data/index.rs:677 let _ = entry;`、`wb_save/container.rs:1027 let _ = &migrated_bytes;`（借用保活）、`wb_save/world_hash.rs:500 let _ = meta;`（显式未用参数，已注释）。
- **公共 API 的 panic 文档**：全仓 `# Panics` 33 处；抽查所有公开 panic 点（`WorldMap::cell`、`WorldMap::new`（无 panic，仅 Err）、`AiState::new`、`JobBoard::new/from_positions`、`TimingWheel::new`、`spec_for`、`JobBoard::from_builtin`）均有 `# Panics` 或 `# Errors`。`wb_data`/`wb_save`/`wb_headless` 的公开函数普遍有 `# Errors`。`wb_path/queue.rs:707` 与 `flow.rs:366` 的 expect/unwrap 是私有不变量，建议补 `// invariant:` 注释（DEV_STANDARDS §6 要求）。
- **`pub` 面统计（生产代码）**：

| crate | pub fn | pub struct | pub enum | pub trait | pub const | pub 字段 |
|---|---:|---:|---:|---:|---:|---:|
| wb_api | 17 | 38 | 16 | 7 | 38 | 112 |
| wb_app | 13 | 4 | 0 | 0 | 10 | 20 |
| wb_core | 158 | 22 | 3 | 1 | 124 | 13 |
| wb_data | 178 | 67 | 34 | 0 | 88 | 433 |
| wb_headless | 76 | 26 | 4 | 1 | 9 | 279 |
| wb_narrative | 201 | 32 | 17 | 1 | 118 | 102 |
| wb_path | 185 | 25 | 15 | 1 | 67 | 91 |
| wb_render | 339 | 63 | 40 | 1 | 539 | 282 |
| wb_save | 164 | 28 | 9 | 1 | 141 | 143 |
| wb_sim | 707 | 132 | 63 | 3 | 611 | 717 |
| wb_world | 530 | 65 | 30 | 4 | 349 | 424 |
| 合计 | 2,568 | 502 | 231 | 20 | 2,094 | 2,616 |

  wb_sim（707 pub fn / 717 pub 字段）、wb_world（530/424）、wb_render（339/282）的公开面最大，主要是 SoA 数据列与规则/音频常量表（`pub const` 2,094 个，其中 wb_render 539、wb_sim 611、wb_world 349）——数据表公开属设计选择，但建议对内部辅助函数/中间结构做一次 `pub(crate)` 收敛审计（尤其 wb_data `schema` 433 个 pub 字段、wb_render audio 表、wb_sim ai 模块）；`wb_mod`/`wb_net` 仍是 18–20 行占位（无公开面）。另：`wb_save::fixture`（`TestSim`）与 `wb_data::generator` 为测试/基准设施却 `pub mod` 编入生产库（D-18，P2）。

---

## 6. 边界与模糊测试

**已有的边界/属性/模糊式测试（正面）**：
- `wb_save`：`t0_18a_fuzz_style_mutations_and_truncations_never_panic`（`terrain.rs:1010`，截断 0..len + 400 次变异 + 恶意头）、`t0_rle_plane_rejects_huge_run_length_without_panic`（`:927`）、`t0_decode_18a_rejects_oversized_dimensions`（`:973`）、`t0_corruption_every_region_detected_with_explicit_code`（`save_contract.rs:174`）、`t0_tamper_one_bit_detected_with_specific_error`（`container.rs:1276`）、`t0_tamper_rle_with_recomputed_hashes_detected_by_decoder`（`:1356`）、`t0_malicious_18a_dimensions_rejected_via_container`（`:1449`）、`t0_builder_rejects_bad_inputs`（`:1568`）、`t0_varint_rejects_overlong_overflow_and_truncation`（`codec.rs:320`）、`t0_entities_encode_decode_20k_and_reject_unsorted`（`entities.rs:365`）、`t0_events_roundtrip_and_future_tick_rejected`（`:405`）、`t0_migrate_rejects_corrupt_legacy_checksum_and_bad_sections`（`migrate.rs:654`）、`t0_short_legacy_header_is_truncated`（`:687`）、回放 7 个测试。
- `wb_world/tests/property.rs`（843 行，5 个手写确定性 PRNG 属性测试：地形写校验 oracle、随机编辑序列不变量、活跃集=暴力膨胀、河级 oracle、生态层 oracle）；`wb_world/tests/terrain_contract.rs` 10 个；`wb_core/tests/*_properties.rs` 4 文件（Q12 对拍、哈希流式、数学 LUT 误差、slotmap 对 BTreeMap 属性）；`wb_data` 4 个集成测试文件共 45 个测试 + 8 个 `data/invalid/` 夹具；`wb_headless/tests/cli.rs` 30 个 CLI 测试（含 `--ticks 0`、checkpoint 越界、非法参数、缺失/坏输入、确定性两跑、10k ticks、`--threads` 不变 hash）。
- **无** `proptest`/`quickcheck`/`cargo-fuzz`/`arbitrary` 依赖（`Cargo.toml` 无 dev-dependencies）；属性测试是自写固定种子循环，非覆盖引导 fuzz（依赖授予表限制，建议主进程评估授予 proptest/cargo-fuzz 作为 dev 依赖）。

**缺口与建议补充的最小用例清单**：
1. **D-01 回归**：`wb_headless`：`parse_scenario_text`/`parse_value_text`/`parse_json` 对 1000/2000/10000 层嵌套返回 `Err`（不得栈溢出）；`parse_commands_text`/`parse_assertions_text` 同样。
2. **D-02 回归**：`wb_data`：多线程 `match_event` + 交替 `clear_pair_cache()` 压力（10 线程 × 10k 次）不得 panic，且返回规则集合与单线程一致。
3. **D-03/D-08 回归**：`wb_data::load_dir`：不可读目录（权限）、非 UTF-8 文件、缺失子目录（应静默视为空但可区分 NotFound）、符号链接环（Windows junction 可跳过，至少加深度/条目上限测试）。
4. **D-05/D-15 回归**：`wb_world::WorldMap::new(65536, 65536)`/`EcoLayer::new` 返回 `Err` 而非尝试分配；`wb_path::Rect::contains` 在 `x0 = u32::MAX, w = 1` 不 panic；`FlowBuilder::new` 超限 region 返回 `Err`/受限；`bilinear_i16(&[], 0, …)` 不 panic。
5. **D-06 回归**：`ElemLayer::set_cell(x, y, 24, …)` 在 debug 与 release 行为一致（均返回 `Err`）。
6. **D-11 全容器 fuzz 式回归**：对合法存档逐字节变异（如 1000 次）+ 逐长度截断，`SaveReader::open` / `load` / `ReplayFile::decode` / `migrate` 一律返回 `Result`，绝不 panic；对 18B/18D/实体/事件解码器同样做截断+变异。
7. **D-12**：`wb_data` 深嵌套 RON（如 200 层）返回诊断（`E-PARSE-*`）而非崩溃。
8. **D-09**：`--threads 4294967295`、`--batch 4294967295` 被拒绝（exit 1）。
9. **D-16**：超大场景文件（如 >16 MiB）被拒绝并给出明确错误。
10. **wb_path queue**：`TickStats` 遥测字段不影响任何确定性比较（新增测试断言 `PartialEq` 忽略 `elapsed_us`/`over_soft_budget`/`hard_cap_hit`，或拆类型）。

---

## 7. 门禁与工具

| 门禁 | 命令（在 `E:/新worldbox项目调查/game`，`CARGO_TARGET_DIR='E:\rust\target-patrol-d'`） | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check` | **PASS** exit 0（`d422a0c`） |
| Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS** exit 0（`d422a0c`） |
| 测试 | `cargo test --workspace --locked --no-fail-fast` | **PASS** exit 0：44 suites，**1,155 passed / 0 failed / 5 ignored**（`d422a0c`） |
| 测试（前次快照） | 同上 | `5bc164b`：988 passed / 0 failed / 3 ignored；`7ccccd7`：759 / 0 / 2；`ec15ce0`：曾 1 个 doctest 失败（`wb_render --doc` 报 `encountered diff marker`，合并中间态；下一提交恢复，`cargo test -p wb_render --doc` 单跑通过） |
| 依赖方向/白名单/unsafe 文本扫描 | `.github/workflows/ci.yml` 的 `deps` job（`cargo tree --locked --offline` 对照 `normal_third_party`/`dev_third_party`、保留名 `wb_script`、直接依赖白名单） | 配置存在；本地 `cargo tree --locked --offline --workspace -e normal --prefix none` 第三方为 15 个：`arrayvec bitflags blake3 cfg-if constant_time_eq cpufeatures proc-macro2 quote ron serde serde_core serde_derive syn typeid unicode-ident`（直依赖仅 `wb_data` 的 `serde =1.0.230`、`ron =0.12.3`、`blake3 =1.8.9`）；**未发现未授予包** |
| 依赖数量 | `Cargo.lock` | 412 个 `[[package]]`（其中 50 个 `bevy*`）：`bevy = "=0.20.1"` 为 `[workspace.dependencies]` + `wb_app` optional feature `bevy_view`（默认关）；开启该 feature 的依赖闭包 264 包（`cargo tree -p wb_app --features bevy_view`），默认门禁不编译 |
| 许可证 | 根 `Cargo.toml` `license = "MIT OR Apache-2.0"`（占位 TBD）；**仓库根无 `LICENSE*` 文件** | 依赖许可证：serde/ron/syn/quote/proc-macro2/serde_derive/unicode-ident/bitflags/cfg-if/libc 等为 MIT OR Apache-2.0；blake3 为 CC0-1.0 OR Apache-2.0；constant_time_eq CC0-1.0；arrayvec MIT OR Apache-2.0；typeid MIT OR Apache-2.0（来自 crates.io 元数据，离线未能逐个拉取 LICENSE 文本）；`cargo-audit`/`cargo-deny` **未安装**，未能离线跑漏洞库（建议主进程评估安装并加入 CI 夜间 job） |
| release `overflow-checks` | 根 `Cargo.toml` `[profile.release.package.*]` | 已开：wb_core、wb_api、wb_data、wb_path、wb_world、wb_sim、wb_save；**未开：wb_narrative（P1/D-07）、wb_render/wb_app/wb_headless（按注释为视图/工具层，可接受）、wb_mod/wb_net（占位）**；release `panic = "unwind"` |
| `#[ignore]` 长期不跑 | `grep "#\[ignore"` | 5 个：`blake3::tests::bench_blake3_throughput`、`wb_sim::econ::bench::econ_bench_suite`、`wb_render::audio::bench::audio_bench`、`wb_sim::story::bench::story_bench`、`wb_world::edit::bench::bench_edit_suite`——全部为手动基准，ignore 理由中带运行命令（`cargo test --release -p … -- --ignored --nocapture`），**无长期不跑的功能测试**。另有测试名 `t0_replay_keyframe_seek_and_speed_pause_ignored` 含 "ignored" 但实际在跑并通过 |
| TODO/FIXME/HACK/XXX | `grep -rnE "\b(TODO\|FIXME\|HACK\|XXX)\b" crates --include='*.rs'` | 44 处，全部在注释：约 38 处 `TODO(v0.3)` 为 wb_api 合同占位文档（`wb_api/src/*.rs`），`wb_sim/src/freq.rs:677/1093/1461` 为最小 RON 解析器待切 wb_data 的 TODO；**无 FIXME/HACK/XXX，无 `todo!()`/`unimplemented!()`** |
| CI 配置 | `.github/workflows/ci.yml` | jobs：fmt、clippy、test、nextest-optional（非阻断）、deps；**缺口：CI 不编译 `wb_app --features bevy_view`**（bevy 代码路径未进门禁，D-19，P2）；无 `cargo audit`/`cargo deny` |

**过程观察**：巡检期间主干多次并行合并，`git status` 曾出现 `UU Cargo.lock`/`UU docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 的合并冲突中间态，以及 `ec15ce0` 时 doctest 因合并中间态失败、下一合并即恢复。建议：门禁只在合并完成后的提交上跑并记录 SHA（主进程合并脚本可在 `git commit` 后立刻跑 fmt/clippy/test 并写 `patrol` 日志）。

---

## 8. 稳定性风险清单与整改

> 编号按 `ARCH_HEALTH_PATROL.md` 建议格式 `ARCH-20261217-Dnn`（D 线）。严重级：**P0** 必须立即修（可触发 panic/UB/确定性破坏/数据损坏）；**P1** 近期修（资源上限、静默错、关键边界缺测试、并发/确定性隐患）；**P2** 改进。

### P0（2 项）

| 编号 | 证据（文件:行 / 命令输出） | 影响 | 最小修法 | 建议子任务切分 |
|---|---|---|---|---|
| **ARCH-20261217-D01** | `crates/wb_headless/src/scenario_file.rs:848` `fn parse_value(&mut self)` 经 `:946`/`:1002`/`:1041` 递归无深度上限；`crates/wb_headless/src/json.rs:281` `parse_value` → `:332`/`:357` 同样无上限；`wb_headless/src/lib.rs:66` 导出 `parse_json`。实测 `wb_headless.exe scenario x --scenario-file deep_2000.ron --out … --ticks 1`（`ScenarioFile(name: `+`[`×2000+`]`×2000+`)`）→ `thread 'main' has overflowed its stack`，exit=127；N=500/1000 时 exit=1 | 畸形/恶意场景文件（约 4 KB）即可让 `wb_headless` 进程 abort（不可捕获），任何读取外部场景/JSON 的调用方（未来 wb_app/编辑器导入）同样受影响；违背「解析失败必须返回诊断而非崩溃」 | 给 `Parser` 增加 `depth: usize` 字段与 `MAX_DEPTH = 64`（或 128），`parse_value` 入口 `if depth > MAX_DEPTH { return Err(self.err_here("nesting too deep")) }`，递归点传 `depth + 1`；`json.rs` 的 `JsonParser` 同样加 `depth` 并在 `parse_value` 检查；补单测（1000/2000/10000 层返回 Err、正常场景/JSON 不受影响）。参考 `wb_narrative/src/value.rs:293/326` 的既有实现 | **1 个编码子任务**：`fix(wb_headless): bound recursion depth in scenario_file & json parsers + tests` |
| **ARCH-20261217-D02** | `crates/wb_data/src/index.rs:1268-1280`：第一次加锁 `cache.map.contains_key(&key)`（`:1273`）后释放，第二次加锁后 `let list = &cache.map[&key];`（`:1280`）直接 `BTreeMap` 索引；`pub fn clear_pair_cache(&self)`（`:733-739`）可被任意线程并发调用；`Index: Sync + Send` 由注释（`:434`）与测试 `t0_index_is_sync_and_parallel_read_safe`（`tests/index_match.rs:561-575`）宣称；`PairCache.map` 为 `BTreeMap`（`:396`），索引缺失键即 panic | 并发规划（并行 Perception/Planning 是架构既定方向）+ 缓存清理/诊断调用时，`match_event` 可 panic；同时每次命中要三次加锁（性能与正确性双问题） | 单次加锁完成查找与命中计数：`let mut cache = lock; if let Some(list) = cache.map.get(&key) { cache.hits += 1; … } else { cache.misses += 1; …插入… }`；命中路径可先 `clone()` 小列表（`Vec<u32>` 很短）或在锁内直接 `try_rule`（`try_rule` 不访问 cache，无重入死锁）；不索引、不 `unwrap`。补并发压力测试（多线程 `match_event` + 并发 `clear_pair_cache`，断言不 panic 且结果与单线程一致） | **1 个编码子任务**：`fix(wb_data): pair_cache single-lock lookup + concurrent race test` |

### P1（7 项）

| 编号 | 证据 | 影响 | 最小修法 | 建议子任务切分 |
|---|---|---|---|---|
| **ARCH-20261217-D03** | `wb_data/src/load.rs:402/406/412/443`：`if let Ok(text) = fs::read_to_string(...)`、`read_ron_dir(&dir).unwrap_or_default()` 静默吞掉权限错误/非 UTF-8/读失败 | 内容文件不可读或非 UTF-8 时静默加载为空集，`data_hash`/`content_hash` 静默变化、无诊断，难以排查且违背「不静默丢错」 | 区分 `ErrorKind::NotFound`（可视为缺省并记 warning）与其它 IO 错误；`read_ron_dir` 返回 `io::Result`，错误转为 `ContentDiagnostic`（`E-PARSE-*`/新增 `E-IO`）并入 `Loaded.diags`；`read_dir` 签名保持 `io::Result` 但不再吞掉非 NotFound 错误；补测试（不可读/非 UTF-8 夹具） | **1 个编码子任务**：`fix(wb_data): surface IO/UTF-8 errors in read_dir/read_ron_dir + diagnostics` |
| **ARCH-20261217-D04** | `wb_path/src/queue.rs:25/682/818-820`：`tick()` 无条件 `Instant::now()` 并写 `TickStats.elapsed_us`/`over_soft_budget`；`:399 with_wall_guard()` 可用墙钟截断完成量；`TickStats`（`:300-332`）派生 `PartialEq/Eq` 且含墙钟字段；`crates/wb_path/src/queue.rs:678` 文档称仅遥测 | 违反 DEV_STANDARDS §4.1（墙钟不得进入 wb_path 规则路径）；对 `TickStats` 的等值断言/比较会随机失败；若有人在生产启用 wall guard 会破坏 L1 确定性 | 仅当 `self.respect_wall_budget` 为真或 `cfg(feature = "bench")` 时调用 `Instant::now()`；把 `elapsed_us`/`over_soft_budget`/`hard_cap_hit` 拆到 `Telemetry` 子结构或为 `TickStats` 手写 `PartialEq` 忽略遥测字段；`with_wall_guard` 标注 `#[doc(hidden)]`/仅测试与基准；补测试断言默认模式下 `TickStats` 等值比较稳定、`Instant` 不参与决策 | **1 个编码子任务**：`fix(wb_path): isolate wall-clock telemetry from deterministic TickStats` |
| **ARCH-20261217-D05** | `wb_world/src/grid.rs:138-152/168` `WorldMap::new` 仅校验非 0/32 倍数/`checked_mul`，无边长上限；`wb_world/src/eco.rs:225-241` `EcoLayer::new` 同理；`wb_path/src/flow.rs:336-350` `FlowBuilder::new` 以 `region.w*region.h` 直接分配 `vec![u32::MAX; n]` 且 `Rect` 无校验（`types.rs:161`） | 公共库 API 被传入大尺寸（如未来 Mod/CLI/工具）时 OOM abort；当前上游（wb_save 4096、gen 2048、CLI 512/1024/2048）已挡，属纵深防御缺口 | `wb_world` 定义 `MAX_WORLD_EDGE: u32 = 4096`（与 wb_save `MAX_TERRAIN_EDGE` 对齐，或 8192 并同步 wb_save），`chunk_counts`/`EcoLayer::new` 超限返回 `WorldError::InvalidDimensions`；`wb_path` 定义 `MAX_FLOW_REGION_CELLS`（如 65,536），`FlowBuilder::new`/`build` 返回 `Result` 或 `Rect::checked`；补边界测试（0/32/4096/4097/65536） | **1 个编码子任务**（wb_world+wb_path 可拆 2 个）：`fix(wb_world,wb_path): cap world edge / flow region size` |
| **ARCH-20261217-D06** | `wb_world/src/elem/layer.rs:320/343`：`if kind != 0 && u32::from(kind) >= u32::from(ELEM_KIND_COUNT) { debug_assert!(false, "invalid elem kind {kind}"); return Ok(()); }` | 非法元素 kind：debug 构建 panic（若 kind 来自存档/命令/Mod 即外部输入触发），release 构建静默忽略返回 `Ok(())`；debug/release 行为分叉且错误被掩盖 | 返回 `Err(WorldError::InvalidElemKind(kind))`（`WorldError` 增变体）或在文档明确「越界 kind 归一化为 0」并在 release/debug 一致地做同一归一化、去掉 `debug_assert!(false)`；补 debug 与 release 语义一致的测试 | **1 个编码子任务**：`fix(wb_world): consistent invalid elem kind handling (Err, no debug panic)` |
| **ARCH-20261217-D07** | 根 `Cargo.toml` `[profile.release.package.*] overflow-checks = true` 列出 wb_core/wb_api/wb_data/wb_path/wb_world/wb_sim/wb_save，**未列 wb_narrative**（`crates/wb_narrative` 为 I3 合并的逻辑 crate，含 adjudicator 钳制、`SCHEMA_VERSION + 1`、`as u32/i64` 转换） | 新核心逻辑 crate 在 release 下整数溢出静默回绕，与其余核心 crate 的 fail-fast 口径不一致 | 在根 `Cargo.toml` 增 `[profile.release.package.wb_narrative] overflow-checks = true`（并核对 `wb_mod`/`wb_net` 落地时同步加入；wb_render/wb_app/wb_headless 按注释保持关闭）；在 `TOOLCHAIN_COMPLIANCE_REPORT.md` 登记 | **1 个编码子任务（配置一行+文档）**：`chore(profile): enable overflow-checks for wb_narrative` |
| **ARCH-20261217-D08** | `wb_data/src/load.rs:367-397` `read_ron_dir`：无 visited 集合、无深度/条目上限，`p.is_dir()`（`:379`）跟随符号链接做 BFS（`dirs: Vec<PathBuf>` 只增不减）；`:393` `fs::read_to_string` 整读无大小上限 | 内容目录含符号链接环（或 junction）时无限循环/内存增长；超大文件/海量文件可耗尽内存 | 设 `MAX_DIR_DEPTH = 8`、`MAX_FILES = 4096`、单文件 `MAX_FILE_BYTES = 8 MiB`；用 `symlink_metadata` 不跟随符号链接（或 `canonicalize` 去重 visited 集合）；超限返回诊断而非静默截断；补测试（嵌套目录、循环链接可跳过平台限制） | **1 个编码子任务**：`fix(wb_data): bound read_ron_dir depth/count/size and avoid symlink loops` |
| **ARCH-20261217-D09** | `wb_headless/src/cli.rs:178-183` `parse_threads` 仅拒 0；实测 `--threads 4294967295 --ticks 1` 被接受（exit 0，写入报告）；`--batch`（`:320-327`）同理无上界 | 当前仅记录不派生线程/批处理；一旦接入真实并行/批发布即成资源参数隐患；违背「有界参数」 | `parse_threads` 限制 `1..=256`（或 `available_parallelism()*4`），`--batch` 限制 `1..=1024`；超限报 usage 错误（exit 1）；补 CLI 测试 | **1 个编码子任务**：`fix(wb_headless): bound --threads/--batch CLI values + tests` |

### P2（11 项）

| 编号 | 证据 | 影响/说明 | 最小修法 |
|---|---|---|---|
| **ARCH-20261217-D10** | `wb_save/src/terrain.rs:445` `WorldMap::new(width,height)` 先于载荷长度检查；14 字节 18A 载荷声明 4096×4096 → 约 258 MiB 分配后才 `Truncated`（有界于 `MAX_SECTION_RAW` 256 MiB，需通过容器哈希） | 有界内存放大（~18 万倍） | 分配前检查 `rd.remaining() ≥ chunk_count * TERRAIN_PLANES * 3`（每平面最短 mode+RLE 字节下界），否则直接 `Truncated`；补单测（小载荷声明大尺寸→无大分配） |
| **ARCH-20261217-D11** | 仅 `terrain.rs:1010` 有 18A fuzz 式变异/截断测试；容器头/TOC/meta/实体/事件/18B/18D/回放/迁移解码器只有定向篡改用例 | 解码器 panic 回归面覆盖不全 | 增 `t0_container_fuzz_style_mutations_never_panic`（对合法存档做 ~500 次确定性字节变异 + 逐长度截断，调用 `SaveReader::open`/`load`/`ReplayFile::decode`/`migrate`，断言全为 `Result` 不 panic），对 `decode_18b`/`decode_entities`/`decode_events` 同样补截断测试 |
| **ARCH-20261217-D12** | `wb_data/src/load.rs:82-84` `ron_options()` 未显式设置 `recursion_limit`，依赖 ron 0.12 默认 128（已核对 registry `options.rs:62`） | 依赖升级可能改变默认值 | 显式 `.with_recursion_limit(64)` 并补深嵌套 RON（200 层）返回 `E-PARSE-*` 的测试 |
| **ARCH-20261217-D13** | `wb_save/src/blake3.rs`（469 行）与 `wb_core/src/blake3.rs`（1,365 行，7ccccd7 已合入）为两套 BLAKE3 实现；`wb_save` 用 `crate::blake3`（`container.rs:37`、`world_hash.rs:50`），`wb_narrative` 经 `wb_save::blake3` 使用 | 重复实现/维护漂移（M-14 已登记，非新问题） | `wb_save::blake3` 改为委托 `wb_core::blake3` 薄封装（输出不变，金值测试守护）；跟踪关闭 M-14 |
| **ARCH-20261217-D14** | 22 处 `#[allow(...)]` 中约 14 处缺 `// reason:`（`wb_core/blake3.rs:70`、`fixed.rs:253`、`wb_data/generator.rs:404/1094`、`validate.rs:440`、`wb_path/flow.rs:261/285/335`、`queue.rs:150`、`region.rs:396`、`spatial.rs:548/605/624`、`wb_world/gen/climate.rs:149`）；无 `clippy.toml`/`clippy::disallowed_methods`；仅 2 个 crate 有 crate 级 `missing_docs` | 规范符合度（DEV_STANDARDS §3.1/§4.2 推荐项） | 逐条补 `// reason:`；新增 `clippy.toml` 配 `disallowed-methods`（HashMap::iter/keys/values/iter_mut/into_iter）并在核心 crate 启用；逐步把 `missing_docs` 收紧为 `deny` |
| **ARCH-20261217-D15** | `wb_path/src/types.rs:169` `x0 + w` 溢出（debug 与 wb_path release 均 panic）；`types.rs:72 Cell::at` 静默 `as u16` 截断；`wb_world/src/gen/noise.rs:57` `(l-1)` 在 `l==0` 下溢、`:66` `grid[(yy*l+xx)]` 可越界（均 `pub fn` 无校验） | 公共 API 边界健壮性 | `Rect::contains` 改 `x.saturating_sub(x0) < w` 或 `checked_add`；`Cell::at` 用 `u16::try_from` 或 `debug_assert` + 文档；`bilinear_i16` 加 `debug_assert!(l > 0 && grid.len() >= (l*l) as usize)` 或返回 `Option`；补边界测试 |
| **ARCH-20261217-D16** | `wb_headless/src/cli.rs:688-691 read_text` 整读文件无上限；`wb_sim/src/ai/step.rs:331 AiState::new` 对 `n_slots > 65534` panic（已文档化）；wb_headless 仍用 `ToyDriver` 未接 wb_sim | 外部文件/未来 CLI→sim 参数需有界 | `read_text` 加 `MAX_SCENARIO_BYTES`（如 16 MiB，`metadata().len()` 预检）；未来 wb_headless 接入 wb_sim 适配器时对 `--persons/--species/--rules` 做范围校验并改用 `try_*` API |
| **ARCH-20261217-D17** | `wb_world/src/elem/step.rs` 多处 `let _ = elem.set_cell/set_temp_cx10/mark_moved(...)`；`wb_save/src/fixture.rs:233/236/240/378/410/414/444/450`；`wb_app/src/main.rs:216/218`（`create_dir_all`/`remove_file` 忽略失败） | 静默丢错风格；wb_app 截图目录创建失败时无提示 | 对不变量成立的调用加 `debug_assert!(res.is_ok())` 或显式 `if let Err(WorldError::OutOfBounds {..}) = res {}` 注释；wb_app 对 `create_dir_all` 失败 `eprintln!` 并退出非 0 |
| **ARCH-20261217-D18** | `wb_headless/src/report.rs:1519 unix_millis_now` 无调用者（pub 死代码）；`wb_save/src/fixture.rs`（`TestSim`，含 2 处 expect）编入生产库；`wb_data/src/generator.rs`（测试/基准生成器）同样 `pub mod` 暴露且 `serialize_ron` 有 expect | 生产库携带测试设施与死代码 | `fixture`/`generator` 用 `#[cfg(any(test, feature = "testkit"))]` 或迁至 `wb_testkit`；删除或标注 `unix_millis_now`；`serialize_ron` 返回 `Result<String, ron::Error>` |
| **ARCH-20261217-D19** | `.github/workflows/ci.yml` 的 test/clippy job 未启用 `wb_app --features bevy_view`；`wb_app/src/main.rs` 的 `bevy_main` 模块与 `tests/screenshot_regression.rs` 依赖该 feature | bevy 集成代码未被默认门禁编译/测试 | CI 增 `cargo check -p wb_app --features bevy_view`（以及可选的 smoke 截图 job），至少保证 feature 编译不回归 |
| **ARCH-20261217-D20** | `wb_data/src/generator.rs:157` `serialize_ron<T: Serialize>` 的 `expect("serialize")`；`wb_data/src/index.rs:1399` `Q12::from_f64(0.6).unwrap()`；`wb_path/src/queue.rs:707`/`flow.rs:366` 缺 `// invariant:` 注释；`wb_headless` `--scenario` 文件读取路径未做 `..` 限制（仅输出目录校验） | 小项风格/健壮性 | `serialize_ron` 改 `Result`；常量改 `Q12(2458)`；expect/unwrap 旁补 `// invariant:`；输入路径为只读用户指定文件，可保持现状但文档注明 |

### 最值得马上做的 3–5 条整改（建议派发顺序）

1. **D-01（P0）**：`wb_headless` 两个解析器加递归深度上限 + 回归测试（1 个编码子任务，~30 行代码 + 测试，风险极低，收益直接消除已实测的进程崩溃）。
2. **D-02（P0）**：`wb_data::Index::pair_cache` 单锁 `get()` 改造 + 并发测试（1 个编码子任务，~20 行，消除 `Sync+Send` API 的 panic 面并减少两次加锁）。
3. **D-03（P1）**：`wb_data` 目录读取不再静默吞错（1 个编码子任务，直接影响内容加载可信度与 `content_hash` 可解释性）。
4. **D-04（P1）**：`wb_path::PathQueue` 遥测与 `TickStats` 等值语义分离（1 个编码子任务，防止后续确定性测试随机失败）。
5. **D-05 + D-06（P1）**：公共构造器边长/面积上限 + 非法 elem kind 统一返回 `Err`（可拆 2 个编码子任务，消除 OOM 与 debug/release 行为分叉）。

---

## 9. 复检清单（下一轮 D 线巡检的指标、命令与自动化）

### 9.1 必跑命令（只读；`CARGO_TARGET_DIR` 用独立目录）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-patrol-d'
cd "E:/新worldbox项目调查/game"
git rev-parse --short HEAD && git status --porcelain | wc -l      # 必须干净；记录 SHA 与时间
cargo fmt --all -- --check                                        # exit 0
cargo clippy --workspace --all-targets --locked -- -D warnings    # exit 0
cargo test --workspace --locked --no-fail-fast 2>&1 | tee /e/rust/patrol_d_test.log
# 解析：test result 行求和；failed 必须 0；ignored 必须全部是 bench（理由含 --ignored）
grep -c '^\[\[package\]\]' Cargo.lock                              # 记录包数（当前 412，bevy optional）
cargo tree --locked --offline --workspace -e normal --prefix none | awk 'NF{print $1}' | sort -u
```

### 9.2 自动检查脚本伪代码（建议落地 `workspace/scripts/patrol_d_check.mjs` 或 Python）

```text
# patrol_d_check：只读扫描 game/crates，输出 JSON 指标 + 阈值告警
scan(root):
  for each *.rs under crates/:
    kind = test  if path contains /tests/ | /benches/ | /examples/ | basename in (tests.rs, bench.rs, gen/bench.rs)
    code = strip_rust(src)                  # 去注释/字符串/原始字符串/字符字面量（务必处理 '"'）
    if kind == prod: code = remove_cfg_test_blocks(code)   # 花括号配平，保留换行
    for pat in {unwrap: r'\.unwrap\s*\(\s*\)', expect: r'\.expect\s*\(', panic: r'\bpanic!\s*\(',
                unreachable: r'\bunreachable!\s*\(', todo: r'\btodo!\s*\(', unimplemented: r'\bunimplemented!\s*\(',
                unsafe_tok: r'\bunsafe\b', hashmap: r'\b(HashMap|HashSet|DefaultHasher|RandomState)\b',
                std_time: r'\b(std::time|Instant|SystemTime)\b', thread_spawn: r'thread::spawn',
                f32: r'\bf32\b', f64: r'\bf64\b', allow_no_reason: r'#\[allow\([^\]]+\)\]' 且同行/上一行无 '// reason:'}:
      record hits with file:line
  assert crate_roots_have_forbid_unsafe (13/13)
  assert unsafe_tok == 0
  assert hashmap == 0
  assert todo + unimplemented == 0
  assert prod_panic <= 1 且其文件在 allowlist（wb_sim/src/ai/step.rs，含 # Panics 文档）
  assert prod_unwrap <= 2 且其位置在 allowlist（wb_data/index.rs:1399, wb_path/flow.rs:366）
  assert prod_expect <= 10 且无新增（与 baseline JSON 比对，新增即告警）
  assert std_time 仅出现在 wb_headless/src/{report,runner}.rs 与 wb_path/src/queue.rs（白名单）
  assert f32/f64 仅出现在 wb_core/src/math.rs+fixed.rs、wb_world/src/gen/*、wb_data/src/q12.rs+generator.rs+index.rs、
         wb_headless/src/*、wb_render/src/*、wb_app/src/*；wb_sim/wb_path/wb_api 生产必须为 0
  assert overflow_checks_covers(["wb_core","wb_api","wb_data","wb_path","wb_world","wb_sim","wb_save","wb_narrative"])
        # 解析根 Cargo.toml [profile.release.package.X] overflow-checks = true
  assert test_result.failed == 0 且 ignored 列表 ⊆ {bench_* 且理由含 --ignored}
  assert cargo tree 第三方集合 ⊆ 授予白名单（含 bevy 仅当启用 bevy_view）
  assert deep_nesting_probe: 生成 2000 层 scenario RON/JSON，运行 wb_headless scenario --scenario-file …，
         期望 exit == 1（错误退出）而非 127/栈溢出消息
  assert git status --porcelain 为空
  emit report JSON: {head, timestamp, counts, violations[]}
```

### 9.3 下一轮应复查的指标

| 指标 | 当前基线（d422a0c） | 复检期望 |
|---|---|---|
| 生产 `unwrap()` | 2（wb_data/index.rs:1399、wb_path/flow.rs:366） | ≤2，且新增为 0（或已消除） |
| 生产 `expect(`（真实） | 8（wb_core 1、wb_data 2、wb_path 1、wb_save 2、wb_sim 2） | ≤8，新增必须带 `// invariant:` 且经审校 |
| 生产 `panic!`/`unreachable!` | 1 / 2 | 不增长；`unreachable!` 建议改 `expect` 并注 invariant |
| 生产 `todo!`/`unimplemented!` | 0 | 保持 0 |
| 生产 `unsafe` 词元 / 缺 `forbid` 的 crate | 0 / 0 | 保持 |
| 生产 HashMap/HashSet | 0 | 保持 0 |
| `cargo fmt` / `clippy -D warnings` / `cargo test` | PASS / PASS / 1,155 passed, 0 failed, 5 ignored | 全 PASS；failed=0；ignored 仅 bench |
| `#[ignore]` 非 bench | 0 | 保持 0 |
| release `overflow-checks` 覆盖核心 crate | 7/8（缺 wb_narrative） | 8/8（D-07 关闭） |
| 深嵌套 scenario/JSON（2000 层） | **栈溢出 exit 127** | exit 1 且无栈溢出（D-01 关闭） |
| 并发 `match_event` + `clear_pair_cache` | 未测（代码存在 TOCTOU） | 新增并发测试通过（D-02 关闭） |
| wb_data 不可读/非 UTF-8 内容文件 | 静默为空 | 产生诊断（D-03 关闭） |
| `WorldMap::new(65536, 65536)` | 尝试巨量分配 | 返回 `InvalidDimensions`（D-05 关闭） |
| `--threads 4294967295` | exit 0 接受 | exit 1 拒绝（D-09 关闭） |
| 依赖第三方数（默认 feature）/ Cargo.lock 包数 | 15 / 412（bevy 闭包 264） | 15 / 记录；无未授予包 |
| TODO/FIXME/HACK/XXX | 44（全注释，无 FIXME/HACK） | 不新增 FIXME/HACK；`TODO(v0.3)` 随契约定稿递减 |
| CI 覆盖 `wb_app --features bevy_view` | 未覆盖 | 已加 `cargo check --features bevy_view`（D-19 关闭） |

### 9.4 下一轮巡检建议关注的新风险面

- 新合并的 `wb_sim::ai`（29,769 行生产代码）与 `wb_sim::story`、`wb_world::edit`：本轮仅做了 panic/浮点/HashMap/上限扫描（未发现新的生产 unwrap/expect/panic/unreachable 与浮点、HashMap；`AiState::new` 的 panic 已文档化），但**其行为级边界（如 `JobBoard::from_positions` 断言、`AiState::new` 的 `n_slots/n_actors` 极大值、`edit` 批量操作上限）尚未做输入级压力测试**，下一轮建议补「极端参数构造 + 编辑批 `STAMP_MAX_*` 边界」用例。
- `wb_render::audio`（11,148 行）的 cue 表/状态机：本轮扫描无 panic 面、无浮点（除 bench）、无墙钟（除 bench）；下一轮可检查 `director.rs` 的状态机循环/voice 槽位上限（24 voices/6 循环/6 音乐流）在超量事件下是否有界。
- `wb_app` 的 `bevy_view` 路径未进门禁（D-19）：启用后需检查 `save_to_disk` 失败、窗口/截图路径、`--frames` 极值。
- 随着 wb_headless 从 `ToyDriver` 切到真实 `wb_sim` 适配器，需重新审视 `--persons/--groups/--species/--rules/--threads/--ticks` 的上界与 `SimParams` 校验（D-09/D-16）。
- 每轮合并后立刻在合并提交上跑 fmt/clippy/test 并记录 SHA（避免合并窗口中间态的假失败/假通过）。

---

## 附录 A：本轮证据文件与命令输出摘要

- 扫描脚本：`E:/rust/patrol-d-tools/scan.py`，输出 `E:/rust/patrol-d-tools/scan.json`（每 crate 计数 + 逐条命中 `file:line`）；摘要 `scan_summary4.txt`。
- 门禁日志：`E:/rust/patrol_d_gates5.log`（HEAD=`d422a0c`，`fmt_exit=0`、`clippy_exit=0`、`test_exit=0`，44 suites / 1,155 passed / 0 failed / 5 ignored）；此前 `patrol_d_gates4.log`（`5bc164b`：988 passed/0 failed/3 ignored）、`patrol_d_gates3.log`（`ec15ce0`：fmt/clippy 通过，1 个合并中间态 doctest 失败）、`patrol_d_gates2.log`（`7ccccd7`：759 passed/0 failed/2 ignored）。
- 栈溢出实测：`E:/rust/patrol-d-tools/cases/deep_{500,1000,2000,3000,5000,20000}.ron`、`deep_scenario.ron`、`deep_jsonish.ron`、`deep_json_5000.json`；`wb_headless.exe scenario x --scenario-file deep_2000.ron --out … --ticks 1` → `thread 'main' has overflowed its stack`、exit=127；N=500/1000 → exit=1。
- CLI 非法参数实测（10 例）：未知子命令/`--ticks -1`/`--ticks 10000001`/`--threads 0`/`--size 4096`/未知 flag/缺值/`--out .`/空参数 → 均 exit=1 且有受控错误信息；`--threads 4294967295 --ticks 1` → exit=0（已接受）。
- `ron 0.12.3` 默认 `recursion_limit = Some(128)`：`E:/rust/cargo/registry/src/index.crates.io-.../ron-0.12.3/src/options.rs:62`。
- 无持久改动：本巡检未修改 `game` 仓任何文件（`git status --porcelain` 仅剩合并后自带项，未由本进程产生）；临时工具与用例全部位于 `E:/rust/patrol-d-tools/`（仓库外）。

---

## 10. 修复复核（`fix-patrol-d-p0`，2026-12-17）

> 分支 `fix/patrol-d-p0`（worktree `E:/新worldbox项目调查/game-worktrees/fix-patrol-d-p0`，基于 `main` `3442e42`）；详细报告见游戏仓 `docs/PATROL_D_FIX_REPORT.md`。未 push/未 merge，待主进程合并。

| 项 | 状态 | 修法摘要 | 回归测试/证据 |
|---|---|---|---|
| **D-01（P0）** 解析器深嵌套栈溢出 | **已修** | `scenario_file.rs` 增 `MAX_NESTING_DEPTH = 64` + `Parser.depth` 包装 `parse_value`；`json.rs` 增 `MAX_JSON_DEPTH = 64` + `JsonParser.depth`（对象/数组计数）；超限返回可读 `Err` | 新增 4 个单测（含 256 KiB 小栈线程 20,000 层输入）+ CLI 子进程测试（2000/20000 层 RON、5000 层 JSON/平铺 → exit 1 无栈溢出）；实测 `deep_2000.ron`/`deep_20k.ron`/`deep_json_5000.json` exit 1，stderr `nesting too deep: exceeds maximum depth 64` |
| **D-02（P0）** `pair_cache` 跨锁 TOCTOU panic | **已修** | `match_event` 改为单次持锁内查找/命中计数（克隆小 `Vec<u32>`）或未命中收集+回填；不再 `map[&key]` 索引，命中路径 3 次加锁降为 1 次 | 新增 `t0_pair_cache_concurrent_match_and_clear_never_panics`（8 线程 × 10,000 次 `match_event` + 并发 `clear_pair_cache`，结果与单线程一致）；release 下同测通过 |
| **D-03（P1）** 静默吞 IO/UTF-8 错误 | **已修** | `SourceSet.io_errors` + 新诊断码 `E-IO`（入 `ALL_ERROR_CODES`）；`read_dir` 区分 `NotFound` 与其它错误；`collect_invalid_diags` 不再 `unwrap_or_default` | `t0_read_dir_surfaces_io_and_utf8_errors_as_diagnostics`（非 UTF-8、超限、缺失子目录、缺失根目录） |
| **D-04（P1）** 墙钟遥测污染 `TickStats` 等值 | **已修** | `TickStats` 手写 `PartialEq` 只比较确定性字段；`tick()` 仅在守卫模式调用 `Instant::now()`，默认模式 `elapsed_us = 0` | `t0_tick_stats_equality_ignores_wall_clock_telemetry`；既有守卫/固定工作量测试仍通过 |
| **D-05（P1）** 公共构造器无尺寸上限 | **已修** | `wb_world::MAX_WORLD_EDGE = 4096` 约束 `WorldMap::new`/`memory_estimate`/`EcoLayer::new`/`ElemLayer::new`；`wb_path` 新增 `MAX_FLOW_REGION_CELLS = 65_536` 与 `FlowRegionError`，`FlowBuilder::new`/`FlowField::build`/`build_step` 返回 `Result` | `t0_flow_region_size_is_bounded` + `grid.rs`/`eco.rs`/`elem/tests.rs` 边界断言（65536×65536、4097 等拒绝，4096 通过） |
| **D-06（P1）** 非法 elem kind debug/release 分叉 | **已修** | 新增 `WorldError::InvalidElemKind(u8)`；`ElemLayer::set_cell`/`set_kind` 统一返回 `Err`，不修改状态 | `elem/tests.rs` 边界测试断言 `InvalidElemKind` 且未写入；`error.rs` Display 测试 |
| **D-07（P1）** `wb_narrative` 缺 release `overflow-checks` | **已修** | 根 `Cargo.toml` 增 `[profile.release.package.wb_narrative] overflow-checks = true`（核心 8/8）；`docs/TOOLCHAIN_COMPLIANCE_REPORT.md` D-10 登记 | 配置核查 |
| **D-08（P1）** `read_ron_dir` 无界/符号链接环 | **已修** | `MAX_CONTENT_DIR_DEPTH = 8`、`MAX_CONTENT_FILES = 4096`、`MAX_CONTENT_FILE_BYTES = 8 MiB`；`symlink_metadata` 不跟随符号链接；逐条目错误传播；超限返回 `InvalidData` 并转 `E-IO` | `t0_read_ron_dir_bounds_depth_and_file_size`（超深目录、超限文件、正常排序读取） |
| **D-09（P1）** `--threads`/`--batch` 无上界 | **已修** | `MAX_THREADS = 256`、`MAX_BATCH = 1024`；超限 exit 1；USAGE 同步 | `cli_threads_and_batch_are_bounded`（scenario/bench 超限拒绝；边界 256/1024 接受） |
| D-12（P2） | **已修** | `ron_options()` 显式 `.with_recursion_limit(64)` | `t0_ron_options_reject_deep_nesting_with_diagnostic`（200 层 RON 拒绝） |
| D-15（P2，部分） | **已修（部分）** | `Rect::contains` 改减法比较防 `x0 + w` 溢出 | `rect_contains_handles_overflowing_bounds`；`Cell::at`、`bilinear_i16` 留待后续 |
| D-16（P2，部分） | **已修（部分）** | `read_text` 预检 `MAX_INPUT_BYTES = 16 MiB` | `cli_oversized_scenario_file_is_rejected` |

**复核门禁（worktree，`CARGO_TARGET_DIR='E:\rust\target-patrol-d-fix'`）**：`cargo fmt --all -- --check` PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` PASS；`cargo test --workspace --locked --no-fail-fast` **44 suites / 1,169 passed / 0 failed / 5 ignored**（基线 1,155 + 14 新测试）；release 下并发压测与深嵌套解析测试通过。

**剩余**：P1 已清零；P2 未修项 D-10、D-11、D-13、D-14、D-15 余项、D-17、D-18、D-19、D-20 与 §9.2 自动化脚本、§9.4 新风险面压力测试留待后续批次。**结论：可合并。**
