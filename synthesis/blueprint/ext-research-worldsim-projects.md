# 扩展来源调研：世界模拟 / 人工生命 / 生态 / 历史模拟与像素沙盒开源项目（ext-research-worldsim-projects）

> **文档性质**：蓝图专项"扩展来源"调研稿，供《新世界盒》蓝图 R1 融合与专题/分册引用；不改写任何草案正文，不重复 43 个输入目标的调研。
> **日期**：2026-12-17。**调研人**：扩展来源调研子进程（worldsim/ALife/生态/历史/像素沙盒方向）。
> **路径别名**：`草案/` = `从零开始的全新worldbox文档大全（也是最初的草案）/`；`调研/<id>/` = `reports/<id>/`；`ext 仓库/` = `repos/ext-worldsim/`；`ext 资料/` = `web_refs/ext-worldsim/`；`审查/` = `E:/worldbox-审查/`。
> **证据等级**：【源码】= 本稿直接读到源码/配置；【文档】= 公开 wiki / 官方文档 / 访谈 / 技术分享；【自述】= 项目方自报数据，本稿未复现；【摘要】= 转引自 43 份 `reports/<id>/SUMMARY.md`（二手）；【推断】/【归纳】= 本稿判断；[待验证] = 尚未核实。
> **去重声明**：43 目标中的 03-worlds、04-songs-of-foss、05-stella-dei、20-powder-toy、21-sandspiel、22-sands-of-rust、23-thrive、24-alien、25-fantasy-map-generator、26-worldengine、27-neighborly、28-cultivation-world-sim、31-neomodloader、35-dfhack、36-df-structures、w01-gleba 等已覆盖"世界历史模拟器 / 落沙 / 人工生命 / 世界生成"的主干，本稿只在 §4 引用它们的结论，不再重复调研；本稿新增的是 43 目标之外的项目与本地只读资料（Sandboxels、The Bibites、OpenFront.io、Songs of Syx、Dwarf Fortress 公开设计资料、Noita、Sovereign、Aevum、PoliticalWorld、Emergent Garden 等）。

---

## 0. 执行摘要

**一句话结论**：43 个目标之外仍有三类高价值补充来源——（A）**内容规模样板**：Sandboxels 用一份 21,523 行单文件承载 509 个元素、48 个行为预设与 1,320 条声明式反应，并用 540 个 `.js` Mod（`mods/` 共 544 个文件）扩展，证明"元素数量"不是主要瓶颈，**规则的组织方式与上限纪律**才是；（B）**宏观历史与确定性样板**：Dwarf Fortress 的"历史=零玩家策略模拟的日志"、OpenFront.io 的"确定性内核 + Intent→Turn→Execution + 每 10 tick 哈希 + 回放校验"、Sovereign 的"契约包 + golden hash + 无头 CLI"、Aevum 的"全局事件时间线 + 因果锥 + 观察即提交"，共同给出蓝图 §12 确定性存档与 §08 宏观历史可直接借用的工程形式；（C）**WorldBox 本体机制拆解**：本地 `wb-distillation`（0.51.2 build 719）显示其内容规模是 **Asset × Library × Trait × Behaviour 四类相乘**（2,906 类型、21,566 方法、132 枚举、272 个 `ai.behaviours.*` 类型），而非"元素表"式平铺。

**关键数字**

| 项 | 数值 |
|---|---|
| 本次新增调研/资料源 | 16 个（深访 10 个 + 发现扫描 6 个），另 4 份本地 WorldBox/工具资料 |
| 新增精读源码仓库（≤30MB，共 2 个） | Sandboxels（`index.html` 21,523 行 / 729,288 B；509 元素；48 行为预设；544 Mod 原始计数）；OpenFront.io engine 三包（166 个 `.ts` / 55,486 行） |
| 新增本地只读源码参考 | Sovereign、PoliticalWorld、HerzMapper、ClassicalEconomics、sandengine |
| 抓取的公开文档 | Bibites Wiki 46 页（wikitext）、Songs of Syx Wiki 15 页、DF Wiki 4 页、OpenFront `docs/` 3 篇 + mapgen README、Noita（Wikipedia + GDC 2019）、Aevum/其它 README 共 10 份 |
| 对蓝图的修改建议 | WS-01 … WS-24（§5） |
| 开放问题 | Q-WS-01 … Q-WS-08（§6） |

**五条最重要的发现**

1. **Sandboxels 是"内容规模"的正例、"确定性"的反例**：元素只需写 `color/behavior/reactions/tempHigh/stateHigh/density/...` 等属性；3×3 行为网格 DSL（`M1/M2/SP/SA/DL/DB/CH`）让 48 个行为预设覆盖 509 个元素；但 `tickPixels()` 每 tick 复制并洗牌 `currentPixels`、到处 `Math.random()`、Mod 直接改全局 `elements` 对象，不可复现、无 schema 版本（`ext 仓库/sandboxels/index.html:17076-17132`、`:14328-14420`）【源码】。
2. **宏观历史的两条成熟路线与一条新形式**：DF 把历史定义为"带松散回合规则和糟糕 AI 的巨型零玩家策略游戏，历史只是它的日志"（Toady One 访谈，DF Wiki `World_generation`）【文档】；43 目标中的 Worlds 是事件驱动离散时间 + 无事件跳日期【摘要】；本次新增 Aevum 把"未观察区域的远区 LOD"形式化为"确定性 DES + 因果锥 + `observe()` 追算"（PANP2010/aevum README）【自述】。
3. **确定性必须做成包边界、状态字段与测试，而不是约定**：OpenFront 的 core 是"纯 TS、零依赖、必须完全确定"的独立包，并有 `LayerBoundaries.test.ts` 强制依赖方向（`ext 仓库/openfront/docs/Architecture.md:7-20`）；每 10 tick 发一次 `hash` 更新（`GameImpl.ts:690-697`）；回放时逐 tick 校验哈希并"在首个不匹配处停止"（`docs/Replays.md`）【源码】。Sovereign 同 seed 在浏览器/Node/CLI 逐字节一致并输出 128 位 hash【文档】。
4. **"一个人一个永久编号"与"万人级城市"可以并存，但需要聚合-展开一致性**：Songs of Syx 以"每城最多 10,000 居民、大部分自动化、只保留关键决策"运行（官网 + Wiki `Taxes`）【文档】；这与蓝图的 LOD 分频方向一致，但蓝图铁律 2 要求远景聚合体可展开为真实成员 ID，因此需补一条"聚合视图 ↔ 名册逐项一致"的验收测试（WS-14）。
5. **像素沙盒的性能路线在 43 目标内已很完整，本次补的是"内容组织 + 上限纪律"**：Powder Toy 双网格（612×384 像素 + 153×96 粗格）、Sandspiel 4 字节 Cell、sands-of-rust 块元胞自动机、ALIEN CUDA 管线【摘要】均已覆盖物理层；Sandboxels 提供的可迁移点是 `maxPixelCount = 13861` 的硬上限、`updateOrder` 显式排序、多像素关系组（`_r`）与"行为预设 + 3×3 网格"的声明式规则；OpenFront 的 `Uint8 terrain + Uint16 state` 位打包地图则是实体/领土层的内存样板【源码】。

---

## 1. 调研设计与项目总表

### 1.1 检索过程

- **GitHub Search API**（2026-12-17，代理 `127.0.0.1:7892`）检索词：`bibites`、`aevum simulation`、`god simulator game`、`civilization evolution simulation`、`artificial life ecosystem simulation`、`pixel falling sand game`、`colony sim godot`、`history generator simulation world`、`world history simulator`、`emergent garden`、`rimworld clone`、`god sim open source`。受 60 次/小时核心速率限制，未跑完 `topic:god-game` 等主题检索，已在 §8 声明。
- **WebSearch / WebFetch**：The Bibites Fandom Wiki（改走 MediaWiki API 取 wikitext，因 Cloudflare 拦截 HTML）、Songs of Syx Fandom Wiki（API）与官网、Dwarf Fortress Wiki（`dwarffortresswiki.org` API）、Noita（Wikipedia + GDC Vault 检索）、GitHub raw README。
- **本地只读**：`审查/refs/sandboxels`（空工作树的 git 对象，用于核对 commit 与 `index.html`）、`审查/refs/{politicalworld, sovereign, herzmapper, classicaleconomics, sandengine, wb-distillation}`、`审查/reports/07-worldbox.md`。
- **克隆**（仅 2 个，均 ≤30MB）：`ext 仓库/sandboxels`（浅克隆后删除 `.git`/`fonts` 与大部分 `mods`，保留 `index.html`、`license.txt`、`lang/` 与 8 个代表性 Mod；commit `e0e986b5299062a02b96d7c63b988f9c2e8f9ece`，2026-06-03）；`ext 仓库/openfront`（`--filter=blob:none --sparse`，仅检出 `packages/engine`、`engine-lib`、`engine-api`、`docs`；HEAD `0dfe96249675c3b58585d88595f316fabde60a73`，2026-12-16）。所有抓取物与笔记在 `ext 资料/<项目>/`。

### 1.2 项目总表

| 项目/资料 | 类别 | 技术栈 / 许可 | 规模（证据） | 证据深度 | 对蓝图的主要价值 |
|---|---|---|---|---|---|
| **Sandboxels** | 网页落沙沙盒 | 单文件 JS / R74n Content License v1.1（非 OSI） | `index.html` 21,523 行；509 元素；48 行为预设；245 reactions 块 / 1,320 `elem1` 条；544 文件 / 540 `.js` Mod（原仓）【源码】 | 源码精读 | 内容组织、3×3 行为 DSL、Mod、像素沙盒上限 |
| **The Bibites** | 人工生命/神经进化 | C#/Unity，闭源 | Wiki 239 页；34 基因；33 输入 + 15 输出神经元；`.bb8` 文本存档【文档】 | 公开文档 | 生态/演化/神经决策/能量公式 |
| **OpenFront.io** | 浏览器实时国家 RTS | TypeScript / AGPL-3.0 | engine 三包 166 文件 / 55,486 行；全仓约 1GB【源码】 | 源码精读 | 确定性内核、Intent→Execution、哈希回放、国家 AI、位打包地图 |
| **Songs of Syx** | 城市建造/大人口 | 闭源（Java 系，未核） | Wiki 178 页；每城最多 10,000 居民；8 种族【文档】 | 公开 wiki+官网 | 万人级个体 + 自动化、种族偏好表、道路连通外交 |
| **Dwarf Fortress** | 世界模拟 | 闭源；社区 DFHack/df-structures（43 已覆盖） | 世界尺寸 17²…257² region tile；2,000 年历史【文档】 | 公开 wiki+访谈 | 宏观历史生成、Legends 分类、拒绝重试 |
| **Noita** | 像素物理沙盒 | 闭源，引擎 "Falling Everything" | 公开资料级【文档】 | 公开资料 | 像素 CA + Box2D 刚体分层、可破坏世界 |
| **Sovereign** | 确定性地缘政治 | TypeScript / MIT | 2,000×2,000 瓦片；26 群系；22 资源；12 国【源码/文档】 | 本地源码+README | 契约包、golden hash、无头 CLI、上帝干预=命令日志 |
| **Aevum（PANP2010）** | 确定性 DES 库 | Java 21 / MIT，v0.1.0 | 7 模块；144 测试【自述】 | README | 因果锥、观察即提交、远区 LOD 形式化 |
| **Aevum（steloforge）** | 角色心智原型 | Python | 165 tests【自述】 | README | 角色 needs/memory/emotion 字段清单 |
| **PoliticalWorld** | WorldBox 政治 Mod | C# / MIT；API 1.19.0 | 10+ 运行时模块【源码】 | 本地源码 | Mod 公共 API、事件总线、错峰管线、动态国名 |
| **wb-distillation** | WorldBox 0.51.2 拆解 | JSON/IL 索引 | 2,906 类型 / 21,566 方法 / 15,668 字段 / 132 枚举【源码】 | 本地只读 | WorldBox 内容规模的量化证据 |
| **HerzMapper** | WorldBox 地图工具 | Rust | 272 行【源码】 | 本地源码 | `.wbox` 格式（zlib JSON、1 格=64px） |
| **ClassicalEconomics** | WorldBox 经济 Mod | C# | 主文件 62KB；约 140 内部调参【源码】 | 本地源码 | 节奏/难度/性能预设与参数治理 |
| **sandengine** | GPU 落沙引擎 | Rust + GLSL compute | 本地【源码】 | 本地源码 | GPU CA + CPU Box2D 刚体混合 |
| **Emergent Garden** | 粒子涌现玩具 | Python/Pygame，CC0（README 末尾又写 MIT） | 单粒子类型【文档】 | README | 反例：名字大于实质 |
| sim-rs / WorldSim / WhatIfSimulator / EmergenWorld / IsekaiWorld / rush-world | 早期同类 | Rust/C#/C++/Python | README 级 | 发现扫描 | 仅记录方向与成熟度 |

