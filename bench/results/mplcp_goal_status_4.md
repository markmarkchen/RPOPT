# mplcp against the best other solver, fourth measurement (main 6ca552e)

Measurement only, no solver change. Same 111 problems as `mplcp_goal_status.md`, `mplcp_goal_status_2.md` and `mplcp_goal_status_3.md`, release profile, Negishi
(AMD EPYC 7763), serial, 1 CPU per task. Main 6ca552e adds, since the tree of goal status 3 (05e7aee), the following changes:
- **layer 1** (the pivot decision with a local error estimate, used as the fallback for the rank-1 refusals of reasons 3 and 5, on by default);
- the **box cut** (on from 10 parameters) and the **certified engine bounds** (LP bounds of the box chain and the shared builder certified from multipliers; box-118);
- **perf-box** (box-chain update loops without per-element bounds checks, flat box points, reused scratch and LU buffers; same operations in the same order);
- **rank1-cost** (the cheaper rank-1 test);
- **facet-pair** (facet-pair certificate before the Chebyshev LPs in `build_region`), on at fraction 0.85;
- **reject-early-2** (a Singular refusal after a tightness-guard refusal is released unless the active rows certify dependence);
- **lp-cert2** (the revised Farkas acceptance of the small-LP certificate);
- **audit-lp** (`lp_small::certificate_revised` uses `farkas_accept`, Undecided on refusal; sharded counters).

