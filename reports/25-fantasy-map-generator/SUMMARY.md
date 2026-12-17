# 25-fantasy-map-generator 精炼摘要

- 项目：Azgaar's Fantasy Map Generator（FMG）| 来源：https://github.com/Azgaar/Fantasy-Map-Generator | commit：`65c74ff299b54c144b6aa0b4d66ac37285fd8abc`（2026-12-12）| 许可证：MIT
- 技术栈：TypeScript 5.9 + Vite 8 + Vitest + Playwright + Electron + Biome；关键库 delaunator、d3 v7、alea、polylabel、lineclip、three、zod、jszip | 规模：约 1984 文件，`src/` 非测试 TS 217,216 行，245 个测试文件 41,144 行，版本 1.162.0
- 架构范式：分层 + 数据驱动管线（四个环境全局 `pack/grid/options/styles` → `src/model` 生成器 → `src/controllers` 编辑器 → `src/renderers` 渲染器；懒加载注册表；无 ECS、无实时主循环）
- 一句话定位：浏览器/桌面离线的「程序化宏观世界地图生成与编辑沙盒」——在两级 Voronoi 网格上一次性生成地形、气候、水文、文化、国家、宗教、城市、经济、历史与语义地名，再以可交互 SVG（可选 3D）呈现
- 成熟度：活跃（依据：2026-12 仍在发版且处于 TypeScript 迁移中途，`docs/updates/` 有 v1.149–v1.162 连续更新，经济 v1.157、战斗模拟 v1.159 均为近期重写，245 个测试文件）

## 五大精华

1. **两级 Voronoi 网格（grid→pack）**：先用规则点阵 + 抖动生成 `grid`（5 种格型，承载高程、温度、降水并按行扫掠），再丢深海、抽稀湖点、海岸插中点后重算 Voronoi 得到 `pack`（承载文化、国家、城市等社会量），全部用 typed array 平铺（`src/model/graph/grid-generator.ts:31-48`；`pack-generator.ts:17-65`）。
2. **46 步声明式生成管线**：`GenerationPipeline` 把世界生成写成有序 `{id, run}` 步骤表（含 36 步 `ErasePipeline` 与 Keep/Risk/Resample 手工重建路径），由通用 `Pipeline.run` 顺序执行、计时、等待懒加载，没有「每帧 tick 世界」的主循环；唯一 tick 循环只在战斗模拟器（`src/model/generation-pipeline.ts:38-85`；`src/model/pipeline.ts:13-49`）。
3. **统一 FlatQueue Dijkstra 扩张 + 预算**：文化、宗教、国家、省份、市场腹地五套生长共用「二叉最小堆 + 最佳代价数组 + 边际成本函数 + 预算上限」，成本含文化/人口/群系/高度/河流/海洋等项，预算随格数缩放以保持势力密度（`src/utils/flat-queue.ts:2`；`cultures-generator.ts:1870-1947`；`states-generator.ts:456-522, 497-503`；`provinces-generator.ts:118-121`；`markets-generator.ts:181-241`）。
4. **语义命名两步法**：`Meaning`（10 种构词模式 + 概念词项/本族词根）与 `NameBase`（约 78 个真实语言词库、音变规则）分离，由 `Meanings.Composition.compose` 纯函数按 `base|pattern|tokens|salt` 种子合成，先用 `Sites.read` 读地点标签，独立随机流保证改名不扰动其他系统（`src/model/society/names/meanings.ts:163-196`；`toponyms-generator.ts:289-362`；`docs/domain/semantic-names.md`）。
5. **图层注册表 + 视口物化**：38 个图层按 `mapLayers` 注册顺序即 z-order，整层字符串批量写 `innerHTML`；缩放/平移只改一个 transform，`ViewportLayers` 按视口 bounds 物化 12 类对象，隐藏图层默认清空 DOM（`src/renderers/layers.ts:141-148, 264-411`；`src/renderers/viewport/viewport-renderer.ts:34-130`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **两级网格 + SoA typed array**：规则采样图供物理扫掠、不规则多边形供社会模拟，id=下标、0 号哨兵、值域写在类型宽度里（`src/model/graph/grid-generator.ts:31-48`；`src/types/packed-graph.ts:21-82`）。
- [Must] **步骤表式世界生成器**：把生成写成可拆分、可单独重跑的 `{id, run}` 清单，便于局部重算、测试与编辑器复用（`src/model/generation-pipeline.ts:38-85`；`src/model/pipeline.ts:22-48`）。
- [Must] **统一扩张内核 + 成本表 + 预算**：所有「从中心向周围生长」的势力共用一份 Dijkstra，用预算与扩张力做无损调参旋钮，用实体 `lock` 保护用户成果（`src/utils/flat-queue.ts:2`；`cultures-generator.ts:1870-1947`；`map-restoration.ts:65-144`）。
- [Should] **语义与名基分离的命名系统**：`Meaning` 可序列化、可解释、可级联改名（`after`/`own`/`salt`），`NameBase` 可增删语言而不动世界结构（`meanings.ts:163-196`；`src/types/names.ts:24`）。
- [Should] **图层注册表 + 字符串批量绘制 + 视口物化**：以最小工程代价支撑万格级 SVG 的交互缩放与按图层局部重画（`src/renderers/layers.ts:264-411`；`viewport-renderer.ts:65-130`）。

## 避坑与不要照抄 Top 3

