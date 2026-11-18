# mplcp against the best other solver, seventh measurement (main 59fdbce8)

Measurement only, no solver change. Question: where does `mplcp` stand against the other complete-partition solvers after three merged speedups since goal status 6 (main b5aec56a): the box-chain thin repair (`mplcp_chain_thin.md`), the chain skip for builds with fewer than 3.667 nt live rows (`mplcp_chain_skip.md`) and the clip and build buffer reuse (`mplcp_alloc_cut.md`). Same method as goal status 6, with 17 more problems re-timed (those the three changes touched), so 63 of the 111 problems are measured in this run and 48 keep their goal-status-4 ratios.

## Full CI on 59fdbce8

Built in a private node-local directory (job `gs7-tests-build` 46148304, 8 CPUs, gate profile, default features, 2 min 59 s; the shared Lustre target dir of `ci_build.sh` was not used, it is exposed to the stalls), `bench/problems*` copied next to the sources. 22 test binaries, 251 tests, one 1-CPU task per test (`--exact --test-threads=1`, array 46148515): **243 passed, 0 failed, 8 ignored**. The 8 ignored are the slow tier (ignored by its own `slow_tests` gate); that tier was not run. All 251 tasks finished, so the slow `pl_wnn` rule did not come into play. The `lp_census` feature check (`cargo check --features lp_census --examples`) passed. Scripts: `bench/goal_status_7/tests_build.sbatch` and `tests_task.sbatch`; summary by `bench/alloc_cut/tests_sum.py`.

## Method

- **Same as goal status 6** (see `mplcp_goal_status_6.md`): serial, 1 CPU, `--mem=1900M`, limit 10 min, partition cpu, `--exclude=a420`. Problems with `mplcp` at or below 5 s: one task per (problem, alternation) running `mplcp`, an `mplcp` copy (A/A) and the competitors once each in shuffled order; repetitions 1 warm-up then 3 (1 to 5 s), 7 (4 ms to 1 s), 51 (0.2 to 4 ms), 301 below; 5 alternations (4 for the 1 to 5 s problems). Problems above 5 s (pop_028, pop_061, pop_097, rand_t8_x6_m24_s0, rand_t10_x6_m24_s0, masses4_N4, masses5_N3, and now pop_047 and pop_091): one task per (problem, alternation, pair), pairs (`mplcp`, `mplcp` copy) and (`mplcp`, each competitor), 2 timed solves after the warm-up, 3 alternations. The ratio of a problem against X is the median over its tasks of `mplcp` / X; the best other is the X with the largest ratio ((2) leaves `parametric_daqp` out on the `masses` problems, (1) keeps it); end to end adds the per-task median construction time c to both sides. The standing uses solve-only ratios.
- **Pair order:** `time_task.py` reverses a two-label pair on odd alternations, but this run (like goal status 6) still seeded the base shuffle with the alternation, so reversing a per-alternation random shuffle does not balance the order: 12 of 27 pair groups ran the same order in every alternation. It is harmless here (A/A median 1.001 for earlier against later over 289 tasks). The script now seeds the base shuffle without the alternation (the fix is in `bench/goal_status_7/time_task.py`, not used in this run).
- **Target set, 63 problems timed here (and pop_045, outside the 111):**
  - the 46 problems of goal status 6, with its competitors, repetitions and alternations;
  - 17 added problems that the three changes touched and goal status 6 did not re-time. Fifteen are the problems of the 111 where the chain skip fires at T = 3.667 in the fire table of `mplcp_chain_skip.md`: pop_005, pop_011, pop_030, pop_046, pop_047, pop_076, pop_084, pop_091, rand_t8_x5_m15_s0, rand_t10_x5_m15_s0, rand_t10_x6_m18_s0, rand_t12_x5_m15_s0, rand_t12_x5_m20_s0, rand_t14_x5_m15_s0, rand_t16_x5_m15_s0 (pop_005, pop_047, pop_091 and rand_t8_x5_m15_s0 fire on under 0.2% of builds). Two are the `masses` problems that the chain-thin timing sped up and goal status 6 did not re-time: masses3_N4 (0.94) and masses5_N2 (0.96). The fire-table problems outside the 111 (rand_t20 and rand_t30, 4 problems) were not timed.
  - **Competitors of the added problems:** the goal-status-4 best other solvers (1) and (2); where the goal-status-4 ratio was above 0.85, `parametric_daqp`, `graph` and `combinatorial_graph` are added (for the two masses problems `combinatorial` and `graph`), so a closer reference is not missed. 11 of the 17 have a single competitor (pop_046, pop_030, pop_047, pop_091, pop_076, rand_t8_x5_m15, rand_t10_x5_m15, rand_t12_x5_m15, rand_t12_x5_m20, rand_t14, rand_t16); their ratios are 0.36 to 0.79, so an untimed better reference could change a figure but would need to be 25% or more faster than the stored winner to change a standing count.
