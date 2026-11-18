#!/usr/bin/env python3
"""analyze.py <out dir> : per-build chain cost C, rows decided D, rows left to LPs R, mean per-row LP cost L, the oracle saving of skipping the
chain where C > D*L, and simple skip rules, from out/<problem>.{json,reglog,off.json}. Markdown on stdout. Pure python (no numpy).

Region log line (tab separated): tag B/F, active set, build cycles, build instructions, code, radius, 16 sub-phase instructions, NC counters,
gap ratios, gap exits, 16 sub-phase cycles, "parent decided,parent live rows,parent ran(0/1, 2 unknown)", chain trace "step:objective:cycles:instr:decided;..."
Sub-phases: 11 box chain, 12 row tests (all), 13 lp_row_binds inside them. Counters: see C_NAMES of degprof.rs.
"""
import json, sys, glob, os, math

OUT = sys.argv[1]
LOSERS = ["pop_014", "pop_081", "pop_059", "pop_009", "pop_021", "pop_010"]


def load_json(p):
    return json.loads(open(p).read().strip().split("\n")[-1])


def total_of(j):
    pr = j["prof"]
    k = pr["s_names"].index("total")
    s = pr["slots"]
    return s[3 * k + 1], s[3 * k + 2]  # cycles, instructions


def parse(problem):
    j = load_json(f"{OUT}/{problem}.json")
    cn = {n: i for i, n in enumerate(j["prof"]["c_names"])}
    builds = []
    for ln in open(f"{OUT}/{problem}.reglog"):
        f = ln.rstrip("\n").split("\t")
        if f[0] not in ("B", "F") or len(f) < 13:
            continue
        subs = [int(x) for x in f[6].split(",")]
        c = [int(x) for x in f[7].split(",")]
        subc = [int(x) for x in f[10].split(",")]
        pd, pm, pr = [int(x) for x in f[11].split(",")]
        tr = []
        if f[12] != "-":
            for t in f[12].rstrip(";").split(";"):
                k, jj, cy, ins, dec = [int(x) for x in t.split(":")]
                tr.append((k, jj, cy, ins, dec))
        ran = c[cn["box_objs"]] > 0
        b = dict(ok=f[0] == "B", ran=ran, nt=(c[cn["box_objs"]] + c[cn["skipped"]]) // 2, m=c[cn["live_rows"]], rows_in=c[cn["rows_in"]],
                 rej=c[cn["rej_chain"]], tight=c[cn["tight_pt"]], proj=c[cn["proj"]], lpr=c[cn["lp_rows"]], tp=c[cn["tight_proj"]],
                 Ci=subs[11], Cc=subc[11], Li=subs[13], Lc=subc[13], lp_row=c[cn["lp_row"]], it_row=c[cn["it_row"]],
                 steps=c[cn["steps"]], eng=c[cn["engine_lps"]], fb=c[cn["fallbacks"]], skipped=c[cn["skipped"]],
                 a1=c[cn["aud_rej_keeps"]], a2=c[cn["aud_tight_drops"]], X=c[cn["aud_lp_cyc"]], Xi=c[cn["aud_lp_ins"]], a1u=c[cn["aud_rej_undec"]], a2d=c[cn["aud_tight_dup"]], par=(pd, pm, pr), tr=tr, bc=int(f[2]), bi=int(f[3]))
        b["D"] = b["rej"] + b["tight"]
        b["called"] = (c[cn["box_objs"]] + c[cn["skipped"]]) > 0
        b["allcut"] = b["called"] and c[cn["box_objs"]] == 0
        b["rt"] = subc[12]
        builds.append(b)
    return j, builds


def fit(builds):
    """least squares y = a*lp + b*it (no intercept) on the per-build row-LP cost; returns (a, b, mean abs rel residual)"""
    out = {}
    for key, yk in (("i", "Li"), ("c", "Lc")):
        s11 = s12 = s22 = t1 = t2 = 0.0
        pts = []
        for b in builds:
            if b["lpr"] > 0 and b["lp_row"] > 0:
                x1, x2, y = b["lp_row"], b["it_row"], b[yk]
                s11 += x1 * x1; s12 += x1 * x2; s22 += x2 * x2; t1 += x1 * y; t2 += x2 * y
                pts.append((x1, x2, y))
        det = s11 * s22 - s12 * s12
        if len(pts) < 3 or abs(det) < 1e-9 * (s11 * s22 + 1):
            out[key] = None
            continue
        a = (t1 * s22 - t2 * s12) / det
        bb = (s11 * t2 - s12 * t1) / det
        ym = sum(p[2] for p in pts) / len(pts)
        sst = sum((p[2] - ym) ** 2 for p in pts) or 1.0
        sse = sum((p[2] - a * p[0] - bb * p[1]) ** 2 for p in pts)
        out[key] = (a, bb, 1 - sse / sst)
    return out


