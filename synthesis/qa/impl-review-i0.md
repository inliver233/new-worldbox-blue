# I0 实现审校报告（实现审校子进程 I0 review）

> 审校对象：`E:\新worldbox项目调查\game` 首个提交 `393da1a`（`impl(I0): cargo workspace scaffold + wb_core (ids, slotmap, rng, hash, fixed-point, deterministic math)`，2026-12-17 18:58:41 +0800，60 文件 / 6,623 行）。
> 审校方式：只读审查 `git show 393da1a`、全部源码 / 文档 / Cargo.toml / CI；对照 `synthesis/blueprint/CONTRACTS-R0.md`（v0.1，文件 mtime 18:48，**早于本提交**）、`DECISIONS-BASELINE.md`、`IMPLEMENTATION_PHASE_PLAN.md`、`COLLAB_WORKFLOW.md`、`PERF_BUDGET.md`、`ext-research-sim-foundations.md`、`research-sim-ai-pathfinding-perf.md`、`workspace/templates/AGENT_BRIEF_PROJECT.md` §5/§7/§8。
> 复核环境：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target`。未修改 game 任何文件，未 push / 未改 git 状态（复核后 `git status --short` 为空）。
> 边界：本报告仅写入 `synthesis/qa/impl-review-i0.md`、`impl-review-i0-SUMMARY.md`，并追加一条 INBOX。

---

## 0. 总体结论与评分

**结论：有条件通过（Conditional Pass）。** `wb_core` 内部实现质量高：算法与公开标准向量逐位一致（本审校用独立 Python 复算确认 SplitMix64、PCG32、FNV-1a 64/128、`mix64`、`derive_seed`/`stream` 关键向量、`StateHasher` 向量全部吻合），91 项测试全部通过，`cargo fmt --check` / `cargo clippy --workspace --all-targets -- -D warnings` 均退出码 0，零第三方依赖、无 `unsafe`、无库代码 `unwrap`。**但是**：提交时点 `CONTRACTS-R0.md`（v0.1）已经落盘，`wb_core::sys::SystemId` 53 项连续编号与 R0 冻结的 64 行十六进制表**几乎完全不对齐**（29 项缺失、18 项自造、6 项别名、编号体系不同），`derive_seed`/`stream` 的签名与算法、`OrderKey` 字段、`EntityId`/`SlotKey` 与 `PermId`/`Handle`、哈希口径等也与 R0 冻结契约不一致；README / ARCHITECTURE / `sys.rs` / `I0_REPORT.md` 仍声称 R0“尚未落盘”。在 I1（`wb_api`、`wb_world`）开工前必须先闭合这些契约级差异，否则后续代码会把错误的 `SystemId` 编号、种子派生与类型布局固化进存档与回放。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 结构合规（workspace / crate / edition / fmt / lint / CI / 占位文档） | 8.0 | 10 个 crate、edition 2024、resolver 3、`forbid(unsafe_code)`、`missing_docs=warn`、三 job CI、占位 crate 文档齐全；但 R0 冻结 14 crate（差 `wb_mod`/`wb_net`/`wb_narrative`/`wb_script` 说明）、工具链未钉版本、CI 缺依赖方向门禁。 |
| `wb_core` 正确性（SlotMap / RNG / hash / Q12 / math / ids / time） | 8.5 | 核心算法正确、边界处理稳健；两处真实缺陷：`derive_seed` 的 `(world_seed, system)` 线性异或混叠、`Pcg32` 无状态恢复入口。 |
| 契约对齐（CONTRACTS-R0 / DECISIONS-BASELINE） | 3.0 | `SystemId`、`derive_seed`、`OrderKey`、`PermId`/`Handle`、`blake3` 包装、`FreqSpec/due` 均未对齐；提交时把 R0 当作未落盘。 |
| 测试质量 | 7.5 | 87 单测 + 4 文档测试覆盖边界与固定向量，但无属性测试、无 `derive_seed` 混叠反例、无 `Pcg32` 恢复测试、`fast_ln` 近 1 与 `fast_exp2` 边界网格较稀。 |
| 性能 / 基准 | 5.0 | `wb_core` 无任何 `benches/` 与基线数字；`StateHasher` 为逐字节双通道 FNV 风格，与 DEV_STANDARDS“禁止 FNV-1a 逐字节校验（EV-P14 5.52 ms/5.6 MB）”存在冲突风险。 |
| 文档一致性 / 工程纪律 | 6.0 | 文档详尽，但多处过时（称 R0 未落盘）；`ARCHITECTURE.md` 的 unsafe grep 门禁命令实测误报；提交类型 `impl(I0)` 不合 DEV_STANDARDS §9，且混入并行文档任务。 |

**问题计数：P0 × 3，P1 × 8，P2 × 8**（详见 §5）。

**一句话结论**：`wb_core` 本体（数据结构/定点/数学/哈希）可作为 I0 基线保留，但**不得原样进入 I1**；主进程需先派发一个“契约对齐修复”小任务（预计 0.5–1 人日）完成 P0-1…P0-3 与 P1-1…P1-5，再启动 `I1-wbapi` 与 `I1-wbworld`。

---

## 1. 结构合规审查

### 1.1 Workspace 与 crate 名单

| 检查项 | 证据锚点 | 结果 |
|---|---|---|
| Cargo workspace 10 members | `game/Cargo.toml:3-14` | 通过：`wb_core, wb_api, wb_world, wb_sim, wb_path, wb_data, wb_save, wb_render, wb_app, wb_headless` |
| `wb_script` 暂不建 | `game/Cargo.toml:15`；`IMPLEMENTATION_PHASE_PLAN.md:10`；`COLLAB_WORKFLOW.md:48-50` | 符合 I-01 deferred；但 `CONTRACTS-R0.md:376`（CRATE-06）仍列 `wb_script` 为 L2 crate，需在契约对齐时登记“I0–I? deferred，未建” |
| `wb_ui` 是否建 crate | `CONTRACTS-R0.md` 无 `wb_ui` 行；`blueprint/r1-changes/CH-02.md:11,75` 明确“R0 v0.1 非独立 crate”；`themes/19-rendering-ui-god-tools.md:221,472` 旧稿提到 `wb_ui` | 通过：不建 `wb_ui` 与 R0 一致；建议在 `docs/ARCHITECTURE.md` 注明“R0 无 wb_ui，UI 归 wb_app/wb_render::ui”，防止后续误建 |
| 与 R0 14 crate 差异 | `CONTRACTS-R0.md:371-384`（CRATE-01…14） | **不一致**：R0 冻结 14 个 crate，包含 `wb_mod`（CRATE-07）、`wb_net`（CRATE-11）、`wb_narrative`（CRATE-12）、`wb_script`（CRATE-06）；game 仅 10 个且文档只提 `wb_mod` 为 P1 规划（`docs/DEV_STANDARDS.md:35`），未提 `wb_net`/`wb_narrative`；`wb_script` 与 R0 正文冲突（I-01 裁决优先，但需写入契约变更记录/ARCHITECTURE 待对齐项） |
| `wb_save` 允许依赖 | `CONTRACTS-R0.md:380`（允许 `wb_core,wb_api,wb_world,wb_data`） vs `game/crates/wb_save/Cargo.toml:13-16`（只依赖 core/api/data） | 现更严格；但若 I4 需要直接编码 `wb_world` 段（R0 允许并预期），当前 ARCHITECTURE “禁止 wb_world 内部实现”需在 I4 前裁决是走 `wb_api` trait 还是新增允许边 |
| `wb_app` 允许依赖 | `CONTRACTS-R0.md:383`（允许 `wb_sim`/`wb_save` 启动驱动） vs `game/crates/wb_app/src/lib.rs:12-13` 与 Cargo.toml（不含 `wb_sim`/`wb_save`） | 游戏仓库文档更严格（只走 `wb_api`/共享门面）；需在 ARCHITECTURE 与 R0 差异表登记，免得 I5 时困惑 |
| 依赖方向 / 零第三方 | `cargo tree --workspace -e normal` 实测；`Cargo.lock` 仅 10 个 workspace package | 通过：`wb_core` 零依赖；`wb_api→wb_core`；`wb_save`/`wb_render` 不含 `wb_sim`；`wb_render` 不含 `wb_world`/`wb_save`；`wb_headless` 不含 Bevy；无可疑第三方 crate |
| `edition = "2024"`、`resolver = "3"`、`rust-version = "1.100"` | `game/Cargo.toml:2,19-20`；各成员继承 | 通过 |
| `[workspace.lints.rust]` | `game/Cargo.toml:27-29`：`unsafe_code = "forbid"`、`missing_docs = "warn"`；成员 `[lints] workspace = true` | 通过；`clippy -D warnings` 下全部公开项文档齐全 |
| `#![forbid(unsafe_code)]` | 10 个 crate 的 `lib.rs` 均出现（如 `crates/wb_core/src/lib.rs:62`、`crates/wb_sim/src/lib.rs:16`） | 通过；源码无 `unsafe` 块（仅该属性与一处文档文字） |
| `rustfmt.toml` | `game/rustfmt.toml:1-5`（edition 2024、max_width 100、Unix 换行） | 通过；`cargo fmt --all -- --check` 实测退出码 0 |
| 占位 crate 文档 | `wb_api`/`wb_world`/`wb_sim`/`wb_path`/`wb_data`/`wb_save`/`wb_render`/`wb_app`/`wb_headless` 的 `lib.rs:1-20` 均含职责/允许依赖/禁止依赖/里程碑状态 + `#![forbid(unsafe_code)]` | 通过，质量较高；仅 `wb_save` 的“允许依赖”未提 `wb_world`（见上） |
| 工具链钉版本 | `game/rust-toolchain.toml:2` `channel = "stable"`；`docs/DEV_STANDARDS.md:28` 自认建议改 `1.100.1`；`docs/I0_REPORT.md:8` 记录 rustc 1.100.1 | **不通过（P1-2）**：`stable` 不是固定版本；`research-sim-ai-pathfinding-perf.md:618`（SF-20）也要求钉 `1.100.1` |
| CI 三 job | `game/.github/workflows/ci.yml:11-44`：`fmt`(`:22`)、`clippy`(`:34`)、`test`(`:44`)，`ubuntu-latest` | 与 `IMPLEMENTATION_PHASE_PLAN.md:19` / `COLLAB_WORKFLOW.md:39` 的 fmt/clippy/test 一致；但见 P1-2/P1-3（不读工具链文件、无 `--locked`、无依赖方向 job） |
| 许可证 | `Cargo.toml:21-22` `MIT OR Apache-2.0` + “TBD”；仓库无 `LICENSE`/`LICENSE-APACHE`/`LICENSE-MIT` | P2：字段已声明但缺许可证文本且状态 TBD，发布前须定稿 |
| 提交规范 | `git log -1`：`impl(I0): cargo workspace scaffold + wb_core (...)`，主题 > 72 字符，无 `Task:` 尾注，且混入并行 `I0-docs` 的 6 个 docs 文件（`docs/I0_REPORT.md:101-103` 自述） | P2（P2-5）：类型 `impl` 不在 `docs/DEV_STANDARDS.md:239` 允许集；应拆分为 scaffold 与 docs 两个提交 |

### 1.2 README / docs 与计划文件一致性

- `README.md:60` 与 `docs/I0_REPORT.md:36-50` 的测试统计“87 单测 + 4 文档测试 = 91”与实测一致（见 §7）。
- `README.md:122`、`docs/ARCHITECTURE.md:7-8`、`crates/wb_core/src/sys.rs:10`、`docs/I0_REPORT.md:71,98`、`docs/GLOSSARY_LINKS.md:37` 均写 `CONTRACTS-R0.md` / `DECISIONS-BASELINE.md` “尚未落盘/尚未出现”。**事实核查**：两文件 mtime 18:48（在提交 18:58:41 之前已落盘，且 `synthesis/qa/decisions-redteam-review.md` 18:48 已引用它们），提交时未按新落盘契约核对 → **P1-1**。
- `docs/I0_REPORT.md:104-105` 承认 CI 仅为骨架、依赖门禁未入 CI；`docs/ARCHITECTURE.md:72-82` 把“依赖门禁”列为“CI 可追加执行”，而 `CONTRACTS-R0.md:576`（C-04/GATE-02）将 crate 依赖方向标为“**已激活（M0 起）**” → 不一致，**P1-3**。
- `docs/ARCHITECTURE.md:86` 的 unsafe 文本兜底命令：
  `grep -rn "unsafe" crates/wb_{core,sim,world,path}/src | grep -v "allow(unsafe_code)" && exit 1`
  实测会匹配 `crates/wb_core/src/lib.rs:62` 的 `#![forbid(unsafe_code)]` 与 `crates/wb_core/src/rng.rs:5` 文档中的 “不引入 `unsafe`”，共 5 行 → 该命令照抄执行必失败（假阳性）。修复：改为匹配独立 `unsafe` 词并排除 `forbid/deny/allow(unsafe_code)` 与注释，或直接依赖 `[lints] unsafe_code = "forbid"` 编译期保证。
