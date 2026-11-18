# mplcp against the best other solver, eighth measurement (main 099a51eb)

Measurement only, no solver change. Question: after clip-fast (vertex clip, c5e20a58) and the combined nbr-stack merge (column-major box-chain R plus the exact neighbour-search speedups `MPLCP_NBR_FAST`, 099a51eb; full CI 245 passed, 0 failed, 8 ignored; region_hash identical in all three), how many of the 111 problems have `mplcp` at or below 0.7 of the fastest complete solver? The user's standing rule: **a problem above 0.7 is a loser.**

## Method

- **Same as goal status 7** (`mplcp_goal_status_7.md`), including its definition of the complete solvers, comparison (2): the best other is the competitor with the largest median ratio, and `parametric_daqp` is left out on the `masses` problems. The definition is unchanged, and it is not a completeness test: the "winner regions missing" column in the tables gives the winner's region count minus mplcp's, blank when equal (the tolerance is exact equality; a positive number means mplcp returns more regions than the winner). 29 of the 80 winners return fewer regions than mplcp (for example parametric_daqp on pop_007, 555 of 12,235 missing; 1 to 4 missing on masses4_N2, masses5_N2, masses6_N2, masses3_N4, masses3_N5, pop_005, pop_049, pop_076). Requiring the reference to return mplcp's region count gives a strict count of 59 at or below 0.7 (108 at or below 1, geometric mean 0.580; the 17 problems where no competitor matches keep the winner's ratio), the movers being pop_005 (0.722 to 0.413) and rand_t10_x6_m18_s0 (0.722 to 0.697). Separately, graph returns 15,313 regions on rand_t10_x6_m18_s0 against mplcp's 15,312 (combinatorial_graph also 15,312); it is not the winner there, and the extra region is not examined here. Footnote on `masses4_N3`, `masses5_N3` and `masses4_N4`: `combinatorial` is the winner there but misses about 286 QP-confirmed thin regions in total (`mplcp_masses_thin_split.md`); the rows are marked "(see note)".
- 1 CPU, `--mem=1900M`, limit 10 min, `--exclude=a420`. Problems with `mplcp` at or below 5 s: one task per (problem, alternation) running `mplcp`, an `mplcp` copy (A/A) and the competitors once each in shuffled order; repetitions 1 warm-up then 3 (1 to 5 s), 7, 51 or 301 (shorter); 5 alternations (4 for 1 to 5 s). Problems above 5 s: one task per (problem, alternation, pair), 2 timed solves after the warm-up, 3 alternations. The two-label pair order is reversed on odd alternations with a base shuffle that does not depend on the alternation (the fix noted in goal status 7).
- **Binary:** `examples/alg_time` (release, fat LTO) from 099a51eb, job `gs8-build` 46168062 (node a001, 2 min 22 s), cache key `src-92f49dd595ff-lock-24169624-ex-d0d37f264d5a-env-82413aace334`.
- **Scope, 80 problems timed:** the 64 above 0.7 at goal status 7 (groups A to D of `mplcp_reprofile_gs7.md`), the 11 between 0.65 and 0.7 (guard band), and 5 controls well below 0.7 (pop_046, rand_t12_x5_m15_s0, rand_t14_x5_m15_s0, rand_t16_x5_m15_s0, sys3x2_N6). Competitors: the labels each problem had in goal status 7; for the problems that goal status 7 carried from goal status 4, the goal-status-4 best others (plus `parametric_daqp`, `graph` and `combinatorial_graph` above 0.85, `combinatorial` and `graph` on masses). 417 tasks (arrays 46168296 short, 46168361 long), all COMPLETED, no errors, none over 10 min.
- **Single competitor:** pop_008 (graph), dinv_N8 (geometric), pop_018 (parametric_daqp) and pop_043 (graph) have one competitor, their goal-status-4 best other; their crossings assume that solver is still the fastest, which was not re-checked against the others.
- **Carried: 31 problems** keep their goal-status-7 ratios (all at or below 0.65 there, mostly 2 to 5 parameters and masses2). The three changes only speed `mplcp` up, so they cannot move a carried problem above 0.7 except by noise; the re-timed controls and guard band agree (guard band: all 11 lower, none above 0.7; controls: median now / before 0.99). Some carried ratios date from goal status 4 and are probably stale on the high side: the two re-timed ones moved (masses3_N6 0.657 to 0.479, sys3x2_N6 0.576 to 0.395).
- Scripts: `bench/goal_status_8/` (`gs7_base.py` dumps the goal-status-7 standing, `mk_manifest.py`, `man_short.txt`, `man_long.txt`, `time_task.py`, `time.sbatch`, `analyze.py`, `fig_gs8.pdf`); raw task records `bench/results/mplcp_goal_status_8_raw/`; Negishi directory `~/rpopt/gs8`.
- Caveats: nodes were loaded (load at task start and end: median 52, range 8 to 107). Cross-run noise moves a single ratio by up to 0.07 to 0.10 (goal status 6 and 7 notes), so a ratio within 0.03 above 0.7 is called "within noise of 0.7" in the status column; the count of 57 uses the plain median. pop_080 (A/A 0.826, min task ratio 0.649) and pop_081 (0.06 ms, rounded to 0.01 ms) are noisy rows. Region counts did not vary across the tasks of any problem.

