#!/usr/bin/env python3
"""Match the built region sets of mplcp and combinatorial (region logs of the same code) and write the set files for thin_check mode c.
usage: sets.py <raw dir> <out dir>   -> <out>/<p>.only_mplcp.txt, .only_comb.txt, .common.txt (40 common sets: 20 thin, 20 other, spread over the radius range), match.json"""
import gzip, json, os, sys
sys.argv = [sys.argv[0], sys.argv[1], "x", sys.argv[2]]
RAW, OUT = sys.argv[1], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
PROBS = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]


def rd(p, s):
    ok = {}
    for line in gzip.open(f"{RAW}/log/{p}.{s}.log.gz", "rt"):
        t = line.rstrip("\n").split("\t")
        if s == "mplcp" and t[0] == "B":
            ok[t[1]] = float(t[5])
        elif s == "combinatorial" and t[0] == "K":
            ok[t[2]] = float(t[5])
    return ok


summ = {}
for p in PROBS:
    m, c = rd(p, "mplcp"), rd(p, "combinatorial")
    om = sorted(set(m) - set(c), key=lambda s: m[s])
    oc = sorted(set(c) - set(m), key=lambda s: c[s])
    both = sorted(set(m) & set(c), key=lambda s: m[s])
    thin = [s for s in both if m[s] < 1e-6]
    oth = [s for s in both if m[s] >= 1e-6]
    pick = lambda L, k: [L[i * len(L) // k] for i in range(k)] if len(L) > k else L
    w = lambda name, L: open(f"{OUT}/{p}.{name}.txt", "w").write("".join(s.replace(",", " ") + "\n" for s in L))
    w("only_mplcp", om)
    w("only_comb", oc)
    w("common", pick(thin, 20) + pick(oth, 20))
    summ[p] = {"mplcp": len(m), "comb": len(c), "both": len(both), "only_mplcp": len(om), "only_comb": len(oc),
               "only_mplcp_thin": sum(1 for s in om if m[s] < 1e-6), "only_comb_thin": sum(1 for s in oc if c[s] < 1e-6),
               "only_mplcp_radius": [min((m[s] for s in om), default=None), max((m[s] for s in om), default=None)],
               "only_comb_radius": [min((c[s] for s in oc), default=None), max((c[s] for s in oc), default=None)],
               "radius_ratio_median_common": sorted(c[s] / m[s] for s in both if m[s] > 0)[len(both) // 2]}
    print(p, summ[p])
json.dump(summ, open(f"{OUT}/match.json", "w"), indent=1)
