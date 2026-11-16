# mplcp region builder v3: gate results

Branch `builder-v3`. Code commit `11b442a` (v3 rebased onto main `1e32363`), main merged in (`6afcdf1`, verification files only), then `9f25ffc` (one fix, below).
Date 2026-11-16, Negishi, account `rkhir`, partition `cpu`. Baseline: main `1e32363` ("m1e3" below), built fresh.

## What v3 does

The builder (`build_region`, `build_cand`) used to drop a region silently when a tableau law left a rounding-sized problem, and kept the active set claimed in `Seen`, so no later facet tried it again. v3:

- retries a refused candidate once with the law formed from the active set (law retry);
- returns a three-valued result (built, refused for good, undecided); an undecided set is released from `Seen` and may be built again on a later arrival, up to 3 times;
- checks tightness with the QP first, then the retry mask (no band class), then a margin test at 1e-9 at both centres on every retried or release-built region;
- keeps a per-set memo for cold LPs that were undecided, and counts cost and retries (always on);
- does not run the signed-depth classification LP any more (it cost 1.6% to 2.4% of the solve and changed no set).

## Evidence provenance (what was reused, what was rerun)

| item | source | verified against the commit |
|---|---|---|
| v3 binary `v3c` (md5 `c0ffbf284a3b`) | `~/rpopt/mplcp-audit/bins/lpg/v3c/region_hash`, built 2026-11-16 00:01 | `diff -r` of `ppopt_rs` (without `bench/`, `verification/`) between `git archive 11b442a` and `src/lpg/v3c/ppopt_rs`: no difference |
| baseline `m1e3` (md5 `83f20fe1c5ed`) | `bins/lpg/m1e3/region_hash` | same `diff -r` against `git archive 1e32363`: no difference |
| gates 1, 2, 5 (five problems), part of 3 | `~/rpopt/mplcp-audit/gate_lp/fin/`, `time_lp/t9.*` (jobs `ma_fin`, `ma_lpt`) | reused, binaries above |
| gate 6 (355 and 57) | `~/rpopt/mplcp-v3/out/cmp355.out` (reran `jobs/cmp355_fin.py` on the saved sets) | same sets |
| QP check of the added regions, 5 more timing problems, parallel repeat, tests | `~/rpopt/mplcp-v3/` (this gate) | `v3c` for sets and timing, `v3p` (md5 `521c70e04f16`, commit `9f25ffc`) for the parallel repeat and the tests |

Scripts and manifests: `~/rpopt/mplcp-v3/{jobs,man_*.txt,submit.sh}`. Outputs: `~/rpopt/mplcp-v3/{out,time}`.

## 1. Region sets on 157 problems, v3 against main

Sorted active-set files, one per problem, `gate_lp/fin/{m1e3,v3c}.<problem>.sets`.

- Identical on 151 of 157 problems.
- Regions lost by v3: **0**. Regions added by v3: **72**, on six problems.

QP check of the 72 added regions at their Chebyshev centre (`extra_regions`, base = main solution, new = v3 solution, `out/x.<problem>.all.regions.txt`):

| problem | main regions | v3 regions | added | QP agrees | QP gives no solution (inside / outside the feasible set) | QP gives another active set |
|---|---:|---:|---:|---:|---:|---:|
| masses3_N5 | 10444 | 10445 | 1 | 1 | 0 | 0 |
| masses3_N6 | 22152 | 22153 | 1 | 1 | 0 | 0 |
| masses3_N7 | 38344 | 38352 | 8 | 7 | 0 | 1 |
| masses4_N5 | 68251 | 68285 | 34 | 30 | 1 / 2 | 1 |
| masses5_N4 | 44236 | 44263 | 27 | 24 | 2 / 0 | 1 |
| pop_091 | 145022 | 145023 | 1 | 1 | 0 | 0 |
| total | | | 72 | **64** | 3 / 2 | 3 |

