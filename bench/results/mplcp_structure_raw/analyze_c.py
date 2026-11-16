import numpy as np, pandas as pd
from scipy import stats
pd.set_option("display.width", 250)
pd.set_option("display.max_columns", 40)
O = "/tmp/st/out"
P = ["pop_021", "rand_t8_x5_m20_s1", "masses5_N3", "pop_059", "rand_t8_x5_m15_s0", "masses3_N5", "pop_017"]
import os
for p in P:
    d = f"{O}/feat/{p}.regions.tsv"
    if p.startswith("masses") and os.path.exists(f"{O}/feat_masses_l1/{p}.regions.tsv"):
        d = f"{O}/feat_masses_l1/{p}.regions.tsv"
    df = pd.read_csv(d, sep="\t")
    df["case2"] = df.r1_ok_n + df.r1_ref_n
    df["search_us"] = df.search_ns / 1e3
    df["build_us"] = df.build_ns / 1e3
    df["r1_us"] = (df.r1_ok_ns + df.r1_ref_ns) / 1e3
    df["walk_us"] = df.walk_ns / 1e3
    df["other_search_us"] = df.search_us - df.r1_us - df.walk_us
    df["tot_us"] = df.search_us + df.build_us
    df["log_gram"] = np.log10(df.gram_cond.clip(lower=1))
    df["log_rad"] = np.log10(df.radius.clip(lower=1e-12))
    built = df.build_ns > 0
    print(f"\n=== {p}: {len(df)} regions, searched {int((df.search_ns>0).sum())}, built-log {int(built.sum())}")
    print("per-region us: mean search %.1f (rank1 %.1f, walk %.1f, rest %.1f), build %.1f; median search %.1f build %.1f; retried builds %.3f" % (
        df.search_us.mean(), df.r1_us.mean(), df.walk_us.mean(), df.other_search_us.mean(), df.build_us[built].mean(), df.search_us.median(), df.build_us[built].median(), df.retried.mean()))
    cols = ["facets", "aset", "lam", "reg", "omg", "case2", "r1_members", "cands", "fresh", "log_rad", "log_gram", "depth"]
    out = []
    for c in cols:
        x = df[c]
        for y in ["search_us", "build_us", "tot_us"]:
            ok = (df[y] > 0) & x.notna() & np.isfinite(x)
            if x[ok].nunique() > 2:
                out.append((c, y, stats.spearmanr(x[ok], df.loc[ok, y])[0]))
    t = pd.DataFrame(out, columns=["feature", "y", "rho"]).pivot(index="feature", columns="y", values="rho")
    print(t.round(2).to_string())
    # cost by quartile of case2 count and by facets
    for c in ["case2", "facets", "aset"]:
        q = pd.qcut(df[c], 4, duplicates="drop") if df[c].nunique() > 4 else df[c]
        g = df[built | (df.search_ns > 0)].groupby(q, observed=True).agg(n=("idx", "count"), search_us=("search_us", "mean"), build_us=("build_us", "mean"), tot_us=("tot_us", "mean"))
        print(f"-- by {c}"); print(g.round(1).to_string())
    # thin vs not
    df["radcls"] = pd.cut(df.radius, [0, 1e-6, 1e-4, 1e-2, 1e9], labels=["<1e-6", "1e-6..1e-4", "1e-4..1e-2", ">1e-2"])
    g = df.groupby("radcls", observed=True).agg(n=("idx", "count"), search_us=("search_us", "mean"), build_us=("build_us", "mean"), tot_us=("tot_us", "mean"), case2=("case2", "mean"), facets=("facets", "mean"))
    print("-- by radius"); print(g.round(1).to_string())
    # share of total time of top 10% costliest regions and their traits
    top = df.tot_us >= df.tot_us.quantile(0.9)
    print("top-10%% regions: %.1f%% of time; facets %.1f vs %.1f, case2 %.1f vs %.1f, aset %.2f vs %.2f, log_gram %.1f vs %.1f" % (
        100 * df.tot_us[top].sum() / df.tot_us.sum(), df.facets[top].mean(), df.facets[~top].mean(), df.case2[top].mean(), df.case2[~top].mean(),
        df.aset[top].mean(), df.aset[~top].mean(), df.log_gram[top].mean(), df.log_gram[~top].mean()))
    # log-linear model of total cost per region on case2 and facets-case2 (rest)
    X = np.c_[np.ones(len(df)), df.case2, df.facets - df.case2]
    ok = df.tot_us > 0
    beta = np.linalg.lstsq(X[ok], df.tot_us[ok], rcond=None)[0]
    r2 = 1 - ((df.tot_us[ok] - X[ok] @ beta) ** 2).sum() / ((df.tot_us[ok] - df.tot_us[ok].mean()) ** 2).sum()
    print("linear model tot_us = %.1f + %.2f*case2 + %.2f*(facets-case2), R2 %.2f" % (beta[0], beta[1], beta[2], r2))
