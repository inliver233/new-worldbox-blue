# 独立审校报告：V0-03 存档往返 / V0-04 内容包组装 / V0-17 编年史视图（task `review-v0-03-04-17`）

> **审校对象（三分支，只读）**：
> 1. `feat/v0-03-save-roundtrip @ e5d3b1e`（基线 `feat/v0-01-wbapi-contracts @ 45353a2`；worktree `E:/新worldbox项目调查/game-worktrees/v0-03-save-roundtrip`）：`crates/wb_save/src/{session_io.rs, session_io/state.rs, session_io/store.rs, terrain.rs, lib.rs}`、`tests/session_roundtrip.rs`、`examples/bench_session_io.rs`、`results/session_io_run{1..3}.txt`、`docs/V0_03_SESSION_SAVE_ROUNDTRIP_REPORT.md`（11 文件 / +5509 −9）。
> 2. `feat/v0-04-content-bundle @ 9abccab`（含 `0ff9303` 合并 main `46f4fda`；基线 `feat/v0-01-wbapi-contracts @ 45353a2`）：`crates/wb_data/src/{source.rs, load.rs, lib.rs}`、`crates/wb_data/tests/content_pack.rs`、`crates/wb_sim/src/content/{mod,bundle,tables}.rs`、`crates/wb_sim/src/lib.rs`、`crates/wb_sim/examples/content_bench.rs`、`crates/wb_sim/tests/content_bundle.rs`、`crates/wb_sim/tests/fixtures/mini_content/**`、`crates/wb_api/src/content.rs`、`content/README.md`、`docs/V0_04_CONTENT_BUNDLE_REPORT.md`（20 文件 / +2938 −35）。
> 3. `feat/v0-17-chronicle-feed @ 78de5c3`（基线 `feat/v0-01-wbapi-contracts @ 45353a2`）：`crates/wb_sim/src/{chronicle.rs, chronicle/recorder.rs, chronicle/templates.rs, chronicle/bench.rs, lib.rs}`、`crates/wb_sim/tests/chronicle_feed.rs`、`crates/wb_sim/results/chronicle_run{1..3}.txt`、`docs/V0_17_CHRONICLE_FEED_REPORT.md`（10 文件 / +6140）。
>
> **main 快照**：审校期间 main 由 `b0eeaf6`（已合 `feat/v0-01-wbapi-contracts` 修复版 `03a2593`）推进到 `a84e261`（+`9a12f0e` M-14 哈希单源 / `GEN_VERSION=3` / patrol-C 修复）。合并兼容性实验在临时 detached worktree 上对 `b0eeaf6` 实跑；对 `a84e261` 重新跑 `git merge-tree` 结论完全相同（见 §4）。三分支 tip 审校期间未变；三分支 worktree 审校结束均 `git status --short` 空（只读，未改分支源码/未合并/未 push）。
> **权威依据**：`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（§2/§3、§4.2 V0-03/04/17 行）、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.2（`C-03/SAVE-00..22`、SAVE-18 T-12、`TYPE-05/20`）、`synthesis/qa/master-rulings-r0-v04.md`（C-02/C-07/C-11/C-12/C-14/C-18 等）、`synthesis/qa/impl-review-v0-01-wbapi-contracts.md`（P1×4 及修复复验 §11）、`game/docs/V0_01_WBAPI_CONTRACTS_REPORT.md`（含 §8.3 下游适配清单）、`game/docs/I4_WBSAVE_REPORT.md`、`game/docs/I6_CONTENT_REPORT.md`、`game/docs/I6_STORY_REPORT.md`、`synthesis/qa/content-ui-strings-audit.md`（模板 key 零重叠的独立佐证）。
> **环境**：`rustc 1.100.1`（`E:/rust/cargo/bin`）；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`；审校 target 根 `E:\rust\target-review-v03417`（各分支/合并树用其下独立子目录，见 §10 备注）。

---

## 0. 结论与评分

| 分支 | 结论 | 可合并到当前 main？ | P0 | P1 | P2 | 评分 | 一句话 |
|---|---|---|---|---:|---:|---:|---:|---|
| `feat/v0-03-save-roundtrip @ e5d3b1e` | **有条件通过** | **否（先打适配补丁）** | 1 | 3 | 8 | **7.5/10**（分支自身 8.5 / 合并就绪 6.5） | 容器/段编码/损坏拒载/Store 实现扎实、基准与测试可信；但基于 v0-01 修复前基线，合入 main 编译失败（`SaveMetaView.rule_hash`、`TerrainPlane.elem`），且段 3 归属 / `format_major/minor` / 段 18 `terrain()` 回退与 v0-01 修复契约不一致；18D `gen_meta` 与 R0 T-12 语义冲突待裁。 |
| `feat/v0-04-content-bundle @ 9abccab` | **有条件通过** | **否（解 1 处测试冲突 + 补 3 字段）** | 1 | 1 | 7 | **8.5/10**（分支自身 8.8 / 合并就绪 8.2） | 真实 `content/` 0 error/44 warnings、101+62 物种/52 神力/26 群系/8 模板、`data_hash=be1298…db7c` 复跑逐字一致；loader 侧布局修复干净；合并 main 仅 `wb_api/src/content.rs` 测试块冲突 + `bundle.rs` 缺 `line/col`/`params`/`rule_count` 3 字段（按 v0-01 §8.3 补丁实测全绿）；与 v0-17 模板 key 零重叠。 |
| `feat/v0-17-chronicle-feed @ 78de5c3` | **有条件通过** | **否（去 2 个重复根重导出）** | 1 | 2 | 7 | **8.5/10**（分支自身 8.8 / 合并就绪 8.0） | `SimChronicle` 实现完整、22 测试与 600 tick 场景有效、基准数字核对一致；合入 main 因根重导出 `HazardKind`/`WeatherKind` 与 `wb_sim::wx` 重复而 E0252（删去后 `wb_sim` 全测试绿）；镜像枚举与 wx 双定义、content 8 条模板 key/占位符错位待闭合。 |

**总评**：三分支各自在基线 `45353a2` 上均为高质量、可验证的交付（fmt/clippy/测试/基准全过），**但均不能直接合入当前 main**：v0-03/v0-17 因基线早于 v0-01 修复（`SaveMetaView.rule_hash`/`TerrainPlane.elem`）与 main 新增 `wb_sim::wx`；v0-04 因 `wb_api::content` 在 v0-01 修复中新增字段。三者的合并修复量都很小且已在临时 worktree 实测确认路径（§4）。建议主进程按 **v0-04 → v0-17 → v0-03** 顺序（或并行打小补丁）合并，并把「合并后编译/测试」纳入 merge runner 硬门禁。

---

## 1. 分支一：`feat/v0-03-save-roundtrip @ e5d3b1e`

### 1.1 交付物与正确性（审查要点 ①）

- **范围**：只改 `crates/wb_save/**` + 报告；未改 `wb_api`/`wb_world`/`wb_sim`/`wb_app`/`wb_headless`；`Cargo.toml`/`Cargo.lock` 未动（零新外部依赖）；`wb_save` 不依赖 `wb_sim`（`wb_api::save::SessionSaveSource` 端口倒置成立）；`#![forbid(unsafe_code)]`。
- **`WbsvCodec` 实现 `SaveCodec`**（`session_io.rs:1587-1804`）：`encode/decode/peek` 映射为 `SaveError(code)`；细粒度 `*_detailed` + `summarize` 用 `SessionIoError`（`Load(LoadError)` / `Input(String)` / `Source(SaveError)` / `Store(StoreError)`），错误码 `E-SAVE-CORRUPT/VERSION/INPUT/IO/SLOT/NOT-FOUND` 稳定。`WbsvCodec` 零状态 `Copy + Default + Send + Sync`，对象安全（`Box<dyn SaveCodec + Send + Sync>` 测试 16）。
- **容器**：复用 I4 `SaveReader::open`（magic/版本/flags/TOC 升序/范围/逐段 `section_hash`/`file_hash`/`file_len`）与 `assemble_container`/`build_header_body`；段 0/1/2/4 自动生成，段 18 必需并校验 18A 维度==`meta.size`、chunk_side==32、codec 字节合法、18D 可解码（`terrain_payload_flags` `:1468-1510`）；段 18 TOC flags 由 18A codec 派生（RLE/DELTA/RAW）；未知段 `>22` 带 `SFLAG_UNKNOWN_OK` 透传；缺省已知段写空占位 `SFLAG_PLACEHOLDER`。**正确**。
- **段编码**：段 5 clock 32 B（`tick,epoch,seq,world_seed`）、段 6 highwater 13×u64=104 B、段 7 `WBR2` v1（107 B `PersonRecord` + 家庭表，严格升序/ID≠0/位域保留位校验）、段 8 `WBK2` v1（20 B `KinEdge`，`(from,to,kind)` 严格升序）、段 11 `WBJ2` v1（40 B `JobRecord` + 18 B `Cooldown`，`(owner,kind)` 升序）、段 14 复用 I4 44 B `EventRecord`（`encode_events/decode_events`）、段 16 TLV 子区 16B `WBE2`（36 B `SettlementEco`）/16C `WBW2`（16 B `WeatherCell`、29 B `HazardRecord`、25 B `ScheduledOpRecord`，严格升序）、段 18 TLV 18A RLE + 18B 暖层 + 18D（8 B 旧格式或 `"GM"+len+bytes` 扩展块）。所有解码带 `MAX_*` 上限、`DecodeLimit`、`TrailingBytes`、`UnsortedIds` 校验（`session_io.rs:369-1372`）。**逐段审读未发现越界/错位/静默截断**。
- **`gen_meta` 扩展块**（`:160-229`, `terrain.rs:632-690`）：`"gm"` v2 字节布局自洽；旧 8 B 18D 兼容（`decode_18d` 签名不变）；魔数错→`BadSubzone`，长度超剩余→`DecodeLimit`，尾字节→`TrailingBytes`；测试 `t0_gen_meta_roundtrip_and_rejects_bad_magic`、`t0_18d_ext_legacy_and_extended_roundtrip` 有效。
- **`SaveStore`**（`session_io/store.rs`）：`MemorySaveStore` + `FsSaveStore`（`<slot>.wbsv`，`.tmp-<pid>-<counter>` → `write_all` → `sync_all` → `rename`，失败清理临时文件）；槽位名 1–64 ASCII 字母数字 `_`/`-`，拒路径分隔符/前导点/空白/非 ASCII/Windows 保留设备名（`CON/PRN/AUX/NUL/COM1..9/LPT1..9`）；`list` 忽略非 `.wbsv`/点开头/非法槽位，损坏档 `meta=None, error=Some(code)` 不中断列表；`save_session/load_session/verify_session_bytes` 便捷函数。测试 9/10/11 覆盖 CRUD、覆盖写、损坏档、非法槽位、根为文件、目标被目录占用且清理临时文件。**正确**。
- **损坏/截断/版本**：测试 4（段 5/7/8/11/14/16/18 中部 1 字节翻转→`ChecksumMismatch{Some(id)}`、footer hash→`ChecksumMismatch{None}`、file_len→`FileLenMismatch`、magic→`BadMagic`、major→`UnsupportedVersion`、flags→`BadHeader`、TOC→错误，原字节不变）、测试 5（11 个截断点 + 追加尾字节）、测试 6（major 0/2、minor 1、源声明 major 2 拒绝）均有效。
- **夹具 `SessionState`**（`session_io/state.rs`）：确定性构造（`wb_core::mix64` + `fixture::generate_terrain/seed_eco`）、`advance/step_once` 确定性演进（需求/情绪/健康/移动/地形编辑/经济周期/天气/灾害/预约/工单/冷却/事实）、`from_loaded` 还原；`PartialEq` 忽略记录值 `gen_meta.world_hash`；`write_sections` 编码一次地形（`EncodedParts`）供哈希与段 18 共用。**设计合理**。
- **DA-06（夹具层）**：测试 3 `n∈{0,17,40,100}` save@N→load→续跑 10 tick 与不中断一致（state/world_hash/再编码字节），测试 2 字节确定性、测试 19 金样（`21,517 B` / blake3 `3471c293…a281`）、测试 18 1024²/20k（`8,080,244 B = 7.71 MiB`，实测 decode/from_loaded 相等、world_hash 一致）。**通过**。注意测试 18 只硬断言 `<16 MiB`（未硬断言 ≤8 MiB，报告如实写“打印是否 ≤8 MiB”），符合“诚实”口径。

