"""汇总 results/run{1,2,3}.txt 的中位数，生成 results/summary.txt（仅标准库）。"""
import re
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "results"


def parse(path):
    d = {"CALL": {}, "BATCH": {}, "DIST": {}, "LINES": []}
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        line = line.strip()
        m = re.match(r"CALL (\S+) mode=(\S+) n=(\d+) mean_ns=([\d.]+)", line)
        if m:
            d["CALL"][(m.group(1), m.group(2), int(m.group(3)))] = float(m.group(4))
            continue
        m = re.match(
            r"BATCH (\S+) mode=(\S+) n_per_tick=(\d+) ticks=(\d+) median_ms=([\d.]+) p95_ms=([\d.]+) p99_ms=([\d.]+)",
            line,
        )
        if m:
            d["BATCH"][(m.group(1), m.group(2), int(m.group(3)))] = (
                float(m.group(5)),
                float(m.group(6)),
                float(m.group(7)),
            )
            continue
        m = re.match(
            r"DIST (\S+) mode=(\S+) samples=\d+ min_ns=(\d+) median_ns=(\d+) p95_ns=(\d+) p99_ns=(\d+) max_ns=(\d+)",
            line,
        )
        if m:
            d["DIST"][(m.group(1), m.group(2))] = tuple(map(int, m.group(3, 4, 5, 6, 7)))
            continue
        if line.startswith(("LOAD ", "MEM ", "LIMIT ", "CHECK ", "STATE ")):
            d["LINES"].append(line)
    return d


def main():
    runs = [parse(RES / f"run{i}.txt") for i in (1, 2, 3)]
    out = []

    out.append("== CALL mean_ns per run -> median of 3 runs ==")
    keys = sorted({k for r in runs for k in r["CALL"]}, key=lambda k: (k[0], k[1], k[2]))
    for k in keys:
        v = [r["CALL"][k] for r in runs if k in r["CALL"]]
        out.append(f"{k[0]:8s} {k[1]:22s} n={k[2]:6d}  " + " ".join(f"{x:9.1f}" for x in v) + f"  med={statistics.median(v):9.1f}")

    out.append("\n== DIST (min, median, p95, p99, max) ns; per run ==")
    keys = sorted({k for r in runs for k in r["DIST"]}, key=lambda k: (k[0], k[1]))
    for k in keys:
        out.append(f"{k[0]:8s} {k[1]:22s} " + " | ".join(str(r["DIST"].get(k)) for r in runs))

    out.append("\n== BATCH: per-tick ms (median / p95 / p99), median of 3 runs ==")
    keys = sorted({k for r in runs for k in r["BATCH"]}, key=lambda k: (k[0], k[1], k[2]))
    for k in keys:
        med = statistics.median([r["BATCH"][k][0] for r in runs if k in r["BATCH"]])
        p95 = statistics.median([r["BATCH"][k][1] for r in runs if k in r["BATCH"]])
        p99 = statistics.median([r["BATCH"][k][2] for r in runs if k in r["BATCH"]])
        pr = [round(r["BATCH"][k][0], 4) for r in runs if k in r["BATCH"]]
        out.append(
            f"{k[0]:8s} {k[1]:22s} N={k[2]:4d} per-run={pr} med={med:.4f} p95={p95:.4f} p99={p99:.4f} pct_of_4ms={med / 4 * 100:.2f}%"
        )

    out.append("\n== 派生容量（按 BATCH 中位数每调用耗时；0.4 ms = 400 µs；4 ms） ==")
    for eng, mode in [
        ("rhai", "think(ops=0)"),
        ("rhai", "think(ops=50000)"),
        ("wasmi", "think(fuel,reset20k)"),
        ("wasmtime", "think(fuel,reset20k)"),
    ]:
        for n in (100, 1000, 4000):
            k = (eng, mode, n)
            if k not in runs[0]["BATCH"]:
                continue
            med_ms = statistics.median([r["BATCH"][k][0] for r in runs if k in r["BATCH"]])
            per_call_us = med_ms * 1000.0 / n
            out.append(
                f"{eng:8s} {mode:22s} N={n:4d} per_call={per_call_us:7.3f} us  calls_in_0.4ms={400 / per_call_us:8.1f}  calls_in_4ms={4000 / per_call_us:9.0f}"
            )

    out.append("\n== 原始 LOAD/MEM/LIMIT/CHECK/STATE（各 run） ==")
    seen = []
    for r in runs:
        for line in r["LINES"]:
            if line not in seen:
                seen.append(line)
    for line in seen:
        present = ["Y" if line in r["LINES"] else "-" for r in runs]
        out.append(f"[{''.join(present)}] {line}")

    text = "\n".join(out) + "\n"
    (RES / "summary.txt").write_text(text, encoding="utf-8")
    # Windows 控制台常为 GBK：先替换 µ 再打印，完整 UTF-8 版本见 results/summary.txt
    print(text.replace("µ", "u"))


if __name__ == "__main__":
    main()
