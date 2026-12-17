# 33-zhulu-rebuild 精华提炼卡（ESSENCE）

> 每条按「机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点」组织。路径相对 `repos/33-zhulu-rebuild/`。

### 精华 1：补丁治理层——登记、隔离、屏蔽、回查「四件套」

- **机制**：`ZhuluPatchRegistry` 是全工程补丁唯一清单与唯一安装入口：反射扫描带 `[HarmonyPatch]` 的类/方法（按 `FullName` 排序保证确定性顺序），Id 取「外层+内层」防重名，`Purposes` 字典登记用途；`patch_mask.txt` 每行一个 Id 命中则不装（`#` 注释、未知 Id 告警）；`InstallAll` 逐项 `try/catch` 隔离并产出 `InstallReport{Total, Installed, Failed, Skipped, Failures}`；5 个手工项（`warfare/year_driver/save_sync/chinese_name/no_heir`）在 `BuildEntries` 显式列出（`Scripts/Core/ZhuluPatchRegistry.cs:56-109, 115-180, 183-207, 258-298`）。启动后 `ZhuluCompatibilityReport.Run` 用 `AccessTools` 检查关键原生方法存在性，并用 `Harmony.GetPatchInfo(method).Owners.Contains("zhulu.rebuild.kingdom_tabs")` 回查补丁真挂载（`Scripts/Core/ZhuluCompatibilityReport.cs:29-129, 211-233`）。`Tests/PatchRegistryTests.cs` 强制「每个补丁类都已登记、Id 唯一、手工项恰为已知 5 个、与程序集实际补丁逐一比对」。
- **为什么有效**：Mod/插件系统里补丁失败经常静默（签名变了、参数个数错、字符串类型名解析失败），线上表现为「功能时灵时不灵」且无法二分；登记表把「装了什么/哪个挂了/能否只关它」变成可查询事实，屏蔽清单使排障无需改代码重编译。项目自己的启示录是 F1：`AccessTools.Method(typeof(Actor),"setName",{string})` 参数个数写错导致补丁恒 null 潜伏一年（`Scripts/Naming/ZhuluChineseNamePatches.cs:22-34`）。
- **可迁移模式**：
  ```
  Entry { id, purpose, classType | installDelegate }
  InstallPlan = BuildEntries() - maskIds (+ unknownMaskIds 告警)
  for e in plan: try install(e) catch -> report.Failures
  StartupCheck: for (type, method, args) in CriticalTargets:
      found = AccessTools.Method(...) != null
      patched = Harmony.GetPatchInfo(m).Owners contains OUR_ID
  ```
- **边界与代价**：需要维护用途表（测试强制同步）；`Harmony.GetPatchInfo` 只证明「Harmony 登记了」，不能证明 IL 行为正确；属性式补丁仍依赖 Harmony 自身匹配，`internals` 目标必须手工 `Mount`（作者在 `ZhuluSavePatch.cs:14` 明确）。
- **对自研落点**：若自研引擎提供 Lua/C# 扩展或内部插件机制，第一件事就是做「扩展点登记表 + 启动自检 + 热屏蔽」；测试里把「新增扩展点必须登记」钉死。

### 精华 2：寄生宿主的「两级分帧年度驱动」

- **机制**：不在自己的 Update 里推进模拟，而是挂 `Kingdom.updateAge` Postfix，每国每年把 `k` 放进 `Dictionary<long, Kingdom> _pending`（同 key 覆盖合并，O(1)）；`Main.Update` 每帧调 `ProcessPendingKingdoms(4f)`，用 `Stopwatch` 计时预算 4ms **或** `MaxKingdomsPerFrame=8` 双停止，未处理完的留到后续帧（`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-29, 52-102`）。全局系统拆 `GLOBAL_PHASES=5`，`Main.Update` 每 3 秒 tick 执行一阶段，跨年后约 15 秒摊完（`ZhuluYearDriverPatch.cs:26-29, 211-275`；`Scripts/Main.cs:136-139, 169`）。跨年首次触发 `ZhuluYearEvents.RaiseYearChanged(year)` 给 UI 订阅（`Scripts/Core/ZhuluYearEvents.cs:13-47`）；暂停时宿主不调 `updateAge` → 不跨年 → 零开销。
- **为什么有效**：既有「每年每国恰好一次」的语义保证（覆盖合并解决 Queue 版跨年重复结算，`ZhuluYearDriverPatch.cs:20-22`），又把尖峰摊进帧预算；把「系统顺序」集中成一张显式表，依赖关系（归族先于继承、叛军厌战先于 return）一眼可见。
- **可迁移模式**：
  ```
  onYearTick(entity): pending[entity.id] = year   // coalesce
  every frame: foreach id in snapshot(pending.Keys):
      if elapsed >= budgetMs || processed >= maxItems: break
      pending.remove(id); runPerEntityPipeline(entity, year)
  every lowFreqTick(3s): if year changed: resetPhase, raise YearChanged
      runGlobalPhase(phase++ % 5)
  ```
