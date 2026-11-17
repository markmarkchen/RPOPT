import re, shutil
R = "/Users/markchen/Documents/Research/JSP/QC-centric/Flexible QC/.claude/worktrees/agent-aa647c7741661819c/"
DIR = R + "Report/rust migration report/degeneracy/"
tex = open(DIR + "degeneracy.tex").read()
sec = open("/tmp/section.tex").read()
tabs = open("/tmp/dgp_out/tables.tex").read()
flow = open("/tmp/dgp_out/flow.tex").read()
styles, rest = flow.split("%%MPLCP\n")
mp, pd = rest.split("%%PDAQP\n")

cap_m = r"""\begin{figure}[p]
\centering
""" + mp.strip() + r"""
\caption{What \texttt{mplcp} does on \texttt{pop\_014} (19 regions, 3569 kinstr per solve), with the measured cost of each step. Every box gives the time in ms, the share of the solve and the instructions; the counts in brackets are the facets or builds per solve. The scan of the rows is charged to the box where the facet ends; the dashed boxes are decisions and carry no numbers. Candidates from boxes 2, 3c and 4 go to the region build; a facet with no candidate ends there. Boxes 7 and 8 are charged to every region and to the solve as a whole, and are not on a facet path. \texttt{pop\_014} has the largest gap of the four losers, and its profile is typical of the others (Table~\ref{tab:prof1}).}
\label{fig:flow-mplcp}
\end{figure}
"""
cap_p = r"""\begin{figure}[p]
\centering
""" + pd.strip() + r"""
\caption{What \texttt{parametric\_daqp} does on \texttt{pop\_014} (3143 kinstr per solve), drawn with the same styles and sizes as Figure~\ref{fig:flow-mplcp}. Each solid box is one phase with its total time, share and instructions over all candidates; the counts in brackets are the calls per solve (176 candidates are tested, 115 of them fail the LICQ test, 19 regions are built). The neighbours of a built region go back into the queue through the hash set (p7).}
\label{fig:flow-pd}
\end{figure}
"""
tabs = tabs.replace("\\begin{table}[ht]", "\\begin{table}[!htbp]")
sec = sec.replace("\\begin{figure}[ht]", "\\begin{figure}[!htbp]")
sec = sec.replace("TABLES_HERE", tabs.strip()).replace("FLOW_MPLCP", cap_m.strip()).replace("FLOW_PD", cap_p.strip())

assert "\\usepackage{tikz}" in tex
tex = tex.replace("\\usepackage{tikz}\n", "\\usepackage{tikz}\n\\usepackage{graphicx}\n", 1)
tex = tex.replace("\\newcommand{\\CR}", styles.strip() + "\n\n\\newcommand{\\CR}", 1)
anchor = "\\section{How the graph family is affected differently}"
assert tex.count(anchor) == 1
tex = tex.replace(anchor, sec.strip() + "\n\n" + anchor)
# cross reference at the end of Section 9
old = "At larger $n_x$, as in the masses and random problems, a region is rarely saturated, the nondegenerate crossing of Section~4 dominates, and \\texttt{mplcp} is the faster solver."
assert tex.count(old) == 1
tex = tex.replace(old, old + " Section~10 measures where the time goes on the losing instances.")
open(DIR + "degeneracy.tex", "w").write(tex)
shutil.copy(R + "ppopt_rs/bench/results/mplcp_degeneracy_profile.png", DIR + "degen_profile_time.png")
shutil.copy(R + "ppopt_rs/bench/results/mplcp_degeneracy_profile_instr.png", DIR + "degen_profile_instr.png")
print("ok")
