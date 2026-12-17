# Agent Note: 按变更路径裁剪的 CI 矩阵与“预构建检查门”

Status: implemented

## Problem

Widelands 是一个跨平台桌面游戏 + 内容数据仓：C++ 源码约 29 万行、`data/` 下 2,314 个 Lua 文件、十几种构建目标（Linux 包、Windows MinGW/MSVC/ARM、macOS、AppImage）、多语言翻译目录、Sphinx 开发者文档与回归测试套件。如果每个 PR 都无条件跑全部平台构建、ASan/TSan 测试套件、clang-tidy、代码风格检查与翻译更新，CI 时间与 runner 成本不可接受；反之，如果只在合并后验证，跨平台编译错误、数据字段错误与风格违规会在主干堆积。

项目还需要处理社区贡献的代码风格一致性（历史遗留的 `clang-format` 版本差异、include 与 forward declaration 冗余、缺少版权头）、Lua 数据的风格与文档同步，以及翻译目录的自动同步（外部翻译平台 Transifex → 仓库）。

## Decision

**一个顶层 `Build` workflow 用路径过滤器决定下游 job 是否运行**（`.github/workflows/build.yaml`）：

- 触发条件：`pull_request`（opened/reopened/synchronize）与 `push` 到 `master`/`protected/*`；`concurrency.group = build-${{ github.ref }}` 且 `cancel-in-progress: true`，同分支旧运行会被取消（`build.yaml:1-10`）。
- `changes` job 用 `dorny/paths-filter@v4` 定义 YAML anchor 分组（`&src_cmake_dependencies` = `CMakeLists.txt`、`cmake/**`、`src/**`、`install-dependencies.sh`；`&installer` 在其上加 `data/**`；各平台安装器目录与对应 workflow 文件），输出布尔值 `codecheck`、`clang_tidy`、`test_suite`、`inst_windows_msvc`、`inst_windows_arm`、`inst_windows`、`inst_macos`、`appimage`（`build.yaml:12-110`）。`test_suite` 的路径过滤器细到 `data/!(campaigns|i18n|maps|music|sound)/**`，额外追踪少数被模板测试用到的地图 `data/maps/Crater.wmf/**` 等，以及 `regression_test.py`、`test/**`（`build.yaml:52-70`）。
- **预构建检查门**：`pre-build_checks` 为可复用 workflow（`.github/workflows/pre-build_checks.yaml`），仅当 `codecheck` 或 `clang_tidy` 过滤命中时调用对应子 workflow，并总是跑 `misc_sanity_checks`（校验 `data/txts/*.json` 与 `update_authors.py`、检查版权头、`find_unused_includes.py`、校验模板测试对起始/胜利条件的覆盖 `utils/test/check_template_test_coverage.py`）、`documentation`（Sphinx `./make.py html -graphs` 并上传开发者文档 zip）与 `lua_style`（先 `doc/sphinx/extract_rst.py` 再 `utils/lua_style_checker.py`）。下游 `testsuite`、各平台构建、`appimage`、`dev_release` 都 `needs: [changes, pre-build_checks]` 并各自按过滤结果 `if:` 运行（`build.yaml:114-145`）。
- **代码检查实现**：`build_codecheck.yaml` 先跑 `./cmake/codecheck/run_tests.py` 自测规则，再 `cmake .. -DCMAKE_BUILD_TYPE=Debug && make -j1 codecheck`，最后用 `grep '^[/_.a-zA-Z]\+:[0-9]\+:' build/codecheck.out` 判断是否有告警（`build_codecheck.yaml:19-31`）；`build_clang_tidy.yaml` 对应 `.clang-tidy` 与 `utils/run-clang-tidy.py`。
- **翻译同步**：`i18n.yaml` 仅在 `widelands/widelands` 仓库、按 cron（周一/周四/周六 02:00）或手动触发，安装 gettext/translate-toolkit/transifex CLI，调用 `utils/merge_and_push_translations.sh` 由 bot 提交（`i18n.yaml:1-35`）。
- **开发预发布**：`build.yaml` 后半段在 `master` 上收集各平台 artifact，检查缺失并更新 “Automated development pre-release”（`build.yaml:146-225`）。

