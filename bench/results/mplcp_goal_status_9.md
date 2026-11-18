# mplcp against the best other solver, ninth measurement (main 3e1ca860)

Measurement only, no solver change. Question: after sat-fast (on by default, main 7e720e6e), P1 smaller per-row LPs (on by default, main 6cd9b982) and the sat-fast guard fix (main 3e1ca860), how many of the 111 problems have `mplcp` at or below 0.7 of the fastest complete solver? The standing rule: **a problem above 0.7 is a loser.** None of the three changes touches the competing solvers.

## Method

- **Same as goal status 8** (`mplcp_goal_status_8.md`): the same 80 re-timed problems (the 64 above 0.7 at goal status 7, the 11 guard-band problems, 5 controls), the same competitor labels per problem (taken from the goal-status-8 manifests), the same best-other definition (largest median ratio; `parametric_daqp` left out on `masses` problems), the same "winner regions missing" column and strict count. The reference solvers all run from the new binary.
- **New: old and new mplcp in the same task.** Every task also runs `mplcp@old`, `mplcp` from the goal-status-8 commit 099a51eb, next to `mplcp` from main 3e1ca860. The within-task ratio new/old attributes a change in ratio to this round's merges and removes the stale-baseline caveat of goal status 8 for the 80 re-timed problems.
- 1 CPU, `--mem=1900M`, limit 10 min, `--exclude=a420`. `alg_time` (sub-microsecond timer), shuffled order inside a task, one A/A copy (`mplcp#2`) per task. Problems with `mplcp` at or below 5 s: one task per (problem, alternation) running `mplcp`, `mplcp#2`, `mplcp@old` and the competitors once each; 1 warm-up then 3 repetitions (1 to 5 s) or 7, 51 or 301 (shorter); 5 alternations for 1 to 5 s, 7 for shorter problems (goal status 8: 4 to 5). Problems above 5 s (9 problems): one task per (problem, alternation, pair), 2 timed solves, 5 alternations (goal status 8: 3), pairs `mplcp` with `mplcp#2`, `mplcp@old` and each competitor. 640 tasks (arrays 46212362 short, 46212428 long), all COMPLETED, none over 10 min.
- **Binaries:** new `examples/alg_time` (release, fat LTO) from 3e1ca860, job `gs9-build` 46212165 (node a007, 2 min 34 s), cache key `src-1b2276e425ab-lock-24169624-ex-20fa87fad352-env-82413aace334`. Old: the goal-status-8 binary from the cache, key `src-92f49dd595ff-lock-24169624-ex-d0d37f264d5a-env-82413aace334`. Region counts of new and old `mplcp` agree on every task.
- **Carried: 31 problems** keep the ratios gs8 carried (all at or below 0.640; most are goal-status-7 or goal-status-4 values, 2 to 5 parameters and `masses2`). They were not re-timed here, so they are as stale as in goal status 8 (probably high). They are counted in every headline figure.
- **Single competitor:** pop_008 (graph), dinv_N8 (geometric), pop_018 (parametric_daqp) and pop_043 (graph) have one competitor, as in goal status 8.
- Scripts: `bench/goal_status_9/` (`gs8_base.py` and `gs8_base.csv` hold the goal-status-8 standing of all 111 problems, `mk_manifest.py`, `man_short.txt`, `man_long.txt`, `time_task.py`, `time.sbatch`, `analyze.py`, `tables.md`, `fig_gs9.pdf`); raw task records `bench/results/mplcp_goal_status_9_raw/time_out.tar.gz` (exactly the 640 manifest records; `analyze.py` reads only the records the manifests name; an earlier archive held 920 records, the 280 extras came from stale records in a shared local fetch directory, not from the Negishi run, whose directory and manifests hold 640) and the analysis output `report.txt`; Negishi directory `~/rpopt/gs9`.
- Caveats: nodes were loaded (load at task start and end: median 67, range 13 to 109). Cross-run noise moves a single ratio by up to 0.07 to 0.10, so ratios within 0.03 above 0.7 are "within noise of 0.7". Single rows with wide min to max (masses3_N2 0.634 to 1.394, masses7_N2 0.348 to 1.359, pop_073 up to 0.803) had a disturbed task; the median over 5 to 7 tasks is used. No region count varied across the tasks of a problem; graph returns 15,313 regions on rand_t10_x6_m18_s0 against mplcp's 15,312 (as in goal status 8).