## Headline


|  | goal status 7 | goal status 8 |
|---|---:|---:|
| at or below 0.7 (of 111) | 47 | 57 |
| at or below 1 | 105 | 108 |
| geometric mean | 0.617 | 0.585 |
| median | 0.754 | 0.698 |
| above 0.7 | 64 | 54 |

Re-timed here: 80 problems (64 above 0.7 at goal status 7, 11 in the guard band 0.65 to 0.7, 5 controls); carried: 31.
Still above 0.7 now: pop_014 1.018, pop_021 1.016, pop_010 1.002, pop_059 0.996, pop_009 0.968, pop_086 0.906, masses5_N3 0.895, pop_097 0.883, rand_t10_x5_m20_s1 0.878, pop_090 0.866, pop_098 0.864, pop_007 0.860, pop_017 0.854, pop_080 0.854, pop_065 0.849, pop_016 0.847, pop_027 0.844, pop_081 0.840, rand_t8_x5_m20_s1 0.840, masses4_N3 0.839, rand_t8_x6_m24_s0 0.837, pop_069 0.832, rand_t8_x6_m18_s0 0.825, pop_028 0.820, pop_053 0.819, masses3_N2 0.813, pop_037 0.813, pop_025 0.809, pop_011 0.807, masses4_N2 0.804, pop_076 0.802, pop_085 0.798, pop_049 0.797, pop_061 0.796, pop_084 0.795, rand_t6_x5_m20_s1 0.787, pop_004 0.782, rand_t6_x6_m24_s0 0.779, rand_t6_x5_m20_s0 0.777, rand_t10_x6_m24_s0 0.771, pop_068 0.759, masses5_N2 0.752, pop_012 0.751, pop_075 0.751, masses3_N3 0.748, masses4_N4 0.742, pop_032 0.741, pop_030 0.741, pop_083 0.733, pop_005 0.722, rand_t10_x6_m18_s0 0.722, pop_091 0.720, pop_054 0.715, rand_t8_x5_m20_s0 0.705
Crossed to at or below 0.7: dinv_N8 0.710 to 0.658, masses2_N4 0.773 to 0.624, masses3_N4 0.730 to 0.698, masses3_N5 0.794 to 0.614, masses6_N2 0.758 to 0.687, pop_008 0.716 to 0.659, pop_018 0.707 to 0.601, pop_043 0.708 to 0.595, pop_073 0.718 to 0.698, rand_t10_x5_m20_s0 0.754 to 0.683
Crossed above 0.7: none
Above 1 now: pop_014 1.018, pop_021 1.016, pop_010 1.002

