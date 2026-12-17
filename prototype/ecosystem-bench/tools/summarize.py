#!/usr/bin/env python3
"""汇总 results/run1..3.txt → results/summary.txt（基准/微基准取 3 次中位；稳定性/确定性/扫描校验一致）。"""
import re, statistics, sys, os

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, "..", "results")

def parse_us(s):
    m = re.match(r"([\d.]+)\s*(ns|µs|ms)", s.strip())
    v = float(m.group(1)); u = m.group(2)
    return v / 1000.0 if u == "ns" else (v if u == "µs" else v * 1000.0)

def fmt_us(us):
    return f"{us/1000.0:.2f} ms" if us >= 1000 else (f"{us:.1f} µs" if us >= 1 else f"{us*1000:.0f} ns")

runs = []
for i in (1, 2, 3):
    p = os.path.join(RES, f"run{i}.txt")
    runs.append(open(p, encoding="utf-8").read().splitlines())

out = []
out.append("ecosystem-bench summary (3 runs; BENCH/MICRO = median of run1..3)")
out.append("=" * 100)

# --- selftest / determinism ---
for key in ("SELFTEST overall:", "DETERMINISM:"):
    vals = []
    for lines in runs:
        for ln in lines:
            if ln.startswith(key):
                vals.append(ln.strip())
    out.append(f"{key} run1..3 = {vals}")
    assert all("PASS" in v for v in vals), key
out.append("")

# --- stability ---
def extract_scenarios(lines):
    res = {}
    cur = None
    for ln in lines:
        m = re.match(r"== SCENARIO (\S+) ==", ln)
        if m:
            cur = m.group(1); res[cur] = []
            continue
        if cur is not None:
            if ln.startswith("== ") or ln.startswith("DETERMINISM"):
                cur = None
                continue
            if not ln.startswith('wall='):
                res[cur].append(ln)
    return res

sc = [extract_scenarios(r) for r in runs]
out.append("STABILITY (deterministic across runs; run1==run2==run3: %s)" % all(sc[0] == s for s in sc[1:]))
for name in sc[0]:
    body = sc[0][name]
    out.append(f"--- {name} ---")
    keep = [l for l in body if l.startswith(("wall=", "years=", "extinctions_local=", "alive_species_end=", "extinct_species=", "evo:", "evo_log:", "  total", "  herb", "  pred", "  omni", "  decomp", "  veg_mean", "  tree_mean", "  veg_cover", "  npp_sum"))]
    out.extend(keep)
out.append("")

# --- bench matrix ---
rows = {}
for lines in runs:
    for ln in lines:
        m = re.match(r"BENCH n=(\d+) sp=(\d+) mode=(\S+)\s+ticks=(\d+) avg=(\S+ \S+) p50=(\S+ \S+) p95=(\S+ \S+) p99=(\S+ \S+) max=(\S+ \S+) wall_ms=([\d.]+) \| alive=(\d+) total=(\d+) veg=([\d.]+) cover=([\d.]+)%", ln)
        if m:
            k = (int(m.group(1)), int(m.group(2)), m.group(3))
            rows.setdefault(k, []).append({
                "ticks": int(m.group(4)),
                "avg": parse_us(m.group(5)), "p50": parse_us(m.group(6)),
                "p95": parse_us(m.group(7)), "p99": parse_us(m.group(8)), "max": parse_us(m.group(9)),
                "wall": float(m.group(10)), "alive": int(m.group(11)), "total": int(m.group(12)),
                "veg": float(m.group(13)), "cover": float(m.group(14)),
            })
out.append("BENCH MATRIX (median of 3 runs; per-tick)")
out.append(f"{'n':>4} {'sp':>3} {'mode':<13} {'ticks':>5} {'avg':>10} {'p50':>10} {'p95':>10} {'p99':>10} {'max':>10}  alive total  veg  cover")
for k in sorted(rows):
    r = rows[k]
    med = lambda f: statistics.median([x[f] for x in r])
    out.append(f"{k[0]:>4} {k[1]:>3} {k[2]:<13} {r[0]['ticks']:>5} {fmt_us(med('avg')):>10} {fmt_us(med('p50')):>10} {fmt_us(med('p95')):>10} {fmt_us(med('p99')):>10} {fmt_us(med('max')):>10}  {r[0]['alive']:>5} {r[0]['total']:>5} {r[0]['veg']:>5.1f} {r[0]['cover']:>5.1f}%")
out.append("")

# --- micro ---
micro = {}
for lines in runs:
    for ln in lines:
        if ln.startswith("MICRO "):
            key = ln.split(":")[0].strip()
            nums = re.findall(r"([\d.]+)\s*(ms|µs|ns)", ln)
            micro.setdefault(key, []).append((ln, [parse_us(a + " " + b) for a, b in nums]))
out.append("MICRO (median of 3 runs; median_first 单位 µs；明细见 run1 行)")
for key in micro:
    entries = micro[key]
    # 取第一组数值（主耗时）的中位
    firsts = [e[1][0] for e in entries]
    out.append(f"{key}  -> median_first={statistics.median(firsts):.1f} (µs)  | run1: {entries[0][0]}")
out.append("")

# --- sweep ---
out.append("SENSITIVITY SWEEP (run1)")
for ln in runs[0]:
    if ln.startswith("SWEEP "):
        out.append(ln)
out.append("")
out.append("Done.")

txt = "\n".join(out) + "\n"
open(os.path.join(RES, "summary.txt"), "w", encoding="utf-8").write(txt)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
print(txt)
