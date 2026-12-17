# 非阻塞项 Hardening Backlog 总表（HARDENING_BACKLOG）

> **任务**：`hardening-backlog-extraction`（对应 U39/D39 巡检制度化、U42/D42 敏捷 MVP 化：非阻塞 P1/P2/open/技术债/增强项统一入 hardening backlog，不阻塞 V0 可玩节拍，V0 后 1–2 轮集中还债）。
> **性质**：决策支持账本（只读汇总；不改任何源码/契约/需求正文）；与 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-xx 阻塞/非阻塞分诊）互补——台账管「阻塞可玩 P0/P1 转派与关闭」，本账本管「非阻塞存量债 + 增强项」的统一编号、去重、分波与验收。
> **输入范围**：首轮巡检 A/B/C/D/E/F/G 七线报告（`synthesis/qa/`）、`ARCH_HEALTH_PATROL_LEDGER.md`（H-01…H-36）、`MVP_SCOPE_TRIAGE.md` §3/§4/§5、`synthesis/qa/impl-review-*.md`（重点：已合入 main 分支的遗留 P1/P2）、`fix-r2-*-log.md`（SKIPPED/DEFERRED）、`content-review-abilities-effects.md` §11、`prototype-results*.md`（`[原型未迁移]`/open）、`CONTRACTS-R0.md` v0.3.2 + §8 v0.4 候选、`GAME_DEV_REQUIREMENTS.md` §7/§8.7、`workspace/state/queue.md`、`V0_PLAYABLE_SLICE.md`、`game` 仓 `main` 只读快照。
> **快照口径**：`game` main = `b574f0c`（2026-12-18 深夜，`merge(I3): wb_net …`；**历史快照——2026-12-18 更晚已至 `9a12f0e`，现行以 `git log -1 main` 为准**）；`docs` 仓 `synthesis/` 截至同日巡检/修复批次之后；行号/计数如无特别说明来自各线报告（各自快照 SHA 见报告头），合并高频推进后以复跑 `check_layering.mjs --json` 为准。
> **状态图例**：`OPEN`（未派）｜`IN-FLIGHT`（已有在飞任务/分支/修复合入待复验）｜`OVERLAP`（与在飞任务重叠，可能合并即关闭）｜`FROZEN`（D43 冻结，仅保留内核/不扩）｜`CLOSED/FAKE`（假债务，已被后续合并/修复关闭）。
> **维护规则**：新增条目只增不改编号；关闭须附 commit/证据；每轮 `check_layering.mjs --compare` 与复检巡检时更新状态列。

---

## 0. 结论速览

1. **归并去重结果**：自 7 线巡检（P0×29 / P1×75 / P2×71）、impl-review 残余 P1/P2（约 40 文件摘要）、fix 日志、内容审校 §11 遗留、原型结果、R0 v0.4 候选、GAME_DEV 需求总账与 queue 待办中，去除已由阻塞项承接（H-01…H-29）与已被修复关闭的假债务后，形成 **111 条 HB 条目（HB-001…HB-111）**，覆盖 11 个类别、4 个波次、3 级难度。
2. **类别分布**：架构 26、质量 16、稳定 13、测试门禁 15、文档 10、性能 10、内容 6、美术 3、音频 2、V1 功能 7、资产 3。
3. **波次分布**：**Iter-1…5 期间（不阻塞 V0、可与迭代并行）36 条**；**V0 后 hardening（1–2 轮集中）41 条**；**V1（首个可发布版本）30 条**；**V2（门控/延后）4 条**。建议 V0 前只做 36 条中与 V0 改动面不冲突的 8–10 条（见 §3.1），其余 26 条在 V0 关闭后第一波处理。
4. **难度分布**：S（≤0.5 人日）48 条、M（1–3 人日）47 条、L（≥3 人日/跨 crate 重构）16 条。**S+M 合计 95/111（85.6%）**，说明大部分是真能「低成本还债」的机械项或局部小改，真正的大重构（类型/DSL/拆分/性能）仅 16 条。
5. **与在飞任务重叠 30 条**：其中约 12 条是「修复分支已做、待合入/复验即可关闭」（fix-patrol-e-ci、fix-patrol-f-r1、fix-m14-hash-patrol-c、i6-perf-regress、i6-eco、i6-audio-kira、i6-realdriver、v0-01 等），另有 18 条是「合并后顺手清尾巴/复核」。
6. **假债务（已被后续修复关闭）**：识别约 38 项（D 线 P0×2+P1×7+2 项部分 P2 已随 `01bcad4` 关闭；E 线 P0-E1 及 4 项 P1/P2 修复在 `fix-patrol-e-ci` 分支 4527786 待合；F 线 H-17/H-19 已修；i6-timeline/wx/poli/story/pipeline/seedshare/content/wbmod/wbnet/wbedit/wbai/wbsim/wbsave/wbdata 的 P1 均已随「review fixes」合并关闭）。勿重复派工；合并/复验后在台账标 VERIFIED 即可。
7. **防复发门禁**：`check_layering.mjs` 已实现 19 类规则（LAY-DEP-01…06、LAY-MEMBER、LAY-SAFE、LAY-HOLLOW、LAY-UNDECL、LAY-PUB-01、LAY-TYPE-01、LAY-IO/CLK/PANIC/STUB/TODO/ALLOW/SIZE），`verify_all.mjs` 新增 `arch.layering`/`docs.contracts_refs`/`state.ideas_sync`/`docs.extra_index_counts`/`cargo.{fmt,clippy,test,doc}`（`--with-cargo`）；**仍缺 11 类**：allow 的 `reason` 校验、生产 println!/dbg!、合并门禁矩阵落报告、性能回归 harness 进 CI、金样钉值、bevy_view 编译 job、依赖债务（deny/machete）、需求总账审计、巡检台账审计、文档命令存在性、API 快照增长预算 / 硬编码文案扫描。
8. **最重要的 3 条结论**：① 最便宜的收益集中在「合并已修分支 → 关闭 ~30 条假债务/重叠项」与「~20 个 S 级机械清理（results 入库、bench 重名、allow reason、时间常量、文档同步、verify_all 策略）」，应在 V0 关闭后第一波 1 个迭代内完成；② 真正决定后期「大量更新修改」成本的是 16 条 L 级重构（类型单一化、`wb_sim::ai` 平行 DSL、内容表迁 `wb_data`、god file 拆分、性能预算超支），须在 V1 前分批完成，期间 V0 严守「新增零容忍」；③ 防复发门禁比一次性清理更重要——存量冻结 + `check_layering --since` + 合并红线才能防止高速合并把已清债务重新长回来。

---

## 1. 总表（HB-001…HB-111）

> 字段：**来源**（文件 + 原编号）；**类别**（架构/质量/稳定/测试门禁/文档/性能/内容/美术/音频/V1功能/资产）；**最小修法/验收**（可直接转成任务书验收命令）；**波次**（Iter-1…5 期间 / V0 后 hardening / V1 / V2）；**难度** S/M/L；**在飞重叠**（有则写任务名/分支，无写 `—`）。

