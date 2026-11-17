#!/usr/bin/env python3
# standing_src.py : per problem the goal-status mplcp time, the best complete-partition solver (ratio (2)) and its time, from mplcp_goal_status_5.md
# (target set, re-timed) and mplcp_goal_status_4.md (others). Prints "problem source mplcp_ms winner winner_ms ratio".
import re, sys
R = "bench/results/"
out = {}
ALG = {"parametric_daqp", "graph", "combinatorial", "combinatorial_graph", "geometric", "graph_exp"}
for l in open(R + "mplcp_goal_status_4.md"):
    c = [x.strip() for x in l.split("|")[1:-1]]
    if len(c) >= 8 and re.match(r"^\d+$", c[0]) and c[5] in ALG and re.match(r"^[\d.]+$", c[6]) and re.match(r"^[\d.]+$", c[3]):
        out[c[1]] = ("gs4", float(c[3]), c[5], float(c[6]), float(c[7]))
for l in open(R + "mplcp_goal_status_5.md"):
    c = [x.strip() for x in l.split("|")[1:-1]]
    if len(c) >= 7 and re.match(r"^\d+$", c[0]) and re.match(r"^[\d.]+ \w+$", c[5]):
        ms, w = c[5].split()
        out[c[1]] = ("gs5", float(c[3]), w, float(ms), float(c[6]))
if __name__ == "__main__":
    for k, v in sorted(out.items()):
        print(k, *v)
