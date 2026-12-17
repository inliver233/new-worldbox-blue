"""汇总 results/run{1,2,3}.txt：按行模板（数字→#）对齐，取 3 次中位数，生成 results/summary.txt（仅标准库）。"""
import re
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "results"

NUM = re.compile(
    r"(?<![A-Za-z0-9_.])-?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?(?=\s|µ|%|x|/|$)"
)


def parse_line(line):
    vals = []

    def repl(m):
        vals.append(float(m.group(0).replace(",", "")))
        return "#"

    tmpl = NUM.sub(repl, line)
    return tmpl, vals


def fmt(v):
    if v == int(v) and abs(v) < 1e15:
        iv = int(v)
        return f"{iv:,}" if iv >= 10000 else str(iv)
    return f"{v:.2f}"


def main():
    paths = [RES / f"run{i}.txt" for i in (1, 2, 3)]
    runs = []
    for p in paths:
        if not p.exists():
            print(f"missing {p}", file=sys.stderr)
            sys.exit(1)
        runs.append(p.read_text(encoding="utf-8", errors="replace").splitlines())

    order = []
    groups = {}
    for lines in runs:
        seen_here = set()
        for line in lines:
            tmpl, vals = parse_line(line)
            if tmpl in seen_here:
                continue
            seen_here.add(tmpl)
            if tmpl not in groups:
                groups[tmpl] = []
                order.append(tmpl)
            groups[tmpl].append(vals)

    out = ["=== ai-bench results/summary.txt（3 次运行逐项中位数；行模板对齐）==="]
    for tmpl in order:
        rows = groups[tmpl]
        if len(rows) != len(runs):
            continue
        nvals = len(rows[0])
        if nvals == 0:
            out.append(tmpl)
            continue
        meds = []
        for k in range(nvals):
            col = [r[k] for r in rows]
            meds.append(statistics.median(col))
        it = iter(meds)
        line = re.sub(r"#", lambda m: fmt(next(it)), tmpl)
        out.append(line)
    (RES / "summary.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"wrote {RES / 'summary.txt'} ({len(out)} lines)")


if __name__ == "__main__":
    main()