### 1.1 架构（26 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-001 | `Layer`/`Cell` 类型单一化 + `wb_path` 切换（含 `Ord` 主序与 A* 金值重录） | A-P0-3/P0-5、B-P0-3、C-03 | 架构 | 三套 Layer（wb_api 3 变体 / wb_path 6 层 / wb_world 字段枚举）、两套 Cell 且 `Ord` 行列主序相反，跨 crate 转换与确定性风险 | `wb_api::Layer` 扩六层、删 `wb_path` 本地 `Cell/Layer`、`wb_world::terrain::Layer→FieldLayer`；验收：`check_layering.mjs` LAY-TYPE-01 不再报 Cell/Layer，`cargo test --workspace`，A* golden 重录说明 | V0 后 hardening | L | `arch-passgrid-cell-fix`（在飞，部分重叠） |
| HB-002 | `Phase`/`Q12`/`Command`/`FirstDivergence` 同名异义消重 | A-P0-3、B-P0-3、C-03 | 架构 | 双枚举靠 `to_core/from_core` 维持、Q12 双类型、场景命令与契约命令同名、三分 `FirstDivergence` | `wb_sim::phase` re-export `wb_core::Phase`；`wb_data::Q12` 改 serde 包装/feature；`scenario_file::Command→ScenarioCommand`；`FirstDivergence` 归 `wb_api`；验收 LAY-TYPE-01 清理清单、全量测试 | V0 后 hardening | M | `v0-01-wbapi-contracts`（部分重叠） |
| HB-003 | 时间常量与 `CHUNK`/`CHUNK_CELLS` 双定义单一来源 | B §1.4、C-03 | 架构 | 时间常量 6 处硬编码；块尺寸 wb_world 与 wb_render 各定义一份，改尺寸必漏 | 6 处时间常量改 `TimeConsts::*` 别名；`CHUNK*` 上收 `wb_api`/`wb_core` 并重导出；验收：`grep` 常量定义数 =1、`cargo test --workspace` | V0 后 hardening | S | — |
| HB-004 | `wb_sim::ai` 平行 DSL 改走 `wb_data::dsl` + `wb_api::Intent`（删 44 条硬编码 `RULES`） | A-P0-4、B-P1-1、C-02（C-13 TODO(merge) 24 条） | 架构 | 规则 DSL 双真源（`CondAtom/Effect/RuleDef/Intent` vs `wb_data::dsl`/`wb_api::Intent`），无法复用加载/校验/哈希；TODO(merge) 未清 | 删除 `ai/rules` 自有 DSL 与 RULES，改用 `wb_data::Index::match_event` + `wb_api::Intent`；验收：`wb_sim::ai` 无自有 `RuleDef/Trigger/Effect/CondAtom`、同规则同 seed 一致 | V0 后 hardening | L | —（H-04 OPEN） |
| HB-005 | `PassGrid` 归属裁决与 `WorldMap` 真实适配（`wb_api::path` 或 `wb_sim` newtype） | A-P0-5、B §1.6 | 架构 | 寻路/流场/队列无法跑真实世界（仅 `TestGrid` 实现），阶段 4 无法调用 `PathQueue` | 按 `arch-passgrid-cell-fix` 方案落 `wb_api::PassGrid for WorldMap`；验收：`WorldMap` 驱动 `PathQueue`，与 `TestGrid` 对拍，`cargo tree` 无禁止边 | V0 后 hardening | M | `arch-passgrid-cell-fix`（在飞） |
| HB-006 | 内容硬编码迁 `wb_data`（econ/life/wx/story 表 + `freq.ron` 解析归 `wb_data`） | A-P1-3、B-P1-1、A-P0-4 D2 | 架构 | 商品/配方/价格/税率、life 参数、wx 表、story 模式、freq 解析在 `wb_sim`；内容包与内核常量双真源（配方 14 vs 12） | 为各域定义 schema+RON、`wb_sim` 注入只读表；验收：新增一条商品/规则仅改 RON（0 行 Rust），`data_hash` 变更检测，行为金值不变 | V0 后 hardening | L | — |
| HB-007 | `wb_data::load` 去 `std::fs` → `ContentSource` trait + 宿主 `FsContentSource`（多根 content/+data/） | A-P1-2、B §2.2 | 架构 | L1 纯数据层直接读盘（7 处 fs）；无多根源/内存源，Mod overlay 难接 | 定义 `ContentSource`（trait）+ `DirSource/MemSource`；`wb_data::load_sources` 纯函数；验收：`check_layering` LAY-IO-01 对 wb_data 归零、`wb_headless validate-content` 与测试用 `MemoryContentSource` 通过 | V0 后 hardening | M | — |
| HB-008 | `SaveCodec`/`WorldSnapshot`/`ReplayStore` trait + `SaveSectionProvider` 接入 `SaveBuilder`/`SaveReader` | B-P1-2、A-P1-8 | 架构 | `wb_save` 直接吃 `WorldMap`/`TestEntity`/`EventRecord`，布局改动牵动存档与 hash；`SaveSectionProvider` 未被使用 | 抽 `SaveSectionProvider`/`SnapshotSource`/`ReplayStore` trait，`SaveBuilder` 经 trait 取模拟段；验收：`wb_save` 生产 API 无 `TestEntity`；`save_contract` 金样通过 | V0 后 hardening | L | — |
| HB-009 | `wb_render` 职责收窄：audio/atlas feature 化 + `Renderer`/`RenderFrame`/`RenderBackend` 契约 + `SceneFrame` 下沉 | A-P1-7、B-P1-7 | 架构 | 18k 行（audio 占 61%）一 crate；`SceneFrame` 在 `wb_app` 层；无 `RenderBackend` 抽象 | `RenderFrame` 下沉 `wb_render`，定义 `RenderBackend`（Bevy 实现留 wb_app）；audio/atlas 加 feature（默认开）；验收：`cargo tree -p wb_render` 仅 wb_api/wb_core（零第三方），`CueKind→AudioCueKind` | V1 | M | —（`i5-atlas` 在飞） |
| HB-010 | 事件/编年史模型统一 `ChronicleView`/`ChronicleItem`（story/poli/save/timeline 归并） | B-P1-11、A-P1-11 | 架构 | `HistoryEvent`/`ChronicleEntry`/`EventRecord`/`EventRef{id}` 多套并行，UI/叙事/时间轴各读各的 | `wb_api` 定义 `ChronicleView` + 单一 `ChronicleItem`；`wb_sim::story` 实现，save/timeline/narrative 只读；验收：跨 crate 同名类型清单减少、UI-SCR-09/17 数据源单一 | V0 后 hardening | M | — |
| HB-011 | 空壳依赖边登记 `docs/HOLLOW_EDGES.md` + 到期清理（约 15 条） | A-P1-1、C-06 | 架构 | `use wb_x as _;` 让 CI 依赖门禁与 `cargo tree` 看起来「已集成」而实际零调用（wb_sim 3、wb_headless 6、wb_save 1 等） | 建清单（crate→target→到期里程碑），`use as _` 加 `// PLACEHOLDER-EDGE(id)`；验收：`check_layering.mjs` LAY-HOLLOW-01 输出项均能在清单查到 | Iter-1…5 期间 | S | — |
| HB-012 | `wb_api` 通配重导出改显式清单 + content newtype 字段私有化 + `WB_API_VERSION` 语义化 | A-P1-10、C-04 | 架构 | `lib.rs` 6 条 `pub use *` 使公共命名空间边界不可见，新增同名项静默冲突 | 改显式 `pub use module::{A,B};`；`WB_API_VERSION` 拆 major/minor；验收：LAY-PUB-01 = 0、`cargo doc` 无断链 | V0 后 hardening | S | — |
| HB-013 | `pub` 面收窄审计（`pub fn` 2,300 vs `pub(crate) fn` 37；wb_sim 1,613 pub 项） | A-P1-14、C-04 | 架构 | 绝大多数内部 helper 公开，重构随时成 breaking change；IDE/文档噪声大 | 按 crate 分批把内部 helper/中间类型降 `pub(crate)`；验收：`pub(crate) fn` 基线 37→200+，`cargo clippy -D warnings` 全绿，API 快照记录 | V0 后 hardening | L | — |
| HB-014 | 错误类型统一（SaveError 结构化、StampError/LifeAuditError Display+Error、CondError enum、库 API 去 `Result<_,String>`） | A-P1-9、C-05、B-P1-6 | 架构 | 22 个错误类型仅 8 个 impl `Error`；`SaveError(&'static str)` 占位；4 个库公共 API 返回 String 错误 | 补 `Display + std::error::Error`；`SaveError` 结构化（code/detail）或 `From` 映射；`apply_patch`/`SemVer::parse` 等改枚举；验收：`grep impl.*Error for` 覆盖、`cargo test` | V0 后 hardening | M | — |
| HB-015 | `wb_api` 契约补全（CommandKind 动作类、PowerEffects/Resolution/PreviewState 字段、EntityView/SettlementSummary/EventRef、WorldView 分页） | A-P1-10、B-P1-5 | 架构 | `CommandKind` 仅 `Power(PowerOp)`；多处零字段占位；`EntityView` 仅 5 字段，UI/神力/联机需要字段缺失 | 按 R0「只增不改」补字段与命令变体（V0 仅补必需子集，其余随 V1）；验收：`wb_api/tests/size_report.rs` 更新、下游单测通过 | Iter-1…5 期间 | M | `v0-01-wbapi-contracts` / `i6-powers-handlers`（重叠） |
| HB-016 | 日志/诊断规范落地：零依赖 log trait + `--log-level` 或修订 `DEV_STANDARDS §7` | C-10 | 架构 | 全仓无 tracing/log/--log-level；库侧诊断靠值对象，规范与实现不一致 | 二选一：wb_core 加极简 `Level+Sink` trait + `wb_headless --log-level`；或修订规范声明零依赖阶段豁免；验收：文档与代码一致、库 crate 无 println | V0 后 hardening | S | — |
| HB-017 | crate README ×13 + 全 crate `#![warn(missing_docs)]` + `cargo doc -D warnings` 入 CI | A-P1-13/P2-9、C §4.1/P2-12 | 架构 | 13 个 crate 无 README；仅 3 crate 显式 warn；`cargo doc` 断链不在门禁 | 为关键 5 crate（api/app/render/save/sim）先写 README，再推全量；统一 crate 根属性；验收：`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` 通过 | Iter-1…5 期间 | S | — |
| HB-018 | ADR/决策记录 `game/docs/DECISIONS.md`（或 `adr/`）+ 头注 `docs/*.md` 引用存在性脚本 | C-18 | 架构 | 决策散落 I*_REPORT/TODO/notes 三方易漂移；`docs/I*` 引用无检查 | 建索引文件（链接 `.agents/notes` 与 `I*_REPORT` 裁决段）；CI 检查头注引用的 `docs/xxx.md` 存在；验收：脚本 exit 0 | V0 后 hardening | S | — |
| HB-019 | 别名清理（`WorldGrid`/`CommandEnvelope`/`worldgen` vs `r#gen`/`wb_save` 双重 `pub use`） | A-P2-4、C-03 | 架构 | 多重路径/别名堆积，规范路径不唯一 | 别名标 `#[deprecated]` + 迁移清单，规范路径唯一；验收：`cargo check` 无新增 deprecation 噪声、文档更新 | V0 后 hardening | S | — |
| HB-020 | `wb_app` 公共面 demo 外移（DemoWorld/generate_atlas/SceneFrame/build_scene → `examples/` 或 feature `demo_scene`） | A-P2-2、B-P2-8、C-14 | 架构 | `wb_app` 公共面几乎全是 demo 函数，正式入口被淹没 | 迁 `examples/demo_scene.rs` 或 `feature="demo_scene"`；`lib.rs` 只导出 `AppConfig/run/AppState`；验收：截图回归仍过、公共 API 清单缩减 | Iter-1…5 期间 | S | `i5-first-screen`（重叠） |
| HB-021 | 几何类型归属统一（`wb_path::Rect`/`wb_api::Aabb`/`wb_render::Vec2`/atlas `Rect`）+ `CoreError` 文档说明 | B-P2-11 | 架构 | 几何类型跨层 4 套，语义/精度可能不一致 | 文档标注按层归属并在边界转换（sim 用 Aabb/Cell，render 用 Vec2/f32）；验收：类型清单登记、跨层转换单测 | V0 后 hardening | S | — |
| HB-022 | 跨分支/同名类型 owner 复核（HazardKind/IgniteCause/Settlement/LifeEvent/ChronicleEntry/RelKind/CueKind→AudioCueKind/PatchOp→DefPatchOp） | A-P1-11 §1.6 | 架构 | 合并窗口的类型碰撞清单；多数已随合并处理但未逐项复验 | 对照 §1.6 表逐项确认 owner 唯一，残留项改名/归并；验收：`check_layering` LAY-TYPE-01 watchlist 收敛、各自单测 | Iter-1…5 期间 | S | `i6-wx/poli/story/content/wbmod` 已合复核 |
| HB-023 | `wb_mod` 残留 P3（ReloadPolicy 默认值、`ModsSection` 重导出、段 17 `CODEC_VERSION`、段 20 整段 64 MiB 上限、`encode_mods_section` 缺 `DataPack` 访问器） | impl-review-i2-wbmod P3 | 架构 | Mod 内核已合但接口小瑕疵/文档不一致 | 逐项小修 + 报告更新；验收：`cargo test -p wb_mod`、文档一致 | V0 后 hardening | S | —（Mod 冻结） |
| HB-024 | R0 v0.3.2 新勘误实现承接：18C 三子块 + 16B `ecology_state` + 段 10 游标 + `StageSeeds[16]=GEN_HISTORY` 槽 | H-21、F-P1-15、R0 v0.3.2 | 架构 | 契约新增项无实现承接（18C 占位、`StageSlot` 0–15、无 ecology_state 常量） | 派生任务 i6-worldgen/i4-wbsave：补槽位/子块/游标编码与测试；验收：`StageSlot::GEN_HISTORY` 存在且金值重录、18C 编解码往返测试 | V1 | L | 派生 i6-worldgen/i4-wbsave |
| HB-025 | 替换演练制度化（新增页面/换 UI 后端/换音频后端不改内核；每里程碑 1 次并留记录） | A §2.3、G-P1-09、B §3.4 | 架构 | NFR-07 要求可替换但 0 次演练记录 | 按 `ARCHITECTURE_LAYERING_GUIDELINES` 3 个样例各做 1 次，记录到 `synthesis/qa/`；验收：演练报告 + 改动面清单 | V1 | M | 需 V0 后 |
| HB-026 | `HookHost`/Mod 钩子 H01–H19 接入 dispatch 与 `Fact::ModFault` | A §2.3 | 架构 | 钩子仅有类型未接 dispatch | 随 Mod 解冻（V2）接 dispatch；验收：钩子样例测试 | V2 | M | FROZEN |

### 1.2 质量（16 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-027 | 存量生产 `unwrap/expect/panic` 红线清理（`serialize_ron→Result`、`try_smoke_scenarios` 迁出、13 处补 `// invariant:`/改 `?`） | C-01、H-11、D-20 | 质量 | 唯一 P0 红线：公共 API `expect` 可 panic、文档承诺不 panic 却 `.unwrap()`；13 处不变量缺标注 | `serialize_ron` 返回 `Result`；`Q12(2458)` 替代 `.unwrap()`；其余补 `// invariant:` 或改 `let else`；验收：`check_layering` LAY-PANIC-01 生产 unwrap/无标注 expect 清零 | Iter-1…5 期间 | M | `fix-m14-hash-patrol-c`（重叠，worktree 已改 wb_data/generator/index 等） |
| HB-028 | `#[allow(...)]` 治理（补 `reason =`、删冗余、模块级局部化、4 处疑似冗余核销） | C-02、D-14、E-P2-E3 | 质量 | 39 处 allow 中 31 处无 reason；≥1 处确定冗余、2 处模块级、3 处测试重复 | 全部 allow 加 `reason = "…"`（或 `// reason:`），crate 级改局部；验收：脚本校验 reason 覆盖率 100%，`cargo clippy -D warnings` | Iter-1…5 期间 | S | `fix-patrol-e-ci`（分支已做，待合） |
| HB-029 | `wb_data::validate` 拆分（3,978 行；`validate_creature` 1,076 行） | C-08、A-P2-1 | 质量 | 最大 god module，改校验/加内容类型都要碰千行函数 | 按职责拆 `validate/{creature,rule,effect,condition,recipe,biome,reaction}.rs`，`validate_creature` 拆子校验器（每段 ≤120 行）；验收：纯移动 + `pub use` 保路径、全量内容测试/金值不变 | V0 后 hardening | L | — |
| HB-030 | `wb_headless` `scenario_file`/`report` 拆分（1,624 + 1,525 行） | C-08、B-P1-9 | 质量 | 场景解析器 lexer/parser/Command/Assertion 混一文件；报告结构+JSON 序列化混一文件 | 拆 `scenario/{parse,schema,eval}.rs`、`report/{model,json}.rs`；验收：`cargo test -p wb_headless` 全过、行数下降 | V0 后 hardening | M | `v0-08`/`i6-realdriver`（重叠，合并后顺做） |
| HB-031 | `wb_sim` 巨型文件拆分（freq.rs 1,132、ai/rules.rs 2,515、story/event.rs 2,096、life/mod 1,508） | C-08、B-P1-9 | 质量 | `wb_sim` 47.6k 行 / 1,613 pub 项，单文件编译/评审/合并冲突成本高 | 按子模块拆（`freq/{table,parse,validate}`、`ai/rules/{cond,effect,table}`、`story/event/{log,model}`、`life/{state,step_*}`）；验收：逐批拆、行为不变、`cargo test -p wb_sim` | V0 后 hardening | L | — |
| HB-032 | `wb_save::container`/`wb_mod` overlay/patch 拆分 + `ApplyCtx`/`CheckCtx`/`FlowConfig`/`PathQueueConfig` 宽参结构体化 | C-08、B-P1-9 | 质量 | 27 个函数参数 ≥8（最大 15）；32 处 `too_many_arguments` allow | 拆分 + 相关参数收拢为借用结构体；验收：allow 数下降 ≥20、函数 ≤60 行新增 ratchet | V0 后 hardening | M | — |
| HB-033 | `mix64` 同名异义改名（`wb_data::index::mix64`→`mix64_gamma`）+ generator RNG 标 `proto_mix64` | C-03 | 质量 | 两 crate 同名函数差一个加性常数，误用即金值漂移 | 改名并注释；验收：全仓 `mix64` 仅 `wb_core` 一处语义、金值不变 | V0 后 hardening | S | — |
| HB-034 | `wb_sim::ai` 本地 Q12 助手/常量去重（`Q12_ONE`/`q12_mul`/`Q12`/`Q12_MAX`）→ `wb_core::Q12` | C-03 | 质量 | 同 crate 内 Q12 四套口径、`Q12_MAX` 重复定义，舍入/饱和语义漂移风险 | 删本地助手，引用 `wb_core::Q12`；验收：`grep` 定义数=1，AI 测试金值重录说明 | V0 后 hardening | M | — |
| HB-035 | 测试夹具/烟测辅助去生产库（`TestSim`、`wb_data::generator`、`try_smoke_scenarios`、`SmokeScenario`）→ feature `fixtures`/`wb_testkit` | C-09、A-P1-8、D-18 | 质量 | 测试工件进生产 API/二进制；硬编码 `wolf_grey`/`bison` 等 id 使内容改名即破 | 迁 `wb_testkit`（dev-dependency）或 `#[cfg(any(test, feature="testkit"))]`；验收：生产库无 `TestSim`/`SmokeScenario` 导出、`cargo test --workspace` | V0 后 hardening | M | — |
| HB-036 | `#[must_use]` / `#[non_exhaustive]` 覆盖审计与补齐 | C-16 | 质量 | 纯查询 API 多数未标 `must_use`；公共错误/状态枚举多数未 `non_exhaustive` | 对 Result-like/查询函数补 `must_use`，对可扩展枚举补 `non_exhaustive` 并登记；验收：`clippy::must_use_candidate` 清单清零或 allow 有理由 | V0 后 hardening | S | — |
| HB-037 | 魔数与单位常量命名（`COORD_STRIDE`、Q12 默认需求、热路径 4096/32/65536） | C-17 | 质量 | 散落裸数字与 Q12/块尺寸强耦合，改单位时 grep 不全 | 优先 C-03 涉及常量；提取具名常量并注来源；验收：热路径文件无裸 `4096`/`65536` | V0 后 hardening | S | — |
| HB-038 | TODO 预算与归类清理（TODO(v0.3) 41、TODO(merge) 24、其他 5） | C-13、E-P2-E4 | 质量 | TODO 与 tasks.csv/报告 open 项三处台账并存，无到期/责任 | `TODO(v0.3)` 改当前 R0 版本或指向 tasks 条目；`TODO(merge)` 随 HB-004 清理；CI 预算只减不增；验收：TODO 计数 ≤ 基线 | V0 后 hardening | S | — |
| HB-039 | 基准产物入库清理：55 个 `crates/*/results/*.txt`（167 KB）移出 git + bench 默认输出 `target/bench-results/` | C-20、E §3.1 | 质量 | 每次跑 bench 脏工作区/合并冲突/噪声 diff | `.gitignore` 增 `crates/*/results/`（或迁 `docs/evidence/bench/` 只留摘要），bench 输出路径改环境变量/`CARGO_TARGET_DIR`；验收：`git ls-files 'crates/*/results/*'` = 0、`cargo test --workspace --locked` | Iter-1…5 期间 | S | — |
| HB-040 | 根 LICENSE 落盘 + `Cargo.toml` license 元数据/`publish=false` 明确 | C-21、E2-26 | 质量 | `license = "MIT OR Apache-2.0"` 占位但仓库无 LICENSE 文件，依赖审计/合规不闭合 | 主进程确认许可 → 落盘 `LICENSE-MIT`+`LICENSE-APACHE`（或单 LICENSE）并更新 README；验收：文件存在、`cargo deny` 许可白名单可跑 | Iter-1…5 期间 | S | —（待主进程裁许可） |
| HB-041 | 函数/参数阈值 ratchet（单函数 ≤60 行、参数 ≤7；新增阻断 + 存量基线清单） | C-08、C-04 | 质量 | 162 个函数 >60 行（21 个 >200 行）；超阈无门禁会继续长 | 生成 `quality_baseline.json`，PR 级只阻断新增/变大；验收：CI/verify 输出基线与差值 | V0 后 hardening | S | — |
| HB-042 | `wb_world::edit` rehydro `flow_level` 语义统一（步数 vs 汇流量等级）并补 gen→edit→rehydro 集成测试 | impl-review-i1-wbedit P1-2 | 质量 | 编辑 rehydro 写「到出口步数」且给旱地也写 flow_dir，`river_class` 会把坡地误判为 Creek…Mega | 统一 Flux/Extract 语义或仅水格写 flow_dir；验收：gen→edit→rehydro 集成测试、`river_class` 对照 | V0 后 hardening | M | —（P1-1 已修，见假债务） |

