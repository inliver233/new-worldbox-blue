# I-12 议题辩论记录：「Logic Swap / 可替换系统模块与隔离边界」——槽位 + 对象安全端口 + 模块清单 + A/B 三档验收（正反辩论与裁判结论）

> - 议题：I-12（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程复核；本记录与 D53 裁决方向一致，但补充两条基于 main 代码复核的新证据与四处口径修正）
> - 日期：2026-12-21｜角色：正方（支持采纳，最强论据）/ 反方（质疑与风险，最强论据）/ 中立裁判（逐条交锋与结论建议）
> - 主要依据：`synthesis/ideas/I-12-logic-swap/exploration.md`（下称“探索”，14,143 汉字 / 735 行，外部来源 W01–W24 共 24 条成功抓取 + 8 条失败诚实记录；建议 `adopted_B_staged`）；同目录 `verdict.md`（D53，`adopted_partial`，辩论落盘后原位归档为决策依据）；`notes/implemented/architecture/2026-12-21-logic-swap.md`（探索基线笔记）与 `2026-12-21-logic-swap-verdict-d53.md`（D53 裁决笔记）；`synthesis/blueprint/V1_SCOPE_PLAN.md`（V1 142 条 / 8 Epic、V1-P14、§4.1 十三刀、§4.2 CUT、§4.3 Ideas 门控、§5.1 R1/R4、D48）；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（§6.1 NFR-03/07/20/23/25/40、§6.2 ARCH、D53 注记）；`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`（G5 `:50`、§9 替换演练 `:128-134`）；`synthesis/blueprint/CONTRACTS-R0.md`（v0.3.2 权威，§3.1/§4.2/§4.2.4/§8.5）；`synthesis/qa/impl-review-v0-T6a-powerruntime-borrow-SUMMARY.md`；`workspace/state/directives.csv`（D26/D38/D40/D44/D48/D49/D52/D53）；`synthesis/ideas/I-10-art-pack-swap/debate.md`（同批格式先例）。
> - 代码口径（`E:/新worldbox项目调查/game`，只读复核 2026-12-21，**一律以 `git show main:` 即 main `01bda43` 为准**；复核时工作区存在在飞合并的未合并状态 `host.rs`/`ports.rs` 为 `UU`，本辩论不读工作区、不改工作区）：`crates/wb_sim/src/session/systems.rs:75-165`（`SimSystem`）、`:756-760`（`sort_systems`）；`session/host.rs:544,702`（`PowerSystem::new(…PowerRegistry::builtin())`）、`:951-956`（`system_state_hash`）、`:961-969`（`powers_state(_mut)`）、`:981-991`（`register_system`）、`:993-1002`（`remove_system`）、`:1192-1222`（`compute_state_hash`）、`:1235`（`save_bytes`）、`:1279`（`restore_from_bytes`）；`session/v0_save.rs:133-152`（`canon_world_hash`）、`:154`（`write_v0_sections`）、`:498-508`（`encode_sim_systems`）、`:524-595`（`decode_sim_systems`，`:590` `_ => Err(E-SAVE-SIM-SYSTEM-UNKNOWN)`）、`:936/952`（`restore_from_loaded(_unverified)`）；`session/ports.rs:58-69`（`system_as(_mut)`）、`:72-106`（`econ_state`/`life_state`/`ai_state`/`story_state`/`poli_world`/`weather`/`hazards`）、`:345-358`（`restore_session` 走分段路径）；`wb_sim/src/powers/registry.rs:1501-1504`（`PowerEntry`）、`:1522-1552`（`builtin()` 的 `match meta.id`）、`:1574-1576`（`handler()`）、`:1616-1624`（`set_meta`）、`:1629-1663`（`from_wb_data_defs`）；`wb_sim/src/powers/runtime.rs:467-469`（`registry_mut`）、`:377-388`（`new_for_session`）；`wb_sim/src/powers/system.rs:25,27`（`"powers"` / `order=50`）、`:69-88`（`impl SimSystem for PowerSystem`）；`wb_api/src/power.rs:798-814`（`PowerHandler::{preview, resolve}`，只读）；`wb_api/src/save/seg.rs:165,167`（`SUB_16G_FAUNA=7`/`SUB_16H_POWERS=8`）；`wb_sim/src/fauna/system.rs:119-160`（`impl SimSystem for FaunaSystem`）、`fauna/habitat.rs:36`（`FaunaHabitat`）；`wb_sim/src/wx/weather.rs:1740,1795`、`wx/hazard.rs:431,1802`（`WeatherSink`/`HazardSink`/`step_*`）；`wb_sim/src/path_bridge.rs:41`（`plan_path`）；`wb_api/src/path.rs:1-18`（`PassGrid` 已上移 `wb_api::path`）；`wb_headless/src/sim_save.rs:75-87,94-136`（`save_session_bytes`/`load_session_bytes` 走 WSIM 重放路径）；`wb_headless/src/cli.rs:76-77,118`（`--dual`；子命令 scenario/bench/longrun/version/list，无 `ab`、无 `--module`）。
> - 口径：只使用有来源锚点的论据；推断/归纳/估算/待验证分别标 `[推断]`/`[归纳]`/`[估算]`/`[待验证]`；探索与 D53 里的工期数字均为 `[估算]`，不得当作验收阈值；外部先例只作制度比较。本子进程只写本文件与一篇 Agent Note，不改 `verdict.md`、不改代码与状态文件、不 git commit。

---

## 0. 裁判速览

### 0.1 一句话建议裁决

**建议主进程：`adopted_partial`（部分采纳，按 V0 / V1 / V2 分层；与 D53 一致，但用两条新代码证据收紧边界）——V0 只做「最薄可替换演练」：`PowerRegistry::replace_handler`（+ 一个 `wb_sim` 测试证明替换 handler 不改内核即生效）+ 同 seed/同命令的新会话 A/B 对照（比 `system_state_hash("powers")` + 回执序列 + 地形摘要 + `world_hash`）+ `SimSystem::impl_id()`/`SimSession::module_manifest()` 最小接口（若成本低）；V1 首批端口从 4 个收窄为「3 + 1 触发式」：`DecisionPolicy`（AI）、`WeatherModel`（天气/灾害）、`FaunaModel`（动物生态）三个有真实生产调用方的端口必做，`PathPlanner` 改为「寻路接入 `SimSystem` 时触发」（main 上它今天没有生产调用方）；`wb_headless ab` + `ModuleManifest` 读档校验（必须同时覆盖 V0-T2 的分段恢复路径与 WSIM 重放路径）；V2 门控运行期热切换 / dylib / WASM / 经济·政治·生命端口；明确驳回 `ModuleManifest`/`impl_id` 进 `world_hash`、`wb_mod` 加载代码、复活 `wb_script`、`world_hash` 单指标充当 T0。**

### 0.2 三方立场与最锋利论据

**正方（Pro：方向成立，且已有一半骨架）**

1. **直接落地 D38/D40 的用户原话**：D38 要求「模块边界 / 接口 trait / 适配层 / 内容与表现解耦、方便替换更新」，D40 要求「任一局部被审出问题可快速敏捷替换修改」（`directives.csv:39,41`）；用户原话「更强的模型来审核时，万一哪一块做得不好，只要把那一块改掉就好了……或者哪一个逻辑不好，可以把这一块相对隔离出来」（探索 §1.1）。现状离这句话只差「收口」：`SimSession` 已是 `Vec<Box<dyn SimSystem>>` 按 `(phase, order, name)` 全序装配（`systems.rs:75-165,756-760`），`PowerHandler` 已是只读 trait（`wb_api/src/power.rs:798-814`），`PowerRuntime` 已暴露 `registry_mut()`（`runtime.rs:467`）——V0 的 `replace_handler` 是「只加不改」的小步，默认 `builtin()` 行为零变化。
2. **「替换」在今天已经会静默坏掉，这不是假想问题**：`canon_world_hash` 用 `life_state()` / `story_state()` 的具体类型下钻取 `roster_bytes`/`facts_bytes`，取不到就回退为空（`v0_save.rs:133-152`）；`decode_sim_systems` 以 `match name` 硬编码内置构造器，未知系统名直接 `Err(E-SAVE-SIM-SYSTEM-UNKNOWN)`（`v0_save.rs:524-595`）；`system_as::<T>()` 对被替换槽位返回 `None`（`ports.rs:58-106`）；`PowerRegistry::builtin()` 以 `match meta.id` 硬编码 12 个 handler（`registry.rs:1522-1552`），T6a 审校摘要的 P2 也点名「硬编码 `PowerRegistry::builtin()`（未接 `ContentBundle`/`from_wb_data_defs`）」。**没有槽位合同与 `ModuleManifest` 前置校验，任何「替换」都会在读档、哈希或宿主访问器处静默退化或直接报错**——这正是 Logic Swap 要修的东西。
3. **A/B 差分验证在模拟游戏里可做到「游戏级确定性」**：内核已有 DetL1、`--dual` 双实例逐 tick 对照（`cli.rs:76-77,118`）、`system_state_hash(name)`（`host.rs:951-956`）、`PartsHash` 七部件映射（`host.rs:1192-1222`）、`MetricsReport` 与观察台。把验收立成 T0（合同等价，逐字节）/ T1（不变量 + 行为指标阈值）/ T2（预算与零分配）三档，再配 Mutant（确定性/语义/预算三种故意错的实现必须被抓出），就把「换一块有没有换坏」变成可回归门禁（探索 §6，W13–W19、W16）。
4. **风险隔离与差异面**：替换实现先过 T0（证明端口提取无损）再过 T1/T2（证明行为升级在界内），差异面 = 一个模块目录 + 一行注册；「被采纳的替代实现替换内置、不长期并存」（Fowler「用完删旧」，W23）避免双实现腐烂。V1-P14 与 HB-025 已要求「替换演练制度化」（`V1_SCOPE_PLAN.md:70,382`），逻辑侧目前没有任何演练样例（12 端口只覆盖 Session/View/Tick/Command/Content/Save/Renderer/Ui/Audio/Input/Chronicle/Asset）。