## Per-problem change against goal status 7
Sign test over the 54 problems above 0.7 whose goal-status-7 ratio was measured there (the other 10 carry goal-status-4 baselines): lower now 51, higher 3, two-sided p = 2.9e-12; median now / before 0.949, range 0.822 to 1.024. Higher: pop_011 0.788 to 0.807, pop_076 0.793 to 0.802, pop_081 0.824 to 0.840.
The p-value treats the two runs as independent samples with different nodes and loads; it shows direction, not a significance level for the three changes. A real p-value needs old and new binaries paired in the same task.
All 64 (ten with goal-status-4 baselines): lower 61, median now / before 0.938.
guard band: median now / before 0.926, lower 11 of 11.
controls: median now / before 0.991, lower 4 of 5.
Raw data in both runs: 61 problems. Competitor times now / goal status 7 (140 competitor-problem pairs): median 1.001, p10 to p90 0.980 to 1.019. mplcp time now / before: median 0.946, fell on 52 of 61.
Floor from the 7 re-timed goal-status-7 non-losers (pop_056, rand_t10_x5_m15_s0, rand_t8_x5_m15_s0, rand_t12_x5_m15_s0, pop_046, rand_t16_x5_m15_s0, rand_t14_x5_m15_s0): now / before 0.923 to 1.004, median 0.991.
Winner returns a different region count than mplcp on 29 of 80 re-timed problems; fewer on 29, more on 0 ().
Competitors returning more regions than mplcp (not necessarily the winner): [('rand_t10_x6_m18_s0', 'graph', 15313, 15312)]
Strict standing (the reference must return mplcp's region count; where no competitor does, the winner's ratio is kept, 17 problems: masses4_N2, masses3_N6, masses4_N3, masses5_N2, masses3_N4, masses4_N4, pop_049, pop_018, masses5_N3, pop_032, pop_083, pop_076, pop_028, masses6_N2, pop_091, masses7_N2, masses3_N5): at or below 0.7: 59, at or below 1: 108, geometric mean 0.580. Movers across 0.7 against the plain count: pop_005 0.722 to 0.413, rand_t10_x6_m18_s0 0.722 to 0.697.
Noise band: at or below 0.68: 53; 0.683 to 0.698: 4; 0.705 to 0.722: 5; at or below 0.73: 62.
Carried rows: 31, highest 0.640. Re-timed rows that had goal-status-4 baselines: 19, now / before median 0.888, range 0.686 to 0.987. Geometric mean and median if the carried rows fell like that median: 0.566 and 0.698.
Crossings with goal-status-4 baselines: dinv_N8, masses2_N4, masses3_N5, masses6_N2, pop_008, pop_018, pop_043; measured baseline: masses3_N4, pop_073, rand_t10_x5_m20_s0.
Single-competitor rows among the crossings: dinv_N8 (geometric), pop_008 (graph), pop_018 (parametric_daqp), pop_043 (graph).

## The 64 problems above 0.7 at goal status 7