- **边界与代价**：单个国家的处理不可抢占（预算只在国间检查），超大单国仍可能超时；系统必须幂等/可补完；`_pendingYear` 语义要求「跨年残留按旧年结算」。作者自述仍存在「城市太少可能永恒王朝、100 年后才战争常态化」等长线节奏问题（`逐鹿玩法速览.txt`）。
- **对自研落点**：自研引擎的「年度/月度」宏观系统同样应做「帧预算 + 双停止」的工作队列与显式系统顺序表；不要把年度结算写进事件回调里逐国随缘触发。

### 精华 3：单一数值修正管道与写时复制聚合快照

- **机制**：全部修正以 `ModifierPlan{SourceId, TargetKingdomId, Channel, Additive, Multiplicative, Priority, IsReversible, Reason}` 表示，语义固定为 `result = (base + ΣAdditive) × ΠMultiplicative`；`RegisterPlan` 按 `SourceId + Target` 去重幂等（`Scripts/Gameplay/ModifierPipeline.cs:7-23, 104-118`）。`EvaluateChannelMultiplier` 从 O(计划数) 线性扫描改为读 `AggSnapshot{Global, Kingdom}`：写操作在 `_aggGate` 锁内并置 `_aggDirty=true`；`RebuildAgg` 在锁内用私有字典按 (通道) 与 (通道|王国) 聚合后整体替换引用，读者无锁（`ModifierPipeline.cs:48-102, 163-197`）。通道名全部集中在 `ModifierChannels` 并标注语义、单位、原生消费方；乘算通道另列 `MultiplierChannels`（`Scripts/Gameplay/ModifierChannels.cs:8-52`）。原生消费端用 Postfix 读取并改写返回值或 `BaseStats`（`Scripts/Adapters/NativeModifierPatches.cs:37-249`；`CombatChannelPatches.cs:26-52`）。
- **为什么有效**：① 规则集中在「谁注册了什么常数」而非散落乘算，叠乘关系可解释（`Reason` 字段直接进 UI）；② 并发场景下 `getTaxRateLocal` 被非主线程调用，旧实现并发写 Dictionary 直接抛异常，写时复制 + 引用发布天然无锁读（`ModifierPipeline.cs:43-47`）；③ `default(Agg).Mult==0` 陷阱被注释提醒（行 83-84）；④ 开关关闭可逐字退回旧线性路径并配等价性测试（`Tests/ModifierPipelineEquivalenceTests.cs`）。
- **可迁移模式**：
  ```
  Agg { Add, Mult }   // initial Mult = 1
  snapshot.Global[channel] += Add; snapshot.Global[channel].Mult *= Mult
  snapshot.Kingdom[channel + "|" + kId] += ...
  eval(channel, kId, base):
      if cache: g = snap.Global[ch]; k = snap.Kingdom[ch|kId]
          return (base + g.Add + k.Add) * g.Mult * k.Mult
  ```
- **边界与代价**：`Priority`、`IsReversible` 当前未见消费 [归纳]；聚合语义只支持「同类求和/求积」，表达不了「取最大」「覆盖」等；失效必须覆盖全部写入口（注册/移除/修剪），漏一处读到旧值且难复现；全量重建是 O(计划数)，计划数大时需增量。
- **对自研落点**：自研的 Buff/政策/地形/科技修正建议第一天就建立这种管道与通道注册表，并配「缓存等价性 + 并发」测试；原生/底层消费点用统一入口读取，不直接改实体字段。

### 精华 4：快照即权威——Schema v5 分区注册表 + world_id 防串档

