# Agent Note: 第 06 册数据驱动与 Mod 扩展契约：RON 原型库 + 受控钩子 + I-01 方案 B

Status: implemented

## Problem

《新世界盒》要求内容（数百物种、群系、物品、建筑、规则、神力、事件、文案）可数据驱动、可 Mod 扩展、可版本迭代且不破坏确定性与性能。同时 43 个项目中暴露了两类失败模式：**闭源宿主被迫用反射/补丁**（`31-neomodloader` 约 283 文件/31 MB 加载器 + Roslyn 运行时编译 + publicized 程序集 + Harmony，仍不能卸载；`33-zhulu-rebuild` 字符串类型名补丁解析到 0Harmony 致五个守卫空枪、人口 3000→300；`32-worldbox-mcp` 11 条 gotcha）与**数据加载过宽/过松**（`18-cataclysm-dda` 的延迟继承与审计是正例，但 `10-project-porcupine` 解析异常后仍注册、`02-gaia-maker` RON 冗余静默忽略、`06-rim-rs` `serde(default)` 与表下标、`27-neighborly` 字段声明了不接线）。I-01 已裁决"方案 B（数据 DSL + 扩展端口）adopted、C-lite 沙箱脚本 deferred、D 编程竞技场后置"。需要把这些分散结论落成一份可施工的扩展契约。

## Decision

**按 R0 v0.3.1（`CONTRACTS-R0.md`，唯一权威，行内以 `〔R0:…〕` 引用）采用：RON 强类型原型库（`wb_data`，名称冻结〔R0:C-03/CRATE-03〕）+ 阶段 0–5 加载管线 + 显式继承与闭集 Patch + 加载期强校验与未读字段审计 + 三分哈希；Mod 走数据 overlay + 受控钩子 H01–H19（`HookHost`/`HookId`〔R0:C-03/TYPE-19〕）+ 事务式启用 + 版本四层 + 段 20 `mod_data`（〔R0:C-03/SAVE-20〕）+ 段 17 `mods`/段 19 `patches`；拒绝 Harmony/私有成员反射/运行期热编译；不承诺运行期卸载；脚本层按 I-01 方案 B，`wb_script` 保留名、不创建（13 active + 1 reserved），WASM 脚本化 Mod 运行时 deferred（P3 可选、`wasmi` 默认/`wasmtime` 仅离线）。**

### 1. 原型库与加载管线

- `DefId = (mod_id, local_id)`，字符串 `"mod_id:local_id"`；实例/存档/UI/缓存只保存 `AssetId`，不保存 `&Asset` 引用（Porcupine/NML 旧引用反例）。
- 格式：RON 为主（`serde` 一对一、枚举变体、注释、`deny_unknown_fields`）；TOML/JSON 仅作导出（图鉴/设计师表/LLM 工具）；不采用 YAML；`#[derive(Def)]` 过程宏从单一 schema 生成 `serde`、校验、字段元数据、JSON Schema 与文档（学 `36-df-structures:StructFields.pm:667-690` 与 `12-mindustry:annotations/.../EntityIO.java:47-80` 的"单一事实源"思想）。**I-03 主进程裁决为分阶段 B**（〔R0:§3.1.1〕、〔R0:R0-DEC-04〕）：P0＝Rust 类型 SSOT＋RON＋`ContentDiagnostic`＋未读字段审计＋稳定内容 ID＋`schema_version`＋`content_hash` 分层＋闭集 Patch＋阶段 0–5；P1＝派生物/JSON Schema/文档/Mod overlay 校验＋`mod_data`（段 20）＋H01–H19；P2＝lint/单向 CSV/AST 迁移链/`SafeFields` 离线原型；P3＝可视化编辑器后置；不新建 `wb_content`，`wb_data` 名称冻结。
- 阶段 0–5：**Register**（BFS 字典序登记 id/类型/源路径，重复即错）→ **Load**（解析 `inherit`，未知基进 deferred，整轮无进展判环/缺基；展开 `variants/stages`）→ **Patch**（Mod 依赖拓扑序、同层 `mod_id` 字典序、文件路径序、文件内声明序）→ **Interactions**（对他人内容的交互补丁最后应用）→ **Finalize**（校验 + 未读字段审计，错误聚合）→ **Hash/Publish**（`data_hash`/`content_hash`，冻结为不可变 `Arc<DataPack>`）。参考 `18-cataclysm-dda:src/generic_factory.h:245-286`、`14-space-station-14:Content.YAMLLinter/Program.cs:81-108`、`27-neighborly:src/neighborly/defs/definition_compiler.py:26-49`。