| group | params | problem | GS7 ratio | GS8 median | min | max | A/A | tasks | cut to 0.7 | winner | winner regions missing | status |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---|
| A | 4 | pop_014 | 1.145 | 1.018 | 1.008 | 1.023 | 1.008 | 5 | 31.3% | parametric_daqp |  | above 0.7 |
| B | 7 | pop_021 | 1.126 | 1.016 | 1.009 | 1.045 | 0.976 | 5 | 31.1% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_010 | 1.039 | 1.002 | 0.990 | 1.011 | 1.001 | 5 | 30.2% | combinatorial_graph |  | above 0.7 |
| A | 4 | pop_059 | 1.095 | 0.996 | 0.989 | 1.000 | 1.005 | 5 | 29.7% | parametric_daqp |  | above 0.7 |
| A | 4 | pop_009 | 1.069 | 0.968 | 0.959 | 0.972 | 1.003 | 5 | 27.7% | parametric_daqp |  | above 0.7 |
| B | 7 | pop_086 | 1.014 | 0.906 | 0.898 | 0.931 | 1.001 | 5 | 22.7% | parametric_daqp |  | above 0.7 |
| D | 10 | masses5_N3 | 0.928 | 0.895 | 0.894 | 0.898 | 0.998 | 3 | 21.8% | combinatorial (see note) | 196 | above 0.7 |
| D | 7 | pop_097 | 0.964 | 0.883 | 0.881 | 0.890 | 0.999 | 4 | 20.8% | parametric_daqp | 98 | above 0.7 |
| D | 10 | rand_t10_x5_m20_s1 | 0.954 | 0.878 | 0.872 | 0.885 | 1.002 | 4 | 20.3% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_090 | 0.911 | 0.866 | 0.851 | 0.881 | 0.996 | 5 | 19.1% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_098 | 0.897 | 0.864 | 0.862 | 0.875 | 0.997 | 5 | 19.0% | parametric_daqp |  | above 0.7 |
| D | 8 | pop_007 | 0.891 | 0.860 | 0.856 | 0.867 | 1.003 | 4 | 18.6% | parametric_daqp | 555 | above 0.7 |
| B | 6 | pop_017 | 0.917 | 0.854 | 0.847 | 0.873 | 0.997 | 5 | 18.1% | parametric_daqp | 36 | above 0.7 |
| B | 7 | pop_080 | 0.860 | 0.854 | 0.649 | 0.874 | 0.826 | 5 | 18.0% | graph |  | above 0.7 |
| B | 7 | pop_065 | 0.917 | 0.849 | 0.844 | 0.851 | 0.998 | 5 | 17.5% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_016 | 0.889 | 0.847 | 0.844 | 0.875 | 0.992 | 5 | 17.3% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_027 | 0.891 | 0.844 | 0.839 | 0.871 | 1.001 | 5 | 17.1% | parametric_daqp |  | above 0.7 |
| C | 6 | pop_081 | 0.824 | 0.840 | 0.734 | 0.968 | 1.026 | 5 | 16.7% | parametric_daqp |  | above 0.7 |
| B | 8 | rand_t8_x5_m20_s1 | 0.911 | 0.840 | 0.825 | 0.896 | 1.002 | 4 | 16.7% | combinatorial_graph |  | above 0.7 |
| B | 8 | masses4_N3 | 0.887 | 0.839 | 0.831 | 0.846 | 1.004 | 4 | 16.6% | combinatorial (see note) | 63 | above 0.7 |
| D | 8 | rand_t8_x6_m24_s0 | 0.850 | 0.837 | 0.834 | 0.856 | 1.004 | 3 | 16.3% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_069 | 0.870 | 0.832 | 0.830 | 0.835 | 1.000 | 5 | 15.8% | combinatorial_graph |  | above 0.7 |
| B | 8 | rand_t8_x6_m18_s0 | 0.872 | 0.825 | 0.820 | 0.827 | 0.998 | 4 | 15.2% | combinatorial_graph |  | above 0.7 |
| D | 8 | pop_028 | 0.844 | 0.820 | 0.815 | 0.859 | 0.995 | 3 | 14.6% | parametric_daqp | 863 | above 0.7 |
| B | 6 | pop_053 | 0.855 | 0.819 | 0.814 | 0.832 | 0.997 | 5 | 14.5% | graph |  | above 0.7 |
| B | 6 | masses3_N2 | 0.866 | 0.813 | 0.812 | 0.835 | 1.001 | 5 | 13.9% | graph |  | above 0.7 |
| B | 7 | pop_037 | 0.912 | 0.813 | 0.809 | 0.829 | 0.999 | 4 | 13.9% | parametric_daqp | 17 | above 0.7 |
| B | 6 | pop_025 | 0.865 | 0.809 | 0.805 | 0.813 | 1.002 | 5 | 13.5% | parametric_daqp | 7 | above 0.7 |
| B | 6 | pop_011 | 0.788 | 0.807 | 0.786 | 0.822 | 0.999 | 5 | 13.2% | graph |  | above 0.7 |
| B | 8 | masses4_N2 | 0.832 | 0.804 | 0.799 | 0.832 | 1.001 | 5 | 13.0% | combinatorial | 2 | above 0.7 |
| B | 8 | pop_076 | 0.793 | 0.802 | 0.759 | 0.890 | 0.961 | 4 | 12.7% | combinatorial | 1 | above 0.7 |
| C | 7 | pop_085 | 0.814 | 0.798 | 0.797 | 0.805 | 1.000 | 5 | 12.3% | combinatorial_graph |  | above 0.7 |
| B | 6 | pop_049 | 0.863 | 0.797 | 0.793 | 0.800 | 1.001 | 4 | 12.2% | graph | 1 | above 0.7 |
| D | 8 | pop_061 | 0.803 | 0.796 | 0.774 | 0.807 | 1.004 | 3 | 12.0% | parametric_daqp | 184 | above 0.7 |
| B | 6 | pop_084 | 0.814 | 0.795 | 0.782 | 0.814 | 1.001 | 5 | 11.9% | parametric_daqp | 3 | above 0.7 |
| B | 6 | rand_t6_x5_m20_s1 | 0.848 | 0.787 | 0.785 | 0.798 | 0.997 | 5 | 11.1% | combinatorial_graph |  | above 0.7 |
| C | 7 | pop_004 | 0.782 | 0.782 | 0.773 | 0.790 | 1.003 | 5 | 10.5% | parametric_daqp |  | above 0.7 |
| B | 6 | rand_t6_x6_m24_s0 | 0.832 | 0.779 | 0.768 | 0.781 | 0.999 | 4 | 10.2% | parametric_daqp | 73 | above 0.7 |
| B | 6 | rand_t6_x5_m20_s0 | 0.836 | 0.777 | 0.455 | 0.788 | 1.011 | 5 | 9.9% | graph |  | above 0.7 |
| D | 10 | rand_t10_x6_m24_s0 | 0.833 | 0.771 | 0.764 | 0.779 | 0.998 | 3 | 9.2% | parametric_daqp | 923 | above 0.7 |
| C | 7 | pop_068 | 0.770 | 0.759 | 0.756 | 0.762 | 1.004 | 5 | 7.8% | parametric_daqp |  | above 0.7 |
| B | 10 | masses5_N2 | 0.771 | 0.752 | 0.749 | 0.753 | 1.001 | 5 | 6.9% | combinatorial | 4 | above 0.7 |
| A | 5 | pop_012 | 0.860 | 0.751 | 0.750 | 0.752 | 0.994 | 5 | 6.8% | graph |  | above 0.7 |
| A | 5 | pop_075 | 0.847 | 0.751 | 0.741 | 0.755 | 1.000 | 5 | 6.7% | graph |  | above 0.7 |
| B | 6 | masses3_N3 | 0.794 | 0.748 | 0.742 | 0.757 | 1.001 | 5 | 6.4% | graph |  | above 0.7 |
| D | 8 | masses4_N4 | 0.764 | 0.742 | 0.742 | 0.756 | 0.995 | 3 | 5.6% | combinatorial (see note) | 264 | above 0.7 |
| D | 8 | pop_032 | 0.850 | 0.741 | 0.735 | 0.742 | 1.008 | 3 | 5.6% | parametric_daqp | 558 | above 0.7 |
| B | 7 | pop_030 | 0.759 | 0.741 | 0.737 | 0.748 | 0.999 | 5 | 5.5% | graph |  | above 0.7 |
| A | 5 | pop_083 | 0.891 | 0.733 | 0.701 | 0.788 | 1.003 | 5 | 4.5% | parametric_daqp | 6 | above 0.7 |
| B | 7 | pop_005 | 0.784 | 0.722 | 0.717 | 0.733 | 1.000 | 4 | 3.0% | graph | 2 | within noise of 0.7 |
| D | 10 | rand_t10_x6_m18_s0 | 0.740 | 0.722 | 0.715 | 0.742 | 1.005 | 4 | 3.0% | parametric_daqp | 185 | within noise of 0.7 |
| D | 7 | pop_091 | 0.771 | 0.720 | 0.717 | 0.725 | 0.995 | 3 | 2.8% | parametric_daqp | 538 | within noise of 0.7 |
| C | 7 | pop_054 | 0.743 | 0.715 | 0.714 | 0.722 | 1.000 | 5 | 2.2% | combinatorial_graph |  | within noise of 0.7 |
| B | 8 | rand_t8_x5_m20_s0 | 0.876 | 0.705 | 0.703 | 0.710 | 1.004 | 5 | 0.7% | parametric_daqp | 6 | within noise of 0.7 |
| B | 6 | masses3_N4 | 0.730 | 0.698 | 0.694 | 0.703 | 1.005 | 5 | 0.0% | graph | 1 | at or below 0.7 |
| C | 7 | pop_073 | 0.718 | 0.698 | 0.697 | 0.701 | 1.001 | 5 | 0.0% | parametric_daqp |  | at or below 0.7 |
| B | 12 | masses6_N2 | 0.758 | 0.687 | 0.683 | 0.699 | 0.996 | 5 | 0.0% | combinatorial | 4 | at or below 0.7 |
| B | 10 | rand_t10_x5_m20_s0 | 0.754 | 0.683 | 0.681 | 0.689 | 0.999 | 4 | 0.0% | parametric_daqp |  | at or below 0.7 |
| A | 5 | pop_008 | 0.716 | 0.659 | 0.655 | 0.663 | 0.994 | 4 | 0.0% | graph |  | at or below 0.7 |
| C | 2 | dinv_N8 | 0.710 | 0.658 | 0.651 | 0.670 | 0.993 | 5 | 0.0% | geometric |  | at or below 0.7 |
| A | 4 | masses2_N4 | 0.773 | 0.624 | 0.619 | 0.633 | 0.999 | 5 | 0.0% | graph |  | at or below 0.7 |
| D | 6 | masses3_N5 | 0.794 | 0.614 | 0.605 | 0.624 | 0.995 | 4 | 0.0% | graph | 3 | at or below 0.7 |
| B | 6 | pop_018 | 0.707 | 0.601 | 0.598 | 0.602 | 1.002 | 4 | 0.0% | parametric_daqp | 71 | at or below 0.7 |
| A | 4 | pop_043 | 0.708 | 0.595 | 0.581 | 0.686 | 0.997 | 5 | 0.0% | graph |  | at or below 0.7 |

