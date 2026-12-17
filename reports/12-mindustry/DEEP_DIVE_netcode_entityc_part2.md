# 12-mindustry 深挖专项（下篇）：编译期 Entityc 元数据、实体/组/索引/调度、渲染缓存、迁移模式与避坑清单

> 接 `DEEP_DIVE_netcode_entityc.md`（上篇 §0–§4）。本文件路径同样相对 `repos/12-mindustry/`；所有 `文件:行号` 为 1-based。只读分析，未编译/未运行；推断均标 `[推断]` 或“待核验”。

---

## 5. 编译期元数据：`@Component/@EntityDef` 处理器与 `mindustry.gen.*`

### 5.1 处理器清单与构建接线

`annotations/` 模块是一个**纯 javac 注解处理器工程**（18 个 Java 文件 3,721 行，`annotations/src/main/java/mindustry/annotations/`），不参与游戏运行期。`BaseProcessor`（`annotations/src/main/java/mindustry/annotations/BaseProcessor.java:23-238`）是所有处理器的基类：

- `packageName = "mindustry.gen"`（`BaseProcessor.java:25`）——所有生成类都在该包。
- `rounds = 1` 默认，子类可覆盖（`BaseProcessor.java:33-34`）；`process(...)` 在 `round++ >= rounds` 时直接返回（`:210-212`）。`EntityProcess` 设 `rounds = 3`（`EntityProcess.java:56`），因此会依次经历 javac 的 3 个注解处理轮次。
- `rootDirectory` 通过 `filer.getResource(StandardLocation.CLASS_OUTPUT, "no", "no")` 向上追溯 8 级父目录得到（`BaseProcessor.java:212-215`），用于写回**源码树中的资源**（`annotations/src/main/resources/revisions/*.json`、`classids.properties`）——即构建会修改工作区文件（生成新 revision 时）。
- `write(TypeSpec.Builder)` 用 JavaPoet 生成 `mindustry.gen.<Name>`（`BaseProcessor.java:121-155`），生成文件进 `$buildDir/generated/sources/annotationProcessor/java/main/`；`core/build.gradle:1-3` 把该目录加入 `sourceSets.main.java.srcDirs` 与 `kotlin.srcDirs`。
- 处理器实现类经 `build.gradle:152-164` 的 `writeProcessors` 任务自动扫描 `extends BaseProcessor` 或非抽象 `extends AbstractProcessor`，生成 `annotations/src/main/resources/META-INF/services/javax.annotation.processing.Processor`；`writePlugins` 生成 `com.sun.source.util.Plugin` 服务（`:166-175`）。构建时 `if(!project.hasProperty("noKapt")) kapt project(":annotations")`（`build.gradle:389`），`writeProcessors()`/`writePlugins()` 在配置期执行（`:295-296`）。
- 关键“黑魔法”：`Selement.annotation()` 通过反射调用 javac 内部 `AnnoConstruct.getAttribute(Class)` 读取注解实例，再交给 `AnnotationProxyMaker.generateAnnotation` 生成代理（`annotations/src/main/java/mindustry/annotations/util/Selement.java:55-67`）。这依赖 `gradle.properties:2-13` 中 12 条 `--add-opens=jdk.compiler/...`；换 JDK 版本/模块封装更严时会直接 `InaccessibleObjectException`（`[推断]` 升级 JDK 的主要迁移成本）。

6 个具体处理器（`git grep "extends BaseProcessor"`）：

| 处理器 | 文件 | 触发注解 | 产物 | 行数 |
|---|---|---|---|---|
| `EntityProcess` | `entity/EntityProcess.java` | `@Component`、`@EntityDef`、`@GroupDef`、`@EntityInterface`、`@BaseComponent` | `*c` 接口、基类、实体类、`Groups`、`EntityMapping`、`IndexableEntity__*`、`revisions/*.json`、`classids.properties` | 1070 |
| `RemoteProcess` | `remote/RemoteProcess.java` | `@Remote`、`@TypeIOHandler` | `Call`、每个 `@Remote` 一个 `XxxCallPacket` | 74 |
| `StructProcess` | `impl/StructProcess.java` | `@Struct`（类名须 `*Struct`） | 位打包值类的静态读写方法（如 `PackedTileData`） | 207 |
| `LoadRegionProcessor` | `misc/LoadRegionProcessor.java` | `@Load` | `ContentRegions.loadRegions(MappableContent)` | 119 |
| `LogicStatementProcessor` | `misc/LogicStatementProcessor.java` | `@RegisterStatement` | `LogicIO`（54 条语句的文本⇄对象互转） | 106 |
| `AssetsProcess` | `impl/AssetsProcess.java` | 扫描 sounds/music 与 icons.properties、fontgen | `Sounds`/`Musics`/`Tex`/`Icon`/`Iconc` 常量表 | 60+ |

### 5.2 注解全表（`annotations/src/main/java/mindustry/annotations/Annotations.java`）

全部为 `RetentionPolicy.SOURCE`（编译期剥离，不进字节码），`Annotations.java:1-260`：

| 注解 | 目标 | 属性/默认值 | 语义（源码注释+处理器行为） | 锚点 |
|---|---|---|---|---|
| `@Replace` | 方法 | — | “覆盖其他同名方法”；方法合并时 `Replace` 者优先于普通实现（见 5.3） | `:7-11` |
| `@Final` | 方法 | — | 在实现类中生成 `final` | `:13-16` |
| `@SyncField` | 字段 | `boolean value()`；`clamped()` 默认 false | 参与网络渐进插值的 float 字段，生成 `_TARGET_`/`_LAST_` 与 `interpolate()`；`value=true` 线性 `lerp`，false 角度 `slerp`；`clamped` 夹 0..1；**非 float 编译期报错** | `:18-29`；`EntityProcess.java:386-388` |
| `@SyncLocal` | 字段 | — | 该字段由本地模拟权威；读服务器快照时 `if(!islocal)` 才赋值（但仍消费字节） | `:31-34` |
| `@NoSync` | 字段 | — | 不参与 `writeSync/readSync` | `:36-39` |
| `@NoSerialize` | 字段 | — | 不参与存档 `write/read`（但保留在 revision 字段表？——`EntityIO.write/read` 跳过；字段仍在 revision 列表中？实际 revision 生成时未过滤 `@NoSerialize`，读时跳过该字段的 `io`，两边对称） | `:41-44` |
| `@Import` | 字段 | — | 组件“借用”其他组件已声明的字段，不生成新字段 | `:46-49` |
| `@ReadOnly` | 字段/方法 | — | 生成 `protected` 字段 + 不生成 setter（接口中） | `:51-55` |
| `@Component` | 类型 | `base()` 默认 false；`genInterface()` 默认 true | 声明一个组件抽象类；`base=true` 生成基类（一个实体至多两个基类，见 `EntityProcess.java:283-285`）；`genInterface` 控制是否生成 `*c` 接口 | `:57-65` |
| `@InternalImpl` | 方法 | — | 声明“由处理器实现”的抽象方法（如 `classId()`、`serialize()`），不要求组件实现 | `:68-72` |
| `@MethodPriority` | 方法 | `float value()` | 合并规则优先级：数值越大越后执行/越优先（排序比较器见 `EntityProcess.java:446-470`） | `:74-78` |
| `@BaseComponent` | 类型 | — | 每个实体都隐式包含的组件（`EntityComp`、`SyncComp` 等）；依赖闭包自动注入 | `:81-84` |
| `@GroupDef` | 字段 | `Class[] value()`、`exclude()`、`collide()`、`spatial()`、`mapping()`、`update()` | 生成 `Groups.<name>` 分组 | `:86-93` |
| `@EntityDef` | 类型/字段 | `Class[] value()`、`isFinal=true`、`pooled=false`、`serialize=true`、`genio=true`、`legacy=false`、`excludeGroups={}` | 声明一个实体类（类名通常以 `Def`/`Comp` 结尾，去掉后缀作生成类名） | `:97-117` |
| `@EntityInterface` | 类型 | — | 标记生成的组件接口 | `:119-122` |
| `@Load` | 字段 | `String value()`、`length()`、`lengths()`、`fallback()` | 生成 `ContentRegions.loadRegions` 里的 `Core.atlas.find(...)` 赋值；`@`=内容名、`@size`=方块尺寸、`#`/`#1`/`#2`=数组下标 | `:127-141` |
| `@RegisterStatement` | 类型 | `String value()` | 逻辑语句注册名；生成 `LogicIO` 的读写分支 | `:146-149` |
| `@StyleDefaults` | 类型 | — | （Assets 处理器的扫描入口之一） | `:152-155` |
| `@CallSuper` / `@OverrideCallSuper` | 方法 | — | 生成代码在子类覆写时强制调用/允许跳过 `super` 同名方法 | `:158-166` |
| `@Struct` / `@StructField` | 类型/字段 | `@StructField(int value())` | 位打包结构体；默认字段按类型占位（boolean=1bit、byte=8、short/char=16、int=32、long=64、float=32 且不可改），总宽 >64 报错 | `:171-180`；`StructProcess.java:160-187` |
| `@Remote` | 方法 | `targets=Loc.server`、`variants=Variant.all`、`called=Loc.none`、`forward=false`、`unreliable=false`、`priority=PacketPriority.normal` | 生成 `Call.xxx` 与 `XxxCallPacket`，详见上篇 §1.2 与本节 5.5 | `:232-253` |
| `@TypeIOHandler` | 类型 | — | 标记含 static 序列化方法（参数签名约定）的类，供 `TypeIOResolver` 扫描 | `:257-258` |

相关枚举：`PacketPriority{low, normal, high}`（`:189-196`）、`Loc{server, client, both, none}`（`:199-213`）、`Variant{one, all, both}`（`:215-229`）。

### 5.3 `EntityProcess` 三轮执行（精确规则）

