import re,sys
def blocks(f):
    cur=None; out={}
    for l in open(f):
        m=re.match(r'\s*([\d,]+) \(\s*[\d.]+%\)\s+\*\s+(\S.*)$',l)
        if m:
            name=m.group(2); name=re.sub(r' \[.*\]$','',name); name=name.split(':',1)[-1]
            cur=(name,int(m.group(1).replace(',','')))
            out.setdefault(cur[0],[cur[1],{}])
            out[cur[0]][0]=max(out[cur[0]][0],cur[1])
            continue
        m=re.match(r'\s*([\d,]+) \(\s*[\d.]+%\)\s+>\s+(\S.*)$',l)
        if m and cur:
            nm=re.sub(r' \[.*\]$','',m.group(2)); nm=nm.split(':',1)[-1]
            nm=re.sub(r' \(\d+x\)$','',nm)
            d=out[cur[0]][1]; d[nm]=d.get(nm,0)+int(m.group(1).replace(',',''))
    return out
if __name__=='__main__':
    b=blocks(sys.argv[1])
    for fn in sys.argv[2:]:
        k=[x for x in b if x.endswith(fn)]
        for x in k[:1]:
            tot,ch=b[x]
            print(f'## {x} incl {tot:,}  callees sum {sum(ch.values()):,}  self {tot-sum(ch.values()):,}')
            for n,v in sorted(ch.items(),key=lambda t:-t[1])[:int(12)]:
                print(f'   {v:>11,} {n[:110]}')
