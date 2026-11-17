import sys, glob, os, statistics as st, collections, math
# usage: an_time2.py <out_time2 dir>   paired in-process timing (sc_time) of sc (search-cut) against main, with the A/A pair main2/main
D = sys.argv[1]
ab = collections.defaultdict(list)
aa = collections.defaultdict(list)
solo = collections.defaultdict(list)
nodes = collections.defaultdict(set)
loads = collections.defaultdict(list)
for f in sorted(glob.glob(D + '/*.time')):
    name, alt, _ = os.path.basename(f).rsplit('.', 2)
    med = {}
    for l in open(f):
        p = l.split()
        if p[0] == 'node':
            nodes[name].add(p[1])
            loads[name].append(float(p[3]))
        elif len(p) == 3:
            med[p[0]] = float(p[1])
    if len(med) == 3:
        solo[name].append(med['main'])
        ab[name].append(med['sc'] / med['main'])
        aa[name].append(med['main2'] / med['main'])


def rng(v):
    return '%.3f to %.3f' % (min(v), max(v)) if v else '-'


def med(v):
    return st.median(v) if v else float('nan')


order = ['pop_073', 'pop_054', 'pop_010', 'pop_021', 'pop_017', 'pop_086', 'rand_t8_x5_m20_s1', 'rand_t10_x5_m20_s1', 'masses4_N3']
print('| problem | main solve (ms) | sc/main median | sc/main range (n) | A/A median | A/A range (n) | sc inside A/A range |')
print('|---|--:|--:|---|--:|---|---|')
for n in order:
    a, b = ab.get(n, []), aa.get(n, [])
    inside = bool(b) and bool(a) and min(b) <= med(a) <= max(b)
    print('| %s | %.2f | %.3f | %s (%d) | %.3f | %s (%d) | %s |' % (n, med(solo[n]), med(a), rng(a), len(a), med(b), rng(b), len(b), 'yes' if inside else 'NO'))
alla = [med(ab[n]) for n in order if ab.get(n)]
allb = [med(aa[n]) for n in order if aa.get(n)]
gm = lambda v: math.exp(sum(math.log(x) for x in v) / len(v)) if v else float('nan')
print()
print('median over the %d problems: sc/main %.4f (geometric mean %.4f), A/A %.4f (geometric mean %.4f)' % (len(alla), med(alla), gm(alla), med(allb), gm(allb)))
print('nodes:', {n: sorted(nodes[n]) for n in order})
print('load at start (median):', {n: round(med(loads[n]), 1) for n in order})
