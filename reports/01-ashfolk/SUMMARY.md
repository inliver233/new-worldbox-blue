# 01-ashfolk 精炼摘要

- 项目：Ashfolk | 来源：https://github.com/imsvidskiy/ashfolk | commit：9c92bb860cb06cebd125a020bc0b5e2b01a5e56f（挤压快照） | 许可证：MIT（`src/audio/sounds` 音频例外，All rights reserved，`README.md:114-115`）
- 技术栈：TypeScript 7 / Bun 1.4.5 / Vite 8 / React 19.3 / three.js 0.187 WebGPU+TSL / Zustand 5 / zod 4 / Comlink / pure-rand xoroshiro128+ / simplex-noise / Vitest+Playwright | 规模：约 1282 文件（96MB，多为音视频），`src` 非测试约 9.96 万行、测试约 4.52 万行（370 个测试文件、约 2089 个 it），核心目录 `simulation` 26,370 行、`rendering` 19,453 行、`models` 19,091 行、`generation` 9,681 行
- 架构范式：Web Worker 内“SoA typed-array 网格 + 活跃集 + 普通对象实体 + 固定顺序系统”的混合模拟，主线程只经单向帧/带时间戳命令批交互
- 一句话定位：浏览器端浮岛上帝模拟器，按种子生成带河湖瀑布与四季的 640×640 世界，玩家释放 29 种神力，观察最多 10 个部落历经 6 个时代、19 项科技与世仇袭击
- 成熟度：活跃（版本 0.15.0，`package.json:4`；`docs/roadmap.md:5` 最后审于 v0.10.0、`DOCS-DELTA.md:5` 记到 0.12.6；有 `.claude/` 自动化 `/ship` 流程，`AGENTS.md:37-45`）

## 五大精华
1. **Worker 单向契约 + 带时间戳命令批**：`advance(realSeconds, commands, commandTimes)` 在双时间轴上切片（墙钟 0.25s 上限、每批最多 40 tick、tick=0.1s），主线程保持单在途 RPC 背压（`src/workers/simulation-worker-api.ts:20-25, 70-105`、`src/simulation/simulation.ts:45-46, 578-659`）。
2. **typed-array 世界 + 活跃集 + 脏区追踪**：12 层地形、8 字段地表全部装在 typed array；火/热只走 `CellSet` 活跃索引；帧用行位图与单包围盒补丁增量传输并可 `transfer`（`src/simulation/world/world-state.ts:61-100`、`src/world/cell-set.ts:1-87`、`src/world/change-tracking.ts:54-133`、`src/simulation/frame-builder.ts:28-125`）。
3. **种子生成 + 稀疏差分 + 指纹守卫生成器变化**：存档只存种子、选项与相对生成结果的稀疏差异；32 位 `generationFingerprint` 不一致时弹 `LandChangedDialog` 让玩家知情选择，而非悄悄坏档（`src/simulation/world/world-state.ts:150-331`、`src/generation/generation-fingerprint.ts:45-111`、`src/features/saves/land-changed-dialog.tsx:35-59`）。
4. **权重工作选择 + Job 状态机**：部落成员每 tick 在 13 项 `WORK_OPTIONS` 与 5 项 `ERA_WORK_OPTIONS` 里按权重抽取，`Job` 是 `update(tick): Job | null` 的可替换小对象，打断按 `UNWAVERING/STEADFACT/NIGHT_JOBS` 分类（`src/simulation/society/work-planner.ts:38`、`src/simulation/society/era-work.ts:21`、`src/simulation/society/jobs/job.ts`、`src/simulation/society/decisions.ts`）。
5. **两级寻路与生态演替**：40m 区域图（CSR 邻接+桥/溪跳边+连通分量）+ 区域 A* + 格 A* + LOS 拉直；植被用 `climaxOf(world, cell)` 哈希与 72 天上限走向顶极，火后演替受残冠、种子库与地表雪/湿/焦条件约束（`src/simulation/agents/land-areas.ts:56`、`src/simulation/agents/navigation.ts`、`src/simulation/agents/movement.ts`、`src/simulation/nature/succession.ts:31, 72, 185-193`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **提交即命令、渲染只读帧**：主线程采集输入带时间戳，模拟每 tick 消费；帧是可 `transfer` 的 typed array 包，渲染侧 `WorldMirror` 镜像（`src/workers/simulation-worker-api.ts:20-25`、`src/game/world-mirror.ts:114`、`src/simulation/frame.ts:136-168`）。
- [Must] **SoA 网格 + 活跃集**：40 万格不建对象；火、热、燃烧只遍历 `CellSet` 紧凑索引，`retain` 原地压缩（`src/world/cell-set.ts:3-87`、`src/simulation/nature/fire.ts:97-103`）。
- [Must] **稀疏差分存档 + 生成指纹**：体积小但必须对生成器变化诚实；配名称表（`PLANT_SPECIES_NAMES`）与缺省字段迁移旧档（`src/simulation/saved-world.ts:205, 231-239`、`src/generation/generation-fingerprint.ts:45-111`）。
- [Should] **分片/稳定跳过保预算**：地表每 tick 只算 32 行且时间量 ×20，段内无变化即整段跳过；水体重算 0.7s 静默去抖（`src/simulation/nature/surface.ts:8-24`、`src/simulation/world/water-recomputation.ts:11`）。
- [Should] **数据注册表 + 边界校验**：21 种命令 zod 判别联合在 worker 边界校验；神力经 `PowerServices` 统一注入；内容表（时代/科技/建筑/群系）与逻辑分离，`biome.jsonc:44-104` 用 `noRestrictedImports` 强制分层。