### 1.3 稳定（13 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-043 | 18A 解码分配先于载荷下界检查（D-10：14 B 载荷声明 4096² 先分配 ~258 MiB） | D-10 | 稳定 | 有界内存放大 ~18 万倍（需过容器哈希） | `WorldMap::new` 前检查 `rd.remaining() ≥ chunk_count × TERRAIN_PLANES × 3`，否则 `Truncated`；验收：单测小载荷声明大尺寸无大分配 | Iter-1…5 期间 | S | — |
| HB-044 | 全容器 fuzz 式变异/截断回归（D-11：容器头/TOC/meta/实体/事件/18B/18D/回放/迁移） | D-11 | 稳定 | 解码器 panic 回归面覆盖不全（仅 18A 有 fuzz 式） | 新增 `t0_container_fuzz_style_mutations_never_panic`：合法存档 ~500 次确定性字节变异 + 逐长度截断调 `SaveReader::open/load/ReplayFile::decode/migrate`，断言全 `Result` 不 panic；验收：`cargo test -p wb_save --locked` | Iter-1…5 期间 | M | — |
| HB-045 | D-15 余项：`Cell::at` 静默 `as u16` 截断、`bilinear_i16(l=0)` 下溢/越界 | D-15 | 稳定 | 公共 API 边界健壮性（debug 与 release 行为不一致） | `Cell::at` 用 `u16::try_from` 或文档化；`bilinear_i16` 加断言或返回 `Option`；验收：边界单测 | Iter-1…5 期间 | S | — |
| HB-046 | D-17 `let _ =` 静默丢错（`elem/step`、`wb_app` main 的 `create_dir_all/remove_file`） | D-17 | 稳定 | 失败无提示（截图目录创建失败等） | 不变量调用加 `debug_assert!(res.is_ok())`；wb_app 失败 eprintln + 非零退出；验收：clippy/测试通过 | V0 后 hardening | S | — |
| HB-047 | 生产 `unix_millis_now` 死代码删除 + `wb_narrative::value::Parser::expect` 改名 `expect_byte` | D-18、C-01 | 稳定 | 死代码/扫描误报（4 处 `self.expect(` 假阳性） | 删/标注死代码；改名消除误报；验收：`grep` 扫描口径干净 | Iter-1…5 期间 | S | — |
| HB-048 | 长跑/压力/边界测试补齐（ai `n_slots`/`from_positions` 极值、edit `STAMP_MAX_*`、audio director voice 槽上限、wb_render 状态机循环） | D §9.4 | 稳定 | 新合并大模块（ai 29.8k、audio 11k）行为级边界未压测 | 各补「极端参数构造 + 上限」用例与 release 对照；验收：新增测试全过 | V1 | M | — |
| HB-049 | `wb_world::gen::hash` 切 `wb_core::blake3` + `GEN_VERSION` bump + 金值重录（M-14 余项） | A-P1-5、H-20、T-next-02 | 稳定 | `gen` 仍用非 BLAKE3 草案 `Hasher256`，与 M-14 单源冲突，金值/报告需一次性重录 | 切 `wb_core::blake3`，`GEN_VERSION` +1，重录 `gen_golden`/报告/bench；验收：全仓 blake3 实现=1、`cargo test -p wb_world` | Iter-1…5 期间 | M | `fix-m14-hash-patrol-c`（重叠） |
| HB-050 | `wb_data` 去外部 `blake3 =1.8.9` 依赖，改 `wb_core::blake3`（M-14 余项） | A-P0-2、C-07、H-20 | 稳定 | 第二份 BLAKE3（官方 crate）与「只有一份 BLAKE3」文档自相矛盾；拖 `cc` 等 4 个传递构建依赖与 CI 白名单 | `wb_data::hash::blake3_32` 改 `wb_core::hash::hash_bytes`；删依赖、更新 CI 白名单/`TOOLCHAIN_COMPLIANCE_REPORT`；验收：`cargo tree` 无 `blake3` crate、`cargo test -p wb_data -p wb_mod` | Iter-1…5 期间 | S | `fix-m14-hash-patrol-c`（重叠，worktree 已改） |
| HB-051 | `wb_narrative` 改 `wb_core::blake3` + `value` 内部化 | A-P1-6、C-07 | 稳定 | 为哈希依赖 `wb_save`；`wb_save::blake3` 已为薄重导出，风险已降级但仍建议切 | 改 `wb_core::blake3::hash`；`value` 标内部；验收：`wb_narrative` 不引用 `wb_save::blake3` | Iter-1…5 期间 | S | `fix-m14-hash-patrol-c`（重叠） |
| HB-052 | `wb_headless` 占位哈希 FNV-1a 128 / `SimDriver::state_hash()->u64` → 真实 `StateHash`（realdriver 合入后清尾巴） | A-P1-4、E-P0-E2 | 稳定 | 无头场景/基准数字仍是玩具语义，不具内核证据力 | 随 `i6-realdriver` 合并把默认 driver 切真实、`ToyDriver` gate 成 feature；验收：`wb_headless scenario` 输出 32 B `StateHash` + parts | V0 后 hardening | M | `i6-realdriver`（重叠） |
| HB-053 | `wb_render::lighting::SeasonTint` 四季色偏与 10 §5.6 表对齐 | impl-review-i5-wbrender P1-1 | 稳定 | 四季色偏与蓝图表不一致且未登记，影响季节观感验收 | 按 10 §5.6 表（`#7fd88a/0.12` 等）校正并补测试；验收：色值单测 + 截图对比 | Iter-1…5 期间 | S | `i5-first-screen`（重叠，若触碰 lighting） |
| HB-054 | `wb_sim::life` P1-1/P1-2 复核（非户主继承/季评估上限 64 无游标顺延） | impl-review-i6-life P1 | 稳定 | 非户主死亡改写 `h.head`；2000 人时 96.8% 永不进 LIFE_EVENT 评估 | 复核 merge review fixes 是否闭合；未闭合则改「仅户主继承」+ 评估游标；验收：回归测试 | Iter-1…5 期间 | M | 已合 `e557e4f`（复核，若是则 FAKE） |
| HB-055 | `wb_mod` / `wb_net` release `overflow-checks` 补齐 | D-07 余项、C-06 | 稳定 | 两个新核心 crate 未列入 `[profile.release.package.*]`，溢出行为与内核不一致 | 根 `Cargo.toml` 增两项；验收：配置核查 + `TOOLCHAIN_COMPLIANCE_REPORT` | V0 后 hardening | S | — |

