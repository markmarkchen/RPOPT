#!/usr/bin/env python3
"""analyze.py <gs8 time_out> <gs7_base.csv> <gs7_groups.csv> <out dir> [gs7 time_out]: tables and figure of mplcp_goal_status_8.md.
Writes tables.md (markdown to paste), fig_gs8.pdf (vector) and prints notes. Ratio of a problem = median over its tasks of
mplcp / X; the best other (2) is the X with the largest median ratio, parametric_daqp left out on masses problems (goal status 7's
definition, unchanged). Problems not re-timed keep the goal-status-7 standing (carried)."""
import csv, glob, json, math, sys, collections, statistics as st
from math import comb
t8, base, grp, out = sys.argv[1:5]
t7 = sys.argv[5] if len(sys.argv) > 5 else None
med = st.median
gm = lambda xs: math.exp(sum(math.log(x) for x in xs) / len(xs))
B = {r["problem"]: r for r in csv.DictReader(open(base))}
G = {r["problem"]: r["group"] for r in csv.DictReader(open(grp))}
def load(d):
    R = collections.defaultdict(list)
    for f in glob.glob(d + "/*.json"):
        r = json.load(open(f)); R[r["name"]].append(r)
    return R
R = load(t8)
N = {}
for p, rs in R.items():
    if p not in B: continue
    aa = [r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs if "mplcp#2" in r["times"]]
    comp = collections.defaultdict(list)
    for r in rs:
        for k, v in r["times"].items():
            if k not in ("mplcp", "mplcp#2"):
                comp[k].append(r["times"]["mplcp"] / v)
    cm = {k: med(v) for k, v in comp.items()}
    valid = {k: v for k, v in cm.items() if not (p.startswith("masses") and k == "parametric_daqp")}
    b = max(valid, key=valid.get)
    regs = collections.defaultdict(set)
    for r in rs:
        for k, v in r["regions"].items(): regs[k.split("#")[0]].add(int(v))
    N[p] = dict(r=valid[b], b=b, lo=min(comp[b]), hi=max(comp[b]), aa=med(aa), aalo=min(aa), aahi=max(aa), n=len(comp[b]), cm=cm, comp=comp,
                ms=med([r["times"]["mplcp"] for r in rs]), regs={k: sorted(v) for k, v in regs.items()},
                nodes=sorted({r["node"] for r in rs}), loads=[r["load0"] for r in rs] + [r["load1"] for r in rs], rs=rs)
old = {p: float(B[p]["ratio2"]) for p in B}
new = {p: (N[p]["r"] if p in N else old[p]) for p in B}
src = {p: ("gs8" if p in N else "carried") for p in B}
ABOVE = [p for p in B if old[p] > 0.7]
GUARD = [p for p in B if 0.65 <= old[p] <= 0.7]
CTRL = [p for p in N if p not in ABOVE and p not in GUARD]
miss = [p for p in ABOVE + GUARD if p not in N]
if miss:
    print('WARNING not re-timed:', miss, file=sys.stderr)
    ABOVE = [p for p in ABOVE if p in N]; GUARD = [p for p in GUARD if p in N]
cut = lambda r: max(0.0, 1 - 0.7 / r)
L = []
def P(*a): L.append(" ".join(str(x) for x in a))
def tab(head, rows, al):
    P(); P("| " + " | ".join(head) + " |"); P("|" + "|".join("---:" if a == "r" else "---" for a in al) + "|")
    for r in rows: P("| " + " | ".join(str(x) for x in r) + " |")
def pbin(k, n):  # two-sided sign test, p = 0.5
    k = min(k, n - k); return min(1.0, 2 * sum(comb(n, i) for i in range(k + 1)) / 2 ** n)

# ---- headline
def counts(d):
    xs = [d[p] for p in B]
    return sum(x <= 0.7 for x in xs), sum(x <= 1 for x in xs), gm(xs), med(xs)
c7, c8 = counts(old), counts(new)
P("## Headline"); P()
tab(["", "goal status 7", "goal status 8"], [
    ["at or below 0.7 (of 111)", c7[0], c8[0]], ["at or below 1", c7[1], c8[1]], ["geometric mean", f"{c7[2]:.3f}", f"{c8[2]:.3f}"], ["median", f"{c7[3]:.3f}", f"{c8[3]:.3f}"],
    ["above 0.7", 111 - c7[0], 111 - c8[0]]], "lrr")
