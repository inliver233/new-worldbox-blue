
## 9. 覆盖策略、内容质量门与数值回归基线

### 9.1 覆盖门槛：「三张清单为零」，不设百分比

不设覆盖率百分比门槛（旧稿 §9 保留）；`cargo llvm-cov` 的报告只用来发现"整块没测过的模块"。真正的门槛是三张清单为零：

1. **MUST→测试清单为零缺口**：01 每一条 MUST 的"验收方式"列各对应至少一个可自动运行的测试 ID 或截图；映射表 `docs/coverage-map.md` 由脚本从 01 表格与测试名生成并校验，不手写；每个测试 ID 至少回指 1 个 MUST 或明确标"非 MUST"（01 §11.2）。
2. **关系→三组测试清单为零缺口**：铁律 6 的每种关系（物种关系规则、工单类型、政权状态转移、神力、规则）各有三组测试（触发/阻止/迟到失败）；映射表由 `wb_data` 注册表生成；新增一种关系/规则而未加三组测试时 `cargo test` 直接失败（§2.5；旧稿 `every_relation_has_three_groups` 保留并按规则校验）。
3. **GAP→验收用例清单为零缺口**：GAP-15 → CN-01…CN-12；GAP-18 → Demo V0–V4 / `EV-DEMO-01…06`；GAP-13 → DA-07/DA-08/DA-11 + `T-PERF-13/14/15/17/18`；GAP-02/04 → CN-08/CN-09/CN-11/CN-12；GAP-19 → 12 §13 迁移/样例档；其余 GAP 由 26 章索引逐项回指（`DEMO_VALIDATION_PLAN §1.4`）。

```rust
// wb_sim/tests/registry_coverage.rs：注册表驱动，新增关系/规则未加测试即失败
#[test]
fn every_relation_has_three_groups() {
    for rel in wb_data::relations().iter() {          // 稀疏关系规则（按规则，不按 N×N 对）
        let trigger = test_exists(&format!("causal_{}_triggers", rel.id()));
        let block   = test_exists(&format!("causal_{}_blocked", rel.id()));
        let late    = test_exists(&format!("causal_{}_late", rel.id()));
        assert!(trigger && block && late, "关系/规则 {} 缺少三组测试", rel.id());
    }
}
```

覆盖检查由 `wb_headless validate-content --report` 生成，报告进 `reports/content/`，**不得手写覆盖数字**。不得用"测试总数"当行为正确（L-11；EV-18 计数随构建变化）；26 种子目前登记 196 条用例（含 6 条 demo 聚合；`[依据: DEMO_VALIDATION_PLAN §3.5]`，以 26 落盘为准，不作通过率指标）。

### 9.2 内容三层门禁（L9；R-CR §6.6，GAP-15）

| 层 | 检查项 | 实现要点 | 来源/先例 |
|---|---|---|---|
| **L1 Schema** | RON 可解析；必填字段存在；枚举值合法；`deny_unknown_fields`；字段类型/范围；错误带 `file:line:col`；一次输出全部错误而非遇首个即停 | 纯 `serde` + `wb_data::validate`；`ContentDiagnostic`（I-03） | KeeperRL `PrettyArchive`；SS14 `YAMLLinter`；Thrive 双测试栈 |
| **L1 内容规则** | `id` 唯一；`extends` 无环且父存在；`patch` 目标字段存在；`variants.name` 唯一；`stages.age` 单调覆盖 `[0,1]` | 加载期 `panic!`/诊断并输出全部错误 | CDDA `generic_factory` 延迟继承 + `finalize` 校验 |
| **L2 引用完整性** | `diet.Prey`、`prey_of`、`habitat`（`biome.ron`）、`drops`（`item.ron`）、`tame.item`、`loc` 键（zh+en）、`state_table`、`ability/buff/trait id` 全部可达 | `RefSet` 表逐项检查；报告"谁引用了不存在的谁" | KeeperRL `KeyVerifier`；SS14 静态 ID 引用检查 |
| **L2 关系一致性** | `Hunt(A→B)` ⇔ `diet[A]` 含 `Prey(B)`；`Pack` 双向；`Symbiosis` 双向；`Domesticate` 要求 `tame`；`Fear` 无需反向；营养级无环且 ≤6 | 图算法 DFS 找环；`trophic` 与图计算一致 | 04 §7/05 §4.3；旧稿 §9 |
| **L2 规则健康** | 规则 id 唯一；`on.Event` 已注册；`when`/`then` 引用的 id 存在；无恒真/恒假；`weight/priority/cooldown` 范围；每条 `Handwritten` 规则至少被 1 个测试引用；`dead_rule` 静态近似 | 规则覆盖报告；未触发规则白名单 `runtime_only` 每版本复核 | Neighborly"字段未接线"；CDDA 未读字段审计 |
| **L2 数值 Lint** | 平衡区间（20 章 §7）；DPS/击杀击数/体速；`litter/gestation` 爆炸检测；本地化键缺失；变体权重和 ≤1 | 输出 warning 表，CI 阻断 error 级 | Ashfolk zod 参数范围；KeeperRL 数值区间检查 |
| **L3 三组测试** | 每条 `Hunt/Fear/Myth` 关键关系附触发/阻止/迟到失败三组夹具 | 夹具 schema：给定种子、初始布局、tick、断言事件（§2.5） | R-CR §6.6；26 种子 CN-07 |
| **L3 模拟 smoke** | `wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns`：`balance_ok`、`bucket_overflow == 0`、`closing == census`、P99 tick 时间、无 panic；每年输出列 | 失败即 `panic!`；`invariants` 写报告 | 04 §11；Thrive 游戏内 benchmark；SS14 集成测试 |
| **L3 规则覆盖** | 每个规则 id 至少在沙盒地图（每群系"动物园 + 元素场"）触发一次；未触发列白名单 `runtime_only` | `rule_hits[id]` 统计；覆盖报告 | SS14 集成测试；Neighborly `inspection` |
| **L3 回归/确定** | 同种子 1 vs 8 线程存档哈希相同；golden replay 哈希；`data_hash` 变化时旧档提示/迁移 | 12 §10/§13；`wb_headless replay` | 旧稿 §9；R-CR §6.6 |
| **L3 内容回归** | 旧档在新增/改名/删除生物后仍可读：`migration.ron` 映射；新增物种不得改变旧种子生态平衡（快照对比） | `content_hash` + `migration` + 旧档金样 | SS14 `migration.yml`；Mindustry `SaveVersion` |

- 入口（新增一个生物的最小路径，20 §6.7/01 §7.2）：`cargo run -p wb_data -- validate` → `--lint` → `--smoke creature:<id>` → 三组测试 → `eco-run 5000 tick` 看该物种是否存活/没爆炸 → 入库（提交 RON + 测试夹具 + 图鉴截图；CI 全绿）。
- **自动检查项**（全部注册表驱动，不手写；PL-19）：关系对称性/有向性检查、`unused field` 审计、图标像素/轮廓唯一性（参考前作 71→55 的教训与修复后 82 张唯一，EV-15）、`validate_all_species_have_art`、`every_tool_has_handler_and_icon`、`demand_is_reachable`（单批产量可达所有需求）。删掉任一内容卡片字段或图标时 CI 失败并指出 ID；新增一个物种只改 RON + 资源即可被测试与渲染识别。
- 性能与内容规模缩放：C0/C1/C2 三档基准（`--content C0|C1|C2`）与过程指标以 13 §1.4/§8.6 为准；成本随"每 tick 实际求值条数"线性增长而非随规则表总条数（R-SA §5.1/5.6）。**注意**：01 §7.1 与 13 §1.4 当前对 C1 物种数、C2 规则总数的表述不一致（O-14-02），本章不复制具体数字，以 13/16/20 收口为准。

### 9.3 内容量产质量门（GAP-15）

每新增一个物种 / 关系规则 / 建筑 / 神力 / 状态效果，必须同时具备以下六项；缺一项即内容门禁失败（R-SA §6.2；PL-19；26 种子 §5.1）：

1. **内容卡片**：模板字段齐全（id、名称、定位、类目、群系、LOD、测试组、CR 编号、art 引用；20 章表模板）。
2. **`validate()` 通过**：L1/L2 全部 0 error；未读字段 0；`data_hash` 更新。
3. **三组测试骨架**：由注册表/关系规则/状态表自动生成三组夹具（§2.5），缺一 `cargo test` 失败，保留 `every_relation_has_three_groups`（按规则，不按 9 万对展开）。
4. **数值/行为回归基线**：长跑人口/物种存活/经济指标快照入库（§9.5），偏离阈值须评审。
5. **性能预算**：`ai_evals_per_tick` / `rules_evaluated_per_tick` 不超档（13 §1.4；`T-PERF-24/31`）；超限进 `deferred_evals` 可见。
6. **内容评审清单**：是否用继承/标签、是否引入新字段、是否更新 `data_hash`、是否附三组测试、是否登记 26 用例与 01 MUST（§9.4）。

