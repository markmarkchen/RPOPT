import glob, json, os, collections, statistics as st
d = collections.defaultdict(lambda: collections.defaultdict(list))
for f in glob.glob('bench/results/mplcp_sat_fast_on_raw/hw/*.txt'):
    n = os.path.basename(f).split('.')[0]
    for l in open(f):
        p = l.rstrip('\n').split('\t')
        if p[0] in ('main', 'main2', 'br'):
            j = json.loads(p[1])
            d[n][p[0]].append((j['A']['instructions'] / j['reps'], j['A']['cycles'] / j['reps']))
for n, v in sorted(d.items()):
    im = st.median(x[0] for x in v['main']); ib = st.median(x[0] for x in v['br']); i2 = st.median(x[0] for x in v['main2'])
    cm = st.median(x[1] for x in v['main']); cb = st.median(x[1] for x in v['br'])
    print(n, "tasks", len(v['br']), "instr/solve main %.0f main2 %.0f br %.0f ratio %.4f (A/A %.4f) cycles ratio %.4f" % (im, i2, ib, ib / im, i2 / im, cb / cm))
