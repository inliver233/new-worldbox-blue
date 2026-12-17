# I6 SeedShare v2 审校报告（task `review-i6-seedshare-v2`，commit `df3f7b5`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-seedshare-v2`，分支 `feat/i6-seedshare-v2`，commit `df3f7b5`（`impl(I6): SeedShare v2 complete param card (I-07 P0) with closed-set validation + roundtrip tests`，基线 `main 5e37b6e`；`git show --stat`：14 文件 / +4574）。审校时 `game` main 已推进到 `899a1f5`；`git merge-tree --write-tree --name-only main df3f7b5` 退出 0（树 `5511849`），**零冲突**。
> 权威依据：`synthesis/ideas/I-07-world-seed-dsl/verdict.md`（I-07 裁决 B-P0）、`exploration.md`（WS-01/WS-11）、`debate.md`（§4.4 收紧项）、草案 `03-世界生成与地形.md` §7.6 / §7.6.1（`:1065-1101`）、`27-术语表与决策记录索引.md` T276（`:391`）、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.2（`C-03/SAVE-18` 18D `gen_meta`、T-12）、`docs/I6_SEEDSHARE_V2_REPORT.md`、`docs/DEV_STANDARDS.md`。
> 审校方式：只读通读全部新模块源码/测试/基准/报告与 `GenParams`/`GenTuning`/`WorldHeader`/`params_data_hash`/`wb_save::encode_18d`；在分支 worktree 内以 `CARGO_TARGET_DIR='E:\rust\target-review-seedshare'` 复跑门禁与 3 次基准；另建临时 `--detach` worktree（`review-seedshare-tmp`，审校后已 `git worktree remove --force` 清理）加探针集成测试复核边界（未改分支源码；结束后分支 worktree `git status --short` 为空）。未访问 `repos/`，未做 git 写操作。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。P0×1 / P1×1 / P2×8，总评 8.2/10。**

模块实现质量高、范围克制、与裁决高度一致：83 键字段表经脚本逐字段核对**精确覆盖** `GenParams` 10 个标量 + `GenTuning` 68 个调参字段（无遗漏/无多余/无重复，顺序与 `pairs.rs` 完全一致）；`wb2:` 与 JSON 共用同一字段表与 `validate_card`，逐字段往返（含 f64 位精确、`-0.0` 归一、完整 64 hex 哈希、`tuning_profile` 一致性、闭集例外）；不硬拒绝 `gen_content_hash`、仅同 `gen_version` 下 `Warn`，符合 I-07 裁决；零新增依赖、`#![forbid(unsafe_code)]`、不改 `GenParams`/`WorldHeader`/`GEN_VERSION`/哈希口径/`wb_save`；23 条测试扎实且无假阳性；`fmt`/`clippy -D warnings`/`test --workspace --locked` 全绿（**768 passed**，与报告一致）；基准 `--check` 与 `results/seedshare_check.txt` 逐字节一致，3 次复跑量级与 `results/seedshare_run2/3.txt` 吻合。

但存在 **1 条 P0 健壮性缺陷**与 **1 条 P1 报告数据不一致**：

1. **P0-1（合并前必须修，一行）**：`SeedShareV2::from_wb2` 在非 `wb2:` 输入且第 16 字节落在多字节 UTF-8 字符内部时 **panic**（`mod.rs:229` 的 `&trimmed[..trimmed.len().min(16)]`）。探针实测 `SeedShareV2::from_wb2(&format!("{}é", "a".repeat(15)))` 与 14×`a`+`🌍` 均 panic（`end byte index 16 is not a char boundary`）；`decode()` 路径不触发，但 `from_wb2` 是公开解析入口且文档/报告承诺“闭集校验、不 panic、错误只回显 ≤32 B 预览”。`t17`/`t18` 只测 `decode`，未覆盖 `from_wb2`/`from_json` 直接入口，故漏检。
2. **P1-1（报告/结果不一致）**：报告 §7 基准表的 **run1 列**（`10.200/99.100/29.400/121.500/117.100` 与 custom `10.300/88.600/29.900/112.900/113.200`）与提交的 `crates/wb_world/results/seedshare_run1.txt`（`6.200/45.200/17.700/61.200/51.500` 与 custom `6.000/42.200/17.000/56.400/50.700`）**不一致**；结论句“编码 ~6–10 µs”“run1 偏慢为首次运行背景负载”源于旧数据（提交的 run1 并不慢）。run2/run3 列与文件一致，复跑亦证明提交文件可复现。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 字段覆盖与往返正确性 | 9.5 | 83 键与 `GenParams`/`GenTuning` 逐字段精确一致；wb2/JSON 互转一致、浮点位精确、完整哈希不截断、`tuning_profile` 一致、`params_data_hash` 现状注记准确 |
| 2. 闭集校验与健壮性 | 7.0 | 未知/缺字段/越界/非法值/截断哈希/旧版/Unicode/超长/16 KiB 边界/JSON 严格子集均正确；**P0-1 panic**；wb2 超长未知键整串回声；`encode` 对非法 `GenParams` 静默改值 |
| 3. 契约/裁决符合性 | 8.5 | 不硬拒绝 `gen_content_hash`、同版本 Warn ✓；旧 `wb1` 只读提示 ✓；零契约改动 ✓；`gen_meta` 适配层为未登记草案（P2）；裁决 P0 的 CLI/预设卡/perf-regress 收尾项仍 open（P2） |
| 4. API/分层/可维护性 | 8.5 | 模块边界清晰、pub 面克制、错误类型规范、文档齐全、未污染其他模块；少量死代码/校验重复/适配层命名待收敛（P2） |
| 5. 测试充分性与有效性 | 8.0 | 23 测试覆盖扎实、无假阳性；fuzz 仅走 `decode`、未覆盖 `from_wb2`/`from_json` 与极端 f64、`from_wb2` 长未知键（P2） |
| 6. 基准与门禁复核 | 8.0 | fmt/clippy/test 全绿 768；`--check` 逐字节一致；复跑量级吻合；报告 run1 列失配（P1-1） |
| 7. 报告与实现/结果一致性 | 7.0 | P1-1 + “错误消息 ≤32 B 预览”对 wb2 未知键不成立 + 少量措辞（P2-8） |
| **总评** | **8.2 / 10** | 修 P0-1（一行 + 回归测试）并更正报告 §7 run1 列后可合并；当前不建议直接合并 |

