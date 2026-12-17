# V0-01 独立审校报告：`wb_api` V0 垂直切片契约增量（task `review-v0-01-wbapi-contracts`，commit `45353a2`）

> **审校对象**：worktree `E:/新worldbox项目调查/game-worktrees/v0-01-wbapi-contracts`，分支 `feat/v0-01-wbapi-contracts`，commit `45353a2`（父/基线 `main @ f888a23`）。`git diff --stat f888a23 45353a2`：11 文件 / +2677 −31（`crates/wb_api/src/{session,chronicle,save,content,view,power,command,lib}.rs`、`crates/wb_api/tests/{contract_ports,size_report}.rs`、`docs/V0_01_WBAPI_CONTRACTS_REPORT.md`）；`Cargo.toml`/`Cargo.lock`/其他 12 crate 未改。审校结束时 worktree `git status --short` 为空（只读）。
> **权威依据**：`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（§2 缺口、§3.2 12 端口/§3.5 增量、§4.2 V0-01 行及 V0-02/03/04/07/08/09 接口）、`CONTRACTS-R0.md` v0.3.2（§3.2 `TYPE-01..35`、§3.4 `SAVE-00..22`、§8 v0.4 候选 `V04-01..16`/`V04-CE-*`/`V04-R*`/`V04-ARENA`）、`ARCHITECTURE_LAYERING_GUIDELINES.md`（G1–G12）、`synthesis/qa/arch-layering-u38.md`（P0-1 契约空转、P0-6 UI 抽象）、`SHARED_CONTEXT.md` §15（M-14 哈希单源）、`game/docs/V0_01_WBAPI_CONTRACTS_REPORT.md`。
> **审校方式**：只读审查全部新增/修改源码、测试、报告与全量 diff；对照 `wb_sim::story`、`wb_data::{load,validate,schema}`、`wb_save::{container,terrain,world_hash}`、`wb_world::{chunk,grid,gen,hash}`、`wb_core::{time,rng}` 真实 API；在 worktree 内实跑门禁（独立 `CARGO_TARGET_DIR=E:\rust\target-review-v001`，未写 C 盘）。未修改 game 仓库任何文件、未合并、未改分支、未做 git 写操作。
> **环境**：`rustc 1.100.1`（`E:\rust\cargo\bin`）；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜可合并（P0 = 0）。** 交付物范围克制、契约纯类型/对象安全/零新依赖/零 IO/零业务规则全部成立；`wb_api` 26 单测 + 4 `contract_ports` + 2 `size_report` 全绿；工作区 `fmt --check`、`clippy --workspace --all-targets --locked -D warnings`、`cargo test --workspace --locked`（实测 **1391 passed / 0 failed / 7 ignored**）全绿；`wb_api` 文档 `RUSTDOCFLAGS=-D warnings cargo doc -p wb_api --no-deps` 通过；`PowerHandler::apply` 移除在全仓无生产实现/引用（仅 `wb_api` 测试 Dummy）。新增类型与既有 crate 无同名冲突（仅 `EventView` 与 `wb_narrative::context::EventView` 同名，P2-3）。

**P0 × 0｜P1 × 4｜P2 × 13**。P1 均为「下游消费前的接口澄清/补字段」而非本分支编译/运行缺陷，建议：**合并本分支解除 V0-02/03/04/06/07/08/09 的契约阻塞**，同时主进程登记 R0 v0.4 `V04-V001…V007`，并在 V0-03/V0-02 合并前用小补丁或 v0.4 注记闭合 P1-1/P1-2/P1-4；P1-3 随 V0-04/V0-06 落地。

| 维度 | 评分 | 简评 |
|---|---:|---|
| ① 正确性/可用性（对象安全/可实现/语义） | 8.5 | 7 个新 trait 全部对象安全、Mock 可实现、默认方法合理；`TickClock` 整数逻辑自洽；`SessionError` 可读可扩展。P1-1/P1-2（存档端口与 WBSV 现实落差）、P1-3（观察器解析表）、P1-4（`world_hash` 口径）。 |
| ② 契约一致性（R0 v0.3.2/v0.4、M-14、既有类型） | 8.5 | 未改 R0 版本号；新增类型与既有 `Command`/`Layer`/`Phase`/`Q12`/`StateHash` 无冲突；`content_hash=data_hash` 与 R0 SAVE-04、`wb_data::hash` 一致；P2-3 同名、P2-4 版本号、P2-14 候选描述缺口。 |
| ③ 依赖边界（L1 纯度） | 9.5 | `cargo tree -p wb_api -e normal` 仅 `wb_core`；零外部 crate；无 `std::fs`/`Instant`/浮点/`HashMap`/`unsafe`/全局态；`TickClock` 放 L1 属纯节拍逻辑（P2-5 记录例外）。 |
| ④ 测试/文档/尺寸 | 8.5 | `contract_ports` 有效（对象安全编译断言、默认/覆盖、Mock 协议、TickClock 边界）；`size_report` 精确值+宽松上界有依据；`missing_docs` 0；报告 §6.1 计数与工作区 doc 口径有误（P2-1/P2-2）。 |
| ⑤ 兼容性（现有 crates/tests） | 9.5 | 除 `wb_api` 测试 Dummy 外全仓无 `PowerHandler` 使用者；1391 测试全绿；无新增 `#[ignore]`；`Cargo.lock` 未改。 |
| **总评** | **8.5 / 10** | 可合并；P1-1/P1-2/P1-4 建议在 V0-02/V0-03 合并前闭合。 |

---

## 1. 正确性与可用性（审查要点 ①）

### 1.1 对象安全与可实现性 — **PASS**
- `tests/contract_ports.rs:353-364` 以 `assert_object_safe::<dyn T>()` 静态断言 10 个 trait（新增 7：`GameSession`/`SessionDriver`/`ChronicleView`/`ContentSource`/`SessionSaveSource`/`SaveCodec`/`CommandSink` + `PowerHandler`/`ViewSource`/`WorldView`），全部无泛型方法、无 `Self` 返回；`GameSession: Send`（`session.rs:288`）、`ChronicleView/SaveCodec/ContentSource: Send + Sync`（`chronicle.rs:118`、`save.rs:111`、`content.rs:185`）满足跨线程只读快照/后台模拟线程要求。
- 方法签名对下游可行：`SimSession` 可持有 `SessionConfig`/`SimViewSource`/`SimChronicle`/`SaveSource` 并返回 `&dyn`；`view()` 返回 `Arc<dyn WorldView>` 克隆；`SessionDriver::new_session(&self, …)` 取 `&self` 以保对象安全（偏离设计稿无 `&self` 静态方法，但为 `dyn` 化所必需，合理）；`restore_session` 默认返回 `Unsupported`（`session.rs:356-363`），V0-03 可覆盖且不破 Mock。
- `SessionError`（`session.rs:230-270`）：`#[non_exhaustive]`、`Display + std::error::Error`、`From<ContentError>`/`From<SaveError>`；可读、可扩展。`ContentError`（`content.rs:143-175`）同样 `#[non_exhaustive]` + `Error`。`SessionEvent`（`session.rs:163-213`）`#[non_exhaustive]`，派生/不入哈希的边界写在模块文档（`session.rs:19-25`），允许 V0-07/17 追加变体。
- 默认方法合理：`WorldView::entity_ext` 默认 `None`（`view.rs:289-296`）不破坏 `DummyView`/`DemoWorld`/`TestWorld`；`ChronicleView::event` 默认 `None`（`chronicle.rs:132-136`）；`SessionDriver::restore_session` 默认 `Unsupported`。

### 1.2 `GameSession`/`SessionDriver`/`TickClock` 语义 — **PASS（附 P2-5/P2-6/P2-7）**
- `GameSession` 方法集覆盖 V0_PLAYABLE_SLICE §3.2 ① 全部 15 项并**追加** `world_hash() -> [u8;32]`（`session.rs:316-320`，供 V0-08 DA-06/存档点对拍）；`TickReport{tick,due_systems,deferred,fx,events}` 与设计一致（`session.rs:217-228`）；tick 类型统一 `wb_core::Tick(u64)`，`size/step/speed/due/committed` 为 `u32`，`PowerId(u16)`/`Cell`/`EventId`/`WorldId` 与既有 `wb_api` 类型一致，无 u32/u64 混用。
- `TickClock`（`session.rs:414-546`）逐行复核：
  - `1×=10 tick/s`、`MICROS_PER_TICK=100_000` 镜像 `wb_core::TimeConsts`（`wb_core/src/time.rs:117-123`）；`SPEED_LEVELS=[1,2,5,10]`、`MAX_CATCHUP=4` 与 V0_PLAYABLE_SLICE §3.2 ③/§6.1 一致。
  - 运行态 `due = acc_us*speed/100_000`（u128 防溢出），`us_per_tick = 100_000/speed` 对 1/2/5/10 整除；`take=min(due,4)`；`acc = (acc - take*us_per_tick) % us_per_tick` 保留亚 tick 余量并丢弃超上限欠账（`session.rs:510-519`），与报告 §2.1 描述一致；实测 1 s@1×=10 tick、10× 卡顿帧截断 4 且 `last_due=100`、下一帧不欠账（`session.rs:633-666`）。
  - 暂停忽略真实耗时、每帧消费 1 个逐步请求；`set_paused` 切换清亚 tick 余量；`set_speed` 吸附最近档位（并列取小）；`speed_achieved` 四舍五入千分比、`due==0→1000`（`session.rs:465-545`）。纯整数、同输入同输出，无墙钟。
  - 语义细节：暂停态消费逐步请求时 `last_due=0` 而返回 1（`session.rs:502-507`），宿主按报告 §4 V0-09 以 `speed_achieved(committed, last_due())` 回填会得 `due=0/committed=1/1000‰`；建议 `last_due=1` 或在文档说明（P2-5）。
