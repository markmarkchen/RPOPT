#!/usr/bin/env python3
# compare.py <out dir>: the gates of presolve-cut. Tags: B1 main 0dc28b94, C1 this branch (dual-based certificate), both with the presolve on.
#   removed sets: DEPROWS line of the .err files (rows removed, rows_before, undecided, uncertified, guarded, maxbound) of every mplcp hash run and every walk run;
#                 the removed rows and the counts must be equal, maxbound may differ (largest change reported). DUALCERT line of C1: dual path vs fallback.
#   solved sets:  B1 against C1, byte-equal sorted-set files and equal hash fields of the output (regions, facet_rows, hash, sets, LFREE), for mplcp (163),
#                 the other solvers (60 programs each), the walk variants (50) and dp.
import glob, os, re, sys
D = sys.argv[1]


def fields(p):
    t = open(p).read()
    m = re.search(r'regions (\d+) facet_rows (\d+) hash (\w+) sets (\w+)', t)
    lf = re.search(r'LFREE regions (\d+) hash (\w+)', t)
    return (m.groups() if m else None, lf.groups() if lf else None)


def have(d, n):
    return os.path.exists(f'{d}/{n}.sets') and os.path.exists(f'{d}/{n}.out')


def names(d):
    return sorted(os.path.basename(f)[:-5] for f in glob.glob(d + '/*.sets'))


def dep(p):
    t = open(p).read()
    m = re.search(r'DEPROWS removed (\d+) of (\d+) ms \S+ undecided (\d+) uncertified (\d+) guarded (\d+) maxbound (\S+) rows (\[[^\]]*\])', t)
    d = re.search(r'DUALCERT dual (\d+) fallback (\d+)', t)
    return (m.groups() if m else None), (tuple(map(int, d.groups())) if d else None)


bad_all = []
print('### solved sets, B1 against C1')
groups = [(a, f'{D}/hash/{a}_B1', f'{D}/hash/{a}_C1') for a in sorted(set(os.path.basename(x).rsplit('_', 1)[0] for x in glob.glob(D + '/hash/*_C1')))]
groups.append(('walk variants', f'{D}/ws/B1', f'{D}/ws/C1'))
for title, b, c in groups:
    ns = [n for n in names(c) if have(b, n)]
    bad = [n for n in ns if open(f'{b}/{n}.sets', 'rb').read() != open(f'{c}/{n}.sets', 'rb').read() or fields(f'{b}/{n}.out') != fields(f'{c}/{n}.out')]
    miss = [n for n in names(c) if not have(b, n)] + [n for n in names(b) if not have(c, n)]
    print(f'* {title}: {len(ns) - len(bad)} of {len(ns)} pairs identical' + (f'; DIFFERENT {bad}' if bad else '') + (f'; unpaired {sorted(set(miss))}' if miss else ''))
    bad_all += bad
for n in names(f'{D}/dp/C1') if os.path.isdir(f'{D}/dp/C1') else []:
    if not have(f'{D}/dp/B1', n):
        print(f'* dp {n}: no pair')
        continue
    ob = open(f'{D}/dp/B1/{n}.out').read().split()[:-2]
    oc = open(f'{D}/dp/C1/{n}.out').read().split()[:-2]
    same = ob == oc and open(f'{D}/dp/B1/{n}.sets', 'rb').read() == open(f'{D}/dp/C1/{n}.sets', 'rb').read()
    print(f'* dp {n}: identical {same}')

print('\n### removed sets, B1 against C1')
for title, bd, cd, pat in [('mplcp', f'{D}/hash/mplcp_B1', f'{D}/hash/mplcp_C1', '*.err'), ('walk files', f'{D}/ws/B1', f'{D}/ws/C1', '*.err')]:
    n_pairs = n_eq_rows = n_eq_cnt = tot_rem = 0
    dual = fb = 0
    worst = (0.0, '', 0.0, 0.0)
    diffs = []
    for f in sorted(glob.glob(cd + '/' + pat)):
        n = os.path.basename(f)
        g = bd + '/' + n
        if not os.path.exists(g):
            continue
        (cb, _), (cc, dc) = dep(g), dep(f)
        if cb is None or cc is None:
            continue
        n_pairs += 1
        # removed, rows_before and the rows list must match; undecided, uncertified, guarded counts must match
        if cb[0] == cc[0] and cb[1] == cc[1] and cb[6] == cc[6]:
            n_eq_rows += 1
        else:
            diffs.append((n, 'rows', cb[:2] + (cb[6],), cc[:2] + (cc[6],)))
        if cb[2:5] == cc[2:5]:
            n_eq_cnt += 1
        else:
            diffs.append((n, 'counts', cb[2:5], cc[2:5]))
        tot_rem += int(cc[0])
        bb, bc = float(cb[5]), float(cc[5])
        ch = abs(bc - bb)
        if ch > worst[0]:
            worst = (ch, n, bb, bc)
    print(f'* {title}: pairs {n_pairs}; same removed rows and rows_before {n_eq_rows}; same guarded/uncertified/undecided {n_eq_cnt}; removals total (C1) {tot_rem}')
    print(f'  largest change of maxbound: {worst[0]:.3e} ({worst[1]}: {worst[2]:.3e} -> {worst[3]:.3e})')
    for d in diffs:
        print('  DIFF', d)
# DUALCERT counts are process-wide per run: sum over the mplcp runs
dual = fb = runs = 0
for f in glob.glob(f'{D}/hash/mplcp_C1/*.err'):
    _, dc = dep(f)
    if dc:
        runs += 1
        dual += dc[0]
        fb += dc[1]
print(f'* dual path / fallback over the {runs} mplcp runs (C1) that reached the presolve: {dual} / {fb} (fallback includes rows whose dense LP also fails)')
sys.exit(1 if bad_all else 0)
