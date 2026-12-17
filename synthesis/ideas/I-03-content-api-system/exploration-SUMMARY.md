# I-03 探索摘要

2026-12-17｜正文 `exploration.md`（约 1.77 万汉字，7 万余字符）｜外部快照 `web_refs/idea-03/`（36 条 W-xx：SS14/Factorio/RimWorld/NeoForge/Minecraft mcmeta/Bevy/Godot/Unity/LDtk/Tiled/Aseprite/crates.io/RON/schemars）｜案例 14 个内容/Mod 体系 + 3 个工具链样本｜衔接 `research-content-creature-rules.md`（不重复字段表/规则 DSL/物种清单）与 MM 研究 §3、C-04。

## 五大发现
1. 成熟体系的事实源都是“宿主代码类型 + 数据按它解析”（SS14 C# 原型类/YAML、Minecraft Codec、Bevy/Godot/Unity 资产类型）；外部 schema 优先（DF XML IDL、LDtk JSON Schema）必须配生成器 + XSD/CI 守护。**建议：Rust 类型即 schema，RON 是序列化形态，JSON Schema/Markdown/CSV/ID 常量全部由类型生成。**
2. 继承/补丁是规模第一杠杆，语义必须写死并可追溯：SS14 多父 + partial（`!Clear/!CombineIndex/!PartialOnly`、组件字典）；CDDA `copy-from` + `deferred`/`finalize`；RimWorld `Name/ParentName/Abstract` + XPath PatchOperations；Factorio 三轮 `data/-updates/-final-fixes` + “记录哪个 Mod 改了哪个原型”。列表默认整体替换，追加须显式。
3. 版本化是四条正交轴：内容 schema（u32）/ Mod API（semver）/ Mod 存档 / 游戏与协议。Minecraft 的 `data_pack_version` 与 `resource_pack_version` 独立递增（1.14 的 4 → 26.4 的 129/104）；SS14 用 1,184 行 `migration.yml` 做 ID 映射；Factorio 用 `migrations/` + `on_configuration_changed`。迁移在 AST 层做、旧档金样测试，禁止 `serde(default)` 静默兼容。
4. 热重载分三档：`NewWorldOnly`（默认）→ `SafeFields`（`HotDiff` 仅允许 `#[hot]` 字段/展示资源，`ArcSwap<ContentDb>` + `DataRevision` 失效缓存）→ `RestartRequired`；回放固定 `data_hash`，联机必须握手一致，不得静默生效。
5. 沙箱最强形态是“数据无代码”；脚本按 C-04 走 I-01。校验 V0–V6 七级、全量收集、`file:line:col` + `path` + `did_you_mean` + provenance；`data_hash`（规范内容）与 `source_hash`/`presentation_hash`/`rule_hash` 分离；稳定 ID 排序 → 稠密索引 → 哈希跨平台确定。

## 推荐要点
- 方案 D：A（Rust 类型 SSOT + RON + 加载期校验 + 生成派生物）+ 三档热重载 + I-01 受控脚本钩子（P3）。
- crate：`wb_content`（schema/ids/parse/inherit/patch/expand/validate/index/hash/db/api，取代/升级 `wb_data`）+ `wb_content_gen`（ids/schema/docs/csv `--check`）+ `wb_mod`（清单/依赖/层叠加/热重载/诊断，MM-06 已有）；`wb_sim` 只读 `ContentDb`，`wb_script` 只依赖 `wb_content::api`。
- 分层：`base → overrides → mods（依赖深度 + mod_id 自然序）→ interactions → user`；`mod.ron` 统一承载 `content/patches/scripts`；ID 命名空间 `base:`/`mod_id:`，发布后不可变，改名/删除走 `migration.ron`。
- 格式：RON 主格式、JSON 导出（工具/LLM/图鉴）、TOML/CSV 单向导入（生成 patch，禁双向）、Fluent `.ftl` 本地化、资源清单生成。
- 规模：600 物种（一物种一文件）+ ~1,000 手写规则 → 2–5 万条编译规则；`KindTable` + `TagIndex` 位集 + 按 trigger 排序的 `RuleTable` + `RefIndex` + `DataRevision` 键控 `pair_cache`；并行解析、串行校验、增量热重载。
- 工具：P0 文本 + CLI（validate/lint/fmt/schema/docs/ids/export/import/explain/conflicts/watch/new/coverage）+ JSON Schema；P1 CSV 导入、游戏内检查器、调试桥；P2 可视化编辑器；LDtk/Tiled/Aseprite 管地图/美术导出。

## 与 I-01 边界
I-03：内容 schema/ID/哈希/补丁/清单/校验/工具/调试；I-01：脚本运行时/沙箱/预算/Intent；共享 `mod.ron`、`ContentApi`（只读）、`rule_hash`（含脚本哈希）、`Fact`。I-03 不实现 VM，I-01 不定义内容字段。

## 不做
外置 schema 当唯一事实源；YAML 主格式；生成全量 Rust 类型；运行时字符串查表进热路径；默认全量热重载；静默迁移/静默兼容；把脚本塞进内容层；先建可视化编辑器后建校验器。

## 待验证
正文 §8 共 15 项：RON 行列 + 多错误收集；schemars 对枚举/Q12 的表达；600 物种/3 万规则加载耗时内存；`HotDiff`/`ArcSwap` 成本；`data_hash` 跨平台；provenance 开销；50 Mod 冲突检测；Fluent 集成；600 文件 vs 分片；规则展开/位集；AST 迁移链；CSV 管线；官方 ID 常量；lint 阈值；与 I-01 清单/哈希联调。
