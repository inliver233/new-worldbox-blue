# 36-df-structures 深度调研报告：df-structures（矮人要塞底层数据结构逆向定义）

## 0. 元信息与仓库速览

- 项目 / 仓库：df-structures，来源 `https://github.com/DFHack/df-structures`
- 本地路径：`repos/36-df-structures`（本报告所有相对路径均相对该目录）
- commit：`0e507d949bb85b7a207b6f30d0933d5386d35d2e`（2026-12-16T12:08:11-06:00，合并 PR #920 `ab9rf/fix-ci-compare`）；本地为浅克隆（`git rev-list --count HEAD` = 1），无法统计历史提交数
- 规模：166 个文件（不含 `.git`），约 4.3 MB；其中 `df.*.xml` 共 129 个、65,398 行；`symbols.xml` 单个文件 549,083 字节；Perl 代码生成器 7 个 `.pl` + 5 个 `.pm`；XSLT 2 个；XSD 1 个（`data-definition.xsd`，30,368 字节）；Python 工具 3 个；Shell 脚本 3 个；文档 `README.md`、`SYNTAX.rst`（42,093 字节）、`changelog.txt`（36,459 字节）
- 许可证：仓库根目录没有 `LICENSE`/`COPYING` 文件，`README.md` 与 `SYNTAX.rst` 也未声明许可证 `[自述]`（`ls` 与全文检索均未命中）；使用/二次分发前需向上游确认，这是本仓库的重要合规不确定性
- 维护状态：活跃。最近提交为 2026-12-16；`symbols.xml` 中已包含 `v0.53.17` 的 Windows STEAM/ITCH/CLASSIC、Linux STEAM/CLASSIC 以及 `v0.53.16` Linux ITCH、`v0.50.01` macOS 符号表（`symbols.xml:126,1240,2354,3495,4624,5751,6893`）；`changelog.txt:24` 起记录了 `53.16-r2`、`53.16-r1`、`53.15-r3` 等版本条目；GitHub Actions 持续做 schema 校验、代码生成和类型尺寸比对（`.github/workflows/build.yml`、`check-type-sizes.yml`）
- 一句话定位：df-structures 是 DFHack（《矮人要塞》Dwarf Fortress 的内存修改/插件框架）所依赖的**游戏内存数据结构逆向定义的“唯一事实来源”**：它不实现游戏，而是用一套自描述的 XML 元语言按 C++ 字段顺序描述 DF 的 struct/class/enum/bitfield/vtable/全局变量，再由 Perl 脚本生成 C++ 头文件与反射元数据，并由 `symbols.xml` 提供不同版本/平台可执行文件的全局地址与虚表地址（`README.md:5-27`、`SYNTAX.rst:16-53`、`codegen.pl:43-163`）

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

早期 DFHack 使用 `Memory.xml`，逐条列出“全局变量绝对地址 + 结构体字段偏移”，类似 Dwarf Therapist 的 ini 文件。字段少时可行，但字段与对象一多，显式偏移表难维护、易错、低效；而且偏移表无法利用“字段相对顺序比绝对偏移更稳定”这一事实（`README.md:13-27`、`SYNTAX.rst:16-45`）。

df-structures 的设计目标可归纳为四点（均有文档/源码支撑）：

1. **用“字段顺序”而非“绝对偏移”描述布局**：XML 里按 C++ 声明顺序罗列字段，生成器自动累加偏移并生成 `sizeof`/对齐正确的 C++ 类型（`SYNTAX.rst:36-53`、`Common.pm:70-77` 明确禁止在普通字段上写 `offset`/`size`/`alignment`，只允许 `padding` 与少数特例）。
2. **零开销访问**：生成的头文件直接就是 C++ 结构体/类/联合体，插件访问 DF 内存与 DF 自身代码一样快，代价是 DF 版本一更新、布局变化就要重新编译 DFHack（`SYNTAX.rst:47-53`）。
3. **元数据可反射**：除了 C++ 类型定义，还生成字段元数据表（`FLD/SUBSTRUCT/POINTER/STL_VECTOR_PTR/...`）与 `type_identity_for<T>` 对象，供 DFHack 的 Lua 绑定、内存扫描/调试工具、DFHack 命令行与文档使用（`StructFields.pm:512-664`、`Common.pm:531-569`、`codegen.pl:142-162`）。
4. **版本化符号表**：数值性数据仅保留“全局对象绝对地址”和“虚表地址”，按游戏版本、OS、发行渠道（STEAM/ITCH/CLASSIC/LOCAL）分表存放，运行时按可执行文件 MD5 或 PE 时间戳匹配（`SYNTAX.rst:646-685`、`symbols.xml:122-126`、`.github/workflows/check-type-sizes.yml`）。

### 1.2 全模块覆盖表（顶层文件/目录/模块逐行）

说明：本仓库是“单一 XML 数据仓 + 一套生成器”，没有传统子包/目录分层；下表中的“模块”按顶层文件与逻辑子系统划分，覆盖全部顶层文件组，不遗漏大型模块。“精读”列区分“全文”（Read/sed 覆盖 100%）与“分段”（关键区段全文 + 全文件检索）。

| 模块 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|
| 代码生成主程序 | `codegen.pl` | 全文 | 通配读 `df.*.xml` → 2 遍 XSLT → 全局类型/全局对象登记 → 渲染 → 写 `.h`/`.inc`/`codegen.out.xml` + 清理陈旧文件 | 单一定义源生成 C++ + 元数据；增量写文件 |
| 生成器公共设施 | `Common.pm` | 全文 | 原语表、weak/strong 引用、头文件前向声明、匿名命名、字段表 `generate_field_table`、注释与 `since` 处理 | 弱引用解决循环依赖；字段元数据表 |
| 枚举生成 | `Enum.pm` | 全文 | 自增/显式值检查、`key_table`、`attr_table`、`enum-attr`/`item-attr` 属性表、复杂枚举 `ComplexData` | 枚举属性查找表 |
| 位域生成 | `Bitfield.pm` | 全文 | `union{whole; bits}`、`Shift`/`Mask` 枚举、`bitfield_item_info bits[bit_count]` | 位域元数据、按位读写 |
| 结构字段生成 | `StructFields.pm` | 全文 | 类型分派、容器映射、构造初值、字段元数据宏、`_identity` 注册、26 分片 | 容器→STL 映射；元数据驱动反射 |
| 结构/类生成 | `StructType.pm` | 全文 | `find/binsearch_index`、虚表继承合并、`df-linked-list`/`df-other-vectors`、custom methods、codegen-override | 用 `instance-vector`+`key-field` 自动生成按 ID 查找 |
| XSLT lowering | `lower-1.xslt`、`lower-2.xslt` | 全文 | 统一 `ld:field`/`ld:global-type`、展开 DF 专用容器、折叠 `ld:item`、非法字段终止 | 把“人写 XML”降为“机器 IR” |
| 模式校验 | `data-definition.xsd` | 分段 | 定义 TypeDef/Struct/Class/Enum/Bitfield/SymbolTable 结构 | schema 作为 CI 门禁 |
| 全局世界聚合 | `df.world.xml` | 全文 | `world` 聚合根：全部 handler、`map`、`raws`、`history`、`features`、`pathfinder`、`worldgen`、`cur_savegame`、`arena/dungeon` | 宏观对象图总入口；handler + instance-vector 模式 |
| 单位与人格 | `df.unit.xml`、`df.soul.xml`、`df.personality.xml`、`df.creaturebody.xml`、`df.skill_enum.xml` | 分段（关键区段全文） | `unit` 巨型多态对象；`soul` 承载属性/技能/人格；需求/情绪/记忆/思想；技能/属性成长衰变 | 慢变量+快变量分层；定长记忆环 |
| 物品与神器 | `df.item.xml`、`df.itemdef.xml` | 分段 | `item` 虚方法族 + 温度/重量缓存；`artifact_record` 独立档案；`itemdef` 定义 | 预计算属性缓存；神器“最后已知位置”模型 |
| 建筑与机器 | `df.building.xml`、`df.building_def.xml`、`df.machine.xml`、`df.abstract_building.xml` | 分段 | `building` 矩形/占用图/虚方法；建筑定义；机器。`building.xml` 达 178 KB | 占用图 + 建筑基类多态 |
| 地图与区域/环境 | `df.block.xml`、`df.region.xml`、`df.region_midmap.xml`、`df.region_weather.xml`、`df.world_construction.xml`、`df.flow.xml`、`df.event.xml`、`df.site.xml`、`df.regionpop.xml`、`df.wilderpop.xml` | 全文/分段（block、regionpop、wilderpop、region_weather、flow、world_construction、event 全文；region/site/region_midmap 分段） | 16×16 `map_block` 数组、列结构、世界瓦片 midmap 17×17、区域天气、世界建筑、流体对象池、事件监控器、地点与种群 | 分块 + 位压缩 + 流式加载 |
| 历史与宏观 | `df.history.xml`、`df.history_event.xml`、`df.history_figure.xml`、`df.history_collection.xml`、`df.entity.xml`、`df.civagreement.xml`、`df.agreement.xml`、`df.army.xml`、`df.army_controller.xml`、`df.squad.xml`、`df.formation.xml` | 分段（history、history_collection 全文；其余关键区段） | 世界历史、134 类事件子类、历史人物 profile 指针、事件集合、实体资源/外交、军队 | 多态事件 + 分类索引向量；瘦对象 + 可选 profile |
| 任务/活动/生产 | `df.job.xml`、`df.activity.xml`、`df.workquota.xml`、`df.storage.xml`、`df.hauling.xml` | 全文/分段（workquota、storage 全文） | `job` 链表节点 + `job_spec_flags` 重载联合 + 申请优先队列；`activity_event` 社交/训练系统；`manager_order` 周期订单与条件；搬运路线 | 职位发布-申请模型；条件链订单 |
| 引用体系 | `df.reference.xml` | 全文 | `specific_ref` 标记联合指针、`general_ref` 虚基类子类族、`cached_index` | 通用对象引用层与 O(1) 缓存查找 |
| 材料/生物 raws | `df.material.xml`、`df.creature.xml`、`df.creaturebody.xml`、`df.descriptor.xml`、`df.language.xml`、`df.art_image.xml`、`df.written_content.xml`、`df.musical_form.xml`、`df.poetic_form.xml`、`df.dance_form.xml`、`df.music.xml`、`df.sound.xml` | 分段/检索 | 材料热学/强度/颜色表、`creature_raw`/`caste_raw`、身体模板、语言/艺术/音乐形式 | 数据驱动定义持久化进 `world.raws` |
| 基础枚举/界面/引擎 | `df.d_basics.xml`（672 KB）、`df.d_interface.xml`（376 KB）、`df.g_src.*.xml`、`df.widgets.*.xml`、`df.game_v.xml`、`df.game_g.xml`、`df.d_init.xml`、`df.dfhack.xml`、`df.functions.xml` | 分段（game_v 全文；d_basics/d_interface 关键区段） | 瓦片/情绪/劳工等大枚举，UI 大结构，全局变量与 `*_next_id`，DFHack 专用类型与函数地址 | 全局时钟/`*_next_id`；UI 状态与模拟同图 |
| 符号表与逆向工具 | `symbols.xml`、`symbols_gen_*.sh`、`new-release.pl`、`match-ctors.pl`、`match-vtables.pl`、`make-dt.pl`、`list.pl` | 全文/分段 | 按版本/OS/渠道的全局与虚表地址；MD5/PE 时间戳匹配；符号抽取与虚表/构造匹配；生成 Dwarf Therapist ini | 版本化符号匹配；虚表规模校验 |
| CI 与类型尺寸工具 | `.github/workflows/*.yml`、`tools/*` | 全文 | schema 校验、codegen 零错、`list.pl` 一致性、PR 尺寸 diff 评论、与 DFHack 联编测试 | 布局变更自动告警 |
| 文档与规范 | `README.md`、`SYNTAX.rst`、`changelog.txt`、`defs.xml-empty`、`.pre-commit-config.yaml`、`CMakeLists.txt`、`tools/CMakeLists.txt` | 全文/分段 | XML 语法、Lisp 引用表达式、设计权衡、变更记录、格式约束 | 文档与 schema 同步演进 |

### 1.3 顶层目录/文件职责表

| 路径 | 职责 | 关键锚点 |
|---|---|---|
| `df.*.xml`（129 个） | 按主题拆分的结构定义：`df.world.xml`、`df.unit.xml`、`df.item.xml`、`df.building.xml`、`df.block.xml`、`df.region.xml`、`df.history*.xml`、`df.entity.xml`、`df.material.xml`、`df.creature.xml`、`df.reference.xml`、`df.job.xml`、`df.activity.xml`、`df.d_basics.xml`、`df.d_interface.xml`、`df.g_src.*.xml` 等 | `codegen.pl:43` 以 `df.*.xml` 通配读取 |
| `df.d_basics.xml`（672 KB）/`df.d_interface.xml`（376 KB） | 基础枚举/位域/小结构 与 UI 界面大结构；绝大多数 `tiletype`、`tile_designation`、`emotion_type`、`unit_labor` 都在 `df.d_basics.xml` | `df.d_basics.xml:10998`、`df.d_basics.xml:6146` |
| `df.dfhack.xml` | **非 DF 原生**、专为 DFHack 定义或存放“没有更好去处”的类型（如 `tile_bitmask`、`global_table_entry`、`skill_rating`） | `df.dfhack.xml:2,14,723` |
| `df.functions.xml` | 以 `global-object` 形式声明的 DF 函数地址（供 DFHack 调用） | `df.functions.xml:2-50` |
| `symbols.xml` | 版本/平台符号表：`global-address` 1149 条、`vtable-address` 5605 条、10 个 `symbol-table` | `symbols.xml:122,126,311,3495,6893` |
| `codegen.pl` + `*.pm` | 代码生成主程序与模块：`Common.pm`、`Enum.pm`、`Bitfield.pm`、`StructFields.pm`、`StructType.pm` | `codegen.pl:15-23` |
| `lower-1.xslt`、`lower-2.xslt` | 两遍 XSLT “lowering”：把人类友好的 XML 规范化为机器友好的 `ld:*` 树，并把容器元素折叠为统一的 `ld:item` | `codegen.pl:38-50`、`lower-2.xslt:20-28` |
| `data-definition.xsd` | XML Schema，CI 用 `xmllint --schema` 校验所有 `df.*.xml` 与 `symbols.xml` | `.github/workflows/build.yml:19-23`、`data-definition.xsd:17-76` |
| `tools/` | 类型尺寸转储/比对工具（C++ 模板 + Python 脚本），用于 PR 中对比改动前后每个类型的 `sizeof` | `tools/CMakeLists.txt:1-40`、`tools/compare-sizes.py` |
| `make-dt.pl`、`match-ctors.pl`、`match-vtables.pl`、`new-release.pl`、`list.pl` | 周边逆向/发布脚本：生成 Dwarf Therapist 的 ini、匹配构造函数/虚表、新版本发布时计算 MD5/时间戳、列出生成文件清单 | `make-dt.pl:1-90`、`match-vtables.pl:1-40`、`new-release.pl:1-80`、`list.pl` |
| `symbols_gen_{common,linux,windows}.sh` | 新版本符号抽取流水线：调用 df_misc 的 `dump_df_globals.rb`/`scan_vtable.rb`（Ruby+metasm）生成符号表 | `symbols_gen_windows.sh:35-60` |
| `.github/workflows/` | CI：schema 校验、`codegen.pl` 无错、`list.pl` 输出与生成目录一致、调用 DFHack 工作流编译测试、PR 类型尺寸差异评论 | `.github/workflows/build.yml`、`check-type-sizes.yml` |
| `README.md`、`SYNTAX.rst`、`changelog.txt` | 定位说明、XML 语法权威文档（含 Lisp 工具集成与引用表达式）、仓库级变更日志 | `SYNTAX.rst:56-73`、`changelog.txt:24-60` |

### 1.3 模块依赖方向与入口

生成流水线是单向的（`codegen.pl:27-163`）：

```
df.*.xml ──XML::LibXML解析──► lower-1.xslt ──► lower-2.xslt ──► ld:* 规范化树
                                                                │
                 ┌──────────────────────────────────────────────┼──────────────────────────────┐
                 ▼                                              ▼                              ▼
        add_type_to_hash / add_global_to_hash        preprocess_struct_type       render_{enum,bitfield,struct}_type
        （类型/全局登记 + 重名检查）                  （记录含 class 字段的反向引用） （生成 C++ 头文件文本）
                 │                                              │                              │
                 └──────────────────────► render_field_metadata（字段元数据表）◄──────────────┘
                                                                │
                                                                ▼
                     $output_dir/*.h（每个全局类型一个头文件）
                     static.inc / static.enums.inc / static.ctors.inc / static.fields*.inc（26+ 分片）
                     global_objects.h、codegen.out.xml
```

- 入口：`codegen.pl`，参数为输入目录、输出目录、主命名空间（默认 `df`）（`codegen.pl:27-31`）。
- 依赖方向：`codegen.pl → Common/Enum/Bitfield/StructFields/StructType`；`StructType → StructFields → Enum/Bitfield → Common`（各 `.pm` 顶部的 `use` 语句，如 `StructFields.pm:25-29`、`StructType.pm:21-24`）。所有类型先全局收集再二次遍历，因此支持跨文件、循环引用（`codegen.pl:43-54,70-105`；`Common.pm:221-244` 的 weak/strong refs 机制：弱引用只生成前向声明，强引用才 `#include`，`Common.pm:329-343`）。
- 入口之外的辅助入口：`list.pl`（列出将生成的 `.h`/`.inc` 文件名，供构建系统使用，`list.pl:8-41`）；`new-release.pl`（版本发布）、`symbols_gen_*.sh`（符号更新）、`make-dt.pl`（外部工具数据）。

### 1.4 一次典型运行的数据流

以生成 `unit` 类为例：

1. `codegen.pl` 解析 `df.unit.xml`，经两遍 XSLT 把 `<class-type type-name='unit'>` 转成 `<ld:global-type ld:meta='class-type'>`，内部每个 `<int32_t>`、`<stl-vector>` 等被折成 `<ld:field ld:meta=...>`，容器子元素折成 `<ld:item>`（`lower-1.xslt:51-58`、`lower-2.xslt:56-79`）。
2. 预处理器 `preprocess_struct_type` 扫描字段，若某字段类型是 `class-type`，记录反向引用，稍后生成 `friend struct ...`（`StructType.pm:194-209,330-335`）。
3. 渲染阶段为 `unit` 生成 `unit.h`：结构体/类字段按顺序展开，枚举/位域/嵌套结构就地定义，弱引用类型在前向声明（`StructFields.pm:272-385`、`Common.pm:298-350`）。
4. `emit_struct_fields` 同时收集字段元数据，生成 `static const struct_field_info unit_fields[]`，并生成 `const type_identity_for<df::unit> df::unit::_identity(...)`，把 `sizeof`、分配器、父类型、字段表注册进 DFHack 的运行时类型系统（`StructFields.pm:667-793`、`Common.pm:531-569`）。
5. 对 `unit` 的 `instance-vector='$global.world.units.all'` 与 `key-field='id'`，生成 `get_vector()`、`find(id)`、`binsearch_index(...)` 静态方法（`StructType.pm:43-102`）。
6. 对虚方法表，按继承链合并父类 vmethod 并生成对应虚函数声明（`StructType.pm:104-192`）。最终写出头文件与 `static*.inc`（`codegen.pl:200-253`）。

### 1.5 端到端调用链 A：从 XML 定义到运行时按 ID 查找（工具链链路）

以下每一步都有源码锚点；这是“元数据驱动生成体系”的核心闭环：

1. **输入**：`df.unit.xml:2606-2607` 声明 `<class-type type-name='unit' key-field='id' instance-vector='$global.world.units.all'>`。
2. **规范化**：`codegen.pl:43-50` 用 `bsd_glob "$input_dir/df.*.xml"` 读入并依次应用 `lower-1.xslt`、`lower-2.xslt`；`lower-1.xslt:51-58` 把 `class-type` 改写成 `ld:global-type ld:meta='class-type'` 并给字段打 `ld:level`；`lower-2.xslt:56-79` 把容器子元素折成 `ld:item`，`df.unit.xml` 中 `inventory` 的 `<pointer type-name='unit_inventory_item'>` 会变成 `ld:item`。
3. **登记与预处理**：`Common.pm:96-108` 把类型放入 `%types`、`%type_files` 并检查重名；`StructType.pm:194-209` 记录“哪些类型含有 class-type 字段”的反向引用，将来生成 `friend struct`。
4. **类型渲染**：`codegen.pl:87-105` 回调 `render_struct_type`（`StructType.pm:211-347`）；`emit_struct_fields`（`StructFields.pm:667-793`）按字段顺序生成 `unit` 的每个成员；`emit_find_instance`（`StructType.pm:43-102`）因存在 `key-field` 与 `instance-vector` 而生成 `binsearch_index(...)`、`get_vector()`、`find(id)`，其中 `find` 实现为 `return binsearch_in_vector(*vec_, id_);`（`StructType.pm:91-93`）。
5. **元数据注册**：`render_field_metadata`（`StructFields.pm:631-664`）在每个字段上生成 `FLD(...)` 条目，交给 `generate_field_table`（`Common.pm:531-569`）输出 `static const struct_field_info unit_fields[]`；`StructFields.pm:774-792` 输出 `const type_identity_for<df::unit> df::unit::_identity(sizeof(df::unit), &allocator_fn<df::unit>, <parent identity>, "unit", owns ..., unit_fields)`，把类型尺寸、分配器、父类型、字段表交给 DFHack 运行时反射。
6. **运行时寻址（DFHack 侧，非本仓库源码 `[归纳]`）**：`symbols.xml:126-` 按 PE 时间戳/MD5 选中的符号表提供 `global-address name='world' value='0x...'`（`symbols.xml:145` 的 `world` 项）与 `vtable-address`（`symbols.xml:311-313`）；`codegen.pl:109-163` 生成的 `df::global::world` 等全局指针由 `InitGlobals()` 填充（`codegen.pl:142-162`）；DFHack 工具再经 `df::unit::find(id)` 在 `world->units.all` 中二分查找 `unit*`，拿 `unit->id` 等字段即直接读取 DF 进程内存。整个链路无序列化、无查表解析，只有一次指针解引用。
7. **输出与清理**：`codegen.pl:200-253` 只有内容变化才重写文件（`replace_file`，`codegen.pl:166-179`），并把“上次存在但本次未生成”的旧头文件删除（`codegen.pl:248-253`）；`codegen.pl:237-246` 写出 `codegen.out.xml` 便于 Make 判断新旧。`list.pl:16-41` 用同一套 XML 生成文件清单，CI 用它核对生成目录（`.github/workflows/build.yml:29-33`）。

