#!/usr/bin/env python3
"""Tables of mplcp_goal_status_7.md.
usage: goal_status_7.py <gs7 time_out dir> <gs6 time_out dir> <results dir with mplcp_goal_status_4.md and _6.md>
Same task format and ratios as goal_status_6.py. The 111-problem standing takes goal status 6's combined ratios (the 46 re-timed
there from its table, the other 65 from goal status 4) and replaces every problem timed here (46 + 17 added + pop_045 outside the 111)."""
import glob, json, math, re, statistics as st, sys, collections

t7, t6, resd = sys.argv[1:4]
med = st.median
gm = lambda xs: math.exp(sum(math.log(x) for x in xs) / len(xs))

G4 = {}
sec = open(resd + "/mplcp_goal_status_4.md").read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        G4[c[1]] = dict(par=int(c[0]), r1=float(c[7]), r2=float(c[10]), best2=(c[5] if c[8] == "same" else c[8]), src="gs4")
assert len(G4) == 111
G6 = {p: dict(v) for p, v in G4.items()}
sec6 = open(resd + "/mplcp_goal_status_6.md").read().split("## Result: the target set")[1].split("pop_045 (not in the 111")[0]
n6 = 0
for line in sec6.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 15 and c[0].isdigit():
        G6[c[1]].update(r2=float(c[7]), e2=float(c[8]), r1=float(c[11].split()[1]), best2=c[6].split()[0], src="gs6", ms=float(c[3])); n6 += 1
assert n6 == 46, n6
T6 = [p for p in G6 if G6[p]["src"] == "gs6"]

def load_dir(d):
    R = collections.defaultdict(list)
    for f in glob.glob(d + "/*.json"):
        r = json.load(open(f)); R[r["name"]].append(r)
    return R
R = load_dir(t7); R6 = load_dir(t6)
ALL = sorted(p for p in R if p != "pop_045")
ADDED = [p for p in ALL if p not in T6]
assert len(T6) == 46 and len(ADDED) == 17, (len(T6), len(ADDED))
assert all(p in R for p in T6)

N = {}
for p in ALL + ["pop_045"]:
    rs = R[p]
    cc = lambda r: med(list(r["load_ms"].values()))
    aa = [r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs if "mplcp#2" in r["times"]]
    comp = collections.defaultdict(list)
    for r in rs:
        for k, v in r["times"].items():
            if k not in ("mplcp", "mplcp#2"):
                comp[k].append((r["times"]["mplcp"] / v, (r["times"]["mplcp"] + cc(r)) / (v + cc(r)), v))
    cm = {k: med([x[0] for x in v]) for k, v in comp.items()}
    ce = {k: med([x[1] for x in v]) for k, v in comp.items()}
    ct = {k: med([x[2] for x in v]) for k, v in comp.items()}
    masses = p.startswith("masses")
    valid = {k: v for k, v in cm.items() if not (masses and k == "parametric_daqp")}
    b1 = max(cm, key=cm.get); b2 = max(valid, key=valid.get)
    regs = collections.defaultdict(set)
    for r in rs:
        for k, v in r["regions"].items():
            regs[k.split("#")[0]].add(int(v))
    N[p] = dict(ms=med([r["times"]["mplcp"] for r in rs]), load=med([cc(r) for r in rs]), pre=med([r["presolve_ms"]["mplcp"] for r in rs]),
                aa=med(aa) if aa else float("nan"), n=len(rs), cm=cm, ce=ce, ct=ct, b1=b1, b2=b2, r1=cm[b1], r2=valid[b2], e1=ce[b1], e2=ce[b2],
                regs={k: sorted(v) for k, v in regs.items()}, nodes=sorted({r["node"] for r in rs}), loads=[r["load0"] for r in rs] + [r["load1"] for r in rs])

def verdict(x):
    return "below" if x < 0.93 else ("within noise" if x <= 1.07 else "above")
def tab(rows, head, align):
    print(); print("| " + " | ".join(head) + " |"); print("|" + "|".join(("---:" if a == "r" else "---") for a in align) + "|")
    for r in rows: print("| " + " | ".join(str(x) for x in r) + " |")

# ratio before: goal status 6 value (46 re-timed there) or goal status 4 (stored)
PREV = {p: G6[p]["r2"] for p in G6}
SRC = {p: ("GS6" if p in T6 else "GS4") for p in G6}

