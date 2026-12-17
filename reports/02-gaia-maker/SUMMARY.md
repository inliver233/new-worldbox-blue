# 02-gaia-maker 精炼摘要

- 项目：Gaia Maker | 来源：https://github.com/garkimasera/gaia-maker | commit：246ba31bf7f7e5341b865bf18e9fea175d04c0fb（单提交快照） | 许可证：GPL-3.0（代码）/ CC BY 4.0（assets）
- 技术栈：Rust edition 2024 + Bevy 0.15（仅应用框架/渲染/UI）+ bevy_egui 0.33 + bevy_kira_audio + noise + rand 0.9 + rayon + rmp-serde/zstd；自研 `tile-geom` 网格库 | 规模：309 文件，74 个 `.rs`、17,543 行 Rust，核心 `src/planet` 28 模块、`src/ui` 21 模块
- 架构范式：**单个大 Resource + 过程式流水线模拟**，ECS 只做插件/状态/事件/精灵；非逐格 ECS 实体
- 一句话定位：128×64 全球网格上的行星改造上帝模拟——量纲真实、查表近似的热力学/碳循环，叠加动物演化、6 时代文明、能源与事件叙事
- 成熟度：活跃/已发布（Steam app 3662040、v1.0.1、2026-06 快照、clippy CI）；仓库无测试、无完整提交历史，属“成品源码快照”

## 五大精华

1. **单 Resource 全量世界 + 固定顺序 `Planet::advance`**：`Planet{map: Array2d<Tile>, atmo, water, civs, events, stat, reports}` 是可序列化完整状态，`Sim` 是不可序列化的 SoA 双缓冲工作区；每周期严格按 大气→文明能源→事件→建筑→热传导→水文→生态→动物→文明→事件→统计 顺序执行（`src/planet/mod.rs:135-151`、`src/planet/sim.rs:11-76`）。
2. **能量平衡气候模型**：逐格辐射平衡 + 4 邻扩散，1 周期=1 天，每周期迭代 6 次；`albedo=sqrt(生物群系²+云²)`、CO₂/云温室查表、海拔削弱温室、海洋深水层热容与海气交换（`src/planet/heat_transfer.rs:48-102,183-222`）。水文为水汽双缓冲扩散 4 次 + 海平面二分 + 融雪（`src/planet/water.rs`）。
3. **碳—生物量闭环**：肥力由温度/湿度/氮分压查表上限决定，生物量增长消耗大气 CO₂ 并产 O₂，衰减时按 O₂/CO₂ 查表决定“释放 vs 埋藏成化石碳”，定居点人口压制周边生物量上限（`src/planet/biome.rs:43-186,284-325`）。
4. **6 能源×6 时代矩阵的文明模型**：需求=人口×时代人均能耗，供给来自周边风/光/水/地热、文明份额化石与赠礼、核能比例，按效率降序分配求加权效率，低于阈值则衰败；化石燃烧回写埋碳与 CO₂，形成“工业→变暖→生态退化”闭环（`src/planet/civ_energy.rs:114-303`、`assets/planet.params.ron:220-310`）。
5. **格子槽位 + SmallVec 事件的轻量实体**：`Tile{structure: Option<Structure>, animal: [Option<Animal>;3], tile_events: SmallVec<[TileEvent;4]>}`；动物是每格每体型一个“物种存量 n∈0..1”，用 Logistic、5×5 拥挤核、演化表与文明起源概率驱动；文明事件（瘟疫/颓废/战争/出埃及/载具/部队）均以格上事件搬运实现（`src/planet/animal.rs`、`src/planet/tile_event.rs`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **查表驱动环境物理**：所有响应函数写成 `Vec<(f32,f32)>` + 线性插值外置 RON，改平衡不改代码、可热调（`src/planet/misc.rs:4-27`、`assets/planet.params.ron`）
- [Must] **双缓冲 SoA 场做并行扩散**：并行只写新缓冲读旧缓冲再 `swap`，无锁且可多子步（`src/planet/heat_transfer.rs:53-102`、`water.rs:75-112`）
- [Must] **阈值+优先级+平均转移时间的群系迟滞相变**：避免气候抖动导致群系逐帧跳变，灾害事件可强制瞬移（`src/planet/biome.rs:194-265`）
- [Must] **统一上帝工具入口**：`CursorMode`+`CursorAction`，先校验资源（功率余量/材料/基因点）再改世界并调用不推进周期的 `Planet::update` 立即生效（`src/action.rs:32-200`、`src/planet/mod.rs:154-167`）
- [Should] **开局预热 150 周期**：新星球先自洽再交给玩家；历史环形采样 101 条用于图表与成就条件（`src/planet/new.rs:81-117`、`src/planet/stat.rs:59-87`）
- [Should] **梯形隶属函数替代布尔阈值**（温度/O₂ 适宜度）与 **统一滑条控制公式** `value*(1-r)+value*r*(ctrl/100)`（`misc.rs:52-78,105-109`）
- [Should] **模拟刷新率与渲染帧率解耦**：模拟用真实时间门控（250/100/自适应 ms），重绘 7/15/30 FPS，仅重建屏幕可见瓦片（`src/manage_planet.rs:189-243`、`src/draw.rs:173`）

