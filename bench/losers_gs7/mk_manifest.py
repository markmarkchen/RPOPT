#!/usr/bin/env python3
"""Writes man_hw.txt (problem alt extra), man_cg.txt (problem algorithm n_solves) and man_alloc.txt (problem algorithm)."""
import os
d = os.path.dirname(os.path.abspath(__file__))
n = {"pop_014": 20, "pop_009": 20, "pop_059": 20, "pop_010": 8, "pop_021": 2}
x = {"pop_059", "pop_021", "pop_010"}  # combinatorial_graph is a competitor there
c, a, h = open(f"{d}/man_cg.txt", "w"), open(f"{d}/man_alloc.txt", "w"), open(f"{d}/man_hw.txt", "w")
for p in n:
    for alt in (1, 2, 3):
        h.write(f"{p} {alt} {'combinatorial_graph' if p in x else '-'}\n")
    for g in ["mplcp", "parametric_daqp"] + (["combinatorial_graph"] if p in x else []):
        c.write(f"{p} {g} {n[p]}\n")
        a.write(f"{p} {g}\n")