- **机制**：`ZhuluSaveCore` 保存时遍历注册的 `ISnapshotSection<TState>`（`SectionName`、`CaptureStates()`、`ApplyStates(dict)`），组装 `ZhuluSnapshotV5{Version=5, WorldId, SavedAtYear, Sections}`；每区载荷 `Dictionary<王国ID 或 "__global__", TState>`（`Scripts/Persistence/ZhuluSaveSchema.cs:10-39, 67-132`；`ZhuluSnapshotV5.cs:11-45`）。原子写 `.tmp` + `File.Replace`（失败回退删移），保存前轮转 3 代 `.bak.1/.bak.2`（`ZhuluSaveCore.cs:89-158`）；`SnapshotGzip` 用 gzip 魔数 `1F 8B` 自动识别新旧档（`ZhuluSnapshotCodec.cs:25-60`）。`world_id` 同时写入快照与宿主 `MapStats.custom_data`（反射 internal `map_stats` 字段），读档不一致则 `ResetAllSystems` 拒绝恢复（`ZhuluSaveCore.cs:200-209, 407-444`）。`strict_save=true` 时任何收集/写入失败抛 `ZhuluSaveBlockedException` 从 Harmony Prefix 上抛，阻止宿主保存残缺档（`ZhuluSaveCore.cs:45-86, 306-324`；`ZhuluSavePatch.cs:102-121`）。依赖倒置：Domain 实现接口、Persistence 注册，新增系统零改 SaveCore（`ZhuluSaveCore.cs:271-304`）。
- **为什么有效**：把「竖线串 + custom_data 为权威」的历史包袱彻底扔掉（`ZhuluSnapshot.cs:13-16`）；强类型 POCO 让 JSON 可读可 diff；缺失分区跳过、损坏分区隔离，单个系统坏数据不连坐；world_id 解决「读错档/新世界串档」这类最难查的持久化 bug。
- **可迁移模式**：
  ```
  interface Section<T> { name; capture() -> dict<string,T>; apply(dict<string,T>) }
  Save: for s in sections: snap.sections[s.name] = s.capture()
        atomicWrite(tmp -> replace); rotateBackups(3)
  Load: raw = firstReadable(main, bak1, bak2, bak)
        if version < 5: reset & new-world
        if hostWorldId != snap.WorldId: reject & reset
        for s in sections: if section missing: skip else deserialize & apply
  ```
- **边界与代价**：v4→v5 硬切不迁移；`StrictSave` 抛异常会让玩家「存不了档」，需要清楚日志与配置回退；作者也踩过「全量 25 分区已注册但自检硬编码 23」的漂移（`ZhuluCompatibilityReport.cs:41-44`），说明注册表与硬编码计数不能并存；Orthodox/Nomadic/Chronicle 仍把旧竖线协议作为分区内部载荷，是未完成的债（`OrthodoxMandateManager.cs:1896-1900`）。
- **对自研落点**：自研引擎存档直接采用「版本化容器 + 分区接口 + 注册表 + 原子写/备份 + 世界 ID」；并配 schema 往返测试（`Tests/SchemaV5Tests.cs`）与「缺失/损坏/旧版本」用例。

### 精华 5：纯函数规则层 + 可解释输出 + 标定注释

- **机制**：把核心公式从管理器抽成无状态纯函数并返回解释数据：`NoHeirResolver.Decide(NoHeirInput) → NoHeirDecision{Outcome, UsurpScore, CollapseScore, Reason}`（`Scripts/Domain/NoHeirResolver.cs:17-167`）；`WarScoreRules`（城市 15、首都 20、年 −1、击杀差÷2、白和概率公式，`WarScoreRules.cs:11-71`）；`OfficialRatingManager.CalcOfficialScore(7 参数)`（4 维混合 0.5/0.5 + 官职权重 + 分段线性 16/30/45/60 + 年龄修正，`OfficialRatingManager.cs:163-268`）；`EmperorTrackSampler.Shape/Condense`（`EmperorTrackSampler.cs:43-166`）；`ShiCandidateProvider.Classify`（`ShiCandidateProvider.cs:130-150`）；`FactionPoliticsManager.ShouldTriggerCoup`（`FactionPoliticsManager.cs:131-143`）；`Verdict/ScoreReign` 等。
- **为什么有效**：所有概率/评分都可被 `Tests/DomainTests.cs` 等直接断言；数值标定过程（v3→v6、P90 命中目标、失败信号、`[PLACEHOLDER]`）写在注释里，后续调参不会丢失理由；`Reason` 文本直接进史册、日志与 UI 的「主因/详细公式」卡片（`Scripts/Presentation/ViewModels/KingdomStateVm.cs:100-157`），玩家能理解数值为何涨跌。
- **可迁移模式**：
  ```
  input struct (facts only, no world refs) -> output struct { value(s), reason, grade }
  constants & weights at top with calibration notes & revisit signals
  UI card: { numeric, grade, mainReason, detailedFormula }
  ```
