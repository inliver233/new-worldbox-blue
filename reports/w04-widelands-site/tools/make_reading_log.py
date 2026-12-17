#!/usr/bin/env python3
"""Generate READING_LOG.md for w04-widelands-site (one line per fetched page).
Run from reports/w04-widelands-site: python -I tools/make_reading_log.py
"""
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "web_refs", "w04-widelands-site")

# page no -> (url path, one-line content summary, status)
P = {
 1: ("/", "官网首页：定位（开源 RTS、受 Settlers II 启发）、1.3.1 发布新闻、站点导航", "精读"),
 2: ("/wiki/Description/", "玩法三原则：道路-搬运工核心、委派而非微操（居民数千）、可扩展性", "精读"),
 3: ("/wiki/Game%20Manual/", "游戏手册索引：教程、基础/局内帮助、经济/军事、部落页、多人、FAQ", "精读"),
 4: ("/wiki/The%20Tribes/", "空页（“This article does not exist”），记录为失败链接", "登记"),
 5: ("/wiki/Creating%20Game%20Content/", "内容创作入口：地图编辑器、GameCustomizing、Lua 脚本、战役、Add-On", "精读"),
 6: ("/encyclopedia/", "百科索引：5 部落 × 建筑/货物/工人 + 经济网络 PDF/GIF", "精读"),
 7: ("/documentation/", "Sphinx 开发文档目录：Parallel Simulation、Map Geometry、Lua Scripting、Add-Ons", "精读"),
 8: ("/wiki/list/", "Wiki 全部页面清单（用于选题与查漏）", "浏览"),
 9: ("/wiki/TheTribes/", "五部落对比表（经济难度、特长、弱点、位置、战役）+ Europeans/Sumatrans Add-On 部落", "精读"),
 10: ("/wiki/BarbariansPage/", "野蛮人：历史、经济网络说明、Ranger/Gamekeeper 不直接产货、兵种合成示例", "精读"),
 11: ("/wiki/EmpirePage/", "帝国：历史、经济网络、Forester 说明、帝国士兵需木矛+头盔", "精读"),
 12: ("/wiki/AtlanteansPage/", "亚特兰蒂斯：工人无需经验/成本高、矿半径 5 格 3 矿工、食物配比公式、无酒馆", "精读"),
 13: ("/wiki/AmazonsPage/", "亚马逊（重定向自 The Amazons Tribe）：铁木/轻木/橡胶/绳索、无金属冶炼、可再生资源观", "精读"),
 14: ("/wiki/FrisiansPage/", "弗里斯兰：复杂经济、循环依赖死锁、木炭/回收、frisians-economy-ultra.wad", "精读"),
 15: ("/wiki/GameHelpbasicInterface/", "主菜单/单人/多人/重放/观众/队伍/共享王国/设置（部分 Outdated）", "精读"),
 16: ("/wiki/GameHelpInGame/", "局内 UI：七按钮、四类统计、Buildhelp 图标、经济选项、地质学家、快捷键", "精读"),
 17: ("/wiki/GameHelpquickstart/", "快速上手：道路坡度三档、每段一搬运工、地质学家标记颜色、经济系统/军事入口", "精读"),
 18: ("/wiki/GameHelpbuildingANewEconomy/", "两种开局策略（King of the Hill / 激进扩张），Outdated", "精读"),
 19: ("/wiki/GameHelpmilitaryAndWarfare/", "军事建筑与士兵上限（+N）、训练营容量与造新兵、进攻发起", "精读"),
 20: ("/wiki/Naval%20Warfare%20Quickstart%20Guide/", "1.2 实验性海战：战舰 Refit、载兵、舰战、入侵港口、armadas、fleet target", "精读"),
 21: ("/wiki/GameHelpMultiplayer/", "多人：metaserver/LAN、端口 7394-7396、P2P 传图、观众、desync 说明", "精读"),
 22: ("/wiki/GameHelpSinglePlayer/", "单人：AI 类型、部落、队伍、开局条件、胜利条件与积分表、战役、读档（Outdated）", "精读"),
 23: ("/wiki/Tips%20and%20Tricks/", "死锁与解法、库存策略、输入储量、矿井/水井枯竭概率、便宜练兵、森林墙", "精读"),
 24: ("/wiki/WidelandsFaqPlaying/", "玩法 FAQ：缺货/缺工人原因、地质学家 15 点、资源量 20/50、可攻击建筑、运输拥堵", "精读"),
 25: ("/wiki/GameCustomizing/", "自定义入口：生产建筑程序参考、工人程序、Lua 脚本文档", "精读"),
 26: ("/wiki/Add-Ons/", "Add-On 管理器（1.1 起）、10 类 category、上传需另设密码、审核", "精读"),
 27: ("/wiki/Ai%20Training/", "AI 遗传式训练：wai 文件（4 整数数组）、--ai_training、--auto_speed（~14 FPS）", "精读"),
 28: ("/wiki/AiLuaFramework/", "Lua AI 蓝图（Outdated）：Lua 太慢，仅适合做主循环壳", "精读"),
 29: ("/wiki/LuaScripting/", "Lua 用途：剧本、初始条件、胜利条件；文档在 /docs/wl/ 由源码生成", "精读"),
 30: ("/wiki/Scenario%20Tutorial/", "剧本教程：init.lua/starting_conditions.lua/mission_thread.lua、协程 run/sleep、set_wares/set_soldiers、F6 控制台", "精读"),
 31: ("/wiki/EditorHelpHelp/", "编辑器底部菜单九按钮与快捷键（Outdated）", "浏览"),
 32: ("/wiki/EditorHelp/", "编辑器入口：New/Random/Load/Continue Editing（Outdated）", "浏览"),
 33: ("/wiki/EditorHelpMainMenu/", "编辑器主菜单：地图尺寸 64-512 步长 16、随机地图参数、Map Options（Outdated）", "精读"),
 34: ("/wiki/EditorHelpToolMenu/", "编辑器工具：Height/Noise Height/Terrain/Immovable/Animals/Resources/Port space（Outdated）", "精读"),
 35: ("/wiki/EditorHelpPlayerOptions/", "编辑器玩家选项：数量、名字、部落、起始点（Outdated）", "浏览"),
 36: ("/wiki/StockLevels/", "蓝图：期望库存（desired stock）替代容量，持续影响哲学，军事优先级与限制（Outdated）", "精读"),
 37: ("/wiki/SoldierLevels/", "士兵四维等级 AT/DE/EV/HP 与战斗算例、部落差异（Outdated，缺 Frisians/Amazons）", "精读"),
 38: ("/wiki/WorkerDistribution/", "蓝图：Economy 层全局工人/士兵平衡算法、Request/Supply/Transfer 生命周期、minQos、becomes()", "精读"),
 39: ("/wiki/ResourceMining/", "蓝图：12 bit/三角形资源、360360 深度刻度、挖掘时间 ∝ end²−start²、迁移模型（archived）", "精读"),
 40: ("/wiki/GarrisonOnAttackables/", "蓝图（决定不实现）：可攻击建筑 garrison 最低驻军与失地计时", "精读"),
 41: ("/wiki/GenericMovementSuggestions/", "通用/职业/部落动作清单（archived，美术向）", "浏览"),
 42: ("/wiki/HelpTerrains/", "地形实现：64×64 索引色贴图、三角裁切、dithering、动画、节点 6 地形判定规则", "精读"),
 43: ("/wiki/Terminology%20Correspondence%20Table/", "旧称→新称对照表；未来术语 Barracks（Casern）、Garrison", "精读"),
 44: ("/wiki/DebuggingDesyncs/", "desync 调试：syncstream 哈希、样例格式、--record=desync.rec、diff 日志", "精读"),
 45: ("/wiki/ClientServerDesign/", "蓝图（archived）：C/S 架构 unit sighting 24 bit 带宽估算", "精读"),
 46: ("/wiki/SeafaringImplementation/", "航海蓝图：划艇水运/探险/殖民/海上进攻、美术规格、实施状态", "精读"),
 47: ("/wiki/RegressionTests/", "回归测试：codecheck、regression_test.py、--fail-on-lua-error、lua_testsuite.wmf", "精读"),
 48: ("/wiki/StatisticsSavedOnMetaServer/", "蓝图：对局统计上报 metaserver、积分计算公式（30 分钟门槛、x² 联盟加成）", "精读"),
 49: ("/wiki/AboutSourceCodeDocumentation/", "代码文档规范：Doxygen、Lua 文档用 Sphinx 从 .cc 提取", "浏览"),
 50: ("/wiki/Development/", "开发者入口：程序/内容创作者页面清单（含多份草案）", "精读"),
 51: ("/wiki/DevelopmentgameContent/", "内容开发索引：部落与剧情页（含 Northmen 旧称）", "浏览"),
 52: ("/wiki/BlueprintFreshMeat/", "蓝图（Outdated）：肉/鱼差异化、meat2 大动物、渔夫产出与每小时产量、water works", "精读"),
 53: ("/wiki/BlueprintRegions/", "蓝图（Outdated）：编辑器/游戏区域（regions）与 Lua 集成、editor_*.lua", "精读"),
 54: ("/wiki/BlueprintMenus/", "蓝图（Outdated）：货物/工人/建筑菜单六主题分类（已实现）", "精读"),
 55: ("/wiki/BlueprintSoldiersNotFromWarehouse/", "蓝图（archived）：士兵改由兵营（casern）征募（后被 Build 20 实现）", "精读"),
 56: ("/wiki/RoadMap/", "路线图（Outdated）：Build 20 计划（缩放、Barracks、Trading 推迟到 21）", "精读"),
 57: ("/wiki/AboutAudio/", "音频规范：Ogg、码率、音乐命名（intro/menu/ingame_xx）、音效同步", "浏览"),
 58: ("/wiki/AboutColors/", "玩家色：_pc.png 掩膜在渲染时替换", "精读"),
 59: ("/wiki/Dither_Layers/", "各出货地形与 Add-On 的 dither_layer 数值表", "浏览"),
 60: ("/wiki/WidelandsGoingCMake/", "SCons→CMake 迁移历史记录（不再维护）", "浏览"),
 61: ("/documentation/development/", "并行模拟三要素（种子 RNG/初始条件/Cmd_Queue）、禁用 std::set<Foo*>", "精读"),
 62: ("/documentation/geometry/", "地图几何：环面三角形网格、顶点表示、arccos(1/√3) 视角、Gouraud、拾取判据、区域", "精读"),
 63: ("/documentation/lua_index/", "Lua 文档目录：Introduction/tutorial/reference/core/map_objects/themes/auxiliary/roadmap/add-ons/richtext/implementation", "浏览"),
 64: ("/documentation/introduction/", "Lua 用于剧本/初始条件/胜利条件；win condition 示例（Harvest logs）；hooks.custom_statistic；调试控制台", "精读"),
 65: ("/documentation/tutorial/", "Sphinx 教程：.wmf 目录结构、scripting/init.lua、Hello World、Lua 基础与调用约定", "精读"),
 66: ("/documentation/reference/", "脚本参考目录：wl.bases/editor/game/map/ui、Programs（Production Sites/Workers）、Auxiliary", "浏览"),
 67: ("/documentation/roadmap/", "Lua API 未实现清单（construction sites、busy roads、forbid worker types、bobs）", "精读"),
 68: ("/documentation/add-ons/", "Add-On 规范：*.wad、addons ini、10 类、tribes/world/script/maps/map_generator/campaign/win/starting/ui_plugin/theme、快捷键、验证、国际化、上传", "精读"),
 69: ("/documentation/wlrichtext/", "富文本系统 <rt>…</rt> 与标签、Lua 便捷函数", "精读"),
 70: ("/documentation/implementation/", "Lua 实现：Cmd_LuaScript/Cmd_LuaCoroutine、Luna 类、Eris 持久化 globals.dump", "精读"),
 71: ("/encyclopedia/barbarians/buildings/", "野蛮人建筑百科（51 条：内部名/成本/产出/存储）", "结构化"),
 72: ("/encyclopedia/barbarians/wares/", "野蛮人货物百科（40 条：生产建筑/工人）", "结构化"),
 73: ("/encyclopedia/barbarians/workers/", "野蛮人工人百科（33 条：工作地/晋升）", "结构化"),
 74: ("/encyclopedia/empire/buildings/", "帝国建筑百科（52 条）", "结构化"),
 75: ("/encyclopedia/empire/wares/", "帝国货物百科（44 条）", "结构化"),
 76: ("/encyclopedia/empire/workers/", "帝国工人百科（34 条）", "结构化"),
 77: ("/encyclopedia/atlanteans/buildings/", "亚特兰蒂斯建筑百科（42 条）", "结构化"),
 78: ("/encyclopedia/atlanteans/wares/", "亚特兰蒂斯货物百科（44 条）", "结构化"),
 79: ("/encyclopedia/atlanteans/workers/", "亚特兰蒂斯工人百科（31 条）", "结构化"),
 80: ("/encyclopedia/frisians/buildings/", "弗里斯兰建筑百科（57 条）", "结构化"),
 81: ("/encyclopedia/frisians/wares/", "弗里斯兰货物百科（50 条）", "结构化"),
 82: ("/encyclopedia/frisians/workers/", "弗里斯兰工人百科（37 条）", "结构化"),
 83: ("/encyclopedia/amazons/buildings/", "亚马逊建筑百科（40 条）", "结构化"),
 84: ("/encyclopedia/amazons/wares/", "亚马逊货物百科（41 条）", "结构化"),
 85: ("/encyclopedia/amazons/workers/", "亚马逊工人百科（26 条）", "结构化"),
 86: ("/wiki/The%20Amazons%20Tribe/", "亚马逊部落页（与 AmazonsPage 同内容，无重定向提示）", "浏览"),
 87: ("/wiki/The%20Barbarians%20Tribe/", "野蛮人部落页（重定向别名，同 BarbariansPage）", "浏览"),
 88: ("/wiki/The%20Empire%20Tribe/", "帝国部落页（重定向别名，同 EmpirePage）", "浏览"),
 89: ("/wiki/The%20Atlanteans%20Tribe/", "亚特兰蒂斯部落页（重定向别名，同 AtlanteansPage）", "浏览"),
 90: ("/wiki/The%20Frisians%20Tribe/", "弗里斯兰部落页（重定向别名，同 FrisiansPage）", "浏览"),
 91: ("/wiki/The%20Widelands%20Project/", "项目现状：GPL、SDL、四世界、五部落、航海、编辑器、Add-On；2021-06 首个稳定版", "精读"),
 92: ("/wiki/The%20Europeans%20Tribe/", "Europeans Add-On 部落（1.1+，需 europeans_tribe.wad），未完成", "浏览"),
}


