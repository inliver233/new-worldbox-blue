// fix-r2-e doc edits (read-check-replace; safe under concurrent edits)
const fs = require("fs");
const path = require("path");
const ROOT = "E:/新worldbox项目调查/参考项目";
const D = path.join(ROOT, "从零开始的全新worldbox文档大全（也是最初的草案）");
const B = path.join(ROOT, "synthesis/blueprint");
const log = [], miss = [];
function edit(file, oldS, newS, opt = {}) {
  if (!fs.existsSync(file)) { miss.push("missing file " + file); return; }
  let s = fs.readFileSync(file, "utf8");
  const n = s.split(oldS).length - 1;
  if (n !== 1) { if (!opt.optional) miss.push("COUNT=" + n + " in " + path.basename(file) + " :: " + oldS.slice(0, 80).replace(/\n/g, "\\n")); return; }
  s = s.replace(oldS, newS);
  fs.writeFileSync(file, s, "utf8");
  log.push("OK " + path.basename(file) + " :: " + oldS.slice(0, 60).replace(/\n/g, "\\n"));
}

// ============ 12 ============
const F12 = path.join(D, "12-确定性存档与重放.md");
edit(F12,
  "> 落点：`wb_core::rng`（随机流与哈希）、`wb_core::sys`（`SystemId` 登记）、`wb_core::order`（裁决键）、`wb_sim::step`（阶段时序）、`wb_save`（快照、段编解码、校验、迁移、撤销、`world_hash`）、`wb_headless`（重放、net-loopback 与基准 CLI）。",
  "> 落点：`wb_core::rng`（随机流）、`wb_core::blake3`（blake3 单源，M-14）、`wb_core::sys`（`SystemId` 登记）、`wb_core::order`（裁决键）、`wb_sim::step`（阶段时序）、`wb_api`（`StateHash`/`PartsHash`/`HashCadence`/`FirstDivergence` 纯类型，M-14）、`wb_world::hash`（`world_hash`/`StateHash` 增量缓存/`HashCadence` 调度实现，M-14）、`wb_save`（快照、段编解码、校验、迁移、撤销；只引用 `wb_world::hash` 与 `wb_api` 类型）、`wb_headless`（重放、net-loopback 与基准 CLI）。");
edit(F12,
  "pub fn world_hash(w: &World, domain: &'static [u8]) -> [u8; 32] {   // 放 wb_save，blake3 在此依赖",
  "pub fn world_hash(w: &World, domain: &'static [u8]) -> [u8; 32] {   // 实现单源 wb_world::hash（M-14）；blake3 走 wb_core::blake3 单源");
edit(F12,
  "（`HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 配置入 `wb_core` 常量与回放头）",
  "（`HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 纯类型归 `wb_api`、调度归 `wb_world::hash`，配置与回放头见下，M-14）");
edit(F12,
  "**`HashCadence` 结构与配置（M-08-2；O-26-03 关闭；12 §8/§13 落定）**：`HashCadence` 为 `wb_core::sys` 常量配置（`const`/`static` + `freq.ron` 覆盖），",
  "**`HashCadence` 结构与配置（M-08-2；O-26-03 关闭；12 §8/§13 落定；M-14 单源）**：`HashCadence` 类型归 `wb_api`（纯类型单源），调度逻辑归 `wb_world::hash`，`wb_save` 只引用不另建（M-14 ②）；`const`/`static` + `freq.ron` 覆盖，");
edit(F12,
  "- 配置入 `wb_core` 常量与回放头（`NWRP` 头 `hash_cadence` 字段），读档/回放以回放头为准；",
  "- 配置入 `wb_api` 类型常量（由 `wb_world::hash` 读取）与回放头（`NWRP` 头 `hash_cadence` 字段），读档/回放以回放头为准；");
edit(F12,
  "（`hash_cadence_config_valid`；对应 `T-12-*` 测试族，见 §13.2）。\n\n> 前作证据：`20-powder-toy`",
  "（`hash_cadence_config_valid`；对应 `T-12-*` 测试族，见 §13.2）。\n- **M-14 哈希单源（2026-12-18 主进程裁决，见 `SHARED_CONTEXT.md` §15）**：① blake3 单源 = `wb_core::blake3`（`i1-wbblake3` `af70113` 已合入 main `7ccccd7`）；② 哈希纯类型单源 = `wb_api`（`StateHash`/`PartsHash`/`HashCadence`/`FirstDivergence` 等），**实现单源** = `wb_world::hash`（`world_hash`/`StateHash` 增量缓存/`HashCadence` 调度逻辑）；`wb_save` 只引用 `wb_world::hash`（或 `wb_api` 类型），不再自建同名 `HashCadence`/`StateHash`；过渡期重复实现允许存在但须标注待切换；`wb_data` 在 `wb_core` 包装就绪后移除 `blake3` 直依赖；③ `HeatSources` 归 18C、18C 三子块与段 10 游标以 R0 v0.3.2 为准（§6.3）；④ 19 章 2b 超预算按 M-14 ④ / R-1 处置。\n\n> 前作证据：`20-powder-toy`");
