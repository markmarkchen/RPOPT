#!/usr/bin/env python3
"""analyze.py <raw census dir> <losers.csv>: per-problem, per-group tables (markdown on stdout) and fig_redundancy.pdf.
All shares are of the counted solve's cycles (TSC ticks). Repeat cycles are timed to the guard (own rdtsc read included, so tiny calls are inflated by
about OV = 25 cycles per call, subtracted here)."""
import csv
import glob
import json
import os
import statistics as st
import sys

raw, lcsv = sys.argv[1], sys.argv[2]
OV = 25.0  # cycles of the closing rdtsc read inside a timed guard (estimate)
grp = {r['problem']: r['group'] for r in csv.DictReader(open(lcsv))}
D = {}
for f in sorted(glob.glob(raw + '/*.json')):
    name = os.path.basename(f)[:-5]
    for l in open(f):
        if l.startswith('census\t'):
            D[name] = json.loads(l.split('\t', 1)[1])
for c in ('pop_046', 'rand_t12_x5_m15_s0', 'pop_056'):
    grp[c] = 'X'
CL = ['row_lp', 'cheb_warm', 'cheb_cold', 'start_lp', 'box_chain', 'clip', 'law_active', 'law_tableau', 'member_daqp', 'member_lp', 'seen_key', 'qp_verdict']
ST = ['law_tableau', 'kkt_law', 'start_lp', 'facet_pair', 'cheb_warm', 'cheb_cold', 'primal_law', 'clip', 'box_chain', 'row_tests', 'tight_qp']


def rep(d, c, kind):
    a = d['census']['classes'][c]
    cyc = a['cyc_rep_' + kind]
    # the repeated share of the class's cycles, less the guard overhead per repeated call
    n = a['rep_' + kind]
    return max(0.0, cyc - n * OV)


def table_rep():
    out = []
    for p, d in D.items():
        T = d['counted_cycles']
        r = {'problem': p, 'group': grp.get(p, '?'), 'regions': d['regions'], 'T': T, 'ratio': d['counted_cycles'] / d['plain_cycles'] if d['plain_cycles'] else float('nan'), 'ms': d['counted_cycles'] / d['tsc_per_ns'] / 1e6}
        r['hash'] = d['census']['hash_cycles'] / T
        for c in CL:
            a = d['census']['classes'][c]
            r[c + '_calls'] = a['calls']
            r[c + '_fs'] = a['rep_strict'] / a['calls'] if a['calls'] else 0.0
            r[c + '_fl'] = a['rep_loose'] / a['calls'] if a['calls'] else 0.0
            r[c + '_cs'] = rep(d, c, 'strict') / T
            r[c + '_cl'] = rep(d, c, 'l' + 'oose') / T
            r[c + '_c'] = max(0.0, a['cyc'] - a['calls'] * OV) / T
            r[c + '_dist'] = a['distinct_strict']
            r[c + '_bytes'] = a['bytes_first']
        out.append(r)
    return out


def discards(d):
    c = d['census']
    T = d['counted_cycles']
    r = {}
    att = c['attempts']
    ref = {}
    for k, v in att.items():
        oc, kind = k.rsplit('_', 1)
        if oc == 'built':
            continue
        for s, x in v['stages'].items():
            ref[s] = ref.get(s, 0) + x
        r['refused_' + oc + '_' + kind] = v['cyc'] / T
    r['refused_total'] = sum(v['cyc'] for k, v in att.items() if not k.startswith('built')) / T
    r['refused_n'] = sum(v['n'] for k, v in att.items() if not k.startswith('built'))
    r['built_n'] = sum(v['n'] for k, v in att.items() if k.startswith('built'))
    for s in ST:
        r['refstage_' + s] = ref.get(s, 0) / T
    r['rescued_first'] = c['rescued_first_cyc'] / T
    r['rescued_n'] = c['rescued_n']
    r['late'] = c['late_cyc'] / T
    r['late_n'] = c['late_n']
    z = c['zero_rows']
    r['zero_rows'] = z['est_cyc'] / T
    r['zero_row_frac'] = z['dropped'] / z['rows'] if z['rows'] else 0
    rw = c['rows']
    r['twin_rows_cyc'] = rw['twin_cyc'] / T
    r['twin_rows_n'] = rw['twin_rows']
    r['rowlp_red'] = rw['lp_red_cyc'] / T
    r['rowlp_bind'] = rw['lp_bind_cyc'] / T
    r['rowlp_red_n'] = rw['lp_red_n']
    r['rowlp_bind_n'] = rw['lp_bind_n']
    r['dedupe_cyc'] = rw['dedupe_dropped_cyc'] / T
    r['dedupe_n'] = rw['dedupe_dropped']
    r['rowtests_all'] = rw['cyc'] / T
    f = c['facets']
    r['fac_allknown'] = f['all_known_cyc'] / T
    r['fac_allknown_n'] = f['all_known_n']
    r['fac_empty'] = f['empty_cyc'] / T
    r['fac_n'] = f['n']
    r['fac_cands'] = f['cands']
    r['fac_fresh'] = f['cands_fresh']
    r['expand'] = f['expand_cyc'] / T
    o = c['own_tab']
    r['own_made'] = o['made']
    r['own_dropped'] = o['dropped']
    r['own_dropped_cyc'] = (o['made_cyc'] / o['made'] * o['dropped'] / T) if o['made'] else 0.0
    b = c['box']
    r['box_chain_regions'] = b['chain_regions']
    r['shared_some_frac'] = b['shared_some'] / b['shared_calls'] if b['shared_calls'] else 0.0
    return r


