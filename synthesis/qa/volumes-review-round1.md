# 分册审校 Round 1：第 01–07 册跨册一致性审校报告（volumes-review-round1）

- 审校对象：`synthesis/volumes/01-overview-reference-architecture.md` … `07-engineering-pitfalls-project-matrix.md`（含 `04-…appendix.md`）、`notes/implemented/architecture/` 下 14 篇分册 Note、`EXTRA_INDEX.md`、`synthesis/blueprint/INBOX.md` 分册记录。
- 权威对照：`synthesis/CONFLICT_ADJUDICATION.md`（§A–§E）、`synthesis/blueprint/CONTRACTS-R0.md`（v0.1，下称 R0）、`synthesis/blueprint/DECISIONS-BASELINE.md`（v1.0，下称 DB）、`PERF_BUDGET.md`（v1.0）、`evidence-ledger.md`（v1.1，INBOX 23:59 记录已合入 EV-P01…P16）、`SHARED_CONTEXT.md`、`R1_CHAPTER_BRIEFS.md`、`synthesis/ideas/I-01…/verdict.md`、`I-02…/verdict.md`、`synthesis/themes/*.md`。
- 快照说明：审校期间 `07-engineering-pitfalls-project-matrix.md` 于 18:56 更新（现 161,347 字符 / 39,455 汉字 / 1,396 行），`EXTRA_INDEX.md` 于 18:58 追加了 07 主文与 2 篇 Note 的登记；本报告对 07 与 `EXTRA_INDEX.md` 的内容按更新后版本复核。其余 01–06 的最后修改时间早于 R0（18:48）或与之同时。
- 纪律：本报告只读分册与契约，未改动任何分册、契约或主题文件；所有问题以 `VR-xx` 编号列出，供主进程裁决或打回分册作者。

---

## 0. 结论摘要

1. **七册全部达到结构硬门槛**：均含本册导读、执行摘要（≤800 汉字口径）、主体章节、自研落地清单、本册决策记录建议、参考来源索引与开放冲突说明；正文汉字数 16,532–39,455（含 04 附录 4,626 字、01 约 30,113 字），均 ≥10,000；14 篇 Note 均含 `Problem/Decision/Alternatives considered/Consequences` 四节，实际执行 verify 脚本输出 `ok: 14 note(s) tree…` / `ok: 14 note(s) verified`。
2. **核心风险不在单册质量，而在“契约时序”**：01–06 成稿于 18:42–18:51，而 R0（18:48）与 DB（18:48）是之后/同时落盘的；01–07 全册 **0 处**使用 R0 §5.1 强制的 `〔R0:…〕` 行号引用。由此产生一批跨册不一致：阶段预算仍是 PERF_BUDGET §3.3 的 9 行旧分配（含 4.5–4.6 ms、PathQueue/planning 冲突“待裁决”），而 R0 C-04 已重分配为 8 阶段合计 4.00 ms 并关闭 GAP-P17；存档段号同时存在 R0 0–22、DB 20–28 与第 06 册 0–22 混合表三套；16 B 注册表存在 R0 C-01 与第 02/05 册两种偏移/字段/元素层布局；crate 名单存在 10+5、14、16（含 `wb_replay`/`wb_testkit`）等多版；SystemId 存在 R0 十六进制域分区与 DB 1–30 命名表两套。
3. **I-01/I-02 状态回填不全**：I-01（B adopted、C-lite deferred、不建 `wb_script`）在 06/07 正确、在 01/05 仍按 exploring/可选脚本原型叙述；I-02（B0 adopted、B1/C deferred、D rejected）在 01（open/无探索）与 07（“探索中”）均为旧状态，03/05 未回填 B0 权重表。
4. **可施工性总体良好**：各册均给出接口/数据结构/伪代码/参数表/测试矩阵或清单；问题集中在“数值来源与契约版本对齐”，而非内容缺失。主题覆盖缺口最明显的是 **主题 15（战斗/健康/物品/建造）**：七册正文仅有零散引用（03 提及伤害/护甲在数据层，04 只有宏观战争轮次），没有专节；主题 18/19 由 01 §6.4、02 §3/§8、05 §8、06 §8.2 部分覆盖，仍缺统一的渲染/UI/地图编辑器落点；主题 21（天气/灾害/神力）的 WeatherKind、雷暴/风暴时长等常量在分册中基本缺席。
5. **评级**（A/B/C，带 ± 表示档内位置）：01 **B**；02 **B**；03 **B**；04 **A-**；05 **B**；06 **B+**（段号裁决后可升 A-）；07 **A-**（契约/预算同步后可升 A）。没有任何一册到 C 档；06 的段表冲突与 01/02/05 的注册表/预算冲突是当前最高优先项。

---

## 1. 结构/门槛逐册核查

| 册 | 汉字数（CJK） | 行数 | 本册导读 | 执行摘要（CJK/非空白字符） | 主体 | 自研落地清单 | 决策记录建议 | 参考来源索引 | 开放冲突 | Note 篇数/verify | EXTRA_INDEX |
|---|---:|---:|---|---|---|---|---|---|---|---|---|
| 01 | 30,113 | 1,132 | ✓ | 707 / 1,857 | ✓（§1–§11） | ✓ | ✓ | ✓ | ✓ §11（9 项） | 2 / ok（INBOX 22:45） | **主文未登记**（2 Note 已登记） |
| 02 | 19,340 | 1,041 | ✓ | 425 / 1,190 | ✓（§1–§11） | ✓ | ✓ | ✓ | ✓ §11（8 项） | 2 / ok（INBOX 22:30） | **主文未登记**（2 Note 已登记） |
| 03 | 16,532 | 1,044 | ✓ | 607 / 1,487 | ✓（§1–§10） | ✓ | ✓ | ✓ | ✓ §10（含重访信号） | 2 / ok（EXTRA_INDEX） | **主文未登记**（2 Note 已登记） |
| 04 | 25,632（+附录 4,626） | 1,501（+493） | ✓ | 450 / 1,311 | ✓（§1–§10） | ✓ | ✓ | ✓ | ✓ §10 + 附录 E（O-04-01…12） | 2 / ok | 附录与 2 Note 已登记；**主文未登记** |
| 05 | 21,106 | 1,009 | ✓ | 454 / 898 | ✓（§1–§11） | ✓ | ✓ | ✓ | ✓ §11.2（10 项） | 2 / ok（EXTRA_INDEX） | 主文与 2 Note 已登记 |
| 06 | 20,572 | 1,133 | ✓ | 576 / 1,812 | ✓（§1–§12） | ✓ | ✓ | ✓ | ✓ §11（O-06-1…10） | 2 / ok（EXTRA_INDEX） | 主文与 2 Note 已登记 |
| 07 | 39,455 | 1,396 | ✓ | 735 / 2,072 | ✓（§1–§7） | ✓ | ✓ | ✓ | ✓ §8（并见 §6 Q-01…20） | 2 / ok（INBOX 23:30；EXTRA_INDEX） | 主文与 2 Note 已登记（18:58 追加） |

说明：
- **字数**：按汉字字符统计全部 ≥10,000，达标；04 附录单独 4,626 汉字，作为附录不要求独立结构件。
- **执行摘要 ≤800 字**：按汉字口径全部达标（425–735）；但若按“非空白字符”（含拉丁标识符、数字、标点）计，01（1,857）、06（1,812）、07（2,072）明显超过 800，03（1,487）、04（1,311）、02（1,190）、05（898）也不同程度超出。建议主进程明确“字”的计数口径；若按全字符，01/06/07 需压缩到 ≤800 或改为“≤800 汉字”标注（见 VR-21）。
- **Note verify**：我实际运行 `AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`，分别输出 `ok: 14 note(s) tree and relative links verified`、`ok: 14 note(s) verified`。14 篇 Note 首行标题、第 3 行 `Status: implemented`、四节结构均合规。07 的 2 篇 Note 已由 18:58 的 EXTRA_INDEX 追加登记（首轮读取时尚缺，复核后通过）。
- **EXTRA_INDEX**：05/06/07 主文、04 附录、14 篇 Note 已登记；**01、02、03、04 四册主文未登记**（第五条规则要求“每份额外文档都必须在 EXTRA_INDEX 登记”，主文本体是否算“额外文档”在 05/06/07 已被登记的事实下应视为“是”），见 VR-20。
- **04 附录**：无导读/摘要/清单等结构件，但其标题明确为附录、且主册 §10 与附录 C/E 互指，可通过。

---

## 2. 跨册一致性核查（重点）

### 2.1 字段注册表 / 16 B / 暖层 / 元素层

| 议题 | 01 | 02 | 03 | 04 | 05 | 06 | 07 | 应有权威 |
|---|---|---|---|---|---|---|---|---|
| 热层 16 B | §3.2 16 B；§11#4/#5 仍把 `resource` 与 `state[7:4]` 列为开放（L982–983） | §1.2 L55–70：12 字段含 `resource`，**`owner` 在前、`elev` 次之**（偏移 0/4/6/12…），`state[7:4]` 列为 §11 开放项 1（L889），未批准前恒 0 | 未定义（引用 A-01/D-01） | 附录 L139：12 列（含 owner）16 B | §5.1 L116：只列 11 字段（无 `resource`）**并写“对齐后 1 B 填充”** | 段 10 terrain 按 16 B 计（L255），无字段表 | §1.3.1/§1.5 引用 16 B | R0 C-01/K-04、H-01…H-12、DB C-01（12 字段 = D-01 11 字段 + `resource`） |
| 字段物理偏移 | 未给表 | `owner u32` 在偏移 0–3，`biome` 在 6 | — | — | 未给表（11 字段 + padding） | — | — | R0 C-01/§1.2 明确“本节按零填充、自然对齐重排，是 v0.1 唯一权威偏移”：`biome 0, resource 1, elev 2, water 4, moist 5, temp 6, veg 7, tree 8, flags 9, flow_dir 10, state 11, owner 12–15` |
| `state`/`flags` 位 | §11#5 建议高 4 位“预留” | 火 1:0、冰 3:2、`state[7:4]` 待批准为 stage；flags bit2 SNOW、bit4 预留等（L67–68） | 未给 | 未给 | L116 仅说 `state` 位 0–3、`flags` 不放火/冰 | 未给 | §1.3/§1.5 引用 D-01 | R0 C-01/STATE-01…03（stage 占 7:4）、FLAG-00…07；D-01/A-01 |
| `EcoDynamic` | 64×64 2–3 B/格 | 64×64 2 B/格（`recover`+`grazed`），可选 truffle 无 aux（L98/113） | 未定义 | 2 B/格（附录 L140） | 2–3 B/格（L449） | — | EcoDynamic 暖层 | R0 C-01/W-01：2 B 基础 + 可选第 3 字节 `aux`（默认不分配） |
| `ElemChunk` | 4 B/格 × 32×32 活跃块、4 KiB/块（L268/319） | §1.2 L114：`kind u8, life u8, aux u8, temp_idx u8`（查 256 项 LUT）**+ 块级 `present [u64;16]` 与 `moved [u64;16]`（共 256 B/块 = 0.25 B/格）**；§11#5 L893 主张 4 B/格负载 + 0.25 B/格元数据 | 引用 4 B/格 | 4 B/格（附录） | L449：4 B/格、4 KiB/块 | — | 4 B/格×活跃 32×32 块（L158） | R0 C-01/W-02：`kind u8 + aux u8 + temp_cx10 i16`（4 B 持久）+ `moved [u64;16]`（128 B，瞬态、不入每格预算）；**无 `present`**；`temp_cx10` 为 0.1°C 元素温度而非温度 LUT 索引；每块 4 KiB（持久） |
| 每格字段唯一 owner | `wb_world`（L268） | `wb_world::chunk`（03 章），`Chunk` 定义 | — | — | 写“`wb_world` 与 `wb_sim::field`”（L116），并称“类型登记簿是唯一真源” | — | `wb_world`（L158） | R0 C-01/K-05：热层字段只在 `wb_world::chunk` 定义一次；D-03 |