### 问题清单（汇总）

| ID | 级别 | 项 | 位置 | 状态/建议 |
|---|---|---|---|---|
| P0-1 | P0 | `from_wb2` 对非 `wb2:` 且第 16 字节在多字节 UTF-8 字符内的输入 **panic** | `crates/wb_world/src/gen/seed_share/mod.rs:229` | 改 `actual: preview(trimmed)`（`preview` 已按字符边界截 32 B）；`from_wb2`/`from_json` 同步纳入 t17/t18 回归（至少加 `15×a+é`、`14×a+🌍` 两例） |
| P1-1 | P1 | 报告 §7 基准表 run1 列与 `results/seedshare_run1.txt` 不一致；结论句“编码 ~6–10 µs / run1 偏慢”失据 | `docs/I6_SEEDSHARE_V2_REPORT.md:258-269`；对照 `crates/wb_world/results/seedshare_run1.txt` | 以提交的 results 文件为准重写 run1 列与结论句（或重跑 `--run 1` 生成一致文件）；数值均非门禁，但报告须与原始输出逐一吻合 |
| P2-1 | P2 | `encode`/`SeedShareV2::from_params` 不校验 `GenParams`：`wind_dir=7` 静默回落为 `west(0)`（往返后值改变）；NaN 调参产出含 `NaN` 的卡（解码报 `NotFinite`） | `mod.rs:150-169`（`unwrap_or(WindDir::West)`）、`:498-500` | 在文档写明“调用方须先 `GenParams::validate()`”，或加 `debug_assert!(params.validate().is_ok())`；更稳妥是提供 `try_from_params`/`encode_checked -> Result` 并保留 `encode` 仅对合法参数 |
| P2-2 | P2 | `wb2:` 未知键整串回声：15,000 字符未知键 → 错误消息 15,016 字节，违背报告 §3.3 #7“错误消息只回显截断预览（≤32 B）” | `parse.rs:122-125`（`UnknownField { field: key.to_string() }`）；报告 `:180` | 构造 `UnknownField` 时用 `preview(key)` 或限制未知键长度（如 ≤64 B，超长归 `InvalidSyntax`/`UnknownField` 截断）；补一条超长未知键测试 |
| P2-3 | P2 | `from_wb2` 非 `wb2:` 前缀返回 `InvalidValue{field:"$"}`，与 `from_json`/`decode` 的 `InvalidSyntax` 不一致 | `mod.rs:223-230` | 改为 `InvalidSyntax { pos: 0, detail: "expected `wb2:` prefix" }`（与 P0-1 同一处顺手修） |
| P2-4 | P2 | `to_gen_meta_pairs` 为未登记草案接口：6 键中仅 `seed_schema` 在 R0 v0.4 候选清单；`seed_gen_version` 与 18D 现有 `gen_version` 重复；缺省哈希用空串；`seed_card` 把 ~2 KB 短串塞进每个存档；返回文本键值对而 18D `gen_meta` 是二进制子区 | `mod.rs:384-401`；`wb_save/src/terrain.rs:631-645`（现仅写 `gen_version`/`gen_t`）；`verdict.md:14,35`、`debate.md:426,437` | 在 R0 v0.4 / `wb_save` 任务落地前把键名、类型（`seed_schema: u16`、`tuning_profile: u8/枚举`）、缺省语义（空串 vs 省略）与是否存 `seed_card` 登记进契约；避免与 `WorldHeader` 字段双份漂移；本分支不消费，不阻断合并 |
| P2-5 | P2 | 裁决 B-P0 收尾项未在本分支交付（报告 §9 已列 open）：`wb_headless seed show/check` 只读 CLI（`crates/wb_headless/src/cli.rs` 无 `seed` 子命令，仅 `--seed` 标志）、4 张预设卡仅存在于 `tests.rs:1532-1537` 测试夹具（未公开为常量/数据供 CLI/UI 复用）、基准未接入 perf-regress 观测 | `docs/I6_SEEDSHARE_V2_REPORT.md:283-291`；`tests.rs:1529-1557`；`verdict.md:32-34`、`debate.md:303` | 建议主进程另开后续任务（或在 `wb_headless`/`wb_save` 任务中一并）落地 CLI + 公开 `presets` 常量 + perf-regress 登记，并在 I-07 P0 验收台账标注“卡核心已完成、CLI/预设公开化未完成” |
| P2-6 | P2 | 测试缺口：t17/t18 仅对 `decode` 做 Unicode/fuzz，未覆盖 `SeedShareV2::from_wb2`/`from_json` 直接入口（P0-1 因此漏检）；未测极端有限 f64（`f64::MAX`/次正规；卡长可至 ~2.6 KB，JSON 数字 token ~326 B，`MAX_NUM_LEN=512` 尚够但 `json.rs:12-13` 注释“规范输出 ≤ 约 32 字节”不准）；`check_against_header` 仅测 `seed`/`land_permille`/哈希（探针确认 size/style/sea_level_dm/wind_dir/wind_belt_mode/reject_attempt 也正确）；无 `-0` 整数字段/`+0.5`/`.5` wb2 宽松写法与超长未知键用例 | `tests.rs:1204-1398`、`:955-1047`；`json.rs:12-13`；`pairs.rs:33-38` | 补：`from_wb2`/`from_json` Unicode 与随机 fuzz（复用 t18 语料）；极端 f64 往返；header 全字段 mismatch 断言；超长未知键消息长度断言；更正 `MAX_NUM_LEN` 注释（说明非指数 Display 最长 ~326 B，512 覆盖） |
| P2-7 | P2 | 可维护性小项：`mod.rs` 为保 `BIOME_RULES` 引用留 `#[allow(dead_code)] const fn _default_rules_len()`（`:578-582`）与未使用 import（`:64`）；`validate_card` 手抄了 `GenTuning::validate` 全部范围（`parse.rs:774-928` vs `params.rs:438-553`），未来 `GenTuning::validate` 新增约束时兜底会报 `InvalidParams` 而非字段级 `OutOfRange` | `mod.rs:64,578-582`；`parse.rs:774-928` | 删除死代码/改用文档链接或 `#[cfg(doc)]`；在两处注释互相指向并在 `GenTuning::validate` 变更清单注明同步 `validate_card`（或抽出共享 `const` 范围表） |
| P2-8 | P2 | 报告小误差：§6 t02 写“68 调参”实际改动 67 项（`hydro_erosion` 保持 `false`，闭集要求）；§9 “`wb2:` 长度 ~2.0 KiB”仅对默认/常规参数成立（极端 f64 可达 ~2.6 KB）；§3.3 #7 预览承诺见 P2-2；§7 见 P1-1 | `docs/I6_SEEDSHARE_V2_REPORT.md:223,269,290` | 同步修订报告文字 |

