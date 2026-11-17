import glob,statistics as st,collections
R=collections.defaultdict(list); nodes=collections.defaultdict(list)
for f in sorted(glob.glob('/tmp/mb_out/time/*.txt')):
    L=open(f).read().strip().split('\n')
    h=L[0].split(); prob=h[h.index('problem')+1]; nodes[prob].append((h[1],h[3]))
    d={}
    for l in L[1:]:
        p=l.split(); d[p[0]]=float(p[3])
    if 'B' in d: R[(prob,'B/A')].append(d['B']/d['A'])
    if 'A2' in d: R[(prob,'A2/A')].append(d['A2']/d['A'])
    R[(prob,'A_ms')].append(d['A'])
for k,v in sorted(R.items()): print(k,len(v),'median %.3f'%st.median(v),'range %.3f-%.3f'%(min(v),max(v)))
for p,n in nodes.items(): print(p,'nodes',sorted(set(x[0] for x in n)),'load range',min(float(x[1]) for x in n),max(float(x[1]) for x in n))
