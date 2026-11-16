#!/usr/bin/env python3
"""Tables of mplcp_goal_status_4.md.
usage: goal_status_4.py <goal status 3 md> <st4 time_out dir> <highdim2030 time_out dir>
Reads the stored reference times from the goal status 3 table (111 problems) and from the highdim2030 timing
tasks (6 mpQPs), the new mplcp times from the st4 tasks (`<problem>.<alt>.mplcp,mplcp#2.json`)."""
import glob, json, math, re, statistics as st, sys, collections

md, new_dir, hd_dir = sys.argv[1:4]
med = st.median
gm = lambda xs: math.exp(sum(math.log(x) for x in xs) / len(xs))

# ---- goal status 3 table
G = {}
for line in open(md):
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit() and not c[1].startswith("---"):
        p = c[1]
        G[p] = dict(par=int(c[0]), reg=int(c[2]), ms=float(c[3]), best1=c[5], ref1=float(c[6]), r1=float(c[7]),
                    best2=(c[5] if c[8] == "same" else c[8]), ref2=(float(c[6]) if c[8] == "same" else float(c[9])), r2=float(c[10]))
assert len(G) == 111, len(G)

# ---- new tasks
T = collections.defaultdict(list)
for f in glob.glob(new_dir + "/*.json"):
    r = json.load(open(f))
    T[r["name"]].append(r)

def summarize(n):
    rs = T[n]
    a = med([r["times"]["mplcp"] for r in rs])
    aa = med([r["times"]["mplcp"] / r["times"]["mplcp#2"] for r in rs])
    return dict(ms=a, aa=aa, reg=int(rs[0]["regions"]["mplcp"]), n=len(rs), nodes=[r["node"] for r in rs],
                loads=[r["load0"] for r in rs] + [r["load1"] for r in rs])

N = {p: summarize(p) for p in G if p in T}
missing = [p for p in G if p not in T or len(T[p]) < 3]
print("tasks per problem < 3:", missing)
for p in N:
    N[p]["r1"] = N[p]["ms"] / G[p]["ref1"]; N[p]["r2"] = N[p]["ms"] / G[p]["ref2"]
    N[p]["vs3"] = N[p]["ms"] / G[p]["ms"]

PARS = sorted({G[p]["par"] for p in G})
def table(key, label):
    print(f"\n### {label}")
    print("| params | problems | mplcp / best, geometric mean | worst problem (ratio, winner) | ratio above 1 | above 1.07 | previous (05e7aee): geometric mean, above 1, above 1.07, worst |")
    print("|---:|---:|---:|---|---:|---:|---|")
    win = "best1" if key == "r1" else "best2"
    for par in PARS + ["all"]:
        ps = [p for p in G if par == "all" or G[p]["par"] == par]
        nw = [N[p][key] for p in ps]; ol = [G[p][key] for p in ps]
        w = max(ps, key=lambda p: N[p][key]); wo = max(ps, key=lambda p: G[p][key])
        print(f"| {par} | {len(ps)} | {gm(nw):.3f} | {w} ({N[w][key]:.2f}, {G[w][win]}) | {sum(x > 1 for x in nw)} | {sum(x > 1.07 for x in nw)} | "
              f"{gm(ol):.3f}, {sum(x > 1 for x in ol)}, {sum(x > 1.07 for x in ol)}, {wo} ({G[wo][key]:.2f}) |")
    allp = list(G)
    print("at or below 1:", sum(N[p][key] <= 1 for p in allp), "(previous", str(sum(G[p][key] <= 1 for p in allp)) + ");",
          "at or below 1.07:", sum(N[p][key] <= 1.07 for p in allp), "(previous", str(sum(G[p][key] <= 1.07 for p in allp)) + ")")
    print("clearly below 0.93:", sum(N[p][key] < 0.93 for p in allp), "(previous", str(sum(G[p][key] < 0.93 for p in allp)) + ")")

table("r1", "Comparison (1)")
table("r2", "Comparison (2)")

print("\n### time against goal status 3 (geometric mean new ms / old ms)")
print("all:", f"{gm([N[p]['vs3'] for p in G]):.3f}", "; by params:",
      ", ".join(f"{par}: {gm([N[p]['vs3'] for p in G if G[p]['par']==par]):.3f}" for par in PARS))
print("faster by more than 7%:", sum(N[p]["vs3"] < 0.93 for p in G), "slower by more than 7%:", sum(N[p]["vs3"] > 1.07 for p in G))

