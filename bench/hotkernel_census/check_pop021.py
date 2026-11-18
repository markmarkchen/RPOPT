#!/usr/bin/env python3
"""check_pop021.py <red/pop_021.json.gz>: box_chain_cut (physical function, optimise etc. inlined) split by boxlp.rs line range.
An instruction is charged to the boxlp.rs line that contains it: its innermost rpopt frame when that is in boxlp.rs, else the caller frame
(next rpopt frame outward) when that is in boxlp.rs. So inlined library and linalg code counts against the source loop that called it.
Compare with mplcp_chain_colmajor.md (before column-major: 227.9 M self, 85.6 M on boxlp.rs lines and 142.3 M on inlined library lines)."""
import gzip, json, re, sys
from collections import defaultdict
d = json.load(gzip.open(sys.argv[1], "rt"))
fs = {f: v for f, v in d["fnself"].items() if "box_chain_cut" in f}
print("box_chain_cut self per solve (function level): %.1f M of %.1f M (%.1f%%)" % (sum(fs.values()) / 1e6, d["total_ir"] / 1e6, 100 * sum(fs.values()) / d["total_ir"]))
own = defaultdict(float); lib = defaultdict(float); other = 0.0
for k in d["keys"]:
    if not any("box_chain_cut" in s for s in k["sym"]):
        continue
    share = sum(v for s, v in k["sym"].items() if "box_chain_cut" in s)   # part of this key's Ir that sits in box_chain_cut
    if k["file"] == "src/boxlp.rs":
        line = k["line"]
        frac = share / k["ir"] if k["ir"] else 0
        lb = k["lib"] * frac
        own[line] += share - lb; lib[line] += lb
    else:
        m = re.match(r"src/boxlp\.rs:(\d+)", k["caller"] or "")
        if m:
            lib[int(m.group(1))] += share
        else:
            other += share
RANGES = [("fill_r, setup, certify", 0, 790), ("ratio test (cand pass + tests)", 790, 830), ("slacks, column li, cv", 830, 846),
          ("rank-one update of R", 846, 863), ("W and y", 863, 885), ("after the pivot", 885, 5000)]
print("total on boxlp.rs lines: own %.1f M, library/inlined-callee code %.1f M; not charged to a boxlp.rs line %.1f M" % (sum(own.values()) / 1e6, sum(lib.values()) / 1e6, other / 1e6))
for name, lo, hi in RANGES:
    o = sum(v for l, v in own.items() if lo <= l < hi); b = sum(v for l, v in lib.items() if lo <= l < hi)
    print("%-34s own %6.1f M + library %6.1f M = %6.1f M" % (name, o / 1e6, b / 1e6, (o + b) / 1e6))