参考先例：Widelands `regression_test.py:169-378`（无头场景 Lua + 随机 homedir + `--fail-on-errors` + 存档重启循环）；Thrive 双测试栈（xUnit 22 文件 + gdUnit4 44 文件）与游戏内 benchmark（`MicrobeBenchmark.cs:19-44`）；Project Alice `tests/determinism_tests.cpp:95-119` 双实例逐 tick + 1826 天存读等价；zhulu 零依赖 41 套件测试 + 契约测试 + feature flag 回滚。**新增一个生物的改动面上限**：普通物种 ≤0.5 人日 / 0 行 Rust / ≤4 文件；神话 ≤2 人日；规则 ≤1 小时 / ≤2 文件；建筑 ≤1 人日 / ≤3 文件（`【推算】`，01 §7.2 D-01-10）。超限视为管线回归、改 DSL 不放宽上限。

### 9.4 内容评审清单（PR 时逐项勾选）

- [ ] 内容卡片字段齐全，且引用了已有模板/父定义（`extends`），无明显复制粘贴重复（继承/标签优先）。
- [ ] 没有为单个内容引入新的 `CreatureDef`/`RuleDef` 字段；如确需新字段，已走 20 章 schema 变更并在 02 类型登记簿/`data_hash` 体现。
- [ ] `validate()` 0 error；`--lint` 无未解释 error；未读字段 0；关系对称/有向检查通过；营养级无环。
- [ ] 三组测试夹具自动生成并通过（或 `runtime_only` 白名单理由）；`Handwritten` 规则被夹具引用。
- [ ] 数值在 20 章平衡区间内；`litter/gestation`、DPS、体速未触发爆炸检测；变体权重和 ≤1。
- [ ] 本地化键（zh-CN/en）齐全；图标/精灵/`art` 字段通过注册表校验且唯一（24 px 可辨）。
- [ ] `data_hash` 已更新并附说明；旧档可读（`migration.ron`）或拒绝并提示迁移；旧种子生态基线变化在阈值内（§9.5）。
- [ ] 性能预算：`ai_evals_per_tick` / `rules_evaluated_per_tick` 不超档；新增规则经内容档缩放基准验证。
- [ ] 26 章已登记用例；01 MUST 映射表（`docs/coverage-map.md`）已更新；`CHANGES`/决策记录留痕。
- [ ] 人工评审（可选阻断/警告待 O-14-13）：玩法价值、平衡区间、命名与美术风格一致性。

### 9.5 数值/行为回归基线表（GAP-15）

每个内容里程碑（C1/C2 或内容里程碑 C1–C6）冻结一张基线表；**基线绑定 build + `data_hash`**，记录采样口径与运行次数；冻结后偏离阈值须评审并附笔记，**不得静默改阈值**（`DEMO_VALIDATION_PLAN §5.6`）。

| 指标 | 采样/口径 | 基线值（冻结） | 偏离阈值（`[设计初值]`，M2/M4 校准） | 评审触发 | 来源 |
|---|---|---|---|---|---|
| 人口曲线 | 每 400 tick 采样，末 10% 窗口均值 | 按种子冻结 | 偏离 ±30% | 超阈值需内容/平衡评审 | 26 种子 §5.6；R-HL §5.2 |
| 物种存活率 | 生态长跑（`--eco-run`、无城镇）各物种期末存活/初始 | 按物种冻结 | 偏离 ±20% | 物种灭绝/爆炸 | R-CR §6.6；04 §11 |
| 经济指标 | 价格波动幅度、贸易量、饥荒次数 | 按种子冻结 | 价格波动 ±25% | 市场/税收改动 | 26 种子 §5.6；08 §2 |
| 政权/编年史 | 政权数、编年史条数 | 按种子冻结 | 无阈值，作人工审阅输入 | 故事回归 S0–S4 | R-HL §5.2 |
| 规则求值 | `rules_evaluated_per_tick`、`ai_evals_per_tick` | 按内容档冻结 | 见 13 §8.6 门禁 | 内容档缩放基准 | 13 §1.4/§8.6；T-PERF-31 |
| 确定性 | `world_hash`/`save_hash` | 黄金值 | 逐字节相等（零容差） | 任何变化 | 12 §8；13 §8.6 |

- 前作对照：V2 20,000 步三图期末 224/146/174 人（EV-05，`【前作实测·现行】`）仅作历史量级参照，不作阈值；V1 十年数（EV-04）标 `【旧构建·旧规则】`。
- 回归判定：同 `build` + `data_hash` 下 3 次运行取 P95 中位数，波动 >10% 标"环境不稳定"（13 §8.2/§8.7）；基线表由 `wb_headless bench`/`scenario` 报告 JSON 自动生成，不手写覆盖数字。
- 阈值初值为 `[设计初值]`（`[EV-R 待分配: 内容回归偏离阈值初值]`），M2/M4 以实测校准（O-14-07）。

### 9.6 性能回归按内容量缩放（引 13 §8.6）

- 内容档 C0/C1/C2 基准：`wb_headless bench --content C0|C1|C2 --species <n> --rules <n>`（13 §8.1），报告 `ai_evals_per_tick`、`rules_evaluated_per_tick`、`deferred_evals`；成本随每 tick 实际求值条数线性增长，不随规则表总条数（R-SA §5.1）。
- 回归门槛（唯一来源 13 §8.6）：相对上一已接受基线 P95 退化 >10%、`alloc_per_step.p95` 由 0 变非 0、`unknown_rate` 超 5%、`rules_evaluated_per_tick` 异常放大 → CI 失败；确属必要的退化须同提交附笔记。
- 内容评审性能项（§9.3 第 5 条）与 CN-08/CN-09/CN-12 联动；C2 抽检（R-SA V6）：全量加载跑 2,000 tick，`validate` 通过、`ai_evals_per_tick` 在预算内、无未读字段（具体规模以收口后 13/20 为准，O-14-02）。

## 10. Demo 剧本与验证门（GAP-18）

### 10.1 `wb_headless scenario` 定义与四类产物

- 命令形状：`wb_headless scenario <name> --seed <s> --size <n> --ticks <n> --out <dir>`（或 `--scenario <name>`；`--run <name>` 保留为旧稿别名）；输入 = 种子 + 地图尺寸/风格 + 内容档 + 初始条件 + 固定顺序命令序列（`ScenarioFile`，§4.3）+ 断言文件 `assertions.ron`；测试与长跑不得临时换种子。
- 输出四类产物（缺一不可，见 §4.4）：`trace.jsonl`、`events.jsonl`、`metrics.json`、`screenshots/`；另附 `asserts.txt`、`manifest.json`。**通过判据：退出码 0 ⇔ 全部断言通过、四类产物齐全、`metrics.json` 必填字段齐全、截图在容差内**；任一缺失视为未通过。
- 状态诚实：未运行一律 `[未运行]`；原型结果只标 `[原型通过]`/`[原型未迁移]`（DR-06）；`render-demo`/`script-bench` 未登记数字前不得写"已通过"（§1.4）。

### 10.2 Demo V0–V4 剧本（14/01 主编号；明细见 26 章）

| 门 | 内容 | 种子/地图 | 操作/输入 | 通过判据 | 证据产物 | 对应 26 用例 |
|---|---|---|---|---|---|---|
| **V0 垂直切片门** | 先于内容广度：最小世界跑通一条完整闭环（投放→观察→神力→存档→读档）+ 官方三入口 | 7 / 512²（+ 正式 `wb_app` 入口） | `wb_headless scenario v0_slice`；`first-minute` / `first-accident` / `first-year` | 四类产物齐全；`OE-01…03` 通过；`first-minute` 截图入仓；`v0_slice` 退出码 0 | trace + metrics + 截图 + manifest | EV-DEMO-01；OE-01…03 |
| **V1 demo 剧本** | 默认火种开局 → 观察任一人 → 施放 1 次神力 → 存档 → 读档续跑 | 3271 / 1024² | 逐步命令序列（样例 §4.3）；神力 1 次 + save/load | 四类产物齐全；读档续跑与连续跑 `world_hash` 一致（DA-06）；神力回执与 `PowerRefused` 断言 | trace + events + metrics + 截图 | EV-DEMO-02；AUX1-save-load-continue |
| **V2 故事回归 / 长跑** | 火种→村落→集镇→国家（S0–S4，0→40,000 tick = 100 年）+ 三种子 20,000 tick | 1024² 3271；512² 135/136/3271 | `ignite_to_realm`；`longrun --ticks 20000` | S-01…S-05 断言全过；四本账 + 幽灵人口守卫；不变量成立；`audit_violations == 0` | 长跑报告 JSON + 事件摘要 + `invariants` | EV-DEMO-03；S-01…S-05 |
| **V3 生态 / 天气 / 灾害回归** | 火/植被/水/季节、天气、灾害三组测试与生态长跑 | 135/136/3271；`--no-towns` | `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns`；T-HZ/T-WX 三组测试 | CN-08 通过；`T-HZ-01/02`、`T-WX-01`；守恒；留种恢复 | 生态长跑报告 + 账本 CSV | EV-DEMO-04；CN-08 |
| **V4 美术 / 截图 / 性能 / 跨平台** | 截图矩阵、性能四档 × 内容档、包与跨平台一致性 | 65537；三档 | 72 张截图 + `wb_headless bench` 四档 + 跨平台 L2 报告 | 截图矩阵容差内；`wb_headless bench` 报告字段齐全；V4 包可启动；跨平台结论有说明 | 截图 + bench JSON + 跨平台报告 | EV-DEMO-05；AR-10；R-20 |

