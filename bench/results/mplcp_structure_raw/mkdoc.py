import pandas as pd, numpy as np, os, sys
from scipy import stats
sys.path.insert(0, "/tmp/st")
O = "/tmp/st/out"
OUT = sys.argv[1]


def md(df, fmt=None):
    fmt = fmt or {}
    cols = list(df.columns)
    num = [c for c in cols if pd.api.types.is_numeric_dtype(df[c])]
    s = "| " + " | ".join(cols) + " |\n|" + "|".join(("---:" if c in num else "---") for c in cols) + "|\n"
    for _, r in df.iterrows():
        cells = []
        for c in cols:
            v = r[c]
            if isinstance(v, (float, np.floating)):
                f = fmt.get(c, "{:.3g}")
                cells.append("" if pd.isna(v) else f.format(v))
            else:
                cells.append(str(v))
        s += "| " + " | ".join(cells) + " |\n"
    return s


parts = {}
# ---------- A: feature table
df = pd.read_csv("/tmp/st/features_all.tsv", sep="\t")
key = ["params", "problem", "family", "nx", "m", "mt", "regions", "facets_mean", "aset_mean", "case2_share", "reg_mean", "rows_kept_share", "rad_lt1e6", "gram_gt1e8",
       "fail_builds_frac", "build_share", "rank1_share", "ratio2", "best2", "commit"]
t = df.sort_values(["nt", "problem"]).copy()
t["params"] = t.nt
t = t[key].rename(columns={"facets_mean": "facets", "aset_mean": "aset", "case2_share": "case2", "reg_mean": "regular", "rows_kept_share": "kept", "rad_lt1e6": "thin", "gram_gt1e8": "gram>1e8",
                           "fail_builds_frac": "failed b", "build_share": "build", "rank1_share": "rank1", "ratio2": "ratio", "best2": "winner", "nx": "x", "mt": "A_t"})
parts["table"] = md(t, {"regions": "{:.0f}", "facets": "{:.1f}", "aset": "{:.2f}", "case2": "{:.2f}", "regular": "{:.1f}", "kept": "{:.2f}", "thin": "{:.3f}", "gram>1e8": "{:.3f}",
                        "failed b": "{:.3f}", "build": "{:.2f}", "rank1": "{:.2f}", "ratio": "{:.2f}"})
full = df.copy()
full.drop(columns=["walk_stats", "undecided", "wn"], errors="ignore").to_csv(f"{OUT}/mplcp_structure_features.tsv", sep="\t", index=False, float_format="%.6g")
# family summary
fs = df.groupby("family").agg(n=("problem", "count"), nx=("nx", "median"), m=("m", "median"), facets=("facets_mean", "median"), aset_over_nx=("aset_over_nx", "median"), case2=("case2_share", "median"),
                              regular=("reg_mean", "median"), thin=("rad_lt1e6", "median"), gram=("gram_gt1e8", "median"), build=("build_share", "median"), rank1=("rank1_share", "median"),
                              ratio_gm=("ratio2", lambda s: float(np.exp(np.log(s).mean())))).reset_index()
