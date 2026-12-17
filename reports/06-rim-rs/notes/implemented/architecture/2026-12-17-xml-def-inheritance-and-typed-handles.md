# Agent Note: XML Def 继承在前、类型化视图在后，并用 DefId 索引句柄连接模拟

Status: implemented

## Problem

RimWorld 的 Def（ThingDef、TerrainDef、PawnKindDef、ThinkTreeDef、WorkGiverDef 等）以 XML 描述，字段成百上千，版本间增删频繁，且依赖 `Name`/`ParentName`/`Abstract`/`Inherit` 的继承与节点合并；DLC/Mod 还通过 `MayRequire` 条件挂接。若为每个 Def 写一个固定 struct 再用反序列化库加载，继承语义、缺失字段与未知字段都会使加载器随数据版本频繁改动；若模拟层到处存 `defName` 字符串，又会有性能与拼写错误风险。

## Decision

加载管线固定为四层（`crates/rimworld_defs/src/lib.rs:1-35`）：

1. `loader.rs:45-80` 对每个 `PackSource` 递归收集 `*.xml` 并 `files.sort()`，保持确定性加载顺序；`xml.rs:100-171` 用 roxmltree 转为自有 `XmlNode` 树，同时根据 `MayRequire`/`MayRequireAnyOf` 丢弃不满足的节点（`xml.rs:122-139`）。
2. `inherit.rs:39-131` 在 XML 树层面解析继承：子代从父的完全解析树开始；`Name/ParentName/Abstract` 不继承；`Inherit="False"` 替换同名子元素；`<li>` 列表追加；纯文本替换；含子元素的同名节点递归合并；父按 `Name` 查找并优先同 `package_id`；带环检测与警告。
3. `database.rs:19-77` 建通用 `DefDatabase { tables: BTreeMap<String, DefTable> }`，`DefTable` 是保序 `Vec<Def>` + `HashMap<defName, usize>`；后加载的同名 Def 覆盖前者。
4. `typed.rs:3362-3396` 的 `GameDefs::from_database` 构建 27 张类型化表（terrain/things/pawn_kinds/jobs/think_trees/work_types/work_givers/stats/bodies/hediffs/damages/capacities/biomes/recipes/thoughts…）并校验引用，缺失/坏字段进入 warnings 而非 panic。模拟层统一用 `DefId<T> { index: u32, PhantomData }`（`typed.rs:18-60`）作为句柄；`DefId` 的 serde 直接序列化为表下标（`typed.rs:41-47`）。

模拟对 Def 只做“按需读取”：例如 `Map::build_path_grid` 从 `terrain.passability/path_cost` 与 `things[b].passability/path_cost/fill_percent` 生成寻路代价（`crates/rimworld_sim/src/map.rs:1278-1341`）；`Sim::spawn_pawn` 从 `PawnKindDef` 与 `ThingDef.race` 取 `MoveSpeed`、`thinkTreeMain`、`body` 等（`sim.rs:487-598`）；思考树读取 `ThinkTreeDef` 的通用节点（`crates/rimworld_defs/src/think.rs:15-134`）；工作类型与 giver 顺序直接来自 Def（`work.rs:129-173`）。`Sim::load` 用 `defs_fingerprint`（16 张表 defName 的 FNV-1a，`sim/save.rs:92-124`）拒绝与存档不匹配的 Def 数据（`save.rs:199-206`）。

## Alternatives considered

- **为每类 Def 定义固定 struct 并交给 serde/反序列化库直接加载** — 最强论据：编译期字段检查、代码即文档、无需手写读取函数，IDE 可跳转。否掉的原因：RimWorld 的继承发生在 XML 树层面（列表追加/同名元素递归合并/`Inherit="False"`），不是对象字段级；Def 字段数量巨大且版本间变化，任何“结构体必须匹配 XML”的方案都会让加载失败或频繁改 loader；保留通用 `XmlNode` 树后，加载器与继承逻辑对字段变化免疫，类型化结构只读模拟真正用到的字段并容忍缺失。
- **模拟层直接保存 `defName: String` 并用 `HashMap<String, Def>` 查找** — 最强论据：存档不依赖表下标，换 Def 数据/版本更自然，调试输出也可读。否掉的原因：热路径（每格地形、每物品、每次工作过滤）做字符串哈希与分配代价高、内存占用大；`DefId` 是紧凑 `u32` 下标且可 Copy。代价是存档与加载顺序绑定，这一点在 `sim/save.rs:8-10` 被明确记录为限制。
- **在加载阶段对所有 Def 建立严格 schema 并在任何未知/缺失字段时报错** — 最强论据：尽早暴露数据问题。否掉的原因：项目要读取真实安装的基础游戏 Def（数量巨大）并容忍未支持的 DLC/Mod 字段；因此 `from_database` 采用“warnings 收集”模式（`typed.rs:3394-3396`），未支持的字段被忽略。

## Consequences

- **收益**：新增 Def 字段通常只需在 `typed.rs` 对应视图加一行读取，或完全不动加载器；继承语义由 `inherit.rs` 一处实现，`GameDefs` 保序使“遍历顺序影响抽签/排序”的行为可与原游戏对齐；`DefId` 让模拟中的引用紧凑、无字符串分配。
- **代价与已知上限**：`typed.rs` 达 4,141 行且与 XML 字段名靠约定同步；`DefTable` 下标是隐式契约，存档不能跨 Def 数据迁移（`save.rs:8-10`），`defs_fingerprint` 只覆盖 defName 序列、不含字段值；`MayRequire` 只按包 id 过滤，不建模真正的 Mod 加载顺序/补丁（`docs/compatibility.md:9-13`）。重访信号：需要支持 Mod 或跨版本存档时，把 `DefId` 持久化改为稳定内容 ID（命名空间 + defName），并增加 Def 字段级内容哈希与迁移表。

## Verification

`crates/rimworld_sim/tests/differential_mapgen.rs` 与 `real_*` 集成测试依赖真实安装的 Defs（未配置安装时跳过，`README.md:202-211`）；`crates/rimworld_defs/src/inherit.rs`、`loader.rs`、`database.rs`、`think.rs` 含合成 XML 单元测试（如 `think.rs:150-204`）；行号与符号可对照 `crates/rimworld_defs/src/loader.rs:45-115`、`inherit.rs:39-131`、`database.rs:19-77`、`typed.rs:3362-3396`。
