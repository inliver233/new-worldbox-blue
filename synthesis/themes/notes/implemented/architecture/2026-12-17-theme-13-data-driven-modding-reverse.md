# Agent Note: 专题 13 推荐技术路线：RON 强类型原型库 + 加载期校验 + 内建钩子/命令扩展面

Status: implemented

## Problem

《新世界盒》锁定 Rust 模拟内核 + Bevy 视图 + 数据驱动内容，并希望像 WorldBox 一样形成内容/模组生态。项目群在“数据驱动、Mod 架构与逆向 API”上给出多条互斥路线（`CONFLICT_PRESCAN.md` G09/G20/G21；本专题 F1–F6）：数据载体有 YAML（14）、JSON（18/12/10）、Lua（13/10/11）、文本 DSL（07）、RON（17/16/02）；脚本有数据 DSL、WASM（16）、受限 Lua、运行时 C#/Harmony（31/10/11/08）；校验有“严格门禁 + 未读字段审计”（14/18/36/07/27/33）与“宽松默认 + 静默忽略”（02/10/w01）；Mod 状态有自有快照分区（33/12）与宿主 `custom_data`/旁路文件（31/35/08）；扩展方式有内建扩展点与被迫反射/补丁（31/32/33/34/35）。若不在 M0–M1 定下契约，后续内容增长与模组接入会导致大规模重构，或重蹈 WorldBox“无扩展点→publicized 程序集 + Harmony + 私有成员”的覆辙（`31-neomodloader:services/InstalledMod.cs:76-85` 明言无法卸载；`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16` 记录字符串类型名补丁使 5 个守卫空枪、人口 3000→300）。

## Decision

**首版（M0–M2）采用：RON 强类型原型库（阶段 0–5 加载管线）+ 显式继承/补丁语义（**多父 last-wins**，M-08-3；同层同字段冲突报诊断；`PatchOp` 专指 `wb_mod` 闭集补丁操作，M-08-6）+ 加载期强校验与未读字段审计 + 内建命令/只读视图/事实流/钩子注册表 + 事务式启用计划 + `mod_data` 存档段（对齐 `CONTRACTS-R0` v0.3 现行 SAVE 表〔R0:C-03/SAVE-20〕，段 0–22，段号不写死）；行为用闭集规则 DSL（规则原子以 `wb_data::dsl::atoms` 为单一真源，M-04）；`FreqSpec` v0.3 增 `sym`/`enabled`（`freq.ron` `version: 3`；`EVO`/`INTEGRATE` 显式 `false`），Mod 系统经 `MOD(id)` `0x8000–0xFFFF` 在 `freq.ron` overlay 登记（〔R0:C-02/SYS-8000、C-02/FREQ〕）；P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子），WASM/脚本化 mod 运行时为 deferred（远期可选，不在蓝图书范围，不建 `wb_script`、不公开 ABI；重访触发条件：P2 完成后有明确性能/安全需求实测），Lua/运行时 C#/Harmony/私有成员反射不进入主路径。** 具体如下：

