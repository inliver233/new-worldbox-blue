
## §C RON 样例

### C.1 `assets/ui/theme.ron`

```ron
// assets/ui/theme.ron —— 9 令牌 + 圆角 + 间距 + 字体句柄（句柄总数 ≤2 个字体族；字号档见 §6.2）
Theme(
  colors: (
    gold: "#efd196", gold_bright: "#ffe9b4",
    brass: "#b28c5c", brass_dark: "#6e5331",
    jade: "#2c7f6d", jade_bright: "#6fc7aa",
    ink: "#0d2422", paper: "#efe0bd", muted: "#b9cbbe",
  ),
  glass: (
    gradient: [(0.0, "#1d403bd9"), (0.48, "#142f2dd6"), (1.0, "#0f2422d9")],
    frame_outer: "#b8935d", frame_inner: "#e5c18526",
    noise: (base_frequency: 0.85, octaves: 2, alpha: 0.06), // 烘焙为羊皮纸噪点纹理，运行时不做 CSS 滤镜
  ),
  radius: 8.0, gap: 8.0,
  fonts: (
    pixel:  "fonts/fusion-pixel-12px.ttf",        // TextFont.font_smoothing = None；档位 12 / 24
    sans:   "fonts/noto-sans-sc-subset.otf",      // 档位 13 / 16
    serif:  "fonts/noto-serif-sc-subset.otf",     // 档位 16（标题）
    mono:   "fonts/jetbrains-mono.ttf",           // 数字/表格
  ),
)
```

### C.2 `assets/ui/icons.ron`（生成物，禁手改；由 `tools/pack_atlas`/`icon_check` 产出）

```ron
// assets/ui/icons.ron —— icon_id → atlas_ui 索引/图集矩形；与 icons.lock.json 同步
(
  atlas: "atlas/atlas_ui.png",
  size: 1024,
  gutter: 2,
  icons: [
    (id: "icon_power_rain",   index: 0, rect: (0, 0, 32, 32)),
    (id: "icon_power_fire",   index: 1, rect: (36, 0, 32, 32)),
    // … 由注册表并集生成（toolbar.ron ∪ species.ron ∪ biomes.ron ∪ powers.ron ∪ 资源/建筑）
  ],
)
```

### C.3 `assets/ui/icons.lock.json`（节选）

```json
{
  "version": 1,
  "source_hash": "…",
  "p400": "…",
  "icons": {
    "icon_power_rain": {
      "rgba_hash": "…",
      "silhouette_hash": "…",
      "silhouette_24_hash": "…",
      "hue_family_hash": "…",
      "colors": 11,
      "edges_clear": 2
    }
  }
}
```

### C.4 工具栏 RON

见主文件 §2.4（`toolbar.ron` 完整样例：observe 5 + spawn 5 + power 由 `powers.ron` 分类派生）。

## §D 图层总表与调试数据视图完整字段

### D.1 玩家图层（12 `LayerId` + 3 `RealmMode`）

| # | LayerId | 中文名 | 组 | 数据源（owner / 字段） | 默认 | 对应面板 | 视觉/成本备注 | 里程碑 |
|---:|---|---|---|---|---|---|---|---|
| 1 | `biome` | 地形 | 环境 | 03 `TerrainBase.biome`；04 群系表 26 条 | 关 | — | 生境着色，可高亮某生境；静态 | M2 |
| 2 | `temperature` | 温度 | 环境 | 04 `temp`（`ClimateGrid` 双线性） | 关 | — | 红-蓝发散（明度编码） | M2 |
| 3 | `moisture` | 湿度 | 环境 | 04 `moist`（`moist_base + bonuses − shadow`） | 关 | — | 蓝-黄渐变 | M2 |
| 4 | `resource` | 资源 | 环境 | 03 `resource`（高 4 位矿种/低 4 位丰度）+ 04/07 渔点/林点 | 关 | 聚落·仓库 | 矿/木/渔点叠加 | M9 |
| 5 | `realm` | 疆域 | 环境 | 08 §10 三档：`Control`=`Chunk.owner`；`Admin`=`TerritoryChunk.settlement_owner`+条约；`Unowned`=`owner==0` | 关 | 政权 | 实线/虚线/灰 | M9 |
| 6 | `threat` | 威胁 | 环境 | 04 火/捕食；05 `Cue::Hazard`；08 `Army`/`Battle`；21 `Hazard` | 关 | — | 火/兽/战争红点 | M9 |
| 7 | `species` | 物种分布 | 环境 | 04/05 选定物种活动格 | 关 | 生态/物种 | 活动格高亮 | M9 |
| 8 | `loyalty` | 忠诚热度 | 文明 | 08 `loyalty`（-100..100，聚落级） | 关 | 政权 | 色带 + 斜线/纹理 | M12 |
| 9 | `war` | 战争 | 文明 | 08 `Army`/`Battle`/`SupplyState` | 关 | 政权 | 军队/战斗点/补给线 | M10 |
| 10 | `trade` | 贸易 | 文明 | 08 `TradeRoute` + 07 在途 | 关 | 聚落·商路 | 路线与在途货物 | M12 |
| 11 | `tech` | 科技 | 文明 | 08 `derived.tech` | 关 | 政权 | 着色 | M12 |
| 12 | `famine` | 饥荒 | 文明 | 08 `famine` | 关 | 聚落 | 高亮/斜线 | M12 |

