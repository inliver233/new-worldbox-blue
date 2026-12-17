#!/usr/bin/env python3
"""3 次 run*.txt 取中位 -> results/summary.txt（仅数值型键；非数值键要求三次一致）。"""
import glob, re, statistics, sys

runs = sorted(glob.glob("results/run[0-9]*.txt"))
if len(runs) < 3:
    print("need >=3 results/runN.txt", file=sys.stderr)
    sys.exit(1)
texts = [open(p, encoding="utf-8").read() for p in runs[:3]]
pat = re.compile(r"^\[bench\] (.+?) = (.+)$", re.M)
maps = []
for t in texts:
    m = {}
    for k, v in pat.findall(t):
        m[k] = v.strip()
    maps.append(m)
out = []
out.append("=== net-loopback-bench summary (median of 3 runs) ===")
for k in maps[0]:
    vals = [m.get(k) for m in maps]
    if any(v is None for v in vals):
        continue
    try:
        nums = [float(v.split()[0]) for v in vals]
        med = statistics.median(nums)
        out.append(f"[bench] {k} = {med:g}   (runs: {', '.join(f'{n:g}' for n in nums)})")
    except ValueError:
        same = "same" if len(set(vals)) == 1 else "DIFF"
        out.append(f"[bench] {k} = {vals[0]}   ({same})")
open("results/summary.txt", "w", encoding="utf-8").write("\n".join(out) + "\n")
print("\n".join(out[:12]))
print(f"... wrote results/summary.txt ({len(out)} lines)")