### 1.6 端到端数据链 B：一条“战斗致伤→情绪/历史→渲染/存档”状态链（结构级）

仓库没有游戏逻辑代码，下面整条链是**基于字段、虚方法与注释命名的结构级归纳**，每一步均可用锚点核对 `[归纳]`：

- **输入/事件**：战斗动作数据 `unit_action_data_attack`（`df.unit.xml:949` 起，含 `unit_action_data_parry/block/dodge/recover` 等）由单位 `unit.actions`（`stl-vector<unit_action*>` + `next_action_id`，`df.unit.xml:2873-2874`）驱动；命中后进入 `unit.body.components.layer_cut_fraction/layer_dent_fraction/layer_effect_fraction` 等逐层伤害累计（`df.unit.xml:2806-2811`，注释给出 0–10000 / 0–1000000000 量程）并产生 `unit_wound`（`df.unit.xml:2089-2112`，含 `parts`（`unit_wound_layerst` 向量）、`attacker_unit_id/attacker_hist_figure_id/syndrome_id`）；`unit_wound_layerst`（`df.unit.xml:1972-2026`）逐层记录 `contact_area`（`df.unit.xml:1983`，注释“Body parts and non-weapon items have contact=(size/10)^(2/3)”）、`strain`（`df.unit.xml:1989`，“skin/muscle/fat around 50000, bone 100-113”）、`bleeding/pain/nausea/dizziness/paralysis/numbness/swelling/impaired`（`df.unit.xml:2002-2011`）、`cur_penetration_perc`（`df.unit.xml:2020`）；`unit.body.wounds` 向量与 `wound_next_id`，`df.unit.xml:2814-2815`）。
- **状态变更（健康/身体）**：`body_part_status` 位域（`on_fire/missing/organ_loss/organ_damage/muscle_loss/bone_loss/skin_damage/motor_nerve_severed/sensory_nerve_severed/has_splint/has_bandage/has_plaster_cast/grime(3位)/…`，`df.unit.xml:1853-1882`）与 `unit.body.components.body_part_status` 并行向量（`df.unit.xml:2791-2792`）记录部位状态；`unit_flags3.compute_health`（`WOUND_CHECK_REQUIRED`，“causes the health structure to be created or updated”，`df.unit.xml:1413`）触发 `unit.health`（`unit_health_info*`，`df.unit.xml:3047`）的创建/刷新；`unit.counters.pain/nausea/dizziness`（`df.unit.xml:2897-2899`）汇总全局症状；`unit_health_info.body_part_flags` 按部位生成医疗需求位（`rq_diagnosis/rq_immobilize/rq_dressing/...`，`df.unit.xml:2211-2227,2246`）。
- **状态变更（情绪/思想/人格）**：`unit_personality.emotions` 的 `personality_moodst` 用 `thought: unit_thought_type` + `subthought` + `severity` 记录“因何产生何种 `emotion_type` 及强度/相对强度”（`df.personality.xml:1326-1337`）；`unit_flags3.injury_thought`（`DID_WOUND_THOUGHT_AND_NOT_WOUNDED_AGAIN`，`df.unit.xml:1452`）与 `unit.status.misc_traits`（`df.unit.xml:2957`）防止同一伤害反复触发思想；`unit_personality.stress/time_without_distress` 累加/衰减（`df.personality.xml:1503-1505`）；需求 `focus_level` 变化汇总到 `current_focus/undistracted_focus` 并可能置 `has_unmet_needs`（`df.personality.xml:1482-1485,1522-1523`）；短期/长期记忆写入 `personality_memory_handlerst.shortterm/longterm[8]`（`df.personality.xml:1462-1466`）。
- **宏观记录**：若当事人是历史人物，生成 `history_event_hist_figure_woundedst`（`df.history_event.xml:597` 起，带 `history_event_hist_figure_wounded_flag`，`df.history_event.xml:593`）；事件进入 `world.history.events`（`df.history.xml:236`），`history_event.categorize` 维护 `world_history.events_death` 索引（`df.history_event.xml:277-278`、`df.history.xml:237`），`add_to_classes` 在双方 `historical_entity.diplomacy` 中记录（`df.history_event.xml:289`）；`historical_figure.info->wounds`（`body_profilest`：`events` 向量 + `stl-bit-vector status` 表示缺失部位，`df.history_figure.xml:109-122`）与 `kills`（`historical_kills`，`df.history_figure.xml:41-57`）保留档案。
- **表现**：受伤/死亡单位的下一个渲染状态由 `unit.vmethod getCreatureTile/getCorpseTile/getGlowTile/getGlowTexture`（`df.unit.xml:3142-3145`）与 `map_block.tiletype/occupancy`（`df.block.xml:256-270`）等决定；`unit.enemy.undead`（`unit_active_animationst*`，`df.unit.xml:3055`）和 `wound_curse_info` 的 `display_tile/display_f/display_b/display_br/flash_tile/flash_f/flash_b/flash_br/flash_period`（`df.unit.xml:2052-2061`）以及单位级 `uwss_*` 系列字段（`df.unit.xml:2914-2923`）提供特殊显示。
- **存档/加载**：`world.save_version`（`df.world.xml:735`）标识存档版本；各多态对象通过虚方法 `write_file(file_compressorst*)/read_file(file_compressorst*, int32_t loadversion)` 读写（`history_event` 见 `df.history_event.xml:284-288`，`building` 见 `df.building.xml:490-494`，`general_ref` 见 `df.reference.xml:164-168`，`activity_event` 见 `df.activity.xml:119-123`）；加载后 `region_headerst.last_id` 的各 `max_*_id` 被用来把各 `*_next_id` 重置为“max+1”（`df.region.xml:489-527`，注释原文“when loading, DF sets *_next_id to these fields plus 1”），且 `world.cur_savegame.world_header` 持有 `shared_world_headerst`（`df.world.xml:740`）。

这张链路图说明：DF 的“战斗→健康→情绪→历史→界面→存档”不是通过消息总线解耦，而是**同一对象图上的直接字段写入 + 少量虚方法回调 + 显式索引维护**；优势是直白、可序列化，劣势是耦合面大、每个副作用都要手工维护一致性 `[归纳]`。

## 2. 核心模拟循环与时间调度

**不适用**：本仓库不包含可执行游戏逻辑，没有主循环、tick 函数或调度器，只有对 DF 内部数据布局的静态描述。但作为“数据模型”，它完整刻画了 DF 的时间/调度状态如何存储在内存中，值得单独摘录：

- **全局时刻**：`df.game_v.xml:56-64` 定义 `cur_year`（`year`）、`cur_year_tick`（`season_count`，即年内 tick 计数）、`cur_year_tick_advmode`（`precise_phase`）、`cur_season`、`cur_season_tick`（`season_timer`）；`df.game_v.xml:175` 的 `pause_state`（`paused`）是全局暂停位。`world.frame_counter` 注释为“每按一次 `.` 加 1”（`df.world.xml:719`），说明 DF 的帧推进与回合输入耦合。
- **分阶段/延迟处理标志**：`process_dig`（“Requests dig designations to be processed next frame”）、`process_jobs`（“Requests building jobs to be processed next frame”）（`df.game_v.xml:58-61`）是典型的“脏标记 + 下一帧处理”模式；`world.reindex_pathfinding`（`stale_levelmap`）注释为“forces map_block.passable to be recomputed”（`df.world.xml:717`）；`block_flags` 中 `update_temperature`、`update_liquid`、`update_liquid_twice`、`repath_on_freeze`、`repath_on_melt` 都是“到 10000 温度阈值才重算”的惰性更新触发位（`df.block.xml:4-11`）。
- **以“帧/百分之一天/季节”为单位的计时器**：`unit.status.recent_jobs` 注释“up to 50 locations where jobs were performed recently”（`df.unit.xml:2997-2998`）；`unit_demand.timeout_counter` 注释“counts once per 10 frames”（`df.unit.xml:1553`）；`job.completion_timer` 注释“-1 every time unit.counters.job_counter is below 0”（`df.job.xml:1737`）；`job.expire_timer` 注释“+1 per 50 ticks if no worker; del when 20”（`df.job.xml:1749`）；`item.stockpile_countdown` 注释“-1 per 50 frames”（`df.item.xml:475`）；`systemic` 事件如 `glowing_barrier.age` 注释“divide by 100800, add 1, then multiply by 20 to get number of demons to summon”（`df.event.xml:32`）；`unit_personality.time_without_distress` 注释“range 0-806400”（`df.personality.xml:1504`，806400=8×100800）。这些数字表明 DF 内部同时存在秒/半秒/帧/“每 10 帧”/“每 50 帧”/“每 100800 单位”等多档时钟 `[归纳]`。
- **优先级队列与堆**：`world.pathfinder.heap` 是 `open_list_binary_heapst`，内含固定 80,000 项的 `boundary_heap` 与 `heap_count`（`df.world.xml:183-194,723-733`）；`job_handler` 持有 `job_application_binary_heapst`（固定 2,000 项的优先队列，`df.job.xml:1792-1795,1797-1802`）；`world_data.open_list` 是 `open_list_binary_heap_2Dst`（`df.region.xml:860`）。这说明 DF 用**预分配定长堆/数组**而非动态容器来做高频寻路与任务申请调度 `[归纳]`。
- **RNG 状态**：`hash_rngst` 仅含 `splitmix64_state` 与 `s[2]` 两个 `uint64_t`（`df.d_basics.xml:2-6`）；`world.history_rng` 是独立的历史 RNG（`df.world.xml:699`），`game_g`/`game_v` 中另有 `hash_rng`/`play_rng`（`df.game_g.xml:11-12`）。可看出 RNG 按子系统隔离，利于可复现性 `[推断]`。

**关键时间/容量常量参数表（均有源码锚点）**

| 常量/参数 | 值 | 语义 | 锚点 |
|---|---|---|---|
| 地块分块尺寸 | 16×16 | `map_block.tiletype/designation/occupancy/...` 均为 `static-array[16][16]` | `df.block.xml:256-325` |
| 列高程数组 | 16×16，初值 100 | `map_block_column.elevation` | `df.block.xml:408-410` |
| 洞穴列链表 | 16×16 | `map_block_column.cave_columns` | `df.block.xml:396-400` |
| 寻路边界堆容量 | 80,000 | `open_list_binary_heapst.boundary_heap[80000]` | `df.world.xml:183-185` |
| 工作申请堆容量 | 2,000 | `job_application_binary_heapst.node[2000]` | `df.job.xml:1792-1795` |
| 单位上下文块 | 200 | `unit_context_block.context_unit[200]` | `df.unit.xml:3155-3158` |
| 单位分块大小 | 100 | `unit_chunk.units[100]`，`unit_chunk_memberst{items,unit}` | `df.unit_chunk.xml:3-13` |
| 单位区块切换阈值 | 100 | `historical_entity.save_file_id` 注释“changes once has 100 entries” | `df.entity.xml:1416-1417` |
| 情绪记忆容量 | 短期 8 + 长期 8 | `personality_memory_handlerst.shortterm/longterm[8]` | `df.personality.xml:1462-1466` |
| 默认身体/精神属性 | 初值 1000 / 上限 2000 | `unit_attribute.value/max_value` | `df.creaturebody.xml:2-8` |
| 需求 focus 满足峰值 | 400 | `personality_needst.focus_level` 注释“goes to 400 when unit satisfies need” | `df.personality.xml:1411` |
| 需求未满足阈值 | -999 | `personality_flag.has_unmet_needs` 注释 | `df.personality.xml:1484` |
| 无压力时长上限 | 806400 | `time_without_distress/eustress` 注释“range 0-806400”（=8×100800） | `df.personality.xml:1504-1505` |
| 一“时间块”单位 | 100800 | `glowing_barrier.age` 注释“divide by 100800, add 1, then multiply by 20…” | `df.event.xml:32` |
| 8 方向寻路代价 | 直 256 / 斜 362 | `map_block.path_cost` 注释 | `df.block.xml:276-281` |
| 边缘距离步进 | 每 10 格 +1 | `map_block.map_edge_distance` 注释 | `df.block.xml:294-299` |
| 世界距离查找表 | 53×53 | `world.map.distance_lookup[53][53]`（`int16_t`） | `df.world.xml:598-601` |
| 三角函数预计算 | approx 40 项；cos 181 项；hypot 11×11 | 1/40 圆 cos/sin×10、100×cos(角度)、平方和开方×100 | `df.world.xml:613-622` |
| 实体价值观表 | 64 项 | `historical_entity.resources.values[64]`（`index-enum='value_type'`） | `df.entity.xml:1570` |
| 历史事件集合分类 | 18 类 | `world_history.event_collections.other[18]` + `history_event_collection_type` 18 项 | `df.history.xml:246-248`、`df.history_collection.xml:2-22` |
| 历史杀敌同级事件上限 | 100 | `artistic_profile.top_related_heid[100]` | `df.history_figure.xml:100-102` |
| 地质层数 | 100 | `world_generatorst.geo_layers/placement_freq/placement_parent[100]` | `df.region.xml:887-889` |
| 区域块等级数 | 6 | `world_data.region_block[6]` 二维指针数组 | `df.region.xml:813-817` |
| 年度日程槽位 | 336 | `world_yearly_schedulest` 中 `deaths/pregnancies/births/grown_up/marriage_1/marriage_2` 各为 `static-array count='336'` 的 `stl-vector<int32_t>`（`nemesis_record` id） | `df.world.xml:455-474` |
| 天气单元尺寸 | 5×5 | `current_weather[5][5]`（`weather_type` 枚举） | `df.game_v.xml:48-54` |
| 雨/雪槽位 | 1280 / 256 | `cur_rain[1280]`、`cur_snow[256]` 的 `coord` 静态数组 | `df.game_v.xml:40-47` |
| 关系事件批次 | 1024 | `relationship_event` 五个平行 `static-array count='1024'` + `next_element`（注释“1024 for all vectors except the last one”） | `df.history.xml:166-174` |
| 世纪/事件演出槽位 | 20 / 15 / 23 | `site_religious_structure_batchst.rstruct[20]`、`flow_guide_* line[15]`、`object_loaderst.token_by_mod_id[23]` | `df.site.xml:282-285`、`df.flow.xml:72,87`、`df.world.xml:356-363` |
| 演出/竞赛 occasion 观测值 | 0–11 / 0–13 / 0–14 / 0–14；schedule 0–9 / 0–10 | `history_event_collection_performance/competition/procession/ceremony` 注释 | `df.history_collection.xml:256-286` |
| 单次世界生成“难度修正”等区间 | -16..315、-141..351、-100..125、-10..12 | `intrigue_corruption` 各 roll 字段注释 | `df.history.xml:64-77` |

从 `world_yearly_schedulest`（`df.world.xml:455-474`）可反推出 DF 的**年历调度器**：一年 336 个槽位（恰好 12 月×28 天 `[推断]`），`deaths/pregnancies/births/grown_up/marriage_1/marriage_2` 六类生命周期事件按“日”分桶存放 `nemesis_record` id 向量，世界推进时按当前日槽位批量处理，避免每年全量扫描所有历史人物。`region_weather.remaining_duration` 注释“ticks down 1 every 10 ticks”（`df.region_weather.xml:31`）、`cloud_x/y_movement` 注释“movement per 10 ticks”（`df.region_weather.xml:29-30`）又给出一个“每 10 tick 推进一次”的天气子步长；`cur_rain[1280]/cur_snow[256]` 则是全局降水单元数组（`df.game_v.xml:40-47`）。`jobvalue[job_type]`（`int32_t` 数组）与 `jobvalue_setter[job_type]`（`unit*` 数组）是全局“每种工作类型的价值/设置者”查表（`df.game_v.xml:21-26`），说明工作优先级并非纯个体决策，还有全局覆盖表 `[归纳]`。

对自研启示：DF 把“派发”做成显式全局布尔 + 分块脏位，把“队列”做成定长堆，把“计时”做成若干显式计数器；这些比泛化 ECS 调度器更朴素，但可预测、易序列化、易定点复现。

## 3. 世界生成与环境模拟

**不适用**：仓库不含生成算法实现（噪声、板块、侵蚀、水文代码均在 DF 二进制内）。可提取的是其**生成阶段枚举、生成状态字段与最终瓦片/区域数据模型**，这足以反推其生成管线与运行时环境模拟接口。

### 3.1 生成管线的阶段建模

- `world.worldgen_status` 的类型 `world_generatorst`（`df.region.xml:863-`）直接以栈式阶段枚举记录世界生成进度：`Initializing → PreparingElevation → SettingTemperature → RunningRivers → FormingLakesAndMinerals → GrowingVegetation → VerifyingTerrain → ImportingWildlife → RecountingLegends → Finalizing → Done`（`df.region.xml:864-877`），并记录 `num_rejects`、`skip_reject`/`reject_type`（按 `map_reject_type` 索引）、`new_dimx/new_dimy`、湖泊位置、`geo_layers[100]`、`placement_freq[100]`、`placement_parent[100]`（`df.region.xml:878-889`）；`prehistory_*` 布尔位记录洞穴、善恶、巨兽、洞穴文明等史前阶段是否完成（`df.region.xml:917-927`）；`last_seed`、`last_history_seed`、`last_name_seed`、`last_creature_seed` 把各子生成器种子分开保存（`df.region.xml:910-915`），并支持“拒绝并重抽”的循环 `[归纳]`。
- 宏历史生成在 `world.history` 中具有独立 RNG（`world.history_rng`，`df.world.xml:699`），并记录 `eras`（纪元）由 `era_determinerst` 根据存活种族/巨兽数量判定（`df.history.xml:191-231`）。

### 3.2 区域/世界尺度数据

- `world_data`（`df.region.xml:758-861`）是宏观世界状态：`world_width/world_height`、`moon_angle/moon_phase`、`flip_latitude/flip_longitude`、`incoming_temp[3]`、`front_count[3]`（`df.region.xml:770-778`）；`region_edge_datast`、`region_midmap_datast`、`world_construction_datast` 等子块（`df.region.xml:780-782`）；世界实体向量 `sites / resource_piles / resource_allotments / breeds / battlefields / region_weather / object_data / landmasses / regions / underground_regions / geo_biomes / mountain_peaks / rivers`（`df.region.xml:787-800`）；ID 分配器 `next_site_id / next_resource_pile_id / next_resource_allotment_id / next_breed_id / next_battlefield_id / next_region_weather_id`（`df.region.xml:763-768`）说明世界级对象采用**每类独立递增 ID**。
- 世界瓦片用 `region_map`（二维指针数组，元素 `region_map_entry`）、`variant_flag`（`dimx*dimy`）、`corner_variant_flag`（`(dimx+1)*(dimy+1)`）、`feature_map_seed`（`((dimx+15)>>4)*((dimy+15)>>4)`）表达（`df.region.xml:802-807`）；`feature_map` 注释极详细：按 16×16 世界瓦片分“feature shell”，shell 按焦点动态加载/卸载，非焦点 shell 访问会崩溃（`df.region.xml:823-842`）——这是典型的**分块流式加载 + 局部峰值内存**设计 `[归纳]`。
- `region_midmap.xml` 的 `world_region_details` 用 17×17 数组保存每个世界瓦片周围 9 邻域（外加一圈边界）的 `biome`、`elevation` 等（`df.region_midmap.xml:107-119`；`biome` 注释给出 3×3 方向编码与 `|=0x30 if fort` 的位复用）。`world_region_feature` 描述跨瓦片特征（河流/洞穴层）的走向、流量 `u_flow/d_flow/l_flow/r_flow`、最小/最大 z、`passage_density` 等（`df.region_midmap.xml:30-97`）。
- 中观地图（midmap）补充：`world_region_details` 除了 17×17 的 `biome`/`elevation`，还保存 16×16 的 `seed`（`uint32_t[16][16]`，`df.region_midmap.xml:121-123`）、边缘生物群系合并规则数组 `edges.split_x[16][17]`/`split_y[17][16]`（`local_edge_datast` 对）、四角/四边归属 `biome_corner[16][16]`、`biome_x[16][16]`、`biome_y[16][16]`（`df.region_midmap.xml:125-193`），并附带大段注释说明“每个 embark tile 边缘被拆成 4 角 + 4 直边，各自指定归属 4/2 个相邻瓦片中的哪一个；海洋/湖泊边可被山脉夺走；实际生物群系按边规格半随机插值；南/东边缘角需到下一个世界瓦片取数据；世界最南/最东的角使用固定回退规则”（`df.region_midmap.xml:126-167`）。跨瓦片河流用 `rivers_vertical.x_min/x_max/active/elevation[16][17]` 与 `rivers_horizontal.y_min/y_max/active/elevation[17][16]` 描述（`df.region_midmap.xml:200-229`）；`other_features[16][16]` 是 `midmap_square_flag` 位域（`construction/minor_site_footprint/river`，`df.region_midmap.xml:101-105,231-235`）；`features[16][16]` 是 `stl-vector<world_region_feature*>` 的网格（`df.region_midmap.xml:237-241`）；`loadarea_sx/sy/ex/ey` 记录当前加载窗口（`df.region_midmap.xml:268-271`），`midmap_place` 是键为 `int16_t[2]` 的 `std::map` 且注释“not saved”（`df.region_midmap.xml:273-278`）。`region_midmap_datast.region_details` 是 `stl-vector<world_region_details*>`（`df.region_midmap.xml:260-261`）。
- 天气：`region_weather`（`df.region_weather.xml:14-33`）只表示“邪恶天气”（注释“only evil weather, not the regular kind”），类型含 `CreepingGas/CreepingVapor/CreepingDust/FallingMaterial`（`df.region_weather.xml:6-12`），字段有 `mat_type/mat_index`（气体/雨滴材质）、`flags(announced)`、世界瓦片坐标 `region_x/region_y`、游戏内坐标 `world_in_game_x/y/z`（初值 -30000）、`cloud_x/y_movement`（-1/0/1，每 10 ticks 移动）、`remaining_duration`（每 10 ticks 减 1）、`region_id`（云为有效 region，雨为 -1）（`df.region_weather.xml:14-33`）。
- 流体与事件监控：`flow_info`（`df.flow.xml:26-36`）含 `type: flow_type`（Miasma/Steam/Mist/MaterialDust/MagmaMist/Smoke/Dragonfire/Fire/Web/MaterialGas/MaterialVapor/OceanWave/SeaFoam/ItemCloud，`df.flow.xml:2-18`）、`mat_type/mat_index`、`density`、`pos/dest`、`expanding(canspread)`、`flags(DEAD/FAST/CREEPING)`、`guide_id`；`flow_reuse_pool{reuse_idx, flags(active)}`（`df.flow.xml:42-45`）是“空闲链表头 + 复用”的池；`flow_guide` 多态类（`TrailingFlow` 与 `ItemCloud`，各带 `line[15]` 路径坐标，`df.flow.xml:47-88`）。`event_handlerst`（`df.event.xml:215-245`）集中保存所有世界级“事件监控器”：`glowing_barriers`（恶魔屏障）、`deep_vein_hollows`（地底空洞）、`divine_treasures`、`encased_horrors`、`cursed_tombs`、`engravings`、`vermin/vermin_colonies`、`dirty_waters`、`campfires`、`web_clusters`、`fires`、`ocean_wave_makers/ocean_waves`、`constructions`、`murky_pools`、`embark_features`，并有一整组 `temp_save_*` 向量，注释原文 `bay12: "THESE ARE USED DURING SITE SAVE/LOAD"`（`df.event.xml:234-244`）。`fire` 结构还给出火焰温度常量：`inner_temp_cur` 初值 10508、`outer_temp_cur` 初值 10000、`inner/outer_temp_max` 初值 10708（`df.event.xml:152-159`）；`ocean_wave.vis_duration` 注释“starts at 120 and randomly decrements”（`df.event.xml:182`）。
- 地表生态：`wilderpop`/`regionpop` 用 `world_population_type`（Animal、Vermin、ColonyInsect、Tree、Grass、Bush 等）表示世界级种群，`count_min/count_max/temp_num` 控制数量区间（`df.regionpop.xml:2-34`）；`local_population` 是上表中的局部实例，带 `quantity/quantity_max` 与 `wilderpop_flag`（`discovered/extinct/already_removed/need_offload`，`df.wilderpop.xml:2-30`）；`world_population_ref` 负责跨尺度定位（区域坐标/feature_idx/cave_id/site_id/population_idx，`df.regionpop.xml:36-64`）。

