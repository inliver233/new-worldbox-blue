# -*- coding: utf-8 -*-
import re, io, sys

p = '从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md'
s = open(p, encoding='utf-8').read()
missing = []

def rep(old, new, count=1):
    global s
    n = s.count(old)
    if n < 1:
        missing.append(old[:80])
        return
    if count == 'all':
        s = s.replace(old, new)
    else:
        s = s.replace(old, new, count)

# ---------- header / §0 ----------
rep('视图 = Bevy 视图层（0.20.1，或已有 0.18 代码时精确锁 `=0.18.1`，只读快照 + 差量 + 命令通道）；跨 crate 纯类型契约集中在 `wb_api`；本章是 crate 依赖表、类型登记簿、`SystemId` 总表与技术栈版本口径的 owner 章，字段偏移/位域/段号/预算数字一律引用 `CONTRACTS-R0.md`（下称 R0）对应行，不另定义。**',
    '视图 = Bevy 视图层（冻结 `=0.20.1`，仅当已有按 0.18 动工代码或 0.20.1 阻塞时精确锁 `=0.18.1`，只读快照 + 差量 + 命令通道）；跨 crate 纯类型契约集中在 `wb_api`；本章是 crate 依赖表、类型登记簿、`SystemId` 总表与技术栈版本口径的 owner 章，字段偏移/位域/段号/预算数字一律引用 `CONTRACTS-R0.md` v0.2（下称 R0，唯一权威，见 `〔R0:C-03/BEVY-01〕`、`〔R0:C-03/CRATE-01〕`）对应行，不另定义。**')
rep('**不管**：每格字段与偏移（owner 03，R0 C-01）、存档段字节编码（owner 12，R0 C-03/SAVE-*）、性能预算数字（owner 13 / `PERF_BUDGET.md`，R0 C-04）、渲染/美术规格与 LOD 阈值（owner 10/25）、玩法规则（04–08、19–24）。',
    '**不管**：每格字段与偏移（owner 03，`〔R0:C-01/H-01〕` 起）、存档段字节编码（owner 12，`〔R0:C-03/SAVE-00〕`–`〔R0:C-03/SAVE-22〕`）、性能预算数字（owner 13 / `PERF_BUDGET.md`，`〔R0:C-04/STG-SUM〕`）、渲染/美术规格与 LOD 阈值（owner 10/25）、玩法规则（04–08、19–24）。')

# ---------- §1.2 ----------
rep('**版本决策（C-24，文内两案并写，ADR-10）**：',
    '**版本决策（C-24 已由 R0 v0.2 冻结：默认 `=0.20.1`，触发条件 `=0.18.1`；`〔R0:C-03/BEVY-01〕`、`R0-DEC-02`；ADR-10）**：')
rep('| **A（推荐）** | 新仓库未动工 | `bevy = "=0.20.1"` |',
    '| **A（默认，已冻结）** | 新仓库尚未动工、视觉层 crate 占位 | `bevy = "=0.20.1"` |')
rep('| **B** | 已有按 0.18 动工的代码 | `bevy = "=0.18.1"` |',
    '| **B（仅触发条件）** | 已有按 0.18 动工的代码，或 0.20.1 API/生态出现阻塞（如 `bevy_ui`/子 crate 拆分实测失败） | `bevy = "=0.18.1"` |')
rep('**子 crate 拆分标 `[待验证]`**，拆分失败即并入 `wb_app`，不作为硬约束【依据: R-SA §1.2 Q-04；R0 C-03/CRATE-08】；',
    '**子 crate 拆分标 `[待验证]`**，拆分失败即并入 `wb_app`，不作为硬约束（`〔R0:C-03/CRATE-08〕`；R-SA §1.2 Q-04；见开放问题 O-02-03）；')

# ---------- §1.3 ----------
rep('（1.100.1 满足 Bevy 0.20.1 的 MSRV 1.97.1 与全部选定 crate 的 MSRV）【代码事实】[依据: X-SF §10.1、§10.2]。',
    '（1.100.1 满足 Bevy 0.20.1 的 MSRV 1.97.1 与全部选定 crate 的 MSRV）【代码事实】[依据: X-SF §10.1、§10.2]；`〔R0:C-03/ENV-01〕`。')

# ---------- §2.1 ----------
rep('### 2.1 crate 职责与依赖表（与 R0 C-03/CRATE-* 完全一致）',
    '### 2.1 crate 职责与依赖表（与 R0 v0.2 C-03/CRATE-* 完全一致：13 active + 1 reserved）')
rep('**本表取代箭头图**；任何依赖方向冲突以 R0 C-03/CRATE-01..14 为准',
    '**本表取代箭头图**；任何依赖方向冲突以 `〔R0:C-03/CRATE-01〕`–`〔R0:C-03/CRATE-14〕` 为准')
# wrap crate row ids
s = re.sub(r'^\| C-03/CRATE-(\d\d) \|', lambda m: '| 〔R0:C-03/CRATE-%s〕 |' % m.group(1), s, flags=re.M)
rep('| 〔R0:C-03/CRATE-03〕 | `wb_data` | L1 | 内容定义 schema 与注册表（`CreatureDef`、`SpeciesPrototype`、`RuleDef`、`Reaction`、`PowerDef`、`BiomeDef`、`good/recipe` 等）、`validate()`、`data_hash`、`frequencies.ron` 解析、原型库 | `wb_core`、`wb_api` | 不依赖 `wb_world`、`wb_sim`、`wb_render`；不得在加载期持世界 | 数据与模拟解耦，可离线校验 |',
    '| 〔R0:C-03/CRATE-03〕 | `wb_data` | L1 | 内容定义 schema 与注册表（`CreatureDef`、`SpeciesPrototype`、`RuleDef`、`Reaction`、`PowerDef`、`BiomeDef`、`good/recipe` 等）、`validate()`、`data_hash`、`freq.ron` 解析、原型库；**I-02 B0** 权重/效用/参数数据表（`weights.ron` 等，可解释理由映射）；**I-03 P0/P1** Rust 类型 SSOT＋RON＋`ContentDiagnostic`＋未读字段审计＋稳定内容 ID＋`schema_version`＋`content_hash` 分层＋闭集 Patch＋加载阶段 0–5（P2 后置；名称冻结，不改名 `wb_content`） | `wb_core`、`wb_api` | 不依赖 `wb_world`、`wb_sim`、`wb_render`；不得在加载期持世界；**不用 `bevy_asset` 作内容主加载器；不实现脚本层** | 数据与模拟解耦，可离线校验（`R0-DEC-04`；`R0-DEC-12`） |')
rep('| 〔R0:C-03/CRATE-06〕 | `wb_script` | L2 | 脚本宿主接口实现：只读 `Observation`→白名单 `Intent`、fuel/内存/时间沙箱、`HookHost`、fallback；VM 仅 P3 可选 | `wb_core`、`wb_api`（可选特性引入 VM 运行时） | **不依赖 `wb_sim`、`wb_world`、`wb_data`、`bevy_*`**；不直接改世界、不持实体引用、不进每 tick 核心循环 | 脚本是外设；I-01 当前不建（见 §8） |',
    '| 〔R0:C-03/CRATE-06〕 | `wb_script`（**保留名，不创建**） | —（保留） | **保留名，不创建**；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/事件订阅点 H01–H19）；I-01 裁决 **B adopted，C-lite/D deferred**；不公开 ABI、不承诺兼容；重访条件见 I-01 verdict | 若未来重访通过：仅 `wb_core`、`wb_api`（+可选 VM 运行时） | **当前不存在该 crate**；不得出现在 `wb_sim`/`wb_app`/`wb_headless` 等任何 crate 依赖；不直接改世界、不持实体引用、不进每 tick 核心循环（D-09/C-04） | 脚本是外设；保留名不创建（`R0-DEC-03`；`〔R0:C-02/SYS-0004〕` 保留未启用） |')
rep('| 〔R0:C-03/CRATE-08〕 | `wb_render` | L2 | Bevy 视图层实现：像素相机、分块瓦片、单 pass 光照、精灵/动画、粒子、覆盖层、UI 渲染、调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（允许的引擎库） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；只消费 `WorldView`/`FrameDelta`/`FxEvent`；工作线程不建 GPU 资源 | 视图可替换，渲染只读快照 |',
    '| 〔R0:C-03/CRATE-08〕 | `wb_render` | L2 | Bevy 视图层实现：像素相机、分块瓦片、单 pass 光照、精灵/动画、粒子、覆盖层、UI 渲染（`wb_render::ui`）、调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（允许的引擎库；Bevy 版本见 `〔R0:C-03/BEVY-01〕`） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；只消费 `WorldView`/`FrameDelta`/`FxEvent`；工作线程不建 GPU 资源 | 视图可替换，渲染只读快照；`wb_ui` 非独立 crate（`R0-DEC-10`） |')
rep('按 feature：`wb_mod`、`wb_script`、`wb_net`、`wb_narrative` | 不直接改模拟状态（必须走 `Command`）；不把不可见实体强映射为 Bevy 实体；不把镜头状态送入模拟 | 视图装配根 |',
    '按 feature：`wb_mod`、`wb_net`、`wb_narrative`（**不含 `wb_script`**） | 不直接改模拟状态（必须走 `Command`）；不把不可见实体强映射为 Bevy 实体；不把镜头状态送入模拟 | 视图装配根 |')
rep('可选 `wb_net`、`wb_narrative`、`wb_script`、`wb_mod` | 不依赖 `bevy_*`/`wb_render`/`wb_app`；不绕过命令直接改世界（测试夹具除外） | CI 与验收无 GPU |',
    '可选 `wb_net`、`wb_narrative`、`wb_mod`（**不含 `wb_script`**） | 不依赖 `bevy_*`/`wb_render`/`wb_app`；不绕过命令直接改世界（测试夹具除外） | CI 与验收无 GPU |')
rep('**crate 数量口径**：内核六 crate = `wb_core`/`wb_world`/`wb_data`/`wb_path`/`wb_sim`/`wb_save`（不依赖 Bevy）；契约层 `wb_api`；视图 `wb_app`/`wb_render`；外围可选 `wb_script`/`wb_mod`/`wb_net`/`wb_narrative`；无头 `wb_headless`；共 14 个（R0 C-03）。**`wb_ui` 在 R0 v0.1 不是独立 crate**：玩家 UI 由 `wb_render` 的 UI 渲染与 `wb_app` 的 `bevy_ui` 插件承担（见 §6.1），`wb_render` 内可设 `ui` 模块，不另立 crate（如主进程要拆 `wb_ui`，须先改 R0 C-03/CRATE-*；已列开放问题 O-02-07）。',
    '**crate 数量口径（R0 v0.2）**：**13 个 active crate**（`CRATE-01..05`、`CRATE-07..14`）＋**1 个保留名**（`CRATE-06` `wb_script`，不创建）＝14 个编号。内核六 crate = `wb_core`/`wb_world`/`wb_data`/`wb_path`/`wb_sim`/`wb_save`（不依赖 Bevy）；契约层 `wb_api`；视图 `wb_app`/`wb_render`；外围可选 `wb_mod`/`wb_net`/`wb_narrative`；无头 `wb_headless`。**无 `wb_engine`/`wb_replay`/`wb_testkit` 独立 crate**（装配在 `wb_app`，回放/测试入口在 `wb_headless`）；**`wb_ui` 不是独立 crate**（`R0-DEC-10`：玩家 UI 在 `wb_render::ui`/`wb_app` 插件，见 §6.1）；**`wb_data` 名称冻结、不改名 `wb_content`**（`R0-DEC-04`）。')
