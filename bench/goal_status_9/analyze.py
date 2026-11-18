#!/usr/bin/env python3
"""analyze.py <gs9 time_out> <gs8_base.csv> <out dir>: tables and figure of mplcp_goal_status_9.md.
Ratio of a problem = median over its tasks of mplcp(new) / X; the best other is the X with the largest median ratio, parametric_daqp left out
on masses problems (goal status 7 and 8 definition). new/old = mplcp(new) / mplcp@old (099a51eb) within a task. Problems not re-timed keep the
goal-status-8 standing (carried). Writes tables.md and fig_gs9.pdf (vector)."""
import csv, glob, json, math, sys, collections, statistics as st
from math import comb
t9, base, out = sys.argv[1:4]
import os
HERE = os.path.dirname(os.path.abspath(__file__))
# only the records named by the manifests (name.alt.labels.json), never every file in the directory
WANT = {ln.split()[0] + "." + ln.split()[3] + "." + ln.split()[4] + ".json" for m in ("man_short.txt", "man_long.txt") for ln in open(os.path.join(HERE, m)) if ln.strip()}
med = st.median
gm = lambda xs: math.exp(sum(math.log(x) for x in xs) / len(xs))
B = {r["problem"]: r for r in csv.DictReader(open(base))}
old = {p: float(B[p]["ratio"]) for p in B}
G = {p: B[p]["group"] for p in B}
R = collections.defaultdict(list)
for f in sorted(glob.glob(t9 + "/*.json")):
    if os.path.basename(f) not in WANT: continue
    r = json.load(open(f)); R[r["name"]].append(r)
SPEC = ("mplcp", "mplcp#2", "mplcp@old")
N = {}
for p, rs in R.items():
    if p not in B: continue
    aa = [r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs if "mplcp#2" in r["times"]]
    nu = [r["times"]["mplcp"] / r["times"]["mplcp@old"] for r in rs if "mplcp@old" in r["times"]]
    comp = collections.defaultdict(list)
    for r in rs:
        for k, v in r["times"].items():
            if k not in SPEC: comp[k].append(r["times"]["mplcp"] / v)
    cm = {k: med(v) for k, v in comp.items()}
    valid = {k: v for k, v in cm.items() if not (p.startswith("masses") and k == "parametric_daqp")}
    b = max(valid, key=valid.get)
    regs = collections.defaultdict(set)
    for r in rs:
        for k, v in r["regions"].items(): regs[k.split("#")[0]].add(int(v))
    N[p] = dict(r=valid[b], b=b, lo=min(comp[b]), hi=max(comp[b]), aa=med(aa), nu=med(nu), nulo=min(nu), nuhi=max(nu), nn=len(nu), n=len(comp[b]),
                cm=cm, regs={k: sorted(v) for k, v in regs.items()}, loads=[r["load0"] for r in rs] + [r["load1"] for r in rs], rs=rs,
                regsame=all(r["regions"]["mplcp"] == r["regions"]["mplcp@old"] for r in rs if "mplcp@old" in r["regions"]))
new = {p: (N[p]["r"] if p in N else old[p]) for p in B}
miss = [p for p in B if B[p]["source"] == "gs8" and p not in N]
if miss: print("WARNING not re-timed:", miss, file=sys.stderr)
cut = lambda r: max(0.0, 1 - 0.7 / r)
L = []
def P(*a): L.append(" ".join(str(x) for x in a))
def tab(head, rows, al):
    P(); P("| " + " | ".join(head) + " |"); P("|" + "|".join("---:" if a == "r" else "---" for a in al) + "|")
    for r in rows: P("| " + " | ".join(str(x) for x in r) + " |")
def pbin(k, n):
    k = min(k, n - k); return min(1.0, 2 * sum(comb(n, i) for i in range(k + 1)) / 2 ** n)
def counts(d):
    xs = [d[p] for p in B]
    return sum(x <= 0.7 for x in xs), sum(x <= 1 for x in xs), gm(xs), med(xs)

# strict
def strict(p):
    ok = {k: v for k, v in N[p]["cm"].items() if N[p]["regs"][k][0] == N[p]["regs"]["mplcp"][0] and not (p.startswith("masses") and k == "parametric_daqp")}
    return max(ok.values()) if ok else None