### 1.2 与当前 main 的兼容性（审查要点 ②）— **P0-1：编译失败**

`git merge-tree main(b0eeaf6 / a84e261) feat/v0-03-save-roundtrip` 文本无冲突（仅 `wb_save/src/lib.rs` 自动合并）。但在临时 worktree 实跑 `cargo check -p wb_save --all-targets --locked`：

```text
error[E0063]: missing field `rule_hash` in initializer of `SaveMetaView`  (session_io/state.rs:653)
error[E0063]: missing field `elem` in initializer of `TerrainPlane`        (session_io.rs:1410)
error[E0063]: missing field `rule_hash` in initializer of `SaveMetaView`  (session_io.rs:1749)
error[E0063]: missing field `rule_hash` in initializer of `SaveMetaView`  (session_io.rs:1830)
```

测试字面量同样需补字段（静态定位）：`tests/session_roundtrip.rs:490`（`TerrainPlane` 缺 `elem`）、`:781` 与 `:883`（`SaveMetaView` 缺 `rule_hash`）。根因：v0-01 修复（`b205c9e`，已随 `b0eeaf6` 入 main）给 `SaveMetaView` 增加 `rule_hash`、给 `TerrainPlane` 增加 `elem`。v0-03 交付时基线为 `45353a2`（修复前），报告未提示需适配。

**语义兼容缺口（即使补字段也需改，见 P1-1/P1-2）**：
1. **段 3 归属**：v0-01 修复契约（`wb_api/src/save.rs` 模块文档）冻结「段 0–4 归 `SaveCodec`，来自 `SaveMetaView`（`world_id`/`rule_hash`/`content_hash` 单一真源；`write_sections` 写 2–4 会被忽略）」。v0-03 的 `SectionCollector::write_section`（`session_io.rs:1559-1576`）拒绝 0/1/2/4 但**允许源写 3**，`encode_detailed`（`:1630-1642`）优先取源段 3、缺省全 0，**从不读 `meta.rule_hash`**；`SessionState` 因此把 `rule_hash` 写在 `write_sections` 而非 `meta()`。需改为：`meta.rule_hash` 写入段 3；源写 2–4 忽略（或至少 3 忽略）。
2. **`format_major/minor` 约定**：v0-01 修复文档（P2-11）：`SessionSaveSource::meta()` 的 `format_major/minor` 仅为建议（可 `0/0`），`SaveCodec::encode` **必须忽略它们**并以 `wb_save::FORMAT_MAJOR/MINOR` 写头；`decode`/`peek` 返回头中真实版本。v0-03 `encode_detailed`（`:1599-1605, :1692`）却：`meta.format_major != FORMAT_MAJOR` → 返回 `UnsupportedVersion`（`E-SAVE-VERSION`），并用 `meta.format_minor` 作为容器 minor。按新契约实现 `meta()` 的 V0-02 `SimSession`（填 0/0）将**无法保存**；测试 `t0_decode_rejects_unsupported_and_legacy_versions` 中「源声明 major 2 → 编码拒绝」也与新契约冲突，需同步改写。
3. **段 18 回退 `SessionSaveSource::terrain()` 未实现**：v0-01 修复契约规定段 18 可选——`write_sections` 未写 18 时 `SaveCodec::encode` 必须用 `src.terrain()` 返回的 `TerrainPlane` 编码 18（`gen_version`/`gen_t` 取 `meta()`）；两者都无才报错。v0-03 `encode_detailed`（`:1616-1619`）要求源**必须**写段 18（缺→`Input("missing required section 18")`），从不调用 `src.terrain()`。由于 `wb_sim` 不能依赖 `wb_save`（`C-03/CRATE-09`），V0-02 的 `SimSession` 按新契约实现 `terrain()` 是最自然路径 → 直接用 v0-03 编码会失败。需补回退路径（hot 行主序→18A、warm→18B、elem→18C、`gen_version/gen_t`→18D），或主进程明确否决 `terrain()` 并改契约/报告。
4. **`elem`（18C）未填**：`terrain_plane_from_grid`（`:1379-1416`）只读 18A/18B，不取 `SUB_18C_ELEM`；`SessionState`/`encode_terrain_section_for_session` 也不写 18C。`LoadedSession.sections[18]` 仍保留原文（G3 不丢），但新契约 `TerrainPlane.elem` 恒空 → 读档恢复元素层（F-22）仍缺（报告 open #3 已承认）。
5. **`gen_meta` 与 R0 v0.3.2 SAVE-18 语义冲突（P1-3）**：R0 `C-03/SAVE-18`（T-12）写「18D `gen_meta`（v0.3.1 T-12：`WorldHeader` 生成参数，入 `data_hash`）」；v0-03 的 18D 扩展块 `"GM"` + `"gm"` 存 `style/gen_content_hash/world_hash/created_tick/modified_tick/extra`，且不入 `data_hash`/`world_hash`（报告 §11 V04-V013 自认「是否入 `world_hash`/`data_hash` 仍待 12 章裁决」）。同一子块名不同语义，合并前需主进程在 R0 v0.4 裁决（改名如 `save_meta`/`header_ext`，或明确扩展 `WorldHeader` 语义与是否入哈希）。
6. **R0 SAVE-07/08/11/14/16 字段差距**：段 7 会话格式为定长热列 + 家庭表（非 R0 的 SoA + 冷页指针 + 动作/意图/Job 引用）；段 8 为 `KinEdge` 20 B；段 11 缺 `ops` 窗口；段 14 复用 44 B `EventRecord`（非 `HistoryEvent` 全文/编年史索引）；段 16 缺 16A/16D/16E、`PowerState`/`Embers`、16B `ecology_state`；18D 缺 `resources`/`edit_log`/`warm_alloc`。报告 §7/§11 已逐项登记为参考格式 + R0 v0.4 候选 `V04-V008..V013`，**作为 V0 过渡可接受**，但必须登记且 V0-02 接入时以同一格式为准（尤其段 14 字节流需与 `wb_world::hash::compose_world_hash` 的 facts 口径对齐）。

### 1.3 分层/API/可维护性（审查要点 ③）

- `wb_save` 不依赖 `wb_sim`、零新外部依赖、`#![forbid(unsafe_code)]`；`std::fs` 仅在 `store.rs`（`wb_save` 允许持久化层）；`Instant` 只在 example/bench。**通过**。
- pub 面较大（`GenMeta`、各段结构、`encode_*`/`decode_*`、`SessionState` 全部字段 pub、`SaveSummary`、`StoreError`…）但均带文档（`#![warn(missing_docs)]` 下 clippy 0 警告）；`SessionIoError`/`StoreError` 为 `#[non_exhaustive]` + `Display + Error`。**可维护性良好**。
- 小问题：`SectionCollector` 未覆盖 `write_section_versioned`（v0-01 修复新增的默认方法回退到 `write_section`，丢弃 version/flags；段版本恒 1）；`encode_detailed` 仅校验 18A 头 10 B，不整图解码（源提供损坏 18A 会 encode 成功、decode 失败）；`decode_detailed` 的 `meta.population` 取自段 7 头部 varint（`roster_count_of`）而非实际表条数；缺省段 5/6 由 codec 合成默认值（新契约写「未提供 5–22 写空占位段」，若真写空占位则 `world_meta()` 失败——建议契约注记 5/6 缺省由 codec 派生）。
- `SaveStore` 放在 `wb_save::session_io::store`（非 `wb_api`），V0-09/V0-12 直接依赖 `wb_save`（R0 允许 `wb_app → wb_save`），可接受。

### 1.4 测试有效性/覆盖（审查要点 ④）

- 实跑：`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0；`cargo test -p wb_save --locked`：lib **121 passed / 1 ignored**（原 113 + 新 8）、`save_contract` **10 passed**、`session_roundtrip` **19 passed**、doctest **4 passed**。合计新增 **27**（8 单测 + 19 集成），与报告一致；无新增 `#[ignore]`。
- 测试有效性：**高**。集成 19 例覆盖往返/字节确定/DA-06 夹具/全区域 1 字节损坏/截断/版本/定向改字段/地形平面/Store Memory+Fs+错误/peek+summarize/旧 I4 容器兼容/编码拒绝/未知段透传/对象安全/空与最小状态/1024²/20k/金样。未见假阳性（断言为具体字节/哈希/字段值）。
- 覆盖缺口/瑕疵：
  - `t0_decode_rejects_truncation_at_every_length` 名称夸大——只测 11 个采样截断点（`:239-251`），未遍历全部长度；建议对 64² 夹具循环 `0..bytes.len()` 或改名。
  - 未测「源写段 3 与 meta.rule_hash 冲突」/「meta 0/0」/「源不写段 18 + terrain() 回退」（这些正是与新契约的差异点）。
  - 未测 2048²、真实 worldgen 地形（RLE 体积可能超 8 MiB；报告 §7.3 已诚实声明）。
  - `encode_detailed` 对损坏 18A 载荷不拒（信任源）；可加解码校验或文档注明。
  - 测试临时目录在 `crates/wb_save/results/_test_tmp/` 并清理（审校后 worktree 干净）。

### 1.5 基准与报告一致性（审查要点 ⑤）

- `results/session_io_run1..3.txt` 与报告 §6 表逐项核对一致；三次中位：1024²/20k encode **157.94 ms**、decode **151.41 ms**、peek **36.01 ms**、verify 52.21 ms、summarize 35.52 ms、checksum 18.19 ms、Fs 原子写 21.21 ms、1 字节损坏拒载 16.99 ms、文件 **8,080,244 B (7.706 MiB)**；64²/60：encode 0.590 ms、decode 0.509 ms、41,710 B。与任务回执「encode 158ms/decode 151ms/peek 36ms、7.71 MiB ≤8 MiB (RLE-only)」一致。
- 报告 §1 变更地图与 diff 一致（11 文件）；§2 段位表/§3 API/§4 错误码/§5 测试/§7 gap/§10 DA-06 表/§11 候选/§12 open 与代码基本一致。
- 需更新之处（P2-8）：报告 §0/§8 称「V0-02 合入后只需实现 `SessionSaveSource`（或映射到本段格式）即可接入」偏乐观——合入当前 main 还需补 `rule_hash`/`elem`、段 3 归属、`format_major/minor`、`terrain()` 回退；§11 `V04-V014` 列出的 `SaveMetaView` 追加字段（`rule_hash/epoch/seq/highwater`）中 `rule_hash` 已在 v0-01 修复实现，需同步说明；§9 门禁只写命令未贴最终结果（审校已复跑见上）。

---

## 2. 分支二：`feat/v0-04-content-bundle @ 9abccab`

### 2.1 交付物与正确性（审查要点 ①）