# dependency graph
old_graph = '''```text
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api/wb_core（+bevy_*）
  ├─▶ wb_save ─▶ wb_world/wb_data/wb_api/wb_core（实现方 wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data/wb_api/wb_core
  ├─▶ wb_script ─▶ wb_api/wb_core（+可选 VM）
  ├─▶ wb_net ─▶ wb_save/wb_api/wb_core
  └─▶ wb_narrative ─▶ wb_save/wb_api/wb_core
wb_headless ─▶ wb_sim/wb_save/wb_world/wb_path/wb_data/wb_api/wb_core（+可选 net/narrative/script/mod）
```'''
new_graph = '''```text
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api/wb_core（+bevy_* =0.20.1）
  ├─▶ wb_save ─▶ wb_world/wb_data/wb_api/wb_core（实现方 wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data/wb_api/wb_core
  ├─▶ wb_net ─▶ wb_save/wb_api/wb_core
  └─▶ wb_narrative ─▶ wb_save/wb_api/wb_core
wb_headless ─▶ wb_sim/wb_save/wb_world/wb_path/wb_data/wb_api/wb_core（+可选 net/narrative/mod）
（保留名 wb_script：不创建、不在依赖图内；若未来重访通过，仅 wb_core+wb_api，由 wb_app/wb_headless 以 feature 注入）
```'''
rep(old_graph, new_graph)
rep('关键边说明（与 R0 C-03 一致）：① `wb_sim` 不依赖 `wb_script`/`wb_mod`/`wb_net`/`wb_narrative`，这些扩展由 `wb_app`/`wb_headless` 启动时以 `wb_api` 的 `HookHost`/`HookDispatch` trait 对象注入；若 trait 对象在热路径开销不可接受，可改为编译期 feature + 静态分发（代价是运行时不可替换）[待验证]；② `wb_render` 与 `wb_save` 不依赖 `wb_sim` 实现；**删除旧草案的 `wb_render → wb_save` 箭头**；③ `wb_script` 仅依赖 `wb_core + wb_api`（D-09）；④ `wb_core` 零领域依赖。**CI 规则 `C-03/CRATE-15`**：`cargo tree -p wb_sim` 出现 `bevy`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 之一即 FAIL；`cargo tree -p wb_script` 出现 `wb_sim`/`wb_world`/`wb_data` 即 FAIL；`cargo tree -p wb_render` 出现 `wb_sim`/`wb_save` 即 FAIL。',
    '关键边说明（与 R0 v0.2 `〔R0:C-03/CRATE-01〕`–`〔R0:C-03/CRATE-14〕` 一致）：① `wb_sim` 不依赖 `wb_script`/`wb_mod`/`wb_net`/`wb_narrative`，这些扩展由 `wb_app`/`wb_headless` 启动时以 `wb_api` 的 `HookHost`/`HookDispatch` trait 对象注入；若 trait 对象在热路径开销不可接受，可改为编译期 feature + 静态分发（代价是运行时不可替换）[待验证]；② `wb_render` 与 `wb_save` 不依赖 `wb_sim` 实现；**删除旧草案的 `wb_render → wb_save` 箭头**；③ `wb_script` **保留名、不创建**（I-01 B adopted，C-lite/D deferred；`R0-DEC-03`），仅保留 `wb_api` 端口与依赖约束——若未来重访通过，仍只依赖 `wb_core + wb_api`（D-09）；④ `wb_core` 零领域依赖。**CI 规则 `C-03/CRATE-15`（v0.2）**：`cargo tree -p wb_sim` 出现 `bevy`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 之一即 FAIL；`cargo tree -p wb_render` 出现 `wb_sim`/`wb_save` 即 FAIL；**`wb_script` 当前不得出现在任何 crate 的依赖（保留名门禁，`〔R0:C-04/GATE-02〕`/`GATE-13`）**；若未来创建，`cargo tree -p wb_script` 出现 `wb_sim`/`wb_world`/`wb_data` 即 FAIL。')
# §2.3 note append
rep('每引入一个第三方 crate 必须在 17 章与本章决策记录写明替代方案、许可证、MSRV 与理由【依据: X-SF §1.2、SF-11、SF-12、SF-19；X-RA §1.2】。',
    '每引入一个第三方 crate 必须在 17 章与本章决策记录写明替代方案、许可证、MSRV 与理由【依据: X-SF §1.2、SF-11、SF-12、SF-19；X-RA §1.2】。**I-02 B0**：行为权重/效用曲线/参数表（`weights.ron`/`RuleDef` 扩展）归 `wb_data`，运行时由纯 Rust 确定性函数求值，不引入推理框架/新 crate（`R0-DEC-12`；`〔R0:C-03/CRATE-03〕`）。')

# ---------- §3.1 ----------
rep('⑤ 模拟只需 9 个固定阶段，调度器价值低。',
    '⑤ 模拟只需 8 个固定阶段（+ `Publish` I/O 子步，`〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`），调度器价值低。')
rep('② 存档要求按段/按列/冷热分页的字节布局（R0 C-03/SAVE-*），',
    '② 存档要求按段/按列/冷热分页的字节布局（`〔R0:C-03/SAVE-00〕`–`〔R0:C-03/SAVE-22〕`），')

# ---------- §3.2 ----------
rep('// wb_core（契约草案；ID/句柄/坐标/排序键语义以 R0 C-03/ID-01..06 为准）',
    '// wb_core（契约草案；ID/句柄/坐标/排序键语义以 〔R0:C-03/ID-01〕–〔R0:C-03/ID-06〕 为准）')
rep('// 域 ID 强类型包装（各域独立高水位，见 R0 C-03/ID-02；13 个高水位入段 6）',
    '// 域 ID 强类型包装（各域独立高水位，见 〔R0:C-03/ID-02〕；13 个高水位入段 6）')
rep('pub struct Cell { pub x: u16, pub y: u16, pub layer: u8 } // R0 C-03/ID-05；2048² 内 u16 足够',
    'pub struct Cell { pub x: u16, pub y: u16, pub layer: u8 } // 〔R0:C-03/ID-05〕；2048² 内 u16 足够')
rep('// 稳定全序排序键（所有裁决/事件/哈希使用；R0 C-03/ID-04）',
    '// 稳定全序排序键（所有裁决/事件/哈希使用；〔R0:C-03/ID-04〕）')
rep('**双轨句柄**（R-SA §2.1；R0 C-03/ID-01、ID-03）：',
    '**双轨句柄**（R-SA §2.1；`〔R0:C-03/ID-01〕`、`〔R0:C-03/ID-03〕`）：')

# ---------- §3.3 ----------
rep('`need: Vec<[u16; 5]>`（Q12 0..=4096：饥饿/体力/健康/安全/社交；`safety` 派生不存，C-10，owner 06 定义字段、02 登记）',
    '`need: Vec<[u16; 4]>`（Q12 0..=4096：`hunger/energy/health/social` 四维；`safety` 派生不存，C-10，owner 06 定义字段、02 登记；05/06 为准）')
rep('- **稀有旁表**：`SideTable<MythState>`（05）、`SideTable<BeliefStore>`（05/09）、`SideTable<Wound>`（06）、`SideTable<Inventory>`（07）、`SideTable<Pregnancy>`（06）；迭代按槽位升序。',
    '- **稀有旁表**：`SideTable<MythState>`（05）、`SideTable<BeliefStore>`（05/09）、`SideTable<Wound>`（06）、`SideTable<Inventory>`（07）、`SideTable<Pregnancy>`（06）；06 稀疏扩展组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState` 同以旁表挂载（owner 06，登记见 §3.6 行 73–75）；迭代按槽位升序。')
rep('冷 = `LifeArchive`/个人史（分页 `Vec<Box<[Page]>>`，整页入档，段 7/12/14，13 §6.5）。',
    '冷 = `LifeArchive`/`CompactArchive`/`CreatureArchive`/个人史（分页 `Vec<Box<[Page]>>`，整页入档，段 7/12/14，13 §6.5）。')
rep('只允许 `set_*` 唯一写入口置脏（R0 C-01/INV-05）', '只允许 `set_*` 唯一写入口置脏（`〔R0:C-01/INV-05〕`）')
rep('**禁止**"原槽位 SoA + 到期桶下标列表"（R0 C-02/FREQ 错峰规则）。',
    '**禁止**"原槽位 SoA + 到期桶下标列表"（`〔R0:C-02/FREQ〕` 错峰规则）。')
rep('在阶段 6 末或阶段 8 统一应用（`SYS-0054 DEFERRED`）；',
    '在阶段 6 末或阶段 8 统一应用（`〔R0:C-02/SYS-0054〕` `DEFERRED`）；')

# ---------- §3.4 ----------
rep('唯一权威为 R0 C-01（`C-01/K-01..K-07`、`H-01..H-12`、`INV-01..INV-08`）；02/04/08/12/13/19 只引用行号。要点复述：',
    '唯一权威为 R0 C-01（`〔R0:C-01/K-01〕`–`〔R0:C-01/K-07〕`、`〔R0:C-01/H-01〕`–`〔R0:C-01/H-12〕`、`〔R0:C-01/INV-01〕`–`〔R0:C-01/INV-08〕`）；02/04/08/12/13/19 只引用行号。要点复述：')
rep('模拟模式 `Loaded/Settled/Periphery/Background` 入段 10 `chunks_state`，R0 C-03/SAVE-10）。',
    '模拟模式 `SimMode`（`Loaded/Settled/Periphery/Background` 或 `Active/Integrated{last_tick}`，全项目统一写法以 03/13 为准，建议 R0 主写法）入段 10 `chunks_state`，`〔R0:C-03/SAVE-10〕`）。')
rep('入档稀疏/RLE，R0 C-01/W-01）；`ElemChunk`（32×32 块懒分配，4 B/格，`wb_world::elem`，R0 C-01/W-02）；`TerritoryChunk`（5 B/格仅聚落块，`settlement_owner` 入档、`dist` 派生不入档，R0 C-01/W-03）；`Burns` 稀疏表（与 `state.fire==1` 一一对应，C-01/W-04）；`HeatSources` 稀疏表（C-01/W-05）。',
    '入档稀疏/RLE，`〔R0:C-01/W-01〕`）；`ElemChunk`（32×32 块懒分配，4 B/格，`wb_world::elem`，`〔R0:C-01/W-02〕`）；`TerritoryChunk`（5 B/格仅聚落块，`settlement_owner` 入档、`dist` 派生不入档，`〔R0:C-01/W-03〕`）；`Burns` 稀疏表（与 `state.fire==1` 一一对应，`〔R0:C-01/W-04〕`）；`HeatSources` 稀疏表（`〔R0:C-01/W-05〕`）。')
rep('`edit_log`/撤销历史由 03/12 的 `History` 页管理（R0 C-03/SAVE-18 18D）；生成参数 `gen_version` 等入 `WorldHeader`（03）。',
    '`edit_log`/撤销历史由 03/12 的 `History` 页管理（`〔R0:C-03/SAVE-18〕` 18D）；生成参数 `gen_version` 等入 `WorldHeader`（03）。')
rep('（PB §3.1，【推算】/【设计冻结】）；**不得把 16 B/格写成"地形总内存"**。',
    '（`〔R0:C-04/MEM-01〕`–`〔R0:C-04/MEM-04〕`；PB §3.1，【推算】/【设计冻结】）；**不得把 16 B/格写成"地形总内存"**。')

