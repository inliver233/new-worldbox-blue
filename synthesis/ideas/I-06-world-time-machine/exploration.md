# I-06 探索报告：「世界时间机器」——可回溯回放、If-世界分支、观察者剪辑与世界 Remix

> - 议题：I-06（天马行空实验室）｜阶段：exploration｜日期：2026-12-17
> - 范围：在《新世界盒》既有的确定性内核、`wb_save` 存档、NWRP 回放、事件账本与编年史基础上，评估「时间机器」四类形态：A 回放观看＋时间轴 UI、B 从任意检查点分叉 If-世界沙盒分支、C 分支对比＋因果高亮＋编年史影片/相册导出、D 实时倒带（rewind buffer）；给出 ≥10 个具体概念、与蓝图 10/11/12/13/14/22/23/24/25/26 的接口与改动点、性能与存储成本模型、原型验证计划、开放问题与辩论题。
> - 本地锚点：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（下称 R0）、`synthesis/blueprint/SHARED_CONTEXT.md` §5–§14、`synthesis/CONFLICT_ADJUDICATION.md`（D-02/D-04/§F/M-08-2/M-08-4/M-08-5）、`从零开始的全新worldbox文档大全（也是最初的草案）/` 的 10/11/12/13/14/22/23/24/25/26 章（下称「草案 N 章」）、`synthesis/blueprint/prototype-results-save.md`（save-bench）、`synthesis/blueprint/evidence-ledger.md`（EV-P14/P15/P16/P17）、`prototype/net-loopback-bench/`。
> - 资料快照：`web_refs/idea-06/`（2026-12-17 经代理 `http://127.0.0.1:7892` 只读抓取；清单见同目录 `SOURCES.md`）：Wikipedia「Game replay」「Lockstep protocol」「Saved game」「Tool-assisted speedrun」「Braid」「Prince of Persia: The Sands of Time」「Detroit: Become Human」「Outer Wilds」「Return of the Obra Dinn」「Virtual photography」「Demo (gaming)」「Record and replay debugging」；Gaffer On Games《Deterministic Lockstep》（2014-11-29）；Dwarf Fortress Wiki「Legends」；rr-project.org。未运行任何被调研项目。
> - 证据口径：蓝图/原型锚点写 `文件:行号` 或行内编号；网页写 URL＋抓取日期（快照文件名）；推断与归纳分别标 `[推断]`/`[归纳]`，项目自述标 `[自述]`，未核验处标 `[待验证]`，成本模型数字标 `[推算]`/`[估算]`。全文采用《新世界盒》统一术语（逻辑刻 tick、命令 Command、回放、检查点、关键帧、快照、编年史、观察者投影、分叉/分支、世界哈希 `world_hash`、`StateHash`、epoch、`world_seed`）。

---

## 0. 结论速览（先给判断，后文给证据）

**一句话结论**：时间机器不是「从零造一个新系统」，而是把蓝图已经埋好的五块地基——确定性回放等式（草案 12 §10.1）、NWRP v1 回放格式（草案 12 §10.2）、`keyframe` 记录（草案 12 §10.2 `kind=6`）、不可变页编辑历史（草案 12 §9）、事件账本＋因果链＋观察者投影（草案 22 §1–§4）与 `HistoryEvent`/`ChronicleEntry` 索引——组装到**视图层/无头回放会话**上，再加**一条新的「分支存档」流程**。按 R0 v0.3.1 的现有编号，A/B 两条路线**不需要任何新 `SystemId`、新 crate、新存档段**；真正需要走 R0 变更的只有三件小事：NWRP 的视图轨记录类型（书签/镜头/章节）、分支元数据的落点（段 1 `meta` JSON 或新可选段）、以及 `KeyframeCadence`/`branch_base_hash` 的公开口径。

### 0.1 四条路线选项

| 路线 | 内容 | 玩法/产品价值 | 开发成本（人周，含测试/审校） | 对确定性与联机的影响 | 风险 | 建议 |
|---|---|---|---|---|---|---|
| **A 回放观看＋时间轴 UI** | 玩家可暂停/逐 tick/拖时间轴/跳关键帧/按编年史与事件跳转/高亮因果链；只读回放（NWRP），不产生新世界 | 高：把「看世界自己演化」变成可检索的体验；事件跳转已有接口（草案 11 §3.3:250-252），只差完整时间轴与回放会话 | 3–5 人周（时间轴控件 1.5、回放会话 1、索引/缩略图 1、测试 1） | 零侵入：回放运行在独立会话，命令来自日志；不写热存档、不进 `world_hash`；`Speed` 仅观众倍速（草案 12 §10.2） | 拖动时重算延迟、缩略图/索引的内存与磁盘；UI 线程被模拟拖慢 | **采纳（B0，第一优先）** |
| **B A＋If-世界分支** | 从任意检查点/关键帧（tick T）复制状态为新分支：新 `world_id`、新 epoch、保留原 `world_seed` 与 `rule_hash`/`data_hash`，原存档不动；可任意命名「如果…」 | 很高：玩家最想要的「重来一次但不回退主世界」；与「可点开查一生」「每个生物都有自己的理由」的世界观天然契合；也是内容创作者/主播的天然工具 | 在 A 之上 +4–7 人周（分支加载/保存 1.5、分支管理/命名/列表 1、对比 1.5、测试/确定性门禁 1.5） | 隔离良好：分支是新 `WorldId`，不与锁步房间混用；读档九步与 `world_hash` 复用；不需要新 `SystemId` | 磁盘膨胀（每分支 6–10 MiB@1024² 起）；「分支是否算作弊」需界定；`world_hash` 含 `world_id` 造成基准对比需专门口径 | **采纳（B1，推荐主线）** |
| **C B＋因果可视化/编年史剪辑/导出影片** | 分支对比镜（A/B 同刻 diff）；因果链聚光灯；「世界见证者」自动导览；编年史影片（PNG 帧序列/GIF/WebM＋字幕，可选 24 章 LLM 旁白与 25 章素材）；数据导出 JSON/CSV | 高传播性：玩家相册/短片/分享是沙盒游戏的免费增长引擎；世界史册可读性提升 | 在 B 之上 +5–9 人周（对比 1.5、见证者导演镜头 1.5、离线渲染导出 2、字幕/旁白接口 1、测试 2） | 导出在无头/独立会话；固定显示时钟、不读墙钟（草案 10:92/519）；不改变模拟 | `FxEvent` 不入档，回放时表现层一致性需另设计；内嵌视频编码器有许可/包体问题；LLM 旁白离线复现（24 §5） | **C-lite 采纳但延后（B 稳定后第二阶段）**；完整「交互式时间轴剪辑器」延后 |
| **D 实时倒带（实时回退当前世界）** | 在游玩中像《Braid》/《时之沙》一样按住倒带把世界本身回退若干秒后继续玩 | 动作/事故场景有直觉快感，但与本作「上帝视角慢节奏沙盒」主玩法不符 | 高：真 60 fps 实时回退需要每 tick 级状态缓冲或极密检查点；按 1024² 单步 2.32–4 ms 的重放成本无法在 16.6 ms 帧内完成任意回退 | 与「`tick` 不回退」（草案 12 §9:528）和锁步冲突；必须改成「分支」才自洽 | 成本极高、收益错位、破坏 tick 单调语义 | **驳回（作为实时倒带）；吸收为 A/B 下的「精彩回放/失败博物馆」轻量前滚**

### 0.2 五条关键判断

1. **回放观看（A）是低成本高确定性收益**：草案 12 已规定回放等式 `初始快照 + seed + rule_hash + data_hash + Command 日志 + ExternalInput`（草案 12 §10.1:549）、NWRP v1 记录格式（§10.2:565-585）、`keyframe` 记录（`kind=6`，§10.2:582）、回放校验命令（§10.1:552-560）；save-bench 已实测 10,000 tick 回放校验 0.476 ms/tick［原型实测·开发机］（`prototype-results-save.md:48-58`）。草案 11 §3.3 已有「事件跳转：时间轴跳到该 tick（暂停）＋高亮因果链上游」的文字（草案 11:250-252），A 路线是把这句话兑现成可用的时间轴面板。**建议把 A 的「暂停后事中回看最近剧情/事件跳转」纳入 P1 产品面，把完整时间轴拖动与关键帧纳入 P2/1.0 后的增强。**
2. **If-分支（B）是 I-06 的灵魂，而且实现上只需复用 `wb_save`**：分支 = 把 tick T 的快照用读档九步加载到**临时 `World`**（草案 12 §7.1），换 `world_id`、`epoch` 重置、把分支元数据写入段 1 可选 `meta` JSON，再走 `wb_save` 原子写管线落盘；原存档只读、绝不回写。**不要**把分支实现成「撤销」或「tick 回退」——草案 12 §9:528 明确「撤销是编辑历史，不是模拟历史；tick 不回退」。分支就是一份新存档 + 血统记录（`parent_world_id/parent_tick/parent_world_hash`）。
3. **分支保留原 `world_seed`，只换 `world_id`/`epoch`**：RNG 全部由 `derive_seed(world_seed, SystemId, entity, tick, salt)` 派生（R0 C-02/HASH-01:441-449）。保持种子与 tick 连续，才能让「如果那时没降下陨石」成为一个**受控反事实**（天气、AI 骰子、灾害抽签在相同 tick 仍相同，差异来自命令）；改种子会把实验变成「另一个世界」——作为「世界 Remix」的可选项可以，但不能是分支默认。种子命名空间因此不是「新种子」，而是「同一 `world_seed` 的新 `WorldId` 命名空间 + 新 epoch/seq 命令命名空间」。
4. **关键帧是「广播级存储」的瓶颈，必须区分「顺序观看/导出」与「随机拖动定位」**：save-bench 实测 1024²/20k 实体 RLE-only 整档 13.13 MiB（超 8 MiB 门禁，zstd 是必须项，推算压后约 6–8 MiB）、编码+哈希 62.26 ms、读档 51.90 ms；2048²/100k 为 53.36 MiB、325 ms/226 ms［原型实测·开发机］（`prototype-results-save.md:38-46`）。若每 1 世界年（400 tick）存一个全量关键帧，100 年 = 100 个 × 6–8 MiB ≈ 0.6–0.8 GiB@1024²，不可接受。因此路线 B 的默认策略应是：**回放本体只存「起始快照 + 命令日志 + 外部输入 + 稀疏检查点（全量每 10 年或每 1 年，可配）」，拖动定位时从最近关键帧用确定重放补齐（1024² 下 ≤400 tick ≈ 0.9–1.6 s，100 tick ≈ 0.2–0.4 s）；拖动过程用「关键帧缩略图/统计预览」保持 60 fps UI，松手后再精确落点**；近窗口（最近约 10 年）可用 delta 关键帧（脏块＋实体差量）把拖动延迟压到 <0.4 s。
5. **防作弊靠「可验证重放」而非信任分享码**：分享码/世界名片 = 可复现的最小配方（`seed/rule_hash/content_hash/generator_fp/build_hash/起始 tick`＋命令日志与外部输入的哈希＋终态 `world_hash`），任何接收者都能用 `wb_headless replay --verify --strict` 逐检查点复算；跨构建/跨平台/缺 Mod 则明确拒绝或降级为「不可验证」（草案 12 §7.5:454-461、§10.2:585；R0 GATE-15:759）。分支存档永不加入 P2 锁步房间（`WorldId`/`epoch` 门控，R0 C-03/NET-01:492-500）。

**推荐裁决方向**：**B 分阶段（B0 回放观看＋时间轴 → B1 分支沙盒 → B2 分支对比）为采纳主线；C-lite（因果高亮＋静帧/相册＋PNG 帧序列/短片导出，不做完整剪辑器、不内嵌视频编码器）为延后采纳；D 实时倒带驳回，D-lite 作为 B2/C 的附属小功能（最近 30 秒事件前滚的回放集锦）**。完整论据见 §1–§3，待辩论与原型验证。

---

## 1. 奇思妙想概念（15 个）

> 每个概念统一八栏：想法 / 为何酷 / 玩法或开发价值 / 最小可行实现（MVP）/ 依赖接口 / 成本 / 风险 / 可测试性。成本单位为工程师人周（含测试，不含美术量产）；编号 TM-01…TM-15 供辩论与裁决引用。

### TM-01 时间轴胶片带（Timeline Filmstrip Scrub）
- **想法**：世界底部出现一条可拖动的「胶片带」：上层是编年史/重要事件刻度，中层是题头标尺（年/季/日），下层是每隔固定间隔（如 100 tick）的缩略世界图（地块色块＋势力边界），拖动时预览、松手精确落点。
- **为何酷**：把「看历史」从翻文本变成「拖影像」；玩家能用手指/鼠标回看任何一年，像视频编辑器的 scrub。
- **玩法/开发价值**：回放 A 的主入口；与 11 章观察器「经历时间线」、22 章「世界史册」同一数据源；也是新人理解世界演化的最佳教学工具。
- **MVP**：`ReplaySession` 读 NWRP/存档→按 `TimelineIndex`（每 100 tick 一个桶，事件按 `(tick,event_id)` 排序）出刻度；拖动只改 `cursor_tick` 与显示「最近关键帧缩略图」；松手后从 `ReplayIndex` 找 ≤cursor 的最近 `KeyframeRef`，重放到精确 tick，完成通知与 `StateHash` 校验；UI 线程永不等待模拟（草案 11 §1.5 刷新节流、`BUD-VIEW` ≤1 ms，R0 C-04/BUD-VIEW:708）。
- **依赖接口**：NWRP v1（草案 12 §10.2）；`HistoryEvent`/`ChronicleEntry` 的 `by_tick`/`by_category` 索引（草案 22 §1.6、§3.5）；`ViewSource::snapshot`（R0 TYPE-02:530）；`KeyframeRef`（新增纯类型，见 §2.2）。
- **成本**：约 1.5–2.5 人周（控件＋缩略图缓存＋拖动状态机＋测试）。
- **风险**：精确落点延迟造成「拖了不跟手」；缩略图缓存的内存上限；`ColdFold` 后早期事件不可逐条查看（草案 22 §10.5:1181）。
- **可测试性**：高。断言「拖动到任意 tick 的最终画面/状态哈希 == `wb_headless replay --to tick` 的结果」「拖动过程 UI 帧时间 ≤1 ms（不含渲染）」「`cursor_tick` 永不写入存档/`world_hash`」。

