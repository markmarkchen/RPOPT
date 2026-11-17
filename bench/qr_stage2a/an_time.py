import sys, glob, os, statistics as st, collections, math
# usage: an_time.py <out_time dir> [problem=nt ...]   paired timing of q2 (MPLCP_QR=1 "on", switch off "off") against main, with the A/A pair main2/main
D = sys.argv[1]
nts = dict(a.split('=') for a in sys.argv[2:])
on = collections.defaultdict(list)
off = collections.defaultdict(list)
aa = collections.defaultdict(list)
solo = collections.defaultdict(list)
nodes = collections.defaultdict(set)
loads = collections.defaultdict(list)
for f in sorted(glob.glob(D + '/*.time')):
    base = os.path.basename(f)[:-5]
    name, alt, mode = base.rsplit('.', 2)
    runs = collections.defaultdict(list)
    for l in open(f):
        p = l.split()
        if p[0] == 'node':
            nodes[name].add(p[1])
            loads[name].append(float(p[3]))
        elif len(p) == 2:
            runs[p[0]].append(float(p[1]))
    med = {k: st.median(v) for k, v in runs.items()}
    if 'main' in med:
        solo[name].append(med['main'])
        if 'on' in med:
            on[name].append(med['on'] / med['main'])
        if 'off' in med:
            off[name].append(med['off'] / med['main'])
        if 'main2' in med:
            aa[name].append(med['main2'] / med['main'])


def rng(v):
    return '%.3f to %.3f' % (min(v), max(v)) if v else '-'


def med(v):
    return st.median(v) if v else float('nan')


names = sorted(set(on) | set(off) | set(aa))
print('| problem | params | main solve (s) | on/main median | on/main range (n) | off/main median (n) | A/A median | A/A range (n) | on inside A/A range |')
print('|---|---|---|---|---|---|---|---|---|')
out = 0
for n in names:
    a, o, b = on.get(n, []), off.get(n, []), aa.get(n, [])
    inside = bool(b) and bool(a) and min(b) <= med(a) <= max(b)
    if a and not inside:
        out += 1
    print('| %s | %s | %.2f | %.3f | %s (%d) | %.3f (%d) | %.3f | %s (%d) | %s |' % (n, nts.get(n, '?'), med(solo[n]), med(a), rng(a), len(a), med(o), len(o), med(b), rng(b), len(b), 'yes' if inside else 'NO'))
allon = [med(on[n]) for n in names if on.get(n)]
alloff = [med(off[n]) for n in names if off.get(n)]
allaa = [med(aa[n]) for n in names if aa.get(n)]
gm = lambda v: math.exp(sum(math.log(x) for x in v) / len(v)) if v else float('nan')
print()
print('median over problems: on/main %.4f, off/main %.4f, A/A %.4f; geometric mean on/main %.4f, off/main %.4f, A/A %.4f; on/main outside the A/A range: %d of %d' % (med(allon), med(alloff), med(allaa), gm(allon), gm(alloff), gm(allaa), out, len(allon)))
classes = [('2 to 3', 2, 3), ('4 to 5', 4, 5), ('6 to 8', 6, 8), ('10 to 16', 10, 16)]
print()
print('| parameters | problems | on/main median | on/main geometric mean | off/main median | A/A median |')
print('|---|---|---|---|---|---|')
for lab, lo, hi in classes:
    ns = [n for n in names if n in nts and nts[n].isdigit() and lo <= int(nts[n]) <= hi]
    if not ns:
        continue
    v1 = [med(on[n]) for n in ns if on.get(n)]
    v2 = [med(off[n]) for n in ns if off.get(n)]
    v3 = [med(aa[n]) for n in ns if aa.get(n)]
    print('| %s | %d | %.4f | %.4f | %.4f | %.4f |' % (lab, len(ns), med(v1), gm(v1), med(v2), med(v3)))
print()
for n in sorted(nodes):
    print('nodes', n, sorted(nodes[n]), 'load1 median %.1f' % st.median(loads[n]))