P(); P(f"Re-timed here: {len(N)} problems ({len(ABOVE)} above 0.7 at goal status 7, {len(GUARD)} in the guard band 0.65 to 0.7, {len(CTRL)} controls); carried: {111 - len(N)}.")
P("Still above 0.7 now:", ", ".join(f"{p} {new[p]:.3f}" for p in sorted(B, key=lambda p: -new[p]) if new[p] > 0.7))
P("Crossed to at or below 0.7:", ", ".join(f"{p} {old[p]:.3f} to {new[p]:.3f}" for p in sorted(B) if old[p] > 0.7 >= new[p]))
P("Crossed above 0.7:", ", ".join(f"{p} {old[p]:.3f} to {new[p]:.3f}" for p in sorted(B) if old[p] <= 0.7 < new[p]) or "none")
P("Above 1 now:", ", ".join(f"{p} {new[p]:.3f}" for p in sorted(B, key=lambda p: -new[p]) if new[p] > 1) or "none")

# ---- sign test and distributions
P(); P("## Per-problem change against goal status 7")
dr = {p: new[p] / old[p] for p in ABOVE}
lower = sum(x < 1 for x in dr.values()); n = len(dr)
P(f"Sign test over the {n} problems above 0.7 at goal status 7: lower now {lower}, higher {n - lower - sum(x == 1 for x in dr.values())}, two-sided p = {pbin(lower, n):.2g}; median now / before {med(dr.values()):.3f}, range {min(dr.values()):.3f} to {max(dr.values()):.3f}.")
for nm, ps in (("guard band", GUARD), ("controls", CTRL)):
    d2 = [new[p] / old[p] for p in ps]
    P(f"{nm}: median now / before {med(d2):.3f}, lower {sum(x < 1 for x in d2)} of {len(d2)}.")
# distribution test against gs7 raw tasks (same competitor)
try:
    from scipy.stats import mannwhitneyu
    have = True
except Exception:
    have = False
drows = []
for p in ABOVE + GUARD:
    if B[p]["task_ratios"] and have:
        b7 = B[p]["best2"]; a7 = [float(x) for x in B[p]["task_ratios"].split(";")]
        a8 = N[p]["comp"].get(b7)
        if a8 and len(a7) >= 3 and len(a8) >= 3:
            u = mannwhitneyu(a8, a7, alternative="two-sided")
            drows.append((p, b7, med(a7), med(a8), u.pvalue))
if drows:
    sig = [x for x in drows if x[4] < 0.05]
    P(f"Distribution test (Mann-Whitney U, per-task ratios against goal status 7's best other, {len(drows)} problems with goal-status-7 raw data and 3 or more tasks each side): {len(sig)} differ at p < 0.05 (expect about {0.05 * len(drows):.1f} by chance); of those {sum(x[3] < x[2] for x in sig)} are lower now, {sum(x[3] > x[2] for x in sig)} higher.")
    P("Higher with p < 0.05:", ", ".join(f"{x[0]} ({x[2]:.3f} to {x[3]:.3f}, p {x[4]:.3f})" for x in sig if x[3] > x[2]) or "none")

# ---- main table
def status(p):
    return "at or below 0.7" if new[p] <= 0.7 else ("within noise of 0.7" if new[p] <= 0.73 else "above 0.7")
def row(p):
    n = N[p]; w = n["b"]
    foot = " (see note)" if p in ("masses4_N3", "masses5_N3", "masses4_N4") and w == "combinatorial" else ""
    return [G.get(p, "guard" if p in GUARD else "control"), B[p]["params"], p, f"{old[p]:.3f}", f"{n['r']:.3f}", f"{n['lo']:.3f}", f"{n['hi']:.3f}", f"{n['aa']:.3f}", n["n"], f"{cut(n['r']) * 100:.1f}%", w + foot, status(p)]
H = ["group", "params", "problem", "GS7 ratio", "GS8 median", "min", "max", "A/A", "tasks", "cut to 0.7", "winner", "status"]
AL = "lrlrrrrrrrll"
P(); P("## The 64 problems above 0.7 at goal status 7"); tab(H, [row(p) for p in sorted(ABOVE, key=lambda p: -new[p])], AL)
P(); P("## Guard band (0.65 to 0.7 at goal status 7)"); tab(H, [row(p) for p in sorted(GUARD, key=lambda p: -new[p])], AL)
P(); P("## Controls"); tab(H, [row(p) for p in sorted(CTRL, key=lambda p: -new[p])], AL)

# ---- groups
P(); P("## Per group (the 64)")
rows = []
for g in "ABCD":
    ps = [p for p in ABOVE if G.get(p) == g]
    if not ps: continue
    ab = [p for p in ps if new[p] > 0.7]
    rows.append([g, len(ps), len(ab), f"{med([old[p] for p in ps]):.3f}", f"{med([new[p] for p in ps]):.3f}", f"{med([cut(old[p]) for p in ab7]) * 100:.1f}%" if (ab7 := [p for p in ps]) else "", f"{med([cut(new[p]) for p in ab]) * 100:.1f}%" if ab else "-"])
