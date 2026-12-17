# 11-UI与图标设计规范 · R1 融合附注（11-UI与图标设计规范.fusion-notes.md）

> 配套主文件：`11-UI与图标设计规范.md`（v0.3，R1-CH11，2026-12-17）。本文件承载主文件放不下的长表、样例与台账：§A 神力图标完整 51 项清单；§B 工具/图层/面板/速度/导航/资源/建筑图标完整清单；§C `theme.ron`/`toolbar.ron`/`icons.ron` 样例；§D 图层总表与调试数据视图完整字段（含 `OverlayId` 映射）；§E 面板字段 ↔ 08 字段对照完整表；§F 测试矩阵完整表与检查脚本；§G 证据锚点台账；§H 旧 API → 现行 API 完整对照；§I 图标调色板/主题令牌表与容量推算。所有 ID 仅供参考，最终以 `toolbar.ron`/`species.ron`/`biomes.ron`/`powers.ron`/资源表/建筑表的注册表并集为准（主文件 §5.4）。

## §A 神力图标完整清单（51 项 + 2 角标）

> 来源：主文件 §5.4.1/§5.4.2；R-WX §4.2 的 A–E 能力清单（`research-weather-disaster-powers.md:826-902`）；`powers.ron` 的 `PowerDef.icon` 字段（`research-weather-disaster-powers.md:905-920`）；ART 计划 §5.2（`ART_CONTENT_PIPELINE_PLAN.md:389-403`）。「原」= v0.1 草案 14 项之一，构图沿用原稿。「必装」= 41 项四组；E 组 7 项、undo/cursor 2 项、nuclear 1 项为扩展/可选。每项均为 32×32（内容 28×28，四边 ≥2 px 透明），≤16 色，1 px `#2a1a12` 描边，左上光。

### A 组 地形画笔（`category: "terrain"`，6 项，必装）

| PowerId | 图标 id | 中文名 | 构图要点 | 来源 |
|---|---|---|---|---|
| `raise` | `icon_power_raise` | 抬升 | 土丘剖面 + 向上箭头；箭杆鎏金，土沿玉色 | R-WX §4.2 A |
| `lower` | `icon_power_lower` | 下挖 | 凹坑剖面 + 向下箭头；坑底海蓝，箭杆黄铜 | R-WX §4.2 A |
| `flatten` | `icon_power_flatten` | 平整 | 水平压板压在起伏土面；压板黄铜，压痕 1 px 深色 | R-WX §4.2 A |
| `smooth` | `icon_power_smooth` | 平滑 | 起伏波浪线渐变为平直；三点余波渐隐 | R-WX §4.2 A |
| `paint_ground` | `icon_power_paint_ground` | 涂地表 | 画笔 + 四色地表色块（草绿/沙黄/岩灰/雪白） | R-WX §4.2 A |
| `forest` | `icon_power_forest` | 造林 | 三棵不同高度的树苗 + 三粒土点；树冠三层绿 | R-WX §4.2 A |

### B 组 天气与水气（`category: "weather"`，10 项，必装）

| PowerId | 图标 id | 中文名 | 构图要点 | 来源 |
|---|---|---|---|---|
| `rain` | `icon_power_rain` | 降雨 | 珐琅云 + 三滴海蓝雨滴 | 原 14 项；R-WX §4.2 B |
| `snow` | `icon_power_snow` | 降雪 | 灰云 + 三片六角雪花；冷蓝底色块 | R-WX §4.2 B |
| `fog` | `icon_power_fog` | 雾 | 三条横向浅灰雾带 + 半掩山影 | R-WX §4.2 B |
| `lightning` | `icon_power_lightning` | 闪电 | 乌云 + 折线闪电（亮黄） | 原 14 项；R-WX §4.2 B |
| `lightning_storm` | `icon_power_lightning_storm` | 雷暴 | 双层乌云 + 三道折线闪电 + 三颗雨点 | R-WX §4.2 B |
| `heatwave` | `icon_power_heatwave` | 热浪 | 烈日 + 三条上升波浪线；橙红 | R-WX §4.2 B |
| `coldwave` | `icon_power_coldwave` | 寒潮 | 冰晶 + 向下冷气箭头；蓝白 | R-WX §4.2 B |
| `drought` | `icon_power_drought` | 干旱 | 龟裂土地 + 烈日 | 原 14 项；R-WX §4.2 B |
| `sandstorm` | `icon_power_sandstorm` | 沙尘暴 | 旋转沙柱 + 三粒沙点；沙黄 | R-WX §4.2 B |
| `set_weather` | `icon_power_set_weather` | 设定天气 | 云 + 三格拨盘（日/雪/雨）示意「手动/自动」 | R-WX §4.2 B |