def main():
    probs = [os.path.basename(p)[:-7] for p in sorted(glob.glob(f"{OUT}/*.reglog"))]
    probs = [p for p in probs if os.path.exists(f"{OUT}/{p}.json")]
    order = [p for p in LOSERS if p in probs] + [p for p in probs if p not in LOSERS]
    data = {}
    for p in order:
        j, bs = parse(p)
        tc, ti = total_of(j)
        offp = f"{OUT}/{p}.off.json"
        off = total_of(load_json(offp)) if os.path.exists(offp) else None
        offreg = load_json(offp)["regions"] if os.path.exists(offp) else None
        ch = [b for b in bs if b["ran"]]
        oks = [b for b in ch if b["ok"]]
        Lc = (sum(b["Lc"] for b in oks) / max(1, sum(b["lpr"] for b in oks)))
        Li = (sum(b["Li"] for b in oks) / max(1, sum(b["lpr"] for b in oks)))
        data[p] = dict(j=j, bs=bs, ch=ch, oks=oks, tc=tc, ti=ti, Lc=Lc, Li=Li, off=off, offreg=offreg, fit=fit(oks))

    # projection test: cost per row of the non-LP row tests, calibrated on the builds whose box cut left out every objective (all rows go through
    # the projection test there): k cycles per (m rows * m * nt). X = LP cost of the chain-decided rows + D rows * k * m * nt (upper estimate: early exits count as full).
    ac = [b for p in order for b in data[p]["bs"] if b["allcut"] and b["ok"]]
    KK = sum(b["rt"] - b["Lc"] for b in ac) / max(1, sum(b["m"] * b["m"] * b["nt"] for b in ac))
    for p in order:
        for b in data[p]["oks"]:
            b["Xlp"] = b["X"]
            b["Xproj"] = b["D"] * KK * b["m"] * b["nt"]
            b["X"] = b["Xlp"] + b["Xproj"]
    # L of a problem with fewer than 30 row LPs (no basis for a mean): the pooled mean of the problems with the same nt, else of all
    def pooled(key):
        by = {}
        for p in order:
            d = data[p]
            if sum(b["lpr"] for b in d["oks"]) >= 30:
                nt = max(b["nt"] for b in d["ch"])
                e = by.setdefault(nt, [0, 0]); e[0] += sum(b[key] for b in d["oks"]); e[1] += sum(b["lpr"] for b in d["oks"])
        allv = [sum(v[0] for v in by.values()), sum(v[1] for v in by.values())]
        return by, allv
    for key, dk in (("Lc", "Lc"), ("Li", "Li")):
        by, allv = pooled(dk)
        for p in order:
            d = data[p]
            if d["ch"] and sum(b["lpr"] for b in d["oks"]) < 30:
                nt = max(b["nt"] for b in d["ch"])
                v = by.get(nt, allv)
                d[key] = v[0] / v[1]
                d["Lpooled"] = True
    print("## 1. Per problem: chain share, D, R, L\n")
    print("Cycles and instructions of the instrumented gate build, one repetition; the solve total is from the counting repetition, the per-build values from the logged solve. C = box chain call (engine fallbacks included), D = rows the chain decided (rejected by the chain box plus tight at a chain point), R = rows left to per-row LPs, L = mean per-row LP cost (row-LP sub-phase / rows sent to an LP).\n")
    print("| problem | regions | builds (ok/failed, chain ran) | nt | solve Mcyc | C share (cyc) | C share (instr) | failed-build C share | rows m (mean) | D/build | D/m | R/build | C/build (kcyc) | L (kcyc) | D*L/build (kcyc) | X = LP cost + projection test of the chain-decided rows/build (kcyc) | tight rows also done by the projection | LP setup per LP (kinstr) | per iteration (kinstr) | R^2 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for p in order:
        d = data[p]
        ch, oks = d["ch"], d["oks"]
        if not ch:
            print(f"| {p} | {d['j']['regions']} | {len(d['bs'])} (no chain: nt below 6) | | {d['tc']/1e6:.1f} | 0 | 0 | | | | | | | | | | | | | |")
            continue
        nt = max(b["nt"] for b in ch)
        C = sum(b["Cc"] for b in ch); Ci = sum(b["Ci"] for b in ch)
        Cf = sum(b["Cc"] for b in ch if not b["ok"])
        n = len(oks) or 1
        D = sum(b["D"] for b in oks); M = sum(b["m"] for b in oks); R = sum(b["lpr"] for b in oks)
        tp = sum(b["tp"] for b in oks); tight = sum(b["tight"] for b in oks)
        ft = d["fit"]["i"]
        fts = f"{ft[0]/1e3:.2f} | {ft[1]/1e3:.2f} | {ft[2]:.2f}" if ft else "- | - | -"
        print(f"| {p} | {d['j']['regions']} | {len(oks)}/{len(ch)-len(oks)}, {len(ch)} | {nt} | {d['tc']/1e6:.1f} | {100*C/d['tc']:.1f}% | {100*Ci/d['ti']:.1f}% | {100*Cf/d['tc']:.1f}% | {M/n:.1f} | {D/n:.1f} | {D/max(1,M):.2f} | {R/n:.1f} | {C/len(ch)/1e3:.1f} | {d['Lc']/1e3:.2f}{'*' if d.get('Lpooled') else ''} | {D*d['Lc']/n/1e3:.1f} | {sum(b['X'] for b in oks)/n/1e3:.1f} ({sum(b['Xlp'] for b in oks)/n/1e3:.1f} LP) | {tp}/{tight} | {fts} |")

    print("\n## 2. Oracle: skip the chain exactly where C > D*L (successful builds)\n")
    print("Saving = sum over those builds of (C - D*L), as a percentage of the solve total. The first oracle uses the problem's mean L (a problem with under 30 row LPs gets the pooled mean of the problems with the same nt, marked *). The measured oracle replaces D*L by X: the projection test of the D rows (calibrated on the builds whose box cut leaves out every objective, k = %.3g cycles per m^2 nt, an upper estimate) plus the cost of the per-row LPs that" % KK + " the chain-decided rows would need without the chain (every rejected row, and every tight row that the projection test would not decide), timed in the logged solve; the saving is still a model, because a skipped build also withdraws its box points from its children.\n")
    print("| problem | builds skipped by the oracle (D*L) | oracle saving (cyc), C > D*L | oracle saving (instr) | oracle with measured LP costs (cyc), C > X | builds skipped (measured) | oracle with measured costs (instr) | share of C spent in failed builds | chain off, shared builder: total cyc ratio | instr ratio | regions on/off |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    orc = {}; orx = {}
    for p in order:
        d = data[p]
        ch, oks = d["ch"], d["oks"]
        if not ch:
            continue
        sc = si = se = sei = 0.0
        ns = nx = 0
        for b in oks:
            g = b["Cc"] - b["D"] * d["Lc"]
            if g > 0:
                sc += g; ns += 1
                si += max(0.0, b["Ci"] - b["D"] * d["Li"])
            if b["Cc"] > b["X"]:
                se += b["Cc"] - b["X"]; nx += 1
            sei += max(0.0, b["Ci"] - b["Xi"])
        orc[p] = 100 * sc / d["tc"]
        orx[p] = 100 * se / d["tc"]
        off = d["off"]
        offs = f"{off[0]/d['tc']:.2f} | {off[1]/d['ti']:.2f} | {d['j']['regions']}/{d['offreg']}" if off else "- | - | -"
        wf = sum(b["Cc"] for b in ch if not b["ok"])
        print(f"| {p} | {ns}/{len(oks)} | {orc[p]:.2f}% | {100*si/d['ti']:.2f}% | {100*se/d['tc']:.2f}% | {nx}/{len(oks)} | {100*sei/d['ti']:.2f}% | {100*wf/max(1,sum(b['Cc'] for b in ch)):.1f}% | {offs} |")

    # rules
    def feats(b):
        pd, pm, pr = b["par"]
        return {
            "m_c": b["m"],
            "m_c/nt": b["m"] / max(1, b["nt"]),
            "nt": b["nt"],
            "parent decided fraction": (pd / pm) if pr == 1 and pm > 0 else None,
            "parent decided rows": pd if pr == 1 else None,
            "m_c*nt": b["m"] * b["nt"],
            "parent decided rows/nt": (pd / b["nt"]) if pr == 1 else None,
        }

    rules = []
    for fn in ("m_c", "m_c/nt", "parent decided fraction", "parent decided rows"):
        rules.append(("skip if %s < T" % fn, fn, "lt"))
    for fn in ("m_c*nt", "parent decided rows/nt"):
        rules.append(("skip if %s < T" % fn, fn, "lt"))
    rules.append(("skip if m_c >= T", "m_c", "ge"))
    rules.append(("skip if m_c/nt >= T", "m_c/nt", "ge"))
    rules.append(("skip if nt <= T", "nt", "lt"))
    rules.append(("skip if nt >= T", "nt", "ge"))
    probs_ch = [p for p in order if data[p]["ch"]]

    def saving_rule(p, fn, dirn, T):
        d = data[p]
        s = 0.0
        for b in d["oks"]:
            v = feats(b)[fn]
            if v is None:
                continue
            hit = (v < T) if dirn == "lt" else (v >= T)
            if fn == "nt" and dirn == "lt":
                hit = v <= T
            if hit:
                s += b["Cc"] - b["X"]
        return 100 * s / d["tc"]

    def saving_prefix(p, K, J, frac):
        d = data[p]
        s = 0.0
        for b in d["oks"]:
            tr = b["tr"]
            if len(tr) <= K:
                continue  # the chain is over within K steps: nothing to stop
            k, jj, cy, ins, dec = tr[K - 1]
            thr = J * b["m"] if frac else J
            if dec < thr:
                s += (b["Cc"] - cy) - b["X"] * (b["D"] - dec) / max(1, b["D"])
        return 100 * s / d["tc"]

    def grid(fn):
        vals = sorted(set(round(feats(b)[fn], 3) for p in probs_ch for b in data[p]["oks"] if feats(b)[fn] is not None))
        if len(vals) > 60:
            vals = [vals[int(i * (len(vals) - 1) / 59)] for i in range(60)]
        return vals

    allp = probs_ch
    best = []  # (name, param text, per-problem savings)
    TOL = -0.3  # a rule may not cost any problem more than 0.3 points of its solve

    def pick(cands):
        # cands: list of (text, {problem: saving}); the best by mean saving over the six losers among those with worst problem >= TOL; else by mean over all
        ok = [(t, s) for t, s in cands if min(s.values()) >= TOL]
        if not ok:
            return None
        L = [p for p in LOSERS if p in allp]
        return max(ok, key=lambda ts: (sum(ts[1][p] for p in L) / max(1, len(L)), sum(ts[1].values())))

    for name, fn, dirn in rules:
        cands = [(f"T = {T}", {p: saving_rule(p, fn, dirn, T) for p in allp}) for T in grid(fn)]
        r = pick(cands)
        best.append((name, r))
    cands = []
    for K in (2, 3, 4, 6, 8, 10, 12):
        for J in (1, 2, 3, 4, 6, 8, 12, 16, 24):
            cands.append((f"stop after k = {K} steps if fewer than {J} rows decided", {p: saving_prefix(p, K, J, False) for p in allp}))
        for J in (0.05, 0.1, 0.2, 0.3, 0.5):
            cands.append((f"stop after k = {K} steps if fewer than {int(J*100)}% of m_c decided", {p: saving_prefix(p, K, J, True) for p in allp}))
    best.append(("early stop (chain's own progress)", pick(cands)))

    print(f"\n## 3. Rules: saving as a percentage of the solve (cycles), chosen threshold = best mean over the six losers with no problem worse than {-TOL:.1f} points\n")
    print("Skip rules turn the whole chain off for a build; the early-stop rule keeps the rows decided so far and sends the rest to LPs (saving = C - C_k - X*(D - D_k)/D). Savings use the measured cost X of the LPs the chain-decided rows would need (early stop: X scaled by the share of D decided after step k), so they are model values; they leave out the effect on the children's chains.\n")
    hdr = "| rule | threshold | " + " | ".join(allp) + " | mean (6 losers) | mean (all) | closeness to the oracle (all) |"
    print(hdr)
    print("|" + "---|" * (len(allp) + 5))
    print("| oracle (measured X) | per build | " + " | ".join(f"{orx[p]:.2f}" for p in allp) + f" | {sum(orx[p] for p in LOSERS if p in orx)/max(1,len([p for p in LOSERS if p in orx])):.2f} | {sum(orx.values())/len(orx):.2f} | 1.00 |")
    for name, r in best:
        if r is None:
            print(f"| {name} | none within the limit | " + " | ".join("" for _ in allp) + " | | | |")
            continue
        t, s = r
        L = [p for p in LOSERS if p in allp]
        print(f"| {name} | {t} | " + " | ".join(f"{s[p]:.2f}" for p in allp) + f" | {sum(s[p] for p in L)/max(1,len(L)):.2f} | {sum(s.values())/len(s):.2f} | {sum(s.values())/max(1e-9,sum(orx.values())):.2f} |")

    print("\n## 4. Audit: rows the chain decided differently from the per-row LP (logged solve only)\n")
    print("A row the chain rejects but the LP keeps (rej_keeps), and a row tight at a chain point that the LP drops (tight_drops, for example duplicates of one hyperplane), counted over successful builds; undecided LPs count as kept.\n")
    print("| problem | rows rejected by the chain | rej_keeps (of which the LP was undecided) | rows tight at chain points | tight_drops (of which duplicates of another row) |")
    print("|---|---|---|---|---|")
    for p in allp:
        oks = data[p]["oks"]
        print(f"| {p} | {sum(b['rej'] for b in oks)} | {sum(b['a1'] for b in oks)} ({sum(b['a1u'] for b in oks)}) | {sum(b['tight'] for b in oks)} | {sum(b['a2'] for b in oks)} ({sum(b['a2d'] for b in oks)}) |")



    # all-cut builds
    print("\n## 5. Builds whose box cut leaves out every objective (idle chain call)\n")
    print(f"These builds call `box_chain_cut` but every objective is cut, so the call is idle; the census above (table 1) lists only builds with at least one objective. The projection constant k = {KK:.3g} cycles per m^2 nt comes from them. Cost columns: C = chain call, rows = the row tests of the build including real row LPs; for all-cut builds measured (row-test sub-phase), for full-chain builds estimated as real row-LP cost plus (m - D) projection tests at k (the logged row-test sub-phase there contains the audit LPs); successful builds only. Extending the all-cut cost to every full-chain build: saving = n_full * (mean full - mean all-cut) / solve; the sample is selected (children of full-chain parents), so it is indicative.\n")
    print("| problem | chain calls | all-cut builds | idle C per call (kcyc) | idle C share of solve | C share incl. idle | full-chain build: C + rows (kcyc) | all-cut build: C + rows (kcyc) | all-cut: row LPs/build (kcyc/LP) | full-chain: real row LPs/build, mean X per real LP (kcyc) | extension saving |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for p in order:
        d = data[p]
        called = [b for b in d["bs"] if b["called"]]
        acs = [b for b in called if b["allcut"] and b["ok"]]
        if not acs:
            continue
        full = [b for b in d["oks"]]
        idle = sum(b["Cc"] for b in acs)
        Call = sum(b["Cc"] for b in called)
        fc = sum(b["Cc"] + b["Lc"] + (b["m"] - b["D"]) * KK * b["m"] * b["nt"] for b in full) / max(1, len(full))
        ac_ = sum(b["Cc"] + b["rt"] for b in acs) / len(acs)
        acl = sum(b["lpr"] for b in acs) / len(acs)
        acc = sum(b["Lc"] for b in acs) / max(1, sum(b["lpr"] for b in acs))
        print(f"| {p} | {len(called)} | {len(acs)} | {idle/len(acs)/1e3:.1f} | {100*idle/d['tc']:.1f}% | {100*Call/d['tc']:.1f}% | {fc/1e3:.0f} | {ac_/1e3:.0f} | {acl:.1f} ({acc/1e3:.1f}) | {sum(b['lpr'] for b in full)/len(full):.1f} real, {sum(b['Xlp'] for b in full)/max(1,sum(b['lpr'] for b in full))/1e3:.1f} mean X/real-LP | {100*len(full)*(fc-ac_)/d['tc']:.1f}% |")


main()
