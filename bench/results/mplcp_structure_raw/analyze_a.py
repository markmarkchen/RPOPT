import json, glob, os, sys
import numpy as np, pandas as pd
from scipy import stats

O = "/tmp/st/out"
rat = pd.read_csv("/tmp/st/ratios.tsv", sep="\t")
rows = []
for f in glob.glob(f"{O}/feat/*.json"):
    if f.endswith(".regions.tsv"):
        continue
    d = json.load(open(f))
    rows.append(d)
# masses rows come from the layer-1 binary
for f in glob.glob(f"{O}/feat_masses_l1/*.json"):
    d = json.load(open(f))
    d["commit"] = "6a44485"
    rows = [r for r in rows if r["problem"] != d["problem"]] + [d]
df = pd.DataFrame(rows)
df["commit"] = df["commit"].fillna("cc65f45") if "commit" in df else "cc65f45"
df = df.merge(rat, on="problem", how="left")


def fam(n):
    for p in ["masses", "pop", "rand", "sys3x2", "dinv", "di_"]:
        if n.startswith(p):
            return p.strip("_")
    return "other"


df["family"] = df.problem.map(fam)
_m = pd.read_csv("/tmp/st/sweep_masses.tsv", sep="\t")[["name", "ratio"]].rename(columns={"name": "problem", "ratio": "ratio_l1"})
df = df.merge(_m, on="problem", how="left")
df["ratio_src"] = np.where(df.ratio_l1.notna(), "own sweep, 6a44485", "goal status 3")
df["ratio2"] = df.ratio_l1.fillna(df.ratio2)
df["rank1_ms"] = df.r1_ok_ms + df.r1_ref_ms
df["build_share"] = df.build_ms / df.solve_ms
df["search_share"] = df.search_ms / df.solve_ms
df["rank1_share"] = df.rank1_ms / df.solve_ms
df["fail_build_share"] = df.fail_build_ms / df.solve_ms
df["fail_builds_frac"] = df.builds_fail / df.builds_all.clip(lower=1)
df["us_per_region"] = df.solve_ms * 1e3 / df.regions
df["log_regions"] = np.log10(df.regions)
df["log_gram_med"] = np.log10(df.gram_med.clip(lower=1))
df["log_gram_max"] = np.log10(df.gram_max.clip(lower=1))
df["log_q_cond"] = np.log10(df.q_cond.clip(lower=1))
df["twin_frac"] = df.twin_rows / df.m
df["par_frac"] = df.parallel_rows / df.m
df["fallback_per_region"] = df.box_fallbacks / df.regions
df["cands_per_search"] = df.cands_mean
df["log_ratio2"] = np.log(df.ratio2)
df["log_ratio1"] = np.log(df.ratio1)
df["facets_per_aset"] = df.facets_mean / df.aset_mean.clip(lower=1)
df["m_over_nx"] = df.m / df.nx
df["aset_over_nx"] = df.aset_mean / df.nx
df["rows_per_param"] = df.rows_total / df.nt
df.to_csv("/tmp/st/features_all.tsv", sep="\t", index=False)

feats = ["nt", "nx", "m", "mt", "log_regions", "facets_mean", "facets_max", "aset_mean", "lam_mean", "reg_mean", "omg_mean", "rows_kept_share",
         "m_over_nx", "aset_over_nx", "rows_per_param", "case2_share", "r1_share_of_case2", "members_per_r1", "nonsingle_share", "weak_region_share", "weak_rows_mean",
         "twin_frac", "par_frac", "rad_lt1e4", "rad_lt1e6", "rad_med", "log_q_cond", "log_gram_med", "log_gram_max", "gram_gt1e8",
         "fail_builds_frac", "fail_build_share", "build_share", "search_share", "rank1_share", "cands_per_search", "fresh_mean",
         "fallback_per_region", "us_per_region"]
d2 = df[(df.nt >= 2)].copy()