Demo 规则（保留）：每个 V 门一个可运行脚本（种子 + 命令序列 + 期望事件/指标 JSON）；**改了架构或内容后 demo 必须重跑**；demo 通过才允许更新里程碑状态（00 §6 验收五问 + §11 DoD 保留）；demo 走正式 `World::new` 入口，禁止私有构造器（PL-18；测试夹具仅限测试）。每个里程碑的 DoD 必须写明"演示哪个剧本、玩家看到什么、对应 01 哪条 MUST"（PL-12）。

### 10.3 编号对齐（14/01 V0–V4 ↔ 26 种子 V1–V6 ↔ 16 里程碑）`[待 16/26 收口冻结]`

三套编号并存须给映射、不得混写（`DEMO_VALIDATION_PLAN §0.2/§6.3`；01 OQ-01-01；INBOX 2026-12-17T22:10）：

| 14/01 主编号 | 主题 | 26 种子 Demo（V1–V6） | 26 种子验证门（M0–M6） | 16 章里程碑（M0–M9 + C/A/V） |
|---|---|---|---|---|
| V0 垂直切片门 | 投放→观察→神力→存档→读档 + 官方三入口 | V4 个体一天/一生可追溯（+ V2 生成、V3 生态小范围） | M3 | M3 + V0 |
| V1 demo 剧本 | 默认开局→观察→神力→存读续跑 | V4（+ V2 生成部分） | M3 | M3/M7 |
| V2 故事回归 / 长跑 | S0–S4 40,000 tick + 三种子 20,000 tick | V5 聚落→经济→国家 1000 年 | M4 | M6/M8/M9 + V2 |
| V3 生态 / 天气 / 灾害 | 生态长跑、天气/灾害三组测试 | V3 生物规则/生态演替 smoke（+ V2 生成） | M2 | M2/M4/M5 + V3 |
| V4 美术 / 截图 / 性能 / 跨平台 | 72 截图、四档基准、跨平台 | V6 渲染/帧率/美术验收 | M5 | A1–A3 + M9 + V4 |
| （26 种子 V1 网格/CA、V2 世界生成） | 内核/生成原型基准 | V1、V2 | M0、M1 | M0/M1（V0 前置） |
| （26 种子 M6 复跑） | 发布收口 | — | M6 | V4 发布前一致性 |

本章采用 01 §8.2 与 R1 任务书 §2.15/§2.17 的 **V0–V4 为主编号**，26 章的 V1–V6 为 26 章剧本主编号，26 章须在本章映射表上声明主编号；若 16/26 收口选择相反口径，由主进程裁决后同步（D-14-04；O-14-01）。

### 10.4 官方入口三剧本与演出诚实性测试（PL-18、PL-20）

- **官方入口三剧本**（正式 `wb_app` 入口，非私有构造器；输出 trace + 指标 JSON + 截图，进 `verify`）：
  - `first-minute`（第一分钟）：镜头落河谷，能看清一户人劳动；缩小可见无人区、异地家庭、水域生物；`first-minute` 截图入仓（OE-01）。
  - `first-accident`（第一场意外）：放一条龙——可辨认盘旋/休息/觅食/追逐/进食/离去；暂停能查到刺激来源→感知者→决定→目标→结果→失败理由→下一步；山后的人可继续干活（OE-02）。
  - `first-year`（第一年）：名字/亲属/死亡/共同经历可追溯；家庭分家/迁居；作物/食物/仓库账平；某人一生可查（OE-03）。
- **演出诚实性测试**（表现与模拟一致，PL-20）：`display_count_equals_roster`（默认近景 1:1；LOD 展开后相等；压力档标注"抽象"）、`lod_expands_to_ids`、`animation_phase_from_distance_not_slot`（静止者无步行相位、相邻同类相位不同、切换动作不整体位移）、`dead_person_observable`、`action_pose_mapping`（每个 `Roster` 动作有对应姿态/手持物/音效/事实行）、`dragon_cross_own_width_under_2s`（速度与体长匹配）、`first_accident_perception_matrix`（龙可见/遮山/隔介质/传警/迟到）。任一"表里不一"在截图或断言中失败；demo-first-accident 可复现"有人跑/有人观望/有人没察觉"（26 种子 AR-11…AR-16）。
- 反例（不算通过，`DEMO_VALIDATION_PLAN §6.2`）：497 项测试全绿但玩家分不清画笔；截图好看但点开查不到原因；`first-accident` 只能看到"龙在飞"看不到状态与失败理由；只跑 headless 不跑正式入口；demo 走私有构造器绕过 `World::new`；用 V1 旧数当基线；一生只能看到期末状态、死者不可查。

### 10.5 绑定规则与三轮验证纪律

- **绑定**：demo 通过 ↔ 里程碑/文档更新绑定——任何里程碑完成声明必须附 demo 命令输出/路径/截图；demo 不通过不得更新里程碑状态（16 章 DoD；01 §8.3）；架构或内容改动后，受影响的 V 剧本必须重跑；连续两个里程碑不过垂直切片门则先缩范围，不换技术栈（PL-14）。
- **三轮验证纪律**（01 §8.3）：R1 初审（各章子进程按任务书改写 + 自检 10 项 + `CH-NN`）→ R2 交叉审校（3–5 个只读审校子进程，按主题分组，出 `synthesis/qa/R2-<group>.md`，每条问题含 ID/位置/类型/严重度/证据/处置/归属）→ R3 验证（返修 + 脚本门禁：MUST 覆盖 = 0 缺口、锚点可解析、确定性/回放/demo 剧本可执行；未运行项全部 `[未运行]`）。
- 每轮结束回答"验收五问"（§10.6），并保留"同一人可追溯 / 两人反应可解释 / 取消、满仓、桥断、船沉、易手后人和物有去处 / 画面事件可定位 tick 与状态 / 只改一个条件能解释第一处分歧"。

### 10.6 验收五问（00 §6，保留）

1. 同一人可追溯？——从他的 ID 能查到出生、家庭、工作、事件与死亡档案。
2. 两人反应可解释？——任何人当时的动作能查到理由、候选、被拒与所知（Fact vs Belief 分明）。
3. 取消/满仓/桥断/船沉/易手后人和物有去处？——不消失、不重复、有回执/去处记录。
4. 画面事件可定位 tick 与状态？——截图/动画/粒子事件可回指 tick、实体、事件 ID。
5. 只改一个条件能解释第一处分歧？——三组测试 + `FirstDivergence` 五项可复现。

## 11. CI 流水线、本地一键与 DoD

### 11.1 CI 阶段表（保留并扩展；时间为 `[设计估算]`）

CI 用 GitHub Actions（仓库不在 GitHub 时用同一组命令的本地脚本 `scripts/ci.ps1`）；发布前的本地一键脚本是 `scripts/verify.ps1`。

| 阶段 | 命令 | 时机 | 失败处理 | 预算（`[设计估算]`） |
|---|---|---|---|---|
| fmt | `cargo fmt --check` | 每次提交 | 阻断 | ≤1 min |
| clippy | `cargo clippy --workspace --all-targets -D warnings` | 每次提交 | 阻断 | ≤2 min |
| test | `cargo test --workspace`（L0 小样本、L0'、L1–L3，含注册表覆盖；T-WG-01 尺寸断言） | 每次提交 | 阻断 | ≤5 min |
| 内容门 | `wb_headless validate-content --content C0` + `--lint` + 未读字段审计 | 每次提交 | 阻断 | ≤30 s |
| 确定性快集 | `replay --seed 3271 --ticks 2000 --compare-threads 1,8`；`replay --seed 135 --ticks 2000 --compare-batch 1,2,5`；双实例逐 tick 200 tick；阶段 checksum 子集 | 每次提交 | 阻断 | ≤3 min |
| bench 冒烟 | `bench --profile small --ticks 2000 --json bench.json` + 报告字段校验（13 §8.3）+ `invariants` 四项；相对基线退化 >10% 阻断 | 每次提交 | 阻断 | ≤2 min |
| 生成金值 | `gen --seed 3271 --size 1024 --threads 1,8` 对比 `gen_golden.json` | 每次提交 | 阻断 | ≤30 s |
| 截图子集 | 6 张（一时段 × 一缩放 × 六视口） | 每次提交 | 阻断并附对比图 | ≤2 min |
| 笔记/数字戳 | `node scripts/verify-notes.cjs` + 数字口径戳检查（DR-04） | 每次提交 | 阻断 | ≤10 s |
| **夜间** | L0 大样本、L4 全矩阵、L2 全量、L8 `fault --all` + `chaos`、longrun 20,000×3 + 32,000 家谱、72 截图全矩阵、跨平台 L2 报告、bench 全档 | 每晚 | 通报；发布前必须绿 | ≤4 h |
| **周 / 发布前** | S0–S4（40,000 tick）、1000 年（400,000 tick，若采纳）、压力档、`fault --all`、`verify.ps1` 全量、手工走查 L7 | 每周/发布前 | 阻断发布 | 数小时 |