## Guard band (0.65 to 0.7 at goal status 7)

| group | params | problem | GS7 ratio | GS8 median | min | max | A/A | tasks | cut to 0.7 | winner | winner regions missing | status |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---|
| guard | 7 | pop_056 | 0.684 | 0.671 | 0.664 | 0.675 | 1.000 | 5 | 0.0% | parametric_daqp |  | at or below 0.7 |
| guard | 2 | di_doc_N3 | 0.682 | 0.664 | 0.646 | 0.667 | 1.000 | 5 | 0.0% | geometric |  | at or below 0.7 |
| guard | 4 | pop_077 | 0.666 | 0.657 | 0.595 | 0.966 | 1.017 | 5 | 0.0% | graph |  | at or below 0.7 |
| guard | 10 | rand_t10_x5_m15_s0 | 0.661 | 0.656 | 0.653 | 0.662 | 1.000 | 5 | 0.0% | parametric_daqp |  | at or below 0.7 |
| guard | 8 | rand_t8_x5_m15_s0 | 0.688 | 0.635 | 0.625 | 0.653 | 1.001 | 5 | 0.0% | parametric_daqp |  | at or below 0.7 |
| guard | 4 | pop_023 | 0.651 | 0.632 | 0.611 | 0.674 | 1.004 | 5 | 0.0% | graph |  | at or below 0.7 |
| guard | 2 | di_N4 | 0.677 | 0.627 | 0.611 | 0.637 | 0.975 | 5 | 0.0% | geometric |  | at or below 0.7 |
| guard | 14 | masses7_N2 | 0.694 | 0.624 | 0.615 | 0.630 | 1.000 | 5 | 0.0% | combinatorial | 4 | at or below 0.7 |
| guard | 2 | di_N12 | 0.697 | 0.619 | 0.617 | 0.636 | 0.990 | 5 | 0.0% | geometric |  | at or below 0.7 |
| guard | 2 | di_N10 | 0.674 | 0.612 | 0.607 | 0.617 | 1.000 | 5 | 0.0% | geometric |  | at or below 0.7 |
| guard | 6 | masses3_N6 | 0.657 | 0.479 | 0.477 | 0.480 | 1.004 | 3 | 0.0% | graph | 6 | at or below 0.7 |

