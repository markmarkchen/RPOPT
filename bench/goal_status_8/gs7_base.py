#!/usr/bin/env python3
"""gs7_base.py <gs7 time_out> <gs6 time_out> <results dir> <out csv>: runs goal_status_7.py silently and dumps the goal-status-7
standing of all 111 problems: problem,params,ratio2,best2,source (gs7 = re-timed there, gs6/gs4 = carried), tasks, aa, ms, and
per-task mplcp/best-other ratios joined with ';' (gs7 raw data)."""
import sys, io, runpy, contextlib, os
t7, t6, resd, out = sys.argv[1:5]
here = os.path.dirname(os.path.abspath(__file__))
sys.argv = ["goal_status_7.py", t7, t6, resd]
with contextlib.redirect_stdout(io.StringIO()):
    g = runpy.run_path(os.path.join(here, "..", "goal_status_7.py"))
C, N, R, G6, SRC = g["C"], g["N"], g["R"], g["G6"], g["SRC"]
with open(out, "w") as f:
    f.write("problem,params,ratio2,best2,source,tasks,aa,ms,task_ratios\n")
    for p in sorted(C):
        if p in N:
            b = N[p]["b2"]
            tr = [r["times"]["mplcp"] / r["times"][b] for r in R[p] if b in r["times"]]
            f.write(f"{p},{C[p]['par']},{C[p]['r2']:.4f},{b},gs7,{N[p]['n']},{N[p]['aa']:.4f},{N[p]['ms']:.4f}," + ";".join(f"{x:.4f}" for x in tr) + "\n")
        else:
            f.write(f"{p},{C[p]['par']},{C[p]['r2']:.4f},{C[p]['best']},{SRC[p].lower()},0,nan,nan,\n")
