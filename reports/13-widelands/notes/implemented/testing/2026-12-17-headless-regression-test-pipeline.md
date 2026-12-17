# Agent Note: 无头场景驱动回归测试：用真实引擎跑 Lua 用例并检测确定性/内存/存档往返

Status: implemented

## Problem

Widelands 的核心风险集中在“整个引擎一起跑才出现”的交互：生产链、经济、AI、存档读档、Lua 场景脚本、网络同步、渲染前的对象生命周期。纯 C++ 单元测试覆盖不了这些跨系统行为；而依赖人工点 UI 的测试无法进 CI，也无法复现存档/读档类问题。项目需要一套能在持续集成里自动执行、能覆盖 `src/` 与 `data/` 两边、失败可定位的端到端测试体系。

另外，游戏要求确定性（回放、多人同步），但确定性问题通常在很久之后才表现为“不同步”或“存档后崩溃”，需要测试主动检查“存档再读档”与“多次运行结果一致”这类性质。

## Decision

**以 `regression_test.py` 为总入口，用真实 `widelands` 可执行文件无头运行脚本场景**（`repos/13-widelands/regression_test.py`）：

- **用例发现**：`discover_scenario_tests` 遍历 `test/maps/*/scripting/test*.lua`，用 `--scenario=<map dir>` 启动；`discover_loadgame_tests` 对 `test/save/*/*.wgf` 跑 `--loadgame`；`discover_game_template_tests` 对 `test/templates/test*.wgt` 跑 `--new_game_from_template`；`discover_editor_tests` 对 `test/maps/*/scripting/editor_test*.lua` 跑 `--editor`（`regression_test.py:516-575`）。
- **启动参数**：每个用例以 `--verbose --datadir=… --datadir_for_testing=… --homedir=<随机临时目录> --nosound --fail-on-lua-error --fail-on-errors --language=en` 启动（`regression_test.py:169-201`），超时 `-t` 默认 10 分钟（`regression_test.py:488-489`），`-j` 默认 0 表示按 CPU 推荐并行度，`--nonrandom` 可固定目录。
- **隔离**：`WidelandsTestCase.run()` 为每个用例 `tempfile.mkdtemp(prefix="widelands_regression_test_")` 创建专属 homedir（`regression_test.py:233-235`），避免测试间污染，成功且未要求保留时删除目录。
- **存档往返循环**：测试脚本可输出 `Script requests save to: <name>`，测试框架会在第一次进程退出后循环以 `--loadgame=<dir>/save/<name>.wgf` 重新启动并继续，直到所有请求的存档都被验证（`regression_test.py:253-276`）。`test/scripting/stable_save.lua`（51 行）是场景脚本通用的“稳定存档”辅助：调用 `game:save(savename)` 后以 `wake_me(...)` 等保存完成（`stable_save.lua:5-37`），并给出 `same_version()` / `check_reload_version()` 在重启读档后比对 `get_build_id()` 才打印 `All Tests passed` 并退出（`stable_save.lua:39-51`）。
- **成功判定**：返回码必须为 0（除非 `--ignore-error-code` 忽略 LeakSanitizer 的 58）；stdout 必须同时包含 `All Tests passed` 且不包含 `lua_errors.cc`；返回码 2 视为“SDL 初始化失败”跳过（CI 环境容错）；ASan/LSan 日志（`lsan_path`）中出现 `ERROR: ` 记为内存问题并保留日志（`regression_test.py:326-378`）。`LSAN_OPTIONS` 被注入 `suppressions=<datadir_for_testing>/asan_3rd_party_leaks exitcode=58 log_path=…`（`regression_test.py:193-200`）。
- **CI 注入**：`.github/workflows/build_testsuite.yaml` 的 `testsuite` job 矩阵为 `{Debug, Release} × ubuntu-24.04 × {clang-18, clang-17, g++-14, g++-13}` 加 6 组 ubuntu-22.04 旧编译器（g++-9/10、clang-12/13 各 Debug/Release），`fail-fast: false`；环境设 `SDL_VIDEODRIVER=x11`、`DISPLAY=:99.0`，步骤启动 `Xvfb :99 -screen 0 800x600x24 -ac +extension GLX` 并 `glxinfo` 探测；用 CMake `-DOPTION_BUILD_WEBSITE_TOOLS=ON -DOPTION_ASAN=ON -DOPTION_BUILD_CODECHECK=OFF -DUSE_FLTO_IF_AVAILABLE=OFF` 编译，验证 `make install`/`wl_uninstall`，运行 `utils/test/download_loadgame_testcases.sh`，最后 `./regression_test.py --ignore-error-code`（`build_testsuite.yaml:1-107`）。`ASAN_OPTIONS=detect_leaks=0`（注释说明 Xvfb 下的 X11 泄漏无法符号化，见 TODO），`LSAN_OPTIONS=suppressions=…/asan_3rd_party_leaks`。
- **其他 CI 侧**：`.github/workflows/build.yaml` 等 13 个 workflow 覆盖 Linux/macOS/Windows(MSVC/ARM)/AppImage 构建，`build_testsuite.yaml` 跑回归套件，另有 `build_codecheck.yaml`、`build_clang_tidy.yaml`、`i18n.yaml`、`pre-build_checks.yaml`、`check_vcpkg.yaml` 等（详见 [按变更路径裁剪的 CI 矩阵](../../implemented/process/2026-12-17-path-filtered-ci-matrix.md)）。
- **C++ 单元测试与同步测试**：`src/economy/test/test_road.cc`、`test_routing.cc`、`src/ai/test/test_ai.cc`、`test_ga.cc` 等对核心数据结构做单测；同步哈希由游戏内 `CmdNetCheckSync`/`CmdReplaySyncRead/Write` 在回放与联机时校验。