edit(F12,
  "**拒绝策略**：版本/构建/内容/规则不符时明确失败，不假装成功。\n",
  "**拒绝策略**：版本/构建/内容/规则不符时明确失败，不假装成功。\n\n> **预发布说明（R2 E 组 E2-28，2026-12-18）**：`NWRP_VERSION` 现仍为 1，但头部已插入 `hash_cadence`（`kind u8 + every u32` = 5 B，见 §8）；旧预发布录制不兼容——正式冻结前须升版本号或在回放头注记；`HashCadence` 类型按 M-14 上移 `wb_api` / 实现 `wb_world::hash`；`state_hash_light` 回退全图、`max_tick_gap` 默认值、`OnCommand` 全图开销由 `i4-wbsave` 后续复核（实现项）。\n");

// ============ 27: add M-14 row after M-11 ============
const F27 = path.join(D, "27-术语表与决策记录索引.md");
edit(F27,
  "| accepted（方向性提案；I-04 部分采纳 D′） | SHARED §14；I-04 verdict；`R0-OPEN-16` |\n",
  "| accepted（方向性提案；I-04 部分采纳 D′） | SHARED §14；I-04 verdict；`R0-OPEN-16` |\n| M-14 | 哈希单源与元素/存档口径：① blake3 单源 = `wb_core::blake3`（`i1-wbblake3` `af70113` 已合入 main `7ccccd7`）；② 哈希纯类型（`StateHash`/`PartsHash`/`HashCadence`/`FirstDivergence`）单源 = `wb_api`，实现单源 = `wb_world::hash`，`wb_save` 只引用；③ `HeatSources` 归 18C（入 `world_hash`）、18C 三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + 段 10 `elem_backlog_cursor`/`coarse_backlog` 以 R0 v0.3.2 为准；④ 19 章 2b 超预算为已知差距（默认活跃元素上限 16k + 分块轮转/欠账 + DEG；64k 仅压力测试；R-1 裁决后以 R0 v0.4 为准） | 被否：四处各自实现 blake3/HashCadence；把 64k 全图活跃当常态（最强论据：各自实现简单；但金值互不兼容、预算失真） | 12 §8/§10.2、19 §9.4/§10.2、02 行 19、R0 v0.3.2；实现任务 i1-wbhash / i1-wbblake3 / i4-wbsave / 19 章 2b 优化 | accepted | SHARED_CONTEXT §15；R2 E 组 E2-01/E2-02 |\n");

// ============ 16 ============
const F16 = path.join(D, "16-里程碑路线图.md");
edit(F16,
  "4. **并行上限（C-27）**：并行上限的唯一 owner 是 **00 §6**；本章按建议写“**实现期每里程碑 ≤3 个子进程且写作用域不重叠；调研/融合期按主进程规则（20–32）**”。若 00 §6 定稿不同数值，以 00 为准并在融合笔记记录（见 D-16-05）。",
  "4. **并行上限（C-27）**：并行上限的唯一 owner 是 **00 §6**；本章只写建议并注明 owner——现行以主进程规则（`workspace/state/directives.csv` D34/D41：子进程槽位 37、主进程自限 34；旧「实现期每里程碑 ≤3 / 20–32」为历史口径）为准，**写作用域必须不重叠**。若 00 §6 定稿不同数值，以 00 为准并在融合笔记记录（见 D-16-05）。");
edit(F16,
  "| `C-27` 里程碑编号与并行约束 | **已改**：编号 owner=16；并行上限 owner=00 §6，本章只写建议并注明（实现期 ≤3、融合期 20–32） | §1.5(4)、§3.3、§9.1 `MUST-16-04`、D-16-05 |",
  "| `C-27` 里程碑编号与并行约束 | **已改**：编号 owner=16；并行上限 owner=00 §6，本章只写建议并注明（历史口径「实现期 ≤3 / 融合期 20–32」；现行 D34/D41：37 子进程槽位、主进程自限 34） | §1.5(4)、§3.3、§9.1 `MUST-16-04`、D-16-05 |");