- **边界与代价**：真实系统里大量状态在字典/宿主对象里，需要采样适配层（`CollectInput`、`EmperorFacts`）；纯函数只覆盖判定/评分，落库与广播仍在管理器；部分标定参数仍带 `[PLACEHOLDER]`（`CorruptionManager.cs:79`、`FactionPoliticsManager.cs:76`、`WarGateway.cs:75`）说明尚未收敛。
- **对自研落点**：自研的继承、战争、考试、经济评分全部应「纯函数化 + 解释化 + 标定注释化」，测试直接喂边界输入；UI 每个数值都展示主因与公式，减少玩家「黑箱感」。

### 精华 6：可回滚开关（Rollback Flag）与旧路径共存

- **机制**：每个高风险优化/新机制都在 `ZhuluConfig` 有布尔开关，并保留关闭时的旧路径：`modifier_cache_enabled`（关→线性扫描，`ModifierPipeline.cs:167-183`）、`snapshot_gzip`（关→纯 JSON，`ZhuluSnapshotCodec.cs:20`）、`naming_manual_rename_capture`（关→不挂 `set_name` 补丁，`ZhuluChineseNamePatches.cs:29-38`）、`no_heir_resolution`（关→完全回原版，`NoHeirSuccessionPatch.cs:117`）、`abdication_enabled`（`ZhuluConfig.cs:37-40`）、`strict_save`、`ai_auto_policy`、`groundwork_enabled`、`keju_enabled`、`city_leader_enabled`、`diplomacy_enabled`、`tier_system_enabled`、`li_zhi_enabled`、`faction_politics_enabled`（`ZhuluConfig.cs:20-60`）；`Tests/FeatureFlagRoundtripTests.cs` 守护解析/写回契约。
- **为什么有效**：对「已发布 Mod/引擎」的线上问题，能一键退回已验证的旧行为而不必回滚整个版本；同时迫使新代码与旧实现结果一致（配等价性测试）；注释里的「回滚：删除本类并恢复各调用点即可」让临时开关有退出条件。
- **可迁移模式**：配置文件里每组新路径配 `xxx_enabled`；在代码分支点保留 `if (!flag) { oldPath(); return; }`；测试写「开关 true/false 结果契约」；上线一段时间且无回退需求后按清单清理。
- **边界与代价**：旧路径与新路径同时存在会增加分支与维护成本；开关多了以后组合爆炸；逐鹿的 `FeatureFlags.json` 与代码默认值已有多处不一致（`abdication_enabled`、`mandate_tick_interval`、`SplitEventsEnabled`），说明开关也需要单一事实来源与测试。
- **对自研落点**：自研模拟/渲染的关键优化都要配回滚开关与等价性测试；但开关默认值应从同一份 schema 生成，避免代码/JSON/注释三处漂移。

### 精华 7：双体制「同构数值 + 分流称谓」的文明模型

- **机制**：`KingdomCivilizationService` 是唯一权威：人类固定东方、兽人固定游牧；其他种族默认由 `WorldId|species|zlr_civilization` 哈希决定且玩家可改「未来新建」默认（`Scripts/Domain/KingdomCivilizationService.cs:38-58`）。体制判定有「主体种族 ≥60% 且样本 ≥4」才按固定种绑定的迟滞，防 50:50 混编国体制来回振荡导致国名互换（行 98-128）；缓存与固定种矛盾时即时自愈（行 66-84）；普通继承不改体制，只有叛乱转正/篡位走 `RebindByRuler` 按国民主体种族重绑（行 160-177）。两套爵位 `ZhuluTierService`/`NomadicTierService`、官职、科举、国策、党争共用同一套阈值/席位/数值，只换 trait id、称号、事件文本与少量覆盖（`PolicyManager.GetNomadicValueMult`、`FactionManager.GetFactionDisplayName` 游牧分支）。
- **为什么有效**：两套文化共享平衡曲线（数值改动一次受益两边）；分化集中在「显示/称谓/风味」层，减少规则重复；迟滞规则直接回答了「混编国算哪边」这个必然被玩家钻的漏洞。
- **可迁移模式**：
  ```
  civ(k) = cached ?? (majoritySpecies>=60% && n>=4 ? pin[majority] : speciesDefault[founderSpecies])
  if pin contradicts cache -> heal & rewrite stored name
  tier(k) = civ(k)==Eastern ? EastTier(power) : NomadTier(power)
  title(k) = civ(k)==Eastern ? EastTitle(tier) : NomadTitle(tier)
  ```
