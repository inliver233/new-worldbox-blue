# 专题 20 附录：43 项目避坑/局限逐项摘录、锚点回读记录与工程模板

> 配套主文：`synthesis/themes/20-engineering-pitfalls-community.md`。本附录为主文“证据地图/避坑清单/测试策略”的原始素材与补充模板，所有摘录均来自 `reports/*/SUMMARY.md`、`reports/*/REPORT.md` 与 `repos/*` 回读；未运行任何项目。

## A. 43 份 SUMMARY 的“避坑/局限/成熟度”逐项摘录

### A1. 核心相关项目（主文证据地图之外）

- **03-worlds**：行政成本赋值覆盖（`PolityProminenceCluster.cs:78-88`）；文化 Merge/Unmerge 不守恒（多文件 TODO）；`ExactPopulation` 是 float；无真正语言演化，事件消息 10 秒淡出且不入档（`EventMessagePanelScript.cs:15-47`、`World.cs:2272-2285`）；局部流域重算未接线；0.3.3/0.3.4 双栈 Mod 并存。成熟度：单提交快照，未运行 Unity。
- **04-songs-of-foss**：README 与代码不一致（称无世界生成器实际有 `libSOTE.dll` + Lua 管线）；DLL 固定地址 `VirtualAlloc(0x8000000000, 0x5000002000)` 仅 Windows；`tmp_bool_1/tmp_float_*` 隐式暂存区复用；静态阅读见多处疑似缺陷（覆盖累加、邻居重复、条件写错、字段错位）；性能陷阱（100 轮全图扩散、百万 Lua 表逐格、线性取最小、整张 1230² 纹理重建）；运行期未种子化 `love.math.random`，存档不含 RNG 状态与版本号。成熟度：无 CI，提交史仅 1 条。
- **05-stella-dei**：分块并行对 `newTemperature[邻居]`/`newWaterMass[目标]` 读改写无同步；`lifeformsLock` 重入死锁 `[推断]`；`getNearestPointTo` O(N) 每兔每 tick/相机/鼠标；模拟内嵌 GL 无法无头；107 处 TODO，地质/陨石/OpenCL 死代码；存档硬编码 `saves/abc`、无读档、Load/Settings 空壳。成熟度：未编译运行，README 愿景与源码不符。
- **06-rim-rs**：`Sim` 60+ 字段、`sim.rs` 4,258 行、线性 `pawn(id)`/预留表、每次 `think_for` 重建 Vec；`DefId` 存表下标、`SAVE_VERSION=1` 无迁移、指纹只含 defName；308 处 `COMPATIBILITY TODO`；差分录制件不在仓库、`docs/research.md` 未发布；`ui/mod.rs` 字体路径硬编码 `C:/Windows/Fonts`。正面：`unsafe_code="forbid"`、`COMPATIBILITY TODO` 统一前缀、`GameDefs` 引用校验 warnings。
- **09-goblin-camp**：`Game.cpp` 3,004 行、`NPC.cpp` 3,634 行、`NPC::Think()` 约 1,000 行；唯一单测只测 `Coordinate`；Python 2.7 脚本桥未纳入构建但配置仍在；UI 有 Patrol 按钮而 AI 无分支；`WAIT` 用 `Coordinate.x/5` 秒、`Entity::uid` 不回收、每格两个 `std::set`、每 tick 线性遍历堆积区、按需创建寻路线程。成熟度：未构建运行，Readme 与构建说明不一致。
- **16-veloren**：rtsim `CURRENT_VERSION=11` 升级即清空全部 NPC/关系/资源丰度；保存仍是主线程整对象克隆、60 秒一次并留 `TODO: Use slow jobs`；在线价格/人口不随玩家交易变化（`world/src/lib.rs:169-171` 空 tick）。正面：独立 rtsim 表 + Loaded/Simulated 提升降级、错峰 + 累计 dt、`SlowJobPool`。
- **17-project-alice**：`docs/rules.md` 是逆向笔记（28 处不确定措辞）；`docs/save_file_formats.md` 写 zlib 实际 Zstd；`docs/economy_design.md` 与现行经济脱节；固定上限写死 schema（省 17000/POP 300000/工厂 100000/国家 2000）；`compactable` 句柄删除即失效；函数内 `static` 缓冲；`ai_campaign.cpp:91` 宿敌条件疑似恒假；单人 alt 人口并行路径分叉风险。正面：单一 `dcon_generated.txt` schema、确定性矩阵、双实例逐 tick 校验、无头 CSV。
- **20-powder-toy**：legacy 双轨物理；`flood_water` 热路径每次 `new char[235KB]`；跨元素硬编码反应网（FIRE/SPRK/Simulation）；`portalp` 常驻 3.62MB；渲染线程每帧整份拷贝；`Simulation.cpp` 3,988 行；字段 `tmp/tmp2/tmp3` 全局复用无 schema；依赖顺序的隐性假设与跨平台浮点差异。正面：快照差分可逆、RNG 入快照、固定顺序可回放。
- **21-sandspiel**：`unsafe transmute` 把寄存器当枚举；`js_sys::Math::random()` 破坏固定种子；撤销/存档不保存 `winds/burns/rng/generation`；`paint` 写 `clock=generation` 而非 `gen+1`；`rand_int(1)==0` 恒真；`get_fluid` 读 `winds`、`set_fluid` 写 `burns`；RG16F 纹理按 RGBA 上传 `[推断]`；`update_acid` 的 `ra-60` u8 回绕；服务端 `validateUpload` 默认放行。测试仅 `1+1=2` 占位。
- **22-sands-of-rust**：浮点相等匹配 + 常量 512 规则循环上限约 255；CPU 参考实现两相位 vs GPU 四相位已漂移；`timeStep` 浮点累加 `mod 4` 失真 `[推断]`；无 `readPixels`/存档；无许可证。
- **24-alien**：每 tick 同步 GC 判定（`cudaDeviceSynchronize` + D2H）导致 GC 不能入 CUDA Graph；静默失败与未检查返回（`tryAddEntry`、`getConnectionIndex` 返回 0、`HashMap` 只探 10 步、`processSpawnedSeeds` 用 `return` 而非 `continue`）；`ObjectGrid` 链硬上限 10；`applyCataclysm` 内核体全注释但 API 仍暴露；随机来自主机 `rand()` + GPU 原子游标不可复现。正面：Desc/运行时分层 + 设备原子稳定 ID、CUDA Graph 缓存键、显式守恒账本。
- **25-fantasy-map-generator**：SVG-as-database 历史；`.map` 每系统一行 + 固定下标、废弃下标留空占位；全局替换 `Math.random = Alea(seed)`；Keep/Risk/Resample/管线四套重建路径漂移；无 Web Worker 边界。正面：245 测试文件 + Playwright、图层注册表、内容哈希、统一 Dijkstra 生长内核。
- **26-worldengine**：`Step.plates()` 把 include 标志全置 True；8 个 `is_applicable()` 未调用；`permeability` 无消费者；`"bare rock"` 无注册类；全局 RNG + PyPlatec 跨平台不一致；`GenerationData` 参数不持久化；版本字段只写不读；`river_sources` 近 O((WH)²)、朴素 A* 线性开表；README 宣称雨影未实现、`draw_precipitation` 彩色模式画湿度。
- **35-dfhack**：轮询启发式事件推导（`completion_timer` 与动作计时器双来源）会误报；`reportStr.find("severed part")` 未比 `npos`；性能文档写 `LUA_MASKCOUNT, 256` 实际 16384；临时 assert 与手工虚表布局依赖；旁路 `dfhack-*.dat` 无版本字段。
- **37-procgen-links**：无 LICENSE；检索命中 0 条 DF/Tarn Adams/Story Sifting；多数博客只抓首页；清单无元数据；作者自承“围绕 bug 调参”。
- **w01-gleba-itch**：闭源无源码；行星半径上限约 1.25–1.5 地球未测；气候分类不能纯纬度过滤、2 采样不够；不能把 SotE 的土壤/经济/宗教当作 Gleba 已有。
- **w02-stella-dei-itch**：实际耗时推进时间 `gameTime += updateTime*timeScale` 与物理步长脱节；`USE_OPENCL=false` 且 `.cl` 失同步；存档硬编码、不存生命体、无读档；把愿景写进商店页；devlog 承认忽视技术债。
- **w03-keeperrl-wiki**：新旧口径混写（王座 500 vs 800 金、Bridge 5 vs 20 木）；Bestiary 源自 2018 代码快照；半回合 + 3 档速度是历史包袱。
- **w04-widelands-site**：指针序/地址不得做逻辑决策；Lua 不做重计算；循环依赖死锁唯一解法是拆建筑回收；242 建筑/219 货物体量；Wiki 大量 Outdated/自相矛盾。
- **w05-ss14-docs-site**：旧 `AppearanceVisualizer`/StyleNano 被 `VisualizerSystem`/Sheetlet 取代；预测陷阱（每 tick dirty 大组件、忘 `ApplyingState`、Shared 里用 `IRobustRandom`、给纯服务端组件加 `[NetworkedComponent]`）；多页自认过时/占位。
- **w06-modloader-wiki**：`ItemAsset` 多库共用语义不一致；实例强引用可热替换原型（`AssetLibrary<T>::Add` 覆写不更新既有引用）；`oppositeArr` 单向、`birth` 为 [0,100]；`Reload` 勿重复 `Dictionary::Add`；开关按钮勿再加 `PowerLibrary::toggleOption`；Callback 静态性文档自相矛盾。

