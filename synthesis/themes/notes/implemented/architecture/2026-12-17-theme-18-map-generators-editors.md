# Agent Note: 专题 18 推荐技术路线：方形瓦片工作台——步骤表生成、两步命名、覆盖层注册表与命令式编辑

Status: implemented

## Problem

《新世界盒》已锁定 1024² 瓦片（1 格 = 4 m）、10 tick/s、16 B/格热层预算与确定性单线程内核（`02-技术栈与架构.md`、`13-性能工程与基准.md`、`synthesis/CONFLICT_PRESCAN.md` A-01/A-03）。地图侧仍缺一套能同时支撑“上帝沙盒 + 地图编辑 + 可视化图层 + 可分享种子”的工程路线：网格选型在方形瓦片、两级 Voronoi、测地球/立方球、经纬格之间摇摆；世界生成在“科学物理模型”与“程序化可玩性”之间摇摆（G06）；命名在语义两步法、音系程序化语言、Tracery 模板、固定中文词池之间取舍；渲染在地图编辑器的 SVG 整层字符串与实时沙盒的分块纹理/GPU 着色器之间取舍；编辑后重算在“全量重跑、去抖全图重算、局部增量”之间没有裁决；撤销/重做在局部逆补丁、声明式 Plan diff、全量快照之间没有统一方案。证据来自 25-fantasy-map-generator、26-worldengine、04-songs-of-foss、05-stella-dei、02-gaia-maker、w01-gleba-itch、01-ashfolk、03-worlds、32-worldbox-mcp、33-zhulu-rebuild、19-citybound、12-mindustry 等 20+ 项目的 SUMMARY/REPORT/DEEP_DIVE 与 25+ 条源码回核。

## Decision

**首版（M1–M3）采用 1024² 方形瓦片 + 64×64 逻辑区 + 256² 粗格气候场；生成期走步骤表 + 子种子冻结 + 轻物理/数据表；编辑期走单一写入口 + 脏区/版本号 + 四级重算 + 命令式逆补丁撤销；表现层走覆盖层注册表 + 每格标量→调色板 LUT + 分块纹理/GPU 着色器；命名走语义（pattern+tokens+salt）× 中文名基的词库两步法。** 具体决策：

1. **网格**：核心模拟网格锁定方形瓦片 1024²（与 WorldBox `zone×64`、`WorldTile[,]`、双层 `main_type/top_type`、独立 `Height` 一致，`32-worldbox-mcp:docs/game-api-notes.md:15-32`、`GenerateWorldCommand.cs:14-24,55-71`）；逻辑区 64×64（4×4=256² … 16×16=1024²）；派生块 32×32/16×16。不把 Voronoi/icosphere/cube-sphere 作为首版核心网格；宏观区划先用方形格上的连通分量/区域图（参考 01 的 40 m 区域图、03 的 `BiomeCellRegionBuilder`）。若未来做球面，按 `w01-gleba-itch:thread-13.body.txt:26-27` 的拓扑无关接口重构邻居/坐标，再换 icosphere（`05-stella-dei:src/utils.zig:66-195`）或 cube-sphere（`37-procgen-links:reports/37-procgen-links/external/_extracted/42.md:18-30`）。

2. **世界生成**：`Vec<GenStep{id, run, seed_slot}>` 步骤表，参考 `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`（46 步）与 `26-worldengine:worldengine/generation.py:218-233`（100 个冻结子种子，固定槽位）；步骤可单独重跑、计时、导出阶段热图。高度 = 噪声/板块粗胚 + 模板 DSL 笔刷（Hill/Range/Trough/Strait/Mask，`25:src/model/physical/heightmap-generator.ts:87-122`）+ 分位阈值/直方图均衡（`26:worldengine/simulations/basic.py:47-85`、`13-widelands:src/editor/map_generator.cc:255-425`）。气候 = 256² 粗格 + 双线性上采样 + 高程递减 4.3 ℃/km（`04-songs-of-foss:sote/game/climate/utils.lua:124-196`、`25:src/model/physical/biomes-generator.ts:150-156`）；不做完整板块/纳维-斯托克斯/地幔；雨影/风带用粗格扫描近似（04/25/03），所有“已实现/未实现”写清单。水文 = priority-flood 填洼 + 高程降序单趟 MFD/D8 汇流 + 流量阈值成河 + 河口反推拓扑（`04:sote/libsote/hydrology/calculate-waterflow.lua:51-367`、`25:src/model/physical/river-generator.ts:240-329`、`16-veloren:world/src/sim/mod.rs:1474-1500`）。群系用数据表（有序范围表或温度×降水矩阵）。

