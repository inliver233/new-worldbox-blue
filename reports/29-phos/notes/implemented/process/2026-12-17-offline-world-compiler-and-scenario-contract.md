# Agent Note: 世界内容离线编译成场景 JSON，运行时只加载不生成

Status: implemented

## Problem

一个历史/架空世界模拟器需要大量"可信世界数据"：每个国家的政体、领导人、经济、军事、外交关系，以及给 LLM 看的史实要点；还需要地图多边形与阵营绑定。如果这些在运行时临时抓取或由模型现编，会有三个问题：数据不可复现、总量与 token 成本不可控、世界设定容易前后矛盾。反过来如果全靠手写一个大 JSON，维护 160 个国家与两张虚构地图也会失控。需要一套离线可重复、"编译"出场景文件的流程，以及一套运行时只读这些文件的通用模型。

## Decision

项目把世界数据生产放在 `scripts/` 离线脚本中，运行时读取 `backend/app/data/` 下的 JSON：

1. **通用场景模型**：`Scenario`（`backend/app/models/scenario.py:23-36`）包含 `id/name/description/start_year/start_month/map_style/custom_map_id/custom_map_feature_id_property/initial_territories/countries/alliances/initial_events/custom`。其中 `custom_map_id` + `custom_map_feature_id_property` + `initial_territories: Dict[feature_id, faction_id]` 三个通用字段让任意题材（2016 现实、星战、战锤 40K）零代码运行；国家数据是 `Dict[str, Country]`（`models/country.py:34-54`）。
2. **离线数据注入流水线**：`scripts/add_africa_ca.py`、`scripts/add_caribbean.py`、`scripts/add_small_states.py` 以硬编码字典补充缺失国家（`add_small_states.py` 的 `country(...)` 工厂与"把新国关系镜像写回对方国家"循环）；`scripts/gen_country_data.py` 为全部国家注入 `national_stats`（显式表或按军力/人均 GDP 估算）、`economy.sectors`（`sectors_from_gdp_per_cap` 按人均 GDP 分 7 档，`70-77`）、`military.equipment`（显式表或 `equipment_from_strength`：`STRENGTH_BASES` 6 类基础量 × `sqrt(max(0.1, gdp*budget_pct/100/50))`，`107-131`）；`scripts/inject_nation_briefs.py` 写入 147 份英文 `nation_brief`（缺失写空串）；`scripts/gen_galaxy_maps.py` 用固定随机种子生成两张 GeoJSON 风格自定义地图（`gen_galaxy_maps.py:23, 36-75, 97-134`）。
3. **运行时只加载**：`scenario_loader.load_scenario`（`backend/app/services/scenario_loader.py:17-30`）从 `data/scenarios/` 与 `data/custom_scenarios/` 找 `<id>.json`、`Scenario(**data)` 校验并缓存；`create_session`（`game_engine.py:66-108`）把静态国家字段复制成 `country_states` 运行态；`create_session` 时的 `initial_events` 只是转成 `WorldEvent` 放进历史（`game_engine.py:86-95`），不结算任何效果。
4. **自定义世界入口**：`POST /api/maps/upload`（`routers/maps.py:24-60`）校验 JSON/GeoJSON 类型并保存为 UUID 文件，返回首要素属性名；前端 `ScenarioEditor` 自动猜领地 key（`ID_PRIORITY`，`ScenarioEditor.tsx:117-145`）、上传、把 feature 指派给阵营，保存时形成 `initial_territories`（`ScenarioEditor.tsx:551-565`）。
5. **自定义场景落盘**：`save_custom_scenario`（`scenario_loader.py:60-70`）为无 id 的场景生成 `custom_<8位hex>`、强制 `custom=True`、`model_dump()` 后写 `data/custom_scenarios/<id>.json`。

## Alternatives considered

- **把世界数据放进数据库（SQLite/Postgres），运行时查询拼装** — 最强论据是便于按字段检索、局部更新和做外键约束；但单人游戏的场景是"整份加载、整份展示、整份引用"，用 JSON 文件可以直接版本化/分享/放到容器卷里，且 `Scenario(**data)` 即可完成一次全量校验，因此选择 JSON 文件 + 内存缓存（`scenario_loader.py:10`）。代价是没有数据库级外键，数据质量靠脚本自觉（见下）。
- **由 LLM 在开档时生成世界（国家、关系、事件）** — 最强论据是无限题材、零内容工作；但生成 160 个国家的数值与关系需要极长输出且难以保证一致（关系不对称、GDP 离谱），开档延迟与成本都高；Phos 选择"离线人类写/脚本补 + 少量 LLM 现场叙事"。
- **把 `nation_brief` 等文本放进运行时按需生成** — 最强论据是减小仓库体积；但它要求每次开局多调用 LLM 且结果不可复现，因此把 147 份要点离线写进 JSON。

## Consequences

- **收益**：场景即数据，换题材只改 JSON/地图；运行时零生成延迟；离线脚本可重复运行（`gen_country_data.py` 反复注入不会改变结果，`gen_galaxy_maps.py` 固定种子）；`Scenario` 校验挡住明显坏档；自定义地图上传带 UUID 路径守卫与 50MB 大小限制（`routers/maps.py:17-21, 38`）。
- **代价与已知上限**：**没有构建期数据校验**，离线注入已产生实测缺陷——`default_2016.json` 160 国、1,544 条有向关系里 714 条不对称（46%）、38 条指向不存在的目标键（`UAE/CHI/ALG/EU/KUR/YEM_houthis/LBN_hezb` 等），13 个小岛国没有 `nation_brief`，`personality` 在 160 国中全为空；`add_africa_ca.py`/`add_caribbean.py` 不镜像关系而 `add_small_states.py` 镜像，脚本策略不统一；README 的 "147 countries" 实际是 brief 数而非国家数；`ScenarioEditor` 保存时把 `alliances` 写成 `{}`、`initial_events` 写成 `[]`（`ScenarioEditor.tsx:515, 551-565`），会抹掉底稿的同盟与初始事件；运行时地图国家层还依赖远端 CDN 的 world-atlas（`WorldMap.tsx:14`）。**重访信号**：当脚本数量增加、国家/题材继续扩张或出现第二个维护者时，应在写 JSON 之前加一个"世界编译器 lint"（外键存在、关系对称、枚举合法、数值范围、brief 覆盖率、地图 feature 与 `initial_territories` 一一对应），并让编辑器保存时保留未编辑字段。
