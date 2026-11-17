import json,re,statistics as st,glob,collections,sys
sys.path.insert(0,'/tmp/ba')
import an5,an7
P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
W=json.load(open('/tmp/ba/whole.json'));PH=json.load(open('/tmp/ba/phases.json'))
LED={}
def led(p,alg):
    return json.load(open(f'/tmp/ba/ledger_{p}_{alg}.json'))['res']
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
order=core+sorted([p for p in P0 if p not in core],key=lambda p:-P0[p][2])
PEN={'br_miss':16,'l1d_fill':5,'l2_miss':35,'dram_fill':200,'ic_fill_l2':10,'ic_fill_sys':35,'dtlb_l2m':25,'itlb_l2m':25}
def cause(p):
    r=W[p];m=r['m'];w=r['w']
    cpi_m=m['cycles']/m['instr'];cpi_w=w['cycles']/w['instr']
    d=(cpi_m-cpi_w)/cpi_w*100
    est={}
    for e,pen in PEN.items():
        if e in m and e in w:
            est[e]=(m[e]/m['instr']-w[e]/w['instr'])*pen/cpi_w*100   # percent of winner CPI
    top=sorted(est.items(),key=lambda x:-x[1])
    return d,top
def fmt(x,n=1): return ('%.'+str(n)+'f')%x
# table 1: phase 0
print('## T0')
print('| problem | winner | regions | mplcp ms | winner ms | pair ratio (3 tasks) | A/A | nodes | load | lex_lemke probes (walks sent to probe / prov probes) | walk fallbacks |')
for p in order:
    r=P0[p];L=led(p,'mplcp');ws=L['walk_stats']
    print('| %s | %s | %d | %.2f | %.2f | %.3f | %.3f | %s | %.0f | %d / %d | %d |'%(p,r[1],r[5],r[6],r[7],r[2],r[3],','.join(r[8]),r[9],ws[12],ws[18],L['resolve_fallbacks']))
# table: whole-solve counters
print('## T1')
print('| problem | time ratio ABBA | cycles ratio | instr ratio | CPI ratio | IPC mplcp | IPC winner | main CPI-excess candidate (est. % of winner CPI) |')
for p in order:
    r=W[p];m=r['m'];w=r['w']
    d,top=cause(p)
    c=', '.join('%s %+.1f'%(e,v) for e,v in top[:2])
    print('| %s | %.3f | %.3f | %.3f | %.3f | %.2f | %.2f | %s |'%(p,m['ns']/w['ns'],m['cycles']/w['cycles'],m['instr']/w['instr'],(m['cycles']/m['instr'])/(w['cycles']/w['instr']),m['instr']/m['cycles'],w['instr']/w['cycles'],c))
# table: split
print('## T2')
print('| problem | gap % of winner cycles | law I / C | cheb+start I / C | redundancy (box+rows+shared) I / C | facet I / C | search+other (residual) I | build calls m / w |')
for p in order:
    o,wc=an5.table(p)
    gap=(W[p]['m']['cycles']-wc)/wc*100
    L=led(p,'mplcp');Lw=led(p,W[p]['w_name'])
    print('| %s | %+.1f | %+.1f / %+.1f | %+.1f / %+.1f | %+.1f / %+.1f | %+.1f / %+.1f | %+.1f | %d / %d |'%(p,gap,o['law']['dI'],o['law']['dC'],o['cheb']['dI'],o['cheb']['dC'],o['redund']['dI'],o['redund']['dC'],o['facet']['dI'],o['facet']['dC'],o['resid']['dI']+o['resid']['dC'],L['o0']['n']+L['o1']['n']+L['o2']['n'],Lw['o0']['n']+Lw['o1']['n']+Lw['o2']['n']))
# table: counts
print('## T3')
print('| problem | regions | facets/reg | LPs/reg m / w | rows per LP m / w | n vars | pivots/LP m / w | LP pivots/reg m / w | chain steps/reg | chain LU/reg | chain calls/reg | row tests/reg (rows in -> kept) | allocs/solve m / w (per region) | minor faults m / w |')
for p in order:
    o=an7.load(p);m=an7.derive(o,'m');w=an7.derive(o,'w');L=led(p,'mplcp')
    ct=L['o0']['ct'];n=L['regions']
    rr=W[p]
    print('| %s | %d | %.1f | %.1f / %.1f | %.1f / %.1f | %d | %.1f / %.1f | %.0f / %.0f | %.1f | %.2f | %.2f | %.1f -> %.1f | %.0f / %.0f (%.0f / %.0f) | %.0f / %.0f |'%(p,n,L['facets_total']/n,m['lp_per_reg'],w['lp_per_reg'],m['rows_avg'],w['rows_avg'],m['cols_avg'],m['piv_per_lp'],w['piv_per_lp'],m['piv_rev']+m['piv_core'],w['piv_rev']+w['piv_core'],m['box_steps'],m['lu'],m['chain_calls'],ct[0]/n,ct[1]/n,rr['m']['allocs'],rr['w']['allocs'],rr['m']['allocs']/n,rr['w']['allocs']/n,rr['m']['page_faults'],rr['w']['page_faults']))
