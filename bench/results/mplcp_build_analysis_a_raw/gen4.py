import re,json
W=json.load(open('/tmp/ba/whole.json'))
def cg(p,alg):
    t=open(f'/tmp/ba/cg_{p}_{alg}.txt').read()
    g=lambda pat:int(re.search(pat,t).group(1).replace(',',''))
    return dict(I=g(r'I\s+refs:\s+([\d,]+)'),D1=g(r'D1\s+misses:\s+([\d,]+)'),I1=g(r'I1\s+misses:\s+([\d,]+)'),LL=g(r'LL misses:\s+([\d,]+)'),MP=g(r'Mispredicts:\s+([\d,]+)'),BR=g(r'Branches:\s+([\d,]+)'))
print('| problem | solver | Ir (M) | D1 miss (k) | L2-size LL miss (k) | I1 miss (k) | branches (M) | mispredicts (k) |')
print('|:--|:--|--:|--:|--:|--:|--:|--:|')
for p in ['pop_054','pop_073','pop_021']:
    for alg in ['mplcp','combinatorial_graph']:
        c=cg(p,alg)
        print('| %s | %s | %.2f | %.1f | %.1f | %.1f | %.2f | %.1f |'%(p,alg,c['I']/1e6,c['D1']/1e3,c['LL']/1e3,c['I1']/1e3,c['BR']/1e6,c['MP']/1e3))
print()
print('| problem | Ir ratio (cachegrind) | Ir ratio (perf) | D1 miss ratio per Ir (cg) | L1d fills per instr ratio (perf) | LL(L2) miss per Ir (cg) | L2 miss per instr (perf) | mispredict per Ir ratio (cg) | br_miss per instr ratio (perf) |')
print('|:--|--:|--:|--:|--:|--:|--:|--:|--:|')
for p in ['pop_054','pop_073','pop_021']:
    a=cg(p,'mplcp');b=cg(p,'combinatorial_graph');r=W[p]
    f=lambda k:(r['m'][k]/r['m']['instr'])/(r['w'][k]/r['w']['instr'])
    print('| %s | %.3f | %.3f | %.2f | %.2f | %.2f | %.2f | %.2f | %.2f |'%(p,a['I']/b['I'],r['m']['instr']/r['w']['instr'],(a['D1']/a['I'])/(b['D1']/b['I']),f('l1d_fill'),(a['LL']/a['I'])/(b['LL']/b['I']),f('l2_miss'),(a['MP']/a['I'])/(b['MP']/b['I']),f('br_miss')))
