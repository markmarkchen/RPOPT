#!/usr/bin/env python3
# NOTE: Section 10 of the degeneracy note is now a short pointer; the full text lives in Report/rust migration report/profile/mplcp_profile.tex (Section 3). This script predates the move.
"""build_note.py <tables.tex> <flow.tex> <note.tex dir>: rebuilds Section 10 of the degeneracy note.
Inputs: note_section.tex (this directory), tables.tex (gen_tex.py), flow.tex (gen_flow.py), and the two PNGs from plot.py (copied next to the note).
Replaces the existing Section 10 and the flowchart styles in degeneracy.tex in place, so it can be run again after a change."""
import os, re, shutil, sys

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, "..", "results")
tabs_f, flow_f, DIR = sys.argv[1], sys.argv[2], sys.argv[3]
tex = open(os.path.join(DIR, "degeneracy.tex")).read()
sec = open(os.path.join(HERE, "note_section.tex")).read()
tabs = open(tabs_f).read()
flow = open(flow_f).read()
styles, rest = flow.split("%%MPLCP\n")
mp, pd = rest.split("%%PDAQP\n")

cap_m = r"""\begin{figure}[htbp]
\centering
\scalebox{0.96}{%
""" + mp.strip() + r"""%
}
\caption{What \texttt{mplcp} does on \texttt{pop\_014} (19 regions, 3569 kinstr per solve), with the measured cost of each step. Every box gives the time in ms, the share of the solve and the instructions; the counts in brackets are the facets or builds per solve. The scan of the rows is charged to the box where the facet ends; the dashed boxes are decisions and carry no numbers. Of the 120 zero-pivot facets, 64 end at once because no member exists (no positive multiplier) and 41 because every member is already known; the other 15 are tested (8 find a region, 7 find all members empty). Candidates from boxes 2, 3c and 4 go to the region build; a facet with no candidate ends there. Box 4 also takes a single vanishing row whose rank-1 attempt is refused; it is empty on this instance. The initial region (8a) is an estimate, and the unlabelled box 7 and the construction boxes 8a and 8b are charged to every region or to the solve as a whole, not to a facet path. \texttt{pop\_014} has the largest gap of the four losers, and its profile is typical of the others (Table~\ref{tab:prof1}).}
\label{fig:flow-mplcp}
\end{figure}
"""
cap_p = r"""\begin{figure}[htbp]
\centering
\scalebox{0.96}{%
""" + pd.strip() + r"""%
}
\caption{What \texttt{parametric\_daqp} does on \texttt{pop\_014} (3143 kinstr per solve), drawn with the same styles as Figure~\ref{fig:flow-mplcp}. Each solid box is one phase with its total time, share and instructions over all candidates; the counts in brackets are the calls per solve. Of the 176 candidates tested, 115 fail the LICQ test and generate subsets, 42 are found empty and 19 become regions. Candidates generated from a failed LICQ test and from a built region ($A\pm j$) both go through the explored-set hash (p7) back into the queue, so p7 feeds the next candidate test. The first region is built inside the loop (p6).}
\label{fig:flow-pd}
\end{figure}
"""
tabs = tabs.replace("\\begin{table}[ht]", "\\begin{table}[htbp]")
sec = sec.replace("\\begin{figure}[ht]", "\\begin{figure}[htbp]")
sec = sec.replace("TABLES_HERE", tabs.strip()).replace("FLOW_MPLCP", cap_m.strip()).replace("FLOW_PD", cap_p.strip())

# the flowchart styles: between the colour definitions and \newcommand{\CR}
i0 = tex.index("\\definecolor{cC1}")
i1 = tex.index("\\newcommand{\\CR}")
tex = tex[:i0] + styles.strip() + "\n\n" + tex[i1:]
# Section 10: from its heading to the next section
a = tex.index("\\section{Where the time goes on the losing instances}")
b = tex.index("\\section{How the graph family is affected differently}")
tex = tex[:a] + sec.strip() + "\n\n" + tex[b:]
open(os.path.join(DIR, "degeneracy.tex"), "w").write(tex)
shutil.copy(os.path.join(RES, "mplcp_degeneracy_profile.png"), os.path.join(DIR, "degen_profile_time.png"))
shutil.copy(os.path.join(RES, "mplcp_degeneracy_profile_instr.png"), os.path.join(DIR, "degen_profile_instr.png"))
print("ok")