### 3.3 方块（map_block）的 16×16×N 瓦片模型

DF 地块以 `map_block` 为基本单元（`df.block.xml:228-326`），一个 `map_block` 固定覆盖 16×16 的水平面（`static-array count='16'` 嵌套 16，`df.block.xml:256-325`），垂直方向由 `z_count_block` 个 block 与 `map_block_column` 管理：

- `map_block` 头部：`flags`（`block_flags` 位域）、`block_events`（`stl-vector<block_square_event*>`，多态事件）、`block_burrows`（DF 风格侵入式链表）、`local_feature/global_feature/local_feature_sq/layer_depth`、`dsgn_check_cooldown`、`default_liquid`、`items`（地面物品 id 向量，`ref-target='item'`）、`flows`（流体信息指针）、`flow_pool`、`map_pos/region_pos`、`pool_id`（`df.block.xml:228-254`）。
- 每格平面数据（全部 16×16 静态数组，`df.block.xml:256-325`）：
  - `tiletype`（`uint16_t` 枚举，初值 `OpenSpace`）；
  - `designation`（`tile_designation` 位域，`uint32_t`）；
  - `occupancy`（`tile_occupancy` 位域，`uint32_t`）；
  - `fog_of_war`（冒险模式用 `uint8_t`）；
  - `path_cost`（`int32_t`，注释“flood; 256*cost for straight, 362*cost for diagonal”，即方形网格 256/362≈1.414 的八方向代价）；
  - `path_tag`（`uint16_t`，“flood; sync to path_distance; same value; inc per run; reset to 0 on wraparound”）；
  - `walkable`（`int32_t`，`0=非可行走`；“same nonzero at A and B = walkable from A to B”，即连通域/洪泛标记）；
  - `map_edge_distance`（`int16_t`，“1 at walkable map edge; then +1 per 10 tiles it seems; 0 in dug tunnels”）；
  - `temperature_1/temperature_2`（当前/常温 `uint16_t`，共 16×16）、`lighting`（`uint16_t`）、`liquid_flow`（`tile_liquid_flow` 位域，`uint16_t`）、`region_offset[9]`（`int8_t`）。
- `tile_designation`（`df.d_basics.xml:10998-11024`）在 32 位内压缩了：`flow_size`(3 位液体量)、`pile`、`dig`(3 位，复用为冒险模式视线/家具记忆/物品记忆)、`smooth`(2 位，复用为生物记忆/原始洞穴)、`hidden`、`geolayer_index`(4 位)、`light`、`subterranean`、`outside`、`biome`(4 位)、`liquid_type`(1 位，Water/Magma)、`water_table`、`rained`、`traffic`(2 位)、`flow_forbid`、`liquid_static`、`feature_local`、`feature_global`、`water_stagnant`、`water_salt`。注释里的“Adventure: …”表明同一组位在冒险模式被**按上下文复用**（`df.d_basics.xml:11001-11002`）。
- `tile_occupancy`（`df.d_basics.xml:11048-11077`）同样 32 位：`building`(3 位，`tile_building_occ` 0..7)、`unit`、`unit_grounded`、`item`、`edge_flow_in`（边缘格液体源）、`moss`、`arrow_color`(4 位，`DEBRIS`)、`arrow_variant`、`unhide_trigger`、`monster_lair`、`no_grow`、`forced_subterranean_constructions`、`subterranean_light_column`、`carve_track_north/south/east/west`、`spoor`、`eerie_light`、`dig_marked`、`dig_auto`、`heavy_aquifer`。
- `tile_liquid_flow`（`df.d_basics.xml:11090-11095`）用 16 位表达液体流动：`temp_flow_timer`(3 位，“set when water sloshes around, counts down to zero”)、`temp_dir`(3 位八方向)、`perm_flow_dir`(4 位含 `inactive/south/east/northeast/west/northwest/southeast/southwest/down/none/north`)、`sink_dist`(6 位)。同文件还给出 `tile_liquid`（Water/Magma）与 `tile_traffic`（Normal/Low/High/Restricted）枚举（`df.d_basics.xml:11036-11046`）。
- `tiletype` 枚举（`df.d_basics.xml:6146` 起）有多达 697 个成员，每个成员用 `<enum-attr>` 挂载 `caption/shape/material/variant/special/direction` 五种属性（`df.d_basics.xml:6146-6155` 及后续 `item-attr`），即把“瓦片渲染语义（形状、材质、变体、朝向）”直接编码成枚举查找表，而不是在运行时 switch `[归纳]`。这是全仓库最大的枚举之一，也是 Dwarf Fortress 瓦片表现层数据驱动的核心。
- `block_square_event` 及其子类（`df.block.xml:38-211`）用虚方法 + 子类表达块内“事件层”：矿物 `block_square_event_mineralst`（`inorganic_mat` 指向 `inorganic_raw` + 16×16 `tile_bitmask`）、冻结液体（16×16 `tiletype` + `liquid_type`）、材料溅射（16×16 `amount` + `mat_type/mat_index` 材料引用）、物品溅射、草（`plant_index` + 16×16 `amount`）、足迹 `spoor`（16×16 的 flag/type/id1/race/caste/age）、世界建筑、挖掘优先级（16×16 `int32_t priority`）。`block_square_event_grassst` 等类是 16×16 平面表，这是“按层覆盖瓦片属性”的典型做法。
- `map_block_column`（`df.block.xml:387-418`）保存列级信息：`sink_level`（“water at or above this level sinks into aquifer tiles”）、`beach_level`、`ground_level`、未挖掘字符 `unmined_glyphs`、`cave_columns`（16×16 个 `cave_column` 侵入式链表头）、`column_rectangles`（洞穴列矩形优化结构）、`elevation`（16×16 `int16_t` 绝对 z，初值 100）、`minimum_river_z`、`map_pos/region_pos`、`plants`（仅在每个 mid-level tile 的最左上列填充，`df.block.xml:417`）。
- 流体与温度：`world.flow_engine` 保存随机方向/索引、`block_idx`（`refers-to='$$._global.map.map_blocks[$]'`）与 `sink_checked` 路径（`df.world.xml:670-681`）；`flow_guide`/`flow_info`/`flow_reuse_pool` 定义在 `df.flow.xml`（`flow_type`、`flow_info:26-37`、`flow_reuse_pool:42-45`），`world.orphaned_flows` 保存无主 flow（`df.world.xml:721`）；`map_block.flows` 与 `flow_pool` 构成“对象池 + 列表”的流管理。温度既在 `map_block` 中逐格保存，也在 `item` 上缓存 `spec_heat/ignite_point/melting_point/...` 等预计算值（`df.item.xml:480-486`），材料表 `material.heat` 中则是定义值（`df.material.xml:772-780`）。

对自研 WorldBox-like 的直接映射：世界→区域→16×16 block→tile 的四级粒度、每格 32 位 designation/occupancy 位压缩、方形网格 256/362 代价、`walkable` 用同一非零值做连通标记、`path_tag` 用递增代次避免每次清空距离场——都是可低成本照搬的实现技巧。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：指针对象 + 全局容器 + ID 索引

DF 不使用 ECS，也几乎不使用值语义紧凑数组；它的风格是 **“堆上独立分配的多态对象 + 全局 `stl-vector<指针>` + 32 位全局 ID + 索引/缓存字段”**：

- `unit` 是 `class-type`，带虚表，声明 `key-field='id' instance-vector='$global.world.units.all'`（`df.unit.xml:2606-2607`）；`unit_handlerst` 有 `all`（全部）、`active`（“not sorted, entry 0 is adventurer”）、`other`（`units_other` 的 `df-other-vectors-type`，按 `units_other_id` 分桶）、`adv_unit`、`temp_save`（带 `has-bad-pointers='true'`）、`unit_context_block`（`df.unit.xml:3160-3180`）。`unit_context_block.context_unit` 是固定 200 个 `unit*` 的局部上下文缓存（`df.unit.xml:3155-3158`）。`unit_chunk` 把单位按 100 个一组分块存储（`df.unit_chunk.xml:3-13`），`worldgen.next_unit_chunk_id/offset` 为其分配器（`df.world.xml:691-694`），`historical_entity` 也记录了 `save_file_id/next_member_idx` 指向 chunk（`df.entity.xml:1416-1417,1436`）。这说明 DF 对**大量非活跃单位做分块/换出**（unit_chunk、`unit_handlerst.temp_save`），活跃单位放 `active` 向量 `[归纳]`。
- `item`（`df.item.xml:459-460`）与 `building`（`df.building.xml:323-324`）同样继承多态虚表并声明 `instance-vector='$global.world.items.all'`、`$global.world.buildings.all`；`find(id)` 通过 `binsearch_index(vec, &T::id, key)` 二分查找（`StructType.pm:59-69,87-97`）。
- 跨引用有两种：**按 ID 的软引用**（`int32_t` + `ref-target='some_type'`）和**按索引的向量引用**（`int32_t` + `refers-to='$global.world.xxx[$]'` 或 `index-refers-to`）。ID 字段广泛存在：`unit.id`（`global_id`）、`unit.civ_id ref-target='historical_entity'`、`unit.hist_figure_id ref-target='historical_figure'`、`unit.inventory` 指向 `item*`（`df.unit.xml:2655,2663,3001,2752`）；`job.id`、`building.id`、`artifact_record.id`、`world_site.id`、`historical_figure.id`、`historical_entity.id` 无一例外。
- 引用还分“通用引用/特定引用”集合：`unit`、`item`、`building`、`job` 等都有 `specific_refs`（`stl-vector<specific_ref*>`）与 `general_refs`（`stl-vector<general_ref*>`）（`df.unit.xml:2679-2680`、`df.item.xml:469-470`、`df.building.xml:354-355`、`df.job.xml:1757-1758`）。`specific_ref` 由 `specific_ref_type` + 一个带 `union-tag-attr='union_field'` 的标记联合组成，联合成员是 `unit*/activity_info*/effect_info*/job*/historical_figure*/historical_entity*` 等原始指针（`df.reference.xml:2-81`）；`general_ref` 是抽象的 `class-type` 虚基类，子类按“指向哪种对象”拆分，如 `general_ref_unit`（`unit_id` + `cached_index`，注释“lookup optimization, tries before binary search”，`df.reference.xml:368-372`）、`general_ref_item`（同理，`df.reference.xml:422-426`）、`general_ref_artifact`、`general_ref_site`、`general_ref_entity` 等几十个子类（`df.reference.xml:161-484`）。这是 DF 实现“任意对象可以指向任意对象、且能从被指对象反查引用者”的通用关系层，代价是虚表 + 堆分配 + 多一层间接 `[归纳]`。

### 4.2 单位（unit）的身体、属性、技能、情绪、需求与职业

`unit` 本体在 `df.unit.xml:2606-3153`，字段极多，按主题分块（多数用匿名 `compound name='xxx'> not a compound` 分组，仅做命名空间）：

- 身份与位置：`name`（`language_name`）、`custom_profession`、`profession/profession2`（`int16_t` 枚举，初值 `STANDARD`）、`race`（`ref-target='creature_raw'`）、`pos`、`idle_area/idle_area_threshold/idle_area_type`、`follow_distance`、`path`（目标坐标、`unit_path_goal`、`coord_path`）（`df.unit.xml:2608-2643`）。
- 状态位：4 个 32 位位域 `flags1..flags4`（`df.unit.xml:2645-2648`）。`unit_flags1`（`df.unit.xml:1319-1362`）含 `move_state`、`inactive`（“Set for dead units and incoming/leaving critters…”）、`has_mood`、`had_mood`、`marauder`、`drowning`、`merchant`、`left`、`rider`、`incoming`、`diplomat`、`can_swap`、`on_ground`、`projectile`、`active_invader`、`hidden_in_ambush`、`coward`、`caged`、`tame`、`chained`、`important_historical_figure` 等 30 个命名位 + 2 个 UNUSED；`unit_flags2` 含 `swimming`、`sparring`、`calculated_nerves/bodyparts/insulation/inventory`、“must cleanup/forget” 系列、`visitor`、`vision_good/damaged/missing`、`breathing_good/problem` 等 32 位（`df.unit.xml:1364-1407`）；`unit_flags3` 含 `compute_health`（“causes the health structure to be created or updated”）、`wait_until_reveal`（`FROZEN_IN_TIME`）、`ghostly`、`diving`、`emotionally_overloaded` 等（`df.unit.xml:1409-1454`）；`unit_flags4` 含 `counts_as_great_beast`、`counts_as_animal`、`might_be_holding_artifact`、`only_do_assigned_jobs`、`mood_succeeded`、`path_failed_recently` 等（`df.unit.xml:1456-1481`）。这些标志同时承担**AI 状态机位 + 脏缓存位 + 模式判定**三重角色 `[归纳]`。
- 社会身份与关系：`caste`（`ref-target='caste_raw' aux-value='$$.race'`，即用 `race` 协助解析 caste）、`sex`、`civ_id`、`population_id`、`breed_id`、`cultural_identity`、`hist_figure_id`、`hist_figure_id2`、`relationship_ids[9]`（按 `unit_relationship_type` 索引，类型含 PetOwner/Spouse/Mother/Father/LastAttacker/GroupLeader/Lover/Sibling/Child/Friend/Grudge/Worship/Comrade/Master/Apprentice/…，`df.unit.xml:1571-1620,2731`）、`military`（`squad_infost`）、`uniform`、`occupations`、`burrows`（`df.unit.xml:2652-2689,2748,3119-3124`）。
- 技能与属性：`unit_soul.skills` 是 `stl-vector<unit_skill*>`（`df.soul.xml:66`）；`unit_skill` 含 `id: job_skill`、`rating: skill_rating`、`experience`、`unused_counter`、`rusty`、`rust_counter`、`demotion_counter`、`natural_skill_lvl`（`df.unit.xml:1557-1569`）。技能有“经验→等级、久不用生锈、rust/demotion 多级计数器、自然下限”的完整衰变链。身体属性 `physical_attrs` 是按 `physical_attribute_type`（STRENGTH、AGILITY、TOUGHNESS、ENDURANCE、RECUPERATION、DISEASE_RESISTANCE，6 项）索引的 `unit_attribute` 数组（`df.unit.xml:2823`、`df.d_basics.xml:11138-11145`），精神属性在 `unit_soul.mental_attrs` 按 13 项 `mental_attribute_type` 索引（`df.soul.xml:64`、`df.d_basics.xml:11122-11136`）。`unit_attribute` 有 8 个 `int32_t`：`value(初值1000)/max_value(初值2000)/improve_counter/unused_counter/soft_demotion/rust_counter/demotion_counter`（`df.creaturebody.xml:2-15`），与 `unit_skill` 同构：都是“当前值 + 成长计数器 + 衰变计数器”的慢变量系统 `[归纳]`。
- 思想、情绪、需求、人格：`unit_soul` 拥有 `name/race/sex/caste/birth_year/…/mental_attrs/skills/preferences/personality/performance_skills`（`df.soul.xml:39-72`），`unit.status.souls` 可容纳多个 soul（`df.unit.xml:2971-2972`）。`unit_personality`（`df.personality.xml:1487-1526`）包含 `values`、`ethics`、`emotions`（`personality_moodst` 向量）、`dreams`（`personality_goalst` 向量）、`preferences`、`traits[personality_facet_type]`、`mannerism`、`habit`、`stress`、`time_without_distress`（0–806400）、`time_without_eustress`、`likes_outdoors`、`combat_hardened`、`needs`（`personality_needst` 向量）、`memories`（`personality_memory_handlerst`）、`temptation_greed/lust/power/anger`（0–100）、`current_focus/undistracted_focus`、`debug`。
  - 情绪：`personality_moodst` = `{type: emotion_type, strength, relative_strength, thought: unit_thought_type, subthought, severity, flags, next_overcome_timer, year, year_tick}`（`df.personality.xml:1326-1337`）；`emotion_type` 有 170 个成员（`AGONY`、`ALARM`、`AMAZEMENT`…），每个成员挂 `color/divider` 属性（`df.d_basics.xml:685-729`），即情绪强度计算参数直接存在枚举属性表里。
  - 思想：`unit_thought_type`（`circumstance_type`）有 282 个成员（`df.personality.xml:119`），把“发生了什么类型的事”枚举化；`personality_moodst` 用 `thought/subthought/severity` 记录触发源。
  - 需求：`need_type` 30 项（Socialize、DrinkAlcohol、PrayOrMeditate、StayOccupied、BeCreative、Excitement、LearnSomething、BeWithFamily、CraftObject、MartialTraining、PracticeSkill、Wander、AdmireArt 等，`df.personality.xml:1374-1406`）；`personality_needst` = `{id, deity_id, focus_level("goes to 400 when unit satisfies need"), need_level("how fast focus_level decreases when it below 0")}`（`df.personality.xml:1408-1413`），而 `unit_personality.current_focus/undistracted_focus` 是需求的加权汇总，`personality_flag.has_unmet_needs` 在任一 need 的 `focus_level < -999` 时置位（`df.personality.xml:1482-1485,1510-1511,1522-1523`）。这是全仓库里最清晰的“效用驱动 AI 输入侧”数据模型：需求值是慢变量，情绪是快变量，思想事件是触发器 `[归纳]`。
  - 记忆：`personality_memory_handlerst` = 8 条短期记忆数组 + 8 条长期记忆数组 + `core_memories` 向量（`df.personality.xml:1462-1466`），每条 `unit_emotion_memory` 记录 `type/strength/relative_strength/thought/subthought/severity/flags/year/year_tick/created_year/created_tick`（`df.personality.xml:1438-1450`）；`personality_core_memoryst` 额外记录 `changed_facet/facet_old/facet_new/changed_value/value_old/value_new`（`df.personality.xml:1452-1460`）。可见“固定小容量短期/长期环 + 变长核心记忆”的分层记忆设计 `[归纳]`。
- 身体与健康：`unit.body.components` 用与 caste 身体模板**等长并行向量**存储逐部位状态：`body_part_status`（`index-refers-to=$$._global._upglobal.caste.ref-target.body_info.body_parts[$]`）、`numbered_masks`（“1 bit per instance of a numbered body part”）、`nonsolid_remaining`、`layer_status`、`layer_wound_area`、`layer_cut_fraction/layer_dent_fraction/layer_effect_fraction`（0–10000 / 0–1000000000）（`df.unit.xml:2789-2812`）；`wounds`、`systemic_wound_id`、`body_plan`、`weapon_bp`、`size_info`（`size_cur/size_base/area_cur(注释 size_cur^0.666)/length_cur((size_cur*10000)^0.333)` 等预计算尺寸）、`blood_max/blood_count`、`infection_level`、`spatters`（`df.unit.xml:2814-2841`）；`appearance` 中保存按 caste 模板索引的各类修饰值、`genes`（`unit_genes`）、`colors`（`df.unit.xml:2843-2871`）；`health` 指针指向 `unit_health_info`（`unit_id`、`body_part_flags`、`splint/cloth/thread/crutch` 计时器、`op_history`、`syndrome_diagnosis`，`df.unit.xml:2242-2262,3047`）。`unit.actions` 是 `stl-vector<unit_action*>` + `next_action_id`（`df.unit.xml:2873-2874`），攻击/移动/说话/摔跤等动作各有 `unit_action_data_*` 子类型（`df.unit.xml:236-1120` 附近）。
- 生理与情绪计数器：`unit.counters`（`job_counter/swap_counter/winded/stunned/unconscious/suffocation/webbed/pain/nausea/dizziness/…`，`df.unit.xml:2876-2900`）、`counters2`（`paralysis/numbness/fever/exhaustion/hunger_timer/thirst_timer/sleepiness_timer/stomach_content/stomach_food/vomit_timeout/stored_fat`，`df.unit.xml:2939-2954`）、`status`（`misc_traits`、`eat_history`、`demand_timeout`、`attacker_ids/cntdn`、`souls`、`demands`、`labors`（按 `unit_labor` 索引的 bool 数组，95 项，`df.d_basics.xml:11147` 起）、`wrestle_items`、`observed_traps`、`complaints/parleys/requests/coin_debts/commands`、`recent_job_area/recent_jobs`，`df.unit.xml:2956-2999`）。
- 职业与工作：`unit_labor`（`profession_type`）95 项，带 `caption/category` 枚举属性（`df.d_basics.xml:11147` 起）；`profession` 136 项（`df.d_basics.xml:5031`）；`world.profession_skills` 按 `profession` 索引，保存该职业的主/次 `job_skill` 向量（`df.world.xml:604-611`），是“职业→技能”的静态查表。`unit.status.labors` 表示该单位允许的劳工，`unit.job.current_job` 指向 `job*`（`df.unit.xml:2782`），`job` 再通过 `job_items`（`job_reqst`）描述所需物品。

### 4.3 任务（job）、活动（activity）与工作队列