def changes(key):
    print(f"\n### side of 1 changed, {key}")
    print("| params | problem | previous | now | direction |\n|---:|---|---:|---:|---|")
    for p in sorted(G, key=lambda p: (G[p]["par"], p)):
        o, n = G[p][key], N[p][key]
        if (o <= 1) != (n <= 1):
            d = "now below 1" if n <= 1 else "now above 1"
            if n <= 1 and n >= 0.93: d += " (within noise)"
            if n > 1 and n <= 1.07: d += " (within noise)"
            print(f"| {G[p]['par']} | {p} | {o:.3f} | {n:.3f} | {d} |")
changes("r1"); changes("r2")

print("\n### region changes")
for p in sorted(G, key=lambda p: (G[p]["par"], p)):
    if N[p]["reg"] != G[p]["reg"]:
        print(f"{p} {G[p]['reg']} to {N[p]['reg']}", end="; ")
print()

print("\n### A/A")
aa = [N[p]["aa"] for p in G]
lo = min(G, key=lambda p: N[p]["aa"]); hi = max(G, key=lambda p: N[p]["aa"])
print(f"median {med(aa):.3f}, range {N[lo]['aa']:.3f} ({lo}) to {N[hi]['aa']:.3f} ({hi})")
nodes = collections.Counter(x for p in T for r in T[p] for x in [r["node"]])
loads = [x for p in T for r in T[p] for x in (r["load0"], r["load1"])]
print(f"nodes ({len(nodes)}):", ", ".join(f"{k} ({v})" for k, v in sorted(nodes.items())))
print(f"load median {med(loads):.0f}, range {min(loads):.0f} to {max(loads):.0f}; tasks {sum(len(v) for v in T.values())}")

print("\n### problems above 1.07, (1) and (2)")
print("| params | problem | regions | mplcp ms | best other | ms | ratio (1) | best complete | ms | ratio (2) | previous ratio (1), (2) | A/A |")
print("|---:|---|---:|---:|---|---:|---:|---|---:|---:|---|---:|")
for p in sorted(G, key=lambda p: (G[p]["par"], p)):
    if N[p]["r1"] > 1.07 or N[p]["r2"] > 1.07:
        g = G[p]; n = N[p]
        print(f"| {g['par']} | {p} | {n['reg']} | {n['ms']:.2f} | {g['best1']} | {g['ref1']:.2f} | {n['r1']:.3f} | {'same' if g['best2']==g['best1'] else g['best2']} | "
              f"{'' if g['best2']==g['best1'] else format(g['ref2'], '.2f')} | {n['r2']:.3f} | {g['r1']:.3f}, {g['r2']:.3f} | {n['aa']:.3f} |")

print("\n### all problems (rows)")
for p in sorted(G, key=lambda p: (G[p]["par"], p)):
    g = G[p]; n = N[p]
    same = g["best2"] == g["best1"]
    print(f"| {g['par']} | {p} | {n['reg']} | {n['ms']:.2f} | {g['ms']:.2f} | {g['best1']} | {g['ref1']:.2f} | {n['r1']:.3f} | "
          f"{'same' if same else g['best2']} | {'' if same else format(g['ref2'], '.2f')} | {n['r2']:.3f} | {n['aa']:.3f} |")

# ---- high dimension
print("\n### highdim")
H = collections.defaultdict(lambda: collections.defaultdict(list)); HR = {}
for f in glob.glob(hd_dir + "/*.json"):
    r = json.load(open(f))
    for k, v in r["times"].items():
        if "#" not in k:
            H[r["name"]][k].append(v); HR[(r["name"], k)] = int(r["regions"][k])
HP = ["masses10_N2", "masses15_N2", "rand_t20_x5_m15_s0", "rand_t20_x5_m20_s0", "rand_t30_x5_m15_s0", "rand_t30_x5_m20_s0"]
print("| problem | params | regions old, new | mplcp ms old (median of stored tasks) | new | new / old | best other (ms) | ratio (1) | best complete (ms) | ratio (2) | A/A |")
print("|---|---:|---|---:|---:|---:|---|---:|---|---:|---:|")
for p in HP:
    if p not in T:
        continue
    o = {k: med(v) for k, v in H[p].items() if k != "mplcp"}
    rmax = max(HR[(p, k)] for k in o)
    comp = {k: v for k, v in o.items() if HR[(p, k)] == rmax}
    b1 = min(o, key=o.get); b2 = min(comp, key=comp.get)
    s = summarize(p)
    old = med(H[p]["mplcp"])
    print(f"| {p} | {p.split('_t')[1].split('_')[0] if '_t' in p else p.split('_N')[0][6:].replace('10','20').replace('15','30')} | {HR[(p,'mplcp')]}, {s['reg']} | {old:.0f} | {s['ms']:.0f} | {s['ms']/old:.3f} | "
          f"{b1} ({o[b1]:.0f}) | {s['ms']/o[b1]:.3f} | {b2} ({comp[b2]:.0f}) | {s['ms']/comp[b2]:.3f} | {s['aa']:.3f} |")
