# Agent Note: 用 DataContainer schema 生成世界状态的 SoA 存储

Status: implemented

## Problem

Project Alice 要在一个进程里同时承载约 17000 个省、最多 2000 个国家、6000 个市场、10 万个工厂与 30 万 POP（上限见 `src/gamestate/dcon_generated.txt:1472,3983,4891,5571,6207` 各对象的容量声明），并且需要同时满足四件事：每日经济/人口更新能按 id 块并行与向量化；存档能按需排除可变派生字段；联机 lockstep 能对游戏状态做确定性校验和；Mod 能在不重编译核心系统的情况下增加数据字段。手写结构体数组 + 指针图做不到：指针无法持久化、并行遍历要维护索引、加字段牵动存档和校验和。仓库需要一个"数据模型只有一个真源，其余（句柄类型、关系查找、并行遍历、序列化、校验和标签）全部生成"的机制。

## Decision

仓库以 `src/gamestate/dcon_generated.txt`（约 7490 行、54 个对象、78 个关系）作为全部持久化游戏状态的唯一 schema，并在构建期由 DataContainer 生成器产出句柄、访问器、关系数组、并行遍历与序列化代码。该决定包含以下硬性规则：

- **实体是行号**：每种对象由 `make_index{...}` 或 `object{...}` 声明，生成的 `dcon::*_id` 是指向列存储的整数索引；跨表引用（如 `nation` 持有省 `dcon_generated.txt:3983` 起、`market` 关系 `:4891`、`trade_route.volume` 按 `commodity_id` 的 float 数组 `:5353`）都是 id 或生成的关系句柄，而不是 C++ 指针。
- **存储策略按生命周期三选一**：`contiguous` 表稳定且不可删除（`province :1472`、`state_instance :3507`、`commodity :318`）；`erasable` 表允许删除并复用空槽（`nation :3983`、`market :4891`、`trade_route :5353`、`factory :5571`）；`compactable` 表删除后前移保持紧凑（`pop :6207-6290`、`province_adjacency :1996-2040`、`diplomatic_relation :5393-5420`）。compactable 表的外部句柄在删除后会失效，因此使用方必须遵守 `docs/accessing_data.md:99-101` 的"按业务键重定位"约定（POP 用省、文化、宗教、类型四元组）。
- **字段携带持久化与校验语义**：每个字段用 `tag{}` 选择是否进入场景（scenario）、存档（save）、读档后是否保留（keep_after_state_reload）、是否排除在联机校验和之外（mp_checksum_excluded）。`get_save_checksum` / `get_mp_state_checksum`（`src/gamestate/system_state.cpp:5592` 起）与 `serialize`（`src/gamestate/serialization.hpp:193-215`）直接读取这些标签。
- **关系是生成的**：一对多关系生成 `for_each_*`/`in_*` 遍历；多对多用 `multiple{2}` 加 `composite_key` 生成按 pair 的查找（如 `diplomatic_relation`，文档用法见 `docs/accessing_data.md:45-62`）。
- **访问约定**：普通读写走 `state.world.*_get_*` / `*_set_*`；需要语法糖时用 `dcon::fatten(state.world, id)` 胖句柄（`docs/accessing_data.md:5-9`）；遍历与并行用 `for_each_*`、`execute_parallel_over_*` 或带顺序不变量的范围（陆省 `0..first_sea_province-1`，`docs/accessing_data.md:15-17`）。
- **构建集成**：`CMakeLists.txt:618-650` 定义了 4 条 `add_custom_command`，分别从 schema 生成 DataContainer 容器、FIF 接口、Lua 绑定与 OOS 报告器；生成器与依赖通过 FetchContent 引入（`CMakeLists.txt:475-489`、`dependencies/CMakeLists.txt:4-19`）。

## Alternatives considered

- **普通 `std::vector<Struct>` + 指针/索引** — 最直观，单线程开发最快。否决原因：并行/向量化需要按字段紧凑布局（SoA），而 AoS 结构体会把 30 万 POP 的 `uconsciousness` 与大量不相关字段混在同一缓存行；并且指针不能直接序列化，加字段要手改存档读写和校验和代码。schema 生成把这三件事一次解决。
- **通用 ECS 框架（如 EnTT 风格）** — 能按组件切 SoA 也支持动态增删组件。否决原因（此条为基于仓库形态的[推断]，仓库内没有选型记录）：本项目还要求"每个字段有 scenario/save/mp_checksum 标签"、"关系能按 pair 查找"、"生成类型化访问器给几千处调用点用"，通用 ECS 不提供这些领域语义，自己再包一层反而比生成器更重。
- **手写代码生成脚本但不持久化 schema** — 即把 schema 直接写进 C++ 宏。否决原因：schema 需要被生成器、Lua 绑定、OOS 报告器多处同时消费，集中在纯数据文件才能由不同工具链共享。

## Consequences

- **收益**：数据布局、序列化范围、校验和范围、并行遍历入口集中在一处；新增字段通常只改 schema 与使用点，存档和 checksum 跟随标签自动变化；句柄是整数，使 `execute_parallel_over_*` 与 `ve::fp_vector` 块处理成为常规手段（见 `src/economy/adaptive_ve.hpp:1-107` 与 `docs/accessing_data.md`）。
- **代价与已知上限**：依赖外部 DataContainer 生成器与定制 CMake 命令，脱离生成器无法单独编译；`compactable` 表句柄失效规则成为调用方纪律，误用不会在编译期暴露；每表有容量上限常数（`province` 17000、`pop` 300000、`factory` 100000、`nation` 2000），突破需改 schema 并重新生成。
- **重访信号**：当需要超越生成器的存储特性（如运行时任意字段、跨实体事务）或表容量上限成为玩法约束时，应重开此决定，而不是在调用方打补丁。

## Verification

- `src/gamestate/dcon_generated.txt` 存在且含 `storage_type` 与 `tag` 定义；生成代码在构建后由 `CMakeLists.txt:618-650` 产出。
- `tests/dcon_tests.cpp:7-74` 对生成的关系赋值/清空/删除行为做回归。
- `docs/accessing_data.md:5-17,45-62,99-101` 描述当前访问约定；`src/gamestate/system_state.cpp:5592` 起的 checksum 函数读取 schema 标签。