### TM-02 关键帧书签与「跳年」导航
- **想法**：在时间轴上自动/手动钉「关键帧书签」：世界年刻度（每 400 tick）、编年史 `Permanent` 事件（建镇、改朝、大灾、末日、神迹）自动生成书签，玩家可再手动加星标；键盘 `[`/`]` 跳上/下一个书签。
- **为何酷**：让「跳跃历史」只需要一两个键；主播/QoL 玩家最爱的「跳过年份」。
- **玩法/开发价值**：把 22 章 `importance ≥ 40/70/85` 分档（草案 22 §5.1:590-599）直接变成导航刻度，提升编年史可读性。
- **MVP**：`Bookmark { id, tick, kind: Auto|User, label, event_id: Option<EventId>, camera: Option<CameraPose> }`；自动书签由 `ChronicleEntry` 中 `tier∈{Permanent, Important}` 生成（可从账本重建，不入哈希）；手动书签写回放侧车或 NWRP 的视图轨记录（见 §2.4）。
- **依赖接口**：`ChronicleEntry`（草案 22 §3.2:384-392）；`EventLog` 索引；NWRP 视图轨（新增，提议 kind=8）。
- **成本**：0.5–1 人周（自动书签抽取 + 跳转 + 书签序列化）。
- **风险**：书签与存档版本漂移（事件 id 稳定，可校验）；`ColdFold` 后书签指向的旧事件只有摘要，需回退显示摘要。
- **可测试性**：高。书签按 `(tick, event_id)` 全序稳定；重建后再生成逐条一致；跳转后 `world_hash` 与该 tick 校验点一致。

### TM-03 因果链聚光灯（Causal Chain Spotlight）
- **想法**：在时间轴或编年史点任一事件，地图/面板同时高亮：该事件的主因链（`cause_event_id` 上溯）、全部证据（`cause_ids`）、直接后果（`EventLog.children` 的 BFS）、参与人物/地点。镜头可依次沿链「走一遍」。
- **为何酷**：「饥荒 ← 歉收 ← 干旱」一条线在时间轴上发光，玩家第一次**看见**历史怎么长出来的；与「每个生物都有自己的理由」一脉相承。
- **玩法/开发价值**：22 章已有 `cause_tree`/`ancestors`/`consequences` 查询 API 设计（草案 22 §2.1:282-288）和 `QueryBudget` 上限 256；11 §3.3 要求「高亮因果链上游」。本概念只是把它们做成玩点。
- **MVP**：`cause_tree(log, root, max_depth=8, budget)`；视图层 `CausalHighlight { nodes: Vec<EventId>, edges: Vec<(EventId, EventId, kind)> }`，按 `EventCategory` 着色；镜头路径为书签序列（每个节点暂停 1–2 秒）。
- **依赖接口**：`HistoryEvent.cause_event_id`、payload 内 `cause_ids`、`ParentIndex`（草案 22 §2.1:254-268）；`ObserverView::cause_chain`（草案 22 §4.2:549）；`ObserverId::World/Spectator`。
- **成本**：1–1.5 人周（查询已有设计，主要是 UI 连线/着色/路径）。
- **风险**：**因果被误读为唯一因果**——`cause_event_id` 是主因，`cause_ids` 才是证据集；UI 必须显示「主因/其他证据」两种边，并允许「这只是记录的原因，不是唯一原因」的文案。查询预算耗尽需显示「已截断」。
- **可测试性**：高。`T-HS-04`（DAG/父存在/时间单调，草案 22:1211）；预算截断确定性；节点数 ≤256 时渲染布局稳定（按 `event_id` 排序）。

### TM-04 If-世界分支（Branch from Tick T：「如果…」沙盒）
- **想法**：任意时刻（关键帧/书签/当前暂停点）按「从这里分叉」，弹出命名框（默认「如果 {tick/年}：{上一个命令摘要} 没发生」）；确认后生成一个新世界存档，标题栏标「分支 · 如果…」，从 tick T 继续演化，**原世界完全不变**。玩家可在分支里重新降下陨石/不降陨石/换神力，然后一路快进看结局。
- **为何酷**：这是「世界时间机器」最有分量的功能：把「如果」变成**可以住进去的世界**。书名/视频标题素材：「我没有降下那颗陨石，结果他们自己打了一百年」。
- **玩法/开发价值**：自生成的重复可玩性；内容创作者可并行拍 3 条命运线；与 22 章编年史、21 章神力/灾害（`PowerOp` 命令化可回滚）天然搭配。
- **MVP**：① 定位 tick T 的「基准状态」：优先 `ReplayIndex` 精确 `KeyframeRef`，否则从最近关键帧重放到 T（`wb_headless`/`wb_app` 的 `ReplaySession` 已有能力）；② 通过 `wb_save` 把它序列化为临时 WBSV（`encode_snapshot(tick)`，R0 TYPE-18:546）；③ 以新 `WorldId` 打开：`world_id = new_random_u128()`（视图层生成，不入模拟随机）、`epoch = 0`、`seq = 0`、命令日志新开；`world_seed`、`rule_hash`、`data_hash`、`generator_fp` 原样保留；④ 分支元数据写段 1 `meta` JSON（`branch: { parent_world_id, parent_tick, parent_world_hash, label, created_tick_view_only }`）；⑤ 走 12 §6.4 原子写保存为独立文件 `saves/branches/<branch_id>.wbsv`；原文件不打开写。
- **依赖接口**：`wb_save::load/encode_snapshot`（R0 TYPE-18、SAVE-00..22）；`BatchHeader.world_id/epoch`（R0 TYPE-16:544）；`invalidate(Reschedule/…)`——新分支是全新会话，不需要 `invalidate`，但视图引擎切世界必须清插值/命令（草案 12 §5.3:277-287）；`Command::SwitchWorld`（草案 12 §5.3:259）。
- **成本**：2–3 人周（核心）+1–1.5 人周（分支列表/命名/删除/上限管理）+1 人周测试。
- **风险**：① 若从 `ColdFold` 后的快照分叉，分支继承折叠状态（不可逆，草案 22 §10.5:1183），「回到 50 年前逐条查账本」做不到；② 分支里再分叉形成树（见 §3.3 成本）；③ 分支出生在「当前世界」还是「新文件」需产品明确（建议默认独立文件，避免污染主存档的 3 代备份轮转）；④ 若玩家在分支里改名/改规则，需要走「世界 Remix」而非普通分支。
- **可测试性**：高（见 §4 原型 P1）：`branch.base_parts_hash == parent.parts_hash@T`；分支读档往返 `world_hash` 相等；两次从同一 T 分叉得到相同基线状态；原文件字节前后不变；分支命令日志可从 T 独立 `replay --verify`；`rule_hash/content_hash` 不变即可重放。

### TM-05 分支对照镜（A/B Diff：「如果」与「原本」并排看）
- **想法**：把两条分支（或分支 vs 母世界）对齐到同一 tick（或同一「分叉后经过的年数」），并排播放/对照：人口曲线、疆域涂色、编年史双列、关键事件差异；顶部给一行摘要：「分叉后 120 年：人口 412 → 287；王朝 3 → 2；首次分歧 tick=12,341（原：陨石落点）」。支持镜像同步镜头（同一相机位置/缩放）。
- **为何酷**：把反事实的差异变成**看得见的画面**；「分支对照镜」是可截图、可直播的强传播点。
- **玩法/开发价值**：让 If-分支不只是「另开一局」，而是一个真正的「对照组实验」；对开发/关卡/平衡设计师也是验证规则改动的利器。
- **MVP**：① 以 `fork_tick` 为 0 偏移对齐；② 快速路径：若两条线共享同一命令前缀，首个差异命令 tick 就是 `first_divergence` 的下界，用 `PartsHash` 在共同检查点（每 400 tick，命令驱动 `HashCadence`，R0 SYS-0086:253）比对定位首个不同部件；③ 摘要 diff：从 `EventLog`/编年史取 `[fork_tick, now]` 内的 `ChronicleEntry` 做集合差（按 `event_id`/`kind`/`text_key`），从 08 `Settlement/Realm` 与 06 名册统计取人口/领土/国库；④ 「沿因果链跳到两边的对应事件」。
- **依赖接口**：`StateHash`/`PartsHash`（R0 TYPE-17:545）；`HashCadence`；`EventLog` 冷/温/热分段；`WorldView::settlement_summary`（R0 TYPE-03:531）；`TerritoryChunk`/`owner`。
- **成本**：1.5–2.5 人周（对齐、定位、双列 UI、图表）。
- **风险**：① 两条线若从不同 tick 各自演化（非同源分叉），对齐语义要明确「同 tick 对齐」还是「同自 fork 年起对齐」；② 差异摘要只是「发生了什么不同」，不是「因为什么不同」——UI 措辞要写「差异」而非「因果」；③ 长区间冷账本的 `ColdFold` 让逐条事件 diff 不完整，只能比较折叠后的摘要与 `Permanent/Important` 条目。
- **可测试性**：高。构造：同一基准世界，父线在 T+10 加一条 `PowerOp`（如 `RaiseElev`/`WaterFlood` 或 `Spawn` 敌人），子线不加；断言 `first_divergence tick == T+10` 的下一可观测检查点、`PartHash` 指针指对部件（terrain/roster）、摘要数值与手工路径一致；两线同前缀时 diff 为空。

### TM-06 「世界见证者」模式（Witness Mode：自动导览与导演镜头）
- **想法**：一键进入（基于 11 章已有的 `H` 隐藏 UI，草案 11 §7.4:699-704）：系统沿编年史/故事卡（`StoryCard`，草案 22 §6）自动选重要事件，镜头自动推近/平移/环绕，事件发生时弹出极简字幕（`text_key+args` 模板，无 LLM 也能读）；玩家可随时接管或暂停。像纪录片镜头活在世界里。
- **为何酷**：把「看海」变成「看史诗」；不用操作，世界自己讲故事。
- **玩法/开发价值**：挂机/展示模式、标题画面背景、直播待机；同时是 22 章 `StoryCard`/`STORY_SIFT` 的最直观消费者。
- **MVP**：`DirectorScript = Vec<Shot>`，由 `ChronicleEntry`（`tier≥Important`）与 `StoryCard` 的 `cited_event_ids` 生成；每个 `Shot { from_tick, to_tick, camera: CameraPose, focus: TargetRef, caption: TextRef }`；镜头位置由 `place`/`actors` 的世界坐标 + 确定性偏移（`stream(seed, 视图域, event_id, tick, salt)` 或固定规则）计算；**视图层只读**；`Speed` 用 `ReplaySpeed`。
- **依赖接口**：`ObserverView`/`ChronicleEntry`（草案 22 §4）；`StoryCard`（草案 22 §6.3:685-741）；`CameraPose`（新增视图类型）；11 章图层/镜头/`H` 键；10 章像素相机。
- **成本**：1.5–2.5 人周（镜头规则、字幕、避免硬切产线）。
- **风险**：镜头乱晃/眩晕（需限制推拉速度与切换间隔，尊重「减少动态效果」，草案 11 §6.3:642）；大量 `StoryCard` 的挑选策略；叙事字幕只读模板，若接 LLM 旁白须走 24 章录制（默认 `--no-llm`）。
- **可测试性**：中高。`DirectorScript` 为纯函数（输入账本＋约束→输出镜头序列），同输入逐项相等；镜头轨迹不写入世界；截图回归受控（固定 `display_time`）。

### TM-07 编年史影片与相册导出（Chronicle Film / Photo Album）
- **想法**：把一段时间线导出为「影片」或「相册」：影片＝PNG 帧序列（可选附 WebM/GIF 封装）＋字幕轨道（来自编年史/故事卡/可选 24 章旁白）；相册＝在数据层选出的高光时刻静帧（带事件说明、年份、地图坐标），可拼成一页「世界编年史海报」。
- **为何酷**：玩家愿意把「我的世界 300 年史」发到社区；像素游戏的截图传播力极强。
- **玩法/开发价值**：免费 UGC 传播；与 10 章渲染（同快照+同相机+同 `display_time`→同帧，草案 10:92）和 25 章素材/特效（PF-08 导出 30 fps，草案 10:482）天然契合。
- **MVP**：无头渲染路径（`wb_app --film <script>` 或 `wb_headless` 调用离屏渲染）按固定 `display_time` 步进：每输出帧先推进到对应 `(tick, display_time)`，用固定的记录相机位姿渲染到离屏 RT，读回 RGBA 写 PNG 序列；字幕用 11 章字体子集化文本层叠加；`FilmScript` 是纯数据（`shots + subtitle_cues + fps + resolution`）。**不内嵌视频编码器**（避免许可/包体），可另提供「调外部 ffmpeg」的可选封装脚本或后续再议 WebM。
- **依赖接口**：`FxEvent`/`AnimEvent`（表现层；草案 10:644）；`FrameContract`；`display_time` 固定步进（草案 10:519）；`NarrativeRecord`（段 21，不入 `world_hash`，R0 SAVE-21:617）；`--no-llm` 默认走模板。
- **成本**：2–3 人周（离屏渲染驱动＋字幕层＋PNG 编码＋脚本格式；不含美术）。
- **风险**：① **表现层确定性**：`FxEvent` 不入档、不入哈希，回放重算时粒子/特效可能不一致；必须从状态与事件确定性重导，或把 `FxEvent` 作为独立「视图轨」录下（绝不进 `world_hash`）；② 帧编码耗时（见 §3.5）；③ 字幕多语言/字体许可（11 §6.2）；④ 影片里若使用 LLM 旁白，必须复用 24 章 `NarrativeLog` 录制，不可离线现调模型（复现性）。
- **可测试性**：高。固定种子的 300 帧短片两次导出逐像素一致（草案 10 的「同快照、同相机、同显示时钟 → 同帧」）；导出帧率/时长与脚本一致；导出不改变 `world_hash`；无头与有窗渲染在容差内一致（草案 14 §7.2:517-521）。