**判断**：16 B 这一“数值”本身七册一致，但**字段清单、物理偏移、`state[7:4]` 语义、元素层布局均有实质冲突**；R0 与 DB C-01 已给出终稿（12 字段含 `resource`、零填充布局、`state[7:4]=stage`、`ElemChunk` 为 `kind/aux/temp_cx10 + moved`），故 01 §11#4/#5、02 §1.2/§11#1/#5、05 §5.1 L116 应回改（VR-03、VR-17、VR-22）。02 的 `temp_idx` LUT 与 R0 的 `temp_cx10` 不只是布局差异，还影响相变阈值（0/100/250/300/700/1200℃）的精度与反应表，须由主进程在“按 R0 改 02”或“为 02 方案发起 CONTRACT-CHANGE”之间择一。

### 2.2 SystemId、阶段数（8 阶段 vs 9 步）与分频

| 议题 | 现状（册/节） | 冲突点 | 应有权威 |
|---|---|---|---|
| 阶段数 | 01 §3.3（8 阶段 + 2a/2b、8a/8b 共 10 行，L302–327）；03 §1.3（8 阶段，L85–96）；05 §3.3（8 阶段但保留 9 行预算映射，L151–164）；06 §2/§9（8 阶段）；07 §1（8 阶段） | 04 §1.4 L96 仍用阶段名 `commit/cycles/events`，§1.4 L124 明写“PERF_BUDGET §3.3 给出 **9 阶段**总预算 4.00 ms”；05 §3.3 L164 保留草案 13 的 9 行（apply_commands…publish）；07 §1.7 L425 仍按 9 行旧口径列预算；01 L313 称“共 10 行，与 8 阶段不矛盾”但表中 2b 仍标“待 R1 裁决” | R0 C-02/STAGE-01…08 + STAGE-IO（发布为阶段 8 末尾 I/O 子步，不是第 9 阶段）；D-03；R0 §0 禁用旧 9 步编号 |
| 阶段命名 | 01：`Command/World/Perception/Planning/Adjudicate/Commit/Periodic/Events & Publish`（L304–311）；05/03/06：`Command/Environment/Perception/Planning/Adjudicate/Move/Cycle/Event` | 01 把阶段 2 叫 `World`、阶段 6 叫 `Commit`、阶段 7 叫 `Periodic`；04 用 `commit/cycles/events`；与 R0 `Phase::Environment/Move/Cycle/Event` 不逐字一致（R0 §5.1 要求名称逐字一致） | R0 C-02/STAGE-01…08 |
| SystemId 数值/名称 | 01 只有“`SystemId` 总表”未列数值；02 L286 `SystemId::WorldGen`、L649 `SystemId::Elem`；04 L364 `SystemId::BATTLE`、L401 `CULTURE`、L438 `NAMING`、L925 `LIFE`；05 L120 列 `PERCEPTION/PLANNING/ADJUDICATE/MOVE/ECONOMY/REALM/BATTLE/TERRITORY/FIRE/CLIMATE/ECOLOGY + STEER/IGNITE/WIND/CULTURE/REALM_JOIN/SPAWN/WEATHER/COMBAT/PATH_TIE/RTSIM/LIFE_EVENT/RUMOR/CONTENT_GEN`；06 L628 `SystemId::Rule`、L414 `Narrative`；03 L106 仅定义 `SystemId(pub u16)`，无表 | R0 C-02/§2.2 已冻结 **64 行十六进制域分区表**（`WORLDGEN=0x0001, COMMAND_INPUT=0x0002, POWER=0x0003, SCRIPT=0x0004, FIRE=0x0010, WATER=0x0011, ELEM=0x0012, AIR=0x0013, HEAT=0x0014, WEATHER=0x0015, HAZARD=0x0016, CLIMATE=0x0017, INTEGRATE=0x0018, REHYDRO=0x0019, PERCEPTION=0x0020, …`）；DB §4.2 仍给 1–30 命名方案（含 `BATTLE`/`IGNITE`/`WIND`/`PATH_TIE`/`RUMOR`/`CONTENT_GEN`）。各册 `WorldGen/Elem/BATTLE/LIFE/Rule` 与两套都不逐字一致（R0 为 `WORLDGEN/ELEM`、无 `BATTLE`；`LIFE_EVENT` 非 `LIFE`；`NAMING` 有、`Rule` 无） | R0 C-02/SYS-*；若主进程确认 `WIND` 等需补，走 R0 §5.3 CONTRACT-CHANGE（R1-ch03 INBOX 已请求补 `WIND`） |
| 分频表文件名 | 01 `tick_schedule.ron`（L205/267/416/461/538/1006）；03 `wb_data/frequencies.ron`（L102/121/192/938，L992 又写 `freq.ron`）；05 `wb_data/frequencies.ron`（L311/879）；06 `freq.ron`?（未见）/`worldgen.ron`；07 `seeds.ron`/分频注册表 | 同一配置三/四个文件名：`tick_schedule.ron`、`frequencies.ron`、`freq.ron` | R0 C-02/§2.3：`wb_data/freq.ron`（并说明 `FreqSpec`/`due`）；请求统一 |
| 时间轮桶数 | 01 L1006：4096 桶（覆盖 10.24 年）；03 §1.5 L137–155：4096 桶；05 L343：建议 1024 tick（2048 亦可）、L879：1024 桶 + overflow | 03/01（4096）vs 05（1024）；03 INBOX 已要求主进程统一；R0 未冻结桶数，仅说时间轮 `pop_due` | 主进程在 R0 C-02 或调度章节补充冻结；建议采纳 4096 |
| RNG 派生签名 | 01 L345 `stream(seed, system, entity, tick, salt: u32)`；03 L183 “同一 `(system, entity, tick)` 多次取数用**单调计数器作 salt**并随实体/存档…”；05 L612 `stream(seed, SystemId, entity_or_cell, tick, salt, ctr)`（`ctr` 单调计数器）；06 L129/147：`stream(seed, sys, entity, tick, salt: SaltTag)`、常量 SaltTag、不设全局计数器；02 L286/649 用 `(seed, SystemId, cell_idx, tick, salt: u64)` | R0 C-02/§2.4 唯一入口 `derive_seed(seed, sys, entity, tick, salt)`（全 u64）+ `stream`；**salt 是固定 `SaltTag` 标签而非计数器**；同一次调用内多次抽样由 `Rng` 内部状态推进；删除“各系统 salt 计数器入档”。03/05 的“计数器作 salt/`ctr` 入种子”与 06 的 SaltTag 冲突 | R0 C-02/HASH-01；C-09；06 §1.2/§2 正确，可作为范本 |
| 分频周期 | 01/03/05/06/07 均引“感知 2–4、生态 4、家庭 8、聚落 16、政权/经济 40、季节 100、年 400”；05 L161 写 `聚落 16 / 政权 40 / rtsim 10`；01 L310 写 `聚落/政体（120/400 tick）`（120 疑为议案发起周期，非聚落周期） | 01 L310 把 120 写作“聚落/政体”周期，04 §1.4 L103 也有 40 tick 经济周期、L106 400 tick 年、L104 120?（需与 R0 C-02/SYS-0065 SETTLEMENT=16、REALM=40 对齐）；1 处 120 与 16 不一致 | R0 C-02/SYS-0065/0069/0074/0075；DB §4.8（议案发起 120） |

**判断**：阶段数在 01/03/05/06/07 的“标题”层面是 8 阶段，但 04/05/07 的预算叙述仍保留“9 阶段/9 行旧数”；SystemId 数值与命名在两套权威之间摇摆且各册自造 `WorldGen/Elem/BATTLE/LIFE/Rule`；RNG 的 salt/ctr 与时间轮桶数均有二分。建议先由主进程发布“R0 v1.0（合并 DB）”，再由各册做一次机械替换（见 VR-02、VR-07、VR-08、VR-16、VR-17）。

### 2.3 crate 名单与依赖（wb_api 契约）

| 册/节 | 列出/采用的 crate | 与 R0 C-03/CRATE-01…14 的差异 |
|---|---|---|
| 01 §3.2 L261–284 | 10 主：`wb_core/wb_api/wb_data/wb_world/wb_path/wb_sim/wb_save/wb_render/wb_app/wb_script` + 可选 `wb_headless/wb_mod/wb_net/wb_narrative/wb_engine（待定）` | 多 `wb_engine`；`wb_world` 允许依赖 `wb_path`（R0 禁止，`wb_world` 仅 core+api+data）；`wb_save` 未列 `wb_world`（R0 允许 core+api+world+data）；`wb_api` 列 `serde`；`wb_headless` 未列 `wb_api/wb_core`；`wb_script` 仍作可选实现而非 deferred |
| 05 §3.5 L194–209 | 14 个：核心 10 + `wb_headless/wb_mod/wb_net/wb_narrative/wb_script` | `wb_api` 允许依赖 `wb_data`（R0 只允许 `wb_core`）；`wb_world` 缺 `wb_api`；`wb_path` 仅 `wb_core`（R0 允许 core+api+data）；`wb_save` 缺 `wb_world`；`wb_net`/`wb_narrative` 缺 `wb_save`；`wb_data` 缺 `wb_api`；`wb_script` 仍按可选在建 |
| 06 §1.3 L88–98 | 与本册相关子集：`wb_core/wb_api/wb_data/wb_mod/wb_save/wb_narrative/wb_script(deferred)/wb_headless` | 明确 `wb_script` deferred（与 I-01 一致）；`wb_narrative` 依赖 `wb_api/wb_core/wb_save`（与 R0 一致）；`wb_save` 依赖 core/api/serde/blake3/zstd/lz4（R0 允许加 world/data）；`wb_headless` 依赖 wb_sim/wb_save/wb_mod/wb_data（R0 还允许 world/path/core/api/optional） |
| 07 §1.3.1 L104–170 | 自称“**16 个 crate**”：R0 14 个 + `wb_replay` + `wb_testkit` | 新增 `wb_replay`（回放/对拍）与 `wb_testkit`（仅测试）不在 R0 14 crate 表；`wb_net` 依赖 `wb_replay`（R0 仅 core/api/save）；`wb_narrative` 依赖 `wb_api/wb_data`（R0 无 `wb_data`、有 `wb_save`）；`wb_sim` 未列 `wb_data`?（表 L160 列 core/data/world/path/api，符合）；`wb_path` 依赖 core/data/api（符合 R0）；`wb_world` core/data/api（符合 R0）；`wb_save` core/api（R0 还允许 world/data）；`wb_render` 依赖 `Bevy` 与 `wgpu 经 Bevy`（与 D-03 一致） |
| 06 之外 | 04 L85–88 把 `wb_narrative` 写成“只依赖 wb_core + wb_api，不依赖 wb_sim”（缺 `wb_save`） | 与 R0 C-03/CRATE-12（允许 `wb_save`）不一致 |

