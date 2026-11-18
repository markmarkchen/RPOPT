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

# ---- sign test (rows measured at goal status 7 only) and paired-by-run comparisons
P(); P("## Per-problem change against goal status 7")
MEAS = [p for p in ABOVE if B[p]["source"] == "gs7"]
dr = {p: new[p] / old[p] for p in MEAS}
lower = sum(x < 1 for x in dr.values()); n = len(dr)
P(f"Sign test over the {n} problems above 0.7 whose goal-status-7 ratio was measured there (the other {len(ABOVE) - n} carry goal-status-4 baselines): lower now {lower}, higher {n - lower}, two-sided p = {pbin(lower, n):.2g}; median now / before {med(dr.values()):.3f}, range {min(dr.values()):.3f} to {max(dr.values()):.3f}. Higher: " + ", ".join(f"{p} {old[p]:.3f} to {new[p]:.3f}" for p in MEAS if dr[p] >= 1) + ".")
P("The p-value treats the two runs as independent samples with different nodes and loads; it shows direction, not a significance level for the three changes. A real p-value needs old and new binaries paired in the same task.")
dr_all = {p: new[p] / old[p] for p in ABOVE}
P(f"All 64 (ten with goal-status-4 baselines): lower {sum(x < 1 for x in dr_all.values())}, median now / before {med(dr_all.values()):.3f}.")
for nm, ps in (("guard band", GUARD), ("controls", CTRL)):
    d2 = [new[p] / old[p] for p in ps]
    P(f"{nm}: median now / before {med(d2):.3f}, lower {sum(x < 1 for x in d2)} of {len(d2)}.")
# competitor-unchanged versus mplcp-fell, from the raw tasks of both runs
if t7:
    R7 = load(t7)
    both = [p for p in N if p in R7]
    cr, mr = [], []
    for p in both:
        m8, m7 = med([r["times"]["mplcp"] for r in R[p]]), med([r["times"]["mplcp"] for r in R7[p]])
        mr.append((m8 / m7, p))
        for k in N[p]["comp"]:
            t8c = [r["times"][k] for r in R[p] if k in r["times"]]; t7c = [r["times"][k] for r in R7[p] if k in r["times"]]
            if t8c and t7c: cr.append(med(t8c) / med(t7c))
    q = sorted(cr)
    P(f"Raw data in both runs: {len(both)} problems. Competitor times now / goal status 7 ({len(cr)} competitor-problem pairs): median {med(cr):.3f}, p10 to p90 {q[len(q) // 10]:.3f} to {q[-1 - len(q) // 10]:.3f}. mplcp time now / before: median {med([x[0] for x in mr]):.3f}, fell on {sum(x[0] < 1 for x in mr)} of {len(mr)}.")
    flo = [p for p in GUARD + CTRL if B[p]["source"] == "gs7"]
    fr = [new[p] / old[p] for p in flo]
    P(f"Floor from the {len(flo)} re-timed goal-status-7 non-losers ({', '.join(flo)}): now / before {min(fr):.3f} to {max(fr):.3f}, median {med(fr):.3f}.")
# completeness: regions of the winner against mplcp's
def cmp_(p):
    return str(p) + " " + str(N[p]["regs"][N[p]["b"]][0]) + " vs " + str(N[p]["regs"]["mplcp"][0])
def miss(p):
    w = N[p]["b"]; return N[p]["regs"]["mplcp"][0] - N[p]["regs"][w][0]
nm_all = [p for p in N if miss(p) != 0]
P(f"Winner returns a different region count than mplcp on {len(nm_all)} of {len(N)} re-timed problems; fewer on {sum(miss(p) > 0 for p in N)}, more on {sum(miss(p) < 0 for p in N)} ({', '.join(cmp_(p) for p in N if miss(p) < 0)}).")
more = [(p, k, v[0], N[p]["regs"]["mplcp"][0]) for p in N for k, v in N[p]["regs"].items() if k != "mplcp" and v[0] > N[p]["regs"]["mplcp"][0]]
P("Competitors returning more regions than mplcp (not necessarily the winner):", more or "none")
# strict: the winner must return mplcp's count; else the best of the competitors that does
def strict(p):
    ok = {k: v for k, v in N[p]["cm"].items() if N[p]["regs"][k][0] == N[p]["regs"]["mplcp"][0] and not (p.startswith("masses") and k == "parametric_daqp")}
    return max(ok.values()) if ok else None
