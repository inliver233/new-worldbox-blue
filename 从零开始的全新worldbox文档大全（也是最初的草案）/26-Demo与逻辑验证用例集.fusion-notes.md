# 26-Demo 与逻辑验证用例集 · 融合附注（fusion-notes，FN-26）

> 文档性质：`26-Demo与逻辑验证用例集.md` 的外置长表与全量索引；与主文件同版本（v0.1，2026-12-17 R1；2026-12-18 收口登记 21 章落盘用例；2026-12-18 R2 早期修订：V-31/V-33/X-35/X-36/X-41/X-43/X-44/V-34/N-24）。**不新增蓝图正文结论**，只承载大表、样例、锚点抽检与改动清单。
> 依据：`R1_CHAPTER_BRIEFS.md` §2.27；`CONTRACTS-R0.md` v0.3.1；`SHARED_CONTEXT.md` §9–§14（M-01、M-07、M-08-1、M-08-2、M-09 T-31、M-10、M-11）；`14-测试与验证策略.md` §1/§4/§5/§8/§9/§10/§11；`16-里程碑路线图.md` §1.4/§2.4/§4/§9；`DEMO_VALIDATION_PLAN.md`；`evidence-ledger.md` v1.2；`prototype-results.md` 与 `prototype-results-{save,weather-elem,ai,economy,worldgen,render-ext,lod,net,ecosystem,multiscale}.md`、`prototype/artqa-pipeline/`、`prototype/ecosystem-bench/`；`21-天气灾害与神话神力.fusion-notes.md` §6。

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
| 旧 V6 | 渲染像素/帧率 + 美术验收 | 旧 M5（美术/渲染门） | V4（主）+ V3 性能 | `v6_shots`、`wb_headless bench render` | A1–A3、M9 | `AR-01…AR-20`、`ART-T01…T27`、`R-10` 族、`EV-DEMO-05` | 72 张截图矩阵；render-demo EV-P17…P24 |
| 旧复跑门 M6 | 发布收口 | 旧 M6（发布复跑） | V4（发布前一致性） | `verify.ps1` 全量 | V4 | `FT-01…FT-16`、`DA-10`、`migrate_all_samples`、`verify.ps1` | 全量复跑 + 跨平台 L2 + 许可/AI 披露 |

### 1.2 测试 ID 命名空间速查（owner 14 §1.3 + 各章）

| 前缀 | owner | 范围 | 说明 |
|---|---|---|---|
| `R-01…R-25` | 01 | 25 条 | 01 自有验收族；不重编 |
| `T-WG-01…40` | 03/04/19 | 03 的 01–16 + 03 新增 27–40；04/19 同号引用 | 基础 16 条 + 元素/确定性 18–26 + 生成/编辑新增 27–40 |
| `T-ECO-01…29` | 04 | 29 条 | 气候/生态/火/演替 |
| `T05-01…23` | 05 | 23 条 | 感知/效用/神话 |
| `CR-01…CR-22` | 04/05/20（来源 R-CR §8.1） | 22 条研究建议号 | **非测试 ID**（14 T-14-02）；规则/关系执行用例归 20 章 `CN-L3-*`/`T-20-*` 与规则样例 `R-01…R-24` |
| `T01…T30`（06 落地）+ `T31` 保留 | 06 | 30 条 | `T31` 为 06 下一可用号，本章不占用（T-31 保留） |
| `H-01…H-39` | 06/07/08 | 39 条 | 跨 06/07/08 验收用例号（26 种子 §3.4） |
| `L01…L12`、`M07-01…08` | 07 | 12 + 8 | 07 保留 L 族 + MUST |
| `M-08-01…18` | 08 | 18 条 | 08 MUST |
| `P-01…P-27` | 09 | 27 条 | 寻路/空间索引（`P-25…P-27` 为 09 新增：多 job 交错与 `SparseJob`、覆盖层回归与阈值、固定工作量队列确定性） |
| `R10-*`（14 项）、`ART-T01…T27` | 10/25 | 14 + 26 | 渲染契约/美术 |
| `M-11-01…16` | 11 | 16 条 | UI/图标 MUST |
| `M-12-01…12` + named | 12 | 12 + named | 存档/确定性 MUST |
| `T-PERF-01…32` | 13 | 32 条 | 性能/分频/门禁 |
| `T-14-01…31`、`M-14-01…13` | 14 | 31 + 13 | 元测试 |
| `LS-01…10`、`MUST-15-01…10` | 15 | 10 + 10 | 教训自检 |
| `T-MILE-01…09`、`MUST-16-01…09` | 16 | 9 + 9 | 里程碑自检（`T-MILE-09`/`MUST-16-09` = 确定性命名与哈希节奏，16 新增） |
| `T-REF-01…12` | 17 | 12 条 | 参考资料索引 |
| `T-18-01…10`、`MUST-18-01…10` | 18 | 10 + 10 | 启动提示词骨架 |
| `T-ELEM-01…26`、`M-19-01…15` | 19 | 26 + 15 | 元素物理 |
| `CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`、`T-20-01…12`、`MUST-20-01…12` | 20 | 4+9+13+3+4+3+4+12+12 | 内容数据/门禁 |
| `T-WX-01…08`、`T-HZ-01…20`+A/D/L/P、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（26 登记为 `WX-xx` 族，共 81 条）、`M-21-01…14` | 21 | 8+31+14+14+6+8 = 81 + 14 | 天气/灾害/神力/神话/反馈/性能 |
| `T-HS-01…40`（含 `05b`、`16a–l`）、`M-22-01…22` | 22 | 40 + 22 | 历史/叙事 |
| `MP-T01…T24`、`MOD-T01…T32`、`HK-T01…T12`、`I-NET-1…9`、`I-HOOK-1…3`、`MM-23-01…12` | 23 | 24+32+12+9+3+12 | 联机/Mod（可选） |
| `LLM-T01…T24`、`M-24-01…12` | 24 | 24 + 12 | LLM 叙述层（可选） |
| `ART-T01…T27`、`M25-*`、`FX F1–F9`、`Q1–Q17` | 25 | 26 + 39 + 9 + 16 | 美术素材 |
| `DA-01…28`（`DA-16…DA-20` 为 26 新增横切族，14 §1.3 命名空间待同步；`DA-21…DA-28` 为 I-04/I-06 回填扩展）、`SA-01…14`、`PF-01…17`、`CN-01…14`、`S-01…S-05`+`ST-06…ST-12`、`AR-01…23`（`AR-21…AR-23` 为回填扩展）、`FT-01…FT-16`、`OE-01…03`、`EV-DEMO-01…06` | 14/26 | 28+14+17+14+12+23+16+3+6 | 26 横切族 |
| `M-26-01…12`、`T-26-01…12` | 26 | 12 + 12 | 本章自检与 MUST |

> 说明：上表为「族级登记」，每族逐条断言以 owner 章「验收与测试」节为准；`EV-DEMO-01…05` = V0–V4、`EV-DEMO-06` = R-SA §6.4 六主题聚合（子项 `06a` 狼追鹿/人避险、`06b` 采集→入仓、`06c` 断桥绕行、`06d` 龙掠城、`06e` 三火种十年、`06f` 内容量产抽检），以 26 章为统一口径（R2 早期修订；O-26-01 已裁）。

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
| T-WG-17 | 物种账 | `--eco-run` | 人类/动物死亡都走唯一 `kill`；`Ledger` 13 列恒等式与 06 八类 `DeathCause` 映射完整 | 正 | 135 | 10,000 | 04/06 | `wb_headless --eco-run` | `[未运行]` |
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
| P-01…P-27 | 见 09 §10 | `cargo test -p wb_path`；`bench --path-bench` | 空间桶 CSR 对拍、A* 三态、`poll` 分帧、`Unknown≠No`、流场、三类失效源、`KnownGrid`、分区 Portal、PathQueue、影响图不进代价、通行规则、内存；`P-25…P-27`（09 新增）：多 job 交错与 `SparseJob`、覆盖层回归与阈值、固定工作量队列确定性 | 正/反/边界 | 7/135/136/3271 | 见 09 | 09 | `cargo test -p wb_path` | `[未运行]` |
| MUST-09-01…15 | 09 §验收 | 见 09 §验收 | 09 MUST 15 条（含 crate 边界、`alloc_per_step.p95==0`、`path_ms_p95 ≤1.0 ms` 峰值上限） | — | — | — | 09 | `cargo test`/`bench` | `[未运行]` |

### 2.5 10 / 11 / 25（渲染 / UI / 美术管线）

| ID | 前置 | 操作 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| R10-LOD-01、R10-FC-01/02、R10-CACHE-01、R10-BUDGET-01、R10-BEVY-01、R10-WX-01、R10-SHOT-01、R10-SHADOW-01、R10-ANIM-01、R10-PICK-01、R10-AGG-01、R10-WEATHER-01、R10-FX-01…04 | 见 10 §13.1 | 见 10 §13.1 | LOD 单源、帧契约、缓存失效矩阵、纹理预算、Bevy 版本、13 天气视觉、截图缩放与固定 LOD 档（`set_lod_tier`）、影长、取帧、拾取、聚合、天气无状态、特效 9 门禁 | 正/反/边界 | 65537/3271 | 见 10 | 10 | `cargo test -p wb_render`、`make art-check` | `[未运行]` |
| ART-T01…T27 | 见 10 §13.2 / 25 §13.1 | 见 25 §10/§13 | 调色板 64 唯一、图集边界、事件帧、步态、帧数表、图标并集/唯一/24 px/对比度、过渡帧 581、`art` 校验、截图矩阵、tag/时长/锚点/循环/命名、预算、许可、AI 比例、密度、光照、变体、显示时钟 | 正/反/边界 | 135/136/3271/65537 | 见 25 | 25/10 | `make art-check`/`make art`/`pack_atlas --report` | `[未运行]` |
| M-11-01…16 | 见 11 §12.1 | 见 11 §12 | 只读契约、命令通道、面板字段对齐 08、图层总表、撤销、图标注册表、41 神力图标、五道门+三道量化门、字体、六视口、快捷键、可访问性、调试面、LUT 烘焙、图标容量 | 正/反/边界 | — | — | 11 | `cargo test -p wb_app`、`icon_check` | `[未运行]` |
| M25-baseline-01、M25-hd-02、M25-fx-01…04、M25-artgen-01…05、M25-artqa-01…06、M25-normal-01、M25-credits-01、M25-pos-01…05、M25-neg-01…07、M25-edge-01…07、FX F1–F9、Q1–Q17 | 见 25 §13.1–§13.2 | 见 25 | 基线 16 px/格、FX 规范、artgen 幂等/预算/禁词、artqa 硬门、自动法线、台账重建；正 5/反 7/边界 7 | 正/反/边界 | — | — | 25 | `make art-check`/`make art` | `[未运行]` |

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
| T-MILE-01…09、MUST-16-01…09 | 16 §9.1 | 文档脚本 + `verify` | 里程碑 ID 唯一、时间数字只引 13、无地精、并行上限归 00、24 卡字段齐、GAP-03 承接、每 M 有可执行命令、预热/预演入验收、确定性命名与哈希节奏（`T-MILE-09` = `MUST-16-09`：统一 `DetL1–L3`；50 tick 用 `StateHash`、`world_hash` 低频 400 tick/命令驱动；DetL2 生成金值双平台对齐） | — | — | — | 16 | 脚本 | `[未运行]` |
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
| T-WX-08 | 预算 | 1024²、24 天气体、2000 具名、100× | 天气子项 P95 ≤0.13 ms（`[设计估算]`）；2a 常规 ≤0.30/峰值 ≤0.60 ms；`weather_cover_blocked==0` | 3271 / 20000 | `[未运行]`（原型 `weather-elem-bench` `[EV-P 待分配: weather-elem-bench]`，不引数） |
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

### 2.16 DA — 确定性用例（`DA-01…DA-28`；owner 14/12；`DA-21…DA-28` 为 I-04/I-06 回填扩展）

