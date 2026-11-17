# mplcp against the best other solver, sixth measurement (main b5aec56a)

Measurement only, no solver change. Question: where does `mplcp` stand against the other complete-partition solvers now that main removes implied rows by default for all solvers (presolve-default and presolve-default-2) and certifies them from LP duals (presolve cut A). Like goal status 5, this re-times the 46 problems that were above 0.90 in goal status 4, and adds pop_045; the other 65 problems keep their goal-status-4 ratios.

## Method

- **Target set:** the 46 problems of `mplcp_goal_status_5.md`, with the same competitors per problem (taken from its stored task labels and manifests), plus pop_045 (not one of the 111; all four other complete-partition solvers timed, 5 alternations, 51 timed solves each). pop_059 is in the 46. The large problems and the six 20 and 30 parameter problems are not part of the 111 and were not re-run.
- **Binary:** `examples/alg_time` (release, fat LTO) built once from b5aec56a (job `rp_build` 46114258, singleton, node-local `/tmp/$USER-gs6-$SLURM_JOB_ID`, `timeout 20m cargo`, `CC=gcc CXX=g++`, `--exclude=a420`, 2 min 23 s). Cache key `src-c5f9da807da5-lock-049f3bfd-ex-24f887ee37cd` in `~/rpopt/bincache` (`release/alg_time` md5 dec604bc; no entry existed for this tree). Scripts and manifests: `bench/goal_status_6/` (`time_task.py`, `time.sbatch`, `build.sbatch`, `man_short.txt`, `man_long.txt`); analysis `bench/goal_status_6.py`; raw task records `bench/results/mplcp_goal_status_6_raw/` (`time_out.tar.gz`; `gs5_time_out.tar.gz`, the 255 goal-status-5 task records copied from `~/rpopt/gs5/time_out` on Negishi, used for the cross-run table and the region-count check; `report.txt`); working directory `~/rpopt/gs6` on Negishi.
- **Timing design (CLAUDE.md):** serial, 1 CPU, `--mem=1900M`, limit 10 min, partition cpu, account rkhir, 260 tasks, all completed (arrays 46114458: 191 tasks, 46114459: 69 tasks).
  - Problems with `mplcp` at or below 5 s: one task per (problem, alternation) running `mplcp`, an `mplcp` copy (A/A) and the competitors once each in shuffled order; repetitions as in goal status 5 (1 warm-up solve, then 3 from 1 to 5 s, 7 from 4 ms to 1 s, 51 and 301 below), 5 alternations (4 for the 1 to 5 s problems).
  - Problems above 5 s (pop_028, pop_061, pop_097, rand_t8_x6_m24_s0, rand_t10_x6_m24_s0, masses4_N4, masses5_N3): one task per (problem, alternation, pair), pairs (`mplcp`, `mplcp` copy) and (`mplcp`, each competitor), 2 timed solves after the warm-up, 3 alternations.
  - Ratio of a problem against a competitor X: median over its tasks of `mplcp` / X. Best other: the X with the largest ratio ((2) leaves `parametric_daqp` out on the `masses` problems, (1) keeps it). A/A: median of `mplcp` / `mplcp` copy.