def med(xs):
    xs = [x for x in xs if x == x]
    return st.median(xs) if xs else float('nan')


def main():
    R = table_rep()
    Dd = {p: discards(D[p]) for p in D}
    print('## Summary of the counted solves\n')
    print('| group | n | median counted/plain | median hash share |')
    print('|---|---:|---:|---:|')
    for g in 'ABCDX':
        rs = [r for r in R if r['group'] == g]
        if rs:
            print(f"| {g} | {len(rs)} | {med([r['ratio'] for r in rs]):.2f} | {med([r['hash'] for r in rs]):.3f} |")
    print()
    print('## Repeated work: share of the solve spent in strict repeats (median over the group; max over problems in brackets)\n')
    print('| class | ' + ' | '.join(f'{g}' for g in 'ABCDX') + ' | all losers: problems with strict repeat share above 2% |')
    print('|---|' + '---:|' * 5 + '---:|')
    for c in CL:
        cells = []
        for g in 'ABCDX':
            rs = [r[c + '_cs'] for r in R if r['group'] == g]
            cells.append(f'{100 * med(rs):.2f} ({100 * max(rs):.1f})' if rs else '')
        n2 = sum(1 for r in R if r['group'] != 'X' and r[c + '_cs'] > 0.02)
        print(f'| {c} | ' + ' | '.join(cells) + f' | {n2} |')
    print()
    print('## Repeated work: repeat fraction of calls (strict / loose), median over losers\n')
    print('| class | median calls | strict repeat fraction | loose repeat fraction | loose repeat share of solve (median, max) | class share of solve (median, max) | key bytes of distinct calls (median, max) |')
    print('|---|---:|---:|---:|---:|---:|---:|')
    for c in CL:
        rs = [r for r in R if r['group'] != 'X']
        print(f"| {c} | {med([r[c + '_calls'] for r in rs]):.0f} | {med([r[c + '_fs'] for r in rs]):.3f} | {med([r[c + '_fl'] for r in rs]):.3f} | {100 * med([r[c + '_cl'] for r in rs]):.2f}%, {100 * max(r[c + '_cl'] for r in rs):.1f}% | {100 * med([r[c + '_c'] for r in rs]):.2f}%, {100 * max(r[c + '_c'] for r in rs):.1f}% | {med([r[c + '_bytes'] for r in rs]) / 1e6:.2f} MB, {max(r[c + '_bytes'] for r in rs) / 1e6:.1f} MB |")
    print()
    keys = ['rowlp_red', 'rowlp_bind', 'refused_total', 'rescued_first', 'late', 'zero_rows', 'twin_rows_cyc', 'dedupe_cyc', 'fac_allknown', 'fac_empty', 'own_dropped_cyc']
    names = {'rowlp_red': 'row LPs that proved the row redundant (result: one flag)', 'rowlp_bind': 'row LPs that found the row binding', 'refused_total': 'attempts that ended refused (all stages)', 'rescued_first': '  of which tableau-law first attempt replaced by a rescue', 'late': 'built then refused afterwards (margin)', 'zero_rows': 'multiplier/KKT work of zero rows (estimate)', 'twin_rows_cyc': 'row tests of exact twin rows', 'dedupe_cyc': 'row tests of rows dropped by remove_duplicate_rows', 'fac_allknown': 'facets whose candidates were all already seen', 'fac_empty': 'facets with no candidate (needed to prove emptiness; upper bound of waste)', 'own_dropped_cyc': 'owned tableaux dropped unread (estimate)'}
    print('## Discarded work: share of the solve (median; max)\n')
    print('| class | ' + ' | '.join(f'{g}' for g in 'ABCDX') + ' | losers above 2% |')
    print('|---|' + '---:|' * 5 + '---:|')
    for k in keys:
        cells = []
        for g in 'ABCDX':
            rs = [Dd[r['problem']][k] for r in R if r['group'] == g]
            cells.append(f'{100 * med(rs):.2f} ({100 * max(rs):.1f})' if rs else '')
        n2 = sum(1 for r in R if r['group'] != 'X' and Dd[r['problem']][k] > 0.02)
        print(f'| {names[k]} | ' + ' | '.join(cells) + f' | {n2} |')
    print()
    print('## Refused attempts by stage: share of the solve (median over losers; max)\n')
    print('| stage | median | max |')
    print('|---|---:|---:|')
    for s in ST:
        rs = [Dd[r['problem']]['refstage_' + s] for r in R if r['group'] != 'X']
        print(f'| {s} | {100 * med(rs):.2f}% | {100 * max(rs):.1f}% |')
    print()
    print('## Per problem\n')
    print('| problem | grp | regions | s (counted) | counted/plain | refused attempts | refused share | tableau-law refused / rescued | row-LP redundant / binding (count) | row-LP redundant share | fac all-known share | strict-repeat shares: row_lp, cheb_warm, cheb_cold, box_chain, clip, law_tab, member_daqp, member_lp, seen_key, qp |')
    print('|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|')
    for r in sorted(R, key=lambda r: (r['group'], r['problem'])):
        d = Dd[r['problem']]
        sh = ', '.join(f"{100 * r[c + '_cs']:.1f}" for c in ['row_lp', 'cheb_warm', 'cheb_cold', 'box_chain', 'clip', 'law_tableau', 'member_daqp', 'member_lp', 'seen_key', 'qp_verdict'])
        print(f"| {r['problem']} | {r['group']} | {r['regions']} | {r['ms'] / 1000:.2f} | {r['ratio']:.2f} | {d['refused_n']} / {d['refused_n'] + d['built_n']} | {100 * d['refused_total']:.1f}% | {d['rescued_n']} | {d['rowlp_red_n']} / {d['rowlp_bind_n']} | {100 * d['rowlp_red']:.1f}% | {100 * d['fac_allknown']:.1f}% | {sh} |")
    json.dump({'rep': R, 'disc': Dd}, open(os.path.join(os.path.dirname(os.path.abspath(lcsv)), 'summary.json'), 'w'))
    figure(R, Dd)


