# Agent Note: 并行模拟（确定性）与 Lua/Add-On 数据驱动是 Widelands 两条架构红线

Status: implemented

## Problem

自研世界模拟若要支持多人、回放、Mod 与剧本，必须尽早确定两条架构红线：①模拟结果是否必须由“初始状态 + 随机种子 + 玩家命令序列”唯一决定；②规则内容是硬编码进引擎，还是用脚本/配置数据驱动。Widelands 官网文档给出了它为此付出的取舍与踩过的坑，可作为自研架构评审的对照基线。

## Decision

把官网文档中的以下约束记录为自研引擎的架构红线（锚点见 `web_refs/w04-widelands-site/`）：

1. **确定性三要素**：游戏逻辑只允许受 `pseudo RNG（初始种子完全决定）`、`starting conditions`、`送入 Cmd_Queue 的玩家命令序列` 影响；相同输入必须得到相同结果（`page-61.txt:24-32`）。多人采用“并行模拟”：各端各自跑完整模拟，只交换玩家命令，主控校验命令合法性（`page-61.txt:34-40`、`page-45.txt:131`）。
2. **禁用指针序**：逻辑层不得用 `std::set<SomePointer*>` 等依赖指针地址的排序/算术做决策，因为地址跨机器甚至跨运行都不稳定（`page-61.txt:44-54`）。
3. **同步流校验**：关键逻辑写 `syncstream`，哈希后在各端比对并写入 replay 文件；desync 即哈希不一致，并配有 `--record=desync.rec` 录制/回放工具定位（`page-44.txt:131-173`）。
4. **命令队列驱动 Lua**：Lua 初始脚本经 `Cmd_LuaScript` 入队，协程挂起/唤醒经 `Cmd_LuaCoroutine` 入队并按“希望被唤醒的时间”重新调度（`page-70.txt:27-31`）；存档时 Lua 全局环境用 Eris 序列化到 `map/globals.dump`，协程随 `Cmd_LuaCoroutine` 一起持久化（`page-70.txt:65-67`）。
5. **数据驱动内容**：部落/世界单位用 `register.lua` + `init.lua` 描述；生产建筑与工人的行为用“程序（programs）”脚本化（`page-68.txt:95-110`、`page-25.txt`）；胜负条件、初始条件、地图生成器、UI 插件、主题均为 Lua 脚本（`page-29.txt:129-135`、`page-68.txt:95-180`）。
6. **Add-On 扩展协议**：目录 `*.wad` + `addons` ini 元数据（category、requires、min/max_wl_version、sync_safe），修改已有单位走 `postload.lua` 的 `Descriptions.modify_unit`，新描述必须声明 `__skip_if_exists` 或 `__replace_if_exists`；地图生成器必须对同一 `kMapID` 产生完全相同的图（`page-68.txt:21-70, 104-170`）。

## Alternatives considered

- **客户端/服务器架构（服务器独占模拟，按视野下发 unit sightings）**：`ClientServerDesign` 蓝图估算每条约 24 bit 的“目击更新”，最坏 131072 个敌方单位约 3 Mbit/s，认为带宽可行；但该蓝图被标记为 archived 未实施（`page-45.txt:131-141`），Widelands 最终选择并行模拟，代价是玩家本地拥有全图信息（无探索迷雾的信息隐藏）。
- **把 Lua 用作 AI 主循环**：`AiLuaFramework` 蓝图记录了 2011 年 Nasenbaer 的结论——Lua 太慢，CPU 密集函数应写 C++、Lua 只做调度壳（`page-28.txt:137`），未采用纯 Lua AI。
- **硬编码规则、不做脚本层**：实现简单但无法支撑战役、胜负条件与 Mod；Widelands 选择把几乎所有“内容”放进 Lua，代价是存档必须持久化整个 Lua 环境（Eris）且协程状态随存档固化、改脚本后旧存档不生效（`page-30.txt:520-528`）。

## Consequences

- **收益**：自研引擎可以在第一版就锁定“命令队列 + 固定种子 RNG + 禁用地址序”三条纪律，并直接复用 Widelands 的 `Request/Supply/Transfer` 与 `Cmd_LuaCoroutine` 时间轮思路。
- **代价与已知上限**：并行模拟要求所有随机数走同步 RNG、所有排序稳定（Widelands 为此禁用指针容器），Mod 作者写错脚本或不同版本数据都会直接导致 desync（`page-21.txt:414-420`）；Add-On 还必须由官方标注 `sync_safe` 才能用于联机（`page-68.txt:56`）。
- **重访信号**：若自研项目不做多人/回放，可放宽确定性约束；若要做，则必须在加入第一个随机系统之前固化本 Note 第 1–3 条。