### TM-08 神力/战役高光集锦（Instant Replay / Highlight Reel）
- **想法**：自动或手动把「刚刚发生的精彩 15–30 秒」做成可回放片段：神力一击（陨石/洪水/雷暴）、大战/屠城/神迹发生前后各 10 秒；在游戏里一键「重播刚才」，并可加入「集锦」（多个片段按顺序输出为短片）。这是 D 路线（实时倒带）被驳回后的合理替身。
- **为何酷**：保留即时满足感，但不改世界、不回退 tick；玩家可以反复看自己「神之一手」。
- **玩法/开发价值**：直播/短视频时代的刚需；与 21 章神力、22 章 `HistoryEvent` 完美对齐；对「精彩回放」这种小型实时回退体验的天然实现方式是**输入回放 + 内存环形检查点**，而不是 60 fps 倒带。
- **MVP**：内存环形缓冲：最近 N 秒（默认 30 s = 300 tick）的 `Command` 日志＋每 50–100 tick 一个轻量检查点（或仅保留最近一次 `Keyframe`）；触发「重播」时从 30 s 前的检查点起在**独立回放会话**重放至当前；片段可存为独立的「迷你 NWRP」（`start_tick` 内部起始）或仅存命令切片 + 起始快照；「集锦」= 多个片段按 `FilmScript` 导出。
- **依赖接口**：NWRP `start_tick`（草案 12 §10.2:571）；`Command` 日志；关键帧（`kind=6`）；`PowerOp` 记录为命令（R0 TYPE-15:543）。
- **成本**：1–1.5 人周（环形缓冲＋重播会话切换；集锦导出复用 TM-07）。
- **风险**：环形缓冲占用（30 s 的命令日志很小，约几 KB–几十 KB；检查点 1 个 × 6–8 MiB 内存可接受，或复用已有关键帧）；重播时要切换到独立会话，UI 需明确「你正在看回放，不是世界倒退了」。
- **可测试性**：高。重播片段起止 tick 的 `StateHash` 与主会话一致；重播不影响主会话 `world_hash` 与命令队列；片段可被 `replay --verify` 验证。

### TM-09 失败博物馆（Museum of Failure：末日与灭绝时刻自动归档）
- **想法**：当世界级灾难/灭绝/末日发生（`DisasterNatural`、`DisasterBiotic`、`Extinction`、`DoomStart/DoomEnd`、`RealmFell` 等 `importance ≥85` 或 `Permanent` 事件），自动把事发前一段（如 1 年＝400 tick）到事发后的「世界墓碑」存为一个归档片段，并配自动条目：「第 287 年，灰烬王国在陨石与饥荒中灭绝，幸存 12 人」。玩家可翻看「这个存档里世界是怎么死的」。
- **为何酷**：把「失败」变成可收藏的叙事资产（《矮人要塞》的「失败即故事」精神）；每个存档都有独特墓志铭。
- **玩法/开发价值**：给「长跑崩坏」以意义；降低玩家对灭世的挫败感；与 22 章 `Permanent`/世界级事件、`ColdFold` 摘要同一体系。
- **MVP**：事件触发钩子（阶段 8 `CHRONICLE`/`EVENT` 后，视图/后台侧监听；或在自动存档点检查）→ 标记 `failure_marker`；保存调用现有「关键帧 + 命令切片」机制（或直接复制最近自动存档 + 后续一段 NWRP）；元数据只存视图侧索引文件；可关闭/限条数（如最多 20 条，超出淘汰最旧）。
- **依赖接口**：`ChronicleEntry.tier`、`EventCategory::DisasterNatural/DisasterBiotic/EcoSpecies/PoliticsRebel`（草案 22 §1.4:149-156）；`AUTO_SAVE` 400 tick 游戏时间时间轮（R0 SYS-0078:246）。
- **成本**：0.5–1 人周（复用 TM-02/TM-04 的切片与保存）。
- **风险**：默认开启会额外占磁盘（每片段约 1 个关键帧 + 少量命令，6–8 MiB 级）→ 默认**仅保留最近 3–5 个**或仅在「已启用录制」时开启；灭绝判定必须有确定性口径（用 `Extinction` 事件而非阈值猜测）。
- **可测试性**：中高。注入「末日/灭绝」场景看归档触发一次且只一次；归档文件可读档回放；归档元数据不进 `world_hash`。

### TM-10 世界名片与分享码（World Postcard & Share Code）
- **想法**：导出/导入一个短文本或二维码式的「世界名片」：`{seed, rule_hash, data_hash, generator_fp, build_hash, start_tick, content_tier, mods?}`＋可选「命令摘要哈希 / 起点快照哈希 / 终态 world_hash」；「分享我的世界」= 把种子与生成参数给对方，或把「从第 100 年开始的存档切片」作为附件；接收方一键生成/校验。
- **为何酷**：把「分享种子」升级为「分享一个可验证的时空坐标」；一个码就能让朋友走进你的世界某一刻。
- **玩法/开发价值**：社区传播/挑战赛（固定种子+「100 年内不降陨石能否建国」）；也是 B 分支和回放的天然传播单元。
- **MVP**：`ShareCode` 文本：`WBSH1.<base32(zstd(canonical_json))>`（短）；可选校验字段 `verification: { input_hash, end_world_hash }`；导入时先比对本地 `rule_hash/data_hash/build_hash`，不符则拒绝并提示（`content_mismatch_rejected`，R0 GATE-15:759）；`--verify` 用回放校验（需附命令日志或仅「种子分享」时不可验证，标注「原版世界，无验证」）。
- **依赖接口**：段 3 `rule_hash`、段 4 `data_hash`、段 1 `generator_fp`（R0 SAVE-01/03/04:597-600）；NWRP `ReplayHeader`（草案 12 §10.2:566-573）；`mods` pin（段 17）/`patches`（段 19）/`mod_data`（段 20）——分享包需带 `ModPin` 列表摘要。
- **成本**：0.5–1 人周（格式、编码、导入校验；不含服务器）。
- **风险**：无服务器无法阻止伪造「完成证明」；分享码若含 Mod/内容依赖需用户自行安装同版本 Mod；隐私（不含用户名/路径/时间戳等）；种子分享天然可复现（无需验证）。
- **可测试性**：高。编码→解码往返逐字节一致；跨 `data_hash` 导入被拒；带命令的分享码 `verify --strict` 通过/篡改命令后首个检查点失败。

### TM-11 联机协作回放标注（Co-Watch Notes）
- **想法**：把一份回放（NWRP）发给朋友/观众/联机队友，大家在同一时间轴上留下书签/评论（「这里陨石落在了粮仓」「如果这时停战就好了」），可叠加显示，可导出为「带批注的回放」。联机观战者（未来 P2 的 Spectator/回放）也可拉一条「导演视角」。
- **为何酷**：世界史是共同记忆；批注让「看回放」变成社交活动。
- **玩法/开发价值**：对 P2 联机房（命令日志即多人回放素材，草案 23 §2.6:336）零成本；对社区共创/赛事复盘有用。
- **MVP**：在回放侧车 `*.wbnotes.json` 中追加 `{tick, author, text, event_id?, anchor:{cell?|entity?}}`；只读叠加在时间轴与地图；回放校验时完全忽略标注文件；多人模式不参与锁步（观战/回放端本地行为）。若要「正式发布」可打包 `.wbpackage`（NWRP + notes + 可选封面）。
- **依赖接口**：NWRP 文件；`EventId`/`Cell`；无新 SystemId、无锁步消息；`NetMsg` 不进（草案 23 §2.7:375-386）。
- **成本**：1–1.5 人周（侧车格式、批注 UI、合并冲突按 `(tick, author, seq)` 排序）。
- **风险**：标注可以伪造/冒名（本地信任，不做认证）；存储与同步靠外部文件；与主存档无关。
- **可测试性**：中。侧车读写往返；合并排序确定；标注不影响 `world_hash`/回放验证（`verify` 忽略未知文件/未知记录）。

### TM-12 时间旅行调试器（Dev Time-Traveler）
- **想法**：开发/QA/Mod 作者工具：在时间轴上任意跳 tick；单步到「下一次分歧」；显示 `first_divergence`（`diverge tick=… phase=… part=… entity=…`）；重放任意 `.wbd`/`.nwrp`；在任意 tick 注入命令（`PowerOp`/AI 触发/改规则只读视图）；导出该 tick 的完整存档/局部邻域；对照 `HashCadence` 的 `StateHash`/`world_hash` 检查点。
- **为何酷**：把「复现一个 bug 需要跑 1 小时」变成「拖到第 23,401 tick 看现场」；直接复用 12 §10.3 `.wbd` 取证包与 14 章 `FirstDivergence`。
- **玩法/开发价值**：研发效率工具，不是玩家功能（T-20 已裁定调试控制台不入玩家发布面：`SHARED_CONTEXT` §12 T-20:132；本概念以 debug feature 默认关、仅 dev/CI 存在）。
- **MVP**：`wb_headless` 新子命令族：`time --replay a.nwrp --to 23401 --dump-state`、`--branch-at 12340 --inject cmd.ron --ticks 800`、`--diff a.nwrp b.nwrp`、`--divergence`；`wb_app` 调试面板（egui/F3，草案 11 §8.9）接同一套 `ReplaySession`。
- **依赖接口**：NWRP v1、`first_divergence`（草案 14 §2.3:99-121）、`PartsHash`、`.wbd`、`HashCadence`、`wb_headless replay`（草案 12 §10.1:552-560）。
- **成本**：1.5–2.5 人周（命令行 + 状态 dump + 注入 + 与现有 replay 校验对齐）。
- **风险**：注入命令可能改变高水位/ID 分配，导致与生产重现路径不同——只用于调试分支（明确标注「调试分支」）；性能：全图 `world_hash` 23 ms@1024²（标量）只在检查点算。
- **可测试性**：高。跳 tick 的状态哈希 == 顺序 replay 到该 tick；注入命令后的分支可 verify；首分歧定位与手工注入 bug 一致。

### TM-13 观察者多视角回放（Observer Projection Camera）
- **想法**：同一段回放可切换「上帝视角 / 某个人的视角 / 一个聚落 / 一个政权 / 一个信仰」；个人视角只显示他自己经历 + 1 跳亲密传播得知的事件（`ObserverView`，草案 22 §4.2-§4.4），与上帝事实形成「他知道的 vs 世界真实发生的」双栏；可导出「小人物的一周」短片。
- **为何酷**：同一场瘟疫，在国王视角是「天谴」，在难民视角是「邻居在咳嗽」——多视角是叙事复玩性。
- **玩法/开发价值**：兑现 22 §4「所知 vs 事实」的世界观（11 §3.2:237-245 已规划双栏）；给「编年史影片」增加「主角线」剪辑。
- **MVP**：`ObserverId::{World, Spectator, Person(PersonId), Household, Settlement, Realm, Faith}`（草案 22 §4.2:515-524）；回放会话读 `ObserverView::person_timeline` / `visible_events`；镜头跟随/定位（11 §3.4:254-263）；字幕 `RenderedText::Observed{template_key, perspective}`。
- **依赖接口**：`EventLog` 的 `by_actor`/`ObservationRow`（14C 派生，不入哈希）；`ObserverView`；`EventId`/`PermId`；11 章观察器面板。
- **成本**：1.5–2 人周（视角切换、过滤、文本改写、镜头跟随）。
- **风险**：**不要**把个人视角写回模拟（`ObserverView` 是只读投影，不得进决策/哈希，草案 22 §4.5:578-582）；1 跳投影之外“传闻”不显示，需写清。
- **可测试性**：高。`T-HS-11`（只含 own∪1 跳、读取重写、不复制，草案 22:1218）；投影只读（调用前后 `world_hash` 不变）。

### TM-14 时间胶囊（Time Capsule / Future-Me Notes）
- **想法**：在任意 tick 留一条「给未来的自己/朋友」的事件注释（「如果这个国家活到第 300 年，请回来读这条」）；可设置「到期条件」：到达某 tick 或某事件发生（如 `RealmFell`、`FoundSettlement`）时在事件流弹出。可随世界存档/回放包一起带走。
- **为何酷**：玩家与自己的世界建立跨越数百年的约定；给长跑存档一个「回来看看」的理由。
- **玩法/开发价值**：留存/回归动机；与 22 章 `Flow` 的「事件账本」相邻但不混入事实。
- **MVP**：**视图/侧车层**实现：`<world_id>.wbnotes.json` 存 `{id, created_tick, due_tick?, trigger?: {kind/category}, text, read}`；`wb_app` 在时间轴到达/事件出现时弹提示；**不写模拟状态、不进 `world_hash`**（若未来希望入档，走 R0 变更把 `annotations` 列进派生区 14C 或新可选段，入 `file_hash` 但不入 `world_hash`）。
- **依赖接口**：`HistoryEvent.kind/category`（草案 22 §1.2/§1.4）；存档侧车（视图层）；`CHRONICLE` 事件流。
- **成本**：0.5–1 人周。
- **风险**：不入库则换机/删侧车丢注释；若入档则要处理迁移与「不进 `world_hash`」的边界；到期提醒不能在暂停时漏（提醒逻辑在视图层，不依赖 tick 步进亦可触发）。
- **可测试性**：高。侧车读写；提醒按 `due_tick`/事件 id 触发一次；对 `world_hash` 与回放无影响。

