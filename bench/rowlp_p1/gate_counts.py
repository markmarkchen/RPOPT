#!/usr/bin/env python3
"""gate_counts.py <out/gate>: per kind and setting the per-row LP counters of the branch runs (stderr line "rowlp counts [row LPs, reduced LPs, rows given,
rows of the full set, verify comparisons, differing verdicts (both decided), differing verdicts (an undecided side), 0]), summed over the tasks, and the
tasks with a decided disagreement."""
import collections, glob, os, re, sys
d = sys.argv[1]
for kind in ("hash", "ws"):
    for g in sorted(glob.glob(f"{d}/{kind}_*")):
        lab = os.path.basename(g)[len(kind) + 1:]
        if lab == "main":
            continue
        tot = [0] * 8
        n = 0
        bad = []
        und = []
        for e in sorted(glob.glob(g + "/*.err")):
            for m in re.finditer(r"rowlp counts \[([0-9, ]+)\]", open(e).read()):
                v = [int(x) for x in m.group(1).split(",")]
                tot = [a + b for a, b in zip(tot, v)]
                n += 1
                if v[5]:
                    bad.append(os.path.basename(e)[:-4])
                if v[6]:
                    und.append((os.path.basename(e)[:-4], v[6]))
        print(f"{kind} ROWLP={lab}: {n} runs, row LPs {tot[0]}, on a reduced set {tot[1]}, rows given {tot[2]} of {tot[3]} ({tot[2] / max(tot[3], 1):.3f}), verify comparisons {tot[4]}, "
              f"differing verdicts: both decided {tot[5]}, undecided side {tot[6]}; tasks with a decided disagreement {bad}; tasks with an undecided-side disagreement {len(und)}: {und[:12]}")