parts["fam"] = md(fs, {k: "{:.3f}" for k in ["aset_over_nx", "case2", "regular", "thin", "gram", "build", "rank1", "ratio_gm"]})
# correlations
R = pd.read_csv("/tmp/st/corr.tsv", sep="\t")
R = R[R.feature != "nt"].copy()
R = R.reindex(R.partial_nt_6to12.abs().sort_values(ascending=False).index).head(22)
R2 = R[["feature", "rho_all", "partial_nt", "rho_6to12", "partial_nt_6to12", "p_partial_6to12", "rho_masses", "rho_pop", "rho_rand"]].copy()
parts["corr"] = md(R2, {c: "{:.2f}" for c in R2.columns if c != "feature"} | {"p_partial_6to12": "{:.3f}"})
L = pd.read_csv("/tmp/st/losers_vs_winners.tsv", sep="\t")
L = L.reindex(L.z_within_nt.abs().sort_values(ascending=False).index).head(14)
parts["lw"] = md(L, {"median_loser": "{:.3g}", "median_winner": "{:.3g}", "z_within_nt": "{:.2f}"})
# ---------- B: sweeps
S = pd.read_csv("/tmp/st/sweep_rand.tsv", sep="\t")
tabs = []
for fac, fixed, lab in [("t", (S.x == 5) & (S.m == 20), "parameters t (x=5, m=20)"), ("m", (S.t == 8) & (S.x == 5), "constraints m (t=8, x=5)"), ("x", (S.t == 8) & (S.m == 20), "decision variables x (t=8, m=20)")]:
    g = S[fixed].groupby(fac).agg(regions=("regions", "median"), mplcp_ms=("mplcp_ms", "median"), ratio_gm=("ratio", lambda s: float(np.exp(np.log(s).mean()))), ratio_range=("ratio", lambda s: f"{s.min():.2f} to {s.max():.2f}"),
                                  facets=("facets_mean", "mean"), aset=("aset_mean", "mean"), case2=("case2_share", "mean"), search=("search_pct", "mean"), build=("build_pct", "mean"), rank1=("rank1_pct", "mean"),
                                  failed_b=("failb_pct", "mean")).reset_index().rename(columns={fac: fac})
    tabs.append(f"**{lab}**, 3 seeds each\n\n" + md(g, {"regions": "{:.0f}", "mplcp_ms": "{:.0f}", "ratio_gm": "{:.3f}", "facets": "{:.1f}", "aset": "{:.2f}", "case2": "{:.2f}", "search": "{:.1f}", "build": "{:.1f}", "rank1": "{:.1f}", "failed_b": "{:.2f}"}))
parts["rand"] = "\n".join(tabs)
M = pd.read_csv("/tmp/st/sweep_masses.tsv", sep="\t")
F = df[["problem", "nt", "nx", "case2_share", "rad_lt1e6", "gram_gt1e8", "fail_builds_frac", "build_share", "rank1_share", "facets_mean"]].rename(columns={"problem": "name"})
M = M.merge(F, on="name")
M["N"] = M.name.str.extract(r"_N(\d+)").astype(int)
M["k"] = M.name.str.extract(r"masses(\d+)_").astype(int)
M = M.sort_values(["k", "N"])
Mt = M[["name", "nt", "k", "N", "regions", "mplcp_ms", "best", "best_ms", "ratio", "aa", "facets_mean", "case2_share", "rad_lt1e6", "gram_gt1e8", "fail_builds_frac", "build_share", "rank1_share"]].rename(
    columns={"nt": "params", "mplcp_ms": "mplcp ms", "best_ms": "best ms", "aa": "A/A", "facets_mean": "facets", "case2_share": "case2", "rad_lt1e6": "thin", "gram_gt1e8": "gram>1e8", "fail_builds_frac": "failed b", "build_share": "build", "rank1_share": "rank1"})
parts["masses"] = md(Mt, {"regions": "{:.0f}", "mplcp ms": "{:.0f}", "best ms": "{:.0f}", "ratio": "{:.2f}", "A/A": "{:.3f}", "facets": "{:.1f}", "case2": "{:.2f}", "thin": "{:.3f}", "gram>1e8": "{:.3f}", "failed b": "{:.3f}", "build": "{:.2f}", "rank1": "{:.2f}"})
I = pd.read_csv("/tmp/st/sweep_inj.tsv", sep="\t")
it = []
for b, g in I.groupby("base"):
    g = g.copy()
    order = ["base", "par0.25", "par0.5", "par1", "twin0.25", "twin0.5", "twin1", "combo0.25", "combo0.5", "combo1", "rows10", "rows100", "rows1000", "par_s0.01", "par_s100", "var_s10", "var_s1000"]
    g["o"] = g.variant.map({v: i for i, v in enumerate(order)})
    g = g.sort_values("o")
    h = g[["variant", "regions", "mplcp_ms", "best", "best_ms", "ratio", "aa", "case2_share", "search_pct", "build_pct", "failb_pct", "rank1_pct", "builds_fail"]].rename(
        columns={"mplcp_ms": "mplcp ms", "best_ms": "best ms", "aa": "A/A", "case2_share": "case2", "search_pct": "search %", "build_pct": "build %", "failb_pct": "failed b %", "rank1_pct": "rank1 %", "builds_fail": "failed builds"})
    it.append(f"**{b}**\n\n" + md(h, {"regions": "{:.0f}", "mplcp ms": "{:.0f}", "best ms": "{:.0f}", "ratio": "{:.2f}", "A/A": "{:.3f}", "case2": "{:.2f}", "search %": "{:.0f}", "build %": "{:.0f}", "failed b %": "{:.1f}", "rank1 %": "{:.0f}", "failed builds": "{:.0f}"}))