**wb_api 纯类型命名/字段**：
- R0 C-03/TYPE-01…22 冻结：`FrameDelta`、`ViewSource`、`WorldView`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent { actor, kind, target, priority_class, deadline_tick }`、`Command { seq, commit_tick, issuer, kind }`、`CommandBatch`、`StateHash`、`SnapshotSource`、`HookHost`/`HookId`、`SaveSectionProvider`、`EntityView/Cue`、`Aabb/Cell/TargetRef`、`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}`。
- 01 §3.4 L351–384：`Command { seq, tick, issuer, kind }`、`Issuer::{Player, Script, Net, Narrative, System}`、`Intent` 为枚举变体、`PublishedFrame { tick, epoch, snapshot: Arc<SnapshotView>, delta: Arc<Delta>, events }`、`ScriptHost { decide, on_event }`、`ObservationView`、`EntityId`；与 R0 的 `Command` 字段名（`commit_tick`）、`Issuer` 变体、`Intent` 结构、`WorldView/FrameDelta/ViewSource` 三件套、`PermId` 均不一致。
- 05 §3.3–§3.6 L169–175、L256：`Command { client, seq, commit_tick, issuer, body }`、`Intent { entity, phase, order_key, priority, body }`、`SnapshotView`/`Delta`/`FrameDelta`/`SnapshotFrame` 混用、`PowerHandler`（与 R0 一致）、`ScriptHost`；`wb_api` 还列 `ApiVersion`/`ScriptDescriptor`。
- 06 §1.3 L93/L805：`Command/Intent/Issuer/CommandKind`、`WorldView`、`HookId/HookCtx/CommandOutbox/Fuel`、`Capability`、`HookDispatch`；与 R0 `HookHost` 不同（06 的 `WorldView` 与 R0 的 `WorldView::tile/entity/in_rect` 语义基本一致）。
- 07 L120–121/155–156：用 `GameCommand` 替代 `Command`（`wb_api` 类型表写 `GameCommand`），与 R0 `Command` 冲突；`Reach::{Reachable,Unknown,Unreachable}` 与 01/05 的 `Reach::{Unknown,Blocked,Reached}` 不同。
- 05 L116 与 02 L55–70 的 `TerrainBase`/`CellFields` 物理布局、05 L120 的 SystemId 列表已见 §2.1/§2.2。

**判断**：R0 C-03 已把 14 crate、22 类纯类型冻结为唯一真源；四册的 crate 表与 wb_api 类型表互不一致且都未用 `〔R0:…〕` 引用。若 R0 生效，需以 R0 为准逐表重写；若主进程吸收 DB 或保留 `wb_replay`/`wb_testkit`/`wb_engine`，则先改 R0 并升版（见 VR-05、VR-06）。

### 2.4 存档段号（0–22 vs 20–28 冲突）

三套完整方案：

1. **CONTRACTS-R0 C-03/SAVE-00…22＋FOOTER**（18:48，v0.1）：0 `magic`、1 `header_toc`、2 `world_id`、3 `rule_hash`、4 `data_hash/content_hash`、5 `clock_rng_root`、6 `id_highwater`、7 `roster`、8 `kin_edges`、9 `custody_reservations`、10 `chunks_state`、11 `jobs_ops`、12 `beliefs`、13 `outbox`、14 `facts`、15 `transport`、16 `world_state`（16A 政权/16B 聚落经济/16C 天气灾害/16D 信仰神话/16E 规则）、17 `mods`、18 `terrain`（18A 热层/18B 暖层/18C 元素/18D gen/edit_log）、19 `patches`、20 `mod_data`、21 `narrative_log`、22 `external_inputs`、footer `file_hash`；文件尾 blake3 校验。§6 称“统一 20–22”“解决撞号”，但 §7 R0-OPEN-01 又说“冻结候选，需主进程确认后生效”。
2. **DECISIONS-BASELINE §4.6（BL-C-26，18:48，v1.0）**：保留草案 12 原 0–19 编号（0 magic、1 版本头、2 world_id、3 rule_hash、4 data_hash、5 时钟、6 ID 高水位、7 名册、8 亲属、9 容器 custody、10 预留 reserved、11 工序、12 个人所知、13 待送消息、14 事实、15 交通、16 政权、17 随机状态、18 地形、19 全文 blake3，覆盖 0–28）；**20 `mod_data`、21 `narrative_log`、22 `external_inputs`、23 `weather_hazard`、24 `faith_myth`、25 `elem_layer`、26 `ops_receipts`、27 `ecology`、28 `edit_history`**；状态“待裁决（建议裁决，待主进程确认）”。
3. **06 §3.3（18:49）与 themes/12 A4**：0 `header`（头+TOC）、1 `meta`、2 `clock`、3 `ids`、4 `roster`、5 `social`、6 `world_objects`、7 `macro`、8 `events`、9 `rng`、10 `terrain`、11 `chunks_state`、12 `mods`、13 `patches`、14 `life_archive`、15 `beliefs`、16 `transport`、17 `ops`、18 `checksums`、19 `reserved_ext`（元素层/天气等独立分区待分配）、20 `mod_data`、21 `narrative_log`、22 `external_inputs`。06 声称“本册权威段表”“按主进程与 R1 简报收口”。

**跨册引用现状**：04 §7/§10 O-04-03（L1195/1309）说段 21/22“待与 12 章段表对齐/尚未冻结”；01 §11#9（L987）说 21/22“未在 12 章正式定稿 [待验证]”；07 Q-14（L1079）说“Mod 数据段 20 / 未知段保留未实现”；06 §11 O-06-1（L1061）自己承认与 R1 简报的“元素层 19 / 天气 21”撞号。R0 §6 明确“凡本文件与该四表旧稿不一致处，以本文件 v0.1 为准”，但 R0-OPEN-01 又把它降为“冻结候选”；DB 则甚至写“`CONTRACTS-R0.md` 当前不存在，§4 即索引”（DECISIONS-BASELINE-SUMMARY），存在时序自相矛盾。

**应有权威**：主进程必须二选一或合并。建议：以 R0 C-03/SAVE-00…22 的“段 0–22 + footer + 18C/16C/16D 子区”为主干，同时吸收 DB §4.6 对 `weather_hazard/faith_myth/elem_layer/ops_receipts/ecology/edit_history` 的内容（其中 `elem_layer` 已在 18C，天气/信仰已在 16C/16D，ops 已在段 11，ecology 的 Burns/Ledger 需在 16B/18B 明确，edit_history 可在 18D 的 `edit_log`），并在 R0 升 v1.0/变更记录中标注；若主进程选择 DB 的 20–28，则 R0 全部 SAVE 行与 06 表均需重编。无论如何，06 §3.3 不能自称权威、也不能只改自己（见 VR-01）。

### 2.5 预算（4 ms / 8 ms、PathQueue 1 ms vs planning 0.80 ms、GAP-P17）

- **档位总门禁**：七册一致：512² P95 ≤2/P99 ≤4 ms；1024² 默认 P95 ≤4/P99 ≤8 ms；2048² P95 ≤8/P99 ≤16 ms；压力档 P95 ≤12/P99 ≤24 ms（02 L786–789、03 L861–866、05 L453–456、06 引用、07 §1.7）。这部分无冲突。
- **阶段分配**（1024² 默认档）三套并存：
  - 旧 PERF_BUDGET §3.3 / 草案 13 的 9 行：0.05 / 0.30 / 1.00 / 0.80（路径 ≤0.50 + 效用 ≤0.30）/ 0.25 / 0.60 / 0.40 / 0.20 / 0.40 = 4.00；2b `grid_physics` 0.50–0.60 单列使总预算 4.5–4.6 ms；PathQueue 1.0 ms 与 planning 0.80 ms 冲突（GAP-P17）待裁决。
  - 见：01 §3.3 L317–327（2b “待 R1 裁决”、合计 4.00 叠加后 4.5–4.6）、L463；02 §9 L791–800（2a 0.30 + 2b 0.5–0.6 待批准、cycles 0.40）；03 §1.3 L87–98（1.00/0.80/0.60/0.40/0.20+0.40）与 L868（规划 0.80 内路径 ≤0.50）；04 §1.1 L50、§1.4 L103/L124/L137（cycles 0.40，引用“9 阶段总预算”）；05 §3.3 L164（9 行映射）、§11.2#2/#8；07 §1.7 L425（“0.30/1.00/0.80/1.0/0.5–0.6 单列，总 4.5–4.6，GAP-P17 待裁”）。
  - R0 C-04/STG（18:48，v0.1）冻结 8 阶段合并后的 1024² 分配：1 Command 0.05；2a 0.30 + 2b 0.50 = Environment 0.80；3 Perception 0.75；4 Planning 1.00（4u 0.30 + 4p 0.70，4p 硬守卫 P95 ≤1.00）；5 Adjudicate 0.25；6 Move 0.40；7 Cycle 0.35；8 Event 0.15；Publish I/O 子步 0.25；合计 4.00 ms。§4.2.1 对 GAP-P17 的裁定：规划名义 1.00 ms（效用 0.30 + 路径 0.70），PathQueue 1.0 ms/tick P95 仍为硬守卫；路径达 1.0 ms 时可临时借用至多 0.30 ms、降级闲逛请求并记 `path_backlog`；整步 P95 ≤4.0/P99 ≤8 是更高层门禁；“09/13 章不得再写路径子预算 0.50 ms”。
  - 其他相关：01 L979、05 §11.2#1、07 Q-11 仍把 GAP-P17/2b 预算列为未决；07 L425 还把“元素层是否单列”误写成 **GAP-P18**（PERF_BUDGET 中 GAP-P15 才是元素/气候，GAP-P18 是整机基准）；04 附录 L187 与 L254 仍写 `cycles 0.40 ms`；05 L854 说 PERF_BUDGET “尚未产出”（过时）。
- **权威**：D-10 指定 PERF_BUDGET/EV-P 为唯一性能数字来源；R0 C-04（若主进程确认）把 PERF_BUDGET §3.3 的 9 行映射为 8 阶段并重分配；INBOX 23:59（evidence-ledger v1.1）明确写“§3.3 旧阶段预算（0.80/0.50、2b 0.5–0.6、总 4.5–4.6）按 R0 C-04 重分配（GAP-P17 已按 R0 §4.2.1 关闭）同步”。因此当前各册的旧数字是**系统性滞后**，不是各自独立错误；须主进程先确认 R0 C-04（红队审校曾质疑 R0 擅改 PB 且 Move 0.40 < EV-P09 10k 移动 0.47 ms），再统一改册（见 VR-02、VR-13、VR-15）。

### 2.6 Bevy 版本、确定性 L1/L2/L3、生态三层与 Auto-Evo、经济 T0–T3、联机 P2 锁步、Mod/H01–H19

| 议题 | 核查结果 | 说明/问题 |
|---|---|---|
| Bevy 版本 | **一致**：01 §6.4 L653–708 以 Bevy 0.20.1（2026-10-08/…；0.18.1 为 2026-03-04）为基线并锁 `=0.20.1`；07 L165 写“Bevy 0.20.1（或锁 `=0.18.1`）”；01 L1026、07 L1241 与 D-03/C-24 一致 | 无冲突。05 未提版本；02/03/04/06 未涉版本，可接受。建议 05 若写渲染边界补一行引用 |
| 确定性 L1/L2/L3 | **基本一致**：01 L36、02 §1.3 L143–145、03 L182、04 L57、05 §7.2 L600–608、06 §2.2 L80–84、07 §1.6 L329 均取 L1 同构建×同平台×同种子×同命令→逐字节一致；L2 跨平台查表/自研数学；L3 全定点仅锁步/哈希失败热点 | 一处措辞分歧：03 L182 与 05 L842 把“同线程数”写进 L1 定义，06 L80 写“与线程数、分批大小、帧率、槽位复用无关”；R0 GATE-03 写“同线程数；1T vs 8T 亦一致（GAP-P04）”。建议统一为“L1 含线程无关（1T/8T 同哈希为门禁）”，或明确“同线程数”是 L1 的子条件（VR-18） |
| 生态三层与 Auto-Evo 默认关闭 | 04 §4 L687–804 完整：① 物种目录 `SpeciesPrototype`+`evolve_from` DAG；② 植被功能型+顶极/月度弛豫/迟滞相变+区域 NPP；③ 离屏 Auto-Evo-lite（默认关闭，L779/804，`auto_evo.enabled=false` 零随机零副作用）；01 L472/491/514 提及三层/可选但未明写默认关；02 L496 明确把物种目录/Auto-Evo 交给 04；07 多处提及但未见冲突 | 内容一致；01 缺“默认关”明示（VR-24 次要） |
| 经济 T0–T3 | 04 §3 L482–683 与 D-05 一致：T0 库存池/配方/最低库存派单、T1 每聚落 Market（16 商品 `GoodMap`、Q12 定点、speed 0.02/smooth 0.0075/置信度 +1/365）、T2 Coin 普通商品+价差商队、T3 税—国库—稳定度；不做一般均衡；运行期必须 tick（04 L30/495）；07 L133/160 提及 T0–T3；05/06 未展开 | 无冲突。04 L491–493 表格里的预算数字（≤0.05 ms/40 tick 等）属新增 `[推断]`，需主进程/13 章记账 |
| 联机 P2 锁步 | 05 §9 L689–693：P2 默认“主机排序的确定性合作锁步”，意图→排序者赋 `seq/commit_tick = host_tick + D (D=2)`→广播 `CommandBatch`→各端同 `step_world` 重算；断线用 `wb_save` 快照+切换+缓冲重放+Epoch；状态同步/权威主机仅备选；不做 P2P/预测回滚；07 L168 同；01/06 引用一致 | 无实质冲突。05 用 `IntentEnvelope`（L689）未在 R0 TYPE 表中，建议登记到 `wb_api` 或 `wb_net`（01 §11#9 已提） |
| Mod overlay / H01–H19 / I-01 | 06 §6.3 L740–788 给出完整 H01–H19 表（含 `HookDispatch`、`HookId`、H04 `sim.tick_begin`、H05 `phase_begin/end`、H08 `terrain.pre_change/changed`、H19 `capabilities.query`），§5 给出 RON 原型库/继承/Patch/五阶段；06 L71/88/635 明确 I-01 B adopted、C-lite deferred、不建 `wb_script`；I-02 未在 06 出现；07 L167/1085/1214 也写 wb_script deferred，但 Q-20 仍称“I-02 探索中”；01/05 把 wb_script 当作可选/在建原型，01 §8 仍称 I-01/I-02/I-03 open/exploring；03 L481/962 仍写“L1 沙箱后置”未标 deferred | **I-01/I-02 状态是跨册 P1 问题**（VR-09）：CONFLICT_ADJUDICATION §E 已裁 I-01 B adopted/C-lite deferred、I-02 B0 adopted/B1/C deferred/D rejected，01 §8、01 L589/1011–1013、05 L206/§3.5/§4、07 Q-20（L1085）需更新；03/05 需补 B0 权重表/可解释理由输出（I-02 verdict 回填 05/10/13/20） |

### 2.7 时间常量与“Storm”

- **10 tick/s、100 ms/tick、400 tick/年、240 tick/日**：01 L35/159–160、02 L37–38、03 L15/39、05 L275、06 L111、07 L394/950 均一致；`DAY_TICKS=240` 仅光照/HUD 日、与 `YEAR_TICKS=400` 不要求整除（01/05/06 写明）。
- **40 刻/月**：03 L42 写 `MONTH_TICKS=40（建议）[综合推断]`；05 L275 写“月结可按 `slot = hash(region_id) % 40` 摊到 40 刻”；01 L472 写“月/季/年（**40/120/400 tick**）”（把 120 当作季，而 R0 C-02/§2.1、DR-05 与 02 L38/04 L45 均为 1 季=100 tick）；04 §1.1 L45 行标题写“年/季/月”，但列内只给“400 tick=1 年；季=100 tick；日=240 tick”，**未写月=40 tick**；02 只有“四季各 100 tick”。→ 01 的 120 tick 是明确错误，04 的月=40 缺失，03 的 40 仍标“建议”而非冻结（VR-11）。
- **Storm/天气常量**：分册中没有 `WeatherKind` 13 种、雷暴/暴风雪/沙尘暴等时长与风力常量的专节；仅 01 L132、02 §7、04 §4.8/§8 与 07 红宝书零散提及；`research-weather-disaster-powers.md` 的 `Thunderstorm` 等表（含 240 tick 等字段）没有在 01–07 中形成跨册引用，主题 21 的覆盖缺口明显（见 §5、VR-19/VR-25）。

---

## 3. 数字与证据戳抽查（20 项）

> 抽查范围：01–07 中性能/内存/规模数字，对照 `PERF_BUDGET.md` §2.1 EV-P01…P16、`evidence-ledger.md` v1.1（INBOX 23:59 确认已合入）、`prototype-results.md`。判定：✓ 与 EV-P/PB 一致且带戳或明确指向；△ 数值/口径需修正；✗ 与权威契约冲突；○ 推算/估算但未带状态戳。

| # | 册:行 | 数字/说法 | 戳/来源 | 判定 |
|---:|---|---|---|---|
| 1 | 01 L318 | 1024² 全图 CA 1.79 ms（6.0×）、8T 0.404 ms、脏块动态 0.408 ms、笔刷 0.080 ms | EV-P01/P05/P03（【原型实测·开发机】） | ✓ |
| 2 | 01 L320 | 空间查询 1.03–1.11 µs/次（EV-P08）；2,000 人全查 2.1–2.2 ms | EV-P08，外推有标注 | ✓ |
| 3 | 01 L321 | 短 A* median 8.6 µs / p95 27.8 µs（EV-P10）；长 A* median 381 µs、扩展中位 2525（EV-P11）；流场建场 1.96 ms（EV-P12） | EV-P10/11/12 | ✓ |
| 4 | 01 L317–327 | 阶段预算 0.05/0.30/1.00/0.80/0.25/0.60/0.40/0.20/0.40，2b 0.50–0.60，总 4.5–4.6，GAP-P17 待裁决 | PB §3.3 旧版，未按 R0 C-04 重分配（R0：0.05/0.80/0.75/1.00/0.25/0.40/0.35/0.15/0.25，合计 4.00，GAP-P17 已关闭） | ✗ |
| 5 | 02 L171 | EV-P03 动态 0.408 ms / 静止 2.1 µs / 降雨 0.773 ms / 笔刷 0.080 ms；与全量逐字节一致 | EV-P03；带 `[波动]` | ✓ |
| 6 | 02 L173 | EV-P05 并行 2/4/8/20 线程 1.60×/2.77–3.02×/4.65–5.25×/6.38–6.89× | EV-P05；逐字节一致 | ✓ |
| 7 | 02 L712 | 16 活跃块 ≈0.82M 次运算 → 0.3–0.8 ms；64 块 1.1–3.3 ms | `[推断]`/专题 03 §P8；带推断标记 | ✓（推算已标） |
| 8 | 02 L791–800 | environment 0.30 ms；2b 0.5–0.6 ms 待批准，总 4.0→4.5–4.6 ms；cycles 0.40 ms | 旧 PB/草案 13；与 R0 C-04 冲突 | ✗ |
| 9 | 03 L87–98、L868 | 阶段预算 0.05/0.30/1.00/0.80/0.25/0.60/0.40/0.20+0.40；路径 ≤0.50 + 效用/规则 ≤0.30 | 草案 13/专题 05/06 旧初始值；与 R0 C-04 冲突 | ✗ |
| 10 | 04 L50/103/124/137、附录 L187/L254 | cycles 0.40 ms；9 阶段总预算 4.00 ms；阶段 7 P95 ≤0.40 ms | 旧 PB §3.3；与 R0（cycle 0.35 ms、8 阶段）冲突 | ✗ |
| 11 | 05 L428 | “1024² = 1,024 块 × 32 KiB = 16 MiB；2048² = 4,096 块 × 32 KiB = 64 MiB” | 算术错误：16 B/格×1024 格/块=16 KiB/块；1024×32 KiB=32 MiB（应为 16 KiB 或 16/32 MiB） | ✗（✗算术） |
| 12 | 05 L437 | 空间哈希构建 3.29 ms（32.9 ns/点）；查询 1.03–1.11 µs（74×）；动态 46.6 ns/op（1 万移动 ≈0.47 ms） | 【实测·sim-core】EV-P07/08/09 | ✓ |
| 13 | 05 L572 / L799 | 局部笔刷 0.080/0.124 ms（24.5×/57.4×）；EV-P01/P02 1.79/7.74 ms；调度 0.705/0.103 ms | EV-P03/04/01/02/15【实测·sim-core】 | ✓ |
| 14 | 05 L449/462 | 热层 16 MiB（1,048,576×16 B）；EcoDynamic ≤3 MiB；元素层 ≤4 MiB（典型 <0.2）；2048² 典型 72–90 MiB、最坏 ≈101 MiB | 【推算】/A-01/A-02；与 R0 C-04/MEM-02/03 一致 | ✓ |
| 15 | 06 L269 | 10 万实体 SoA 14 列×56 B=5.34 MiB；手写编 1.22/解 1.38 ms【原型实测·开发机 EV-P14】 | EV-P14；与 PB 一致 | ✓ |
| 16 | 06 L269 | “百年事件账本：热段近 2 年约 24 万条约 8 MB、温段 20 年约 25–40 MB、冷段约 60–120 MB” | 标 `【报告估算】`，无 EV-P/EV 编号，无 fixture | ○（合理但未入台账，建议标 `[推算]`+依据） |
| 17 | 07 L413–423 | EV-P01…P16 汇总表（1.79/7.74 ms；0.408/0.982；2.1/8.1 µs；0.773/1.54；0.080/0.124；线程加速；3.29 ms；1.03–1.11 µs；8.6/381 µs；1.96 ms；109/96.3/0.895/40.5 ms；1.22/1.38 ms；0.705/0.103 ms） | 逐项与 PERF_BUDGET §2.1 一致，标【原型实测·开发机】 | ✓ |
| 18 | 07 L425 | 0.30/1.00/0.80/1.0/0.5–0.6 单列，总 4.5–4.6；并把元素层写为 `GAP-P18` | 旧 PB；GAP 编号错（元素/气候为 GAP-P15，GAP-P18 为整机基准） | ✗ |
| 19 | 07 L394 | 10 tick/s 下 100× 目标 = 每步 ≤1 ms | 由 10 tick/s 推导，正确；带 `speed_achieved` 提醒 | ✓ |
| 20 | 04 L52 / L491–493 / L932 | 市场 ≈1 KiB→0.2 MiB；T1 ≤0.05 ms/40 tick；`bench_life_event_10k` <0.3 ms/tick | 标“目标/专题 09 P9/P10/研究稿 §5.3”，非实测 | ○（目标值可接受，但未带状态戳，建议统一加 `[目标]`/`[推断]`） |

**结论**：EV-P01…P16 的实测数字在 01/02/05/06/07 中被引用时基本准确且带“【原型实测·开发机】”或 EV-P 编号；**问题集中在两类**：① 阶段预算仍引用 PERF_BUDGET §3.3 的旧 9 行分配，与 R0 C-04 冲突（5 册、约 15 处）；② 少数自算/估算数字未带状态戳或算术/编号错误（05 L428、03 L884、07 L425 的 GAP-P18、06 事件账本估算、04 若干目标值）。未发现把前作旧规则（如 `9600 万`、`MAX_TOWNS=48`、`6 texel/格`、16×16 营地锁区）当前作基线使用的现象；07 对 L-xx/K-xx 的引用均有 `L-xx`/`K-xx` 标识与出处。

---

## 4. 锚点抽检（跨册 20 条回读）

方法：从 01–07 中抽取 20 个跨 `repos/` 的 `项目:路径:行号` 锚点，核对文件存在性与行号范围（行数≥上界），并对其中 10 条回读上下文核对符号/语义。另对全量 553 个唯一 repo 锚点做路径解析（见下）。

| # | 册 | 锚点 | 文件/行号核验 | 语义核验 |
|---:|---|---|---|---|
| 1 | 01 | `01-ashfolk:src/simulation/simulation.ts:45-46` | 存在（969 行） | ✓ 45–46 行 `MAXIMUM_REAL_SECONDS=0.25`、`MAXIMUM_TICKS_PER_ADVANCE=40` |
| 2 | 01/02/03/05/07 | `20-powder-toy:src/simulation/Simulation.cpp:3132-3136`（235KB 热路径分配） | 行号存在但**内容不符**：3132–3136 为 `flood_water` 调用；`new char[XRES*YRES]` 实际在 **700 行**（函数 692–762），XRES=612、YRES=384 → 235,008 B | ✗ 失准（应对齐 `Simulation.cpp:692-702` 或 `700-702`） |
| 3 | 02 | `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` | 存在（120 行） | ✓ 循环赋值无 break 的“后匹配覆盖”语义可回读 |
| 4 | 02 | `01-ashfolk:src/simulation/world/water-recomputation.ts:11,101-117` | 存在（435 行） | ✓ 静默 0.7 s 后全图重算（QUIET_SECONDS_BEFORE_RECOMPUTE）可回读 |
| 5 | 02/04 | `23-thrive:src/auto-evo/MichePopulation.cs`、`steps/CalculatePopulation.cs` | 路径不完整：实际为 `src/auto-evo/simulation/MichePopulation.cs`（383–445）与 `src/auto-evo/steps/CalculatePopulation.cs`（67–69） | △ 部分册写对（04 附录 L418/L421、07 L1325），01 L477/02 L1033/04 附录 L408 写短 |
| 6 | 03 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:729-882` | 存在（4,258 行） | ✓ 固定步/多跑刻逻辑区段 |
| 7 | 03 | `27-neighborly:src/neighborly/life_event.py:288-331` | 存在（473 行） | ✓ LifeEvent 公式/流程区段 |
| 8 | 03 | `16-veloren:rtsim/src/data/actor.rs:43` | 存在（845 行） | ✓ `SimulationMode` 枚举（Simulated 等） |
| 9 | 04 | `33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44` | 存在（112 行） | ✓ 评语持久化注释与 `LlmCommentStore` 定义 |
| 10 | 04 | `04-songs-of-foss:sote/game/entities/world.lua:137-148` | 存在（775 行） | ✓ 经度错峰 `settled_provinces_by_identifier[timz]` |
| 11 | 04 | `27-neighborly:src/neighborly/helpers/relationship.py:74-97,206` | 存在（251 行） | ✓ 关系边/remove_social_rule 缺陷区段 |
| 12 | 05 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` | 存在（480 行） | ✓ 拓扑/系统管理相关 |
| 13 | 05 | `17-project-alice:src/gamestate/system_state.cpp:4937-5570` | 存在（6,932 行） | ✓ 并行 buffer→串行 apply 区段 |
| 14 | 05 | `23-thrive:src/auto-evo/AutoEvoRun.cs:53-89` | 存在（810 行） | ✓ 默认随机种子构造（`new XoShiRo256starstar().Next64()`） |
| 15 | 06 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158` | 存在（446 行） | ✓ 快照/存档核心区段 |
| 16 | 06 | `31-neomodloader:services/InstalledMod.cs:76-85` | 存在（139 行） | ✓ “NML cannot unload a mod…” 注释与 RestartRequired |
| 17 | 06 | `18-cataclysm-dda:src/item_factory.cpp:4674-4835` | 存在（5,434 行） | ✓ MIGRATION 思想区段 |
| 18 | 07 | `02-gaia-maker:src/planet/misc.rs:118-121` | 存在（172 行） | ✓ `ConstantDist` 上下界相同 `random_range(mean-d..=mean-d)` |
| 19 | 07 | `07-keeperrl:check_serial.sh:1-20` | 存在（32 行） | ✓ 序列化字段对比脚本 |
| 20 | 07 | `26-worldengine:worldengine/simulations/precipitation.py:31-45` | 存在（109 行） | ✓ `_calculate` 仅值噪声，无雨影实现 |