### 2. 继承与 Patch 语义

- **继承**：单父默认；多父显式顺序；采用**首父优先（first-parent-wins）**、**列表字段整体替换**（不自动合并）、`abstract: true` 不可实例化（与 `15-ss14-docs:.../yaml-inheritance-guide.md:116-293` 一致；`06-rim-rs` 的 `Inherit="False"` 替换 + `<li>` 追加是另一套，只取一套并测全矩阵）。多父顺序冲突待主进程最终确认（第 06 册 O-06-2）。
- **Patch 闭集**：`Replace`（整字段，含数组）、`Merge`（结构递归合并，字段须存在）、`Append/Prepend`（按 id/全等去重）、`Remove/RemoveList`（删不存在项 → warning）、`Relative`（固定顺序 `(base + Σadd) × Πmul`，缺省乘数必须为 1）、`When`（加载期求值并进 `data_hash`）、`New`（新增顶级定义）。每个字段记录 `final_source = (mod_id, patch_file, patch_index, op)`，`wb_headless mod explain <def> <field>` 可查；R0 `wb_data` I-03 P0 将该闭集概括为 append/override/remove 三类（〔R0:C-03/CRATE-03〕），本表是其展开；官方 `assets/base/` 只读，Mod 只能 `New/Patch/inherit`；已应用 patch 的摘要/校验入段 19 `patches`（未知 patch 保留，不替代段 4 的 `content_hash`；〔R0:C-03/SAVE-19〕）。

### 3. 校验、指纹与热重载

- 默认严格：启动失败列出 `(mod_id, file:line:col, path, 期望/实际)` 与补丁来源链；`--mods.lax` 降级为警告但禁入多人严格房；解析失败的定义不注册。校验 13 项：ID 唯一与命名空间、继承环、引用可达、范围/单位、科技/进化 DAG 无环、关系对称/有向声明、候选来源、枚举/量纲、本地化键（`zh-CN`/`en` 各一条）、schema 版本、**未读字段审计**（`deny_unknown_fields` + 访问位图报告"定义未读"）、未接线文件/字段、体积上限。参考 `18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`、`src/init.cpp:955-960`。
- 指纹：`data_hash = blake3(sorted(mod_id, path, file_hash))`；`content_hash = blake3(data_hash || sorted effect-relevant fields)`；`rule_hash = blake3(content_hash || sim_version || script_hashes || core_constants)`；`generator_fp` 单列。反例：`06-rim-rs` `defs_fingerprint` 只哈希 `defName`（改伤害/价格不告警）。
- 热重载三档：`Off` / `NewWorldOnly`（默认）/ `SafeFields`（显式 `#[hot]` 白名单，`ArcSwap<DataPack>` + `DataRevision += 1` 失效全部派生缓存 + `Fact::DataHotReloaded` + 多人广播新 `content_hash`）；schema 变更/增删定义/脚本字节码变化为 `RestartRequired`；回放中视为外部输入或禁用；**不承诺运行期卸载/替换代码模组**（`31-neomodloader:services/InstalledMod.cs:76-85`；泛型/async/闭包热修降级）。参考 `14-space-station-14:PrototypeManager.cs:341-350`。

### 4. 规则 DSL 与脚本层（I-01）

