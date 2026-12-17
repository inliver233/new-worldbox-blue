#!/usr/bin/env python3
"""Extract structured records from saved encyclopedia .txt pages into TSV/JSON.
Usage: python -I extract_ency.py <web_refs_dir> <out_dir>
"""
import json
import os
import re
import sys

TRIBES = [
    ("barbarians", 71, 72, 73),
    ("empire", 74, 75, 76),
    ("atlanteans", 77, 78, 79),
    ("frisians", 80, 81, 82),
    ("amazons", 83, 84, 85),
]


def body(text):
    lines = text.split("\n")
    start = next((i for i, l in enumerate(lines) if l.startswith("# ")), 0)
    out = []
    for l in lines[start:]:
        if l.startswith("## Currently Online") or l.startswith("## Latest Posts"):
            break
        out.append(l)
    return out


def parse_buildings(lines):
    recs = []
    size = None
    i = 0
    while i < len(lines):
        l = lines[i].strip()
        m = re.match(r"^\[ (.+?) \(img:", l) or re.match(r"^\[ (.+)$", l)
        if l.startswith("[ ") and i + 3 < len(lines) and "Internal name:" in lines[i + 3]:
            name = l[2:].strip()
            desc = ""
            m2 = re.search(r"\]\(([^)]+)\) (.*)", lines[i + 2] if i + 2 < len(lines) else "")
            if m2:
                desc = m2.group(1).strip()
            iname = re.search(r'Internal name: "([^"]+)"', lines[i + 3]).group(1)
            # gather cost/produces/stores until next record
            j = i + 4
            cost, prod, store = [], [], []
            mode = "cost"
            while j < len(lines):
                t = lines[j].strip()
                if t.startswith("[ ") and j + 3 < len(lines) and "Internal name:" in lines[j + 3]:
                    break
                if t in ("Warehouse", "Production", "Military", "Trainingsites") or t.startswith("Show Buildings") or t.startswith("[Encyclopedia"):
                    pass
                mm = re.match(r"\[ ?(\d+) x \(img:([^)]+)\) ?\]", t)
                if mm:
                    cost.append((int(mm.group(1)), mm.group(2)))
                else:
                    mm = re.match(r"\[?\(img:([^)]+)\)\]?\(([^)]+)\)", t)
                    if mm:
                        prod.append(mm.group(1))
                    else:
                        mm = re.match(r"\[ ?(\d+) x \(img:([^)]+)\) ?\]\(([^)]+)\)", t)
                        if mm:
                            store.append((int(mm.group(1)), mm.group(2)))
                j += 1
            recs.append({"tribe": None, "name": name, "internal": iname, "size": size, "desc": desc, "cost": cost, "produces": prod, "stores": store})
            i = j
            continue
        for s in ("Headquarters", "Small Buildings", "Medium Buildings", "Big Buildings", "Mines", "Warehouses"):
            if l == s or l.startswith(s + " "):
                size = s
        i += 1
    return recs


def parse_wares(lines):
    recs = []
    i = 0
    while i < len(lines):
        l = lines[i].strip()
        if l.startswith("[ ") and i + 3 < len(lines) and "Internal name:" in lines[i + 3]:
            name = l[2:].strip()
            m2 = re.search(r"\]\(([^)]+)\) (.*)", lines[i + 2])
            desc = m2.group(1).strip() if m2 else ""
            iname = re.search(r'Internal name: "([^"]+)"', lines[i + 3]).group(1)
            j = i + 4
            at, by = [], []
            mode = None
            while j < len(lines):
                t = lines[j].strip()
                if t.startswith("[ ") and j + 3 < len(lines) and "Internal name:" in lines[j + 3]:
                    break
                if t.startswith("At: By:"):
                    mode = "at"
                elif t.startswith("[") and mode:
                    nm = re.match(r"\[ ?(.+?) ?\n?", t)
                    if "](.." in t and "#" in t:
                        nm = re.match(r"\[(.+?)\]", t)
                        link = re.search(r"\(([^)]+)\)", t)
                        kind = "worker" if "/workers/" in (link.group(1) if link else "") else "building"
                        (by if kind == "worker" else at).append(nm.group(1).strip())
                j += 1
            recs.append({"name": name, "internal": iname, "desc": desc, "produced_at": at, "produced_by": by})
            i = j
            continue
        i += 1
    return recs


