#!/usr/bin/env python3
"""Thin / other split of the successful builds of parametric_daqp (class p6) and combinatorial (class c5), next to mplcp's 6a/6b.

usage: analyze.py <raw dir with prof/ and log/> <old masses_tables.json> <out dir>

Method. The new binary (feature degen_profile, accumulators BT2 of src/degprof.rs) measures, in the instrumented solves themselves, the cycles of the builds of
radius < 1e-6, of the builds that returned no region, and of the whole build class (slot pd_build or c_build). The radius LP runs after the timed span, so these
cycles are not inflated. The ms of the figure are the ms of the old table (bench/results/masses_tables.json: share of the instrumented cycles times the plain
time of the same masses profile), split in the ratio measured here: ms(thin) = ms(class) * cycles(thin) / cycles(class). No rescale of a logged solve is needed.
The region logs (K/G lines, radius per region) give the region sets for the completeness check and a second, logged-solve estimate of the same split.
"""
import gzip, json, os, statistics, sys

RAW, OLD, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
PROBS = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]
SOL = {"mplcp": "mplcp", "pd": "parametric_daqp", "comb": "combinatorial"}
THIN = 1e-6
old = json.load(open(OLD))["tables"]


def a3(a, k):
    return a[3 * k], a[3 * k + 1], a[3 * k + 2]


def load(p, s):
    f = f"{RAW}/prof/{p}.{SOL[s]}.txt"
    if not os.path.exists(f):
        return None
    r = {}
    for line in open(f):
        t = line.rstrip("\n").split("\t")
        if t[0] == "deg":
            r["deg"] = json.loads(t[1])
        elif t[0] == "node":
            r["node"], r["load0"] = t[1], float(t[3])
    return r


def parse_log(p, s):
    """sets with radius: mplcp B lines (set, cycles, instr, code, radius); pd / comb K lines (which, set, cycles, instr, radius); failed: mplcp F, pd / comb G."""
    ok, fail = {}, {}
    f = f"{RAW}/log/{p}.{SOL[s]}.log"
    for line in gzip.open(f + ".gz", "rt"):
        t = line.rstrip("\n").split("\t")
        if not t or not t[0]:
            continue
        if s == "mplcp":
            if t[0] == "B":
                ok[t[1]] = (float(t[2]), float(t[5]))
            elif t[0] == "F":
                fail[t[1]] = (float(t[2]), 0.0)
        else:
            if t[0] == "K":
                ok[t[2]] = (float(t[3]), float(t[5]))
            elif t[0] == "G":
                fail[t[2]] = (float(t[3]), 0.0)
    return ok, fail


def old_ms(p, s, cid):
    for r in old[p][s if s != "mplcp" else "mplcp"]:
        if r["id"] == cid:
            return r
    raise KeyError(cid)