- **Solve only and end to end.** `alg_time` prints the median timed solve and, from the same process, one construction of the program (JSON, row processing, the presolve in the constructor) and the presolve's own added cost (constructor with against without, median of 7 alternating pairs). The solve-only ratio is `mplcp` solve / X solve. The end-to-end ratio is (c + `mplcp` solve) / (c + X solve), where c is the median construction time over the task's processes. The construction is the same code on the same program for every solver, so it is a common additive term; a single load is a cold, noisy sample (in a first version that used each process's own load, the end-to-end A/A ranged from 0.4 to 2.3), so c is taken per task. The presolve part of c is 0.002 to 0.31 ms (median 0.049 ms, largest on pop_028), and the construction is a median 0.4% of construction plus solve.
- **Standing.** The standing tables use the solve-only ratios, because the 65 problems that are not re-timed (and goal statuses 5 and 4) are solve-only; end-to-end ratios exist only for the 46 re-timed problems and are reported next to them.

## What changed since goal status 5 (13aff10 to b5aec56a)

- **Presolve on for all solvers.** `Presolve` (implied rows on by default) runs in `MpProgram`'s constructors, so every solver sees the same reduced program. Removed rows are certified (`certificate_check`; an undecided LP keeps the row). 60 of the 163 benchmark programs lose rows (174 rows). The only solved-set change among the problems timed here is the region count of pop_059 (and pop_045, outside the 111); see Region counts.
- **Presolve cut A (dual certificates).** The multipliers of the implied-row certificate come from the duals of `max a_k z` over the alive rows (an n-variable LP); the dense certificate LP is the fallback (0 fallbacks on its gate). Construction cost on the 60 programs with removals halved (0.248 to 0.105 ms median in its own gate), solve unchanged. Because the constructor is shared, this changes no solver's solve time, only the common construction term c.
- **Box chain stays on by default on the masses problems** (guard default INFINITY, merged before the presolve): the likely reason for the larger moves on masses4_N3, masses4_N4 and masses5_N3, where goal status 5 had the chain's fallback guard active (the "other construction" column of its profile). Not re-verified here by a profile.
- No other mplcp search change is on this tree.

## Caveats

- **Cross-run noise.** Compared with goal status 5, `mplcp` solves are a median 0.972 of their goal-status-5 time (range 0.634 to 1.067) and the competitors a median 0.988 to 0.990, so the same code on other nodes and loads moves by up to 7% to 10% per problem and by 1% to 3% as a median. The ratio (2) now over goal status 5 is a median 0.991 (range 0.834 to 1.027) and differs by more than 0.07 on 6 of the 46 problems (pop_059 0.834, pop_056 0.927, masses4_N3 0.921, masses4_N4 0.914, masses5_N3 0.913, rand_t10_x5_m20_s0 0.902). Only pop_059 (set change) and the three masses problems (chain guard) have a code explanation; pop_056 and rand_t10_x5_m20_s0 are treated as noise. Ratios inside one task share the node and the moment, so they are the better estimate; the combined standing still mixes this run with goal-status-4 ratios (stored competitor times) for the 65 problems that were not re-timed.
- **A/A over the target set:** solve median 1.000, range 0.981 (rand_t8_x6_m18_s0) to 1.019 (pop_097); end to end the same by construction (the shared term c is added to both copies, so the two A/A figures differ only through c). No A/A is outside 0.95 to 1.05. Ratios from 0.93 to 1.07 are "within noise". The nodes were loaded (median load 69).
- **Task counts.** For the seven problems above 5 s, the tasks column counts all pair tasks (9 or 12); each ratio and the A/A rest on 3 tasks only.
- **Competitor set.** As in goal status 5 (stored winners within 10%); seven rows have a single competitor (pop_009, pop_014, pop_083, pop_049, pop_053, pop_081, pop_028), so the rows near 1 could have an untimed better reference (pop_086 0.987, pop_097 0.957, masses5_N3 0.989).
- pop_081 (4 regions, 0.07 to 0.08 ms) and other sub-millisecond problems are rounded to 0.01 ms by `alg_time`; 1.21 there is about one unit, and with the 0.35 ms construction its end-to-end ratio is 1.03.
- `parametric_daqp` misses thin regions on the `masses` problems (rule of goal status 4), so (2) is the reference there; (1) is shown as well. It also returns fewer regions than `mplcp` on 15 non-masses problems (e.g. pop_028 81,255 against 82,118; pop_097 20,476 against 20,574; pop_021 678 against 679), yet it is counted as a complete-partition reference there. Across all solver-problem pairs, 27 counts differ from `mplcp`'s on the same problem: 21 of `parametric_daqp`, `graph` on pop_049 (9,340 against 9,341) and masses4_N2 (325 against 327), and `combinatorial` on masses4_N2, masses4_N3, masses4_N4 and masses5_N3. No standing count changes if these are discounted, since the ratios use the same timed solves.
- **Pair order.** The shuffle is seeded per task (problem, alternation, label list), so the two-label pair tasks of the problems above 5 s may have had the same order in every alternation; each process does a warm-up solve. `time_task.py` now reverses a two-label pair on odd alternations (not used in this run).

## Region counts against goal status 5

Each solver's count on the re-timed problems, compared with its count in the goal-status-5 task records: 159 solver-problem pairs, 156 equal, 3 differ, all on pop_059, the expected presolve effect: `mplcp` 53 to 52, `parametric_daqp` 54 to 52, `combinatorial_graph` 54 to 52. These agree with the presolve gate outputs (pop_059: `graph` and `combinatorial` 54 to 52, `geometric` 53 to 52; pop_045: 61 or 62 to 59). pop_045 (outside goal status 5): 59 regions for all five solvers (`mplcp`, `graph`, `combinatorial_graph`, `combinatorial`, `parametric_daqp`). masses4_N4 keeps 16,342. No solver returned different counts across the tasks of one problem.

## Result: the target set

Ratio = `mplcp` / best other. Solve ratio from the timed solves; end-to-end ratio with the shared construction added. The "best other (2), solve ms" column is that solver's solve time; load ms is the construction of the program; presolve ms is the presolve's part of it.

| params | problem | regions | mplcp solve ms | load ms | presolve ms | best other (2), solve ms | solve ratio (2) | end-to-end ratio (2) | GS5 ratio (2) | change vs GS5 | best other (1), ratio (1) | other competitors (solve ratio) | tasks | A/A |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|---:|---:|
| 4 | pop_009 | 63 | 1.84 | 0.46 | 0.034 | parametric_daqp 1.61 | 1.116 | 1.091 | 1.127 | 0.991 | parametric_daqp 1.116 |  | 5 | 1.003 |
| 4 | pop_014 | 19 | 0.46 | 0.42 | 0.028 | parametric_daqp 0.38 | 1.215 | 1.098 | 1.184 | 1.026 | parametric_daqp 1.215 |  | 5 | 1.002 |
| 4 | pop_059 | 52 | 1.30 | 0.49 | 0.032 | parametric_daqp 1.12 | 1.152 | 1.106 | 1.381 | 0.834 | parametric_daqp 1.152 | combinatorial_graph 1.121 | 5 | 1.000 |
| 5 | pop_012 | 1047 | 58.49 | 0.65 | 0.098 | graph 66.29 | 0.873 | 0.874 | 0.893 | 0.978 | graph 0.873 | parametric_daqp 0.838 | 5 | 0.998 |
| 5 | pop_083 | 13266 | 1032.75 | 0.90 | 0.159 | parametric_daqp 1143.61 | 0.908 | 0.908 | 0.917 | 0.990 | parametric_daqp 0.908 |  | 4 | 1.000 |
| 6 | masses3_N2 | 169 | 17.16 | 0.43 | 0.003 | graph 18.71 | 0.923 | 0.925 | 0.964 | 0.958 | parametric_daqp 1.010 | parametric_daqp 1.010, combinatorial 0.911 | 5 | 1.002 |
| 6 | masses3_N3 | 955 | 150.77 | 0.41 | 0.012 | graph 176.06 | 0.857 | 0.858 | 0.869 | 0.987 | parametric_daqp 0.983 | parametric_daqp 0.983, combinatorial 0.852 | 5 | 1.009 |
| 6 | pop_017 | 4142 | 410.47 | 0.68 | 0.116 | parametric_daqp 444.63 | 0.923 | 0.923 | 0.932 | 0.990 | parametric_daqp 0.923 | graph 0.869, combinatorial 0.847 | 5 | 0.998 |
| 6 | pop_025 | 5441 | 615.68 | 0.76 | 0.146 | parametric_daqp 701.31 | 0.878 | 0.878 | 0.878 | 1.000 | parametric_daqp 0.878 | combinatorial_graph 0.836 | 5 | 1.004 |
| 6 | pop_049 | 9341 | 1111.47 | 1.04 | 0.239 | graph 1296.99 | 0.857 | 0.857 | 0.861 | 0.995 | graph 0.857 |  | 4 | 0.999 |
| 6 | pop_053 | 2441 | 196.24 | 0.69 | 0.145 | graph 228.52 | 0.859 | 0.860 | 0.856 | 1.004 | graph 0.859 |  | 5 | 1.000 |
| 6 | pop_081 | 4 | 0.08 | 0.35 | 0.004 | parametric_daqp 0.07 | 1.206 | 1.034 | 1.194 | 1.010 | parametric_daqp 1.206 |  | 5 | 1.013 |
| 6 | rand_t6_x5_m20_s0 | 1774 | 141.95 | 0.39 | 0.002 | graph 170.53 | 0.820 | 0.821 | 0.829 | 0.990 | graph 0.820 | parametric_daqp 0.818 | 5 | 0.992 |
| 6 | rand_t6_x5_m20_s1 | 5063 | 445.42 | 0.45 | 0.002 | combinatorial_graph 526.05 | 0.857 | 0.857 | 0.839 | 1.021 | combinatorial_graph 0.857 | parametric_daqp 0.824, graph 0.798 | 5 | 0.998 |
| 6 | rand_t6_x6_m24_s0 | 17134 | 1887.75 | 0.55 | 0.007 | parametric_daqp 2246.56 | 0.844 | 0.844 | 0.833 | 1.013 | parametric_daqp 0.844 | combinatorial_graph 0.827 | 4 | 1.000 |
| 7 | pop_004 | 247 | 12.09 | 0.66 | 0.163 | parametric_daqp 15.02 | 0.803 | 0.817 | 0.799 | 1.005 | parametric_daqp 0.803 | combinatorial_graph 0.797, combinatorial 0.790 | 5 | 0.998 |
| 7 | pop_021 | 679 | 81.01 | 0.69 | 0.092 | combinatorial_graph 73.28 | 1.106 | 1.103 | 1.101 | 1.004 | combinatorial_graph 1.106 | parametric_daqp 1.102, combinatorial 1.065 | 5 | 1.005 |
| 7 | pop_037 | 18615 | 2363.41 | 1.02 | 0.189 | parametric_daqp 2638.32 | 0.896 | 0.896 | 0.877 | 1.021 | parametric_daqp 0.896 | combinatorial_graph 0.884, combinatorial 0.786 | 4 | 1.003 |
| 7 | pop_054 | 20 | 1.32 | 0.45 | 0.028 | combinatorial_graph 1.42 | 0.930 | 0.948 | 0.919 | 1.012 | combinatorial_graph 0.930 | parametric_daqp 0.924 | 5 | 1.005 |
| 7 | pop_056 | 107 | 4.96 | 0.57 | 0.092 | parametric_daqp 6.39 | 0.774 | 0.793 | 0.835 | 0.927 | parametric_daqp 0.774 | combinatorial_graph 0.766, combinatorial 0.751 | 5 | 1.000 |
| 7 | pop_065 | 1089 | 119.86 | 0.66 | 0.108 | combinatorial 131.57 | 0.909 | 0.910 | 0.915 | 0.994 | combinatorial 0.909 | combinatorial_graph 0.904, graph 0.903 | 5 | 1.002 |
| 7 | pop_068 | 86 | 4.53 | 0.57 | 0.110 | parametric_daqp 5.61 | 0.808 | 0.825 | 0.796 | 1.015 | parametric_daqp 0.808 | combinatorial_graph 0.806, combinatorial 0.777 | 5 | 0.992 |
| 7 | pop_073 | 23 | 1.75 | 0.42 | 0.013 | parametric_daqp 1.90 | 0.919 | 0.934 | 0.958 | 0.959 | parametric_daqp 0.919 | combinatorial_graph 0.918, combinatorial 0.903 | 5 | 0.999 |
| 7 | pop_080 | 273 | 19.47 | 0.57 | 0.077 | combinatorial_graph 22.76 | 0.853 | 0.857 | 0.864 | 0.988 | combinatorial_graph 0.853 | graph 0.845, parametric_daqp 0.840 | 5 | 1.000 |
| 7 | pop_085 | 121 | 6.28 | 0.56 | 0.130 | combinatorial_graph 7.11 | 0.884 | 0.892 | 0.861 | 1.027 | combinatorial_graph 0.884 | parametric_daqp 0.864, graph 0.833 | 5 | 1.000 |
| 7 | pop_086 | 3625 | 656.27 | 0.78 | 0.090 | combinatorial 664.92 | 0.987 | 0.987 | 0.996 | 0.991 | combinatorial 0.987 | parametric_daqp 0.983, graph 0.913 | 5 | 0.998 |
| 7 | pop_097 | 20574 | 4822.21 | 1.27 | 0.186 | parametric_daqp 4984.05 | 0.957 | 0.957 | 0.962 | 0.995 | parametric_daqp 0.957 | combinatorial_graph 0.930, combinatorial 0.926 | 12 | 1.019 |
| 8 | masses4_N2 | 327 | 72.49 | 0.40 | 0.003 | combinatorial 80.14 | 0.901 | 0.901 | 0.884 | 1.019 | parametric_daqp 1.105 | parametric_daqp 1.105, graph 0.817 | 5 | 0.996 |
| 8 | masses4_N3 | 2954 | 1406.02 | 0.67 | 0.012 | combinatorial 1441.89 | 0.964 | 0.964 | 1.047 | 0.921 | parametric_daqp 1.440 | parametric_daqp 1.440 | 5 | 1.009 |
| 8 | masses4_N4 | 16342 | 11620.07 | 0.68 | 0.015 | combinatorial 13654.70 | 0.846 | 0.846 | 0.925 | 0.914 | parametric_daqp 1.427 | parametric_daqp 1.427 | 9 | 1.000 |
| 8 | pop_007 | 12235 | 2750.16 | 1.01 | 0.172 | parametric_daqp 3110.82 | 0.884 | 0.884 | 0.898 | 0.984 | parametric_daqp 0.884 | combinatorial 0.828, combinatorial_graph 0.807 | 4 | 0.997 |
| 8 | pop_010 | 36 | 5.42 | 0.48 | 0.030 | combinatorial_graph 5.29 | 1.021 | 1.019 | 1.040 | 0.982 | combinatorial_graph 1.021 | parametric_daqp 1.017, combinatorial 0.996 | 5 | 1.000 |
| 8 | pop_016 | 384 | 53.65 | 0.63 | 0.064 | combinatorial_graph 62.33 | 0.862 | 0.863 | 0.871 | 0.990 | combinatorial_graph 0.862 | parametric_daqp 0.853, combinatorial 0.845 | 5 | 0.997 |
| 8 | pop_027 | 1472 | 249.69 | 0.82 | 0.096 | parametric_daqp 282.13 | 0.886 | 0.886 | 0.876 | 1.011 | parametric_daqp 0.886 | combinatorial 0.881, combinatorial_graph 0.881 | 5 | 1.009 |
| 8 | pop_028 | 82118 | 21346.35 | 2.25 | 0.307 | parametric_daqp 25381.42 | 0.848 | 0.848 | 0.849 | 0.999 | parametric_daqp 0.848 |  | 6 | 1.001 |
| 8 | pop_061 | 33587 | 5688.29 | 4.47 | 0.151 | parametric_daqp 6784.94 | 0.820 | 0.820 | 0.809 | 1.013 | parametric_daqp 0.820 | combinatorial_graph 0.805, combinatorial 0.792 | 12 | 1.004 |
| 8 | pop_069 | 26 | 3.02 | 0.51 | 0.034 | combinatorial_graph 3.55 | 0.850 | 0.870 | 0.854 | 0.995 | combinatorial_graph 0.850 | parametric_daqp 0.850, combinatorial 0.835 | 5 | 0.998 |
| 8 | pop_090 | 438 | 68.43 | 0.72 | 0.075 | combinatorial_graph 76.86 | 0.892 | 0.893 | 0.897 | 0.994 | combinatorial_graph 0.892 | combinatorial 0.873, graph 0.835 | 5 | 0.999 |
| 8 | pop_098 | 269 | 37.65 | 0.69 | 0.171 | combinatorial_graph 41.35 | 0.908 | 0.910 | 0.930 | 0.977 | combinatorial_graph 0.908 | parametric_daqp 0.907, combinatorial 0.897 | 5 | 1.000 |
| 8 | rand_t8_x5_m20_s1 | 8737 | 1193.97 | 0.42 | 0.009 | combinatorial_graph 1390.10 | 0.857 | 0.857 | 0.868 | 0.988 | combinatorial_graph 0.857 | parametric_daqp 0.849, combinatorial 0.815 | 4 | 1.003 |
| 8 | rand_t8_x6_m18_s0 | 9378 | 1047.59 | 0.44 | 0.009 | combinatorial_graph 1260.68 | 0.832 | 0.832 | 0.844 | 0.986 | combinatorial_graph 0.832 | parametric_daqp 0.807 | 4 | 0.981 |
| 8 | rand_t8_x6_m24_s0 | 32476 | 5248.38 | 3.14 | 0.010 | parametric_daqp 6304.14 | 0.856 | 0.857 | 0.844 | 1.015 | parametric_daqp 0.856 | combinatorial_graph 0.855 | 9 | 0.998 |
| 10 | masses5_N3 | 5273 | 5575.39 | 0.84 | 0.011 | combinatorial 5626.01 | 0.989 | 0.989 | 1.083 | 0.913 | parametric_daqp 1.798 | parametric_daqp 1.798 | 9 | 1.000 |
| 10 | rand_t10_x5_m20_s0 | 6124 | 1023.32 | 0.50 | 0.002 | parametric_daqp 1441.45 | 0.709 | 0.709 | 0.786 | 0.902 | parametric_daqp 0.709 | graph 0.706, combinatorial 0.704 | 4 | 1.003 |
| 10 | rand_t10_x5_m20_s1 | 14849 | 3014.25 | 0.49 | 0.007 | combinatorial_graph 3314.21 | 0.911 | 0.911 | 0.929 | 0.980 | combinatorial_graph 0.911 | combinatorial 0.887, parametric_daqp 0.883 | 4 | 1.006 |
| 10 | rand_t10_x6_m24_s0 | 71221 | 16449.49 | 0.80 | 0.007 | combinatorial 20661.34 | 0.860 | 0.860 | 0.870 | 0.988 | combinatorial 0.860 | parametric_daqp 0.803, combinatorial_graph 0.802 | 12 | 0.998 |

pop_045 (not in the 111, with presolve, 59 regions for every solver): `mplcp` solve 0.98 ms, construction 0.63 ms; solve ratios graph 0.700, parametric_daqp 0.505, combinatorial_graph 0.391, combinatorial 0.127; end to end graph 0.787, parametric_daqp 0.627, combinatorial_graph 0.509, combinatorial 0.192; A/A 1.000 (5 tasks). `mplcp` is ahead of all four.

Target set (46), comparison (2):

| measure | at or below 1 | at or below 1.07 | below 0.93 | geometric mean | median |
|---|---:|---:|---:|---:|---:|
| solve only, now | 40 | 41 | 35 | 0.903 | 0.884 |
| end to end, now | 40 | 42 | 34 | 0.900 | 0.885 |
| goal status 5 (solve only) | 38 | 40 | 32 | 0.918 | 0.881 |

Target set (46), comparison (1) (`parametric_daqp` kept on the `masses` problems), solve only: at or below 1: 35 (GS5 35); at or below 1.07: 37 (37); below 0.93: 31 (29); geometric mean 0.943 (0.957); median 0.889 (0.895). End to end: 35, 38, 30, 0.939, 0.892.

Against goal status 5 the count at or below 1 against complete partitions rises from 38 to 40 of 46: masses4_N3 (1.047 to 0.964) and masses5_N3 (1.083 to 0.989) move below 1; pop_059 falls from 1.381 to 1.152 and masses4_N4 from 0.925 to 0.846. masses4_N3, masses5_N3 and masses4_N4 are the chain-guard change and pop_059 the set change; the rest of the target set moves by a median 0.991, which is cross-run noise. No re-timed problem is worse than its goal-status-5 ratio by more than 0.027 (inside the A/A and cross-run band).

### Cross-run, this run against goal status 5

| solver | problems | median now / GS5 | min | max |
|---|---:|---:|---|---|
| mplcp | 46 | 0.972 | 0.634 (pop_004) | 1.067 (pop_037) |
| parametric_daqp | 42 | 0.988 | 0.580 (rand_t10_x5_m20_s0) | 1.077 (rand_t6_x5_m20_s0) |
| combinatorial_graph | 28 | 0.990 | 0.588 (pop_004) | 1.041 (pop_037) |
| graph | 15 | 0.982 | 0.724 (rand_t10_x5_m20_s0) | 1.061 (rand_t6_x5_m20_s0) |
| combinatorial | 28 | 0.988 | 0.604 (pop_004) | 1.089 (pop_037) |
ratio (2) now / GS5: median 0.991, range 0.834 to 1.027; |change| above 0.07 on 6 of 46

## Combined standing (labelled)

The 46 re-timed problems come from this run; the other 65 keep their goal-status-4 ratios (stored competitor times, cross-run caveat above). The count mixes two methods: it is a standing, not one measurement. Comparison (1) is staler than (2), because the target set was chosen by ratio (2): masses3_N4 (1.005), masses5_N2 (1.209) and masses6_N2 (1.090) keep their stored (1) ratios, so the (1) counts are conservative. Solve-only ratios.

- comparison (1): at or below 1: 97 of 111 (GS5 97, GS4 83); at or below 1.07: 100 (GS5 100); below 0.93: 92 (GS5 90); geometric mean 0.658 (GS5 0.662, GS4 0.695); median 0.805 (GS5 0.805)
- comparison (2): at or below 1: 105 of 111 (GS5 103, GS4 87); at or below 1.07: 106 (GS5 105); below 0.93: 100 (GS5 97); geometric mean 0.638 (GS5 0.643, GS4 0.674); median 0.794 (GS5 0.796)

| params | problems | re-timed | median ratio (2) | GS5 median (2) | geometric mean (2) | GS5 geometric mean | above 1 (2) | GS5 above 1 | median ratio (1) | GS5 median (1) | worst problem (2) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 2 | 13 | 0 | 0.580 | 0.580 | 0.541 | 0.541 | 0 | 0 | 0.580 | 0.580 | dinv_N8 (0.71, geometric) |
| 3 | 5 | 0 | 0.560 | 0.560 | 0.487 | 0.487 | 0 | 0 | 0.560 | 0.560 | sys3x2_N6 (0.58, geometric) |
| 4 | 15 | 3 | 0.563 | 0.563 | 0.517 | 0.523 | 3 | 3 | 0.563 | 0.563 | pop_014 (1.21, parametric_daqp) |
| 5 | 11 | 2 | 0.512 | 0.512 | 0.256 | 0.256 | 0 | 0 | 0.512 | 0.512 | pop_083 (0.91, parametric_daqp) |
| 6 | 18 | 10 | 0.857 | 0.859 | 0.806 | 0.807 | 1 | 1 | 0.858 | 0.859 | pop_081 (1.21, parametric_daqp) |
| 7 | 15 | 12 | 0.884 | 0.877 | 0.884 | 0.888 | 1 | 1 | 0.884 | 0.877 | pop_021 (1.11, combinatorial_graph) |
| 8 | 20 | 15 | 0.857 | 0.869 | 0.860 | 0.870 | 1 | 2 | 0.860 | 0.869 | pop_010 (1.02, combinatorial_graph) |
| 10 | 7 | 4 | 0.886 | 0.886 | 0.855 | 0.883 | 0 | 1 | 0.886 | 0.886 | masses5_N3 (0.99, combinatorial) |
| 12 | 3 | 0 | 0.703 | 0.703 | 0.694 | 0.694 | 0 | 0 | 0.703 | 0.703 | masses6_N2 (0.76, combinatorial) |
| 14 | 2 | 0 | 0.601 | 0.601 | 0.593 | 0.593 | 0 | 0 | 0.732 | 0.732 | masses7_N2 (0.69, combinatorial) |
| 16 | 2 | 0 | 0.510 | 0.510 | 0.507 | 0.507 | 0 | 0 | 0.612 | 0.612 | masses8_N2 (0.56, combinatorial) |
| all | 111 | 46 | 0.794 | 0.796 | 0.638 | 0.643 | 6 | 8 | 0.805 | 0.805 | pop_014 (1.21, parametric_daqp) |

Cross-run noise on the standing: a single re-timed ratio moves by up to 0.07 to 0.10 between runs and by a median 0.01 (ratio (2) now over goal status 5: median 0.991). The count at or below 1 against complete partitions, 105 of 111, therefore holds to within the problems in the 0.93 to 1.07 band (re-timed: pop_010 1.021, masses4_N3 0.964, masses5_N3 0.989, pop_086 0.987, pop_097 0.957, pop_054 0.930; the 65 stored ratios carry the larger cross-run spread of goal status 4). The gain from 103 to 105 is two problems moving across 1 (masses4_N3, masses5_N3), both inside their cross-run band but with a code reason; the geometric mean change 0.643 to 0.638 is smaller than the A/A spread of one problem.

## Problems still above 1.0

| params | problem | regions | mplcp ms | best complete | solve ratio (2) | end-to-end ratio (2) | GS5 ratio (2) | A/A | verdict |
|---:|---|---:|---:|---|---:|---:|---:|---:|---|
| 4 | pop_014 | 19 | 0.46 | parametric_daqp | 1.215 | 1.098 | 1.184 | 1.002 | above |
| 6 | pop_081 | 4 | 0.08 | parametric_daqp | 1.206 | 1.034 | 1.194 | 1.013 | above |
| 4 | pop_059 | 52 | 1.30 | parametric_daqp | 1.152 | 1.106 | 1.381 | 1.000 | above |
| 4 | pop_009 | 63 | 1.84 | parametric_daqp | 1.116 | 1.091 | 1.127 | 1.003 | above |
| 7 | pop_021 | 679 | 81.01 | combinatorial_graph | 1.106 | 1.103 | 1.101 | 1.005 | above |
| 8 | pop_010 | 36 | 5.42 | combinatorial_graph | 1.021 | 1.019 | 1.040 | 1.000 | within noise |

Clearly above 1.07 (solve only, comparison (2)): **pop_014 1.215, pop_081 1.206 (rounding; end to end 1.03), pop_059 1.152, pop_009 1.116, pop_021 1.106**. End to end, with the shared construction added: pop_059 1.106, pop_021 1.103, pop_014 1.098, pop_009 1.091 (pop_081 1.034). Goal status 5 listed pop_059 1.38, pop_014 1.18, pop_009 1.13 and pop_021 1.10, so the four POP problems are unchanged except pop_059, which fell with the presolve's set change (reason-1 walks gone, 53 to 52 regions; `parametric_daqp` also drops, 1.32 to 1.12 ms, so the ratio falls only to 1.152). Within noise: pop_010 1.021. Against any solver (comparison (1)) the 14 problems above 1 are these plus the `masses` problems against `parametric_daqp`, which misses thin regions.

The presolve does not explain the remaining gap on these: it costs 0.03 ms of the 0.46 to 1.84 ms of the three 4-parameter problems (2% to 6%) and the same construction is paid by `parametric_daqp`. The gap sits in the search (census of goal status 5: neighbour search 33% to 51% of `mplcp`'s time against 2% to 13% for the winners' candidate tests; not re-profiled here).

## Nodes and load

Nodes (31): a002 (2), a005 (2), a011 (9), a012 (16), a013 (3), a014 (2), a017 (2), a019 (39), a020 (8), a021 (4), a022 (3), a023 (4), a025 (4), a029 (12), a030 (3), a031 (22), a034 (24), a036 (9), a039 (6), a040 (8), a042 (7), a043 (5), a044 (3), a045 (6), a047 (12), a048 (6), a051 (6), a053 (6), a054 (3), a055 (9), a056 (15)
Load average at task start and end: median 69, range 42 to 117