print("tasks:", sum(len(R[p]) for p in N), "problems:", len(N), "(46 + 17 added + pop_045)")
for title, ps in (("46 problems re-timed in goal status 6", T6), ("17 added problems (not re-timed in goal status 6)", ADDED)):
    print("\n### Per problem:", title)
    rows = []
    for p in sorted(ps, key=lambda p: (G6[p]["par"], p)):
        n = N[p]
        others = ", ".join(f"{k} {v:.3f}" for k, v in sorted(n["cm"].items(), key=lambda kv: -kv[1]) if k != n["b2"])
        rows.append([G6[p]["par"], p, n["regs"]["mplcp"][0], f"{n['ms']:.2f}", f"{n['load']:.2f}", f"{n['b2']} {n['ct'][n['b2']]:.2f}", f"{n['r2']:.3f}", f"{n['e2']:.3f}",
                     f"{PREV[p]:.3f} ({SRC[p]})", f"{n['r2']/PREV[p]:.3f}", f"{n['b1']} {n['r1']:.3f}", others, n["n"], f"{n['aa']:.3f}"])
    tab(rows, ["params", "problem", "regions", "mplcp solve ms", "load ms", "best other (2), solve ms", "solve ratio (2)", "end-to-end ratio (2)", "before (source)", "now / before", "best other (1), ratio (1)", "other competitors (solve ratio)", "tasks", "A/A"], "rlrrrlrrrrlrlr".replace("l", "l"))
n = N["pop_045"]
print("\n### pop_045 (not in the 111)")
print(f"mplcp solve {n['ms']:.3f} ms, load {n['load']:.2f} ms; solve ratios " + ", ".join(f"{k} {v:.3f}" for k, v in sorted(n['cm'].items(), key=lambda kv: -kv[1])) + "; end to end " + ", ".join(f"{k} {v:.3f}" for k, v in sorted(n['ce'].items(), key=lambda kv: -kv[1])) + f"; A/A {n['aa']:.3f}; tasks {n['n']}; regions {n['regs']}")

aas = [N[p]["aa"] for p in ALL]
lo = min(ALL, key=lambda p: N[p]["aa"]); hi = max(ALL, key=lambda p: N[p]["aa"])
print(f"\nA/A over the {len(ALL)} problems (solve): median {med(aas):.3f}, range {min(aas):.3f} ({lo}) to {max(aas):.3f} ({hi}); outside 0.95 to 1.05:", [(p, round(N[p]['aa'], 3)) for p in ALL if not 0.95 <= N[p]["aa"] <= 1.05])
for nm, ps in (("46", T6), ("17 added", ADDED), ("63", ALL)):
    for key, k in (("r2", "(2) solve"), ("e2", "(2) end to end"), ("r1", "(1) solve")):
        xs = [N[p][key] for p in ps]
        old = [PREV[p] for p in ps] if key == "r2" else None
        print(f"{nm} {k}: at or below 1: {sum(x <= 1 for x in xs)} of {len(xs)}; below 0.93: {sum(x < 0.93 for x in xs)}; geometric mean {gm(xs):.3f}; median {med(xs):.3f}" + (f"; before: geometric mean {gm(old):.3f}, median {med(old):.3f}, at or below 1: {sum(x <= 1 for x in old)}" if old else ""))

def tmed(Rd, p, lab):
    v = [r["times"][lab] for r in Rd.get(p, []) if lab in r["times"]]
    return med(v) if v else None
cr = collections.defaultdict(list)
for p in T6:
    for lab in ["mplcp", "graph", "combinatorial", "combinatorial_graph", "parametric_daqp"]:
        a, b = tmed(R, p, lab), tmed(R6, p, lab)
        if a and b: cr[lab].append((a / b, p))
print("\n### Cross-run, this run against goal status 6 (46 problems)")
rows = []
for lab, v in cr.items():
    xs = [x[0] for x in v]
    rows.append([lab, len(xs), f"{med(xs):.3f}", f"{min(xs):.3f} ({min(v)[1]})", f"{max(xs):.3f} ({max(v)[1]})"])
tab(rows, ["solver", "problems", "median now / GS6", "min", "max"], "lrrll")
dr = {p: N[p]["r2"] / G6[p]["r2"] for p in T6}
print(f"ratio (2) now / GS6 over the 46: median {med(list(dr.values())):.3f}, range {min(dr.values()):.3f} to {max(dr.values()):.3f}; |change| above 0.07:", sorted([(p, round(x, 3)) for p, x in dr.items() if abs(x - 1) > 0.07], key=lambda t: t[1]))
print("changes of 0.04 or more:", sorted([(p, round(x, 3)) for p, x in dr.items() if abs(x - 1) >= 0.04], key=lambda t: t[1]))
mpr = {p: tmed(R, p, "mplcp") / tmed(R6, p, "mplcp") for p in T6}
print("mplcp solve time now / GS6, sorted:", sorted([(p, round(x, 3)) for p, x in mpr.items()], key=lambda t: t[1]))

print("\n### Region counts against goal status 6")
tot = 0; diffs = []
for p in T6:
    for k, v in N[p]["regs"].items():
        old = {int(vv) for r in R6.get(p, []) for kk, vv in r["regions"].items() if kk.split("#")[0] == k}
        if old:
            tot += 1
            if sorted(old) != v: diffs.append((p, k, sorted(old), v))