- **范围**：零新外部依赖、`#![forbid(unsafe_code)]`、未移动 `content/` 文件（仅 `content/README.md` 更新）；`wb_sim::content` 不触碰 `std::fs`（源码级测试 t22 扫描 `content/{mod,bundle,tables}.rs` 与 `wb_sim/src/**` 排除 `bench.rs`/`tests.rs`）；`wb_api::ContentBundle` 字段布局未改（`size_report` 不变）。
- **`wb_data::source`**（`source.rs:1-630`）：
  - `classify_content_path`/`normalize_content_path`：`\`→`/`、去前导 `./`、拒绝 `/` 开头/`..` 段/含 `:`；根级 `biomes.ron/powers.ron/goods.ron/recipes.ron` 归同名桶；`lore/chronicle_templates.ron` 归模板桶；`lore/` 其它、`species/`、非 `.ron`、未知子目录 → `Ignored`；未识别顶层 `.ron` → `Other`（`W-UNKNOWN-FILE`）。与 `read_dir` 规则一致。
  - `source_set_from_files`：按 `(path,text)` 排序各桶；字节统计仅计可加载 `.ron`；重复 `schema.ron`/`registry.ron` 移入 `other`（小瑕疵：报 `W-UNKNOWN-FILE` 而非重复错误）。
  - `DirContentSource`：调 `load::read_dir`，`NotFound`→`Unavailable("content directory not found")`，其它 IO/编码/超限→`Io`（含 `io_errors` 摘要）；输出按 `(path,text)` 排序。`EmbeddedContentSource` 静态表；`MockContentSource` 保 push 顺序 + 可注入错误。三者均实现 `wb_api::content::ContentSource`（对象安全 `Send+Sync`）。
  - `parse_chronicle_templates`：`LoreChronicleTemplates { entries: [ChronTemplate { key, text_zh }] }`（忽略未知字段）；空/首尾空白 key→`E_ID_FORMAT`；重复→`E_DUP_ID`；解析错误→`E_PARSE_CONTENT`（带 `parse_diag` 行列）。允许空 `text_zh`（未报错，小瑕疵）。
- **`wb_sim::content::build_bundle`**（`bundle.rs:165-295`）：`ContentFiles → source_set_from_files → load_sources` + 模板解析；任一 error → `Err(ContentBundleError::Content { error_count, warning_count, issues(仅错误) })`；否则投影 `ContentBundle`：`powers` 按 `id` 升序编号 `PowerId(0..)`（`kind` Terrain=0…Divine=4、`name_key=loc`、`default_radius=base_radius`）、`species` 按 `SpeciesId` 升序（含变体 163）、`biomes` 声明序 `index=0..`（`name_key` 派生、`art_key=None`）、`chronicle_templates` 按 key 升序；上限守卫（powers>65536、biomes>256 → `E_RANGE`）。`ContentBundleError` `Display` 最多展开 8 条错误 + `issues()/error_count()/warning_count()` 访问器 + `Error`/`From<ContentError>`。**逻辑正确**。
- **`ContentTables`**（`tables.rs`）：`PowerRegistry`（`BTreeMap<String,PowerId>` + `BTreeMap<PowerId,String>` 双向）、`SpeciesTable`（`SpeciesId→usize`）、`BiomeTable`（`u8↔id`），查询与 `ContentBundle` 一致（t20）。小瑕疵：`BiomeTable::ids` 文档写「按群系索引升序」实为按 id 字典序（`by_id.keys()`）。
- **loader 侧布局修复**（`load.rs:644-706`）：`read_dir` 识别根级四文件归同名桶（保留原相对路径）、读取 `lore/chronicle_templates.ron` 入新桶 `SourceSet::chronicle_templates`（`all_files`/`file_count` 计入）；`SourceSet` 新增字段不影响 `Loaded`/`wb_mod`。根级文件保留原路径 → `source_hash` 与旧手工映射（`biomes/biomes.ron`）相比会变化（`data_hash` 不变；报告 §4 已声明）。小瑕疵：根级四文件在 `load_sub` 之后 push，未按路径排序（混合布局时与 `source_set_from_files` 顺序不同，见 P2-2）。
- **`wb_api::content` 增量**：`warning_count`/`warning_counts`（`BTreeMap`）/`to_session_config(seed,size,style,mode)`（`SessionConfig::new(...).with_content_hash(self.content_hash())`）——只增不改，单测补充。
- **真实 `content/` 复跑**（`cargo run -p wb_sim --example content_bench`，debug，独立 target）：`files=124 (creatures=101 rules=9 schema/registry + biomes/powers/goods/recipes 各 1 + templates=1 + other=7) bytes=530828`；`powers=52 species=163 biomes=26 templates=8 warnings=44`；`data_hash=be1298fbd0764fa30401bb473f39869cd8dbce2afb8db7be1e2ee38f86d0db7c`；`source_hash=8211783dae63f00435cb1704196fe3af0663c854e5d3b27352d52da6da0d36b2`；`rule_hash=70cd94a3a671b2d8b6d9be4e090cc253afe7a6dc70cf8f6b532df01714ad9b0b`；合成 1024 文件 `data_hash=da904bd09ea78942199c32efcb459a6c9e4ae59ef2b7b74729828e008d437739`。与报告 §6/§8 **逐项一致**。

### 2.2 与当前 main 的兼容性（审查要点 ②）— **P0-1：1 处冲突 + 3 字段编译错误**

`git merge-tree`（对 `b0eeaf6` 与 `a84e261` 相同）：
- **冲突**：`crates/wb_api/src/content.rs`（`CONFLICT (content)`，合并树冲突区在单测 `content_bundle_lookups_and_ok` 的 `:593-613`——main 加了 `line/col`/`rule_count` 断言，分支加了 `warning_count`/`to_session_config` 断言；impl 增量自动合并成功。**取并集即可**）。
- **自动合并**：`wb_data/src/lib.rs`、`wb_sim/src/lib.rs`、`wb_data/src/load.rs`、`wb_data/Cargo.toml`（main 的 M-14 改动保留）等无冲突。
- **合并后编译错误**（临时 worktree 解冲突后 `cargo check -p wb_sim -p wb_data -p wb_api --all-targets --locked`）：
  ```text
  error[E0063]: missing fields `col` and `line` in initializer of `ContentIssueView`  (wb_sim/src/content/bundle.rs:135 issue_from_diag)
  error[E0063]: missing field `params` in initializer of `PowerDefView`              (bundle.rs:219)
  error[E0063]: missing field `rule_count` in initializer of `ContentBundle`         (bundle.rs:283)
  ```
  按 `docs/V0_01_WBAPI_CONTRACTS_REPORT.md` §8.3 补丁（`line: d.line, col: d.col`；`params: p.params.iter().map(|q| PowerParamView { name: q.name.clone(), min: q.min, max: q.max, default: q.default }).collect()`；`rule_count: loaded.rules.len() as u32`）后 `cargo check` **通过**；在合并树上实跑：`cargo test -p wb_sim --test content_bundle` **22 passed**、`cargo test -p wb_data --test content_pack` **4 passed**、`cargo test -p wb_api --lib` **29 passed**（0 failed）。**修复量小、路径已验证**。
- **`data_hash` 字面量**：main `b0eeaf6→a84e261` 的 M-14 将 `wb_data` 切到 `wb_core::blake3`（官方向量 `abc` 一致、`blake3_32` 逐字节相等），`data_hash` 口径未变，预期 `be1298…db7c` 不变；合并树未复跑 release bench 字面量，建议合并后跑一次 `content_bench` 复核（P2-7）。
- **语义对齐**：`rule_count` 按 main 契约取 `loaded.rules.len()` = 104（96 内容 + 8 模板），与报告 §6/§7 的 104 一致；V0_PLAYABLE_SLICE 验收行写「96 规则计数≥」满足。
- **其他**：`wb_data/Cargo.toml` 在分支上仍是 `blake3 = "=1.8.9"`（基于 `46f4fda`），合并取 main 的 workspace 依赖；`source.rs` 未直接使用 `blake3`，无影响。

### 2.3 分层/API/可维护性（审查要点 ③）

- 分层：`ContentSource`（`wb_api` 纯 trait）→ `wb_data::source` 三适配器（I/O）→ `wb_sim::content::build_bundle` 纯组装（不触碰 `std::fs`，t22 源码扫描）→ `ContentBundle`/`ContentTables`；`wb_app` 可只依赖 `wb_sim::content` re-export，不新增 `wb_app → wb_data` 边。**符合 D38**。
- 备注：`wb_sim::content` 公开 re-export `wb_data::source::{DirContentSource, EmbeddedContentSource, MockContentSource}` 等触碰 fs 的适配器类型（`mod.rs:50-54`），属为免依赖边的有意设计，但 `wb_sim` 公共面因此暴露 `wb_data` I/O 类型；建议文档注明或后续迁宿主 crate（P2-6）。
- `DirContentSource::read` 把 `io_errors` 提升为 `ContentError::Io`（丢失逐文件 `E-IO` 诊断；`wb_data::load_dir` 直调仍产出）——报告 open #7 已注（P2-3）。
- `build_bundle_from_dir(root: &Path)` 仅传路径给 `DirContentSource`，无 fs 调用；`#![forbid(unsafe_code)]`；`missing_docs` 0。

### 2.4 测试有效性/覆盖（审查要点 ④）

- 实跑（独立 target `…\v004`）：`fmt --check` 通过；`clippy --workspace --all-targets --locked -- -D warnings` exit 0；`cargo test -p wb_data -p wb_sim -p wb_api --locked` 全绿：`wb_api` 26 lib + 4 `contract_ports` + 2 `size_report`；`wb_data` 23 lib + 4 `content_pack` + 9 + 12 + 8 + 20 + 4；`wb_sim` 371 lib（4 ignored）+ **22 `content_bundle`** + 1 `pipeline_smoke`；doctest 1 passed。与报告 §7.3 完全一致。
- 测试有效性：**高**。t1–t22 覆盖真实包/基线计数/根级布局/三层哈希与跨源一致/注释与 CRLF 语义/`to_session_config`/Embedded/Mock/错误路径（缺目录、Io、坏 RON、未知字段、重复 id、缺 registry、坏模板）/警告分类/神力排序与往返/物种/群系/模板/索引表/小包哈希/源码扫描；`wb_data` 4 单测覆盖归类/排序/模板解析/Mock。未见假阳性。
- 覆盖缺口/瑕疵：
  - 未测「根级 + 子目录同名文件并存」的 `load_dir` 与 `build_bundle` 顺序一致性（P2-2）。
  - 未测 `text_zh` 为空、`tier/kind/args` 忽略、模板进 `source_hash` 不进 `data_hash` 的显式断言（报告已声明）。
  - t5 依赖 `content/creatures/batch1/01_deer.ron` 含 `hp: 65`（内容固定，可接受）。
  - t22 扫描排除 `bench.rs`/`tests.rs` 文件名而非 `#[cfg(test)]` 块（其他文件测试模块也扫描，恰好无 `std::fs`；可接受）。

### 2.5 报告一致性（审查要点 ⑤）

- 报告 §1/§2 变更地图与 diff 一致；§3 架构/投影规则/哈希口径与代码一致；§5 API 速查基本一致（`power_kind_code` 在 `bundle` pub、未在 `mod.rs` 重导出——已注明）；§6 真实加载计数/警告/哈希与实测逐项一致；§7 测试计数一致；§8 基准数值 debug 复跑量级一致（release 数字未复测，报告已注并发干扰区间）；§10 open 10 项与代码/审校发现吻合。
- 需注意：报告 §9「存档（V0-03）：段 4 `content_hash` 与 `SaveMetaView.content_hash` 写 `bundle.content_hash()`」与 v0-03 一致（`SessionState` 夹具为任意值，V0-02 应取 bundle）；§9「编年史文本模板用 `bundle.chronicle_templates`（`chron.*`…）」未提及与 v0-17 内置模板 key 零重叠（见 P1-1），应补注。

---

## 3. 分支三：`feat/v0-17-chronicle-feed @ 78de5c3`

### 3.1 交付物与正确性（审查要点 ①）