```yaml
# .github/workflows/ci.yml 片段（保留并更新）
jobs:
  verify:
    strategy: { matrix: { os: [windows-latest, ubuntu-latest] } }
    steps:
      - uses: actions/checkout@v4
      - run: cargo fmt --check && cargo clippy --workspace --all-targets -D warnings
      - run: cargo test --workspace
      - run: cargo run --release -p wb_headless -- validate-content --content C0 --lint
      - run: cargo run --release -p wb_headless -- replay --seed 3271 --ticks 2000 --compare-threads 1,8
      - run: cargo run --release -p wb_headless -- replay --seed 135 --ticks 2000 --compare-batch 1,2,5
      - run: cargo run --release -p wb_headless -- bench --profile small --ticks 2000 --json bench.json
      - run: node scripts/verify-notes.cjs
```

```powershell
# scripts/verify.ps1：本地一键（发布前）
cargo fmt --check; cargo clippy --workspace --all-targets -D warnings; cargo test --workspace
cargo run --release -p wb_headless -- validate-content --content C0 --lint
cargo run --release -p wb_headless -- replay --seed 3271 --ticks 2000 --compare-threads 1,8
cargo run --release -p wb_headless -- replay --seed 135 --ticks 2000 --compare-batch 1,2,5
cargo run --release -p wb_headless -- longrun --ticks 20000 --maps 512:135,512:136,512:3271 --audit-every 400 --save-at 10000 --compare-end
cargo run --release -p wb_headless -- longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400
cargo run --release -p wb_headless -- fault --all
cargo run --release -p wb_headless -- scenario --run first-minute --out docs/evidence/first-minute
cargo run --release -p wb_headless -- scenario --run first-accident --out docs/evidence/first-accident
cargo run --release -p wb_headless -- scenario --run first-year --out docs/evidence/first-year
cargo run --release -p wb_app -- --screenshot-script shots.toml --out shots/
node scripts/verify-notes.cjs
```

### 11.2 门禁规则与报告字段

- **退化门禁**（唯一来源 13 §8.6）：相对上一已接受基线，P95 退化 >10%、`alloc_per_step.p95` 由 0 变非 0、`unknown_rate` 超 5%、`rules_evaluated_per_tick` 异常放大 → CI 失败；确属必要须同提交附笔记。
- **环境记录**：构建哈希（`git_sha`）、命令、CPU/GPU/RAM/OS/电源模式、线程数、`software_renderer`、`data_hash`/`content_hash`/`rule_hash`；每档 3 次取 P95 中位数并报波动（>10% 标"环境不稳定"）。
- **报告字段校验**：`metrics.json`/`BenchReport` 必填字段缺任一视为无效报告，不得登记 EV-P（§4.4；13 §8.3；PL-17）。
- **数字口径戳检查**（DR-04/PL-09/PL-17）：蓝图正文每个数字（≥2 位）必须带六档戳/原型戳或 `EV-xx`/`EV-Pxx` 行 ID，例外仅公式内常量；`EV-\d{2}`/`EV-P\d{2}` 必须存在于 `evidence-ledger.md`（悬空 `dangling_ev`；EV-P 缺 fixture/test → `unbound_prototype`）；禁用旧数字黑名单（如把 V1 十年表当基线、"SwiftShader 掉帧"当证据）；`[待验证]`/`[原型未迁移]` 不得删除；`PERF_BUDGET.md`/`evidence-ledger.md` 为唯一数字来源，章节不得自造第二套预算表。脚本对报告与蓝图正文做检查，CI fail 即阻断；人为改一个数字为无戳或删一个报告字段应被抓住（自测）。
- **门禁对照**：`〔R0:C-04/GATE-01..15〕` 的测试映射以 13 §13.2 为主表，本章补充：GATE-03/15（§5）、GATE-04/05/06（§5/§6，DA-11/DA-06/DA-14）、GATE-07/08/09/10/11/12/13（13 §13 + 25 章）、GATE-14（§5.1 + 13 T-PERF-32）。当前现状：GATE-01/02/14 已激活；其余待激活（13 §13.2）；`render-demo`/`script-bench` 未登记 EV-P 前不得写成已通过（§1.4）。

### 11.3 发布前 DoD 检查表（保留并扩展）

- [ ] 《01》MUST 验收映射表为零缺口（`docs/coverage-map.md` 脚本生成而非手写）；每条 MUST 有测试 ID 或截图。
- [ ] 每种关系/规则三组测试齐全，注册表覆盖测试通过（按规则校验）；GAP→验收用例清单为零缺口。
- [ ] 四本账（人口/物料/物种/营养）在 debug 断言、长跑每 400 步、基准末尾三处均为真；幽灵人口守卫 9 项通过；`audit_violations == 0`。
- [ ] threads 1/8、分批 1/2/5、逐步重放哈希相同；双实例逐 tick、阶段 checksum、LOD 切换顺序、观察者一致性、积分等价（若启用）全部绿；回放首个不匹配即停并可取证。
- [ ] 三种子 20,000 tick 长跑绿，半程读档续跑逐字段一致，存档大小在预算内（13 §1.3 默认档上限口径；GATE-11 由 13 验收）。
- [ ] 80 年家谱检查通过（32,000 tick）；故事回归 S0–S4 全断言通过（26 章 `ignite_to_realm`）。
- [ ] 72 张截图回归通过；图层切换/渲染 LOD 不改模拟哈希；按 GPU 驱动族分目录；软件渲染单列。
- [ ] 16 种故障注入（FT-01…FT-16）全部被捕获；损坏存档不覆盖原档；`chaos` 可复现。
- [ ] 内容三层门禁 0 error；C0/C1/C2 全量 `validate-content` 通过、无未读字段、三组测试覆盖、数值/行为回归基线表已冻结并评审（§9.5）。
- [ ] demo V0–V4 在当前 build + `data_hash` 重跑通过；官方入口三剧本通过；演出诚实性测试通过；改动架构/内容后 demo 已重跑。
- [ ] 真实界面：首启人数等于开局记录；读档后仍是同一个人；观察器能解释第一处分歧；图标唯一性测试由注册表生成；画笔在 24 px 下可辨（前作 497 项全绿仍分不清，EV-18/EV-15）。
- [ ] 性能报告四口径齐全（步耗时/帧率/实测倍率/吞吐），倍率显示实测值 `committed/due`；报告必填字段齐全；`cargo tree`/扫描门禁（无浮点进入裁决、无 `HashMap` 迭代入裁决）通过。
- [ ] 原型迁移门：每个原型引用有 fixture + test + 差异说明，或标 `[原型未迁移]` 且未写入验收阈值。
- [ ] 数字口径戳检查通过；`verify-notes` 通过；每项"完成"附测试输出、基准数字或截图路径；无 `[未运行]` 写成"已通过"。

## 12. 调研依据

> 配套长表见同目录 `14-测试与验证策略.fusion-notes.md`（§1 登记行与锚点表、§2 推导、§3 完整测试矩阵与种子/场景表、§4 改动清单、§5 EV-R 候选、§6 锚点抽检、§7 待 v0.2 对齐与交接）。