edit(F16,
  "| `MUST-16-04` | 并行上限以 00 §6 为准；本章只写建议值并注明 owner | 脚本检查“以 00 §6 为准”声明；R2 对 00 §6 核对 | `T-MILE-04` | C-27；00 §6 |",
  "| `MUST-16-04` | 并行上限以 00 §6 为准（现行 D34/D41：37 子进程槽位、主进程自限 34）；本章只写建议值并注明 owner | 脚本检查“以 00 §6 为准”声明；R2 对 00 §6 核对 | `T-MILE-04` | C-27；00 §6 |");
edit(F16,
  "| `O-16-12` | `C-27` 的并行上限若 00 §6 最终不等于“实现期 ≤3”，本稿 §1.5/§3.3/§9.1 需同步改引 | [待确认] | 主进程 / 00 | 00 §6 定稿后由 R2 同步；改数值不改结构 |",
  "| `O-16-12` | `C-27` 的并行上限若 00 §6 最终不等于“实现期 ≤3”，本稿 §1.5/§3.3/§9.1 需同步改引——**已关闭（D34/D41，2026-12-18）**：00 §6.3 已改为 D34/D41 口径（子进程槽位 37、主进程自限 34），本章 §1.5(4)/§9.1 已同步 | [已关闭·D34/D41] | 主进程 / 00 | R2 复核一致 |");
edit(F16,
  "| `O-16-03` | 实现仓库 `I0–I6` 与 `M/C/A/V` 的映射——**已由 T-24 裁决**：以 16 §1.6 映射表为权威；I 轴 `impl-i*` 与 M/C/A/V 不合并编号；R2 对齐 `impl_tasks.csv`（2026-12-18 观测：I0 完成、wb_api/wb_world 已合并 a07f3d9、其余 dispatched/pending review） | [已裁决·T-24，R2 对齐中] | 主进程 / R2 | R2 对齐 `impl_tasks.csv` 与 §1.6；每完成一个 I* 回写 §1.6 状态 |",
  "| `O-16-03` | 实现仓库 `I0–I6` 与 `M/C/A/V` 的映射——**已由 T-24 裁决**：以 16 §1.6 映射表为权威；I 轴 `impl-i*` 与 M/C/A/V 不合并编号；**R2 已对齐 `impl_tasks.csv` 与 §1.6（2026-12-18T13:37Z 观测：game main `390dd67`，I1–I6 主干已合入，`i1-wbhash` 等在飞，缺口任务登记见 `IMPLEMENTATION_PHASE_PLAN.md` §四）** | [已关闭·T-24/R2 对齐完成] | 主进程 / R2 | 后续每完成一个 I* 回写 §1.6 状态与观测时间 |");