- **范围**：只在 `wb_sim` 新增 `chronicle` 模块（`chronicle.rs` 906 行 + `chronicle/{recorder,templates,bench}.rs` 1237+1136+262 行）+ 测试 2138 行 + 报告；未改 `wb_api`/`story`/`life`/`econ`/`ai`/`poli`、未改 `Cargo.toml`/`Cargo.lock`、`#![forbid(unsafe_code)]`、`wb_sim` 无 `std::fs`（`bench.rs` 为 `#[cfg(test)]`）。
- **`SimChronicle`**（`chronicle.rs`）：实现 `wb_api::chronicle::ChronicleView`（`recent/entries/person_timeline/story_cards/event`）+ `Send + Sync`：
  - `by_id: BTreeMap<EventId, HistoryEvent>`、`order: BTreeMap<(tick,event_id), EventId>`、`by_actor: BTreeMap<u64, BTreeSet<(tick,event_id)>>`；`recent(limit)` 取最新 limit 条按 `(tick,id)` 升序（`limit=0`→空）；`entries(kind,limit)` 最新 limit 条升序、非法 kind 空；`person_timeline` 全部角色参与的事件升序；`event(id)` 点查；`story_cards` 投影 + 排序。**与 v0-01 修复后的 `wb_api::chronicle` 文档（recent/entries 最新 limit 升序、非法 kind 空、limit 0 空、person_timeline 全部、actor=actors[0]、narrative=narrative_ref.is_some()）逐条一致**（`story_cards` 排序除外，见 P2-1）。
  - `ingest(&EventLog)` 增量（`log_cursor` 高水位 + `by_id` 去重，幂等；号段有洞线性兜底）；`ingest_story` = `ingest` + `ingest_chronicle` + `ingest_story_cards`；`ingest_chronicle` 快照签名去重；`push_event` 单事件；`clear`；`filtered(ChronicleFilter)`（时间 `[start,end)`/类别/实体任意角色/最低重要性/史册 kind/排序/limit 0=不限/`include_unpromoted`）；`search`（大小写不敏感子串，返回最近 limit 条命中升序）；`render_event_text`/`register_name`/`apply_content_templates`/`load_ron_templates`/`set_template_text`。
  - 派生模式（未同步 `ChronicleIndex`）按 `promotion_tier(ev, &config)` 判定晋升，与 `ChronicleIndex::promote_event` 同规则（测试 17 逐行等值验证）；索引模式用快照条目。`entry_kind_for_category` 32 类划分 10 个人/7 聚落/15 世界，完备无重叠。
  - 渲染：`event_view` 逐字段映射（`args[..arg_len]`、`actors[0]`）；模板回退链 `text_key → kind 模板 → 32 类兜底 → （无记载）`；单遍填词（`{{`/`}}` 转义、未知占位符保留、未闭合 `{` 原样、参数值不二次展开）；`MAX_ROW_TEXT_CHARS=160` 截断（`char` 边界安全）；`{year}=tick/400+1`、`{season}`、`{place}=（x,y）`、`{argN}/{N}`、`{pN}`、`{power}`、`{weather}`、`{hazard}`、`{sex}`、`{reason}`、角色占位符。**审读未发现 panic/越界/UTF-8 切片问题**。
- **`ChronicleRecorder`/`ChronicleEventKind`**（`recorder.rs`）：28 种（27 入账 + `Feeding` 归并项经 `ledger_accept` 的 `!kind.is_folded()` 拒绝→`Ok(None)` 不耗 id）；稳定字符串/`u16`/分组/`EventKind`/模板/重要性/默认标志；`LifeEventKind` 16 类映射与 `LifeEvent` 真实语义核对（`Birth`: Subject=婴儿, Other=母亲, args[0]=性别码；`HaveChild`: Subject=母亲, Other=父亲；`Death`: Deceased=victim, Killer=by, args[0]=死因码；`Inherit`: Subject=继承人, Deceased, House；`Marry`: SpouseA/B；其余 Subject/Target）**正确**；`PowerUsed` `auto=false`（`fact_auto().as_custom()`，`!flags.is_auto()`→`Permanent` 永不裁）、`args=[PowerId, affected,0,0]`；`PowerRefused` importance 25（入账但不晋升）；`WeatherKind`(13)/`HazardKind`(14) 判别值与 main `wb_sim::wx::params` 逐值一致（已对照）；`refuse_reason_code` 12 种与 `RefuseReason` 一致；`record_*` 全部走 `EventLog::ledger_accept` + `append_event`。**正确**。
- **模板**（`templates.rs`）：`DEFAULT_TEMPLATES` 59 条（27 显式 + 32 类兜底）key/id 唯一、32 类完备、144 `EventKind` 全覆盖（测试 22）；模板文本花括号外无数字字面量；覆盖优先级 覆盖→内置；RON 最小解析器支持注释/转义/字段顺序/`text_zh`/未知字段跳过/空条目忽略，错误 5 类。**正确**（但与真实 content 文件的形态/keys 不匹配，见 P1-2）。

### 3.2 与当前 main 的兼容性（审查要点 ②）— **P0-1：重复根重导出编译失败**

`git merge-tree`（`b0eeaf6` / `a84e261`）文本无冲突（`wb_sim/src/lib.rs` 自动合并）。但合并树在 `crates/wb_sim/src/lib.rs` 同时存在：
- 行 64（来自 v0-17）：`pub use chronicle::recorder::{… HazardKind, WeatherKind, …}`
- 行 122-123（来自 main 的 `wx`）：`pub use wx::{HAZARD_DEFS, Hazard, HazardKind, …, WeatherKind, …}`

实跑 `cargo check -p wb_sim --all-targets --locked`：
```text
error[E0252]: the name `HazardKind` is defined multiple times  (crates/wb_sim/src/lib.rs:122:26; first at :64)
error[E0252]: the name `WeatherKind` is defined multiple times (crates/wb_sim/src/lib.rs:123:18; first at :64)
```
**验证修复路径**：在临时 worktree 仅从 `pub use chronicle::recorder::{…}` 删去 `HazardKind, WeatherKind` 两个名字后，`cargo check -p wb_sim --all-targets --locked` 通过；`cargo test -p wb_sim --locked` **全绿**：lib **371 passed / 5 ignored**、`chronicle_feed` **22 passed**、`pipeline_smoke` 1 passed、另 21 passed（main 既有集成测试）、doctest 0 passed/1 ignored（0 failed）。**删除后无其他编译/测试冲突**。

**语义/维护性缺口（P1-1）**：v0-17 `chronicle::recorder` 的 `WeatherKind`/`HazardKind` 是 main `wb_sim::wx::{WeatherKind,HazardKind}` 的**镜像枚举**（判别值/英文名一致，类型不同；`label_zh` 只在 v0-17 侧）。合并后 `wb_sim::WeatherKind` 解析为 wx 类型，而 `wb_sim::chronicle::WeatherKind` 是另一类型；`record_weather_change(..., WeatherKind::Rain, ...)` 调用方若 `use wb_sim::WeatherKind` 会类型不匹配（需 `From` 或别名）。报告 open #8 已提「wx 合入后建议改为别名/From 适配」；合并时应统一（建议 `pub use crate::wx::{WeatherKind, HazardKind}` 或 type alias + 保留 `weather_label`/`hazard_label` 自由函数，删除镜像枚举），避免长期双定义漂移。

**其他 main 变化**：main `b0eeaf6→a84e261` 对 `wb_sim/src/wx/{params,weather,hazard}.rs`、`story/{causal,chronicle,sift}.rs`、`session/*` 的小改动不影响 v0-17（合并树实跑全绿）；`GEN_VERSION=3`/`wb_world` 哈希改动与 v0-17 无交集（v0-17 不入世界哈希）。`wb_api::chronicle` 在 v0-01 修复中仅加文档与 `CHRONICLE_TEMPLATE_NONE` 常量，v0-17 兼容（trait 签名未变）。

### 3.3 分层/API/可维护性（审查要点 ③）

- `wb_sim::chronicle` 只依赖 `wb_api::{chronicle,content,power,ids}`、`wb_core`、`wb_sim::{story,life}`；不依赖 `wb_save`/`wb_render`/`std::fs`；`SimChronicle` 全部 `BTreeMap/BTreeSet`/排序 `Vec`/整数，无浮点/墙钟/`HashMap` 迭代序（确定性）。
- pub 面大但文档齐全；`TemplateTable`/`TemplateError`/`ChronicleFilter` builder 易用；`#[allow(clippy::too_many_arguments)]` 仅 `record` 一处；`clippy -D warnings` 0。
- 备注：
  - 模块位置 `wb_sim::chronicle` 偏离 `V0_PLAYABLE_SLICE` §4.2 的 `crates/wb_sim/src/session/chronicle.rs`（为避开在飞 V0-02）；合并后建议 `wb_sim::session` re-export 或文档登记（P2-3）。
  - `SimChronicle` 不直接发 `SessionEvent::Chronicle`（V0-02 接线）；`ChronicleIndex` 不会自动晋升外部直写 `EventLog` 的事件（报告 §3.2 已说明派生模式/`promote_event` 两条路，V0 十年内无裁剪二者等价）。
  - `ingest` 边界：日志替换为更短日志时只增不删；稀疏兜底后 `log_cursor` 跳到 last，之后补洞不会重扫；`ingest_chronicle` 快照签名 `(len,next_id,first,last)` 对中间条目替换不敏感（append-only 正常路径无碍，P2-4）。
  - `entry_importance` 对索引条目在 `by_id` 缺失时回退 `Permanent=70/Important=50/Minor=40`，与 `wb_api::chronicle` 文档「缺失取 0」不一致（P2-2）。
  - `story_cards()` 排序与 `wb_api::chronicle` 文档（v0-01 修复新增「按 `created_tick`/`card_id` 升序」）不一致：v0-17 按 `(Reverse(score), created_tick, pattern_id, card_id)`（跟 `sift::card_sort_key`）（P2-1）。
  - `{power}` 渲染为 `#PowerId` 数字（无神力名解析）；`{rank}` 等 content 模板占位符不支持（P1-2/P2-5）。

### 3.4 测试有效性/覆盖（审查要点 ④）

- 实跑（独立 target `…\v017` 与共享根）：`fmt --check` 通过；`clippy --workspace --all-targets --locked -- -D warnings` exit 0；`cargo test -p wb_sim --locked`：lib **332 passed / 4 ignored**、`chronicle_feed` **22 passed**、`pipeline_smoke` 1 passed、doctest 0/1 ignored。与报告一致（22 例，0 failed）。
- 测试有效性：**高**。22 例覆盖全字段映射/回退/28 生产者种类/16 LifeEvent/辅助构造/过滤/排序 limit/entries 语义/个人史/search/模板填词转义截断/内容覆盖与 RON 解析/增量幂等/双实例与乱序/空视图/故事卡/索引快照等价/10k 事件/600 tick 场景（含 8 类类别、三类史册非空、个人史、双跑确定性）/姓名/天气灾害码/模板表一致性。无假阳性。
- 覆盖缺口/瑕疵：
  - t12 的 RON 测试只测裸列表格式，未测真实 `content/lore/chronicle_templates.ron`（`LoreChronicleTemplates(entries:[ChronTemplate(...)])`）——掩盖了 P1-2。
  - 未测 `apply_content_templates` 对真实 8 条 content 模板的生效数（实际为 0，见 P1-2）。
  - `story_cards()` 排序断言只对内部一致排序（与 wb_api 文档不一致，见 P2-1）。
  - 未测 `ingest` 日志替换为更短/补洞场景（P2-4）。

### 3.5 基准与报告一致性（审查要点 ⑤）

- `results/chronicle_run1..3.txt` 与报告 §8 表逐项核对一致：`ingest_10k` 三次中位 **5.141 ms**（run1 4.074 / run2 5.141 / run3 5.661）；`search_birth` **81.9 µs**（81.9/130.0/80.2）；`event_by_id` **107.0 ns**（107.0/136.7/97.1）；`recent_20` 1.5 µs、`entries_all_50` 16.0 µs、`person_timeline_10rows` 3.8 µs、`filtered_range_category` 51.6 µs。与任务回执「10k ingest 5.1ms、search 82µs」一致。
- 报告 §1 变更地图、§2 模型、§3 生产者表（28 种/27 入账/16 LifeEvent/12 RefuseReason）、§4 模板（59 条）、§5 API、§6 接法、§7 测试、§9 限制与代码基本一致。
- 需更正/补注（P2-7）：报告 §3.1/§9.2 称「本分支无 `wb_sim::wx`、合并后建议改别名」——合并到 main 后必须处理（P0-1/P1-1）；§4.1/§9.1.4 的 RON 示例（裸列表）与真实 `content/lore/chronicle_templates.ron` 形态不符，`load_ron_templates` 不能直接读该文件，应写明经 `ContentBundle.chronicle_templates → apply_content_templates` 且当前 key 零重叠；§3.2 示例中 `life.take_events()` 等接口名需与 main `LifeState` 实际 API 核对（V0-02 接线时）。

---

## 4. 合并兼容性实验汇总（审查要点 ②）