- **Binary:** `examples/alg_time` (release, fat LTO) from main 59fdbce8 through the pipeline (`sbatch -J gs7-build build_job.sbatch`, job 46148305, node a014, 2 min 4 s), cache key `src-c5ccdeb38315-lock-24169624-ex-d0d37f264d5a-env-82413aace334`, md5 f910f3dc01ac1c4f0e7f0a9d3e9aa762. It is a different build route from goal status 6 (`build.sbatch`), so the md5 differs by construction.
- **Tasks:** 343 (array 46148516: 262 short tasks; array 46148581: 81 pair tasks), all COMPLETED. All 343 task records are present with every expected label, positive times and no failures; the longest task took 3 min 19 s of the 10 min limit. pop_091 (145,023 regions) fits in 1900M.
- **Scripts and raw data:** `bench/goal_status_7/` (`mk_manifest.py`, `man_short.txt`, `man_long.txt`, `time_task.py`, `time.sbatch`, tests scripts), analysis `bench/goal_status_7.py`, raw task records and report `bench/results/mplcp_goal_status_7_raw/`, working directory `~/rpopt/gs7` on Negishi.

## What is re-timed and what is carried over

- **Re-timed in this run (63 of 111):** the 46 of goal status 6 and the 17 added. These ratios are measured now.
- **Carried over (48 of 111):** the goal-status-4 stored ratios of the problems not timed here (mostly 2 to 5 parameters, the masses2 family, masses3_N5 to N7, masses6_N2 to masses8_N2). They do not include the three changes: chain thin and chain skip act on 6 or more parameters (a 2 to 5 parameter problem cannot change from them), and the alloc-cut effect on the carried problems is not measured.
- Comparison with goal status 6 is the 46 problems both runs timed (`now / before`); for the 17 added, "before" is the goal-status-4 ratio.

## Caveats

- **Cross-run noise** as in goal status 6: the same code on other nodes moves a single ratio by up to 0.07 to 0.10. Against goal status 6 the competitors moved a median 0.994 to 0.999 and `mplcp` 0.977 (the three changes). Nodes were loaded (median load 57, range 15 to 100).
- **A/A over the 63 problems:** per-problem medians: solve median 0.999, range 0.983 (masses3_N3) to 1.028 (pop_086); none outside 0.95 to 1.05. Single tasks range 0.865 to 1.121 (3.8% of the tasks lie outside 0.95 to 1.05), so a problem with few tasks can move by more than its median A/A. Ratios from 0.93 to 1.07 are "within noise".
- pop_081 (4 regions, 0.06 ms) is rounded to 0.01 ms by `alg_time`; its solve ratio 0.824 is about one unit; end to end it is 0.989.
- `parametric_daqp` misses thin regions on the `masses` problems, so (2) is the reference there; it also returns fewer regions than `mplcp` on other problems. 43 solver counts differ from `mplcp`'s on the same problem (mostly `parametric_daqp`; `graph` and `combinatorial` on masses3_N4, masses4_N2, masses4_N3, masses4_N4, masses5_N2, masses5_N3, pop_005, pop_076, rand_t10_x6_m18_s0). The ratios use the same timed solves, so no standing count changes if these are discounted.

## Region counts against goal status 6

159 solver-problem pairs compared on the 46 problems, 0 differ. No solver returned different counts across the tasks of one problem. pop_045: 59 regions for all five solvers. masses4_N4 keeps 16,342.

## Result: the 46 problems of goal status 6

Ratio = `mplcp` / best other. "before" is the goal-status-6 solve ratio (2); "now / before" below 1 is an improvement.

