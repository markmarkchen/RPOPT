#!/usr/bin/env python3
# setdiff.py <out dir> <alg> <problem>...: the sets only in the labelled dep0 run and only in the dep1 run (label rule of compare_pd.py), with the removed rows.
import re, sys
D, alg = sys.argv[1], sys.argv[2]


def sets(p):
    return set(tuple(int(x) for x in l.strip()[1:-1].split(',') if x.strip()) for l in open(p) if l.strip())


for n in sys.argv[3:]:
    err = open(f'{D}/hash/{alg}_dep1/{n}.err').read()
    rem = [int(x) for x in re.search(r'rows \[([\d, ]*)\]', err.split('DEPROWS')[1]).group(1).split(',') if x.strip()]
    supp = {}
    for tok in re.search(r'DEPSUPP ?(.*)', err).group(1).split():
        k, js = tok.split(':')
        supp[int(k)] = [int(x) for x in js.split(',') if x]
    s0, s1 = sets(f'{D}/hash/{alg}_dep0/{n}.sets'), sets(f'{D}/hash/{alg}_dep1/{n}.sets')
    lab = lambda s: tuple(sorted({x for x in s if x not in rem} | {y for x in s if x in rem for y in supp.get(x, []) if y not in rem}))
    m0 = set(lab(s) for s in s0)
    print(n, 'removed', rem, 'supp', supp, 'only d0 (labelled)', len(m0 - s1), 'only d1', len(s1 - m0), sorted(m0 - s1)[:3], sorted(s1 - m0)[:3])