All 8 added regions without QP agreement have radius 1.0e-8 to 6.6e-8 (the same band as the thin regions main already outputs). Of these, `masses4_N5 [0,1,2,71,78]` (centre outside the feasible set by 3.2e-5) and `[31,41,57,60,87]` (by 2.0e-8) are the ones the margin test should have caught (open question 1 of the review note).

## 2. Ten-problem check of the classification-LP removal

`gate_lp/fin/ten.<problem>.{fin,prev}.sets`: final v3 (no signed-depth LP) against the previous v3 (with it), on the ten masses problems of the audit.
Sets identical on 9 of 10. `masses4_N5`: the previous version has one more region, `[2,5,59,70,75]`, radius 1.25e-8, **no QP solution, centre outside the feasible set by 2.3e-6** (`out/x.prevonly.regions.txt`). So the removal drops a stray and loses no genuine region.

## 3. Parallel against serial (4-CPU tasks, `RAYON_NUM_THREADS=4`)

| problem | main parallel vs main serial | v3 parallel (before fix) vs v3 serial | v3 parallel (fix `9f25ffc`) vs v3 serial |
|---|---|---|---|
| masses4_N4 | 0 / 0 (16342) | 0 / 0 (2 runs) | 0 / 0 |
| masses5_N3 | 0 / 0 (5273) | 0 / 0 | 0 / 0 |
| masses3_N7 | 0 / 0 (38344, 3 runs) | **+2 regions in parallel** (38354 against 38352, 2 runs, same two) | 0 / 0 (38352, 2 runs) |

Cells are "only parallel / only serial". The two extra regions of the unfixed parallel solve, `[0,1,10,11,13,46,79]` and `[0,1,2,6,11,58,79]`, have no QP solution and their centres lie outside the feasible set by 8.3e-7 and 1.1e-5 (`out/x.par0.all.regions.txt`). Cause: `pivot_solve_par` did not run the release margin test that the serial path runs on a region built after a release. Fix `9f25ffc` runs it in the serial loop after the parallel builds (released sets are rare: 28 on masses3_N7). The fixed build's serial sets equal `v3c`'s (`out/sv3p.masses3_N7.sets`). Peak resident size of the parallel solve 1.44 GB; 9.3 s and 8.8 s on 4 CPUs.

## 4. Test suite

`~/rpopt/ci/ci_build.sh builder-v3 full` on `git archive 9f25ffc` (source at `~/rpopt/ci/src/builder-v3`): 158 passed, 0 failed, 3 ignored (see the last section).

## 5. Paired timing, v3 against main (release)

1-CPU array tasks, one per (problem, alternation); each task runs main twice and v3 twice in shuffled order (A/A tasks: main against a second copy of main). Five alternations per problem and pair; the ratio is computed inside each task, then the median is taken over the tasks. Files `time_lp/t9.*` and `~/rpopt/mplcp-v3/time/tv3.*`. Nodes were busy (load 28 to 110), which the within-task design absorbs: A/A medians are 0.997 to 1.002 on every problem.

| problem | main time (s) | A/A median | v3 / main median | v3 range |
|---|---:|---:|---:|---|
| masses5_N4 | 176 to 182 | 0.999 | **1.106** | 1.103 to 1.108 |
| masses5_N3 | 8.0 | 1.001 | **1.078** | 1.074 to 1.080 |
| masses4_N5 | 171 to 174 | 1.002 | **1.031** | 1.022 to 1.033 |
| masses4_N4 | 15.9 | 1.001 | 1.031 | 1.029 to 1.036 |
| masses4_N3 | 1.6 | 1.002 | 1.023 | 1.022 to 1.035 |
| masses3_N5 | 3.5 | 1.001 | 1.016 | 1.016 to 1.022 |
| masses3_N6 | 11.0 | 0.997 | 1.008 | 0.999 to 1.011 |
| masses3_N7 | 24.3 | 1.001 | 1.008 | 1.005 to 1.009 |
| pop_005 | 2.0 | 1.000 | 0.999 | 0.996 to 1.005 |
| rand_t12_x5_m15_s0 | 0.22 | 0.998 | 1.000 | 0.987 to 1.007 |
| median over the 10 problems | | 1.001 | **1.020** | |

