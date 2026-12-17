# 36-df-structures 逐文件精读台账（READING_LOG）

> 口径说明：`全文` = 用 Read 或 `sed` 覆盖该文件 100% 行；`分段` = 用 Read 读取关键区段全文（通常 ≥40% 核心内容）并对全文件做 `grep` 定位；`检索` = 仅对全文件做 `grep`/`sed` 抽样。行数为 `wc -l` 实测值。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `README.md` | 27 | 全文 | 项目定位 | ① 从 `Memory.xml` 显式偏移表转向“按字段顺序描述”的动机；② 数值数据只剩全局对象地址 | `README.md:13-27` |
| `SYNTAX.rst` | 1223 | 全文 | 元语言规范 | ① struct/class/enum/bitfield/container/global/symbol 全部语法；② `refers-to/ref-target/aux-value` 的 Lisp 超链接语义；③ 标记联合与指针/容器重写规则 | `SYNTAX.rst:16-53,155-176,267-327,364-567,569-685` |
| `codegen.pl` | 256 | 全文 | 生成主程序 | ① 通配 `df.*.xml` + 两遍 XSLT lowering；② 类型/全局登记→渲染→写 `.h`/`.inc`/`codegen.out.xml`；③ 清理上次存在本次未生成的文件；④ 26 个字段分片 | `codegen.pl:43-54,87-163,200-253` |
| `Common.pm` | 571 | 全文 | 生成器公共设施 | ① 禁止普通字段写 offset/size/alignment；② weak/strong 引用与前向声明；③ `generate_field_table` 与 `struct_field_info_extra` | `Common.pm:70-77,225-270,298-350,531-569` |
| `Enum.pm` | 332 | 全文 | 枚举生成 | ① 自动/显式值检查；② `key_table`、`attr_table`、`ComplexData`；③ `enum-attr`/`item-attr` 属性查找表 | `Enum.pm:24-73,77-318` |
| `Bitfield.pm` | 128 | 全文 | 位域生成 | ① `union{whole; bits}` + `Shift`/`Mask` 枚举；② `bitfield_item_info bits[bit_count]` 元数据；③ 成员枚举 base-type 一致性检查 | `Bitfield.pm:22-121` |
| `StructFields.pm` | 802 | 全文 | 结构字段生成 | ① 按 `ld:meta` 分派字段类型；② 容器→STL 映射与 `df-flagarray→BitArray`；③ 构造初值规则；④ `FLD(...)` 元数据与 `_identity` 注册；⑤ 26 分片 | `StructFields.pm:119-248,272-385,425-497,512-793` |
| `StructType.pm` | 349 | 全文 | 结构/类生成 | ① `instance-vector`+`key-field` 自动生成 `find/binsearch_index`；② 虚表按继承合并；③ `df-linked-list`/`df-other-vectors`/custom methods/codegen-override | `StructType.pm:43-102,104-192,211-347` |
| `lower-1.xslt` | 451 | 全文 | XSLT lowering 第一遍 | ① 统一 `ld:field`/`ld:global-type`；② 展开 `df-linked-list-type` 与 `df-other-vectors-type`；③ 原语表与未知标签终止 | `lower-1.xslt:37-139,189-240` |
| `lower-2.xslt` | 91 | 全文 | XSLT lowering 第二遍 | ① 非法字段/虚方法终止；② 容器子元素折叠为 `ld:item`；③ 多子字段聚合为匿名 compound item | `lower-2.xslt:20-79` |
| `df.world.xml` | 797 | 全文 | 世界聚合根 | ① `world` 的 48+ handler 与 `map/raws/history/worldgen/cur_savegame`；② `map_blocks` 与三维 `block_index`、`distance_lookup[53][53]`、math 预计算表；③ `world_yearly_schedulest[336]` 年度日程；④ `features` 平行向量；⑤ “not a compound”警告 | `df.world.xml:13-46,517-789,572,598-622,455-474` |
| `df.block.xml` | 426 | 全文 | 地图方块与位域 | ① `map_block` 16×16 数组与 `map_block_column`；② `block_flags` 脏位；③ `block_square_event` 多态事件层；④ `tile_bitmask`/16×16 溅射表 | `df.block.xml:2-24,38-211,228-326,387-418` |
| `df.reference.xml` | 492 | 全文 | 跨对象引用体系 | ① `specific_ref` 标记联合指针；② `general_ref` 虚基类子类族；③ `cached_index` 查找优化；④ `specific_ref_type` 的 `union_field` 枚举属性 | `df.reference.xml:2-81,83-229,368-372,422-426` |
| `df.soul.xml` | 80 | 全文 | 灵魂/属性/技能/人格挂载 | ① `unit_soul` 承载属性/技能/偏好/人格；② `practical_experiencest` 表演技能向量 | `df.soul.xml:32-72` |
| `df.regionpop.xml` | 72 | 全文 | 世界级种群 | ① `world_population_type` 9 类；② `count_min/count_max/temp_num`；③ `world_population_ref` 跨尺度定位与 `refers-to` 代码助手 | `df.regionpop.xml:2-64` |
| `df.wilderpop.xml` | 41 | 全文 | 局部种群 | ① `wilderpop_flag`（discovered/extinct/removed/need_offload）；② `local_population` 数量与 `world_population_ref` | `df.wilderpop.xml:2-38` |
| `df.unit_chunk.xml` | 23 | 全文 | 单位分块存档 | ① `unit_chunk.units[100]`，每项 `{items*, unit*}`；② `unit_chunk_handlerst.all` | `df.unit_chunk.xml:3-13` |
| `df.storage.xml` | 73 | 全文 | 搬运/桶箱统计 | ① `storage_handlerst` 的 `num_jobs/num_haulers[10]`；② 桶/箱类型与 `index-refers-to` 索引到植物/生物/材料 | `df.storage.xml:3-72` |
| `df.workquota.xml` | 114 | 全文 | 经理订单/生产配额 | ① `manager_order` 的周期、条件链、上限工坊；② `logic_condition_type` 6 种比较；③ `manager_order_condition_item` 需求物品描述 | `df.workquota.xml:2-109` |
| `df.world_construction.xml` | 113 | 全文 | 世界级道路/隧道/桥/墙 | ① `world_construction` 虚方法族；② `world_construction_data.map` 二维块指针 + `list` 向量 + `next_id` | `df.world_construction.xml:10-105` |
| `df.history.xml` | 320 | 全文 | 世界历史/纪元/阴谋 | ① `world_history` 事件/人物/分类索引向量；② `era_type` 与纪元判定；③ `intrigue`（谈判/腐蚀）；④ `relationship_event` 1024 批次平行数组 | `df.history.xml:191-312,53-89,166-174` |
| `df.region_weather.xml` | 41 | 全文 | 邪恶天气 | ① 云/雨类型；② 每 10 ticks 移动/衰减；③ 世界坐标与 `region_id` | `df.region_weather.xml:2-33` |
| `df.flow.xml` | 101 | 全文 | 流体/烟雾/物品云 | ① `flow_type` 14 类；② `flow_info` + `flow_reuse_pool` 复用池；③ `flow_guide`（TrailingFlow/ItemCloud，`line[15]`） | `df.flow.xml:2-93` |
| `df.army.xml` | 109 | 全文 | 军队/世界行军 | ① `army` 两段路径（块坐标+世界坐标）；② `army_nemesisst` 抽象成员（需求/感知/坐标）；③ `army_nemesis_flag` | `df.army.xml:2-101` |
| `df.event.xml` | 253 | 全文 | 世界事件监控器 | ① `event_handlerst` 全部监控向量与 `temp_save_*`；② `fire` 温度常量 10508/10000/10708；③ `vermin`/`construction`/`embark_feature`；④ 海浪 `vis_duration` 初值 120 | `df.event.xml:15-245` |
| `df.game_v.xml` | 365 | 全文 | 全局变量与时钟 | ① `cur_year/cur_season/cur_year_tick`、`pause_state`；② `process_dig/process_jobs` 下一帧标志；③ `*_next_id` 全局 ID 水位 41 个；④ `jobvalue/jobvalue_setter[job_type]`；⑤ `cur_rain[1280]/cur_snow[256]/weather[5][5]`；⑥ debug_* 开关 | `df.game_v.xml:21-64,175,284-345` |
| `df.history_collection.xml` | 294 | 全文 | 事件集合（战争/战斗/演出等） | ① 集合基类虚方法与 `events/collections` 向量；② `_battlest` 平行向量；③ `_theftst` 被盗物品平行向量；④ 演出/竞赛/游行 occasion/schedule 观测值 | `df.history_collection.xml:28-286` |
| `df.region_midmap.xml` | 287 | 全文 | 中观地图 | ① 17×17 biome/elevation；② 边缘 4 角 4 边归属与注释规则；③ 跨瓦片河流数组；④ `midmap_place` `stl-map`（键 int16[2]，不存档）；⑤ `loadarea_*` | `df.region_midmap.xml:30-119,121-278` |
| `df.unit.xml` | 3188 | 分段 | 单位（核心） | ① `unit` 全身字段/4 组 32 位 flags/body/appearance/health/enemy；② `unit_skill`/`unit_attribute` 成长衰变；③ `unit_health_info` 与 `unit_wound_layerst` 伤害/医疗模型；④ `unit_flags` 清理标志与位域垃圾注释；⑤ `unit_handlerst` 容器 | `df.unit.xml:1291-1481,1557-1569,1853-1882,1972-2026,2089-2112,2211-2246,2606-3153,3168-3180` |
| `df.personality.xml` | 1536 | 分段 | 思想/情绪/需求/记忆/人格 | ① `emotion_type` 170 项带 color/divider；② `need_type` 30 项与 `focus_level(400)/need_level`；③ 短期 8+长期 8+核心记忆；④ `current_focus/undistracted_focus`；⑤ `unit_thought_type` 282 项 | `df.personality.xml:119,1326-1337,1374-1413,1438-1466,1482-1526` |
| `df.item.xml` | 2514 | 分段 | 物品/神器 | ① `item` 基类与约百个虚方法；② 材料参数预计算缓存字段；③ `artifact_record` 独立档案与三类 claims；“none of these are actual compounds”警告 | `df.item.xml:304,459-690,2462-2506` |
| `df.building.xml` | 3017 | 分段 | 建筑 | ① `building` 矩形/占用图/`relations` 未排序；② 约 90 个虚方法（建造阶段、占用、存储、温度、电力、可见性）；③ `world_data_id/site_id/location_id` 溯源 | `df.building.xml:323-522` |
| `df.job.xml` | 1814 | 分段 | 任务/职位/申请 | ① `job_type` 259 项；② `job` 链表节点 + `specflag/specdata` 重载联合；③ `job_postingst` + `job_application_binary_heapst[2000]`；④ `job_handler` | `df.job.xml:71-1459,1690-1715,1725-1806` |
| `df.entity.xml` | 1833 | 分段 | 历史实体/文明 | ① `historical_entity` 与 `resources`（武器/材料/动植物/艺术缓存）；② `values[64]`、`ethic[]`、`permitted_skill[job_skill]`；③ `relations`（已知地点/神祇/外交/运输链接） | `df.entity.xml:1406-1605` |
| `df.history_event.xml` | 1797 | 分段 | 多态历史事件 | ① `history_event_type` 134 项；② 基类仅 4 字段 + 30+ 虚方法（查询/关联/文案/读写）；③ 子类如战争攻击/被毁/被劫掠字段；④ “enum size currently mismatched”注释 | `df.history_event.xml:2,153-292,340-419` |
| `df.history_figure.xml` | 1095 | 分段 | 历史人物与 profile | ① `historical_figure` 本体与三类 links；② `historical_figure_info` 13 个可选 profile 指针；③ `body_profilest`/`kills`/`state_profilest`/`skill_profilest` 字段；④ `histfig_entity_link` 虚方法族 | `df.history_figure.xml:41-206,797-900,1021-1087` |
| `df.creature.xml` | 1609 | 分段 | 生物 raws/身体模板 | ① `creature_raw` 名称/瓦片/温度/种群/职业名/材料/tissue；② `creature_handler` 与 `hist_fig_to_creature_map` `stl-unordered-map` | `df.creature.xml:1487-1601` |
| `df.material.xml` | 923 | 分段 | 材料定义 | ① `material` 热学 7 项、强度 yield/fracture/strain、颜色/名称按 `matter_state` 索引；② `special_mat_table` 平行数组；③ `material-by-id` 代码助手 | `df.material.xml:765-899` |
| `df.region.xml` | 998 | 分段 | 世界数据/区域/生成器/人群 | ① `world_data` 维数/地图指针/IDs/实体向量/feature_map 注释；② `world_generatorst` 阶段/种子/预历史；③ `entity_population` 4 个等长向量；④ `region_headerst.last_id` 40+ max_id；⑤ `region_edge_datast`/`entity_influence` | `df.region.xml:449-466,485-533,539-567,758-939` |
| `df.site.xml` | 418 | 分段 | 世界地点 | ① `world_site` 人口/基础设施/建筑/文化/事件集合引用；② `site_architecture_changest` 标记联合；③ `site_construction_blueprintst` 16×16 建筑蓝图矩阵 | `df.site.xml:160-230,282-304,306-410` |
| `df.activity.xml` | 989 | 分段 | 活动事件（社交/训练/表演） | ① `activity_event_type` 26 项；② `activity_event` 基类与 `find-instance` 助手、虚方法；③ 子类训练/战斗训练/技能演示/服务订单 | `df.activity.xml:60-190` |
| `df.creaturebody.xml` | 约 600 | 分段 | 身体属性/部件模板 | ① `unit_attribute` 8 字段成长衰变；② 身体部件类型/标志枚举 | `df.creaturebody.xml:2-15` |
| `df.region_weather.xml` | 41 | 全文 | （已列上） | 同上 | — |
| `df.d_basics.xml` | 12178 | 检索+分段 | 基础枚举/瓦片/情绪/劳工 | ① `tile_designation` 32 位布局；② `tile_occupancy`/`tile_liquid_flow`；③ `tiletype` 697 项与 6 个 enum-attr；④ `emotion_type` 170 项带 color/divider；⑤ `unit_labor` 95 项、`profession` 136 项、精神/身体属性枚举 | `df.d_basics.xml:685-729,6146-6155,10998-11147` |
| `df.dfhack.xml` | 826 | 分段/检索 | DFHack 专用类型 | ① `tile_bitmask`（16×16）；② `coord2d` 仅作参考“not an actual structure”；③ `skill_rating` 等非 DF 枚举 | `df.dfhack.xml:2-21,578-582,723` |
| `symbols.xml` | 6906 | 检索+抽样 | 版本符号表 | ① 10 个 `symbol-table`（占位 + win/linux/darwin）；② `binary-timestamp`/`md5-hash` 匹配；③ 1149 `global-address`、5605 `vtable-address` | `symbols.xml:122-126,145,311-313,3495,6893` |
| `data-definition.xsd` | 718 | 分段 | XML Schema | ① `TypeDefElements`/`SymbolsElements` 顶层分组；② TypeDef/EnumTypeDef 等类型；③ `since` 属性 | `data-definition.xsd:17-80` |
| `list.pl` | 41 | 全文 | 生成文件清单 | 从 XML 枚举类型名生成将产出的 `.h`/`.inc` 列表，CI 与 CMake 使用 | `list.pl:8-41` |
| `match-ctors.pl` | 67 | 全文 | 构造函数匹配（旧工具） | 用 `df.globals.xml` 新旧偏移比对补丁 `<global-address>` | `match-ctors.pl:1-67` |
| `match-vtables.pl` | 156 | 全文 | 虚表匹配 | 从 `all.csv`/`vtables-ext.txt` 对齐类、虚表、方法名与参数字节数并输出地址→名称 | `match-vtables.pl:9-60,110-128` |
| `make-dt.pl` | 327 | 分段 | Dwarf Therapist 数据生成 | 从 `version.lisp` 与 CSV 生成 DT ini（addresses/creature_vector 等） | `make-dt.pl:1-90` |
| `new-release.pl` | 196 | 分段 | 新版本发布脚本 | 计算 Linux/OSX MD5、`winedump` 取 Windows 时间戳、调用 `make-scans.sh`、补丁 symbols.xml | `new-release.pl:17-80` |
| `symbols_gen_common.sh` | 50 | 全文 | 符号表写回 | `write_symbol_table` 以 sed 替换对应平台/渠道的 `<symbol-table>` | `symbols_gen_common.sh:17-50` |
| `symbols_gen_windows.sh` | 67 | 全文 | Windows 符号抽取 | `pefile` 取时间戳、`df_misc/dump_df_globals.rb`、`scan_vtable.rb` | `symbols_gen_windows.sh:35-60` |
| `symbols_gen_linux.sh` | 70 | 检索 | Linux 符号抽取 | 同系列脚本（md5 + df_misc） | `symbols_gen_linux.sh:1-70` |
| `tools/compare-sizes.py` | 40 | 全文 | PR 尺寸比对 | 新旧类型尺寸文件 → 差异 JSON | `tools/compare-sizes.py:13-38` |
| `tools/generate-type-dump.py` | 29 | 全文 | 尺寸转储代码生成 | 由 `list.pl` 类型表渲染 C++ 模板 | `tools/generate-type-dump.py:9-28` |
| `tools/generate-type-size-comment.py` | 37 | 全文 | PR 评论生成 | 聚合 JSON、排序；特例清除“全为新增类型”的结果 | `tools/generate-type-size-comment.py:11-37` |
| `tools/CMakeLists.txt` | 40 | 全文 | 尺寸工具构建 | `BUILD_XMLDUMP` 选项、依赖 fmt/lua、生成 `dump-type-sizes.cpp` | `tools/CMakeLists.txt:1-40` |
| `.github/workflows/build.yml` | 78 | 全文 | CI 主流程 | xmllint schema → codegen零错 → list.pl 一致性 → 调 DFHack 测试与文档 | `.github/workflows/build.yml:12-78` |
| `.github/workflows/check-type-sizes.yml` | 134 | 全文 | PR 尺寸防线 | 新旧两版编译导出尺寸 → Python 比对 → 生成 PR 评论 | `.github/workflows/check-type-sizes.yml:1-134` |
| `.pre-commit-config.yaml` | 39 | 全文 | 本地校验钩子 | 禁 tab、LF、check-xml、check-added-large-files 等 | `.pre-commit-config.yaml:1-39` |
| `changelog.txt` | 540 | 分段 | 仓库变更日志 | `53.16-r2` 支持 codegen override、`53.15-r3` 固定数组改 `std::array`、`53.13-r1` 补 `original-name` | `changelog.txt:24-60` |
| `df.game_g.xml` | 约 700 | 检索 | 全局游戏状态 | `hash_rng/play_rng`、`world/units` 等全局引用 | `df.game_g.xml:11-12` |
| `df.d_init.xml` | 约 300 | 检索 | 初始化选项 | `tile_flag`、`d_init` 配置结构 | `df.d_init.xml:31-35,184` |
| `df.functions.xml` | 约 60 | 检索 | DF 函数地址声明 | 以 `global-object` 声明 `unitst_create` 等函数指针 | `df.functions.xml:2-50` |