| params | problem | regions | mplcp solve ms | load ms | best other (2), solve ms | solve ratio (2) | end-to-end ratio (2) | before (source) | now / before | best other (1), ratio (1) | other competitors (solve ratio) | tasks | A/A |
|---:|---|---:|---:|---:|---|---:|---:|---:|---:|---|---:|---|---:|
| 4 | pop_009 | 63 | 1.70 | 0.51 | parametric_daqp 1.59 | 1.069 | 1.054 | 1.116 (GS6) | 0.958 | parametric_daqp 1.069 |  | 5 | 0.998 |
| 4 | pop_014 | 19 | 0.43 | 0.60 | parametric_daqp 0.38 | 1.145 | 1.056 | 1.215 (GS6) | 0.943 | parametric_daqp 1.145 |  | 5 | 0.991 |
| 4 | pop_059 | 52 | 1.21 | 0.46 | parametric_daqp 1.10 | 1.095 | 1.069 | 1.152 (GS6) | 0.951 | parametric_daqp 1.095 | combinatorial_graph 1.053 | 5 | 0.998 |
| 5 | pop_012 | 1047 | 55.71 | 0.55 | graph 64.97 | 0.860 | 0.861 | 0.873 (GS6) | 0.985 | graph 0.860 | parametric_daqp 0.823 | 5 | 0.994 |
| 5 | pop_083 | 13266 | 943.77 | 0.99 | parametric_daqp 1059.73 | 0.891 | 0.891 | 0.908 (GS6) | 0.981 | parametric_daqp 0.891 |  | 4 | 0.999 |
| 6 | masses3_N2 | 169 | 16.10 | 0.36 | graph 18.52 | 0.865 | 0.868 | 0.923 (GS6) | 0.938 | parametric_daqp 0.948 | parametric_daqp 0.948, combinatorial 0.851 | 5 | 1.004 |
| 6 | masses3_N3 | 955 | 139.05 | 0.40 | graph 175.36 | 0.794 | 0.795 | 0.857 (GS6) | 0.927 | parametric_daqp 0.908 | parametric_daqp 0.908, combinatorial 0.785 | 5 | 0.983 |
| 6 | pop_017 | 4142 | 399.47 | 0.67 | parametric_daqp 435.53 | 0.917 | 0.918 | 0.923 (GS6) | 0.994 | parametric_daqp 0.917 | graph 0.854, combinatorial 0.830 | 5 | 0.994 |
| 6 | pop_025 | 5441 | 602.44 | 0.78 | parametric_daqp 695.09 | 0.865 | 0.865 | 0.878 (GS6) | 0.985 | parametric_daqp 0.865 | combinatorial_graph 0.831 | 5 | 0.997 |
| 6 | pop_049 | 9341 | 1114.01 | 1.23 | graph 1294.09 | 0.863 | 0.863 | 0.857 (GS6) | 1.007 | graph 0.863 |  | 4 | 1.009 |
| 6 | pop_053 | 2441 | 195.15 | 0.79 | graph 228.15 | 0.855 | 0.856 | 0.859 (GS6) | 0.996 | graph 0.855 |  | 5 | 0.997 |
| 6 | pop_081 | 4 | 0.06 | 0.99 | parametric_daqp 0.07 | 0.824 | 0.989 | 1.206 (GS6) | 0.683 | parametric_daqp 0.824 |  | 5 | 1.000 |
| 6 | rand_t6_x5_m20_s0 | 1774 | 134.03 | 0.39 | graph 160.09 | 0.836 | 0.837 | 0.820 (GS6) | 1.020 | graph 0.836 | parametric_daqp 0.827 | 5 | 0.995 |
| 6 | rand_t6_x5_m20_s1 | 5063 | 444.84 | 0.40 | combinatorial_graph 523.32 | 0.848 | 0.848 | 0.857 (GS6) | 0.990 | combinatorial_graph 0.848 | parametric_daqp 0.823, graph 0.802 | 5 | 1.000 |
| 6 | rand_t6_x6_m24_s0 | 17134 | 1824.25 | 0.42 | parametric_daqp 2192.84 | 0.832 | 0.832 | 0.844 (GS6) | 0.986 | parametric_daqp 0.832 | combinatorial_graph 0.811 | 4 | 0.997 |
| 7 | pop_004 | 247 | 11.65 | 0.63 | parametric_daqp 14.89 | 0.782 | 0.791 | 0.803 (GS6) | 0.974 | parametric_daqp 0.782 | combinatorial_graph 0.775, combinatorial 0.769 | 5 | 1.004 |
| 7 | pop_021 | 679 | 80.96 | 0.56 | combinatorial_graph 71.88 | 1.126 | 1.125 | 1.106 (GS6) | 1.018 | combinatorial_graph 1.126 | parametric_daqp 1.108, combinatorial 1.079 | 5 | 1.003 |
| 7 | pop_037 | 18615 | 2318.29 | 1.09 | parametric_daqp 2536.38 | 0.912 | 0.912 | 0.896 (GS6) | 1.018 | parametric_daqp 0.912 | combinatorial_graph 0.895, combinatorial 0.824 | 4 | 1.003 |
| 7 | pop_054 | 20 | 1.06 | 0.50 | combinatorial_graph 1.42 | 0.743 | 0.807 | 0.930 (GS6) | 0.799 | combinatorial_graph 0.743 | parametric_daqp 0.739 | 5 | 1.019 |
| 7 | pop_056 | 107 | 4.36 | 0.54 | parametric_daqp 6.36 | 0.684 | 0.708 | 0.774 (GS6) | 0.884 | parametric_daqp 0.684 | combinatorial_graph 0.678, combinatorial 0.662 | 5 | 1.002 |
| 7 | pop_065 | 1089 | 122.01 | 0.67 | combinatorial 131.99 | 0.917 | 0.918 | 0.909 (GS6) | 1.009 | combinatorial 0.917 | graph 0.912, combinatorial_graph 0.912 | 5 | 0.999 |
| 7 | pop_068 | 86 | 4.29 | 0.61 | parametric_daqp 5.58 | 0.770 | 0.792 | 0.808 (GS6) | 0.953 | parametric_daqp 0.770 | combinatorial_graph 0.766, combinatorial 0.740 | 5 | 1.004 |
| 7 | pop_073 | 23 | 1.35 | 0.45 | combinatorial_graph 1.89 | 0.718 | 0.774 | 0.919 (GS6) | 0.781 | combinatorial_graph 0.718 | parametric_daqp 0.717, combinatorial 0.699 | 5 | 0.998 |
| 7 | pop_080 | 273 | 19.46 | 0.52 | combinatorial_graph 22.61 | 0.860 | 0.863 | 0.853 (GS6) | 1.008 | combinatorial_graph 0.860 | graph 0.854, parametric_daqp 0.846 | 5 | 1.005 |
| 7 | pop_085 | 121 | 5.75 | 0.57 | combinatorial_graph 7.06 | 0.814 | 0.828 | 0.884 (GS6) | 0.920 | combinatorial_graph 0.814 | parametric_daqp 0.796, graph 0.765 | 5 | 0.998 |
| 7 | pop_086 | 3625 | 676.46 | 0.76 | parametric_daqp 668.83 | 1.014 | 1.014 | 0.987 (GS6) | 1.027 | parametric_daqp 1.014 | combinatorial 1.007, graph 0.944 | 5 | 1.028 |
| 7 | pop_097 | 20574 | 4806.51 | 1.17 | parametric_daqp 4994.37 | 0.964 | 0.964 | 0.957 (GS6) | 1.008 | parametric_daqp 0.964 | combinatorial 0.946, combinatorial_graph 0.910 | 12 | 1.001 |
| 8 | masses4_N2 | 327 | 69.14 | 0.44 | combinatorial 83.13 | 0.832 | 0.833 | 0.901 (GS6) | 0.923 | parametric_daqp 1.011 | parametric_daqp 1.011, graph 0.757 | 5 | 0.994 |
| 8 | masses4_N3 | 2954 | 1230.57 | 0.54 | combinatorial 1380.28 | 0.887 | 0.887 | 0.964 (GS6) | 0.920 | parametric_daqp 1.272 | parametric_daqp 1.272 | 5 | 1.004 |
| 8 | masses4_N4 | 16342 | 10450.01 | 2.24 | combinatorial 13630.85 | 0.764 | 0.764 | 0.846 (GS6) | 0.903 | parametric_daqp 1.300 | parametric_daqp 1.300 | 9 | 1.001 |
| 8 | pop_007 | 12235 | 2810.64 | 1.17 | parametric_daqp 3147.33 | 0.891 | 0.891 | 0.884 (GS6) | 1.008 | parametric_daqp 0.891 | combinatorial 0.843, combinatorial_graph 0.813 | 4 | 0.993 |
| 8 | pop_010 | 36 | 6.84 | 0.57 | parametric_daqp 6.43 | 1.039 | 1.035 | 1.021 (GS6) | 1.018 | parametric_daqp 1.039 | combinatorial_graph 1.035, combinatorial 1.019 | 5 | 0.996 |
| 8 | pop_016 | 384 | 56.35 | 0.67 | combinatorial 63.36 | 0.889 | 0.891 | 0.862 (GS6) | 1.032 | combinatorial 0.889 | combinatorial_graph 0.886, parametric_daqp 0.870 | 5 | 1.006 |
| 8 | pop_027 | 1472 | 253.53 | 1.17 | parametric_daqp 284.56 | 0.891 | 0.891 | 0.886 (GS6) | 1.006 | parametric_daqp 0.891 | combinatorial_graph 0.890, combinatorial 0.888 | 5 | 1.006 |
| 8 | pop_028 | 82118 | 21492.38 | 3.41 | parametric_daqp 25400.46 | 0.844 | 0.844 | 0.848 (GS6) | 0.995 | parametric_daqp 0.844 |  | 6 | 0.997 |
| 8 | pop_061 | 33587 | 5331.57 | 0.99 | parametric_daqp 6644.02 | 0.803 | 0.803 | 0.820 (GS6) | 0.980 | parametric_daqp 0.803 | combinatorial 0.773, combinatorial_graph 0.715 | 12 | 0.993 |
| 8 | pop_069 | 26 | 3.08 | 0.59 | combinatorial_graph 3.54 | 0.870 | 0.886 | 0.850 (GS6) | 1.024 | combinatorial_graph 0.870 | parametric_daqp 0.867, combinatorial 0.852 | 5 | 1.002 |
| 8 | pop_090 | 438 | 70.59 | 0.77 | combinatorial_graph 77.55 | 0.911 | 0.912 | 0.892 (GS6) | 1.021 | combinatorial_graph 0.911 | combinatorial 0.888, graph 0.862 | 5 | 0.999 |
| 8 | pop_098 | 269 | 36.73 | 0.75 | combinatorial_graph 40.98 | 0.897 | 0.899 | 0.908 (GS6) | 0.988 | combinatorial_graph 0.897 | parametric_daqp 0.894, combinatorial 0.887 | 5 | 1.002 |
| 8 | rand_t8_x5_m20_s1 | 8737 | 1303.56 | 0.44 | combinatorial_graph 1405.92 | 0.911 | 0.911 | 0.857 (GS6) | 1.063 | combinatorial_graph 0.911 | parametric_daqp 0.863, combinatorial 0.851 | 4 | 1.006 |
| 8 | rand_t8_x6_m18_s0 | 9378 | 1155.76 | 0.46 | combinatorial_graph 1325.51 | 0.872 | 0.872 | 0.832 (GS6) | 1.048 | combinatorial_graph 0.872 | parametric_daqp 0.831 | 4 | 0.993 |
| 8 | rand_t8_x6_m24_s0 | 32476 | 5173.39 | 0.60 | combinatorial_graph 6097.94 | 0.850 | 0.850 | 0.856 (GS6) | 0.993 | combinatorial_graph 0.850 | parametric_daqp 0.835 | 9 | 1.002 |
| 10 | masses5_N3 | 5273 | 5201.95 | 0.76 | combinatorial 5623.39 | 0.928 | 0.928 | 0.989 (GS6) | 0.938 | parametric_daqp 1.660 | parametric_daqp 1.660 | 9 | 1.003 |
| 10 | rand_t10_x5_m20_s0 | 6124 | 1106.61 | 0.48 | parametric_daqp 1468.38 | 0.754 | 0.754 | 0.709 (GS6) | 1.064 | parametric_daqp 0.754 | graph 0.751, combinatorial 0.750 | 4 | 0.993 |
| 10 | rand_t10_x5_m20_s1 | 14849 | 3228.15 | 0.56 | combinatorial_graph 3385.58 | 0.954 | 0.954 | 0.911 (GS6) | 1.047 | combinatorial_graph 0.954 | combinatorial 0.936, parametric_daqp 0.923 | 4 | 0.996 |
| 10 | rand_t10_x6_m24_s0 | 71221 | 16398.39 | 2.05 | parametric_daqp 20301.17 | 0.833 | 0.833 | 0.860 (GS6) | 0.969 | parametric_daqp 0.833 | combinatorial_graph 0.820, combinatorial 0.794 | 12 | 0.998 |

