#!/usr/bin/env python3
"""diag2 part 2: builder boundary (Q3), m sweep, work units (Q2), structure features. usage: analyze2.py <diag2 dir> <census.rs> <old sw_rand dir> <gs4 table md> """
import glob, json, os, re, statistics as st, sys, math
import numpy as np, pandas as pd
D, CENSUS, OLDSW = sys.argv[1], sys.argv[2], sys.argv[3]
OUT = D + '/out'
out = []
P = out.append
med = lambda v: st.median(v) if v else float('nan')
f2 = lambda x, d=3: 'nan' if x is None or (isinstance(x, float) and math.isnan(x)) else f'{x:.{d}f}'

# ---------- Q3 builder boundary
groups = {}
for fn in sorted(glob.glob(OUT + '/bld_*.json')):
    d = json.load(open(fn))
    r = d['res']
    key = (r['problem'], r['clip_max'], r['chain_min'], os.path.basename(fn).split('_')[-2])
    groups.setdefault(key, []).append(d)
P('### Q3 builder boundary: variant time over default time (same binary, same task, shuffled; A/A = second default copy)\n')
P('| problem | params | variant | V / D median | range | A/A (D2 / D) | D ms | V ms | regions D / V | tasks |')
P('|---|---:|---|---:|---|---:|---:|---:|---|---:|')
NT = {}
for l in open(D + '/builder_man.txt'):
    pass
B = {}
for (n, c, h, b), ds in groups.items():
    rr = [x['res'] for x in ds]
    ratio = [x['V']['ms'] / x['D']['ms'] for x in rr]
    aa = [x['D2']['ms'] / x['D']['ms'] for x in rr]
    lab = ('LP path forced from 2 params' if c == 0 else f'clip up to {c} params' + (' (no budget)' if b != '-' else ''))
    B[(n, lab)] = dict(ratio=med(ratio), lo=min(ratio), hi=max(ratio), aa=med(aa), D=med([x['D']['ms'] for x in rr]), V=med([x['V']['ms'] for x in rr]), regD=rr[0]['D']['regions'], regV=rr[0]['V']['regions'], n=len(rr), clip=c, b=b)
nts = json.load(open(D + '/nt.json')) if os.path.exists(D + '/nt.json') else {}
for (n, lab), v in sorted(B.items(), key=lambda kv: (kv[1]['clip'], kv[1]['b'], kv[0][0])):
    P(f"| {n} | {nts.get(n, '')} | {lab} | {f2(v['ratio'])} | {f2(v['lo'],2)} to {f2(v['hi'],2)} | {f2(v['aa'])} | {f2(v['D'],2)} | {f2(v['V'],2)} | {v['regD']} / {v['regV']} | {v['n']} |")
P('')

# ---------- m sweep
def readsw(dir_):
    res = {}
    for fn in glob.glob(dir_ + '/*.json'):
        d = json.load(open(fn))
        res.setdefault(d['name'], []).append(d)
    return res
new = readsw(OUT + '/sw')
old = readsw(OLDSW)
rows = []
for n, ds in new.items():
    o = old.get(n, [])
    mp = [st.mean([x for x in (d['times'].get('mplcp'), d['times'].get('mplcp#2')) if x]) for d in ds if d['times'].get('mplcp')]
    aa = [d['times']['mplcp#2'] / d['times']['mplcp'] for d in ds if d['times'].get('mplcp') and d['times'].get('mplcp#2')]
    reg = ds[0]['regions']['mplcp']
    best = []
    omp = []
    for d in o:
        c = [t for k, t in d['times'].items() if k not in ('mplcp', 'mplcp#2') and t and d['regions'][k] >= 0.99 * reg]
        if c:
            best.append(min(c))
        omp.append(st.mean([x for x in (d['times'].get('mplcp'), d['times'].get('mplcp#2')) if x]))
    m = re.match(r'rand_t(\d+)_x(\d+)_m(\d+)_s(\d+)', n)
    rows.append(dict(name=n, t=int(m[1]), x=int(m[2]), m=int(m[3]), s=int(m[4]), regions=reg, new_ms=med(mp), old_ms=med(omp), best=med(best), aa=med(aa), n=len(mp)))