| ID | 前置 | 操作（命令行/输入） | 期望（断言/事件/指标） | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| DA-01 | 同进程两 `World` 同种子 | `wb_headless replay --dual` / `cargo test --test determinism` | 每 tick checksum/`StateHash` 相同；首个不同 tick/阶段/实体输出 `FirstDivergence` | 正/反 | 3271 | 2,000 | 14/12 | `wb_headless replay --dual` | `[未运行]` |
| DA-02 | 8 阶段每阶段后 | `replay --stage-checksum` | 阶段 checksum 可复现；首分歧定位到阶段 | 正/反 | 3271 | 2,000 | 12/14 | `wb_headless replay` | `[未运行]` |
| DA-03 | 同命令跑两次（两进程） | `wb_headless replay --verify` ×2 | `save_hash` 相同 | 正 | 3271 | 2,000 | 12 | `wb_headless replay` | `[未运行]` |
| DA-04 | 线程数 1 vs 8 | `replay --seed 3271 --ticks 2000 --compare-threads 1,8` | 存档/`world_hash` 相同 | 正/反 | 3271 | 2,000 | 14/02 | `wb_headless replay` | `[未运行]` |
| DA-05 | 分批 1/2/5 | `replay --seed 135 --ticks 2000 --compare-batch 1,2,5` | 三者哈希相同 | 正/反 | 135 | 2,000 | 14/12 | `wb_headless replay` | `[未运行]` |
| DA-06 | S1/S2/S3/S4 各存档 | 存档→读档→再跑 400 tick vs 连续跑 | `world_hash` 逐字节一致；`ops` 窗口/预留/编年史/prominence/市场入档或可重建 | 正/反 | 3271/135 | 400 | 12/08 | `wb_headless replay --resume` | `[未运行]` |
| DA-07 | 先激活 A 再 B vs 先 B 再 A | `scenario lod_order` | 终态哈希相同 | 正/反 | 3271 | 2,000 | 13/14 | `wb_headless scenario` | `[未运行]` |
| DA-08 | 一直观察 vs 从未观察 | `observer_consistency_100t`（及 20,000 tick 版） | 摘要一致（误差界内）；观察不消耗模拟随机；相机移动不改 `world_hash` | 正/反 | 3271 | 100 / 20,000 | 13/14 | `wb_headless bench` | `[未运行]` |
| DA-09 | 内容表改一字段后读旧档 | `wb_headless replay --verify` | 拒绝或走迁移；同 `data_hash` 才比较（`content_mismatch_rejected`） | 反 | — | — | 12 | `wb_headless replay` | `[未运行]` |
| DA-10 | Windows/Linux 同种子 | 跨平台 nightly `replay --compare-platform` | 逻辑一致并记录差异；达标后 `state_hash` 相同（L2） | 正/边界 | 3271 | 2,000 | 12/14 | CI nightly | `[未运行]` |
| DA-11 | 全图精算 vs 默认热块 + 正常镜头移动 | `replay --integrate-check` | 检查点 `world_hash` 相等；**不通过则 `INTEGRATE` 保持默认关、fallback=`DeferredSettlement`**；误差界只作观测（D-02r） | 正/反 | 3271 | 1,000 | 13/12/04 | `wb_headless replay` | `[未运行]` |
| DA-12 | 意图逆序/槽位交换 | 构造 D3/D4 | 哈希不变；槽位复用旧句柄失效 | 正/反 | 3271 | 1,000 | 12 | `cargo test` | `[未运行]` |
| DA-13 | 逐步回调 = 成批 | `--step-callback` vs 成批 | 相同 | 正 | 3271 | 1,000 | 12/14 | `wb_headless replay` | `[未运行]` |
| DA-14 | 翻转字节/截断/伪造长度 | `fault --inject tamper_save` | 读档失败并指出偏移；原档不被覆盖；进程不 panic | 反 | — | — | 12 | `wb_headless fault` | `[未运行]` |
| DA-15 | D8 短动作 | 存档/读档 | 短动作不丢 | 正/边界 | 3271 | 100 | 12 | `cargo test` | `[未运行]` |
| DA-16 | M-08-2 哈希节奏 | `bench`/`replay` 记录 `HashCadence` | `StateHash` 轻量增量每 tick/阶段可用（周期 50 tick，`SYS-0086`）；全图 `world_hash` 默认每 400 tick 或命令/存档/检查点驱动；**每 50 tick 不做全图 `world_hash`**；`HashCadence` 可配并进报告 | 正/反/边界 | 3271 | 400 | 12/14/26 | `wb_headless bench`/`replay` | `[未运行]`（原型 `save-bench` 全图 `world_hash` 成本高，`[EV-P 待分配: save-bench]`，`[原型未迁移]`，不引数） |
| DA-17 | 速度 1/10/100、暂停 | `bench --speed 10|100 --wallclock 60` | `world_hash` 不变（D10）；`speed_achieved = committed/due`；`backlog_ticks` 可见 | 正/反 | 3271 | 2,000 | 12/13 | `wb_headless bench` | `[未运行]` |
| DA-18 | 相机移动/缩放/活跃块切换 | 相机置地图两端 | `world_hash` 不变（D9）；模拟 LOD 只由持久状态决定 | 正/反 | 3271 | 2,000 | 12/13/21 | `wb_headless scenario` | `[未运行]` |
| DA-19 | 篡改回放一条命令 | `replay --verify --diff` | 首个不匹配即停；12 §10.3 `.wbd` 取证包（`meta.json` 的 `tick/phase/part/entity/a_hash/b_hash` + `a.state`/`b.state` + `hash_reports.jsonl`；字段级差异见 `hash_reports`/`diff` 工具输出） | 反 | 3271 | 2,000 | 12 | `wb_headless replay --diff` | `[未运行]` |
| DA-20 | 启用 LLM 叙述层（可选） | `wb_headless replay --llm-replay strict` | `world_hash` 与 `NarrativeLog` 哈希一致（D11 `replay_llm_recorded`）；非 MUST | 正/反 | 3271 | 1,000 | 24/12 | `wb_headless --llm-replay` | `[未运行]` |
| DA-21 | 多尺度/缩放一致性（I-04 回填） | 连续缩放 + 全景切换 100 次（`zoom_ladder_worldhash_invariance`） | `StateHash`@50 / `world_hash`@400 不变；缩放不进逻辑 | 正/反 | 3271 | 2,000 | 10/11/13/14 | `wb_headless replay` | `[未运行]` |
| DA-22 | 摘要金字塔等价（I-04 回填） | `summary_pyramid_equals_full_recompute` | 摘要开/关哈希相同；`SummaryPyramid` 不入档/不入 `world_hash` | 正/反 | 3271 | 1,000 | 13/14 | `wb_headless replay` | `[未运行]` |
| DA-23 | 概览陈旧界（I-04 回填） | `overview_staleness_bound` | 脏块 ≤40 tick 刷新；概览只读派生缓存 | 正/边界 | 3271 | 400 | 10/13 | `wb_headless replay` | `[未运行]` |
| DA-24 | 概览符号确定性（I-04 回填） | `overview_symbols_deterministic` | ≤350 实例（聚落/政体 ≤256 + 事件钉 ≤64 + 选中/焦点 ≤32）；未发现区不泄露 | 正/反 | 3271 | 1,000 | 10/11/14 | `wb_headless replay` | `[未运行]` |
| DA-25 | 时间轴 scrub 一致（I-06 回填） | 时间轴 scrub 到 tick | 与 `wb_headless replay --to tick` 一致；`cursor_tick` 仅 UI 会话状态、不入档/不进 `world_hash`/不进命令日志 | 正/反 | 3271 | 2,000 | 11/12/14 | `wb_headless replay --to`、`wb_app` | `[未运行]` |
| DA-26 | 时间轴只读（I-06 回填） | 回放观看/拖动后退出 | 原档字节不变；不改原存档；松手重放至精确 tick 并 `StateHash`@50/`world_hash`@400 校验 | 正/反 | 3271 | 2,000 | 11/12 | `wb_app` | `[未运行]` |
| DA-27 | 时间轴分歧定位（I-06 回填） | scrub 后哈希校验失配 | 首个分歧定位到 12 §10.3 `.wbd`（`a_hash/b_hash`）；非实时倒带（驳回项不实现） | 反 | 3271 | 2,000 | 12/14 | `wb_headless replay --diff` | `[未运行]` |
| DA-28 | 分支确定性（I-06 P1 回填） | `branch_from_keyframe_deterministic`（同 T 两次分叉） | `parts_hash` 相等、原档字节不变；**仅在 R0 v0.4 登记 + `prototype/time-machine-branch` 门控后可跑** | 正/反 | 3271 | 1,000 | 12/14 | `wb_headless replay --branch` | `[未运行]`（待 R0 v0.4） |

### 2.17 SA — 守恒四本账与不变量（`SA-01…SA-14`；owner 14/04/06/07/08）

| ID | 前置 | 操作（命令行/输入） | 期望（断言/事件/指标） | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| SA-01 | 人口名册 | `--audit-every 400`；`InvariantReport.population` | `roster alive == census`；`24 + births − deaths == alive`；每 PersonId 可查 | 正/反 | 135/3271 | 20,000 | 06/14 | `wb_headless longrun` | `[未运行]` |
| SA-02 | 物品/物料账 | `audit_material`；`InvariantReport.custody` | 四栏 held/reserved/free/in-transit 平衡；含 `spoiled`/`wear`；`accepted = min(...)` | 正/反 | 135/3271 | 10,000 | 07/14 | `wb_headless --eco-run` | `[未运行]` |
| SA-03 | 物种账 | `--eco-run --seed 135 --size 512 --ticks 10000 --no-towns` | 04 `Ledger::check` 13 列恒等式；`closing == census`；桶溢出 = 0 | 正/反 | 135 | 10,000 | 04/14 | `wb_headless --eco-run` | `[未运行]` |
| SA-04 | 营养账 | 长跑每 400 tick | 营养单位闭合；成人 5–6 营养单位/年【代码事实】〔M-07-4〕；`InvariantReport.nutrition` | 正/反 | 135/3271 | 20,000 | 04/06 | `wb_headless longrun` | `[未运行]` |
| SA-05 | 内部搬运 | `transfer` 前后 | `sum_held` 不变；内部搬运不改变总量 | 正 | 135 | 单场景 | 07 | `cargo test -p wb_sim` | `[未运行]` |
| SA-06 | 同一猎物两次 `kill` | 单测 `T05-14` | 仅一次生效、1 具尸体、二次调用返回 `None`；`DeathCause` 全仓唯一枚举 | 反 | — | — | 06/05 | `cargo test` | `[未运行]` |
| SA-07 | 幽灵人口守卫 | 每 400 tick 9 项；`FT-16` 注入 | `roster alive == roster/rendered/ledger`；`town.pop` 派生且无直接写入者；工单承接超 800 步未完成 = 0；`audit_violations == 0` | 正/反 | 135/3271 | 20,000 | 14/08 | `wb_headless longrun` | `[未运行]` |
| SA-08 | 三处检查 | debug 每步 / 长跑每 400 tick / 基准末尾每 1,000 tick | `InvariantReport{population, custody, species, nutrition, reservation, spatial, identity, details}` 全真；任一 false 非零退出 | 正/反 | 3271 | 见上 | 14/13 | `cargo test`/`bench` | `[未运行]` |
| SA-09 | 迁居/难民 | `v5_three_fates`/`T-CV-01…03` | 出发瞬间母城 −n、在途 +n、总数不变；抵达后新镇 +n、在途 −n；途中消耗仅走 `Location::Consumed` | 正/反 | 3271 | 4,000 | 06/08/21 | `wb_headless scenario` | `[未运行]` |
| SA-10 | 火种开局 | `ignite_to_realm` 第 0 年 | 3 处 × 3–6 户；每户 2 年口粮；人口守恒；每户可查；无 `Birth` | 正/边界 | 3271 | 400 | 08/06 | `wb_headless scenario ignite_to_realm` | `[未运行]` |
| SA-11 | 建造/材料 | 四阶段建造；拆断供应 | 材料送达 + 工人到位才推进；拆断供应材料留原处；`work_done` 只增 | 正/反 | 7/3271 | 2,000 | 07 | `wb_headless scenario` | `[未运行]` |
| SA-12 | 继承 | `T20`/`H-07` | 继承总量守恒；无子女→`Escheat` 归公；债务 > 资产边界 | 正/反/边界 | — | — | 06/07 | `cargo test` | `[未运行]` |
| SA-13 | 水/高程/元素 | `T-HZ-19`/`T-HZ-A2`/`T-WG-19` | 洪水/海啸不改 `Chunk.water` 基准（陨石落水 `SetWater` 除外）；`∑elev` 守恒；元素反应守恒 | 正/反 | 3271 | 2,000 | 21/19/04 | `wb_headless scenario` | `[未运行]` |
| SA-14 | 2048² 压力档 | `bench --size 2048 --stress` | 抽象人口仅本档且 HUD 标注；可确定性展开为 `PersonId`；守恒成立；不伪造默认人数 | 正/反 | 31337（复现命名） | 2,000 | 13/06 | `wb_headless bench --stress` | `[未运行]` |

### 2.18 PF — 性能基准用例（`PF-01…PF-17`；owner 13）

> 判据与命令同主文件 §4.1；此处只补「三组类别 / 种子 / tick 窗口」。全部 `[未运行]`；原型数字见 §3.2–§3.3，`[原型未迁移]`。