// 16 §1.6 block replace
{
  let s = fs.readFileSync(F16, "utf8");
  const startMark = "### 1.6 与实现仓库 I0–I6 的映射（2026-12-17 现状）";
  const endMark = "\n### 1.7 引用规则（C-16）";
  const a = s.indexOf(startMark), b = s.indexOf(endMark, a);
  if (a < 0 || b < 0) miss.push("16 §1.6 anchors not found a=" + a + " b=" + b);
  else {
    const block = `### 1.6 与实现仓库 I0–I6 的映射（2026-12-18 观测；权威映射表 T-24）

> 实现仓库 \`E:/新worldbox项目调查/game\` 按 \`IMPLEMENTATION_PHASE_PLAN.md\` 以工程轴 \`I0–I6\` 推进（主线 \`main\`，合并节点打 tag \`impl-i*\`）；本章的 \`M/C/A/V\` 是**蓝图验收轴**。按 **T-24（M-09）**：实现仓库 \`I0–I6\` ↔ \`M/C/A/V\` **以本节映射表为权威**；I 轴 \`impl-i*\` 与 \`M/C/A/V\` 不合并编号；R2 对齐 \`impl_tasks.csv\`。**观测快照：2026-12-18T13:37Z（本地 21:37），game \`main\`=\`390dd67\`；状态以 \`workspace/state/impl_tasks.csv\` 为准；游戏仓持续合并，每合并回写本表并更新观测时间。**

| 实现轴（\`IMPLEMENTATION_PHASE_PLAN.md\` §二） | 现状（2026-12-18T13:37Z 观测：\`main\` 已合入 / 分支在飞） | 对应蓝图里程碑 | 覆盖 M/C/A/V | 说明 / 缺口 |
|---|---|---|---|---|
| \`I0 脚手架\` | **已合入**：\`I0-scaffold\`（\`393da1a\`→\`9d94a75\`）、\`fix-i0-contract\`（\`96c0a52\`→\`9d94a75\`）、\`fix-toolchain\`（\`1b555aa\`→\`b210788\`）；\`I0-docs\` done；\`review-i0\` 有条件通过（P1×1 已修） | \`M0\` | \`M0\`（部分） | 13 crate 占位、CI fmt/clippy/test/deps、\`wb_core\`/\`wb_api\`/\`wb_headless\` 骨架已入 main；**M0 出口未闭合**：\`verify\` 一条命令、\`docs/evidence/\`、证据台账脚本、\`LICENSE\`/\`.gitattributes\` 仍缺（\`i0-verify-entry\`，见 \`IMPLEMENTATION_PHASE_PLAN.md\` §四） |
| \`I1 内核基础件\` | **已合入**：\`i1-wbapi\`（\`7550a77\`→\`f3ab113\`）、\`i1-wbworld\`（\`d795002\`→\`a07f3d9\`）、\`i1-wbelem\`（\`43dca04\`→\`410b7f1\`）、\`i1-wbblake3\`（\`af70113\`→\`7ccccd7\`，tag \`impl-i1-wbblake3-v1\`）、\`i1-wbedit\`（\`d422a0c\`，tag \`impl-i1-wbedit-v1\`）；**在飞**：\`feat/i1-wbhash\`（\`5285b25\`，review 7.8/10 P1×5 已修提交，待复审/合入） | \`M0 → M1 → M2\`（并提前触及 M3 调度） | \`M0/M1/M2\`；\`M3\`（调度） | 16 B 热层、Chunk、活跃集、元素层、\`wb_core::blake3\`、\`WorldMap::edit\`+\`rehydro\` 已入 main；\`wb_world::hash\`（M-14 实现单源）待 \`i1-wbhash\` 合入；\`wb_data\` 仍直依赖 \`blake3\`（\`i1-hash-unify\`） |
| \`I2 内容与数据\` | **已合入**：\`i2-wbdata\`（\`e2a95d6\`→\`5e37b6e\`，tag \`impl-i2-wbdata-v1\`，复验 PASS）；**在飞**：\`feat/i2-wbmod\`（\`1c89032\`，review 7.8/10 P1×2 待修） | \`M0/M3\` 前置、\`C1/C2\`、\`C6\`（Mod） | \`C1/C2\` 前置；\`C6\`（部分） | 内容 schema/DSL 原子/RON 加载/校验/索引/\`content_hash\` 已入 main；5 个占位 schema（\`GoodDef\`/\`BiomeDef\`/\`PowerDef\`/\`ElemReaction\`/\`SpeciesPrototype\`）待 owner 章定稿替换；\`wb_data --validate/--stats\` CLI 未实现（\`i2-wbdata-cli\`） |
| \`I3 模拟循环与 AI\` | **已合入**：\`i3-wbsim\`（\`5988ad2\`→\`7fe50bf\`）、\`i3-wbpath\`（\`e5deeba\`→\`a7c7d46\`）、\`i3-wbai\`（\`a74f142\`，tag \`impl-i3-wbai-v1\`）、\`i3-wbnarrative\`（\`ec15ce0\`，tag \`impl-i3-wbnarrative-v1\`）；**在飞**：\`feat/i3-wbnet\`（\`7d147ac\`，review 8.6/10 P1×3 待修） | \`M2/M3/M4/M5/M6\` | \`M3/M4/M6\`（部分） | 8 阶段/分频/4096 时间轮/命令/预算、路径、效用 AI、叙述层已入 main；**M5（07 章 custody/Job/Blueprint/Stockpile/RecipeDef）无任务**（\`i3-m5-custody-jobs\`）；**M2 气候/风/季节/火/水/演替无任务**（\`i3-m2-climate\`） |
| \`I4 存档/回放/无头\` | **已合入**：\`i4-wbsave\`（\`2ddd284\`→\`1736fc8\`）、\`i4-wbheadless\`（\`51b1103\`→\`d99793a\`）；**在飞**：\`feat/i6-realdriver\`（\`85b060b\`，RealDriver 接线 \`wb_headless\`，未审/未合入） | \`M7\`、\`M0/M1/M9\` 入口 | \`M7\`（部分） | 段 0–22/TOC/往返/\`world_hash\`/\`HashCadence\`/NWRP 骨架已入 main；\`wb_headless\` 仅 \`scenario\`/\`bench\` + \`ToyDriver\`，缺 \`replay\`/\`longrun\`/\`fault\`/\`chaos\`/\`validate-content\`/\`eco-run\`/\`gen\`/\`map-preview\` 与真实 \`SimDriver\`（\`i4-simdriver-replay\`）；21/22 段仍 PassThrough |
| \`I5 渲染/表现层\` | **已合入**：\`i5-wbrender\`（\`cce7a1d\`→\`4122a55\`，tag \`impl-i5-wbrender-v1\`；含 \`wb_app\` 骨架与截图回归）、\`i6-audio\`（\`1e0d138\`→\`5bc164b\`，tag \`impl-i6-audio-v1\`）；**在飞**：\`feat/i5-atlas\`（\`6661e8a\`，atlas 注册表，未审） | \`M9\`（渲染轨可从 M1 并行）、\`A1–A3\` | \`M9\`（部分）；\`A1–A3\`（起点） | 相机/缩放/裁剪/48B 实例/光照契约 + \`wb_app\` 骨架 + 音频已入 main；**美术工具链（\`artgen\`/\`artqa\`/\`pack_atlas\`/\`check_art\`/\`fx_check\`/palette/Credits/AI 台账）无任务**（\`i6-art-pipeline\`） |
| \`I6 内容与玩法闭环\` | **已合入**：\`i6-worldgen\`（\`572a37c\`→\`85801d1\`）、\`i6-econ\`（\`814c5bf\`→\`68ad7c2\`）、\`i6-life\`（\`647c418\`→\`e557e4f\`）、\`i6-story\`（\`4d45329\`，tag \`impl-i6-story-v1\`）；**在飞**：\`i6-eco\`（\`6936fdf\`，review 8.1/10 P1×3）、\`i6-poli\`（\`46a0b23\`，fix 复验通过待合）、\`i6-wx\`（\`a8074d7\`，review P1×2）、\`i6-content\`（\`0f4eb17\`）/\`content-batch2\`（\`e691d3c\`，未审）、\`i6-timeline\`（\`33815e5\`）、\`i6-baseline\`（\`ba33787\`）、\`i6-pipeline-roundtrip\`（\`6a2f4dd\`）、\`i6-seedshare-v2\`（\`df3f7b5\`）；\`i6-perf-regress\`/\`i6-real-assets-a1\` 分支指针与 main 同步（无独立提交） | \`M1–M8\` 收口、\`C1–C6\`、\`A1–A3\`、\`V0–V4\` | \`M1/M4/M6\`（部分）；\`C1/C2\`（部分）；\`C3/C5\`（无已审实现） | 世界生成/经济/生活/编年史已入 main；M5 缺口、M8 文化/宗教/历史、C3 神话 18 种、C5 天气/灾害/神力全谱未收口；V0–V4 场景/截图矩阵未建（\`i6-v0-slice\`） |

- 观测标签（2026-12-18T13:37Z）：\`impl-i0\`、\`impl-i1-wbblake3-v1\`、\`impl-i1-wbedit-v1\`、\`impl-i2-wbdata-v1\`、\`impl-i3-wbai-v1\`、\`impl-i3-wbnarrative-v1\`、\`impl-i5-wbrender-v1\`、\`impl-i6-audio-v1\`、\`impl-i6-story-v1\`；里程碑汇总 tag \`impl-i1\`/\`impl-i3\`/\`impl-i4\`/\`impl-i6\` 尚未打（主进程按合并节点补，见 E2-05）。
- 结论（2026-12-18T13:37Z 观测）：\`I0\` 完成并审校；I1–I6 主干（\`wb_api\`/\`wb_world\`/\`wb_core::blake3\`/\`wb_data\`/\`wb_sim\`/\`wb_path\`/\`wb_save\`/\`wb_headless\`/\`wb_render\`/\`wb_app\`/\`wb_world::gen\`/\`wb_sim::{econ,life,ai,narrative,story}\`）已合入 main，\`i1-wbhash\`/\`i2-wbmod\`/\`i3-wbnet\`/\`i5-atlas\`/\`i6-eco\`/\`i6-poli\`/\`i6-wx\`/\`i6-content\`/\`i6-timeline\` 等在飞；正处 \`M0 → M1/M2/M3\` 过渡；缺口任务见 \`IMPLEMENTATION_PHASE_PLAN.md\` §四（\`i0-verify-entry\`、\`i1-hash-unify\`、\`i2-wbdata-cli\`、\`i3-m2-climate\`、\`i3-m5-custody-jobs\`、\`i4-simdriver-replay\`、\`i6-art-pipeline\`、\`i6-v0-slice\`）；后续每完成一个 \`I*\`，主进程按本节映射更新对应 \`M\` 状态（状态以 \`workspace/state/impl_tasks.csv\` 为准）。
`;
    s = s.slice(0, a) + block + s.slice(b);
    fs.writeFileSync(F16, s, "utf8");
    log.push("OK 16 §1.6 block replaced");
  }
}