- `docs/DEV_STANDARDS.md:165` 等章节由并行任务写成，引用 `blake3`、`thiserror`、`proptest` 等尚未引入的依赖，与 I0 零依赖不冲突（未来里程碑逐个评审），但需保证文档中“已定方向”不被误读为“已入依赖”。

---

## 2. `wb_core` 正确性审查

### 2.1 `slotmap.rs` — SlotMap / SlotKey

**实现要点**（`game/crates/wb_core/src/slotmap.rs`）：
- 位打包：`SlotKey(u64)`，低 32 位索引、高 32 位世代（`:30-71`），`from_parts/to_bits/from_bits/INVALID`；布局在小端下等价于 `Handle { idx, gen }` 的字节序。
- 存储：`Slot<T>` 为 `Occupied { generation, value } | Vacant { generation }`（`:90-94`），`free: Vec<u32>` LIFO 空闲栈（`:116-121`）。
- 世代规则：首次分配 `1`；`remove` 对该槽 `bump_generation`（`:214, 322-325`）：`wrapping_add(1)`，回绕跳过 0（`u32::MAX → 1`）；`clear` 把占用槽加一、已空槽保持原世代，并把所有槽位按索引升序压入 `free`（`:267-281`）。
- 失效/复用：`get/get_mut/remove/contains/is_valid` 均同时校验索引存在、`Occupied` 且世代相等（`:204-261`）；`remove` 重复删除或旧键返回 `None`；LIFO 复用不增长 `slots`。
- 迭代器：`iter/iter_mut/keys/values` 按槽位索引升序（`:284-317`），借用检查器阻止迭代中增删（不存在运行时重入风险）；`Drop` 正确（`clear` 与 `drop` 测试覆盖）。
- 容量：索引达到 `u32::MAX` 前返回 `CapacityExhausted`（`:188-190`）；`slots.len()` 最大 `u32::MAX`，安全。
- 溢出/panic：非测试代码无索引裸越界（`get` 用 `.get`；`remove` 在 `matches!` 后索引，安全；`insert` 仅从内部 `free` 取已存在索引；`len -= 1` 仅在命中占用槽后执行）；无 `unwrap`。

**问题与风险**：
1. **内存高水位不释放 / 与契约 `Handle`+`Table` 语义不同（P1-5）**：`slots: Vec<Slot<T>>` 只增不减，`clear()` 明确“不释放槽位向量内存”（`:265-266`），无 `compact`/`shrink_to_fit`。`CONTRACTS-R0.md:438`（C-03/ID-03）与 `research-sim-ai-pathfinding-perf.md:272` 要求热表删除只清 `alive` 位并 `gen+1`，`alive < 50%` 时仅在阶段 8 压实并重建映射；`SlotMap` 当前是“立即回收 + LIFO 复用 + 永不压实”，且无 `alive` 位。它可作为通用 arena 保留，但须在 ARCHITECTURE/类型文档明确“实体 SoA 表不是直接使用 SlotMap 语义”，否则 I3 `wb_sim::Table` 会跳过压实设计。
2. **`capacity()` 名实不符（P1-5 / P2-4）**：`:164-166` 返回 `self.slots.len()`（已分配槽数），而 `with_capacity(8)`（`:142-148`）只是 `Vec::with_capacity(8)`，故 `SlotMap::with_capacity(8).capacity() == 0`；文档 `:162` 写“已分配槽位总量（存活 + 空闲）”，与 `Vec` 容量概念混淆。建议改名 `slot_count()` 或让 `capacity()` 返回 `slots.capacity()`，并在测试中钉住 `with_capacity` 语义（现有测试 `:528-562` 只验证插入正确性，未断言容量）。
3. `SlotKey::from_parts(index, 0)` 可构造世代 0 的键；因占用槽世代恒 ≥1，`get/remove` 必失败，行为安全，但建议文档/测试显式覆盖 `from_parts(_, 0)` → `get == None`（现测试仅测 `INVALID` 与 `from_parts(0,0)`）。
4. `SlotMap` 无 `IntoIterator`（`&SlotMap`/`&mut SlotMap`/`SlotMap`），下游只能 `.iter()`/`.keys()`；小 P2 体验问题。
5. 跨表误用：`SlotKey` 不含表身份，测试 `keys_match_by_index_and_generation_only`（`:509-525`）明确同布局两表首键相同；文档已声明“调用方责任”，可接受，但 I1/I2 的 `wb_api` 禁止泄露槽位键（R0 TYPE-22）。

结论：算法与边界实现正确、测试充分（14 项），主要问题是与冻结契约的 `Handle/Table` 模型及内存增长语义未对齐。

### 2.2 `rng.rs` — SplitMix64 / PCG32 / derive_seed / stream / RngStream

**验证情况**：
- `SplitMix64`：状态 +`0x9E37_79B9_7F4A_7C15`、`mix64`（`hash.rs:35-40`）与 Steele–Lea–Flood 常数 `0xBF58476D1CE4E5B9` / `0x94D049BB133111EB` 完全一致；独立 Python 复算 seed=0 前 5 值、seed=42 前 3 值、seed=`0x1234_5678_9ABC_DEF0` 前 3 值、`mix64(1/2/MAX)` 均与测试向量逐位一致；`next_u32` 取 `next_u64 >> 32`（高位）与文档一致，但**无固定向量单独钉住 `next_u32`**。
- `Pcg32`（XSH-RR 64/32）：乘数 `6364136223846793005`、`inc = (seq<<1)|1`、初始化两步预热（先 `next_u32()`，`state += seed`，再 `next_u32()`）（`:132-141`）与官方 `pcg32_srandom_r` 一致；独立复算 `pcg32(42,54)` 前 5 输出 `a15c02b7, 7b47f409, ba1d3330, 83d2f293, bfa4784b`、`pcg32(0,0)` 前 3 输出与测试逐位一致。`next_u64` 先高后低（`:167-171`）与测试一致。
- `derive_seed`（`:210-225`）：`const fn`，参数 `(world_seed, system_id, tick, a, b, c)`；独立 Python 复算 `derive_seed(135, AI=4, 400, 7, 0, 0) == 0x7d4e_0f8e_97e2_58cf`、`stream(135, AI, 1001, 42, 3).state() == 0xf37b524deeb914d8` 首输出 `0xe449bbd967713a31` 均吻合。
- `RngStream::fork`（`:303-307`）：`mix64(state ^ mix64(tag + GAMMA))`，不推进父流，测试覆盖确定性/隔离。
- `below_from_u32`（`:36-42`）：Lemire 乘降 `((v as u64 * n) >> 32)`，`n=0 → 0`，`n=u32::MAX` 永不返回 `MAX`（`(2^32-1)^2 >> 32 = 2^32-2`）；未做拒绝采样，文档承认偏差量级 `n/2^32`，对游戏可接受。
- `next_f32`（`:27-29`）：`(v>>8) as f32 * 2^-24`，落在 `[0, 1)` 的 24 位网格；测试验证网格与范围。
- `chance_from_u32`（`:46-54`）：`>=1000` 恒真、`0` 恒假、其余 `below(v,1000) < permille`；边界正确。

**发现的问题**：
1. **P0-2（契约级）**：签名与算法均与 `CONTRACTS-R0.md:343-352`（C-02/HASH-01）冻结版本不同：
   - 契约：`pub fn derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64`（5 参数，`entity` 在第 3 位，`tick: Tick` 为 newtype，`salt: u64`）；算法 `z = seed.0 ^ splitmix64(sys.0 as u64 + 1)`，再依次以 `entity*0x9E37_79B9_7F4A_7C15`、`tick*0xBF58_476D_1CE4_E5B9`、`salt*0x94D0_49BB_1331_11EB` 混合。
   - 实现：`derive_seed(world_seed: u64, system_id: SystemId, tick: u64, a, b, c)`（6 参数，`tick` 在第 3 位，`tick` 为裸 `u64`），算法常数与步骤不同；`stream(seed, system, entity: u64, tick: u64, salt: u32)` 中 `tick` 为裸 `u64`、`salt` 为 `u32`（契约 `:350` 为 `u64`；`DECISIONS-BASELINE.md:272` 又写 `salt_tag: u16`，三处宽度三样）。`WorldSeed` newtype 不存在。
   - 影响：`SystemId` 与 `derive_seed` 进入生成、AI、事件与存档回放种子；I1 起 `wb_world`/`wb_sim` 若开始使用当前实现，后续对齐将导致所有金样/测试向量/回放失效。需一次性按 R0 C-02/HASH-01 重写并重录向量（同时更新 `lib.rs` 文档示例与 `sys.rs:220-230`）。
2. **P2-1（真实混叠缺陷，可并入 P0-2 修复）**：`derive_seed` 第一步 `hash = world_seed ^ 0x243F...; hash = mix64(hash ^ sys.raw() as u64)` 把 `world_seed` 与 `system_id` 纯线性异或后再混合，导致恒等式：
   `derive_seed(w, s, tick, a, b, c) == derive_seed(w ^ d, s ^ d, tick, a, b, c)`（对任意 `d`，只要 `s ^ d` 可构造为 `SystemId`）。
   独立复算验证：`derive_seed(0, from_raw(4), 400,7,0,0) == derive_seed(4, from_raw(0), 400,7,0,0) == 0x47c23c57ba659fae`；且在已登记 ID 内，`derive_seed(135, AI=4, 400,7,0,0) == derive_seed(131, from_raw(0), ...)`；更直接地，`(ws=135, sys=AI=4)` 与 `(ws=134, sys=JOB=5)` 全参数碰撞（`135^4 == 134^5 == 131`），`stream` 同样受累（`135^4 == 131`、`134^5 == 131`）。固定 `world_seed` 下不同 `sys` 仍一一对应，故实际影响限于“不同存档/测试种子之间跨系统流碰撞”，但这违背“域分离”原则；契约算法对 `sys` 做 `splitmix64(sys + 1)` 非线性混合后可消除。建议随 P0-2 修复并补反例测试。
3. **P1-4**：`Pcg32` 文档称 `state()`/`increment()` “可入档”（`:143-153`），但**没有** `from_state(state, increment)` 构造器，测试 `:417` 明确注释“由入档字段无法直接重建（预热已消耗）”。`RngStream`/`SplitMix64` 可通过 `new(state)` 恢复（`SplitMix64::new` 即把 seed 当 state），`Pcg32` 无法恢复 → I4 存档/回放若要使用 `Pcg32` 子流将破坏逐字节续跑。建议加 `pub fn from_state(state: u64, increment: u64) -> Option<Self>`（校验 increment 为奇数）及往返测试，并在存档字段规范中写明。
4. **P2-1**：`RngStream::fork` 中 `mix64(tag + GAMMA)` 与 `state` 异或，属常规构造，但“不同 tag 必不同子流”仅在 `mix64(tag)` 无碰撞前提下；测试只覆盖 tag=1,2（`:577-589`）。建议在 1 万 tag 上断言 state 无碰撞以固化契约。
5. **P2-3**：`derive_seed` 的 `a/b/c` 角色文档（`:203-205`：`a=entity, b=salt, c=extra`）与 `stream` 的调用（`b=salt, c=STREAM_TAG`）一致；但外部直接调 `derive_seed` 时参数顺序易错（`tick` 在 `a` 之前），契约版本把 `entity` 放第 3 位后建议减少裸 `derive_seed` 暴露、以 `stream` + `SaltTag` 为主入口（C-02 要求 `SaltTag` 常量表，当前 `wb_core` 未提供）。
6. **P2-4**：`below(0)` 静默返回 0、`chance_permille(>1000)` 恒真均有文档；`below` 无 `debug_assert` 提示；可接受。`SplitMix64::next_u32`、`Pcg32::next_f64` 无（可暂不需要）。契约 CRATE-01 提到 `xoshiro`，当前未实现（PERF_BUDGET EV-P13 显示 xoshiro256** 96.3 ms/1e8 略快于 PCG32 109 ms），可标记为不采用或后续按需评估。

### 2.3 `hash.rs` — FNV-1a / wyhash_light / hash_u64_slice / StateHasher

