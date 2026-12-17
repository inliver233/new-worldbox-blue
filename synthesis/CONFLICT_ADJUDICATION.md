# 主进程冲突裁决记录（CONFLICT_ADJUDICATION）

> 记录跨专题/跨文档冲突的裁决：议题、各方最强论据、裁决、适用边界、重访触发条件。来源：`synthesis/CONFLICT_PRESCAN.md`（G01–G22）、`synthesis/blueprint/00-baseline-review.md`（C-01…C-27）、`synthesis/blueprint/INBOX.md`（子进程上报）。最后更新：2026-12-17。

## A-01 每格字节预算与 `state`/`flags` 权威（来源：INBOX theme-03 correction；基线 C-01；blueprint research-worldgen）

- **冲突**：02 章 9 个数组实为 13 B/格；04 章按 12 B 计再加 `state` 得“16 B”，实际 17 B/格，且 02 `flags` 与 04 `state` 重复编码火/冰位；13 章按 16 B/格算内存。
- **裁决**：采用 16 B/格热层权威注册表（与 `research-worldgen-climate-gridphysics.md` 结论一致）：`biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + state u8 + flags u8` 中，以 `state`（位 0–1 火、位 2–3 冰）为火/冰唯一权威，`flags` 移除火/冰位（留给其他派生/临时标志）；`grazed/recover` 移入暖层（按需稀疏/每块侧表）；`shadow` 派生不入热层；删除独立 `river_flow`（由 `flow_dir`+`RiverClass` 表达）；`rsv → state`。总计 16 B/格（1024² = 16 MiB、2048² = 64 MiB）。若后续融合发现 16 B 不含 `grazed/recover` 不够用，则把暖层字段计入暖层预算，不扩热层。
- **适用边界**：蓝图 02/04/13/12/19 章与专题 03/05/12/19；任何新增每格字段必须先改注册表与 `size_of::<CellFields>()` 断言。
- **重访信号**：实测 2048² 下内存/带宽成为瓶颈，或 `state+flags` 位耗尽。

## A-02 元素网格物理的定位：稀疏覆盖层，不做全图落沙（来源：INBOX theme-03 finding）

- **冲突**：是否把 Powder Toy/Sandspiel 式落沙 CA（元素/气压/热/化学）做成主世界每格物理？全图 PA 成本高且与 16 B/格热层冲突。
- **裁决**：主世界不做像素落沙与瓦片级气压。新增第 19 章《元素网格物理》采用**稀疏元素覆盖层**（熔岩/油/酸/毒气/烟/蒸汽/沙泥/灰/冰/魔力腐化等），按区块稀疏分配（4 B/格、仅活跃 32×32 块 = 4 KiB/块；1024² 全活跃最坏 4 MiB，典型 < 0.2 MiB），不占热层预算；火/水仍以 04 章 `Burns`/`water` 为权威；元素层只经 `HeatSources`/`water`/`Burns` 三个受控接口与主世界交互；元素层独立 crate `wb_world::elem` 归属与独立存档分区。GPU 仅做视觉层（水波/粒子/光照），不做权威 CA。
- **适用边界**：02 技术栈 crate 结构、04 章接口小节、19 章、12 章存档分区、13 章性能预算、专题 11。
- **重访信号**：若游戏玩法需要“真正的沙盒物理玩具”模式，可作为独立子模式切换而非污染主世界。

## A-03 尺度换算：速度 → 每 tick 概率（来源：INBOX theme-03 finding）

- **冲突**：1 格 = 4 m、10 tick/s 下“每 tick 移动 1 格”等于 40 m/s；瓦片级 CA 直接每 tick 扩散一格会出现 40 m/s 洪水/火线。
- **裁决**：所有瓦片级 CA/流体/火/植被扩散规则必须用概率门或冷却把速度换算为 `p = v(m/s) / 40`（例：水 2 m/s → 1/20、熔岩 0.5 m/s → 1/80、烟 3 m/s → 1/13）；在 19 章参数表与 04 章规则注释中统一写换算公式；任何“每 tick 扩散一格”写法必须附换算依据。04 章火蔓延概率公式（`p = 0.08·fuel^1.5·wind_f·…`，顺风上限约 0.24/tick ≈ 9.6 m/s）作为范本。
- **适用边界**：04/19 章、05 调度倍速、11 性能、所有新增扩散规则。
- **重访信号**：若 tick 频率或格子物理尺寸变更，重算换算常数。

## 待裁决队列（等待专题完成）

- 架构范式：ECS vs Actor vs 数据驱动 vs OOP（专题 04 / 预扫描 G 组）
- 模拟循环：全量 tick vs 分频/事件驱动 vs 回合/跳跃（专题 05）
- AI 架构：行为树/效用/GOAP/HTN/ThinkTree/LifeEvent（专题 06）
- 确定性：同构建同平台逐字节一致 vs 全定点（专题 12；A-01 已倾向“整数裁决白名单 + 浮点替换表”来自 research-worldgen CONFLICT-02 案 A）
- 联机：锁步确定性 vs 服务端权威状态同步（专题 14 / research-multiplayer-mod-llm 已建议 P0–P1 单机、P2 主机锁步+快照重连）
- LLM 定位：仅叙述层（专题 17 / research-multiplayer-mod-llm 与 DEEP_DIVE_llm_worldsim_patterns）
- Mod/脚本：数据 DSL → 可选 WASM（专题 13 / I-01）
- 寻路：A*/JPS/HPA*/流场/区域图选型（专题 07）
- 世界生成：板块+物理气候 vs 噪声+Voronoi 管线（专题 01/18）
- 性能预算：512²/1024²/2048² tick 预算（专题 11 + prototype-results）
