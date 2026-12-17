# I4 `wb_save` 持久化层实现审校报告（task `i4-wbsave`，commit `77c7fb7`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i4-wbsave`，分支 `feat/i4-wbsave`，commit `77c7fb7`（父 `9f9c76d` = `feat/i1-wbworld`；`main` 为 `9d94a75`）。`git show --stat 77c7fb7`：20 文件 / +9125 −10 —— `crates/wb_save/{Cargo.toml, src/{lib,blake3,codec,error,sections,terrain,entities,world_hash,container,migrate,replay,fixture}.rs, tests/save_contract.rs, examples/bench_save.rs, results/run1..3.txt}`、`docs/I4_WBSAVE_REPORT.md`、`Cargo.lock`（+1 行 `wb_world`）。未触碰 `wb_core`/`wb_api`/`wb_world`/`wb_data` 源码与根配置。
> 权威依据：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md` **v0.3**（§2.4 `C-02/HASH-01`、§3.1 `C-03/CRATE-*`、§3.3 ID、§3.4 `C-03/SAVE-00..22` + `SAVE-FOOTER` + 约束①–⑥、§4.4 `C-04/MEM-06`、§4.6 `GATE-03..06/11/15`）、蓝图 12 章 R1 稿（已 R2 小修）《12-确定性存档与重放》§6–§10、`synthesis/blueprint/SHARED_CONTEXT.md` §11 `M-08-2`/`M-08-4`、`prototype/save-bench/results/summary.txt`、`synthesis/blueprint/prototype-results-save.md`、`game/docs/DEV_STANDARDS.md`（main v1.1）、`docs/TESTING.md`。
> 审校方式：只读审查全部源码/测试/示例/结果/报告与 diff；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test -p wb_save` 与 release 基准；另将 `main`（`git archive`）与分支改动解包到仓库外临时目录（`E:/rust/mergecheck-i4`）做合并编译/测试验证后删除；未修改 game 仓库任何文件、未做 git 写操作（复核前后 `git status --short` 为空）；未访问 `repos/`。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbsave`（不写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 8.3 / 10｜P0×0、P1×3、P2×15。**

实现质量高、范围克制、诚实度好：WBSV 容器（头/TOC 55 B/footer）与段 0–22 + 子区 16A–E/18A–D 逐行对齐 R0 §3.4；校验顺序、错误码、1 bit 损坏检测、未知段跳过、major 拒绝/`migrate` 框架齐全；1024²/2048² 逐字节往返与 `world_hash` 稳定；NWRP v1 录制/校验/首分歧/keyframe seek 可用；基准可复现且与原型/报告同量级；零第三方依赖、`#![forbid(unsafe_code)]`、非测试库代码无 `unwrap/expect/panic`；报告明确声明夹具地形偏平滑、**GATE-11 不据此关闭**、zstd 仍必需（12 章/原型结论保持）。**无 P0。**

需处理的 **3 条 P1**（均集中在解码器健壮性与 M-08-2 契约项，修复量小）：