### C 组 灾变（`category: "cataclysm"`，13 项必装 + 1 项可选）

| PowerId | 图标 id | 中文名 | 构图要点 | 来源 |
|---|---|---|---|---|
| `fire` | `icon_power_fire` | 点火 | 三层火苗 + 两点余烬 | 原 14 项；R-WX §4.2 C |
| `quake` | `icon_power_quake` | 地震 | 裂开的六面石块，裂缝珊瑚色 | 原 14 项；R-WX §4.2 C |
| `volcano` | `icon_power_volcano` | 火山 | 火山锥 + 喷发弧 + 三个熔岩点 | 原 14 项；R-WX §4.2 C |
| `tsunami` | `icon_power_tsunami` | 海啸 | 卷浪 + 岸线 + 白沫 | 原 14 项；R-WX §4.2 C |
| `flood` | `icon_power_flood` | 洪水 | 水位线 + 半淹民居 | 原 14 项；R-WX §4.2 C |
| `meteor` | `icon_power_meteor` | 陨石 | 带尾焰的陨石斜落 + 地面冲击环 | R-WX §4.2 C |
| `meteor_shower` | `icon_power_meteor_shower` | 陨石雨 | 三枚小陨石 + 多道尾焰 + 一片冲击尘 | R-WX §4.2 C |
| `tornado` | `icon_power_tornado` | 龙卷风 | 漏斗云 + 卷起碎屑 + 地面尘环 | R-WX §4.2 C |
| `tornado_swarm` | `icon_power_tornado_swarm` | 龙卷群 | 三只大小漏斗共用一条尘带 | R-WX §4.2 C |
| `hurricane` | `icon_power_hurricane` | 飓风 | 螺旋风眼 + 外圈雨带 | R-WX §4.2 C |
| `plague` | `icon_power_plague` | 瘟疫 | 带刺病原球 + 小警示三角（非血腥） | R-WX §4.2 C |
| `locust` | `icon_power_locust` | 蝗灾 | 两只蝗虫剪影 + 被啃的谷穗 | R-WX §4.2 C |
| `avalanche` | `icon_power_avalanche` | 雪崩 | 雪坡 + 滚雪团 + 下冲弧线 | R-WX §4.2 C |
| `nuclear` | `icon_power_nuclear` | 核爆（可选彩蛋） | 蘑菇云 + 辐射三叶 | R-WX §4.2 C；默认 `enabled=false` |

### D 组 生物/文明（`category: "life"`，12 项，必装）

| PowerId | 图标 id | 中文名 | 构图要点 | 来源 |
|---|---|---|---|---|
| `spawn_person` | `icon_spawn_person` | 投放人 | 小人正面剪影 + 向下箭头（箭头鎏金） | 原 14 项；R-WX §4.2 D |
| `spawn_tribe` | `icon_spawn_tribe` | 投放部落 | 三小人剪影 + 篝火 + 向下箭头 | R-WX §4.2 D |
| `spawn_herd` | `icon_spawn_herd` | 投放兽群 | 两只食草兽（鹿/羊）剪影 + 向下箭头 | R-WX §4.2 D |
| `spawn_tree` | `icon_spawn_tree` | 投放树 | 阔叶树 + 向下箭头（树冠三层绿） | 原投放工具；R-WX §4.2 D |
| `spawn_building` | `icon_spawn_building` | 投放建筑 | 民居（基座/框架/屋顶）+ 向下箭头 | 原投放工具；R-WX §4.2 D |
| `summon_myth` | `icon_power_summon_myth` | 召唤神话生物 | 龙形侧影 + 召唤法阵；龙眼一点珊瑚 | R-WX §4.2 D/§5.4 |
| `inspire` | `icon_power_inspire` | 启迪 | 灵感星 + 书本剪影；星为鎏金 | R-WX §4.2 D |
| `abundance` | `icon_power_abundance` | 丰饶 | 满溢果篮/穗束 + 三颗果实 | R-WX §4.2 D |
| `heal` | `icon_power_heal` | 治愈 | 玉色十字 + 新叶 | 原 14 项；R-WX §4.2 D |
| `harm` | `icon_power_harm` | 伤害 | 碎裂的心形 + 裂纹 | 原 14 项；R-WX §4.2 D |
| `fund` | `icon_power_fund` | 资助 | 钱袋 + 三枚金币 | 原 14 项；R-WX §4.2 D |
| `mediate` | `icon_power_mediate` | 调停 | 交叉双剑被橄榄枝分开 | 原 14 项；R-WX §4.2 D |