- FNV-1a 64/128 常量与逐字节算法正确：独立 Python 复算 `fnv1a_64("")=0xcbf29ce484222325`、`"a"=0xaf63dc4c8601ec8c`、`"foobar"=0x85944171f73967e8`、`"hello world"=0x779a65e7023cd2e7`，128 位对应值 `0x6c62272e07bb014262b821756295c58d`、`0xd228cb696f1a8caf78912b704e4a8964`、`0x343e1662793c64bf6f0d3597ba446f18`、`0x6c155799fdc8eec4b91523808e7726b7` 全部一致（`:215-234`）。
- `mix64`：与 SplitMix64 终混一致，`mix64(0)==0`、`mix64(1)==0x5692161d100b05e5` 等已复核。
- `wyhash_light`（`:75-89`）：自研 `mum`（u128 高低 64 位异或）+ 8 字节块旋转乘；`as_chunks::<8>()` 在 rust-version 1.100 下可用；长度参与初值，余数字节小端入 tail。文档明确“不与上游 wyhash 兼容”。**注意**：`wyhash_light(b"", 0) == 0`（测试 `:247` 已写死 0），空输入+seed 0 退化为 0，若被用作“非空内容指纹”的哨兵值会与错误/未初始化混淆；建议文档提示或改为终混 `seed`，至少保留测试说明。向量均为自研算法回归向量，无外部标准可对照（合理）。
- `hash_u64_slice`（`:95-102`）：长度入初值，顺序敏感，空切片非零（独立复算需自实现；测试 `:284-301` 覆盖顺序/长度）。适合作为临时确定性哈希，但非密码学。
- `StateHasher`（`:123-193`）：`h1` 为 FNV-1a 64 逐字节、`h2` 为旋转 5 位 + 乘 `0x9E3779B185EBCA87` 逐字节、`len` 累计；`finish()` 纯函数，不消耗状态。独立 Python 复算 `new().finish()=0x18d5034095c29e8a`、`with_seed(42).finish()=0x785c9b81f2ccae47`、混合写入 `0xb72c48f49346b985`、`with_seed(7) write_u32(0x12345678)=0xa55df6b8dc24da89`、`two_u32=0x57c869e7509e4ee7` 全部一致。流式分块等价（`:356-363`）、小端整数等价（`:317-338`）、`finish` 幂等（`:366-375`）均已测试。
  - **P1-6（口径冲突）**：`hash.rs:9` 声明 `StateHasher` “用于 `world_hash` / `StateHash` 的增量累加”，而 `docs/DEV_STANDARDS.md:159` 规定 `world_hash` 用 `blake3`、存档每段 CRC32/段哈希、**禁止 FNV-1a 逐字节校验**（EV-P14：5.52 ms/5.6 MB）；`CONTRACTS-R0.md:371`（CRATE-01）要求 `wb_core` 提供 `blake3` 包装，`:380` 存档解析含 `world_hash`/`PartsHash`/`StateHash`，`C-03/TYPE-17`（`:423`）`StateHash` 为 `[u8; 32]`。此外 `StateHasher` 是逐字节双通道，在 5 MB 量级很可能慢于 EV-P14 的 FNV-1a（每字节两次乘+旋转），若被误用作整档校验会重现同款性能陷阱。建议：① I0 阶段明确 `StateHasher` 仅用于小块/诊断/增量上下文（并补 5 MB 吞吐基准），在 I3/I4 经评审引入 `blake3` 并新增 `world_hash: [u8;32]` 类型；② 同步修正 `hash.rs:9,104-121` 与 `DEV_STANDARDS.md` 的表述，避免下游（I1 `wb_world` 生成指纹）误选。
  - 歧义性：`StateHasher` 是纯字节流，`write_u32(1);write_u32(2)` 与 `write_u64(1|(2<<32))` 等价（文档 `:10-11,120-121` 已明示），调用方必须自带域标签/字段定长；建议提供 `write_tag(u32)` 或中文化清单；`write_i32/i64` 缺失（`Q12::to_bits()` 为 `i32`，需调用方转 `u32`，易类型混淆但不产生未定义行为）。
  - 无 `#[must_use]` 于 `finish()`/`fnv1a_*`（可选）。

### 2.4 `fixed.rs` — Q12 定点

- 表示：`Q12(i32)`，12 位小数，scale=4096；`MAX_INT=524287`、`MIN_INT=-524288`（`:85-88`）；`size_of == 4` 测试。
- 舍入：`round_div(numer, denom)`（`:44-56`）对负数取绝对值后 `(abs + d/2)/d`，符号还原，实现“四舍五入、半数远离零”，`denom<0` 时先翻转符号；`i128` 中间量避免溢出。测试覆盖 ±0.5 LSB（如 `from_bits(1)*HALF=1`、`from_bits(-1)*HALF=-1`、`-1 * 2047 = 0`），`div` 的符号与半数（`:514-528`）。
- `from_int` 用 `i128` 左移饱和到 `i32`（`:104-106`）；`try_from_int` 范围检查后 `v << 12`（`:109-115`），边界 `524287/-524288/524288/-524289/i32::MAX` 均测试。
- `from_f32`（`:121-126`）：`NaN→0`，`±∞/1e20` 因 Rust float→int `as` 饱和到 `MAX/MIN`（测试 `:416-420`）；`v * 4096.0` 是乘 2 的幂（不产生额外舍入，除溢出），再 `.round()`（ties away from zero）与 `as i32` 饱和；`to_f32` 乘 `2^-12` 精确，但**大数转换有舍入**：`Q12::MAX.to_f32()` 返回 `524288.0`（`i32::MAX as f32 = 2147483648.0` 再除 4096），`Display` 打印 `524288`，与文档 `:83` “约 +524287.99976” 及 `:128` “精确无额外舍入”不符 → **P2-1 文档错误**。
- `add/sub/neg/abs` 全饱和（`i32::MIN.abs()` 经 `saturating_abs` 得 `MAX`；`-MIN=MAX`），测试覆盖。
- `mul`（`:172-175`）：`i128` 乘积 → `round_div(…,4096)` → 饱和；`MAX*MAX`、`MIN*MAX`、符号翻转均测试。`div`（`:182-194`）：`rhs==0` 按符号返回 `MAX/MIN/ZERO`；否则 `(self<<12)/rhs` 经 `round_div` 与饱和；测试 `MIN/(-1bit)=MAX`、`MAX/1bit=MAX`。`checked_div`（`:198-208`）除零或商越界返回 `None`（测试 `MAX/1bit=None`、`MIN/(-1bit)` 未测但逻辑正确）。
- `sqrt`（`:237-251`）：负数/0→0；`radicand = (self as u64) << 12`（最大约 2^43，无溢出）；`math::isqrt_u64` 得 floor；`root*root + root < radicand` 时上调，即按最近 1/4096 舍入；误差 ≤ 0.5 LSB，0..=100 完全平方精确，单调测试；边界 `root*root+root` 最大约 2^43 无溢出。
- `lerp`（`:227-231`）：`i128` 计算 delta，`t` 可外推，`MAX.lerp(MIN,HALF)` 结果 `from_bits(-1)`（因饱和/舍入特定值测试），运算中不回绕。
- `clamp`（`:212-220`）：`min > max` 行为未定义（返回 `min` 或 `max` 视输入）；文档写“要求 min <= max”，建议 `debug_assert!(min <= max)` 或明确返回值（P2-1）。
- `From<i32>` 走饱和 `from_int`（而非 `try_from_int`），可能让调用方以为 `Q12::from(524288)` 是精确的；已有文档 `from_int` 饱和说明，可接受。
- 溢出/panic：非测试代码所有算术均显式 `saturating_*`/`wrapping_*`/`i128`，release 与 debug 行为一致；无 `unwrap`。
- **P2-1 API 缺口 vs DEV_STANDARDS**：`docs/DEV_STANDARDS.md:149-150` 要求提供 `checked_mul/checked_div/saturating_*` 与加载期 `from_f64_checked`；实现只有 `checked_div`，无 `checked_mul`、无 `saturating_add/sub/mul/div` 命名（仅固有 `add/sub/mul/div` 饱和 + `Add/Sub/Mul/Div`）、无 `from_f64_checked`。建议补齐（尤其 `checked_mul` 与 `from_f64_checked`，I2 `wb_data` 加载校验会用到），或修订 DEV_STANDARDS 与实现一致。

### 2.5 `math.rs` — isqrt / sin_cos_lut / fast_exp2 / fast_ln

- `isqrt_u64`（`:300-317`）：标准逐位平方根位算法，`bit` 从 `1<<62` 降到 0，`remainder >= result + bit`；`u64::MAX` 得 `4_294_967_295`；测试覆盖 0..=2000 全量、大数边界（`r^2`/`r^2-1`）、几何采样单调性；中间 `result + bit < 2^63 + 2^62` 不溢出。正确。
- `sin_cos_lut`（`:333-343`）：角度为 `u32` 定点圈（整圈 `2^32`），`index = turns>>24`（0..255），`frac = 低 24 位 / 2^24`，`d = frac * TAU_OVER_LUT`（`TAU_OVER_LUT=0.024543693` ≈ 2π/256，f32 值误差 <1e-9），查 `s0 = SIN_LUT[index]`、`c0 = SIN_LUT[(index+64)&255]`，二阶泰勒 `sin = s0 + d*c0 - 0.5*d²*s0`、`cos = c0 - d*s0 - 0.5*d²*c0`，截断误差 `O(d³)≈2.5e-6`。表 256 项与 math 文档相符；20,000 随机样本对 `f64` 真值最大绝对误差断言 `<1e-4` 且实际 `<5e-6`；另有基本方向、勾股恒等式（`|s²+c²-1|<1e-5`）、半圈/四分之一圈对称与 `u32` 回绕测试（`:520-555`）。
  - 精度声明基本成立，但 **SIN_LUT[128] = 1.2246469e-16**（`math.rs:167`），是 `sin(f64::consts::PI)` 而非数学 `sin(π)=0`，所以“各项为正确舍入到最近 f32 的常量”（`:37`）对 index 128 不严谨，导致 `sin_cos_lut(0x8000_0000).0 ≈ 1.22e-16` 而非 0、半圈对称只能容差比较（5e-6）。实际误差可忽略，属 P2-2（可在注释说明或改为 0，并补 256 个 index 边界断言与 `|s|,|c| ≤ 1+eps` 范围断言）。
  - `sin_lut`/`cos_lut` 未在 `lib.rs` 顶层 re-export（仅 `sin_cos_lut`），模块内可用；文档/注释一致。
  - `docs/DEV_STANDARDS.md:153` 写“sin/cos 用 1024 项 Q12 查表 + 线性插值”，与实现（256 项 f32 表 + 二阶泰勒、无 Q12 版本）不一致；且 `wb_core::math` 提供的是 f32 输出，若在裁决路径用需自行量化（否则违反 `f32 不进裁决`）。建议 P2-1 统一口径：要么更新 DEV_STANDARDS 描述（本实现用于表现/非裁决计算 + 提供 Q12 版本待 I1+），要么补 Q12 三角 API。
- `fast_exp2`（`:366-397`）：`NaN` 原样；`>=128` 返回 `+∞`；`<=-150` 返回 `0.0`；`n=floor(x)`、`f=x-n∈[0,1)`、`y=f*ln2`，Horner 8 阶泰勒到 `y^8/8!`；`exp=n as i32`；正常区 `poly * from_bits(((exp+127) as u32)<<23)`（exp∈[-126,127]，偏置指数 1..=254）；次正规区 `poly * 2^-126 * from_bits(((exp+253) as u32)<<23)`（exp+253∈[103,126] 对应 2^-24..2^-1）。`x=0.5` → √2、`-126` → `MIN_POSITIVE`、`127` → 2^127、`-149` 非零、特殊值/NaN/单调性（-149.0..127.9 步长 0.1）测试；`[-120,120]` 步长 0.25 相对误差 `<1e-5`（实测 3.8e-6 主要由 `x` 为 f32 大数时减法精度导致），次正规 -140/-145/-149 容差 1e-3。
  - 边界网格较稀：未测 `127.999…` 上溢临界、`-126` 附近正常/次正规切换、`-149.9` 与 `-150+ulp`；无 `x` 为 `f32::MAX`/`MIN` 的显式用例（`>=128`/`<=-150` 覆盖）。次正规区两次乘法可能双重舍入，但容差 1e-3 合理且不用于裁决（P2-2 建议补测试）。
- `fast_ln`（`:408-435`）：`NaN`/负数→`NaN`（`-inf` 因 `<0` 返回 NaN，符合测试），`±0`→`-∞`，`+∞`→`+∞`；位归约 `x=m·2^e`，次正规先乘 `2^24` 并扣 24（最小次正规数可处理）；`m>√2` 时 `m*=0.5, e+=1` 使 `m ∈ [0.707,√2]`；`y=(m-1)/(m+1)`（`|y|≤0.1716`），奇级数到 `y^9/9`；`e*LN_2 + 2*(y*poly)`。测试：精确值（1,2,e,0.5,0.25,0）、特殊值、±30 次幂 × 6 尾数相对误差 `<1e-4`（实测 1.3e-7）、次正规（1e-40/1e-44/1e-45/from_bits(1)/MIN_POSITIVE）、与 `fast_exp2` 互验。
  - **P2-2 文档/测试**：文档 `:406` 称“正有限数实测相对误差约 1.3e-7”，但该测试网格 `[1,1.25,…,1.999]` 避开了 `x≈1`；对 `x=1+ε` 因 `(m-1)` 在 f32 下的消差，绝对误差约 1e-7 而相对误差可远大于 1e-7（例如 `x=1.000_000_1` 的 `ln x ≈ 1e-7`）。建议把声明改为“`|x-1|≥0.5` 相对误差、近 1 用绝对误差 ≤1e-6”，并补近 1 与 `f32::MAX`、随机 10 万点测试。
