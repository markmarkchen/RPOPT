#!/usr/bin/env python3
"""Tables of bench/results/mplcp_sat_census.md from the `SATC` lines of the census build.
usage: analyze.py <dir with sets/*.err and ws/*.err>  (python3 -I analyze.py <dir>); the raw SATC lines are in bench/results/mplcp_sat_census_raw/{sets,ws}.txt
(a directory holding sets.txt and ws.txt of that form is read directly)
Row layout of "rows": [sat, kn, class, pmatch, fs, n, instr, walk_instr, emit, new, acj, ac, oth, across, instr_new]
  sat 0 not saturated, 1 saturated, 2 unknown;  kn 0 some A+c-j unknown, 1 all in Seen (not all built), 2 all built, 3 not computed
  class 0 P- empty, 1 all members known, 2 members tested all empty, 3 member found, 10+r refused with reason r (then the walk)
  pmatch 0 no provenance, 1 provenance row = vanishing row, 2 differ
"""
import json, os, re, sys, statistics, collections

CL = {0: "P- empty", 1: "all members known", 2: "members empty", 3: "member found"}
RS = {0: "forced none", 1: "shape", 2: "slack row", 3: "pivot", 4: "z column", 5: "law", 6: "band mult.", 7: "tie", 8: "const tie", 9: "empty guard", 10: "LP undecided"}


def cname(c):
    return CL.get(c, "refused: reason %d (%s)" % (c - 10, RS.get(c - 10, "?")))


def load(d):
    out = {}
    for kind in ("sets", "ws"):
        raw = os.path.join(d, kind + ".txt")
        if os.path.isfile(raw):  # bench/results/mplcp_sat_census_raw
            for line in open(raw):
                name, js = line.rstrip("\n").split("\t", 1)
                out[(kind, name)] = json.loads(re.sub(r'\((\d+), (\d+)\)', r'[\1, \2]', js))
            continue
        p = os.path.join(d, kind)
        if not os.path.isdir(p):
            continue
        for f in sorted(os.listdir(p)):
            if not f.endswith(".err"):
                continue
            for line in open(os.path.join(p, f)):
                if line.startswith("SATC "):
                    out[(kind, f[:-4])] = json.loads(re.sub(r'\((\d+), (\d+)\)', r'[\1, \2]', line[5:]))
    return out


def rows(r):
    for x in r["rows"]:
        yield dict(zip("sat kn cls pm fs n instr walk emit new acj ac oth across instr_new".split(), x))


def agg(runs, pred):
    a = collections.defaultdict(lambda: collections.Counter())
    for r in runs:
        for x in rows(r):
            if pred(x):
                for k in "n instr walk emit new acj ac oth across instr_new".split():
                    a[x["cls"]][k] += x[k]
    return a


def M(x):
    return "%.3f" % (x / 1e6)


