# Agent Note: 被否路线——停用一半的 Python 2 脚本桥与无测试重构

Status: rejected — 运行期脚本被注释、库未参与构建，造成“看似可 Mod 脚本、实际不可用”的假象与断链风险

## Problem

项目原始目标包含用 Python 定义事件、教程与 Mod 脚本（`Source/Scripting/Engine.cpp`、`Source/Scripting/Event.cpp`、`Library/gcamp/*.py`、`Library/gcamp_core/tutorial.py`、`Include/Goblin/Scripting/Engine.hpp:22-39`）。随着项目现代化/停维护，需要决定这套嵌入式 Python 2.7 桥的去留：保留、停用、还是彻底删除。同时需要决定如何验证“重构后功能仍有效”。

## Proposal

本仓库现状实际走的是“**保留代码、注释调用、停止构建、不做删除**”的路线：

1. `GCMain` 中 `Script::Init(args)`、`Script::Shutdown()`、`Script::Event::GameEnd/GameStart` 被注释（`repos/09-goblin-camp/Source/Util/GCamp.cpp:78, 127, 179, 327`）；`Game/Construction/Data` 中所有 `Script::Event::BuildingCreated/BuildingDestroyed/ItemCreated/GameSaved/GameLoaded/TierChanged` 被注释（`Game.cpp:283, 763, 841, 1277, 1294`；`Construction.cpp:266`；`Data.cpp:135, 253`）；`Mods.cpp:176` 的 `Script::LoadScript` 被注释，但 `apiVersion` 检查逻辑保留（`Mods.cpp:167-178`）。
2. `Source/CMakeLists.txt` 未 `ADD_SUBDIRECTORY(Scripting)`，主程序不链接 `Goblin.Scripting`；顶层 `CMakeLists.txt:26` 仍 `FIND_PACKAGE(PythonLibs 2.7)`、`vendor/python-modules` 仍在；`Source/Scripting/CMakeLists.txt` 仍在构建一个从未被使用的静态库定义。
3. `DevConsole.cpp:164-165` 仍调用 `Script::ExtractException/Script::LogException`，文档与教程仍宣称 Python 可扩展（`Documentation/dev-guide.rst` 的 Scripting 节为 TODO）。
4. 同期重构把旧的 `Stats` 替换为新 `Statistics` 类（`Include/Goblin/Util/Statistics.hpp`、`Source/Util/Statistics.cpp`），但未接回 `Camp::UpdateTier()`（仅声明于 `Include/Goblin/Mechanism/Camp.hpp:67`）与 `Statistics::workshops/farmplots` 递增逻辑，导致 `GetProgressionLevel()`（`Statistics.cpp:172-215`）依赖的 `workshops` 恒为 0，营地 tier 也不更新（`Menu.cpp:191-199`、`Events.cpp:136-143` 受影响）。
5. 测试方面：`Test/Unit` 仅有 `TestCoordinate.cpp`（29 行，测 `Coordinate` 默认值与方向映射），`Test/Mock/FakeIt` 仅作为 mock 库存在；`JobManager/StockManager/Construction/Statistics` 等核心系统无单测或集成测试。

## Alternatives considered

- **完整删除脚本桥与 Python 依赖** — 最强论据是彻底消除死代码与误导，构建更简单；但可能被视为丢失未来 Mod 能力。本项目选择“保留但不启用”，结果留下断链风险与文档/行为不一致。
- **完整恢复并测试脚本桥** — 最强论据是兑现 Mod 脚本与教程承诺；但需 Python 2.7 环境、补齐事件调用、构造/物品绑定测试，成本高。本项目未走此路。
- **为重构后的宏观系统补集成测试（建工坊→库存→等级→tier 解锁；建小队→下所有 Order→AI 分支）** — 最强论据是能立即捕获 `UpdateTier/workshops` 漏接线与 PATROL 无实现；本项目未建立此类测试，依赖人工试玩。
- **用脚本或 CI 检查“枚举/UI/AI 三端一致性”与“注释掉的调用清单”** — 本项目没有此类门禁。

## Risks

若自研项目仿照“保留代码、注释调用”的做法，会面临：① 编译时代码仍引用已不链接的库（`DevConsole.cpp:164-165` 对 `Script::*` 的调用在 `Source/User` 参与构建时可能直接导致链接失败，[推断] 除非另有桩或该文件被条件编译）；② 用户/Mod 作者依据 `mod.dat` 的 `apiVersion` 与 `gcamp` 模块误以为脚本可用，实际静默不加载；③ 宏观系统重构后无测试护航，`tier` 与进度系统静默失效（`Camp.hpp:67`、`Statistics.cpp:185-205`）而无人察觉；④ 教程脚本存在但无法运行。**重提条件**：只有在目标平台确定不再支持旧 Python 2.7、决定用新语言/新 API 重写 Mod 桥并配备端到端测试时，才应重新引入脚本能力；否则应直接删除死代码与依赖。