The coordinator's ruling named masses5_N4 (+11%) and masses4_N5 (+4%); the measured +10.6% and +3.1% match. `masses5_N3` (+7.8%) was not in the ruling.

Where the time goes (single serial runs of `v3c`, `gate_lp/fin/ten.*.fin.out`):

| problem | solve (s) | law retries (s, share) | builds of released sets (count, s) | QP verdicts (count, s) |
|---|---:|---:|---:|---:|
| masses5_N4 | 192.6 | 10.2 (5.3%) | 922, 6.6 | 23, 0.0 |
| masses4_N5 | 172.5 | 3.9 (2.3%) | 335, 1.4 | 874, 0.0 |
| masses5_N3 | 8.6 | 0.4 (4.6%) | 48, 0.2 | |
| masses4_N4 | 16.1 | 0.4 (2.3%) | 39, 0.1 | |

## 6. The 355 and the 57 (audit `audit_c345cdc.md`)

On the sets of final v3 (`out/cmp355.out`, from the ten-problem solves):

| set of genuine regions lost by main | size | present in v3 |
|---|---:|---:|
| the 355 (in c345cdc, absent from a3ebf60) | 355 | **341** |
| the 57 (still absent from 6136b44 and the fix build) | 57 | **43** |

The 14 of the 57 that v3 still lacks all have Chebyshev radius 1.0e-8 to 5.1e-8, at the 1e-8 radius cut: masses3_N6 `[0,4,8,9,35,77]`, masses3_N7 `[4,8,12,13,22,43]`, masses4_N4 `[1,9,53,56]`, masses5_N4 `[2,12,37,67]`, and ten on masses4_N5. Recovery per problem of the 57: masses4_N5 23 of 33, masses5_N4 19 of 20, masses3_N7 1 of 2, the others 0 of 1 (masses3_N6, masses4_N4).

Wrong additions (regions v3 has and main lacks, without QP agreement), counted on the classification of item 1:

| problem | not QP-agreeing | of them with a centre outside the feasible set by more than 1e-9 or another QP active set |
|---|---:|---:|
| masses5_N4 | 3 | 1 |
| masses4_N5 | 4 | 3 |

The coordinator's ruling quotes "18 to 2" and "1 to 0" for these two problems; with this baseline (main `1e32363`) and this definition the counts are 3 (masses5_N4) and 4 (masses4_N5), or 1 and 3 under the stricter definition. The baselines differ (the ruling's counts were taken against earlier builds), so the numbers are not directly comparable; the 24 and 27 QP-confirmed additions of the ruling are reproduced (24 on masses5_N4; 27 on masses4_N5 among the sets within radius 1e-6, 30 over all).

## Other measurements on the way (out of scope, no decision needed)

Release limit 2 against 3 (`gate_lp/fin/lim{2,3}.*`): masses5_N4 same sets, masses4_N5 two regions fewer with limit 2; times are single runs on busy nodes and not comparable.

## Test suite result

`ci_build.sh builder-v3 full` on `git archive 9f25ffc` (161 tests, 12 test binaries, slow tier included): **158 passed, 0 failed, 3 ignored** (`~/rpopt/ci/run/builder-v3/summary.txt`). The slow test `pl_wnn::random_mpqp_theta8_b` took 2:53 on one run and 21 to 24 min on others (node dependent; it ran 21 min on another branch too); one task was cancelled by someone else's `scancel` and rerun alone.

## Review round (branch `builder-v3-fix`, serial solver only)

Scope: the user limited this round to the serial solver. **Parallel parity of release (review F4) is not checked, because parallel work is deferred.** E1 (parallel against serial) was not run; the parallel half of the fixes (F1, the rescued-tableau fix) is committed but unverified by a run.

