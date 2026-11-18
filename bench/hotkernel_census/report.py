#!/usr/bin/env python3
"""report.py <raw dir> <gs7 raw dir> <out md> <out pdf>
Builds bench/results/mplcp_hotkernel_census.md from hotspots.json (analyze.py), set.csv, the area tables and the degen_profile class shares,
and the figure (vector PDF). Every number in the tables comes from the data; the prose states estimates as estimates."""
import csv, importlib.util, json, os, statistics, sys
from collections import defaultdict, Counter

RAW, G7, OUT, PDF = sys.argv[1:5]
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from sugg import FIXES
med = statistics.median
H = json.load(open(f"{RAW}/hotspots.json"))
SET = list(csv.DictReader(open(f"{HERE}/set.csv")))
META = {r["problem"]: r for r in SET}
GROUPS = H["groups"]
FIXSH = H["fixshare"]
EX = H["excess"]
GN = {"A": "A, vertex clip (4 to 5 parameters)", "B": "B, box chain plus LP engine (6 to 12 parameters)", "C": "C, LP-path builds", "D": "D, masses and large"}
L = []
w = L.append


def pct(x, d=1):
    return f"{100 * x:.{d}f}"


def rng(a, b):
    return f"{100 * a:.1f}-{100 * b:.1f}"


def short(f, n=46):
    import re
    f = re.sub(r"::h[0-9a-f]{16}$", "", f)
    f = f.replace("rpopt::", "")
    if f.startswith("<") and " as " in f:
        f = f.split(">::")[-1]
    f = re.sub(r"<[^<>]*>", "<>", f) if len(f) > n else f
    return f if len(f) <= n else f[:n - 1] + "~"


# ----------------------------------------------------------------------- area split per group
AREA_ORDER = [("lp", "LP engine"), ("boxchain", "box chain"), ("search", "mplcp search stack"), ("build", "region build"), ("daqp", "DAQP"), ("alloc", "alloc"), ("copy", "copy"),
              ("hash", "hash"), ("linalg", "linalg"), ("setup", "setup"), ("other", "other")]
LEVS = ["clip", "adjacent", "rank1+pivot", "boxchain", "build_region"]


def area_share(p, a):
    e = EX[p]
    return e["mplcp_areas"].get(a, 0) / e["mplcp_tot"]


def lev_share(p, a):
    e = EX[p]
    return e["mplcp_lev"].get(a, 0) / e["mplcp_tot"]


# ----------------------------------------------------------------------- excess
GROUP6 = {"search": "neighbour search", "daqp": "neighbour search", "boxchain": "neighbour search", "lp": "neighbour search", "comb": "neighbour search", "pdaqp": "neighbour search",
          "build": "region build", "alloc": "allocation", "copy": "copy", "hash": "hashing", "setup": "setup and other", "other": "setup and other", "linalg": "setup and other"}
AREAS6 = ["neighbour search", "region build", "allocation", "copy", "hashing", "setup and other"]
exrows = []
for p, e in EX.items():
    if not e["winner"]:
        continue
    m, wv = Counter(), Counter()
    for k, v in e["mplcp_areas"].items():
        m[GROUP6[k]] += v
    for k, v in e["win_areas"].items():
        wv[GROUP6[k]] += v
    exrows.append(dict(p=p, g=META[p]["group"], win=e["winner"], mt=e["mplcp_tot"], wt=e["win_tot"], m=m, w=wv, gs8=float(META[p]["gs8"])))
exrows.sort(key=lambda r: ({"A": 0, "B": 1, "C": 2, "D": 3}[r["g"]], -r["gs8"]))

FINE_NAMES = {"lp": "LP engine", "boxchain": "box chain", "search": "search stack (mplcp) / search (winner)", "build": "region build", "daqp": "DAQP", "pdaqp": "pdaqp-specific", "comb": "combinatorial / graph",
              "alloc": "allocation", "copy": "copy", "hash": "hashing", "linalg": "linear algebra", "setup": "setup", "other": "other"}