## 避坑与不要照抄 Top 3
- **每格强对象与每系统全图扫描**：作者自述 `Simulation` 达 969 行、新增火山改 35 文件、手工具改 41 文件；10Hz 下全图扫 40 万格不可行（`docs/plan.md:48-79`）。应早用 active set 与分片，但别学其“注册点分散”到要写脚本查漏。
- **帧字段三处手工同步**：`frame.ts`、`FrameBuilder`、`frameBuffers` 漏一处即 detached buffer（`docs/plan.md:67-68`）。应把字段表与 transfer 清单合并为单一数据源。
- **种子+差分存档遇上生成器变更**：0.6.4 河流改造让旧档把编辑恢复到新河道上（`docs/plan.md:80-101`）。自研第一天就应把基础层压缩存档或把生成器版本纳入设计，不要事后补指纹与提示框。

## 独特亮点（其他项目没有的）
- 在纯浏览器/WebGPU 栈上实现完整“worker 模拟 + 增量帧 + 单在途背压”，并用 Playwright 浏览器测试钉住渲染与模拟联调（`vite.config.ts:34-121`）。
- 生态与水文耦合的真实度：填洼/汇流阈值生成河湖、运行时改地形 0.7s 后重跑 hydrology 并有 5s 湖面缓升（`src/simulation/world/water-recomputation.ts:101-193`）。
- 以“每格哈希顶极 + 恢复预算”取代 O(群落) 生态状态，几乎零内存地表现火后/砍伐后演替（`src/simulation/nature/succession.ts:72, 185-193`）。
- 明确写下架构“不做”清单：No ECS、No event bus、No per-version save migrations、No GPU compute for reactions（`docs/plan.md:685-694`），可当治理样本。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 模拟从第一天放 Worker，通信契约先定为“带时间戳命令批 + 每帧一致的增量帧”，不要等性能崩了再搬。
- 网格数据用 SoA typed array + 活跃集 + 行/区域脏追踪，天然服务增量渲染、存档差分与 transfer。
- 存档选“种子重生成 + 稀疏差分”时，必须自带生成指纹守卫与玩家知情 UI；否则改一次地形算法就坏全部旧档。
- 部落 AI 用“权重表 + 可序列化 Job 状态机 + 优先级决策链”比行为树更易存档、调试与加内容；打断分类要显式。
- 寻路分层（区域图 A* → 格 A* → 直线拉直），并把重规划失败/放弃次数设上限，避免 10Hz 下卡死模拟。

## 局限与未验证项
- 仓库为单提交挤压快照，无法评估提交频率与历史演化，版本节奏只能据文档 `[自述]`。
- 未逐行读 `src/rendering` 着色器/材质、`src/models` 程序化建模细节、`src/audio` 多数文件与 `jobs/*` 各具体任务实现；部分结论为 `[归纳]`（详见 `READING_LOG.md` 文末）。
- 确定性仅“同一 V8 内”成立（`docs/plan.md:126-148`），跨引擎/浏览器未保证；无实机跑游戏验证性能数字。

## 关键源码路径
- `src/workers/simulation-worker-api.ts:20-25, 144-194` — Worker 四方法门面、transfer 清单与读档重生成
- `src/simulation/simulation.ts:45-46, 186-247, 578-659, 854-917` — tick 上限、墙钟/游戏钟、`advance`、快照
- `src/simulation/world/world-state.ts:61-100, 150-331` — 世界字段与稀疏差分
- `src/world/cell-set.ts:1-87`、`src/world/change-tracking.ts:54-133` — 活跃集与脏区
- `src/generation/world-generator.ts:40-58, 173-330`、`generation-fingerprint.ts:45-111` — 生成管线与指纹
- `src/simulation/nature/fire.ts:9-32, 148-251`、`surface.ts:8-24`、`succession.ts:72, 185-193` — 火/地表/演替
- `src/simulation/society/work-planner.ts:38`、`decisions.ts`、`jobs/job.ts`、`progress.ts` — 工作选择/Job/科技
- `src/simulation/agents/land-areas.ts:56`、`navigation.ts`、`movement.ts` — 两级寻路与转向
- `src/features/saves/world-saver.ts:7, 27`、`saves-store.ts:7`、`src/features/saves/save-database.ts` — 四态保存、重试与 60s 自动保存
- `src/game/world-mirror.ts:114`、`src/rendering/terrain/patch-grid.ts:79`、`src/game/game-engine.ts` — 镜像与实例化 LOD
- `docs/plan.md:48-79, 80-101, 126-148, 685-694`、`docs/roadmap.md:80-88` — 自述痛点、存档规则与“不做”清单

## 置信度与推荐精读指数
- 置信度：高（核心模拟/生成/存档/渲染耦合点均有全文或分段精读与 `路径:行号` 锚点；渲染着色器与任务细节未读已标注） | 精读指数：★★★★★ | 原文报告：`reports/01-ashfolk/REPORT.md`（约 20855 字）
