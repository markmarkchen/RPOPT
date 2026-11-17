# mplcp against the best other solver, fifth measurement (main 13aff10)

Measurement only, no solver change. Question: where does `mplcp` still lose to the best other exact solver after lemke-regress, box-loops, search-cut, lp-stall and tol-params, and which phase holds the gap. This is not a full re-standing: only the problems that were above 0.90 in goal status 4 are re-timed.

## Method

- **Target set:** the 46 of the 111 problems whose ratio (2) (`mplcp` over the best solver that returns complete partitions, `parametric_daqp` left out on `masses`) was above 0.90 in `mplcp_goal_status_4.md`. The 65 others keep their goal-status-4 ratios, labelled as such below. The large problems (masses5_N4, masses4_N5, pop_002, 024, 033, 036, 051, 095) and the six 20 and 30 parameter problems are not part of the 111 and were not re-run.
- **Binaries:** `examples/alg_time` (release, fat LTO) and `examples/lp_census` (gate profile, `--features lp_census`) built once from 13aff10 (job `rp_build` 46075216, singleton, node-local `/tmp/$USER-gs5-$SLURM_JOB_ID`, `timeout 20m cargo`, 3 min 35 s). Cache key `src-863daed57c36-lock-049f3bfd-ex-2ef493be` in `~/rpopt/bincache` (`release/alg_time` md5 e2010627, `gate/lp_census` md5 17349225); the cache had no entry for this tree. Scripts and manifests: `~/rpopt/gs5` on Negishi, `bench/goal_status_5.py`, `bench/gs5_profile.py`.
- **Competitors:** the goal-status-4 winner, every other solver whose stored time was within 10% of it, plus `parametric_daqp` on the `masses` problems (so comparison (1) is also paired), all re-timed on 13aff10 because lp-stall changed the shared LP engine. The stored times come from the first measurement's array (`mplcp-build-speed/ab_out/p1`); `combinatorial` on masses4_N3, masses4_N4 and masses5_N3 had only cold single-solve times (1319, 12864, 5719 ms) and was added by name.
- **Timing design (CLAUDE.md):** serial, 1 CPU, `--mem=1900M`, `--exclude=a420`, limit 10 min. Problems with `mplcp` at or below 5 s (39 problems): one task per (problem, alternation) running `mplcp`, an `mplcp` copy (A/A) and the competitors once each in shuffled order, repetitions as in goal status 4 (1 warm-up solve, then 3 from 1 to 5 s, 7 from 4 ms to 1 s, 51 and 301 below), 5 alternations (4 for the 1 to 5 s problems). Problems above 5 s (pop_028, pop_061, pop_097, rand_t8_x6_m24_s0, rand_t10_x6_m24_s0, masses4_N4, masses5_N3): one task per (problem, alternation, pair), pairs (`mplcp`, `mplcp` copy) and (`mplcp`, each competitor), 2 timed solves after the warm-up, 3 alternations. 255 tasks in two arrays (46075269: 186, 46075270: 69), all completed. The ratio of a problem against a competitor is the median over its tasks of `mplcp` / competitor; the ratio against the best other is the largest of these; the A/A column is the median of `mplcp` / `mplcp` copy.
- **Profile:** one `lp_census --pair <problem> <solver>` solve per (solver, problem) for the 9 profile problems and 6 solvers (arrays 46075271 and 46075272, rerun 46075949), plus `mplcp` and its winner on six of the problems still above 1.0 (array 46075817). Memory 1900M, except `mplcp` on pop_002 and the two reruns (2 CPUs, 3800M; measured peaks 1.5 to 2.7 GB). `geometric` on masses3_N4 (387 s census) and `combinatorial_graph` on pop_002 ran out of 1900M and were rerun. Three pairs were not re-run, because they did not finish within 1500 s or hit the memory limit in the earlier profile and would exceed the 10 minute rule: `geometric` on pop_002 and masses5_N3, `combinatorial` on pop_002. They stay "no result".

## Caveats

- **The improvement against goal status 4 is largely measurement, not code.** In this run `mplcp` is a median 0.96 of its goal-status-4 time on the target set (range 0.83 to 1.16), but the same competitors are a median 1.09 times their stored times (42 problems where the winner is unchanged). The stored times come from another run, other nodes and loads (cross-run noise); the in-task ratios here are the better estimate, and the move from 22 to 38 problems at or below 1 is largely that gap. The nodes were loaded (median load 76), and a competitor timed in the same task shares the node and the moment with `mplcp`.
- **A/A over the target set:** median 1.000, range 0.910 to 1.013. The low outliers are rand_t10_x5_m20_s0 (0.910, 4 tasks, node load up to 120) and masses5_N3 (0.953 over its 3 A/A pair tasks of 2 solves each). Ratios from 0.93 to 1.07 are "within noise".
- **Task counts.** For the seven problems above 5 s, the tasks column counts all pair tasks (9 or 12); each ratio and the A/A rest on 3 tasks only.
- **Competitor set.** It was chosen from stored times within 10% of the winner, but competitors moved by more than that across runs (rand_t10_x5_m20_s0: the stored winner `parametric_daqp` is now 0.678 and `graph` 0.786). Seven rows had a single competitor (pop_009, pop_014, pop_083, pop_049, pop_053, pop_081, pop_028); this matters for the rows near 1 (pop_086 0.996, pop_097 0.962, pop_073 0.958), where an untimed solver could be the better reference.
- **Region counts.** masses4_N4 has 16,342 regions here against 16,343 in goal status 4 (presumably a sliver changed by lemke-regress); the other counts are unchanged.
- pop_081 (4 regions, 0.07 to 0.08 ms) and the other sub-millisecond problems are rounded to 0.01 ms by `alg_time`; a ratio of 1.19 there is about one unit.
- `parametric_daqp` misses thin regions on the `masses` problems (rule of goal status 4), so (2) is the reference there; the table shows (1) as well.

