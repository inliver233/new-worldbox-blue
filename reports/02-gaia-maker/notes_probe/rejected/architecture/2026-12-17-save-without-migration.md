# Agent Note: 存档只写版本字符串、不做迁移分支

Status: rejected — 一次性的版本号记录无法支撑 `Planet` 结构演进，任何字段变更都会让旧档解码失败

## Problem

存档需要自描述、可被列表界面快速扫描（不读整个世界体），并携带会话级元数据（调试模式、教程进度）。同时 `Planet` 的字段会随版本演进（例如新增 `Stat.animals`、`Animal.evo_exp` 都带 `#[serde(default)]`）。项目需要决定是否在存档头写入版本号并据此做结构迁移。

## Proposal

项目实际做法：`SaveFile` 头写入 `version = env!("CARGO_PKG_VERSION")`、`time`、`name` 与 `metadata`（rmp_named），主体为 `rmp_serde::to_vec(planet)`，整体再 zstd/gzip 压缩（`src/saveload.rs:57-143`、`src/platform/native.rs:44-72`、`src/platform/wasm.rs:27-61`）。读档时 `version` 仅被 `log::info!` 打印（`src/saveload.rs:90-98`），随后直接 `rmp_serde::from_slice::<Planet>(&data.planet_data)`；解码失败映射为 `ManagePlanetError::Decode` 弹窗（`src/manage_planet.rs:333-343`）。对新增字段依靠 `#[serde(default)]` 提供缺省（`State.forestation_speed/animal_evolution/civ_prob`、`Animal.evo_exp`、`Civilization.civ_control`、`Stat.animals`、`StartPlanet.height_map/initial_buried_carbon` 等）。

## Alternatives considered

- **`schema_version: u32` + 逐版本迁移函数链（中间结构体 `PlanetV1 → PlanetV2 → … → Planet`）**：这是最稳健的方案，能保证旧档在字段增删改名后仍可读，并可在迁移时补算新派生字段；未被采用的原因是项目单提交快照、开发期短，作者选择用 `#[serde(default)]` 扛住“加字段”，而 rmp 对 `HashMap`/`enum` 的命名结构体编码使加带默认值的字段天然兼容。其代价是任何非默认字段、枚举变体顺序变化（`#[repr(u8)]` 的 `Biome`/`CivilizationAge` 等）都会静默错位或直接 `Decode` 失败。
- **JSON 存档（`serde_json`）**：可读、易迁移、跨语言；被否原因是 `Planet` 含 `Array2d<Tile>`（8192×13 字段）与多个 `HashMap`，JSON 体积与解析开销大，rmp 紧凑二进制更省 I/O。
- **只存 delta / 事件日志回放**：存档最小且天然可回放；被否原因是 `Sim.rng` 不存档、`Time<Real>` 门控使模拟不可复现（`src/manage_planet.rs:160-245`、`src/planet/misc.rs:155-158`），日志回放根本无法重建同一状态，只能存全量快照。

## Consequences

- **收益**：存档格式极简（`[u8 version_len][version][u8 time_len][time][u8 name_len][name][u16 BE meta_len][meta][rmp(Planet)]`），列表界面 `from_reader(reader, header_only=true)` 只读头（`src/saveload.rs:145-188`）；`metadata` 与 `Planet` 分离让“调试开关/教程进度”不污染世界对象，且元数据损坏时回退默认值继续读世界。
- **代价与已知上限**：没有任何迁移代码，`version` 字段只是日志；`Planet` 任何必填字段增删改、枚举 `#[repr]` 重排都会让旧档 `Decode` 失败；`params` 版本不入档，`planet.params.ron` 改数值后旧档静默使用新参数模拟（行为漂移）；`SaveState.save_file_metadata` 挂在 `SaveState` 而非 `Planet` 上，新建/切换存档时需由 `change_current` 重置（`src/saveload.rs:20-55`）。**重访信号**：一旦发布后需要兼容旧档、或引入 Mod/自定义参数，应升级为 `schema_version + params_hash + 迁移链`，并在 CI 中用黄金存档做往返与迁移测试。
