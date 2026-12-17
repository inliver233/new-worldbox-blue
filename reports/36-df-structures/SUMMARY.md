# 36-df-structures 精炼摘要

- 项目：df-structures | 来源：https://github.com/DFHack/df-structures | commit：`0e507d949bb85b7a207b6f30d0933d5386d35d2e`（2026-12-16） | 许可证：仓库根无 LICENSE/COPYING，未声明
- 技术栈：XML 结构定义（129 个 `df.*.xml`，65,398 行）+ XSLT 两遍 lowering + Perl 代码生成（`codegen.pl`、`Common/Enum/Bitfield/StructFields/StructType.pm`）+ 版本化 `symbols.xml`（6,906 行）+ XSD/CI/Python 尺寸比对 | 规模：166 文件、约 4.3 MB；1,139 struct、960 class、672 enum、551 bitfield、182 global-object、14,435 enum-item、2,671 flag-bit、855 vmethod
- 架构范式：数据驱动的“元数据编译”——XML 定义 → XSLT 规范化 IR → 生成 C++ 结构/虚表包装/反射字段表/按 ID 查找/符号绑定；DF 本体为传统 OOP + 多态虚类 + 位域/联合/平行向量，非 ECS
- 一句话定位：DFHack 与社区逆向工具共用的《矮人要塞》内存数据结构“唯一事实来源”；不含游戏模拟代码，只描述布局、语义与版本地址
- 成熟度：活跃（2026-12-16 最近提交；`symbols.xml` 覆盖 `v0.53.17` win64 STEAM/ITCH/CLASSIC、linux64、`v0.50.01` osx64；CI 做 schema、codegen、尺寸 diff 与 DFHack 联编测试）

## 五大精华

1. **字段顺序即布局 + 单一 XML 生成 C++ 与反射元数据**：普通字段禁止手写 offset/size/alignment（`Common.pm:70-77`）；`StructFields.pm:667-793` 同时生成结构、构造、`type_identity_for<T>` 与 `struct_field_info[]`（`Common.pm:531-569`）；`StructType.pm:43-102` 由 `instance-vector`/`key-field` 自动生成 `find(id)` 二分。一份定义同时服务运行时代码、Lua/调试与外部工具。
2. **16×16 分块 + 32 位位压缩的瓦片状态**：`map_block` 的 `tiletype/designation/occupancy/path_cost/path_tag/walkable/temperature/lighting/liquid_flow` 全是 16×16 数组（`df.block.xml:256-325`）；`tile_designation`/`tile_occupancy` 各把十余项塞进 32 位（`df.d_basics.xml:10998-11077`），`tile_liquid_flow` 16 位（`df.d_basics.xml:11090-11095`）；`tiletype` 697 项枚举带 `caption/shape/material/variant/special/direction` 属性表（`df.d_basics.xml:6146-6155`）。
3. **脏位/惰性重算 + 预计算表 + 定长堆**：`block_flags.update_temperature/update_liquid/repath_on_freeze/melt`（`df.block.xml:2-24`）；`unit_flags*.calculated_*`、`compute_health`（`df.unit.xml:1410-1420`）；`distance_lookup[53][53]`、`math.cos[181]`、`hypot[11][11]`（`df.world.xml:598-622`）；寻路开放堆 80,000（`df.world.xml:183-194`）、工作申请堆 2,000（`df.job.xml:1792-1795`）、单位上下文 200（`df.unit.xml:3155-3158`）、单位分块 100（`df.unit_chunk.xml:9-12`）。
4. **ID/引用体系与宏观代理**：41 个全局 `*_next_id`（`df.game_v.xml:284-324`）+ `region_headerst.last_id` 读档 `max+1`（`df.region.xml:489-527`）；`specific_ref`（标记联合指针）与 `general_ref`（虚基类子类族 + `cached_index`，`df.reference.xml:63-229,368-372`）；`historical_figure_info` 13 个按需 profile 指针（`df.history_figure.xml:797-811`）；`entity_population` 4 个等长向量（`df.region.xml:449-466`）、`army_nemesisst` 轻量军队成员（`df.army.xml:30-52`）、`unit_chunk` 分块换出。
5. **历史/情绪/需求的显式数据模型**：`history_event` 基类仅 4 字段 + 30+ 虚方法，134 类子事件（`df.history_event.xml:153-292,2`）；`world_history` 维护 `events/events_death` 与多个 `hf_*` 角色索引（`df.history.xml:233-312`）；`history_event_collection` 以 `events/collections` 构成战争/战斗/演出等叙事集合（`df.history_collection.xml:28-286`）；需求 `focus_level(0..400)/need_level`（`df.personality.xml:1408-1413`）、情绪 `personality_moodst` + `emotion_type` 170 项带 `color/divider`（`df.personality.xml:1326-1337`、`df.d_basics.xml:685-729`）、短期 8+长期 8+核心记忆（`df.personality.xml:1462-1466`）；年度日程 `world_yearly_schedulest[336]`（`df.world.xml:455-474`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **单一定义源 codegen（布局+序列化+反射）**：字段顺序即内存布局，自动生成字段元数据与按 ID 查找（`SYNTAX.rst:36-53`、`StructFields.pm:667-793`、`StructType.pm:43-102`）
- [Must] **16×16 分块 + designation/occupancy 32 位位域 + 块级脏位**：内存与缓存友好、可延迟重算（`df.block.xml:2-24,256-325`、`df.d_basics.xml:10998-11077`）
- [Must] **每类单调 u32 ID + 有序规范向量二分 + cached_index + 存档 max_id 恢复**（`df.game_v.xml:284-324`、`df.region.xml:489-527`、`df.reference.xml:368-372`）
- [Must] **慢变量（属性/技能/需求）+ 快变量（情绪/思想）+ 有界记忆环 + 事件标签**的 AI 状态模型（`df.creaturebody.xml:2-15`、`df.personality.xml:1326-1413,1438-1466`）
- [Should] **多态历史事件 + 集合 + 分类倒排索引 + 年度日程桶**（`df.history_event.xml:153-292`、`df.history_collection.xml:28-286`、`df.world.xml:455-474`）