| ID | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 |
|---|---|---|---|---|---|
| PF-01 | 正/边界 | 3271/135/136 | 2,000–20,000 | 13 | `wb_headless bench --profile all` |
| PF-02 | 正/反 | 3271 | 20,000 | 13 | `wb_headless bench` |
| PF-03 | 正/边界 | 3271 | 单次 | 03/13 | `wb_headless gen --seed 3271 --size 512,1024,2048 --threads 1,8` |
| PF-04 | 正/反/边界 | 3271 | 2,000 | 09/13 | `wb_headless bench --path-bench` |
| PF-05 | 正/反 | 3271 | 2,000 | 19/13 | `wb_headless bench --profile default --json`（2b 阶段分解；专用 `--elem` 未在 13 §8.2 登记） |
| PF-06 | 正/反 | 3271 | 20,000 | 21/13 | `wb_headless bench --profile default --json`（天气/灾害过程指标；专用 `--weather` 未在 13 §8.2 登记） |
| PF-07 | 正/边界 | 3271 | 2,000 | 20/13 | `wb_headless bench --content` |
| PF-08 | 反 | — | 每步 | 13 | debug `Counting` |
| PF-09 | 正/边界 | 3271 | 2,000 | 13 | `wb_headless bench` |
| PF-10 | 正/边界 | 3271 | 存档点 | 12/13 | `wb_headless bench` |
| PF-11 | 正/边界 | 65537 | 4,000 | 10/25/13 | `wb_headless bench render` |
| PF-12 | 反/边界 | 3271 | 20,000 | 13 | `wb_headless bench` |
| PF-13 | 正/反 | 3271 | `--wallclock 60` | 13/12 | `wb_headless bench --speed` |
| PF-14 | 正 | — | — | 13 | CI 校验 |
| PF-15 | 反 | — | — | 13/14 | CI 对比基线 |
| PF-16 | 正 | — | — | 14/13 | 文档扫描 |
| PF-17 | 正 | — | — | 13 | `wb_headless bench` 微基准 |

### 2.19 CN — 内容门禁用例（`CN-01…CN-14`；owner 14/20）

> 断言见主文件 §6；全部 `[未运行]`（`content-schema` 原型部分 `[原型通过]`，EV-P29…P32，`[原型未迁移]`）。

| ID | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 |
|---|---|---|---|---|---|
| CN-01 | 正/反 | — | — | 20 | `wb_data --validate` |
| CN-02 | 正/反/边界 | — | — | 20 | `wb_data --validate` |
| CN-03 | 正/反 | — | — | 20 | `wb_data --lint` |
| CN-04 | 正/反 | — | — | 20 | `wb_data --lint` |
| CN-05 | 正/反 | — | — | 20 | `wb_data --lint` |
| CN-06 | 正/边界 | — | — | 20 | `wb_data --lint` |
| CN-07 | 正/反/边界 | 135/3271 | 见 20 | 20 | `wb_headless --smoke creature:<id>` |
| CN-08 | 正/反 | 135 | 10,000 | 20/04 | `wb_headless --eco-run` |
| CN-09 | 正/反 | 135 | 见 20 | 20 | `wb_headless validate-content --report` |
| CN-10 | 正/反 | 135 | 20,000 | 20/12 | `wb_headless replay` |
| CN-11 | 正/反 | — | — | 20 | `wb_data --validate` |
| CN-12 | 正/反 | — | — | 20/12 | `wb_data --validate` |
| CN-13 | 正/边界 | — | — | 20/01 | `wb_data --stats --content-tier c2` |
| CN-14 | 正/边界 | — | — | 01/20 | 演练计时 |

### 2.20 S / ST — 故事回归（`S-01…S-05` + `ST-06…ST-12`；owner 08/22/14）

| ID | 前置 | 操作（命令行/输入） | 期望（断言/事件/指标） | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| S-01 | 1024² 3271；S0 | `scenario ignite_to_realm` 第 0 年 | 户数 9–18；每户 2 年口粮；无 `Birth`；`FoundHousehold`=户数；人口守恒 | 正/边界 | 3271 | 0–400 | 08/06 | `wb_headless scenario ignite_to_realm` | `[未运行]` |
| S-02 | S1 立足 | 1–800 tick | 首次采集/狩猎/取水；首房四阶段完工；材料守恒；完工房 ≥户数×0.6；人均粮 ≥3 | 正/反 | 3271 | 1–800 | 07 | 同上 | `[未运行]` |
| S-03 | S2 村落 | 800–4,000 tick | 首婚/首生/首死；≥3 种 JobKind；首工坊/配方；死亡有 `LifeArchive`；人口 +20%~+80%；技能 ≥1 者 ≥30%；饥荒 ≤1 | 正/反 | 3271 | 800–4,000 | 06/07 | 同上 | `[未运行]` |
| S-04 | S3 集镇 | 4,000–16,000 tick | 第二聚落；首条贸易路线；首批科技；首个 `Faith`/`Motion`；首份编年史年条；迁居守恒；价格随供需；2–4 聚落；科技 ≥2 | 正/反 | 3271 | 4,000–16,000 | 08 | 同上 | `[未运行]` |
| S-05 | S4 国家 | 16,000–40,000 tick | `Realm` 六条件；疆域非零；建交/宣战/停战之一；灭亡或合并；I1–I10；`RealmFell` 恰一条；`SurvivorFate` 数 = 灭亡前成员数；编年史含 Permanent；1–3 政权；战争 ≤2；人口 200–2,000 | 正/反/边界 | 3271 | 16,000–40,000 | 08/22 | 同上 | `[未运行]` |
| ST-06 | 1000 年扩展 | `longrun --ticks 400000 --checkpoints 40000,80000,160000,240000,320000,400000 --save-at 200000 --audit-every 400` | 每 40,000 tick 审计违规 0；永久编年史不丢；价格有界；四本账；人口不爆炸且不完全灭绝；半程读档逐字段一致；`speed_achieved` 如实 | 正/反/边界 | 3271 | 400,000 | 08/22/13 | `wb_headless longrun` | `[未运行]`（nightly/weekly；O-14-05） |
| ST-07 | 10 年冒烟 | `T-HS-31`（4,000 tick） | 账本/编年史/因果/索引不变量 | 正 | 3271 | 4,000 | 22 | `wb_headless scenario` | `[未运行]` |
| ST-08 | 80 年家谱 | `longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400` | 每个活人可溯源；无孤儿引用；死者可查；`check_genealogy` 返回 `Ok` | 正/反 | 135 | 32,000 | 06/14 | `wb_headless longrun` | `[未运行]` |
| ST-09 | 三种子 20,000 tick 无人大世界 | `longrun --ticks 20000 --maps 512:135,512:136,512:3271 --audit-every 400 --save-at 10000 --compare-end` | `audit_violations == 0`；半程读档 `--compare-end` 逐字段一致；无物种爆炸/全灭 | 正/反 | 135/136/3271 | 20,000 | 04/14 | `wb_headless longrun` | `[未运行]` |
| ST-10 | 故事筛选回归 | `T-HS-30` + 12 故事模式夹具 | 阶段必发事件 + 历史断言 + 故事卡引用事件 id ⊆ 账本；`Sifting` 前后 `world_hash` 不变 | 正/反 | 3271 | 40,000 | 22 | `wb_headless scenario` | `[未运行]` |
| ST-11 | 三火种十年命运差异 | `scenario v5_three_fates` | 三处火种 10 年命运差异可由事件链解释；`RealmFell` 恰一条；无「虚构最后一名常驻居民」 | 正 | 135/136/3271 | 4,000 | 08/22 | `wb_headless scenario` | `[未运行]` |
| ST-12 | 历史断言（22 §11.3） | `ignite_to_realm` + `T-HS-24/25/30` | 事实进 `world_hash`；叙事不进；`ChronicleEntry` 十年裁剪不丢 Permanent；`ObserverView` 1 跳投影 | 正/反 | 3271 | 40,000 | 22 | `wb_headless scenario` | `[未运行]` |

### 2.21 AR — 美术/演出/截图用例（`AR-01…AR-23`；owner 10/11/25；`AR-21…AR-23` 为 I-04/I-06 回填扩展）

| ID | 前置 | 操作（命令行/输入） | 期望（断言/事件/指标） | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| AR-01 | 世界/UI 两作用域 | `palette_lint` | 唯一色 64（P60=`#ff3b30`）；无 P01–P64 外不透明世界像素 | 正/反 | — | — | 10/11/25 | `make art-check` | `[未运行]` |
| AR-02 | 打包图集 | `atlas_pack_and_bounds` | 无重叠、gutter ≥2、anchor∈rect、帧名唯一、`anim⊆AnimState` | 正/反 | — | — | 10/25 | `pack_atlas --report` | `[未运行]` |
| AR-03 | `fight` 的 `hit` 事件 | `art_events_align_hit` | 与裁决 tick 对齐（窗口 ≤1 tick） | 正/边界 | — | — | 10/25 | `cargo test -p wb_render` | `[未运行]` |
| AR-04 | 随机速度 100 个；静止 100 tick | `gait_phase_from_distance` | 帧率 ∈[6,15] 或触发降帧；静止相位不变；相邻同类相位不同 | 正/反/边界 | — | 100 | 10/25 | `cargo test -p wb_render` | `[未运行]` |
| AR-05 | `anims.ron` ↔ 10 §3.3 表 | `anim_frame_counts_match_table` | 一致 | 正 | — | — | 10/25 | `cargo test` | `[未运行]` |
| AR-06 | 物种/生境/资源/建筑注册表并集 | `icon_count_equals_registry` | 图标数 == 注册表并集（128/128 起步，扩展后随注册表）；孤儿 0、重复 0 | 正/反 | — | — | 11/25 | `icon_check` | `[未运行]` |
| AR-07 | 全部图标 | `icon_unique_rgba_silhouette_24px` | RGBA/轮廓/24 px 三哈希唯一；四边 ≥2 px 透明；alpha 二值；连通域 ≤3 | 正/反 | — | — | 11/25 | `icon_check` | `[未运行]` |
| AR-08 | dual-grid 掩码表 | `transitions_cover_biome_pairs` | 任意相邻两生境过渡路径存在；帧数 = 26×16+141+24 = 581 | 正/边界 | — | — | 10/25 | `make art-check` | `[未运行]` |
| AR-09 | `species.ron` 的 `art` | `species_art_validate` | 未知模板/色系/部件启动失败并报 id | 反 | — | — | 10/25 | `wb_data --validate` | `[未运行]` |
| AR-10 | 4 时段×3 缩放×6 视口 + 夜灯/春季/雨天 | `screenshot_matrix` | 72 张；同机逐像素；跨机每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255 | 正/边界 | 65537 | 4,000 | 14/25/10 | `wb_app --screenshot-script` | `[未运行]` |
| AR-11 | 近景/中景/LOD 展开/压力档 | `display_count_equals_roster` | 近景 1:1；展开后相等；压力档标注「抽象」 | 正/反 | — | — | 10/13 | `cargo test` | `[未运行]` |
| AR-12 | 聚合体 | `lod_expands_to_ids` | 可展开为成员 PersonId 列表 | 正 | — | — | 06/13 | `cargo test` | `[未运行]` |
| AR-13 | 死者 | `dead_person_observable` | 档案可查、可从事件跳转 | 正/反 | — | — | 06/22 | `cargo test` | `[未运行]` |
| AR-14 | 龙移动 | `dragon_cross_own_width_under_2s` | 走过自身画宽 ≤2 s；步速与体长匹配 | 正/边界 | — | — | 10/05 | `cargo test` | `[未运行]` |
| AR-15 | 工作动画 | `foot_anchor_does_not_move_while_working` | 脚底纵向漂移 ≤1 屏幕像素（16 px/格） | 正/边界 | — | — | 10/25 | `cargo test -p wb_render` | `[未运行]` |
| AR-16 | 图标 24 px 缩略 | `icons_distinct_at_24px` | 二值轮廓哈希两两不同 | 正/反 | — | — | 11/25 | `icon_check` | `[未运行]` |
| AR-17 | 龙可见/遮山/隔介质/传警/迟到 | `first_accident_perception_matrix` | 有人跑/有人观望/有人没察觉可复现；山后者继续干活 | 正/反/边界 | 7/3271 | 600–2,400 | 05/06/14 | `wb_headless scenario first-accident` | `[未运行]` |
| AR-18 | 每个 `Roster` 动作 | `action_pose_mapping` | 每个动作有对应姿态/手持物/音效/事实行 | 正/反 | — | — | 10/25/05 | `cargo test` | `[未运行]` |
| AR-19 | 静止/移动/切换动作 | `animation_phase_from_distance_not_slot` | 静止者无步行相位；相邻同类相位不同；切换动作不整体位移 | 正/反 | — | 100 | 10 | `cargo test` | `[未运行]` |
| AR-20 | 图层/渲染 LOD/画质档切换 | `layer_and_render_lod_no_sim_hash_change` | 切换前后 `world_hash` 不变 | 正/反 | 3271 | 2,000 | 10/11/14 | `cargo test`/`wb_headless` | `[未运行]` |
| AR-21 | 缩放锚点漂移（I-04 回填） | `zoom_ladder_anchor_drift` | 锚点漂移 ≤1 虚拟像素；连续缩放不漂移世界点 | 正/边界 | 3271 | 1,000 | 10/11 | `cargo test -p wb_render`、`wb_app --screenshot-script` | `[未运行]` |
| AR-22 | 全景档区域掩码（I-04 回填） | `overview_region_mask` | 全景档格瓦片 = 0、`ppc<1` 不画个体；未发现区不泄露 | 正/反 | 3271 | 1,000 | 10/25 | `cargo test -p wb_render` | `[未运行]` |
| AR-23 | 时间轴 UI 帧预算（I-06 回填） | `timeline_ui_frame_budget` | 拖动 UI ≤1 ms；回放只读不改原档 | 正/边界 | — | — | 11/12 | `wb_app` | `[未运行]` |

