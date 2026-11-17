#!/usr/bin/env python3
"""Reads out/<problem>/{<p>.cand.tsv, <p>.shadow.tsv, <p>.json, <p>.node.txt} and prints per-instance numbers for ideas 1 to 5 as JSON
(results.json) and as markdown tables (tables.md). usage: analyze.py <outdir> <resultsdir>"""
import csv, json, os, sys, statistics as st

CLS = ["uncertified", "case1_toggle", "case1_basis", "rank1_member", "walk_leaf", "across_probe", "resolve_fallback"]
OUT = {0: "built", 1: "rescued", 2: "Empty", 3: "Singular", 4: "Thin", 5: "Undecided", 7: "forced", 8: "margin"}
EXIT = {0: "-", 1: "zero row", 2: "pair bound", 3: "no start", 4: "cold LP failed", 5: "radius<=thr", 6: "rank deficient", 7: "guard"}


def rd(path):
    import gzip
    rows = []
    with (gzip.open(path + ".gz", "rt") if not os.path.exists(path) else open(path)) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            rows.append(r)
    return rows


def fl(x):
    try:
        return float(x)
    except Exception:
        return float("nan")


def num(r, k):
    v = r.get(k, "")
    return 0.0 if v in ("", None) else fl(v)


def med(v):
    v = [x for x in v if x == x]
    return st.median(v) if v else float("nan")


