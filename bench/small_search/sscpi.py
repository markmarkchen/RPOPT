import glob,re,statistics as st
rows={}
for f in glob.glob('/tmp/sscpi/*.txt'):
    for l in open(f):
        m=re.match(r'(\S+) slot(\d) (\S+) ms (\S+) cycles (\S+) instr (\S+) cpi (\S+)',l)
        if m:
            p,s,a,ms,cy,ins,cpi=m.groups()
            rows.setdefault((p,int(s),a),[]).append((float(ms),float(cy),float(ins)))
def med(p,s,a,i): return st.median(x[i] for x in rows[(p,s,a)])
for p in ['pop_059','pop_014','pop_009','pop_021']:
    m0=(p,0,'mplcp'); m2=(p,2,'mplcp')
    print(p)
    for s,a in [(0,'mplcp'),(2,'mplcp'),(1,'parametric_daqp'),(3,'combinatorial_graph')]:
        print('  ',a,s,'ms %.4f cycles %.0f instr %.0f cpi %.3f'%(med(p,s,a,0),med(p,s,a,1),med(p,s,a,2),med(p,s,a,1)/med(p,s,a,2)))
    mp=(med(p,0,'mplcp',0)+med(p,2,'mplcp',0))/2
    for a,s in [('parametric_daqp',1),('combinatorial_graph',3)]:
        # per-task ratio median
        rs=[]
        for k in range(5):
            pass
        print('   ratio mplcp/%s time %.3f cycles %.3f instr %.3f'%(a,mp/med(p,s,a,0),(med(p,0,'mplcp',1)+med(p,2,'mplcp',1))/2/med(p,s,a,1),(med(p,0,'mplcp',2)+med(p,2,'mplcp',2))/2/med(p,s,a,2)))
    print('   A/A time %.3f'%(med(p,0,'mplcp',0)/med(p,2,'mplcp',0)))
