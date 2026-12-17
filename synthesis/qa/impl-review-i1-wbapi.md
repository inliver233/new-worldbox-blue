# I1 实现审校报告：`wb_api` 纯契约类型 + `wb_core` SystemId/derive_seed/ID 对齐（task `i1-wbapi`，commit `cefa38b`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbapi`，分支 `feat/i1-wbapi`，commit `cefa38b`（`impl(I1): wb_api pure contract types + SystemId v0.2 alignment`，父 `393da1a`）。`git diff --stat main..feat/i1-wbapi`：14 文件 / +4001 −396（`wb_api/src/{lib,ids,content,view,power,ui,command}.rs`、`wb_api/tests/size_report.rs`、`wb_core/src/{sys,rng,hash,ids,lib}.rs`、`docs/I1_WBAPI_REPORT.md`）；未触碰 `slotmap/fixed/math/error/time.rs`、其他 crate、根 `Cargo.toml`、CI、既有 docs。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` —— 提交时点盘上为 **v0.2（19:14，880 行）**；审校时点盘上已为 **v0.3（19:35，156 KB，74 行 SystemId / 69 条 freq.ron 未变）**，两者均核对（v0.3 对 `FreqSpec` 的增量见 P1-1）。另参 `synthesis/qa/impl-review-i0.md`、`game/docs/{DEV_STANDARDS,TESTING,ARCHITECTURE}.md`、`docs/I1_WBAPI_REPORT.md`、`synthesis/qa/impl-review-i1-wbworld.md`。
> 审校方式：只读审查全部源码/测试/报告与全量 diff；在 worktree 内独立运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --offline -- -D warnings`、`cargo test --workspace --offline`；另用独立 Python 复算 `derive_seed`/`stream`/`due` 向量，独立编译探针复核全部 `size_of`；核对并行分支。未修改 game 仓库任何文件、未做 git 写操作（复核后 worktree `git status --short` 为空）。
> 环境：`rustc 1.100.1 (20ddd0171 2026-11-25)`；`CARGO_TARGET_DIR=E:\rust\target-review-wbapi`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 实现质量高、范围克制（只改任务指定的 5 个 `wb_core` 文件与 `wb_api`，未越界；`wb_core` 其他模块与 `Cargo.toml`/CI 未动）。**73 个核心 `SystemId`、69 条 `DEFAULT_FREQ_SPECS`、`due` 公式、`derive_seed`/`stream` 算法、`Pcg32::from_state`、`PermId`/域 ID/`Handle`/`OrderKey`、`wb_api` TYPE-01..22/32/33 均已逐项对齐 R0 v0.2**；`fmt`/`clippy -D warnings`/`test --workspace` 全绿（`wb_core` 102 单测＋4 doctest、`wb_api` 12 单测＋1 集成测试）；独立 Python 复算与独立 Rust 尺寸探针逐项吻合。**无 P0。** 需处理 2 条 P1：① 盘上权威已更新为 **R0 v0.3**，其 §2.3 给 `FreqSpec` 新增 `sym: &'static str` 与 `enabled: bool`（`EVO`/`INTEGRATE` 显式 `false`），实现仍为 v0.2 的 6 字段结构；② `Cell`/`ChunkCoord` 的派生 `Ord` 是 **x 优先（列主序）**，与 R0 `SYS-008E` 的 `cell_rowmajor` 及 `ID-04` “格子按行列”不一致，且 `visible_chunks` 文档写 `(y, x)` 与实际 `Ord` 自相矛盾。另 14 条 P2（u64 域 ID 与 `owner: u32` 宽度口径、`SCRIPT.phase()`、`SlotKey`↔`Handle`、`OrderKey` 公开字段绕过、文档/注册表同步、占位类型等）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. `SystemId`/`FreqSpec`/`due` 对照 R0 | 8.5 | v0.2 73 行＋69 条逐项吻合；v0.3 `FreqSpec` 增 `sym/enabled` 未跟（P1-1）；`SCRIPT.phase()` 取 `None`（P2-2）。 |
| 2. `derive_seed`/`stream`/`Pcg32::from_state` | 10.0 | 5 参数/顺序/类型（`salt u64`）/算法与 C-02/HASH-01 逐字一致；无 `seed^sys` 残留；混叠反例＋1,752 组唯一性＋恢复往返测试齐备。 |
| 3. ID/句柄/排序键 | 8.5 | `PermId`/12 域 ID/`Handle{idx,r#gen}` 8 B/`OrderKey` 分序与拒 0 均对齐；`Cell`/`ChunkCoord` `Ord` 方向为列主序（P1-2）。 |
| 4. `wb_api` 类型与尺寸 | 9.0 | TYPE-01..22、32、33 逐字段吻合；64 个公共类型计数属实；独立探针 57 项尺寸与报告 §5 逐项一致；P2-6..9 为注册/占位项。 |
| 5. `StateHasher`/`Digest32` 与 `lib.rs` | 9.0 | P1-6 口径闭合诚实（文档边界＋对象安全占位 trait）；兼容风险低；`Digest32` 未登记 R0（P2-6）；`lib.rs` 最小编辑合理。 |
| 6. 测试质量与 open | 8.5 | 契约逐行表/反例/唯一性/固定向量可信（独立复算通过）；无 `proptest`/位翻转统计（O-20 可接受）；open 20 项分类见 §6。 |
| 7. 文档/报告与可合并性 | 8.0 | 报告诚实、open 完整；仅与 `fix/i0-contract` 在 `crates/wb_core/src/lib.rs` 重叠（§7）；合并后需更新 `ARCHITECTURE.md` 计数。 |
| **总评** | **8.8 / 10** | 可合并；P1-1/P1-2 为小改（预计 <0.5 h），建议合并前或合并后立即补丁，并由主进程在 `wb_data`/`wb_path`/`wb_sim` 消费前落定。 |

---

## 1. `SystemId` 对照（检查项 1）— **PASS（附 P1-1 v0.3 漂移）**

### 1.1 73 个核心常量逐行核对（`wb_core/src/sys.rs:334-488`）
以脚本解析 R0 v0.3 §2.2 表（`CONTRACTS-R0.md:194-267`）与实现宏 `system_ids!`/测试 `CONTRACT_TABLE`（`sys.rs:671-763`）＋人工逐行比对：

