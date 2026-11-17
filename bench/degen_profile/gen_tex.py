#!/usr/bin/env python3
"""gen_tex.py <degen_tables.json> <out.tex>: the three tables of the degeneracy note (time, share and instructions per class and phase; items)."""
import json, math, sys

J = json.load(open(sys.argv[1]))
T = J["tables"]
GROUPS = [["pop_014", "pop_009", "pop_059", "pop_021"], ["pop_010", "pop_081", "pop_012"]]
NAME = lambda p: p.replace("_", r"\_")

MROWS = [
    ("1", "1 index-first", ["1"]),
    ("2", "2 nondegenerate crossing", ["2a", "2b", "2c"]),
    ("3a", "3a zero pivot: scan, $\\mu$, signs", ["3a"]),
    ("3b", "3b zero pivot: lookups", ["3b"]),
    ("3cf", "3c zero pivot: tests, found", ["3c-found"]),
    ("3ce", "3c zero pivot: tests, empty", ["3c-empty"]),
    ("4", "4 ties (walk)", ["4"]),
    ("5", "5 near-degenerate", ["5a", "5b"]),
    ("6", "6 successful builds", ["6"]),
    ("7", "7 bookkeeping, other", ["7"]),
    ("8a", "8a initial region (est.)", ["8a"]),
    ("8b", "8b construction proper", ["8b"]),
]
PROWS = [
    ("p1", "p1 construction", ["p1"]),
    ("p2", "p2 count, LICQ, Gram tests", ["p2"]),
    ("p3", "p3 law, box test", ["p3"]),
    ("p4", "p4 DAQP feasibility", ["p4"]),
    ("p5", "p5 LP verification", ["p5"]),
    ("p6", "p6 region build", ["p6"]),
    ("p7", "p7 generation, hashing", ["p7"]),
]


def ms(x):
    if x <= 0:
        return "--"
    dec = min(4, max(0, 2 - math.floor(math.log10(x))))
    return f"{x:.{dec}f}"


def pct(x):
    return "--" if x <= 0.049 else f"{x:.1f}"


def kin(x):
    v = round(x / 1e3)
    if v <= 0:
        return "--"
    s = f"{v:,}".replace(",", "\\,")
    return s


def agg(rows, ids, field):
    return sum(r[field] for r in rows if r["id"] in ids)


def sums(p, key, field):
    return sum(r[field] for r in T[p][key])


def block(group, rows_def, key, field_map):
    lines = []
    for rid, lab, ids in rows_def:
        cells = []
        for p in group:
            rows = T[p][key]
            cells += [ms(agg(rows, ids, "ms")), pct(agg(rows, ids, "pct_t")), kin(agg(rows, ids, "ins"))]
        lines.append(f"{lab} & " + " & ".join(cells) + r" \\")
    cells = []
    for p in group:
        cells += [ms(sums(p, key, "ms")), "100", kin(sums(p, key, "ins"))]
    lines.append(r"\midrule" + "\n" + "total & " + " & ".join(cells) + r" \\")
    return lines


def time_table(group, label, caption):
    n = len(group)
    out = [r"\begin{table}[htbp]", r"\centering", r"\footnotesize", r"\setlength{\tabcolsep}{0pt}", r"\renewcommand{\arraystretch}{1.0}"]
    grp = r"r@{\extracolsep{5pt}}r@{\extracolsep{5pt}}r@{\extracolsep{\fill}}"
    out.append(r"\begin{tabular*}{\textwidth}{@{}l@{\extracolsep{\fill}}" + grp * n + "@{}}")
    out.append(r"\toprule")
    out.append(" & " + " & ".join(r"\multicolumn{3}{c}{\texttt{" + NAME(p) + "}}" for p in group) + r" \\")
    out.append(" ".join(f"\\cmidrule(lr){{{2 + 3 * i}-{4 + 3 * i}}}" for i in range(n)))
    out.append(" & " + " & ".join(["ms", r"\%", "kinstr"] * n) + r" \\")
    out.append(r"\midrule")
    out.append(r"\multicolumn{" + str(1 + 3 * n) + r"}{@{}l}{\textit{\texttt{mplcp}, by class}} \\")
    out += block(group, MROWS, "mplcp", None)
    out.append(r"\midrule")
    out.append(r"\multicolumn{" + str(1 + 3 * n) + r"}{@{}l}{\textit{\texttt{parametric\_daqp}, by phase}} \\")
    out += block(group, PROWS, "pdaqp", None)
    out.append(r"\bottomrule")
    out.append(r"\end{tabular*}")
    out.append(r"\caption{" + caption + "}")
    out.append(r"\label{" + label + "}")
    out.append(r"\end{table}")
    return out