## Result: the target set


| params | problem | regions | mplcp ms | GS4 best other, ratio (2) | now best other (2), ms | ratio (2) | change vs GS4 | best other (1) | ratio (1) | other competitors timed (mplcp / X) | tasks | A/A median |
|---:|---|---:|---:|---|---:|---:|---:|---|---:|---|---:|---:|
| 4 | pop_009 | 63 | 1.87 | parametric_daqp 1.147 | 1.66 parametric_daqp | 1.127 | 0.983 | parametric_daqp | 1.127 |  | 5 | 0.997 |
| 4 | pop_014 | 19 | 0.48 | parametric_daqp 1.187 | 0.41 parametric_daqp | 1.184 | 0.997 | parametric_daqp | 1.184 |  | 5 | 0.998 |
| 4 | pop_059 | 53 | 1.82 | parametric_daqp 1.372 | 1.32 parametric_daqp | 1.381 | 1.007 | parametric_daqp | 1.381 | combinatorial_graph 1.285 | 5 | 1.003 |
| 5 | pop_012 | 1047 | 61.85 | graph 0.911 | 69.31 graph | 0.893 | 0.980 | graph | 0.893 | parametric_daqp 0.832 | 5 | 1.010 |
| 5 | pop_083 | 13266 | 1029.45 | parametric_daqp 0.924 | 1126.79 parametric_daqp | 0.917 | 0.992 | parametric_daqp | 0.917 |  | 4 | 0.992 |
| 6 | masses3_N2 | 169 | 18.94 | graph 1.040 | 19.60 graph | 0.964 | 0.927 | parametric_daqp | 1.049 | parametric_daqp 1.049, combinatorial 0.960 | 5 | 0.980 |
| 6 | masses3_N3 | 955 | 156.14 | graph 0.939 | 179.30 graph | 0.869 | 0.926 | parametric_daqp | 0.989 | parametric_daqp 0.989, combinatorial 0.849 | 5 | 0.998 |
| 6 | pop_017 | 4142 | 428.61 | parametric_daqp 1.031 | 460.06 parametric_daqp | 0.932 | 0.904 | parametric_daqp | 0.932 | graph 0.862, combinatorial 0.856 | 5 | 0.997 |
| 6 | pop_025 | 5441 | 636.02 | parametric_daqp 0.944 | 732.13 parametric_daqp | 0.878 | 0.930 | parametric_daqp | 0.878 | combinatorial_graph 0.829 | 5 | 0.996 |
| 6 | pop_049 | 9341 | 1119.57 | graph 0.945 | 1303.24 graph | 0.861 | 0.911 | graph | 0.861 |  | 4 | 1.003 |
| 6 | pop_053 | 2441 | 197.87 | graph 0.946 | 230.75 graph | 0.856 | 0.905 | graph | 0.856 |  | 5 | 1.000 |
| 6 | pop_081 | 4 | 0.08 | parametric_daqp 0.963 | 0.07 parametric_daqp | 1.194 | 1.240 | parametric_daqp | 1.194 |  | 5 | 1.000 |
| 6 | rand_t6_x5_m20_s0 | 1774 | 133.93 | graph 0.979 | 160.75 graph | 0.829 | 0.847 | graph | 0.829 | parametric_daqp 0.827 | 5 | 1.008 |
| 6 | rand_t6_x5_m20_s1 | 5063 | 438.05 | combinatorial_graph 0.980 | 523.51 combinatorial_graph | 0.839 | 0.856 | combinatorial_graph | 0.839 | parametric_daqp 0.817, graph 0.807 | 5 | 1.003 |
| 6 | rand_t6_x6_m24_s0 | 17134 | 1842.19 | combinatorial_graph 0.928 | 2210.47 parametric_daqp | 0.833 | 0.897 | parametric_daqp | 0.833 | combinatorial_graph 0.813 | 4 | 1.005 |
| 7 | pop_004 | 247 | 19.07 | parametric_daqp 0.940 | 23.92 parametric_daqp | 0.799 | 0.850 | parametric_daqp | 0.799 | combinatorial 0.755, combinatorial_graph 0.739 | 5 | 0.999 |
| 7 | pop_021 | 679 | 78.93 | combinatorial_graph 1.238 | 71.67 combinatorial_graph | 1.101 | 0.890 | combinatorial_graph | 1.101 | parametric_daqp 1.092, combinatorial 1.056 | 5 | 1.000 |
| 7 | pop_037 | 18615 | 2214.02 | parametric_daqp 1.002 | 2532.20 parametric_daqp | 0.877 | 0.875 | parametric_daqp | 0.877 | combinatorial_graph 0.860, combinatorial 0.794 | 4 | 0.998 |
| 7 | pop_054 | 20 | 1.30 | combinatorial_graph 1.129 | 1.42 combinatorial_graph | 0.919 | 0.814 | combinatorial_graph | 0.919 | parametric_daqp 0.910 | 5 | 0.995 |
| 7 | pop_056 | 107 | 6.33 | parametric_daqp 1.007 | 7.57 parametric_daqp | 0.835 | 0.829 | parametric_daqp | 0.835 | combinatorial_graph 0.791, combinatorial 0.783 | 5 | 1.001 |
| 7 | pop_065 | 1089 | 130.83 | combinatorial 1.080 | 142.91 combinatorial | 0.915 | 0.847 | combinatorial | 0.915 | graph 0.906, combinatorial_graph 0.900 | 5 | 1.000 |
| 7 | pop_068 | 86 | 5.30 | parametric_daqp 0.943 | 6.66 parametric_daqp | 0.796 | 0.844 | parametric_daqp | 0.796 | combinatorial_graph 0.756, combinatorial 0.737 | 5 | 1.004 |
| 7 | pop_073 | 23 | 1.81 | combinatorial_graph 1.163 | 1.89 combinatorial_graph | 0.958 | 0.824 | combinatorial_graph | 0.958 | parametric_daqp 0.955, combinatorial 0.933 | 5 | 1.001 |
| 7 | pop_080 | 273 | 21.31 | graph 0.963 | 24.61 graph | 0.864 | 0.897 | graph | 0.864 | parametric_daqp 0.842, combinatorial_graph 0.837 | 5 | 0.994 |
| 7 | pop_085 | 121 | 7.95 | parametric_daqp 0.997 | 9.17 parametric_daqp | 0.861 | 0.863 | parametric_daqp | 0.861 | graph 0.853, combinatorial_graph 0.851 | 5 | 1.002 |
| 7 | pop_086 | 3625 | 660.07 | combinatorial 1.116 | 663.04 parametric_daqp | 0.996 | 0.892 | parametric_daqp | 0.996 | combinatorial 0.990, graph 0.934 | 5 | 1.005 |
| 7 | pop_097 | 20574 | 4846.29 | parametric_daqp 1.057 | 5044.10 parametric_daqp | 0.962 | 0.910 | parametric_daqp | 0.962 | combinatorial 0.929, combinatorial_graph 0.913 | 12 | 1.000 |
| 8 | masses4_N2 | 327 | 74.83 | combinatorial 1.025 | 86.21 combinatorial | 0.884 | 0.862 | parametric_daqp | 1.121 | parametric_daqp 1.121, graph 0.839 | 5 | 0.996 |
| 8 | masses4_N3 | 2954 | 1429.46 | combinatorial 1.138 | 1367.01 combinatorial | 1.047 | 0.920 | parametric_daqp | 1.517 | parametric_daqp 1.517 | 5 | 1.004 |
| 8 | masses4_N4 | 16342 | 12653.87 | combinatorial 1.180 | 13677.62 combinatorial | 0.925 | 0.784 | parametric_daqp | 1.553 | parametric_daqp 1.553 | 9 | 0.996 |
| 8 | pop_007 | 12235 | 2841.11 | parametric_daqp 0.980 | 3146.68 parametric_daqp | 0.898 | 0.916 | parametric_daqp | 0.898 | combinatorial 0.847, combinatorial_graph 0.821 | 4 | 0.996 |
| 8 | pop_010 | 36 | 5.56 | parametric_daqp 1.171 | 5.34 parametric_daqp | 1.040 | 0.888 | parametric_daqp | 1.040 | combinatorial_graph 1.040, combinatorial 1.017 | 5 | 1.000 |
| 8 | pop_016 | 384 | 53.91 | combinatorial_graph 1.065 | 62.13 combinatorial_graph | 0.871 | 0.818 | combinatorial_graph | 0.871 | parametric_daqp 0.863, combinatorial 0.857 | 5 | 1.000 |
| 8 | pop_027 | 1472 | 253.07 | combinatorial 1.052 | 289.64 parametric_daqp | 0.876 | 0.833 | parametric_daqp | 0.876 | combinatorial_graph 0.872, combinatorial 0.869 | 5 | 1.001 |
| 8 | pop_028 | 82118 | 21626.96 | parametric_daqp 0.918 | 25589.00 parametric_daqp | 0.849 | 0.925 | parametric_daqp | 0.849 |  | 6 | 0.995 |
| 8 | pop_061 | 33587 | 5473.31 | parametric_daqp 0.905 | 6715.99 parametric_daqp | 0.809 | 0.894 | parametric_daqp | 0.809 | combinatorial 0.789, combinatorial_graph 0.780 | 12 | 1.013 |
| 8 | pop_069 | 26 | 3.02 | combinatorial_graph 1.069 | 3.56 combinatorial_graph | 0.854 | 0.799 | combinatorial_graph | 0.854 | parametric_daqp 0.851, combinatorial 0.837 | 5 | 0.999 |
| 8 | pop_090 | 438 | 69.81 | combinatorial_graph 1.099 | 77.61 combinatorial_graph | 0.897 | 0.816 | combinatorial_graph | 0.897 | combinatorial 0.887, graph 0.850 | 5 | 0.996 |
| 8 | pop_098 | 269 | 41.66 | combinatorial_graph 1.078 | 44.91 combinatorial_graph | 0.930 | 0.862 | combinatorial_graph | 0.930 | parametric_daqp 0.925, combinatorial 0.921 | 5 | 0.998 |
| 8 | rand_t8_x5_m20_s1 | 8737 | 1204.82 | combinatorial_graph 0.953 | 1382.22 combinatorial_graph | 0.868 | 0.911 | combinatorial_graph | 0.868 | parametric_daqp 0.851, combinatorial 0.817 | 4 | 1.002 |
| 8 | rand_t8_x6_m18_s0 | 9378 | 1295.88 | combinatorial_graph 0.972 | 1528.27 combinatorial_graph | 0.844 | 0.868 | combinatorial_graph | 0.844 | parametric_daqp 0.809 | 4 | 0.982 |
| 8 | rand_t8_x6_m24_s0 | 32476 | 5162.85 | combinatorial_graph 0.977 | 6097.31 combinatorial_graph | 0.844 | 0.864 | combinatorial_graph | 0.844 | parametric_daqp 0.833 | 9 | 1.003 |
| 10 | masses5_N3 | 5273 | 6196.62 | combinatorial 1.246 | 5803.42 combinatorial | 1.083 | 0.869 | parametric_daqp | 1.901 | parametric_daqp 1.901 | 9 | 0.953 |
| 10 | rand_t10_x5_m20_s0 | 6124 | 1498.36 | parametric_daqp 0.954 | 2001.77 graph | 0.786 | 0.824 | graph | 0.786 | combinatorial 0.765, parametric_daqp 0.678 | 4 | 0.910 |
| 10 | rand_t10_x5_m20_s1 | 14849 | 3114.25 | combinatorial_graph 1.055 | 3348.24 combinatorial_graph | 0.929 | 0.881 | combinatorial_graph | 0.929 | combinatorial 0.904, parametric_daqp 0.899 | 4 | 1.005 |
| 10 | rand_t10_x6_m24_s0 | 71221 | 18097.55 | parametric_daqp 0.948 | 21176.52 parametric_daqp | 0.870 | 0.918 | parametric_daqp | 0.870 | combinatorial 0.834, combinatorial_graph 0.801 | 12 | 1.005 |