**反方（Con：方向可认，但探索版计划在 V0/V1 时点超载，且读档耦合比探索写的更深）**

1. **范围膨胀撞上 V0 不可玩 + V1 满载**：V0 `verify_v0` overall=FAIL、U40 八步闭环未通；V1 142 条（P0 67 / P1 62 / P2 13）+ 相关 open 30+ 条，§5.1 R1 把「范围膨胀/广度先行」列为高/高风险，D48 要求 V1 在 V0/M9 关闭后才执行。探索的 V0 含 `wb_headless scenario --module` + 报告字段（LS-T03）与演练记录（LS-T04），V1 含 4 端口 + `ab` 对比器 + 3 个 golden 场景 + Mutant×3 + 读档校验 + `V04-LS-01`，自估 V0 2–4 人日、V1 8–13 人日 `[估算]`——在已满的 V1 里再塞一条跨 `wb_api`/`wb_path`/`wb_sim`/`wb_headless` 的支线。
2. **端口抽象泄漏 / 过度设计（YAGNI）**：main 上 `path_bridge::plan_path` 只有测试与导出调用（`path_bridge.rs:41` 及 `lib.rs:131` 的 re-export，`wb_sim` 的 ai/life/poli/econ 都不调 `wb_path`），AI 走的是 `planning_phase_step`（`systems.rs:539-542`）——**给一个没有生产调用方的寻路算法造 `PathPlanner` 端口，切面只能猜**；`FaunaSystem` 默认不注册（靠 `register_system` 显式注册，`fauna/system.rs:16`）；`WeatherSystem` 已把写入口窄化为 `WeatherSink`/`HazardSink`（`weather.rs:1795`、`hazard.rs:431`），再包一层 `WeatherModel` trait 若只是「原样转调 `step_weather` + `step_hazards`」，收益只剩「未来可能换」——这是典型的为假设需求付费。每个端口还要配十条合同 + README + 3 Mutant + golden + bench，长期维护成本随端口数线性增长。
3. **性能与确定性风险不是一句「批量调用可忽略」能打发的**：`STG-4U ≤0.30 ms`、`STG-4P ≤0.50 ms`、天气子帽 ≤0.13 ms、`alloc_per_step.p95 == 0`（GATE-07）都是硬红线，批量虚调用开销探索自己标了 `[待验证]`（Q-12-06）；更危险的是「端口后面的状态与哈希口径」：`state_hash()` 由实现自由发挥会让等价重写过不了 T0，或诱使实现返回常量骗过 T0；`WeatherModel`/`FaunaModel` 的 `encode_state()` 进 16E 分段存档（`v0_save.rs:498-508`），替代实现的编码一旦变体，读档交叉校验（`restore_from_loaded` 内对 `life_opt`/`story_opt`/`econ_opt`/`wx_opt` 的下钻比对，`v0_save.rs:1047-1122`）就会失败。
4. **读档/回放耦合比探索写的更深（两条恢复路径 + 16E 白名单）**：探索写「`save_bytes` 为配置 + 命令日志重放型、读档重建内置再重放」，但 V0-T2 合入 main 后**同时存在两条恢复路径**：`wb_headless::sim_save::load_session_bytes` 走 `restore_from_bytes` 重放（`sim_save.rs:94-136`）；`SessionDriver::restore_session` 走 `restore_from_loaded` 分段不重放（`ports.rs:345-358`）。分段路径的 `decode_sim_systems` 只有 econ/life/poli/ai/story/weather 六个分支，其余名字（包括默认装配就会写出的 `"powers"`）一律 `E-SAVE-SIM-SYSTEM-UNKNOWN`（`v0_save.rs:590`）——替换实现的 `impl_id` 根本没有登记入口，`ModuleManifest` 校验与「按清单重建替代实现」的工厂是 V1 必做而非可选项，成本被探索低估。
5. **测试矩阵与版本成本**：每端口 T0/T1/T2 + Mutant×3 + 5 种子 + golden 场景 + bench，V1-P12 已有 20k tick×3 种子长跑与 32 项性能阈值；`wb_api` 新增 trait 走 `[CONTRACT-CHANGE]` 与 `WB_API_VERSION` 流程（D47 已把 `WB_API_VERSION` 提到 2），`ModuleManifest` 进存档 meta 要 R0 v0.4（`V04-LS-01`），16E 容器版本 `SIM_SYSTEMS_VERSION = 1` 若要携带 `impl_id` 还得升版本并兼容旧档——这些版本面成本在 V0/V1 时点都应推迟或只登记候选。
6. **团队实际需要多少端口**：D38 的「哪块不好换哪块」在源码可控的仓库里，**LS-L1（直接改文件 + 普通 PR + 审校）今天就能做，且零新概念**。真正需要端口的只有「想在同一构建里 A/B 两套实现、或想用清单证明读档没有静默退化」的场景。当前没有一条「真实重写需求清单」：经济/政治/生命没有，寻路没有调用方，天气/生态的「换模型」只是可能——先做 `replace_handler` 演练证明机制成立，再按真实重写需求逐个提端口，比一次性提 4 个更符合「合理最优」。

**中立裁判（最锋利的一句）**

> 两方不在同一个问题上交锋：正方证明了「替换机制今天已经半坏，收口成槽位合同 + 清单 + A/B 是 D38 的正确工程化」（**方向与必要性**），反方证明了「探索版把 V1 四端口与 V0 的 `--module`/报告字段当成既定事项，而其中 `PathPlanner` 在 main 上没有生产调用方、V0-T2 之后 `world_hash` 口径已变、16E 解码白名单与两条恢复路径让读档耦合更深」（**范围、切面与事实修正**）。结论不是全盘采纳也不是驳回，而是**「采纳方向、V0 只留最薄演练、V1 端口 3 + 1 触发式、T0 判据改用 `StateHash` 全量、读档校验必须覆盖两条路径」**。

**最锋利的正方论据（一行）**：`decode_sim_systems` 以 `match name` 硬编码内置构造器、`canon_world_hash` 靠具体类型下钻取 roster/facts、`PowerRegistry::builtin()` 用 `match meta.id` 硬编码 12 个 handler——不做槽位合同 + `ModuleManifest` 前置校验 + A/B，任何「换一块」都会在存档、哈希或宿主访问器处静默退化。

**最锋利的反方论据（一行）**：main 上 `PathPlanner` 没有生产调用方、`world_hash` 在 V0-T2 后已改为 WBH2（系统 `state_hash` 只进 `PartsHash`，探索的发现 A 与 T0 判据已过时）、16E 解码白名单还漏着 `"powers"`（默认会话分段读档会 `E-SAVE-SIM-SYSTEM-UNKNOWN`）——先把 V0 的 `replace_handler` 演练和 `impl_id`/`module_manifest` 最小接口做扎实，V1 只提 3 个有真实调用方的端口，`PathPlanner` 等寻路接线再提。

### 0.3 核心判断速览（供主进程复核）

| # | 判断 | 建议 |
|---:|---|---|
| 1 | 方向是否采纳 | **采纳（部分）**：Logic Swap 约定（槽位 + 对象安全端口 + 默认实现 + 替代实现 + `ModuleManifest` + A/B 三档）只认 LS-L1/L2/L3，不做运行期热切换 / dylib / WASM / `wb_mod` 代码 |
| 2 | V0 做什么 | **只做最薄演练**：`PowerRegistry::replace_handler`（+ 单测：替换/越界/旧 handler 归还/元数据不变/`builtin()` 零变化）+ 一个 `wb_sim` 测试证明替换 12 个示范神力之一不改内核即生效 + 同 seed/同命令的新会话 A/B 对照 + `SimSystem::impl_id()`/`SimSession::module_manifest()` 最小接口（若成本低）；**不做** `wb_headless --module`、报告字段、演练记录、读档 |
| 3 | V1 首批端口 | **3 + 1 触发式**：`DecisionPolicy`（AI）、`WeatherModel`（天气/灾害）、`FaunaModel`（动物生态）必做，默认实现包装内置、先过 T0；`PathPlanner` 改为「寻路接入 `SimSystem`（AI/移动真实调用 `wb_path`）时触发」；`StorySelector`/`EcologyModel` 归 V1b 可选 |
| 4 | V1 其余 | `wb_headless ab` 对比器（T0/T1/T2 verdict + 首处分歧定位）+ `ModuleManifest` 读档校验（覆盖分段与重放两条路径，不符 `ModuleMismatch` 拒绝）+ R0 v0.4 候选 `V04-LS-01`；归 V1-P14 / HB-025 门控，不新增 V1-P、不占 V1a |
| 5 | V2 门控 | 运行期同档热切换、dylib（`abi_stable`/`hot-lib-reloader`）、WASM（Extism/wasmi）、Mod 代码模块、经济/政治/生命/生成管线/调度端口、跨构建 DetL2；须新裁决 + R0 变更 |
| 6 | T0 判据修订 | V0-T2 后 `world_hash` = WBH2（地形 + roster + facts + clock），**不含** ai/weather/powers 的 `state_hash`；T0 必须比 `StateHash`（`tick + world_hash + parts`）全量 + 每槽位 `system_state_hash(name)` + 事件/回执序列 + `audit_violations == 0` + 双方 `--dual`；**禁止只比 `world_hash`** |
| 7 | 读档边界 | V0 替代实现仅用于新会话测试，不用于读档；V1 `ModuleManifest` 不符即拒（`ModuleMismatch`），不静默回退 builtin；`decode_sim_systems` 的内置白名单与 `canon_world_hash` 的 `life_state`/`story_state` 下钻是硬约束——V1 端口不碰 `life`/`story` 槽位，`StorySelector` 只读不进 `world_hash` |
| 8 | 不做 | `ModuleManifest`/`module_fingerprint`/`module_hash`/`impl_id` 进入 `world_hash`/`state_hash`/`PartsHash`/`content_hash`；逐个体 `decide(actor)` 虚调用；替代实现长期与 builtin 并存进发布包；复活 `wb_script`、`wb_mod` 加载代码、公开第三方 ABI |
| 9 | 与 D53 的关系 | 方向与结论一致（`adopted_partial`）；本辩论只补充两条新代码证据（`world_hash` 口径已变、16E 解码白名单与两条恢复路径）与一处范围收紧（`PathPlanner` 触发式），**不改写 D53**；若主进程认可，按重访信号走复核 |