FINE = []
for a in FINE_NAMES:
    ex = [100 * (EX[r["p"]]["mplcp_areas"].get(a, 0) - EX[r["p"]]["win_areas"].get(a, 0)) / r["wt"] for r in exrows]
    FINE.append((med(ex), a, sum(1 for x in ex if x > 0), sum(EX[r["p"]]["mplcp_areas"].get(a, 0) - EX[r["p"]]["win_areas"].get(a, 0) for r in exrows) / 1e9,
                 med([100 * EX[r["p"]]["mplcp_areas"].get(a, 0) / r["mt"] for r in exrows]), med([100 * EX[r["p"]]["win_areas"].get(a, 0) / r["wt"] for r in exrows])))
FINE.sort(reverse=True)

# ----------------------------------------------------------------------- the document
nrun = len(H["total_ir"])
notrun = [r for r in SET if r["run"] == "0"]
w("# mplcp hot-kernel census: instruction-level attribution on the %d losers of goal status 8\n" % len(SET))
w("Measurement only, no solver change. Base: main `2c238728` (goal status 8 sources), profiling build of `solve_cg` (release flags, fat LTO, `target-cpu=native`, `debug = line-tables-only`), Negishi (AMD EPYC 7763), 1-CPU callgrind tasks. A problem is a loser when mplcp's ratio to the fastest complete solver is above 0.7; goal status 8 lists %d.\n" % len(SET))

# ---- summary
w("## Summary\n")
top = {}
for g in "ABCD":
    top[g] = [h for h in H["hotspots"][g] if h["fix"] != "OTHER"][:5]
gmed = {g: med([lev_share(p, "boxchain") for p in GROUPS[g]]) for g in "ABCD"}
w("1. **Coverage.** %d of the %d losers were run under callgrind (A %d of 6, B %d of 31, C %d of 5, D %d of 12); the other %d (%s) take more than 6 s per solve (a task over 10 minutes) and are described by their existing `degen_profile` class shares, section 9. Winners were not re-run: their instruction and area numbers come from the goal-status-7 reprofile tables, whose code is unchanged." % (
    nrun, len(SET), len(GROUPS["A"]), len(GROUPS["B"]), len(GROUPS["C"]), len(GROUPS["D"]), len(notrun), ", ".join(r["problem"] for r in notrun)))
w("2. **The loops are in a few kernels, and library code hides them.** After folding inlined standard-library lines into the source line that called them, %.0f%% to %.0f%% of an average solve sits in spots with a proposed restructuring (section 6); the rest (a median of %.0f%%) is a long tail where no spot exceeds 1.5%% of the solve. In the box chain, %s%% of `box_chain_cut`'s instructions on pop_021 are inlined library or callee code charged to the calling `boxlp.rs` line (section 3)." % (
    100 * min(1 - med([FIXSH[p].get("OTHER", 0) for p in GROUPS[g]]) for g in "ABCD"), 100 * max(1 - med([FIXSH[p].get("OTHER", 0) for p in GROUPS[g]]) for g in "ABCD"),
    100 * med([FIXSH[p].get("OTHER", 0) for p in H["total_ir"]]), "62"))
w("3. **Largest kernels per group (median share of the solve, spots listed in section 5):**")
for g in "ABCD":
    w("   - %s: " % GN[g] + "; ".join("%s %s%% (%s)" % (short(h["func"], 28) + " " + h["file"].split("/")[-1] + ":" + str(h["lo"]) + "-" + str(h["hi"]) if h["lo"] else short(h["func"], 30), pct(h["median"]), h["fix"]) for h in top[g][:5]))
w("4. **Ceilings (ESTIMATES: share times an assumed cut of that spot, section 6).** If every proposed restructuring reached its assumed cut, the instructions fall by the median per group of:")
CEIL = {}
for g in "ABCD":
    tot = []
    for p in GROUPS[g]:
        tot.append(sum(FIXSH[p].get(i, 0) * FIXES[i][4] for i in FIXES if i != "OTHER"))
    CEIL[g] = med(tot)
w("   " + ", ".join("%s %s%%" % (g, pct(CEIL[g])) for g in "ABCD") + ". Needed time cut to reach 0.7, median per group: " + ", ".join(
    "%s %s%%" % (g, "%.1f" % med([100 * (1 - 0.7 / float(META[p]["gs8"])) for p in GROUPS[g]])) for g in "ABCD") + ". The needed time cut is the one of goal status 8's table. The ceilings are larger than the needed cuts only if every fix reaches its assumed cut at once; for scale, column-major alone cut pop_021's instructions by 7.8% (`mplcp_chain_colmajor.md`).")