## Reading

- **Headline: 61 of 111 at or below 0.7 (goal status 8: 57)**, strict count 62 (59), 108 at or below 1 (108), geometric mean 0.579 (0.585), median 0.672 (0.698). Noise band: 57 at or below 0.68, 4 at 0.68 to 0.70 (rand_t10_x5_m20_s0 0.694, pop_054 0.692, pop_005 0.687, pop_091 0.686), 4 more at 0.70 to 0.73 (masses5_N2 0.720, rand_t10_x6_m18_s0 0.715, rand_t8_x5_m20_s0 0.710, pop_032 0.708), so the band is 57 to 65. The strict count moves one problem against the plain count (rand_t10_x6_m18_s0 0.715 to 0.697, where the faster solvers return a different region count).
- **Crossings: 4 down, 0 up.** masses4_N4 0.742 to 0.669, pop_091 0.720 to 0.686, pop_005 0.722 to 0.687, pop_054 0.715 to 0.692. All four are attributed to this round by the within-task ratio: their new/old is 0.892, 0.952, 0.940 and 0.961 (every task below 1 in each case), and the gs8 ratio times new/old lands at 0.662 to 0.687. Only masses4_N4 (new/old 0.892) is a clear gain; the other three end at 0.686 to 0.692, inside the noise band.
- **Direction.** New/old over the 80 re-timed problems: median 0.990, geometric mean 0.976, p10 to p90 0.932 to 1.007, range 0.844 to 1.011; lower on 56, higher on 24 (two-sided sign test p = 4.5e-4). On the 54 problems above 0.7 at goal status 8 the median is 0.987 (lower on 39), on the 26 at or below 0.7 it is 0.994 (lower on 17). A/A over the 80 problems: median 1.000, range 0.956 to 1.023 over the per-problem medians; single tasks range from 0.495 to 2.213 (p5 to p95: 0.941 to 1.041). Every task of 25 problems has new/old below 1; 5 problems have every task above 1 (pop_075, pop_018, rand_t8_x5_m20_s1, pop_084, pop_076, all at most 1.011, inside the A/A spread). The merges are a small, real speedup (about 1% typical, up to 16%), concentrated on masses4_N4, masses7_N2 (0.844, noisy), masses3_N6 (0.873), masses3_N5 (0.889), pop_097 (0.932), pop_028 (0.926), masses5_N3 (0.903), pop_007 (0.944), pop_010 (0.948).
- **Why the count rose by 4 and not more.** The speedup is attributable to this round (old and new run in the same task); three of the four crossings (the pop problems) end inside the noise band, from goal status 8 baselines that were themselves within noise of 0.7. The effect is small: the median ratio moved from 0.698 to 0.672 through problems that were already close (gs9 / gs8 cross-run median 0.997, lower on 43 of 80). The remaining 50 losers have a median cut of 13.4% to reach 0.7.
- **Losers per group** (above 0.7): A 6 (of 9, unchanged), B 30 (of 35, was 31), C 4 (of 7, was 5), D 10 (of 13, was 12); guard band, controls and carried 0. Total 50 (was 54: A 6, B 31, C 5, D 12).
- **The five former losers** are unchanged within noise: pop_021 1.048 (new/old 1.009), pop_014 1.019, pop_059 1.005 (so three above 1), pop_010 0.973 (new/old 0.948, its one gain), pop_009 0.972. All five still need a 28.0% to 33.2% cut to reach 0.7.
- **Largest remaining losers** (cut to 0.7): pop_021 1.048 (33.2%), pop_014 1.019 (31.3%), pop_059 1.005 (30.4%), pop_010 0.973 (28.1%), pop_009 0.972 (28.0%), rand_t10_x5_m20_s1 0.886 (21.0%), pop_086 0.874 (19.9%), pop_017 0.864 (19.0%), pop_098 0.858 (18.4%), pop_007 0.854 (18.1%).
- Figure: `bench/goal_status_9/fig_gs9.pdf` (vector): ratio at goal status 8 against goal status 9, coloured by group; open squares are carried (not re-timed) problems. The axis starts at 0.3, so six carried points below 0.3 are not drawn.

## Headline


|  | goal status 8 | goal status 9 |
|---|---:|---:|
| at or below 0.7 (of 111) | 57 | 61 |
| at or below 0.7, strict | 59 | 62 |
| at or below 1 | 108 | 108 |
| geometric mean | 0.585 | 0.579 |
| median | 0.698 | 0.672 |
| above 0.7 | 54 | 50 |