| 分支 | `git merge-tree main`（`b0eeaf6` / `a84e261`） | 临时 worktree 实跑 | 合并阻断点 | 修复量 |
|---|---|---|---|---|
| v0-03 `e5d3b1e` | 文本干净（`wb_save/src/lib.rs` 自动合并） | `cargo check -p wb_save --all-targets` **失败**（4 E0063） | `SaveMetaView.rule_hash`（3 处 lib + 2 处测试）、`TerrainPlane.elem`（1 处 lib + 1 处测试） | 补字段 + 提取 18C elem；另需按新契约改段 3/format/terrain()（P1） |
| v0-04 `9abccab` | **冲突** `crates/wb_api/src/content.rs`（测试块 `:593-613`）；其余自动合并 | 解冲突后 `cargo check -p wb_sim -p wb_data -p wb_api --all-targets` **失败**（3 E0063）→ 按 §8.3 补丁后**通过**，22+4+29 测试全过 | `ContentIssueView.line/col`、`PowerDefView.params`、`ContentBundle.rule_count`（均在 `wb_sim/src/content/bundle.rs`） | 极小（3 字段 + 冲突取并集） |
| v0-17 `78de5c3` | 文本干净（`wb_sim/src/lib.rs` 自动合并） | `cargo check -p wb_sim --all-targets` **失败**（2 E0252）；删重复重导出后**通过**，`cargo test -p wb_sim` 全绿（371+22+1+21） | 根重导出 `HazardKind`/`WeatherKind` 与 main `wx` 重名（`lib.rs:64` vs `:122-123`） | 极小（删 2 个名字或改别名；建议顺手统一类型） |

> 说明：以上编译失败均为「基线早于 v0-01 修复 / main 新增模块」的**合并漂移**，不是分支自身逻辑缺陷；三分支在各自基线上均全绿。`a84e261` 的 `wb_data` blake3 单源与 `wb_save::fixture` 签名变化（`TestSim::new -> Result`）不影响 v0-03 夹具（`generate_terrain/seed_eco` 未变）与 v0-04 `data_hash` 口径（blake3 输出逐字节一致）。

---

## 5. 三者接口重叠与跨分支风险（审查要点 ⑦）

1. **v0-01 修复后的签名/字段差异（影响 v0-03 / v0-04）**：`SaveMetaView.rule_hash`、`TerrainPlane.elem`、`PowerDefView.params`、`ContentIssueView.line/col`、`ContentBundle.rule_count`、`SectionWriter::write_section_versioned`、`SessionSaveSource::terrain()`、`SaveCodec` 段职责（0–4 codec / 5–22 source / 18 可选）与 `format_*` 建议约定。v0-03 未适配；v0-04 未适配 3 字段；v0-17 仅受 `wb_api::chronicle` 文档/常量影响（兼容）。修复清单已在 `V0_01_WBAPI_CONTRACTS_REPORT.md` §8.3 给出，建议作为合并前补丁模板。
2. **v0-03 的 `SessionSaveSource` 实现与 V0-02 接入**：main 的 `wb_sim::session::SimSession`（arch-sim 组合根）**尚未实现** `GameSession`/`SessionSaveSource`；目前只有 `SaveSectionProvider::write_sections`（`session/host.rs:1192`）+ WSIM v1 回放载荷 `save_bytes/restore_from_bytes`（`session/save.rs`）+ 宿主 `wb_headless::sim_save` 的 `SaveBuilder` 适配。因此 V0-03 的编解码器与夹具无法直接驱动 `SimSession`，**DA-06 生产层（`SimSession` save@N→load→续跑 `world_hash` 一致）仍未满足**（夹具层测试 3/18/19 已过）。V0-02 接入时需：
   - `SimSession`（或内部适配器）实现 `SessionSaveSource::meta()`（`world_id`/`rule_hash`/`content_hash`/`tick`/`seed`/`size`/`style`/`gen_version`/`gen_t`/`population`/`format_*`）与 `write_sections`（5/7/8/11/14/16…）；`content_hash`/`rule_hash` 取 `ContentBundle.data_hash/rule_hash`（v0-04 `to_session_config` 口径一致）。
   - 段 18 归属：按 v0-01 修复契约，`wb_sim` 不依赖 `wb_save`，推荐实现 `SessionSaveSource::terrain() -> Some(TerrainPlane)`（由 `WbsvCodec` 编码 18A/18B/18C/18D）或由宿主薄包装写完整段 18；**当前 v0-03 只接受后者**，需二选一并同步改 v0-03。
   - `world_hash` 单源：v0-01 修复已把 WBH2 组合移入 `wb_world::hash::compose_world_hash`（clock/ids 152 B + roster/facts）；V0-03 夹具 `SessionState::world_hash` 是 `WBV0-WORLD-v1` 域哈希，**不是** WBH2；V0-02 必须用 `compose_world_hash`，且 roster/facts 的字节流需与 V0-03 段 7（`WBR2` 107 B）/段 14（44 B `EventRecord`）对齐（或由 V0-02 定义自有段格式并同步改 v0-03/测试）——这是 DA-06 能否通过的**最大接口风险**。
   - `wb_world::gen::GenOutput.content_hash`/`WorldHeader.content_hash`（生成输出指纹）与 `ContentBundle.data_hash`（内容最终态）同名异义：v0-04 报告 §3.2 与 `master-rulings` C-02/C-07（`gen_content_hash`）已对齐口径；V0-02/V0-03 的 `gen_meta.gen_content_hash` 应存 `WorldHeader.content_hash`，段 4 存 `bundle.data_hash`，勿混用。
3. **v0-04 与 v0-17 模板接口（P1）**：`content/lore/chronicle_templates.ron` 的 8 条 key（`chron.realm_founded/leader_changed/dynasty_changed/war_declared/city_fallen/faith_founded/dragon_slain/doom_started`）与 v0-17 `DEFAULT_TEMPLATES` 59 条 key（`chron.birth/death/…`）**零重叠**（`content-ui-strings-audit.md` 亦独立确认）；`apply_content_templates` 对真实 bundle 生效 0 条。且 content 模板占位符 `{rank}/{casus}/{city}/{old}/{new}/{old_house}/{new_house}` 在 v0-17 `resolve_placeholder`/`actor_role_for_placeholder` 中无解析 → 即便 key 对齐也会原样残留 `{rank}` 等；`{founder}/{place}/{realm}/{year}/{season}/{prophet}/{faith}/{deity}/{hero}/{dragon}/{a}/{b}` 已有支持。另 v0-17 `parse_ron_templates` 只认裸列表 `[ (key, text) ]`，不能直接解析真实 `LoreChronicleTemplates(entries: [ChronTemplate(key, text_zh, …)])` 包裹形态（`text_zh` 字段名虽支持，但外层包裹/`ChronTemplate` 前缀/嵌套 `args` 未设计）。建议主进程裁决：以 v0-17 59 条为编年史主表，content 8 条作为 V1 政权/信仰模板**并入** `DEFAULT_TEMPLATES`（新增 `template_id` 常量 + 补角色/占位符），或改 key 映射；`ContentBundle.chronicle_templates` 仅作为覆盖入口（经 `apply_content_templates`），`load_ron_templates` 文档改为仅支持裸列表或扩展解析器。
4. **v0-04 → V0-02/V0-05/V0-07/V0-12 的消费**：`ContentBundle`（52 神力/163 物种/26 群系/8 模板/44 warnings）+ `ContentTables`（`PowerRegistry` 等）+ `to_session_config` 可直接被 V0-02/05/07/12 消费；`rule_count`（104）合并补丁后可用；`biomes.index` 与 `TerrainView.biome` 对齐；`art_key=None` 待 V0-10/V0-13 按 id 关联。
5. **v0-17 → V0-02/V0-12**：`SimChronicle` 可直接作为 `GameSession::chronicle()` 返回值（`&dyn ChronicleView`）；V0-02 每 tick 阶段 8 `tick_story` 后调 `tick_chronicle`；`SessionEvent::Chronicle` 未发射（V0-02 接线）；V0-12 面板可直接用 `recent/entries/filtered/search/person_timeline`；`SimChronicle` 不入存档/`world_hash`（读档后从 `EventLog` 重建）。
6. **v0-03 → V0-08/V0-09/V0-12**：`WbsvCodec` + `SaveStore`（`FsSaveStore::open(saves_dir)`/`MemorySaveStore`）+ `save_session/load_session/summarize` 可直接被 V0-09/V0-12 存档面板使用；`SaveSlotInfo{meta:None,error:Some("E-SAVE-CORRUPT")}` 支持损坏档提示；`wb_headless` DA-06 断言可用 `WbsvCodec` 替换现有 `sim_save`（但需 V0-02 先实现 `SessionSaveSource`）。

---

## 6. 门禁实跑汇总（审查要点 ④）

| 分支 | fmt `--check` | `clippy --workspace --all-targets --locked -- -D warnings` | 测试（实跑） |
|---|---|---|---|
| v0-03 `e5d3b1e` | PASS | PASS（exit 0，0 警告） | `cargo test -p wb_save --locked`：lib 121 passed/1 ignored、`save_contract` 10、`session_roundtrip` **19**、doctest 4；0 failed |
| v0-04 `9abccab` | PASS | PASS（exit 0） | `cargo test -p wb_data -p wb_sim -p wb_api --locked`：wb_api 26+4+2；wb_data 23+4+9+12+8+20+4；wb_sim 371(4 ignored)+**22**+1；doctest 1；0 failed |
| v0-17 `78de5c3` | PASS | PASS（exit 0） | `cargo test -p wb_sim --locked`：lib 332 passed/4 ignored、`chronicle_feed` **22**、`pipeline_smoke` 1、doctest 0/1 ignored；0 failed |

> 备注（重要）：审校初用共享 `CARGO_TARGET_DIR=E:\rust\target-review-v03417` 时，v0-04 的 `wb_data` 曾因与先跑的 v0-03/v0-17 共用同一 crate 名/版本且 target 目录按 `debug/build/<crate>/<hash>/out` 复用，出现**陈旧产物假失败**（`wb_data` 旧版缺 `source`/`chronicle_templates`/`io_errors`/`auras`）。改用各分支独立子目录（`v003/v004/v017/merge03/merge04/merge17`）后全部复现通过；这与 `review-v0-06-18` 记录的「跨 worktree 共享 `CARGO_TARGET_DIR` 会因 mtime 复用旧 crate 产物」一致。**建议 merge runner/审校任务为每个 worktree 分配独立 target 子目录，或在切换分支后 `cargo clean`**。审校结束已删除全部临时 target 子目录与临时 worktree（E 盘审校期间曾满盘，清理后释放约 10 GB；详见 §10）。

---

## 7. 问题清单（P0/P1/P2，逐条）

> P0 = 阻断合并（合入当前 main 编译失败/冲突）；P1 = 合并前后须闭合的契约/接口风险；P2 = 排期/文档/健壮性修订。路径相对对应分支 worktree。

### 7.1 v0-03（P0×1 / P1×3 / P2×8）

| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| **P0-1** | 合入当前 main 编译失败（4 处 lib E0063 + ≥3 处测试字面量）：`SaveMetaView` 缺 `rule_hash`、`TerrainPlane` 缺 `elem`（v0-01 修复新增） | `session_io/state.rs:653`、`session_io.rs:1410,1749,1830`；`tests/session_roundtrip.rs:490,781,883` | 补 `rule_hash: self.rule_hash`/`world.rule_hash`；`terrain_plane_from_grid` 从 `SUB_18C_ELEM` 取 `elem`；测试字面量补 `rule_hash`/`elem` |
| **P1-1** | 段 3/format 版本与新契约不符：源写段 3 被采用（缺省 0）而非 `meta.rule_hash`；`encode` 拒绝 `meta.format_major != 1` 并用 `meta.format_minor` 作容器 minor；新契约要求 codec 独占 0–4、忽略源 2–4、忽略 `meta.format_*` 用 `FORMAT_MAJOR/MINOR` | `session_io.rs:1559-1576,1599-1605,1630-1642,1692`；测试 `t0_decode_rejects_unsupported_and_legacy_versions` | 段 3 取 `meta.rule_hash`；2–4 源写入忽略；忽略 `meta.format_*`；改写 MajorSource 测试 |
| **P1-2** | 段 18 `SessionSaveSource::terrain()` 回退未实现（源必须写 18，否则 Input）；`TerrainPlane.elem` 不填、18C 不编码 | `session_io.rs:1616-1619,1379-1416`；`state.rs:676-696` | 实现 `terrain()` 回退（hot→18A、warm→18B、elem→18C、`gen_version/gen_t`→18D）；或主进程明确否决并改契约/报告；`elem` 从 18C 提取 |
| **P1-3** | 18D `gen_meta` 与 R0 v0.3.2 SAVE-18（T-12：`WorldHeader` 生成参数、入 `data_hash`）同名异义；v0-03 的 `"gm"` 块存 style/哈希/ticks 且不入 `data_hash`/`world_hash` | `session_io.rs:149-229`；`terrain.rs:632-690`；报告 §11 V04-V013 | 主进程 R0 v0.4 裁决：改名（如 `save_meta`）或明确扩展语义与是否入哈希；12 章登记 |
| **P2-1** | `peek`/`summarize` 做全量容器 BLAKE3（1024²/20k 36–52 ms），非 O(1) | `session_io.rs:1770-1789`；`SaveReader::open` | 已文档化；多档列表 >10 档再评估快速 peek（V1） |
| **P2-2** | `t0_decode_rejects_truncation_at_every_length` 仅 11 个采样截断点 | `tests/session_roundtrip.rs:233-260` | 对小夹具遍历全部长度或改名 |
| **P2-3** | `SectionCollector` 未覆盖 `write_section_versioned`（version/flags 丢弃，段版本恒 1） | `session_io.rs:1554-1576` | 需要源自定义段版本/flags 时覆盖 |
| **P2-4** | `encode_detailed` 仅校验 18A 头 10 B，不整图解码（损坏 18A 源可 encode 成功、decode 失败） | `session_io.rs:1468-1510` | 信任源可接受；加低成本解码校验或文档注明 |
| **P2-5** | `decode_detailed` 的 `meta.population` 取自段 7 头部 varint，未与实际表条数核对 | `session_io.rs:1745-1748`；`roster_count_of:648-661` | `from_loaded` 会校验；文档注明或 decode 时校验头/表一致 |
| **P2-6** | 缺省段 5/6 由 codec 合成默认值（非空占位），与新契约“未提供 5–22 写空占位段”措辞张力（写空占位将令 `world_meta()` 失败） | `session_io.rs:1643-1676` | 契约注记「5/6 缺省由 codec 派生」 |
| **P2-7** | 夹具 `world_hash` 为 `WBV0-WORLD-v1` 域哈希，非 WBH2；DA-06 生产层未达（等 V0-02）；roster/facts 字节流未与 `compose_world_hash` 对齐 | `state.rs:43-48,148-170`；报告 §7.6/§10 | V0-02 用 `compose_world_hash` 并对齐段 7/14；报告已诚实登记 |
| **P2-8** | 报告 §0/§8“只需实现 SessionSaveSource 即可接入”偏乐观（需同时适配 `rule_hash`/`format_*`/`terrain()`/`elem`）；§11 V04-V014 需同步 v0-01 修复已实现项；`validate_slot` 未覆盖 `COM0/LPT0/CONIN$/CONOUT$`；`atomic_write` 无父目录 fsync（已注） | 报告 §0/§8/§11；`store.rs:136-150,268-300` | 更新报告；小项可忽略/注记 |

### 7.2 v0-04（P0×1 / P1×1 / P2×7）

| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| **P0-1** | 合入当前 main：`wb_api/src/content.rs` 测试块冲突（取并集）+ `bundle.rs` 3 处 E0063（`ContentIssueView.line/col`、`PowerDefView.params`、`ContentBundle.rule_count`） | `wb_api/src/content.rs:593-613`；`wb_sim/src/content/bundle.rs:135,219,283` | 按 `V0_01` 报告 §8.3 补丁（`line: d.line, col: d.col`；`params` 映射 `PowerParamDef→PowerParamView`；`rule_count: loaded.rules.len() as u32`）；实测 22+4+29 测试全过 |
| **P1-1** | 与 v0-17 编年史模板接口错位：content 8 条 key 与 v0-17 59 条 key 零重叠；占位符 `{rank}/{casus}/{city}/{old}/{new}/{old_house}/{new_house}` 不支持；v0-17 RON 解析器不识别真实文件包裹形态 | `content/lore/chronicle_templates.ron`；`wb_sim/src/content/bundle.rs:175-182`；v0-17 `templates.rs:606-627,947-1061` | 主进程裁决模板主表（建议 v0-17 59 条 + 并入 content 8 条 V1 模板并补角色/占位符）；V0-12 经 `apply_content_templates` 注入；更新双方报告 |
| **P2-1** | `BiomeTable::ids` 文档“按群系索引升序”实为按 id 字典序 | `wb_sim/src/content/tables.rs:155-158` | 改文档或按 `by_index` 迭代 |
| **P2-2** | `read_dir` 根级四文件在 `load_sub` 后 push 未排序；混合布局（根+子目录并存）下与 `source_set_from_files` 顺序不一致（诊断顺序可能不同；哈希应一致） | `wb_data/src/load.rs:690-706` | push 后对各桶按路径排序 |
| **P2-3** | `DirContentSource::read` 将 `io_errors` 整体转 `ContentError::Io`，丢失逐文件 `E-IO` 诊断（`load_dir` 保留） | `wb_data/src/source.rs:378-407` | 报告 open #7 已注；V0-08 若需逐文件诊断改用 `load_dir` 或扩展 `ContentFiles` |
| **P2-4** | `parse_chronicle_templates` 允许空 `text_zh`；`tier/kind/args` 忽略；模板不进 `data_hash`（仅 `source_hash` + bundle 字段） | `wb_data/src/source.rs:293-337`；报告 open #1 | 登记欠账；V1 完整 lore schema 纳入 `data_hash` 并走哈希版本说明 |
| **P2-5** | `ContentBundleError::Content.issues` 仅含 error（warning 仅计数），错误路径无法展示同批 warning | `wb_sim/src/content/bundle.rs:272-281` | 文档注明或提供 `all_issues` |
| **P2-6** | `wb_sim::content` 公开 re-export `wb_data::source` 的 I/O 适配器（`DirContentSource` 等），`wb_sim` 公共面暴露触碰 fs 的类型 | `wb_sim/src/content/mod.rs:49-54` | 为免 `wb_app→wb_data` 边的有意设计；文档注明或后续迁宿主 crate |
| **P2-7** | `source_set_from_files` 重复 `schema.ron`/`registry.ron` 塞入 `other`（报 `W-UNKNOWN-FILE` 而非重复错误）；合并后 `data_hash=be1298…db7c` 字面量未在合并树复跑 | `wb_data/src/source.rs:153-167`；报告 §6 | 重复项报明确错误；合并后跑 `content_bench` 复核字面量 |

### 7.3 v0-17（P0×1 / P1×2 / P2×7）

| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| **P0-1** | 合入当前 main 编译失败 E0252：根重导出 `HazardKind`/`WeatherKind` 与 `wb_sim::wx` 重名 | `wb_sim/src/lib.rs:64`（合并树）vs `:122-123` | 从 `pub use chronicle::recorder::{…}` 删去这两个名字（或统一为 wx 类型/别名）；实测删后 `wb_sim` 全测试绿 |
| **P1-1** | `chronicle::recorder` 镜像 `WeatherKind`/`HazardKind` 与 main `wb_sim::wx` 双定义（判别值/英文名一致，类型不同；`label_zh` 仅 v0-17 有） | `wb_sim/src/chronicle/recorder.rs:491-725`；main `wb_sim/src/wx/params.rs` | 统一为 `crate::wx::{WeatherKind,HazardKind}`（或 type alias）+ 保留 `weather_label/hazard_label` 自由函数；至少加 `From` 适配并标过渡 |
| **P1-2** | 与 v0-04 content 模板 key 零重叠 + 占位符不支持 + `parse_ron_templates` 不识别真实 content 文件包裹格式；报告 RON 示例与真实文件不符 | `templates.rs:148-510,606-627,947-1061`；报告 §4.1/§9.1.4 | 并入 content 8 条 key/模板与占位符（`{rank}/{casus}/{city}/{old}/{new}/{old_house}/{new_house}` 等）或改映射；文档改为经 `ContentBundle.chronicle_templates → apply_content_templates` |
| **P2-1** | `story_cards()` 按 `(score desc, created_tick, pattern_id, card_id)`，与 `wb_api::chronicle` 文档「`created_tick`/`card_id` 升序」矛盾 | `chronicle.rs:480-498`；`wb_api/src/chronicle.rs:41-42` | 对齐其一（建议改 wb_api 文档为 score 序，或实现按文档） |
| **P2-2** | `entry_importance` 索引条目缺 `by_id` 时回退 70/50/40，而 `wb_api` 文档写缺失取 0 | `chronicle.rs:761-770` | 对齐文档或实现 |
| **P2-3** | 模块位置 `wb_sim::chronicle` 偏离 V0_PLAYABLE_SLICE §4.2 的 `wb_sim::session::chronicle` | `wb_sim/src/lib.rs`；V0-02 计划 | 合并后 `wb_sim::session` re-export 或文档登记 |
| **P2-4** | `ingest` 日志缩短时只增不删；稀疏兜底后 `log_cursor` 跳 last 不再补洞；`ingest_chronicle` 快照签名对中间替换不敏感 | `chronicle.rs:390-431,456-476` | append-only 正常路径无碍；文档注明或改签名/清理语义 |
| **P2-5** | `{power}` 渲染为 `#PowerId` 数字（无神力名解析） | `templates.rs:1040` | 接 `ContentBundle`/lang 表后显示神力名（V0-12/内容任务） |
| **P2-6** | `entries(kind)` 按事件类别归类，与 `wb_api::chronicle` 文档 `ChronicleScope` 措辞不完全一致（kind 无 id，类别映射合理） | `chronicle.rs:104-124`；`wb_api/src/chronicle.rs:24-31` | R0 v0.4 文档对齐 |
| **P2-7** | 报告称“本分支无 wx / 合并后建议改别名”已过时；§3.2 示例 `life.take_events()` 等需与 main `LifeState` API 核对 | 报告 §3.1/§3.2/§9.2 | 合并时更新报告与示例 |

---

## 8. 报告一致性核对（审查要点 ⑤）

- **v0-03**：变更地图、段位表、API、错误码、27 测试、基准数字、DA-06 判据表均与代码/实跑一致；仅 §0/§8 接入描述需按 v0-01 修复后的新契约更新（P2-8）。
- **v0-04**：变更地图、投影规则、哈希口径、真实加载结果（124 文件/0 error/44 warnings/101+62/52/26/8/三层哈希）、测试计数、基准量级均与实跑一致；§9 编年史模板消费未提示 key 零重叠（P1-1）。
- **v0-17**：变更地图、28 种生产者表、59 模板、API、22 测试、600 tick 场景、基准数字（5.141 ms / 81.9 µs / 107 ns）均与代码/结果文件一致；§4.1 RON 示例与真实 content 文件形态不符、wx 镜像说明需随合并更新（P1-2/P2-7）。

---

## 9. 合并建议与合并前必修列表（审查要点 ⑥）

**总体顺序建议**：`v0-04` → `v0-17` → `v0-03`（互不阻塞，可并行打小补丁；三者合并后需一起跑 workspace 门禁）。

1. **v0-04（最先，修复量最小）**：
   - 必修：解 `crates/wb_api/src/content.rs` 测试块冲突（取并集）；`wb_sim/src/content/bundle.rs` 补 `line: d.line, col: d.col`、`params: PowerParamDef→PowerParamView`、`rule_count: loaded.rules.len() as u32`。
   - 合并后跑 `cargo test -p wb_sim -p wb_data -p wb_api --locked` + `content_bench` 复核 `data_hash=be1298…db7c`。
   - 后续（非阻塞）：P1-1 与 v0-17 联合对齐模板 key/占位符（建议随 V0-12/V0-17 收口）；P2-1/2/3/4/5/6/7 排期。
2. **v0-17（紧随）**：
   - 必修：`crates/wb_sim/src/lib.rs` 根重导出删去 `HazardKind, WeatherKind`（或改 `pub use crate::wx::{HazardKind, WeatherKind}` 并删镜像枚举/改 type alias）。
   - 建议同批：统一 `chronicle::recorder` 的天气/灾害类型到 `crate::wx`（P1-1），保留 `weather_label/hazard_label`；更新报告（P2-7）。
   - 合并后跑 `cargo test -p wb_sim --locked`（实测 371+22+1+21 全绿）。
   - 后续：P1-2 与 v0-04 模板对齐（随 V0-12）；P2-1/2/3/4/5/6 排期。
