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
            before = out[-1] if out else ''
            after = s[j+1] if j+1 < n else ''
            has_before = before.endswith('`')
            has_after = after == '`'
            if has_before and not has_after:
                out[-1] = before[:-1]
            elif has_after and not has_before:
                j += 1  # skip the stray backtick
            out.append(s[i:j+1])
            i = j + 1
        else:
            out.append(s[i]); i += 1
    return ''.join(out)

for p in ['从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md',
          '从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.fusion-notes.md']:
    s = open(p, encoding='utf-8').read()
    s = balance(s)
    s = s.replace('`SystemId` 以 `〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕` 为唯一真源',
                  '`SystemId` 以 `〔R0:C-02/SYS-0001〕`–`〔R0:C-02/SYS-8000〕` 为唯一真源')
    s = s.replace('`freq.ron` 与 `〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`/SYS 一致',
                  '`freq.ron` 与 `〔R0:C-02/SYS-0001〕`–`〔R0:C-02/SYS-8000〕` 一致')
    s = s.replace('〔R0:C-03/ID-04〕；C-02/STAGE', '〔R0:C-03/ID-04〕；〔R0:C-02/STAGE-01〕')
    open(p, 'w', encoding='utf-8', newline='\n').write(s)
    # report unbalanced backtick-after-R0
    bad = len(re.findall(r'〔R0:[^〕]+〕`', s))
    print(p.split('/')[-1], 'cjk', len(re.findall(r'[\u4e00-\u9fff]', s)), 'R0', s.count('〔R0:'), 'trailing-backtick-after-R0', bad, 'lines', s.count('\n')+1)