---

## 1. 正确性（检查项 ①）— **PASS（除 P2-1）**

### 1.1 83 键覆盖（脚本逐字段核对）— **PASS**

用 Node 脚本直接从源码抽取并比对（`mod.rs` 的 `SEED_SHARE_FIELD_PATHS`、`pairs.rs` 的 `pairs_from_card`、`params.rs` 的 `TempParams`/`WindParams`/`MoistParams`/`GenTuning`、`gen/mod.rs` 的 `GenParams`）：

- `SEED_SHARE_FIELD_PATHS`：**83 键，唯一 83**；`pairs.rs` 83 键与字段表**同序**、逐一出现（`debug_assert` 在测试中实际执行）。
- 顶层 15 键 = 3 元字段（`schema_version`/`gen_version`/`tuning_profile`）+ 10 参数（`seed`/`size`/`style`/`sea_level_dm`/`land_permille`/`wind_dir`/`wind_belt_mode`/`reject_attempt`/`enable_sites`/`enable_prewarm`，恰为 `GenParams` 除 `tuning` 外全部 10 个字段）+ 2 可选哈希（`data_hash`/`gen_content_hash`）。
- `tuning.*` 68 键 = `TempParams` 6 + `WindParams` 7 + `MoistParams` 8 + `GenTuning` 标量 47（`GenTuning` 共 51 字段 = `temp`/`wind`/`moist`/`biome_rules` + 47）；**无遗漏、无多余、无重复**。
- 未入卡项与报告 §2.2 一致：`GenTuning.biome_rules`（固定 `BIOME_RULES`，自定义 → `UnsupportedValue`，按切片值比较）、`GenParams::land_target()`/`wind_dir_enum()`（派生）、`WorldHeader.gen_t`/`data_hash`/`content_hash`（输出；哈希可选附带）、`GenStats`。
- 注：`reject_attempt` 按裁决“`GenParams` ↔ 分享卡逐字段往返”必须入卡（debate J2 曾建议不进，但 `reject_attempt` 是 `GenParams` 实际字段且扰动步骤 1，verdict 优先）；`gen_t` 非 `GenParams` 字段、由生成派生，未入卡合理。

### 1.2 往返与两种编码一致性 — **PASS**