def parse_workers(lines):
    recs = []
    i = 0
    while i < len(lines):
        l = lines[i].strip()
        if l.startswith("[ ") and i + 3 < len(lines) and "Internal name:" in lines[i + 3]:
            name = l[2:].strip()
            m2 = re.search(r"\]\(([^)]+)\) (.*)", lines[i + 2])
            desc = m2.group(1).strip() if m2 else ""
            iname = re.search(r'Internal name: "([^"]+)"', lines[i + 3]).group(1)
            j = i + 4
            works = []
            becomes = []
            while j < len(lines):
                t = lines[j].strip()
                if t.startswith("[ ") and j + 3 < len(lines) and "Internal name:" in lines[j + 3]:
                    break
                if "will become:" in t:
                    becomes.append(re.sub(r"^- At experience level (\d+) he will become: \[ (.+?)\].*", r"\2 (exp \1)", t))
                if "Enhanced from:" in t:
                    becomes.append("enhanced-from " + re.sub(r"^- Enhanced from: \[ (.+?) \].*\(at experience level (\d+)\)", r"\1 (exp \2)", t))
                if t.startswith("[") and "](../buildings/#" in t:
                    nm = re.match(r"\[ ?(.+?)\]", t)
                    if nm:
                        works.append(nm.group(1).strip())
                j += 1
            recs.append({"name": name, "internal": iname, "desc": desc, "works_at": works, "becomes": becomes})
            i = j
            continue
        i += 1
    return recs


def main():
    d, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    allb, allw, allk = [], [], []
    summary = {}
    for tribe, b, w, k in TRIBES:
        lb = parse_buildings(body(open(os.path.join(d, "page-%d.txt" % b), encoding="utf-8").read()))
        lw = parse_wares(body(open(os.path.join(d, "page-%d.txt" % w), encoding="utf-8").read()))
        lk = parse_workers(body(open(os.path.join(d, "page-%d.txt" % k), encoding="utf-8").read()))
        for r in lb:
            r["tribe"] = tribe
        for r in lw:
            r["tribe"] = tribe
        for r in lk:
            r["tribe"] = tribe
        allb += lb
        allw += lw
        allk += lk
        summary[tribe] = {"buildings": len(lb), "wares": len(lw), "workers": len(lk)}
        # markdown table: buildings
        with open(os.path.join(out, "encyclopedia_%s.md" % tribe), "w", encoding="utf-8", newline="\n") as f:
            f.write("# %s 百科结构化表（抓取自 widelands.org/encyclopedia）\n\n" % tribe)
            f.write("## 建筑（%d）\n\n| 建筑 | 内部名 | 规模 | 建造成本 | 产出 | 存储 | 说明 |\n|---|---|---|---|---|---|---|\n" % len(lb))
            for r in lb:
                cost = ", ".join("%d %s" % (n, w) for n, w in r["cost"])
                f.write("| %s | `%s` | %s | %s | %s | %s | %s |\n" % (r["name"], r["internal"], r["size"], cost, ", ".join(r["produces"]), ", ".join(r["stores"]), r["desc"].replace("|", "/")))
            f.write("\n## 货物（%d）\n\n| 货物 | 内部名 | 由谁生产（建筑/工人） | 说明 |\n|---|---|---|---|\n" % len(lw))
            for r in lw:
                f.write("| %s | `%s` | %s / %s | %s |\n" % (r["name"], r["internal"], ", ".join(r["produced_at"]), ", ".join(r["produced_by"]), r["desc"].replace("|", "/")))
            f.write("\n## 工人（%d）\n\n| 工人 | 内部名 | 工作地 | 升级链 | 说明 |\n|---|---|---|---|---|\n" % len(lk))
            for r in lk:
                f.write("| %s | `%s` | %s | %s | %s |\n" % (r["name"], r["internal"], ", ".join(r["works_at"]), "; ".join(r["becomes"]), r["desc"].replace("|", "/")))
    json.dump({"summary": summary, "buildings": allb, "wares": allw, "workers": allk}, open(os.path.join(out, "encyclopedia.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
