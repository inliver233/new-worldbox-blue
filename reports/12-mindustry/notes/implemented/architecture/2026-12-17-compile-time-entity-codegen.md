# Agent Note: 本项目最值得抄的架构决策：编译期组件拼装实体与版本化 IO

Status: implemented

## Problem

Mindustry 的实体种类多且组合高度重叠：约 50 种单位、子弹、建筑、特效、贴花、水洼、火焰、标记、玩家等，共享位置/队伍/生命/速度/物品/载荷/护盾等几十种能力。若每个实体手写类并手写序列化、网络同步、对象池、分组登记与字段迁移，会出现四类必然漂移：加了字段忘了同步/存档、改了字段忘了兼容旧档、新增实体忘了加入某个系统、每组重复写遍历与删除代码。更致命的是，多人模式与旧存档都依赖实体的二进制布局，手动维护几十份 `read/write` 与版本判断几乎无法长期保持一致。

## Decision

项目采用**编译期“组件拼装实体”+ 自动生成全部横切代码**，不在运行时维护 ECS 容器：

- 能力以 48 个 `@Component` 抽象类声明（`core/src/mindustry/entities/comp/`），字段即状态，方法体用 `self()` 指代宿主实体；`@Component(base = true)` 的组件（如 `UnitComp`、`BuildingComp`）生成基类，其余组件按机型/功能叠加（`core/src/mindustry/entities/comp/UnitComp.java:37`、`core/src/mindustry/entities/comp/BuildingComp.java:52-53`）。
- 实体类型用字段上的 `@EntityDef({Unitc.class, Mechc.class}) UnitType mace, ...` 声明（`core/src/mindustry/content/UnitTypes.java:34-93`），注解属性控制 `pooled / serialize / genio / isFinal / legacy / excludeGroups`（`annotations/src/main/java/mindustry/annotations/Annotations.java:96-114`）。
- `EntityProcess` 做三轮处理：第 1 轮为每个组件生成 `Xxxc` 接口并缓存 `methodBlocks`（`annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:65-229`）；第 2 轮把组件字段、方法合并成实体类，生成池化 `create()/reset()`、`remove()` 中的 `Groups.queueFree(this)`、组索引字段 `index__<group>`、`Groups` 静态类与 `EntityMapping` 映射（`EntityProcess.java:231-430, 590-826`）；第 3 轮输出 `mindustry.gen.*`（`827-...`）。`core/build.gradle:1` 把生成的源码目录并入 `core` 的 `srcDirs`，构建一次完成。
- 网络同步与存档由 `EntityIO` 生成：`@SyncField` 为 float 字段生成 `_TARGET_/_LAST_` 两份副本与 `interpolate()`（`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231`）；每个实体的历史字段布局保存在 `annotations/src/main/resources/revisions/<TypeName>/<n>.json`，字段集合变化时构建期自动追加新 revision 并告警（`EntityIO.java:47-80`），生成的 `read` 以 `short REV` 分支按旧字段表读取、缺失字段跳过、未知 revision 抛错（`EntityIO.java:98-123`）。
- 实体类名到网络 `classId` 的映射保存于 `annotations/src/main/resources/classids.properties`，只追加新 ID、不改旧 ID（`EntityProcess.java:748-767`）；`EntityMapping.register(name, constructor)` 供 Mod 分配新 ID（`EntityProcess.java:792-800`）。
- 全局分组由 `@GroupDef` 声明（`core/src/mindustry/entities/GroupDefs.java:7-16`），生成 `Groups.all/unit/build/bullet/sync/draw/...`，每组一个 `EntityGroup<T>`（连续数组 + 可选四叉树 + 可选 ID 映射，`core/src/mindustry/entities/EntityGroup.java:18-62`）。

## Alternatives considered

- **手写每个实体类与手写 `read/write/sync`** — 最强理由：无构建期魔法，IDE 跳转直观，新贡献者无需理解注解处理器，调试时堆栈全是“真实源码”。被否原因：实体字段与形态持续演进（仓内已有 43 个实体、205 个历史 revision 文件），手写意味着每个字段改动要同步改 4 处（字段、存档 IO、同步 IO、版本判断），项目明确用生成代码把“版本迁移”变成构建产物。
- **运行时 ECS（组件挂接在通用实体容器上）** — 最强理由：组合最灵活，可运行时增删组件，同类数据可 SoA 批处理，适合百万级实体模拟。被否原因：本项目模拟实体规模在数千到数万、且实体是“强类型、能力固定”的（单位不会中途变成建筑），运行时 ECS 的查询/调度与网络同步映射复杂度换不来相应收益；编译期生成保留普通 Java 类与虚方法调用，代码可读、性能可预测 `[归纳]`。
- **运行时反射做 JSON 序列化 + 版本号迁移** — 最强理由：零构建期代码，改动字段即生效。被否原因：网络逐帧同步要求紧凑二进制与确定字段顺序，反射开销与不可控的字段顺序不可接受；因此只在 `Rules`、`SectorInfo` 等非热路径使用 JSON（`core/src/mindustry/io/JsonIO.java`）。

## Consequences

- **收益**：新增实体类型只需一个 `@EntityDef` 声明与（可选）一个新组件，网络 ID、序列化、版本、池化、分组索引全部自动获得；字段冲突在编译期报错（`EntityProcess.java:346-348`）；旧存档/旧联机包由历史 revision JSON 保证可读（`EntityIO.java:83-124`）。这是本项目最值得自研项目照搬的工程投资（Rust 用宏/proc-macro，C# 用 Source Generator，TS 用代码生成脚本）。
- **代价与已知上限**：依赖 `javac` 内部 API 与 javapoet（`gradle.properties:1-12` 专门配置大量 `--add-opens=jdk.compiler/...`），升级 JDK 或换语言需重写处理器；静态组合不能运行时增删组件；`@SyncField` 只支持 float（`EntityProcess.java:386-389`）；组件方法冲突靠 `@Replace/@Final/@MethodPriority` 手工裁决（`Annotations.java:8-16, 71-76`）；revision JSON 只增不减、旧分支永久留在生成代码里。
- **重访信号**：若未来实体数量或单类字段数暴涨导致生成类膨胀/编译时间不可接受，或需要运行时可变能力（如吞并其他单位的载荷系统要求动态组件），应重新评估“编译期组合 + 少量运行时行为组件”的边界，而不是否定整个生成管线。
