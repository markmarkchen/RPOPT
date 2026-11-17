import json,statistics as st
PH=json.load(open('/tmp/ba/phases.json'));W=json.load(open('/tmp/ba/whole.json'))
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
def ci(d): return (st.median([d[k] for k in d if k.startswith('cycles@')]),st.median([d[k] for k in d if k.startswith('instr@')]))
qs=['law_tab','law_kkt','start_lp','cheb','clip','box','rows','shared','facet']
print('| problem | solver | clean cycles (M) | '+' | '.join(qs)+' | rest of solve (search, tableau, Seen, queue) |')
print('|:--|:--|--:|'+'--:|'*(len(qs)+1))
for p in core:
    for side,name in (('m','mplcp'),('w',W[p]['w_name'])):
        t=PH[p][side];tot=W[p][side]['cycles'];vals=[];s=0
        for q in qs+['guard','misc']:
            d=t[q]
            c=ci(d)[0] if d.get('calls@A',0) else 0
            if q in qs: vals.append(c/tot*100)
            s+=c
        print('| %s | %s | %.1f | '%(p,name,tot/1e6)+' | '.join('%.1f'%v for v in vals)+' | %.1f |'%((tot-s)/tot*100))
print()
# instrumentation inflation
print('| problem | phase-run cycles / clean cycles, mplcp | winner |')
for p in core:
    t=PH[p]
    print('| %s | %.2f | %.2f |'%(p,ci(t['m']['total'])[0]/W[p]['m']['cycles'],ci(t['w']['total'])[0]/W[p]['w']['cycles']))