Strict standing (the reference must return mplcp's region count; where no competitor does, the winner's ratio is kept, 17 problems): at or below 0.7: 62, at or below 1: 108, geometric mean 0.574. Movers across 0.7 against the plain count: rand_t10_x6_m18_s0 0.715 to 0.697.
Noise band: at or below 0.68: 57; 0.68 to 0.70: 4; 0.70 to 0.73: 4; at or below 0.73: 65.
Re-timed: 80; carried: 31 (highest 0.640).
Still above 0.7 now: pop_021 1.048, pop_014 1.019, pop_059 1.005, pop_010 0.973, pop_009 0.972, rand_t10_x5_m20_s1 0.886, pop_086 0.874, pop_017 0.864, pop_098 0.858, pop_007 0.854, pop_090 0.848, rand_t8_x6_m24_s0 0.847, pop_037 0.846, rand_t8_x5_m20_s1 0.843, pop_081 0.842, pop_065 0.839, masses3_N2 0.838, rand_t8_x6_m18_s0 0.835, pop_097 0.826, masses5_N3 0.826, pop_053 0.823, pop_016 0.821, pop_080 0.819, pop_027 0.814, pop_069 0.812, pop_004 0.805, rand_t6_x5_m20_s1 0.804, pop_076 0.800, pop_085 0.800, pop_084 0.797, pop_049 0.794, pop_025 0.791, rand_t6_x6_m24_s0 0.789, masses4_N2 0.783, rand_t6_x5_m20_s0 0.782, masses4_N3 0.780, pop_011 0.774, pop_083 0.769, rand_t10_x6_m24_s0 0.767, pop_012 0.765, pop_030 0.763, pop_061 0.762, pop_075 0.761, pop_028 0.760, pop_068 0.757, masses3_N3 0.732, masses5_N2 0.720, rand_t10_x6_m18_s0 0.715, rand_t8_x5_m20_s0 0.710, pop_032 0.708

## New against old, within the task
mplcp new / mplcp 099a51eb, median over each problem's tasks, over the 80 re-timed problems: median 0.990, p10 to p90 0.932 to 1.007, range 0.844 to 1.011; lower on 56, higher on 24; two-sided sign test p = 0.00045. Geometric mean 0.976.
A/A over single tasks (510): range 0.495 to 2.213, p5 to p95 0.941 to 1.041 (the range below is over per-problem medians).
A/A (mplcp against its own copy) over the 80 problems: median 1.000, range 0.956 (rand_t14_x5_m15_s0) to 1.023 (masses7_N2).
ratio change gs9 / gs8 (cross-run): median 0.997, lower on 43 of 80.
Problems where every task had new/old below 1: 25; above 1: 5 (pop_018, pop_075, pop_076, pop_084, rand_t8_x5_m20_s1).
Region count differs between new and old mplcp on: none
above 0.7 at gs8 (54): new/old median 0.987, lower 39.
at or below 0.7 at gs8 (26): new/old median 0.994, lower 17.

## Crossings of 0.7

| problem | group | gs8 source | gs8 ratio | gs9 ratio | direction | new/old | new/old min to max | gs8 ratio x new/old | winner | attributed to |
|---|---|---|---:|---:|---|---:|---:|---:|---|---|
| masses4_N4 | D | gs8 | 0.742 | 0.669 | down | 0.892 | 0.888 to 0.899 | 0.662 | combinatorial | this round |
| pop_091 | D | gs8 | 0.720 | 0.686 | down | 0.952 | 0.938 to 0.968 | 0.686 | parametric_daqp | this round |
| pop_005 | B | gs8 | 0.722 | 0.687 | down | 0.940 | 0.916 to 0.945 | 0.678 | graph | this round |
| pop_054 | C | gs8 | 0.715 | 0.692 | down | 0.961 | 0.955 to 0.969 | 0.687 | combinatorial_graph | this round |

Crossed to at or below 0.7: 4; crossed above 0.7: 0. Attributed to this round's merges (gs8 ratio x within-task new/old crosses 0.7): down 4 of 4, up 0 of 0.
Nearest to 0.7 (within 0.03): pop_056 0.671 to 0.671, di_doc_N3 0.664 to 0.672, pop_073 0.698 to 0.673, pop_091 0.720 to 0.686, pop_005 0.722 to 0.687, pop_054 0.715 to 0.692, rand_t10_x5_m20_s0 0.683 to 0.694, pop_032 0.741 to 0.708, rand_t8_x5_m20_s0 0.705 to 0.710, rand_t10_x6_m18_s0 0.722 to 0.715, masses5_N2 0.752 to 0.720.

