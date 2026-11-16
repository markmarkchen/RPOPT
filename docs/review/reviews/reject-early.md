# Review of branch reject-early (HEAD 5fbf588, based on 0514f04)

Verdict: merge after three named fixes; no soundness defect found by reading.

Named fixes:
1. README numbers.
2. Attribute and QP-check the 3 walk-scale gains.
3. Drop the DAQP builder test and the probe from the merge, or accept them knowingly.

F1 (medium): the release rule is correct, bounded and Lean-consistent, but cannot tell exact dependence from ill-conditioning. `Singular` with tableau_law true comes only from the retry; class 2 is set only by the tightness guard under a tableau law (mplcp.rs:5500); `seen_claim` stops at 3 builds (3827-3830). On pop_007/047/032 this is most likely the case the guard was written for (comment 5469-5471), so 39 true non-regions are built 3 times and void a completeness proof that was 0. Keep it on; keep the refusal final when the rows certify dependence (duplicate/parallel active rows or refined rho <= RHO_ZERO) and release only otherwise. The comment at 5384-5385 now contradicts the exception.

F2 (low): README: "9% to 19% with the rows tightened by 1e-8" mixes two tests (9% is the 1e-9 figure; at 1e-8 it is 19% on masses5_N3, 15% on masses4_N4); the paragraph omits masses4_N5 (213 to 228) and masses5_N4 (558 to 560) and that no region was gained; README 555-556 "left nonzero on 8 of 157 (558, 216)" is stale (now 11 problems, 560 and 228).

F3 (low): walk-scale gains unattributed and unchecked: +2 masses3_N6 row 0.4 x1e-6, +1 masses5_N3 theta x1e3; need attribution and a QP check at the centre; "both masses3_N6 x1e6 sets present" was already true on main.

F4 (low): drop the DAQP test from main (about 200 lines, ~20 cfg blocks in build_region_inner and build_cand, a wrapper that will conflict with box-cut and layer 1, an untuned pause, one more switch; benefit a modelled 3.8% on one problem that timing could not resolve).

F5: if kept, the DAQP Empty is sound (tightened set inside the original; certificate checked; primal_tol only on DQ_WS_BUILD); caveats: absolute 1e-10 margin, history-dependent pause, hidden coupling to DAQP_ON.

F6 (parallel, reading only): GUARD_SINGULAR_RELEASED and RJ counters are process-wide, never reset per solve.