## Controls

| group | params | problem | GS7 ratio | GS8 median | min | max | A/A | tasks | cut to 0.7 | winner | winner regions missing | status |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---|
| control | 6 | pop_046 | 0.555 | 0.558 | 0.553 | 0.560 | 1.006 | 5 | 0.0% | graph |  | at or below 0.7 |
| control | 12 | rand_t12_x5_m15_s0 | 0.488 | 0.483 | 0.476 | 0.489 | 0.998 | 5 | 0.0% | graph |  | at or below 0.7 |
| control | 14 | rand_t14_x5_m15_s0 | 0.403 | 0.400 | 0.396 | 0.407 | 0.999 | 5 | 0.0% | graph |  | at or below 0.7 |
| control | 3 | sys3x2_N6 | 0.576 | 0.395 | 0.386 | 0.449 | 0.999 | 5 | 0.0% | geometric |  | at or below 0.7 |
| control | 16 | rand_t16_x5_m15_s0 | 0.362 | 0.362 | 0.360 | 0.364 | 0.994 | 5 | 0.0% | graph |  | at or below 0.7 |

## Per group (the 64)

| group | problems | above 0.7 now | median ratio GS7 | median ratio GS8 | median cut to 0.7, all in group at GS7 | median cut to 0.7, those still above |
|---|---:|---:|---:|---:|---:|---:|
| A | 9 | 6 | 0.860 | 0.751 | 18.6% | 17.2% |
| B | 35 | 31 | 0.863 | 0.809 | 18.9% | 13.9% |
| C | 7 | 5 | 0.770 | 0.759 | 9.1% | 10.5% |
| D | 13 | 12 | 0.844 | 0.796 | 17.0% | 13.3% |
| all | 64 | 54 | 0.848 | 0.797 | 17.4% | 13.7% |

## The five former losers