### 0.4 探索报告需修正/收紧的五处口径

1. **发现 A 与 T0 判据过时（V0-T2 合入后）**：探索写「`compute_state_hash()` 对每个系统 `h.update(name); h.update_u64(sys.state_hash())` 混进 `world_hash`」（探索 §3.2 发现 A）。main `01bda43` 上 `compute_state_hash` 的 `world_hash` 已改为 `canon_world_hash()` = `compose_world_hash(map, b"sim", clock, roster_bytes, facts_bytes)`（`v0_save.rs:133-152`、`host.rs:1192-1222`），系统 `state_hash()` 只经 `part_digest(name, sh)` 进 `PartsHash`（映射 econ→items、life→roster、poli→realms、ai→jobs、story→events、weather→weather、fauna→elements）。后果：① 替换 `ai`/`weather`/`fauna` 可能**不改变 `world_hash`**，只改 `PartsHash` 与 `system_state_hash(name)`——T0 若只比 `world_hash@400` 会漏检；② 反过来，若替换 `life` 或 `story` 槽位，`canon_world_hash` 取不到 `life_state()`/`story_state()` 会回退空 roster/facts，`world_hash` 静默塌缩（更强理由把两者留 V2、V1 不碰）。
2. **`PathPlanner` 在 main 上没有生产调用方**：`path_bridge::plan_path` 只有测试与 re-export（`path_bridge.rs:41,109-172`、`lib.rs:131`），`wb_sim` 的 `ai`/`life`/`poli`/`econ` 不依赖 `wb_path`；`AiSystem::step` 只调 `planning_phase_step`（`systems.rs:539-542`）。V1 的寻路接线（`PathQueue`/流场）尚未落到 `SimSystem`，现在提端口切面只能猜 → 改「触发式」。
3. **读档已不是单一重放路径**：`sim_save::load_session_bytes` 走 `restore_from_bytes` 重放（`sim_save.rs:94-136`），`SessionDriver::restore_session` 走 `restore_from_loaded` 分段不重放（`ports.rs:345-358`、`v0_save.rs:936`）。分段路径 `decode_sim_systems` 只认 6 个内置名（`v0_save.rs:547-590`），`encode_sim_systems` 却写出 `sim.systems` 全部（`:498-508`）——main 上默认 `SimSession::new` 会推入 `PowerSystem`（`host.rs:544,702`），静态看其 `encode_state` 为空但名字 `"powers"` 不在解码白名单 → `restore_from_loaded` 会返回 `E-SAVE-SIM-SYSTEM-UNKNOWN`（**静态观察，未运行 `cargo test` 验证；在飞分支 `fix/content-balance-v0` `5ddeb61` 已在 `v0_save.rs:590-602` 补了 `"powers"` 分支，以空运行时重建**）。这说明：新增/替换一个槽位必须同步 16E 白名单或工厂，`ModuleManifest` 读档校验必须覆盖两条路径。
4. **V0 的 `--module` 与报告字段不应进 V0**：`wb_headless` 目前无 `--module`/`ab`（`cli.rs:76-77,118` 仅 `--dual`），探索把 LS-T03/LS-T04 放 V0 会把一个 `wb_sim` 内的低风险演练扩成跨 `wb_headless` 的功能改动 → 推到 V1 的 `ab` 一并做。
5. **V1 首批端口 4 → 3 + 1 触发式**：`DecisionPolicy`、`WeatherModel`、`FaunaModel` 有真实生产承载（`AiSystem`、`WeatherSystem` 默认注册；`FaunaSystem` 已实现 `SimSystem` 与 `encode_state_payload`，`fauna/system.rs:119-160`）；`PathPlanner` 触发式；`StorySelector`/`EcologyModel` 维持 V1b 可选。

---

## 1. 正方论证（最强论据）

### 1.1 对 D38/D40：把「哪一块不好只改哪一块」变成可执行合同

- D38 要求「模块边界 / 接口 trait / 适配层 / 内容与表现解耦、方便替换更新」，D40 要求「任一局部被审出问题可快速敏捷替换修改」（`directives.csv:39,41`）；NFR-07 把「可替换性」列为适配层要求（`GAME_DEV_REQUIREMENTS.md:869`），审校门禁要求检查可替换性。探索把用户原话翻译成四件事：一个模块一个槽位、同槽位可换实现、替换不牵动别人、换完能证明没坏事（探索 §1.1）。这四件事没有一件是「玩法膨胀」或「脚本引擎」，全是工程合同。
- 现状已有一半骨架：`SimSystem: Send` 已有 `name/phase/order/step/state_hash/encode_state/decode_state/快照投影/as_any/as_any_mut`（`systems.rs:75-165`），`SimSession` 提供 `register_system`（同名拒绝、重排、`rehash_now`）与 `remove_system`（`host.rs:981-1002`），`sort_systems` 按 `(phase, order, name)` 全序（`systems.rs:756-760`）。Logic Swap 不是新造插件系统，而是把「组合根 + 同名槽位 + `impl_id` + 清单指纹 + A/B 三档」这套约定补到既有注册表上——这是 D38 最便宜的一次兑现。

### 1.2 对更强模型审核后局部重写

- 探索的外部先例给出同构路径：Bevy `Plugin` 编译期装配 + `name()` 去重（W01/W02）、Unity Entities 启动发现 + 显式排序（W03）、Factorio 数据阶段/运行阶段分离（W04）、Fowler `BranchByAbstraction`/`ParallelChange`/`StranglerFig`（W20–W22）与「开关静态、用完删旧」（W23）。本项目的读者是「更强模型/后来维护者经审校合并进仓库的 Rust 实现」，不是不受信任的第三方——所以 LS-L1/L2/L3 足够，不需要 L4。
- 「替换实现与普通 PR 同门禁」并不削弱收益：差异面 = 一个模块目录 + 一行注册，审校记录可写清改动边界；先过 T0 证明端口提取无损，再写替代实现过 T1/T2 证明行为升级在界内（探索 §6.2 注）。对更强模型而言，这意味着它只需理解一个端口 trait 与十条合同，而不是整个 `SimSession`。

### 1.3 A/B 差分验证：游戏级的确定性对照

- 内核已有 `--dual` 双实例逐 tick 哈希对照（`cli.rs:76-77,118`）、`system_state_hash(name)`（`host.rs:951-956`）、`PartsHash` 七部件（`host.rs:1192-1222`）、`ReplaySim`、`MetricsReport`、`FirstDivergence` 与观察台。A/B 差分（W19）在这里不是统计检验，而是「同构建、同 seed、同命令序列、两种装配 → 逐检查点 `StateHash` 逐字节 + 事件/回执序列 + 指标向量 + 不变量」；FoundationDB `UNIT_TEST_SEED`、TigerBeetle VOPR 的「seed + commit 可复现」对应到本项目就是报告里写 `git_sha + module_fingerprint + seed + data_hash/rule_hash`（W13/W14）。
- 变异检验（W16「we check that the tests fail if things are changed」）把「测试能区分错误实现」变成硬门禁：每端口至少 3 个 Mutant（确定性/语义/预算）必须被 T0/T1/T2 抓出，否则该端口验收无效。

### 1.4 风险隔离：今天替换已经在读档与哈希处静默坏掉

- 反方说「LS-L1 今天就能做」——但 LS-L1 换掉一块后**没有任何机制能证明它没换坏**：没有装配点就跑不了新旧对照；读档走 `restore_from_bytes` 重建内置（`host.rs:1279`），或走分段路径被 `decode_sim_systems` 的白名单拒绝（`v0_save.rs:590`）；`canon_world_hash` 在 `life`/`story` 槽位被换后静默回退空 roster/facts（`v0_save.rs:133-152`）；宿主 `ai_state()`/`weather()` 在槽位被换后返回 `None`（`ports.rs:72-106`）。这些都是可复现、可测试的退化点——`ModuleManifest` 前置校验与「替换实现必须在读档路径被同样装配」正是针对它们的直接修复。
- `PowerHandler` 已只读（`wb_api/src/power.rs:798-814`，无 `apply(&mut World)`），`PowerRuntime` 有 `registry_mut()`（`runtime.rs:467`）——`replace_handler` 不需要改 `wb_api`、不需要改存档格式、不需要新 crate，是零 R0 改动的「只加不改」。这是 V0 最薄演练成本可控的证据。

### 1.5 与 V1-P14 / HB-025 制度衔接

- V1-P14 要求「新增 1 个神力（数据 + 注册）不改内核」与「12 端口替换演练」（`V1_SCOPE_PLAN.md:70`），HB-025 是「替换演练制度化」（`:382`）。逻辑侧目前零演练样例；V0 的神力 handler 演练 + V1 的 AI 决策演练正好把「逻辑槽位」补成第 13 类演练，沿用同一「演练 + 记录 + 验收」制度（ARCH 指南 §9 `:128-134`），不另起门户。

---

## 2. 反方论证（质疑与风险，最强论据）

### 2.1 范围膨胀：V0 不可玩、V1 满载

- V0 `verify_v0` overall=FAIL、U40 八步端到端未通（`CLAUDE.md` §五）；V1 142 条 + 相关 open 30+ 条，§5.1 R1 把「范围膨胀 / 广度先行」列为高/高风险（`V1_SCOPE_PLAN.md:570`），D48 要求 V1 在 V0/M9 关闭后执行。探索 V0 的 LS-T03（`wb_headless scenario --module` + 报告字段）会改 `wb_headless/src/{cli,report,runner,real_driver}.rs` 四处；V1 的 4 端口 + `ab` 对比器 + 3 个 golden 场景 + Mutant×3 + 读档校验 + `V04-LS-01`，自估 8–13 人日 `[估算]`，且跨 `wb_api`/`wb_path`/`wb_sim`/`wb_headless` 四个 crate——在 V0 未可玩时投这个，与 D40「真可玩优先」冲突。
- 更具体：探索把 `wb_headless --module` 与报告 `module_manifest` 放进 V0，等于让一个低风险演练去碰 `wb_headless` 的 CLI/报告 schema；D53 已把它推到 V1，辩论应明确支持这一收窄。