`EntityProcess.process`（`EntityProcess.java:60-860`）。**Round 1**（`:64-92`）：
- 收集所有 `@Component` 类，保存字段初始值文本 `varInitializers`（按 `f.descString()` 键）与方法体文本 `methodBlocks`（按方法 `descString()` 键）。
- 方法体做 4 个正则改写（`EntityProcess.java:33-36, 87-90`）：`this.<T>self()`→`this`；`self()`→`this`；`" yield "`→`""`（去掉 enhanced switch 的 `yield` 关键字，因为 javac 源码文本里 `yield` 不能在非 switch 表达式中出现）；`/*missing*/`→`var`（`var` 在源码树打印时会丢，用注释占位）。
- 为每个组件生成 `*c` 接口：名字规则 `BlockComp`→`Blockc`（`interfaceName`，`:915-921`；源码注释“example: BlockComp -> IBlock”已过时）；接口继承其依赖组件的接口（`getDependencies`，`:965-985`），并加字段 getter/setter 抽象方法（`ReadOnly` 无 setter，`final` 字段无 setter，`:135-158`）。
- 若组件 `@Component(base=true)`，生成抽象基类 `<baseName>`（如 `EntityComp`→`Entity`？——实际基类名 `baseName()` 去 `Comp` 后缀；`EntityProcess.java:181-208`；`@EntityDef` 自身也标 `base=true` 时“生成的实体类就是基类”，`:179-180`）。

**Round 2**（`:232-430`）：
- 先解析 `@GroupDef`（10 个，`GroupDefs.java:7-16`）：`value`/`exclude` 接口经 `interfaceToComp` 映射到组件；代表组件 `repr = types.first()`；若 repr 是 `base=true` 组件则组类型用基类名（`baseName`），否则用接口名（`interfaceName`），见 `EntityProcess.java:245-256`。生成 `IndexableEntity__<group>` 接口（仅一个 `setIndex__<group>(int)`，`:258-261`），供 `EntityGroup` 的 `EntityIndexer` 回调设置索引。
- 对每个 `@EntityDef`：
  1. `components = allComponents(type)`：`@EntityDef.value()` 中接口映射为组件，再用 `ObjectSet` 去重展开 `getDependencies`（`:935-963`）。**注意**：返回 `out.toSeq()`，顺序是 `ObjectSet` 的哈希迭代序而非声明序（下文 §5.7 的脆弱点）。
  2. `groups`：`groupDefs` 中组件包含、未排除（`excludeGroups` 与 `@GroupDef.exclude`）的组（`:273-275`）。
  3. 命名：若注解在 `UnitType` 这类字段（`type.isType()` 为 false），`createName` 把 `@EntityDef.value()` 的组件名去掉 `Comp` 后**按名字排序**拼接（`Mechc`+`Unitc`→`MechUnit`，`EntityProcess.java:996-1001, 296-298`）；因此同组件集的字段共享一个生成类（如 `mace,dagger,crawler...` 都映射到 `MechUnit`）。若 `@EntityDef` 标在类上（`type.isType()`），取类名去 `Def`/`Comp` 后缀，且要求原名以 `Def`/`Comp` 结尾（`:294-297`）。
  4. `legacy=true`：`baseClass` 指向同名类，新类名追加 `Legacy<Component>`（`:307-311`），并跳过字段/接口生成（`legacy` 类只做 IO 与转发，`:374-377, 604-612`）。
  5. 字段合并：遍历每个组件的字段，跳过 `@Import`；`usedFields` 冲突报错 `Field 'x' of component 'y' redefines a field in entity ...`；`STATIC`/`FINAL` 保留修饰符；`TRANSIENT` 保留；字段初值来自 round1 的 `varInitializers`；`private`/`@ReadOnly` 改 `protected`；父类已含同名字段（`isShadowed && isVisible`）时不重复加（`:338-378`）。
  6. `@SyncField`：要求 float（`:386-388`），加入 `syncedFields`，并在本类添加 `x_TARGET_`、`x_LAST_` 两个 `private transient float`（`:390-412` 附近）。`isSync = components.contains(s -> s.name().contains("Sync"))`（`:333`）——只有含 SyncComp 的实体（`Syncc`）才收集同步字段。
  7. 方法合并与裁决（`:440-475`）：
     - 同名同签名的方法聚合为 `entry.value`（`Seq<Smethod>`）。
     - 排序：`@MethodPriority.value` 降序（大者优先），再按依赖数、最后按所属组件名（`Structs.comparingFloat(MethodPriority)...`、`getDependencies(m.type()).size`、`Structs.comparing(up().getSimpleName())`，`:446-454, 468`）。
     - 若存在多个实现且最高优先级并列 → `err("... multiple components implementing method ... in an ambiguous way. Use MethodPriority ...")`（`:460`）。
     - 若唯一方法为 `abstract`/`native` 且非 `@InternalImpl` → 报错“must be implemented in some component”（`:495-497`）。
     - 合并多个非空实现时：每个实现包裹成 `label: { ... }` 块，`void` 方法里的 `return;` 改写成 `break label;`（`writeBlock`，`:580-599`）——由此实现“多组件 `void` 方法按优先级顺序依次执行，且各自可提前 return”的 AOP 式合成。
  8. 特殊注入（`:500-578`）：
     - `add`/`remove`：方法开头注入 `if(added == true) return`（add）或 `if(added == false) return`（remove）；然后对 `groups` 每个组：add → `index__<g> = Groups.<g>.addIndex(this)`；remove → `Groups.<g>.removeIndex(this, index__<g>); index__<g> = -1`。
     - `read`/`write`：调用 `EntityIO.write(mbuilder, ...)`（存档 IO）。
     - `readSync`/`writeSync`：调用 `EntityIO.writeSync(...)`。
     - `readSyncManual`/`writeSyncManual`：调用 `EntityIO.writeSyncManual(..., syncedFields)`。
     - `interpolate()`：调用 `EntityIO.writeInterpolate(..., syncedFields)`。
     - `snapSync()`：`updateSpacing = 16; lastUpdated = Time.millis();` 并对每个同步字段 `x_LAST_ = x_TARGET_; x = x_TARGET_;`（把插值状态拍平到目标值）。
     - `snapInterpolation()`：`updateSpacing = 16; lastUpdated = Time.millis(); x_LAST_ = x; x_TARGET_ = x;`（把目标拍平到当前值）。
  9. `remove` + `@EntityDef(pooled=true)`：在 remove 方法末尾追加 `Groups.queueFree((Poolable)this)`（`:605-608`）。
  10. `pooled=true`：实现 `Poolable`，生成 `reset()`（primitive 字段→初值或 0；对象→null，除非有初始值则保留——源码 TODO“reset if poolable”，`:613-644`），构造器 `protected`（`:647-648`），静态 `create()` 返回 `Pools.obtain(X.class, X::new)` 或 `new X()`（`:650-654`）。
  11. 非 legacy 实体在 `baseClassBuilder`（有基类）或本类添加每个组的 `protected transient int index__<g> = -1`（注意若已有基类且首次添加索引字段到基类，则所有派生类共享，`:656-661`）。
  12. `serialize()` 方法直接返回 `@EntityDef.serialize`（`:326-327`）；主类 `classId()` 在后续统一生成（见 13）。

**生成 `Groups`**（`:662-746`）：
- 静态字段 `public static EntityGroup<GroupType> <name>`（每个 `@GroupDef`）；`init()` 里 `new EntityGroup<>(GroupType.class, spatial, mapping, (e, pos) -> { if(e instanceof IndexableEntity__<name> ix) ix.setIndex__<name>(pos); })`（`:665-681`）。
- `public static boolean isClearing`；`clear()` 置 true → 每个组 `clear()` → 置 false（`:685-694`）。
- `private static Seq<Poolable> freeQueue`；`queueFree(Poolable)` 追加；`updatePooling()` 对 `freeQueue` 逐个 `Pools.free(p)` 后清空（`:696-720`）。
- `resize(x,y,w,h)` 对 `spatial=true` 的组调 `resize`；`update()` 依次：`updatePooling()` → 对 `spatial` 组 `updatePhysics()` → 对 `update=true` 组 `update()` → 对 `collide=true` 组 `collide()`（`:722-745`）。
- 再次强调：**生成的 `Groups.update()`/`resize()` 调用点在仓库源码中未出现**（grep 无调用者；`Logic.updateEntities` 是直接 `Groups.unit.update()` 等）；`resize` 只由 `World.beginMapLoad` 直接调用？——`World.java` 调 `Groups.resize(...)`（主报告已提）；`Groups.update()` 当前是死代码（`[推断]`：曾用于统一更新，现在更新顺序已内联到 `Logic`）。

**classId 分配与 `EntityMapping`**（`:748-826`）：
- 读取 `annotations/src/main/resources/classids.properties`（现有 50 条，文件 51 行含注释；键有两种：实体生成类名如 `mindustry.entities.comp.PlayerComp=12`/`mindustry.type.Weather.WeatherStateComp=14`，以及“额外名”如 `alpha=0`、`mace=4`、`nova=17`、`unit` 等——`extraNames` 来自多个 `@EntityDef` 字段共享同一生成类时，除首个外的字段名：`extraNames.get(def.naming).each(extra -> ...)`，`:808-813`）；新实体取 `maxID++` 并写回排序后的 properties（`:749-776`）。
- 生成 `EntityMapping`：`public static Prov[] idMap = new Prov[256]`；`ObjectMap<String, Prov> nameMap`；`IntMap<String> customIdMap`；`register(String name, Prov cons)` 找 `idMap` 第一个 null 槽并登记（供 Mod 动态注册，注释说只调一次）；`map(int id)`、`map(String name)`；静态块按 id 赋值 `idMap[id] = X::new`，把每个 extraName（以及其 camelToKebab 别名）写进 `nameMap`（`:777-824`）。每个实体类生成 `public int classId(){ return <id>; }`（`:817-820`）。
- 读世界/快照时用 `EntityMapping.map(typeID & 0xFF).get()` 按 `classId` 创建实例（`NetClient.java:537`、`TypeIO.java:475`）；存档的 `writeEntityMapping` 另存自定义映射（`SaveVersion.java:449-458, 533-550`），用于 Mod/未来 id 变化的重映射。

**Round 3**（`:828-910`）：把接口加到实现类上，为接口字段 getter/setter 中缺失的补默认实现（`return x;` / `x = v;`）（`:850-905`），设置继承的基类，最终用 `BaseProcessor.write` 输出。

### 5.4 `EntityIO`：字段级存档与网络同步代码生成