## Losers per group

| group | problems | losers gs8 | losers gs9 | median ratio gs8 | median ratio gs9 | median cut to 0.7 of the losers |
|---|---:|---:|---:|---:|---:|---:|
| A | 9 | 6 | 6 | 0.751 | 0.765 | 18.5% |
| B | 35 | 31 | 30 | 0.809 | 0.800 | 13.9% |
| C | 7 | 5 | 4 | 0.759 | 0.757 | 12.7% |
| D | 13 | 12 | 10 | 0.796 | 0.762 | 12.0% |
| guard | 11 | 0 | 0 | 0.632 | 0.629 | - |
| control | 5 | 0 | 0 | 0.400 | 0.398 | - |
| carried | 31 | 0 | 0 | 0.473 | 0.473 | - |
| all | 111 | 54 | 50 | 0.698 | 0.672 | 13.4% |

## The five former losers

| problem | group | gs8 ratio | gs9 median | min | max | A/A | new/old | winner | cut to 0.7 |
|---|---|---:|---:|---:|---:|---:|---:|---|---:|
| pop_014 | A | 1.018 | 1.019 | 1.005 | 1.029 | 1.000 | 0.996 | parametric_daqp | 31.3% |
| pop_021 | B | 1.016 | 1.048 | 1.004 | 1.086 | 1.000 | 1.009 | combinatorial_graph | 33.2% |
| pop_010 | B | 1.002 | 0.973 | 0.961 | 0.983 | 1.001 | 0.948 | combinatorial_graph | 28.1% |
| pop_059 | A | 0.996 | 1.005 | 0.998 | 1.018 | 1.000 | 1.002 | parametric_daqp | 30.4% |
| pop_009 | A | 0.968 | 0.972 | 0.964 | 0.982 | 1.003 | 0.996 | parametric_daqp | 28.0% |

## Losers now (above 0.7), largest first

