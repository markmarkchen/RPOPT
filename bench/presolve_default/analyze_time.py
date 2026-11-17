#!/usr/bin/env python3
# analyze_time.py <out_time dir>: paired end-to-end (solve + presolve) standing of mplcp against each problem's best other solver, all with the new default.
#   entries: m:1 mplcp (default), m:1#2 the same binary again (A/A), m:0 presolve off, <x>:1 other solvers (g graph, d parametric_daqp, c combinatorial, h combinatorial_graph, e geometric).
#   per task the ratios are computed inside the task, then the median over the problem's tasks. "Complete partition": regions at least 95% of mplcp's (m:1) in the same task.
#   e2e of an entry = solve median ms + presolve ms (the presolve of its own load; 0 with the presolve off).
import glob, json, collections, statistics, sys
D = sys.argv[1]
ALG = {'m': 'mplcp', 'g': 'graph', 'd': 'parametric_daqp', 'c': 'combinatorial', 'h': 'combinatorial_graph', 'e': 'geometric'}
by = collections.defaultdict(list)
for f in sorted(glob.glob(D + '/*.json')):
    r = json.load(open(f))
    by[r['problem']].append(r)


def e2e(x):
    return x['ms'] + x['presolve_ms'] if x.get('ms') is not None else None


def med(v):
    v = [x for x in v if x is not None]
    return statistics.median(v) if v else None


rows = []
aa, onoff, onoff_solve = [], [], []
for p, recs in sorted(by.items()):
    # per other solver: ratios mplcp / other in tasks where both ran
    cand = {}
    for r in recs:
        res = r['res']
        if 'm:1' not in res or res['m:1'].get('ms') is None:
            continue
        m = res['m:1']
        for e, x in res.items():
            a = e.split('#')[0].split(':')[0]
            if e.endswith(':1') and a != 'm' and x.get('ms') is not None and x['regions'] >= 0.95 * m['regions']:
                cand.setdefault(a, []).append((e2e(m) / e2e(x), m['ms'] / x['ms'], x['ms']))
    best = None
    for a, v in cand.items():
        mr = statistics.median(t[0] for t in v)
        om = statistics.median(t[2] for t in v)
        if best is None or om < best[2]:
            best = (a, mr, om, statistics.median(t[1] for t in v), len(v))
    aa_v = [r['res']['m:1']['ms'] / r['res']['m:1#2']['ms'] for r in recs if 'm:1#2' in r['res'] and r['res']['m:1#2'].get('ms') and r['res'].get('m:1', {}).get('ms')]
    oo_v = [e2e(r['res']['m:1']) / e2e(r['res']['m:0']) for r in recs if 'm:0' in r['res'] and r['res']['m:0'].get('ms') and r['res'].get('m:1', {}).get('ms')]
    os_v = [r['res']['m:1']['ms'] / r['res']['m:0']['ms'] for r in recs if 'm:0' in r['res'] and r['res']['m:0'].get('ms') and r['res'].get('m:1', {}).get('ms')]
    m_ms = med([r['res']['m:1']['ms'] for r in recs if r['res'].get('m:1', {}).get('ms')])
    pre = med([r['res']['m:1']['presolve_ms'] for r in recs if r['res'].get('m:1', {}).get('ms')])
    ld = med([r['res']['m:1']['load_ms'] for r in recs if r['res'].get('m:1', {}).get('ms')])
    rows.append((p, m_ms, pre, ld, best, med(aa_v), med(oo_v), med(os_v), len(recs)))
    if aa_v:
        aa.append(med(aa_v))
    if oo_v:
        onoff.append(med(oo_v))
    if os_v:
        onoff_solve.append(med(os_v))
print('| problem | mplcp ms (solve) | presolve ms | presolve / solve | best other (complete) | other ms | mplcp / other, solve only | mplcp / other, solve + presolve | A/A | on / off, solve | on / off, solve + presolve | tasks |')
print('|---|--:|--:|--:|---|--:|--:|--:|--:|--:|--:|--:|')
le1 = le1s = tot = 0
for p, m_ms, pre, ld, best, aa_m, oo, os_, n in rows:
    if best:
        tot += 1
        le1 += best[1] <= 1.0
        le1s += best[3] <= 1.0
    f = lambda v, d=3: '' if v is None else f'{v:.{d}f}'
    pct = '' if not (m_ms and pre is not None) else f'{100 * pre / m_ms:.1f}%'
    print(f'| {p} | {f(m_ms, 2)} | {f(pre, 3)} | {pct} | {ALG[best[0]] if best else "none"} | {f(best[2], 2) if best else ""} | {f(best[3]) if best else ""} | {f(best[1]) if best else ""} | {f(aa_m)} | {f(os_)} | {f(oo)} | {n} |')
print()
print(f'problems with a complete best other: {tot}; mplcp at or below 1: solve + presolve {le1}, solve only {le1s}')
if aa:
    print(f'A/A median over problems {statistics.median(aa):.3f} (min {min(aa):.3f}, max {max(aa):.3f}); on/off solve+presolve median {statistics.median(onoff):.3f}; on/off solve only median {statistics.median(onoff_solve):.3f}')
