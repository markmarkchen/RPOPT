#!/usr/bin/env python3
"""Thin-build diagnosis: tables from bench/results/mplcp_thin_build_raw/ (out/prof/*.txt and out/log/*.log of the cluster run).

usage: python3.10 bench/thin_diag/analyze.py <raw dir> [<out json>]
Prints markdown tables (also written next to the json). Medians are over the 3 alternations of each problem.
"""
import json, os, sys, glob, statistics as st, collections

RAW = sys.argv[1]
OUT = sys.argv[2] if len(sys.argv) > 2 else None
PROBS = ["masses5_N3", "masses4_N4", "masses4_N3"]
BK = ["<1e-6", "1e-6..1e-4", "1e-4..1e-2", ">=1e-2", "failed", "no radius"]
NESTED = {13}  # row_lp is inside row_tests
CNT_SHOW = ["rows_in", "live_rows", "rej_outer", "rej_chain", "tight_pt", "proj", "lp_rows", "steps", "box_objs", "engine_lps", "fallbacks", "init_fail", "rebuilt", "kept", "facets"]


def parse_prof(path):
    d = {}
    for line in open(path):
        k, _, v = line.rstrip("\n").partition("\t")
        d[k] = v
    return d


def load(prob):
    """-> list over alternations of dict(tags -> parsed)"""
    res = []
    for path in sorted(glob.glob(f"{RAW}/prof/{prob}.*.txt")):
        d = parse_prof(path)
        alt = path.split(".")[-2]
        e = {"alt": alt, "node": d["node"].split("\t")[0]}
        for t in ("degM", "degP"):
            if t in d:
                e[t] = json.loads(d[t])
        for t in ("plainM", "plainM2", "plainP"):
            if t in d:
                e[t] = float(d[t].split()[3])
        res.append(e)
    return res


