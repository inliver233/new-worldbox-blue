# 合并报告 · `perf/sim-tick-spike`（perf: 地形摘要 chunk-revision 缓存）

- 日期：2026-12-18（merge runner）
- 分支：`perf/sim-tick-spike` @ `f9b6eb1`（worktree `../game-worktrees/sim-tick-spike-investigate`）
- 合并提交：**`8ac356df75c0334eae708cf8215d2af5af32b80f`**（`--no-ff`；合并后因 `from_bootstrapped` 缺字段补 1 行并 `--amend --no-edit`）
- 前一个 main：`44de2d6`（`impl-arch-p0-types-unify-v1`）
- tag：`impl-perf-sim-tick-spike-v1` → `8ac356d`

## 1. 合并与冲突解决

- `git merge --no-ff perf/sim-tick-spike`：无文本冲突（ort 自动合并）。
- 维护性解决（umbrella 报错）：`crates/wb_sim/src/session/host.rs` `from_bootstrapped` 的 `Self { ... }` 结构体字面量缺少 `terrain_cache` 字段（新字段由本分支引入，另一处构造点已含）。按其类型定义补：
  `terrain_cache: Mutex::new(TerrainDigestCache::default()),`
- 随后 `git add -A && git commit --amend --no-edit`，HEAD 记为 `8ac356d`。

## 2. 门禁

| 门禁 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（0 warning） |
| `cargo test --workspace --locked` | **exit 0**：70 个测试二进制合计 **2111 passed / 0 failed / 16 ignored** |

## 3. 性能复核（主进程指定）

命令（release，`CARGO_TARGET_DIR=E:\rust\target-merge`）：

```
cargo run --release --locked -q -p wb_headless --bin wb_headless -- \
  longrun --size 512 --ticks 2000 --driver auto --out /tmp/wb_longrun_out
```

结果（exit 0）：

- `longrun driver=sim seed=3271 size=512 ticks=2000/2000 wall_ms=77.2 ticks_per_sec=25891.5 verdict=PASS gate_eligible=true gate_status=ELIGIBLE world_stepped=true`
- `step_ms p50=0.0154 p95=0.0311 p99=0.9330 max=1.8986`
- `gen ms=267.9 content_hash=eaf2a6bd…d61a`；`panics=0 errors=0 final_state_hash=0x6094ad35a6b073aa`
- `reason: within regular budget: p95 0.0311 <= 2.0000 ms and p99 0.9330 <= 2.0000 ms`

结论：p99 0.9330 ms（≤4 ms）、p95 0.0311 ms（≤2 ms），verdict=PASS、gate_status=ELIGIBLE，达到主进程设定的复核口径。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`44de2d6..8ac356d  HEAD -> main`、`* [new tag] impl-perf-sim-tick-spike-v1 -> impl-perf-sim-tick-spike-v1`、`[push-game] 8ac356d -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对：main = `8ac356df75c0334eae708cf8215d2af5af32b80f` ✓；tag `impl-perf-sim-tick-spike-v1` → `8ac356d` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/sim-tick-spike-investigate` ✓（首次误写 `sim-tick-spike` 报 not a working tree，用实际目录名重删成功）
- `git branch -d perf/sim-tick-spike` ✓（was `f9b6eb1`）；`git worktree prune` ✓。

## 6. 回滚

- 已推送回退：`git -C game revert -m 1 8ac356df75c0334eae708cf8215d2af5af32b80f`（保留历史）。
- 本地历史锚点：`git -C game reset --hard 44de2d6`（未推送修订前状态；如需撤回历史重写须主进程批准）。