### 2.2 端口抽象泄漏 / 过度设计（YAGNI）

- **`PathPlanner` 没有生产调用方**：`wb_sim` 的 ai/life/poli/econ 不依赖 `wb_path`（grep 复核），`path_bridge::plan_path` 仅测试与 re-export（`path_bridge.rs:41,109-172`、`lib.rs:131`），`AiSystem::step` 只调 `planning_phase_step`（`systems.rs:539-542`）。为未接线的算法提端口，切面（`request/cancel/poll` 批量还是同步 `plan`？`PathWorkBudget` 配额多少？流场是否共享？）只能凭探索草案猜；V1 寻路真正接线时大概率要重设计。
- **`WeatherModel` 可能只是「原样转调」**：`WeatherSystem` 已把写入口窄化为 `WeatherSink`/`HazardSink`（`weather.rs:1795`、`hazard.rs:431`），`step_weather`/`step_hazards` 是单态泛型函数（`weather.rs:1740`、`hazard.rs:1802`）。包成 `trait WeatherModel` 后默认实现逐字转调，收益只在「将来可能换模型」——没有真实替代实现需求前，这是为假设付费。
- **`FaunaSystem` 默认不注册**（`fauna/system.rs:16`），V1 首批端口里它排在「默认装配」之外；`encode_state_payload`/`from_encoded` 已存在（`:140-149`），包成 `FaunaModel` 要再暴露 `entities/pop_count/drain_events` 三个方法，等于把 `FaunaState` 的公开面抄一遍，抽象泄漏风险最高。
- **封闭集合用枚举不用 trait**（ARCH G5 `:50`）：「无真实重写需求不提端口」——经济/政治/生命已经这么处理（探索 §4.3），寻路没有调用方也该同样处理。

### 2.3 性能与确定性风险：虚调用、间接层与哈希口径

- 批量虚调用开销未实测（探索 Q-12-06 `[待验证]`）；`STG-4U ≤0.30 ms`、`STG-4P ≤0.50 ms`、天气子帽 ≤0.13 ms、`alloc_per_step.p95 == 0`（GATE-07）是硬红线。一旦端口内部为了「可替换」把循环拆成逐个体调用或引入 `Box<dyn Iterator>`，内联消失 + 堆分配，就会同时撞 GATE-07 与子预算。
- `state_hash()` 口径由实现自由发挥是确定性风险：等价重写若字段序不同过不了 T0；更糟的是有人为过 T0 让 `state_hash()` 返回常量——必须靠合同 + Mutant 检验兜底。
- **`world_hash` 口径已变**：main 上 `compute_state_hash` 的 `world_hash` 是 WBH2 `canon_world_hash()`（`v0_save.rs:133-152`、`host.rs:1192-1222`），系统 `state_hash` 只进 `PartsHash`。探索的 T0 判据（「每 400 tick `world_hash` 逐字节相同」为主）在 `ai`/`weather`/`fauna` 槽位上会**漏检**——这不是逻辑问题，是判据必须重写。且 `canon_world_hash` 依赖 `life_state()`/`story_state()` 下钻，替换 `life`/`story` 会静默塌缩哈希——端口合同必须把「不碰 `life`/`story` 槽位」写成硬约束。
- `PowerRuntime::state_fingerprint` 已非逐字节同值（T6a 审校摘要：去地形/加 `active_seq`+`next_*_id`+`history.len()`，新种子 `"PWRWRLD1"`），V0 的 handler A/B 若只比 `world_hash` 会「永远相同」；必须比 `system_state_hash("powers")` + 回执序列 + 地形摘要。

### 2.4 测试矩阵膨胀

- 每端口：T0（多检查点 `StateHash` + 事件/回执 + `--dual`）+ T1（≥5 种子 × 指标阈值 + 不变量）+ T2（1024² bench P95/P99/子预算/零分配/退化 ≤10%）+ Mutant×3 + golden 场景 + README。V1 已有 20k tick×3 种子长跑、32 项性能回归阈值、`verify_v1` 全量；4 个端口意味着 4 套合同测试 + 12 个 Mutant + 至少 1 个替代实现；若替代实现还要跑 5 种子 × 3 场景，验证链会显著拉长。裁判应把「首批端口数」与「每端口最低验收集」写死，避免每个端口各自发明验收。

### 2.5 与 R0 契约 / 版本成本

- 跨 crate 端口 trait 放 `wb_api`（纯类型、对象安全、无泛型方法）要改 `wb_api` 公开面 → 走 `[CONTRACT-CHANGE]` 与 `WB_API_VERSION` 流程（D47 已把 `WB_API_VERSION` 提到 2）；`ModuleManifest` 进存档 meta 是 R0 v0.4 候选 `V04-LS-01`（当前仍 v0.3.2 权威）；16E 容器 `SIM_SYSTEMS_VERSION = 1`（`v0_save.rs:66`）若携带 `impl_id` 要升版本并兼容旧档；`SimConfig` 被序列化进 WSIM 载荷（`host.rs:1235-1273`），**不能**往里加模块字段（探索已同意）。这些版本面在 V0/V1 时点都应「只登记候选、不改 R0」。
- `PowerHandler` 的 R0 v0.4 裁决（`master-rulings-r0-v04.md` C-08 措辞修正）明确 handler 只读 `preview`/`resolve`、`apply` 在 `PowerHost`/`PowerRuntime`——`replace_handler` 必须保持 handler 无状态、无 `apply`；若替代 handler 私藏冷却状态，必须外置到 `PowerState`，否则存档/重放不等价。

### 2.6 读档 / 回放耦合比探索写的更深（两条恢复路径 + 16E 白名单）

- main `01bda43` 上**同时存在两条恢复路径**：`wb_headless::sim_save::load_session_bytes` → `SimSession::restore_from_bytes`（重放型 WSIM，`sim_save.rs:94-136`、`host.rs:1279`）；`SessionDriver::restore_session` → `SimSession::restore_from_loaded`（分段不重放，`ports.rs:345-358`、`v0_save.rs:936`）。
- 分段路径的 `decode_sim_systems` 以 `match name` 硬编码 econ/life/poli/ai/story/weather 六个内置构造器，其余名字 `E-SAVE-SIM-SYSTEM-UNKNOWN`（`v0_save.rs:547-590`）；而 `encode_sim_systems` 写出 `sim.systems` 全部（`:498-508`）。默认 `SimSession::new` 会推入 `PowerSystem`（`host.rs:544`，`name="powers"`、`order=50`，`powers/system.rs:25,27`）——静态看默认会话的分段读档会直接失败（`fix/content-balance-v0` `5ddeb61` 已在飞补 `"powers"` 分支，用 `PowerSystem::new(0,32,32,builtin())` 重建空运行时，`:590-602`）。
- 含义：① 即使 `register_system` 装上了替代实现，分段读档也会按名字重建 **builtin** 类型——这是比探索「发现 B」更硬的静默退化；② 替代实现的 `encode_state` 没有登记入口，`ModuleManifest` 读档校验与「按清单重建替代实现」的工厂是 V1 必做，且要同时覆盖两条恢复路径；③ `restore_from_loaded` 内部对 `life_opt`/`story_opt`/`econ_opt`/`wx_opt` 做具体类型下钻交叉校验（`v0_save.rs:1047-1122`），替换 `weather` 槽位后 `wx_opt` 为 `None` 会触发 `E-SAVE-SIM-CROSSCHECK`——V1 的 `WeatherModel` 端口必须保留 `WeatherSystem` 作为 `SimSystem` 外壳（端口在内部），而不是替换整个 `"weather"` 系统。
- 所以「V0 替代实现仅用于新会话测试、不用于读档」不是保守，而是被 main 代码逼出来的边界。

### 2.7 团队实际需要多少端口

- D38 的「哪块不好换哪块」在源码可控仓库里 LS-L1 今天就能做；端口只在「需要同一构建 A/B 对照」或「需要清单证明读档没静默退化」时有增量价值。当前没有一份「真实重写需求清单」：经济/政治/生命无，寻路无调用方，天气/生态只是「可能」。先把 `replace_handler` 演练与 `impl_id`/`module_manifest` 最小接口做扎实，证明「槽位 = 哈希域 = 审校单元」成立，再按真实需求逐个提端口，比一次性提 4 个更符合「合理最优」。

---

## 3. 逐条交锋（LS-T01…LS-T08、V0/V1/V2、Q-12-01…10、T0/T1/T2）

### 3.1 对探索 LS-T01…LS-T08 的裁判