### 1.4 测试门禁（15 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-056 | 性能回归 harness（`perf_regression.rs` + `thresholds.json` 32 项）合并并接入 CI/nightly | E-P1-E2 | 测试门禁 | 无回归阈值执行点，GATE-09/10/11 永远待激活；P1-1/P1-2 功能缺陷待修 | 修 i6-perf-regress P1×4 → rebase 重跑 32 项 → 合 main → 加 `perf-regression` job（先容错观察再阻断）；验收：CI 有报告、无 regression | Iter-1…5 期间 | M | `i6-perf-regress`（重叠，在飞） |
| HB-057 | 合并 runbook §5 加 deps/unsafe/CI 绿/bench 回归 + merge 报告门禁矩阵模板 | E-P1-E3、E-P0-E1 尾 | 测试门禁 | 制度上允许只跑 fmt/clippy/test；13 份合并报告无一记录 CI 状态 | 更新 `game_merge_runbook.md` §2/§5/§9 与报告模板；`check_game_deps_gate`/`unsafe_scan` 列必跑；验收：抽查 2 份新 merge 报告含门禁矩阵 | Iter-1…5 期间 | S | `fix-patrol-e-ci`（重叠） |
| HB-058 | 确定性/金值覆盖：1T vs 8T 真实内核、CI windows+ubuntu L2 矩阵、worldgen 金值钉值、真实 sim 续跑（DA-06） | E-P1-E4 | 测试门禁 | GATE-03/05/06/15 无法激活；生成算法漂移靠人眼看 results | `gen_golden.rs` 钉 3+ 个 `content_hash`；`save_resume_real_sim`；CI matrix；验收：GATE-05/06 测试绿 | Iter-1…5 期间 | M | `v0-16-verify-scaffold`（重叠，部分随 V0） |
| HB-059 | `verify_all` 策略：必需项 SKIP→FAIL、`--fast` 记 `PASS_WITH_SKIP`、WARN 预算、spec 更新（impl_tasks 9 列 / r2 registry / ideas 探索态） | E-P0-E3 尾、F-P1-16 | 测试门禁 | WARN/SKIP 不阻断、依赖缺失 9 项静默 SKIP 仍 PASS；spec 过期会误判正确状态为 FAIL | 更新 `verify_all.mjs` 策略与 `STATE_CSV_SPECS`、`dir.r2_deliverables`、`dir.ideas_verdicts`；验收：`node workspace/scripts/verify_all.mjs --no-write --json` gate PASS 且必需 SKIP=0 | Iter-1…5 期间 | S | `gate-tooling-arch`（已落部分，重叠） |
| HB-060 | 测试组织：`tests/common`/`wb_testkit` 统一夹具、`data_dir()` 去 6 处重复 | E-P2-E7、C-15 | 测试门禁 | `wb_data/tests` 4 文件各复制 `load_main/data_dir`；bench 公共 `median` 重复 | 抽 `tests/common/mod.rs` 或 `wb_testkit`；验收：重复 helper 计数、测试全过 | V0 后 hardening | S | — |
| HB-061 | 测试命名/层前缀规范 + `docs/TESTING.md` 同步 | E-P2-E1、E-P1-E1 | 测试门禁 | 54% 测试无层前缀，无法映射金字塔/用例 ID；TESTING 文档多处过期 | 新测试强制 `t0_…`+用例 ID；存量用映射表；TESTING 标 `[现行]/[规划]`；验收：coverage-map 脚本可生成 | V0 后 hardening | S | — |
| HB-062 | 慢测试 `t22` 拆分（2048² 起重放 ignored）+ 测试耗时预算/慢测清单 | E-P2-E2 | 测试门禁 | 单测 8.7–11.7 s 拖慢 `cargo test -p wb_world` | 拆 512²/1024² 快集 + `t22b` ignored 入 nightly；验收：慢测 ≤1 且已登记 | Iter-1…5 期间 | S | `fix-patrol-e-ci`（已做，待合） |
| HB-063 | examples 目标重名 `bench.exe`（wb_sim/wb_narrative）重命名 | E-P2-E5 | 测试门禁 | `output filename collision` 告警，cargo 未来可能 hard error | 重命名 `bench_sim.rs`/`bench_narrative.rs` 并同步报告命令；验收：`cargo clippy --workspace --all-targets --locked -- -D warnings` 无 collision | Iter-1…5 期间 | S | — |
| HB-064 | CI 治理：nightly `--ignored`、deny.toml/cargo-deny、nextest 转正、bevy_view 编译 job、cargo-llvm-cov 覆盖率 | E-P2-E8、D-19、C-11 | 测试门禁 | bevy 路径 249 行不进任何门禁；无漏洞/许可/未用依赖治理；nextest 永久非阻断 | 加 nightly job、`deny.toml`、`cargo check -p wb_app --features bevy_view`、nightly nextest 阻断；验收：CI 绿且 job 存在 | V0 后 hardening | M | — |
| HB-065 | `verify_all.mjs` 覆盖 game 仓 cargo×4（fmt/clippy/test/doc）启用 `--with-cargo` + `ci_status` + `perf_regress_ready` 检查 | E-P0-E3、E §7.2 | 测试门禁 | `verify_all` 对 game 仓 0 检查（现已加 arch.layering 与 cargo×4 但默认 SKIP） | 补齐 ci_status/perf/golden 检查项；合并门禁/夜间实跑 `--with-cargo` 并留痕；验收：输出 36+ 项、gate PASS | Iter-1…5 期间 | M | `gate-tooling-arch`/`fix-patrol-e-ci`（重叠） |
| HB-066 | 需求审计脚本 `audit_requirements.mjs` + 巡检台账脚本 `audit_patrol_ledger.mjs` | G §7.2、G-P2-02 | 测试门禁 | 总账编号/状态/§7.1 计数与逐行一致性无门禁；台账缺位时硬规则无法执行 | 按 G §7.2 伪代码落两脚本并入 `verify_all`；验收：`node workspace/scripts/audit_requirements.mjs` 输出 P0/P1/P2 计数 | Iter-1…5 期间 | M | — |
| HB-067 | `wb_headless` CLI 补齐 `replay`/`validate-content`/`gen`/`map-preview` 与 TESTING §5.3 对齐 | E-P0-E2 尾、G-P1-10 | 测试门禁 | 文档列出的门禁命令在 CLI 不存在 | 随 V0 任务落地后补齐子命令；验收：`wb_headless --help` 与 TESTING §5.3 一致 | V0 后 hardening | M | `m1-gen-spinup-preview`/`v0-08`（重叠） |
| HB-068 | 覆盖率/变异测试目标（cargo-llvm-cov 基线、核心模块 0% 探测） | G-P2-01 | 测试门禁 | 无覆盖率基线，整块未测模块不可见 | 安装 cargo-llvm-cov（E 盘），先出「0% 模块清单」不设百分比门槛；验收：nightly 报告 | V1 | M | — |
| HB-069 | `workspace.dependencies` 集中声明（serde/ron）与配置一致性 + cargo-machete | C-06 | 测试门禁 | 根注释称第三方集中声明但 wb_data 直接写版本；无未用依赖检查 | 迁 `{ workspace = true }` 或改注释；验收：`cargo metadata` 一致、CI 白名单不变 | V0 后 hardening | S | — |
| HB-070 | 确定性门禁 `GATE-03/05/06/08/09/10/11/12` 激活路线补齐（bench 整机基线、LOD 等） | E §2.4、F-P1-18 | 测试门禁 | 15 个 GATE 当前持续执行的仅 GATE-01/02 | 逐 GATE 列激活条件与测试入口，随 V0/V1 关闭；验收：R0 §4.6 状态表更新、每 GATE 有 CI 入口 | V1 | L | — |

### 1.5 文档（10 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-071 | R0 v0.4 发布归并（`V04-01…10`、`CE-01…08`、`R1…R9`、`ARENA 11…16`、`ONB-01` 候选：重编号/发布/变更记录） | R0 §8、F-P1-15 | 文档 | 候选增量未发布前各章只能注「未冻结」，引用易漂移；ARENA 属 V2 门控 | 主进程批准后升 v0.4，逐项分配行号、同步 SUMMARY/§6 变更记录；验收：`verify_all docs.contracts_refs` 通过、版本引用全同步 | V0 后 hardening | M | — |
| HB-072 | 契约/权威文档同步批：R0 头「19→20 专题」、SHARED_CONTEXT 日期/M-12/M-13/§4/§5、GAME_DEV 权威版本 v0.3.2/§8、PERF_BUDGET 三层分工头与 GATE-09/10/11 措辞 | F-P1-01/02/03/04/18 | 文档 | 开工必读单点过期，子进程可能按旧开放问题/旧字段措辞实现 | 逐项改（约 15 处小修）；验收：`verify_all` docs 组、抽查版本头一致 | Iter-1…5 期间 | S | — |
| HB-073 | `IDEAS_REGISTRY` 补 I-04…I-09 + 28 章/27 章 T 台账回填复核 | F-P1-07/08 | 文档 | 裁决→回填断链（I-07/08/09 已部分回填，registry 仍 3 行） | 重写 registry 9 行 + 复核 11/10/26 章与专题/分册引用；验收：`state.ideas_sync` mismatch=0 | Iter-1…5 期间 | S | — |
| HB-074 | `directives.csv` 21 行补 `implementation` 列 + 状态 CSV 结构校验 | F-P1-17 | 文档 | 表头 6 列、D20–D40 只有 5 列，解析器取 status 错位 | 补列（可引 CLAUDE.md §九）；验收：`verify_all state.csv.*` 无 WARN | Iter-1…5 期间 | S | — |
| HB-075 | 过期「当前状态」报告加历史快照头/重生成（VERIFY_ALL_STATUS、game_merge_status、themes/volumes signoff、R2_ISSUES_REGISTRY、state-steward-log） | F-P1-06/09/10 | 文档 | 旧快照误导致子进程判「门禁 FAIL / 未合分支 17 个」 | 重跑/加「历史快照（时间）」头并指向最新；验收：头 10 行含生成时间或历史标注 | Iter-1…5 期间 | S | — |
| HB-076 | R2 台账同步/收口：DEFERRED 6（A2-13/14 NarrativeLog SAVE-21、A2-26 Receipt 同名、A2-30 编辑项、R2I-0220/0221/0234/0235/0238/0242）+ 39 OPEN 分诊 | F-P1-06、R2 registry `DEFERRED`/`OPEN` | 文档 | R2 收口门槛（P0=0、P1 全 FIXED/WONTFIX/DEFERRED）未达成 | 逐条分诊（关闭/转 R0 v0.4/转 HB）；验收：未关闭 P0/P1 清零或有裁决 | V0 后 hardening | M | — |
| HB-077 | 断链 10 条 + EXTRA_INDEX 字数 7 条 + 4 处不可解析 R0 token + R1_CHAPTER_BRIEFS 旧路径 + R0-OPEN-09 关闭 | F-P2-01…07 | 文档 | 链接失效/字数声明偏差/旧嵌套路径误导 | 逐项修 + 历史文档头注；验收：断链 0、`docs.extra_index_counts` mismatches=0 | V0 后 hardening | S | — |
| HB-078 | `GAME_DEV_REQUIREMENTS` 治理：NFR-01…47 补状态/证据列、增 WON'T 附录（3D/手柄/创意工坊/云存档等）、状态词统一 `[延后]`、§7.1 由脚本生成、§7.2/§7.3 基线重排 | G-P1-02/03/04、P2-04、F-P0-02 尾 | 文档 | NFR 47 条无状态列不可逐条判定；缺 WON'T 附录易误判缺口；§7.1 手写计数与逐行不一致 | 加列 + 附录 + 脚本生成计数；验收：`audit_requirements.mjs` 通过、`[延后]` 使用规范 | Iter-1…5 期间 | M | `game-dev-requirements`（重叠） |
| HB-079 | game 仓入口文档刷新：README/ARCHITECTURE/DEV_STANDARDS/TESTING 与 main 对齐 + Cargo description（wb_narrative 占位、wb_headless 子命令、wb_render 含 audio/UI） | F-P1-19、C-12、P1-E1 | 文档 | README 仍写「I0 脚手架/零第三方依赖」，误导审校/新子进程 | 按 Cargo.toml/git log 更新状态段与 crate 表；验收：`cargo test`、`docs.contracts_refs` 无新增 | Iter-1…5 期间 | S | — |
| HB-080 | `queue.md` 旧队列段（Wave-1/队列 A/B/第三/第四段）折叠历史 + 常设巡检项勾选/轮次登记 | F-P2-08 | 文档 | 旧 12-17 队列在文件头，误导新子进程读「当前队列」 | 旧段移 `workspace/state/queue-archive.md` 或折叠；验收：仅现行 D42 段在头部 | Iter-1…5 期间 | S | — |

### 1.6 性能（10 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-081 | ecol 单 tick 尖峰 5.3 ms@512²（`slow_refresh` 全图）+ 1024² 232–240 µs 超 STG-7 预算（overflow-checks 后 +40–65%） | impl-review-i6-eco P1-2/P1-3、V04-R3 | 性能 | tick≡0 mod 400 全图刷新 5.3 ms@512²（1024² 约 15–20 ms）；合并 profile 下 1024² 超预算 | `slow_refresh` 按月切片（40 tick 分 8 片）或后台 Job；合并前按 main profile 重跑 bench_ecol 并更新报告；验收：单 tick 尖峰消失、超预算入 V04-R3 | V1 | M | `feat/i6-eco`（重叠，在飞） |
| HB-082 | 流场默认 4 片/tick≈2.8 ms 超预算 → 1 片/tick（V04-R7⑦）；FlowBuilder 长距/流向优化 | impl-review-i3-wbpath P1-5、V04-R5/R7 | 性能 | FlowCache::advance 默认 4 片/tick≈2.8 ms；原型流场 9.3–10.3 ms；长距 100% Unknown | 默认改 1 片/tick；`ASTAR_SHORT_BUDGET` 512；验收：bench 在预算内、长距分流测试 | V1 | M | — |
| HB-083 | worldgen 1T 526.6 ms（预算 60/300/1200 的 1.76–2.42×）→ 预算上调 550/250 + 并行优化（flood 桶队列/并行 erosion/写回并行） | V04-R2、prototype worldgen EV-P61–P64 | 性能 | 三档均未达 BUD-GEN；合并 profile 更慢 | 按 V04-R2 上调预算并排优化任务；验收：`gen_golden` + bench 记录、gap 登记 | V1 | L | — |
| HB-084 | 元素 CA 2b dense 64k 4.96 ms 超预算 9–10× → 活跃上限 8k–12k/tick + `elem_backlog` 轮转 | V04-R1、EV-P41–P42 | 性能 | 2b 环境子步超预算 ~9×（预算 0.5–0.6 ms） | 按 V04-R1 限活跃 + 确定性轮转 backlog；验收：bench ≤预算、轮转可回放单测 | V1 | L | — |
| HB-085 | AI 规则 4096 条 183.5 ns/query 超 1.22×、JobClaim 156.9 µs → 4u 配额与 JobClaim 门控 | V04-R4、EV-P50–P55 | 性能 | 4u 预算（0.30 ms）在规则 4096 条/JobClaim 场景超支 | 按 V04-R4 子项配额与 JobClaim 门控；验收：bench 在配额内、规则表规模守卫 | V1 | M | — |
| HB-086 | 存档体积 8 MiB@1024² 需 RLE+zstd/lz4（RLE-only 13.13 MiB=1.64×） | V04-R9、EV-P48、G-P1-06 | 性能 | RLE-only 超 8 MiB 上限 64% | 按 V04-R9 评估 zstd/lz4 并排期实测；验收：1024²/20k 存档 ≤8 MiB 或有裁决 | V1 | M | — |
| HB-087 | `wb_headless bench` 整机基线 EV-P88+ 与空闲机复测（GAP-P01/P18） | PERF_BUDGET §5、F-P1-18 | 性能 | 基线来自 32 并发共享机，非验收阈值；EV-P88+ 预留未产 | 空闲机复跑全部 results 登记 EV-P88+；验收：ledger 登记、PERF_BUDGET 状态更新 | V1 | M | — |
| HB-088 | 音频限频 10 ms tick ≤4 声部 vs 12→24/s 令牌桶 + UI/prio-5 豁免 + 倍率输入 | impl-review-i6-audio P1-1 | 性能 | 同 tick 第 5 条起 prio-5 雷击与 5 条 ui_* 全 `Dropped(Budget)`；与 §1.5/§5.1 规格不符 | 改令牌桶 + 豁免 + 倍率输入，修 bench 稳态；验收：audio 测试 + 截图/日志 | V1 | S | `i6-audio-kira`（重叠） |
| HB-089 | 渲染 P2 批：`build_chunk_mesh` 忽略 art、WGSL 未校验、SortKey Ord 与打包序不一致、`visible_chunks` 空网格下溢、`build_scene` 每帧重生成图集 | impl-review-i5-wbrender P2 | 性能 | 渲染契约小缺陷/每帧重生成图集浪费 | 逐项修（SortKey 对齐、空网格防下溢、图集缓存）；验收：wb_render 测试 + 截图基线 | V1 | S | `i5-first-screen`（重叠） |
| HB-090 | `wb_sim::ai` 基准在 overflow-checks profile 重跑并更新预算结论（think=1 314 µs=104.7% 4u） | impl-review-i3-wbai P1-1 | 性能 | 合并 profile 下「预算内」结论失效（集成 think=1 超 4u） | main profile 重跑 bench 并更新报告/预算结论；验收：bench 数字入库、超支登记 V04-R4 | V0 后 hardening | S | — |