- `encode`/`decode`/`to_json`/`from_json`/`SeedShareV2::to_wb2|from_wb2|to_json|from_json` 共用 `pairs_from_card` + `parse::card_from_map` + `validate_card`；`t01`（默认）、`t02`（自定义全字段 + 交叉编码一致）、`t03`（67 个调参逐一敏感度 + `wind_belt_mode`；`hydro_erosion` 见 t15）、`t04`（风格/尺寸/seed 极值/land/wind/开关）、`t05`（0.1、1/3、1e-300、`MIN_POSITIVE`、`-0.0` 归一）均通过。
- 浮点：`fmt_f64` 用 Rust `Display` 最短往返；探针验证 `f64::MAX` 与次正规 `f64::from_bits(1)` 在 wb2/JSON 均精确往返（卡长 2651/2238 B，均 < 16 KiB；JSON 数字 token 最长 ~326 B < `MAX_NUM_LEN=512`）。
- 哈希：完整 64 位小写 hex；缺省 wb2 写 `-`、JSON 省略键；JSON 显式 `"-"` 等价缺省；截断 <64 → `TruncatedHash`，大写/非 hex/超长/空 → `InvalidHash`（`t12` 与探针）。
- `tuning_profile`：`profile_of` 为 `tuning == GenTuning::DEFAULT`；两向 `ProfileMismatch`（`t15`）；手工卡 `to_params` 同校验（`t16`）。`tuning.wind.dir` 与顶层 `wind_dir` 独立入卡、不强制一致（生成期由顶层覆盖，符合 `WindParams.dir` 注释）；往返保留两者。
- `params_data_hash`（`steps_final.rs:105-194`）：覆盖 `GEN_VERSION`、`size`、`style`、`sea_level_dm`、`land_target()`、`wind_dir`、`wind_belt_mode`、`tuning` 全字段 + 规则表；**不含** `seed`/`reject_attempt`/`enable_sites`/`enable_prewarm`。报告 §2.2 注记与 `t19`/`t20` 实测一致（不同种子 `data_hash` 相同、`content_hash` 不同；`enable_prewarm` 改 `content_hash`、`enable_sites` 不改但清空 `sites`/`regions`）。

### 1.3 校验口径与 `GenParams::validate`/`GenTuning::validate` 对齐 — **PASS**

逐项核对 `validate_card`（`parse.rs:687-982`）与 `GenParams::validate`（`gen/mod.rs:282-302`）、`GenTuning::validate`（`params.rs:438-553`）：`size` 32 倍数且 64..=2048、`sea_level_dm==0`、`land_permille<=900`、`wind_belt_mode<=1`、`reject_attempt<=3`、`thermal_iters 1..=32`、`talus_dm>=0`、`river_t_div>=1`、`pond_min_drop_dm>=1`、`falls_drop_dm>=0`、`lake_min_area_div/floor>=1`、`deep_sea_dm>=1`、`reef_max_water_dm<=deep_sea_dm`、`site_top_k>=1`、`prewarm_passes<=16`、`transition_borrow_permille<=1000`、三组 octaves 1..=8、`lapse>=0`、`sea_blend 0..=1`、`converge_runs>=1`、`1<=rain_min<=rain_max<=255`、`rain_base/amp>=0` 且和 `<=255`、`ore_ridge_th 0..=1`、`detail_slope_cap>=0`、`mask_edge_scale>=0`、全部 f64 有限性（含数组元素）——**完全一致**；末尾再调 `GenParams::validate()` 兜底。

---

## 2. 闭集校验与健壮性（检查项 ②）— **PARTIAL（P0-1、P2-2、P2-3）**

### 2.1 已核通过项

- 未知/重复/缺字段：wb2 解析期报 `UnknownField`/`DuplicateField`；JSON 键扁平化报 `UnknownField`（含组前缀）、JSON 解析器拒绝重复键；缺字段按字段表顺序 `MissingField`；`t22` 逐一删除 81 个必填键均精确命中 `MissingField`，2 个可选哈希可缺省。
- `schema_version` 先行：`1` → `UnsupportedSchema{found:1,hint 含 wb1}`；`0/3/99` 同；`wb1-`/`wb1:` → `LegacyFormat`（`t11`）。
- 越界/非法值：`t08` 40 例、`t09` 类型/枚举/布尔/数组/JSON 类型错配与语法错误；探针补充：JSON `8.0`/`8e0` 给整型 → `InvalidValue`；JSON `-0` 给 seed → 0；wb2 `seed=-0` → 0；wb2 `+0.5`/`.5`/`1.` 被 Rust `f64::from_str` 宽松接受并规范化为 `0.5`/`1`（不影响往返，属宽松输入；JSON 严格拒绝）；`1e400`/`NaN`/`inf` → `NotFinite`；400 位数字浮点 → `NotFinite`（预览截断）。
- 输入上限：16 KiB 恰界可解、+1 → `InputTooLong`；空/空白 → `EmptyInput`；JSON 字符串 >128 → `InvalidSyntax`；深度 >8、尾随内容、转义、`null`、非 ASCII 均拒绝（`json.rs` 严格子集）。
- Unicode：`t17` 覆盖中文/emoji/全角/BOM/零宽/NBSP（探针确认 NBSP 首尾 trim 可解）；`decode` 不 panic。
- 错误类型：`SeedShareError` 16 变体 + `SeedShareWarning` 5 变体、`#[non_exhaustive]`、`Display` 可读、`std::error::Error`；`t08` 验证消息含字段/值/范围。

### 2.2 P0-1：`from_wb2` Unicode 边界 panic（实测）

