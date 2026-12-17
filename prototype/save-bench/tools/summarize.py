#!/usr/bin/env python3
"""汇总 save-bench results/run{1,2,3}.txt 的 [bench] 行：3 次取中位数并标注波动。

用法：python tools/summarize.py [run_count=3]
输出：results/summary.txt（同时打印到 stdout）
"""
import glob
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
RES = os.path.join(ROOT, "results")

LINE_RE = re.compile(r"^\[bench\]\s+(\S+)\s+([-+0-9.eE]+)\s+(\S+)")


def main():
    runs = sorted(glob.glob(os.path.join(RES, "run[0-9]*.txt")))
    if not runs:
        print("no run files", file=sys.stderr)
        return 1
    data = {}  # key -> list of (value, unit)
    order = []
    for path in runs:
        with open(path, encoding="utf-8") as f:
            for line in f:
                m = LINE_RE.match(line)
                if not m:
                    continue
                key, val, unit = m.group(1), float(m.group(2)), m.group(3)
                if key not in data:
                    data[key] = []
                    order.append(key)
                data[key].append((val, unit))

    out = []
    out.append("# save-bench 结果汇总（%d 次运行中位数）" % len(runs))
    out.append("# 来源：%s" % ", ".join(os.path.basename(r) for r in runs))
    out.append("# 波动 = (max-min)/median；>20% 标 [波动]")
    out.append("")
    for key in order:
        vals = [v for v, _ in data[key]]
        unit = data[key][0][1]
        med = statistics.median(vals)
        mn, mx = min(vals), max(vals)
        spread = (mx - mn) / med * 100.0 if med != 0 else 0.0
        flag = " [波动]" if spread > 20.0 else ""
        if unit == "bool":
            out.append(f"{key:<42} {med:>14.0f} {unit:<8} runs={[int(v) for v in vals]}{flag}")
        elif unit in ("count", "B", "tick"):
            out.append(f"{key:<42} {med:>14.1f} {unit:<8} min={mn:.1f} max={mx:.1f} runs={[round(v, 2) for v in vals]}{flag}")
        else:
            out.append(f"{key:<42} {med:>14.3f} {unit:<8} min={mn:.3f} max={mx:.3f} runs={[round(v, 3) for v in vals]}{flag}")
    text = "\n".join(out) + "\n"
    with open(os.path.join(RES, "summary.txt"), "w", encoding="utf-8") as f:
        f.write(text)
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