| group | params | problem | gs8 ratio | gs9 median | min | max | A/A | new/old | tasks | cut to 0.7 | winner | winner regions missing | status |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---|
| B | 7 | pop_021 | 1.016 | 1.048 | 1.004 | 1.086 | 1.000 | 1.009 | 7 | 33.2% | combinatorial_graph |  | above 0.7 |
| A | 4 | pop_014 | 1.018 | 1.019 | 1.005 | 1.029 | 1.000 | 0.996 | 7 | 31.3% | parametric_daqp |  | above 0.7 |
| A | 4 | pop_059 | 0.996 | 1.005 | 0.998 | 1.018 | 1.000 | 1.002 | 7 | 30.4% | parametric_daqp |  | above 0.7 |
| B | 8 | pop_010 | 1.002 | 0.973 | 0.961 | 0.983 | 1.001 | 0.948 | 7 | 28.1% | combinatorial_graph |  | above 0.7 |
| A | 4 | pop_009 | 0.968 | 0.972 | 0.964 | 0.982 | 1.003 | 0.996 | 7 | 28.0% | parametric_daqp |  | above 0.7 |
| D | 10 | rand_t10_x5_m20_s1 | 0.878 | 0.886 | 0.851 | 0.901 | 0.997 | 0.995 | 5 | 21.0% | combinatorial_graph |  | above 0.7 |
| B | 7 | pop_086 | 0.906 | 0.874 | 0.864 | 0.886 | 0.999 | 0.959 | 7 | 19.9% | parametric_daqp |  | above 0.7 |
| B | 6 | pop_017 | 0.854 | 0.864 | 0.858 | 0.874 | 0.998 | 0.995 | 7 | 19.0% | parametric_daqp | 36 | above 0.7 |
| B | 8 | pop_098 | 0.864 | 0.858 | 0.840 | 0.864 | 1.003 | 0.988 | 7 | 18.4% | parametric_daqp |  | above 0.7 |
| D | 8 | pop_007 | 0.860 | 0.854 | 0.794 | 0.906 | 1.003 | 0.944 | 5 | 18.1% | parametric_daqp | 555 | above 0.7 |
| B | 8 | pop_090 | 0.866 | 0.848 | 0.837 | 0.896 | 1.003 | 0.967 | 7 | 17.5% | combinatorial_graph |  | above 0.7 |
| D | 8 | rand_t8_x6_m24_s0 | 0.837 | 0.847 | 0.833 | 0.876 | 1.002 | 1.003 | 5 | 17.4% | combinatorial_graph |  | above 0.7 |
| B | 7 | pop_037 | 0.813 | 0.846 | 0.834 | 0.851 | 0.985 | 0.982 | 5 | 17.3% | parametric_daqp | 17 | above 0.7 |
| B | 8 | rand_t8_x5_m20_s1 | 0.840 | 0.843 | 0.837 | 0.848 | 1.005 | 1.007 | 5 | 17.0% | combinatorial_graph |  | above 0.7 |
| C | 6 | pop_081 | 0.840 | 0.842 | 0.826 | 0.891 | 1.001 | 1.002 | 7 | 16.9% | parametric_daqp |  | above 0.7 |
| B | 7 | pop_065 | 0.849 | 0.839 | 0.835 | 0.849 | 1.003 | 0.977 | 7 | 16.6% | combinatorial_graph |  | above 0.7 |
| B | 6 | masses3_N2 | 0.813 | 0.838 | 0.634 | 1.394 | 1.011 | 0.976 | 7 | 16.5% | combinatorial |  | above 0.7 |
| B | 8 | rand_t8_x6_m18_s0 | 0.825 | 0.835 | 0.832 | 0.843 | 0.992 | 1.001 | 5 | 16.2% | combinatorial_graph |  | above 0.7 |
| D | 7 | pop_097 | 0.883 | 0.826 | 0.821 | 0.836 | 1.000 | 0.932 | 5 | 15.3% | parametric_daqp | 98 | above 0.7 |
| D | 10 | masses5_N3 | 0.895 | 0.826 | 0.821 | 0.929 | 1.003 | 0.903 | 5 | 15.3% | combinatorial (see note) | 196 | above 0.7 |
| B | 6 | pop_053 | 0.819 | 0.823 | 0.818 | 0.829 | 0.998 | 1.002 | 7 | 15.0% | graph |  | above 0.7 |
| B | 8 | pop_016 | 0.847 | 0.821 | 0.817 | 0.828 | 1.001 | 0.973 | 7 | 14.7% | combinatorial_graph |  | above 0.7 |
| B | 7 | pop_080 | 0.854 | 0.819 | 0.813 | 1.001 | 0.995 | 0.989 | 7 | 14.5% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_027 | 0.844 | 0.814 | 0.802 | 0.851 | 1.006 | 0.967 | 7 | 14.0% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_069 | 0.832 | 0.812 | 0.806 | 0.817 | 1.003 | 0.973 | 7 | 13.8% | combinatorial_graph |  | above 0.7 |
| C | 7 | pop_004 | 0.782 | 0.805 | 0.763 | 0.838 | 1.021 | 0.996 | 7 | 13.0% | parametric_daqp |  | above 0.7 |
| B | 6 | rand_t6_x5_m20_s1 | 0.787 | 0.804 | 0.782 | 0.815 | 1.001 | 1.010 | 7 | 13.0% | combinatorial_graph |  | above 0.7 |
| B | 8 | pop_076 | 0.802 | 0.800 | 0.785 | 0.810 | 0.997 | 1.010 | 5 | 12.5% | combinatorial | 1 | above 0.7 |
| C | 7 | pop_085 | 0.798 | 0.800 | 0.785 | 0.875 | 1.006 | 0.998 | 7 | 12.4% | combinatorial_graph |  | above 0.7 |
| B | 6 | pop_084 | 0.795 | 0.797 | 0.793 | 0.808 | 1.000 | 1.011 | 7 | 12.2% | parametric_daqp | 3 | above 0.7 |
| B | 6 | pop_049 | 0.797 | 0.794 | 0.786 | 0.806 | 1.004 | 0.958 | 5 | 11.8% | graph | 1 | above 0.7 |
| B | 6 | pop_025 | 0.809 | 0.791 | 0.755 | 0.991 | 1.009 | 0.962 | 7 | 11.5% | parametric_daqp | 7 | above 0.7 |
| B | 6 | rand_t6_x6_m24_s0 | 0.779 | 0.789 | 0.773 | 0.792 | 1.005 | 1.008 | 5 | 11.3% | parametric_daqp | 73 | above 0.7 |
| B | 8 | masses4_N2 | 0.804 | 0.783 | 0.766 | 0.804 | 1.002 | 0.956 | 7 | 10.6% | combinatorial | 2 | above 0.7 |
| B | 6 | rand_t6_x5_m20_s0 | 0.777 | 0.782 | 0.779 | 0.831 | 1.004 | 0.992 | 7 | 10.5% | graph |  | above 0.7 |
| B | 8 | masses4_N3 | 0.839 | 0.780 | 0.769 | 0.802 | 0.997 | 0.929 | 5 | 10.3% | combinatorial (see note) | 63 | above 0.7 |
| B | 6 | pop_011 | 0.807 | 0.774 | 0.752 | 0.781 | 1.005 | 0.988 | 7 | 9.6% | graph |  | above 0.7 |
| A | 5 | pop_083 | 0.733 | 0.769 | 0.693 | 0.794 | 0.989 | 1.008 | 7 | 8.9% | parametric_daqp | 6 | above 0.7 |
| D | 10 | rand_t10_x6_m24_s0 | 0.771 | 0.767 | 0.755 | 0.769 | 0.998 | 0.983 | 5 | 8.7% | parametric_daqp | 923 | above 0.7 |
| A | 5 | pop_012 | 0.751 | 0.765 | 0.745 | 0.770 | 0.999 | 0.998 | 7 | 8.5% | graph |  | above 0.7 |
| B | 7 | pop_030 | 0.741 | 0.763 | 0.754 | 0.769 | 1.012 | 0.986 | 7 | 8.3% | graph |  | above 0.7 |
| D | 8 | pop_061 | 0.796 | 0.762 | 0.752 | 0.823 | 1.022 | 0.971 | 5 | 8.1% | parametric_daqp | 184 | above 0.7 |
| A | 5 | pop_075 | 0.751 | 0.761 | 0.753 | 0.764 | 0.999 | 1.008 | 7 | 8.0% | graph |  | above 0.7 |
| D | 8 | pop_028 | 0.820 | 0.760 | 0.751 | 0.791 | 0.998 | 0.926 | 5 | 7.9% | parametric_daqp | 863 | above 0.7 |
| C | 7 | pop_068 | 0.759 | 0.757 | 0.753 | 0.759 | 1.000 | 0.992 | 7 | 7.5% | parametric_daqp |  | above 0.7 |
| B | 6 | masses3_N3 | 0.748 | 0.732 | 0.720 | 0.860 | 1.005 | 0.948 | 7 | 4.4% | graph |  | above 0.7 |
| B | 10 | masses5_N2 | 0.752 | 0.720 | 0.711 | 0.723 | 1.002 | 0.948 | 7 | 2.7% | combinatorial | 4 | within noise of 0.7 |
| D | 10 | rand_t10_x6_m18_s0 | 0.722 | 0.715 | 0.714 | 0.726 | 0.999 | 1.003 | 5 | 2.1% | parametric_daqp | 185 | within noise of 0.7 |
| B | 8 | rand_t8_x5_m20_s0 | 0.705 | 0.710 | 0.707 | 0.715 | 0.999 | 1.005 | 7 | 1.4% | parametric_daqp | 6 | within noise of 0.7 |
| D | 8 | pop_032 | 0.741 | 0.708 | 0.670 | 0.715 | 1.000 | 0.961 | 5 | 1.1% | parametric_daqp | 558 | within noise of 0.7 |