1. **P1-1（RLE 解码越界/溢出 panic）**：`terrain.rs:338-342` `pos + len > CHUNK_CELLS` 与 `dst[pos..pos + len]` 未做防溢出；`len` 来自无符号 varint（可至 `usize::MAX`），首 run 合法后第二 run 给超大长度即可在调试构建触发算术溢出 panic、在 release 触发切片越界 panic。恶意/损坏输入不应 panic。
2. **P1-2（18A 声明维度无上限 → OOM/abort）**：`terrain.rs:400-411` `decode_18a` 直接信任载荷内 `width/height u32`，仅由 `wb_world::WorldGrid::new` 校验“非零且 32 的倍数”，无最大值；RLE 全零可把 65536² 世界压到 ~百 KB，但 `WorldGrid::new` 会分配数万 GB（`chunk_count×16 KiB`）。`MAX_SECTION_RAW`（256 MiB）与“防解码炸弹”意图被绕过；恶意合法哈希外档可致进程 abort（非 panic，但属拒绝服务）。
3. **P1-3（`HashCadence` 契约项缺失 + 50 tick 全图哈希风险）**：全仓无 `HashCadence` 类型/常量/回放头字段；`record_replay` 的检查点间隔由调用方任意传 `hash_every`（无默认值/下限）；`world_hash.rs:11` 文档写 “`StateHash` … 由 `HASH` 系统每 50 tick 或每批命令后生成”，而 `StateHash::compute`（`world_hash.rs:254-266`）计算的是**全图** `world_hash` + `parts_hash`。M-08-2 明确禁止每 50 tick 全图 `world_hash`，默认每 400 tick 或命令驱动，并要求 `HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 配置入常量与回放头。当前代码路径未在 50 tick 调用（bench 用 400，`examples/bench_save.rs:258`），但缺失配置 + 误导文档会直接诱导后续 `wb_sim`/`wb_headless` 踩线。

另 15 条 P2（标记不一致/文档口径/段版本未校验/replay 收尾校验/parts 命名与 `wb_api` 冲突/测试与 golden 等），均不阻塞合并。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 段表与 R0 §3.4 对齐 | 9.0 | 23 段名/序、子区号、footer、哈希归属列与“现状”标注基本逐行一致；`in_world_hash` 标记对段 2/5/6 与 R0 列/实现自相矛盾（P2-1）；文档仍引 v0.2（P2-2）。 |
| 2. 格式与健壮性 | 7.0 | 容器头/TOC/footer、小端/varint、1 bit 检测、未知段、版本拒绝、迁移链扎实；RLE 长度溢出 panic（P1-1）与 18A 维度无上限 OOM（P1-2）；段 `version`/flags 未校验（P2-3/4）。 |
| 3. 往返一致性与 `world_hash` | 8.8 | 1024²/2048² 重编码逐字节一致；热层 16 平面/暖层稀疏+全零归一/实体/事件/18A-B-D 均覆盖（大图无事件，P2-11）；RLE 3.57× 与 1.51× 差异说明诚实；`StateHash` 与 `world_hash` 区分清楚；parts 命名错位（P2-5）；缺 golden（P2-12）。 |
| 4. NWRP 回放 | 7.5 | 录制/解码/校验/检查点/首分歧/keyframe seek/指纹门禁/外部输入拒绝均正确，tamper 首分歧 tick=400；缺 `HashCadence`（P1-3）；不验 `build_hash`/头部时间字段（P2-8）；大 tick 可挂起（P2-9）。 |
| 5. 基准 | 8.8 | 复跑与 `results/run1..3.txt` 及报告吻合（误差 ≤~10%，2048² hash/verify 除外为更低）；对照原型/预算合理；GATE-11 未关闭的声明正确；verify 提速的“文件更小”因子未在对应行注明（P2-10）。 |
| 6. 测试/规范/报告 | 8.8 | 54 测全过且命名/覆盖面好；零外部依赖、无 unsafe、无库级 panic（除 P1-1）；报告行数/测试数与代码精确一致、open 诚实；21/22 标 `Real` 偏高（P2-7）；open#1 与 main 零依赖门禁不符（P2-14）。 |
| 7. 可合并性 | 9.2 | 仅动 `crates/wb_save/**`+报告+`Cargo.lock` 1 行，与 main 无同文件源码冲突；临时合并 main 后 `cargo test -p wb_save` 54/54 通过；合并后需把 `StateHash/PartsHash/Command/SaveError` 统一到 `wb_api`（形状不同，P2-5/§7）。 |
| **总评** | **8.3 / 10** | 可合并；建议合并前或紧随补丁修 P1-1/P1-2/P1-3（均 <1 h），并排一个 I4-fix 对齐 `wb_api` 类型与 R0 v0.3 文档。 |

复核结果（本地实跑，只读）：
- `cargo fmt --check` → OK（exit 0，无输出）。
- `cargo clippy --workspace --all-targets -- -D warnings` → OK（全 workspace 0 warning）。
- `cargo test --workspace` → 退出码 0；`cargo test -p wb_save`：**43 lib + 9 集成 + 2 doctest = 54 passed, 0 failed**（集成 3.78 s；与报告 §7 一致）。
- release 基准 `cargo run --release -p wb_save --example bench_save`（3 次中位）：见 §5，与报告/`run1..3.txt` 一致；运行后 `git status --short` 为空（临时文件已删）。
- 合并验证：`main` + `77c7fb7` 的 `crates/wb_save/**` 与报告解包至仓库外临时目录，`cargo test -p wb_save` → 43 + 9 + 2 全过（0 warning 编译），临时目录已删除。

---

## 1. 段表与 R0 §3.4 一致（检查项 1）— **PASS（P2-1/P2-2）**

### 1.1 段 0–22 与 footer（PASS）
- `crates/wb_save/src/sections.rs:18-66`：`SEC_MAGIC=0 … SEC_EXTERNAL_INPUTS=22`、`SECTION_COUNT=23`；`SECTION_DEFS`（`:127-312`）23 行名称/顺序与 `CONTRACTS-R0.md:596-618` 逐行一致：`magic, header_toc, world_id, rule_hash, data_hash, clock_rng_root, id_highwater, roster, kin_edges, custody_reservations, chunks_state, jobs_ops, beliefs, outbox, facts, transport, world_state, mods, terrain, patches, mod_data, narrative_log, external_inputs`；无自造段号/错号。单测 `t0_section_registry_matches_r0_table`（`sections.rs:427-473`）锁定名称表与 `in_world_hash` 集合。
- footer：`container.rs:106-112` `FOOTER_BYTES=40`（`file_hash[32] + file_len u64`），`assemble_container`（`container.rs:428-482`）按 R0 `C-03/SAVE-FOOTER` 写 `blake3(文件头+TOC+meta+全部段体)` 与总长；解析 `container.rs:604-615`。
- 子区号：`sections.rs:78-96` `SUB_16A_REALM=1 … SUB_16E_RULES=5`、`SUB_18A_HOT=1 … SUB_18D_GEN_EDIT=4`，与 R0 `SAVE-16`/`SAVE-18` 子区语义一致（R0 未赋数值码，实现自定 1.. 连续号，无冲突）；TLV `tag u8|len u32|payload`（`:401-421`），未知 tag 跳过、重复 tag 拒绝。
- 哈希归属列：段 0–4、17、19、20、21、22 不进 `world_hash`、全部进 `file_hash`；段 7/14/18 等进 `world_hash`——与 R0 列大体一致（唯 2/5/6 见 P2-1）。

### 1.2 真实编码 vs 占位标注（PASS，附 P2-7）
- 真实编码：0–6 元数据（`container.rs:276-321`）、7 测试实体 32 B/条（`entities.rs:56-110, 191-234`）、14 最小事件 44 B/条（`:132-162, 269-315`）、18A 热层平面 RLE+RAW 回退 / 18B 暖层稀疏 / 18D `gen_version/gen_t`（`terrain.rs:358-662`）、21/22 原始透传（`container.rs:231-243`）。
- 占位：8–13、15–17、19–20 写空段体 + `SFLAG_PLACEHOLDER`（`container.rs:358-378`）；16 占位但 16A–E 子区常量已定义；18C 不出现在载荷（`terrain.rs:643` 解码时跳过）。报告 §2.1 表与 `open` #3 如实列出，**不冒充完整**。
- **P2-7**：段 21/22 在 `SECTION_DEFS` 标 `SectionStatus::Real`（`sections.rs:296-311`），但实现仅原始字节透传，无 `NarrativeRecord`/`ExternalInput` 结构解码。报告表注明“不透明透传”，建议状态改 `Partial` 或新增 `PassThrough` 以免下游误以为结构契约已落地。

### 1.3 P2 详情
- **P2-1（`in_world_hash` 标记自相矛盾）**：`sections.rs:144-150` 段 2 `in_world_hash=false`，但 `world_hash` 实际写入 `meta.world_id`（`world_hash.rs:374`，`hash_clock_and_ids` `:369-378`）；段 5/6 标 `true`（`:168-183`），而 R0 §3.4 SAVE-05 列为“否（`tick` 进入 `StateHash` 头）”、SAVE-06 为“否”。实际行为遵循 12 章 §8 表（`tick/world_id/高水位` 入 `world_hash`）与 `prototype-results-save.md:75` 发现 #4/#5；属 R0 §3.4 列与 12 §8 的既有冲突。建议：要么把段 2 标 `true` 并在注释写明“按 12 §8 入哈希，R0 列待 R2 对齐”，要么在报告 §2.1 显式写裁决依据；`t0_section_registry_matches_r0_table` 目前把 `hashed==[5,6,7,8,9,10,11,12,13,14,15,16,18]` 钉死，与 `world_id` 实入哈希不一致。
- **P2-2（版本口径）**：`sections.rs:1`、`migrate.rs:11, 16`、`replay.rs:71` 与 `docs/I4_WBSAVE_REPORT.md:4, 58` 仍写 `CONTRACTS-R0 v0.2`，审校时点权威为 v0.3（v0.3 对 §3.4 仅改 SAVE-08 owner 06/22，不影响行为，但文档应更新）；`sections.rs:82` 16C 注释漏列 R0 的 `Embers/PowerState`（仅措辞）。

---

## 2. 格式与健壮性（检查项 2）— **PARTIAL（P1-1、P1-2；P2-3、P2-4）**

### 2.1 容器头 / TOC / footer / 编码（PASS）
- 头：`WBSV_MAGIC`、`format_major=1`、`format_minor=0`、`flags`（bit0 zstd / bit1 lz4 / bit2 meta JSON）、`generator_fp[32]`、`meta_len u32`、`section_count u16`（`container.rs:59-91, 435-449`），布局与 12 章 §6.1 逐字节一致；`schema_version` 不在 WBSV 头（按 12 §6.1 由段 `version` / 段 20 `schema_version` 承载，符合合同）。
- TOC：`{id u8, version u16, flags u32, offset u64, raw_len u64, section_hash [u8;32]}` 55 B（`sections.rs:348-395`，单测 `t0_toc_entry_roundtrip_is_55_bytes`）；按 id 升序、段体连续无间隙无重叠（`container.rs:617-635`）。
- 段 1 自引用消解：TOC 在文件头只被 `file_hash` 覆盖；段 1 段体镜像头字段 + 其余段 `(id, version, flags, raw_len)` 摘要，`section_hash` 无循环（`container.rs:380-421, 840-889`）；`validate_header_body` 逐项比对头/TOC，段 0 为 `"WBSV"`（`:675-686`）。设计正确。
- 小端定长 + LEB128：`codec.rs:18-261`；`read_varint` 拒绝 >10 字节、第 10 字节 low>1 溢出、非规范尾字节 0（测试 `t0_varint_rejects_overlong_overflow_and_truncation`）；`read_bytes` 用 `checked_add`（`:151-161`）。全部读取有边界检查（TOC/实体/事件/子区/18B/回放记录）。
- 校验顺序与错误码：`open()`（`container.rs:547-741`）magic → major/`UnsupportedVersion` → flags zstd/lz4 拒绝 → meta 上限 → count → TOC 解码/重复/升序 → `file_len` → 连续/范围/溢出（`checked_add`）→ 逐段 `section_hash`（`section=Some(id)`）→ 整档 `file_hash`（`None`）→ 未知段 `SFLAG_UNKNOWN_OK` → 段 0/1。`load()`（`:928-985`）在 `open` + `world_meta` 后、完整 `snapshot()` 解码前做 `world_id`（始终）/`rule_hash`/`content_hash`（严格或 `allow_mismatch`）门禁，随后 `snapshot()` 解码 + `check_ledgers`。整体符合 R0 §3.4 约束②（仅顺序细节见 P2-6）。
- 1 bit 损坏检测：单测 `t0_tamper_one_bit_detected_with_specific_error`（`container.rs:1191-1268`）+ 集成 `t0_corruption_every_region_detected_with_explicit_code`（`tests/save_contract.rs:170-288`，含头 64 B 与前/中段扫描、TOC offset/hash、meta、footer hash/file_len、截断/追加）覆盖；另有“重算哈希后 RLE 损坏靠解码/不变量检出”（`container.rs:1269-1310`）。错误码 `E-SAVE-VERSION / E-SAVE-CORRUPT / E-SAVE-MIGRATE / E-SAVE-IO`（`error.rs:111-121`）。
- 前向兼容：未知段 id>22 必须带 `SFLAG_UNKNOWN_OK`，跳过并保留进 `Snapshot.extra_sections`；更高 minor 接受；更高 major 拒绝；旧 major 0 由 `load()` 自动迁移（`container.rs:933-952`，`migrate.rs:88-133`）。测试含段 23/99/200/255（`tests/save_contract.rs:315-326, 338-389`；`container.rs:1160-1189`）。
- 版本迁移框架：`MIGRATIONS=[v0-draft12→v1]`（`migrate.rs:60-65`），`from==to` 原样复制、降级/无路径 `MigrationFailed`；`parse_legacy_v0` 校验旧 32 B 校验和（`:202-234`）；`v0→v1` 重编号/合并旧 9+10/旧 17 并入段 5 并丢弃 salt/补 5 高水位域与 16B–E、18B–D/20–22 记 `Assumption`（22 条），迁移后 `world_hash` 与原 v1 一致（单测 `migrate.rs:562-615, 693-715`，集成 `tests/save_contract.rs:538-610`）。

### 2.2 P1-1：RLE 解码 `pos + len` 未防溢出 → 恶意载荷可 panic（**FAIL 点**）
- 位置：`crates/wb_save/src/terrain.rs:336-343`：
  ```rust
  let value = rd.read_u8()?;
  let len = rd.read_varint_usize()?;
  if len == 0 || pos + len > CHUNK_CELLS {
      return Err(LoadError::invalid(InvalidKind::BadRle));
  }
  dst[pos..pos + len].fill(value);
  ```
- 构造：一个合法 18A 平面 `[mode=0(RLE)][runs=2][val=0][len=1]`（`pos` 变 1），第二条 run 的 `len` 用 10 字节 varint 编码为接近 `usize::MAX`（如 `u64::MAX-1`）。`min_bytes = runs*2` 边界检查（`:326-334`）通过；`pos + len` 在调试构建溢出 panic（`attempt to add with overflow`），release（`overflow-checks=false`）回绕成小值绕过 `> 1024` 检查后 `dst[1..0]` 切片 panic（`slice index starts at 1 but ends at 0`）。
- 影响：`load()`/`SaveReader::open()+snapshot()` 面对恶意或畸形存档崩溃而非返回 `BadRle`；违反报告 §2 “全部读取带边界检查”与审查项“越界/溢出/panic”。现有 `t0_rle_plane_compresses_runs_and_rejects_bad_sum` 只测 999 这类小长度。
- 修法：`if len == 0 || len > CHUNK_CELLS - pos { return Err(BadRle) }`（`pos <= CHUNK_CELLS` 恒成立，无溢出）+ 新增回归测试 `t0_rle_plane_rejects_huge_run_length_without_panic`（二 run、第二 run 长度 `u64::MAX` / `usize::MAX`，断言 `Err(Invalid(BadRle))`）。

### 2.3 P1-2：`decode_18a` 声明维度无上限 → 极小档触发巨量分配
- 位置：`terrain.rs:398-411`：读 `width u32, height u32` 后直接 `WorldGrid::new(width, height)`；`wb_world::grid::chunk_counts`（worktree/main `crates/wb_world/src/grid.rs:125-141`）仅校验非零且 32 的倍数，并 `checked_mul` 防 usize 溢出，但无最大值上限。`decode_18a` 未对 `chunk_count * 16 KiB` 与 `MAX_SECTION_RAW` 比较。
- 构造：合法 WBSV 档（哈希自洽）段 18 含 18A 头 `width=65536,height=65536`，单块 16 平面全用 RLE `1 run value=0 len=1024`（约 1+1+2+2=6 B/平面）≈ 4.2M 块 × 96 B ≈ 400 MB？按 32×32 块数 2048×2048=4,194,304 块 × 16 平面 × ~6 B ≈ 400 MB 载荷（可加大到 131072² 但载荷线性增长，因 run 头固定）；更小构造：`65536×65536` ≈ 400 MB 载荷，虽超 `MAX_SECTION_RAW`（256 MiB）被拒——**改 `65536×32768`（2048×1024 块=2.1M 块）载荷约 200 MB ≤ 256 MiB，合法通过长度检查，却让 `WorldGrid::new` 分配 2.1M × 16 KiB ≈ 33 GiB**（每 `Chunk` 还含 meta/dirty/active 辅助），直接分配失败 abort。
  - 补充：若想更极端压缩载荷，可令 `width=4096,height=4096`（16,384 块 × 16 KiB = 256 MiB）已达上限；更小载荷做不到直接超上限，但 `65536×32768` 已足以造成 33 GiB 分配。修法：在 `decode_18a` 处对 `width`/`height`/块数设上限（如 `chunk_count * 16 KiB <= MAX_SECTION_RAW` → 4096²，或显式 `MAX_TERRAIN_EDGE=8192`），返回 `DecodeLimit{section:"terrain.18A", ..}`；同时注意 `WorldGrid::new` 自身对 `width*height` 全零也要分配 `eco` 槽位索引（`blocks_x*blocks_y*8 B`，2048×512 块 ≈ 8 MB，可忽略）。报告 open #7 已声明“外部存档安全读”未做，但本 crate 自己已有 `MAX_SECTION_RAW`/`MAX_META_BYTES`/`MAX_ENTITIES`/`MAX_EVENTS`，18A 缺同级别上限属内部不一致，且修复成本 ~5 行。
- 另：`decode_18a` 的 `chunk_side != 32` 与未知 `codec_code` 已拒（`terrain.rs:404-409`）；`decode_18b` 的宽高与 `count <= block_count`、块索引升序/越界有校验（`:525-556`）；`decode_entities`/`decode_events` 有 `MAX_*` 与 `needed <= remaining`（`entities.rs:203-234, 281-315`）；`read_subzones` 越界安全。**未发现其他 panic/溢出路径**（非测试代码扫描见 §6）。

### 2.4 P2 详情
- **P2-3（段 `version` 未校验、错误变体未用）**：`TocEntry.version`（`sections.rs:354`）在 `open()` 只做与段 1 摘要的一致性比对（`container.rs:862-878`），从不对照 `SECTION_VERSION`/支持版本；对已知段 id 若 `version > 1`（未来 minor 改了段语义），会被当 v1 静默解码。`InvalidKind::UnsupportedSectionVersion(u8,u16)`（`error.rs:65`）定义后全仓零引用（`grep` 仅定义处）。建议：已知段 `version > SECTION_VERSION` 返回 `Invalid(UnsupportedSectionVersion(id, version))`（或明确按 minor 前向兼容跳过并通过 `extra_sections` 透传），并补测试。
- **P2-4（flags/缺失已知段/`peek_meta`）**：段 18 的 `SFLAG_TERRAIN_RLE/DELTA` 与段体 codec 字节不互验（`terrain.rs:360-395` `codec` 写入载荷头，读侧只认载荷头）；容器 `FLAG_META_JSON`（bit2）与 `meta_len>0` 不互验；`peek_meta`（`container.rs:896-925`）不检查 zstd/lz4 flags，且 `end + FOOTER_BYTES` 未用 `checked_add`（64 位下 `meta_len` u32 不会溢出，属于防御性写法）；`snapshot()` 不要求 8–13/15–17/19–20 等占位段存在（只 `require` 2–7、14、18），缺失占位段被当空——对最小版可接受，但报告称“段 0–22 全表”与 R0 约束①应注明“占位段可缺失=空”。

---

## 3. 往返一致性与 `world_hash`（检查项 3）— **PASS（P2-5/P2-6/P2-11/P2-12）**

### 3.1 往返（PASS）
- 集成 `t0_roundtrip_1024_byte_identical`（`tests/save_contract.rs:22-55`，1024²/2000 实体）、`t0_roundtrip_2048_byte_identical`（`:58-84`，2048²/100k 实体）：写→读→`TestSim::from_snapshot`→重编码逐字节一致，`world_hash` 往返一致，热层抽样一致。基准三档（1024²/20k、1024²/100k、2048²/100k）循环内都跑 `TestSim::from_snapshot + encode_snapshot` 且 `resave_equal=true`（`examples/bench_save.rs:107-123`）。暖层（32/128 块，含 `aux`）由 `seed_eco` 写入，18A/18B/18D 全部参与往返；18C 为占位（缺席）与报告一致。
- 单元：64² 容器往返含 4 条事件、meta JSON、段 21/22、18D（`container.rs:1057-1127`）；空世界/最小世界/透传段（`tests/save_contract.rs:87-167`）；18A 三 codec 往返 + 再编码逐字节一致（`terrain.rs:753-776`）；18B 稀疏与非零归一化（`:835-862`）；热层不变量经 `WorldGrid::write_cell` 校验（`:884-897`，`tamper_rle_with_recomputed_hashes` `container.rs:1269-1310`）。
- 局限（P2-11）：1024²/2048² 集成与基准的 `TestSim` 事件表为空（`fixture.rs:281`），事件仅 64²/100 条单测覆盖；如需“大档含事件”证据，建议 bench 夹具每 100 tick 产生的运行结果也存一档或集成测试补 100 条事件。

### 3.2 `world_hash` / `StateHash`（PASS，附 P2-5）
- `world_hash`（`world_hash.rs:397-417`）= `blake3("WBH1"‖domain‖tick,epoch,seq,world_seed,world_id,highwater[13]‖"T"‖热层16平面原始规范字节‖"W"‖暖层已分配非全零块‖"R"‖实体‖"F"‖事件)`；热层直接喂 plane 原始字节（与“归一化 RLE 字节”语义等价且更快，符合 12 §8 注/原型发现 #3）；暖层全零已分配块 ≡ 未分配（`terrain.rs:664-715`）；不含 `narrative_log`/`external_inputs`/meta/`rule_hash`/`content_hash`/派生标记（`tests/save_contract.rs:391-471`、`container.rs:1129-1159`、`world_hash.rs:652-673`）。单测覆盖每类权威输入改动均改变哈希（`world_hash.rs:605-650`）。域分离 `DOMAIN_SIM=b"sim"`/`DOMAIN_SAVE=b"save"` 生效（`:594-603`）。
- `StateHash { tick, world_hash, parts }` 200 B 信封（`world_hash.rs:225-267`），`FirstDivergence` 由 `PartsHash::first_diff` 定位首个部件（`:284-349, 676-697`）。与 `world_hash` 的区分在模块文档、报告 §3 与测试（`tests/save_contract.rs:425-436`）中明确。
- **P2-5**：`parts_hash`（`world_hash.rs:434-450`）中 `PART_FAUNA` 实际哈希暖层、`PART_CUSTODY` 实际哈希时钟+高水位+world_id（`fauna`/`custody` 语义错位，报告 §3 末段已说明为“本版有数据部件”的临时映射）；且 10×16 B 布局与 main `wb_api::PartsHash`（8 部件×32 B）不一致（见 §7），后续必须统一。

### 3.3 RLE 3.57× vs save-bench 1.51%（PASS，说明充分）
- 报告 §6/§6 结论 1 与 open #9 明确：`TestSim` 的 `generate_terrain`（`fixture.rs:84-209`）是整数 value-noise/fbm、地形连续平滑，RLE 3.569×（1024²/20k、100k）/3.520×（2048²）；save-bench 原型合成噪声更重仅 1.51×（`prototype-results-save.md:32, 72`）；因此 1024²/20k 5.47 MiB、100k 7.91 MiB、2048² 22.73 MiB **不能用来关闭 GATE-11**，zstd/lz4 容器级压缩仍是必需（本版未引入外部 crate，open #4）。该声明在报告 §6 底线 1、open #9 与测试注释（`tests/save_contract.rs:25`）均出现，诚实且结论正确。
- **P2-6（报告表述）**：(a) 报告 §2 “校验顺序”写 “TOC 范围/连续/越界 → `file_len` → …”，实现中 `file_len` 在 `container.rs:612` 先于范围校验（`:617-635`），且 `load()` 指纹门禁在完整 `snapshot()` 解码之前（符合 R0 约束②，报告写“段内解码与结构校验 → 指纹门禁”略反）；(b) 报告 §6 对照行注 save-bench “64×64 块、无 varint”，但原型 `prototype-results-save.md:34` 同时测了 32×32 变体（1.488×），块边长不是 3.57× vs 1.51× 的主因（地形分布才是），建议去掉或改注“64×64 主变体；32×32 为 1.49×”。

---

## 4. NWRP 回放（检查项 4）— **PARTIAL（P1-3；P2-8/P2-9）**

### 4.1 已实现且正确（PASS）
- 格式：头 `"NWRP"|ver=1|flags(bit0 zstd/bit1 ExternalInput/bit2 Keyframe)|build_hash/content_hash/rule_hash/generator_fp|tick_hz=10/dt_ms=100/ticks_per_year=400|seed/start_tick/world_id[16]|snap_len u32|initial_snapshot|header_hash[32]`（`replay.rs:7-26, 39-69, 204-224`），与 12 章 §10.2 一致（zstd 位未实现、读到即拒绝 `:410-412`）。
- 记录：`len u32 + {tick, seq, kind, body}`，kind 1 Cmd(`kind u16,arg0,arg1`)、2 StateHash(`world_hash[32]+parts[160]`，解码兼容 32 B 无 parts)、3 Speed、4 Pause、5 End(`end_tick+final_hash`)、6 Keyframe(`hash+snap_len+snapshot`，`snap_len=0` 纯哈希链)、7 ExternalInput（`:347-541`）。解码校验 magic/版本/`header_hash`/记录长度/记录 tick 非递减/尾部字节。
- 校验：`verify`（`replay.rs:706-878`）先验 `world_id`（始终）与严格模式 `rule_hash/content_hash/generator_fp/seed`（`FingerprintMismatch{field}`），`S::from_snapshot` 走 WBSV 九步精简管线；按 tick 推进、`seq` 去重应用命令；每个 `StateHash`/`Keyframe` 比对 `world_hash`，失配返回 `Diverge(FirstDivergence{tick, part, expected, actual, detail})`；`End` 断言 `sim.tick()==end_tick` 与最终哈希；缺 `End` → `Truncated`；带快照 keyframe 可直接 seek 并校验快照哈希（`:760-789`）。单测 6 项 + 集成 1 项覆盖往返、篡改命令首分歧、篡改 StateHash/截断/篡改 End、指纹与头校验、keyframe seek+Speed/Pause 忽略、ExternalInput 拒绝。
- 测试与基准：篡改首条命令首分歧 = 其后首个 StateHash tick（单测/集成动态计算；`128²/600 tick`），bench 固定 `tick=400, part=terrain`（`replay.rs:981-1028`、`tests/save_contract.rs:473-536`、`examples/bench_save.rs:301-321`）；报告对照原型 “tick=400, part=roster” 差异属部件映射（P2-5），可接受。

### 4.2 P1-3：`HashCadence` 缺失 + `world_hash`/`StateHash` 文档误导
- `grep -rn "HashCadence" crates/wb_save` 无任何命中；`record_replay(sim, build_hash, ticks, cmd_seed, hash_every, keyframe_every)`（`replay.rs:893-900`）把检查点间隔完全交给调用方，无默认值、无下限；回放头无 cadence 字段（`replay.rs:148-169`）。bench 传 `hash_every=400`（`examples/bench_save.rs:258`）合规；单测用 100/40/50 仅在小图（64²/128²）。
- `world_hash.rs:10-12` 文档：“`StateHash` … 由 `HASH` 系统（`SYS-0086`）每 50 tick 或每批命令后生成”；但 `StateHash::compute`（`:254-266`）计算的是全图 `world_hash`（含热层 16 平面全量 blake3）+ `parts_hash`（再次全量热层/暖层），1024² 约 23.5+23.5 ms 级（`parts_hash` 与 `world_hash` 同量级，原型实测 `prototype-results-save.md:25`）。`SHARED_CONTEXT` M-08-2 与 12 章 §8 裁定：`StateHash` 是每 50 tick 的轻量增量哈希（只覆盖增量/分部件摘要），全图 `world_hash` 只在存档/回放检查点/失步诊断计算（默认每 400 tick 或命令驱动），**禁止每 50 tick 全图 `world_hash`**；`HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 配置入 `wb_core` 常量与回放头。
- 当前风险：代码里无 50 tick 全图调用（所以不是既有违约），但 (1) 契约要求的 `HashCadence` 配置/默认 400/回放头字段缺失；(2) 模块文档把 50 tick 与 `StateHash`（其 `compute` 为全图）绑定，后续 `wb_sim` HASH 系统按文档调用即违规；(3) 报告 open 未列此项。修法（小）：新增 `HashCadence` 枚举/常量（`Every(400)` 默认；`OnSave/OnCommand/OnCheckpoint`），`record_replay` 默认取 400、`hash_every < 50` 拒绝或文档限定调试；回放头可加 1 B cadence 字段（或记 `format_minor` 兼容）；改 `world_hash.rs:10-12` 与 `replay.rs` 文档区分“轻量 `StateHash`（50 tick）”与“全图 `world_hash`（400 tick）”并注明 `StateHash::compute` 仅用于检查点/诊断；补测试断言默认 400 与 “50 tick 全图不发生在默认路径”。

### 4.3 P2 详情
- **P2-8（replay 校验收尾）**：`verify` 从不比对 `header.build_hash`（`ReplayOptions` 无 `expected_build_hash`），而 12 章 §10.2 要求“不同构建按 L2 警告或拒绝”（`replay.rs:592-606, 706-746`）；`tick_hz/dt_ms/ticks_per_year` 解码后未校验（0 值/不一致不拒）；`flags` 与记录集不互验；遇到 `End` 即 `return`（`:837-866`），`End` 之后的记录被静默忽略（解码不拒绝）。建议：`ReplayOptions` 加 `expected_build_hash: Option<[u8;32]>`（strict 时不符拒绝）、校验 `tick_hz>0/dt_ms>0/ticks_per_year>0`、`End` 后还有记录返回 `BadReplay`。
- **P2-9（恶意 tick → 近似无限循环）**：`verify` 对每条记录 `while sim.tick() < rec.tick { sim.step(); }`（`replay.rs:797-799`）；NWRP 无签名，任意文件把首条 `StateHash`/`End` 的 `tick` 设为 `u64::MAX` 即让校验循环 `~1.8×10^19` 次（实际挂死）。建议加合理上限（如 `rec.tick - sim.tick() > MAX_REPLAY_TICKS` 拒绝，上限由调用方/头字段给出）或总 tick 上限；至少在报告中登记为 open。

---

## 5. 基准（检查项 5）— **PASS（P2-10）**

### 5.1 独立复跑（release，3 次中位；`bench_save`，`CARGO_TARGET_DIR=E:\rust\target-review-wbsave`）

| 项 | 复跑值 | 报告值 | `results/run1..3.txt` 中位 | 判定 |
|---|---:|---:|---:|---|
| blake3 16 MiB（标量） | 19.47 ms / 821.9 MiB/s | 20.29 ms / 788.7 | 20.29 ms（run1 21.54 / run2 19.20 / run3 20.29） | 同量级 |
| 1024²/20k 文件 | 5,735,762 B = 5.47 MiB | 5.47 MiB | 5.47 MiB（三次一致） | 精确一致 |
| 1024²/20k 编码+哈希 | 57.29 ms | 56.8 ms | 56.77 ms | 一致（波动 <1%） |
| 1024²/20k 磁盘写/仅校验/读档 | 5.59 / 13.29 / 52.04 ms | 5.8 / 13.7 / 51.8 ms | 5.76 / 13.66 / 51.77 ms | 一致 |
| 1024²/20k `world_hash` | 22.26 ms | 23.5 ms | 23.47 ms | 一致（-5%） |
| 1024²/20k 18A RLE 编码/解码/比 | 39.84 / 36.86 ms / 3.569× | 43.7 / 38.1 / 3.569× | 43.70 / 38.09 / 3.569× | 同量级 |
| 1024²/100k 文件/编码/校验/读档 | 7.91 MiB / 65.87 / 19.25 / 56.41 ms | 7.91 / 68.3 / 19.4 / 57.9 | 7.91 / 68.27 / 19.40 / 57.89 | 一致 |
| 2048²/100k 文件/编码/校验/读档 | 22.73 MiB / 239.90 / 55.41 / 205.34 ms | 22.73 / 235.0 / 61.6 / 210.6 | 22.73 / 234.95 / 61.60 / 208.07 | 波动内；校验/读档更低 |
| 2048²/100k `world_hash` | 90.17 ms | 113.0 ms | 113.01 ms | 同量级（本机 -20%） |
| 回放 10,000 tick（1862 命令，25 检查点，NWRP 5.81 MiB） | record 1305.7 ms（0.131 ms/tick）；verify 686.5 ms（**0.0687 ms/tick**） | 1290 / 0.129；662 / 0.066 | run3 1290.2 / 0.0654 | 一致 |
| 篡改首命令首分歧 | tick=400，part=terrain | tick=400，part=terrain | 三次同 | 一致 |
| 迁移 v0→v1（64²/200 实体） | 0.100 ms，22 条 Assumption，`world_hash_ok=true` | 0.101 / 22 / 一致 | 0.101（run1 0.095 / run2 0.113 / run3 0.101） | 一致 |

### 5.2 对照原型与预算（PASS）
- 文件 5.47/7.91/22.73 MiB vs 原型 13.13/18.20/53.36 MiB：差异来源（原型含物品/工单/ops/事实/16 子区等全部段 + 地形噪声更重）报告已说明；1024²/20k、100k 均在 `C-04/MEM-06` 默认档 ≤8 MiB 内，但报告 §6 底线 1 与 open #9 明确**不据此关闭 GATE-11**（真实地形 RLE 1.51× 会超，需 zstd/lz4）——正确且诚实。
- 读档 52.0/56.4/205.3 ms、校验 13.3/19.3/55.4 ms、编码 57.3/65.9/239.9 ms 均与原型同量级或更优（原型 51.9/65.2/225.8、32.2/43.9/160.3、62.3/73.8/325.4）；verify 更快部分因文件更小（5.47 vs 13.13 MiB）与段数少（**P2-10**：报告对照表未在 verify 行注明该因子，读者易误判为纯实现优化）。
- `world_hash` 22.3–23.5 ms（1024²）与 90–113 ms（2048²）与原型 23.2/93.7 ms 一致；高于 12 章 §8 的 1–3 ms 估计已由报告 open #6/#8 与 12 章正文/原型结论说明（标量 BLAKE3 ~790–820 MiB/s；SIMD 预计 5–7 ms，`[推断]`）。
- 回放 0.0687 ms/tick vs 原型 0.476 ms/tick：报告口径注意 4 已说明 `TestSim` 每 tick 仅更新 64 实体窗口 + 每 10 tick 改 1 格，且校验耗时约 90% 来自 25 次全图 `world_hash`（≈22.3 ms×25 ≈ 558 ms / 686 ms = 81%，量级吻合），不代表生产模拟成本；诚实。

---

## 6. 测试 / 规范 / 报告（检查项 6）— **PASS（P2-7/P2-13/P2-14 等）**

- **测试**：`cargo test -p wb_save` 43 lib + 9 集成 + 2 doctest = **54 passed, 0 failed**（与报告 §7 一致；集成 3.78 s）。命名 `t0_*` 覆盖正/反/边界/确定性；单测分布与报告逐项吻合（blake3 2、codec 4、sections 3、terrain 6、entities 3、world_hash 5、container 7、migrate 4、replay 6、fixture 3 + 集成 9）。缺 golden 钉值（P2-12）与 blake3 测试名无 `t0_` 前缀（P2-13）。
- **`#![forbid(unsafe_code)]`**：`crates/wb_save/src/lib.rs:59`，workspace lints `unsafe_code="forbid"`；`grep -rnE '\bunsafe\b' crates/wb_save/{src,tests,examples}` 零命中（满足 main CI unsafe 文本扫描）。
- **外部依赖**：`crates/wb_save/Cargo.toml` 仅 `wb_core/wb_api/wb_data/wb_world` 路径依赖；符合 `C-03/CRATE-10` 允许列与 main CI `deps` 白名单 `wb_core wb_api wb_world wb_data`；`use wb_api as _; use wb_data as _;`（`lib.rs:64-65`）保留契约边；`Cargo.lock` 仅 +1 行（`wb_save` 依赖 `wb_world`），零第三方 crate，满足 main `DEV_STANDARDS v1.1` “I0–I4 零第三方依赖门禁”。报告 §0/§1 对只新增 `wb_world` 的描述属实。
- **BLAKE3 取舍**：`src/blake3.rs` 为纯 Rust 标量参考实现（7 轮/64 B 块/1024 B chunk/二叉 Merkle/`cv_stack[54]`），10 个官方测试向量（len 0/1/2/3/4/1024/1025/2048/3072/4096）与增量 = 一次性一致均通过（`blake3.rs:375-447`；向量值核对为官方 BLAKE3 值）；~790–822 MiB/s 与原型 851 MiB/s 同量级；报告 §0/§8 open#1 诚实标注“临时落点，待切换”。**P2-14**：open#1 写“待 `wb_core` blake3 合并后切换”，但 main `wb_core::hash`（`hash.rs` 头注）明确把 blake3 引入留给 I3/I4 评审且当前 `deps` job 仍断言零第三方依赖；应改写成“待主进程裁决依赖白名单/引入 blake3 crate 后由 wb_core 提供（或继续自研 SIMD）”，避免悬空承诺。
- **无 panic 路径**：以 `#[cfg(test)]` 前代码扫描，仅 `fixture.rs:251`（`TestSim::new` 尺寸断言，`expect("invariant…")`）与 `:491`（`encode_snapshot` 编程错误）有 `expect`，均为夹具内的不变量失败（文档标注）；库路径无 `unwrap/expect/panic!`（`StateHash::decode`/`EntityRecord::decode` 用 `unwrap_or` 兜底）。**例外即 P1-1 的算术溢出/slice panic**。
- **报告与代码一致性**：`docs/I4_WBSAVE_REPORT.md` 170 行；行数表（blake3 449、codec 362、error 354、sections 513、terrain 898、entities 435、world_hash 720、container 1408、migrate 715、replay 1197、fixture 588、lib 116、tests 610、bench 383）与 `wc -l` 逐一相符；测试数/分布/基准数字/版本与 `run1..3.txt` 相符；open 9 项诚实（blake3 临时、wb_api 待接、段占位/18C/事件/roster 最小、压缩未做、keyframe/external 完整版、迁移仅 v0→v1、原子写/备份/坏档、性能口径、夹具地形）。open 未列项：`HashCadence`（P1-3）、段 `version` 未校验（P2-3）、replay `build_hash`/大 tick（P2-8/9）、18A 维度上限（P1-2）、`wb_api` 类型形状冲突（§7）。

---

## 7. 可合并性（检查项 7）— **PASS（无阻塞；合并后有 5 个对齐点）**

### 7.1 冲突面
- 分支自 `9f9c76d` 仅改：`Cargo.lock`（+1 行 `wb_save` 的 `wb_world` 依赖）、`crates/wb_save/**`（12 src + tests + example + results + Cargo.toml）、`docs/I4_WBSAVE_REPORT.md`（新文件）。
- `main`（`9d94a75`）自 `9f9c76d` 改：`Cargo.toml`（members 加 `wb_mod/wb_net/wb_narrative`）、`Cargo.lock`（+27 行新包）、`.github/workflows/ci.yml`、`README.md`、`docs/*`（`DEV_STANDARDS` v1.1 等）、`crates/wb_core/**`（ids/sys/rng/fixed/hash/slotmap）、`crates/wb_api/**`（完整纯类型：`StateHash/PartsHash/SaveSectionProvider/SnapshotSource/Command/CommandKind/SaveError` 等）、`crates/wb_world/**`（`WorldMap` 主名 + `WorldGrid` 别名、`set_water`/`write_cell` 自动清 `FLAG_FRESH`、`eco` 槽位索引、属性测试）、新增 `wb_mod/wb_net/wb_narrative` 占位 crate。
- **同文件源码零重叠**（分支未动 `wb_core/wb_api/wb_world/Cargo.toml/docs/DEV_STANDARDS`；main 未动 `crates/wb_save`）。唯一双边文件是 `Cargo.lock`：分支 hunk 在 `wb_save` 依赖表（base 第 64 行附近），main 在 `wb_path` 前插入 3 个新包（第 42–68 行）；3-way 可能自动合并或需手动解 —— 直接以 `cargo check`/`cargo metadata` 重新生成即可，无风险。

### 7.2 实跑合并验证
- 在仓库外临时目录以 `git -C game archive main` 解出 main，再覆盖 `git -C worktrees/i4-wbsave archive 77c7fb7 crates/wb_save docs/I4_WBSAVE_REPORT.md`，用独立 `CARGO_TARGET_DIR` 跑 `cargo test -p wb_save`：**编译零错误、零 warning，43 lib + 9 集成 + 2 doctest 全过**（~3.7 s）；`crates/wb_save` 源码无需任何改动即可在 main 的 `wb_core`/`wb_world`/`wb_api` 上工作（`WorldGrid` 别名保留、`write_cell` 的 `FLAG_FRESH` 同步与夹具生成地形不冲突、`SplitMix64/mix64` API 未变、`ChunkHot` 各列访问器未变）。临时目录已删除，未触碰仓库。

### 7.3 合并后需对齐点（建议合并后紧随 `i4-wbsave-fix` 任务）
1. **`wb_api` 类型统一（最重要）**：main 的 `wb_api::StateHash`/`PartsHash`（`crates/wb_api/src/command.rs:282-345`）与 `wb_save::StateHash`/`PartsHash` 同名不同形：wb_api `PartsHash` 为 **8 部件 × 32 B**（terrain/roster/items/jobs/realms/weather/elements/events），wb_save 为 **10 部件 × 16 B**（roster/fauna/custody/jobs/realms/terrain/weather/elem/facts/rng；`world_hash.rs:64-90, 216-267`）；`StateHash.tick` 在 wb_api 是 `Tick`，wb_save 是 `u64`。需主进程/12 章裁决唯一形状（12 §8 写 10×16 B 截断；R0 `TYPE-17` 仅列“地形/名册/物品/工单/政权/天气/元素/事件等”未定长度），然后 `wb_save` 改为消费/再导出 `wb_api` 类型；NWRP `StateHash` 记录体（`world_hash[32]+parts[160]`，200 B）与 `ReplayFile` 编码随之调整（若改 8×32 B 则 296 B，需 record version 或 NWRP minor 兼容）。
2. **`Command`/`SaveSectionProvider`/`SnapshotSource` 接入**：`wb_save::ReplayCommand`（`replay.rs:71-84`）为最小命令模型，`SaveBuilder/SaveReader` 直接读 `WorldMeta/WorldGrid`/`TestEntity` 而非 `SaveSectionProvider`；合并后应按 `C-03/CRATE-10` 经 `wb_api::SaveSectionProvider` 取模拟段（报告 open #2 已列，排后续任务）。
3. **`SaveError` 重名**：`wb_save::SaveError`（`error.rs:269-313`）与 `wb_api::SaveError` 同名；下游同时 `use` 时需别名或统一（建议 wb_save 的 I/O/构建错误改名或封装 wb_api 的）。
4. **`WorldMap` 命名**：新代码建议改用 `WorldMap`（`WorldGrid` 仅为别名）；`wb_save` 现全用 `WorldGrid`，可顺手替换并更新文档（非阻塞）。
5. **文档口径**：`docs/I4_WBSAVE_REPORT.md`/`sections.rs` 的 `v0.2 → v0.3`；open #1 改写为依赖白名单裁决事项（P2-14）；`HashCadence` 归属（wb_core 常量 + 回放头，见 P1-3）需与 `r1-ch26` INBOX 冲突项（HashCadence 默认值）一并裁决。

### 7.4 合并顺序建议
1. `main` 已含 `fix/i0-contract`（`9d94a75`）与 `feat/i1-wbworld` 的 d795002（`WorldMap` 别名/`FLAG_FRESH` 修复）；分支已基于 9f9c76d，**无需 rebase 源码**，直接 `git merge main` 到 `feat/i4-wbsave`（或 rebase），解决/重生成 `Cargo.lock` → 跑 `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked` 与 `deps` job 断言（wb_save 直接依赖须为 `{wb_core, wb_api, wb_world, wb_data}` 子集——当前 Cargo.toml 合规）。
2. 合并前（或紧随补丁）修 **P1-1（RLE 长度防溢出）**、**P1-2（18A 维度上限）**、**P1-3（`HashCadence` + 文档）**；三条均可在 `crates/wb_save` 内完成并各补 1 条测试，不动他人 crate。
3. 再开 `i4-wbsave-fix`：`wb_api` 类型统一 + R0 v0.3 文档 + P2 清理（`UnsupportedSectionVersion`、segment flags 校验、replay `build_hash`/tick 上限、golden 夹具、21/22 状态、parts 命名、commit 类型 `impl` 规范化——main `DEV_STANDARDS v1.1` §9 已禁用 `impl` 类型，由主进程合并时处理）。

---

## 8. 问题清单

### P0
- 无。

### P1
| ID | 问题 | 位置 | 修法 |
|---|---|---|---|
| P1-1 | RLE 解码 `pos + len` 未防溢出，恶意 run 长度触发调试溢出 panic / release 切片 panic | `crates/wb_save/src/terrain.rs:338-342` | `if len == 0 || len > CHUNK_CELLS - pos { BadRle }`；补 `t0_rle_plane_rejects_huge_run_length_without_panic` |
| P1-2 | `decode_18a` 信任 u32 宽高，无块数/边上限；RLE 全零可致数十 GB 分配绕过 `MAX_SECTION_RAW` | `terrain.rs:398-411`；`wb_world/src/grid.rs:125-141`（无上限） | 解码前校验 `chunk_count * 16 KiB ≤ MAX_SECTION_RAW` 或显式 `MAX_TERRAIN_EDGE`（如 4096），超限 `DecodeLimit{section:"terrain.18A"}`；补测试 |
| P1-3 | 缺 `HashCadence` 配置/默认 400/回放头字段；`world_hash.rs:11` 称 StateHash 每 50 tick 而 `StateHash::compute` 为全图 `world_hash`+`parts`，与 M-08-2 冲突风险 | `world_hash.rs:10-12, 254-266`；`replay.rs:148-169, 888-943`；报告 open 未列 | 加 `HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 默认常量和回放头字段/选项；改文档与 `replay.rs` 说明；补默认 400 测试 |

### P2
| ID | 问题 | 位置 |
|---|---|---|
| P2-1 | `in_world_hash` 标记与实现/R0 不一致：段 2 标 false 却入 `world_hash`；段 5/6 标 true 但 R0 §3.4 列“否”（12 §8 列“是”） | `sections.rs:144-150, 168-183`；`world_hash.rs:369-378, 374` |
| P2-2 | 模块/报告仍引 `CONTRACTS-R0 v0.2`；16C 注释漏 `Embers/PowerState` | `sections.rs:1, 82`；`migrate.rs:11, 16`；报告 `:4, 58` |
| P2-3 | 段 `version` 读入未校验；`InvalidKind::UnsupportedSectionVersion` 定义未用 | `container.rs:598-604, 862-878`；`error.rs:65` |
| P2-4 | 段 flags 与载荷/头不互验（18 段 terrain flags、meta flag；`peek_meta` 不拒 zstd/lz4、`end+40` 未 checked）；缺失占位段被当空未注明 | `container.rs:896-925, 786-838`；`terrain.rs:360-395` |
| P2-5 | `parts_hash` 命名错位（fauna=暖层、custody=时钟/高水位）且 10×16 B 与 main `wb_api::PartsHash` 8×32 B 冲突 | `world_hash.rs:434-450`；`wb_api/src/command.rs:282-345` |
| P2-6 | 报告校验顺序描述与实现顺序略异；save-bench 对照注“64×64、无 varint”忽略原型 side32（1.488×） | 报告 `:54` vs `container.rs:612-635, 928-985`；`prototype-results-save.md:34` |
| P2-7 | 段 21/22 标 `Real` 实为原始透传（无记录结构解码），建议 `Partial`/`PassThrough` | `sections.rs:296-311`；报告 `:83-84` |
| P2-8 | replay 不验 `header.build_hash`、不验 `tick_hz/dt_ms/ticks_per_year`、flags↔records 不互验、`End` 后记录静默忽略 | `replay.rs:592-606, 706-878` |
| P2-9 | 恶意大 tick 使 `while sim.tick() < rec.tick { step() }` 近似无限循环；无 tick/记录上限 | `replay.rs:797-799` |
| P2-10 | verify 13.7 vs 原型 32.2 ms 的提速部分因文件更小/段更少，未在 verify 行注明 | 报告 §6 表 |
| P2-11 | 1024²/2048² 集成与基准的 `TestSim` 事件为空，事件仅 64²/100 条单测覆盖 | `tests/save_contract.rs:22-84`；`fixture.rs:281` |
| P2-12 | 无 golden 哈希/字节布局夹具；`world_hash`/容器字节仅同运行自洽（切换 blake3/重构时无法发现格式漂移） | `tests/save_contract.rs`、`world_hash.rs` 测试 |
| P2-13 | blake3 单测缺 `t0_` 前缀；commit 类型 `impl(I4)` 不符合 DEV_STANDARDS v1.1 §9（Conventional Commits，禁用 `impl`） | `blake3.rs:375, 425`；commit `77c7fb7` |
| P2-14 | open#1 “待 wb_core blake3 合并后切换”与 main 现状不符（wb_core 明确留待 I3/I4 评审；CI `deps` 仍零第三方依赖门禁） | 报告 `:160`；main `wb_core/src/hash.rs`；`.github/workflows/ci.yml` `deps` |
| P2-15 | 小：`load()` 对 6–7 字节 legacy 返回 `MigrationFailed` 而非 `Truncated`；`SaveReader::open` 的 `data_start + FOOTER_BYTES` 未 checked（64 位安全） | `container.rs:560-575, 933-952` |

---

## 9. 建议与附录

- **推荐处置**：合并 `feat/i4-wbsave`（先 `git merge main` / 重生成 `Cargo.lock`），合并前或紧随补丁修 P1-1/P1-2/P1-3 并重跑门禁与 bench；随后 `i4-wbsave-fix` 处理 `wb_api` 类型统一与 P2。本次审校不改代码、不做 git 写；已在 `synthesis/blueprint/INBOX.md` 追加 1 条（from=`impl-review-i4-wbsave`）。
- **复核命令**（均已只读执行）：
  - `cargo fmt --check`；`cargo clippy --workspace --all-targets -- -D warnings`；`cargo test --workspace`；`cargo test -p wb_save`；
  - `cargo run --release -p wb_save --example bench_save`（`CARGO_TARGET_DIR=E:\rust\target-review-wbsave`）；
  - 合并检查：`git -C game archive main | tar -x -C E:/rust/mergecheck-i4` + `git -C worktrees/i4-wbsave archive 77c7fb7 crates/wb_save docs/I4_WBSAVE_REPORT.md | tar -x -C …` → `cargo test -p wb_save`（临时目录已删）。
- **关键文件**：
  - `E:/新worldbox项目调查/game-worktrees/i4-wbsave/crates/wb_save/src/{sections,container,terrain,world_hash,replay,migrate,entities,codec,error,blake3,fixture,lib}.rs`
  - `E:/新worldbox项目调查/game-worktrees/i4-wbsave/crates/wb_save/tests/save_contract.rs`、`examples/bench_save.rs`、`results/run1..3.txt`
  - `E:/新worldbox项目调查/game-worktrees/i4-wbsave/docs/I4_WBSAVE_REPORT.md`
  - `E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md`（v0.3）§3.4/§3.1/§4.4/§4.6
  - `E:/新worldbox项目调查/参考项目/从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md` §6–§10
  - `E:/新worldbox项目调查/参考项目/synthesis/blueprint/SHARED_CONTEXT.md` §11 M-08-2

---

## 复验（`2ddd284` / `main 1736fc8`）

> 复验对象：主仓 `E:/新worldbox项目调查/game`（`main`；`1736fc8` = merge I4，其后 `795c18b` 等未再改 `crates/wb_save/**` 与 `docs/I4_WBSAVE_REPORT.md`）。修复提交 `2ddd284`（17 文件 / +1994 −687：`src/{terrain,world_hash,replay,container,sections,error,entities,migrate,fixture,blake3,lib}.rs`、`tests/save_contract.rs`、`examples/bench_save.rs`、`results/run1..3.txt`、`docs/I4_WBSAVE_REPORT.md`）。只读复验，未改代码；复核后 `git status --short` 为空。
> 独立复核：`cargo fmt --check` → OK；`cargo test -p wb_save --locked` → **53 lib + 10 集成 + 2 doctest = 65 passed, 0 failed**；`cargo clippy -p wb_save --all-targets --locked -- -D warnings` → OK；`crates/wb_save/Cargo.toml` 仍仅 `wb_core/wb_api/wb_data/wb_world` 路径依赖（零第三方，符合 main CI `deps`）；`grep -rnE '\bunsafe\b' crates/wb_save/{src,tests,examples}` 零命中；`CARGO_TARGET_DIR=E:\rust\target-review-wbsave2`。

### R-0 结论
**P1×3 全部真实闭合；P2×15 抽查确认落实；无回归、无新增 P0/P1/P2 阻塞。复验通过（8.3 → 8.9/10）。** 余 4 条非阻塞观察（P3，见 R-4）。

### R-1 P1-1（RLE 解码溢出）— **闭合**
- `crates/wb_save/src/terrain.rs:356-362`：`if len == 0 || len > CHUNK_CELLS - pos { BadRle }`，仅减法比较；`pos` 初值 0 且每次 `pos += len`（`len <= CHUNK_CELLS - pos`）→ 恒有 `pos <= 1024`，无溢出/下溢；随后 `dst[pos..pos + len]` 安全。
- 回归：`t0_rle_plane_rejects_huge_run_length_without_panic`（`terrain.rs:927-971`：`u64::MAX`/`u64::MAX-1`/`u32::MAX`/`1<<63`、`pos=1023 len=2`、`runs=u64::MAX` 截断流）与 `t0_18a_fuzz_style_mutations_and_truncations_never_panic`（`:1010-1057`：逐长度截断 + 400 次确定性变异 + 恶意头）均通过，无 panic。

### R-2 P1-2（18A 维度无上限）— **闭合**
- `terrain.rs:95-98, 425-444`：`MAX_TERRAIN_EDGE = 4096`、`MAX_TERRAIN_CHUNKS = 16_384`（`16384×1024×16 = 256 MiB = MAX_SECTION_RAW`，单测自洽断言 `:1002-1005`）；`decode_18a` 在 `WorldMap::new` **之前**校验 `0 < width,height <= 4096` 与 `chunk_count <= 16_384`，超限返回 `DecodeLimit{section:"terrain.18A"}`。
- 回归：`t0_decode_18a_rejects_oversized_dimensions`（`terrain.rs:973-1008`：`65536×32768`、`4096+32×32`、`u32::MAX`、0 边）与容器端到端 `t0_malicious_18a_dimensions_rejected_via_container`（`container.rs:1449-1491`：哈希自洽恶意档 → `DecodeLimit{declared:65536, actual:4096}`）均通过；不再触发 GiB 级分配。上限 4096² 覆盖 R0 最大档 2048²（含压力档），已写入报告 §2.2。

### R-3 P1-3（`HashCadence` / 轻量 `StateHash`）— **闭合**
- `world_hash.rs:109-230`：`HashCadence::{Every(u64), OnSave, OnCommand, OnCheckpoint}`，`Default = Every(400)`（`DEFAULT_WORLD_HASH_INTERVAL=400`），`due(tick, command_applied)`；`encode/decode` 为 `(kind u8, every u32)` 并写入 NWRP 头（`replay.rs:244-246, 469-473`，偏移 `NWRP_SNAP_LEN_OFFSET=179`/`NWRP_SNAPSHOT_OFFSET=183` 与实现一致）。
- **轻量 `StateHash` 不扫全图**：`state_hash_light`/`parts_hash_light`（`world_hash.rs:550-685`）只采样 7 个固定锚点 + 64 个 `(seed,tick)` 派生格、32 个等距实体、事件尾部 ≤4 条、暖层 ≤8 个已分配块（遍历 `eco` 块槽 ≤1024@2048²）、时钟/`world_id`/高水位；折叠域 `WBL1`，与全图 `world_hash` 域分离（`light.world_hash != full.world_hash`，`t0_light_state_hash...` `:967-1015` 验证且改样本可见）。全图 `compute_full_state_hash`/`world_hash` 只在 `HashCadence` 到期点、keyframe、`End` 调用。
- **回放分轨**：`record_replay(sim, build_hash, ticks, cmd_seed, cadence, keyframe_every)`（`replay.rs:1037-1093`）：每 50 tick 记 kind 8 `LightStateHash`（`sim.state_hash_light()`），按 `cadence.due(now, command_applied)` 记 kind 2 全图 `StateHash`（`sim.state_hash()`），`End` 一次全图；`verify` 对 kind 8 比对轻量采样哈希（`:939-950`）、kind 2 比对全图（`:925-938`）。测试 `t0_replay_default_cadence_is_400_not_50`（`replay.rs:1143-1186`）：默认 400 tick 内 **1 次全图 + 8 次轻量**；`OnCommand` 命令驱动；`OnSave` 录制中 0 全图；`t0_replay_record_verify_roundtrip_small` 断言 full 4/light 8。文档（`world_hash.rs:1-44`、`replay.rs:1-45`、报告 §3–§4）已区分“轻量 `StateHash`（50 tick）/全图 `world_hash`（400 tick 或命令驱动）”，不再称 `StateHash::compute` 每 50 tick 全图。默认路径无 50 tick 全图哈希。

### R-3.1 其它修复抽查（P2 与对齐）
- **`wb_api` 对齐**：`lib.rs:73` / `world_hash.rs:45` `pub use wb_api::{PartsHash, StateHash}`（8×32 B；`tick: Tick`）；`encode/decode_parts_hash`（256 B）、`encode/decode_state_hash`（296 B）；NWRP StateHash 记录体 288 B 且 kind 2 解码兼容 32 B 无 parts（`replay.rs:536-561`）；`parts_hash` 命名与 `wb_api` 8 字段一致（`elements` 临时承载 18B 暖层，报告 §3/open #3 注明）；`TestSim` 实现 `wb_api::SnapshotSource`（`fixture.rs:457-465`）；`Hasher` 实现 `wb_core::hash::Digest32`（`blake3.rs:358-372`）；`WorldMap` 替换 `WorldGrid`；`SaveError`→`BuildError` + `From<BuildError> for wb_api::SaveError`。
- **P2-1**：段 2 `in_world_hash=true` 并注释按 12 §8（`sections.rs:147-154`），单测集合更新（`:471-478`）；**P2-2**：文档统一 v0.3、16C 补 `Embers/PowerState`（`sections.rs:82`）；**P2-3**：已知段 `version > SECTION_VERSION` → `UnsupportedSectionVersion`（`container.rs:640-644`，测试 `t0_section_version_and_flags_checked`）；**P2-4**：`FLAG_META_JSON ↔ meta_len`、18 段 flags↔codec 互验、`peek_meta` 拒绝 zstd/lz4/上限（`container.rs:599-601, 836-841, 978`）；**P2-7**：`SectionStatus::PassThrough`（`sections.rs:106, 305, 313`）；**P2-8**：`expected_build_hash`、时间基 >0、flags↔记录、`End` 后无记录（`replay.rs:451-471, 500-513, 595-600`）；**P2-9**：`max_tick_gap`（默认 `MAX_REPLAY_TICK_GAP=1_000_000`，`replay.rs:700, 905-912`）；**P2-11**：1024²/2048² 集成与基准注入 100 事件（`tests/save_contract.rs:22-35, 60-70`、`examples/bench_save.rs:53`）；**P2-12**：金样 `t0_golden_world_hash_and_container_bytes`（`tests/save_contract.rs:634-680`，钉 `world_hash`/轻量 hash/34,265 B/`file_hash`）；**P2-13**：blake3 单测更名 `t0_*`、提交用 `fix(I4)`；**P2-15**：`t0_short_legacy_header_is_truncated`（`migrate.rs:687-700`）、`checked_add`。
- **基准/报告**：`results/run1..3.txt` 已刷新含 `light_checks=200`/`tamper_diverge_tick=50`（run3：1024²/20k 5,740,162 B、57.8/13.4/49.2/22.7 ms；2048² 244.6/60.4/217.6/121.3 ms；回放 0.1145 ms/tick、25 全图+200 轻量；迁移 0.293 ms），与报告 §6 表（三次中位 57.8/14.1/51.0/22.7；234.0/55.8/214.3/93.2；0.115 ms/tick）一致；报告 §0 修复表、§7 测试数（65）与代码一致。

### R-4 观察项（P3，不阻塞）
1. **NWRP 头布局变更未升版本**：在 `NWRP_VERSION = 1` 内插入 `hash_cadence`（5 B，`snap_len` 偏移 174→179）。与修复前 `77c7fb7` 的 v1 录制不兼容（仅本任务在飞版本、未发布；报告 §4 已写新布局）。建议在 12 章冻结 NWRP v1 前确认该字段为 v1 正式布局，或在报告 open 注明“旧 77c7fb7 录制不兼容”。
2. **`ReplaySim::state_hash_light` 默认回退全图**：trait 默认实现返回 `self.state_hash()`（全图 `world_hash`，`replay.rs:679-688`）；`TestSim` 已覆盖，但未来 `wb_sim` 实现若忘记覆盖，会在每 50 tick 做全图哈希。文档已标“模拟实现应覆盖为采样/折叠”；后续可考虑改为必选方法或 debug 断言。
3. **`max_tick_gap` 默认 1,000,000**：合法但超稀疏（两条记录间隔 >100 万 tick）的录制默认被拒，可通过 `ReplayOptions.max_tick_gap` 调大；已文档化，提示 `wb_headless replay` 暴露该选项。
4. **`HashCadence::OnCommand` 成本**：命令密集时每个带命令的 tick 触发全图 `world_hash`（契约“命令驱动”使然，非默认）；建议 12 章/调用方明确其用于低命令率场景，默认保持 `Every(400)`。`HashCadence` 暂落 `wb_save`、待上移 `wb_core`（报告 open #8，与 `r1-ch26` INBOX HashCadence 冲突项一并裁决）。
