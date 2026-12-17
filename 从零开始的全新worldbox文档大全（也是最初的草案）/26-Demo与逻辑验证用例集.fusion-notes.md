# 26-Demo 与逻辑验证用例集 · 融合附注（fusion-notes，FN-26）

> 文档性质：`26-Demo与逻辑验证用例集.md` 的外置长表与全量索引；与主文件同版本（v0.1，2026-12-17 R1；2026-12-18 收口登记 21 章落盘用例）。**不新增蓝图正文结论**，只承载大表、样例、锚点抽检与改动清单。
> 依据：`R1_CHAPTER_BRIEFS.md` §2.27；`CONTRACTS-R0.md` v0.3；`SHARED_CONTEXT.md` §9–§12（M-01、M-07、M-08-1、M-08-2、M-09 T-31）；`14-测试与验证策略.md` §1/§4/§5/§8/§9/§10/§11；`16-里程碑路线图.md` §1.4/§2.4/§4/§9；`DEMO_VALIDATION_PLAN.md`；`evidence-ledger.md` v1.2；`prototype-results.md` 与 `prototype-results-{save,weather-elem,ai,economy}.md`；`21-天气灾害与神话神力.fusion-notes.md` §6。

---

## 1. 编号映射全表（26 旧 V1–V6 ↔ 16 V0–V4 ↔ 旧验证门 M0–M6 ↔ 16 里程碑）

### 1.1 剧本/门映射（M-08-1）

| 26 旧 Demo | 旧主题（种子 §2） | 旧验证门（种子 §6） | 16 章 V 门 | 26 场景名（保留） | 16 里程碑 | 对应测试 ID | 说明 |
|---|---|---|---|---|---|---|---|
| 旧 V1 | 网格/CA 原型基准 | 旧 M0（网格/内核骨架） | V0 前置 / V1 冒烟（无独立门） | `v1_grid_ca` | M0、M1 | `T-WG-01/18…26`、`T-ELEM-01…26`、`DA-01/04`、`PF-05` | `[原型通过]` 仅 sim-core（EV-P01…P16） |
| 旧 V2 | 世界生成确定性回放 | 旧 M1（世界生成/确定性回放） | V0/V1 子项 + V4 回放 | `v2_worldgen`、`v2_rehydro`、`climate-season` | M1、M7 | `T-WG-02/03/04/05/11/12/13/14/15`、`DA-04/09` | 生成金值 `gen_golden.json` |
| 旧 V3 | 生物规则/生态演替 smoke | 旧 M2（生态/内容门） | V3（生态/灾害回归） | `v3_eco_smoke`、`--eco-run` | M2、M4、C1 | `CN-01…CN-12`、`T-WG-17/19`、`T-ECO-*`、`T-HZ-02` | C0 内容档 |
| 旧 V4 | 个体一天/一生可追溯 | 旧 M3（垂直切片门） | V0（主）+ V1 | `v4_life_day`、`v4_life_span`、`first-minute`、`first-accident`、`first-year`、`v0_slice` | M3、M9 | `H-01…H-13`、`OE-01…03`、`T01…T14`、`AR-11…14`、`EV-DEMO-01` | V0a（M3 后）/ V0b（M9 后） |
| 旧 V5 | 聚落→经济→国家 1000 年 | 旧 M4（规模/文明门） | V2（主）+ V3 性能 | `ignite_to_realm`、`v5_three_fates`、`longrun` | M6、M8、M9 | `H-14…H-39`、`S-01…S-05`、`T-PF-01…08`、`DA-06`、`FT-16`、`EV-DEMO-03` | 40,000 tick（100 年）；1000 年 400,000 tick 放 nightly/weekly |
| 旧 V6 | 渲染像素/帧率 + 美术验收 | 旧 M5（美术/渲染门） | V4（主）+ V3 性能 | `v6_shots`、`wb_headless bench render` | A1–A3、M9 | `AR-01…AR-20`、`ART-T01…T26`、`R-10` 族、`EV-DEMO-05` | 72 张截图矩阵；render-demo EV-P17…P24 |
| 旧复跑门 M6 | 发布收口 | 旧 M6（发布复跑） | V4（发布前一致性） | `verify.ps1` 全量 | V4 | `FT-01…FT-16`、`DA-10`、`migrate_all_samples`、`verify.ps1` | 全量复跑 + 跨平台 L2 + 许可/AI 披露 |

### 1.2 测试 ID 命名空间速查（owner 14 §1.3 + 各章）

| 前缀 | owner | 范围 | 说明 |
|---|---|---|---|
| `R-01…R-25` | 01 | 25 条 | 01 自有验收族；不重编 |
| `T-WG-01…40` | 03/04/19 | 03 的 01–16 + 03 新增 27–40；04/19 同号引用 | 基础 16 条 + 元素/确定性 18–26 + 生成/编辑新增 27–40 |
| `T-ECO-01…29` | 04 | 29 条 | 气候/生态/火/演替 |
| `T05-01…23` | 05 | 23 条 | 感知/效用/神话 |
| `T01…T30`（06 落地）+ `T31` 保留 | 06 | 30 条 | `T31` 为 06 下一可用号，本章不占用（T-31 保留） |
| `H-01…H-39` | 06/07/08 | 39 条 | 跨 06/07/08 验收用例号（26 种子 §3.4） |
| `L01…L12`、`M07-01…08` | 07 | 12 + 8 | 07 保留 L 族 + MUST |
| `M-08-01…18` | 08 | 18 条 | 08 MUST |
| `P-01…P-24` | 09 | 24 条 | 寻路/空间索引 |
| `R10-*`（14 项）、`ART-T01…T26` | 10/25 | 14 + 26 | 渲染契约/美术 |
| `M-11-01…16` | 11 | 16 条 | UI/图标 MUST |
| `M-12-01…12` + named | 12 | 12 + named | 存档/确定性 MUST |
| `T-PERF-01…32` | 13 | 32 条 | 性能/分频/门禁 |
| `T-14-01…31`、`M-14-01…13` | 14 | 31 + 13 | 元测试 |
| `LS-01…10`、`MUST-15-01…10` | 15 | 10 + 10 | 教训自检 |
| `T-MILE-01…08`、`MUST-16-01…08` | 16 | 8 + 8 | 里程碑自检 |
| `T-REF-01…12` | 17 | 12 条 | 参考资料索引 |
| `T-18-01…10`、`MUST-18-01…10` | 18 | 10 + 10 | 启动提示词骨架 |
| `T-ELEM-01…26`、`M-19-01…15` | 19 | 26 + 15 | 元素物理 |
| `CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`、`T-20-01…12`、`MUST-20-01…12` | 20 | 4+9+13+3+4+3+4+12+12 | 内容数据/门禁 |
| `T-WX-01…08`、`T-HZ-01…20`+A/D/L/P、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（26 登记为 `WX-xx` 族，共 81 条）、`M-21-01…14` | 21 | 8+31+14+14+6+8 = 81 + 14 | 天气/灾害/神力/神话/反馈/性能 |
| `T-HS-01…40`（含 `05b`、`16a–l`）、`M-22-01…22` | 22 | 40 + 22 | 历史/叙事 |
| `MP-T01…T24`、`MOD-T01…T32`、`HK-T01…T12`、`I-NET-1…9`、`I-HOOK-1…3`、`MM-23-01…12` | 23 | 24+32+12+9+3+12 | 联机/Mod（可选） |
| `LLM-T01…T24`、`M-24-01…12` | 24 | 24 + 12 | LLM 叙述层（可选） |
| `ART-T01…T26`、`M25-*`、`FX F1–F9`、`Q1–Q16` | 25 | 26 + 39 + 9 + 16 | 美术素材 |
| `DA-01…20`、`SA-01…14`、`PF-01…17`、`CN-01…14`、`S-01…S-05`+`ST-06…ST-12`、`AR-01…AR-20`、`FT-01…FT-16`、`OE-01…03`、`EV-DEMO-01…06` | 14/26 | 20+14+17+14+12+20+16+3+6 | 26 横切族 |
| `M-26-01…12`、`T-26-01…12` | 26 | 12 + 12 | 本章自检与 MUST |