| 任务 | 探索内容（摘要） | 裁判判定 | 理由与修改建议 |
|---|---|---|---|
| **LS-T01** | `PowerRegistry::replace_handler`/`with_handlers` + 单测（替换/越界/旧 handler 归还/占位语义） | **可接受（V0，必做）** | 签名建议定为 `pub fn replace_handler(&mut self, id: PowerId, handler: Arc<dyn PowerHandler + Send + Sync>) -> Option<Arc<dyn PowerHandler + Send + Sync>>`——与 `PowerEntry.handler` 字段类型一致（`registry.rs:1501-1504`），不改 `wb_api`；`with_handlers` 可缓做（`PowerDef.handler` 需 `wb_data` schema 变更，归 V1 可选低优先）。单测须含：替换返回旧 handler、越界 `PowerId` 返回 `None` 且表不变、`meta` 不变、`builtin()` 零变化 |
| **LS-T02** | `SimSystem::impl_id/impl_version` + `SimSession::{module_manifest, replace_system}` + `ports.rs` 文档与测试 | **可接受（V0，最小接口、若成本低）** | 只加默认方法（`impl_id() -> &'static str { "builtin" }`、`impl_version() -> u32 { 1 }`）与 `module_manifest()`；`replace_system` 可退化为「`remove_system` + `register_system` 的组合 + 同名替换语义」，不新增 trait 方法；`module_manifest` 只进内存/报告，不进 `world_hash`/`SimConfig`/存档。`ports.rs` 文档写明「被替换槽位 `system_as::<T>()` 返回 `None` 是合法语义」 |
| **LS-T03** | `wb_headless scenario --module slot=impl`（测试驱动）+ 报告 `module_manifest`/`module_fingerprint` | **需修改（推迟到 V1）** | V0 不做（不碰 `wb_headless` 的 CLI/报告 schema）；V1 与 `ab` 子命令一并实现，且报告字段用 `module_manifest`/`module_fingerprint`，不加到既有字段语义上 |
| **LS-T04** | 替换演练样例 1：神力 handler + T0/T1 两档测试 + `synthesis/qa/logic-swap-drill-power.md` | **可接受（V0 测试、V1 记录）** | V0 只做 `wb_sim` 测试：替代 handler 放 `#[cfg(test)]`/`tests/`，**新会话**同 seed 同命令 A/B，比 `system_state_hash("powers")` + 回执序列 + `StateHash.parts.terrain` + `world_hash`（语义等价 → 全部一致；故意改行为 → `system_state_hash("powers")` 或回执/地形差异被记录）；不读档、不发布；`synthesis/qa/` 演练记录随 V1 的 `ab` 一并落 |
| **LS-T05** | 端口 1：`DecisionPolicy` + `UtilityRulePolicy` 默认实现（行为零变化）+ Mutant×3 | **可接受（V1，首批）** | 最大重写收益且 `AiSystem` 默认注册；`AiSystem::state_hash()` = `state.state_hash()`（`systems.rs:555-557`）必须保持逐位一致；`decide` 每 tick 一次批量 + `DecisionScratch` 零分配；Mutant×3 必做 |
| **LS-T06** | 端口 2：`PathPlanner`（`wb_api::path` + `wb_path` 实现）+ 端口 3：`WeatherModel`（复用 sink） | **需修改（拆分）** | `WeatherModel`：**可接受（V1，首批）**，但必须是 `WeatherSystem` 内部的端口（保留 `"weather"` 槽位与 `weather()`/`hazards()` 访问器，避免 `restore_from_loaded` 的 `wx_opt` 交叉校验与 `PartsHash.weather` 断裂）。`PathPlanner`：**改为触发式（V1b/V2 候选）**——main 上无生产调用方，等 V1 寻路接入 `SimSystem`（`PathQueue`/流场被 AI/移动真实调用）再提；届时 `PassGrid` 已在 `wb_api::path`（`wb_api/src/path.rs:1-18`），端口可放 `wb_api::path` |
| **LS-T07** | 端口 4：`FaunaModel`（+ 可选 `StorySelector`）+ `encode_state` 明确化 | **可接受（V1，首批；`StorySelector` 归 V1b 可选）** | `FaunaSystem` 已实现 `SimSystem` 与 `encode_state_payload`/`from_encoded`（`fauna/system.rs:119-160`），端口在 `FaunaSystem` 内部（复用 `FaunaHabitat`）；`StorySelector` 只读纯函数、不进 `world_hash`（I-05 边界），V1b 低成本追加；`EcologyModel` 归属（`wb_api` vs `wb_world`）待分层裁决，不阻塞 `FaunaModel` |
| **LS-T08** | `wb_headless ab` 对比器 + 3 golden 场景 + `ModuleManifest` 读档校验（不符即拒）+ R0 v0.4 候选 `V04-LS-01` | **可接受（V1，需修改）** | ① T0 判据按 §3.4 修订（比 `StateHash` 全量 + `system_state_hash(name)`，禁止只比 `world_hash`）；② 读档校验必须覆盖两条恢复路径（`restore_from_bytes` 重放 + `restore_from_loaded` 分段），不符返回 `ModuleMismatch` 且不静默回退 builtin；③ 16E 的 `decode_sim_systems` 白名单需要「按清单重建替代实现」的工厂或至少「未知 `impl_id` 即拒」的清单字段——不得把替代实现的名字硬塞进 `match` 后按内置类型解码；④ 3 个 golden 场景中 `path_stress` 随 `PathPlanner` 触发式顺延，保留 `v0_slice`（1000 tick）与 `year10`（4000 tick）；⑤ `V04-LS-01` 只登记候选，不改 R0 版本号 |

### 3.2 对 V0 / V1 / V2 分层的裁判

| 阶段 | 探索方案 | 裁判判定 | 收窄后的边界 |
|---|---|---|---|
| **V0** | ① 冻结约定（ARCH 指南补节）；② 3 个低侵入改动（`replace_handler`、`impl_id`/`module_manifest`/`replace_system`、`system_as` 语义）；③ `wb_headless scenario --module` + 报告字段；④ 神力 handler 替换演练；2–4 人日 `[估算]` | **可接受（收窄）** | **只做**：① `replace_handler` + 单测（LS-T01）；② `impl_id`/`impl_version` + `module_manifest` 最小接口（LS-T02，若成本低；`replace_system` 可省）；③ 一个 `wb_sim` 测试（新会话、替代 handler 在 `cfg(test)`、A/B 比 `system_state_hash("powers")` + 回执 + 地形摘要 + `world_hash`）；④ 约定文本（十条合同 + 槽位表 + T0/T1/T2）写入 `ARCHITECTURE_LAYERING_GUIDELINES.md` 补节可随 V0 或 V1 落。**不做**：`wb_headless --module`/报告字段（LS-T03 → V1）、`synthesis/qa` 演练记录（→ V1）、读档、新 crate、新 `SystemId`、存档格式、R0、`wb_mod`、dylib/WASM。时间盒 1–2 子进程，不占 V0 关键路径 |
| **V1** | 4 端口 + `ModuleManifest` 读档校验 + `wb_headless ab` + 3 golden 场景 + HB-025 扩展 + `V04-LS-01`；8–13 人日 `[估算]` | **需修改（收窄为 3 + 1 触发式）** | **V1 做**：① 3 个端口 `DecisionPolicy`（`wb_sim::ai`）、`WeatherModel`（`wb_sim::wx`，端口在 `WeatherSystem` 内部）、`FaunaModel`（`wb_sim::fauna`，端口在 `FaunaSystem` 内部），默认实现包装内置、先过 T0（`StateHash` 全量 + 逐槽位 `state_hash` 逐字节）；② `wb_headless ab` 对比器（T0/T1/T2 verdict + 首处分歧定位）与 2 个 golden 场景（`v0_slice` 1000 tick、`year10` 4000 tick）；③ `ModuleManifest` 读档校验（两条恢复路径，`ModuleMismatch` 拒绝）；④ `V04-LS-01` 候选登记；⑤ HB-025 演练制度化扩到逻辑层（AI 决策为首个记录）。**`PathPlanner` 触发式**：当寻路接入 `SimSystem`（`PathQueue`/流场被真实调用）时作为 V1b 追加，不占首批。`StorySelector`/`EcologyModel` V1b 可选。定位为 V1-P14 / HB-025 门控内，**不新增 V1-P 编号、不占 V1a 关键路径**；V1 执行在 V0/M9 关闭后（D48） |
| **V2 门控** | 运行期热切换、dylib、WASM、Mod 代码、经济/政治/生命周期/生成管线端口、DetL2 | **可接受（门控改写）** | 保留「运行期同档热切换驳回、dylib/WASM 延后、Mod 代码驳回、经济/政治/生命延后、DetL2 仅登记」；门控 = ① V0/V1 可玩闭环稳定且 V1 发布；② V1 端口中至少 2 个经历真实替代实现的 A/B（非 Mutant 夹具）且 `ab` 进入 V1 回归流程；③ 架构巡检无 P0/P1 相关未关闭项；④ T2 bench 实测批量虚调用不使阶段子预算退化 >10%（回应 Q-12-06）；⑤ 有可测需求（内部走查/审校指出必须整体重写某槽位）且不涉及闭源/独立分发第三方逻辑；⑥ 主进程新裁决。V2a（运行期/动态库/WASM）与 V2b（经济/政治/生命端口）各自独立 go/no-go |

### 3.3 对探索开放问题 Q-12-01…Q-12-10 的裁判建议

| # | 问题 | 裁判建议 |
|---|---|---|
| Q-12-01 | 首批 4 端口是否过多？`StorySelector` 是否替代 `FaunaModel`？ | **4 → 3 + 1 触发式**：`DecisionPolicy`/`WeatherModel`/`FaunaModel` 必做；`PathPlanner` 触发式（main 无调用方）；`StorySelector` 不替代 `FaunaModel`（`FaunaSystem` 已是 `SimSystem`、有 `encode_state`；`StorySelector` 只读不进哈希，留 V1b 低成本追加） |
| Q-12-02 | V0 时机：等 V0 切片收口还是立即插队？ | **V0 关闭前时间盒 1–2 子进程只做最薄演练**（LS-T01 + 测试 + 可选 LS-T02 最小接口）；LS-T03/LS-T04 记录推 V1 |
| Q-12-03 | 清单指纹进报告还是存档 meta？是否进 `world_hash`？ | V0/V1 只进报告；V1 进读档/回放**前置校验**；存档 meta 归 `V04-LS-01` 候选（v0.4）；**永不进 `world_hash`/`state_hash`/`PartsHash`/`content_hash`** |
| Q-12-04 | `world_hash` 是否包含 `impl_id`？ | **不包含**（且 main 现状是 `world_hash` 根本不含系统 `state_hash`，只含 WBH2 的 terrain/roster/facts/clock；系统 `state_hash` 只进 `PartsHash`）——T0 用 `StateHash` 全量 + `system_state_hash(name)` |
| Q-12-05 | 生态端口归属（`wb_api` vs `wb_world`） | `FaunaModel` 在 `wb_sim` 内（不阻塞）；`EcologyModel` 在 V1b 启动前做分层裁决（`wb_world::ecol` 不依赖 `wb_sim`，若走 `wb_api` 纯 trait 需 `[CONTRACT-CHANGE]`） |
| Q-12-06 | 批量虚调用实测阈值 | V1 T2 bench 实测（`STG-4U`/`STG-4P` 退化 ≤10%）；V0 不承诺数值；若实测超限，先改端口切面（更粗粒度/枚举）再谈回退 |
| Q-12-07 | 替代实现进发布包的条件 | 默认 feature 只含 builtin；被采纳的替代实现**替换**内置源码，不长期并存；并存仅限 `cfg(test)`/`--features alt_modules`（LS-L3） |
| Q-12-08 | 清单不符时拒绝读档还是回退内置？ | **拒绝**（`ModuleMismatch`），不静默回退；宽松兼容须存档自带显式标记 + 产品新裁决，不在 V1 |
| Q-12-09 | 与 I-08 `LabProfile` 的关系 | V1 后评估；不造第二套对照运行器，`ab` 的阈值声明可参考 `LabProfile` 形态但不新增 R0 字段 |
| Q-12-10 | 命名 | 用 `ModuleSlot`/`ModuleEntry`/`ModuleManifest`/`module_fingerprint`；对外「Logic Swap / 逻辑模块替换」；「槽位」沿用既有 `SimSystem` 术语不另造 |