### 1.7 内容（6 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-091 | 能力/效果四类 Def + `SpreadDef` 类型进 `wb_data`（§2.7 拟议 schema） | content-review §11.5 ① | 内容 | `StatusEffectDef/AbilityDef/SpellDef/DiseaseDef/SpreadDef` 仅文档镜像类型，Rust 侧不识 | 随 R0 v0.4 走 schema 评审进 `wb_data`；验收：样例 RON 用真实类型解析 61/61、`wb_data validate` 0 error | V1 | M | — |
| HB-092 | §8.7 registry 增量登记（status_effects 53、tags 34、intents 4、states 3、events 17；items/species/jobs/buildings 待新增） | content-review §11.5 ② | 内容 | content-batch2 引用 33 个 id 已命中，但 53 项/34 tags 等未登记进 registry，内容侧合入待做 | 用 `content-abilities-effects-registry-addendum.md` 合入 content；验收：`validate` 0 error/warning（除已知 2） | V1 | M | — |
| HB-093 | content-batch2 83 条数据断言失败（44E+39W，6 类冲突）+ 60 物种审校（冻结，V1 恢复） | prototype content-schema、F-127 | 内容 | 101 物种合并后 6867 断言 83 失败；batch2 冻结中 | 修复 6 类数据冲突（social Q12、trample/surprise 等）后再审校；验收：断言 0 error、V1 恢复内容阶梯 | V1 | L | FROZEN（batch2） |
| HB-094 | content 2 warnings（locust/bat 补 `vector` tag）+ `rules.sample.ron` R-36/R-49 旧写法同步 + Registry `auras` 字段合并同步 | content-review §11.5 ③④ | 内容 | 2 条 warning；旧写法以过渡别名登记，20 章 R2 待同步；`auras` 合并时需同步 | 补 tag/同步规则/合并 `auras`；验收：`wb_data validate` 0 warning | Iter-1…5 期间 | S | `content-registry-addendum`（重叠） |
| HB-095 | 阶段 2a 运行期气候/风/季节/火/水/演替（ecol 并入 Simulation） | F-23…27、T-next-04 | 内容 | 仅生成期气候，运行期生态/气候无实现；`i6-eco` 未合 | 裁 i6-eco P1-1（`recover` 语义）→ 合并 → 接 Simulation；验收：`T-WG-14/15`、`T-HZ-02`、`eco-run` 场景 | V1 | L | — |
| HB-096 | 聚落/政权/文化/信仰/语言/王朝内容与结算（F-80/81/84/90…94） | GAME_DEV §7.4 P2、G-P1 | 内容 | poli 仅部分（文化/信仰/王朝缺口），聚落/科技/结算深度不足 | V2 排期补内容与结算；验收：对应 F 条目升 `[已实现]` | V2 | L | FROZEN（部分） |

### 1.8 美术（3 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-097 | 美术资产全量（季节帧、事件帧、距离步态、26 生境过渡 581 帧、40 物种全套、13 天气视觉、PF-01…24、72 截图矩阵） | GAME_DEV ART、MVP_SCOPE_TRIAGE §5.2 | 美术 | V0 仅 A1-lite 子集；全量资产 0 | 按 10/25 章与 ART-T* 逐批产；验收：`artqa` 0 hard fail、72 截图矩阵、`palette_lint` | V1 | L | — |
| HB-098 | 美术管线原型迁移（artqa-pipeline/pixelfx/render-ext/content-schema `[原型未迁移]`） | EV-P29–35、EV-P71–78 | 美术 | 原型结果不得写成达标；正式管线未落 `tools/art` | 把原型 CLI/测试迁入 `tools/art` 与 CI；验收：`artqa`/`check_art` 可复跑、结果带状态戳 | V1 | M | — |
| HB-099 | `AnimEventKind` 缺 `Death` 等 G-5 命名/图标补录 + 图标注册表 | G-P2-03、G-1…G-10 | 美术 | G-5 等来源缺口未回填；图标/键位补录缺失 | 10 章补枚举或统一映射；回填 G-1…G-10；验收：G 清单关闭、图标注册表与工具栏集合一致 | V1 | S | — |

### 1.9 音频（2 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-100 | Kira 0.27.1 后端接入 `wb_app`（4 总线/24 声部）+ 首批真实音频资产（UI/神力/环境 MVP） | AUD-26、T-next-14 | 音频 | 音频仅数据/状态机，`wb_app` 未接；真实资产 0；V0 用 NullBackend | 在飞 `i6-audio-kira` 收尾并合入；验收：`--audio-null` 哈希一致、`AUD-T01…T24` 子集、无音频资产缺损 | V1 | M | `i6-audio-kira`（重叠，在飞） |
| HB-101 | 音频 cue 表 RON 数据化（`sound_defs.ron`/`sfx_map.ron`）+ `AssetSource` 接线 + `AudioEventSource` 适配 | B-P1-7/P2-6、A §4.1 | 音频 | 270 条 cue 是 4,116 行代码常量表，新增音效要改 Rust | cue 表迁 RON 经 `AssetSource` 加载，`AudioEventSource` 映射 FxEvent/Chronicle→AudioEvent；验收：表驱动加载测试、行为金值一致 | V1 | M | — |

### 1.10 V1 功能（7 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-102 | 小地图/全景概览/连续缩放/SummaryPyramid | UI-SCR-07、T-next-11 | V1功能 | V0 用最小替代；I-04 P0 能力（摘要重建 0.085–1.542 ms）未落地 | 按 T-next-11 集成 `overview_chain`/`SummaryPyramid`；验收：`AR-21/22`、`DA-21…24`、缩略图节流 | V1 | M | — |
| HB-103 | 双语 en + 无障碍全量 + 首次运行/画廊/全局搜索/设置页 | UI-SCR-11/25/26/27/28/21/22、T-next-16 | V1功能 | V0 仅简中 + 对比度/焦点/减少动效子集 | 按 T-next-16 补齐 key、伪本地化 +30%、字号缩放/色盲；验收：`ONB-T*`/`ART-T22` 子集 | V1 | M | — |
| HB-104 | 完整 12 步教学 ONB-09…12 + 50 条帮助 + toast 5 条 + 5 人 FHE 走查 | G-P1-05、FHE-R07/R10/R14 | V1功能 | V0 仅 ONB-01…08/11/12 子集；ONB-T01…22 全未运行；G-8 无走查记录 | M9 前 3 人内测、V0b 前 5 人走查；补齐教学/帮助；验收：`docs/evidence/walkthrough/` 产物、FHE-T17 | V1 | M | — |
| HB-105 | 故事卡 B-lite / 导演推送 UI-SCR-30 | F-119/120、I-05 B-lite | V1功能 | 故事卡/导演被裁决 B-lite→V2/冻结 | V2 门控通过后启动；验收：`T-HS-*` 子集 | V2 | M | FROZEN |
| HB-106 | 回放只读 UI（UI-SCR-08）+ 时间轴只读；分支 If-世界/剪辑 | UI-SCR-08/19/23、F-141/142 | V1功能 | V0 无回放 UI；时间轴/分支/剪辑为 P1/P2 | 只读回放 V1（UI-SCR-08）；分支/剪辑 V2；验收：回放逐 tick 哈希校验 | V1 | M | 部分 FROZEN |
| HB-107 | 多神力完整 12/41+10 项 + 13 天气视觉 + 9 灾害 + 40 物种规则内容广度 | F-99…103/111、V1 | V1功能 | V0 仅 5–8 项神力/雨火；13 天气/9 灾害视觉与 40 物种全套未达 | V1 补齐（V0b 后）；验收：F 条目升 `[已实现]`、截图/测试 | V1 | L | — |
| HB-108 | 发布打包：单包/跨平台/文档随包/Mod 模板 | F-175…180 | V1功能 | V4 阶段事项，当前 0 | V2 排期；验收：打包产物与 `NFR-30/31/47` | V2 | M | FROZEN |

### 1.11 资产（3 条）

| ID | 标题 | 来源 | 类别 | 影响 | 最小修法/验收 | 波次 | 难度 | 在飞重叠 |
|---|---|---|---|---|---|---|---|---|
| HB-109 | `assets/` 真实资产目录与许可（Fusion Pixel/Noto 子集 OFL、CREDITS/SOURCES、AI 登记）+ `palette.ron` | V0-13/A1、ART-20/21 | 资产 | main 无 `assets/`；字体许可与 AI 登记是法律红线 | 在飞 `i6-real-assets-a1` 落盘；验收：`palette_lint` 64 色、CREDITS/SOURCES 齐全 | Iter-1…5 期间 | S | `i6-real-assets-a1`（重叠） |
| HB-110 | 原型性能资产 `[原型未迁移]`：sim-core/render-demo/script-bench/path/weather-elem/save/ai/economy/worldgen/lod/net/mini-sim/ecosystem/multiscale 结果迁入正式基准与门禁 | prototype-results EV-P01–87 | 资产 | 18 个原型均 `[原型未迁移]`，不得写成达标/阈值；正式内核基准缺位 | 建 `docs/benchmarks/` 阈值来源、逐项迁入正式 `results` 或标 `[已替代]`；验收：`perf_regression` 基线来源全部可复跑 | V1 | L | — |
| HB-111 | 示例场景/截图基线资产（`tests/screenshots` 唯一 1 张 → V0 ≥8 张基线入仓） | V0-P18、E-P1-E4 | 资产 | 仅 1 张 DemoWorld 截图（i5_wbrender.png），无真实世界截图矩阵 | 随 `v0-16-verify-scaffold` 落 ≥8 张截图基线与比对容差；验收：截图比对 CI/`verify_v0` | Iter-1…5 期间 | S | `v0-16-verify-scaffold`（重叠） |

---

## 2. 分类统计与债务性质判定

### 2.1 按类别 × 波次

| 类别 | Iter-1…5 期间 | V0 后 hardening | V1 | V2 | 合计 |
|---|---:|---:|---:|---:|---:|
| 架构 | 5 | 17 | 3 | 1 | **26** |
| 质量 | 4 | 12 | 0 | 0 | **16** |
| 稳定 | 9 | 3 | 1 | 0 | **13** |
| 测试门禁 | 8 | 5 | 2 | 0 | **15** |
| 文档 | 7 | 3 | 0 | 0 | **10** |
| 性能 | 0 | 1 | 9 | 0 | **10** |
| 内容 | 1 | 0 | 4 | 1 | **6** |
| 美术 | 0 | 0 | 3 | 0 | **3** |
| 音频 | 0 | 0 | 2 | 0 | **2** |
| V1功能 | 0 | 0 | 5 | 2 | **7** |
| 资产 | 2 | 0 | 1 | 0 | **3** |
| **合计** | **36** | **41** | **30** | **4** | **111** |

### 2.2 按难度 × 类别

| 类别 | S | M | L | 合计 |
|---|---:|---:|---:|---:|
| 架构 | 11 | 10 | 5 | 26 |
| 质量 | 8 | 6 | 2 | 16 |
| 稳定 | 8 | 5 | 0 | 13 |
| 测试门禁 | 7 | 7 | 1 | 15 |
| 文档 | 7 | 3 | 0 | 10 |
| 性能 | 3 | 5 | 2 | 10 |
| 内容 | 1 | 2 | 3 | 6 |
| 美术 | 1 | 1 | 1 | 3 |
| 音频 | 0 | 2 | 0 | 2 |
| V1功能 | 0 | 6 | 1 | 7 |
| 资产 | 2 | 0 | 1 | 3 |
| **合计** | **48** | **47** | **16** | **111** |

### 2.3 与在飞任务重叠（30 条）