srt = {p: (strict(p) if strict(p) is not None else new[p]) for p in N}
none_ok = [p for p in N if strict(p) is None]
newS = {p: (srt[p] if p in N else old[p]) for p in B}
# goal status 8 strict count (59): mplcp_goal_status_8.md, "Strict standing" line (reference must return mplcp's region count); not recomputed here
c8, c9, cS = counts(old), counts(new), counts(newS)
P("## Headline"); P()
tab(["", "goal status 8", "goal status 9"], [
    ["at or below 0.7 (of 111)", c8[0], c9[0]], ["at or below 0.7, strict", 59, cS[0]], ["at or below 1", c8[1], c9[1]],
    ["geometric mean", f"{gm(list(old.values())):.3f}", f"{c9[2]:.3f}"], ["median", f"{c8[3]:.3f}", f"{c9[3]:.3f}"], ["above 0.7", 111 - c8[0], 111 - c9[0]]], "lrr")
P(); P(f"Strict standing (the reference must return mplcp's region count; where no competitor does, the winner's ratio is kept, {len(none_ok)} problems): at or below 0.7: {cS[0]}, at or below 1: {cS[1]}, geometric mean {cS[2]:.3f}. Movers across 0.7 against the plain count: " + (", ".join(f"{p} {new[p]:.3f} to {newS[p]:.3f}" for p in N if (new[p] <= 0.7) != (newS[p] <= 0.7)) or "none") + ".")
P("Noise band: " + f"at or below 0.68: {sum(new[p] <= 0.68 for p in B)}; 0.68 to 0.70: {sum(0.68 < new[p] <= 0.7 for p in B)}; 0.70 to 0.73: {sum(0.7 < new[p] <= 0.73 for p in B)}; at or below 0.73: {sum(new[p] <= 0.73 for p in B)}.")
car = [p for p in B if p not in N]
P(f"Re-timed: {len(N)}; carried: {len(car)} (highest {max(old[p] for p in car):.3f}).")
P("Still above 0.7 now:", ", ".join(f"{p} {new[p]:.3f}" for p in sorted(B, key=lambda p: -new[p]) if new[p] > 0.7))
up = [p for p in B if old[p] > 0.7 >= new[p]]; dn = [p for p in B if old[p] <= 0.7 < new[p]]

# ---- new/old within the task
P(); P("## New against old, within the task")
nus = {p: N[p]["nu"] for p in N}
lower = sum(x < 1 for x in nus.values()); n = len(nus)
q = sorted(nus.values())
P(f"mplcp new / mplcp 099a51eb, median over each problem's tasks, over the {n} re-timed problems: median {med(q):.3f}, p10 to p90 {q[n // 10]:.3f} to {q[-1 - n // 10]:.3f}, range {q[0]:.3f} to {q[-1]:.3f}; lower on {lower}, higher on {n - lower}; two-sided sign test p = {pbin(lower, n):.2g}. Geometric mean {gm(q):.3f}.")
aat = sorted(r["times"]["mplcp"] / r["times"]["mplcp#2"] for p in N for r in N[p]["rs"] if "mplcp#2" in r["times"])
P(f"A/A over single tasks ({len(aat)}): range {aat[0]:.3f} to {aat[-1]:.3f}, p5 to p95 {aat[len(aat) // 20]:.3f} to {aat[-1 - len(aat) // 20]:.3f} (the range below is over per-problem medians).")
aas = [N[p]["aa"] for p in N]
P(f"A/A (mplcp against its own copy) over the {n} problems: median {med(aas):.3f}, range {min(aas):.3f} ({min(N, key=lambda p: N[p]['aa'])}) to {max(aas):.3f} ({max(N, key=lambda p: N[p]['aa'])}).")
for nm, f in (("ratio change gs9 / gs8 (cross-run)", lambda p: new[p] / old[p]),):
    d = [f(p) for p in N]
    P(f"{nm}: median {med(d):.3f}, lower on {sum(x < 1 for x in d)} of {n}.")
sig = [p for p in N if N[p]["nu"] < 1 and N[p]["nuhi"] < 1]
sigu = [p for p in N if N[p]["nu"] > 1 and N[p]["nulo"] > 1]
P(f"Problems where every task had new/old below 1: {len(sig)}; above 1: {len(sigu)} ({', '.join(sigu)}).")
bad = [p for p in N if not N[p]["regsame"]]
P("Region count differs between new and old mplcp on:", bad or "none")
for gname, ps in (("above 0.7 at gs8", [p for p in N if old[p] > 0.7]), ("at or below 0.7 at gs8", [p for p in N if old[p] <= 0.7])):
    d = [nus[p] for p in ps]
    P(f"{gname} ({len(ps)}): new/old median {med(d):.3f}, lower {sum(x < 1 for x in d)}.")

