#!/usr/bin/env python3
"""Tables for the masses section of mplcp_profile.tex, from the masses profile.
Usage: masses_tex.py <results dir with mplcp_masses_profile.md and masses_tables.json> <tex dir>
Writes <tex>/tab_masses_{shares,missed,gapc,thin,levers}.tex and copies mplcp_masses_profile.png to <tex>."""
import json, os, re, shutil, sys

R, TEX = sys.argv[1], sys.argv[2]
T = json.load(open(f"{R}/masses_tables.json"))["tables"]
MD = open(f"{R}/mplcp_masses_profile.md").read()
ORDER = [p for p in ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"] if p in T]
tx = lambda s: s.replace("_", r"\_")
fm = lambda x: f"{x:.0f}" if abs(x) >= 100 else f"{x:.4g}"


def md_table(heading):
    i = MD.index(heading)
    lines = MD[i:].split("\n")
    rows, on = [], False
    for ln in lines[1:]:
        if ln.startswith("|"):
            on = True
            c = [x.strip() for x in ln.strip().strip("|").split("|")]
            if set("".join(c)) <= set("-: "):
                continue
            rows.append(c)
        elif on:
            break
    return rows[0], rows[1:]


def cls(rows, ids):
    return sum(r["ms"] for r in rows if r["id"] in ids or any(r["id"].startswith(i + "-") for i in ids))


def w(name, lines):
    open(f"{TEX}/{name}", "w").write("\n".join(lines) + "\n")


# ---- shares of time per class group
L = [r"\begin{tabular}{@{}lrrrrrrrrrrrrr@{}}", r"\toprule",
     r" & & \multicolumn{5}{c}{\texttt{mplcp}} & \multicolumn{3}{c}{\pd{}} & \multicolumn{3}{c}{\texttt{combinatorial}} \\",
     r"\cmidrule(lr){3-7}\cmidrule(lr){8-10}\cmidrule(lr){11-13}",
     r"instance & ms & thin & other & failed & zero & other & build & DAQP & other & build & no reg. & other \\",
     r" & (mplcp) & 6a & 6b & 5a & pivot & search & p6 & p4 & & c5 & c6 & \\", r"\midrule"]
for p in ORDER:
    m, pd, c = T[p]["mplcp"], T[p]["pd"], T[p]["comb"]
    tm = sum(r["ms"] for r in m)
    tp = sum(r["ms"] for r in pd)
    tc = sum(r["ms"] for r in c)
    a6, b6 = cls(m, ["6a"]), cls(m, ["6b"])
    fl = cls(m, ["5a"])
    zp = cls(m, ["3a", "3b", "3c"])
    oth = tm - a6 - b6 - fl - zp
    pb, pq = cls(pd, ["p6"]), cls(pd, ["p4", "p5"])
    cb, cn = cls(c, ["c5"]), cls(c, ["c6"])
    f = lambda x, t: f"{100 * x / t:.1f}"
    L.append(" & ".join([f"\\texttt{{{tx(p)}}}", fm(T[p]['d']['plain']['mplcp']), f(a6, tm), f(b6, tm), f(fl, tm), f(zp, tm), f(oth, tm),
                         f(pb, tp), f(pq, tp), f(tp - pb - pq, tp), f(cb, tc), f(cn, tc), f(tc - cb - cn, tc)]) + r" \\")
L += [r"\bottomrule", r"\end{tabular}"]
w("tab_masses_shares.tex", L)

# ---- missed regions
h, rows = md_table("## Missed regions")
L = [r"\begin{tabular}{@{}lrrrrrrrr@{}}", r"\toprule",
     r"instance & regions & regions & only & of them & ms on & \% of & ratio to \pd{} & without \\",
     r" & \texttt{mplcp} & \pd{} & \texttt{mplcp} & thin & the missed & solve & measured & missed (est.) \\", r"\midrule"]
for r in rows:
    p = r[0]
    d = T[p]["d"]["plain"]
    ms = float(r[8])
    L.append(" & ".join([f"\\texttt{{{tx(p)}}}", r[1], r[2], r[4], r[5], fm(ms), f"{float(r[9]):.1f}", f"{d['mplcp'] / d['pd']:.2f}", f"{(d['mplcp'] - ms) / d['pd']:.2f}"]) + r" \\")
L += [r"\bottomrule", r"\end{tabular}"]
w("tab_masses_missed.tex", L)

# ---- gap against combinatorial
h, rows = md_table("## Gap decomposition against combinatorial")
byp = {}
for r in rows:
    byp.setdefault(r[0], {})[r[1].replace("**", "")] = r
L = [r"\begin{tabular}{@{}lrrrrrrr@{}}", r"\toprule",
     r"instance & region builds, & search & construction, & total & total & regions & regions \\",
     r" & failed included & (classes 1 to 4) & bookkeeping & ms & ratio & \texttt{mplcp} & comb. \\", r"\midrule"]
for p in ORDER:
    g = byp[p]
    gk = lambda key: next(v for k, v in g.items() if k.startswith(key))
    b, s = float(gk("region builds")[4]), float(gk("search")[4])
    k = float(gk("construction")[4]) + float(gk("bookkeeping")[4])
    tot = float(gk("total")[4])
    pl = T[p]["d"]["plain"]
    sg = lambda x: (("+" if x > 0 else "") + fm(x)).replace("-", "$-$")
    L.append(" & ".join([f"\\texttt{{{tx(p)}}}", sg(b), sg(s), sg(k), sg(tot), f"{pl['mplcp'] / pl['comb']:.3f}",
                         f"{T[p]['d']['regions']['mplcp']:,}".replace(",", r"\,"), f"{T[p]['d']['regions']['comb']:,}".replace(",", r"\,")]) + r" \\")
L += [r"\bottomrule", r"\end{tabular}"]
w("tab_masses_gapc.tex", L)

# ---- thin builds by radius
h, rows = md_table("## Successful builds by Chebyshev radius")
bands = ["1e-8 to 1e-6", "1e-6 to 1e-4", "1e-4 to 1e-2", ">= 1e-2"]
L = [r"\begin{tabular}{@{}lrrrrrrr@{}}", r"\toprule",
     r"instance & \multicolumn{4}{c}{build $\mu$s per region by radius} & \multicolumn{3}{c}{ratio to radius $10^{-4}$ to $10^{-2}$} \\",
     r"\cmidrule(lr){2-5}\cmidrule(lr){6-8}",
     r" & $<10^{-6}$ & $10^{-6}$ to $10^{-4}$ & $10^{-4}$ to $10^{-2}$ & $\ge 10^{-2}$ & thin & $\ge 10^{-2}$ & thin / $\ge 10^{-2}$ \\", r"\midrule"]
for p in ORDER:
    v = {r[1]: float(r[4]) for r in rows if r[0] == p}
    ref = v["1e-4 to 1e-2"]
    L.append(" & ".join([f"\\texttt{{{tx(p)}}}"] + [f"{v[b]:.0f}" for b in bands] + [f"{v[bands[0]] / ref:.2f}", f"{v[bands[3]] / ref:.2f}", f"{v[bands[0]] / v[bands[3]]:.2f}"]) + r" \\")
L += [r"\bottomrule", r"\end{tabular}"]
w("tab_masses_thin.tex", L)

# ---- levers
h, rows = md_table("## Ranked levers")
L = [r"\begin{tabular}{@{}p{4.6cm}rrrr@{}}", r"\toprule",
     r"lever & upper, \texttt{masses5\_N3} & upper, \texttt{masses4\_N4} & factor & estimate (judgement) \\",
     r" & ms (\%) & ms (\%) & & ms (\%), both \\", r"\midrule"]
for r in rows:
    name = re.sub(r"^(L\d) ", r"\1 ", r[0])
    est = r[8].replace(" / ", r" and ")
    L.append(" & ".join([tx(name).replace("(", r"\\ (", 1) if False else tx(name), r[5].replace("(", "(").replace(")", r"\%)"), r[6].replace(")", r"\%)"), r[7], est.replace(")", r"\%)")]) + r" \\[2pt]")
L += [r"\bottomrule", r"\end{tabular}"]
w("tab_masses_levers.tex", L)
shutil.copy(f"{R}/mplcp_masses_profile.png", f"{TEX}/mplcp_masses_profile.png")
print("ok", ORDER)
