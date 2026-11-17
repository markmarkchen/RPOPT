#!/usr/bin/env python3
# mktime.py (run from ppopt_rs/): writes bench/presolve_default/time_task.py (time_task2.py of dep_rows for the pd tree and with load_ms / presolve_ms) and manifest_time.txt
# for the 60 problems with certified rows: m = mplcp, entries "<alg letter>:<dep 0|1>[#tag]"; w = best other solver of the goal-status tables (all five others for the problems
# without a table entry), d and g always; problems with mplcp > 5 s: three alternations of pairs, one solve each.
import sys
b = 'bench/'
s = open(b + 'dep_rows/time_task2.py').read()
s = s.replace('H = os.path.expanduser("~/rpopt/dd")', 'H = os.path.expanduser("~/rpopt/pd")')
s = s.replace('"alg_time_" + os.environ.get("BSUF", "f")', '"alg_time_" + os.environ.get("BSUF", "pd")')
s = s.replace('return {"ms": float(out[3]), "regions": int(out[2]), "dep": dr[0][:60] if dr else None}',
              'return {"ms": float(out[3]), "regions": int(out[2]), "load_ms": float(out[5]), "presolve_ms": float(out[7]), "dep": dr[0][:60] if dr else None}')
s = s.replace('os.environ.get("OUT2", "out2")', 'os.environ.get("OUT2", "out_time")')
open(b + 'presolve_default/time_task.py', 'w').write(s)
sys.path.insert(0, b + 'dep_rows')
import standing_src as S
names = [l.strip() for l in open(b + 'presolve_default/names60.txt')]
L2 = {"parametric_daqp": "d", "graph": "g", "combinatorial": "c", "combinatorial_graph": "h", "geometric": "e", "graph_exp": "g"}
det = dict(l.split() for l in open(b + 'presolve_default/manifest_det.txt'))
out = []
for n in names:
    p = det[n]
    if n in S.out:
        w = L2[S.out[n][2]]
        tm = S.out[n][1]
        ents = ['m:1', 'm:1#2', 'm:0', f'{w}:1'] + [x for x in ('d:1', 'g:1') if x[0] != w]
        if tm > 5000:
            for al in range(3):
                for x, y in [("m:1", "m:1#2"), ("m:1", "m:0"), ("m:1", f"{w}:1")]:
                    out.append(f"{n} {al} 1 {x},{y} {p}")
            continue
    else:
        ents = ['m:1', 'm:1#2', 'm:0', 'g:1', 'd:1', 'c:1', 'h:1', 'e:1']
    for al in range(5):
        out.append(f"{n} {al} auto {','.join(ents)} {p}")
open(b + 'presolve_default/manifest_time.txt', 'w').write('\n'.join(out) + '\n')
print(len(out))