## Result: the 17 added problems

"before" is the stored goal-status-4 ratio (2).

| params | problem | regions | mplcp solve ms | load ms | best other (2), solve ms | solve ratio (2) | end-to-end ratio (2) | before (source) | now / before | best other (1), ratio (1) | other competitors (solve ratio) | tasks | A/A |
|---:|---|---:|---:|---:|---|---:|---:|---:|---:|---|---:|---|---:|
| 6 | masses3_N4 | 3643 | 774.65 | 0.55 | graph 1053.42 | 0.730 | 0.730 | 0.898 (GS4) | 0.813 | parametric_daqp 0.824 | parametric_daqp 0.824, combinatorial 0.679 | 5 | 1.004 |
| 6 | pop_011 | 397 | 20.49 | 0.52 | graph 25.94 | 0.788 | 0.792 | 0.898 (GS4) | 0.877 | graph 0.788 | parametric_daqp 0.690, combinatorial_graph 0.634 | 5 | 0.992 |
| 6 | pop_046 | 24 | 0.53 | 0.39 | graph 0.95 | 0.555 | 0.687 | 0.584 (GS4) | 0.951 | graph 0.555 |  | 5 | 1.000 |
| 6 | pop_084 | 665 | 33.58 | 0.53 | parametric_daqp 41.26 | 0.813 | 0.816 | 0.900 (GS4) | 0.904 | parametric_daqp 0.813 | graph 0.797, combinatorial_graph 0.712 | 5 | 0.998 |
| 7 | pop_005 | 10289 | 1786.33 | 1.61 | graph 2284.41 | 0.784 | 0.784 | 0.879 (GS4) | 0.892 | graph 0.784 | parametric_daqp 0.623, combinatorial_graph 0.450 | 4 | 1.008 |
| 7 | pop_030 | 286 | 17.93 | 1.22 | graph 23.40 | 0.759 | 0.771 | 0.824 (GS4) | 0.921 | graph 0.759 |  | 5 | 1.004 |
| 7 | pop_091 | 145023 | 27057.32 | 1.62 | parametric_daqp 35150.02 | 0.771 | 0.771 | 0.794 (GS4) | 0.971 | parametric_daqp 0.771 |  | 6 | 0.992 |
| 8 | pop_047 | 48144 | 10012.04 | 2.40 | parametric_daqp 16724.49 | 0.601 | 0.601 | 0.737 (GS4) | 0.816 | parametric_daqp 0.601 |  | 6 | 0.995 |
| 8 | pop_076 | 15008 | 2013.78 | 1.00 | combinatorial 2541.94 | 0.793 | 0.793 | 0.755 (GS4) | 1.050 | combinatorial 0.793 |  | 4 | 1.004 |
| 8 | rand_t8_x5_m15_s0 | 1035 | 83.50 | 0.46 | parametric_daqp 121.77 | 0.688 | 0.693 | 0.805 (GS4) | 0.855 | parametric_daqp 0.688 |  | 5 | 0.996 |
| 10 | masses5_N2 | 373 | 141.88 | 0.42 | combinatorial 184.69 | 0.771 | 0.771 | 0.894 (GS4) | 0.862 | parametric_daqp 1.043 | parametric_daqp 1.043, graph 0.648 | 5 | 0.999 |
| 10 | rand_t10_x5_m15_s0 | 1859 | 246.13 | 0.41 | parametric_daqp 371.80 | 0.661 | 0.662 | 0.771 (GS4) | 0.857 | parametric_daqp 0.661 |  | 5 | 0.998 |
| 10 | rand_t10_x6_m18_s0 | 15312 | 2346.74 | 0.53 | parametric_daqp 3168.19 | 0.740 | 0.740 | 0.886 (GS4) | 0.835 | parametric_daqp 0.740 | combinatorial_graph 0.715, graph 0.703 | 4 | 0.995 |
| 12 | rand_t12_x5_m15_s0 | 1012 | 144.01 | 0.52 | graph 295.67 | 0.488 | 0.489 | 0.626 (GS4) | 0.779 | graph 0.488 |  | 5 | 1.005 |
| 12 | rand_t12_x5_m20_s0 | 6143 | 1314.61 | 0.57 | parametric_daqp 2154.58 | 0.611 | 0.611 | 0.703 (GS4) | 0.869 | parametric_daqp 0.611 |  | 4 | 1.002 |
| 14 | rand_t14_x5_m15_s0 | 2470 | 500.83 | 0.68 | graph 1247.89 | 0.403 | 0.404 | 0.507 (GS4) | 0.796 | graph 0.403 |  | 5 | 1.003 |
| 16 | rand_t16_x5_m15_s0 | 1876 | 460.13 | 0.74 | graph 1272.81 | 0.362 | 0.363 | 0.458 (GS4) | 0.791 | graph 0.362 |  | 5 | 1.002 |

