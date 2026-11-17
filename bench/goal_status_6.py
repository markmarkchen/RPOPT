#!/usr/bin/env python3
"""Tables of mplcp_goal_status_6.md.
usage: goal_status_6.py <gs6 time_out dir> <gs5 time_out dir> <results dir with mplcp_goal_status_4.md and _5.md>
Each timing task runs mplcp, an mplcp copy (A/A) and the competitors in shuffled order (short problems), or one pair
(mplcp, X) (problems above 5 s). Per task and competitor X: solve-only ratio = mplcp solve / X solve; end-to-end ratio =
(c + mplcp solve) / (c + X solve), where c is the construction of the program (JSON, rows, presolve; the same code for every
solver), taken as the median of the load times of the task's processes (a single load is a cold, noisy sample). The ratio of a problem against X is the median over its tasks; the best other is the X with the largest
ratio ((2) leaves parametric_daqp out on the masses problems). Standing ratios use solve-only so that they stay comparable
with goal status 5 and 4 (which timed solves only)."""
import glob, json, math, re, statistics as st, sys, collections

t6, t5, resd = sys.argv[1:4]
med = st.median
gm = lambda xs: math.exp(sum(math.log(x) for x in xs) / len(xs))

# goal status 4 and goal status 5 ratios of the 111 problems
G4 = {}
sec = open(resd + "/mplcp_goal_status_4.md").read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        G4[c[1]] = dict(par=int(c[0]), r1=float(c[7]), r2=float(c[10]), best2=(c[5] if c[8] == "same" else c[8]))
assert len(G4) == 111
G5 = {p: dict(v, src="gs4") for p, v in G4.items()}
sec5 = open(resd + "/mplcp_goal_status_5.md").read().split("## Result: the target set")[1].split(": median")[0]
n5 = 0
for line in sec5.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 13 and c[0].isdigit():
        p = c[1]; G5[p].update(r2=float(c[6]), r1=float(c[9]), best2=c[5].split()[1], src="gs5", ms=float(c[3]), reg=int(c[2]), aa=float(c[12])); n5 += 1
assert n5 == 46, n5
TARGET = [p for p in G5 if G5[p]["src"] == "gs5"]

def load_dir(d):
    R = collections.defaultdict(list)
    for f in glob.glob(d + "/*.json"):
        r = json.load(open(f))
        R[r["name"]].append(r)
    return R
R = load_dir(t6); R5 = load_dir(t5)
missing = [p for p in TARGET + ["pop_045"] if p not in R]
assert not missing, missing

N = {}
for p in TARGET + ["pop_045"]:
    rs = R[p]
    mp = [r["times"]["mplcp"] for r in rs]
    cc = lambda r: med(list(r["load_ms"].values()))      # construction of this task: median over its processes (same program, same code)
    mpl = [cc(r) for r in rs]
    pre = [r["presolve_ms"]["mplcp"] for r in rs]
    aa = [r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs if "mplcp#2" in r["times"]]
    aae = [(r["times"]["mplcp"] + cc(r)) / (r["times"]["mplcp#2"] + cc(r)) for r in rs if "mplcp#2" in r["times"]]
    comp = collections.defaultdict(list)
    for r in rs:
        for k, v in r["times"].items():
            if k not in ("mplcp", "mplcp#2"):
                comp[k].append((r["times"]["mplcp"] / v, (r["times"]["mplcp"] + cc(r)) / (v + cc(r)), v))
    cm = {k: med([x[0] for x in v]) for k, v in comp.items()}     # solve-only
    ce = {k: med([x[1] for x in v]) for k, v in comp.items()}     # end to end
    ct = {k: med([x[2] for x in v]) for k, v in comp.items()}
    masses = p.startswith("masses")
    valid = {k: v for k, v in cm.items() if not (masses and k == "parametric_daqp")}
    b1 = max(cm, key=cm.get); b2 = max(valid, key=valid.get)
    # region counts per solver over tasks
    regs = collections.defaultdict(set)
    for r in rs:
        for k, v in r["regions"].items():
            regs[k.split("#")[0]].add(int(v))
    N[p] = dict(ms=med(mp), load=med(mpl), pre=med(pre), aa=med(aa) if aa else float("nan"), aae=med(aae) if aae else float("nan"), n=len(rs),
                cm=cm, ce=ce, ct=ct, b1=b1, b2=b2, r1=cm[b1], r2=valid[b2], e1=ce[b1], e2=ce[b2], regs={k: sorted(v) for k, v in regs.items()},
                nodes=sorted({r["node"] for r in rs}), loads=[r["load0"] for r in rs] + [r["load1"] for r in rs])


def verdict(x):
    return "below" if x < 0.93 else ("within noise" if x <= 1.07 else "above")

def tab(rows, head, align):
    print()
    print("| " + " | ".join(head) + " |")
    print("|" + "|".join(("---:" if a == "r" else "---") for a in align) + "|")
    for r in rows:
        print("| " + " | ".join(str(x) for x in r) + " |")