> 说明：上表为「族级登记」，每族逐条断言以 owner 章「验收与测试」节为准；`EV-DEMO-01…05` 挂 V0–V4、`EV-DEMO-06` 为 R-SA §6.4 六主题聚合（子项 `06a…06f` 待 14/16 会签，O-26-01）。

---

## 2. 用例总索引全量（按族分组）

> 固定字段：ID | 前置 | 操作（命令行/输入）| 期望（断言/事件/指标）| 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状。为控制单表宽度，§2.1–§2.15 对 02–25 章按「族 + 代表条 + 全量 ID」登记（逐条断言回引 owner 章）；§2.11 为 21 章 81 条全量逐行；§2.16–§2.24 为 26 横切族全量逐行。全部 `[未运行]`（除注明 `[原型通过]`/`[原型未迁移]`）。

### 2.1 03 / 04 / 19（世界生成 / 气候生态 / 元素）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| T-WG-01 | 编译期/单测 | `cargo test -p wb_world` | `size_of::<TerrainBase>()==16`、`align==4`、偏移断言；`ChunkHot==16 KiB`；`biome<26` | 正 | — | — | 03 | `cargo test -p wb_world` | `[未运行]` |
| T-WG-02 | 1024²×4 style×种子 {0,111,3271} | `gen --threads 1,8` | `content_hash` 相同；`GenStats` 逐字段相同 | 正 | 0/111/3271 | 单次 | 03 | `wb_headless gen` | `[未运行]` |
| T-WG-03 | 1024² Watershed | `gen --seed 3271` | 金值对比 `gen_golden.json` | 正 | 3271 | 单次 | 03 | `wb_headless gen` | `[未运行]` |
| T-WG-04…16 | 见 03 §11.1 | 见 03 §11.1 | 河流连通/无环、无孤立积水、`flow_dir`/`RiverClass`、生境 26、陆地占比、雨影、堵河、修桥、`rehydro` 溢出、粗格气候、直减率、确定性、`DeathCause`/账本 | 正/反/边界 | 135/136/3271 等 | 见 03 §11.1 | 03/04 | `wb_headless gen/scenario` | `[未运行]` |
| T-WG-17 | 物种账 | `--eco-run` | 人类/动物死亡都走唯一 `kill`；`Ledger` 11 项与 06 八类映射完整 | 正 | 135 | 10,000 | 04/06 | `wb_headless --eco-run` | `[未运行]` |
| T-WG-18 | 元素层确定性 | 打乱块遍历顺序/线程 | `world_hash` 相同；`ElemChunk` 逐字节相同 | 正/反 | 3271 | 500 | 19 | `cargo test -p wb_world` | `[未运行]` |
| T-WG-19 | 水+熔岩、酸+石、火+木 | 反应表 | 元素计数/质量账本守恒 | 正 | 3271 | 单场景 | 19 | `wb_headless scenario elem-water-lava` | `[未运行]` |
| T-WG-20 | 两块山岩夹住的对角 | 火蔓延 | 斜角传播被 `corner_passable` 阻止 | 反 | 3271 | 单场景 | 04 | `cargo test` | `[未运行]` |
| T-WG-21…26 | 见 03 §11.1 / 04 §验收 | 见 owner | 空气场零源稳态、热传导收敛、相变不重复、桥接唯一入口、存档往返、分频注册表 | 正/反/边界 | 3271 等 | 见 owner | 19/04/13 | `cargo test`/`bench` | `[未运行]` |
| T-WG-27…40 | 见 03 §11.1（R1 新增） | 见 03 §11.1 | 编辑接口/`EditLog`/`rehydro` 分帧/地图工具/种子分享等 | 正/反/边界 | 见 03 | 见 03 | 03 | `wb_headless scenario` | `[未运行]` |
| T-ECO-01…29 | 见 04 §验收与测试 | 见 04 §验收与测试 | 气候/火/演替/承载量/栖息地/账本/长跑不变量 29 条 | 正/反/边界 | 135/136/3271 | 见 04 | 04 | `cargo test -p wb_sim`、`--eco-run` | `[未运行]` |
| T-ELEM-01…26 | 见 19 §11.2 | 见 19 §11.2 | 注册表/五阶段/概率换算/反应/热传导/桥接/确定性/存档/超限轮转；正 01–18、反 19–23、边界 24–26 | 正/反/边界 | 3271/135/136/4096/8191/12345/7 | 见 19 | 19 | `cargo test -p wb_world -p wb_data`、`bench-elem-*` | `[未运行]` |

### 2.2 05（生物与神话生物 AI）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| T05-01…13 | 见 05 §8 | 见 05 §8 | 感知/线索/信念/效用/转向/关系表/状态机基础 13 条 | 正/反/边界 | 7/135/3271 | 见 05 | 05 | `cargo test -p wb_sim` | `[未运行]` |
| T05-14 | 同一猎物两次 `kill` | 单测 | 仅一次生效、1 具尸体、`predated +1`、`Meal` 各 1；二次调用返回 `None` | 反 | — | — | 05/06 | `cargo test` | `[未运行]` |
| T05-15 | `Cue::Hazard` 不出现 `Cue::Weather(Tsunami/Volcano)`；`DeathCause::Disaster(HazardKind)` | 单测/静态扫描 | 枚举与映射一致 | 正/反 | — | — | 05/21 | `cargo test` | `[未运行]` |
| T05-16…23 | 见 05 §8 | 见 05 §8 | 神话状态表 RON 校验、效用查表、转向 `DIR8`、LOD、每实体预算等 | 正/反/边界 | 见 05 | 见 05 | 05 | `cargo test`/`validate` | `[未运行]` |