- **架构 6**：HB-001（arch-passgrid-cell-fix）、HB-002（v0-01）、HB-005（arch-passgrid-cell-fix）、HB-015（v0-01/i6-powers-handlers）、HB-020（i5-first-screen）、HB-022（已合分支复核）。
- **质量 3**：HB-027（fix-m14-hash-patrol-c）、HB-028（fix-patrol-e-ci 分支已做）、HB-030（v0-08/realdriver）。
- **稳定 6**：HB-049/050/051（fix-m14-hash-patrol-c）、HB-052（i6-realdriver）、HB-053（i5-first-screen）、HB-054（已合 `e557e4f` 复核）。
- **测试门禁 7**：HB-056（i6-perf-regress）、HB-057/062/065（fix-patrol-e-ci）、HB-058/067（v0-16/v0-08/m1）、HB-059/065（gate-tooling-arch）。
- **文档 1**：HB-078（game-dev-requirements）。
- **性能 3**：HB-081（feat/i6-eco）、HB-088（i6-audio-kira）、HB-089（i5-first-screen）。
- **内容 1**：HB-094（content-registry-addendum）。
- **音频 1**：HB-100（i6-audio-kira）。
- **资产 2**：HB-109（i6-real-assets-a1）、HB-111（v0-16-verify-scaffold）。
- **判定**：以上 30 条中约 12 条属于「修复分支已做，待合入/复验即关闭」（HB-028/050/051/049/056/057/062/065/052/088/100/109 视合并结果），其余 18 条为「合并后顺手清尾巴或复核」。

### 2.4 不是债务 / 可直接关闭项

| 项 | 判定 | 处置 |
|---|---|---|
| 依赖方向零硬违规、无环、无 `wb_script`、无 `unsafe`、`HashMap` 生产 0 处、`fmt/clippy/test` 绿 | **基线事实，非债务** | 不需 HB；作为每轮红线保持 |
| H-01/H-05/H-06/H-07/H-08/H-14/H-15/H-16/H-22…H-29 等阻塞项 | **已由阻塞任务/在飞分支承接，非 backlog** | 不在 HB 重复记账；由 `ARCH_HEALTH_PATROL_LEDGER` 管 |
| `queue.md` 头部 Wave-1/队列 A/B/第三/第四段旧调研队列 | **历史残留，非技术债** | 折叠历史（HB-080） |
| `wb_narrative` 依赖 `wb_save::blake3` | **风险降级**（`wb_save::blake3` 已为 93 行薄重导出，非独立实现） | 保留 HB-051（S 级）顺手切 `wb_core` |
| `wb_api` 42 处 `TODO(v0.3)` 标注本身 | **占位文档，非缺陷** | 随 HB-015 契约补全转当前版本，不单独计债 |
| `MPV_SCOPE_TRIAGE` 中 CUT/冻结 24 条（I-09、4096²、联机、LLM、Mod UI、成就、编辑器等） | **范围外，非债务** | 不列为 HB，仅在 V1/V2 波次保留门控项 |
| `wb_net` 当前已合入 main（b574f0c）但冻结/联机 P2 | **冻结功能，非债务** | HB-026/HB-105/HB-108 等标注 FROZEN |

### 2.5 假债务（已被后续修复/合并关闭，勿重复派工）

| 原编号/项 | 原来源 | 关闭证据 | 备注 |
|---|---|---|---|
| D-01 解析器深嵌套栈溢出（P0） | patrol D P0-1 | `01bcad4`（`fix/patrol-d-p0`）已修，含 4 单测 + CLI 子进程测试 | 待下一轮巡检签 VERIFIED |
| D-02 `pair_cache` 跨锁 TOCTOU（P0） | patrol D P0-2 | `01bcad4` 单锁 get + 并发压测 | 同上 |
| D-03/D-04/D-05/D-06/D-07/D-08/D-09（P1×7） | patrol D P1 | `01bcad4` 同批 P1 quick fixes（io_errors/诊断、TickStats PartialEq、尺寸上限、InvalidElemKind、overflow-checks wb_narrative、read_ron_dir 边界、--threads/--batch 上限） | 已合 main |
| D-12（P2）RON recursion_limit；D-15（部分）Rect::contains；D-16（部分）read_text 上限 | patrol D P2 | `01bcad4` 已修 | 余项见 HB-045 |
| D-13 `wb_save::blake3` 副本 | patrol D P2 | `d7f7d78`（`i1-wbhash` 合入）后 `wb_save/src/blake3.rs` 已为 93 行薄重导出 | 文档仍有过期注释，见 HB-050/051 |
| E-P0-E1 CI `dependency-gate` 连续红 | patrol E P0 | `fix-patrol-e-ci` 分支 `4527786` 已修（`--online`/cache/forbidden 口径 + 脚本化），**未合 main** | 合入后关闭；见 HB-057 |
| E-P1-E1 TESTING 漂移 / P2-E2 t22 / P2-E3 allow reason / P2-E5 bench 重名 / P1-E4 部分 gen_golden / P2-E8 部分 nightly | patrol E P1/P2 | `fix-patrol-e-ci` 分支已修（TESTING v1.2、t22 拆分、33 处 allow 补 reason、rename、`gen_golden.rs`、workflow_dispatch/schedule） | 待合入；合入后 E-P2-E3/E5/E2-E2 可关闭（与 HB-028/062/063 重叠） |
| F-P0-01/02/03/04（H-17/H-18/H-19） | patrol F P0 | `fix-patrol-f-r1`（GATE-03 字面限定、GAME_DEV 状态/权威版本、TOOLCHAIN 事实刷新、F-22/F-57/UI-SCR-07 修正） | 台账标 FIXED 待复验；H-18 计数重算归 HB-078 |
| F-P1-05（TOOLCHAIN 漂移） | patrol F P1 | 同 `fix-patrol-f-r1` | 关闭 |
| C-05 规范冲突部分（thiserror vs 手写） | patrol C P1 | 规范裁决在 HB-014/文档；实现侧补齐归 HB-014 | 部分假债务 |
| i1-wbedit P1-1（mid-job rehydro） | impl-review-i1-wbedit | 已合 `d422a0c` 后 `hydro.rs` 无条件 `order_dirty=true; cursor=0` | 已修；P1-2 归 HB-042 |
| i1-wbhash P1-1/2/5（合并冲突、StateHashCache、blake3 副本） | impl-review-i1-wbhash | `d7f7d78` "review fixes" 已合；`wb_world::hash` 落盘、`wb_save` 薄重导出 | P1-3 归 HB-002/HB-050；P1-4 覆盖缺口归 HB-010/HB-002 |
| i2-wbdata P1×5 / i2-wbmod P1×2 | impl-review | 复验/重审通过后合 `899a1f5` | wb_mod P3 归 HB-023 |
| i3-wbai P1-2（derive_seed 不一致） | impl-review-i3-wbai | 合 `a74f142` 后 `ai/mod.rs` 已委托 `wb_core::rng::derive_seed` | 已修；P1-1 基准归 HB-090 |
| i3-wbsim P1-1/2 | impl-review-i3-wbsim | 合 main 前已修（freq v0.3、timewheel pop_due） | 关闭 |
| i3-wbpath P1-4（墙钟默认 300 µs）| impl-review-i3-wbpath | `01bcad4` D-04 已修（仅守卫模式读墙钟） | P1-5 归 HB-082；P1-3 SparseJob 归 V04-R5（HB-082 范围） |
| i3-wbnet P1-1（from 未绑定） | impl-review-i3-wbnet | 合 `b574f0c` "review fixes" | P1-2/P1-3 已随合并裁决收口（复验确认） |
| i4-wbsave P1×3 | impl-review-i4-wbsave | 复验 `2ddd284` 全部闭合并合 `1736fc8` | 关闭 |
| i4-wbheadless P1-1…4 | impl-review-i4-wbheadless | 部分在 `i0-verify-entry`/`i6-realdriver` 在飞；`--json <file>` 等未合 | 尾项归 HB-052/HB-067 |
| i5-atlas P1×4（atlas.rs/atlas/ 冲突、Anim*/Palette 重复） | impl-review-i5-atlas | 在飞 `feat/i5-atlas`（未合）；按 MVP 分诊为 V0 阻塞合并项 | 非假债务；见 HB-008/HB-022 |
| i6-timeline P1×2（scrub `<=`→`<`、expected_hash 错位） | impl-review-i6-timeline | `87557f6` fix + 合 `f888a23`；`scrub.rs:339` 已 `< kf.tick` | 已修 |
| i6-wx P1×2（半活跃 400 tick、Clear/Cloudy 0） | impl-review-i6-wx | `b8528cd` 修复 + 合 `096e541` | 已修 |
| i6-poli P1-1（cycle_war 复活） | impl-review-i6-poli | 合 `6164961` review fixes | 关闭 |
| i6-story P1-1/2/3 | impl-review-i6-story | 合 `4d45329` review fixes | 关闭 |
| i6-pipeline P1-1（CommandQueue seq 恢复） | impl-review-i6-pipeline-roundtrip | 合 `bef6e66` 后 `CommandQueue::with_progress/restore_progress` 已落 | 已修 |
| i6-seedshare-v2 P0-1/P1-1 | impl-review-i6-seedshare-v2 | `4d22782` 修复 + 合 `1a8754d` | 已修；P2×8 中 `seed` CLI 归 HB-067 |
| i6-content P0×2/P1×2 | impl-review-i6-content | `5ca7839` 修 + 合 `46f4fda`（101 物种、12 配方） | 已修；残余归 HB-091…094 |
| i6-wbmod P1×2 / i6-life P1-1/2? | impl-review / merge log | wb_mod 复验闭合合 `899a1f5`；life 合 `e557e4f` "review fixes"（HB-054 复核） | 复核后签 |
| content-abilities-effects P0×3/P1×8/P2×13 | content-review §11 | `content-abilities-effects-fix` 已处置（61/61 解析、validate 0 error） | 遗留 4 项归 HB-091…094 |
| `wb_headless` 占位指标/`perf_regression` P1×4 | impl-review | 在飞 `i6-perf-regress`（未合） | 非假债务；HB-056 |

> **合计假债务/待合关闭约 38 项**。执行建议：合并 `fix-patrol-e-ci`、`fix-m14-hash-patrol-c`、`i6-perf-regress`、`i6-realdriver`、`i6-eco` 后，先跑一轮「HB 对账」把上表逐项签 `VERIFIED` / 关闭，再启动 Top 20 清理。

---

## 3. Top 20 优先级（V0 后第一批 hardening 波次：收益/成本排序）

> 排序依据：**收益**（消除红线/安全/确定性风险 > 解锁后续 V1 > 开发体验/规范）÷ **成本**（S/M/L 与冲突面），并优先合并「已在飞分支已做 → 只需复验合入」的项（标 ★）。

| 排名 | HB | 一句话理由 | 收益 | 成本 | 波次建议 |
|---:|---|---|---|---|---|
| 1 | HB-050 ★ | `wb_data` 去外部 `blake3` 依赖 — 闭合 M-14 单源、去掉 4 个传递构建依赖与白名单条目、消除文档自相矛盾；与 fix-m14 重叠，先合分支即可 | 高（单源/依赖/合规） | S | V0 后第 1 周 |
| 2 | HB-027 ★ | 存量生产 `unwrap/expect/panic` 清零 — 唯一 P0 红线，防公共 API panic 与文档矛盾；fix-m14 分支已改 wb_data 入口 | 高（红线） | M | V0 后第 1 周 |
| 3 | HB-028 ★ | `#[allow]` 补 reason + 删冗余 — 一次机械清理把合规率从 21% 拉到 100%，顺带暴露宽参拆分清单；fix-patrol-e-ci 已做 | 中高（规范/可审） | S | 合分支即关闭 |
| 4 | HB-039 | 55 个结果文件移出 git + bench 输出改 `target/` — 消除脏工作区/合并冲突/噪声 diff | 中高（每天受益） | S | V0 后第 1 周 |
| 5 | HB-057 ★ | 合并 runbook §5 + 报告模板补 deps/unsafe/CI/bench — 堵住「13 次在红 CI 上合并」的制度漏洞 | 高（防复发） | S | 合分支 + 小改即关闭 |
| 6 | HB-059 ★ | `verify_all` 必需项 SKIP→FAIL + WARN 预算 + spec 更新 — 让统一门禁真正可信；gate-tooling 已落骨架 | 高（门禁可信度） | S | V0 后第 1 周 |
| 7 | HB-063 | 重命名 `bench.exe` 冲突 — 消除 cargo 告警/未来 hard error | 中 | S | 随时 |
| 8 | HB-003 | 时间常量/CHUNK 双定义单一来源 — 低成本去重，防「改尺寸漏一处」 | 中 | S | V0 后第 1–2 周 |
| 9 | HB-011 | 空壳边登记 `HOLLOW_EDGES.md` — 让声明图 vs 真实耦合可审计，防止用 `use as _` 冒充集成 | 中高（架构诚信） | S | V0 后第 1 周 |
| 10 | HB-012 | `wb_api` 通配导出改显式 — 公共 API 边界可见，为后续收窄铺路 | 中 | S | V0 后第 1 周 |
| 11 | HB-043 | 18A 分配前下界检查（D-10） — 关闭 258 MiB 内存放大 | 中（安全） | S | 随时（不碰 V0 热文件） |
| 12 | HB-044 | 全容器 fuzz 式回归（D-11） — 解码器 panic 面护网 | 中高（稳定） | M | V0 后第 2 周 |
| 13 | HB-014 | 错误类型补齐 `Display/Error` + `SaveError` 结构化 — UI 错误码/恢复与工具链一致性的前提 | 中高 | M | V0 后第 2 周 |
| 14 | HB-015 | `wb_api` 契约补全（CommandKind/EntityView/Preview 字段） — 解锁 UI/神力/存读档 V1 的接口面（V0 只补必需子集） | 高（杠杆） | M | Iter 期间补必需，其余 V0 后 |
| 15 | HB-049 ★ | `gen` hash 切 BLAKE3 + `GEN_VERSION` bump + 金值重录 — 一次性金值重录，避免后续二次返工 | 高（确定性） | M | 随 fix-m14 合入 |
| 16 | HB-072 | 权威文档同步批（R0/SHARED_CONTEXT/GAME_DEV/PERF 头） — 子进程开工单点可信 | 中高 | S | V0 后第 1 周 |
| 17 | HB-056 ★ | 性能回归 harness 合并 + CI/nightly — 建立性能退化发现机制（GATE-09/10/11 的入口） | 高 | M | 合 i6-perf-regress 后 |
| 18 | HB-058 | 金值钉值 + 跨平台 L2 + 真实续跑测试 — 激活 GATE-03/05/06/15 | 高（确定性护网） | M | 随 V0-16 落地补齐 |
| 19 | HB-033 | `mix64` 改名 + generator RNG 标注 — 消除跨 crate 同名异义暗雷 | 中 | S | V0 后第 1 周 |
| 20 | HB-065 ★ | `verify_all` 覆盖 game 仓 cargo×4 + ci_status/perf 检查启用以 `--with-cargo` 实跑 | 中高（门禁闭环） | M | V0 后第 2 周 |