### 1.3 关于 "Aevum" 与 "WorldHistorySimulator" 的检索结论

- GitHub 搜索 `aevum simulation` 未发现成熟的"世界历史模拟"项目；命中两个同名仓库：`PANP2010/aevum`（Java 确定性离散事件模拟库，面向 Minecraft 殖民地/帝国类 Mod，0 star、v0.1.0）与 `steloforge/Aevum`（Python 角色心智原型，0 star）。二者都不成熟，但前者提出的"世界真相=全局确定性事件时间线、方块只是缓存"与蓝图远区 LOD 问题高度同构，故纳入 §2.8 单独评述【检索结论】。
- `world history simulator` 搜索首位是 `Zematus/Worlds`（即 43 目标的 03-worlds，已深访）；其余为 `RyanBabij/WorldSim`、`danieloakman/sim-rs`、`Samuele-Angeletti/WhatIfSimulator`、`georgejieh/EmergenWorld` 等早期仓库（README 级，见 §2.10）【检索结论】。
- `god simulator` / `topic:god-game` 未发现高星开源同类：WorldBox、Songs of Syx、The Bibites、Noita、Dwarf Fortress、Sapiens 均为闭源；开源侧只有 43 目标中的 Ashfolk / Gaia Maker / Stella Dei / SongsOfFOSS 等，以及本稿的 Sandboxels、OpenFront、Sovereign【检索结论】。

---

## 2. 项目分述

### 2.1 Sandboxels（R74nCom/sandboxels）——509 元素的数据组织与 3×3 行为 DSL

**一句话定位**：浏览器里的落沙沙盒，用"元素属性对象 + 3×3 行为网格 + 声明式反应 + 脚本 Mod"承载 500+ 材料、温度/燃烧/电/密度/化学反应与生命类元素（`ext 仓库/sandboxels/index.html:1-13`、`README.md`）【源码】。

**技术栈、许可证、规模**：纯 JavaScript，无构建步骤，全部逻辑内联在 `index.html`（21,523 行 / 729,288 B，含 UI 与 509 个元素）；`mods/` 544 个文件（其中 540 个 `.js` 脚本；最大 `elem3.js` 352,316 行）；`lang/` 49 个语言文件；版本 `1.13.2`、`saveVersion = 7`（`index.html:53-54`）；许可证为 **R74n Content License v1.1**（`license.txt:1-25`，非 OSI，保留"随时要求移除内容"的权利）【源码】。仓库 README 声明"Mod 不再接收进本仓库"，迁往 `R74nCom/Sandboxels-Mods`【文档】。

**核心机制**

1. **元素 = 一个属性对象**。`elements = { ... }`（`:866`）以元素 id 为键；属性在 `:839-865` 有完整注释：`color / behavior / ignore / category / density / state / reactions / conduct / behaviorOn / colorOn / temp / tempHigh / tempLow / stateHigh / stateLow / viscosity / burn / burnTime / burnInto / fireColor / hardness`。以 `"sand"`（`:867-897`）为例：24 条 reactions（`water→wet_sand`、`salt_water→wet_sand+foam`、`tornado→sandstorm(oneway)`）、`tempHigh: 1700` → `stateHigh: "molten_glass"`、`density: 1602`、`state: "solid"`、`category: "land"`【源码】。
2. **行为 = 3×3 网格字符串 DSL 或函数**。`behaviors = { ... }`（`:170`）定义 48 个预设（`POWDER / LIQUID / GAS / SUPPORT / CLONER / FLY / CRAWLER2 / SEEDRISE / MOLTEN / BOUNCY / ABSORB ...`）。网格中的记号由 `behaviorRules`（`:15368`）解释：`M1/M2` 为第一/第二优先移动（液体按 `viscosity` 以 `100 / viscosity^0.25` 概率门决定是否横向移动）、`SP` 支撑位、`SA` 需支撑、`DL` 删除目标、`DB` 同归于尽、`CH` 条件转换；`behaviorCoords`（`:15119`）把 3×3 网格映射到像素周围坐标；支持 `%` 概率、`:` 参数、` AND ` 组合、`flipX/flipY/r` 旋转翻转（`:15765-15790`）。约 104 个元素另有自定义 `tick: function`（如 `heat`/`cool` 工具、`drag`）【源码】。
3. **每 tick 的更新管线**。`tick()`（`:17405`）→ `tickPixels()`（`:17076`）：先 `[...currentPixels]` 复制并 `shuffleArray`（若 `hasUpdateOrder` 再按 `elements[..].updateOrder` 排序）→ 逐像素处理 `void/loop` 边界、`info.tick(pixel)`、`runPerPixelList`、`pixelTick(pixel)`（`:15747`）→ 遍历 `currentRelations` 调 `tryMoveRelation(relation,0,1)` → `pixelTicks++`。`pixelTick` 解析行为网格收集 `move1Spots/move2Spots/supportSpots/swapSpots`，再调用 `tryMove`（`:15042`）；随后 `doAirDensity`（`:15939`，按 `(airDensity-density)/(airDensity+density)` 概率上浮）、`doBurning`（`:15952`，燃烧升温 +1、按 `burn%` 点燃邻格、超过 `burnTime||200` 变为 `burnInto||fire`）、`doHeat`（`:16021`，只与右、下邻格取温度平均）、`doElectricity`（`:16048`）、`doStaining`（`:16114`）【源码】。
4. **状态与内存**。`class Pixel`（`:14569`）是普通 JS 对象：`x,y,element,color,temp,start,burning,burnStart,charge,flipX,flipY,r` + `properties` 展开；`pixelMap[x][y]` 为二维稀疏数组。`createPixel`（`:14684`）在 `currentPixels.length > maxPixelCount` 时把新像素标 `del`（硬上限默认 **13,861**，`:832`）；`deletePixel`（`:14698`）只标 `del` 并清 `pixelMap`；`changePixel`（`:14723`）重置 `start`、颜色、温度与 `properties`。`validDensitySwaps`（`:15028`）规定 solid→{liquid,gas}、liquid→{liquid,gas}、gas→{gas}。多像素刚体由 `currentRelations` + 每像素 `_r` 组成，`tryMoveRelation`（`:15211`）整体平移并可挤开低密度液体【源码】。
5. **调度与渲染**。模拟用 `setInterval(tick, 1000/tps)`，默认 `tps = 30`（`:19832-19837`）；渲染用 `requestAnimationFrame` → `drawLayers(); updateStats()`（`:19839-19844`），canvas 2D，`pixelSize` 默认 6（`:14639`）；`viewInfo` 提供 normal / thermal / basic / streak / outline 五种视图（`:17132` 起）【源码】。
6. **Mod 与存档**。Mod = 直接注入的 `<script src>`：`enabledMods` 来自 localStorage（`:14328`），`dependOn/checkDependents` 处理依赖（`:14335-14360`），Mod 直接改全局 `elements / behaviors / reactions`；`addMod` 写入 localStorage（`:18971`）。存档 `loadSave`（`:16655`）检查 `meta.saveVersion`、`saveConfig.height*width >= 1,000,000` 警告、`saveConfig.mods` 询问安装；`pixelMap` 以字符替换（`¤`→`],[` 等）压缩 JSON；`saveElementMigrations` 负责旧元素迁移【源码】。

**统计（本稿脚本口径，`index.html:866-14182`）**：元素顶层键 **509** 个；带 `category` 的 456 个（life 66、food 54、liquids 53、solids 47、powders 42、gases 35、special 33、weapons 28、energy 27、machines 24、land 22、tools 10、edit 8、states 7）；`hidden: true` 129 个；`reactions: {` 块 245 个、`elem1:` 条目 1,320 条；自定义 `tick: function` 104 个；`tempHigh` 329、`stateHigh` 273、`conduct` 115、`burn` 135。

**独特可借鉴点（3–5 条）**

1. **"属性表 + 少量行为预设 + 声明式反应"把内容规模与代码规模解耦**：509 个元素只靠 48 个行为预设与 1,320 条 reaction 条目驱动，新增元素多数只需写数据对象【源码】。
2. **3×3 行为网格 DSL**：用可读字符串表达"向下移动、斜向滑动、支撑、删除、概率、参数"等局部规则，便于热改、复制与教学；比 `match` 分支更接近"数据"【源码】。
3. **显式上限与顺序钩子**：`maxPixelCount` 默认 13,861 防止浏览器卡死；`updateOrder` 允许元素声明更新先后（如让气体先于液体）；`updateOrder` 只在 `hasUpdateOrder` 时排序，避免无谓成本【源码】。
4. **多像素关系组**：`_r` + `tryMoveRelation` 用极小代价实现"整块刚体"（机器、车辆、船等可整体移动并被密度挤开）【源码】。
5. **Mod = 脚本 + 依赖声明**：`dependOn(name, callback, forceLoad)` 允许 Mod 之间声明依赖并按加载完成回调，适合小团队快速扩展内容【源码】。

**不可直接照搬点**

- **不可复现**：`tickPixels()` 每 tick 洗牌、`Math.random()` 遍布规则与 `Pixel` 构造；没有 RNG 流、没有种子、没有命令日志。蓝图铁律 5 要求逐字节确定性，不能借用其调度方式（可借其规则表达）【源码】。
- **全局可变注册表**：元素/行为/反应是全局对象，Mod 任意覆盖；没有 schema、没有 id 稳定契约、没有版本迁移表（仅 `saveElementMigrations` 零散函数）；蓝图采用 RON + 合法枚举校验，应保持"数据不可变、启动校验"【源码】。
- **对象化像素 + 稀疏二维数组**：每个像素一个 JS 对象、`pixelMap[x][y]` 二维数组，GC 压力与缓存局部性都差；43 目标中的 Powder Toy（定长 56B AoS + 空闲链表）、Sandspiel（4B Cell）已给出更优路线【摘要】。
- **许可证**：R74n Content License 非 OSI，且保留移除要求权；只能借鉴思想，不能复制代码或素材【文档】。

**证据锚点**：`ext 仓库/sandboxels/index.html:53-54, 170, 810-832, 839-897, 14328-14420, 14569-14639, 14684-14760, 15028-15042, 15119-15136, 15211-15280, 15368-15460, 15747-15830, 15930-16060, 16240-16330, 16655-16760, 17076-17132, 17405-17430, 18454-18462, 19832-19844`；`license.txt:1-25`；`README.md`；`ext 资料/sandboxels/NOTES.md`。

---

### 2.2 The Bibites（The Bibites: Digital Life）——基因—神经网络—能量闭合的人工生命

**一句话定位**：闭源人工生命沙盒（Unity/C#，作者 Léo Caussan / Omnia Studios，2017 起，Steam EA 2025-03-04）：每个 Bibite 由 34 个基因、可进化拓扑的神经网络（rt-NEAT 类）与能量/胃/繁殖系统驱动，在"Simulation Size"决定的二维世界里觅食、捕食、群居、释放信息素并演化（`ext 资料/the-bibites/site_home.html`、`bibites_wikitext.json`）【文档】。