> 10/11/25 章细项族 `R10-*`（14 项）、`ART-T01…T27`、`M-11-01…16`、`M25-*`（正 5/反 7/边界 7）、`FX F1–F9`、`Q1–Q17` 已在 §2.5 登记；`AR-01…AR-23` 为 26 横切摘要编号（`AR-21…AR-23` 为 I-04/I-06 回填扩展），逐条断言回引 10 §13、11 §12、25 §13。

### 2.22 FT — 故障注入（`FT-01…FT-16` + 混沌；owner 14/各章）

| ID | 故障 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|
| FT-01 | 断桥 | 反 | 7/3271 | 见 07 | 07/09 | `wb_headless fault --inject break_bridge` | `[未运行]` |
| FT-02 | 满仓 | 反/边界 | 7/3271 | 见 07 | 07 | `wb_headless fault --inject full_storage` | `[未运行]` |
| FT-03 | 撤港 | 反 | 7/3271 | 见 07/08 | 08/07 | `wb_headless fault --inject remove_port` | `[未运行]` |
| FT-04 | 沉没 | 反 | 7/3271 | 见 08 | 08 | `wb_headless fault --inject sink_ship` | `[未运行]` |
| FT-05 | 死亡换槽 | 边界 | 3271 | 100 | 02/06 | `wb_headless fault --inject slot_reuse` | `[未运行]` |
| FT-06 | 重复回包 | 反 | 3271 | 100 | 12/07 | `wb_headless fault --inject duplicate_seq` | `[未运行]` |
| FT-07 | 中途读档 | 正/边界 | 3271 | 10,000 + 400 | 12 | `wb_headless fault --inject mid_load` | `[未运行]` |
| FT-08 | 损坏存档 | 反 | — | — | 12 | `wb_headless fault --inject corrupt_save` | `[未运行]` |
| FT-09 | 预留泄漏 | 反 | 3271 | 1,000 | 07 | `wb_headless fault --inject reservation_leak` | `[未运行]` |
| FT-10 | LOD 提升丢身份 | 反 | 3271 | 1,000 | 06/13 | `wb_headless fault --inject lod_drop_identity` | `[未运行]` |
| FT-11 | 流场过期 | 反 | 3271 | 1,000 | 09 | `wb_headless fault --inject stale_flow` | `[未运行]` |
| FT-12 | RNG 计数器未入档 | 反 | 3271 | 2,000 | 12 | `wb_headless fault --inject rng_counter` | `[未运行]` |
| FT-13 | 迭代中结构修改 | 反 | 3271 | 1,000 | 02 | `wb_headless fault --inject mid_iter_mutation` | `[未运行]` |
| FT-14 | 确定性破坏 | 反 | 3271 | 2,000 | 12/14 | `wb_headless fault --inject nondeterminism` | `[未运行]` |
| FT-15 | 存档段缺失 | 反 | — | — | 12 | `wb_headless fault --inject missing_section` | `[未运行]` |
| FT-16 | 幽灵人口注入 | 反 | 135/3271 | 20,000 | 08/14 | `wb_headless fault --inject ghost_population` | `[未运行]` |
| 混沌 | `chaos --seed --steps` | 正/反 | 3 种子 | nightly | 14/26 | `wb_headless chaos` | `[未运行]` |

### 2.23 OE — 官方入口三剧本（`OE-01…OE-03`；owner 10/11/06/05/22）

| ID | 剧本 | 前置 | 期望 | 三组类别 | 种子 | tick 窗口 | 主责章 | 自动化命令 | 现状 |
|---|---|---|---|---|---|---|---|---|---|
| OE-01 | `first-minute` | 正式 `wb_app` 入口（非私有构造器） | 镜头落河谷能看清一户劳动；缩小见无人区/异地家庭/水域生物；截图入 `docs/evidence/screens/` | 正 | 3271 | 240 | 10/11/06 | `wb_headless scenario --run first-minute` | `[未运行]` |
| OE-02 | `first-accident` | 放龙 | 6 状态可辨；刺激→感知→决定→目标→结果→失败理由→下一步可查；山后者继续干活；可复现有人跑/有人观望/有人没察觉 | 正/反 | 7/3271 | 600–2,400 | 05/06/10 | 同上 | `[未运行]` |
| OE-03 | `first-year` | 一年剧本 | 名字/亲属/死亡/共同经历可追溯；分家/迁居；食物账平；某人一生可查 | 正/反 | 3271 | 400 | 06/07/08/22 | 同上 | `[未运行]` |

### 2.24 EV-DEMO — demo 剧本用例前缀（`EV-DEMO-01…EV-DEMO-06`；owner 14/26）

| ID | 对应门/主题 | 剧本 | 通过判据 | 现状 |
|---|---|---|---|---|
| EV-DEMO-01 | V0 垂直切片门 | `v0_slice`、`first-minute`、`first-accident`、`first-year` | 四类产物齐全；`OE-01…03`；`display_count_equals_roster` 等 | `[未运行]` |
| EV-DEMO-02 | V1 demo 剧本 | `v1_first_power`（别名 `v1_demo`） | 四类产物齐全；读档续跑 `world_hash` 一致（`DA-06`）；神力回执断言 | `[未运行]` |
| EV-DEMO-03 | V2 数值/故事长跑 | `ignite_to_realm`、`longrun` | `S-01…S-05`；四本账 + 幽灵守卫；`audit_violations == 0` | `[未运行]` |
| EV-DEMO-04 | V3 性能/生态/灾害回归 | `bench --profile all`、`--eco-run`、`v3_eco_smoke`、`weather_year` | `BenchReport` 字段齐全；`CN-08`；`T-WX-01`；`T-HZ-01/02`；守恒 | `[未运行]` |
| EV-DEMO-05 | V4 美术/截图/跨平台 | `v6_shots`、`bench render`、`verify.ps1` | 72 张截图容差内；`ART-T01…T27`；跨平台 L2 结论；包可启动 | `[未运行]` |
| EV-DEMO-06 | R-SA §6.4 六主题聚合（`06a…06f`；R2 早期统一口径） | `06a` 狼追鹿/人避险；`06b` 采集→入仓；`06c` 断桥绕行；`06d` 龙掠城；`06e` 三火种十年；`06f` 内容量产抽检（引用 `CN-14`/`R-24`） | 各子主题三组 + `FirstDivergence`；统一映射见主文件 §1.2/§2.2（O-26-01 已裁） | `[未运行]` |

### 2.25 ONB — 首小时/教学/帮助/键位/toast 验收（`ONB-T01…ONB-T22`；owner `CONTENT_ONBOARDING_TUTORIAL.md` §9 / 11 / 16；`fix-r2-d` 登记）

| ID | 前置 | 操作 / 输入 | 期望断言 | 主责 | 现状 |
|---|---|---|---|---|---|
| ONB-T01 | 全新 1024² seed 3271 火种 | `wb_app --play`：投放 → 人 → 点陆地（3 次点击） | 3 次点击内 `Receipt::Applied`；1 tick 内新 `PersonId` 入名册；`display_count_equals_roster`；落水 `Refused(NotOnLand)` | wb_app/wb_sim | `[未运行]` |
| ONB-T02–T06 | — | 注册表/步骤/跳过重开/教学开关注释哈希/关键词 | `enabled=true` tooltip/图标齐全；12 步 schema；跳过重开不写世界；教学开/关 `world_hash` 一致；零 Mod/LLM 步骤 | wb_data/wb_app | `[未运行]` |
| ONB-T07–T09 | keymap/输入框 | 29 动作 keymap 冲突注入、重绑/IME、`Space`/`.`/`1`–`7` | `P/I/T/F2` 无冲突；`keymap_conflict_detected`；倍率 1/2/5…一致 | wb_app | `[未运行]` |
| ONB-T10–T16 | 帮助/文案/危险神力 | 8 节 50 帮助、术语、伪本地化/CVD、toast 节流、12 拒绝原因、危险警示 | 见 ONB §9 逐条；`hud_does_not_overlap_in_six_viewports`；`every_interactive_node_is_hittable` | wb_app | `[未运行]` |
| ONB-T17 | 全新偏好 + 1024² seed 3271 | `wb_app --play onboarding_full.ron` 走完 ONB-01…ONB-12 | 每步 ≤3 次点击；`onboarding_step_reached=12`；`first-minute` 截图入仓；`OE-01` 通过 | wb_app/wb_headless | `[未运行]` |
| ONB-T18–T22 | — | 读档/日志模板/新手预设/21 §4.2 对账/降雨 3 次点击 | 教学不污染存档 + `DA-06`；20 toast + 12 日志模板；熟手预设确定；51 tooltip 冷却一致；`T-PW-01…03` | wb_app/wb_sim/wb_data | `[未运行]` |

> 全量 22 行逐条断言见 `synthesis/blueprint/CONTENT_ONBOARDING_TUTORIAL.md` §9（不改号）；主文件 §2.1/§2.2/§3.4 已登记；16 M9 卡已增首小时/教学交付与验收。

### 2.26 AUD — 音频验收（`AUD-T01…AUD-T24`；owner `AUDIO_PLAN.md` §7.1 / 25；`fix-r2-d` 登记）

| ID | 断言摘要 | 入口 | 现状 |
|---|---|---|---|
| AUD-T01–T05 | `sfx_map` 事件覆盖 100%；资产存在/无孤儿/sha256；48 kHz + 格式（**OGG 一律 Vorbis**，AA-05）；响度（音乐 -18 LUFS-I、峰值 ≤ -1 dBTP）；循环缝（RMS ≤1.5 dB、stems 等长） | `make audio-check` | `[未运行]` |
| AUD-T06–T10 | 24 声部上限与每 ID 并发；100× 限频；变体随机；`--audio-null` 事件流逐行一致；开/关音频 `world_hash` 一致 | `make audio-test`/CI | `[未运行]`（数据层 T06/T07/T09 已测，见 `wb_render::audio`） |
| AUD-T11–T14 | 主线程 ≤0.2 ms/帧、混音 ≤3%；解码 16/32/48 MiB、RSS 32/56/88 MiB；许可/署名；AI 登记 ≤30%、签名音 0% | `make audio-bench`/CI | `[未运行]`（T12/T22 数据层已测；真后端待测） |
| AUD-T15–T24 | 静音/字幕；音乐状态机；无声卡回退；Web 冒烟；字幕覆盖；长稳；预载 ≤8 MiB/首音 ≤1.5 s；总线默认 `[80,70,80,60,50]`/`gain=level²`；延迟 ≤1 帧；`audio.lock.json` 门 | `make audio-test`/周/PR | `[未运行]`（T16/T22 数据层已测；T17–T21/T23/T24 未测） |

> 全量 24 行定义与阈值见 `synthesis/blueprint/AUDIO_PLAN.md` §7.1（不改号）；主文件 §2.1/§2.2/§3.4 与 14 §1.3 已登记；`wb_render::audio` 数据层已落盘但真后端/资产未测，**不得写成整机音频通过**。

---

## 3. 基准与 EV-P 表

### 3.1 基准命令与判据（引 13 §8.1 / `〔R0:C-04〕`）

