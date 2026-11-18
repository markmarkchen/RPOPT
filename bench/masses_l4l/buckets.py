#!/usr/bin/env python3
"""Per-radius-bucket build cost and LP engine counters of mplcp and parametric_daqp (hooks of the thin-build diagnosis, feature degen_profile).
Usage: buckets.py <data dir> <out dir>   Median over alternations of (sum over kept reps / reps_kept); time = bucket share of instrumented cycles x plain median."""
import json, os, statistics, sys

here = os.path.dirname(os.path.abspath(__file__))
D, OUTD = sys.argv[1], sys.argv[2]
sys.argv = [sys.argv[0], D, OUTD]
sys.path.insert(0, os.path.join(here, "..", "masses_profile"))
import analyze as A  # noqa: E402

med = statistics.median
CN = {n: i for i, n in enumerate(["rows_in", "live_rows", "rej_outer", "rej_chain", "tight_pt", "proj", "lp_rows", "steps", "engine_lps", "fallbacks", "init_fail", "rebuilt", "skipped", "kept", "facets", "box_objs", "region_calls", "chain_skip", "lp_start", "it_start", "lp_warm", "it_warm", "lp_cold", "it_cold", "lp_row", "it_row", "lp_box", "it_box"])}
BN = ["< 1e-6", "1e-6..1e-4", "1e-4..1e-2", ">= 1e-2", "failed", "no radius"]
out = {}
for p in ["masses4_N3", "masses5_N3", "masses4_N4"]:
    runs = A.load(p)
    res = {}
    for tag, key, plainkey in (("M", "degM", "plainM"), ("P", "degP", "plainP")):
        per = []
        for r in runs:
            P = r[key]["prof"]
            k = r[key]["reps_kept"]
            st = P["bk_stride"]
            bk = P["bk"]
            tot_cyc = P["slots"][3 * P["s_names"].index("total") + 1]
            plain = med([r["plainM"]["ms"], r["plainM2"]["ms"]]) if tag == "M" else r["plainP"]["ms"]
            rows = []
            for b in range(6):
                v = bk[b * st:(b + 1) * st]
                n, c, i = v[0] / k, v[1] / k, v[2] / k
                cnt = v[3 + 48:]
                rows.append({"n": n, "ms": c / (tot_cyc / k) * plain, "ins": i, **{x: cnt[CN[x]] / k for x in ("lp_start", "it_start", "lp_warm", "it_warm", "lp_cold", "it_cold", "lp_row", "it_row", "lp_box", "it_box", "engine_lps", "steps", "box_objs")}})
            per.append(rows)
        res[tag] = [{kk: med(pr[b][kk] for pr in per) for kk in per[0][b]} for b in range(6)]
    out[p] = res
    print("\n==", p)
    for tag in ("M", "P"):
        print(" solver", tag)
        for b in range(6):
            x = res[tag][b]
            if x["n"] == 0:
                continue
            its = x["it_start"] + x["it_warm"] + x["it_cold"] + x["it_row"] + x["it_box"]
            lps = x["lp_start"] + x["lp_warm"] + x["lp_cold"] + x["lp_row"] + x["lp_box"]
            print(f"  {BN[b]:12s} n {x['n']:8.0f} ms {x['ms']:8.1f} us/build {1000 * x['ms'] / x['n']:7.1f} kins {x['ins'] / 1e3:10.0f} LPs {lps:8.0f} iters {its:9.0f} iters/build {its / x['n']:6.1f} engine_lps {x['engine_lps']:8.0f} steps {x['steps']:8.0f}")
json.dump(out, open(f"{OUTD}/buckets.json", "w"), indent=1)
