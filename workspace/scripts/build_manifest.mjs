// 生成 workspace/manifest.json：全量目标清单、ID 映射、URL 类型、状态追踪。
// 仅主进程运行。输入数据来自《所有需调查的目标.txt》中提取的链接与上下文。
import { writeFileSync, existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const MANIFEST = resolve(ROOT, "workspace/manifest.json");

const CATEGORIES = {
  A: "一、上帝模拟与文明沙盒 (God-sim & civilization sandbox)",
  B: "二、殖民地与微观模拟 (Colony & micro simulation)",
  C: "三、极致系统复杂度的架构范本 (Architecture textbooks)",
  D: "四、底层物理沙盒与人工生命演化 (Physics CA & artificial life)",
  E: "五、世界生成、社会关系网与 LLM 前沿 (Worldgen, social sim & LLM)",
  F: "六、WorldBox / 矮人要塞本体逆向与 Mod 资源 (Reverse-engineering & modding)",
  W: "七、网页 / Wiki / 文档快照 (Web refs)",
};

// [id, name, url, kind, cat, tier, lang, focus]
const TARGETS = [
  ["01-ashfolk", "Ashfolk", "https://github.com/imsvidskiy/ashfolk", "git", "A", 1, "TypeScript/Three.js/React",
    "现代开源上帝模拟器：浮岛地形塑造、灾害（雨/闪电/龙卷风/陨石）、部落从石器到铁器时代（采集/建造/科技）、环境生成、生态演替、状态快照。重点提取：整体闭环架构、模拟循环、地形与生态演替、部落 AI 与时代演进、快照/序列化。"],
  ["02-gaia-maker", "Gaia Maker", "https://github.com/garkimasera/gaia-maker", "git", "A", 1, "Rust/Bevy ECS",
    "基于物理与地质学的行星地球化与上帝模拟（Steam Demo 开源）。重点提取：Bevy ECS 调度与系统集划分、行星气候/地质模型、生态与动物/文明模拟、渲染与模拟解耦、可复用 ECS 模式。"],
  ["03-worlds", "Worlds / World History Simulator", "https://github.com/Zematus/Worlds", "git", "A", 1, "C#/Unity",
    "类地行星生成 + 人类种群繁衍、迁徙、扩张、文化/语言/历史演化（与 WorldBox 同为 Unity+C#）。重点提取：宏观人口迁移模型、文化分裂与语言演化、地图分层、性能与大规模代理抽象。"],
  ["04-songs-of-foss", "Songs of the Eons (v0.3 FOSS)", "https://github.com/Calandiel/SongsOfFOSS", "git", "A", 1, "Lua/LÖVE2D",
    "硬核地质气候模拟：板块构造、火山热点、水文侵蚀、气候推导生态基底。重点提取：板块/地形生成管线、气候模拟（风带/降水/温度）、水文与侵蚀算法、Lua 架构与数据组织、性能取舍。"],
  ["05-stella-dei", "Stella Dei", "https://github.com/zenith391/Stella-Dei", "git", "A", 2, "Zig",
    "致敬 SimEarth 的 3D 行星生态与文明演变沙盒（Zig）。重点提取：3D 球面网格/行星表示、生态与文明演变规则、Zig 高性能数据布局、模拟循环设计。"],
  ["06-rim-rs", "rim-rs", "https://github.com/BulletTrain222/rim-rs", "git", "B", 1, "Rust/Bevy",
    "Rust+Bevy 复刻 RimWorld 模拟逻辑。重点提取：地图生成、Think Trees 思考树、Jobs 与工作优先级调度、温度/光照/电网、健康与战斗、寻路、存档系统、Bevy 大规模模拟组织方式。"],
  ["07-keeperrl", "KeeperRL", "https://github.com/miki151/keeperrl", "git", "B", 1, "C++/SDL2/OpenGL",
    "Steam 商业级开源《地下城守护者+矮人要塞+Roguelike》。重点提取：地牢挖掘与建造、生物特性/Buff/技能、敌对部落生态与 AI 小队行为、大地图征战、Z 层地图表示、存档与模组。"],
  ["08-dwarfcorp", "DwarfCorp", "https://github.com/Blecki/dwarfcorp", "git", "B", 2, "C#/XNA-FNA",
    "3D 矮人殖民地游戏（受 DF 与 Minecraft 启发）。重点提取：3D 体素地形挖掘、矮人任务分配、殖民地经济/需求、渲染批处理、有限状态机/行为树 AI。"],
  ["09-goblin-camp", "Goblin Camp", "https://github.com/Andres6936/GoblinCamp", "git", "B", 2, "C++/libtcod",
    "经典开源类 DF 游戏，侧重宏观经济与军事调度，libtcod 样本。重点提取：经济/库存/生产链、军事调度、时间与任务队列、libtcod 集成与地图渲染、数据驱动定义。"],
  ["10-project-porcupine", "Project Porcupine (TeamPorcupine)", "https://github.com/TeamPorcupine/ProjectPorcupine", "git", "B", 2, "C#/Unity",
    "Quill18 发起的开源太空殖民地模拟教学经典。重点提取：房间气密性与气体扩散、JobQueue 任务队列、Lua Mod 支持、家具/电力/温度系统、教学式分层架构（与 OrderOfThePorcupine 分叉对比差异即可，不重复深挖）。"],
  ["11-porcupine-fork", "Project Porcupine (OrderOfThePorcupine fork)", "https://github.com/OrderOfThePorcupine/ProjectPorcupine", "git", "B", 3, "C#/Unity",
    "社区接手维护分叉。重点：与 TeamPorcupine 原版相比新增/改进了哪些系统（diff 视角），继承到的有效设计；篇幅可较短但需给出 fork 差异清单。"],
  ["12-mindustry", "Mindustry", "https://github.com/Anuken/Mindustry", "git", "B", 1, "Java/libGDX",
    "自动化物流塔防 + 多人帧同步（确定性模拟）。重点提取：确定性模拟与网络同步、实体/组件（Entityc/Annotations 生成）、物流与生产链、电力网络、寻路与单位 AI、渲染优化、Mod/数据驱动。"],
  ["13-widelands", "Widelands", "https://github.com/widelands/widelands", "git", "B", 1, "C++/SDL",
    "《工人物语 2》开源重制。重点提取：经济系统（旗-路-搬运工网络、生产链、库存）、部落 AI 与军事、寻路、地图/地形、脚本/数据驱动（Lua）、多人同步与重放、渲染。"],
  ["14-space-station-14", "Space Station 14", "https://github.com/space-wizards/space-station-14", "git", "C", 1, "C#/Robust Toolbox",
    "硬核多人空间站模拟神作（SS13 现代重制）。重点提取：ECS + 定向事件总线（Directed Events）如何让数百系统解耦、组件/系统生命周期、网格与物理、大气/化学/电网/人体器官/机械系统、预测/网络同步、YAML 原型数据与本地化。"],
  ["15-ss14-docs", "Space Station 14 docs", "https://github.com/space-wizards/docs", "git", "C", 2, "Docs/Docusaurus",
    "官方文档源码。重点提取：ECS 架构章节、Robust Toolbox 工具链、原型/本地化/网络/内容贡献规范中体现的设计哲学与约定（配合 14-space-station-14 阅读）。"],
  ["16-veloren", "Veloren", "https://gitlab.com/veloren/veloren", "git", "C", 1, "Rust/ECS",
    "受 DF/Cube World 启发的开源体素开放世界 RPG。重点提取：worldsim（地形侵蚀、河流道路）、rtsim（Real-Time Simulation 后台商队贸易/经济供需/NPC/历史）、economy 模块、chunk 加载、ECS 与事件、网络同步。"],
  ["17-project-alice", "Project Alice", "https://github.com/schombert/Project-Alice", "git", "C", 1, "C++",
    "《维多利亚 2》开源引擎重写。重点提取：全球动态市场、商品供需、货币流通、POP 人口与政治倾向演进、经济 tick 数据导向设计、多线程/性能（SoA 数据布局）、docs/rules.md 规则文档。"],
  ["18-cataclysm-dda", "Cataclysm: Dark Days Ahead", "https://github.com/CleverRaven/Cataclysm-DDA", "git", "C", 1, "C++/JSON",
    "开源界模拟细节最恐怖的末日生存沙盒。重点提取：非 ECS 下靠庞大 JSON 数据驱动撑起规则引擎、载具拼装、多 Z 轴建筑、身体部位温度、生态模拟、物品/制造/战斗/UI 架构、性能优化（submap、活性区、刷新）。"],
  ["19-citybound", "Citybound", "https://github.com/citybound/citybound", "git", "C", 1, "Rust/Actor/Web UI",
    "Actor 并发模型的开源城市模拟。重点提取：Actor 消息传递与并行扩展、百万级个体微观模拟的抽象（分批/聚合/LOD）、程序化建筑生成、确定性/回放、与 ECS 的对比。"],
  ["20-powder-toy", "The Powder Toy", "https://github.com/The-Powder-Toy/The-Powder-Toy", "git", "D", 1, "C++/SDL",
    "物理元素沙盒鼻祖。重点提取：气压/气流速度、热传导、化学反应、核裂变、粒子网格数据结构与更新顺序、GPU/多线程/优化的演进、元素属性表与数据驱动、UI 与模拟分离。"],
  ["21-sandspiel", "Sandspiel", "https://github.com/MaxBittker/sandspiel", "git", "D", 2, "Rust/WASM/WebGL",
    "现代 Rust 落沙元胞自动机（WASM + WebGL）。重点提取：精简的 CA 规则表示、Rust→WASM 边界、WebGL 渲染、模拟循环与分块、可借鉴的极简设计。"],
  ["22-sands-of-rust", "sands-of-rust", "https://github.com/wg-romank/sands-of-rust", "git", "D", 2, "Rust/WebGL/GPU",
    "GPU Shader Block-Cellular Automata 海量粒子模拟。重点提取：块元胞自动机算法、GPU 并行更新策略（ping-pong、neighborhood 读取）、边界/冲突处理、WebGL 实现细节与局限。"],
  ["23-thrive", "Thrive", "https://github.com/Revolutionary-Games/Thrive", "git", "D", 1, "C#/Godot 4",
    "开源《孢子》精神续作。重点提取：单细胞代谢模拟、多细胞演化、Auto-Evo 自动进化与生态位竞争、规范 C# 架构/文档、模拟-表现分离、可测试性。"],
  ["24-alien", "ALIEN", "https://github.com/chrxh/alien", "git", "D", 1, "C++/CUDA/Vulkan",
    "GPU 人工生命模拟器：数百万粒子软体细胞、神经网络控制器与捕食演化。重点提取：GPU 数据结构与内存布局、细胞物理/信号传播/神经控制、演化与繁殖、高并发 GPU 计算模式、Vulkan 渲染互操作。"],
  ["25-fantasy-map-generator", "Azgaar's Fantasy Map Generator", "https://github.com/Azgaar/Fantasy-Map-Generator", "git", "E", 1, "JS/TS",
    "开源奇幻世界生成器。重点提取：Voronoi 多边形网格与板块、降水/生物群系、国家领土演化、文化/宗教、贸易路线、城市布局、命名生成、交互编辑与性能（大规模 SVG/Canvas）。"],
  ["26-worldengine", "WorldEngine", "https://github.com/Mindwerks/worldengine", "git", "E", 2, "Python",
    "基于科学模型的行星生成。重点提取：板块碰撞、雨影效应、侵蚀、Holdridge 生命带、生成管线与可插拔步骤、算法公式与参数、Python 性能权衡。"],
  ["27-neighborly", "Neighborly", "https://github.com/ShiJbey/neighborly", "git", "E", 1, "Python",
    "借鉴 DF/RimWorld/CK/WorldBox 的社会模拟与涌现叙事框架。重点提取：低保真高速模拟（数百年聚落史）、角色恋爱/职业/背叛/家族遗产、目标/日程/记忆/关系/社会规则、故事查询与筛选（story sifting）、数据驱动内容。"],
  ["28-cultivation-world-sim", "Cultivation World Simulator", "https://github.com/4thfever/cultivation-world-simulator", "git", "E", 2, "Python/LLM/RAG",
    "基于 AI Agent 工作流的动态修仙世界模拟器。重点提取：LLM Agent 架构、状态/记忆/事件驱动、工作流编排、世界规则与 LLM 分工、成本/一致性/防幻觉控制。"],
  ["29-phos", "Phos", "https://github.com/Ant3iros/Phos", "git", "E", 2, "Python/LLM",
    "基于本地/API 大模型的开源历史与地缘模拟器。重点提取：LLM 驱动的地缘/历史推演架构、状态表示、智能体决策与约束、输出解析与一致性维护。"],
  ["30-worldbox-llm", "HaveCake/worldbox", "https://github.com/HaveCake/worldbox", "git", "E", 3, "Python/LLM",
    "基于 LLM 的极简文字上帝模拟。重点提取：极简事件生成循环、提示词与状态组织、可借鉴的轻量原型设计（简短即可）。"],
  ["31-neomodloader", "WorldBox NeoModLoader", "https://github.com/WorldBoxOpenMods/ModLoader", "git", "F", 1, "C#/Unity/BepInEx",
    "WorldBox 社区 Mod 加载器。重点提取：Mod 加载与 Harmony 补丁机制、对 WorldBox 内部类/字段/行为的反射与钩子、游戏生命周期注入点、Mod 生态约定（NeoModLoader 如何透明化 WorldBox 内部架构）。"],
  ["32-worldbox-mcp", "worldbox-mcp", "https://github.com/fullya99/worldbox-mcp", "git", "F", 1, "C#/MCP/Reflection",
    "通过反射访问 WorldBox 内部对象的 MCP 工具，含 docs/game-api-notes.md（WorldTile、Actor、Kingdom、Power、模拟速度等）。重点提取：docs/game-api-notes.md 全文精华、WorldBox 内部对象模型/分层/模拟速度/世界尺寸限制、反射桥接设计。"],
  ["33-zhulu-rebuild", "ZhuluRebuild (逐鹿)", "https://github.com/ottoelysia688-beep/ZhuluRebuild-Public", "git", "F", 2, "C#/Unity",
    "WorldBox 大型东方王朝政治模拟重构 Mod。重点提取：在 WorldBox 现有内核上如何扩展政治/王朝/战争规则、数据存储、与原生系统的耦合/解耦手法、性能考量、发布内容是否完整。"],
  ["34-worldbox-multiplayer", "WorldBox True Multiplayer", "https://github.com/AlizerUncaged/worldbox-true-multiplayer", "git", "F", 2, "C#/Unity/Network",
    "WorldBox 实时联机 Mod。重点提取：联机架构（谁做主机、状态同步/命令同步）、WorldBox 模拟状态的序列化与增量同步、冲突处理、延迟与一致性、可复用的联机经验。"],
  ["35-dfhack", "DFHack", "https://github.com/DFHack/dfhack", "git", "F", 1, "C++/Lua",
    "矮人要塞开源内存钩子与插件工具集。重点提取：插件体系（C++ 核心 + Lua 脚本）、对 DF 内部数据的访问模式、事件/回调注入、DF 模拟的观察窗口（单位/地图/工作/建筑/历史）、对理解 DF 架构的价值。"],
  ["36-df-structures", "df-structures", "https://github.com/DFHack/df-structures", "git", "F", 1, "XML/Perl",
    "DF 底层数据结构逆向定义的完整描述。重点提取：DF 核心结构体组织（world、unit、item、building、map block/tile、history、entity、region）、内存布局与容器设计、字段语义、对自研模拟数据模型的启示。不许反编译或运行游戏本体，只读仓库内定义与文档。"],
  ["37-procgen-links", "procgen_links", "https://github.com/Flokey82/procgen_links", "git", "E", 2, "Markdown/Link collection",
    "程序化生成与世界模拟资料合集。重点提取：链接分类与高价值资料清单（Red Blob Games、Here Dragons Abound、Tarn Adams 模拟原则、Metadata-driven RAWs、抽象层级、Story Sifting 等）的要点摘要，标注值得深读的条目；可适当 WebFetch 抓取 3-6 篇关键外部文章补充要点。"],
];

// 网页/Wiki 资料（非 git 仓库或独立 wiki）
const WEB_TARGETS = [
  ["w01-gleba-itch", "Gleba (Songs of the Eons 作者续作) itch.io", "https://calandiel.itch.io/gleba", "web", "W", 3,
    "Calandiel 的下一代世界生成器：从页面/开发日志提取其相较于 SongsOfFOSS 的生成管线改进、板块/气候/地理模拟新思路。"],
  ["w02-stella-dei-itch", "Stella Dei itch.io 主页", "https://zenith391.itch.io/stella-dei", "web", "W", 3,
    "Stella Dei 的设计目标、玩法与生态/文明机制说明，对照源码补充设计意图。"],
  ["w03-keeperrl-wiki", "KeeperRL Wiki", "https://miki151.github.io/keeperrl_wiki/", "web", "W", 3,
    "KeeperRL 玩法/AI/机制文档 wiki，补充源码中的 AI 小队、地牢生态、存档/模组规则。可尝试 clone miki151/keeperrl_wiki 仓库或抓取页面快照。"],
  ["w04-widelands-site", "Widelands 官网", "https://www.widelands.org/", "web", "W", 3,
    "Widelands 设计文档/经济与 AI 说明、开发者 wiki 入口，补充 13-widelands 源码调研。"],
  ["w05-ss14-docs-site", "Space Station 14 官方文档站", "https://docs.spacestation14.com", "web", "W", 3,
    "重点抓取 /en/robust-toolbox/ecs.html 及 ECS/事件总线/网络/原型相关章节快照，作为 14/15 的补充。"],
  ["w06-modloader-wiki", "NeoModLoader Wiki (ModTutorialHome)", "https://github.com/worldboxopenmods/modloader/wiki/ModTutorialHome", "git-wiki", "W", 2,
    "NeoModLoader Mod 开发教程 wiki（git clone modloader.wiki.git）。重点提取：Mod 入口、Harmony 补丁、生命周期、常用游戏 API 暴露方式。"],
];

function buildEntry(t, kindOverride) {
  const [id, name, url, kind0, cat, tier, lang, focus] = t;
  const kind = kindOverride ?? kind0;
  const isGit = kind === "git" || kind === "git-wiki";
  const localPath = isGit
    ? (kind === "git-wiki" ? `web_refs/${id}` : `repos/${id}`)
    : `web_refs/${id}`;
  return {
    id, name, source_url: url, kind, category: cat, category_name: CATEGORIES[cat],
    tier, language_hint: lang, focus,
    local_path: localPath,
    ...(kind === "git-wiki" ? { clone_url: "https://github.com/worldboxopenmods/modloader.wiki.git" } : {}),
    status: isGit ? "pending_clone" : "pending_fetch",
    clone: isGit ? { status: "pending", commit: null, commit_date: null, branch: null, attempts: 0, error: null } : null,
    stats: null,
    research: { status: "pending", agent_id: null, report: `reports/${id}/REPORT.md`, summary: `reports/${id}/SUMMARY.md`, started_at: null, finished_at: null, size_bytes: null, review: "pending" },
  };
}

const items = [...TARGETS.map((t) => buildEntry(t)), ...WEB_TARGETS.map((t) => buildEntry(t))];

const manifest = {
  project: "世界模拟与上帝模拟开源项目集群式深度调研",
  created_at: "2026-12-17",
  updated_at: new Date().toISOString(),
  orchestrator: { concurrency_min: 20, concurrency_max: 32, main_process_reads_source: false },
  paths: {
    notes: ".agents/notes", logs: "workspace/logs", repos: "repos", web_refs: "web_refs",
    reports: "reports", themes: "synthesis/themes", volumes: "synthesis/volumes",
    master_bible: "synthesis/MASTER_ARCHITECTURE_BIBLE.md",
  },
  counts: { total: items.length, git: items.filter((i) => i.clone).length, web: items.filter((i) => !i.clone).length },
  items,
};

if (existsSync(MANIFEST) && process.argv.includes("--keep-status")) {
  // 保留既有 status/clone/research 状态，仅刷新静态元数据
  const old = JSON.parse(readFileSync(MANIFEST, "utf8"));
  const oldById = new Map(old.items.map((i) => [i.id, i]));
  for (const it of manifest.items) {
    const prev = oldById.get(it.id);
    if (!prev) continue;
    it.status = prev.status; it.clone = prev.clone; it.stats = prev.stats; it.research = prev.research;
  }
}

writeFileSync(MANIFEST, JSON.stringify(manifest, null, 2) + "\n", "utf8");
console.log(`manifest written: ${items.length} targets (${manifest.counts.git} git, ${manifest.counts.web} web)`);
for (const it of items) console.log(`  ${it.id.padEnd(26)} [${it.category}/${it.tier}] ${it.kind.padEnd(8)} ${it.source_url}`);