**技术栈、许可证、规模**：闭源；Mod 通过替换 `BibitesAssembly.dll` 或 BepInEx 补丁（Wiki "Modding" / "Modding Guide For Beginners"）；存档为 `.bb8` 文本（genes / nodes / synapses / immune system 四段，Wiki "Modifying .bb8 files with Notepad"）。公开 Wiki 239 页，本稿抓取 46 页 wikitext（`ext 资料/the-bibites/bibites_wikitext.json`）【文档】。

**核心机制**

1. **基因（34 项，Wiki "Genes" 表）**：颜色 RGB、`Diet` 0–1、`Size Ratio` 0.05–2.5、`Metabolism Speed` 0–2.5、`Average Gene Mutations` 0–30、`Gene Mutation Variance` 0–25%、`Brain Mutation Chance` 0–10、`Lay/Brood/Hatch Time`、`View Radius` 0–200u、`View Angle` 0–360°、`Clock Period` 100ms–10.1s、`Pheromone Sensing Radius` 0–500u、`Herd Separation/Alignment/Cohesion/Velocity Weight`、`Growth Scale/Maturity Factor/Exponent`、`Arm Muscles WAG / Stomach WAG / Egg Organ WAG / Fat Organ WAG / Armor WAG / Throat WAG / Jaw Muscles WAG`、`Fat Storage Threshold`【文档】。
2. **大脑（Wiki "Brain" / "Input and Output Neurons"）**：自定义 rt-NEAT 类算法；输入神经元 index 0–32（33 个：`EnergyRatio / Maturity / LifeRatio / Fullness / Speed / RotationSpeed / IsGrabbing / AttackedDamage / EggStored / BibiteCloseness/Angle/NBibites / PlantCloseness/Angle/NPlants / MeatCloseness/Angle/NMeats / RedBibite...`），输出 index 33–47（15 个：`Accelerate / Rotate / Herding / EggProduction / Want2Lay / Want2Eat / Digestion / Grab / ClkReset / PhereOut1-3 / Want2Grow / Want2Heal / Want2Attack`）；激活函数 Tanh / Sigmoid / ReLu / Sin / Linear；每帧记录感官 → 计算行为层神经元激活 → 驱动行为；脑变异 7 类（改突触强度、翻转、开关、增/删突触、改激活函数、加神经元）【文档】。
3. **生物学公式（Wiki "Bibite Biology"）**：`HerbivorousEfficiency = 70% - DietGene*(70% - -30%)`，`CarnivorousEfficiency = 70% - (1-DietGene)*(70% - -30%)`（两端可配置）；胃容量 = 表面积一半（U²）；`digestionPotential = size2D * metabolismSpeed * acidLevel / fullness`；4 档精灵按 `Size*sqrt(maturity)` 选择（5/9/15/19 px）；成长消耗能量，能量不足则消耗健康【文档】。
4. **世界与生态**：`Simulation Size`（单位 u，成熟 Bibite 约 10u）；总能量 `T_E = BiomassDensity * SimulationSize²`；面积翻倍≈实体翻 4 倍、负载 4 倍（Wiki "Simulation Size"）；基本单位 s / u / E(Enits) / g，导出单位 N、W、Hz 等（Wiki "Fundamental Units"）；实体分 Bibites/Eggs/Corpses（同一物理对象）、Pellets（plant/meat，可腐烂）、Towers（Color Selector、Rad Tower、Phero Tower）；另有病毒、Scenario Editor、锦标赛【文档】。
5. **能量与感官归一化**：输入神经元把"最近目标距离"归一化为 0（视野边缘）→1（贴脸），数量除以 4，角度用弧度；信息素 3 通道（红/绿/蓝）各由 `PhereOut1-3` 输出、按激活值决定持续时间与能耗【文档】。

**独特可借鉴点**

1. **"感官输入表 + 输出动作表"的最小闭合**：33 个输入、15 个输出覆盖生存/繁殖/群居/交流全部行为，可直接作为蓝图 05 生物 AI "感知 → 决策 → 动作"的字段清单样板【文档】。
2. **基因参数全部带范围与公式**：Wiki 为每个基因写清范围、默认值、对代谢/生长的影响与公式，是 RON schema 注释与"参数表即文档"的范例【文档】。
3. **能量守恒式生态**：总能量由 Biomass Density × 面积² 决定，生长/繁殖/移动/信息素都消耗能量，死亡变肉；捕食、腐食、寄生、病毒形成多角色生态位【文档】。
4. **神经进化作为"个体差异"来源**：个体差异不只是数值，而是网络拓扑 + 突触；对蓝图"每个生物都有自己的理由"有启发（理由可以是可读的效用/条件，而不必上神经网）【归纳】。
5. **`.bb8` 分段文本存档 + 内置编辑器/分析面板（族谱、种群统计、基因随时间的图表）**：个体级可追溯的展示方式可直接借鉴到"查一生"界面【文档】。

**不可直接照搬点**

- 每帧全量神经评估 + 无 LOD：规模上限靠用户调小 `Simulation Size` 自保（Wiki 明言"Starting with too high a value could cause serious problems"），不适合蓝图"1024² + 数万具名实体"的预算【文档】。
- 闭源、无 Mod API（替换 DLL）；无文明/国家/历史层；无确定性/回放承诺。
- 基因—脑—行为三件套对"可解释性"不友好：蓝图要求"能点开查清为什么"，纯神经网需要额外解释器【归纳】。

**证据锚点**：`ext 资料/the-bibites/bibites_wikitext.json`（键：`Genes`、`Brain`、`Input and Output Neurons`、`Bibite Biology`、`Simulation Size`、`Fundamental Units in The Bibites`、`Modding`、`Modding Guide For Beginners`、`Modifying .bb8 files with Notepad`、`Brain`、`Pheromones`、`Reproduction`、`Ageing`、`Bibite Stomach`）；`ext 资料/the-bibites/site_home.txt`；`allpages.json`（239 页）。

---

### 2.3 OpenFront.io（openfrontio/OpenFrontIO）——确定性内核 + Intent/Execution 的浏览器国家 RTS

**一句话定位**：浏览器多人实时领土 RTS（`openfrontio/OpenFrontIO`，TypeScript，AGPL-3.0，约 2,991 stars）：每个客户端在 Web Worker 中运行同一份**确定性**模拟 core，玩家动作以 Intent 经服务器按 tick 打包为 Turn 广播，core 为每个 Intent 创建 Execution 修改状态，每 10 tick 输出一次状态哈希，回放逐 tick 校验（`ext 仓库/openfront/docs/Architecture.md`、`Replays.md`）【源码】。

**技术栈、许可证、规模**：TypeScript（pnpm workspace + Vite）；AGPL-3.0；本稿 sparse 检出 `packages/engine`、`engine-lib`、`engine-api`、`docs`：166 个 `.ts` / 55,486 行；全仓约 1GB（含 `map-generator` 资源与地图）。HEAD `0dfe962`（2026-12-16）【源码】。

**核心机制**

1. **四组件与包边界**：`docs/Architecture.md:1-20` 定义 client（渲染/UI）、core（确定性模拟，纯 TS、无外部依赖、必须完全确定）、server（只做协调与转发）、api（闭源 Cloudflare Worker）。core 拆成 `packages/engine`（executions、game state、pathfinding、snapshots、worker 入口）、`engine-api`（契约：intent/config schema、类型、更新、worker 协议、`GameMap` 接口）、`engine-lib`（客户端也需理解的引擎代码：`GameMapImpl`、`Config`、`UnitGrid`、seeded PRNG、确定性数学）、`shared`、`zbin`；`tests/LayerBoundaries.test.ts` 强制依赖方向，且 engine 代码中任何网络/浏览器 API 都会在 typecheck 失败【源码】。
2. **Intent → Turn → Execution**：`docs/Architecture.md:22-38`：模拟不在服务器运行；客户端把 Intent 发服务器，服务器按 tick/turn 收集并广播 Turn，各客户端把 Turn 交给 core，core 为每个 Intent 创建 Execution 并 `executeNextTick()`；"Executions are the only thing that can modify the game state"【源码】。
3. **tick 管线**：`GameRunner.executeNextTick()`（`packages/engine/src/GameRunner.ts:308-360`）先 `execManager.createExecs(turns[currTurn])` 再 `game.executeNextTick()`，最后 `sendUpdates(updates, wasInSpawnPhase, tickExecutionDuration, pendingTurns)`；`snapshot()`（`:262-274`）只允许在 tick 边界调用。`GameImpl.executeNextTick()`（`packages/engine/src/game/GameImpl.ts:648-715`）依次：遍历 `execs` 调 `e.tick(this._ticks)`（spawn 阶段按 `activeDuringSpawnPhase` 过滤）→ 初始化 `unInitExecs` → `removeInactiveExecutions()` → 每玩家 `stats().recordTickSample(...)` + `player.toUpdate(...)` → **每 10 tick 追加 `GameUpdateType.Hash`（`this.hash()`）** → `_waterManager.tick` → `_ticks++`【源码】。
4. **确定性随机**：`packages/engine-lib/src/PseudoRandom.ts:1-70` 用 sfc32 状态四字 + splitmix32 扩种，全部 32 位整数运算保证跨平台一致；`getState()/fromState()` 供快照保存与恢复；预热 12 次扩散低熵种子【源码】。
5. **地图与空间索引**：`GameMapImpl`（`packages/engine-lib/src/game/GameMapImpl.ts:11-48`）：`terrain: Uint8Array`（不可变；bit7 IS_LAND、bit6 SHORELINE、bit5 OCEAN、低 5 位 MAGNITUDE，`IMPASSABLE_MAGNITUDE=31` 表示不可通行地形）+ `state: Uint16Array`（低 12 位 PLAYER_ID、bit13 FALLOUT、bit14 DEFENSE_BONUS）；`yToRef` 行首索引避免乘法，注释说明"两张 Uint16 查找表在大地图要 32MB 且更易 cache miss，不如除法"；另有 BFS 复用队列 `bfsQueue/bfsGen`。`UnitGrid`（`packages/engine-lib/src/game/UnitGrid.ts:5-19`）是 `Map<UnitType, Set<U>>[][]` 空间网格，`cellSize = 100`【源码】。
6. **国家/部落 AI**：`execution/utils/AiAttackBehavior.ts`（537 行；`sendAttack/shouldAttack/sendLandAttack/sendBoatAttack`、`triggerRatio/reserveRatio/expandRatio`、`BoatRoute{landing,length,blocker}`，支持快照）；`execution/nation/` 下 `NationAttackBehavior.ts` 1,910 行、`NationStructureBehavior.ts` 1,650、`NationNukeBehavior.ts` 1,352、`NationNukePlanning.ts` 741、`NationAllianceBehavior.ts` 541、`BotAnnexation.ts` 182；`execution/alliance/` 4 个联盟执行；`execution/` 约 50 个 Execution 文件【源码】。
7. **快照与回放**：`snapshot/GameSnapshot.ts`（486 行，`SNAPSHOT_MAGIC = "OpenFrontGameSnapshot"`，根布局有版本号、内部记录各自带版本）、`SnapshotCodec.ts`、`ExecutionRegistry.ts`、`SnapshotExtractor.ts`。`docs/Replays.md`：回放用同一 worker 重跑记录并"校验每个在线客户端一致过的 hash，在首个不匹配处停止"；多人每 10 turn、单人每 100 turn 一个 hash；26 分钟 25 人局约 70s 处理、约 24MB、存 IndexedDB（上限 256MB，LRU 淘汰）【源码】。
8. **地图生成**：`packages/engine-lib/src/mapgen/{GenerateMap,DeriveTerrain,SmallBodies,TerrainBytes,Thumbnail}.ts`；`map-generator/README.md`：读 PNG 的蓝通道→地形，输出 `manifest.json`（尺寸、各缩放陆地数）+ `map.bin` + `map4x.bin`（1/4 缩放小地图）【源码】。

**独特可借鉴点**

