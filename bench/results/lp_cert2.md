# lp-cert2: results (Negishi, serial, base cc65f45)

Raw files (small ones) in `bench/results/lp_cert2/`: `aud/` exact LP-per-row audits, `conf/` the confirmation log, `timing/` and `timing_abl/` paired timing, `gap/` coverage, `qp/` checks of gained and lost sets. Region-set files (`.sets`) are on Negishi (`~/rpopt/lpcert2/out/g_mq`, `g_lp`, `e`) and not copied. All LP work ran as 1-CPU array tasks; builds with job name `lc2_build`, `--dependency=singleton`, target `/scratch/negishi/hsuhsing/lpcert2`. The measured binaries are built from the final code (tag `fin`); the ablation sets (section 4) and the ablation timing (section 6) used an earlier build (`abl`, `new3`) that differs only in the marginal-ray path (section 2).

## 1. Item 3 confirmation: `masses5_N3`, shared builder (`conf/masses5_N3.b.f0.k0.cut-.txt`, old acceptance, undecided rows dropped as before)

The audit found the 4 genuine drops again (rows 14 and 21 of an 84-row call, each in the two builds of the run). For each:

| quantity | row 14 | row 21 |
|---|---|---|
| stage | `lp_row_binds` (after the box, the point shortcuts and the projection) | same |
| `last_status()` | Infeasible | Infeasible |
| path | tableau (the revised path refused first) | tableau |
| `b.y / ysum` | -1.567e-10 | -1.567e-10 |
| max `|s_k| / (ysum amax)` | 4.1e-15 | 9.2e-16 |
| min multiplier / ysum | +2.9e-10 | +2.9e-10 |
| old acceptance / rigorous bound `b.y + sum |s| R < 0` | accepts / accepts | accepts / accepts |
| exact maximum of the row over the live rows | 1.199e-3 beyond the row | same |
| cold `lp_feasible` of the same LP | **feasible** (Optimal) | infeasible |
| centre | feasible, 1.49 inside the row | same |