## At or below 0.7, re-timed

| group | params | problem | gs8 ratio | gs9 median | min | max | A/A | new/old | tasks | cut to 0.7 | winner | winner regions missing | status |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---|
| B | 10 | rand_t10_x5_m20_s0 | 0.683 | 0.694 | 0.646 | 0.697 | 0.994 | 0.998 | 5 | 0.0% | parametric_daqp |  | at or below 0.7 |
| C | 7 | pop_054 | 0.715 | 0.692 | 0.688 | 0.702 | 1.001 | 0.961 | 7 | 0.0% | combinatorial_graph |  | at or below 0.7 |
| B | 7 | pop_005 | 0.722 | 0.687 | 0.677 | 0.698 | 1.002 | 0.940 | 5 | 0.0% | graph | 2 | at or below 0.7 |
| D | 7 | pop_091 | 0.720 | 0.686 | 0.653 | 0.709 | 0.998 | 0.952 | 5 | 0.0% | parametric_daqp | 538 | at or below 0.7 |
| C | 7 | pop_073 | 0.698 | 0.673 | 0.667 | 0.803 | 1.000 | 0.960 | 7 | 0.0% | combinatorial_graph |  | at or below 0.7 |
| guard | 2 | di_doc_N3 | 0.664 | 0.672 | 0.666 | 0.682 | 1.008 | 1.004 | 7 | 0.0% | geometric |  | at or below 0.7 |
| guard | 7 | pop_056 | 0.671 | 0.671 | 0.664 | 0.676 | 0.996 | 0.994 | 7 | 0.0% | parametric_daqp |  | at or below 0.7 |
| D | 8 | masses4_N4 | 0.742 | 0.669 | 0.657 | 0.684 | 0.994 | 0.892 | 5 | 0.0% | combinatorial (see note) | 264 | at or below 0.7 |
| B | 12 | masses6_N2 | 0.687 | 0.667 | 0.590 | 0.764 | 0.996 | 0.955 | 7 | 0.0% | combinatorial | 4 | at or below 0.7 |
| A | 5 | pop_008 | 0.659 | 0.663 | 0.651 | 0.690 | 0.998 | 0.988 | 5 | 0.0% | graph |  | at or below 0.7 |
| C | 2 | dinv_N8 | 0.658 | 0.660 | 0.650 | 0.686 | 0.997 | 1.000 | 7 | 0.0% | geometric |  | at or below 0.7 |
| guard | 10 | rand_t10_x5_m15_s0 | 0.656 | 0.656 | 0.655 | 0.657 | 0.999 | 0.994 | 7 | 0.0% | parametric_daqp |  | at or below 0.7 |
| B | 6 | masses3_N4 | 0.698 | 0.640 | 0.556 | 0.677 | 0.996 | 0.922 | 7 | 0.0% | graph | 1 | at or below 0.7 |
| guard | 8 | rand_t8_x5_m15_s0 | 0.635 | 0.639 | 0.630 | 0.644 | 0.992 | 1.001 | 7 | 0.0% | parametric_daqp |  | at or below 0.7 |
| guard | 2 | di_N4 | 0.627 | 0.639 | 0.618 | 0.762 | 1.001 | 0.988 | 7 | 0.0% | geometric |  | at or below 0.7 |
| guard | 4 | pop_077 | 0.657 | 0.629 | 0.606 | 0.643 | 0.996 | 1.005 | 7 | 0.0% | graph |  | at or below 0.7 |
| guard | 2 | di_N12 | 0.619 | 0.628 | 0.491 | 0.671 | 0.995 | 1.005 | 7 | 0.0% | geometric |  | at or below 0.7 |
| guard | 2 | di_N10 | 0.612 | 0.625 | 0.615 | 0.630 | 1.002 | 0.993 | 7 | 0.0% | geometric |  | at or below 0.7 |
| A | 4 | masses2_N4 | 0.624 | 0.618 | 0.543 | 0.653 | 0.984 | 0.972 | 7 | 0.0% | graph |  | at or below 0.7 |
| guard | 4 | pop_023 | 0.632 | 0.613 | 0.607 | 0.625 | 0.997 | 0.991 | 7 | 0.0% | graph |  | at or below 0.7 |
| B | 6 | pop_018 | 0.601 | 0.610 | 0.609 | 0.633 | 1.003 | 1.008 | 5 | 0.0% | parametric_daqp | 71 | at or below 0.7 |
| A | 4 | pop_043 | 0.595 | 0.601 | 0.464 | 0.603 | 0.994 | 0.998 | 7 | 0.0% | graph |  | at or below 0.7 |
| guard | 14 | masses7_N2 | 0.624 | 0.570 | 0.348 | 1.359 | 1.023 | 0.844 | 7 | 0.0% | combinatorial | 4 | at or below 0.7 |
| control | 6 | pop_046 | 0.558 | 0.555 | 0.549 | 0.560 | 0.993 | 0.998 | 7 | 0.0% | graph |  | at or below 0.7 |
| D | 6 | masses3_N5 | 0.614 | 0.553 | 0.502 | 0.566 | 0.996 | 0.889 | 5 | 0.0% | graph | 3 | at or below 0.7 |
| control | 12 | rand_t12_x5_m15_s0 | 0.483 | 0.484 | 0.482 | 0.490 | 0.996 | 1.001 | 7 | 0.0% | graph |  | at or below 0.7 |
| guard | 6 | masses3_N6 | 0.479 | 0.414 | 0.406 | 0.423 | 0.993 | 0.873 | 5 | 0.0% | graph | 6 | at or below 0.7 |
| control | 3 | sys3x2_N6 | 0.395 | 0.398 | 0.395 | 0.402 | 1.003 | 1.003 | 7 | 0.0% | geometric |  | at or below 0.7 |
| control | 14 | rand_t14_x5_m15_s0 | 0.400 | 0.391 | 0.329 | 0.496 | 0.956 | 0.988 | 7 | 0.0% | graph |  | at or below 0.7 |
| control | 16 | rand_t16_x5_m15_s0 | 0.362 | 0.355 | 0.346 | 0.376 | 1.003 | 1.000 | 7 | 0.0% | graph |  | at or below 0.7 |

