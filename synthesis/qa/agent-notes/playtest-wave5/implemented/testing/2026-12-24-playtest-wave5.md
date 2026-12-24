# Agent Note: 冷启动试玩复评 Wave-5（main 13002b9）

Status: implemented

## Problem

Wave-1 试玩（main@01bda43）评 3.0/10「不可玩」：神力仅预览、人口 240 tick 归零、全英文、观察器字段为空、程序化图集灰噪点、longrun FAIL。此后 T2/T3/T4/T5/T6a/T6b/T7、app-stack（T8d/CJK/daynight/soak/截图）、life-names/life-births、perf-spike、hardening-r3、onboarding、v0flow-port-2 等已合 main，需要以新玩家视角复评「现在能不能玩」。

## Decision

由冷启动试玩子进程对 main@13002b9（release CPU 离屏 wb_app/wb_headless；另参 Bevy 窗口版实测）实跑八步 `v0_flow`、v0/zh 截图、daynight、onboarding、scenario v0_slice（sim/dual/real/512）、longrun、soak 60s，并按 AGILE_PLAY_PROTOCOL §6.2 的 10 问打分。结论：**7.0/10，八步 8/8 PASS，从「不可玩」变为「可玩的第一版」**；yes 4 / partial 6 / no 0。主要短板为开发 token 残留（神力面板 PENDING 文案与真实生效不一致、`V0.1`/`POWER #16`/`PERSON #1`）、引导步骤与界面不同步、CLI `--headless` 语义不一致与 512² 场景断言不适用、1024² soak p99 5.68ms 略超预算、画面观感 6.3/10、世界中后期缺「有事发生」（工作/建造/聚落/灾害/动物捕食）。

## Alternatives considered

- 等所有 verify_v0 项转绿后再试玩：会让「可玩版本」反馈延迟；按 D42 敏捷节拍，先交付阶段性可玩包并同步收集玩家视角问题，再逐项清零。
- 由主进程自己试玩：违反 D33（主进程只做规划/裁决/确认）且上下文昂贵；交独立子进程并把证据/草稿落盘。
- 只跑 headless 脚本不看真实窗口：Bevy 窗口版另由 playable-package 子进程实测（RTX 3060/Vulkan 弹窗 63.6 fps、中文正常），两者互补。

## Consequences

- `E:/新worldbox项目调查/playable/` 作为第一份可玩交付包；下一波合并后重打并更新版本号。
- 问题分流：开发 token → polish-no-proto；引导同步 → onboarding 后续；soak p99 → soak-600-fix；CLI/512 兼容 → 记 backlog；画面 P0 → art-water-lod / art-entity-variety / art-night-rain-r2；世界有事发生 → econ-jobs-wire / poli-wire / wx-runtime / fauna-behavior-visual。
- 证据与逐项结论见 `synthesis/qa/playtest-wave5-2026-12-24.md` 与 `tmp/recovery/playtest-wave5/`；子进程被上游抖动中断后由主进程基于落盘草稿与证据定稿。
