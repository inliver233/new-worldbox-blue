# 调研待办队列（主进程内部用）

## Wave-1 在飞（32）——完成后从下列队列补位，保持 32 在飞

## 队列 A：剩余目标（11）
1. `w06-modloader-wiki`（web_refs/w06-modloader-wiki，已克隆 modloader.wiki.git 44 篇 md；用 AGENT_BRIEF_WEB.md，tier2，聚焦 Mod 开发教程：入口、Harmony 补丁、生命周期、常用 API）
2. `37-procgen-links`（repos/37-procgen-links；tier2；链接分类与高价值条目要点摘要，可 WebFetch 3–6 篇关键外部文章；写 reports/37-procgen-links/）
3. `33-zhulu-rebuild`（repos/33-zhulu-rebuild；tier2；WorldBox 政治/王朝重构 Mod）
4. `34-worldbox-multiplayer`（repos/34-worldbox-multiplayer；tier2；联机架构/状态同步）
5. `11-porcupine-fork`（repos/11-porcupine-fork；tier3；与 10 原版差异清单）
6. `30-worldbox-llm`（repos/30-worldbox-llm；tier3；极简 LLM 文字上帝模拟）
7. `w01-gleba-itch`（web；calandiel.itch.io/gleba）
8. `w02-stella-dei-itch`（web；zenith391.itch.io/stella-dei）
9. `w03-keeperrl-wiki`（web；miki151.github.io/keeperrl_wiki/，可先试 clone miki151/keeperrl_wiki）
10. `w04-widelands-site`（web；widelands.org + wiki/设计文档页）
11. `w05-ss14-docs-site`（web；docs.spacestation14.com，重点 /en/robust-toolbox/ecs.html 等）

## 队列 B：二次深挖探针（写 reports/<id>/DEEP_DIVE_<topic>.md + DEEP_DIVE_<topic>_SUMMARY.md，不覆盖主报告）
- D1 14-space-station-14：大气/化学/电网/人体器官/医疗等子系统实现 + 预测/网络同步
- D2 13-widelands：经济线程剥离 + Lua 部落数据驱动 + 多人同步
- D3 17-project-alice：POP/经济数据导向多线程 + 规则脚本
- D4 18-cataclysm-dda：submap/overmap/多 Z 与温度光照性能 + 数据校验加载
- D5 16-veloren：rtsim/economy/worldsim 深度
- D6 12-mindustry：确定性网络同步 + Entityc 注解处理
- D7 07-keeperrl：AI/小队/敌对部落生态深度
- D8 20-powder-toy：空气压力/热传导/线程分区深度
- D9 24-alien：CUDA kernel/神经控制器/演化深度
- D10 23-thrive：Auto-Evo 深度
- D11 27-neighborly：Story Sifting/GOAP 深度
- D12 25-fantasy-map-generator：政治/文化/宗教/命名深度
- D13 36-df-structures + 35-dfhack：DF 核心对象模型速查（合并探针）
- D14 02-gaia-maker / 06-rim-rs：Bevy ECS 模式对比
- D15 04-songs-of-foss / 26-worldengine / 05-stella-dei：科学化世界生成算法对比

## 专题阶段（20）见 workspace/state/themes.json
## 分册阶段（7）见 synthesis/MASTER_OUTLINE.md

## 2026-12-17 更新
- 用户反馈后已向全部在飞/复跑子智能体下发两轮追加指令：①深度强化（精读 8–12 核心源码文件、tier-1≥10000/tier-2≥5500 字、端到端调用链、数据结构字段表、证据化避坑）；②用 `write-notes-like-deepseek` Skill 在各自沙盒写 2–4 篇 Agent Note（`reports/<id>/notes/`，需通过 verify 脚本）+ `APPENDIX.md`。
- 宿主硬上限：同时 32 个子智能体（含复跑第 2 轮者）。33-zhulu-rebuild / 34-worldbox-multiplayer / 37-procgen-links 已在队列等待，任一槽位释放立即派发。
- 已完成初稿：21-sandspiel、05-stella-dei、15-ss14-docs、26-worldengine（正在做深度强化+notes 追加轮）。

## 2026-12-17 第三阶段（蓝图融合）待派发队列（槽位满时排队）
- P1 `prototype/sim-core` 微基准原型（Rust 1.100.1 已装 E:\rust；env: PATH=/e/rust/cargo/bin, CARGO_HOME=E:\rust\cargo, RUSTUP_HOME=E:\rust\rustup, CARGO_TARGET_DIR=E:\rust\target；代理 7892；写 prototype/sim-core + synthesis/blueprint/prototype-results.md）
- P2 `prototype/render-demo` 像素渲染 demo（等 ext-research-rendering 结论）
- P3 专题阶段 20 个专题（synthesis/themes/NN-<slug>.md，待 43 摘要齐备 + 术语/冲突预扫描完成）
- P4 主进程 CONFLICT_ADJUDICATION.md → 7 分册 → 蓝图 R1 逐章融合 → R2 审校 → R3 验证 → R5 定稿

## 2026-12-17 第四段待派发（槽位满排队，按此顺序补位）
1. 专题 01–20（synthesis/themes/NN-<slug>.md + notes/ + EXTRA_INDEX），首批 01 worldgen-terrain、03 cellular-automata-grid-physics、06 agent-ai-jobs、04 architecture-paradigms、12 save-determinism-replay、10 evolution-artificial-life（证据已齐）
2. Ideas Lab I-02 探索（极小快速决策模型）→ I-01/I-02/I-03 debate 与裁决
3. prototype/render-demo（等 ext-research-rendering-animation）
4. 主进程 CONFLICT_ADJUDICATION.md → 7 分册 → 蓝图 R1 逐章融合 → R2/R3/R5