res = {}
for p in PROBS:
    d = {}
    for s in ("mplcp", "pd", "comb"):
        r = load(p, s)
        if r is None:
            continue
        P = r["deg"]["prof"]
        reps = float(r["deg"]["reps_kept"])
        S = {n: a3(P["slots"], i) for i, n in enumerate(P["s_names"])}
        BT2 = P.get("built_thin_ext")
        e = {"node": r["node"], "load0": r["load0"], "reps_kept": reps, "regions": r["deg"]["regions"], "median_ms_instr": r["deg"]["median_ms"]}
        if s == "mplcp":
            B = [a3(P["builds"], i) for i in range(10)]
            BTm = a3(P["built_thin"], 0)
            nb = [B[0][i] + B[1][i] for i in range(3)]
            e["thin"] = {"n": BTm[0] / reps, "cyc": BTm[1] / reps}
            e["ok"] = {"n": nb[0] / reps, "cyc": nb[1] / reps}
            e["share_thin"] = BTm[1] / nb[1]
            ms = old[p]["mplcp"]
            ms6a = next(x for x in ms if x["id"] == "6a")["ms"]
            ms6b = next(x for x in ms if x["id"] == "6b")["ms"]
            e["ms"] = {"thin": ms6a, "other": ms6b, "failed": sum(x["ms"] for x in ms if x["id"].startswith("5a"))}
            e["n"] = {"thin": BTm[0] / reps, "other": (nb[0] - BTm[0]) / reps}
        else:
            k = 0 if s == "pd" else 1
            cls = S["pd_build"] if s == "pd" else S["c_build"]
            thin = a3(BT2, k)
            fail = a3(BT2, 2 + k)
            if s == "pd":
                total_class = cls[1]  # p6 holds successful and failed builds
                ok_cyc = total_class - fail[1]
                cid = "p6"
                ev_ok = cls[0] - fail[0]
            else:
                ok_cyc = cls[1]  # c5 only the builds that returned a region; c6 is the failed class
                cid = "c5"
                ev_ok = cls[0]
                e["c6_check"] = {"slot_events": S["c_build_none"][0] / reps, "bt2_events": fail[0] / reps, "slot_cyc": S["c_build_none"][1] / reps, "bt2_cyc": fail[1] / reps}
            e["slot"] = {"events": cls[0] / reps, "cyc": cls[1] / reps}
            e["thin"] = {"n": thin[0] / reps, "cyc": thin[1] / reps}
            e["failed"] = {"n": fail[0] / reps, "cyc": fail[1] / reps}
            e["ok"] = {"n": ev_ok / reps, "cyc": ok_cyc / reps}
            e["share_thin"] = thin[1] / ok_cyc if ok_cyc else float("nan")
            ms_class = old_ms(p, s, cid)["ms"]
            if s == "pd":
                # p6 = thin + other + failed; split the old p6 ms by cycles
                e["ms"] = {"thin": ms_class * thin[1] / cls[1], "failed": ms_class * fail[1] / cls[1]}
                e["ms"]["other"] = ms_class - e["ms"]["thin"] - e["ms"]["failed"]
            else:
                e["ms"] = {"thin": ms_class * thin[1] / cls[1], "other": ms_class - ms_class * thin[1] / cls[1], "failed": old_ms(p, s, "c6")["ms"]}
            e["n"] = {"thin": thin[0] / reps, "other": ev_ok / reps - thin[0] / reps, "failed": fail[0] / reps}
            e["ms_class_old"] = ms_class
        # logged solve
        try:
            ok, fl = parse_log(p, s)
            e["log"] = {"ok": len(ok), "thin": sum(1 for v in ok.values() if v[1] < THIN), "failed": len(fl),
                        "thin_cyc": sum(v[0] for v in ok.values() if v[1] < THIN), "ok_cyc": sum(v[0] for v in ok.values()), "failed_cyc": sum(v[0] for v in fl.values())}
        except FileNotFoundError:
            pass
        d[s] = e
    d["plain"] = old[p]["d"]["plain"]
    d["regions_old"] = old[p]["d"]["regions"]
    res[p] = d

os.makedirs(OUT, exist_ok=True)
json.dump(res, open(f"{OUT}/split.json", "w"), indent=1)
print(f"{'problem':11s} {'solver':6s} {'thin n':>8s} {'other n':>8s} {'fail n':>8s} | {'thin ms':>8s} {'other ms':>8s} {'fail ms':>8s} | {'thin share of builds':>8s} {'log thin n':>10s}")
for p, d in res.items():
    for s in ("mplcp", "pd", "comb"):
        if s not in d:
            continue
        e = d[s]
        n, ms = e["n"], e["ms"]
        lg = e.get("log", {})
        print(f"{p:11s} {s:6s} {n['thin']:8.0f} {n['other']:8.0f} {n.get('failed', float('nan')):8.0f} | {ms['thin']:8.1f} {ms['other']:8.1f} {ms['failed']:8.1f} | {e['share_thin']:8.3f} {lg.get('thin', ''):>10}")