pop_045 (outside the 111, 59 regions for every solver): `mplcp` solve 0.94 ms; solve ratios graph 0.670, parametric_daqp 0.487, combinatorial_graph 0.374, combinatorial 0.121; end to end 0.768, 0.615, 0.495, 0.185; A/A 1.010. `mplcp` is ahead of all four.

Target set (46), comparison (2), solve only: at or below 1: 40 (goal status 6: 40); below 0.93: 38 (35); geometric mean 0.875 (0.903); median 0.865 (0.884). End to end: 40 at or below 1, geometric mean 0.881. Comparison (1): 36 at or below 1 (35), geometric mean 0.912 (0.943). The 17 added: all 17 at or below 1 and below 0.93 against complete solvers (geometric mean 0.649, goal status 4: 0.746); 16 against any solver (masses5_N2 1.043 against `parametric_daqp`, which misses thin regions there).

## Combined standing (labelled)

63 re-timed problems from this run, 48 from goal status 4 (cross-run caveat above); a standing, not one measurement. Solve-only ratios.

- comparison (2), against complete-partition solvers: at or below 1: **105 of 111** (goal status 6: 105, goal status 4: 87); at or below 1.07: 108 (106); below 0.93: 103 (100); geometric mean **0.617** (0.638, 0.674); median 0.754 (0.794).
- comparison (1), against any solver: at or below 1: **99 of 111** (97, 83); at or below 1.07: 104 (100); below 0.93: 95 (92); geometric mean **0.635** (0.658, 0.695); median 0.770 (0.805).