## 避坑与不要照抄 Top 3

- **`FixedUpdate` 里用 `Time<Real>` 自门控**：步长不固定、非确定性；应改用 `Time<Fixed>` 累加 + 独立渲染节流（`src/manage_planet.rs:79,160-245`）
- **同一个 `OnceLock` 多处 `get_or_init` + 选表方向写反**：`civ.rs:176-197` 使“生物量下降状态转移表”成为死配置；类似还有 `ConstantDist` 区间写成 `mean-d..=mean-d`（`misc.rs:118-121`）与核爆释放碳缺乘数（`tile_event.rs:162-167`）
- **随机性不可复现、无测试、配置有漂移**：`Sim.rng` 不存档、`thread_rng` 派生、并行闭包内每格建 RNG；RON 存在结构体无对应字段的冗余项；CI 跑 `cargo test` 但源码 0 测试

## 独特亮点（其他项目没有的）

- 把“行星改造”拆成可调参数表上的**气候—碳—能源—文明**闭环，能让玩家用碳捕获、轨道镜、火山、太阳射线等工具在数万年内演绎雪球/温室逃逸与工业兴衰
- 3×3 角块拼贴 + 群系 `z` 层级的 2D 地形渲染，以及“全图单色 + 64 级半透明热力材质”叠加层（`src/draw.rs:109-220,532-544`、`src/overlay.rs:32-106`）
- 6 种初始星球 RON（大陆/沙漠/冰封/荒芜/群岛/教程）+ 动物数据文件可只加资产扩展生态链与演化网

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 若追求“行星/全球尺度物理一致”，用 **Resource + AoS 世界 + SoA 双缓冲场** 比逐 tile ECS 简单一个数量级，且存档/并行/加载都更好做
- 文明不要先写个体 AI：**先用“定居点槽位 + 能源矩阵 + 人口 Logistic + 时代阈值”** 拿到 80% 的叙事密度，再按需加代理层
- 把可调数值、阈值表、群系、动物、星球种子全部外置并加 schema 校验（`deny_unknown_fields`），否则配置漂移会悄悄失效
- 从第一天规定确定性 RNG 策略（世界种子 + 按格/事件归属子流）与固定步长；否则回放、多人同步都要返工
- 玩家操作务必“校验成本→改状态→重算派生→置脏重绘”一线贯通，并让暂停态下操作立即可见

## 局限与未验证项

- 未读全部 `ui/` 面板与 `tutorial.rs`、`audio.rs` 等；`tile-geom`、`bevy_asset_tar` 为外部/自研依赖，内部行为与 addon 覆盖机制未验证
- 性能/内存/存档体积为源码结构估算，未编译运行；README 的“real physics and geology”仅为量纲级近似，实为查表游戏模型
- 仓库仅一个 squash 提交，无法追溯设计演进；无 docs/CHANGELOG；自动瘟疫入口为空函数

## 关键源码路径

- `src/planet/mod.rs:54-74` — `Tile` 字段与量纲；`:135-167` `advance`/`update`
- `src/planet/sim.rs:11-76` — `Sim` 工作区
- `src/planet/heat_transfer.rs:48-102` — 大气温度迭代；`:183-222` 温室/初始温度
- `src/planet/water.rs:38-162` — 海平面、降雨、融雪
- `src/planet/biome.rs:43-186` — 肥力/生物量/碳埋藏；`:194-265` 群系迁移
- `src/planet/animal.rs:44-187` — 动物生命周期；`:212-260` 承载力与文明概率
- `src/planet/civ.rs:15-146` — 文明主循环；`:267-312` 科技升代
- `src/planet/civ_energy.rs:114-303` — 能源分配与化石碳释放
- `src/planet/tile_event.rs:41-183,227-337` — 格事件与载具
- `src/manage_planet.rs:160-245` — 速度节流/自动存档/刷新
- `src/saveload.rs:57-189` — MessagePack 存档格式
- `src/draw.rs:109-220,461-530` — 拼块地形与叠加层渲染
- `assets/planet.params.ron:1` — 全部物理/文明参数；`assets/biomes/list.biomes.ron:1` 群系定义

## 置信度与推荐精读指数

- 置信度：高（核心 28 个 planet 模块与存档/渲染/资产管线均逐行精读；仅外部 `tile-geom` 与部分 UI 未验证） | 精读指数：★★★★☆（4/5，对“行星尺度生态—文明模拟”与 Bevy 工程组织有直接参考价值） | 原文报告：`reports/02-gaia-maker/REPORT.md`（中文约 1.24 万字，全文约 5.5 万字符）
