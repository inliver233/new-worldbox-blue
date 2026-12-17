"""Extract readable text from fetched HTML files.
Usage: python -I extract.py <raw_dir> <out_dir>
Never executes page content; only parses with BeautifulSoup/lxml.
"""
import sys, os, re, json
from bs4 import BeautifulSoup

RAW = sys.argv[1]
OUT = sys.argv[2]
os.makedirs(OUT, exist_ok=True)

DROP = ["script", "style", "noscript", "nav", "header", "footer", "aside", "form",
        "iframe", "svg", "button", "select", "textarea", "template"]
CANDIDATES = ["article", "main", "[role=main]", ".post-content", ".entry-content",
              ".post-body", ".article-content", ".content", "#content", "#main", ".markdown-body",
              "article-body", ".blog-post", ".post", "body"]


def text_of(el):
    return re.sub(r"\n{3,}", "\n\n", el.get_text("\n", strip=True))


def pick_main(soup):
    soup_copy = soup
    for tag in soup_copy.find_all(DROP):
        tag.decompose()
    for c in CANDIDATES:
        try:
            els = soup_copy.select(c)
        except Exception:
            els = []
        if els:
            el = max(els, key=lambda e: len(text_of(e)))
            t = text_of(el)
            if len(t) > 400:
                return el, c, t
    body = soup_copy.body or soup_copy
    return body, "body", text_of(body)


def to_md(el):
    out = []
    seen = set()

    def walk(node):
        name = getattr(node, "name", None)
        if name is None:
            return
        if name in DROP:
            return
        if name in ("h1", "h2", "h3", "h4", "h5", "h6"):
            t = node.get_text(" ", strip=True)
            if t:
                out.append("\n" + "#" * int(name[1]) + " " + t + "\n")
            return
        if name == "p":
            t = node.get_text(" ", strip=True)
            if t:
                out.append(t + "\n")
            return
        if name == "pre":
            t = node.get_text("\n", strip=True)
            if t:
                out.append("```\n" + t + "\n```\n")
            return
        if name == "blockquote":
            t = node.get_text(" ", strip=True)
            if t:
                out.append("> " + t + "\n")
            return
        if name == "li":
            t = node.get_text(" ", strip=True)[:1200]
            if t:
                out.append("- " + t)
            return
        if name in ("table",):
            for tr in node.find_all("tr"):
                cells = [c.get_text(" ", strip=True) for c in tr.find_all(["td", "th"])]
                if cells:
                    out.append("| " + " | ".join(cells) + " |")
            out.append("")
            return
        if name == "img":
            alt = node.get("alt") or node.get("title") or ""
            if alt and len(alt) > 3:
                out.append(f"[图片: {alt[:200]}]")
            return
        for ch in node.children:
            walk(ch)

    walk(el)
    txt = "\n".join(out)
    txt = re.sub(r"\n{3,}", "\n\n", txt)
    return txt


meta = {}
for fn in sorted(os.listdir(RAW)):
    if not fn.endswith(".body"):
        continue
    idx = fn.split(".")[0]
    p = os.path.join(RAW, fn)
    raw = open(p, "rb").read()
    html = None
    for enc in ("utf-8", "latin-1"):
        try:
            html = raw.decode(enc)
            break
        except Exception:
            continue
    if html is None:
        html = raw.decode("utf-8", "ignore")
    try:
        soup = BeautifulSoup(html, "lxml")
    except Exception as e:
        meta[idx] = {"error": str(e)}
        continue
    title = soup.title.get_text(" ", strip=True) if soup.title else ""
    main, sel, plain = pick_main(soup)
    md = to_md(main)
    if len(md) < 200 and len(plain) > len(md):
        md = plain
    with open(os.path.join(OUT, f"{idx}.md"), "w", encoding="utf-8") as f:
        f.write(f"# [raw] {title}\n\n")
        f.write(md)
    meta[idx] = {"title": title, "selector": sel, "chars": len(md), "plain_chars": len(plain)}
json.dump(meta, open(os.path.join(OUT, "_meta.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
for k in sorted(meta, key=lambda x: (x.split("_")[0].zfill(3))):
    m = meta[k]
    print(k, m.get("chars"), m.get("selector"), "|", (m.get("title") or "")[:80])
