#!/usr/bin/env python3
"""Print the main article body of saved .txt pages (trimming site nav/footer).
Usage: python -I body.py <dir> <n> [<n> ...] [--max N]
"""
import os
import sys
sys.stdout.reconfigure(encoding="utf-8", errors="replace")

FOOTERS = ("## Currently Online", "## Latest Posts", "## [Table of Contents]", "## This Page", "## Quick search", "## Navigation")


def body(text):
    lines = text.split("\n")
    start = None
    for i, l in enumerate(lines):
        if l.startswith("# "):
            start = i
            break
    if start is None:
        start = 0
    out = []
    for l in lines[start:]:
        if any(l.startswith(f) for f in FOOTERS):
            break
        out.append(l)
    # drop wiki edit-tool lines
    res = []
    for l in out:
        if l.startswith("- [Edit this article]") or l.startswith("- [Back to article]") or l.startswith("- [History]") or l.startswith("- [Backlinks]"):
            continue
        res.append(l)
    return "\n".join(res).strip()


def main():
    args = sys.argv[1:]
    maxc = 100000
    if "--max" in args:
        i = args.index("--max")
        maxc = int(args[i + 1])
        args = args[:i] + args[i + 2:]
    d = args[0]
    for n in args[1:]:
        p = os.path.join(d, "page-%s.txt" % n)
        t = body(open(p, encoding="utf-8").read())
        print("=========== page-%s (%d chars) ===========" % (n, len(t)))
        print(t[:maxc])


if __name__ == "__main__":
    main()