| 命令（建议） | 参数 | 判据 | 状态 |
|---|---|---|---|
| `wb_headless bench --profile small|default|large|stress|all --content C0|C1|C2 --json` | `--size --persons --groups --abstract --species --rules --ticks --warmup --seed --threads --speed --wallclock --tier-bench --path-bench --trace --mem-sample-ms` | `PB-01…PB-04`、`TIER-01…04`、`GATE-09/10`；3 次取 P95 中位并报波动 | `[未运行]` |
| `wb_headless gen --seed 3271 --size 512,1024,2048 --threads 1,8` | — | `BUD-GEN`：512² ≤60/25、1024² ≤300/100、2048² ≤1200/450 ms【代码事实】〔R0:C-04/BUD-GEN〕 | `[未运行]` |
| `wb_headless bench --path-bench` | — | `PATH-01` 配额；`path_ms_p95 ≤1.0 ms` 峰值上限；`unknown_rate ≤5%`；`GATE-08` | `[未运行]` |
| `wb_headless bench --profile default --json`（2b 阶段分解 + `elem_active_cells`/`elem_backlog`；专用 `--elem` 未在 13 §8.2 登记） | — | `STG-2B` 0.25/0.50 ms；`ENV-02` 64k/16k；`elem_backlog`；`DEG-02` | `[未运行]` |
| `wb_headless bench --profile default --json`（`weather_cover_blocked`/`hazard_budget_exceeded` + 2a；专用 `--weather` 未在 13 §8.2 登记） | — | `ENV-01` ≤0.13 ms【设计】；`weather_cover_blocked==0`；`hazard_budget_exceeded==0` | `[未运行]` |
| `wb_headless bench --speed 10|100 --wallclock 60` | — | `speed_achieved = committed/due`；`backlog_ticks`；不丢步 | `[未运行]` |
| `wb_headless bench render --json` | — | `RENDER-01…06`、`PB-10`、`GATE-12` | `[未运行]` |

### 3.2 EV-P01…EV-P87（已登记；来源 `evidence-ledger.md` v1.3 §7.2；`[原型未迁移]`；EV-P01…P35 见下行，EV-P36…P87 见 §3.3）

| EV-P | 数字/事实（核心） | 来源原型 | 与蓝图预算关系 |
|---|---|---|---|
| EV-P01 | CA 1024² 串行全量 1.79 ms/tick（p95 2.47–2.71）；1.71 ns/格 | sim-core | 禁止常态（`〔R0:C-04/§4.2.1〕`）；简化 3 B/格 |
| EV-P02 | CA 2048² 串行全量 7.74 ms/tick（`[波动]`）；1.85 ns/格 | sim-core | 占大档 8 ms 的 96.8%；不可作阈值 |
| EV-P03 | 1024² 脏块跳过动态 0.408 ms（活跃 161/1024）；静止 2.1 µs；降雨 0.773 ms；笔刷 0.080 ms | sim-core | 2a 常规 0.30/峰值 0.60 ms 的量级依据 |
| EV-P04 | 2048² 脏块跳过动态 0.982 ms；静止 8.1 µs；降雨 1.54 ms；笔刷 0.124 ms | sim-core | 同上 |
| EV-P05 | 并行 CA 全量（1024²/2048²）：2T 1.19/4.42；4T 0.696/2.40；8T 0.404/1.38；20T 0.295/1.03 ms；与串行逐字节一致 | sim-core | 8 线程拐点（4.65×/5.25×） |
| EV-P06 | 并行 + 脏块跳过（8T 降雨）1024²/2048² 0.405/0.752 ms | sim-core | <0.3 ms 阶段并行不划算 |
| EV-P07 | 空间哈希构建 10 万点 3.29 ms（32.9 ns/点） | sim-core | 非 CSR；原型 `path-bench`（EV-P36–P40，量级、`[原型未迁移]`） |
| EV-P08 | 空间哈希半径查询 1.03–1.11 µs/次（命中 67.8、候选 193）；朴素 81.4 µs（约 74×） | sim-core | 感知查询量级 |
| EV-P09 | 动态操作 46.6 ns/op（20 万次 9.31 ms） | sim-core | Move 0.40 ms 覆盖 ≤~8,500 具名移动/tick；10k≈0.47 ms 仅压力档极限 |
| EV-P10 | A* 短距 median 8.6 µs / p95 27.8 µs；扩展 P50/P95 72/220；超 384 为 0.5% | sim-core | 均匀代价；原型 `path-bench`（EV-P36–P40，量级、`[原型未迁移]`） |
| EV-P11 | A* 长距 median 381 µs；扩展中位 2525；超 384 为 944/1000、超 2048 为 598/1000 | sim-core | 长距必须流场/分层 |
| EV-P12 | 流场 256² 建场 1.96 ms；回溯 0.5–0.8 µs；盈亏平衡 ≈5 次长距 A* | sim-core | BFS 原型；原型 `path-bench`（EV-P36–P40，量级、`[原型未迁移]`） |
| EV-P13 | PCG32 1.12 ns/个；xoshiro256** 0.96 ns/个；白噪声 0.895 ms；fBm 40.5 ms | sim-core | 生成期预算 |
| EV-P14 | 存档 10 万实体 5.34 MiB：编码 1.22 ms/解码 1.38 ms；FNV-1a 另 5.52 ms（80%） | sim-core | 禁 FNV-1a，用 CRC32/blake3 |
| EV-P15 | 调度 100 万条：全量 0.705 ms；相位分组 0.103 ms（6.3×） | sim-core | 分频分组存储依据 |
| EV-P16 | 11 单测全过；跳过==全量、并行==串行、守恒、空间==朴素、A* 合法、BFS==分量、存档往返、调度 B==C==D | sim-core | 局部等价证据（非生产） |
| EV-P17 | rt640 实例化单页 Y 排序：20k CPU 0.639 / 串行 P95 0.933 ms；1% low 806 FPS；GPU 0.037–0.076 ms | render-demo | 自研 48 B 实例批路径 |
| EV-P18 | 合批对照 20k：逐精灵 20,004 draw 串行 P95 2.738 ms；4 页 Y 排序 14,990 draw 2.738 ms；4 页分桶 8 draw 0.952 ms | render-demo | draw call 与 Y 序取舍 |
| EV-P19 | 模式对比 20k：native1280 实例化 4 draw 串行 P95 1.551 ms；rt480x270 模式 B P95 1.017 ms | render-demo | 过绘/分辨率取舍 |
| EV-P20 | 简化全屏光照 pass（夜晚环境色+点光）：rt640 20k L64 串行 P95 1.270 ms；L128 1.393 ms | render-demo | 光照 pass 量级 |
| EV-P21 | 排序/实例构建 20k：16-bit 基数排序 0.1028 ms；`sort_unstable_by_key` 0.4340 ms；构建 48 B 实例 0.1788 ms | render-demo | 排序预算 |
| EV-P22 | CPU 软渲染填充率：640×360 20k 19.15/24.28 ms（52 FPS）；1280×720×2 75.13/82.22 ms（13 FPS） | render-demo | 无 GPU 降级仅兜底 |
| EV-P23 | Bevy 0.20.1 内置 `Sprite` 20k：最空闲 P50 18.69 / P95 21.19 ms、1% low 41.9 FPS（5 次 P50 中位 32.18） | render-demo | 未达 B4；20k 走自研实例批或 LOD ≤2k–5k |
| EV-P24 | selftest 7/7 PASS；2× 放大 0/921,600 不一致；虚拟帧与输出一致；Y 序后画者正确 | render-demo | 像素管线正确性 |
| EV-P25 | 单次调用：Rhai ≈16.17 µs；wasmi ≈0.418 µs；wasmtime ≈0.149 µs | script-bench | `wb_script` 保留不建；P3 条件预留 ≤0.4 ms |
| EV-P26 | 每 tick N=100/1000/4000：Rhai 1.66/16.78/73.50 ms；wasmi 0.049/0.445/1.474 ms；wasmtime 0.0118/0.123/0.573 ms | script-bench | 同上 |
| EV-P27 | 内存/实例化：Rhai ≈0.5 KiB/实例；wasmi 69.6 KiB/实例；wasmi Store+Instance 32.4 µs/个 | script-bench | 同上 |
| EV-P28 | 限额与确定性：3 引擎 ×131,072 输入 mismatches=0；Rhai `ErrorTooManyOperations` 20/20；wasmi fuel 745–883 | script-bench | 确定性/中止机制 |
| EV-P29 | content-schema：53 生物 + 29 规则 0 error/0 warning；`data/invalid/` 79 error + 2 warning（22 类诊断）；wall 16.52 ms | content-schema | 诊断格式参照；生产金样重定 |
| EV-P30 | 500 生物/5,000 规则（2.79 MiB）：总 156.5 ms；0 错 0 警；堆 live 8.02 MiB | content-schema | 内容档 C1 量级 |
| EV-P31 | 1,000 生物/20,000 规则（9.30 MiB）：总 372.6 ms（IO 220.1 / parse 94.2 / validate 36.2）；堆 live 27.31 MiB | content-schema | 内容档 C2 量级 |
| EV-P32 | 规则匹配随机查询：500/5,000 median 7.30 µs；1,000/20,000 median 44.6 µs（候选漏斗 ev 733+periodic 666→位集 824→when 108→命中 14） | content-schema | 规则求值 0.35–0.7 ms/tick 仍 `[设计估算]` |
| EV-P33 | pixelfx 244 特效/21 类：244 pass / 0 fail / 4 warn；3 分 57.7 s；最大宽 480、高 320 | pixelfx | 全屏特效走 WGSL、不入库 |
| EV-P34 | 每帧耗时：320×180 全屏 2.05–3.41 / P95 3.03–6.43 ms；`explosions/nuke` 400×320 5.052/15.589 ms | pixelfx | 同上 |
| EV-P35 | 原始精灵表合计 2,937.9 MB（≈2.94 GB）；最大 `explosions/nuke` 132.32 MB；`weather/rain` 解码 52.73 MB | pixelfx | 不得整表入库存 |

### 3.3 第二批已登记原型（13 原型 52 行，EV-P36–P87；来源 `evidence-ledger.md` v1.3 §7.2.6；`[原型未迁移]`，只作量级）

| 原型 | 路径 / 结果 | 说明（量级） | EV-P 号 |
|---|---|---|---|
| `mini-sim-demo` | `prototype/mini-sim-demo/`；`prototype-results.md` | 1000 tick 0.240 ms、512 实体 P95 0.431/0.503 ms、L1 同种子 21 哈希一致 | EV-P79–P81 |
| `path-bench` | `prototype/path-bench/`；`prototype-results.md` | CSR/覆盖层/A*/流场/PathQueue 固定工作量；预算冲突见 O-26-08 | EV-P36–P40 |
| `weather-elem-bench` | `prototype/weather-elem-bench/`；`prototype-results-weather-elem.md` | 2b 网格物理/粗格场/天气错相/灾害 FSM；2b 预算不达标见 O-26-08 | EV-P41–P45 |
| `save-bench` | `prototype/save-bench/`；`prototype-results-save.md` | 地形 RLE、整档体积、全图 `world_hash` 成本、回放/迁移/损坏拒绝 | EV-P46–P49 |
| `ai-bench` | `prototype/ai-bench/`；`prototype-results-ai.md` | 效用 AI、规则位集、JobClaim、4096 桶时间轮、LifeEvent、确定性 | EV-P50–P55 |
| `economy-bench` | `prototype/economy-bench/`；`prototype-results-economy.md` | T0–T3-lite 经济周期、稳态价格、冲击恢复、双实例一致 | EV-P56–P60 |
| `worldgen-bench` | `prototype/worldgen-bench/`；`prototype-results-worldgen.md` | 17 步管线、耗时/内存/确定性/不变量、rehydro | EV-P61–P64 |
| `artqa-pipeline` | `prototype/artqa-pipeline/`；`results/median.txt` | 4,060 帧全链路 471 ms；2048² 1 页 47.5% 16 MiB；300 帧 CI 446.6 ms；Q17 原型新增 | EV-P71–P73 |
| `render-demo` 扩展（render-ext） | `prototype/render-demo/`；`prototype-results-render-ext.md` | B5 48 B 20k 0.188 ms；B8/B15 0.281/1.49/2.03 ms；B16 UI 0.426 ms；B10 跨后端 FX 1.2141%、WARP 6.9513%；U24 缩放 ≤0.12 ms | EV-P74–P78 |
| `lod-catchup-bench` | `prototype/lod-catchup-bench/`；`prototype-results-lod.md` | 闭式 `F_n`/Q12、`catch_up` 七步、观察者一致性、Background 摊销、迟滞 | EV-P65–P67 |
| `net-loopback-bench` | `prototype/net-loopback-bench/`；`prototype-results-net.md` | 锁步/丢包/RTO、失步→Resync、重连、`CommandBatch`/`.wbd` | EV-P68–P70 |
| `ecosystem-bench` | `prototype/ecosystem-bench/results/`；`prototype-results-ecosystem.md` | S1–S5 稳定性、每 tick µs 矩阵、确定性 38 测试 | EV-P82–P84 |
| `multiscale-pyramid` | `prototype/multiscale-pyramid/`；`prototype-results-multiscale.md` | 摘要金字塔 1024² 1.542 ms、小地图 28.2 µs、锚点 0 漂移、CatchUp 分帧 | EV-P85–P87 |