Build: `f1`, binary md5 `c5f225727445` (`~/rpopt/mplcp-v3fix/bins/f1/region_hash`), source = branch `builder-v3-fix` at the code commit (`ppopt_rs/src` tree `efb67eb6`). Baseline: `m1e3` (md5 `83f20fe1c5ed`); its `ppopt_rs/src` tree (`ab95ae40`) equals main `5937f09`, so its outputs stand for main. Fixes: F1, F2a, F2b, rescued tableau, docs (F3, F5). Remote: `~/rpopt/mplcp-v3fix/{out,time}`.

| item | result |
|---|---|
| 157 problems, sets, f1 against main | 151 identical, 0 lost, 72 added on 6 problems (`masses3_N5` 1, `masses3_N6` 1, `masses3_N7` 8, `masses4_N5` 34, `masses5_N4` 27, `pop_091` 1) |
| f1 against `v3c` (the reviewed build) | identical sets on all 157 problems |
| QP check of the added regions with radius up to 1e-6 (`extra_regions_sol`, centre of each region) | 62 QP agree, 4 QP found no solution (centre inside the feasible set by 9.9e-9 to 1.3e-8, radius 1.2e-8 to 1.5e-8), 2 QP other (`masses3_N7` 1, `masses5_N4` 1; x difference 1e-1 to 1e0, tightness residual 1e-5 to 1e-4 and 1e-8 to 1e-7). No added region has a centre outside the feasible set. The other 4 added regions have radius above 1e-6 |
| margin test counts (157 runs) | `margin_lp_undecided` 0, `margin_lp_infeasible` 0, `refused_with_qp_agreeing` 0 in every run; refused by the margin test: `masses3_N6` 5, `masses3_N7` 10, `masses4_N5` 47, `masses5_N4` 3, all class 2 (tightness guard); release margin refusals 11, none QP-agreeing |
| 355 and 57 | 341 of 355 and 43 of 57 recovered (same as `v3c`); the 14 missing have radius 1.0e-8 to 5.1e-8 |
| `left` (sets still undecided at the end, serial) | 2, 4, 21, 216, 558, 0 on the six changed problems in the order above; nonzero on 8 of the 157 problems. Completeness is not proven on those |
| E2, the two strays of `masses4_N5` | margin at all three centres positive (see the change note, section 7); the 3.2e-5 and 2.0e-8 outside readings are not reproduced; F6 not implemented |
| E3, memo off, serial | sets identical on `masses5_N4` and `masses4_N5`; memo skips 918 and 235 retries, memo-off repeats 918 and 234; solve time with the memo 196.4 s and 177.1 s, without 202.0 s and 178.7 s (single runs) |

### Paired timing (serial, 1-CPU tasks, f1 against main; each task runs both binaries once in a shuffled order; ratio f1 / main, median over alternations)

| problem | main (s) | alternations | f1 / main (min to max) | A/A median (min to max) |
|---|---:|---:|:--|:--|
| `masses5_N4` | 181 | 5 | 1.105 (1.095 to 1.114) | 1.008 (1.006 to 1.010) |
| `masses4_N5` | 169 | 5 | 1.040 (1.039 to 1.070) | 0.997 (0.991 to 1.001) |
| `masses5_N3` | 8.0 | 5 | 1.078 (1.075 to 1.081) | 0.998 (0.994 to 1.008) |
| `masses4_N4` | 15.7 | 5 | 1.033 (1.032 to 1.050) | 0.998 (0.992 to 1.016) |
| `masses3_N6` | 10.9 | 7 | 1.014 (0.996 to 1.017) | 1.001 (0.997 to 1.030) |
| `masses3_N5` | 3.7 | 7 | 1.007 (1.002 to 1.027) | 0.999 (0.991 to 1.015) |
| `masses4_N3` | 1.6 | 7 | 1.026 (1.011 to 1.030) | 1.000 (0.996 to 1.003) |

The cost equals that of the reviewed build (+10.6%, +3.1%, +7.8% before). The memo and the rescued-tableau fix did not change it measurably.

### Test suite

`~/rpopt/ci/ci_build.sh v3fix full` on a `git archive` of the code commit: 158 passed, 0 failed, 3 ignored (161 tests, the same counts as the reviewed build).