- 确定性边界：`math.rs` 非测试代码仅用 `+ - * /`、`f32::floor`、`from_bits` 与 `std::f32::consts::{LN_2, SQRT_2}`，无 `sin/cos/exp/ln/powf` 平台函数；测试代码用 `f64::sin/ln/powf` 做真值对照。文档 `:16-20` 已注明“同构建同平台逐位一致；跨平台依赖无 FMA 收缩”，与 D-02 L1/L2 一致；但严格跨平台 L2 建议后续用 `libm` 或 Q12 表（文档已列替代方案）。

### 2.6 `ids.rs` — ID 与 OrderKey

- `define_id!`（`:16-75`）为 `EntityId(u64)`、`SettlementId(u32)`、`RealmId(u32)` 生成：`#[repr(transparent)]`、`Copy/Clone/Default/Eq/Ord/Hash`、`NONE=0`、`from_raw/raw/is_none/new(拒绝 0)/next(wrapping 并跳过 0)`、`Debug/Display`；`new(0)` 返回 `CoreError::InvalidArgument("id 0 is reserved as NONE")`。测试覆盖 0 保留、`u64::MAX.next()==1`、`u32::MAX.next()==1`、Display/Debug、默认值。
  - **P0-3（契约命名/类型）**：`CONTRACTS-R0.md:436-437`（ID-01/ID-02）冻结对外永久 ID 名为 `PermId(pub u64)` 并列出 12 个域包装（`PersonId(AgentId)`, `ItemId`, `JobId`, `BuildId`, `EventId`, `SettlementId`, `RealmId`, `MotionId`, `HazardId`, `WeatherId`, `NarrativeId`, `ModId`）；`wb_core` 只有 `EntityId`/`SettlementId`/`RealmId`。`EntityId` 语义与 `PermId` 等价、`SettlementId`/`RealmId` 名称一致，但 I1 `wb_api` 的 `Intent.actor: PermId`、`EntityView.id: PermId`、`Observation` 等字段若直接引用 `wb_core`，必须要么改名 `PermId`（可 `pub type EntityId = PermId` 或反之）要么在 `wb_api` 再定义导致“禁止各章另起同名类型”（`CONTRACTS-R0.md:430`）冲突。域 ID 缺 10 个，建议在 I1 前补齐或明确生成宏/别名策略与高水位（段 6 13 个 `u64`，`CONTRACTS-R0.md:443`）。
  - **API 易误用**：宏生成 `pub $name(pub $ty)` 使 `EntityId(0)` 可直接构造绕过 `new`，`from_raw(0)` 文档声明不做校验；与 R0 `PermId(pub u64)` 一致，可保留，但建议在各域类型文档强调 `0` 语义。
- `OrderKey`（`:103-132`）：`{ phase: u16, priority: i16, sub: u16, entity: EntityId }`，derive `Ord` 按字段声明顺序比较，最后以稳定 `EntityId` 兜底；测试 `order_key_compares_phase_priority_sub_then_entity`、`order_key_is_a_total_order_without_ties` 覆盖负优先级、字段优先级与严格递增。
  - **P0-3（契约布局）**：`CONTRACTS-R0.md:439`（ID-04）冻结为 `OrderKey { tick: Tick, phase: Phase, priority: u16, id: u64 }`，且 `CONTRACTS-R0.md:176`（STAGE-05）、`research-sim-ai-pathfinding-perf.md:341` 等按 `(tick, phase, priority, id)` 描述；实现缺 `tick`、`phase` 为 `u16` 而非 `Phase` 枚举、`priority` 为有符号 `i16` 而非 `u16`、多出 `sub`、`entity: EntityId` 而非裸 `u64`（类型上更安全但接口不等价）。`ids.rs:8-10` 引用的 “C12-03” 与 R0 ID-04 不同源。I1 `wb_api`/I3 `wb_sim` 的裁决键将直接依赖此布局，需在 I1 前对齐（若保留 `sub`/`EntityId`，须走 R0 变更流程并升版本）。

### 2.7 `sys.rs` — SystemId 与 CONTRACTS-R0 64 项对照

`game/crates/wb_core/src/sys.rs:80-187` 为 53 项连续 `1..=53`，`SystemId(u16)` 字段私有，提供 `ALL/COUNT/name/is_known/raw/from_raw`；`is_known` 为 `1..=COUNT`（`:63-65`）；文档 `:10-14` 自述 I0 占位、待 `CONTRACTS-R0` 对齐。

**对照 `CONTRACTS-R0.md:186-258`（C-02/2.2）冻结表**：
- 契约共 **64 行**：`SystemId(pub u16)`，`0x0000` 保留，核心占 `0x0001..=0x7FFF`（实际使用稀疏十六进制区间），Mod 由加载器分配 `0x8000..=0xFFFF`（`MOD(id)`）；行 `0x0001 WORLDGEN, 0x0002 COMMAND_INPUT, 0x0003 POWER, 0x0004 SCRIPT, 0x0010 FIRE, 0x0011 WATER, 0x0012 ELEM, 0x0013 AIR, 0x0014 HEAT, 0x0015 WEATHER, 0x0016 HAZARD, 0x0017 CLIMATE, 0x0018 INTEGRATE, 0x0019 REHYDRO, 0x0020 PERCEPTION, 0x0021 COMMUNICATION, 0x0030 PLANNING, 0x0031 STEER, 0x0032 PATH, 0x0033 HTN, 0x0034 JOB_CLAIM, 0x0040 ADJUDICATE, 0x0050 MOVE, 0x0051 CUSTODY, 0x0052 COMBAT, 0x0053 JOB_EXEC, 0x0054 DEFERRED, 0x0060 ECOLOGY, 0x0061 VEGETATION, 0x0062 GRAZE, 0x0063 NEEDS, 0x0064 FAMILY, 0x0065 SETTLEMENT, 0x0066 JOB_CYCLE, 0x0067 TRADE, 0x0068 ECONOMY, 0x0069 REALM, 0x006A DIPLOMACY, 0x006B WAR, 0x006C TERRITORY, 0x006D CULTURE, 0x006E FAITH, 0x006F TREATY, 0x0070 REALM_JOIN, 0x0071 TAX, 0x0072 RTSIM, 0x0073 LIFE_EVENT, 0x0074 SEASON, 0x0075 YEAR_LEDGER, 0x0076 EVO, 0x0077 MIGRATION, 0x0078 AUTO_SAVE, 0x0080 EVENT, 0x0081 FACT_ARCHIVE, 0x0082 CHRONICLE, 0x0083 NAMING, 0x0084 NARRATIVE, 0x0085 STATS, 0x0086 HASH, 0x0087 SAVE, 0x0088 PUBLISH, 0x0089 STORY_SIFT, 0x008A DIAGNOSTIC, 0x8000–0xFFFF MOD`。
- **匹配情况（按常量名含别名）**：仅 **35 / 64** 能在 game 表找到（含 6 个别名：`WORLDGEN↔WORLD_GEN`、`COMMAND_INPUT↔COMMAND`、`ELEM↔ELEMENT`、`MOVE↔MOVEMENT`、`EVO↔AUTO_EVO`、`STORY_SIFT↔SIFT`）。
- **缺失契约项 29 行（28 核心 + MOD）**：`POWER@0x0003, SCRIPT@0x0004, WATER@0x0011, AIR@0x0013, HEAT@0x0014, INTEGRATE@0x0018, REHYDRO@0x0019, COMMUNICATION@0x0021, HTN@0x0033, JOB_CLAIM@0x0034, CUSTODY@0x0051, JOB_EXEC@0x0053, DEFERRED@0x0054, VEGETATION@0x0061, GRAZE@0x0062, NEEDS@0x0063, FAMILY@0x0064, JOB_CYCLE@0x0066, TRADE@0x0067, TREATY@0x006F, SEASON@0x0074, YEAR_LEDGER@0x0075, MIGRATION@0x0077, AUTO_SAVE@0x0078, FACT_ARCHIVE@0x0081, HASH@0x0086, PUBLISH@0x0088, DIAGNOSTIC@0x008A, MOD(id)@0x8000–0xFFFF`。
- **game 自造/契约未列 18 项**：`INPUT, AI, JOB, POLITICS, IGNITE, WIND, SPAWN, PATH_TIE, RUMOR, CONTENT_GEN, MARKET, PRICE, REL_DRIFT, REL_EDGE, ECON_JOB, ECO_SUCCESSION, ECO_NPP, RECIPE_PROD`（其中若干来自 `DECISIONS-BASELINE.md` 旧表 4.2 或 volumes 旧引用，但 R0 v0.1 冻结表未收录，须走 R0 变更流程申请新号而非自取）。
- **编号体系冲突**：game 为连续 `1..=53`，契约稀疏十六进制；即使同名常量数值也基本不同（例：`FIRE` game=24 vs 契约=0x10=16；`WEATHER` game=31 vs 0x15=21；`PERCEPTION` game=3 vs 0x20=32；`ECONOMY` game=12 vs 0x68=104；`SAVE` game=19 vs 0x87=135；`CHRONICLE` game=42 vs 0x82=130；仅 `COMMAND=2`、`INPUT=1` 数值偶合但名称/语义不同）。`is_known()` 只认 1..=53，会把契约合法核心号（如 0x0010=16 被当成 `EVENT`，0x0087=135 判未知）和全部 Mod 区间判为未知。
- **API/功能缺口**：契约 `SystemId(pub u16)` 公开字段（若保留当前私有字段 + `from_raw` 是兼容的更严格封装，但要明确）；`CONTRACTS-R0.md:259-266` 把 `FreqSpec`（`sys: SystemId, variant: u8, period, stagger, phase_in_step, budget`）与 `due()` 纯函数放在 `wb_core::sys`，当前未实现（也不在 `wb_core` 其他模块）；`CONTRACTS-R0.md:267-294` 要求 `freq.ron` 草案与 `Stagger::{None, IdMod, Hash}`，当前无 `Stagger` 类型。
- **测试**：5 项测试只验证当前 53 项唯一/连续/名称/未知编号；`sys.rs:220-230` 注释承认“若因对齐重排需同步更新 RNG 测试向量”。**没有任何测试对照 R0 表**。

结论：**P0-1**。必须在 I1 开始前按 R0 C-02/2.2 重写 `SystemId` 表（64 常量 + 保留区/Mod 区间语义 + `is_known` 规则 + `FreqSpec/due/Stagger` 最小定义或明确归 I3），并同步 `rng` 测试向量与文档；`SystemId::from_raw`/`raw`/`name` 可保留。

### 2.8 `time.rs` / `error.rs`

- `TimeConsts`（`time.rs:115-138`）：`TICKS_PER_SECOND=10`、`MICROS_PER_SECOND=1_000_000`、`MICROS_PER_TICK=100_000`、`MILLIS_PER_TICK=100`、`YEAR_TICKS=400`、`MONTH_TICKS=40`、`MONTHS_PER_YEAR=10`、`DAY_TICKS=240`、`SEASON_TICKS=100`、`CELL_METRES=4`、`FULL_CELL_SPEED_MPS=40`；与任务书/DR-05/`IMPLEMENTATION_PHASE_PLAN.md` 和 `DECISIONS-BASELINE` 一致；测试逐项钉死。`DAY_TICKS=240` 与 `YEAR_TICKS=400` 非整数倍已在模块文档 `:8-9` 说明“按 DR-05 原样保留，年/月/季节只基于 YEAR/MONTH”，可接受。
- `Tick`/`Micros`（`:13-103`）：`Tick::next` 在 `u64::MAX` 回绕（文档提示调用方避免）；`saturating_add`；`is_multiple_of(0)==false`；`Micros::from_millis/from_ticks` 饱和、`to_ticks_floor` 整除；测试覆盖边界（`u64::MAX` 饱和、200k→2 等）。无 panic/除零风险（`MICROS_PER_TICK` 常量非零）。
- `error.rs`：`CoreError` 6 变体 + `Display` + `std::error::Error`/`Send+Sync+'static`；测试 3 项。`IndexOutOfBounds`/`StaleHandle`/`DivisionByZero` 目前除 `try_from_int` 的 `Overflow`、`new(0)` 的 `InvalidArgument`、SlotMap 的 `CapacityExhausted` 外暂无使用方（为后续 API 预留，合理）。P2：未标 `#[non_exhaustive]`（`DEV_STANDARDS.md:86` 要求公开契约枚举标）；若未来加变体将破坏下游穷举 `match`，建议加或明确视为内部错误。缺错误码字符串映射（DEV_STANDARDS §6 要求 `E-PARSE` 等；属后续 crate 职责，非 I0 缺陷）。