def figure(R, Dd):
    import matplotlib
    matplotlib.use('pdf')
    import matplotlib.pyplot as plt
    rs = [r for r in R if r['group'] != 'X']
    rs.sort(key=lambda r: (r['group'], -r['ms']))
    fig, ax = plt.subplots(2, 1, figsize=(11, 7), sharex=True)
    x = range(len(rs))
    cls = ['row_lp', 'cheb_warm', 'cheb_cold', 'box_chain', 'clip', 'law_tableau', 'member_daqp', 'member_lp', 'seen_key']
    bottom = [0.0] * len(rs)
    cmap = plt.get_cmap('tab10')
    for i, c in enumerate(cls):
        v = [100 * r[c + '_cl'] for r in rs]
        ax[0].bar(x, v, bottom=bottom, label=c, color=cmap(i), width=0.8)
        bottom = [a + b for a, b in zip(bottom, v)]
    ax[0].set_ylabel('loose-repeat cycles, % of solve')
    ax[0].legend(ncol=5, fontsize=7)
    keys = [('rowlp_red', 'row LPs proving redundancy'), ('refused_total', 'refused attempts'), ('late', 'built then refused'), ('twin_rows_cyc', 'twin-row tests'), ('fac_allknown', 'facets all-known')]
    w = 0.2
    for j, (k, lab) in enumerate(keys):
        ax[1].bar([i + (j - 1.5) * w for i in x], [100 * Dd[r['problem']][k] for r in rs], width=w, label=lab)
    ax[1].set_ylabel('discarded work, % of solve')
    ax[1].legend(fontsize=7, ncol=4)
    ax[1].set_xticks(list(x))
    ax[1].set_xticklabels([f"{r['problem']} ({r['group']})" for r in rs], rotation=90, fontsize=6)
    fig.tight_layout()
    fig.savefig(os.path.join(os.path.dirname(os.path.abspath(lcsv)), 'fig_redundancy.pdf'))


main()
