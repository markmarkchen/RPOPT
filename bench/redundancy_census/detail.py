"""detail.py <raw census dir> <problem>...: attempts by outcome and stage, selected classes and facet counts of the named problems."""
import json
import sys

for n in sys.argv[2:]:
    for l in open(f'{sys.argv[1]}/{n}.json'):
        if l.startswith('census'):
            d = json.loads(l.split('\t', 1)[1])
            T = d['counted_cycles']
            c = d['census']
            print(n, 'cycles', T, 'regions', d['regions'])
            for k, v in c['attempts'].items():
                print('  ', k, v['n'], '%.2f%%' % (100 * v['cyc'] / T), {s: '%.2f' % (100 * x / T) for s, x in v['stages'].items() if x / T > 0.0005})
            print('   rescued', c['rescued_n'], c['rescued_first_cyc'] / T, 'late', c['late_n'], 'zero rows', c['zero_rows'], 'rows', c['rows'], 'own', c['own_tab'])
            for k in ['cheb_cold', 'cheb_warm', 'member_lp', 'member_daqp', 'row_lp', 'box_chain', 'clip', 'law_tableau', 'seen_key']:
                a = c['classes'][k]
                print('  ', k, 'calls', a['calls'], 'rep_s', a['rep_strict'], 'rep_l', a['rep_loose'], 'share %.1f%%' % (100 * a['cyc'] / T), 'distinct', a['distinct_strict'])
            print('   facets', c['facets'], 'box', c['box'], 'hash %.3f' % (c['hash_cycles'] / T))
