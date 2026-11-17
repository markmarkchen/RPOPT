import re,sys
def load(fn):
    tot=None; rows={}
    for l in open(fn):
        m=re.match(r'\s*([\d,]+) \(\s*([\d.]+)%\)\s+(.*)',l)
        if not m: continue
        ir=int(m.group(1).replace(',','')); name=m.group(3)
        if 'PROGRAM TOTALS' in name: tot=ir; continue
        name=re.sub(r' \[.*\]$','',name)
        name=name.split(':',1)[-1] if ':' in name else name
        name=re.sub(r'\s+',' ',name)
        rows[name]=max(rows.get(name,0),ir)
    return tot,rows
tot,rows=load(sys.argv[1])
n=int(sys.argv[2]) if len(sys.argv)>2 else 60
pat=sys.argv[3] if len(sys.argv)>3 else ''
print('TOTAL',tot)
for k,v in sorted(rows.items(),key=lambda x:-x[1]):
    if pat and not re.search(pat,k): continue
    print(f'{v/tot*100:6.2f}% {v:>16,} {k[:130]}')
    n-=1
    if n==0: break