- **73 行数量、十六进制、常量名、归属阶段、默认周期、预算键全部一致**（编号 0x0001/2/3/4、0x0010–0x0019、0x0020/21、0x0030–0x0034、0x0040、0x0050–0x0054、0x0060–0x0078、0x0080–0x008A、0x008B–0x0094，无缺号/重号/自造项）。
- **v0.2 新增 10 项**（0x008B–0x0094）逐项齐全且 phase/period/stagger/budget 正确：`WIND`(Env,8,Hash 0x57494E44,`BUD-ENV-A`, `sys.rs:468-469`/`:517-524`)、`IGNITE`(Cycle,40,IdMod,`BUD-CYC`)、`SPAWN`(Move,0/事件驱动,`BUD-MOVE`)、`PATH_TIE`(Planning,1,None,`BUD-PATH`)、`RUMOR`(Cycle,10,Hash 0x52554D52)、`CONTENT_GEN`(None,0,`BUD-GEN`)、`DOOM`(Cycle,40,IdMod)、`RELATION`(Cycle,40,IdMod)、`MOOD`(Cycle,8,IdMod)、`REPRO`(Cycle,40,IdMod)。`IGNITE` 的 `freq.ron` 变体为 `IdMod`（`R0:411`），与代码一致。
- **`COMBAT`+`WAR` 拆分**：`COMBAT=0x0052` 阶段 `Move`（`sys.rs:389`），`WAR=0x006B` 阶段 `Cycle`（`sys.rs:418`）；无 `BATTLE` 常量；测试 `battle_is_split_into_combat_and_war`（`:861-868`）锁定。
- **`SCRIPT` 保留未启用**：常量 `0x0004`、`budget_key()=="BUD-SCRIPT"`（`:342`）；不在 `DEFAULT_FREQ_SPECS`，列入 `FREQ_EXCEPTIONS`（`:768`）；`wb_script` crate 未创建（工作区成员未动）；`wb_api` 仅保留 `Observation`/`Intent`/`HookHost`/`HookId` 端口（`command.rs:160-271`），符合 I-01 裁决 B / `C-04/GATE-13`。
- **`Phase`**（`sys.rs:36-105`）：8 变体判别值 `1..=8`、`ALL` 升序、`from_u8(0/9..=255)->None`、`size_of==1`；无 `Publish` 第 9 阶段（`Publish` 作为 `SystemId::PUBLISH` 归阶段 8，`sys.rs:463`），与 §2.1“8 阶段＋Publish I/O 子步”一致。
- **Mod 区间 `0x8000..=0xFFFF`**（`sys.rs:26,289-305`）：`is_mod = raw >= 0x8000`；`name()=="MOD"`；`is_valid()==true`；`is_known()==is_core()==false`；`is_reserved()` 排除 0、核心与 Mod 区间（覆盖 R0 列出的 `0x0005–0x000F…0x0095–0x009F` 以及 0x00A0–0x7FFF 未分配核心区间）；`0x0000` 既非 core/mod/reserved 且 `is_valid()==false`。测试 `reserved_mod_and_unknown_ranges`（`:870-901`）覆盖。备注：`0x00A0–0x7FFF` 判为 reserved 是对“核心占 0x0001..=0x7FFF、保留区仅列到 0x009F”的合理封装，建议注释一句以免误读（并入 P2-2）。

### 1.2 `DEFAULT_FREQ_SPECS` 与 `due`（`sys.rs:490-662`,`:172-191`）
- 逐条比对 R0 §2.3 `freq.ron`（69 条）：**条目数 69、顺序、`(sys, variant, period, stagger, phase_in_step, budget_key)` 全部一致**；62 个周期系统＋7 条多档 variant（AIR v1、HEAT v1、WEATHER v1、PERCEPTION v1/v2、STEER v1、STORY_SIFT v1）正确；例外 11 项一致（`FREQ_EXCEPTIONS` `:766-778`）。`str` 常量哈希无误：0x494E5445=`INTE`、0x57494E44=`WIND`、0x50455243=`PERC`、0x434F4D4D=`COMM`、0x53544545=`STEE`、0x48544E00=`HTN\0`、0x52545349=`RTSI`、0x45564F00=`EVO\0`、0x4D494752=`MIGR`、0x52554D52=`RUMR`。
- **`due()` 公式**（`sys.rs:178-191`）：`p<=1 → true`；`None→0`；`IdMod→entity%p`；`Hash(s)→mix64(seed ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(s)) % p`；`tick.0 % p == off`——与 R0 v0.2/v0.3 §2.3 伪代码（`R0:330-339`）**逐字一致**。**注意**：R0 v0.2/v0.3 的 `due` 签名不含 `sys`（`sys` 只进入 §2.4 `derive_seed`/`stream`），任务书所写 `hash(seed, sys, stable_id) % period` 并非 v0.3 契约口径；实现按权威 §2.3 实现，正确。
- **无 `seed^sys` 残留**：`grep -rn "seed.*\^.*sys\|world_seed \^" crates/wb_core/src crates/wb_api/src` 仅命中文档/反例测试注释；`rng.rs:282` 为契约的 `seed.0 ^ splitmix64(sys.0 as u64 + 1)`。

### 1.3 v0.3（19:35 盘上）相对 v0.2 的差异 → **P1-1**
- R0 v0.3 §2.3（`R0:317-326`、`R0-DEC-19` `:893`）为 `FreqSpec` **新增** `pub sym: &'static str`（与 freq.ron `sym` 一致，仅校验/遥测）与 `pub enabled: bool`（缺省 true；**`EVO`(0x0076) 与 `INTEGRATE`(0x0018) 显式 `enabled: false`**，见 `R0:207,244,364,409`）。实现（`sys.rs:131-145`）仍为 6 字段（`sys, variant, period, stagger, phase_in_step, budget_key`），`DEFAULT_FREQ_SPECS` 无 `sym`/`enabled`。提交时点（19:30）盘上确为 v0.2（19:14），报告 O-01 已声明“若 v0.2 再变须重跑核对”，属**可预期的契约增量不是实现错误**；但审校时点权威已为 v0.3，应作为 P1 立即补齐（改动小：加 2 字段＋`spec()` 增参＋69 条填 `sym`/`enabled`＋逐行测试断言 `sym == sys.name()` 且仅 EVO/INTEGRATE 为 false＋`FreqSpec` 尺寸 32→56 更新 `size_report.rs:40` 与报告 §5）。`SystemId` 数值/阶段/周期/预算键在 v0.3 未变。

---

## 2. `derive_seed` / `stream`（检查项 2）— **PASS**

