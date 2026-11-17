"""Gate analysis (run locally on rsynced outputs).

  python3 an_gate.py <W copy with out_sets, out_ws, out_time>

sets: per algorithm, main against new: region_hash line (regions, facet_rows, hash, sets hash) and the sorted active-set files.
ws:   walk_scale sets, main against new.
time: new/main and the A/A ratio main2/main, median over alternations per problem.
"""
import sys, os, re, glob, collections, statistics as st

D = sys.argv[1]


def line(t):
    m = re.search(r'(\w+) regions (\d+) facet_rows (\d+) hash (\w+) sets (\w+)', t)
    return m.groups() if m else None


for alg in ('mplcp', 'graph', 'mplp_lex'):
    names = sorted(os.path.basename(f)[:-4] for f in glob.glob(f'{D}/out_sets/main/{alg}/*.out'))
    same = diff = missing = 0
    bad = []
    for n in names:
        a, b = f'{D}/out_sets/main/{alg}/{n}', f'{D}/out_sets/new/{alg}/{n}'
        if not os.path.exists(b + '.out'):
            missing += 1
            continue
        ha, hb = line(open(a + '.out').read()), line(open(b + '.out').read())
        sa = open(a + '.sets').read() if os.path.exists(a + '.sets') else None
        sb = open(b + '.sets').read() if os.path.exists(b + '.sets') else None
        if ha == hb and sa == sb:
            same += 1
        else:
            diff += 1
            sa_, sb_ = set((sa or '').split('\n')), set((sb or '').split('\n'))
            bad.append((n, ha, hb, len(sa_ - sb_), len(sb_ - sa_)))
    print(f'{alg}: {len(names)} problems on main, identical {same}, different {diff}, new missing {missing}')
    for r in bad:
        print('   DIFF', r)

ws = collections.Counter()
for f in sorted(glob.glob(f'{D}/out_ws/main/*.sets')):
    g = f.replace('/main/', '/new/')
    if not os.path.exists(g):
        ws['missing'] += 1
        continue
    ws['identical' if open(f).read() == open(g).read() else 'DIFFERENT ' + os.path.basename(f)] += 1
print('walk_scale:', dict(ws))

new, aa, solo = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
nodes = set()
for f in sorted(glob.glob(f'{D}/out_time/*.time')):
    name, alt, mode = os.path.basename(f)[:-5].rsplit('.', 2)
    runs = collections.defaultdict(list)
    for l in open(f):
        p = l.split()
        if p[0] == 'node':
            nodes.add(p[1])
        elif len(p) == 2:
            runs[p[0]].append(float(p[1]))
    med = {k: st.median(v) for k, v in runs.items()}
    if 'main' in med:
        solo[name].append(med['main'])
        if 'new' in med:
            new[name].append(med['new'] / med['main'])
        if 'main2' in med:
            aa[name].append(med['main2'] / med['main'])
print('| problem | main solve (s) | new/main median (range, n) | A/A median (range, n) |')
print('|---|---|---|---|')
rg = lambda v: '%.3f to %.3f' % (min(v), max(v)) if v else '-'
for n in sorted(set(new) | set(aa)):
    print('| %s | %.2f | %.3f (%s, %d) | %.3f (%s, %d) |' % (n, st.median(solo[n]), st.median(new[n]) if new[n] else float('nan'), rg(new[n]), len(new[n]), st.median(aa[n]) if aa[n] else float('nan'), rg(aa[n]), len(aa[n])))
print('nodes', sorted(nodes))
