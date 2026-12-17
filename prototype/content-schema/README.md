# content-schema — 《新世界盒》内容校验原型（CreatureDef Schema + 规则 DSL）

独立 Cargo 项目（不依赖引擎）：按 `synthesis/blueprint/research-content-creature-rules.md` 的 CreatureDef Schema（§2）与规则 DSL 草案（§3）在 Rust 上实现最小可运行的内容管线——
**解析（serde + RON）→ 继承/补丁/变体合并 → Schema 校验 → 引用完整性 → 标签倒排/事件索引 → 规则匹配烟测 → 压力数据集生成与基准**。
目的是验证“数百种生物 × 数万条 trigger→when→then 规则”的数据组织、解析、校验、引用完整性与索引构建是否可行，以及耗时/内存花在哪里。

- 实测结果全文：`synthesis/blueprint/prototype-results.md` 的 `## content-schema 内容校验原型（2026-12-17）` 一节
- 摘要：`synthesis/blueprint/prototype-results-SUMMARY.md`
- 原始输出：`results/validate.txt`、`results/demo-errors.txt`、`results/gen_500_5000.txt`、`results/run1.txt`、`results/run2.txt`、`results/run3.txt`

---

## 1. 环境与依赖

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1`、`x86_64-pc-windows-msvc`
- 测试机：12th Gen Intel(R) Core(TM) i7-12700H（14 核 / 20 逻辑线程，24 MiB L3）、15.8 GiB RAM、Windows 11 Home China 10.0.26100；测试期间机器有背景负载（未独占）
- 依赖（最小集，crates.io 经代理 `127.0.0.1:7892` 下载）：`serde 1.0.230`（derive）、`ron 0.8.1`（传递依赖 base64/bitflags）。**未引入 TOML/JSON/正则/并发框架**。
- 构建配置：`[profile.release] opt-level=3, lto="thin", codegen-units=1`
- 内存计量：自写计数全局分配器（`src/alloc.rs`，包装 `System`，统计存活/峰值字节），不是 `size_of` 估算。
- 计时：`std::time::Instant`；每个规模跑 3 次完整管线（每次重读磁盘），每次 100 个查询（先 10 个热身）取中位数/均值/P95/max；结果表取 3 次运行的中位数。

### 为什么用 RON（而非 TOML/JSON）

1. 草案 §2.3 已定 RON 为主格式；`serde + ron` 能把 `enum` 变体（`Trigger::Tick { every }`、`Condition::All([...])`、`Effect::If(...)`）与结构体一一映射，不需要自造 tag 字段，天然是“闭合变体”；
2. `#[serde(deny_unknown_fields)]` 一行就能抓拼写错误，`ron::error::SpannedError` 自带 `line/col`；
3. TOML 表达嵌套枚举/递归条件树很别扭（需要自造 `type=`），JSON 冗长且无注释；
4. **但草案里的 DSL 写法并非全部是合法 RON**（比较运算符、未加引号的标识参数等，见 §7），且 RON 0.8 默认要求 `Option` 字段写 `Some(...)`——本项目在**反序列化时启用 `implicit_some` 扩展**（`ron::Options::with_default_extension(Extensions::IMPLICIT_SOME)`），使 `lod_class: Stat` 可直接落到 `Option<LodClass>`，与草案 §2.4 的省略写法兼容。这是必须写进格式约定的关键点。

---

## 2. 目录结构

```
prototype/content-schema/
├─ Cargo.toml / Cargo.lock
├─ src/
│  ├─ model.rs        CreatureDef（12 组字段的可校验子集）+ Registry + 规则 DSL 枚举（Trigger/Condition/Effect/Source）+ Q12 定点 + 编辑距离建议
│  ├─ loader.rs       读目录(BFS)、RON 解析（带 line:col + serde 建议）、extends 合并/环检测、patch 应用、variants 展开、Diag 诊断
│  ├─ validate.rs     L1 Schema/范围/必填/LOD-神话一致性 + L2 引用完整性（species/tag/biome/status/trait/item/event/intent/state/zone/forage）+ 规则健康 + lint
│  ├─ index.rs        TagMask(u128 位集)、need_subject/need_target、ev_index（priority DESC, rule_id ASC 冻结）、periodic 分桶、tag_index、match_event 引擎
│  ├─ pipeline.rs     管线编排（parse_texts / read_and_parse_dir / finish），计时
│  ├─ generator.rs    压力数据生成器（N 生物 / M 规则，确定性；--gen 与 --bench 共用）
│  ├─ bench.rs        基准：物化数据集、分阶段计时、100 查询中位数/P95、堆内存计量
│  ├─ smoke.rs        5 个手工事件上下文 → 匹配/排序/取 Top-5
│  ├─ demo.rs         data/invalid/ 故意错误样本 → 全部诊断
│  ├─ alloc.rs        计数全局分配器
│  └─ main.rs         CLI
├─ data/
│  ├─ registry.ron    注册表：tags(67) / biomes(26) / damage_types(10) / status_effects(24) / traits(15) / events(20) / items(46) / weather(11) / intents(16) / state_tables(7) / states(10) / zones(4) / targets(3) / forage(9)
│  ├─ creatures/      53 个手写 .ron：8 个 abstract 模板 + 45 个具体生物（变体展开后 64 个 concrete / 19 个变体实例）
│  ├─ rules/          6 个手写 .ron：29 条规则（模板 3 + 草案 R-01…R-24 改写 + 额外 2 条）
│  ├─ invalid/        故意错误样本（6 个生物文件 + 1 个规则文件），演示诊断
│  └─ generated/      --gen / --bench 生成（可删，随时重建）：gen_500_5000、bench_500_5000、bench_1000_20000
├─ tests/pipeline_tests.rs   10 项集成测试
└─ results/           原始 stdout 日志
```