- **签名/顺序/类型**（`rng.rs:275-303`）：`pub const fn derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64`；`pub const fn stream(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> RngStream`；`salt` 统一为 `u64`（不再有 u16/u32 分歧）；`pub type Rng = RngStream`（`rng.rs:52`）；`WorldSeed(pub u64)`（`:30-49`）；`RngStream::from_seed(derive_seed(...))` 初始状态即 `derive_seed`。与 R0 §2.4 C-02/HASH-01（`R0:441-449`）逐字一致。
- **算法**（`rng.rs:282-285`）：`z = seed.0 ^ splitmix64(sys.0 as u64 + 1)`；`z = splitmix64(z ^ entity*0x9E37_79B9_7F4A_7C15)`；`z = splitmix64(z ^ tick*0xBF58_476D_1CE4_E5B9)`；`splitmix64(z ^ salt*0x94D0_49BB_1331_11EB)`，其中 `splitmix64` 映射为 `hash::mix64`（`:245-251`，无 GAMMA 加法；与 `SplitMix64` 输出函数相同）。**独立 Python 复算逐位吻合**：`(135, PLANNING, 7, 400, 0)=0x801db9a0719b851d`、`(0,0,0,0,0)=0x683b5fc0ca803dc3`、`(135, FIRE, 0, 0, 0)=0x7a23aedabeca6411`、`(135, raw4, 400, 7, 0)=0x85322c2edb2212af`、`(134, raw5, 400, 7, 0)=0xfc006fea6dcb7b61`；`stream(135, PLANNING, 1001, 42, 3).state()=0x23ebc2ab2b806486`，前 3 个 `next_u64=0x983398b519c737fe/0xc0dac4df8c4bcfb8/0x0cc142cebc18640a`；`salt=4` 首输出 `0xc5c7632350ef21e5`——全部一致。
- **混叠测试**（`rng.rs:648-673`）：旧 I0 的 `AI=4`/`JOB=5` 已按 v0.2 移除（`0x0004` 现为 `SCRIPT`、`0x0005` 为保留区），测试以 `from_raw(4)`/`from_raw(5)` 等价复现：`(135, raw4)` 与 `(134, raw5)` 不再相等并锁定两个向量；另对 64 个 `d` 断言 `(seed^d, sys^d)` 不同。测试正确、注释说明清楚。
- **唯一性/salt**：`derive_seed_is_unique_across_systems_keys`（`:676-696`）73×3×2×2×2＝1,752 组无碰撞；`stream` 测试覆盖 `salt` 高位 `1<<40` 不同（`:725-735`）；`fork` 1 万 tag 无碰撞（`:776-796`）。
- **`Pcg32::from_state`**（`rng.rs:180-190`）：`pub const fn from_state(state: u64, increment: u64) -> Option<Self>`，拒绝偶数/0 增量，不执行预热；测试 `pcg32_from_state_restores_archive_stream`（`:484-520`）覆盖 0/1/7/100 步后重建 16 输出逐位一致及非法增量。**P1-4 闭合**。
- 备注（O-02）：若主进程意图的 `splitmix64` 是“含 GAMMA 的状态步进版”，需重录全部向量；审校认为无状态终混是契约伪代码 `splitmix64(x)`（单参）的自然读法，且 `fix/i0-contract` 的 `DEV_STANDARDS.md:134` 亦写“先以 `splitmix64(sys.0 as u64 + 1)` 做非线性域分离”；建议主进程在 O-02 一次性确认并写入 R0 脚注（P2-12）。

---

## 3. ID / Handle / OrderKey（检查项 3）— **PARTIAL（P1-2；其余 PASS）**

- **`PermId`**（`wb_core/src/ids.rs:85-91`）：`pub struct PermId(pub u64)`，`NONE=0`，`new(0)->Err(CoreError::InvalidArgument)`，`next()` 回绕跳过 0；`EntityId` 为别名（`:93-94`）；`wb_api::ids` 原样 re-export 15 个 ID（含 `AgentId`、`EntityId` 别名），不另起同名类型（`wb_api/src/ids.rs:13-16`）。
- **12 域包装**（`ids.rs:96-215`）：`PersonId(AgentId)`、`ItemId`、`JobId`、`BuildId`、`EventId`、`SettlementId`、`RealmId`、`MotionId`、`HazardId`、`WeatherId`、`NarrativeId`、`ModId` 全为 `u64` newtype（0 保留、单调 `next` 跳过 0）；`AgentId` 为 `PersonId` 内层（C-03/ID-02 的 `PersonId(AgentId)`）。`SettlementId/RealmId` 由 I0 的 `u32` 改 `u64`（破坏性但当前无外部使用者；报告 O-05 已披露）。
- **`Handle`**（`ids.rs:222-242`）：`pub struct Handle { pub idx: u32, pub r#gen: u32 }`，编译期 `size_of::<Handle>() == 8`（`:242`）＋测试；`r#gen` 为 edition 2024 保留字 `gen` 的原始标识符写法，字段名仍为 `gen`，理由与 R0 `ID-03`（`R0:582`）的映射已在 `:226-230` 与报告 O-03 说明，合理（建议 R0 文字注明 `r#gen` 写法）。`wb_api` 不暴露 `Handle`（`wb_api/src/ids.rs:5-6,13-16` 未导出），符合 ID-03“绝不进 API”。`wb_core::lib.rs:80-82` 根 re-export 含 `Handle`，供内部使用。
- **`OrderKey`**（`ids.rs:244-291`）：字段与顺序 `tick: Tick, phase: Phase, priority: u16, id: u64`，派生 `Ord` 按声明序比较（`tick→phase→priority→id`），与 `R0:583` 一致；`new`/`with_id` 拒绝 `id==0`（`CoreError::InvalidArgument`）；10,000 随机键全序测试（`:428-454`）。**注意**（P2-4）：字段按 R0 必须 `pub`，故 `OrderKey { id: 0, .. }` 结构体字面量可绕过校验（`is_valid()` 仅事后检查）；建议文档写明“必须经 `new`/构造器创建”，并在消费端（`wb_sim`）以 `debug_assert!(key.is_valid())` 兜底。
- **`Cell`/`Layer`/`Aabb`/`TargetRef`**（`wb_api/src/ids.rs:77-205`）：`Cell{x:u16,y:u16,layer:u8}` 6 B/align 2；`Layer{Ground=0,Sky=1,Cave=2}` 占位；`TargetRef` 10 变体逐字一致（`Cell, Person, Agent, Item, Job, Build, Settlement, Realm, Hazard, Faith`）。
- **P1-2（`Cell`/`ChunkCoord` `Ord` 方向）**：`Cell` 派生 `Ord` 按字段序 `(x, y, layer)` 即 **x 优先/列主序**（`wb_api/src/ids.rs:115-143`；测试 `wb_api/src/lib.rs:318-320` 断言 `(1,0)<(1,1)<(2,0)` 即列主序）；`ChunkCoord` 同样 `(x, y)`（`ids.rs:148-162`）。而 R0 `C-02/SYS-008E` 冻结平局全序 `(f_cost, h_cost, cell_rowmajor, perm_id)`（`R0:261`，`cell_rowmajor`＝y 优先），`C-03/ID-04` 写“格子按行列”（`R0:583`）；且 `view.rs:226` 注释写“按 `(y, x)` 升序”。三者矛盾。当前无跨 crate 使用者，应趁合并前改为行主序自定义 `Ord`（或移除 `Ord` 并提供 `rowmajor_key()`），并修正测试/注释；否则 `wb_path`/`wb_sim` 若依赖 `Cell::Ord` 会与契约/文档的 row-major 语义分叉。

