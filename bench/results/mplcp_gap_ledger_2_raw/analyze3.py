#!/usr/bin/env python3
"""structure features on current main vs the first study. usage: analyze3.py <diag2 dir> <old features tsv> <gs4 md> """
import glob, json, sys, numpy as np, pandas as pd
from scipy import stats
D, OLD, GS = sys.argv[1], sys.argv[2], sys.argv[3]
rows = []
for f in glob.glob(D + '/out/feat/*.json'):
    if f.endswith('.regions.tsv'):
        continue
    rows.append(json.load(open(f)))
df = pd.DataFrame(rows)
rat = {}
for l in open(GS):
    c = [x.strip() for x in l.split('|')]
    if len(c) > 12 and c[1].isdigit():
        try:
            rat[c[2]] = (int(c[1]), float(c[11]), float(c[8]))
        except Exception:
            pass
df['nt'] = df.problem.map(lambda n: rat[n][0])
df['ratio2'] = df.problem.map(lambda n: rat[n][1])
df['ratio1'] = df.problem.map(lambda n: rat[n][2])
df['family'] = df.problem.map(lambda n: 'masses' if n.startswith('masses') else 'pop' if n.startswith('pop') else 'rand')
df['rank1_ms'] = df.r1_ok_ms + df.r1_ref_ms
df['build_share'] = df.build_ms / df.solve_ms
df['search_share'] = df.search_ms / df.solve_ms
df['rank1_share'] = df.rank1_ms / df.solve_ms
df['fail_build_share'] = df.fail_build_ms / df.solve_ms
df['fail_builds_frac'] = df.builds_fail / df.builds_all.clip(lower=1)
df['us_per_region'] = df.solve_ms * 1e3 / df.regions
df['log_regions'] = np.log10(df.regions)
df['log_gram_med'] = np.log10(df.gram_med.clip(lower=1))
df['log_gram_max'] = np.log10(df.gram_max.clip(lower=1))
df['log_q_cond'] = np.log10(df.q_cond.clip(lower=1))
df['twin_frac'] = df.twin_rows / df.m
df['par_frac'] = df.parallel_rows / df.m
df['fallback_per_region'] = df.box_fallbacks / df.regions
df['cands_per_search'] = df.cands_mean
df['log_ratio2'] = np.log(df.ratio2)
df['m_over_nx'] = df.m / df.nx
df['aset_over_nx'] = df.aset_mean / df.nx
df['members_per_region'] = df.r1_members / df.regions
df['case2_per_region'] = df.case2_n / df.regions
df['rows_per_param'] = df.rows_total / df.nt
feats = ['nt', 'nx', 'm', 'mt', 'log_regions', 'facets_mean', 'aset_mean', 'lam_mean', 'reg_mean', 'omg_mean', 'rows_kept_share', 'm_over_nx', 'aset_over_nx', 'rows_per_param',
         'case2_share', 'case2_per_region', 'members_per_region', 'r1_share_of_case2', 'members_per_r1', 'nonsingle_share', 'weak_region_share', 'rad_lt1e6', 'log_q_cond', 'log_gram_med',
         'gram_gt1e8', 'fail_builds_frac', 'fail_build_share', 'build_share', 'search_share', 'rank1_share', 'cands_per_search', 'fresh_mean', 'fallback_per_region', 'us_per_region']
t = df[df.nt.between(6, 12)].copy()


def partial(sub, f, y='log_ratio2', z='nt'):
    s = sub[[f, y, z]].replace([np.inf, -np.inf], np.nan).dropna()
    if f == z or len(s) < 10 or s[f].nunique() < 3:
        return np.nan, np.nan
    rk = s.rank()
    ex = rk[f] - np.polyval(np.polyfit(rk[z], rk[f], 1), rk[z])
    ey = rk[y] - np.polyval(np.polyfit(rk[z], rk[y], 1), rk[z])
    return stats.pearsonr(ex, ey)


def sp(sub, f, y='log_ratio2'):
    s = sub[[f, y]].replace([np.inf, -np.inf], np.nan).dropna()
    if len(s) < 8 or s[f].nunique() < 3:
        return np.nan
    return stats.spearmanr(s[f], s[y])[0]


old = pd.read_csv(OLD, sep='\t')
old['log_ratio2'] = np.log(old.ratio2)
oldt = old[(old.params >= 6) & (old.params <= 12)].copy()
oldt['nt'] = oldt.params
for c in ('members_per_region', 'case2_per_region'):
    pass
oldt['members_per_region'] = oldt.r1_members / oldt.regions
oldt['case2_per_region'] = oldt.case2_n / oldt.regions
out = []
P = out.append
P(f'n = {len(t)} problems with 6 to 12 parameters (first study: {len(oldt)}).\n')
P('| feature | partial (params fixed), now | p | first study | rho now | rho masses | rho pop | rho rand |')
P('|---|---:|---:|---:|---:|---:|---:|---:|')
res = []
for f in feats:
    pr, pp = partial(t, f)
    po, _ = partial(oldt, f) if f in oldt else (np.nan, np.nan)
    res.append((f, pr, pp, po, sp(t, f), sp(t[t.family == 'masses'], f), sp(t[t.family == 'pop'], f), sp(t[t.family == 'rand'], f)))
for r in sorted(res, key=lambda r: -abs(r[1]) if r[1] == r[1] else 0)[:20]:
    P('| ' + ' | '.join([r[0]] + [('%.2f' % x if x == x else '') if i != 2 else ('%.3f' % x if x == x else '') for i, x in enumerate(r[1:])]) + ' |')
P('')
# loser / winner medians
t['loser'] = t.ratio2 > 1.07
t['winner'] = t.ratio2 < 0.93
P(f"Within 6 to 12 parameters: {int(t.loser.sum())} problems above 1.07, {int(t.winner.sum())} below 0.93 (comparison 2).\n")
P('| feature | median above 1.07 | median below 0.93 | median 0.93 to 1.07 |')
P('|---|---:|---:|---:|')
mid = t[(~t.loser) & (~t.winner)]
for f in ('case2_share', 'case2_per_region', 'members_per_region', 'facets_mean', 'aset_over_nx', 'm_over_nx', 'build_share', 'search_share', 'rank1_share', 'fail_build_share', 'rad_lt1e6', 'us_per_region'):
    g = lambda s: s[f].replace([np.inf, -np.inf], np.nan).median()
    P(f'| {f} | {g(t[t.loser]):.3f} | {g(t[t.winner]):.3f} | {g(mid):.3f} |')
P('')
# old vs new on the same problems: case2 share and build share
m = df.merge(old[['problem', 'case2_share', 'build_share', 'search_share', 'rank1_share', 'us_per_region', 'solve_ms', 'regions']], on='problem', suffixes=('', '_old'))
P('Same problems, first study (cc65f45) against now (6ca552e), median over the 6 to 12 parameter problems:\n')
P('| quantity | then | now |')
P('|---|---:|---:|')
for q in ('case2_share', 'build_share', 'search_share', 'rank1_share', 'us_per_region'):
    P(f'| {q} | {m[q + "_old"].median():.3f} | {m[q].median():.3f} |')
P(f"| solve ms, geometric mean ratio now / then | | {np.exp(np.log(m.solve_ms / m.solve_ms_old).mean()):.3f} |")
P('')
df.to_csv(D + '/features_now.tsv', sep='\t', index=False)
print('\n'.join(out))
