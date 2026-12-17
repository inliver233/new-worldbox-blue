
## 算法与数据结构速查

> 以下伪代码与结构可直接转为 Rust 实现或 CI 脚本；涉及公式处标注来源与稳定性注意点。

### P1 `verify` 门禁流水线（一条命令，从干净 checkout 到证据包）

```text
fn verify(mode = "ci" | "nightly"):
    step("fmt")        : cargo fmt --all -- --check
    step("clippy")     : cargo clippy --workspace --all-targets -- -D warnings
    step("deps")       : cargo tree -p wb_sim | grep -E "bevy|wgpu|winit" == empty   # 内核零引擎依赖
    step("unit")       : cargo test -p wb_core -p wb_data -p wb_world -p wb_save    # 纯函数/契约
    step("content")    : cargo run -p wb_headless -- validate-content --strict --report out/content.json
    step("determinism"): wb_headless scenario --seed 135 --ticks 2000 --compare-threads 1,8 --hash out/det.json
    step("save")       : wb_headless scenario --seed 135 --ticks 1000 --save mid --load mid --ticks 1000 --compare out/save.json
    step("golden")     : wb_headless scenario --script first-minute,first-accident,first-year --json out/demo.json
    step("notes")      : verify-agent-note-tree && verify-agent-note-format
    step("docs")       : gen-docs --check && check-anchors --ledger evidence-ledger.md
    if mode == "nightly":
        step("longrun")   : wb_headless longrun --seed 135,136,3271 --ticks 20000 --audit-vars 400 --json out/long.json
        step("bench")     : wb_headless bench --seed 3271 --map 1024x1024 --speed 100 --wallclock 60 --json out/bench.json
        step("migrate")   : wb_headless migrate-samples --dir samples/saves --json out/migrate.json
    assert all steps passed; write evidence bundle {git_sha, data_hash, rustc, host, results}
```

来源：`17-project-alice` 的 `headless_run`/`determinism_tests`、`13-widelands` 的 `regression_test.py:178-181`、`23-thrive` 的 `Scripts -- test/check`、`33-zhulu-rebuild` 的 `TestRunner`、`14-space-station-14` 的 CI（`build-test-debug.yml:53-61`）与前作 `verify` 实践。要点：`wb_headless` 与正式入口同源；任何一步失败即阻断；报告落盘带构建戳。

### P2 确定性双实例对拍与状态哈希

```text
fn determinism_check(seed, ticks, threads):
    a = World::new(seed, data_hash, threads=1)
    b = World::new(seed, data_hash, threads=8)      # 或 threads=1 两次独立进程
    for t in 1..=ticks:
        cmd = script.commands_at(t)                  # 同一命令日志/脚本
        a.apply(cmd); b.apply(cmd)
        a.tick();     b.tick()
        if t % 60 == 0 or t == ticks:
            ha = a.state_hash(); hb = b.state_hash()
            if ha != hb: return FirstDivergence(t, ha, hb, diff(a, b))
    # 存档往返：中点保存再读，续跑至终点，逐字段比较
    return Ok

# 状态哈希：只覆盖影响模拟的字段；浮点先量化
state_hash = blake3(
    world_seed || tick || data_hash ||
    hash(terrain_chunks) || hash(entities_sorted_by_perm_id) ||
    hash(event_log_tail) || hash(rng_streams) || hash(per_system_state)
)
```

来源：`17-project-alice:tests/determinism_tests.cpp:95-119`（双实例逐 tick `checksum_key`）、`13-widelands` 的 `game.h` 32 段 MD5 与 `replay.cc`、`20-powder-toy` 的 `SnapshotDelta.cpp:5-25`、`06-rim-rs` 的 `save.rs:92-100`（反面：指纹只含 defName）。稳定性注意：哈希输入要排序（按稳定 ID）且浮点量化；排除“表现/缓存/临时”字段时必须在清单中显式声明。

### P3 测试金字塔 L0–L9 矩阵