The count against complete solvers stays at 105 because two moves cancel: pop_081 crosses below 1 (1.206 to 0.824; 0.989 end to end) and pop_086 crosses above (0.987 to 1.014, A/A 1.028, within noise; against the copy's times 0.984, so 105 holds to plus or minus 1). The geometric mean falls from 0.638 to 0.617, but about 62% of that drop comes from the 17 added rows, whose "before" is the goal-status-4 ratio and so includes everything merged since goal status 4; the 46 problems both runs timed account for the rest (geometric mean 0.903 to 0.875 on those). The 11 single-competitor added rows may make the geometric mean slightly optimistic (the worst of them, pop_076, is 0.793).

| params | problems | re-timed | median ratio (2) | GS6 median (2) | geometric mean (2) | GS6 geometric mean | above 1 (2) | GS6 above 1 | median ratio (1) | GS6 median (1) | worst problem (2) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 2 | 13 | 0 | 0.580 | 0.580 | 0.541 | 0.541 | 0 | 0 | 0.580 | 0.580 | dinv_N8 (0.71, geometric) |
| 3 | 5 | 0 | 0.560 | 0.560 | 0.487 | 0.487 | 0 | 0 | 0.560 | 0.560 | sys3x2_N6 (0.58, geometric) |
| 4 | 15 | 3 | 0.563 | 0.563 | 0.512 | 0.517 | 3 | 3 | 0.563 | 0.563 | pop_014 (1.15, parametric_daqp) |
| 5 | 11 | 2 | 0.512 | 0.512 | 0.255 | 0.256 | 0 | 0 | 0.512 | 0.512 | pop_083 (0.89, parametric_daqp) |
| 6 | 18 | 14 | 0.818 | 0.857 | 0.761 | 0.806 | 0 | 1 | 0.828 | 0.858 | pop_017 (0.92, parametric_daqp) |
| 7 | 15 | 15 | 0.784 | 0.884 | 0.833 | 0.884 | 2 | 1 | 0.784 | 0.884 | pop_021 (1.13, combinatorial_graph) |
| 8 | 20 | 18 | 0.871 | 0.857 | 0.843 | 0.860 | 1 | 1 | 0.883 | 0.859 | pop_010 (1.04, parametric_daqp) |
| 10 | 7 | 7 | 0.771 | 0.886 | 0.800 | 0.856 | 0 | 0 | 0.833 | 0.886 | rand_t10_x5_m20_s1 (0.95, combinatorial_graph) |
| 12 | 3 | 2 | 0.611 | 0.703 | 0.609 | 0.694 | 0 | 0 | 0.611 | 0.703 | masses6_N2 (0.76, combinatorial) |
| 14 | 2 | 1 | 0.549 | 0.601 | 0.529 | 0.593 | 0 | 0 | 0.681 | 0.732 | masses7_N2 (0.69, combinatorial) |
| 16 | 2 | 1 | 0.462 | 0.510 | 0.451 | 0.507 | 0 | 0 | 0.564 | 0.612 | masses8_N2 (0.56, combinatorial) |
| all | 111 | 63 | 0.754 | 0.794 | 0.617 | 0.638 | 6 | 6 | 0.770 | 0.805 | pop_014 (1.15, parametric_daqp) |

### Problems above 1 (2)

| params | problem | regions | mplcp ms | best complete | solve ratio (2) | end-to-end ratio (2) | GS6 ratio (2) | A/A | verdict |
|---:|---|---:|---:|---|---:|---:|---:|---:|---|
| 4 | pop_014 | 19 | 0.43 | parametric_daqp | 1.145 | 1.056 | 1.215 (GS6) | 0.991 | above |
| 7 | pop_021 | 679 | 80.96 | combinatorial_graph | 1.126 | 1.125 | 1.106 (GS6) | 1.003 | above |
| 4 | pop_059 | 52 | 1.21 | parametric_daqp | 1.095 | 1.069 | 1.152 (GS6) | 0.998 | above |
| 4 | pop_009 | 63 | 1.70 | parametric_daqp | 1.069 | 1.054 | 1.116 (GS6) | 0.998 | within noise |
| 8 | pop_010 | 36 | 6.84 | parametric_daqp | 1.039 | 1.035 | 1.021 (GS6) | 0.996 | within noise |
| 7 | pop_086 | 3625 | 676.46 | parametric_daqp | 1.014 | 1.014 | 0.987 (GS6) | 1.028 | within noise |

Above 1.07 (solve only, comparison (2)): **pop_014 1.145, pop_021 1.126, pop_059 1.095**; end to end pop_021 1.125, pop_059 1.069, pop_014 1.056. Within noise (1.0 to 1.07): pop_009 1.069 (1.116 before), pop_010 1.039, pop_086 1.014. pop_081 (1.206) is gone. The other problems at or above 0.93: pop_097 0.964, rand_t10_x5_m20_s1 0.954. Against any solver (comparison (1)) the 12 problems above 1 are the six above and the `masses` problems against `parametric_daqp` (masses5_N3 1.66, masses4_N4 1.30, masses4_N3 1.27, masses6_N2 1.09 carried over, masses5_N2 1.04, masses4_N2 1.01), which misses thin regions there.

## Which problems changed since goal status 6

Ratio (2) now over goal status 6, over the 46: median 0.989, range 0.683 to 1.064. Moves of 0.07 or more are all downward and all have a code reason:

| problem | before | now | now / before | cause |
|---|---:|---:|---:|---|
| pop_081 | 1.206 | 0.824 | 0.683 | chain skip (fires on every build; its report predicted 0.70) |
| pop_073 | 0.919 | 0.718 | 0.781 | chain skip (predicted 0.77) |
| pop_054 | 0.930 | 0.743 | 0.799 | chain skip (predicted 0.79) |
| pop_056 | 0.774 | 0.684 | 0.884 | chain skip |
| masses4_N4 | 0.846 | 0.764 | 0.903 | chain thin (0.916 in its own timing) |
| pop_085 | 0.884 | 0.814 | 0.920 | chain skip |
| masses4_N3 | 0.964 | 0.887 | 0.920 | chain thin (0.904) |
| masses4_N2 | 0.901 | 0.832 | 0.923 | chain thin (0.923) |
| masses3_N3 | 0.857 | 0.794 | 0.927 | chain thin |

Smaller moves down (0.04 to 0.07): masses3_N2 0.938, masses5_N3 0.938 (0.951 in its own timing), pop_014 0.943, pop_059 0.951, pop_009 0.958 (these three are the alloc-cut problems; 0.94 expected) and pop_068 0.953 (chain skip). The added masses problems move 0.813 (masses3_N4) and 0.862 (masses5_N2) against stored goal-status-4 ratios (chain thin predicted 0.94 and 0.96, so part is the older reference). The chain-skip fire problems of the added set move 0.78 to 0.97 against goal status 4 (its report predicted 0.87 to 0.96 on rand_t12 to t30); these also carry the cross-run difference to goal status 4. The small chain-skip losses its report predicted (pop_030, rand_t10_x5_m15, rand_t10_x6_m18) do not show against the goal-status-4 ratios (0.921, 0.857, 0.835 of them), and no re-timing of the same problem against goal status 6 exists for them.

**Moves up, most likely a node effect (a009); a regression is not excluded until the paired check:** rand_t10_x5_m20_s0 1.064 (0.709 to 0.754), rand_t8_x5_m20_s1 1.063 (0.857 to 0.911), rand_t8_x6_m18_s0 1.048, rand_t10_x5_m20_s1 1.047. The `mplcp` solve time is 1.07 to 1.10 times its goal-status-6 time on them (1.081, 1.092, 1.103, 1.071), but all 16 tasks of the four ran on node a009 at load 86 to 96 (goal status 6: a055 and a056 at load 50 to 63), and the competitors rose 1.02 to 1.06 on these four too (0.994 to 0.999 is the 46-problem median), so the net rise of the ratio is 4.7% to 6.4%. Per-task A/A on a009 ranges 0.957 to 1.084, wider than the effect. Goal status 6 had one task of rand_t8_x6_m18_s0 on a loaded node (a013, load 117): `mplcp` 1151 ms, ratio 0.876; goal status 7 gives 1156 ms and 0.872. Sister problems elsewhere did not rise (rand_t8_x6_m24_s0 0.993, rand_t10_x6_m24_s0 0.969, rand_t6 0.99 to 1.02). Each of the three changes was paired neutral on these problems in its own notes: chain skip at T = 3.667 (n = 9) 1.004, 1.001, 0.998, 0.998 (`mplcp_chain_skip.md` lines 142, 143, 159, 160; the skip fires on 14% of the builds of rand_t8_x6_m18_s0 and on 0 to 1% of the others), chain thin 1.008 on rand_t8_x5_m20_s1 (`mplcp_chain_thin.md` line 75), alloc-cut 0.996 on rand_t8_x5_m20_s1 as a control (`mplcp_alloc_cut.md` line 71). All four stay below 1 (0.911, 0.872, 0.754, 0.954), so no standing count changes. Paired check (`mplcp_rand_bisect.md`): a paired bisect on shared nodes (9 alternations, A/A 0.999 to 1.003) puts current main at 1.003 to 1.011 of the goal-status-6 sources on these five problems, so the 3% to 6% rise reported here was mostly node mix and not a code change. A residual of about 1% is real (30 of 36 rand tasks above 1); it entered with chain thin (1.014 to 1.020), was halved by chain skip, and is not removed by `MPLCP_CHAIN_THIN=0`. pop_016 (1.032) is noise: all 5 tasks ran on a033, the rise comes from two tasks with A/A 1.048 and 1.059, the other two match goal status 6 (54.0 against 53.6 ms). pop_010: `mplcp` is 1.26 times its goal-status-6 time but every solver on it is 1.2 to 1.4 times slower (3 of 5 tasks on a033; the two on a005 and a008 reproduce goal status 6 to 0.1 ms), its ratio moves 1.021 to 1.039.

### Cross-run, this run against goal status 6 (median solve time ratio per solver)

| solver | problems | median now / GS6 | min | max |
|---|---:|---:|---|---|
| mplcp | 46 | 0.977 | 0.691 (pop_081) | 1.263 (pop_010) |
| parametric_daqp | 42 | 0.994 | 0.927 (pop_083) | 1.210 (pop_010) |
| combinatorial_graph | 28 | 0.997 | 0.966 (pop_037) | 1.205 (pop_010) |
| graph | 15 | 0.997 | 0.939 (rand_t6_x5_m20_s0) | 1.027 (masses4_N2) |
| combinatorial | 28 | 0.999 | 0.926 (pop_037) | 1.323 (pop_010) |

## Nodes and load

Nodes (32): a001 (6), a002 (8), a004 (8), a005 (3), a008 (10), a009 (36), a011 (12), a013 (3), a014 (20), a017 (6), a019 (12), a020 (5), a021 (6), a022 (34), a026 (15), a029 (27), a030 (16), a031 (20), a032 (42), a033 (12), a034 (5), a036 (5), a037 (3), a039 (1), a040 (1), a043 (1), a045 (1), a057 (1), a058 (6), a059 (8), a063 (1), a065 (9)

Load average at task start and end: median 57, range 15 to 100
