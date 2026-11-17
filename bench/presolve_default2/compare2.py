#!/usr/bin/env python3
# compare2.py <out dir> [alg ...]: the gates of presolve-default-2. Tags: M0 main, O1 fa99d0b3 default, N1 / N0 this branch on / off.
#   off == main:   N0 against M0, bit for bit: the sorted-set files are byte-equal and the hash fields of the output (regions, facet_rows, hash, sets, LFREE) are equal.
#   on == before:  N1 against O1: the sorted sets are equal as lists of distinct sets and the region counts are equal; every other row is listed with both counts.
#   N1 against N0: sets verbatim equal (context: the effect of the presolve itself, as in presolve_default.md).
# A pair is skipped ("no pair") when either run failed or timed out. Walk variants (out/ws/<tag>) and dp (out/dp/N1, out/dp/N0) are compared the same way.
import glob, os, re, sys
D = sys.argv[1]
only = sys.argv[2:]


def sets(p):
    return sorted(set(tuple(int(x) for x in l.strip()[1:-1].split(',') if x.strip()) for l in open(p) if l.strip()))


def fields(p):
    t = open(p).read()
    m = re.search(r'regions (\d+) facet_rows (\d+) hash (\w+) sets (\w+)', t)
    lf = re.search(r'LFREE regions (\d+) hash (\w+)', t)
    return (m.groups() if m else None, lf.groups() if lf else None)


def regions(p):
    f = fields(p)[0]
    if f:
        return int(f[0])
    m = re.search(r'regions (\d+)', open(p).read())
    return int(m.group(1)) if m else None


def have(d, n):
    return os.path.exists(f'{d}/{n}.sets') and os.path.exists(f'{d}/{n}.out')


def names(d):
    return sorted(os.path.basename(f)[:-5] for f in glob.glob(d + '/*.sets'))


def block(title, dirs):
    d = {t: x for t, x in dirs.items()}
    ns = sorted(set(names(d['N0'])) | set(names(d['N1'])))
    print(f'### {title}')
    off = [n for n in ns if have(d['N0'], n) and have(d['M0'], n)]
    off_bad = []
    for n in off:
        same = open(f"{d['N0']}/{n}.sets", 'rb').read() == open(f"{d['M0']}/{n}.sets", 'rb').read() and fields(f"{d['N0']}/{n}.out") == fields(f"{d['M0']}/{n}.out")
        if not same:
            off_bad.append(n)
    on = [n for n in ns if have(d['N1'], n) and have(d['O1'], n)]
    on_bad = []
    for n in on:
        s1, s2 = sets(f"{d['N1']}/{n}.sets"), sets(f"{d['O1']}/{n}.sets")
        r1, r2 = regions(f"{d['N1']}/{n}.out"), regions(f"{d['O1']}/{n}.out")
        if s1 != s2 or r1 != r2:
            on_bad.append((n, len(s2), len(s1), r2, r1))
    ctx = [n for n in ns if have(d['N1'], n) and have(d['N0'], n)]
    ctx_eq = sum(sets(f"{d['N1']}/{n}.sets") == sets(f"{d['N0']}/{n}.sets") for n in ctx)
    print(f'* off == main: {len(off) - len(off_bad)} of {len(off)} pairs bit-identical' + (f'; DIFFERENT: {off_bad}' if off_bad else ''))
    print(f'* on == fa99d0b3: {len(on) - len(on_bad)} of {len(on)} pairs equal (sets and region counts)' + ('' if not on_bad else '; different:'))
    for n, a, b, r, s in on_bad:
        print(f'  * {n}: distinct sets O1 {a} / N1 {b}, regions O1 {r} / N1 {s}')
    print(f'* context, on vs off of this branch: sets verbatim equal {ctx_eq} of {len(ctx)}')
    print()


algs = only or sorted(set(os.path.basename(x).rsplit('_', 1)[0] for x in glob.glob(D + '/hash/*_N1')))
for a in algs:
    block(a, {t: f'{D}/hash/{a}_{t}' for t in ['M0', 'O1', 'N1', 'N0']})
if not only and os.path.isdir(D + '/ws/N1'):
    block('walk variants (mplcp)', {t: f'{D}/ws/{t}' for t in ['M0', 'O1', 'N1', 'N0']})
if not only and os.path.isdir(D + '/dp/N1'):
    print('### dp (di_N8, di_N10, di_N12): on vs off of this branch')
    for n in names(D + '/dp/N1'):
        if not (have(D + '/dp/N1', n) and have(D + '/dp/N0', n)):
            print(f'* {n}: no pair')
            continue
        o1, o0 = open(f'{D}/dp/N1/{n}.out').read().split(), open(f'{D}/dp/N0/{n}.out').read().split()
        keep = lambda t: [x for i, x in enumerate(t) if i < len(t) - 1 and t[i - 1] != 'solve_s' and x != 'solve_s'][:]
        eq = sets(f'{D}/dp/N1/{n}.sets') == sets(f'{D}/dp/N0/{n}.sets')
        print(f'* {n}: sets equal {eq}; on: {" ".join(o1[1:-2])}; off: {" ".join(o0[1:-2])}')