def buckets(j):
    """per bucket: dict(n, cyc, ins, sub[k]=(ev,cyc,ins), cnt[name]) per solve"""
    p = j["prof"]
    stride = p["bk_stride"]
    names = p["sub_names"]
    cn = p["c_names"]
    bk = p["bk"]
    nsub = len(names)
    k = j["reps_kept"]
    tsc = p["tsc_per_ns"]
    out = []
    for b in range(len(bk) // stride):
        v = bk[b * stride:(b + 1) * stride]
        n = v[0]
        o = {"n": n / k, "us": v[1] / tsc / 1e3 / k, "ins": v[2] / k, "sub": {}, "cnt": {}}
        for s in range(nsub):
            o["sub"][names[s]] = (v[3 + 3 * s] / k, v[4 + 3 * s] / tsc / 1e3 / k, v[5 + 3 * s] / k)
        for i, c in enumerate(cn):
            o["cnt"][c] = v[3 + 3 * nsub + i] / k
        out.append(o)
    return out


def med(xs):
    xs = [x for x in xs if x is not None]
    return st.median(xs) if xs else None


def per_build(b):
    """per build means: us, instr, sub (us, instr), cnt"""
    n = b["n"]
    if n == 0:
        return None
    return {"n": n, "us": b["us"] / n, "ins": b["ins"] / n,
            "sub_us": {s: v[1] / n for s, v in b["sub"].items()},
            "sub_ins": {s: v[2] / n for s, v in b["sub"].items()},
            "sub_ev": {s: v[0] / n for s, v in b["sub"].items()},
            "cnt": {c: v / n for c, v in b["cnt"].items()}}


def fix_units(pb):
    # b['us'] is ms-per-solve... see buckets(): cycles/tsc_per_ns = ns; /1e3 = us. b['us'] is total us per solve for the bucket.
    return pb


def main():
    md = []
    js = {}
    for prob in PROBS:
        alts = load(prob)
        if not alts:
            continue
        # overhead
        pm = [a["plainM"] for a in alts if "plainM" in a]
        pm2 = [a["plainM2"] for a in alts if "plainM2" in a]
        dm = [a["degM"]["median_ms"] for a in alts if "degM" in a]
        pp = [a["plainP"] for a in alts if "plainP" in a]
        dp = [a["degP"]["median_ms"] for a in alts if "degP" in a]
        aa = [a["plainM2"] / a["plainM"] for a in alts if "plainM" in a and "plainM2" in a]
        ov = [a["degM"]["median_ms"] / (0.5 * (a["plainM"] + a["plainM2"])) for a in alts if "degM" in a and "plainM" in a]
        ovp = [a["degP"]["median_ms"] / a["plainP"] for a in alts if "degP" in a and "plainP" in a]
        regions = alts[0]["degM"]["regions"]
        md.append(f"### {prob}\n")
        md.append(f"nodes {', '.join(a['node'] for a in alts)}; regions {regions}; plain mplcp {med(pm):.0f} ms (A/A ratio median {med(aa):.3f}, range {min(aa):.3f} to {max(aa):.3f}); instrumented mplcp {med(dm):.0f} ms (x{med(ov):.2f} of plain); plain parametric_daqp {med(pp):.0f} ms, instrumented {med(dp):.0f} ms (x{med(ovp):.2f}); glitches {[a['degM']['glitches'] for a in alts]}\n")
        # per-alt buckets
        per_alt = [buckets(a["degM"]) for a in alts]
        # median over alternations of each per-build number
        nb = len(per_alt[0])
        pbs = []
        for b in range(nb):
            lst = [per_build(pa[b]) for pa in per_alt]
            lst = [x for x in lst if x]
            if not lst:
                pbs.append(None)
                continue
            m = {"n": med([x["n"] for x in lst]), "us": med([x["us"] for x in lst]), "ins": med([x["ins"] for x in lst])}
            m["sub_us"] = {s: med([x["sub_us"][s] for x in lst]) for s in lst[0]["sub_us"]}
            m["sub_ins"] = {s: med([x["sub_ins"][s] for x in lst]) for s in lst[0]["sub_ins"]}
            m["sub_ev"] = {s: med([x["sub_ev"][s] for x in lst]) for s in lst[0]["sub_ev"]}
            m["cnt"] = {c: med([x["cnt"][c] for x in lst]) for c in lst[0]["cnt"]}
            pbs.append(m)
        js[prob] = {"pb": pbs, "overhead": med(ov), "aa": med(aa)}
        # fix: per_build 'us' computed from total us per solve / n  -> us per build
        for m in pbs:
            if m:
                m["us"] = m["us"]  # already us per build (see per_build below)
        md.append(table_subphases(prob, pbs))
        md.append(table_counts(prob, pbs))
        md.append(hypotheses(prob, pbs, js[prob]))
        md.append(split_tables(prob, pbs, med(dm), med(pm + pm2)))
        md.append(pd_compare(prob, alts))
    text = "\n".join(md)
    print(text)
    if OUT:
        json.dump(js, open(OUT, "w"), indent=1)
        open(OUT.replace(".json", ".md"), "w").write(text)


def table_subphases(prob, pbs):
    cols = ["law_kkt", "start_lp", "cert_bound", "warm_cheb", "cold_cheb", "cand_law", "tight_qp", "clip_try", "post_cheb", "box_prep", "box_chain", "row_tests", "assembly", "margin"]
    hdr = "| bucket | builds | total us | " + " | ".join(cols) + " | rest | (row_lp) | us in LPs-free rows |"
    lines = [f"**{prob}: us per successful build by final radius bucket and sub-phase** (instrumented, TSC cycles; `rest` = total minus the listed sub-phases; `row_lp` is inside `row_tests`)\n",
             "| bucket | builds/solve | total | " + " | ".join(cols) + " | rest | row_lp |", "|" + "---|" * (len(cols) + 5)]
    for b in (0, 1, 2, 3, 4):
        m = pbs[b]
        if not m:
            continue
        tot = m["us"]
        s = sum(m["sub_us"][c] for c in cols)
        cells = [f"{m['sub_us'][c]:.0f}" for c in cols]
        lines.append(f"| {BK[b]} | {m['n']:.0f} | {tot:.0f} | " + " | ".join(cells) + f" | {tot - s:.0f} | {m['sub_us']['row_lp']:.0f} |")
    lines.append("")
    return "\n".join(lines)


def table_counts(prob, pbs):
    lines = [f"**{prob}: counts per build**\n", "| bucket | " + " | ".join(CNT_SHOW) + " | LPs | it/LP | it row/LP | it warm | it box |", "|" + "---|" * (len(CNT_SHOW) + 6)]
    for b in (0, 1, 2, 3, 4):
        m = pbs[b]
        if not m:
            continue
        c = m["cnt"]
        lps = c["lp_start"] + c["lp_warm"] + c["lp_cold"] + c["lp_row"] + c["lp_box"]
        its = c["it_start"] + c["it_warm"] + c["it_cold"] + c["it_row"] + c["it_box"]
        cells = [f"{c[k]:.2f}" for k in CNT_SHOW]
        lines.append(f"| {BK[b]} | " + " | ".join(cells) + f" | {lps:.2f} | {its / lps if lps else 0:.1f} | {c['it_row'] / c['lp_row'] if c['lp_row'] else 0:.1f} | {c['it_warm']:.1f} | {c['it_box']:.1f} |")
    lines.append("")
    return "\n".join(lines)


def hypotheses(prob, pbs, j):
    t, n = pbs[0], pbs[2]
    if not t or not n:
        return ""
    D = t["us"] - n["us"]
    su, sn = t["sub_us"], n["sub_us"]
    ct, cn = t["cnt"], n["cnt"]
    items = []  # (label, hypothesis, us)

    def add(label, hyp, v):
        items.append((label, hyp, v))

    # box chain: steps vs cost per step
    dbox = su["box_chain"] - sn["box_chain"]
    per_step = sn["box_chain"] / cn["steps"] if cn["steps"] else 0
    a_box = (ct["steps"] - cn["steps"]) * per_step
    add("box chain: more steps at the normal cost per step", "a", a_box)
    add("box chain: higher cost per step or per engine LP (fallbacks, init failures, engine LPs)", "e", dbox - a_box)
    # per-row LPs
    drl = su["row_lp"] - sn["row_lp"]
    c_lp = sn["row_lp"] / cn["lp_row"] if cn["lp_row"] else 0
    b_rows = (ct["lp_row"] - cn["lp_row"]) * c_lp
    it_n = cn["it_row"] / cn["lp_row"] if cn["lp_row"] else 0
    it_t = ct["it_row"] / ct["lp_row"] if ct["lp_row"] else 0
    per_it = c_lp / it_n if it_n else 0
    c_it = ct["lp_row"] * (it_t - it_n) * per_it
    e_lp = drl - b_rows - c_it
    add("per-row LPs: more LPs at the normal cost per LP", "b", b_rows)
    add("per-row LPs: more simplex iterations per LP at the normal cost per iteration", "c", c_it)
    add("per-row LPs: higher cost per iteration", "e", e_lp)
    # rest of row tests (projection and point checks, cut by rows)
    dnl = (su["row_tests"] - su["row_lp"]) - (sn["row_tests"] - sn["row_lp"])
    add("row tests outside the LPs (point, projection and box checks)", "e", dnl)
    # LP phases other
    for nm, lp, it in (("start_lp", "lp_start", "it_start"), ("warm_cheb", "lp_warm", "it_warm"), ("cold_cheb", "lp_cold", "it_cold")):
        d = su[nm] - sn[nm]
        itn = cn[it]
        itt = ct[it]
        pit = sn[nm] / itn if itn else 0
        ci = (itt - itn) * pit
        if nm == "cold_cheb" or nm == "start_lp":
            add(f"{nm}", "e", d)
        else:
            add(f"{nm}: more iterations at the normal cost per iteration", "c", ci)
            add(f"{nm}: higher cost per iteration", "e", d - ci)
    # rows kept: assembly and rows
    d_as = su["assembly"] - sn["assembly"]
    add("assembly after the flags (more rows kept)" if ct["kept"] > cn["kept"] else "assembly after the flags", "d", d_as)
    for nm in ("law_kkt", "cert_bound", "cand_law", "tight_qp", "clip_try", "post_cheb", "box_prep", "margin"):
        add(nm, "e", su[nm] - sn[nm])
    s = sum(v for _, _, v in items)
    rest = D - s
    add("unattributed (total minus listed sub-phases)", "e", rest)
    lines = [f"**{prob}: thin premium** (bucket <1e-6 minus bucket 1e-4..1e-2): total {t['us']:.0f} - {n['us']:.0f} = {D:.0f} us per build ({t['us'] / n['us']:.2f}x). Components, each at the normal bucket's unit cost:\n",
             "| component | hypothesis | us | share of premium |", "|---|---|---|---|"]
    for lab, h, v in items:
        lines.append(f"| {lab} | {h} | {v:.0f} | {100 * v / D:.0f}% |")
    tot = collections.defaultdict(float)
    for _, h, v in items:
        tot[h] += v
    lines.append("")
    lines.append("By hypothesis: " + ", ".join(f"({h}) {tot[h]:.0f} us = {100 * tot[h] / D:.0f}%" for h in "abcde" if h in tot) + "\n")
    return "\n".join(lines)


SHARED = ["start_lp", "warm_cheb", "cold_cheb", "row_lp", "law_kkt", "box_prep", "post_cheb", "assembly"]


def sides(m):
    """per-build us on the two sides. Shared: LP engine (start, warm, cold, per-row LPs, and the engine fallbacks inside the box chain, estimated at the per-row cost per
    iteration), law and KKT rows (program, mpqp_utils), box propagation, primal law, assembly (utils::unique_hyperplane_flags, remove_duplicate_rows).
    mplcp only: box chain (boxlp, less its engine part), the row-test closure outside the LPs, facet-pair bound, candidate law (pivot), tightness guard, clip, margin, rest."""
    su, c = m["sub_us"], m["cnt"]
    pit = su["row_lp"] / c["it_row"] if c["it_row"] else 0
    eng = min(c["it_box"] * pit, su["box_chain"])
    sh = su["start_lp"] + su["warm_cheb"] + su["cold_cheb"] + su["row_lp"] + su["law_kkt"] + su["box_prep"] + su["post_cheb"] + su["assembly"] + eng
    own = m["us"] - sh
    return sh, own, eng


def split_tables(prob, pbs, deg_ms, plain_ms):
    lines = [f"**{prob}: mplcp's build cost, code only mplcp runs against shared code** (us per build; shared = LP engine incl. the box chain's engine fallbacks (estimated), law and KKT rows, box propagation, assembly; see the header of `sides` in analyze.py)\n",
             "| bucket | total | shared | mplcp only | mplcp-only share | box-chain engine part (inside shared) | share of the solve (builds of the bucket) |", "|---|---|---|---|---|---|---|"]
    tot = [0, 0, 0, 0]
    for b in (0, 1, 2, 3):
        m = pbs[b]
        if not m:
            continue
        sh, own, eng = sides(m)
        lines.append(f"| {BK[b]} | {m['us']:.0f} | {sh:.0f} | {own:.0f} | {100 * own / m['us']:.0f}% | {eng:.0f} | {100 * m['n'] * m['us'] / (deg_ms * 1e3):.1f}% |")
        tot[0] += m["n"]; tot[1] += m["n"] * m["us"]; tot[2] += m["n"] * sh; tot[3] += m["n"] * eng
    lines.append(f"| all successful | {tot[1] / tot[0]:.0f} | {tot[2] / tot[0]:.0f} | {(tot[1] - tot[2]) / tot[0]:.0f} | {100 * (tot[1] - tot[2]) / tot[1]:.0f}% | {tot[3] / tot[0]:.0f} | {100 * tot[1] / (deg_ms * 1e3):.1f}% |")
    # solve shares of the fix candidates
    t, n = pbs[0], pbs[2]
    lines.append("")
    lines.append(f"**{prob}: bounds for the fixes** (share of the instrumented solve of {deg_ms:.0f} ms; `excess` = thin builds x (bucket <1e-6 minus bucket 1e-4..1e-2); `all` = all successful builds)\n")
    lines.append("| quantity | us per thin build (excess) | excess % of solve | all successful builds % of solve |")
    lines.append("|---|---|---|---|")
    def row(name, f):
        ex = f(t) - f(n)
        al = sum(pbs[b]["n"] * f(pbs[b]) for b in range(4) if pbs[b])
        lines.append(f"| {name} | {ex:.0f} | {100 * t['n'] * ex / (deg_ms * 1e3):.1f}% | {100 * al / (deg_ms * 1e3):.1f}% |")
    def eng(m):
        return sides(m)[2]
    row("box chain total", lambda m: m["sub_us"]["box_chain"])
    row("  of it: engine fallbacks (estimated)", eng)
    row("  of it: chain's own steps", lambda m: m["sub_us"]["box_chain"] - eng(m))
    row("per-row LPs", lambda m: m["sub_us"]["row_lp"])
    row("warm Chebyshev LP", lambda m: m["sub_us"]["warm_cheb"])
    row("row tests outside the LPs", lambda m: m["sub_us"]["row_tests"] - m["sub_us"]["row_lp"])
    row("all other sub-phases", lambda m: m["us"] - m["sub_us"]["box_chain"] - m["sub_us"]["row_tests"] - m["sub_us"]["warm_cheb"])
    row("whole build", lambda m: m["us"])
    lines.append("")
    return "\n".join(lines)


def read_log(path):
    B, F, P, Q = {}, [], {}, {}
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if f[0] == "B" and len(f) >= 7:
            B[f[1]] = {"cyc": int(f[2]), "ins": int(f[3]), "rad": float(f[5]) if f[5] != "nan" else None}
        elif f[0] == "P":
            P[f[1]] = (int(f[2]), int(f[3]))
        elif f[0] == "Q":
            Q[f[1]] = (int(f[2]), int(f[3]), int(f[4]), int(f[5]))
    return B, P, Q


def bucket_r(r):
    if r is None:
        return 5
    return 0 if r < 1e-6 else 1 if r < 1e-4 else 2 if r < 1e-2 else 3


def pd_compare(prob, alts):
    rows = collections.defaultdict(list)
    lines = [f"**{prob}: parametric_daqp on mplcp's radius buckets** (per-region logs of {len(alts)} alternations; a set is matched by its sorted active-set key; pd build = `kkt_region_from_law` + `gen_cr_from_kkt`, mplcp build = the whole `build_cand`)\n"]
    per_alt = []
    for a in alts:
        mp = f"{RAW}/log/{prob}.{a['alt']}.mplcp.log"
        pp = f"{RAW}/log/{prob}.{a['alt']}.pd.log"
        if not (os.path.exists(mp) and os.path.exists(pp)):
            continue
        tsc = a["degM"]["prof"]["tsc_per_ns"]
        tscp = a["degP"]["prof"]["tsc_per_ns"]
        B, _, _ = read_log(mp)
        _, P, Q = read_log(pp)
        res = {}
        for b in range(4):
            keys = [k for k, v in B.items() if bucket_r(v["rad"]) == b]
            both = [k for k in keys if k in Q]
            def mean(xs):
                return sum(xs) / len(xs) if xs else float("nan")
            res[b] = {"mp_sets": len(keys), "pd_found": len(both),
                      "mp_us_all": mean([B[k]["cyc"] / tsc / 1e3 for k in keys]),
                      "mp_us_both": mean([B[k]["cyc"] / tsc / 1e3 for k in both]),
                      "pd_build_us": mean([Q[k][0] / tscp / 1e3 for k in both]),
                      "pd_iter_us": mean([P[k][0] / tscp / 1e3 for k in both if k in P]),
                      "pd_lps": mean([Q[k][2] for k in both]),
                      "pd_its": mean([Q[k][3] for k in both]),
                      "pd_build_kins": mean([Q[k][1] / 1e3 for k in both]),
                      "mp_kins_both": mean([B[k]["ins"] / 1e3 for k in both])}
        # pd regions not in mplcp at all
        pd_only = len([k for k in Q if k not in B])
        res["pd_only"] = pd_only
        res["pd_total"] = len(Q)
        per_alt.append(res)
    if not per_alt:
        return "\n".join(lines) + "\n(no logs)\n"
    lines.append("| mplcp bucket | mplcp builds | found by pd | mplcp us (all) | mplcp us (found sets) | pd build us (found sets) | pd region iteration us | pd LPs/build | pd it/build | mplcp kinstr (found) | pd build kinstr |")
    lines.append("|" + "---|" * 11)
    for b in range(4):
        g = lambda k: med([r[b][k] for r in per_alt])
        lines.append(f"| {BK[b]} | {g('mp_sets'):.0f} | {g('pd_found'):.0f} | {g('mp_us_all'):.0f} | {g('mp_us_both'):.0f} | {g('pd_build_us'):.0f} | {g('pd_iter_us'):.0f} | {g('pd_lps'):.1f} | {g('pd_its'):.1f} | {g('mp_kins_both'):.0f} | {g('pd_build_kins'):.0f} |")
    lines.append(f"\npd regions logged {med([r['pd_total'] for r in per_alt]):.0f}, of which not among mplcp's builds {med([r['pd_only'] for r in per_alt]):.0f}\n")
    return "\n".join(lines)


if __name__ == "__main__":
    main()