| 层 | 职责 | 工具/入口 | 是否进 `verify` | 预算 | 参考 |
|---|---|---|---|---|---|
| L0 单元/属性 | 纯函数、公式、边界值、不变量 | `cargo test`、proptest | 是 | 秒级 | `17` PRNG/数学函数、`23` xUnit |
| L1 契约 | 序列化往返、队列不丢任务、规则撤销、schema 等价 | `cargo test` + 契约清单 | 是 | 秒级 | `33` ModifierPipelineEquivalence、`27` 可逆规则 |
| L2 内容校验 | 字段/引用/枚举处理器/图标/未读字段/死配置 | `wb_headless validate-content` | 是 | 秒级 | `14` YAML Linter、`18` report_unvisited、`36` 早失败 |
| L3 确定性 | 双实例逐 tick、线程数/批大小无关、镜头无关 | `wb_headless scenario --compare-threads` | 是 | 分钟级 | `17` determinism_tests、前作 K-01 |
| L4 存档往返/迁移 | 中点存读续跑、旧档金样、8 种损坏变体 | `wb_headless scenario --save/--load`、`migrate-samples` | 是（样例）/夜跑 | 分钟级 | 前作 K-04、`33` SchemaV5、`18` 旧档金样 |
| L5 长跑守恒 | 人口/物料/物种/营养四账、工单龄、幽灵人口 | `wb_headless longrun --audit-vars 400` | 夜跑 | 分钟–小时 | 前作 K-03、`research-prior-lessons` PL-22 |
| L6 官方入口剧本 | first-minute / first-accident / first-year | `wb_headless scenario --script` | 是（V0 后） | 分钟级 | 前作 K-15、PL-18 |
| L7 基准回归 | 步耗时 P50/P95/P99、吞吐、峰值内存、存档字节 | `wb_headless bench` + 阈值 | 夜跑/门禁 | 分钟级 | `14` Benchmarks、`23` MicrobeBenchmark、PL-17 |
| L8 混沌/故障注入 | 磁盘满/损坏档/断点/超时/并发命令 | 测试夹具 + fault injection | 夜跑 | 分钟级 | 前作 `14` L7、`32` 依赖事故 |
| L9 发布/真机冒烟 | 干净机器、无网启动、真实 GPU、版本矩阵 | `cargo build --release` + 冒烟脚本 | 发布门 | 分钟级 | `13` 无头回归、`32` `/capabilities`、`14` MapRenderer |

### P4 内容加载期校验（严格内建 + 宽松 Mod + 告警）

```text
fn load_content(dir, kind) -> Result<ContentDB, Vec<LoadError>>:
    raw = parse_ron_or_toml(dir)                       # deny_unknown_fields
    defs = resolve_inheritance(raw)                    # 单父/多父显式顺序；列表整体替换
    db   = build_database(defs)
    errors = []
    for d in db.all():
        if d.required_fields_missing(): errors.push(E(d.id, "missing field", d.source))
        if not db.has_handler(d.kind):  errors.push(E(d.id, "no handler", d.source))
        if not db.refs_exist(d):        errors.push(E(d.id, "dangling ref", d.source))
        if not asset_exists(d.icon):    errors.push(E(d.id, "missing icon", d.source))
    unread = audit_unread_fields(raw, db)              # 类似 report_unvisited
    dead   = cross_check_config_keys_with_call_sites() # 配置键↔调用点双向
    if kind == Builtin and (errors or unread): return Err(errors + unread)
    if kind == Mod:    return Ok(db.with_warnings(errors, unread))  # 禁用该 Mod 并显示原因
    return Ok(db)
```

来源：`14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`、`27-neighborly` 的 `definition_compiler`、`36-df-structures` 的 `die` 条件、`28-cultivation-world-sim` 的死配置（`config.yml:18` `history_influence` 无调用点）、`02-gaia-maker` 的 serde 静默忽略。注意：多父继承语义、列表替换 vs 合并、`!Remove/!Clear` 的边界要写进 schema 文档。

### P5 Mod 启用事务（依赖求解 + 提交/回滚）