`EntityIO` 构造（`EntityIO.java:33-82`）：类型名、`ClassSerializer`、`typeFields`（组件字段中非 `transient/static/final` 的 FieldSpec）、`builder`、`revisionsDir = rootDirectory.child("annotations/src/main/resources/revisions").child(type.name())`。读入历史 `revisions/*.json` 按 `version` 排序（`:47-52`）；`nextRevision = max version + 1`（`:54-55`）；字段按名字排序（`:66`）；若 `revisions.isEmpty() || !revisions.peek().equal(fields)` → 新增 revision JSON 并 `Log.warn("Adding new revision @ for @...")`（`:74-80`）。`Revision.equal`（`:338-351`）只比较**字段个数与按序类型**（忽略名字与修饰符）——因此“把 `float x` 改名成 `float posX`”不会新增 revision，旧档会按顺序读入新字段（行为等价但语义易变）；“字段换名且换类型”才会新增。这是为减少 revision 噪音的有意取舍，也是迁移时的陷阱（§9.3）。

- `write(method, write, allFields)`（`:84-124`）：写时 `write.s(latest.version)`（short 版本号）+ 按最新 revision 字段顺序逐个 `io(type, "this."+name, false)`，跳过 `@NoSerialize`。读时 `short REV = read.s()`，生成 `if(REV == 0) ... else if(REV == 1) ... else throw new IllegalArgumentException("Unknown revision '" + REV + "' for entity type '" + name + "'")`；每个 revision 分支里只对“当前仍存在的字段”赋值（`presentFields.contains(name) ? "this.x = " : ""`），旧字段只读不存 → **向前兼容的字段级迁移**。
- `writeSync(method, write, allFields)`（`:131-179`）：**不写 revision**；写时按最新字段顺序跳过 `@NoSync`；读时（`!write`）生成：
  ```java
  if(lastUpdated != 0) updateSpacing = Time.timeSinceMillis(lastUpdated);
  lastUpdated = Time.millis();
  boolean islocal = isLocal();
  // 每个字段：
  if(!islocal){ x_LAST_ = this.x; this.x_TARGET_ = read.f(); } else { read.f(); x_LAST_ = this.x; x_TARGET_ = this.x; }   // @SyncLocal + @SyncField
  // 无 SyncLocal：普通读取；SyncField：LAST=cur，TARGET=读
  afterSync();
  ```
  源码注释指出一个未解问题：`//TODO adding + targetSuf to the assignment fixes units being interpolated incorrectly during physics, but makes interpolation snap instead.`（`:160`）——同步时保留“当前值”的取舍与物理外推相互影响。
- `writeSyncManual`（`:184-213`）：写：对每个 `@SyncField` 写 `buffer.put(this.x)`；读：`updateSpacing/lastUpdated` 更新后对每个同步字段 `x_LAST_ = x; x_TARGET_ = buffer.get();`。
- `writeInterpolate`（`:215-248`）：`if(lastUpdated != 0 && updateSpacing != 0){ float timeSinceUpdate = Time.timeSinceMillis(lastUpdated); float alpha = Math.min(timeSinceUpdate / updateSpacing, 2f); x = [clamp](Mathf.lerp/slerp(x_LAST_, x_TARGET_, alpha)); ... } else if(lastUpdated != 0){ x = x_TARGET_; }`。
- `io(type, field, network)`（`:250-325`）的类型分派（编译期字符串生成，生成失败常表现为 `Log.warn("Missing serialization code...")` 而不是编译错误）：
  1. 基础类型（含 `boolean`）→ `Writes/Reads` 的 `b/s/i/l/f/d/bool`（布尔用 `bool`）。
  2. `mindustry.ctype.Content` 子类（排除 `UnitStance`/`UnitCommand`）→ 写 `s` 短 id（null 为 -1），读 `Vars.content.getByID(ContentType.<type>, read.s())`。
  3. 注册于 `ClassSerializer` 的类型（`TypeIOResolver` 扫描 `@TypeIOHandler` 类的 public static 方法）：2 参 (`Writes, T`) 为 writer；1 参 (`Reads`) 返回 T 为 reader；2 参 (`Reads, T`) 返回 T 为 `mutatorReaders`（复用对象减少 GC）；**方法名以 `Net` 结尾的只进 `netWriters/netReaders`**（仅网络同步用；`getNetWriter/getNetReader` 缺省回退到普通读写器），`TypeIOResolver.java:20-70`。
  4. 一维数组：写 `int length` + 循环；读先读长度，`new T[len]`，循环。`Queue<T>`/`Seq<T>`：写 `int size` + 循环；读 `clear()` 后循环 `add`。其它集合类型 → `Log.warn("Missing serialization code for collection ...")`（`:308`）。
  5. 其它类型 → `Log.warn("Missing serialization code for type ...")`（`:317`）——**静默漏序列化的隐患**：新增字段类型若没提供 `@TypeIOHandler` 方法，不会编译失败，只会在构建日志里 warning，运行期该字段存档/同步被静默跳过（`[推断]`：字段将保持默认值）。
- `readSync` 为何有两套（`Reads` 与 `FloatBuffer`）：普通快照走 `Reads`；服务端回读客户端手动上报的位置/旋转走 `FloatBuffer`（上篇 §3.3）。

### 5.5 `RemoteProcess` 与 `CallGenerator`（`@Remote` 的完整语义）

`RemoteProcess.process`（`remote/RemoteProcess.java:24-73`）：
- `TypeIOResolver.resolve(this)` 得到 `ClassSerializer`；
- `methods(Remote.class)` 找出所有 `@Remote` 方法，按 `toString()` 排序（`:36-37`）保证生成稳定；
- 要求 `public static`（`:44-46`），`targets != Loc.none`（`:49-51`）；
- 包名 = `cap(方法名) + "CallPacket"`；若重复则追加 1、2、…（`:53-58`）；
- 构造 `MethodEntry(callLocation="Call", packetName, targets, variants, called, unreliable, forward, id, element, priority)`（`:61-66`）；
- `CallGenerator.generate(serializer, methods)`（`:72`）。

`CallGenerator.generate`（`CallGenerator.java:20-120`）为每个 `MethodEntry` 生成 `public class XxxCallPacket extends Packet`：
- 字段 `private byte[] DATA = NODATA`（`:34`）；`priority != normal` 时覆盖 `getPriority()` 返回 `ent.priority.ordinal()`（`:38-43`；`PacketPriority.low=0` 恰等于 `Packet.priorityLow=0`，normal=1/high=2 与 `Packet.java:16-20` 一致——依赖枚举声明顺序，`[推断]`）。
- 若 `targets` 不是 `both`：生成 `allow(boolean server)`：`return server`（targets=client，即服务端→客户端）或 `return !server`（targets=server，即客户端→服务端）（`:59-65`）。
- 参数字段：若 `!where.isServer` 跳过第一个参数（`Player` 仅在服务端读取）；否则全部公开字段（`:68-77`）。
- 变体生成（`:82-101`）：`where.isClient || target.isAll` → 生成“发给所有/服务端”的 `Call.<name>(...)`；`where.isServer && target.isOne` → 生成“发给指定连接”的 `Call.<name>(NetConnection, ...)`；`where.isServer && forward` → 生成 `Call.<name>__forward(NetConnection except, ...)`。
- `registerPackets()` 里逐行 `Net.registerPacket(mindustry.gen.XxxCallPacket::new)`（`:112-117`）。

`makeWriter`（`:122-161`）：按参数顺序 `WRITE.<x>(var)`（基础类型）或解析出 net writer 调 `(WRITE, var)`；若没有可用序列化器 → 编译期错误 `No method to write class type`。`where == Loc.both` 时第一个参数（Player）包在 `if(Vars.net.server())` 中读写——即“客户端发给服务端时写 player，服务端广播给客户端时不写”。

`makeReader`（`:163-222`）：`read(Reads read, int LENGTH)` 仅 `DATA = READ.b(LENGTH)`；`handled()` 里 `BAIS.setBytes(DATA)` 再按参数顺序从 `READ` 解析（方法 `targets=Loc.both` 的首参包 `if(Vars.net.client())`）。由于 `READ`/`BAIS` 是 `Packet` 的 `protected static`（`Packet.java:10-11`），**所有 CallPacket 实例共享同一对静态读流**——只在单线程顺序 `handled()` 时才安全（`[推断]` 详见 §9.3）。

`writeCallMethod`（`:224-350`）：
- `where.isClient` 的方法要求首参为 `Player`（`:239-247` 报错）。
- 本地调用：`called != Loc.none` 且非 forward → 若 `called != both` 包在 `if(getCheckString(called) || !Vars.net.active())`；对 `where == Loc.client`（服务端→客户端）本地调用时首参传 `Vars.player`（`:262-286`）；然后才进入 `if(getCheckString(ent.where))` 的发包分支（`:291-341`）。
- `getCheckString(Loc)`：client→`net.client()`、server→`net.server()`、both→`net.server() || net.client()`（`:343-349`）。
- 发送：forward 时若 `local.isClient` 用 `sendExcept(exceptConnection, ...)` 否则 `send(...)`；`toAll` → `net.send(...)`；否则 `playerConnection.send(...)`；最后参数 `reliable = !ent.unreliable`（`:328-341`）。
- `handleServer`（`:371-393`）：签名 `(NetConnection con)`；`if(con.player == null || con.kicked) return; Player player = con.player;` 然后调用目标静态方法；若 `forward` → 再调 `Call.<name>__forward(con, ...)`（不捕获 ValidateException，让异常穿透到 `Net.handleServerReceived` 以阻断转发）。`handleClient` 只调用目标方法（`:366-385`）。

### 5.6 其它处理器

**`StructProcess`**（`impl/StructProcess.java:24-141`）：
- 类名必须 `*Struct`，生成类名去掉 `Struct` 后缀；字段必须 primitive（`varSize`，`:160-177`）；`@StructField` 可改位宽（bool 仅 1，float 仅 32）；总位数向上取整到 8/16/32/64（`:43-45`），超过 64 报错（`:187`）。
- 生成 `static <structType> get(fields...)`（拼接位或）、每字段 `static T field(struct)` 与 `static structType field(struct, T value)`（清掩码再移位写回；bool 走 `if(value) return s | bit; else return s & ~bit;`）以及每字段的 `bitMaskXxx` 常量（`:58-132`）。
- 仓库用例：`Tile.PackedTileDataStruct`（`Tile.java:937-942`：`int extraData; byte data, floorData, overlayData;` → 总 64 位 long 的 `getPackedData/setPackedData`，见 §7.1）、`FogEvent` 等共 16 处 `@Struct`。