- `job`（`df.job.xml:1726-1773`）：`id`、`list_link`（侵入式链表节点，`df-linked-list-type job_list_link item-type='job'`，`df.job.xml:1725`）、`posting_index`（指向 `world.job_postings`，`since='v0.40.20'`）、`job_type`（`job_type` 枚举 259 项，行 71–1459）、`job_subtype`（手术专用）、`pos`、`completion_timer/maxdur`、`flags`（`job_flags`）、`mat_type/mat_index`、`item_type/item_subtype`、`specflag`（`job_spec_flags` 标记联合，按 job 类型重载同一 32 位字段，`df.job.xml:1690-1707`）、`specdata`（`job_spec_data` 联合：`hist_figure_id/race/improvement/dye_*`，`df.job.xml:1710-1715`）、`material_category`、`reaction_name`、`expire_timer`、`recheck_cntdn`、`aux_id`、`items`（`job_item_ref*`）、`specific_refs/general_refs`、`job_items`（`job_reqst`）、`guide_path/cur_path_index`、`spec_loc`、`art_spec`、`order_id`（指向 `manager_order`）。
- `job_handler`（`df.job.xml:1797-1806`）：`list` 是 DF 风格的侵入式双向链表 `df-linked-list`（`job_list_link`）；`postings` 是 `stl-vector<job_postingst*>`，注释“entries never removed”；`job_application_heap` 是固定容量 2000 的 `job_application_binary_heapst`（`job_applicationst{applicant: unit*, posting_index, value}`），注释“this appears to be a priority queue of some sort”。`job_postingst` 含 `idx`、`job*`（“bad if dead flag is set”）、`flags(dead)`、`rough_number_of_applications`（“not saved”）（`df.job.xml:1775-1795`）。这是“职位发布—申请—按价值竞争”的市场式劳动分配数据模型 `[归纳]`。
- `manager_order`（`df.workquota.xml:64-101`）：周期性生产订单，含 `job_type/item_type/item_subtype/reaction_name/mat_type/mat_index/specflag/specdata/material_category/art_spec`，以及 `amount_left/amount_total`、`status(validated/active)`、`frequency`（OneTime/Daily/Monthly/Seasonally/Yearly，`df.workquota.xml:50-57`）、`finished_year/finished_year_tick`、`workshop_id`、`max_workshops`、`item_conditions`/`order_conditions`。`workquota_handlerst` 用 `all` 向量 + `next_workquota_id`（`df.workquota.xml:103-107`）。
- `activity`/`activity_event`（`df.activity.xml`）是 v0.40+ 引入的社交/教学/表演/研究系统：`activity_event` 类有 `event_id`、`activity_id`（`ref-target='activity_entry'`）、`parent_event_id`、`flags`、`item` 与 `building` 引用向量、`find-instance` 代码助手（`df.activity.xml:101-183`）；`activity_event_type` 26 项（TrainingSession、CombatTraining、SkillDemonstration、IndividualSkillDrill、Sparring、Conversation、Conflict、Prayer、Socialize、Worship、Performance、Research、PonderTopic、DiscussTopic、Read、Write、TeachTopic、Play、Encounter、StoreObject 等，`df.activity.xml:65-99`），子类如 `activity_event_training_sessionst`、`activity_event_combat_trainingst` 等按类型扩展。
- 群体/军事/宏观行动：`squad`、`army`（`army` 结构含 `army_popst`、`army_nemesisst`、`army_handlerst`，`df.army.xml:15-109`）、`army_controller`、`army_tracking_info`、`formation`；`world.armies/army_controllers/army_tracking_info`（`df.world.xml:550-552`）。`historical_figure` 的 `histfig_entity_link`/`histfig_site_link`/`histfig_hf_link` 记录历史人物与实体、地点、他人的关系（`df.history_figure.xml:1068-1070,813-900`）。
- 寻路与空间索引：`map_block.path_cost/path_tag/walkable/map_edge_distance`（`df.block.xml:276-299`）是格级寻路缓存；`open_list_binary_heapst`（80,000 项）是 A* 开放列表（`df.world.xml:174-194`）；`world.pathfinder` 保存 `pathstart/pathclear/direction_start/direction_clear/next_levelmap`（`df.world.xml:723-733`）；`region_block`、`coord_path`、`sme_pathing_data`（`df.region.xml:819`）构成跨尺度路径。没有看到四叉树/哈希网格类结构，空间索引主要靠 16×16 分块 + 洪泛标记 `[归纳]`。

- 宏观军队的“抽象单位”：`army`（`df.army.xml:54-96`）保存坐标/上一坐标、`travel_count`（注释“1, 2, 5, 10, 15, 20, 21 seen”）、`wait_count`、`watch_time`、`members`（`stl-vector<army_nemesisst*>`）、`squads`（`stl-vector<army_popst*>`，每项 `count + entity_pop_specifierst`）、`tracking_rating/sneak_rating/travel_rate`（`travel_rate` 注释“16 only value seen”）、`controller_id/controller*`、`flags`、路径向量 `block_path_x/y`（“path in map_block coordinates. Seems to be the near term”）与 `path_x/y`（“path in world coordinates. Seems to be the extension beyond those laid out in block_path_x/y”）、`current_army_tracking_info_id`、嗅觉/视觉感知参数（`min_smell_trigger/max_odor_level/max_low_light_vision`，注释“1000 if undead are present”）、`sense_creature_classes/creature_class`、帐篷材料与 `items`（`since='v0.44.07'`）、`pool_id`。`army_nemesisst`（`df.army.xml:30-52`）是一个“不完整单位”的抽象：只保存 `nemesis_id`、饥饿/口渴/困倦/脂肪/嗜血计时器、`army_nemesis_flag`（sleeps/eats/drinks/is_sleeping/on_watch/bloodsucker/do_needs）、绝对坐标（初值 -1000000）、`tracking_rating/sneak_rating/smell_trigger/low_light_vision/odor_level`、感知类别、`mount_nemid`、`travel_rate`、`section_master_acid/section_index`。`[归纳]` 这说明 DF 的军队在世界地图上行进时并不为每个士兵保留完整 `unit`，而是用 `army_nemesisst` 做“带最小需求/感知/坐标的代理”，到进入活跃地图再实例化真实单位——与 `unit_chunk`/`unit_handlerst.temp_save` 一起构成“宏观代理 ↔ 微观实体”的 LOD 设计。
- 人群/抽象人口并行向量：`entity_population`（`df.region.xml:449-466`）用 4 个等长向量 `races(race)/counts(number)/population_cap(初值-1)/gene_pool(gene_poolst*)` 表示“某实体在某区域/地下层的人口构成”，注释“all the 4 vectors are always the same length, and thus coupled”“Set only for cave civs. When set, >= counts. Pre first embark all those are equal”（`df.region.xml:456-459`），并用 `subregion_id/layer_id/civ_id` 定位（`df.region.xml:460-465`）。`[归纳]` 这是“把成百上千居民折叠成 `(种族→数量)` 直方图 + 基因池”的人口抽象，只有少数个体被实例化为 `unit`/`historical_figure`。
- 历史事件集合的“平行向量”模式：`history_event_collection_battlest`（`df.history_collection.xml:90-128`）为攻守双方各维护 `attacker_civ/defender_civ`（实体 id 向量）、`attacker_hf/defender_hf` + `attacker_role/defender_role`（`hec_battle_hf_flag` 向量，标记个人/公司佣兵）、`attacker_squad_entity_pop/counts/deaths/races/sites/flag` 与防守方镜像（各 6 个平行向量），再加 `outcome`、`parent_collection`（指向所属战争集合）、`region/layer/site/region_pos`；`history_event_collection_theftst` 用 `stolen_item_types/subtypes/mat_types/mat_indices/item_ids/item_civ` 六个平行向量记录被盗物品（`df.history_collection.xml:204-209`）。`[归纳]` DF 在事件记录里大量使用“同下标即同记录”的平行向量而不是结构体数组，好处是单列可省内存、可按需扩展字段，坏处是必须靠 `refers-to/aux-value` 与约定维持下标一致。

### 4.4 物品与建筑

- `item`（`df.item.xml:459-489`）：`pos`、`flags/flags2`、`age`、`id`、`specific_refs/general_refs`、`world_data_id/world_data_subid`（创建区来源）、`stockpile_countdown/stockpile_delay`、若干 `temporary_32` 字段（`base_uniform_score`、`walkable_id`）、`spec_heat/ignite_point/heatdam_point/colddam_point/boiling_point/melting_point/fixed_temp`（从材料预计算缓存到物品上，避免每次查材料）、`weight`（`massst`，注释“if flags.weight_computed”）；之后是约 100 个虚方法：`getType/getSubtype/getMaterial/getMaterialIndex`、`getActualMaterial/getRace/getCaste/getPlantID`、`getDimension/setDimension/subtractDimension`、`getHistoryInfo`、`getSpecHeat/.../getFixedTemp`、`getTemperature/adjustTemperature`、`setMaker/getMaker`、`getCorpseInfo/getBodyInfo`、`getGloveHandedness`、`isWeapon/isArmorNotClothing/isFurniture` 等（`df.item.xml:490-690`）。这是“基类统一多态接口 + 子类字段”的 OOP 风格，**没有**把物品拆成组件 `[归纳]`。`artifact_record`（`df.item.xml:2462-2500`）把神器作为独立记录：`id`、`name`（`language_name`）、`flags`、`item*`、绝对坐标、`site/structure_local/subregion/feature_layer`、`owner_hf`、`remote_claims/entity_claims/family_claims`（`stl-vector<int32_t>`，`ref-target` 分别指向 `historical_figure`/`historical_entity`/`historical_figure`）、`storage_site/storage_structure_local/loss_region/last_layer/holder_hf/year/season_tick` 等“最后已知位置”，`artifact_handlerst` 是 `all` + `order_load`（`df.item.xml:2502-2506`）。
- `building`（`df.building.xml:323-369`）：`x1/y1/centerx/x2/y2/centery/z` 矩形与中心、`flags`、`mat_type/mat_index`、`room`（`extents` 占用图指针 + `x/y/width/height`）、`age`、`race`、`id`、`jobs`（`stl-vector<job*>`）、`specific_refs/general_refs`、`relations`（所属 civzone，注释“**not sorted**”）、`job_claim_suppress`、`name`、`activities`、`world_data_id/subid`、`site_id/location_id`；虚方法约 90 个（建造阶段 `getBuildStage/getMaxBuildStage/getBuildDuration`、占用 `initOccupancy/updateOccupancy/isImpassableTile`、存储 `getFreeCapacity/canStoreItem`、温度 `updateTemperature/updateTempFromTile`、电力 `getPowerInfo/getMachineInfo`、可见性 `isVisibleInUI/isVisibleInViewport` 等，`df.building.xml:370-522`）。

## 5. 宏观系统

DF 的宏观层主要落在 `world.history`（`world_history`）与 `world.world_data`，用“历史事件 + 历史人物 + 历史实体 + 地点 + 神器 + 关系/声望/知识档案”构成：

- `world_history`（`df.history.xml:233-312`）：`events`（`stl-vector<history_event*>`）、`events_death`（死亡相关事件索引）、`relationship_events/relationship_event_supplements`、`figures`（`stl-vector<historical_figure*>`）、`event_collections.all` + `other[18]`（按 `history_event_collection_type` 分桶）、`eras`、`discovered_art_image_*`（艺术发现索引）、`total_art/total_powers/total_megabeasts/total_semimeabeasts`、`secret_heid`、14 组 `knowledge_scholar_flags_*`（知识领域发明标志）、`intrigues`、以及按角色分组的 `live_megabeasts/live_semimegabeasts/hf_allbeasts/hf_teachers(按 goal_type 19 类)/hf_artists/hf_poets/hf_bards/hf_dancers/hf_scholars/hf_heros/hf_underbelly/hf_religious/hf_merchant/...`、`active_event_collections`、`active_mission`、`deleted_hfid`（`df.history.xml:236-311`）。可见宏观模拟用**“事件日志 + 分类索引向量”**加速按人物/势力/角色检索，而不是每次扫描全事件表 `[归纳]`。
- 历史事件是继承体系：`history_event`（`class-type`，`instance-vector='$global.world.history.events' key-field='id'`，`df.history_event.xml:153-154`）只有 `year`、`seconds`（`season_count`）、`flags`（`df-flagarray`）、`id` 四个通用字段，其余全在 100+ 子类中（`history_event_type` 134 项，`df.history_event.xml:2`；子类从 `history_event_sneak_into_sitest` 到若干战争/建造/创伤/旅行/复活事件，`df.history_event.xml:294` 起）。基类虚方法承担统一查询：`getType`、`getWarStatus/getAngerModifier/getHappinessModifier`（外交数值）、`madeFirstContact`、`getKilledHistfigID/wasHistfigKilled/wasHistfigRevived`、`getRelatedHistfigIDs/getRelatedSiteIDs/getRelatedArtifactIDs/getRelatedEntityIDs/...`（批量输出关联 ID）、`isRelatedToHistfigID/isRelatedToArtifactID/...`、`getSentence/getPhrase`（本地化句子）、`populateArtImage`、`getImportance/getEraImportance`、`categorize/uncategorize`（维护 `events_death` 索引）、`generate_xml`、`write_file/read_file`、`add_to_classes`（“records event in historical_entity.diplomacy in both directions if applicable”）（`df.history_event.xml:160-291`）。这是**多态事件对象 + 通用索引/查询/文本生成接口**的经典设计。
- `history_event_collection`（`df.history_collection.xml:28` 起）把“战争、战斗、决斗、围城、绑架、盗窃、劫掠、野兽袭击、旅程、仪式、演出、竞赛、游行”等事件聚合成更高层叙事单元，子类如 `history_event_collection_warst`、`_battlest`、`_abductionst`、`_theftst`、`_raidst`、`_beast_attackst`、`_journeyst`、`_occasionst`、`_performancest`、`_competitionst`、`_processionst`、`_ceremonyst` 等（`df.history_collection.xml:68-280`）。`era_type` 以 `ThreePowers/TwoPowers/OnePower/Myth/Legends/Twilight/FairyTales/Race/Heroes/Golden/Death/Civilization/Emptiness` 划分纪元（`df.history.xml:191-206`），`era_infost` 记录纪元主角 `histfig_1/histfig_2` 与 `percent`（`df.history.xml:208-215`）。
- `historical_figure`（`df.history_figure.xml:1021-1087`）：`profession/race/caste/sex/orientation_flags`、`appeared_year/born_year/born_seconds/curse_*/birth_*_bias/old_*/died_year/died_seconds`、`name`、`civ_id/population_id/breed_id/cultural_identity/family_head_id`、`flags`（`histfig_flags`）、`unit_id`、`nemesis_id`、`id`、`art_count`，以及三类链接向量 `entity_links/site_links/histfig_links`、`info`（`historical_figure_info*`）、`vague_relationships`、世界生成期的 `worldgen_site/region/layer/genetics/relationships`、`temp_var/temp_flag`、`gen_material_skill_ip_sum/defensive_skill_ip_sum`。`historical_figure_info`（`df.history_figure.xml:797-811`）是一组**按需分配的档案指针**：`metaphysical/skills/pets/personality/masterpieces/whereabouts/kills/wounds/known_info/curse/books/reputation/relationships`——即“历史人物本体保持很瘦，重内容放可选 profile”，减少全部历史人物的常驻内存 `[归纳]`。
- `historical_entity`（`df.entity.xml:1406-1605+`）：`type`、`id`、`entity_raw*`（定义）、`source_hfid`、`name`、`race`、`flags`、`entity_links/site_links`、`histfig_ids`、`populations`、`nemesis_ids`；`resources` 子块（`not a compound, nor are any of the compounds inside`）保存武器/护甲/弹药类型索引向量、金属/有机材料选择 `material_vec_ref`、`metals/stones/gems` 引用 `inorganic_raw`、各工业品材料、鱼/蛋的 `race/caste` 并行向量（`fish_races` + `fish_castes` 用 `aux-value='$$._parent.fish_races[$._key]'` 关联）、植物/果实/种子、`ethic[ethic_type]`、`values[64]`（`index-enum='value_type'`）、`permitted_skill[job_skill]`（bool 数组）、艺术图像缓存、`relations`（`known_sites`、`deities/worship`、`belief_systems`、`constructions`、`diplomacy`）等（`df.entity.xml:1441-1605`）。这是“文明/派系作为资源+价值观+外交+领土的聚合根”。
- 地点与政权关系：`world_site`（`df.site.xml:306-410`）含 `civ_id/cur_owner_id`、`type`、`pos`、`id`、`populace`、`rgn_min/max_x/y/z`、`global_min/max_x/y`、`seed/first_seed`、`resident_count`、`infrastructure[infrastructure_type]`、`small_crop/orchard`、`culture_infrastructure`、`flag`、`buildings`（`abstract_building` 指针向量 + `next_building_id`）、`property_ownership`、`created_tick/year`、`realization`（`world_site_realization*`）、`subtype_info`、`location_death`、`min_depth/max_depth/mined_hours`、`architecture_change/active_site_conquest/active_insurrection/generalized_death/construction_blueprint`、`site_message_board`、`looted_perc`、`resource_pile`、`entity_links`、`cultural_identities` 等。
- 经济与生产：`manager_order`（`df.workquota.xml:64-101`）、`workquota`（`world.manager_orders`）、`storage_handlerst`（`df.storage.xml:16-72`，用 `num_jobs/num_haulers[hauler_type]` 与桶/箱类型表描述搬运统计）、`entity_recipe`、`reaction`（`df.reaction.xml`）、`material_vec_ref`（材料引用对 `mat_type/mat_index`）。
- 战争与冲突：`army`/`army_controller`/`army_tracking_info`/`squad`/`formation`、`history_event_war_*` 系列、`history_event_collection_battlest`/`_warst`/`_duelst`、`site` 的 `active_site_conquest/active_insurrection`。
- 文化、语言、艺术、音乐：`language_name`、`language`（`df.language.xml`）、`poetic_form`/`musical_form`/`dance_form`/`scale`/`rhythm`、`art_image`（`df.art_image.xml`）、`written_content`、`occupation`、`belief_system`、`cultural_identity`、`divination_set`、`image_set`——均作为全局 `world.*_handlerst` 注册（`df.world.xml:555-563`）并带 `instance-vector` 与 `key-field='id'`，供 `_id` 引用。
- 宏观↔微观耦合点：`unit.civ_id/population_id/hist_figure_id` 把个体挂到实体与历史；`unit.animal.population` 是 `world_population_ref`（`df.unit.xml:2691-2697`）；`world.entity_populations`（`entity_population`，`df.region.xml:449` 起）表示“人群抽象”，`unit.population_id` 指向它；`historical_figure` 的 `unit_id` 把历史人物与活体单位互指（`df.history_figure.xml:1062`）；`site.populace` 与 `resource_pile` 表示未模拟人口与物资；`world.units.active` 只装活跃单位，其余进入 chunk/档案 `[归纳]`。

## 6. 关键数据模型与数据结构

### 6.1 XML 元语言总表

`SYNTAX.rst` 与 `data-definition.xsd` 定义了一套足够表达 C++ 子集、同时带语义标注的 DSL。核心构件（均有源码实证）：

| 元语言构件 | 作用 | 生成结果 | 锚点 |
|---|---|---|---|
| `<struct-type>` | 无虚方法结构；支持 `is-union`、`inherits-from`、`instance-vector`、`key-field` | C++ `struct`（或 `union`） | `SYNTAX.rst:155-176`、`StructType.pm:211-347` |
| `<class-type>` | 带虚方法的类；含 `<virtual-methods>` | C++ 带 vtable 指针的类 + 虚函数占位 | `SYNTAX.rst:569-625`、`StructType.pm:104-192` |
| `<enum-type>` / `<enum>` | 全局/内联枚举；`enum-attr` 定义属性查找表 | `enum class ... : base_type` + `key_table` + `attr_table` + traits | `SYNTAX.rst:77-134`、`Enum.pm:24-330` |
| `<bitfield-type>` / `<bitfield>` | 位域，`flag-bit` 可 `count` 多 bit 或带枚举类型 | `union { base whole; struct bits; enum Shift; enum Mask; }` + `bits[]` 元数据 | `SYNTAX.rst:136-153`、`Bitfield.pm:22-121` |
| 基础数值 | `int8_t…uint64_t`、`s-float`、`d-float`、`bool`、`size_t` | 同名 C++ 类型 | `SYNTAX.rst:222-233`、`Common.pm:173-217` |
| `padding` / `static-string` / `static-wstring` | 原始字节、定长字符数组 | `char[n]`；`padding` 映射为对齐后的 `char/short/int` 数组 | `StructFields.pm:119,293-311` |
| `stl-string`/`ptr-string`/`stl-fs-path`/`stl-fs-filetime`/`stl-fstream` | STL/文件系统类型 | `std::string`/`char*`/`std::filesystem::path` 等 | `StructFields.pm:125-133` |
| `pointer`（`is-array`、`has-bad-pointers`） | 裸指针；元数据里用 bit0/bit1 编码两个布尔 | `T*` | `SYNTAX.rst:464-476`、`StructFields.pm:601-607` |
| `static-array` | 定长数组，`count` 或 `index-enum` 推长度 | `std::array<T,N>`（changelog 53.15-r3 起由 C 数组改为 `std::array`） | `StructFields.pm:178-183,343-347`、`changelog.txt:45-48` |
| `stl-vector/deque/set/unordered-set/bit-vector/map/unordered-map/array/optional/variant/shared-ptr/weak-ptr` | STL 容器 | 对应 `std::*`；`stl-vector<bool>` 特判为 `char` | `StructFields.pm:152-220` |
| `df-flagarray` / `df-static-flagarray` | DF 自定义位数组，按枚举索引 | `BitArray<E>` / `StaticBitArray<N,E>` | `SYNTAX.rst:524-536`、`StructFields.pm:221-229` |
| `df-array` / `df-linked-list` / `df-linked-list-type` / `df-other-vectors-type` | DF 自定义数组、侵入式链表、按枚举分桶的多向量 | `DfArray<T>`；链表节点 struct；`DfOtherVectors<T,E,Item>` | `SYNTAX.rst:537-567`、`lower-1.xslt:60-128` |
| `compound` | 嵌套结构（可匿名、可内联 union、可 `union-tag-field/attr` 标记联合） | 内联 struct/union 或引用全局类型 | `SYNTAX.rst:292-327`、`StructFields.pm:320-340` |
| `<vmethod>` | 虚方法声明（参数用字段标签，返回用 `ret-type`） | `virtual Ret name(args) { ... }`，带 `/*index*/` 注释 | `SYNTAX.rst:595-624`、`StructType.pm:145-189` |
| `<cmethod>` / `<custom-methods>` | 由 DFHack 手写 `.methods.inc` 实现的方法 | `#include "custom/T.methods.inc"` | `StructType.pm:297-313` |
| `<code-helper name='describe|refers-to|index-refers-to|find-instance'>` | 嵌入 Lisp 表达式，供外部工具做显示、超链接、按 ID 查实例 | 保留在 lowered XML 中 | `SYNTAX.rst:990-1033`、`df.history_figure.xml:1047-1051` |
| `<global-object>` | 全局指针对象（`df::global::xxx`） | `extern DFHACK_EXPORT T *xxx;` + `InitGlobals()` + 字段表 `_identity` | `SYNTAX.rst:627-644`、`codegen.pl:109-163` |
| `<symbol-table>` | 版本/平台符号表 | 运行时加载，不进 C++ 头 | `SYNTAX.rst:646-685`、`symbols.xml:126` |
| 属性 `original-name` / `since` / `comment` / `init-value` / `ref-target` / `refers-to` / `aux-value` / `index-refers-to` / `index-enum` | 逆向命名溯源、版本标注、文档、构造初值、引用语义、索引枚举 | 注释/元数据/构造代码 | `Common.pm:467-524`、`SYNTAX.rst:178-290` |