| 项目/专题/研究稿 | 结论（本章采纳/否决） | 落点本节 | 证据等级 |
|---|---|---|---|
| `research-sim-ai-pathfinding-perf.md` §6（SA-39…SA-46）、§7.5 | 采纳：L0/L0'/L8/L9 分层、确定性扩展矩阵、demo 清单、内容量产质量门、`FirstDivergence` 保留 | §1、§2.5、§5.2、§8、§9.3、§10 | 研究稿（含源码锚点） |
| `research-humans-labor-civ-economy.md` §5（H-01…H-39、S0–S4、§5.3 基准名、§5.4 诊断） | 采纳：H 用例/故事回归脚本/观察器可解释/失败诊断/`bench_*` 微基准名 | §4.2、§6.3、§9.3、§11 | 研究稿 |
| `research-prior-lessons.md` §4/§6.4（PL-16…PL-22）、§2–§3（K-01…K-16） | 采纳：EV-05 基线替换、报告字段、官方入口三剧本、内容门禁、演出诚实性、原型迁移门、幽灵人口守卫；否决 V1 十年作基线 | §3.4、§4.1、§6、§9、§10.4、§11 | 审查/实证 |
| `research-content-creature-rules.md` §6.6/§6.7/§7 | 采纳：内容三层门禁、新增物种最小路径、注册表派生测试、`[设计估算]` 不冒充实测 | §9.2–§9.4、§9.6 | 研究稿 + 源码 |
| `research-weather-disaster-powers.md` §7.5（T-PF-01…07） | 采纳：性能/确定性验收（线程、批次、相机、渲染缓存、读档、上限拒绝） | §5.2、§11.2 | 研究稿 |
| `DEMO_VALIDATION_PLAN.md`（26 种子）§0–§8 | 采纳：T0–T9 别名、Demo V1–V6（映射 §10.3）、196 条用例目录、确定性套件、内容/平衡验证、`ScenarioFile`/`MetricsReport`/`TraceEvent`、门禁 M0–M6 与反例；编号冲突列 O-14-01/03/11 | §1.3、§4.3–§4.4、§5、§9、§10.3、§11 | 种子文档（R1 收口） |
| `CONTRACTS-R0.md` v0.2（C-01/C-02/C-03/C-04、GATE-01…15、STAGE、WHEEL-01、SAVE-00..22；19:11 终稿） | 采纳：8 阶段 + `Publish` I/O、时间轮 4096、段 0–22、门禁与预算行号；本章不复制定义 | §0、§3、§5、§11.2 | 冻结契约（强制） |
| `evidence-ledger.md` v1.1（EV-04/05/09/10/12/13/15/18/22/23/24/26/29/30、EV-P16）与 `PERF_BUDGET.md` v1.0 / `prototype-results.md` | 采纳：现行/历史基线分列、数字戳、原型迁移门、原型数字只作量级；`EV-30` 外部数字不引用 | §1.4、§4.1、§6.1、§7.2、§11.2 | 台账（六档戳） |
| 裁决 `CONFLICT_ADJUDICATION.md`（DR-02/DR-04/DR-06/DR-07；D-02/D-10；BL-C-15/BL-C-19） | 采纳：V2 唯一现行基线、六档戳、原型迁移门、死亡入口统一、抽象人口仅压力档 | §1.4、§3、§4.1、§11.2 | 裁决（强制） |
| 专题 20（工程化、测试、社区治理与避坑） | 采纳：测试策略建议（分层/内容测试/长跑守恒/幽灵人口/确定性三件套/声明式不接线反例/空 catch 反例/未读字段审计） | §1.2、§3.4、§9.2、§11 | 专题（含源码核验） |
| `13-widelands`、`17-project-alice`、`23-thrive`、`06-rim-rs`、`33-zhulu-rebuild`、`18-cataclysm-dda`、`14-space-station-14`、`01-ashfolk`；反面 `02-gaia-maker`/`07-keeperrl`/`10/11-porcupine`/`28-cultivation-world-sim`/`21-sandspiel`/`22-sands-of-rust` | 采纳：无头场景回归、双实例逐 tick + 存读等价、双测试栈 + 内置 benchmark、`--play`、零依赖测试运行器 + 契约测试 + feature flag、存档金样 + 版本分支、YAML Linter + 集成测试、zod + 图标教训；反面作反例引用 | §1.2、§2、§9.2、§9.3、§10.4 | 公开源码/官方文档（具体行号见 fusion-notes §6） |
| `01-需求与约束.md` §3/§7/§8/§11；`12-确定性存档与重放.md` §1/§10/§13；`13-性能工程与基准.md` §8/§13；`04-气候与生态.md` §6；`05-生物与神话生物AI.md` §6/§8；`10-渲染与像素美术.md` §4/§9/§13；`11-UI与图标设计规范.md` §12 | 采纳：MUST 与验收方式、确定性分级/NWRP、报告字段与门禁、`Ledger`/`DeathCause`/`kill`、截图缩放与 LOD、图标门禁；引用不重定义 | 全文 | 蓝图 R1 稿 |

## 13. 决策记录

| 编号 | 决定 | 被否方案及最强论据 | 重访触发条件 | 来源 |
|---|---|---|---|---|
| D-14-01 | 物种账不变量统一引 04 §6.3 `Ledger::check` 13 列恒等式与 `wb_core::death::DeathCause`/`wb_sim::death::kill` 唯一入口；旧稿简化式作废。 | 被否：保留 14 自己的简化式"现存 = 初始 + 繁殖 − 捕获 − 病死 − 意外"，读者不必跳 04。最强论据：一页可读、公式短。 | 04 `Ledger` 拆列/加列或 `DeathCause` 追加变体时必须同步本章公式与映射；26 等需更细死因统计。 | C-15；BL-C-15；04 §6.2–§6.3；05 §6.1 |
| D-14-02 | 前作基线只引 EV-05（V2 20,000 步，`【前作实测·现行】`）；V1 十年数（EV-04）只作历史对照并标 `【旧构建·旧规则】`；不沿用 20 万抽象乡民作默认档；「9600 万」按 EV-23 代码事实；「SwiftShader 掉帧」按 EV-24 无实测删除。 | 被否：保留 V1 十年数字作历史下限对照并混入种子表。最强论据：连续展示"十年→五十年"的演进趋势。 | `evidence-ledger` EV-05 被 V2 复测替换或新 V2 样本；DR-02/DR-05 被新裁决推翻。 | C-19；DR-02/DR-05；EV-04/05/18/22/23/24/26 |
| D-14-03 | 测试分层采用 L0/L0'/L1–L7/L8/L9 共 11 档，与 26 种子 T0–T9 给出别名映射；不重编 26 的 T 编号。 | 被否：统一改用 T0–T9 一套编号。最强论据：少一套别名、与 26 章一致。 | 26 收口决定统一编号（主进程裁决）时，保留旧号为别名并更新 §1.3。 | R-SA §6.1；SA-39；26 种子 §1.1 |
| D-14-04 | 本章主编号采用 V0–V4（与 01 §8.2、R1 任务书一致）；26 种子 V1–V6 作为 26 章剧本主编号，并在 §10.3 给双向映射。 | 被否：14 直接改用 V1–V6。最强论据：R-SA §6.4 与 26 种子已有现成表。 | 16/26 收口冻结编号（O-14-01）；若裁决改为 V1–V6，本章 §10.2/§10.3 整体迁移并保留旧号为别名。 | 01 OQ-01-01；26 种子 §0.2/§6.3；INBOX 2026-12-17T22:10 |
| D-14-05 | 内容质量门三层（L1/L2/L3）策略归本章 §9、数据 schema 归 20、用例索引归 26；`every_relation_has_three_groups` 按规则而非 9 万对校验；未登记 26 的用例视为未定义。 | 被否：每物种手写三组夹具。最强论据：手工夹具更贴语义、更易读。 | 规则规模 >50k 或自动生成夹具误报率高；20 章 schema 迁移。 | GAP-15；R-CR §6.6；SA-45；PL-19 |
| D-14-06 | 确定性回归矩阵新增双实例逐 tick、阶段 checksum、LOD 切换顺序、观察者一致性、首个不匹配即停；积分层未过 `integrate_equals_precise_1000t` 不启用。 | 被否：只保留旧稿 4 条命令（线程/分批/逐步/跨进程）。最强论据：CI 时间短、实现简单。 | 12/13 确定性分级或积分方案升级；`HASH`/检查点间隔统一（O-14-11）。 | SA-41/SA-42；GAP-13；D12-08；13 §4 |
| D-14-07 | 截图矩阵 72 张保留 + 渲染 LOD/图层切换不改模拟哈希；跨机容差每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255；按 GPU 驱动族分目录；软件渲染单列。 | 被否：放宽跨机阈值或只比同机。最强论据：CI 跨机稳定性。 | 跨 GPU 驱动失败率 >20% 或 10 §4 LOD 阈值/25 章素材规格调整。 | SA-43；ART-B §6.1 G7；01 R-22；EV-24 |
| D-14-08 | 故障注入扩为 FT-01…FT-16 + 混沌；`assert_fault_is_caught` 保证每条至少一不变量捕获；失败保留种子/检查点/完整种子，不提高容差；新增故障类追加 FT-17+。 | 被否：保留旧 8 种故障即可。最强论据：够用且便宜。 | 试玩/线上发现新故障类；新不变量类型（如新预留/新缓存）出现。 | SA-44；R-SA §6.1；旧稿 §8 |
| D-14-09 | 原型迁移门（DR-06）：引用原型须 fixture+test+差异说明，否则 `[原型未迁移]` 且不得写进验收阈值；原型数字只作量级。 | 被否：把原型实测直接作为验收基线。最强论据：已有可信实测、省复测成本。 | 原型迁移到正式内核并获新 EV-P 行；GAP-P04/P18 关闭。 | DR-06；EV §7.1/§7.5；PB §0.3 |
| D-14-10 | `wb_headless scenario` 四类产物 + 退出码 0 判据 + `ScenarioFile`/`MetricsReport`/`TraceEvent` schema 归本章；规范输出名 `events.jsonl`（`events.log` 为别名，待 26 收口）。 | 被否：只输出 JSON 摘要。最强论据：轻量、易读。 | 26 收口统一输出名/目录（O-14-03/14）。 | GAP-18；PL-17/18；01 §8.1；26 种子 §8.2 |
| D-14-11 | 幽灵人口守卫每 400 步执行 9 项检查（含单写者静态扫描、四本账、工单 ≤800 步、注册表计数、抽象人口标注）；FT-16 注入必须被捕获。 | 被否：只做 debug 断言，release 不跑。最强论据：release 长跑零开销。 | release 长跑开销超预算或守卫误报；C-19 口径变化。 | PL-22；C-19；L-03/L-04/L-11 |
| D-14-12 | 覆盖门槛采用「三张清单为零」，不设覆盖率百分比；`cargo llvm-cov` 仅定位整块未测模块。 | 被否：设 80% 覆盖率门槛。最强论据：量化直观、易汇报。 | 三张清单稳定后重新评估覆盖率门槛。 | L-11；旧稿 §9；01 §11.2；26 种子 §1.4 |
| D-14-13 | 数值/行为回归基线偏离阈值初值（人口 ±30%、物种存活 ±20%、价格波动 ±25%，`[设计初值]`）由 M2/M4 校准；不得静默改阈值。 | 被否：不设阈值只存快照。最强论据：避免误报拖慢内容批次。 | 误报/漏报率实测结果（M2/M4）；内容档扩张。 | GAP-15；26 种子 §5.6；O-14-07 |
| D-14-14 | 官方入口三剧本与演出诚实性测试进 `verify`；demo 通过才允许更新里程碑状态；架构/内容改动后必须重跑受影响剧本。 | 被否：只在里程碑节点人工演示。最强论据：成本低、灵活。 | 16 章里程碑 DoD 调整；CI 时长超预算。 | GAP-18；PL-12/PL-18；PL-20；01 §8.3 |

