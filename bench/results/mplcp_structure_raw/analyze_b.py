import json, glob, re, sys
import numpy as np, pandas as pd

O = "/tmp/st/out"
pd.set_option("display.width", 250)
pd.set_option("display.max_columns", 40)


def load_sw(d, thr=0.99):
    recs = {}
    for f in glob.glob(f"{O}/{d}/*.json"):
        r = json.load(open(f))
        recs.setdefault(r["name"], []).append(r)
    rows = []
    for n, rs in recs.items():
        labs = [l for l in rs[0]["times"] if l not in ("mplcp", "mplcp#2")]
        row = {"name": n, "alts": len(rs)}
        mp = []
        for r in rs:
            t = [r["times"].get("mplcp"), r["times"].get("mplcp#2")]
            t = [x for x in t if x]
            if t:
                mp.append(np.mean(t))
        row["mplcp_ms"] = np.median(mp) if mp else np.nan
        row["aa"] = np.median([r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs if r["times"].get("mplcp") and r["times"].get("mplcp#2")]) if rs else np.nan
        nreg = np.median([r["regions"]["mplcp"] for r in rs])
        row["regions"] = nreg
        best, bestl = np.inf, ""
        for l in labs:
            ts = [r["times"].get(l) for r in rs]
            rg = [r["regions"].get(l, 0) for r in rs]
            if any(t is None for t in ts):
                row[f"{l}_ms"] = np.nan
                continue
            tm = np.median(ts)
            row[f"{l}_ms"] = tm
            valid = np.median(rg) >= thr * nreg
            row[f"{l}_ok"] = valid
            if valid and tm < best:
                best, bestl = tm, l
        row["best_ms"], row["best"] = best, bestl
        # paired ratio per alternation (mplcp mean of both copies / best label of the same alternation)
        pr = []
        for r in rs:
            mt = [x for x in (r["times"].get("mplcp"), r["times"].get("mplcp#2")) if x]
            ot = [r["times"][l] for l in labs if r["times"].get(l) and r["regions"].get(l, 0) >= thr * nreg]
            if mt and ot:
                pr.append(np.mean(mt) / min(ot))
        row["ratio"] = np.median(pr) if pr else np.nan
        rows.append(row)
    return pd.DataFrame(rows)


def feats(d):
    rows = []
    for f in glob.glob(f"{O}/{d}/*.json"):
        if f.endswith("tsv"):
            continue
        j = json.load(open(f))
        j["name"] = j["problem"]
        rows.append(j)
    df = pd.DataFrame(rows)
    df["rank1_ms"] = df.r1_ok_ms + df.r1_ref_ms
    for k, c in [("search", "search_ms"), ("build", "build_ms"), ("failb", "fail_build_ms"), ("rank1", "rank1_ms")]:
        df[k + "_pct"] = 100 * df[c] / df.solve_ms
    return df


def gm(x):
    x = np.asarray(x, float)
    x = x[np.isfinite(x) & (x > 0)]
    return float(np.exp(np.mean(np.log(x)))) if len(x) else np.nan


if __name__ == "__main__":
    which = sys.argv[1]
    if which == "rand":
        S = load_sw("sw_rand").merge(feats("feat_rand")[["name", "regions", "solve_ms", "facets_mean", "aset_mean", "case2_share", "reg_mean", "search_pct", "build_pct", "failb_pct", "rank1_pct", "rows_kept_share", "box_fallbacks"]], on="name", suffixes=("", "_f"))
        S[["t", "x", "m", "s"]] = S.name.str.extract(r"rand_t(\d+)_x(\d+)_m(\d+)_s(\d+)").astype(int)
        S.to_csv("/tmp/st/sweep_rand.tsv", sep="\t", index=False)
        for fac, fixed in [("t", (S.x == 5) & (S.m == 20)), ("m", (S.t == 8) & (S.x == 5)), ("x", (S.t == 8) & (S.m == 20))]:
            g = S[fixed].groupby(fac)
            T = g.agg(n=("name", "count"), ratio_gm=("ratio", gm), ratio_min=("ratio", "min"), ratio_max=("ratio", "max"), regions=("regions", "median"),
                      mplcp_ms=("mplcp_ms", "median"), facets=("facets_mean", "mean"), aset=("aset_mean", "mean"), kept=("rows_kept_share", "mean"), case2=("case2_share", "mean"),
                      regular=("reg_mean", "mean"), search=("search_pct", "mean"), build=("build_pct", "mean"), failb=("failb_pct", "mean"), rank1=("rank1_pct", "mean"),
                      best=("best", lambda s: ",".join(sorted(set(s)))))
            print("\n== sweep", fac, "(others fixed)")
            print(T.round(3).to_string())
    elif which == "masses":
        S = load_sw("sw_masses", 0.95)
        S.to_csv("/tmp/st/sweep_masses.tsv", sep="\t", index=False)
        print(S[["name", "regions", "mplcp_ms", "best", "best_ms", "ratio", "aa"]].round(3).to_string())
    elif which == "inj":
        S = load_sw("sw_inj", 0.95).merge(feats("feat_inj")[["name", "regions", "solve_ms", "facets_mean", "case2_share", "rows_kept_share", "search_pct", "build_pct", "failb_pct", "rank1_pct", "builds_fail", "builds_singular", "builds_thin", "builds_undecided", "twin_rows", "parallel_rows", "box_fallbacks", "resolve_fallbacks"]], on="name", suffixes=("", "_f"))
        S["base"] = S.name.str.split("__").str[0]
        S["variant"] = S.name.str.split("__").str[1]
        S.to_csv("/tmp/st/sweep_inj.tsv", sep="\t", index=False)
        for b, g in S.groupby("base"):
            print("\n==", b)
            print(g.sort_values("variant")[["variant", "regions", "mplcp_ms", "best", "best_ms", "ratio", "aa", "case2_share", "facets_mean", "search_pct", "build_pct", "failb_pct", "rank1_pct", "builds_fail", "twin_rows"]].round(3).to_string(index=False))
