# -*- coding: utf-8 -*-
p = '从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md'
s = open(p, encoding='utf-8').read()
reps = [
 ('`〔R0:C-01/H-01〕` 起', '`〔R0:C-01/H-01〕`–`〔R0:C-01/H-12〕`'),
 ('`〔R0:C-02/STAGE-01〕` 起', '`〔R0:C-02/STAGE-01〕`–`〔R0:C-02/STAGE-08〕`'),
 ('`〔R0:C-03/CRATE-01〕` 起', '`〔R0:C-03/CRATE-01〕`–`〔R0:C-03/CRATE-14〕`'),
]
for a, b in reps:
    s = s.replace(a, b)
open(p, 'w', encoding='utf-8', newline='\n').write(s)
# report remaining lines containing "〕` 起"
for i, l in enumerate(s.split('\n'), 1):
    if '` 起' in l or '〕 起' in l:
        print(i, l[:120].encode('utf-8', 'replace').decode('utf-8', 'replace'))
print('done')