```text
fn plan_enable(mods, installed, enabled) -> EnablePlan:
    graph = build_dependency_graph(mods, installed)
    check: missing deps -> error; version constraint violated -> error
    cycle = dfs_three_color(graph)                     # 三色 DFS 检环
    order = topo_sort(graph)                           # 依赖先于被依赖；同层按稳定 UID 排序
    plan  = []
    for m in order:
        if m.conflicts_with(enabled + plan): plan.record(Conflict(m, ...)); continue
        plan.append(Enable(m, required_by = ...))
    return EnablePlan(steps=plan, rollback=reverse(plan))

fn apply(plan):
    journal = []
    for step in plan.steps:
        match step.enable():
            Ok => journal.push(step)
            Err(e) => rollback(journal); return Err(EnableFailed(step, e))
    commit: write state atomically (tmp + replace)
```

来源：`31-neomodloader` 的 `ModEnablePlan`、`ModDepenSolveService`（三色 DFS + Commit/Rollback）、`ModDownloadService` 新下载默认禁用、`InstalledMod.cs:80-84` 不可卸载。自研补充：版本约束（SemVer 范围 + 宿主 `api_version`）、运行期卸载需隔离边界、失败回滚必须原子写状态。

### P6 补丁/钩子登记与启动回查

```text
struct HookEntry { id, purpose, target_type, target_method, signature, owner, mask_bit }

fn register(h): assert unique(h.id); hooks.push(h)
fn startup_verify():
    for h in hooks:
        info = inspect_installed_patch(h.target_type, h.target_method, h.signature)
        if not info.installed: report(ERROR, "hook not mounted", h.id)
        if info.signature_mismatch: report(ERROR, "signature changed", h.id)
    write compatibility_report(hooks)            # 供 UI/日志/CI 读取
fn mask_disable(bitmask):                         # 二分屏蔽定位问题
    for h in hooks: if bitmask & h.mask_bit: disable(h)
```

来源：`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`、`ZhuluCompatibilityReport.cs:41-44`、`DegenerateCityGuardPatch.cs:9-16`、`31-neomodloader` Harmony/MonoMod。自研（自有引擎）把“补丁”替换为“注册的钩子/订阅点”，但仍需登记 + 覆盖测试（每个钩子至少一个触发测试）。

### P7 存档头与迁移链

```rust
#[derive(Serialize, Deserialize)]
struct SaveHeader {
    magic: [u8; 4],            // b"WBOX"
    format_version: u16,       // 当前 1
    world_gen_version: u32,    // 地形生成器版本
    content_hash: [u8; 32],    // 内容定义集合哈希
    data_schema_version: u16,  // 规则/原型 schema
    tick: u64,
    world_seed: u64,
    sections: Vec<SectionEntry>, // {id, offset, len, crc32}
}
fn migrate(doc: SaveDoc) -> Result<SaveDoc> {
    let mut v = doc.header.format_version;
    while v < CURRENT_FORMAT {
        doc = migrate_v_to_v_plus_1(v, doc)?;   // 纯函数、可单测、失败不覆盖原档
        v += 1;
    }
    Ok(doc)
}
fn save_atomic(path, doc) {
    write(path.tmp, encode(doc))?; fsync?;
    if exists(path) { rename(path, path.bak.1); rotate(bak.1..bak.3) }
    rename(path.tmp, path)?;
}
```

来源：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70`（v5 分区、tmp+Replace、3 代备份、`world_id` 防串档）、`12-mindustry:annotations/.../EntityIO.java:47-60`（revision JSON 迁移）、`18-cataclysm-dda` 旧档金样、`09-goblin-camp` 魔术字+版本。注意：`serde(default)` 不是迁移；`DefId` 存表下标会让旧档在新数据下错位（`06-rim-rs:sim/save.rs:8-10`）。

### P8 性能报告 schema 与倍率公式

```json
{
  "git_sha": "…", "data_hash": "…", "seed": 3271, "map": "1024x1024", "ticks": 2000,
  "step_ms": {"p50": 1.2, "p95": 2.4, "p99": 3.1, "max": 4.0},
  "throughput_sps": 850.0, "speed_requested": 100, "speed_achieved": 17.3,
  "peak_mib": 64.0, "save_bytes": 1048576,
  "host": {"renderer": "…", "software_renderer": false, "threads": 1},
  "warmup": 60, "batch": 1
}
```

公式（前作 `committed-speed` 与 PL-17 口径）：

- 实测倍速 `speed_achieved = committed_ticks / (wallclock_seconds × tick_rate)`；`committed_ticks` 只计已提交步，欠账可见。
- 吞吐 `throughput_sps = committed_ticks / wallclock_seconds`。
- 100× 目标在 10 tick/s 下等价于每真实秒 1,000 逻辑刻，即平均每步（含传输/提交）`≤ 1 ms`。
- 报告校验：缺任一必填字段视为无效；同机同构建比较；软件渲染单列，不与硬件混报。

### P9 长跑不变量与守恒检查

```text
fn audit(world, tick):
    assert roster.alive_ids() == rendered_ids() == ledger.population_ids()     # 无幽灵人口
    assert pop_ledger: 出生 - 死亡 + 迁入 - 迁出 == Δ人口
    assert material_ledger: 库存 + 在途 + 已消耗 + 损耗 == 初始 + 产出
    assert species_ledger: 捕获 == 生态移除（逐物种）
    assert pending_jobs.where(age > 800 ticks).count() == 0
    assert deaths.all(reason in allowed) or report_distribution()
    assert save_load_roundtrip(world).diff() == empty