**`LoadRegionProcessor`**（`misc/LoadRegionProcessor.java:15-119`）：扫描 `@Load` 字段（须 public），按类名与字段名排序生成 `ContentRegions.loadRegions(MappableContent content)`：对每个内容类生成 `if(content instanceof X)` 分支，字段赋值 `((X)content).field = Core.atlas.find(字符串, [fallback])`；字符串里的 `@` 替换为 `content.name`、`@size` 替换为 `((Block)content).size`、`#`/`#1`/`#2` 替换为循环下标（多维数组按 `lengths`/`length` 展开）。非数组字段 `dims==0` 只 `find` 一次（`:60-64`）。

**`LogicStatementProcessor`**（`misc/LogicStatementProcessor.java:14-106`）：扫描 `@RegisterStatement` 类，生成 `LogicIO`：
- `public static Seq<Prov<LStatement>> allStatements`（初始化为 `Seq.with(X::new, ...)`，`:35-40`）。
- `write(Object obj, StringBuilder out)`：`if(obj.getClass() == X){ out.append("<注册名>"); ... } else if ...`；字段遍历 = 类字段 + 直接父类字段（`fields.addAll(c.superclass().fields())`，`:66-67`），跳过 `transient/static`；每个字段前 `out.append(" ")`，Enum 字段追加 `.name()`（`:80-84`）。
- `read(String[] tokens, int length)`：按 `tokens[0]` 匹配注册名，`new X()` 后对每个字段 `if(length > i+1) result.f = <String|Primitive.valueOf|Enum.valueOf>(tokens[i+1])`（`:86-94`）；最后 `result.afterRead()` 并 `return result`。
- 由此 `LStatements`（54 条，`grep -c "@RegisterStatement"`）的“文本 ⇄ 对象”与 `LogicBuild` 存档（保存 `code` 文本而非字节码）是一致的；`LParser` 解析文本时用 `LogicIO.read` 从 `tokens` 重建语句对象（`LParser` 见 §6.7）。

**`AssetsProcess`**（`impl/AssetsProcess.java:20-60`）：扫描 `assets/sounds`、`assets/music` 与 `icons.properties`/fontgen 等资源，生成 `Sounds/Musics/Tex/Icon/Iconc` 常量类。

### 5.7 生成物 `mindustry.gen.*` 的机制、优势与代价（源码级评估）

**机制总览**：
- 生成类集合：实体类（如 `MechUnit`、`UnitEntity`、`Player`、`Building`、`Bullet`、`Fire`、`WeatherState`、`BlockUnit`、`LaunchPayload`…）、`*c` 接口（`Entityc/Syncc/Playerc/Unitc/Buildingc/…`）、`Groups`、`EntityMapping`、`IndexableEntity__*`、`Call` + 166 个 `*CallPacket`、`LogicIO`、`ContentRegions`、`Sounds/Musics/Tex/Icon/Iconc`。

**优势（可在源码验证）**：
1. **零运行时反射的“组件拼装”**：实体类字段/方法/IO 全部是普通 Java 编译产物（不是 ECS 的运行时组件表），热路径无装箱/字典查找；`@Import` 让组件声明依赖字段而不 duplication；`MethodPriority`/`@Replace` 在编译期解决多继承冲突并生成多实现顺序块（`EntityProcess.java:440-475, 580-599`）。
2. **IO/同步/插值/池化/分组一次声明、处处生成**：`@Component` 写一次 `read/write/readSync/writeSync/interpolate` 的“空方法体”，`EntityProcess` 用 `EntityIO` 在生成类上覆盖为完整实现（`EntityProcess.java:519-578`、`EntityIO.java:84-248`）；`@EntityDef` 一行声明就得到 `create()`、`reset()`（pooled）、`classId()`、`Groups` 注册、`EntityMapping` 条目与 `Call.packet`。
3. **字段级存档兼容自动产物**：revision JSON 在构建期由 `EntityIO` 自动维护，读档按 `short REV` 分支跳过已删字段、不要求旧档重写（`EntityIO.java:98-124`）。
4. **网络 RPC 的“单点声明”**：`@Remote` 同时生成 `Call` 静态方法（本地调用/转发/发送）与包类（优先级、方向校验、`Player` 注入、延迟反序列化），服务端校验与业务同址，减少手写协议类（`CallGenerator.java` 全文）。
5. **显式且可审计**：生成代码进 `$buildDir` 而非签入仓库，避免合并冲突；`call`/packet 的 BFS 与错误（重复组件字段、SyncField 非 float、缺少序列化器）在编译期报出（部分仅 `Log.warn` 见 5.4 第 5 点）。

**代价与风险**：
1. **构建链脆弱**：依赖 kapt + 反射 javac 内部 API + 12 条 `--add-opens`（`Selement.java:55-67`、`gradle.properties:2-13`）；JDK 升级、Kotlin kapt 变化、IDE 增量编译/`noKapt` 路径都可能导致生成代码过期或直接失败；`EntityProcess` 固定 3 轮处理（`EntityProcess.java:56`），生成的新类不会在本轮再触发其他处理器的某些逻辑（需依赖轮次推进）。
2. **生成顺序依赖 `ObjectSet` 哈希序**：`allComponents` 返回 `out.toSeq()`（`EntityProcess.java:935-963`），`Stype.hashCode` 委托 `Element.hashCode`（`Selement.java:108-110`）。这影响字段/方法合并顺序与 `syncedFields` 顺序，而后者被 `NetServer.clientSnapshot` 手工 `FloatBuffer`（`baseRotation? → rotation → x → y`）与生成的 `readSyncManual` 隐式配对（上篇 §3.3）。**若 JDK 实现改变 Element 哈希，可能造成顺序漂移**（`[推断]`，本次未构建验证；源码注释 `//TODO this is terrible` 支持此为已知脆弱点）。
3. **`ObjectSet` 去重会静默丢组件**：`allComponents` 用 `ObjectSet` 按 `equals` 去重，重复组件/错误接口映射的报错靠后续 `interfaceToComp == null` 抛 `IllegalArgumentException`；但若两个 `@EntityDef` 字段解析出同名生成类，`usedNames` 命中时直接 `continue` 且只记 `extraNames`（`EntityProcess.java:313-320`）——即“同组件集的字段共享类”机制，若组件集本应不同但拼出的名字相同（去掉 `Comp` 后同名），会**静默合并成同一类**（`[推断]` 需要构造组件名冲突才会触发，源码未对此报错）。
4. **静默漏序列化**：`EntityIO.io()` 对未注册类型只 `Log.warn`（`EntityIO.java:308, 317`），JSON 不进入编译错误；同时 `Revision.equal` 忽略字段名（`:338-351`），改名同类型不产生新 revision。
5. **生成代码不可读/难调试**：方法体是文本拼接（正则改写 `self()`→`this`、`yield` 删除、`/*missing*/`→`var`，`EntityProcess.java:87-90`），栈追踪里的行号来自生成文件；`Packet` 的静态 `BAIS/READ` 复用使单线程约束隐含（`Packet.java:10-11`，`CallGenerator.java:172`）。
6. **构建会改源码树**：`rootDirectory` 上溯 8 级定位于仓库根，`EntityIO` 发现字段变化即写 `annotations/src/main/resources/revisions/<n>.json` 与 `classids.properties`（`EntityIO.java:74-80`、`EntityProcess.java:750-771`）。CI 若未检查“生成后工作区是否脏”，可能导致本地生成 revision 未提交（`[推断]`）。

---

## 6. 实体、组、索引、时间调度与 Logic VM

### 6.1 `Groups` 与 10 个分组（`GroupDefs.java:7-16`）

`GroupDefs` 是一个只用于“被处理器读取注解”的空壳类（`core/src/mindustry/entities/GroupDefs.java:6-17`），10 个字段即 10 个组：

| `Groups.<name>` | 组件接口（`value`） | 排除 | spatial | mapping | collide | update | 生成类型（由 `interfaceName`/`baseName` 规则） | 用途（`[归纳]` 自调用点） |
|---|---|---|---|---|---|---|---|---|
| `all` | `Entityc` | `Unitc, PowerGraphUpdaterc, Bulletc, EffectStatec, Playerc` | 否 | 否 | 否 | **true** | `EntityGroup<Entityc>` | 全局实体表（不含单位/子弹/特效/玩家等单独组），用于快照/清理/遍历 |
| `effect` | `EffectStatec` | — | 否 | 否 | 否 | 否 | `EntityGroup<EffectStatec>` | 特效状态（`Effect` 的生成实体） |
| `player` | `Playerc` | — | 否 | **true** | 否 | 否 | `EntityGroup<Playerc>` | 玩家（按 id 查表） |
| `bullet` | `Bulletc` | — | **true** | 否 | **true** | 否 | `EntityGroup<Bulletc>` | 子弹（空间树 + 碰撞） |
| `unit` | `Unitc` | — | **true** | **true** | 否 | 否 | `EntityGroup<Unitc>` | 单位（空间树 + id 映射） |
| `build` | `Buildingc` | — | 否 | 否 | 否 | **true** | `EntityGroup<Buildingc>` | 建筑（单独 `update` 循环） |
| `sync` | `Syncc` | — | 否 | **true** | 否 | 否 | `EntityGroup<Syncc>` | 参与网络快照/插值的实体（`readSyncEntity` 按 id 查此组） |
| `draw` | `Drawc` | — | 否 | 否 | 否 | 否 | `EntityGroup<Drawc>` | 渲染组（`Renderer.draw` 末尾 `Groups.draw.draw(Drawc::draw)`） |
| `weather` | `WeatherStatec` | — | 否 | 否 | 否 | 否 | `EntityGroup<WeatherStatec>` | 天气状态实体 |
| `powerGraph` | `PowerGraphUpdaterc` | — | 否 | 否 | 否 | 否 | `EntityGroup<PowerGraphUpdaterc>` | 电网更新器 |

- 组由 `EntityProcess` 生成到 `mindustry.gen.Groups`（`EntityProcess.java:663-746`），不是手写文件；`Groups.isClearing` 用于 `clear()` 期间让 `remove` 成为空操作（`EntityGroup.java:298, 329-340`）。若不清空 `clearing`，`clear()` 里 `array.each(Entityc::remove)` 会触发 `removeIndex` 修改 `array` 引发并发修改；因此 `clear` 先置 `clearing=true`、逐个 `remove`（此时 `remove()` 仍会跑组件逻辑，只是 `EntityGroup.remove*` 直接 return）、再 `array.clear()`。
- `Groups.resize(x,y,w,h)` 只对 `spatial` 组重设四叉树边界（`EntityGroup.java:222-236`）；`World.beginMapLoad` 调用它（主报告 §3.1 已述）。`Groups.update()` 虽生成（`updatePooling → spatial.updatePhysics → update 组 update → collide 组 collide`），但全仓无调用（已 grep 核验）——当前更新由 `Logic` 显式按组驱动。

