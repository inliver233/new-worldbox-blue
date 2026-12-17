import sys, re, html
from html.parser import HTMLParser

class P(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out=[]; self.skip=0; self.in_body=False
    def handle_starttag(self,tag,attrs):
        t=tag.lower()
        if t in ('script','style','noscript','svg'): self.skip+=1
        if t=='body': self.in_body=True
        if t in ('p','div','li','tr','h1','h2','h3','h4','h5','br','section','article','header','footer','blockquote','pre','table'):
            self.out.append('\n')
        if t in ('h1','h2','h3','h4'): self.out.append('\n## ')
        if t=='li': self.out.append('- ')
        if t=='a':
            d=dict(attrs).get('href')
            if d: self.out.append(' <'+d+'> ')
        if t=='img':
            d=dict(attrs); a=d.get('alt')
            if a: self.out.append('[img alt="'+a+'"] ')
        if t in ('td','th'): self.out.append(' | ')
    def handle_endtag(self,tag):
        t=tag.lower()
        if t in ('script','style','noscript','svg') and self.skip>0: self.skip-=1
        if t in ('p','div','li','tr','h1','h2','h3','h4','blockquote','section'): self.out.append('\n')
    def handle_data(self,data):
        if self.skip==0:
            self.out.append(data)

raw=open(sys.argv[1],'r',encoding='utf-8',errors='replace').read()
p=P(); p.feed(raw)
txt=''.join(p.out)
txt=re.sub(r'[ \t\r\f\v]+',' ',txt)
txt=re.sub(r'\n[ \t]+','\n',txt)
txt=re.sub(r'\n{3,}','\n\n',txt)
sys.stdout.buffer.write(txt.encode("utf-8","replace"))