## 14. 验收与测试（本章 MUST ↔ 测试 ID）

> 现状说明：`wb_headless` 与全部 `T-14-*` 均 `[实现后待跑]`；现有证据只有 `prototype/sim-core` 11 项单测（EV-P16，`【原型实测·开发机】`，`[原型未迁移]`）与 01/12/13 的文档级门禁条目；不得写成已通过。

### 14.1 本章 MUST 验收（M-14-xx）

| 编号 | MUST 验收 | 测试 ID / 方式 |
|---|---|---|
| M-14-01 | 分层 L0/L0'/L1–L7/L8/L9 全有入口、时机与失败含义；测试 ID 命名空间唯一、旧号不重编、26 章登记一致 | `T-14-01 test_layer_registry_complete`；`T-14-02 test_id_namespace_unique`（文档脚本）；§1.1/§1.3 |
| M-14-02 | 三组因果成对齐全；`FirstDivergence` 五字段结构与回显；断言必须可被故障注入证伪 | `T-14-03 first_divergence_schema_snapshot`；`T-14-04 causal_three_groups_complete`；§2 |
| M-14-03 | 四本账每步成立；物种账与 04 `Ledger::check` 13 列、`wb_core::death::DeathCause`、`wb_sim::death::kill` 唯一入口一致；无简化式/第二枚举/第二 `kill`；三处检查写进报告 | `T-14-05 invariant_ledger_identity_matches_04`（文档+静态扫描）；`T-14-06 single_death_kill_once`（引用 05 T05-14）；`T-14-07 invariants_three_places_report`；§3 |
| M-14-04 | 固定种子集与场景库入 `wb_data/seeds.ron`；种子只作复现命名；场景 RON 可往返；`wb_headless scenario` 四类产物齐全且退出码语义正确 | `T-14-08 seeds_ron_frozen`；`T-14-09 scenario_ron_roundtrip`；`T-14-10 scenario_four_outputs_exit_zero`；§4 |
| M-14-05 | 确定性矩阵 D1–D11 + 扩展 A–H 在 CI 快集/每晚按表执行；`--compare-threads 1,8`、`--compare-batch 1,2,5`、双实例、阶段 checksum、LOD 顺序、观察者一致性、首个不匹配即停 | `T-14-11 replay_matrix_ci_green`（聚合）；DA-01…DA-15；§5 |
| M-14-06 | 长跑 20,000 tick 三种子 + 80 年家谱（32,000 tick）+ 观察者/LOD 一致性 + 半程读档；累计事实在档案驱逐前累加；`audit_violations == 0` | `T-14-12 longrun_3seeds_20000`；`T-14-13 genealogy_80y`；`T-14-14 observer_consistency`；`T-14-15 lod_roundtrip_conservation`；§6 |
| M-14-07 | 截图矩阵 72 张 + 渲染 LOD/图层扩展；跨机容差与驱动族目录；图层切换/渲染 LOD 不改 `world_hash`；软件渲染单列 | `T-14-16 screenshot_tolerance_check`；`T-14-17 layer_and_render_lod_no_sim_hash_change`；AR-10；§7 |
| M-14-08 | 故障注入 FT-01…FT-16 全被捕获；`assert_fault_is_caught` 自检通过；混沌可复现且失败保留种子/检查点/完整种子 | `T-14-18 fault_injection_all_caught`；`T-14-19 chaos_seed_reproducible`；§8 |
| M-14-09 | 三张清单为零；内容三层门禁 0 error（未读字段/继承环/关系对称/规则健康/数值 lint/三组测试覆盖/规则覆盖/`data_hash`）；内容量产质量门六项 + 评审清单；数值/行为回归基线表冻结 | `T-14-20 coverage_map_zero_gaps`；`T-14-21 relation_three_groups_registry`；`T-14-22 gap_acceptance_map_zero_gaps`；`T-14-23 content_review_checklist_enforced`；`T-14-24 numeric_regression_baseline_freeze`；CN-01…CN-12；§9 |
| M-14-10 | Demo V0–V4 + 官方入口三剧本 + 演出诚实性测试 + 幽灵人口守卫；demo 通过才允许更新里程碑；demo 走正式入口 | `T-14-25 ghost_population_guard_400`；`T-14-26 demo_binding_milestone_status`；`EV-DEMO-01…06`；`OE-01…03`；`AR-11…16`；`FT-16`；§10 |
| M-14-11 | CI/DoD/报告字段/数字戳：`metrics.json` 必填字段齐全；报告无效不得登记 EV-P；数字口径戳检查脚本阻断；`verify.ps1` 在干净 checkout 可跑 | `T-14-27 benchreport_required_fields_doc_check`（引用 13 T-PERF-23）；`T-14-28 number_stamp_scan`；`T-14-29 dod_checklist_script`；§11 |
| M-14-12 | 原型迁移门：原型引用有 fixture+test+差异说明或 `[原型未迁移]` 且未写入验收阈值 | `T-14-30 prototype_reference_gate_scan`；§1.4 |
| M-14-13 | 状态诚实：现状标签只允许五种取值；无 `[未运行]` 写成已通过；无未带戳/未锚点的新数字当事实 | `T-14-31 status_label_lint`；§1.4/§4.4 |

### 14.2 本章自有测试明细（`T-14-xx`，均为验证机制自身）

| ID | 测试名 | 断言/判据 | 方式 |
|---|---|---|---|
| T-14-01 | `test_layer_registry_complete` | §1.1 表含 L0/L0'/L1–L7/L8/L9 共 11 行；每行有入口/时机/失败意味着；与 26 种子 T0–T9 映射表全覆盖 | 文档脚本 |
| T-14-02 | `test_id_namespace_unique` | 全蓝图测试 ID 前缀都在 §1.3 命名空间表；同一 ID 不被两章定义；旧号不删；研究稿建议号（SA/WX/CR 建议）未当测试 ID | 文档脚本 + 人工 |
| T-14-03 | `first_divergence_schema_snapshot` | `FirstDivergence` 五字段名称/类型与 §2.3 一致（insta 快照）；`first_divergence` 对首步不同与长度不同均返回 `Some` | 单测 |
| T-14-04 | `causal_three_groups_complete` | `wb_data::relations()` 每条规则存在 `causal_<id>_{triggers,blocked,late}`；缺一失败 | 注册表测试 |
| T-14-05 | `invariant_ledger_identity_matches_04` | 14/26 无简化物种账公式；`enum DeathCause` 全仓仅 1 处（`wb_core::death`）；`Ledger` 公式与 04 §6.3 逐项一致 | 文档+静态扫描 |
| T-14-06 | `single_death_kill_once` | 同一猎物两次 `kill` 仅一次生效、1 具尸体、`predated +1`、`Meal` 各 1；`kill` 返回 `None` 二次调用 | 单测（05 T05-14/H-09） |
| T-14-07 | `invariants_three_places_report` | debug 断言、长跑每 400 步、基准末尾三处都调 `check`；报告 `invariants` 含 7 项布尔 + `details`；任一 false 非零退出 | 单测 + 集成 |
| T-14-08 | `seeds_ron_frozen` | `wb_data/seeds.ron` 含 §4.1 全部种子与用途；未登记种子被 `scenario` 拒绝；`world_seed`/`scenario_salt` 分离 | 单测 |
| T-14-09 | `scenario_ron_roundtrip` | `ScenarioFile` RON 往返逐字段一致；未知字段按 `deny_unknown_fields` 拒绝；断言引用不存在的用例 ID 报错 | 单测 |
| T-14-10 | `scenario_four_outputs_exit_zero` | `wb_headless scenario` 产出 `trace.jsonl`/`events.jsonl`/`metrics.json`/`screenshots/` + `asserts.txt` + `manifest.json`；缺一或断言失败时退出码非 0 | 集成 |
| T-14-11 | `replay_matrix_ci_green` | D1–D11 + 扩展 A–H 按 §5.3 节奏通过；`.wbd` 取证包可生成；首个不匹配即停 | CI 聚合 |
| T-14-12 | `longrun_3seeds_20000` | 三种子 20,000 tick 完成；`audit_violations == 0`；半程读档 `--compare-end` 逐字段一致 | 长跑 |
| T-14-13 | `genealogy_80y` | 32,000 tick 后 `check_genealogy` 返回 `Ok`；每个活人可溯源、无孤儿、死者可查 | 长跑 |
| T-14-14 | `observer_consistency` | 一直观察 vs 从未观察摘要一致（误差界内）；观察不消耗模拟随机；相机移动不改 `world_hash`（引用 T-PERF-15/16、DA-08） | 集成 |
| T-14-15 | `lod_roundtrip_conservation` | LOD 升降往返人口/物品误差 0、事件率误差 ≤1‰；`lod_expands_to_ids` 通过；身份不丢 | 集成 |
| T-14-16 | `screenshot_tolerance_check` | 同机逐像素；跨机每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255；基线按 GPU 驱动族分目录；`software_renderer` 单列 | 集成 |
| T-14-17 | `layer_and_render_lod_no_sim_hash_change` | 图层切换/渲染 LOD 切换/画质档切换前后 `world_hash` 不变（引用 T-PERF-21、T-PF-04/05） | 集成 |
| T-14-18 | `fault_injection_all_caught` | FT-01…FT-16 各 `assert_fault_is_caught` 通过；`fault --all` 退出码 0；每条至少 1 条不变量/断言失败 | 集成 |
| T-14-19 | `chaos_seed_reproducible` | 同 `--seed --steps` 两次 `chaos` 终态 `world_hash` 相同；不 panic/不变量成立；失败保留检查点、命令与完整种子 | 集成 |
| T-14-20 | `coverage_map_zero_gaps` | `docs/coverage-map.md` 由脚本生成；01 全部 MUST（除 X8）各 ≥1 个测试 ID/截图；零缺口 | 文档脚本 |
| T-14-21 | `relation_three_groups_registry` | 注册表驱动三组测试覆盖按规则校验；新增关系缺三组即 `cargo test` 失败（§9.1 代码） | 注册表测试 |
| T-14-22 | `gap_acceptance_map_zero_gaps` | 每个 GAP（GAP-15/18/13/02/04/19 等）至少一个验收用例 ID 并出现在 26 索引 | 文档脚本 |
| T-14-23 | `content_review_checklist_enforced` | 删除内容卡片字段/图标/三组夹具/biome 引用任一，CI 失败并指出 ID；未读字段审计 0；`data_hash` 变化有说明 | 内容门禁 |
| T-14-24 | `numeric_regression_baseline_freeze` | 基线表绑定 build+`data_hash`；偏离阈值超限触发评审；同 build+`data_hash` 3 次运行取中位数；波动 >10% 标环境不稳定 | 文档+基准 |
| T-14-25 | `ghost_population_guard_400` | 每 400 步 9 项守卫；FT-16 注入被捕获并输出 `FirstDivergence`；`audit_violations == 0` | 长跑集成 |
| T-14-26 | `demo_binding_milestone_status` | 无 demo 通过记录时禁止更新里程碑状态；改动架构/内容后受影响 V 门标记为"待重跑" | 流程脚本/人工 |
| T-14-27 | `benchreport_required_fields_doc_check` | `MetricsReport`/`BenchReport` 全部必填字段存在；缺一报告无效且不得登记 EV-P（引用 13 T-PERF-23） | 文档脚本 |
| T-14-28 | `number_stamp_scan` | 正文数字（≥2 位）带六档戳/原型戳/EV ID 或公式内常量例外；无悬空 EV；旧数字黑名单零命中 | 脚本（CI） |
| T-14-29 | `dod_checklist_script` | §11.3 DoD 各项都有可执行命令/脚本或人工走查表；`verify.ps1` 在干净 checkout 可运行 | 脚本 |
| T-14-30 | `prototype_reference_gate_scan` | 正文引用 `prototype/` 结论处均带 fixture+test+差异说明或 `[原型未迁移]`；EV-P 缺绑定即失败 | 文档脚本 |
| T-14-31 | `status_label_lint` | 现状标签 ∈ {`[未运行]`,`[原型通过]`,`[原型未迁移]`,`[实现后待跑]`,`[人工审看·未做]`}；无"全部通过"无记录；`[设计估算]` 未被写成实测 | 文档脚本（CI） |