1. **格式与继承**：RON 为主格式（`serde` 一对一、枚举变体、`deny_unknown_fields`），TOML/JSON 仅作导出（图鉴/Web/LLM 工具）。原型继承 = 单父默认 + 多父显式顺序（**last-wins**：按拓扑/声明序后声明父覆盖前父，同层同字段冲突报诊断，M-08-3；SS14「首父优先」仅作对照、标 superseded）、列表整体替换、`abstract` 不可实例化；下游修改用闭集 Patch：`Replace/Merge/Append/Prepend/Remove/Relative/When`（`PatchOp` 仅指 `wb_mod` 闭集操作，M-08-6），每字段记录最终来源。依据：`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`、`15-ss14-docs:src/en/ss14-by-example/yaml-inheritance-guide.md:116-293`、`06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-70`。
2. **加载管线**：stage 0 Register（只登记 id）→ 1 Load（`inherit` 解析、未知基进 `deferred`、整轮无进展判环）→ 2 Patch（Mod 拓扑序 + 文件字典序 + 声明序）→ 3 Interactions（对他人内容的交互补丁最后应用）→ 4 Finalize（ID 唯一/继承环/引用可达/范围单位/科技 DAG 无环/关系对称/未读字段/schema 版本，失败默认阻止启动并给 `(mod_id,file,path,期望/实际)`，`--mods.lax` 降级为告警且禁入多人严格房）→ 5 Hash/Publish（`data_hash`、`rule_hash`，冻结为不可变 `DataPack`）。依据：`18-cataclysm-dda:src/generic_factory.h:245-286`、`18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`、`14-space-station-14:Content.YAMLLinter/Program.cs:81-108`。
3. **稳定 ID 与哈希**：`DefId=(mod_id,local_id)`，实例/存档/UI/缓存只存 `AssetId`；`content_hash` 进握手，`rule_hash` 含模拟版本/核心常量（脚本层 deferred，重访时再加模块字节码哈希）；`DataRevision` 集中失效派生缓存。依据：`w06-modloader-wiki:Mod进阶教程8-模组重载.md:21`（实例直引原型致热替换失效）、`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-80`。
4. **内建扩展面**：`Command{seq,tick,issuer,kind}`（Mod/LLM/网络均为不同 `Issuer`）+ 只读分页 `WorldView` + 结构化 `Fact{id,tick,kind,subjects,place,source,caused_by}` + `HookDispatch`（单注入点、排序 `(phase_rank,priority,mod_load_rank,handler_id)`、fuel 预算、panic 隔离、注册冻结）+ `AssetRegistry`/`capabilities`。首版钩子点只建 10–12 个（内容注册、刻/阶段边界、命令、地形前后变更、实体生灭、事实发布、存读档边界、能力查询）。依据：`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72`、`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533-570`、`w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`。
5. **模组清单与启用**：`mod.ron` 含 `id/version/api_version/data_schema/save_schema/game_version/depends[{id,range}]/optional_depends/load_after`；事务式启用计划（抓快照→三色 DFS + Kahn 分层按 UID 排序→全部 Init 先于全部 PostInit→Commit，任一失败按快照 Rollback）；热重载三档 `Off/NewWorldOnly(默认)/SafeFields(#[hot] 白名单)`；不承诺运行期卸载代码模组（下次启动生效）。依据：`31-neomodloader:services/ModEnablePlan.cs:5-20`、`31-neomodloader:services/ModDepenSolveService.cs:84-109,144-172`、`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.cs:341-350`。
6. **存档内 Mod 数据**：对齐 `CONTRACTS-R0` v0.3 现行 SAVE 表〔R0:C-03/SAVE-20〕（段 0–22；段号以 R0 `C-03/SAVE-*` 表行为准，不写死数字）——`mod_data` 段：`BTreeMap<ModId, ModData{schema_version: u32, state: BTreeMap<String, Vec<u8>>}>`；未知命名空间原样保留；写只经 `save.before/load.after` 钩子；按 R0 表约束④ 不直接混入 `world_hash`、全部进入 `file_hash`，仅登记为“影响模拟”的键经注册槽进哈希；Mod pin/拓扑序/SystemId 分配表归 `mods` 行〔R0:C-03/SAVE-17〕、补丁来源与摘要归 `patches` 行〔R0:C-03/SAVE-19〕；禁止把宿主容器当复杂状态权威。依据：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:89-110`、`31-neomodloader:general/game/extensions/DataExtension.cs:18-40`。
7. **脚本边界（deferred）**：P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集 `ActionSpec` 规则 DSL（`when/do`，加载期解析为强类型 `Action` 向量，与 LLM 合法动作清单同源；I-01 B 方案）。WASM/脚本化 mod 运行时（WASM component、Rhai/Luau 可选沙箱、`wb_script`）为 **deferred**：远期可选、不在蓝图书范围；不建 `wb_script` crate、不公开 ABI；`wb_api` 仅做 `AgentFacts/Observation/Intent/Effect` 与 H01–H19 端口的类型/文档级预留。重访触发条件：P2 完成后有明确性能/安全需求实测，且满足 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 四项条件；若重访须遵守 C-04 五条硬约束；若 P3 可选 WASM mod 运行时启用，按 `SHARED_CONTEXT.md` §9 M-05 以 wasmi 为确定性默认后端、wasmtime 仅离线/竞技场加速、Rhai 仅点缀（≤~20 次/tick）；**`BUD-SCRIPT` 当前为 0，若 P3 重访通过按 M-05 条件预留 ≤0.4 ms，不进 13/23 主线预算**（〔R0:C-04/BUD-SCRIPT〕、〔R0:C-04/GATE-13〕）。原查证依据保留作重访草案：`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1255`、`12-mindustry:core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48`、`16-veloren:common/state/src/plugin/module.rs:33-41`、`35-dfhack:library/LuaTools.cpp:1934-1945`；`prototype/script-bench`（`synthesis/blueprint/prototype-results.md` §script-bench，2026-12-17）已测 wasmi ≈0.42 µs、wasmtime ≈0.13 µs、Rhai ≈16–18 µs/调用，作为重访证据归档。不做运行时 C#/Harmony/私有成员反射。
8. **分发治理（P3）**：新下载默认禁用 + 首次安全确认；主线程串行下载队列（分页上限、超时、失败退订）；信任分级（Verified/Unverified）；AI 内容披露；依赖带版本范围。依据：`31-neomodloader:services/ModDownloadService.cs:204-226`、`31-neomodloader:services/WorkshopCatalog.cs:27-48`。

**适用边界**：适用于单机与“单权威主机”多人、有模组生态诉求、要求确定/回放/可移植的《新世界盒》。不适用于：需要闭源宿主上任意改写的场景（只能用补丁/反射，见备选 1）；需要高频任意逻辑且接受非确定/无沙箱的场景（脚本层 deferred，见第 7 条与备选 2）；“只有数据、没有生态”的一次性原型可裁剪到 M1–M3。

## Alternatives considered

**备选 1：沿用闭源宿主的“补丁/反射 + 运行时编译”路线（NML/Harmony/Roslyn，出题：31/32/33/34/10/11/08）。**
最强论据：这是唯一在“不能改宿主源码”的真实约束下跑通的路线——NML 以 283 文件、约 31 MB 在闭源 WorldBox 上做出清单、依赖、资源覆盖、本地化、UI、配置、Workshop 全套能力（`31-neomodloader:REPORT.md:413-463`）；MCP 只用纯反射 + Unity `PlayerLoop` 就提供 29 个 AI 工具（`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:94-116`）；协同层用约 51–94 处 Harmony 拦截实现联机（34）；逐鹿用 36 项补丁登记 + 回查让大型玩法 Mod 可治理（33）。否定理由：① 无 ABI 契约——宿主私有成员改名即静默失效，`31` 自己承认“publicized 私有成员只适合不可改宿主的移植期”；② 不可卸载、热更受限（仅方法体级、泛型/async/闭包降级，`31:services/InstalledMod.cs:76-85`）；③ 解析/签名错误静默失败，逐鹿的事故注释显示一次字符串类型名失误就让守卫全空枪、人口 3000→300（`33:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）；④ 运行时 C# 编译无沙箱（10/11/08），下载即执行等于任意代码执行；⑤ 自研可改源码，没有理由把私有实现当 API。故仅作为“若必须寄生闭源宿主”的移植期手段，并在自研中反向内建其能力（命令/只读视图/事实流/钩子/能力自省）。