def main():
    out = []
    out.append("# w04-widelands-site 逐页阅读日志（READING_LOG）\n")
    out.append("- 说明：共 92 个快照页面（`web_refs/w04-widelands-site/page-NN.html` + `page-NN.txt`），每页一行；行号锚点均指 `page-NN.txt`。抓取时间 2026-12-17 17:10–17:17（UTC+8）。")
    out.append("- 状态：精读 = 正文逐段阅读并写入报告；结构化 = 由 `tools/extract_ency_html.py` 解析为 `encyclopedia/encyclopedia_<tribe>.md` 并抽查；浏览 = 只读标题/目录用于索引；登记 = 失败或空页。\n")
    out.append("| # | 页面（URL 路径） | 状态 | 内容摘要 |")
    out.append("|---|---|---|---|")
    counts = {}
    for n in range(1, 93):
        path, summ, status = P[n]
        counts[status] = counts.get(status, 0) + 1
        out.append("| %02d | `%s` | %s | %s |" % (n, path, status, summ))
    out.append("")
    out.append("## 统计\n")
    out.append("- 总页数：%d；%s" % (92, "；".join("%s %d 页" % (k, v) for k, v in counts.items())))
    out.append("- 失败/空页：page-04（`/wiki/The%20Tribes/` 空页）；计划中的 page-93（Sumatrans 部落页，HTTP 410）与 page-94（百科单建筑详情页样例，站点 TLS 失败）未保存，详见 `web_refs/w04-widelands-site/INDEX.md`。")
    out.append("- 未抓取但已知存在的页面类别：论坛 `/forum/`、新闻归档 `/news/`、地图库 `/maps/`、更新日志 `/changelog/`、开发者列表 `/developers/`、战役剧情 `BarbarianStory*`/`EmpireStory*`/`AtlanteanStory`/`FrisiansStory`、`/docs/wl/` 自动生成 Lua API 逐类页、`/wlmedia/wlhelp/network_graphs/*.pdf`、Wiki 其余蓝图（AboutBattle、LandUsagePlans、AiImprovements、EditorPlans、ImmovableProgramReference 等，`page-50.txt` 有链接）。")
    out.append("- 结构化产物：`reports/w04-widelands-site/encyclopedia/encyclopedia_{barbarians,empire,atlanteans,frisians,amazons}.md` 与 `encyclopedia.json`（242 建筑 / 219 货物 / 161 工人）。")
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "READING_LOG.md")
    open(p, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("wrote", p, "lines", len(out), "counts", counts)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    main()