## 避坑与不要照抄 Top 3

- **不要照抄“假 compound/假 union/位段复用”而不加显式分组**：多处 “not a compound, beware of alignment problems”（`df.world.xml:572`、`df.item.xml:304`）、“not actually a union, just race/int32”（`df.regionpop.xml:17`、`df.unit.xml:1508`）；位段按模式复用（`df.d_basics.xml:11001-11002`）。自研应区分真实子结构与可读性分组，位布局集中 schema 化。
- **不要把字段顺序布局直接 memcpy 进存档而不做版本迁移**：任何结构调整会改变后续所有偏移；DF 用 `write_file/read_file(loadversion)`、`save_version/original_save_version`（`df.history_event.xml:284-288`、`df.world.xml:686,735`）与 CI 尺寸 diff 兜底。另有真实缺陷注释：`unit_health_flags` 高位含垃圾（`df.unit.xml:2226`）、某事件 `season` 枚举尺寸不符（`df.history_event.xml:396`）、`viewport_*` 仅占位 TODO（`df.descriptor.xml:193-203`）。
- **不要照搬巨型多态对象 + 手工分类索引**：`unit` 548 行、100+ 虚方法（`df.item.xml:490-690` 等）且 `categorize/uncategorize` 手工维护派生向量易脱节（`df.history_event.xml:277-289`）；另有仓库无 LICENSE、`new-release.pl:68` 依赖缺失的 `make-scans.sh`、尺寸 CI 忽略全新增类型（`tools/generate-type-size-comment.py:20-24`）等工程风险。

## 独特亮点（其他项目没有的）