1. **"确定性内核 + 宿主无关包 + 测试强制边界"**：core 不依赖浏览器/网络、与渲染分包，并用边界测试锁死；与蓝图"`wb_sim` 不依赖 Bevy、可无头运行"完全同构，且给出可执行的检查方式（测试 + typecheck 白名单）【源码】。
2. **Intent → Turn → Execution 的"唯一修改入口"**：任何状态变化都必须先变成 Execution；天然支持回放、联机与"上帝干预即命令"。Sovereign 的路线图也写"每次干预是记录在案、确定性的命令 + 回放"，两者互相印证【源码/文档】。
3. **周期哈希 + 回放校验**：每 10 tick 计算 `hash()`，回放时逐 tick 比对并在首个不一致处停止；`Replays.md` 明言"core 只在同一 build 内确定"，跨 build 回放走版本化 shell——这是对蓝图 §12"存档版本迁移 + 重放"的直接工程答案【源码】。
4. **位打包 SoA 地图 + 类型分桶空间网格**：`Uint8` 地形 + `Uint16` 状态、`yToRef` 行首索引、`UnitGrid` 以 100 格单元按单位类型分桶，都是低内存/高缓存命中的可抄实现【源码】。
5. **AI 行为按"国家/部落"分层且可快照**：`AiAttackBehavior` 抽象出部落与国家的共同攻击逻辑，国家在其上加外交/联盟/核规划；每个行为对象有 `snapshot/restoreRecord`——AI 内部状态也进存档，避免读档后行为漂移【源码】。

**不可直接照搬点**

- 浏览器多端 lockstep 要求每个客户端同构重算全部模拟；蓝图是单机上帝视角 + 可选联机，应以"服务端/主机权威"为主（43 目标 34-worldbox-multiplayer 的结论是"权威主机镜像而非服务端重模拟"【摘要】）。
- AI 以"国家"为单位的千行级 `NationXxxBehavior` 文件耦合较重、参数散落；蓝图应走"数据表 + 通用行为 + 少量专用脚本"。
- AGPL-3.0 有传染性；地图资源体量（全仓约 1GB）不适合内置。
- 无"个体名册/一生可查"层：玩家是 RTS 君主而非上帝，单位是抽象兵力。

**证据锚点**：`ext 仓库/openfront/docs/Architecture.md:1-60`、`docs/Replays.md:1-60`、`docs/Maps.md`；`packages/engine/src/GameRunner.ts:262-360`；`packages/engine/src/game/GameImpl.ts:648-715`；`packages/engine-lib/src/PseudoRandom.ts:1-70`；`packages/engine-lib/src/game/GameMapImpl.ts:11-70`；`packages/engine-lib/src/game/UnitGrid.ts:5-40`；`packages/engine/src/execution/utils/AiAttackBehavior.ts:1-110`；`packages/engine/src/snapshot/GameSnapshot.ts:1-60`；`ext 资料/openfront/{Architecture,Replays,Maps,map-generator-README}.md`、`NOTES.md`。

---

### 2.4 Songs of Syx——"万人级个体 + 大部分自动化"的城市/王国模拟

**一句话定位**：低奇幻城市建造 + 王国经营游戏（闭源，Jakob de Laval；Steam app 1162750）：官网自述"huge populations, while still simulating each individual in great detail""big maps with 1:1 scale buildings""gameplay is mostly automated"，让玩家专注"更王者的事务"（`ext 资料/songs-of-syx/`；官网 WebFetch 2026-12-17）【文档】。

**公开资料规模**：Fandom Wiki 178 页（`allpages.json`），本稿抓取 15 页（`syx_wikitext.json`：`Songs of Syx / WorldMap / Races / Armies / Taxes / Tributes / Buildings / Happiness / Loyalty / Opinion / Workforce / Slaves ...`）。闭源，无源码可核，Wiki 数值随 EA 版本漂移 [待验证]【文档】。

**关键设计（Wiki 锚点）**

- **种族表**：8 个种族、6 个可玩（Tilapi / Humans / Dondorian / Garthimi / Cantor / Argonosh / Amevia…）；各种族有需求、宗教、食物/气候偏好与种族间好恶，"混住互厌种族可能引发暴动或斗殴"（`Races`）【文档】。
- **幸福 + 忠诚双指标**：任一过低 → 暴动或离城；人口增长靠移民 / 奴隶 / 生育（`Races`、`Happiness`、`Loyalty`、`Slaves`）【文档】。
- **世界地图**：显示资源、区域名与 lore；城市之间必须由道路（箭头）连通才能贸易/外交/宣战，"只有边界没有道路不算"（`WorldMap`）——外交邻接是**图**而非欧氏距离【文档】。
- **军队**：单位 10–150 人、必须同种族；征兵 → 训练（训练场/靶场）→ 士兵；需要武器、盔甲、口粮、衣物、酒、Sithilon 矿等补给，否则逃兵（`Armies`）【文档】。
- **经济与规模**：城市等级 0–5，税收 2 → 7,530 Denari；税率滑块提高收入但降低忠诚；最大城市需 10,000 居民；区域需 ≥250 格且 80% 肥力才"必成大城"（`Taxes`）；贡赋按 Prospect / Climate / Species / Fertility 修正，且需要 Build Points（`Tributes`）【文档】。
- **建筑 100+ 种**：按 Farm / Husbandry / Mines / Refining / Crafting / Admin / Law / Logistic / Water / Military / Religion / Health / Entertainment / Afterlife / Housing 分类（`Buildings`）【文档】。

**独特可借鉴点**

1. **"大部分自动化 + 关键决策"的治理分层**：与蓝图 08 的宏观 LOD 同向；可作为"L2/L3 抽象乡民仍保留名册与统计"的论据【归纳】。
2. **道路连通决定外交/贸易**：把"可到达性"做成关系前提，避免"隔海邻国"式荒谬；蓝图 09 分层长途寻路与 08 外交可直接接这张"连通图"【归纳】。
3. **种族偏好表（食物/气候/宗教/互厌）**：用少量表格生成大量社会冲突与移民流向，适合数据驱动【文档】。
4. **税率-忠诚权衡、贡赋按地理修正**：简单公式即可产生"富国→高税→叛乱"的宏观叙事【文档】。
5. **世界地图区域 lore 与命名**：为"点开看历史"提供地名层【文档】。

**不可直接照搬点**：闭源无源码；2D 侧视"房间制"建筑与蓝图俯视瓦片不同；数值为 EA 版本、wiki 未标注版本号；万人级个体如何做到"each individual in great detail"缺少公开技术细节 [待验证]。

**证据锚点**：`ext 资料/songs-of-syx/syx_wikitext.json`（键：`Races / WorldMap / Armies / Taxes / Tributes / Buildings / Happiness / Loyalty`）、`allpages.json`（178 页）、`NOTES.md`。

---

### 2.5 Dwarf Fortress——世界生成与 Legends 的公开设计资料

**一句话定位**：DF 的世界生成是"地形生成 → 历史模拟 → 拒绝重试"的两段式：先生成 elevation/rainfall/temperature/drainage/volcanism/wildness 场并派生植被、河流、雨影与群系；再放置文明与洞穴，跑一场"带松散回合规则和糟糕 AI 的巨型零玩家策略游戏"，历史只是它的日志（DF Wiki `World_generation` 引 Toady One 访谈）【文档】。

**关键事实（DF Wiki 锚点）**

- **尺寸分层**：Pocket 17×17 / Smaller 33×33 / Small 65×65 / Medium 129×129 / Large 257×257 region tile；每 region tile = 16×16 local block，每 block 48×48 tile（`World_generation` §World map size）【文档】。
- **参数随规模**：文明数（Very High：10/20/40/80/160）、遗址上限、遗忘巨兽数（Pocket…Large：12/27/75/243/867）等均由表控制【文档】。
- **历史长度**：可设最长约 2,000 年；历史生成可中断并保存【文档】。
- **生成流程**：基础场种子网格 → 植被 → 平滑 → 侵蚀与试流河 → 雨影/地形雨 → 温度重置 → 群系命名 → 地质层 → 对照参数做最终校验（不满足则 rejection 重来）；随后进入历史阶段【文档】。
- **Legends 模式**：按 Historical Figures / Sites / Artifacts / Entities / Regions 等分类浏览；可导出 XML；种子记录在 `gamelog.txt`，DFHack `export-worldgen` 可导出【文档】。
- **文明状态**：Mountain / Plains / Forest / Evil / Skulking / Subterranean animal people；Dead / Struggling；世界在游戏开始后仍持续活动（`Civilization`）【文档】。

**独特可借鉴点**

1. **"历史 = 零玩家策略模拟的日志"**：与蓝图"编年史由模拟事件派生、而非脚本写死"一致；DF 证明"松散回合 + 不完美 AI + 大量代理"就能生成可信历史【文档】。
2. **生成 → 校验 → 拒绝重试**：把"世界质量约束"（陆地比例、群系范围、文明数）做成后验验收，失败整局重来；可用于蓝图 03 世界生成的多目标参数【归纳】。
3. **region tile → local block → tile 的三级尺度**：宏观历史在粗格跑，微观在细格跑；与蓝图 09 分层寻路、13 分频远区同构【归纳】。
4. **Legends 的分类/检索模型**：按"人物/遗址/神器/实体/地区"组织可查历史，是"点开任何一个人查一生"的宏观版【文档】。
5. **可导出种子与 XML**：可复现与社区工具生态的基础【文档】。

**不可直接照搬点**：DF 的材质/温度/情绪模拟深度远超蓝图目标；2,000 年历史 + 拒绝重试在大型世界耗时极大（Wiki 自述"can take a very long time"）；闭源，仅有社区逆向结构（43 目标 35/36 已覆盖 DFHack/df-structures）。

**证据锚点**：`ext 资料/dwarf-fortress/{World_generation,Legends,Civilization,History}.wiki`；`NOTES.md`。

---

### 2.6 Noita（Nolla Games）——像素级元胞自动机 + 刚体物理的公开技术分享

**一句话定位**：2D 动作 roguelite，世界"每一个像素都被物理模拟"：引擎 "Falling Everything" 基于落沙式元胞自动机（受 The Powder Toy 影响），岩浆+水→岩石+蒸汽→凝结成雨、木头→烟→窒息等反应；刚体另由 Box2D 处理；地形可被法术挖穿（Wikipedia，2026-12-17）【文档】。

**公开技术资料**：GDC 2019 Independent Games Summit "Exploring the Tech and Design of 'Noita'"（Petri Purho，Nolla Games，`gdcvault.com/play/1025695`）：讲 falling-sand 模拟如何扩展到大型连续世界，以及可破坏刚体物理的整合（WebFetch 摘要转述）【文档】。具体世界尺寸、chunk 大小、线程模型、tick 频率未在公开页面获得 [待验证]。

**独特可借鉴点**

1. **像素 CA 与刚体物理分层**：像素层负责材质、反应、破坏；刚体层负责大物件碰撞与投掷——与 sandengine 的"GPU 像素 + CPU Box2D"路线一致，可作为蓝图"地形可破坏 + 实体物理"的参照【文档/源码】。
2. **"可破坏世界 + 涌现玩法"作为验证标准**：像素级模拟的价值在于玩家能挖、烧、熔、混合；蓝图 19 元素网格物理若只做装饰则失去意义【归纳】。
3. **GPU/多线程扩展方向**：与 43 目标中 sands-of-rust（WebGL BCA）、ALIEN（CUDA）同向，说明"像素层上 GPU"已是成熟路线【摘要】。

**不可直接照搬点**：实时动作游戏的刚体/爆炸/法术与蓝图"上帝视角 + 名册实体"不是同一问题；数值未公开，不能当参数依据。

**证据锚点**：`ext 资料/noita/NOTES.md`；Wikipedia `Noita_(video_game)`；GDC Vault 1025695。

---

### 2.7 Sovereign（CodeByBryant/Sovereign）——确定性优先的地缘政治模拟骨架

**一句话定位**：TypeScript 写的"确定性地理政治模拟"（MIT，2026 新项目）：先生成 2,000×2,000 瓦片、26 群系、22 种资源、12 个国家的世界；README 明言"今天只生成世界与国家，还没有模拟"，但已把确定性、包边界、无头 CLI、golden hash 做成骨架（`审查/refs/sovereign/README.md`）【源码/文档】。