- **不要把渲染结果当数据源**：作者自述旧路线 SVG-as-database 是「using its own drawing as a database」；现行 `.map` 是「每系统一行 + 固定下标」的文本记录（0 头、1 options、6 grid、16–28 pack 数组…），废弃下标只能留空占位，迁移靠 `auto-update.ts` 版本分诊——新系统应直接用带版本号、按名键的 JSON/二进制并用显式迁移（`docs/updates/v1.149.0/v1.149.0 - Desktop App and the TypeScript Migration.md:85-120`；`src/services/io/save.ts:148-215`；`load.ts:166-231`）。
- **不要全局替换 `Math.random` 且不要多套重建路径并行**：`Grid.generate` 首行即 `Math.random = Alea(seed)`（`grid-generator.ts:32`），新增任何随机调用都会改变后续全部结果；Keep/Risk/Resample/管线四套重建路径已出现行为漂移与 `MapRestoration` 千行补丁——应注入可派生的独立 RNG 流并统一重建入口。
- **不要在没有 Worker 边界的情况下照搬「一次生成几十万格」**：全仓库无 Web Worker（仅 PWA Service Worker，`src/app/lifecycle.ts:43`），生成与重算全部占主线程；100k 格虽标为实验档但默认 10k。自研若目标大世界，应从第一天就把生成器放到 Worker 并保持输入输出可序列化。

## 独特亮点（其他项目没有的）

- **可解释的语义地名**：地名的「含义（pattern+tokens+gloss）」随存档保存，支持改名、归化重拼、以谁命名的级联；覆盖约 78 个语言词库。
- **确定性的战斗模拟器**：7 类战斗、将领每回合评估战术、营每 8 秒 tick 决策、6 tick 一回合，支持 headless 重放与事件回放（`src/model/political/battle/battle.ts:863`；`battle-scale.ts:3`；`docs/domain/battles.md`）。
- **一日冻结的市场经济**：无随机、按轮转结算的生产/交易/订单与按市场腹地梯度定价（`src/model/economy/markets-generator.ts`；`docs/domain/economy.md`）。
- **地理化的历史记录**：`pack.events` 五类事件二分插入、随国界/国号变更 `followRelations/remapStates/repair`、按日历年平移（`src/model/story/events.ts:248-427`）。
- **渲染期海岸分形 + 高程模板 DSL**：中点位移按位置键控噪声生成海岸与湖岸，模板笔刷（Hill/Range/Trough/Strait/Mask/Invert…）可复现地形（`coastline-generator.ts:143-186`；`heightmap-generator.ts:27-122`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 网格从第一天就分「规则采样层」与「不规则社会层」，两者都用 SoA typed array 与整型 id 引用，存档只存点列与数组。
- 世界生成写成可排序、可单步重跑的步骤表；把「用户锁定」写进实体本身（`lock`）并配快照/按位置恢复，而不是靠 UI 记忆。
- 所有势力生长共用一个优先队列内核与可读成本表，用与格数挂钩的预算保持密度稳定，便于调参与测试。
- 命名拆成「语义（可序列化）+ 音系词库（可加载）」两层，使用按对象 id 隔离的随机流，改名可级联。
- 表现层用「图层注册表 + 视口裁剪物化」起步，但从一开始就为生成器预留 Worker 与纯函数边界。

## 局限与未验证项

- 未运行任何仓库脚本或测试；性能数字（战斗规划 ≤331 ms、6 tick ≤64 ms 等）来自 `docs/domain/battles.md:179` 与代码注释自述。
- 战斗（`general.ts` 3118 行、`battlefield.ts` 1824 行）与经济订单簿（`trade.ts` 1043 行、`production-generator.ts` 1252 行）未逐行核对，结论依官方 `docs/domain/battles.md`/`economy.md` 与关键片段。
- 控制器/UI、3D 视图、导出与 `auto-update.ts`（2705 行）未精读；行号基于 commit `65c74ff`，符号名更稳定。
- 报告中带 `[推断]`/`[归纳]` 的句子（统一 Dijkstra 为跨模块归纳、Worker 化可行性、缺全局 undo 的评价）非直接事实。

## 关键源码路径

- `src/model/graph/grid-generator.ts:31-48` — 第一级 `grid` 生成与种子入口
- `src/model/graph/pack-generator.ts:17-65` — 第二级 `pack` 重打包
- `src/model/generation-pipeline.ts:38-85` — 46 步生成管线声明
- `src/model/pipeline.ts:22-48` — 通用步骤执行器
- `src/utils/flat-queue.ts:2-60` — 二叉最小堆
- `src/model/society/cultures-generator.ts:1870-1947` — 文化扩张
- `src/model/political/states-generator.ts:456-522, 663-842` — 国家扩张与外交
- `src/model/society/names/meanings.ts:163-196` — 命名纯函数合成
- `src/renderers/layers.ts:264-411` — 图层注册表
- `src/services/io/save.ts:72-221` / `load.ts:270-463` — 存档与读档
- `docs/domain/semantic-names.md` / `economy.md` / `battles.md` — 三份权威子系统文档

## 置信度与推荐精读指数

- 置信度：高（核心 46 个源码文件全文/分段精读，附录 E 节 100 条锚点逐条核验；战斗与经济内部细节为中）| 精读指数：★★★★★ | 原文报告：`reports/25-fantasy-map-generator/REPORT.md`（约 17,157 中文字）
