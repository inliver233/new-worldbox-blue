#!/usr/bin/env python3
"""汇总 results/run{1,2,3}.txt 的 3 次运行 → results/summary.txt（中位数）。

用法：python tools/summarize.py   （在 prototype/economy-bench 目录下运行）
"""
from __future__ import annotations

import statistics
import sys
from pathlib import Path


def med(vals):
    return statistics.median(vals)


def parse_run(path: Path):
    text = path.read_text(encoding="utf-8")
    out = {"path": str(path)}
    for line in text.splitlines():
        if line.startswith("SELFTEST overall:"):
            out["selftest"] = line.split(":")[-1].strip()
        if "200 markets × 8 goods" in line and "µs/sweep" in line:
            out["micro8_us"] = float(line.split(":")[1].strip().split()[0])
        if "200 markets × 16 goods" in line and "µs/sweep" in line:
            out["micro16_us"] = float(line.split(":")[1].strip().split()[0])
        if line.startswith("s") and " " in line and "settlements" not in line:
            parts = line.split()
            if len(parts) >= 17 and parts[0][0] == "s" and "_p" in parts[0]:
                out[parts[0]] = {
                    "name": parts[0],
                    "settlements": int(parts[1]),
                    "pop": int(parts[2]),
                    "ticks_run": int(parts[3]),
                    "tick_avg_us": float(parts[4]),
                    "tick_p50_us": float(parts[5]),
                    "tick_p95_us": float(parts[6]),
                    "econ_p95_us": float(parts[7]),
                    "mean_rel_dev": int(parts[8]),
                    "max_rel_dev": int(parts[9]),
                    "mean_step": int(parts[10]),
                    "max_step": int(parts[11]),
                    "stockout": int(parts[12]),
                    "backlog": int(parts[13]),
                    "half_diff": int(parts[14]),
                    "trade_cnt": int(parts[15]),
                    "stability": float(parts[16]),
                }
        if line.startswith("lost_units="):
            out["shock_line"] = line.strip()
        if line.startswith("post-shock"):
            out["shock_line2"] = line.strip()
    return out


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    runs = [parse_run(root / "results" / f"run{i}.txt") for i in (1, 2, 3)]
    lines = []
    lines.append("economy-bench 3-run summary (medians of run1..run3; [原型实测·开发机] [原型未迁移])")
    lines.append(f"selftest: {[r.get('selftest') for r in runs]}")
    lines.append(
        f"bench_price_200x8: {med([r['micro8_us'] for r in runs]):.2f} µs/sweep (runs: "
        + ", ".join(f"{r['micro8_us']:.2f}" for r in runs)
        + f"); 200x16: {med([r['micro16_us'] for r in runs]):.2f} µs/sweep"
    )
    lines.append("")
    names = [n for n in runs[0] if n.startswith("s") and "_p" in n]
    lines.append(
        "scenario  settlements pop ticks_run tick_avg_us tick_p50_us tick_p95_us econ_p95_us "
        "mean_rel_dev‰ max_rel_dev‰ mean_step‰ max_step‰ stockout‰ backlog‰ half_diff‰ trade_cnt stability"
    )
    for name in names:
        rows = [r[name] for r in runs]
        lines.append(
            f"{name} {rows[0]['settlements']} {rows[0]['pop']} {rows[0]['ticks_run']} "
            f"{med([x['tick_avg_us'] for x in rows]):.3f} {med([x['tick_p50_us'] for x in rows]):.3f} "
            f"{med([x['tick_p95_us'] for x in rows]):.3f} {med([x['econ_p95_us'] for x in rows]):.2f} "
            f"{med([x['mean_rel_dev'] for x in rows]):.0f} {med([x['max_rel_dev'] for x in rows]):.0f} "
            f"{med([x['mean_step'] for x in rows]):.0f} {med([x['max_step'] for x in rows]):.0f} "
            f"{med([x['stockout'] for x in rows]):.0f} {med([x['backlog'] for x in rows]):.0f} "
            f"{med([x['half_diff'] for x in rows]):.0f} {med([x['trade_cnt'] for x in rows]):.0f} "
            f"{med([x['stability'] for x in rows]):.1f}"
        )
    lines.append("")
    lines.append("shock: " + runs[0].get("shock_line", ""))
    lines.append("       " + runs[0].get("shock_line2", ""))
    lines.append("(shock 为确定性模拟结果，3 次运行数值一致；仅计时类字段取中位数)")
    text = "\n".join(lines) + "\n"
    (root / "results" / "summary.txt").write_text(text, encoding="utf-8")
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