**关键机制**

- **世界**：每格含高程/温度/湿度/群系/河流/资源/归属；河流沿噪声零交叉线（主/次河道、近岸渐细）；22 种资源分地表/地下两槽，按地质生态放置；在最佳定居点间建路径网并读出"战略要地"（山口/渡口/海峡/地峡）1–10 分；12 国按地形生长初始疆域（边界拉向山河）（`README.md` §The world）【文档】。
- **确定性**：同 seed+config 在浏览器/Node/CLI、Linux/Windows 逐字节同世界；`pnpm sim -- --seed 1337` 打印 128 位 hash；`pnpm test:determinism` 跑 golden hash 与逐位数学（`README.md` §Determinism is the point）【文档】。
- **架构**：`packages/contracts`（共享类型，零依赖）→ `config`（typed world config）→ `simulation`（RNG/math/noise/terrain/nations/hash/saves/World）→ `renderer`（PixiJS）→ `ui`（React）；apps：`web`（引擎在 Web Worker、IndexedDB 存档）、`desktop`（Electron）、`simulator-cli`（无头）；依赖规则由 `tools` 的 lint 强制（`README.md` §How it is built；`packages/` 目录）【源码】。
- **路线图**：pops/经济 → AI/外交 → 战争 → 文化与事件 → "上帝模式与可观测：每次干预都是记录在案、确定性的命令 + 回放" → 规模与 1.0（`README.md` §Roadmap）【文档】。

**独特可借鉴点**

1. **契约包零依赖 + lint 强制依赖方向**：比"约定"更强，可直接对应蓝图 `wb_core` / `wb_sim` / `wb_view` 的依赖约束【源码】。
2. **无头 CLI + golden hash**：`pnpm sim` 与 `test:determinism` 让"同种子同世界"成为 CI 可测项，与蓝图 §14 的确定性测试一致【文档】。
3. **上帝干预 = 确定性命令日志**：与 OpenFront 的 Intent、Aevum 的 schedule 同构，三者可合并为蓝图的一条设计原则【文档】。
4. **资源两槽位（地表/地下）与战略要地评分**：给"为什么这座城在这里"提供可解释地理理由【文档】。
5. **区域按通行成本切分**（边界拉向河流与陡坡）：与 43 目标 Worlds/FMG 的"成本驱动扩张"互相印证【文档/摘要】。

**不可直接照搬点**：尚无实体/生态/历史模拟（不能作为机制证据）；PixiJS/TS 栈；26 群系/22 资源/12 国的具体数值未经平衡验证。

**证据锚点**：`审查/refs/sovereign/README.md`、`package.json`、`packages/simulation/src/{clock,entities,math,nations,noise,random,serialization,systems,terrain,world}`；`ext 资料/sovereign/NOTES.md`。

---

### 2.8 Aevum（两个同名项目）

**(A) PANP2010/aevum（Java 21，MIT，v0.1.0，0 star）**：自述为"大型模拟模组的确定性 DES 基石库"，面向 Minecraft 殖民地/帝国类 Mod：原版只 tick 已加载区块，远方工厂停产、战争冻结；Aevum 的反转是"世界的真相是一条全局确定性事件时间线，方块只是它在某地某刻的缓存"；玩家可见区域永远已物化，不可见区域退化为离散事件模拟 + 惰性数学，一旦 `observe(region, tick)` 就追算到当前 tick（commit-on-observe）（`ext 资料/misc-repos/PANP2010_aevum_main.md`）【文档】。

- **四条公理**：A 确定性（定点数学 + seeded RNG + 有序容器 + stateHash）；B 完整调度（任何未来效果在起因处 `schedule`）；C 观察即提交（只经 `observe` 读区域状态，观察不改变结果只强制计算）；D 因果锥有界（定义合理 `maxSpeed` 才能裁剪 cone）【文档】。
- **模块**：aevum-core（DES 内核、因果锥裁剪、128 位距离、空间索引、T3 战略快照）、aevum-model（节点经济：生产/消费/库存，闭式推进 + 边界事件）、aevum-logistics（产→运（时延）→消，物料守恒）、aevum-store（WAL CRC32、快照、事件队列）、aevum-war（确定性战斗、围城援军、AI 侦察迷雾）、aevum-materialize（蓝图+增量、预算分片、地平线预物化）、aevum-fabric（MC 1.21.11 绑定）【文档】。
- **自述数据**（[自述]，未复现）：固定 5,000 事件/tick，区域 5M→10M→20M 时中位耗时 4.38→4.67→5.65 ms；2,000 万抽象区域稳态 ≤7 ms/tick（50 ms 预算的 14%）；144 条判定性测试【自述】。
- **可借鉴**：把蓝图 13"远区 LOD/分频"从"每 N tick 更新一次"提升为有正确性契约的"事件时间线 + 因果锥 + 观察即提交"：只要"任何未来效果在起因处预约"，`observe` 追算的结果就与"一直连续模拟"逐位相同——这正是铁律 2（远景聚合可展开）与铁律 5（确定性）合流的严格表述【归纳】。**不可照搬**：0 star、0.1.0、Java/MC 生态、要求领域方遵守四条公理，接入成本高；性能数字未经第三方复现。

**(B) steloforge/Aevum（Python 原型，165 tests）**：自述"一个会记住的世界"：角色维护 needs、memories、emotions、relationships、beliefs、identity、values、goals、preferences；核心权威层叫 Axiom；强调"角色不需要玩家为中心也能持续决策"（`ext 资料/misc-repos/steloforge_Aevum_main.md`）【文档】。可借鉴其"角色心智字段分层"作为蓝图 06 个体组件的核对清单；不可照搬（原型、无规模数据、偏 LLM/叙事）。

---

### 2.9 WorldBox 机制拆解（本地只读资料汇总）

> 本节不重新逆向游戏本体，只把本地已有资料整理成可引用的量化证据。

**wb-distillation（`审查/refs/wb-distillation`，HEAD `2176fa5`，2026-09-27）**：版本档案 WorldBox 0.51.2 build 719 / Unity 2022.3.60f1 / NeoModLoader 1.2.0.1 / Harmony 2.9.0.0；`Assembly-CSharp.dll` SHA-256 `51D275F0…`（README）。`精选包/api/raw_game_api.manifest.json`：`type_count 2906`、`method_count 21566`、`field_count 15668`、`public_method_count 11969`、`public_field_count 9764`、`enum_count 132`、`compiler_generated_type_count 432`、`include_il true`【源码】。

本稿对 `raw_game_api.types.jsonl`（2,906 行）的统计【源码】：

- 关键类：`Actor`（base `BaseSimObject`，695 方法 / 169 字段）、`ActorAsset`（base `BaseUnlockableAsset`，76 方法 / 264 字段）、`MapBox`（MonoBehaviour，171 / 127）、`City`（228 / 65）、`Kingdom`（150 / 17，base `MetaObjectWithTraits<KingdomData,KingdomTrait>`）、`Culture`（52 / 9）、`Religion`（34 / 5）、`War`（79 / 5）、`PlotAsset`（13 / 33）、`GodPower`（18 / 63）、`Subspecies`（137 / 71）、`ActorTrait`（9 / 20）。
- 命名空间 `ai.behaviours.*` 的类型 272 个；名称含 Behaviour/Beh 的类型 430 个；直接基类为 `ai.behaviours.BehaviourActionActor` 的 189 个、`BehCityActor` 53、`BehBoat` 16、`BehDragon` 13、`BehFinger` 8。
- 名称含 Library 的类型 209 个（`KingdomTraitLibrary`、`CultureTraitLibrary`、`ReligionTraitLibrary`、`SubspeciesTraitLibrary`、`LanguageTraitLibrary`、`ClanTraitLibrary`、`BiomeLibrary`、`PowerLibrary`、`PersonalityLibrary`、`PhenotypeLibrary`、`ProfessionLibrary`、`MapGenSettingsLibrary`、`BrushLibrary` …）。
- 名称命中计数：Kingdom 66、City 97、Culture 28、Religion 26、War 35、Plot 35、Clan 28、Language 34、Family 23、Army 16、Subspecies 30、Trait 107、Power 29、History 19。
- 枚举 132：`BiomeTag`、`DisasterType`、`TileLayerType`、`BuildingType`、`ConstructionPlacement`、`FloraType`、`VegetationType`、`CombatActionPool`、`NeuroLayer`、`GeneDirection`、`LocusType`、`OnomasticsAssetType`、`Rarity`、`StatusTier`、`TraitType`、`ResType`、`PowerActionType`、`PowerRank`、`ActorSex`、`AttackType`、`WeaponType`、`BoatState` …

**解读**【归纳】：WorldBox 的"内容规模"不是 509 个元素的平铺，而是 **Asset（数据对象，如 `ActorAsset` 264 字段）× Library（注册表，209 个）× Trait（特性族：Actor/Kingdom/Culture/Religion/Clan/Language/Subspecies 各有 Trait 与 TraitGroup）× Behaviour（行为树节点，430 个）** 四类相乘；聚合体也持有大量缓存状态（City 65 字段、Kingdom 17 字段）。这与 43 目标 31/33 的 Mod 调研一致，也解释了为什么"WorldBox 内容多"：多的是**资产库条目与行为节点**，不是硬编码分支。

**既有拆解报告**：`审查/reports/07-worldbox.md` §2 给出存档基准（`saveVersion=16`、35 个顶层 key、19 个 `Int64` id 计数器、地形色板 95 id、`BiomeTag` 28、WorldLaws 45 条、1 格=64px、每行 RLE + zlib）；§3 给出机制（多图层地图、Actor 冷却+轮转计数器决策节流、City→Kingdom→Alliance 四层包含与双向邻接缓存、战争="城市选区块→单位寻路→单体判定→区块易手"、Plot 17 字段的跨实体"议案"、Subspecies 71 字段与 11 个饮食布尔）【源码】。

**PoliticalWorld（`审查/refs/politicalworld`，HEAD `7fa993b`，2026-10-05）**：WorldBox 政治 Mod + `PoliticalWorldAPI` 1.19.0（MIT；目标 build 719、NML 1.2.0.1）。功能：意识形态、政党、政府、选举、政治稳定、分离主义、危机、国际集团、峰会、备战、政治地图模式、动态国名、政党内部派系与分裂（`README.md`）。架构（`ARCHITECTURE.md`）：唯一门面 `PoliticalWorldAPI`；模块 `API / Core.Configuration / Core.Runtime / Core.Integration.WorldBox / Core.Persistence / Core.Events / Politics / International / Warfare / Map / UI`；`Main.cs` 故意极小；运行时哲学是"优先事件、缓存聚合态、错峰更新（staggered updates）、显式生命周期钩子、稀有检查，避免永久全图轮询"；持久化稳定 ID 而非运行时引用；"世界加载后等王国/城市拓扑稳定再恢复自治行为"；国名是派生状态（基础名/政治包装/意识形态/等级/手动改名分层）【源码】。

**HerzMapper（`审查/refs/herzmapper`，HEAD `089cfbe`）**：Rust CLI 把图片转成 WorldBox `.wbox`：`resize_to_nearest_64`（`src/main.rs:52-57`，宽高向上取 64 倍数、最小 2×64）、`height=img.height()/64`、`width=img.width()/64`（`:208-209`）、zlib 压缩 JSON（`:70-77`）、`freeze_map → frozen_tiles`、world laws 文本 → `{name, boolVal}`（`:226-237`）【源码】。

**ClassicalEconomics（`审查/refs/classicaleconomics`，HEAD `ff8606b`，2026-12-13）**：WorldBox 经济 Mod，`EconomyModMain.cs` 62KB + Core/Models/Services/UI；NML 设置 10+24 项 + 约 140 个内部调参（`config.json` 可覆盖）；`pace_preset`（阶段上限 70/50/15 年、下限 20/10/4 年）、`difficulty_preset`（基尼门槛 0.95/0.90/0.85、宽限 12/8/5 年、财富税 20/30/40%、国债利率 4/6/9%…）、`perf_preset`；商队每国每轮 0–40（默认 9）、全图在途上限 200【源码】。可借鉴"节奏/难度/性能"三组预设与"在途上限"的参数治理。

