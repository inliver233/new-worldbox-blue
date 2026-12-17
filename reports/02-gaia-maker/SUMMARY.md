# 02-gaia-maker 精炼摘要

- 项目：Gaia Maker | 来源：https://github.com/garkimasera/gaia-maker | commit：246ba31bf7f7e5341b865bf18e9fea175d04c0fb（单提交快照） | 许可证：GPL-3.0（代码）/ CC BY 4.0（assets）
- 技术栈：Rust edition 2024 + Bevy 0.15（仅应用壳/渲染/UI）+ bevy_egui 0.33 + bevy_kira_audio + noise + rand 0.9 + rayon + rmp-serde/zstd；自研 `tile-geom` 网格库 | 规模：309 文件，74 个 `.rs`、17,543 行 Rust；核心 `src/planet` 28 模块、`src/ui` 21 模块
- 架构范式：**单个大 Resource + 过程式流水线模拟**；ECS 只做状态/事件/系统排序/精灵，非逐格实体
- 一句话定位：128×64 全球网格上的行星改造上帝模拟——量纲真实、查表近似的热力学/碳循环，叠加动物演化、6 时代文明、6×6 能源矩阵与事件叙事
- 成熟度：活跃/已发布（Steam app 3662040、v1.0.1、2026-06 快照、clippy CI）；仓库无测试、无完整提交历史，属“成品源码快照”
- 配套文档：`READING_LOG.md`（逐文件台账，精读 53 个 `.rs`）、`ESSENCE.md`（19 条精华卡）、`APPENDIX.md`（字段表/参数表/公式/调用链/125 条证据锚点/术语）、`DEEP_DIVE_bevy_ecs_patterns.md`（11 个可迁移模式+反模式）、`notes/`（5 篇 Agent Note，verify=ok）

## 五大精华

1. **单一 `Planet` Resource + `Sim` SoA 双缓冲**：`Planet{map: Array2d<Tile>, atmo, water, civs, events, stat, reports}` 即完整存档（`src/planet/mod.rs:118-132`）；`Sim` 放不存档的派生场，扩散用读旧写新 + `swap` 供 rayon 并行（`src/planet/sim.rs:11-76`、`src/planet/heat_transfer.rs:54-101`、`src/planet/water.rs:75-112`）；`Planet::advance` 固定 12 阶段（`src/planet/mod.rs:135-151`）。
2. **能量平衡气候（EBM）**：1 周期=1 天；日照按纬度表、反照率 `sqrt(α_b²+α_c²)`、CO₂+云温室查表并按海拔衰减、每周期 6 次双缓冲温度子迭代、海洋深水层与海气交换（`src/planet/heat_transfer.rs:48-102,183-222`）；水汽 4 次子迭代 + 海平面二分 + 融雪（`src/planet/water.rs`）。
3. **碳—生物量—氧闭环**：肥力上限三因子查表；生物量增长消耗 CO₂ 产 O₂，衰减按 O₂/CO₂ 查表决定“释放 vs 埋藏成化石碳”；定居点人口压制生物量上限（`src/planet/biome.rs:43-186,284-325`、`src/planet/atmo.rs:89-105`）。
4. **6 能源×6 时代文明引擎**：需求=人口×时代人均能耗（10→420 GJ）；供给来自周边风/光/水/地热与按人口分摊的化石/赠礼/核能；按效率降序贪心求加权效率，低于门槛则 Deserted；化石耗碳回写埋碳与 CO₂，生态冲击折算生物质消费（`src/planet/civ_energy.rs:114-303`、`assets/planet.params.ron:253,272-305`）。
5. **格子槽位 + SmallVec 事件的轻量实体**：`Tile{structure: Option<Structure>, animal: [Option<Animal>;3], tile_events: SmallVec<[TileEvent;4]>}`；动物为每格每体型一个“物种存量 n∈0..1”，Logistic + 5×5 拥挤核 + 梯形适宜度；32 种动物只加 RON+PNG+文案（`src/planet/mod.rs:54-74`、`src/planet/animal.rs:44-260`、`src/planet/tile_event.rs:4-39`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **查表驱动环境物理**：所有响应函数 `Vec<(f32,f32)>` + 线性插值，集中 RON（`src/planet/misc.rs:4-27`、`assets/planet.params.ron`）
- [Must] **双缓冲 SoA 场做并行扩散**：无锁、多子步，读旧写新后 `swap`（`src/planet/heat_transfer.rs:53-102`、`src/planet/water.rs:74-112`）
- [Must] **阈值+优先级+平均转移时间的群系迟滞相变**：避免逐帧跳变，灾害事件可强制即时迁移（`src/planet/biome.rs:194-265`、`assets/biomes/list.biomes.ron`）
- [Must] **统一上帝工具入口**：`CursorMode`(10 态)+`CursorAction`，先校验功率余量/材料/基因点，再改世界并调用不推进周期的 `Planet::update` 立即生效（`src/screen.rs:33-45`、`src/action.rs:32-200`、`src/planet/mod.rs:154-167`）
- [Should] **开局预热 150 周期**：新星球自洽后再交给玩家；历史环形采样 101 条供图表与成就回查（`src/planet/new.rs:81-117`、`src/planet/stat.rs:59-87`）
- [Should] **脏标记 + 可见瓦片范围全量重建渲染**，默认 7/15/30 FPS 可调（`src/draw.rs:109-220,461-548`、`src/manage_planet.rs:235-243`、`src/screen.rs:284-296`）
- [Should] **Requirement 枚举三处复用**（成就/教程/UI 门槛）与 **统一滑条公式** `value*(1-r)+value*r*(ctrl/100)`（`src/planet/requirement.rs:5-108`、`src/planet/misc.rs:105-109`）