### 2.3 06 / 07 / 08（个体家庭 / 劳动物流 / 文明政权）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| T01…T03 | 06 §8.1 | 单测 | 身份稳定·换职业/上船/读档（ID/gen/birth 不变；扩展组件恢复） | 正 | — | — | 06 | `cargo test -p wb_sim` | `[未运行]` |
| T04 | 80 年家谱 | `longrun --ticks 32000 --genealogy` | `24 + births − deaths == alive`；无孤儿引用；无环 | 正/反 | 135 | 32,000 | 06 | `wb_headless longrun` | `[未运行]` |
| T05…T14 | 06 §8.1 | 见 06 §8.1 | 迁居往返、同名人物、ID 边界、死亡顺序、落货守恒、断代、饱和曲线、迟滞、可解释性、80 年长跑 | 正/反/边界 | 135/3271 | 见 06 | 06 | `cargo test`/`longrun` | `[未运行]` |
| T15…T30 | 06 §8.2 | 见 06 §8.2 | 需求尺度、人生事件概率、冷却/互斥、事件顺序、婚配、继承、成长、死亡级联、情绪、记忆、LOD、火种、有向关系、健康/伤害、`where_`/`Air`、生育与扣粮 | 正/反/边界 | 见 06 | 见 06 | 06 | `cargo test` | `[未运行]` |
| H-01…H-13 | 26 种子 §3.4 | 见主文件 §2.2 | 需求尺度、迟滞、人生事件概率、冷却/互斥、事件顺序、婚配、继承、成长、死亡级联、情绪、记忆、LOD 切换、火种开局 | 正/反/边界 | 135/3271 | 见 06 | 06 | `wb_headless scenario v4_life_day` 等 | `[未运行]` |
| H-14…H-24 | 07 §16 | 见 07 §16 | Job 11 态、前置链、预留互斥、20×20 匹配、抢占冷却、蓝图多格、配方/效率、运输两档、补货/在途、`ops` 窗口、调度预算 | 正/反/边界 | 见 07 | 见 07 | 07 | `cargo test -p wb_sim` | `[未运行]` |
| L01…L12 | 07 §16 | 见 07 §16 | 容量对账、满仓、重复回包、取消工地、工人死亡、撤港、沉没、中途读档、争最后一根木材、四阶段、部件失效、陆车到岸 | 正/反/边界 | 见 07 | 见 07 | 07 | `cargo test` | `[未运行]` |
| H-25…H-39 | 08 §12/§17 | 见 08 | 价格反馈、市场守恒、税收/国库、附庸朝贡、王朝/继承、稳定度、战争分数、围城/占领、文化扩散、宗教、命名、疆域、编年史、宏观 LOD、聚落派生 | 正/反/边界 | 135/136/3271 | 见 08 | 08 | `cargo test`/`scenario` | `[未运行]` |
| M-08-01…18 | 08 §17 | 见 08 §17 | 08 MUST 18 条（经济/政权/战争/领土/面板） | 正/反/边界 | — | — | 08 | `cargo test` | `[未运行]` |
| M07-01…08 | 07 §16 | 见 07 §16 | 07 MUST 8 条 | 正/反/边界 | — | — | 07 | `cargo test` | `[未运行]` |

### 2.4 09（寻路与空间索引）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| P-01…P-24 | 见 09 §10 | `cargo test -p wb_path`；`bench --path-bench` | 空间桶 CSR 对拍、A* 三态、`poll` 分帧、`Unknown≠No`、流场、三类失效源、`KnownGrid`、分区 Portal、PathQueue、影响图不进代价、通行规则、内存 | 正/反/边界 | 7/135/136/3271 | 见 09 | 09 | `cargo test -p wb_path` | `[未运行]` |
| MUST-09-01…15 | 09 §验收 | 见 09 §验收 | 09 MUST 15 条（含 crate 边界、`alloc_per_step.p95==0`、`path_ms_p95 ≤1.0 ms` 峰值上限） | — | — | — | 09 | `cargo test`/`bench` | `[未运行]` |

### 2.5 10 / 11 / 25（渲染 / UI / 美术管线）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| R10-LOD-01、R10-FC-01/02、R10-CACHE-01、R10-BUDGET-01、R10-BEVY-01、R10-WX-01、R10-SHOT-01、R10-SHADOW-01、R10-ANIM-01、R10-PICK-01、R10-AGG-01、R10-WEATHER-01、R10-FX-01…04 | 见 10 §13.1 | 见 10 §13.1 | LOD 单源、帧契约、缓存失效矩阵、纹理预算、Bevy 版本、13 天气视觉、截图缩放避开滞回、影长、取帧、拾取、聚合、天气无状态、特效 9 门禁 | 正/反/边界 | 65537/3271 | 见 10 | 10 | `cargo test -p wb_render`、`make art-check` | `[未运行]` |
| ART-T01…T26 | 见 10 §13.2 / 25 §13.1 | 见 25 §10/§13 | 调色板 64 唯一、图集边界、事件帧、步态、帧数表、图标并集/唯一/24 px/对比度、过渡帧 581、`art` 校验、截图矩阵、tag/时长/锚点/循环/命名、预算、许可、AI 比例、密度、光照、变体、显示时钟 | 正/反/边界 | 135/136/3271/65537 | 见 25 | 25/10 | `make art-check`/`make art`/`pack_atlas --report` | `[未运行]` |
| M-11-01…16 | 见 11 §12.1 | 见 11 §12 | 只读契约、命令通道、面板字段对齐 08、图层总表、撤销、图标注册表、41 神力图标、五道门+三道量化门、字体、六视口、快捷键、可访问性、调试面、LUT 烘焙、图标容量 | 正/反/边界 | — | — | 11 | `cargo test -p wb_app`、`icon_check` | `[未运行]` |
| M25-baseline-01、M25-hd-02、M25-fx-01…04、M25-artgen-01…05、M25-artqa-01…06、M25-normal-01、M25-credits-01、M25-pos-01…05、M25-neg-01…07、M25-edge-01…07、FX F1–F9、Q1–Q16 | 见 25 §13.1–§13.2 | 见 25 | 基线 16 px/格、FX 规范、artgen 幂等/预算/禁词、artqa 硬门、自动法线、台账重建；正 5/反 7/边界 7 | 正/反/边界 | — | — | 25 | `make art-check`/`make art` | `[未运行]` |

### 2.6 12（确定性存档与重放）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| M-12-01…12 | 见 12 §13.1 | 见 12 §13.1 | L1 门禁、无浮点、`stream()`、段 0–22、`world_hash` 覆盖、迁移、读档九步、`ops` 窗口、积分等价门禁、回放 NWRP v1、撤销唯一机制、18C/16C/16D 独立恢复 | 正/反/边界 | 3271/135 | 见 12 | 12 | `wb_headless replay`、`cargo test -p wb_save` | `[未运行]` |
| named：`replay_threads_1_vs_8_same_build`、`replay_batch_1_2_5`、`stepwise_equals_batch`、`save_load_continues`、`hash_quantized_f32_forbidden`、`rng_vectors`、`parts_hash_covers_authoritative`、`narrative_not_in_world_hash`、`migrate_fixtures_vN`、`migrate_all_samples`、`newer_version_rejected`、`content_missing`、`fingerprint_mismatch`、`tamper_detected`、`atomic_write_crash_safe`、`quarantine_on_load_fail`、`ops_window_roundtrip`、`camera_hotchunk_invariance`、`integral_equals_stepwise`、`replay_verify`、`replay_llm_recorded`、`net_two_instance_equal`、`speed_invariance`、`undo_redo_roundtrip`、`undo_branch_prune`、`elem_section_independent_load`、`weather_faith_independent_load` | 见 12 §13.2 | 见 12 | 见 12 §13.2 | 正/反/边界 | — | — | 12 | `cargo test -p wb_save`/`wb_headless replay` | `[未运行]` |