# ---------- §3.5 ----------
rep('''pub enum Location {                    // owner 07；统一 Location::Consumed（C-14），无 BuildId::CONSUMED
    Cell(Cell, Layer),                 // 地面/水中等格位
    Person(PersonId),                  // 手中/背负
    Site(BuildId),                     // 仓库、工地、住宅等设施容器
    Vessel(VesselId),                  // 船舱
    Ground(PileId),                    // 地面货堆
    Consumed,                          // 已被吃掉/加工/损毁：只进不出，进入守恒右端
}''',
'''pub enum Location {                    // owner 07；统一 Location::Consumed（C-14），无 BuildId::CONSUMED
    Cell(Cell, Layer),                 // 地面/水中等格位
    Person(PersonId),                  // 手中/背负
    Site(BuildId),                     // 仓库、工地、住宅等设施容器
    Vessel(VesselId),                  // 船舱
    Ground(PileId),                    // 地面货堆
    Container(ItemId),                 // 〔R0:C-03/TYPE-23〕容器内（≤2 层，禁循环引用）
    Consumed,                          // 已被吃掉/加工/损毁：只进不出，进入守恒右端
}''')
rep('// 唯一写入点：custody::transfer(&mut World, t) -> Receipt（Receipt 为 wb_api 纯类型，R0 C-03/TYPE-06）',
    '// 唯一写入点：custody::transfer(&mut World, t) -> Receipt（保管回执见 07 §1.2；≠ wb_api 命令回执 Receipt，〔R0:C-03/TYPE-06〕）')
rep('`ops` 去重窗口化入档（C-23；段 11 `jobs_ops`，R0 C-03/SAVE-11）；`Reservation`/`Item`/`Job`/`RecipeDef`/`BlueprintDef`/`Stockpile` 字段由 07 定义，02 只在类型登记簿登记；`Receipt{accepted, blocked, wake}` 中 `Wake::Path` 对接 09。',
    '`ops` 去重窗口化入档（C-23；段 11 `jobs_ops`：在途 `op` 区间＋最近 `W=4096` 条已结算 `Receipt`，硬顶 65536，按 `op` 升序，`〔R0:C-03/SAVE-11〕`；`R0-DEC-08`）；`Reservation`/`Item`/`Job`/`RecipeDef`/`BlueprintDef`/`Stockpile` 字段由 07 定义，02 只在类型登记簿登记。**两个同名 `Receipt` 须区分**：① `wb_api::Receipt`（`〔R0:C-03/TYPE-06〕`，命令回执 `Applied/Refused/Duplicate/Undone`）；② 保管回执（owner 07 §1.2，`Receipt{op, lot, accepted, blocked, wake}`），其中 `Wake` 由 **07** 定义（X-04 裁决：07/09 已会签，09 只约定 `Wake::Path(Cell)` 触发）。')

# ---------- §3.6 rules ----------
rep('② `wb_api` 纯类型的字段以 R0 C-03/TYPE-01..22 为唯一真源，每格字段以 R0 C-01 为唯一真源，`SystemId` 以 R0 C-02 为唯一真源；',
    '② `wb_api` 纯类型的字段以 `〔R0:C-03/TYPE-01〕`–`〔R0:C-03/TYPE-22〕` 与 v0.2 补登记 `〔R0:C-03/TYPE-23〕`–`〔R0:C-03/TYPE-34〕` 为唯一真源，每格字段以 R0 C-01 为唯一真源，`SystemId` 以 R0 C-02 为唯一真源；')
# wrap R0 refs inside registry rows: R0 C-xx/... and SAVE-xx -> bracket via targeted patterns
s = re.sub(r'\| R0 C-02/STAGE；SAVE-05 \|', '| 〔R0:C-02/STAGE〕；〔R0:C-03/SAVE-05〕 |', s)
# wrap all "R0 C-03/ID-NN", "R0 C-03/TYPE-...", "R0 C-01/...", "R0 C-02/...", "R0 C-03/SAVE-.." occurrences in table cells & prose later via global mapping
# row 23 Ledger
rep('| 23 | `Ledger` | 04 | C-15；04 章 | 11 项物种账本 | 14 / 事实 | ✓ | R0 v0.1 |',
    '| 23 | `Ledger` | 04 | C-15；04 章（04 为准） | **13 列**物种账本（`opening/births/released/immigrated/closing/harvested/predated/starved/aged/environment/culled/accident/emigrated`；BL-C-15 并集后 13 列） | 14 / 事实 | ✓ | R0 v0.1（R1 对齐 13 列） |')
# row 24 roster
rep('| 24 | `Roster` | 06 | 本章 §3.3；SAVE-07 | 热列 SoA + 冷页 `LifeArchive` | 7 | ✓ | R0 v0.1 |',
    '| 24 | `Roster` | 06 | 本章 §3.3；〔R0:C-03/SAVE-07〕 | 热列 SoA（`need:[u16;4]`）+ 冷页 `LifeArchive`；旁表见行 73–75 | 7 | ✓ | R0 v0.1 |')
rep('| 25 | `Fauna` | 05 | 本章 §3.5.1；SAVE-07 | 与 `Roster` 同构 SoA；`MythState` 旁表 | 7 | ✓ | R0 v0.1 |',
    '| 25 | `Fauna` | 05 | 本章 §3.5.1；〔R0:C-03/SAVE-07〕 | 与 `Roster` 同构 SoA；`MythState` 旁表 | 7 | ✓ | R0 v0.1 |')
rep('| 29 | `Location` / `Item` / `Transfer` | 07 | 本章 §3.5；C-14 | 统一 `Location::Consumed`；`custody::transfer` 唯一写入口 | 9 | ✓ | R0 v0.1 |',
    '| 29 | `Location`（含 `Consumed`/`Container(ItemId)`）/ `Item` / `Transfer` | 07 | 本章 §3.5；C-14；〔R0:C-03/TYPE-23〕 | 统一 `Location::Consumed`；`Container` ≤2 层；`custody::transfer` 唯一写入口 | 9 | ✓ | R0 v0.1 / v0.2 |')
rep('| 30 | `Receipt` | `wb_api` / 07 | R0 C-03/TYPE-06 | `Applied/Refused/Duplicate/Undone` | 11（ops 窗口） | 间接 | R0 v0.1 |',
    '| 30 | `Receipt`（`wb_api` 命令回执） | `wb_api` / 07 | 〔R0:C-03/TYPE-06〕 | `Applied/Refused/Duplicate/Undone`；**≠ 07 保管回执**（见行 62） | 11（ops 窗口） | 间接 | R0 v0.1 |')
rep('| 31 | `Reservation` | 07 | 07 章 | Item/Cell/Slot/Tool/Pile + Destination + TTL | 9 | ✓ | R0 v0.1 |',
    '| 31 | `Reservation` | 07 | 07 章；〔R0:C-03/TYPE-31〕 | Item/Cell/Slot/Tool/Pile/Destination；`RESERVE_TTL=400`，16 tick 巡检，`(owner, job_id)` 对称释放 | 9 | ✓ | R0 v0.1 / v0.2 |')
rep('| 32 | `Job` / `JobStep` | 07 | 07 章；SAVE-11 | 状态机 `phase/pre_reqs/parent/attempts` | 11 | ✓ | R0 v0.1 |',
    '| 32 | `Job` / `JobStep` | 07 | 07 章；〔R0:C-03/SAVE-11〕；〔R0:C-03/TYPE-31〕 | 状态机 `phase/pre_reqs/parent/attempts`；`JobStep` 8 变体 | 11 | ✓ | R0 v0.1 / v0.2 |')
rep('| 33 | `BlueprintDef` / `RecipeDef` / `Stockpile` | 07 | 07 章 | 数据驱动建筑/配方/仓储 | 11 / 16B | ✓ | R0 v0.1 |',
    '| 33 | `BlueprintDef` / `RecipeDef` / `Stockpile` / `AcceptFilter` / `WorkOrderDef` | 07 | 07 章；〔R0:C-03/TYPE-27〕–〔R0:C-03/TYPE-30〕 | 建造蓝图/配方（`Consume` 组合、整数进度、副产物、`spoil_ticks`）/仓储过滤/数据化工单 | 定义不入档；实例 11 / 16B | ✓ | R0 v0.1 / v0.2 |')
rep('| 34 | `Vessel` / `BuildSite` / `MaterialLedger` | 07 | 07 章 | 船、工地、物料账 | 15 / 11 | ✓ | R0 v0.1 |',
    '| 34 | `Vessel` / `BuildSite` / `MaterialLedger` / `ToolItem` / `EquipSlot` / `ItemTrack` | 07 | 07 章；〔R0:C-03/TYPE-24〕–〔R0:C-03/TYPE-26〕 | 船、工地、物料账；工具别名/装备槽；物品双轨 `{Bulk, Entity}` | 15 / 11 / 7 / 9 | ✓ | R0 v0.1 / v0.2 |')
rep('| 18 | `TerritoryChunk`/`TerritoryField` | 08（存储 03） | R0 C-01/W-03 | `settlement_owner:u32` 入档；`dist` 派生不落盘 | 18B | 仅 `settlement_owner` | R0 v0.1 |',
    '| 18 | `TerritoryChunk`/`TerritoryField`/`ProminenceCell` | 08（存储 03） | 〔R0:C-01/W-03〕；〔R0:C-03/TYPE-34〕 | `settlement_owner:u32` 入档；`dist` 派生不落盘；`ProminenceCell` 稀疏可选（M12+） | 18B | 仅 `settlement_owner` | R0 v0.1 / v0.2 |')
rep('| 42 | `FrameDelta`/`ChunkDelta`/`EntityDelta` | `wb_api` / 10 | R0 C-03/TYPE-01 | `epoch/seq/prev_seq/dirty_chunks/entity_changes/fx` | 否 | 否 | R0 v0.1 |',
    '| 42 | `FrameDelta`/`ChunkDelta`/`EntityDelta` | `wb_api` / 10 | 〔R0:C-03/TYPE-01〕；〔R0:C-03/TYPE-33〕 | `epoch/seq/prev_seq/dirty_chunks/entity_changes/fx`；只含脏 ID | 否 | 否 | R0 v0.1 / v0.2 |')
rep('| 43 | `Change` | 10 / 12 | 本章 §4.5 | 语义标签 `Upsert/Remove/Terrain/Owner/…`，承载于 delta | 否 | 否 | R1 |',
    '| 43 | `Change` | 10 / 12 | 〔R0:C-03/TYPE-32〕 | 视图差量语义标签 `{Upsert, Remove, Terrain, Owner, …}`，属 `FrameDelta` 负载 | 否 | 否 | R0 v0.2 |')
rep('| 51 | `PassGrid`/`Reach`/`Wake`/`BlockedReason`/`RouteCache`/`FlowKey`/`PathRequest` | 09 | 09 章 | 寻路与空间索引；`Reach::Unknown≠No` | 不存档（路径缓存可选） | 否 | R0 v0.1 |',
    '| 51 | `PassGrid`/`Reach`/`BlockedReason`/`RouteCache`/`FlowKey`/`PathRequest` | 09 | 09 章 | 寻路与空间索引；`Reach::Unknown≠No`；**`Wake` 拆出（owner 07，见行 63）** | 不存档（路径缓存可选） | 否 | R0 v0.1 / R1 |')
