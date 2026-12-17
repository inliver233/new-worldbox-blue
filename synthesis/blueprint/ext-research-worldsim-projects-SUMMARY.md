# 扩展来源调研：世界模拟 / 人工生命 / 生态 / 历史模拟与像素沙盒（SUMMARY）

> 对应主稿：`synthesis/blueprint/ext-research-worldsim-projects.md`（约 12,500 中文字；2026-12-17）。资料：`web_refs/ext-worldsim/`；克隆：`repos/ext-worldsim/{sandboxels,openfront}`。供 R1 融合导航；不改蓝图正文。

## 一句话结论

43 目标之外仍有高价值补充：**Sandboxels** 给出"500+ 元素"的内容组织样板（属性表 + 48 个行为预设 + 3×3 网格 DSL + 声明式反应 + 脚本 Mod），但是确定性反例；**OpenFront.io / Sovereign / Aevum / sim-rs** 把"确定性内核 + 命令日志 + 哈希回放"做成包边界与测试；**Dwarf Fortress / Songs of Syx / The Bibites** 补足宏观历史、万人城市与个体神经生态的公开设计资料；**WorldBox 本地拆解**证明其内容规模是 Asset×Library×Trait×Behaviour 相乘（2,906 类型 / 21,566 方法 / 132 枚举 / 430 Behaviour）。

## 新增对象（16 个 + 本地资料）

- 源码精读：Sandboxels（`index.html` 21,523 行；509 元素；48 行为预设；1,320 reaction 条；540 个 `.js` Mod（`mods/` 544 文件）；R74n 非 OSI 许可）；OpenFront.io engine 三包（166 个 `.ts` / 55,486 行；AGPL-3.0）。
- 公开文档：The Bibites（Wiki 46 页；34 基因；33 输入/15 输出神经元；`.bb8` 存档）；Songs of Syx（Wiki 15 页；8 种族；每城 10,000 居民；道路连通外交）；Dwarf Fortress（世界生成/Legends）；Noita（Wikipedia + GDC 2019）。
- 本地只读源码：Sovereign（TS/MIT，2000²、26 群系、22 资源、golden hash）、PoliticalWorld（WorldBox 政治 Mod，公共 API 门面 + 错峰管线）、HerzMapper（`.wbox`=zlib JSON、1 格=64px）、ClassicalEconomics（节奏/难度/性能三组预设）、sandengine（GPU compute + Box2D）、wb-distillation（WorldBox 0.51.2 build 719）。
- 发现扫描（README 级）：Emergent Garden（实为单粒子玩具，反例）、sim-rs、WorldSim、WhatIfSimulator、EmergenWorld、IsekaiWorld/rush-world（无有效文档）。

## 五条核心发现

1. **内容规模靠"预设 + 注册表 + 特性组 + 行为节点"**：Sandboxels 509 元素仅靠 48 个行为预设与 1,320 条 reaction 驱动；WorldBox 209 个 Library、430 个 Behaviour；蓝图应在 RON 数据表上补 preset 层、TraitGroup 两级与每类条目上限。
2. **确定性必须工程化**：OpenFront 的 core 是零依赖纯 TS 包、测试强制边界、每 10 tick 发状态哈希、回放逐 tick 校验并在首个不匹配处停止；Sovereign 用 golden hash + 无头 CLI；sim-rs 的 `state.json` 含随机流/编辑日志/hash。蓝图 12/14 应补"周期哈希 + 回放校验 + 跨版本迁移"。
3. **宏观历史三路线**：DF"历史=零玩家策略游戏日志"+ 生成→校验→拒绝重试 + Legends 分类；Worlds（43）事件驱动跳日期；Aevum"全局事件时间线 + 因果锥 + 观察即提交"。蓝图宜保留每 tick 阶段为主干，远区改为"起因处预约事件"并写成不变量。
4. **万人级与名册铁律可共存**：Songs of Syx 每城 10,000 居民 + 大部分自动化；蓝图 L2/L3 应定义为"名册仍在、低频更新、聚合渲染"，并新增"聚合视图 ↔ 名册抽样一致"测试。
5. **像素沙盒性能已有成熟基线**：Powder Toy 双网格、Sandspiel 4B Cell、sands-of-rust BCA、ALIEN CUDA（43 摘要）；本次补 Sandboxels 的 `maxPixelCount=13861` 上限纪律与 OpenFront 的 `Uint8 terrain + Uint16 state` 位打包地图；GPU 路线参照 sandengine/Noita 的"像素 CA + 刚体分层"。

## 修改建议与对照

- 共 24 条 `WS-01…WS-24`（§5）。P0：WS-03 世界生成后验验收+拒绝重试；WS-04 禁止洗牌扫描；WS-06 周期哈希+回放校验；WS-13 每格定长 SoA+分块活跃集+每块上限；WS-14 L2/L3 定义与聚合-展开一致性测试。P1：WS-01 预设层、WS-02 TraitGroup/Library、WS-05 Mod 受限 API、WS-07 存档内容包清单、WS-09 起因处 schedule 不变量、WS-10 因果链编年史、WS-11 可达性外交、WS-12 AI 状态入档、WS-16 分频表对齐、WS-17 类型分桶空间网格、WS-19 位打包地图、WS-24 内容/规模上限分登记。
- 与 43 目标：补充（Sandboxels 内容组织、Bibites 个体神经-感官、OpenFront 哈希回放、DF 拒绝重试/Legends、WorldBox 量化拆解、Aevum 因果锥、Sovereign 契约包、Songs of Syx 道路外交/万人城市、PoliticalWorld 公共 API）；印证（确定性内核与视图分离、事件驱动、数据驱动、像素层 GPU、LLM 只提案）；张力（洗牌 vs 固定顺序、对象化像素 vs 定长单元、每 tick 阶段 vs 事件驱动、万人级 vs 铁律 2、脚本 Mod vs RON 校验、分频近似 vs 观察即提交、哈希验证粒度、存档是否带 Mod 清单），均已给出裁决建议。

## 开放问题与局限

- `Q-WS-01…08`：联机是否采用 lockstep；远区 LOD 取分频近似还是观察即提交；是否允许脚本扩展；个体差异用效用还是神经网；是否复刻 Asset×Library×Trait×Behaviour；像素层是否需要 GPU 后端；是否引入拒绝重试；Bibites 与 Songs of Syx 之间的中间 LOD。
- 局限：未运行任何项目；Bibites/Noita/Songs of Syx 为公开文档级；GitHub 速率限制导致部分 topic 检索未完成；wb-distillation 统计为名称/基类口径；Aevum 性能为自述。