### 2.7 13（性能工程与基准）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| T-PERF-01…32 | 见 13 §13.1 | 见 13 §13.1 | `size_of==16`、内存分项、单步 P95 分档、分频唯一来源、积分等价/观察者/LOD、零分配、路径守卫、渲染单源、报告契约、原型迁移门、无 bincode/FNV-1a、相机不入模拟 | 正/反/边界 | 3271/135/136 | 2,000–20,000 | 13 | `wb_headless bench` | `[未运行]` |
| `bench_*` 微基准 | 13 §8.1/§13.3 | `wb_headless bench …` | `bench_life_event_10k`、`bench_match_20x20`、`bench_price_200x8`、`bench_chronicle_compact`、`bench_lod_roundtrip`、`bench_rule_eval`、`bench_path_queue`、`bench_weather_cover`、`bench_elem_active`、`bench_sched_phase_group` | — | — | — | 13 | `wb_headless bench` | `[未运行]` |
| GATE-01…15 | `〔R0:C-04/GATE-*〕` | 见 13 §13.2 | 15 项硬门禁（见 §3.4） | — | — | — | 13/14 | CI | GATE-01/02/14 已激活；余待激活 |

### 2.8 14 / 15 / 16 / 17 / 18（元测试与文档门禁）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| T-14-01…31 | 见 14 §14.2 | 文档脚本 + `cargo test` | 分层注册、ID 命名空间、`FirstDivergence` schema、三组齐全、物种账一致、`kill` 一次、三处检查、种子冻结、`ScenarioFile` 往返、四产物、回放矩阵、长跑、家谱、观察者、LOD、截图容差、图层/渲染 LOD 不改哈希、故障注入全捕获、混沌可复现、覆盖零缺口、关系三组、GAP 映射、内容评审清单、数值基线、幽灵守卫、demo 绑定、报告字段、数字戳、DoD、原型迁移门、状态标签 lint | 正/反/边界 | — | — | 14 | `cargo test`/脚本 | `[未运行]` |
| M-14-01…13 | 14 §14.1 | 同上 | 14 MUST 13 条 | — | — | — | 14 | 同上 | `[未运行]` |
| LS-01…10、MUST-15-01…10 | 15 §6 | 文档脚本 | 教训编号/字段/反例测试/根因映射/无未验证断言/数字戳/新增条目/里程碑 ID/头+四节/常量表/锚点 | — | — | — | 15 | `scripts/check_lessons.py` | `[未运行]` |
| T-MILE-01…08、MUST-16-01…08 | 16 §9.1 | 文档脚本 + `verify` | 里程碑 ID 唯一、时间数字只引 13、无地精、并行上限归 00、24 卡字段齐、GAP-03 承接、每 M 有可执行命令、预热/预演入验收 | — | — | — | 16 | 脚本 | `[未运行]` |
| T-REF-01…12 | 17 §10 | 脚本 | 43 目标、20 专题/7 分册/7 研究稿/4 扩展、路径存在、外部资料 URL+日期、43 行字段、Top N、不复制长文、许可红线、互引、字数、旧占位清除、FN 登记 | — | — | — | 17 | 脚本 | `[未运行]` |
| T-18-01…10、MUST-18-01…10 | 18 §9 | 脚本 + 人工 | 头 5 字段、旧路径不出现、读文档顺序、纪律 14 条、并行引 00、无未定稿承诺、路径存在、与 00/01/16 不矛盾、字数、汇报格式 | — | — | — | 18 | 脚本 | 文档通过；运行 `[未运行]` |

### 2.9 20（内容数据大全）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| CN-L1-01…04 | RON 文件 | `wb_data --validate` | 解析/Schema、内容规则、错误一次报全带 location/hint | 正/反 | — | — | 20 | `wb_data --validate` | `[未运行]`（原型 `content-schema` 部分 `[原型通过]`） |
| CN-L2-01…09 | 全量内容 | `wb_data --validate --lint` | 引用完整性、关系一致性、规则健康、数值 lint、未读字段、`_lineage` 校验 | 正/反 | — | — | 20 | `wb_data --lint` | `[未运行]` |
| CN-L3-01…13 | 12 条关键规则 | 三组夹具 | 触发/阻止/迟到失败（R-01/02/03/07/11/13/16/19/23/47/74/75） | 正/反/边界 | 135/3271 | 见 20 | 20 | `wb_headless --smoke creature:<id>` | `[未运行]` |
| CN-SMOKE-01…03 | C0 内容 | `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns` | `balance_ok`、桶溢出=0、`closing==census`、无 panic | 正/反 | 135 | 10,000 | 20/04 | `wb_headless --eco-run` | `[未运行]` |
| CN-DA-01…04 | 同内容 | `replay --compare-threads 1,8` | 1T vs 8T `world_hash` 一致；规则求值无 `HashMap` 序/`f32` | 正/反 | 3271 | 2,000 | 20/12 | `wb_headless replay` | `[未运行]` |
| CN-REL-01…03 | 旧档 + 新内容 | `migrate` | 新增/改名/删除物种旧档可读；旧种子生态平衡不变 | 正/反 | 135 | 20,000 | 20/12 | `wb_headless replay` | `[未运行]` |
| CN-PERF-01…04 | 20k 规则集 | `bench --content c2 --species 300 --rules 20000` | `rules_evaluated_per_tick`、`step_ms_p95`、候选漏斗 | 正/边界 | 3271 | 2,000 | 20/13 | `wb_headless bench` | `[未运行]` |
| T-20-01…12 | 20 §11 | 见 20 §11 | 内容/规则/传播/回归/确定性/性能 12 条 | 正/反/边界 | — | — | 20 | `cargo test -p wb_data` | `[未运行]` |

### 2.10 `CN-01…14` ↔ 20 章细项映射

| 26 门级 ID | 20 章执行 ID（owner） | 说明 |
|---|---|---|
| CN-01 | `CN-L1-01`（解析/Schema）、`CN-L1-02`（内容规则） | RON/枚举/范围/`deny_unknown_fields` |
| CN-02 | `CN-L1-01`/`CN-L1-02`；`INV-C01` | `id`/`extends`/`patch`/变体/`stages` |
| CN-03 | `CN-L2-01…09` 中引用完整性条目；`INV-C02` | `diet`/`habitat`/`drops`/`tame`/`loc`/`state_table` |
| CN-04 | `CN-L2-03`/`CN-L2-04`；`INV-C03` | 关系对称/营养级无环 |
| CN-05 | `CN-L2-05`/`CN-L2-06`；`INV-C07` | 规则健康/死规则 |
| CN-06 | `CN-L2-08`/`CN-L2-09` | 数值 lint/本地化键/权重和 |
| CN-07 | `CN-L3-01…13` | 12 条关键规则三组 |
| CN-08 | `CN-SMOKE-01…03` | `eco-run` smoke |
| CN-09 | `CN-L3-*` 规则覆盖（`rule_hits`） | 动物园沙盒 + 元素场 |
| CN-10 | `CN-REL-01…03` | `migration.ron` 回归 |
| CN-11 | `CN-L1-*` 未读字段审计 | `serde_ignored` 思路 |
| CN-12 | `CN-DA-01…04`；`INV-C08` | `data_hash`/`content_hash` 分层 |
| CN-13 | `wb_data --stats --content-tier c2` | 批次门槛（M-01） |
| CN-14 | `R-24`、`CN-PERF-*` | 可扩展性演练与内容档缩放 |

