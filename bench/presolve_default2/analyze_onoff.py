#!/usr/bin/env python3
# analyze_onoff.py <out_time dir> [names60.txt]: paired end-to-end (solve + presolve) of mplcp, presolve on against off, with an A/A pair.
#   entries: m:1 default, m:1#2 the same again (A/A), m:0 off. Ratios are computed inside a task, then the median over the problem's tasks.
#   end to end of an entry = median solve ms + presolve_ms (what the presolve adds to the construction; 0 for m:0).
import glob, json, collections, statistics, sys
D = sys.argv[1]
aff = set(l.strip() for l in open(sys.argv[2])) if len(sys.argv) > 2 else set()
by = collections.defaultdict(list)
for f in sorted(glob.glob(D + '/*.json')):
    r = json.load(open(f))
    by[r['problem']].append(r)


def ok(r, e):
    return e in r['res'] and r['res'][e].get('ms')


def e2e(x):
    return x['ms'] + x['presolve_ms']


rows = []
for p, recs in sorted(by.items()):
    oo = [e2e(r['res']['m:1']) / e2e(r['res']['m:0']) for r in recs if ok(r, 'm:1') and ok(r, 'm:0')]
    os_ = [r['res']['m:1']['ms'] / r['res']['m:0']['ms'] for r in recs if ok(r, 'm:1') and ok(r, 'm:0')]
    aa = [r['res']['m:1']['ms'] / r['res']['m:1#2']['ms'] for r in recs if ok(r, 'm:1') and ok(r, 'm:1#2')]
    aa2 = [e2e(r['res']['m:1']) / e2e(r['res']['m:1#2']) for r in recs if ok(r, 'm:1') and ok(r, 'm:1#2')]
    ms = [r['res']['m:0']['ms'] for r in recs if ok(r, 'm:0')]
    pre = [r['res']['m:1']['presolve_ms'] for r in recs if ok(r, 'm:1')]
    rows.append((p, p in aff, statistics.median(ms) if ms else None, statistics.median(pre) if pre else None, statistics.median(oo) if oo else None,
                 statistics.median(os_) if os_ else None, statistics.median(aa2) if aa2 else None, len(recs)))
f = lambda v, d=3: '' if v is None else f'{v:.{d}f}'
print('| problem | group | mplcp off ms | presolve ms | on / off, solve + presolve | on / off, solve only | A/A | tasks |')
print('|---|---|--:|--:|--:|--:|--:|--:|')
for p, a, m, pr, oo, os_, aa, n in sorted(rows, key=lambda r: -(r[4] or 0)):
    print(f'| {p} | {"removals" if a else "no removal"} | {f(m, 2)} | {f(pr, 3)} | {f(oo)} | {f(os_)} | {f(aa)} | {n} |')
print()
for lab, sel in [('60 with removals', lambda r: r[1]), ('sample without removals', lambda r: not r[1]), ('all', lambda r: True)]:
    v = [r for r in rows if sel(r) and r[4] is not None]
    if v:
        print(f'{lab}: {len(v)} problems; on / off solve + presolve median {statistics.median(r[4] for r in v):.3f}, solve only median {statistics.median(r[5] for r in v):.3f}; A/A median {statistics.median(r[6] for r in v if r[6]):.3f} (min {min(r[6] for r in v if r[6]):.3f}, max {max(r[6] for r in v if r[6]):.3f}); on / off over 1.05 on {sum(r[4] > 1.05 for r in v)}, over 1.10 on {sum(r[4] > 1.10 for r in v)}')