`LayerId → OverlayId` 映射（`OverlayId` 由 `wb_api` / R0 TYPE-09 定义：政权/气候/湿度/雨影/资源/路径/影响图/调试）：

| LayerId | OverlayId（建议映射） | 备注 |
|---|---|---|
| `biome` | （地形覆盖特例，走地形材质/角块） | 不改模拟 |
| `temperature` | `Climate` | 气候类 |
| `moisture` | `Moisture` | — |
| `resource` | `Resource` | — |
| `realm`（3 档） | `Polity` | 三档为 `Polity` 的子模式 |
| `threat` | `Polity`/`Debug` 派生（[待 02/11 确认]） | 或申请新 `OverlayId` |
| `species` | `Debug`/新 `Species`（[待主进程确认]） | 若 Mod 需注册图层见 §13-12 |
| `loyalty`/`war`/`trade`/`tech`/`famine` | `Polity` 子模式或新 `OverlayId`（[待确认]） | 05 §4.3 的 `OverlayId` 枚举可扩展 |

### D.2 调试数据视图（debug 构建，F3/调试菜单）

| 视图 | 数据源（owner / 字段） | 取样/量化 | 更新/节流 | 备注 |
|---|---|---|---|---|
| 海拔 | 03 `TerrainBase.elev: i16`（米） | 线性 → 64 级 LUT | Static；脏块 | F3 单点显示原值（米） |
| 温度 | 04 `temp` | 每 4 K 或 64 级发散 LUT | Static/100 tick | 与玩家「温度」共用 LUT |
| 湿度 | 04 `moist` | 0..63 LUT | Static/事件 | — |
| 资源 | 03 `resource` + 04/07 资源点 | 分类 + 丰度亮度 | Static；脏块 | 与玩家「资源」同源 |
| 文化 | 08 `Culture`（`prefs/activities/knowledge`）主文化 ID / 主成分 | 分类 + 亮度 | Dynamic；5 s | 只读派生 |
| 冲突 | 08 `WarScore`/`Stability.unrest_sources`/`loyalty` + 21 `Hazard` | 发散 64 级（平静→紧张→交战） | Dynamic；5 s | 公式 `[本稿推断，待验证]`（§13-11） |
| 疆域 | 08 §10 三层 | 同玩家 `realm` 三档 | Static/Dynamic；脏块 | 调试可三层并显 |
| 雨影 | 04 `shadow`（派生） | 64 级 LUT | Static；事件 | 仅调试 |
| 路径 | 09 `PathQueue`/`Reach`/流场 | 线叠加 | 调试绘制 | 不进玩家 UI |
| 影响图 | 05 打分（低置信设计建议） | 热图 | 调试开关 | 不进寻路代价 |
| 肥力/NPP | 04 承载力/NPP（Q10） | 64 级 LUT | 季节/脏块 | 可选 |
| 生物量 | 04 `veg`/`tree` 聚合 | 64 级 LUT | 脏块 | 可选 |