- `RuleDef{ id, on: Trigger, when: Condition, then: [Effect], priority, weight: Q12, cooldown, tags, source }`；`Trigger/Condition/Effect` 枚举、标签、参数域以 **`wb_data::dsl::atoms` 为单一真源（M-04）**，`RuleDef`、LLM 候选、编辑器/文档 schema 均由此派生（〔R0:C-03/CRATE-03〕）；`Chance(p)` 走 `stream(seed, SystemId::PLANNING, subject, tick, salt_tag)`（规则/效用求值在阶段 4 `PLANNING`〔R0:C-02/SYS-0030〕，确定性）；**I-02 B0**：权重/效用/参数系数由离线工具调优后固化为可读 RON 表（`wb_data` 的 `weights.ron`，5–32 维线性权重），运行时纯 Rust 确定性求值并可输出可解释"理由"，无新 crate；B1/C deferred、D rejected（〔R0:R0-DEC-12〕）；`Derived` 模板在加载期展开为扁平 `CompiledRule` 数组；同事件多规则按 `priority` 降序、`(rule_id, subject_id, target_id)` 升序稳定排序；规则只发 `Effect`，不直接写世界；与 LLM 合法动作清单同源（`research-content-creature-rules.md` §3；`13-widelands` `ProductionProgram` 的"数据解析为强类型动作"思想）。
- **I-01 裁决**：方案 B adopted（数据 DSL + Mod overlay + `wb_api` 中 `Observation/Intent/HookHost` 等纯类型与 H01–H19 订阅点预留）；C-lite deferred（`wb_script` 保留名、不创建、不公开 ABI、不承诺兼容；重访需同时满足：P1 闭环稳定且 DSL schema v1 冻结、出现 ≥5 个 DSL 无法表达的真实用例、`prototype/script-bench` 已实测 EV-P25–P28（`[原型未迁移]`；0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`）且确定性可验证、有 6–9 人周独立排期）；D 后置（8–16 人周起）；**WASM 脚本化 Mod 运行时 deferred**：P3 若重访通过，默认 `wasmi`，`wasmtime` 仅作离线评估/基准工具（〔R0:C-03/CRATE-06〕〔R0:C-02/SYS-0004〕〔R0:C-04/BUD-SCRIPT〕〔R0:C-04/GATE-13〕〔R0:R0-DEC-03〕）。
- **五条硬约束（C-04 冻结）**：脚本只扩展四类（条件纯函数/权重数据/事务内可回滚 Effect/元数据注册）；不进每 tick 核心循环；不改世界、不持实体引用；只读快照 + 派生 RNG + 限时限调用沙箱 + 降级；VM 选型只做离线评估。

### 5. Mod 启用、钩子与治理

- `mod.ron` 带 `id/version/api_version/game_version/data_schema/save_schema/depends[{id,range}]/optional_depends/load_after/incompatible_with/trust/signature`；已启用 Mod pin、依赖图与 `SystemId` 分配表（0x8000–0xFFFF，按 `(topo_layer, mod_id)`）入段 17 `mods`（未知/禁用 pin 保留；〔R0:C-03/SAVE-17〕）；三色 DFS + 语义化版本区间校验 + Kahn 分层 + Commit/Rollback（修改前抓快照）；阶段栅栏"全部 content → 全部 hooks → 全部 runtime，全部 Init 先于全部 PostInit"；新安装默认禁用 + 首次安全确认（`31-neomodloader:ModEnablePlan.cs:5-20`、`ModDepenSolveService.cs:84-109,144-172`、`ModDownloadService.cs:204-226`；NML 无版本约束，须自研补）。
- 单注入点 `HookDispatch`：处理器按 `(phase_rank, priority, mod_load_rank, handler_id)` 排序；注册后 freeze，热重载整表 `ArcSwap` 替换；`&WorldView` 只读视图 + `CommandOutbox` 出箱；每处理器 `fuel`（默认约 2 ms 等效）、`catch_unwind` 隔离、`Fact::ModFault`/`ModBudgetExceeded` 每 Mod 每 tick 限 1 条；并行阶段不派可写钩子。H01–H19 订阅点覆盖内容注册/校验、生成阶段、tick/阶段边界、命令收/应用、地形前后、实体生灭、物品转移、工单、政权/战争/条约/聚落/灾害、`Fact` 发布、存读档、UI、渲染覆盖、Mod 通道、叙事前后、能力查询（`research-multiplayer-mod-llm.md` §3.4；`14-space-station-14:EntityEventBus.Directed.cs:533-570`；`w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`）。
- `wb_api` 四件套（类型以〔R0:C-03/TYPE-01…34〕为准）：`Command{seq, commit_tick, issuer, kind}` + `CommandBatch{head: BatchHeader{world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash}, commit_tick, cmds}`（`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}`，`CommandKind` 不复制来源；TYPE-15/16）；`WorldView`（TYPE-03，只读、分页、稳定 ID 序；`ViewSource` TYPE-02）；`Fact{id, tick, kind, subjects, place, source, caused_by, is_major}`；`SaveSectionProvider`（TYPE-20）/`SnapshotSource`（TYPE-18）；`capabilities` + `AssetRegistry<T>`（固定原语 `apply_power/spawn/paint_tile` + `list_*`）；`PauseSources` 与 `PerfCounter`。
- 段 20 `mod_data`：`BTreeMap<ModId, ModData{schema_version, state}>`；未知命名空间保留，写只经 `save.before/load.after`，仅登记为"影响模拟"的键经注册槽进 `world_hash`，展示类不进（〔R0:C-03/SAVE-20〕）；全部进 `file_hash`；禁宿主 `custom_data` 当权威、禁无版本旁路。
- 资源覆盖 VFS（base→依赖→Mod，记录来源）、配置默认值单一源 + 宽松转换/夹取 + 原子保存、本地化扁平键缺键告警、素材/许可台账（`art_manifest.json`+`CREDITS.csv`+`LICENSES/`，外部素材 100% 登记；商业游戏素材禁提取/描摹/重绘；AI 辅助产物须限色重绘并登记 `ai_assisted`）。
- 生态治理（P3）：串行下载队列 + 超时/失败退订、目录分页上限、信任分级、AI 内容披露、多人 `mod_policy`。

**锚点**：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（〔R0:C-03/CRATE-03/06/07〕〔R0:C-03/TYPE-15/19〕〔R0:C-03/SAVE-17/19/20〕〔R0:§3.1.1〕〔R0:R0-DEC-03/04/12〕）；`synthesis/themes/13-data-driven-modding-reverse.md` §C1–C16、F1–F6、P1–P8；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`；`synthesis/CONFLICT_ADJUDICATION.md` C-04/D-09/§E；`synthesis/blueprint/research-content-creature-rules.md` §2.3–2.6、§3；`synthesis/blueprint/research-multiplayer-mod-llm.md` §3；`18-cataclysm-dda:src/generic_factory.h:245-286`、`flexbuffer_json.cpp:249-288`；`14-space-station-14:Content.YAMLLinter/Program.cs:81-108`、`EntityPrototype.cs:140-157`；`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`；`31-neomodloader:services/InstalledMod.cs:76-85`、`ModEnablePlan.cs:5-20`；`12-mindustry:annotations/.../EntityIO.java:47-123`；`w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`。