---

## 3. 运行方式

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target'
cd prototype/content-schema
cargo test --release                 # 10 项集成测试（约 0.15 s）
cargo run --release                  # 校验 data/ 手写内容 + 5 个场景的规则匹配烟测
cargo run --release -- --demo-errors # 对 data/invalid/ 输出全部诊断（file:line:col / entry+path / hint）
cargo run --release -- --gen 500 --rules 5000 --out data/generated/gen_500_5000
cargo run --release -- --bench --times 3     # 生成并基准 500/5000 与 1000/20000（全量约 2–4 s）
```

- `--bench` 默认规模 `(500,5000)`、`(1000,20000)`，可 `--scales 500:5000,1000:20000` 覆盖；`--data DIR` 指定数据目录（默认 `data`）。
- 结果日志：`results/run{1,2,3}.txt` 为 3 次 `--bench --times 3` 的完整 stdout；`results/validate.txt`、`results/demo-errors.txt`、`results/gen_500_5000.txt` 为对应命令输出。
- 生成的数据集在 `data/generated/`（`bench_500_5000` 2.79 MiB、`bench_1000_20000` 9.30 MiB），每次 `--bench` 会重建。

---

## 4. 数据说明

### 4.1 手写样例（`data/creatures/` + `data/rules/`）

| 项 | 数量 | 说明 |
|---|---:|---|
| 文件 | 53 生物 + 6 规则 + 1 注册表 | 共 80,177 B（78.3 KiB） |
| abstract 模板 | 8 | `tpl_grazer_base`、`tpl_herd_base`、`tpl_predator_base`、`tpl_fantasy_base`、`tpl_undead_base`、`tpl_elemental_base`、`tpl_mythic_base`、`tpl_sapient_base` |
| 具体生物（手写） | 45 | 覆盖 12 个原型：食草/群居/食叶/独居捕食/群猎/幻想/亡灵/元素/巨兽/神话/恶魔/智慧种族；LOD 0–3 全覆盖（`Stat`/`Herd`/`Individual`/`Hero`）；`myth_tier` 0–4 全覆盖 |
| 变体实例 | 19（展开后） | 继承父定义 + 变体标签并集 + 变体补丁，展开 id 为 `父id.变体名`（如 `wolf_grey.white`、`wolf_grey.dire`、`bone_dragon.frost`、`roc.storm`） |
| 机制覆盖 | — | `extends` 单继承/多层继承（`tpl_herd_base → tpl_grazer_base`）/**多继承**（`bone_dragon: ["tpl_mythic_base","tpl_undead_base"]`）；`patch` 六类指令（`ReplaceNum`/`ReplaceStr`/`Relative`/`Proportional`/`Append`/`Delete`，如鱼群用 `Delete` 删掉父模板的 `mammal`/`ground` 标签）；`variants`；`stages`（狼：pup/adult，age 连续覆盖 [0,1]）；`tags` 并集；`tame`/`myth`/`needs`/`drops` 等 |
| 规则 | 29 | 3 个 `Template`（`tpl_predation`/`tpl_fear`/`tpl_contagion`）+ 24 条草案 R-01…R-24 的合法 RON 改写 + `r_fire_elemental_absorb`、`r_zombie_grapple`（`source: Variant(def: "zombie_walker")`）；覆盖 5 类触发器（`Event`/`Tick(every)`/`Contact`/`Enter`/`StateEnter`）与 `Handwritten`/`Template`/`Derived`/`Variant` 四种来源 |

### 4.2 压力数据集生成器（`--gen N --rules M`）

- 确定性（SplitMix64 派生；seed 默认 20261217）。生物：`N/25` 限制在 2–12 个 abstract 模板 + 其余具体生物；约 80% 用 `extends` 模板并把与父相同的字段从 RON 中省略（只写差异，真实模拟手写继承）；约 25% 带 1–2 个变体、约 10% 带成长阶段；栖息地/食性/掉落/攻击均引用注册表内的合法 ID，捕食者 `Prey(...)` 指向已生成的食草/群居物种。规则：3 条模板 + 其余按 12 原型循环生成 `All([cond×1..4]) → [effect×1..3]`（嵌套 `If`/`Chain`/`ForEach`/`Chance`），约 20% 为 `Tick(every: 2/4/6/8/10/12/16/20)`，`source` 混合 Handwritten 50% / Derived 30% / Variant 5%（其余为 Derived 另一模板）；引用全部合法。
- 规模：`--gen 500 --rules 5000` → 500 生物文件（500 声明 = 12 模板 + 488 具体，展开后 671 concrete）+ 26 规则文件，2.79 MiB；`1000/20000` → 1000 生物文件 + 101 规则文件，9.30 MiB（展开后 1355 concrete）。
- 生成+写盘耗时（不计入管线基准）：500/5000 约 0.23–0.25 s；1000/20000 约 0.53 s（含 RON pretty 序列化）。两个规模均 **0 error / 0 warning** 通过全部校验。

### 4.3 故意错误样本（`data/invalid/`）

- `creatures/`：枚举拼写错（`Predatr` → `E-PARSE-CREATURE` 带 `file:line:col` 与“是否想写 `Predator`？”）、未知字段 `hp_`（带行号）、范围/取值越界大杂烩（`bad_range.ron`，触发 ~40 条 `E-RANGE`/`E-REF-*`/`E-PATCH-*`/`E-STAGE-*`）、未知补丁路径（`E-PATCH-APPLY`）、继承环 `cycle_a ↔ cycle_b`（`E-EXTENDS-CYCLE`）、父模板拼错（`E-EXTENDS-MISSING` + 建议 `tpl_grazer_base`）。
- `rules/bad_rules.ron`：`Tick(every: 0)`、`priority=5000`、`weight=1.5`、`Not(Not(...))`、未知 tag/status/biome/species/event、恒真条件（手写规则）、空 `All([])`/`then: []`/`Chain([])`、事件名拼错（`damged` → 建议 `damaged`）、`Derived.from` 指向不存在/非模板规则、`Variant.def` 拼错（`wolff_grey` → 建议 `wolf_grey`）、`Log` 本地化键无命名空间、重复规则 id。
- `content-schema --demo-errors` 在样本上输出 79 条 error + 2 条 warning；集成测试断言 22 类诊断码全部出现、每条 error 都有 hint 或 `line:col`、解析错误必有行列。

---

## 5. 管线与实现要点

```
读目录(BFS, .ron 排序) → 解析(serde+RON, SpannedError→file:line:col) → 合并 extends(后者覆盖前者, tags 并集)
  → 应用自身 patch → 展开 variants(父id.变体名, 并集 tags, 应用变体 patch)
  → validate()（L1 Schema/范围/必填/一致性；L2 引用完整性；规则健康）
  → 建索引（tag_index / ev_index / periodic / need_subject+need_target 位集）→ 只读使用
