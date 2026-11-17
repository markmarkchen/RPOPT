#!/usr/bin/env python3
"""Q1, Q4, Q5 from goal status 4 + the old feature table (m, nx are properties of the problem). Prints markdown."""
import sys, numpy as np, pandas as pd, statsmodels.formula.api as smf
from scipy import stats
GS, FEAT = sys.argv[1], sys.argv[2]
rows = []
for l in open(GS):
    c = [x.strip() for x in l.split('|')]
    if len(c) > 12 and c[1].isdigit():
        try:
            nt, n, reg, ms = int(c[1]), c[2], int(c[3]), float(c[4])
            w1, w1ms, r1 = c[6], float(c[7]), float(c[8])
            r2 = float(c[11]) if c[9] in ('same', '') else float(c[11])
            w2 = w1 if c[9] in ('same', '') else c[9]
            w2ms = w1ms if c[9] in ('same', '') else float(c[10])
        except Exception:
            continue
        rows.append(dict(nt=nt, problem=n, regions=reg, ms=ms, w1=w1, w1ms=w1ms, r1=r1, w2=w2, w2ms=w2ms, r2=r2))
df = pd.DataFrame(rows).drop_duplicates('problem')
ft = pd.read_csv(FEAT, sep='\t')[['problem', 'm', 'nx', 'aset_over_nx', 'case2_share', 'family', 'facets_mean']]
df = df.merge(ft, on='problem', how='left')
df['fam'] = df.problem.map(lambda n: 'masses' if n.startswith('masses') else 'pop' if n.startswith('pop') else 'rand' if n.startswith('rand') else 'ctl')
df['lr1'], df['lr2'] = np.log(df.r1), np.log(df.r2)
df['lreg'] = np.log10(df.regions)
df['m_nx'] = df.m / df.nx
gm = lambda x: float(np.exp(np.log(x).mean()))
out = []
P = out.append
# ---- Q4 band geomeans
P('#### Band geometric means, both comparisons (all problems of the band)\n')
P('| params | n | comparison 1 (any solver) | comparison 2 (complete partitions) | masses n | masses geomean (1 / 2) | rand and pop n | rand and pop geomean (1 / 2) |')
P('|---:|---:|---:|---:|---:|---|---:|---|')
for nt in (6, 7, 8, 10):
    d = df[df.nt == nt]
    ms_ = d[d.fam == 'masses']
    o = d[d.fam != 'masses']
    P(f"| {nt} | {len(d)} | {gm(d.r1):.3f} | {gm(d.r2):.3f} | {len(ms_)} | {gm(ms_.r1):.3f} / {gm(ms_.r2):.3f} | {len(o)} | {gm(o.r1):.3f} / {gm(o.r2):.3f} |")
d = df[df.nt.isin([7, 8, 10])]
P(f"| 7 to 10 | {len(d)} | {gm(d.r1):.3f} | {gm(d.r2):.3f} | {len(d[d.fam=='masses'])} | {gm(d[d.fam=='masses'].r1):.3f} / {gm(d[d.fam=='masses'].r2):.3f} | {len(d[d.fam!='masses'])} | {gm(d[d.fam!='masses'].r1):.3f} / {gm(d[d.fam!='masses'].r2):.3f} |")
P('')
P('Per family and parameter count, comparison 2 (geometric mean, n):\n')
P('| family | ' + ' | '.join(str(t) for t in (2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16)) + ' |')
P('|---|' + '---:|' * 11)
for fm in ('di', 'masses', 'pop', 'rand', 'sys3x2'):
    cells = []
    for nt in (2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16):
        d = df[(df.nt == nt) & (df.family == fm)] if fm in ('di', 'sys3x2') else df[(df.nt == nt) & (df.fam == fm)]
        cells.append(f"{gm(d.r2):.2f} ({len(d)})" if len(d) else '')
    P(f'| {fm} | ' + ' | '.join(cells) + ' |')
P('')
# ---- Q1 series
P('#### Within-family series (both comparisons)\n')
def series(names, label):
    P(f'**{label}**\n')
    P('| problem | params | regions | ratio (1) | ratio (2) |')
    P('|---|---:|---:|---:|---:|')
    for n in names:
        r = df[df.problem == n]
        if len(r):
            r = r.iloc[0]
            P(f"| {n} | {r.nt} | {r.regions} | {r.r1:.2f} | {r.r2:.3f} |")
    P('')
