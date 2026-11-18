#!/usr/bin/env python3
"""Classify the sets of thin_check mode d (check2.sbatch): regions of one solver that the other does not return. usage: qp2_summary.py <raw dir>
For each missing region (a region of solver A whose active set is not in B's solution) from A's own region: radius, QP at the Chebyshev centre of the region,
coverage of the centre by B's regions.
  genuine   : QP at the centre has the region's active set (or the same x within 1e-6) and no region of B contains the centre: a real region B lacks
  covered   : a region of B contains the centre (tolerance 1e-9): B covers the point with another active set, so the region is a duplicate or a sliver inside B's cover
  unconfirmed: uncovered and the QP does not confirm (other active set, none, or no centre)"""
import json, sys, collections
RAW = sys.argv[1]
PROBS = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]


def cls(v):
    if v["n_regions_a"] == 0:
        return "not_in_A"
    if v.get("radius") is None:
        return "unconfirmed"
    cov = v.get("covered_b_loose", 0) > 0
    agree = v.get("qp", {}).get("verdict") == "agree"
    if cov:
        return "covered_qp_agree" if agree else "covered"
    return "genuine" if agree else "unconfirmed"


out = {}
for p in PROBS:
    for name in ("only_mplcp", "only_comb"):
        rows = [json.loads(l) for l in open(f"{RAW}/qp2/{p}.{name}.jsonl") if l.strip()]
        c = collections.Counter(cls(v) for v in rows)
        thin = [v for v in rows if v.get("radius") is not None and v["radius"] < 1e-6]
        qa = sum(1 for v in rows if v.get("qp", {}).get("verdict") == "agree")
        rad = [v["radius"] for v in rows if v.get("radius") is not None]
        unc = [v for v in rows if cls(v) == "unconfirmed"]
        out.setdefault(p, {})[name] = {"n": len(rows), "classes": dict(c), "qp_agree": qa, "thin": len(thin), "radius_min": min(rad, default=None), "radius_max": max(rad, default=None),
                                       "unconfirmed_qp": dict(collections.Counter(v.get("qp", {}).get("verdict", "no_qp") for v in unc))}
        print(p, name, out[p][name])
json.dump(out, open(f"{RAW}/qp2_summary.json", "w"), indent=1)
