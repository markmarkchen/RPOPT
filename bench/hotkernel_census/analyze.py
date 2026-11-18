#!/usr/bin/env python3
"""analyze.py <raw dir (mplcp_hotkernel_census_raw)> <gs7 raw dir (mplcp_losers_gs7_raw)>
Reads red/<problem>.json.gz (reduce.py) and red/<problem>.self.txt.gz, set.csv; writes <raw>/hotspots.json (all numbers) and prints markdown tables:
  1. per group: top 25 hot spots (clusters of source lines of one function, inline library code folded in), with share of the solve (median, range, count > 3%);
  2. per problem: area split of mplcp (new) against the winner (gs7, unchanged code), excess by area, ranking of areas."""
import sys as _s; _s.path.insert(0, __import__('os').path.dirname(__import__('os').path.abspath(__file__)))
import csv, gzip, importlib.util, json, os, re, statistics, sys
from collections import defaultdict, Counter

RAW, G7 = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
med = statistics.median


def load_mod(name, path, argv):
    old = sys.argv; sys.argv = argv
    spec = importlib.util.spec_from_file_location(name, path); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
    sys.argv = old
    return m


A = load_mod("analyze7", f"{HERE}/../losers_gs7/analyze.py", ["analyze", G7, "/dev/null"])
PROBS = list(csv.DictReader(open(f"{HERE}/set.csv")))
from sugg import fix_of
HASH = re.compile(r"::h[0-9a-f]{16}$")
MAXSPAN, GAP = 30, 2


def short(f, n=58):
    f = HASH.sub("", f)
    f = re.sub(r"<[^<>]*>", "<>", f) if len(f) > n else f
    return f if len(f) <= n else f[:n - 1] + "~"


# ------------------------------------------------------------------ load
D = {}
for r in PROBS:
    if not r["run"] == "1":
        continue
    f = f"{RAW}/red/{r['problem']}.json.gz"
    if os.path.exists(f):
        D[r["problem"]] = json.load(gzip.open(f, "rt"))
NORM = re.compile(r"<\d+(?:, (?:true|false))*>$")   # const-generic instances (clip_body<4>, <5>; dotn<7>, <8>; price<8, false, false>) are one loop
for d in D.values():
    for k in d["keys"]:
        k["func"] = NORM.sub("<N>", k["func"])
meta = {r["problem"]: r for r in PROBS}
GROUPS = {g: [p for p in D if meta[p]["group"] == g] for g in "ABCD"}

# winner function names (shared code test): physical function names in the winners' callgrind tables of the gs7 reprofile
WINFN = set()
for dd in ("cg", "cgall_cache", "cgc"):
    import glob
    for f in glob.glob(f"{G7}/{dd}/*.self.txt*"):
        if ".mplcp." in f:
            continue
        tot, fn = A.parse(f.replace(".gz", ""))
        WINFN |= {HASH.sub("", k) for k in fn}


def is_shared(sym):
    s = HASH.sub("", sym)
    if s in WINFN:
        return True
    return False


# ------------------------------------------------------------------ global line clusters per (file, function)
lines = defaultdict(set)
for p, d in D.items():
    for k in d["keys"]:
        if k["file"] != "[lib]":
            lines[(k["file"], k["func"])].add(k["line"])
clus = {}   # (file, func) -> list of (lo, hi)
for key, ls in lines.items():
    ls = sorted(ls); out = []; lo = hi = ls[0]
    for x in ls[1:]:
        if x - hi > GAP or x - lo >= MAXSPAN:
            out.append((lo, hi)); lo = x
        hi = x
    out.append((lo, hi)); clus[key] = out


def cid(k):
    if k["file"] == "[lib]":
        return ("[lib]", k["func"], 0, 0)
    for lo, hi in clus[(k["file"], k["func"])]:
        if lo <= k["line"] <= hi:
            return (k["file"], k["func"], lo, hi)


HS = defaultdict(dict)   # cluster id -> problem -> record
FIXSH = defaultdict(lambda: defaultdict(float))   # problem -> fix id -> share of the solve
for p, d in D.items():
    tot = d["total_ir"]
    for k in d["keys"]:
        c = cid(k)
        r = HS[c].setdefault(p, dict(ir=0, lib=0, bc=0, bcm=0, maxexec=0, latch=[], sym=Counter(), libf=Counter(), callers=Counter(), fix=Counter()))
        fx = fix_of(k)
        FIXSH[p][fx] += k["ir"] / tot
        r.setdefault("fix", Counter())[fx] += k["ir"]
        r["ir"] += k["ir"]; r["lib"] += k["lib"]; r["bc"] += k["bc"]; r["bcm"] += k["bcm"]
        r["maxexec"] = max(r["maxexec"], k["maxexec"]); r["latch"] += k["latch"]
        r.setdefault("callers", Counter())[k.get("caller", "")] += k["ir"]
        for s, v in k["sym"].items():
            r["sym"][s] += v
        for s, v in k["libf"].items():
            r["libf"][s] += v


def trip(r, calls):
    """estimates: (latch trip = e/(e-t) of the hottest backward-taken branch, hottest-instruction executions per call of the outer function)"""
    lt = None
    if r["latch"]:
        t, e = max(r["latch"])      # jcnd=<taken>/<executed> of the backward branch with the most taken jumps
        lt = e / (e - t) if e > t else None
    sym = r["sym"].most_common(1)[0][0]
    c = calls.get(sym)
    per = r["maxexec"] / c if c else None
    return lt, per, sym