| problem | group | GS7 ratio | GS8 median | min | max | A/A | winner | cut to 0.7 |
|---|---|---:|---:|---:|---:|---:|---|---:|
| pop_014 | A | 1.145 | 1.018 | 1.008 | 1.023 | 1.008 | parametric_daqp | 31.3% |
| pop_021 | B | 1.126 | 1.016 | 1.009 | 1.045 | 0.976 | combinatorial_graph | 31.1% |
| pop_059 | A | 1.095 | 0.996 | 0.989 | 1.000 | 1.005 | parametric_daqp | 29.7% |
| pop_009 | A | 1.069 | 0.968 | 0.959 | 0.972 | 1.003 | parametric_daqp | 27.7% |
| pop_010 | B | 1.039 | 1.002 | 0.990 | 1.011 | 1.001 | combinatorial_graph | 30.2% |

## Problems whose ratio rose (re-timed, by more than the A/A spread)
none

A/A over the 80 problems: median 1.000, range 0.826 (pop_080) to 1.026 (pop_081).
Tasks: 417; nodes (44): a001 (24), a002 (8), a005 (8), a007 (38), a008 (3), a009 (2), a013 (26), a014 (6), a019 (4), a020 (4), a023 (4), a029 (5), a030 (4), a031 (12), a034 (9), a036 (6), a037 (5), a039 (4), a040 (9), a042 (12), a043 (2), a044 (3), a045 (8), a050 (6), a051 (11), a055 (11), a056 (4), a059 (27), a061 (6), a063 (12), a064 (17), a065 (2), a067 (1), a068 (4), a069 (16), a072 (9), a074 (11), a076 (25), a077 (21), a078 (1), a080 (4), a081 (3), a082 (6), a083 (14); load at task start and end: median 52, range 8 to 107.
Solvers with more than one region count across the tasks of a problem: none
Solver counts differing from mplcp's on the same problem: 54 [('pop_084', 'parametric_daqp', 662, 665), ('masses4_N2', 'parametric_daqp', 281, 327), ('masses4_N2', 'graph', 325, 327), ('masses4_N2', 'combinatorial', 325, 327), ('pop_037', 'parametric_daqp', 18598, 18615), ('masses3_N6', 'graph', 22147, 22153), ('masses3_N6', 'combinatorial', 22147, 22153), ('masses4_N3', 'parametric_daqp', 2292, 2954), ('masses4_N3', 'combinatorial', 2891, 2954), ('pop_005', 'parametric_daqp', 10273, 10289), ('pop_005', 'graph', 10287, 10289), ('masses3_N2', 'parametric_daqp', 163, 169), ('masses5_N2', 'parametric_daqp', 303, 373), ('masses5_N2', 'graph', 369, 373), ('masses5_N2', 'combinatorial', 369, 373), ('masses3_N4', 'combinatorial', 3642, 3643), ('masses3_N4', 'parametric_daqp', 3431, 3643), ('masses3_N4', 'graph', 3642, 3643), ('pop_061', 'parametric_daqp', 33403, 33587), ('masses4_N4', 'parametric_daqp', 12346, 16342), ('masses4_N4', 'combinatorial', 16078, 16342), ('pop_049', 'graph', 9340, 9341), ('pop_017', 'parametric_daqp', 4106, 4142), ('pop_018', 'parametric_daqp', 20729, 20800), ('rand_t8_x5_m20_s0', 'parametric_daqp', 4105, 4111), ('rand_t6_x5_m20_s1', 'parametric_daqp', 5054, 5063), ('masses5_N3', 'combinatorial', 5077, 5273), ('masses5_N3', 'parametric_daqp', 3504, 5273), ('pop_032', 'parametric_daqp', 178392, 178950), ('pop_083', 'parametric_daqp', 13260, 13266), ('rand_t10_x5_m20_s1', 'parametric_daqp', 14778, 14849), ('pop_076', 'combinatorial', 15007, 15008), ('pop_097', 'parametric_daqp', 20476, 20574), ('pop_021', 'parametric_daqp', 678, 679), ('pop_028', 'parametric_daqp', 81255, 82118), ('rand_t10_x6_m24_s0', 'parametric_daqp', 70298, 71221), ('masses6_N2', 'parametric_daqp', 310, 383), ('masses6_N2', 'combinatorial', 379, 383), ('masses6_N2', 'graph', 379, 383), ('pop_007', 'parametric_daqp', 11680, 12235), ('masses3_N3', 'parametric_daqp', 907, 955), ('rand_t6_x6_m24_s0', 'parametric_daqp', 17061, 17134), ('rand_t8_x6_m24_s0', 'parametric_daqp', 32377, 32476), ('pop_025', 'parametric_daqp', 5434, 5441), ('pop_091', 'parametric_daqp', 144485, 145023), ('pop_011', 'parametric_daqp', 396, 397), ('masses7_N2', 'graph', 389, 393), ('masses7_N2', 'combinatorial', 389, 393), ('masses7_N2', 'parametric_daqp', 312, 393), ('masses3_N5', 'combinatorial', 10443, 10445), ('masses3_N5', 'graph', 10442, 10445), ('rand_t10_x6_m18_s0', 'parametric_daqp', 15127, 15312), ('rand_t10_x6_m18_s0', 'graph', 15313, 15312), ('rand_t8_x5_m20_s1', 'parametric_daqp', 8715, 8737)]