### TM-15 世界 Remix（Ruleset / Content Remix + 片段混剪）
- **想法**：把「别人分享的种子/存档」「Mod 规则包」「玩家剪辑的命令脚本」洗成新世界：如「陨石雨每 10 年一次」的规则开关、「龙 ×10」「无冬之年」「把某人的存档第 50 年接上我的神力命令序列」；每个 Remix 都带自己的 `content_hash/rule_hash` 指纹与来源链。
- **为何酷**：把「时间机器」从观看/实验工具升级为**创作工具**；世界像一套可 remix 的乐高。
- **玩法/开发价值**：Mod 生态与 UGC 复玩；与 23 章 Mod overlay（R0 CRATE-07）、I-03 内容 API、I-02 权重表天然衔接；可产生「挑战赛规则」（同种子上限/禁用神力）。
- **MVP（最小）**：不做完整编辑器；只做：① 在分支创建对话框里允许「换内容包/Mod 集合」（必须产出新 `data_hash/rule_hash`，分支标注 `remix`）；② 命令脚本包（`Command` 列表 JSON/RON）可以叠加到任意 tick 的分支起点；③ 每条 Remix 记录来源链（父 `world_id`、`content_hash`/`rule_hash`、命令包哈希）；④ 任何 `rule_hash/data_hash` 不一致的回放/分享码按既有三档处置（草案 12 §7.5:459）。
- **依赖接口**：R0 CRATE-07 `wb_mod`（Mod 清单/依赖/内容 overlay 五阶段/`data_hash`/`content_hash`/`mods` 段 17/`patches` 段 19/`mod_data` 段 20，R0:476/613-616）；`content_migrations.ron`（草案 12 §7.3:433）；`ExternalInput`/`Command` 日志。I-03 的 content_hash 分层。
- **成本**：3–6 人周（取决于是否做规则开关 UI；MVP 下的「命令包叠加 + 换内容包」约 2–3 人周）。
- **风险**：内容/规则差异使「反事实」不可比（种子相同但规则变了）；Mod 不确定性/跨版本让回放不可验证；**范围蔓延**——必须限制为「重内容包 + 命令包」，不做通用脚本/规则可视化编辑器（那是 I-01/I-03 的地盘）。
- **可测试性**：中高。`data_hash` 变化后回放拒绝/标记 `remix`；同一 Remix 配方两次创建得到同一 `data_hash` 与相同演化（同构建）；来源链字段往返一致。

---

## 2. 与现行蓝图整合

### 2.1 边界铁律（先说不做什么）

1. **时间轴/回放/分支/影片都是「会话与视图层」概念**：回放会话（ReplaySession）和分支管理在 `wb_app`/`wb_headless` 编排，编解码与关键帧在 `wb_save`；**模拟内核 `wb_sim` 不知道「时间轴」「书签」「分支」存在**（遵守 R0 CRATE-09 依赖约束:478，`wb_sim` 不依赖 `wb_save`/`wb_render`/`wb_net`）。`cursor_tick`、`playing`、`speed`、`camera`、`selected`、`bookmarks` 都是 `wb_app` 视图状态，**不进存档、不进 `world_hash`、不进回放状态断言**（与草案 12 §5.3 D10 一致：`Speed`/`Pause` 只改墙钟节奏，草案 12:288）。
2. **`tick` 永不回退**：回放/分支是**第二个 `World` 实例**（或独立进程/无头会话）在重演历史；主世界不倒退。`History`（草案 12 §9）继续只做「编辑撤销」；分支不是撤销，也不是重做。
3. **事实/叙事/视图三分**：`HistoryEvent`/`ChronicleEntry`/`ScheduledOp` 是事实（入 `world_hash`）；`NarrativeLog`/`external_inputs` 入 `file_hash` 不入 `world_hash`（R0 SAVE-21/22:617-618）；书签、批注、镜头、影片脚本、时间胶囊是视图侧车（不入哈希；若入档也只进 `file_hash`）。
4. **不擅改 R0**：本节所有新增类型/字段/记录类型是**提议**，按 R0 §5.3 变更流程（`CONTRACTS-R0.md:820-834`）走 `INBOX.md` 的 `[CONTRACT-CHANGE]`，由主进程裁决后落在 v0.4/下一版本；在此之前，A 路线可完全在现有契约内实现（除「视图轨记录」需要 NWRP 的向后兼容处理）。

### 2.2 需要的类型与归属（提议，非现行契约）

```rust
// —— 纯类型（提议进 wb_api 或 wb_app 内部；皆为视图/回放侧，不进 world_hash）——
pub struct ReplaySessionId(pub u64);
pub enum SessionMode { Live, Replay { nwrp: ReplayRef }, Branch { branch_id: BranchId, base_tick: Tick } }

pub struct TimelineIndex {           // 由 EventLog/Chronicle + NWRP 检查点派生，不入档
    pub buckets: Vec<TimelineBucket>, // 每 100 tick（1 季）一桶：事件数、Chronicle 数、人群摘要
    pub keyframes: Vec<KeyframeRef>,  // 按 tick 升序
    pub chapters: Vec<Chapter>,       // 编年史/故事卡投影
}
pub struct KeyframeRef { pub tick: Tick, pub kind: KeyframeKind /* Full | Delta */,
    pub world_hash: [u8; 32], pub parts: Option<PartsHash>, pub file_offset: u64, pub raw_len: u64 }
pub struct Bookmark { pub id: u64, pub tick: Tick, pub source: BookmarkSource /* Auto(EventId) | User */,
    pub label: String, pub camera: Option<CameraPose> }
pub struct Chapter { pub start_tick: Tick, pub end_tick: Tick, pub title: String, pub entry_ids: Vec<EventId> }
pub struct CameraPose { pub center_x: i32, pub center_y: i32, pub scale_q: u16, pub layer: u8 }

pub struct BranchMeta {              // 写进新存档段 1 可选 meta JSON（现有字段）；不进 world_hash
    pub branch_id: [u8; 16],          // 本地唯一（随机/时间戳只进 meta，绝不进模拟随机或哈希）
    pub parent_world_id: WorldId, pub parent_tick: Tick,
    pub parent_world_hash: [u8; 32],  // 母世界在分叉点的 world_hash（含母 world_id）
    pub label: String, pub kind: BranchKind /* WhatIf | Remix */,
    pub seed_policy: SeedPolicy /* SameSeed | Reseed */,
    pub content_hash: [u8; 32], pub rule_hash: [u8; 32],
    pub created_at_local: String,     // 仅展示，绝不被哈希/迁移依赖
}
pub struct BranchDiff { pub fork_tick: Tick,
    pub first_diff: Option<FirstDiff /* tick, part: PartsKind, command_seq */>,
    pub stats: Vec<StatDelta>,        // 人口/聚落/政权/领土/国库/科技/事件数（各带 [fork, horizon]）
    pub event_diff: EventDiff }       // 仅 Permanent/Important + 折叠摘要可保证完整
pub struct FilmScript { pub fps: u16, pub resolution: (u16, u16), pub shots: Vec<Shot>, pub captions: Vec<CaptionCue> }
```

变更点逐一说明：

- **归属**：`TimelineIndex`/`Bookmark`/`Chapter`/`FilmScript`/`BranchMeta`/`BranchDiff` 都是视图/回放侧类型；**不进 `wb_sim`**。`wb_headless` 已有回放子系统（CRATE-14:483），A 的 `ReplaySession` 可先落为 `wb_headless` 的 `replay` 模块 + `wb_app` 的视图插件；**不建议**为它新增 crate（active 13+1 reserved 已冻结，R0:466）。若后续 TM-07 离屏影片渲染需要被 `wb_app` 与 `wb_headless` 共享，可在 R0 变更里讨论新增 `wb_film`/`wb_replay` crate —— 首版不必。
- **`KeyframeRef`/`ReplayIndex`** 由 `wb_save` 的 NWRP 解码器产出（`wb_save` 已负责段编解码与回放容器，CRATE-10:479）；`wb_save` 不依赖 `wb_sim`。
- **`BranchMeta` 的落点**：最小改动 = 写进段 1 `header_toc` 的可选 `meta JSON`（R0 SAVE-01:597 已明确「可选 meta JSON（供菜单/迁移说明）」且「时间戳只进段 1 meta，不参与任何哈希」，草案 12 §6.4:370）。不新增段号、不改 `world_hash` 覆盖（段 1 本就不入 `world_hash`，进 `file_hash`）。**备选**：新增可选段 23 `annotations`（时间胶囊/批注/分支谱系）——涉及 R0 §3.4「新增段只能从预留/新 major 迁移，不得挤占 0–22」（R0:621），建议延后，先用「段 1 meta + 侧车文件」。
- **书签/镜头/章节/影片脚本** 的首版落点：回放侧车 `*.wbnotes.json`（与 NWRP 同目录/同包），不碰 NWRP 二进制；若要通过「单个 `.nwrp` 文件」传播，再走 NWRP 视图轨扩展（见 §2.4）。
- **`world_hash` 的基准对比**：现有 `world_hash` 预映像包含 `tick`、`world_id`（草案 12 §8:470-480），save-bench 还把 `epoch/seq/world_seed` 纳入（`prototype-results-save.md` 差异 #4）；因此「母世界 tick T」与「分支 tick T」的 `world_hash` **必然不同**（`world_id` 不同）。为了让「分支基线 == 母世界 T」可断言，提议在 `wb_save` 增加一个纯函数 `base_state_hash(world) -> [u8;32]`：同一预映像但**排除 `world_id`、`epoch`、`seq`**（仅保留 `tick`、`world_seed`、状态与事实）；或直接用 `PartsHash` 的 8 个部件逐项相等（save-bench 的 parts 为 `terrain/warm/roster/items_jobs/world/facts/rng/meta`，若 `meta` 部分含 `world_id` 需把 `world_id` 归到独立 meta 而非 parts）。该函数只用于「分支校验/对比」，不替代回放等式中的 `world_hash`。

### 2.3 存档段与既有机制（不新增段的前提）

| 需要存的东西 | 落点 | 是否入 `world_hash` | 说明 |
|---|---|---|---|
| 分支的普通状态 | 段 0–22（与普通 `wb_save` 完全一致） | 是（按原口径） | 分支就是一份完整合法存档，读档九步全过（草案 12 §7.1:376-388） |
| 分支血统与名称 | 段 1 `meta` JSON（`branch` 对象） | 否（段 1 不进 `world_hash`，进 `file_hash`） | 现有可选字段即可；不新增段 |
| 回放 NWRP（命令、外部输入、检查点） | 独立 `.nwrp` 文件（或包） | 否（是回放制品） | 草案 12 §10.2；`kind=6 Keyframe` 已定义（「Should」） |
| 书签/镜头/章节/影片脚本/批注/时间胶囊 | 侧车 `*.wbnotes.json`（提议） | 否 | 不改变 `.wbsv`/`.nwrp` 二进制；丢失可重建/不致命 |
| 自动存档与「失败博物馆」 | 复用 `AUTO_SAVE` 时间轮（R0 SYS-0078:246）+ 既有原子写/3 代备份（草案 12 §6.4:366-370） | 否（额外文件） | 需要「游戏内磁盘配额」策略，见 §3.3 |
| `ScheduledOp`（时间轮） | 段 16C | 是 | 分支快照已含；读档后按 `due_tick % 4096` 重建（R0 C-02/WHEEL-01:430） |
| 事件账本/ColdFold | 段 14（14A/14B/14C） | 事实入、派生不入 | 分支继承；旧事件折叠不可逆（草案 22 §10.5:1183） |
| `NarrativeLog`/`external_inputs` | 段 21/22 | 否（入 `file_hash`） | 回放/影片字幕来源；不影响确定性重算 |

### 2.4 回放与关键帧（NWRP 扩展提议）

**现状**：草案 12 §10.2 的 NWRP v1 已有 `kind=1 Cmd / 2 StateHash / 3 Speed / 4 Pause / 5 End / 6 Keyframe / 7 ExternalInput`（草案 12:575-584），其中 `Keyframe` 标注为「拖动/快进，Should」，且允许「zstd(wb_save 差异段或全量)」（:582）。这意味着 I-06 的 A/B 有一条**几乎零契约变更**的路径：把 `kind=6` 从 Should 提升为「启用时间轴时必选」，实现其「全量/差异」两种编码。

**提议的变更（走 R0 §5.3 + 12 章 owner 会签）**：

```text
[CONTRACT-CHANGE][12/NWRP][12 §10.2 NWRP v1 记录类型]
问题：I-06 时间轴需要书签/章节/镜头等「视图轨」，且需要可选的 delta 关键帧与关键帧节奏配置。
建议：NWRP v1 头部 flags 增 bit3 = 含 ViewTrack（默认 0，旧验证器可忽略）；
      Record kind 增：8 = ViewMarker{kind: Bookmark|Chapter|TimelineNote, tick, label, event_id?, camera?}
                     9 = ViewCameraKey{tick, CameraPose}
                     10 = ViewFxDigest{tick, ...}（可选；不参与状态校验）
      验证规则：--verify 忽略 kind≥8 的记录（不参与哈希/状态）；--verify --view 额外校验视图轨可解析。
      keyframe 规则：kind=6 的 kind_byte 区分 0=Full(wb_save 全量) / 1=Delta(脏块+实体差量+事实差量)；
      cadence 由回放头新增字段 keyframe_every_ticks: u32（默认 400；可配 0=不存关键帧）。
      影响：12/14/26；旧回放不受影响（flags.bit3=0 时无 kind≥8）。
```