F3 单点读数（选中格）：`biome/elev/water/moist/temp/veg/tree/owner/state/flags/flow_dir/resource` 原值 + 派生 `NPP`/承载力/雨影/领土归属（`Chunk.owner` 与 `TerritoryChunk.settlement_owner`）。

## §E 面板字段 ↔ owner 章字段对照（完整表）

### E.1 观察器七问

| # | 字段 | owner 章 / 结构 | 备注 |
|---:|---|---|---|
| 1 | `action` | 06 `Roster.action`（快照） | 空值 `无` |
| 2 | `reason` | 06 `Intent.reason` 最近一条 | 空值 `—` |
| 3 | `target` | 06 `Intent.target`（仅已察觉） | 空值 `无目标` |
| 4 | `distance` | 09 `Reach` / 路径长度 ÷ 4 m | 空值 `—` |
| 5 | `eta` | 07 `Job` 进度 ÷ 速率 | 空值 `未知` |
| 6 | `carrying` | 06 `Roster.carrying` / 07 `custody` | 空值 `空手` |
| 7 | `interrupt` | 事件流最近 `Interrupt` | 空值 `无` |

### E.2 聚落面板（对齐 08 §11）

| 行 | 字段 | owner / 结构 | 格式 | 空值/备注 |
|---|---|---|---|---|
| 概览 | 名称/族群/人口/户/年龄中位数 | `SettlementPanel`（08 §11 派生；禁止 UI 求和） | `潮汐湾 · 潮裔 · 412 人 · 96 户` | — |
| 居民 | 姓名/职业/动作/健康 | 06 名册过滤；08 `derived.members` | 可点击跳观察器 | `暂无居民` |
| 住房 | 住房与拥挤度 | `SettlementPanel`（08 §11） | `住房 88/96` | 住房 < 人口标红 |
| 仓库 | held/reserved/free | 07 `Stockpile`/`custody`；08 §2A `stock` | `粮 320/500（预留 40）` | 三类量 |
| 工单 | 类型/进度/工人/缺料 | 07 `Job` 快照 | `民居 62% · 3 人 · 缺木 12` | `无工单` |
| 船只 | 名/型/货/船损/状态 | 07 三级船 | `海鸥号 · 帆船 · 粮 15 · 损 2/10 · 在港` | 「无船坞」 |
| 商路 | 目标/货/最近一趟 | 08 `TradeRoute`；07 在途 | `→ 石港 · 粮/木 · 12 日前` | `无商路` |
| 政权 | 所属/关系/税率 | 08 `realm`；`Realm.tax_rate` | `潮裔王国 · 成员 · 税 10%` | `None`→「独立营地」 |
| 饥荒 | 状态/救济 | 08 `famine` | `缺粮 3 日` | `—` |

### E.3 政权面板（C-12：不删字段，标注数据源）

| 行 | 字段 | owner / 结构 | 备注 |
|---|---|---|---|
| 概览 | 名称/首都/族群/建立年/国祚/迁都史 | 08 `Realm`、`capital_history` | 旗色 `Realm.color` |
| 领袖 | 领袖/继承顺位前 3 | 08 `heir()` | 可跳观察器 |
| 人口 | 总人口（具名/统计/抽象）/军队 | `SettlementPanel` 汇总 + 08 `Army` | 抽象仅 `PB-04` 显式标注 |
| 领地 | 格数/聚落数/边境/三档 | 03 `Chunk.owner` + 08 `TerritoryChunk.settlement_owner`（暖层稀疏） | `dist` 派生不落盘 |
| 科技 | 已解锁/研究中/可研究 | 08 §3 DAG（`derived.tech`） | — |
| 外交 | 关系值/条约/贸易额 | 08 `opinion_log`、`Treaty`/`TreatyKind` | 可跳证据事件 |
| 战争 | 战线/动员/补给/最近战役/战争分数 | 08 `Army`/`Battle`/`SupplyState`/`WarScore` | — |
| 财政 | 税率/国库/年收支/`TaxLedger` 未征已征 | **08 §2C T3**：`Realm.tax_rate`/`Realm.treasury`/`Treasury`/`TaxLedger`（D-05） | 合稿字段名以 08 为准（§13-1） |
| 稳定 | 稳定度/不满来源/最近叛乱 | **08 §2C T3**：`Realm.stability`/`Stability.unrest_sources`/叛乱事件 ID（惯性 0.8/0.2） | 不满来源逐条带证据 |
| 文化 | 主信仰/主流技艺/传播来源 | **08 §4**：`Realm.state_faith`/`state_culture`、`FaithState.favor`、`Culture`/`Culture.activities/knowledge` | 信仰 owner 08 §4 或 21（§13-1） |
| 议案 | 发起者/证据/支持度/复核/截止 | 08 `Motion` | — |