## 避坑与不要照抄 Top 3

- **`FixedUpdate` 里用 `Time<Real>` 自门控**：步长不固定、非确定性；应改用 `Time<Fixed>` 累加 + 独立渲染节流（`src/manage_planet.rs:79,160-245`）
- **实测缺陷**：`src/planet/civ.rs:176-197` 同一 `OnceLock` 两次 `get_or_init` 且选表反向；“生物量下降权重表”成为死配置；另 `ConstantDist` 区间写成 `mean-d..=mean-d`（`src/planet/misc.rs:118-121`）、核爆释放碳缺乘数（`src/planet/tile_event.rs:162-167`）、`Cost::Power` 两处 `todo!()`（`src/planet/resources.rs:48`、`src/ui/help.rs:229`）
- **配置漂移与不可复现**：RON 存在 `SimParams` 无对应字段的冗余项被 serde 静默忽略；`Sim.rng` 不存档、`thread_rng` 派生、并行闭包每格建 RNG；CI 跑 `cargo test` 但源码 0 测试（`src/planet/sim.rs:97`、`src/planet/biome.rs:196`、`src/planet/map_generator.rs:21`、`.github/workflows/ci.yml:23-25`）

## 独特亮点（其他项目没有的）

- 把“行星改造”做成**气候—碳—能源—文明**闭环：碳捕获/轨道镜/火山/太阳射线等工具能在数万周期内演绎雪球/温室逃逸与工业兴衰（`src/planet/heat_transfer.rs`、`src/planet/biome.rs`、`src/planet/civ_energy.rs`）
- 3×3 角块拼贴 + 群系 `z` 层级 + 图集单色化 + 64 级半透明热力叠加层，用极简资产实现平滑地形与 6 种数据图层（`src/draw.rs:109-220,532-544`、`src/overlay.rs:38-106`）
- 存储极简：仅 `Planet` 进档（rmp+自描述头+zstd/gzip），`Sim` 读档重建；`SaveState` 目录化多存档 + 自动/手动保留数（`src/saveload.rs:57-189,284-315`）
- 数据扩展友好：6 初始星球、20 动物、10 群系、8 太空建筑均为 RON；`Requirement` 统一教程/成就/门槛（`src/assets.rs:182-411`、`src/planet/requirement.rs`）

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 全球尺度物理/生态用 **Resource + AoS 世界 + SoA 双缓冲**，不要逐 tile ECS；仅为“可见个体/军队”预留轻量代理池（见 `notes/rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md`）
- 文明先用“定居点槽位 + 能源矩阵 + Logistic 人口 + 时代阈值”拿到 80% 叙事密度，再按需加个体 AI（`src/planet/civ.rs`、`src/planet/civ_energy.rs`）
- 数值表、阈值、动物、星球、文案全部外置，并启用 schema 校验与表单调性检查，防止配置静默漂移
- 第一天确定确定性 RNG（世界种子 + 按格/事件哈希子流）与固定步长；否则回放/同步/联机需返工
- 玩家操作走“校验成本→改状态→重算派生→置脏重绘”一条链，并让暂停态立即可见（`src/action.rs`、`src/planet/action.rs`）