统计：129 个 `df.*.xml` 里共有 1,139 个 `struct-type`、960 个 `class-type`、672 个 `enum-type`、551 个 `bitfield-type`、182 个 `global-object`、4 个 `df-linked-list-type`、3 个 `df-other-vectors-type`；嵌套有 14,435 个 `enum-item`、2,671 个 `flag-bit`、94 个 `enum-attr`、855 个 `vmethod`、17 个 `cmethod`、83 个 `code-helper`、12 个 `extra-include`、2 个 `codegen-override`；`original-name=` 出现 17,784 次，`since=` 出现 787 次；字段容器使用频次：`stl-vector` 3,427、`static-array` 1,569、`compound` 1,230、`pointer` 1,198、`enum` 901、`bitfield` 646、`stl-string` 574、`df-flagarray` 63、`stl-bit-vector` 34、`stl-shared-ptr` 26、`stl-deque` 6、`stl-map` 5、`df-linked-list` 4、`stl-set` 3、`df-array` 2；引用标注：`ref-target` 2,553、`aux-value` 249、`index-refers-to` 163、`refers-to` 131、`instance-vector` 94、`key-field` 77、`union-tag-field` 3。以上均来自对仓库 XML 的 `grep` 计数。

### 6.2 内存布局与对齐

- **顺序即布局**：生成器按 XML 字段顺序逐个输出成员，由 C++ 编译器决定 `alignof/sizeof`（`StructFields.pm:667-793`、`SYNTAX.rst:36-45`）。普通字段禁止手写 `offset/size/alignment`（`Common.pm:70-77`），只有 `padding` 允许 `size/alignment`，并按 `alignment` 分成 `char/short/int` 数组填充（`StructFields.pm:119,303-308`，若 `size % alignment != 0` 直接报错）。
- **作者显式记录的“不是 compound，注意对齐”**：`world.map`、`profession_skills`、`math`、`map_extras`、`raws`、`area_grasses`、`flow_engine`、`worldgen`、`pathfinder`、`cur_savegame`、`features` 等几十处注释 “not a compound, beware of alignment problems”（如 `df.world.xml:572,604,613,624,642,665,670,688,723,737,751`），以及 `df.item.xml:304` 的 “none of these are actual compounds - beware of potential alignment/padding issues”。原因是：DF 真实布局里这些分组可能只是字段在逻辑上的归组，并不存在真正的嵌套子结构体边界；生成器仍按匿名 `compound` 内联展开字段（`StructFields.pm:320-340`），因此**只要字段顺序和类型正确，C++ 产生的偏移就与 DF 一致**，因为内联普通 struct 在无特殊成员时与直接展开等价；但作者仍标注风险，提醒逆向者注意 `padding` 与对齐。`[归纳]` 这是“字段顺序优先”范式下的典型认知负担。
- **联合与标记联合**：`is-union='true'` 生成 C++ `union` 并 `memset(this,0,sizeof(*this))`、只初始化第一个成员（`StructFields.pm:714-722`）；`union-tag-field`/`union-tag-attr` 把“枚举值→成员名”映射记录到 `struct_field_info_extra`，供 Lua/调试器按 tag 选择联合成员（`SYNTAX.rst:311-327`、`StructFields.pm:552-573`、`df.reference.xml:63-81`）。
- **枚举尺寸强制**：字段 `base-type` 与全局枚举 `base-type` 不一致时，生成 `enum_field<Enum, Base>` 包装（或若在返回值/参数/联合体内则直接用底层整型），并写入 `ld:enum-size-forced='true'` 元数据（`StructFields.pm:363-377`、`SYNTAX.rst:341-348`）。这是为了避免 C++ 枚举底层大小不可控导致布局错位。
- **位域的实际表示**：并非用 C++ 位域打包（虽然生成 `struct { T f : n; } bits`），而是提供 `whole` 联合成员与 `Shift`/`Mask` 枚举（`Bitfield.pm:31-81`）：`shift_x = idx`，`mask_x = ((1<<size)-1)<<idx`，再生成 `bitfield_item_info bits[bit_count]` 数组，每个占用位记录 `{name,size}` 或 `{NULL,-j}`（`Bitfield.pm:86-114`）。DF 本体使用位域语义，DFHack 则倾向于按位读写 `whole`。
- **AoS 而非 SoA**：所有结构都是 AoS（`unit` 是一条大记录、`map_block` 按块存整块字段）。按列/按维的 SoA 只出现在 `map_block` 的 16×16 数组、`entity.resources` 的平行向量（`race/caste`、`fish_races/fish_castes`、`art_image_ids/art_image_subids`）等局部（`df.entity.xml:1514-1527,1574-1586`）。`[归纳]` DF 的 AoS 风格以“对象为中心”换取编码简单与指针稳定，性能上依赖大量预计算缓存字段（`path_cost`、`temperature`、`calc_mass`、`precalc_temp_*`）来弥补。

**表 6-1 `map_block` 关键字段表（`df.block.xml:228-326`）**

| 字段 | 类型/元语言 | 容器与布局 | 语义要点 |
|---|---|---|---|
| `flags` | `bitfield block_flags`（u32 位域） | 4 字节 | 脏位/特征位：`designated/update_temperature/update_liquid/update_liquid_twice/repath_on_freeze/repath_on_melt/has_aquifer/may_have_item_spatter/has_magma_close/has_river_high...`（`df.block.xml:2-24`） |
| `block_events` | `stl-vector pointer-type='block_square_event'` | `std::vector<block_square_event*>`，堆对象 | 多态事件层（矿物/冻结液体/溅射/草/足迹/世界建筑/挖掘优先级），`block_square_event` 带虚表 |
| `block_burrows` | `df-linked-list type-name='block_burrow_link'` | 侵入式双向链表节点（`item/prev/next` 三指针，`lower-1.xslt:60-73`） | 区域（burrow）覆盖的块集合；每节点持 16×16 `tile_bitmask`（16 个 `uint16_t`，`df.dfhack.xml:14-21`） |
| `local_feature/global_feature/global_feature_sq/layer_depth` | `int32_t/int32_t/int32_t/int16_t` | 16 字节（AoS 内联） | 洞穴特征索引（`local_feature` 注释“index into world_data.region_map”）、地下区域 id、区域格索引、深度 |
| `default_liquid` | `bitfield tile_designation` | 4 字节 | 边缘/默认液体类型（复用 designation 位域） |
| `items` | `stl-vector type-name='int32_t' ref-target='item'` | `std::vector<int32_t>` 全局 item id | 地面物品列表（不存指针，存 32 位 id） |
| `flows` / `flow_pool` | `stl-vector pointer-type='flow_info'` + `compound flow_reuse_pool` | 指针向量 + 内联池（注释“actually inline”） | 流体实例与对象池 |
| `tiletype[16][16]` | 嵌套 `static-array` + `enum tiletype`（u16 底层） | 256×2=512 字节，行主序 16×16 | 每格瓦片类型（697 项枚举，含渲染/物理属性表） |
| `designation[16][16]` | 嵌套 `static-array` + `bitfield tile_designation`（u32） | 256×4=1024 字节 | 液体量/液体类型/挖掘/平滑/生物群系/地下/日照/交通/含水层等 32 位状态 |
| `occupancy[16][16]` | 嵌套 `static-array` + `bitfield tile_occupancy`（u32） | 256×4=1024 字节 | 建筑占用(3)/单位/物品/边缘水源/苔藓/轨道/家具占用等级等 |
| `fog_of_war[16][16]` | `static-array uint8_t` | 256 字节 | 冒险模式战争迷雾/记忆 |
| `path_cost[16][16]` | `static-array int32_t` | 1024 字节 | 洪泛寻路代价：直 256×cost、斜 362×cost |
| `path_tag[16][16]` | `static-array uint16_t` | 512 字节 | 与 `path_distance` 同步的代次标记，溢出回绕清零 |
| `walkable[16][16]` | `static-array int32_t` | 1024 字节 | 连通域标记（0 不可走；同非零值表示可互达） |
| `map_edge_distance[16][16]` | `static-array int16_t` | 512 字节 | 到可行走地图边缘的近似距离 |
| `temperature_1/2[16][16]` | `static-array uint16_t` ×2 | 各 512 字节 | 当前温度 / 常温 |
| `lighting[16][16]` | `static-array uint16_t` | 512 字节 | 光照 |
| `liquid_flow[16][16]` | `static-array` + `bitfield tile_liquid_flow`（u16） | 512 字节 | 临时流动计时/方向、永久流向(4)、汇距(6) |
| `region_offset[9]` | `static-array int8_t` | 9 字节 | 区域偏移（压缩小数组） |

**表 6-2 `tile_designation` 32 位位域布局（`df.d_basics.xml:10998-11024`）**

| 位段（按声明顺序） | 名称 | 宽度 | 说明 |
|---|---|---|---|
| 0-2 | `flow_size`（原 `LIQUID_AMOUNT`） | 3 | 液体量（0-7） |
| 3 | `pile`（`PILE`） | 1 | 堆叠；冒险模式复用为 `lit` |
| 4-6 | `dig`（`DIG`，`tile_dig_designation`） | 3 | 挖掘指派；冒险模式复用为 `line_of_sight, furniture_memory, item_memory` |
| 7-8 | `smooth`（`DETAIL`） | 2 | 平滑/雕刻；冒险模式复用为 `creature_memory, original_cave` |
| 9 | `hidden` | 1 | 隐藏 |
| 10-13 | `geolayer_index`（`MATGLOSS`） | 4 | 地质层索引 |
| 14 | `light`（`OPEN_TO_SUN`） | 1 | 露天 |
| 15 | `subterranean` | 1 | 地下 |
| 16 | `outside`（`SKY_VIEW`） | 1 | 天空可见 |
| 17-20 | `biome` | 4 | 生物群系（0-15） |
| 21 | `liquid_type`（`tile_liquid`） | 1 | 0 Water / 1 Magma |
| 22 | `water_table`（`WATER_TABLE`） | 1 | 含水层 |
| 23 | `rained` | 1 | 被雨淋 |
| 24-25 | `traffic`（`tile_traffic`） | 2 | Normal/Low/High/Restricted |
| 26 | `flow_forbid` | 1 | 禁止流动 |
| 27 | `liquid_static` | 1 | 静止液体 |
| 28 | `feature_local`（`FEATURE_PRESENT`） | 1 | 本格有特征 |
| 29 | `feature_global`（`FEATURE_LAYER_PRESENT`） | 1 | 存在全局特征层 |
| 30 | `water_stagnant`（`LC_WATER_STAGNANT`） | 1 | 死水 |
| 31 | `water_salt`（`LC_WATER_SALT`） | 1 | 咸水 |

（共 3+1+3+2+1+4+1+1+1+4+1+1+1+2+1+1+1+1+1+1 = 32 位；位序为自低位起按声明顺序 `[归纳]`，由 `Bitfield.pm:34-63` 的顺序递增 `idx` 规则决定。）

**表 6-3 `unit` 关键字段表（节选，`df.unit.xml:2606-3153`）**

| 分组/字段 | 类型/元语言 | 容器与内存布局 | 语义与要点 |
|---|---|---|---|
| 类标识 | `class-type` + `key-field='id'` + `instance-vector='$global.world.units.all'` | 带 vtable 的堆对象；`std::vector<unit*>` 索引 | 生成 `find(id)`/`binsearch_index`（`StructType.pm:43-102`） |
| `name` | `compound language_name` | 内联 | 语言生成的名字 |
| `profession/profession2` | `enum int16_t profession` ×2 | 各 2 字节（枚举 base-type 显式 int16） | 当前职业/原职业，136 项枚举 |
| `race` / `caste` | `int32_t ref-target='creature_raw'` / `int16_t ref-target='caste_raw' aux-value='$$.race'` | 4 + 2 字节 | 复合键 `(race,caste)` 的 ID 引用 |
| `pos` / `idle_area` | `compound coord` | 内联 3×int32（坐标） | 位置与驻留区 |
| `flags1..flags4` | `bitfield unit_flags1..4`（u32） | 4×4 字节 | 4×32 位状态/脏位（见 4.2） |
| `id` / `civ_id` / `population_id` / `hist_figure_id` | `int32_t` | 各 4 字节 | 全局 ID 与所属实体/人群/历史人物 |
| `caste`、`sex`、`training_level`、`mood`、`moodstage` | 小枚举 | 2 字节级 | 生物/情绪状态 |
| `relationship_ids[9]` | `static-array int32_t count=9 index-enum='unit_relationship_type'` | 36 字节 | 简单关系槽（PetOwner/Spouse/…/NUM 之前 10 项内） |
| `specific_refs` / `general_refs` | `stl-vector pointer-type='specific_ref'/'general_ref'` | 两个 `std::vector<*>` | 通用关系层（见 4.1） |
| `inventory` | `stl-vector pointer-type='unit_inventory_item'` | 指针向量；每项 `{item*, mode, body_part_id, pet_seed, wound_id}`（`df.unit.xml:1291-1303`） | 装备/持有物与部位绑定 |
| `owned_items` / `traded_items` / `corpse_parts` | `stl-vector int32_t ref-target='item'` | 3 个 id 向量 | 所有权索引（id 而非指针） |
| `job.current_job` | `pointer job` | 8 字节指针 | 当前任务（另有 `job.mood_skill/mood_timeout` 等） |
| `body.components.*` | 多个 `stl-vector`，带 `index-refers-to` 指向 caste 身体模板 | 与 caste 身体模板等长的并行向量 | 逐部位/逐层状态与伤害累计 |
| `body.wounds` | `stl-vector pointer-type='unit_wound'` | 指针向量 | 伤口对象，每个含 `parts`（逐层）向量与攻击者 ID |
| `body.physical_attrs` | `static-array unit_attribute index-enum='physical_attribute_type'` | 6×8×4=192 字节 | 6 项身体属性，每项 8 个 int32（值/上限/成长/衰变） |
| `body.size_info` | 匿名 `compound`（6 个 int32） | 24 字节 | 3D/2D/1D 当前与基准尺寸缓存 |
| `appearance.*` | 多个 `stl-vector int32_t` + `unit_genes` | 向量 + `df-array` | 外观修饰索引、基因、颜色、组织样式 |
| `actions` | `stl-vector pointer-type='unit_action'` + `next_action_id` | 指针向量 + int32 | 当前动作队列（攻击/格挡/移动/攀爬/持物等子类） |
| `counters` / `counters2` | 匿名 compound 下多个 `int16_t/int32_t` | 内联 AoS | 疼痛/眩晕/饥饿/口渴/睡眠/体温等慢变量 |
| `status` | 匿名 compound | 内联多个向量/指针/数组 | soul 向量、需求、labors[95]、命令、投诉、近期工作路径等 |
| `status.labors` | `static-array bool index-enum='unit_labor'` | 95 字节（或按 bool 尺寸） | 允许的劳工位图（更接近 `std::array<bool,95>`） |
| `enemy` | 匿名 compound | 内联大量向量/指针 | 战斗感知、谣言、军队、外观、神经网、部位相对尺寸/保温/穿着订单等（`df.unit.xml:3051-3111`） |
| `health` | `pointer unit_health_info` | 8 字节指针（可空，按需分配） | 医疗档案（部位医疗位、手术/石膏/夹板计时、诊断史） |
| `used_items` | `stl-vector pointer-type='unit_item_use'` | 指针向量 | 熟悉度（穿过的衣甲、射出的箭等） |
| `occupations`、`burrows`、`inactive_burrows`、`vision_cone`、`cache`、`pool_id`、`mtx` | 混合 | 指针/向量/`stl-mutex`/`size_t` | 职业、区域、视野、缓存、对象池 ID 与互斥锁（`df.unit.xml:3119-3139`） |

**表 6-4 `struct_field_info` 元数据条目形态（`Common.pm:531-569`、`StructFields.pm:512-629`）**

| 列 | 生成形式 | 来源 | 含义 |
|---|---|---|---|
| 种类+字段名 | `FLD(PRIMITIVE, id)` / `FLD(SUBSTRUCT, ...)` / `FLD(POINTER, ...)` / `FLD(STATIC_ARRAY, ...)` / `FLD(CONTAINER, ...)` / `FLD(STL_VECTOR_PTR, ...)`、`GFLD(...)`、`METHOD(OBJ_METHOD, ...)`、`METHOD(CLASS_METHOD, ...)` | `StructFields.pm:575-627,649-663` | 字段/方法的类别与名称宏；`FLD` 用于结构字段，`GFLD` 用于全局对象字段（`StructFields.pm:525-530,642`） |
| 类型标识 | `TID(int32_t)` 或 `&df::xxx::_identity` 或 `identity_traits<T>::get()` | `StructFields.pm:577,596,607,612,614,626` | 指向元素的 `type_identity` |
| 数量/标志 | 整数：静态数组长度；指针用 bit0=`is-array`、bit1=`has-bad-pointers` | `StructFields.pm:601-607`、`Common.pm:558-561` | 数组长度或指针属性位 |
| 扩展信息 | `&EXTRA(name)` 或 0 | `StructFields.pm:540-573`、`Common.pm:546-557` | `struct_field_info_extra{index_enum, ref_target, union_tag_field, union_tag_attr, original_name}`（`Common.pm:549-555`） |
| 结束标记 | `{ FLD_END }` | `Common.pm:560` | 字段表哨兵 |

### 6.4 ID 体系与“加载后重设 next_id”

`region_headerst.last_id`（`df.region.xml:485-533`）把全游戏每类对象的 `max_*_id` 集中保存，覆盖 unit、soul、item、entity、nemesis、artifact、building、machine、hist_figure、hist_event、hist_event_collection、unit_chunk、art_image_chunk、task、squad、formation、activity、interaction_instance、written_content、identity、incident、crime、vehicle、army、army_controller、army_tracking_info、cultural_identity、agreement、poetic_form、musical_form、dance_form、scale、rhythm、occupation、belief_system、image_set、divination_set 等 40 余种，注释明确“when loading, DF sets *_next_id to these fields plus 1”（`df.region.xml:489-527`）。与之对应，各 handler 保存自己的 `next_*_id`：如 `world_data.next_site_id/next_breed_id/...`（`df.region.xml:763-768`）、`worldgen.next_unit_chunk_id/offset`（`df.world.xml:691-694`）、`world_construction_datast.next_id`（`df.world_construction.xml:104`）、`job_handler` 侧 `job.id`（`df.job.xml:1727`）、`item.id`（`df.item.xml:467`）、`artifact_record.id`（`df.item.xml:2464`）。`[归纳]` 这种“运行期从 handler 递增、存档期把最大值回写到 region header、加载时重置”的 ID 方案避免扫描全表求最大值，也避免 ID 复用导致旧引用指向新对象；代价是删除对象后 ID 永久空洞，且跨类型 ID 空间彼此独立（必须结合类型才能解析引用）。除各 handler 内部计数外，`df.game_v.xml:284-324` 还列出一整组全局 `*_next_id` 变量：`item_next_id/unit_next_id/soul_next_id/entity_next_id/nemesis_next_id/artifact_next_id/job_next_id/schedule_next_id/proj_next_id/building_next_id/machine_next_id/flow_guide_next_id/hist_figure_next_id/hist_event_next_id/hist_event_collection_next_id/unit_chunk_next_id/art_image_chunk_next_id/task_next_id/squad_next_id/formation_next_id/activity_next_id/interaction_instance_next_id/written_content_next_id/identity_next_id/incident_next_id/crime_next_id/vehicle_next_id/army_next_id/army_controller_next_id/army_tracking_info_next_id/cultural_identity_next_id/agreement_next_id/poetic_form_next_id/musical_form_next_id/dance_form_next_id/scale_next_id/rhythm_next_id/occupation_next_id/belief_system_next_id/image_set_next_id/divination_set_next_id`（`df.game_v.xml:284-324`），与 `region_headerst.last_id` 的 `max_*_id` 一一对应；配合 `Initialize` 式全局变量加载，可推断：游戏在**全局变量**中维护各类对象的当前分配水位，存档时把水位（或最大已用 ID）落入 `region_headerst.last_id`，读档时按“max+1”恢复 `*_next_id`，使跨存档的 ID 单调不复用 `[归纳]`。`world_history.deleted_hfid`（`df.history.xml:304`）与 `world_history.do_not_remove_from_vector`（`df.history.xml:306`）说明即使删除历史人物，向量槽位也常被保留以维持 id↔下标稳定 `[归纳]`。

### 6.3 跨结构引用方式