### 3.4 三档验收 T0/T1/T2 的修订（按 main 现状）

| 档 | 适用 | 判据（全部满足才 PASS） | 修订说明 |
|---|---|---|---|
| **T0 合同等价** | 纯重构/端口提取/语义等价替换（默认实现包旧逻辑、等价 handler） | ① 每 50 tick `StateHash`（`tick + world_hash + parts`）全量逐字节相同；② 每 400 tick `world_hash` 相同；③ 每个槽位 `system_state_hash(name)` 相同（含 `"powers"`）；④ `PartsHash` 七部件相同；⑤ `TickReport.events`/回执序列相同；⑥ `audit_violations == 0`；⑦ 双方各自 `--dual` 通过 | **禁止只比 `world_hash`**：V0-T2 后 `ai`/`weather`/`fauna`/`powers` 的 `state_hash` 不进 `world_hash`，只比 `world_hash` 会让 Mutant 漏网；跨构建只做 T1/T2 |
| **T1 行为可接受** | 有意改行为的替换（新算法/新平衡/实验实现） | ① 不变量全过（四本账/守恒/无幽灵人口/`audit_violations=0`、`system_errors=0`）；② 场景声明的指标阈值在 ≥5 个种子上满足（人口/聚落/政权/事件直方图/物种种群曲线/性状轨迹/路径与 AI 过程指标/`deferred_*`）；③ B 自己 `--dual` 一致；④ 报告写 `module_manifest`/`module_fingerprint`/`git_sha`/`seed` | 同探索 §6.2，阈值按首次实测校准 |
| **T2 性能与预算** | 所有替换 | ① 1024² `step_ms.p95 ≤ 4.00`、`p99 ≤ 8.00`；② 阶段子预算 `STG-4U ≤0.30`/`STG-4P ≤0.50`、`PathQueue` 1.0 ms 硬守卫（触发式端口时）、天气子帽 ≤0.13；③ `alloc_per_step.p95 == 0`；④ 相对 A 的 P95 退化 ≤10% 或不超过槽位余量；⑤ 降级计数不高于 A 的 1.25× 或场景阈值；⑥ 3 次取 P95 中位 | 同探索 §6.2；`PathPlanner` 触发式后其判据随 V1b 落地 |

> **对「AI 重写」的默认推荐**：先 T0 后 T1。把旧逻辑包成默认实现并过 T0（证明端口提取无损）→ 再写替代实现过 T1/T2（证明行为升级在界内），两档分开报告。

---

## 4. 裁判结论建议

### 4.1 裁决建议

**`adopted_partial`（部分采纳；与 D53 方向一致，附加两处范围收紧与 T0 判据修订）**：

- **采纳方向**：Logic Swap 约定（槽位 + 对象安全端口 trait + 默认实现 + 替代实现 + `ModuleManifest` 指纹 + A/B 三档验收；只认 LS-L1/L2/L3，不做运行期热切换 / dylib / WASM / `wb_mod` 代码）。
- **采纳 V0 最薄演练**：`PowerRegistry::replace_handler` + 一个 `wb_sim` 测试（新会话、替代 handler 在 `cfg(test)`、A/B 比 `system_state_hash("powers")` + 回执 + 地形摘要 + `world_hash`）+ `SimSystem::impl_id()`/`SimSession::module_manifest()` 最小接口（若成本低）；时间盒 1–2 子进程，零 R0 改动、不改存档、不改 `wb_api` 公开语义。
- **采纳 V1 收窄版（3 + 1 触发式）**：`DecisionPolicy`、`WeatherModel`、`FaunaModel` 三个有真实生产承载的端口 + `wb_headless ab` + 2 个 golden 场景 + `ModuleManifest` 读档校验（两条恢复路径，`ModuleMismatch` 拒绝）+ R0 v0.4 候选 `V04-LS-01`；`PathPlanner` 改为「寻路接入 `SimSystem` 时触发」；`StorySelector`/`EcologyModel` V1b 可选；归 V1-P14 / HB-025 门控内，不新增 V1-P、不占 V1a。
- **V2 门控**：运行期同档热切换、dylib、WASM、Mod 代码模块、经济/政治/生命/生成管线/调度端口、跨构建 DetL2——六条门控全过才启动，V2a/V2b 各自独立 go/no-go。
- **明确驳回**：`ModuleManifest`/`module_fingerprint`/`module_hash`/`impl_id` 进 `world_hash`/`state_hash`/`PartsHash`/`content_hash`；`wb_mod` 加载代码模块；复活 `wb_script`/公开第三方 ABI；逐个体 `decide(actor)` 虚调用；替代实现长期与 builtin 并存进发布包；「只比 `world_hash`」的 T0。

### 4.2 关键边界条件（5 条，写进裁决/回填文本）

1. **确定性红线——槽位名就是哈希域，清单指纹永不进世界哈希**：槽位名复用 `SimSystem::name()`（`"econ"`/`"life"`/`"poli"`/`"ai"`/`"powers"`/`"story"`/`"weather"`/`"fauna"`），替换实现**必须复用槽位名、阶段、排序键**，另以 `impl_id`/`impl_version` 区分；`state_hash()` 纯函数、规范字段序、由合同定义（等价重写逐位一致才能过 T0）；随机只经 `stream(seed, sys, entity, tick, salt)`/派生流，禁止墙钟、环境随机、`HashMap` 迭代序、浮点入裁决；`ModuleManifest`/`module_fingerprint`/`module_hash` 永不进入 `world_hash`/`state_hash`/`PartsHash`/`content_hash`/`data_hash`/`rule_hash`；T0 只承诺**同构建**逐字节，判据为 `StateHash` 全量 + 逐槽位 `system_state_hash(name)` + 事件/回执 + `--dual`（V0-T2 后 `world_hash` 已不含系统 `state_hash`，禁止只比 `world_hash`）。
2. **替换层级与依赖方向**：端口一律**每 tick / 每批一次**的批量调用，热路径零堆分配（`alloc_per_step.p95 == 0`，GATE-07）；跨 crate 共享端口 trait 只放 `wb_api`（纯类型、对象安全、无泛型方法，改 `wb_api` 走 `[CONTRACT-CHANGE]` 与 `WB_API_VERSION` 流程），`wb_sim` 内部端口放 `wb_sim`；`wb_sim` 不得依赖 `wb_mod`/`wb_net`/`wb_narrative`/`bevy_*`，`wb_path` 不依赖 `wb_world`，`wb_world` 不依赖 `wb_path`（D44 方向不变）；不建新 crate、不新增 `SystemId`、不新增阶段、不改存档格式、不改 `SimConfig` 字段、不改 `PowerHandler` 只读形态（无 `apply`）。
3. **范围与时点边界**：V0 只做时间盒 1–2 子进程的「最薄演练」——不做四端口、不做 `wb_headless ab`/`--module`、不做 `ModuleManifest` 读档校验、不做演练记录；V1 一律在 V0/M9 关闭后（D48），归 V1-P14 / HB-025 门控内，不新增 V1-P 编号、不占 V1a 关键路径；替代实现默认 `cfg(test)`/测试专用，被采纳的替代实现**替换**内置实现而非长期并存；`PathPlanner` 以「寻路接入 `SimSystem`」为触发条件，不预先造端口；不复活 `wb_script`、不碰 `wb_mod` 代码路径、不引入动态库/WASM/`unsafe`。
4. **读档 / 回放不静默退化（两条路径都要覆盖）**：V0 替代实现仅用于**新会话**测试，不用于读档；V1 起替代实现必须在读档/回放路径被同样装配（模块工厂/清单注入）或由 `ModuleManifest` 指纹前置校验——不符返回 `ModuleMismatch` 并**拒绝读档**，绝不静默回退 builtin、绝不 panic、不覆盖原档；校验必须同时覆盖 `restore_from_bytes`（WSIM 重放）与 `restore_from_loaded`（16E 分段，`decode_sim_systems` 现为 6 个内置名的硬编码白名单，未知名字 `E-SAVE-SIM-SYSTEM-UNKNOWN`）两条路径；`WeatherModel`/`FaunaModel` 端口必须在 `WeatherSystem`/`FaunaSystem` 内部（保留 `"weather"`/`"fauna"` 槽位与 `weather()`/`hazards()` 访问器），不得替换整个 `"weather"` 系统导致 `restore_from_loaded` 的 `wx_opt` 交叉校验断裂；**V1 端口不碰 `life`/`story` 槽位**（`canon_world_hash` 靠 `life_state()`/`story_state()` 下钻取 roster/facts，替换会静默塌缩 `world_hash`）；`system_as::<T>()` 对被替换槽位返回 `None` 是合法语义（调用方不得 panic/静默跳过，`ports.rs` 文档写明并以测试断言）。
5. **预算与门禁纪律**：端口合同必须携带 `BudgetGuard`/固定工作量配额（超额记 `deferred`，可见、不静默丢）；`PathQueue` 1.0 ms 硬守卫与 `PATH-01` 配额（触发式端口时）、`STG-4U ≤0.30 ms`、`STG-4P ≤0.50 ms`、天气子帽 ≤0.13 ms 属于端口合同而非实现细节；T2 判据：1024² `step_ms.p95 ≤ 4.00`/`p99 ≤ 8.00`、`alloc_per_step.p95 == 0`、相对 A 的 P95 退化 ≤10%；替换实现与普通 PR 同门禁（`cargo fmt --check`、`clippy -D warnings`、`cargo test`、分层/确定性门禁、独立审校、D38 架构检查）；每端口至少 3 个 Mutant（确定性/语义/预算分配）必须被 T0/T1/T2 抓出，否则该端口验收无效。