---

## 4. `wb_api` 类型、边界与尺寸（检查项 4）— **PASS**

### 4.1 TYPE 覆盖对照（R0 v0.3 `R0:525-573`）

| R0 行 | 实现位置 | 结论 |
|---|---|---|
| TYPE-01 `FrameDelta` | `view.rs:54-75` | 8 字段逐字一致（`epoch,seq,prev_seq,from_tick,to_tick,dirty_chunks,entity_changes,fx`） |
| TYPE-02 `ViewSource` | `view.rs:77-89` | `snapshot(&self,Tick)->Arc<dyn WorldView>`、`frame_delta(&self,u64)->Option<FrameDelta>`、`epoch(&self)->u64`；`Arc<WorldView>`→`Arc<dyn WorldView>` 为 Rust 必需（O-12 已记） |
| TYPE-03 `WorldView` | `view.rs:202-228` | `tile/entity(id,kind)/in_rect/in_radius/settlement_summary/visible_chunks` 齐；`Send+Sync`；分页游标 open（`Vec` 返回，升序约定写在文档） |
| TYPE-04 `PowerOp`/`Aim` | `power.rs:11-46` | 7 字段逐字一致；`Aim::{Point,Drag{to}}` |
| TYPE-05 `PowerHandler` | `power.rs:136-157` | `preview/resolve/apply` 齐；`&WorldView`→`&dyn WorldView`；`apply(...,tick)` 参数 v0.2 为 `...`，占位已注 O-12 |
| TYPE-06 `Receipt` | `power.rs:89-114` | `Applied{effects,affected,hazard,weather,stale}`/`Refused{reason}`/`Duplicate(u64)`/`Undone(Tick)` 逐字一致 |
| TYPE-07 `RefuseReason` | `power.rs:48-80` | 封闭枚举 12 变体逐字一致（无 `#[non_exhaustive]`，正确） |
| TYPE-08 `FxEvent` | `ui.rs:18-35` | 6 字段逐字一致；`FxKind(u16)` 占位 |
| TYPE-09 `OverlayLayer` | `ui.rs:37-133` | `id,z,blend,data` 逐字一致；`OverlayId` 8 类（英文变体名/判别值占位 O-10） |
| TYPE-10 `Tool` | `ui.rs:135-174` | `kind,cursor,radius,preview,enabled`；`ToolKind` 5 项＋`non_exhaustive` |
| TYPE-11 `Pickable` | `ui.rs:176-196` | `target:PickTarget{Cell,Entity,Overlay},bounds:Aabb,priority:u8` |
| TYPE-12 `DebugPanel` | `ui.rs:198-230` | `id,title,rows,visible`；`rows: Vec<DebugRow>` 替代 `SmallVec`（O-11，字段名不变） |
| TYPE-13 `Observation` | `command.rs:160-177` | 5 字段齐；`cues/events` 用 `Vec`（O-11） |
| TYPE-14 `Intent`/`IntentKind` | `command.rs:95-158` | 5 字段逐字一致；9 白名单变体顺序＝`kind_rank`（`repr(u8)`，测试覆盖） |
| TYPE-15 `Command`/`Issuer` | `command.rs:19-61` | `seq,commit_tick,issuer,kind`；`Issuer` 5 变体逐字一致；`CommandKind` 仅 `Power(PowerOp)`＋`non_exhaustive`（O-15，当前无其他动作定义） |
| TYPE-16 `CommandBatch`/`BatchHeader` | `command.rs:63-93` | 字段逐字一致；`world_id: WorldId(u128)`、`data_hash:[u8;32]` |
| TYPE-17 `StateHash`/`PartsHash` | `command.rs:273-345` | `tick,world_hash:[u8;32],parts`；8 部件（terrain/roster/items/jobs/realms/weather/elements/events）＋`first_diff`；部件名占位 O-10 |
| TYPE-18 `SnapshotSource` | `command.rs:364-374` | `encode_snapshot/content_hash/rule_hash` 逐字一致 |
| TYPE-19 `HookHost`/`HookId` | `command.rs:179-271` | `emit_intent/emit_command/rng(u32)->Rng` 逐字一致；`HookId` H01–H19（语义未登记 O-10） |
| TYPE-20 `SaveSectionProvider` | `command.rs:347-387` | `write_sections(&self,Tick,&mut dyn SectionWriter)`；`read_section(&mut self,id,payload)` 占位（O-12）；`SaveError` 占位结构体 |
| TYPE-21 `EntityView`/`Cue` | `view.rs:139-182` | `id,kind,pos,hp_q,flags`；`kind,source,cell,strength_q` 逐字一致 |
| TYPE-22 `Aabb`/`Cell`/`TargetRef` | `ids.rs:111-205` | 一致（`Aabb` 字段/坐标制占位 O-10） |
| TYPE-32 `Change` | `view.rs:14-30` | `{Upsert,Remove,Terrain,Owner}`＋`non_exhaustive` |
| TYPE-33 `ChunkDelta`/`EntityDelta` | `view.rs:32-52` | 占位字段 `{coord,change}`/`{id,change}`，O-10 |
| ID-01..06 | `wb_core::ids`＋`wb_api::ids` | 见 §3；`Cell` 在 `wb_api`，`PermId`/域 ID/`Handle`/`OrderKey` 在 `wb_core` |