def main(d):
    data = load(d)
    for kind in ("sets", "ws"):
        runs = [v for k, v in data.items() if k[0] == kind]
        names = [k[1] for k in data if k[0] == kind]
        print("\n## %s: %d runs with a SATC line\n" % (kind, len(runs)))
        tot = sum(r["total_instr"] for r in runs)
        # A: every facet reaching rank-1, by saturation and knowledge
        print("Facets reaching the rank-1 machinery (count; instructions in M of the `adjacent` call), all runs summed (solve total %s M instructions)\n" % M(tot))
        print("| saturated | A+{c}-{j} all in Seen | facets | instr (M) | share of solve |")
        print("|---|---|--:|--:|--:|")
        for sat in (1, 0, 2):
            for kn, lab in ((2, "all built"), (1, "all in Seen, some rejected"), (0, "some unknown"), (3, "n/a (not a single slack row)")):
                n = sum(x["n"] for r in runs for x in rows(r) if x["sat"] == sat and x["kn"] == kn)
                i = sum(x["instr"] for r in runs for x in rows(r) if x["sat"] == sat and x["kn"] == kn)
                if n:
                    print("| %s | %s | %d | %s | %.2f%% |" % ({1: "yes", 0: "no", 2: "unknown"}[sat], lab, n, M(i), 100.0 * i / tot))
        # B: the key table
        for (sat, lab) in ((1, "saturated and all A+{c}-{j} known (the candidate skip)"), (0, "not saturated, all known"), ):
            a = agg(runs, lambda x, s=sat: x["sat"] == s and x["kn"] in (1, 2))
            if not a:
                continue
            print("\nFacets %s: what the full path ended with\n" % lab)
            print("| class | facets | instr (M) | per facet | facets that emitted something | with a set or probe not in Seen | A+c-j new | A+c new | other new | Across | instr of new-emitting facets (M) |")
            print("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|")
            for c in sorted(a):
                v = a[c]
                print("| %s | %d | %s | %.0f | %d | %d | %d | %d | %d | %d | %s |" % (cname(c), v["n"], M(v["instr"]), v["instr"] / max(v["n"], 1), v["emit"], v["new"], v["acj"], v["ac"], v["oth"], v["across"], M(v["instr_new"])))
        # facet_single (the builder's flag: no other row of the unreduced system on the same hyperplane) among the candidate facets
        fsd = collections.defaultdict(lambda: [0, 0, 0])
        for r in runs:
            for x in rows(r):
                if x["sat"] == 1 and x["kn"] in (1, 2):
                    v = fsd[(x["fs"], x["cls"])]
                    v[0] += x["n"]
                    v[1] += x["new"]
                    v[2] += x["instr"]
        print("\nSaturated all-known facets by the builder's `facet_single` flag (0 false, 1 true, 2 not available) and class\n")
        print("| facet_single | class | facets | with a new set or probe | instr (M) |")
        print("|--:|---|--:|--:|--:|")
        for (fs, c) in sorted(fsd):
            v = fsd[(fs, c)]
            print("| %d | %s | %d | %d | %s |" % (fs, cname(c), v[0], v[1], M(v[2])))
        fsa = collections.defaultdict(lambda: [0, 0])
        for r in runs:
            for x in rows(r):
                if x["cls"] == 11:
                    fsa[x["fs"]][0] += x["n"]
                    fsa[x["fs"]][1] += x["instr"]
        print("\nShape refusals (reason 1) by facet_single: %s (flag: [facets, instr])" % dict(fsa))
        # provenance match among the candidate facets
        pm = collections.Counter()
        for r in runs:
            for x in rows(r):
                if x["sat"] == 1 and x["kn"] in (1, 2):
                    pm[x["pm"]] += x["n"]
        print("\nProvenance row against the scanned vanishing row, saturated all-known facets: %s (0 none, 1 same, 2 different)" % dict(pm))
        # per problem
        print("\nPer problem: candidate skip (saturated, all A+{c}-{j} in Seen)\n")
        print("| problem | nt | solve (M instr) | facets in rank-1 | saturated | cand. | cand. ending with nothing new | instr of those (M) | share of solve | cand. ending new | instr of those (M) | by class: P- empty / all known / members empty (M) | with facet_single, nothing new: facets / instr (M) / share |")
        print("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|---|")
        per = []
        for (k, r) in data.items():
            if k[0] != kind:
                continue
            tn = sum(x["n"] for x in rows(r))
            sn = sum(x["n"] for x in rows(r) if x["sat"] == 1)
            cand = [x for x in rows(r) if x["sat"] == 1 and x["kn"] in (1, 2)]
            cn = sum(x["n"] for x in cand)
            newn = sum(x["new"] for x in cand)
            inew = sum(x["instr_new"] for x in cand)
            itot = sum(x["instr"] for x in cand)
            safe_n = cn - newn
            safe_i = itot - inew
            gc = [x for x in cand if x["fs"] == 1]
            g_i = sum(x["instr"] - x["instr_new"] for x in gc)
            g_n = sum(x["n"] - x["new"] for x in gc)
            byc = {c: sum(x["instr"] - x["instr_new"] for x in cand if x["cls"] == c) for c in (0, 1, 2)}
            per.append((k[1], r["nt"], r["total_instr"], tn, sn, cn, safe_n, safe_i, newn, inew, byc, g_n, g_i))
        for (nm, nt, tot_i, tn, sn, cn, safe_n, safe_i, newn, inew, byc, g_n, g_i) in per:
            print("| %s | %d | %s | %d | %d | %d | %d | %s | %.2f%% | %d | %s | %s / %s / %s | %d / %s / %.2f%% |" % (nm, nt, M(tot_i), tn, sn, cn, safe_n, M(safe_i), 100.0 * safe_i / max(tot_i, 1), newn, M(inew), M(byc[0]), M(byc[1]), M(byc[2]), g_n, M(g_i), 100.0 * g_i / max(tot_i, 1)))
        two = [100.0 * p[7] / max(p[2], 1) for p in per if p[1] == 2]
        if two:
            print("\n2-parameter problems (nt = 2): %d runs, median share of the solve in candidate facets ending with nothing new %.2f%%, min %.2f%%, max %.2f%%" % (len(two), statistics.median(two), min(two), max(two)))
        allsh = [100.0 * p[7] / max(p[2], 1) for p in per]
        print("All runs: median %.2f%%, max %.2f%%" % (statistics.median(allsh), max(allsh)))
        # the implementable pre-scan test over every facet (whatever path the full call takes)
        def prow(r):
            for x in r.get("pre", []):
                yield dict(zip("ps pk fs oc n instr new across instr_new".split(), x))
        def ocname(c):
            return {100: "not rank-1, no neighbour (no vanishing row, known toggle, certificate)", 101: "not rank-1, only known neighbours", 102: "not rank-1, something new"}.get(c, cname(c))
        print("\nPre-scan test over every facet of every expanded region: region saturated, facet of an inactive constraint c (provenance), all A+{c}-{j} in Seen; by facet_single and by what the full path then did\n")
        print("| facet_single | full path | facets | with a new set or probe | instr (M) | instr of the new-emitting ones (M) |")
        print("|--:|---|--:|--:|--:|--:|")
        pa = collections.defaultdict(lambda: [0, 0, 0, 0])
        for r in runs:
            for x in prow(r):
                if x["ps"] == 1 and x["pk"] in (1, 2):
                    v = pa[(x["fs"], x["oc"])]
                    v[0] += x["n"]; v[1] += x["new"]; v[2] += x["instr"]; v[3] += x["instr_new"]
        for k in sorted(pa):
            v = pa[k]
            print("| %d | %s | %d | %d | %s | %s |" % (k[0], ocname(k[1]), v[0], v[1], M(v[2]), M(v[3])))
        pn = collections.Counter()
        for r in runs:
            for x in prow(r):
                pn[(x["ps"], x["pk"])] += x["n"]
        print("\nAll facets by (region saturated: 0 no 1 yes 2 unknown, all known: 0 no, 1 in Seen, 2 built, 3 n/a): %s" % sorted(pn.items()))
        def pshare(r):
            tot = max(r["total_instr"], 1)
            ok = [x for x in prow(r) if x["ps"] == 1 and x["pk"] in (1, 2)]
            g = lambda xs: 100.0 * sum(x["instr"] - x["instr_new"] for x in xs) / tot
            return g(ok), g([x for x in ok if x["fs"] == 1]), sum(x["n"] for x in ok), sum(x["new"] for x in ok), sum(x["n"] for x in prow(r))
        print("\nPre-scan test per problem: share of the solve in the facets it would skip (full-call instructions, new-emitting ones excluded), with facet_single, facets tested positive, of which the full path found something new, all facets expanded\n")
        print("| problem | nt | all | with facet_single | positive | positive, new | facets |")
        print("|---|--:|--:|--:|--:|--:|--:|")
        for nm in ("pop_059", "pop_014", "pop_009", "pop_021", "pop_010", "dinv_N8", "di_N30", "di_doc_N3"):
            r = data.get((kind, nm))
            if r:
                a1, a2, c1, c2, c3 = pshare(r)
                print("| %s | %d | %.2f%% | %.2f%% | %d | %d | %d |" % (nm, r["nt"], a1, a2, c1, c2, c3))
        ps_all = [pshare(r) for (k, r) in data.items() if k[0] == kind]
        ps_two = [pshare(r) for (k, r) in data.items() if k[0] == kind and r["nt"] == 2]
        if ps_two:
            print("\n2-parameter runs (%d): median %.2f%% (with facet_single %.2f%%), max %.2f%%" % (len(ps_two), statistics.median(v[0] for v in ps_two), statistics.median(v[1] for v in ps_two), max(v[0] for v in ps_two)))
        print("All %d runs: median %.2f%% (with facet_single %.2f%%), max %.2f%%, positive-and-new facets total %d" % (len(ps_all), statistics.median(v[0] for v in ps_all), statistics.median(v[1] for v in ps_all), max(v[0] for v in ps_all), sum(v[3] for v in ps_all)))
        bad = [(k[1], pshare(r)[3]) for (k, r) in data.items() if k[0] == kind and pshare(r)[3]]
        print("runs with a positive facet that found something new: %s" % bad)
        # named problems: the three skips side by side
        print("\nCeilings on the named problems and the 2-parameter set (share of the solve's instructions; whole `adjacent` call of the facets a skip would remove)\n")
        print("| problem | nt | nx | solve (M instr) | rank-1 facets | S1: saturated, all A+c-j in Seen, ended with nothing new | S1 with facet_single | S2 (oracle): saturated, ended P- empty or all P- members known | S2 with facet_single | all rank-1 facets of class P- empty, all known, members empty |")
        print("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|")
        def shares(r):
            tot = max(r["total_instr"], 1)
            rr = list(rows(r))
            s1 = sum(x["instr"] - x["instr_new"] for x in rr if x["sat"] == 1 and x["kn"] in (1, 2))
            s1g = sum(x["instr"] - x["instr_new"] for x in rr if x["sat"] == 1 and x["kn"] in (1, 2) and x["fs"] == 1)
            s2 = sum(x["instr"] - x["instr_new"] for x in rr if x["sat"] == 1 and x["cls"] in (0, 1))
            s2g = sum(x["instr"] - x["instr_new"] for x in rr if x["sat"] == 1 and x["cls"] in (0, 1) and x["fs"] == 1)
            s3 = sum(x["instr"] for x in rr if x["cls"] in (0, 1, 2))
            return [100.0 * v / tot for v in (s1, s1g, s2, s2g, s3)]
        for nm in ("pop_059", "pop_014", "pop_009", "pop_021", "pop_010", "dinv_N8", "di_N30", "di_doc_N3"):
            r = data.get((kind, nm))
            if not r:
                continue
            nxs = sorted({d[0] for d in r["dims"]})
            sh = shares(r)
            print("| %s | %d | %s | %s | %d | %.2f%% | %.2f%% | %.2f%% | %.2f%% | %.2f%% |" % (nm, r["nt"], "/".join(map(str, nxs)), M(r["total_instr"]), sum(x["n"] for x in rows(r)), *sh))
        print("\nNamed problems, facets reaching rank-1 by (saturated, all A+c-j known, class): count, instr (k), facets with something new\n")
        print("| problem | saturated | all known | class | facets | instr (k) | per facet (k) | new |")
        print("|---|---|---|---|--:|--:|--:|--:|")
        for nm in ("pop_059", "pop_014", "pop_009", "pop_021", "pop_010"):
            r = data.get((kind, nm))
            if not r:
                continue
            agg2 = collections.defaultdict(lambda: [0, 0, 0])
            for x in rows(r):
                k = ("yes" if x["sat"] == 1 else "no", "yes" if x["kn"] in (1, 2) else ("n/a" if x["kn"] == 3 else "no"), cname(x["cls"]))
                v = agg2[k]
                v[0] += x["n"]
                v[1] += x["instr"]
                v[2] += x["new"]
            for k in sorted(agg2):
                v = agg2[k]
                print("| %s | %s | %s | %s | %d | %.1f | %.2f | %d |" % ((nm,) + k + (v[0], v[1] / 1e3, v[1] / 1e3 / v[0], v[2])))
        two = [shares(r) for (k, r) in data.items() if k[0] == kind and r["nt"] == 2]
        if two:
            print("\n2-parameter problems (%d): median of S1 %.2f%%, S1 gated %.2f%%, S2 %.2f%%, S2 gated %.2f%%, all-class %.2f%%; max S2 %.2f%%" % (len(two), *[statistics.median(v[i] for v in two) for i in range(5)], max(v[2] for v in two)))
        allv = [shares(r) for (k, r) in data.items() if k[0] == kind]
        print("All %d runs: median S1 %.2f%%, S1 gated %.2f%%, S2 %.2f%%, S2 gated %.2f%%, all-class %.2f%%; max S1 %.2f%%, max S2 %.2f%%" % (len(allv), *[statistics.median(v[i] for v in allv) for i in range(5)], max(v[0] for v in allv), max(v[2] for v in allv)))
        # reason 4
        print("\nReason-4 refusals (z entry of row c above the bound): total and what the walk found\n")
        a = agg(runs, lambda x: x["cls"] == 14)
        v = a.get(14, collections.Counter())
        print("count %d, instr of those facets (whole `adjacent` call) %s M, of which from the refusal to the end (walk) %s M; facets with a new set or probe %d (A+c-j %d, A+c %d, other %d, Across %d)" % (v["n"], M(v["instr"]), M(v["walk"]), v["new"], v["acj"], v["ac"], v["oth"], v["across"]))
        hk = [0] * 12
        hn = [0] * 12
        nover = collections.Counter()
        mode = [0, 0, 0]
        forced = [0, 0]
        relaxed = [0, 0]
        mz = 0
        for r in runs:
            z = r["z4"]
            for i in range(12):
                hk[i] += z["hist_known"][i]
                hn[i] += z["hist_new"][i]
            for (k, c) in z["nover"]:
                nover[k] += c
            for i in range(3):
                mode[i] += z["mode"][i]
            for i in range(2):
                forced[i] += z["forced"][i]
                relaxed[i] += z["relaxed"][i]
            mz += z["measure_zero"]
        print("\nlargest |entry| of row c on the z columns, by decade (bucket 0 is 1e-8 and below up to 1e-7, ..., 11 is 1e3 and above); walk found nothing new / found new\n")
        print("| decade | " + " | ".join("1e%d" % (i - 8) for i in range(12)) + " |")
        print("|---|" + "--:|" * 12)
        print("| only known sets or nothing | " + " | ".join(str(x) for x in hk) + " |")
        print("| new set or probe | " + " | ".join(str(x) for x in hn) + " |")
        fn = [[0] * 6, [0] * 6]
        om = collections.Counter()
        for r in runs:
            z = r["z4"]
            for f in range(2):
                for i in range(6):
                    fn[f][i] += z.get("fn", [[0] * 6] * 2)[f][i]
            for (o, m, c) in z.get("om", []):
                om[(o, m)] += c
        print("\nreason-4 facets by whether the zero pivot was decided from the original rows (forced): [facets, only known sets, A+c-j new, A+c new, other new, Across]: not forced %s, forced %s" % (fn[0], fn[1]))
        print("new sets of reason-4 facets by (elements outside A+c, elements of A+c missing): %s" % sorted(om.items()))
        print("\nnumber of z columns above 1e-8: %s; mode (tableau path / layer rows / QR): %s; forced (decided from rows) no/yes: %s; bound used 1e-8 / 1e-5: %s; layer measure <= 1e-9: %d" % (sorted(nover.items()), mode, forced, relaxed, mz))
        # per-problem reason-4
        print("\n| problem | reason-4 | of solve instr share in those facets | new-emitting |")
        print("|---|--:|--:|--:|")
        for (k, r) in data.items():
            if k[0] != kind:
                continue
            vv = [x for x in rows(r) if x["cls"] == 14]
            n = sum(x["n"] for x in vv)
            if n:
                print("| %s | %d | %.2f%% | %d |" % (k[1], n, 100.0 * sum(x["instr"] for x in vv) / max(r["total_instr"], 1), sum(x["new"] for x in vv)))
        # reason-1 (shape) refusals by the shape of the vanishing set
        sh = collections.defaultdict(lambda: [0, 0, 0, 0, 0])
        for r in runs:
            for (zl, pl, nsl, peq, sat, n, ins_, wk, nw, ac) in r.get("shape", []):
                v = sh[(zl, pl, nsl, peq)]
                v[0] += n
                v[1] += ins_
                v[2] += wk
                v[3] += nw
                v[4] += ac
        print("\nReason-1 (shape) refusals by vanishing set: (vanishing rows capped at 4, leaving candidates capped at 3, slack rows among the vanishing, one row equal to the leaving one)\n")
        print("| vanishing rows | leaving cand. | slack rows among them | single = leaving | facets | instr (M) | from refusal to end (M) | with a new set or probe | with Across |")
        print("|--:|--:|--:|--:|--:|--:|--:|--:|--:|")
        for k in sorted(sh):
            v = sh[k]
            print("| %d | %d | %d | %d | %d | %s | %s | %d | %d |" % (k + (v[0], M(v[1]), M(v[2]), v[3], v[4])))
        print("\nPer problem, walks (reason 1 and 4): problem, walks, share of solve in those facets\n")
        for (k, r) in data.items():
            if k[0] != kind:
                continue
            vv = [x for x in rows(r) if x["cls"] == 11]
            n = sum(x["n"] for x in vv)
            if n and r["total_instr"] < 2e8:
                print("%s: reason-1 walks %d, %.2f%% of solve (from refusal to end %.2f%%), new-emitting %d" % (k[1], n, 100.0 * sum(x["instr"] for x in vv) / r["total_instr"], 100.0 * sum(x["walk"] for x in vv) / r["total_instr"], sum(x["new"] for x in vv)))
        # facet classes overall
        print("\nAll rank-1 facets by class (all runs)\n")
        print("| class | facets | instr (M) | share of solve |")
        print("|---|--:|--:|--:|")
        a = agg(runs, lambda x: True)
        for c in sorted(a):
            print("| %s | %d | %s | %.2f%% |" % (cname(c), a[c]["n"], M(a[c]["instr"]), 100.0 * a[c]["instr"] / tot))
        other = sum(r["other_instr"] for r in runs)
        print("\nFacets that did not reach the rank-1 machinery: %d calls, %s M instr (%.2f%% of the solves)" % (sum(r["other_calls"] for r in runs), M(other), 100.0 * other / tot))
        # dims
        dm = collections.Counter()
        for r in runs:
            for (nx, al, rk, c) in r["dims"]:
                dm[(nx, al, rk)] += c
        print("\n(nx, |A|, rank) of the facets reaching rank-1 (top): %s" % dm.most_common(12))


if __name__ == "__main__":
    main(sys.argv[1])
