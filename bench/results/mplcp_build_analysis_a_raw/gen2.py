import json,sys,collections
sys.path.insert(0,'/tmp/ba')
import an5
W=json.load(open('/tmp/ba/whole.json'));P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
order=core+sorted([p for p in P0 if p not in core],key=lambda p:-P0[p][2])
def led(p,alg): return json.load(open(f'/tmp/ba/ledger_{p}_{alg}.json'))['res']
print('| problem | gap, cycles % | of which instructions % | of which CPI % | law | start+Chebyshev | redundancy (box, rows, shared) | facet, guard | search and other | build calls m / w |')
print('|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|')
for p in order:
    if p=='pop_081': continue
    o,wc=an5.table(p)
    wi=W[p]['w']['instr']
    g=lambda k:(o[k]['mi']-o[k]['xi'])/wi*100
    ti=(W[p]['m']['instr']-wi)/wi*100
    cpi=(W[p]['m']['cycles']/W[p]['m']['instr'])/(W[p]['w']['cycles']/W[p]['w']['instr'])
    gap=(W[p]['m']['cycles']-wc)/wc*100
    L=led(p,'mplcp');Lw=led(p,W[p]['w_name'])
    nb=lambda L:L['o0']['n']+L['o1']['n']+L['o2']['n']
    print('| %s | %+.1f | %+.1f | %+.1f | %+.1f | %+.1f | %+.1f | %+.1f | %+.1f | %d / %d |'%(p,gap,ti,(cpi-1)*100,g('law'),g('cheb'),g('redund'),g('facet'),g('resid'),nb(L),nb(Lw)))
# probe stats
print()
nz=[]
for p in order:
    L=led(p,'mplcp');ws=L['walk_stats']
    if any(ws): nz.append((p,[(i,v) for i,v in enumerate(ws) if v]))
print('walk_stats nonzero:',nz)
