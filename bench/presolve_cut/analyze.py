#!/usr/bin/env python3
# analyze.py <pdcut dir>: construction cost (out/cost/{B,C}) and end-to-end paired timing (out_time) of main (B) against the dual-based certificate (C).
#   cost line: "<name> removed R rows_before M off_ms x on_ms y added_ms z added_pct_of_off p [dense_ms d dense_added_ms e]" (presolve_cost, medians of 9 alternating loads;
#   C also times the dense certificate in the same process: dense_added_ms is main's cost measured next to the dual cost).
#   time: per (problem, alt) task: ratio C/B and A/A ratio B#2/B of the median solve ms; per problem the median over alts; then the median over problems.
import glob, json, os, statistics as st, sys
D = sys.argv[1]


def cost(t):
    r = {}
    for f in glob.glob(f'{D}/out/cost/{t}/*.out'):
        w = open(f).read().split()
        if len(w) >= 12:
            r[w[0]] = dict(rem=int(w[2]), rows=int(w[4]), off=float(w[6]), on=float(w[8]), add=float(w[10]), dense=float(w[16]) if len(w) >= 17 else None)
    return r


B, C = cost('B'), cost('C')
aff = sorted(n for n in C if n in B and C[n]['rem'] > 0)
una = sorted(n for n in C if n in B and C[n]['rem'] == 0)
print(f'## construction cost, ms added to building the program ({len(aff)} programs with removals, {len(una)} without)')


def row(label, vals):
    if vals:
        print(f'| {label} | {st.median(vals):.3f} | {st.mean(vals):.3f} | {max(vals):.3f} |')


print('| set | median | mean | max |\n|---|---|---|---|')
row('with removals, main (own process)', [B[n]['add'] for n in aff])
row('with removals, main certificate (same process as dual)', [C[n]['dense'] for n in aff])
row('with removals, dual certificate', [C[n]['add'] for n in aff])
row('without removals, main', [B[n]['add'] for n in una])
row('without removals, dual', [C[n]['add'] for n in una])
if aff:
    r = [C[n]['add'] / C[n]['dense'] for n in aff if C[n]['dense'] and C[n]['dense'] > 0]
    print(f'median of dual / dense added ms per program: {st.median(r):.3f}; worst ({max(aff, key=lambda n: C[n]["add"])}) dual {max(C[n]["add"] for n in aff):.3f} ms')

# timing
recs = [json.load(open(f)) for f in glob.glob(f'{D}/out_time/*.json')]
byp = {}
for r in recs:
    res = r['res']
    if any(v.get('ms') is None for v in res.values()):
        continue
    byp.setdefault(r['problem'], []).append(r)
rows = []
E2E = {}
for p, rs in byp.items():
    cb, aa, pb, pc = [], [], [], []
    for r in rs:
        res = r['res']
        if 'C:1' in res and 'B:1' in res:
            cb.append(res['C:1']['ms'] / res['B:1']['ms'])
            pb.append(res['B:1']['presolve_ms'])
            pc.append(res['C:1']['presolve_ms'])
        if 'B:1#2' in res and 'B:1' in res:
            aa.append(res['B:1#2']['ms'] / res['B:1']['ms'])
    if cb:
        ms = st.median(r['res']['B:1']['ms'] for r in rs if 'B:1' in r['res'])
        e2e = [(r['res']['C:1']['ms'] + r['res']['C:1']['presolve_ms']) / (r['res']['B:1']['ms'] + r['res']['B:1']['presolve_ms']) for r in rs if 'C:1' in r['res'] and 'B:1' in r['res']]
        E2E[p] = st.median(e2e)
        rows.append((p, ms, st.median(cb), st.median(aa) if aa else None, len(cb), st.median(pb), st.median(pc)))
affs = set(aff)
print(f'\n## end-to-end mplcp solve time, C/B per problem (median over alternations), {len(rows)} problems')
print('| set | problems | median C/B | A/A median (B#2/B) | min..max C/B |\n|---|---|---|---|---|')
for label, sel in [('with removals', [x for x in rows if x[0] in affs]), ('with removals, solve < 1 ms', [x for x in rows if x[0] in affs and x[1] < 1]), ('without removals', [x for x in rows if x[0] not in affs])]:
    if sel:
        aa = [x[3] for x in sel if x[3]]
        print(f'| {label} | {len(sel)} | {st.median(x[2] for x in sel):.3f} | {st.median(aa):.3f} | {min(x[2] for x in sel):.3f}..{max(x[2] for x in sel):.3f} |')
print('\nend-to-end (solve + presolve construction, C over B, median per problem, then over problems):')
for label, sel in [('with removals', [x for x in rows if x[0] in affs]), ('with removals, solve < 1 ms', [x for x in rows if x[0] in affs and x[1] < 1])]:
    if sel:
        v = [E2E[x[0]] for x in sel]
        print(f'  {label}: median {st.median(v):.3f}, min {min(v):.3f}, max {max(v):.3f} ({len(v)} problems)')
print('\nworst sub-millisecond problems with removals (main solve ms, C/B, A/A, presolve_ms B / C):')
for x in sorted([x for x in rows if x[0] in affs and x[1] < 1], key=lambda x: -x[2])[:8]:
    print(f'  {x[0]}: {x[1]:.3f} ms, C/B {x[2]:.3f}, A/A {x[3] if x[3] is None else round(x[3], 3)}, presolve_ms {x[5]:.3f} / {x[6]:.3f} ({x[4]} alts)')
pr = [x for x in rows if x[0] in affs]
if pr:
    print(f'presolve_ms (in-binary, with against without presolve) median over the {len(pr)} programs with removals: B {st.median(x[5] for x in pr):.3f}, C {st.median(x[6] for x in pr):.3f}')
nodes = {}
for r in recs:
    nodes[r['node']] = nodes.get(r['node'], 0) + 1
print('tasks', len(recs), 'nodes', len(nodes), 'median load0', st.median(r['load0'] for r in recs))
