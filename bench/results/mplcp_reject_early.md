# mplcp: rejecting non-regions before the full build (reject-early)

Branch `reject-early` (tag `reject-early-daqp`) on main `0514f04`; final merged version `reject-early-2` on `c71865f`. Negishi, serial, 1-CPU array tasks. Scripts: `bench/reject_early/`. Probe: `--features reject_probe` exists only on the tag (one `RJ` line per `build_region` call on stderr).

## 1. Where a refused build spends its time (probe, gate profile)

Share of the solve (probe overhead removed), mean time of one candidate, and the split of its time (law+rows = tableau law and KKT rows, warm and cold = the two Chebyshev LPs).

| problem | outcome | candidates | share of solve | mean ms | law+rows | warm LP | cold LP |
|---|---|---:|---:|---:|---:|---:|---:|
| masses5_N3 | built | 5,272 | 57.2% | 0.967 | 2% | 9% | 0% |
| | Empty | 2,481 | 15.9% | 0.570 | 2% | 47% | 50% |
| | Singular | 423 | 3.4% | 0.709 | 2% | 35% | 63% |
| | Thin (class 5) | 990 | 3.8% | 0.338 | 5% | 43% | 52% |
| | Undecided | 74 | 4.8% | 5.815 | 0% | 16% | 84% |
| masses4_N4 | built | 16,342 | 57.6% | 0.608 | 3% | 11% | 0% |
| | Empty | 5,105 | 12.6% | 0.427 | 4% | 48% | 47% |
| | Singular | 784 | 2.4% | 0.522 | 4% | 39% | 58% |
| | Thin | 2,031 | 3.8% | 0.322 | 6% | 38% | 56% |
| masses4_N3 | Empty | 559 | 7.9% | 0.258 | 4% | 46% | 50% |
| masses5_N2 | Empty | 33 | 2.1% | 0.138 | 8% | 63% | 29% |

A refused build is the two LPs (about 97% of its time). Nearly all Empty ones (2,412 of 2,481 on masses5_N3) are tableau-law candidates whose cold radius is in [1e-12, 1e-9): non-empty, flat polytopes, which an infeasibility certificate decides only if the rows are tightened.

## 2. Candidate tests