### 4.3 要回填的文档

| 文档 | 回填内容 |
|---|---|
| `synthesis/blueprint/V1_SCOPE_PLAN.md` | §4.3 的 I-12 行补「辩论后收紧」注：V1 首批 3 端口（`DecisionPolicy`/`WeatherModel`/`FaunaModel`）+ `PathPlanner` 触发式；T0 判据以 `StateHash` 全量 + 逐槽位 `system_state_hash` 为准（V0-T2 后 `world_hash` 不含系统 `state_hash`）；读档校验覆盖两条恢复路径；§8 备注辩论已归档 |
| `synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md` | §9 追加第 6 条「逻辑模块替换演练」（V0 = 神力 handler；V1 = AI 决策 / 天气 / 动物生态；`PathPlanner` 触发式）；新增「Logic Swap 约定」子节：十条合同（探索 §5.9）、槽位表（探索 §4.2）、T0/T1/T2 修订版（§3.4）、`ModuleManifest` 字段与「不进 `world_hash`」红线；G5 处注明「逻辑模块端口 = 每 tick 一次批量 `dyn`，热路径内部保持单态」 |
| `synthesis/blueprint/CONTRACTS-R0.md` | §8 v0.4 候选增量新增独立小节登记 `V04-LS-01`（存档 meta/检查点记录 `module_hash`，新哈希角色仅作读档/回放前置校验、**不参与** `world_hash`/`state_hash`/`content_hash`；标注「V1 候选·待 v0.4 统一发布」）；不改版本号（仍 v0.3.2 权威）、不改既有候选编号 |
| `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` | §6.1 NFR-07 注记「逻辑模块可替换端口：槽位 + 对象安全 trait + 默认实现 + 替代实现 + A/B 三档验收；替换不改 `world_hash` 口径」；§6.2 ARCH 增补「逻辑模块端口：`ModuleSlot`/`ModuleEntry`/`ModuleManifest`（`wb_api::module` 或 `wb_sim` 内部，V1 定）；跨 crate 端口仅 `wb_api` 纯类型；默认实现 = 内置」；§7.1/§7.4 状态同步 |
| 状态与台账 | `workspace/state/queue.md`/`impl_tasks.csv`：登记辩论结论；V0 时间盒任务（LS-T01 + 测试 + 可选 LS-T02）入 V0 末尾待派；LS-T05/T06（`WeatherModel`）/T07/T08 归「V0 后/V1 待派」，`PathPlanner` 归「V1b 触发式」；`synthesis/blueprint/SHARED_CONTEXT.md` 同步一条；27 章术语/决策索引登记 Logic Swap、`ModuleSlot`/`ModuleEntry`/`ModuleManifest`/`module_fingerprint`、T0/T1/T2、`V04-LS-01` |
| 本次已落盘/不改 | `synthesis/ideas/I-12-logic-swap/debate.md`（本文件）；`verdict.md`（D53）**不改**，辩论原位归档为决策依据；若主进程认可 §0.4 的两条事实修正（`world_hash` 口径、16E 白名单/两条恢复路径）与 `PathPlanner` 触发式，按 §4.5 重访信号走复核，不重写 D53 正文 |

### 4.4 验收标准（5 条，供回填与后续派发）

1. **AC-1（V0 最薄演练——`replace_handler` + 测试 + A/B）**：`PowerRegistry::replace_handler(&mut self, id: PowerId, handler: Arc<dyn PowerHandler + Send + Sync>) -> Option<Arc<dyn PowerHandler + Send + Sync>>` 可用；单测覆盖替换返回旧 handler、越界 `PowerId` 返回 `None` 且表不变、`meta` 不变、`builtin()` 行为零变化；一个 `wb_sim` 测试用替代 handler（`cfg(test)`/`tests/` 内，不改内核源码）替换 12 个示范神力之一，同 seed/同命令**新会话** A/B：语义等价 → `system_state_hash("powers")`、回执序列、`StateHash.parts.terrain`、`world_hash` 全一致；故意改行为 → 差异被记录（`system_state_hash("powers")` 或回执/地形摘要不同）。
2. **AC-2（V0 `impl_id`/`module_manifest` 最小接口——若成本低）**：`SimSystem` 增默认方法 `impl_id() -> &'static str`（默认 `"builtin"`，可选 `impl_version() -> u32` 默认 1），不改任何既有实现的必填项；`SimSession::module_manifest()` 返回按 slot 规范排序的清单；单测断言：默认装配下清单全为 `"builtin"`、替换后清单反映替代 `impl_id`、`system_as::<T>()` 对被替换槽位返回 `None` 且不 panic、清单不进 `world_hash`/`StateHash`/`PartsHash`、不加 `SimConfig` 字段、旧档 `restore_from_bytes` 仍成功。
3. **AC-3（V1 三端口默认实现 T0 等价 + Mutant）**：`DecisionPolicy`（`wb_sim::ai`）、`WeatherModel`（`wb_sim::wx`，端口在 `WeatherSystem` 内部）、`FaunaModel`（`wb_sim::fauna`，端口在 `FaunaSystem` 内部）三个端口存在，默认实现包装现有内置逻辑；默认装配下 T0 逐字节一致（每 50 tick `StateHash` 全量、每 400 tick `world_hash`、逐槽位 `system_state_hash(name)`、`PartsHash`、事件/回执序列、`audit_violations == 0`、`--dual` 通过）；每端口 ≥3 Mutant（确定性/语义/预算分配）被 T0/T1/T2 抓出；T2：`alloc_per_step.p95 == 0`、1024² P95 ≤4.00/P99 ≤8.00、子预算不退化、相对 A ≤10%。
4. **AC-4（V1 `wb_headless ab` 与三档判定）**：`wb_headless ab --scenario <name> --ticks N --seeds <…> --a builtin --b <slot>=<impl> --profile t0|t1|t2 --report <json>` 可用；报告含 `module_manifest`/`module_fingerprint`/`a`/`b` 摘要/`first_divergence`/`verdicts: {t0, t1, t2}`；T0 失败定位到「首个不同 tick → 首个不同 `PartsHash` 部件 → `system_state_hash(name)` → 该 tick `TraceEvent` 序列首项」；2 个 golden 场景（`v0_slice` 1000 tick、`year10` 4000 tick）；T1 阈值在 ≥5 个种子上判定；默认构建只含 builtin，既有子命令与 `--dual` 语义不变。
5. **AC-5（V1 清单读档校验 + 两条路径 + 候选登记）**：`ModuleManifest` 不符返回 `ModuleMismatch`（不 panic、不覆盖原档、不静默回退 builtin），且 `restore_from_bytes`（WSIM 重放）与 `restore_from_loaded`（16E 分段）两条路径都有测试；`decode_sim_systems` 对替代实现按清单重建或拒绝，不得按内置类型静默解码；报告写 `module_manifest`/`module_fingerprint`/`git_sha`；`CONTRACTS-R0.md` §8 候选节登记 `V04-LS-01`（仍 v0.3.2 权威）；`wb_mod` 不加载代码、无新 crate/新 `SystemId`、不复活 `wb_script`；`cargo tree -p wb_sim` 无 `wb_mod`/`wb_script`/wasm 依赖；`PathPlanner` 未触发时不存在该 trait。

### 4.5 重访信号与止损

- **重访信号（任何一条触发主进程复核）**：① 任何把 `ModuleManifest`/`module_fingerprint`/`module_hash`/`impl_id` 写入 `world_hash`/`state_hash`/`PartsHash`/`content_hash` 的提案；② `wb_headless bench` 实测 `Box<dyn Port>` 批量调用使 `STG-4U`/`STG-4P` 子预算退化 >10%；③ 读档/回放路径或 16E 解码白名单变化导致端口 `encode_state/decode_state` 需重审（main 上 `"powers"` 尚未进 `decode_sim_systems`，`fix/content-balance-v0` 在飞）；④ 出现「闭源/独立分发的第三方逻辑模块」真实需求；⑤ 某端口出现第二个长期并存的实现且无法收敛；⑥ 寻路接线（`PathQueue`/流场被 `SimSystem` 调用）落地 → 触发 `PathPlanner` 端口；⑦ 有人以「替换实现」为名绕过审校/门禁或触碰 `wb_mod` 代码路径。
- **止损**：若 V0 时间盒内 `replace_handler` 演练因在飞 `PowerRuntime`/`SimSession` 接口变化无法落地，V0 降级为「仅 `replace_handler` + 单测」，A/B 对照随 V1 `ab`；若 V1 排期吃紧，`wb_headless ab` 可先降级为 `wb_sim` 集成测试对照器（保留 T0/T1/T2 判据与报告字段），golden 场景与 CI 夜间阶段后移 V1.x；任一端口提取若 T0 无法逐字节通过，视为端口切面设计错误，先修切面而非放宽容差；`FaunaModel` 若因 `FaunaSystem` 非默认注册导致无调用方，可降为 V1b 可选（与 `StorySelector` 同档）。

---

## 5. 与既有决议/契约的冲突核查

