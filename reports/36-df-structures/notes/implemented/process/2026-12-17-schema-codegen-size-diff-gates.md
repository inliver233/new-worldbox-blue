# Agent Note: 用 schema 校验、生成零错误与 PR 尺寸 diff 守住布局变更

Status: implemented

## Problem

df-structures 是 DFHack 的底层数据契约：一次字段增删、类型改变或对齐调整都会改变生成头文件的 `sizeof`/偏移，进而让所有插件、Lua 脚本、外部工具乃至存档布局出错。贡献来自社区逆向者，常见错误包括：XML 里写了生成器不支持的 `size`/`alignment`、枚举值回退、位域成员 base-type 不一致、容器层级放错、生成文件清单与 XML 不同步。仅靠人工 review 难以在合并前发现“看起来合理但实际改变布局”的改动。

## Decision

仓库把校验做成多层自动化门禁，并随每次提交/PR 运行：

- **XML Schema 校验**：`data-definition.xsd` 定义顶层 `TypeDefElements`/`SymbolsElements` 与各结构类型（`data-definition.xsd:17-80` 等）；CI 第一步 `xmllint --schema data-definition.xsd --noout df.*.xml symbols.xml`，把错误格式化为 GitHub 注解（`.github/workflows/build.yml:19-23`）。
- **代码生成零错误**：CI 执行 `perl ./codegen.pl`，输出中若出现 `error` 即失败（`.github/workflows/build.yml:24-28`）。生成器内部对非法输入直接 `die`：普通字段写 offset/size/alignment（`Common.pm:70-77`）、重名类型/全局（`Common.pm:102,116`）、枚举值回退或末值不符（`Enum.pm:55-57,79-81`）、位域枚举 base-type 不一致（`Bitfield.pm:52-54`）、padding 尺寸与对齐不整除（`StructFields.pm:307`）、容器层级非法（`lower-2.xslt:20-28`）等。
- **生成文件清单一致性**：CI 用 `list.pl` 产出的文件列表与 `codegen/` 目录实际文件排序后 `diff`（`.github/workflows/build.yml:29-33`、`list.pl:16-41`），保证仓库内生成清单与 XML 类型集合同步。
- **PR 类型尺寸 diff**：`check-type-sizes.yml` 对 PR 的 base 与 head 分别构建并运行 `xml-dump-type-sizes`，用 `tools/generate-type-dump.py` 由 `list.pl` 类型表生成 C++ 转储程序（`tools/generate-type-dump.py:9-28`、`tools/CMakeLists.txt:14-39`），在 Windows/Linux 64 位矩阵上产出类型尺寸，再由 `tools/compare-sizes.py:13-38` 比对出变化并生成 PR 评论（`tools/generate-type-size-comment.py:11-37`、`.github/workflows/check-type-sizes.yml`）。
- **与 DFHack 联编/文档构建**：`build.yml` 的 `test`/`docs` 作业调用 DFHack 的 `test.yml`/`build-linux.yml` 工作流，使用本仓库生成头文件编译测试与文档（`.github/workflows/build.yml:36-78`）。
- **本地格式约束**：`.pre-commit-config.yaml:1-39` 强制禁 tab、LF 换行、check-xml、check-added-large-files 等。
- **变更记录**：`changelog.txt:24-60` 按版本记录结构变更，例如 `53.16-r2` 支持 codegen override、`53.15-r3` 固定数组改 `std::array`。

## Alternatives considered

- **只做人工 review + 生成器报错** — 最强论据是零额外构建成本、不依赖 DFHack 工作流；但 `sizeof`/偏移变化在 XML diff 中不直观（例如新增一个 `int16_t` 让后面 40 个字段全部移动），reviewer 很难判断影响面。尺寸 diff 把影响显式化，因此保留。
- **在 XML 中手写并维护每个类型的预期 `sizeof` 断言** — 最强论据是可在纯 Perl 层校验、无需编译 C++；但不同平台（LP64/LLP64）与对齐规则使手写值难维护，且无法捕捉继承/虚表带来的变化。DFHack 选择生成 C++ 转储并在 CI 双平台运行。
- **只在 release 分支跑完整校验** — 最强论据是省 CI 资源；但布局错误若在合并后才发现，定位成本高，且 PR 评论需要 base/head 对照。因此 `build.yml` 在 push/PR 均跑，`check-type-sizes.yml` 在 PR 上跑。

## Consequences

- **收益**：非法 XML 在 schema/代码生成阶段即被拒绝；生成文件清单漂移可被 diff 发现；布局变化以 PR 评论表格呈现，跨 Windows/Linux 64 位对照。
- **代价与已知上限**：CI 依赖 DFHack 仓库工作流与 Perl/Python/xmllint 环境，外部贡献者本地不一定能完整复现；`tools/generate-type-size-comment.py:20-24` 有“若所有变化都是新增类型（`old_size == 0`）则清空结果”的特例，新增类型不会出现在尺寸警告中；`.github/workflows/check-type-sizes.yml:1` 仅在 `pull_request` 触发，直接 push 不比对。若未来尺寸风险主要来自新增类型或运行期动态布局，需要扩展该工具。

## Verification

可核对：`.github/workflows/build.yml:12-34`（schema → codegen → list.pl diff）；`.github/workflows/check-type-sizes.yml:1-134`（base/head 尺寸矩阵与评论）；`tools/compare-sizes.py:13-38`；`tools/generate-type-size-comment.py:20-24` 特例；`.pre-commit-config.yaml:1-39`。本次未在本地运行 CI 或 `codegen.pl`。
