# IDEAS LAB 登记表

> 更新：2026-12-21（追加 I-10 登记行 status=exploring；I-04…I-09 裁决回填见 2026-12-18 记录）。状态以 `workspace/state/ideas.json` 与各 `synthesis/ideas/I-0*/verdict.md` 为准。状态机：open → exploring → debating → adopted / deferred / rejected。

| 编号 | 设想 | 潜在价值 | 主要风险 | 关联蓝图章节 | 状态 |
|---|---|---|---|---|---|
| I-01 | **生物行为脚本/可编程 API**：为生物/聚落/国家提供脚本化行为接口（数据 DSL + 沙箱脚本 + 可选可视化），甚至允许玩家/Mod 编写 AI 参与“算法对抗”式玩法（参考 Screeps/Robocode/Gladiabots/WarriorJS/Halite 等编程对抗游戏）。 | 极大可拓展性与 UGC 生态；内容产量与外延玩法；让“生物 AI”可被第三方设计、测试与比较。 | API 设计复杂度、沙箱安全、性能与确定性、调试门槛。 | 02,05,20,23 | **adopted_B**（裁决 B：数据 DSL，不建 `wb_script`；C-lite/D 延后；见 `I-01-scriptable-creature-api/verdict.md`） |
| I-02 | **极小快速决策模型**（Tiny/微型神经网络、在线推理、行为克隆/进化训练的小策略网、JEPA/World Model 类思路的轻量版）：为海量生物提供低成本“直觉”决策层，与规则/效用/行为树混合。 | 可能让数百种生物拥有更自然、差异化的行为；可离线训练后以固定权重嵌入。 | 推理吞吐/确定性/可解释性/训练成本/调试难度；与规则系统边界模糊。 | 05,13,20 | **adopted_B0**（权重/参数表归 `wb_data`，纯 Rust 确定性求值，不引入推理框架；见 `I-02-tiny-decision-models/verdict.md`） |
| I-03 | **完备的内容 API 体系**：把“生物/地形/物品/天气/规则/事件/UI 图标”全部收拢为一套稳定、版本化、可校验、可热重载、带 schema 与文档生成的内容 API（数据驱动 + 代码生成 + 沙箱脚本钩子 + 调试工具）。 | 解决“数百种生物 × 数万条规则”的可维护性与 Mod 生态；是 I-01 的基础设施。 | 过度设计、schema 演进成本、热重载复杂度。 | 02,09,12,20,23 | **adopted_B_staged**（分阶段采纳；见 `I-03-content-api-system/verdict.md`） |
| I-04 | **多尺度世界/连续缩放/不可见点计算**（M-11 方向）：足够大的地图 + 无损连续缩放 + 宏观积分/事件预约/确定性程序化记账。 | 像素级→小地图→区域/大陆/星球尺度的无缝体验；大地图可玩性与性能兼得。 | 多尺度一致性、LOD 切换确定性与性能、实现复杂度。 | 10,11,13,25,26,27 | **adopted_partial_Dprime**（路线 D′ 部分采纳；见 `I-04-multiscale-world-zoom/verdict.md`） |
| I-05 | **活世界导演**：涌现叙事/神话与宗教自然生成/观察者体验（数据驱动故事模式、编年史模板、文化内生神话）。 | 世界“会讲故事”，提升沉浸感与重玩性；与 22 章事件史/21 章信仰衔接。 | 设计过度、与规则系统耦合、性能与确定性。 | 21,22,24,26 | **adopted_partial_A_Blite_Dlite**（A 主 + B-lite + D-lite，C 可选默认关；见 `I-05-living-world-director/verdict.md`） |
| I-06 | **世界时间机器**：回放/If-世界分支/编舞与 Remix。 | 可回溯、可分支、可分享世界史；调试与内容创作价值高。 | 存档体积、分支命名空间与确定性、R0 变更。 | 11,12,14,22,26,27 | **adopted_B_staged**（分阶段采纳；见 `I-06-world-time-machine/verdict.md`） |
| I-07 | **世界种子/程序化种子 DSL**：以 `WorldSeedDoc`/`SeedShare v2` 表达可分享、可校验的世界种子与生成参数。 | 种子卡/世界分享与可复现生成；社区传播与挑战玩法。 | 与 `gen_version`/`content_hash` 兼容、参数闭集与校验。 | 03,11,24,26,27 | **adopted_B_staged**（B 分阶段 / B-P0 SeedShare v2；见 `I-07-world-seed-dsl/verdict.md`） |
| I-08 | **演化实验室**：生态观察台（P0）与条件实验档（P1）/物种铸造器（P2 延后门控）。 | 观察与对照实验玩法，提升生态系统的可理解性与可玩性。 | 与主线 `world_hash` 隔离、实验档闭集参数、UI 工作量。 | 04,10,11,20,26 | **adopted_B_staged**（B 分阶段 / 观察台；见 `I-08-evolution-lab/verdict.md`） |
| I-09 | **可编程竞技场（PROGRESS）**：闭集规则 DSL 的编程对抗/观战/本地 ELO。 | UGC 与竞技玩法外延；复用 `wb_core::blake3` 与确定性内核。 | 主线污染、wasm 沙箱、范围膨胀、赛季/在线运维。 | 23,05,26,27 | **adopted_partial_v2_gated**（不进 V1 主线；P0 离线 spike 不排主线，P1 五道门控通过后才进 V2 候选；C wasm 延后；在线/赛季驳回；见 `I-09-arena-programming/verdict.md`） |
| I-10 | **Art Pack / Theme Swap（可热换美术包与主题系统）**：把美术资产剥离为可替换的「美术包（base + theme overlay + overlay）+ 主题」数据包——换像素风格/图标/生物精灵/字体/UI 皮肤只换数据包或切换 pack 目录、不改代码；清单 `artpack.ron` + 校验（hash/atlas/调色板/图标/字体/许可/AI 披露）+ 五级回退（激活包→包内别名→core→`FirstAtlas`→占位）+ 帧边界原子切换与回滚；表现层 `artpack_hash` 不入 `world_hash`/`content_hash`。 | 直接落地 D38/D40「哪块不好看只换哪块」；主题/调色板/字体可独立并行制作与切换；为程序化/AI 辅助/社区美术包提供可校验入口；不改模拟与内容定义。 | 范围膨胀（包商店/脚本/在线）、D46 单一真源边界、确定性误入哈希、AI 资产许可披露、切换卡顿/显存、社区包信任；V0 冻结下不得占 V0 资源。 | 25,10,11,23 | **exploring**（2026-12-21 探索完成：`I-10-art-pack-swap/exploration.md`，来源 W10-01…W10-27；建议方向 adopted_B_staged：V0 仅接口预留+校验脚本、V1 完整切换、V2 门控社区包；待辩论/裁决） |

> 状态：open → exploring → debating → adopted / deferred / rejected。裁决回填记录：`synthesis/qa/apply-ideas-verdicts-log.md`、`apply-ideas-verdicts-i07-i08-log.md`、`apply-ideas-verdicts-i09-log.md`（I-09 已落盘；9/9 行与 `ideas.json` 同步）。