### 6.2 `EntityGroup<T>` 字段与算法（`core/src/mindustry/entities/EntityGroup.java:18-360`）

| 字段/方法 | 说明 | 锚点 |
|---|---|---|
| `private static int lastId = 0` | 全局单调 id 生成器 | `:19` |
| `nextId()` | `if(lastId >= Integer.MAX_VALUE - 2) lastId = 0; return lastId++;`（回绕后可能与存活 id 冲突，`checkIDCollisions()` 仅检查不修复） | `:38-41, 63-71` |
| `checkNextId(int id)` | `lastId = max(lastId, id + 1)`；读档后避免新 id 与旧 id 撞车 | `:44-47` |
| `array` | `Seq<T>`（`new Seq<>(false, 32, type)`）；顺序数组，swap-remove | `:21, 50-58` |
| `intersectArray` / `intersectRect` / `viewport` | 复用的查询结果与矩形（**不可重入**：`intersect(x,y,w,h)` 返回同一 `intersectArray`） | `:22-24, 214-220` |
| `indexer` | `EntityIndexer` 回调，`addIndex` 后返回位置，维护外部索引（`removeIndex` 时 `indexer.change(swapped, idx)`） | `:25, 50-60` |
| `map` | `IntMap<T>`，`mapping=true` 时 `getByID/removeByID` | `:26, 56-58, 180-200` |
| `tree` | `QuadTree<T>`，`spatial=true` 时维护；`resize(x,y,w,h)` 重建 | `:27, 52-54, 222-236` |
| `clearing` | `clear()` 期间标记 | `:29` |
| `index` | 迭代游标（`update/each/draw` 用）；remove/removeIndex 时若 `index >= idx` 则 `index--` 保证不漏下一个元素 | `:31, 88-100, 285-326` |
| `fixedCounter, timeCounter, lastTimeAccess, timeRuns` | 未使用的固定步长支持 | `:32-34, 101-145` |
| `update()` / `update(Boolf<T>)` | 遍历 `array`（`array.size` 动态判断，避免移除越界），`update(filter)` 只对通过过滤器的调 `update()` | `:88-100` |
| `each(Boolf, Cons)` / `draw(Cons)` | `draw` 先 `Core.camera.bounds(viewport)`，对 `Drawc` 以 `clip = draw.clipSize()` 做视口裁剪（`viewport.overlaps(x-clip/2, y-clip/2, clip, clip)`） | `:162-178` |
| `add(T)` / `addIndex(T)` | `array.add(type)`；有 `map` 则 `map.put(type.id(), type)`；`addIndex` 先记录 `index = array.size` 再 add 并返回 | `:258-271` |
| `remove(T)` | `indexOf(type, true)` 线性查找；`array.remove(idx)`（Seq 的 remove 也是 swap 语义？——此处 `array.remove(idx)` 之后按“被换到 idx 的元素”修正 `indexer.change(swapped, idx)` 且修正迭代 `index`）；有 `map` 则 `map.remove(id)` | `:273-296` |
| `removeIndex(T, position)` | O(1)：若 `position` 有效且 `array.items[position] == type`，把末尾元素换到 `position`（`indexer.change(head, position)`），`array.size--; array.items[array.size] = null;`；否则回退 `remove(type)`；更新 `map`、修正 `index` | `:297-326` |
| `clear()` | 见 6.1 | `:329-340` |
| `updatePhysics()` / `collide()` | 委托 `EntityCollisions.updatePhysics((EntityGroup<? extends Hitboxc>)this)` / `collisions.collide(...)` | `:80-86` |
| `fixedUpdate(int targetUps, int maxUpdatesPerFrame)` | 以 `targetDelta = 1.0/targetUps` 累加 `fixedCounter`，循环内临时设置 `Time.delta/time/runs` 后 `Time.update(); update();`；注释“some logic (incorrectly!) relies on Time.time”；全仓无调用 | `:101-145` |

- **生成代码与组索引的耦合**：`Groups.init()` 的第 4 个参数 lambda 会在每次 `addIndex` 后把实体元素的 `index__<group>` 设为 pos（`EntityProcess.java:665-681` 与 `IndexableEntity__*`）；生成的 `add`/`remove` 用这个字段做 `Groups.<g>.removeIndex(this, index__<g>)`（`EntityProcess.java:503-511`）。`removeIndex` 的 `indexer.change` 会更新被换位元素的 `index__<g>`——所以需要 `EntityGroup` 构造时传入的 `EntityIndexer`，后者由生成的 `Groups.init()` lambda 提供（实现为 `IndexableEntity__<group>.setIndex__<group>`）。
- **`EntityIndexer`**：仅定义于 `EntityGroup.java:25, 50` 与接口文件（`entities/EntityIndexer.java`），外部未发现其它实现者——它是给生成 `Groups` 的 lambda 用的函数式接口（不是 `BlockIndexer`）；`BlockIndexer` 是另一套（§6.5）。

### 6.3 组件清单与生命周期

`core/src/mindustry/entities/comp/` 共 49 个文件：48 个 `@Component` + `PosTeamDef.java`（空壳 `@EntityDef(value = Teamc.class, genio = false, isFinal = false)`，用于生成“仅 Team 的 PosTeam 实体”，`PosTeamDef.java:7-10`）；另有 2 个内联 `@Component`（`Weather.StateComp`、`LaunchPad.LaunchPayloadComp`）。全仓 `@EntityDef` 32 处，分布在 14 个文件（`UnitTypes.java` 11 处、`entities/comp` 11 文件、`Weather.java`、`LaunchPad.java`）。

**核心基础设施组件**：

| 组件 | 关键字段/方法（源码原文要点） | 锚点 |
|---|---|---|
| `EntityComp`（`@BaseComponent`） | `private transient boolean added`；`transient int id = EntityGroup.nextId()`；`update(){}`；`remove(){added=false}`；`add(){added=true}`；`isLocal() = (Object)this == player \|\| (instanceof Unitc u && u.controller() == player)`；`isRemote() = instanceof Unitc && u.isPlayer() && !isLocal()`；`<T> T self()`（生成时被替换为 `this`）；`@InternalImpl abstract int classId(); abstract boolean serialize();`；`@MethodPriority(1) void read(Reads){ afterRead(); }` | `EntityComp.java:10-56` |
| `SyncComp` | `transient long lastUpdated, updateSpacing`；空方法 `snapSync/snapInterpolation/readSync/writeSync/readSyncManual/writeSyncManual/afterSync/interpolate`；`isSyncHidden(Team)` 默认 false；`update()` 仅在 `(net.client() && !isLocal()) \|\| isRemote()` 时 `interpolate()`；`remove()` 客户端 `addRemovedEntity(id())` | `SyncComp.java:10-51` |
| `PosComp` | `@SyncField(true) @SyncLocal float x, y;` + `set/trns/tileX/tileY/floorOn/blockOn/buildOn/tileOn` 等 | `PosComp.java:14-60` |
| `VelComp` | `@Import x,y`；`@SyncLocal Vec2 vel = new Vec2()`；`transient float drag`；`@MethodPriority(-1) update()`：仅 `!net.client() \|\| isLocal()` 时 `move(vel.x*Time.delta, vel.y*Time.delta)`，撞停则 `vel.x/y=0`，`vel.scl(max(1 - drag*delta,0))`；注释“velocity conflicts with interpolation” | `VelComp.java:12-34` |
| `RotComp` | `@SyncField(false) @SyncLocal float rotation` | `RotComp.java:6-9` |
| `HealthComp` | `static final float hitDuration = 9f`；`float health`；`transient float hitTime, maxHealth=1, dead`；`update(){ hitTime -= Time.delta / hitDuration; }`；`kill()` 置 dead/`killed()`/`remove()`；`heal()` | `HealthComp.java:7-49` |
| `TeamComp` | `Team team = Team.derelict`；`inFogTo(viewer) = team != viewer && !fogControl.isVisible(viewer, x, y)`；`cheating()/core()/closestCore()/closestEnemyCore()` | `TeamComp.java:11-40` |
| `TimerComp` | `transient Interval timer = new Interval(6)`；`timer(index,time)`（`Float.isInfinite(time)` 返回 false） | `TimerComp.java:6-14` |
| `PhysicsComp` | 质量 `mass = hitSize^2 * pi`、`impulse/impulseNet` 等（主报告 §8.2 已述；汇入 `EntityCollisions`/`PhysicsProcess`） | `PhysicsComp.java` |
| `HitboxComp` | `hitSize`、hitbox、碰撞检测接口 | — |

**玩法/表现组件（按功能分组，共 48+2 个 `@Component`）**：
- 战斗/单位：`WeaponsComp`（含 `@NoSerialize aimX, aimY` 见 `WeaponsComp.java` 字段）、`StatusComp`、`ShieldComp`、`ShielderComp`、`DamageComp`、`TargetDummyComp`、`SegmentComp`、`TankComp`、`CrawlComp`、`LegsComp`、`MechComp`、`ElevationMoveComp`、`WaterMoveComp`、`WaterCrawlComp`、`UnderwaterMoveComp`。
- 建造/采集/搬运：`BuilderComp`、`MinerComp`、`PayloadComp`、`UnitTetherComp`、`BuildingTetherComp`、`OwnerComp`、`ChildComp`。
- 世界/地图：`BuildingComp`（见 6.4）、`BlockUnitComp`（内部仅用于 block 控制的伪 unit，`add()` 抛异常 `Do not add BlockUnit entities to the game...`，`BlockUnitComp.java:30`）、`PuddleComp`、`FireComp`、`LaunchCoreComp`、`WorldLabelComp`、`PowerGraphUpdaterComp`、`TimedComp`、`TimedKillComp`。
- 玩家/渲染：`PlayerComp`、`UnitComp`、`DrawComp`、`DecalComp`、`EffectStateComp`、`BulletComp`、`ItemsComp`。