3. **命名**：`Meaning{pattern, tokens, origin, salt}`（10 种模式；模式/概念契合度/常见度加权；严格度 STRICT→ANY；长度修正）与 `NameBase`（中文名基为主，词池来自 33 的 `ChineseNames.json`：433 行 `surnames`、`compoundSurnames`、`maleGiven/femaleGiven/neutralGiven`、`cityPrefixes/Stems/Suffixes`、`ancientCityNames`、`realmNames`、`clanSuffixes`，并参考 `33-zhulu-rebuild:Configs/ChineseNames.json`、`Scripts/Naming/ZhuluChineseNamePatches.cs:13-35`、`ZhuluChineseNameService.cs:143-160`）分离；`Meanings.compose` 纯函数按 `seededRandom(baseId|pattern|tokens|salt)` 合成（`25:src/model/society/names/meanings.ts:163-196`）；每实体独立随机流（`Toponyms.drawFor(type,id,...)`，`toponyms-generator.ts:237-241`），重名三级：盐值重抽（0..2）→ `TRIES=12`/`LAND_TRIES=48` → `NUMBERED=0.12` 编号兜底（`toponyms-generator.ts:75-110,719-725`）；异族语名可用 03 音系音节集（`03-worlds:Assets/Scripts/WorldEngine/Languages/Language.cs:265-340`）作另一类 NameBase。`name` 与 `meaning` 独立存储，改名/改文化/改语言只重渲染。

4. **编辑与重算**：所有地形/归属改动经单一写入口（setter 内部置脏、重算邻接、更新统计；参考 `32-worldbox-mcp:docs/game-api-notes.md:121-145` 的 `setTileType` 与 `12-mindustry:core/src/mindustry/world/Tile.java:240-299,609-705` 的 `preChanged → 改字段 → changed` 双事件）。实体/格带 `lock` 保护（25 `map-restoration.ts:65-144` 的 `lock`/快照恢复/事务）；四个版本号 `heightVersion/waterVersion/structureRevision/generationRevision`。重算分四级：T0 单格派生立即；T1 有界局部（下游/影响半径，去抖 250–700 ms，可取消；参考 `01-ashfolk:src/simulation/world/water-recomputation.ts:11,101-117` 的 0.7 s 静默与半结算禁止存档）；T2 仅海平面/全球温度/降雨倍率/CO₂ 改变时重算 256² 粗格气候；T3 仅换种子/尺寸/模板/导入时走整条步骤表并先做里程碑快照、事务回滚、失败可还原。笔刷衰减 `0.5+0.5cos(d/R·π)`（`01:src/simulation/world/terrain-editing.ts:74-76`）。高度图编辑给 Keep/Erase/Risk 三模式（`25:src/controllers/heightmap-editor.ts:443-507`）。

5. **撤销/重做**：默认 `EditCmd{kind, area, params, before, after}` 逆补丁，栈上限 100（参考 `25:src/controllers/paint-editor.ts:51-63` 的每笔 `Map<cellId, 旧值>`）；结构性编辑（道路/分区/城市布局）走声明式 Plan 推导 + 内容哈希 diff（`19-citybound:cb_planning/src/lib.rs:489-568,632-643` 的 `actions_to` 与三段历史）；高风险重建用快照回滚（`20-powder-toy:src/simulation/SnapshotDelta.cpp:5-75` 的 Snapshot + Hunk 思想，但只存权威字段、zstd 压缩）；换种子/读档/世界代际变更清空撤销/重做栈。