print("tasks:", sum(len(R[p]) for p in N), "problems:", len(N))
print("\n### Per problem")
rows = []
for p in sorted(TARGET, key=lambda p: (G5[p]["par"], p)):
    n = N[p]; g = G5[p]
    others = ", ".join(f"{k} {v:.3f}" for k, v in sorted(n["cm"].items(), key=lambda kv: -kv[1]) if k != n["b2"])
    rows.append([g["par"], p, n["regs"]["mplcp"][0], f"{n['ms']:.2f}", f"{n['load']:.2f}", f"{n['pre']:.3f}", f"{n['b2']} {n['ct'][n['b2']]:.2f}", f"{n['r2']:.3f}", f"{n['e2']:.3f}",
                 f"{g['r2']:.3f}", f"{n['r2']/g['r2']:.3f}", f"{n['b1']} {n['r1']:.3f}", others, n["n"], f"{n['aa']:.3f}"])
tab(rows, ["params", "problem", "regions", "mplcp solve ms", "load ms", "presolve ms", "best other (2), solve ms", "solve ratio (2)", "end-to-end ratio (2)", "GS5 ratio (2)", "change vs GS5", "best other (1), ratio (1)", "other competitors (solve ratio)", "tasks", "A/A"],
    "rlrrrrlrrrrrlrr".replace("l", "l"))
print("\n### pop_045 (not in the 111)")
n = N["pop_045"]
print(f"mplcp solve {n['ms']:.3f} ms, load {n['load']:.2f} ms, presolve {n['pre']:.3f} ms; solve ratios " + ", ".join(f"{k} {v:.3f}" for k, v in sorted(n['cm'].items(), key=lambda kv: -kv[1])) + "; end-to-end " + ", ".join(f"{k} {v:.3f}" for k, v in sorted(n['ce'].items(), key=lambda kv: -kv[1])) + f"; A/A {n['aa']:.3f}; tasks {n['n']}; regions {n['regs']}")

aas = [N[p]["aa"] for p in TARGET]; aae = [N[p]["aae"] for p in TARGET]
lo = min(TARGET, key=lambda p: N[p]["aa"]); hi = max(TARGET, key=lambda p: N[p]["aa"])
print(f"\nA/A over the target set (solve): median {med(aas):.3f}, range {min(aas):.3f} ({lo}) to {max(aas):.3f} ({hi}); end to end: median {med(aae):.3f}, range {min(aae):.3f} to {max(aae):.3f}")
print("A/A outside 0.95 to 1.05:", [(p, round(N[p]["aa"], 3)) for p in TARGET if not 0.95 <= N[p]["aa"] <= 1.05])
for key, nm in (("r2", "(2) solve"), ("r1", "(1) solve"), ("e2", "(2) end to end"), ("e1", "(1) end to end")):
    xs = [N[p][key] for p in TARGET]
    old = [G5[p]["r2" if key[1] == "2" else "r1"] for p in TARGET]
    print(f"Target set {nm}: at or below 1: {sum(x <= 1 for x in xs)} of {len(xs)} (GS5 {sum(x <= 1 for x in old)}); at or below 1.07: {sum(x <= 1.07 for x in xs)} (GS5 {sum(x <= 1.07 for x in old)}); below 0.93: {sum(x < 0.93 for x in xs)} (GS5 {sum(x < 0.93 for x in old)}); geometric mean {gm(xs):.3f} (GS5 {gm(old):.3f}); median {med(xs):.3f} (GS5 {med(old):.3f})")

# cross-run: this run against goal status 5, per problem and solver (median over tasks, then ratio of medians)
def tmed(Rd, p, lab):
    v = [r["times"][lab] for r in Rd.get(p, []) if lab in r["times"]]
    return med(v) if v else None
cr = collections.defaultdict(list)
for p in TARGET:
    for lab in ["mplcp", "graph", "combinatorial", "combinatorial_graph", "parametric_daqp"]:
        a, b = tmed(R, p, lab), tmed(R5, p, lab)
        if a and b:
            cr[lab].append((a / b, p))
print("\n### Cross-run: median solve time now / goal status 5, per solver")
rows = []
for lab, v in cr.items():
    xs = [x[0] for x in v]
    rows.append([lab, len(xs), f"{med(xs):.3f}", f"{min(xs):.3f} ({min(v)[1]})", f"{max(xs):.3f} ({max(v)[1]})"])
tab(rows, ["solver", "problems", "median now / GS5", "min", "max"], "lrrll")
dr = [N[p]["r2"] / G5[p]["r2"] for p in TARGET]
print(f"ratio (2) now / GS5: median {med(dr):.3f}, range {min(dr):.3f} to {max(dr):.3f}; |change| above 0.07 on {sum(abs(x-1)>0.07 for x in dr)} of {len(dr)}")

# region counts against goal status 5
print("\n### Region counts against goal status 5")
diffs = []
tot = 0
for p in TARGET:
    for k, v in N[p]["regs"].items():
        old = set()
        for r in R5.get(p, []):
            for kk, vv in r["regions"].items():
                if kk.split("#")[0] == k:
                    old.add(int(vv))
        if old:
            tot += 1
            if sorted(old) != v:
                diffs.append((p, k, sorted(old), v))
