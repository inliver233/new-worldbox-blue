"""汇总 results/run{1,2,3}.txt：按 (行模板, 同模板出现序号) 对齐，取 3 次中位数，生成 results/summary.txt（仅标准库）。
- 数字令牌 → 占位符 \\x00；三次原始文本完全相同则原样保留（保留 05/06/0.30ms/10,000 等写法），否则取数值中位数。"""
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
    raws = []

    def repl(m):
        raws.append(m.group(0))
        return "\x00"

    tmpl = NUM.sub(repl, line)
    return tmpl, raws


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
        counts = {}
        for line in lines:
            tmpl, raws = parse_line(line)
            k = counts.get(tmpl, 0)
            counts[tmpl] = k + 1
            key = (tmpl, k)
            if key not in groups:
                groups[key] = []
                order.append(key)
            groups[key].append(raws)

    out = ["=== ai-bench results/summary.txt（3 次运行逐项中位数；按行模板+序号对齐）==="]
    for key in order:
        rows = groups[key]
        if len(rows) != len(runs):
            continue
        tmpl = key[0]
        nvals = len(rows[0])
        if nvals == 0:
            out.append(tmpl)
            continue
        toks = []
        for i in range(nvals):
            col = [r[i] for r in rows]
            if col[0] == col[1] == col[2]:
                toks.append(col[0])
            else:
                toks.append(fmt(statistics.median(float(c.replace(",", "")) for c in col)))
        it = iter(toks)
        out.append(re.sub("\x00", lambda m: next(it), tmpl))
    (RES / "summary.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"wrote {RES / 'summary.txt'} ({len(out)} lines)")


if __name__ == "__main__":
    main()