- **不在 `wb_api` 的 TYPE（点名）**：TYPE-23 `Location::Container`、TYPE-24 `ItemTrack`、TYPE-25 `ToolItem`、TYPE-26 `EquipSlot`、TYPE-27 `BlueprintDef`、TYPE-28 `Stockpile/AcceptFilter`、TYPE-29 `RecipeDef`、TYPE-30 `WorkOrderDef`、TYPE-31 `JobStep/Reservation`（owner 07 / `wb_data`/`wb_sim`）；TYPE-34 `TerritoryField/ProminenceCell`（owner 08）；TYPE-35 `Price(i64)/GoodMap`（v0.3 新增，owner 08）。这些按 R0 归属不属于 `wb_api` 契约层，未实现属正常；但报告 §4 未显式列出这些“非 wb_api owner”项，建议补一句（P2-10）。
- **`WB_API_VERSION: u32 = 1`**（`wb_api/src/lib.rs:60`），数值编码待主进程确认（O-07）。
- **额外公共类型（R0 §3.2/3.3 未列）**：`WorldId(u128)`（SAVE-02 有据）、`PeerId(u32)`/`PowerId(u16)`/`FaithId(u16)`（R-WX §1.4 有据，O-06）、`Layer`/`ChunkCoord`/`Aabb`/`FxKind`/`DebugPanelId`/`OverlayBlend`/`OverlayData`（占位 O-08/O-10）、`SpeciesId/TraitId/Tag/LocaleKey`（`content.rs:14-67`，O-13，v0.2 未登记）。均以 `TODO(v0.3)` 标注，但按 R0 §5.3/§3.2 版本规则，新增公共类型应登记 02 类型登记簿或走 `[CONTRACT-CHANGE]`（P2-6/P2-7）。
- **纯类型/零 I/O/零世界状态**：`wb_api` 仅依赖 `wb_core`（`Cargo.toml`），crate 内无 `std::fs/net/time/io`、无 `HashMap`、无 `unsafe`；`#![forbid(unsafe_code)]`（`wb_api/src/lib.rs:40`，`wb_core/src/lib.rs:63`）；`std::sync::Arc` 仅用于只读快照句柄；无 `&mut World`。
- **公共类型计数**：独立统计 41 struct/newtype＋16 enum＋7 trait＝**64**（不计 re-export 的 15 个 wb_core ID），与报告一致；7 个 trait 均可对象安全实现（测试替身 `lib.rs:75-266`）。
- **尺寸独立复核**：用 `rustc` 链接构建出的 `libwb_api`/`libwb_core` 编译探针打印 57 项，**与报告 §5 逐项一致**（如 `PermId=8,OrderKey=24,Handle=8,WorldId=16,Cell=6,Aabb=16,TargetRef=16,Aim=8,PowerOp=56,Receipt=40,RefuseReason=24,FxEvent=20,Tool=12,Pickable=40,DebugPanel=48,Command=88,BatchHeader=96,CommandBatch=128,Intent=40,Observation=88,PartsHash=256,StateHash=296,FrameDelta=112,TerrainView=16,EntityView=24,FreqSpec=32,SystemId=2,Phase=1,Stagger=8`）；`tests/size_report.rs:9-51` 的 30 余条硬断言通过。

---

## 5. `StateHasher`/`Digest32` 与 `lib.rs`（检查项 5）— **PASS**

- **P1-6 取舍诚实**：`hash.rs:1-21,129-154` 明确 `StateHasher` 为 64 位增量累加器，**仅用于**小块/诊断/增量上下文，**不得**用于 `world_hash`/`StateHash`/整档校验，并引 `DEV_STANDARDS §4.5` 与 `EV-P14`（FNV-1a 逐字节 5.52 ms 禁用）；未改 `StateHasher` 算法与既有向量（13 个 hash 测试通过）。与 `fix/i0-contract` 分支已更新的 `DEV_STANDARDS.md:134-137,163-164` 完全一致（两分支合并后口径统一）。
- **`Digest32` 占位 trait**（`hash.rs:113-127`）：`update(&mut self,&[u8])`、`finalize(&self)->[u8;32]`，对象安全，测试 `digest32_is_object_safe_and_usable_as_trait_object`（`:410-431`）；`blake3::Hasher::finalize(&self)` 同为 `&self`，未来包装实现不需改调用方。**兼容风险低**：`StateHash.world_hash`、`PartsHash` 8 部件、`BatchHeader.data_hash`、`SnapshotSource::{content_hash,rule_hash} -> [u8;32]` 均已按 32 B 定型，算法替换不影响类型/线格式。零依赖符合 `DEV_STANDARDS §2.3` 与 I1 约束；`blake3` 实现与依赖评审待 I3/I4（O-16）。小项：`Digest32` 是新增公共 API 未在 R0/02 登记（P2-6）。
- **`lib.rs` 最小编辑**（diff 仅 4 处）：模块表文档 2 行、doc 示例 `derive_seed(WorldSeed(135), SystemId::PLANNING, 7, Tick::new(400), 0) == 0x801d_b9a0_719b_851d`、re-export 列表、新增 `Digest32/Phase/FreqSpec/Stagger/due/Handle/PermId/域 ID/WorldSeed/Rng`。未改 `slotmap/fixed/math/error/time.rs`；4 个 doctest 全过。合理（O-17 合并注意见 §7）。

---

## 6. 测试质量与 open（检查项 6）— **PASS**

- **数量与结果**（独立运行，全绿）：`wb_core` **102** 单测（error 3 / fixed 14 / hash 13 / ids 9 / math 12 / rng 18 / slotmap 14 / sys 13 / time 6）＋4 doctest；`wb_api` **12** 单测＋**1** 集成测试（`tests/size_report.rs`）；其余占位 crate 0；0 失败。`cargo fmt --all -- --check` 退出 0；`cargo clippy --workspace --all-targets --offline -- -D warnings` 退出 0（0 警告，含 `missing_docs` 继承）。
- **可信度抽检**：`sys` 逐行契约表（73 行）＋§2.2.2 一致性规则（69 条、例外 11、variant 7、多档计数）＋`due` 4 组测试（`None/IdMod/Hash`，哈希向量 `(entity=123,seed=0xDEAD)→tick 7`、`(entity=0,seed=135)→tick 7` 经独立复算一致）；`rng` 18 测试含反混叠、1,752 组唯一、`from_state` 往返、salt 高位、`fork` 1 万；`ids` 9 测试含 10k 随机键全序、拒 NONE；`wb_api` 12 测试覆盖全部 4 个 `Receipt`、12 个 `RefuseReason`、5 个 `Issuer`、9 个 `IntentKind`、10 个 `TargetRef`、19 个 `HookId`、8 个 `OverlayId`、trait 对象使用、`PartsHash::first_diff`。库代码无 `unwrap/expect/panic!`（检索命中的均在 `#[cfg(test)]` 内）。
- **不足（可接受）**：无 `proptest`（O-20，零依赖阶段用确定性伪随机循环替代，符合 TESTING T1 过渡约定）；未做 I0 审校 T-06 建议的“逐位翻转 1 bit 的 Hamming 距离均值”统计；未显式验证 `PowerHandler`/`HookHost` 的 `dyn` 对象安全（`ViewSource`/`SnapshotSource`/`SaveSectionProvider`/`Digest32` 已验）；`FreqSpec` 尚无 `sym/enabled` 测试（随 P1-1）。
- **报告 §6 open 20 项分类**：

