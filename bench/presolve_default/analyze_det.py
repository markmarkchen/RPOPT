#!/usr/bin/env python3
# analyze_det.py <out dir>: from out/det/<name>.out (3 runs of dep_rows_pd) and out/hash/mplcp_dep0/<name>.out (cold solve_s) the presolve cost table and the guard counts.
#   prints a markdown table of the problems with at least one certified row and a summary; with --all every problem.
import glob, os, re, statistics, sys
D = sys.argv[1]
ALL = '--all' in sys.argv
rows = []
tot = dict(problems=0, withrem=0, rem=0, g = {t: 0 for t in ('1e-10', '1e-9', '1e-8', '1e-7', '1e-6')})
kept_names = {t: [] for t in tot['g']}
for f in sorted(glob.glob(D + '/det/*.out')):
    n = os.path.basename(f)[:-4]
    ls = [l for l in open(f) if ' rows ' in l]
    if not ls:
        continue
    ms = statistics.median(float(re.search(r' ms ([\d.]+) load_ms', l).group(1)) for l in ls)
    ld = statistics.median(float(re.search(r'load_ms ([\d.]+)', l).group(1)) for l in ls)
    l = ls[0]
    m = re.search(r'rows (\d+) thetarows (\d+) removed (\d+).*?undecided (\d+) uncertified (\d+) maxbound ([\d.e+-]+) idx \[([\d, ]*)\] guarded_at 1e-10 (\d+) 1e-9 (\d+) 1e-8 (\d+) 1e-7 (\d+) 1e-6 (\d+) boxR ([\d.e+-]+) ratios \[(.*)\]', l)
    nrows, nt, rem, und, unc, mb, idx, g10, g9, g8, g7, g6, boxr, ratios = m.groups()
    solve = None
    sf = f'{D}/hash/mplcp_dep0/{n}.out'
    if os.path.exists(sf):
        sm = re.search(r'solve_s ([\d.]+)', open(sf).read())
        solve = float(sm.group(1)) * 1e3 if sm else None
    tot['problems'] += 1
    r = int(rem)
    if r:
        tot['withrem'] += 1
        tot['rem'] += r
    for t, v in zip(tot['g'], (g10, g9, g8, g7, g6)):
        tot['g'][t] += int(v)
        if int(v):
            kept_names[t].append(f'{n}({v})')
    rows.append((n, int(nrows), r, int(g8), ms, ld, solve, float(mb), float(boxr), ratios))
print('| problem | rows | certified | kept by guard 1e-8 | largest bound | box R | presolve ms | load ms (no presolve) | mplcp cold solve ms (presolve off) | presolve / solve |')
print('|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|')
for n, nr, r, g8, ms, ld, solve, mb, boxr, ratios in rows:
    if not r and not ALL:
        continue
    pct = f'{100 * ms / solve:.1f}%' if solve else ''
    print(f'| {n} | {nr} | {r} | {g8} | {mb:.1e} | {boxr:.1e} | {ms:.2f} | {ld:.2f} | {solve:.1f} | {pct} |' if solve else f'| {n} | {nr} | {r} | {g8} | {mb:.1e} | {boxr:.1e} | {ms:.2f} | {ld:.2f} | n/a | |')
print()
print(f"problems {tot['problems']}, with certified rows {tot['withrem']}, certified rows {tot['rem']}")
for t, v in tot['g'].items():
    print(f'rows kept by a guard of {t} (1 + |b_k|): {v}  in {", ".join(kept_names[t])}')
