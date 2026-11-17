import re,sys
def blocks(fn):
    L=open(fn).read().split('\n'); out=[]; cur=None
    for l in L:
        if re.match(r'^\s*[\d,]+ \(\s*[\d.]+%\)\s+\*',l): cur=[l,[]]; out.append(cur)
        elif cur is not None and re.match(r'^\s*[\d,]+ \(\s*[\d.]+%\)\s+>',l): cur[1].append(l)
    return out
def parse(l):
    m=re.match(r'^\s*([\d,]+) \(\s*[\d.]+%\)\s+[>*]\s+(.*?)(?: \(([\d,]+)x\))?(?: \[.*\])?$',l)
    ir=int(m.group(1).replace(',','')); nm=m.group(2).split(':')[-1] if ':' in m.group(2) else m.group(2); 
    nm=m.group(2).rsplit(':',1)[-1] if '::' in m.group(2) else m.group(2)
    return ir,nm.strip(),int(m.group(3).replace(',','')) if m.group(3) else 0
def tot(fn):
    for l in open(fn):
        m=re.match(r'\s*([\d,]+) \(100.0%\)  PROGRAM TOTALS',l)
        if m: return int(m.group(1).replace(',',''))
def callees(fn,pat):
    agg={}
    for b in blocks(fn):
        if re.search(pat,b[0]):
            for c in b[1]:
                ir,nm,n=parse(c)
                a=agg.setdefault(nm,[0,0]); a[0]=max(a[0],ir) if False else a[0]+ir; a[1]+=n
    return agg
if __name__=='__main__':
    fn,pat=sys.argv[1],sys.argv[2]
    T=tot(fn); print('TOTAL %.3f G'%(T/1e9))
    for nm,(ir,n) in sorted(callees(fn,pat).items(),key=lambda x:-x[1][0])[:int(sys.argv[3]) if len(sys.argv)>3 else 12]:
        print(f'{ir/T*100:6.2f}% {ir/1e9:8.3f}G {n:>8}x {nm}')