w("5. **Against the winner** (section 8): mplcp retires fewer instructions than the winner on %d of %d problems with a winner table (median instruction ratio %.3f), so the loss against the 0.7 bar is not a general instruction deficit. Areas where mplcp executes more than the winner, ranked by the median excess in %% of the winner's instructions: %s (section 8; the neighbour search as a whole is below the winner's, the mplcp-only box chain and LP engine being the winners' pdaqp/combinatorial search replaced). Group D has no winner table (the winners' goal-status-7 solves were over 3 s).\n" % (
    sum(1 for r in exrows if r["mt"] < r["wt"]), len(exrows), med([r["mt"] / r["wt"] for r in exrows]), ", ".join("%s %+.2f%%" % (FINE_NAMES[a], m_) for m_, a, *_ in FINE[:5])))

# ---- scope
w("## 1. Method\n")
w("- **Run:** `valgrind --tool=callgrind --dump-instr=yes --collect-jumps=yes --branch-sim=yes --toggle-collect=solve_cg::run_solve` on `solve_cg mplcp <n> <problem>`, n solves chosen so one task stays near 1 s of native time (1 to 20); the slowest task (pop_007, 2.8 s native) took 2 min 35 s. Branch simulation gives conditional branches and mispredicts per instruction; `--collect-jumps` gives taken and executed counts per branch (a backward branch with taken/executed = 1 - 1/T is a loop of about T iterations). Positions are stored uncompressed (`--compress-pos=no`).")
w("- **Attribution** (`reduce.py`): every executed instruction address is mapped with `addr2line -a -i -f -C -e <binary>` to its inline chain and charged to the innermost frame whose file is under `ppopt_rs/src`; the next frame outward is kept as the caller. Instructions with no such frame (libc `malloc`, `memcpy`, `hashbrown` instances that were not inlined) are charged to their function as `[lib]`. The count of unmapped instructions is 0 on every problem.")
w("- **Hot spot** = a run of source lines of one function (inlined functions are their own function) with gaps of at most 2 lines and at most 30 lines per run, clustered over all problems so the same loop has the same id everywhere. Const-generic instances (`clip_body<4>`, `<5>`; `dotn<7>`, `<8>`) are one spot. Share of the solve = its self instructions (inline library code included) over the solve's total.")
w("- **Loop shape columns:** `trip` = executed/(executed - taken) of the backward branch with most taken jumps in the spot (an ESTIMATE of the innermost trip count; blank when no backward branch has taken < executed); `exec/call` = executions of the spot's hottest instruction per call of its enclosing non-inlined function (iterations of all enclosing loops); `misp` = simulated conditional mispredicts over conditional branches in the spot; `inl` = share of the spot's instructions that are inlined library or callee code. `M` = mplcp-only function, `S` = the function also appears in a winner's callgrind table (shared code).")
w("- **Bound tag** (skill section 1): from counters, not from latency measurements. `data-dep. branches` when the spot's mispredict rate is at least 4% and its share of all mispredicts is at least half its instruction share; `allocation`, `hashing`, `memory (copy)` by function; else `instruction count` (goal-status-7 IPC is 2.5 to 2.9 on these solves, so fewer instructions is the lever; whether a dependent add chain limits a spot is stated in its restructuring).")
w("- **Skill sections** next to each suggestion are those of `rust-code-optimization`: 1 profile, 2 data types and layout, 3 memory allocation, 4 hot kernels (bounds checks, branch-free selects, compile-time sizes, hoisting), 5 SIMD without reassociation, 7 compiler settings. Every restructuring keeps each output bit: lanes or passes change, the per-element operation order does not (no FMA, no reassociation). None is implemented here; each needs the usual gate (region_hash, walk).\n")

w("## 2. Scope and data\n")
w("| problem | group | params | GS8 ratio | winner | regions | mplcp ms (GS7) | solves | Minstr / solve | winner table |")
w("|---|---|---:|---:|---|---:|---:|---:|---:|---|")
for r in SET:
    p = r["problem"]
    tot = H["total_ir"].get(p)
    w("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (p, r["group"], r["params"], r["gs8"], r["winner"], r["regions"], r["mplcp_ms"], r["n"] if r["run"] == "1" else "not run",
                                                      "%.1f" % (tot / 1e6) if tot else "", "yes" if p in EX and EX[p]["winner"] else ("no" if r["run"] == "1" else "")))