### E.4 面板字段对齐脚本（目标形态）

```rust
// tools/check_ui/src/panel_fields.rs（CI）
#[test]
fn panel_fields_match_owner_08() {
    let fields = load_panel_fields("assets/ui/panels.ron"); // PanelField 表（主文件 §3.8）
    let owner08 = parse_owner_fields("从零开始…/08-文明经济与政权.md"); // §11/§2C/§4 的字段名
    for f in fields.iter().filter(|f| f.source.chapter == "08") {
        assert!(owner08.contains(f.source.path), "{} references missing 08 field {}", f.id, f.source.path);
    }
}
```

## §F 测试矩阵完整表与检查脚本

### F.1 测试矩阵

| 类别 | 测试 ID | 构造/fixture | 断言 |
|---|---|---|---|
| 只读 | `layer_toggles_never_change_world_hash` | 12 图层 × 3 疆域模式依次切换并 `run_once` | `world_hash` 不变；`LayerState` 不序列化 |
| 只读 | `ui_state_not_serialized` | 序列化存档后扫描字节 | 无 `LayerState`/`Selection`/`SpeedMeter`/`HudState` |
| 只读 | `ui_has_no_world_mut` | 静态扫描 `wb_app/src/ui/**` | 无 `&mut World`/`World::` 写调用 |
| 命中 | `clicking_panel_does_not_trigger_map_tool` | 选中 `power_fire`，点面板中心 | `InFlightCommands` 为空 |
| 命中 | `every_interactive_node_is_hittable` | 六视口 | 每个节点中心命中自身 |
| 布局 | `hud_does_not_overlap_in_six_viewports` | 六视口 | 矩形两两不相交、不出界 |
| 布局 | `touch_targets_ge_44` | 390×844 / 320×640 / 740×360 | 可交互节点 ≥44×44 |
| 输入 | `space_pauses_and_dot_steps` | 按 `Space`、`.` | `paused`；`stepped_last_frame==1` |
| 输入 | `speed_keys_1_to_7_select_rates` | 按 `1`–`7` | `requested` ∈ {1,2,5,10,25,50,100} |
| 输入 | `ime_composition_does_not_trigger_shortcuts` | IME 组合态按 `H` | `HudState.hidden == false` |
| 输入 | `keymap_conflict_detected` | 人为绑定重复键 | 启动校验报错并提示 |
| 焦点/语义 | `focus_ring_visible`、`semantics_no_empty_name` | `Tab` 遍历 | 焦点环存在；`UiSemantics` 名称非空 |
| 可访问性 | `contrast_all_text_nodes` | 主题三底色 | 正文 ≥4.5:1，图标/非文字 ≥3:1 |
| 可访问性 | `reduced_motion_zero_transition` | 开启减少动态 | 过渡时长 = 0、无脉动 |
| 可访问性 | `cvd_layer_distinguishable` | deuteranopia/protanopia 模拟 | 图标三类语法 + 选中/禁用可分；图层 LUT 明度/线型可辨 |
| 面板 | `panel_fields_match_owner_08` | `panels.ron` × 08 字段 | 无缺失/悬空引用（08 合稿后） |
| 面板 | `no_ui_side_sum` | 静态扫描 UI 代码 | 不出现对库存/人口的求和循环 |
| 面板 | `observer_first_screen_has_seven_fields` | 观察器首屏 | 七问可见、空值文案非空 |
| 面板 | `belief_never_leaks_to_agent` | 「山后有狼」场景 | 左栏无狼；右栏有狼；不写回个体 |
| 图层 | `layer_registry_matches_01_08_and_icons` | 图层表 × 图标图集 | 12 层 + 3 子模式；每项有图标；无 `none` 层 |
| 图层 | `overlay_bake_only_on_trigger` | 计数 `bake_overlay` 调用 | 切层/脏/5 s 才烘焙；静置 60 s 不逐帧调用 |
| 图层 | `debug_views_do_not_change_world_hash` | 打开全部调试数据视图 | `world_hash` 不变 |
| 图标 | `every_registered_icon_exists`、`icon_registry_union_size` | 注册表并集 | 覆盖完整、无孤儿；输出计数（≈173/281/433） |
| 图标 | `every_power_has_icon`、`power_icons_41_must_complete` | `powers.ron` | 每条 `enabled=true` 有图；41 必装齐全 |
| 图标 | `icons_are_pixel_unique`、`icons_distinct_at_24px`、`icon_check_scale_400` | 全部图标（含 450 夹具） | 五道门 + 三道量化门 |
| 图标 | `icon_contrast_cvd` | 主题三底色 | 3:1/4.5:1；CVD 模拟可分 |
| 图标 | `palette_lint_scope_ui` | `palette.ron` `ui` 段 | 每图标 ≤16 色；无盘外色；釉色 ≤8 |
| 字体 | `glyphs_cover_all_ui_strings` | 全部 UI 文案 + 内容名 | 字形存在；缺字回退并告警 |
| 字体 | `font_handles_le_2`、`font_atlas_count_within_budget` | 启动后统计 | 句柄 ≤2；图集 ≤4（目标）/≤8（硬） |
| 撤销 | `undo_redo_ui_reflects_receipts`、`undo_ui_disabled_when_empty` | 施放 `raise` → Ctrl+Z → Ctrl+Y | 回执 `Undone`；空栈禁用 |
| 回放/截图 | `--play` 脚本六视口、`shot_vp*_baseline` | 固定 UiScale/字体/主题/关闭动效 | 三次逐像素一致（MAE ≤2/255；变化像素 ≤0.5%） |
| 性能 | `wb_headless bench ui`（B9 口径） | 四面板 + 中文文本 | UI ≤1 ms；字体图集 ≤4 张（`[待实测 GAP-P02]`） |
| 调试面 | `release_build_has_no_egui` | `cargo tree -p wb_app --no-default-features` | 无 `bevy_egui`/`egui` |
| 调试面 | `debug_f3_rows_complete` | 打开 F3 | 含帧时/tick/倍率/阶段/人口口径/LOD/内存/图集/选中摘要 |

