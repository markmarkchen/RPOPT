#!/usr/bin/env python3
"""census_table.py <dir with <problem>.json census lines>: per problem the reduced and reduced+box-start row LPs against the full ones
(instructions, iterations, rows per LP, verdict differences), then medians over problems. Go if the median instruction ratio of the reduced LPs is
at most 0.75 and no verdict differs."""
import glob, json, os, statistics as st, sys
d = sys.argv[1]
rows = []
for f in sorted(glob.glob(d + "/*.json")):
    r = json.loads(open(f).read().strip().splitlines()[-1])
    c = r["census"]
    F, R, B = c["full"], c["reduced"], c["reduced_box"]
    node = open(f + ".node").read().split()[1] if os.path.exists(f + ".node") else "?"
    rows.append(dict(name=r["problem"], node=node, lps=F["lps"], rf=F["rows"] / max(F["lps"], 1), rr=R["rows"] / max(R["lps"], 1),
                     itf=F["iters"] / max(F["lps"], 1), itr=R["iters"] / max(R["lps"], 1), itb=B["iters"] / max(B["lps"], 1),
                     ir=R["instr"] / max(F["instr"], 1), ib=B["instr"] / max(F["instr"], 1),
                     ibr=(R["instr"] + c["build_instr"]) / max(F["instr"], 1),
                     ibb=(B["instr"] + c["build_instr"]) / max(F["instr"], 1),
                     dif=(R["differ"], R["differ_und"], B["differ"], B["differ_und"]), binds=F["binds"], box=c["box_found"], glitch=r["glitches"],
                     counter=r["instr_counter"], finstr=F["instr"]))
print("| problem | node | row LPs | binds | rows/LP full | rows/LP reduced | iters/LP full | reduced | reduced+box | instr reduced / full | + rebuild | instr reduced+box / full | + rebuild | verdicts differ (red: decided, undecided; box: decided, undecided) |")
print("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|")
for x in rows:
    print("| %s | %s | %d | %d | %.1f | %.1f | %.2f | %.2f | %.2f | %.3f | %.3f | %.3f | %.3f | %s |" % (x["name"], x["node"], x["lps"], x["binds"], x["rf"], x["rr"], x["itf"], x["itr"], x["itb"], x["ir"], x["ibr"], x["ib"], x["ibb"], x["dif"]))
print()
m = lambda k: st.median(x[k] for x in rows)
print("median over %d problems: instr reduced/full %.3f (with rebuild %.3f), reduced+box/full %.3f (with rebuild %.3f); iterations per LP full %.2f, reduced %.2f, reduced+box %.2f; rows per LP %.1f -> %.1f" %
      (len(rows), m("ir"), m("ibr"), m("ib"), m("ibb"), m("itf"), m("itr"), m("itb"), m("rf"), m("rr")))
print("verdicts that differ from the full LP, summed: reduced decided %d, undecided side %d; reduced+box decided %d, undecided side %d" %
      tuple(sum(x["dif"][k] for x in rows) for k in range(4)))
print("instruction counter open on all: %s; glitches: %d" % (all(x["counter"] for x in rows), sum(x["glitch"] for x in rows)))
