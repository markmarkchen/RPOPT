#!/usr/bin/env python3
"""Tables of mplcp_goal_status_5.md.
usage: goal_status_5.py <goal status 4 md> <gs5 time_out dir>
Target set: problems with ratio (2) above 0.90 in goal status 4. Each timing task runs mplcp, an mplcp copy (A/A) and
the competitors in shuffled order (short problems), or one pair (mplcp, X) (problems above 5 s). The ratio of a
problem against a competitor X is the median over its tasks of mplcp / X; the best other is the competitor with the
largest such ratio, (2) leaves parametric_daqp out on the masses problems."""
import glob, json, math, re, statistics as st, sys, collections

md, tdir = sys.argv[1:3]
med = st.median
gm = lambda xs: math.exp(sum(math.log(x) for x in xs) / len(xs))

G = {}
sec = md_text = open(md).read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        G[c[1]] = dict(par=int(c[0]), reg=int(c[2]), ms=float(c[3]), best1=c[5], ref1=float(c[6]), r1=float(c[7]),
                       best2=(c[5] if c[8] == "same" else c[8]), ref2=(float(c[6]) if c[8] == "same" else float(c[9])), r2=float(c[10]), aa=float(c[11]))
assert len(G) == 111, len(G)
TARGET = [p for p in G if G[p]["r2"] > 0.90]

R = collections.defaultdict(list)
for f in glob.glob(tdir + "/*.json"):
    r = json.load(open(f))
    R[r["name"]].append(r)

N = {}
for p in TARGET:
    rs = R[p]
    mp = [r["times"]["mplcp"] for r in rs]
    aa = [r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs if "mplcp#2" in r["times"]]
    comp = collections.defaultdict(list)   # X -> list of (ratio mplcp/X, X ms)
    for r in rs:
        for k, v in r["times"].items():
            if k not in ("mplcp", "mplcp#2"):
                comp[k].append((r["times"]["mplcp"] / v, v))
    cm = {k: med([x[0] for x in v]) for k, v in comp.items()}      # ratio per competitor
    ct = {k: med([x[1] for x in v]) for k, v in comp.items()}      # competitor ms
    masses = p.startswith("masses")
    valid = {k: v for k, v in cm.items() if not (masses and k == "parametric_daqp")}
    b1 = max(cm, key=cm.get); b2 = max(valid, key=valid.get)
    N[p] = dict(ms=med(mp), aa=med(aa), n=len(rs), cm=cm, ct=ct, b1=b1, b2=b2, r1=cm[b1], r2=valid[b2],
                nodes=sorted({r["node"] for r in rs}), reg=int(rs[0]["regions"]["mplcp"]),
                loads=[r["load0"] for r in rs] + [r["load1"] for r in rs])

def verdict(x):
    return "below" if x < 0.93 else ("within noise" if x <= 1.07 else "above")

print("tasks:", sum(len(R[p]) for p in TARGET), "target problems:", len(TARGET))
print("\n### Target set, per problem (ratio = mplcp / best other, median over tasks)")
print("| params | problem | regions | mplcp ms | GS4 best other, ratio (2) | now best other (2), ms | ratio (2) | change vs GS4 | best other (1) | ratio (1) | other competitors timed (mplcp / X) | tasks | A/A median |")
print("|---:|---|---:|---:|---|---:|---:|---:|---|---:|---|---:|---:|")
for p in sorted(TARGET, key=lambda p: (G[p]["par"], p)):
    n = N[p]; g = G[p]
    others = ", ".join(f"{k} {v:.3f}" for k, v in sorted(n["cm"].items(), key=lambda kv: -kv[1]) if k != n["b2"])
    print(f"| {g['par']} | {p} | {n['reg']} | {n['ms']:.2f} | {g['best2']} {g['r2']:.3f} | {n['ct'][n['b2']]:.2f} {n['b2']} | {n['r2']:.3f} | {n['r2']/g['r2']:.3f} | {n['b1']} | {n['r1']:.3f} | {others} | {n['n']} | {n['aa']:.3f} |")