- **边界与代价**：两套系统需要两套本地化/图标/UI 分支（代码里大量 `IsNomadic(k) ? "…" : "…"` 三元）；`NomadicMandateManager` 与 `OrthodoxMandateManager` 几乎复制 90% 逻辑（约 1,090 行 vs 2,951 行），是「复制式同构」而非抽象；`RebindByRuler` 的跨体系切天命善后（`DynastyObserver.ProcessDynastyChange` 行 90-142）复杂且易漏。
- **对自研落点**：自研做多文化/多政体时，把「数值规则」做成与文明无关的参数表，把「称谓/风味/事件文案」做成数据驱动的本地化层；体制归属要有默认、锁定、重绑三个明确入口与迟滞规则。

### 精华 8：把非确定性 LLM 纳入确定性存档的「AI 史官」架构

- **机制**：`LlmEmperorService` 主线程 `Enqueue`（幂等键去重、每局上限 100、已有缓存拒绝除非 force、熔断中拒绝且不耗额度、全局串行 worker 避免撞 RPM）；后台线程只做 HTTP+解析；结果进 `_completed` 队列，主线程 `Pump()` 每帧写 `LlmCommentStore` 并触发 `OnCommentReady/OnCommentApplied`（`Scripts/Interop/LlmEmperorService.cs:70-260`；`Scripts/Main.cs:133`）。`LlmClient` 协议/传输/延时/抖动可注入；401/403 立即熔断不重试，429/超时/5xx 退避重试，400/解析失败不重试；永不抛异常（`LlmClient.cs:39-160`）。结果必须落快照（`llm_comments`、`llm_chronicles` 分区），注释「读档后重新请求，同一帝王会得到不同评语，历史记录当场翻变——这比没有评语更糟」（`LlmCommentStore.cs:25-27`；`ZhuluSaveCore.cs:298-302`）。提示词只给事实、候选集由程序给、十种笔法按 key 稳定哈希选择并门控、三体反差示例防八股、禁用术语、JSON 输出（`LlmPromptBuilder.cs:8-124`）；另有 `LlmResponseValidator` 校验「只能从候选集选字，shift ∈ {−1,0,+1}」。
- **为什么有效**：把「非确定性、可能失败、要花钱、可能泄露」的外部服务隔离成异步任务，主线程与存档保持同步、可复现；候选集约束把生成自由度限制在不破坏规则的地方（选谥字/庙号而非造字）；失败可解释（`LastRejectReason/LastError`、`LlmAiStatus` 四态）；无 Key 时本地模板兜底。
- **可迁移模式**：
  ```
  Enqueue(key, prompt) -> {dedupe, quota, breaker, cache} -> queue
  worker(serial): result = client.Call(protocol, transport); push completed
  mainThread.Pump(): apply result -> store -> event
  persist: store is snapshot section (never recompute on load)
  prompt = facts + candidateSets + styleTemplate + hard rules("只用给定事实")
  ```
- **边界与代价**：依赖外部 API 的可用性与合规；提示词与校验仍有被模型绕过/格式失败的可能（故有 ParseFailed 不重试与本地兜底）；结构复杂（约 2,100 行 Interop）；作者也踩过推理模型把 `max_tokens` 烧在 reasoning 导致 content 为空（`LlmClient.cs:153-160`、`LlmProtocol.cs:89-95`）。
- **对自研落点**：自研若接生成式文本（编年史、碑文、外交辞令），直接照搬「后台串行 + 主线程落库 + 快照持久化 + 候选集约束 + 确定性选择 + 本地模板兜底」这套；把 LLM 当「叙事装饰层」，绝不放进关键结算路径。

### 精华 9：确定性哈希骰与随机源隔离

- **机制**：`DeterministicRandom.Roll01(long seedA, int seedB, string salt)` 用 FNV-1a 32 位（offset 2166136261、prime 16777619）混入 salt、seedA 高低 32 位、年份与黄金比例常量 `0x9E3779B9`，取低 24 位 / 16777216 得 `[0,1)`（`Scripts/Core/DeterministicRandom.cs:16-28`）；`Roll01Text` 把文本摘要为 long；`RollInt(min,max)`、`PerturbPercent`（科举卷面临场发挥，一次性不可重掷）。命名系统另用独立 `System.Random` 实例（带锁）而不是 `UnityEngine.Random`，注释「命名使用独立随机源，禁止消耗 UnityEngine.Random 全局状态，避免『起名』改变模拟结果」（`Scripts/Naming/ZhuluChineseNameService.cs:158-160`）；朝代名不在经典池时用 FNV 稳定映射而非随机（`OrthodoxMandateManager.cs:907-945`）。
- **为什么有效**：把概率事件从「全局序列」变成 `f(实体 id, 年份, 盐)`，同输入恒同输出：防 SL 重掷、回放一致、多线程无共享状态、便于测试；同时避免「起名/UI 消耗随机数改变战争结果」这种极难定位的耦合。
- **可迁移模式**：`hash = fnv1a(salt || seedA_lo || seedA_hi || year || golden)` → `[0,1)`；关键结算（考试卷面、白和判定、政变、天灾）用确定性骰；纯表现/风味随机放独立 RNG 或全局 RNG。
- **边界与代价**：项目内尚未全部统一——大量 AI/风味事件仍用 `UnityEngine.Random`（`ZhuluDiplomacyService.cs:88`、`ZhuluYearDriverPatch.cs:183`、`FactionPoliticsManager.cs:580, 1586`、`EraNameService.cs:73`、`OrthodoxMandateManager.cs:802, 987`），所以读档后并非冲突全无；确定性骰依赖稳定的 id 与年份，若 id 回收或年份定义变化会破坏复现；24 位精度对大规模模拟足够但对加密/统计严格场景不够。
- **对自研落点**：自研引擎应把「随机」分类：规则结果（确定性哈希/种子流）、AI 选择（可确定性）、表现/风味（独立随机源）；并在存档中保存种子状态，避免读档改变历史。