| 分类 | open 项 | 说明 |
|---|---|---|
| **阻塞/应立即处理** | O-01（→P1-1） | 盘上 R0 已 v0.3，`FreqSpec` 需补 `sym`/`enabled`（`EVO`/`INTEGRATE` false）；不阻塞代码合并本身，但应合并前/后立即补 |
| **合并程序项** | O-17 | `lib.rs` 与 `fix/i0-contract` 冲突，按 §7 解决（保留 i1 示例/导出） |
| **须在 I2/I3/I4 消费前由主进程裁决** | O-02、O-04、O-05、O-06、O-07、O-11、O-12、O-13、O-16 | O-02 `splitmix64` 映射；O-04 `SlotKey`↔`Handle`；O-05 域 ID 位宽/`owner u32`；O-06 `FaithId/PowerId/PeerId` 登记；O-07 版本编码；O-11 `Vec→SmallVec`；O-12 `apply/read_section` 签名；O-13 内容 ID 归属；O-16 `blake3`。当前**均不阻塞本次合并**（无下游实现引用） |
| **可接受 TODO** | O-03、O-08、O-09、O-10、O-14、O-15、O-18、O-19、O-20 | O-03 `r#gen`（edition 2024 下确定，建议 R0 注明）；O-08 `Layer` 判别值；O-09 `TerrainView` 字段确认；O-10 占位字段/变体；O-14 旧 `OrderKey` 已删（仅测试用）；O-15 `CommandKind` 余项归 12 章；O-18 `period==0 → due true` 与契约一致；O-19 旧名已移除（合并时修 `fix/i0-contract` 文档示例）；O-20 `proptest` |

**§6 结论**：无阻塞合并的 open 缺陷（P0=0）；P1-1 属契约版本跟进，P1-2 属排序语义修正；其余 18 项为已披露的占位/待裁决项，其中 9 项应在 I2–I4 消费前落定。

---

## 7. 可合并性（检查项 7）

分支现状（`git worktree list`/`git log`）：
- `fix/i0-contract`（430f991，基于 `393da1a`）：改 `Cargo.toml`（增 `wb_mod/wb_net/wb_narrative` 成员）、`crates/wb_core/Cargo.toml`（+5 个 bench）、`crates/wb_core/src/{lib,error,fixed,math,slotmap}.rs`、新增 `benches/*`、`tests/*_properties.rs`、`docs/*` 等；**未改** `sys.rs/rng.rs/hash.rs/ids.rs`。
- `feat/i1-wbworld`（9f9c76d）与当前同提交的 `feat/i1-wbelem`、`feat/i4-wbsave`：仅改 `crates/wb_world/**`＋`docs/I1_WBWORLD_REPORT.md`；`wb_world` 暂未引用 `SystemId`/`wb_api` 类型（`wb_world/src/lib.rs:42,94-95` 注释）。
- `feat/i2-wbdata`、`feat/i3-wbpath`、`feat/i3-wbsim`：停在 `393da1a`，无新提交。

**冲突文件（仅列路径）**：
1. `crates/wb_core/src/lib.rs` —— 与 `fix/i0-contract` **唯一重叠文件**（双方都改模块表/示例/re-export；fix 分支仍保留旧 `derive_seed(135, SystemId::AI, Tick::new(400).raw(), 7, 0, 0)` 文档测试与旧 `pub use ids::{EntityId, OrderKey, RealmId, SettlementId}`/`pub use rng::{...}`/`pub use sys::SystemId` 行）。
2. 无其他文件路径重叠：`Cargo.toml`、`wb_core/Cargo.toml`、`benches/*`、`docs/{ARCHITECTURE,DEV_STANDARDS,I0_*}*`、`crates/wb_world/**` 均仅一方改动。

**语义兼容核查**：`fix/i0-contract` 的 `benches/rng.rs` 无 `derive_seed`/`stream` 调用（仅 TODO 注释待补）；`tests/*_properties.rs` 只依赖 `StateHasher`/`SlotMap`/`Q12`/`math`（`hash.rs` 算法未变，兼容）；`error.rs` 加 `#[non_exhaustive]` 与 `wb_core::ids` 构造 `CoreError::InvalidArgument` 兼容；`slotmap` 文档把 `SlotKey` 说明为 `Handle {idx,gen}` 的位打包（无类型统一，见 P2-3）。

**建议合并顺序**：
1. 先合 `fix/i0-contract`（I0 前置修复：toolchain/CI/Cargo 成员/benches/docs）；
2. 再合 `feat/i1-wbapi`：解 `crates/wb_core/src/lib.rs` 冲突——**采用 i1-wbapi 的 doc 示例（新 `derive_seed` 签名/向量/`PLANNING`）与 re-export**，同时保留 fix 分支对 `slotmap` 模块描述的更新（`compact/retain/shrink_to_fit`）；
3. 合 `feat/i1-wbworld`（可与上一步并行/任意先后，无文件冲突）；`i1-wbelem`/`i4-wbsave`/`i2`/`i3` 随后；
4. 合并后收尾：`fix/i0-contract` 的 `docs/ARCHITECTURE.md:213-214` 仍写 “§2.2 71 行（核心 70）/sys.rs 仍 I0 占位/归 feat/i1-wbapi 修复” → 改为 **74 行（核心 73）已对齐并已实现**；`wb_core/benches/rng.rs` TODO 可补 `derive_seed`/`stream` 基准；重跑 fmt/clippy/test 全门禁；补 P1-1 后更新 `size_report.rs` 与报告。
- `wb_world` 合并后仍不引用新类型，无编译风险；但其后续接入 `Cell`（P1-2 行主序 `Ord`）时需先完成 P1-2。

---

## 8. 问题清单

**P0 × 0。P1 × 2。P2 × 14。**

### P1

| # | 文件:行 | 问题 | 修法 |
|---|---|---|---|
| **P1-1** | `crates/wb_core/src/sys.rs:131-145`（`FreqSpec`）、`:148-165`（`spec()`）、`:494-662`（`DEFAULT_FREQ_SPECS`）、`:915-955`（测试）；`crates/wb_api/tests/size_report.rs:40`；`docs/I1_WBAPI_REPORT.md` §2/§5/O-01 | 盘上权威 `CONTRACTS-R0.md` 已升级 **v0.3**（`R0:3,311-428,893`，`R0-DEC-19`）：§2.3 `FreqSpec` 新增 `pub sym: &'static str`（与 freq.ron `sym` 一致）与 `pub enabled: bool`（缺省 true；`EVO`(0x0076) 与 `INTEGRATE`(0x0018) 显式 `false`）。实现仍为 v0.2 的 6 字段结构，`DEFAULT_FREQ_SPECS` 无 `sym`/`enabled`。提交时点为 v0.2（非实现过错），但按当前权威必须补齐。 | `FreqSpec` 增 `sym: &'static str`（每系统＝常量名，`STORY_SIFT` 两条同为 `"STORY_SIFT"`）与 `enabled: bool`；`spec()` 增参或由 `sys.name()` 自动填 `sym`、`enabled` 默认 true、对 `EVO`/`INTEGRATE` 置 false；逐行测试断言 `s.sym == s.sys.name()`、`enabled == !matches!(sys, EVO|INTEGRATE)`、仍 69 条；更新 `FreqSpec` 尺寸断言与报告（新尺寸约 56 B），并在报告 O-01 记录“已对齐 v0.3” |