def spear(sub, y="log_ratio2"):
    out = {}
    for f in feats:
        x = sub[f].replace([np.inf, -np.inf], np.nan)
        ok = x.notna() & sub[y].notna()
        if ok.sum() < 8 or x[ok].nunique() < 3:
            out[f] = (np.nan, np.nan, int(ok.sum()))
            continue
        r, p = stats.spearmanr(x[ok], sub.loc[ok, y])
        out[f] = (r, p, int(ok.sum()))
    return out


def partial(sub, f, y="log_ratio2", z="nt"):
    if f == z:
        return np.nan, np.nan
    s = sub[[f, y, z]].replace([np.inf, -np.inf], np.nan).dropna()
    if len(s) < 10 or s[f].nunique() < 3:
        return np.nan, np.nan
    rk = s.rank()
    rx = np.polyfit(rk[z], rk[f], 1)
    ry = np.polyfit(rk[z], rk[y], 1)
    ex = rk[f] - np.polyval(rx, rk[z])
    ey = rk[y] - np.polyval(ry, rk[z])
    r, p = stats.pearsonr(ex, ey)
    return r, p


res = []
allsp = spear(d2)
fams = {k: v for k, v in d2.groupby("family") if len(v) >= 10}
famsp = {k: spear(v) for k, v in fams.items()}
t = d2[d2.nt.between(6, 12)]
midsp = spear(t)
for f in feats:
    pr, pp = partial(d2, f)
    pm, ppm = partial(t, f)
    res.append([f, *allsp[f][:2], pr, pp, *midsp[f][:2], pm, ppm] + [famsp[k][f][0] for k in famsp])
cols = ["feature", "rho_all", "p_all", "partial_nt", "p_partial", "rho_6to12", "p_6to12", "partial_nt_6to12", "p_partial_6to12"] + [f"rho_{k}" for k in famsp]
R = pd.DataFrame(res, columns=cols)
R.to_csv("/tmp/st/corr.tsv", sep="\t", index=False)
pd.set_option("display.width", 250)
pd.set_option("display.max_columns", 30)
print(len(df), "problems; family counts", df.family.value_counts().to_dict())
print(R.round(3).sort_values("partial_nt_6to12", key=lambda s: -s.abs()).to_string(index=False))

# losers vs winners within parameter-count bins
t = d2[d2.nt.between(6, 12)].copy()
t["loser"] = t.ratio2 > 1.07
t["winner"] = t.ratio2 < 0.93
lw = []
for f in feats:
    a = t.loc[t.loser, f].replace([np.inf, -np.inf], np.nan).dropna()
    b = t.loc[t.winner, f].replace([np.inf, -np.inf], np.nan).dropna()
    if len(a) < 4 or len(b) < 4:
        continue
    # within-nt stratified Mann-Whitney: Stouffer over nt strata with both groups present
    zs = []
    for nt_, g in t.groupby("nt"):
        aa = g.loc[g.loser, f].replace([np.inf, -np.inf], np.nan).dropna()
        bb = g.loc[g.winner, f].replace([np.inf, -np.inf], np.nan).dropna()
        if len(aa) >= 2 and len(bb) >= 2 and pd.concat([aa, bb]).nunique() > 2:
            u, p = stats.mannwhitneyu(aa, bb)
            n1, n2 = len(aa), len(bb)
            mu, sd = n1 * n2 / 2, np.sqrt(n1 * n2 * (n1 + n2 + 1) / 12)
            zs.append(((u - mu) / sd, n1 + n2))
    zc = sum(z * np.sqrt(n) for z, n in zs) / np.sqrt(sum(n for _, n in zs)) if zs else np.nan
    lw.append([f, a.median(), b.median(), zc, len(zs)])
L = pd.DataFrame(lw, columns=["feature", "median_loser", "median_winner", "z_within_nt", "strata"])
L.to_csv("/tmp/st/losers_vs_winners.tsv", sep="\t", index=False)
print("losers", int(t.loser.sum()), "winners", int(t.winner.sum()))
print(L.round(4).sort_values("z_within_nt", key=lambda s: -s.abs()).to_string(index=False))