aas = [N[p]["aa"] for p in TARGET]
print(f"\nA/A over the target set: median {med(aas):.3f}, range {min(aas):.3f} ({min(TARGET, key=lambda p: N[p]['aa'])}) to {max(aas):.3f} ({max(TARGET, key=lambda p: N[p]['aa'])})")
for key, nm in (("r2", "(2)"), ("r1", "(1)")):
    xs = [N[p][key] for p in TARGET]
    old = [G[p][key] for p in TARGET]
    print(f"\nTarget set, comparison {nm}: at or below 1: {sum(x <= 1 for x in xs)} of {len(xs)} (GS4: {sum(x <= 1 for x in old)}); at or below 1.07: {sum(x <= 1.07 for x in xs)} (GS4: {sum(x <= 1.07 for x in old)}); "
          f"below 0.93: {sum(x < 0.93 for x in xs)} (GS4: {sum(x < 0.93 for x in old)}); geometric mean {gm(xs):.3f} (GS4 {gm(old):.3f}); median {med(xs):.3f} (GS4 {med(old):.3f})")

# combined standing
C = {}
for p in G:
    C[p] = dict(par=G[p]["par"], r1=N[p]["r1"] if p in N else G[p]["r1"], r2=N[p]["r2"] if p in N else G[p]["r2"], src="gs5" if p in N else "gs4")
print("\n### Combined standing (111 problems; the 46 target problems from this run, the other 65 from goal status 4)")
for key, nm in (("r1", "(1)"), ("r2", "(2)")):
    xs = [C[p][key] for p in C]; old = [G[p][key] for p in G]
    print(f"- comparison {nm}: at or below 1: {sum(x <= 1 for x in xs)} of 111 (GS4 {sum(x <= 1 for x in old)}); at or below 1.07: {sum(x <= 1.07 for x in xs)} (GS4 {sum(x <= 1.07 for x in old)}); below 0.93: {sum(x < 0.93 for x in xs)} (GS4 {sum(x < 0.93 for x in old)}); geometric mean {gm(xs):.3f} (GS4 {gm(old):.3f})")
PARS = sorted({G[p]["par"] for p in G})
print("\n| params | problems | in target set | median ratio (2), combined | GS4 median (2) | geometric mean (2), combined | GS4 geometric mean | above 1 (2), combined | GS4 above 1 | median ratio (1), combined | GS4 median (1) | worst problem (2) |")
print("|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|")
for par in PARS + ["all"]:
    ps = [p for p in G if par == "all" or G[p]["par"] == par]
    x2 = [C[p]["r2"] for p in ps]; o2 = [G[p]["r2"] for p in ps]; x1 = [C[p]["r1"] for p in ps]; o1 = [G[p]["r1"] for p in ps]
    w = max(ps, key=lambda p: C[p]["r2"])
    print(f"| {par} | {len(ps)} | {sum(p in N for p in ps)} | {med(x2):.3f} | {med(o2):.3f} | {gm(x2):.3f} | {gm(o2):.3f} | {sum(x > 1 for x in x2)} | {sum(x > 1 for x in o2)} | {med(x1):.3f} | {med(o1):.3f} | {w} ({C[w]['r2']:.2f}, {N[w]['b2'] if w in N else G[w]['best2']}) |")

# still above 1.0
print("\n### Still above 1.0 against the best complete-partition solver (2)")
print("| params | problem | regions | mplcp ms | best complete | ratio (2) | GS4 ratio (2) | verdict |")
print("|---:|---|---:|---:|---|---:|---:|---|")
for p in sorted([p for p in TARGET if N[p]["r2"] > 1.0], key=lambda p: -N[p]["r2"]):
    print(f"| {G[p]['par']} | {p} | {N[p]['reg']} | {N[p]['ms']:.2f} | {N[p]['b2']} | {N[p]['r2']:.3f} | {G[p]['r2']:.3f} | {verdict(N[p]['r2'])} |")
nodes = collections.Counter(n for p in N for r in R[p] for n in [r["node"]])
loads = sorted(l for p in N for l in N[p]["loads"])
print(f"\nNodes ({len(nodes)}): " + ", ".join(f"{k} ({v})" for k, v in sorted(nodes.items())))
print(f"Load average at task start and end: median {med(loads):.0f}, range {loads[0]:.0f} to {loads[-1]:.0f}")
json.dump({p: dict(N[p], g=G[p]) for p in N}, open("/tmp/gs5/N.json", "w"))
