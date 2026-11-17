import json,statistics as st,collections
P=json.load(open('/tmp/ba/phases.json'))
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
EVS=['br_miss','stall_fe','l1d_fill','dram_fill','l2_miss','dtlb_l1m','dtlb_l2m','l1i_miss','ic_fill_l2','ic_fill_sys','uopq_empty','disp_st2','page_faults','allocs','alloc_bytes']
SETOF={'br_miss':'A','stall_fe':'A','l1d_fill':'B','dram_fill':'B','l2_miss':'B','dtlb_l1m':'C','dtlb_l2m':'C','l1i_miss':'D','ic_fill_l2':'D','ic_fill_sys':'D','uopq_empty':'E','disp_st2':'E','page_faults':'A','allocs':'A','alloc_bytes':'A'}
def cyc_ins(d):
    return (st.median([d[k] for k in d if k.startswith('cycles@')]),st.median([d[k] for k in d if k.startswith('instr@')]))
def rates(probs,side,phs,set_calls=True):
    c=i=0;ev=collections.Counter();ki=collections.Counter()
    for p in probs:
        t=P[p]
        for q in phs:
            d=t[side][q]
            if d.get('calls@A',0)==0: continue
            a,b=cyc_ins(d);c+=a;i+=b
            for e in EVS:
                s=SETOF[e]
                ev[e]+=d.get(e+'@'+s,0)
                ki[e]+=d.get('instr@'+s,0)
    r={'cycles':c,'instr':i,'ipc':i/c if c else 0}
    for e in EVS: r[e]=ev[e]/ki[e]*1e3 if ki[e] else 0   # per kinstr
    return r
def show(name,r):
    print("%-28s ipc %.2f cyc %.0fM ins %.0fM | "%(name,r['ipc'],r['cycles']/1e6,r['instr']/1e6)+" ".join("%s %.3f"%(e,r[e]) for e in EVS))
if __name__=='__main__':
    for grp,(mp,wp) in {'law':(['law_tab','law_kkt'],['law_kkt']),'cheb':(['start_lp','cheb','clip'],['start_lp','cheb']),'box':(['box'],[]),'rows':(['rows'],[]),'redund':(['box','rows','shared'],['shared']),'facet':(['facet','guard'],['facet','misc'])}.items():
        print('==',grp)
        show('mplcp',rates(core,'m',mp))
        if wp: show('winner',rates(core,'w',wp))
    print('== phases individually (mplcp, core)')
    for q in ['law_tab','law_kkt','start_lp','cheb','clip','box','box_fb','rows','shared','facet']:
        show(q,rates(core,'m',[q]))
    print('== phases individually (winner, core)')
    for q in ['law_kkt','start_lp','cheb','shared','facet','misc']:
        show(q,rates(core,'w',[q]))