---

### 2.10 其余候选（发现扫描）

- **Emergent Garden（haxfn/emergent-garden，Python/Pygame，CC0，约 12 stars）**：README 自述为粒子"吸引/排斥 + 墙热 + 全局 heat + 碰撞损失"的涌现演示，参数集中在 `src/constants.py`；Future Work 明确说"目前只有一种粒子"、性能是问题（`ext 资料/emergent-garden/README.md`）【文档】。名字像生态花园，实质是教学级粒子玩具；**不作为生态模型证据**，仅记录"涌现可视化 + 参数面板"的演示思路【归纳】。
- **sandengine（ARez2/sandengine，Rust + GLSL compute，本地 `审查/refs/sandengine`，HEAD `3fe9406`）**：需 OpenGL 4.3+ 的计算着色器落沙引擎；材质由 `data.yaml` 定义；CPU 上 Box2D 刚体（仅静态/非运动材质可入刚体），每步把刚体变换以 uniform 数组传到 GPU、cell 存相对 body 位置；TODO 提到"custom Storage fields（texture array 存寿命/生长高度）""另开 compute 跑粒子系统""3×3 Margolus 邻域"；wgpu 重写版 `ARez2/granular`（`README.md`）【源码】。
- **sim-rs（danieloakman/sim-rs，Rust/MIT，2 stars）**：确定性模拟宿主——`sim-core` trait + `sim-server` socket 宿主 + `sim-ctl` 客户端；内置 `mundus`（幻想文明史，1 tick=1 分钟）与 Game of Life；`state.json` 含模拟（含随机流）、编辑日志、已预约调用、hash、编年史/网格；`--at-tick` 可预约未来 tick 的修改；同 seed+config+edits 得同 hash（`ext 资料/misc-repos/danieloakman_sim-rs_main.md`）【文档】。与蓝图"确定性宿主 + 命令日志 + 无头运行"方向一致，但极小、早期。
- **WorldSim（RyanBabij/WorldSim，C++，40 stars）**：仿 DF 的三段式——World Generator（分形地形 + 人类/矮人/精灵部落）→ God Mode（部落随机游荡、圈地、互斗，追踪家族树）→ Adventure Mode；README 自述"mostly an experiment"（`ext 资料/misc-repos/RyanBabij_WorldSim_master.md`）【文档】。
- **WhatIfSimulator（C#/MIT）**："模拟优先，LLM 不得改模拟逻辑"，从可配置时间点（默认恐龙灭绝前）确定性演化，玩家只做受约束的高层干预（README）【文档】——理念可引，成熟度低。
- **EmergenWorld（Python/MIT）**："AI 物种按需求演化、发展文明、生成历史与 lore"，Early Development【文档】。
- **IsekaiWorld / rush-world（RimWorld 克隆）**：README 仅占位/404，无有效文档，放弃【文档】。
- **The Bibites 社区工具**：TBMM（Python/GPL-3.0，非官方 Mod 管理器）、RT-NEAT（Lua/Love2D 复刻 Bibites 实时 NEAT）、bibite-scripts（MIT）——佐证其社区生态与 rt-NEAT 可独立复刻【检索结论】。

---

## 3. 横向综合：对《新世界盒》蓝图的四点启示

### 3.1 内容规模如何管理

| 模式 | 证据 | 规模做法 | 代价/边界 |
|---|---|---|---|
| 元素表 + 行为预设 + 声明式反应 | Sandboxels【源码】 | 509 元素 / 48 行为预设 / 1,320 reaction 条 / 104 个自定义 `tick` | 全局对象、无 schema、不可复现 |
| Asset × Library × Trait × Behaviour | WorldBox wb-distillation【源码】 | 2,906 类型 / 209 Library / 107 Trait 相关 / 430 Behaviour | 资产与行为节点数量庞大，依赖 Unity 资产管线 |
| 规则表 + 配置对象 | OpenFront【源码】 | 约 50 个 Execution + 13 个 Nation 行为文件 + `Config` | 行为按"国家"特化，千行级文件 |
| 基因表 + 神经网 | The Bibites【文档】 | 34 基因 + 33/15 神经元 + 7 类脑变异 | 每帧评估、规模受限 |
| 数据驱动 + 表达式 DSL | Worlds（43）【摘要】 | `Mods/Base/Decisions/*.json` 的 `properties/conditions/weight/effects` 编译成表达式树 | 需表达式引擎与调试工具 |

**启示**：蓝图已选 RON 数据表 + 合法枚举，方向正确；应补三件事——（1）**"预设"层**：像 Sandboxels 的 48 个行为预设一样，把高频规则组合抽成可复用预设，避免每个物种重复写满字段（WS-01）；（2）**"资产库/注册表"层**：WorldBox 的 `XxxLibrary` 说明内容规模来自"资产 + 注册表 + 特性组"而非大枚举，蓝图的 `ActorTrait`/`KingdomTrait` 等应按"组（TraitGroup）+ 条目（Trait）"组织，并配校验（WS-02）；（3）**规模上限与质量闸**：Sandboxels 用 `maxPixelCount`，DF 用 rejection，蓝图应有"每类内容条目上限 + 启动校验 + 生成后验收"（WS-03）。

### 3.2 生态与演化模型

- **能量守恒式生态（Bibites）**：世界总能量 = BiomassDensity × 面积²；生长/繁殖/移动/信息素都耗能，死亡变肉，捕食/腐食/寄生/病毒构成多角色生态位；"Simulation Size 翻倍 → 面积 4 倍 → 负载约 4 倍"的显式说明值得写进蓝图 04/13【文档】。
- **基因-神经-行为的最小闭合（Bibites）vs 生态位树（Thrive，43）**：Thrive 用 Miche 生态位树 + 能量份额决定种群，Bibites 用个体基因 + 神经网 + 能量账本；蓝图 04/05 的"物种账本 + 食物链 + 效用 AI"更接近 Thrive 的"能量守恒式人口"，可借 Bibites 的"个体感官/动作表"做 05 的输入输出清单【文档/摘要】。
- **网格内小生命（Sandboxels life 66 元素 / Sandspiel Mite / ALIEN 基因组）**：Sandboxels 的 `life` 类 66 个元素与 104 个自定义 tick 说明"网格内小状态机"能做出丰富行为（蚂蚁、蜜蜂、鱼、虫、种子、蘑菇等），但它是"元素级"而非"名册级"；蓝图 19 元素网格物理可借其"生命类元素 = 网格内的轻量代理"，但个体叙事仍需独立实体层【源码/摘要】。
- **演化作为"个体差异 + 遗传"**：WorldBox 的 `Subspecies` 用 11 个饮食布尔 + 染色体/变异/代数做廉价生态位分化【源码】；Bibites 用 34 基因 + 脑拓扑。蓝图若做"神话生物/亚种"，可先采用"少量布尔/枚举基因 + 变异表"，不必上神经网（WS-08）【归纳】。

### 3.3 宏观历史生成

- **三条路线**：① DF 式"零玩家策略游戏 + 日志"：松散回合、不完美 AI、大量代理，历史是记录；② Worlds 式"事件驱动离散时间 + 无事件跳日期 + 局部确定性 RNG"【摘要】；③ Aevum 式"全局确定性事件时间线 + 因果锥 + 观察即提交"【文档】。蓝图 08/12 的"每 tick 阶段 + 分频"属于 ②③ 的混合：近区逐 tick、远区按事件预约；建议把"远区效果必须在起因处 `schedule`"写成一条不变量（WS-09）。
- **历史可查模型**：DF 的 Legends 分类（人物/遗址/神器/实体/地区）、WorldBox 的 `HistoryDataAsset`/`HistoryGroupAsset` 与 `Plot`（跨实体"议案"）、Worlds 的 `PersonalEventHistory/GlobalEventHistory`（43 目标 27-neighborly）【文档/源码/摘要】。蓝图的 `ChronicleEntry` 应采用"主体 + 客体 + 地点 + 时间 + 原因事件 id + 重要度"的因果链结构，并支持按人/按地/按国三种索引（WS-10）。
- **外交/战争的图模型**：Songs of Syx 的"道路连通才能贸易/宣战"、OpenFront 的"相邻即陆战、否则船运"（`AiAttackBehavior.sendAttack`：`sharesBorderWith → sendLandAttack else sendBoatAttack`）、WorldBox 的"城市选区块 → 单位寻路 → 区块易手"【文档/源码】。蓝图 08/09 应把"可达性（陆路/水路）"作为外交与战争的前置条件，而非仅看边界（WS-11）。
- **国家 AI 的可快照性**：OpenFront 的每个 AI 行为对象都有 `snapshot/restoreRecord`，AI 内部状态（已派兵、已登陆、比率）随存档恢复；蓝图 08 的政权 AI 应同样把"决策冷却/目标/进度"列入存档字段，否则读档后行为漂移（WS-12）【源码】。

### 3.4 像素表现与性能预算

- **像素沙盒的 43 目标基线**：Powder Toy 双网格（612×384 像素 + 153×96 粗格，235,008 粒子定长 56B AoS + 空闲链表）、Sandspiel 4B Cell + GPU 流体、sands-of-rust 2×2 块元胞自动机 + 四相位步进、ALIEN CUDA 固定步长 + 分频 + CUDA Graph【摘要】。本次新增的 Sandboxels 是"对象化 + canvas 2D + 30 tps + 13,861 像素上限"的网页休闲路线，说明**内容量可以很大，但物理规模必须设上限**；蓝图若把元素物理做成"每格 SoA + 分块活跃集"，应显式给出"每块最大活跃像素数/每 tick 预算"（WS-13）。
- **实体/领土层的位打包**：OpenFront 的 `Uint8 terrain + Uint16 state` 与 `yToRef` 行首索引、`UnitGrid` 100 格单元分桶，是蓝图 02/09 的"每格字段预算"可直接对标的实现（terrain 8 位 + state 16 位 = 3 B/格，且不含每格对象）【源码】。
- **GPU 路线**：sandengine 的"GPU compute 像素 + CPU Box2D 刚体 + uniform 传变换"与 Noita 的"像素 CA + Box2D"一致；蓝图若在 19 章预留 GPU 后端，应把"像素层（材质/反应/破坏）"与"刚体层（大物件）"接口分开，并约定每格存储字段可扩展（texture array）（WS-15）【源码/文档】。
- **调度**：Sandboxels 的 `updateOrder`、OpenFront 的"每 10 tick 哈希 + 每 tick 差量更新（tileUpdatePairs、packUnitUpdates）"、Aevum 的"成本 ∝ 因果锥内事件数"【源码/文档】。蓝图 13 的分频表应补"哪些系统每 tick、每 10 tick、每 100 tick、按事件触发"，并与哈希/回放周期对齐（WS-16）。

---

## 4. 与 43 目标调研结论的对照

### 4.1 补充（43 未覆盖的新证据）

| 新证据 | 来源 | 补了什么 |
|---|---|---|
| 509 元素 / 48 行为预设 / 1,320 reaction 条 / 544 Mod 的真实内容组织 | Sandboxels【源码】 | 43 目标中 Powder Toy/Sandspiel 偏物理层，缺"内容规模如何组织"的样本 |
| 33 输入 / 15 输出神经元 + 34 基因 + 能量公式 | The Bibites【文档】 | 43 目标 23-thrive 偏"物种/生态位"，缺"个体神经-感官"样本 |
| Intent→Turn→Execution + 每 10 tick 哈希 + 回放校验 + 跨 build 版本 shell | OpenFront【源码】 | 补充 43 目标 34-worldbox-multiplayer 的"权威主机镜像"之外的"确定性 lockstep"对照 |
| "历史=零玩家策略游戏日志" + 生成→校验→拒绝重试 + Legends 分类 | Dwarf Fortress【文档】 | 补充宏观历史的"后验质量闸"与"可查分类" |
| 2,906 类型 / 209 Library / 430 Behaviour 的量化拆解 | wb-distillation【源码】 | 把"WorldBox 内容多"从印象变成可对标的数字 |
| 因果锥 + 观察即提交 + 完整调度 | Aevum【文档】 | 给"远区 LOD"一个正确性契约 |
| 契约包 + lint 强制依赖 + golden hash + 无头 CLI | Sovereign【源码】 | 给"确定性工程化"一个最小骨架 |
| 道路连通外交 + 税率-忠诚 + 万人城市 | Songs of Syx【文档】 | 给"大人口 + 外交图 + 财政权衡"一个商业样本 |
| Mod 公共 API 门面 + 错峰管线 + 动态国名分层 | PoliticalWorld【源码】 | 给蓝图 23（联机与 Mod）一个 WorldBox 生态内的 API 设计样本 |
| `.wbox` = zlib(JSON)、1 格=64px、RLE 地形 | HerzMapper【源码】 | 与 43 目标 31/33 的 WorldBox 存档/地图证据互相印证 |

