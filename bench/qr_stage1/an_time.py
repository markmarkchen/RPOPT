import sys, glob, os, statistics as st, collections, math
D = sys.argv[1]
ab = collections.defaultdict(list)
aa = collections.defaultdict(list)
nodes = collections.defaultdict(set)
loads = collections.defaultdict(list)
solo = collections.defaultdict(list)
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
    if 'q1' in med and 'main' in med:
        ab[name].append(med['q1'] / med['main'])
    if 'main2' in med and 'main' in med:
        aa[name].append(med['main2'] / med['main'])
    if 'main' in med:
        solo[name].append(med['main'])
rows = []
for n in sorted(set(ab) | set(aa)):
    a, b = ab.get(n, []), aa.get(n, [])
    rows.append((n, st.median(solo[n]) if solo.get(n) else float('nan'), len(a), st.median(a) if a else float('nan'), min(a) if a else float('nan'), max(a) if a else float('nan'),
                 len(b), st.median(b) if b else float('nan'), min(b) if b else float('nan'), max(b) if b else float('nan')))
print('| problem | main solve (s) | alts A/B | A/B median | A/B range | alts A/A | A/A median | A/A range | A/B median inside A/A range |')
print('|---|---|---|---|---|---|---|---|---|')
out = 0
for r in rows:
    inside = (r[7] == r[7]) and (r[8] <= r[3] <= r[9])
    if not inside:
        out += 1
    print('| %s | %.2f | %d | %.3f | %.3f to %.3f | %d | %.3f | %.3f to %.3f | %s |' % (r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], 'yes' if inside else 'NO'))
med_ab = st.median([r[3] for r in rows if r[3] == r[3]])
med_aa = st.median([r[7] for r in rows if r[7] == r[7]])
gm = math.exp(sum(math.log(r[3]) for r in rows if r[3] == r[3]) / max(1, len([r for r in rows if r[3] == r[3]])))
print()
print('median over problems: A/B %.4f, A/A %.4f; geometric mean A/B %.4f; problems with A/B median outside A/A range: %d of %d' % (med_ab, med_aa, gm, out, len(rows)))
for n in sorted(nodes):
    print('nodes', n, sorted(nodes[n]), 'load1 median %.1f' % st.median(loads[n]))