srt = {p: (strict(p) if strict(p) is not None else new[p]) for p in N}
none_ok = [p for p in N if strict(p) is None]
newS = {p: (srt[p] if p in N else old[p]) for p in B}
P(f"Strict standing (the reference must return mplcp's region count; where no competitor does, the winner's ratio is kept, {len(none_ok)} problems: {', '.join(none_ok)}): at or below 0.7: {sum(newS[p] <= 0.7 for p in B)}, at or below 1: {sum(newS[p] <= 1 for p in B)}, geometric mean {gm(list(newS.values())):.3f}. Movers across 0.7 against the plain count: " + ", ".join(f"{p} {new[p]:.3f} to {newS[p]:.3f}" for p in N if (new[p] <= 0.7) != (newS[p] <= 0.7)) + ".")
P("Noise band: " + f"at or below 0.68: {sum(new[p] <= 0.68 for p in B)}; 0.683 to 0.698: {sum(0.68 < new[p] <= 0.7 for p in B)}; 0.705 to 0.722: {sum(0.7 < new[p] <= 0.73 for p in B)}; at or below 0.73: {sum(new[p] <= 0.73 for p in B)}.")
car = [p for p in B if p not in N]
ret4 = [p for p in N if B[p]["source"] == "gs4"]
P(f"Carried rows: {len(car)}, highest {max(old[p] for p in car):.3f}. Re-timed rows that had goal-status-4 baselines: {len(ret4)}, now / before median {med([new[p] / old[p] for p in ret4]):.3f}, range {min(new[p] / old[p] for p in ret4):.3f} to {max(new[p] / old[p] for p in ret4):.3f}. Geometric mean and median if the carried rows fell like that median: {gm([new[p] if p in N else old[p] * med([new[q] / old[q] for q in ret4]) for p in B]):.3f} and {med([new[p] if p in N else old[p] * med([new[q] / old[q] for q in ret4]) for p in B]):.3f}.")
cross = [p for p in B if old[p] > 0.7 >= new[p]]
P("Crossings with goal-status-4 baselines: " + ", ".join(p for p in cross if B[p]["source"] == "gs4") + "; measured baseline: " + ", ".join(p for p in cross if B[p]["source"] == "gs7") + ".")
P("Single-competitor rows among the crossings: " + ", ".join(f"{p} ({', '.join(N[p]['cm'])})" for p in cross if len(N[p]["cm"]) == 1) + ".")

# ---- main table
def status(p):
    return "at or below 0.7" if new[p] <= 0.7 else ("within noise of 0.7" if new[p] <= 0.73 else "above 0.7")
def row(p):
    n = N[p]; w = n["b"]
    foot = " (see note)" if p in ("masses4_N3", "masses5_N3", "masses4_N4") and w == "combinatorial" else ""
    return [G.get(p, "guard" if p in GUARD else "control"), B[p]["params"], p, f"{old[p]:.3f}", f"{n['r']:.3f}", f"{n['lo']:.3f}", f"{n['hi']:.3f}", f"{n['aa']:.3f}", n["n"], f"{cut(n['r']) * 100:.1f}%", w + foot, miss(p) if miss(p) else "", status(p)]
H = ["group", "params", "problem", "GS7 ratio", "GS8 median", "min", "max", "A/A", "tasks", "cut to 0.7", "winner", "winner regions missing", "status"]
AL = "lrlrrrrrrrlrl"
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
LABEL_OFF = {"pop_014": (-6, 30), "pop_021": (-44, 14), "pop_010": (-44, 8), "pop_059": (14, -4), "pop_009": (-16, -20)}
for p in ("pop_014", "pop_021", "pop_059", "pop_009", "pop_010"):
    ax.annotate(p, (old[p], new[p]), textcoords="offset points", xytext=LABEL_OFF[p], fontsize=6.5, arrowprops=dict(arrowstyle="-", lw=0.5, color="0.3"))
ax.set_xlim(lim); ax.set_ylim(lim)
ax.set_xlabel("ratio at goal status 7"); ax.set_ylabel("ratio at goal status 8 (median of tasks)")
from matplotlib.lines import Line2D
ax.legend(handles=[Line2D([], [], marker="o", ls="", color=col[g], label=f"group {g}") for g in "ABCD"] + [Line2D([], [], marker="s", ls="", color="#666666", label="guard band, controls")], fontsize=7, loc="upper left", frameon=False)
fig.tight_layout(); fig.savefig(out + "/fig_gs8.pdf")
