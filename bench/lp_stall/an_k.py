"""Stall gap K against main on the problems that differ at K = 1000: python3 an_k.py <W copy>.
For each K (1000 is out_sets/new, 0 = rule off is out_sets/main) and problem: region_hash line and the number of sets lost / gained against main."""
import sys, re, os, glob

D = sys.argv[1]


def line(t):
    m = re.search(r'regions (\d+) facet_rows (\d+) hash (\w+)', t)
    return m.groups() if m else None


rows = {}
for f in sorted(glob.glob(f'{D}/out_sets/k*/*/*.out')):
    k = f.split('/out_sets/k')[1].split('/')[0]
    alg, n = f.split('/')[-2], os.path.basename(f)[:-4]
    rows.setdefault((alg, n), {})[int(k)] = f[:-4]
for (alg, n), ks in sorted(rows.items()):
    m = f'{D}/out_sets/main/{alg}/{n}'
    ks[1000] = f'{D}/out_sets/new/{alg}/{n}'
    ms = set(open(m + '.sets').read().split('\n'))
    hm = line(open(m + '.out').read())
    out = []
    for k in sorted(ks):
        s = set(open(ks[k] + '.sets').read().split('\n'))
        h = line(open(ks[k] + '.out').read())
        out.append(f'K={k}: ' + ('identical' if h == hm and s == ms else f'regions {h[0]} (main {hm[0]}), lost {len(ms - s)}, gained {len(s - ms)}, hash {"=" if h[2] == hm[2] else "!="}'))
    print(alg, n, '; '.join(out))
