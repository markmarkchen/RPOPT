# Presolve option: implied rows removed by default, for every solver (branch `presolve-default`, base main `56bc3c9a`)

User decision 2026-11-17: the removal of rows implied by other rows (study: `mplcp_dep_rows.md`) is on by default for all solvers. This note measures the default: the bound guard, the cost of the step, the sorted sets of seven solvers against the presolve-off output of the same binary, point location, the test suite and the paired end-to-end standing. Change note `docs/review/changes/presolve-default.md`. Scripts, manifests and analysis: `bench/presolve_default/`; compact raw data: `bench/results/presolve_default_raw/`. All runs: serial 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`, one release build (`rp_build`), presolve off = `RPOPT_DEP_ROWS=0` on the same binary.

## Answer

1. **Gate, mplcp, 163 problems + 50 walk variants.** Sorted sets identical to presolve off on 161 of 163 (verbatim, in the numbering of the program with all rows) and on all 50 walk variants (none of the 50 has a removable row); region counts equal on the same 161. The two that change are the known ones: **pop_059 (53 to 52) and pop_045 (61 to 59)**. Under the label rule all 163 are equal. `LFREE` (law and facet rows, label free) differs on 16 of the 60 problems with removals, as it must: the facets of removed rows are gone.
2. **Other six solvers, on the 60 problems with removals** (graph, combinatorial_graph, parametric_daqp, geometric, combinatorial, mplp_lex; the 103 problems without a removable row load the same program, so their output is the presolve-off output by construction and was not run): verbatim equal sets on 58 of 60 (graph, combinatorial_graph), 58 of 59 (geometric, mplp_lex), 53 of 55 (combinatorial), 55 of 60 (parametric_daqp). The differences:

   | solver | pop_059 | pop_045 | other |
   |---|---|---|---|
   | mplcp | 53 to 52 | 61 to 59 | |
   | graph | 54 to 52 | 61 to 59 | |
   | combinatorial_graph | 54 to 52 | 62 to 59 | |
   | combinatorial | 54 to 52 | 62 to 59 | |
   | parametric_daqp | 54 to 52 | 62 to 59 | pop_066 94 to 93, pop_076 14,998 to 14,997, pop_091 144,484 to 144,485 |
   | geometric | 53 to 52 | equal | |
   | mplp_lex (= geometric on a QP) | 53 to 52 | equal | |

   Under the label rule every pair is equal except parametric_daqp on pop_066, pop_076 and pop_091 (one region each). Point location (below) finds nothing lost there: x* equals at all sampled points, no sampled point is outside the reduced partition. pop_066: 93 of the 94 original regions were sampled (the other has no Chebyshev ball) and the reduced run reports 93, pop_076 loses one set `(0,1,3,4,20)` and pop_091 gains one `(0,11,14,18,21,37)`; these are ±1 on 14,998 and 144,484 regions of an algorithm that decides regions with daqp tolerances; `pdaqp_setdiff.txt`. No timeouts caused a missing pair except: `combinatorial` on di_N12 to di_N30 (OUT_OF_MEMORY at 1900 MB in the presolve-off run, 5 problems), `geometric` and `mplp_lex` on pop_091 (over 280 s).
3. **Point location** (`dep_locate`, presolve-off program against the default, 7 solvers on pop_059 and pop_045; pdaqp also on pop_066, pop_076, pop_091): every original region lies in one reduced region (0 split), x* differs at 0 sampled points, 0 points not found. 53 to 62 regions and 413 to 486 points per run (`point_location.txt`). On pop_059 and pop_045 the reduced run holds more than one sampled original region in one region (coarsening), except geometric and mplp_lex on pop_045 (59 to 59).
4. **Guard.** `bound_guard = 1e-8`: of the 174 removed rows (60 problems) it keeps **0**. Keeping rows with `bound > g (1 + abs(b_k))`: g = 1e-9 keeps 3 (di_N25 1, di_N30 2), g = 1e-10 keeps 39 (23 problems), g = 1e-7 and 1e-6 keep 0. The largest absolute bounds are on the problems with huge data: pop_063 5.3e-4 (box R = 1e9, ratio to `1 + abs(b_k)` at most 9.1e-10), pop_015 2.3e-4, pop_035 1.7e-4, pop_044 1.9e-4, pop_061 1.1e-4, pop_070 1.2e-4; none exceeds 1e-8 relative to the row's own scale (`b_k` is 1e5 to 1e7 there). Undecided 0, uncertified 0 on all 60.
5. **Cost of the step** (median of 3 runs of `dep_rows` per program, 163 programs; `cost_all_163.md`): 0.01 ms (3 rows) to 3.45 ms (pop_091, 42 rows, whose solve is 28 s); mean 0.25 ms; the 103 programs without a removable row cost 0.16 ms on average (largest 0.76 ms, masses15_N2). **The step is more than 10% of the mplcp solve on 32 of the 60 problems with removals, and more than 100% on 19 of them** (di_N8, di_N10 to di_N30, pop_003, pop_020, pop_022, pop_026, pop_038, pop_044, pop_063, pop_067, pop_071, pop_072, pop_089, pop_100), because the solve itself is 0.01 to 0.7 ms there. It is a one-time cost of building the program (it is part of "load plus presolve"), not of each solve. Section 3.
6. **Standing, paired, solve plus presolve of both entries, new default.** mplcp against each problem's best other solver with at least 95% of mplcp's regions: **at or below 1 on 47 of 60** (45 of 60 counting the solve only); A/A median 1.000 (0.980 to 1.016). The 13 above 1 are small problems (pop_009 1.119, pop_010 1.029, pop_014 1.163, pop_020 1.112, pop_022 1.014, pop_058 1.107, pop_059 1.154, pop_067 1.059, pop_071 1.028, pop_072 1.008, pop_093 1.329, pop_094 1.094, pop_100 1.444); parametric_daqp is the best other on all of pop_009, pop_010, pop_014, pop_022, pop_058, pop_059, pop_067, pop_071, pop_093, pop_094, pop_100. On/off for mplcp itself: solve alone median 0.961; with the presolve added 1.127 (the presolve dominates the sub-millisecond problems: di_N30 5.3x, pop_026 5.6x, pop_022 6.4x).
7. **Test suite:** 225 passed, 0 failed, 8 ignored (233 tests, the known-slow tier not run). First run 221 / 4 failed: three tests that build twin-bearing programs on purpose now pass `Presolve::off()`, and `lowrank::compress` indexed the reduced rows with full-numbering labels (fixed). No stored hash changed.

## 1. Gate

Binary: release build of the branch (`region_hash_pd`, `walk_scale_pd`), 540 s limit for mplcp, 280 s for the others; dep0 and dep1 on the same binary. Comparison: `compare_pd.py`. "Verbatim" is the equality of the sorted lists of distinct active sets as printed (both runs report the numbering of the program with all rows, see the README); "label rule" is `S' = (S minus removed) union supp(lambda_k)` applied to the presolve-off sets, with the composed supports of the run. Full table: `gate_compare.md`.