### A2. 核心项目（已在主文证据地图/避坑清单展开，此处只补局限）

- **13-widelands**：未编译/未运行；`SyncEntry` 精确打包格式、`SYNCREPORT_INTERVAL`、`RNG::write_state` 格式、`MapObjectSaver` 序号分配未逐行核对；`doc/sphinx` 的 `implementation.rst` 含过时类名/文件名。
- **14-space-station-14**：未深读客户端渲染/UI/音频与 RobustToolbox 渲染/XAML/网络底层；未逐文件精读 254 个 Server 子系统目录中的大部分；文中数字均为源码常量或注释（LINDA 1/5 耗时、Saltern 电网分层 1477/11/2/2/3）；`PauseUpdating` 并发竞态、回放文件是否为消息重放而非确定性重算、Mod 加载细节为 `[推断]` 或未验证；行号基于 commit `e283f8c…`。
- **18-cataclysm-dda**：未构建运行和采样；NPC 移动、游戏主对象、物品使用、地图生成数据与多数模组未精读；顺序原因、无网络层与随机数未存档均属推断。
- **23-thrive**：未运行游戏/测试/构建；性能数字为代码目标值而非实测；宏观/文明阶段为原型或数据定义；`StrictNicheCompetition` 平方设计动机、`AUTO_EVO_CHUNK_AMOUNT_NERF` 自洽性无文档；本地浅克隆 1 条提交。
- **07-keeperrl**：只读分析，未编译/未运行；性能结论来自代码结构与注释；`effect.cpp`/`fx_*`/`gui_builder.cpp` 等只做分段/检索；付费 `data/` 不在仓库；git 历史仅 1 个压缩提交。
- **19-citybound**：kay/compact/descartes/michelangelo 源码不在仓库；未构建/运行；`.git` 仅 1 个快照提交；`CorpusRule` 楼层索引 `ratio=n_floors/f` 疑似笔误、`major_axis_angle_rel_to_road` 未实现、多客户端协作无冲突合并。
- **08-dwarfcorp**：未编译/未运行；`.Milliseconds`、`CreatureAI.Chat:787`、`ChunkFile.Remap` 缺失类型落点、`VoxelType.ID` 跨平台顺序为静态分析；FNA 子模块未拉取。
- **10-project-porcupine**：纯静态阅读；缺陷均为代码推理；无性能实测；本地 git 仅 1 个提交；不覆盖迁移后仓库与其他 fork。
- **11-porcupine-fork**：未运行游戏或单测；无 CHANGELOG 与提交历史，“分叉新增”只能据 README/CONTRIBUTING/代码遗留；文档与代码不一致（Unity 版本、`Furniture.xml` 指引、占位版本号下载 URL）。
- **29-phos**：未运行任何代码/服务/LLM；运行时判断为静态推断；项目无测试，数据质量与文档一致性存在明显问题；README“147 国”是 brief 数，实际 160 国。
- **30-worldbox-llm**：未运行代码/测试/LLM；运行时行为为静态推断；README 与实现有偏差（JSON Schema 实为自然语言契约 + `response_format`；Ollama 兼容性；绝不中断推演）；浅克隆 1 提交。
- **31-neomodloader**：全部结论来自静态阅读；仓库无测试工程与基准；宿主 `Assembly-CSharp` 内部不在仓库；Workshop/Steamworks/BepInEx 自动安装/热重载降级未实测；版本治理空白（依赖只有 UID 无版本约束、`targetGameBuild` 未校验）。
- **32-worldbox-mcp**：第三方反射桥，非 WorldBox 源码；WorldBox 内部模拟频率/生成/AI/规则不可见；待真机确认 `load_world`/`bytes_b64`/`IsWorldLoading` 等；0.5.0/0.6.0 仅静态证据；文档与代码不一致（`GetTileCommand` 描述、`HttpListener` 描述、`/capabilities` 消费）。
- **33-zhulu-rebuild**：纯静态源码调研；多个 1,000–3,000 行大文件仅分段精读；已确认缺陷（快照 25 vs 23、`SplitEventsEnabled` 三方矛盾、`Offices.json`/`UiLayout.json`/`Traits.json`/`Locales/zh.json` 零引用）；无 LICENSE；原版 build 549 API 契约无法在仓库外验证。
- **34-worldbox-multiplayer**：不含 WorldBox 本体源码；未构建/运行；带宽/延迟/1000+ 单位/弱网未实测；文档与代码漂移（net8/Mongo vs net10/SQLite、端口 40441 vs 50001）；房主继承 epoch 推断；世界不持久化、无服务端防作弊、无登录限流、无自动化测试工程。
- **36-df-structures**：不含游戏模拟/生成/渲染代码；未运行 `codegen.pl` 或 DF；未逐行读 UI/冒险 XML；无 LICENSE；单提交浅克隆。
- **01-ashfolk**：单提交挤压快照；未逐行读渲染着色器/材质/模型/音频与 jobs 具体实现；确定性仅“同一 V8 内”成立；无实机跑游戏验证性能。
- **02-gaia-maker**：`src/ui` 20 个非核心文件仅检索；`tile-geom`、`bevy_asset_tar` 源码不可见；未编译运行；README 的“real physics”仅为量纲级近似；无季节/洋流/磷循环；自动瘟疫入口为空函数；仅一个 squash 提交、无 docs/CHANGELOG、无测试。
- **27-neighborly**：全程静态阅读；未运行代码/测试/性能；浅克隆 1 个归档提交；无 Story Sifting；文档多处滞后；关键缺陷未运行复现。
- **28-cultivation-world-sim**：不是元胞自动机/地理沙盒；无程序化地形/天气/流体/生态循环；无工具调用/反思闭环/确定性种子/回放；事件 finalize 才入库、传播仅 1 跳；规模上限由 LLM 预算决定；未运行仓库代码与测试。