- 位置：`crates/wb_world/src/gen/seed_share/mod.rs:229`：`actual: preview(&trimmed[..trimmed.len().min(16)])`。
- 触发条件：直接调用 `SeedShareV2::from_wb2(s)`，`s` trim 后不以 `wb2:`/`wb1-`/`wb1:` 开头，长度 >16 字节，且字节 16 位于多字节 UTF-8 字符内部。例：`"a".repeat(15) + "é"`（17 B，`é` 占 15..17）、`"a".repeat(14) + "🌍"`（18 B，`🌍` 占 14..18）。
- 实测（临时 worktree 探针）：两者均 `panicked at crates\wb_world\src\gen\seed_share\mod.rs:229:45: end byte index 16 is not a char boundary`。`decode()` 同输入不 panic（`decode` 只对 `wb2:` 前缀输入调用 `from_wb2`，此时 `strip_prefix` 成功、闭包不执行）。
- 影响：公开解析 API 在合法 `&str` 输入上 panic，违背“闭集校验/不 panic/错误截断预览”承诺；`from_wb2` 被 `wb_headless seed`、UI 粘贴框或第三方复用时会直接崩溃。`t17`/`t18` 只覆盖 `decode`，漏检。
- 修法：`actual: preview(trimmed)`（`preview` 已按 `is_char_boundary` 截 32 B）；顺带把该分支改为 `InvalidSyntax`（P2-3）；补回归测试（两例 + 并入 `from_wb2` 的 fuzz 入口）。

### 2.3 P2-2：wb2 未知键整串回声（实测）

- 位置：`parse.rs:122-125`。`"wb2:" + "a".repeat(15000) + "=1"` → `UnknownField{field: 15000 字符}`，`to_string().len() == 15016`，与报告 §3.3 #7“错误消息只回显截断预览（≤32 B + …）”不符；JSON 侧因 `MAX_STR_LEN=128` 有界（实测长键报 `InvalidSyntax` 43 B）。
- 建议：`UnknownField { field: preview(key) }` 或限制键长（超长按 `InvalidSyntax` 拒绝）；补测试。

### 2.4 其他

- `from_wb2` 非 `wb2:` 前缀返回 `InvalidValue{field:"$"}` 而非 `InvalidSyntax`（P2-3）。
- `encode`/`from_params` 不校验 `GenParams`（P2-1）：探针 `wind_dir=7` → 卡写 `wind_dir=west`，解码得 `wind_dir=0`；`tuning.temp.north_c=NaN` → 卡含 `NaN`，解码 `NotFinite`。正常调用方应先 `validate()`，但建议文档/断言/受检入口。
- 库路径无 `unwrap()`（仅 `pairs.rs:239,243,245` 的 `unreachable!/expect` 在字段表内部不变量上，公开输入不可达）、无墙钟、无 `unsafe`；`#![forbid(unsafe_code)]` 模块级 + crate 级。

---

## 3. 契约/裁决符合性（检查项 ③）— **PASS（附 P2-4/P2-5）**

- **不硬拒绝 `gen_content_hash`**：`decode()`/`to_params()` 不比较哈希；`t12` 篡改完整哈希仍可解出相同 `GenParams`；仅 `check_against_header` 在同 `gen_version` 下给 `GenContentHashMismatch` 警告（`t13` 验证 `to_params` 不被阻断）。符合 `verdict.md:13` 与 `03:86,1097`。
- **同版本 Warn、跨版本跳过哈希**：`local_warnings` 仅 `GenVersionMismatch`；`check_against_header` 在 `gen_version` 不同时只给版本警告、跳过 `data_hash`/`gen_content_hash` 比对（`t13`）。
- **零契约改动**：`git show --stat df3f7b5` 仅新增 `gen/seed_share/**`、`seedshare_bench.rs`、results、docs 与 `gen/mod.rs` +5 行、`Cargo.toml` +6 行；`GenParams`/`GenTuning`/`WorldHeader`/`GEN_VERSION=2`/`params_data_hash`/`wb_save` 未改。
- **`tuning_profile` 与 68 调参**：裁决要求“命名档固定 `tuning` 且 `GenParams ↔ 卡` 逐字段往返”；实现同时输出档名 + 内联全部 68 字段并以 `ProfileMismatch` 保证档名可信，报告 §8.2 说明了取舍，与 verdict 一致（debate 曾收紧为“不内联任意调参”，但 verdict 明确要求逐字段往返，且当前仅 `default/custom` 两档无法覆盖任意合法组合）。
- **R0 v0.4 衔接**：`gen_meta` 可选字段 `seed_schema` 已在 `to_gen_meta_pairs` 提供；`rule_pack_id`/`genesis_spec_hash`/槽 16 `GEN_HISTORY`/`TYPE-36`/`passport`/`gen_content_hash` 术语属 P1 或文档 R2，本任务未触碰，报告 §9 登记。`to_gen_meta_pairs` 其余 5 键未在 R0 v0.4 候选登记（P2-4），且 `wb_save::encode_18d` 当前仅写 `gen_version`/`gen_t`（`wb_save/src/terrain.rs:631-645`），待后续任务消费。
- **裁决 B-P0 收尾项**：`wb_headless seed show/check`（`cli.rs` 无 `seed` 子命令）、4 预设卡仅测试夹具、perf-regress 未接入（P2-5，报告 §9 已列 open）。
- 文档侧残留：草案 `03:1192` T-WG-33 与 `27:391` T276 仍写“篡改被拒绝”，与裁决“不硬拒绝”不一致；`03 §7.6.1` 已加回填注，建议 R2/蓝图同步改 T-WG-33 文案（非本分支问题）。

---

## 4. API/分层/可维护性（检查项 ④）— **PASS（附 P2-7）**

