"""Per-problem ratios of the ss_cpi runs of bench/sat_fast/cpi.sbatch. usage: python3 cpi_ratio.py <dir with <problem>.dep<d>.<alt>.txt>
Per task (one alternation): on/off = slot1 / mean(slot0, slot2) for time, cycles and instructions; A/A = slot0 / slot2. Median over the tasks."""
import collections
import glob
import re
import statistics as st
import sys

d = sys.argv[1]
tasks = collections.defaultdict(dict)
for f in glob.glob(d + '/*.txt'):
    b = f.split('/')[-1].split('.')
    key = (b[0], b[1])
    for l in open(f):
        m = re.match(r'(\S+) slot(\d) (\S+) ms (\S+) cycles (\S+) instr (\S+) cpi (\S+)', l)
        if m:
            tasks[key].setdefault(int(b[2]), {})[int(m.group(2))] = (float(m.group(4)), float(m.group(5)), float(m.group(6)))
print('problem dep | time on/off median (per-task values) | cycles | instr | A/A time median (range) | tasks')
for key in sorted(tasks):
    ts = tasks[key]
    r = [[], [], []]
    aa = []
    for alt, t in ts.items():
        for i in range(3):
            r[i].append(t[1][i] / ((t[0][i] + t[2][i]) / 2))
        aa.append(t[0][0] / t[2][0])
    print(key[0], key[1], '| %.3f (%s) | %.3f | %.3f | %.3f (%.3f-%.3f) | %d' % (st.median(r[0]), ' '.join('%.3f' % x for x in sorted(r[0])), st.median(r[1]), st.median(r[2]), st.median(aa), min(aa), max(aa), len(ts)))
