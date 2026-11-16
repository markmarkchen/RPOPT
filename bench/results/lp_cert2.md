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

## 9. Review fixes (branch `lp-cert2-fix`; Negishi, serial 1-CPU tasks; raw files `~/rpopt/lpcert2fix/out/{s,b,gap,t,t2,t3}`)

Binaries: `fix` (gate and release; A and the code part of C, before the MARGINAL revert of 9.3) and `fin2` (release, final code head 841f459, documents aside); base is the cc65f45 binary of section 3.

### 9.1 Item A: retry switch `mplp_lex::BALL_RETRY`, default 0

Level 0 counts the undecided ball and reads it as before; level 1 retries with the rows reversed; level 2 then relaxes the rows by 1e-9. `RPOPT_LEXRETRY=0|1|2` in `region_hash`, `alg_time`, `gapcheck`.

mpLP sets at level 0 against cc65f45 (`region_hash`, sorted sets): masses7one_N1 +9, masses5inf_N2 +5, masses5one_N1 +2, masses6one_N1 +1, **+17 in all, 0 lost, and identical to the sets of the retry-on build of section 3** (the sorted files do not differ on any of the four).

`masses15inf_N1` (mplp_lex, 81 regions at every level), one `gapcheck` solve each (hit-and-run 4000: 137 uncovered at every level), final-build counters from `walk_undecided`:

| level | solve ms | ratio | facet balls undecided | recovered | still undecided | builds None with undecided LP | centre balls undecided / recovered | lex solves failed | balls of radius <= 1e-9 | pre-filter passed undecided |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 8194 | 1.00 | 373 | 0 | 373 | 148 | 7 / 0 | 118 | 1236 | 0 |
| 1 | 8989 | 1.10 | 372 | 79 | 293 | 148 | 7 / 1 | 134 | 1288 | 0 |
| 2 | 9890 | 1.21 | 371 | 191 | 180 | 160 | 7 / 4 | 199 | 1287 | 0 |

The facet-ball counts of section 7 (398, "191 in the earlier build") and of the change note (371) came from different builds; 371 / 191 / 180 above are the final build at level 2, and 373 is the level-0 count. The pre-filter (`FILTER_UNDECIDED`) passed 0 undecided sets at every level, so the "148 sets" of the old code comment belonged to an earlier build; the 148 in the table are builds that returned None while an LP was undecided (`WALK_UND[3]`), a different counter.

Paired serial timing, `masses15inf_N1` mplp_lex, 5 alternations x 3 solves, variants in shuffled order (`out/t`, build `fix`), ratio to base: level 0 0.996, 0.987, 0.998, 1.011, 0.992 (median 0.996); level 2 1.199, 1.193, 1.199, 1.225, 1.200 (median 1.199); A/A (base again) 1.004, 0.981, 0.990, 1.002, 0.996. **The +21% of section 6 was the facet-ball retry and nothing else**: reversed rows cost +10% of the solve, relaxing the rows another +10%, and neither changes a region. With the final code (`out/t3`, build `fin2`) the level-0 ratios are 0.992, 1.004, 1.011, 1.011, 0.988 (median 1.004, A/A median 0.999). The pre-filter change costs nothing measurable.

### 9.2 Item B: region sets of the other mpQP solvers against cc65f45 (`out/b`, `region_hash`, sorted sets, 44 pairs finished)

Problems with `rows_kept_undecided > 0` in section 3: masses3_N3 to N6, masses4_N2, N3, masses5_N2, N3, masses10_N2, masses15_N2, pop_005 to 007. `graph` on all 13, `geometric` on 8 smaller ones, `combinatorial` on 3. `geometric` on masses3_N4 and masses3_N5 had not finished when this was written and is not counted.

| result | cases |
|---|---|
| active sets identical | graph 11 of 13, geometric 6 of 6 finished, combinatorial 3 of 3 |
| different sets | **graph masses3_N5: 10,440 -> 10,442 (+2); graph masses5_N3: 5,075 -> 5,076 (+1)**; none lost |
| different `hash`, identical sets | graph and geometric on problems with kept rows (masses3_N3: `facet_rows` 15,444 -> 15,450; pop_007) |

The hash differences with equal sets are the kept redundant rows: an undecided row LP now keeps the row, so a region carries a few more facet rows and the hash, which includes them, changes. The three gained sets (`[7, 8, 15, 27]` and `[18, 27, 53, 62]` on masses3_N5, `[9, 36, 39]` on masses5_N3) are all in the region sets of mplcp (base and new alike). Graph on base was 5 and 198 regions short of mplcp, graph with the fix is 3 and 197 short, and **no region lies outside mplcp's sets**. So the change closes gaps of graph and opens none. The cause (a binding row dropped by an undecided LP in `gen_cr_from_kkt`) is likely but not traced.

### 9.3 Item C, low item: narrower `MARGINAL` condition tried and reverted

`MARGINAL` set only when `lhs + gamma * abs_terms < 0` (the allowance alone refuses the ray) was built and timed (`out/t2`, 4 alternations x 2 solves, ratio to base): graph `masses4_N3` **1.083** (8 paired alternations from `out/t` and `out/t2`, 1.070 to 1.104; the `fin` build of section 6 in the same tasks: 1.022, A/A 0.998 to 1.004), mplcp 1.04 to 1.05 (fin 1.05 to 1.07). A ray refused by the residual-times-R term then goes through the refactor rounds again, the cost the first version of section 2 had (+16%). Reverted: every refused ray ends `Undecided` as in `fin`, and the comment records the measurement. Final code (`out/t3`): graph `masses4_N3` 1.029, 1.017, 1.022, 1.036 (median 1.026, A/A 0.995 to 1.001), mplcp 1.034, 1.028, 1.038, 1.024 (median 1.031, A/A 0.993 to 1.002), 2,954 regions against 2,953 as in section 3.

### 9.4 Merged-head test suite

See the change note, section 7.