# ---- crossings
P(); P("## Crossings of 0.7")
def attr(p):
    pred = old[p] * N[p]["nu"]
    if p in up: return "this round" if pred <= 0.7 else "not the binary (noise, load or competitor)"
    return "this round" if pred > 0.7 else "not the binary (noise, load or competitor)"
rows = []
for p in sorted(up + dn, key=lambda p: new[p]):
    rows.append([p, G[p], B[p]["source"], f"{old[p]:.3f}", f"{new[p]:.3f}", "down" if p in up else "up", f"{N[p]['nu']:.3f}", f"{N[p]['nulo']:.3f} to {N[p]['nuhi']:.3f}", f"{old[p] * N[p]['nu']:.3f}", N[p]["b"], attr(p)])
tab(["problem", "group", "gs8 source", "gs8 ratio", "gs9 ratio", "direction", "new/old", "new/old min to max", "gs8 ratio x new/old", "winner", "attributed to"], rows, "lllrrlrrrll")
P(); P(f"Crossed to at or below 0.7: {len(up)}; crossed above 0.7: {len(dn)}. Attributed to this round's merges (gs8 ratio x within-task new/old crosses 0.7): down {sum(attr(p) == 'this round' for p in up)} of {len(up)}, up {sum(attr(p) == 'this round' for p in dn)} of {len(dn)}.")
# problems within noise of 0.7 on either side
P("Nearest to 0.7 (within 0.03): " + ", ".join(f"{p} {old[p]:.3f} to {new[p]:.3f}" for p in sorted(N, key=lambda p: new[p]) if abs(new[p] - 0.7) <= 0.03) + ".")

# ---- losers per group
P(); P("## Losers per group")
rows = []
for g in ("A", "B", "C", "D", "guard", "control", "carried"):
    ps = [p for p in B if G[p] == g]
    if not ps: continue
    l8 = sum(old[p] > 0.7 for p in ps); l9 = sum(new[p] > 0.7 for p in ps)
    rows.append([g, len(ps), l8, l9, f"{med([old[p] for p in ps]):.3f}", f"{med([new[p] for p in ps]):.3f}", f"{med([cut(new[p]) for p in ps if new[p] > 0.7]) * 100:.1f}%" if l9 else "-"])
rows.append(["all", 111, sum(old[p] > 0.7 for p in B), sum(new[p] > 0.7 for p in B), f"{med(list(old.values())):.3f}", f"{med(list(new.values())):.3f}", f"{med([cut(new[p]) for p in B if new[p] > 0.7]) * 100:.1f}%"])
tab(["group", "problems", "losers gs8", "losers gs9", "median ratio gs8", "median ratio gs9", "median cut to 0.7 of the losers"], rows, "lrrrrrr")

# ---- five former losers
P(); P("## The five former losers")
tab(["problem", "group", "gs8 ratio", "gs9 median", "min", "max", "A/A", "new/old", "winner", "cut to 0.7"],
    [[p, G[p], f"{old[p]:.3f}", f"{N[p]['r']:.3f}", f"{N[p]['lo']:.3f}", f"{N[p]['hi']:.3f}", f"{N[p]['aa']:.3f}", f"{N[p]['nu']:.3f}", N[p]["b"], f"{cut(N[p]['r']) * 100:.1f}%"] for p in ("pop_014", "pop_021", "pop_010", "pop_059", "pop_009")], "llrrrrrrlr")

# ---- full table
def status(p):
    return "at or below 0.7" if new[p] <= 0.7 else ("within noise of 0.7" if new[p] <= 0.73 else "above 0.7")
def row(p):
    n_ = N[p]; w = n_["b"]
    foot = " (see note)" if p in ("masses4_N3", "masses5_N3", "masses4_N4") and w == "combinatorial" else ""
    mi = n_["regs"][w][0] - n_["regs"]["mplcp"][0]
    return [G[p], B[p]["params"], p, f"{old[p]:.3f}", f"{n_['r']:.3f}", f"{n_['lo']:.3f}", f"{n_['hi']:.3f}", f"{n_['aa']:.3f}", f"{n_['nu']:.3f}", n_["n"], f"{cut(n_['r']) * 100:.1f}%", w + foot, -mi if mi else "", status(p)]