**适用边界**：纯数据 Mod 与闭集规则 DSL 覆盖首版 80% 需求；需要任意逻辑的扩展在 DSL 表达力不足且满足 I-01 重访条件前一律不做；WASM（P3）只作可选评估；多人严格房要求所有端 `content_hash`/`rule_hash` 一致。存档/回放耦合见 [存档/回放/外部输入契约](2026-12-17-vol-06-save-replay-external-input.md)。

## Alternatives considered

**备选 1：闭集规则 DSL 之外直接上 Lua/运行时 C#/Harmony/私有反射（NeoModLoader/Porcupine 路线）。** 最强论据：表达力最强、在闭源 WorldBox 上几乎做出了完整扩展面（清单/依赖/资源覆盖/UI/本地化/配置/Workshop，`31-neomodloader` 约 283 文件 31 MB）；Porcupine 的 MoonSharp Lua + Mono.CSharp 运行时编译与 `oxygen_generator` 零 C# 家具也证明组件+脚本可行；Mindustry 的 Rhino JS 逻辑块 VM 证明按方块计费的 VM 可行。否定理由：① 无沙箱/任意代码执行、宿主一更新私有成员改名即碎；② 不能卸载、热替换引用失效、静态状态与闭包不可序列化；③ 规则结果不可哈希、不可回放；④ I-01 裁决在 C-04 约束下与数据 DSL 能力重叠且预算（脚本硬上限 0.4 ms）紧张；故拒绝为自研主路径，闭源宿主路线仅作移植期观测/兼容参考。

**备选 2：直接上 WASM 沙箱脚本（Veloren 式 WIT component / wasmtime fuel）。** 最强论据：可保证确定性（整数/定点、fuel、禁 WASI fs/net/env、模块哈希进 `rule_hash`）、多语言作者、安全边界清晰；`16-veloren:common/state/src/plugin/module.rs:33-41` 已有先例，作者也建议"等核心 API 稳定后再上"。否定理由：核心 API/schema 尚未冻结；工具链/状态导出导入/ABI 治理成本高；I-01 将其列为重访条件之一（`prototype/script-bench` 已实测 EV-P25–P28、`[原型未迁移]`，当前 `BUD-SCRIPT=0`）；故保留为 P3 可选评估，不建 crate、不公开 ABI。