### 2.11 21 章（天气/灾害/神力/神话/反馈/性能）81 条全量登记（`WX-xx` 族；原号保留）

> 来源：`21-天气灾害与神话神力.fusion-notes.md` §6（21 章 owner）；字段：ID | 组 | 构造（输入）| 断言（期望）| 种子/tick | 现状。全部 `[未运行]`；原型 `weather-elem-bench` 结果见 §3.3（EV 待登记，不作阈值）。

| ID | 组 | 构造（输入） | 断言（期望） | 种子/tick | 现状 |
|---|---|---|---|---|---|
| T-WX-01 | 触发 | 1024²，种子 3271，各季各跑 1 年（400 tick） | 每季主天气分布符合 `season_odds`；同种子两次 `world_hash` 相同 | 3271 / 4000 | `[未运行]` |
| T-WX-02 | 阻止 | 雷暴 `storm=200`，`set_weather(manual=true, kind=Clear)` | 无自然雷击/天气体；`WeatherChanged` 不再出现；`epoch` 仅变一次 | 3271 / 400 | `[未运行]` |
| T-WX-03 | 迟到 | 雨 `precip=190` 覆盖燃烧格 | 扑灭概率 ≈`0.5×precip/255`（±20%）；`moist += 40` 当 tick；`FireOut{reason: Rain}` 恰一次 | 135 / 400 | `[未运行]` |
| T-WX-04 | 触发 | 晴 vs 热浪各 1 年对同一草地 | 热浪下 `moist` 低 ≥30；火蔓延概率 ≥1.5×；`veg` 净减少；`fire_mult` 生效 | 136 / 400 | `[未运行]` |
| T-WX-05 | 阻止 | `SnowPack=2`（`flags.SNOW=1`）针叶林点火；随后热浪融雪 | 引燃被阻断；`SnowPack` 融到 0 且 `SNOW=0` 后恢复可点燃 | 3271 / 800 | `[未运行]` |
| T-WX-06 | 一致性 | 一半块活跃、一半休眠 400 tick 对照全精算 | `moist` 差 ≤1、`snow_cover`/`SnowPack` 相等；`world_hash` 与全程精算一致（或记录容差）；无天气覆盖的休眠块不积分天气 | 3271 / 400 | `[未运行]` |
| T-WX-07 | 去镜头 | 同种子同命令，相机分别放地图两端 | 自然雷击落点、天气体坐标、`world_hash` 完全相同 | 3271 / 2000 | `[未运行]` |
| T-WX-08 | 预算 | 1024²、24 天气体、2000 具名、100× | 天气子项 P95 ≤0.13 ms（`[设计估算]`）；2a 常规 ≤0.30/峰值 ≤0.60 ms；`weather_cover_blocked==0` | 3271 / 20000 | `[未运行]`（原型错相 P95 0.135 ms，EV 待登记） |
| T-HZ-01 | 触发 | 1024² 3271；草原 `drought=1`、风 12 m/s，点火 | 顺/侧/逆风到达时间比 ≈1:2.5:6；上坡更快；`Burns` 按 `Cell` 升序 | 3271 / 600 | `[未运行]` |
| T-HZ-02 | 阻止 | 同 T-HZ-01 但先下 `Rain` 或 `SnowPack=2` | 不产生新 `Burns`；已有 `Burns` 40 tick 内熄灭；`FireOut{reason: Rain}` | 3271 / 600 | `[未运行]` |
| T-HZ-03 | 迟到 | 火场熄灭后才落雨 | 只产生 `moist+40`；无重复 `FireOut`、无重复死亡 | 3271 / 800 | `[未运行]` |
| T-HZ-04 | 触发 | 神力火山在旱地，强度 600 | 60 tick 后喷发；舌 2–6；遇水停；400 tick 冷却后 `lava` 空；`ground_mod=1` 格 2 季后更早返绿 | 3271 / 2000 | `[未运行]` |
| T-HZ-05 | 阻止 | 火山选水格/与现有火山过近 | 立即 `Refused(NotOnLand/TooCloseToExisting)`；无 `Hazard`、无 `edit` 副作用 | 3271 / 10 | `[未运行]` |
| T-HZ-06 | 迟到 | 火山喷发中途 `cancel_hazard` 或读档 | `Cooling` 正常完成；`Fact::HazardEnded` 恰一次；无重复 `lava` | 3271 / 1200 | `[未运行]` |
| T-HZ-07 | 触发 | 地震 M=8，半径 70，附近有山与海 | `edit` 批 ≤8192 格/帧（≤4 帧）；陡坡 >0.6 生成 `Landslide/Avalanche` 链；近海生成 `Tsunami` 链；`Cue::Hazard` 下一 tick 被 05 感知 | 3271 / 400 | `[未运行]` |
| T-HZ-08 | 阻止 | 地震选平地、无海、无陡坡 | 只抖动/倒树/伤建筑，无链式灾害；`rehydro` ≤1 次且 ≤2 ms（分帧） | 3271 / 200 | `[未运行]` |
| T-HZ-09 | 触发 | 神力海啸，距岸 60 格 | 60 tick 波前到岸；岸格 `flood_depth(cell)=H`（无 `flags.FLOOD`）；`elev>H` 不受淹；退水后 `flood` 清零；`Chunk.water` 基准不变 | 3271 / 400 | `[未运行]` |
| T-HZ-10 | 阻止 | 海啸在湖/封闭水体内 | 只在湖内传播；无岸上洪水；上溯 0 格 | 135 / 400 | `[未运行]` |
| T-HZ-11 | 触发 | 神力龙卷风，半径 20，寿命 20 s，风 12 m/s | 路径预生成且偏下风；核心 `0.55R` 拔树概率 ±20%；离岛停止；回放逐点相同；`Chain` 子体随父取消 | 3271 / 400 | `[未运行]` |
| T-HZ-12 | 阻止 | 龙卷风选海面/岛外 | `Refused(NotOnLand)`；无 `Hazard` | 3271 / 10 | `[未运行]` |
| T-HZ-13 | 差异 | 陨石落草地 vs 落深海（>50% 水） | 陆地：弹坑深=0.3R、倒树 1.45R、碎屑 >0、有燃烧碎屑；水上：无碎屑、无 `Fire`、不写 `Burns` | 136 / 200 | `[未运行]` |
| T-HZ-14 | 触发/阻止 | 瘟疫神力落聚落 A；A–B 有商路，C 孤立；再封锁商路 | A 每季 `pop` 下降；B 经交付回执若干季后感染；C 不感染；封锁后 B 不再被传 | 3271 / 4000 | `[未运行]` |
| T-HZ-15 | 迟到 | 瘟疫到达前 `heal` A | `cured=true` 当步；A 不再向 B 传播；`Fact::PlagueEndedAt` 一次 | 3271 / 1200 | `[未运行]` |
| T-HZ-16 | 触发 | 蝗灾神力落干旱草原 | 每 4 tick `veg−40`、`grazed+=96`；4 季后 `biome` 退化；进入沙漠 `Waning`；每 8 tick 漂移 1 格 | 3271 / 1600 | `[未运行]` |
| T-HZ-17 | 触发 | 陡坡 `SnowPack=2`，暴风雪结束 | 触发雪崩；`∑elev` 守恒；掩埋个体 `health−20`；沉积 `SnowPack=3`、`SNOW=1` | 3271 / 800 | `[未运行]` |
| T-HZ-18 | 迟到 | 雪崩前用热浪/神力融雪到 `SnowPack=0` | 不触发；无 `Hazard` | 3271 / 400 | `[未运行]` |
| T-HZ-19 | 不变量 | 任意灾害序列 2000 tick | `moist∈[0,255]`；`water` 基准不变（除陨石落水）；`flood/lava/snow_pack/ground_mods` 无越界；`Hazards.len≤32`；账本等式成立（04） | 3271 / 2000 | `[未运行]` |
| T-HZ-20 | 回放 | 同种子 + 同神力脚本（雷/陨石/龙卷/火山/瘟疫）`--threads 1 vs 8` | `world_hash` 相同；`HazardId`/`WeatherId` 序列相同 | 3271 / 4000 | `[未运行]` |
| T-HZ-A1 | 触发/阻止 | 陡坡暴雪后触发 vs 平坡 | 陡坡触发、平坡不触发；`SnowPack≥2` 才触发 | 3271 / 600 | `[未运行]` |
| T-HZ-A2 | 不变量 | 雪崩/滑坡前后全图 `∑elev` | 源−沉积 = 0；`∑elev` 不变（整数） | 3271 / 800 | `[未运行]` |
| T-HZ-A3 | 回放 | 同种子同 `stream` 两次雪崩 | 路径格序列相同；`world_hash` 相同 | 3271 / 800 | `[未运行]` |
| T-HZ-D1 | 触发 | 热浪/干旱 2 季草地 | `biome` 退化、`veg` 达下限（04 迟滞链）；`DroughtAt` 每格一次 | 135 / 800 | `[未运行]` |
| T-HZ-D2 | 触发 | 饥荒中 `abundance` 送达 | 当步退出 `Famine`（08 `FamineState` `Watch(0)`）；`short` 归零 | 136 / 800 | `[未运行]` |
| T-HZ-L1 | 触发 | 蝗群过草地 | `veg` 归零；`biome` 2 季后退化；`Fact::LocustEnded` | 3271 / 1200 | `[未运行]` |
| T-HZ-L2 | 阻止 | 蝗群进入纯沙漠 | `Waning` 结束；不再 `veg−40` | 3271 / 800 | `[未运行]` |
| T-HZ-P1 | 触发 | 商路两端聚落 | 1 年内两端各出现瘟疫（`PlagueRun`） | 3271 / 4000 | `[未运行]` |
| T-HZ-P2 | 阻止 | 关闭商路/封锁后 | 不相邻聚落不感染（邻接距离 >8） | 3271 / 4000 | `[未运行]` |
| T-HZ-P3 | 迟到 | 治愈神力后 | `cured=true` 且不再传播；2 年免疫 | 3271 / 1800 | `[未运行]` |
| T-HZ-P4 | 不变量 | 瘟疫全程 | 聚落人口 ≥ `target_pop/2`；不出现负人口；`DiseaseStat` 与具名 `sick` 一致 | 3271 / 4800 | `[未运行]` |
| T-PW-01 | 触发 | `volcano` 于旱地、`strength=600`（及 41 项各一遍） | `Applied{affected>0, hazard:Some, stale:false}`；`History` 根 +1；`Fact::PowerUsed` 恰一条 | 3271 / 10 | `[未运行]` |
| T-PW-02 | 阻止 | 同命令落水格/非法地形 | `Refused(NotOnLand/…)`；无 `Hazard`、无 `History` 根、`Fact::PowerRefused{reason}` | 3271 / 10 | `[未运行]` |
| T-PW-03 | 预览一致 | 同 tick 先 `preview` 后 `apply` | `affected_est == Receipt.affected`；bbox 与实际 `EditLog` bbox 一致 | 3271 / 10 | `[未运行]` |
| T-PW-04 | 冷却 | 连续两次 `volcano` 同 tick | 第二次 `OnCooldown{until}`；到 `until` 后成功；失败不写 `last_used` | 3271 / 130 | `[未运行]` |
| T-PW-05 | 上限 | 连续生成 33 个 `Hazard`（不同 kind/半径） | 第 33 个 `TooManyHazards`；`Hazards.list.len()==32`；无静默截断 | 3271 / 200 | `[未运行]` |
| T-PW-06 | 撤销（修订） | 施放 `meteor` 待落地后 `Undo(1)` | 命令 `TerrainEdit` 页与仍活跃的 `Hazard`/`ScheduledOp` 回滚；`tick` 不回退；已入 `Ledger` 的死亡不复活；`Fact::PowerUndone` 恰一次 | 3271 / 100 | `[未运行]` |
| T-PW-07 | 撤销边界（修订） | 自然雷击后 `Undo(1)` 到较早玩家根 | 只回滚玩家编辑；自然事实按 12 `on_undo` 清理；不产生第二套撤销；无 `HazardEnded` 重复 | 3271 / 200 | `[未运行]` |
| T-PW-08 | 回放 | 含 10 种神力脚本 `threads 1 vs 8`、`batch 1/2/5` | `world_hash` 相同；首个分歧定位 `diverge tick=… phase=… entity=Hazard(id)/Weather(id) …` | 3271 / 4000 | `[未运行]` |
| T-PW-09 | 边界 | `radius=0`（默认）、`strength=0`（默认）、越界 center、未知 `PowerId`、`params` 超范围 | 越界 `OutOfBounds`；超范围 `InvalidParams`（不静默 clamp）；未知 `PowerId` 加载期拒绝 | 3271 / 10 | `[未运行]` |
| T-PW-10 | 注册表 | 从 `wb_data` 读 `PowerDef` 生成 UI/图标/测试清单 | 每个 `Range` 有 default/min/max/unit；每项有图标（51 项并集）与三组测试；41 必装唯一 | — | `[未运行]` |
| T-PW-11 | 边界 | 预览后世界变更再 `apply` | `Receipt.stale=true`；结果以实际 `resolve` 为准；预览不消耗全局随机 | 3271 / 20 | `[未运行]` |
| T-PW-12 | 成本 | `power_cost_mode=charges/faith/free` | `charges` 耗尽 `NoCharges`；`faith` 不足 `FaithTooLow`；`free` 不扣；`recharge_ticks` 时间轮回充 | 3271 / 800 | `[未运行]` |
| T-PW-13 | 自动奇迹/天谴 | 某信仰 `favor≥60` 且季切；同季再判 | 自动免费 `PowerOp`（`origin=Faith`）、`favor −= 阈值/2`、`last_auto` 记录、同季不重复；`favor < 阈值` 触发 `neglect_curse` | 3271 / 4000 | `[未运行]` |
| T-PW-14 | 取消 | `cancel_hazard` 目标 `Pending/Warning/Active` | 置 `Cancelled`、写 `Fact::HazardCancelled`；不再产生新伤害；已造成伤亡不回滚；`HazardEnded` 不重复 | 3271 / 100 | `[未运行]` |
| T-MY-01 | 触发 | 信仰 A 聚落 1 季内被自然雷击/附近 `lightning` | `Favor[A]` 按 `favored_powers` 上升；`Fact::MiracleWitnessed` 1 条 | 3271 / 400 | `[未运行]` |
| T-MY-02 | 阻止 | 同神力作用于无人/无 shrine 聚落 | 无 Favor 变化；无 `Miracle`；神力本身仍 `Applied` | 3271 / 400 | `[未运行]` |
| T-MY-03 | 触发 | `Favor[A] ≥ 60` 且季切 | 下季在最近圣地发一次免费 `PowerOp`（`origin=Faith{A}`）；`Favor` 减半；同季不重复（`last_auto`） | 3271 / 1200 | `[未运行]` |
| T-MY-04 | 触发 | 连续 6 季无 shrine 无仪式 | `Favor` 降到 40 以下后按 `neglect_curse` 发惩罚 `PowerOp`；`Favor ≥ −100` | 3271 / 4000 | `[未运行]` |
| T-MY-05 | 触发 | 两聚落接触 10 年同工单 | `faith_share` 随 `contact_permille` 变化且仅来自接触事件；`stream` 键取较小 ID；`Converted` 事件可查 | 135 / 4000 | `[未运行]` |
| T-MY-06 | 负例 | 破坏 `cures` 对称或 `parent` 成环 | `validate()` 启动 `panic!` 并列全部错误（V21-01…08） | — | `[未运行]` |
| T-MY-07 | 触发/阻止 | `summon_myth(dragon)` 于悬崖；两次连点；同图第 2 条龙 | 首次 `Applied`、`hunger_start=1843`；200 tick 内 `OnCooldown`；第 2 条被 per-kind 上限拒绝；非悬崖 `Refused` | 3271 / 600 | `[未运行]` |
| T-MY-08 | 触发 | 地震 M=8 震塌遗迹 | 依 `damage_odds` 掷出 `Rubble`；`relic` 落 `Ground(Pile)`；拾取后 `Location::Person`；`Fact::RelicFound` 一次 | 3271 / 400 | `[未运行]` |
| T-MY-09 | 触发 | 祝福 `Contact{200‰, hops=2}` 给 A（家庭 4 人 + 邻居 3 人） | 传播不超 2 跳；每跳每季一次判定；同一次接触仅耗一个随机数；`expires` 后全移除且无残留 | 3271 / 1200 | `[未运行]` |
| T-MY-10 | 触发 | 祝福 `cures` 命中诅咒 | 诅咒 `Modifier` 移除；`Fact::ModifierEnded` 一次；`effective_stat` 恢复 `base`（无反向 apply 残留） | 3271 / 400 | `[未运行]` |
| T-MY-11 | 触发 | `doom_start("ragnarok")` 跑完 4 阶段 3000 tick | 每阶段 `PowerOp` 产生对应 `Hazard`/`Weather`；`Fact::DoomEnded` 恰一次；`world_hash` 与同脚本重放一致 | 3271 / 3000 | `[未运行]` |
| T-MY-12 | 阻止 | 末日进行中 `Undo` 到启动前；二次 `doom_start` | `Refused(NotAllowedInState)`；`DoomRun` 仍在；世界未回滚 | 3271 / 300 | `[未运行]` |
| T-MY-13 | 回放 | 含 `Favor` 自动奇迹的 4000 tick 世界 `threads 1 vs 8` | `world_hash` 相同；`last_auto`/`last_used` 入档一致 | 3271 / 4000 | `[未运行]` |
| T-MY-14 | 边界 | 满足 `counterplay` 且 `world_rule.prophecy_counterplay=true` | `DoomAverted` 一次；后续阶段不再调度；`DoomRun.cancelled=true` 入档 | 3271 / 1600 | `[未运行]` |
| T-CV-01 | 触发 | 火山毁掉聚落 60% 建筑 | 1 季内出现 `InTransit` 家庭；到达后库存与人口守恒（总人口不变，除死亡）；`audit_presence` 通过 | 3271 / 1200 | `[未运行]` |
| T-CV-02 | 阻止 | 无可用目的地（`at_war`/`famine`） | `Homeless` 营地被创建且不计入「已定居」统计；总人口守恒 | 3271 / 1200 | `[未运行]` |
| T-CV-03 | 触发 | 出发聚落处于瘟疫，难民抵达 | 目的地按 `distant_infectivity×base_spread_prob=0.04` 被感染（与 21 §3.9 联动） | 3271 / 2400 | `[未运行]` |
| T-CV-04 | 触发 | 饥荒持续 ≥4 季 vs 对照 | 宣战/袭击计数显著高于对照（种子组对照）；`aggression +15`、`raiders×1.5` | 135/136/3271 / 8000 | `[未运行]` |
| T-CV-05 | 触发 | `abundance` 送达饥荒聚落 | 当步 `Famine → Watch(0)`（08 既有断言一致）；`favor +8` | 136 / 800 | `[未运行]` |
| T-CV-06 | 闭环 | 灾后无救济聚落 3 年 | 出现战争或迁徙（`Fact` 可查因果链）；`hazard-run` 指标输出 | 3271 / 12000 | `[未运行]` |
| T-PF-01 | 性能 | 1024²、2000 具名 + 20000 统计群体、24 天气体、8 活跃灾害、100×、20000 tick | 2a P95 ≤0.30（常规）/≤0.60（峰值）；整步 P95 ≤4.00 ms；`weather_cover_blocked==0`；`hazard_budget_exceeded==0` | 3271 / 20000 | `[未运行]` |
| T-PF-02 | 确定性 | 同 T-PF-01 `--threads 1 vs 8` | `world_hash` 相同；`WeatherCell`/`Hazard` 顺序相同 | 3271 / 20000 | `[未运行]` |
| T-PF-03 | 确定性 | `--batch 1,2,5` 同命令脚本 | 三者 `world_hash` 相同（12 D2） | 3271 / 4000 | `[未运行]` |
| T-PF-04 | 不改模拟 | 相机移动/缩放/暂停 100 次 | `world_hash` 不变（D9/D10） | 3271 / 2000 | `[未运行]` |
| T-PF-05 | 不改模拟 | 改渲染缓存、清 `fx` 队列、重建 `WeatherView` | `world_hash` 不变（派生/视图不进哈希） | 3271 / 2000 | `[未运行]` |
| T-PF-06 | 存档 | 读档→再跑 1000 tick vs 不读档连续跑 | `world_hash` 相同；`Hazards`/`WeatherCell`/`flood` 索引重建正确 | 3271 / 2000 | `[未运行]` |
| T-PF-07 | 边界 | 超上限（33 个灾害 / 25 个天气体） | `Refused(TooManyHazards)` 原因正确；无静默截断；`Fact::PowerRefused` 有记录 | 3271 / 400 | `[未运行]` |
| T-PF-08 | 存档 | 仅读入 16C/16D 子区重建天气/灾害/信仰 | 与原世界 `world_hash` 一致；`weather_faith_independent_load` 通过 | 3271 / 0 | `[未运行]` |

