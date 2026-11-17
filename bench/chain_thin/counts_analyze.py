#!/usr/bin/env python3
"""counts_analyze.py <raw dir with out/counts/*.txt>: per-build counters of the thin buckets (radius below 1e-6, and 1e-6..1e-4) by problem and MPLCP_CHAIN_THIN setting."""
import json, sys, glob, os

RAW = sys.argv[1]
PROBS = ["masses5_N3", "masses4_N4", "masses4_N3"]
BK = ["<1e-6", "1e-6..1e-4"]
EXITS = ["fb_gap", "fb_reb_inf", "fb_reb_sing", "fb_slack", "fb_noblock", "fb_sing", "fb_guard"]


def load(path):
    return json.loads(open(path).read().strip().split("\n")[-1])


def buckets(j):
    p = j["prof"]
    stride, nsub = p["bk_stride"], len(p["sub_names"])
    cn = p["c_names"]
    out = []
    for b in range(len(p["bk"]) // stride):
        v = p["bk"][b * stride:(b + 1) * stride]
        out.append({"n": v[0], "cyc": v[1], "cnt": {c: v[3 + 3 * nsub + i] for i, c in enumerate(cn)}})
    return out


def main():
    print("| problem | bucket | bits | builds | engine LPs/build | fallbacks/build | by exit (gap, reb_inf) | failed starts/build (engine, start vertex) | starts repaired/build | gap accepted/build | regions |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for prob in PROBS:
        files = sorted(glob.glob(f"{RAW}/{prob}.b*.txt"), key=lambda s: int(s.rsplit(".b", 1)[1][:-4]))
        for fn in files:
            bits = int(fn.rsplit(".b", 1)[1][:-4])
            j = load(fn)
            bk = buckets(j)
            for bi, bn in enumerate(BK):
                b = bk[bi]
                n = b["n"]
                if not n:
                    continue
                c = b["cnt"]
                tot_fb = c["fallbacks"] or 1
                ex = "/".join(f"{100 * c[e] / tot_fb:.0f}%" for e in EXITS[:2])
                fs_e = c["if_few_e"] + c["if_sing_e"]
                fs_s = c["if_few_s"] + c["if_sing_s"]
                print(f"| {prob} | {bn} | {bits} | {n} | {c['engine_lps'] / n:.2f} | {c['fallbacks'] / n:.2f} | {ex} | {fs_e / n:.2f}, {fs_s / n:.2f} | {c['start_rep'] / n:.2f} | {c['gap_acc'] / n:.2f} | {j.get('regions', '')} |")


main()
