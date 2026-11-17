import sys, glob, os, statistics as st, collections, math
# usage: an_time.py <out_time dir>
# paired timing of sc (search-cut) against main, with the A/A pair main2/main. One task = one problem, one alternation, one mode (ALL: sc, main, main2;
# AB: sc, main; AA: main, main2); the ratio is formed inside the task from the median solve time of each binary.
D = sys.argv[1]
ab = collections.defaultdict(list)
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
        if 'sc' in med:
            ab[name].append(med['sc'] / med['main'])
        if 'main2' in med:
            aa[name].append(med['main2'] / med['main'])


def rng(v):
    return '%.3f to %.3f' % (min(v), max(v)) if v else '-'


def med(v):
    return st.median(v) if v else float('nan')


order = ['pop_073', 'pop_054', 'pop_010', 'pop_021', 'pop_086', 'pop_017', 'rand_t8_x5_m20_s1', 'rand_t10_x5_m20_s1', 'masses4_N3', 'masses5_N3', 'masses4_N4']
print('| problem | main solve (ms) | sc/main median | sc/main range (n) | A/A median | A/A range (n) | sc inside A/A range |')
print('|---|--:|--:|---|--:|---|---|')
for n in order:
    a, b = ab.get(n, []), aa.get(n, [])
    inside = bool(b) and bool(a) and min(b) <= med(a) <= max(b)
    print('| %s | %.2f | %.3f | %s (%d) | %.3f | %s (%d) | %s |' % (n, 1000 * med(solo[n]), med(a), rng(a), len(a), med(b), rng(b), len(b), 'yes' if inside else 'NO'))
alla = [med(ab[n]) for n in order if ab.get(n)]
allb = [med(aa[n]) for n in order if aa.get(n)]
gm = lambda v: math.exp(sum(math.log(x) for x in v) / len(v)) if v else float('nan')
print()
print('median over the 11 problems: sc/main %.4f (geometric mean %.4f), A/A %.4f (geometric mean %.4f)' % (med(alla), gm(alla), med(allb), gm(allb)))
print('nodes:', {n: sorted(nodes[n]) for n in order})
print('load at start (median):', {n: med(loads[n]) for n in order})
