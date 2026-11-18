#!/usr/bin/env python3
"""Analysis of the loser re-profile. Usage: analyze.py <raw dir with hw/ cg/ cgc/ alloc/> <out json>
Prints the tables used in bench/results/mplcp_losers_gs7.md and writes all numbers to <out json>."""
import glob, json, os, re, statistics, sys
from collections import Counter, defaultdict

D, OUT = sys.argv[1], sys.argv[2]
med = statistics.median
PROBS = ["pop_014", "pop_021", "pop_059", "pop_009", "pop_010"]
WIN = {"pop_014": "parametric_daqp", "pop_021": "combinatorial_graph", "pop_059": "parametric_daqp", "pop_009": "parametric_daqp", "pop_010": "parametric_daqp"}
SHORT = {"mplcp": "mplcp", "parametric_daqp": "pdaqp", "combinatorial_graph": "cgraph"}
EV = ["Ir", "Bc", "Bcm", "Bi", "Bim", "D1mr", "D1mw", "DLmr", "DLmw"]

# ---------------------------------------------------------------- hardware counters
def load_hw(p):
    runs = []
    for f in sorted(glob.glob(f"{D}/hw/{p}.*.txt")):
        r = {}
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] in ("M", "M2", "P", "X"):
                r[t[0]] = json.loads(t[1])
            elif t[0] == "node":
                r["node"], r["load0"] = t[1], float(t[5])
            elif t[0] == "load1":
                r["load1"] = float(t[1])
        runs.append(r)
    return runs


def hwm(j):
    n = j["reps"]
    A, B, C = j["A"], j["B"], j["C"]
    o = {"regions": j["regions"]}
    o["cyc"] = med([g["cycles"] / n for g in (A, B, C)])
    o["ins"] = med([g["instructions"] / n for g in (A, B, C)])
    o["ms"] = med([g["median_ms"] for g in (A, B, C)])
    o["br"] = A["branches"] / n
    o["brmiss"] = A["branch_misses"] / n
    o["l1a"] = B["l1d_accesses"] / n
    o["l1m"] = B["l1d_misses"] / n
    o["llc"] = C["cache_misses_hw"] / n
    o["dtlb"] = C["dtlb_misses"] / n
    o["ipc"] = o["ins"] / o["cyc"]
    return o


def hw_all():
    res = {}
    for p in PROBS:
        runs = load_hw(p)
        d = {"nodes": [r["node"] for r in runs], "load": [r["load0"] for r in runs]}
        tags = {"M": "mplcp", "P": "parametric_daqp", "X": "combinatorial_graph"}
        per = {t: [hwm(r[t]) for r in runs if t in r] for t in tags}
        per["M"] += [hwm(r["M2"]) for r in runs if "M2" in r]
        keys = ["cyc", "ins", "ms", "ipc", "br", "brmiss", "l1a", "l1m", "llc", "dtlb", "regions"]
        for t, a in tags.items():
            if per[t]:
                d[a] = {k: med([x[k] for x in per[t]]) for k in keys}
                d[a]["by_alt_cyc"] = [x["cyc"] for x in per[t]]
        # ratios inside a task, then median over tasks
        rr = defaultdict(list)
        for r in runs:
            if "M" in r and "P" in r:
                m, q = hwm(r["M"]), hwm(r["P"])
                rr["MP"].append({k: m[k] / q[k] for k in ("cyc", "ins", "ms", "ipc")})
            if "M" in r and "X" in r:
                m, q = hwm(r["M"]), hwm(r["X"])
                rr["MX"].append({k: m[k] / q[k] for k in ("cyc", "ins", "ms", "ipc")})
            if "M" in r and "M2" in r:
                m, q = hwm(r["M"]), hwm(r["M2"])
                rr["AA"].append({k: m[k] / q[k] for k in ("cyc", "ins", "ms")})
        d["ratio"] = {k: {kk: med([x[kk] for x in v]) for kk in v[0]} for k, v in rr.items()}
        d["ratio_all"] = {k: [{kk: round(x[kk], 3) for kk in x} for x in v] for k, v in rr.items()}
        res[p] = d
    return res


# ---------------------------------------------------------------- callgrind
ROW = re.compile(r"^\s*((?:(?:[\d,]+|\.)(?: \(\s*[\d.]+%\))?\s+)+)(\S.*)$")
NUM = re.compile(r"([\d,]+|\.)(?: \(\s*[\d.]+%\))?")
PFX = re.compile(r"^(?:\S+?:)?(rpopt::.*|[^\s:]*)$")


