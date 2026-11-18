"""Paired timing analysis of the cheb-dual runs.

usage: analyze.py <time_out_dir> [gs8_table.md]
Reads <name>.<alt>.<kind>.time (lines '<label> <solve_s>'; labels main, main2, branch) and prints, per problem:
 - the median over alternations of branch/main (AB tasks, or TRI tasks) and of main2/main (AA tasks or TRI), each ratio taken inside one task
   from the mean of that task's solves of each label;
 - the min and max, a two-sided exact Wilcoxon signed-rank p-value of log(branch/main) against 0 (zero differences dropped), and the same for the A/A ratio;
 - a sign test over the problems (branch/main below 1 versus above).
With a goal-status-8 table, the new ratio of mplcp against the fastest complete solver is printed for the problems in it
(ratio_gs8 x median(branch/main), which holds the winner fixed).
"""
import glob
import itertools
import math
import os
import re
import statistics
import sys


def wilcoxon_exact(d):
    d = [x for x in d if x != 0]
    n = len(d)
    if n == 0:
        return 1.0
    order = sorted(range(n), key=lambda i: abs(d[i]))
    # ranks with ties averaged
    ranks = [0.0] * n
    i = 0
    while i < n:
        j = i
        while j + 1 < n and abs(d[order[j + 1]]) == abs(d[order[i]]):
            j += 1
        for k in range(i, j + 1):
            ranks[order[k]] = (i + j) / 2 + 1
        i = j + 1
    wp = sum(r for r, x in zip(ranks, d) if x > 0)
    tot = n * (n + 1) / 2
    # exact distribution by enumeration of sign patterns (n <= ~20)
    if n > 20:
        mu, sd = tot / 2, math.sqrt(n * (n + 1) * (2 * n + 1) / 24)
        z = (wp - mu) / sd
        return math.erfc(abs(z) / math.sqrt(2))
    cnt = 0
    extreme = 0
    for signs in itertools.product((0, 1), repeat=n):
        w = sum(r for r, s in zip(ranks, signs) if s)
        cnt += 1
        if abs(w - tot / 2) >= abs(wp - tot / 2) - 1e-9:
            extreme += 1
    return extreme / cnt


def sign_test(k, n):
    # two-sided binomial p, p = 1/2
    if n == 0:
        return 1.0
    kk = min(k, n - k)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(kk + 1)) / 2 ** n)


d = sys.argv[1]
rows = {}
nodes = {}
for f in sorted(glob.glob(os.path.join(d, '*.time'))):
    base = os.path.basename(f)[:-5]
    name, alt, kind = base.rsplit('.', 2)
    lines = open(f).read().strip().split('\n')
    nodes.setdefault(name, []).append(lines[0].split()[1] if lines[0].startswith('node') else '?')
    t = {}
    for l in lines[1:]:
        a = l.split()
        if len(a) == 2 and re.match(r'^[0-9.]+$', a[1]):
            t.setdefault(a[0], []).append(float(a[1]))
    m = lambda k: statistics.mean(t[k]) if t.get(k) else None
    r = rows.setdefault(name, {'ab': [], 'aa': []})
    if m('main') and m('branch'):
        r['ab'].append(m('branch') / m('main'))
    if m('main') and m('main2'):
        r['aa'].append(m('main2') / m('main'))

gs8 = {}
if len(sys.argv) > 2:
    for l in open(sys.argv[2]):
        c = [x.strip() for x in l.split('|')]
        if len(c) > 11 and re.match(r'^[A-D]$', c[1]) and re.match(r'^[0-9.]+$', c[5]):
            gs8[c[3]] = (float(c[5]), c[11])

print('| problem | n | main s (median) | branch/main median | min | max | Wilcoxon p | A/A median | A/A p | gs8 ratio | new ratio |')
print('|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|')
below = above = 0
for name in sorted(rows):
    ab, aa = rows[name]['ab'], rows[name]['aa']
    if not ab:
        continue
    med = statistics.median(ab)
    p = wilcoxon_exact([math.log(x) for x in ab])
    pa = wilcoxon_exact([math.log(x) for x in aa]) if aa else float('nan')
    if med < 1:
        below += 1
    elif med > 1:
        above += 1
    g = gs8.get(name)
    print('| %s | %d | | %.4f | %.4f | %.4f | %.4f | %s | %s | %s | %s |' % (
        name, len(ab), med, min(ab), max(ab), p,
        '%.4f' % statistics.median(aa) if aa else '', '%.3f' % pa if aa else '',
        '%.3f' % g[0] if g else '', '%.3f' % (g[0] * med) if g else ''))
print()
print('sign test over the problems: branch faster on %d, slower on %d, two-sided p = %.4g' % (below, above, sign_test(below, below + above)))
