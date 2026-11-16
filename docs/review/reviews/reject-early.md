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

## Round 2 (re-review of 092b1b7): merge after named fixes

Findings, as relayed by the coordinator, and their resolutions on `reject-early-2`:

- F1 (pop_005 at 1.026): `GUARD_SINGULAR_RELEASED` counts releases only; a class-2 `Singular` that `active_rows_dependent` certifies stays final, uncounted, but paid for up to |A| `refined_dependency` calls (Gram, LU, 2 refinements each). pop_005 is the exact-zero problem, so that is the likely cost. Fix: one rank-revealing factorization of the active Gram matrix (pivoted Cholesky), then a single `refined_dependency` for the row with the smallest pivot against the independent rows; counters for test calls and certified-final outcomes (`guard_dependence_counts`); re-time pop_005, masses5_N3, masses4_N5, pop_007 against c71865f with A/A; sets unchanged on 157 problems and the walk-scale variants.
- F2 (wording): rho <= RHO_ZERO certifies dependence to a relative residual of about 3e-10, not exact dependence. Fix the doc comment, change note section 3 and MAP.
- F3: with two independent dependencies every leave-one-out Gram stays singular, so such sets were released instead of certified. Fixed by the same factorization (the independent rows are the first pivots).
- F4: `active_rows_dependent(plcp, &c.aset)` passed original indices where `refined_dependency` expects pLCP positions. Fix: map through `plcp.pos`; an equality row (no position) certifies nothing.
- F5 (docs): change note 1.002 against README and results 1.001; move the reject-early sentence in MAP I9 after condition (2); one clause in README and the switch row: with equality rows the refinement is inactive and the release is unrefined; make "my first probe" impersonal; state the layer-1 motivation in the README (a soundness fix, no measured gain on main, switchable).
- Record the 3 walk-scale slivers under task #89 in the results file.