- 模块：`wb_world::gen::seed_share`（`mod.rs`/`pairs.rs`/`parse.rs`/`json.rs`/`error.rs`/`tests.rs`），子模块全私有，仅导出 `SeedShareV2`、`TuningProfile`、`SeedShareError`、`SeedShareWarning`、5 常量与 5 自由函数；`gen/mod.rs:87-90` 再导出 5 项；`wb_world::worldgen` 别名经 `pub use crate::r#gen::*` 可达。pub 面克制。
- 分层：纯 `std`、无 I/O、无墙钟（`Instant` 仅在 `seedshare_bench.rs` 二进制目标，`test = false`）；`wb_app`/`wb_headless` 可直接调用，无需 Bevy。
- 错误类型规范：`#[non_exhaustive]`、`Display` 带字段/期望/实际、`std::error::Error`；`MissingField` 用 `&'static str`（与路径静态一致）与其它变体 `String` 略不统一，无功能影响。
- 文档：模块文档完整（含示例 doctest），`missing_docs` 满足；`clippy -D warnings` 全绿。
- 小项（P2-7）：`_default_rules_len` 死代码 + `BIOME_RULES` import 仅为文档链接；`validate_card` 重复 `GenTuning::validate` 范围表（漂移风险）；`json.rs:12-13` `MAX_NUM_LEN` 注释低估极端 f64 规范长度（~326 B，仍 <512）。

---

## 5. 测试充分性与有效性（检查项 ⑤）— **PASS（附 P2-6）**

- 实测运行：`cargo test --workspace --locked` → **768 passed / 0 failed / 1 ignored（wb_sim 既有）**；`wb_world` lib 157（含 `r#gen::seed_share::tests::t01..t23` 全 23 条）、property 5、terrain_contract 10、doctest 3；与报告“新增 23 条 / workspace 768 passed”一致。
- 有效性抽查：`t03` 67 项变异 + `wind_belt_mode` + `hydro_erosion`（t15）恰覆盖 68 调参；`t22` 逐删 81 必填键精确断言 `MissingField{field}`；`t08` 越界断言字段名（含整型溢出、跨字段约束）；`t09` 类型/语法错误；`t12` 完整/截断/非法哈希与“不硬拒绝”；`t13` 头一致性（含跨版本跳过哈希）；`t18` 600 轮确定性 LCG（随机串/字节/单点变异/缺段/JSON 垃圾/重复段），断言可解码者再编码确定；`t19`/`t20` 用真实 `generate()` 验证同种子同版本一致与开关实际生效。**未发现假阳性/空断言**。
- 缺口（P2-6）：fuzz 只走 `decode`（漏 P0-1）；未测极端 f64；`check_against_header` 只断言 seed/land_permille/哈希（探针确认其余 6 字段也正确）；无超长未知键消息长度断言；无 `-0` 整型/宽松浮点写法用例；`from_json` 直接入口未做 fuzz。

---

## 6. 基准复核（检查项 ⑥）

环境：Windows 11 / x86_64 / rustc 1.100.1（`CARGO_TARGET_DIR=E:\rust\target-review-seedshare`，release+D-10 overflow-checks，`wb_world_seedshare_bench`，iters=2000/warmup=100）。

- `--check`：退出 0，输出与 `crates/wb_world/results/seedshare_check.txt` **逐字节一致**（`fields=83 wb2_len=2028 json_len=1615`，默认/自定义 `wb2:` 与 JSON 样例相同）。
- 复跑 3 次（µs/op 中位；格式：default / custom_all_fields）：

| 操作 | 复跑 run1 | 复跑 run2 | 复跑 run3 | 提交 results run1 | 提交 run2 | 提交 run3 | 报告表 run1 | 报告表 run2/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| encode (wb2) | 6.1 / 5.9 | 6.1 / 5.9 | 6.2 / 5.5 | 6.2 / 6.0 | 6.2 / 5.5 | 6.4 / 5.9 | **10.2 / 10.3** | 6.2–6.4 / 5.5–5.9 |
| decode (wb2) | 45.9 / 41.5 | 43.7 / 41.9 | 42.3 / 39.3 | 45.2 / 42.2 | 44.2 / 41.1 | 43.9 / 41.1 | **99.1 / 88.6** | 43.9–44.2 / 41.1 |
| to_json | 29.6 / 17.0 | 17.9 / 17.0 | 16.2 / 16.8 | 17.7 / 17.0 | 17.2 / 15.9 | 17.2 / 16.9 | **29.4 / 29.9** | 17.2 / 15.9–16.9 |
| from_json | 58.0 / 98.8 | 59.5 / 59.2 | 56.8 / 55.2 | 61.2 / 56.4 | 57.5 / 54.2 | 55.8 / 55.7 | **121.5 / 112.9** | 55.8–57.5 / 54.2–55.7 |
| roundtrip | 51.9 / 52.9 | 51.6 / 48.4 | 48.5 / 49.0 | 51.5 / 50.7 | 50.3 / 48.1 | 49.8 / 46.5 | **117.1 / 113.2** | 49.8–50.3 / 46.5–48.1 |
| 字节（wb2/json） | 2028/1615、2044/1631（全部一致） | | | | | | | |

- 结论：字节尺寸/字段数确定一致；量级 **encode ~5.5–6.4 µs、decode ~39–46 µs、to_json ~16–18 µs（偶发 ~30）、from_json ~55–61 µs（偶发 ~99）、往返 ~46–53 µs**，与提交的 run2/run3 一致、与报告 run2/run3 列一致；**报告 run1 列与提交的 `results/seedshare_run1.txt` 不一致（P1-1）**，且报告结论“编码 ~6–10 µs”“run1 偏慢”源于旧数据。绝对值为非门禁观测（受背景负载影响，复跑偶发单点抖动属正常）。

