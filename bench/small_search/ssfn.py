import re,sys
def load(f):
    d={}
    for l in open(f):
        m=re.match(r'\s*([\d,]+) \(\s*[\d.]+%\)\s+(.*?):(\S.*?)(?: \[.*\])?\s*$',l)
        if not m: continue
        ir=int(m.group(1).replace(',',''));
        name=m.group(3)
        d[name]=max(d.get(name,0),ir)
    return d
if __name__=="__main__":
    d=load(sys.argv[1]); pat=sys.argv[2] if len(sys.argv)>2 else ''
    for k,v in sorted(d.items(),key=lambda x:-x[1]):
        if re.search(pat,k): print(f"{v:>12,} {k}")