| # | 文件:行 | 问题 | 修法 |
|---|---|---|---|
| **P1-2** | `crates/wb_api/src/ids.rs:115-143`（`Cell` 派生 `Ord`）、`:148-162`（`ChunkCoord` 派生 `Ord`）；`crates/wb_api/src/lib.rs:318-320`（列主序断言）；`crates/wb_api/src/view.rs:226`（文档 `(y, x)`） | `Cell`/`ChunkCoord` 派生 `Ord` 按字段序 `(x, y[, layer])`＝**列主序**；R0 `C-02/SYS-008E`（`R0:261`）冻结 A* 平局全序 `(f_cost, h_cost, cell_rowmajor, perm_id)`，`C-03/ID-04`（`R0:583`）写“格子按行列”（行主序＝y 优先）；`visible_chunks` 文档却称“(y, x) 升序”。若下游用 `Ord` 排序/哈希格键将与契约相反。 | 二选一并写测试：① 为 `Cell` 手写 `Ord` 比较 `(y, x, layer)`（`ChunkCoord` 比较 `(y, x)`）并在文档写明“行主序，对应 `cell_rowmajor`”；或 ② 移除 `Ord` 派生，提供显式 `rowmajor_key()`/`layer_major_key()` 并在 `Path`/`WorldView` 文档规定。同步更新 `lib.rs:318-320` 测试与 `view.rs:226` |

### P2