**备选 3：YAML/JSON 文本 + 整份覆盖 + 宽松校验（SS14/CDDA 的加载侧形态）。** 最强论据：SS14 用 YAML 多父继承 + partial 覆盖支撑 11,537 原型并有 YAMLLinter 全量校验；CDDA 用 JSON + `generic_factory` 延迟继承 + 未读字段审计支撑长期演进；DwarfCorp 用 424 个 JSON 内容库 + Mod 优先覆盖。否定理由：① 本作是 Rust/Bevy，`serde` 对 RON 一对一、枚举变体与 `deny_unknown_fields` 更直接；② 宽松默认与"失败仍注册"是项目群高频坑（Porcupine、Gaia Maker、Rim-rs）；③ 只抄其"延迟继承 + 统一工厂 + 未读审计 + partial 思想"，不抄 YAML/宽容默认；故 RON 主格式、严格默认、`--mods.lax` 仅作作者调试档且禁入严格房。

**备选 4：允许 Mod 状态放宿主 `custom_data`/旁路文件，减少段表改动。** 最强论据：NeoModLoader `SerializedCustomData{ModId, DataVersion, Data}` 简单省事；DFHack 旁路 `dfhack-*.dat` 不改原生存档；不改 12 章的段表即可上线。否定理由：`33-zhulu-rebuild` 旧版把竖线串塞进宿主 `custom_data` 导致天命消失/串档，最终改为快照 v5 权威而 `custom_data` 只做 `world_id` 校验；DFHack 旁路无版本；宿主读档时序不可控、无分区校验、跨存档污染；故固定段 20 `mod_data` 并纳入 WBSV 分段哈希与 file_hash。

**备选 5：多父"后者覆盖前者"与列表自动合并（部分研究稿的写法）。** 最强论据：分形分叉时"子定义覆盖父"符合直觉；列表合并对"给父定义加一项"最方便。否定理由：SS14 官方规范与实测是"首父优先、列表整体替换、不能删父组件"；列表自动合并是 Mod 冲突头号来源（WBMP JSON merge 误用致列表翻倍）；故取首父优先 + 列表整体替换 + 显式 Patch（Append/Remove）。此点已列为第 06 册 O-06-2，待主进程最终确认。

## Consequences

- **收益**：① 内容/规则可完整校验、完整哈希、可回放、可热重载（白名单）与可解释（字段来源链）；② 新玩法的 80% 通过数据 + 闭集 DSL 完成，不需要改引擎或 VM；③ Mod 失败可隔离、可回滚、可保留未知数据，不破坏确定性；④ 避免闭源宿主 31/32/33/34 的反射/补丁代价（无版本约束、不能卸载、字符串签名空枪、只关 AI 不够）；⑤ LLM 候选与 Mod 规则共享同一动作 schema，防止枚举漂移。
- **代价与已知上限**：① 闭集 DSL 表达力有限，新增动作/条件/谓词需改 Rust 枚举并升 `api_version`；② 继承/Patch 规范与 provenance 日志增加加载期内存与实现量；③ 严格校验与未读审计会让旧/手写数据频繁报错，需要 `--mods.lax` 与迁移表配合；④ 不承诺运行期卸载/热替换代码；⑤ 未知 `mod_data` 原样保留会使存档略膨胀；⑥ WASM/C-lite 的任意逻辑需求在重访前一律拒答（`wb_script` 保留不建）；⑦ 素材管线与许可台账需要额外 CI 与人工审查；⑧ I-03 P2/P3（lint/CSV/AST 迁移/SafeFields 离线原型/可视化编辑器）后置，短期只能靠 CLI 与手工校验。
- **重访信号**：① 出现 ≥5 个 DSL 无法表达的具体用例且 `prototype/script-bench` 达标 → 评估 C-lite（WASM，默认 `wasmi`、`wasmtime` 仅离线评估）；② 核心 API/schema v1 冻结且社区要求多语言脚本 → 重评 WASM WIT 层；R0 契约（I-01/I-02/I-03 边界）变更时按 `[CONTRACT-CHANGE]` 同步本 Note 与第 06 册 §5/§6；③ 多父继承/列表语义在实际 Mod 中出现误用 → 用数据修正规范并加 lint；④ 加载时间 > 2 s 或 `mod lint` 超 CI 预算 → 引入延迟解析缓存/并行校验（保持结果顺序确定）；⑤ 出现 `mod_data` 损坏连坐或未知数据丢失事故 → 加强分区隔离与往返测试；⑥ 若未来决定支持"可卸载/脚本竞技场"（I-01 D），必须单独立项、独立外围模式，不改核心模拟与 `world_hash`。