| 已有决议/约束 | 关键口径 | 本辩论建议如何遵守 | 冲突？ |
|---|---|---|---|
| D38（`directives.csv:39`） | 模块边界/接口 trait/适配层、方便替换更新 | 槽位 + 对象安全端口 + `ModuleManifest` + A/B；V0 最薄演练先证明机制 | 不冲突（正向） |
| D40（`:41`） | 真可玩、局部快速替换 | V0 不占关键路径（时间盒 1–2 子进程）；V1 归 V1-P14/HB-025 门控 | 不冲突（受 V0/V1 节奏约束） |
| D26 质量红线 | 各维实现/原型/验收/独立审校闭环 | 每端口十条合同 + T0/T1/T2 + Mutant×3 + 独立审校；T0 判据按 `StateHash` 全量修订 | 不冲突 |
| D44（`:45`） | 依赖白名单/分层方向 | 端口 trait 只放 `wb_api`（纯类型）或 `wb_sim` 内部；不新增 crate/依赖边；`wb_sim` 不依赖 `wb_mod` | 不冲突 |
| D48（V1 范围裁决） | V1 142 条、V1a/V1b 门控、V1 在 V0/M9 关闭后 | V1 只做 3 + 1 触发式端口 + `ab` + 清单校验，不新增 V1-P、不占 V1a | 不冲突（需回填 `V1_SCOPE_PLAN`） |
| D49（`wb_app` 默认 feature 为空） | bevy 仅 `bevy_view` | 端口与 A/B 全在 `wb_sim`/`wb_headless`/`wb_api`/`wb_path`，与 bevy 无关 | 不冲突 |
| D53（I-12 裁决，`adopted_partial`） | V0 最薄演练、V1 四端口 + `ab` + 清单校验 + `V04-LS-01`、V2 门控 | 结论一致；本辩论附加：`PathPlanner` 触发式、T0 判据修订、两条恢复路径覆盖；若主进程认可按重访信号复核 | 不冲突（补充收紧） |
| I-01 裁决（数据 DSL，不建 `wb_script`） | `wb_script` 保留名不创建；脚本重访五条件 | 端口是编译期 Rust trait，不是脚本 ABI；不复活 `wb_script` | 不冲突 |
| R0 v0.3.2 / v0.4 候选 | `PowerHandler` 只读 `preview`/`resolve`（C-08 措辞修正）；`WB_API_VERSION` 保持 1 注记 | `replace_handler` 不改 `wb_api`；`V04-LS-01` 只登记候选；不改 R0 版本号 | 不冲突 |
| 确定性（NFR-20/23/25、`wb_core::blake3` 单源） | DetL1、`stream(seed,sys,entity,tick,salt)`、`audit_violations=0` | 合同禁墙钟/环境随机/`HashMap` 序/浮点入裁决；`ModuleManifest` 永不进哈希；Mutant M1 抓确定性变异 | 不冲突 |
| `V1_SCOPE_PLAN` §4.2 CUT | F-130 热重载三档、F-180 Mod 分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法 = CUT | V1 不接 `wb_mod`、不做热重载/Mod 管理；V2 门控 | 不冲突 |
| `V1_SCOPE_PLAN` §5.1 R1/R4 | 范围膨胀高/高风险；性能/确定性/存档回归中/高 | 收窄 V0/V1 范围；T2 bench + T0 判据修订 + 两条恢复路径测试 | 不冲突（正向缓解） |
| 在飞 `fix/content-balance-v0`（`5ddeb61`） | `v0_save.rs:590-602` 补 `"powers"` 分支（空运行时重建） | 本辩论把「16E 白名单/工厂」列为 V1 读档校验必做；不碰该分支 | 不冲突（证据） |

---

## 6. 证据锚点索引与局限声明

### 6.1 本项目锚点（精选）

- `synthesis/ideas/I-12-logic-swap/exploration.md`（§0 结论速览、§1.2 四种替换层级、§1.3 硬约束、§2 实例调研与六条经验、§3 现状盘点与发现 A–D、§4 模块清单、§5 端口 trait 草案与十条合同、§6 A/B 三档、§7 三层扩展分工、§8 风险表、§9 V0/V1/V2 与 LS-T01…T08、§10 Q-12-01…10、§11 来源清单 W01–W24 + 失败 8 条）。
- `synthesis/ideas/I-12-logic-swap/verdict.md`（D53，`adopted_partial`，2026-12-21；本辩论原位归档为决策依据，不改写）；`notes/implemented/architecture/2026-12-21-logic-swap.md`、`2026-12-21-logic-swap-verdict-d53.md`。
- 蓝图：`V1_SCOPE_PLAN.md`（§1.4 V1-P14 `:70`、§2.0 Epic 总览、§3.6 Iter-11、§4.1 十三刀 `:508-528`、§4.2 CUT `:530-548`、§4.3 Ideas 门控 `:550-560`、§5.1 R1 `:570`/R4、D48）；`GAME_DEV_REQUIREMENTS.md`（§6.1 NFR-03 `:865`/NFR-07 `:869`/NFR-20 `:882`/NFR-23 `:885`/NFR-25 `:887`/NFR-40 `:902`、§6.2 ARCH `:914`）；`ARCHITECTURE_LAYERING_GUIDELINES.md`（G5 `:50`、§9 `:128-134`）；`CONTRACTS-R0.md`（v0.3.2）；`synthesis/qa/impl-review-v0-T6a-powerruntime-borrow-SUMMARY.md`（P2「硬编码 `PowerRegistry::builtin()`」、T6 收尾 ⑧⑪⑫）；`synthesis/qa/master-rulings-r0-v04.md`（C-08 措辞修正）。
- `game` main `01bda43` 只读复核（`git show main:`）：见文首「代码口径」清单；另：`wb_sim/src/lib.rs:130-132`（`path_bridge` re-export）；`wb_sim/src/session/systems.rs:539-542`（`AiSystem::step` → `planning_phase_step`）；`wb_sim/src/session/v0_save.rs:1047-1122`（`restore_from_loaded` 的 `life_opt`/`story_opt`/`econ_opt`/`wx_opt` 交叉校验）、`:66`（`SIM_SYSTEMS_VERSION = 1`）；`wb_api/src/save/seg.rs:165,167`（`SUB_16G_FAUNA=7`/`SUB_16H_POWERS=8`）；在飞分支 `fix/content-balance-v0`（`5ddeb61`）`v0_save.rs:590-602`（`"powers"` 分支）；`wb_headless/src/cli.rs:76-77,118`（`--dual`，无 `ab`/`--module`）。
- `workspace/state/directives.csv`（D26:27、D38:39、D40:41、D44:45、D48、D49、D52、D53:54）；`synthesis/ideas/I-10-art-pack-swap/debate.md`（格式先例）。

### 6.2 外部来源（沿用探索 2026-12-21 快照，W01–W24）

W01/W02 Bevy Plugin/Plugins；W03 Unity Entities Systems；W04 Factorio Lua API 三阶段；W05/W06 Factorio Modding/Desynchronization；W07/W08 Harmony；W09 DFHack；W10 Extism；W11 hot-lib-reloader；W12 abi_stable；W13 FoundationDB Simulation and Testing；W14 TigerBeetle VOPR；W15 Antithesis DST；W16 Brooker Building Correct Systems Software（变异测试）；W17 Brooker Invariants；W18 Brooker Simple Simulations；W19 Wikipedia Differential testing；W20–W23 Fowler BranchByAbstraction/ParallelChange/StranglerFig/Feature Toggles；W24 Brooker 博客索引。失败/被拒 8 条见探索 §11.2，本辩论不引用其未核实内容。

### 6.3 局限声明

1. 本辩论未运行任何 `cargo test`/`cargo bench`、未修改代码、未实测虚调用开销或加载/切换耗时；所有工期（V0 1–2 子进程时间盒、V1 3+1 端口收窄后约 6–9 人日 `[估算]`）均为 `[估算]`，须以实测替换。
2. **新发现 F-1（`world_hash` 口径变化）**：基于 `git show main:crates/wb_sim/src/session/v0_save.rs:133-152` 与 `host.rs:1192-1222` 的静态阅读——`world_hash` 已改为 WBH2 `canon_world_hash()`，系统 `state_hash` 只进 `PartsHash`；未运行测试验证对既有金值的影响。
3. **新发现 F-2（16E 解码白名单漏 `"powers"` + 两条恢复路径）**：基于 `git show main:` 静态阅读——`encode_sim_systems` 写出全部 `sim.systems`（默认含 `"powers"`），`decode_sim_systems` 只认 6 个内置名、其余 `E-SAVE-SIM-SYSTEM-UNKNOWN`；`fix/content-balance-v0` 在飞补了 `"powers"` 空运行时分支。**未运行 `cargo test -p wb_sim --test save_v0_roundtrip` 验证 main 是否已因此变红**，故只作为「新增/替换槽位必须同步白名单或工厂」的静态证据，不宣称测试现状。
4. 复核时 `game` 工作区存在在飞合并（`host.rs`/`ports.rs` 为 `UU` 未合并状态），本辩论一律以 `git show main:` 为准，未读工作区、未改工作区；行号以 main `01bda43` 为准，后续合并后行号可能漂移。
5. 外部先例只作制度比较（装配即组合、同名槽位、数据/逻辑分离、差分测试、变异检验），不代表本项目的玩家需求已被验证；本辩论为子进程建议，主进程裁决为准，`verdict.md`、`IDEAS_REGISTRY.md`、`ideas.json` 与蓝图回填由主进程/后续任务完成。

---

*（本辩论记录完。建议主进程复核关键词：**I-12 `adopted_partial`（与 D53 一致）——V0 只做 `replace_handler` + `wb_sim` 新会话 A/B 测试 + `impl_id`/`module_manifest` 最小接口（若成本低）；V1 首批 3 端口（`DecisionPolicy`/`WeatherModel`/`FaunaModel`）+ `PathPlanner` 触发式 + `wb_headless ab` + `ModuleManifest` 读档校验（覆盖两条恢复路径）；T0 判据改用 `StateHash` 全量 + 逐槽位 `system_state_hash`（V0-T2 后 `world_hash` 不含系统 `state_hash`）；`ModuleManifest` 永不进 `world_hash`；V2 门控运行期切换/dylib/WASM/经济政治生命端口**。）*
