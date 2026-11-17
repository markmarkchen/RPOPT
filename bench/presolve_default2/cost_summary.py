#!/usr/bin/env python3
# cost_summary.py <out dir>: what the presolve adds to building a program, per program and as a share of the mplcp solve (solve_s of the N1 region_hash run).
#   out/cost/{O,N}/<name>.out: "<name> removed R rows_before M off_ms x on_ms y added_ms z added_pct_of_off p" (presolve_cost, 9 alternating loads, medians)
#   O = fa99d0b3 (sequential removal), N = this branch (two-stage). The shares use the same solve time for both.
import glob, os, re, statistics, sys
D = sys.argv[1]


def load(t):
    r = {}
    for f in glob.glob(f'{D}/cost/{t}/*.out'):
        w = open(f).read().split()
        if len(w) >= 12:
            r[w[0]] = dict(removed=int(w[2]), rows=int(w[4]), off=float(w[6]), on=float(w[8]), add=float(w[10]))
    return r


def solve_ms():
    r = {}
    for f in glob.glob(f'{D}/hash/mplcp_N1/*.out'):
        m = re.search(r'solve_s ([\d.]+)', open(f).read())
        if m:
            r[os.path.basename(f)[:-4]] = float(m.group(1)) * 1e3
    return r


O, N, S = load('O'), load('N'), solve_ms()
names = sorted(set(O) & set(N))
aff = [n for n in names if N[n]['removed'] > 0 or O[n]['removed'] > 0]
una = [n for n in names if n not in aff]


def row(label, ns, T):
    a = [T[n]['add'] for n in ns]
    sh = [100 * T[n]['add'] / S[n] for n in ns if n in S and S[n] > 0]
    if not a:
        return
    print(f'| {label} | {len(ns)} | {statistics.mean(a):.3f} | {statistics.median(a):.3f} | {max(a):.3f} ({max(ns, key=lambda n: T[n]["add"])}) | {statistics.median(sh):.2f}% | {sum(x > 10 for x in sh)} | {sum(x > 100 for x in sh)} |')


print('| group (added ms to building the program) | programs | mean | median | max | median share of the mplcp solve | share over 10% | over 100% |')
print('|---|--:|--:|--:|--|--:|--:|--:|')
for lab, ns in [('all 163', names), ('60 with removals', aff), ('103 without', una)]:
    row(f'{lab}, fa99d0b3', ns, O)
    row(f'{lab}, this branch', ns, N)
print()
print('per program with removals (ms added, fa99d0b3 -> this branch; mplcp solve ms; share):')
print('| program | removed | fa99d0b3 | this branch | mplcp solve | share, this branch |')
print('|---|--:|--:|--:|--:|--:|')
for n in aff:
    s = S.get(n)
    a = N[n]['add']
    sol = '' if s is None else '%.2f' % s
    sh = '' if not s else '%.2f%%' % (100 * a / s)
    print('| %s | %d | %.3f | %.3f | %s | %s |' % (n, N[n]['removed'], O[n]['add'], a, sol, sh))