---

## 7. 门禁复跑（检查项 ⑦）— **PASS**

命令（分支 worktree `i6-seedshare-v2`，`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-review-seedshare'`）：

- `cargo fmt --all -- --check` ✅
- `cargo clippy --workspace --all-targets --locked -- -D warnings` ✅（零警告）
- `cargo test --workspace --locked` ✅（**768 passed, 0 failed, 1 ignored**；含 23 条 seed_share 测试与 doctest；无回归）
- `cargo build --release -p wb_world --bin wb_world_seedshare_bench --locked` ✅
- `wb_world_seedshare_bench --check` ✅（与提交文件逐字节一致）；`--run 1/2/3` ✅（见 §6）
- 与 `main 899a1f5`：`git merge-tree --write-tree --name-only main df3f7b5` exit 0（树 `5511849`），无冲突。

---

## 8. 报告与实现/结果一致性（检查项 ⑧）— **PARTIAL**

- 与实现一致：字段表 83 键、15/6/7/8/47 计数、错误/警告变体与触发、格式规范、闭集顺序、`to_gen_meta_pairs` 6 键、测试清单 t01–t23、`results/` 文件列表、`wb_headless seed`/`wb_save` 未改的 open 声明、`params_data_hash` 不含 seed/enable_* 注记——逐项核对一致。
- 不一致/偏差：
  1. **P1-1**：§7 表 run1 列与 `results/seedshare_run1.txt` 不一致；结论句“编码 ~6–10 µs”“run1 偏慢”不成立。
  2. **P2-2**：§3.3 #7“错误消息只回显截断预览（≤32 B）”对 wb2 超长未知键不成立（实测 15,016 B）。
  3. **P2-8**：§6 t02 “68 调参”实为 67（`hydro_erosion` 固定 false）；§9 “~2.0 KiB” 仅常规参数（极端 f64 可至 ~2.6 KB）；§7 复跑偶发抖动未说明。
- 证据：`docs/I6_SEEDSHARE_V2_REPORT.md:14,215,223,252-269,283-291`；`crates/wb_world/results/seedshare_{run1,run2,run3,check}.txt`；本审校复跑输出。

---

## 9. 合并建议

1. **合并前修 P0-1**（`mod.rs:229` 改 `preview(trimmed)`，顺手 P2-3 统一为 `InvalidSyntax`，加 `from_wb2` Unicode 回归测试），复跑 `fmt`/`clippy`/`test`。
2. **同批更正 P1-1**（报告 §7 run1 列与结论句按提交的 `results/seedshare_run1.txt` 重写，或重跑 `--run 1` 覆盖并提交）。
3. P2-1/2/4/6/7/8 可随修复批次或后续任务处理；P2-5（`wb_headless seed` CLI、公开预设卡、perf-regress 接入）建议主进程开后续任务并在 I-07 P0 验收台账注明。
4. 完成 1–2 后：**建议合并** `feat/i6-seedshare-v2`（与当前 main `899a1f5` 零冲突，合并后可直接 `--locked` 构建测试）。

---

## 10. 修复复验（`i6-seedshare-fix`，分支 `feat/i6-seedshare-v2`，commit `4d22782`）