6. **覆盖层与渲染**：定义 `OverlayDesc{id, label, kind: Continuous|Diverging|Categorical, source, quantizer, palette(LUT64), granularity: Tile|Province|Mixed, update: DirtyDriven|Slow(sec)|Static, debug, z, legend, persist:false}`。必需图层：海拔、温度、湿度、资源、文化、冲突、疆域；扩展：降水、风、河流流量/流域、板块、土壤、群系、人口、繁荣/开发、宗教/语言、外交/贸易、迁移压力、可耕性。参考 `02-gaia-maker:src/overlay.rs:38-106`（6 层标量、64 级色阶、α=0.4、底图切单色）、`04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18-40`（44 模式、粒度/更新类型）、`05-stella-dei:src/simulation/planet.zig:182-188` + `src/shaders/terrain.fs:131-153`（顶点属性换通道 + shader 换色）、`11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300,466-520`（覆盖层原型 + 调色板缓存；其 5 s 烘焙/每帧 Lua 调用不照抄）、`03-worlds:Assets/Scripts/WorldEngine/Manager.cs:2624-2661`（脏格增量 + 一次 `SetPixels32`）、`25-fantasy-map-generator:src/renderers/layers.ts:264-411`（图层注册表/顺序即 z 序/隐藏即丢弃/视口物化）。《新世界盒》走分块纹理/ChunkMesh + 覆盖层 shader，标签/图标/城市名按视口物化；SVG/整层字符串只用于导出/外部地图工具。

7. **导入导出**：PNG 8/16-bit 灰度高度图 + JSON sidecar（`schemaVersion/width/height/kind/seaLevelPx/elevRangeM/seed/generatorVersion/fingerprint/palette`）；映射参考 04 `sote/game/scenes/world-loader.lua:103-415`（`heightmap.png` 以 `sea_level=94` 映射 ±8000 m；tectonics/waterflow 精确色表）与 25 `heightmap-generator.ts:463-502`（0–100 映射）；板块/地壳图参考 w01 的 crustmap/platemap 规则（`thread-15.body.txt:5-22`：白=大陆地壳、黑=大洋地壳、板块颜色唯一且边界锐利、黑白两点定义运动矢量）；导入向导三选一：完全随机 / crust+plate / heightmap-only（明确告知只生成气候、其余为随机占位，`thread-17.body.txt:28-32`）。导出 PNG/JSON/GeoJSON/CSV；参考 25 `export.ts:997-1009`、`export-json.ts:10-14` 与 26 `imex/__init__.py:52-167`（GDAL elevation）。

8. **调试可视化**：每个生成阶段可选 `--dump-heatmap <stage>`（4 个 RGBA8 调试通道即可，参考 `04:sote/libsote/world.lua:12-36` 的按需分配/释放）；F3 单点面板显示该格全部物理量与派生量（参考 `05:src/states/play.zig:986-1046`、`03:Assets/Scripts/2D/InfoPanelScript.cs:20-1277`）；管线每步 `performance.measure`/计时；正式工具与调试/作弊工具在类型层分开（反例：`02:src/action.rs:110-143` 的调试工具无成本校验）；`generationFingerprint` 守卫旧档（`01:src/generation/generation-fingerprint.ts:45-111`）。

**适用边界**：适用于 1024²–2048² 的 2D 俯视瓦片世界、单机/单权威主机、需确定性/存档/Mod/可编辑地图的《新世界盒》首版；不适用于首版球面 3D 世界、百万级 GPU 粒子流体（属专题 03/11 的独立视觉层）、纯离线科学行星生成器（26/04 的完整物理管线）。

## Alternatives considered

