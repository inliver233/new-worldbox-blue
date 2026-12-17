import sys, os, re
from bs4 import BeautifulSoup

root = sys.argv[1]
links = []
for name in sorted(os.listdir(root)):
    if not re.match(r"page-\d+\.html$", name):
        continue
    p = os.path.join(root, name)
    with open(p, "r", encoding="utf-8", errors="replace") as f:
        html = f.read()
    soup = BeautifulSoup(html, "html.parser")
    title = soup.title.get_text(strip=True) if soup.title else ""
    main = soup.find("main") or soup.find("div", id="content") or soup.body
    # remove nav/script/style
    for t in main.find_all(["script", "style", "nav"]):
        t.decompose()
    lines = []
    for el in main.find_all(["h1","h2","h3","h4","h5","p","li","pre","blockquote","td","th"]):
        # skip nested duplicates: li containing p handled roughly
        txt = el.get_text("\n", strip=False)
        txt = re.sub(r"\n{2,}", "\n", txt).strip()
        if not txt:
            continue
        if el.name in ("h1","h2","h3","h4","h5"):
            lvl = int(el.name[1])
            lines.append("\n" + "#"*lvl + " " + txt)
        elif el.name == "pre":
            lines.append("```\n" + el.get_text().rstrip() + "\n```")
        elif el.name == "li":
            lines.append("- " + txt.replace("\n", " "))
        elif el.name in ("td","th"):
            lines.append("| " + txt.replace("\n", " "))
        else:
            lines.append(txt)
    # dedupe consecutive
    out = []
    for l in lines:
        if out and out[-1] == l:
            continue
        out.append(l)
    txt = "\n".join(out)
    with open(p[:-5] + ".txt", "w", encoding="utf-8") as f:
        f.write("TITLE: " + title + "\n\n" + txt)
    footer = soup.find("div", class_="nav-wrapper") or soup.find("nav", class_="nav-wide-wrapper")
    prev_next = ""
    if footer:
        a = footer.find_all("a")
        prev_next = " ; ".join(x.get_text(strip=True) + "=" + x.get("href","") for x in a)
    links.append((name, title, len(txt), prev_next))
with open(os.path.join(root, "pages_meta.tsv"), "w", encoding="utf-8") as f:
    for n,t,l,pn in links:
        f.write(f"{n}\t{l}\t{t}\t{pn}\n")
print("done", len(links))