: median 1.000, range 0.910 (rand_t10_x5_m20_s0) to 1.013 (pop_061)

Target set, comparison (2): at or below 1: 38 of 46 (GS4: 22); at or below 1.07: 40 (GS4: 32); below 0.93: 33 (GS4: 5); geometric mean 0.918 (GS4 1.031); median 0.881 (GS4 1.004)

Target set, comparison (1): at or below 1: 35 of 46 (GS4: 21); at or below 1.07: 37 (GS4: 30); below 0.93: 30 (GS4: 5); geometric mean 0.957 (GS4 1.075); median 0.895 (GS4 1.019)

Of the 46 problems, 38 are at or below 1 against the best complete-partition solver and 8 are above 1.0: five above 1.07 (pop_059 1.38, pop_081 1.19 (rounding), pop_014 1.18, pop_009 1.13, pop_021 1.10) and three within noise (masses5_N3 1.08, whose own A/A is 0.953, masses4_N3 1.05, pop_010 1.04).

## Combined standing (labelled)

The 46 target problems are measured in this run; the other 65 problems keep their goal-status-4 ratios (stored competitor times, cross-run caveat). The combined count mixes the two methods: it is a standing, not one measurement, and the 22 to 38 jump in the target set flatters it (see Caveats). Comparison (1) is staler than (2): the target set was chosen by ratio (2), so masses3_N4 (1.005), masses5_N2 (1.209) and masses6_N2 (1.090) keep their stored (1) ratios, and the count of 97 is conservative.