def bound_tag(c, r, share, rate, bshare):
    f = c[1]
    if re.search(r"malloc|free|realloc|calloc|alloc::|__rust_|RawVec|from_elem|with_capacity|Vec<.*>::(push|clone|extend)|drop_in_place", f) and share:
        return "allocation"
    if re.search(r"memcpy|memset|memmove", f):
        return "memory (copy)"
    if re.search(r"hashbrown|HashMap|HashSet|hash|seen_set|SeenSet", f, re.I):
        return "hashing"
    if rate >= 0.04 and bshare >= 0.5 * share and bshare > 0.01:
        return "data-dep. branches"
    return "instruction count"


TOP = {}
res = {}
for g, ps in GROUPS.items():
    rows = []
    for c, per in HS.items():
        sh = [per[p]["ir"] / D[p]["total_ir"] if p in per else 0.0 for p in ps]
        if not ps or max(sh) == 0:
            continue
        rows.append((med(sh), c, sh))
    rows.sort(key=lambda x: -x[0])
    out = []
    for m, c, sh in rows[:25]:
        have = [p for p in ps if p in HS[c]]
        recs = [HS[c][p] for p in have]
        lib = sum(r["lib"] for r in recs) / max(1e-9, sum(r["ir"] for r in recs))
        bc = sum(r["bc"] for r in recs); bcm = sum(r["bcm"] for r in recs)
        rate = bcm / bc if bc else 0.0
        bshare = med([HS[c][p]["bcm"] / D[p]["bcm"] if p in HS[c] else 0 for p in ps])
        trips = [trip(HS[c][p], D[p]["calls"]) for p in have]
        lts = [t[0] for t in trips if t[0]]; pers = [t[1] for t in trips if t[1]]
        sym = Counter()
        for r in recs:
            sym.update(r["sym"])
        s0 = sym.most_common(1)[0][0]
        out.append(dict(file=c[0], func=c[1], lo=c[2], hi=c[3], median=m, lo_share=min(sh), hi_share=max(sh), n3=sum(1 for x in sh if x > 0.03),
                        n=len(ps), lib=lib, rate=rate, bshare=bshare, trip=med(lts) if lts else None, per_call=med(pers) if pers else None,
                        sym=s0, shared=is_shared(s0), bound=bound_tag(c, recs[0], m, rate, bshare), per_problem=dict(zip(ps, sh)),
                        libf=dict(sum((r["libf"] for r in recs), Counter()).most_common(3)),
                        callers=dict(sum((r["callers"] for r in recs), Counter()).most_common(3)),
                        fix=sum((r["fix"] for r in recs), Counter()).most_common(1)[0][0]))
    res[g] = out

# ------------------------------------------------------------------ areas and excess against the winner
GROUP = {"search": "neighbour", "daqp": "neighbour", "boxchain": "neighbour", "lp": "neighbour", "comb": "neighbour", "pdaqp": "neighbour", "build": "build", "alloc": "alloc",
         "copy": "copy", "hash": "hash", "setup": "setup/other", "other": "setup/other", "linalg": "setup/other"}


def areas_of(fn, n):
    a = Counter()
    for name, c in fn.items():
        a[A.area_of(name)] += c["Ir"] / n
    return a


LEV = [(g, re.compile(x)) for g, x in [
    ("clip", r"mplcp::build::clip_flags"), ("adjacent", r"mplcp::adjacent"),
    ("rank1+pivot", r"rank1_inner|rank1_members_flat|rank1_case2|null_basis|pivot_measure|Tab::flush|Tab::pivoted|pivot_solve|expand_candidates|build_cand|idx_settled|idx_ctx|tableau_for"),
    ("boxchain", r"boxlp::"), ("build_region", r"mplcp::build::|unique_hyperplane_flags|cheb_from")]]
EXC = {}
for r in PROBS:
    p = r["problem"]
    if p not in D:
        continue
    f = f"{RAW}/red/{p}.self.txt.gz"
    if not os.path.exists(f):
        continue
    import io
    tot, fn = A.parse(f[:-3])
    # parse() reads path or path+.gz
    n = D[p]["nsolves"]
    ma = areas_of(fn, n)
    lev = Counter()
    for name, c in fn.items():
        for gname, rr in LEV:
            if rr.search(name):
                lev[gname] += c["Ir"] / n; break
    # winner (gs7 tables; the winners' code is unchanged)
    win = None
    for w in dict.fromkeys([r["winner"], "parametric_daqp", "combinatorial_graph", "graph", "combinatorial"]):
        for dd in ("cgall_cache", "cgc", "cg"):
            g = f"{G7}/{dd}/{p}.{w}.self.txt"
            if os.path.exists(g) or os.path.exists(g + ".gz"):
                nn = int(open(g.replace(".self.txt", ".nsolves")).read())
                wt, wfn = A.parse(g)
                win = (w, wt["Ir"] / nn, areas_of(wfn, nn)); break
        if win and w == r["winner"]:
            break
        if win:
            break
    EXC[p] = dict(mplcp_tot=tot["Ir"] / n, mplcp_areas=dict(ma), mplcp_lev=dict(lev), winner=win[0] if win else None, win_tot=win[1] if win else None,
                  win_areas=dict(win[2]) if win else None)

json.dump(dict(hotspots=res, excess=EXC, groups=GROUPS, fixshare={p: dict(v) for p, v in FIXSH.items()}, total_ir={p: D[p]["total_ir"] for p in D}), open(f"{RAW}/hotspots.json", "w"), indent=1, default=float)
print("problems:", {g: len(v) for g, v in GROUPS.items()}, "with winner tables:", sum(1 for e in EXC.values() if e["winner"]))