**未读文件与原因**：

- `df.d_interface.xml`（376 KB，最大单文件 UI 界面状态）、`df.g_src.*.xml`（图形/键位/音频引擎）、`df.adventure.xml`、`df.plotinfo.xml`、`df.site_realization.xml`、`df.army_controller.xml`、`df.squad.xml`、`df.interaction.xml`、`df.reaction.xml`、`df.language.xml`、`df.descriptor.xml`、`df.itemdef.xml`、`df.building_def.xml`、`df.agreement.xml`、`df.written_content.xml`、`df.art_image.xml`、`df.occupation.xml`、`df.belief_system.xml` 等：属于 UI/冒险/表现或次级子系统，与本次“数据模型与生成体系”主线关联较弱；仅对类型清单做了 `grep` 级定位，未逐行精读。
- `symbols.xml` 中 10 个符号表共 6906 行，仅抽样与检索；地址数值属版本快照，逐行阅读无额外方法论价值。
- `df.d_basics.xml` 中 `tiletype` 697 个枚举项与 `emotion_type` 170 项等长表只读了开头/属性声明与若干条目，未逐条展开。
- `make-dt.pl`、`new-release.pl`、`symbols_gen_linux.sh`、`data-definition.xsd` 为分段/检索；它们属于辅助工具/校验，非数据模型核心。
- `.git` 历史（浅克隆，仅 1 个 commit）未读；其他 `repos/<id>` 目录按纪律未访问。

**统计**：本台账登记 66 个文件/条目；其中标记“全文”约 36 个（含 20+ 核心 XML/Perl/XSLT 文件），分段约 18 个，检索/抽样约 8 个。