- comparison (1): at or below 1: 97 of 111 (GS4 83); at or below 1.07: 100 (GS4 93); below 0.93: 91 (GS4 66); geometric mean 0.662 (GS4 0.695)
- comparison (2): at or below 1: 103 of 111 (GS4 87); at or below 1.07: 105 (GS4 97); below 0.93: 98 (GS4 70); geometric mean 0.643 (GS4 0.674)

| params | problems | in target set | median ratio (2), combined | GS4 median (2) | geometric mean (2), combined | GS4 geometric mean | above 1 (2), combined | GS4 above 1 | median ratio (1), combined | GS4 median (1) | worst problem (2) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 2 | 13 | 0 | 0.580 | 0.580 | 0.541 | 0.541 | 0 | 0 | 0.580 | 0.580 | dinv_N8 (0.71, geometric) |
| 3 | 5 | 0 | 0.560 | 0.560 | 0.487 | 0.487 | 0 | 0 | 0.560 | 0.560 | sys3x2_N6 (0.58, geometric) |
| 4 | 15 | 3 | 0.563 | 0.563 | 0.523 | 0.523 | 3 | 3 | 0.563 | 0.563 | pop_059 (1.38, parametric_daqp) |
| 5 | 11 | 2 | 0.512 | 0.512 | 0.256 | 0.257 | 0 | 0 | 0.512 | 0.512 | pop_083 (0.92, parametric_daqp) |
| 6 | 18 | 10 | 0.858 | 0.933 | 0.807 | 0.841 | 1 | 2 | 0.858 | 0.944 | pop_081 (1.19, parametric_daqp) |
| 7 | 15 | 12 | 0.877 | 1.002 | 0.888 | 1.001 | 1 | 8 | 0.877 | 1.002 | pop_021 (1.10, combinatorial_graph) |
| 8 | 20 | 15 | 0.870 | 0.978 | 0.870 | 0.972 | 2 | 9 | 0.870 | 0.978 | masses4_N3 (1.05, combinatorial) |
| 10 | 7 | 4 | 0.886 | 0.948 | 0.884 | 0.955 | 1 | 2 | 0.886 | 0.954 | masses5_N3 (1.08, combinatorial) |
| 12 | 3 | 0 | 0.703 | 0.703 | 0.694 | 0.694 | 0 | 0 | 0.703 | 0.703 | masses6_N2 (0.76, combinatorial) |
| 14 | 2 | 0 | 0.601 | 0.601 | 0.593 | 0.593 | 0 | 0 | 0.732 | 0.732 | masses7_N2 (0.69, combinatorial) |
| 16 | 2 | 0 | 0.510 | 0.510 | 0.507 | 0.507 | 0 | 0 | 0.612 | 0.612 | masses8_N2 (0.56, combinatorial) |
| all | 111 | 46 | 0.796 | 0.824 | 0.643 | 0.674 | 8 | 24 | 0.805 | 0.850 | pop_059 (1.38, parametric_daqp) |



## Problems still above 1.0