parts["inj"] = "\n".join(it)
# ---------- C: region level
P = ["pop_021", "rand_t8_x5_m20_s1", "pop_017", "pop_059", "masses5_N3", "masses3_N5", "rand_t8_x5_m15_s0"]
rows = []
for p in P:
    d = f"{O}/feat/{p}.regions.tsv"
    if p.startswith("masses"):
        d = f"{O}/feat_masses_l1/{p}.regions.tsv"
    r = pd.read_csv(d, sep="\t")
    r["case2"] = r.r1_ok_n + r.r1_ref_n
    r["search_us"] = r.search_ns / 1e3
    r["build_us"] = r.build_ns / 1e3
    r["r1_us"] = (r.r1_ok_ns + r.r1_ref_ns) / 1e3
    r["tot"] = r.search_us + r.build_us
    r["lg"] = np.log10(r.gram_cond.clip(lower=1))
    r["lr"] = np.log10(r.radius.clip(lower=1e-12))
    ok = r.search_ns > 0
    thin = r.radius < 1e-6
    X = np.c_[np.ones(len(r)), r.case2, r.facets - r.case2]
    b = np.linalg.lstsq(X, r.tot, rcond=None)[0]
    r2 = 1 - ((r.tot - X @ b) ** 2).sum() / ((r.tot - r.tot.mean()) ** 2).sum()
    rows.append(dict(problem=p, regions=len(r), search_us=r.search_us.mean(), rank1_us=r.r1_us.mean(), build_us=r.build_us.mean(), case2_per_region=r.case2.mean(),
                     rho_case2_search=stats.spearmanr(r.case2[ok], r.search_us[ok])[0], rho_gram_build=stats.spearmanr(r.lg[np.isfinite(r.lg)], r.build_us[np.isfinite(r.lg)])[0],
                     rho_lograd_build=stats.spearmanr(r.lr, r.build_us)[0], thin_share=thin.mean(),
                     build_thin_over_thick=(r.build_us[thin].mean() / r.build_us[~thin].mean()) if thin.sum() > 5 else np.nan,
                     us_per_case2=b[1], us_per_other_facet=b[2], r2=r2,
                     top10_time=100 * r.tot[r.tot >= r.tot.quantile(.9)].sum() / r.tot.sum()))
C = pd.DataFrame(rows)
parts["reg"] = md(C, {"regions": "{:.0f}", "search_us": "{:.1f}", "rank1_us": "{:.1f}", "build_us": "{:.0f}", "case2_per_region": "{:.1f}", "rho_case2_search": "{:.2f}", "rho_gram_build": "{:.2f}",
                      "rho_lograd_build": "{:.2f}", "thin_share": "{:.2f}", "build_thin_over_thick": "{:.2f}", "us_per_case2": "{:.1f}", "us_per_other_facet": "{:.1f}", "r2": "{:.2f}", "top10_time": "{:.0f}"})
# thin-radius classes for masses
tt = []
for p in ["masses5_N3", "masses3_N5", "rand_t8_x5_m20_s1"]:
    d = f"{O}/feat_masses_l1/{p}.regions.tsv" if p.startswith("masses") else f"{O}/feat/{p}.regions.tsv"
    r = pd.read_csv(d, sep="\t")
    r["radcls"] = pd.cut(r.radius, [0, 1e-6, 1e-4, 1e-2, 1e9], labels=["<1e-6", "1e-6 to 1e-4", "1e-4 to 1e-2", ">1e-2"])
    g = r.groupby("radcls", observed=True).agg(regions=("idx", "count"), search_us=("search_ns", lambda s: s.mean() / 1e3), build_us=("build_ns", lambda s: s.mean() / 1e3), facets=("facets", "mean")).reset_index()
    g.insert(0, "problem", p)
    tt.append(g)
parts["rad"] = md(pd.concat(tt), {"search_us": "{:.0f}", "build_us": "{:.0f}", "facets": "{:.1f}"})
import json
json.dump(parts, open("/tmp/st/parts.json", "w"))
for k, v in parts.items():
    print("#####", k)
    print(v[:3000] if k in ("table", "corr", "lw", "fam") else v)
