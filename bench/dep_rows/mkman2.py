#!/usr/bin/env python3
# mkman2.py : writes manifest_sweep.txt (run from ppopt_rs/): lines "<problem> <alt> <reps> <entries> <path>" for the 68 problems with implied rows.
import re, subprocess
import standing_src as S
L2 = {"parametric_daqp": "d", "graph": "g", "combinatorial": "c", "combinatorial_graph": "h", "geometric": "e"}
paths = {l.split()[0]: l.split()[1] for l in open("bench/dep_rows/manifest_det.txt")}
names = [l.split()[0] for l in open("bench/results/mplcp_dep_rows_raw/det_1e-8.txt") if int(l.split()[6]) > 0]
out = []
for n in sorted(names):
    p = paths[n]
    if n in S.out:
        src, tm, w, tw, _ = S.out[n]
        a = L2[w]
        if tm > 5000:
            pairs = [("m:0", "m:0#2"), ("m:0", "m:1"), (f"{a}:0", f"{a}:1"), ("m:0", f"{a}:0"), ("m:1", f"{a}:1"), ("m:1", f"{a}:0")]
            for al in range(3):
                for x, y in pairs:
                    out.append(f"{n} {al} 1 {x},{y} {p}")
        else:
            for al in range(5):
                out.append(f"{n} {al} auto m:0,m:0#2,m:1,{a}:0,{a}:1 {p}")
    elif n == "pop_045":
        for al in range(5):
            out.append(f"{n} {al} auto m:0,m:0#2,m:1,g:0,g:1,d:0,d:1 {p}")
    else:
        for al in range(5):
            out.append(f"{n} {al} auto m:0,m:0#2,m:1 {p}")
open("bench/dep_rows/manifest_sweep.txt", "w").write("\n".join(out) + "\n")
print(len(out))