```

- **继承合并**（`loader.rs::overlay`）：标量/结构体字段“子有值覆盖父、否则继承”（结构体整体替换）；`tags` 是并集（父在前）；`variants` 不继承；`extends` 从左到右依次 overlay，子自身最后覆盖。环/缺失父用显式栈 DFS 检测，不 panic、一次报全。
- **补丁**：数值路径白名单（`hp`、`armor.<通道>`、`locomotion.*`、`attack[i].damage_bonus|cooldown`、`reproduce.*`、`capacity.global_cap`、`perception.*`、`social.*`、`temperament.*`），字符串路径（`palette`/`sprite`/`faction`/`taxonomy.*`/`brain.base_state`），列表路径（`tags`/`habitat`/`prey_of`）。未知路径报 `E-PATCH-APPLY`/`E-PATCH-PATH` 并给最近合法路径。
- **Q12 定点**：RON 里写十进制（`0.03`/`0.80`），反序列化即四舍五入成 `i32`（1.0 = 4096），之后全程整数；`0.8 → 3277 → 显示 0.8000`。`0.6` 显示为 `0.6001` 是 4 位小数取整的显示误差（真值 2458/4096），不是解析错误。
- **校验**：要点包括 id 命名/唯一、必填字段、各字段范围、`lod_class`/`myth_tier`/繁殖一致性（`myth_tier ≥ 3` 必须 `Hero` 且 `mode: none`）、`myth` 段要求、`stages` 连续覆盖 `[0,1]`、变体权重和 ≤ 1、DPS lint（普通 ≤ 3.0、神话 ≤ 20）、`myth.immune ≥ 2` 提示等；引用校验覆盖 species（含“引用了 abstract 模板”专门提示）、tag、biome、status_effect、trait、item、event、intent、state_table、state、zone、target、forage、damage_type、log 键命名空间；规则健康覆盖 `weight ∈ [0,1]`、`priority ∈ [-1000,1000]`、`Tick(every) ∈ 1..=10000`、`cooldown ≤ 60000`、恒真/恒假仅允许模板、`Not(Not)`、空 `All/Any/Chain`、各概率/阈值范围、`Derived.from` 必须存在且为 `Source::Template`。
- **诊断**（`loader.rs::Diag`）：统一渲染为
  `error[E-REF-SPECIES] invalid/rules/bad_rules.ron [r_bad_trigger] @ then[2].Spawn: 引用了不存在的生物 species `wolff_grey` | hint: 是否想写 `wolf_grey`？`
  或解析错误 `error[E-PARSE-CREATURE] bad_enum.ron:6:28 @ <parse>: RON 解析/serde 失败: ... | hint: 未识别的枚举变体 `Predatr`，是否想写 `Predator`？`。
  建议来源：Levenshtein 最近名（对注册表与枚举变体列表）、serde 错误文本解析（unknown/Unexpected variant、field、missing field、out of bounds）、范围错误的按字段默认提示。**语义错误只有 entry id + 字段路径，没有行号**（RON 0.8 的 serde 反序列化不暴露逐字段 Span；生产可换 `ron::Value`+spans 或自制解析器补全）。
- **索引**（`index.rs::Index::build`）：
  - `ev_index: HashMap<String, Vec<u32>>`，key 形如 `event:damaged` / `contact` / `death` / `enter:territory` / `state_enter:low_fly`；每个列表按 `(priority DESC, rule_id ASC)` 冻结；
  - `periodic: Vec<(every, Vec<u32>)>`，`Tick(every)` 规则不进 `ev_index`，按周期分桶，同样冻结排序；匹配时用 `hash_offset(subject.runtime_id) % every == tick % every` 哈希错峰；
  - `tag_index_subject` / `tag_index_target`：`tag_idx → Vec<rule_idx>`（规则在 `All` 顶层直接要求的 `Tag` / `TagOf(Other,…)` / `HasTag(Other,…)` 并入 `need_subject` / `need_target` 的 u128 位集，≤128 标签；本注册表 67 个标签）；
  - 匹配 `match_event`：取 `ev_index[key]` + 命中错峰的 `periodic` 列表 → `(tags & need) == need` 两次位与过滤 → `eval_cond` 短路求值 → 确定性权重掷骰 `roll_q12(rule_idx, subject_id, tick, salt) < weight` → 按 `(priority DESC, rule_id ASC)` 排序取 Top-K。`ctx.roll` 不参与（条件里的 `Chance(p)` 用 `ctx.roll`，规则 `weight` 用 `roll_q12`）。
- **匹配烟测**（`results/validate.txt`）：5 个场景（狼群感知野牛、火元素被水伤、丧尸被圣伤、染疫丧尸接触精灵、红龙吐息命中树精）分别命中 `r_fire_fear+r_pack_hunt_large+r_predation_pursue+tpl_predation`（4 条）、`r_fire_elemental_water`、`r_holy_vs_undead`、`tpl_contagion+r_zombie_grapple`、`r_dragon_breath_ignite`，排序与权重掷骰确定性可复现（单测覆盖）。

---

## 6. 基准结果摘要

> 硬件：i7-12700H（14C/20T，24 MiB L3）/ 15.8 GiB / Win11 / rustc 1.100.1；Windows 后台负载未隔离。每个规模 3 次完整运行（每次重读磁盘 + 100 查询），下表为 **3 次运行中位数的中位数**；原始逐次数据见 `results/run{1,2,3}.txt`。

### 6.1 加载/校验/索引管线

| 阶段 | 手写 data/（53 生物文件/6 规则文件，78.3 KiB，29 规则） | 500 生物 / 5,000 规则（500+26 文件，2.79 MiB） | 1,000 生物 / 20,000 规则（1000+101 文件，9.30 MiB） |
|---|---:|---:|---:|
| IO 读文件（含目录遍历） | 13.8 ms（冷启动 32 ms） | **109.3 ms** | **220.1 ms** |
| RON 解析（serde） | 1.21 ms | 27.0 ms | 94.2 ms |
| 合并 extends + patch + 变体展开 | 0.83 ms | 7.0 ms | 14.0 ms |
| 校验（Schema+引用+规则健康） | 0.34 ms | 9.5 ms | 36.2 ms |
| 索引构建（ev/tag/periodic/位集） | 0.02 ms | 1.07 ms | 5.02 ms |
| **管线合计（不含生成）** | 16.5 ms | **156.5 ms** | **372.6 ms** |
| 校验结果 | 0 error / 0 warning | 0 error / 0 warning | 0 error / 0 warning |
| 展开后 concrete 数 | 64（45 基础 + 19 变体） | 671（12 模板 + 488 具体 + 183 变体） | 1355（12 模板 + 988 具体 + 367 变体） |
| 规则分类（event / tick / other） | 13 / 8 / 8 | 1329 / 1048 / 2623 | 5229 / 4094 / 10677 |
| 索引规模：ev keys / ev postings / 单 key 最大 | 11 / — / — | 36 / 3952 / 676 | 36 / 15906 / 2645 |
| periodic 桶数 / postings / tag postings | 5 / — / 34 | 8 / 1048 / 2709 | 8 / 4094 / 10712 |
| 索引结构化估算（`40·R + 4·postings`） | — | 225 KiB | 901 KiB |
| 堆常驻（加载+校验+索引后） | — | **8.02 MiB** | **27.31 MiB** |
| 堆峰值（含读入文本/解析临时） | — | **10.62 MiB** | **33.24 MiB** |
| 释放后残留 | — | ~2.6 KiB/次 | ~2.6 KiB/次 |

- 读文件占 500/5000 总耗时的约 70%、1000/20000 的约 59%：**Windows 上“每个生物一个文件”（1000 个文件）的打开/读取成本远高于解析本身**（约 0.2 ms/文件；热缓存下 1000 文件 220 ms）。生产可考虑“每类/每组一个 .ron 文件 + 目录内多定义”或打包成单文件来摊薄 IO；解析本身（RON）为 20k 规则 94 ms ≈ **4.7 µs/规则**（rules 文件 9 MB 中规则占大头）。
- 解析/合并/校验/索引随规模近似线性：规则 ×4 时解析 3.5×、校验 3.8×、索引 4.7×、内存 3.4×；全部在“启动一次、可接受”的量级。
- 内存粗算（`[推断]`）：约 **1.4–1.6 KiB/规则**（含解析后的 RuleDef 字符串、索引 Vec、校验临时）；500 生物/5000 规则 8 MiB、1000/20000 27 MiB，远低于 0.5 MB 级“规则运行期附加内存”之外的蓝图预算关注点，真正要紧的是把字符串编译为 ID 后能进一步压到 ~1/3（未实测）。

### 6.2 规则匹配（100 次查询：10 热身 + 100 计时，top_k=5）

查询生成：随机取 12 类事件 key 之一、随机生物（含变体）作 subject/target（80% 有 target）、随机 hunger/energy/health/age/pack/effects/flags/biome/weather/season/time/dist/zone/damage_type，**随机查询并不偏向任何规则**，因此代表“无选择性偏置”的负载。

| 指标 | 500 / 5,000 | 1,000 / 20,000 |
|---|---:|---:|
| 单次查询中位数（100 次） | **7.30 µs**（三次 7.70/7.30/7.30） | **44.6 µs**（45.0/40.1/44.6） |
| 单次查询均值 | 10.9 µs | 64.0 µs |
| P95 / max | 30.4 µs / 44.9 µs | 195.7 µs / 247.9 µs |
| 每查询平均候选：ev_index / periodic 命中 | 183 / 173 | 733 / 666 |
| → 位集过滤后 | 209（滤掉 ~47%） | 824（滤掉 ~41%） |
| → `when` 求值后 | 26 | 108 |
| → 权重掷骰通过（=Top-K 前命中总数） | 14 | 59 |
| 100 次查询合计 | ~1.1 ms | ~6.4 ms |

**漏斗解读（关键发现）**：

1. **ev_index 本身不具选择性**：事件一共只有 ~36 个 key，20k 条规则平均每个 key 摊到 ~440–2600 条（`event:damaged` 等热事件更大）；单靠事件索引每次查询要看 ~733 条规则。
2. **位集预过滤效果有限（824/1399 候选通过，只滤掉 ~41%）**：生成器产生的规则只有约 1/3 在 `All` 顶层带 `Tag(...)`；`Any([Tag,Tag])`、`TagOf(Other,…)`（集合中只收集了 `TagOf(Other)`→target 掩码，未收集到 subject 掩码）与大量无标签原子（Hunger/HealthPct/Season/Weather…）让 `need_subject` 为空 → 位集短路为“全匹配”。**要把位集做成有效过滤器，规则必须规范化成 `All([Tag(...), ...])` 顶层正合取，且编译期把 `Any/Not/TagOf(Self)` 也降成位集约束，或者建 `(event × subject_tag)` 复合倒排**。
3. **周期规则（Tick(every:N)）是另一个大头**：4094 条 tick 规则分布在 8 个周期桶；按哈希错峰，单个实体每 tick 平均仍有 ~660 条周期候选进入求值（理论 ΣR_n/N 估算一致）。20k 规则下周期规则的候选量级需要按 `(event|period, subject_tag)` 再分桶，或把 ⇔ 标签对展开后的周期规则改写成事件驱动/状态进入触发。
4. **求值本身以字符串比较为主**：`eval_cond` 用 `&str` 比较 tag/status/trait（原型未做字符串→u16 编译），108 次 `when` 求值占 44.6 µs 中大部分；按蓝图的“编译为 ID/位集 + pair_cache（按 def_id × target_tag_bits 缓存候选列表）”后预期可降一个量级 `[推断，待验证]`。
5. **折算到 tick 预算**：`[推断]` 若每 tick 有 500 个事件、每次查询照此负载约 45–64 µs → 22–32 ms/tick，**远超研究文档 §7 的 0.5 ms 规则求值目标**（也超过 100 ms tick 的 20%）。这不是“20k 规则不可行”的结论，而是**“ev_index + 朴素位集 + 未编译字符串”这套最小实现不达标**：必须补 `(event × subject_tag)` 倒排 / SS14 式原型缓存、周期规则二次分桶、条件编译为整数 ID，并把生成器换成“规则模板 × 标签对”展开（候选规则与实体标签强相关）后再测。本原型的随机规则集是最坏情况，与研究文档 §7 估算（每事件 12 条候选）不可直接对比。
6. 索引构建非常便宜（20k 规则 5 ms、901 KiB 结构化估算），堆内存无泄漏（每轮残留 ~2.6 KiB 为进程级一次性分配，与规模无关，`leak_after_drop` 不随规模增长）。

### 6.3 生成器

| 规模 | 生成+写盘 | 磁盘 | 文件 | 校验 |
|---|---:|---:|---|---|
| 500 / 5,000 | 0.23–0.25 s | 2.79 MiB | 500 生物 + 26 规则 + registry | 0/0，concrete=671 |
| 1,000 / 20,000 | 0.53 s | 9.30 MiB | 1000 生物 + 101 规则 + registry | 0/0，concrete=1355 |

---

## 7. 结论

### 7.1 Schema / 格式 / 校验管线是否可行？

**可行，且成本很低。** 53 个手写生物 + 29 条规则的完整管线（含模板/多继承/补丁/变体/阶段/规则健康/引用完整性/索引）在 release 下 < 1 ms（不含 IO）；500 生物/5000 规则生成数据 156 ms 全管线、8 MiB 常驻，1000/20000 为 373 ms、27 MiB，0 错 0 警。`serde + RON + deny_unknown_fields + SpannedError` 足够支撑 L1/L2 门禁；`extends/patch/variants/tags` 合并语义可实现且无歧义；引用完整性检查（species/tag/biome/status/trait/item/event/…）覆盖全，并能给出最近合法值建议。**主要工程成本不在解析/校验，而在内容规范与索引设计**。

### 7.2 瓶颈在哪？

- **加载管线**：`IO（每生物一文件）≈ 59–70%` > `RON 解析 ≈ 18–25%` > 校验 ≈ 10% > 合并 ≈ 4% > 索引 ≈ 1.5%。若把生物合并为更少文件，解析会变成首项（4.7 µs/规则）。
- **匹配**：`ev_index` 命中量（平均 ~170/5000、~730/20000 规则/事件）+ 周期桶候选（~170/660）≈ 千级候选/查询；位集过滤基本无效（规则写法不规范 + 未编译 ID）；`when` 字符串比较是单次查询成本主体。索引构建本身不是瓶颈（5 ms/20k 规则）。
- **内存**：~1.4–1.6 KiB/规则（未编译字符串），均为启动期一次性开销，可接受。

### 7.3 对规则 DSL 必须修改之处（按优先级）

1. **比较运算符不是合法 RON**：草案 `Hunger(> 0.30)`、`Dist(Other, <= 9)`、`ResistOf(Other, "poison", >= 50)` 无法被 serde/RON 解析。必须改成闭合枚举，如 `Hunger(Gt(0.30))`、`Dist(Other, Le(9.0))`、`ResistOf(Other, Poison, Ge(0.5))`；或明确“草案语法是文档记法，落盘用 XML/自定义预处理转 RON”。（本项目采用 `Lt/Le/Eq/Ge/Gt(Q12)`。）
2. **未加引号的标识参数**：`Replace(palette, "white")`、`Damage("holy", 4)`、`TagOf`/`HasTag` 若写成 `Tag("x")` 是字符串没问题，但 `Replace(palette, ...)`/`Resist(dmgtype, cmp)`/`Source::Derived("tpl")` 中的标识不是 RON 字面量 → 统一为字符串或枚举变体；补丁建议直接定成 `ReplaceNum/ReplaceStr/Relative/Proportional/Append/Delete` 命名参数。
3. **量纲/类型不统一**：`Dist(Other, <= 9)`、`PackSize(>= 2)`、`Altitude(0, 20)`、`Depth(>= 8)` 与 Q12 小数混用；`PackSize(Ge(2))` 若走 Q12 会变 2.0 语义。建议 DSL 引入类型化字面量（`Ticks`/`Cells`/`Count`/`Percent`/`Q12`），或在语法层规定哪些比较是整数、哪些是 0..1 定点（本项目用 Q12，`PackSize` 阈值按 ÷4096 还原整数）。
4. **示例与语法自相矛盾**：
   - §3.2 写 `Exists(selector)`，但 R-01/R-05 写 `Exists(Nearest(Tag("prey"), 9), CanSense(Other))`、`Exists(Child, Wounded)` → 必须统一（本项目：`Exists(Selector)`、`First(Selector, Cond)`，`Nearest(tag_name, radius)`）。
   - §3.1 写 `source: Derived{from: RuleTemplateId}`，§3.4 写 `source: Derived("tpl_predation")` → 统一为命名参数 `Derived(from: "...")`。
   - R-12 `PickNeighbor(1, 4, ApplyEffect(...), require: ...)`、R-24 `GiveBelief(Other, Self, 300, confidence: 0.6)` 混用位置/命名参数 → 全部命名或全部位置。
   - R-12 `HasEffect("wet") == false` 不是 DSL 语法 → 用 `Not(HasEffect("wet"))`。
   - `If(cond, then, else)` 只有三参形式，而 R-13 等只有一个分支 → 需要 `NoOp` 或把 else 变为可选/列表。
   - `PushIntent("seek_shade", None, 30)` 的 `None` 需要明确是“无目标”角色变体（本项目 `Role::NoneRole` rename `None`）。
5. **事件名把参数编码进字符串**：`Event("killed_by_tag:undead")`、`Event("ability:fire_breath")`、`Event("witnessed:mythic")` 依赖字符串约定；建议 `Event { kind, arg: Option<String> }` 并把 kind 放进事件注册表（`killed_by_tag`、`ability`、`witnessed`），否则事件索引的 key 会碎片化且无法做参数级校验。
6. **标签/元素混用**：R-23 `HasTag(Other, "water")`、R-06 `Tag("fire_immune")` 把元素/免疫当作 tag；R-11 `HasTag(Other, "immune_plague")`、R-16 `SpawnCorpseVariant("zombie_of", Self)`（第一参是 tag 前缀而非物种）——需要明确 tag 命名空间与保留子（`immune_*`、`zombie_of` 等）或专用字段（免疫用 `Immune(...)`、尸体变体用 `CreatureId`）。
7. **`Option` 与 RON 写法**：草案 §2.4 的 `biome: Some("tundra")` 与省略 None 字段是显式 Some 风格，但其余示例大量省略 Option 字段（如所有模板继承字段）。RON 0.8 默认要求字段名后跟 `Some(...)`，否则报 `Expected option` → **必须约定启用 `implicit_some` 扩展**（`#![enable(implicit_some)]` 或反序列化 Options），并写进 20 章 RON 规范；否则所有可继承字段都要手写 `Some(...)`。
8. **枚举命名与保留字**：`abstract` 是 Rust 关键字（serde rename 解决）；`none`（`reproduce.mode: none`）与 `None` 冲突风险 → 统一小写字符串枚举或 `Sterile`；`Niche` 缺 `elemental/undead` 等类目、`GroupKind` 缺 `Tribe`（智慧种族）→ 本项目补了 `GroupKind::Tribe`、`Niche::FilterFeeder` 等，建议 schema 定稿时明确“类目只是默认档案，由 tags 与 lod_class 决定”并给全默认档案表。
9. **规则对“索引友好写法”的约束应进规范**：位集预过滤只对顶层 `All([Tag(...), ...])` 生效；`Any`、`Not`、`TagOf` 会造成 need 掩码为空。建议 DSL/编译器要求或自动改写：凡 subject/target 侧 tag 约束一律提升到 `All` 顶层正合取（`All([Tag("carnivore"), Any([...])])`），并在 `validate()` 里对“无 subject tag 约束的规则”给出 warning（本原型未做，是位集失效的直接原因）。
10. **规则 id / 本地化键**：`Log("rule", "creature.reason.hunt")` 需要规定首参作用域枚举（`rule|myth|event|disease`）与键必须含命名空间（本项目校验 `key.contains('.')`）；`rule.tags` 与生物 `tags` 是两套命名空间，需在 schema 中分开命名（如 `rule_tags`）避免校验器误杀。

