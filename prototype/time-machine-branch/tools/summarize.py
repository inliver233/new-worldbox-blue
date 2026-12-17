#!/usr/bin/env python3
"""汇总 results/run{1,2,3}.txt 的 BENCH 行为中位数 → results/summary.txt（stdlib only）。

用法: python -I tools/summarize.py results
"""
import os
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RESULTS = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "results")


def parse(path):
    vals = {}
    texts = []
    with open(path, "r", encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("BENCH "):
                parts = line.split(" ", 2)
                if len(parts) == 3:
                    vals[parts[1]] = parts[2]
            elif line.startswith("TEXT VERDICT:") or line.startswith("TEXT GATE P1"):
                texts.append(line)
    return vals, texts


def num(s):
    try:
        return float(s)
    except ValueError:
        return None


def main():
    runs = []
    for i in (1, 2, 3):
        p = os.path.join(RESULTS, f"run{i}.txt")
        if not os.path.exists(p):
            raise SystemExit(f"missing {p}")
        runs.append(parse(p))
    keys = list(runs[0][0].keys())
    for v, _ in runs[1:]:
        assert list(v.keys()) == keys, "runs have different BENCH key order"
    out = []
    out.append("time-machine-branch benchmark summary (median of 3 runs)")
    out.append("inputs: results/run1.txt results/run2.txt results/run3.txt")
    out.append("config: 1024^2 world, 10000 entities, 10000 ticks, keyframe every 100 ticks, std-only toy sim [原型未迁移]")
    out.append("")
    out.append(f"{'metric':<40} {'run1':>14} {'run2':>14} {'run3':>14} {'median':>14}")
    med = {}
    for k in keys:
        vs = [r[0][k] for r in runs]
        ns = [num(x) for x in vs]
        if all(n is not None for n in ns):
            m = statistics.median(ns)
            med[k] = m
            if m == int(m) and all(n == int(n) for n in ns):
                med_s = str(int(m))
            else:
                med_s = f"{m:.4f}".rstrip("0").rstrip(".") if abs(m) < 1000 else f"{m:.3f}"
            out.append(f"{k:<40} {vs[0]:>14} {vs[1]:>14} {vs[2]:>14} {med_s:>14}")
        else:
            out.append(f"{k:<40} {vs[0]:>14} {vs[1]:>14} {vs[2]:>14} {'(non-numeric)':>14}")
    out.append("")
    # 关键派生量（中位）
    snap = med["snapshot_bytes"]
    out.append("KEY DERIVED (median):")
    out.append(f"  snapshot bytes: {int(snap)} ({snap/1048576:.3f} MiB)")
    out.append(f"  snapshot encode ms: {med['snapshot_encode_ms']:.3f} | load ms: {med['snapshot_load_ms']:.3f}")
    out.append(f"  replay 10k ticks ms: {med['replay_total_ms']:.1f} (per tick {med['replay_per_tick_ms']:.4f} ms)")
    out.append(f"  scrub avg ms: {med['scrub_avg_ms']:.3f} | worst ms: {med['scrub_worst_ms']:.3f} | steps/tick ms: {med['scrub_step_ms_per_tick']:.4f}")
    out.append(f"  branch create (full A) ms: {med['branchA_create_ms']:.3f} | bytes: {int(med['branchA_bytes'])}")
    out.append(f"  branch create (sparse B) ms: {med['branchB_create_ms']:.4f} | fork bytes: {int(med['branchB_fork_bytes'])} ({med['branchB_fork_ratio_pct']:.5f}% of full)")
    out.append(f"  branch sparse +200t: bytes {int(med['branchB_delta_bytes_200'])} = {med['branchB_ratio_200_pct']:.3f}% of full snapshot")
    out.append(f"  branch create (COW) ms: {med['branchCow_create_ms']:.4f} | fork bytes: {int(med['branchCow_fork_bytes'])}")
    out.append(f"  branch COW +200t: bytes {int(med['branchCow_bytes_200'])} = {med['branchCow_ratio_200_pct']:.3f}% of full snapshot (owned chunks {int(med['branchCow_owned_200'])})")
    out.append(f"  restore sparse cold ms: {med['branchB_cold_restore_ms']:.3f} | warm ms: {med['branchB_warm_restore_ms']:.3f} | full A ms: {med['branchA_restore_ms']:.3f} | cow ms: {med['branchCow_cold_restore_ms']:.3f}")
    out.append(f"  10 branches x 200t total bytes: sparse {int(med['branches10_sparse_total_bytes'])} | full A {int(med['branches10_A_total_bytes'])} | COW {int(med['branches10_cow_total_bytes'])}")
    out.append(f"  100 branches x 20t total bytes: sparse {int(med['branches100_sparse_total_bytes'])} | full A {int(med['branches100_A_total_bytes'])} | COW {int(med['branches100_cow_total_bytes'])}")
    out.append(f"  sparse as % of full A: fork {med['branchB_fork_ratio_pct']:.5f}% | +200t {med['branchB_ratio_200_pct']:.3f}% | 10-branch {med['branches10_sparse_total_bytes']/med['branches10_A_total_bytes']*100:.2f}% | 100-branch {med['branches100_sparse_vs_A_pct']:.2f}%")
    out.append(f"  diff ms: {med['diff_ms']:.3f} | diff branch-vs-branch ms: {med['diff_bb_ms']:.3f}")
    out.append(f"  first divergence (no meteor) tick: {int(med['branch_first_div_tick_no_meteor'])} | same cmds: {int(med['branch_first_div_tick_same_cmds'])}")
    out.append(f"  gate_p1_go: {int(med['gate_p1_go'])} | gate_restore_ok: {int(med['gate_restore_ok'])} | gate_sparse_ratio_ok: {int(med['gate_sparse_ratio_ok'])} | gate_branches100_sparse_ok: {int(med['gate_branches100_sparse_ok'])} | gate_cow_ratio_ok: {int(med['gate_cow_ratio_ok'])}")
    out.append("")
    out.append("VERDICT/GATE lines (run1):")
    for t in runs[0][1]:
        out.append("  " + t)
    with open(os.path.join(RESULTS, "summary.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main()
