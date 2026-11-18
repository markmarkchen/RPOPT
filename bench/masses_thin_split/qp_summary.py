#!/usr/bin/env python3
"""Classify the sets of thin_check mode c (check.sbatch). usage: qp_summary.py <raw dir> <match.json>
Classes (as bench/results/mplcp_thin_check.md): no_law (optimal_control_law of the set fails here: Schur complement singular at the default tolerance, so no region by this route),
empty (law exists, builder radius <= 1e-12 or the strict signed radius <= 0), covered (centre lies inside a region of the checked solution, tolerance 1e-9),
genuine (uncovered and the QP at the centre has this active set or the same x within 1e-6), false_pos (uncovered, QP does not confirm)."""
import json, sys, glob, os, collections
RAW, MATCH = sys.argv[1], sys.argv[2]
PROBS = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]


def cls(v):
    if not v.get("law"):
        return "no_law"
    r = v.get("radius_signed")
    if r is None or r <= 1e-12:
        return "empty"
    qp = v.get("qp", {}).get("verdict")
    cov = v.get("covered_mplcp_loose", 0) > 0
    if qp == "agree" and not cov:
        return "genuine"
    if qp == "agree":
        return "covered_qp_agree"
    return "covered_qp_other" if cov else "false_pos"


out = {}
for p in PROBS:
    for name in ("only_mplcp", "only_comb", "common"):
        f = f"{RAW}/qp/{p}.{name}.jsonl"
        rows = [json.loads(l) for l in open(f) if l.strip()]
        c = collections.Counter(cls(v) for v in rows)
        qa = sum(1 for v in rows if v.get("qp", {}).get("verdict") == "agree")
        cov = sum(1 for v in rows if v.get("covered_mplcp_loose", 0) > 0)
        rad = [v["radius_signed"] for v in rows if v.get("radius_signed") is not None]
        out.setdefault(p, {})[name] = {"n": len(rows), "classes": dict(c), "qp_agree": qa, "covered": cov, "law": sum(1 for v in rows if v.get("law")),
                                       "radius_min": min(rad, default=None), "radius_max": max(rad, default=None)}
        print(p, name, out[p][name])
json.dump(out, open(f"{RAW}/qp_summary.json", "w"), indent=1)