> 修复对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-seedshare-v2`，分支 `feat/i6-seedshare-v2`。`git merge main`（`main` 当时为 `6164961`）**零冲突**（merge commit `2e9a049`），修复提交 `4d22782`（6 文件，+617/−65：`mod.rs`、`parse.rs`、`json.rs`、`tests.rs`、`params.rs` 注释 3 行、`docs/I6_SEEDSHARE_V2_REPORT.md`）；`results/seedshare_{check,run1,run2,run3}.txt` **未改动**。未改 main/其他 worktree；未 push/merge。

### 10.1 逐项修复核对

| ID | 状态 | 修复内容与复验证据 |
|---|---|---|
| P0-1 | ✅ 已修 | `mod.rs::from_wb2` 非 `wb2:` 分支删除 `&trimmed[..trimmed.len().min(16)]`，改 `preview(trimmed)`（`preview` 按 `is_char_boundary` 截 ≤32 B）。回归：`t17` 新增 8 例直接入口边界（`15×a+é`、`15×a+世`、`14×a+🌍`、`14×a+é`、`13×a+é`、`16×a+é`、`40×é`、`wb1-`+`20×é`）经 `from_wb2`/`from_json`/`decode` 均不 panic；`t18` 600 轮每轮额外调用 `SeedShareV2::from_wb2` 与 `SeedShareV2::from_json`，错误消息非空且 <400 B。`cargo test -p wb_world --lib seed_share` 27/27 通过。 |
| P1-1 | ✅ 已修 | 报告 §7 表 run1 列改为 `results/seedshare_run1.txt` 真值（default 6.200/45.200/17.700/61.200/51.500；custom 6.000/42.200/17.000/56.400/50.700）；删“编码 ~6–10 µs / run1 偏慢”结论，改为三次合并量级（encode 5.5–6.4、decode 41–45、to_json 15.9–17.7、from_json 54–61、roundtrip 46.5–51.5 µs）；脚本逐格核对 30 个计时单元全部与 run1/2/3 文件一致；结果文件原样保留。 |
| P2-1 | ✅ 已修 | 新增 `SeedShareV2::try_from_params`、`encode_checked`、`to_json_checked`（先 `validate_card`，非法参数返回字段级错误）：`wind_dir=7` → `InvalidParams{field:"wind_dir"}`（不再静默成 `west`）；`NaN`/`inf` → `NotFinite`；`size=100`/`sea_level_dm=3` → `OutOfRange`；`hydro_erosion=true` → `UnsupportedValue`。`from_params`/`encode`/`to_json` 保留签名、`# Panics` 文档化并以 `SeedShareError` 文本快速失败（`t26` 用 `catch_unwind` 验证）。合法参数输出与修前逐字节一致（`--check` 与 `results/seedshare_check.txt` 逐字节一致）。 |
| P2-2 | ✅ 已修 | 新增 `truncate_label`（字符边界 ≤64 B + `…`）用于 `wb2:`/JSON 的 `UnknownField`/`DuplicateField`/`InvalidValue.field`；15,000 字符未知键消息由 15,016 B → <200 B；合法路径（最长 34 B）完整保留（`t25` 断言重复键 `tuning.transition_borrow_permille` 全名）。 |
| P2-3 | ✅ 已修 | `from_wb2` 非 `wb2:` 前缀返回 `InvalidSyntax{pos:0, detail:"expected `wb2:` prefix, got \"…\""}`，与 `from_json`/`decode` 一致（`t17` 断言）。 |
| P2-4 | 📌 登记后续 | 报告 §9/§11 已登记：`gen_meta` 键名/类型/缺省/`seed_card` 待 R0 v0.4 与 `wb_save` 任务落地登记；本分支不消费。 |
| P2-5 | 📌 登记后续 | 报告 §9/§11 已登记：`wb_headless seed show/check` CLI、预设卡公开化、perf-regress 接入建议另开任务，并标注 I-07 P0 验收台账“卡核心完成、CLI/预设公开化未完成”。 |
| P2-6 | ✅ 已修 | 新增 `t24`（极端有限 f64：`f64::MAX`/`-f64::MAX`/最小/最大次正规/`MIN_POSITIVE`/`-0.0` 逐位往返 + 卡长与 326 B 数字 token 断言）、`t25`（超长未知键/JSON 长键/重复键）、`t26`（编码侧校验）、`t27`（wb2 宽松 `-0`/`+0.5`/`.5`/`1.` 与 JSON 严格 `8.0`/`8e0`/`+0.5`/`.5`/`01`/`1e400`/`seed:-0`）；`t13` 补齐 header 其余 6 字段（`size`/`style`/`sea_level_dm`/`wind_dir`/`wind_belt_mode`/`reject_attempt`）精确 mismatch 断言；`t17`/`t18` 覆盖直接入口；`json.rs:12-14` `MAX_NUM_LEN` 注释更正（常规 ≤~24 B、极端 f64 ~326 B、512 覆盖）。测试 23 → 27 条。 |
| P2-7 | ✅ 已修 | 删除 `_default_rules_len` 死代码与 `mod.rs` 未用 `BIOME_RULES` import（文档链接改 `crate::r#gen::biomes::BIOME_RULES` 完整路径）；`validate_card` 与 `GenTuning::validate` 互加维护提示注释（`params.rs` 仅 +3 行注释）。 |
| P2-8 | ✅ 已修 | §6 t02 “68 调参” → 67（`hydro_erosion` 保持 `false`）；§9 “~2.0 KiB” 注明默认/常规参数（极端 f64 卡可至 ~2.6–5 KiB，仍 <16 KiB）；§3.3 #7 预览口径改为“值 ≤32 B、字段名 ≤64 B”；§7 见 P1-1。报告升 v1.1 并新增 §11 修复记录。 |

### 10.2 修复后门禁（worktree `i6-seedshare-v2`，`CARGO_TARGET_DIR='E:\rust\target-seedshare'`，2026-12-17）

- `cargo fmt --all -- --check` ✅
- `cargo clippy --workspace --all-targets --locked -- -D warnings` ✅（零警告）
- `cargo test --workspace --locked` ✅ **1304 passed / 0 failed / 6 ignored**（47 套件；`wb_world` lib **207 passed** 含 `seed_share` 27 条 `t01..t27`，`wb_world` doctest 4 passed；无回归）
- `cargo build --release -p wb_world --bin wb_world_seedshare_bench --locked` ✅；`wb_world_seedshare_bench --check` 输出与 `crates/wb_world/results/seedshare_check.txt` **逐字节一致**（`fields=83 wb2_len=2028 json_len=1615`）
- 合并兼容：`git merge main` 于 `6164961` 零冲突（`2e9a049`）；修复提交 `4d22782` 位于 `feat/i6-seedshare-v2`，工作树 clean。

### 10.3 复验结论

**P0-1、P1-1 全部修复；P2 已修 6 项（P2-1/2/3/6/7/8），2 项（P2-4 契约登记、P2-5 收尾交付）按审校建议登记为后续任务。变更范围仅限 `seed_share` 模块、`GenTuning::validate` 注释与报告；公开 API 仅新增（`try_from_params`/`encode_checked`/`to_json_checked`），合法输入行为与规范输出不变。门禁全绿、与 main 零冲突——建议合并 `feat/i6-seedshare-v2`（commit `4d22782`）。**