// ============ 00 §6.3 ============
const F00 = path.join(D, "00-总纲要.md");
edit(F00,
  "- **实现期**：每个里程碑 **≤3 个子进程**并行，且**写作用域必须不重叠**（按 crate 或文件前缀划分，登记在共享任务上）；实现子进程在 `E:/新worldbox项目调查/game-worktrees/<task-id>`（`feat/<task-id>` 分支）隔离工作，经独立审校子进程后由主进程合并/推送/tag。",
  "- **实现期（2026-12-18 更新；现行以 `workspace/state/directives.csv` D34/D41 为准）**：不再按旧「每里程碑 ≤3」硬上限；主进程按 **37 个子进程槽位**（总进程上限 38 含主进程，D34）调度、自设派发上限 **34 子进程**（D41），优先保留编码/审校/合并/巡检；**写作用域必须不重叠**（按 crate / 文件前缀 / worktree 划分，登记在共享任务上）；实现子进程在 `E:/newworldbox项目调查/game-worktrees/<task-id>`（`feat/<task-id>` 分支）隔离工作，经独立审校子进程后由主进程合并/推送/tag。");
edit(F00,
  "- **调研/融合期**：按主进程规则 **20–32** 个并发（平台硬上限 32；主进程保持槽位常满，任务完成吸收后立刻补位）；主进程只做维护 manifest/notes、调度监控、审查/裁决/融合，不亲自读 `repos/` 源码、不把万字报告全文塞入上下文。",
  "- **调研/融合期**：同样按主进程规则（D34/D41：子进程槽位 37、主进程自限 34；旧「平台硬上限 32 / 20–32」为历史口径，以 `directives.csv` 为准）；主进程保持槽位常满，任务完成吸收后立刻补位；主进程只做维护 manifest/notes、调度监控、审查/裁决/融合，不亲自读 `repos/` 源码、不把万字报告全文塞入上下文。");