rep('| 61 | `ModelArtifact`/`BehaviorParams`（可选，I-02 探索） | 05 / 13 | 待裁决 | 仅在采纳 I-02 方案 C 时登记；权重不入档本体 | 否 | 否 | 待定 |',
    '| 61 | `weights.ron`/`RuleDef` 权重扩展（I-02 B0） | `wb_data` | 20 章；`〔R0:C-03/CRATE-03〕`；`R0-DEC-12` | 行为权重/效用曲线/参数表作为**数据机制**（离线调参→可读 RON 表→纯 Rust 确定性求值＋可解释理由）；无新 crate；`ModelArtifact` 不采纳（B1/C deferred、D rejected） | 定义不入档 | 否（`data_hash`/`content_hash` 覆盖） | R0 v0.2 |\n'
    '| 62 | `Receipt`（保管回执，07 §1.2） | 07 | 07 §1.2 | `{op, lot, accepted, blocked, wake}`；**≠ `wb_api::Receipt`（行 30）**；`Wake` 归 07 | 11（ops 窗口） | 间接 | R1 |\n'
    '| 63 | `Wake` | **07**（07/09 已会签；X-04） | 07 §1.2；09 约定 `Wake::Path(Cell)` 触发 | 寻路唤醒原因；09 只读约定，不定义枚举 | 否 | 否 | R1 |\n'
    '| 64 | `Persona` / `SkillSet` / `RelGraph` | 06 | 06 章；稀疏旁表 | 人格/技能/有向关系网；`SideTable` 挂载；有界 | 7/8/12 | ✓ | R1（R0 v0.2 要求 02 补登记） |\n'
    '| 65 | `MoodState` / `MemorySlots` | 06 | 06 章；稀疏旁表 | 情绪/心情；短期 8 槽/长期 8 槽；`MOOD` 周期 8（〔R0:C-02/SYS-0093〕） | 7/12 | ✓ | R1 |\n'
    '| 66 | `HealthState` | 06 | 06 章（08 须引 06 §3.3，X-08） | `{ parts: [PartHealth; 4], conditions, wounds }`；伤害入口与 08 战争共用 | 7 | ✓ | R1 |\n'
    '| 67 | `LifeArchive` / `CompactArchive` / `CreatureArchive` | 06 | 06 章；冷页 | 个人史/冷档案分页；整页入档 | 7/14 | 事实部分 | R1 |\n'
    '| 68 | `SimMode` | 02 / 03 / 13 | 〔R0:C-03/SAVE-10〕 | 块模拟模式 `Loaded/Settled/Periphery/Background`（或 `Active/Integrated{last_tick}`；全项目唯一写法以 03/13 统一为准，建议 R0 主写法） | 10 | ✓（模式/`last_tick`） | R0 v0.2 |\n'
    '| 69 | `GroupAgent` | 待主进程裁决（06 自建；建议 06） | 06 章；L2 统计群体 | 计数+质心+组成+成员 ID 列表（可展开）；默认档 20,000 统计群体；归属待裁（X-18，见开放问题 O-02-06） | 7/12 | 视字段 | 待裁决 |\n'
    '| 70 | `ScheduledOp` | 21 / 12 | 〔R0:C-03/SAVE-16〕（16C） | 时间轮到期项随 16C 入档；读档按 `due_tick % 4096` 重建（`〔R0:C-02/WHEEL-01〕`） | 16C | ✓ | R0 v0.2 |')

# ---------- §4.1 ----------
s = re.sub(r'\| (C-02/STAGE-0\d|C-02/STAGE-IO) \|$', lambda m: '| 〔R0:%s〕 |' % m.group(1), s, flags=re.M)
rep('时间基准（R0 C-02/STAGE；DR-05）：', '时间基准（`〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`；DR-05）：')
rep('与 12 章编号对齐【依据: R-SA §1.3 SA-06；R0 C-02/STAGE-01..08、STAGE-IO】。',
    '与 12 章编号对齐【依据: R-SA §1.3 SA-06；`〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`、`〔R0:C-02/STAGE-IO〕`】。')
rep('**阶段边界规则**（R0 C-02/STAGE 注）：', '**阶段边界规则**（R0 C-02/STAGE 注，`〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`）：')
rep('**阶段预算（P95，1024² 默认档）不在本章复写**：见 13 §1.4、`PERF_BUDGET.md` §3.3 与 R0 C-04 `BUD-*` 键。',
    '**阶段预算（P95，1024² 默认档）不在本章复写**：见 13 §1.4、`PERF_BUDGET.md` §3.3 与 `〔R0:C-04/STG-1〕`…`〔R0:C-04/STG-PUB〕`、`〔R0:C-04/BUD-CMD〕` 等 `BUD-*` 键（合计见 `〔R0:C-04/STG-SUM〕`；预算为验收目标/降级阈值，逻辑调度用固定工作量，`R0-DEC-13`）。')

# ---------- §4.2 ----------
rep('| 脚本/钩子（不另起线程） | `wb_script`（可选）/ `wb_api::HookHost` | 在模拟线程的决策边界/事件/任务完成钩子点同步调用（fuel 限额），只读 `Observation`→白名单 `Intent`/`Command` | 不进每 tick 热路径；不改世界、不持实体引用；I-01 当前不建 crate（数据 DSL 为主） | C-04；D-09；I-01 裁决 |',
    '| 脚本/钩子（不另起线程） | `wb_api::HookHost` 端口预留（`wb_script` 保留名、不创建，`R0-DEC-03`） | 当前无脚本运行时；端口预留只读 `Observation`→白名单 `Intent`/`Command`；若未来重访通过，才在模拟线程决策边界/事件/任务完成钩子点同步调用（fuel 限额） | 不进每 tick 热路径；不改世界、不持实体引用；当前恒为 0 调用（`〔R0:C-04/GATE-13〕`） | C-04；D-09；I-01 裁决；`R0-DEC-03` |')

# ---------- §4.3 ----------
rep('**时间轮**：延迟工作（工单超时、冷却、消息过期、重试、生长事件、自动存档）统一进按到期 tick 分桶的时间轮（桶数取 2 的幂，默认 4096，超出窗口进 `BTreeMap<u64, Vec<TimedCmd>>`），每 tick 阶段 1 弹出并按 `(due, seq)` 排序保证确定顺序；**自动存档必须排进固定游戏时间的时间轮**，禁止按墙钟/帧率触发【依据: R-SA §1.3；专题 05 笔记（vol-03 建议 4096 桶）[专题初稿·待复核]】。',
    '**时间轮**（`〔R0:C-02/WHEEL-01〕`，v0.2 冻结）：固定 `WHEEL_BUCKETS = 4096`（1 桶＝1 tick，覆盖 4096 tick＝10.24 游戏年；超出窗口进溢出表 `BTreeMap<u64, Vec<ScheduledOp>>`），在阶段 1 `Command` 的 `pop_due` 取出（`〔R0:C-02/STAGE-01〕`），桶内按 `(due_tick, category, serial)` 全序；延迟工作（工单超时、冷却、消息过期、重试、生长事件、自动存档 `AUTO_SAVE`）统一入轮；读档后由段 16C 的 `ScheduledOp` 按 `due_tick % 4096` 重建（`〔R0:C-03/SAVE-16〕`）；**自动存档必须排进固定游戏时间的时间轮**，禁止按墙钟/帧率触发（`R0-DEC-11`）。')

# ---------- §4.4 ----------
rep('- 周期与相位是 `(SystemId, tick)` 的纯函数；注册表唯一来源为 `wb_data/frequencies.ron`（R0 C-02/FREQ），加载后编译为 `FREQ_TABLE`；`due(spec, tick, entity, seed)` 为纯函数（实现见 R0 C-02/FREQ）；**禁止**在代码里散落 `if tick % 8 == 0`。',
    '- 周期与相位是 `(SystemId, tick)` 的纯函数；注册表唯一来源为 `wb_data/freq.ron`（`〔R0:C-02/FREQ〕`），加载后编译为 `FREQ_TABLE`；`due(spec, tick, entity, seed)` 为纯函数（实现见 `〔R0:C-02/FREQ〕`）；**禁止**在代码里散落 `if tick % 8 == 0`。')
rep('- **必守周期**（任何章不得写更短/更长而不改 R0 C-02）：',
    '- **必守周期**（任何章不得写更短/更长而不改 R0 C-02；逐系统行号见 §5.4；`〔R0:C-02/SYS-008B〕` `WIND`=8、`〔R0:C-02/SYS-008C〕` `IGNITE`=40、`〔R0:C-02/SYS-008F〕` `RUMOR`=10、`〔R0:C-02/SYS-0091〕` `DOOM`=40、`〔R0:C-02/SYS-0092〕` `RELATION`=40、`〔R0:C-02/SYS-0093〕` `MOOD`=8、`〔R0:C-02/SYS-0094〕` `REPRO`=40）：')

# ---------- §4.5 ----------
rep('// wb_api 纯类型（字段语义以 R0 C-03/TYPE-15、16 为准）', '// wb_api 纯类型（字段语义以 〔R0:C-03/TYPE-15〕、〔R0:C-03/TYPE-16〕 为准）')
rep('**来源（玩家/Mod/叙事/联机）由 `Issuer` 承载**（R0 TYPE-15；任务卡旧写法 `CommandKind{Player,Mod,Narrative,Net}` 已由 R0 统一为 `Issuer`，见开放问题 O-02-03）。玩家神力与地形笔刷走同一命令对象 `PowerOp`（R0 TYPE-04），',
    '**来源（本地/玩家/Mod/叙事/回放）由 `Issuer` 承载**（`〔R0:C-03/TYPE-15〕`；任务卡旧写法 `CommandKind{Player,Mod,Narrative,Net}` 已由 R0 v0.2 明确由 `Issuer` 承载，12 章扩展动作类 `CommandKind` 归 12 章）。玩家神力与地形笔刷走同一命令对象 `PowerOp`（`〔R0:C-03/TYPE-04〕`），')
rep('`FrameDelta`（R0 TYPE-01）只含脏 ID：`dirty_chunks: Vec<ChunkDelta>`、`entity_changes: Vec<EntityDelta>`、`fx: Vec<FxEvent>`；`prev_seq != applied` 触发完整快照；完整快照只在首帧、读档、换世界时发送。差量载荷的语义分类 `Change::{Upsert, Remove, Terrain, Owner, …}` 由 10/12 定义（承载于 `ChunkDelta`/`EntityDelta` 内，owner 10；见 O-02-04）。',
    '`FrameDelta`（`〔R0:C-03/TYPE-01〕`）只含脏 ID：`dirty_chunks: Vec<ChunkDelta>`、`entity_changes: Vec<EntityDelta>`、`fx: Vec<FxEvent>`；`prev_seq != applied` 触发完整快照；完整快照只在首帧、读档、换世界时发送。差量载荷的语义分类 `Change::{Upsert, Remove, Terrain, Owner, …}` 由 10/12 定义（`〔R0:C-03/TYPE-32〕`，承载于 `ChunkDelta`/`EntityDelta`（`〔R0:C-03/TYPE-33〕`）内，owner 10）。')
rep('`epoch() -> u64`（R0 TYPE-02）；不暴露 `&mut World`；可返回当前档位裁剪视图。`WorldView` 只读分页查询（`tile`、`entity`、`in_rect`/`in_radius` 按稳定 ID 升序、`settlement_summary`、`visible_chunks`），禁止返回内部容器引用或 `&mut`（R0 TYPE-03）。',
    '`epoch() -> u64`（`〔R0:C-03/TYPE-02〕`）；不暴露 `&mut World`；可返回当前档位裁剪视图。`WorldView` 只读分页查询（`tile`、`entity`、`in_rect`/`in_radius` 按稳定 ID 升序、`settlement_summary`、`visible_chunks`），禁止返回内部容器引用或 `&mut`（`〔R0:C-03/TYPE-03〕`）。')
rep('`StateHash` 每 50 tick 或批次后校验（R0 SYS-0086）。', '`StateHash` 每 50 tick 或批次后校验（`〔R0:C-02/SYS-0086〕`）。')