3. **v0-03（需小适配补丁，工作量最大但仍有限）**：
   - 必修（P0-1）：补 `SaveMetaView.rule_hash`（`meta()`/decode/peek + 测试字面量）与 `TerrainPlane.elem`（`terrain_plane_from_grid` 从 18C 取 + 测试字面量）。
   - 必修（P1-1）：段 3 改由 `meta.rule_hash` 生成（源写 2–4 忽略）；`encode` 忽略 `meta.format_major/minor`，用 `FORMAT_MAJOR/MINOR` 写头；更新 `t0_decode_rejects_unsupported_and_legacy_versions`。
   - 必修（P1-2）：实现段 18 的 `SessionSaveSource::terrain()` 回退（或由主进程明确采用宿主薄包装写段 18 并在契约/报告注明）；`elem` 18C 提取/编码。
   - 裁决（P1-3）：主进程在 R0 v0.4 明确 18D `gen_meta` 与 T-12 的关系（改名/扩展/入哈希），12 章登记段 7/8/11/14/16 会话格式（V04-V008..V013）。
   - 合并后跑 `cargo test -p wb_save --locked` + V0-02 接入后的 DA-06 生产层测试（`SimSession` save@N→load→续跑 vs `world_hash`）。
   - 后续：P2-1..P2-8 排期/文档修订；zstd/lz4 与 18C/16A/16D/16E/16B ecology_state/18D resources 等随 12 章/后续任务。

**不可合并的原因均非分支自身逻辑缺陷**，而是 main 推进（v0-01 修复 + `wx`）后的适配；按上述清单修复后可合并。建议 merge runner 固化：**合并后先 `cargo check --workspace --all-targets --locked` + `cargo test --workspace --locked` + fmt/clippy，全绿才提交/推送**。

---

## 10. 复核记录与证据

- **快照**：main `b0eeaf6c7cce414b56144e78daf11d4bfc145876`（审校起点）→ `a84e261`（审校结束前推进；`git merge-tree` 复跑结论一致）；分支 tip：`feat/v0-03-save-roundtrip e5d3b1e`、`feat/v0-04-content-bundle 9abccab`、`feat/v0-17-chronicle-feed 78de5c3`；`feat/v0-01-wbapi-contracts 03a2593`（已合 main）。三分支 worktree `git status --short` 审校前后均为空（只读）。
- **门禁命令**（`PATH=/e/rust/cargo/bin:$PATH CARGO_HOME=E:\rust\cargo RUSTUP_HOME=E:\rust\rustup`）：
  - v0-03：`CARGO_TARGET_DIR=E:\rust\target-review-v03417`（共享根，首次运行）`cargo test -p wb_save --locked`；`CARGO_TARGET_DIR=…\v003` `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`。
  - v0-04：`CARGO_TARGET_DIR=…\v004` `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test -p wb_data -p wb_sim -p wb_api --locked`、`cargo run -p wb_sim --example content_bench --locked`。
  - v0-17：`CARGO_TARGET_DIR=…\v017` `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test -p wb_sim --locked`（共享根首次运行，后独立 target 复跑）。
  - 合并树（临时 detached worktree `E:/新worldbox项目调查/game-worktrees/_review-v03417-merge`，审校结束已 `git worktree remove --force` + `prune`）：`merge03` `cargo check -p wb_save --all-targets --locked`；`merge04` `cargo check -p wb_sim -p wb_data -p wb_api --all-targets --locked` + `cargo test -p wb_sim --test content_bundle` / `-p wb_data --test content_pack` / `-p wb_api --lib`；`merge17` `cargo check -p wb_sim --all-targets --locked` + `cargo test -p wb_sim --locked`。
  - 所有临时 target 子目录（`…\v003,v004,v017,merge03,merge04,merge17`）与日志已删除；审校期间 E 盘一度满盘（0 MB free，由多任务并行 target 占用所致），清理后释放约 10 GB（`df` 9.8 GB free），未删除任何仓库/分支/worktree 源文件。
- **关键源码核对**：v0-03 `crates/wb_save/src/{session_io.rs:1-2217, session_io/state.rs:1-763, session_io/store.rs:1-484, terrain.rs:629-760, lib.rs}`、`tests/session_roundtrip.rs:1-1200`、`examples/bench_session_io.rs:1-261`、`results/session_io_run{1..3}.txt`；v0-04 `crates/wb_data/src/{source.rs:1-630, load.rs:320-710, lib.rs}`、`crates/wb_sim/src/content/{mod.rs, bundle.rs:1-316, tables.rs:1-181}`、`crates/wb_sim/src/lib.rs`、`crates/wb_sim/tests/content_bundle.rs:1-976`、`crates/wb_sim/examples/content_bench.rs:1-198`、`crates/wb_api/src/content.rs`、`content/lore/chronicle_templates.ron`、`content/README.md`；v0-17 `crates/wb_sim/src/{chronicle.rs:1-906, chronicle/recorder.rs:1-1237, chronicle/templates.rs:1-1136, lib.rs}`、`tests/chronicle_feed.rs:1-2138`、`results/chronicle_run{1..3}.txt`。
- **对照真实 API**：main `crates/wb_api/src/{save.rs, session.rs, chronicle.rs, content.rs, view.rs, command.rs, power.rs, lib.rs}`；`wb_sim/src/{session/host.rs, session/save.rs, wx/params.rs, wx/weather.rs, story/{event.rs, chronicle.rs}}`；`wb_headless/src/sim_save.rs`；`wb_data/src/{hash.rs, load.rs, validate.rs, schema/content.rs}`；`wb_save/src/{container.rs, terrain.rs, fixture.rs, blake3.rs, lib.rs}`；`wb_world/src/{chunk.rs, gen/mod.rs}`；`wb_core/src/blake3.rs`。
- **参考项目侧**：`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（§2/§3、§4.2 V0-03/04/17 行）、`CONTRACTS-R0.md` v0.3.2（`SAVE-00..22`、SAVE-18 T-12、`TYPE-05/20`）、`synthesis/qa/master-rulings-r0-v04.md`、`synthesis/qa/impl-review-v0-01-wbapi-contracts.md`、`synthesis/qa/content-ui-strings-audit.md`（模板 key 零重叠佐证）。

---

## 11. 修复复验（V0-04，任务 `v0-04-content-fix`，2026-12-18）

**分支**：`feat/v0-04-content-bundle @ 6a395f0`（=`9abccab` + merge `main @ 5d1bc45`，基于 `a84e261` v0-01 修复 / V0-05 / arch-sim / wx）。worktree `E:/新worldbox项目调查/game-worktrees/v0-04-content-bundle`，`git status --short` 为空；未 push / 未 merge 到 main。

**P0/P1/P2 逐条复验（对照 §2.2/§7.2）**

| ID | 结果 | 复验证据 |
|---|---|---|
| **P0-1** | ✅ 已修 | `wb_api/src/content.rs` 冲突取并集（`warning_count/warning_counts/to_session_config` + `line/col/rule_count/rule_hash` 断言同测）；`bundle.rs` 补 `ContentIssueView.{line,col}`（`issue_from_diag`）、`PowerDefView.params`（`PowerParamDef→PowerParamView`）、`ContentBundle.rule_count = loaded.rules.len() as u32`（真实包 104）；`content_bench.rs` 适配 main `generate_with/serialize_ron -> Result`。新测试 `t23` 断言 `rule_count==104`、全部神力 `params` 与 `wb_data` 逐条相等、解析诊断 `line/col` 为 `Some` |
| **P1-1** | ✅ 本分支侧收口（跨分支余项留 V0-17/V0-12） | 内容 8 条 `chron.*` key 与占位符集合固化为测试 `t24`（`{rank}/{casus}/{city}/{old}/{new}/{old_house}/{new_house}` 等逐条断言）；`wb_sim::content::bundle` 模块文档写明「key 零重叠 + V0-12 经 `ContentBundle.chronicle_templates → apply_content_templates` 注入，不走 V0-17 `load_ron_templates`」；报告 §9 补注。V0-17 侧（并入 8 条模板/补命名占位符/识别 `LoreChronicleTemplates` 包裹）不在本分支范围 |
| **P2-1** | ✅ 已修 | `BiomeTable::ids` 文档改为「按群系 id 字典序（索引序遍历 `bundle.biomes`）」，与实现一致 |
| **P2-2** | ✅ 已修 | `wb_data::read_dir` 根级文件追加后对 `biomes/powers/goods/recipes/other` 排序；新测试 `t26` 造根级+子目录并存临时目录，断言 `read_dir` 与 `source_set_from_files` 各桶相等、按 `(path,text)` 有序 |
| **P2-3** | ✅ 文档收口 | `DirContentSource` 文档注明 `io_errors → ContentError::Io` 丢失逐文件 `E-IO`，需逐文件诊断用 `wb_data::load_dir/read_dir`；报告 open #7 保留 |
| **P2-4** | ✅ 已修 | `parse_chronicle_templates` 空/空白 `text_zh` → `E-REQUIRED`（file/entry_id/field_path/hint）；新测试 `t24` 显式断言改模板文本只改 `source_hash`、不改 `data_hash/rule_hash`；`t14` 与 `wb_data` `t0` 补断言 |
| **P2-5** | ✅ 已修 | `ContentBundleError::Content` 新增 `all_issues: Vec<ContentIssueView>` + `all_issues()`（错误+警告同批）；测试 `t25` 断言 `all_issues().len() == issues().len() + warning_count()` 且含 `W-UNKNOWN-FILE` |
| **P2-6** | ✅ 文档注明 | `wb_sim::content/mod.rs` 注明 re-export `wb_data::source` I/O 适配器是为免 `wb_app→wb_data` 依赖边的有意设计 |
| **P2-7** | ✅ 已修 | `build_bundle` 预扫规范化 `schema.ron`/`registry.ron` 重复项 → `E-DUP-ID`（仅首个加载、不落入 `other`）；测试 `t25`。合并树复跑 `content_bench`：`data_hash=be1298…db7c`、`source_hash=821178…36b2`、`rule_hash=70cd94…9b0b`、合成 1024 `da904b…3739`，与 §2.1/合并前逐字一致 |

**merge main 结果**：仅 `wb_api/src/content.rs` 单测块 1 处冲突（取并集）；`wb_data/src/lib.rs`、`wb_sim/src/lib.rs`、`wb_data/src/load.rs`、`wb_data/Cargo.toml`、`Cargo.lock` 自动合并（blake3 单源以 main 为准）；`--locked` 生效。未发现 main 上的 `content-alignment-fix`/`content-lang-pack`（两分支均未并入 main，main `wb_data/src` 无 `content_pack` 对齐模块/scanner；无 `BIOME_KEYS`/`ContentCatalog`/`loc` 冲突）。

**门禁**（独立 target `E:\rust\target-v004`）：`cargo check -p wb_sim -p wb_data -p wb_api --all-targets --locked` PASS；`cargo fmt --all -- --check` PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` PASS（0 warning）；`cargo test --workspace --locked` PASS（exit 0；60 test binary，1804 passed / 12 ignored / 0 failed）。计数：`wb_sim` 372 lib(4 ignored)+24 `bootstrap`+**26 `content_bundle`**(原 22+新 4)+1 `pipeline_smoke`+21 `session_root`；`wb_data` 26 lib+4 `content_pack`+9+12+8+20+4 `registry_auras`；`wb_api` 30 lib+7 `contract_ports`+2 `size_report`；doctest 1。

**结论**：P0×1 + P1×1 + P2×7 全部处理（P1-1 本分支侧已固化契约/文档，V0-17 侧随 v0-17 修复/V0-12 收口）；合并 main 后全 workspace 门禁全绿、哈希字面量复跑一致。**可合并 main**（建议 merge runner 合入后仍按 §9 固化门禁复跑一次）。


---

## 11. V0-03 修复复验（task `v0-03-save-fix`，2026-12-18）

> 复验对象：`feat/v0-03-save-roundtrip` worktree（`E:/新worldbox项目调查/game-worktrees/v0-03-save-roundtrip`），在 `e5d3b1e` 上 `git merge main`（@ `5d1bc45`，**0 冲突**）+ 审校修复提交后。报告：`game/docs/V0_03_SESSION_SAVE_ROUNDTRIP_REPORT.md` §13（修复记录）与 §2/§3/§8/§9/§11 更新。目标：闭合 §7.1 P0×1 / P1×3 / P2×8，并验证 `merge main` 后全工作区门禁。

