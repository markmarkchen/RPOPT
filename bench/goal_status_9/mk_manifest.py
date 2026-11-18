#!/usr/bin/env python3
"""mk_manifest.py <gs8 man_short.txt> <gs8 man_long.txt>: writes man_short.txt and man_long.txt of goal status 9 (same 80 problems and
competitor labels as goal status 8). Short (mplcp at or below 5 s): one task per (problem, alternation) running mplcp (new), mplcp#2 (A/A),
mplcp@old (099a51eb) and the competitors once each in shuffled order; 7 alternations (reps 7, 51, 301) or 5 (reps 3, 1 to 5 s).
Long (above 5 s): one task per (problem, alternation, pair), 5 alternations, 2 timed solves; pairs: mplcp with mplcp#2, mplcp@old and each competitor.
Line: name dir reps alt labels."""
import sys, collections
S, L = [], []
seen = collections.OrderedDict()
for ln in open(sys.argv[1]):
    n, d, reps, alt, labs = ln.split()
    seen.setdefault((n, d, reps), set()).update(labs.split(","))
for (n, d, reps), labs in seen.items():
    comp = sorted(labs - {"mplcp", "mplcp#2"})
    nalt = 5 if reps == "3" else 7
    for a in range(nalt):
        S.append(f"{n} {d} {reps} {a} mplcp,mplcp#2,mplcp@old," + ",".join(comp))
lg = collections.OrderedDict()
for ln in open(sys.argv[2]):
    n, d, reps, alt, labs = ln.split()
    a, b = labs.split(",")
    lg.setdefault((n, d), [])
    if b != "mplcp#2":
        lg[(n, d)].append(b)
for (n, d), comp in lg.items():
    comp = sorted(set(comp))
    for a in range(5):
        for lab in ["mplcp#2", "mplcp@old"] + comp:
            L.append(f"{n} {d} 2 {a} mplcp,{lab}")
open("man_short.txt", "w").write("\n".join(S) + "\n")
open("man_long.txt", "w").write("\n".join(L) + "\n")
print(len(seen), "short problems,", len(lg), "long problems;", len(S), "short tasks;", len(L), "long tasks")