- **不提议**新 `SystemId`：`CHRONICLE`、`STORY_SIFT`、`HASH`、`SAVE`、`EVENT` 已覆盖编年史/故事筛选/哈希/存档/事件（R0 SYS-0080/82/86/87/89:247-256）。时间轴、分支管理、影片导出都发生在模拟之外，**不应**占用模拟 `SystemId`。
- **回放等式的边界**：分支的 `.nwrp` 从 tick T 起录，`start_tick=T`、`initial_snapshot` 是分支基线快照；`ReplayHeader` 记录 `build_hash/content_hash/rule_hash/generator_fp`；`initial_snapshot` 内含分支 `world_id`。`verify_replay` 只比对 `StateHash`/`world_hash` 与 `End`（草案 12:588-606）；`kind=8..10` 被显式跳过，故「带书签的回放」与「纯回放」验证结果相同（视图轨不改变状态断言）。`Speed/Pause` 仅观众（草案 12:585）。
- **`HashCadence` 与关键帧节奏共用低频点**：全图 `world_hash` 默认每 400 tick 或命令驱动（M-08-2，`SHARED_CONTEXT.md` §11:102；R0 SYS-0086:253）；关键帧默认也取 400 tick 整倍数，可一次编码同时产出 `KeyframeRef.world_hash`，**不再每 50 tick 做全图哈希**（R0 GATE-03:747 的 StateHash 每 50 tick 是轻量增量，不是全图）。
- **关键帧写入必须离线/异步**：save-bench 实测 1024²/20k 编码+哈希 62.26 ms、磁盘写 12.66 ms；2048²/100k 为 325 ms＋64 ms（`prototype-results-save.md:40-46,79`），2048² 一次性 > 1× tick 槽位 100 ms。因此关键帧/自动存档沿用草案 12 的「阶段 8 边界暂停世界写/后台线程」并把快照编码放出热 tick；回放会话在独立线程/进程运行，不占主世界 `BUD-EVT` 0.15 ms（R0 C-04/BUD-EVT:705）。
- **无头优先**：`wb_headless` 承担「分支创建/校验/差异/影片帧导出」；`wb_app` 只做交互与展示。这样所有 I-06 能力都能进 CI 与原型，避免 UI 先行。

### 2.5 seed / epoch / world_hash 命名空间隔离

| 维度 | 母世界 | If-分支（WhatIf） | Remix 分支 | 说明 |
|---|---|---|---|---|
| `world_seed` | S | **S（不变）** | S′（可换） | 受控反事实：同 tick 的环境随机（天气/灾害/AI 骰子）相同；换种子是另一类实验 |
| `world_id` | W | **W′（新 u128）** | W″ | 防串档（段 2 读档比对，草案 12 §7.1 步 4）；`world_hash` 因此天然不同 |
| `epoch` | e | **0（新会话）** 或 e+1 | 0 | 视图/联机门控用；`invalidate()` 只在切换世界/重同步时调用（草案 12 §5.3:280-287） |
| `seq`（命令） | 连续 | **从 0 重新计数**，独立命令日志 | 从 0 | 分支命令日志只含 T 之后的命令；`ReplayHeader.start_tick=T` |
| `tick` | 0..T.. | **从 T 连续**（不回退） | 从 T | 保证 `derive_seed(..., tick, ...)` 与母世界在相同时刻一致 |
| `rule_hash`/`data_hash` | R/D | **不变**（WhatIf） | 可变 | Remix 需新指纹 + 来源链；不一致的回放按 12 §7.5 三档处置 |
| `mods`/`patches`/`mod_data` | 原样 | 原样（段 17/19/20 带入） | 可改 | 分支校验需同 `ModPin` 集合 |
| 时间轮/ScheduledOp | 16C | 原样带入，`due_tick` 绝对 tick 继续 | 原样 | 到期项 `cause_event_id` 指向账本内 `EventId`，仍有效 |
| `ID 高水位`（段 6） | 原样 | 原样带入，继续单调 | 原样 | 新实体拿新 ID，不回收（R0 C-03/ID-01:580） |

- **隔离原则一句话**：**换身份（world_id/epoch/seq），不换时钟（tick）与骰子（seed）**。
- **`world_hash` 链**：每个关键帧自带 `world_hash`（草案 12 §8）与可选 `PartsHash`；关键帧序列形成哈希链（`KeyframeRef[i].world_hash` 与 `StateHash` 记录一致），拖动/校验用最近检查点比对；首分歧用 `PartsHash` 定位部件，再按稳定 ID 二分（草案 23 §2.3:265；草案 12 §8:502）。**分支对比**用 §2.2 的 `base_state_hash`/`PartsHash`（排除身份字段）证明「tick T 的基线逐字段相等」，之后各自 `world_hash` 链独立延伸。
- **共享存储（可选）**：草案 12 §9 的 `History` 页是 8 KiB 内容寻址不可变页（`cap_pages=4096` ≈ 32 MiB，草案 12:513-518）。分支基线可借用同一「内容寻址页」思路做**写时复制**（母/子快照共享未变块）；但注意 `History` 是编辑历史、其页**不进 `world_hash`**（草案 12:541），分支共享块属于「磁盘去重/缓存」，不能改变存档语义。首版不做，列为 P2 优化（§3.3）。

### 2.6 防作弊与联机一致性

1. **P2 锁步是硬门控，分支永不混入**：锁步需同 `build_hash`＋同平台/架构或 `DetL2`、`data_hash`/`rule_hash` 一致、周期 `StateHash` 一致、失步 `.wbd`（R0 C-03/NET-01:496；`SHARED_CONTEXT` §8 D-04r:66）。分支的 `WorldId` 不同、`epoch` 不同、命令 `seq` 从 0 起，`Hello/Welcome` 阶段即被 `content_mismatch_rejected`/世界不匹配拒绝；`CommandBatch` 的 `BatchHeader.world_id` 门控（R0 TYPE-16:544）保证不会串入。
2. **联机回放/观战**：多人锁步的「命令日志就是多人回放素材」（草案 23 §2.6:336；§2.4 `SnapshotBegin/Chunk/End/Ack` 是快照网络传输）。I-06 的观看/分支/导出**只消费已落盘的 `.wbr`/`.nwrp`/存档**，不新增 `NetMsg`、不改锁步协议。观战（状态同步回退路线）若需时间轴，走本地录制的回放文件即可。
3. **可验证性分级**：`Local` 分支/回放不做「真伪」判断（单机信任）；对外分享分三档：① **种子分享**（无需验证，任何人可复现世界生成）；② **可验证回放**（附 NWRP，`replay --verify --strict` 全检查点通过 → UI 显示「已验证」）；③ **不可验证**（缺命令/内容/构建不符 → 明确标注，不给成就/排行权益）。三档均不依赖服务器；若要线上排行的防作弊，那是服务器/赛事侧问题，不在本报告范围（[推断] 需服务端重新执行验证）。
4. **成就/统计口径**：建议在 Remix/分支存档中禁用或标注「非主线成就」（`BranchMeta.kind != None` 可被成就系统读取，仅视图层判断）；「原版世界（母世界）」进度照常。此点需产品裁决（§6 辩论题 8）。
5. **隐私**：分享码/回放包**不得**包含用户名、本机路径、`created_at_local` 以外的系统信息；`created_at_local` 只在段 1 `meta`（不入哈希、草案 12:370）。`ExternalInput`/`NarrativeLog` 若含 LLM 提示/响应需用户确认后再打包（段 22 的 body 可外置，R0 SAVE-22:618）。

### 2.7 UI/UX 入口（对齐 11 章，不另立规范）

| 位置/交互 | 现状锚点 | I-06 扩展 |
|---|---|---|
| 顶栏/底部：时间轴条 | 11 §2.3 顶栏/§2.4 底部工具栏（草案 11:144-190）；速度条 §1.4 | 在底部工具栏上方浮出可折叠「时间轴」（回放/分支模式才显示；实时游玩时默认折叠为最近事件 tick 与「回放」按钮） |
| 速度/暂停/逐步 | `Space`、`.`、`1–7`（草案 11:685-687）；`Speed` 只改墙钟（草案 12:288） | 回放模式复用同一速度条；`ReplaySpeed` 对应 NWRP `kind=3 Speed`（仅观众） |
| 隐藏界面 | `H` 隐藏 HUD，保留世界与选中环（草案 11 §7.4:699-704） | 「世界见证者」= `H`＋导演镜头（TM-06）；再按 `H`/`Esc` 退出 |
| 事件跳转 | 观察器经历时间线「点击任一条 → 镜头定位＋时间轴跳到该 tick（暂停）＋高亮因果链上游」＋「返回」按钮（草案 11 §3.3:250-252） | 直接实现该交互；并支持从编年史页、事件卡、地图事件标记跳转 |
| 撤销/重做 | `Ctrl+Z`/`Ctrl+Y`，唯一机制=12 §9 `History`（草案 11 §7.5:706-711） | **不混用**：分支按钮与撤销按钮分开；分支对话框写「创建一个新世界（不会撤销当前世界）」 |
| 分支管理面板 | 无 | 新面板：分支树/列表、名称、父 tick、基线 `world_hash` 前缀、大小、删除（带确认）；「在此处创建分支」上下文按钮 |
| 对比视图 | 无 | 双世界并排（左右分屏）或叠加（疆域差异图层）；同步播放/同步镜头；退出恢复 |
| 导出对话框 | 无 | 「导出影片/相册/分享码/诊断包」；进度条与后台任务；取消安全（半成品写临时目录，成功后 rename） |
| 调试面 | `F3` 调试叠加仅 debug 构建（草案 11:697）；调试控制台不入发布面（T-20） | 时间旅行调试器仅 debug/无头 CLI，不进玩家 UI |

- **UI 预算**：11 章要求 UI ≤1 ms、25 帧统计刷新（R0 BUD-VIEW:708）；时间轴控件、书签条、缩略图只走视图层缓存，不调用模拟；事件查询走 22 章 `ObserverView`/`ChronicleView` 只读接口，受 `QueryBudget`（≤256 节点，草案 22:288）约束。
- **可访问性**：时间轴拖动需支持键盘（`←/→` 步进 1 tick/1 年，`[`/`]` 跳书签）与屏幕阅读器文本摘要；尊重「减少动态效果」（关闭镜头平滑/动效，草案 11:642）。

### 2.8 输出与 10/25/24 接口（导出链）

- **固定显示时钟**：10 章铁律「同一快照 + 同一相机 + 同一 `display_time` + 同一画质档 + 同一构建 → 逐像素相同」（草案 10:92）；取帧按累计毫秒、不用固定 fps 计数器，暂停时 `display_time` 不前进（草案 10:519）。影片导出驱动 = 以 `1/fps` 固定步进 `display_time`，按 10 Hz 模拟 tick 对齐/插值；不用墙钟、不用 `Instant` 决定帧时间。
- **特效/粒子的回放一致性**：`FxEvent` 是纯视觉事件、不进 `world_hash`、不存档（R0 TYPE-08:536；草案 22 §1.5:169）。同快照+同 `display_time` 是否逐像素相同取决于：① 无状态着色器粒子 `f(display_time, view_hash)`（草案 10:1092 D-10-12）；② 有状态粒子（碎片/尘土等）需由确定性事件流触发或录进视图轨（提议 NWRP kind=10 或侧车）；③ `hit-stop`/震屏只作用表现时钟、由事件时间戳重放（草案 10:644、D-10-23）。**导出若要「逐像素可复现」，必须把这些表现输入固定或录制**。
- **字幕与旁白**：默认模板字幕来自 `ChronicleEntry.text_key + args` 与 `HistoryEvent.text_key`（22 章，不存渲染句子，草案 22:96）；可选 LLM 旁白只读 24 章 `NarrativeRecord`（段 21）与录制，导出时不联网、不重调模型（24 §5.4:643；`--no-llm` 默认，24:642）。LLM 失败/缺失走模板 fallback（24 §6.4）。
- **音频**：音频计划为独立文件（`AUDIO_PLAN.md`）；影片首版可无音频或叠加固定 BGM 轨（需许可）；不在本报告展开。
- **风险提示**：像素风 GIF 调色板（≤64 色）压缩效率尚可但体积大；**默认导出 PNG 帧序列**（无损、可后续由玩家/工具编码），可选提供「调用外部 ffmpeg」的可选命令封装，不随游戏分发编码器（许可/包体）。

### 2.9 与各章接口与改动点汇总

| 章 | 现成接口/机制 | I-06 需要的改动/新增（提议） |
|---|---|---|
| **12 确定性存档与重放** | NWRP v1（含 keyframe kind=6、ExternalInput kind=7）；`world_hash`；`HashCadence`（400 tick/命令驱动）；读档九步；段 1 meta（时间戳只在 meta）；原子写/3 代备份；§9 `History` 不可变页；`invalidate` | ① keyframe 从 Should→启用时间轴时必选，支持 Full/Delta 两种编码、节奏字段；② NWRP 视图轨（flags.bit3 + kind=8/9/10）；③ `base_state_hash` 纯函数（排除 world_id/epoch/seq）；④ `BranchMeta` 写入段 1 meta 的口径与样例 |
| **22 宏观历史与涌现叙事** | `HistoryEvent`/`EventLog` 索引（`by_tick/by_actor/by_kind/by_place/children`）；`cause_tree`/`ancestors`/`consequences`；`ObserverView` 1 跳投影；`StoryCard`；`ChronicleEntry` 分层；`ColdFold`；14A/14B/14C 子块 | ① 时间轴所需的 `by_tick` 桶与 100 tick 摘要（若已存在则复用）；② 书签/章节从 `ChronicleEntry` 派生；③ 明示 `ColdFold` 后时间轴只能显示摘要/永久事件；④ 导出接口 `export_chronicle_jsonl`（草案 22 T-HS-35 已有） |
| **23 多人联机与 Mod** | 命令模型/锁步门控；`BatchHeader.world_id/epoch`；`.wbd` 取证包；回放即多人素材；`mods`/`patches`/`mod_data` 段 | ① 明确分支/回放不入锁步会话（拒绝条件写进 23/12）；② 观战 = 本地回放文件，不增 `NetMsg`；③ Remix 的 ModPin 来源链与内容不一致回退 |
| **24 LLM 叙述层** | `NarrativeLog`（段 21）、`ExternalInput`（段 22）、4 种 `ReplayPolicy`、`test_mode`、`--no-llm` 默认 | ① 影片旁白只消费录制/模板、不现场调模型；② 字幕/旁白文本进 `file_hash` 不进 `world_hash`；③ 纯函数 `TaskSpec` 供「编年史解说」任务（若启用，须走 24 章预算与录制） |
| **14 测试与验证策略** | D1–D11 矩阵；`FirstDivergence`；`.wbd`；`replay --verify`；`replay --diff`；`migrate_all_samples`；截图容差 | 新增测试族 `T-TM-01..`（见 §4）：分支基线等价、分支隔离、回放带视图轨、跨构建/内容失配、导出逐像素一致、`branch_diff` 首分歧、`time_capsule` 不入哈希等；`--verify` 忽略视图轨 |
| **26 Demo 与逻辑验证用例集** | `wb_headless scenario`、EV-DEMO、V0–V4 剧本卡、用例编号登记 | 新增 demo 剧本：「陨石未降」对照（父/子两跑并出 diff 指标）；「编年史 60 秒短片导出」；把 `T-TM-*` 登记到 26 的索引表 |
| **11 UI 与图标** | 事件时间线/事件跳转（§3.3:250-252）；`Space`/`.`/`H`/`F`/`G`/`Ctrl+Z`（§7.3:683-697）；速度条（§1.4）；观察器首屏七问 | 新增：时间轴条控件规范、回放模式状态机、分支管理面板、对比视图、导出对话框；不新增 crate（UI 在 `wb_render::ui`/`wb_app`，R0:466） |
| **10 渲染与像素美术** | 固定显示时钟/同帧条件（:92,519）；`FxEvent`/`AnimEvent`（:644）；PF-08 导出 30 fps（:482）；PF-24 `fx` CLI（:498）；像素相机 | 影片导出走同一 `FrameContract`；需要「确定性表现驱动」的离屏渲染模式（与 `--screenshot` 的 `--screenshot-script` 类似，草案 14 §7.2:519）；`FxEvent` 视图轨/无状态化 |
| **13 性能工程与基准** | `BUD-EVT` 0.10/0.15 ms；`BUD-VIEW`；`wb_headless bench`；`GATE-09/11`；EV-P14/P15/P17 | 新增 `time-machine` 微基准（`bench_branch_from_keyframe`、`bench_seek_replay`、`bench_film_export`），指标：`branch_create_ms`、`seek_latency_ms_p95`、`keyframe_bytes`、`film_frames_per_s`；这些**不进模拟 tick 预算** |
| **25 美术素材** | 16 px/格、调色板、动画三时钟、T0–T3；GIF 无 duration（草案 10:875） | 相册/封面模板、字幕字体（Fusion Pixel + Noto 子集，11 §6.2）、影片分辨率档位（如 640×360 / 960×540 / 1280×720 最近邻放大） |

