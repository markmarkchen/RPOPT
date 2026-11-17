import json,statistics as st
PH=json.load(open('/tmp/ba/phases.json'));W=json.load(open('/tmp/ba/whole.json'))
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
def led(p,alg): return json.load(open(f'/tmp/ba/ledger_{p}_{alg}.json'))['res']
phs=['law_tab','law_kkt','start_lp','cheb','clip','box','rows','shared','facet','guard','misc']
print('| problem | solver | total allocs / region | bytes / region | '+' | '.join(phs)+' | outside build phases |')
print('|:--|:--|--:|--:|'+'--:|'*(len(phs)+1))
for p in core:
    n=W[p]['regions']
    for side,name in (('m','mplcp'),('w',W[p]['w_name'])):
        t=PH[p][side]
        vals=[]
        s=0
        for q in phs:
            d=t[q];v=d.get('allocs@A',0)  # allocs captured in set A (all sets give the same)
            vals.append(v/n);s+=v
        tot=W[p][side]['allocs']
        print('| %s | %s | %.0f | %.0f | '%(p,name,tot/n,W[p][side]['alloc_bytes']/n)+' | '.join('%.1f'%v for v in vals)+' | %.0f |'%((tot-s)/n))
print()
print('| problem | seen entries (fresh candidates) | table bytes (60% load, 32 B entries, power of two) | lookups per region (candidates + index probes) | peak live parent tableaux | bytes per tableau (T + rho) | live tableaux total |')
print('|:--|--:|--:|--:|--:|--:|--:|')
for p in core:
    L=led(p,'mplcp');x=L['x'];n=L['regions'];ts=L['tab_stats']
    sz=json.load(open(f'/tmp/ba/sizes_{p}.json'))
    N=x[7];cap=1024
    while (N+1)*10>cap*6: cap*=2
    tb=sz['tab_t_bytes']+sz['tab_rho_bytes']
    print('| %s | %d | %.0f KB | %.1f | %d | %.1f KB | %.0f KB |'%(p,N,cap*32/1024,(x[6]+x[3])/n,ts[0],tb/1024,ts[0]*tb/1024))
print()
print('| problem | rows n | nt | region bytes (mean) | Item | Cand | Tab | CriticalRegion |')
print('|:--|--:|--:|--:|--:|--:|--:|--:|')
for p in core:
    sz=json.load(open(f'/tmp/ba/sizes_{p}.json'));s=sz['sizes']
    print('| %s | %d | %d | %d | %d | %d | %d | %d |'%(p,sz['n_rows'],sz['nt'],sz['region_bytes_mean'],s['Item'],s['Cand'],s['Tab'],s['CriticalRegion']))