## Alternatives considered

- **每个 PR 跑全矩阵（所有平台 × ASan/TSan × 全测试套件）**：覆盖最彻底，但一个纯文档/翻译改动也要跑 Windows ARM 构建与完整回归，排队与电力成本高，PR 反馈时间可能到小时级；路径过滤 + 预检查门把常见 PR 的反馈缩到“必要子集”。
- **只做 Linux 构建 + 单元测试，跨平台问题合并后发现**：过去许多项目采用，但 Widelands 的 Windows 安装器、macOS 打包与 MSVC 编译错误（`std::` 扩展、头文件顺序）需要专门 runner；一旦漏到主干会阻塞发布。
- **用代码托管平台的缓存/条件表达式硬编码 `if: contains(github.event...)`**：可读性差、维护困难；YAML anchor + paths-filter 的集中配置更清晰，且 `changes` job 输出的布尔量可被多个下游复用。
- **把格式/风格检查放在 pre-commit 本地钩子**：社区贡献者不一定安装钩子，且跨平台格式化工具版本不一致（`CMakeLists.txt` 的 codecheck 规则与 clang-format 版本需要统一）；服务端 CI 是最终防线，本地钩子只是可选的加速。
- **翻译直接在主仓库手工提交合并**：翻译平台（Transifex）的贡献流需要定期同步与冲突处理；cron bot + `merge_and_push_translations.sh` 把机械流程自动化为机器人 commit，减少人工合并冲突。

## Consequences

**收益**：

- 绝大多数 PR 只触发受影响的检查与构建，反馈更快、成本更低；`_anchors` 集中定义依赖，避免漏掉 `CMakeLists.txt`/`cmake/**`/`install-dependencies.sh` 这类隐性变更。
- 预构建门先于昂贵构建运行，且 `misc_sanity_checks` 覆盖数据 JSON 校验、版权头、未用 include、模板测试覆盖与文档生成 — 把“数据/流程类回归”挡在编译前。
- codecheck 的 `grep` 失败出口让风格违规必然失败，而非仅打印警告；`run_tests.py` 自测规则避免规则本身失效。
- 文档构建（Sphinx+graphviz）在每次改动时验证，防止 RST 破坏；Lua 代码风格检查覆盖了 `data/scripting` 与数据脚本。
- 翻译与 dev pre-release 由 cron/master 触发，不占用 PR runner。

**代价与边界**：

- `changes` job 若过滤规则遗漏某路径（例如仅间接影响测试的数据文件），下游 job 不会跑而漏检；`build.yaml:52-70` 专门列出例外地图与排除目录，规则维护需同步于测试夹具变更（源码中也有 `TODO(tothxa)` 指出 Windows msvc/mingw 共用目录导致过度触发，`build.yaml:72-78`）。
- `grep` 检查依赖 codecheck 输出格式；如果输出格式变化可能误判。
- 返回值“未触发 job”在 GitHub UI 中显示为 skipped，审阅者需要知道这是设计而非失败；没有合并门禁（required checks）自动化时，未经运行的平台构建需维护者人工判断。
- 翻译 bot 需要 secrets（`TXAUTH`、`WIDELANDS_FORMAT_TOKEN`），fork PR 无法验证该流程；翻译目录变更频繁会导致 `testsuite` 过滤排除 translations。
- 文档与 lua_style 每次改动都跑，文档渲染依赖 graphviz 等系统包安装时间。

**与其他决定的关系**：CI 矩阵与 [无头回归测试管线](../../implemented/testing/2026-12-17-headless-regression-test-pipeline.md) 的 `build_testsuite.yaml` 相衔接；本决定是“流程/工具链”层面的架构，与游戏运行时设计无直接耦合。对自研 WorldBox-like 项目的落点：CI 从第一天就用路径过滤 + 快速检查门（lint/json/schema）+ 按需重矩阵，并把“数据校验/资源引用完整性/存档往返”这类检查放进快速门，比只跑编译器更能防回归。