**What was re-run (user's instruction: `mplcp` only).** Array 46038325, 351 tasks, one 1-CPU task per (problem, alternation), 3 alternations: the 333 tasks of goal status 3
(`man_time.txt`, same repetition counts) plus 18 tasks for the six 20- and 30-parameter mpQPs of `highdim_20_30.md` (see the last section). `examples/alg_time` was built once from the sources of
6ca552e (job `st4_build` 46038323, singleton, node-local `/tmp/$USER-st4-$SLURM_JOB_ID`, `timeout 20m cargo build --release --example alg_time`, 2 min 24 s; binary `alg_time` md5 af771f2e,
cache key `src-90e4ae246fc0-lock-049f3bfd-ex-st4`, also copied to `/scratch/negishi/hsuhsing/st4/`). Sources were extracted with `tar -m` and every `.rs`, `Cargo.toml` and `Cargo.lock` touched before the build.
The method is that of goal status 3: a task runs `mplcp` and a second copy of `mplcp` (the A/A pair) in a shuffled order, with the same repetition rule (one warm-up solve, then 1 timed solve above 5 s,
3 from 1 to 5 s, 7 from 4 ms to 1 s, 51 and 301 below); the time of a problem is the median over its three tasks. 351 of 351 tasks completed.
**The other solvers were not re-run:** their times are the stored medians goal status 3 used (the first measurement's timing array 45894359, `mplcp-build-speed/ab_out/p1`), read from the goal status 3 table;
for the six 20- and 30-parameter problems they are the medians of the other solvers' stage 2 tasks of `highdim_20_30.md` (`highdim2030/time_out`). Scripts and manifests: `~/rpopt/st4` on Negishi
(`st4_build.sbatch`, `time.sbatch`, `time_task.py`, `man_time.txt`), tables from `bench/goal_status_4.py`.

**Cross-run caveat.** As before, the ratio is new `mplcp` ms over a stored time from another run, on other nodes and loads, so each ratio carries
the cross-run noise; a ratio from 0.93 to 1.07 is marked "within noise" and is not a win or a loss. A/A of this run over the 111 problems: median
1.000, range 0.908 (sys3x2_N6) to 1.026 (sys3x2_N5). Nodes (37): a001 (5), a002 (2), a004 (59), a005 (3), a007 (7), a008 (4), a009 (8), a011 (19), a012 (24), a014 (30), a017 (2), a021 (5), a023 (8), a025 (8), a026 (11), a031 (21), a032 (5), a033 (7), a034 (13), a039 (12), a040 (4), a042 (9), a044 (3), a045 (22), a047 (2), a050 (1), a051 (2), a055 (2), a056 (17), a057 (2), a058 (8), a059 (2), a060 (5), a061 (5), a064 (5), a067 (8), a068 (1) tasks
(351 in all). Load average at task start and end: median 53, range 1 to 111 (shared 128-core nodes). The widest A/A range comes from node a061 at load 100: sys3x2_N6 (alternations 0 and 1, 46 to 47 ms on a061, 33.5 ms on a064 in alternation 2)
and sys3x2_N5 (alternation 2) were slowed there, so their times in this run are high by up to 35% and are not a code effect.

Validity is not re-checked here: the changes were gated by region-set comparisons (161 problems identical for facet-pair at 0.85; 163 for audit-lp) and the test suite, see the notes of each merge. **Region counts** changed on 4 problems, by one region each (old to new):
masses3_N6 22153 to 22152, masses3_N7 38352 to 38353, masses4_N3 2953 to 2954, masses4_N4 16342 to 16343. The other 107 problems return the same number of regions as in goal status 3.

## Result

Comparison (1), `mplcp` against the best other solver of any kind, as in goal status 3: `mplcp` is at or below the best other on **83 of 111**
problems (previous: 61) and at or below 1.07 on 93 (previous: 73); 66 are clearly below (ratio below 0.93; previous: 54). Time of `mplcp` against goal status 3 (geometric mean of new ms over
old ms, all 111): 0.921; by parameter count: 2: 1.039, 3: 1.010, 4: 0.971, 5: 0.951, 6: 0.931, 7: 0.906, 8: 0.881, 10: 0.838, 12: 0.768, 14: 0.729, 16: 0.705. 52 problems are more than 7% faster; 8 are more than 7% slower
(the sub-millisecond di_ and dinv_ problems, whose times are rounded to 0.01 ms and move by one unit, plus sys3x2_N6 and masses2_N10, which ran on loaded nodes, see above).

| params | problems | mplcp / best, geometric mean | worst problem (ratio, winner) | ratio above 1 | above 1.07 | previous (05e7aee): geometric mean, above 1, above 1.07, worst |
|---:|---:|---:|---|---:|---:|---|
| 2 | 13 | 0.541 | dinv_N8 (0.71, geometric) | 0 | 0 | 0.525, 0, 0, dinv_N8 (0.71) |
| 3 | 5 | 0.487 | sys3x2_N6 (0.58, geometric) | 0 | 0 | 0.482, 0, 0, sys3x2_N3 (0.62) |
| 4 | 15 | 0.524 | pop_059 (1.37, parametric_daqp) | 3 | 3 | 0.539, 3, 3, pop_059 (1.42) |
| 5 | 11 | 0.257 | pop_083 (0.92, parametric_daqp) | 0 | 0 | 0.270, 0, 0, pop_012 (0.94) |
| 6 | 18 | 0.856 | masses3_N2 (1.12, parametric_daqp) | 4 | 1 | 0.924, 9, 6, masses3_N2 (1.19) |
| 7 | 15 | 1.002 | pop_021 (1.24, combinatorial_graph) | 8 | 5 | 1.105, 13, 8, pop_021 (1.42) |
| 8 | 20 | 1.026 | masses4_N4 (1.93, parametric_daqp) | 9 | 6 | 1.165, 16, 13, masses4_N4 (2.23) |
| 10 | 7 | 1.093 | masses5_N3 (2.36, parametric_daqp) | 3 | 2 | 1.304, 6, 5, masses5_N3 (2.83) |
| 12 | 3 | 0.783 | masses6_N2 (1.09, parametric_daqp) | 1 | 1 | 1.019, 1, 1, masses6_N2 (1.47) |
| 14 | 2 | 0.697 | masses7_N2 (0.96, parametric_daqp) | 0 | 0 | 0.956, 1, 1, masses7_N2 (1.36) |
| 16 | 2 | 0.593 | masses8_N2 (0.77, parametric_daqp) | 0 | 0 | 0.840, 1, 1, masses8_N2 (1.19) |
| all | 111 | 0.695 | masses5_N3 (2.36, parametric_daqp) | 28 | 18 | 0.755, 50, 38, masses5_N3 (2.83) |

(The "previous" column is goal status 3: geometric mean, number above 1, number above 1.07, worst problem with its ratio.)

Comparison (2), `mplcp` against the best other solver that returns complete partitions: **87 of 111** at or below 1 (previous: 64), 97 at or below 1.07 (previous: 77); 70 clearly below 0.93 (previous: 57).

**Rule (unchanged).** `parametric_daqp` misses 23% to 31% of the genuine thin regions on the `masses` problems (measured on masses5_N3, masses4_N3 and masses4_N4),
so its time is not a valid reference there. On every problem whose name starts with `masses` (21 of the 111), the reference is the fastest of the
other solvers' stored timed medians with `parametric_daqp` left out; on all other problems nothing changes (`parametric_daqp` also returns fewer regions on some degenerate POP problems, e.g. 317,175
against 321,026 on pop_002, which this measurement does not correct for). The rule changes the reference on 11 problems. For `masses4_N4` and `masses5_N3` the stored reference is the cold screening time
(a single solve) of `combinatorial`, as in goal status 3 (12864.46 and 5718.89 ms); it is probably a few percent high, which favours `mplcp`.

| params | problems | mplcp / best, geometric mean | worst problem (ratio, winner) | ratio above 1 | above 1.07 | previous (05e7aee): geometric mean, above 1, above 1.07, worst |
|---:|---:|---:|---|---:|---:|---|
| 2 | 13 | 0.541 | dinv_N8 (0.71, geometric) | 0 | 0 | 0.524, 0, 0, di_doc_N3 (0.71) |
| 3 | 5 | 0.487 | sys3x2_N6 (0.58, geometric) | 0 | 0 | 0.482, 0, 0, sys3x2_N3 (0.62) |
| 4 | 15 | 0.524 | pop_059 (1.37, parametric_daqp) | 3 | 3 | 0.539, 3, 3, pop_059 (1.42) |
| 5 | 11 | 0.257 | pop_083 (0.92, parametric_daqp) | 0 | 0 | 0.270, 0, 0, pop_012 (0.94) |
| 6 | 18 | 0.841 | masses3_N2 (1.04, graph) | 2 | 0 | 0.906, 8, 5, pop_017 (1.16) |
| 7 | 15 | 1.002 | pop_021 (1.24, combinatorial_graph) | 8 | 5 | 1.105, 13, 8, pop_021 (1.42) |
| 8 | 20 | 0.972 | masses4_N4 (1.18, combinatorial) | 9 | 5 | 1.103, 16, 13, masses4_N4 (1.36) |
| 10 | 7 | 0.955 | masses5_N3 (1.25, combinatorial) | 2 | 1 | 1.140, 6, 5, masses5_N3 (1.49) |
| 12 | 3 | 0.694 | masses6_N2 (0.76, combinatorial) | 0 | 0 | 0.902, 1, 0, masses6_N2 (1.02) |
| 14 | 2 | 0.593 | masses7_N2 (0.69, combinatorial) | 0 | 0 | 0.813, 0, 0, masses7_N2 (0.99) |
| 16 | 2 | 0.507 | masses8_N2 (0.56, combinatorial) | 0 | 0 | 0.719, 0, 0, masses8_N2 (0.87) |
| all | 111 | 0.674 | pop_059 (1.37, parametric_daqp) | 24 | 14 | 0.733, 47, 34, masses5_N3 (1.49) |

(The "previous" column of this table is goal status 3 over the same reference.)

### Problems whose reference changes under the rule
| params | problem | regions | mplcp ms | best other (rule 1) | best other (rule 2) | ratio, rule 1 | ratio, rule 2 |
|---:|---|---:|---:|---|---|---:|---:|
| 6 | masses3_N2 | 169 | 17.84 | parametric_daqp 15.91 | graph 17.15 | 1.121 | 1.040 |
| 6 | masses3_N3 | 955 | 154.94 | parametric_daqp 144.98 | graph 165.07 | 1.069 | 0.939 |
| 6 | masses3_N4 | 3643 | 911.14 | parametric_daqp 906.70 | graph 1014.57 | 1.005 | 0.898 |
| 8 | masses4_N2 | 327 | 77.92 | parametric_daqp 61.46 | combinatorial 76.00 | 1.268 | 1.025 |
| 8 | masses4_N3 | 2954 | 1501.80 | parametric_daqp 899.62 | combinatorial 1319.21 | 1.669 | 1.138 |
| 8 | masses4_N4 | 16343 | 15174.17 | parametric_daqp 7880.98 | combinatorial 12864.46 | 1.925 | 1.180 |
| 10 | masses5_N2 | 373 | 158.36 | parametric_daqp 130.96 | combinatorial 177.23 | 1.209 | 0.894 |
| 10 | masses5_N3 | 5273 | 7125.45 | parametric_daqp 3013.71 | combinatorial 5718.89 | 2.364 | 1.246 |
| 12 | masses6_N2 | 383 | 239.74 | parametric_daqp 219.91 | combinatorial 316.46 | 1.090 | 0.758 |
| 14 | masses7_N2 | 393 | 425.92 | parametric_daqp 444.68 | combinatorial 614.06 | 0.958 | 0.694 |
| 16 | masses8_N2 | 399 | 558.96 | parametric_daqp 729.54 | combinatorial 996.60 | 0.766 | 0.561 |

Without `parametric_daqp`, `mplcp` is above 1.07 on three of the eleven (masses4_N3 1.14, masses4_N4 1.18, masses5_N3 1.25; goal status 3: 1.36, 1.36, 1.49), within 1.07 on masses3_N2 and masses4_N2 (1.04, 1.03),
and below 1 on masses3_N3, masses3_N4, masses5_N2, masses6_N2, masses7_N2 and masses8_N2 (0.94, 0.90, 0.89, 0.76, 0.69, 0.56).
Against `parametric_daqp` itself (comparison (1)), `mplcp` is still 1.67 to 2.36 times slower on masses4_N3, masses4_N4 and masses5_N3, which the rule discounts because that solver loses thin regions.

### Problems whose side of 1 changed since goal status 3
Comparison (1), against the same stored best other (previous = goal status 3):

| params | problem | previous | now | direction |
|---:|---|---:|---:|---|
| 6 | masses3_N4 | 0.974 | 1.005 | now above 1 (within noise) |
| 6 | pop_025 | 1.006 | 0.944 | now below 1 (within noise) |
| 6 | pop_049 | 1.137 | 0.945 | now below 1 (within noise) |
| 6 | pop_053 | 1.110 | 0.946 | now below 1 (within noise) |
| 6 | rand_t6_x5_m20_s0 | 1.113 | 0.979 | now below 1 (within noise) |
| 6 | rand_t6_x5_m20_s1 | 1.041 | 0.980 | now below 1 (within noise) |
| 6 | rand_t6_x6_m24_s0 | 1.023 | 0.928 | now below 1 |
| 7 | pop_004 | 1.066 | 0.940 | now below 1 (within noise) |
| 7 | pop_005 | 1.022 | 0.879 | now below 1 |
| 7 | pop_068 | 1.004 | 0.943 | now below 1 (within noise) |
| 7 | pop_080 | 1.002 | 0.963 | now below 1 (within noise) |
| 7 | pop_085 | 1.047 | 0.997 | now below 1 (within noise) |
| 8 | pop_007 | 1.188 | 0.980 | now below 1 (within noise) |
| 8 | pop_028 | 1.022 | 0.918 | now below 1 |
| 8 | pop_061 | 1.063 | 0.905 | now below 1 |
| 8 | rand_t8_x5_m20_s0 | 1.007 | 0.876 | now below 1 |
| 8 | rand_t8_x5_m20_s1 | 1.095 | 0.953 | now below 1 (within noise) |
| 8 | rand_t8_x6_m18_s0 | 1.103 | 0.972 | now below 1 (within noise) |
| 8 | rand_t8_x6_m24_s0 | 1.135 | 0.977 | now below 1 (within noise) |
| 10 | rand_t10_x5_m20_s0 | 1.006 | 0.954 | now below 1 (within noise) |
| 10 | rand_t10_x6_m18_s0 | 1.118 | 0.886 | now below 1 |
| 10 | rand_t10_x6_m24_s0 | 1.142 | 0.948 | now below 1 (within noise) |
| 14 | masses7_N2 | 1.361 | 0.958 | now below 1 (within noise) |
| 16 | masses8_N2 | 1.188 | 0.766 | now below 1 |

One problem went from below 1 to above 1 (masses3_N4, within noise); 23 went from above to below, 7 of them clearly (ratio below 0.93, "now below 1" without a noise mark).

Comparison (2), against the same reference. Masses3_N4 is already below 1 against the complete-partition reference, and masses5_N2, masses6_N2 are added (the complete-partition reference is slower than `parametric_daqp`); masses7_N2 and masses8_N2 were already below 1 in goal status 3 against it:

| params | problem | previous | now | direction |
|---:|---|---:|---:|---|
| 6 | pop_025 | 1.006 | 0.944 | now below 1 (within noise) |
| 6 | pop_049 | 1.137 | 0.945 | now below 1 (within noise) |
| 6 | pop_053 | 1.111 | 0.946 | now below 1 (within noise) |
| 6 | rand_t6_x5_m20_s0 | 1.113 | 0.979 | now below 1 (within noise) |
| 6 | rand_t6_x5_m20_s1 | 1.041 | 0.980 | now below 1 (within noise) |
| 6 | rand_t6_x6_m24_s0 | 1.023 | 0.928 | now below 1 |
| 7 | pop_004 | 1.066 | 0.940 | now below 1 (within noise) |
| 7 | pop_005 | 1.022 | 0.879 | now below 1 |
| 7 | pop_068 | 1.004 | 0.943 | now below 1 (within noise) |
| 7 | pop_080 | 1.002 | 0.963 | now below 1 (within noise) |
| 7 | pop_085 | 1.048 | 0.997 | now below 1 (within noise) |
| 8 | pop_007 | 1.188 | 0.980 | now below 1 (within noise) |
| 8 | pop_028 | 1.022 | 0.918 | now below 1 |
| 8 | pop_061 | 1.063 | 0.905 | now below 1 |
| 8 | rand_t8_x5_m20_s0 | 1.007 | 0.876 | now below 1 |
| 8 | rand_t8_x5_m20_s1 | 1.095 | 0.953 | now below 1 (within noise) |
| 8 | rand_t8_x6_m18_s0 | 1.103 | 0.972 | now below 1 (within noise) |
| 8 | rand_t8_x6_m24_s0 | 1.135 | 0.977 | now below 1 (within noise) |
| 10 | masses5_N2 | 1.176 | 0.894 | now below 1 |
| 10 | rand_t10_x5_m20_s0 | 1.006 | 0.954 | now below 1 (within noise) |
| 10 | rand_t10_x6_m18_s0 | 1.118 | 0.886 | now below 1 |
| 10 | rand_t10_x6_m24_s0 | 1.142 | 0.948 | now below 1 (within noise) |
| 12 | masses6_N2 | 1.022 | 0.758 | now below 1 |

### Problems still above 1.07
18 problems have a ratio above 1.07 in (1) or (2) (previous: 38 in (1)). 14 are above 1.07 in (2). The winner is the best other of (1); the best complete-partition solver where it differs.

| params | problem | regions | mplcp ms | best other | ms | ratio (1) | best complete | ms | ratio (2) | previous ratio (1), (2) | A/A |
|---:|---|---:|---:|---|---:|---:|---|---:|---:|---|---:|
| 4 | pop_009 | 63 | 1.86 | parametric_daqp | 1.62 | 1.147 | same |  | 1.147 | 1.173, 1.171 | 0.999 |
| 4 | pop_014 | 19 | 0.47 | parametric_daqp | 0.40 | 1.187 | same |  | 1.187 | 1.242, 1.258 | 0.998 |
| 4 | pop_059 | 53 | 1.78 | parametric_daqp | 1.30 | 1.372 | same |  | 1.372 | 1.418, 1.417 | 0.991 |
| 6 | masses3_N2 | 169 | 17.84 | parametric_daqp | 15.91 | 1.121 | graph | 17.15 | 1.040 | 1.188, 1.102 | 0.997 |
| 7 | pop_021 | 679 | 83.77 | combinatorial_graph | 67.66 | 1.238 | same |  | 1.238 | 1.417, 1.417 | 0.997 |
| 7 | pop_054 | 20 | 1.42 | combinatorial_graph | 1.26 | 1.129 | same |  | 1.129 | 1.202, 1.203 | 1.001 |
| 7 | pop_065 | 1089 | 137.16 | combinatorial | 126.98 | 1.080 | same |  | 1.080 | 1.181, 1.181 | 1.004 |
| 7 | pop_073 | 23 | 1.97 | combinatorial_graph | 1.69 | 1.163 | same |  | 1.163 | 1.230, 1.228 | 0.998 |
| 7 | pop_086 | 3625 | 676.19 | combinatorial | 605.74 | 1.116 | same |  | 1.116 | 1.269, 1.269 | 0.999 |
| 8 | masses4_N2 | 327 | 77.92 | parametric_daqp | 61.46 | 1.268 | combinatorial | 76.00 | 1.025 | 1.559, 1.261 | 1.000 |
| 8 | masses4_N3 | 2954 | 1501.80 | parametric_daqp | 899.62 | 1.669 | combinatorial | 1319.21 | 1.138 | 1.999, 1.363 | 1.000 |
| 8 | masses4_N4 | 16343 | 15174.17 | parametric_daqp | 7880.98 | 1.925 | combinatorial | 12864.46 | 1.180 | 2.227, 1.364 | 0.997 |
| 8 | pop_010 | 36 | 5.95 | parametric_daqp | 5.08 | 1.171 | same |  | 1.171 | 1.257, 1.256 | 0.996 |
| 8 | pop_090 | 438 | 77.96 | combinatorial_graph | 70.91 | 1.099 | same |  | 1.099 | 1.191, 1.191 | 1.002 |
| 8 | pop_098 | 269 | 42.46 | combinatorial_graph | 39.39 | 1.078 | same |  | 1.078 | 1.191, 1.191 | 1.000 |
| 10 | masses5_N2 | 373 | 158.36 | parametric_daqp | 130.96 | 1.209 | combinatorial | 177.23 | 0.894 | 1.592, 1.176 | 1.001 |
| 10 | masses5_N3 | 5273 | 7125.45 | parametric_daqp | 3013.71 | 2.364 | combinatorial | 5718.89 | 1.246 | 2.828, 1.490 | 1.002 |
| 12 | masses6_N2 | 383 | 239.74 | parametric_daqp | 219.91 | 1.090 | combinatorial | 316.46 | 0.758 | 1.470, 1.022 | 1.003 |

11 of them are POP problems (0.5 to 680 ms: pop_009, pop_010, pop_014, pop_021, pop_054, pop_059, pop_065, pop_073, pop_086, pop_090, pop_098) and 7 are `masses` problems judged against `parametric_daqp`, whose reference is not valid under the rule
(against the complete-partition reference only masses4_N3, masses4_N4 and masses5_N3 stay above 1.07).

### Large problems (not re-run)
masses5_N4, masses4_N5 and the six large POP problems were not re-run (goal status 3: masses5_N4 189.2 s and masses4_N5 153.3 s against `graph` 152.9 s and 140.0 s). They need a one-solve-per-task measurement
of their own after the facet-pair change (the facet-pair merge gate measured masses5_N4 at 0.78 of its time at fraction 0.1).

### All problems
(1) is the ratio to the best other solver of any kind, (2) the ratio to the best other solver that returns complete partitions ("same" where the
reference is the one of (1)). "previous mplcp ms" is the goal status 3 time.

| params | problem | regions | mplcp ms | previous mplcp ms (05e7aee) | best other | ms | ratio (1) | best other, complete partitions | ms | ratio (2) | A/A |
|---:|---|---:|---:|---:|---|---:|---:|---|---:|---:|---:|
| 2 | di_N10 | 11 | 0.18 | 0.18 | geometric | 0.27 | 0.674 | same |  | 0.674 | 0.995 |
| 2 | di_N12 | 11 | 0.22 | 0.20 | geometric | 0.32 | 0.697 | same |  | 0.697 | 1.005 |
| 2 | di_N15 | 11 | 0.26 | 0.25 | geometric | 0.45 | 0.580 | same |  | 0.580 | 0.996 |
| 2 | di_N20 | 11 | 0.40 | 0.36 | parametric_daqp | 0.77 | 0.517 | same |  | 0.517 | 0.992 |
| 2 | di_N25 | 11 | 0.48 | 0.47 | parametric_daqp | 0.99 | 0.489 | same |  | 0.489 | 1.017 |
| 2 | di_N30 | 11 | 0.66 | 0.71 | parametric_daqp | 1.26 | 0.525 | same |  | 0.525 | 1.005 |
| 2 | di_N4 | 9 | 0.09 | 0.08 | geometric | 0.13 | 0.677 | same |  | 0.677 | 0.989 |
| 2 | di_N6 | 11 | 0.13 | 0.12 | geometric | 0.20 | 0.640 | same |  | 0.640 | 1.000 |
| 2 | di_N8 | 11 | 0.15 | 0.14 | parametric_daqp | 0.39 | 0.385 | same |  | 0.385 | 1.000 |
| 2 | di_doc_N3 | 7 | 0.07 | 0.08 | geometric | 0.11 | 0.682 | same |  | 0.682 | 0.987 |
| 2 | dinv_N4 | 9 | 0.08 | 0.08 | graph | 0.29 | 0.283 | same |  | 0.283 | 1.012 |
| 2 | dinv_N6 | 11 | 0.13 | 0.12 | parametric_daqp | 0.32 | 0.413 | same |  | 0.413 | 0.992 |
| 2 | dinv_N8 | 11 | 0.15 | 0.15 | geometric | 0.21 | 0.710 | same |  | 0.710 | 1.000 |
| 3 | sys3x2_N3 | 211 | 3.66 | 4.03 | geometric | 6.44 | 0.568 | same |  | 0.568 | 1.006 |
| 3 | sys3x2_N4 | 503 | 9.88 | 10.77 | geometric | 17.66 | 0.560 | same |  | 0.560 | 1.001 |
| 3 | sys3x2_N5 | 973 | 20.72 | 22.11 | geometric | 42.59 | 0.487 | same |  | 0.487 | 1.026 |
| 3 | sys3x2_N6 | 1503 | 46.08 | 34.16 | geometric | 80.03 | 0.576 | same |  | 0.576 | 0.908 |
| 3 | sys3x2_N7 | 2095 | 49.20 | 49.22 | geometric | 160.16 | 0.307 | same |  | 0.307 | 1.003 |
| 4 | masses2_N10 | 6381 | 397.11 | 352.75 | geometric | 1046.68 | 0.379 | same |  | 0.379 | 0.998 |
| 4 | masses2_N12 | 12779 | 1000.29 | 953.69 | geometric | 3684.09 | 0.272 | same |  | 0.272 | 0.964 |
| 4 | masses2_N4 | 307 | 12.47 | 12.62 | graph | 16.14 | 0.773 | same |  | 0.773 | 1.010 |
| 4 | masses2_N5 | 493 | 21.14 | 21.89 | graph | 37.56 | 0.563 | same |  | 0.563 | 1.000 |
| 4 | masses2_N6 | 901 | 42.05 | 42.13 | geometric | 77.78 | 0.541 | same |  | 0.541 | 0.998 |
| 4 | masses2_N7 | 1641 | 77.46 | 83.40 | geometric | 163.88 | 0.473 | same |  | 0.473 | 1.003 |
| 4 | masses2_N8 | 2837 | 138.95 | 148.75 | geometric | 322.84 | 0.430 | same |  | 0.430 | 0.993 |
| 4 | pop_009 | 63 | 1.86 | 1.90 | parametric_daqp | 1.62 | 1.147 | same |  | 1.147 | 0.999 |
| 4 | pop_014 | 19 | 0.47 | 0.50 | parametric_daqp | 0.40 | 1.187 | same |  | 1.187 | 0.998 |
| 4 | pop_019 | 6857 | 259.37 | 277.49 | graph | 4680.07 | 0.055 | same |  | 0.055 | 0.997 |
| 4 | pop_023 | 4729 | 158.88 | 169.17 | graph | 243.90 | 0.651 | same |  | 0.651 | 1.001 |
| 4 | pop_043 | 899 | 30.01 | 32.49 | graph | 42.39 | 0.708 | same |  | 0.708 | 1.000 |
| 4 | pop_048 | 46 | 3.02 | 3.36 | combinatorial | 7.76 | 0.389 | same |  | 0.389 | 1.000 |
| 4 | pop_059 | 53 | 1.78 | 1.84 | parametric_daqp | 1.30 | 1.372 | same |  | 1.372 | 0.991 |
| 4 | pop_077 | 3915 | 114.31 | 113.51 | graph | 171.66 | 0.666 | same |  | 0.666 | 0.995 |
| 5 | pop_001 | 3529 | 249.56 | 294.75 | parametric_daqp | 18112.51 | 0.014 | same |  | 0.014 | 0.996 |
| 5 | pop_008 | 21295 | 1346.14 | 1388.78 | graph | 1880.89 | 0.716 | same |  | 0.716 | 1.001 |
| 5 | pop_012 | 1047 | 58.54 | 60.73 | graph | 64.25 | 0.911 | same |  | 0.911 | 0.999 |
| 5 | pop_040 | 2007 | 124.81 | 133.24 | graph | 263.67 | 0.473 | same |  | 0.473 | 0.997 |
| 5 | pop_057 | 34 | 2.83 | 2.80 | graph | 163.96 | 0.017 | same |  | 0.017 | 1.001 |
| 5 | pop_062 | 31727 | 2041.89 | 2346.18 | parametric_daqp | 3984.22 | 0.512 | same |  | 0.512 | 1.000 |
| 5 | pop_070 | 703 | 47.75 | 50.98 | graph | 798.02 | 0.060 | same |  | 0.060 | 0.998 |
| 5 | pop_075 | 119 | 4.38 | 4.32 | graph | 5.17 | 0.847 | same |  | 0.847 | 1.002 |
| 5 | pop_083 | 13266 | 1026.39 | 1042.91 | parametric_daqp | 1110.59 | 0.924 | same |  | 0.924 | 0.999 |
| 5 | pop_088 | 62318 | 4344.44 | 4436.78 | parametric_daqp | 12281.69 | 0.354 | same |  | 0.354 | 0.999 |
| 5 | pop_096 | 258 | 10.70 | 11.04 | combinatorial_graph | 20.72 | 0.516 | same |  | 0.516 | 0.995 |
| 6 | masses3_N2 | 169 | 17.84 | 18.91 | parametric_daqp | 15.91 | 1.121 | graph | 17.15 | 1.040 | 0.997 |
| 6 | masses3_N3 | 955 | 154.94 | 158.31 | parametric_daqp | 144.98 | 1.069 | graph | 165.07 | 0.939 | 0.999 |
| 6 | masses3_N4 | 3643 | 911.14 | 882.92 | parametric_daqp | 906.70 | 1.005 | graph | 1014.57 | 0.898 | 1.000 |
| 6 | masses3_N5 | 10445 | 3587.89 | 3538.74 | graph | 4516.38 | 0.794 | same |  | 0.794 | 1.002 |
| 6 | masses3_N6 | 22152 | 10346.20 | 10955.93 | graph | 15739.07 | 0.657 | same |  | 0.657 | 1.003 |
| 6 | masses3_N7 | 38353 | 21117.51 | 26618.19 | graph | 54336.70 | 0.389 | same |  | 0.389 | 1.006 |
| 6 | pop_011 | 397 | 23.00 | 24.29 | graph | 25.62 | 0.898 | same |  | 0.898 | 1.002 |
| 6 | pop_017 | 4142 | 433.14 | 487.89 | parametric_daqp | 420.23 | 1.031 | same |  | 1.031 | 1.003 |
| 6 | pop_018 | 20800 | 2025.76 | 2168.14 | parametric_daqp | 2863.50 | 0.707 | same |  | 0.707 | 1.007 |
| 6 | pop_025 | 5441 | 636.58 | 678.13 | parametric_daqp | 674.21 | 0.944 | same |  | 0.944 | 0.996 |
| 6 | pop_046 | 24 | 0.67 | 0.71 | graph | 1.15 | 0.584 | same |  | 0.584 | 0.997 |
| 6 | pop_049 | 9341 | 1141.52 | 1373.22 | graph | 1207.84 | 0.945 | same |  | 0.945 | 0.999 |
| 6 | pop_053 | 2441 | 202.01 | 237.13 | graph | 213.54 | 0.946 | same |  | 0.946 | 0.993 |
| 6 | pop_081 | 4 | 0.08 | 0.07 | parametric_daqp | 0.08 | 0.963 | same |  | 0.963 | 1.000 |
| 6 | pop_084 | 665 | 35.73 | 38.50 | graph | 39.71 | 0.900 | same |  | 0.900 | 0.973 |
| 6 | rand_t6_x5_m20_s0 | 1774 | 142.19 | 161.71 | graph | 145.26 | 0.979 | same |  | 0.979 | 0.997 |
| 6 | rand_t6_x5_m20_s1 | 5063 | 457.31 | 485.47 | combinatorial_graph | 466.56 | 0.980 | same |  | 0.980 | 0.996 |
| 6 | rand_t6_x6_m24_s0 | 17134 | 1892.22 | 2085.19 | combinatorial_graph | 2039.18 | 0.928 | same |  | 0.928 | 0.994 |
| 7 | pop_004 | 247 | 20.31 | 23.04 | parametric_daqp | 21.62 | 0.940 | same |  | 0.940 | 0.999 |
| 7 | pop_005 | 10289 | 1837.10 | 2134.56 | graph | 2089.09 | 0.879 | same |  | 0.879 | 0.997 |
| 7 | pop_021 | 679 | 83.77 | 95.88 | combinatorial_graph | 67.66 | 1.238 | same |  | 1.238 | 0.997 |
| 7 | pop_030 | 286 | 17.76 | 18.61 | graph | 21.55 | 0.824 | same |  | 0.824 | 1.006 |
| 7 | pop_037 | 18615 | 2336.11 | 2910.70 | parametric_daqp | 2332.59 | 1.002 | same |  | 1.002 | 0.998 |
| 7 | pop_054 | 20 | 1.42 | 1.51 | combinatorial_graph | 1.26 | 1.129 | same |  | 1.129 | 1.001 |
| 7 | pop_056 | 107 | 6.79 | 7.75 | parametric_daqp | 6.74 | 1.007 | same |  | 1.007 | 1.000 |
| 7 | pop_065 | 1089 | 137.16 | 149.95 | combinatorial | 126.98 | 1.080 | same |  | 1.080 | 1.004 |
| 7 | pop_068 | 86 | 5.61 | 5.98 | parametric_daqp | 5.95 | 0.943 | same |  | 0.943 | 1.002 |
| 7 | pop_073 | 23 | 1.97 | 2.08 | combinatorial_graph | 1.69 | 1.163 | same |  | 1.163 | 0.998 |
| 7 | pop_080 | 273 | 22.23 | 23.14 | graph | 23.08 | 0.963 | same |  | 0.963 | 1.003 |
| 7 | pop_085 | 121 | 8.07 | 8.48 | parametric_daqp | 8.10 | 0.997 | same |  | 0.997 | 1.001 |
| 7 | pop_086 | 3625 | 676.19 | 768.41 | combinatorial | 605.74 | 1.116 | same |  | 1.116 | 0.999 |
| 7 | pop_091 | 145023 | 29525.87 | 30772.98 | parametric_daqp | 37170.18 | 0.794 | same |  | 0.794 | 0.997 |
| 7 | pop_097 | 20574 | 5079.20 | 5847.47 | parametric_daqp | 4805.23 | 1.057 | same |  | 1.057 | 0.998 |
| 8 | masses4_N2 | 327 | 77.92 | 95.83 | parametric_daqp | 61.46 | 1.268 | combinatorial | 76.00 | 1.025 | 1.000 |
| 8 | masses4_N3 | 2954 | 1501.80 | 1798.05 | parametric_daqp | 899.62 | 1.669 | combinatorial | 1319.21 | 1.138 | 1.000 |
| 8 | masses4_N4 | 16343 | 15174.17 | 17547.33 | parametric_daqp | 7880.98 | 1.925 | combinatorial | 12864.46 | 1.180 | 0.997 |
| 8 | pop_007 | 12235 | 2948.08 | 3572.54 | parametric_daqp | 3008.36 | 0.980 | same |  | 0.980 | 0.999 |
| 8 | pop_010 | 36 | 5.95 | 6.38 | parametric_daqp | 5.08 | 1.171 | same |  | 1.171 | 0.996 |
| 8 | pop_016 | 384 | 60.61 | 69.25 | combinatorial_graph | 56.91 | 1.065 | same |  | 1.065 | 0.998 |
| 8 | pop_027 | 1472 | 284.16 | 343.94 | combinatorial | 270.07 | 1.052 | same |  | 1.052 | 0.993 |
| 8 | pop_028 | 82118 | 22321.87 | 24848.23 | parametric_daqp | 24304.96 | 0.918 | same |  | 0.918 | 1.002 |
| 8 | pop_032 | 178950 | 45993.14 | 51960.82 | parametric_daqp | 54087.48 | 0.850 | same |  | 0.850 | 1.003 |
| 8 | pop_047 | 48144 | 11458.65 | 12191.86 | parametric_daqp | 15547.83 | 0.737 | same |  | 0.737 | 1.001 |
| 8 | pop_061 | 33587 | 5725.10 | 6727.61 | parametric_daqp | 6327.53 | 0.905 | same |  | 0.905 | 0.999 |
| 8 | pop_069 | 26 | 3.47 | 4.01 | combinatorial_graph | 3.25 | 1.069 | same |  | 1.069 | 0.999 |
| 8 | pop_076 | 15008 | 2326.97 | 2278.62 | combinatorial | 3082.83 | 0.755 | same |  | 0.755 | 1.016 |
| 8 | pop_090 | 438 | 77.96 | 84.43 | combinatorial_graph | 70.91 | 1.099 | same |  | 1.099 | 1.002 |
| 8 | pop_098 | 269 | 42.46 | 46.92 | combinatorial_graph | 39.39 | 1.078 | same |  | 1.078 | 1.000 |
| 8 | rand_t8_x5_m15_s0 | 1035 | 89.33 | 99.89 | parametric_daqp | 110.93 | 0.805 | same |  | 0.805 | 0.996 |
| 8 | rand_t8_x5_m20_s0 | 4111 | 490.79 | 564.08 | graph | 560.41 | 0.876 | same |  | 0.876 | 1.000 |
| 8 | rand_t8_x5_m20_s1 | 8737 | 1262.51 | 1451.43 | combinatorial_graph | 1325.43 | 0.953 | same |  | 0.953 | 0.999 |
| 8 | rand_t8_x6_m18_s0 | 9378 | 1134.56 | 1287.28 | combinatorial_graph | 1166.76 | 0.972 | same |  | 0.972 | 0.999 |
| 8 | rand_t8_x6_m24_s0 | 32476 | 5480.74 | 6370.45 | combinatorial_graph | 5611.01 | 0.977 | same |  | 0.977 | 0.998 |
| 10 | masses5_N2 | 373 | 158.36 | 208.44 | parametric_daqp | 130.96 | 1.209 | combinatorial | 177.23 | 0.894 | 1.001 |
| 10 | masses5_N3 | 5273 | 7125.45 | 8523.43 | parametric_daqp | 3013.71 | 2.364 | combinatorial | 5718.89 | 1.246 | 1.002 |
| 10 | rand_t10_x5_m15_s0 | 1859 | 267.86 | 315.88 | parametric_daqp | 347.22 | 0.771 | same |  | 0.771 | 1.000 |
| 10 | rand_t10_x5_m20_s0 | 6124 | 1288.42 | 1359.69 | parametric_daqp | 1351.06 | 0.954 | same |  | 0.954 | 1.003 |
| 10 | rand_t10_x5_m20_s1 | 14849 | 3199.94 | 3700.09 | combinatorial_graph | 3033.60 | 1.055 | same |  | 1.055 | 1.001 |
| 10 | rand_t10_x6_m18_s0 | 15312 | 2592.16 | 3267.92 | parametric_daqp | 2924.19 | 0.886 | same |  | 0.886 | 0.999 |
| 10 | rand_t10_x6_m24_s0 | 71221 | 17924.08 | 21587.42 | parametric_daqp | 18907.01 | 0.948 | same |  | 0.948 | 1.001 |
| 12 | masses6_N2 | 383 | 239.74 | 323.35 | parametric_daqp | 219.91 | 1.090 | combinatorial | 316.46 | 0.758 | 1.003 |
| 12 | rand_t12_x5_m15_s0 | 1012 | 175.27 | 221.62 | graph | 279.91 | 0.626 | same |  | 0.626 | 1.000 |
| 12 | rand_t12_x5_m20_s0 | 6143 | 1481.94 | 1914.76 | parametric_daqp | 2107.62 | 0.703 | same |  | 0.703 | 1.001 |
| 14 | masses7_N2 | 393 | 425.92 | 605.41 | parametric_daqp | 444.68 | 0.958 | combinatorial | 614.06 | 0.694 | 1.004 |
| 14 | rand_t14_x5_m15_s0 | 2470 | 603.74 | 799.26 | graph | 1190.82 | 0.507 | same |  | 0.507 | 0.997 |
| 16 | masses8_N2 | 399 | 558.96 | 866.72 | parametric_daqp | 729.54 | 0.766 | combinatorial | 996.60 | 0.561 | 1.004 |
| 16 | rand_t16_x5_m15_s0 | 1876 | 561.98 | 728.71 | graph | 1226.04 | 0.458 | same |  | 0.458 | 1.003 |

### 20 and 30 parameters
The six mpQPs of `highdim_20_30.md`, same method (3 alternations, `mplcp` against an `mplcp` copy; 1 solve above 5 s, 3 below), the other solvers' times being the stored medians of that file's stage 2 tasks. "mplcp ms old" is the median of all stored `mplcp` tasks of that file.
The complete-partition reference excludes any solver that returns fewer regions than the largest count among the others (`parametric_daqp` on the two masses problems and on rand_t20_x5_m20_s0, `combinatorial` on rand_t30_x5_m15_s0 where it had 5 sampled gaps); the best-complete column
therefore differs from `highdim_20_30.md` on three problems, where it takes `graph` by its raw median.

| problem | params | regions old, new | mplcp ms old (median of stored tasks) | new | new / old | best other (ms) | ratio (1) | best complete (ms) | ratio (2) | A/A |
|---|---:|---|---:|---:|---:|---|---:|---|---:|---:|
| masses10_N2 | 20 | 405, 405 | 2240 | 1704 | 0.761 | parametric_daqp (2402) | 0.709 | combinatorial (3591) | 0.474 | 0.996 |
| masses15_N2 | 30 | 411, 411 | 9585 | 7082 | 0.739 | parametric_daqp (12889) | 0.549 | graph (19167) | 0.369 | 0.996 |
| rand_t20_x5_m15_s0 | 20 | 2552, 2552 | 1356 | 1170 | 0.863 | combinatorial (2685) | 0.436 | combinatorial (2685) | 0.436 | 1.003 |
| rand_t20_x5_m20_s0 | 20 | 10563, 10563 | 7186 | 6193 | 0.862 | parametric_daqp (14311) | 0.433 | graph (14465) | 0.428 | 0.999 |
| rand_t30_x5_m15_s0 | 30 | 2464, 2464 | 2785 | 2378 | 0.854 | combinatorial (7805) | 0.305 | graph (8411) | 0.283 | 1.010 |
| rand_t30_x5_m20_s0 | 30 | 9670, 9670 | 12318 | 11386 | 0.924 | combinatorial_graph (37697) | 0.302 | combinatorial_graph (37697) | 0.302 | 1.004 |

`mplcp` is the fastest solver on all six, 0.30 to 0.71 of the best other (previous file: 0.32 to 0.92), and 0.74 to 0.92 of its own earlier time. The region counts are unchanged.