H = ["group", "params", "problem", "gs8 ratio", "gs9 median", "min", "max", "A/A", "new/old", "tasks", "cut to 0.7", "winner", "winner regions missing", "status"]
AL = "lrlrrrrrrrrlrl"
P(); P("## Losers now (above 0.7), largest first"); tab(H, [row(p) for p in sorted([p for p in N if new[p] > 0.7], key=lambda p: -new[p])], AL)
P(); P("## At or below 0.7, re-timed"); tab(H, [row(p) for p in sorted([p for p in N if new[p] <= 0.7], key=lambda p: -new[p])], AL)
P(); P("## Carried (31)")
tab(["problem", "group", "ratio carried", "source"], [[p, "carried", f"{old[p]:.3f}", "goal status 7 or 4"] for p in sorted(car, key=lambda p: -old[p])], "llrl")

# ---- notes
nodes = collections.Counter(r["node"] for p in N for r in R[p]); loads = sorted(l for p in N for l in N[p]["loads"])
P(); P(f"Tasks: {sum(len(R[p]) for p in N)}; nodes ({len(nodes)}): " + ", ".join(f"{k} ({v})" for k, v in sorted(nodes.items())) + f"; load at task start and end: median {med(loads):.0f}, range {loads[0]:.0f} to {loads[-1]:.0f}.")
more = [(p, k, v[0], N[p]["regs"]["mplcp"][0]) for p in N for k, v in N[p]["regs"].items() if k != "mplcp" and v[0] > N[p]["regs"]["mplcp"][0]]
P("Competitors returning more regions than mplcp:", more or "none")
fewer = [p for p in N if N[p]["regs"][N[p]["b"]][0] != N[p]["regs"]["mplcp"][0]]
P(f"Winner returns a different region count than mplcp on {len(fewer)} of {len(N)} re-timed problems.")
multi = [(p, k, v) for p in N for k, v in N[p]["regs"].items() if len(v) > 1]
P("Solvers with more than one region count across the tasks of a problem:", multi or "none")
open(out + "/tables.md", "w").write("\n".join(L) + "\n")
print("\n".join(L))

# ---- figure (vector PDF): gs8 against gs9
import matplotlib
matplotlib.use("pdf")
import matplotlib.pyplot as plt
from matplotlib.lines import Line2D
fig, ax = plt.subplots(figsize=(5.2, 5.0))
col = {"A": "#1b9e77", "B": "#d95f02", "C": "#7570b3", "D": "#e7298a"}
for p in sorted(B):
    g = G[p]
    ax.scatter(old[p], new[p], s=16, facecolors=col.get(g, "#666666") if p in N else "none", edgecolors=col.get(g, "#666666"), marker="o" if g in col else "s", linewidths=0.8, zorder=3)
lim = [0.3, 1.1]  # carried points below 0.3 (six) fall outside and are not drawn
ax.plot(lim, lim, color="0.5", lw=0.8, zorder=1)
ax.axhline(0.7, color="k", lw=0.8, ls="--"); ax.axvline(0.7, color="k", lw=0.8, ls="--")
OFF = {"pop_014": (-8, 22), "pop_021": (-44, 14), "pop_010": (-44, 6), "pop_059": (12, -8), "pop_009": (-16, -20)}
for p in OFF:
    ax.annotate(p, (old[p], new[p]), textcoords="offset points", xytext=OFF[p], fontsize=6.5, arrowprops=dict(arrowstyle="-", lw=0.5, color="0.3"))
ax.set_xlim(lim); ax.set_ylim(lim)
ax.set_xlabel("ratio at goal status 8"); ax.set_ylabel("ratio at goal status 9 (median of tasks)")
ax.legend(handles=[Line2D([], [], marker="o", ls="", color=col[g], label=f"group {g}") for g in "ABCD"] + [Line2D([], [], marker="s", ls="", color="#666666", label="guard band, controls"),
          Line2D([], [], marker="s", ls="", mfc="none", color="#666666", label="carried (open square)")], fontsize=7, loc="upper left", frameon=False)
fig.tight_layout(); fig.savefig(out + "/fig_gs9.pdf")
