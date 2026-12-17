import sys, re
for p in sys.argv[1:]:
    t = open(p, encoding="utf-8").read()
    cjk = len(re.findall(r"[\u4e00-\u9fff]", t))
    print(f"{p}\tcjk={cjk}\ttotal={len(t)}\tlines={t.count(chr(10))+1}")