> 计数：天气 8（T-WX-01…08）+ 灾害 31（T-HZ-01…20 + A1–A3 + D1–D2 + L1–L2 + P1–P4）+ 神力 14（T-PW-01…14）+ 神话 14（T-MY-01…14）+ 反馈 6（T-CV-01…06）+ 性能/确定性/存档 8（T-PF-01…08）= **81 条**；21 章 `M-21-01…14` 的 MUST ↔ 测试 ID 对照见主文件 §3.3 与 21 §验收与测试。全部 `[未运行]`。

### 2.12 22（宏观历史与涌现叙事）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| T-HS-01…10 | 见 22 §11 | 见 22 §11 | 账本提交单调/瞬态排除/`EventCategory` 32 类；因果 DAG；`schedule_event` SCH-01…07；编年史晋升/append-only/十年裁剪/查询等价/索引重建 | 正/反/边界 | 3271 | 见 22 | 22 | `cargo test`/`scenario` | `[未运行]` |
| T-HS-11…20 | 见 22 §11 | 见 22 §11 | 观察者 1 跳投影/决策层隔离；`importance`/`salience_q12`；Sifting 只读/12 模式正反边界/去重/引用/增量；Genesis 校验重试 | 正/反/边界 | 3271 | 见 22 | 22 | `cargo test` | `[未运行]` |
| T-HS-21…30 | 见 22 §11 | 见 22 §11 | 命名/历法/时代；段 14 往返；`world_hash` 覆盖；确定性；迁移；`BUD-EVT` 性能；`bench_chronicle_compact`；S0–S4 全量 | 正/反/边界 | 3271 | 40,000 | 22 | `wb_headless scenario ignite_to_realm` | `[未运行]` |
| T-HS-31…40 | 见 22 §11 | 见 22 §11 | 10 年冒烟；观察者一致性；账本有界；模板/导出；多因多角；事件集合；回放 + `--llm-replay`；`world_hash` 排除 Narrative；`BUD-EVT` | 正/反/边界 | 3271 | 4,000 | 22 | `wb_headless replay` | `[未运行]` |