**`PlayerComp`**（`PlayerComp.java:31-75`）：`@EntityDef(value = {Playerc.class}, serialize = false)`，`@Component(base = true)`，`implements UnitController, Entityc, Syncc, Timerc, Drawc`。字段：`@Import float x,y`；`@ReadOnly @Nullable Unit unit`；`transient @Nullable NetConnection con`；`@ReadOnly Team team = Team.sharded`；`@SyncLocal boolean typing, shooting, boosting`；`@SyncLocal @Nullable Block selectedBlock`；`@SyncLocal int selectedRotation`；`@SyncLocal float mouseX, mouseY`；`@Nullable @NoSync UnitCommand lastCommand`；`boolean admin`；`String name = "frog"`；`Color color`；`transient String locale`；`transient float deathTimer, textFadeTime`；`transient Ratekeeper itemDepositRate`；`transient float pingX, pingY, pingTime; transient String pingText`；`transient Unit lastReadUnit; int wrongReadUnits; Unit justSwitchFrom, justSwitchTo`；`int lastPreviewPlanGroup/Server; long lastPreviewPlanTimestamp; boolean receivingNewPlanGroup; Seq<BuildPlan> previewPlansCurrent/Assembling; QuadTree<BuildPlan> previewPlanTree; boolean previewPlansDirty`。
- 注意 `serialize = false`：玩家不写入存档（世界流里玩家由 `NetworkIO.writeWorld` 单独写 `player.write`，`NetworkIO.java:60-61`；读回 `player.read`）。`Unit lastReadUnit/wrongReadUnits` 是 `read`/`afterRead` 中处理“玩家瞬时绑定单位”的容错状态（`[推断]`，见 `PlayerComp.java:440-495` 的 `read`/`afterRead` 区域）。

**`UnitComp`**（`UnitComp.java:35-80`）：`@Component(base = true)`，`implements Healthc, Physicsc, Hitboxc, Statusc, Teamc, Itemsc, Rotc, Unitc, Weaponsc, Drawc, Syncc, Shieldc, Displayable, Ranged, Minerc, Builderc, Senseable, Settable`。字段：大量 `@Import`（`dead, disarmed, x, y, rotation, maxHealth, drag, armor, hitSize, health, shield, dragMultiplier, armorOverride, speedMultiplier, team, id, mineTile, vel, mounts, stack`）+ 自有字段 `private UnitController controller`、`Ability[] abilities = {}`、`UnitType type = UnitTypes.alpha`、`boolean spawnedByCore`、`double flag`、`@SyncLocal float elevation`；`transient Trail trail, UnitType dockedType, String lastCommanded, float shadowAlpha=-1f, healTime, int lastFogPos, boolean hasTarget, boolean wasPlayer, wasHealed, drownTime, splashTimer, Floor lastDrownFloor`、`private transient float resupplyTime = Mathf.random(10f)`（**每单位实例初始化消耗全局 RNG**，上篇 §3.7 已列）、`wasFlying`。
- `UnitComp` 覆盖：`add()`（`team.data().updateCount(type, 1)`；若 `type.useUnitCap && count() > cap() && !spawnedByCore && !dead && !state.rules.editor` → `Call.unitCapDeath(self()); updateCount(type,-1)`；`Vars.unitPhysics.add(self())`，`:601-612`）；`remove()`（`updateCount(type,-1)`；`controller.removed(self())`；`trail` 残影 `Fx.trailFade`，`:615-625`）；`kill()`/`destroy()` 见 `killed()` 覆盖（`UnitComp.java:655-880` 区域）；`isSyncHidden(team)` 与 `handleSyncHidden()` 见上篇 §3.5；`afterRead/afterReadAll/update` 等（`:586-599`）。
- 单位数量平衡：`Units.getCap(team)` 依据规则（waverTeam/pvp 无限或 `unitCapVariable`；`state.rules.unitCap`、`disableUnitCap`、`ignoreUnitCap` 等，`Units.java:…` 见 `grep getCap`）；`TeamData.unitCap/unitCount/typeCounts` 在 `Teams.updateCount` 维护（`Teams.java:431-438`）。

**`BuilderComp`**（`BuilderComp.java:30-220`）：`@SyncLocal Queue<BuildPlan> plans = new Queue<>(1)`；`@SyncLocal boolean updateBuilding = true`；`transient float buildCounter`。`updateBuildLogic()`（`:89-220`）流程：
1. `if(type.buildSpeed <= 0f) return;` 非 headless 时更新 `buildAlpha` 动画。
2. `validatePlans()`（`:57-77`）：移除无效计划（`tile == null`、`breaking && tile.block()==air`、非 breaking 且 `tile.build.rotation == plan.rotation && !isSameDerelict` 或 `!block.rotate` 且 tile 已是同 block 非 derelict，或同 floor/overlay）。注意表达式里的运算符优先级/组合（`&&`/`||`）值得在移植时逐条件核对（`[推断]`：该条件串依赖 Java 优先级，可读性差）。
3. `if(!updateBuilding || !canBuild()) return;`
4. `buildCounter += Time.delta;`；NaN/Inf→0；`min(buildCounter, 10f)`。
5. `instant = state.rules.instantBuild && state.rules.infiniteResources`；`maxPerFrame = instant ? plans.size : 10`（注释“random attempt to fix a freeze that only occurs on Android”，`:105`）。
6. `while((buildCounter >= 1 || instant) && count++ < maxPerFrame && plans.size > 0)`：`buildCounter -= 1`；若 `plans.size > 1` 轮转寻找“在范围内且未被跳过”的计划，否则把最近的标记 `bestIndex` 轮转；取 `current = buildPlan()`；若超出 `finalPlaceDst`（`infiniteResources` 时 `Float.MAX_VALUE`，否则 `type.buildRange`）则 continue；
7. 若 `!(tile.build instanceof ConstructBuild)`：检查 `Build.validPlaceIgnoreUnits(...) && allowBuildCurrent`、`Build.checkNoUnitOverlap`、材料是否足（`isRotation(team)` 或 derelict 修复或 `core.items.has(...)`）；满足则 `Call.beginPlace(self(), current.block, team, x, y, rotation, instantBuild ? config : null)`——**这里 `self()` 是 `Unitc`，即玩家控制的单位 id 作为 `builder`**；若本地且 `instantBuild` 立即移除计划并 continue；材料不足则 `current.stuck = true`；被单位挡住则轮转到队尾；否则若 `!initialized && breaking && Build.validBreak(...)` → `Call.beginBreak(self(), team, x, y)`；否则丢弃该计划。
8. `ConstructBlock` 已有时：团队不匹配或非 breaking 但 `cb.current != block || cb.tile != tile` → 丢弃；首次遇到 `ConstructBlock && !initialized` → `BuildSelectEvent` + `initialized = true`；`bs = 1f / entity.buildCost * type.buildSpeed * buildSpeedMultiplier * state.rules.buildSpeed(team)`（`:200-214` 附近）；`entity.deconstruct(...)` 或 `entity.construct(self(), core, bs, current.config)`；`current.stuck = Mathf.equal(current.progress, entity.progress)`（用于 UI 卡住提示）。
- `BuilderComp` 的 `drawPlan/drawPlanTop`（`:225-241`）负责蓝图预览渲染。`drawPlan(plan, 0.5f)` 及 `drawPlanTop` 在所有 builder 的渲染路径（`:330-340`）。
- `validatePlans()` 在 `updateBuildLogic` 开头调用，与 `NetServer.clientSnapshot` 的服务端校验（上篇 §3.3）互补：客户端本地先滤掉已完成的计划；服务端复核每个请求的 `allowAction`。
- `@SyncLocal` 语义：`plans/updateBuilding` 是客户端本地权威（服务器快照 `readSync` 时本地玩家 `islocal` 跳过赋值，但字段仍被序列化——服务端也维护一份 `unit.plans()` 用于远端预览与校验，见 `NetServer.java:835`）。

### 6.4 `BuildingComp` 特写（游戏的核心“实体”）

字段（`BuildingComp.java:45-108`）：`timeToSleep = 60f`（1 秒）、`recentDamageTime = 300f`；静态 `tmpTiles`（`ObjectSet<Building>` 复用）、`tempBuilds`、`teamChangeEvent`、`bulletDamageEvent`、`sleepingEntities`；`@Import x, y, health, maxHealth, team, dead`；`transient Tile tile, Block block, Seq<Building> proximity, int cdump, rotation, String lastAccessed, float visualLiquid, long visibleFlags, boolean wasVisible, boolean enabled, @Nullable Building lastDisabler`；`@Nullable PowerModule power, ItemModule items, LiquidModule liquids`；`transient float efficiency, optionalEfficiency, potentialEfficiency, shouldConsumePower, healSuppressionTime, lastHealTime, lastDamageTime, timeScale=1f, timeScaleDuration, dumpAccum`；`transient boolean sleeping, initialized, wasDamaged`；`transient int indexerBuildIndex, indexerBuildTypeIndex`。

