# Agent Note: 本项目最值得抄的架构决策：以“字段顺序即布局”的单一 XML 定义生成 C++ 与反射元数据

Status: implemented

## Problem

《矮人要塞》的数据结构需要被 DFHack 及周边工具（Lua 绑定、内存扫描器、Dwarf Therapist、调试 GUI）共同读取。早期 `Memory.xml` 以“全局地址 + 字段绝对偏移”描述结构，字段少时可行；一旦已知字段增长到上千个，显式偏移表难以维护、容易出错，而且无法利用“字段相对顺序比绝对偏移更稳定”这一事实，游戏版本一更新就要逐条重算偏移（`README.md:13-27`、`SYNTAX.rst:16-45`）。同时 C++ 结构体本身不能反射，工具需要另有一份字段名/类型/语义元数据，否则会形成“结构定义、Lua 绑定、调试显示”多份真源。

## Decision

仓库采用“单一 XML 定义源 + 代码生成”的架构：每个 `df.*.xml` 按 C++ 声明顺序罗列字段，`codegen.pl` 读取全部 `df.*.xml`（`codegen.pl:43-54`），经两遍 XSLT 规范化后由 Perl 生成 C++ 头文件与反射元数据。

- **布局推导**：字段顺序即内存布局；普通字段禁止手写 `offset/size/alignment`（`Common.pm:70-77`），只有 `padding` 例外（`StructFields.pm:303-311`）。生成器按 `ld:meta` 派发数值、字节串、全局类型、compound、pointer、static-array、STL/DF 专用容器（`StructFields.pm:272-385`）。
- **类型登记与依赖**：所有类型先收集到 `%types` 并查重（`Common.pm:96-108`），弱引用只生成前向声明，强引用才 `#include`（`Common.pm:225-270,329-343`），从而支撑 1,139 个 struct、960 个 class、672 个 enum、551 个 bitfield 的互相引用（计数来自 `grep '^    <struct-type'` 等）。
- **构造与默认值**：生成构造函数，数值/指针默认 0，带 `ref-target`/`refers-to` 的有符号字段默认 -1，枚举取首项，`init-value` 覆盖（`StructFields.pm:425-497`）。
- **反射元数据**：每个字段生成 `FLD(PRIMITIVE/SUBSTRUCT/POINTER/STATIC_ARRAY/CONTAINER/STL_VECTOR_PTR, name), type_identity*, count_or_flags, &EXTRA(...)`，汇总为 `struct_field_info T_fields[] = { ..., { FLD_END } }`（`StructFields.pm:512-629`、`Common.pm:531-569`）；指针的 `is-array`/`has-bad-pointers` 编入 `count` 的 bit0/bit1（`StructFields.pm:601-607`）。
- **运行时类型身份**：为每个类型生成 `const type_identity_for<T> T::_identity(sizeof(T), allocator, parent_identity, name, ..., fields)`；类还生成 `adjust_vtable(this, _id)` 与虚表继承合并（`StructFields.pm:737-792`、`StructType.pm:104-192`）。
- **按 ID 查找**：带 `instance-vector`/`key-field` 的类型自动生成 `get_vector()/get_vector_ptr()/find(id)/binsearch_index(...)`（`StructType.pm:43-102`），如 `unit` 对应 `$global.world.units.all`（`df.unit.xml:2606`）。
- **构建可扩展性**：字段元数据按类型名首字母拆到 26 个 `static.fields-a..z.inc`（`StructFields.pm:691,792-800`、`codegen.pl:224-232`）；只写内容有变化的文件并清理陈旧生成物（`codegen.pl:166-179,248-253`）。

## Alternatives considered

- **沿用 `Memory.xml` 的显式偏移表** — 最强论据是“只依赖绝对偏移，可跨多个 DF 版本复用同一份描述，且字段未知也不影响已知字段读取”（`SYNTAX.rst:22-26` 确实如此评价旧格式）。但字段数量上来后偏移表无法表达相对顺序，版本变化时维护成本与错误率不可接受，因此被 `[自述]` 明确放弃（`README.md:13-27`、`SYNTAX.rst:28-45`）。
- **手写 C++ 头文件，不生成** — 最强论据是直接、无 Perl/XSLT 构建依赖、可用 C++ 模板做特化。但数千结构与 17,784 处 `original-name` 标注无法手工同步，且反射元数据会与结构定义漂移，故未采用。
- **运行时从外部描述文件解析而非编译期生成 C++** — 最强论据是热更新结构定义、无需重编；但访问 DF 内存会有解析/间接开销，违背“插件访问 DF 结构与 DF 自身代码一样快”的目标（`SYNTAX.rst:47-51`），故未采用。

## Consequences

- **收益**：结构定义、内存布局、反射元数据、按 ID 查找代码由同一来源生成；DF 版本升级时改动集中到对应 XML，CI 可校验 schema、生成零错误与类型尺寸差异（`.github/workflows/build.yml:12-34`、`check-type-sizes.yml`）。
- **代价与已知上限**：任何字段增删或类型变化都会改变后续字段偏移，必须重新编译 DFHack；代码生成依赖 Perl `XML::LibXML`/`XML::LibXSLT`；匿名 compound/“not a compound”分组存在对齐与语义风险（`df.world.xml:572`、`df.item.xml:304`）。当结构布局稳定性不再重要、或目标语言具备完整运行时反射时，应重访是否仍需编译期生成。

## Verification

在仓库内可确认：`codegen.pl` 存在并实现上述流程；`StructFields.pm:531-569` 实际生成字段表；CI 在 `ubuntu-22.04` 上执行 `xmllint --schema data-definition.xsd`、`perl ./codegen.pl` 零错误、`list.pl` 输出与生成目录 diff（`.github/workflows/build.yml:12-34`）。本次未在本地运行脚本，结论基于源码静态核对。