### 4.2 印证（与 43 结论一致）

- **确定性内核 + 视图分离**：OpenFront 的"core 纯 TS 零依赖、worker 运行、测试锁边界"与 Sovereign 的"契约包 + lint"印证蓝图"`wb_sim` 不依赖 Bevy、可无头运行"【源码】。
- **事件驱动 + 无事件跳日期 + 局部 RNG**（03-worlds）与 Aevum 的"事件时间线 + 因果锥"、sim-rs 的"state.json 含随机流/编辑日志/hash"同向【摘要/文档】。
- **数据驱动 + 表达式/规则表**（03-worlds、04-songs-of-foss、25-fantasy-map-generator）与 Sandboxels 的元素属性对象、WorldBox 的 Asset/Library 体系一致【摘要/源码】。
- **像素层上 GPU / 双网格 / 定长单元**（20/21/22/24）与 Noita、sandengine 的公开路线一致【摘要/文档】。
- **权威主机镜像而非服务端重模拟**（34-worldbox-multiplayer）与 OpenFront 的"客户端同构重算"形成对照而非矛盾：前者适合 WorldBox 式单体游戏，后者适合对称 RTS；蓝图联机可选前者【摘要/源码】。
- **"LLM 只提案、规则裁决"**（28-cultivation-world-sim、30-worldbox-llm）与 WhatIfSimulator 的"Simulation First"一致【摘要/文档】。

### 4.3 冲突/张力与裁决建议

| 议题 | 43 目标结论（摘要） | 本次发现 | 张力 | 建议 |
|---|---|---|---|---|
| 扫描顺序与确定性 | Powder Toy 固定顺序单线程步进 + RNG 入快照；Sandspiel 奇偶交替扫描 | Sandboxels 每 tick 洗牌 + `Math.random()` | 洗牌能减少方向偏置但破坏复现 | 蓝图保持固定顺序 + 每系统独立 RNG 流（铁律 5）；如需消除偏置，用"按 tick 奇偶翻转扫描方向"而非洗牌（WS-04） |
| 每格状态大小 | Sandspiel 4B Cell；Powder Toy 56B AoS；ALIEN 指针数组 | Sandboxels 每像素 JS 对象；OpenFront 3B/格（Uint8+Uint16） | 对象化易写但 GC/缓存差 | 蓝图 19 章采用"SoA 每格定长 + 分块活跃集"；仅对需要复杂状态的元素（机器/生物）用稀疏扩展表（WS-13） |
| 历史模拟的驱动力 | Worlds 事件驱动、无事件跳日期 | DF 逐回合零玩家策略；OpenFront 每 tick 固定执行；Aevum 事件时间线 | "每 tick 阶段" vs "事件驱动" | 蓝图 08/12 保留每 tick 阶段为主干（便于确定性与调试），把"远区/长周期"改为事件预约，并写"起因处 schedule"不变量（WS-09） |
| 个体规模 vs 名册铁律 | 蓝图铁律 2："一个人一个永久编号，禁止一个图标代表两千人" | Songs of Syx 每城 10,000 居民 + 大部分自动化；WorldBox 用聚合体 + 缓存 | 万人级是否必须逐人模拟 | 保留铁律 2，但把 L2/L3 定义为"名册仍在、只是低频更新/聚合渲染"；新增"聚合视图 ↔ 名册抽样一致"测试（WS-14） |
| 内容扩展方式 | 蓝图：RON 数据表 + 合法枚举，禁止 `if kind == "wolf"` | Sandboxels：脚本 Mod 直接改全局对象；WorldBox：Asset+Library+Behaviour | 热扩展速度 vs 校验/确定性 | 主线走 RON + 启动校验；Mod 若需脚本，只允许"注册新数据 + 调用受限 API"，禁止直接改全局状态（WS-05） |
| 远区 LOD | 蓝图 13：分频/活跃块 | Aevum：因果锥 + 观察即提交，要求"起因处 schedule" | 分频是近似，Aevum 要求严格等价 | 先在 M13 做"分频 + 误差可见"，把"观察即提交"列为远期正确性目标与测试（WS-09/WS-18） |
| 确定性验证 | 蓝图 12：同种子同命令逐字节相同 | Sovereign：golden hash；OpenFront：每 10 tick hash + 回放首个不匹配即停 | 验证粒度与成本 | 蓝图 12/14 增加"每 N tick 状态哈希 + 回放校验 + 跨版本回放走迁移/版本 shell"（WS-06） |
| 存档与 Mod | 31/33/34：WorldBox 存档版本与 Mod 兼容复杂 | Sandboxels 存档内嵌 `saveConfig.mods` 并询问安装；OpenFront 快照每记录自带版本 | 存档是否携带 Mod 清单 | 蓝图存档头增加"内容包 id + 版本 + 哈希"清单，读档时校验并给出可读差异（WS-07） |

---

## 5. 对蓝图的修改建议清单（WS-01 … WS-24）

> 位置按草案编号；优先级 P0=应在 R1 融合前裁决，P1=进入蓝图正文时补，P2=后续版本。

| 编号 | 位置 | 建议 | 依据 | 优先级 |
|---|---|---|---|---|
| WS-01 | 04/05/19 | 为物种/元素/建筑引入"预设（preset）"层：高频字段组合命名复用（如 Sandboxels 的 48 个 behavior 预设） | Sandboxels `index.html:170-810`【源码】 | P1 |
| WS-02 | 04/08 | 特性按 `TraitGroup + Trait` 两级组织，配 Library 注册表与唯一 id；每类条目数设上限并在启动校验 | wb-distillation：209 Library、107 Trait 相关类型【源码】 | P1 |
| WS-03 | 03/14 | 世界生成增加"后验验收 + 拒绝重试"（陆地比例/群系/文明数/资源可达性），失败整局重来并记录拒绝原因 | DF `World_generation` §Rejections【文档】 | P0 |
| WS-04 | 02/12 | 禁止洗牌式扫描；统一"固定顺序 + 每系统独立 RNG 流 + 奇偶翻转扫描"消除方向偏置 | 铁律 5；Powder Toy/Sandspiel【摘要】；Sandboxels 反例【源码】 | P0 |
| WS-05 | 23 | Mod 只允许"注册数据 + 受限 API + 事件钩子"，禁止直接改全局注册表；Mod 清单进存档头 | Sandboxels 反例【源码】；PoliticalWorld 公共 API 门面【源码】 | P1 |
| WS-06 | 12/14 | 增加"每 N tick 状态哈希 + 回放逐段校验（首个不匹配即停）+ 跨版本回放走版本化迁移/shell" | OpenFront `GameImpl.ts:690-697`、`docs/Replays.md`；Sovereign `test:determinism`【源码/文档】 | P0 |
| WS-07 | 12 | 存档头增加 `contentPack{id, version, hash}` 清单；读档先校验再加载，缺失/不匹配给出可读差异 | Sandboxels `saveConfig.mods`【源码】；OpenFront 版本化快照【源码】 | P1 |
| WS-08 | 05/06 | 亚种/神话生物先采用"少量布尔/枚举基因 + 变异表 + 代数"，不上神经网；个体差异用可读效用/条件表达 | WorldBox Subspecies 11 个饮食布尔【源码】；Bibites 基因表【文档】 | P1 |
| WS-09 | 08/12/13 | 远区/长周期效果必须在起因处"预约事件（schedule）"，并作为不变量测试；把"观察即提交"列为 M13+ 正确性目标 | Aevum 四公理【文档】；Worlds 事件驱动【摘要】 | P1 |
| WS-10 | 08/22 | `ChronicleEntry` 采用"主体+客体+地点+时间+原因事件 id+重要度"因果链，支持按人/按地/按国三索引 | DF Legends 分类【文档】；WorldBox `Plot`【源码】；neighborly 事件流【摘要】 | P1 |
| WS-11 | 08/09 | 外交/贸易/战争前置条件改为"可达性（陆路/水路连通）"而非仅边界；连通性复用 09 的路由/流场结果 | Songs of Syx `WorldMap`【文档】；OpenFront `AiAttackBehavior.sendAttack`【源码】 | P1 |
| WS-12 | 08/12 | 政权 AI 的决策冷却、目标、进度、已派兵等内部状态全部入存档，读档后行为不漂移 | OpenFront `AiAttackBehavior.snapshot/restoreRecord`【源码】 | P1 |
| WS-13 | 19/13 | 元素网格采用"每格定长 SoA + 分块活跃集 + 每块活跃像素上限 + 每 tick 预算"；复杂元素用稀疏扩展表 | Sandspiel 4B Cell、Powder Toy 56B AoS【摘要】；Sandboxels 对象化反例【源码】 | P0 |
| WS-14 | 00/08/13 | 在铁律 2 下明确 L2/L3："名册仍在、低频更新、聚合渲染"；新增"聚合视图 ↔ 名册抽样一致"测试 | Songs of Syx 万人城市【文档】；蓝图铁律 2 | P0 |
| WS-15 | 19/10 | 若预留 GPU 后端：像素层（材质/反应/破坏）与刚体层（大物件）接口分离；每格存储字段可扩展（texture array） | sandengine README【源码】；Noita（Wikipedia/GDC 2019）【文档】 | P2 |
| WS-16 | 13/12 | 分频表写明每 tick / 每 10 tick / 每 100 tick / 按事件触发四档，并与哈希周期、回放校验周期对齐 | OpenFront 每 10 tick 哈希【源码】；ALIEN `tick%3/6/100`【摘要】 | P1 |
| WS-17 | 09/02 | 空间索引采用"粗格分桶 + 按类型分桶（如 UnitGrid 的 `Map<UnitType, Set>`）"，桶大小可配（如 100 格） | OpenFront `UnitGrid.ts:5-19`【源码】 | P1 |
| WS-18 | 13/14 | 增加"远区等价性"基准：同一场景近区连续模拟 vs 远区事件追算，比对状态哈希与事件序列 | Aevum 公理 C【文档】 | P2 |
| WS-19 | 02/09 | 地图/领土层用位打包（terrain u8 + state u16）与行首索引；避免每格对象与查找表 | OpenFront `GameMapImpl.ts:11-48`【源码】 | P1 |
| WS-20 | 08 | 财政增加"税率-忠诚"权衡滑块与"阶段时长上下限/难度预设/性能预设"三组预设，而非散落常量 | Songs of Syx `Taxes`【文档】；ClassicalEconomics README【源码】 | P2 |
| WS-21 | 23 | Mod 运行时采用"事务式启用计划（依赖/互斥/环检测）+ 错峰管线 + 稀有检查"；世界加载后等拓扑稳定再恢复自治行为 | PoliticalWorld `ARCHITECTURE.md`【源码】；NeoModLoader `ModEnablePlan`【摘要】 | P2 |
| WS-22 | 05/08 | 人口/实体死亡产生"遗骸/信息素/传闻"等可被他人感知的痕迹（Bibites 的 corpse→meat、pheromone 3 通道；DF 的 Legends 记录） | Bibites Wiki【文档】 | P2 |
| WS-23 | 11/06 | 个体详情面板增加"感官/动机/记忆/关系/一生事件"分区，并支持族谱与基因/性状随时间的图表 | Bibites 面板与族谱【文档】；Bibites wiki "Data Graphs & Gene Analysis"【文档】 | P2 |
| WS-24 | 00/13 | 把"内容规模上限"（每类元素/物种/特性/事件条数）与"像素/实体规模上限"分开登记，各配基准与超限行为 | Sandboxels `maxPixelCount=13861`【源码】；DF 参数表【文档】 | P1 |