edit(F00,
  "| D-00-09 | 并发上限唯一 owner 为 00 §6：实现期每里程碑 ≤3 个子进程且写作用域不重叠，调研/融合期 20–32 |",
  "| D-00-09 | 并发上限唯一 owner 为 00 §6：实现期每里程碑 ≤3 个子进程且写作用域不重叠，调研/融合期 20–32（历史口径；2026-12-18 起以 D34/D41 为准：子进程槽位 37、主进程自限 34，写作用域不重叠不变） |");
edit(F00,
  "| MUST-00-08 | 并发上限唯一 owner = 00 §6：实现期每里程碑 ≤3 且写作用域不重叠、融合/调研期 20–32；16/18 等引用一致 |",
  "| MUST-00-08 | 并发上限唯一 owner = 00 §6：现行 D34/D41（子进程槽位 37、主进程自限 34）且写作用域不重叠；历史口径「实现期 ≤3 / 融合期 20–32」已由 D34/D41 取代；16/18 等引用一致 |");
edit(F00,
  "| C-27 | 并发上限唯一 owner 00 §6：实现期 ≤3（写作用域不重叠）、融合期 20–32；里程碑编号 owner 改 16 章 | §6.3、§5 引言、§2.2 `T00-05` 注 | 已处置 |",
  "| C-27 | 并发上限唯一 owner 00 §6：现行 D34/D41（子进程槽位 37、主进程自限 34；写作用域不重叠）；历史口径「实现期 ≤3 / 融合期 20–32」已由 D34/D41 取代；里程碑编号 owner 改 16 章 | §6.3、§5 引言、§2.2 `T00-05` 注 | 已处置（R2 更新 D34/D41） |");

// ============ 19 ============
const F19 = path.join(D, "19-元素与网格物理.md");
edit(F19,
  "| `[已实测·待主进程重裁]`（GAP-P15） | 主进程/19/13/21 | 主进程裁决 → R0 v0.4 C-04/ENV 回写；`wb_headless bench` 整机复测（空闲机，GAP-P18）验证优化后下界 |",
  "| `[已裁·R-1（采纳 A）+ M-14 ④；fix-r2-c 落文]`（GAP-P15） | 主进程/19/13/21 | 主进程 R-1（`synthesis/qa/master-rulings-r2-perf.md`）：`ENV-02` 1024² 活跃元素上限 64k→**8k–12k/tick**（超限 `elem_backlog` 确定性轮转）、粗格 16k→~6k 或 `ENV-04` 放宽到 0.25–0.30 ms（19/21 owner 二选一）、`STG-2B` 峰值保持 0.25/0.50；M-14 ④ 默认活跃上限 16k + 分块轮转/欠账 + DEG；R0 v0.4 回写；`wb_headless bench` 整机复测（空闲机，GAP-P18） |");