| test | what it certifies | cost | verdict |
|---|---|---|---|
| DAQP infeasibility certificate on the rows (rule of `daqp_certainly_empty`, tolerance 1e-7) | 28 of 2,481 Empty (1%) on masses5_N3, 406 of 5,105 (8%) on masses4_N4, no Thin | 6 us | net -0.6% of the solve |
| same, rows tightened by 1e-9, DAQP primal tolerance 1e-11 | masses5_N3: Empty 216 (9%), Singular 62, Thin 2 | 7 to 11 us | net +0.2% |
| same, rows tightened by 1e-8 (certifies radius <= 1e-8, the builder's Empty rule) | masses5_N3: Empty 482 (19%), Singular 176, Thin 156; masses4_N4: Empty 768, Singular 217, Thin 125 | 7 to 11 us | net +3.8% (masses5_N3), +1.2% (masses4_N4), -0.2% (masses4_N3). 0 false positives on 24,500 built candidates |
| rank of the active rows (Cholesky of `A_AS Q^-1 A_AS'`, pivots above 1e-10) | fails for 75% of Empty and all Singular builds, but also for about 1,600 of the 16,342 built regions of masses4_N4 (an early probe recorded rank only for refused builds and read 0) | 1 us | not a certificate. Skipping the warm LP for such candidates changed the centre: masses4_N4 lost 5 regions and gained 2. Dropped |
| Farkas certificate from the law | not measured: the LP engine returns no duals, and flat polytopes need the LP's own dual | | |

"Net" = time saved by skipping the rest of a certified build minus the DAQP time on all candidates, as a share of the solve (model from the probe, `bench/reject_early/agg.py`). The lever is below 5% of masses5_N3 and about 1% on masses4_N4.

## 3. What is merged

The DAQP test (`RPOPT_REJECT_DAQP`), the `reject_probe` feature and the probe that produced section 1 are **not** in main: they stay on the tag `reject-early-daqp` (commit `5fbf588`), together with their gate (sets identical on 157 of 157 with the test on; masses5_N3 timing 0.958, range 0.81 to 1.00, A/A 0.986; masses4_N4 0.996; masses4_N3 0.999). Sections 1 and 2 are the measurement behind that decision.

Merged: task #113, refined. A `Singular` refusal that follows a tightness-guard refusal of a tableau law that had built a region is released (`Undecided`, 3 builds in all) unless the active rows certify their own dependence (duplicate or parallel rows, or the refined dependency residual rho at most `RHO_ZERO` for one active row against the others); then it stays final. `RPOPT_GUARD_SINGULAR_RELEASE=0` makes every such `Singular` final (the state of `c71865f`).

## 4. Gate (final tree `reject-early-2` against `c71865f`, Negishi, serial, 1-CPU tasks; `~/rpopt/rejectfix/`)

| gate | result |
|---|---|
| 1. sets, 157 problems | identical |
| 2. `left` (`undecided_sets().3`) | equal on 155 of 157, and 0 again on pop_007, pop_047, pop_032 (the unrefined rule gave 23, 14, 2: exactly parallel active rows, now final). Differs on masses4_N5 213 to 228 (30 sets released) and masses5_N4 558 to 560 (9 released): no region gained |
| 3. walk-scale gate, 50 variants | none lost. Gained: masses3_N6 row 0.4 x1e-6 +2 ([1,4,8,33,50,83], [1,4,33,45,50,83]), masses5_N3 theta x1e3 +1 ([0,25,52]). Release off (`RPOPT_GUARD_SINGULAR_RELEASE=0`): both variants equal `c71865f`, so the gains are the release rule. QP at the Chebyshev centre (`extra_regions_sol`): all three have radius 6.4e-8, 6.3e-8, 1.25e-6 and the QP returns no solution; the centre is outside the feasible set by 5.6e-10, 3.3e-10, 9.8e-10 (the last also outside the parameter set by 2.8e-9). They are slivers at the 1e-9 edge, not QP-confirmed regions; recorded under task #89 (main already emits strays of this kind: a region whose centre is outside the feasible set). masses3_N6 row 0.1 x1e6 and row 0.4 x1e6 are as on `c71865f` (the layer-1 tree is not main; on it the unrefined rule recovered row 0.1 x1e6 [1,4,8,33,50]) |
| 4. suite `ci_build.sh rejectfix4 full` (`git archive` of the final source, round 2; round 1 on `rejectfix2`: the same) | 158 passed, 0 failed, 3 ignored |
| 5. paired serial timing, final tree (release, new/old, per-problem median over 5 to 9 alternations, A/A) | pop_005 1.006 (A/A 0.999), masses5_N3 1.003 (1.002), masses4_N5 0.999 (0.996), pop_007 1.010 (1.003); median 1.005, A/A 1.001. The first version of the dependence test (a leave-one-out `refined_dependency` per active row) gave pop_005 1.026, but `dep_tests_certified` shows 0 test calls on pop_005 (and masses5_N3), so that figure was code layout and noise, not the test; the test is now one pivoted Cholesky plus one `refined_dependency`, and calls: pop_007 23 (23 certified), pop_047 14 (14), pop_032 2 (2), masses4_N5 30 (0), masses5_N4 9 (0); 887 over the 50 walk-scale variants (49 certified) |

## 5. Task #113 on the layer-1 tree (commit 379e371 + probe, `MPLCP_L1_PARTS=7`, masses3_N6 x1e6)

Cause: the set arrives from a rank-1 emission, so its tableau law is a fresh factorization of a row-scaled problem. The first build succeeds, the tightness guard refuses it (the QP disagrees at both centres), the active-set law is then `Singular` (final), and the set stays claimed. The walk route (a pivot of the parent) gives a law that passes.

| variant | before | with the release rule |
|---|---|---|
| row 0.1 x1e6, [1,4,8,33,50] | lost | present (22,153 sets, equal to layer off) |
| row 0.4 x1e6, [1,3,4,33,38,83] | lost | still lost (3 builds, all from rank-1 emissions with the same law) |

A rebuild without hint and entry (tableau law) was tried and removed: it builds and the guard refuses it again, so the hint is not the cause. A pivot-route law would need the pivot, which a rank-1 emission does not have. Layer 1's own fix (z-column bound only above `MEASURE_ZERO`) is what keeps that set.
