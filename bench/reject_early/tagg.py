import glob, os, sys, statistics, collections
d = sys.argv[1]
ab = collections.defaultdict(list)
aa = collections.defaultdict(list)
nodes = collections.defaultdict(set)
for f in glob.glob(d + '/*.time'):
    name, alt, mode = os.path.basename(f)[:-5].split('.')
    L = open(f).read().split('\n')
    nodes[name].add(L[0].split()[1])
    v = {}
    for l in L[1:]:
        if l.strip():
            k, s = l.split()
            v[k] = float(s)
    if v.get('old', 0) > 0 and 'new' in v:
        ab[name].append(v['new'] / v['old'])
    if v.get('old', 0) > 0 and 'old2' in v:
        aa[name].append(v['old2'] / v['old'])
print('| problem | n AB | median new/old | min..max | n AA | median old2/old | min..max | old s (last) |')
print('|---|---:|---:|---|---:|---:|---|---:|')
allab = []
allaa = []
for n in sorted(ab):
    a = ab[n]
    b = aa.get(n, [])
    allab.append(statistics.median(a))
    if b:
        allaa.append(statistics.median(b))
    print('| %s | %d | %.3f | %.3f..%.3f | %d | %s | %s | |' % (n, len(a), statistics.median(a), min(a), max(a), len(b),
          '%.3f' % statistics.median(b) if b else '-', '%.3f..%.3f' % (min(b), max(b)) if b else '-'))
print('\nmedian of per-problem medians: new/old %.3f, A/A %.3f' % (statistics.median(allab), statistics.median(allaa) if allaa else float('nan')))