## B. 锚点回读记录（本轮 `repos/` 核验）

> 方法：对每个候选锚点执行 `sed -n '<start>,<end>p' repos/<id>/<path>` 或 `grep -n` 定位；行号以当前快照为准，若与 REPORT 差 1–5 行（版本漂移）以本表为准。**格式说明（R2-20）**：本表沿用 `id/path:line` 写法，与主文 `project_id:path:line` 等价（`id` 即 `project_id`、路径相对 `repos/<id>/`；为省宽度，同项目后续条目省略 `id/` 前缀）。以下为部分关键回读的“命令 → 实际看到”：

1. `13-widelands/src/commands/cmd_queue.h:28` → `constexpr uint32_t kCommandQueueBucketSize = 65536;` 且注释“It used to be implemented as a priority_queue ... proved to be a performance bottleneck on big games”。
2. `13-widelands/src/logic/game.cc:883` → `// TODO(sirver): This is not good. Here, it depends on the speed of the computer and the fps if and when the game is saved...`（REPORT 写 878-881，当前快照偏移到 883-886）。
3. `13-widelands/src/ui/basic/panel.cc:427` → `// TODO(tothxa): This is overbroad locking. Should be refined...`。
4. `13-widelands/regression_test.py:178-181` → `--homedir={self.run_dir}` 与 `--fail-on-errors`。
5. `13-widelands/README.md:169-175` → `### AI-Generated Content Policy` 及“Please do not submit content generated purely or largely by ... AI/ML/LLM”。
6. `14-space-station-14/Content.YAMLLinter/Program.cs:81` → `ValidateInstance` 解析 `IPrototypeManager`。
7. `14-space-station-14/.github/workflows/build-test-debug.yml:53-61` → `Run Content.Tests` 与 `Run Content.IntegrationTests`。
8. `14-space-station-14/README.md:35-39` → `## AI-generated contributions disclaimer` 及三条例子。
9. `14-space-station-14/CONTRIBUTING.md:1-9` → 要求读 codebase conventions 与 PR guidelines，最后大改 2025-12-06。
10. `14-space-station-14/RobustToolbox/Robust.Shared/Timing/GameLoop.cs:162-222` → `maxTime = TickPeriod * MaxQueuedTicks`、`accumulator` 限幅、`while (accumulator >= tickPeriod)`。
11. `14-space-station-14/RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698` → `EntityQueryEnumerator` 持有 `Dictionary<EntityUid, IComponent>.Enumerator`。
12. `14-space-station-14/Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:121` → `TODO ATMOS: ... accounting for 1/5th of its time`。
13. `14-space-station-14/Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` → `TODO: Instead of querying ALL power components every tick...`。
14. `23-thrive/doc/testing.md:12-21` → 两类测试：xUnit code-only 与 gdUnit4 Godot tests。
15. `23-thrive/src/general/base_stage/WorldSimulation.cs:358-367` → `CreateEmptyEntity` 在 `Processing` 时抛 `InvalidOperationException`。
16. `23-thrive/src/auto-evo/AutoEvoRun.cs:57-60` → 注释“This does not make the entire Auto-Evo result deterministic.”。
17. `23-thrive/src/auto-evo/steps/CalculatePopulation.cs:67-69` → `// TODO: allow passing in a random seed` + `new XoShiRo256starstar()`。
18. `18-cataclysm-dda/src/flexbuffer_json.cpp:249` → `void JsonObject::report_unvisited() const`。
19. `18-cataclysm-dda/src/player_activity.h:54` → “The members in the following block are deprecated, prefer creating a new activity_actor.”。
20. `07-keeperrl/check_serial.sh:1-20` → `grep -o "SERIAL(.*)"` 后 `sort` 比较字段名。
21. `07-keeperrl/test.cpp:59-70` → `testTimeQueue()` 内整段 `/* ... */`。
22. `07-keeperrl/util.h:888` → `extern RandomGen Random;`；`main.cpp:354` → `Random.init(int(time(nullptr)));`。
23. `19-citybound/cb_server/main.rs:36-50` → `init::ensure_crossplatform_proper_thread(move || { ... })` 单回调；`cb_util/src/random.rs:42-44` → `Uuid::from_random_bytes(thread_rng().gen())`。
24. `08-dwarfcorp/DwarfCorp/World/WorldManager.cs:225-232` → `try { updateSystem.Update(gameTime); } catch (Exception) { }`。
25. `10-project-porcupine/Assets/Scripts/Models/Functions/Parameter.cs:242-255` → `foreach (...) { contentsJson.Add(...); return contentsJson; }`；`NeedState.cs:19-35` → `float needPercent = 0f; Need biggestNeed = null;`。
26. `11-porcupine-fork/Assets/Scripts/Models/Functions/Parameter.cs:195-208` → 同源 `return` 首键；`TemperatureDiffusion.cs:152-160` → `world.RoomManager.Count != diffusion.Length`；`PrototypeManager.cs:135-143` → `if (isInitialized) return;`。
27. `29-phos/backend/app/services/ai_service.py:868` → `"agreement_type": "trade|military|diplomatic|cultural|humanitarian|null"`；`game_engine.py:852-856` → 仅 `ally_state` 追加 `at_war_with`；`routers/game.py:54-60` → 旧 `/action` 调用 `process_player_action`。
28. `30-worldbox-llm/server.js:288-295` → `body.apiKey || process.env.DEFAULT_API_KEY`；`333-344` → `messages` 两条 system 注释“custom world prompt is NEVER merged into the format contract”。
29. `31-neomodloader/services/InstalledMod.cs:80-84` → `// NML cannot unload a mod, so disabling a loaded one takes effect at the next start.`；`api/ModDeclare.cs:225-230` → `IncompatibleWith` 注释“Not implemented yet”；`ModCompileLoadService.cs:1051-1060` → `CSharpCompilation.Create` + `deterministic: true`；`api/ModFeatureManager.cs:80-90` → `FeatureTreeNode`。
30. `33-zhulu-rebuild/Scripts/Core/ZhuluPatchRegistry.cs:56-70` → `Purposes` 字典；`DegenerateCityGuardPatch.cs:9-16` → v3 事故注释（字符串类型名 → 0Harmony → 五守卫空枪 → 人口 3000→300）；`Tests/TestRunner.cs:38-50` → `Main` 控制台测试入口；`ZhuluSaveCore.cs:55-70` → `Save` + `EnsureSchemaRegistered`；`ModifierPipeline.cs:48-60` → `Agg`/`AggSnapshot`；`ZhuluCompatibilityReport.cs:41-44` → 期望 23 分区自检。
31. `34-worldbox-multiplayer/src/Client/Mirror/MirrorManager.cs:155-159` → `Periodic full resync is DISABLED (0)`；`2310-2320` → `serializing EVERY actor to JSON every second saturated the channel`；`GameHooks.cs:618-625` → `Terraform_Prefix`；`687-702` → `SuppressFollowerDie_Prefix`；`src/Server/Net/GameServer.cs:327-340` → `OnMirror` 仅取会话/房间。
32. `32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40` → `the deadline is a queueing deadline ... Nothing here can interrupt the main thread`；`docs/game-api-notes.md:326-336` → HarmonyX/MonoMod.Backports 与 Newtonsoft 重载事故。
33. `36-df-structures/.github/workflows/check-type-sizes.yml:1-15` → `on: [pull_request]`；`tools/generate-type-size-comment.py:18-26` → `# special case: ignore if all of the changes identified are new types`。
34. `27-neighborly/src/neighborly/defs/defaults.py:758-762` → `requirements=[]`；`helpers/relationship.py:204-208` → `gameobject.get_component(SocialRules).add_rule(rule)`。
35. `28-cultivation-world-sim/src/classes/core/avatar/action_mixin.py:74-90` → `commit_next_plan`；`src/utils/llm/client.py:281-292` → `_get_semaphore`；`src/sim/simulator_engine/phases/social.py:7-14` → `def phase_handle_interactions(...)` 空函数体。
36. `01-ashfolk/docs/plan.md:67-68` → `frame.ts`/`FrameBuilder`/`frameBuffers` “three edits per frame field”；`685-694` → “No per-version save migrations.”；`biome.jsonc:44-60` → `overrides` 按路径配置；`generation-fingerprint.ts:45-60` → `generationFingerprint`。
37. `02-gaia-maker/.github/workflows/ci.yml:20-28` → `cargo check` + `cargo test`；`src/planet/sim.rs:95-99` → `rng: misc::get_rng()`；`src/planet/misc.rs:118-121` → `random_range((self.mean - self.d)..=(self.mean - self.d))`。
38. `04-songs-of-foss/sote/libsote/libsote.lua:125-140` → `VirtualAlloc(0x8000000000, 0x5000002000, ...)`；`05-stella-dei/src/simulation/planet.zig:466-472` → 注释“there could potentially be a data race ... barely noticeable”。
39. `06-rim-rs/crates/rimworld_sim/Cargo.toml:9-14` → 依赖列表无 Bevy；`sim/save.rs:8-10` → `saves cannot be moved between different Def data`；`92-100` → `fingerprint` 遍历 Def 名。
40. `09-goblin-camp` 行数：`wc -l Source/Util/Game.cpp` = 3,004；`Source/Entity/NPC.cpp` = 3,634；`NPC::Think` 起于 655 行。
41. `12-mindustry/annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60` → 读取并排序 revision；`BuildingComp.java:184-188` → `//TODO: this code is a legacy mess`；`ControlPathfinder.java:124-131` → `//TODO: very dangerous usage; accessed from the main thread; written to on the pathfinding thread`。
42. `16-veloren/rtsim/src/data/mod.rs:35-40` → `pub const CURRENT_VERSION: u32 = 11;`；`common/src/slowjob.rs:44-52` → `SlowJobPool`。
43. `17-project-alice/tests/determinism_tests.cpp:95-119` → `compare_game_states` 双实例比较 `checksum_key`。
44. `20-powder-toy/src/simulation/SnapshotDelta.cpp:5-25` → 双向差分定义；`src/common/tpt-rand.cpp:10-24` → `RNG::next`。
45. `24-alien/source/Engine/Impl/GarbageCollectorKernelsService.cu:25-32` → `cudaDeviceSynchronize(); if (copyToHost(_cudaBool))`；`Kernels/CudaNumberGenerator.cuh:112-130` → `getRandomNumbers_host`。
46. `25-fantasy-map-generator/src/model/graph/grid-generator.ts:30-34` → `Math.random = Alea(seed);`；`26-worldengine/worldengine/simulations/precipitation.py:31-45` → 只读 `temperature` 与自身噪声。
47. `35-dfhack/library/LuaTools.cpp:506-512` → `lua_sethook(L, interrupt_hook, LUA_MASKCOUNT, 16384)`；`library/modules/EventManager.cpp:1304-1308` → `if ( reportStr.find("severed part") ) continue;`。
48. `03-worlds/Assets/Scripts/WorldEngine/World.cs:2272-2280` → `AddEventMessage` 入队。
49. 许可证：`ls 36-df-structures | grep -i lic`、`ls 22-sands-of-rust | grep -i lic`、`ls 33-zhulu-rebuild | grep -i lic`、`ls 37-procgen-links | grep -i lic` 均无输出。