- **`sleep()/noSleep()`**（`BuildingComp.java:654-674`）：`sleep()` `sleepTime += Time.delta; if(!sleeping && sleepTime >= timeToSleep){ remove(); sleeping = true; sleepingEntities++; }`——**把建筑从 `Groups.build` 移除**（不再更新/不渲染/不进快照）直到被唤醒。`noSleep()` `sleepTime = 0; if(sleeping){ add(); sleeping = false; sleepingEntities--; }`。调用者：`sleep()` 仅 `Conveyor.java:261`、`Conduit.java:255`（两处“没有物品就走休眠”）；`noSleep()` 17 处（接收物品/逻辑/电力等事件）。`remove()` 的 `BuildingComp` 覆盖与 `wasDamaged` 清理、`indexer` 更新在 `:170-234` 区域。
- **`update()`**（`:2269-2280`，`@Final @Replace`）：`if((timeScaleDuration -= Time.delta) <= 0f) timeScale = 1f; updateConsumption(); if(enabled || !block.noUpdateDisabled) updateTile();`
- **`delta()/edelta()`**（`:1929-1936`）：`delta() = Time.delta * timeScale`；`edelta() = efficiency * delta()`——所有生产逻辑用 `edelta()` 推进进度，`timeScale` 用于超速/减速（`timeScale(duration)` 取 `max(timeScaleDuration, duration)`，`:471-480`）。
- **`updateConsumption()`**（`:1950-2015`）：无消费者/作弊 → 直接置 1；`!enabled` → 全 0；`update = shouldConsume() && productionValid()`；先 `efficiency = optionalEfficiency = 1f; shouldConsumePower = true;` 第一遍遍历 `block.nonOptionalConsumers` 求最小效率，遇到非 `consPower` 的 0 效率则 `shouldConsumePower=false`；第二遍遍历 `optionalConsumers` 求 `optionalEfficiency`；`efficiency = minEfficiency; optionalEfficiency = min(optionalEfficiency, minEfficiency); potentialEfficiency = efficiency;` 若 `!update` → `efficiency=optionalEfficiency=0`；`updateEfficiencyMultiplier()`（默认乘 `efficiencyScale()`）；若 `update && efficiency > 0` 第二遍对 `block.updateConsumers` 调 `cons.update(self())`。
- **`writeBase/readBase`**（`:183-292`，字段注释“legacy mess ... in future versions, 1-integer module bitmask + byte version”）：
  - 写：`write.f(health)`；`write.b(rotation | 0b10000000)`（最高位表示新格式）；`write.b(team.id)`；`write.b(writeVisibility ? 4 : 3)`（version）；`write.b(enabled ? 1 : 0)`；`write.b(moduleBitmask())`；`items/power/liquids` 若有则写；`if(timeScale != 1f){ write.f(timeScale); write.f(timeScaleDuration); }`；`lastDisabler` 有效则 `write.i(lastDisabler.pos())`；`efficiency/optionalEfficiency` 各 1 字节（`clamp*255`）；`writeVisibility`（`state.rules.fog && visibleFlags != 0`）时 `write.l(visibleFlags)`。
  - 读：`health = min(read.f(), block.health)`（上限防 nerf 后超血）；`rotation = rot & 0x7f`；旧格式（最高位 0）version=0/legacy=true；新格式读 version，`>=1` 读 `enabled`，`>=2` 读 `moduleBits = read.ub()`（否则用当前 `moduleBitmask()` 推断）；按 `moduleBits` 读 items/power/liquids、timeScale（bit4）、lastDisabler（bit5）；`version <= 2` 额外读一个旧 bool；`version >= 3` 读两个 ub 作 efficiency；`version == 4` 读 `visibleFlags`。
  - `moduleBitmask()`（`:274-282`）：bit0 items、bit1 power、bit2 liquids、bit3 旧 consume 模块（**恒定置 1**，兼容旧档）、bit4 timeScale、bit5 lastDisabler。
  - `writeAll = writeBase + write`、`readAll = readBase + read`（子类的 `write/read` 写各 block 自身状态）；`writeSync/readSync` 直接调 `writeAll/readAll`（`:294-303`）——这意味着 `blockSnapshot` 中 `tile.build.readSync(reads, tile.build.version())` 读的是“base + 方块自定义同步状态”。
  - `version()` 默认 0（子类可覆盖以使用自己 revision，`:676-679`；`LogicBuild.version()` = 5，见 6.7）。
- **`visibleFlags`**：`transient long`，每个 bit 对应一个 `team.id`；源码注释 `TODO Each bit corresponds to a team ID. Only 64 are supported. Does not work on servers.`（`BuildingComp.java:75`）——`Team.all` 实际有 256 个索引，`visibleFlags |= (1L << player.team().id)`（`:2287`）在 Java 中 shift 距离对 64 取模，队伍 id ≥64 会与其他队伍共用 bit（`[推断]`：雾中建筑可见性判断在 >64 队时出错）。
- **邻近关系**：`updateProximity()`/`removeFromProximity()` 用 `Edges.getEdges(block.size)` 取与多方块边界相邻的格子（不是 4 邻域），维护 `proximity` 并调 `other.onProximityUpdate()`（`BuildingComp.java:1866-1920`）。
- **`add()`**（`:164-170`）：若 `power != null && !power.graph.checkAdd()` 重建 `PowerGraph` 并 `reflow`；`was` 状态用于触发 `teamChangeEvent`/`pathfinder.updateTile`/`updateProximity`；`checkAllowUpdate()`。
- **`updateFogVisibility()`**（`:2283-2291`）：`!wasVisible && !inFogTo(player.team())` → 置 bit、`renderer.blocks.updateShadow(self())`、`renderer.minimap.update(tile)`、若 `block.drawCached` 则 `recache()`。

### 6.5 索引、TeamData 与碰撞/物理

**`BlockIndexer`**（`core/src/mindustry/ai/BlockIndexer.java:26-440`）：
- `quadrantSize = 20`（`:28`）；`IntSeq[][][] ores, wallOres`：`[item.id][qx][qy]`，按 20×20 象限存该 item 的地表矿/墙矿 tile pos 列表（`:34-35, 79-116`）；`quadWidth/quadHeight = ceil(world/20)`（`:81-82`）。
- `Seq<Building>[] damagedTiles`（按 team，`:37, 70`）；`Seq<Building>[][] flagMap = new Seq[Team.all.length][BlockFlag.all.length]`（按 team × `BlockFlag` 索引，`:45, 71`）；`boolean[] blocksPresent`（`:47, 83`）；`Seq<Building>[][]` 等。
- 增删索引：`addIndex(Tile base)` 遍历 `block.size` 把矿/墙矿、flagMap、blocksPresent 等更新（`:235-330`）；`removeIndex(Building build, Team team)` 含 `indexerBuildIndex` 的 O(1) 交换删除：若淘汰元素不是末尾，则把末尾元素搬到 `buildIndex` 并更新它的 `indexerBuildIndex`（`:180-195`）；`notifyHealthChanged(build)` 维护 `damagedTiles`（`:225-232`）。
- `getFlagged(team, flag)` 供 `NetServer.writeBlockSnapshots` 取 `BlockFlag.synced` 建筑（`NetServer.java:1108`）。
- `BlockFlag`（`core/src/mindustry/world/meta/BlockFlag.java:4-40`）：`core, storage, generator, turret, factory, repair, battery, reactor, extinguisher, drill, shield, launchPad, unitCargoUnloadPoint, unitAssembler, hasFogRadius, steamVent, blockRepair, synced`；`allLogic = {core, storage, generator, turret, factory, repair, battery, reactor, drill, shield}` 给逻辑传感器用。

**`Teams.TeamData`**（`core/src/mindustry/game/Teams.java:270-440`）：`Team team`；`BaseBuilderAI buildAi`；`RtsAI rtsAi`；`ObjectSet<CoreBuild> coreEnemies`；`Queue<BlockPlan> plans = new Queue<>(16, BlockPlan.class)`；`Seq<CoreBuild> cores`；`@Nullable CoreBuild lastCore`；`@Nullable QuadTree<Building> buildingTree, turretTree; @Nullable QuadTree<Unit> unitTree`；`int unitCap, unitCount`；`int[] typeCounts`；`ObjectMap<Block, Seq<Building>> buildingTypes`；`Seq<Unit> units, Seq<Player> players, Seq<Building> buildings`；`unitCount` 由 `updateCount(type, amount)` 维护（`:431-438`）。`Teams` 有 `TeamData[] map = new TeamData[256]`、`Seq<TeamData> active`、`present`（`:26-30`）。
- `unitsByType`：主报告/早前备忘提到 `UnitType -> Seq<Unit>` 映射；实际字段是 `buildingTypes`（按 Block）与全局 `Teams` 的 `UnitType` 计数 `typeCounts`；单位按类型查询可通过 `Units.getCap`/`team.data().count(type)` 完成（`[推断]`：若需按类型快速取单位，本源码依赖 `Groups.unit` 过滤，无需假设存在 `unitsByType` 字段——本快照未见）。

**碰撞/物理（`EntityCollisions.java:1-249`）**：
- 字段 `seg = 1f`（移动步进单位）、`maxDelta = 1000f`；`move(entity, dx, dy, solidity, ignoreSolid)` 按步长 `min(seg, ...)` 分步先 x 后 y 移动，遇实心格/`solidity` 时回退，并使用 `Geometry.overlap` 解算“卡在瓦片边缘”的推出（`moveDelta`）。
- `updatePhysics(group)`：先 `tree.fill(group)` 重建该组四叉树（`QuadTree` 通过 `QuadTreeObject` 插入），并 `updateLastPosition`（记录 `lastX/lastY` 供插值与碰撞回退）。
- `collide(group)`：对每个 `Hitboxc` 构造合并 AABB，`tree.intersect` 取候选再扫掠 AABB 调 `hitbox.collide(other)`（`EntityCollisions.collide(...)` 递归按命中顺序）。`updatePhysics` 的调用点在 `Logic.updateEntities()`（`core/src/mindustry/core/Logic.java:464-498`）：`Groups.updatePooling()` → `Groups.bullet.updatePhysics()` → `Groups.unit.updatePhysics()` → `Groups.player.update()` → `Groups.effect.update()` → `Groups.all.update()`（非编辑器）→ `Groups.unit.update()`（编辑器带 `u -> u.isPlayer() || u.spawnedByCore` 过滤）→ `Groups.powerGraph.update()` → `Groups.build.update()` → `Groups.bullet.update()` → `Groups.bullet.collide()`。这解释了为什么生成的 `Groups.update()`（把上述步骤打包在一起的工具方法）全仓无调用者：更新顺序在 `Logic` 中已按 `PerfCounter` 分段内联。