# ---------- §5.1 ----------
rep('【依据: BL-C-02；R-SA §1.4；R0 C-02/HASH-01】。', '【依据: BL-C-02；R-SA §1.4；`〔R0:C-02/HASH-01〕`】。')

# ---------- §5.2 ----------
rep('// wb_core::rng（唯一派生入口；全部整数；见 R0 C-02/HASH-01）', '// wb_core::rng（唯一派生入口；全部整数；见 〔R0:C-02/HASH-01〕）')
rep('**删除"各系统 salt 计数器入档"**（C-09；R0 段 5 已并入 `world_seed`）。',
    '**删除"各系统 salt 计数器入档"**（C-09；`〔R0:C-03/SAVE-05〕` 段 5 只存 `world_seed`）。')
rep('- **硬规则**（R0 C-02/HASH-01）：', '- **硬规则**（`〔R0:C-02/HASH-01〕`）：')
rep('哈希覆盖范围由字段注册 `#[hashed]` 注解决定（R0 TYPE-17）；', '哈希覆盖范围由字段注册 `#[hashed]` 注解决定（`〔R0:C-03/TYPE-17〕`）；')

# ---------- §5.3 ----------
rep('但整档 `file_hash` 覆盖（R0 C-03/SAVE-FOOTER）。', '但整档 `file_hash` 覆盖（`〔R0:C-03/SAVE-FOOTER〕`）。')

# ---------- §5.4 ----------
rep('### 5.4 `SystemId` 总表（`wb_core::sys`，owner 02；数值以 R0 C-02/SYS-* 为唯一真源）',
    '### 5.4 `SystemId` 总表（`wb_core::sys`，owner 02；数值以 R0 v0.2 C-02/SYS-* 为唯一真源，共 74 行）')
rep('预算键 `BUD-*` 见 R0 C-04；`period` 为默认周期，实际以 `frequencies.ron` 为准。',
    '预算键 `BUD-*` 见 `〔R0:C-04/BUD-CMD〕` 等（R0 C-04）；`period` 为默认周期，实际以 `freq.ron` 为准；**v0.2 新增 10 行（`SYS-008B..0094`）**，旧十进制 1–30 编号作废（`R0-DEC-07`）。')
# wrap R0 行 column in SystemId table
s = re.sub(r'\| (C-02/SYS-[0-9A-F]{4}) \|', lambda m: '| 〔R0:%s〕 |' % m.group(1), s)
rep('| `SCRIPT` | 0x0004 | 〔R0:C-02/SYS-0004〕 | 1/4/6 决策边界 | 事件驱动 | 23/20 |',
    '| `SCRIPT` | 0x0004 | 〔R0:C-02/SYS-0004〕 | 1/4/6 决策边界（**保留未启用**） | 事件驱动 | 23/20 |')
rep('| `COMBAT` | 0x0052 | 〔R0:C-02/SYS-0052〕 | 6 Move | 1 | 05/06 |',
    '| `COMBAT` | 0x0052 | 〔R0:C-02/SYS-0052〕 | 6 Move（旧 `BATTLE` 阶段 6 部分） | 1 | 05/06 |')
rep('| `WAR` | 0x006B | 〔R0:C-02/SYS-006B〕 | 7 Cycle | 40 / IdMod（战斗在阶段 6） | 08 |',
    '| `WAR` | 0x006B | 〔R0:C-02/SYS-006B〕 | 7 Cycle（旧 `BATTLE` 阶段 7 部分） | 40 / IdMod（战斗在阶段 6 `COMBAT`） | 08 |')
rep('| `FAITH` | 0x006E | 〔R0:C-02/SYS-006E〕 | 7 Cycle | 40 / IdMod | 21 |',
    '| `FAITH` | 0x006E | 〔R0:C-02/SYS-006E〕 | 7 Cycle（信仰结算 owner=21） | 40 / IdMod(faith_id) | 21 |')
rep('| `MOD(id)` | 0x8000–0xFFFF | 〔R0:C-02/SYS-8000〕 | 由 Mod 声明 | 由 `frequencies.ron` overlay 登记 | 23 |',
    '| `WIND` | 0x008B | 〔R0:C-02/SYS-008B〕 | 2 Environment（2a） | 8 / Hash | 04/21 |\n'
    '| `IGNITE` | 0x008C | 〔R0:C-02/SYS-008C〕 | 7 Cycle（事件/季节） | 40 / IdMod(household_id) | 06 |\n'
    '| `SPAWN` | 0x008D | 〔R0:C-02/SYS-008D〕 | 6 Move（经 `DeferredOps`） | 事件驱动 | 05/07/21 |\n'
    '| `PATH_TIE` | 0x008E | 〔R0:C-02/SYS-008E〕 | 4 Planning | 1 | 09 |\n'
    '| `RUMOR` | 0x008F | 〔R0:C-02/SYS-008F〕 | 7 Cycle | 10 / Hash | 05/08 |\n'
    '| `CONTENT_GEN` | 0x0090 | 〔R0:C-02/SYS-0090〕 | 非 tick（内容/变体生成期） | 一次/事件驱动 | 20/03 |\n'
    '| `DOOM` | 0x0091 | 〔R0:C-02/SYS-0091〕 | 7 Cycle | 40 / IdMod(faith_id 或 realm_id) | 21 |\n'
    '| `RELATION` | 0x0092 | 〔R0:C-02/SYS-0092〕 | 7 Cycle | 40 / IdMod(person_id 或 household_id) | 06/16 |\n'
    '| `MOOD` | 0x0093 | 〔R0:C-02/SYS-0093〕 | 7 Cycle | 8 / IdMod(person_id) | 06 |\n'
    '| `REPRO` | 0x0094 | 〔R0:C-02/SYS-0094〕 | 7 Cycle | 40 / IdMod(household_id) | 06 |\n'
    '| `MOD(id)` | 0x8000–0xFFFF | 〔R0:C-02/SYS-8000〕 | 由 Mod 声明 | 由 `freq.ron` overlay 登记 | 23 |')
rep('**保留区**（R0 C-02）：`0x0005–0x000F`、`0x001A–0x001F`、`0x0022–0x002F`、`0x0035–0x003F`、`0x0041–0x004F`、`0x0055–0x005F`、`0x0079–0x007F`、`0x008B–0x008F` 未分配，只能由主进程按变更流程分配，章节不得私自占用。`wb_core::sys` 单元测试断言编号唯一且落在合法区间。**说明**：`DECISIONS-BASELINE.md` §4.2 的旧 1–30 号表与 R0 C-02 的十六进制编号不一致，本章按 R0 执行（见开放问题 O-02-01）。',
    '**保留区**（R0 v0.2 C-02）：`0x0005–0x000F`、`0x001A–0x001F`、`0x0022–0x002F`、`0x0035–0x003F`、`0x0041–0x004F`、`0x0055–0x005F`、`0x0079–0x007F`、**`0x0095–0x009F`** 未分配（v0.2 已将 `0x008B–0x0091` 分配给 `WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM`，`0x0092–0x0094` 分配给 `RELATION/MOOD/REPRO`），只能由主进程按变更流程分配，章节不得私自占用。**总计 74 行**（核心 73 + Mod 区间 1），其中 v0.2 新增 10 行（`〔R0:C-02/SYS-008B〕`–`〔R0:C-02/SYS-0094〕`）。`wb_core::sys` 单元测试断言编号唯一且落在合法区间。**别名与作废**：`BATTLE` 不再存在（拆为 `COMBAT` 0x0052 + `WAR` 0x006B）；`WORLD_GEN`/`WorldGen`→`WORLDGEN`、`Fire`→`FIRE`、`Wind`→`WIND`、`Steer`→`STEER`、`Ignite`→`IGNITE`；DECISIONS-BASELINE §4.2 旧 1–30 十进制编号全部作废（`R0-DEC-07`、`〔R0:C-02/SYS-0001〕` 起；详见 R0 §2.2.1）。')

# ---------- §6.2 ----------
rep('### 6.2 只读视图与差量接口（`wb_api`，R0 C-03/TYPE-*）',
    '### 6.2 只读视图与差量接口（`wb_api`，`〔R0:C-03/TYPE-01〕`–`〔R0:C-03/TYPE-34〕`）')
s = re.sub(r'\| (TYPE-0[1-9]|TYPE-1[0-2]|TYPE-21) \|$', lambda m: '| 〔R0:C-03/%s〕 |' % m.group(1), s, flags=re.M)
rep('| 〔R0:C-03/TYPE-10〕/11/12 |', '| 〔R0:C-03/TYPE-10〕/〔R0:C-03/TYPE-11〕/〔R0:C-03/TYPE-12〕 |')
rep('| 〔R0:C-03/TYPE-04〕/05/07 |', '| 〔R0:C-03/TYPE-04〕/〔R0:C-03/TYPE-05〕/〔R0:C-03/TYPE-07〕 |')
rep('`Change::{Upsert, Remove, Terrain, Owner, …}` 作为差量载荷的语义标签（承载于 `ChunkDelta`/`EntityDelta`，owner 10/12；02 登记名称与语义边界）。',
    '`Change::{Upsert, Remove, Terrain, Owner, …}` 作为差量载荷的语义标签（`〔R0:C-03/TYPE-32〕`，承载于 `ChunkDelta`/`EntityDelta`（`〔R0:C-03/TYPE-33〕`），owner 10/12）。')

# ---------- §6.1 ----------
rep('（R0 C-03/CRATE-13）', '（`〔R0:C-03/CRATE-13〕`）')

# ---------- §7 ----------
rep('`wb_data` 负责 RON schema、继承/标签/变体编译、`validate()`、未读字段审计、`data_hash`、内容注册表、`frequencies.ron` 解析与原型库；允许依赖 `wb_core`、`wb_api`；不依赖 `wb_world`/`wb_sim`/`wb_render`，不得在加载期持世界（R0 C-03/CRATE-03）。',
    '`wb_data` 负责 RON schema、继承/标签/变体编译、`validate()`、未读字段审计、`data_hash`、内容注册表、`freq.ron` 解析与原型库；允许依赖 `wb_core`、`wb_api`；不依赖 `wb_world`/`wb_sim`/`wb_render`，不得在加载期持世界（`〔R0:C-03/CRATE-03〕`）。')
rep('5. **组合式效果/条件 DSL**：条件纯函数 + 权重数据 + 事务 Effect 回调 + 元数据注册四类扩展（C-04 五条硬约束；I-01 采纳方案 B 数据 DSL）；**脚本层当前不建 crate**（`wb_script` 仅保留接口与依赖约束，P3 可选 WASM/VM 仅离线评估；见 §8）。',
    '5. **组合式效果/条件 DSL**：条件纯函数 + 权重数据 + 事务 Effect 回调 + 元数据注册四类扩展（C-04 五条硬约束；I-01 采纳方案 B 数据 DSL）；**脚本层不建 crate**：`wb_script` 为**保留名、不创建**（仅 `wb_api` 端口预留；不公开 ABI；C-lite/D deferred；`R0-DEC-03`）。')
rep('6. **内容 ID 与版本**：内容 ID 字符串 + `data_hash`；命名空间与冲突策略、Mod pin 入段 17/19/20（R0 C-03/SAVE-17、19、20，23 章 owner）；`schema_version` 与迁移链；`source_hash`/`data_hash`/`rule_hash` 分离（R0 SAVE-03、SAVE-04）。',
    '6. **内容 ID 与版本**：内容 ID 字符串 + `data_hash`；命名空间与冲突策略、Mod pin 入段 17/19/20（`〔R0:C-03/SAVE-17〕`、`〔R0:C-03/SAVE-19〕`、`〔R0:C-03/SAVE-20〕`，23 章 owner）；`schema_version` 与迁移链；`source_hash`/`data_hash`/`rule_hash` 分离（`〔R0:C-03/SAVE-03〕`、`〔R0:C-03/SAVE-04〕`）。')