| solver | pairs | with removals | verbatim equal | label rule equal | region counts equal | LFREE equal |
|---|--:|--:|--:|--:|--:|--:|
| mplcp (163) | 163 | 60 | 161 | 163 | 161 | 147 |
| mplcp walk variants (50) | 50 | 0 | 50 | 50 | | |
| graph | 60 | 60 | 58 | 60 | 58 | 44 |
| combinatorial_graph | 60 | 60 | 58 | 60 | 58 | 44 |
| parametric_daqp | 60 | 60 | 55 | 57 | 55 | 44 |
| geometric | 59 | 59 | 58 | 59 | 58 | 45 |
| mplp_lex | 59 | 59 | 58 | 59 | 58 | 45 |
| combinatorial | 55 | 55 | 53 | 55 | 53 | 39 |

## 2. Bound guard on the 174 removals

`dep_rows_pd`, every certified row with its composed `bound` and `bound / (1 + abs(b_k))` (`cost_all_163.md` has the per-problem maxima). The guard compares `bound` with `g (1 + abs(b_k))`; the box R of the bound is `max(1e4, 100 offset)`, 1e4 on most problems and up to 1e9 where the data are huge. Rows kept by the guard (count of the 174 removed rows, certificates composed without the guard):

| g | rows kept | problems |
|---|--:|---|
| 1e-6, 1e-7, 1e-8 | 0 | |
| 1e-9 | 3 | di_N25 (1), di_N30 (2) |
| 1e-10 | 39 | di_N8, di_N10 to di_N30, pop_026 (4), pop_035, pop_044, pop_045 (2), pop_056, pop_059, pop_062, pop_063 (2), pop_065, pop_066, pop_068, pop_076, pop_080 (4), pop_087, pop_091, pop_096 (3) |