### 14.3 C/GAP 处置对照（本章 owner 范围）

| 编号 | 处置 | 落点 | 验收/说明 |
|---|---|---|---|
| **C-15** 死亡入口与三套 `DeathCause` | **已处置**：物种账改引 04 §6.3 `Ledger::check` 13 列恒等式；统一 `wb_core::death::DeathCause` 与 `wb_sim::death::kill` 唯一入口；补充验证时机与映射测试 | §3.1–§3.3；§14.1 M-14-03 | `T-14-05/06/07`；`enum DeathCause` 全仓唯一；`kill` 二次调用返回 `None`；无简化式 |
| **C-19** 前作基线陈旧 + 抽象乡民 | **已处置**：种子表只引 EV-05（V2 20,000 步，`【前作实测·现行】`）；V1 十年数（EV-04）移历史对照并标 `【旧构建·旧规则】`；31337 压力档显式标注、不沿用 5 万–20 万抽象乡民作默认档；旧门槛（初始乡民 >5 万）不沿用；EV-23/24 订正「9600 万」「SwiftShader」 | §4.1、§6.1、§9.5 | 种子表无 V1 基线；R2 抽检每个"前作基线"均能定位 EV 行；`T-14-08` |
| **GAP-15** 内容量产质量门 | **已处置**：三层门禁（L1/L2/L3）+ 内容量产质量门六项 + 内容评审清单 + 数值/行为回归基线表 + 性能按内容量缩放 + 注册表派生测试 | §9.1–§9.6；§14.1 M-14-09 | `CN-01…CN-12`；`T-14-20…24`；删字段/图标/夹具 CI 失败 |
| **GAP-18** demo 验证与多轮迭代 | **已处置**：`wb_headless scenario` 输入/四类产物/退出码定义；Demo V0–V4 剧本；V0–V4↔V1–V6 映射；官方三入口 + 演出诚实性 + 绑定规则 + 三轮验证纪律 + 验收五问 | §4.3–§4.4、§10.1–§10.6；§14.1 M-14-10 | `EV-DEMO-01…06`、`OE-01…03`、`AR-11…16`、`T-14-26`；demo 通过才更新里程碑 |
| **GAP-13** 远区积分/观察者一致性/LOD 语义（测试侧） | **已处置（测试侧）**：确定性矩阵补 DA-07/DA-08/DA-11、LOD 顺序/往返、观察者一致性与积分等价门禁；未过测试不得启用积分；LOD 非相机决定 | §5.2、§5.5、§6.4；§14.1 M-14-05/06 | 引用 13 §4.3–§4.4 `T-PERF-13/14/15/16/17/18`；`integrate_equals_precise_1000t`；形式化公式归 13 |

### 14.4 测试族与用例索引摘要（27 章/26 章收口引用）

- 本章自有：`T-14-01…T-14-31`（31 条元测试）+ `M-14-01…M-14-13`（13 条 MUST）。
- 跨章族（定义在 owner、索引在 26）：`T-WG-*`（03/04/19）、`T-ECO-*`（04）、`T05-*`（05）、`T01–T30`+`H-*`（06/07/08）、`P-*`（09）、`R10-*`/`ART-T*`（10/11/25）、`M-12-*`+named（12）、`T-PERF-*`（13）、`T-REF-*`（17）、`R-*`（01）；横切：`DA-*`、`CN-*`、`AR-*`、`FT-*`、`S-*`/`S0–S4`、`OE-*`、`EV-DEMO-*`。
- 26 种子登记 196 条（含 6 条 demo 聚合，`[依据: DEMO_VALIDATION_PLAN §3.5]`，以 26 落盘为准；不得用条数当通过率）。

## 15. 开放问题