### E 组 信仰/神话/组合（`category: "faith"`，7 项，随 21 章 M4 落地）

| PowerId | 图标 id | 中文名 | 构图要点 | 来源 |
|---|---|---|---|---|
| `bless` | `icon_power_bless` | 祝福 | 光环 + 展翼/双手，金光 | R-WX §4.2 E |
| `curse` | `icon_power_curse` | 诅咒 | 倒悬断裂的符环 + 暗紫烟 | R-WX §4.2 E |
| `consecrate` | `icon_power_consecrate` | 祝圣 | 祭坛/圣所 + 光柱 | R-WX §4.2 E |
| `relic_grant` | `icon_power_relic_grant` | 赐予遗物 | 宝匣 + 发光遗物 | R-WX §4.2 E |
| `ruin_relic` | `icon_power_ruin_relic` | 毁坏遗物 | 碎裂遗物 + 裂纹 | R-WX §4.2 E |
| `doom_start` | `icon_power_doom` | 末日 | 天穹裂口 + 坠星/末日钟 | R-WX §4.2 E/§5.7 |
| `combo` | `icon_power_combo` | 组合神力 | 三枚相连符节/连锁环 | R-WX §4.2 E |

### 其余（原 14 项保留 + 角标）

| PowerId / 用途 | 图标 id | 中文名 | 构图要点 | 来源 |
|---|---|---|---|---|
| `undo` | `icon_power_undo` | 撤销 | 逆时针箭头 + 小时钟 | 原 14 项；R-WX §4.2 E |
| 神力光标 | `icon_power_cursor` | 神力光标 | 手型指针 + 目标环 | 原 14 项 |
| 参数角标 | `icon_power_strength` | 强度 | 三格递增竖条 + 小箭头（1 px 右下角标） | ART 计划 §5.2 |
| 笔刷笔径 | `icon_brush_size` | 笔刷半径 | 三个同心圆点，直径 4/8/12 px | 原投放工具 |
| 时间控制 | 复用 `icon_speed_pause`/`icon_speed_play`/`icon_speed_step` | 暂停/播放/逐步 | — | R-WX §4.2 E；§2.4 |

**计数校验**：必装 = A 6 + B 10 + C 13 + D 12 = **41**；扩展 = E 7 + undo/cursor 2 + nuclear 1 = 10；神力图标总数 = 41 + 10 = **51**；再加角标 `icon_power_strength`（1）= 52 个 `icon_power_*`；`icon_brush_size` 归投放工具。合计与主文件 §5.4 的逐项求和一致（【推算】）。

## §B 工具 / 图层 / 面板 / 速度 / 导航 / 资源 / 建筑图标完整清单

### B.1 观察工具（5）

| ID | 构图 |
|---|---|
| `icon_tool_inspect` | 鎏金放大镜，镜片内有四角星，柄为木纹 |
| `icon_tool_follow` | 镜头框 + 中心锁孔，四角短框 |
| `icon_tool_layers` | 三层错位叠片，顶层玉色、底层海蓝 |
| `icon_tool_locate` | 十字准星 + 中心点，外圈鎏金 |
| `icon_tool_pin` | 黄铜图钉，针尖朝下 |

### B.2 投放工具（5）

| ID | 构图 |
|---|---|
| `icon_spawn_person` | 小人正面剪影 + 向下箭头，箭头鎏金 |
| `icon_spawn_animal` | 狼侧影 + 向下箭头，狼眼一点珊瑚 |
| `icon_spawn_tree` | 阔叶树 + 向下箭头，树冠三层绿 |
| `icon_spawn_building` | 民居（基座/框架/屋顶）+ 向下箭头 |
| `icon_brush_size` | 三个同心圆点，直径 4/8/12 px |

### B.3 图层（12 + 3 子模式 + none = 16）

