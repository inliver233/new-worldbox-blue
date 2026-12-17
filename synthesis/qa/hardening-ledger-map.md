# Hardening Backlog ↔ ARCH_HEALTH_PATROL_LEDGER 双向映射（HB ↔ H）

> 来源：`synthesis/blueprint/HARDENING_BACKLOG.md`（HB-001…，111 条）+ `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-01…H-52）。
> 生成：state steward（2026-12-18 深夜）；只读映射，不改动两份源文件编号。映射依据 HB 行「来源/摘要」中的 A–G 线编号（A-P0-x/B-P0-x/…/P1 线组/C-xx/D-xx）与显式 H-xx 引用；未显式引用的 HB 列在「未映射」，待后续补链。

## 0. 概览

| 指标 | 数 |
|---|---:|
| HB 条目总数 | 111 |
| 已映射到 ledger H 的 HB | 76 |
| 未映射 HB（无显式 H/线编号引用） | 35 |
| 被 HB 引用的 ledger H 条目 | 19 |
| ledger H 条目中未被 HB 覆盖 | 33 |

- 未映射 HB：HB-021、HB-023、HB-042、HB-053、HB-054、HB-062、HB-063、HB-068、HB-077、HB-080、HB-081、HB-082、HB-083、HB-084、HB-085、HB-088、HB-089、HB-090、HB-091、HB-092、HB-093、HB-094、HB-095、HB-097、HB-098、HB-099、HB-100、HB-102、HB-103、HB-105、HB-106、HB-107、HB-108、HB-109、HB-110
- 未被 HB 覆盖的 H：H-01、H-06、H-07、H-08、H-10、H-12、H-13、H-17、H-19、H-22、H-23、H-24、H-25、H-26、H-27、H-28、H-29、H-37、H-38、H-39、H-40、H-41、H-42、H-43、H-44、H-45、H-46、H-47、H-48、H-49、H-50、H-51、H-52

## 1. HB → H 映射表（按 HB 编号）

| HB | 摘要 | 类别 | 来源（原文缩写） | 映射 H |
|---|---|---|---|---|
| HB-001 | Layer/Cell 类型单一化 + wb_path 切换（含 Ord 主序与 A* 金值重录） | 架构 | A-P0-3/P0-5、B-P0-3、C-03 | H-03、H-05、H-09、H-32 |
| HB-002 | Phase/Q12/Command/FirstDivergence 同名异义消重 | 架构 | A-P0-3、B-P0-3、C-03 | H-03、H-09、H-32 |
| HB-003 | 时间常量与 CHUNK/CHUNK_CELLS 双定义单一来源 | 架构 | B §1.4、C-03 | H-31、H-32 |
| HB-004 | wb_sim::ai 平行 DSL 改走 wb_data::dsl + wb_api::Intent（删 44 条硬编码 RULES） | 架构 | A-P0-4、B-P1-1、C-02（C-13 TODO(merge) 24 条） | H-04、H-31、H-32 |
| HB-005 | PassGrid 归属裁决与 WorldMap 真实适配（wb_api::path 或 wb_sim newtype） | 架构 | A-P0-5、B §1.6 | H-05、H-31 |
| HB-006 | 内容硬编码迁 wb_data（econ/life/wx/story 表 + freq.ron 解析归 wb_data） | 架构 | A-P1-3、B-P1-1、A-P0-4 D2 | H-04、H-30、H-31 |
| HB-007 | wb_data::load 去 std::fs → ContentSource trait + 宿主 FsContentSource（多根  | 架构 | A-P1-2、B §2.2 | H-30、H-31 |
| HB-008 | SaveCodec/WorldSnapshot/ReplayStore trait + SaveSectionProvider 接入 Sav | 架构 | B-P1-2、A-P1-8 | H-30、H-31 |
| HB-009 | wb_render 职责收窄：audio/atlas feature 化 + Renderer/RenderFrame/RenderBack | 架构 | A-P1-7、B-P1-7 | H-30、H-31 |
| HB-010 | 事件/编年史模型统一 ChronicleView/ChronicleItem（story/poli/save/timeline 归并） | 架构 | B-P1-11、A-P1-11 | H-30、H-31 |
| HB-011 | 空壳依赖边登记 docs/HOLLOW_EDGES.md + 到期清理（约 15 条） | 架构 | A-P1-1、C-06 | H-30、H-32 |
| HB-012 | wb_api 通配重导出改显式清单 + content newtype 字段私有化 + WB_API_VERSION 语义化 | 架构 | A-P1-10、C-04 | H-30、H-32 |
| HB-013 | pub 面收窄审计（pub fn 2,300 vs pub(crate) fn 37；wb_sim 1,613 pub 项） | 架构 | A-P1-14、C-04 | H-30、H-32 |
| HB-014 | 错误类型统一（SaveError 结构化、StampError/LifeAuditError Display+Error、CondError | 架构 | A-P1-9、C-05、B-P1-6 | H-30、H-31、H-32 |
| HB-015 | wb_api 契约补全（CommandKind 动作类、PowerEffects/Resolution/PreviewState 字段、En | 架构 | A-P1-10、B-P1-5 | H-30、H-31 |
| HB-016 | 日志/诊断规范落地：零依赖 log trait + --log-level 或修订 DEV_STANDARDS §7 | 架构 | C-10 | H-32 |
| HB-017 | crate README ×13 + 全 crate #![warn(missing_docs)] + cargo doc -D warni | 架构 | A-P1-13/P2-9、C §4.1/P2-12 | H-30、H-32 |
| HB-018 | ADR/决策记录 game/docs/DECISIONS.md（或 adr/）+ 头注 docs/*.md 引用存在性脚本 | 架构 | C-18 | H-32 |
| HB-019 | 别名清理（WorldGrid/CommandEnvelope/worldgen vs r#gen/wb_save 双重 pub use） | 架构 | A-P2-4、C-03 | H-32 |
| HB-020 | wb_app 公共面 demo 外移（DemoWorld/generate_atlas/SceneFrame/build_scene → e | 架构 | A-P2-2、B-P2-8、C-14 | H-32 |
| HB-021 | 几何类型归属统一（wb_path::Rect/wb_api::Aabb/wb_render::Vec2/atlas Rect）+ CoreE | 架构 | B-P2-11 | — |
| HB-022 | 跨分支/同名类型 owner 复核（HazardKind/IgniteCause/Settlement/LifeEvent/Chronicl | 架构 | A-P1-11 §1.6 | H-30 |
| HB-023 | wb_mod 残留 P3（ReloadPolicy 默认值、ModsSection 重导出、段 17 CODEC_VERSION、段 20  | 架构 | impl-review-i2-wbmod P3 | — |
| HB-024 | R0 v0.3.2 新勘误实现承接：18C 三子块 + 16B ecology_state + 段 10 游标 + StageSeeds[1 | 架构 | H-21、F-P1-15、R0 v0.3.2 | H-21、H-35 |
| HB-025 | 替换演练制度化（新增页面/换 UI 后端/换音频后端不改内核；每里程碑 1 次并留记录） | 架构 | A §2.3、G-P1-09、B §3.4 | H-30、H-31、H-36 |
| HB-026 | HookHost/Mod 钩子 H01–H19 接入 dispatch 与 Fact::ModFault | 架构 | A §2.3 | H-30 |
| HB-027 | 存量生产 unwrap/expect/panic 红线清理（serialize_ron→Result、try_smoke_scenarios | 质量 | C-01、H-11、D-20 | H-11、H-33 |
| HB-028 | #[allow(...)] 治理（补 reason =、删冗余、模块级局部化、4 处疑似冗余核销） | 质量 | C-02、D-14、E-P2-E3 | H-32、H-33 |
| HB-029 | wb_data::validate 拆分（3,978 行；validate_creature 1,076 行） | 质量 | C-08、A-P2-1 | H-32 |
| HB-030 | wb_headless scenario_file/report 拆分（1,624 + 1,525 行） | 质量 | C-08、B-P1-9 | H-31、H-32 |
| HB-031 | wb_sim 巨型文件拆分（freq.rs 1,132、ai/rules.rs 2,515、story/event.rs 2,096、lif | 质量 | C-08、B-P1-9 | H-31、H-32 |
| HB-032 | wb_save::container/wb_mod overlay/patch 拆分 + ApplyCtx/CheckCtx/FlowCon | 质量 | C-08、B-P1-9 | H-31、H-32 |
| HB-033 | mix64 同名异义改名（wb_data::index::mix64→mix64_gamma）+ generator RNG 标 proto | 质量 | C-03 | H-32 |
| HB-034 | wb_sim::ai 本地 Q12 助手/常量去重（Q12_ONE/q12_mul/Q12/Q12_MAX）→ wb_core::Q12 | 质量 | C-03 | H-32 |
| HB-035 | 测试夹具/烟测辅助去生产库（TestSim、wb_data::generator、try_smoke_scenarios、SmokeScen | 质量 | C-09、A-P1-8、D-18 | H-30、H-32、H-33 |
| HB-036 | #[must_use] / #[non_exhaustive] 覆盖审计与补齐 | 质量 | C-16 | H-32 |
| HB-037 | 魔数与单位常量命名（COORD_STRIDE、Q12 默认需求、热路径 4096/32/65536） | 质量 | C-17 | H-32 |
| HB-038 | TODO 预算与归类清理（TODO(v0.3) 41、TODO(merge) 24、其他 5） | 质量 | C-13、E-P2-E4 | H-32 |
| HB-039 | 基准产物入库清理：55 个 crates/*/results/*.txt（167 KB）移出 git + bench 默认输出 target | 质量 | C-20、E §3.1 | H-32、H-34 |
| HB-040 | 根 LICENSE 落盘 + Cargo.toml license 元数据/publish=false 明确 | 质量 | C-21、E2-26 | H-32 |
| HB-041 | 函数/参数阈值 ratchet（单函数 ≤60 行、参数 ≤7；新增阻断 + 存量基线清单） | 质量 | C-08、C-04 | H-32 |
| HB-042 | wb_world::edit rehydro flow_level 语义统一（步数 vs 汇流量等级）并补 gen→edit→rehydro | 质量 | impl-review-i1-wbedit P1-2 | — |
| HB-043 | 18A 解码分配先于载荷下界检查（D-10：14 B 载荷声明 4096² 先分配 ~258 MiB） | 稳定 | D-10 | H-33 |
| HB-044 | 全容器 fuzz 式变异/截断回归（D-11：容器头/TOC/meta/实体/事件/18B/18D/回放/迁移） | 稳定 | D-11 | H-33 |
| HB-045 | D-15 余项：Cell::at 静默 as u16 截断、bilinear_i16(l=0) 下溢/越界 | 稳定 | D-15 | H-33 |
| HB-046 | D-17 let _ = 静默丢错（elem/step、wb_app main 的 create_dir_all/remove_file） | 稳定 | D-17 | H-33 |
| HB-047 | 生产 unix_millis_now 死代码删除 + wb_narrative::value::Parser::expect 改名 expe | 稳定 | D-18、C-01 | H-11、H-33 |
| HB-048 | 长跑/压力/边界测试补齐（ai n_slots/from_positions 极值、edit STAMP_MAX_*、audio direc | 稳定 | D §9.4 | H-33 |
| HB-049 | wb_world::gen::hash 切 wb_core::blake3 + GEN_VERSION bump + 金值重录（M-14 余 | 稳定 | A-P1-5、H-20、T-next-02 | H-20、H-30 |
| HB-050 | wb_data 去外部 blake3 =1.8.9 依赖，改 wb_core::blake3（M-14 余项） | 稳定 | A-P0-2、C-07、H-20 | H-02、H-20、H-32 |
| HB-051 | wb_narrative 改 wb_core::blake3 + value 内部化 | 稳定 | A-P1-6、C-07 | H-30、H-32 |
| HB-052 | wb_headless 占位哈希 FNV-1a 128 / SimDriver::state_hash()->u64 → 真实 StateH | 稳定 | A-P1-4、E-P0-E2 | H-15、H-30 |
| HB-053 | wb_render::lighting::SeasonTint 四季色偏与 10 §5.6 表对齐 | 稳定 | impl-review-i5-wbrender P1-1 | — |
| HB-054 | wb_sim::life P1-1/P1-2 复核（非户主继承/季评估上限 64 无游标顺延） | 稳定 | impl-review-i6-life P1 | — |
| HB-055 | wb_mod / wb_net release overflow-checks 补齐 | 稳定 | D-07 余项、C-06 | H-32、H-33 |
| HB-056 | 性能回归 harness（perf_regression.rs + thresholds.json 32 项）合并并接入 CI/nightl | 测试门禁 | E-P1-E2 | H-34 |
| HB-057 | 合并 runbook §5 加 deps/unsafe/CI 绿/bench 回归 + merge 报告门禁矩阵模板 | 测试门禁 | E-P1-E3、E-P0-E1 尾 | H-14、H-34 |
| HB-058 | 确定性/金值覆盖：1T vs 8T 真实内核、CI windows+ubuntu L2 矩阵、worldgen 金值钉值、真实 sim 续跑 | 测试门禁 | E-P1-E4 | H-34 |
| HB-059 | verify_all 策略：必需项 SKIP→FAIL、--fast 记 PASS_WITH_SKIP、WARN 预算、spec 更新（im | 测试门禁 | E-P0-E3 尾、F-P1-16 | H-16、H-35 |
| HB-060 | 测试组织：tests/common/wb_testkit 统一夹具、data_dir() 去 6 处重复 | 测试门禁 | E-P2-E7、C-15 | H-32 |
| HB-061 | 测试命名/层前缀规范 + docs/TESTING.md 同步 | 测试门禁 | E-P2-E1、E-P1-E1 | H-34 |
| HB-062 | 慢测试 t22 拆分（2048² 起重放 ignored）+ 测试耗时预算/慢测清单 | 测试门禁 | E-P2-E2 | — |
| HB-063 | examples 目标重名 bench.exe（wb_sim/wb_narrative）重命名 | 测试门禁 | E-P2-E5 | — |
| HB-064 | CI 治理：nightly --ignored、deny.toml/cargo-deny、nextest 转正、bevy_view 编译 j | 测试门禁 | E-P2-E8、D-19、C-11 | H-32、H-33 |
| HB-065 | verify_all.mjs 覆盖 game 仓 cargo×4（fmt/clippy/test/doc）启用 --with-cargo + | 测试门禁 | E-P0-E3、E §7.2 | H-16、H-34 |
| HB-066 | 需求审计脚本 audit_requirements.mjs + 巡检台账脚本 audit_patrol_ledger.mjs | 测试门禁 | G §7.2、G-P2-02 | H-36 |
| HB-067 | wb_headless CLI 补齐 replay/validate-content/gen/map-preview 与 TESTING § | 测试门禁 | E-P0-E2 尾、G-P1-10 | H-15、H-36 |
| HB-068 | 覆盖率/变异测试目标（cargo-llvm-cov 基线、核心模块 0% 探测） | 测试门禁 | G-P2-01 | — |
| HB-069 | workspace.dependencies 集中声明（serde/ron）与配置一致性 + cargo-machete | 测试门禁 | C-06 | H-32 |
| HB-070 | 确定性门禁 GATE-03/05/06/08/09/10/11/12 激活路线补齐（bench 整机基线、LOD 等） | 测试门禁 | E §2.4、F-P1-18 | H-34、H-35 |
| HB-071 | R0 v0.4 发布归并（V04-01…10、CE-01…08、R1…R9、ARENA 11…16、ONB-01 候选：重编号/发布/变更记 | 文档 | R0 §8、F-P1-15 | H-35 |
| HB-072 | 契约/权威文档同步批：R0 头「19→20 专题」、SHARED_CONTEXT 日期/M-12/M-13/§4/§5、GAME_DEV 权 | 文档 | F-P1-01/02/03/04/18 | H-35 |
| HB-073 | IDEAS_REGISTRY 补 I-04…I-09 + 28 章/27 章 T 台账回填复核 | 文档 | F-P1-07/08 | H-35 |
| HB-074 | directives.csv 21 行补 implementation 列 + 状态 CSV 结构校验 | 文档 | F-P1-17 | H-35 |
| HB-075 | 过期「当前状态」报告加历史快照头/重生成（VERIFY_ALL_STATUS、game_merge_status、themes/volume | 文档 | F-P1-06/09/10 | H-35 |
| HB-076 | R2 台账同步/收口：DEFERRED 6（A2-13/14 NarrativeLog SAVE-21、A2-26 Receipt 同名、A | 文档 | F-P1-06、R2 registry `DEFERRED`/`OPEN` | H-35 |
| HB-077 | 断链 10 条 + EXTRA_INDEX 字数 7 条 + 4 处不可解析 R0 token + R1_CHAPTER_BRIEFS 旧路 | 文档 | F-P2-01…07 | — |
| HB-078 | GAME_DEV_REQUIREMENTS 治理：NFR-01…47 补状态/证据列、增 WON'T 附录（3D/手柄/创意工坊/云存档等） | 文档 | G-P1-02/03/04、P2-04、F-P0-02 尾 | H-18、H-36 |
| HB-079 | game 仓入口文档刷新：README/ARCHITECTURE/DEV_STANDARDS/TESTING 与 main 对齐 + Car | 文档 | F-P1-19、C-12、P1-E1 | H-32、H-35 |
| HB-080 | queue.md 旧队列段（Wave-1/队列 A/B/第三/第四段）折叠历史 + 常设巡检项勾选/轮次登记 | 文档 | F-P2-08 | — |
| HB-081 | ecol 单 tick 尖峰 5.3 ms@512²（slow_refresh 全图）+ 1024² 232–240 µs 超 STG-7  | 性能 | impl-review-i6-eco P1-2/P1-3、V04-R3 | — |
| HB-082 | 流场默认 4 片/tick≈2.8 ms 超预算 → 1 片/tick（V04-R7⑦）；FlowBuilder 长距/流向优化 | 性能 | impl-review-i3-wbpath P1-5、V04-R5/R7 | — |
| HB-083 | worldgen 1T 526.6 ms（预算 60/300/1200 的 1.76–2.42×）→ 预算上调 550/250 + 并行优化 | 性能 | V04-R2、prototype worldgen EV-P61–P64 | — |
| HB-084 | 元素 CA 2b dense 64k 4.96 ms 超预算 9–10× → 活跃上限 8k–12k/tick + elem_backlog | 性能 | V04-R1、EV-P41–P42 | — |
| HB-085 | AI 规则 4096 条 183.5 ns/query 超 1.22×、JobClaim 156.9 µs → 4u 配额与 JobClai | 性能 | V04-R4、EV-P50–P55 | — |
| HB-086 | 存档体积 8 MiB@1024² 需 RLE+zstd/lz4（RLE-only 13.13 MiB=1.64×） | 性能 | V04-R9、EV-P48、G-P1-06 | H-36 |
| HB-087 | wb_headless bench 整机基线 EV-P88+ 与空闲机复测（GAP-P01/P18） | 性能 | PERF_BUDGET §5、F-P1-18 | H-35 |
| HB-088 | 音频限频 10 ms tick ≤4 声部 vs 12→24/s 令牌桶 + UI/prio-5 豁免 + 倍率输入 | 性能 | impl-review-i6-audio P1-1 | — |
| HB-089 | 渲染 P2 批：build_chunk_mesh 忽略 art、WGSL 未校验、SortKey Ord 与打包序不一致、visible_c | 性能 | impl-review-i5-wbrender P2 | — |
| HB-090 | wb_sim::ai 基准在 overflow-checks profile 重跑并更新预算结论（think=1 314 µs=104.7% | 性能 | impl-review-i3-wbai P1-1 | — |
| HB-091 | 能力/效果四类 Def + SpreadDef 类型进 wb_data（§2.7 拟议 schema） | 内容 | content-review §11.5 ① | — |
| HB-092 | §8.7 registry 增量登记（status_effects 53、tags 34、intents 4、states 3、events | 内容 | content-review §11.5 ② | — |
| HB-093 | content-batch2 83 条数据断言失败（44E+39W，6 类冲突）+ 60 物种审校（冻结，V1 恢复） | 内容 | prototype content-schema、F-127 | — |
| HB-094 | content 2 warnings（locust/bat 补 vector tag）+ rules.sample.ron R-36/R-4 | 内容 | content-review §11.5 ③④ | — |
| HB-095 | 阶段 2a 运行期气候/风/季节/火/水/演替（ecol 并入 Simulation） | 内容 | F-23…27、T-next-04 | — |
| HB-096 | 聚落/政权/文化/信仰/语言/王朝内容与结算（F-80/81/84/90…94） | 内容 | GAME_DEV §7.4 P2、G-P1 | H-36 |
| HB-097 | 美术资产全量（季节帧、事件帧、距离步态、26 生境过渡 581 帧、40 物种全套、13 天气视觉、PF-01…24、72 截图矩阵） | 美术 | GAME_DEV ART、MVP_SCOPE_TRIAGE §5.2 | — |
| HB-098 | 美术管线原型迁移（artqa-pipeline/pixelfx/render-ext/content-schema [原型未迁移]） | 美术 | EV-P29–35、EV-P71–78 | — |
| HB-099 | AnimEventKind 缺 Death 等 G-5 命名/图标补录 + 图标注册表 | 美术 | G-P2-03、G-1…G-10 | — |
| HB-100 | Kira 0.27.1 后端接入 wb_app（4 总线/24 声部）+ 首批真实音频资产（UI/神力/环境 MVP） | 音频 | AUD-26、T-next-14 | — |
| HB-101 | 音频 cue 表 RON 数据化（sound_defs.ron/sfx_map.ron）+ AssetSource 接线 + AudioEv | 音频 | B-P1-7/P2-6、A §4.1 | H-30、H-31 |
| HB-102 | 小地图/全景概览/连续缩放/SummaryPyramid | V1功能 | UI-SCR-07、T-next-11 | — |
| HB-103 | 双语 en + 无障碍全量 + 首次运行/画廊/全局搜索/设置页 | V1功能 | UI-SCR-11/25/26/27/28/21/22、T-next-16 | — |
| HB-104 | 完整 12 步教学 ONB-09…12 + 50 条帮助 + toast 5 条 + 5 人 FHE 走查 | V1功能 | G-P1-05、FHE-R07/R10/R14 | H-36 |
| HB-105 | 故事卡 B-lite / 导演推送 UI-SCR-30 | V1功能 | F-119/120、I-05 B-lite | — |
| HB-106 | 回放只读 UI（UI-SCR-08）+ 时间轴只读；分支 If-世界/剪辑 | V1功能 | UI-SCR-08/19/23、F-141/142 | — |
| HB-107 | 多神力完整 12/41+10 项 + 13 天气视觉 + 9 灾害 + 40 物种规则内容广度 | V1功能 | F-99…103/111、V1 | — |
| HB-108 | 发布打包：单包/跨平台/文档随包/Mod 模板 | V1功能 | F-175…180 | — |
| HB-109 | assets/ 真实资产目录与许可（Fusion Pixel/Noto 子集 OFL、CREDITS/SOURCES、AI 登记）+ pal | 资产 | V0-13/A1、ART-20/21 | — |
| HB-110 | 原型性能资产 [原型未迁移]：sim-core/render-demo/script-bench/path/weather-elem/sav | 资产 | prototype-results EV-P01–87 | — |
| HB-111 | 示例场景/截图基线资产（tests/screenshots 唯一 1 张 → V0 ≥8 张基线入仓） | 资产 | V0-P18、E-P1-E4 | H-34 |

## 2. H → HB 反向表（按 ledger 编号）

| H | ledger 状态 | 摘要 | 关联 HB | HB 数 |
|---|---|---|---|---:|
| H-01 | FIXED | 契约空转 + 无 Simulation 组合根（wb_api 7 trait 生产实现=0） | — | 0 |
| H-02 | FIXING | 哈希/BLAKE3 多源（M-14 ①） | HB-050 | 1 |
| H-03 | FIXING | 类型多源（Layer/Phase/Q12/Cell/Command/FirstDivergence） | HB-001、HB-002 | 2 |
| H-04 | OPEN | wb_sim::ai 平行 DSL（与 wb_data::dsl 同名异义） | HB-004、HB-006 | 2 |
| H-05 | FIXING | PassGrid 归属死锁（wb_world↔wb_path 禁止依赖） | HB-001、HB-005 | 2 |
| H-06 | FIXING | UI 抽象缺位（UiBackend/UiFrame/UiAction/UiState/ScreenRegistry） | — | 0 |
| H-07 | FIXED | 生产模拟聚合根/端口接线缺失（ViewSource/PowerHandler/HookHost/SnapshotSour | — | 0 |
| H-08 | FIXING | UI 模块化完全缺失（AppShell/Screen 栈/Panel 注册表/Theme/i18n/InputMap） | — | 0 |
| H-09 | FIXING | 类型/哈希/常量多口径（StateHash 5 口径、时间常量 6 处、Cell 排序相反、Layer 3/6/4 套） | HB-001、HB-002 | 2 |
| H-10 | FIXED | 分支结构冲突（feat/i5-atlas atlas/ 目录 vs main atlas.rs E0761、Anim*/ | — | 0 |
| H-11 | OPEN | 生产库代码 unwrap/expect 违纪（含公共 API serialize_ron expect、try_smok | HB-027、HB-047 | 2 |
| H-12 | VERIFIED | wb_headless scenario_file/json 递归解析无深度上限（4KB 深嵌套→栈溢出 exit 12 | — | 0 |
| H-13 | VERIFIED | wb_data::Index::pair_cache 跨两次加锁 TOCTOU（可 panic） | — | 0 |
| H-14 | FIXED | GitHub Actions dependency-gate 连续 14 次推送全红（ci.yml 传递闭包误判 + 无 | HB-057 | 1 |
| H-15 | FIXING | gen→sim→save→replay→load 端到端 0 自动化测试（唯一 SimDriver 是 ToyDrive | HB-052、HB-067 | 2 |
| H-16 | FIXING | verify_all.mjs 对 game 仓 0 检查且可静默通过（WARN/SKIP 不阻断） | HB-059、HB-065 | 2 |
| H-17 | FIXED | R0 C-04/GATE-03 仍写“每 50 tick world_hash/StateHash”与 SYS-0086 | — | 0 |
| H-18 | FIXED | GAME_DEV_REQUIREMENTS 基线（7ccccd7/18 未合）与状态列失真 | HB-078 | 1 |
| H-19 | FIXED | TOOLCHAIN_DECISIONS 仍称 main“10 crate/stable/零第三方” | — | 0 |
| H-20 | FIXING | M-14 哈希/blake3 单源契约 vs main 三份 blake3、wb_save 自建 HashCadence | HB-049、HB-050 | 2 |
| H-21 | OPEN | R0 v0.3.2 新勘误（18C 子块/16B ecology_state/GEN_HISTORY 槽 16）无实现承 | HB-024 | 1 |
| H-22 | FIXING | 真可玩闭环 0/8 步打通（main 无装配入口/无真实 SimDriver/wb_app 仅 DemoWorld） | — | 0 |
| H-23 | FIXING | UI 页面 0/31 编码；wb_app 未启用 bevy_ui/bevy_text；无 UiPlugin/页面契约 | — | 0 |
| H-24 | FIXING | 玩家干预链路无实现（CommandKind 仅 Power；PowerHandler 无实现；powers.ron 在分 | — | 0 |
| H-25 | FIXING | 世界生成→游戏未接线（wb_world::gen 无调用方；无 gen/map-preview；火种开局/预热无实现） | — | 0 |
| H-26 | FIXING | 内容/生物活动链路断（content/ 不在 main；wb_sim 各模块无调用方；i6-eco 未合） | — | 0 |
| H-27 | FIXING | 07 章劳动/建造/物流整章无实现无任务（custody/Job/Reservation/Blueprint/Stock | — | 0 |
| H-28 | FIXING | 画面与音频无真实资产（全分支 assets/ 0 文件；wb_app 程序化图集；kira 未接入） | — | 0 |
| H-29 | FIXED | V0 垂直切片没有任务化/规格化（queue 仅 1 条复选框；无 V0_PLAYABLE_SLICE.md；T-nex | — | 0 |
| H-30 | OPEN（部分 FIXING） | 14 | HB-006、HB-007、HB-008、HB-009、HB-010、HB-011、HB-012、HB-013、HB-014、HB-015、HB-017、HB-022、HB-025、HB-026、HB-035、HB-049、HB-051、HB-052、HB-101 | 19 |
| H-31 | OPEN | 11 | HB-003、HB-004、HB-005、HB-006、HB-007、HB-008、HB-009、HB-010、HB-014、HB-015、HB-025、HB-030、HB-031、HB-032、HB-101 | 15 |
| H-32 | OPEN | 10 | HB-001、HB-002、HB-003、HB-004、HB-011、HB-012、HB-013、HB-014、HB-016、HB-017、HB-018、HB-019、HB-020、HB-028、HB-029、HB-030、HB-031、HB-032、HB-033、HB-034、HB-035、HB-036、HB-037、HB-038、HB-039、HB-040、HB-041、HB-050、HB-051、HB-055、HB-060、HB-064、HB-069、HB-079 | 34 |
| H-33 | FIXING/OPEN | 7 | HB-027、HB-028、HB-035、HB-043、HB-044、HB-045、HB-046、HB-047、HB-048、HB-055、HB-064 | 11 |
| H-34 | OPEN | 4 | HB-039、HB-056、HB-057、HB-058、HB-061、HB-065、HB-070、HB-111 | 8 |
| H-35 | OPEN（部分已随 fix-r2-* 关闭） | 19 | HB-024、HB-059、HB-070、HB-071、HB-072、HB-073、HB-074、HB-075、HB-076、HB-079、HB-087 | 11 |
| H-36 | OPEN（部分 FIXING） | 10 | HB-025、HB-066、HB-067、HB-078、HB-086、HB-096、HB-104 | 7 |
| H-37 | FIXED | 台账滞后：game_merge_status.md 停在 f888a23、ARCH_HEALTH_PATROL_LEDG | — | 0 |
| H-38 | FIXING | 可玩链路缺真实驱动：wb_headless 仅 ToyDriver，wb_app 仅 --smoke/无 bevy_vi | — | 0 |
| H-39 | FIXED | 46f4fda（content-batch2）缺 merge 报告（health check 落盘时） | — | 0 |
| H-40 | OPEN | 01bcad4 与 9820324 重复 patch 提交（patrol-D P0 fix）共存 main 历史 | — | 0 |
| H-41 | OPEN | 已合并分支 worktree 仍挂在 game-worktrees/（列表 40+ 行）；game/docs/ 报告测试 | — | 0 |
| H-42 | FIXING | U40 真可玩闭环仍 0/8 端到端 PASS（3 步测试级/数据级半通） | — | 0 |
| H-43 | FIXING | v0-01-wbapi-contracts 已审 8.5 P0=0 可合未合 + 合并优先级倒挂 | — | 0 |
| H-44 | OPEN | 组合根哈希口径断裂：SimSession 自建 WB-SIM-WORLD-v1/WB-SIM-TERRAIN-v1 ≠  | — | 0 |
| H-45 | OPEN | 哈希多源未收敛：wb_net::PlaceholderDigest32、wb_data 外部 blake3、wb_wor | — | 0 |
| H-46 | FIXING | 类型/常量多口径（Cell/Layer/时间常量/StateHash/Phase/Q12 残余；fix/arch-pas | — | 0 |
| H-47 | FIXING | UI 骨架 0 + 分支 UI 冲突（i5-first-screen ↔ v0-14 input mod add/add | — | 0 |
| H-48 | FIXING | 组合根/驱动/PowerHandler 三方分叉（i6-realdriver 1,658 行独立 RealDriver  | — | 0 |
| H-49 | FIXING | 存档可替换性未闭环（wb_save 绑 WorldMap/TestEntity/EventRecord；SaveSect | — | 0 |
| H-50 | FIXED | 总账失准（基线/未合数/§7.1 计数）+ 看板滞后（impl_tasks 无 V0 行、queue 未登记 v0-12 | — | 0 |
| H-51 | FIXED（记录） | D43 例外需登记：content-batch2 60 物种随 46f4fda 已合（与 D43 仅取 batch1 字 | — | 0 |
| H-52 | OPEN | m1-gen-spinup-preview/v0-slice-scenarios 已合无审校；11 分支待审（部分已审） | — | 0 |