sw = pd.DataFrame(rows)
if len(sw):
    sw['ratio_new'] = sw.new_ms / sw.best
    sw['ratio_old'] = sw.old_ms / sw.best
    sw['new_over_old'] = sw.new_ms / sw.old_ms
    P('### m sweep (rand, t = 8, x = 5; mplcp re-timed on 6ca552e, best other solver from the first structure sweep)\n')
    P('| m | seed | regions | mplcp ms (now) | mplcp ms (cc65f45) | best other ms | ratio now | ratio then | now / then | A/A |')
    P('|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
    for _, r in sw[sw.t == 8].sort_values(['m', 's']).iterrows():
        if r.x == 5:
            P(f"| {r.m} | {r.s} | {r.regions} | {f2(r.new_ms,2)} | {f2(r.old_ms,2)} | {f2(r.best,2)} | {f2(r.ratio_new)} | {f2(r.ratio_old)} | {f2(r.new_over_old)} | {f2(r.aa)} |")
    P('\nMedian over the three seeds:\n')
    P('| m | ratio now | ratio then | mplcp time now / then |')
    P('|---:|---:|---:|---:|')
    g = sw[(sw.t == 8) & (sw.x == 5)].groupby('m')
    for m_, d in g:
        P(f"| {m_} | {f2(d.ratio_new.median())} | {f2(d.ratio_old.median())} | {f2(d.new_over_old.median())} |")
    P('')
sw.to_csv(D + '/sweep_summary.csv', index=False)

# ---------- work units
names = []
src = open(CENSUS).read()
body = src[src.index('pub enum Counter'):]
body = body[:body.index('\n    }\n')]
for l in body.splitlines()[1:]:
    mm = re.match(r'\s+([A-Z][A-Za-z0-9]*),\s*$', l)
    if mm:
        names.append(mm[1])
IX = {n: i for i, n in enumerate(names)}


def cen(n, a):
    fn = f'{OUT}/cen_{n}_{a}.json'
    if os.path.exists(fn) and os.path.getsize(fn):
        try:
            return json.load(open(fn))
        except Exception:
            return None


def led(n, a):
    fn = f'{OUT}/led_{n}_{a}.json'
    return json.load(open(fn)) if os.path.exists(fn) and os.path.getsize(fn) else None


def featj(n):
    for sub in ('feat', 'feat_sw', 'feat3'):
        fn = f'{OUT}/{sub}/{n}.json'
        if os.path.exists(fn):
            return json.load(open(fn))


def units_m(n):
    d = led(n, 'mplcp')
    if not d:
        return None
    R = d['regions']
    fj = featj(n)
    lp = d['lp_calls']
    chain = sum(d[o]['ct'][3] - d[o]['ct'][4] for o in ('o0', 'o1', 'o2'))
    builds = sum(sum(x) for x in d['b_n'])
    members = sum(r[6] for r in d['r1'])
    res = dict(R=R, facets=d['x'][1] / R, searched=(d['x'][1] - d['x'][2] - d['x'][3]) / R, builds=builds / R, lp=(lp + chain) / R, lp_only=lp / R, chain=chain / R, members=members / R, ms=d['solve_ms'])
    res['case2'] = (fj['case2_n'] / R) if fj else None
    res['nofac'] = None
    return res


def units_w(n, a):
    c = cen(n, a)
    if not c:
        return None
    cc = c['counters']
    g = lambda k: cc[IX[k]] if k in IX else 0
    R = c['regions']
    lp = sum(c['calls'][0])
    qp = sum(c['calls'][1])
    return dict(R=R, built=g('Built') / R, candgen=g('CandGen') / R, combgen=g('CombGen') / R, rankfail=g('CombRankFail') / R, comblp=g('CombLp') / R, infeas=g('CombInfeasible') / R, dup=g('Dup') / R,
                pdtests=g('PdTests') / R, pdlicq=g('PdLicq') / R, pdempty=g('PdEmpty') / R, lp=lp / R, qp=qp / R, s=c['solve_s'])


def wu_table(title, series):
    P(f'#### {title}\n')
    P('| problem | params | m | regions | mplcp: facets / region | mplcp: Case-2 facets / region | mplcp: rank-1 members tested / region | mplcp: builds / region | mplcp: LPs + chain objectives / region | winner | winner: candidates / region | winner: LICQ or rank rejections / region | winner: infeasible / region | winner: pd tests / region | winner: LPs / region |')
    P('|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|')
    for n, a, nt, mm in series:
        u, w = units_m(n), units_w(n, a)
        if not u or not w:
            continue
        P(f"| {n} | {nt} | {mm} | {u['R']} | {f2(u['facets'],1)} | {f2(u['case2'],1) if u['case2'] is not None else ''} | {f2(u['members'],1)} | {f2(u['builds'],2)} | {f2(u['lp'],1)} | {a} | {f2(max(w['candgen'], w['pdtests']),1)} | {f2(w['rankfail']+w['pdlicq'],1)} | {f2(w['infeas']+w['pdempty'],1)} | {f2(w['pdtests'],1)} | {f2(w['lp'],1)} |")
    P('')


# series definitions read from the problem lists
probs = [l.split() for l in open(D + '/prob.txt')]
ser = {}
for n, w, nt, pth in probs:
    ser[n] = (w, int(nt))
wu_table('Work units per region, 46 problems (mplcp ledger solve against the winner census solve)', [(n, w, nt, '') for n, (w, nt) in ser.items()])
wu_table('Series A: masses, horizon N2, params 6 to 16', [('masses3_N2', 'graph', 6, 23), ('masses4_N2', 'combinatorial', 8, ''), ('masses5_N2', 'combinatorial', 10, ''), ('masses6_N2', 'combinatorial', 12, ''), ('masses7_N2', 'combinatorial', 14, ''), ('masses8_N2', 'combinatorial', 16, '')])
wu_table('Series B: rand x5 m15, params 8 to 16', [('rand_t8_x5_m15_s0', 'parametric_daqp', 8, 15), ('rand_t10_x5_m15_s0', 'parametric_daqp', 10, 15), ('rand_t12_x5_m15_s0', 'graph', 12, 15), ('rand_t14_x5_m15_s0', 'graph', 14, 15), ('rand_t16_x5_m15_s0', 'graph', 16, 15)])
tt = [(f'rand_t{t}_x5_m20_s0', a, t, 20) for t in (6, 7, 8, 9, 10, 12) for a in ('combinatorial_graph', 'parametric_daqp')]
wu_table('Series C: rand x5 m20 s0, params 6 to 12 (two winners per problem)', tt)
mm = [(f'rand_t8_x5_m{m}_s0', a, 8, m) for m in (10, 15, 20, 25, 30) for a in ('combinatorial_graph', 'parametric_daqp')]
wu_table('Series D: rand t8 x5 s0, m 10 to 30 (two winners per problem)', mm)
json.dump(dict(names=names), open(D + '/counter_names.json', 'w'))
print('\n'.join(out))
