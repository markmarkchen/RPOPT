"""Trend of mplcp's runtime ratio (vs fastest any, vs fastest complete) by family and size.
Data: goal status 4 all-problems table (111), overridden by goal status 6's 46 re-timed rows."""
import re, os, statistics as st, csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import matplotlib.ticker

HERE = os.path.dirname(os.path.abspath(__file__))
R = os.path.join(HERE, "..", "results") + "/"
OUT = HERE + "/"  # csv and png next to the script; tab_family.tex goes to the directory given as argv[1] (default: here)
import sys
TEXDIR = (sys.argv[1] if len(sys.argv) > 1 else HERE) + "/"

rows = {}
sec = open(R + "mplcp_goal_status_4.md").read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        rows[c[1]] = dict(par=int(c[0]), reg=int(c[2]), ms=float(c[3]), r1=float(c[7]), r2=float(c[10]), src="gs4")
assert len(rows) == 111, len(rows)
sec6 = open(R + "mplcp_goal_status_6.md").read().split("## Result: the target set")[1].split("Target set (46)")[0]
n6 = 0
for line in sec6.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 15 and c[0].isdigit():
        p = c[1]
        r1 = float(c[11].split()[-1])
        rows[p].update(reg=int(c[2]), ms=float(c[3]), r2=float(c[7]), r1=r1, src="gs6")
        n6 += 1
assert n6 == 46, n6

def fam(p):
    if p.startswith("masses"): return "masses"
    if p.startswith("pop_"): return "pop"
    if p.startswith("rand"): return "rand"
    if p.startswith("dinv"): return "dinv"
    if p.startswith("di"): return "di"
    if p.startswith("sys"): return "sys3x2"
    return p.split("_")[0]
for p, v in rows.items():
    v["fam"] = fam(p)

