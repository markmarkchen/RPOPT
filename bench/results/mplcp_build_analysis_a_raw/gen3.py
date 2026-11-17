import json
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
def led(p,alg): return json.load(open(f'/tmp/ba/ledger_{p}_{alg}.json'))['res']
P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
print('| problem | instrumented solve ms | builds (all phases) % | adjacent (neighbour search) % | per-region overhead outside adjacent % | tableau (rebuild + update) % | rest % | adjacent ns per region (us) | overhead ns per region (us) |')
print('|:--|--:|--:|--:|--:|--:|--:|--:|--:|')
for p in core:
    L=led(p,'mplcp');T=L['solve_ms']*1e6;n=L['regions']
    b=L['o0']['total_ns'] or sum(L['o0']['ns']);b=max(b,sum(L['o0']['ns'][i] for i in (0,1,2,3,4,5,7,8,9,10)))
    adj=sum(L['sc_ns']);ov=sum(L["ov_ns"][:6])-sum(L["sc_ns"]);tab=L['tab_ns']+L['gl'][1]
    rest=T-b-adj-ov-tab
    print('| %s | %.1f | %.1f | %.1f | %.1f | %.1f | %.1f | %.1f | %.1f |'%(p,L['solve_ms'],b/T*100,adj/T*100,ov/T*100,tab/T*100,rest/T*100,adj/n/1e3,ov/n/1e3))
print()
for p in core[:3]:
    L=led(p,'mplcp'); print(p,'ov_ns',L['ov_ns'],'sc_n',L['sc_n'],'sc_ns',L['sc_ns'])
