#!/usr/bin/env python3
"""Convert a saved HTML page to readable plain text, keeping link targets inline.
Usage: python -I html2text.py <in.html> <out.txt>
"""
import html
import re
import sys
from html.parser import HTMLParser

SKIP = {"script", "style", "noscript", "svg"}
BLOCK = {"p", "div", "br", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "table", "ul", "ol", "section", "article", "pre", "blockquote", "hr"}


class Conv(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out = []
        self.skip = 0
        self.href = None
        self.in_pre = False

    def handle_starttag(self, tag, attrs):
        if tag in SKIP:
            self.skip += 1
            return
        if self.skip:
            return
        if tag in BLOCK:
            self.out.append("\n")
        if tag == "li":
            self.out.append("- ")
        if tag in ("h1", "h2", "h3", "h4"):
            self.out.append("## " if tag in ("h2", "h3", "h4") else "# ")
        if tag == "a":
            d = dict(attrs)
            self.href = d.get("href")
            if self.href:
                self.out.append("[")
        if tag == "img":
            d = dict(attrs)
            alt = d.get("alt")
            if alt:
                self.out.append("(img:%s)" % alt)
        if tag == "pre":
            self.in_pre = True

    def handle_endtag(self, tag):
        if tag in SKIP:
            if self.skip:
                self.skip -= 1
            return
        if self.skip:
            return
        if tag == "a":
            if self.href:
                self.out.append("](%s)" % self.href)
                self.href = None
        if tag in BLOCK:
            self.out.append("\n")
        if tag == "pre":
            self.in_pre = False

    def handle_data(self, data):
        if self.skip:
            return
        if self.in_pre:
            self.out.append(data)
        else:
            self.out.append(re.sub(r"\s+", " ", data))


def main():
    raw = open(sys.argv[1], "rb").read().decode("utf-8", "replace")
    # drop comments and inline scripts/styles early
    raw = re.sub(r"<!--.*?-->", "", raw, flags=re.S)
    p = Conv()
    p.feed(raw)
    text = "".join(p.out)
    text = html.unescape(text)
    text = re.sub(r"[ \t]+\n", "\n", text)
    text = re.sub(r"\n{3,}", "\n\n", text)
    text = re.sub(r"[ \t]{2,}", " ", text)
    with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as f:
        f.write(text.strip() + "\n")


if __name__ == "__main__":
    main()