## Reading

- **Headline: 57 of 111 at or below 0.7 (goal status 7: 47)**, 108 at or below 1 (105), geometric mean 0.585 (0.617), median 0.698 (0.754). Noise band: of the 57, 4 lie at 0.683 to 0.698 (masses3_N4 0.698, pop_073 0.698, masses6_N2 0.687, rand_t10_x5_m20_s0 0.683; the review said 5, the recount gives 4), and 5 more problems lie at 0.705 to 0.722 (rand_t8_x5_m20_s0, pop_054, pop_091, pop_005, rand_t10_x6_m18_s0). So 53 are at or below 0.68 and 62 at or below 0.73.
- **Attribution.** Of the 64 problems above 0.7 at goal status 7, ten carried goal-status-4 baselines, and seven of the ten crossings are among them (dinv_N8, masses2_N4, masses3_N5, masses6_N2, pop_008, pop_018, pop_043; dinv_N8, pop_008, pop_018 and pop_043 were re-timed against their single goal-status-4 best other only). Only three crossings have a measured goal-status-7 baseline and are attributable to this round: masses3_N4 (0.730 to 0.698), pop_073 (0.718 to 0.698) and rand_t10_x5_m20_s0 (0.754 to 0.683), all within noise of 0.7. The gain from 47 to 57 is mostly a stale-baseline effect, not the effect of the three changes.
- **Direction against goal status 7.** On the 54 above-0.7 problems measured in goal status 7: 51 lower, 3 higher (pop_011 0.788 to 0.807, pop_076 0.793 to 0.802, pop_081 0.824 to 0.840), median now / before 0.949, range 0.822 to 1.024. No significance level is claimed: the two runs used different nodes and loads, and the tasks of one problem are pseudo-replicates. Across the 61 problems with raw data in both runs, competitor times are unchanged (median 1.001, p10 to p90 0.980 to 1.019) while the mplcp time fell on 52 of 61 (median 0.946). The seven re-timed goal-status-7 non-losers (guard band and controls with a measured baseline) give a floor on cross-run movement of 0.923 to 1.004, median 0.991. A real p-value needs old and new binaries paired in one task.
- **Carried rows bias the summary.** The 31 carried rows are at most 0.640 (29 are goal-status-4 ratios), so no carried problem is near 0.7. The 19 re-timed rows that had goal-status-4 baselines all fell (now / before 0.686 to 0.987, median 0.888), so the carried rows are probably high: the geometric mean and median are biased high, roughly 0.566 and 0.698 if the carried rows fell alike.
- Five former losers: pop_059 (0.996) and pop_009 (0.968) are now at or below 1; pop_014 (1.018), pop_021 (1.016) and pop_010 (1.002) are marginally above 1. All five still need a 28% to 31% cut to reach 0.7. The median cut over the 54 problems still above 0.7 is 13.7%.
- Figure: `bench/goal_status_8/fig_gs8.pdf` (vector): ratio at goal status 7 against goal status 8.
- Review: `docs/review/reviews/gs8.md`. Every figure above was recomputed from the raw tasks by `analyze.py`. It agrees with the review (strict 59 with pop_005 and rand_t10_x6_m18_s0 as movers, floor 0.92 to 1.004, 51 lower and 3 higher, mplcp median 0.946 and fell on 52, carried geometric mean about 0.57) except that the band at 0.683 to 0.698 has 4 members, not 5, and the competitor median is 1.001 here (review: 1.003).