w("")

# ---- attribution check
w("## 3. Attribution check on pop_021\n")
w("Reference (`mplcp_chain_colmajor.md`, main `8a583f20`, before column-major, via `bench/chain_colmajor/attr.py`): `box_chain_cut` self 227.9 M per solve of 719 M, of which 85.6 M on `boxlp.rs` lines and 142.3 M (62%) on inlined library lines; rank-one update of R about 87 M, ratio test about 28 M, slack pass about 22 M.\n")
w("```")
w(open(f"{RAW}/check_pop021.txt").read().rstrip())
w("```\n")
w("The census reproduces the structure after column-major, roughly: the library-inlined share is again 62% (103 M of 166 M), the rank-one update fell from about 87 M to 36 M (column-major, the change under test), the slack pass from 22 M to 5 M, and the ratio test is 34 M (28 M before; line numbers moved). The total fell from 719 M (GS7 hardware counters) to 620 M with clip-fast and nbr-stack. Here the library code is charged to the calling `boxlp.rs` line through the inline chain (the earlier note charged it to the nearest preceding line in address order); the two attributions agree on the totals per region to within the line shifts.\n")

# ---- area split
w("## 4. Where the solve goes, by area (this census, mplcp)\n")
w("Median share of mplcp's instructions per group, by the reprofile's areas (`bench/losers_gs7/analyze.py`, first match wins), then the mplcp-only levers of `analyze_all.py` (they overlap the areas). The reprofile's `clip` lever (function `clip_flags`) no longer exists after clip-fast: the clip is `clip_n`/`clip_body`, which the `build_region` lever (`mplcp::build::`) now contains; the last column is the clip alone (spots CL1 to CL7 of section 6).\n")
hdr = "| group | n | Minstr median |" + "".join(" %s |" % n for _, n in AREA_ORDER) + "".join(" lever %s |" % l for l in LEVS if l != "clip") + " clip (CL1-7) |"
w(hdr)
w("|---|---:|---:|" + "---:|" * (len(AREA_ORDER) + len(LEVS)))
for g in "ABCD":
    ps = GROUPS[g]
    w("| %s | %d | %.0f |" % (g, len(ps), med([EX[p]["mplcp_tot"] for p in ps]) / 1e6) + "".join(" %s |" % pct(med([area_share(p, a) for p in ps])) for a, _ in AREA_ORDER) + "".join(" %s |" % pct(med([lev_share(p, l) for p in ps])) for l in LEVS if l != "clip") + " %s |" % pct(med([sum(v for i, v in FIXSH[p].items() if i.startswith("CL")) for p in ps])))
w("")

# ---- per group top 25
w("Figure (vector): `mplcp_hotkernel_census.pdf`, panel (a) is this table, panel (b) the ranking of section 8.\n")
w("## 5. Top 25 hot spots per group\n")
w("Ranked by the group's median share of the solve (inline library code folded in). `med (range)` in % of the solve over the group's losers; `n>3%` = losers of the group with the spot above 3%. `via` = the caller frame when the spot is an inlined helper. Fix ids refer to section 6.\n")
for g in "ABCD":
    ps = GROUPS[g]
    w("### Group %s (%d losers run)\n" % (GN[g], len(ps)))
    w("| # | spot (file lines, function) | via | med % (range) | n>3% | M/S | trip | exec/call | misp % | inl % | bound | fix (skill sec.) |")
    w("|---:|---|---|---:|---:|:--:|---:|---:|---:|---:|---|---|")
    for i, h in enumerate(H["hotspots"][g]):
        loc = "%s:%d-%d" % (h["file"].replace("src/", ""), h["lo"], h["hi"]) if h["lo"] else "[libc/std]"
        via = max(h["callers"], key=h["callers"].get).replace("src/", "") if h["callers"] and max(h["callers"], key=h["callers"].get) else ""
        sk = FIXES[h["fix"]][3].split(",")[0] if h["fix"] != "OTHER" else ""
        w("| %d | %s `%s` | %s | %s (%s) | %d/%d | %s | %s | %s | %.1f | %.0f | %s | %s |" % (
            i + 1, loc, short(h["func"], 34), via, pct(h["median"]), rng(h["lo_share"], h["hi_share"]), h["n3"], h["n"], "S" if h["shared"] else "M",
            "%.0f" % h["trip"] if h["trip"] and h["trip"] < 200 else "", "%.0f" % h["per_call"] if h["per_call"] else "", 100 * h["rate"], 100 * h["lib"], h["bound"],
            (h["fix"] + " (sec. " + ", ".join(__import__("re").findall(r"(?:^|, )(\d)", FIXES[h["fix"]][3])) + ")") if h["fix"] != "OTHER" else "none"))
    w("")