### 精华 10：用原生特质承载 Mod 状态（互斥链 + 图标覆盖 + 即时清理）

- **机制**：把爵位、身份、官职、功名、风评、亡国/复国等全部注册为原生 `ActorTrait`（`Scripts/Domain/TraitManager.cs:26-190, 302-330`），利用 `traits_to_remove` 互斥链让 `addTrait` 自动替换旧爵位（`ZhuluTierService.cs:254-256`）；图标通过 `SpriteTextureLoader.addSprite` 注入缓存（key `ui/zhulu/traits/Txx_*.png`）并用 `BaseUnlockableAsset.getSprite` Postfix 决定性覆盖（`TraitManager.cs:225-297`）；`KingTraitPatch` 在 `setKing` Prefix 用 Harmony `__state` 捕获旧君、Postfix 立即清除官职/储君/城主特质、旧君 `ClearReignOnlyTraits`（`KingTraitPatch.cs:17-73`）；`KejuManager` 功名归一（只留最高功名）并剥离君储功名（`KejuManager.cs:93-185`）。
- **为什么有效**：免费获得原版角色面板显示、tooltip、图标、Mod 互操作与可视化；特质随 Actor 生命周期由宿主管理，降低自定义持久化负担；即时钩子修复「年度扫描前」的窗口期错误。
- **可迁移模式**：在宿主支持「标签/特质/状态标记」时优先用其承载枚举态；用互斥链/归一器保证「同一维度只保留一个」；补丁钩子用 `__state` 传递调用内上下文，避免 static 字段残留。
- **边界与代价**：特质 id 一旦发布不能改名（存档兼容）；`addTrait/removeTrait` 开销在高频路径需节制；显示名依赖本地化注册，漏注册显示英文 id（`ZhuluBootstrap.cs:119, 133` 注释）；特质是「状态」而非「规则」，规则仍在管理器里，二者同步失败会产生「有特质但没效果」或反之。
- **对自研落点**：自研实体系统里可以用「组件/标签」实现同样的显示与互斥语义；但要像逐鹿一样写「归一/清理」年度兜底与即时钩子，否则旧状态会永久残留。

### 精华 11：长篇历史的「分层裁剪 + 亡国归档」与个人史册分级

- **机制**：`ChronicleManager` 把每国史册存为竖线串（`年|类型|国名|人名|文本|是否世界级`），同年同类型同文本去重；每 25 年维护桶触发 `CompactRawChronicle`：永久类型（开国/换君/改朝/受命/天命崩绝/王国覆灭/世界级）与重要类型（宣战/和约/附庸变动/政策/互不侵犯/爵位）全留，只对 `OfficeAppointed/CourtDebate` 小事件做年龄分桶抽样（>100 年：≤250 年 5 年桶、更老 20 年桶，各留最晚一条），超软上限 600 再从最旧小事件删；`_archive` 保存亡国最后史册（`Scripts/Domain/ChronicleManager.cs:75-129, 159-214, 223-272`）。`PersonHistoryManager` 六分类（功名/仕途/朝争/君临/恩遇/家族），普通人仅生卒、详记人物才记事件；同人同年同分类同文本去重、单条 80 字、每人 50 条；年度用 `getSimpleList()` 扫描生/死并预建国君 HashSet（`Scripts/Domain/PersonHistoryManager.cs:22-31, 83-220`）。
- **为什么有效**：长线模拟（数百年）里历史数据是典型无界增长源；用「永久/重要/小事件」分层 + 时间桶抽样，在保留叙事主干的同时把体量压在 O(重要事件) ；亡国归档让世界史册仍能读旧事；个人史册按身份分级避免为每个平民存 50 条。
- **可迁移模式**：`IsPermanent(type) / IsImportant(type) / IsMinor(type)` + `bucketSize = age <= 250 ? 5 : 20` + `key = type@year/bucket` 留最晚；软上限只删非永久非重要；死国保留最后快照。
- **边界与代价**：字符串协议脆弱、靠 `Sanitize` 替换 `|` 与换行（`ChronicleManager.cs:69-73`）；`AddEntry` 每次全量 `Split/Join` 并把整段写回 `custom_data`（行 92-128），高频写入有 O(史册长度) 成本 [推断]；裁剪逻辑依赖类型枚举语义，新增枚举默认落入哪一类需要显式归类（行 160-170）。
- **对自研落点**：自研任何「日志型」数据（事件史、人物传记、外交记录）都要先设计分层保留策略与容量上限，并默认给「亡国/已死」对象做归档；最好用结构化存储而非整段字符串重写。