| # | 文件:行 | 问题 | 修法 |
|---|---|---|---|
| P2-1 | `crates/wb_core/src/ids.rs:188-195`（`SettlementId`/`RealmId`＝`u64`）、`wb_api/src/view.rs:136`（`TerrainView.owner: u32`，对应 C-01/H-12 `owner:u32`＝`RealmId`） | 域 ID 统一 `u64`（O-05）而热层 `owner`/`TerritoryChunk.settlement_owner` 按 R0 仍 `u32`；缺 `u64→u32` 边界规则（溢出/截断/校验）。 | 主进程确认：明确“`RealmId`/`SettlementId` 值域 ≤`u32::MAX`，写入热层取 `as u32` 并断言”或改为热层存域 ID 低 32 位并在 R0 注明；在 `TerrainView.owner` 文档补转换约束 |
| P2-2 | `crates/wb_core/src/sys.rs:342`（`SCRIPT = 0x0004, None, 0, "BUD-SCRIPT"`）、`:223-228`（`phase()`） | R0 `SYS-0004` 归属阶段列写“1/4/6 决策边界（保留未启用）”，代码 `phase()` 返回 `None`；§2.2.2 又把 `SCRIPT` 放在“1 Command”例外行。`Option<Phase>` 无法表达 1/4/6，取 `None` 合理但未走契约澄清。另 `is_reserved` 把 0x00A0–0x7FFF 也判 reserved（R0 保留区仅列到 0x009F）。 | 主进程/02 确认 `SCRIPT.phase()` 语义（建议正文明确“保留未启用→`None`”）并写入 R0；`is_reserved` 文档注明覆盖 0x00A0–0x7FFF 未分配核心区间 |
| P2-3 | `crates/wb_core/src/ids.rs:222-242`（`Handle`）与未改的 `crates/wb_core/src/slotmap.rs`（`SlotKey(u64)` 位打包） | 两套句柄概念并存且无类型转换；`Handle` 当前无使用者，`SlotMap` 仍返回 `SlotKey`；`fix/i0-contract` 仅在注释写“等价”。I0 P0-3 的“`SlotKey↔Handle` 统一”仍未落定。 | 主进程/I3 前裁决：保留 `SlotKey` 作为 `SlotMap` 内部键并提供 `From<SlotKey> for Handle`（或让 `SlotMap` 直接返回 `Handle`）；在 R0 `ID-03` 注明 `SlotKey` 与 `Handle` 关系 |
| P2-4 | `crates/wb_core/src/ids.rs:250-291` | `OrderKey` 字段按 R0 必须 `pub`，结构体字面量可构造 `id==0` 绕过 `new`/`with_id` 校验；`is_valid()` 非强制。 | 文档写明“必须经 `OrderKey::new`/`with_id` 构造”；消费端（`wb_sim` 阶段 5）加 `debug_assert!(key.is_valid())`；确保测试只用构造器 |
| P2-5 | 合并后 `game/docs/ARCHITECTURE.md:93,153`（main 仍写“53 项占位表/EntityId”）；`fix/i0-contract` 的 `docs/ARCHITECTURE.md:213-214` 写“71 行（核心 70）/sys.rs 仍占位归 feat/i1-wbapi” | 文档计数与状态滞后于实现（v0.3＝74 行/核心 73；`sys.rs/rng.rs/hash.rs/ids.rs` 已对齐）；main 的 `DEV_STANDARDS.md:132-134` 仍写“salt 游标入档”（与 R0 C-09 冲突，fix 分支已改，合并即消）。 | 合并时同步：`ARCHITECTURE.md` 改“74 行（核心 73）+ MOD 区间、已对齐 v0.3”，删除“仍为占位/归 feat/i1-wbapi”行；核对 `DEV_STANDARDS` 取 fix 分支版本；报告 O-01/O-19 更新 |
| P2-6 | `crates/wb_core/src/hash.rs:121-127`（`Digest32`） | 新增公共 trait `Digest32` 不在 R0 任何行/02 类型登记簿；属过渡占位接口。 | 在 R0 §3.1/§3.2 或 02 登记簿追加“`wb_core::hash::Digest32`（过渡；I3/I4 由 `Blake3Hasher` 实现）”，或通过 INBOX 登记 |
| P2-7 | `crates/wb_api/src/content.rs:14-67`（`SpeciesId/TraitId/Tag/LocaleKey`）；`wb_api/src/ids.rs:18-75`（`WorldId/PeerId/PowerId/FaithId`）、`:147-154`（`ChunkCoord`）；`wb_api/src/ui.rs:10-16,201-203`（`FxKind/DebugPanelId`）；`wb_core/src/ids.rs:93-94`（`EntityId` 别名） | 这些公共类型未列入 R0 §3.2/§3.3 TYPE/ID 表（部分有 SAVE-02/R-WX 依据，`SpeciesId` 等无）；按“新增类型须先改 R0 与 02 登记簿”，应登记归属（`wb_api` vs `wb_data`）与语义。 | 主进程裁决 O-06/O-10/O-13 并在 R0/02 登记簿追加行；`SpeciesId/TraitId/Tag/LocaleKey` 若归 `wb_data` 需在 I2 前决定（避免两处定义） |
| P2-8 | `crates/wb_api/src/command.rs:352-353`（`SaveError(pub &'static str)`）、`power.rs:82-87,116-134`（零字段 `PowerEffects/Resolution/PowerPreview` 占位除 tick/rev）、`ui.rs:111-120,153-157`（`OverlayData::Empty/PreviewState`）、`command.rs:41-46`（`CommandKind` 仅 `Power`）、`ui.rs:227`/`command.rs:170-174`（`Vec` 替代 `SmallVec`）、`power.rs:156`/`command.rs:386`（`apply`/`read_section` 占位签名） | 报告 O-10/O-11/O-12/O-15 已披露，均为 v0.2 未定字段的占位；但 `Vec→SmallVec` 字段类型替换、`SaveError` 结构体→枚举、`apply/read_section` 签名变更都会是**公共 API 破坏性变更**，下游（`wb_sim`/`wb_save`/`wb_app`）一旦依赖即需版本升级或迁移。 | 合并可接受为 TODO；主进程在 I2/I3/I4 开工前统一裁决（尤其 `SmallVec` 依赖与 `SaveError` 形态），并按 `WB_API_VERSION` 规则记录 |
| P2-9 | `crates/wb_api/src/command.rs:154`（`priority_class` 文档写 `0..=4`）；`command.rs:179-254`（`HookId` 取 `1..=19`）；`ui.rs:40-59`（`OverlayId` 英文变体名/判别值） | 这些取值不在 R0 正文（`priority_class` 范围、H01–H19 编号语义、OverlayId 变体名均“待 20/23/11 章定稿”），属实现自定约定。 | 保留占位但在文档/报告标注“暂定，待 owner 章登记”；`priority_class` 去掉未经契约的范围断言或标 TODO |
| P2-10 | `docs/I1_WBAPI_REPORT.md` §4 | 报告 §4 只列 TYPE-01..22/32/33/ID，未说明 TYPE-23..31、34、35 归属 07/08/`wb_data`/`wb_sim` 而非 `wb_api`，易被误读为“漏实现”。 | 报告 §4 补一行“非 wb_api owner：TYPE-23..31/34/35 不在契约层实现范围” |
| P2-11 | `crates/wb_api/src/lib.rs:62-266`（测试） | 对象安全仅验证 `ViewSource/SnapshotSource/SaveSectionProvider/Digest32`，未验证 `PowerHandler`/`HookHost`（均为 `&mut self` 或依赖 `dyn WorldView` 的 trait）；非阻塞。 | 可补 2 个 `let _: &dyn PowerHandler`/`&mut dyn HookHost` 的编译期断言 |
| P2-12 | `crates/wb_core/src/rng.rs:245-251`；报告 O-02 | `splitmix64` 映射为 `mix64`（无 GAMMA）；若主进程原意是含 GAMMA 的 `SplitMix64::new(x).next_u64()`，向量/金样需全部重录。 | 主进程在 R0 §2.4 脚注明确“`splitmix64(x)` ≡ `mix64(x)`（无状态终混）”，关闭 O-02 |
| P2-13 | `crates/wb_core/src/rng.rs:360-368`（`RngStream::fork`） | `fork(tag)` 用 `mix64(state ^ mix64(tag + GAMMA))` 派生，非 R0 冻结接口（额外便利方法）；无契约冲突但属自定算法，下游若使用需登记。 | 在 `DEV_STANDARDS`/12 章登记 `fork` 派生规则（或标注非权威路径，优先用 `stream(seed,sys,entity,tick,salt)`）；保留 |
| P2-14 | `docs/I1_WBAPI_REPORT.md` §6/O-03、O-04；`crates/wb_core/src/sys.rs:880-882` 测试样本 | 报告表“保留区”列举仅到 `0x0095–0x009F`，未提 0x00A0–0x7FFF；O-03 需 R0 文字注明 `r#gen`；`ids.rs` 测试未覆盖 `PermId::new(u64::MAX)` 等极值（已有 `next(MAX)` 覆盖，非必需）。 | 报告补一句保留区范围含 0x00A0–0x7FFF；R0 `ID-03` 注 `r#gen`（可随 P2-2 一并处理） |

---

## 9. 复核摘要

| 检查 | 命令/方法 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check`（worktree） | 退出 0 |
| Clippy | `cargo clippy --workspace --all-targets --offline -- -D warnings` | 退出 0，0 警告 |
| 测试 | `cargo test --workspace --offline` | 全绿：`wb_core` 102 单测＋4 doctest；`wb_api` 12 单测＋1 集成；其余 0；0 失败 |
| 工具链 | `rustc 1.100.1 (20ddd0171 2026-11-25)`；`CARGO_TARGET_DIR=E:\rust\target-review-wbapi` | 未写 C 盘 |
| 独立 Python 复算 | `mix64`/`derive_seed`/`stream`/`due` 向量（§2、§1.2） | 与实现逐位吻合 |
| 独立 Rust 尺寸探针 | 链接构建产物 `libwb_api`/`libwb_core` 打印 57 项 `size_of` | 与 `docs/I1_WBAPI_REPORT.md` §5 逐项一致；`size_report.rs` 硬断言通过 |
| 静态扫描 | `unsafe`/`forbid`/I/O/`HashMap`/`seed^sys`/库代码 `unwrap` | 两 crate `#![forbid(unsafe_code)]`；`wb_api` 无 IO/时钟/世界状态/`HashMap`；无 `seed^sys` 残留；库代码无 `unwrap/expect/panic!` |
| 契约核对 | R0 v0.2（提交时）＋v0.3（当前盘上）：73 行 SystemId、69 条 FreqSpec、TYPE/ID 表、§2.3/§2.4 | 除 P1-1（v0.3 `FreqSpec.sym/enabled`）与 P1-2（`Cell` Ord 方向）外全吻合 |
| 工作区 | `git status --short`（worktree） | 空（只读审校，未改 game 仓库） |

**报告路径**：`synthesis/qa/impl-review-i1-wbapi.md`；摘要 `synthesis/qa/impl-review-i1-wbapi-SUMMARY.md`；INBOX 已追加 1 条（P1-1/P1-2）。