# ---- fixes
w("## 6. Restructuring catalogue and ceilings\n")
w("One row per exact restructuring. `share` = median over the group's losers of the instructions of all spots the fix covers (every spot, not only the top 25); `ceiling` = share times the assumed cut (an ESTIMATE from the loop shape, same for all groups); `n>3%` = losers of the group where the covered share is above 3%. Exactness: the argument in the last column; each fix still needs a bitwise gate.\n")
w("| id | spot and restructuring | skill sec. | assumed cut | A share / ceiling (n>3%) | B | C | D | exactness |")
w("|---|---|---|---:|---|---|---|---|---|")
order = sorted([i for i in FIXES if i != "OTHER"], key=lambda i: -max(med([FIXSH[p].get(i, 0) for p in GROUPS[g]]) for g in "ABCD"))
for i in order:
    nm, what, why, sk, cut = FIXES[i]
    cells = []
    for g in "ABCD":
        ps = GROUPS[g]
        sh = med([FIXSH[p].get(i, 0) for p in ps])
        n3 = sum(1 for p in ps if FIXSH[p].get(i, 0) > 0.03)
        cells.append("%s / %s (%d/%d)" % (pct(sh), pct(sh * cut), n3, len(ps)))
    w("| %s | **%s.** %s | %s | %d%% | %s | %s | %s | %s | %s |" % (i, nm, what, sk, round(cut * 100), *cells, why))
w("")
w("The long tail (`OTHER`, median %s%% of the solve in A, %s%% in B, %s%% in C, %s%% in D) is made of spots under 1.5%% each: `adjacent`, `rank1_inner`, `Tab::flush`, `region_rows`, `build_region`, `Daqp::run`, `farkas_raw`, `memcpy` and the like. No single restructuring there reaches 1.5%%.\n" % tuple(pct(med([FIXSH[p].get("OTHER", 0) for p in GROUPS[g]])) for g in "ABCD"))

# ---- excess
w("## 7. Where mplcp spends against the 0.7 bar\n")
w("The instruction cut that would bring mplcp's instruction count to 0.7 times the winner's (a rough proxy; time ratios also depend on IPC): `mplcp - 0.7 * winner`, as a percentage of mplcp's instructions; negative means mplcp is already below the proxy. Medians per group over problems with a winner table.\n")
w("| group | problems | median mplcp/winner instr | median needed cut to 0.7 x winner (% of mplcp) | median GS8 time ratio |")
w("|---|---:|---:|---:|---:|")
for g in "ABCD":
    rr = [r for r in exrows if r["g"] == g]
    if not rr:
        w("| %s | 0 | | | |" % g); continue
    w("| %s | %d | %.3f | %.1f | %.3f |" % (g, len(rr), med([r["mt"] / r["wt"] for r in rr]), med([100 * (r["mt"] - 0.7 * r["wt"]) / r["mt"] for r in rr]), med([r["gs8"] for r in rr])))