**全量解析补充**：从七册提取到 553 个唯一 repo 锚点，按 `repos/<id>/<path>` 精确解析 520 个命中；33 个未精确命中中，绝大多数是带 `.../` 的缩写锚点（如 `.../sim.rs:1356`）或 `reports/.../REPORT.md` 类锚点，少数是路径层级省略（`23-thrive:src/auto-evo/...`、`01-ashfolk:src/terrain-editing.ts` 实为 `src/simulation/world/terrain-editing.ts`、`03-worlds:DecisionLoader.cs`、`04-songs-of-foss:sote/game/world-loader.lua` 实为 `sote/game/scenes/world-loader.lua`）。整体锚点质量高；需修正的主要是 `Simulation.cpp:3132-3136`（重复出现在 01 L92/L780、03 L890、05 L445、07 L812/L1380）与 4 处省略路径的 Thriv/Ashfolk/Worlds 锚点（VR-14）。

---

## 5. 可施工性与缺口

### 5.1 每册接口/数据结构/伪代码/参数表/测试

| 册 | 代码块 | 表行 | 接口/结构 | 参数/公式 | 测试/验收 | 评价 |
|---|---:|---:|---|---|---|---|
| 01 | 8 | 364 | 六层架构、crate 表、`Command/Intent/PublishedFrame/ScriptHost/PassGrid` 草图、`step()` 门面 | 时间常量、三档原型参数、预算表 | §10 验收清单（23 项）、P0–P3 门禁 | 可施工；需按 R0 修类型名/预算/crate 依赖 |
| 02 | 14 | 354 | `CellFields/ChunkHot/ChunkWarm/Chunk`、`FieldDef`、`EcoDynamic/ElemChunk`、`WorldMap::edit/rehydro`、`classify_biome`、元素层表 | 生成 17 步、气候、群系规则、元素反应/相变、`p=v/40` | §9.3 测试 T-WG-01…26、基准 `bench-*` | 可施工；字段布局/元素层需与 R0 对齐；群系语义待裁 |
| 03 | 28 | 147 | `SystemId/FreqSpec/Stagger/due`、实体表、`Intent` 抢占、Job/Reservation、寻路 `PassGrid/PathQueue`、流场结构 | 时间常量、分频表、AI 分层阈值、A* 384/2048、流场缓存、LOD 四档 | §9 性能/可观测/验收（7 条判据、demo 剧本 V1–V6） | 可施工；预算/SystemId/RNG 需改；`1 万格` 笔误 |
| 04（+附录） | 7+29 | 272+382 | 四层模型（个体/聚落/政权/世界史）、`Realm/Settlement/Market/GoodMap/Price/TaxLedger`、`SpeciesPrototype/NicheNode`、`EventRecord/ChronicleEntry/LifeArchive` | T0–T3 价格/税/战争/外交/生态/幸福度参数、周期表（40/100/120/400/4000）、LLM 预算 | 附录 C 验收/测试矩阵、附录 D 基准命令、§9 预算、O-04-01…12 | 结构最完整之一；cycles/9 阶段预算、群系语义、术语需同步 |
| 05 | 14 | 227 | 12 条铁律、三层混合存储、8 阶段 `step()` 骨架、`Scratch`、并行模型、`FrameDelta`、GPU 边界、联机接口 | 时间/倍速、分频/相位、线程模型、SIMD/确定性、内存表、渲染预算 | §10 基准/CI、§11 A/B/C 权衡、M1–M13 Must 清单 | 可施工；crate 表/字段表/9 行预算/时间轮需同步 |
| 06 | 20 | 274 | WBSV 容器/TOC/段表、读档九步、NWRP v1、RON 原型库阶段 0–5、Patch 语义、规则 DSL、H01–H19、`HookDispatch`、事务式启用 | 校验/指纹/压缩/热重载/版本四层、存档预算 | SAVE-T01…T07、REPLAY-T、MOD-T01…T16、CI 分层 | 可施工性最强的册之一；段表是 P0 阻塞项 |
| 07 | 10 | 577 | `verify` 流水线、16 crate 依赖图、`docs/contracts.yaml`、43 项目矩阵、66 条 RB 红宝书、M0–M6 门禁 | 基准锚点、门禁阈值、停止规则 | §7 M0–M6 门禁总表、MUST-01…09/SHOULD/NICE | 工程化指导清晰；预算脚注/crate 表/I-02 需同步 |