rep('let data_hash = hash_content_state(&db);        // 含影响模拟的字段值、Mod 最终 overlay、frequencies.ron、gen_version 参数',
    'let data_hash = hash_content_state(&db);        // 含影响模拟的字段值、Mod 最终 overlay、freq.ron、gen_version 参数')
rep('- `data_hash: [u8;32]` = 内容最终态哈希（含影响模拟的字段值、Mod 最终 overlay、`frequencies.ron`、`gen_version` 参数；**不只文件名**）；`rule_hash` = 规则/构建哈希；`content_hash` 由 `wb_mod` 产出；三者入段 3/4（R0 C-03/SAVE-03、SAVE-04）并在读档前比对（`rule_hash`/`data_hash` 不一致按 12 章迁移/拒绝规则处理）。',
    '- `data_hash: [u8;32]` = 内容最终态哈希（含影响模拟的字段值、Mod 最终 overlay、`freq.ron`、`gen_version` 参数；**不只文件名**）；`rule_hash` = 规则/构建哈希；`content_hash` 由 `wb_mod` 产出；三者入段 3/4（`〔R0:C-03/SAVE-03〕`、`〔R0:C-03/SAVE-04〕`）并在读档前比对（`rule_hash`/`data_hash` 不一致按 12 章迁移/拒绝规则处理）。')
rep('绝不静默应用到运行中的世界【依据: 原草案 §7；R-MM §5.2.4；I-03 探索 `[待复核]`】。',
    '绝不静默应用到运行中的世界【依据: 原草案 §7；R-MM §5.2.4；I-03 裁决 B 分阶段 adopted（`R0-DEC-04`）：P0/P1 采纳、P2 后置、P3 后置，`wb_data` 名称冻结】。')

# ---------- §8.2 ADR ----------
rep('| 8 | Mod 沙箱 = 数据 overlay 五阶段 + 行为 DSL + 可选 WASM（P3）；Lua 非首选；脚本五条硬约束；I-01 当前不建 `wb_script` | 已采纳（非 MUST） | 数据 DSL 无法表达玩家自定义 AI 时重访 | I-01；C-04；D-09；R-MM §3 |',
    '| 8 | Mod 沙箱 = 数据 overlay 五阶段 + 行为 DSL + 可选 WASM（P3）；Lua 非首选；脚本五条硬约束；`wb_script` **保留名、不创建**（I-01 B adopted，C-lite/D deferred） | 已采纳（非 MUST；`R0-DEC-03`） | 数据 DSL 无法表达玩家自定义 AI 时按 I-01 verdict 重访条件评估 | I-01；C-04；D-09；R-MM §3；`〔R0:C-03/CRATE-06〕` |')
rep('| 10 | Bevy 版本策略：未动工锁 `=0.20.1`；已按 0.18 动工锁 `=0.18.1` 并锁生态；`Cargo.lock` 入库、升级独立 PR | 待主进程确认（两案并写） | Bevy 新稳定版发布；`bevy_ui` API 与 11 §8.3 不一致 | C-24；D-03；BL-C-24；X-RA §1.3 |',
    '| 10 | Bevy 版本策略：**默认冻结 `=0.20.1`**；仅当已有按 0.18 动工代码或 0.20.1 阻塞时精确锁 `=0.18.1` 并锁生态；`Cargo.lock` 入库、升级独立 PR | 已采纳（`R0-DEC-02`；`〔R0:C-03/BEVY-01〕`） | Bevy 新稳定版发布；`bevy_ui` API 与 11 §8.3 不一致；0.20.1 阻塞 | C-24；D-03；BL-C-24；X-RA §1.3 |')
rep('| 17 | 路径请求调度与发布式只读副本（1 ms/tick 目标、固定工作量完成条件） | 已采纳（细节归 09/13） | GAP-P17 预算冲突裁决 | D-06；R-SA §4.9；SA-09 |',
    '| 17 | 路径请求调度与发布式只读副本（固定工作量完成条件；PathQueue 1.0 ms/tick 为峰值上限/硬守卫、常规 0.20–0.40 ms 摊销、规划峰值 0.80＝0.30+0.50） | 已采纳（`R0-DEC-09`；细节归 09/13） | M13 实测复核（`path_ms_p95`、阶段 4 P95） | D-06；R-SA §4.9；SA-09；`〔R0:C-04/STG-4P〕` |')

# ---------- §9.1 ----------
rep('''  "crates/wb_sim", "crates/wb_save", "crates/wb_script", "crates/wb_mod", "crates/wb_render",
  "crates/wb_net", "crates/wb_narrative", "crates/wb_app", "crates/wb_headless",
]''',
'''  "crates/wb_sim", "crates/wb_save", "crates/wb_mod", "crates/wb_render",
  "crates/wb_net", "crates/wb_narrative", "crates/wb_app", "crates/wb_headless",
]
# 13 active crate（CRATE-01..05、07..14）；wb_script 为保留名、不创建（不在 members 内）''')
rep('# 视图层（仅 wb_render / wb_app）：bevy = "=0.20.1" 或 "=0.18.1"，features 以 cargo add 结果为准 [待验证]',
    '# 视图层（仅 wb_render / wb_app）：bevy = "=0.20.1"（〔R0:C-03/BEVY-01〕；触发条件 =0.18.1），features 以 cargo add 结果为准 [待验证]')

# ---------- §9.2 ----------
rep('| 依赖门禁 | `cargo tree -p wb_sim`、`cargo tree -p wb_script`、`cargo tree -p wb_render`（规则 C-03/CRATE-15） |',
    '| 依赖门禁 | `cargo tree -p wb_sim`、`cargo tree -p wb_render`、`cargo tree --workspace`（确认全仓无 `wb_script`；规则 C-03/CRATE-15，`〔R0:C-04/GATE-02〕`） |')

# ---------- §9.3 ----------
rep('CI 顺序：`fmt → clippy -D warnings → cargo tree 门禁 → test（含 size_of 断言、类型登记簿唯一性脚本、validate 内容校验、f32 白名单扫描）→ replay（1 vs 8 线程）→ bench 冒烟 → 截图回归（10/25 就绪后）→ verify-notes`。附加脚本门禁：① `wb_world` 的 `size_of::<TerrainBase>() == 16` 与偏移断言（03 定义、02 引用）；② `wb_core::sys` 编号唯一/区间断言；③ 类型登记簿无第二定义；④ `rg` 扫描 `f32::sin|f32::cos|f32::powf|f64::` 在 `wb_sim`/`wb_world`/`wb_path` 为 0；⑤ `clippy::disallowed_methods` 禁 `HashMap::iter`/`HashSet::iter`；⑥ 所有工作区 crate `forbid(unsafe_code)`；⑦ 内容 `validate()` + 未读字段审计测试。',
    'CI 顺序：`fmt → clippy -D warnings → cargo tree 门禁 → test（含 size_of 断言、类型登记簿唯一性脚本、validate 内容校验、f32 白名单扫描）→ replay（1 vs 8 线程）→ bench 冒烟 → 截图回归（10/25 就绪后）→ verify-notes`。附加脚本门禁：① `wb_world` 的 `size_of::<TerrainBase>() == 16` 与偏移断言（03 定义、02 引用；`〔R0:C-04/GATE-01〕`）；② `wb_core::sys` 编号唯一/区间/74 行断言（含 `SYS-008B..0094`）；③ 类型登记簿无第二定义；④ `rg` 扫描 `f32::sin|f32::cos|f32::powf|f64::` 在 `wb_sim`/`wb_world`/`wb_path` 为 0（`〔R0:C-04/GATE-14〕`）；⑤ `clippy::disallowed_methods` 禁 `HashMap::iter`/`HashSet::iter`；⑥ 所有工作区 crate `forbid(unsafe_code)`；⑦ 内容 `validate()` + 未读字段审计测试；⑧ 保留名门禁：`cargo tree --workspace` 与 `rg wb_script` 在 Cargo.toml/源码依赖处为 0，核心每 tick 循环脚本调用计数 == 0（`〔R0:C-04/GATE-13〕`）；⑨ `freq.ron` ↔ `SystemId` 一致性（`〔R0:C-02/SYNC〕` 规则：`sys` 存在、阶段 1..=8、`period` 允许表、`budget` 指向 `BUD-*`、`(sys,variant)` 唯一）。')

# ---------- §10 ----------
rep('| CONTRACTS-R0 v0.1 | C-01 每格字段；C-02 阶段/SystemId/分频/随机；C-03 crate/`wb_api` 类型/ID/存档段 | §2.1–2.2、§3.6、§4.1、§5.4、§6.2 | 冻结契约（唯一接口真源） |',
    '| CONTRACTS-R0 v0.2（19:14 盘上终稿） | C-01 每格字段；C-02 8 阶段/74 行 SystemId/`freq.ron`/`WHEEL-01` 4096；C-03 13 active+1 reserved crate/`TYPE-01..34`/ID/段 0–22/`BEVY-01`/`ENV-01`；C-04 常规/峰值两列预算/GATE；`R0-DEC-01..13` | 全章（§2.1–2.2、§3.4、§3.6、§4.1、§4.3–4.5、§5.1–5.4、§6.2、§9） | 冻结契约（唯一权威；`R0-DEC-01`） |')
rep('| `DECISIONS-BASELINE.md`（BL-C-01/02/06/07/24） | 各冲突的逐条裁决与执行要求；§4.2/§4.3 旧表与 R0 不一致处按 R0 | §1.2、§2.1、§3.4、§3.6、§4.3、§5.1 | 基线裁决（旧版表已标差异） |',
    '| `DECISIONS-BASELINE.md`（BL-C-01/02/06/07/24） | 各冲突的逐条裁决与执行要求；§4 已改为指向 R0 的索引（旧 1–30 编号/偏移作废，`R0-DEC-01`） | §1.2、§2.1、§3.4、§3.6、§4.3、§5.1 | 基线裁决（索引级） |')
rep('| `I-01` 裁决、`I-03` 探索、INBOX theme-13 | 数据 DSL 采纳、C-lite deferred；内容 API 方案（继承/标签/版本轴）待复核；严格默认 + `--mods.lax` | §2.1（`wb_script`）、§7.1、§7.2 | 裁决/探索记录 |',
    '| `I-01`/`I-02`/`I-03` 裁决（`R0-DEC-03/04/12`）、INBOX theme-13 | I-01 B adopted（`wb_script` 保留名不创建）；I-02 B0（`weights.ron` 数据机制、无新 crate）；I-03 B 分阶段（`wb_data` 不改名、P0/P1 采纳）；严格默认 + `--mods.lax` | §2.1、§2.3、§3.6、§7.1、§7.2 | 裁决 |')
rep('| 专题 04 冲突 1/2/3、§7（初稿） | ECS vs SoA 双方最强论据；Actor 适用边界；引擎无关核心；五条总原则 | §3.1、§8.1 | 专题初稿·待复核 |',
    '| 专题 04 冲突 1/2/3、§7（初稿） | ECS vs SoA 双方最强论据；Actor 适用边界；引擎无关核心；五条总原则 | §3.1、§8.1 | 专题初稿·待复核 |\n| `synthesis/qa/r2-early-review.md`（V-03/V-04、X-01/03/04/05/06/15、V-07、V-18） | 02 章 R2 早期审校 P0/P1 修订：`wb_script` 保留不建；SystemId 补 10 行；类型登记簿补 TYPE-23..34/06 组件；`Ledger` 13 列；`Wake`→07；两个 `Receipt`；`need` 4 列；`freq.ron`；8 阶段 | 全章（§1.2、§2.1–2.2、§3.3、§3.5、§3.6、§4.1、§5.4、§6.2、§9、§12、§13） | 审校报告 |')