- 会话控制语义：`set_speed/set_paused/request_step` 明确不入 `world_hash`/命令日志（`session.rs:286-287`、`331-338`），符合 12 §10.2；但 `TickClock` 与 `GameSession` 各持一份 speed/paused/step 状态，`GameSession::request_step` 在 trait 契约内无可查询/可观察结果，`set_speed` 吸附规则在 trait 文档与 `TickClock::set_speed` 两处重复（P2-7）。
- `submit` 语义（`session.rs:281-282, 301-302`）：文档称「回执 `Receipt` 立即返回（`Applied` 可标记延迟到阶段 1 的实际效果）」，但 `Receipt::Applied.affected` 在下一 tick 阶段 1 执行前不可知，存在「立即回执 vs 延迟生效」张力；V0-07/V0-09 需二选一并写明（提交时同步纯 `resolve` 立即给 `Refused`/`Applied{affected}` 并入队，或 `Applied` 仅占位、以 `SessionEvent::PowerUsed/PowerRefused` 为准）（P2-6）。

### 1.3 `ChronicleView` 与 `wb_sim::story` 可映射性 — **PASS（附 P2-9）**
- `EventView`（`chronicle.rs:38-57`）逐字段可映射 `HistoryEvent`（`wb_sim/src/story/event.rs:1586-1620`）：`event_id→id`、`tick→tick`、`category→EventCategory as u16`（`#[repr(u8)]` 32 类）、`importance`、`actors[0].id→actor`、`place→cell`、`text_key: u32`、`args: Vec<i32>`（`args[..arg_len]`，`MAX_ARGS=4`）、`narrative_ref.is_some()→narrative`；`EventLog::get(EventId)`（`event.rs:1951`）支持 `ChronicleView::event`。`text_key` 用 `u32` 而非设计稿 `String`、`args` 用 `i32` 而非 `i64`，与 `HistoryEvent` 一致，避免分配且可由 `SimChronicle` 持字符串表解析，合理（报告 §3 已注）。
- `ChronicleRowView`（`chronicle.rs:61-74`）可由 `ChronicleEntry`（`story/chronicle.rs:110-150`）+ 模板填词映射：`event_id/tick/category/cell` 直接取；`importance` 需回查 `EventLog::get(entry.event_id).importance`（`ChronicleEntry` 无 `importance` 字段）；`text` 为渲染后句子。
- `StoryCardView`（`chronicle.rs:81-106`）与 `sift::StoryCard`（`story/sift.rs:366-400`）字段一一对应（`&'static str→String`、`Vec<(&'static str,String)>→Vec<(String,String)>`）；仅省略 `text_source: TextSource`（`sift.rs:332-337`），V1 叙事来源披露时需追加（P2-9）。
- `entries(kind)` 的 `CHRONICLE_KIND_*`（0 全部/1 世界/2 聚落/3 个人，`chronicle.rs:25-32`）与 `wb_sim::story::ChronicleScope` 编码（Household=1/Settlement=2/Realm=3/World=4）不同，`ChronicleRowView` 不含 scope/actor/year；实现侧须做映射（`by_scope(World)` / `has_actor(id)` / `by_actor`），建议在 `chronicle.rs` 或 V0-17 文档写明（P2-9）。
- 实现可行性：`StoryState` 持 `log/chronicle/sift`（`story/mod.rs:213-247`）；`GameSession::chronicle(&self) -> &dyn ChronicleView` 要求 `&self` 返回稳定引用——由 `SimSession` 持有的 `SimChronicle` 实现（直接包裹/借用 `StoryState` 字段或将 `StoryState` 包装为 `SimChronicle` 并实现 trait），无需自引用；可接受。

### 1.4 `ContentSource`/`ContentBundle` 与 `wb_data` 可适配性 — **PASS（附 P2-8/P2-13）**
- `ContentFiles` 的 `(path,text)` 与 `wb_data::load::SourceSet`（`wb_data/src/load.rs:292-322`：`schema/registry/creatures/rules/biomes/powers/reactions/goods/recipes/prototypes/patches/interactions/other`）可确定性归类；`load_sources(&SourceSet) -> Loaded`（`load.rs:1453`）为纯函数，`build_bundle` 无需 `std::fs`，与 `wb_sim → wb_data` 依赖方向一致。`ContentSource` 放 `wb_api` 由宿主实现（`wb_app`/`wb_headless`），符合 V0-04/arch P1-2。
- `PowerDefView` ← `PowerDef`（`wb_data/src/schema/content.rs:225-253`）：`id/loc→name_key/kind→u8（PowerKind 判别序 Terrain=0…Divine=4）/base_radius→default_radius/max_radius/default_strength/cost_faith/cooldown_ticks/tags` 均可映射；**未投影 `params: Vec<PowerParamDef>`**，且 `default_radius` 与源字段名 `base_radius` 不同（P2-8）。
- `SpeciesView` ← `CreatureDef`（`schema/creature.rs:822-861`：`id/loc/sprite/tags/hp`）可映射；`BiomeView` ← `BiomeDef`（`schema/content.rs:160-181`：`id/loc`；无 `art_key`，报告称由 id 派生，可接受）；`ChronicleTemplateView` 无 `wb_data` schema（lore 未合入），报告已列内置默认模板过渡；`ContentIssueView` ← `ContentDiagnostic`（`validate.rs:47-66`）**丢弃 `line/col`**（P2-8）。
- `ContentBundle`（`content.rs:295-316`）覆盖 V0-04 所需 powers/species/biomes/templates/diagnostics 与 `data_hash/rule_hash/source_hash`；`power_index/power/species/biome/biome_by_id` 查表为线性、神力/群系规模小可接受；**未含 `names`、rules、goods、recipes**（报告 open #4；V0-04 验收的「96 规则」只能在 `wb_sim::content` 内校验，无法经 `ContentBundle` 交给内核/UI）（P2-8）。
- `ContentError`（`content.rs:144-160`）含 `Io/Unavailable/TooLarge/InvalidPath`；`build_bundle` 返回 `Result<ContentBundle, ContentError>` 但内容解析错误走 `diagnostics`（`ok()/error_count()`），`Err` 仅用于源/体积/路径级失败——报告未写明该二分，建议 V0-04 明确（P2-13）。