**备选 2：全部走脚本运行时（MoonSharp Lua + Mono.CSharp 运行时编译，或 Rhino JS + 逻辑块 VM；出题：10/11/13/12/16）。裁决：不采纳——脚本层 deferred（I-01 verdict：B adopted、C-lite/D deferred）。**
最强论据：扩展性最强，模组作者可写任意逻辑而无需改引擎——Porcupine 用 `Furniture.lua` 与 XML `Action functionName=` 做气闸门/泵/库存事件（`10-project-porcupine` 深挖 §5.2）、C# 热脚本可 36 个静态方法直接操作 `World.Current`；Widelands 的 Lua 让 Add-on 用 `preload.lua/postload.lua` + `modify_unit` 在启动期改任意描述（`13-widelands:src/scripting/lua_root.cc:942-960`）；Mindustry 的逻辑块让玩家在游戏内编程（`12-mindustry:core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48`）；Veloren 的 WASM 已经给出可沙箱的组件模型（`16-veloren:common/state/src/plugin/module.rs:33-41`）。否定理由：① 热路径解释执行成本不可控（Porcupine 作者自警大量家具下 Lua 回调开销；Widelands 热点全部用 C++ `ProductionProgram` 解释、Lua 只做描述）；② 确定性/回放差：Lua 浮点、GC、`pairs` 顺序、`os.clock()` 真实时间都会进入规则（Porcupine 气闸冷却用 `os.clock()`；Widelands 的 `ticks()` 被注释提醒破坏同步；04 运行期用未种子化随机）；③ 无沙箱的运行时 C# 编译/反射允许任意代码执行（10/11/08/31），且运行时类型绑定存档（08 的 `$type`）在禁用模组后读档退化；④ 数据与脚本三种覆盖语义不一致（`10-project-porcupine:DEEP_DIVE_gas_temp_power_lua_part2.md:166-171`）。故把“任意逻辑”需求记为 deferred（WASM/沙箱脚本不在蓝图书范围，重访触发条件见第 7 条），蓝图阶段由闭集 DSL 覆盖 80% 需求。

