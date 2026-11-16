# mplcp: rejecting non-regions before the full build (reject-early)

Branch `reject-early` on main `0514f04`. Negishi, serial, 1-CPU array tasks. Scripts: `bench/reject_early/`. Probe: `--features reject_probe` (one `RJ` line per `build_region` call on stderr; off by default).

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
| rank of the active rows (Cholesky of `A_AS Q^-1 A_AS'`, pivots above 1e-10) | fails for 75% of Empty and all Singular builds, but also for about 1,600 of the 16,342 built regions of masses4_N4 (my first probe recorded rank only for refused builds and read 0) | 1 us | not a certificate. Skipping the warm LP for such candidates changed the centre: masses4_N4 lost 5 regions and gained 2. Dropped |
| Farkas certificate from the law | not measured: the LP engine returns no duals, and flat polytopes need the LP's own dual | | |

"Net" = time saved by skipping the rest of a certified build minus the DAQP time on all candidates, as a share of the solve (model from the probe, `bench/reject_early/agg.py`). The lever is below 5% of masses5_N3 and about 1% on masses4_N4.

## 3. What was implemented

- `RPOPT_REJECT_DAQP=1` / `mplcp::set_reject_daqp(true)` (default **off**): the 1e-8 test before the LPs, paused when fewer than 3% of a 256-call window certify. Active-set law: `Empty` (final). Tableau law: `Thin` class 3, so the active-set law decides.
- Task #113: a `Singular` refusal that follows a tightness-guard refusal of a tableau law that had built a region is released (`Undecided`), not final (`RPOPT_GUARD_SINGULAR_RELEASE=0` restores).

## 4. Gate

| gate | result |
|---|---|
| 1. sets, 157 problems against `0514f04` | default (release rule on, DAQP off): 157 identical. DAQP on: 157 identical. No gains, so no QP check was needed |
| 2. walk-scale gate, 50 variants (6 problems) | no set lost against `0514f04` in any variant. Gains: masses3_N6 row 0.4 x1e-6 +2 (the base run lost 4 against the unscaled sets, this run 2), masses5_N3 theta x1e3 +1. masses3_N6 row 0.1 x1e6 and row 0.4 x1e6 contain [1,4,8,33,50] and [1,3,4,33,38,83] |
| 3. suite `ci_build.sh reject full` | 158 passed, 0 failed, 3 ignored |
| 4. paired serial timing (release, 5 to 7 alternations, A/A) | default: median of problem medians new/old 1.000 (A/A 0.996). masses5_N3 0.992, masses4_N4 0.985, masses4_N3 0.988, masses5_N2 1.010, masses4_N5 0.991, masses5_N4 1.006, pop_007 1.019, pop_021 1.000, pop_049 1.003, pop_097 1.000, rand_t10_x5_m20_s1 1.007, rand_t6_x5_m20_s0 0.994. DAQP on: masses5_N3 0.958 (range 0.81 to 1.00, A/A 0.986), masses4_N4 0.996, masses4_N3 0.999: not resolvable from noise |
| 5. `undecided_sets()` left | unchanged on 152 of 157. Rises with the release rule on pop_007 0 to 23, pop_047 0 to 14, pop_032 0 to 2, masses4_N5 213 to 228, masses5_N4 558 to 560 (the sets were final `Singular` before and not counted) |

## 5. Task #113 on the layer-1 tree (commit 379e371 + probe, `MPLCP_L1_PARTS=7`, masses3_N6 x1e6)

Cause: the set arrives from a rank-1 emission, so its tableau law is a fresh factorization of a row-scaled problem. The first build succeeds, the tightness guard refuses it (the QP disagrees at both centres), the active-set law is then `Singular` (final), and the set stays claimed. The walk route (a pivot of the parent) gives a law that passes.

| variant | before | with the release rule |
|---|---|---|
| row 0.1 x1e6, [1,4,8,33,50] | lost | present (22,153 sets, equal to layer off) |
| row 0.4 x1e6, [1,3,4,33,38,83] | lost | still lost (3 builds, all from rank-1 emissions with the same law) |

A rebuild without hint and entry (tableau law) was tried and removed: it builds and the guard refuses it again, so the hint is not the cause. A pivot-route law would need the pivot, which a rank-1 emission does not have. Layer 1's own fix (z-column bound only above `MEASURE_ZERO`) is what keeps that set.
