#!/usr/bin/env python3
"""Variants of a benchmark problem JSON (processed program: A x <= b + F theta, A_t theta <= b_t, objective with H, Q, c).
gen_variants.py <outdir> <base_json> <tag>   writes <tag>__<variant>.json and prints the variant names.
Injection (rates r are fractions of the original row count m):
  par<r>   r*m redundant parallel rows: copy of row i with a large slack (never active; row count only)
  combo<r> r*m rows A_i + A_j (b, F summed): active exactly where rows i and j are both active (dependent active set)
  twin<r>  r*m copies of row i with b_i + 1e-7*(1+|b_i|) (a near-twin: a numerically near-degenerate pair)
Scaling:
  rows<s>  every constraint row (A_i, b_i, F_i) multiplied by a log-uniform factor in [1/s, s] (same partition)
  par_s<s> theta = s * theta': F, H and A_t columns multiplied by s (same partition up to the rescaling)
  var_s<s> x_j = s_j x_j' with s_j log-uniform in [1/s, s]: A, H, Q, c scaled (same partition)
"""
import json, math, os, random, sys

out, base, tag = sys.argv[1:4]
d = json.load(open(base))
m = len(d['A'])
os.makedirs(out, exist_ok=True)


def write(name, dd):
    json.dump(dd, open(f"{out}/{tag}__{name}.json", "w"))
    print(f"{tag}__{name}")


def copy():
    return json.loads(json.dumps(d))


def col(v):
    return v


def bval(dd, i):
    b = dd['b'][i]
    return b[0] if isinstance(b, list) else b


def setb(dd, i, v):
    if isinstance(dd['b'][i], list):
        dd['b'][i] = [v]
    else:
        dd['b'][i] = v


def addrow(dd, a, b, f):
    dd['A'].append(a)
    dd['b'].append([b] if isinstance(dd['b'][0], list) else b)
    dd['F'].append(f)


bmax = max(abs(bval(d, i)) for i in range(m)) + 1.0
for kind in ['par', 'combo', 'twin']:
    for r in [0.25, 0.5, 1.0]:
        rng = random.Random(7)
        k = max(1, round(r * m))
        dd = copy()
        for t in range(k):
            i = rng.randrange(m)
            if kind == 'par':
                addrow(dd, list(d['A'][i]), bval(d, i) + 100.0 * bmax, list(d['F'][i]))
            elif kind == 'twin':
                addrow(dd, list(d['A'][i]), bval(d, i) + 1e-7 * (1 + abs(bval(d, i))), list(d['F'][i]))
            else:
                j = rng.randrange(m)
                while j == i:
                    j = rng.randrange(m)
                addrow(dd, [a + b for a, b in zip(d['A'][i], d['A'][j])], bval(d, i) + bval(d, j),
                       [a + b for a, b in zip(d['F'][i], d['F'][j])])
        write(f"{kind}{r:g}", dd)

for s in [10, 100, 1000]:
    rng = random.Random(11)
    dd = copy()
    for i in range(m):
        f = math.exp(rng.uniform(-math.log(s), math.log(s)))
        dd['A'][i] = [a * f for a in dd['A'][i]]
        setb(dd, i, bval(dd, i) * f)
        dd['F'][i] = [a * f for a in dd['F'][i]]
    write(f"rows{s}", dd)
for s in [1e-2, 1e2]:
    dd = copy()
    dd['F'] = [[a * s for a in row] for row in dd['F']]
    dd['H'] = [[a * s for a in row] for row in dd['H']]
    dd['A_t'] = [[a * s for a in row] for row in dd['A_t']]
    write(f"par_s{s:g}", dd)
for s in [10, 1000]:
    rng = random.Random(13)
    nx = len(d['A'][0])
    sc = [math.exp(rng.uniform(-math.log(s), math.log(s))) for _ in range(nx)]
    dd = copy()
    dd['A'] = [[a * sc[j] for j, a in enumerate(row)] for row in dd['A']]
    dd['H'] = [[a * sc[i] for a in row] for i, row in enumerate(dd['H'])]
    if 'Q' in dd:
        dd['Q'] = [[a * sc[i] * sc[j] for j, a in enumerate(row)] for i, row in enumerate(dd['Q'])]
    dd['c'] = [[v[0] * sc[i]] if isinstance(v, list) else v * sc[i] for i, v in enumerate(dd['c'])]
    write(f"var_s{s}", dd)