| params | problem | regions | mplcp ms | best complete | ratio (2) | GS4 ratio (2) | verdict |
|---:|---|---:|---:|---|---:|---:|---|
| 4 | pop_059 | 53 | 1.82 | parametric_daqp | 1.381 | 1.372 | above |
| 6 | pop_081 | 4 | 0.08 | parametric_daqp | 1.194 | 0.963 | above |
| 4 | pop_014 | 19 | 0.48 | parametric_daqp | 1.184 | 1.187 | above |
| 4 | pop_009 | 63 | 1.87 | parametric_daqp | 1.127 | 1.147 | above |
| 7 | pop_021 | 679 | 78.93 | combinatorial_graph | 1.101 | 1.238 | above |
| 10 | masses5_N3 | 5273 | 6196.62 | combinatorial | 1.083 | 1.246 | within its A/A noise (0.953) |
| 8 | masses4_N3 | 2954 | 1429.46 | combinatorial | 1.047 | 1.138 | within noise |
| 8 | pop_010 | 36 | 5.56 | parametric_daqp | 1.040 | 1.171 | within noise |


## Time profile of the nine profile problems

![time profile](mplcp_goal_status_5_profile.svg)

Census solves on 13aff10 (gate profile; two clock reads per LP call, so the milliseconds are inflated against the release timings, most on small problems: compare shares, and ms only inside a table). Phases as in `time_profile.md`. In the `mplcp` row of masses5_N3 and masses4_N3 "other construction" is the part of the build that is not split into the box, per-row and Chebyshev columns (in the earlier profile this was the shared-builder fallback after the box-chain guard switched off; not re-verified here). Data: `mplcp_goal_status_5_profile.csv`. Three pairs have no result (see Method).


#### sys3x2_N5

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 973 | 20.6 | 3.8 (18%), Case 2 1.3 (walks 0.0) | 3.3 (16%) | 0.0 (0%) | 0.0 (0%) | 3.1 (15%) | 7.7 (37%) | 1.0 (5%) | 1.8 (9%) | census (this tree) |
| graph | 973 | 226.9 | 33.7 (15%) | 15.8 (7%) | 0.0 (0%) | 0.0 (0%) | 2.1 (1%) | 0.0 (0%) | - | 175.2 (77%) | census (this tree) |
| combinatorial_graph | 973 | 752.8 | 113.6 (15%) | 16.9 (2%) | 0.0 (0%) | 0.0 (0%) | 2.4 (0%) | 0.0 (0%) | - | 619.9 (82%) | census (this tree) |
| parametric_daqp | 973 | 458.0 | 299.2 (65%) | 17.1 (4%) | 0.4 (0%) | 0.0 (0%) | 3.0 (1%) | 0.0 (0%) | - | 138.7 (30%) | census (this tree) |
| geometric | 973 | 40.9 | 11.1 (27%) | 15.6 (38%) | 0.0 (0%) | 0.0 (0%) | 3.0 (7%) | 0.0 (0%) | - | 11.2 (27%) | census (this tree) |
| combinatorial | 973 | 16726.5 | 5956.8 (36%) | 60.2 (0%) | 0.0 (0%) | 0.0 (0%) | 25.9 (0%) | 0.0 (0%) | - | 10683.7 (64%) | census (this tree) |

#### rand_t8_x5_m20_s0

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 4,111 | 487.1 | 95.5 (20%), Case 2 76.7 (walks 0.0) | 13.2 (3%) | 193.2 (40%) | 91.8 (19%) | 33.6 (7%) | 46.7 (10%) | 3.4 (1%) | 9.6 (2%) | census (this tree) |
| graph | 4,111 | 607.0 | 14.1 (2%) | 77.0 (13%) | 375.3 (62%) | 77.5 (13%) | 30.2 (5%) | 0.0 (0%) | - | 32.8 (5%) | census (this tree) |
| combinatorial_graph | 4,111 | 617.4 | 25.0 (4%) | 74.5 (12%) | 376.4 (61%) | 78.4 (13%) | 30.6 (5%) | 0.0 (0%) | - | 32.7 (5%) | census (this tree) |
| parametric_daqp | 4,105 | 606.6 | 26.5 (4%) | 75.6 (12%) | 372.1 (61%) | 77.4 (13%) | 40.7 (7%) | 0.0 (0%) | - | 14.3 (2%) | census (this tree) |
| geometric | 4,111 | 2850.3 | 1303.9 (46%) | 89.0 (3%) | 383.5 (13%) | 78.4 (3%) | 43.8 (2%) | 0.0 (0%) | - | 951.6 (33%) | census (this tree) |
| combinatorial | 4,111 | 650.4 | 18.6 (3%) | 85.8 (13%) | 388.1 (60%) | 80.0 (12%) | 46.4 (7%) | 0.0 (0%) | - | 31.5 (5%) | census (this tree) |

#### rand_t12_x5_m20_s0

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 6,143 | 1631.2 | 306.8 (19%), Case 2 247.6 (walks 0.0) | 40.2 (2%) | 625.5 (38%) | 321.8 (20%) | 115.7 (7%) | 168.7 (10%) | 16.5 (1%) | 36.1 (2%) | census (this tree) |
| graph | 6,143 | 2409.5 | 29.7 (1%) | 235.2 (10%) | 1827.4 (76%) | 82.1 (3%) | 100.0 (4%) | 0.0 (0%) | - | 135.1 (6%) | census (this tree) |
| combinatorial_graph | 6,143 | 2482.2 | 65.9 (3%) | 246.0 (10%) | 1826.2 (74%) | 85.5 (3%) | 101.6 (4%) | 0.0 (0%) | - | 157.0 (6%) | census (this tree) |
| parametric_daqp | 6,061 | 2379.7 | 56.4 (2%) | 250.8 (11%) | 1790.7 (75%) | 77.2 (3%) | 126.1 (5%) | 0.0 (0%) | - | 78.5 (3%) | census (this tree) |
| geometric | 6,143 | 54254.6 | 31874.7 (59%) | 217.8 (0%) | 1811.2 (3%) | 81.0 (0%) | 130.4 (0%) | 0.0 (0%) | - | 20139.5 (37%) | census (this tree) |
| combinatorial | 6,143 | 2333.3 | 67.0 (3%) | 200.4 (9%) | 1810.5 (78%) | 81.0 (3%) | 126.0 (5%) | 0.0 (0%) | - | 48.4 (2%) | census (this tree) |