**备选 3：宽松容错加载（缺失字段补默认、未知字段静默忽略，`serde(default)` 当兼容；出题：02/10/06/w01）。**
最强论据：对玩家手写的 define/存档分享友好，旧文件不会因新增字段/类型变化直接失败（w01 的 define 世界定义对旧版缺失字段以默认值补全）；实现成本最低（`02-gaia-maker` 直接 serde 默认即可）；小团队原型期不拖慢发布。否定理由：① 数据驱动把编译期错误挪到运行期，静默忽略会把拼写错误变成“字段声明不接线”（27 的 JobRole 门槛失效、33 的 `Offices.json`/`UiLayout.json` 零引用、Policy 覆盖丢字段）；② 失败仍注册（10 的 `PrototypeMap.LoadPrototype`）会生成半坏对象；③ `serde(default)`/`defs_fingerprint` 只哈希名称的兼容不是迁移（06），Mod/热更一上线即失效；④ `14/18/36/07/27/33` 证明严格门禁 + 未读字段审计 + CI lint 可以在规模化贡献下维持质量。故默认严格，仅对玩家手写 define 提供“补默认 + 告警”的宽松档且禁止进入多人严格房；宽松档必须可观测，不得空 catch。

**备选 4：宿主 `custom_data` / 旁路文件存 Mod 状态（出题：31/35/08）。**
最强论据：不改宿主存档格式、实现最短——NML 用 `SerializedCustomData{ModId,DataVersion,Data}` 嵌入 `BaseSystemData.custom_data_string`（`31:general/game/extensions/DataExtension.cs:18-40`）；DFHack 旁路写 `save/current/dfhack-*.dat` 并用负数伪 ID 扩展（35）；DwarfCorp 用 `TypeNameHandling.Auto` 让 mod 类型随存档走（08）。否定理由：① 读档时序不可靠——逐鹿旧版用 `custom_data` 曾致天命消失/串档，最终改为快照 v5 为唯一权威源（`33:Scripts/Persistence/ZhuluSaveCore.cs:89-110` 及 REPORT §12.1）；② 旁路文件无 schema 版本、跨存档易污染；③ 运行时类型名绑定模组程序集导致禁用/升级后读档退化；④ 模组状态散落宿主实体字段后 AI 改字段不受校验。故采用 `mod_data` 段（〔R0:C-03/SAVE-20〕）+ 未知保留 + 迁移钩子；旁路文件仅在不能改存档格式时保留且必须有版本。

