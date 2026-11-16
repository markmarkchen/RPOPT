# Rank-1 search cost: results (Negishi, serial 1-CPU tasks, AMD EPYC 7763, base `b7cdb35`)

Branch `rank1-cost`; change note `docs/review/changes/rank1-cost.md`. Switch `MPLCP_R1COST` (bit 0 early all-known skip, bit 1 flat member loop, bit 2 two-row emptiness test, bit 3 pooled vectors).
Scripts and tasks: `bench/rank1_cost/`. Remote: `~/rpopt/rank1cost/` (sources `src/{base,new,cnt}`, binaries `bins/`, small outputs `out/`; large outputs on `/scratch/negishi/hsuhsing/rank1cost/`, deleted at the end).
Jobs: build `r1c_build` (singleton, `CARGO_TARGET_DIR` on scratch).

## 1. Summary

| change | effect (paired serial, A/A 1.000) | region sets |
|---|---|---|
| bit 1 flat member loop | 0.971 geometric mean over 10 problems (0.945 to 0.996) | identical |
| bit 2 two-row test (with bit 1) | 0.971 (6) against 0.971 (2): no resolvable effect; pop_021 0.920 against 0.945 | identical |
| bit 3 pooled vectors (with bit 1) | 0.965 (10) against 0.971 (2): about 0.5% | identical |
| bits 1 to 3 (mask 14, default) | **0.983 median, 0.980 geometric mean over 32 problems** (losers 0.981, non-losers 0.977); 0.961 on the 10-problem ablation set | identical, 163 of 163 and 50 of 50 |
| bit 0 early all-known skip alone (mask 1) | **1.010** (slower) | identical |
| mask 15 (all four) | 0.991 median, 0.976 geometric mean (second run); 0.988 (first run) | identical |

Reading: the setup lever is worth 2% of the solve, not the 13% the empty searches cost. The empty-search time is dominated by the proof, not by the setup (section 3).

## 2. Counters (one cold solve per problem, `gap_ledger`, mask 15 for slots 13 to 17; slots 18 to 20 mask 14)

`early` = facets that reached the check (one vanishing slack row, decreasing); `jall` = all A + {c} - {j} known; `skip` = and A + {c} known (skipped). `tested` = members given a polytope test.
`dq` = emptied by DAQP, `lp-inf` = emptied by the LP with no feasible point, `lp-thin` = LP ball of radius at most 1e-9, `cheap` = emptied by the two-row test.

| problem | early | jall | skip | tested | dq | lp-inf | lp-thin | cheap |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 1,750 | 639 | 0 | 189 | 72 | 0 | 0 | 0 |
| masses4_N3 | 44,172 | 13,539 | 1,969 | 7,186 | 95 | 4,661 | 36 | 2 |
| masses4_N4 | 218,267 | 35,117 | 11,874 | 70,978 | 23,645 | 29,349 | 715 | 25 |
| masses5_N3 | 110,840 | 50,105 | 8,031 | 14,835 | 327 | 6,954 | 401 | 0 |
| pop_007 | 178,040 | 31,781 | 36 | 27,024 | 16,986 | 5,857 | 0 | 351 |
| pop_017 | 33,937 | 10,540 | 16 | 9,409 | 539 | 7,491 | 0 | 202 |
| pop_021 | 7,919 | 2,635 | 0 | 2,655 | 233 | 1,259 | 0 | 627 |
| pop_049 | 62,937 | 4,689 | 0 | 14,953 | 5,879 | 6,711 | 0 | 45 |
| pop_086 | 52,473 | 27,335 | 0 | 7,732 | 63 | 4,800 | 0 | 0 |
| pop_097 | 265,816 | 44,141 | 5 | 73,265 | 41,302 | 15,898 | 0 | 0 |
| rand_t10_x5_m20_s1 | 142,043 | 70,639 | 10 | 46,024 | 18,618 | 16,804 | 0 | 0 |
| rand_t8_x5_m20_s1 | 71,619 | 18,003 | 0 | 44,154 | 32,328 | 5,615 | 0 | 0 |
| rand_t8_x6_m24_s0 | 287,625 | 10,759 | 0 | 174,152 | 136,128 | 16,456 | 0 | 0 |

All 32 problems: `bench/rank1_cost/` task `count_task.sbatch`, outputs `out/count-15`, `out/count-14` on the cluster. No member lacked a coordinate bound (slot 20 is 0 everywhere).
Findings: (1) A + {c} - {j} are all known on 4% to 97% of the facets reaching the check (median 30%), but A + {c} is the dependent set of a Case 2 and is almost never in Seen, so the skip fires on 0% to 7%.
(2) Members left to the LP are infeasible, not thin (masses4_N4 29,349 against 715). (3) The two-row test proves 0.3% of tested members empty.

## 3. Timing

Paired, `r1c_pair`: one task per (problem, alternation); a task solves mask 0, mask X and a second copy of mask 0 (A/A) in shuffled order (one discarded warm-up, then 3 to 301 repetitions by size, one cold solve above 5 s); the ratio is taken inside the task, the table gives the median over 5 tasks (9 for problems under 10 ms).