## C. 红宝书补充条目（49–60）

> 主文 48 条之外的补充，均为“项目群实锤 + 可直接迁移”的条目。

49. **性能开关/美化选项必须进存档** — `20-powder-toy` 的 `water_equal_test`/`pretty_powder` 等影响物理外观的开关被 `GameSave` 保存并在加载时适配；否则老存档回放变样。规避：任何影响规则的开关进入 `SaveHeader` 或规则配置分区。
50. **“上限”必须覆盖所有执行路径** — `32-worldbox-mcp` #68 只给主线程分支加 60 秒兜底，`load_world` 在首个 `await` 前同步读完文件，一个卡死读永久占槽，第 8 个把桥拖垮（`TODOS.md:22-33`）。规避：统一入口、每个阻塞路径都有界、超时与取消成对。
51. **权限/回合门要放在准入之前** — `32-worldbox-mcp` 被拒代理仍占槽（`TODOS.md:174-181`）；`kingdom_claim` 只过滤读不限制写。规避：`ctx.Require` 在取槽前；权限表区分读/写/管理。
52. **不要把“热重载”当默认能力** — `31-neomodloader` 热重载仅限 `[Hotfixable]` 非泛型非 async 方法，资源/资产覆写不更新既有实例引用；`w06` 实例强引用原型。规避：首版热重载只做“配置/数据表”级，代码级热重载列为 Nice 并明确限制。
53. **外部可控路径不得进主线程同步 I/O** — `32-worldbox-mcp` 曾接受任意绝对路径在主线程 `File.ReadAllBytes`，FIFO/字符设备把游戏冻死（`docs/game-api-notes.md:338-347`）。规避：路径白名单/有界读取/池线程 + 主线程只做游戏调用。
54. **文档/示例与统计要生成化** — `29-phos` README“147 国”实际 160、`.env.example` 与 `config.py` 漂移；`32` 工具数手写 6 处漂移 3 次。规避：统计与示例由脚本生成，CI `--check`。
55. **快照/对账周期要可配置且有预算** — `34-worldbox-multiplayer` 每 30 秒全量 `JObject.DeepEquals` 基线 CPU/GC 双高，改为预算轮转；`33-zhulu` 每 3 秒 `RehydratePipelineAll` 导致稳定度爆表。规避：全量对账低频 + 分档 + 预算 + 只对脏项。
56. **不可复现/静默失败必须有可观测替代** — `24-alien` 随机不可复现、静默失败；`02-gaia-maker` 无测试。规避：开发构建启用 `debug_assert!` 与断言计数，发布构建至少 `warn!` 限频；基准/回放用显式种子。
57. **默认难度/默认开局必须与“验收剧本”一致** — 前作 L-11：浏览器测试要求初始乡民 >5 万，掩盖默认开局错误；`founders-release-checks` 记录旧 Worker 测试。规避：测试阈值从 `01` 需求读取，不沿用旧脚本；官方入口剧本用默认参数。
58. **旧数字/旧构建不删除、只打戳** — 前作 `evidence-ledger` 与 PL-03：旧 V1 十年数字保留为“历史对照（旧规则）”，但禁止作为新基线；`research-prior-lessons` §4 审计出两套 bench 表与未找到依据的“9600 万”“SwiftShader 掉帧”。规避：每个数字带 `ID | 值 | 口径 | 构建 | 种子/步数 | 来源 | 状态`。
59. **不要把“测试数/文档字数/文件数”当进度** — 前作 L-11/L-12/L-13；`research-prior-lessons` §4 显示测试数 158→600 仍掩盖默认开局错误；`00-baseline-review` 指出 79,197 字草案有 27 冲突/24 GAP。规避：进度按“MUST 覆盖 + 门禁通过 + 可玩 demo 剧本”衡量。
60. **失败项目的教训要进“停止/回退”规则** — Citybound（作者自承忽视技术债、无测试、空壳决策链）、Porcupine 原版与分叉（半成品/死代码长期滞留）、Worlds（无持久历史）、LLM 原型（无持久化/无超时/无鉴权）、前作万象群岛（V1/V2 双轨、广度先于深度、换栈三次）。规避：每 M 写“回退条件 + 停止规则 + 换栈证据要求”（前作 PL-14）。