ab_all = [p for p in ABOVE if new[p] > 0.7]
rows.append(["all", len(ABOVE), len(ab_all), f"{med([old[p] for p in ABOVE]):.3f}", f"{med([new[p] for p in ABOVE]):.3f}", f"{med([cut(old[p]) for p in ABOVE]) * 100:.1f}%", f"{med([cut(new[p]) for p in ab_all]) * 100:.1f}%" if ab_all else "-"])
tab(["group", "problems", "above 0.7 now", "median ratio GS7", "median ratio GS8", "median cut to 0.7, all in group at GS7", "median cut to 0.7, those still above"], rows, "lrrrrrr")

# ---- former losers
P(); P("## The five former losers")
tab(["problem", "group", "GS7 ratio", "GS8 median", "min", "max", "A/A", "winner", "cut to 0.7"],
    [[p, G.get(p), f"{old[p]:.3f}", f"{N[p]['r']:.3f}", f"{N[p]['lo']:.3f}", f"{N[p]['hi']:.3f}", f"{N[p]['aa']:.3f}", N[p]["b"], f"{cut(N[p]['r']) * 100:.1f}%"] for p in ("pop_014", "pop_021", "pop_059", "pop_009", "pop_010")], "llrrrrrlr")

# ---- risers
P(); P("## Problems whose ratio rose (re-timed, by more than the A/A spread)")
ris = sorted([(new[p] / old[p], p) for p in N if new[p] / old[p] > 1.03], reverse=True)
P(", ".join(f"{p} {old[p]:.3f} to {new[p]:.3f} (A/A {N[p]['aa']:.3f})" for _, p in ris) or "none")

# ---- notes
aas = [N[p]["aa"] for p in N]
P(); P(f"A/A over the {len(N)} problems: median {med(aas):.3f}, range {min(aas):.3f} ({min(N, key=lambda p: N[p]['aa'])}) to {max(aas):.3f} ({max(N, key=lambda p: N[p]['aa'])}).")
nodes = collections.Counter(r["node"] for p in N for r in R[p]); loads = sorted(l for p in N for l in N[p]["loads"])
P(f"Tasks: {sum(len(R[p]) for p in N)}; nodes ({len(nodes)}): " + ", ".join(f"{k} ({v})" for k, v in sorted(nodes.items())) + f"; load at task start and end: median {med(loads):.0f}, range {loads[0]:.0f} to {loads[-1]:.0f}.")
bad = [(p, k, v) for p in N for k, v in N[p]["regs"].items() if len(v) > 1]
P("Solvers with more than one region count across the tasks of a problem:", bad or "none")
dif = [(p, k, v[0], N[p]["regs"]["mplcp"][0]) for p in N for k, v in N[p]["regs"].items() if k != "mplcp" and v != N[p]["regs"]["mplcp"]]
P(f"Solver counts differing from mplcp's on the same problem: {len(dif)}", dif)
open(out + "/tables.md", "w").write("\n".join(L) + "\n")
print("\n".join(L))

# ---- figure (vector PDF)
import matplotlib
matplotlib.use("pdf")
import matplotlib.pyplot as plt
fig, ax = plt.subplots(figsize=(5.2, 5.0))
xs = [old[p] for p in sorted(N)]; ys = [new[p] for p in sorted(N)]
col = {"A": "#1b9e77", "B": "#d95f02", "C": "#7570b3", "D": "#e7298a"}
for p in sorted(N):
    g = G.get(p)
    ax.scatter(old[p], new[p], s=16, color=col.get(g, "#666666"), marker="o" if g else "s", zorder=3)
lim = [0.3, 1.25]
ax.plot(lim, lim, color="0.5", lw=0.8, zorder=1)
ax.axhline(0.7, color="k", lw=0.8, ls="--"); ax.axvline(0.7, color="k", lw=0.8, ls="--")
for p in ("pop_014", "pop_021", "pop_059", "pop_009", "pop_010"):
    ax.annotate(p, (old[p], new[p]), textcoords="offset points", xytext=(4, -9 if p in ("pop_059", "pop_010") else 3), fontsize=6)
ax.set_xlim(lim); ax.set_ylim(lim)
ax.set_xlabel("ratio at goal status 7"); ax.set_ylabel("ratio at goal status 8 (median of tasks)")
from matplotlib.lines import Line2D
ax.legend(handles=[Line2D([], [], marker="o", ls="", color=col[g], label=f"group {g}") for g in "ABCD"] + [Line2D([], [], marker="s", ls="", color="#666666", label="guard band, controls")], fontsize=7, loc="upper left", frameon=False)
fig.tight_layout(); fig.savefig(out + "/fig_gs8.pdf")