---

## 3. 测试质量与基准缺失

### 3.1 现状统计（实测 `cargo test -p wb_core`）

| 模块 | `#[test]` 数 | 覆盖内容 | 主要缺口 |
|---|---:|---|---|
| `error.rs` | 3 | Display 全变体、Error trait、Debug | 无 `source()`/转换；变体无使用方测试 |
| `ids.rs` | 7 | 0 保留、`next` 回绕跳 0、Display/Debug、`OrderKey` 字段优先级与全序、helper | 无 `SettlementId/RealmId::new(MAX)`；无 `OrderKey` 与契约布局断言；无随机键属性测试 |
| `slotmap.rs` | 14 | 位打包、插入/取值/删除、世代、LIFO、旧键失效、`clear`、迭代顺序、Drop、跨表键、增长 | 无随机操作对拍（proptest）；无 `capacity()/with_capacity` 语义断言；无 `from_parts(_,0)`；无压实/内存释放（功能缺失） |
| `rng.rs` | 14 | SplitMix64/PCG32 官方向量、`next_u64` 组合、`next_f32` 网格、`below` 范围、`chance_permille` 频率、`derive_seed`/`stream` 固定向量与参数敏感、fork | 无 `derive_seed` 混叠反例（当前实现存在）；无 `Pcg32::from_state`；无 `SplitMix64::next_u32` 向量；无分布/偏差统计与多系统唯一性；无大样本统计质量测试 |
| `hash.rs` | 12 | FNV-1a 64/128 标准向量、顺序/内容敏感、wyhash 10 个向量、切片哈希、StateHasher 固定向量/小端等价/顺序/种子/分块等价/纯 finish | 无流式增量 FNV API；无 `write_i32`；wyhash 向量仅自证；空输入 `wyhash_light("",0)==0` 哨兵问题未讨论；无大输入吞吐/分块随机切分属性测试 |
| `fixed.rs` | 14 | 布局、from_int/try、from_f32 舍入、floor/round、饱和加减、mul 舍入/溢出、div 符号/舍入/除零/checked_div、clamp、lerp、sqrt、Ord/abs/neg | 无 `checked_mul`（API 缺）；无随机全 `i32` 位型对拍独立 `i128` 参考实现；无 `checked_div` 负溢出/`MIN/(-1bit)`；无 `from_f64_checked`；无 `clamp(min>max)`；`to_f32` 大数精确性文档错 |
| `math.rs` | 12 | isqrt 小/大/单调、sin_cos 方向/精度/勾股/对称、exp2 精确/特殊/精度/次正规/单调、ln 精确/特殊/精度/次正规/互验 | 无 `sin_cos` 256 个表索引边界与值域 `|s|,|c|≤1+ε`；无 `exp2` 127.999/‑126/‑149.9 临界；ln 未测 `x≈1` 与 `f32::MAX`；无 10 万点随机网格；无 `isqrt` 随机 64 位与 (r+1)^2 断言属性测试 |
| `sys.rs` | 5 | 唯一/连续/名称/未知编号/排序 | **无与 R0 64 行表对照测试**（必然在重写后补） |
| `time.rs` | 6 | 全部常量、Tick 算术/周期、Micros 往返/饱和、显示 | 基本充分；可补 `SEASON_TICKS*4==YEAR_TICKS` 等不变量（已有逐值断言） |
| 文档测试 | 4 | `lib.rs` 示例、`SlotMap`、`StateHasher` | 依赖 `derive_seed`/`PCG32` 的固定值，重对齐时需同步 |
| **合计** | **87 + 4 = 91** | | |

**总体评价**：91 项测试不是“只测 happy path”——每模块都包含边界、错误/失效、固定向量与跨方法一致性检查；测试质量高于一般脚手架。但存在三类系统性不足：① **无属性测试**（`docs/TESTING.md:27` T1 明确列出 `SlotMap` 世代、`OrderKey` 全序、`stream` 同键同值、Q12 代数性质；`proptest` 尚未引入是 I0 可接受的依赖约束，但至少可用确定性伪随机循环做小型“属性”测试）；② **部分固定向量是“回归锁”而非“独立验证”**（wyhash_light、hash_u64_slice、StateHasher 的向量由同一实现/独立 Python 自算，能防漂移但不能证明算法符合外部标准；SplitMix64/PCG32/FNV 的独立标准向量已核实正确）；③ **未测试已存在的缺陷**（`derive_seed` 跨参数碰撞、`Pcg32` 不可恢复、`fast_ln` 近 1 误差声明、`SIN_LUT[128]` 不严格对称）。

### 3.2 建议补充的测试（≥10 条，具体断言思路）

| 编号 | 测试名（建议） | 具体断言思路 |
|---|---|---|
| T-01 | `proptest_slotmap_matches_btreemap` | 用确定性 SplitMix64 生成 5,000 步随机操作（insert/remove/get/get_mut/clear/reinsert），与 `BTreeMap<u32,(SlotKey,u32)>` 对拍：`len()` 相等；每次 `get` 值与键一致；被删除/清空的旧键 `get==None && remove==None`；复用槽 `gen` 比旧键 +1（跳过 0）；`iter()` 的 `(index,value)` 序列等于 BTreeMap 升序；`keys().count()==len()`。随机操作后 `slots.len()` 只随历史峰值变化、不因删除减少（锁定当前高水位语义）。 |
| T-02 | `slotmap_with_capacity_capacity_semantics` | `let m=SlotMap::<u8>::with_capacity(8);` 断言 `m.capacity()`（按选定语义：若表示已分配槽则 0，若表示 Vec 容量则 ≥8）；插入 8 个后 `capacity()==8`；删除再插入不增长；`clear()` 后 `capacity()` 不变且 `iter().count()==0`；若新增 `shrink_to_fit`/`compact`，断言压实后旧键全部失效、存活键新世代/新索引映射正确、`capacity()==len()`。 |
| T-03 | `slotmap_generation_wraps_at_u32_max` | 提供测试专用构造/内部方法把某槽世代置为 `u32::MAX - 1`：删除后旧键无效；再插入得到世代 `u32::MAX`；再删除再插入世代回绕 `1` 且旧键（`MAX` 与原始 `1`）均 `get==None`；`SlotKey::from_parts(0,0)` 与 `SlotKey::INVALID` 始终无效；`SlotKey::from_parts(0,1)` 在首次分配后可命中。 |
| T-04 | `pcg32_restore_from_state_roundtrip` | 新增 `Pcg32::from_state(state, inc)` 后：`Pcg32::new(42,54)` 前进 `k∈{0,1,7,100}` 步，记录 `(state(), increment())`；`from_state` 重建后连续 16 个 `next_u32()` 与原实例逐位相等；`from_state(_, even_inc)` 返回 `None`（或 `Err`）；`increment()` 始终为奇数；`from_state(0, (54<<1)|1)` 与 `new(42,54)` 初始预热后的状态一致（若预热前状态不可逆则文档写明）。 |
| T-05 | `splitmix64_next_u32_and_stream_parity` | `SplitMix64::new(42).next_u32() == 0xbdd7_3226`（前 3 个固定值）；`SplitMix64::new(0).next_u32()` 等于对应 `next_u64()` 高 32 位；`RngStream::from_seed(s)` 的 `next_u32/next_u64` 与 `SplitMix64::new(s)` 一致；`stream(seed, sys, e, t, salt)` 的 `state()` 等于 `derive_seed(seed, sys, t, e, salt, STREAM_TAG)`（按对齐后的签名）；`fork(tag)` 连续 10,000 个不同 tag 的 state 放入 `BTreeSet` 断言无碰撞，且父状态不变。 |
| T-06 | `derive_seed_no_world_system_alias` | 断言 `derive_seed(135, SystemId::AI, 400,7,0,0) != derive_seed(134, SystemId::JOB, 400,7,0,0)`（当前实现会失败，修复后通过）；对 64 个系统 × 4 个世界种子 × 8 个 tick × 4 个 salt 共 8,192 个输出用 `BTreeSet` 断言唯一；对每个参数逐位翻转 1 bit（各 64 次）计算输出 Hamming 距离均值落在约 32±6；断言 `derive_seed` 与 `stream` 在 tick/entity/salt 顺序上符合契约（`stream(seed,sys,entity,tick,salt)` 的实体位传入正确）。 |
| T-07 | `below_and_chance_statistics` | 对 `below(3)` 抽取 300,000 次，断言三桶计数各在 `100,000±1,500`；`below(0)==0`、`below(1)==0`、`below(u32::MAX)` 永不等于 `u32::MAX`；固定 PCG32(42,54) 的 `below(1000)` 前 8 个值写死；`chance_permille(1)` 1,000,000 次命中数在 `[700,1300]`，`chance_permille(999)` 在 `[998,300, 999,300]`；边界 `0/1000/1001/u32::MAX` 的行为与文档一致。 |
| T-08 | `q12_mul_div_against_independent_i128` | 用 SplitMix64 生成 200,000 组随机 `(a_raw,b_raw): (i32,i32)`；用独立函数 `round_half_away(a as i128 * b as i128, 4096) -> i32` 计算期望并断言 `from_bits(a).mul(from_bits(b)) == 期望`；`b!=0` 时 `div` 同理用 `((a as i128)<<12 , b)` 计算；断言 `checked_div` 返回 `Some` 当且仅当 `b!=0` 且商在 `i32` 范围；`add/sub` 等于 `saturating_add/sub`；`lerp(a,b,0)==a`、`lerp(a,b,4096)==b`、`lerp(a,b,2048)` 对称性检查；对全部 200,000 组调用不 panic（覆盖 `MIN/-1`、`MAX*MAX`）。 |
| T-09 | `q12_ties_extremes_and_doc_contract` | `from_bits(-2049).to_int_round()==-1`、`-2048→-1`、`-2047→0`、`MIN.to_int_round()==-524288`；`MIN.checked_div(from_bits(-1))==None` 且 `MIN.div(from_bits(-1))==MAX`；`MAX.to_f32()` 按修订后的文档断言（若改为精确返回则不能等于 524288.0；若保留 f32 则文档明示舍入）；`from_f32(f32::from_bits(0x7f7f_ffff))==MAX`、`from_f32(f32::from_bits(1))==ZERO`（1.4e-45 小于半 LSB）、`from_f32(-0.0)==ZERO`；`clamp` 若加 `debug_assert` 则用 `#[should_panic]` 测非法区间，否则断言其确定返回值。 |
| T-10 | `statehasher_streaming_properties` | 生成 500 条随机长度 0..4096 字节数据，每条随机切成 1..16 段调用 `write_bytes`，断言 `finish()==write_bytes(whole).finish()`、`len_bytes()==总长`；`hash.clone().finish()==hash.finish()`；再写入后 `finish` 必变（对固定数据）；断言 `write_u16/32/64` 与对应小端 `write_bytes` 等价（已有，可并入属性循环）；若新增 `write_i32`，断言 `write_i32(-1)==write_u32(u32::MAX)`；对大输入（5 MiB 重复 0xA5）计时/记录（不设硬阈值），校验不同种子结果不同。 |
| T-11 | `hash_algorithms_edge_vectors` | 补 `mix64` 双射测试（对 10,000 个连续值输出唯一）；FNV-1a 64/128 增加 1 字节/7 字节/16 字节标准向量；`wyhash_light(b"", 0)` 若维持 0 则断言并加注释“哨兵值 0”，否则改为非零并更新向量；断言 `hash_u64_slice(&[]) != hash_u64_slice(&[0])`、`&[1,2] != &[2,1]`、`&[1] != &[1,0]`；对 2 字节差异做 avalanche 近似检查（平均 Hamming 在 24..40）。 |
| T-12 | `sin_cos_lut_table_boundaries_and_range` | 遍历 `i in 0..256`：`sin_cos_lut(i << 24)` 与 `SIN_LUT[i]`/`SIN_LUT[(i+64)&255]` 误差 `< 1e-6`；`sin_cos_lut(0).1.to_bits()==1.0f32.to_bits()`、`sin_cos_lut(0x4000_0000).0==1.0`、`sin_cos_lut(0x8000_0000).1==-1.0`、`sin_cos_lut(0xC000_0000).0==-1.0`；若把 `SIN_LUT[128]` 改为 0，则断言 `sin_cos_lut(0x8000_0000).0.abs() < 1e-7`；对 100,000 个均匀 `turns`（SplitMix64 生成）断言 `-1.0 - 2e-6 <= s,c <= 1.0 + 2e-6`、最大绝对误差 `< 3e-6`、`|s²+c²-1|<2e-6`。 |
| T-13 | `fast_exp2_ln_edge_and_near_one` | `fast_exp2(127.99999)` 为有限且 `< f32::MAX`；`fast_exp2(-126.0)==MIN_POSITIVE`、`fast_exp2(-126.0001)` 为次正规且 `>0`、`fast_exp2(-149.9)>0`、`fast_exp2(-150.0)==0.0`、`fast_exp2(-150.1)==0.0`；在 10,000 个随机 `x∈[-149.9,127.99]` 断言相对误差 `<1e-4`（对次正规用绝对误差 ≤1 ulp 次正规）；`fast_ln(1.0)==0.0`、`fast_ln(1.0+eps)` 对 `eps∈{2^-20,2^-16,2^-12,1e-4}` 断言绝对误差 `≤1e-6`（近 1 用绝对误差）；`fast_ln(f32::MAX)` 有限且误差 `<1e-4`；对 50,000 个随机正 f32（含次正规）断言 `fast_ln(fast_exp2(y))≈y` 容差按绝对值/相对值分段；断言对同一输入重复调用位模式一致。 |
| T-14 | `isqrt_u64_random_and_near_squares` | 用 SplitMix64 生成 100,000 个随机 `u64` 及 `r∈[1,2^32-1]` 的 `r²-1, r², r²+1`（u128 校验避免溢出）；断言 `r=isqrt_u64(n)` 满足 `u128(r)*u128(r) <= n < u128(r+1)*u128(r+1)`；对 `r²-1` 断言 `isqrt==r-1`，对 `r²` 断言 `==r`，对 `r²+1` 断言 `==r`；断言 `isqrt_u64(u64::MAX)==u32::MAX`。 |
| T-15 | `system_id_contract_table_and_order_key_contract` | 内置 `CONTRACTS-R0.md:186-258` 的 63 个核心 `(raw, name)` 表（不含 MOD 动态区）：断言 `SystemId::ALL.len()==63`（或含 MOD 占位 64，按最终决定）、`ALL[i].raw()==table[i].0`、`ALL[i].name()==table[i].1`、`BTreeSet` 唯一、`is_known` 对保留区 `0x0005..0x000F` 等为 false、`from_raw(0).is_known()==false`、`from_raw(0x8000)` 在无 Mod 分配时 false/或保留规则；`OrderKey` 断言字段布局与 `(tick, phase, priority, id)` 顺序（`size_of` 写入断言）、10,000 个随机键排序严格递增且与去重集合等长；`Phase` 枚举 8 阶段判别值顺序固定。 |