## Alternatives considered

- **纯 C++ 单元测试（mock 世界对象）**：运行快，但生产/经济/工地/存档的行为分布在大量对象协作中，mock 成本高且无法覆盖 Lua 数据与存档格式；Widelands 仍保留部分单测，但主要防线放在端到端场景。
- **依赖人工 QA 与回放报告**：社区玩家确实提交 `.wss`/回放，但无法在 PR 阶段阻止回归；`stable_save.lua` 这类存档辅助与 `.wss` 数据被反过来用于自动测试。
- **用脚本引擎（如直接跑 Lua + 假 `wl` API）模拟游戏**：可以测数据逻辑，但测不到 C++ 与 Lua 绑定、对象生命周期、存档等真正的问题来源。
- **只在内存里比较快照（不落盘/不读档）**：无法覆盖 Widelands 最脆弱的 `MapSaver/MapLoader` 与 `MapScriptingPacket` 往返；因此测试框架专门实现了“脚本请求存档→新进程读档→继续检查”的多段循环。
- **用进程内循环（不重启进程）跑多阶段测试**：无法发现“全局静态状态/单例句柄”在重启后不一致的问题，也不模拟真实读档入口。

## Consequences

**收益**：

- 端到端覆盖引擎与 `data/` Lua 数据：一次场景运行即可验证生产、建造、运输、战斗、AI、存档、Lua 脚本等联动。
- 随机 homedir + 固定语言 `--language=en` 让测试隔离且输出可比；`--fail-on-errors` 把内部断言失败和 Lua 错误升级为测试失败，防止“能跑但有错”被忽略。
- 存档往返循环把“save 能否 load 回来并继续运行”变成基础门槛；`stable_save.lua` 的 `game:save` 定时保存与 `wake_me` 唤醒让逻辑帧在真实游戏速度下被存/读，回放同步哈希则覆盖命令层面的确定性。
- 失败时目录保留（`-k`、失败用例打印 stdout 与 ASan 摘要），可直接查看残留文件定位问题。
- CI 矩阵覆盖多平台、多编译器（GCC/Clang/MSVC）、ASan 与静态检查，使跨平台与内存问题不晚于合并暴露。

**代价与边界**：

- 每个用例启动完整游戏、加载全部资源并运行数分钟；即使并行也需要不小的时间预算；默认 10 分钟超时，失败排查依赖日志。
- 需要显示环境（SDL/OpenGL）；返回码 2 的“SDL 初始化失败”会被跳过，可能掩盖环境问题。
- 场景脚本的 `.wmf` 与 Lua 测试本身成为需要维护的资产；测试粒度偏粗，失败定位靠日志与 `--verbose`。
- 所谓“无头”并非零渲染：仍依赖真实图形初始化（Xvfb + GLX），不能在不装 SDL 的极简容器内直接运行。
- CI 中 ASan 开着但 `detect_leaks=0`、`--ignore-error-code` 忽略 LeakSanitizer 退出码 58（注释指 issue #6807/#6805），内存泄漏检查在回归套件里实际被临时关闭；`regression_test.py` 仍会扫 ASan 日志的 `ERROR: ` 行并报问题。
- TSan 是单独的 `OPTION_TSAN` 构建，不被 `build_testsuite.yaml` 矩阵覆盖。
- 测试不覆盖性能/帧率回归（除非测试脚本自己断言时间[推断]）。

**对自研 WorldBox-like 的落点**：从“可无头运行的最小模式 + 脚本场景 + 随机隔离存档目录 + 失败关键字/返回码扫描 + 存档往返”五件套开始搭；即使游戏没有 `--fail-on-errors` 这类开关，也应尽早加一个“任何内部断言/Lua 错误都让进程非零退出”的测试模式，并用独立进程跑读档，这样后期重构才敢动模拟核心。
