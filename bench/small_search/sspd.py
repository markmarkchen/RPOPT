import json
names=json.load(open('/tmp/ss_counter_names.json'))
X=["regions","facets","entry_skip","idx_skip","no_cand","with_cand","cands","fresh","dup","built"]
SC=["with_cand","th_omega_single","th_omega_multi","th_lambda_single","th_lambda_multi","th_regular_single","th_regular_multi","c1_known_noctx","c1_known_not_single","c1_known_single_lookup_fail","c1_known_single_slot_not_built","r1_pm_empty","r1_all_known","r1_members_empty","cert_skip","walk_empty","other_empty"]
for p in ['pop_059','pop_014','pop_009','pop_021']:
    d=json.load(open(f'/tmp/sscnt/cen.parametric_daqp.{p}.json'))
    c=dict(zip(names,d['counters']))
    keys=[k for k in names if k.startswith('Pd')]
    print(p,'PD',{k:c[k] for k in keys if c[k]}, 'regions',d['regions'])
    l=json.load(open(f'/tmp/sscnt/led.mplcp.{p}.json'))
    print(p,'MP x',dict(zip(X,l['x'])))
    print('   sc_n',{k:v for k,v in zip(SC,l['sc_n']) if v})
    print('   sc_ns',{k:v for k,v in zip(SC,l['sc_ns']) if v}, 'ov_ns', l['ov_ns'])
    print('   walk_n',l['walk_n'],'walk_ns',l['walk_ns'],'solve_ms',l['solve_ms'],'lp',l['lp_calls'])
