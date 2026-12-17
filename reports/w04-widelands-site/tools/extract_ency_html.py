#!/usr/bin/env python3
"""Extract structured records from saved encyclopedia HTML pages (raw HTML, not text)
into per-tribe Markdown tables + encyclopedia.json.
Usage: python -I extract_ency_html.py <web_refs_dir> <out_dir>
"""
import html as htmlmod
import json
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8", errors="replace")

TRIBES = [
    ("barbarians", 71, 72, 73),
    ("empire", 74, 75, 76),
    ("atlanteans", 77, 78, 79),
    ("frisians", 80, 81, 82),
    ("amazons", 83, 84, 85),
]
TYPE = {"W": "warehouse", "P": "production", "M": "military", "T": "training"}


def clean(s):
    s = re.sub(r"<br\s*/?>", " ", s)
    s = re.sub(r"<[^>]+>", " ", s)
    s = htmlmod.unescape(s)
    return re.sub(r"\s+", " ", s).strip()


def parse_buildings(h):
    recs = []
    for m in re.finditer(r'<div class="size-(\w+)">(.*?)(?=<div class="size-|<div class="type-|</form>|$)', h, re.S):
        block = m.group(2)
        cap = re.search(r"<caption[^>]*>([^<]*)</caption>", block)
        caption = cap.group(1).strip() if cap else m.group(1)
        for rm in re.finditer(r'<tr class="[^"]*type-(\w+)" id="([^"]+)">(.*?)</tr>', block, re.S):
            typ, iname, row = rm.group(1), rm.group(2), rm.group(3)
            tds = re.findall(r"<td[^>]*>(.*?)</td>", row, re.S)
            if len(tds) < 5:
                continue
            name = clean(re.search(r"<a [^>]*>(.*?)</a>", tds[0], re.S).group(1)) if re.search(r"<a ", tds[0]) else clean(tds[0])
            name = re.sub(r"\s*\(img:.*$", "", name)
            # name cell contains name text then img alt; use first text node
            raw0 = re.sub(r"<img[^>]*>", "", tds[0])
            name = clean(re.search(r"<a [^>]*>(.*?)</a>", raw0, re.S).group(1)) if "<a " in raw0 else clean(raw0)
            desc = clean(re.sub(r'<div class="small scripting">.*?</div>', "", tds[1], re.S))
            cost = [(int(n), w) for n, w in re.findall(r'(\d+) x <img[^>]*alt="([^"]+)"', tds[2])]
            prod = re.findall(r'<img[^>]*alt="([^"]+)"', tds[3])
            store = [(int(n), w) for n, w in re.findall(r'(\d+) x <img[^>]*alt="([^"]+)"', tds[4])]
            recs.append({"name": name, "internal": iname, "caption": caption, "type": TYPE.get(typ, typ), "desc": desc, "cost": cost, "produces": prod, "stores": store})
    return recs


def split_rows(h, suffix):
    """Split HTML at <tr class=... id="X{suffix}"> starts; return [(iname, segment)]."""
    pat = re.compile(r'<tr class="[^"]*" id="([^"]+)%s">' % re.escape(suffix))
    ms = list(pat.finditer(h))
    out = []
    for i, m in enumerate(ms):
        end = ms[i + 1].start() if i + 1 < len(ms) else min(len(h), m.end() + 6000)
        out.append((m.group(1), h[m.end():end]))
    return out


def parse_wares(h):
    recs = []
    for iname, seg in split_rows(h, "-row"):
        # first two top-level cells: name, description; the rest is the nested At/By table
        m1 = re.search(r"<td[^>]*>(.*?)</td>", seg, re.S)
        if not m1:
            continue
        m2 = re.search(r"<td[^>]*>(.*?)</td>", seg[m1.end():], re.S)
        if not m2:
            continue
        cell0 = m1.group(1)
        cell1 = m2.group(1)
        sub = seg[m1.end() + m2.end():]
        raw0 = re.sub(r"<img[^>]*>", "", cell0)
        name = clean(re.search(r"<a [^>]*>(.*?)</a>", raw0, re.S).group(1)) if "<a " in raw0 else clean(raw0)
        desc = clean(re.sub(r'<div class="small scripting">.*?</div>', "", cell1, flags=re.S))
        at, by = [], []
        for a, b in re.findall(r"<tr>\s*<td>(.*?)</td>\s*<td>(.*?)</td>\s*</tr>", sub, re.S):
            for nm in re.findall(r'<a [^>]*href="([^"]+)"[^>]*>(.*?)</a>', a, re.S):
                at.append(clean(re.sub(r"<img[^>]*>", "", nm[1])))
            for nm in re.findall(r'<a [^>]*href="([^"]+)"[^>]*>(.*?)</a>', b, re.S):
                by.append(clean(re.sub(r"<img[^>]*>", "", nm[1])))
        recs.append({"name": name, "internal": iname, "desc": desc, "produced_at": at, "produced_by": by})
    return recs