#### pop_017

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 4,142 | 461.5 | 130.7 (28%), Case 2 113.5 (walks 0.1) | 14.4 (3%) | 114.2 (25%) | 113.0 (24%) | 26.2 (6%) | 50.8 (11%) | 3.1 (1%) | 9.2 (2%) | census (this tree) |
| graph | 4,142 | 487.0 | 30.0 (6%) | 82.0 (17%) | 189.7 (39%) | 96.0 (20%) | 21.1 (4%) | 0.0 (0%) | - | 68.2 (14%) | census (this tree) |
| combinatorial_graph | 4,142 | 508.3 | 66.4 (13%) | 80.9 (16%) | 193.6 (38%) | 100.8 (20%) | 21.9 (4%) | 0.0 (0%) | - | 44.7 (9%) | census (this tree) |
| parametric_daqp | 4,106 | 470.8 | 58.0 (12%) | 83.4 (18%) | 186.7 (40%) | 93.8 (20%) | 29.3 (6%) | 0.0 (0%) | - | 19.5 (4%) | census (this tree) |
| geometric | 4,139 | 3376.2 | 724.5 (21%) | 85.6 (3%) | 191.5 (6%) | 98.5 (3%) | 31.7 (1%) | 0.0 (0%) | - | 2244.3 (66%) | census (this tree) |
| combinatorial | 4,142 | 500.9 | 22.6 (5%) | 92.4 (18%) | 188.4 (38%) | 99.8 (20%) | 56.3 (11%) | 0.0 (0%) | - | 41.5 (8%) | census (this tree) |

#### pop_005

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 10,289 | 1858.1 | 277.3 (15%), Case 2 233.0 (walks 0.0) | 62.8 (3%) | 459.6 (25%) | 724.3 (39%) | 96.8 (5%) | 191.6 (10%) | 20.9 (1%) | 24.8 (1%) | census (this tree) |
| graph | 10,287 | 2256.9 | 218.6 (10%) | 314.8 (14%) | 715.3 (32%) | 650.2 (29%) | 77.0 (3%) | 0.0 (0%) | - | 281.0 (12%) | census (this tree) |
| combinatorial_graph | 10,289 | 4067.0 | 1454.6 (36%) | 316.6 (8%) | 719.7 (18%) | 651.1 (16%) | 79.1 (2%) | 0.0 (0%) | - | 845.9 (21%) | census (this tree) |
| parametric_daqp | 10,273 | 2941.5 | 984.9 (33%) | 320.7 (11%) | 713.6 (24%) | 644.2 (22%) | 110.8 (4%) | 0.0 (0%) | - | 167.2 (6%) | census (this tree) |
| geometric | 10,289 | 5347.4 | 1099.0 (21%) | 335.5 (6%) | 724.3 (14%) | 655.2 (12%) | 115.9 (2%) | 0.0 (0%) | - | 2417.6 (45%) | census (this tree) |
| combinatorial | 10,289 | 5251.8 | 1378.5 (26%) | 579.8 (11%) | 720.9 (14%) | 670.0 (13%) | 778.2 (15%) | 0.0 (0%) | - | 1124.3 (21%) | census (this tree) |

#### masses3_N4

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 3,643 | 932.4 | 171.5 (18%), Case 2 148.8 (walks 0.5) | 39.5 (4%) | 214.0 (23%) | 352.7 (38%) | 52.7 (6%) | 87.4 (9%) | 3.8 (0%) | 10.7 (1%) | census (this tree) |
| graph | 3,642 | 1135.3 | 84.9 (7%) | 114.9 (10%) | 361.6 (32%) | 383.1 (34%) | 61.0 (5%) | 0.0 (0%) | - | 129.8 (11%) | census (this tree) |
| combinatorial_graph | 3,642 | 1516.3 | 358.3 (24%) | 124.1 (8%) | 376.7 (25%) | 391.3 (26%) | 68.9 (5%) | 0.0 (0%) | - | 196.9 (13%) | census (this tree) |
| parametric_daqp | 3,431 | 1020.3 | 232.7 (23%) | 97.8 (10%) | 301.9 (30%) | 291.1 (29%) | 54.8 (5%) | 0.0 (0%) | - | 41.9 (4%) | census (this tree) |
| geometric | 3,642 | 387633.2 | 222247.5 (57%) | 136.0 (0%) | 322.1 (0%) | 320.9 (0%) | 232.7 (0%) | 0.0 (0%) | - | 164374.1 (42%) | census (this tree) |
| combinatorial | 3,642 | 1213.5 | 106.8 (9%) | 144.1 (12%) | 317.9 (26%) | 323.1 (27%) | 197.1 (16%) | 0.0 (0%) | - | 124.4 (10%) | census (this tree) |

#### masses4_N3

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 2,954 | 1500.8 | 223.7 (15%), Case 2 194.5 (walks 2.6) | 34.9 (2%) | 160.8 (11%) | 168.6 (11%) | 93.2 (6%) | 809.7 (54%) | 2.3 (0%) | 7.5 (1%) | census (this tree) |
| graph | 2,891 | 1794.6 | 52.1 (3%) | 122.3 (7%) | 748.4 (42%) | 675.2 (38%) | 121.1 (7%) | 0.0 (0%) | - | 75.6 (4%) | census (this tree) |
| combinatorial_graph | 2,891 | 1929.5 | 114.6 (6%) | 131.9 (7%) | 809.2 (42%) | 608.6 (32%) | 196.7 (10%) | 0.0 (0%) | - | 68.5 (4%) | census (this tree) |
| parametric_daqp | 2,292 | 990.2 | 59.2 (6%) | 76.0 (8%) | 459.6 (46%) | 302.9 (31%) | 69.7 (7%) | 0.0 (0%) | - | 22.9 (2%) | census (this tree) |
| geometric | 2,891 | 279369.8 | 187524.6 (67%) | 162.6 (0%) | 604.1 (0%) | 429.9 (0%) | 732.1 (0%) | 0.0 (0%) | - | 89916.5 (32%) | census (this tree) |
| combinatorial | 2,891 | 1543.6 | 35.1 (2%) | 119.0 (8%) | 640.1 (41%) | 470.6 (30%) | 231.7 (15%) | 0.0 (0%) | - | 47.1 (3%) | census (this tree) |