**为什么不是把所有 S 级都排前面**：HB-011/012/003 等收益是「减少未来成本」，而 HB-050/027/028/057/059 直接消除红线/门禁失效/依赖合规风险，收益确定性更高；HB-015/049/056/058 虽为 M 但属于「不做会导致后续返工」的杠杆项。L 级重构（HB-001/004/006/013/029/031/083/084/097/110）全部**不进 Top 20**，应在 V1 前按批次专项排期（每批 1 个 L + 2–3 个 S 级配套）。

### 3.1 可立即并行派发且不与 V0 冲突的低风险任务（8 条）

| # | HB | 任务建议 | 涉及 crate/文件 | 预计改动 | 验收命令 |
|---:|---|---|---|---|---|
| 1 | HB-039 | `cleanup: bench results out of git` | `.gitignore`、`crates/*/results/*`（移出/删除 55 文件）、`crates/*/examples/*bench*.rs`、`wb_world/src/gen/bench.rs`、`wb_sim/src/poli/bench.rs`、`crates/wb_headless/tests/cli.rs`（输出路径） | 删/忽略 ~55 文件；bench 输出默认 `CARGO_TARGET_DIR/bench-results` 或 `../target/bench-results` | `git ls-files 'crates/*/results/*' \| wc -l` = 0；`cargo test --workspace --locked`；`cargo fmt --all -- --check` |
| 2 | HB-063 | `chore: rename duplicate bench examples` | `crates/wb_sim/examples/bench.rs`→`bench_sim.rs`、`crates/wb_narrative/examples/bench.rs`→`bench_narrative.rs`、`docs/*_REPORT.md` 命令 | 重命名 2 文件 + 文档 3 处 | `cargo clippy --workspace --all-targets --locked -- -D warnings` 无 filename collision；`cargo test --workspace --locked` |
| 3 | HB-043 | `fix(wb_save): pre-check 18A payload lower bound before allocation` | `crates/wb_save/src/terrain.rs`（`decode_18a` 入口）+ `terrain.rs` 测试 | ~15 行 + 1 测试（14 B 载荷声明 4096² 直接 `Truncated`、无大分配） | `cargo test -p wb_save --locked`；`cargo fmt --check`；`clippy -D warnings` |
| 4 | HB-044 | `test(wb_save): fuzz-style mutation/truncation never-panic for full container` | `crates/wb_save/tests/save_contract.rs`（或新 `tests/fuzz_style.rs`，只加测试不改生产码） | ~150 行确定性变异/截断用例（container/TOC/entities/events/18B/18D/replay/migrate） | `cargo test -p wb_save --locked`；`cargo test -p wb_save --release --locked` |
| 5 | HB-014a | `fix: Display+Error for StampError & LifeAuditError`（避开 `wb_api`，只补 2 个错误类型） | `crates/wb_world/src/edit/op.rs`、`crates/wb_sim/src/life/mod.rs` + 小测试 | ~40 行（impl Display/Error + 单测） | `cargo test -p wb_world -p wb_sim --locked`；`cargo clippy --workspace --all-targets --locked -- -D warnings` |
| 6 | HB-057+059 | `chore(gates): merge runbook §5 deps/unsafe/CI + verify_all SKIP→FAIL spec` | `synthesis/ops/game_merge_runbook.md`、合并报告模板、`workspace/scripts/verify_all.mjs`（`STATE_CSV_SPECS`/`dir.r2_deliverables`/`dir.ideas_verdicts`/必需项 SKIP→FAIL/WARN budget） | 文档 + ~80 行脚本；不改 game 源码 | `node workspace/scripts/verify_all.mjs --no-write --json` gate PASS；抽 1 份旧 merge 报告回填字段检查 |
| 7 | HB-072+074+080 | `docs: authority sync batch`（R0 头 20 专题、SHARED_CONTEXT 日期/M-12/M-13、GAME_DEV 权威版本/§8、PERF 头三层分工与 GATE-09/10/11、`directives.csv` 21 行补列、queue.md 旧段折叠） | `synthesis/blueprint/{CONTRACTS-R0.md, SHARED_CONTEXT.md, GAME_DEV_REQUIREMENTS.md, PERF_BUDGET.md}`、`workspace/state/{directives.csv, queue.md}` | 纯文档 ~20 处小改 | `node workspace/scripts/verify_all.mjs --fast --no-write --json`；`state.csv.*` 无行数异常；`docs.contracts_refs` 无新增 |
| 8 | HB-011 | `docs: register hollow edges`（新建 `game/docs/HOLLOW_EDGES.md` + 各 `use wb_x as _;` 加 `// PLACEHOLDER-EDGE(HB-011)` 注释；**不改 Cargo.toml 依赖声明**） | `game/docs/HOLLOW_EDGES.md`（新建）、`crates/wb_sim/src/lib.rs`、`wb_headless/src/lib.rs`、`wb_save/src/lib.rs`、`wb_render/src/lib.rs`、`wb_app/src/lib.rs`、`wb_mod/src/lib.rs`（仅注释行） | 1 新文档 + ~15 行注释 | `node workspace/scripts/check_layering.mjs --json` 中 LAY-HOLLOW-01 全部可在 `HOLLOW_EDGES.md` 命中；`cargo test --workspace --locked` |

> 说明：以上 8 项均在 `game-worktrees/<task-id>` 独立分支执行、独立审校后由主进程合入；不触碰 V0 关键路径文件（`wb_api::session`、`wb_app` 主循环、`wb_sim` 调度/内容加载、`wb_save` 段 5/7/8/11/14/16/18A/18D 编码——注意 #3/#4 只加大尺寸解码前置校验与测试，不改正常往返路径）。若 `fix-m14-hash-patrol-c`/`fix-patrol-e-ci` 先合入，HB-027/028/050/051 等随之关闭，无需另派。

---

## 4. 防复发门禁表（自动检查项去重汇总）

> 来源：arch-layering §5.2、patrol-B §6.1、patrol-C §5.2、patrol-D §9.2、patrol-E §7.2、patrol-F §6.2、patrol-G §7.2 的去重合并。
> 实现位置：`check_layering.mjs`（CL）、`verify_all.mjs`（VA）、CI（`.github/workflows/ci.yml`）、game 仓 `scripts/`（G-S，fix-patrol-e-ci 已提供 `check_deps_gate.sh`/`check_unsafe_scan.sh`）、合并 runbook/模板（RUN）、巡检脚本（P）。
> 「已有」列：✅=已实现（注明级别 WARN/FAIL）；🟡=部分/默认 SKIP/仅分支未合；❌=缺。

| 门禁ID | 检查项 | 实现位置建议 | 阈值/规则 | 是否已有 |
|---|---|---|---|---|
| GR-01 | 声明直接依赖 ∈ R0 允许列 | CL `LAY-DEP-01` + CI deps | 0 违规（P0 FAIL） | ✅ 已有 |
| GR-02 | 非 optional 第三方 ∈ 授予表 | CL `LAY-DEP-02` | 0 未授予；`wb_data→blake3` 为过渡 WARN（M-14 后删） | ✅ 已有（WARN） |
| GR-03 | optional 第三方/feature 传播（bevy 仅 wb_app + `bevy_view` 默认关） | CL `LAY-DEP-03` | 0 泄漏（P0） | ✅ 已有 |
| GR-04 | 环/反向依赖 | CL `LAY-DEP-04` | DAG（P0） | ✅ 已有 |
| GR-05 | `wb_script` 保留名不存在 | CL `LAY-DEP-05` + CI | 0（P0） | ✅ 已有 |
| GR-06 | 传递闭包禁止项（内核/渲染/无头越层、引擎泄漏） | CL `LAY-DEP-06` + CI | 0，口径与 R0 CRATE-11/12 一致 | ✅ 已有（CL）；🟡 CI 修复在 `fix-patrol-e-ci` 分支待合 |
| GR-07 | 13 active crate 名单 | CL `LAY-MEMBER-01/02` | 缺 WARN / 多 P0 | ✅ 已有 |
| GR-08 | 空壳边（声明未使用 / 仅 `use as _`） | CL `LAY-HOLLOW-01` | 仅 `HOLLOW_EDGES.md` 登记项；不增 | ✅ 已有（WARN）；❌ `HOLLOW_EDGES.md` 未建（HB-011） |
| GR-09 | 使用未声明的内部 crate | CL `LAY-UNDECL-01` | 0 | ✅ 已有（WARN） |
| GR-10 | `pub use *` 通配重导出 | CL `LAY-PUB-01` | 0（或白名单） | ✅ 已有（WARN） |
| GR-11 | 跨 crate 同名 pub 类型 | CL `LAY-TYPE-01` | watchlist 白名单收敛为 0（Cell/Layer/Phase/Q12/Command/FirstDivergence/StateHash/HashCadence） | ✅ 已有（WARN，当前 25 条） |
| GR-12 | 内核 `std::fs` | CL `LAY-IO-01` | 允许 `wb_data::load` 过渡→最终 0 | ✅ 已有（WARN） |
| GR-13 | 内核墙钟 `Instant/SystemTime` | CL `LAY-CLK-01` | 仅遥测白名单（`wb_path::queue`） | ✅ 已有（WARN） |
| GR-14 | 生产 `unwrap/expect/panic!/unreachable!` 计数 | CL `LAY-PANIC-01` + CI/VA | 新增 0；存量冻结基线；`// invariant:` 白名单 | ✅ 已有（WARN 计数）；🟡 未做「新增阻断」与 invariant 校验 |
| GR-15 | 生产 `todo!/unimplemented!` | CL `LAY-STUB-01` | 0（P1） | ✅ 已有 |
| GR-16 | `#[allow]` 必须带 `reason` 且在白名单 | VA/CL 新增 `LAY-ALLOW-02`（扩展现有 `LAY-ALLOW-01` 计数） | 无 reason = 0；禁止 crate 级 allow（白名单除外） | 🟡 仅计数（HB-028 配套） |
| GR-17 | TODO/FIXME/HACK 预算 | CL `LAY-TODO-01` | 只减不增（现 TODO 72 / TODO(v0.3) 41） | ✅ 已有（WARN 计数） |
| GR-18 | 超大文件 >800 / >1500 行 | CL `LAY-SIZE-01` | 基线清单 ratchet，新增超阈阻断 | ✅ 已有（WARN）；🟡 未做 PR 级阻断 |
| GR-19 | `unsafe` 词元 | CL `LAY-SAFE-01` + CI + G-S | 0（P0） | ✅ 已有 |
| GR-20 | crate 根 `#![forbid(unsafe_code)]` 与无 `#![allow(warnings)]` | VA/CL 新增 | 13/13；禁止大范围 allow | 🟡 部分（CL 只扫 unsafe 词元） |
| GR-21 | 生产 `println!/eprintln!/dbg!/print!`（库 crate） | VA/CL 新增（白名单 `wb_headless/cli.rs`、`wb_app/main.rs`） | 库 crate 0 | ❌ 缺 |
| GR-22 | `cargo fmt --check` / `clippy -D warnings` / `test` / `cargo doc -D warnings` | CI + VA `cargo.*`（`--with-cargo`） | 全绿 | ✅ 已有（CI）；🟡 VA 默认 SKIP，需 `--with-cargo` 实跑（HB-065） |
| GR-23 | `wb_app --features bevy_view` 编译 | CI 可选 job | 0 warning / 可编译 | ❌ 缺（HB-064） |
| GR-24 | 依赖精确锁/集中声明/未用依赖/漏洞/许可 | `deny.toml` + cargo-deny、cargo-machete、VA | 白名单通过；`cargo tree -d` 空 | 🟡 `cargo tree -d` 已有；❌ deny/machete 未启 |
| GR-25 | 契约引用可解析性（`C-0x/...` token） | VA `docs.contracts_refs` | unresolved = 0（现 4） | ✅ 已有（WARN） |
| GR-26 | 权威版本/日期同步（R0/ledger/PB/SHARED_CONTEXT 引用） | VA 新增 `docs.version_sync` | 引用版本 ≥ 实际；最后更新 ≥ 最晚裁决日期 | ❌ 缺 |
| GR-27 | 想法 verdict ↔ ideas.json 同步 | VA `state.ideas_sync` | mismatch = 0 | ✅ 已有（WARN，当前 3） |
| GR-28 | EXTRA_INDEX 字数声明 | VA `docs.extra_index_counts` | 偏差 ≤25% | ✅ 已有（WARN，当前 6） |
| GR-29 | 全量断链 | VA `docs.links_full`（扩展现 `links_spotcheck` 116/310） | 0（排除审计误报） | 🟡 仅 spotcheck |
| GR-30 | 状态 CSV 表头/列数/状态枚举 | VA `state.csv.*`（更新 `STATE_CSV_SPECS`） | 0 异常 | ✅ 已有；🟡 spec 过期（HB-059/074） |
| GR-31 | game 实现状态 ↔ git 事实（HEAD/merged 祖先/未合分支） | VA 新增 `game.impl_sync` | 0 偏差（WARN） | ❌ 缺 |
| GR-32 | 巡检台账存在/字段/未关闭 P0/P1 | P `audit_patrol_ledger.mjs`（入 VA） | 台账存在、未关闭 P0/P1 清零或 DECISION | ❌ 缺（HB-066） |
| GR-33 | 需求总账解析（编号连续/状态 5 态/§7.1 与逐行一致/覆盖矩阵） | P `audit_requirements.mjs`（入 VA） | 0 不一致 | ❌ 缺（HB-066） |
| GR-34 | 文档命令存在性（TESTING 里的 `wb_headless <cmd>` ↔ CLI） | VA 新增 | 0 漂移 | ❌ 缺 |
| GR-35 | 合并门禁矩阵（fmt/clippy/test/deps/unsafe/CI/bench 记录） | RUN §5 + 报告模板 + G-S 脚本 | 每份 merge 报告 7 项齐全；CI 最新 run success 或豁免 | 🟡 G-S 已有（分支）；❌ runbook/模板未接（HB-057） |
| GR-36 | 性能回归阈值 harness | CI nightly job + `wb_headless/tests/perf_regression.rs` | 32 项无 regression；噪声容差 | 🟡 在飞 `i6-perf-regress`（未合 / 未进 CI） |
| GR-37 | 金样钉值（worldgen `content_hash` ≥3 个 64-hex） | `wb_world/tests/gen_golden.rs` + VA | 存在且通过 | 🟡 在 `fix-patrol-e-ci` 分支（未合） |
| GR-38 | 确定性 L1（双实例/1T vs 8T、save@N→load→续跑 DA-06） | `verify_v0` + 合并红线 | 每个碰 sim/save/render/UI 合并必过 | 🟡 随 V0-16 在飞（HB-058） |
| GR-39 | 生产库 panic 文档（`# Panics`/`# Errors`/`// invariant:`） | CL/VA 新增简查 | 公开 panic 点均有 `# Panics` | ❌ 缺 |
| GR-40 | API 快照 / pub 增长预算 | `cargo public-api` 或 VA 计数 diff | 新增 pub 需 PR 说明；`pub(crate) fn` 只增 | ❌ 缺 |
| GR-41 | 需求/内容状态回填一致性（F/UI/ART/AUD/PLY/NFR 状态升级需测试 ID/截图证据） | 合并审校清单 + `audit_requirements.mjs` | 状态升级必附证据 | ❌ 缺 |
| GR-42 | 硬编码 UI 文案扫描 | VA 新增（`wb_app/src` 字面量中文 > 阈值告警） | 0（文案走 LocaleKey） | ❌ 缺（随 V1 本地化） |
| GR-43 | 许可证/CREDITS/SOURCES 完整性 | CI/VA | 资产引入必带来源与许可 | ❌ 缺（HB-040/109） |
| GR-44 | 测试卫生（`#[ignore]` 必带理由、`#[test]` 计数不降、`assert!(true)`/注释断言=0） | VA 新增 | 0 违规 | ❌ 缺 |
| GR-45 | ADR/决策 notes 入库门禁 | VA/CI | 非平凡决定有 `.agents/notes` 或 `docs/DECISIONS.md` | ❌ 缺（HB-018） |