## Carried (31)

| problem | group | ratio carried | source |
|---|---|---:|---|
| di_N6 | carried | 0.640 | goal status 7 or 4 |
| rand_t12_x5_m20_s0 | carried | 0.611 | goal status 7 or 4 |
| pop_047 | carried | 0.601 | goal status 7 or 4 |
| di_N15 | carried | 0.580 | goal status 7 or 4 |
| sys3x2_N3 | carried | 0.568 | goal status 7 or 4 |
| masses2_N5 | carried | 0.563 | goal status 7 or 4 |
| masses8_N2 | carried | 0.561 | goal status 7 or 4 |
| sys3x2_N4 | carried | 0.560 | goal status 7 or 4 |
| masses2_N6 | carried | 0.541 | goal status 7 or 4 |
| di_N30 | carried | 0.525 | goal status 7 or 4 |
| di_N20 | carried | 0.517 | goal status 7 or 4 |
| pop_096 | carried | 0.516 | goal status 7 or 4 |
| pop_062 | carried | 0.512 | goal status 7 or 4 |
| di_N25 | carried | 0.489 | goal status 7 or 4 |
| sys3x2_N5 | carried | 0.487 | goal status 7 or 4 |
| masses2_N7 | carried | 0.473 | goal status 7 or 4 |
| pop_040 | carried | 0.473 | goal status 7 or 4 |
| masses2_N8 | carried | 0.430 | goal status 7 or 4 |
| dinv_N6 | carried | 0.413 | goal status 7 or 4 |
| masses3_N7 | carried | 0.389 | goal status 7 or 4 |
| pop_048 | carried | 0.389 | goal status 7 or 4 |
| di_N8 | carried | 0.385 | goal status 7 or 4 |
| masses2_N10 | carried | 0.379 | goal status 7 or 4 |
| pop_088 | carried | 0.354 | goal status 7 or 4 |
| sys3x2_N7 | carried | 0.307 | goal status 7 or 4 |
| dinv_N4 | carried | 0.283 | goal status 7 or 4 |
| masses2_N12 | carried | 0.272 | goal status 7 or 4 |
| pop_070 | carried | 0.060 | goal status 7 or 4 |
| pop_019 | carried | 0.055 | goal status 7 or 4 |
| pop_057 | carried | 0.017 | goal status 7 or 4 |
| pop_001 | carried | 0.014 | goal status 7 or 4 |

Tasks: 640; nodes (44): a001 (76), a002 (2), a004 (49), a005 (54), a007 (23), a008 (51), a011 (5), a012 (38), a013 (4), a014 (1), a020 (5), a021 (5), a022 (14), a023 (9), a025 (9), a026 (16), a029 (28), a030 (29), a033 (9), a034 (21), a035 (26), a036 (19), a037 (13), a039 (10), a040 (18), a042 (5), a043 (1), a044 (7), a045 (1), a047 (9), a050 (1), a051 (2), a055 (9), a059 (2), a060 (4), a064 (1), a067 (4), a068 (2), a072 (1), a075 (2), a076 (17), a077 (3), a078 (31), a080 (4); load at task start and end: median 67, range 13 to 109.
Competitors returning more regions than mplcp: [('rand_t10_x6_m18_s0', 'graph', 15313, 15312)]
Winner returns a different region count than mplcp on 29 of 80 re-timed problems.
Solvers with more than one region count across the tasks of a problem: none
