#!/usr/bin/env python3
# mk_time.py <out dir> (run from ppopt_rs/): writes bench/presolve_default2/m_time.txt and names20.txt.
#   60 programs with removals (bench/presolve_default/names60.txt) plus 20 without removals and an mplcp solve under 1 s (every k-th by name).
#   lines "<problem> <alt> <reps|auto> <entries> <path>", entries m:1 (default), m:1#2 (A/A), m:0 (off).
#   solve time over 5 s: three alternations of one pair per task (A/A pair and on/off pair), 2 solves each; otherwise five alternations of all three entries.
import re, sys
D = sys.argv[1]
b = 'bench/presolve_default/'
det = dict(l.split() for l in open(b + 'manifest_det.txt'))
n60 = [l.strip() for l in open(b + 'names60.txt')]
import os
def solve_s(n):
    if not os.path.exists(f'{D}/hash/mplcp_N1/{n}.out'): return 99.0
    m = re.search(r'solve_s ([\d.]+)', open(f'{D}/hash/mplcp_N1/{n}.out').read())
    return float(m.group(1))
rest = sorted(n for n in det if n not in set(n60) and solve_s(n) < 1.0)
k = max(1, len(rest) // 20)
n20 = rest[::k][:20]
open('bench/presolve_default2/names20.txt', 'w').write('\n'.join(n20) + '\n')
out = []
for n in n60 + n20:
    p = det[n]
    if solve_s(n) > 5.0:
        for al in range(3):
            for pair in ('m:1,m:1#2', 'm:1,m:0'):
                out.append(f'{n} {al} 2 {pair} {p}')
    else:
        for al in range(5):
            out.append(f'{n} {al} auto m:1,m:1#2,m:0 {p}')
open('bench/presolve_default2/m_time.txt', 'w').write('\n'.join(out) + '\n')
print(len(n20), len(out))
