#!/usr/bin/env python3
"""Exit counters of the box chain (thin-exits run): tables from <raw dir>/prof/*.txt and <raw dir>/log/*.log.

usage: python3 bench/thin_diag/exits_analyze.py <raw dir> > tables.md
Counts are per solve (one repetition), summed over the builds of a bucket; per build means in brackets where useful.
"""
import json, sys, glob, statistics as st

RAW = sys.argv[1]
PROBS = ["masses5_N3", "masses4_N4", "masses4_N3"]
BK = ["<1e-6", "1e-6..1e-4", "1e-4..1e-2", ">=1e-2", "failed"]
EXITS = ["fb_slack", "fb_gap", "fb_reb_sing", "fb_reb_inf", "fb_noblock", "fb_sing", "fb_guard"]
CLS = ["start", "warm", "cold", "row", "box"]


def load(prob):
    path = glob.glob(f"{RAW}/prof/{prob}.0.txt")[0]
    lines = open(path).read().strip().split("\n")
    return json.loads(lines[-1])


def buckets(j):
    p = j["prof"]
    stride, nsub = p["bk_stride"], len(p["sub_names"])
    cn = p["c_names"]
    out = []
    for b in range(len(p["bk"]) // stride):
        v = p["bk"][b * stride:(b + 1) * stride]
        out.append({"n": v[0], "cnt": {c: v[3 + 3 * nsub + i] for i, c in enumerate(cn)}})
    return out


def pct(a, b):
    return f"{100 * a / b:.0f}%" if b else "-"


def quart(xs):
    if not xs:
        return "-"
    xs = sorted(xs)
    q = st.quantiles(xs, n=4) if len(xs) >= 2 else [xs[0]] * 3
    return f"{q[0]:.2f} / {q[1]:.2f} / {q[2]:.2f} (n={len(xs)}, max {xs[-1]:.1f})"


def radius_bucket(tag, r):
    if tag == "F":
        return 4
    if r < 1e-6:
        return 0
    if r < 1e-4:
        return 1
    if r < 1e-2:
        return 2
    return 3


def gap_ratios(prob):
    """-> (all failures, exit failures) per bucket from the per-region log"""
    al, ex = [[] for _ in BK], [[] for _ in BK]
    for line in open(glob.glob(f"{RAW}/log/{prob}.0.mplcp.log")[0]):
        f = line.rstrip("\n").split("\t")
        if f[0] not in ("B", "F") or len(f) < 10:
            continue
        try:
            r = float(f[5])
        except ValueError:
            r = 1.0
        b = radius_bucket(f[0], r)
        for col, dst in ((8, al), (9, ex)):
            if f[col] != "-":
                dst[b].extend(float(x) for x in f[col].split(","))
    return al, ex


for prob in PROBS:
    j = load(prob)
    bk = buckets(j)
    print(f"### {prob}\n")
    print(f"regions {j['regions']}, instrumented median {j['median_ms']:.0f} ms (one repetition; counts, not timings)\n")
    # 1. fallbacks by exit
    print(f"**{prob}: fallbacks by exit of `optimise`** (count per bucket over the whole solve; share of the bucket's fallbacks; per build in the last column)\n")
    print("| bucket | builds | fallbacks | " + " | ".join(EXITS) + " | sum check | cert fails slack / gap (incl. resolved by rebuild) | fallbacks per build |")
    print("|" + "---|" * (len(EXITS) + 6))
    for b, name in enumerate(BK):
        c, n = bk[b]["cnt"], bk[b]["n"]
        if not n:
            continue
        fb = c["fallbacks"]
        s = sum(c[e] for e in EXITS)
        print(f"| {name} | {n:.0f} | {fb:.0f} | " + " | ".join(f"{c[e]:.0f} ({pct(c[e], fb)})" for e in EXITS) + f" | {'ok' if s == fb else s} | {c['cf_slack']:.0f} / {c['cf_gap']:.0f} | {fb / n:.2f} |")
    print()
    # 2. init failures
    print(f"**{prob}: failed starts by exit of `init_state`** (site s: the chain's start vertex; site e: after an engine optimum; few: fewer than n independent tight rows; sing: singular W)\n")
    print("| bucket | init failures | few_s | sing_s | few_e | sing_e | mean deficit s | mean deficit e | per build |")
    print("|---|---|---|---|---|---|---|---|---|")
    for b, name in enumerate(BK):
        c, n = bk[b]["cnt"], bk[b]["n"]
        if not n:
            continue
        t = c["init_fail"]
        fs, ss, fe, se = c["if_few_s"], c["if_sing_s"], c["if_few_e"], c["if_sing_e"]
        print(f"| {name} | {t:.0f} | {fs:.0f} ({pct(fs, t)}) | {ss:.0f} ({pct(ss, t)}) | {fe:.0f} ({pct(fe, t)}) | {se:.0f} ({pct(se, t)}) | {c['if_def_s'] / fs if fs else 0:.2f} | {c['if_def_e'] / fe if fe else 0:.2f} | {t / n:.2f} |")
    print()
    # 3. gap ratio
    al, ex = gap_ratios(prob)
    print(f"**{prob}: g over its cap at a failed `certify`** (ratio g / (1e-6 (1 + |x_k|)); quartiles 25 / 50 / 75%; \"all\" = every certify failure by the gap cap, \"exit\" = those that ended the objective)\n")
    print("| bucket | all | exit |")
    print("|---|---|---|")
    for b, name in enumerate(BK):
        if bk[b]["n"]:
            print(f"| {name} | {quart(al[b])} | {quart(ex[b])} |")
    print()
    # 4. pivots
    print(f"**{prob}: pivots of the revised simplex by LP class** (per bucket; piv = non-DEGEN pivots; short9 / short12: step below 1e-9 / 1e-12; bland_sw: switches to Bland's rule; bland_it: pivots under Bland; degen_it: pivots of the DEGEN phases)\n")
    print("| bucket | class | LPs per build | iterations per build | piv | short9 | short12 | bland switches per LP | bland pivots | degen pivots / iterations |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for b, name in enumerate(BK[:4]):
        c, n = bk[b]["cnt"], bk[b]["n"]
        if not n:
            continue
        for cl in CLS:
            lp = c.get({"start": "lp_start", "warm": "lp_warm", "cold": "lp_cold", "row": "lp_row", "box": "lp_box"}[cl], 0)
            it = c.get({"start": "it_start", "warm": "it_warm", "cold": "it_cold", "row": "it_row", "box": "it_box"}[cl], 0)
            if not lp:
                continue
            pv = c[f"piv_{cl}"]
            print(f"| {name} | {cl} | {lp / n:.2f} | {it / n:.1f} | {pv / n:.1f} | {pct(c[f'short9_{cl}'], pv)} | {pct(c[f'short12_{cl}'], pv)} | {c[f'bland_sw_{cl}'] / lp:.3f} | {pct(c[f'bland_it_{cl}'], pv)} | {pct(c[f'degen_it_{cl}'], it)} |")
    print()
