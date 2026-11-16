# mplcp against the best other solver, third measurement (main 05e7aee)

Measurement only, no solver change. Same 111 problems as `mplcp_goal_status.md` and `mplcp_goal_status_2.md`, release profile, Negishi
(AMD EPYC 7763), serial, 1 CPU per task. Main 05e7aee adds, since the tree of goal status 2, the removal of duplicated constraints (dedupe), the box-LP chain from shared-facet vertices with its
gap certificate, the cold retry of thin regions, the refined gap-band multiplier rule, the rho test for undecided pivot measures (up to 1e-3 since r3), the
scale-free walk tests, builder v3 (retry with the active-set law, undecided sets kept unknown) and the vertex-clip work budget.

**What was re-run (user's instruction: `mplcp` only).** Array 45982584, 333 tasks, one 1-CPU task per (problem, alternation), 3 alternations,
`examples/alg_time` built from the sources of 05e7aee (job `st3_build`, binary `alg_time` md5 29673fba, cache key
`src-ddcfeff6768d-lock-049f3bfd-ex-st3A`). The method is that of `mplcp_goal_status_2.md`: a task runs `mplcp` and a second copy of `mplcp`
(the A/A pair) in a shuffled order, with the same repetition rule (one warm-up solve, then 1 timed solve above 5 s, 3 from 1 to 5 s, 7 from 4 ms
to 1 s, 51 and 301 below); the time of a problem is the median over its three tasks. The task list is the one of goal status 2
(`man_time.txt`, same repetition counts). 333 of 333 tasks completed. **The other solvers were not re-run:** their times are the medians of the
first measurement's timing array (45894359, `mplcp-build-speed/ab_out/p1`, three alternations), which are the numbers behind the "best other ms"
column of goal status 2 (checked: the minimum over the stored solvers equals goal status 2's reference on all 111 problems).

**Cross-run caveat.** As before, the ratio is new `mplcp` ms over a stored time from another run, on other nodes and loads, so each ratio carries
the cross-run noise; a ratio from 0.93 to 1.07 is marked "within noise" and is not a win or a loss. A/A of this run over the 111 problems: median
1.000, range 0.916 (pop_001) to 1.037 (sys3x2_N3). Nodes (26): a002 (6), a005 (12), a007 (3), a008 (5), a009 (10), a011 (12), a017 (10), a020 (28), a021 (16), a022 (11), a023 (43), a025 (12), a026 (7), a032 (8), a033 (30), a034 (21), a042 (2), a045 (11), a047 (22), a050 (16), a051 (14), a052 (5), a053 (5), a054 (18), a055 (2), a056 (4) tasks. Load average at task start and end:
median 68, range 29 to 117 (shared 128-core nodes).

Validity is not re-checked here: goal status 2 ran the sampled gap check on `mplcp` of 59b2afb; the later changes were gated by region-set
comparisons and the test suite (158/0/3 on 05e7aee), see `mplcp_r3.md`. **Region counts** changed on 13 problems, every one by more regions (the thin
regions recovered by the cold retry and builder v3; old to new): masses3_N5 10436 to 10445, masses3_N6 22143 to 22153, masses3_N7 38326 to 38352, rand_t6_x5_m20_s1 5062 to 5063, pop_091 145018 to 145023, masses4_N3 2947 to 2953, masses4_N4 16312 to 16342, pop_028 82116 to 82118, pop_076 15006 to 15008, rand_t8_x6_m24_s0 32475 to 32476, masses5_N3 5266 to 5273, rand_t10_x5_m20_s1 14848 to 14849, rand_t10_x6_m24_s0 71219 to 71221.

## Result

Comparison (1), `mplcp` against the best other solver of any kind, as in goal status 2: `mplcp` is at or below the best other on **61 of 111**
problems (previous: 42) and at or below 1.07 on 73 (previous: 47). Time of `mplcp` against goal status 2 (geometric mean of new ms over
old ms, all 111): 0.805; by parameter count: 2: 1.077, 3: 0.940, 4: 0.686, 5: 0.556, 6: 0.776, 7: 0.898, 8: 0.855, 10: 0.874, 12: 0.741, 14: 0.731, 16: 0.661.

| params | problems | mplcp / best, geometric mean | worst problem (ratio, winner) | not fastest (ratio above 1) | of those, ratio above 1.07 | previous (59b2afb): geometric mean, not fastest |
|---:|---:|---:|---|---:|---:|---|
| 2 | 13 | 0.525 | dinv_N8 (0.71, geometric) | 0 | 0 | 0.488, 0 |
| 3 | 5 | 0.482 | sys3x2_N3 (0.62, geometric) | 0 | 0 | 0.513, 0 |
| 4 | 15 | 0.539 | pop_059 (1.42, parametric_daqp) | 3 | 3 | 0.785, 4 |
| 5 | 11 | 0.270 | pop_012 (0.95, graph) | 0 | 0 | 0.486, 3 |
| 6 | 18 | 0.923 | masses3_N2 (1.19, parametric_daqp) | 9 | 6 | 1.190, 15 |
| 7 | 15 | 1.105 | pop_021 (1.42, combinatorial_graph) | 13 | 8 | 1.230, 14 |
| 8 | 20 | 1.165 | masses4_N4 (2.23, parametric_daqp) | 16 | 13 | 1.363, 19 |
| 10 | 7 | 1.304 | masses5_N3 (2.83, parametric_daqp) | 6 | 5 | 1.493, 7 |
| 12 | 3 | 1.019 | masses6_N2 (1.47, parametric_daqp) | 1 | 1 | 1.374, 3 |
| 14 | 2 | 0.956 | masses7_N2 (1.36, parametric_daqp) | 1 | 1 | 1.308, 2 |
| 16 | 2 | 0.840 | masses8_N2 (1.19, parametric_daqp) | 1 | 1 | 1.271, 2 |
| all | 111 | 0.756 | masses5_N3 (2.83, parametric_daqp) | 50 | 38 | 0.938, 69 |

Comparison (2), `mplcp` against the best other solver that returns complete partitions: **64 of 111** at or below 1 (previous, with the same
reference: 43), 77 at or below 1.07.

**Rule.** `parametric_daqp` misses 23% to 31% of the genuine thin regions on the `masses` problems (measured on masses5_N3, masses4_N3 and masses4_N4),
so its time is not a valid reference there. On every problem whose name starts with `masses` (21 of the 111), the reference is the fastest of the
other solvers' stored timed medians with `parametric_daqp` left out; on all other problems nothing changes (the rule is limited to the `masses` problems as instructed; `parametric_daqp` also returns fewer regions on some degenerate POP problems, e.g. 317,175
against 321,026 on pop_002, which this measurement does not correct for). The rule changes the reference on **11** problems, the ones where
`parametric_daqp` was the best other; on the remaining 10 `masses` problems the winner was not `parametric_daqp`. The first measurement timed, besides the
best solver, only the solvers within 1.5x of it; for `masses4_N4` and `masses5_N3` no other solver was within 1.5x of `parametric_daqp`, so the stored
reference is the cold screening time (a single solve, arrays 45892068 and 45893417) of the fastest valid non-daqp solver (`combinatorial`). A cold single
solve is not the same measurement as a timed median and is probably a few percent high, which favours `mplcp`; the two ratios are 1.36 and 1.49, so the
conclusion does not depend on it.

| params | problems | mplcp / best, geometric mean | worst problem (ratio, winner) | not fastest (ratio above 1) | of those, ratio above 1.07 | previous (59b2afb): geometric mean, not fastest |
|---:|---:|---:|---|---:|---:|---|
| 2 | 13 | 0.524 | di_doc_N3 (0.71, geometric) | 0 | 0 | 0.487, 0 |
| 3 | 5 | 0.482 | sys3x2_N3 (0.63, geometric) | 0 | 0 | 0.513, 0 |
| 4 | 15 | 0.539 | pop_059 (1.42, parametric_daqp) | 3 | 3 | 0.786, 4 |
| 5 | 11 | 0.270 | pop_012 (0.95, graph) | 0 | 0 | 0.486, 3 |
| 6 | 18 | 0.906 | pop_017 (1.16, parametric_daqp) | 8 | 5 | 1.168, 14 |
| 7 | 15 | 1.105 | pop_021 (1.42, combinatorial_graph) | 13 | 8 | 1.230, 14 |
| 8 | 20 | 1.103 | masses4_N4 (1.36, combinatorial) | 16 | 13 | 1.291, 19 |
| 10 | 7 | 1.140 | masses5_N3 (1.49, combinatorial) | 6 | 5 | 1.305, 7 |
| 12 | 3 | 0.902 | masses6_N2 (1.02, combinatorial) | 1 | 0 | 1.217, 3 |
| 14 | 2 | 0.813 | masses7_N2 (0.99, combinatorial) | 0 | 0 | 1.113, 2 |
| 16 | 2 | 0.719 | masses8_N2 (0.87, combinatorial) | 0 | 0 | 1.088, 2 |
| all | 111 | 0.733 | masses5_N3 (1.49, combinatorial) | 47 | 34 | 0.910, 68 |

(The "previous" column of this table is the goal status 2 `mplcp` time over the same new reference.)

### Problems whose reference changes under the rule
| params | problem | regions | mplcp ms | best other (rule 1) | best other (rule 2) | ratio, rule 1 | ratio, rule 2 |
|---:|---|---:|---:|---|---|---:|---:|
| 6 | masses3_N2 | 169 | 18.91 | parametric_daqp 15.91 | graph 17.15 | 1.188 | 1.102 |
| 6 | masses3_N3 | 955 | 158.31 | parametric_daqp 144.98 | graph 165.07 | 1.092 | 0.959 |
| 6 | masses3_N4 | 3643 | 882.92 | parametric_daqp 906.70 | graph 1014.57 | 0.974 | 0.870 |
| 8 | masses4_N2 | 327 | 95.83 | parametric_daqp 61.46 | combinatorial 76.00 | 1.559 | 1.261 |
| 8 | masses4_N3 | 2953 | 1798.05 | parametric_daqp 899.62 | combinatorial 1319.21 | 1.999 | 1.363 |
| 8 | masses4_N4 | 16342 | 17547.33 | parametric_daqp 7880.98 | combinatorial 12864.46, cold screening time | 2.227 | 1.364 |
| 10 | masses5_N2 | 373 | 208.44 | parametric_daqp 130.96 | combinatorial 177.23 | 1.592 | 1.176 |
| 10 | masses5_N3 | 5273 | 8523.43 | parametric_daqp 3013.71 | combinatorial 5718.89, cold screening time | 2.828 | 1.490 |
| 12 | masses6_N2 | 383 | 323.35 | parametric_daqp 219.91 | combinatorial 316.46 | 1.470 | 1.022 |
| 14 | masses7_N2 | 393 | 605.41 | parametric_daqp 444.68 | combinatorial 614.06 | 1.361 | 0.986 |
| 16 | masses8_N2 | 399 | 866.72 | parametric_daqp 729.54 | combinatorial 996.60 | 1.188 | 0.870 |

Without `parametric_daqp`, `mplcp` is 1.02 to 1.49 times the best complete solver on seven of these eleven problems (largest: masses5_N3 1.49, masses4_N4 1.36,
masses4_N3 1.36), and at or below 1 on masses3_N3, masses3_N4, masses7_N2 and masses8_N2 (0.96, 0.87, 0.99, 0.87).

### Problems whose side of 1 changed since goal status 2
Comparison (1), against the same stored best other:

| params | problem | previous | now | direction |
|---:|---|---:|---:|---|
| 4 | pop_048 | 3.740 | 0.433 | now below 1 |
| 5 | pop_012 | 1.031 | 0.945 | now below 1 (within noise) |
| 5 | pop_083 | 1.066 | 0.939 | now below 1 (within noise) |
| 5 | pop_096 | 1.820 | 0.533 | now below 1 |
| 6 | masses3_N4 | 1.044 | 0.974 | now below 1 (within noise) |
| 6 | masses3_N5 | 1.068 | 0.784 | now below 1 |
| 6 | pop_011 | 1.281 | 0.948 | now below 1 (within noise) |
| 6 | pop_046 | 1.794 | 0.620 | now below 1 |
| 6 | pop_081 | 2.000 | 0.938 | now below 1 (within noise) |
| 6 | pop_084 | 1.205 | 0.969 | now below 1 (within noise) |
| 7 | pop_030 | 1.115 | 0.863 | now below 1 |
| 8 | pop_032 | 1.105 | 0.961 | now below 1 (within noise) |
| 8 | pop_076 | 1.339 | 0.739 | now below 1 |
| 8 | rand_t8_x5_m15_s0 | 1.279 | 0.900 | now below 1 |
| 10 | rand_t10_x5_m15_s0 | 1.203 | 0.910 | now below 1 |
| 12 | rand_t12_x5_m15_s0 | 1.157 | 0.792 | now below 1 |
| 12 | rand_t12_x5_m20_s0 | 1.486 | 0.908 | now below 1 |
| 14 | rand_t14_x5_m15_s0 | 1.113 | 0.671 | now below 1 |
| 16 | rand_t16_x5_m15_s0 | 1.144 | 0.594 | now below 1 |

No problem went from below 1 to above 1. 19 problems are now below 1; 12 of them clearly (ratio below 0.93).

Comparison (2), against the same new reference (goal status 2 `mplcp` time over it for "previous"). Three entries are added to the list of (1) (masses3_N3, masses7_N2,
masses8_N2: the complete-partition reference is slower than `parametric_daqp`) and one is dropped (masses3_N4, already below 1 before against that reference):

| params | problem | previous | now | direction |
|---:|---|---:|---:|---|
| 4 | pop_048 | 3.741 | 0.433 | now below 1 |
| 5 | pop_012 | 1.031 | 0.945 | now below 1 (within noise) |
| 5 | pop_083 | 1.066 | 0.939 | now below 1 (within noise) |
| 5 | pop_096 | 1.820 | 0.533 | now below 1 |
| 6 | masses3_N3 | 1.069 | 0.959 | now below 1 (within noise) |
| 6 | masses3_N5 | 1.068 | 0.784 | now below 1 |
| 6 | pop_011 | 1.281 | 0.948 | now below 1 (within noise) |
| 6 | pop_046 | 1.796 | 0.622 | now below 1 |
| 6 | pop_081 | 1.951 | 0.915 | now below 1 |
| 6 | pop_084 | 1.205 | 0.969 | now below 1 (within noise) |
| 7 | pop_030 | 1.115 | 0.863 | now below 1 |
| 8 | pop_032 | 1.105 | 0.961 | now below 1 (within noise) |
| 8 | pop_076 | 1.339 | 0.739 | now below 1 |
| 8 | rand_t8_x5_m15_s0 | 1.279 | 0.900 | now below 1 |
| 10 | rand_t10_x5_m15_s0 | 1.203 | 0.910 | now below 1 |
| 12 | rand_t12_x5_m15_s0 | 1.157 | 0.792 | now below 1 |
| 12 | rand_t12_x5_m20_s0 | 1.486 | 0.908 | now below 1 |
| 14 | masses7_N2 | 1.113 | 0.986 | now below 1 (within noise) |
| 14 | rand_t14_x5_m15_s0 | 1.113 | 0.671 | now below 1 |
| 16 | masses8_N2 | 1.034 | 0.870 | now below 1 |
| 16 | rand_t16_x5_m15_s0 | 1.144 | 0.594 | now below 1 |

### Large problems (one cold solve each)
Three runs each of the plain release build (`examples/profile_split`, 3 runs, median; `mplcp_profile_05e7aee.md`), on a shared node.

| problem | mplcp s (median of 3) | graph s (stored) | mplcp / graph | goal status 2: mplcp s, ratio |
|---|---:|---:|---:|---|
| masses5_N4 | 189.2 | 152.9 | 1.237 | 456.4, 2.98 |
| masses4_N5 | 153.3 | 140.0 | 1.095 | 425.2, 3.04 |

`graph` is a complete-partition solver, so comparisons (1) and (2) coincide here. `mplcp` is now 2.4x and 2.8x faster than in goal status 2 on these two
(goal status 2 measured them as a solve followed by the sampled check, with a different build), and 1.24x and 1.10x the time of `graph`. The six large POP
problems were not re-run.

### All problems
(1) is the ratio to the best other solver of any kind, (2) the ratio to the best other solver that returns complete partitions ("same" where the
reference is the one of (1)). "previous mplcp ms" is the goal status 2 time.

| params | problem | regions | mplcp ms | previous mplcp ms | best other | ms | ratio (1) | best other, complete partitions | ms | ratio (2) | A/A |
|---:|---|---:|---:|---:|---|---:|---:|---|---:|---:|---:|
| 2 | di_N10 | 11 | 0.18 | 0.15 | geometric | 0.27 | 0.656 | same |  | 0.648 | 1.000 |
| 2 | di_N12 | 11 | 0.20 | 0.17 | geometric | 0.32 | 0.631 | same |  | 0.627 | 1.010 |
| 2 | di_N15 | 11 | 0.25 | 0.22 | geometric | 0.45 | 0.558 | same |  | 0.554 | 1.000 |
| 2 | di_N20 | 11 | 0.36 | 0.46 | parametric_daqp | 0.77 | 0.468 | same |  | 0.466 | 1.003 |
| 2 | di_N25 | 11 | 0.47 | 0.62 | parametric_daqp | 0.99 | 0.479 | same |  | 0.480 | 0.980 |
| 2 | di_N30 | 11 | 0.71 | 0.65 | parametric_daqp | 1.26 | 0.564 | same |  | 0.562 | 1.001 |
| 2 | di_N4 | 9 | 0.08 | 0.08 | geometric | 0.13 | 0.646 | same |  | 0.651 | 1.000 |
| 2 | di_N6 | 11 | 0.12 | 0.11 | geometric | 0.20 | 0.615 | same |  | 0.612 | 1.000 |
| 2 | di_N8 | 11 | 0.14 | 0.13 | parametric_daqp | 0.39 | 0.372 | same |  | 0.376 | 1.014 |
| 2 | di_doc_N3 | 7 | 0.08 | 0.06 | geometric | 0.11 | 0.700 | same |  | 0.706 | 0.987 |
| 2 | dinv_N4 | 9 | 0.08 | 0.07 | graph | 0.29 | 0.279 | same |  | 0.276 | 1.012 |
| 2 | dinv_N6 | 11 | 0.12 | 0.11 | parametric_daqp | 0.32 | 0.384 | same |  | 0.389 | 1.000 |
| 2 | dinv_N8 | 11 | 0.15 | 0.13 | geometric | 0.21 | 0.714 | same |  | 0.698 | 0.993 |
| 3 | sys3x2_N3 | 211 | 4.03 | 3.92 | geometric | 6.44 | 0.625 | same |  | 0.625 | 1.037 |
| 3 | sys3x2_N4 | 503 | 10.77 | 10.84 | geometric | 17.66 | 0.610 | same |  | 0.610 | 1.003 |
| 3 | sys3x2_N5 | 973 | 22.11 | 22.94 | geometric | 42.59 | 0.519 | same |  | 0.519 | 1.004 |
| 3 | sys3x2_N6 | 1503 | 34.16 | 38.80 | geometric | 80.03 | 0.427 | same |  | 0.427 | 1.006 |
| 3 | sys3x2_N7 | 2095 | 49.22 | 58.12 | geometric | 160.16 | 0.307 | same |  | 0.307 | 1.019 |
| 4 | masses2_N10 | 6381 | 352.75 | 397.77 | geometric | 1046.68 | 0.337 | same |  | 0.337 | 0.991 |
| 4 | masses2_N12 | 12779 | 953.69 | 1018.87 | geometric | 3684.09 | 0.259 | same |  | 0.259 | 0.987 |
| 4 | masses2_N4 | 307 | 12.62 | 13.42 | graph | 16.14 | 0.782 | same |  | 0.781 | 1.002 |
| 4 | masses2_N5 | 493 | 21.89 | 23.62 | graph | 37.56 | 0.583 | same |  | 0.583 | 1.036 |
| 4 | masses2_N6 | 901 | 42.13 | 47.73 | geometric | 77.78 | 0.542 | same |  | 0.542 | 1.001 |
| 4 | masses2_N7 | 1641 | 83.40 | 93.78 | geometric | 163.88 | 0.509 | same |  | 0.509 | 1.005 |
| 4 | masses2_N8 | 2837 | 148.75 | 162.67 | geometric | 322.84 | 0.461 | same |  | 0.461 | 0.998 |
| 4 | pop_009 | 63 | 1.90 | 2.23 | parametric_daqp | 1.62 | 1.173 | same |  | 1.171 | 0.993 |
| 4 | pop_014 | 19 | 0.50 | 0.55 | parametric_daqp | 0.40 | 1.242 | same |  | 1.258 | 1.000 |
| 4 | pop_019 | 6857 | 277.49 | 2369.80 | graph | 4680.07 | 0.059 | same |  | 0.059 | 0.995 |
| 4 | pop_023 | 4729 | 169.17 | 186.67 | graph | 243.90 | 0.694 | same |  | 0.694 | 1.002 |
| 4 | pop_043 | 899 | 32.49 | 38.36 | graph | 42.39 | 0.766 | same |  | 0.766 | 1.001 |
| 4 | pop_048 | 46 | 3.36 | 29.02 | combinatorial | 7.76 | 0.433 | same |  | 0.433 | 1.003 |
| 4 | pop_059 | 53 | 1.84 | 1.84 | parametric_daqp | 1.30 | 1.418 | same |  | 1.417 | 0.997 |
| 4 | pop_077 | 3915 | 113.51 | 134.29 | graph | 171.66 | 0.661 | same |  | 0.661 | 0.998 |
| 5 | pop_001 | 3529 | 294.75 | 16727.40 | parametric_daqp | 18112.51 | 0.016 | same |  | 0.016 | 0.916 |
| 5 | pop_008 | 21295 | 1388.78 | 1604.37 | graph | 1880.89 | 0.738 | same |  | 0.738 | 0.999 |
| 5 | pop_012 | 1047 | 60.73 | 66.24 | graph | 64.25 | 0.945 | same |  | 0.945 | 1.003 |
| 5 | pop_040 | 2007 | 133.24 | 164.98 | graph | 263.67 | 0.505 | same |  | 0.505 | 0.993 |
| 5 | pop_057 | 34 | 2.80 | 2.98 | graph | 163.96 | 0.017 | same |  | 0.017 | 1.002 |
| 5 | pop_062 | 31727 | 2346.18 | 3024.86 | parametric_daqp | 3984.22 | 0.589 | same |  | 0.589 | 0.959 |
| 5 | pop_070 | 703 | 50.98 | 55.09 | graph | 798.02 | 0.064 | same |  | 0.064 | 1.007 |
| 5 | pop_075 | 119 | 4.32 | 4.74 | graph | 5.17 | 0.836 | same |  | 0.836 | 0.999 |
| 5 | pop_083 | 13266 | 1042.91 | 1183.75 | parametric_daqp | 1110.59 | 0.939 | same |  | 0.939 | 1.004 |
| 5 | pop_088 | 62318 | 4436.78 | 5100.71 | parametric_daqp | 12281.69 | 0.361 | same |  | 0.361 | 1.001 |
| 5 | pop_096 | 258 | 11.04 | 37.71 | combinatorial_graph | 20.72 | 0.533 | same |  | 0.533 | 1.003 |
| 6 | masses3_N2 | 169 | 18.91 | 20.96 | parametric_daqp | 15.91 | 1.188 | graph | 17.15 | 1.102 | 1.005 |
| 6 | masses3_N3 | 955 | 158.31 | 176.54 | parametric_daqp | 144.98 | 1.092 | graph | 165.07 | 0.959 | 1.000 |
| 6 | masses3_N4 | 3643 | 882.92 | 947.00 | parametric_daqp | 906.70 | 0.974 | graph | 1014.57 | 0.870 | 1.004 |
| 6 | masses3_N5 | 10445 | 3538.74 | 4825.43 | graph | 4516.38 | 0.784 | same |  | 0.784 | 1.002 |
| 6 | masses3_N6 | 22153 | 10955.93 | 15553.84 | graph | 15739.07 | 0.696 | same |  | 0.696 | 1.003 |
| 6 | masses3_N7 | 38352 | 26618.19 | 38741.51 | graph | 54336.70 | 0.490 | same |  | 0.490 | 0.995 |
| 6 | pop_011 | 397 | 24.29 | 32.83 | graph | 25.62 | 0.948 | same |  | 0.948 | 1.001 |
| 6 | pop_017 | 4142 | 487.89 | 532.70 | parametric_daqp | 420.23 | 1.161 | same |  | 1.161 | 0.995 |
| 6 | pop_018 | 20800 | 2168.14 | 2595.48 | parametric_daqp | 2863.50 | 0.757 | same |  | 0.757 | 1.000 |
| 6 | pop_025 | 5441 | 678.13 | 754.52 | parametric_daqp | 674.21 | 1.006 | same |  | 1.006 | 1.000 |
| 6 | pop_046 | 24 | 0.71 | 2.06 | graph | 1.15 | 0.620 | same |  | 0.622 | 1.001 |
| 6 | pop_049 | 9341 | 1373.22 | 1341.76 | graph | 1207.84 | 1.137 | same |  | 1.137 | 0.956 |
| 6 | pop_053 | 2441 | 237.13 | 261.90 | graph | 213.54 | 1.110 | same |  | 1.111 | 1.024 |
| 6 | pop_081 | 4 | 0.07 | 0.16 | parametric_daqp | 0.08 | 0.938 | same |  | 0.915 | 1.013 |
| 6 | pop_084 | 665 | 38.50 | 47.84 | graph | 39.71 | 0.969 | same |  | 0.969 | 1.002 |
| 6 | rand_t6_x5_m20_s0 | 1774 | 161.71 | 171.77 | graph | 145.26 | 1.113 | same |  | 1.113 | 0.994 |
| 6 | rand_t6_x5_m20_s1 | 5063 | 485.47 | 555.12 | combinatorial_graph | 466.56 | 1.041 | same |  | 1.041 | 1.010 |
| 6 | rand_t6_x6_m24_s0 | 17134 | 2085.19 | 2716.56 | combinatorial_graph | 2039.18 | 1.023 | same |  | 1.023 | 1.002 |
| 7 | pop_004 | 247 | 23.04 | 23.08 | parametric_daqp | 21.62 | 1.066 | same |  | 1.066 | 0.992 |
| 7 | pop_005 | 10289 | 2134.56 | 2348.97 | graph | 2089.09 | 1.022 | same |  | 1.022 | 0.998 |
| 7 | pop_021 | 679 | 95.88 | 113.54 | combinatorial_graph | 67.66 | 1.417 | same |  | 1.417 | 0.999 |
| 7 | pop_030 | 286 | 18.61 | 24.02 | graph | 21.55 | 0.863 | same |  | 0.863 | 0.995 |
| 7 | pop_037 | 18615 | 2910.70 | 3256.20 | parametric_daqp | 2332.59 | 1.248 | same |  | 1.248 | 0.985 |
| 7 | pop_054 | 20 | 1.51 | 1.67 | combinatorial_graph | 1.26 | 1.202 | same |  | 1.203 | 1.006 |
| 7 | pop_056 | 107 | 7.75 | 7.93 | parametric_daqp | 6.74 | 1.150 | same |  | 1.150 | 1.003 |
| 7 | pop_065 | 1089 | 149.95 | 157.21 | combinatorial | 126.98 | 1.181 | same |  | 1.181 | 1.006 |
| 7 | pop_068 | 86 | 5.98 | 7.02 | parametric_daqp | 5.95 | 1.004 | same |  | 1.004 | 1.010 |
| 7 | pop_073 | 23 | 2.08 | 2.24 | combinatorial_graph | 1.69 | 1.230 | same |  | 1.228 | 0.992 |
| 7 | pop_080 | 273 | 23.14 | 26.61 | graph | 23.08 | 1.002 | same |  | 1.002 | 1.019 |
| 7 | pop_085 | 121 | 8.48 | 9.47 | parametric_daqp | 8.10 | 1.047 | same |  | 1.048 | 1.000 |
| 7 | pop_086 | 3625 | 768.41 | 924.69 | combinatorial | 605.74 | 1.269 | same |  | 1.269 | 1.006 |
| 7 | pop_091 | 145023 | 30772.98 | 35372.79 | parametric_daqp | 37170.18 | 0.828 | same |  | 0.828 | 0.999 |
| 7 | pop_097 | 20574 | 5847.47 | 5810.53 | parametric_daqp | 4805.23 | 1.217 | same |  | 1.217 | 0.982 |
| 8 | masses4_N2 | 327 | 95.83 | 91.01 | parametric_daqp | 61.46 | 1.559 | combinatorial | 76.00 | 1.261 | 0.994 |
| 8 | masses4_N3 | 2953 | 1798.05 | 2030.91 | parametric_daqp | 899.62 | 1.999 | combinatorial | 1319.21 | 1.363 | 1.003 |
| 8 | masses4_N4 | 16342 | 17547.33 | 20977.98 | parametric_daqp | 7880.98 | 2.227 | combinatorial | 12864.46 | 1.364 | 0.955 |
| 8 | pop_007 | 12235 | 3572.54 | 4588.63 | parametric_daqp | 3008.36 | 1.188 | same |  | 1.188 | 1.001 |
| 8 | pop_010 | 36 | 6.38 | 8.35 | parametric_daqp | 5.08 | 1.257 | same |  | 1.256 | 0.993 |
| 8 | pop_016 | 384 | 69.25 | 74.84 | combinatorial_graph | 56.91 | 1.217 | same |  | 1.217 | 0.989 |
| 8 | pop_027 | 1472 | 343.94 | 319.31 | combinatorial | 270.07 | 1.274 | same |  | 1.273 | 1.001 |
| 8 | pop_028 | 82118 | 24848.23 | 27348.03 | parametric_daqp | 24304.96 | 1.022 | same |  | 1.022 | 1.002 |
| 8 | pop_032 | 178950 | 51960.82 | 59768.41 | parametric_daqp | 54087.48 | 0.961 | same |  | 0.961 | 1.002 |
| 8 | pop_047 | 48144 | 12191.86 | 13308.43 | parametric_daqp | 15547.83 | 0.784 | same |  | 0.784 | 0.998 |
| 8 | pop_061 | 33587 | 6727.61 | 7849.09 | parametric_daqp | 6327.53 | 1.063 | same |  | 1.063 | 0.999 |
| 8 | pop_069 | 26 | 4.01 | 4.16 | combinatorial_graph | 3.25 | 1.233 | same |  | 1.232 | 0.994 |
| 8 | pop_076 | 15008 | 2278.62 | 4128.07 | combinatorial | 3082.83 | 0.739 | same |  | 0.739 | 0.999 |
| 8 | pop_090 | 438 | 84.43 | 92.47 | combinatorial_graph | 70.91 | 1.191 | same |  | 1.191 | 1.001 |
| 8 | pop_098 | 269 | 46.92 | 50.94 | combinatorial_graph | 39.39 | 1.191 | same |  | 1.191 | 0.995 |
| 8 | rand_t8_x5_m15_s0 | 1035 | 99.89 | 141.91 | parametric_daqp | 110.93 | 0.900 | same |  | 0.900 | 1.004 |
| 8 | rand_t8_x5_m20_s0 | 4111 | 564.08 | 672.25 | graph | 560.41 | 1.007 | same |  | 1.007 | 0.997 |
| 8 | rand_t8_x5_m20_s1 | 8737 | 1451.43 | 1781.69 | combinatorial_graph | 1325.43 | 1.095 | same |  | 1.095 | 1.001 |
| 8 | rand_t8_x6_m18_s0 | 9378 | 1287.28 | 1561.09 | combinatorial_graph | 1166.76 | 1.103 | same |  | 1.103 | 0.999 |
| 8 | rand_t8_x6_m24_s0 | 32476 | 6370.45 | 7495.34 | combinatorial_graph | 5611.01 | 1.135 | same |  | 1.135 | 0.998 |
| 10 | masses5_N2 | 373 | 208.44 | 205.54 | parametric_daqp | 130.96 | 1.592 | combinatorial | 177.23 | 1.176 | 0.998 |
| 10 | masses5_N3 | 5273 | 8523.43 | 9670.21 | parametric_daqp | 3013.71 | 2.828 | combinatorial | 5718.89 | 1.490 | 1.006 |
| 10 | rand_t10_x5_m15_s0 | 1859 | 315.88 | 417.82 | parametric_daqp | 347.22 | 0.910 | same |  | 0.910 | 1.000 |
| 10 | rand_t10_x5_m20_s0 | 6124 | 1359.69 | 1682.99 | parametric_daqp | 1351.06 | 1.006 | same |  | 1.006 | 1.000 |
| 10 | rand_t10_x5_m20_s1 | 14849 | 3700.09 | 4296.25 | combinatorial_graph | 3033.60 | 1.220 | same |  | 1.220 | 1.001 |
| 10 | rand_t10_x6_m18_s0 | 15312 | 3267.92 | 3605.70 | parametric_daqp | 2924.19 | 1.118 | same |  | 1.118 | 1.004 |
| 10 | rand_t10_x6_m24_s0 | 71221 | 21587.42 | 23699.77 | parametric_daqp | 18907.01 | 1.142 | same |  | 1.142 | 0.939 |
| 12 | masses6_N2 | 383 | 323.35 | 332.01 | parametric_daqp | 219.91 | 1.470 | combinatorial | 316.46 | 1.022 | 0.994 |
| 12 | rand_t12_x5_m15_s0 | 1012 | 221.62 | 323.98 | graph | 279.91 | 0.792 | same |  | 0.792 | 0.990 |
| 12 | rand_t12_x5_m20_s0 | 6143 | 1914.76 | 3131.47 | parametric_daqp | 2107.62 | 0.908 | same |  | 0.908 | 0.990 |
| 14 | masses7_N2 | 393 | 605.41 | 683.28 | parametric_daqp | 444.68 | 1.361 | combinatorial | 614.06 | 0.986 | 0.970 |
| 14 | rand_t14_x5_m15_s0 | 2470 | 799.26 | 1325.68 | graph | 1190.82 | 0.671 | same |  | 0.671 | 0.999 |
| 16 | masses8_N2 | 399 | 866.72 | 1030.88 | parametric_daqp | 729.54 | 1.188 | combinatorial | 996.60 | 0.870 | 0.989 |
| 16 | rand_t16_x5_m15_s0 | 1876 | 728.71 | 1403.06 | graph | 1226.04 | 0.594 | same |  | 0.594 | 1.004 |