### 1.5 `SessionSaveSource`/`SaveCodec`/`LoadedSession` 与 `wb_save` WBSV 可适配性 — **PARTIAL（P1-1、P1-2、P2-11）**
- 可映射部分：`SaveMetaView` 的 `seed/tick/world_id/content_hash` ← `WorldMeta`（`wb_save/src/world_hash.rs:136-153`）；`size/style/gen_version/gen_t` ← 18D `WorldHeader`/`decode_18d`（`wb_world/src/gen/mod.rs:302-327`、`wb_save/src/terrain.rs:630-645`）；`population` ← 段 7；`format_major/minor` ← `SaveHeader`（`container.rs:83-85`）；`world_id` 的 `[u8;16]↔WorldId(u128)` LE 互转是无损双射（`session.rs:552-561`）。`SaveCodec::decode/peek` 可基于 `SaveReader::open/raw_section/unknown_section_ids/world_meta`（`container.rs:568-781`）实现；`sections: BTreeMap<u8, Vec<u8>>` 可保留未知段（符合 G3）。
- **P1-1（职责冲突 + 缺 `rule_hash`）**：
  1. `SaveMetaView`（`save.rs:42-65`）有 `content_hash`（段 4）但**无 `rule_hash`（段 3，SAVE-03「是」必写、加载前比对）**，也无 `epoch/seq`/`highwater`；`SaveCodec::encode(&self, src: &dyn SessionSaveSource)`（`save.rs:117`）除 `meta()` + `write_sections` 外无其他输入来源。
  2. `SessionSaveSource::write_sections` 文档写「写出模拟侧各段到 out（段号 0–22…）」（`save.rs:101-103`），而 `wb_save::SaveBuilder::build` 自动生成并**拒绝覆盖** `[0,1,2,3,4,5,6,7,14,18]` 段（`wb_save/src/container.rs:269-277`、`211-215`）；`SaveBuilder::new` 还需 `&WorldMeta + &WorldMap`（`container.rs:145`），`SaveCodec::encode` 拿不到 `WorldMap`。`wb_save::terrain::{encode_terrain_section,decode_terrain_section}` 均以 `WorldMap` 为入/出参（`terrain.rs:647-699`）。因此报告 §4 V0-03（报告 `:188`）「封装 `SaveBuilder`/`SaveReader`」**无法直接成立**，V0-03 需要 `wb_save` 新增「按 `SectionWriter` 收集段 → 组装 WBSV 容器」的原始构建 API（或扩展 `SaveBuilder` 接受预编码段），并明确 0–7/14/18 由谁写。
  3. `wb_api` 同时存在既有 `SaveSectionProvider::write_sections(&self, tick: Tick, out: &mut dyn SectionWriter)`（`command.rs:397-405`，R0 TYPE-20）与新 `SessionSaveSource::write_sections(&self, out)`（`save.rs:103`）：同角色两 trait，参数少 `tick`；V0-02/V0-03 会面临「实现哪个/都实现/谁消费」的歧义。建议在 R0 v0.4 `V04-V004` 注明 `SessionSaveSource` 为 V0 取代/补充关系（或标 `SaveSectionProvider` 过渡/废弃），并二选一明确段职责。
  4. `SectionWriter::write_section(id, payload)`（`command.rs:378-381`）无 version/flags 参数，无法表达 `SFLAG_UNKNOWN_OK`/段版本；V0-03 可由 codec 按段号给默认值，但应在契约/实现注明。
- **P1-2（`TerrainPlane` 偏窄、布局未定义）**：
  1. `TerrainPlane.hot` 声明「16 B/格行主序热层原始字节」（`save.rs:67-81`），但 `wb_world` 热层是 32×32 分块 SoA `ChunkHot`（`wb_world/src/chunk.rs:55-90`），`wb_save` 18A 是「每块 16 个字节平面 + RLE」（`wb_save/src/terrain.rs:1-30,177-230`），`decode_18a` 返回 `WorldMap`（`terrain.rs:415`）；`wb_world` 仅有 `write_cell`（`grid.rs:506`）与 `cells_row_major()` 迭代，**无公开的 `TerrainBase` bytes↔struct 转换**（`cell_from_planes`/`extract_chunk_planes` 在 `wb_save::terrain`，wb_sim 不可依赖）。因此 `WbsvCodec::decode` 需把 `WorldMap` 转置/重排为行主序 16 B/格（16 MiB@1024²、64 MiB@2048²），`SimSession` 恢复时需自行解析行主序字节→`TerrainBase`→`write_cell`（需在 `wb_world` 新增公开 helper），且热层体积在 `LoadedSession` 中与 `sections` 可能重复。
  2. `TerrainPlane.warm: Vec<u8>` 布局未定义：18B 是稀疏块编码（`block_index + has_aux + grazed[4096]+recover[4096]+[aux[4096]]`，`terrain.rs:488-628`），而 `wb_world` 暖层是 64×64 懒分配 `EcoLayer`；「暖层原始字节」既非 18B 子区原文也非稠密数组，wb_sim 无法解释。
  3. 18C 元素层（R0 v0.3.2 已补登 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`/`HeatSources`）在 `LoadedSession` 无落点：`wb_save::terrain::decode_terrain_section` 明确忽略 18C 内容（`terrain.rs:672-676`）；若 `sections` 不含原始段 18 载荷则 18C 丢失，违反 G3「未知段/字段跳过并保留」。`sections` 是否含段 18 原文、是否与 `terrain` 重复，报告未定义（报告 §2.4 写「含 5/7/8/11/14/16/18D/19/20/未知段等」，`terrain.rs:666-699` 又把 18D 解进 `gen_version/gen_t`）。
  4. 建议：明确 `TerrainPlane` 的精确布局与解码 owner（首选 `wb_world` 提供 `TerrainBase` 行主序/平面互转；`warm` 改为 `Option<Vec<u8>>` 并定义为 18B 原始子区或按块表；`LoadedSession.sections` 明确排除/保留 18 与 18C 原文；保留未知子区），并在 R0 v0.4 `V04-V004` 写明。

### 1.6 `EntityExtView` 覆盖 V0-06 观察器需求 — **PARTIAL（P1-3、P2-9）**
- 结构覆盖：`EntityExtView`（`view.rs:183-226`）含 `id/kind/species/action/reason/target/anim/facing/sex/age_years/needs[4]/health_q12/name_key`，位置由 `EntityView.pos` 提供；V0-P07「姓名/性别/年龄/当前动作/原因/目标/需求/健康/位置」在**字段槽位**上齐全（在 V0_PLAYABLE_SLICE §3.2 ② 建议 9 字段外追加 `reason/target/sex/name_key`，合理且 `Copy` ≤64 B 已断言）。
- **P1-3（解析表缺口）**：`species`（`u16`）可经 `ContentBundle.species` 下标 + `SpeciesView.name_key` 解析；但 `action: u8`/`reason: u8`/`name_key: u32`/`anim: u8` 是裸编号，`ContentBundle`（`content.rs:295-316`）无动作/原因/姓名/动画表（也无 `names`），`wb_api` 无枚举；`Person`（`wb_sim/src/life/roster.rs:218-277`）无姓名、无动作/原因/目标。V0-P07 要求显示中文「姓名/当前动作/原因」，V0-06/V0-12/V0-17 必须在消费前约定编号来源与文案表（例如 `ContentBundle` 追加 `action_labels`/`reason_labels`/`names` 或 `SimView`/`SimChronicle` 提供解析；姓名可由程序化生成 + id→String 表，须定义稳定编号规则），否则观察器只能显示原始数字。
- `needs: [u8;4]` 与 `wb_sim::life::Needs` 的 6 项 Q12 需求（`life/needs.rs:269-284`：hunger/energy/social/hygiene/recreation/shelter + 派生 safety）不一致：仅 4 项、8 bit 精度；需定义槽位顺序与量化（如 `q12 >> 4`）及取舍（建议饥饿/体力/社交/居所或卫生），V0-12 按此显示；如观察器要全部需求需追加（P1-3 附）。
- `health_q12: u16` 与 `Person.health_q12` 一致；`age_years` 可由 `born_tick`（可负）派生；`sex` 常量 0/1/2 与 `life::Sex` 映射简单；`target: Option<TargetRef>` 覆盖 10 类目标（`ids.rs`）。`facing`/`anim` 常量与 `wb_render::anim` 帧表索引需 V0-06/V0-10 对齐。

### 1.7 `PowerHandler` 收窄 — **PASS（附 P2-10）**
- 与 `wb_sim` 现实一致：全仓 grep（排除 `wb_api`）无 `PowerHandler` 实现/引用（仅 `wb_api/src/lib.rs:210-225,464-470,619-620` 与 `tests/contract_ports.rs:331-350,494-512` 测试 Mock）；`CommandKind::Power(PowerOp)`（`command.rs:41-46`）与 `wb_sim::command` 命令队列路径为既定唯一写入口。旧 `apply(&self, &dyn WorldView, …)` 在只读视图上无法写世界，属 arch P0「契约空转」，移除合理且与 V0_PLAYABLE_SLICE §3.5 第 2 条「由 `PowerService` 承接、`PowerHandler` 注明只读预览端口」一致。写世界由 `wb_sim::session::PowerService` 在阶段 1 执行 `preview=resolve=apply` 并回执 `Receipt`，经 `SessionEvent::PowerUsed/PowerRefused` 回流（`power.rs:138-156` 文档已写明）。
- 能力未丢失：`preview(&dyn WorldView, &PowerOp) -> PowerPreview` 与 `resolve(&dyn WorldView, &PowerOp, Tick) -> Result<Resolution, RefuseReason>` 保留；`Receipt`/`PowerEffects`/`Resolution` 类型不变。但 `PowerPreview` 仅 `(tick, revision)`、`Resolution`/`PowerEffects` 为零字段占位（`power.rs:88, 118-135`），V0-07 做预览圈/受影响格/效果位集时必须扩充；注意 `Resolution`/`PowerEffects` 是 unit struct，加字段是字面量构造破坏性变更（P2-10）。

---

## 2. 契约一致性（审查要点 ②）

- **R0 v0.3.2 未改**：`CONTRACTS-R0.md` 版本号/四表未动，符合「未批准不改 R0」；新增跨 crate 契约 7 项以 `V04-V001…V007` 建议候选列在报告 §3（`:163-175`），与现行 `V04-01…V04-16`、`V04-CE-*`、`V04-R*`、`V04-ARENA` 编号不冲突（前缀不同；主进程可重编号为 `V04-17…` 等）。7 项覆盖 session/chronicle/content/save/EntityExtView/PowerHandler+CommandSink/content_hash 口径，基本齐全；描述缺口见 P2-14（`world_hash` 方法、常量、`format_major/minor`、EntityExtView 追加字段、`rule_hash`）。
- **M-14（HashCadence 等）**：未新增 `HashCadence`/`StateHash`/`FirstDivergence` 副本；`state_hash()` 复用 `wb_api::StateHash`，`world_hash()` 返回 `[u8;32]`；未改哈希算法。`GameSession::world_hash` 的 M-14 口径表述不清（P1-4）。`ContentBundle.content_hash = data_hash` 与 R0 `SAVE-04`（`data_hash / content_hash`，`CONTRACTS-R0.md:601`）及 `wb_data/src/hash.rs:1-13`（「进存档段 4」）一致，`V04-V007` 的「若主进程认定段 4 为其他值」属过度保留，可由主进程据 R0+wb_data 注释直接关闭。
- **既有 `wb_api` 类型**：新类型命名未与 `Command`/`Layer`/`Phase`/`Q12`/`EntityView`/`ViewSource`/`SaveSectionProvider`/`StateHash` 等冲突；`PowerId`/`Cell`/`EventId`/`PermId`/`WorldId`/`Tick`/`TargetRef` 复用既有；`EntityExtView` 独立于 `EntityView` 不动旧布局；`CommandSink` 放 `command` 模块与 V0_PLAYABLE_SLICE §3.2 ④ 一致。跨 crate 同名：仅 `wb_api::chronicle::EventView` 与 `wb_narrative::context::EventView`（`wb_narrative/src/context.rs:92`，根 re-export `wb_narrative/src/lib.rs:61-63`）同名异义（P2-3）。
- **破坏性变更**：`PowerHandler::apply` 移除是公共 trait 删方法，`WB_API_VERSION` 仍为 1（`lib.rs:105-107`）；G3/R0 版本规则要求删改升 major 并登记 23 章表。鉴于零外部实现者、仍处 1.0 前占位期，建议主进程在批准 `V04-V006` 时明确「保持 1 或 bump major」并记为 `[CONTRACT-CHANGE]`（P2-4）。
- **R0/指南同步**：R0 `TYPE-05`（`CONTRACTS-R0.md:534`）仍列 `apply`；`ARCHITECTURE_LAYERING_GUIDELINES.md:71` 仍写「`PowerHandler::preview` 与 `apply` 共用 `resolve`」；登记 v0.4 时一并改注。

---

## 3. 依赖边界（审查要点 ③）— **PASS**

- `crates/wb_api/Cargo.toml` 未改（仅 `wb_core`）；`cargo tree -p wb_api -e normal --locked` 输出仅 `wb_api → wb_core`；`Cargo.lock` 未改；零外部 crate。
- 新代码无 `std::fs`、`std::time::Instant/SystemTime`、`f32/f64`、`HashMap/HashSet`、`unsafe`、全局态、`unwrap/expect/panic!`（仅 `#[cfg(test)]` 内测试用 `expect`：`save.rs:226/228`、`content.rs:519`）；无墙钟（`TickClock` 只吃宿主传入 `real_dt_us`）；无业务规则/世界状态/IO。`#![forbid(unsafe_code)]` 保持。
- `wb_api` 不依赖 `wb_sim`/`wb_data`/`wb_save`/`wb_world`；反向：`wb_save` 不依赖 `wb_sim`、`wb_sim` 不依赖 `wb_save` 的依赖倒置由 `SessionSaveSource`/`SaveCodec` 端口成立。
- 架构纯度例外：`TickClock` 含约 130 行具体状态机实现放在 `wb_api::session`（`session.rs:414-546`），与 `ARCHITECTURE_LAYERING_GUIDELINES.md` G6「`wb_api` 纯类型+trait，无任何实现」及 `V0_PLAYABLE_SLICE.md` §3.2 ③「放 `wb_app::session` 或 `wb_sim::session`」不一致；但其为纯整数节拍逻辑、无世界状态/IO，放 L1 可让 `wb_app` 与 `wb_headless` 共用同一实现与测试（报告 §5.4 已说明理由）。建议作为 `V04-V001` 的显式例外登记，或若坚持 G6 则迁 `wb_sim::session` 由两端依赖（P2-5）。