**对 R1 章节的指令清晰度**：
- 02 §10（L858–881）给出 20 条“草案 03/04/13 必须修改之处”，并指明依据与目标文件；04 §10/附录 E 给出 12 条开放项及建议；06 §11 给出 10 条；07 §8 给出 10 条；05 §11.2 给出 10 条——对 R1 作者可操作性强。
- 不足：① 各册按“主题”而非 R1 章号组织，01 §9 的“各册地图”提供了主题→章号映射，但 02/03/05/06/07 未逐条按“章号+节号”给出修改清单（如 02 只列“草案 03/04/13”未列 R1 章 03/04/12/13/19 的分工）；② 未按 R0 §5.1 用 `〔R0:…〕` 引用，R1 作者需要自己回查 R0 行号，易造成二次漂移；③ 04 的 O-04-03 与 01 §11#9 仍称段号未定，会误导 R1 12/24 章；④ 05 §11.2#1 仍说 PERF_BUDGET 缺失（已过时），会把 R1 作者带向旧预算。

### 5.2 专题覆盖缺口（尤其 15/18/19）

| 专题/章 | 分册覆盖 | 缺口 |
|---|---|---|
| **15 战斗、健康、物品与建造**（`themes/15-…`） | 01 §9 只列“各册地图”指向主题 15；03 L367 提“伤害/抗性在数据层”；04 只有宏观战争轮次（L1264）与饥荒/瘟疫接口 O-04-06；05 L160 只写阶段 6“战斗结果”；06/07 只在存档/红宝书中提战斗在途与血量 | **无专节**：伤害类型×护甲通道矩阵、Wound/健康模型、物品/装备/建造阶段、战斗确定性/抢占/寻路、建筑占地与 15 章接口均未在 01–07 展开；R1 05/07/10/20/21 章需直接回读 theme 15 与 `research-content-creature-rules.md` §4.1 |
| **18 地图生成/编辑器**（`themes/18-…`） | 02 §3（17 步生成、子种子、`rehydro`）、§6（群系）；06 §8.2（编辑器最小工作台、PNG+sidecar、撤销/重做、覆盖层）；01 L474（生成管线）；07 矩阵 | 缺少“18 章生成器/编辑器 API 契约”的集中指南（如 `WorldGenSpec`/`Style`/多风格、编辑器命令、导入导出、地图与存档/内容哈希关系）；02 §9 的 `bench-gen*` 与 06 编辑器只在各自册出现，未互相引用 |
| **19 渲染/UI/上帝工具**（`themes/19-…`） | 01 §6.4（Bevy 版本/像素相机/渲染栈）、02 §8（表现层边界/覆盖层/调试/LOD 阈值）、05 §8（GPU 仅视觉/内存/预算）、06 §8.2（编辑器/UI/调试面板）、07 红宝书 ART/性能 | 没有单册系统覆盖 10 章渲染管线、11 章 UI/图标/覆盖层、21 章神力 `PowerOp` 的完整参数表；`PowerOp/PowerHandler/OverlayLayer/Tool/Pickable/DebugPanel` 只在 01/05/06 零散出现；`WeatherKind` 视觉映射（21/19）缺失 |
| 20 内容/图鉴与规则 DSL | 06 §5（RON 原型库/继承/Patch/规则 DSL）、03 §4–§5（AI/规则） | 缺完整 `CreatureDef/RuleDef` 字段表与 20 章交互矩阵（只给接口与原则） |
| 21 天气/灾害/神力 | 02 §7（元素/火/水）、04 §4.8/§8（蝗灾/灾害链）、06 段表、07 矩阵 | 缺 `WeatherKind` 13 种、`WeatherCell` 表、灾害 FSM、41 项神力清单与 Storm 常量；`CONTRACTS-R0` 已将 `C-04/ENV-01` 天气子帽 0.13 ms 与 21 章绑定，分册未展开 |
| 22 叙事/24 LLM | 04 §5–§7（最完整）、01/06 引用 | 较完整；04 的 EventRecord/ChronicleEntry 与 06 段 14/21/22 需以统一段号对齐 |
| 23 联机/Mod | 05 §9（锁步/接口）、06 §6（Mod/钩子/事务启用） | 基本覆盖；缺 23 章 Mod 兼容表与 SystemId 分配算法细节（R0-OPEN-08 仍待 23） |
| 25 美术 | 01 §6.4、07 矩阵/红宝书 ART | 仅零散；无动画/图集/许可/量产管线专节（可由 R1 25 章与 `ART_CONTENT_PIPELINE_PLAN.md` 承接） |