Justification of the default: the test accepts a row when the certificate's gap is at most `eps (1 + abs(b_k))` with eps = 1e-8; a guard of the same size says that the certificate, with its residual and rounding taken over the whole Farkas box, may not do worse than the margin the test already tolerates. The relative form follows the row's units (a row with `b_k` = 1e6 has bound 1e-4 for the same relative quality as 1e-10 on a row with `b_k` = 1). It is not a tight statement about the region where the problem lives: R = 1e9 is a worst-case box. With the default the guard never fires on the benchmark; it protects problems whose certificate residual or box is large (the gate for that is `tests/presolve.rs::bound_guard_keeps_a_row_whose_bound_exceeds_it`).

## 3. Cost: presolve against the solve

Median of 5 paired tasks (mplcp default, A/A entry, mplcp off, best other solver; `alg_time_pd`, one load per process, `presolve_ms` = the removal alone, `load_ms` the JSON parse, base processing and presolve), tables `standing_time.md`. The five small POP problems:

| problem | mplcp solve ms | presolve ms | presolve / solve | on / off, solve | on / off, solve + presolve | mplcp / best other, solve + presolve |
|---|--:|--:|--:|--:|--:|--:|
| pop_059 | 1.29 | 0.079 | 6.1% | 0.713 | 0.758 | 1.154 (parametric_daqp) |
| pop_014 | 0.46 | 0.080 | **17.5%** | 0.954 | 1.131 | 1.163 (parametric_daqp) |
| pop_009 | 1.79 | 0.086 | 4.8% | 0.966 | 1.012 | 1.119 (parametric_daqp) |
| pop_045 | 0.98 | 0.355 | **36.2%** | 0.621 | 0.852 | 0.759 (graph) |
| pop_081 | 3 rows, no removal | 0.01 | 0.3% of a 3 ms cold solve | | | |

pop_014 and pop_045 exceed 10%. For pop_045 the solve gets 38% faster, so presolve plus solve is 15% faster than presolve off; for pop_014 the solve gets 4.6% faster and the step costs 17.5% of it, a net 13% slower end to end. The step is a one-time cost of building the program and is also paid by every other solver that runs on it. It exceeds 10% of the mplcp solve on 32 of the 60 problems with removals; the table in `standing_time.md` has all 60. The step costs 0.03 to 0.7 ms on those; the long solves (pop_001 240 ms to pop_091 28 s) pay 0.0% to 2.6%.

## 4. Paired standing (solve + presolve), the 60 problems

Entries per task (shuffled order, one process each; reps chosen by a calibration solve): mplcp default, mplcp default again (A/A), mplcp presolve off, the best other solver of the goal-status tables (graph, parametric_daqp, geometric, combinatorial or combinatorial_graph) plus parametric_daqp and graph; the 25 problems without a table entry run all five others. Five alternations per problem (three paired alternations of one solve for pop_061 and pop_091). Ratios are computed inside a task and the median taken over the problem's tasks. The best other is the solver with the lowest median time among those with at least 95% of mplcp's regions. Per problem: `standing_time.md`.

| count over the 60 | solve + presolve | solve only |
|---|--:|--:|
| mplcp at or below 1 | 47 | 45 |
| A/A median (min, max) | 1.000 (0.980, 1.016) | |

Noise: single-problem A/A ratios reach 0.98 to 1.016 here, so ratios within 3% of 1 on the sub-millisecond problems are not resolved. The earlier published standing against complete partitions was 100 of 111 at or below 1 on a different set (all problems with a complete partition); this table covers the 60 problems with removals only.

## 5. Not done

Python binding not run (cargo check only). Lean round and Fable review follow. combinatorial on di_N12 to di_N30 is out of memory at 1900 MB in the presolve-off run itself; geometric and mplp_lex on pop_091 time out at 280 s in the presolve-off run.