### 2.13 23（联机与 Mod，可选、非 MUST）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| MP-T01…T24 | 见 23 §8 | `wb_headless net-loopback` | 命令模型/失步诊断/重连 cut-over/时间控制/版本哈希（`MM-23-01…05/11`） | 正/反/边界 | 3271 | 见 23 | 23 | `wb_headless net-loopback` | `[未运行]` |
| MOD-T01…T32 | 见 23 §8 | `wb_headless --validate-mods` | overlay 五阶段/补丁/依赖求解/事务启用/热重载/`mod_data`（`MM-23-06…08`） | 正/反/边界 | — | — | 23 | `wb_headless --validate-mods` | `[未运行]` |
| HK-T01…T12 | 见 23 §8 | 钩子注入 | H01–H19 钩子、只读视图、命令出箱、沙箱、异常隔离（`MM-23-09`） | 正/反/边界 | — | — | 23 | `cargo test -p wb_mod` | `[未运行]` |
| I-NET-1…9、I-HOOK-1…3 | 23 §8 | 不变量 | 网络/钩子不变量（23 §8） | 正/反 | — | — | 23 | `cargo test` | `[未运行]` |

### 2.14 24（LLM 叙述层，可选、非 MUST）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| LLM-T01…T24 | 见 24 §9/§13 | `wb_headless narrative-dry-run`、`--llm-replay` | 默认关闭/三层分离/无写权/提案裁决落档/候选集 ≤20/双 System/录制回放/test_mode/超时/并发/预算熔断/读档不重调/schemaVersion/`NarrativeCmd` 白名单 | 正/反/边界 | 3271 | 见 24 | 24 | `wb_headless --llm-replay` | `[未运行]` |
| M-24-01…12 | 24 §13.1 | 见 24 §13.1 | 24 MUST 12 条（启用叙述层时） | 正/反/边界 | — | — | 24 | 同上 | `[未运行]` |

