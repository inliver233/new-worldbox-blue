# Agent Note: 以 XML 结构描述为单一事实源，编译期生成 C++ 与 Lua 反射，运行时只解析符号地址

Status: implemented

## Problem

DFHack 需要在进程内以与 DF 本体同等的速度读写 Dwarf Fortress 的全部运行时结构，同时暴露给 C++ 插件与 Lua 脚本、并跨越官方频繁的小版本更新。若结构布局以“字段名→偏移量”的手工表维护，字段数量增长后极易漂移且错误是静默的内存破坏；若完全依赖反编译头文件，维护成本不可接受；而每次小版本更新都重写全部访问代码同样不可行。

## Decision

数据结构的权威描述是 `library/xml/df.*.xml`（130 个文件、约 6.5 万行），字段按 C++ 声明顺序列出，由 `library/xml/codegen.pl:1-90` 在构建期读取并通过 XSLT 归一化，再经 `StructType.pm`、`Enum.pm`、`Bitfield.pm`、`StructFields.pm` 生成 C++ 头文件（`df::world`、`df::unit` 等）与 Lua 反射元数据（`library/include/df/` 不在仓库中，由构建产生）。XML 同时携带代码生成与工具需要的元数据：`ref-target`、`aux-value`、`instance-vector` + `key-field`（生成 `find(id)` 与 `binsearch_index`，见 `library/xml/StructType.pm:52-100`）、`since='vX.Y.Z'`、`has-bad-pointers`。

结构布局在编译期固化，绝对地址则在运行时解析：`symbols.xml` 按操作系统与可执行文件指纹登记 `global-address` 与 `vtable-address`，`VersionInfo::Addresses/VTables` 保存映射（`library/include/VersionInfo.h:31-40`），`DataStatics.cpp:22-32` 在启动时把地址写入 `df::global::*`。`Core::InitMainThread` 在识别 DF 版本后校验 `world/game/plotinfo/gps` 的 `sizeof` 与全局表一致，不一致即致命退出，可用 `--skip-size-check` 跳过（`library/Core.cpp:1204-1247`）。插件另以 `REQUIRE_GLOBAL(name)` 声明所需全局量（`library/include/PluginManager.h:324-330`），加载时缺失即拒载（`library/PluginManager.cpp:351-365`）。

运行时类型系统由 `type_identity / struct_identity / virtual_identity` 三层组成（`library/include/DataDefs.h:82-480`），为 C++ 的 `virtual_cast/strict_virtual_cast`、Lua 的字段读写（`library/LuaTypes.cpp:345-380`、`558-660`）以及 vtable 拦截共享同一套类型身份。

## Alternatives considered

- **跨进程读取 + 显式偏移表（早期 `Memory.xml` 方案）** — 最强论据是无需为每个 DF 版本重编工具、崩溃隔离且不受 DF 进程生命周期影响；但它无法达到 DF 自身的内存访问速度，也不能调用虚方法或与 UI 交互，字段增多后偏移表难以维护。df-structures 的 `SYNTAX.rst` 与 `docs/dev/Structures-intro.rst:5-14` 记录了被取代的原因：字段相对位置比绝对偏移稳定得多，且进程内访问与 DF 同速。
- **在插件中手写 `struct` 与偏移常量** — 最快上手、零构建依赖；但 DF 布局变化时产生静默错误而非编译错误，且完全无法服务 Lua 反射与统一类型判断。
- **完全从反编译结果自动生成结构** — 覆盖全、更新快时省力；但能自动恢复出的字段名/语义有限，联合体、位域与模板容器的判定不可靠，且无法携带 `ref-target` 等业务元数据，因此仍以人工维护的 XML 为准，反编译仅用于研究（`docs/dev/Memory-research.rst`）。

## Consequences

- **收益**：C++ 插件对 DF 内存的访问与 DF 本体同速（`docs/dev/Structures-intro.rst:12-15`）；同一份 XML 同时驱动 C++ 访问、Lua `df.*` 反射与类型转换，工具与脚本看到一致的字段名；`since`、`ref-target` 等语义元数据可被代码生成、Lua 与文档复用。
- **代价与已知上限**：任何布局变动都必须更新 XML 并重编 DFHack（`docs/dev/Structures-intro.rst:15-22`）；运行时必须靠 `symbols.xml` 指纹匹配与启动大小自检兜底，缺少符号的环境（如 Linux 符号发现流程）需 `--skip-size-check`；XML 未描述的字段无法访问，未知容器/联合体布局仍依赖逆向工作；代码生成器（Perl + XML::LibXML + XSLT）本身构成构建依赖。重访信号：若 DF 改为稳定 ABI 或发布官方 Mod API，可评估以官方绑定替代编译期布局固化。