**查询 API（`http://` 外无，均源码）**：`Units.nearby/`nearbyEnemies`/`closest`/`bestTarget` 等（`core/src/mindustry/entities/Units.java`）；`Damage` 静态方法族（`Damage.java`）；`EntityGroup.intersect(x,y,w,h)` 复用 `intersectArray`（不可嵌套调用，`EntityGroup.java:214-220`）；`TeamData` 的 `QuadTree`（`buildingTree/turretTree/unitTree`）用于 AI 目标搜索（`Teams.java:335-370` 的 `getBuildings` 等）。

**`Units.getCap/canCreate`**（`core/src/mindustry/entities/Units.java`）：`getCap(team)` 根据 `state.rules`：`unitCapVariable`、`disableUnitCap`、`ignoreUnitCap`、wave/pvp 特殊队伍返回无限；`canCreate(team, type)` 比较 `team.data().count(type)` 与 `cap` 及 `type.useUnitCap`（`UnitComp.add` 中的超限处理见 6.3）。`Units.notifyUnitSpawn(unit)` 仅服务端调 `Call.unitSpawn(new UnitSyncContainer(unit))`（`Units.java:38-42`），读端 `TypeIO.readUnitContainer` 直接创建实体并 `readSync`（`TypeIO.java:460-497`）——即“单位生成”走一条**不可靠 low 优先级**的快速通道，后续靠周期快照补齐。

### 6.6 时间、延迟任务与调度器

- **`Time`（Arc 库 `arc.util.Time`）**：`Time.setDeltaProvider` 在客户端 `ClientLauncher.java:84-87`、服务端 `ServerControl.java:197`（上篇 §3.7）；`Time.delta` 单位为“帧”（1=1/60 秒），上限 4（`Vars.java:181`）。`Time.update()` 推进 `Time.time/globalTime/millis/nanos` 等（在 `Logic.update()` 中 `Logic.java:544` 每帧调用一次；`Control.java:764` 与 `MapEditorDialog.java:232` 有独立调用）。
- **`Time.clear()`**：`Logic.reset()`（`Logic.java:301`）、`NetworkIO.loadWorld`（`NetworkIO.java:81`）、`MapEditorDialog`（`:212, 243`）——重置内部时间累计，防止加载后 `Time.time` 跳变。
- **延迟任务**：`Time.run(delay, runnable)`（40 处调用，grep）与 `Time.runTask(delay, runnable)`（25 处调用）用于“N 帧后”的延迟；`Timekeeper`（10 处使用）为“每 N 时间触发一次”的轻量定时器，接口/实现见 `arc.util.Timekeeper`（如 `Timekeeper.ofMillis(66)`、`Timekeeper.ofSeconds(6f)`）。`Interval.get(interval)` 按 `Time.time`（全局时间秒）判断，如 `BuildingComp` 的 `Interval`/`TimerComp`、`LogicAI` 的 `Interval`。
- **`Timer.schedule`**（5 处）：`ServerControl.java:356`（`forceSave` 每 60s）、`ServerControl.java:1402`（`play` 的 `roundExtraTime` 延迟）、`JoinDialog.java:662`（重连每秒 ping）、`JoinDialog.java:...`（刷新服务器列表）等；`Timer` 在 Arc 的 `ApplicationCore.update` 前更新。
- **`PerfCounter`**：上篇/下文 §7.6。

### 6.7 `LogicBlock` / `LExecutor`（游戏内可编程 VM）

**数据模型**：`LogicBuild extends Building implements Ranged, LReadable, LWritable`（`LogicBlock.java:254`）；`float accumulator = 0`；`int ipt = instructionsPerTick`；`LExecutor executor`；`String code`；`Seq<LogicLink> links`；链接验证循环（`updateTile`，`:481-552`）每帧校验链接有效性、按方块类型重命名链接变量（`findLinkName`）、去重（`IntSet removal`，`:489-500`）；`state.rules.disableWorldProcessors && privileged` 时直接 return（`:554`）。

**每块预算**（`LogicBlock.java:45-48`；`Blocks.java:6895-6916, 6998-7007`）：
- 基类默认 `maxInstructionScale = 5`、`instructionsPerTick = 1`、`maxInstructionsPerTick = 40`（仅 privileged 用）。
- 预设：`microProcessor` ipt=2（`Blocks.java:6895-6900`）、`logicProcessor` ipt=8（`:6902-6908`）、`hyperProcessor` ipt=25（`:6910-6916`）、`worldProcessor` ipt=8 + `privileged = true` + `maxInstructionsPerTick = 1000`（`:6998-7007`）。
- `updateTile` 尾部（`:555-571`）：
  ```java
  if(enabled && executor.initialized()){
      if(accumulator > maxInstructionScale * ipt) accumulator = maxInstructionScale * ipt;
      while(accumulator >= 1f){
          executor.runOnce();
          if(executor.yield){ executor.yield = false; break; }
          accumulator --;
      }
      // Do not move in front of the loop, otherwise the curTime accumulated in WaitI
      // may get out of sync with the accumulator increase.
      accumulator += edelta() * ipt;
  }
  ```
  `accumulator` 上限 `5*ipt` 防止长期停滞后爆发；`edelta()`（§6.4）意味着断电/低效时逻辑块变慢。`acc += edelta() * ipt` 放在 while 之后是为了让 `WaitI` 的 `curTime += Time.delta/60f` 与 accumulator 的推进同步（源码注释明确）。
- `LExecutor` 字段（`LExecutor.java:40-68`）：`maxInstructions = 1000`（静态可配）、`maxGraphicsBuffer = 256`、`maxDisplayBuffer = 1024`、`maxTextBuffer = 400`；`LInstruction[] instructions`、`LVar[] vars`（非 const 变量，用于网络同步/存档）、`LVar counter, unit, thisv, ipt, queryResult`；`int[] binds`；`boolean yield, stop`；`LongSeq graphicsBuffer`、`StringBuilder textBuffer`、`Building[] links`、`LogicBuild build`、`IntSet linkIds`、`Team team`、`boolean privileged`、惰性 `ObjectIntMap<String> nameMap`。
- `runOnce()`（`:110-124`）：`if(counter.numval >= instructions.length || counter.numval < 0) counter.numval = 0;` 然后执行 `instructions[(int)(counter.numval++)].run(this)`——`counter` 用 `numval` 以可被逻辑指令写 `@counter`；`yield` 时不回退 counter（仅 `WaitI`/`StopI` 自己 `counter.numval--`）。
- `runLogicScript(code, maxInstructions, loop)`（`:73-95`）：进程内脚本（如处理器/Mod）用的独立 VM，默认 `maxInstructions = 100_000`。
- 关键指令：
  - `WaitI`（`:1231-1260`）：`value.num() <= 0` → `exec.yield=true; curTime=0;`（“yield without executing the wait again”）；`curTime >= value.num()` → `curTime=0`（继续下一条）；否则 `counter.numval--`（回到自身）+ `yield=true` + `curTime += Time.delta / 60f`（`Time.delta` 已为 60fps 帧数，除 60 转为秒）。
  - `StopI`（`:1261-1272`）：`counter--; yield=true; stop=true;`。
  - `EndI`（`:903-...`）：`stop=true` 结束本处理器脚本。
  - `RadarI`（`:727-830`）：`static float bestValue; static Unit best`（静态缓存，跨实例共享——只在单线程更新下安全）；`Interval timer`；建筑每 30 tick 重算一次（`timer.get(30f) || lastSourceBuild != base`），单位通过 `ai.checkTargetTimer(this)`（`LogicAI` 的 per-controller 计时器，`LogicAI.java`）；`LogicAI.transferDelay = 90f`、`logicControlTimeout = 600f`（`LogicAI.java:16-18`）。
  - `ControlI`（`:558-590`）：`LAccess.enabled` 时若 `p1.bool()` → `b.noSleep()`；否则 `b.lastDisabler = exec.build`（关闭即令建筑休眠，记录禁用者）；其余按 `type.isObj` 走 `b.control(...)` 重载。
  - `PrintI`（`:1051-1075`）：`exec.textBuffer.length() >= maxTextBuffer` 时截断（400 字符）。
- **`LogicBuild` 存档**（`LogicBlock.java:776-950`）：
  - `version() = 5`（`:776-778`）；
  - `write`：`compress(code, links)`（`DataOutputStream(DeflaterOutputStream)`：版本字节 1、`int bytelen`、code 字节、`int linkCount`、每链接 `writeUTF(name)` + `short x` + `short y`，`:143-170`）→ `write.i(compressed.length); write.b(compressed)`；
  - 变量：非 null 的对象变量逐个 `write.str(name)` + `TypeIO.writeObject(value)`；`@unit` 单列；再 `write.i(0)`（旧 memory 预留）；
  - `ipt`：privileged 写 `clamp(ipt,1,maxInstructionsPerTick)`；非 privileged 写 `ipt == instructionsPerTick ? 0 : clamp(ipt, 1, instructionsPerTick)`（短整型）；
  - `TypeIO.writeString(tag)` + `write.s(iconTag)`；
  - 等待状态：遍历 `instructions`，收集所有 `WaitI` 的 `curTime` 与下标，写 `short count` + 每项 `short index + float curTime`；
  - `write.f(accumulator)`。
  - `read`：`revision >= 1` 读压缩代码 `int len + bytes` 调 `readCompressed(bytes, false)`（若 `relative=true` 则链接坐标相对 `tileX/tileY`——用于蓝图/schematic 的相对坐标）；`revision == 0` 读旧 `code` 字符串 + 跳过 `short total` 个 int（旧链接）。随后读变量数组到临时 `names/values`（延迟到 `updateCode` 里赋值）、`memory`（`read.skip(memory*8)`）、`ipt`、`tag/iconTag`、Wait 状态，`accumulator`（revision >= 4）。读完后 `loadBlock = () -> updateCode(code, false, asm -> {...})`，由 `checkReadCode()` 在 `updateTile` 首行或 `afterReadAll` 执行（`:844-855, 857-950`）。
  - `pointConfig`（`:190-230`）校验 `maxCompressedLen`/`maxByteLen`/`maxLinks`，防止恶意蓝图压缩炸弹（`InflaterInputStream` 读长度的上限检查）。
- **解析/汇编**：`LAssembler`（`LAssembler.java:11-90`）：`assemble(text, privileged)` → `new LParser(text, privileged).parse()`；`LParser`（`LParser.java:12-165`）：`tokens = new String[16]` 静态复用（单线程）、`maxJumps = 500`（`:13, 160-161`）、`opNameChanges` 历史操作码改名表（`:14`）；`LStatements` 54 条 `@RegisterStatement` 语句类，`LogicIO.read` 按 `tokens[0]` 重建对象（§5.6）。
- **网络/客户端**：`LogicBlock` 无 `sync = true`；`LExecutor` 中世界修改类指令在客户端直接 return（`if(net.client()) return;` 位于 `LExecutor.java:1586, 1633, 1767, 2024, 2174`），而 `GlobalVars` 提供 `@server`/`@client` 常量（`GlobalVars.java:81-82, 210-211`）；`LExecutor` 变量数组 `vars` 可被同步（字段注释“Non-constant variables used for network sync”），由 `LogicBlock` 的 `type`/`LogicAI` 控制路径在服务端权威执行（客户端看到的多为逻辑块 `code` 存档字段与方块状态，不是逐帧指令同步）。

---

<!-- CHUNK3 -->