def main(od, rd_):
    res = {}
    for p in sorted(os.listdir(od)):
        d = os.path.join(od, p)
        jf = os.path.join(d, p + ".json")
        if not os.path.exists(jf):
            continue
        j = json.load(open(jf))
        tsc = j["tsc_per_ns"]
        r1, r2 = j["run1"], j["run2"]
        cand = rd(os.path.join(d, p + ".cand.tsv"))
        sh = [r for r in rd(os.path.join(d, p + ".shadow.tsv")) if r["sh_m"] != ""]
        plain_ms = float("nan")
        node = ""
        for line in open(os.path.join(d, p + ".node.txt")):
            t = line.split()
            if t and t[0] == "plain":
                plain_ms = fl(t[4]) if len(t) > 4 else float("nan")
            node += line.strip() + "; "
        solve_ns = (r1["wall_cyc"] - r1["ovh_cyc"]) / tsc
        solve_i = r1["wall_instr"] - r1["ovh_instr"]
        o = {"nt": int(num(cand[0], "nt")) if cand else 0, "regions": j["regions"], "cands": len(cand), "plain_ms": plain_ms, "solve_ms_census": solve_ns / 1e6, "solve_instr": solve_i, "node": node}
        built = [r for r in cand if num(r, "outcome") in (0, 1)]
        o["built"] = len(built)
        # ---- idea 1
        cls = {}
        for r in cand:
            c = int(num(r, "cls"))
            e = cls.setdefault(c, {"n": 0, "out": {}, "tot_ns": 0.0, "cheb_ns": 0.0, "cheb_cold": 0, "retried": 0, "retry_ns": 0.0, "fail_ns": 0.0, "acr_ok": 0, "acr_n": 0, "ratio": []})
            e["n"] += 1
            k = OUT.get(int(num(r, "outcome")), "?")
            e["out"][k] = e["out"].get(k, 0) + 1
            e["tot_ns"] += num(r, "tot_c") / tsc
            e["cheb_ns"] += num(r, "cheb_c") / tsc
            e["cheb_cold"] += num(r, "cheb_cold") > 0
            e["retried"] += num(r, "retried") > 0
            e["retry_ns"] += num(r, "retry_c") / tsc
            if num(r, "outcome") not in (0, 1):
                e["fail_ns"] += num(r, "tot_c") / tsc
            ok = num(r, "across_ok")
            if ok >= 0 and c in (1, 2, 3, 4):
                e["acr_n"] += 1
                e["acr_ok"] += ok == 1
                if ok == 1:
                    e["ratio"].append(num(r, "across_ratio"))
        o["cls"] = {CLS[c]: {**v, "ratio_med": med(v["ratio"]), "ratio": None} for c, v in cls.items()}
        cert = [r for r in cand if 1 <= int(num(r, "cls")) <= 4]
        cert_built = [r for r in cert if num(r, "outcome") in (0, 1)]
        cert_fail = [r for r in cert if num(r, "outcome") not in (0, 1)]
        o["cert_n"] = len(cert)
        o["cert_built"] = len(cert_built)
        o["cert_fail"] = len(cert_fail)
        o["cert_fail_list"] = [{"seq": int(num(r, "seq")), "cls": CLS[int(num(r, "cls"))], "outcome": OUT.get(int(num(r, "outcome"))), "exit": EXIT.get(int(num(r, "exit"))), "warm_r": r["warm_r"], "cold_r": r["cold_r"]} for r in cert_fail]
        cheb_rep = sum(num(r, "cheb_c") for r in cert_built if num(r, "across_ok") == 1) / tsc
        cheb_all_cert = sum(num(r, "cheb_c") for r in cert_built) / tsc
        o["i1_cheb_replaceable_ms"] = cheb_rep / 1e6
        o["i1_cheb_certified_built_ms"] = cheb_all_cert / 1e6
        o["i1_cheb_total_ms"] = sum(num(r, "cheb_c") for r in cand) / tsc / 1e6
        o["i1_retry_cert_ms"] = sum(num(r, "retry_c") for r in cert) / tsc / 1e6
        o["i1_fail_cert_ms"] = sum(num(r, "tot_c") for r in cert_fail) / tsc / 1e6
        o["i1_fail_all_ms"] = sum(num(r, "tot_c") for r in cand if num(r, "outcome") not in (0, 1)) / tsc / 1e6
        o["i1_tot_all_ms"] = sum(num(r, "tot_c") for r in cand) / tsc / 1e6
        # ---- idea 2
        def share(rs, key="k_any"):
            a = sum(num(r, key) for r in rs)
            b = sum(num(r, "n_lam") + num(r, "n_reg") for r in rs)
            return a / b if b else float("nan")
        bs = sorted(built, key=lambda r: num(r, "seq"))
        n = len(bs)
        q = [bs[: n // 4], bs[n // 4 : n // 2], bs[n // 2 : 3 * n // 4], bs[3 * n // 4 :]] if n >= 4 else [bs] * 4
        o["i2_share_mean"] = share(bs)
        o["i2_share_quart"] = [share(x) for x in q]
        o["i2_share_F"] = share(bs, "k_f")
        o["i2_share_B"] = share(bs, "k_b")
        o["i2_share_pend"] = share(bs, "k_p")
        o["i2_per_region_mean"] = st.mean([num(r, "k_any") / max(1, num(r, "n_lam") + num(r, "n_reg")) for r in bs]) if bs else float("nan")
        o["i2_known_per_build"] = st.mean([num(r, "k_any") for r in bs]) if bs else float("nan")
        o["i2_nontheta_mean"] = st.mean([num(r, "n_lam") + num(r, "n_reg") for r in bs]) if bs else float("nan")
        o["i2_theta_share"] = sum(num(r, "n_om") for r in bs) / max(1, sum(num(r, "n_fac") for r in bs))
        o["i2_n_pred"] = sum(num(r, "n_pred") for r in bs)
        o["i2_pred_miss"] = sum(num(r, "pred_miss") for r in bs)
        o["i2_id_wrong"] = sum(num(r, "id_wrong") for r in bs)
        o["i2_regions_with_miss"] = sum(1 for r in bs if num(r, "pred_miss") > 0)
        o["i2_F_missing"] = sum(1 for r in bs if r["k_f"] == "0" and int(num(r, "cls")) != 0 and int(num(r, "cls")) != 5 and int(num(r, "cls")) != 6 and (num(r, "n_lam") + num(r, "n_reg")) > 0)
        # row decision categories of the real build (lp_path only)
        lp = [r for r in built if num(r, "path") == 2]
        o["lp_path_regions"] = len(lp)
        o["rows_in"] = sum(num(r, "rows_in") for r in lp)
        for k in ("n_rbox", "n_rpt", "n_rproj", "n_rlp"):
            o[k] = sum(num(r, k) for r in lp)
        o["k_lp_n"] = sum(num(r, "k_lp") for r in lp)
        o["k_lp_ok"] = sum(num(r, "k_lp_ok") for r in lp)
        o["k_lp_ms"] = sum(num(r, "k_lp_c") for r in lp) / tsc / 1e6
        o["k_lp_instr"] = sum(num(r, "k_lp_i") for r in lp)
        o["k_lp_piv"] = sum(num(r, "k_lp_piv") for r in lp)
        o["rlp_instr"] = sum(num(r, "rlp_i") for r in lp)
        o["rlp_ms"] = sum(num(r, "rlp_c") for r in lp) / tsc / 1e6
        o["box_ms"] = sum(num(r, "box_c") for r in lp) / tsc / 1e6
        o["post_ms_all_built"] = sum(num(r, "post_c") for r in built) / tsc / 1e6
        o["post_path_counts"] = {k: sum(1 for r in built if int(num(r, "path")) == k) for k in (1, 2, 3)}
        o["i2_rlp_saving_ms_prop"] = o["rlp_ms"] * (1 - o["i2_share_mean"]) if o["i2_share_mean"] == o["i2_share_mean"] else float("nan")
        # ---- idea 3 and 4 (shadow run, sampled regions)
        sh_b = [r for r in sh if num(r, "outcome") in (0, 1)]
        o["sh_n"] = len(sh_b)
        if sh_b:
            post_c = sum(num(r, "post_c") for r in sh_b)
            post_i = sum(num(r, "post_i") for r in sh_b)
            o["sh_post_ms"] = post_c / tsc / 1e6
            for v in ("v0", "v1", "v2"):
                c = sum(num(r, v + "_c") for r in sh_b)
                i = sum(num(r, v + "_i") for r in sh_b)
                o[f"sh_{v}_ms"] = c / tsc / 1e6
                o[f"sh_{v}_cyc_ratio"] = c / post_c if post_c else float("nan")
                o[f"sh_{v}_instr_ratio"] = i / post_i if post_i else float("nan")
                o[f"sh_{v}_lps"] = sum(num(r, v + "_lps") for r in sh_b)
                o[f"sh_{v}_lp_rows_avg"] = sum(num(r, v + "_rows") for r in sh_b) / max(1, o[f"sh_{v}_lps"])
                o[f"sh_{v}_piv"] = sum(num(r, v + "_piv") for r in sh_b)
                o[f"sh_{v}_rays"] = sum(num(r, v + "_rays") for r in sh_b)
                o[f"sh_{v}_rej"] = sum(num(r, v + "_rej") for r in sh_b)
                o[f"sh_{v}_proj"] = sum(num(r, v + "_proj") for r in sh_b)
                o[f"sh_{v}_miss"] = sum(num(r, v + "_miss") for r in sh_b)
                o[f"sh_{v}_weak"] = sum(num(r, v + "_weak") for r in sh_b)
                o[f"sh_{v}_extra"] = sum(num(r, v + "_extra") for r in sh_b)
                o[f"sh_{v}_fail"] = sum(num(r, v + "_fail") for r in sh_b)
                o[f"sh_{v}_regions_mismatch"] = sum(1 for r in sh_b if num(r, v + "_miss") + num(r, v + "_extra") > 0)
            o["sh_v2_rest"] = sum(num(r, "v2_rest") for r in sh_b)
            o["sh_real_rlp_ms"] = sum(num(r, "rlp_c") for r in sh_b) / tsc / 1e6
            o["sh_real_rlp_n_rows_avg"] = sum(num(r, "rows_live") for r in sh_b) / max(1, len(sh_b))
            o["sh_real_fac"] = sum(num(r, "sh_real") for r in sh_b)
            o["sh_seeds"] = sum(num(r, "sh_seeds") for r in sh_b)
            o["sh_seed_wrong"] = sum(num(r, "sh_seedwrong") for r in sh_b)
            o["sh_real_rlp"] = sum(num(r, "n_rlp") for r in sh_b)
            o["sh_real_rlp_piv"] = sum(num(r, "rlp_piv") for r in sh_b)
            o["sh_real_post_piv"] = sum(num(r, "post_piv") for r in sh_b)
            o["sh_real_box_steps"] = sum(num(r, "box_steps") for r in sh_b)
            o["sh_real_box_eng"] = sum(num(r, "box_eng") for r in sh_b)
            o["sh_real_rows_in"] = sum(num(r, "rows_in") for r in sh_b)
            # saving: replace the real post-Cheb phase (box chain + row tests, or vertex clip) by the seeded Clarkson
            tot_built_post = sum(num(r, "post_c") for r in built) / tsc
            frac = 1 - (o["sh_v1_ms"] / o["sh_post_ms"]) if o["sh_post_ms"] else float("nan")
            o["i3_saving_frac_of_post"] = frac
            o["i3_saving_ms"] = frac * tot_built_post / 1e6 if frac == frac else float("nan")
            o["i3_saving_frac_unseeded"] = 1 - (o["sh_v0_ms"] / o["sh_post_ms"]) if o["sh_post_ms"] else float("nan")
            o["i3_saving_ms_unseeded"] = o["i3_saving_frac_unseeded"] * tot_built_post / 1e6
            # hybrid: keep the real box chain and its free row decisions, replace the per-row LPs (over all rows) by Clarkson LPs over the facets
            rl = o["sh_real_rlp_ms"]
            o["i3h_rlp_ms_shadowed"] = rl
            o["i3h_v2_ms"] = o["sh_v2_ms"]
            o["i3h_saving_frac_of_rlp"] = 1 - o["sh_v2_ms"] / rl if rl else float("nan")
            tot_rlp = sum(num(r, "rlp_c") for r in built) / tsc
            o["i3h_saving_ms"] = o["i3h_saving_frac_of_rlp"] * tot_rlp / 1e6 if rl else float("nan")
            o["i3h_piv_ratio"] = o["sh_v2_piv"] / o["sh_real_rlp_piv"] if o["sh_real_rlp_piv"] else float("nan")
            o["i3h_lp_ratio"] = o["sh_v2_lps"] / o["sh_real_rlp"] if o["sh_real_rlp"] else float("nan")
            o["i3h_instr_ratio"] = sum(num(r, "v2_i") for r in sh_b) / max(1, sum(num(r, "rlp_i") for r in sh_b))
            o["i3_saving_instr_frac"] = 1 - o["sh_v1_instr_ratio"] if o["sh_v1_instr_ratio"] == o["sh_v1_instr_ratio"] else float("nan")
            ch = [r for r in sh_b if r["c0_steps"] != ""]
            o["i4_n"] = len(ch)
            if ch:
                o["i4_steps_cold"] = sum(num(r, "c0_steps") for r in ch)
                o["i4_steps_start"] = sum(num(r, "c1_steps") for r in ch)
                o["i4_steps_actual"] = sum(num(r, "box_steps") for r in ch)
                o["i4_eng_cold"] = sum(num(r, "c0_eng") for r in ch)
                o["i4_eng_start"] = sum(num(r, "c1_eng") for r in ch)
                o["i4_eng_actual"] = sum(num(r, "box_eng") for r in ch)
                o["i4_ms_cold"] = sum(num(r, "c0_c") for r in ch) / tsc / 1e6
                o["i4_ms_start"] = sum(num(r, "c1_c") for r in ch) / tsc / 1e6
                o["i4_ms_actual"] = sum(num(r, "box_c") for r in ch) / tsc / 1e6
                o["i4_pb_total"] = sum(num(r, "pb_total") for r in ch)
                o["i4_pb_feas"] = sum(num(r, "pb_feas") for r in ch)
        # ---- idea 5
        rp = r1["replay"]
        if rp:
            o["i5_regions"], o["i5_mean_deg"] = rp[0], rp[1]
            o["i2_ceiling"] = rp[1] / o["i2_nontheta_mean"] if o.get("i2_nontheta_mean") else float("nan")
            for k, nm in enumerate(("fifo", "most_built_first", "lifo")):
                o[f"i5_{nm}_share"], o[f"i5_{nm}_builds"], o[f"i5_{nm}_known"], o[f"i5_{nm}_deg"] = rp[2 + 4 * k : 6 + 4 * k]
        # certified candidates that did not build: by (class, outcome, exit), with cold radius quantiles
        fh = {}
        for r in cert_fail:
            k = f"{CLS[int(num(r, 'cls'))]}|{OUT.get(int(num(r, 'outcome')))}|{EXIT.get(int(num(r, 'exit')))}"
            e = fh.setdefault(k, {"n": 0, "r": []})
            e["n"] += 1
            e["r"].append(fl(r["cold_r"]) if r["cold_r"] not in ("NaN", "nan") else fl(r["warm_r"]))
        o["cert_fail_hist"] = {k: {"n": v["n"], "r_med": med(v["r"]), "r_max": max([x for x in v["r"] if x == x] or [float("nan")])} for k, v in fh.items()}
        ar = [num(r, "across_ratio") for r in cert_built if num(r, "across_ok") == 1]
        o["across_ok_frac"] = sum(1 for r in cert_built if num(r, "across_ok") == 1) / max(1, sum(1 for r in cert_built if num(r, "across_ok") >= 0))
        o["across_ratio_med"] = med(ar)
        o["suspects"] = r1["suspects"]
        res[p] = o
    os.makedirs(rd_, exist_ok=True)
    json.dump(res, open(os.path.join(rd_, "results.json"), "w"), indent=1)
    print(json.dumps({k: {a: b for a, b in v.items() if not isinstance(b, (dict, list))} for k, v in res.items()}, indent=1)[:20000])


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