### 精华 12：可解释的稳定度/国策/政体数值联动（一条「因果链」闭环）

- **机制**：以稳定度为中心形成耦合：`StabilityManager.TickKingdom` 读财政盈亏、官席空缺、天命档位、战争、党争烈度、君主特质、小国被动、外部一次性加成，算出目标值后惯性 0.8/0.2，输出两个 `ModifierPlan`：税收乘算 `1+(val-50)*0.004`、忠诚加算 `(val-50)*0.4`（`Scripts/Domain/StabilityManager.cs:68-199`）。国策 `IssuePolicy` 的主持官考课评级 × 特质 × 伯国满席 × 政体效能 × 游牧覆盖决定 `ScaledValue`，同类别互斥替换、缺官则废、缺钱则拒、读档按存储值重放；朝议胜方可通过 `TryLinkDebatePolicy` 真实颁/废政令（`Scripts/Domain/FactionPoliticsManager.cs:714-719` 注释）；国策的 `Category` 又反过来影响 `PolicyFactor` 各党影响力与 `RegimeManager` 的权力目标值（`Scripts/Domain/FactionPoliticsManager.cs:146-162`；`Scripts/Domain/RegimeManager.cs:317-331`）。天命值目标也叠加稳定/权力/礼治/党争/民心/国祚（`OrthodoxMandateManager.cs:226-346`），其稳定度加成又回流稳定度。
- **为什么有效**：每个子系统不是孤立加分，而是「政策/官制→财政/稳定→权力/天命→继承/战争能力」的闭环；每步都用 `Reason` 和 UI 卡片解释，数值变化可追溯；用软饱和（±50 外减半）与惯性（0.8/0.2）防突变与叠乘爆炸（注释记录「与贤相 1.15/评级 1.35 叠乘爆炸」的教训，`RegimeManager.cs:46-50`）。
- **可迁移模式**：给每个宏观标量定义「目标值 = 基准 + 若干来源贡献」+ 惯性/衰减 + 软饱和 + 输出到管道；把「政策效果受执行者质量/体制/政体调节」做成统一放缩链并随记录持久化（读档不重算漂移）。
- **边界与代价**：耦合过密时调参会牵一发动全身（作者用 `[PLACEHOLDER]` 与 CSV 轨迹做数据回收）；循环依赖（天命↔稳定↔权力）可能出现振荡，作者用保护期（受命 8 年、天命下限 50）与缓冲（爵位 60% 降级带、10 年确认期）抑制 `OrthodoxMandateManager.cs:26-28, 333-335`；多套系数表曾分裂（已合并到 `OfficialRatingManager.GetGradeFactor`）。
- **对自研落点**：自研的宏观数值同样建议「目标值+惯性+软饱和+管道输出」；并且把「谁影响的/公式是什么」存到可读结构里直接给 UI，减少黑箱调参。

### 精华 13：战争网关与「可解释的战争流水线」