def parse(path):
    """-> (totals dict, {function: {event: n}}) from a callgrind_annotate text"""
    hdr = None
    fn = defaultdict(Counter)
    tot = {}
    inrows = False
    import gzip
    fh = gzip.open(path + ".gz", "rt") if (not os.path.exists(path) and os.path.exists(path + ".gz")) else open(path)
    for line in fh:
        if line.startswith("Events shown:"):
            hdr = line.split(":", 1)[1].split()
            continue
        if hdr is None:
            continue
        m = ROW.match(line)
        if not m:
            continue
        vals = [int(x.replace(",", "")) if x != "." else 0 for x in NUM.findall(m.group(1))]
        if len(vals) != len(hdr):
            continue
        rest = re.sub(r"\s+\[[^\]]*\]$", "", m.group(2))
        if rest.startswith("PROGRAM TOTALS"):
            tot = dict(zip(hdr, vals))
            continue
        name = rest.split(":", 1)[1] if ":" in rest and not rest.startswith("rpopt") and not rest.startswith("<") else rest
        # "file:function": the file never contains "rpopt::", the function may contain "::"
        mm = re.match(r"^(?:\?\?\?|/[^:]*|[^:]*\.rs):(.*)$", rest)
        name = mm.group(1) if mm else rest
        for k, v in zip(hdr, vals):
            fn[name][k] += v
    return tot, fn


MPLCP_ONLY = re.compile(r"rpopt::algorithms::mplcp|rpopt::boxlp|rpopt::seen_set|rpopt::algorithms::boxlp|rpopt::algorithms::seen_set|mplcp_build|mplcp_decide|mplcp_qr")
AREAS = [  # first match wins
    ("alloc", r"^(_int_malloc|_int_free|malloc|free|calloc|realloc|_int_realloc|_int_memalign|malloc_consolidate|cfree|unlink_chunk|sysmalloc|__rust_|__rdl_|alloc::|<alloc::|core::ptr::drop_in_place<alloc|core::ptr::drop_in_place<rpopt::linalg|__libc_|brk|munmap|mmap)"),
    ("copy", r"^(__memcpy|__memset|__memmove|memcpy|memset|memmove|__mem|__bzero|__strlen)"),
    ("hash", r"hashbrown|siphash|Hasher|seen_set|Seen|fxhash"),
    ("lp", r"solver::lp|lp_core|lp_rev|lp_small|rev::"),
    ("daqp", r"pdaqp::daqp|daqp"),
    ("boxchain", r"boxlp|propagate_box|box_chain|engine_bound"),
    ("build", r"mplcp::build|mplcp_build|gen_cr_from_kkt|clip_flags|chebyshev|remove_duplicate|region_rows|ZeroRows|build_region|row_box|select_rows"),
    ("search", r"algorithms::mplcp|mplcp_|rank1|pivot|null_basis|candidates|adjacent|Tab"),
    ("pdaqp", r"parametric_daqp|pdaqp"),
    ("comb", r"combinatorial|graph"),
    ("linalg", r"linalg::|nalgebra|matrixmultiply|gemm|Lu"),
    ("setup", r"MpProgram|serde|dedupe|Presolve|presolve|Solution|unreduce|VecDeque|BinaryHeap|std::|core::|rpopt::"),
]
AREAS = [(a, re.compile(r)) for a, r in AREAS]


def area_of(name):
    for a, r in AREAS:
        if r.search(name):
            return a
    return "other"


def cg_all():
    res = {}
    for p in PROBS:
        for a in ("mplcp", "parametric_daqp", "combinatorial_graph"):
            f = f"{D}/cg/{p}.{a}.self.txt"
            g = f"{D}/cgc/{p}.{a}.self.txt"
            if not os.path.exists(f) or not os.path.exists(g):
                continue
            n = int(open(f"{D}/cg/{p}.{a}.nsolves").read())
            tot, fn = parse(f)
            tc, fc = parse(g)
            nc = int(open(f"{D}/cgc/{p}.{a}.nsolves").read())
            areas = defaultdict(lambda: Counter())
            own = defaultdict(lambda: Counter())
            for name, c in fc.items():
                ar = area_of(name)
                for k, v in c.items():
                    areas[ar][k] += v / nc
                    own["mplcp-only" if MPLCP_ONLY.search(name) else "shared"][k] += v / nc
                    own["mplcp-only/" + ar if MPLCP_ONLY.search(name) else "shared/" + ar][k] += v / nc
            top = sorted(fc.items(), key=lambda kv: -kv[1]["Ir"])[:40]
            res.setdefault(p, {})[a] = {
                "n": n, "total_Ir": tot["Ir"] / n, "total_Ir_cgc": tc["Ir"] / nc,
                "totals": {k: v / nc for k, v in tc.items()},
                "areas": {k: dict(v) for k, v in areas.items()},
                "owner": {k: dict(v) for k, v in own.items()},
                "top": [(k, {e: c[e] / nc for e in EV}) for k, c in top],
                "top_miss": [(k, {e: c[e] / nc for e in EV}) for k, c in sorted(fc.items(), key=lambda kv: -kv[1]["D1mr"])[:12]],
                "top_bcm": [(k, {e: c[e] / nc for e in EV}) for k, c in sorted(fc.items(), key=lambda kv: -kv[1]["Bcm"])[:12]],
            }
    return res