# ---------- §11 decisions ----------
rep('| D-02-02 | 视图层用 Bevy 0.20.1（未动工）或精确锁 `=0.18.1`（已动工），`Cargo.lock` 入库，升级独立 PR + 截图回归 |',
    '| D-02-02 | 视图层用 Bevy 0.20.1（冻结 `=0.20.1`；仅已有按 0.18 动工代码或 0.20.1 阻塞时精确锁 `=0.18.1`），`Cargo.lock` 入库，升级独立 PR + 截图回归（`R0-DEC-02`；`〔R0:C-03/BEVY-01〕`） |')
rep('| D-02-07 | `wb_api` 为纯类型契约 crate（R0 C-03/TYPE-01..22）；扩展 crate 经 `wb_api` trait 注入 `wb_sim`；`wb_sim` 不依赖 `wb_script`/`wb_mod`/`wb_net`/`wb_narrative` |',
    '| D-02-07 | `wb_api` 为纯类型契约 crate（`〔R0:C-03/TYPE-01〕`–`〔R0:C-03/TYPE-34〕`）；扩展 crate 经 `wb_api` trait 注入 `wb_sim`；`wb_sim` 不依赖 `wb_mod`/`wb_net`/`wb_narrative`；`wb_script` 保留名不创建（`R0-DEC-03`） |')
rep('| D-02-08 | 命令源由 `Issuer::{Local, Player, Mod, Narrative, Replay}` 承载，`CommandKind` 只表负载种类；`Command` 是唯一世界写入口，按 `seq` 去重、按 `epoch` 作废 | 被否：任务卡旧写法把来源放进 `CommandKind{Player,Mod,Narrative,Net}`（与 R0 TYPE-15 冲突且无法表达 `Replay`/`Local` 区分） | 主进程修订 R0 TYPE-15 | R0 C-03/TYPE-15、16；R-MM §2.3 |',
    '| D-02-08 | 命令源由 `Issuer::{Local, Player, Mod, Narrative, Replay}` 承载，`CommandKind` 只表负载种类；`Command` 是唯一世界写入口，按 `seq` 去重、按 `epoch` 作废（R0 v0.2 TYPE-15 注已确认） | 被否：任务卡旧写法把来源放进 `CommandKind{Player,Mod,Narrative,Net}`（与 `〔R0:C-03/TYPE-15〕` 冲突且无法表达 `Replay`/`Local` 区分） | 主进程修订 R0 TYPE-15 | `〔R0:C-03/TYPE-15〕`、`〔R0:C-03/TYPE-16〕`；R-MM §2.3 |')
rep('| D-02-12 | 工具链与构建：Rust 1.100.1、edition 2024、`resolver = "3"`、全 crate `forbid(unsafe_code)`（计数分配器仅 dev harness 例外）、`target-cpu` 默认、release `lto=thin`+`codegen-units=1`+`panic=unwind`、核心 crate `overflow-checks=true` | 被否：发布 `panic=abort`（破坏 `catch_unwind` 故障注入测试，SF-20）；被否：`-C target-cpu=native`（跨机器不可复现）；被否：允许 `unsafe`（无法编译期保证） | 工具链升级；`overflow-checks` 基准影响 >2% | X-SF §10.1–10.2；SF-20；CLAUDE.md 实现纪律 |',
    '| D-02-12 | 工具链与构建：Rust 1.100.1、edition 2024、`resolver = "3"`、全 crate `forbid(unsafe_code)`（计数分配器仅 dev harness 例外）、`target-cpu` 默认、release `lto=thin`+`codegen-units=1`+`panic=unwind`、核心 crate `overflow-checks=true`（`〔R0:C-03/ENV-01〕`） | 被否：发布 `panic=abort`（破坏 `catch_unwind` 故障注入测试，SF-20）；被否：`-C target-cpu=native`（跨机器不可复现）；被否：允许 `unsafe`（无法编译期保证） | 工具链升级；`overflow-checks` 基准影响 >2% | X-SF §10.1–10.2；SF-20；CLAUDE.md 实现纪律 |\n| D-02-13 | R2 早期审校修订：`wb_script` 改保留名不创建（13 active+1 reserved）；SystemId 补 `SYS-008B..0094`（74 行）与保留区 `0x0095–0x009F`；类型登记簿补 `TYPE-23..34` 与 06 稀疏组件/`SimMode`/`GroupAgent`/`ScheduledOp`；`Ledger` 13 列；`Wake`→07；区分两个 `Receipt`；`need` 4 列；`freq.ron`；8 阶段+`Publish`；`〔R0:…〕` 引用补全；关闭已裁 open 项 | 被否：保留 v0.1 的 `wb_script` active/64 行 SystemId/`frequencies.ron`/`need[5]`（与 R0 v0.2 冲突，R2 判 P0/P1） | R0 升版或新增类型须回填登记簿 | `synthesis/qa/r2-early-review.md` V-03/V-04/X-01/03/04/05/06/15/V-07/V-18；R0 v0.2 |')

# ---------- §12 ----------
rep('| A-02-01 | crate 依赖方向与禁止依赖 | `T-02-01`：`cargo tree -p wb_sim`/`-p wb_script`/`-p wb_render` 断言（C-03/CRATE-15）；CI 脚本 | 命中禁用 crate 即 FAIL |',
    '| A-02-01 | crate 依赖方向与禁止依赖（13 active + 1 reserved） | `T-02-01`：`cargo tree -p wb_sim`/`-p wb_render`、`cargo tree --workspace` 断言全仓无 `wb_script`（`C-03/CRATE-15`、`〔R0:C-04/GATE-02〕`/`GATE-13`）；CI 脚本 | 命中禁用 crate 或出现 `wb_script` 即 FAIL |')
rep('| A-02-16 | 性能预算引用不复制 | `T-02-16`：本章不出现阶段预算数字；13/PB 数字变更无需改 02 | 文档检查 |',
    '| A-02-16 | 性能预算引用不复制 | `T-02-16`：本章不出现阶段预算数字；13/PB 数字变更无需改 02 | 文档检查 |\n| A-02-17 | `SystemId` 总表 74 行与保留区 | `T-02-17`：`wb_core::sys` 含 `SYS-008B..0094` 十行、保留区 `0x0095–0x009F`、`SCRIPT` 保留未启用；`freq.ron` 一致性（`〔R0:C-02/SYNC〕`） | 与 R0 C-02 逐行一致 |\n| A-02-18 | 类型登记簿补登记与 `Ledger`/`Receipt`/`need` 口径 | `T-02-18`：R2 脚本核对登记簿含 `TYPE-23..34`、`Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState/SimMode/GroupAgent`、`Wake` owner=07、两个 `Receipt` 区分、`need:[u16;4]`、`Ledger` 13 列 | 全部通过 |')
rep('`T-02-12`：grep 代码/文档无散落 `tick % N` 业务逻辑；`freq.ron` 与 R0 C-02/SYS 一致；相位分组存储布局断言',
    '`T-02-12`：grep 代码/文档无散落 `tick % N` 业务逻辑；`freq.ron` 与 R0 C-02/SYS 一致；相位分组存储布局断言')

# ---------- §13 rewrite ----------
start = s.index('## 13. 开放问题')
end = s.index('## 读完必须能回答')
new13 = '''## 13. 开放问题

**已关闭（由 R0 v0.2 / M 裁决，保留编号以便追溯）**：

| 原编号 | 事项 | 关闭依据 |
|---|---|---|
| O-02-01 | DECISIONS-BASELINE §4 与 R0 不一致 | 已关闭：R0 v0.2 为唯一权威，DECISIONS-BASELINE §4 改为索引（`R0-DEC-01`） |
| O-02-02 | Bevy 版本二选一 | 已关闭：默认 `=0.20.1`，触发条件 `=0.18.1`（`R0-DEC-02`、`〔R0:C-03/BEVY-01〕`）；`bevy_ui`/`bevy_text` API 由 10/11/25 在锁定版本实读核对 |
| O-02-03 | `CommandKind` vs `Issuer` | 已关闭：来源由 `Issuer` 承载（`〔R0:C-03/TYPE-15〕` v0.2 注；R2 复核） |
| O-02-04 | `Change` 与 `ChunkDelta`/`EntityDelta` | 已关闭：`Change` 为语义标签（`〔R0:C-03/TYPE-32〕`），`ChunkDelta`/`EntityDelta` 为差量编码单元（`〔R0:C-03/TYPE-33〕`），owner 10/12 |
| O-02-05 | `wb_ui` 是否独立 crate | 已关闭：`wb_ui` 非独立 crate，UI 归 `wb_render::ui`/`wb_app` 插件（`R0-DEC-10`） |
| O-02-06 | `wb_script` 定位 | 已关闭：保留名、不创建（`R0-DEC-03`；`〔R0:C-03/CRATE-06〕`） |
| O-02-09 | 时间轮桶数 | 已关闭：`WHEEL_BUCKETS = 4096` 冻结（`R0-DEC-11`；`〔R0:C-02/WHEEL-01〕`） |
| O-02-10 | GAP-P17 预算冲突 | 已关闭（P17）：规划峰值 0.80＝0.30+0.50、PathQueue 1.0 ms 为峰值上限/常规 0.20–0.40 摊销（`R0-DEC-09`）；GAP-P15 仍 `[待实测]`（见下表 O-02-04） |
| O-02-13 | `wb_data` 是否改名 `wb_content` | 已关闭：名称冻结 `wb_data`；I-03 B 分阶段（`R0-DEC-04`） |
| O-02-14 | I-02 是否进主线 | 已关闭：I-02 B0（`weights.ron` 数据机制、无新 crate；B1/C deferred、D rejected）（`R0-DEC-12`） |
| O-02-16 | SystemId 缺失项 | 已关闭：R0 v0.2 补登 `SYS-008B..0094`（`R0-DEC-07`） |

**仍开放**：

| 编号 | 问题 | 类型 | owner | 验证方式 |
|---|---|---|---|---|
| O-02-01 | `wb_render` 子 crate 拆分（只依赖 bevy 子 crate 或总门面）可行性 `[待验证]`（R-SA Q-04）；拆分失败并入 `wb_app`（`〔R0:C-03/BEVY-01〕` 触发条件） | [待验证] | 10 / 原型 | render-demo 实建时用 `cargo tree -p wb_render` 验证 |
| O-02-02 | render-demo 未出数（`results/` 空）：20k 精灵内置 `Sprite` 阈值、光照/阴影/UI/纹理内存、48 B 自研批次是否需要，全部 `[待实测]` | [待实测] | 渲染原型 owner | 跑 B1–B12，登记 EV-P17…P24（PB §5 GAP-P02；`〔R0:C-04/GATE-12〕`） |
| O-02-03 | `bevy` 0.20.1 feature 名与 `bevy_ui`/`bevy_text` API 需 `cargo add bevy@=0.20.1` 实读核对（版本已裁，仅 API 核对） | [待验证] | 10、11、25 | `cargo metadata` 核对；17 章保留未核对标记 |
| O-02-04 | GAP-P15：2b 元素层 0.50 ms、粗格气候重建 <2 ms、2048² 2b 1.50 ms 为 `[推算/待实测]`（`〔R0:C-04/STG-2B〕`、`〔R0:C-04/BUD-ENV-B〕`） | [待实测] | 19 / 04 / 13 | `wb_headless bench` 实测后按 R0 变更流程调数（不改行号） |
| O-02-05 | `overflow-checks=true` 对 release 基准的影响是否 <2% `[待验证]`；若 >2% 改用显式 `wrapping_*` 并记录 | [待验证] | 13 / 内核 | `wb_headless bench` 对比开关差异 |
| O-02-06 | `GroupAgent` owner 与 `expand()` 归属待主进程裁决（06 自建；默认档 20,000 统计群体；X-18）；02 登记簿已占位（§3.6 行 69） | [待裁决] 交接 | 主进程 / 06、08、12 | 主进程裁决后由 06/08 共引并回填登记簿 |
| O-02-07 | wasm32 目标（rayon 退化单线程、`wb_save` 内存接口）是否纳入 M 系列验收 `[待验证]` | [待验证] | 16 / 14 | 16 章里程碑定稿；wasm 回放冒烟 |
| O-02-08 | 待专题补：专题 04 完整版（当前初稿）、专题 11/12/14 落盘后回填锚点与复核 `[专题初稿·待复核]` 项 | [待专题] | R1.5 / 主进程 | 专题 done 后由 R1.5 子进程补引用 |
| O-02-09 | `SimMode` 写法统一（`Loaded/Settled/Periphery/Background` vs `Active/Integrated{last_tick}`）：R0 C-03/SAVE-10 允许两套，建议统一 R0 主写法，由 03/13 章定稿（X-09） | [待确认] | 03 / 13 | 03/13 统一引 `〔R0:C-03/SAVE-10〕` 并回填登记簿行 68 |

---

'''
s = s[:start] + new13 + s[end:]