w("")
w("## 8. Excess against the winner, by area\n")
w("Per problem: mplcp (this census) minus the winner (goal-status-7 callgrind of the winner named in the table, same problem, winner code unchanged), by the reprofile's areas, in million instructions per solve; the neighbour search groups the search, DAQP, box chain, LP, combinatorial and pdaqp areas of both solvers because they do the same job with different code (as in `mplcp_reprofile_gs7.md`). `ratio` = mplcp / winner instructions.\n")
w("| problem | grp | winner | Minstr mplcp | ratio | neighbour search | region build | allocation | copy | hashing | setup, other |")
w("|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
for r in exrows:
    w("| %s | %s | %s | %.1f | %.3f |" % (r["p"], r["g"], r["win"], r["mt"] / 1e6, r["mt"] / r["wt"]) + "".join(" %+.2f |" % ((r["m"][a] - r["w"][a]) / 1e6) for a in AREAS6))
w("")
w("### Ranking of the areas\n")
w("An area is ranked by the median over problems of (mplcp - winner) in that area as a percentage of the winner's total instructions; `n>0` counts problems where mplcp executes more in that area; the last two columns give the area's median share of each solver's own solve.\n")
w("| rank | area | median excess (%% of winner instr) | n>0 of %d | sum of excess (Ginstr) | median mplcp share of its solve (%%) | median winner share (%%) |" % len(exrows))
w("|---:|---|---:|---:|---:|---:|---:|")
rk = []
for a in AREAS6:
    ex = [100 * (r["m"][a] - r["w"][a]) / r["wt"] for r in exrows]
    rk.append((med(ex), a, sum(1 for r in exrows if r["m"][a] > r["w"][a]), sum(r["m"][a] - r["w"][a] for r in exrows) / 1e9,
               med([100 * r["m"][a] / r["mt"] for r in exrows]), med([100 * r["w"][a] / r["wt"] for r in exrows])))
rk.sort(reverse=True)
RANK = rk
for i, (m_, a, n, s, ms, ws) in enumerate(rk):
    w("| %d | %s | %+.2f | %d | %+.2f | %.1f | %.1f |" % (i + 1, a, m_, n, s, ms, ws))
w("")

w("### Ranking at the reprofile's finer areas\n")
w("The same ranking with the 13 areas of the reprofile. The mplcp-only areas (LP engine, box chain, search stack) have their winner counterpart in the winner's own search areas, so a positive excess there is the cost of mplcp's method set against the winner's, not of a shared loop.\n")
w("| rank | area | median excess (%% of winner instr) | n>0 of %d | sum of excess (Ginstr) | median mplcp share (%%) | median winner share (%%) |" % len(exrows))
w("|---:|---|---:|---:|---:|---:|---:|")
for i, (m_, a, n, s_, ms, ws) in enumerate(FINE):
    w("| %d | %s | %+.2f | %d | %+.2f | %.1f | %.1f |" % (i + 1, FINE_NAMES[a], m_, n, s_, ms, ws))
w("")
w("Group D has no row in any of the excess tables: the goal-status-7 reprofile ran the winners under callgrind only when both solvers took at most 3 s, and every D problem is above that for at least one solver.\n")

# ---- not run
w("## 9. Losers not run under callgrind (existing `degen_profile` class shares)\n")
spec = importlib.util.spec_from_file_location("analyze_all", f"{HERE}/../losers_gs7/analyze_all.py")
old = sys.argv
sys.argv = ["analyze_all", G7, "/dev/null"]
AA = importlib.util.module_from_spec(spec)
spec.loader.exec_module(AA)
sys.argv = old
w("mplcp's share of time per class of work in one instrumented solve (goal-status-7 data, `deg/<problem>.mplcp.txt`; classes: search = index-first, nondegenerate and boundary steps and the zero-region steps that find a neighbour; failed builds; build (thin and other); setup; bookkeeping). The code of these paths is the same as in the run problems, so the group's kernels (section 5, groups D and B) apply; the shares tell how much of the solve they can touch.\n")
w("| problem | group | params | regions | GS8 ratio | ms | search % | failed builds % | build (thin) % | build (other) % | setup % | bookkeeping % |")
w("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
for r in notrun:
    p = r["problem"]
    dg = AA.deg_problem(p, r["winner"] if r["winner"] in ("parametric_daqp", "combinatorial") else "parametric_daqp")
    if "mplcp" not in dg:
        w("| %s | %s | %s | %s | %s | %s | no data | | | | | |" % (p, r["group"], r["params"], r["regions"], r["gs8"], r["mplcp_ms"])); continue
    sh = defaultdict(float)
    for k, v in dg["mplcp"]["rows"].items():
        sh[AA.CLASSMAP.get(k, "bookkeeping")] += v["pct_t"]
    w("| %s | %s | %s | %s | %s | %.0f | %.0f | %.0f | %.0f | %.0f | %.0f | %.0f |" % (p, r["group"], r["params"], r["regions"], r["gs8"], dg["mplcp"]["ms"], sh["search"], sh["failed builds"], sh["build (thin)"], sh["build (other)"], sh["setup"], sh["bookkeeping"]))
w("")

# ---- caveats
w("## 10. Caveats\n")
w("- Callgrind counts instructions, not cycles. A spot with a high share can still be cheap (high IPC) and one with a low share costly (mispredicts, dependent chains); the mispredict and trip columns are the only hints of that, both from simulation (`--branch-sim` models a simple predictor, not the EPYC's). All ceilings are share times an assumed cut and are estimates; they sum over a group's spots only if the spots are independent, and gains in time can be smaller than in instructions (chain-simd) or larger (chain-colmajor).")
w("- The winners are the goal-status-7 tables (code unchanged). Seven problems have no winner table (the winner's solve was over 3 s in GS7).")
w("- `trip` is an estimate from branch counts; `exec/call` mixes all enclosing loops. Trip counts of the box chain (n = 6 to 12 columns, m = 33 to 45 rows) are read from the code, the counts only confirm them.")
w("- Several hot spots are shared with the winners (LP engine, `min_eigenvalue_sym`, `test_set`, `propagate_box`): a saving there lowers both sides of the ratio and helps while mplcp is the faster side (T/W < 1 gives (T-x)/(W-x) < T/W), by less than the same saving in mplcp-only code.\n")
w("## 11. Files\n")
w("- Scripts: `bench/hotkernel_census/` (`mk_set.py`, `sync.sh`, `cg.sbatch`, `reduce.sbatch`, `reduce.py`, `analyze.py`, `sugg.py`, `excess.py`, `check_pop021.py`, `report.py`, `show.py`). Order: `sync.sh`; build `solve_cg` (profiling) with `~/rpopt/ci/build_job.sbatch`; `sbatch --array=0-48 cg.sbatch man_cg.txt`; `sbatch --array=0-48 reduce.sbatch man_cg.txt`; rsync `out/red` to `bench/results/mplcp_hotkernel_census_raw/red`; `analyze.py`; `report.py`.")
w("- Raw data reduced to what the scripts need: `bench/results/mplcp_hotkernel_census_raw/red/<problem>.json.gz` (per-key instruction, branch and loop data) and `.self.txt.gz` (callgrind function table), `hotspots.json`. The callgrind files stay on Negishi in `~/rpopt/hotkernel-census/out/cg`.")
w("- Figure: `bench/results/mplcp_hotkernel_census.pdf` (vector).")
open(OUT, "w").write("\n".join(L) + "\n")

# ----------------------------------------------------------------------- figure
import matplotlib
matplotlib.use("pdf")
import matplotlib.pyplot as plt
fig, ax = plt.subplots(1, 2, figsize=(11.5, 4.6), gridspec_kw={"width_ratios": [1.15, 1]})
cols = ["#1b4f72", "#2e86c1", "#85c1e9", "#7d6608", "#d4ac0d", "#a04000", "#cd6155", "#7f8c8d", "#bdc3c7", "#52be80", "#d5d8dc"]
left = [0.0] * 4
for (a, nm), c in zip(AREA_ORDER, cols):
    vals = [100 * med([area_share(p, a) for p in GROUPS[g]]) for g in "ABCD"]
    ax[0].barh(range(4), vals, left=left, color=c, label=nm, edgecolor="white", linewidth=0.4)
    left = [l + v for l, v in zip(left, vals)]
ax[0].set_yticks(range(4)); ax[0].set_yticklabels(["A (clip, build)", "B (box chain + LP)", "C (LP builds)", "D (masses, large)"])
ax[0].invert_yaxis(); ax[0].set_xlabel("median share of mplcp instructions (%)")
ax[0].set_title("(a) where the solve goes, by area", fontsize=10)
ax[0].legend(fontsize=7, ncol=4, loc="upper center", bbox_to_anchor=(0.5, -0.16), frameon=False)
vals = [r[0] for r in RANK]
ax[1].barh(range(len(RANK)), vals, color=["#cd6155" if v > 0 else "#2e86c1" for v in vals])
ax[1].set_yticks(range(len(RANK))); ax[1].set_yticklabels([r[1] for r in RANK]); ax[1].invert_yaxis(); ax[1].axvline(0, color="k", lw=0.6)
ax[1].set_xlabel("median (mplcp - winner), % of winner instr.")
ax[1].set_title("(b) excess against the winner, %d problems" % len(exrows), fontsize=10)
for a in ax:
    for s in ("top", "right"):
        a.spines[s].set_visible(False)
fig.tight_layout()
fig.savefig(PDF)
print("wrote", OUT, PDF)