---

## 3. 性能与存储成本模型

> 所有第三方实测均标 `[原型实测·开发机]`（i7-12700H/20T·Win11，标量 BLAKE3）；生产 `blake3` SIMD 的提速仅为 `[推断]`；凡是推导出的数字标 `[推算]/[估算]`，不得当作验收阈值。

### 3.1 已知实测锚点（来自 save-bench 与 EV-P）

| 项 | 1024²/20k 实体 | 2048²/100k 实体 | 来源/状态 |
|---|---:|---:|---|
| 热层未压缩 16 B/格 | 16.00 MiB | 64.00 MiB | `prototype-results-save.md:29-31` |
| 18A 平面 RLE（64×64 块，合成噪声地形） | 10.58 MiB（1.51×），编码 21.75 ms / 解码 18.41 ms | 42.45 MiB（1.51×），91.13 ms / 76.52 ms | `:32-35`［原型实测·开发机］ |
| 整档 WBSV（23 段，RLE-only，无 zstd） | **13.13 MiB**（超 8 MiB 门禁），编码+哈希 **62.26 ms**，磁盘写 12.66 ms，读档 **51.90 ms** | **53.36 MiB**（超 32 MiB 门禁），325.36 ms，写 64.40 ms，读档 225.81 ms | `:38-46`［原型实测·开发机］ |
| `world_hash` 全图（标量 BLAKE3） | **23.22 ms**（地形 18.96 ms＋其余 4.3 ms） | **93.70 ms** | `:22-24`；M-08-2 引用同值 |
| `world_hash` 生产 SIMD 估计 | 约 5–7 ms `[推断]` | 约 20–25 ms `[推断]`（可再降频/分块 Merkle） | `:73`、EV-P14/C-04/PB |
| `PartsHash`（8 部件） | 23.56 ms（仅失配/取证时计算） | — | `:25` |
| NWRP 10,000 tick 回放（含 26 次 StateHash，5 种命令 927 条） | 文件 **13.16 MiB**（快照 13.13 MiB；命令约 40 B/条、共 ~37 KiB＝0.3%）；校验 **4,762.5 ms＝0.476 ms/tick**（step 0.399＋hash 0.062） | 未测（按 2048² 编码 325 ms、step 与实体量线性外推会显著更高） | `:48-58`［原型实测·开发机］；原型 step 仅含极简移动，**不代表生产 AI/环境成本** |
| 哈希频率 400→100 tick | 回放成本 0.476→0.746 ms/tick（标量） | — | `:56`、`:78` |
| 存档 10 万实体纯列编解码 | 编码 1.22 ms / 解码 1.38 ms（5.34 MiB） | — | EV-P14（sim-core） |
| 调度/环境/渲染 | 8T 并行 CA 0.404 ms（EV-P05）；渲染 20k 精灵 rt640 串行 P95 0.933 ms / 原生 1280×720 P95 1.551 ms（EV-P17/P19，render-demo） | — | 仅作量级参照 |

**由实测得到的三条硬结论**：
1. **zstd 是达到存档门禁的必要条件**（GAP-P13 部分回答）：RLE-only 的 1024²/20k 已 13.13 MiB > 8 MiB；按 RLE 后再 zstd 约 2× 压缩 `[推算]` → 约 **6–7.5 MiB**；2048²/100k 约 53.36 MiB → 压后约 **25–28 MiB**（仍逼近 32 MiB 门禁，且 100 年事件账本还要占 2 MiB 预算）。→ **全量关键帧的真实大小应按「压缩后整档≈6.5–8 MiB@1024²、25–30 MiB@2048²（含账本增长后取上限）」估算**。
2. **回放本体很便宜，关键是「起始快照」**：NWRP 里 99.7% 是初始快照，命令日志微不足道（~40 B/条）。因此「保存一段回放」≈「保存一个存档」；时间轴长期录制每 400 tick 存一次全量快照就等于每世界年复制一份存档，不可持续 → **必须用 delta/稀疏关键帧/或只存命令日志并从起点重放**。
3. **生产步长决定回放速度上限**：默认档 1024² 单步常规 2.32 ms、峰值 4.00 ms（R0 C-04/STG-SUM:662）；即 1 个模拟线程 1 秒最多回放约 250–430 tick（=25–43 倍速），2048²（8 ms 峰值）约 125 tick/s（=12.5 倍速），512²（2 ms）约 500 tick/s（50 倍速）。若用阶段 2–4 的多线程（EV-P05 显示 8T 约 4.65×@1024²）可部分提速，但阶段 1/5–8 串行仍是上限。**所以「拖动到任意 tick」不可能靠从 0 快进，必须靠最近关键帧＋有限步重放**。

### 3.2 关键帧大小与节奏模型

| 量 | 512² | 1024² | 2048² | 说明 |
|---|---:|---:|---:|---|
| 热层未压缩 | 4 MiB | 16 MiB | 64 MiB | R0 C-04/MEM-01..03:717-719 |
| 全量关键帧（压缩后整档） `[推算]` | ≈1.7–2.5 MiB | **≈6.5–8 MiB** | **≈25–32 MiB** | 由 RLE-only 实测（13.13/53.36 MiB）× 约 0.5–0.6 的 zstd 系数估算；含热层+暖层+名册+事件账本（100 年冷账本压后 5.8–11.5 MiB、默认 `ColdFold` 预算 2.0 MiB@1024²，草案 22 §9.2:1077、§10.5:1177） |
| 全量关键帧编码+哈希耗时（含磁盘写） | ≈20–40 ms `[推算]` | **≈75 ms**（62.3+12.7，实测） | **≈390 ms**（325+64，实测，>100 ms tick 槽） | 必须异步/离线；2048² 不得在 tick 内同步做 |
| 读档/载入耗时 | ≈15–25 ms `[推算]` | **≈52 ms**（实测） | **≈226 ms** | 分支创建的主要成本 |
| delta 关键帧（每 100–400 tick：脏块 RLE+实体差量+事实差量） `[推算]` | 0.1–0.5 MiB | **≈0.3–1.5 MiB**（地形脏块 100 块×16 KiB 原始≈1.6 MiB；实体 2,000×64 B≈0.13 MiB；事件 12k/年×40 B≈0.5 MiB/年） | ≈1.5–6 MiB | 取决于活跃块与事件量；需实测（`wb_headless bench`） |
| 每 1 年（400 tick）全量关键帧，100 年 | ≈170–250 MiB | **≈650–800 MiB** | ≈2.5–3.2 GiB | 不可接受（默认档） |
| 每 10 年全量 + 每年 delta，100 年 | ≈20–40 MiB | **≈80–100 MiB**（10 全量×7 MiB + 100 delta×0.5–1 MiB，粗估 130–180 MiB 最坏） | ≈300–600 MiB | 仍偏大；建议**默认只保留最近 20–30 年时间轴**，更早只留稀疏全量（每 10–20 年）与账本 |
| 只存「起始全量 + 命令日志」 | 2 MiB + 40 B/命令 | **≈7–8 MiB + 命令** | ≈28 MiB + 命令 | 回放验证/顺序观看最省；随机定位需重放（见 §3.4） |

**建议的默认策略（`KeyframeCadence`，全部为回放侧配置，不进 `world_hash`）**：
- `enabled`：默认「随自动存档 + 玩家手动」开启（复用 `AUTO_SAVE` 400 tick 时机，关键帧=自动存档的副本/硬链接[推断可]）；无录制模式不额外写盘。
- `full_every_ticks`：默认 400（1 年）；2048² 默认 800（2 年）或按「上次全量 + delta 链」。
- `delta_every_ticks`：默认 100（1 季），仅保留在「最近窗口」内（如最近 4,000 tick＝10 年，超出后合并/丢弃 delta，只保留全量）。
- `retain`：时间轴默认只保留最近 10–20 年密集 + 更早每 10 年全量 + 事件账本（按 22 §10.5 `ColdFold` 预算），并提供「完整录制（高存储）」开关（`ledger_retention=Full` 的同类思想）。
- **原子性**：关键帧同样走 `save.tmp→fsync→rename`，并写进回放索引（`ReplayIndex` 尾部追加，读时校验）。

### 3.3 分支数 × 快照成本

- **单分支基线成本**：分支创建 = 把 tick T 的状态序列化为独立 `.wbsv`：约 **6.5–8 MiB / 60–80 ms @1024²**（压缩后估算＋实测编/读耗时），**25–32 MiB / 0.3–0.6 s @2048²** `[推算]`（2048² 需放后台并显示进度）。
- **分支后续增长**：分支的命令/事件/脏块仅从 T 起增量；与母世界相同量级（每 100 年事件账本压后 5.8–11.5 MiB@1024²，按 `ColdFold` 预算封顶 2.0 MiB；自动存档轮转保留 3 代，草案 12 §6.4:367）。每分支磁盘成本 ≈ 基线快照 + 增量（约每 10 年 1–2 MiB 热档 + 关键帧/回放）。
- **分支数量表**（1024²，默认档；假设每分支基线 7 MiB、增量每 10 年 2 MiB）：

| 分支数 | 基线合计 `[推算]` | 每分支 20 年增量 | 合计（20 年） | 50 年增量 | 合计（50 年） |
|---:|---:|---:|---:|---:|---:|
| 1 | 7 MiB | +4 MiB | 11 MiB | +10 MiB | 17 MiB |
| 5 | 35 MiB | +20 MiB | 55 MiB | +50 MiB | 85 MiB |
| 10 | 70 MiB | +40 MiB | 110 MiB | +100 MiB | 170 MiB |
| 50 | 350 MiB | +200 MiB | 550 MiB | +500 MiB | 850 MiB |

  → 若允许树状无限分叉（分支再分叉），最坏可到 50+ 个；**必须提供 UI 配额与清理**：默认上限（如 20 个分支/世界，或总 512 MiB 预算，超出提示删除/导出），每个分支显示占用大小；删除分支只删其独立文件（母世界不受影响）；可「暂停分支自动存档」。
- **去重优化（延后）**：内容寻址 8 KiB 页/按块哈希在母/子之间共享未变块，可把大量相似分支的基线降为「一份共享基线 + 差异块」（推断可节省 50–80% 基线 `[推断]`）。但要注意 `History` 页与存档块是两套语义，不能直接混用；首版不做，只做「复制文件」简单可靠。
- **2048²/压力档**：每分支 25–32 MiB 基线，10 分支≈0.25–0.32 GiB，必须显示配额并建议「2048² 默认不保留多分支，或按需使用 Remix 独立目录」。

### 3.4 回放/拖动（scrub）流畅度模型

**两类操作分开设计**：
1. **顺序观看/影片导出**：从起始快照（或起点关键帧）连续重放，不需要随机访问。速度上限＝`1 / 单步耗时`：1024² 峰值 4 ms → 250 tick/s（25×）；常规 2.32 ms → 430 tick/s（43×）；2048² 8 ms → 125 tick/s（12.5×）；512² 2 ms → 500 tick/s（50×）。实际 1× 观看只消耗 10 tick/s → 单核 2.3–8% `[推算]`；10× 观看约 23–80% 单核；25× 在 1024² 常规负载下可行，在 2048² 不可（需降速或并行阶段）。**回放会话独立线程运行**，不占用主世界 tick；UI 线程只做插值与呈现（`Publish` 子步 ≤1.5 ms/帧，R0 RENDER-02:733）。
2. **拖动定位（随机访问）**：精确落到 tick T 的延迟＝「从最近关键帧重放到 T 的步数 × 单步耗时」。表（`[推算]`，假设单步=1024² 常规 2.32 ms / 峰值 4 ms；2048² 峰值 8 ms）：

| 关键帧间隔 | 1024² 常规 | 1024² 峰值 | 2048² 峰值 | 512²（2 ms） | 评价 |
|---:|---:|---:|---:|---:|---|
| 400 tick（1 年） | 0.93 s | 1.6 s | 3.2 s | 0.8 s | 只能用于「跳年」；松手后可见进度条 |
| 100 tick（1 季） | 0.23 s | 0.40 s | 0.80 s | 0.20 s | 可接受（松手后等 ≤0.4 s）；推荐默认窗口 |
| 50 tick | 0.12 s | 0.20 s | 0.40 s | 0.10 s | 近窗口可做到「几乎即时」 |
| 25 tick | 0.06 s | 0.10 s | 0.20 s | 0.05 s | 需 delta 关键帧支撑（否则存储爆炸，见 §3.2） |

