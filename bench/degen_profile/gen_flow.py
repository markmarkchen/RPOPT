#!/usr/bin/env python3
"""gen_flow.py <degen_tables.json> <instance> <out.tex>: the two flowcharts (mplcp, parametric_daqp) of the degeneracy note with the measured
numbers of one instance (ms, % of the solve, instructions) in every cost box. Same styles, sizes and colours in both."""
import json, math, sys

J = json.load(open(sys.argv[1]))
P = sys.argv[2]
T = J["tables"][P]
M = {r["id"]: r for r in T["mplcp"]}
Q = {r["id"]: r for r in T["pdaqp"]}
d = T["d"]


def ms(x):
    if x <= 0:
        return "0"
    dec = min(4, max(0, 2 - math.floor(math.log10(x))))
    return f"{x:.{dec}f}"


def ins(x):
    return "0" if x < 500 else (f"{x / 1e3:.0f}k" if x < 1e6 else f"{x / 1e6:.2f}M")


def num(rows):
    t = sum(r["ms"] for r in rows)
    pc = sum(r["pct_t"] for r in rows)
    i = sum(r["ins"] for r in rows)
    pcs = "0" if pc < 0.05 else f"{pc:.1f}"
    return f"\\textbf{{{ms(t)}~ms}} $\\vert$ {pcs}\\% $\\vert$ {ins(i)}"


def cnt(rows, unit):
    n = sum(r["n"] for r in rows)
    return f"{n:.0f} {unit}" if n >= 10 or abs(n - round(n)) < 0.05 else f"{n:.1f} {unit}"


EX = J["extra"][P]["m"]["r1_exits"]
PR = J["extra"][P]["p"]["results"]


def box(name, pos, color, title, rows, unit=None, extra="", count=None):
    t = title + (f" ({count if count else cnt(rows, unit)})" if unit else "") + extra
    return f"  \\node[cost, fill={color}!30] ({name}) at {pos} {{{t}\\\\[1pt]{{\\scriptsize {num(rows)}}}}};"


STYLES = r"""
\definecolor{cC1}{HTML}{9ecae1}\definecolor{cC2}{HTML}{4292c6}\definecolor{cC3a}{HTML}{fdae6b}\definecolor{cC3b}{HTML}{fd8d3c}
\definecolor{cC3c}{HTML}{d94801}\definecolor{cC4}{HTML}{8c6bb1}\definecolor{cC5}{HTML}{cb181d}\definecolor{cC6}{HTML}{41ab5d}
\definecolor{cC7}{HTML}{c9c9c9}\definecolor{cC8}{HTML}{8c8c8c}\definecolor{cPT}{HTML}{fed976}\definecolor{cPD}{HTML}{e7298a}
\newcommand{\nohyph}{\hyphenpenalty=10000 \exhyphenpenalty=10000 \relax}
\tikzset{
  cost/.style={draw, rounded corners=2pt, align=center, text width=4.4cm, minimum height=1.5cm, font=\footnotesize\nohyph, inner sep=3pt},
  dec/.style={draw, dashed, rounded corners=2pt, align=center, text width=3.7cm, minimum height=1.1cm, font=\footnotesize\nohyph, inner sep=3pt},
  total/.style={cost, text width=3.7cm, line width=1.1pt},
  arr/.style={-{Stealth[length=2mm]}, thick},
  bus/.style={thick},
  lab/.style={font=\footnotesize, fill=white, inner sep=1pt}}
"""

X = {"A": 0, "B": 5.4, "C": 11.1}
y = lambda r: -2.2 * r
pos = lambda c, r: f"({X[c]},{y(r)})"

out = [STYLES]

