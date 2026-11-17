# mplcp rank-1 refusals for a tableau asymmetry (reason 5): measurements, and an enumeration from the data

Branch big-cost, on main 308d384. Reason 5 is `|T[c,colw] - mu| > 1e-8 (u + |mu|)` in `rank1_case2`: the tableau is not symmetric on the entry pair (row c, column of w_j) against (row j, column of the complement of c). It sends 3682 calls (14% of the solve) on masses5_N4 and 6379 (19%) on masses4_N5 to the walk. All of them have a pivot measure of at most 1e-9, and the dependency residual rho is at most RHO_ZERO on 100% of them, so they are rank-1 by the rows.

## Depth of the tableau, and a tableau factored afresh (census table 3z)

| problem | refusals | depth 0 | 1 to 3 | 4 to 31 | fresh `tableau_for` refused | fresh passes 1e-8 |
|---|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 3682 | 3635 | 43 | 4 | 13 | 0 at depth 0 |
| masses4_N5 | 6379 | 6041 | 332 | 6 | 76 | 0 at depth 0 |
| masses3_N7 | 451 | 364 | 74 | 13 | 8 | 0 |
| masses3_N6 | 355 | 325 | 25 | 5 | 7 | 0 |
| pop_005 | 295 | 22 | 20 | 253 | 208 | 0 |

95 to 99% of the refusals are at depth 0: their tableau is already fresh from `tableau_for`, and a second factorisation of the same set is as asymmetric. A retry on a fresh tableau is pointless.

## Which side is wrong, and the conditioning (table 3zs)

The worst relative error over the active rows of the multiplier column (-T[j,kk]) and of row c against the recomputed multiplier (refined from the rows), by decade (masses4_N5, 6379 calls): column side 1e-4: 118, 1e-5: 780, 1e-6: 2133, 1e-7: 2514, 1e-8: 591, 1e-9: 111; row side 144, 748, 2172, 2700, 463, 55. Both sides are off by 1e-8 to 1e-5 (mode 1e-7). The tableau multipliers themselves carry about 1e-7 relative error on these calls.

The smallest pivot of the equilibrated (unit diagonal) LU of M_ZZ is 1e-4 to 1e-8, never near 1e-16: the active sets are ill-conditioned (condition number 1e5 to 1e8), not singular. (My first data-only attempt reported residuals of 1e-7 to 8e-3 and was refused on nearly every call; that was the normalisation, by 1 + |rhs| while |lambda| reaches 1e10, and the Gram-form residual, not the data route.)

## The facet law from the KKT system of the active set