- **机制**：`WarGateway.DeclareWar` 是所有自定义战争的唯一入口：白名单（9 类）+ 主动战同时上限 2 + 宣战战力比下限 0.7 + 停战/NAP 禁宣 + 厌战门槛（≥50 禁、≥30 需正当理由，正义战争类型豁免），日志说明拒绝原因（`Scripts/Domain/WarGateway.cs:13-156`）；`WarfarePatches` 在 `WarManager.newWar`/`DiplomacyManager.startWar` 前缀拦截原版文明间随机战争，并禁用原版 `new_war/whisper_of_war` 谋划与联盟（`Scripts/Adapters/WarfarePatches.cs:25-226`）。战争年度评估 `TickAllWars` 按类型分流：分数线（`WarScoreRules`：15/20/−1，和谈意愿 70/60，白和概率）、夺天命线、问罪线、叛乱线、通用线和谈；结算 `ApplyWarSettlement` 按重/中/轻与战争类型系数计算割城与赔款（分期 ≤10 年），并打 `WAR_SETTLED` 防 `EndWarPostfix` 二次赔款（`ZhuluWarService.cs:380-560, 958-1176`）。文本严格与实际效果一致：附庸战若 `MakeVassal` 被防链规则拒绝则降级为割地赔款（`ZhuluWarService.cs:527-544`）。
- **为什么有效**：把原版不可控的随机宣战变成「有门槛、有理由、可解释、按目标结算」的流水线；战争分数用纯函数算并写 `WAR_SCORE_DETAIL` 明细供 UI 分解；结算文本与真实效果强一致，避免「弹臣服却没生效」。
- **可迁移模式**：所有「发起冲突」的入口集中为一个带前置检查与原因返回的网关；原版/引擎自动行为用前缀拦截 + 白名单放行；结算写成「读开局基线→算分数→分档→执行条款→打已结算标记」的幂等流程；战利品/赔款用分期计划对象。
- **边界与代价**：需要大量调参（`[PLACEHOLDER]` 与实测失败信号），且与原版战争的语义对齐成本高（`rebellion/inspire` 等原版类型需要特判）；「主动战上限 2」「战力比 0.7」是硬编码护栏，可能压制小国扩张导致慢热（与作者自述「城市太少可能永恒王朝」相关）。
- **对自研落点**：自研的战争/外交/冲突系统采用「唯一网关 + 门槛清单 + 目标数据化 + 年度评估与条款结算 + 理由透明」；并从一开始就记录开战基线（城市/兵力）以便分数可算、可回放。

### 精华 14：全面中文化命名接管（`getName` 拦截 + 权威同步 + 玩家改名捕获）

- **机制**：`ZhuluChineseNamePatches.Mount` 对 15+ 个生成方法挂 `Priority.First` 的 Postfix（人物/城市/国家/氏族/家族/战争/联盟/文化/语言/宗教/亚种/书籍/装备等），并对 `Actor.getName` 用 Prefix+Postfix 对：Prefix 记录「调用前名字是否为空」，Postfix 优先返回服务里的权威名，仅在权威名缺失且调用前为空时走完整生成（`Scripts/Naming/ZhuluChineseNamePatches.cs:13-123, 183-225`）。玩家改名路径走属性 `name` 的 setter（`set_name`）Postfix：仅当 `custom_name=true` 时更新持久化权威名（行 30-38, 228-238）。`Main.Update` 每 3s 调 `TickAuthority`：世界变化时清会话，首次全量重建权威名，每 10 tick 清理死亡条目，每 10 tick 分 1/3 单位做外部改名检测与同步（约 90 秒覆盖全部），王国名按 3 相位片同步（`ZhuluChineseNameService.Sync.cs:67-160`）。`NamingExempt.json` 支持外部 mod 特质前缀豁免（当前消费分支被注释保留，行 189-233）。
- **为什么有效**：原版（以及其他命名 Mod）会不断重命名；以「权威名 + 拦截最外层 getter」保证最终显示唯一且可压过其他 Mod；`Priority.First` 保证在 Harmony Postfix 链中最后执行；`set_name` 捕获修复了「玩家改名被覆盖」的长期 bug；独立随机源与索引桶保证热路径性能。
- **可迁移模式**：对引擎的 `getName`/`getDisplayName` 做「空值感知」的 Prefix+Postfix；把展示名与内部名解耦（`manual_name`/`cn_base_name` 独立字段）；对外部改名在 setter 与低频巡检双通道捕获；对命名/外观类随机使用独立 RNG。
- **边界与代价**：`getName` 是引擎最热路径，任何逻辑都会放大（作者曾因豁免检测 1400 次 `hasTrait`/调用造成卡顿）；依赖 `Actor.getName`/`set_name` 的精确签名；与其它同样覆盖 `getName` 的 Mod 存在优先级竞争；同步是最终一致（90 秒）而非即时（除 setter 捕获外）。
- **对自研落点**：自研引擎应把「显示名」设计成可重算的派生层（权威名 + 本地化/称号/铭牌），避免把展示后缀写进存档名（逐鹿已取消国名爵位后缀改为铭牌补丁显示，`RegimeManager.cs:114-116`、`NameplateTierPatch.cs:11-16`）；并警惕高频 getter 里的重逻辑。