```

来源：前作 K-03/K-04、`research-prior-lessons` PL-22、`33-zhulu` 的 `SchemaV5Tests`/`ModifierPipelineEquivalenceTests`。注意：长跑要每 400 步审计一次而非只查期末；死亡原因分布、食物/材料账口径必须与规则同源。

## 选型决策树 / 决策矩阵

```text
Q1 是否自有引擎/自有模拟层？
  ├─ 否（闭源宿主 Mod/工具）→ 反射/补丁路线：必须补丁登记 + 启动回查 + 真机矩阵 + 版本锁定 + 许可证检查
  └─ 是 → Q2 是否接受外部 Mod/内容扩展？
        ├─ 否 → RON/TOML 内建内容 + 严格校验 + 单元/确定性测试
        └─ 是 → Q3 是否需要玩家脚本行为？
              ├─ 否 → RON overlay + 继承/变体/标签 + 受控钩子（推荐首版）
              └─ 是 → 数据 DSL + 可选 WASM 沙箱（fuel 限时）+ 低频钩子；热点不进脚本
Q4 是否多人/回放？
  ├─ 否 → 单机确定性仍建议保留（P0 固定步长 + 命令日志 + 状态哈希）
  └─ 是 → 先锁步/权威主机二选一；锁步要求确定性三件套，权威主机要求逐写入口拦截 + epoch + 载荷校验
```

| 场景 | CI/门禁 | 测试重点 | 内容校验 | Mod/扩展 | 存档 | 日志/诊断 | 社区治理 |
|---|---|---|---|---|---|---|---|
| 小规模原型（<1 月） | fmt/clippy + 单测 + 固定种子复跑 | 纯函数/关键公式金值 | 轻量 schema | 无 | 版本头 + 原子写 | 分级日志 | LICENSE + README |
| 中等单机（《新世界盒》首版） | `verify` 全量 + 夜跑长跑/基准 | L0–L6 + 确定性 + 存档往返 | 严格 + 未读字段 + 死配置 | RON overlay + 钩子 + 登记表 | 全量分区快照 + 迁移链 + 指纹 | 限频告警 + trace + 崩溃上报 | CONTRIBUTING + AI 政策 + 兼容矩阵 |
| 大型/多人 | 以上 + 集成/压测/网络契约 + 混沌 | 锁步校验和/权威端校验/重连 | 同上 + 协议版本 | 同上 + 服务端权威校验 | 同上 + 快照 cut-over | 指标 + 审计日志 | 发布流程 + 安全披露 |
| Mod 生态 | 以上 + Mod 合约测试 + 兼容矩阵 | 依赖求解/失败回滚/热重载 | 严格 + 迁移窗口 | overlay 五阶段 + 版本约束 + 新下载默认禁用 | Mod 数据分区 + DataVersion | Mod 状态机可解释 | 贡献分级 + 审核 + 签名 |
| 闭源宿主移植 | 真机冒烟 + 依赖锁定 + 补丁登记 | 补丁回查 + 关键路径守护 | 数据表校验 | 反射/补丁（仅移植期） | 宿主容器仅元数据 | 启动自检 + 兼容报告 | 版本矩阵 + 许可证合规 |