1. **全局 ID + `ref-target`**：如 `unit.civ_id ref-target='historical_entity'`、`int32_t name='race' ref-target='creature_raw'`、`caste ref-target='caste_raw' aux-value='$$.race'`（`df.unit.xml:2621,2652,2663`）。`aux-value` 解决“复合键”（`(race, caste)`、`(unit_id, histfig_id)`）的二级解析（`SYNTAX.rst:280-289`、`df.world_creation` 多处）。
2. **`instance-vector` + `key-field`**：类型声明自己“规范实例向量”和主键字段，生成 `find()`/`binsearch_index()`（`StructType.pm:43-102`）；例如 `unit` 查 `world.units.all`（`df.unit.xml:2606`）、`item` 查 `world.items.all`、`historical_figure` 查 `world.history.figures`（`df.history_figure.xml:1021`）、`historical_entity` 查 `world.entities.all`（`df.entity.xml:1406-1407`）、`history_event` 查 `world.history.events`（`df.history_event.xml:153-154`）、`world_site` 查 `world.world_data.sites`、`region_weather` 查 `world.world_data.region_weather`。没有 `key-field` 时 `find(id)` 退化为下标访问（`StructType.pm:92-95`）。
3. **`cached_index`**：在引用对象里缓存目标在向量中的下标，先查缓存再二分（`general_ref_unit.cached_index` 注释“lookup optimization, tries before binary search”，`df.reference.xml:371`；`histfig_entity_link.entity_vector_idx`，`df.history_figure.xml:815`；`unit.enemy.histfig_vector_idx`，`df.unit.xml:3096`）。
4. **指针**：`pointer type-name='xxx'` 直接持目标地址（`unit.following`、`unit.*` 各类 `health/ghost_info/enemy.army_controller`、`historical_figure.info`、`site.realization` 等）。对“可空、可选、按需分配”的子结构（health、personality profile、wounds、army info）统一用指针，主对象里只留一个 8 字节指针（`df.history_figure.xml:797-810`）。
5. **通用/特定引用对象**：`specific_ref`/`general_ref`（见 4.1），典型用于“持有者—物品”“事件—人物”“单位—建筑”等需要双向反查的关系（`df.reference.xml` 全文）。
6. **`refers-to` / `index-refers-to` 语义超链接**：不改变布局，只给调试工具/Lua 提供“这个 id 指向哪里”的表达式；例如 `unit.body.components.body_part_status` 按 caste 的 `body_parts` 下标解释（`df.unit.xml:2791-2792`）、`entity.resources.fish_castes` 按同下标 `fish_races` 解释（`df.entity.xml:1515`）、`world_data.region_block` 等；`index-refers-to` 用于向量下标到另一数组元素的映射（`df.unit.xml:2792,2797,2800`、`df.entity.xml:1515`）。
7. **并行向量/平行数组**：`builtin`/`organic_types`/`organic_indexes`（`df.material.xml:880-890`），`art_image_ids` + `art_image_subids` + `art_image_char` + 前后景颜色（`df.entity.xml:1574-1586`）；`world_data.old_sites/old_site_x/old_site_y`（`df.region.xml:844-846`）；`world.features` 的 `feature_x/feature_y/feature_local_idx/feature_global_idx` 与 `newpop_*` 十几个平行向量（`df.world.xml:754-774`）。`[归纳]` 这是 DF 在大量使用指针/AoS 的同时，为“批量数值数组”选择的折中：省内存、缓存友好，但靠下标一致性维护。
8. **侵入式链表**：`df-linked-list-type` 展开为 `{item*, prev*, next*}` 节点（`lower-1.xslt:60-73`、`SYNTAX.rst:541-559`）；`job.list_link`、`block_burrow.link`、`cave_column.link` 都是链表节点指针（`df.job.xml:1729`、`df.block.xml:220,333`）；`df-linked-list` 在 C++ 中等价于节点结构，但图形工具按列表显示（`SYNTAX.rst:541-547`、`StructFields.pm:234-237`）。`block_burrow` 采用“每个 block 一个 link 节点，节点持 `tile_bitmask`（16 个 `uint16_t` 位图）和 `burrow_id`”的方式表达“区域覆盖若干 block”的稀疏集合（`df.block.xml:213-226`、`df.dfhack.xml:14-21`）。

### 6.4 构造初值与默认值

`render_field_init` 生成的构造函数规则（`StructFields.pm:425-497`）：数值/指针默认 0，但带 `ref-target`/`refers-to` 的有符号字段默认 `-1`；枚举默认 `ENUM_FIRST_ITEM`（`StructFields.pm:452-480`）；`bytes` 用 `memset` 清零；`static-array` 对每个元素循环初始化；带 `init-value` 则覆盖。例子：`world.map.x_count_block` 等无初值；`unit.relationship_ids` 等 `int32_t` 默认 0；`unit.idle_area_threshold init-value='3'`、`unit.birth_year init-value='-1'`、`unit.path.goal` 等枚举取首项；`artifact.loss_region` 等 `init-value='-1'`（`df.unit.xml:2632,2719`、`df.item.xml:2493`）。`df.building.xml:351` `building.id init-value='-1'`、`df.job.xml:1727` `job.id init-value='-1'`。这些初值本身是逆向得到的行为语义（比如“-1 表示无效 ID”），对复刻数据结构非常关键。

## 7. 架构范式与解耦机制

- **数据驱动的元数据生成（meta-driven codegen）**：仓库本质是一个“小型编译器”：XML（源语言）→ XSLT lowering（规范化 IR）→ Perl 代码生成（目标 C++ + 元数据表）。XSLT 两遍各司其职：`lower-1.xslt` 把 `<struct-type>` 等统一成 `<ld:global-type ld:meta=...>`，把 `df-linked-list-type` 展开为三个指针字段（`item/prev/next`），把 `df-other-vectors-type` 展开为每种枚举键一个 `stl-vector` 字段（`lower-1.xslt:51-128`）；`lower-2.xslt` 校验字段层级、把容器里唯一的子字段折叠为 `ld:item`、把多个子字段聚合为匿名 `ld:item ld:meta='compound'`（`lower-2.xslt:20-79`）。因此后续 Perl 只需要处理规范化后的树，降低了代码生成器复杂度。
- **没有 ECS / 组件化**：DF 是传统 OOP + 大量 union/位域/平行数组；DFHack 的“解耦”靠**元数据反射层**（`type_identity_for<T>`、`struct_field_info[]`、`DataIdentity.h`）而不是把游戏数据改成 ECS。生成器为每个类型登记 `sizeof`、分配器、父 `identity`、字段表（`StructFields.pm:737-792`），为类登记虚表调整函数 `adjust_vtable(this, _id)`（`StructFields.pm:743-748`），并为 `class-type` 维护 `virtual_identity`（`StructType.pm:104-192,211-225`）。这意味着外部工具能遍历任意 DF 对象的所有字段（字段元数据带 `PRIMITIVE/SUBSTRUCT/POINTER/STATIC_ARRAY/CONTAINER/STL_VECTOR_PTR` 种类、元素类型 `type_identity`、静态数组长度、额外信息 `EXTRA(...)`），从而实现 Lua 绑定、`dfhack` 调试命令、GUI 结构浏览器等。
- **字段元数据宏与分片编译**：`render_field_metadata_rec` 把字段编码成 `FLD(PRIMITIVE, name), TID(int32_t), 0, extra` 等条目，对指针额外用 `count` 的 bit0/bit1 编码 `is-array`/`has-bad-pointers`（`StructFields.pm:601-607`），对 `stl-vector<pointer>` 特化为 `STL_VECTOR_PTR`（`StructFields.pm:618-624`），对 `index-enum`/`ref-target`/`union-tag-field` 填 `struct_field_info_extra`（`StructFields.pm:540-573`、`Common.pm:545-561`）。字段表按类型名首字母拆到 26 个 `static.fields-a…z.inc`（`StructFields.pm:691,792-800`、`codegen.pl:224-232`），枚举/位域表进 `static.enums.inc`（`Enum.pm:317`、`Bitfield.pm:120`），构造函数进 `static.ctors.inc`（`StructFields.pm:760`）。`[推断]` 分片是为了让 DFHack 的构建可并行编译、增量重编，并减少单个超大 `.inc` 文件的编译器内存压力（全仓库 65k 行 XML 生成的 C++ 会非常大）。
- **弱引用/强引用避免头文件爆炸与循环依赖**：`decode_type_name_ref` 默认把类型引用记入 `strong_refs`（生成 `#include "T.h"`），`-weak` 时只记 `weak_refs` 并在命名空间顶部前向声明 `struct T;`/`enum T;`/`union T;`（`Common.pm:225-270,329-343`）。指针/容器的元素类型通常是弱引用（`StructFields.pm:318,342`），因为指针本身不需要完整类型定义。这是 C++ 大规模结构定义能在 1000+ 类型之间编译通过的关键工程手段 `[归纳]`。
- **方向与特化钩子**：`codegen-override` 可把某类型替换为手写 `using` 别名或指定 `template`、`no-identity`、`no-constructor`（`StructType.pm:234-242`、`SYNTAX.rst`/changelog `53.16-r2`）；`custom-methods` 允许把无法自动生成的方法声明出来并由 `custom/T.methods.inc` 提供实现（`StructType.pm:297-313`）；`extra-include` 给类型追加头文件/类型依赖（`StructType.pm:244-251`）；`code-helper` 把 Lisp 表达式作为外部工具脚本嵌入数据模型（`SYNTAX.rst:990-1033`）。这些钩子让“自动生成 95% + 手写 5%”成为可持续模式。
- **数据质量治理**：schema 校验（`data-definition.xsd`）、pre-commit 禁 tab/统一 LF/检查 XML（`.pre-commit-config.yaml:9-39`）、CI 对 `codegen.pl` 零错误、`list.pl` 清单一致性、与 DFHack 联编测试、PR 尺寸 diff 评论（`.github/workflows/build.yml,check-type-sizes.yml`）。另有 `df.dfhack.xml` 明确区分“DF 原生类型”与“DFHack 自造类型”（`df.dfhack.xml:2,14`）。

## 8. 性能优化、并发与 GPU

**不适用**：本仓库不含渲染/计算内核，谈不上引擎级并行或 GPU。但它记录了 DF 本体为性能所采用的**数据结构级优化**，可直接借鉴：

1. **分块与定长数组**：16×16 的 `map_block`/`map_block_column` 静态数组（`df.block.xml:256-325,396-410`）；每块 100 个单位的 `unit_chunk`（`df.unit_chunk.xml:9-12`）；200 项的 `unit_context_block`（`df.unit.xml:3155-3158`）；固定 80,000 项寻路堆（`df.world.xml:183-194`）；固定 2,000 项 job application 堆（`df.job.xml:1792-1795`）。好处是零分配、可预测、易序列化；代价是上限硬编码。
2. **位压缩**：`tile_designation`/`tile_occupancy` 把十几种状态塞入 32 位（`df.d_basics.xml:10998-11077`）；`unit_flags1..4` 4×32 位表达 100+ 布尔/枚举状态（`df.unit.xml:1319-1481`）；`df-flagarray` 按枚举位图（`world.flags`、`historical_figure.flags`、`material.flags`、`history_event.flags`）；`unit_labor` 用 95 个 bool 的数组（`df.unit.xml:2976`）而非逐位，说明“位压缩”是选择性的而非教条。
3. **预计算查找表**：`world.map.distance_lookup[53][53]`（注释“precomputed rounded integer distances”，`df.world.xml:598-601`）；`world.math.approx[40]`（cos/sin ×10，1/40 圆）、`cos[181]`（100×cos 角度）、`hypot[11][11]`（`df.world.xml:613-622`）；`tiletype` 的 697 项枚举属性表本质是渲染/物理元数据查表（`df.d_basics.xml:6146-6155`）；`item` 上的 `spec_heat/ignite_point/melting_point/...` 缓存材料参数（`df.item.xml:480-486`）；`unit.body.size_info` 缓存 3D/2D/1D 尺寸（`df.unit.xml:2825-2832`）；`creature_raw` 预生成 profession 名称表（`df.creature.xml:1532-1535`）。
4. **惰性重算与脏标记**：`block_flags` 的 `update_temperature`/`update_liquid`/`repath_on_freeze`/`repath_on_melt`（`df.block.xml:4-11`）；`unit_flags2/3/4` 的 `calculated_nerves/bodyparts/insulation/inventory/body_part_relsize_computed/weight_computed/compute_health`（`df.unit.xml:1370,1394,1398,1410-1418`）；`item.flags.weight_computed`（`df.item.xml:488`）；`world.reindex_pathfinding`（`df.world.xml:717`）；`map_block_column` 的 `cave_column_rectangle` 缓存（`df.block.xml:350-375`）。
5. **空间/查找缓存**：`general_ref_unit.cached_index`、`general_ref_item.cached_index`、`histfig_entity_link.entity_vector_idx`、`unit.enemy.histfig_vector_idx`（见 6.3）；`map_block.walkable` 用“同值连通”避免存储完整路径，`path_tag` 用递增代次避免清表（`df.block.xml:282-293`）。
6. **流式卸载/分片**：`feature_map` 的 16×16 shell 按焦点加载卸载（`df.region.xml:823-842`）；`unit_handlerst.temp_save` 带 `has-bad-pointers` 标记供工具跳过扫描（`df.unit.xml:3177`、`SYNTAX.rst:456-462`）；`world.history` 大量分类向量、`historical_figure_info` 按需 profile 指针（见 5）——都是“把冷数据移出主对象”的手法。
7. **生成器自身的可扩展性**：26 个字段分片 `.inc` + 枚举/位域/构造函数分片，便于并行编译（见 7）。DFHack 侧 `tools/` 在 CI 中把新旧头文件的 `sizeof` 全量导出并比对（`tools/CMakeLists.txt:14-39`、`tools/compare-sizes.py:13-38`、`tools/generate-type-dump.py:9-28`），这是对“结构体膨胀/对齐变化”的自动化防护。
8. **并发**：`unit` 末尾有 `stl-mutex mtx`（`StructFields.pm:128-129` 支持 `stl-mutex`；`df.unit.xml:3139`）与 `stl-future`/`stl-condition-variable` 支持（`StructFields.pm:125-133`），说明 DF 本体对某些单位对象有锁保护；但仓库中大量字段注释“not sorted”“tries before binary search”“uninitialized”表明 DF 主要仍是单线程主循环 `[推断]`。`stl-shared-ptr`/`stl-weak-ptr` 用于 `unit_item_wrestle` 等共享对象（`df.unit.xml:2978`、`StructFields.pm:211-220`）。

## 9. 存档、序列化、数据驱动与 Mod

- **存档模型**：DF 的存档是二进制压缩流，仓库通过 vmethod 暴露其读写契约：`history_event.write_file(filecompressorst*)/read_file(filecompressorst*, int32_t loadversion)`（`df.history_event.xml:284-288`）、`building.write_file/read_file`（`df.building.xml:490-494`）、`cave_column`/`cave_column_rectangle`（`df.block.xml:342-346,369-373`）、`world_construction`（`df.world_construction.xml:70-74`）、`activity_event`（`df.activity.xml:119-123`）、`general_ref`（`df.reference.xml:164-168`）。`loadversion` 参数即按版本迁移钩子；`world.save_version`（`version_at_load`）与 `world.original_save_version`（`version_at_creation`，“DF version on which the world was first created”）区分“当前版本”与“世界创建版本”（`df.world.xml:686,735`）。`world.cur_savegame.world_header`（`shared_world_headerst`）与 `save_dir` 保存在存档上下文（`df.world.xml:737-744`）。`world.game_mode/game_type`、`gamemode_cansave`（“Ending the game saves its state back to world.dat or world.sav”）见 `df.game_v.xml:128`。`world.temp_save`、`unit_chunk`（unit_*.dat）与 `worldgen.next_unit_chunk_id/offset` 表明存档采用“分块文件 + 索引 id”的方式（`df.unit_chunk.xml:5-8`、`df.world.xml:691-694`）。
- **版本化与来源标注**：每个字段/类型可带 `since='v0.40.01'` 等版本属性（全仓 787 处，以 v0.40.01 最多 197 处）；`original-name` 记录 DF 符号/原字段名（17,784 处），用于在二进制符号变化时回溯。`SYNTAX.rst:47-53` 解释了代价：布局变化必须重编 DFHack，但“已知字段越多，越容易定位到底变了哪里”。
- **符号表（symbols.xml）驱动全局寻址**：不同 DF 版本/发行渠道有各自 `<symbol-table name='v0.53.17 win64 STEAM' os-type='windows'>`（`symbols.xml:126-`），以 `<binary-timestamp value='0x6AEA05A1'/>` 匹配 Windows EXE，或以 `<md5-hash>` 匹配 Linux/macOS（`SYNTAX.rst:670-676`）；内部含 `global-address` 与 `vtable-address` 若干（`symbols.xml:311-313` 示例）。`SYNTAX.rst:677-685` 允许 `base='lib.so'` 的相对偏移，并允许只给地址不给定义。`symbols_gen_windows.sh:53-59` 展示实际生成：`python pefile → TimeDateStamp`，`ruby df_misc/dump_df_globals.rb → offsets`，`ruby df_misc/scan_vtable.rb → vtables`，再写回指定表。`new-release.pl:17-80` 用 `winedump` 取时间戳、MD5 计算 hash、调用 `make-scans.sh` 并补丁 symbols。`match-vtables.pl` 则把 `all.csv`（逆向导出的类/虚方法表）与 `vtables-ext.txt` 对齐，校验 vtable 大小与参数字节数（`match-vtables.pl:9-60,110-128`）。
- **数据驱动 / Mod**：DF 的 raws（`creature_raw`、`material`、`entity_raw`、`itemdef`、`building_def`、`interaction`、`reaction`、`language` 等）在 `world.raws` 中以 `*_handlerst` 向量持久化（`df.world.xml:642-663`）；`mod_headerst` 记录 `id/version/dependencies/conflicts/flags/steam_*`，`mod_header_required_id_flag` 表示依赖先后顺序（`df.world.xml:2-46`）；`region_object_datast` 记录本世界实际加载的 mod 列表、自定义 raws 与 `mod_ids/mod_versions/mod_compatible_versions/mod_folder_paths` 加载顺序向量（`df.world.xml:99-172,165-170`）。`hash_rngst` 按子系统分 RNG（`df.d_basics.xml:2-6`）为确定性/可复现生成提供基础 `[推断]`。
- **对自研的直接启示**：如果自研游戏也用“数据驱动 + 反射”，可借用三件事——（a）结构定义文件带 `since`/`original-name` 做版本与来源追踪；（b）字段顺序即布局、偏移由编译器推导，避免手写偏移；（c）同一份定义同时生成运行时结构、序列化读写代码和编辑器/调试元数据。

## 10. 表现层与交互/网络

- **表现层**：本仓库不实现渲染，但用大量结构描述 DF 的字符/瓦片表现状态：`df.g_src.*.xml`（`graphics` 59 KB、`keybindings` 44 KB、`basics` 49 KB、`init` 18 KB、`renderer_2d`、`texture_handler`、`enabler` 等）定义了图形系统与键位；`df.d_interface.xml`（376 KB）是 UI 界面与冒险模式状态；`map_block_column.unmined_glyphs`、`map_block.fog_of_war`、`block_column_print_infost`（4 个字符 + 坐标）、`item.texpos/glove`、`unit.texpos[3][2]`/`portrait_texpos`、`material.wood_texpos/boulder_texpos/…`、`tiletype` 枚举的 `caption/shape/material/variant/special/direction` 属性表（`df.block.xml:377-381`、`df.unit.xml:3128-3131`、`df.material.xml:864-872`、`df.d_basics.xml:6146-6155`）都服务于瓦片/文本渲染。`df.g_src.graphics.xml` 与 `df.d_interface.xml` 属于表现/交互状态，与模拟状态在同一二进制对象图中（不是清晰分层），但可借助字段分组（`status/status2/enemy` 等）区分 `[归纳]`。
- **工具交互**：`code-helper name='describe'` 给外部工具提供对象摘要文本（`df.unit.xml:2610-2614`、`df.history_figure.xml:1047-1051`、`df.material.xml:832-833`）；`refers-to/index-refers-to/ref-target` 为结构浏览器提供超链接与按 ID 查找（`SYNTAX.rst:990-1033`）；`make-dt.pl` 从逆向 CSV 生成 Dwarf Therapist 所需的内存布局 ini（`make-dt.pl:51-90`）。这些说明 df-structures 不止服务 DFHack，也作为社区逆向工具（cl-linux-debug、Dwarf Therapist）的共享元数据枢纽（`SYNTAX.rst:687-699`）。
- **网络/多人**：不适用：仓库没有任何网络同步、预测回滚或多人协议定义；DF 是单机游戏。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

说明：以下均为“数据结构与生成方法”层面的迁移，不涉及抄 DF 代码/二进制；锚点给出依据，落地要点给可操作方案，代价为工程量估计 `[归纳]`。

### Must（强烈建议）

1. **字段顺序即内存布局的“单一定义源”数据结构 DSL + 代码生成**
   - 为什么：避免“定义、序列化、编辑器、调试器”多份不一致；`df-structures` 的 17,784 处 `original-name` 与 C++ 直出证明可维护。
   - 落地要点：定义 `struct/enum/bitfield/vector/ptr` 等描述（可用 YAML/JSON/自定义 XML），生成“运行时结构 + 序列化/反序列化 + 反射元数据（字段名/类型/偏移/版本）”。字段顺序即布局；普通字段禁止手写偏移；需要跳字节时显式 `padding`。
   - 锚点：`SYNTAX.rst:36-53`、`StructFields.pm:272-385`、`Common.pm:70-77`。
   - 代价：中（1–2 周做出最小可用生成器），与现有语言栈需适配。

2. **16×16 分块瓦片 + 位压缩的 tile 状态**
   - 为什么：DF 的 `map_block` 把瓦片平面数据都做成 16×16 固定数组，`tile_designation/occupancy` 32 位塞下十余项；在 WorldBox-like 的百万级瓦片上内存/缓存极友好。
   - 落地要点：`Block { tiletype[16][16] (u16), designation[16][16] (u32 位域), occupancy[16][16] (u32 位域), temperature[16][16] (i16), … }`；按 chunk 懒加载；`designation` 用位域（液体量 3 bit、液体类型 1 bit、生物群系 4 bit、挖掘 3 bit 等）；`occupancy` 复用同类位（建筑占用 3 bit、单位/物品/边缘水源/轨道等）。
   - 锚点：`df.block.xml:256-325`、`df.d_basics.xml:10998-11077`。
   - 代价：小（位域定义 + 访问器 1–2 天）。

3. **惰性重算 + 分块脏标记**
   - 为什么：DF 大量使用 `block_flags.update_temperature/update_liquid/repath_on_freeze`、`unit_flags*.calculated_*`、`compute_health`，把昂贵更新限制在变化的块/对象上。
   - 落地要点：块级 `u32 flags` 脏位（温度、液体、寻路、植被、光照）；对象级 `calculated_*` 位；主循环只消费“脏队列”而非全图扫描；`reindex_pathfinding` 类全局失效位。
   - 锚点：`df.block.xml:4-11`、`df.unit.xml:1370,1394,1398,1410-1418`、`df.world.xml:717`。
   - 代价：小到中（依赖主循环结构，但收益最高）。