- **备选 1：两级 Voronoi（grid→pack）+ 不规则社会单元作为核心网格（25）。** 最强论据：25 用规则点阵 + 抖动生成 `grid` 承载高程/温度/降水，再丢深海、湖点抽稀、海岸插中点后重算 Voronoi 得到 `pack` 承载文化/国家/城市，社会量按多边形聚合、海岸与势力边界更自然（`25:src/model/graph/grid-generator.ts:31-48`、`pack-generator.ts:17-65`）；37 的球面 Delaunay（立体投影 + 南极补点 + 质心）还把它推广到球面（`external/_extracted/38.md:23-53`）。否定理由：① 需要 delaunator + 手写半边结构，点/格映射、局部重算与存档重建复杂；② 10 万格以上 CPU 慢，37 引述 Celantano 的失败经验“Voronoi 多边形 CPU 太慢导致放弃”（`external/_extracted/49.md:29-81`）；③ WorldBox 本体是方形 `WorldTile[,]`，玩家笔刷、覆盖层、分块与 4/8 邻接全部按方形设计（`32:docs/game-api-notes.md:15-32`）；④ 共享上下文已锁定 1024² 方形瓦片 + 16 B/格热层。故只在 P2 把 `grid→pack` 作为宏观区划/地图编辑器的可选派生层（详见专题报告 N1）。
- **备选 2：测地球（icosphere）或 cube-sphere 作为核心网格（05/04/37）。** 最强论据：05 的二十面体细分 `10·4^n+2` 点、`[][6]u32` 邻接、近似等面积、无极点畸变，5 种数据视图与单点面板极干净（`05:src/utils.zig:66-195`、`src/simulation/planet.zig:204-232,182-188`）；04 的 `30s²+2` Goldberg 格 + 256² 粗格气候 + 双线性 + 4.3 ℃/km 在百万格上把科学气候与土壤/植被打通（`04:sote/libsote/world.lua:46`、`sote/game/climate/utils.lua:124-196`）；37 的 cube-sphere 可用统一 2D 坐标 + 朝向表 + chunked LOD（`external/_extracted/42.md:18-30`）。否定理由：① 邻接规则与渲染/存档/寻路全部不同（6 邻域槽序无几何意义、跨面要朝向表），首版工期与风险高；② 05 每帧全量上传约 8.5 MB 顶点、邻居表实为自指哨兵，且气候代码有温室 10⁹ 量纲错、写-写竞争（`DEEP_DIVE_climate_grid_simd_SUMMARY.md`）；③ 04 依赖无源码 `libSOTE.dll` 与固定地址 `VirtualAlloc(0x8000000000,...)`，运行期不可复现；④ 本作首版是 2D 俯视像素沙盒（共享上下文 §1）。故列为 P2（N2），等核心玩法稳定后再评估。
- **备选 3：只沿用 04/26 的科学物理世界生成，不做轻物理 + 数据表。** 最强论据：04 的板块→岩性→气候→水文→冰川→土壤→植被→群系约 100 万格球面管线、26 的 9 阶段 + 分位阈值 + Holdridge、02 的 EBM + 碳循环、05 的 SI 量纲公式能产生“西岸地中海、内陆干旱、雨影、高原冷湖”等可解释现象（`04:sote/libsote/world-generator.lua:171-227`、`26:worldengine/generation.py:218-233`、`02:src/planet/heat_transfer.rs:48-102`）。否定理由：① 科学宣称普遍超卖——26 降水不读 elevation/风、README 的 rain shadow 未实现（`26:worldengine/simulations/precipitation.py:31-109`）；05 温室项少乘 10⁹、热传导单 tick 比例 4.2×10⁻⁷（`DEEP_DIVE_climate_grid_simd_SUMMARY.md`）；04 自述实验半成品、运行期用未种子化随机；② 04 的 1M 格 + FFI + 粗格气候对的 1024² 像素沙盒过于重型；③ 本作首版目标是“可玩、可编辑、可分享”的地图工作台，不是行星改造模拟器。故采用粗格轻物理 + 数据表，把完整科学模型留给专题 01 的后续阶段与 N2 球面扩展。
- **备选 4：地图表现层继续用 25 的 SVG 图层 + 整层字符串 + 视口物化。** 最强论据：25 用 38 个图层注册表（顺序即 z 序）、同国 cell 合并 isoline 后 `innerHTML` 一次写入、缩放只改 transform、12 类图层按视口物化、隐藏默认清空 DOM（`25:src/renderers/layers.ts:264-411`、`draw-states.ts:13-29`、`viewport-renderer.ts:58-130`）；对地图编辑器/矢量导出代价最低，且有场景测试与基准。否定理由：① 无 Web Worker，生成与重算全在主线程；10 万格是性能悬崖（`25:graph-density.ts:26-27` 对 >50k 标红）；② 没有全局 undo/redo，且 `.map` 曾把 SVG 当数据库（`save.ts:72-221` 的 `TEMPORARY SAFETY MEASURE`；v1.149.0 自述 using its own drawing as a database）；③ 《新世界盒》是实时像素沙盒（Bevy），渲染瓶颈是每帧瓦片/覆盖层/实体数，SVG/DOM 不适用；④ 12/03/02/05 已证明分块纹理/ChunkMesh/GPU 着色器 + 单入口脏标记更合适（`12:FloorRenderer.java:35-58`、`03:Manager.cs:2624-2661`、`02:src/overlay.rs:38-106`）。故 SVG/整层字符串仅用于导出与外部地图工具。
- **备选 5：继续用简单随机音节/Tracery/固定池命名（27/03/33），不做语义两步法。** 最强论据：03 的程序化语言（音系音节集 + 语法位标志 + 短语模板 + 翻译）能给每个政体一套“异域感”语言，零资源成本（`03:Assets/Scripts/WorldEngine/Languages/Language.cs:265-340`）；27 的 Tracery 语法模板 + 词表最快出原型（`27:src/neighborly/tracery.py:16-65`、`defs/defaults.py:412-452`）；33 的中文词池在中文语境里自然且有历史感（`33:Configs/ChineseNames.json`、`ZhuluChineseNameService.cs:143-160`）。否定理由：① 只有“怎么说”没有“说什么”，无法解释地名含义，也无法按文化/语言切换重说或级联改名；② 03 实际是“每政体生成一次 + 整格传播”，没有音变/借词/分裂（`CellCulture.cs:493-509` 附近、REPORT）；③ 27/33 无盐值重抽与三级去重，长跑/大地图会重名；④ 25 的 `Meaning × NameBase` 已被 245 个测试/场景测试证明可复现、无重名、概念契合地点（`semantic-names.md:379-399`）。故采用“语义层 + 词库层（中文名基为主，03 音系为辅）”，把 Tracery/固定池降级为词库生成器。