- **60 fps 拖动的要求**：拖动期间**不重算世界**，只做 O(1) 查表——从 `TimelineIndex` 取最近关键帧的缩略图/统计（预烘焙，每 100 tick 一张 128×128/256×256 的世界缩略图：256²×2 B 颜色索引 ≈128 KiB，100 年 400 张×4 年/张？按 100 tick 一张=400 张×128 KiB≈50 MiB，太大；用每 400 tick 一张 100×100 缩略图≈10 KiB×100 年=1 MiB `[推算]`，或按需生成并 LRU 缓存 64 张≈6 MiB）。UI 每帧只改 `cursor_tick` 与贴图。
- **松手后精确落点**：优先查同一 tick 的 `KeyframeRef`（精确命中 0 步）；否则从最近关键帧重放到 cursor tick（≤关键帧间隔步），完成后发 `StateHash` 校验；期间显示「对齐到第 N 年…」。**精确帧与 `wb_headless replay --to T` 必须逐字节一致**（同一确定性内核）。
- **delta 关键帧的作用**：把最近窗口（10 年）的间隔缩到 25–50 tick，从而 seek ≤0.1–0.2 s；老的区间用 400 tick 全量/稀疏，seek 可到 0.4–1.6 s（可接受，因为老历史拖动频率低）。
- **冷账本**：时间轴在 `ColdFold` 后的年份只显示摘要/永久事件与关键帧缩略图（不可逐条事件），拖动仍可定位（关键帧/全量），但因果树只能展开折叠摘要（草案 22 §10.5:1181）。

### 3.5 影片/相册导出成本模型

| 项 | 假设/参数 | 估算 `[推算]/[估算]` | 备注 |
|---|---|---|---|
| 帧数 | 30 fps × 60 s | 1,800 帧 | PF-08 导出 30 fps（可降 15），草案 10:482 |
| 离屏渲染每帧 | 640×360/960×540 像素画布；20k 精灵档 ≈0.9–1.6 ms CPU（EV-P17/P19，render-demo，[原型未迁移]）；镜头更近时精灵/粒子可能更多 | 1–4 ms/帧（不含 PNG 编码） | 20k 为压测；典型 1024² 世界可见精灵 ≤5,000（T-04），渲染更轻 |
| PNG 编码每帧 | 960×540 RGBA，像素画低熵 | 15–40 ms/帧（单线程，用 `png`/zune 等 `[推断]`） | 1,800 帧 → **27–72 s**；可多线程并行（每帧独立）→ 8T 约 4–10 s |
| 模拟推进 | 60 s 影片若覆盖 10 倍速（10×）→ 600 tick；25× → 1,500 tick；1× → 600 tick？（注：1× 时 60 s 实拍只推进 600 tick=1.5 年） | 600 tick×2.32–4 ms≈1.4–2.4 s；1,500 tick≈3.5–6 s | 顺序 replay，无 seek |
| 输出体积 | 960×540 PNG 帧序列（像素画）：约 25–60 KiB/帧 `[估算]` | 1,800 帧≈45–110 MiB | 可再转 WebM/GIF；GIF 低帧率 15 fps、64 色调色板约 10–40 MiB/分钟 `[估算]`（需实测） |
| 字幕/相册 | 文本层合成已在每帧渲染内；相册=10–30 张静帧（每张 1 次渲染+PNG） | 相册 < 2 s | 相册页可再拼版成 1 张长图（3840–7680 px 宽 `[估算]`） |
| 数据导出 | 编年史 JSONL/CSV（`T-HS-35` 导出接口） | < 100 ms（10 万条） `[推算]` | 走 `export_chronicle_jsonl`，不触模拟 |
| LLM 旁白（可选） | 24 章预算：1 游戏年调用量估算见 24 §6.5（草案 24:733-748）；60 s 影片 5–15 条 | 录制后 0 成本回放；生成时按 24 章预算 | 默认 `--no-llm` 模板字幕；导出不联网 |

- **验收建议**：① 640×360、10 秒（300 帧）、固定 seed/镜头/`display_time` 的短片 **两次导出逐像素一致**；② 1024² 世界 300 帧导出端到端 < 30 s（含 PNG 编码，8T 并行目标）`[目标，待实测]`；③ 导出期间主世界 `world_hash` 不变；④ 不产生 `fx`/`wall clock` 泄漏（抖动/粒子相位确定）。
- **风险点**：有状态粒子/命中停顿必须由事件时间戳或视图轨固定（见 §2.8）；HUD/UI 默认不出现在影片中（仅可选字幕层）；跨 GPU/驱动逐像素一致只能同机同驱动（草案 14 §7.2:519）。

### 3.6 预算归属（不碰模拟 hot path）

- **模拟 tick 内**：0 新增（I-06 不进入 8 阶段、不新增 `SystemId`）。唯一共享的是 `HASH`/`SAVE` 的低频点（400 tick）——关键帧复用同一边界，不额外做全图哈希；**禁止每 50 tick 全图 `world_hash`**（M-08-2）。
- **回放/分支/导出**：都属于「回放会话/无头任务」，不占 `BUD-EVT` 0.10/0.15 ms；若 `wb_app` 在自动存档点同步编码关键帧，走草案 12 的「阶段 8 后暂停世界写/后台线程」；2048² 的 325–390 ms 必须后台 + 进度。
- **基准项**（提议进 13/26 基准表、状态 `[待实测]`）：`bench_branch_from_keyframe`（1024²：load+branch save ms、`base_state_hash` 相等）、`bench_seek_replay`（从最近关键帧重放到 T 的 ms，间隔 25/50/100/400）、`bench_film_export`（300 帧 PNG 端到端 ms、MiB）、`bench_timeline_query`（10 万事件，`person_timeline`/`cause_tree`/`by_tick` 查询 µs）。

---

## 4. 原型验证计划（最小可跑，1–2 个）

> 原则：不新建游戏，不改 `prototype/save-bench` 既有代码（只读参考）；新原型目录建议 `prototype/time-machine-bench/`（独立 Cargo、纯 std 或复用 save-bench 模块；Rust 1.100.1，target 放 `E:\rust\target-tm`，不写 C 盘）。原型只验证**最不确定的两件事**：分支确定性/对比，与时间轴查询/导出节奏。所有数字标 `[原型实测·开发机]` + `[原型未迁移]`。

### P1：`branch-from-keyframe` 确定性分支 + 基线等价 + Diff（优先）

**目标**：在 save-bench 的合成世界与 NWRP 基础上，证明「从任意 tick T 创建分支」满足：基线逐字节等价、原存档隔离、分支可独立重放验证、首个差异可定位、成本可量。

- **范围（可在一个 800–1,200 行 Rust 原型内）**：
  1. 合成世界 512² 与 1024²（复用 save-bench 的合成地形/实体/命令；带 6–10 条命令类型如 `RaiseElev/WaterFlood/PaintBiome/Spawn/Kill/PowerMeteor`），初始快照 + 每 400 tick 全量关键帧、每 100 tick delta 关键帧（可选）。
  2. 母世界从 tick 0 跑到 tick 4,000，在 tick 1,600 触发「陨石」命令（父线）；生成母世界 NWRP（记录命令）。在 tick 1,600 之前（如 T=1,200）保存基线。
  3. **Branch(T)**：读档九步加载 T 的快照 → 新 `world_id`、`epoch=0`、`seq=0`，`world_seed` 保留 → 写 `branch_meta` 到 meta → 保存为 `branch_if.wbsv`；子线不施加陨石命令，继续跑到 4,000。
  4. 断言：
     - `base_state_hash(branch@T) == base_state_hash(parent@T)`（不依赖身份字段的规范化哈希；测试 `world_id` 不同而 `base_state_hash` 相同）；
     - 母世界文件字节在分支创建前后完全不变（读前后 hash + mtime/size 断言）；
     - 子线两次独立运行（或从分支关键帧重放）最终 `world_hash` 相同；分支 NWRP `--verify` 通过；
     - **first_diff**：在 T 之后到 tick 1,600 之间两线 `base_state_hash` 相同（若子线与母线在 1,600 前命令相同）→ 首个不同检查点 = 陨石命令后的最近 400 tick 检查点；在 `PartsHash` 中 `terrain` 部件先不同；若把「陨石」换成 `Spawn`，则 `roster` 先不同；
     - `BranchDiff` 摘要在 4,000 tick 时给出人口/聚落/事件数差异（确定性的、与手工统计一致）。
  5. 成本量测：T=1,200 / 2,400 / 3,200 的分支创建时间（load 九步 + save 编码）、`branch_size_bytes`、`base_state_hash` ms、first_diff ms、`seek` 到 T 的时间（从最近刷新的全量/100 tick delta/重放）。
- **验收（建议阈值，原型阶段只记录不阻断）**：
  - 正确性：上述 5 条断言全过；`world_hash` 往返相等；损坏/篡改分支档按 load 九步拒绝。
  - 性能（`[目标]`）：1024²/20k 分支创建 ≤200 ms（含编码+哈希，标量 BLAKE3 原型可能 ~100–150 ms `[推算]`）；`base_state_hash` ≤5 ms（不含全图地形时按已算 RLE/平面缓存）或复用 `world_hash` 部件。
  - 输出 `results/*.json` 与 README，登记 EV-P（如主进程批准）。
- **对应概念**：TM-04 分支、TM-05 分支对比、TM-12 调试器；顺带验证 TM-08（片段回放）与 TM-09（失败博物馆）的底层切片。

### P2：时间轴索引、因果链查询与「帧导出」节奏（次优先）

**目标**：在无模拟（或轻模拟）条件下证明时间轴/因果查询与离屏导出的可行性、延迟与体积。

- **范围**：
  1. 合成 `EventLog`：10 万条 `HistoryEvent`（32 类 `EventCategory`、`cause_event_id` DAG、`importance` 0–100、`actors`/`place/payload`）＋ 编年史 2,000 条；建 `by_tick` 桶（100 tick）、`by_actor` CSR、`children` 索引、`cause_tree/ancestors/consequences`（`QueryBudget=256`）。
  2. 测：`person_timeline`（单人多事件，目标 <5 ms，草案 22:1109 为 100 万事件目标 <5 ms）、`cause_tree` depth 8、`by_tick` 区间查询（100 年）、`TimelineIndex` 构建时间与内存；`ChronicleEntry` 自动书签抽取（Permanent/Important → Bookmark）10 万事件下的 ms。
  3. **帧导出节奏**：用 CPU 软光栅（或直接渲染简化色块图，如 640×360）生成 300 帧（10 s@30 fps）并写 PNG（可用 `png` crate 或自写最小编码器）；测渲染 ms/帧、PNG 编码 ms/帧、总耗时与输出 MiB；验证「同一帧两次生成逐字节一致」。
  4. `seek` 模型验证：模拟「每 400 tick/100 tick 关键帧索引 + 最近关键帧重放 N 步」的查找与耗时（用 save-bench 的极简 step 0.399 ms/tick 或直接 mock 4 ms/tick 仅作上限表），输出 §3.4 表格的实测/校验。
- **验收**：查询延迟记录（目标：`person_timeline`/`cause_tree` 10 万事件 ≤5 ms；`by_tick` 区间 ≤2 ms）；300 帧导出总耗时 ≤30 s（8T）/≤90 s（1T）`[目标]`；同帧两次逐字节一致；`wbnotes.json` 读写往返。
- **对应概念**：TM-01/02/03/06/07/10/11/13/14。

**原型不做的事**：不做 UI 控件；不做 LLM 旁白；不做 Remix 编辑器；不改 `wb_sim`；不实现真实生产 `wb_save`（已有 save-bench 的简化口径）；不测跨平台 `DetL2`（需要双平台机，列 nightly）。

---

## 5. 开放问题与风险