> 规则：EV-P36–P87 已由 `evidence-ledger.md` v1.3 登记（`[原型实测·开发机]` + `[原型未迁移]`）；数字只作量级，**不得作验收阈值或「已通过」证据**（DR-06）；EV-P88+ 预留给 `wb_headless bench` 整机/空闲机复测（`R0-OPEN-11`）。

---

## 4. 截图回归矩阵（72 格 = 4 时段 × 3 缩放 × 6 视口）

> 口径：固定种子 65537 / 1024²、固定 tick 4,000、固定相机位置、关闭动画随机相位、固定 `display_time`、固定渲染 LOD（`set_lod_tier`）；缩放 3.5 / 14 / 48 px/格不在 4.0/16.0 **切换门槛**上，但 3.5 落在滞回带宽 [3.2,4.0] 内、14 落在 [12.8,16.0] 内，故截图/基准前必须 `set_lod_tier` 固定档位、不依赖历史缩放状态（`R10-SHOT-01`；10 §4/§9.3）。文件名模板：`screenshots/<period>_<zoom>_<viewport>.png`；驱动族子目录 `screenshots/<gpu_family>/`；基线更新走 `make art-accept BASELINE=<name>`。跨机容差：每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255。全部 `[未运行]`。

| # | 时段 | 缩放（px/格） | 视口 | 文件名 | 断言（用例） |
|---:|---|---|---|---|---|
| 01 | 白昼 | 3.5 | 1920×1080 | `day_z3.5_1920x1080.png` | AR-10、ART-T10 |
| 02 | 白昼 | 3.5 | 1440×900 | `day_z3.5_1440x900.png` | AR-10、ART-T10 |
| 03 | 白昼 | 3.5 | 1024×600 | `day_z3.5_1024x600.png` | AR-10、ART-T10 |
| 04 | 白昼 | 3.5 | 768×1024 | `day_z3.5_768x1024.png` | AR-10、ART-T10 |
| 05 | 白昼 | 3.5 | 390×844 | `day_z3.5_390x844.png` | AR-10、ART-T10 |
| 06 | 白昼 | 3.5 | 320×568 | `day_z3.5_320x568.png` | AR-10、ART-T10 |
| 07 | 白昼 | 14 | 1920×1080 | `day_z14_1920x1080.png` | AR-10、ART-T10 |
| 08 | 白昼 | 14 | 1440×900 | `day_z14_1440x900.png` | AR-10、ART-T10 |
| 09 | 白昼 | 14 | 1024×600 | `day_z14_1024x600.png` | AR-10、ART-T10 |
| 10 | 白昼 | 14 | 768×1024 | `day_z14_768x1024.png` | AR-10、ART-T10 |
| 11 | 白昼 | 14 | 390×844 | `day_z14_390x844.png` | AR-10、ART-T10 |
| 12 | 白昼 | 14 | 320×568 | `day_z14_320x568.png` | AR-10、ART-T10 |
| 13 | 白昼 | 48 | 1920×1080 | `day_z48_1920x1080.png` | AR-10、ART-T10 |
| 14 | 白昼 | 48 | 1440×900 | `day_z48_1440x900.png` | AR-10、ART-T10 |
| 15 | 白昼 | 48 | 1024×600 | `day_z48_1024x600.png` | AR-10、ART-T10 |
| 16 | 白昼 | 48 | 768×1024 | `day_z48_768x1024.png` | AR-10、ART-T10 |
| 17 | 白昼 | 48 | 390×844 | `day_z48_390x844.png` | AR-10、ART-T10 |
| 18 | 白昼 | 48 | 320×568 | `day_z48_320x568.png` | AR-10、ART-T10 |
| 19 | 黄昏 | 3.5 | 1920×1080 | `dusk_z3.5_1920x1080.png` | AR-10、ART-T10 |
| 20 | 黄昏 | 3.5 | 1440×900 | `dusk_z3.5_1440x900.png` | AR-10、ART-T10 |
| 21 | 黄昏 | 3.5 | 1024×600 | `dusk_z3.5_1024x600.png` | AR-10、ART-T10 |
| 22 | 黄昏 | 3.5 | 768×1024 | `dusk_z3.5_768x1024.png` | AR-10、ART-T10 |
| 23 | 黄昏 | 3.5 | 390×844 | `dusk_z3.5_390x844.png` | AR-10、ART-T10 |
| 24 | 黄昏 | 3.5 | 320×568 | `dusk_z3.5_320x568.png` | AR-10、ART-T10 |
| 25 | 黄昏 | 14 | 1920×1080 | `dusk_z14_1920x1080.png` | AR-10、ART-T10 |
| 26 | 黄昏 | 14 | 1440×900 | `dusk_z14_1440x900.png` | AR-10、ART-T10 |
| 27 | 黄昏 | 14 | 1024×600 | `dusk_z14_1024x600.png` | AR-10、ART-T10 |
| 28 | 黄昏 | 14 | 768×1024 | `dusk_z14_768x1024.png` | AR-10、ART-T10 |
| 29 | 黄昏 | 14 | 390×844 | `dusk_z14_390x844.png` | AR-10、ART-T10 |
| 30 | 黄昏 | 14 | 320×568 | `dusk_z14_320x568.png` | AR-10、ART-T10 |
| 31 | 黄昏 | 48 | 1920×1080 | `dusk_z48_1920x1080.png` | AR-10、ART-T10 |
| 32 | 黄昏 | 48 | 1440×900 | `dusk_z48_1440x900.png` | AR-10、ART-T10 |
| 33 | 黄昏 | 48 | 1024×600 | `dusk_z48_1024x600.png` | AR-10、ART-T10 |
| 34 | 黄昏 | 48 | 768×1024 | `dusk_z48_768x1024.png` | AR-10、ART-T10 |
| 35 | 黄昏 | 48 | 390×844 | `dusk_z48_390x844.png` | AR-10、ART-T10 |
| 36 | 黄昏 | 48 | 320×568 | `dusk_z48_320x568.png` | AR-10、ART-T10 |
| 37 | 夜晚 | 3.5 | 1920×1080 | `night_z3.5_1920x1080.png` | AR-10、ART-T10 |
| 38 | 夜晚 | 3.5 | 1440×900 | `night_z3.5_1440x900.png` | AR-10、ART-T10 |
| 39 | 夜晚 | 3.5 | 1024×600 | `night_z3.5_1024x600.png` | AR-10、ART-T10 |
| 40 | 夜晚 | 3.5 | 768×1024 | `night_z3.5_768x1024.png` | AR-10、ART-T10 |
| 41 | 夜晚 | 3.5 | 390×844 | `night_z3.5_390x844.png` | AR-10、ART-T10 |
| 42 | 夜晚 | 3.5 | 320×568 | `night_z3.5_320x568.png` | AR-10、ART-T10 |
| 43 | 夜晚 | 14 | 1920×1080 | `night_z14_1920x1080.png` | AR-10、ART-T10 |
| 44 | 夜晚 | 14 | 1440×900 | `night_z14_1440x900.png` | AR-10、ART-T10 |
| 45 | 夜晚 | 14 | 1024×600 | `night_z14_1024x600.png` | AR-10、ART-T10 |
| 46 | 夜晚 | 14 | 768×1024 | `night_z14_768x1024.png` | AR-10、ART-T10 |
| 47 | 夜晚 | 14 | 390×844 | `night_z14_390x844.png` | AR-10、ART-T10 |
| 48 | 夜晚 | 14 | 320×568 | `night_z14_320x568.png` | AR-10、ART-T10 |
| 49 | 夜晚 | 48 | 1920×1080 | `night_z48_1920x1080.png` | AR-10、ART-T10 |
| 50 | 夜晚 | 48 | 1440×900 | `night_z48_1440x900.png` | AR-10、ART-T10 |
| 51 | 夜晚 | 48 | 1024×600 | `night_z48_1024x600.png` | AR-10、ART-T10 |
| 52 | 夜晚 | 48 | 768×1024 | `night_z48_768x1024.png` | AR-10、ART-T10 |
| 53 | 夜晚 | 48 | 390×844 | `night_z48_390x844.png` | AR-10、ART-T10 |
| 54 | 夜晚 | 48 | 320×568 | `night_z48_320x568.png` | AR-10、ART-T10 |
| 55 | 黎明 | 3.5 | 1920×1080 | `dawn_z3.5_1920x1080.png` | AR-10、ART-T10 |
| 56 | 黎明 | 3.5 | 1440×900 | `dawn_z3.5_1440x900.png` | AR-10、ART-T10 |
| 57 | 黎明 | 3.5 | 1024×600 | `dawn_z3.5_1024x600.png` | AR-10、ART-T10 |
| 58 | 黎明 | 3.5 | 768×1024 | `dawn_z3.5_768x1024.png` | AR-10、ART-T10 |
| 59 | 黎明 | 3.5 | 390×844 | `dawn_z3.5_390x844.png` | AR-10、ART-T10 |
| 60 | 黎明 | 3.5 | 320×568 | `dawn_z3.5_320x568.png` | AR-10、ART-T10 |
| 61 | 黎明 | 14 | 1920×1080 | `dawn_z14_1920x1080.png` | AR-10、ART-T10 |
| 62 | 黎明 | 14 | 1440×900 | `dawn_z14_1440x900.png` | AR-10、ART-T10 |
| 63 | 黎明 | 14 | 1024×600 | `dawn_z14_1024x600.png` | AR-10、ART-T10 |
| 64 | 黎明 | 14 | 768×1024 | `dawn_z14_768x1024.png` | AR-10、ART-T10 |
| 65 | 黎明 | 14 | 390×844 | `dawn_z14_390x844.png` | AR-10、ART-T10 |
| 66 | 黎明 | 14 | 320×568 | `dawn_z14_320x568.png` | AR-10、ART-T10 |
| 67 | 黎明 | 48 | 1920×1080 | `dawn_z48_1920x1080.png` | AR-10、ART-T10 |
| 68 | 黎明 | 48 | 1440×900 | `dawn_z48_1440x900.png` | AR-10、ART-T10 |
| 69 | 黎明 | 48 | 1024×600 | `dawn_z48_1024x600.png` | AR-10、ART-T10 |
| 70 | 黎明 | 48 | 768×1024 | `dawn_z48_768x1024.png` | AR-10、ART-T10 |
| 71 | 黎明 | 48 | 390×844 | `dawn_z48_390x844.png` | AR-10、ART-T10 |
| 72 | 黎明 | 48 | 320×568 | `dawn_z48_320x568.png` | AR-10、ART-T10 |

**附加截图（不计入 72 张）**：夜灯 1 张、春季 1 张、雨天 1 张；high 档冬季雪盖/夜雨/雷暴闪白/浓雾各 1 张（10 §13.2 `ART-T10`）；7 种图层切换（地形、温度、湿度、资源、疆域、威胁、物种分布）各 1 张；提交级子集 6 张（一时段 × 一缩放 × 六视口）。

---

## 5. 覆盖矩阵全表（GAP 验收用例 + 新章三组测试登记）

> 01 每条 MUST → 用例 ID 的完整表见主文件 §3.1–§3.2（W1–W6、P1–P5、H1–H7、C1–C7、E1–E7、PW1–PW6、U1–U7、S1–S6、X1–X7；X8 标非 MUST）。本表给 GAP 的完整验收用例与状态。

### 5.1 GAP-01…GAP-24 → 验收用例（全量）