edit(F19,
  "`ElemProps` 放 `wb_data` schema 镜像还是 `wb_world` 运行时类型 | `[待裁决]` | 02/主进程/19 | R2 接口核对；02 附录 A 补登记 |",
  "`ElemProps` 放 `wb_data` schema 镜像还是 `wb_world` 运行时类型 | `[已调和·文档侧（E2-02）：ElemKind=kind 字段 repr(u8) 枚举、ElemId=表键 u8 新类型，见 §2.4；02 登记簿补登待做]` | 02/主进程/19 | R2 接口核对；02 附录 A 补登记 |");
edit(F19,
  "（决定 `world_hash` 覆盖面） | `[待裁决]`（CONTRACT-CHANGE） | 12/主进程/19 | 12 §6.3/§8 与 R0 `SAVE-18C/10` 更新；T-ELEM-15 往返哈希 |",
  "（决定 `world_hash` 覆盖面） | `[已关闭·M-13/R0 v0.3.2（R2I-0059/0060）]` | 12/主进程/19 | 12 §6.3/§8 与 R0 `SAVE-18C/10` 已更新（HeatSources→18C；ElemChunkRec/FieldBlockRec/BridgeRec；elem_backlog_cursor/coarse_backlog）；T-ELEM-15 往返哈希 |");
edit(F19,
  "`BenchReport.metrics` 增 `coarse_backlog` | `[待实测 GAP-P18]`/DR-06 | 13/14/19/台账 owner |",
  "`BenchReport.metrics` 增 `coarse_backlog`（EV-P41–P45 已登记，`evidence-ledger.md` v1.3） | `[待实测 GAP-P18]`/DR-06 | 13/14/19/台账 owner |");

// ============ 20 ============
const F20 = path.join(D, "20-内容数据大全-生物图鉴与交互规则.md");
edit(F20,
  "## 2. `CreatureDef` Schema 与 RON 格式规范\n",
  "## 2. `CreatureDef` Schema 与 RON 格式规范\n\n> **实现占位与替换计划（R2 E 组 E2-20/21，2026-12-18；依据 `game/docs/I2_WBDATA_REPORT.md` §2.4-B/§8）**：`wb_data`（已合入 main `5e37b6e`）当前 5 个 schema 为最小占位——`GoodDef`（待 07/08 章）、`BiomeDef`（待 03 章）、`PowerDef`（待 21 章）、`ElemReaction`（待 19/20 章）、`SpeciesPrototype`（待 04/20 章）；`wb_data` 仍直依赖 `blake3 = \"=1.8.9\"` 与字面 `CORE_CONSTANTS_HASH`/`SIM_VERSION` 占位（待 `i1-hash-unify` 切 `wb_core::blake3` 后移除）；`wb_data --validate/--stats` CLI 未实现（待 `i2-wbdata-cli`）。各 owner 章定稿后按 §2.4 替换，替换前不把占位字段当冻结契约。\n");

// ============ COLLAB_WORKFLOW ============
const CW = path.join(B, "COLLAB_WORKFLOW.md");
edit(CW,
  "→ `git -C game worktree remove ../game-worktrees/<task-id>`（分支保留或删除）→ 推送 `main` 分支（`new-worldbox-game`）+ 里程碑 tag → 更新 `impl_tasks.csv` 与 `iteration-log.md`。",
  "→ `git -C game worktree remove ../game-worktrees/<task-id>`（已合并分支即删；未合并分支保留）→ 推送 `main` 分支（`new-worldbox-game`）+ 里程碑 tag → 更新 `impl_tasks.csv` 与 `iteration-log.md`。**worktree 卫生（E2-25）**：合并后即 remove + `branch -d`，已合并 worktree 不保留；未合并 WIP worktree 超 24h 未推进由主进程回收；审校对象锁定 commit（`impl-review-<task-id>.md` 头写 commit hash）。");

