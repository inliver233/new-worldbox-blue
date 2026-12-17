# Agent Note: 用 pickle 保存世界状态

Status: rejected — 0.19 已移除 pickle 存档格式，无法满足跨语言互操作与版本兼容

## Problem

WorldEngine 需要把包含十几种 NumPy 数组图层、阈值/分位字典和生成参数的 `World` 对象保存到磁盘并在之后加载（用于 `ancient_map`、`info`、`export` 以及其它语言/工具读取）。Pickle 是 Python 标准库里最直接的方案：`pickle.dump(world)` 即可序列化任意 `World` 对象与其中的 ndarray，不需要为每个图层写字段映射、dtype 转换或手工 schema。

## Proposal

（历史提案，冻结保留）用 Python `pickle` 作为 `.world` 世界文件格式：将 `World` 实例（`name/size/seed/generation_params/temps/humids/gamma_curve/curve_offset/layers`）整体 `pickle.dump` 到文件；加载时 `pickle.load` 恢复对象；CLI 的 `load_world`、`ancient_map`、`info`、`export` 都通过反序列化得到 `World`；同时可保留 `World.from_pickle_file(filename)` 作为库 API 入口（`.github/copilot-instructions.md` 中仍遗留此名）。

## Alternatives considered

- **Protocol Buffers（`.world`）**：需要手写 `.proto`、生成代码并为每种矩阵写转换，且每次加图层要改 schema 与字段号；优点是跨语言（Java 端 WorldEngine-Java 可直接解析）。最终在 0.18 引入并成为默认格式，pickle 被替代。
- **HDF5**：需要 h5py/Cython 可选依赖，安装门槛高；但适合科学计算栈与多语言读取，因此在 0.19 作为可选格式加入（`worldengine/hdf5_serialization.py`、`--hdf5`）。
- **自定义二进制/JSON**：需要自行设计版本头、dtype、行结构；没有现成生态，未采用。

## Risks

- **安全**：`pickle.load` 可执行任意代码，来自不可信来源的 `.world` 文件存在代码执行风险。
- **跨语言/跨版本**：pickle 依赖 Python 类定义、模块路径与 NumPy 版本；任何 `World` 字段改名/移动类、NumPy dtype 变化都会让旧文件无法读取，Java 等语言也无法读取，与 `README.md:40-42` 宣称的“Worlds can be loaded into python applications using WorldEngine itself as a library. Java applications can instead use WorldEngine-Java”冲突。
- **可读性与审计**：二进制 pickle 无法被其它工具检查、也无法像 protobuf/HDF5 那样只读取部分图层（`ancient_map` 只需部分字段）。
- **结论**：`CHANGELOG.md:19` 明确“Removed support for saving/loading worlds in/from pickle-format.”，此后 `.world` 固定为 protobuf（可选 HDF5）。若未来重提“便捷对象持久化”，只能作为临时缓存/测试 fixture（如 `copy.deepcopy`/临时文件），**不得**作为对外 `.world` 格式；对外格式必须保留跨语言 schema、显式版本迁移与只读字段检查。
