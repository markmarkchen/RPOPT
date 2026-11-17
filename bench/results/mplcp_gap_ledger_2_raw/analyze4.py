#!/usr/bin/env python3
"""diag2 part 4: shares moved since diagnosis 1, levers, masses build path, rank-1 phase totals. usage: analyze4.py <local dir> <old counters tsv> <list> """
import json, glob, os, statistics as st, sys, math
import numpy as np, pandas as pd
D, OLD, LIST = sys.argv[1], sys.argv[2], sys.argv[3]
OUT = D + '/out'
probs = [l.split() for l in open(LIST)]
p0 = json.load(open(D + '/p0_summary.json'))
fam = lambda n: 'masses' if n.startswith('masses') else 'pop' if n.startswith('pop') else 'rand'
rows = []
for c in probs:
    n, w, nt = c[0], c[1], int(c[2])
    role = c[6]
    f = f'{OUT}/led_{n}_mplcp.json'
    if not os.path.exists(f):
        continue
    d = json.load(open(f))
    tm = d['solve_ms'] * 1e6
    R = d['regions']
    ph = lambda i: sum(d[o]['ns'][i] for o in ('o0', 'o1', 'o2'))
    ct = lambda i: sum(d[o]['ct'][i] for o in ('o0', 'o1', 'o2'))
    sc = d['sc_ns']
    r1 = d['r1']
    tot = lambda i: sum(r[i] for r in r1)
    builds = sum(sum(x) for x in d['b_n'])
    refused = sum(d['b_ns'][1]) + sum(d['b_ns'][0][2:])  # outcome rows: [0] first arrival, [1] released; classes 2.. refused
    bc = d['box_chain']
    rows.append(dict(problem=n, fam=fam(n), nt=nt, role=role, ratio=p0[n]['ratio'], R=R, ms=d['solve_ms'],
                     build=sum(sum(x) for x in d['b_ns']) / tm, search=sum(sc) / tm,
                     norec=(sc[11] + sc[12] + sc[13]) / tm, r1all=d['walk_ns'][0] / tm,
                     r1_entry=tot(0) / tm, r1_poly=tot(1) / tm, r1_cuts=tot(2) / tm, r1_wit=tot(3) / tm, r1_daqp=tot(4) / tm, r1_lp=tot(5) / tm,
                     r1_members=tot(6) / R, r1_daqp_n=tot(8), r1_lp_n=tot(9) + tot(11),
                     refused=refused / tm, boxfb=ph(6) / tm, ovh=(d['ov_ns'][0] + d['ov_ns'][1] + d['ov_ns'][3] + d['ov_ns'][4] + d['ov_ns'][5]) / tm, tab=d['tab_ns'] / tm,
                     shared=ph(8) / tm, boxph=ph(5) / tm, rowsph=ph(7) / tm, cheb=ph(3) / tm, law=(ph(0) + ph(1)) / tm, facetph=ph(9) / tm, guard=ph(10) / tm, startph=ph(2) / tm,
                     sharedpath=ct(11) / max(builds, 1), boxoff=bc[3], boxregions=bc[0], builds=builds, thin=d['thin_regions'] / R, walks=d['walk_n'][0] if False else 0,
                     facets=d['x'][1] / R, hits_cert=0))
df = pd.DataFrame(rows)
df.to_csv(D + '/ledger_rows.csv', index=False)
out = []
P = out.append
# ---- shares by family, losers = paired ratio above 1.0
def fm(d_, cols):
    return ' | '.join(f'{100*d_[c].mean():.1f}' for c in cols)