---

## 4. 测试/文档/尺寸（审查要点 ④）

### 4.1 门禁实跑（独立 target：`E:\rust\target-review-v001`）
| 检查 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check` | **通过**（退出 0） |
| wb_api 测试 | `cargo test -p wb_api --locked` | **通过**：单元 26 + `contract_ports` 4 + `size_report` 2；0 失败 |
| 工作区 clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **通过**（退出 0，0 警告） |
| wb_api 文档 | `RUSTDOCFLAGS="-D warnings" cargo doc -p wb_api --no-deps --locked` | **通过**（退出 0） |
| 工作区文档 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **失败（退出 101，既有问题，非本分支引入）**：`wb_render`/`wb_world`/`wb_data`/`wb_core` 多处 broken intra-doc links/private link（如 `wb_data/src/q12.rs:3`、`wb_render/src/audio/mod.rs:15`、`wb_world/src/edit/mod.rs:18`）；`wb_api` 无告警 |
| 工作区测试 | `cargo test --workspace --locked` | **通过**：**1391 passed / 0 failed / 7 ignored**（48 个 `test result` 块，含 5 个 doctest 块）；`wb_api` 26+4+2；既有 ignored：`wb_core` 1、`wb_render` 1、`wb_save` 1、`wb_sim` 3、`wb_world` 1；无新增 `#[ignore]` |
| 依赖 | `cargo tree -p wb_api -e normal --locked` | 仅 `wb_core` |

### 4.2 `tests/contract_ports.rs` 有效性 — **PASS**
- `all_v0_ports_are_object_safe`（`:353-364`）10 个 `dyn` 编译断言，能区分「非对象安全 trait」；
- `entity_ext_default_and_override`（`:367-393`）覆盖默认 `None` 与覆盖 `Some`，并断言既有 `EntityView` 不受影响；
- `mock_session_runs_the_v0_protocol`（`:396-513`）跑通 `GameSession` 全部方法 + `SessionDriver::new_session`/默认 `restore_session→Unsupported` + 空 `pack_id→SessionError::Content` + `SaveCodec` encode/peek/decode/坏档 + `CommandSink` + `PowerHandler`；Mock 实现完整可编译；
- `tick_clock_host_pacing_contract`（`:516-540`）覆盖 1 s 截断、暂停/逐步、同输入同输出；结合 `session.rs` 单测（`604-734`）覆盖 50×20 ms、60×16 667 µs、60×16 666 µs 余量、10× 200 tick、卡顿截断 `last_due=100/40‰`、不欠账、2×/5×、吸附表、暂停清余量、上限 4、`reset`、`due==0→1000‰`，边界充分。
- 小瑕疵：`contract_ports.rs:539` `let _ = WorldSeed(3271);` 为消 import 的冗余语句；`tick_clock_host_pacing_contract` 的「同输入同输出」循环对比同实现两个实例，判定力弱（数值断言已由单测覆盖）（P2-15）。

### 4.3 `size_report` — **PASS**
- 新增 `size_of_v0_01_contract_increment_types`（`size_report.rs:54-79`）：`SessionPhase=1`、`StartMode=1`、`SessionConfig=48`/align 8、`TickClock=24`、`SpeedReport=16` 精确断言，注释给出字段算术；`TickReport≤64`、`SessionEvent≤48`、`EntityExtView≤64`、`EventView/ChronicleRowView≤96`、`StoryCardView≤192`、`SaveMetaView≤96`（注释 88）、`TerrainPlane≤64`、`ContentBundle≤256`、`PowerDefView≤128` 为上界；实测全过，阈值有依据且不涉 R0 预算数字。备注：精确 `size_of` 对非 `repr(C)` 结构体属编译器布局相关（与既有 `size_report.rs` 同风格，可接受）。