**merge main 结果**：文本无冲突（`wb_save/src/lib.rs` 自动合并；main 未触碰 `session_io*`）；带入 v0-01 修复 `03a2593`（`SaveMetaView.rule_hash`/`TerrainPlane.elem`/`SessionSaveSource::terrain`/`write_section_versioned`）、GEN_VERSION 3/WBH2、arch-sim、`wb_sim::wx` 等。合并后仅 P0-1 的 4 处 E0063；修复后全绿。金样字节（测试 19：`21,517 B` / blake3 `3471c293…a281`）**保持不变**（夹具线格式未改）。

**P0/P1/P2 逐条复验（对照 §7.1）**

| ID | 结果 | 复验证据 |
|---|---|---|
| **P0-1** | ✅ 已修 | `session_io/state.rs` `meta()` 补 `rule_hash: self.rule_hash`；`session_io.rs` `decode_detailed`/`read_peek_fields` 补 `rule_hash: world.rule_hash`；`terrain_plane_from_grid` 补 `elem`（从 `read_subzones` 取 `SUB_18C_ELEM` 原始载荷）；测试字面量补 `rule_hash`/`elem` |
| **P1-1** | ✅ 已修 | 段 3 = `meta.rule_hash`（`encode_detailed` 直接用 `meta.rule_hash`；`SessionState::write_sections` 停写段 3；`SectionCollector` 对段 0–4 静默忽略）；`encode_detailed` 删除 `meta.format_major != FORMAT_MAJOR` 拒绝并改以 `FORMAT_MINOR` 写头（忽略 `meta.format_*`）；测试 6 改写（容器头 major 0/2 拒载；源 `format_major/minor` ∈ {2/0, 0/0, MAX/MAX, minor=9} 被忽略且头恒 1/0）；测试 14 改写（源写保留段 0–4 被忽略且段 2/3/4 恒来自 meta） |
| **P1-2** | ✅ 已修 | 新增 `encode_section18_from_plane(plane, meta)`（18A RLE + `warm`→18B + `elem`→18C + `gen_version/gen_t/style`→18D `save_meta`）；`encode_detailed` 段 18 优先源载荷，未写则 `src.terrain()` 回退，两者皆无 `E-SAVE-INPUT`；`terrain_plane_from_grid` 提取 18C `elem`；新测试 20 覆盖「仅 `terrain()`+elem 往返」与「源段 18 优先于 `terrain()`」 |
| **P1-3** | ✅ 已文档化冻结边界，**待主进程 R0 v0.4 裁决** | 代码文档（`session_io.rs` GenMeta / `terrain.rs` `GEN_META_MAGIC`）与报告 §2.7/§11 `V04-V013` 明确：18D `"GM"`/`"gm"` 块为 V0-03 存档级 **`save_meta`**，非 R0 v0.3.2 T-12 `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`），且不入 `data_hash`/`world_hash`；线格式暂不变；建议裁决：T-12 留给 `WorldHeader`，本块改名 `save_meta`/保留过渡魔数 |
| **P2-1** | ✅ 文档化 | `peek_detailed` 文档与报告 §7.4/§12.5 注明全量 BLAKE3 校验（O(档大小)）；>10 档列表 V1 再评估快速 peek |
| **P2-2** | ✅ 已修 | `t0_decode_rejects_truncation_at_every_length` 改为 32²/0 人小夹具遍历 `0..bytes.len()` **全部**截断长度（decode+peek 双拒），另保留 64² 抽样与尾部追加 |
| **P2-3** | ✅ 已修 | `SectionCollector` 覆盖 `write_section_versioned(id, version, flags, payload)` 写入 `RawSection`（保留 version/flags）；`write_section` 等价 version=1/flags=0；已知段 version>1 → `E-SAVE-INPUT`（读侧必拒提前拦截）；未知段 flags 强制 `| SFLAG_UNKNOWN_OK`；新测试 21 验证 TOC 中段 21 `(version=1, flags=0x10)`、未知段 200 `(7, 0x20|UNKNOWN_OK)` 与 `decode` 透传 |
| **P2-4** | ✅ 文档化 | `encode_detailed` 文档 + 报告 §3.1/§7/§12.8 明确仅校验 18A 头 10 B、不整图解码（信任源；损坏源载荷由 `decode` 拒载，如需 encode 即验可加 `decode_18a` 预检并评估基准） |
| **P2-5** | ✅ 已修 | 新增 `decode_population_checked`：`decode_detailed` 对 `WBR2` 段 7 完整 `LifeSection::decode` 校验（magic/版本/排序/上限/截断/尾字节）并核对头部人数 == `persons.len()`；非 `WBR2` 旧容器/占位返回 0 兼容；新测试 22（合法 population=4；截断 roster 源 encode 成功但 decode 拒载 → `E-SAVE-CORRUPT`） |
| **P2-6** | ✅ 已修（文档） | `wb_api/src/save.rs` 模块段职责表注记「段 5/6 缺省由 codec 从 `SaveMetaView` 派生默认值（不写空占位）」；报告 §2.1/§11 新增 `V04-V016` 建议 |
| **P2-7** | ✅ 已修（文档） | 报告 §8 重写：明确 `SessionState::world_hash` 为夹具域哈希、生产层必须 `wb_world::hash::compose_world_hash`（WBH2），roster/facts 字节流对齐为 DA-06 最大接口风险；`gen_meta.gen_content_hash` 取 `WorldHeader.content_hash`、段 4 取 `bundle.data_hash` |
| **P2-8** | ✅ 已修 | 报告 §0/§8/§11 全面更新（接入步骤按 V0-01 最终契约：`meta()` 填 `rule_hash`、`format_*` 可 0/0；`write_sections` 写 5–22 不写 0–4；地形写 18 或 `terrain()` 二选一）；`validate_slot` 保留名补 `CONIN$`/`CONOUT$`（digits 覆盖 `COM0`/`LPT0`）并测试补 `COM0`/`LPT0` |

**修复测试与门禁**（`PATH=/e/rust/cargo/bin:$PATH CARGO_HOME=E:\rust\cargo RUSTUP_HOME=E:\rust\rustup CARGO_TARGET_DIR=E:\rust\target-v003`）：

- 测试：集成 `session_roundtrip` **22 passed**（原 19 + 新 20/21/22；调整 5/6/14）；`wb_save` lib **127 passed / 1 ignored**、`save_contract` **10 passed**、doctest **4 passed**。
- `cargo fmt --all -- --check`：PASS。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：PASS（0 警告）。
- `cargo test --workspace --locked`：PASS（exit 0；60 个 test-result 块；**1804 passed / 0 failed / 12 ignored**；ignored 均为既有 benchmark/heavy，无新增 `#[ignore]`）。

**未闭合/留给主进程**：P1-3 的 R0 v0.4 裁决（`V04-V013`：`save_meta` vs T-12 `gen_meta` 语义归属，当前线格式过渡、文档边界已冻结）；DA-06 生产层待 V0-02 `SimSession` 实现 `SessionSaveSource`（本分支已按最终契约提供 `terrain()` 回退/`rule_hash`/`format_*` 忽略，接入无阻塞）。

**结论**：P0×1 + P1×3（P1-3 文档冻结待裁）+ P2×8 全部处理；`merge main` 干净且全工作区门禁全绿、金样字节不变。**可合并 main**。

---

## 11. 修复复验（v0-17，任务 `v0-17-chronicle-fix`，2026-12-18）

- **分支**：`feat/v0-17-chronicle-feed`（worktree `E:/新worldbox项目调查/game-worktrees/v0-17-chronicle-feed`）
- **提交**：`c09b025`（`fix(v0-17): chronicle feed P0×1/P1×2 (root re-export name conflict, template key alignment) + P2 + merge main`）；其父 `9c4cd16` 为 `git merge main`（合入 `5d1bc45`：V0-01 修复、`wb_sim::wx`、`wb_sim::session`、`content/`、`story` 更新；`wb_sim/src/lib.rs` 文本自动合并后按 P0-1 修正）。未 push、未 merge 到 main。
- **P0×1 / P1×2 / P2×7 处理结果**：
  - **P0-1 ✅**：`wb_sim/src/lib.rs` 根 `pub use chronicle::recorder::{…}` 删去 `HazardKind`/`WeatherKind`（仅 `pub use wx::{…}` 唯一重导出），E0252 消除。
  - **P1-1 ✅**：`chronicle/recorder.rs` 删除镜像枚举，改 `pub use crate::wx::{WeatherKind, HazardKind}`（同一类型，测试以 `wb_sim::wx` 类型互相赋值验证）；保留 `weather_kind_label_zh`/`hazard_kind_label_zh` + `weather_label`/`hazard_label`。
  - **P1-2 ✅**：8 条内容包模板并入 `DEFAULT_TEMPLATES`（id `1401..=1408`，key/文案与 `content/lore/chronicle_templates.ron` 逐字一致，`template_id_for_kind` 覆盖 `RealmFounded/LeaderChanged/DynastyChanged/WarDeclared|HolyWarDeclared/CityFallen/FaithFounded/DragonSlain/DoomStart`；模板 59→67）；新增占位符 `{rank}`/`{casus}`/`{city}`/`{old}`/`{new}`/`{old_house}`/`{new_house}` 解析；`parse_ron_templates` 支持真实 `LoreChronicleTemplates(entries:[ChronTemplate(...)])` 包裹形态；测试 23 以真实文件验证 8 条解析、`apply_content_templates` 8/8、`load_ron_templates` 8/8 与渲染无残留；报告 §4.1/§4.2/§9 更新。
  - **P2-1 ✅**：`wb_api/src/chronicle.rs` 文档改为 `story_cards()` 按 score 降序 → created_tick → pattern_id → card_id（与 `sift::card_sort_key` 一致）。
  - **P2-2 ✅**：保留 tier 回退 `Permanent=70/Important=50/Minor=40` 并写入 `wb_api` 文档；测试 24 覆盖仅索引快照场景。
  - **P2-3 ✅**：`wb_sim/src/session/mod.rs` 重导出 `SimChronicle`/`ChronicleFilter`/`tick_chronicle`/`chronicle_from_story`（`V0_PLAYABLE_SLICE` §4.2 兼容路径）；测试 25 验证。
  - **P2-4 ✅**：`ingest_chronicle` 改整段切片相等比较（中间替换可检测、零分配）；`ingest` 增 `log_sparse` 语义（空洞线性兜底后保持扫描；短日志只增不删写入文档）；测试 24 覆盖中间替换。
  - **P2-5 ✅**：新增神力名表 `register_power_name`/`power_name`/`clear_power_names`；`{power}` 已登记显示名称、未登记 `#<id>`（默认模板 `#{power}`→`{power}`，原 `#id` 输出不变）；测试 25 覆盖。
  - **P2-6 ✅**：`wb_api/src/chronicle.rs` 文档改写 `entries(kind)` 为 V0 按 32 类 `EventCategory` 归类（`entry_kind_for_category`），注明 V1 可细化到 `ChronicleScope`。
  - **P2-7 ✅**：报告更新（§3.1/§9.2 wx 类型统一、§3.2 `LifeState::drain_events()` 与 `WorldSeed(cfg.seed)`、§4.1 真实 RON 包裹示例、§4.2 占位符、§5 API、§7 测试 25 例、§9 限制，新增 §10 修复复验记录）；`results/chronicle_run{1..3}.txt` 为修复前原始基准（修复未触及基准热点路径），未重跑。
- **复验门禁**（`CARGO_TARGET_DIR=E:\rust\target-v017`）：
  - `cargo fmt --all -- --check`：通过；
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过（0 warning）；
  - `cargo test --workspace --locked`：通过（60 个 test-result 段全部 `ok`，0 failed；`wb_sim` lib 372 passed / 5 ignored、`chronicle_feed` **25 passed**、`pipeline_smoke` 1 passed、doctest 0 passed / 1 ignored）；
  - `scripts/check_deps_gate.sh`：通过；`scripts/check_unsafe_scan.sh`：通过。
- **结论**：v0-17 审校问题 P0×1 / P1×2 / P2×7 全部闭合，合并 main 后 workspace 门禁全绿，**建议合并入 main**。
