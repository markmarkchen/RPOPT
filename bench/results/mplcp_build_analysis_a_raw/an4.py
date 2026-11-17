import json,glob,collections,statistics as st
P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
NAMES={'A':['cycles','instr','branches','br_miss','stall_fe'],'B':['cycles','instr','l1d_fill','dram_fill','l2_miss'],'C':['cycles','instr','dtlb_l1m','dtlb_l2m','itlb_l2m'],
 'D':['cycles','instr','l1i_miss','ic_fill_l2','ic_fill_sys'],'E':['cycles','instr','uopq_empty','disp_st1','disp_st2'],'F':['cycles','instr','ic_fetch_stall','ls_stall','fill_l3']}
PH=["law_tab","law_kkt","start_lp","cheb","clip","box","box_fb","rows","shared","facet","guard","misc"]
D=collections.defaultdict(dict)
for f in glob.glob('/tmp/ba/hwc_*.json'):
    j=json.load(open(f)); r=j['res']; D[r['problem']][r['set']]=r
def phase_table(p):
    """returns {side: {phase: {metric: value per solve}}, total: {metric: per solve}} ; metrics: ns, cycles, instr, + events, pf, allocs, bytes, calls"""
    out={}
    w=D[p]['A']['winner']
    for side,name in (('m','mplcp'),('w',w)):
        ph={q:collections.defaultdict(list) for q in PH}
        tot=collections.defaultdict(list)
        for s,r in D[p].items():
            x=r[name]; reps=x['reps']
            cal=[c/r['ncal'] for c in r['calib']]
            names=NAMES[s]+['page_faults','allocs','alloc_bytes']
            for k in range(8):
                tot[names[k]+'@'+s].append(x['ptot'][k]/reps)
            tot['ns'].append(x['ptot_ns']/reps)
            for o in ('o0','o1','o2'):
                hw=x[o]['hw']
                for qi,q in enumerate(PH):
                    row=hw[qi]; calls=row[8]
                    for k in range(8):
                        v=(row[k]-calls*cal[k])/reps
                        ph[q][names[k]+'@'+s].append((o,v))
                    ph[q]['ns@'+s].append((o,x[o]['ns'][qi]/reps))
                    ph[q]['calls@'+s].append((o,calls/reps))
        # collapse: sum over outcomes within set, then median over sets
        res={}
        for q in PH:
            m={}
            for key,l in ph[q].items():
                s=key.split('@')[1] if '@' in key else ''
                m[key]=l
            # sum over outcomes per set
            agg={}
            for key,l in m.items():
                # l order: for each set, o0,o1,o2
                vals=[v for o,v in l]
                n=len(vals)//3
                per=[sum(vals[3*i:3*i+3]) for i in range(n)]
                agg[key]=st.median(per) if per else 0
            res[q]=agg
        res['total']={k:st.median(v) for k,v in tot.items()}
        out[side]=res
    return out
def metric(tab,side,q,name):
    """cycles/instr: median across the six sets; events: from their set"""
    d=tab[side][q]
    return d
def cyc_ins(d):
    c=st.median([d[k] for k in d if k.startswith('cycles@')])
    i=st.median([d[k] for k in d if k.startswith('instr@')])
    return c,i
if __name__=='__main__':
    allp={}
    for p in sorted(D):
        allp[p]=phase_table(p)
    json.dump(allp,open('/tmp/ba/phases.json','w'))
    p='pop_021'
    t=allp[p]
    for side in 'mw':
        c,i=cyc_ins(t[side]['total']); print(side,'total cycles %.1fM instr %.1fM ns %.1f'%(c/1e6,i/1e6,t[side]['total']['ns@A']/1e6 if 'ns@A' in t[side]['total'] else t[side]['total'].get('ns',0)/1e6))
        for q in PH:
            d=t[side][q]
            if d.get('calls@A',0)==0: continue
            c,i=cyc_ins(d); print(' ',q,'cyc %.2fM instr %.2fM ipc %.2f calls %.0f'%(c/1e6,i/1e6,i/max(c,1),d['calls@A']),'ns %.2fms'%(d['ns@A']/1e6))
