import json,glob,collections,statistics as st
P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
T=collections.defaultdict(dict)
for f in glob.glob('/tmp/ba/total_*.json'):
    j=json.load(open(f)); r=j['res']; T[r['problem']][r['set']]=(j['node'],r)
EV={}  # event name -> (set, index)
NAMES={'A':['cycles','instr','branches','br_miss','stall_fe'],'B':['cycles','instr','l1d_fill','dram_fill','l2_miss'],'C':['cycles','instr','dtlb_l1m','dtlb_l2m','itlb_l2m'],
 'D':['cycles','instr','l1i_miss','ic_fill_l2','ic_fill_sys'],'E':['cycles','instr','uopq_empty','disp_st1','disp_st2'],'F':['cycles','instr','ic_fetch_stall','ls_stall','fill_l3']}
def per_solve(runs,name):
    sel=[r for r in runs if r['name']==name]
    reps=sel[0]['reps']
    tot=[sum(r['tot'][k] for r in sel)/(len(sel)*reps) for k in range(8)]
    ns=sum(r['tot_ns'] for r in sel)/(len(sel)*reps)
    return ns,tot
def agg(p):
    """per solver: dict of metric -> median over sets (cycles/instr/ns) and per-set events"""
    sets=T[p]; w=sets['A'][1]['winner']
    res={'m':{},'w':{}}
    ns={'m':[],'w':[]};cy={'m':[],'w':[]};ins={'m':[],'w':[]};ev={'m':{},'w':{}}
    flt={'m':[],'w':[]}
    for s,(nd,r) in sets.items():
        for side,name in (('m','mplcp'),('w',w)):
            n,t=per_solve(r['runs'],name)
            ns[side].append(n);cy[side].append(t[0]);ins[side].append(t[1])
            for k,en in enumerate(NAMES[s]):
                if k>=2: ev[side][en]=t[k]
            ev[side]['page_faults']=t[5]; ev[side]['allocs']=t[6]; ev[side]['alloc_bytes']=t[7]
    for side in 'mw':
        res[side]={'ns':st.median(ns[side]),'cycles':st.median(cy[side]),'instr':st.median(ins[side]),**ev[side]}
    res['w_name']=w; res['nodes']=sorted(set(nd for s,(nd,r) in sets.items())); res['load']=st.median([r['load_start'] for s,(nd,r) in sets.items()])
    res['regions']=sets['A'][1]['runs'][0]['regions']
    return res
if __name__=='__main__':
    R={p:agg(p) for p in T}
    json.dump(R,open('/tmp/ba/whole.json','w'))
    for p in sorted(R,key=lambda p:-P0[p][2]):
        r=R[p];m=r['m'];w=r['w']
        tr=m['ns']/w['ns'];ir=m['instr']/w['instr'];cr=m['cycles']/w['cycles']
        print("%-20s pair %.3f abba t %.3f cyc %.3f ins %.3f cpi %.3f | IPC m %.2f w %.2f"%(p,P0[p][2],tr,cr,ir,cr/ir,m['instr']/m['cycles'],w['instr']/w['cycles']))