| GAP | 内容（任务卡 §2.0） | 主责落点 | 26 验收用例 / 门禁 | 状态 |
|---|---|---|---|---|
| GAP-01 | 调研依据/决策记录/证据戳缺口 | 17/27/00/各章 | 26 §11 调研依据表；`T-REF-01…12`；`T-14-28` 数字戳扫描；锚点抽检（FN §10） | 已登记 |
| GAP-02 | 内容规模与量产预算 | 01/04/05/20 | `CN-13`、`PF-07`、`R-21`、`CN-08/09/12`、`T-PERF-25/31` | 已登记 |
| GAP-03 | 内容驱动路线图与工作量 | 16 | `T-MILE-01…08`、`EV-DEMO-01…05`、主文件 §1.2/§1.3 | 已登记 |
| GAP-04 | 数据 schema/继承/标签/变体/未读字段 | 02/20/23 | `CN-01`、`CN-02`、`CN-11`、`CN-12`、`CN-L1-*`、`CN-L2-*` | 已登记 |
| GAP-05 | 神话生物 12–20 种 | 05/20/21 | `CN-07`、`T-MY-07`、`R-16`、`T05-*`、`CN-L3-*` | 已登记 |
| GAP-06 | 文化/宗教/语言/王朝 | 06/08/21/22 | `H-33/H-34/H-35`、`S-04/S-05`、`T-HS-21`、`T-MY-05` | 已登记 |
| GAP-07 | 市场/财政 | 08 | `H-25/H-26/H-27/H-28`、`S-04`、`bench_price_200x8` | 已登记 |
| GAP-08 | 神话数据驱动状态表 | 05 | `R-16`、`T-MY-07`、`CN-07`、`T05-16…23` | 已登记 |
| GAP-09 | 寻路/调度规模化 | 09 | `PF-04`、`T-PERF-07/24`、`FT-11`、`bench --path-bench`、`P-01…P-24` | 已登记 |
| GAP-10 | 战斗/健康/疾病/温度 | 06 + 08 + 26 | `H-01…H-13`、`T28`、`T-HZ-14…15`、`T-CV-01…06`、`FT-16` | 已登记 |
| GAP-11 | 地图工具/编辑器导入导出 | 03 §7 + 26 | `T-WG-13`、`v2_rehydro`、`R-01/R-02`、`T-WG-27…40` | 已登记 |
| GAP-12 | 天气/灾害/神话/神力 | 21/04 | `T-WX-01…08`、`T-HZ-01…20`+子族、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（81 条，FN §2.11） | 已登记（21 已落盘） |
| GAP-13 | 远区积分/观察者/LOD | 13/04 | `DA-07/08/11`、`T-PERF-13…18`、`SA-07`、`observer_consistency_100t` | 已登记 |
| GAP-14 | 美术标杆/高精度/动画/图标 | 10/11/25 | `AR-01…AR-20`、`ART-T01…T27`、`M25-*`、`R-22` | 已登记 |
| GAP-15 | 内容量产质量门 | 14/20/26 | `CN-01…CN-14`、`R-21/R-24`、`CN-L1/L2/L3`、`CN-PERF-*`、`T-14-20…24` | 已登记 |
| GAP-16 | LLM 叙述层 | 24 | `LLM-T01…T24`、`M-24-01…12`（可选、非 MUST） | 已登记 |
| GAP-17 | 渲染工程（帧字段单一来源/缓存失效） | 10/25 | `R10-FC-01/02`、`R10-CACHE-01`、`ART-T01/T19`、`AR-01/AR-02` | 已登记 |
| GAP-18 | demo 验证与多轮迭代 | 16/14/26 | V0–V4 剧本、`EV-DEMO-01…06`、`OE-01…03`、`T-14-25/26`、`FT-16` | 已登记 |
| GAP-19 | 存档迁移 | 12 | `DA-09`、`FT-07/08/15`、`migrate_all_samples`、`M-12-06/07`、`CN-10` | 已登记 |
| GAP-20 | 宏观历史与涌现叙事 | 22 | `T-HS-01…40`、`S-01…S-05`、`ST-10` | 已登记 |
| GAP-21 | 参考资料/学习清单/启动提示词 | 17/18 | `T-REF-01…12`、`T-18-01…10` | 已登记 |
| GAP-22 | 复盘记录最小复现 | 15/27 | `LS-01…10`、`T-14-28` | 已登记 |
| GAP-23 | 文档 owner/修订流程/唯一最高指引 | 00/27 | 00 变更记录/owner 表 + 本章 §2.1 编号规则 | 已登记 |
| GAP-24 | Mod 加载器产品化 | 23 | `MP-T*`、`MOD-T*`、`HK-T*`（可选、非 MUST） | 已登记 |

### 5.2 新章 19–25 三组测试全量登记（每组 ≥3 类：正/反/边界）

| 新章 | 测试族（全量 ID） | 正 / 反 / 边界 | 基准 / 回归种子 | 现状 |
|---|---|---|---|---|
| 19 | `T-ELEM-01…26`（26 条） | 正 01–18；反 19–23；边界 24–26 | 9 项 `bench-elem-*` + `bench-step`；7 种子 3271/135/136/4096/8191/12345/7 | `[未运行]` |
| 20 | `CN-L1-01…04`、`CN-L2-01…09`、`CN-L3-01…13`、`CN-SMOKE-01…03`、`CN-DA-01…04`、`CN-REL-01…03`、`CN-PERF-01…04`、`T-20-01…12` | 12 条关键规则各触发/阻止/迟到失败（20 §11.2）；`T-20-*` 含反例/边界 | 内容档缩放 `bench --content c0/c1/c2`；`CN-PERF-*`；种子 135/136/3271 | `[未运行]`（`content-schema` 部分 `[原型通过]`，EV-P29…P32） |
| 21 | `T-WX-01…08`、`T-HZ-01…20`+A/D/L/P、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`（81 条） | 每 `PowerId`/`HazardKind` 三组（触发/阻止/迟到失败）；不变量与回放 | `T-PF-01…08`；`hazard-run`/`faith-run`；种子 135/136/3271 + `HZ_SEED_BASE` | `[未运行]`（`weather-elem-bench` 原型，EV 待登记） |
| 22 | `T-HS-01…40`（含 `05b`、`16a–l`） | 各条含正/反/边界；12 条故事模式正/反/边界夹具 | `bench_chronicle_compact` 等；S0–S4（`S-01…S-05`） | `[未运行]` |
| 23 | `MP-T01…T24`、`MOD-T01…T32`、`HK-T01…T12`、`I-NET-1…9`、`I-HOOK-1…3` | 联机/Mod 各自三组；`net-loopback` | 不新增预算行；`C-04/GATE-15`（可选，非 MUST） | `[未运行]` |
| 24 | `LLM-T01…T24`、`M-24-01…12` | `LLM-T01…T24` 含录制回放/`test_mode`/schema 违规/超时 fallback/预算熔断/并发 | `--llm-replay`；`no_llm_default_run`（可选，非 MUST） | `[未运行]` |
| 25 | `ART-T01…T27`、`M25-pos-01…05`、`M25-neg-01…07`、`M25-edge-01…07`、`M25-baseline-01`、`M25-hd-02`、`M25-fx-01…04`、`M25-artgen-01…05`、`M25-artqa-01…06`、`M25-normal-01`、`M25-credits-01`、`FX F1–F9`、`Q1–Q17` | 正 5 / 反 7 / 边界 7（25 §13.2） | `make art-check`/`make art`/`make art-accept`；`pack_atlas --report` | `[未运行]`（`pixelfx` EV-P33…P35、`render-demo` EV-P17…P24） |

---

## 6. 输出格式：`MetricsReport` 样例与必填字段（owner 14 §4.4）

> 字段以 14 §4.4 为准；本章只给样例。缺任一必填字段视为无效报告，不得登记 EV-P（13 §8.3 / 14 §11.2）。所有数值字段须 `is_finite`。

```json
{
  "schema_version": 1,
  "git_sha": "<40 hex>", "data_hash": "<hex>", "content_hash": "<hex>", "rule_hash": "<hex>",
  "seed": 3271, "map": "1024:Watershed", "ticks": 1000, "mode": "scenario", "content_tier": "C1",
  "step_ms": {"p50": 0.0, "p95": 0.0, "p99": 0.0, "max": 0.0},
  "throughput_sps": 0.0, "speed_requested": 10, "speed_achieved": 0.0,
  "peak_mib": 0.0, "save_bytes": 0, "host": {"renderer": "...", "gpu": "...", "cpu": "..."},
  "software_renderer": false, "warmup": 200, "batch": 1, "threads": 1,
  "fixture_path": "demos/v1_first_power.ron", "fixture_sha256": "<hex>", "test_name": "v1_first_power",
  "hash_cadence": {"state_hash_every_ticks": 1, "state_hash_periodic_ticks": 50, "world_hash_every_ticks": 400},
  "process": {
    "ai_evals_per_tick": 0, "rules_evaluated_per_tick": 0,
    "path_requests_issued": 0, "path_requests_completed": 0, "path_requests_unknown": 0, "path_requests_pending": 0,
    "path_ms_p95": 0.0, "flow_fields_built": 0,
    "entities_by_tier": {"L0": 0, "L1": 0, "L2": 0, "L3": 0},
    "active_chunks": 0, "spatial_rebuilds": 0, "deferred_evals": 0,
    "elem_active_cells": 0, "elem_backlog": 0, "weather_cover_blocked": 0, "hazard_budget_exceeded": 0,
    "alloc_per_step": {"p95": 0, "max": 0}
  },
  "invariants": {"population": true, "custody": true, "species": true, "nutrition": true,
                 "reservation": true, "spatial": true, "identity": true, "details": []},
  "audit_violations": 0
}
```

**`TraceEvent` 行样例**（`trace.jsonl`，只追加；`Fact` 与 `Narrative` 标志分离）：

```json
{"tick": 240, "phase": 6, "seq": 17, "kind": "PowerUsed", "actor": "Player", "target": "Cell(512,512)", "reason": "volcano", "candidates": [], "denied_reason": null, "parent_event_id": null, "cause_event_id": 42, "is_fact": true, "is_narrative": false}
```

**`FirstDivergence` 五项**：`observer, tick, action, event, resource_delta`。**阶段/部件级取证**（12 §10.3 `.wbd`）：`meta.json` 的 `tick, phase, part, entity, a_hash, b_hash`（另有 `world_id, seed, rule_hash, content_hash, build_hash, proto`），配 `a.state`/`b.state`、`hash_reports.jsonl`、`commands.bin`；字段级差异见 `hash_reports`/`diff` 工具输出。

**输出目录结构**：

```text
<out>/
  trace.jsonl
  events.jsonl
  metrics.json
  asserts.txt
  manifest.json        # build / git_sha / data_hash / fixture_sha256 / host / 命令原文
  screenshots/
    <name>_<tick>_<zoom>.png