---

## 6. 开放问题（Q-WS-01 … Q-WS-08）

1. **Q-WS-01**：蓝图是否需要"确定性 lockstep"（OpenFront 式）作为联机方案之一，还是只走"权威主机镜像"（34-worldbox-multiplayer 结论）？若只走后者，OpenFront 的哈希回放仍可借用于单机回放/验证。
2. **Q-WS-02**：远区 LOD 是"分频近似"（实现简单、误差可见）还是"Aevum 式观察即提交"（严格等价、要求所有效果可预约）？两者测试口径不同，需主进程裁决（对应 SHARED_CONTEXT Q6 的规模目标）。
3. **Q-WS-03**：元素/物种内容是否允许脚本扩展（Sandboxels 式），还是严格 RON 数据表？若允许，脚本沙箱与确定性如何共存（WASM 限定指令/预算？）。
4. **Q-WS-04**：个体差异的载体是"效用/条件"（可读）还是"神经网/基因"（可演化）？Bibites 证明后者能涌现，但解释成本高；蓝图"每个生物都有理由"倾向前者。
5. **Q-WS-05**：WorldBox 式"Asset×Library×Trait×Behaviour"是否值得在蓝图中完整复刻，还是只保留 Asset+TraitGroup 两级？
6. **Q-WS-06**：像素层是否需要 GPU 后端（sandengine/Noita 路线），还是 CPU SoA + 分块已足够（Powder Toy 路线）？取决于 Q6 的规模目标。
7. **Q-WS-07**：历史"拒绝重试"（DF 式）是否进入蓝图？它会显著增加生成时间，但能保证世界质量下限。
8. **Q-WS-08**：The Bibites 的"每帧神经评估"与 Songs of Syx 的"万人自动化"之间的中间路线（如每 N tick 评估、按距离分级）是否值得作为 05 的 LOD 方案？

---

## 7. 证据锚点索引

| 编号 | 项目 | 锚点 | 说明 |
|---|---|---|---|
| E-01 | Sandboxels | `ext 仓库/sandboxels/index.html:53-54` | 版本 1.13.2 / saveVersion 7 |
| E-02 | Sandboxels | `index.html:170-810` | `behaviors` 48 个预设（3×3 网格 DSL 与函数） |
| E-03 | Sandboxels | `index.html:810-832` | eLists、airDensity/airTemp/absoluteZero、maxPixelCount=13861 |
| E-04 | Sandboxels | `index.html:839-897` | 元素属性注释、`elements` 开始、`"sand"` 定义 |
| E-05 | Sandboxels | `index.html:14328-14420` | Mod 加载（enabledMods/dependOn/checkDependents） |
| E-06 | Sandboxels | `index.html:14569-14640` | `class Pixel` |
| E-07 | Sandboxels | `index.html:14684-14760` | createPixel/deletePixel/changePixel |
| E-08 | Sandboxels | `index.html:15028-15042`、`:15211-15280` | validDensitySwaps、tryMove、tryMoveRelation |
| E-09 | Sandboxels | `index.html:15368-15460` | behaviorRules（M1/M2/SP/SA/DL/DB/CH） |
| E-10 | Sandboxels | `index.html:15747-15830` | pixelTick 解析 3×3 行为 |
| E-11 | Sandboxels | `index.html:15930-16060` | doAirDensity/doBurning/doHeat/doElectricity |
| E-12 | Sandboxels | `index.html:16240-16330` | pixelTempCheck 相变 |
| E-13 | Sandboxels | `index.html:16655-16760` | loadSave（saveVersion/大小警告/Mod 清单/字符替换压缩） |
| E-14 | Sandboxels | `index.html:17076-17132`、`:17405-17430`、`:19832-19844` | tickPixels/tick/主循环（30 tps + rAF） |
| E-15 | Sandboxels | `license.txt:1-25` | R74n Content License v1.1 |
| E-16 | Bibites | `ext 资料/the-bibites/bibites_wikitext.json` → `Genes`、`Brain`、`Input and Output Neurons` | 34 基因、33 输入/15 输出、7 类脑变异 |
| E-17 | Bibites | 同上 → `Bibite Biology`、`Simulation Size`、`Fundamental Units in The Bibites` | 公式与单位 |
| E-18 | Bibites | 同上 → `Modding`、`Modifying .bb8 files with Notepad` | DLL/BepInEx、`.bb8` 分段 |
| E-19 | OpenFront | `ext 仓库/openfront/docs/Architecture.md:1-60` | 四组件、确定性 core、Intent→Turn→Execution |
| E-20 | OpenFront | `packages/engine/src/GameRunner.ts:262-360` | snapshot 与 executeNextTick |
| E-21 | OpenFront | `packages/engine/src/game/GameImpl.ts:648-715` | tick 管线与每 10 tick 哈希 |
| E-22 | OpenFront | `packages/engine-lib/src/PseudoRandom.ts:1-70` | sfc32 + splitmix32 |
| E-23 | OpenFront | `packages/engine-lib/src/game/GameMapImpl.ts:11-48` | Uint8 terrain + Uint16 state 位打包 |
| E-24 | OpenFront | `packages/engine-lib/src/game/UnitGrid.ts:5-19` | 100 格单元、按类型分桶 |
| E-25 | OpenFront | `packages/engine/src/execution/utils/AiAttackBehavior.ts:1-110` | 部落/国家共用攻击行为与快照 |
| E-26 | OpenFront | `docs/Replays.md`、`docs/Maps.md`、`map-generator/README.md` | 回放校验、地图生成/输出文件 |
| E-27 | Songs of Syx | `ext 资料/songs-of-syx/syx_wikitext.json` → `Races / WorldMap / Armies / Taxes / Tributes / Buildings` | 种族/道路外交/万人城市/税收 |
| E-28 | Dwarf Fortress | `ext 资料/dwarf-fortress/World_generation.wiki` §World map size / §History / §The generation process | 尺寸、历史、拒绝重试、Toady 访谈 |
| E-29 | Dwarf Fortress | `ext 资料/dwarf-fortress/Legends.wiki`、`Civilization.wiki` | Legends 分类、文明类型 |
| E-30 | Noita | `ext 资料/noita/NOTES.md`；Wikipedia `Noita_(video_game)`；GDC Vault 1025695 | 每像素物理、Box2D、GDC 2019 |
| E-31 | Sovereign | `审查/refs/sovereign/README.md`、`package.json` | 2000²/26 群系/22 资源/12 国、golden hash、包边界 |
| E-32 | Aevum（PANP2010） | `ext 资料/misc-repos/PANP2010_aevum_main.md` | 四公理、模块、自述性能 |
| E-33 | Aevum（steloforge） | `ext 资料/misc-repos/steloforge_Aevum_main.md` | 角色心智字段 |
| E-34 | WorldBox | `审查/refs/wb-distillation/精选包/api/raw_game_api.manifest.json` | 2,906 类型/21,566 方法/15,668 字段/132 枚举 |
| E-35 | WorldBox | `raw_game_api.types.jsonl`（统计见 §2.9） | Actor/ActorAsset/City/Kingdom/Behaviour/Library 计数 |
| E-36 | WorldBox | `审查/reports/07-worldbox.md:92-165` | 存档基准、多图层、Actor 节流、战争闭环、Plot/Subspecies |
| E-37 | PoliticalWorld | `审查/refs/politicalworld/ARCHITECTURE.md`、`README.md` | 公共 API 门面、错峰管线、动态国名 |
| E-38 | HerzMapper | `审查/refs/herzmapper/src/main.rs:52-57,70-77,208-209,226-237` | 64px 格、zlib、freeze、world laws |
| E-39 | ClassicalEconomics | `审查/refs/classicaleconomics/README.md` | 三组预设与商队上限 |
| E-40 | sandengine | `审查/refs/sandengine/README.md` | GPU compute、Box2D 混合、texture array TODO |
| E-41 | Emergent Garden | `ext 资料/emergent-garden/README.md` | 单粒子类型、CC0/MIT 不一致 |
| E-42 | sim-rs | `ext 资料/misc-repos/danieloakman_sim-rs_main.md` | 确定性宿主、state.json、`--at-tick` |
| E-43 | WorldSim | `ext 资料/misc-repos/RyanBabij_WorldSim_master.md` | 三段式、早期实验 |
| E-44 | WhatIfSimulator / EmergenWorld | `ext 资料/misc-repos/Samuele-Angeletti_WhatIfSimulator_main.md`、`georgejieh_EmergenWorld_main.md` | Simulation First / 早期 |
| E-45 | 43 目标（对照） | `调研/20-powder-toy/SUMMARY.md`、`21-sandspiel/SUMMARY.md`、`22-sands-of-rust/SUMMARY.md`、`24-alien/SUMMARY.md`、`03-worlds/SUMMARY.md`、`04-songs-of-foss/SUMMARY.md`、`25-fantasy-map-generator/SUMMARY.md`、`23-thrive/SUMMARY.md`、`31-neomodloader/SUMMARY.md`、`w01-gleba-itch/SUMMARY.md`、`34-worldbox-multiplayer/SUMMARY.md` | 摘要级对照 |

---

## 8. 未验证项与局限

1. **Sandboxels**：未运行游戏；元素计数为脚本正则口径（顶层键 509 个），未计入 `mods/` 与 `autoElements` 动态生成元素；`loadSave` 的 `saveElementMigrations` 只读函数名未逐条核对；`mods/` 已裁剪为 8 个代表文件（原始 544 个，commit 已记录）；未核对 `weaponsRewrite.js` 等根目录脚本。
2. **The Bibites**：仅读公开 Wiki（46 页 wikitext）与官网；未安装游戏、未读 `.bb8` 真实样例；Steam EA 日期来自 WebSearch 摘要 [待验证]；部分页面（`Bibite Stomach`、`Viruses`、`Traits`）未逐段读。
3. **OpenFront**：sparse 检出未包含 `src/client`、`src/server`、`map-generator` 源码与测试；未运行 `pnpm test`；`hash()` 的字段覆盖范围未逐项核对；全仓约 1GB 为 GitHub API 的 `size` 字段（KB）换算 [待验证]。
4. **Songs of Syx**：官网正文由 WebFetch 摘要转述；Wiki 数值未标版本，EA 期间可能已变；未找到"万人级个体如何实现"的公开技术细节。
5. **Dwarf Fortress**：Wiki 文本为社区整理；Toady 访谈为二手转引（DF Wiki 引用 Game Developer 访谈）；未读 `Advanced_world_generation` 等页面。
6. **Noita**：未看 GDC 视频，仅有摘要转述与 Wikipedia；世界尺寸、chunk、线程模型未获得 [待验证]。
7. **Sovereign / PoliticalWorld / HerzMapper / ClassicalEconomics / sandengine**：仅读 README/ARCHITECTURE/部分源码，未运行；Sovereign 尚无模拟阶段；ClassicalEconomics 只读 README 的设置表。
8. **wb-distillation**：统计基于 `raw_game_api.types.jsonl` 的 `full_name` 与 `base_type` 字段；`ActorAsset` 的直接子类数为 0（其子类应经 `BaseUnlockableAsset` 等中间类，未递归统计）；"Trait 107" 为名称命中计数，非精确语义分类。
9. **检索局限**：GitHub 速率限制导致 `topic:god-game` 等未完成；WebSearch 工具本次多次返回空结果，部分信息改由直接 API/WebFetch 获得；未检索 Steam/itch 商店页与 YouTube 开发者日志。
10. **Aevum**：性能数字为项目自述，未复现；两个同名项目均已标注归属。