| 编号 | 问题 | 类型 | owner | 验证方式 / 关闭条件 |
|---|---|---|---|---|
| O-14-01 | **Demo 编号未冻结**：14/01 用 V0–V4，26 种子用 V1–V6（门 M0–M6），R1 任务书 16 章用 `M0–M9 + C1–C6 + A1–A3 + V0–V4`，草案 16 为 M0–M14；本章已给双向映射（§10.3），但主编号须 16/26 收口裁决 | `[待裁决]` | 16 / 26 / 主进程 | 16 R1 稿与 26 章采用同一主编号并在两章映射表一致；不一致处以 16 为准（INBOX 已记录 2026-12-17T22:10 + 本章追加） |
| O-14-02 | **内容档 C0/C1/C2 口径不一致**：01 §7.1 写 X1 首批 40→二批 120→三批 300–500、X2 编译后可求值规则 20,000–50,000；13 §1.4/PB-07 写 C0=40、C1=150、C2=300+ 且 C2 规则 10,000+；本章未复制两套数字 | `[待裁决]` | 13 / 16 / 20 / 01 | 13 §1.4、01 §7.1、20 批次表与 16 C1 里程碑统一"物种二批/规则总数"口径；`T-14-24` 引用的内容档随之更新 |
| O-14-03 | **输出文件名不一致**：01 §8.1 与本章规定 `events.jsonl`，26 种子 §2.0 写 `events.log`；`asserts.txt` 格式亦需统一 | `[待裁决]` | 14 / 26 | 26 收口统一为 `events.jsonl`（`events.log` 仅别名）或反之；`T-14-10` 断言按统一名 |
| O-14-04 | `FirstDivergence` 是否增加 `phase`/`field` 字段以与 12 §10.3 的 `Diverge` 对齐？当前保留旧稿五项（26 种子 §8.2 同） | `[待裁决]` | 12 / 14 / 26 | 若 26 需要统一结构，加字段走 minor 并更新 `T-14-03` 快照；否则维持五项并把阶段定位留给 `Diverge` |
| O-14-05 | 1000 年长跑（400,000 tick，【推算】1000×400）的可行性/是否采用"宏观倍速替代口径"；默认档 P95 按 13 §1.3 推算的纯模拟时长可能使 weekly 不可接受 | `[待裁决]` | 16 / 26 / 主进程 | 主进程裁决：保留 nightly/weekly 原口径，或定义"宏观 1000 年"替代口径（不得擅设）；写入 26 剧本与 16 里程碑 |
| O-14-06 | 压力档 200,000 抽象人口是否保留（C-19/DR-05 不沿用前作 50,000–200,000 档；PB §3.7 仅压力档显式标注）；31337 的用途与人口档由 M13 重定 | `[待裁决]` | 主进程 / 13 | M13 按实测重定人口档并同步 01 §3/13 §1.3/本章 §4.1；保留则维持"仅压力档、HUD 标注、不进 LifeArchive、可展开" |
| O-14-07 | 数值/行为回归偏离阈值初值（人口 ±30%、物种存活 ±20%、价格波动 ±25%，`[设计初值]`）与 `[EV-R 待分配: 内容回归偏离阈值初值]` | `[待验证]` | 20 / 26 / 测试 owner | M2/M4 实测校准后回填正式 EV-R 号与 20 章平衡区间；不得静默改阈值 |
| O-14-08 | 截图 3 缩放档取值（01 §8.1 引 ART-B ART-24 的 3.5/14/48 px/格 `[推算]`）与 10 §4 滞回边界、16 px/格基线的关系；跨 GPU 驱动族样本不足 | `[待验证]` | 10 / 25 / 测试 owner | 10 §13 `R10-SHOT-01` 与 26 AR-10 回填；跨驱动族采样 ≥3 族后复核容差 |
| O-14-09 | `render-demo`/`script-bench` 结果尚未登记 EV-P（预留 EV-P17…P24 / EV-P25…P28）；渲染帧率/截图/脚本隔离门禁（GATE-12/13）`[待实测 GAP-P02/P03]` | `[待实测]` | 渲染原型 owner / 13 / 台账 | 结果写入 `prototype-results.md` 并分配 EV-P；本章 §7/§11 阈值随之启用，此前不得引用渲染数字 |
| O-14-10 | 故障注入全集（16 条）与混沌在提交级还是仅 nightly 阻断；`fault --all` 的单条耗时是否允许拆批 | `[待验证]` | 14 / 26 | 实测 `fault --all` 耗时后决定提交级子集（建议 P0 的 FT-01…08/14/15/16 进提交级，其余 nightly；`[设计估算]`） |
| O-14-11 | **回放检查点间隔不一致**：12 §10.2 NWRP 建议每 400 tick 一条 `StateHash`（1 世界年）；26 种子 §4.3 建议每 200 tick（20 s 模拟）；另有 `HASH` 系统每 50 tick（`〔R0:C-02/FREQ〕`） | `[待裁决]` | 12 / 14 / 26 | 12 章 owner 裁决：NWRP 检查点与 `HASH` 调试摘要分两级（如 400 tick StateHash + 50 tick 哈希日志或只保留一级），写入 12 §10.2 与本章 §5.4 |
| O-14-12 | 混沌测试的最小种子集、步数与随机命令分布未定；是否纳入 nightly 报告 | `[待验证]` | 14 / 26 | 先以 3 个种子 × `--steps` 默认值跑通，再按发现率调参；写入 26 种子 §4.1 新增种子清单 |
| O-14-13 | 内容评审清单（§9.4）中人工评审项是否阻断合并（阻断 vs warning） | `[待裁决]` | 主进程 / 20 | 先按 warning 并记录，连续两批内容出现同类问题后升为阻断 |
| O-14-14 | `wb_headless scenario` 与 `wb_app` 截图的 `--out` 目录布局/文件名模板未完全统一（01 §8.1 的 `screenshots/<name>_<tick>_<zoom>.png` vs 26 种子 §8.1 的 `screenshots/` 与驱动族子目录） | `[待验证]` | 14 / 26 / 10 | 26 收口在 §8.1 写死目录模板；本章 §4.4/§7.2 跟随 |
| O-14-15 | R0 v0.2 与旧稿对齐项：时间轮 4096 桶（`〔R0:C-02/WHEEL-01〕`，13 §5.3 旧 1024 桶口径作废）；阶段为"8 阶段 + `Publish` I/O 子步"；C-02 `SystemId` 以 §2.2 现行表为准。本章已按 v0.2 终稿引用，待 13/02 同步后由 R2 复核 | `[待验证]` | 13 / 02 / R2 | 13 §5.3/§2.1 与 R0 v0.2 逐字对齐；本章 grep 无"9 阶段/1024 桶"旧表述 |
| O-14-16 | EV-R 候选（CI 时间预算 `[设计估算]`、偏离阈值初值、检查点/审计间隔、截图容差继承值、16 条故障计数等）待台账维护者分配正式 EV-R 号 | `[待验证]` | 台账 owner / 14 | 按 EV §8 在 R1 波次收口分配 EV-R-xx 并写入 §8.5；正文保留 `[EV-R 待分配: …]` 直至分配 |

## 读完必须能回答

- 为什么三组测试都通过还不够，还要记录第一处分歧？分歧记录里固定有哪五项？（§2.1/§2.3：`observer/tick/action/event/resource_delta`；阶段级定位另用 12 §10.3 `Diverge`/`.wbd`。）
- 四本账各是什么？物种账为什么不写简化式？`kill` 为什么只有一个？（§3.1–§3.2：人口两式、物料、04 `Ledger::check` 13 列恒等式、营养；C-15 统一 `DeathCause` 与 `wb_sim::death::kill`，一具尸体一次、重复调用返回 `None`。）
- 为什么 release 长跑里 `debug_assert!` 不生效，要怎么补？三处检查在哪？新增哪些不变量？（§3.3：debug 每步、长跑每 400 步/读档后/年切换/`--audit-every`、bench 末尾每 1,000 步；加 reservation/spatial/identity。）
- 幽灵人口守卫检查哪 9 项？FT-16 注入什么？`audit_violations` 要求是多少？（§3.4；§8.1；`0`。）
- 重放确定性要比较哪些维度？各用什么命令？（§5.2–§5.3：D1–D11 + 扩展 A–H；`--compare-threads 1,8`、`--compare-batch 1,2,5`、`--step-callback`、双实例、阶段 checksum、LOD 顺序、观察者一致性、`--verify --strict`、`--diff`、`net-loopback`。）
- 长跑为什么要在档案驱逐前累计事实？期末数字哪里会骗人？前作现行基线是多少、旧基线为何不能用？（§6.1：L31/EV-13；EV-05：224/146/174 人、11/9/7 镇、各 3 政权、死亡均寿终、存档 5.52–5.86 MB；V1 十年数 EV-04 是 `【旧构建·旧规则】`，C-19/DR-02。）
- 80 年家谱与 100 年/1000 年各是多少 tick？1000 年为何只放 weekly？观察者一致性测什么？（§6.2–§6.4：32,000 / 40,000 / 400,000 tick【推算】；O-14-05；一直观察 vs 从未观察摘要一致、观察不消耗模拟随机。）
- 截图矩阵 72 张怎么算？容差与驱动族如何处理？图层切换/渲染 LOD 改不改模拟哈希？（§7.1–§7.3：4×3×6；同机逐像素、跨机每通道 ≤2/差异像素 ≤0.5%/MAD ≤2/255、按 GPU 驱动族分目录、软件渲染单列；均不改 `world_hash`。）
- 故障注入 FT-01…FT-16 各自期望是什么？`assert_fault_is_caught` 说明什么？（§8.1–§8.2：每条故障至少被一个不变量或断言捕获，否则说明断言无效。）
- 内容三层门禁（L1/L2/L3）各查什么？新增一个物种要过哪六项？"三张清单为零"是哪三张？数值回归偏离阈值是多少？（§9.1–§9.5：MUST→测试、关系→三组、GAP→用例；内容卡片/validate/三组骨架/数值回归/性能预算/评审清单；±30%/±20%/±25% 为 `[设计初值]`。）
- 什么算"demo 通过"？`wb_headless scenario` 输出哪四类产物？`FirstDivergence` 与 `MetricsReport` 各有哪些必填字段？V0–V4 与 26 种子 V1–V6 怎么映射？（§10.1–§10.3、§4.4；退出码 0 ⇔ 全部断言通过 + 四类产物 + 必填字段 + 截图容差；V0 垂直切片、V1 demo、V2 故事回归、V3 生态/天气/灾害、V4 美术/性能/跨平台。）
- 官方入口三剧本与演出诚实性测试各有哪些？"demo 通过才打勾"绑定在哪？验收五问是什么？（§10.4–§10.6；`first-minute`/`first-accident`/`first-year`；`display_count_equals_roster` 等；§11.3 DoD。）
- 原型迁移门（DR-06）要求什么？为什么原型数字不能直接当验收阈值？（§1.4：fixture+test+差异说明，否则 `[原型未迁移]`；sim-core 仅证明简化 CA 的局部一致性，不覆盖生产规则/整机/积分，EV-P16。）
- 本章按 R0 v0.2 终稿引用了哪些口径？（§0/§5/§11.2：8 阶段 + `Publish` I/O 子步、时间轮 4096（`WHEEL-01`）、段 0–22（`SAVE-*`）、`GATE-01…15`；预算/阶段数字只引 13 §1.3 与〔R0:C-04〕，本章不复制第二套。）