# ---------------- mplcp
mp = []
mp.append(r"\begin{tikzpicture}")
mp.append(box("s", pos("A", 0), "white", "\\texttt{mplcp} solve", [{"ms": d["plain_mplcp_ms"], "pct_t": 100.0, "ins": T["mi"]}]).replace("cost, fill=white!30", "total, fill=white"))
mp.append(box("c8", pos("B", 0), "cC8", "8b construction proper", [M["8b"]]))
mp.append(box("c8a", pos("C", 0), "cC8", "8a initial region, incl. start-point search (estimate)", [M["8a"]]))
mp.append(box("b7", pos("C", 5), "cC7", "7 bookkeeping, Seen hashing, queue, post-solve", [M["7"]]))
mp.append(f"  \\node[dec] (d1) at {pos('A', 1)} {{facet settled by entry skip or index lookup?}};")
mp.append(f"  \\node[dec] (d2) at {pos('A', 2)} {{scan: does any row vanish on the facet?}};")
mp.append(f"  \\node[dec] (d3) at {pos('A', 3)} {{two or more rows vanish?}};")
mp.append(f"  \\node[dec] (d4) at {pos('A', 4)} {{is the pivot $\\delta_c$ nonzero?}};")
mp.append(box("k1", pos("B", 1), "cC1", "1 index-first or entry skip", [M["1"]], "facets"))
mp.append(box("k2c", pos("B", 2), "cC2", "2c boundary of $\\Theta$", [M["2c"]], "facets"))
mp.append(box("k4", pos("B", 3), "cC4", "4 walk: ties, or a single row refused", [M["4"]], "facets"))
mp.append(box("k2b", pos("B", 4), "cC2", "2 nondegenerate crossing: one pivot", [M["2a"], M["2b"]], "facets"))
mp.append(box("k3a", pos("B", 5), "cC3a", "3a zero pivot: scan, $\\mu$, sign set", [M["3a"]], "facets"))
nlook = EX["all_known"] + EX["empty"] + EX["found"]
mp.append(box("k3b", pos("B", 6), "cC3b", "3b member lookups in Seen", [M["3b"]], "facets", count=f"{nlook:.0f} facets of {M['3a']['n']:.0f}"))
mp.append(f"  \\node[dec, text width=2.5cm] (x1) at {pos('A', 6)} {{facet ends: no neighbour to build}};")
mp.append(box("k3f", pos("B", 7), "cC3c", "3c member tests: region found", [M["3c-found"]], "facets"))
mp.append(box("k3e", pos("A", 7), "cC3c", "3c member tests: all empty", [M["3c-empty"]], "facets"))
mp.append(f"  \\node[dec] (d5) at {pos('C', 1)} {{candidate neighbour: build its region}};")
mp.append(box("k6", pos("C", 2), "cC6", "6 build succeeds", [M["6"]], "builds"))
mp.append(box("k5", pos("C", 3), "cC5", "5 near-degenerate: failed builds, certificate skips, probes", [M["5a"], M["5b"]], "events"))
mp += [
    r"  \draw[arr] (s) -- (c8);",
    r"  \draw[arr] (c8) -- (c8a);",
    r"  \draw[arr] (c8a.south) -- ++(0,-0.5) -| (d1.north);",
    r"  \draw[arr] (d1) -- node[lab,above] {yes} (k1);",
    r"  \draw[arr] (d1) -- node[lab,right] {no} (d2);",
    r"  \draw[arr] (d2) -- node[lab,above] {none} (k2c);",
    r"  \draw[arr] (d2) -- node[lab,right] {some} (d3);",
    r"  \draw[arr] (d3) -- node[lab,above] {yes} (k4);",
    r"  \draw[arr] (d3) -- node[lab,right] {one} (d4);",
    r"  \draw[arr] (d4) -- node[lab,above] {yes} (k2b);",
    r"  \draw[arr] (d4.south) |- node[lab,above,pos=0.75] {zero} (k3a.west);",
    r"  \draw[arr] (k3a) -- (k3b);",
    r"  \draw[arr] (k3a.south west) ++(0.4,0) -- ++(0,-0.4) -| node[lab,above,pos=0.45] {no member: %.0f} (x1.north);" % EX["no_member"],
    r"  \draw[arr] (k3b.west) -- node[lab,above,align=center] {all known\\%.0f} (x1.east);" % EX["all_known"],
    r"  \draw[arr] (k3b) -- node[lab,right] {tested: found %.0f} (k3f);" % EX["found"],
    r"  \draw[arr] (k3b.south) -- ++(0,-0.45) -| node[lab,above,pos=0.3] {tested: empty %.0f} (k3e.north);" % EX["empty"],
    r"  \draw[bus] (k4.east) -- (8.25,%s);" % y(3),
    r"  \draw[bus] (k2b.east) -- (8.25,%s);" % y(4),
    r"  \draw[bus] (k3f.east) -- (8.25,%s) -- (8.25,%s);" % (y(7), y(1)),
    r"  \draw[arr] (8.25,%s) -- (d5.west);" % y(1),
    r"  \draw[arr] (d5) -- node[lab,right] {region} (k6);",
    r"  \draw[arr] (d5.east) -- ++(0.5,0) |- node[lab,right,pos=0.25] {fail} (k5.east);",
    r"\end{tikzpicture}",
]
out.append("%%MPLCP\n" + "\n".join(mp))