with open(OUT + "ratio_trend.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["problem", "family", "params", "regions", "mplcp_ms", "ratio_any", "ratio_complete", "source"])
    for p, v in sorted(rows.items(), key=lambda kv: (kv[1]["fam"], kv[1]["par"], kv[1]["reg"])):
        w.writerow([p, v["fam"], v["par"], v["reg"], v["ms"], v["r1"], v["r2"], v["src"]])

fams = sorted({v["fam"] for v in rows.values()}, key=lambda f: -sum(1 for v in rows.values() if v["fam"] == f))
col = {"pop": "#4e79a7", "masses": "#e15759", "rand": "#59a14f", "di": "#f28e2b", "dinv": "#b07aa1", "sys3x2": "#76b7b2"}
for f in fams:
    col.setdefault(f, "#9c755f")

fig, ax = plt.subplots(2, 2, figsize=(10, 8.6))
for j, (key, title) in enumerate([("r1", "against the fastest solver (any)"), ("r2", "against the fastest complete-partition solver")]):
    a = ax[0, j]
    for f in fams:
        pts = [v for v in rows.values() if v["fam"] == f]
        a.scatter([v["reg"] for v in pts], [v[key] for v in pts], s=28, alpha=0.85, color=col[f],
                  label=f"{f} ({len(pts)})", edgecolors="white", linewidths=0.4)
    a.axhline(1.0, color="black", lw=0.8)
    a.axhspan(0.93, 1.07, color="grey", alpha=0.12, lw=0)
    a.set_xscale("log"); a.set_yscale("log")
    a.set_yticks([0.1, 0.2, 0.3, 0.5, 0.7, 1.0, 1.5, 2.0, 3.0]); a.set_yticklabels(["0.1", "0.2", "0.3", "0.5", "0.7", "1", "1.5", "2", "3"])
    a.set_xlabel("regions (problem size)"); a.set_ylabel("mplcp time / best other time")
    a.set_title(f"Ratio {title}", fontsize=11)
    above = sorted([p for p, v in rows.items() if v[key] > 1.07], key=lambda p: rows[p]["reg"])
    import math
    n = len(above)
    lo, hi = math.log10(3.0), math.log10(60000.0)
    a.set_ylim(0.09, 6.0)
    for i, p in enumerate(above):
        v = rows[p]
        lx = 10 ** (lo + (hi - lo) * (i + 0.5) / n)
        ly = [4.6, 3.4, 2.5][i % 3] if n > 6 else [3.4, 2.5][i % 2]
        a.annotate(p, (v["reg"], v[key]), fontsize=7.5, xytext=(lx, ly), textcoords="data", ha="center",
                   arrowprops=dict(arrowstyle="-", lw=0.5, color="grey", shrinkA=1, shrinkB=2))
    if j == 0:
        a.legend(fontsize=8, loc="lower left", frameon=False)

    b = ax[1, j]
    pars = sorted({v["par"] for v in rows.values()})
    for f in fams:
        xs, ys = [], []
        for q in pars:
            vals = [v[key] for v in rows.values() if v["fam"] == f and v["par"] == q]
            if vals:
                xs.append(q); ys.append(st.median(vals))
        if xs:
            b.plot(xs, ys, marker="o", color=col[f], label=f, lw=1.6, ms=5)
    allm = [st.median([v[key] for v in rows.values() if v["par"] == q]) for q in pars]
    b.plot(pars, allm, color="black", lw=2.2, ls="--", marker="s", ms=5, label="all families")
    b.axhline(1.0, color="black", lw=0.8)
    b.axhspan(0.93, 1.07, color="grey", alpha=0.12, lw=0)
    b.set_yscale("log")
    b.set_yticks([0.1, 0.2, 0.3, 0.5, 0.7, 1.0, 1.5, 2.0]); b.set_yticklabels(["0.1", "0.2", "0.3", "0.5", "0.7", "1", "1.5", "2"])
    b.yaxis.set_minor_formatter(matplotlib.ticker.NullFormatter())
    b.set_xticks(pars)
    b.set_xlabel("number of parameters"); b.set_ylabel("median ratio")
    b.set_title(f"Median ratio by parameter count,\n{title}", fontsize=11)
    if j == 0:
        b.legend(fontsize=8, loc="lower left", frameon=False)
fig.suptitle("mplcp runtime ratio on the 111 benchmark mpQPs (goal status 6; below 1 = mplcp faster; grey band = within noise)", fontsize=12)
fig.tight_layout(rect=(0, 0, 1, 0.97))
fig.savefig(OUT + "ratio_trend.png", dpi=130)

# text summary per family
for f in fams:
    pts = [v for v in rows.values() if v["fam"] == f]
    r1 = [v["r1"] for v in pts]; r2 = [v["r2"] for v in pts]
    g1 = st.geometric_mean(r1); g2 = st.geometric_mean(r2)
    print(f"{f:7s} n={len(pts):3d} params {min(v['par'] for v in pts)}-{max(v['par'] for v in pts)} "
          f"regions {min(v['reg'] for v in pts)}-{max(v['reg'] for v in pts)} | any: geo {g1:.3f} med {st.median(r1):.3f} max {max(r1):.3f} >1: {sum(x>1 for x in r1)} "
          f"| complete: geo {g2:.3f} med {st.median(r2):.3f} max {max(r2):.3f} >1: {sum(x>1 for x in r2)}")
# size bins
import math
bins = [(1, 100), (100, 1000), (1000, 10000), (10000, 10**7)]
for lo, hi in bins:
    pts = [v for v in rows.values() if lo <= v["reg"] < hi]
    if pts:
        print(f"regions [{lo},{hi}) n={len(pts)} any geo {st.geometric_mean([v['r1'] for v in pts]):.3f} >1 {sum(v['r1']>1 for v in pts)} | complete geo {st.geometric_mean([v['r2'] for v in pts]):.3f} >1 {sum(v['r2']>1 for v in pts)}")

# family table for the report (tex rows)
def rng(a, b, thousands=False):
    f = (lambda x: f"{x:,}".replace(",", "\\,")) if thousands else str
    return f(a) if a == b else f"{f(a)}--{f(b)}"
fl = []
for f in fams:
    pts = [v for v in rows.values() if v["fam"] == f]
    r1 = [v["r1"] for v in pts]; r2 = [v["r2"] for v in pts]
    cell = lambda r: f"{st.geometric_mean(r):.2f} / {st.median(r):.2f} / {max(r):.2f}"
    same = all(abs(a - b) < 1e-9 for a, b in zip(r1, r2))
    above = f"{sum(x > 1 for x in r1)}" if same else f"{sum(x > 1 for x in r1)} / {sum(x > 1 for x in r2)}"
    fl.append(" & ".join([f.replace("_", "\\_"), str(len(pts)), rng(min(v["par"] for v in pts), max(v["par"] for v in pts)),
                          rng(min(v["reg"] for v in pts), max(v["reg"] for v in pts), True), cell(r1), "same" if same else cell(r2), above]) + " \\\\")
open(TEXDIR + "tab_family.tex", "w").write("\n".join(fl) + "\n")
