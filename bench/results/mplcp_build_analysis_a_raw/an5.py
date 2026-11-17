import json,statistics as st
P=json.load(open('/tmp/ba/phases.json'));W=json.load(open('/tmp/ba/whole.json'));P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
GM={'law':(['law_tab','law_kkt'],['law_kkt']),'cheb':(['start_lp','cheb','clip'],['start_lp','cheb']),
    'redund':(['box','rows','shared'],['shared']),'facet':(['facet','guard'],['facet','misc'])}
def cyc_ins(d):
    return (st.median([d[k] for k in d if k.startswith('cycles@')]),st.median([d[k] for k in d if k.startswith('instr@')]))
def grp(t,side,phs):
    c=i=0;calls=0
    for q in phs:
        d=t[side][q]
        if d.get('calls@A',0)==0: continue
        a,b=cyc_ins(d);c+=a;i+=b
    return c,i
def table(p):
    t=P[p];w=W[p]
    wc=w['w']['cycles']
    rows={}
    sums={'m':[0,0],'w':[0,0]}
    for g,(mp,wp) in GM.items():
        mc,mi=grp(t,'m',mp);xc,xi=grp(t,'w',wp)
        rows[g]=(mc,mi,xc,xi);sums['m'][0]+=mc;sums['m'][1]+=mi;sums['w'][0]+=xc;sums['w'][1]+=xi
    # residual from clean totals
    rc_m=w['m']['cycles']-sums['m'][0];ri_m=w['m']['instr']-sums['m'][1]
    rc_w=w['w']['cycles']-sums['w'][0];ri_w=w['w']['instr']-sums['w'][1]
    rows['resid']=(rc_m,ri_m,rc_w,ri_w)
    out={}
    for g,(mc,mi,xc,xi) in rows.items():
        cpi_w=xc/max(xi,1)
        dI=(mi-xi)*cpi_w   # cycles from instruction excess at the winner's CPI
        dC=mi*(mc/max(mi,1)-cpi_w)  # cycles from CPI excess
        out[g]=dict(mc=mc,mi=mi,xc=xc,xi=xi,dI=dI/wc*100,dC=dC/wc*100,tot=(mc-xc)/wc*100)
    return out,wc
if __name__=='__main__':
    core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
    for p in core:
        o,wc=table(p)
        gap=(W[p]['m']['cycles']-wc)/wc*100
        print(p,'gap %.1f%%'%gap,' '.join("%s:%.1f(I%.1f,C%.1f)"%(g,v['tot'],v['dI'],v['dC']) for g,v in o.items()))