**判断**：作为“参考架构/底层/时间实体 AI/宏观/架构性能/数据存档/工程化”七册，主题覆盖总体合理；但 **15 战斗健康** 是明显空白，**18/19/21** 只有分散接口而无集中施工指南，建议主进程在 R1 分工中明确“这些章直接回读对应主题 + 蓝图研究稿，不以 01–07 为唯一输入”，并可在 01 §9 或 27 章补一张“分册→专题→R1 章”的覆盖矩阵。

---

## 6. 问题清单（VR-01…VR-25）

> 级别：P0＝阻塞 R1 或导致返工；P1＝跨册实质不一致，须在波 1/2 前修；P2＝口径/质量/可追溯性改进。责任方中“主进程”＝需裁决/合并契约；“分册作者”＝可打回 SendMessage 修订；“R1 章 owner”＝在对应蓝图章落实。

| 编号 | 级别 | 问题 | 涉及册/节 | 修法 | 责任方 |
|---|---|---|---|---|---|
| **VR-01** | P0 | 存档段号三套并存：R0 C-03/SAVE 0–22（0 magic/1 header_toc/…/10 chunks_state/…/17 mods/18 terrain/19 patches/20–22）、DB §4.6 0–19 旧编号 + 20–28（含 23 weather_hazard、24 faith_myth、25 elem_layer、26 ops_receipts、27 ecology、28 edit_history）、06 §3.3 0–22 混合表（0 header+TOC/1 meta/…/10 terrain/11 chunks_state/12 mods/13 patches/…/17 ops/18 checksums/19 reserved_ext）。04 O-04-03、01 §11#9 仍称 21/22 未冻结 | 06 §3.3 L239–267、§11 O-06-1 L1061；04 §7 L1195/§10 L1309/附录 L275；01 §11#9 L987；07 Q-14 L1079 | 主进程先裁定唯一段表（建议 R0 0–22 为骨架、吸收 DB 23–28 的需求到 16C/16D/18C/18D/11/16B，随后 R0 升 v1.0 并写变更记录）；06 重写 §3.3 并删除“本册权威段表”字样；01/04/07 删除“未冻结”旧句并引 R0 行号 | 主进程裁决；分册作者改文 |
| **VR-02** | P0 | 阶段预算两套：01/02/03/04/05/07 仍用 PERF_BUDGET §3.3 旧 9 行（0.30/1.00/0.80/0.25/0.60/0.40/0.20/0.40，2b 0.5–0.6 单列，总 4.5–4.6，GAP-P17 待裁）；R0 C-04/STG 已重分配 8 阶段合计 4.00（2a 0.30+2b 0.50=0.80；perception 0.75；planning 1.00=0.30+0.70；move 0.40；cycle 0.35；event 0.15；publish 0.25）并关闭 GAP-P17；07 还把元素层误标 GAP-P18 | 01 §3.3 L313–327/L463；02 §9 L791–800；03 §1.3 L85–98/L868；04 §1.1 L50/§1.4 L103/L124/L137、附录 L187/L254；05 §3.3 L164/§11.2#2/#8；07 L425/Q-11 L1076 | 主进程确认 R0 C-04（或发布修订版）；确认后各册统一改引 R0 C-04/STG-* 行号，删除 2b 单列与“4.5–4.6/9 阶段/路径 ≤0.50”旧写法；07 L425 改 GAP-P15；04/05 的 cycles 0.40 改 0.35 | 主进程裁决；R1 13 章 owner；各分册作者 |
| **VR-03** | P0 | 16 B 热层注册表多口径：02 §1.2 用 `owner` 在前的自排偏移、`state[7:4]` 列开放项（未批准前恒 0）；05 §5.1 只列 11 字段 + 1 B 填充（无 `resource`）；01 §11#4/#5 仍把 `resource`/`state[7:4]` 当开放项；R0 C-01/DB C-01 已冻结 12 字段含 `resource`、零填充偏移（`biome 0, resource 1, elev 2, …, owner 12–15`）、`state[7:4]=stage`、`flags.SNOW` | 02 §1.2 L55–87、§11#1/#6 L889/L894；05 §5.1 L116；01 §11#4/#5 L982–983；04 附录 L139 与 07 L158 已按 12 字段（无需改） | 主进程确认 R0 C-01 为唯一权威；02 按 R0 重写 §1.2 的 `TerrainBase` 偏移/字段表与 `CellFields` 代码片段，关闭 §11#1/#6；05 L116 改为 12 字段无填充；01 L982–983 改为“已由 R0 关闭” | 主进程裁决；02/05/01 作者 |
| **VR-04** | P0 | R0 契约未被任何分册引用（0 处 `〔R0:…〕`），且 R0 自称“冻结候选 v0.1，需主进程确认”、DB 仍称“CONTRACTS-R0 当前不存在”；导致各册继续用旧 PB/旧段表/旧口径 | 01–07 全册；R0 §0/§5.1/§7 R0-OPEN-01；DB 摘要 | 主进程把 R0 与 DB 合并为唯一 v1.0 并在 INBOX/SHARED_CONTEXT 宣布生效；各册做一次“引用行号”pass（至少覆盖字段/SystemId/crate/段号/预算/类型表），R2 以“引用可解析+四表一致”门禁 | 主进程；各分册作者；R2 审校 |
| **VR-05** | P1 | crate 名单/依赖四版互异且偏离 R0 C-03/CRATE-01…14：01 10+5（含 wb_engine；wb_world→wb_path；wb_save 无 wb_world）；05 14 个但 wb_api→wb_data、wb_world 缺 wb_api、wb_path 仅 core、wb_net/narrative 缺 wb_save、wb_data 缺 wb_api；06 子集（wb_narrative 依赖含 wb_save，正确）；07 16 个（多 wb_replay、wb_testkit；wb_net→wb_replay；wb_narrative→wb_data）；04 写 wb_narrative 只依赖 core+api | 01 §3.2 L261–284；05 §3.5 L194–209；06 §1.3 L88–98；07 §1.3.1 L104–170；04 L85–88 | 主进程裁定官方 crate 表（建议 R0 14 crate；wb_replay 并入 wb_save/wb_headless 或走 CONTRACT-CHANGE 升版；wb_testkit 作为 dev-only 不入正式图；wb_engine 并入 wb_api::runner）；各册按官方表重写依赖列，CI `cargo tree` 断言保持 | 主进程裁决；01/05/06/07/04 作者 |
| **VR-06** | P1 | wb_api 纯类型命名/字段分歧：01（`Command{seq,tick,issuer,kind}`、`Issuer::{Player,Script,Net,Narrative,System}`、`Intent` 枚举、`PublishedFrame/SnapshotView/Delta/ScriptHost/ObservationView/EntityId`）；05（`Command{client,seq,commit_tick,issuer,body}`、`Intent{entity,phase,order_key,priority,body}`、SnapshotView/Delta/FrameDelta 混用、PowerHandler）；06（WorldView、HookId/HookCtx/HookDispatch、CommandOutbox/Fuel）；07（`GameCommand`、`Reach::{Reachable,Unknown,Unreachable}`）；与 R0 TYPE-01…22（FrameDelta/ViewSource/WorldView/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel/Observation/Intent{actor,kind,…}/Command{seq,commit_tick,issuer,kind}/CommandBatch/StateHash/SnapshotSource/HookHost/HookId/SaveSectionProvider/EntityView/Cue/Aabb/Cell/TargetRef、`Issuer::{Local,Player(PeerId),Mod(ModId),Narrative(NarrativeId),Replay}`、`PermId`）不同 | 01 §3.4 L351–384；05 §3.3–§3.6 L169–175/L256；06 §1.3 L93/L805；07 L120–121/L155–156 | 主进程确认 R0 C-03/TYPE 为唯一真源；01/05/06/07 统一类型名与公共字段（只可加私有辅助）；`GameCommand`→`Command`、`SnapshotView/Delta`→`WorldView/FrameDelta`、`ScriptHost` 保留为脚本端口但 `HookHost` 按 R0；给旧名标“deprecated 别名”并走 WB_API_VERSION | 主进程裁决；01/05/06/07 作者 |
| **VR-07** | P1 | SystemId 无统一数值/名称：05 L120 采用 DB 1–30 命名（含 BATTLE/IGNITE/WIND/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN 等），各册用法 `SystemId::WorldGen/Elem/BATTLE/LIFE/Rule/Narrative` 与 R0 C-02/SYS 十六进制表（WORLDGEN/ELEM/LIFE_EVENT/NAMING/…）不逐字一致；03 只定义 `SystemId(u16)` 无表 | 05 §5.1 L120；02 L286/L649；04 L364/L401/L438/L925；06 L414/L628；03 L106；01 §3.2 | 主进程裁定：R0 C-02/SYS 为唯一表，DB §4.2 的 1–30 仅作历史；需要补充的 `WIND` 等走 CONTRACT-CHANGE（R1-ch03 INBOX 23:55）；各册把自造名改成 R0 常量 + 行号引用 | 主进程；各分册作者 |
| **VR-08** | P1 | RNG 派生签名与 salt/ctr 冲突：R0 C-02/§2.4 为 `derive_seed(seed,sys,entity,tick,salt:u64)` + 固定 `SaltTag`、无计数器；06 L129/147 正确采用；03 L183 写“单调计数器作 salt”；05 L612 `stream(..., salt, ctr)` 用 `ctr`；01 L345 `salt: u32` | 03 §1.7 L183；05 §7.1 L612；01 §3.4 L345；06 §1.2 L129–150（范本） | 统一到 R0/HASH-01 的 `stream(seed, sys, entity, tick, salt)` 与固定 `SaltTag`；若需局部多次抽样，明确“由 `Rng` 内部状态顺序推进”，不得把计数器混入种子；01 的 salt 类型改 `u64`/`SaltTag` | R1 内核/03/05/01 作者 |
| **VR-09** | P1 | I-01/I-02 状态回填陈旧：01 §8.2 称 I-01 “exploring，尚未裁决”、§8.3 称 I-02 “open，尚无探索”、§8.4 I-03 open；01 L589/L1013 仍把 `wb_script` L1 沙箱原型列为 Nice；05 L206/§3.5/§4 仍把 wb_script 作可选实现；03 L481/L962 未标 deferred；07 Q-20 L1085 称“I-02 探索中”；CONFLICT_ADJUDICATION §E 已裁 I-01 B adopted/C-lite deferred、I-02 B0 adopted/B1/C deferred/D rejected；06 L71/L635 正确 | 01 §8 L811–842、L40/L589/L612/L984/L1011–1013；05 L206/§3.5/§4；03 L481/L962；07 Q-20 L1085；06 L71/L635（范本） | 01 §8 全面重写为“I-01 B adopted、C-lite deferred；I-02 B0 adopted、B1/C deferred、D rejected；I-03 待裁”；01/05/03 标注 `wb_script` deferred（不建 crate、不公开 ABI）；07 Q-20 更新 I-02 B0；03/05/04 补 B0“离线调参→固化可读权重表→纯 Rust 确定性求值→可解释理由”回填（I-02 verdict 要求 05/10/13/20） | 分册作者（01/03/05/07）；主进程确认 I-03 状态 |
| **VR-10** | P1 | 群系判定语义与 D-07 冲突：02 §6.1 L498–515 与 §10 L876 采用“`priority` 降序 + 命中即 `break` + fallback”；04 L861 ECO-01 写“显式 priority 唯一；命中即 break；rocky-wasteland 语义由 priority 体现（不再后匹配覆盖）”；D-07 要求“后者覆盖（最后匹配者生效；rocky-wasteland 必须首位）”，01 L574 亦写“后者覆盖”；R1-ch04 INBOX 23:55 已上报冲突、r1-ch03 按“seq 升序不 break 后者覆盖”写 | 02 §6.1 L498–515/§10 L876；04 §4.9 L861；01 L574；D-07；R1-ch03/ch04 INBOX | 主进程裁决唯一语义（建议采纳 D-07“后者覆盖”+ 明确的 fallback 首位规则，或修订 D-07）；裁决后同步 01/02/04/03/04 章与 `biomes.ron` 校验测试（可达性/唯一 priority/遮蔽报告） | 主进程裁决；02/04/01 作者 |
| **VR-11** | P1 | 时间常量：01 L472 写“月/季/年（40/120/400 tick）”，把 120 当季；R0 C-02/§2.1、DR-05、02 L38、04 L45 均“1 季=100 tick”（120 是议案发起等周期）；04 §1.1 L45 行题“年/季/月”却只给“日=240 tick”，未写月=40 tick；03 L42 `MONTH_TICKS=40` 仍标“建议 [综合推断]” | 01 L472；04 §1.1 L45；03 L42；05 L275；02 L37–38 | 01 L472 改“月/季/年（40/100/400 tick）”，120 移到“议案/聚落等”说明；04 L45 增“月=40 tick”；03 L42 标“已由 R0 C-02/§2.1 冻结”；全册统一 10 tick/s、400 tick/年、240 tick/日、40 tick/月 | 分册作者（01/03/04）；主进程确认 |
| **VR-12** | P1 | 人口口径/术语混用：DB P0-2 默认档 = 2,000 具名 + 20,000 **统计群体**，**抽象乡民仅压力档**；01 L459/L570 写“20,000 有 ID 的抽象乡民/2 万抽象”，02 L784/L808 写“抽象人口”，04 §1.1 L48/L70/L147/L447/L913 用“抽象乡民”指默认 20,000（O-04-05 已上报）；01 L313 与 05 §11.2#9 又用“统计群体”；03/04/05/07 表格多用“统计群体/抽象人口” | 01 L459/L570/L313；02 L784/L808；04 L48/L70/L147/L447/L913、O-04-05 L1311/附录 E.5；05 §11.2#9 L862 | 主进程确认术语（`统计群体（LOD2/GroupAgent）` 与 `抽象乡民（AbstractCitizen，仅压力档）` 定义见 04 附录 E.5）；01/02/04 默认档统一改“统计群体（20,000）”，压力档才用“抽象人口/乡民（200,000，HUD 显式标注）”；术语表登记 | 主进程；01/02/04 作者 |
| **VR-13** | P1 | 数值/算术/编号错误：05 L428 “1,024 块 × 32 KiB = 16 MiB；4,096 块 × 32 KiB = 64 MiB”（应 16 KiB/块；32 KiB×1024=32 MiB）；03 L884 “默认档 1 万格 + 2,000 具名个体”（应 1024²≈105 万格）；07 L425 把元素层预算误写为 GAP-P18（应 GAP-P15） | 05 §5.1 L428；03 §9.2 L884；07 §1.7 L425 | 05 改“16 KiB/块（16 B/格 × 1024 格）= 16 MiB；4,096×16 KiB=64 MiB”；03 改“1024²（1,048,576 格）”；07 改 GAP-P15 并同步 PERF_BUDGET 编号 | 分册作者（05/03/07） |
| **VR-14** | P1 | 证据锚点失准：`20-powder-toy:src/simulation/Simulation.cpp:3132-3136` 指向 `flood_water` 调用，非分配处；`new char[XRES*YRES]`（235,008 B）实际在 `Simulation.cpp:692-702`（700 行），XRES=612/YRES=384；另 `23-thrive:src/auto-evo/MichePopulation.cs`、`CalculatePopulation.cs` 缺 `simulation/`、`steps/` 层级（01 L477、02 L1033、04 附录 L408；04 附录 L418/L421 与 07 L1325 写法正确），`01-ashfolk:src/terrain-editing.ts` 实为 `src/simulation/world/terrain-editing.ts`，`04-songs-of-foss:sote/game/world-loader.lua` 实为 `sote/game/scenes/world-loader.lua`，`03-worlds:DecisionLoader.cs` 实为 `.../Decisions/Decision Generation/DecisionLoader.cs` | 01 L92/L780/L477/§1105；03 L890；05 L445；07 L812/L1380；02 L1033；04 附录 L408 | 统一改为准确路径与行号（powdertoy 用 `Simulation.cpp:692-702` 或 `700-702`；其余补全目录层级）；R2 `check-anchors` 纳入自动校验 | 分册作者（01/03/05/07/02/04） |
| **VR-15** | P1 | 过时状态文本：05 §11.2#1 仍称“`PERF_BUDGET.md` 缺失（阻塞）”；01 L979 称“EV-P 未合入 evidence-ledger §8”（证据台账 v1.1 已合入 §7.2，INBOX 23:59）；05 L854 同；07 §8 第 2 行仍以“已产出但清单未更新”表述（部分正确，但未反映 v1.1 已合入与 GAP-P17 已由 R0 关闭）；各册 EV-P 编号有的称“§8”有的称“§2.4/§7.2” | 05 L854/§11.2#1；01 L979；07 §8 L1239；06 §12.2（EV-P 表节号） | 更新为当前事实：PERF_BUDGET v1.0 + evidence-ledger v1.1 已合入 EV-P01…P16（§7.2），GAP-P17 由 R0 §4.2.1 关闭、GAP-P15/P18 待实测；统一 EV-P 表节号叫法 | 分册作者（05/01/07/06） |
| **VR-16** | P2 | 时间轮桶数 4096（01 L1006、03 §1.5 L137+）vs 1024（05 L343/L879）；R0 未冻结桶数 | 01 L1006；03 §1.5；05 L343/L879 | 主进程在 R0 C-02 或 13 章补一句冻结（建议 4096，覆盖 10.24 年）；05 改 4096+overflow；03/01 引同一行 | 主进程；05/03 作者 |
| **VR-17** | P2 | 阶段名称/9 阶段残留：01 用 `World/Commit/Periodic/Events & Publish`；04 用 `commit/cycles/events` 并写“9 阶段”；05 L164、07 L425、04 L124 保留 9 行旧预算口径；R0 为 `Command/Environment/Perception/Planning/Adjudicate/Move/Cycle/Event`（Publish 为 I/O 子步） | 01 L304–311；04 L96/L124；05 L164；07 L425；02 L797–800 | 全部改为 R0 阶段名与“8 阶段 + Publish I/O 子步”，删除“9 阶段/9 行”表述或标“历史对照（已废弃）” | 分册作者（01/02/04/05/07） |
| **VR-18** | P2 | L1 定义措辞：03 L182/05 L842 写“同线程数”是 L1 条件；06 L80 写“与线程数无关”；R0 GATE-03 为“同线程数；1T vs 8T 亦一致” | 03 L182；05 §11.1 L842；06 L80；02 L143 | 统一表述为“L1：同构建×同平台×同种子×同命令×同 data_hash → 逐字节一致；线程无关（1T/8T 同哈希）作为 L1 门禁子项”，并引 R0 GATE-03 | 02/03/05/06 作者；主进程确认 |
| **VR-19** | P2 | 主题覆盖缺口：15 战斗/健康/物品/建造无专节；18 地图生成/编辑器仅 02 §3+06 §8.2；19 渲染/UI/神力仅分散（01 §6.4、02 §8、05 §8、06 §8.2）；21 天气/灾害/神力 `WeatherKind`/Storm 常量缺席 | 01–07 全册（见 §5.2） | 在 01 §9 或 27 章增“分册→专题→R1 章”覆盖矩阵，明示 15/18/19/21/25 直接回读主题（`themes/15…`、`18…`、`19…` 与 `research-weather-disaster-powers.md`）；R1 05/10/11/18/19/20/21 章按主题取料；可另出补册 | 主进程排期；R1 对应章 owner |
| **VR-20** | P2 | EXTRA_INDEX 未登记 01/02/03/04 主文（05/06/07 主文、04 附录、14 Note 均已登记） | `EXTRA_INDEX.md`；01–04 主文 | 追加 4 行：`- synthesis/volumes/0N-….md — 第 0N 册：… — 字数 — 第 0N 册`（05/06/07 已有格式可照） | 分册作者/主进程代为追加 |
| **VR-21** | P2 | 执行摘要“≤800 字”口径：按汉字 425–735 全部通过；按非空白字符 01=1,857、06=1,812、07=2,072（02=1,190、03=1,487、04=1,311、05=898）超出 | 01 L28–42、06 L45–50、07 L34–52（及 02/03/04/05 摘要） | 主进程明确计数口径（建议“≤800 汉字”）；若按全字符，01/06/07 压缩摘要到 800 字符内或把技术细节移到正文 | 主进程定口径；01/06/07 作者 |
| **VR-22** | P2 | 字段层 owner 与依赖：05 L116 写场层在 `wb_world` 与 `wb_sim::field`（R0 C-01/K-05 唯一 owner `wb_world::chunk`，03 章）；01 L268 `wb_world` 允许依赖 `wb_path`（R0 禁止，`wb_path` 不得反向依赖 `wb_world`，`wb_world` 只依赖 core/api/data） | 05 §5.1 L116；01 §3.2 L268 | 05 删除 `wb_sim::field` 作为字段 owner 的表述（或改“仅缓存/派生”）；01 删除 `wb_world→wb_path`，改由 `PassGrid` trait 在 `wb_path` 侧定义、`wb_world` 实现 | 05/01 作者 |
| **VR-23** | P2 | 04 写 `wb_narrative` 只依赖 `wb_core + wb_api`（缺 R0 允许的 `wb_save`）；06 crate 图只列数据/存档/扩展子集，未列 `wb_world/wb_path/wb_sim/wb_render/wb_app/wb_net`，读者可能误以为 06 是全项目 crate 表 | 04 L85–88；06 §1.3 L88–98 | 04 补 `wb_save`（仅段 21/22 类型）；06 表头注明“与本册相关子集，完整表见 R0 C-03/CRATE”，并补一行总表引用 | 04/06 作者 |
| **VR-24** | P2 | 01 未明写 Auto-Evo 默认关（仅“可选”）；01/04 未在正文引用 R0（01 L979 等仅在开放项提到）；05 未写 Bevy 版本；06 未列 `wb_headless` 之外的完整依赖图 | 01 L472/L491/L514；04 全册；05 §8 | 01 L472/L779 增“Auto-Evo 默认关闭、零随机零副作用、启用需入档 PRNG 子流”；04 引 R0 C-02/SYS-0076；05 §8 补 Bevy `=0.20.1`（或 `=0.18.1`）引用 | 01/04/05 作者 |
| **VR-25** | P2 | “Storm/天气常量”与 21 主题未在分册落点：分册无 `WeatherKind` 13 种、雷暴/暴风雪/沙尘暴时长与概率表；`Thunderstorm` 等常量只在 `research-weather-disaster-powers.md`；与 R0 C-04/ENV-01“天气子帽 ≤0.13 ms”与 21 章绑定未在分册展开 | 01 L132；02 §7；04 §4.8/§8；07 红宝书；R0 C-04/ENV-01 | 在 01 §9 覆盖矩阵与 02/04 接口节标明“天气/灾害/神力参数与常量以 21 章/`research-weather-disaster-powers.md` 为 owner，本册只引 `WeatherState` 接口与预算键”；补 21 章 R1 输入清单（含 13 种 WeatherKind 与 Storm 时长表） | R1 21 章 owner；01/02/04 作者 |