# ---------- Q&A ----------
rep('- Bevy 版本怎么定？（答：未动工锁 `=0.20.1`，已按 0.18 动工锁 `=0.18.1` 并锁生态；`Cargo.lock` 入库；升级独立 PR + 截图回归。）',
    '- Bevy 版本怎么定？（答：默认冻结 `=0.20.1`；仅已有按 0.18 动工代码或 0.20.1 阻塞时精确锁 `=0.18.1` 并锁生态；`Cargo.lock` 入库；升级独立 PR + 截图回归；`〔R0:C-03/BEVY-01〕`。）')
rep('- `SystemId` 与类型登记簿在哪定义？（答：`SystemId` 全大写总表以 R0 C-02 为唯一真源、代码在 `wb_core::sys`；核心类型在 02 附录 A 登记，字段由 owner 章定义。）',
    '- `SystemId` 与类型登记簿在哪定义？（答：`SystemId` 全大写总表以 R0 v0.2 C-02 为唯一真源（74 行，含 `SYS-008B..0094`）、代码在 `wb_core::sys`；核心类型在 02 附录 A 登记（含 `TYPE-23..34` 与 06 稀疏组件），字段由 owner 章定义。）')
rep('- 哪些方案被否、什么条件下重访？（答：通用 ECS 当数据库、纯 wgpu 自研渲染、Godot/C#、每实体 Actor、后台线程写世界、默认全定点、`rand`/`bincode`/物理引擎进内核；触发条件见 §8.1 与各 ADR。）',
    '- 哪些方案被否、什么条件下重访？（答：通用 ECS 当数据库、纯 wgpu 自研渲染、Godot/C#、每实体 Actor、后台线程写世界、默认全定点、`rand`/`bincode`/物理引擎进内核；触发条件见 §8.1 与各 ADR。）\n- `wb_script` 现在建吗？哪些 crate 是 active？（答：不建——保留名、不创建，仅 `wb_api` 端口预留（`R0-DEC-03`）；13 个 active crate + 1 个保留名；无 `wb_engine`/`wb_replay`/`wb_testkit`，`wb_ui` 非独立 crate。）')

# ---------- global conversions ----------
s = s.replace('frequencies.ron', 'freq.ron')

tok_map = [
 ('R0 C-02/STAGE-01..08、STAGE-IO', '`〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`、`〔R0:C-02/STAGE-IO〕`'),
 ('R0 C-03/TYPE-01..22', '`〔R0:C-03/TYPE-01〕`–`〔R0:C-03/TYPE-22〕`'),
 ('R0 C-03/TYPE-15、16', '`〔R0:C-03/TYPE-15〕`、`〔R0:C-03/TYPE-16〕`'),
 ('R0 C-03/CRATE-01..14', '`〔R0:C-03/CRATE-01〕`–`〔R0:C-03/CRATE-14〕`'),
 ('R0 C-03/CRATE-*', '`〔R0:C-03/CRATE-01〕`–`〔R0:C-03/CRATE-14〕`'),
 ('R0 C-03/SAVE-*', '`〔R0:C-03/SAVE-00〕`–`〔R0:C-03/SAVE-22〕`'),
 ('R0 C-03/TYPE-*', '`〔R0:C-03/TYPE-01〕`–`〔R0:C-03/TYPE-34〕`'),
 ('R0 C-02/SYS-*', '`〔R0:C-02/SYS-0001〕`–`〔R0:C-02/SYS-8000〕`'),
 ('R0 C-01/H-01..H-12', '`〔R0:C-01/H-01〕`–`〔R0:C-01/H-12〕`'),
 ('R0 C-01/W-04、W-05', '`〔R0:C-01/W-04〕`、`〔R0:C-01/W-05〕`'),
 ('R0 C-01/D-01、D-03', '`〔R0:C-01/D-01〕`、`〔R0:C-01/D-03〕`'),
 ('R0 C-03/ID-01..06', '`〔R0:C-03/ID-01〕`–`〔R0:C-03/ID-06〕`'),
 ('R0 C-03/ID-01、ID-03', '`〔R0:C-03/ID-01〕`、`〔R0:C-03/ID-03〕`'),
 ('R0 C-03/TYPE-02、03、21', '`〔R0:C-03/TYPE-02〕`、`〔R0:C-03/TYPE-03〕`、`〔R0:C-03/TYPE-21〕`'),
 ('R0 C-03/TYPE-04、05、07', '`〔R0:C-03/TYPE-04〕`、`〔R0:C-03/TYPE-05〕`、`〔R0:C-03/TYPE-07〕`'),
 ('R0 C-03/TYPE-08..12', '`〔R0:C-03/TYPE-08〕`–`〔R0:C-03/TYPE-12〕`'),
 ('R0 C-03/TYPE-13、14', '`〔R0:C-03/TYPE-13〕`、`〔R0:C-03/TYPE-14〕`'),
 ('R0 C-03/TYPE-18、19、20', '`〔R0:C-03/TYPE-18〕`、`〔R0:C-03/TYPE-19〕`、`〔R0:C-03/TYPE-20〕`'),
 ('R0 C-03/SAVE-03、SAVE-04', '`〔R0:C-03/SAVE-03〕`、`〔R0:C-03/SAVE-04〕`'),
 ('R0 C-03/SAVE-17、19、20', '`〔R0:C-03/SAVE-17〕`、`〔R0:C-03/SAVE-19〕`、`〔R0:C-03/SAVE-20〕`'),
 ('R0 C-02/SYS-0054', '`〔R0:C-02/SYS-0054〕`'),
 ('R0 C-02/HASH-01', '`〔R0:C-02/HASH-01〕`'),
 ('R0 C-02/FREQ', '`〔R0:C-02/FREQ〕`'),
 ('R0 C-02/STAGE', '`〔R0:C-02/STAGE-01〕`'),
 ('R0 C-01/INV-05', '`〔R0:C-01/INV-05〕`'),
 ('R0 C-01/INV-02', '`〔R0:C-01/INV-02〕`'),
 ('R0 C-01/INV-01', '`〔R0:C-01/INV-01〕`'),
 ('R0 C-01/W-01', '`〔R0:C-01/W-01〕`'),
 ('R0 C-01/W-02', '`〔R0:C-01/W-02〕`'),
 ('R0 C-01/W-03', '`〔R0:C-01/W-03〕`'),
 ('R0 C-03/CRATE-08', '`〔R0:C-03/CRATE-08〕`'),
 ('R0 C-03/CRATE-11', '`〔R0:C-03/CRATE-11〕`'),
 ('R0 C-03/CRATE-12', '`〔R0:C-03/CRATE-12〕`'),
 ('R0 C-03/CRATE-13', '`〔R0:C-03/CRATE-13〕`'),
 ('R0 C-03/CRATE-03', '`〔R0:C-03/CRATE-03〕`'),
 ('R0 C-03/CRATE-06', '`〔R0:C-03/CRATE-06〕`'),
 ('R0 C-03/ID-02', '`〔R0:C-03/ID-02〕`'),
 ('R0 C-03/ID-05', '`〔R0:C-03/ID-05〕`'),
 ('R0 C-03/ID-04', '`〔R0:C-03/ID-04〕`'),
 ('R0 C-03/ID-03', '`〔R0:C-03/ID-03〕`'),
 ('R0 C-03/ID-01', '`〔R0:C-03/ID-01〕`'),
 ('R0 C-03/SAVE-10', '`〔R0:C-03/SAVE-10〕`'),
 ('R0 C-03/SAVE-18', '`〔R0:C-03/SAVE-18〕`'),
 ('R0 C-03/SAVE-11', '`〔R0:C-03/SAVE-11〕`'),
 ('R0 C-03/SAVE-FOOTER', '`〔R0:C-03/SAVE-FOOTER〕`'),
 ('R0 C-03/TYPE-06', '`〔R0:C-03/TYPE-06〕`'),
 ('R0 C-03/TYPE-15', '`〔R0:C-03/TYPE-15〕`'),
 ('R0 C-03/TYPE-16', '`〔R0:C-03/TYPE-16〕`'),
 ('R0 C-03/TYPE-01', '`〔R0:C-03/TYPE-01〕`'),
 ('R0 C-03/TYPE-17', '`〔R0:C-03/TYPE-17〕`'),
 ('R0 C-03/TYPE-22', '`〔R0:C-03/TYPE-22〕`'),
 ('R0 TYPE-01', '`〔R0:C-03/TYPE-01〕`'),
 ('R0 TYPE-02', '`〔R0:C-03/TYPE-02〕`'),
 ('R0 TYPE-03', '`〔R0:C-03/TYPE-03〕`'),
 ('R0 TYPE-04', '`〔R0:C-03/TYPE-04〕`'),
 ('R0 TYPE-15', '`〔R0:C-03/TYPE-15〕`'),
 ('R0 TYPE-17', '`〔R0:C-03/TYPE-17〕`'),
 ('R0 SYS-0086', '`〔R0:C-02/SYS-0086〕`'),
 ('R0 C-04 `BUD-*`', '`〔R0:C-04/BUD-CMD〕` 等 `BUD-*`'),
 ('R0 C-04', '`〔R0:C-04/STG-SUM〕`'),
 ('R0 C-03', '`〔R0:C-03/CRATE-01〕` 起'),
 ('R0 C-02', '`〔R0:C-02/STAGE-01〕` 起'),
 ('R0 C-01', '`〔R0:C-01/H-01〕` 起'),
]
for a, b in tok_map:
    s = s.replace(a, b)

# clean double-backtick artifacts like ``〔R0:...〕``
s = s.replace('``〔R0:', '`〔R0:').replace('〕``', '〕`')
# fix table cells where backticks around 〔R0 inside table are fine; but avoid `| 〔R0:...〕 |` inside backticks issues
s = s.replace('| `〔R0:', '| 〔R0:')

open(p, 'w', encoding='utf-8', newline='\n').write(s)
print('MISSING:', len(missing))
for m in missing:
    print(' -', m.encode('utf-8', 'replace').decode('utf-8'))
print('R0 bracket count:', s.count('〔R0:'))
