# GAME_DEV_REQUIREMENTS v2.0 摘要（2026-12-18）

主文件 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（v2.0，1109 行，由 `game-dev-requirements` 子进程扩展；保留主进程 v1 骨架的 U37/D37、U38/D38、D40 真可玩铁律与旧 NFR-01…09 语义）。定位：完整游戏开发需求的**可逐条验收、可挂接实现任务**的权威清单，与 01 MUST、26 用例族、16 里程碑（M0–M9/C1–C6/A1–A3/V0–V4 + I0–I6）双向交叉引用；不新造冲突需求、不复制 13 章第二套预算（C-16）。

## 交付与计数
- **§1 页面规格 UI-SCR-01…31**（原 20 页扩充为每页 9 字段：目的/布局分区/控件列表/数据绑定/性能预算 UI ≤1 ms/状态/验收要点/里程碑；新增 11 页：21 世界画廊、22 全局搜索、23 回放剪辑导出(P2)、24 成就/统计、25 崩溃恢复/安全模式、26 语言切换、27 无障碍设置、28 首次运行/许可/Credits、29 开局模式与预设、30 故事导演推送(I-05 B-lite)、31 地图编辑器(C6)）。状态：缺口 24 / 待合 4 / 数据基础已实现 3；无任何页面编码（`wb_app` 仅 I0 占位）。
- **§2 功能 F-01…F-186**（18 组：WG 14 / EL 8 / ECO 14 / LIFE 20 / AI 11 / PATH 7 / ECON 8 / POL 13 / WX-PWR 17 / HIS 10 / DATA 9 / SAVE 11 / RENDER 16 / AUDIO 4 / UI 6 / TOOL 6 / REL 6 / 补充 6）。状态：`[已实现-最小]` 51、`[待合]` 46（含部分待合 1）、`[缺口]` 89。覆盖 01 全部 58 条 MUST + X8 非 MUST 与 16 各里程碑交付物。
- **§3 美术 ART-01…40**：16 px/格、640×360、64 色板（P60 `#ff3b30`）、10 fps/100 ms、T0–T3、Mythic ≤64×48、dual-grid 581 帧、纹理预算 low 16/medium 64/high 128 MiB、单 pass 光照+自动法线、13 天气视觉、PF-01…24、72 张截图矩阵 MAD ≤2/255、AI ≤30%/T0 0%、许可白名单、I-04 连续缩放/全景（锚点漂移 ≤1 虚拟像素）。
- **§4 音频 AUD-01…28**：kira 0.27.1、4 总线 24 声部、16 曲+10 stinger+6 分层+238 SFX、48 kHz/-18 LUFS、许可/AI、`--audio-null`、kira 接入 wb_app 为缺口；分支 `feat/i6-audio` 待修 P1×2。
- **§5 玩法 PLY-01…30**：D40 真可玩闭环、FHE 首小时（3 次点击看到活着）、V0–V4、三剧本、神力/生态/文明/编年史/时间机器(I-06)/导演(I-05)/Mod/联机/LLM 可选、教程 ONB-01…12/帮助/toast/zh-en/无障碍。
- **§6 NFR-01…47 + ARCH**：4 ms/8 ms 单步、渲染 16.6 ms、UI ≤1 ms、确定性 L1–L3、存档 ≤8 MiB、无 unsafe/零依赖核心、可扩展性（0 行 Rust/物种 ≤4 文件）、许可、多平台、门禁 GATE-01…15。

## 差距与下一批任务（§7）
- 基线：game main `7ccccd7`（含 `i2-wbdata` 5e37b6e、`i1-wbblake3` 7ccccd7；`game_merge_status.md` 滞后，已记 G-9）。18 个分支未合：待修/待复核 12（i1-wbedit、i1-wbhash、i2-wbmod、i3-wbai、i3-wbnarrative、i3-wbnet、i5-wbrender、i6-audio、i6-poli、i6-story、i6-eco、i6-wx）+ 未审 3（i6-content、content-batch2、i6-baseline）+ 产物 3（i5-atlas、i6-pipeline-roundtrip、i6-timeline WIP）。
- 缺口汇总（P0/P1/P2 表）与 **T-next-01…16**（P0：i0-verify-entry、i1-hash-unify、m1-gen-spinup-preview、i3-m2-climate-eco、i3-m5-custody-jobs-build、i6-wx-powers、i6-poli-story-merge、i5-first-screen、i6-real-assets-a1、i6-v0-slice-scenarios；P1/P2：i5-ui-hud-toolbar、i5-ui-panels-inspector、i5-ui-minimap-overview、i6-save-ui-autosave、i6-audio-kira-merge、i6-onboarding-l10n-a11y），均附落点/依赖/里程碑/验收用例/服务条目。

## 治理（§8）
编号规则（F/UI-SCR/ART/AUD/PLY/NFR/T-next；状态 5 态 `[已实现-最小]/[待合]/[缺口]/[已实现]/[延后]`）、维护者（仅主进程/需求子进程）、01 MUST 58 条↔F↔26 用例双向覆盖矩阵、里程碑→F 速查、更新协议（每合并/审校状态变化/里程碑/裁决后更新 §7+摘要+日志+INBOX+校验脚本）、**来源缺失→待回填 G-1…G-10**（核心：11 章缺非游戏内页面规格；AnimEventKind 缺 Death；`icon_power_cancel_hazard` 未列；`game_merge_status` 滞后；FHE 试玩待做），已追加 INBOX 1 条。

## 后续回填（v2.1 / v2.2）
- **v2.1（I-07/I-08，apply-ideas-verdicts-i07-i08）**：F-12/F-35 状态更新；新增 §2.19 F-187…F-191（SeedShare v2 完整参数卡 P0 / WorldSeedDoc·RulePack·Genesis·本地种子库 P1 / 演化观察台 P0 只读 / 条件实验档 LabProfile P1 / 物种铸造器 P2 门控）；UI-SCR-10 加演化观察台 + 实验档置灰入口；计数 F 186→191、18→19 组、缺口 89→94。
- **v2.2（I-09，apply-ideas-verdicts-i09）**：新增 §2.20 F-192…F-196（竞技场离线 spike P0 不排主线 / 五道门控 P1 / 独立 `wb_arena` V2 候选 / 共享规则包·脚本包哈希与默认禁用 P2 / 本地 ELO·关卡·观战·离线解说 P2），均 `[延后]`（**V2 候选·门控未过不启动，不进 V0/V1、不占 T-next 与主线实现资源**）；§1 加 I-09 注记 + 优先级表 V2 候选行；§7.5 加 I-09 不在本批注；计数 F 191→196（20 组；已实现-最小 51 / 待合 46 / 缺口 99，其中 F-192…F-196 `[延后]` 5 条）。依据 `synthesis/ideas/I-09-arena-programming/verdict.md`、23 §4.7、`CONTRACTS-R0.md` §8.3（`V04-11…V04-16`）。