---

## 7. 必须由主进程裁决的冲突（关单条件）

1. **契约权威**：CONTRACTS-R0 v0.1（R0-OPEN-01 称待确认）vs DECISIONS-BASELINE v1.0（27 条中 20 条“待裁决（建议裁决）”）。建议合并为唯一 v1.0：字段偏移/SystemId/段号/类型名取 R0，语义吸收 BL-C-01…27；并在 SHARED_CONTEXT/INBOX 广播生效与版本号。
2. **存档段号**：R0 C-03/SAVE 0–22（10 chunks_state/17 mods/18 terrain/19 patches/20 mod_data/21 narrative_log/22 external_inputs；16C/16D/18C 子区；footer）vs DB §4.6 0–19 旧编号 + 20–28（23 weather_hazard/24 faith_myth/25 elem_layer/26 ops_receipts/27 ecology/28 edit_history）vs 06/theme-12 混合 0–22。**这是一号阻塞项**，直接决定 06 §3.3、04/24 章、12/19/21/23 章能否施工。
3. **阶段预算口径与 GAP-P17/P15/P18**：是否采纳 R0 C-04 的 8 阶段重分配（env 0.80 含 2b 0.50；perception 0.75；planning 1.00=0.30+0.70；move 0.40；cycle 0.35；event 0.15；publish 0.25；总 4.00；PathQueue 1.0 硬守卫、GAP-P17 关闭）；红队审校指出的 Move 0.40 < EV-P09 10k 移动 0.47 ms、planning 1.00 是否可接受，需正式裁定；同时定 GAP-P15（2b 元素/气候）与 GAP-P18（整机基准）编号口径。
4. **16 B 注册表与元素层终稿**：R0 C-01（12 字段含 `resource`、零填充 `biome` 首、`state[7:4]=stage`、`flags.SNOW`、`ElemChunk kind/aux/temp_cx10 + moved`、无 `present`）vs 02 §1.2（owner 首、`temp_idx` LUT、`present+moved` 0.25 B/格）。需裁定；若采纳 02 的 LUT/present 方案，须发 CONTRACT-CHANGE 并修订 R0 W-02/INV-07，不得双轨。
5. **SystemId 与 WIND**：R0 C-02/SYS 十六进制域分区 vs DB §4.2 1–30 命名；是否补 `WIND`（R1-ch03 INBOX 23:55）、`BATTLE`/`LIFE` 等别名。
6. **官方 crate 表**：R0 14 个 vs 07 的 16 个（`wb_replay`、`wb_testkit`）vs 01 的 `wb_engine`；`wb_script` 一律标 deferred（不建 crate、不公开 ABI）。同时确认 `wb_replay` 的回放职责归 `wb_save`/`wb_headless` 还是保留独立 crate。
7. **群系判定语义**：D-07“后者覆盖、rocky-wasteland 首位”vs 02/04“priority 降序+命中即 break”（R1-ch04 与 r1-ch03 在 INBOX 各执一词）。必须二选一并同步 D-07/D-08、01/02/04、03/04 章与校验测试。
8. **人口术语与档位**：默认档 20,000 是否统一称“统计群体（GroupAgent）”，“抽象乡民（AbstractCitizen）”仅压力档 200,000；04 O-04-05 已给出定义。
9. **I-01/I-02/I-03 状态**：I-01、I-02 已裁（B/C-lite deferred；B0 adopted/B1/C deferred/D rejected）但 01/05/07 文本未回填；I-03 仍“探索中/辩论中”，需主进程给出状态与 I-02/B0 对 05/10/13/20 的回填口径。
10. **时间轮桶数（4096 vs 1024）与 L1 线程措辞**：建议写入 R0 C-02 竞争性补丁；L1 明确“线程无关（1T/8T 同哈希）为门禁子项”。
11. **执行摘要 ≤800 字的计数口径**与“主文本体是否需要 EXTRA_INDEX 登记”。