print(f"pairs compared: {tot}; differing: {len(diffs)}", diffs)
xs = [(p, k, v[0], N[p]["regs"]["mplcp"][0]) for p in ALL + ["pop_045"] for k, v in N[p]["regs"].items() if k != "mplcp" and v != N[p]["regs"]["mplcp"]]
print(f"solver counts differing from mplcp's on the same problem: {len(xs)}", xs)
print("pairs with more than one count across tasks:", [(p, k, v) for p in N for k, v in N[p]["regs"].items() if len(v) > 1])

# combined standing
C = {p: dict(par=G6[p]["par"], r1=N[p]["r1"] if p in N else G6[p]["r1"], r2=N[p]["r2"] if p in N else G6[p]["r2"], best=N[p]["b2"] if p in N else G6[p]["best2"]) for p in G6}
RET = set(ALL)
print("\n### Combined standing (111)")
for key, nm in (("r1", "(1)"), ("r2", "(2)")):
    xs = [C[p][key] for p in C]; old = [G6[p][key] for p in G6]; o4 = [G4[p][key] for p in G4]
    print(f"- comparison {nm}: at or below 1: {sum(x <= 1 for x in xs)} of 111 (GS6 {sum(x <= 1 for x in old)}, GS4 {sum(x <= 1 for x in o4)}); at or below 1.07: {sum(x <= 1.07 for x in xs)} (GS6 {sum(x <= 1.07 for x in old)}); below 0.93: {sum(x < 0.93 for x in xs)} (GS6 {sum(x < 0.93 for x in old)}); geometric mean {gm(xs):.3f} (GS6 {gm(old):.3f}, GS4 {gm(o4):.3f}); median {med(xs):.3f} (GS6 {med(old):.3f})")
PARS = sorted({G6[p]["par"] for p in G6})
rows = []
for par in PARS + ["all"]:
    ps = [p for p in G6 if par == "all" or G6[p]["par"] == par]
    x2 = [C[p]["r2"] for p in ps]; o2 = [G6[p]["r2"] for p in ps]; x1 = [C[p]["r1"] for p in ps]; o1 = [G6[p]["r1"] for p in ps]
    w = max(ps, key=lambda p: C[p]["r2"])
    rows.append([par, len(ps), sum(p in RET for p in ps), f"{med(x2):.3f}", f"{med(o2):.3f}", f"{gm(x2):.3f}", f"{gm(o2):.3f}", sum(x > 1 for x in x2), sum(x > 1 for x in o2), f"{med(x1):.3f}", f"{med(o1):.3f}", f"{w} ({C[w]['r2']:.2f}, {C[w]['best']})"])
tab(rows, ["params", "problems", "re-timed", "median ratio (2)", "GS6 median (2)", "geometric mean (2)", "GS6 geometric mean", "above 1 (2)", "GS6 above 1", "median ratio (1)", "GS6 median (1)", "worst problem (2)"], "rrrrrrrrrrrl")

print("\n### Above 1.0 (2), whole 111")
rows = []
for p in sorted([p for p in C if C[p]["r2"] > 1.0], key=lambda p: -C[p]["r2"]):
    n = N.get(p)
    rows.append([C[p]["par"], p, f"{n['regs']['mplcp'][0]}" if n else "", f"{n['ms']:.2f}" if n else "", C[p]["best"], f"{C[p]['r2']:.3f}", f"{n['e2']:.3f}" if n else "", f"{G6[p]['r2']:.3f} ({SRC[p]})", f"{n['aa']:.3f}" if n else "", verdict(C[p]["r2"])])
tab(rows, ["params", "problem", "regions", "mplcp ms", "best complete", "solve ratio (2)", "end-to-end ratio (2)", "GS6 ratio (2)", "A/A", "verdict"], "rlrrlrrrrl")
print("\nabove 1.07 (2):", [(p, round(C[p]["r2"], 3)) for p in C if C[p]["r2"] > 1.07])
print("above 1 (1):", [(p, round(C[p]["r1"], 3)) for p in C if C[p]["r1"] > 1.0])
print("above 1 (1) re-timed in GS6 or now (best other any):", sorted([(p, round(C[p]["r1"], 3), SRC[p]) for p in C if C[p]["r1"] > 1.0], key=lambda t: -t[1]))
print("problems that were above 1 in GS6 (2):", sorted([(p, round(G6[p]["r2"], 3), round(C[p]["r2"], 3)) for p in G6 if G6[p]["r2"] > 1.0]))
print("problems above 0.93 now (2):", sorted([(p, round(C[p]["r2"], 3)) for p in C if C[p]["r2"] >= 0.93], key=lambda t: -t[1]))
print("load share median:", round(med([N[p]["load"] / (N[p]["load"] + N[p]["ms"]) for p in ALL]), 3))
nodes = collections.Counter(r["node"] for p in N for r in R[p])
loads = sorted(l for p in N for l in N[p]["loads"])
print(f"\nNodes ({len(nodes)}): " + ", ".join(f"{k} ({v})" for k, v in sorted(nodes.items())))
print(f"Load average at task start and end: median {med(loads):.0f}, range {loads[0]:.0f} to {loads[-1]:.0f}")