## 局限与未验证项

- 核心 28 个 planet 模块与存档/渲染/资产/教程/平台均已精读；`src/ui` 中 main_menu/saveload/stat(后半)/help(前半)/reports/debug_tools 等 20 个非核心文件仅检索，未逐行读
- `tile-geom`（git 未钉 rev）、`bevy_asset_tar` 源码不可见，内部布局/覆盖机制未验证；未编译运行，性能/内存/存档体积均为源码推断
- README 的“real physics and geology”仅为量纲级近似；无季节/洋流/磷循环；自动瘟疫入口为空函数；仓库仅一个 squash 提交、无 docs/CHANGELOG、无测试

## 关键源码路径

- `src/planet/mod.rs:54-74,118-167` — `Tile`/`Planet`/`advance`/`update`
- `src/planet/sim.rs:11-76,198-240` — `Sim` 工作区、演化表
- `src/planet/heat_transfer.rs:48-102,183-222` — 温度迭代、温室、初始温度
- `src/planet/water.rs:38-162` — 海平面、降雨、融雪
- `src/planet/biome.rs:43-186,194-265` — 肥力/生物量/碳循环、群系相变
- `src/planet/animal.rs:44-187,212-260` — 动物生命周期、承载力、文明概率
- `src/planet/civ.rs:15-146,148-203,267-312` — 文明主循环、状态机、科技
- `src/planet/civ_energy.rs:114-303` — 能源分配、化石碳释放
- `src/planet/tile_event.rs:41-183,227-337` — 格事件与载具
- `src/manage_planet.rs:63-93,160-245,253-399` — 调度、速度节流、存档/读档
- `src/saveload.rs:57-189` — MessagePack 存档格式
- `src/draw.rs:109-220,461-530` — 拼块地形与叠加层渲染
- `src/assets.rs:182-411` — RON 合并与图集布局
- `src/planet/defs.rs:630-1000` — `SimParams`/`EventParams` 全部参数；`assets/planet.params.ron:1` 具体数值
- `src/tutorial.rs:63-90,195-252`、`src/ui/control.rs:90-297`、`src/ui/new_planet.rs:169-198` — 教程/滑条/自定义星球

## 置信度与推荐精读指数

- 置信度：高（53 个 `.rs` 全文精读 + 4 个配置文件全文；512 条 REPORT 锚点、400+ APPENDIX 锚点、100+ ESSENCE 锚点均经脚本核对存在且行号在范围内） | 精读指数：★★★★☆（4/5，对“行星尺度生态—文明模拟”与 Bevy 工程组织有直接参考价值） | 原文报告：`reports/02-gaia-maker/REPORT.md`（中文约 1.98 万字）+ `APPENDIX.md`（约 0.42 万中文字）+ `ESSENCE.md`（19 条）+ `notes/`（5 篇）
