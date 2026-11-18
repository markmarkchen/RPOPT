#!/usr/bin/env python3
"""mk_classify.py: manifest (stdout) of the (program, variant, setting) cases whose sorted sets differ from main in the gate (settings 1 and 3)."""
HASH = "/home/hsuhsing/rpopt/mplcp-build-speed/base/ppopt_rs/bench/problems_large/%s.json"
WS = "/home/hsuhsing/rpopt/walk-fix/probs/%s.json"
cases = {
    1: [("masses3_N7", "base"), ("masses4_N5", "base"), ("masses4_N3", "theta:1e3"), ("masses5_N3", "theta:1e3")],
    3: [("masses3_N6", "base"), ("masses3_N7", "base"), ("masses4_N5", "base"), ("masses3_N6", "budget1"), ("masses3_N6", "row:0.1:1e-6"),
        ("masses3_N6", "row:0.1:1e6"), ("masses3_N6", "row:0.7:1e-6"), ("masses3_N6", "theta:1e3"), ("masses4_N3", "theta:1e3"), ("masses5_N3", "theta:1e3")],
}
for s, lst in cases.items():
    for i, (n, v) in enumerate(lst):
        hash_kind = (n, v) in [("masses3_N7", "base"), ("masses4_N5", "base")] or (s == 3 and (n, v) == ("masses3_N6", "base") and i == 0)
        path = (HASH if hash_kind else WS) % n
        print(path, v, s, "s%d.%s.%s" % (s, n, v.replace(":", "_")))