series(['masses2_N4', 'masses3_N2', 'masses4_N2', 'masses5_N2', 'masses6_N2', 'masses7_N2', 'masses8_N2'], 'masses N2 (params 4 to 16)')
series(['rand_t8_x5_m15_s0', 'rand_t10_x5_m15_s0', 'rand_t12_x5_m15_s0', 'rand_t14_x5_m15_s0', 'rand_t16_x5_m15_s0', 'rand_t20_x5_m15_s0', 'rand_t30_x5_m15_s0'], 'rand x5 m15')
series(['rand_t8_x5_m20_s0', 'rand_t10_x5_m20_s0', 'rand_t12_x5_m20_s0', 'rand_t20_x5_m20_s0', 'rand_t30_x5_m20_s0'], 'rand x5 m20 (s0)')
series(['rand_t6_x5_m20_s0', 'rand_t6_x5_m20_s1', 'rand_t8_x5_m20_s0', 'rand_t8_x5_m20_s1', 'rand_t10_x5_m20_s0', 'rand_t10_x5_m20_s1'], 'rand x5 m20 at 6, 8, 10 (both seeds)')
series(['rand_t6_x6_m24_s0', 'rand_t8_x6_m24_s0', 'rand_t10_x6_m24_s0', 'rand_t8_x6_m18_s0', 'rand_t10_x6_m18_s0'], 'rand x6 m24 and m18')
series(['masses3_N2', 'masses3_N3', 'masses3_N4', 'masses3_N5', 'masses3_N6', 'masses3_N7'], 'masses3, horizon N2 to N7 (6 params fixed)')
series(['masses4_N2', 'masses4_N3', 'masses4_N4'], 'masses4, horizon N2 to N4 (8 params fixed)')
series(['masses5_N2', 'masses5_N3'], 'masses5, horizon N2 to N3 (10 params fixed)')
# ---- regression
for lab, d0 in (('6 to 12 parameters', df[(df.nt >= 6) & (df.nt <= 12)]), ('4 to 16 parameters', df[(df.nt >= 4) & (df.nt <= 16)])):
    d0 = d0.dropna(subset=['m_nx', 'lreg'])
    P(f'#### Regression, {lab} (n = {len(d0)}): log(ratio) on family + params + m/nx + log10(regions)\n')
    P('| comparison | term | coefficient | se | p |')
    P('|---|---|---:|---:|---:|')
    for rr in ('lr1', 'lr2'):
        m = smf.ols(f'{rr} ~ C(fam) + nt + m_nx + lreg', data=d0).fit()
        for t in m.params.index:
            P(f"| {rr[-1]} | {t} | {m.params[t]:.3f} | {m.bse[t]:.3f} | {m.pvalues[t]:.3f} |")
        P(f"| {rr[-1]} | R2 | {m.rsquared:.2f} | | |")
    # variant with aset_over_nx instead of m/nx
    for rr in ('lr2',):
        m = smf.ols(f'{rr} ~ C(fam) + nt + aset_over_nx + lreg', data=d0.dropna(subset=['aset_over_nx'])).fit()
        for t in m.params.index:
            P(f"| {rr[-1]} (|A|/nx) | {t} | {m.params[t]:.3f} | {m.bse[t]:.3f} | {m.pvalues[t]:.3f} |")
    P('')
# ---- Q5 size within pop
P('#### Size within pop (comparison 2), 6 to 8 parameters\n')
pp = df[(df.fam == 'pop') & (df.nt >= 6) & (df.nt <= 8)].copy()
pp['lms'] = np.log10(pp.ms)
P('| problem | params | regions | mplcp ms | best other ms | ratio | mplcp us per region | other us per region |')
P('|---|---:|---:|---:|---:|---:|---:|---:|')
for _, r in pp.sort_values('regions').iterrows():
    P(f"| {r.problem} | {r.nt} | {r.regions} | {r.ms:.2f} | {r.w2ms:.2f} | {r.r2:.3f} | {r.ms*1e3/r.regions:.1f} | {r.w2ms*1e3/r.regions:.1f} |")
P('')
for lab, d0 in (('pop, 6 to 8 parameters', pp), ('pop, 7 to 8 parameters', pp[pp.nt >= 7])):
    m = smf.ols('lr2 ~ lreg + nt', data=d0).fit()
    P(f"Regression on {lab} (n={len(d0)}): log(ratio) = {m.params['Intercept']:.3f} + {m.params['lreg']:.3f} log10(regions) + {m.params['nt']:.3f} params; p(regions) = {m.pvalues['lreg']:.3f}, R2 {m.rsquared:.2f}.\n")
    # time ~ a + b R for mplcp and for the best other
    for nm, col in (('mplcp', 'ms'), ('best other', 'w2ms')):
        X = np.c_[np.ones(len(d0)), d0.regions]
        # weighted least squares with weights 1/time^2 (relative error)
        w = 1 / d0[col].values
        beta = np.linalg.lstsq(X * w[:, None], d0[col].values * w, rcond=None)[0]
        P(f"* {nm}: time = {beta[0]*1e3:.0f} us + {beta[1]*1e3:.1f} us x regions (weights 1/time, {lab}).")
    P('')
print('\n'.join(out))