Reading: the ray is valid (tiny residual, positive multipliers), so the old slack on residuals and multipliers is not the cause; the rigorous bound accepts it. The LP is infeasible by 1.6e-10 relative, inside the primal tolerance 1e-9 (1 + |b|): a point that violates other rows by that much exists (the audit's maximiser, the cold run). The row binds only at that tolerance; the tolerance band decides, not a wrong proof. Fix: the ray must clear the band (`FARKAS_MARGIN` = 1e-9 relative to sum |y| (1 + |b|)); inside it the LP is Undecided and the row is kept.

## 2. Exact LP-per-row audit with the fix (`aud/`, `box118_diag`, 23 runs)

Genuine drops (flagged out although binding by more than 1e-7 (1 + |f|)): **0 in 23 of 23 runs, both builders** (before: 4 on `masses5_N3`). Runs: `masses5_N3` (cut off and default), `masses10_N2`, `masses15_N2`, `rand_t12`, `rand_t16`, `rand_t20_m15`, `rand_t20_m20`, `rand_t30_m15`, `rand_t30_m20` (cut off and default), `masses10inf_N1`, `masses15inf_N1`, `masses5inf_N2`, `masses5one_N1`, `masses6one_N1`.

Cost, rows kept although not binding (redundant rows in a region description): `masses5_N3` shared builder 13 -> 3005 of 848,099 (0.35%), `masses15_N2` 188 of 69,048, `masses5inf_N2` 576 of 825,178. Rays refused by the bound that the old tolerances accept: 31,780 on `masses5_N3` (of which 3,140 rows kept undecided), 0 on `rand_t16` and above.

The first version retried a marginal ray (rebuild, solve afresh) and cost graph +16% on `masses4_N3`; a ray refused only by the bound now ends the solve Undecided at once (`take_marginal`), graph 1.008.

## 3. Region sets against cc65f45 (`g_mq`: 163 mplcp problems, 157 plus the 6 of 12 to 30 parameters; `g_lp`: 58 mpLPs)

mplcp, 158 of 163 identical. mpLPs, 54 of 58 identical. Differences:

| problem | lost | gained | check at the centre (`qp/`) |
|---|---:|---:|---|
| masses7one_N1 (mpLP) | 0 | 9 | all 9 QP-confirmed (radius 2.9e-7, active set equal) |
| masses5inf_N2 (mpLP) | 0 | 5 | all 5 inside their own region; the QP active set at the centre is a superset (degenerate vertex), radius 1.5e-8 to 2.4e-6 |
| masses5one_N1 (mpLP) | 0 | 2 | both QP-confirmed (2.9e-7) |
| masses6one_N1 (mpLP) | 0 | 1 | QP-confirmed (2.9e-7) |
| masses3_N7 | 1 | 2 | gained: both QP-confirmed (1.6e-8, 2.0e-8); lost: radius 2.7e-8, no QP solution at its centre |
| masses4_N5 | 3 | 3 | gained: 1 QP-confirmed (1.0e-8), 2 not full-dimensional by `gen_cr_from_active_set` (strays of the kind v3 reports); lost: radii 1.1e-8, 1.1e-8, 5.2e-8, no QP solution at the centres |
| masses4_N4 | 0 | 1 | radius 1.1e-8, no QP solution at the centre |
| masses4_N3 | 0 | 1 | not full-dimensional (stray) |
| masses3_N6 | 1 | 0 | radius 2.7e-8, no QP solution at its centre |

The 17 mpLP regions are regions the revised path used to lose: a multiplier-negative optimum was read as the end of a chain (section 4). On mpQPs every lost set is a sliver of radius 1.1e-8 to 5.2e-8 whose centre has no QP solution (so it is not confirmed as a genuine region), and 3 gained sets are strays. No confirmed-genuine region was lost.

## 4. Ablations (sets: build `abl`, same code except the marginal path; `~/rpopt/lpcert2/out/e`)

Lost / gained against cc65f45 with one switch off:

| problem | farkas old | rev check off | keep rows off |
|---|---|---|---|
| masses4_N5 | 1 / 1 | 0 / 2 | 1 / 1 |
| masses3_N7 | 0 / 1 | 1 / 0 | 0 / 1 |
| masses4_N3 | 0 / 1 | 0 / 0 | 0 / 1 |
| masses5inf_N2 | 0 / 5 | 0 / 0 | 0 / 5 |
| masses5one_N1 | 0 / 2 | 0 / 0 | 0 / 2 |

The mpLP gains and the `masses4_N3` stray come from the multiplier check of the revised path; the mpQP slivers move with any change of the pivot path (every switch moves a different one of them).

## 5. Revised-path multiplier check (F6), how often it fires

Optimal exits with an objective that were checked / refused: `masses4_N3` 40,706 / 146 (0.36%), `masses7one_N1` 4,448,940 / 18,703 (0.42%), `randlp_t16_x4_m30_s0` 11,712 / 0. (Above 16 columns the dense path runs and the check does not apply.)

## 6. Paired serial timing (alg_time, 5 alternations, base / new / base again; A/A band 0.96 to 1.00)

| problem | alg | A/A | ratio new / base (median, min to max) |
|---|---|---:|---|
| masses15_N2 | mplcp | 1.002 | 1.008 (0.991 to 1.064) |
| masses4_N3 | mplcp | 1.001 | 1.053 (1.040 to 1.054) |
| pop_005 | mplcp | 0.963 | 1.006 (0.983 to 1.063) |
| rand_t12_x5_m20_s0 | mplcp | 0.997 | 1.007 (0.988 to 1.013) |
| randlp_t14_x5_m50_s0 | mplp_lex | 1.004 | 1.009 |
| randlp_t16_x4_m30_s0 | mplp_lex | 0.991 | 1.007 |
| randlp_t20_x4_m30_s0 | mplp_lex | 1.002 | 1.008 |
| masses15inf_N1 | mplp_lex | 0.997 | **1.212** (1.198 to 1.219) |
| masses4_N3 | graph | 0.990 | 1.008 (0.745 to 1.015) |
| pop_005 | graph | 0.998 | 1.025 (0.988 to 1.028) |

Ablation (earlier build, 4 alternations, ratio to base; `timing_abl/`): `masses15inf_N1` mplp_lex new 1.206, Farkas old 1.202, rev check off 1.199, keep off 1.193, all three off 1.193: **the +21% is none of the three switches**; what remains is the facet-ball retry (371 undecided balls, up to three LPs each) and the lambda pre-filter. Not isolated further. `masses4_N3` graph: new 1.162, Farkas old 1.020 (this was the retried marginal ray, fixed in the final build, section 2).

## 7. Coverage (gapcheck, mplp_lex, 4000 hit-and-run points)

| problem | parameters | regions before / after | uncovered before / after |
|---|---:|---:|---:|
| masses15inf_N1 | 30 | 81 / 81 | 137 / 137 |
| masses10inf_N1 | 20 | 68 / 68 | 0 / 0 |
| masses7one_N1 | 14 | 131,012 / 131,021 | 0 / 0 |
| randlp_t16_x4_m30_s0 | 16 | 365 / 365 | 0 / 0 |

Walk counters on `masses15inf_N1` (`mplp_lex::walk_undecided`): facet balls undecided 398, recovered by the retry about half (191 in the earlier build), still undecided about 180; builds that returned None while an LP was undecided 160 (none of them in the lambda/theta pre-filter, which passed 0); centre balls 7 / 4 / 3; lex solves that failed 199; facet balls of radius <= 1e-9 1,287. The retries change neither the region count nor the coverage. Task #112 is not explained by undecided LPs alone.

## 8. Tests

`ci_build.sh`-style run of the test binaries that touch the code (58 tests: lib `solver::`, `boxlp::`, `mpqp_utils::`, `program::`, `utils::`; `all` modules `mplp_lex`, `mplp_graph_gaps`, `reduction`, `mplcp`; `lp_status`, `box_118`, `box_cut`, `mplp_lex_enum`, `mplcp_undecided`, `mplcp_rows`, `mplcp_certificate`, `duplicate_rows`; slow tier on): 58 passed, 0 failed. New unit tests: `lp_core::farkas_tests` (3).