---

## 8. 可由分册作者（打回 SendMessage）修订的项

以下项不依赖主进程裁决，或只需主进程确认大方向即可直接打回原册作者修订（不改其他文件）：

| 项 | 打回对象 | 具体动作 |
|---|---|---|
| VR-13 数值错误 | 05、03、07 | 05 L428 改 16 KiB/块→16/64 MiB；03 L884 改 1024²；07 L425 改 GAP-P15 |
| VR-14 锚点失准 | 01、03、05、07、02、04 | `Simulation.cpp:3132-3136` → `692-702`/`700-702`；补全 `23-thrive`、`01-ashfolk`、`04-songs-of-foss`、`03-worlds` 路径层级 |
| VR-15 过时状态文本 | 05、01、07、06 | 删除“PERF_BUDGET 缺失/EV-P 未合入”；改引 evidence-ledger v1.1 §7.2 与 R0 §4.2.1（GAP-P17 已关闭） |
| VR-11 时间常量（01/04/03 局部） | 01、04、03 | 01 L472 改 40/100/400；04 L45 补月=40；03 L42 标已冻结（与 R0 一致） |
| VR-18 L1 措辞 | 02、03、05、06 | 统一 L1 表述并引 R0 GATE-03 |
| VR-17 阶段命名/9 阶段残留 | 01、02、04、05、07 | 改 R0 阶段名；删除“9 阶段/9 行”旧表述或标废弃 |
| VR-20 EXTRA_INDEX | 主进程代为追加或 01–04 作者 | 追加 01/02/03/04 主文 4 行 |
| VR-21 摘要字数 | 01、06、07 | 按主进程口径压缩或改标签 |
| VR-22/VR-23/VR-24 局部一致性 | 01、04、05、06 | 删除 `wb_world→wb_path`、`wb_sim::field`；04 补 `wb_save`；06 注明子集并引 R0；01/04/05 补 Auto-Evo 默认关/Bevy 版本/R0 引用 |
| VR-09 的 I-01/I-02 文本（待主进程确认裁决无异议后） | 01、05、03、07 | 01 §8 重写；05/03 标 `wb_script` deferred；07 Q-20 改 I-02 B0；03/05 补 B0 回填 |
| VR-10 群系语义（待主进程裁定后） | 01、02、04 | 按最终语义统一 `priority/break/后者覆盖` 与测试 |
| VR-12 人口术语（待主进程确认后） | 01、02、04 | 默认档改“统计群体”，压力档才用“抽象人口/乡民” |
| VR-01（06 §3.3 段表，待主进程裁定后） | 06 | 按最终段表重写 §3.3 与 §11 O-06-1 |
| VR-02/VR-03/VR-05/VR-06/VR-07/VR-08（待主进程确认 R0 生效后） | 01–07 各作者 | 按 R0 行号做机械替换与引用补全 |

---

## 9. 审校方法与限制

- 通读 01–07 全部标题/关键节，按关键词全量检索（16 B/17 B/20 B、阶段/9 步、crate/wb_api、存档段/0–22/20–28、预算/PathQueue/GAP、Bevy、L1/L2/L3、Auto-Evo、T0–T3、锁步、overlay/H01–H19、I-01/I-02、tick/年/日/月、Storm/天气）并对命中处回读上下文；未逐字通读 07 的 43 项目矩阵全部 1,396 行（其结构与关键数字已抽核）。
- 数字抽查 20 项（§3）；锚点抽检 20 条（§4，含 1 处失准与 4 处路径省略）+ 全量 553 个 repo 锚点路径解析（520 精确命中）。
- 结构检查用脚本统计 CJK 字数、标题、代码块/表格、执行摘要长度；Note 校验实际运行 verify 脚本（tree/format 均 ok）。
- 未修改任何分册/契约/主题文件；本报告与 SUMMARY、INBOX 追加条目为唯一写入。

> 结束。请主进程先处理 §7 的 11 项裁决（尤其 1–4 号），再按 §8 打回各分册作者。
