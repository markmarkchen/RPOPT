"""Per-task ratios of the ss_cpi runs. usage: python3 sscpi.py <dir with <problem>.<alt>.txt>
The ratio of a problem is the median over its tasks of (mean of the two mplcp slots) / competitor; A/A is slot 0 / slot 2 per task."""
import glob, re, sys, statistics as st, collections
d = sys.argv[1]
tasks = collections.defaultdict(dict)
for f in glob.glob(d + '/*.txt'):
    p = f.split('/')[-1].split('.')[0]
    alt = f.split('/')[-1].split('.')[1]
    for l in open(f):
        m = re.match(r'(\S+) slot(\d) (\S+) ms (\S+) cycles (\S+) instr (\S+) cpi (\S+)', l)
        if m:
            tasks[(p, alt)][int(m.group(2))] = (float(m.group(4)), float(m.group(5)), float(m.group(6)))
for p in ['pop_059', 'pop_014', 'pop_009', 'pop_021']:
    for name, s in [('parametric_daqp', 1), ('combinatorial_graph', 3)]:
        r = [[], [], []]
        aa = []
        for (q, alt), t in tasks.items():
            if q != p:
                continue
            for i in range(3):
                r[i].append((t[0][i] + t[2][i]) / 2 / t[s][i])
            aa.append(t[0][0] / t[2][0])
        print(p, 'mplcp/' + name, 'time %.3f (tasks %s) cycles %.3f instr %.3f' % (st.median(r[0]), ' '.join('%.3f' % x for x in sorted(r[0])), st.median(r[1]), st.median(r[2])), 'A/A median %.3f range %.3f-%.3f' % (st.median(aa), min(aa), max(aa)))