## D. 可直接复制的 CI/门禁检查表

### D1. `verify` 最小检查表（M0）

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo tree -p wb_sim` 无 `bevy/wgpu/winit`
- [ ] `cargo test -p wb_core -p wb_data -p wb_world -p wb_save`
- [ ] `wb_headless validate-content --strict`（内建内容 0 error、0 unread）
- [ ] `wb_headless scenario --seed 135 --ticks 2000 --compare-threads 1,8` 哈希一致
- [ ] `wb_headless scenario --seed 135 --ticks 1000 --save mid --load mid --ticks 1000` 逐字段一致
- [ ] `verify-agent-note-tree` 与 `verify-agent-note-format` 通过
- [ ] `gen-docs --check` 无脏 diff
- [ ] `check-anchors --ledger evidence-ledger.md` 全部锚点存在

### D2. 夜跑/发布检查表（V0 之后）

- [ ] `wb_headless longrun --seed 135,136,3271 --ticks 20000 --audit-vars 400` 四账平衡、工单龄 0、幽灵人口 0
- [ ] `wb_headless bench --seed 3271 --map 1024x1024 --speed 100 --wallclock 60` 输出 PL-17 全字段；同机同构建 P95 不回退
- [ ] 性能数字回链 `PERF_BUDGET.md`（v1.0）/`evidence-ledger.md`（v1.1 §7.2 EV-P01…P16）并带 `【原型实测·开发机】`/`[原型未迁移]` 状态戳（D-10、DR-06）；原型底稿 `prototype-results.md` 已产出 sim-core/script-bench，render-demo 未出数不得引用渲染数字
- [ ] `wb_headless migrate-samples --dir samples/saves` 旧档金样迁移通过；8 种损坏变体拒绝且原档字节不变
- [ ] 官方入口三剧本（first-minute / first-accident / first-year）通过并出截图/指标
- [ ] 干净机器/无网启动、真实 GPU 冒烟、兼容矩阵更新
- [ ] 依赖升级检查：`Cargo.lock` 变更单独 PR + 冒烟 + 许可证扫描
- [ ] 文档数字与 `evidence-ledger` 一致；新 Agent Note 通过校验

### D3. PR 评审清单（贡献者/审查者共用）

- [ ] 变更是否改变模拟结果/遍历顺序/阶段顺序/随机消耗？若是，附确定性/回放测试。
- [ ] 是否新增字段/配置/枚举？是否同时更新 schema、存档迁移、`validate-content`、测试？
- [ ] 是否新增全局可变状态/静态缓存/`unsafe`/`unwrap`？说明理由与边界。
- [ ] 是否新增空 catch/静默降级？改为限频告警或显式错误。
- [ ] 是否有性能预算评估（每 tick 成本、内存、分配）？
- [ ] 是否新增素材/音频/字体？许可证与来源已登记，符合 AI 政策。
- [ ] 是否更新 CHANGELOG/文档/Agent Note？
- [ ] 是否运行 `verify` 并附证据（日志/哈希/截图）？

## E. 报告回查清单（22 份 REPORT.md 的 §12 已读）

| 项目 | 已读章节 | 关键收获 |
|---|---|---|
| 13-widelands | §8、§9、§12、§13 | 13 条 CI、无头回归、确定性同步/回放、锁过宽与自动保存依赖 fps |
| 14-space-station-14 | §2、§7、§8、§9、§12 | 预算/活跃集/跨帧状态机、YAML Linter、分析器、LINDA 1/5 热点、依赖注入 |
| 23-thrive | §7、§8、§9、§12、§14 | 双测试栈、ECS 生命周期守卫、Auto-Evo 非确定、成熟度分层 |
| 18-cataclysm-dda | §2、§7、§9、§12 | 未读字段审计、旧档迁移、公共动作结构双轨、全局临时状态 |
| 07-keeperrl | §2、§7、§9、§12 | 扁平 248 文件、god class、全局 Random、注释掉的测试、check_serial 局限 |
| 19-citybound | §8、§9、§12 | 单线程 Actor、static mut、空壳决策链、夜间工具链、无测试 |
| 08-dwarfcorp | §8、§9、§12 | 空 catch、后台线程 GPU、静态全局、TypeNameHandling、双网格器 |
| 10-project-porcupine | §12 | JobQueue 先删后判、Parameter 首键、NeedState 死分支、每瓦片 GameObject |
| 11-porcupine-fork | §12 | 同源缺陷 + 新缺陷、67 TODO/22 FIXME、运行时 C# 编译 |
| 29-phos | §12 | 枚举契约漂移、只展示不生效、场景数据质量、无测试 |
| 30-worldbox-llm | §12 | 无持久化/超时/鉴权、双端 sanitize 漂移、全量替换状态 |
| 31-neomodloader | §12 | 硬编码 UI 路径、publicized 无 ABI、不可卸载、自动提权、静态状态 |
| 33-zhulu-rebuild | §12 | 补丁登记与回查、字符串类型名事故、快照 v5、空 catch 570、死配置 |
| 34-worldbox-multiplayer | §12 | 周期快照禁用、Follower 逐写入口、载荷不校验、epoch 推断 |
| 32-worldbox-mcp | §12 | 主线程 deadline、依赖事故、文档/代码不一致、真机矩阵 |
| 36-df-structures | §12 | 字段顺序布局、假 compound/union、尺寸 CI 盲区、无 LICENSE |
| 27-neighborly | §12 | 文档与实现不一致、requirements=[]、remove_social_rule、纯概率无冷却 |
| 28-cultivation-world-sim | §12 | 空壳相位、死配置、全局原型原地改写、LLM 成本随人口线性增长 |
| 01-ashfolk | §12 | 生成器变更坏旧档、V8 内确定性、手工牵线、帧三处同步、无性能/跨引擎测试 |
| 02-gaia-maker | §12 | FixedUpdate 自门控、OnceLock/ConstantDist、RON 漂移、无测试 |
| 06-rim-rs | §12 | 巨 Sim/线性表、DefId 下标、308 COMPATIBILITY TODO、字体硬编码 |
| 12-mindustry | §12 | 跨线程无锁、同步种子不保证、legacy 版本 if、256 队伍硬编码、存档全量写 |
| 17-project-alice | §12 | 文档与代码代差、硬编码上限、compactable 句柄、三条执行路径、static 缓冲 |
| 20-powder-toy | §12 | legacy 双轨、flood_water 堆分配、跨元素硬编码、portalp 常驻、整份拷贝给渲染 |
| 24-alien | §12 | 每 tick 同步 GC、静默失败、不可复现随机、ObjectGrid 上限 |