| # | 风险/开放问题 | 影响 | 缓解/处置建议 | 状态 |
|---:|---|---|---|---|
| 1 | **存储膨胀**：每分支 6–10 MiB、每关键帧 6–8 MiB@1024²、100 年全量关键帧 0.6–0.8 GiB；用户不断分叉 | 磁盘/加载菜单/备份变慢 | 默认只保留「最近窗口＋稀疏全量」；分支配额与占用显示；默认关闭 delta 保留；关键帧与自动存档复用；`ledger_retention=Full` 仅高存储模式；可选内容寻址去重（P2） | `[估算]` 见 §3.2–§3.3 |
| 2 | **拖动延迟**：没有 25 tick 级关键帧时 seek 需重放 ≤100–400 tick（0.2–1.6 s） | 体验「拖了不跟手」 | 拖动仅预览缩略图/统计；松手后台精确对齐＋进度指示；近窗口 delta 关键帧；接受「跳年」级延迟 | `[推算]` §3.4 |
| 3 | **确定性边界**：跨构建 `build_hash` 不符、跨平台未过 `DetL2`、`data_hash/rule_hash` 变化、Mod 更新 | 回放/分支无法重演或结果不同 | 沿用 12 §7.5 三档（拒绝/警告禁回放/提示）；分享码携带全部指纹；验证后标注「已验证（同构建）」；不承诺跨构建 `DetL1` | 已有规则 |
| 4 | **防作弊/伪造分享码**：无服务器无法证明「这是原版 100 年成果」 | 排行/成就误导 | 「已验证」徽章仅在全检查点 `--verify` 通过后给出；分支/Remix 默认不计主线成就（产品裁决）；不建服务器排行 | 待裁决 |
| 5 | **联机兼容**：分支/回放任入锁步会破坏 `epoch/seq/StateHash` | P2 锁步失步 | 明确拒绝 `world_id`/`epoch` 不匹配；不新增 `NetMsg`；观战/回放走本地文件；联机回放作为素材但不回灌 | 契约已定（NET-01） |
| 6 | **`tick` 不回退 vs 玩家「倒带」预期**：玩家可能期待「实时撤销世界」 | 产品预期落差 | UI 文案区分「回放（看过去）」「分支（开新世界）」「撤销（只撤玩家编辑）」；D 路线驳回；高光集锦解释为「重播刚才」 | 见 §0.1 |
| 7 | **`world_hash` 含 `world_id`**：分支基线无法直接与母世界同 tick 哈希比较 | 分支验证/对比误报 | 提议 `base_state_hash`（排除 `world_id/epoch/seq`）或 `PartsHash` 分组明确；走 R0 变更 | 待变更 |
| 8 | **表现层不确定性**：`FxEvent` 不入档/不入哈希；粒子/命中停顿/震屏/有状态粒子在回放/导出时未必一致 | 影片逐像素复现失败、回放「观感」不同 | 无状态着色器粒子 + 固定 `display_time`；有状态特效由事件重导或录视图轨（NWRP kind=10/侧车）；导出前关阴影/后处理或固定画质档 | `[待验证]` |
| 9 | **因果误读**：把主因链当唯一原因，或把分支结果当「必然」 | 叙事误导 | UI 标明「主因/证据集/记录的原因」；分支对照标题用「差异」；每个断言附 `EventId` | 原则 |
| 10 | **ColdFold/账本预算**：100 年冷账本压后 5.8–11.5 MiB 超默认档 8 MiB 门禁，`ColdFold` 后老事件不可逐条查 | 时间轴/分支对比在远年只能看摘要 | 时间轴显式显示折叠标记；分支对比限于 `Permanent/Important` + 折叠摘要；提供高存储模式 | 草案 22 §10.5 |
| 11 | **2048²/压力档**：全量关键帧编码 325 ms＋写 64 ms > 100 ms tick 槽；分支 25–32 MiB | 卡顿/磁盘 | 异步后台编码；默认 2048² 不自动录制关键帧或只保留每 2 年；分支创建显示进度；压力档禁多分支 | 草案 12 §6.4、save-bench #8 |
| 12 | **Remix 的内容/Mod 不确定性**：Mod 状态进 `mod_data`、未知命名空间保留、Mod 自取随机须用分配 `SystemId` | 回放不可验证/分支漂移 | Remix 必须记录 `ModPin` 集合、`patches`、`mod_data` 哈希；不一致拒载；Mod 违反随机规则时不承诺确定性 | R0 SAVE-17/19/20 |
| 13 | **时间胶囊/批注的持久化**：侧车文件不在存档/回放包里会丢；入档又要改 R0 段/编码 | 体验割裂/迁移负担 | 首版侧车 + 分享包打包；若采纳再走 R0「新可选段 23」或 14C 派生区（不入哈希、入 `file_hash`） | 待变更 |
| 14 | **UI 线程卡顿**：拖动/对比/查询直接查 `EventLog` 冷段（zstd 解压） | UI 掉帧（R0 BUD-VIEW ≤1 ms） | 全部查询走后台/缓存分页；`QueryBudget` 限 256；时间轴统计预先桶化；`by_tick` 热建 | 见 §2.7 |
| 15 | **导出编码器/包体/许可**：内嵌 WebM/GIF 编码器增加依赖与许可审查 | 包体/合规 | 默认 PNG 帧序列；可选调用外部 ffmpeg（不随包分发）；GIF 仅可选且需调色板量化 | 待裁决 |
| 16 | **性能数字诚实**：save-bench 的 0.399 ms/tick 只是极简移动，不代表生产 AI；`world_hash` 23.2 ms 是标量 BLAKE3 | 误当预算 | 所有 I-06 成本只引 EV-P 原数并标 `[原型未迁移]`；新基准入 `wb_headless bench` 后才升级戳记 | 纪律 |

---

## 6. 辩论题清单（≥8；供 `debate.md` 正反方使用）

1. **要不要做 A（回放观看）而不是「多存几个自动存档 + 暂停观看」？** 正方：时间轴/因果高亮/跳转是质变体验，草案 11 §3.3 已经承诺了事件跳转；反方：自动存档＋观察器已能覆盖 80% 需求，时间轴投入 3–5 人周与 UI 复杂度是否值回票价？需要的数据：玩家「回看」行为假设、UI 预算、回放 step 实测。
2. **B（If-分支）应是 1.0 主线功能还是 1.0 后的「高级模式」？** 正方：它是本作与 WorldBox 差异化的核心叙事卖点，且实现只复用 `wb_save`；反方：存储/分支管理/防作弊/成就口径都是一等公民问题，1.0 前应保核心闭环。需要的数据：§3.3 分支占用实测、目标用户访谈/同类产品证据。
3. **分支默认保留 `world_seed`（受控反事实）还是重掷种子（新世界 Remix）？** 正方（同种子）：只有同种子才能把差异归因于玩家命令，符合「如果那时没降下陨石」；反方（新种子）：玩家可能想要「如果世界从一开始就没有这个大陆」；需要的数据：两种模式各自的分叉变体数、可解释性；建议双选项但默认同种子。
4. **关键帧策略选哪种（Pareto）**：全量关键帧（每 1 年 / 每 10 年）vs delta 关键帧 vs 仅存命令日志按需重放 vs 按需内容寻址去重？正方（delta/去重）：拖动体验好、省盘；反方（仅命令日志）：实现最简、存档最小、无关键帧同步成本，接受 `跳年` 1.6 s 延迟；需要的数据：§3.2–§3.4 实测、10/20 年世界规模下的真实 dirty 字节。
5. **D（实时倒带）是否应彻底驳回，还是用「最近 30 秒高光重播」吸收？** 正方（吸收）：玩家有「重来」直觉，输入回放+检查点做 30 秒重播成本仅 1–1.5 人周；反方：重播≠倒带，容易让玩家误以为世界被回退；需要的数据：实际事件频率（神力/战斗触发后的重播意愿）、环形缓冲内存。
6. **时间轴/回放/分支是否应严格留在 `wb_app`/`wb_headless` 外挂，任何情况下都不进 `wb_sim`？** 正方：守住 8 阶段与依赖方向、回放零风险；反方：影视/截图需要模拟内在的「表现时钟」支持时可能被迫开洞（如 `FxEvent` 录制、`Paused` 状态）；需要的数据：实现 P1 原型后看是否真的零改模拟。
7. **编年史影片要不要接 24 章 LLM 旁白？** 正方：LLM 能把「第 287 年，灰烬王国在……」讲成史诗，传播力强；反方：默认 `--no-llm`、录制复现约束、成本/内容治理、旁白可能胡编（幻觉）；需要的数据：24 章 `NarrativeTask` 预算与模板质量评估、带/不带旁白的影片留存对比（假设）。
8. **分支/Remix 是否应禁用主线成就/统计，如何界定「作弊」？** 正方：允许任意分支等于无限重来，排行榜/成就失去意义；反方：单机沙盒玩家不该被惩罚，标注即可；需要的数据：产品定位（是否有在线排行/成就系统）、分享码验证率。
9. **联机回放能否用来「分支」？观战者能否从锁步回放中导出并二次创作？** 正方：锁步命令日志即回放素材（草案 23 §2.6），天然开放；反方：多人回放含其他玩家命令/隐私、Mod 版本矩阵复杂；需要的数据：联机回放的录制格式与权限设计（P2 后才明确）。
10. **P1/B 分支基线的相等性用什么口径证明：`base_state_hash`（新增纯函数）还是 `PartsHash` 逐部件相等？** 正方（新增纯函数）：干净、可读、可复用；反方（`PartsHash`）：不新增契约、save-bench 已实现；需要的数据：`PartsHash` 是否包含 `world_id`/`clock`（若含则需拆分）；原型 P1 验证。
11. **书签/批注/时间胶囊是「侧车文件」还是「进存档/回放容器」？** 正方（侧车）：零契约变更、零哈希影响、可丢失不致命；反方（入档/入包）：分享/迁移/备份才不丢、防止不同步；需要的数据：分享包使用频率、R0 新段迁移成本。
12. **2048² 档位是否应默认关闭「时间轴关键帧/多分支」？** 正方：单步 8 ms、整档 25–32 MiB、关键帧 325 ms，成本线性放大 4–16×；反方：大档玩家最需要「长历史」；需要的数据：2048² 占玩家比例假设、真实关键帧/分支耗时实测、是否可后台。
13. **影片导出是否需要内置编码器（WebM/GIF）还是仅 PNG 帧序列 + 外部工具？** 正方（内置）：玩家一键出片、传播顺滑；反方（外部）：许可/包体/平台（Steam）与维护成本，PNG 序列+社区工具足够；需要的数据：目标平台包体预算、编码库许可、输出体积实测。

---

## 7. 参考来源（本地锚点 + web_refs/idea-06）

**本地蓝图/契约**
- `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1：§1 `C-01`（16 B 热层/暖层/`INV-09`）、§2 `C-02`（8 阶段、`SYS-0082 CHRONICLE`/`0084 NARRATIVE`/`0086 HASH`/`0087 SAVE`/`0089 STORY_SIFT`、`WHEEL-01` 4096 桶、`HASH-01` 随机派生）、§3 `C-03`（crate 分层、`TYPE-15/16/17/18/19`、`SAVE-00..22`、`NET-01`）、§4 `C-04`（`STG-SUM`、`BUD-EVT`、`BUD-VIEW`、`MEM-06`、`GATE-03/05/11/15`）、§5.3 变更流程。
- `synthesis/blueprint/SHARED_CONTEXT.md` §5–§14（尤其 M-08-2 `StateHash`≠`world_hash`、M-08-4、M-08-5、T-20 调试面）。
- `synthesis/CONFLICT_ADJUDICATION.md` D-02、D-04、§F、§E。
- 草案 12《确定性存档与重放》：§5.1 三缓冲、§5.3 命令/回执/作废、§6 容器与段表、§7 读档九步/迁移、§8 `world_hash`/`PartsHash`/`HashCadence`、§9 `History` 不可变页、§10 回放/NWRP v1/`.wbd`/外部输入。
- 草案 22《宏观历史与涌现叙事》：§1 `HistoryEvent`/`EventLog`、§2 因果链/`ScheduledOp`、§3 编年史分层/裁剪、§4 `ObserverView`/1 跳投影、§5 重要性、§6 `STORY_SIFT`/`StoryCard`、§9 容量、§10 段 14/`ColdFold`、§11 测试。
- 草案 23《多人联机与Mod架构》：§2.3 周期校验/`PartsHash`/失步、§2.4 快照 cut-over、§2.5 时间控制、§2.6 复用矩阵、§2.7 `NetMsg`、§6 版本/存档/哈希。
- 草案 24《LLM叙述层可选架构》：§5 录制/回放/`test_mode`、§6 成本/降级/预算（`--no-llm` 默认）。
- 草案 14《测试与验证策略》：§2.3 `FirstDivergence`、§5 回放确定性矩阵 D1–D11、§7 截图回归容差。
- 草案 11《UI与图标设计规范》：§1.4 速度条、§3.2 所知 vs 世界事实、§3.3 经历时间线/事件跳转、§7.3 快捷键、§7.4 隐藏界面、§7.5 撤销、§6.3 减少动效。
- 草案 10《渲染与像素美术》：同帧条件（:92）、取帧按累计毫秒（:519）、PF-08/PF-15/PF-24、`hit-stop` 只作用表现层（:644）。
- 草案 13《性能工程与基准》、草案 25《美术素材规格》、草案 26《Demo 与逻辑验证用例集》。
- `synthesis/blueprint/prototype-results-save.md`（save-bench 全部实测与 10 条差异结论）、`prototype/save-bench/`、`prototype/net-loopback-bench/`、`synthesis/blueprint/evidence-ledger.md`（EV-P05/P14/P15/P16/P17/P18/P19）。

**外部来源（2026-12-17 抓取，原文快照见 `web_refs/idea-06/`，详见 `SOURCES.md`）**
- Wikipedia「Game replay」：回放用途（回放复盘）、录制方法分为视频捕获与**输入捕获**（后者文件体积小得多）（`replay-videogames.html`）。
- Glenn Fiedler《Deterministic Lockstep》（Gaffer On Games，2014-11-29）：只发送输入而非状态；「确定性 = 逐位一致，可对整帧状态取校验和」（`gaffer-lockstep.html`）。
- Wikipedia「Lockstep protocol」：需等待所有参与方的承诺/动作、延迟受最慢者制约；异步变体（`lockstep-protocol.html`）。
- Wikipedia「Saved game」：模拟器「保存状态（save state）= 把被模拟程序的内存写到磁盘」；确定性种子 PRNG 被用来防止读档刷随机（`save-state.html`）。
- Wikipedia「Tool-assisted speedrun」：save states 与**分支（branches）**、可重录模拟器、用输入作为熵的 luck manipulation（`tas.html`）。
- Dwarf Fortress Wiki「Legends」：在已生成世界中查看地图、各文明与人物历史，按时代浏览事件编年，支持 XML 导出与第三方可视化（`df-legends.html`）。
- Wikipedia「Braid」「Prince of Persia: The Sands of Time」：时间倒带作为核心机制（`braid.html`、`sands-of-time.html`）。
- Wikipedia「Detroit: Become Human」：章节内/后可见的流程图（flowchart），可回到某些时间点重选（`detroit.html`）。
- Wikipedia「Outer Wilds」（22 分钟时间循环）、「Return of the Obra Dinn」（Memento Mortem 重现死亡时刻、日志本推断因果）（`outerwilds.html`、`obradinn.html`）。
- Wikipedia「Virtual photography」「Demo (gaming)」（拍照模式与引擎内演示）（`photo-mode.html`、`demo-gaming.html`）。
- Wikipedia「Record and replay debugging」、rr-project.org：录制一次、确定性地重放任意次、反向执行（时间旅行调试）（`record-replay-debug.html`、`rr.html`）。

---

*本报告为 I-06 的 exploration 阶段产物；结论「推荐 B 分阶段、C-lite 延后、D 驳回」为探索建议，最终以主进程裁决 `verdict.md` 为准。*
