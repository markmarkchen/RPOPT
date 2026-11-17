# presolve-default-2: two-stage implied-row test, gates, cost and timing

Branch `presolve-default-2` (commit of the code: 368ff2df, test fix in the commit that adds this file). Change note: `docs/review/changes/presolve-default.md`. Raw data: `bench/results/presolve_default_raw/pd2_compare.txt`, `pd2_cost.md`, `pd2_onoff.md`. Scripts and manifests: `bench/presolve_default2/`. All runs: serial 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`, `--mem=1900M`. Tags: M0 = main 4b73704c (no presolve), O1 = fa99d0b3 (sequential removal, on), N1 / N0 = this branch on / off.

## 1. Gates

| gate | result |
|---|---|
| N0 against M0, bit for bit (sorted-set files byte-equal, hash fields equal) | identical on every pair: mplcp 157, combinatorial 55, combinatorial_graph 60, geometric 59, graph 60, mplp_lex 58, parametric_daqp 60, walk variants 50 |
| N1 against O1 (sorted sets and region counts) | equal on every pair, no differing row: mplcp 157, combinatorial 55, combinatorial_graph 60, geometric 59, graph 60, mplp_lex 59, parametric_daqp 60, walk variants 50 |
| N1 against N0 (context, verbatim equal sets) | mplcp 155 of 157, combinatorial 53 of 55, combinatorial_graph 58 of 60, geometric 58 of 59, graph 58 of 60, mplp_lex 58 of 59, parametric_daqp 55 of 60, walk 50 of 50 |
| dp, di_N8, di_N10, di_N12 (on against off) | sets equal, 11 regions, candidates equal; the on run removed 2 rows (before: 34, 42, 50) |

Missing pairs: 6 of the 163 mplcp programs (masses10_N2, masses15_N2, rand_t20_x5_m15_s0, rand_t20_x5_m20_s0, rand_t30_x5_m15_s0, rand_t30_x5_m20_s0) exit with rc=101 on every tag including main M0, so they are not paired (not looked into here); `combinatorial` on di_N12 to di_N25 ran out of memory at 1900 MB (8 tasks, the O1/M0 pair and the N1/N0 pair), as in the presolve-off run of `presolve_default.md`.

## 2. Added construction cost (ms, constructor on against off, median of 9 alternating loads)

| group | programs | mean | median | max | median share of the mplcp solve | over 10% | over 100% |
|---|--:|--:|--:|--|--:|--:|--:|
| 60 with removals, fa99d0b3 | 60 | 0.306 | 0.175 | 2.461 (di_N30) | 2.36% | 14 | 1 |
| 60 with removals, this branch | 60 | 0.419 | 0.228 | 3.576 (di_N30) | 3.31% | 13 | 2 |
| 97 without removals, fa99d0b3 | 97 | 0.131 | 0.080 | 1.175 (masses2_N12) | 0.05% | 0 | 0 |
| 97 without removals, this branch | 97 | 0.081 | 0.024 | 0.561 (pop_047) | 0.01% | 0 | 0 |

The two-stage form halves the cost on programs without a removable row and is not cheaper on programs with removals (a row that survives the first stage as a candidate pays the first-stage LP and then the old code). The share uses the solve time of the N1 region_hash run, which has 1 ms resolution; shares on solves of 0 to 2 ms are rough. Per program: `pd2_cost.md`.

## 3. End to end, mplcp on against off (solve plus construction cost), paired

Tasks: 3 entries (default, default again as the A/A pair, off) in shuffled order, 5 alternations per problem (solves of 5 s or more: three alternations of two pairs, 2 solves each). Ratios inside a task, median over the problem's tasks. 402 tasks, all completed.

| group | problems | on / off, solve + construction (median) | solve only (median) | A/A median (min, max) | over 1.05 | over 1.10 |
|---|--:|--:|--:|--|--:|--:|
| 60 with removals | 60 | **1.081** | 0.956 | 0.999 (0.460, 7.167) | 31 | 29 |
| 20 without removals | 20 | 1.004 | 1.000 | 1.000 (0.636, 1.085) | 3 | 3 |
| all | 80 | 1.015 | 0.972 | 0.999 (0.460, 7.167) | 34 | 32 |

The earlier sequential form had an end-to-end median of 1.127 on the 60; the two-stage form 1.081. Worst problems (on / off): di_N30 6.84, pop_089 6.62, pop_026 6.35, pop_100 5.69, di_N25 5.63, pop_022 5.27, pop_038 5.02, di_N20 4.12, di_N15 3.68, pop_063 3.38. These all have solves of 0.01 to 0.6 ms against 0.04 to 3.7 ms of construction. The A/A column on the same sub-millisecond problems ranges from 0.46 to 7.2 (pop_089, 0.01 ms), so single ratios there are not resolved; the median over many problems is. Slow problems are unaffected (pop_004 0.651 is a real 35% gain of the solve; pop_008, pop_070: 0.999, 0.994). The full table is in `pd2_onoff.md`.

## 4. Test suite

First run (job 46101876): 229 passed, 1 failed, 8 ignored. The failure was a new test, `saved_solutions_keep_the_label_map`, at its last check: `verify_solution` of a saved and loaded solution of the presolve-off program. In that program the implied row is kept and is active together with rows 0 and 3, so the dual of that LP is not unique; the check now compares the loaded solution with the unsaved one. Rerun after the fix: 230 passed, 0 failed, 8 ignored (238 tests; the known-slow test was not waited for or rerun).