# ---------------- parametric_daqp
pd = []
pd.append(r"\begin{tikzpicture}")
pd.append(box("s", pos("A", 0), "white", "\\texttt{parametric\\_daqp} solve", [{"ms": d["plain_pdaqp_ms"], "pct_t": 100.0, "ins": T["pi"]}]).replace("cost, fill=white!30", "total, fill=white"))
pd.append(box("c8", pos("B", 0), "cC8", "p1 construction: Ldp, initial set", [Q["p1"]]))
pd.append(box("b7", "(11.9,%s)" % y(1), "cC7", "p7 candidate generation, explored-set hash, queue", [Q["p7"]], "candidates"))
pd.append(f"  \\node[dec] (d1) at {pos('A', 1)} {{candidate $A$ from the queue: count test, LICQ, Gram}};")
pd.append(f"  \\node[dec] (d2) at {pos('A', 2)} {{multiplier law $\\lambda_A(\\theta)$: empty on the box?}};")
pd.append(f"  \\node[dec] (d3) at {pos('A', 3)} {{DAQP: is the region feasible?}};")
pd.append(f"  \\node[dec] (d4) at {pos('A', 4)} {{feasible: build the region}};")
pd.append(box("k1", pos("B", 1), "cPT", "p2 count, parallel-row and Gram tests", [Q["p2"]], "tests"))
pd.append(box("k2", pos("B", 2), "cPT", "p3 multiplier law, box test", [Q["p3"]], "calls"))
pd.append(box("k3", pos("B", 3), "cPD", "p4 DAQP feasibility", [Q["p4"]], "calls"))
pd.append(box("k3l", pos("C", 3), "cPD", "p5 LP verification after a DAQP breakdown", [Q["p5"]], "calls"))
pd.append(box("k6", pos("B", 4), "cC6", "p6 region build", [Q["p6"]], "builds"))
pd += [
    r"  \draw[arr] (s) -- (c8);",
    r"  \draw[arr] (c8.south) -- ++(0,-0.5) -| (d1.north);",
    r"  \draw[arr] (d1) -- (k1);",
    r"  \draw[arr] (k1.east) -- node[lab,below,align=center] {LICQ fails:\\subsets,\\%.0f of %.0f} (b7.west);" % (PR[0], sum(PR)),
    r"  \draw[arr] (d1) -- node[lab,right] {LICQ holds} (d2);",
    r"  \draw[arr] (d2) -- (k2);",
    r"  \draw[arr] (d2) -- node[lab,right] {not empty} (d3);",
    r"  \draw[arr] (d3) -- (k3);",
    r"  \draw[arr] (k3) -- node[lab,above] {LP} (k3l);",
    r"  \draw[arr] (d3) -- node[lab,right] {feasible} (d4);",
    r"  \draw[arr] (d4) -- (k6);",
    r"  \draw[arr] (k6.east) -- node[lab,above,pos=0.4] {region built: $A\pm j$} (14.5,%s) -- (14.5,%s) -- (b7.east);" % (y(4), y(1)),
    r"  \draw[bus] (b7.north) -- (11.9,-1.25) -- (5.4,-1.25);",
    r"  \node[lab,above] at (8.7,-1.25) {back to the queue};",
    r"\end{tikzpicture}",
]
out.append("%%PDAQP\n" + "\n".join(pd))
open(sys.argv[3], "w").write("\n".join(out) + "\n")