#### masses5_N3

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 5,273 | 6948.3 | 874.9 (13%), Case 2 707.5 (walks 10.2) | 139.3 (2%) | 611.3 (9%) | 894.2 (13%) | 337.3 (5%) | 4070.8 (59%) | 3.4 (0%) | 17.0 (0%) | census (this tree) |
| graph | 5,076 | 10008.4 | 133.4 (1%) | 421.3 (4%) | 3784.7 (38%) | 4353.8 (44%) | 1006.6 (10%) | 0.0 (0%) | - | 309.0 (3%) | census (this tree) |
| combinatorial_graph | 5,076 | 9238.4 | 279.7 (3%) | 391.5 (4%) | 4070.7 (44%) | 2953.9 (32%) | 1383.3 (15%) | 0.0 (0%) | - | 159.3 (2%) | census (this tree) |
| parametric_daqp | 3,504 | 3205.7 | 104.6 (3%) | 180.2 (6%) | 1612.1 (50%) | 1028.5 (32%) | 237.6 (7%) | 0.0 (0%) | - | 42.8 (1%) | census (this tree) |
| geometric | - | - | - | - | - | - | - | - | - | - | killed at the memory limit (up to 8 GB) |
| combinatorial | 5,077 | 5689.8 | 65.5 (1%) | 279.5 (5%) | 2518.3 (44%) | 1805.5 (32%) | 935.8 (16%) | 0.0 (0%) | - | 85.2 (1%) | census (this tree) |

#### pop_002

| solver | regions | solve ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update | rest | source |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| mplcp | 321,026 | 68882.8 | 3748.5 (5%), Case 2 2530.2 (walks 1.5) | 2511.7 (4%) | 16218.5 (24%) | 30510.1 (44%) | 4491.8 (7%) | 6237.5 (9%) | 3439.8 (5%) | 1725.0 (3%) | census (this tree) |
| graph | 321,026 | 84774.3 | 3717.6 (4%) | 9845.7 (12%) | 32023.8 (38%) | 28096.3 (33%) | 3855.7 (5%) | 0.0 (0%) | - | 7235.3 (9%) | census (this tree) |
| combinatorial_graph | 321,026 | 178303.7 | 69763.4 (39%) | 10751.0 (6%) | 33620.8 (19%) | 29892.1 (17%) | 4118.6 (2%) | 0.0 (0%) | - | 30157.8 (17%) | census (this tree) |
| parametric_daqp | 317,175 | 123699.2 | 45460.2 (37%) | 9686.8 (8%) | 31412.9 (25%) | 26859.6 (22%) | 5586.3 (5%) | 0.0 (0%) | - | 4693.5 (4%) | census (this tree) |
| geometric | - | - | - | - | - | - | - | - | - | - | no result within 1500 s (rc=124) |
| combinatorial | - | - | - | - | - | - | - | - | - | - | no result within 1500 s (rc=124) |



### Extra pairs: `mplcp` and its winner on the small losers
Same census, one solve each; "tableau update + rest" is the sum of the two last columns above.

| problem | solver | regions | census ms | neighbour search / candidate tests | row generation | bounding-box LPs | per-row redundancy tests | Chebyshev LP | other construction | tableau update + rest |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_059 | mplcp | 53 | 2.25 | 1.15 (51%) | 0.11 (5%) | 0.00 (0%) | 0.00 (0%) | 0.13 (6%) | 0.72 (32%) | 0.15 (6%) |
| pop_059 | parametric_daqp | 54 | 1.36 | 0.16 (12%) | 0.94 (69%) | 0.00 (0%) | 0.00 (0%) | 0.15 (11%) | 0.00 (0%) | 0.11 (8%) |
| pop_081 | mplcp | 4 | 0.29 | 0.03 (9%) | 0.01 (3%) | 0.09 (30%) | 0.01 (3%) | 0.02 (5%) | 0.04 (14%) | 0.10 (36%) |
| pop_081 | parametric_daqp | 4 | 0.22 | 0.01 (6%) | 0.08 (36%) | 0.09 (39%) | 0.00 (1%) | 0.02 (8%) | 0.00 (0%) | 0.02 (11%) |
| pop_014 | mplcp | 19 | 1.12 | 0.40 (35%) | 0.06 (5%) | 0.00 (0%) | 0.00 (0%) | 0.08 (7%) | 0.45 (40%) | 0.14 (12%) |
| pop_014 | parametric_daqp | 19 | 1.08 | 0.14 (13%) | 0.74 (68%) | 0.00 (0%) | 0.00 (0%) | 0.08 (8%) | 0.00 (0%) | 0.11 (11%) |
| pop_009 | mplcp | 63 | 4.05 | 1.45 (36%) | 0.24 (6%) | 0.00 (0%) | 0.00 (0%) | 0.31 (8%) | 1.75 (43%) | 0.29 (7%) |
| pop_009 | parametric_daqp | 63 | 1.80 | 0.21 (11%) | 1.28 (71%) | 0.00 (0%) | 0.00 (0%) | 0.17 (9%) | 0.00 (0%) | 0.14 (8%) |
| pop_021 | mplcp | 679 | 90.09 | 34.25 (38%) | 2.53 (3%) | 26.73 (30%) | 13.16 (15%) | 4.93 (5%) | 6.69 (7%) | 1.78 (2%) |
| pop_021 | combinatorial_graph | 679 | 71.28 | 3.68 (5%) | 11.47 (16%) | 37.40 (52%) | 11.08 (16%) | 4.28 (6%) | 0.00 (0%) | 3.37 (5%) |
| pop_010 | mplcp | 36 | 6.63 | 2.22 (33%) | 0.13 (2%) | 1.53 (23%) | 1.54 (23%) | 0.24 (4%) | 0.70 (11%) | 0.26 (4%) |
| pop_010 | parametric_daqp | 36 | 5.56 | 0.12 (2%) | 1.10 (20%) | 2.56 (46%) | 1.35 (24%) | 0.30 (5%) | 0.00 (0%) | 0.13 (2%) |


