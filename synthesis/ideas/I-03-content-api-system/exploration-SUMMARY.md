# I-03 探索摘要

2026-12-17｜正文 `exploration.md`（约 1.78 万汉字）｜快照 `web_refs/idea-03/`（36 条 W-xx）｜案例 14 个内容/Mod 体系 + 3 个工具链样本｜衔接 `research-content-creature-rules.md`、MM 研究 §3、C-04。

## 五大发现
1. 事实源都是“宿主代码类型 + 数据按它解析”（SS14 C# 原型类/YAML、Minecraft Codec、Bevy/Godot/Unity 资产类型）；外部 schema 优先（DF XML IDL、LDtk JSON Schema）须配生成器 + CI 守护。建议：Rust 类型即 schema，RON 为序列化形态，JSON Schema/文档/CSV/ID 常量由类型生成。
2. 继承/补丁语义须写死可追溯：SS14 多父 + partial（`!Clear`/`!CombineIndex`/`!PartialOnly`、组件字典）；CDDA `copy-from` + `deferred`/`finalize`；RimWorld `Name/ParentName/Abstract` + XPath PatchOperations；Factorio 三轮 `data/-updates/-final-fixes` + 改动历史。列表默认整体替换，追加须显式。
3. 版本化四条正交轴：内容 schema(u32)/Mod API(semver)/Mod 存档/游戏协议。Minecraft 数据包与资源包版本独立递增（1.14 的 4 → 26.4 的 129/104）；SS14 `migration.yml`（1,184 行）做 ID 映射；Factorio `migrations/` + `on_configuration_changed`。迁移在 AST 层做，禁止 `serde(default)` 静默兼容。
4. 热重载三档：`NewWorldOnly`（默认）→ `SafeFields`（`HotDiff` 仅 `#[hot]` 字段，`ArcSwap` + `DataRevision` 失效缓存）→ `RestartRequired`；回放固定 `data_hash`，联机握手一致，不得静默生效。
5. 沙箱最强形态是“数据无代码”；脚本按 C-04 归 I-01。校验 V0–V6、全量收集、`file:line:col` + `path` + `did_you_mean` + provenance；`source_hash`/`data_hash`/`presentation_hash`/`rule_hash` 分离；稳定 ID 排序→稠密索引→哈希跨平台确定。

## 推荐
- 方案 D：A（Rust 类型 SSOT + RON + 加载期校验 + 生成派生物）+ 三档热重载 + I-01 受控脚本（P3）。
- crate：`wb_content`（取代/升级 `wb_data`）+ `wb_content_gen` + `wb_mod`（MM-06）；`wb_sim` 只读 `ContentDb`，`wb_script` 只依赖 `wb_content::api`。
- 分层 `base→overrides→mods`（依赖深度+`mod_id` 自然序）`→interactions→user`；`mod.ron` 统一 content/patches/scripts；ID 命名空间 `base:`/`mod_id:`，发布后不可变。
- 格式：RON 主、JSON 导出、TOML/CSV 单向导入（生成 patch，禁双向）、Fluent 本地化、资源清单生成。
- 规模：600 物种 + ~1,000 手写规则→2–5 万编译规则；`KindTable`+`TagIndex` 位集+按 trigger 排序 `RuleTable`+`RefIndex`+`DataRevision` 键控 `pair_cache`；并行解析、串行校验、增量热重载。
- 工具：P0 CLI（validate/lint/fmt/schema/docs/ids/export/import/explain/conflicts/watch/coverage）+ JSON Schema；P1 CSV 导入/检查器/调试桥；P2 编辑器；LDtk/Tiled/Aseprite 管地图美术。

## 与 I-01 边界
I-03：schema/ID/哈希/补丁/清单/校验/工具；I-01：运行时/沙箱/预算/Intent；共享 `mod.ron`、`ContentApi`（只读）、`rule_hash`、`Fact`。

## 不做
外置 schema 当唯一事实源；YAML 主格式；生成全量 Rust 类型；热路径字符串查表；默认全量热重载；静默迁移；脚本进内容层；先编辑器后校验器。

## 待验证
正文 §8 共 15 项（RON 诊断、schemars、加载性能、HotDiff、跨平台哈希、provenance、冲突检测、Fluent、文件组织、规则展开、AST 迁移、CSV、ID 常量、lint 阈值、与 I-01 联调）。