### 3.1 Mask 14 against mask 0, 32 problems (`out/t3`)

| problem | base ms | m14 | A/A | problem | base ms | m14 | A/A |
|---|---:|---:|---:|---|---:|---:|---:|
| masses3_N2 | 17.9 | 0.979 | 1.000 | pop_059 | 1.62 | 1.008 | 1.030 |
| masses4_N2 | 151.8 | 0.990 | 1.056 | pop_065 | 138.4 | 0.984 | 1.000 |
| masses4_N3 | 1603 | 0.991 | 1.004 | pop_069 | 4.74 | 1.161 | 1.093 |
| masses4_N4 | 15443 | 0.997 | 1.014 | pop_073 | 1.99 | 0.982 | 1.000 |
| masses5_N2 | 170.6 | 0.992 | 0.998 | pop_086 | 694.3 | 0.975 | 0.998 |
| masses5_N3 | 8607 | 0.987 | 1.001 | pop_090 | 90.9 | 0.993 | 1.006 |
| pop_007 | 3259 | 0.968 | 0.991 | pop_097 | 5242 | 0.964 | 1.001 |
| pop_009 | 1.92 | 0.962 | 0.998 | pop_098 | 44.6 | 0.984 | 1.000 |
| pop_010 | 6.17 | 0.985 | 1.000 | rand_t10_x5_m20_s1 | 3509 | 0.957 | 1.002 |
| pop_014 | 0.47 | 0.974 | 1.022 | rand_t10_x6_m18_s0 | 2725 | 0.972 | 1.000 |
| pop_016 | 64.7 | 0.984 | 1.000 | rand_t6_x5_m20_s0 | 143.3 | 0.992 | 1.001 |
| pop_017 | 437.3 | 0.971 | 1.004 | rand_t8_x5_m20_s1 | 1433 | 0.952 | 1.005 |
| pop_021 | 188.9 | 0.895 | 1.024 | rand_t8_x6_m18_s0 | 1274 | 0.946 | 0.995 |
| pop_027 | 305.7 | 0.991 | 0.999 | rand_t8_x6_m24_s0 | 6077 | 0.946 | 1.000 |
| pop_049 | 1200 | 0.943 | 0.976 | pop_053 | 203.5 | 0.979 | 1.003 |
| pop_054 | 1.43 | 0.988 | 1.000 | pop_056 | 6.75 | 0.984 | 1.000 |

Median 0.983, geometric mean 0.980, A/A median 1.000 (range 0.976 to 1.093). Losers (26) 0.983 / 0.981; non-losers (6) 0.982 / 0.977. Single ratios of 4 ms or less (pop_069 1.161 against an A/A of 1.093) are noise.
The Negishi nodes were busy (other jobs of the account ran alongside; A/A pairs of single problems range 0.95 to 1.09, the median over problems is the evidence).
First run, mask 15 (`out/t1`) 0.9875 median; second run (`out/t2`) 0.991; pop_007 had an A/A of 0.948 in the second run (0.779 is not usable).

### 3.2 Ablation, 10 problems, 5 alternations (`out/abl`; mask 0 baseline)

| mask | meaning | median | geometric mean | range |
|---|---|---:|---:|---|
| 1 | early skip only | 1.010 | 1.009 | 0.987 to 1.020 |
| 2 | flat members | 0.973 | 0.971 | 0.945 to 0.996 |
| 6 | + two-row test | 0.978 | 0.971 | 0.920 to 0.995 |
| 10 | + pooled vectors | 0.967 | 0.965 | 0.937 to 0.991 |
| 14 | all but bit 0 | 0.972 | 0.961 | 0.905 to 0.995 |
| 15 | all | 0.985 | 0.977 | 0.925 to 0.995 |

A/A median 0.999. The row for rand_t10_x5_m20_s1 sat on a noisy node (A/A 0.963, base 8.4 s against 3.5 s elsewhere). Bit 0 is the only bit with a ratio above 1 on 9 of 10 problems.

## 4. Gate

| check | result |
|---|---|
| Region sets, 157 problems + 20/30 set (masses10_N2, masses15_N2, rand_t20_x5_m15/m20, rand_t30_x5_m15/m20), `region_hash mplcp`, `RPOPT_HASH_SCALE=1e6`, `b7cdb35` against mask 15 and mask 14 | sorted sets identical and `region_hash` line (region count, row hash at 1e-6, set hash) identical, 163 of 163 each |
| Walk-scale variants (`bench/walk_fix/manifest_step1.txt`, 50 variants), mask 0 against mask 15 and mask 14 | sorted sets identical, 50 of 50 each |
| Tests with `MPLCP_R1COST` 15 and 14: `mplcp_certificate`, `mplcp_rows` (2), `mplcp_tableau_law`, `mplcp_undecided`, `mplp_lex_enum`, lib `decide::*` (10, `error_cost` ignored), `algorithms::mplcp::tests`, `seen_set::tests` | 19 passed, 1 ignored, 0 failed |

The first 15-mask gate ran on an earlier commit (early check order and two-row test as first written); it was repeated on the final commit for 15 and 14 with the results above.
Rows in full precision were not compared (arithmetic order is unchanged by construction, argued in the change note).
