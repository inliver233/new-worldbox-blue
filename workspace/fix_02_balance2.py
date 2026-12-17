# -*- coding: utf-8 -*-
import re

def balance(s):
    out = []
    i = 0
    n = len(s)
    while i < n:
        if s.startswith('〔R0:', i):
            j = s.find('〕', i)
            if j == -1:
                out.append(s[i:]); break
            prev = s[i-1] if i > 0 else ''
            nxt = s[j+1] if j+1 < n else ''
            tok = s[i:j+1]
            if prev == '`' and nxt == '`':
                out.append(tok); i = j + 1
            elif prev == '`' and nxt != '`':
                # remove the opening backtick already emitted
                if out and out[-1] == '`':
                    out.pop()
                out.append(tok); i = j + 1
            elif prev != '`' and nxt == '`':
                out.append(tok); i = j + 2   # skip stray closing backtick
            else:
                out.append(tok); i = j + 1
        else:
            out.append(s[i]); i += 1
    return ''.join(out)

for p in ['从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md',
          '从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.fusion-notes.md']:
    s = open(p, encoding='utf-8').read()
    s = balance(s)
    open(p, 'w', encoding='utf-8', newline='\n').write(s)
    unb = 0
    for m in re.finditer(r'〔R0:[^〕]+〕', s):
        b = s[m.start()-1] if m.start() > 0 else ''
        a = s[m.end()] if m.end() < len(s) else ''
        if (b == '`') != (a == '`'):
            unb += 1
    print(p.split('/')[-1], 'cjk', len(re.findall(r'[\u4e00-\u9fff]', s)), 'unbalanced', unb, 'lines', s.count('\n')+1)