def parse_workers(h):
    recs = []
    for iname, seg in split_rows(h, ""):
        tds = re.findall(r"<td[^>]*>(.*?)</td>", seg, re.S)
        if len(tds) < 3:
            continue
        raw0 = re.sub(r"<img[^>]*>", "", tds[0])
        name = clean(re.search(r"<a [^>]*>(.*?)</a>", raw0, re.S).group(1)) if "<a " in raw0 else clean(raw0)
        tds1 = re.sub(r'<div class="small scripting">.*?</div>', "", tds[1], flags=re.S)
        lis = [clean(li) for li in re.findall(r"<li>(.*?)</li>", tds1, re.S)]
        desc = clean(re.sub(r"<ul>.*?</ul>", "", tds1, flags=re.S))
        works = []
        for nm in re.findall(r'<a [^>]*href="\.\./buildings/#[^"]+"[^>]*>(.*?)</a>', tds[2], re.S):
            w = clean(re.sub(r"<img[^>]*>", "", nm))
            if w:
                works.append(w)
        recs.append({"name": name, "internal": iname, "desc": desc, "works_at": works, "promotion": lis})
    return recs


def main():
    d, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    allb, allw, allk = [], [], []
    summary = {}
    for tribe, b, w, k in TRIBES:
        hb = open(os.path.join(d, "page-%d.html" % b), encoding="utf-8", errors="replace").read()
        hw = open(os.path.join(d, "page-%d.html" % w), encoding="utf-8", errors="replace").read()
        hk = open(os.path.join(d, "page-%d.html" % k), encoding="utf-8", errors="replace").read()
        lb = parse_buildings(hb)
        lw = parse_wares(hw)
        lk = parse_workers(hk)
        for r in lb + lw + lk:
            r["tribe"] = tribe
        allb += lb
        allw += lw
        allk += lk
        summary[tribe] = {"buildings": len(lb), "wares": len(lw), "workers": len(lk)}
        with open(os.path.join(out, "encyclopedia_%s.md" % tribe), "w", encoding="utf-8", newline="\n") as f:
            f.write("# %s 百科结构化表（抓取自 https://www.widelands.org/encyclopedia/%s/ ，原始页 page-%d/%d/%d）\n\n" % (tribe, tribe, b, w, k))
            f.write("## 建筑（%d）\n\n| 建筑 | 内部名 | 分组 | 类型 | 建造成本 | 产出 | 存储 | 说明 |\n|---|---|---|---|---|---|---|---|\n" % len(lb))
            for r in lb:
                cost = ", ".join("%d %s" % (n, x) for n, x in r["cost"])
                f.write("| %s | `%s` | %s | %s | %s | %s | %s | %s |\n" % (r["name"], r["internal"], r["caption"], r["type"], cost, ", ".join(r["produces"]), ", ".join("%d %s" % (n, x) for n, x in r["stores"]), r["desc"].replace("|", "/")))
            f.write("\n## 货物（%d）\n\n| 货物 | 内部名 | 生产建筑 | 生产工人 | 说明 |\n|---|---|---|---|---|\n" % len(lw))
            for r in lw:
                f.write("| %s | `%s` | %s | %s | %s |\n" % (r["name"], r["internal"], ", ".join(r["produced_at"]), ", ".join(r["produced_by"]), r["desc"].replace("|", "/")))
            f.write("\n## 工人（%d）\n\n| 工人 | 内部名 | 工作地 | 晋升/升级 | 说明 |\n|---|---|---|---|---|\n" % len(lk))
            for r in lk:
                f.write("| %s | `%s` | %s | %s | %s |\n" % (r["name"], r["internal"], ", ".join(r["works_at"]), "; ".join(r["promotion"]), r["desc"].replace("|", "/")))
    json.dump({"summary": summary, "buildings": allb, "wares": allw, "workers": allk}, open(os.path.join(out, "encyclopedia.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