### 7.4 与 `research-content-creature-rules.md` 的差异

- **字段子集**：只实现了 §2.2 的 12 组字段中可校验的核心子集。未建模：`recolor`（调色板槽/季节换色）、`butcher`、`signature_abilities`、`faction_goals`、`dominion/hated_by`、`skills`、`xp/level` 的成长逻辑、`loc` 默认派生、`content_hash/mod_id`、`prey_of` 对称推导、`relations`（`ReactionTable`）与 `Hunt ⇔ diet[A] 含 Prey(B)` 一致性、营养级无环检测、`StateTableDef` 文件、`SpreadDef`、`damage_types.ron`/`terrain_mods`/`weather_mods`。`Registry` 用一张扁平 `registry.ron` 代替分散的 `*.ron` 定义文件。
- **枚举**：`Niche` 用 `FilterFeeder` 替代 `producer-like`；`DmgType`/`Layer`/`Season`/`Source` 为枚举；`Weather`/`Zone`/`State` 以字符串+注册表校验（便于扩展）。`GroupKind` 补 `Tribe`，`Trait`/`StatusEffect` 等 ID 都是注册表字符串。
- **规则数量口径**：本项目手写 29 条（草案 24 条改写），没有实现“模板 × 标签对 → Derived 规则”的**编译期展开器**；生成器 `Derived` 规则是直接生成并指向 `tpl_gen_*` 模板，不实际读取模板做实例化。`pair_cache`（SS14 式按 `(def_id, target_tag_bits)` 懒缓存候选列表）、`spatial` 索引、冷却环、效果入队/提交、确定性 `stream(seed, SystemId::Rule, …)` 的完整推导都未实现（权重掷骰用 `roll_q12(rule_idx, subject_id, tick, salt)` 的 SplitMix 精简版）。
- **数值 lint**：只做了 hp 带宽、DPS、变体权重和、神话免疫数、阶段覆盖等一小部分；§6.5 的“击杀所需击数”“体速”“litter/gestation 增长率”未做。
- **错误定位**：serde/解析错误有 `file:line:col`；语义/引用错误只有 `file + entry id + 字段路径 + hint`（没有行号）。草案 §2.6 期望“错误带 file:line:col”，生产若要全量行号需改用带 span 的解析（`ron::spanned::Spanned` 或 `ron::Value`+位置映射，或为每种定义记录起始行）。