print(f"solver-problem pairs compared: {tot}; differing: {len(diffs)}")
for d in diffs: print("  ", d)
xs = [(p, k, v[0], N[p]["regs"]["mplcp"][0]) for p in list(TARGET) + ["pop_045"] for k, v in N[p]["regs"].items() if k != "mplcp" and v != N[p]["regs"]["mplcp"]]
print(f"cross-solver: solver counts differing from mplcp's on the same problem: {len(xs)}", xs)
inc = [(p, k, v) for p in list(TARGET) + ["pop_045"] for k, v in N[p]["regs"].items() if len(v) > 1]
print("pairs with more than one count across tasks:", inc)

# combined standing
C = {p: dict(par=G5[p]["par"], r1=N[p]["r1"] if p in N and p in TARGET else G5[p]["r1"], r2=N[p]["r2"] if p in TARGET else G5[p]["r2"],
             best=N[p]["b2"] if p in TARGET else G5[p]["best2"]) for p in G5}
print("\n### Combined standing")
for key, nm in (("r1", "(1)"), ("r2", "(2)")):
    xs = [C[p][key] for p in C]; old = [G5[p][key] for p in G5]; o4 = [G4[p][key] for p in G4]
    print(f"- comparison {nm}: at or below 1: {sum(x <= 1 for x in xs)} of 111 (GS5 {sum(x <= 1 for x in old)}, GS4 {sum(x <= 1 for x in o4)}); at or below 1.07: {sum(x <= 1.07 for x in xs)} (GS5 {sum(x <= 1.07 for x in old)}); below 0.93: {sum(x < 0.93 for x in xs)} (GS5 {sum(x < 0.93 for x in old)}); geometric mean {gm(xs):.3f} (GS5 {gm(old):.3f}, GS4 {gm(o4):.3f}); median {med(xs):.3f} (GS5 {med(old):.3f})")
PARS = sorted({G5[p]["par"] for p in G5})
rows = []
for par in PARS + ["all"]:
    ps = [p for p in G5 if par == "all" or G5[p]["par"] == par]
    x2 = [C[p]["r2"] for p in ps]; o2 = [G5[p]["r2"] for p in ps]; x1 = [C[p]["r1"] for p in ps]; o1 = [G5[p]["r1"] for p in ps]
    w = max(ps, key=lambda p: C[p]["r2"])
    rows.append([par, len(ps), sum(p in TARGET for p in ps), f"{med(x2):.3f}", f"{med(o2):.3f}", f"{gm(x2):.3f}", f"{gm(o2):.3f}", sum(x > 1 for x in x2), sum(x > 1 for x in o2), f"{med(x1):.3f}", f"{med(o1):.3f}", f"{w} ({C[w]['r2']:.2f}, {C[w]['best']})"])
tab(rows, ["params", "problems", "re-timed", "median ratio (2)", "GS5 median (2)", "geometric mean (2)", "GS5 geometric mean", "above 1 (2)", "GS5 above 1", "median ratio (1)", "GS5 median (1)", "worst problem (2)"], "rrrrrrrrrrrl")

print("\n### Still above 1.0 (2)")
rows = []
for p in sorted([p for p in TARGET if N[p]["r2"] > 1.0], key=lambda p: -N[p]["r2"]):
    n = N[p]
    rows.append([G5[p]["par"], p, n["regs"]["mplcp"][0], f"{n['ms']:.2f}", n["b2"], f"{n['r2']:.3f}", f"{n['e2']:.3f}", f"{G5[p]['r2']:.3f}", f"{n['aa']:.3f}", verdict(n["r2"])])
tab(rows, ["params", "problem", "regions", "mplcp ms", "best complete", "solve ratio (2)", "end-to-end ratio (2)", "GS5 ratio (2)", "A/A", "verdict"], "rlrrlrrrrl")
print("\nabove 1.07 (solve):", [(p, round(N[p]["r2"], 3)) for p in TARGET if N[p]["r2"] > 1.07], "(end to end):", [(p, round(N[p]["e2"], 3)) for p in TARGET if N[p]["e2"] > 1.07])
print("\nload share: median mplcp load / (load + solve):", round(med([N[p]["load"] / (N[p]["load"] + N[p]["ms"]) for p in TARGET]), 3), "; presolve ms median", round(med([N[p]["pre"] for p in TARGET]), 3), "max", round(max(N[p]["pre"] for p in TARGET), 3))

nodes = collections.Counter(r["node"] for p in N for r in R[p])
loads = sorted(l for p in N for l in N[p]["loads"])
print(f"\nNodes ({len(nodes)}): " + ", ".join(f"{k} ({v})" for k, v in sorted(nodes.items())))
print(f"Load average at task start and end: median {med(loads):.0f}, range {loads[0]:.0f} to {loads[-1]:.0f}")