### 2.15 01（需求验收族 `R-01…R-25`）

| ID | 名称 | 覆盖 MUST | 自动化命令（建议） | 现状 |
|---|---|---|---|---|
| R-01 | 世界生成三档确定性 | W1 | `wb_headless gen` | `[未运行]` |
| R-02 | 生境覆盖与过渡 | W2、W3 | `wb_headless gen` + `biomes.ron` 检查 | `[未运行]` |
| R-03 | 火种开局约束 | P1 | `wb_headless scenario v0_slice` | `[未运行]` |
| R-04 | 模式、人数面板与抽象人口 | P2、P4、P5 | `wb_headless scenario` + 面板断言 | `[未运行]` |
| R-05 | 需求与真实消耗 | H1 | `wb_headless scenario v4_life_day` | `[未运行]` |
| R-06 | 感知隔离 | H2 | `wb_headless scenario`（隔山） | `[未运行]` |
| R-07 | 可解释与观察器 | H3、U2 | `wb_headless scenario first-accident` | `[未运行]` |
| R-08 | 动作表现与动画对齐 | H4 | `cargo test -p wb_render` + `AR-04/AR-15` | `[未运行]` |
| R-09 | 劳动真实与守恒 | H5、C2 | `wb_headless --eco-run` + `FT-01` | `[未运行]` |
| R-10 | 家庭生命周期与档案 | H6、P3 | `wb_headless longrun --ticks 32000 --genealogy` | `[未运行]` |
| R-11 | 避险行为三组测试 | H7 | `wb_headless scenario`（灾害三组） | `[未运行]` |
| R-12 | 文明链 | C1、C3、C5、C6、C7、X4 | `wb_headless scenario ignite_to_realm` | `[未运行]` |
| R-13 | 贸易与市场/财政 | C4、X5 | `wb_headless scenario` + 31 组满仓 | `[未运行]` |
| R-14 | 生态账本与恢复 | E1、E2、E3、E4、E6 | `wb_headless --eco-run --seed 135 --size 512 --ticks 10000 --no-towns` | `[未运行]` |
| R-15 | 天气系统 | E7 | `wb_headless scenario weather_year` | `[未运行]` |
| R-16 | 神话生物与扩容 | E5、X3 | `wb_headless --smoke myth:<id>` | `[未运行]` |
| R-17 | 神力合同 | PW1–PW6 | `wb_headless scenario`（逐 PowerId preview/apply） | `[未运行]` |
| R-18 | UI/面板/图层/响应式 | W6、U1、U3、U4、U6、U7 | `wb_app --screenshot-script` + 六视口 | `[未运行]` |
| R-19 | 存档与运行/确定性 | S1–S6 | `wb_headless replay` + `FT-07/08/15` + `DA-01…05` | `[未运行]` |
| R-20 | 性能分档与 HUD 实测倍率 | U5、§3 | `wb_headless bench --profile all --content C0|C1|C2` | `[未运行]` |
| R-21 | 内容规模与批次门禁 | X1、X2 | `wb_headless validate-content --content C0|C1|C2` | `[未运行]` |
| R-22 | 画面标杆与素材验收 | W4、W5、X6 | `make art-check` + 72 截图 | `[未运行]` |
| R-23 | demo 剧本与三轮验证门 | X7、§8 | `wb_headless scenario` V0–V4 | `[未运行]` |
| R-24 | 内容可扩展性演练 | §7.2 | 新增 1 物种/1 规则/1 建筑演练 | `[未运行]` |
| R-25 | 联机/Mod/LLM 可选回归 | X8（非 MUST） | `net-loopback` / overlay 样例 / `--no-llm` / `--llm-replay` | `[未运行]` |

<!-- FN-P3 -->