### F.2 图标检查脚本（补充：对比度、色盲、字形）

```rust
// tools/icon_check/src/gates.rs（节选）
pub fn rel_luminance(c: [u8; 3]) -> f32 {
    fn lin(v: u8) -> f32 { let s = v as f32 / 255.0; if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) } }
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (l1, l2) = (rel_luminance(a), rel_luminance(b));
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}
// 非文字图标/组件对相邻色 ≥ 3.0（WCAG 2.1 SC 1.4.11）；正文文字 ≥ 4.5（SC 1.4.3）
pub fn ensure_contrast(fg: [u8; 3], bg: [u8; 3], min: f32) -> Result<(), IconError> {
    if contrast_ratio(fg, bg) + 1e-6 >= min { Ok(()) } else { Err(IconError::LowContrast { fg, bg, min }) }
}
// 色盲模拟矩阵（deuteranopia/protanopia，Viénot/Brettel 近似）后重跑轮廓与最小特征检查
pub fn simulate_cvd(rgba: &[u8], kind: CvdKind) -> Vec<u8> { /* 线性 RGB 上乘 3×3 矩阵，再回 sRGB */ unimplemented!() }
```

```rust
// tools/check_glyphs/src/main.rs（CI 口径）
// 1) 收集全部 UI 文案：assets/ui/*.ron、assets/ui/lang/*.ron、powers.ron/species.ron/biomes.ron 的 name/desc/hint/label
// 2) 对每个字体目标（fusion-pixel-12px / noto-sans-sc-subset / noto-serif-sc-subset）检查 cmap 覆盖
// 3) 缺字 → 按回退链（Fusion → Ark → Noto → 系统）记录并 warn；集合内出现回退到系统字体 → 失败
```