// ============ IMPLEMENTATION_PHASE_PLAN ============
const IPP = path.join(B, "IMPLEMENTATION_PHASE_PLAN.md");
{
  let s = fs.readFileSync(IPP, "utf8");
  if (!s.includes("## 四、R2 E 组缺口任务登记")) {
    if (!s.endsWith("\n")) s += "\n";
    s += `
## 四、R2 E 组缺口任务登记（2026-12-18，fix-r2-e；待主进程派发）

> 依据 \`synthesis/qa/r2-group-e-impl-readiness.md\`（E2-06/07/08/09/14/15/17）；**登记 ≠ 派发**，派发与状态以 \`workspace/state/impl_tasks.csv\` 为准。

| 建议任务 | 内容 | 依赖 |
|---|---|---|
| \`i0-verify-entry\` | \`scripts/verify.*\` 一条命令（fmt→clippy→test→deps→内容→replay→scenario 冒烟）、\`docs/evidence/\` 骨架、数字戳/证据台账脚本、\`LICENSE\`/\`.gitattributes\`。**M0 出口差异登记**：verify 全链、docs/evidence、证据脚本、LICENSE/.gitattributes 尚未落盘；\`wb_app\` 窗口骨架已随 \`i5-wbrender\` 合入，2,000 tick 与 headless 哈希一致性测试未建 | 无 |
| \`i1-hash-unify\` | 按 M-14 收口：\`wb_save\` 改引 \`wb_core::blake3\`/\`wb_world::hash\`、删除重复 blake3 与自建 \`HashCadence\`/\`StateHash\`；\`wb_data\` 移除 \`blake3\` 直依赖；\`wb_world::gen\` 切 \`wb_core::blake3\` 并重录金值 | \`i1-wbhash\` 合入（\`5285b25\` 待复审） |
| \`i2-wbdata-cli\` | \`wb_data --validate/--stats/--lint --coverage\`（20 §14.3 门禁命令）；替换 5 个占位 schema（\`GoodDef\`/\`BiomeDef\`/\`PowerDef\`/\`ElemReaction\`/\`SpeciesPrototype\`） | \`i2-wbdata\`（已合入 \`5e37b6e\`） |
| \`i3-m2-climate\` | 04 章 \`ClimateGrid\`/WIND/季节/\`SPREAD_LUT\`/水枯荣/演替/\`Ledger\` 13 列/\`kill\` 唯一入口 | \`i1-wbhash\`、\`wb_data\` |
| \`i3-m5-custody-jobs\` | 07 章 custody/transfer/\`Receipt\`/ops 窗口/\`Job\`/\`Reservation\`/\`BlueprintDef\`/\`Stockpile\`/\`RecipeDef\`/载具/守恒校验（M5 整章缺口） | \`wb_sim\` 核心 + \`wb_data\` |
| \`i4-simdriver-replay\` | 真实 \`SimDriver\` 适配器 + \`wb_headless replay/longrun/fault/chaos/validate-content/eco-run/gen/map-preview\` 子命令 + \`migrate_all_samples\` + 样例档库（\`feat/i6-realdriver\` \`85b060b\` 在飞，含 RealDriver 接线） | \`wb_sim\`+\`wb_save\`+\`wb_data\` |
| \`i6-art-pipeline\` | 25 章 \`tools/artgen\`/\`artqa\`/\`pack_atlas\`/\`check_art\`/\`fx_check\`/palette/Credits/AI 台账 + A1 首批资产（\`feat/i5-atlas\` \`6661e8a\` 在飞） | \`i0-verify-entry\`、content |
| \`i6-v0-slice\` | 官方三入口 + \`v0_slice\` 场景 RON、截图矩阵、\`PowerOp\` UI 闭环 → V0b 门 | 以上多任务 |
| \`i6-content-batch2\` 审校 | \`feat/content-batch2\` \`e691d3c\`（batch2 60 物种）与 \`i6-content\` \`0f4eb17\` 补独立审校 | \`i6-content\` |
| CI 阶段 3–10 接入 | 内容门/确定性快集/生成金值/bench 回归/截图/verify-notes/夜间长跑（当前 CI 仅 fmt/clippy/test/deps + nextest 非阻断 = 2/10） | 随 \`i0-verify-entry\`/\`i4-simdriver-replay\` |
`;
    fs.writeFileSync(IPP, s, "utf8");
    log.push("OK IMPLEMENTATION_PHASE_PLAN §四 appended");
  } else log.push("SKIP IPP §四 already present");
}

// ============ AGENTS.md / CLAUDE.md ============
edit(path.join(ROOT, "AGENTS.md"),
  "- 主进程自行决定一切、不向用户提问（D30）；并发上限目标 48（D31，以平台实际为准）。",
  "- 主进程自行决定一切、不向用户提问（D30）；并发以现行 D34/D41 为准（总进程上限 38 含主进程 = 子进程槽位 37；主进程自限 34；旧 D31「48」已作废）。");
edit(path.join(ROOT, "CLAUDE.md"),
  "- D03 拉取与调研阶段并发保持 20–32（尽量 32 满载）；平台硬上限 32 个并发子智能体。",
  "- D03 拉取与调研阶段并发保持 20–32（尽量 32 满载）；平台硬上限 32 个并发子智能体。（历史口径；现行并发见 D34/D41：子进程槽位 37、主进程自限 34）");

console.log("=== OK (" + log.length + ") ==="); console.log(log.join("\n"));
console.log("=== MISSING (" + miss.length + ") ==="); console.log(miss.join("\n"));