4. **稳定的 ID 体系 + 每类独立递增 + 缓存索引**
   - 为什么：DF 对 unit/item/building/job/site/history_event/artifact 等均用 32 位全局 id + `instance-vector` + `key-field` + `find()` 二分；引用目标对象时用 `id + cached_index` 提速；对复合键用 `aux-value`。
   - 落地要点：每类实体 `u32 id`，全局 `Vec<Entity>` 按 id 有序（或 `HashMap<u32, idx>`）；跨引用存 `(id, cached_index)`（`cached_index` 初始 -1，命中则 O(1)，否则二分/哈希）；删除用 tombstone/延迟清理而非立即重排。
   - 锚点：`StructType.pm:43-102`、`df.reference.xml:368-372,422-426`、`df.world.xml:763-768`。
   - 代价：小。

5. **慢变量（属性/技能/需求/情绪）分层数据模型**
   - 为什么：DF 把“属性/技能”建模为 `value + max + improve/unused/rust/demotion counters + natural floor`；需求用 `focus_level(0..400) + need_level`，情绪用“思想事件 → 情绪强度 + 记忆（短期 8 / 长期 8 / 核心向量）”；这为效用 AI 与长期人格演化提供了低成本数值骨架。
   - 落地要点：角色 `attrs[6]`、`skills[?]`、`needs[~30]` 各占定长小数组；每个需求 `focus: i16, decay: i16`；情绪 `Mood { emotion_id: u16, strength: i16, thought_id: u16, thought_arg: i32, severity: i16, ttl: i32 }`；记忆固定环形 8 + 8，核心记忆变长；事件通过 `thought_type` 枚举映射到情绪参数（枚举属性表存 `color/divider` 等系数）。
   - 锚点：`df.unit.xml:1557-1569`、`df.creaturebody.xml:2-15`、`df.personality.xml:1326-1337,1374-1413,1438-1466,1487-1526`、`df.d_basics.xml:685-729`。
   - 代价：中（需要设计 thought/emotion 表）。

### Should（值得做）

6. **多态事件 + 聚合集合的历史日志**
   - 为什么：DF 的 `history_event` 基类只有 `year/seconds/flags/id`，100+ 子类承载具体字段；`history_event_collection` 把事件聚合成战争/战斗/旅程等叙事；`world_history` 维护按人物/角色/势力的索引向量用于快速查询与“传奇模式”展示。
   - 落地要点：事件表用 `type: u16 + common header + per-type 扩展表（SoA）` 或 `enum + union`；维护 `events_by_hf/events_by_entity/events_by_site` 倒排索引；集合（战争/远征/时代）作为高层记录引用事件 id 列表；事件带 `importance/era_importance` 与“是否隐藏”标志。
   - 锚点：`df.history_event.xml:153-292`、`df.history_collection.xml:28-280`、`df.history.xml:233-312`、`df.history.xml:191-231`。
   - 代价：中。

7. **“本体瘦 + 可选档案指针”的冷热数据分离**
   - 为什么：`historical_figure` 仅保留通用字段与三个链接向量，重内容在 `historical_figure_info` 的 13 个 `*_profile*` 指针；`unit` 的 health/ghost/army_info 也是可选指针。大量历史人物/尸体/离场单位不必常驻完整数据。
   - 落地要点：核心对象只放常用字段；对 `health/skills/relationships/books/reputation/…` 按需分配 profile；序列化时可写稀疏；LOD 导出/导入。
   - 锚点：`df.history_figure.xml:797-811,1021-1087`、`df.unit.xml:2716,3047,3081-3082`。
   - 代价：小到中。

8. **通用引用对象/双向链接层**
   - 为什么：DF 用 `specific_ref`（类型枚举 + 标记联合原始指针）与 `general_ref`（虚基类 + 每目标类型子类，含 id + cached_index）实现“任意对象互指 + 反查”，避免在每个对象里维护十几个多对多集合。
   - 落地要点：若自研用对象图，提供 `Ref { target_kind: u8, target_id: u32, cached_idx: u32 }` 存入源对象 `Vec<Ref>`，并在目标对象维护反向 `Vec<WeakRef>` 或全局倒排索引；比全量双向指针省内存、易序列化。
   - 锚点：`df.reference.xml:2-81,83-229`。
   - 代价：中（需要管理反向索引一致性）。

9. **“每次只重编数据、自动比对尺寸”的 CI 防线**
   - 为什么：DFHack 在 PR 中编译新旧两版头文件、导出全量 `sizeof(类型)` 差异并生成评论（`check-type-sizes.yml`、`tools/compare-sizes.py`），能在布局意外变化时立刻发现。
   - 落地要点：生成器输出 `type_sizes.json`（类型→size/align/字段偏移）；CI 对改动前后做 diff，超过阈值或涉及存档结构时要求更新 `save_version` + 迁移函数；schema 校验（XSD/JSON Schema）+ 生成器零错误 + 生成文件清单一致性检查。
   - 锚点：`.github/workflows/build.yml:12-34`、`.github/workflows/check-type-sizes.yml:1-134`、`tools/compare-sizes.py`、`data-definition.xsd:17-76`。
   - 代价：小到中（一次性基础设施）。

10. **枚举属性查找表（enum-attr / item-attr）**
    - 为什么：DF 把 `tiletype` 的 caption/shape/material/variant/special/direction、`emotion_type` 的 color/divider、`unit_labor` 的 caption/category、`lever_target_type` 的 building_type 等直接挂在枚举成员上，渲染/物理/UI 无需 switch，新增成员只改数据。
    - 落地要点：定义 `enum` 时声明 `attrs`（默认值、是否字符串、是否列表、可否用 key 名）；生成代码时输出 `key_table`、`attr_table[count+1]`（越界返回默认行）与 `attrs(value)`；数据表驱动 UI 与模拟参数。
    - 锚点：`Enum.pm:101-152,225-317`、`df.d_basics.xml:6146-6155`、`df.d_basics.xml:685-693`。
    - 代价：小（若已有 codegen，加一个 attr 表生成即可）。

### Nice（有余力再做）

11. **数据驱动的“历史/关系档案”结构**：`values[]/ethics[]/reputation/known_info/kills/books/curse` 等按需 profile，结合“角色行为→事件→记忆→人格变化”的闭环（`df.history_figure.xml:797-811`、`df.history_figure.xml:93-410` 各类 `*_profilest`）。
12. **定长堆 + 代次标记的寻路缓存**：`open_list_binary_heapst`（80,000 项）、`map_block.path_cost`（256/362 八方向代价）、`walkable`（连通域同值）、`path_tag`（递增代次）（`df.world.xml:174-194`、`df.block.xml:276-299`）。
13. **平行向量表达稀疏/批量数组**：如 `fish_races + fish_castes`、`art_image_ids + subids + chars + colors`，以 `aux-value`/`index-refers-to` 保持下标关系（`df.entity.xml:1514-1527,1574-1586`）。
14. **“工作订单 + 职位申请”经济式劳动分配**：`manager_order`（周期订单、条件链、上限工坊数）+ `job_postingst`/`job_applicationst` 优先队列（`df.workquota.xml:64-101`、`df.job.xml:1775-1795`）。
15. **流式世界瓦片（16×16 shell 按焦点加载）**：适合超大地图的“活跃区域高保真 + 其余抽象”双尺度（`df.region.xml:823-842`、`df.region_midmap.xml:107-119`）。

## 12. 避坑、失败教训与未竟之处

1. **没有许可证文件**：`README.md`/`SYNTAX.rst` 未声明许可证，仓库根无 LICENSE。直接复制 XML 内容或代码存在合规风险；应只借鉴公开文档描述的方法论，并在自研项目中独立实现 `[自述]`。
2. **“字段顺序即布局”的双刃剑**：任何新增字段/改类型都会改变所有后续字段偏移，所有依赖该结构的代码（包括存档格式）必须同步；DF 通过 `loadversion` 读写函数与 `save_version/original_save_version` 缓解（`df.history_event.xml:285-288`、`df.world.xml:686,735`）。DFHack 则用 PR 尺寸 diff 与与游戏联编测试兜底（`.github/workflows/build.yml`、`check-type-sizes.yml`）。如果自研存档直接 memcpy 结构体，必须把版本迁移与字段顺序约束写进流程，否则一次结构调整就会读坏旧档。
3. **“不是 compound，注意对齐”的坑**：`df.world.xml:572,642`、`df.item.xml:304` 等几十处注明逻辑分组不是真实嵌套结构，生成器只能靠内联展开碰运气；一旦编译器对匿名 struct 的对齐处理与 DF 不同（例如带虚表或非平凡成员的嵌套），布局立即错。自研用 codegen 时应显式区分“真子结构”与“仅为可读性的字段分组”（例如用注释/inline group 标记），不要依赖嵌套 struct 的隐式对齐 `[归纳]`。
4. **过载字段与联合的维护成本**：`job.specflag/specdata` 按 `job_type` 复用（`df.job.xml:1690-1715`）、`unit_preference` 的 `compound is-union='true'> not actually a union, just an int32`（`df.unit.xml:1508`）、`world_population` 的 `not actually a union, just race`（`df.regionpop.xml:17`）、`specific_ref.wrestle` 注释“not actually like this - second pointer should be outside this union”（`df.reference.xml:76`）。这些“逆向近似”会让代码生成器生成语义正确但注释自相矛盾的结构；自研若也做性能复用，必须把 union 的 tag 与字段表集中定义，避免长期歧义。
5. **上下文复用位域的可读性陷阱**：`tile_designation.dig/smooth` 在冒险模式变成 `line_of_sight/furniture_memory/item_memory`、`creature_memory/original_cave`（`df.d_basics.xml:11001-11002`）；`unit_flags1` 同一个 `important_historical_figure` 名字在 `flags1` 与 `flags2` 重复出现（`df.unit.xml:1361,1372`）；`unit_flags1` 有两处 `inactive(DEAD)` 同时表示死亡与离场。读代码时必须结合 `original-name` 与模式上下文。
6. **“guess/TODO/obsolete/未使用”大量存在**：全文检索 `guess/TODO/beware/obsolete/not actually` 等约 56 处（如 `df.unit.xml:2194` “wild guess: item ID?”、`df.unit.xml:2927` `comment='guess!'`、`df.material.xml:278` 附近与 `df.site.xml:25` 的 `obsolete`、`df.descriptor.xml:193-203` 的 `TODO` 占位位、`df.world.xml:196-197` 等 `-- Unused:` 注释、`df.dfhack.xml:579,606` “not actually used by codegen”）。这些是逆向工程的正常残留，但也说明**元数据本身有置信度差异**；自研引用时不能把带 `guess` 的语义当事实。
7. **没有类型的“真实生成器”**：本仓库不含世界生成/模拟算法，只有数据结构与枚举；把 `world_generatorst` 阶段名当作“算法步骤”会过度解读——它只说明 DF 有这些阶段，不说明每步如何实现。
8. **外部依赖链脆弱**：`symbols_gen_*.sh` 依赖 df_misc、metasm、Ruby、Python、pefile；`codegen.pl` 依赖 Perl 的 `XML::LibXML`、`XML::LibXSLT`；`new-release.pl` 依赖 `winedump` 与 `make-scans.sh`（仓库内未见该脚本，`new-release.pl:68`；`list.pl` 中亦未包含）。这些工具对现代环境/新平台的可移植性一般 `[归纳]`。
9. **分类索引可能不一致**：`world_history` 维护 `events_death`、`hf_teachers`、`hf_artists` 等大量派生向量，靠 `categorize/uncategorize`（`df.history_event.xml:277-278`）与 `add_to_classes`（`df.history_event.xml:289`）手工维护；`item.categorize` 注释“Add item to world.items.other.*”（`df.item.xml:684`）。一旦漏调，索引就与主表脱节——自研应尽量用“主表 + 按需过滤/倒排索引”而不是手工维护多个平行集合，或至少加断言校验 `[归纳]`。
10. **真实缺陷注释（触发条件可操作）**：
    - `unit_health_flags` 末尾注释“due to a field initialization bug, higher bits contain garbage”（`df.unit.xml:2226`）。触发条件：读取该位域未声明的高位（第 12 位及以上）并当作 0；存在未初始化的历史版本时高位可能为脏数据。对策：只判断已声明位，或先 `whole &= MASK`。
    - `history_event_war_site_tribute_forcedst.season` 注释“enum size currently mismatched”（`df.history_event.xml:396`）。触发条件：该字段声明 `base-type='int32_t'` 的 `season` 枚举，而 DF 实际/其它处 `season` 尺寸可能不是 4 字节；生成器已用 `base-type` 强制尺寸（`StructFields.pm:363-377`），但读该事件时要以防偏移错位复核 `df.history_event.xml:391-398`。
    - `df.unit.xml:3137` 的 `protected:` 只是 XML 纯文本注释，不是真实访问控制；`unit` 的 `pool_id`、`mtx` 在此之后（`df.unit.xml:3138-3139`），生成器对所有 class 成员统一标 `public:`（`StructFields.pm:766-768`）——不要误以为 C++ 生成物里会有 `protected:` 段。
    - `StructFields.pm:196-210` 两个显式 TODO：`stl-function` 只生成 `std::function<$item()>`、无法得到完整函数原型（`StructFields.pm:199`）；`stl-variant` 只处理单一类型（`StructFields.pm:209`）。触发条件：在 XML 中使用 `stl-function` 带参数/多类型 `stl-variant` 时，生成结果不完整。
    - `df.descriptor.xml:193-203` 的 `viewport_wall_flag`/`viewport_ramp_flag` 是 64 位占位位域，只有 `todo` 一个位，注释“TODO: defined in g_src/graphics.h”；触发条件：依赖这些标志位做渲染逻辑会读到未命名位。
    - `df.dfhack.xml:579,606` 注释“these are not actually used by codegen and are here only for reference”；`coord2d` 结构体带 `custom-methods='true'` 与“not a real structure”，其字段只为参考（`df.dfhack.xml:578-582`）。
11. **脚本链依赖外部缺失组件**：`new-release.pl:68` 直接 `system "./make-scans.sh '$path'"`，但仓库根目录并无 `make-scans.sh`（`ls` 不存在；`git ls-files` 亦无该文件 `[自述]`），它依赖仓库外的 df_misc 工具链；触发条件：直接运行 `new-release.pl` 会因找不到脚本失败。类似地 `symbols_gen_windows.sh:53-59` 依赖 `df_misc/dump_df_globals.rb`、`metasm`、`pefile` 与 Ruby/Python；`codegen.pl:15-23` 依赖 Perl 的 `XML::LibXML`/`XML::LibXSLT`。
12. **CI 尺寸比对的盲区**：`tools/generate-type-size-comment.py:20-24` 有一个特例：“ignore if all of the changes identified are new types”——若只有旧类型尺寸变化才报告；若变化被识别为“全是新增类型”（`old_size == 0`），结果被清空。触发条件：新增类型或某类型首次出现时不会产生 PR 警告；此外 `.github/workflows/check-type-sizes.yml:1` 仅在 `pull_request` 触发，直接 push 不跑尺寸比对。
13. **XSLT/生成器的硬失败条件（改 XML 时常见）**：`lower-1.xslt:21-23` 对未知标签 `terminate='yes'`；`lower-2.xslt:20-28` 对层级非法的字段/虚方法终止；`Common.pm:102,116` 重名类型/全局直接 `die`；`Common.pm:73-76` 非 `padding` 上写 `size/alignment/offset` 直接 `die`；`Enum.pm:55-57` 枚举值回退 `die`、`Enum.pm:79-81` 末值与首值+个数不符 `die`；`Bitfield.pm:52-54` 位域成员枚举 base-type 不一致 `die`；`StructFields.pm:307` `padding` 的 `size % alignment != 0` `die`；`lower-1.xslt:85-100` 要求 `df-other-vectors-type` 只能含 `stl-vector` 且键必须在枚举中存在且值非负。自研做 schema/生成器时，这些“早失败、带上下文”的校验值得借鉴。
14. **“元数据与真实内存镜像”的语义风险**：`df.world.xml:572,604,613,624,642` 等一系列 `not a compound...` 注释与 `df.item.xml:304` 的同类警告说明，逆向者往往只能确认字段顺序与总大小，无法确认子结构边界；`df.reference.xml:76` 的 wrestle 联合注释“second pointer should be outside this union”也是近似；`df.regionpop.xml:17` 与 `df.wilderpop.xml:12` 的“not actually a union, just race”说明生成器生成的 union 只是为了表达“两个同宽字段共享同一段存储”。触发条件：如果自研项目复制这些“假 union/假 compound”并依赖 C++ 类型语义（如联合赋值/嵌套对齐），可能得到与真实布局不同或语义误导的结果。
15. **模块/类型命名的历史包袱**：`original-name` 显示许多类型在一次改名后仍保留原始名（如 `world` 的 `original-name='worldst'`、`unit` 的 `unitst`、`job` 的 `jobst`、`history_event` 的 `history_eventst`）；字段亦如此（`world.map.map_blocks original-name='block'`、`block_events` 无改名、`cave_columns original-name='cave_column'`）。触发条件：按 `original-name` 检索上游 bay12 头文件时需同时试新旧名；`df.world.xml:2` 起 `bay12: ...` 注释给出了源符号名，可作为交叉验证。

## 12.1 不要照抄的清单

- **不要照抄 Perl/XSLT 两段式生成器栈**：`lower-1.xslt`/`lower-2.xslt` + Perl 模块组合在 2010 年代很实用，但 XSLT 难调试、依赖老旧 XML 库（`codegen.pl:15-16`）；可保留“规范化 IR → 生成”的分层，用单语言实现。
- **不要照抄“巨型多态对象”**：`unit` 约 548 行、`item` 有约百个虚方法（`df.item.xml:490-690`）、`building` 约 90 个虚方法（`df.building.xml:370-522`）、`history_event` 100+ 子类（`df.history_event.xml:294+`）；自研可按组件表/枚举 tag 组织，但保留“字段顺序元数据”与“薄多态接口”的思路。
- **不要照抄大量未初始化/坏指针的宽容处理**：`has-bad-pointers='true'`（`df.unit.xml:3177`）、`*_cache_vars`（`df.unit.xml:3133`）、注释 `uninitialized`（`df.job.xml:1738` 的 `maxdur`、`df.block.xml:241` 的 `layer_depth`）应改为显式的 `Option`/有效性位，并在调试构建中断言。
- **不要把 Lisp `code-helper` 嵌入核心数据定义**：`SYNTAX.rst:990-1033` 的 `describe/refers-to/index-refers-to/find-instance` 表达式依赖 cl-linux-debug 语义（`$`/`$$`/`_parent`），强耦合外部工具；自研可用简单路径/ID 表达式或外置脚本替代。
- **不要照抄“假 compound / 假 union”的表达**：`df.item.xml:304`、`df.world.xml:572`、`df.reference.xml:76`、`df.unit.xml:1508`、`df.regionpop.xml:17`；真实布局不确定时，应保留显式 `padding` 与 `[推断]` 标记，而不是用 union 掩盖。
- **不要照抄手工维护的平行索引集合**：`world_history` 的 `events_death`、`hf_teachers`、`hf_artists` 等由 `categorize/uncategorize/add_to_classes` 维护（`df.history_event.xml:277-289`）；自研应由主表派生或自动重建索引。

## 13. 关键源码导读路径

1. `README.md:13-27` — 从 `Memory.xml` 显式偏移表转向“字段顺序描述”的动机；“numeric data 只有全局对象地址”。
2. `SYNTAX.rst:16-53` — 设计权衡全文：布局稳定性、零开销访问、重编译代价；XML 总规范。
3. `SYNTAX.rst:155-176,267-327` — `struct-type`（`instance-vector`/`key-field`）、`refers-to/ref-target/aux-value`、标记联合（`union-tag-field/attr`）。
4. `SYNTAX.rst:364-567,569-685` — 容器重写规则、DF 专用容器、class/vmethod、global-object 与 symbol-table 语法。
5. `codegen.pl:43-54,70-163,200-253` — 主流程：解析+两遍 XSLT、类型/全局注册、渲染、写出分片/清理陈旧文件。
6. `Common.pm:70-122,225-270,298-350` — 禁止隐式 offset、重名检查、weak/strong 引用与头文件前向声明、原语表。
7. `StructFields.pm:119-248,272-385` — 字段类型分派与容器映射（`stl-bit-vector→vector<bool>`、`df-flagarray→BitArray`、`enum_field` 尺寸强制、`padding` 对齐拆分）。
8. `StructFields.pm:425-497,512-664,667-793` — 构造初值规则、字段元数据宏（`FLD` 种类/`EXTRA`）、`type_identity_for` 与 `_identity` 注册、26 分片。
9. `StructType.pm:43-102,104-192,211-347` — `emit_find_instance`（二分/向量查找）、虚表继承合并与 protected 占位、`df-linked-list`/`df-other-vectors`/`codegen-override`/custom methods。
10. `Enum.pm:24-73,77-318` 与 `Bitfield.pm:22-121` — 枚举 `key_table/attr_table/complex` 生成；位域 `whole/bits/Shift/Mask` 与 `bits[]` 元数据。
11. `lower-1.xslt:37-128` 与 `lower-2.xslt:20-79` — lowering 的两遍规范化与容器 `ld:item` 折叠。
12. `df.world.xml:517-789` — `world` 聚合根：全部 handler、`map`（`map_blocks`/`block_index` 三维指针表/`distance_lookup`）、`raws`、`history`、`features`、`pathfinder`；及 `df.world.xml:572,642` 的对齐警告。
13. `df.block.xml:228-326,387-418` — `map_block` 16×16 平面数组（designation/occupancy/path_cost/path_tag/walkable/temperature/lighting/liquid_flow）与 `map_block_column`（cave_columns、elevation、plants）。
14. `df.d_basics.xml:10998-11119` — `tile_designation`、`tile_occupancy`、`tile_liquid_flow` 位布局及配套枚举；`df.d_basics.xml:6146-6155` — `tiletype` 枚举与六个属性。
15. `df.unit.xml:2606-3153` — `unit` 全貌（flags1-4、关系、body/appearance、actions、counters、status、enemy、souls、jobs、vmethods）；`df.unit.xml:1319-1481,1557-1569,3160-3180` — 位域/技能/`unit_handlerst`。
16. `df.personality.xml:1326-1337,1374-1413,1438-1466,1487-1526` 与 `df.soul.xml:39-72` — 情绪/需求/记忆/人格与 soul 集合。
17. `df.history.xml:233-312`、`df.history_event.xml:153-292`、`df.history_figure.xml:797-811,1021-1087`、`df.history_collection.xml:28-130` — 世界历史、多态事件、历史人物与 profile、事件集合。
18. `df.reference.xml:2-81,83-229,368-372,422-426` — `specific_ref`/`general_ref` 引用体系与 `cached_index` 优化。
19. `df.job.xml:1690-1715,1725-1806`、`df.activity.xml:65-183`、`df.workquota.xml:64-101` — job/规格联合/职位申请堆/activity/manager_order。
20. `symbols.xml:122-130,311-313,3495`、`symbols_gen_windows.sh:35-60`、`match-vtables.pl:9-60`、`make-dt.pl:51-90`、`tools/compare-sizes.py`、`.github/workflows/build.yml`、`check-type-sizes.yml` — 版本符号、虚表匹配、外部工具产物与 CI 尺寸防线。

