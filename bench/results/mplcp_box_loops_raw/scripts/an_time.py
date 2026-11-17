import glob, os, sys, statistics as st, collections
d = sys.argv[1]
res = collections.defaultdict(dict)  # problem -> alt -> {tag: [solve_s]}
nodes = collections.defaultdict(dict)
for f in glob.glob(os.path.join(d, '*.time')):
    b = os.path.basename(f)[:-5]
    name, alt = b.rsplit('.', 1)
    t = collections.defaultdict(list)
    for l in open(f):
        p = l.split()
        if p and p[0] == 'node':
            nodes[name][alt] = ' '.join(p[1:])
        elif len(p) == 3 and p[2].replace('.', '').isdigit():
            t[p[0]].append(float(p[2]))
    res[name][alt] = t
print('| problem | tasks | main0 solve_s (median of means) | fin/main0 median | range | A/A (main0b/main0) median | A/A range |')
print('|:--|--:|--:|--:|:--|--:|:--|')
for name in sorted(res):
    ab, aa, base = [], [], []
    for alt, t in res[name].items():
        if not (t.get('main0') and t.get('fin') and t.get('main0b')):
            continue
        m = st.mean(t['main0'])
        ab.append(st.mean(t['fin']) / m)
        aa.append(st.mean(t['main0b']) / m)
        base.append(m)
    if not ab:
        continue
    print(f'| {name} | {len(ab)} | {st.median(base):.4f} | {st.median(ab):.3f} | {min(ab):.3f} to {max(ab):.3f} | {st.median(aa):.3f} | {min(aa):.3f} to {max(aa):.3f} |')