### 3.3 基准缺失

`game/` 下无 `benches/`、无 criterion/divan 配置、无任何基准结果文件（`git show --stat 393da1a` 共 60 文件均为源码/docs/CI/示例，无 bench）。`IMPLEMENTATION_PHASE_PLAN.md:12` 把 `cargo bench` 列为质量门；`docs/DEV_STANDARDS.md:181-183` 要求热路径改动附基准对比；`docs/TESTING.md:28` T7 层与 `PERF_BUDGET.md` 讲微基准（criterion 0.8.2 / divan）。I0 虽只要求 `cargo check/test`（`IMPLEMENTATION_PHASE_PLAN.md:19`），但 `wb_core` 的 `SlotMap`、`derive_seed/stream`、`PCG32/SplitMix64`、`Q12 mul/div/sqrt`、`StateHasher`、`sin_cos_lut/fast_exp2/fast_ln` 都是后续所有 crate 的热路径基础件；无基线则 I1 起无法判断退化。建议 I0 收尾/I1 前补：

1. `benches/rng.rs`：`pcg32_next_u32`（1e8 次）、`splitmix64_next_u64`、`derive_seed`/`stream`（1e7 次）——对照 `PERF_BUDGET.md` EV-P13（PCG32 1.12 ns/u32、xoshiro 0.96 ns）与结论 6（SplitMix64 流派生约 2–3 ns `[推断]`）。
2. `benches/hash.rs`：`fnv1a_64` / `statehasher_write_bytes` 5 MiB（对照 EV-P14 5.52 ms 逐字节 FNV-1a 陷阱）、`wyhash_light`、`hash_u64_slice`、`mix64`。
3. `benches/slotmap.rs`：插入/删除/复用/遍历 1e6 槽；记录 `iter` 顺序与 `clear` 后重建成本，给出内存高水位数据。
4. `benches/q12.rs`：`mul/div/checked_div/sqrt/lerp` 1e7 次（固定随机数组），验证 `i128` 中间量成本。
5. `benches/math.rs`：`sin_cos_lut`、`fast_exp2`、`fast_ln`、`isqrt_u64` 1e6–1e7 次；用于 I1 世界生成/光照是否可接受的量级依据。
6. 结果按 `docs/TESTING.md:28` T7/`PERF_BUDGET.md` 口径写入 `game/reports/bench/` 或文档，并标状态戳；不要写成验收阈值。若担心 I0 零第三方依赖约束，可先用自写 `#[bench]` 不可行（nightly）→ 用 `std::time::Instant` 的 `examples/bench_core.rs` 或 `benches/` + 评审引入 criterion（dev-dependency 不进发布二进制，仍算第三方依赖需评审记录）。至少在 I1 前确定方案。

---

## 4. 风险 / 缺陷与 API 易误用点

### 4.1 安全 / panic / 溢出

- **unsafe**：无。全部 crate `#![forbid(unsafe_code)]` + workspace lint；实测 `grep` 仅属性和一处注释。
- **unwrap/expect/panic**：`wb_core` 非测试代码无 `unwrap/expect/panic!/unreachable!`（`SlotMap` 索引前有检查；`remove` 的 `self.slots[index]` 在 `matches!` 之后；`Q12` 常量除/移位有界；`math` 无非零除法；`hash` 无索引）。测试代码大量 `unwrap` 属允许。
- **整数溢出（release wrap vs debug panic）**：
  - `wb_core` 非测试代码凡可能溢出的整数运算均显式 `wrapping_*`/`saturating_*`/`i128` 或经范围证明（`ids::next` wrapping，`SlotMap::bump_generation` wrapping，`rng` 状态/混合 wrapping，`hash` wrapping，`Q12` saturate/i128，`isqrt` 上界分析安全，`time` saturating，`Micros::to_ticks_floor` 除常量 100_000 非零）。**未发现 debug/release 行为分叉**。
  - `math.rs` 浮点：`fast_exp2` 中 `let exp = n as i32` 仅在 `x∈(-150,128)` 时到达；`exp+127`/`exp+253` 位构造范围安全；`fast_ln` 指数 `bits>>23` 有限；无 `debug_assert` 但逻辑覆盖。
  - `core::mem::size_of::<Q12>()==4` 等布局仅在测试断言；可接受。
- **API 易误用点**：
  1. `Q12::div` / `/` 除零**不 panic**，按符号饱和到 `MAX/MIN/ZERO`（`:182-194`）；不读文档的调用方可能把 `x/0` 当错误结果继续计算 → 需要检测必须用 `checked_div`。建议在文档/规范中把“除零饱和”列为显式约定（已有 `:15`），并考虑为 `checked_div` 提供 `Result<Q12, CoreError>` 包装或 `DivisionByZero` 错误码。
  2. `Q12::clamp(min,max)` 未断言 `min<=max`；传反会静默返回不确定侧。
  3. `Q12::from_f32(NaN)→0`、`from_f32(±inf)→±MAX`、`sqrt(负)=0` 均静默（文档已写），加载校验应使用 `try_from_int`/范围检查而非依赖饱和。
  4. `SlotMap::get/remove` 用 `SlotKey` 跨表可能“偶合命中”（同索引同世代），测试与文档已声明；`SlotKey` 不应跨界/不应入档（R0 ID-03）。
  5. `SlotMap::below(0)==0`、`chance_permille` > 1000 恒真：静默默认值可能掩盖调用方传错参数（如 `below(count as u32)` 当 count=0 时返回 0 而非错误）；文档已写，建议上层参数校验。
  6. `derive_seed` 6 参数顺序（tick 在 entity 前）与契约 5 参数相反，迁移时最易接错；应一次性按契约签名重构，禁止保留两套并行。
  7. `Pcg32` 无 `from_state` 却被文档称为“可入档”；`SplitMix64::new(state)` 恢复是靠“构造器恰好直接存 state”的隐式约定，建议文档明确或加 `from_state` 别名。
  8. `StateHasher` 的拼接歧义（`write_u32(1);write_u32(2)` == `write_u64(1|2<<32)`；字节串 `"ab"` 与 `write_u16` 同理）是设计特性，但下游若混合长度字段/域未写标签会出现哈希碰撞；建议在 `wb_api`/`wb_save` 规范强制每段先写字段标签/长度。
  9. `OrderKey` 最后一级 `entity` 允许 `EntityId::NONE(0)`（测试用了 `from_raw(0)`），若同一 `(phase,priority,sub)` 出现两个 `NONE` 键将产生真正平局；文档声称“任意两个不同键不会比较相等”，但两个不同构造若字段全同则本来相等——真正的风险是调用方使用 `NONE`/0 作为实体兜底时不再唯一。建议文档要求第 4 级必须非零（并 `debug_assert!(!entity.is_none())`），或明确全局键可用 0 但需加唯一 `seq/sub`。
  10. `SystemId::is_known` 只认 1..=53，未来使用 `from_raw` 构造保留/Mod 号会被判未知；对齐后按区间语义修正。
  11. `SlotMap::insert` 返回 `Result` 但仅容量耗尽失败；热路径 `.unwrap()` 会引入不必要 panic 路径（I1 起若热路径插入应预分配并处理 Err/用 `expect` 仅初始化期）。
  12. `SlotMap::capacity()` 名实不符（见 2.1）。

### 4.2 文档与实现不符汇总（除已列 P0/P1）

- `fixed.rs:128` `to_f32` “精确无额外舍入” 对大数不成立（`Q12::MAX.to_f32()==524288.0`）。
- `docs/DEV_STANDARDS.md:149-150` 要求的 Q12 `checked_mul`/`saturating_*`/`from_f64_checked` 未实现。
- `docs/DEV_STANDARDS.md:153` “sin/cos 1024 项 Q12 表 + 线性插值” vs `math.rs` 256 项 f32 表 + 二阶 Taylor（无 Q12 版）。
- `math.rs:37` “SIN_LUT 各项为正确舍入到最近 f32” 对 index 128（1.2246469e-16 而非 0）不严格成立。
- `math.rs:406` `fast_ln` “正有限数实测相对误差约 1.3e-7” 未限定远离 1 的区域；近 1 应看绝对误差。
- `hash.rs:9` `StateHasher 用于 world_hash / StateHash` vs `DEV_STANDARDS.md:159` `world_hash` 用 blake3、禁止 FNV-1a 逐字节校验；`CONTRACTS-R0.md:371` 要求 blake3 包装。
- `crates/wb_api/src/lib.rs:13` 等占位文档称“类型清单待 CONTRACTS-R0 冻结后填充”，而 R0 已冻结 22 类（`CONTRACTS-R0.md:403-428`）；I1-wbapi 应直接按 R0 TYPE-01…22 落地而非另起名（`Command`/`Intent` 等部分旧称与 R0 `CommandBatch`/`Intent`/`Issuer` 不完全同名，需映射）。
- `README.md:75` 称 `rust-toolchain.toml` “固定 stable”，实为未钉死版本；`DEV_STANDARDS.md:28` 自认待改。
- `docs/DEV_STANDARDS.md:117` 写 `TICKS_PER_YEAR = 400`，代码为 `TimeConsts::YEAR_TICKS`（命名差异）。
- `docs/DEV_STANDARDS.md:132-135` 写“RNG 状态、累计计数器与 salt 游标是权威状态：入存档”，与 `CONTRACTS-R0.md:354-358` “salt 是固定标签，不是计数器；删除各系统 salt 计数器入档（C-09）”冲突；game docs 需更新以 R0 为准。
- `docs/ARCHITECTURE.md:86` unsafe grep 门禁命令假阳性（实测命中 5 行，包括 `forbid(unsafe_code)` 与注释）。
- `docs/I0_REPORT.md:92-94` 记录修复过 clippy/测试错误，与现状一致（无残留）。

### 4.3 依赖合规

- 零第三方依赖：`Cargo.toml` 成员均无外部依赖，`Cargo.lock` 仅 10 个 workspace 包（版本 4），`cargo tree --workspace -e normal` 仅工作区路径依赖；符合“I0 零第三方依赖”与 `IMPLEMENTATION_PHASE_PLAN.md:12`（后续逐个评审引入）。`wb_core` 为 `std`-only，符合 `CONTRACTS-R0.md:371` “仅 std/core（+哈希/序列化基础库）”；但契约要求的 `blake3` 包装尚未引入（P1-6，需评审后引入）。
- `Cargo.toml` 尚无 `[workspace.dependencies]`（`DEV_STANDARDS.md:54` 要求集中版本），I0 无第三方依赖故不触发；I1/I2 引入 serde/ron/proptest 时补。
- `.gitignore` 覆盖 `/target`、`.env*`、编辑器目录；`Cargo.lock` 入库；未见密钥/本机绝对路径入库（`README.md:79-82` 有本机路径说明，属环境文档，可接受；`docs/I0_REPORT.md:8-10` 记录 C 盘/E 盘环境，非机密）。