### 4.4 文档/注释/报告一致性 — **PARTIAL（P2-1、P2-2、P2-14）**
- `missing_docs` 0（`cargo doc -p wb_api -D warnings` 通过）；`#[non_exhaustive]` 用于 `SessionEvent`/`SessionError`/`ContentError`，恰当；`SessionConfig`/`TickReport`/`SaveMetaView`/`EntityExtView`/`ContentBundle` 等为公开字段结构体（与既有 `Command`/`PowerOp` 风格一致；后续加字段对下游字面量构造为源码破坏，需走版本/变更流程——可接受但应在 v0.4 注明）。
- 报告 §1/§2/§4/§5/§7 与代码逐项核对基本准确；发现的不一致：
  - §6.1（报告 `:229`）称「输出末尾可见 1365 passed / 0 failed / 7 ignored」，实测 **1391 passed / 0 failed / 7 ignored**（差 26，恰为 `wb_api` 26 个单测，疑为汇总时漏计）；ignored 列表补 `wb_core` 1。
  - §5.2（报告 `:196`）「新增 5 个 trait（…共 7 个）」措辞自相矛盾，应为 7 个。
  - §4 V0-08（报告 `:186`）「`state_hash() -> wb_api::StateHash`（32 B…）」：`StateHash` 为 296 B（`Tick` 8 + `world_hash` 32 + `PartsHash` 256，`size_report.rs:37-39`），仅 `world_hash` 为 32 B。
  - §2.4/§4 V0-03（报告 `:148, :188`）「封装 SaveBuilder/SaveReader」与 `SaveBuilder` 自动段不可覆盖/需 `WorldMap` 的现实不符（P1-1）；§2.4 称 `TerrainPlane.hot` 行主序与 `wb_save` 18A 平面布局的转换工作未披露（P1-2）。
  - §6 表格「工作区 clippy/fmt/doc -D warnings/test --locked 全绿」在交付描述中出现，但报告 §6 仅列 `wb_api` 文档通过；工作区 doc 因既有其他 crate 断链失败（P2-2），非本分支回归，建议交付口径改为「wb_api doc 通过；工作区 doc 既有失败另立任务」。
  - §3 候选表 `V04-V001` 未列 `GameSession::world_hash`、常量与 `world_id_*` 助手；`V04-V004` 未列 `format_major/minor`；`V04-V005` 未列 `reason/target/sex/name_key` 追加字段；`V04-V007` 未提 `rule_hash` 缺口（P2-14）。

---

## 5. 与前序请求/现有 crates 兼容性（审查要点 ⑥）— **PASS**
- 全仓 grep（`crates/**` 排除 `crates/wb_api/`）：`PowerHandler`、`SessionSaveSource`、`SaveCodec`、`GameSession`、`SessionDriver`、`TickClock`、`CommandSink`、`ContentSource`、`ChronicleView`、`EntityExtView`、`entity_ext` 均**零引用**；`PowerHandler::apply` 仅 `wb_api` 自身测试曾使用（已同步移除）。`PowerHandler` 签名变化不破坏任何现有 crate。
- 工作区 1391 测试全绿（含 `wb_save`/`wb_sim`/`wb_world`/`wb_render`/`wb_app`/`wb_headless` 既有全部测试）；无新增 `#[ignore]`；无 `Cargo.lock` 变更；无 `Cargo.toml` 依赖变更。
- `wb_api` 既有 `DummyPower` 适配只读 trait；`lib.rs:464-470` 断言 `Receipt::Applied` 仍可构造、`entity_ext` 默认 `None` 不破坏 `DummyView`。

---

## 6. 问题清单（P0/P1/P2，逐条 file:line + 建议）

> 路径相对 worktree `E:/新worldbox项目调查/game-worktrees/v0-01-wbapi-contracts`；`参考项目` 侧文件用 `synthesis/...` 标注。P0 = 合并前必修；P1 = 下游消费前须闭合/主进程登记；P2 = 排期或文档修订。

### P0（0）
无。

### P1（4）
| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| **P1-1** | **save 端口职责与 WBSV 现实冲突 + `SaveMetaView` 缺 `rule_hash`**：① `SaveMetaView` 无段 3 `rule_hash`（SAVE-03 必写）及 `epoch/seq/highwater`；② `SessionSaveSource::write_sections` 写「段号 0–22」与 `SaveBuilder` 自动段 `[0–7,14,18]` 不可覆盖、`SaveBuilder` 需 `&WorldMap` 冲突；`SaveCodec::encode(&dyn SessionSaveSource)` 拿不到 `WorldMap`，V0-03 无法仅靠 `SaveBuilder`/`SaveReader` 适配；③ 与既有 `SaveSectionProvider`（TYPE-20，多 `tick` 参数）重叠；④ `SectionWriter` 无 version/flags。 | `crates/wb_api/src/save.rs:42-65,97-132`；`crates/wb_api/src/command.rs:378-405`；`wb_save/src/container.rs:145,211-215,269-277`；`wb_save/src/terrain.rs:647-699`；报告 `docs/V0_01_WBAPI_CONTRACTS_REPORT.md:148,188` | 主进程在 R0 v0.4 `V04-V004` 明确：`SessionSaveSource` 负责哪些段（建议非容器段 5/7/8/11/14/16/18D/19/20，或全部模拟段），`wb_save` 新增「按 `SectionWriter` 收集 → 组装 WBSV」原始 API（或扩展 `SaveBuilder`）；`SaveMetaView` 补 `rule_hash: [u8;32]`（及视需要 `epoch/seq/highwater`）或明确由 `write_sections` 写段 3/4；`SaveSectionProvider` 标过渡/废弃或 alias；`SessionSaveSource::meta()` 的 `format_major/minor` 约定 0/0 由 codec 填（见 P2-11）。 |
| **P1-2** | **`TerrainPlane`/`LoadedSession` 偏窄、布局未定义**：`hot` 行主序 16 B/格与 `wb_world` SoA `ChunkHot`/18A 16 平面不同且 `wb_world` 无公开 bytes↔`TerrainBase` 转换；`warm: Vec<u8>` 未定义（18B 为稀疏块编码）；18C 元素层无落点（`decode_terrain_section` 忽略 18C）；`sections` 与 `terrain` 对段 18/18C 的归属与重复未定义。 | `crates/wb_api/src/save.rs:67-92`；`wb_world/src/chunk.rs:55-90`；`wb_save/src/terrain.rs:1-30,177-230,488-628,666-699`；`wb_world/src/grid.rs:506,667`；报告 `:149,188` | 明确 `TerrainPlane` 精确布局与 owner：建议 `wb_world` 提供 `TerrainBase` 行主序/平面转换（或 `wb_api::save` 改携带 18A/18B/18C 原始子区 + 维度，由 `wb_world` 解码）；`warm` 定为 `Option<Vec<u8>>` 并写明布局/块表；`LoadedSession.sections` 明确是否含段 18/18C 原文并保留未知子区（G3）；在 `V04-V004` 登记。 |
| **P1-3** | **观察器解析表缺口**：`EntityExtView` 的 `species/action/reason/name_key/anim` 为裸编号，`ContentBundle` 无动作/原因/姓名/动画表（无 `names`），`Person` 无姓名/动作/原因/目标；V0-P07 需中文姓名/动作/原因；`needs[4]` 与 `life::Needs` 6 项 Q12 不一致（精度/槽位未定义）。 | `crates/wb_api/src/view.rs:183-226`；`crates/wb_api/src/content.rs:295-316`；`wb_sim/src/life/roster.rs:218-277`；`wb_sim/src/life/needs.rs:269-284`；报告 `:154,237-238` | V0-04/V0-06 前定表：`ContentBundle` 追加 `names`（或程序化姓名生成 + 稳定 id→String 表）、`action_labels`/`reason_labels`（或 `SimView`/`SimChronicle` 提供解析方法）；写明 `needs` 4 槽顺序与量化（如 `q12>>4`，取 hunger/energy/social/shelter）及未含项；在 `V04-V005` 注明追加字段与常量。 |
| **P1-4** | **`GameSession::world_hash` 口径与 DA-06 单源不清**：新增 `world_hash()` 超出 V0_PLAYABLE_SLICE §3.2 ①；doc 称「口径同 `StateHash.world_hash`（M-14 单源 `wb_world::hash`）」，但 M-14 说对外全图 `world_hash` 为 `wb_save::world_hash`（WBH2，当前签名吃 `TestEntity`/`EventRecord`），`wb_sim` 又不能依赖 `wb_save`；V0-02/03/08 若各算一套，DA-06 对拍必失败。 | `crates/wb_api/src/session.rs:316-320`；`wb_save/src/world_hash.rs:372-391`；`wb_world/src/hash/world.rs:145-175`；`synthesis/blueprint/SHARED_CONTEXT.md` §15（M-14）；报告 `V04-V001` `:167` | 在 `V04-V001`/M-14 注记中定死：`world_hash` = `wb_world::hash::world_layer_hash_with_extras` + 名册/事实 `HashPart` 的规范组合（或把规范组合函数移入 `wb_world::hash` 供 `wb_sim` 与 `wb_save` 共用）；V0-02/V0-03/V0-08 在 DA-06 测试前对齐同一字节流；`wb_save::world_hash` 改为委托/复用。 |