## Consequences

**收益**
- 与已锁定约束对齐：1024² 方形瓦片、16 B/格热层、10 tick/s、确定性单线程内核；不新增 Voronoi/球面负担。
- 生成可复现、可单步重跑、可热图/计时；编辑后可分级重算、可撤销、可回滚；命名可解释、可重命名、可去重；覆盖层可声明式扩展而不改渲染主循环；地图可导入导出并带版本/指纹守卫。
- 对《新世界盒》的“每个生物/人都有自己的理由，可点开查一生”提供一致的数据底座：地名/人名/国名有 meaning，覆盖层/调试面板能单点追溯，所有派生量都能回到权威字段。

**代价与已知上限**
- 首版没有球面/不规则网格：若未来要做 3D 球面世界，需要重写坐标/邻接/渲染适配器（N2，高成本）。
- 轻物理气候不提供完整风带/洋流/季节/气候演变；玩家若期待“行星改造”级气候闭环，需 T2 粗格重算或另起模式。
- 语义命名需要词库与概念表投入（中文名基要整理姓氏/城市/国号/年号/氏族词池与构词模式）；新增词库会改变旧图命名，必须进 content hash 或保留旧名。
- 四级重算中的 T1“有界半径”与 T3 事务回滚的正确性/性能尚未在 1024² Rust 原型上实测；若 T1 过慢，需退化为全图 priority-flood 或后台任务。
- 覆盖层的“冲突/疆域”语义需与专题 08（文明/政治）和专题 19（渲染/UI）对齐；当前“冲突”定义是自研 `[综合推断]`。
- 命令式撤销的逆 patch 必须覆盖全部派生字段，否则撤销不完整；结构编辑走 Plan diff 的实现门槛较高（可先只做逐格编辑的逆补丁）。

**触发重访的信号**
- 原型实测 1024² 的 T1 局部重算 > 4 ms（单步预算）或笔刷拖动掉帧 → 缩小有界半径、增加后台任务/分频或改为脏块队列。
- 玩家/设计师明确要求球面世界或百万格大陆 → 启动 N2：拓扑无关接口 + icosphere/cube-sphere，并同步专题 12 存档与专题 19 渲染。
- 需要“玩家行为影响气候/海平面”成为核心玩法 → 启动 T2 粗格气候重算 + 增量上采样，并把 CO₂/温度/海平面变化纳入 `worldSeed` 之外的可变状态。
- 词库/覆盖层/规则树出现三处以上重复或版本冲突 → 引入 `ContentHash`/`contentBundle` 与加载期校验（参考 25 `options-model.ts`、14 partial 原型、18 未读字段审计）。
- 编辑器出现跨系统编辑（批量改归属、修路、改行政区）导致逆补丁难以维护 → 启动 Plan diff/内容哈希原型 ID（19），把预览/撤销/同步统一到声明式计划。