---

## 5. 问题清单（P0 / P1 / P2）

### P0（必须修复，阻塞 I1 开工）

| ID | 严重度 | 位置 | 问题 | 修复建议 |
|---|---|---|---|---|
| **P0-1** | 阻断 | `crates/wb_core/src/sys.rs:80-187`；对照 `CONTRACTS-R0.md:186-258`（C-02/2.2） | `SystemId` 53 项连续 `1..=53` 与 R0 冻结 64 行稀疏十六进制表不对齐：35 项可映射（含 6 别名）、29 项缺失（28 核心 + MOD 0x8000–0xFFFF）、18 项 game 自造未登记；`is_known` 只认 1..=53 会误判契约合法编号与 Mod 区间；`SystemId(pub u16)` 可见性、`FreqSpec`/`due`/`Stagger`（`CONTRACTS-R0.md:259-266`）缺失；测试 `sys.rs:220-230` 仅锁占位值 | 按 R0 C-02/2.2 重写 `SystemId` 常量表（64 行含 MOD 区间语义/保留区），逐项对照 R0 表写测试；补 `FreqSpec`/`Stagger`/`due()` 最小定义（或明确归 `wb_sim` 并在 R0 变更流程登记）；保留 `raw/from_raw/name/ALL`；同步重录 `rng`/`lib.rs` 向量；在 `docs/ARCHITECTURE.md`、`I0_REPORT.md`、`README` 更新状态为“已对齐 R0 v0.1” |
| **P0-2** | 阻断 | `crates/wb_core/src/rng.rs:210-242`；对照 `CONTRACTS-R0.md:341-352`（C-02/HASH-01）与 `DECISIONS-BASELINE.md:272` | `derive_seed` 6 参数（`world_seed, sys, tick, a, b, c`）与契约 5 参数（`seed: WorldSeed, sys, entity: u64, tick: Tick, salt: u64`）签名/顺序/算法均不同；`stream` 的 `tick` 为裸 `u64`、`salt` 为 `u32`（契约 `u64`；基线又写 `u16`）；无 `WorldSeed` newtype；第一步 `world_seed ^ sys` 线性混叠导致 `derive_seed(w,s,…)==derive_seed(w^d,s^d,…)`（已验证 `(135,AI)` 与 `(134,JOB)` 碰撞）；`lib.rs:48-49` 文档向量、`rng.rs:498-553` 向量均为旧算法 | 按 R0 C-02/HASH-01 重写为 5 参数冻结算法（`sys` 先 `splitmix64(sys.0+1)` 非线性域分离），`stream(seed, sys, entity: u64, tick: Tick, salt: u64)`（或按主进程统一后的 `salt_tag` 宽度并同步修订契约）；引入 `WorldSeed` newtype 或明确 `u64`；重录所有固定向量与文档示例；补 T-05/T-06 测试；在契约/INBOX 记录 salt 宽度三处不一致由主进程裁决 |
| **P0-3** | 阻断 | `crates/wb_core/src/ids.rs:16-132`；对照 `CONTRACTS-R0.md:436-439`（ID-01…ID-04）、`CONTRACTS-R0.md:371`（CRATE-01） | 契约类型与当前不一致：`PermId(pub u64)` vs `EntityId(u64)`；`Handle { pub idx: u32, pub gen: u32 }` vs `SlotKey(u64)`（且 SlotMap 无 alive 位/压实，见 P1-5）；`OrderKey { tick: Tick, phase: Phase, priority: u16, id: u64 }` vs `OrderKey { phase: u16, priority: i16, sub: u16, entity: EntityId }`；域 ID 仅 3/12；缺 `Cell/Layer/Phase` 等 CRATE-01 列项。I1-wbapi 将按 `PermId`/`OrderKey`/`Handle` 写类型 | 主进程二选一并冻结：① 以 R0 为准重命名/重排（`PermId`、`Handle`、`OrderKey` 含 `tick: Tick, phase: Phase, priority: u16, id: u64`，`Phase` 8 枚举；`SlotKey`→`Handle` 或 `pub type`），或 ② 保留 game 命名并发起 R0 修订（记录字段差异与迁移影响）。同步 `wb_core` 公开 API、测试与文档；`wb_api` I1 开工前必须拿到唯一答案 |

### P1（应在 I0 收尾 / I1 前修复）

| ID | 位置 | 问题 | 修复建议 |
|---|---|---|---|
| **P1-1** | `README.md:122`；`docs/ARCHITECTURE.md:7-8,151-160`；`crates/wb_core/src/sys.rs:10-14`；`docs/I0_REPORT.md:71,98`；`docs/GLOSSARY_LINKS.md:37` | 多处仍写 `CONTRACTS-R0.md`/`DECISIONS-BASELINE.md` 未落盘；crate 清单与 R0（14 crate 含 `wb_mod`/`wb_net`/`wb_narrative`；`wb_script` deferred 冲突登记）不一致；`wb_save→wb_world` 允许边与 game 禁止描述冲突；`wb_app` 是否允许依赖 `wb_sim`/`wb_save` 与 R0 不同 | 依据已落盘 R0 v0.1 一次性更新状态与差异表；写明 `wb_ui` 非独立 crate、`wb_mod`/`wb_net`/`wb_narrative` 计划里程碑、`wb_save` 走 `wb_api::SaveSectionProvider` 还是加 `wb_world` 边的决定 |
| **P1-2** | `rust-toolchain.toml:2`；`.github/workflows/ci.yml:18,30,42`；`docs/DEV_STANDARDS.md:28` | 工具链 `channel="stable"` 未钉版本，CI `dtolnay/rust-toolchain@stable` 覆盖仓库工具链文件，且 cargo 命令无 `--locked`；与 rustc 1.100.1 复现要求不符 | `channel = "1.100.1"`（含 `rustfmt`/`clippy` components）；CI 改为 `dtolnay/rust-toolchain@1.100.1` 或让其读取 `rust-toolchain.toml`；cargo fmt/clippy/test 加 `--locked` |
| **P1-3** | `.github/workflows/ci.yml`；`docs/ARCHITECTURE.md:72-86`；`CONTRACTS-R0.md:576`（C-04/GATE-02） | CI 仅 fmt/clippy/test，缺 crate 依赖方向门禁（R0 GATE-02 标“已激活 M0 起”）；`ARCHITECTURE.md:86` 的 unsafe grep 命令实测误报 `forbid(unsafe_code)` 与注释共 5 行；CI 未跑 `cargo tree` 禁边 | 新增 `deps` job：对 `wb_sim`/`wb_world`/`wb_path`/`wb_save`/`wb_render`/`wb_headless`/`wb_api` 断言 `cargo tree` 无禁边（bevy/winit/wgpu、wb_sim 等）；修正 unsafe 扫描正则或删除（编译期 `forbid` 已足够）；I1 起可加 `cargo test -p wb_core --doc` 独立显示 |
| **P1-4** | `crates/wb_core/src/rng.rs:143-153,411-422` | `Pcg32` 文档称 `state/increment` 可入档，但无重建构造；测试明确“由入档字段无法直接重建”；I4 存档/回放使用 `Pcg32` 时会破坏逐字节续跑 | 增加 `from_state(state: u64, increment: u64) -> Option<Self>`（校验 `increment` 奇数）与 `Debug`/字段规范；补 T-04；明确存档只存 `(state, inc)` 即可恢复（预热后） |
| **P1-5** | `crates/wb_core/src/slotmap.rs:116-121,142-166,267-281`；`CONTRACTS-R0.md:438`；`research-sim-ai-pathfinding-perf.md:248-272` | SlotMap 无 `alive` 位/无阶段 8 压实，`slots` 高水位不释放，`clear` 不释放内存；`capacity()` 返回已分配槽数，`with_capacity(8).capacity()==0`；与 R0 `Handle/Table`（清 alive+gen+1、alive<50% 压实）模型不一致 | 二选一：① 在 `wb_sim` 的 `Table<T>` 按 R0 实现 alive+free+压实/重建映射，`wb_core::SlotMap` 文档明确仅作通用 arena 且不用于热表；② 扩展 `SlotMap`：加 `compact()`/`shrink_to_fit()`、accepted `alive` 语义，修正 `capacity()` 命名与 `with_capacity` 文档；补 T-01/T-02/T-03 |
| **P1-6** | `crates/wb_core/src/hash.rs:9,104-121,188-192`；`docs/DEV_STANDARDS.md:159`；`CONTRACTS-R0.md:371,380,423`（TYPE-17） | `StateHasher` 文档声称用于 `world_hash`/`StateHash`，但 DEV_STANDARDS 规定 `world_hash` 用 `blake3`、禁止 FNV-1a 逐字节校验（EV-P14）；R0 要求 `wb_core` 提供 `blake3` 包装与 32B `StateHash`；逐字节 `StateHasher` 对 5 MB 以上大概率慢于 FNV-1a | 同步口径：`StateHasher` 仅定位小块/诊断/增量状态哈希并加 5 MB 基准；在 I3/I4 经评审引入 `blake3` 包装（`world_hash`/`StateHash` `[u8;32]`/`PartsHash`）；更新 `hash.rs` 模块文档与 DEV_STANDARDS §4.5；约定域标签写入 |
| **P1-7** | `game/` 无 `benches/`；`IMPLEMENTATION_PHASE_PLAN.md:12`；`docs/DEV_STANDARDS.md:181-183`；`PERF_BUDGET.md` EV-P13/P14 | `wb_core` 无任何微基准与基线，热路径（SlotMap/derive_seed/stream/PCG32/Q12/StateHasher/math）改动无法做 P95 退化对比 | 增加 `benches/`（或 `examples/bench_core.rs`）并基线化：RNG（EV-P13 口径）、hash/StateHasher（EV-P14 口径）、SlotMap、Q12、math；结果写入 `reports/bench/` 带状态戳；确定 criterion/divan 引入评审时间 |
| **P1-8** | `crates/wb_core/src/*.rs` 测试模块；`docs/TESTING.md:27`；`research-sim-ai-pathfinding-perf.md:743` | 无属性测试（SlotMap 世代、OrderKey 全序、stream 同键同值、Q12 代数）；无 `derive_seed` 碰撞反例/唯一性；无 `Pcg32` 恢复；`math` 边界/近 1 稀疏；`Q12` 无随机位型对拍；`sys` 无 R0 表校验 | 按 §3.2 的 T-01…T-15 补测；在 I1 引入 `proptest` 前，先用 SplitMix64 写确定性伪随机循环（不增依赖）；把 `derive_seed` 碰撞、Pcg32 恢复、`SIN_LUT[128]`/`fast_ln` 近 1 作为回归测试先失败后修复 |

### P2（记录 / 后续清理）

