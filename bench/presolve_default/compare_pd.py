#!/usr/bin/env python3
# compare_pd.py <out dir> [alg ...]: the presolve-default gate. For each algorithm (default: every out/hash/<alg>_dep0 directory) and for the walk variants (out/ws), the
# presolve-off run (dep0) against the default run (dep1) of the same binary:
#   sets verbatim: the sorted active sets are equal as lists of distinct sets (both runs report the numbering of the program with all rows);
#   label rule: the dep0 sets with the removed rows deleted and the composed support of each removed row added (DEPSUPP of the dep1 err) equal the dep1 sets;
#   regions: the region counts (hash runs) and whether LFREE (label-free hash) is equal.
# A pair is skipped (counted as "no pair") when either run failed or timed out. Prints a markdown table of the pairs that are not verbatim equal and a summary per algorithm.
import glob, os, re, sys
D = sys.argv[1]
only = sys.argv[2:]


def sets(p):
    return [tuple(int(x) for x in l.strip()[1:-1].split(',') if x.strip()) for l in open(p) if l.strip()]


def removal(err):
    t = open(err).read()
    m = re.search(r'DEPROWS removed (\d+) of (\d+) ms ([\d.]+) .*?rows \[([\d, ]*)\]', t)
    removed = [int(x) for x in m.group(4).split(',') if x.strip()] if m else []
    supp = {}
    ms_ = re.search(r'DEPSUPP ?(.*)', t)
    if ms_:
        for tok in ms_.group(1).split():
            k, js = tok.split(':')
            supp[int(k)] = [int(x) for x in js.split(',') if x]
    g = re.search(r'DEPROWS .*? guarded (\d+)', t)
    return removed, supp, int(g.group(1)) if g else 0


def label(s, removed, supp):
    base = {x for x in s if x not in removed}
    for x in s:
        if x in removed:
            base |= {y for y in supp.get(x, []) if y not in removed}
    return tuple(sorted(base))


def pair(d0, d1, name, kind):
    s0f, s1f, e1 = f'{d0}/{name}.sets', f'{d1}/{name}.sets', f'{d1}/{name}.err'
    if not (os.path.exists(s0f) and os.path.exists(s1f) and os.path.exists(e1)):
        return None
    removed, supp, guarded = removal(e1)
    s0, s1 = sets(s0f), sets(s1f)
    verb = sorted(set(s0)) == sorted(set(s1))
    lab = sorted(set(label(s, removed, supp) for s in s0)) == sorted(set(s1))
    reg = None
    if kind == 'hash':
        r = []
        for d in (d0, d1):
            t = open(f'{d}/{name}.out').read()
            m = re.search(r'\sregions (\d+) facet_rows', t)
            lf = re.search(r'LFREE regions (\d+) hash (\w+)', t)
            r.append((int(m.group(1)) if m else None, lf.groups() if lf else None))
        reg = (r[0][0], r[1][0], r[0][1] == r[1][1])
    return dict(removed=len(removed), guarded=guarded, verb=verb, lab=lab, reg=reg, n0=len(set(s0)), n1=len(set(s1)))


def report(title, d0, d1, kind):
    names = sorted(os.path.basename(f)[:-5] for f in glob.glob(d0 + '/*.sets'))
    res = {n: pair(d0, d1, n, kind) for n in names}
    ok = {n: r for n, r in res.items() if r}
    withrem = {n: r for n, r in ok.items() if r['removed']}
    print(f'### {title}')
    print(f'pairs {len(ok)} of {len(names)} dep0 runs (no pair: {len(names) - len(ok)}); with certified rows {len(withrem)}; sets verbatim equal {sum(r["verb"] for r in ok.values())}; label rule equal {sum(r["lab"] for r in ok.values())}', end='')
    if kind == 'hash':
        print(f'; region counts equal {sum(r["reg"][0] == r["reg"][1] for r in ok.values())}; LFREE hash equal {sum(r["reg"][2] for r in ok.values())}', end='')
    print('\n')
    bad = {n: r for n, r in ok.items() if not r['verb']}
    if bad:
        print('| problem | removed | sets dep0 / dep1 | regions dep0 / dep1 | label rule | LFREE equal |')
        print('|---|--:|--|--|---|---|')
        for n, r in bad.items():
            reg = f'{r["reg"][0]} / {r["reg"][1]}' if r['reg'] else ''
            lf = ('yes' if r['reg'][2] else 'NO') if r['reg'] else ''
            print(f'| {n} | {r["removed"]} | {r["n0"]} / {r["n1"]} | {reg} | {"yes" if r["lab"] else "NO"} | {lf} |')
        print()


algs = only or sorted(os.path.basename(d)[:-5] for d in glob.glob(D + '/hash/*_dep0'))
for a in algs:
    report(a, f'{D}/hash/{a}_dep0', f'{D}/hash/{a}_dep1', 'hash')
if os.path.isdir(D + '/ws/dep0') and not only:
    report('walk-scale variants (mplcp)', f'{D}/ws/dep0', f'{D}/ws/dep1', 'ws')
