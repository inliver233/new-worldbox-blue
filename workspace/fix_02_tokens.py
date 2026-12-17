# -*- coding: utf-8 -*-
import re
p = '从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md'
s = open(p, encoding='utf-8').read()
reps = [
 ('〔R0:C-01/D-01..D-06〕', '〔R0:C-01/D-01〕–〔R0:C-01/D-06〕'),
 ('〔R0:C-01/H-01..H-12〕', '〔R0:C-01/H-01〕–〔R0:C-01/H-12〕'),
 ('〔R0:C-01/K-06、INV-01〕', '〔R0:C-01/K-06〕、〔R0:C-01/INV-01〕'),
 ('〔R0:C-01/STATE-01..03、FLAG-00..07〕', '〔R0:C-01/STATE-01〕–〔R0:C-01/STATE-03〕、〔R0:C-01/FLAG-00〕–〔R0:C-01/FLAG-07〕'),
 ('| R-MM §5.2（含 MM-01…MM-18） | 新增 `wb_api`/`wb_mod`/`wb_script`/`wb_net`/`wb_narrative`；',
  '| R-MM §5.2（含 MM-01…MM-18） | 新增 `wb_api`/`wb_mod`/`wb_script`/`wb_net`/`wb_narrative`（v0.2 后 `wb_script` 改保留名不建，`R0-DEC-03`）；'),
]
for a, b in reps:
    if a not in s:
        print('MISS', a[:40].encode('utf-8', 'replace').decode('utf-8'))
    s = s.replace(a, b)
open(p, 'w', encoding='utf-8', newline='\n').write(s)
r0 = open('synthesis/blueprint/CONTRACTS-R0.md', encoding='utf-8').read()
toks = sorted(set(re.findall(r'〔R0:([^〕]+)〕', s)))
bad = [t for t in toks if t not in r0]
print('tokens', len(toks), 'bad', bad)
print('cjk', len(re.findall(r'[\u4e00-\u9fff]', s)))