def alloc_all():
    res = {}
    for f in glob.glob(f"{D}/alloc/*.json"):
        j = json.load(open(f))
        res.setdefault(j["problem"], {})[j["alg"]] = j
    return res


if __name__ == "__main__":
    hw, cg, al = hw_all(), cg_all(), alloc_all()
    json.dump({"hw": hw, "cg": cg, "alloc": al}, open(OUT, "w"), indent=1, default=float)
    f = lambda x, d=2: f"{x:,.{d}f}"
    print("## HW (median over 3 alternations; mplcp pooled with its A/A copy)")
    for p in PROBS:
        d = hw[p]
        print(p, "nodes", d["nodes"], "load", d["load"])
        for a in ("mplcp", "parametric_daqp", "combinatorial_graph"):
            if a not in d:
                continue
            m = d[a]
            print(f"  {SHORT[a]:7s} regions {m['regions']:4.0f} ms {m['ms']:.4f} Mcyc {m['cyc']/1e6:.3f} Mins {m['ins']/1e6:.3f} IPC {m['ipc']:.3f} "
                  f"br/ki {1000*m['br']/m['ins']:.1f} brmiss/ki {1000*m['brmiss']/m['ins']:.3f} L1d/ki {1000*m['l1m']/m['ins']:.3f} LLC/ki {1000*m['llc']/m['ins']:.4f} dtlb/ki {1000*m['dtlb']/m['ins']:.4f}  us/region {1000*m['ms']/m['regions']:.2f}")
        print("  ratios", json.dumps(d["ratio"]))
    print("## callgrind totals Ir/solve")
    for p in PROBS:
        print(p, {a: round(cg[p][a]["total_Ir"]) for a in cg[p]})
    print("## areas, per solve (cgc run), Ir in M, D1mr and Bcm in k; then owner split")
    for p in PROBS:
        algs = [a for a in ("mplcp", "parametric_daqp", "combinatorial_graph") if a in cg[p]]
        print(p, [SHORT[a] for a in algs])
        keys = sorted({k for a in algs for k in cg[p][a]["areas"]}, key=lambda k: -cg[p]["mplcp"]["areas"].get(k, {}).get("Ir", 0))
        for k in keys:
            print(f"  {k:9s}", "  ".join(f"Ir {cg[p][a]['areas'].get(k, {}).get('Ir', 0)/1e6:7.3f} D1mr {cg[p][a]['areas'].get(k, {}).get('D1mr', 0)/1e3:6.1f}k Bcm {cg[p][a]['areas'].get(k, {}).get('Bcm', 0)/1e3:6.1f}k" for a in algs))
        print("  total    ", "  ".join(f"Ir {cg[p][a]['totals']['Ir']/1e6:7.3f} D1mr {cg[p][a]['totals']['D1mr']/1e3:6.1f}k Bcm {cg[p][a]['totals']['Bcm']/1e3:6.1f}k" for a in algs))
        for o in ("mplcp-only", "shared"):
            print(f"  {o:10s}", "  ".join(f"Ir {cg[p][a]['owner'].get(o, {}).get('Ir', 0)/1e6:7.3f} D1mr {cg[p][a]['owner'].get(o, {}).get('D1mr', 0)/1e3:6.1f}k Bcm {cg[p][a]['owner'].get(o, {}).get('Bcm', 0)/1e3:6.1f}k" for a in algs))
    print("## top functions of mplcp (Ir/solve, D1mr, Bcm)")
    for p in PROBS:
        print(p)
        for k, c in cg[p]["mplcp"]["top"][:14]:
            print(f"  {c['Ir']/1e3:9.1f}k Bcm {c['Bcm']/1e3:6.1f}k D1mr {c['D1mr']/1e3:6.1f}k  {k[:110]}")
        print(" top D1mr")
        for k, c in cg[p]["mplcp"]["top_miss"][:6]:
            print(f"  D1mr {c['D1mr']/1e3:6.1f}k Ir {c['Ir']/1e3:9.1f}k  {k[:110]}")
    print("## alloc")
    for p in PROBS:
        for a, j in al[p].items():
            print(p, SHORT[a], {k: j[k] for k in ("regions", "allocs", "reallocs", "bytes", "peak_live_bytes", "result_bytes_held")})
    # ---------------- decomposition of the cycle gap and of the instruction excess
    GROUP = {"search": "neighbour", "daqp": "neighbour", "boxchain": "neighbour", "lp": "neighbour", "comb": "neighbour", "build": "build", "alloc": "alloc", "copy": "copy",
             "hash": "hash", "setup": "setup/other", "other": "setup/other", "linalg": "setup/other"}
    PEN_BR, PEN_L1 = 16.0, 8.0  # assumed exposed cycles per branch miss and per L1d miss (Zen 3: branch miss 13 to 20; L2 hit 14 but mostly overlapped)
    print("## decomposition (M = mplcp; W = winner)")
    dec = {}
    for p, ws in (("pop_014", ["parametric_daqp"]), ("pop_021", ["combinatorial_graph", "parametric_daqp"]), ("pop_059", ["parametric_daqp", "combinatorial_graph"]), ("pop_009", ["parametric_daqp"]), ("pop_010", ["parametric_daqp", "combinatorial_graph"])):
        for w in ws:
            M, W = hw[p]["mplcp"], hw[p][w]
            gap = M["cyc"] - W["cyc"]
            ins_part = (M["ins"] - W["ins"]) / W["ipc"]
            cpi_part = M["ins"] * (1 / M["ipc"] - 1 / W["ipc"])
            dbr = (M["brmiss"] - W["brmiss"]) * PEN_BR
            dl1 = (M["l1m"] - W["l1m"]) * PEN_L1
            d = {"gap_Mcyc": gap / 1e6, "ratio_cyc": M["cyc"] / W["cyc"], "ins_part": ins_part / 1e6, "cpi_part": cpi_part / 1e6, "brmiss_est": dbr / 1e6, "l1d_est": dl1 / 1e6,
                 "resid": (cpi_part - dbr - dl1) / 1e6, "dins": M["ins"] - W["ins"], "dins_pct": 100 * (M["ins"] / W["ins"] - 1), "dbrmiss": M["brmiss"] - W["brmiss"], "dl1": M["l1m"] - W["l1m"], "dllc": M["llc"] - W["llc"]}
            ga = defaultdict(lambda: [0.0, 0.0, 0.0])
            for k in set(cg[p]["mplcp"]["areas"]) | set(cg[p][w]["areas"]):
                g = GROUP[k]
                for i, e in enumerate(("Ir", "D1mr", "Bcm")):
                    ga[g][i] += cg[p]["mplcp"]["areas"].get(k, {}).get(e, 0) - cg[p][w]["areas"].get(k, {}).get(e, 0)
            d["group_dIr"] = {g: v[0] for g, v in ga.items()}
            d["group_dD1mr"] = {g: v[1] for g, v in ga.items()}
            d["group_dBcm"] = {g: v[2] for g, v in ga.items()}
            dec[f"{p}/{w}"] = d
            print(f"{p} vs {SHORT[w]}: gap {gap/1e6:.3f} Mcyc ({100*(M['cyc']/W['cyc']-1):.1f}%): instruction excess {ins_part/1e6:.3f} ({100*ins_part/gap:.0f}%), CPI excess {cpi_part/1e6:.3f} ({100*cpi_part/gap:.0f}%) "
                  f"[brmiss est {dbr/1e6:.3f} (dBrmiss {M['brmiss']-W['brmiss']:.0f}), L1d est {dl1/1e6:.3f} (dL1 {M['l1m']-W['l1m']:.0f}), resid {(cpi_part-dbr-dl1)/1e6:.3f}] dLLC {M['llc']-W['llc']:.0f}  dIns {100*(M['ins']/W['ins']-1):.1f}%")
            print("    dIr (k) by group:", {g: round(v[0] / 1e3) for g, v in ga.items()}, " dBcm (k):", {g: round(v[2] / 1e3, 1) for g, v in ga.items()}, " dD1mr (k):", {g: round(v[1] / 1e3, 1) for g, v in ga.items()})
    json.dump({"hw": hw, "cg": cg, "alloc": al, "decomp": dec}, open(OUT, "w"), indent=1, default=float)