## 14. 局限与未验证项

- **只读范围**：本次仅阅读仓库内 XML、Perl/XSLT、脚本、文档与 CI 配置；未运行 `codegen.pl`（按纪律不运行仓库脚本），因此生成头文件的实际内容、编译耗时、生成物大小均未实测；`codegen.pl` 行号与逻辑基于源码静态阅读。
- **未逐文件通读全部 129 个 `df.*.xml`**：重点精读了 `df.world.xml`、`df.block.xml`、`df.unit.xml`、`df.item.xml`、`df.building.xml`、`df.job.xml`、`df.reference.xml`、`df.history*.xml`、`df.entity.xml`、`df.region.xml`、`df.region_midmap.xml`、`df.regionpop.xml`、`df.wilderpop.xml`、`df.site.xml`、`df.material.xml`、`df.creature.xml`、`df.personality.xml`、`df.soul.xml`、`df.activity.xml`、`df.workquota.xml`、`df.storage.xml`、`df.game_v.xml`、`df.event.xml`、`df.world_construction.xml`、`df.unit_chunk.xml`、`df.creaturebody.xml`、`df.d_basics.xml`（关键片段）、`df.dfhack.xml`、`df.functions.xml`、`df.d_init.xml` 的部分；`df.d_interface.xml`（376 KB）、`df.g_src.*.xml`、`df.adventure.xml`、`df.plotinfo.xml`、`df.site_realization.xml`、`df.army_controller.xml`、`df.interaction.xml`、`df.reaction.xml`、`df.language.xml`、`df.descriptor.xml`、`df.squad.xml`、`df.agreement.xml` 等 UI/冒险/子系统的细节未逐行覆盖，结论以结构与命名模式为主。
- **统计口径**：类型/字段计数由 `grep '^    <struct-type'` 等简单匹配得到，可能漏掉缩进异常或同名前缀的注释文本；属于近似值（误差很小）。`df.*.xml` 共 129 个文件、65,398 行来自 `wc -l`；`symbols.xml` 中 `global-address` 1149、`vtable-address` 5605 为 `grep -c` 计数。
- **推断项**：DF 运行时行为（如 dirty queue 的真实调度顺序、多线程使用、`unit_chunk` 的换出策略、`job_application_heap` 的具体比较函数、流式 shell 的加载边界）无法从数据结构定义直接验证，正文中已用 `[归纳]`/`[推断]` 标注，不应视为已证事实。
- **许可证/合规**：仓库无 `LICENSE` 文件，无法从本仓库确认授权条款；`README.md` 指向 DFHack 主仓库，真正许可可能在那里声明，但按纪律未访问其他仓库。
- **版本时效**：本地为单提交浅克隆，无法评估历史演进速度；`changelog.txt` 只记录仓库级结构变更，不含 DF 版本行为描述。`symbols.xml` 最新表到 `v0.53.17`（2026 年），`since` 最高见到 `v0.50.01`，不代表 DF 版本已停止更新。
- **文档与代码不一致处**：`SYNTAX.rst:500-506` 写 `<static-array>` 为 C++ 数组，而 `changelog.txt:45-48`（53.15-r3）说明代码生成已改用 `std::array`；`SYNTAX.rst` 若干示例中的行号/字段名与当前 XML 可能演进不一致；`df.world.xml` 等处的注释（如“not a compound, beware of alignment problems”）与生成器对匿名 compound 的处理存在语义差异，已在第 6.2/12 节说明。

## 15. 架构自测：十个必须能回答的问题

> 说明：df-structures 本身是“数据定义仓”，不含游戏主循环。以下问题按“若把本项目视作 DF 数据模型的事实规范，从这些 XML/生成器能还原出什么”来回答；凡是超出仓库证据的环节均标 `[归纳]`/`[推断]`，并给出锚点；不编造游戏内部函数名。

**(1) 入口到第一帧模拟的完整调用链？**
- 本仓库入口是 `codegen.pl`（`codegen.pl:27-31` 读取 `ARGV[0..2]`，`codegen.pl:43-54` 收集 `df.*.xml` 并经 `lower-1.xslt`/`lower-2.xslt`），它生成头文件与元数据（`codegen.pl:87-163,200-253`），不执行游戏。
- “到第一帧”的运行时链条只能由符号表与全局对象推断：`symbols.xml:126-145` 按版本/平台提供 `global-address name='world'` 等地址 → DFHack 的 `InitGlobals()`（由 `codegen.pl:142-162` 生成，`INIT_GLOBAL_FUNCTION_ITEM` 逐项填写 `df::global::*`）把全局指针指向 DF 进程内存 → 全局时间状态由 `df.game_v.xml:36-64` 的 `cur_season/cur_season_tick/cur_year/cur_year_tick/cur_year_tick_advmode` 与 `df.game_v.xml:175` 的 `pause_state` 表达；`df.game_v.xml:58-61` 的 `process_dig/process_jobs` 注释“Requests ... to be processed next frame”说明下一帧要处理什么由全局布尔驱动 `[归纳]`；`world.frame_counter`（“increases by 1 every time . is pressed”，`df.world.xml:719`）表明帧推进与输入回合绑定。`[归纳]` 更接近“事件驱动回合”而非固定 60fps 连续模拟。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
- 仓库不暴露 tick 函数；只能从数据结构与注释还原“顺序线索”：①时间/季节推进 `cur_year_tick`（`df.game_v.xml:63-64`）；②全局请求位 `process_dig`（`df.game_v.xml:58-59`）→ 块级 `designation` 位（`tile_designation.dig`，`df.d_basics.xml:11001`）与 `job` 生成（`job.job_type`，`df.job.xml:1733`）；③`job_handler` 通过 `job_postingst`/`job_application_binary_heapst` 分配申请人（`df.job.xml:1775-1805`）；④单位 `unit.actions` 逐个执行 `unit_action_*`（`df.unit.xml:2873-2874,949`），`job.completion_timer` 倒计时（`df.job.xml:1737`）；⑤温度/流体/寻路等脏块由 `block_flags.update_temperature/update_liquid/update_liquid_twice` 与 `world.pathfinder.heap` 处理（`df.block.xml:4-11`、`df.world.xml:723-733`）；⑥`world.history.events` 的 `categorize/uncategorize` 维护死亡索引（`df.history_event.xml:277-278`），年度日程 `world_yearly_schedulest[336]` 处理出生/死亡/婚育（`df.world.xml:455-474`）；⑦UI/渲染读 `map_block.tiletype/designation/occupancy` 与 `unit_health_info` 等（`df.block.xml:256-270`、`df.unit.xml:3142-3145`）。具体先后与频率只有 DF 本体可见，`[推断]` 各系统由“全局标志/脏位/按日槽位”松散驱动，而非显式系统注册表。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 若指“DF 本体新增 raws 数据”：数据实现不在本仓库；本仓库只定义持久化结构：新物种写 `creature_raw`（`df.creature.xml:1487-1568`），新建筑定义 `building_def`（`df.building.xml`、`world.raws.buildings`，`df.world.xml:656`），新物品定义 `itemdef`（`df.world.xml:651`、`df.itemdef.xml`），新材料 `material`（`df.material.xml:765-878`），新事件类型要加 `history_event_type` 枚举项（`df.history_event.xml:2-145`）并在 `history_event` 下新增子类（`df.history_event.xml:153-292`），新工作类型加 `job_type`（`df.job.xml:71-1459`），新瓦片加 `tiletype` 枚举及 `enum-attr`（`df.d_basics.xml:6146-6155`），新劳工加 `unit_labor`（`df.d_basics.xml:11147` 起），并在 `world.raws` 的对应 handler 加向量（`df.world.xml:642-663`）。Mod 加载由 `mod_headerst`（`df.world.xml:13-46`）、`object_loaderst.load_object_stage_type`（`df.world.xml:313-337`）、`prepare_rod_stage_type`（`df.world.xml:366-430`）与 `region_object_datast`（`df.world.xml:99-172`）的 stage 枚举/加载顺序向量描述；具体注册代码在 DF 本体与 DFHack 插件，不在本仓库。
- 若指“本仓库新增/修改一个数据结构的流程”：在 `df.*.xml` 加 `<struct-type>`/`<class-type>` 等 → 满足 `data-definition.xsd`（`.github/workflows/build.yml:19-23`）→ `codegen.pl` 无错生成（`.github/workflows/build.yml:24-28`）→ `list.pl` 清单一致（`.github/workflows/build.yml:29-33`）→ PR 尺寸比对（`check-type-sizes.yml`）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
- 感知：`unit.enemy` 存 `gait_index`（`df.unit.xml:3069`）、`attack_awareness`（`df.unit.xml:3071`）、`detection_info`（`df.unit.xml:3073`）、`opinion_info`（`df.unit.xml:3089`）、`travel_log`（`df.unit.xml:3091`）、`motor_nervenet/sensory_nervenet`（`df.unit.xml:3102-3103`，后者注释“0 blocks pains, nausea”）、身体部件 `body_part_useable`（`df.unit.xml:3105`）；世界侧 `army` 用 `sense_creature_classes/tracking_rating/sneak_rating/smell_trigger/odor_level`（`df.army.xml:82-86`）。
- 需求/情绪/目标：`unit_personality.needs`（`df.personality.xml:1510`）→ `focus_level/need_level`（`df.personality.xml:1411-1412`）→ `current_focus/undistracted_focus`（`df.personality.xml:1522-1523`）→ `emotions`/`dreams`（`df.personality.xml:1490-1491`）→ `stress`（`df.personality.xml:1503`）；`personality_goalst`（`df.personality.xml:1343-1349`）保存 `type:goal_type`、`parent_id`、`accomplished` 标志。
- 选工作：`unit.status.labors[unit_labor]`（`df.unit.xml:2976`）限定可做劳工；`job.job_type` 与 `jobvalue[job_type]/jobvalue_setter[job_type]`（`df.game_v.xml:21-26`）提供全局/个体权重线索 `[归纳]`；`job.material_category`、`job.job_items`（`job_reqst`）与 `job.items`（`job_item_ref*`）表达需求物；`job_handler.postings` + `job_application_heap {applicant*, posting_index, value}`（`df.job.xml:1775-1795`）竞争上岗。
- 执行：`unit.job.current_job`（`df.unit.xml:2782`）→ `unit.actions`（`stl-vector<unit_action*>`，`df.unit.xml:2873`）→ `unit.path`（`dest/goal/path: coord_path`，`df.unit.xml:2637-2643`）配合 `map_block.path_cost/path_tag/walkable`（`df.block.xml:276-299`）与 `world.pathfinder`（`df.world.xml:723-733`）；工作进度由 `job.completion_timer`（`df.job.xml:1737`）与 `job.recheck_cntdn`（`df.job.xml:1751`）推进。
- 完成后：`unit.status.recent_job_area/recent_jobs`（“up to 50 locations where jobs were performed recently”，`df.unit.xml:2995-2998`）、`unit.job.satisfaction`（`df.unit.xml:2761`）、`job.expire_timer`（`df.job.xml:1749`）、`job.order_id` 回写 `manager_order`（`df.job.xml:1772`）；技能经验写 `unit_skill.experience`（`df.unit.xml:1563`）；若涉及情绪/伤害则走 1.5 节的链路。具体“思考/效用评分”函数在 DF 本体，本仓库只给出上述状态字段 `[推断]`。

**(5) 实体如何存储、索引、查找、销毁？**
- 存储：各实体类堆分配，全局 handler 以 `stl-vector<指针>` 持有（`unit_handlerst.all/active/other/temp_save`，`df.unit.xml:3168-3180`；`artifact_handlerst.all/order_load`，`df.item.xml:2502-2506`；`flow_guide_handlerst`，`df.flow.xml:90-93`；`entity_population` 用向量，`df.world.xml:703`）。非活跃单位按 `unit_chunk`（100/块）与 `temp_save` 管理（`df.unit_chunk.xml:3-13`、`df.unit.xml:3177`），历史人物档案在 `historical_figure_info*`（`df.history_figure.xml:797-811`）。
- 索引：`instance-vector` + `key-field='id'` 生成 `find(id)` 二分查找（`StructType.pm:43-102`；`df.unit.xml:2606`、`df.item.xml:459-460`、`df.entity.xml:1406-1407`、`df.history_figure.xml:1021`、`df.history_event.xml:153-154`、`df.activity.xml`/`df.workquota.xml:103` 等）；引用处缓存下标 `cached_index`（`df.reference.xml:371,425`、`df.unit.xml:3096`、`df.history_figure.xml:815`）。
- 查找：除 `find(id)` 外，`ref-target`/`refers-to`/`index-refers-to` 提供语义查找表达式（`SYNTAX.rst:267-289,483-495`）；`world_history` 有 `hf_*` 多组分类向量（`df.history.xml:280-303`）与 `event_collections.other[18]`（`df.history.xml:244-249`）。
- 销毁：`unit_flags2` 的 `cleanup_1/2/3/4`（“Must be forgotten…”“Must be deleted”“Recently forgotten”“Marked for special cleanup as unused load from unit block on disk”，`df.unit.xml:1377-1379,1392-1393`）、`unit_flags4` 的 `has_announced_stuck` 等清理标志；`world_history.deleted_hfid` 与 `do_not_remove_from_vector`（`df.history.xml:304-306`）；`job_posting_flag.dead`（`df.job.xml:1775-1777`）与 `job_postingst.job` 注释“bad if dead flag is set”（`df.job.xml:1781`）；`wilderpop_flag.already_removed`（`df.wilderpop.xml:5`）。`[归纳]` 销毁主要是“置标志 + 延迟从向量/链表中移除/保留槽位”，配合 id 永不复用。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
- 格级：`map_block.path_cost[16][16]`（`256×cost` 直 / `362×cost` 斜，即八方向代价；`df.block.xml:276-281`）、`path_tag[16][16]`（递增代次避免清表；`df.block.xml:282-287`）、`walkable[16][16]`（连通域/方向可走标记；`df.block.xml:288-293`）、`map_edge_distance[16][16]`（到边缘近似距离；`df.block.xml:294-299`）；块级 `open_list_binary_heapst.boundary_heap[80000]` + `heap_count`（最小堆开放列表；`df.world.xml:174-194`）；`world.pathfinder` 有 `pathstart/pathclear/direction_start/direction_clear/next_levelmap`（`df.world.xml:723-733`）；`block_flags.repath_on_freeze/melt` 在温度跨 10000 时置 `reindex_pathfinding`（`df.block.xml:8-11`、`df.world.xml:717`）。`region_weather` 云移动按 10 ticks 一步（`df.region_weather.xml:29-31`）。
- 世界级：`world_data` 有 `smm_pathing_data`（`df.region.xml:819`）、`region_map` 2D 指针数组（`df.region.xml:802-804`）、`feature_map` 16×16 shell 流式（`df.region.xml:823-842`）；`army` 用两段路径向量 `block_path_x/y` 与 `path_x/y`（`df.army.xml:72-75`）；`region_midmap` 用 `site_map_travel_dir[48][48]`（`df.region_midmap.xml:245`）与 `temp_path_map[16][16]`（`df.region_midmap.xml:250-252`）。
- 复杂度 `[推断]`：块内寻路为 256 格上的 A*（堆 80,000 足以覆盖多块/多实体）；跨块用块级连通标记与区域级路径缓存；实体定位用 id 二分 O(log n) 或缓存 O(1)。仓库不含算法代码，无法给出实测复杂度。

**(7) 世界如何生成、随机性/种子如何管理？**
- 阶段：`world_generatorst.state` 的 `Initializing → PreparingElevation → SettingTemperature → RunningRivers → FormingLakesAndMinerals → GrowingVegetation → VerifyingTerrain → ImportingWildlife → RecountingLegends → Finalizing → Done`（`df.region.xml:864-877`）；`num_rejects/skip_reject/reject_type` 按 `map_reject_type` 记录拒绝原因（`df.region.xml:878-881`）；`prehistory_*` 布尔位记录史前阶段（`df.region.xml:917-927`）；`geo_layers[100]/placement_freq[100]/placement_parent[100]` 表达地层放置（`df.region.xml:887-889`）；`entities`/`sites` 为生成中与最终实体/地点（`df.region.xml:899-901`）。
- 种子：`world_generatorst.last_seed/last_history_seed/last_name_seed/last_creature_seed` 分存子种子（`df.region.xml:910-915`）；`world.history_rng` 独立（`df.world.xml:699`）；`game_g`/`game_v` 另有 `hash_rng/play_rng`（`df.game_g.xml:11-12`）；`hash_rngst{splitmix64_state, s[2]}`（`df.d_basics.xml:2-6`）；`world_site.seed/first_seed`（“random”，`df.site.xml:338-339`）、`region_midmap` 的 `seed[16][16]`（`df.region_midmap.xml:121-123`）、`region_edge_datast` 的 `lr_edge_seed/ud_edge_seed/square_seed`（`df.region.xml:543-545`）、`world_data.feature_map_seed`（`df.region.xml:807`）说明**种子是分层的**（世界级→区域/地点级→瓦片级）`[归纳]`。`world.random_object_info`/`random_object_batchst` 把随机对象按 inorganic/plant/item/creature/entity/reaction/interaction/language 分批编号（`df.world.xml:49-73,707`）。
- 具体噪声/侵蚀/板块算法不在此仓库。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
- 覆盖：`world` 聚合根（`df.world.xml:517-789`）下所有 handler/向量；版本字段 `world.original_save_version`（“DF version on which the world was first created”，`df.world.xml:686`）与 `world.save_version`（`version_at_load`，`df.world.xml:735`）；`world.cur_savegame.save_dir`/`world_header`（`df.world.xml:737-744`）；`region_headerst.last_id` 的 40+ `max_*_id`（`df.region.xml:489-527`）；各多态对象的 `write_file(file_compressorst*)/read_file(file_compressorst*, loadversion)`（`df.history_event.xml:284-288`、`df.building.xml:490-494`、`df.reference.xml:164-168`、`df.activity.xml:119-123`、`df.block.xml:39-54` 等）；`history_event_collection` 的相同虚方法（`df.history_collection.xml:47-51`）；`world_construction`/`world_construction_square`（`df.world_construction.xml:23-27,70-74`）；`flow_guide`（`df.flow.xml:61-65`）。`event_handlerst` 的 `temp_save_*` 向量注释“THESE ARE USED DURING SITE SAVE/LOAD”（`df.event.xml:234-244`）；`flow_guide_handlerst.temp_save`、`army_handlerst.order_load`、`artifact_handlerst.order_load` 都带 `has-bad-pointers='true'`（`df.flow.xml:92`、`df.army.xml:100`、`df.item.xml:2505`）。
- 一致性方式 `[归纳]`：①`loadversion` 逐对象迁移；②全局 `save_version`；③`region_headerst.last_id` 重设 `*_next_id` 防 ID 复用；④`*_order_load`/`temp_save` 保存“加载顺序/待恢复指针”；⑤`df.unit_chunk`（unit_*.dat）分块文件；⑥`world_header` 内嵌 `shared_world_headerst`。`world.do_not_remove_from_vector` 与 `deleted_hfid` 维持索引稳定。没有看到 checksum/事务日志类机制 `[推断]`。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
- 规模证据：129 个 XML、65,398 行、1,139 struct + 960 class + 672 enum + 551 bitfield；最大 `unit`/`building`/`item`/`world` 结构数百字段；`tiletype` 697 项、`unit_thought_type` 282 项、`job_type` 259 项、`emotion_type` 170 项。`[推断]` 对 DF 本体，瓶颈在“大量单位 × 大量字段/关系”的 CPU 缓存局部性与每 tick 全量扫描，以及 `history_event/historical_figure` 的历史膨胀。
- 作者手段（证据）：①16×16 分块 + 固定数组（`df.block.xml:256-325`）；②位压缩（`tile_designation/occupancy`、`unit_flags1..4`、`df-flagarray`）；③预计算表（`distance_lookup[53][53]`、`math.cos[181]`、`tiletype` 属性表、`item.precalc_temp_*`，`df.world.xml:598-622`、`df.item.xml:480-486`）；④脏位/惰性重算（`block_flags`、`unit_flags2/3/4.calculated_*`、`compute_health`）；⑤嵌入/定长堆（`open_list 80000`、`job heap 2000`、`unit_context_block 200`、`unit_chunk 100`）；⑥`cached_index` 与 `find()` 二分；⑦冷热分离（`historical_figure_info` 指针 profile、`unit_chunk` 分块换出、`unit_handlerst.temp_save`）；⑧流式 feature shell（`df.region.xml:823-842`）；⑨构建侧 26 个字段分片 `.inc`（`StructFields.pm:795-800`、`codegen.pl:224-232`）与 CI 尺寸 diff（`check-type-sizes.yml`）。没有本仓库内实测数字。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- 对 DFHack 插件（本仓库的消费方）：不改 DF；新增 C++/Lua 插件使用生成的 `df::` 类型与 `df::global::world`（`codegen.pl:109-163`）；扩展点包括：`world` 的 handler 向量（如 `world.units.all`，`df.world.xml:525`）、`unit`/`item`/`building` 字段与虚方法（可调用 DF 自身方法，如 `item::setSubtype/setMaterial/adjustTemperature`，`df.item.xml:495-497,570-573`）、`tile_designation/tile_occupancy` 直接改瓦片状态（`df.d_basics.xml:10998-11077`）、注入/修改 `history_event` 与 `historical_figure`（`df.history_event.xml:153-292`）、通过 `general_ref/specific_ref` 建立新关系（`df.reference.xml`）、新 `job`/`activity_event`（`df.job.xml:1726`、`df.activity.xml:101`）、Mod 加载钩子（`df.world.xml:13-46,341-364`）。
- 对本仓库自身（逆向元数据扩展）：若 DF 新版本改了结构，只需在对应 `df.*.xml` 改字段/类型，`codegen.pl` 重生成；新符号写入 `symbols.xml` 对应 `symbol-table`（`symbols.xml:122-126`）；`codegen-override`（`StructType.pm:234-242`）与 `custom-methods`（`StructType.pm:297-313`）允许局部手写绕过自动生成；`code-helper` 允许外挂 Lisp 表达式（`SYNTAX.rst:990-1033`）。若要在 DF 本体加玩法，仓库无法告诉；最小侵入面应落在 DFHack 插件对 `world/unit/item/building/history_event` 的读写上 `[推断]`。