## Where the gap is, per problem

Gap = census time of `mplcp` minus that of the winner, split by phase (census ms).

| problem | ratio (2) | winner | phase that holds the gap | numbers |
|---|---:|---|---|---|
| pop_059 | 1.38 | parametric_daqp | search (census, unconfirmed) | 1.15 ms against 0.16 (+0.99 of the 0.89 ms total gap); construction (row generation + other) 0.83 against 0.94 |
| pop_081 | 1.19 | parametric_daqp | none resolved (4 regions, 0.07 ms, about one rounding unit) | 0.29 against 0.22 ms: tableau update + rest 0.10 against 0.02, other construction 0.04, search 0.03 against 0.01 |
| pop_014 | 1.18 | parametric_daqp | search (census, unconfirmed) | search 0.40 against 0.14 ms (other construction 0.45), offset by construction 0.51 against 0.74; total 1.12 against 1.08 |
| pop_009 | 1.13 | parametric_daqp | search and other construction (census, unconfirmed) | search 1.45 against 0.21 ms (36% of `mplcp`); other construction 1.75 ms (43%); total 4.05 against 1.80 |
| pop_021 | 1.10 | combinatorial_graph | search (census, unconfirmed) | 34.3 ms (38%) against 3.7 ms; offset by the box LPs (26.7 against 37.4) and row generation (2.5 against 11.5); total 90.1 against 71.3 |
| masses5_N3 | 1.08 (noise) | combinatorial | other construction (census column, cause not re-verified) | 4,071 ms (59% of 6,948), whose LPs are not in the box and per-row columns; the rest of `mplcp` (search 875, box 611, per-row 894, Chebyshev 337) is smaller than combinatorial's LP columns (box 2,518, per-row 1,806, Chebyshev 936) |
| masses4_N3 | 1.05 (noise) | combinatorial | other construction (census column, cause not re-verified) | 810 ms (54% of 1,501), search 224 ms; combinatorial 1,544 ms in the census, so the census gap is nil and the 5% is within noise |
| pop_010 | 1.04 (noise) | parametric_daqp | search (census, unconfirmed) | 2.22 ms against 0.12, offset by row generation and box LPs (about 1.0 ms each) |

Reading: on the small POP problems the census points at the neighbour search (33% to 51% of `mplcp`'s census time against 2% to 13% for the winners' candidate tests), but this is an indication, not a measurement. The census is one cold solve with two clock reads per LP call and many short timed sections; it inflates `mplcp` by 1.14 to 2.3 times against the release timing on these problems and the winners by 1.0 to 1.1, and the census gap is 2 to 10 times the release gap on pop_009, pop_010 and pop_021 (release gap against census gap, ms: pop_009 0.21 and 2.25, pop_014 0.07 and 0.04, pop_059 0.50 and 0.89, pop_010 0.22 and 1.07, pop_021 7.3 and 18.8). Its search column includes the Case-2 DAQP and LP time, where the uninstrumented callgrind split of `mplcp_search_cut.md` (search code outside the kernels) gives 14% to 26% on pop_021 and pop_010. At 4 parameters (pop_059, pop_014, pop_009) "other construction" is as large as the search (32% to 43%), and `mplcp`'s construction (row generation + other) is 0.83, 0.51 and 1.99 ms against 0.94, 0.74 and 1.28 ms for the winner, so the LP columns are not simply equal or smaller. A callgrind inclusive split of `mplcp` and the winner on these five problems is needed before choosing a lever; it is in progress as a separate task ("small-search"). The pre-filter for rank-1 calls that end before the member loop, the obvious candidate, was measured and not built on main (`bench/results/mplcp_r1_prefilter.md`: ceiling 1.7% to 4.0% of the solve before lookups, at most about 1% to 3% net). On the `masses` problems at 8 and 10 parameters the census column "other construction" holds 54% to 59% of `mplcp` (cause not re-verified), and there `mplcp` is at 1.05 to 1.08 against the complete-partition reference, within noise. Against `parametric_daqp` (incomplete) `mplcp` stays 1.5 to 1.9 times slower on masses4_N3, masses4_N4 and masses5_N3, which the rule discounts.

## Nodes and load
Nodes (34): a001 (7), a004 (9), a005 (10), a008 (12), a009 (1), a013 (21), a014 (4), a017 (4), a019 (24), a020 (22), a021 (22), a022 (9), a025 (2), a026 (2), a029 (2), a030 (9), a031 (6), a032 (4), a033 (1), a034 (7), a036 (17), a037 (12), a040 (2), a042 (2), a043 (1), a044 (5), a045 (5), a047 (6), a050 (3), a051 (9), a053 (8), a054 (1), a055 (4), a058 (2)
Load average at task start and end: median 76, range 32 to 122