| ID | 构图 |
|---|---|
| `icon_layer_biome` | 方形底盘 + 草地/树/山剖面 |
| `icon_layer_temperature` | 温度计 + 半红半蓝液柱，刻度 2 格 |
| `icon_layer_moisture` | 水滴 + 两道波纹，蓝黄底 |
| `icon_layer_resource` | 矿石 + 麦穗交叉，左上高光 |
| `icon_layer_realm` | 旗帜 + 实线边界方格 |
| `icon_layer_realm_control` | 实线边框方格 + 旗（实控） |
| `icon_layer_realm_admin` | 虚线边框方格 + 聚落轮廓（行政边界） |
| `icon_layer_realm_unowned` | 灰色空白地块 + 灰旗（无主） |
| `icon_layer_threat` | 火焰 + 爪印 + 短刀，三点珊瑚 |
| `icon_layer_species` | 兽首/爪印剪影 + 三个分布点 |
| `icon_layer_loyalty` | 心形 + 色带折线 |
| `icon_layer_war` | 交叉双剑 + 战线虚线 |
| `icon_layer_trade` | 货车/帆船 + 路线虚线 |
| `icon_layer_tech` | 齿轮 + 书卷 |
| `icon_layer_famine` | 空碗 + 折断麦穗 |
| `icon_layer_none` | 斜杠圆圈（关闭，UI 状态） |

### B.4 面板（6）、速度（4）、导航（5）

| 类别 | ID | 构图 |
|---|---|---|
| 面板 | `icon_panel_observer` | 眼睛 + 人形轮廓（观察器） |
| 面板 | `icon_panel_settlement` | 三座民居剪影 |
| 面板 | `icon_panel_realm` | 王冠 + 旗 |
| 面板 | `icon_panel_world` | 卷轴/小地球 + 指针 |
| 面板 | `icon_panel_help` | 问号 + 展开书页 |
| 面板 | `icon_panel_settings` | 黄铜齿轮 |
| 速度 | `icon_speed_pause` | 双竖条 |
| 速度 | `icon_speed_play` | 右向三角 |
| 速度 | `icon_speed_step` | 竖条 + 右向小三角 |
| 速度 | `icon_speed_ff` | 双三角（倍率数字用等宽文本徽章，不画 7 张数字图标） |
| 导航 | `icon_nav_home` | 小屋/罗盘座 |
| 导航 | `icon_nav_fullmap` | 折叠地图 |
| 导航 | `icon_nav_zoom_in` | 放大镜 + 加号 |
| 导航 | `icon_nav_zoom_out` | 放大镜 + 减号 |
| 导航 | `icon_nav_north` | 罗盘 + 上指箭头（N） |

### B.5 资源（首批 5，`[本稿建议，待 07 资源表冻结]`）与建筑（首批 10，示例）

| 类别 | ID | 构图 |
|---|---|---|
| 资源 | `icon_resource_ore` | 矿脉晶簇（金属高光） |
| 资源 | `icon_resource_stone` | 石堆（三块） |
| 资源 | `icon_resource_wood` | 原木 + 年轮 |
| 资源 | `icon_resource_fish` | 鱼剪影 + 水泡 |
| 资源 | `icon_resource_berries` | 果串 + 两片叶 |
| 建筑 | `icon_build_house` | 民居 |
| 建筑 | `icon_build_warehouse` | 仓库（门 + 货箱） |
| 建筑 | `icon_build_farm` | 农田（垄沟 + 麦穗） |
| 建筑 | `icon_build_mill` | 磨坊（风车叶） |
| 建筑 | `icon_build_fisher` | 渔屋（网 + 船） |
| 建筑 | `icon_build_lumber` | 伐木场（锯 + 木桩） |
| 建筑 | `icon_build_mine` | 矿场（矿车 + 镐） |
| 建筑 | `icon_build_smith` | 铁匠铺（铁砧 + 锤） |
| 建筑 | `icon_build_barracks` | 兵营（盾 + 旗） |
| 建筑 | `icon_build_dock` | 船坞（船 + 栈桥） |

### B.6 物种与生境图标命名

| 类型 | 格式 | 数量规则 | 示例 |
|---|---|---|---|
| 物种 | `icon_species_<species_id>` | = `species.ron` 条目数（首批 40 → 148 候选 → 300+） | `icon_species_wolf`、`icon_species_dragon_ember` |
| 生境 | `icon_biome_<biome_id>` | = `biomes.ron` 条目数（26 = 16 陆地 + 10 水体/冰） | `icon_biome_forest`、`icon_biome_tundra` |

物种图标必须来自 `wb_data` 的物种表，生境图标必须来自生境表（03/04）；新增物种/生境时若缺图，CI 失败，禁止回退到通用图案。物种图标 = 纯侧身剪影 + 1–2 特征器官；生境图标 = 方/六边形底盘 + 斜视土层剖面 + 地表纹理；互不复用轮廓。
