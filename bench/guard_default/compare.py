"""Compares the guard-default gate outputs (run on Negishi: python3 compare.py ~/rpopt/guard-default/out). Text comparison only."""
import os, re, sys, statistics
O = sys.argv[1]
P = ['masses4_N3', 'masses5_N3', 'masses4_N4', 'masses4_N5', 'masses5_N4']
# region_hash values of the previous code (masses-build 8ecad665 on the gate profile, out/gate/{def,inf}/hash of the masses-build study)
OLD_DEF = {'masses4_N3': 'eebab856adaaabc7', 'masses5_N3': 'd54a96e3099ae86e', 'masses4_N4': 'a93ef7559dc8a1dc', 'masses4_N5': 'b7a59b5c6be9d3f5', 'masses5_N4': 'ebfd57f50bd99294'}
OLD_INF = {'masses4_N3': 'eebab856adaaabc7', 'masses5_N3': '7ec398e72bd57aae', 'masses4_N4': '71d02f72202bf93c', 'masses4_N5': 'fd22642752ba3982', 'masses5_N4': 'fceac1cff4bc46cc'}


def line(s, p):
    f = os.path.join(O, 'gate', s, p + '.out')
    if not os.path.exists(f):
        return None
    m = re.search(r'regions (\d+) facet_rows (\d+) hash ([0-9a-f]{16}) sets ([0-9a-f]{16}) solve_s ([0-9.]+)', open(f).read())
    return m.groups() if m else None


def sets(s, p):
    f = os.path.join(O, 'gate', s, p + '.sets')
    return open(f, 'rb').read() if os.path.exists(f) else None


print('problem  setting  regions rows hash sets solve_s')
for p in P:
    for s in ['def', 'g02', 'deftol', 'g02tol', 'par', 'dr', 'dr02']:
        print(p, s, line(s, p))
print()
for a, b, what in [('def', 'g02', 'new default vs 0.2 (serial)'), ('deftol', 'g02tol', 'radius.abs=1e-6: new default vs 0.2'), ('par', 'g02', 'mplcp_parallel (new default) vs serial 0.2'),
                   ('dr', 'dr02', 'RPOPT_DEP_ROWS=1: new default vs 0.2'), ('def', 'deftol', 'default tolerances vs radius.abs=1e-6 (different problem data tolerances; info only)')]:
    res = []
    for p in P:
        sa, sb = sets(a, p), sets(b, p)
        res.append((p, 'MISSING' if sa is None or sb is None else ('same' if sa == sb else 'DIFF')))
    print(what, res)
print()
for p in P:
    d, g = line('def', p), line('g02', p)
    print(p, 'def hash', d and d[2], 'old def', OLD_DEF[p], 'old inf', OLD_INF[p], '| g02 hash', g and g[2], 'equals old def:', g and g[2] == OLD_DEF[p], '| def equals old inf:', d and d[2] == OLD_INF[p])
print()
for kind in ('ab', 'aa'):
    for p in ['masses5_N3', 'masses4_N3']:
        r, nodes = [], []
        for alt in range(5):
            f = os.path.join(O, 'time', f'{kind}.{p}.{alt}.txt')
            if not os.path.exists(f):
                continue
            L = open(f).read().splitlines()
            t = {l.split()[0]: float(l.split()[-1]) for l in L[1:] if l.split()[-1].replace('.', '').isdigit()}
            other = 'B' if kind == 'ab' else 'A2'
            if 'A' in t and other in t:
                r.append(t['A'] / t[other]); nodes.append(L[0].split()[1])
        print(kind, p, 'ratios mplcp/' + ('combinatorial' if kind == 'ab' else 'mplcp copy'), [round(x, 3) for x in r], 'median', round(statistics.median(r), 3) if r else None, 'nodes', nodes)
