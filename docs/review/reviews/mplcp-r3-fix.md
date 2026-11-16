Review of branch mplcp-r3-fix (Fable, condensed by the coordinator)

Verdict: MERGE AFTER NAMED FIXES. Change 1 (RHO_WIDE) sound, merge. Change 2 (RETRY_PIVOTED) drop on the rebase onto builder-v3, subject to E1.

Change 2 vs v3: redundant by reading. v3 `build_checked` returns Refusal::Thin class 2 when a tableau law fails the tight guard without QP agreement; `build_cand` rebuilds with law = None (the masses3_N6 [1,4,8,33,50] case). v3's retry is wider (also fresh-tableau candidates), stricter (skips Empty/Singular), and margin-checked. r3 retries with piv: None (fresh tableau_for law), v3 with the KKT law. Conflicts in mplcp.rs (build_cand returns Result<_, bool> in v3), README.md, MAP.md; the rank1_case2 hunk applies cleanly. Keeping both would add a 3rd/4th build without margin check and turn v3's Err(true) into a plain retry. Only if E1 shows a loss, fold the trigger into v3's retry as a new class.

F1 (high, change 2): unfiltered second attempt on any None, including correct refusals; source of the 5 strays (masses4_N5 [1,4,14,55,58], [1,4,16,56,87], [1,3,14,51], [19,62,63]; masses5_N4 [3,30,32,46]). "QP at builder centre" filter is the wrong fix (it lost 14 regions on masses4_N5 before); v3's margin test is the right filter.

F2 (medium): rescued region keeps the bad pivoted tableau. ALREADY FIXED in v3 on main (rescued child queued with TabSrc::None).

F3 (medium, on main): in `adjacent`, `nonzero_rel = single && tve <= PTOL && (m > MEASURE_NONZERO || gap_nonzero)`: a structural zero with positive noise (tve in (0,1e-10], measure 1e-6..1e-4) becomes a toggle to a dependent A+{c}, refused and claimed, and the facet returns nothing: a silent miss. The diagnosis could not see it (it recorded only rank-1 facets). Needs the E2 count; apply the MEASURE_RHO_MAX window in `adjacent` if the count is nonzero. The change note's section 5 misstates the condition.

F4 (low): rho is computed twice per forced call; change 1 adds rho on true nonzeros in (1e-6, 1e-3]; likely source of masses4_N4 1.012. Reuse (mu, rho) from the first call.

F5 (low): the z-column bound is absolute vs raw tab.t of scale sqrt(M_cc M_jj); no soundness effect.

F6 (docs): the README omits masses4_N4 1.012 and that the gate is serial only; the change note lacks "Conflict resolution"; regenerate every number after the rebase.

Q1 soundness of rho up to 1e-3: sound. rho = r'Q^-1 r / M_cc from the original rows is >= the true minimum for any mu; it is falsely small only through rounding (~1e-32 (sum|mu_j| ||a_j||/||a_c||)^2). rho <= 1e-19 certifies a true measure < 1e-9. The 1e-3 cap is a cost cap. Lean depFacet_of_rho_zero and residual_zero_of_rho assume rho = 0 with Q^-1 PD. ZCOL_RELAX check redundant after a forced decision.