### P2（13）
| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| **P2-1** | 报告测试计数不符：写 1365 passed / 0 failed / 7 ignored；实测 1391 passed / 0 failed / 7 ignored（差 26=wb_api 单测），ignored 列表漏 `wb_core` 1。 | 报告 `:229` | 更正数字与 ignored 清单（实测见 §4.1）。 |
| **P2-2** | 交付描述「工作区 doc -D warnings 全绿」不实：工作区 doc 因 `wb_render`/`wb_world`/`wb_data`/`wb_core` 既有 broken intra-doc links 失败（非本分支引入）；`wb_api` doc 通过。 | 交付说明；`wb_data/src/q12.rs:3`、`wb_render/src/audio/mod.rs:15`、`wb_world/src/edit/mod.rs:18` 等 | 交付/报告口径改为「`wb_api` doc 通过；工作区 doc 既有失败另立任务」；可顺手修 `wb_api` 无关 crate 断链（不属本任务）。 |
| **P2-3** | 跨 crate 同名异义：`wb_api::chronicle::EventView` vs `wb_narrative::context::EventView`（根 re-export，字段集不同：`fact_id/text_key:String/text_args` vs `id/text_key:u32/args:i32`）。 | `crates/wb_api/src/chronicle.rs:38`；`wb_narrative/src/context.rs:92`、`wb_narrative/src/lib.rs:61-63` | 改名其一（如 `ChronicleEventView` / `NarrativeEventView`）或 R0 登记白名单；`wb_app` 同时 `use wb_api::*; use wb_narrative::*;` 时会歧义。 |
| **P2-4** | `PowerHandler::apply` 移除属破坏性变更，但 `WB_API_VERSION` 仍为 1，未标 `[CONTRACT-CHANGE]`。 | `crates/wb_api/src/power.rs:157-168`；`crates/wb_api/src/lib.rs:105-107`；`CONTRACTS-R0.md:534` | 主进程批准 `V04-V006` 时明确保持 1 或 bump major，并记 23 章兼容表；同步 R0 TYPE-05 与 `ARCHITECTURE_LAYERING_GUIDELINES.md:71` 的 `apply` 措辞。 |
| **P2-5** | `TickClock` 具体实现放 `wb_api::session`，与 G6「wb_api 无实现」及 V0_PLAYABLE_SLICE §3.2 ③（`wb_app::session`/`wb_sim::session`）不一致；暂停态逐步消费时 `last_due=0` 而返回 1（`speed_achieved(1,0)`→due=0/1000‰）。 | `crates/wb_api/src/session.rs:395-546`（暂停分支 `:502-507`） | 作为 `V04-V001` 显式例外登记（纯整数、不进 hash/存档/回放）或迁 `wb_sim::session`；暂停态逐步时 `last_due=1` 或在文档说明。 |
| **P2-6** | `GameSession::submit` 立即返回 `Receipt` 但世界写入延迟到下一 tick 阶段 1：`Receipt::Applied.affected` 在提交时不可知，与 `SessionEvent::PowerUsed/PowerRefused` 的权威回执关系未定义。 | `crates/wb_api/src/session.rs:281-282,301-302`；报告 `:156,185` | 明确二选一：提交时同步纯 `resolve` 立即给 `Refused`/`Applied{affected}` 并入队；或 `Applied` 仅占位、以 `SessionEvent` 为准；V0-07/09 toast 按此实现。 |
| **P2-7** | 会话控制状态双份：`TickClock` 与 `GameSession::{set_speed,set_paused,request_step,phase}` 重复 speed/paused/step；`GameSession::request_step` 无查询/可观察效果；吸附逻辑两处；`SessionPhase` 迁移（谁把 `Preparing→Running`、`new_session` 返回何阶段、`Ended` 条件）未定义。 | `crates/wb_api/src/session.rs:145-156,331-338,465-476,501-509`；报告 `:187` | 明确 `TickClock` 为节奏唯一 owner（`GameSession` 控制方法仅镜像/记录供 HUD）或反之；`request_step` 语义写明；补 `SessionPhase` 状态迁移说明。 |
| **P2-8** | 内容视图信息损失：`ContentIssueView` 丢 `ContentDiagnostic.line/col`；`ContentBundle` 无 `rules/goods/recipes/names`（V0-04 验收含 96 规则）；`PowerDefView.default_radius` ← `PowerDef.base_radius` 命名漂移且未投影 `params: Vec<PowerParamDef>`；`name_key` 以 `""` 表 `loc=None`。 | `crates/wb_api/src/content.rs:204-226,260-285,295-316`；`wb_data/src/validate.rs:47-66`；`wb_data/src/schema/content.rs:225-253` | 追加 `line/col`、`params`（或参数摘要）；注明规则校验在 `build_bundle` 内完成/后续加 `rules`；字段名注释对齐 `base_radius`/`loc`；报告 `:238` 同步。 |
| **P2-9** | 编年史映射细节未写明：`entries(kind)` 0..3 与 `ChronicleScope`（1=Household,2=Settlement,3=Realm,4=World）不同；`ChronicleRowView.importance` 需回查 `EventLog`（`ChronicleEntry` 无此字段）；`EventView.text_key: u32` ↔ `ChronicleTemplateView.key: String` 需 u32→key 表；`recent` 升/降序未定；`StoryCardView` 省 `text_source`；`EventView.actor` 仅 `actors[0]`。 | `crates/wb_api/src/chronicle.rs:38-57,60-74,81-106,119-124`；`wb_sim/src/story/chronicle.rs:110-150`；`wb_sim/src/story/sift.rs:332-337,366-400` | 在 `V04-V002`/`V04-V007` 或 `chronicle.rs` 文档写明 scope 映射、重要性回查、字符串表归属、`recent` 顺序；V1 需披露时补 `text_source`。 |
| **P2-10** | `PowerPreview`/`Resolution`/`PowerEffects` 仍为零字段/两字段占位；报告称「公共字段只增不改」，但 `Resolution`/`PowerEffects` 是 unit struct，加字段对字面量构造是破坏性变更；V0-07 preview=resolve=apply 需要 bbox/affected/effects。 | `crates/wb_api/src/power.rs:88,118-135`；`crates/wb_api/tests/contract_ports.rs:243,316`；报告 `:236` | 与 V0-07/21 章一次性定稿这些类型（作为受控破坏变更，bump 版本/登记 R0 v0.4），避免 V0-07 与 V0-09 各自追加冲突。 |
| **P2-11** | `SaveMetaView` 混入容器头字段 `format_major/minor`，而 `SessionSaveSource::meta()` 由 `SimSession` 实现（不知 WBSV 版本）；`SaveCodec::peek` 为填 `population/size/style/gen_version/gen_t` 仍需解析段 7/18D，与「不做全量解码」表述需对齐。 | `crates/wb_api/src/save.rs:41-65,126-131` | 文档约定 `SessionSaveSource::meta()` 的 `format_major/minor=0/0`、由 `SaveCodec` 覆盖；或拆 `SaveContainerHeader`；`peek` 文档写明「仅解析元数据段，不解 18A/18B 全量」。 |
| **P2-12** | 错误上下文：`SessionError::InvalidConfig(&'static str)`/`Generation(&'static str)` 无法携带动态值（size/seed/字段名）；未实现 `Error::source()`（`Content`/`Save` 内因）。 | `crates/wb_api/src/session.rs:230-270` | 与 E1 结构化错误任务一并评估（如 `InvalidConfig { field, detail }` 或 `String`）；补 `source()`。 |
| **P2-13** | 内容读取/构建语义：`SessionDriver::new_session(cfg, Arc<dyn ContentSource>)` 迫使 driver 每次 `read()`+`build_bundle`，宿主为 UI 取 `ContentBundle` 时可能重复读盘/解析；`build_bundle` 返回 `Result<_, ContentError>` 但内容错误在 `diagnostics` 中（`Err` 仅源/体积/路径级），语义未写明。 | `crates/wb_api/src/session.rs:345-351`；`crates/wb_api/src/content.rs:144-160,295-322`；报告 `:184` | V0-02/V0-04 文档写明 `ContentSource` 可缓存/`build_bundle` 失败二分；如需可追加 `new_session_with_bundle(cfg, Arc<ContentBundle>)` 或 `SessionDriver` 持缓存（只增）。 |