### 7.5 局限与未覆盖项

- **热重载**：未实现（管线是一次性冷加载；`Index` 无增量更新、无 `data_hash`/版本号；与草案一致建议“仅新世界生效”）。
- **代码生成**：未实现（无 Rust 枚举/常量生成；规则条件仍是运行时 `match` 解释）。
- **本地化**：未实现键表与 zh-CN/en 双语校验；只校验 `loc` 前缀为 `creature.` 与 `Log` 键含 `.`。
- **Mod 覆盖**：未实现后加载覆盖同 `id`、`migration.ron`、Mod 归属与加载顺序；重复 id 直接报错。
- **规则执行语义**：只做“候选筛选 + 条件求值 + 权重掷骰 + 排序取 Top-K”，不执行 `then`（无 EffectQueue、无冷却表、无 `Once`、无 `Chance` 的规则级确定性流；空间/选择器仅用上下文近似：`Nearest/AllIn/Allies` 以 target 存在+距离近似，`Parent/Child/Killer` 恒假）。
- **性能代表性**：匹配查询基于随机规则+随机实体，没有模拟“规则模板 × 标签对”展开后的强相关候选集；结果应按“最坏情况/未优化实现”解读。计时受 Windows 后台负载影响（同规模三次运行最大相对波动：解析 < 10%，查询中位数 7.7 vs 7.3 µs / 45 vs 40 µs；单次首轮冷 IO 可达热缓存 1.6–2×）。

### 7.6 [待验证]

- 规则按 `(event × subject_tag)` 复合倒排 + 条件编译为 u16 ID/位集后，20k 规则的每事件候选是否降到 ≤ 20 条、单次查询 ≤ 5 µs；对 500 事件/tick 能否进入 0.5 ms 预算。
- 周期规则 `(period, phase, subject_tag)` 二次分桶后的候选量与真实内容中 `Tick` 规则占比（模板展开后 `Tick` 类是否应限制在 ~10% 以内）。
- 将生物从“每定义一文件”改为“每类一文件/单文件多定义”后的 IO 成本；以及 `ron::Value`+span 或自制解析器提供全量语义行号的成本。
- “模板 × 标签对 → Derived” 编译期展开的真实规则体积/选择性与候选漏斗；`pair_cache` 命中率与内存。
- 同机空闲环境（按《13》§12）复测；以及 `cargo build` 冷构建时间（本机首次 ~36 s，lto=thin）。