```

**`asserts.txt` 建议格式**：每行 `PASS|FAIL <case_id> <name> | <detail>`；首失败行附 `FirstDivergence{...}` 与复现命令。

---

## 7. `ScenarioFile` RON 样例（owner 14 §4.3；字段名以 14 为准）

```ron
// demos/v1_first_power.ron（样例；字段名以 14 §4.3 Schema 为准；别名 v1_demo）
ScenarioFile(
  name: "v1_first_power",
  rng_seed: 3271, scenario_salt: 0,
  size: 1024, style: "Watershed", content_tier: C1,
  commands: [
    CommandSeq(tick: 0,   issuer: Scenario, kind: "SetSpeed", params: { speed: 10 }),
    CommandSeq(tick: 10,  issuer: Player,   kind: "Power",    params: { power: "Lightning", center: [512, 512] }),
    CommandSeq(tick: 200, issuer: Player,   kind: "Save",     params: { path: "out/v1.save" }),
    CommandSeq(tick: 201, issuer: Scenario, kind: "Load",     params: { path: "out/v1.save" }),
  ],
  ticks: 1000,
  assertions: ["EV-DEMO-02", "DA-06", "SA-01", "SA-02"],
  expect_events: [EventPattern(kind: "PowerUsed", at_most: 1), EventPattern(kind: "PowerRefused", at_most: 0)],
  metrics: ["population", "inventory", "events", "world_hash", "state_hash"],
  screenshots: [ShotSpec(tick: 100, zoom: ZoomTier::Mid, period: Period::Day, quality: Quality::High)],
  checkpoints: [200, 400, 800, 1000],
)
```

**`v0_slice.ron` 骨架（示意）**：

```ron
ScenarioFile(
  name: "v0_slice",
  rng_seed: 7, scenario_salt: 0,
  size: 512, style: "Watershed", content_tier: C0,
  commands: [
    CommandSeq(tick: 0,   issuer: Scenario, kind: "Spawn",   params: { kind: "person", count: 6, center: [256, 256] }),
    CommandSeq(tick: 24,  issuer: Player,   kind: "Power",   params: { power: "Lightning", center: [260, 260] }),
    CommandSeq(tick: 120, issuer: Player,   kind: "Save",    params: { path: "out/v0.save" }),
    CommandSeq(tick: 121, issuer: Scenario, kind: "Load",    params: { path: "out/v0.save" }),
  ],
  ticks: 240,
  assertions: ["EV-DEMO-01", "OE-01", "DA-06", "AR-11"],
  expect_events: [EventPattern(kind: "PowerUsed", at_most: 1)],
  metrics: ["population", "inventory", "events", "world_hash", "state_hash"],
  screenshots: [ShotSpec(tick: 120, zoom: ZoomTier::Near, period: Period::Day, quality: Quality::High)],
  checkpoints: [120, 240],
)
```

**`ignite_to_realm.ron` 骨架（示意；S0–S4 断言由 `scenario_asserts.ron` 引用 `S-01…S-05`）**：

```ron
ScenarioFile(
  name: "ignite_to_realm",
  rng_seed: 3271, scenario_salt: 0,
  size: 1024, style: "Watershed", content_tier: C1,
  commands: [],
  ticks: 40000,
  assertions: ["S-01", "S-02", "S-03", "S-04", "S-05", "SA-01", "SA-02", "SA-03", "SA-04", "SA-07", "ST-10", "ST-12"],
  expect_events: [EventPattern(kind: "RealmFell", at_most: 1)],
  metrics: ["population", "inventory", "species", "nutrition", "events", "chronicle", "world_hash"],
  screenshots: [],
  checkpoints: [400, 800, 4000, 16000, 40000],
)
```

> 命令序列语义：`CommandKind` 与 `Command` 字段以 12 §5 与 `〔R0:C-03/TYPE-15/16〕` 为准；`Receipt` 见 `〔R0:C-03/TYPE-06〕`；暂停/倍速只影响何时 hash 不改 hash（12 §10.2）。`assertions[]` 引用本章用例 ID；未登记 ID 视为未定义（14 §4.3）。

---

## 8. 故障注入明细与自检

- **定义**：见主文件 §7（FT-01…FT-16 全表）；注入方式与不变量 owner 14 §8；每条须绑定注入点（阶段/tick）、被观察的不变量名、期望失败文本（含 `FirstDivergence` 或 `InvariantReport.details`）。
- **`assert_fault_is_caught`**（14 §2.6）：对每条故障断言至少一条不变量/断言失败；未捕获即测试自身失败（「断言无效」），不得当作世界正确。
- **独立/全集命令**：`wb_headless fault --inject <name>`、`wb_headless fault --all`；失败保留种子、检查点与完整命令；损坏档进 `quarantine`，原档字节不变、进程不 panic。
- **混沌**：`wb_headless chaos --seed <s> --steps <n>`（随机命令流/地形编辑/死亡出生/读档续跑/LOD 切换/请求风暴）；同种子两次终态 `world_hash` 相同（`T-14-19`）；只放 nightly 与发布前。
- **损坏存档 8 类**（12 §13.2）：翻转 1 字节、截断、伪造段长、改 RLE run、重复 ID、悬空引用、高版本、缺段；与 FT-08/FT-15 互引。
- **新增故障**：试玩/线上发现的新故障类必须追加为 FT-17+ 并登记本章（14 D-14-08）。

---

## 9. 改动清单（本章新建 + 对相邻章的接口/移交）

### 9.1 新建文件

| 文件 | 说明 |
|---|---|
| `从零开始的全新worldbox文档大全（也是最初的草案）/26-Demo与逻辑验证用例集.md` | 主文件（新建；统一骨架 §0–§14 + 读完必须能回答） |
| `从零开始的全新worldbox文档大全（也是最初的草案）/26-Demo与逻辑验证用例集.fusion-notes.md` | 本文件（FN-26） |
| `synthesis/blueprint/r1-changes/CH-26.md` | R1 变更记录（新建） |
| `synthesis/blueprint/CHANGES-R1.md` | 表末追加一行（仅追加） |
| `synthesis/blueprint/INBOX.md` | 末尾追加跨章冲突/待裁决条目（仅追加） |

### 9.2 相对 26 种子（DEMO_VALIDATION_PLAN）的实质改写

| 项 | 种子（旧） | 本章（新） | 原因 |
|---|---|---|---|
| 主编号 | V1–V6 为 26 主编号、V0–V4 作别名 | **V0–V4 唯一主编号**（16 章），旧 V1–V6 仅历史别名 + 场景名 | M-08-1 |
| 旧验证门 | M0–M6（7 门） | 归并到 16 的 `M/C/A/V` 与 14 的 `GATE-*`；不再作门禁名 | 16 §1.4 唯一 owner |
| `EV-DEMO-xx` | 6 条 demo 聚合（V1–V6） | 用例前缀；01–05 = V0–V4；06 = R-SA 六主题聚合（`06a…06f`，R2 早期统一口径，O-26-01 已裁） | M-08-1；14 §10.2；16 §1.4；r2-early-review-0026 X-37 |
| 输出文件名 | `events.log`、`asserts.txt` 自由格式 | `events.jsonl` 规范名（`events.log` 别名）+ `asserts.txt` + `manifest.json` | 14 D-14-10；O-14-03 |
| 故障注入 | 只列 8 种（FT-01…08） | FT-01…FT-16 + 混沌 + `assert_fault_is_caught` | 14 D-14-08 |
| 确定性哈希 | 未区分 `StateHash`/`world_hash` 节奏 | `StateHash` 每 tick/阶段 + 周期 50 tick；全图 `world_hash` 每 400 tick/命令驱动（`HashCadence`）；禁每 50 tick 全图 | M-08-2；12 §13.3 |
| 内容档口径 | C0 40/1,000 → C1 150/5,000 → C2 300+/10,000+ | 容量 C0/C1/C2=40/150/300+；里程碑门槛 40→≥120→300–500；规则 20k–50k（C2 基准 ≥10k、20k 达标线） | M-01 |
| 21 章用例 | 种子 §3.3 列 58 条（T-WX/HZ/PW/MY/PF） | 21 章落盘后 81 条（新增 T-HZ-A/D/L/P 子族、T-PW-11…14、T-MY-14、T-CV-01…06、T-PF-08）逐行登记为 `WX-xx` 族 | 21 章 FN §6；主进程 2026-12-18 提示 |
| 横切编号 | DA-01…15、CN-01…12、AR-01…16、FT-01…16、S-01…05、OE-01…03 | 扩为 DA-01…20、SA-01…14（新）、PF-01…17（新）、CN-01…14、S-01…05+ST-06…12、AR-01…20、FT-01…16、OE-01…03、EV-DEMO-01…06 | 任务卡 §2.27 必含子集；14 命名空间 |

### 9.3 对相邻章的接口 / 移交（已写入 INBOX 末尾）

- **14 章**：`EV-DEMO-06` 口径（O-26-01，R2 早期统一为 26 方案）；`HashCadence` 引用；`SA-xx` 前缀（O-26-04）；`events.jsonl`/`asserts.txt` 目录模板（O-26-05）；`T-31` 保留说明（O-26-13）。
- **16 章**：V3/V4 名称统一（O-26-02，16/14 已对齐）；`EV-DEMO-06` 六主题映射（R2 早期已改）；1000 年 CI 口径（O-26-06）。
- **12 章**：`HashCadence` 结构与默认值（O-26-03）；`world_hash` 每 400 tick/命令驱动写入 §8/§13。
- **21 章**：81 条已登记（`WX-xx` 族，原号保留）；`M-21-01…14` 覆盖已入 §3.3；21 章无需改号。
- **13/19/09**：原型 EV-P 登记（O-26-07 已关闭；13 原型 EV-P36–P87）；2b/PathQueue 预算冲突（O-26-08）。
- **20 章**：`CN-01…14` ↔ `CN-L1/L2/L3-*` 映射确认（O-26-11）；`EV-DEMO-06f` 与 `CN-14`/`R-24` 边界（O-26-14）。
- **10/25**：截图缩放/滞回/驱动族（O-26-10）；`ART-T10` 容差复核；M-10 连续缩放基准；M-11 多尺度 demo 用例（O-26-15，R3）。
- **27 章**：`WX-xx` 别名表（O-26-12）；`SA-xx` 前缀说明（O-26-04）；`T-31` 说明（O-26-13）；26 开放问题 `O-26-01…15`（新增 O-26-15）。

### 9.4 未改动（明确声明）

- 未修改 `repos/`、`reports/`、`web_refs/`、其他草案章节、`synthesis/` 其他文件（除 `r1-changes/CH-26.md`、`CHANGES-R1.md` 追加行、`INBOX.md` 追加条目）、`workspace/state/` 状态文件。
- 未新建 `.agents/notes/`（默认由主进程合入时从章内 `## 决策记录` 摘取生成）。

---

## 10. 锚点抽检表（≥10 条，已核对存在性）

| # | 锚点 | 核对内容 | 用于 |
|---:|---|---|---|
| 1 | `01-需求与约束.md` §8.1/§11.1 | demo 定义（四类产物）、`R-01…R-25` 表 | 主文件 §1.1、§2.15 |
| 2 | `14-测试与验证策略.md` §4.3/§4.4 | `ScenarioFile`/`MetricsReport`/`TraceEvent`/`FirstDivergence` | 主文件 §8、FN §6/§7 |
| 3 | `14-测试与验证策略.md` §8.1/§10.2/§11.1 | FT-01…FT-16 表；V0–V4 表；CI 阶段表 | 主文件 §1.2、§7、§9 |
| 4 | `16-里程碑路线图.md` §1.4/§2.4/§4 | V0–V4 定义；V 组卡；通用 DoD 10 条 | 主文件 §1.2、§1.5 |
| 5 | `16-里程碑路线图.md` §9.1 | `MUST-16-01…09` 与 `T-MILE-01…09` | 主文件 §3、FN §2.8 |
| 6 | `13-性能工程与基准.md` §1.3/§8.1/§8.3/§13.1 | `PB-01…PB-10`、`bench_*`、`BenchReport`、`T-PERF-01…32` | 主文件 §4、FN §3 |
| 7 | `12-确定性存档与重放.md` §10.2/§10.3/§13.3 | NWRP v1、`.wbd`、存档上限与 `world_hash` 成本 | 主文件 §8、§10 |
| 8 | `21-天气灾害与神话神力.md` §验收与测试 + `21-…fusion-notes.md` §6 | 81 条用例与 `M-21-01…14` | FN §2.11、主文件 §3.3 |
| 9 | `22-宏观历史与涌现叙事.md` §11/§14 | `T-HS-01…40`、`M-22-01…22` | FN §2.12、主文件 §3.4 |
| 10 | `19-元素与网格物理.md` §11/§14 | `T-ELEM-01…26`、`M-19-01…15` | FN §2.1、主文件 §3.4 |
| 11 | `20-内容数据大全-生物图鉴与交互规则.md` §11/§14 | `CN-L1/L2/L3-*`、`T-20-01…12`、`MUST-20-01…12` | FN §2.9/§2.10 |
| 12 | `23-多人联机与Mod架构.md` §12 | `MP-T01…T24`、`MOD-T01…T32`、`HK-T01…T12`、`MM-23-01…12` | FN §2.13 |
| 13 | `24-LLM叙述层可选架构.md` §13 | `LLM-T01…T24`、`M-24-01…12` | FN §2.14 |
| 14 | `25-美术素材规格与像素动画管线.md` §13 | `ART-T01…T27`、`M25-*`、`FX F1–F9`、`Q1–Q17` | FN §2.5 |
| 15 | `10-渲染与像素美术.md` §13.1/§13.2 | `R10-*`、`ART-T01…T27`、截图矩阵口径 | 主文件 §5、FN §2.5/§4 |
| 16 | `11-UI与图标设计规范.md` §12.1/§12.2 | `M-11-01…16`、图标门禁 | FN §2.5 |
| 17 | `CONTRACTS-R0.md` v0.3.1 `C-04/STG-*`、`PATH-01`、`GATE-01…15`、`SAVE-00..22`、`R0-OPEN-11` | 预算/配额/门禁/段号/未登记原型 | 主文件 §4、§8、FN §3 |
| 18 | `evidence-ledger.md` v1.3 §7.2 | EV-P01…EV-P87 表；EV-P88+ 预留 | 主文件 §4.2、FN §3.2/§3.3 |
| 19 | `prototype-results.md` §sim-core/§render-demo/§script-bench/§content-schema/§pixelfx + `prototype-results-{save,weather-elem,ai,economy,worldgen,render-ext,lod,net,ecosystem,multiscale}.md` | 原型路径与口径（未登记原型只列名/路径） | 主文件 §1.6/§4.2、FN §3.3 |
| 20 | `SHARED_CONTEXT.md` §9 M-01、§10 M-07、§11 M-08-1/M-08-2、§12 M-09（T-31/T-32）、§13 M-10、§14 M-11 | 裁决与口径 | 主文件 §0/§1.2/§1.4/§2.1/§3.2/§5/§8 |

> 抽检结论：20/20 锚点文件与节标题存在（2026-12-18 R2 早期修订后本机回读）；R0 v0.3.1 行号以 `〔R0:C-0x/行号〕` 语义引用（不写死物理行号）；已登记原型数字均带 `[原型未迁移]` 与路径；未登记原型 12 批仅列名/路径、不引数（`R0-OPEN-11`；r2-early-review-0026 V-31 已修）。

---

*FN-26 完。主文件与 FN 的冲突以主文件与 owner 章（14/16/13/12/R0）为准；新增条目请走 INBOX。*