（另有 P2-14 候选描述缺口与 P2-15 测试小瑕疵，见 §4.4 与 §4.2：`V04-V001` 未列 `world_hash`/常量/`world_id_*`；`V04-V004` 未列 `format_major/minor`；`V04-V005` 未列追加字段；`V04-V007` 未提 `rule_hash`；报告 `:196`「5 个 trait…共 7 个」；报告 `:186` `StateHash` 写成 32 B；`contract_ports.rs:539` 冗余 `let _ = WorldSeed(3271);`。）

---

## 7. 对下游任务的接口风险摘要（审查要点 ① 下游）

| 下游 | 风险 | 建议动作 |
|---|---|---|
| **V0-02** `wb_sim::session` | ① `GameSession::world_hash` 与 `wb_save::world_hash` 字节流须一致（P1-4）；② `SimChronicle` 实现 `&self` 只读 `ChronicleView` 需持有 `StoryState` 或快照（可行）；③ `submit` 回执时序（P2-6）；④ 会话控制双份（P2-7）；⑤ `save_source()` 需实现 `SessionSaveSource`（与 `SaveSectionProvider` 关系见 P1-1）。 | 与 V0-03/V0-08 约定 `world_hash` 规范组合；`SimSession` 实现 `GameSession` + `SessionSaveSource`；按 `V04-V001…V007` 对齐。 |
| **V0-03** 存档往返 | **最高风险**：`SaveBuilder` 不能从 `SessionSaveSource` 直接编码（P1-1）；`SaveMetaView` 无 `rule_hash`（P1-1）；`TerrainPlane` 布局/warm/18C/`sections` 归属未定（P1-2）；`SectionWriter` 无 version/flags。 | 主进程先裁 P1-1/P1-2（补 `rule_hash`、定段职责、`wb_save` 增原始容器构建 API、定 `TerrainPlane` 布局/18C 保留）；否则 V0-03 可能返工。 |
| **V0-04** 内容接入 | `build_bundle` `Result` vs `diagnostics` 语义（P2-13）；`ContentBundle` 无 `rules`/`names`（P1-3/P2-8）；`PowerDefView` 缺 `params`/`base_radius` 命名（P2-8）；`ContentIssueView` 缺 `line/col`（P2-8）。 | 明确 `build_bundle` 错误二分；补 `names`/规则计数口径（或文档说明规则在 `wb_sim::content` 内校验）；补 `params` 视 V0-07 需要。 |
| **V0-06** 生物行为/观察器 | `EntityExtView` 的 `action/reason/name_key/anim` 解析表缺失（P1-3）；`needs[4]` 槽位/量化未定义（P1-3）；`Person` 无姓名/动作/原因/目标需新增字段并映射。 | 与 V0-04/V0-12/V0-17 先定编号表与 `needs` 映射；`SimView::entity_ext` 从 `Person`/fauna 填充；`name_key` 稳定规则写入 V0-06 报告。 |
| **V0-07** 神力管线 | `PowerHandler` 只读核可直接实现；`PowerPreview`/`Resolution`/`PowerEffects` 占位需扩充（P2-10）；`submit` 回执时序（P2-6）；`PowerDefView` 缺 `params`（P2-8）。 | 与主进程一次性定稿 `PowerPreview/Resolution/PowerEffects` 字段（受控变更）；`PowerService` 实现 `PowerHandler` + 经 `CommandKind::Power` 写世界；`Receipt`→`SessionEvent` 映射明确。 |
| **V0-08** `wb_headless` RealDriver | `state_hash` 改 `wb_api::StateHash`（296 B，非报告写的 32 B）；`world_hash()` 与 `wb_save::world_hash` 同源（P1-4）；`SaveCodec`+`restore_session` 依赖 V0-03。 | `RealDriver` 包 `Box<dyn GameSession>`；`step_one` 读 `TickReport`；`state_hash`/`world_hash` 按同一规范；DA-06 与 V0-03 共用 `world_hash`。 |
| **V0-09** `wb_app` 桥/TickClock | 复用 `wb_api::TickClock`（P2-5 放置例外）；`TickClock` 与 `GameSession` 控制双份（P2-7）；`CommandSink` 适配 `next_command_seq`+`submit`；`drain_session_events` → toast/音频；`save_source` → `SaveCodec`（P1-1）。 | 明确宿主调用顺序：`set_speed/set_paused/request_step` 同步两端或只由 TickClock 管；暂停逐步 `last_due` 语义（P2-5）；`CommandSink` 填 `Issuer::Local`/`commit_tick`。 |
| **V0-17** 编年史 | `entries(kind)` 映射 `ChronicleScope`、`importance` 回查 `EventLog`、`text_key u32→模板 key` 表、`recent` 顺序（P2-9）；`StoryCardView` 省 `text_source`。 | `SimChronicle` 实现 `ChronicleView` 并持字符串表；`tick_story` 同时发 `SessionEvent::Chronicle`；按 §1.3 映射。 |

---

## 8. 复核记录与证据