cols = ['build', 'search', 'norec', 'r1all', 'refused', 'boxfb', 'ovh', 'tab']
P('### Levers: mean share of the solve (percent), by family, now\n')
P('| set | n | build | search | rank-1 searches with no candidate | all rank-1 answered facets | refused builds | box-chain engine fallbacks | per-region overhead | tableau resolve |')
P('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
for lab, sub in (('pop, all', df[df.fam == 'pop']), ('rand, all', df[df.fam == 'rand']), ('masses, all', df[df.fam == 'masses']),
                 ('pop, paired ratio above 1.0', df[(df.fam == 'pop') & (df.ratio > 1)]), ('rand, paired ratio above 1.0', df[(df.fam == 'rand') & (df.ratio > 1)]), ('masses, paired ratio above 1.0', df[(df.fam == 'masses') & (df.ratio > 1)]),
                 ('all above 1.0', df[df.ratio > 1]), ('all above 1.07', df[df.ratio > 1.07]), ('controls (winners)', df[df.role == 'ctrl'])):
    if len(sub):
        P(f'| {lab} | {len(sub)} | {fm(sub, cols)} |')
P('')
P('Reference, first ledger (mean over family rows, percent of mplcp time; table 2.2 and section 5): rank-1 searches with no candidate pop 12.5, rand 17.7, masses 8.4; refused builds pop 0.2, rand 0.0, masses 13.0; box-chain fallbacks 1.8, 3.2, 5.4; per-region overhead 1.8, 1.3, 0.9; tableau 1.8, 0.3, 0.2.\n')
# ---- rank-1 phase totals
P('### Where the rank-1 time goes, all classes together (percent of the solve; flat member loop laps)\n')
P('| problem | ratio | entry to member list | polytope setup | cuts | witness | two-row + DAQP | LP | rank-1 total | members tested per region | members emptied by LP | members emptied by DAQP/two-row |')
P('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
for _, r in df.iterrows():
    tot_ = r.r1_entry + r.r1_poly + r.r1_cuts + r.r1_wit + r.r1_daqp + r.r1_lp
    P(f'| {r.problem} | {r.ratio:.3f} | {100*r.r1_entry:.1f} | {100*r.r1_poly:.1f} | {100*r.r1_cuts:.1f} | {100*r.r1_wit:.1f} | {100*r.r1_daqp:.1f} | {100*r.r1_lp:.1f} | {100*tot_:.1f} | {r.r1_members:.2f} | {int(r.r1_lp_n)} | {int(r.r1_daqp_n)} |')
P('')
# ---- build path
P('### Build path (percent of the solve): box chain, row tests, shared builder, Chebyshev, law, facet bookkeeping\n')
P('| problem | ratio | builds | box chain | rows | shared builder | Chebyshev + start | law | facet + guard | builds through shared path | box chain switched off | thin regions |')
P('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|')
for _, r in df.iterrows():
    if r.fam == 'masses' or r.nt >= 10 or r.problem.startswith('rand_t8_x6_m24'):
        P(f'| {r.problem} | {r.ratio:.3f} | {r.builds} | {100*r.boxph:.1f} | {100*r.rowsph:.1f} | {100*r.shared:.1f} | {100*(r.cheb+r.startph):.1f} | {100*r.law:.1f} | {100*(r.facetph+r.guard):.1f} | {100*r.sharedpath:.0f}% | {bool(r.boxoff)} | {100*r.thin:.1f}% |')
P('')
# ---- old vs new per-region
old = pd.read_csv(OLD, sep='\t')
m = df.merge(old[['problem', 'ratio', 'build_us_per_region_mplcp', 'search_us_per_region_mplcp', 'other_us_per_region_mplcp', 'build_us_per_region_winner', 'nonbuild_us_per_region_winner', 'tree', 'winner']], on='problem', suffixes=('', '_old'))
tj = json.load(open(D + '/tables_json.json'))['T3']
P('### Per-region cost, first ledger against now (us per output region)\n')
P('| problem | ratio then | ratio now | mplcp build then / now | mplcp search then / now | mplcp other then / now | winner build then / now | winner non-build then / now |')
P('|---|---:|---:|---|---|---|---|---|')
agg = []
for _, r in m.iterrows():
    t = tj.get(r.problem)
    if not t:
        continue
    P(f"| {r.problem} | {r.ratio_old:.3f} | {r.ratio:.3f} | {r.build_us_per_region_mplcp:.1f} / {t['mb']:.1f} | {r.search_us_per_region_mplcp:.1f} / {t['ms']:.1f} | {r.other_us_per_region_mplcp:.1f} / {t['mo']:.1f} | {r.build_us_per_region_winner:.1f} / {t['wb']:.1f} | {r.nonbuild_us_per_region_winner:.1f} / {t['wn']:.1f} |")
    agg.append((r.build_us_per_region_mplcp, t['mb'], r.search_us_per_region_mplcp, t['ms'], r.other_us_per_region_mplcp, t['mo'], r.build_us_per_region_winner, t['wb'], r.nonbuild_us_per_region_winner, t['wn'], r.ratio_old, r.ratio, r.R > 100))
a = np.array(agg, dtype=float)
P('')
big = a[:, 12] == 1
g = lambda i, j, msk: float(np.exp(np.log(a[msk, j] / a[msk, i]).mean()))
P(f"Geometric mean of now / then over the {len(a)} common problems ({int(big.sum())} with more than 100 regions): mplcp build {g(0,1,big):.3f}, mplcp search {g(2,3,big):.3f}, mplcp other {g(4,5,big):.3f}, winner build {g(6,7,big):.3f}, winner non-build {g(8,9,big):.3f}. Ratio (mplcp / winner, now over then): {float(np.exp(np.log(a[big,11]/a[big,10]).mean())):.3f}.\n")
print('\n'.join(out))
