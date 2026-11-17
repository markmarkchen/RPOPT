import json,statistics as st,glob
P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
CN=['lp_solve','lp_feas','lp_feas_from','lp_feas_pt']
def load(p):
    j=json.load(open(f'/tmp/ba/cnt_{p}.json'));r=j['res'];w=r['winner']
    out={}
    for side,name in (('m','mplcp'),('w',w)):
        sel=[x for x in r['runs'] if x['name']==name]
        reps=sel[0]['reps']
        c=[sum(x['cnt'][k] for x in sel)/(len(sel)*reps) for k in range(24)]
        out[side]={'cnt':c,'regions':sel[0]['regions']}
    out['w_name']=w
    return out
def derive(o,side):
    c=o[side]['cnt'];n=o[side]['regions']
    calls=sum(c[0:4]);rows=sum(c[4:8]);cols=sum(c[8:12])
    piv=c[12]+c[13]
    return dict(lp_per_reg=calls/n, rows_avg=rows/max(calls,1), cols_avg=cols/max(calls,1), piv_rev=c[12]/n, piv_core=c[13]/n, piv_per_lp=piv/max(calls,1),
        box_steps=c[14]/n, box_opt=c[15]/n, init_state=c[16]/n, lu=c[17]/n, chain_calls=c[18]/n, by=[x/n for x in c[0:4]])
if __name__=='__main__':
    core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
    for p in core+[q for q in sorted(P0) if q not in core][:0]:
        o=load(p);m=derive(o,'m');w=derive(o,'w')
        print('%s LPs/reg m %.1f w %.1f | rows avg m %.1f w %.1f cols m %.1f w %.1f | piv/reg m %.1f (rev %.1f core %.1f) w %.1f (rev %.1f core %.1f) | piv/LP m %.2f w %.2f | box steps/reg %.1f opt %.1f init %.2f lu %.2f chain %.2f'%(p,m['lp_per_reg'],w['lp_per_reg'],m['rows_avg'],w['rows_avg'],m['cols_avg'],w['cols_avg'],m['piv_rev']+m['piv_core'],m['piv_rev'],m['piv_core'],w['piv_rev']+w['piv_core'],w['piv_rev'],w['piv_core'],m['piv_per_lp'],w['piv_per_lp'],m['box_steps'],m['box_opt'],m['init_state'],m['lu'],m['chain_calls']))
        print('   by entry m',[round(x,2) for x in m['by']],'w',[round(x,2) for x in w['by']])