- 快照：`git -C E:/新worldbox项目调查/game-worktrees/v0-01-wbapi-contracts rev-parse HEAD` = `45353a29cf58f015ffee673f85166efded9b6a42`；基线 `f888a23`；`git status --short` 空（审校只读）。
- 门禁（`PATH=/e/rust/cargo/bin:$PATH CARGO_HOME=E:\rust\cargo RUSTUP_HOME=E:\rust\rustup CARGO_TARGET_DIR=E:\rust\target-review-v001`）：
  - `cargo fmt --all -- --check` → exit 0；
  - `cargo test -p wb_api --locked` → 26 + 4 + 2 passed，0 failed；
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0；
  - `RUSTDOCFLAGS="-D warnings" cargo doc -p wb_api --no-deps --locked` → exit 0；
  - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` → exit 101（既有其他 crate 断链，非本分支引入）；
  - `cargo test --workspace --locked` → 48 个结果块：1391 passed / 0 failed / 7 ignored；
  - `cargo tree -p wb_api -e normal --locked` → 仅 `wb_core`。
- 关键源码核对：`crates/wb_api/src/{session.rs:1-742, chronicle.rs:1-248, save.rs:1-233, content.rs:1-523, view.rs:159-300, power.rs:84-168, command.rs:41-62, lib.rs:1-110}`；`tests/contract_ports.rs:1-540`、`tests/size_report.rs:1-79`；`docs/V0_01_WBAPI_CONTRACTS_REPORT.md:1-242`。
- 对照真实 API：`wb_core/src/{time.rs:117-123, rng.rs:35}`；`wb_sim/src/story/{event.rs:1586-1620, chronicle.rs:110-150, sift.rs:332-400, mod.rs:213-247}`；`wb_sim/src/life/{roster.rs:218-277, needs.rs:269-284}`；`wb_data/src/{load.rs:292-322,1294-1310,1453, hash.rs:1-90, validate.rs:47-66}`；`wb_data/src/schema/{content.rs:160-253, creature.rs:822-861}`；`wb_save/src/{container.rs:57-85,128-285,506-781, terrain.rs:1-30,159-230,376-415,488-628,647-699, world_hash.rs:136-153,372-391}`；`wb_world/src/{chunk.rs:40-90, grid.rs:506,667, gen/mod.rs:302-327, gen/params.rs:189-198, hash/world.rs:145-175}`；`wb_narrative/src/{context.rs:92, lib.rs:61-63}`。
- 参考项目侧：`CONTRACTS-R0.md` v0.3.2（`:530-573, 599-601, 615, 955-1023`）；`V0_PLAYABLE_SLICE.md`（`:215-311, 460-465, 486-493`）；`ARCHITECTURE_LAYERING_GUIDELINES.md`（G1–G12）；`SHARED_CONTEXT.md` §15；`synthesis/qa/arch-layering-u38.md`（P0-1/P0-6）；`synthesis/qa/v0-01-wbapi-contracts.md`。

---

## 9. 报告一致性核对（审查要点 ⑦）

- 报告 §1 变更地图与实际 diff 一致（11 文件；`wb_api/Cargo.toml`/`Cargo.lock` 未改）。
- §2 类型/trait 概要逐项与源码一致；§5 取舍/不变量（零实现、对象安全 7 trait、只增不改、`TickClock` 放置、`SessionEvent` non_exhaustive、`EventView` 对齐、`ContentBundle` 投影、`SaveMetaView` 类型）与源码一致；§5.2「5 个…共 7 个」措辞有误。
- §6.1 工作区测试数字（1365 vs 实测 1391）与 ignored 清单（漏 `wb_core` 1）需更正；「工作区 doc」口径需按 P2-2 修正。
- §4 V0-08 的 `StateHash` 大小描述（32 B vs 实际 296 B）需更正；§4 V0-03 的 `SaveBuilder` 适配与 `TerrainPlane` 转置工作量需补充披露（P1-1/P1-2）。
- §7 open 8 项与审查发现基本吻合；其中 open #1（content_hash 口径）可据 R0 SAVE-04 + `wb_data/src/hash.rs` 直接关闭；open #3（EntityExtView 扩展字段）应升级为 P1-3（解析表）；open #6（`format_major/minor`）对应 P2-11；open #7（R0 v0.4 登记）待主进程执行。

---

## 10. 合并建议

1. **可合并**：P0=0；本分支为纯新增/纯契约，不破坏现有 1391 测试；合并后解除 V0-02/03/04/06/07/08/09 的契约阻塞。合并前无需改源码；建议合并时在 merge message/报告注明「`PowerHandler::apply` 移除为 `[CONTRACT-CHANGE]`，R0 v0.4 候选 V04-V001…V007 待登记」。
2. **合并后立即（V0-02/V0-03 合并前）**：主进程登记 R0 v0.4 `V04-V001…V007`（按 P2-14 补全描述、改 R0 TYPE-05 与 `ARCHITECTURE_LAYERING_GUIDELINES.md:71` 的 `apply` 措辞），并以小补丁/注记闭合 **P1-1**（`SaveMetaView.rule_hash` + 段职责 + `SaveBuilder`/原始容器 API 方案 + `SaveSectionProvider` 关系）、**P1-2**（`TerrainPlane` 布局/warm/18C/`sections` 归属）、**P1-4**（`world_hash` 单源）。
3. **随 V0-04/V0-06/V0-12/V0-17 处理**：**P1-3**（姓名/动作/原因解析表与 `needs` 映射）、P2-8/P2-9；**随 V0-07**：P2-10（`PowerPreview/Resolution/PowerEffects` 一次性定稿）；其余 P2 排期/文档修订。
4. 低成本修正：报告 §6.1/§5.2/§4 V0-08 文字（P2-1、P2-14）；`contract_ports.rs:539` 冗余语句（P2-15）；`EventView` 同名消歧（P2-3）与版本号口径（P2-4）由主进程裁决。

---

## 11. 修复复验（`v0-01-wbapi-fix`，2026-12-18）

> 修复分支：`feat/v0-01-wbapi-contracts`（worktree `E:/新worldbox项目调查/game-worktrees/v0-01-wbapi-contracts`）；修复提交 `b205c9e`（P1×4 + P2 快改）+ 合并 `main @ 53b5d43` 的 merge commit（见回执/git log）。修复报告见 `docs/V0_01_WBAPI_CONTRACTS_REPORT.md` §8。未 push/未 merge 到 main。
> 环境：`CARGO_TARGET_DIR=E:\rust\target-v001`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`PATH=/e/rust/cargo/bin:$PATH`。

### 11.1 P1 逐条复核

| ID | 状态 | 复核要点 |
|---|---|---|
| **P1-1** | **FIXED** | `SaveMetaView` 新增 `rule_hash: [u8; 32]`；`SAVE_CODEC_SECTION_IDS=[0..4]` / `SAVE_TERRAIN_SECTION=18` / `SAVE_SOURCE_SECTION_IDS=[5..=22]` 冻结段职责（codec 独占 0–4；source 写 5–22，18 可选优先、否则 `SessionSaveSource::terrain()`）；文档明确 `SaveBuilder` 自动段冲突不可直接用于 `SaveCodec::encode`；`SectionWriter::write_section_versioned` 默认方法补 version/flags；`SaveSectionProvider` 标注遗留；`SessionSaveSource::terrain()` 默认 `None`。测试：`save_port_rule_hash_sections_and_terrain_contract`。 |
| **P1-2** | **FIXED** | `TerrainPlane.hot` 冻结为行主序 16 B/格（逐字节布局 + `TERRAIN_CELL_BYTES`）；`warm` 定义为 18B 子区原始载荷；新增 `elem: Vec<u8>`（18C 原始子区）；`LoadedSession.sections` 明确为 TOC 全部段原文（含段 18 与未知段 id>22，G3），`terrain` 为解码便捷视图。测试同上 + `size_report` 更新（`TerrainPlane≤80`、`SaveMetaView≤128`）。 |
| **P1-3** | **FIXED** | `wb_api::view` 冻结 `ACTION_*`(12)/`REASON_*`(15)/`ANIM_*`(8) + `*_KEYS`/`*_LABELS_ZH`/查表函数（越界安全回退）；`needs[4]` 槽位 `NEEDS_SLOT_*` + `q12_to_need_u8`（人类 `[hunger,energy,social,safety]`、动物 `[hunger,energy,threat,0]`）；`WorldView::resolve_name(name_key)` 默认方法 + `NAME_KEY_NONE=0` 约定。经查 `wb_data` 无 names/action schema，V0 走内置表 + 会话程序化姓名表（`ContentBundle.names` 待 wb_data schema，不阻塞）。测试：`entity_ext_resolution_tables_and_name_lookup`。 |
| **P1-4** | **FIXED** | WBH2 公式与常量冻结于 `wb_api::session`（`WORLD_HASH_TAG/WORLD_HASH_DOMAIN_SIM/WORLD_HASH_BYTES`）；组合实现单源移入 `wb_world::hash::{WorldHashClockIds, compose_world_hash}`；`wb_save::world_hash` 委托之且字节流逐字节不变（`t0_golden_world_hash_and_container_bytes` 通过；新增字节流锁定测试）；`GameSession::world_hash` 文档给出完整规范流与 `state_hash().world_hash` 检查点等值约定。测试：`wb_save/world_hash.rs::v0_01_world_hash_delegates_to_wb_world_compose_and_locks_byte_stream`、`wb_world/hash/tests.rs::v0_01_compose_world_hash_is_deterministic_and_pure`、`contract_ports::mock_session_runs_the_v0_protocol`（state_hash/world_hash 一致 + 常量断言）。 |

### 11.2 P2 复核

- 已处理：P2-1/P2-2（报告计数与 doc 口径更正）、P2-5（暂停逐步 `last_due=1` + 单测；`TickClock` 例外记录）、P2-6/P2-7（`submit` 时序、节奏 owner、`SessionPhase` 迁移文档）、P2-8（`PowerParamView`/`params`、`line/col`、`rule_count`）、P2-9（编年史映射/排序文档 + Mock 排序对齐）、P2-11（`format_major/minor` 与 `peek` 约定）、P2-12（`SessionError::source()`、`SaveError` 实现 `Display+Error`）、P2-13（`ContentSource` 缓存/`build_bundle` 二分文档、`new_session_with_bundle` 默认方法）、P2-14（候选/报告文字补全）、P2-15（删除冗余语句 + 数值断言）。
- 记录/延后：P2-3（`EventView` 同名白名单待 R0）、P2-4（`[CONTRACT-CHANGE]` 已写入 `power.rs`，`WB_API_VERSION` 保持 1 待主进程批准 `V04-V006`）、P2-10（`PowerPreview/Resolution/PowerEffects` 字段随 V0-07 一次性定稿；本轮仅在文档标注）。

### 11.3 合并 main 与冲突处理

- `git merge main`（`53b5d43`，含 arch-sim/v0-slice-scenarios/i5-atlas/i3-wbnet/content-batch2/i6-wx/gen-spinup 等）：仅 `crates/wb_api/src/lib.rs` 冲突，已取并集（`save`/`session`/`sim` 模块与重导出全保留）。
- arch-sim `PowerHandler`：`wb_sim::session::SimSession` 改为只读 `preview`/`resolve`（实现 `wb_api::PowerHandler`）；原 `apply` 逻辑迁入新增 `wb_sim::session::PowerHost::apply_power`（`PowerHost` + `impl for SimSession`，注释注明后续由 i6-powers-handlers `PowerRuntime` 接管）；`wb_sim/tests/session_root.rs` 同步改调。
- `CommandKind`/`wb_net` 现有语义未改；`wb_headless/tests/full_stack.rs` 金值沿用 main 的 WBH2（全部通过）。

### 11.4 门禁实跑

| 检查 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p wb_api --locked` | 通过：29 单测 + 7 `contract_ports` + 2 `size_report`；0 失败 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（0 警告） |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p wb_api --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 通过：**1723 passed / 0 failed / 10 ignored**（ignored 均既有：wb_core 1、wb_headless/full_stack 2、wb_render 1、wb_save 1、wb_sim 4、wb_world 1） |
| `cargo tree -p wb_api -e normal --locked` | 仅 `wb_core` |

**复验结论**：P1×4 全部闭合；P2 已处理 12 项、3 项已记录/延后（P2-3/P2-4/P2-10 需主进程或 V0-07 裁决）；合并 main 后工作区 fmt/clippy/doc/test 全绿；**可合并**（合并前请下游 V0-03/V0-04/V0-06 按报告 §8.3 适配结构体新字段）。