## Consequences

**收益**
- 与已锁定技术栈（Rust + Bevy + RON 数据驱动）一致：一套 `wb_data` 管线同时服务加载、校验、导出（JSON/图鉴/LLM 工具）、存档与回放；`content_hash`/`rule_hash` 让单机、回放与多人握手共用同一比较。
- 从根上消除 WorldBox 式被迫反射：命令/只读视图/事实流/钩子/能力自省内建，Mod 不碰私有成员、不抢补丁；`31/32/33/34` 的四条路线只作为“若必须寄生闭源宿主”的参考。
- 生态可治理：事务式启用计划 + 失败回滚 + 依赖版本范围 + 新下载默认禁用 + 信任分级 + `mod_data` 分区，模组升级与卸载（下次启动生效）不再依赖“约定”。
- 成本可控：M0–M7 估算 26–40 人日即可落地主路线；P2 规则 DSL 6–10 人日再覆盖大部分玩法扩展；WASM/脚本化 mod 运行时 deferred（不在蓝图书范围），不阻塞主线。

**代价与已知上限**
- 严格校验与未读字段审计会增加作者负担（旧字段/动态字段需显式放行），CI 成本上升；对“玩家手写 define”需额外的 lax 档与告警通道。
- 闭集 DSL 表达力有限，新增动作/条件类型要改引擎；若重访脚本层（deferred）才有 WASM 确定性（libm 浮点、状态序列化、fuel 计量）与工具链成本。
- 不承诺运行期卸载/替换代码模组；`SafeFields` 热重载要求所有派生缓存按 `DataRevision` 正确失效，漏登记会“半新半旧”（14 的 `PrototypesReloadedEventArgs` 隐性契约即前车之鉴）。
- `mod_data` 的向前兼容由各模组自己负责迁移；未知命名空间保留会增加少量体积；多人严格模式对 `content_hash` 任何变化都拒绝。
- 继承/补丁的来源追踪增加每字段元数据与排错工具需求；Trait 规模大时需控制 `provenance_log` 体积。

**触发重访的信号**
- 模组数量 >20 或出现“同一字段被 3 个以上模组补丁” → 增加 Patch 冲突诊断 UI/来源浏览器，评估把 `interactions` 升级为独立阶段或显式互斥声明。
- P2 完成后出现明确性能/安全需求实测，且满足 I-01 verdict 四项条件（P1 稳定且数据 DSL schema v1 冻结；DSL 无法表达的 ≥5 个真实用例；`prototype/script-bench` 显示 0.2–0.4 ms/4 ms 内且确定/回放可验证；6–9 人周独立排期）→ 才评估 deferred 的 WASM/脚本化 mod 运行时（先单机、后联机校验 `rule_hash`）；此前不建 `wb_script` crate、不公开 ABI。
- `SafeFields` 热重载出现 2 次以上缓存未失效 bug → 收窄白名单或退回 `NewWorldOnly`，并强制缓存所有者登记。
- `content_hash` 握手在多人大厅频繁拒绝 → 评估“官方内容哈希白名单 + 未验证模组单独房间策略”，或把资产从规则哈希中拆出（数据/资产哈希分离）。
- 加载期校验误报率过高（>5% 的合法 Mod 被拒）→ 把个别规则降为告警（如 Locale 缺键、未读字段可选开启），但保留 ID 唯一/继承环/引用可达/类型不匹配为硬错误。
- 若未来必须兼容某个闭源格式或社区内容 → 启动 N5 结构 IDL 工作流（`36` 方法：`since`/`original-name`/符号表/CI 尺寸 diff），不把逆向代码放进主路径。