| ID | 位置 | 问题 | 建议 |
|---|---|---|---|
| **P2-1** | `fixed.rs:128,212-220`；`DEV_STANDARDS.md:147-153`；`math.rs:37,406` | Q12 `to_f32` “精确无额外舍入”对大数不成立（`MAX.to_f32()==524288.0`、Display 打印 524288）；缺 `checked_mul`/`saturating_*`/`from_f64_checked`；`clamp(min>max)` 未约束；DEV 写 sin/cos 1024 Q12 表 vs 实现 256 f32 表；`fast_ln` 相对误差声明未限定远离 1；`SIN_LUT[128]` 非严格 0 | 修文档与 API：补 `checked_mul`/`from_f64_checked`（或改 DEV 文档）；`clamp` 加 `debug_assert`；统一 math 口径并补近 1 绝对误差与表边界测试 |
| **P2-2** | `hash.rs:75-89,247`；`hash.rs:120-121` | `wyhash_light(b"",0)==0` 退化为哨兵 0；wyhash/hash_u64_slice/StateHasher 向量均为自研回归向量，无独立标准；`StateHasher` 无强制域分离、缺 `write_i32/i64`；FNV-1a 逐字节性能陷阱 | 文档注明哨兵/或改终混；写明“自研非标准”；增加 `write_i32/i64` 或类型包装；基准化警示 |
| **P2-3** | `ids.rs:16-132`；`slotmap.rs`；`error.rs` | ID 宏公开 tuple 字段可绕 `new(0)`（与 R0 同）；域 ID 仅 3/12；无 `IntoIterator`；`SlotKey::from_parts(_,0)` 未测；`OrderKey` 第 4 级允许 `NONE(0)` 削弱“无平局”承诺；`CoreError` 未 `#[non_exhaustive]`，3 个变体暂未使用 | 补文档/`debug_assert`；按 I1 需要补域 ID（含高水位映射）；`#[non_exhaustive]` 或明确闭集；补 `IntoIterator` |
| **P2-4** | `rng.rs:36-54,303-307` | `below(0)` 静默 0、`chance_permille(>1000)` 恒真、`fork` 不同 tag 未大样本去重；无 `SaltTag` 常量表；未实现 xoshiro（契约 CRATE-01 提及） | 文档显式化/上层校验；加 `SaltTag` 常量模块；评估是否提供 xoshiro 或明确不采用 |
| **P2-5** | `time.rs`；`docs/DEV_STANDARDS.md:117` | `TICKS_PER_YEAR` vs `TimeConsts::YEAR_TICKS` 命名差异；`DAY_TICKS=240` 与 `YEAR_TICKS=400` 非整除已注明 | 统一命名或文档同步；无需改常量 |
| **P2-6** | 提交 `393da1a`；`Cargo.toml:21-22` | 提交类型 `impl(I0)` 不在允许 Conventional Commits 集合；subject >72 字符；混入 `I0-docs` 并行任务文档，不可单独回滚；无 `Task:` 尾注；许可证 TBD 且无 LICENSE 文本 | 后续提交按 `feat|fix|docs|...(<scope>)` 拆分聚焦；补 LICENSE 或记录待裁决；`git add` 指定路径避免误纳 |
| **P2-7** | `docs/DEV_STANDARDS.md:35,132-135`；`crates/wb_api/src/lib.rs:13` 等占位 | DEV 仍写“RNG 状态/salt 游标入档”与 R0 C-09 删除 salt 计数器冲突；占位 docs 未列 R0 14 crate 差异与 `wb_ui` 说明；`wb_api` 类型名（`Command`/`SnapshotView`/`Delta`/`PublishedFrame`）与 R0 22 类（`CommandBatch`/`WorldView`/`FrameDelta`/`StateHash` 等）需映射 | 以 R0 §3.2 TYPE-01…22 为唯一清单更新 `wb_api` 文档；同步 DEV RNG 段；在 ARCHITECTURE 建“R0 差异与待裁决表” |
| **P2-8** | `Cargo.toml`；`ext-research-sim-foundations.md:473-533`（SF-20） | 无 `default-members`（大仓后建议 `wb_headless`/`wb_app` 或显式 `-p` 快检）；无 `release-sim`/`strip` 规划；`[workspace.dependencies]` 未建（零依赖时正常）；无 CI cache | I1 引入第三方依赖前补 `[workspace.dependencies]` 与依赖评审记录；加 `default-members` 或文档约定快检命令；按需加 `strip="debuginfo"` |

---

## 6. 结论与 I1 前置修复清单

**结论：I0 有条件通过。** 交付物（workspace 脚手架、占位 crate 文档、`wb_core` 9 模块、91 测试、三 job CI、docs）在“自洽性/正确性/可测试性/零依赖/无 unsafe”方面达到较高水准，可作为 I0 基线；但**契约对齐（P0-1…P0-3）是硬前置**，且 P1-1…P1-8 应在 I1 开工前或随第一个 I1 任务一并闭合。不要在未修复状态下让 `I1-wbapi`/`I1-wbworld` 引用当前 `SystemId`、`derive_seed`、`OrderKey`、`EntityId`/`SlotKey`，否则后续需全量重录金样/回放。

### 6.1 主进程动作建议（按顺序）

1. **派发 `fix-i0-contract`（阻塞 I1，预计 0.5–1 人日）**：
   - P0-1：按 `CONTRACTS-R0.md` C-02/2.2 重写 `wb_core::sys`（64 常量 + 保留区/Mod 语义 + `is_known` + `FreqSpec/Stagger/due` 或明确归属），补 R0 表对照测试；
   - P0-2：按 C-02/HASH-01 重写 `derive_seed`/`stream`（5 参数、`WorldSeed`、`Tick`、`salt` 宽度统一并请主进程裁决 `u16/u32/u64` 冲突），修复 `(world_seed, sys)` 线性混叠；重录 `rng`/`lib.rs` 向量；
   - P0-3：冻结 `PermId`/`EntityId`、`Handle`/`SlotKey`、`OrderKey` 字段与 `Phase`；若遵从 R0 则改名/改布局，若保留 game 命名则写 R0 变更请求并统一下游文档；
   - P1-4/P1-5/P1-6/P1-1/P1-2/P1-3：补 `Pcg32::from_state`、明确 SlotMap/Table 定位与 `capacity` 语义、统一 blake3/StateHasher 口径、更新文档为 R0 v0.1、钉工具链 1.100.1、补 CI deps job 与修 grep 门禁。
2. **P1-7/P1-8** 可与 I1 首任务并行（在 I1 开始前至少落 `benches/` 方案与 T-01…T-15 清单）。
3. 更新 `workspace/state/impl_tasks.csv` 与 `iteration-log.md`，打 `impl-i0` 标签前完成上述修复；在 INBOX 广播“SystemId/derive_seed/OrderKey 以 R0 为准，旧测试向量已重录”。

### 6.2 对 `I1-wbapi` 的前置输入

- **只依赖** `wb_core`（R0 CRATE-02）；按 `CONTRACTS-R0.md:403-428` TYPE-01…22 落地/映射：`FrameDelta`, `ViewSource`, `WorldView`, `PowerOp`, `PowerHandler`, `Receipt`, `RefuseReason`, `FxEvent`, `OverlayLayer`, `Tool`, `Pickable`, `DebugPanel`, `Observation`, `Intent`, `Command`/`Issuer`, `CommandBatch`, `StateHash`, `SnapshotSource`, `HookHost`/`HookId`, `SaveSectionProvider`, `EntityView`/`Cue`, `Aabb`/`Cell`/`TargetRef`；携带 `WB_API_VERSION`、`ApiVersion`；公共字段只做加法；不泄露槽位键（`Handle` 不进 API/事件/存档，R0 ID-03）。
- 先解决命名映射：当前占位 `wb_api/src/lib.rs:4-9` 列 `Command/Intent/Event/Observation/SnapshotView/Delta/PowerOp/Receipt/RefuseReason/ScriptDescriptor/ApiVersion/PublishedFrame`，R0 清单为 `CommandBatch`/`WorldView`/`FrameDelta`/`StateHash` 等；以 R0 为准并避免重复定义 `PermId`/`OrderKey`/`SystemId`（`CONTRACTS-R0.md:430` 禁止另起同名类型）。
- 若 P0-3 决定由 `wb_api` 定义 `Phase`/`Cell`/`Layer` 或复用 `wb_core`，需主进程明确 owner（R0 CRATE-01 将 `OrderKey`/`Tick`/`SystemId` 放 `wb_core`，`Cell` 在 `wb_api TYPE-22`）。

### 6.3 对 `I1-wbworld` 的前置输入

- 依赖方向：当前 `wb_world` 仅依赖 `wb_core`；R0 CRATE-05 允许 `wb_core`、`wb_api`、`wb_data`，若需要 `wb_api` 的 `PassGrid`/`Cell` 或 `wb_data` 内容表，应在 I1 任务书明确并补边（仍是单向无环）。
- 生成种子：必须使用对齐后的 `derive_seed(world_seed, SystemId::WORLDGEN, slot, Tick::ZERO, GEN_STAGE_SALT)`（槽 0–15 固定为 `MASK, DETAIL, EROSION, HYDRO_EROSION, FLOOD, FLUX, RIVERS, COAST, CLIMATE, MOIST, BIOME, TRANSITION, RESOURCE, FRESH, SITES, ROADS`，16–31 预留；`CONTRACTS-R0.md:357`），当前占位表立即失效。
- `TerrainBase` 16 B 布局/`size_of::<TerrainBase>()==16` 与 `offset_of!` 断言（C-01/INV-01）、`EcoDynamic` 暖层、`ElemChunk` 4 B/格 × 32×32 懒分配（A-02/C-01/W-02）、`flow_dir` 河网、`PassGrid` 实现；禁止 `std::fs`/Bevy。
- 哈希/指纹：若 I1 生成金样需 32B 哈希，先确认 P1-6 的 blake3 引入评审与 `wb_core` 包装位置；否则临时使用 `StateHasher` 需标注非最终 `world_hash`。
- 基准：`wb_world` 地形热层/Chunk/活跃集基准（PERF_BUDGET GAP-P18/EV 口径）在 I1 验收中回填；不要复制原型数字为验收阈值。
- 测试：补齐 `size_of/offset_of` 断言、16 B 零填充、`TerrainBase` 字段位域（`state` 位 0–1 火、位 2–3 冰为唯一权威；`flags` 不含火/冰位，D-01/A-01）、生成同种子字节一致金样、`derive_seed` 子种子槽位隔离。

---

## 7. 复核记录（只读命令与结果）

| 命令（在 `E:/新worldbox项目调查/game`） | 结果 |
|---|---|
| `git log --oneline -5` / `git show --stat 393da1a` | 单提交 `393da1a`，60 文件、+6623 行；工作树干净（`git status --short` 空） |
| `rustc --version && cargo --version` | `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| `cargo fmt --all -- --check` | exit 0（无 diff） |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | exit 0（`Finished dev profile [optimized + debuginfo]`，无警告） |
| `cargo test --workspace --offline` | 全部通过：`wb_core` 87 单元测试 + 4 文档测试（`Doc-tests wb_core`），其余 9 个占位 crate 0 测试；0 失败 |
| `cargo tree --workspace --offline -e normal` | 仅 10 个 workspace crate 路径依赖，无第三方/引擎 crate |
| 独立 Python 复算 | SplitMix64（seed 0/42/0x123456789abcdef0）、`mix64`、PCG32(42,54)/(0,0)、FNV-1a 64/128 四组、StateHasher 5 组向量、`derive_seed`/`stream` 向量全部逐位吻合；同时复现 `derive_seed` `(135,AI)` 与 `(134,JOB)` 混叠为同一值 `0x7d4e0f8e97e258cf`（`135^4 == 134^5 == 131`） |
| 文本门禁复核 | `docs/ARCHITECTURE.md:86` 的 unsafe grep 命令实测命中 5 行（`forbid(unsafe_code)`×4 + 注释×1），按原命令会 `exit 1`（假阳性） |
| 契约对照脚本 | 提取 `CONTRACTS-R0.md:186-258` 共 64 行与 `sys.rs` 53 项：可映射 35（含 6 别名）、缺失 29、game 独有 18 |

---

## 附录 A：SystemId 差异明细（供 P0-1 修复直接使用）

**A.1 契约 64 行中 game 缺失（29）**：
`POWER@0x0003`、`SCRIPT@0x0004`、`WATER@0x0011`、`AIR@0x0013`、`HEAT@0x0014`、`INTEGRATE@0x0018`、`REHYDRO@0x0019`、`COMMUNICATION@0x0021`、`HTN@0x0033`、`JOB_CLAIM@0x0034`、`CUSTODY@0x0051`、`JOB_EXEC@0x0053`、`DEFERRED@0x0054`、`VEGETATION@0x0061`、`GRAZE@0x0062`、`NEEDS@0x0063`、`FAMILY@0x0064`、`JOB_CYCLE@0x0066`、`TRADE@0x0067`、`TREATY@0x006F`、`SEASON@0x0074`、`YEAR_LEDGER@0x0075`、`MIGRATION@0x0077`、`AUTO_SAVE@0x0078`、`FACT_ARCHIVE@0x0081`、`HASH@0x0086`、`PUBLISH@0x0088`、`DIAGNOSTIC@0x008A`、`MOD(id)@0x8000–0xFFFF`。

**A.2 game 自造、R0 表未列（18）**：
`INPUT`、`AI`、`JOB`、`POLITICS`、`IGNITE`、`WIND`、`SPAWN`、`PATH_TIE`、`RUMOR`、`CONTENT_GEN`、`MARKET`、`PRICE`、`REL_DRIFT`、`REL_EDGE`、`ECON_JOB`、`ECO_SUCCESSION`、`ECO_NPP`、`RECIPE_PROD`。

**A.3 名称别名（6，修复时统一为契约名）**：
`WORLD_GEN → WORLDGEN`、`COMMAND → COMMAND_INPUT`、`ELEMENT → ELEM`、`MOVEMENT → MOVE`、`AUTO_EVO → EVO`、`SIFT → STORY_SIFT`。

**A.4 契约已登记且 game 同名（29）**：
`FIRE, WEATHER, HAZARD, CLIMATE, PERCEPTION, PLANNING, STEER, PATH, ADJUDICATE, COMBAT, ECOLOGY, SETTLEMENT, ECONOMY, REALM, DIPLOMACY, WAR, TERRITORY, CULTURE, FAITH, REALM_JOIN, TAX, RTSIM, LIFE_EVENT, EVENT, CHRONICLE, NAMING, NARRATIVE, STATS, SAVE`（注意数值全部需按 R0 十六进制重排，仅少数偶合）。