def items_table():
    allp = GROUPS[0] + GROUPS[1]
    out = [r"\begin{table}[htbp]", r"\centering", r"\footnotesize", r"\setlength{\tabcolsep}{0pt}", r"\renewcommand{\arraystretch}{1.0}"]
    out.append(r"\begin{tabular*}{\textwidth}{@{}l@{\extracolsep{\fill}}" + "r" * len(allp) + "@{}}")
    out.append(r"\toprule")
    out.append("items per solve & " + " & ".join(r"\texttt{" + NAME(p).replace("pop\\_", "") + "}" for p in allp) + r" \\")
    out.append(r"\midrule")

    def cnt(p, key, ids):
        return agg(T[p][key], ids, "n")

    fmt = lambda x: "--" if x < 0.05 else (f"{x:.0f}" if x >= 10 or abs(x - round(x)) < 0.05 else f"{x:.1f}")
    for rid, lab, ids in MROWS:
        if rid in ("7", "3b", "5"):
            continue
        out.append(f"{lab} & " + " & ".join(fmt(cnt(p, 'mplcp', ids)) for p in allp) + r" \\")
    out.append(r"regions & " + " & ".join(str(T[p]["d"]["regions"]) for p in allp) + r" \\")
    out.append(r"\midrule")
    for rid, lab, ids in PROWS:
        out.append(f"{lab} & " + " & ".join(fmt(cnt(p, 'pdaqp', ids)) for p in allp) + r" \\")
    out.append(r"\bottomrule")
    out.append(r"\end{tabular*}")
    out.append(r"\caption{Items behind the rows of Tables~\ref{tab:prof1} and~\ref{tab:prof2}, per solve: facets for the classes 1 to 4 and for 5 (certificate and other exits), builds for 5 and 6, one for the constructions; tests, calls and candidates for the phases of \texttt{parametric\_daqp}. Class 3b has the same count as 3a, and class 5 is empty on every instance. Column heads are the instance numbers. On \texttt{pop\_021}, \texttt{parametric\_daqp} returns 678 regions and \texttt{mplcp} 679 (the same in all three alternations); the count of regions is \texttt{mplcp}'s, and its 8a is the first of them.}")
    out.append(r"\label{tab:profn}")
    out.append(r"\end{table}")
    return out


lines = time_table(GROUPS[0], "tab:prof1", r"Time and instructions per solve on the four losers: \texttt{mplcp} by degeneracy class, \texttt{parametric\_daqp} by phase. ms is the class's share of the instrumented cycles times the uninstrumented median solve, \% is of the solve, kinstr is thousands of retired instructions. A dash is zero. Class 8a is an estimate: the callgrind instructions of \texttt{initial\_region} (which includes the search for the start point) times the TSC per instruction of class 8; it is not resolved on \texttt{pop\_021}, where it stays inside 8b.")
lines += [""] + time_table(GROUPS[1], "tab:prof2", r"The same for the two instances near the boundary (\texttt{pop\_010}, \texttt{pop\_081}) and the control (\texttt{pop\_012}, which \texttt{mplcp} wins). Class 8a is an estimate as in Table~\ref{tab:prof1}; on \texttt{pop\_012} it is not resolved and stays inside 8b.")
lines += [""] + items_table()
open(sys.argv[2], "w").write("\n".join(lines) + "\n")