- 完整覆盖《矮人要塞》130 个 XML 的“可执行规格”，把 14k 枚举项、2.6k 位标志、2.5k 条引用语义全部形式化并生成 C++ 与反射。
- `df.game_v.xml:284-324` 的全局 `*_next_id` + `region_headerst.last_id` + `entity_population`/`army_nemesisst` 的宏观-微观 LOD 数据设计。
- CI 级“类型尺寸 PR diff”（`check-type-sizes.yml`、`tools/compare-sizes.py`）与按版本/渠道/OS 的符号表体系（`symbols.xml` 10 表）。
- `world_yearly_schedulest[336]` 年度日程桶、`world_yearly` 事件、`intrigue` 谈判/腐蚀掷骰记录等罕见的历史模拟细节。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 先做**单一定义源的数据 schema + 代码生成**（结构/序列化/反射/编辑器），再谈玩法；字段顺序布局 + 版本迁移是二进制定点模拟的地基。
- 地图用 **16×16/32×32 分块 + `designation`/`occupancy` 位域 + 预计算 LUT + 分块脏位**；寻路用固定容量堆 + 连通标记/代次。
- 实体用**每类单调 ID + 索引映射 + 引用缓存**；历史/事件用“多态事件 + 集合 + 倒排索引”；长尾实体用**瘦对象 + 按需 profile + 人口直方图/军队代理**。
- AI 用**需求 focus + 情绪冲击（thought→emotion）+ 有界记忆 + 年度日程桶**即可获得可解释、可存档的社会行为，不必先上重型行为树。
- 工程上用 **schema 校验 + 生成器零错 + 清单一致 + 尺寸快照 diff** 守住结构变更；避开手工维护平行索引与巨型虚函数对象。

## 局限与未验证项

- 本仓库不含游戏模拟/生成/渲染代码，所有“运行时如何调度/计算”的结论为基于字段、注释与结构的 `[归纳]`/`[推断]`。
- 未运行 `codegen.pl` 或 DF；未逐行读 UI/冒险等次级 XML（`df.d_interface.xml`、`df.g_src.*.xml`、`df.adventure.xml` 等），详见 `READING_LOG.md`。
- 仓库无 LICENSE 文件；本地为单提交浅克隆，无法统计历史演进。

## 关键源码路径

- `SYNTAX.rst:16-53,155-176,267-327,364-567,569-685` — 元语言与设计权衡总规范
- `codegen.pl:43-54,87-163,200-253` — 生成流水线
- `StructFields.pm:272-385,512-793` — 字段分派、元数据表、`_identity`
- `StructType.pm:43-102,104-192` — `find(id)` 与虚表继承
- `Enum.pm:101-152,189-317` / `Bitfield.pm:22-121` — 枚举属性表 / 位域生成
- `df.block.xml:228-326,387-418`、`df.d_basics.xml:10998-11095,6146-6155` — 地块与瓦片位域/枚举
- `df.unit.xml:2606-3153`、`df.personality.xml:1326-1526`、`df.soul.xml:39-72` — 单位/AI 状态
- `df.reference.xml:2-81,161-229,368-426` — 通用引用层
- `df.history.xml:233-312`、`df.history_event.xml:153-292`、`df.history_figure.xml:797-811,1021-1087` — 历史模型
- `df.game_v.xml:284-324`、`df.region.xml:485-533,758-861`、`df.world.xml:455-474,517-789` — ID/世界/日程
- `symbols.xml:122-145,311-313`、`.github/workflows/build.yml`、`check-type-sizes.yml`、`tools/compare-sizes.py` — 符号与 CI
- 报告：`reports/36-df-structures/REPORT.md`（约 1.7 万中文字）；附录 `APPENDIX.md`；精华 `ESSENCE.md`（20 条）；台账 `READING_LOG.md`（66 条）；笔记 `notes/`（6 篇）

## 置信度与推荐精读指数

- 置信度：高（核心生成器与 30+ 核心 XML 全文/大段精读，所有锚点逐条核对；运行时行为已标注推断） | 精读指数：★★★★★ | 原文报告：`reports/36-df-structures/REPORT.md`（约 1.67 万中文字）