[Q A_Z'; A_Z 0] [x; lambda] = [-(c + H theta); b_Z + F_Z theta] for the 1 + nt columns, rows of A scaled to unit norm, one LU, three refinement steps with the residual formed from the data blocks (never from the stored Gram matrix). Acceptance: |residual_i| at most 1e-12 of (sum_j |K_ij z_j| + |rhs_i|), with the denominator floored at 1e-12 of the largest row scale of the column (rows whose terms cancel to 1e-24 would otherwise report rounding against rounding). Accepted on 100% of the reason-5 calls on masses3_N7 (451), masses3_N6 (355), pop_005 (295), masses4_N5 (6379) and masses5_N4 (3682), at 6.3 and 5.8 microseconds per call against 4.4 ms per walk call.

Law error of the tableau (rho rows) against that law, max over active rows and coefficients of |diff| / (1 + |lam_kkt|), by decade: masses4_N5 1e-4: 30, 1e-5: 214, 1e-6: 1481, 1e-7: 3201, 1e-8: 1186, 1e-9: 222; masses5_N4 4, 22, 601, 1920, 1005, 114. **Finding (d): the tableau law is about 1e-7 relative off the KKT law on these active sets** (the README's 6e-9 agreement was measured on easier problems). The forward error of the KKT law is bounded by its residual and the conditioning of K, not measured independently; a second solve with unscaled rows was refused by the library LU's singularity floor on about half the calls and agrees to 1e-11 on the others (table 3zs, last column), so the independent check is incomplete.

## Using it (switch `MPLCP_R5=1`, default off)

The call is answered from the data: multipliers from `refined_dependency`, the facet law and its normal component (gamma) from the KKT law, rho verified, tableau used only for which rows are basic; anything that fails goes to the walk. Local runs (laptop, runs overlapped, so times are rough):

| problem | switch off | switch on | sets |
|---|---:|---:|---|
| masses5_N4 | 113 s | 76 s | identical (44236 regions) |
| masses4_N5 | 96 s | 63 s | identical (68252) |
| masses3_N7 | 12.4 s | 10.7 s | **loses [1,4,5,6,17,49,61]** (38343 against 38344) |

masses3_N7 [1,4,5,6,17,49,61] is lost with the switch on, so it stays off (the lead's ruling: a genuine region may not be lost). The facet that reaches it is not traced: with the switch off, neither the rank-1 candidate lists nor the walk outputs contain it on any facet (census debug with `RPOPT_WANT`), so main reaches it through another path (a toggle, an `Across` probe, or the builder) that the change alters indirectly. masses5_N4 [7,34,36,69] stays present.

## Not done

Gate (158 problems, twin problems with dedupe on and off, audit with the bordering-genuine counting rule, paired timing, suite); the trace of masses3_N7; the law refinement in the builder for ill-conditioned sets (task #102); the per-reason walk time table.

## Update: the trace, the refined builder law, and the LP

- **Trace of masses3_N7 [1,4,5,6,17,49,61].** With the reason-5 switch off it is built by a Case-1 toggle from region [1,4,5,6,17,49] (pivot row 61, tableau law from the one-pivot step). With the switch on, a rank-1 member candidate of the facet z [4,5,6,9,17,49,61], c = 1, j = 9 (mu +0.036) emits the same set first, built from the active set alone with the stored-Schur law (about 1e-7 off on this ill-conditioned set); the build fails, the set stays claimed in `Seen`, and the toggle that would have built it is skipped.
- **Refined law in the builder** (`MPLCP_LAWREF=1e-3`, the KKT system of the active set for every built region, 4 to 7 microseconds each, about 96% of builds accepted): keeps [1,4,5,6,17,49,61] with the reason-5 switch on, and with the refined law the reason-5 switch changes no sorted set on masses3_N7, masses5_N4 and masses4_N5. Against main it reshuffles thin regions (masses3_N7 10 main-only / 19 law-only, masses5_N4 36 / 37, masses4_N5 128 / 94).
- **The refined law alone does not reduce audit-build's counts** (`examples/law_quality.rs`, regions of radius above 1e-8, QP at the Chebyshev centre): masses4_N5 no QP solution 2386 -> 2475, another active set 933 -> 915, x error above 1e-2 571 -> 594; masses5_N4 1175 -> 1199, 578 -> 619, 369 -> 424. The wrong-law and no-QP regions are therefore not caused by the 1e-7 law error; they are a builder geometry or tolerance issue.
- **Two genuine thick regions are lost with the refined law on masses3_N7** ([0,4,13,37,47,67,84], radius 6.9e-7, and [8,11,12,13,22,43,90], radius 7.7e-8). Both are produced as candidates; `build_region` returns None because main's `lp_core` Chebyshev LP is Undecided (27 undecided and 1316 infeasible cold builds on that problem with the refined law). The rows it was given are feasible: HiGHS (scipy) on the 109 rows of the first set gives Chebyshev radius 6.917e-7 (the 12 rows of the `pair_check` build give 6.916e-7, and all 12 are among the 109), and on the 107 rows of the second set 7.716e-8. Row files (normalised, `e theta <= f`, six coefficients then the right-hand side): Negishi `~/rpopt/mplcp-case2-cost/rows_masses3_N7_a.txt` and `_b.txt`. So the region exists and the failure is the LP (mplcp-audit's finding 15); the refined law and reason 5 are to be gated on top of the LP fix.
- **Per-reason walk time** (pivot-gap tree, walk calls / ms / share of the solve): masses5_N4 reason 5: 3682 / 22825 / 13.8%, reason 3: 72 / 1140 / 0.7%, reason 10: 37 / 127 / 0.1%, reason 1: 935 / 31 / 0.0%; masses4_N5 reason 5: 6379 / 29256 / 19.6%, reason 3: 712 / 12896 / 8.6%, reason 1: 2229 / 70 / 0.0%, reason 10: 5 calls. Reasons 4, 6, 7, 8, 9 do not occur on either problem.