**汇总**：已实现 20 项（GR-01…07、09…15、17、19、22、25、27、28、30 部分），部分/分支待合 11 项，缺失 14 项。建议优先级：**先补 GR-16（allow reason）、GR-26（版本同步）、GR-35（合并门禁矩阵）、GR-32/33（台账/需求审计）**——低成本、防复发杠杆最大；GR-21/31/34/40/44 次之；其余随 V0/V1 门禁激活路线（HB-070）推进。

---

## 5. 给主进程的 3 条建议（V0 期间不阻塞可玩、V0 后快速还债）

### 建议 1：V0 期间「存量冻结 + 新增零容忍 + 只合已修分支」，不要在 V0 迭代内开新的清理任务

- **只合不修**：在 Iter-0…Iter-5 期间，优先把已完成的修复分支（`fix-patrol-e-ci`、`fix-m14-hash-patrol-c`、`fix-patrol-f-r1`）审校合入——它们一次性关闭 HB-027/028/049/050/051/057/062/063/065 等 10+ 条，且不占额外设计资源；其余 36 条「Iter-1…5 期间」HB 只挑与当前合并无文件冲突的（§3.1 的 8 条）在槽位富余时穿插执行，**单波不超过 3–4 个槽位**，绝不抢占 V0 关键路径（`v0-01/02/03/05/06/08/12/16/17`）。
- **新增零容忍红线**（沿用 `MVP_SCOPE_TRIAGE §5.1`）：每合并过 `check_layering --since main`（新增违规即打回）+ 生产 `unwrap/expect` 扫描新增 0 + 新 `#[allow]` 必带 `reason` + 新 `TODO` 必带 owner/issue + 新跨 crate 同名类型必登记 + `cargo fmt/clippy/test --locked` 绿。把「存量债冻结、新增零容忍」写进 `COLLAB_WORKFLOW.md` 审校清单，避免高速合并把还清的一半又长回来。
- **假债务对账**：每合入一个修复分支，由 merge runner/state steward 在 `ARCH_HEALTH_PATROL_LEDGER.md` 与本文件「假债务」表逐项签 `VERIFIED`，防止复检子进程再次派工（首轮 A–G 共 38 项假债务/待合关闭，这是当前最大的一笔「无需编码即可消债」）。

### 建议 2：V0 关闭后按「三圈」跑第一批 hardening 波次（1–2 个迭代、每波 8–12 槽位）

- **第 1 圈（0.5 迭代，机械清理，~20 条 S 级）**：对账关闭假债务 → HB-039/063/003/011/012/033/040/072/073/074/075/077/079/080 + HB-043/045/047 + HB-014a；配套把 GR-16（allow reason）、GR-26（版本同步）、GR-35（合并门禁矩阵）、GR-44（测试卫生）写进 `check_layering.mjs`/`verify_all.mjs`/runbook。预期 1 周内把 S 级未关闭项从 48 降到 ≤15，且无需触碰 `wb_sim`/`wb_app` 主循环。
- **第 2 圈（1 迭代，安全与门禁，~15 条 M 级）**：HB-044（fuzz 回归）、HB-014、HB-015、HB-049（若未随 fix-m14 关闭）、HB-056/058/059/064/065/066、HB-016/018/041、HB-042、HB-090；同步合 `i6-perf-regress`、`i6-eco`/`i6-audio-kira`/`i6-realdriver` 的收尾项。此圈结束后满足「GATE 激活前置 + 性能回归有入口 + 合并门禁完整」。
- **第 3 圈（V1 前 2–3 迭代，10–16 条 L/M 级重构，按依赖拓扑分 3 批）**：① 类型/常量单一化（HB-001→HB-002→HB-003/HB-012/HB-019，注意 A* golden 重录一次性做）；② 数据驱动闭环（HB-007→HB-006→HB-004，`wb_data` 接管内容表与规则求值）；③ 拆分与性能（HB-029/030/031/032 分 crate 独立 worktree；HB-082/083/084/085/086 按 V04-R1…R9 已裁决预算执行）。每批 1 个 L + 2–3 个 S 配套，独立审校 + `check_layering --compare` 验证指标不回退。
- **不要做的陷阱**：不要把 L 级重构和 V0 收尾混在同一波；不要在未裁决 R0 v0.4 前先改类型/段号；不要用「新建平行类型/兼容别名」代替删旧（会产生新的假债务）。

### 建议 3：把 HB 台账与巡检闭环绑定，作为 M9/V1 出口的硬闸门

- **双向映射**：`ARCH_HEALTH_PATROL_LEDGER.md` 的 H-xx 与本文件 HB-xxx 建立映射（H-30…H-36 组下拆到 HB；HB 关闭回写 H 状态），复检子进程只维护两表状态列，不再各写一份问题清单。
- **出口闸门**：M9（V0 出口）要求 `HB 中波次=Iter-1…5 期间` 的 36 条全部 `DONE` 或 `WONTFIX/DEFERRED` 有主进程裁决（允许 ≤1 条延期并写明复检点）；V1（M10）出口前要求 Top 20 关闭 ≥80%、全部 S 级清零、`check_layering --strict` P0=0 且 WARN 仅剩已登记白名单；本轮 Deep 巡检（`deep-m9-*`）用 `check_layering.mjs --compare workspace/state/arch_metrics_baseline.json` 与 `verify_all.mjs --with-cargo` 出差异表，作为出口证据入 `synthesis/ops/patrols/`。
- **度量复跑**：每轮 Standard 巡检固定跑 `node workspace/scripts/check_layering.mjs --json`（当前基线：allow 38/无 reason 30、TODO 72、hollow 15、dupTypes 25、oversized 71、glob 7、生产 unwrap/expect/panic 约 2/18/2 — 以最新 main 为准）并刷新本文件 §2 统计与 `arch_metrics_baseline.json`；基线更新须经主进程批准，防止「基线漂移」式绕过。

---

## 6. 来源索引与局限

- **巡检报告**：`synthesis/qa/arch-layering-u38.md`（A）、`patrol-b-api-interfaces-r1.md`、`patrol-c-code-quality-r1.md`、`patrol-d-stability-r1.md`、`patrol-e-tests-gates-r1.md`、`patrol-f-consistency-r1.md`、`patrol-g-requirements-r1.md`（各 `-SUMMARY.md`）。
- **台账/分诊**：`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-01…H-36）、`synthesis/blueprint/MVP_SCOPE_TRIAGE.md`（§3/§4/§5）、`synthesis/blueprint/V0_PLAYABLE_SLICE.md`。
- **实现审校**：`synthesis/qa/impl-review-*.md`（含 `-SUMMARY.md`，重点已合 main 分支的遗留 P1/P2 与 P3）。
- **修复日志/契约/需求**：`synthesis/qa/fix-r2-*-log.md`、`fix-r0v03-residuals-log.md`、`synthesis/qa/content-review-abilities-effects.md` §11、`synthesis/qa/impl-review-i6-*`、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.2 + §8（v0.4 候选：V04-01…10 / CE-01…08 / R-1…R-9 / V04-11…16 / V04-ONB-01）、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §7/§8.6/§8.7、`workspace/state/queue.md`、`workspace/state/directives.csv`、`synthesis/blueprint/prototype-results*.md`（`[原型未迁移]` EV-P01–P87）。
- **局部快照**：`game` 仓 main `b574f0c`（只读）；`fix-patrol-e-ci` worktree `4527786`、`fix-m14-hash-patrol-c` worktree `01bcad4 + 脏改动`、`i6-perf-regress`/`i6-eco`/`i6-audio-kira`/`i6-realdriver` 等未合分支。各线报告快照 SHA 见报告头（`d422a0c`/`f888a23`/`a74f142`/`1a8754d` 等），本文行号/计数未逐项复跑，合并后以复检脚本为准。
- **局限**：① 主线合并极快，部分 P1/P2 可能已在本文成稿后随新提交关闭（尤其 `feat/i5-atlas`/`v0-01-wbapi-contracts`/`i6-realdriver`/`i6-eco`/`i6-perf-regress` 合并后）；② 未运行 `cargo` 门禁（只读汇总），度量数字来自 `gate-tooling-arch` 的 `check_layering --json` 与各线报告；③ 分类为本文作者单一口径（一条只归一个主类别），如后续需多维标签可加「次类别」列而不改 HB 编号；④ 「假债务」基于 git log/文件抽样与修复日志交叉确认，个别项（如 HB-054、i6-life P1）需复验后最终签署。

---

> **维护记录**：2026-12-18 建册（`hardening-backlog-extraction`）：HB-001…HB-111，分类/波次/难度统计见 §2，Top 20 与 8 条可立即派发项见 §3，防复发门禁 45 条见 §4，主进程建议 3 条见 §5。后续修订只追加「变更记录」并更新状态/统计，不改写既有编号。
