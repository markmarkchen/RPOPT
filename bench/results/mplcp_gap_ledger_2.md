# Diagnosis 2 of the 6 to 10 parameter gap: where mplcp still loses to the best other solver, and why (main 6ca552e, branch `diag2-ledger`)

Measurement only, no solver change. Serial, one 1-CPU Negishi task per solve or per alternation (AMD EPYC 7763, shared nodes), release build with fat LTO. Base `a6a7e48` (source tree identical to 6ca552e, goal status 4).
This repeats `mplcp_gap_ledger.md` (tools `gap_pair`, `gap_ledger`, `lp_census --pair`), `mplcp_structure.md` (`structure_feat`, partial correlations, m sweep) and answers six extra questions (section 5).

## Instrumentation (not for merge)

* **Rank-1 phase timers.** Under the default `MPLCP_R1COST` mask (14) the flat member loop `rank1_members_flat` records no phase timers. I added gated laps to it on the branch (feature `radius_split`, off by default; `src/algorithms/mplcp.rs`): slots 1 to 5 of the existing rank-1 table (polytope setup, cuts, witness, two-row test plus DAQP, LP). I did not cherry-pick the per-facet timers of tag `mix-ceiling-0d6dff7` (that tag is not an ancestor of `a6a7e48`: 247 files differ). The laps cost one clock read per phase; the timer solves carry about 1% to 3% overhead, as in the first ledger.
* **Builder boundary switches** (question 3): `mplcp::set_builder_boundary(clip_max, chain_min)` in `mplcp_build.rs`, default (5, 6) = main; the clip key array is widened from 7 to 10 slots so that the clip can run at 6 to 8 parameters. Example `builder_ab`.
* **New examples:** `gap_pair_long` (pair timing above 5 s), `builder_ab`. Branch head `ae06408`. None of the code is for merge; only this file, the hand-off and `mplcp_gap_ledger_2_raw/` merge.
* **Winner work units** (question 2) come from the existing census counters (`CandGen`, `CombGen`, `CombRankFail`, `CombInfeasible`, `Dup`, `PdTests`, `PdLicq`, `PdEmpty`, LP and QP calls by purpose); no new winner instrumentation was needed.
* **Binaries** (md5 prefix): `gap_pair` d19e4db1 and `gap_pair_long` 52953b17 and `builder_ab` 109e5303 (plain release), `gap_ledger` 2fce82dd and `structure_feat` 5537bc1f (`radius_split`), `lp_census` 463dabe9 (`lp_census`), `alg_time` af771f2e (the goal status 4 binary). Built once by job 46045232 (`dl_build`, singleton, node-local `/tmp/$USER-dl-$SLURM_JOB_ID`, `timeout 20m`, sources extracted with `tar -m`); copies in `/scratch/negishi/hsuhsing/diag2/bin`. A first build job failed (a file missing from the commit), no run used it.

## Method

* **Problems (46).** Every 6, 7, 8 and 10 parameter problem with mplcp / best above 0.93 in either comparison of goal status 4 (40 problems), plus 6 winners as controls (pop_030, pop_005, pop_018, pop_076, rand_t8_x5_m15_s0, rand_t10_x5_m15_s0). The winner is the comparison 1 winner, except on `masses`, where it is the rule 2 winner (graph or combinatorial): `parametric_daqp` loses thin regions there.
* **Phase 0.** One task per (problem, alternation), 5 alternations: `gap_pair` solves mplcp, the winner and a second mplcp (A/A) in shuffled order (one discarded solve, then 1, 3, 7, 51 or 301 timed solves by size; the ratio is computed inside the task, the table gives the median of 5). Five problems above 5 s (pop_097, masses4_N4, masses5_N3, rand_t8_x6_m24_s0, rand_t10_x6_m24_s0): one task per (problem, alternation, pair), pair = (mplcp, winner) or (mplcp, mplcp) as A/A, 2 solves each in shuffled rounds. 255 tasks.
* **Phase 1.** One cold solve per (problem, solver) with the phase timers (`gap_ledger`) and one with the census (`lp_census --pair`): 184 tasks for the 46 problems, 78 for the series of question 2. Shares come from the timer solve and are scaled to the paired median time. A single cold solve of a problem under about 5 ms carries start-up noise (pop_054 and pop_073 "other" time); read their shares as indicative.
* **Gap split.** As in the first ledger (exact decomposition of T_m - T_w into extra regions, build events, build cost per event, non-build events, non-build unit cost); non-build events here are LPs outside the build plus QPs (the `PdTests` events of the first ledger are not added), so the "count" term of the non-build part is slightly different from the first ledger.
* **Phase 2 (structure).** `structure_feat` on the 63 problems with 6 to 12 parameters (goal status 4 list) and on 24 further problems of the sweeps, ratios from goal status 4 (comparison 2). m sweep: `alg_time` (mplcp and the A/A copy, 3 alternations) on the 15 sweep files of the first study, the other solvers' times taken from the first study (baseline unchanged), so the sweep ratio is a cross-run ratio (A/A of the sweep tasks 0.996 to 1.013). 120 `builder_ab` tasks (question 3).
* **Cost:** about 4.5 CPU-hours of 1-CPU tasks plus 0.9 CPU-hours of builds. Peak memory below the 1.9 GB requested on all tasks. No other solver was re-run except in the paired tasks.
* **Noise.** A/A median over the 46 problems 1.000, range 0.979 to 1.025. A ratio from 0.93 to 1.07 is within noise.

## Answer in eight lines

1. **The gap is much smaller than in diagnosis 1.** Of the 40 problems that were at or above 0.93 in goal status 4, 20 are above 1.0 in the paired re-time and 8 above 1.07 (pop_021 1.26, masses5_N3 1.19, pop_081 1.14 at 0.07 ms, pop_010 1.15 at 6 ms with a noisy range 0.89 to 1.42, masses4_N3 1.12, pop_086 1.12, masses4_N4 1.09, pop_073 1.08); the first ledger had 26 of 34 above 1.07. On the 30 problems common to both ledgers (26 with more than 100 regions) the paired ratio moved by 0.91 (geometric mean now over then, the 26 larger ones), mplcp's per-region search time by 0.80 and its build time by 0.92; the winners' per-region build time did not change (1.01).
2. **What is left sits in one place: the non-build unit cost.** Among the 20 problems above 1.0 the mean gap is +6.2% of mplcp's time: non-build unit cost +20.3, extra regions +0.4, and gains of build unit cost -7.9, non-build event count -4.5, build event count -2.1. mplcp's build per region is cheaper than the winner's on 41 of 46 problems (median 0.88 of the winner's); its search plus other time is dearer than the winner's non-build time on 39 of 46 (median 1.9 times; rank-1 enumeration, mostly facets that return no candidate).
3. **Driver 1 (Case-2 facets per region) is still the cause.** Partial correlation of Case-2 share with log(ratio), parameter count fixed, 6 to 12 parameters: 0.61 (first study 0.59), the strongest feature again (aset_over_nx 0.61, nx -0.61). The Case-2 share itself is unchanged (median 0.444 then and now), as it is a property of the problems; what shrank is the cost per Case-2 facet.
4. **Controlled m sweep (rand, t = 8, x = 5):** ratio 0.77, 0.84, 0.95, 1.02, 1.02 for m = 10, 15, 20, 25, 30 (median of 3 seeds; first study 0.93, 0.95, 1.11, 1.19, 1.16): the same slope, shifted down by about 0.1 to 0.17; the crossing of 1.0 moved from m of about 16 to about 23. Case-2 facets per region rise 4.7 to 10.8 while facets per region stay at 22.
5. **Parameter count is not the cause (question 1).** Within families the ratio falls as parameters rise (masses N2 1.04 at 6 to 0.56 at 16, rand m15 0.81 at 8 to 0.46 at 16). In a regression on family, parameters, Case-2 share and log regions the parameter term is 0.001 (p = 0.95). The 7 to 10 band is the problems that fall in it: pop with a Case-2 share of about 0.6 and masses with k of 4 or 5.
6. **The builder boundary is correctly placed and is not what makes 6 to 10 parameters hard (question 3).** Forcing the LP path at 4 and 5 parameters costs 0.89 to 1.44 times (median 1.10); forcing the clip at 6, 7 and 8 costs 1.6 to 2.8, 4.8 to 8.0 and 5.8 to 6.5 times. The jump from 0.26 (5 parameters) to 0.84 (6) is 3.3 times and the builder explains at most 1.4 of it.
7. **The 10 parameter bump is one problem (question 4).** Band geometric mean 1.093 against any solver, 0.955 against complete partitions (0.914 without masses5_N3); the paired ratio of rand_t10_x5_m20_s1 is 1.006 (goal status 4: 1.055), so the real loss is masses5_N3 (1.19 paired, 1.25 goal status 4). Its mechanism differs: the box chain is switched off, 39% of builds take the shared builder (42% of the solve), thin regions are 42% of the output, and 12% of the solve lies outside both the builds and `adjacent` (unexplained, see lever 3).
8. **Remaining levers, ceilings (share of the solve, mean over the 20 problems above 1.0):** rank-1 searches that return no candidate 11.3 (of which member machinery 4.3, prologue 3.3, a further 3.7 not attributed to a phase), box-chain engine fallbacks 3.4, masses-only unexplained loop time 9.5 to 12.2 on masses4_N4 and masses5_N3, refused builds 1.5, per-region overhead 1.2, tableau 0.5. The earlier measured ceilings for replacing the member tests (1.7%) and for proving empties differently (0.35 to 1.9%) cap what lever 1 can deliver.

## 1. Paired re-time (phase 0)

### T1. Paired timing against the winner (phase 0)

| family | params | problem | role | regions mplcp / winner | winner | mplcp ms | winner ms | ratio (median) | range | A/A | goal status 4 | n tasks | nodes | load at start (median) |
|---|---:|---|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|
| masses | 6 | masses3_N2 | sel | 169 / 169 | graph | 17.59 | 17.04 | 1.032 | 0.84 to 1.03 | 1.000 | 1.040 | 5 | 1 | 90 |
| masses | 6 | masses3_N3 | sel | 955 / 955 | graph | 158.55 | 168.28 | 0.943 | 0.94 to 0.95 | 1.005 | 0.939 | 5 | 1 | 90 |
| masses | 6 | masses3_N4 | sel | 3643 / 3642 | graph | 932.02 | 1041.52 | 0.895 | 0.88 to 0.91 | 0.999 | 0.898 | 5 | 2 | 95 |
| pop | 6 | pop_017 | sel | 4142 / 4106 | parametric_daqp | 460.62 | 453.99 | 1.006 | 0.99 to 1.03 | 1.002 | 1.031 | 5 | 1 | 95 |
| pop | 6 | pop_025 | sel | 5441 / 5434 | parametric_daqp | 630.74 | 674.94 | 0.935 | 0.92 to 0.96 | 0.996 | 0.944 | 5 | 3 | 92 |
| pop | 6 | pop_049 | sel | 9341 / 9340 | graph | 1124.78 | 1197.92 | 0.933 | 0.92 to 0.95 | 1.006 | 0.945 | 5 | 1 | 50 |
| pop | 6 | pop_053 | sel | 2441 / 2441 | graph | 203.44 | 210.06 | 0.970 | 0.91 to 0.98 | 0.979 | 0.946 | 5 | 2 | 74 |
| pop | 6 | pop_081 | sel | 4 / 4 | parametric_daqp | 0.07 | 0.06 | 1.139 | 1.11 to 1.17 | 1.001 | 1.000 | 5 | 2 | 54 |
| rand | 6 | rand_t6_x5_m20_s0 | sel | 1774 / 1774 | graph | 137.69 | 146.54 | 0.940 | 0.94 to 0.94 | 1.000 | 0.979 | 5 | 1 | 49 |
| rand | 6 | rand_t6_x5_m20_s1 | sel | 5063 / 5063 | combinatorial_graph | 438.13 | 480.41 | 0.913 | 0.90 to 0.92 | 1.001 | 0.980 | 5 | 1 | 49 |
| pop | 7 | pop_004 | sel | 247 / 247 | parametric_daqp | 19.55 | 22.08 | 0.877 | 0.87 to 0.89 | 1.001 | 0.939 | 5 | 2 | 84 |
| pop | 7 | pop_021 | sel | 679 / 679 | combinatorial_graph | 83.12 | 65.57 | 1.263 | 1.25 to 1.28 | 1.025 | 1.238 | 5 | 1 | 84 |
| pop | 7 | pop_037 | sel | 18615 / 18598 | parametric_daqp | 2332.04 | 2405.49 | 0.972 | 0.97 to 0.99 | 0.999 | 1.002 | 5 | 2 | 49 |
| pop | 7 | pop_054 | sel | 20 / 20 | combinatorial_graph | 1.37 | 1.31 | 1.052 | 1.04 to 1.06 | 1.000 | 1.127 | 5 | 2 | 49 |
| pop | 7 | pop_056 | sel | 107 / 107 | parametric_daqp | 6.41 | 6.89 | 0.932 | 0.93 to 0.98 | 1.013 | 1.007 | 5 | 1 | 58 |
| pop | 7 | pop_065 | sel | 1089 / 1089 | combinatorial | 133.50 | 129.40 | 1.031 | 1.02 to 1.04 | 0.999 | 1.080 | 5 | 1 | 58 |
| pop | 7 | pop_068 | sel | 86 / 86 | parametric_daqp | 5.33 | 6.07 | 0.878 | 0.87 to 0.88 | 0.999 | 0.943 | 5 | 1 | 60 |
| pop | 7 | pop_073 | sel | 23 / 23 | combinatorial_graph | 1.89 | 1.75 | 1.084 | 1.08 to 1.09 | 1.006 | 1.166 | 5 | 1 | 60 |
| pop | 7 | pop_080 | sel | 273 / 273 | graph | 21.56 | 21.63 | 0.986 | 0.98 to 1.05 | 1.006 | 0.963 | 5 | 1 | 60 |
| pop | 7 | pop_085 | sel | 121 / 121 | parametric_daqp | 8.09 | 8.59 | 0.939 | 0.91 to 0.96 | 1.009 | 0.996 | 5 | 1 | 60 |
| pop | 7 | pop_086 | sel | 3625 / 3625 | combinatorial | 716.49 | 644.73 | 1.115 | 1.10 to 1.17 | 1.002 | 1.116 | 5 | 2 | 60 |
| pop | 7 | pop_097 | sel | 20574 / 20476 | parametric_daqp | 5093.11 | 4947.17 | 1.030 | 1.03 to 1.11 | 0.997 | 1.057 | 5 | 1 | 52 |
| masses | 8 | masses4_N2 | sel | 327 / 325 | combinatorial | 79.31 | 77.15 | 1.026 | 1.01 to 1.05 | 0.998 | 1.025 | 5 | 1 | 92 |
| masses | 8 | masses4_N3 | sel | 2954 / 2891 | combinatorial | 1537.16 | 1379.81 | 1.121 | 1.11 to 1.13 | 0.995 | 1.138 | 5 | 2 | 92 |
| masses | 8 | masses4_N4 | sel | 16343 / 16078 | combinatorial | 15140.87 | 13877.24 | 1.089 | 1.07 to 1.09 | 1.003 | 1.180 | 5 | 1 | 53 |
| pop | 8 | pop_007 | sel | 12235 / 11680 | parametric_daqp | 2960.32 | 2967.25 | 0.996 | 1.00 to 1.00 | 0.998 | 0.980 | 5 | 1 | 49 |
| pop | 8 | pop_010 | sel | 36 / 36 | parametric_daqp | 6.06 | 5.49 | 1.148 | 0.89 to 1.42 | 1.000 | 1.171 | 5 | 2 | 79 |
| pop | 8 | pop_016 | sel | 384 / 384 | combinatorial_graph | 57.92 | 57.90 | 1.002 | 1.00 to 1.06 | 1.000 | 1.065 | 5 | 2 | 71 |
| pop | 8 | pop_027 | sel | 1472 / 1472 | combinatorial | 275.27 | 273.35 | 1.006 | 1.01 to 1.02 | 1.002 | 1.052 | 5 | 1 | 68 |
| pop | 8 | pop_069 | sel | 26 / 26 | combinatorial_graph | 3.35 | 3.32 | 1.006 | 1.00 to 1.02 | 1.001 | 1.068 | 5 | 2 | 68 |
| pop | 8 | pop_090 | sel | 438 / 438 | combinatorial_graph | 75.13 | 71.93 | 1.045 | 1.04 to 1.05 | 1.000 | 1.099 | 5 | 2 | 69 |
| pop | 8 | pop_098 | sel | 269 / 269 | combinatorial_graph | 42.63 | 40.16 | 1.052 | 1.03 to 1.06 | 0.999 | 1.078 | 5 | 2 | 55 |
| rand | 8 | rand_t8_x5_m20_s1 | sel | 8737 / 8737 | combinatorial_graph | 1250.76 | 1309.50 | 0.953 | 0.82 to 0.96 | 1.000 | 0.953 | 5 | 1 | 51 |
| rand | 8 | rand_t8_x6_m18_s0 | sel | 9378 / 9378 | combinatorial_graph | 1112.05 | 1178.09 | 0.946 | 0.94 to 0.95 | 0.996 | 0.972 | 5 | 1 | 50 |
| rand | 8 | rand_t8_x6_m24_s0 | sel | 32476 / 32476 | combinatorial_graph | 5427.69 | 5754.02 | 0.946 | 0.91 to 0.95 | 1.003 | 0.977 | 5 | 1 | 53 |
| masses | 10 | masses5_N2 | sel | 373 / 369 | combinatorial | 156.62 | 181.38 | 0.864 | 0.84 to 0.87 | 1.000 | 0.894 | 5 | 1 | 50 |
| masses | 10 | masses5_N3 | sel | 5273 / 5077 | combinatorial | 7188.17 | 6088.70 | 1.191 | 1.18 to 1.21 | 1.000 | 1.246 | 5 | 2 | 64 |
| rand | 10 | rand_t10_x5_m20_s0 | sel | 6124 / 6124 | parametric_daqp | 1127.20 | 1389.95 | 0.806 | 0.80 to 0.82 | 0.992 | 0.954 | 5 | 1 | 51 |
| rand | 10 | rand_t10_x5_m20_s1 | sel | 14849 / 14849 | combinatorial_graph | 3236.49 | 3205.03 | 1.006 | 0.99 to 1.12 | 1.006 | 1.055 | 5 | 2 | 78 |
| rand | 10 | rand_t10_x6_m24_s0 | sel | 71221 / 70298 | parametric_daqp | 17709.23 | 19694.22 | 0.902 | 0.90 to 0.91 | 1.003 | 0.948 | 5 | 1 | 65 |
| pop | 7 | pop_030 | ctrl | 286 / 286 | graph | 17.51 | 21.74 | 0.801 | 0.76 to 0.89 | 1.001 | 0.824 | 5 | 1 | 78 |
| pop | 7 | pop_005 | ctrl | 10289 / 10287 | graph | 1870.91 | 2173.71 | 0.862 | 0.85 to 0.86 | 0.996 | 0.879 | 5 | 1 | 78 |
| pop | 6 | pop_018 | ctrl | 20800 / 20729 | parametric_daqp | 2024.48 | 3015.09 | 0.678 | 0.67 to 0.73 | 1.000 | 0.707 | 5 | 2 | 78 |
| rand | 8 | rand_t8_x5_m15_s0 | ctrl | 1035 / 1035 | parametric_daqp | 88.66 | 112.92 | 0.795 | 0.76 to 0.87 | 0.996 | 0.805 | 5 | 2 | 79 |
| pop | 8 | pop_076 | ctrl | 15008 / 15007 | combinatorial | 2023.58 | 2353.10 | 0.858 | 0.85 to 0.91 | 0.997 | 0.755 | 5 | 2 | 51 |
| rand | 10 | rand_t10_x5_m15_s0 | ctrl | 1859 / 1859 | parametric_daqp | 260.02 | 361.34 | 0.718 | 0.71 to 0.73 | 1.000 | 0.771 | 5 | 2 | 74 |

A/A median over the problems 1.000, range 0.979 to 1.025.



## 2. Gap ledger (phase 1)

### 2.1 Gap split

The five parts add to the gap (exactly, checked on all rows). "Build: events per region" is mplcp's difference in build events (LPs plus box-chain objectives) times the winner's cost per event; "build: cost per event" is the difference in cost per event; "search+other: event count" is the difference in LPs and QPs outside the build; "search+other: non-LP and unit cost" is the rest (rank-1 enumeration, multiplier support, member lookups, tableau, queue). Rows whose ratio is inside 0.93 to 1.07 are noise-level and are not losses.

### T2. Gap split (percent of mplcp time; the five parts add to the gap)

| problem | ratio | gap ms | gap % | extra regions | build: events per region | build: cost per event | search+other: event count | search+other: non-LP and unit cost | read as |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| masses3_N2 | 1.032 | 0.55 | 3.1 | 0.0 | 0.4 | -7.9 | -8.7 | 19.3 | noise (0.93 to 1.07) |
| masses3_N3 | 0.943 | -9.73 | -6.1 | 0.0 | -5.3 | 5.6 | -16.4 | 9.9 | noise (0.93 to 1.07) |
| masses3_N4 | 0.895 | -109.50 | -11.7 | 0.0 | -10.0 | -4.6 | -16.9 | 19.8 | mplcp faster |
| pop_017 | 1.006 | 6.63 | 1.4 | 0.9 | -3.4 | -4.7 | 0.0 | 8.6 | noise (0.93 to 1.07) |
| pop_025 | 0.935 | -44.20 | -7.0 | 0.1 | -3.0 | -13.2 | 0.0 | 9.1 | noise (0.93 to 1.07) |
| pop_049 | 0.933 | -73.14 | -6.5 | 0.0 | -0.1 | -9.0 | -11.9 | 14.5 | noise (0.93 to 1.07) |
| pop_053 | 0.970 | -6.62 | -3.3 | 0.0 | -0.0 | -3.2 | -12.9 | 12.9 | noise (0.93 to 1.07) |
| pop_081 | 1.139 | 0.01 | 12.1 | 0.0 | -3.5 | -16.8 | 5.8 | 26.6 |  |
| rand_t6_x5_m20_s0 | 0.940 | -8.85 | -6.4 | 0.0 | 0.1 | -12.8 | -10.0 | 16.4 | noise (0.93 to 1.07) |
| rand_t6_x5_m20_s1 | 0.913 | -42.28 | -9.6 | 0.0 | -0.5 | -16.6 | -12.8 | 20.3 | mplcp faster |
| pop_004 | 0.877 | -2.53 | -13.0 | 0.0 | -4.8 | 0.8 | 18.9 | -27.9 | mplcp faster |
| pop_021 | 1.263 | 17.55 | 21.1 | 0.0 | -0.2 | -3.6 | -1.5 | 26.4 |  |
| pop_037 | 0.972 | -73.45 | -3.1 | 0.1 | -3.6 | -11.9 | 0.0 | 12.3 | noise (0.93 to 1.07) |
| pop_054 | 1.052 | 0.06 | 4.3 | 0.0 | -2.4 | -49.8 | -10.5 | 67.0 | noise (0.93 to 1.07) |
| pop_056 | 0.932 | -0.48 | -7.5 | 0.0 | -5.4 | -2.1 | 36.5 | -36.5 | noise (0.93 to 1.07) |
| pop_065 | 1.031 | 4.10 | 3.1 | 0.0 | -3.4 | -2.1 | -8.8 | 17.3 | noise (0.93 to 1.07) |
| pop_068 | 0.878 | -0.74 | -13.9 | 0.0 | -6.0 | -14.4 | 0.0 | 6.5 | mplcp faster |
| pop_073 | 1.084 | 0.14 | 7.6 | 0.0 | -1.3 | 18.5 | -26.9 | 17.3 |  |
| pop_080 | 0.986 | -0.07 | -0.3 | 0.0 | -1.0 | -8.7 | -11.0 | 20.4 | noise (0.93 to 1.07) |
| pop_085 | 0.939 | -0.50 | -6.1 | 0.0 | -4.7 | -4.2 | 13.3 | -10.5 | noise (0.93 to 1.07) |
| pop_086 | 1.115 | 71.76 | 10.0 | 0.0 | -2.0 | 8.6 | -6.7 | 10.2 |  |
| pop_097 | 1.030 | 145.95 | 2.9 | 0.5 | -2.1 | -5.5 | 0.0 | 10.0 | noise (0.93 to 1.07) |
| masses4_N2 | 1.026 | 2.16 | 2.7 | 0.6 | -1.9 | -7.3 | -3.9 | 15.2 | noise (0.93 to 1.07) |
| masses4_N3 | 1.121 | 157.35 | 10.2 | 2.0 | -2.9 | 3.1 | -4.0 | 12.0 |  |
| masses4_N4 | 1.089 | 1263.63 | 8.3 | 1.5 | -2.5 | 5.9 | -12.5 | 15.8 |  |
| pop_007 | 0.996 | -6.93 | -0.2 | 4.8 | -2.0 | -4.2 | 0.0 | 1.1 | noise (0.93 to 1.07) |
| pop_010 | 1.148 | 0.57 | 9.4 | 0.0 | -1.8 | -10.7 | 11.7 | 10.1 |  |
| pop_016 | 1.002 | 0.02 | 0.0 | 0.0 | 0.5 | -19.1 | -2.9 | 21.6 | noise (0.93 to 1.07) |
| pop_027 | 1.006 | 1.92 | 0.7 | 0.0 | -3.1 | -6.3 | -5.7 | 15.7 | noise (0.93 to 1.07) |
| pop_069 | 1.006 | 0.03 | 0.9 | 0.0 | -2.4 | -22.4 | -2.5 | 28.1 | noise (0.93 to 1.07) |
| pop_090 | 1.045 | 3.20 | 4.3 | 0.0 | -0.1 | -6.1 | -3.6 | 14.1 | noise (0.93 to 1.07) |
| pop_098 | 1.052 | 2.47 | 5.8 | 0.0 | 0.1 | -10.3 | -4.7 | 20.8 | noise (0.93 to 1.07) |
| rand_t8_x5_m20_s1 | 0.953 | -58.74 | -4.7 | 0.0 | -0.4 | -26.4 | -5.6 | 27.6 | noise (0.93 to 1.07) |
| rand_t8_x6_m18_s0 | 0.946 | -66.04 | -5.9 | 0.0 | -0.1 | -24.8 | -6.4 | 25.3 | noise (0.93 to 1.07) |
| rand_t8_x6_m24_s0 | 0.946 | -326.33 | -6.0 | 0.0 | -0.2 | -22.0 | -15.6 | 31.8 | noise (0.93 to 1.07) |
| masses5_N2 | 0.864 | -24.75 | -15.8 | 1.3 | 10.2 | -36.1 | -3.0 | 11.8 | mplcp faster |
| masses5_N3 | 1.191 | 1099.47 | 15.3 | 3.3 | -1.5 | -3.5 | -2.4 | 19.5 |  |
| rand_t10_x5_m20_s0 | 0.806 | -262.75 | -23.3 | 0.0 | -17.2 | -20.1 | 0.0 | 14.0 | mplcp faster |
| rand_t10_x5_m20_s1 | 1.006 | 31.46 | 1.0 | 0.0 | -9.1 | -18.1 | -1.4 | 29.6 | noise (0.93 to 1.07) |
| rand_t10_x6_m24_s0 | 0.902 | -1984.99 | -11.2 | 1.5 | -13.3 | -13.8 | 0.0 | 14.4 | mplcp faster |
| pop_030 | 0.801 | -4.23 | -24.2 | 0.0 | -0.5 | -23.0 | -8.0 | 7.3 | mplcp faster |
| pop_005 | 0.862 | -302.80 | -16.2 | 0.0 | 0.0 | -8.0 | -20.9 | 12.7 | mplcp faster |
| pop_018 | 0.678 | -990.61 | -48.9 | 0.5 | -3.8 | -14.6 | 0.0 | -31.1 | mplcp faster |
| rand_t8_x5_m15_s0 | 0.795 | -24.26 | -27.4 | 0.0 | -6.1 | -25.6 | 0.0 | 4.4 | mplcp faster |
| pop_076 | 0.858 | -329.52 | -16.3 | 0.0 | -3.7 | -19.2 | -12.5 | 19.0 | mplcp faster |
| rand_t10_x5_m15_s0 | 0.718 | -101.32 | -39.0 | 0.0 | -22.5 | -28.9 | 0.0 | 12.4 | mplcp faster |



Mean over the problems above 1.0 (20): gap 6.2%, extra regions 0.4, build events -2.1, build cost per event -7.9, non-build event count -4.5, non-build unit cost +20.3. Over the 8 above 1.07: gap 11.8%, extra regions 0.8, build events -2.0, build cost per event +0.2, non-build event count -4.6, non-build unit cost +17.2. Over all 46: gap -4.6%.

### 2.2 Time per output region (us), side by side

### T3. Time per output region, side by side (us)

| problem | mplcp build | mplcp search | mplcp other | mplcp total | winner build | winner non-build | winner total | build events per region (m / w) | us per build event (m / w) | non-build events per region (m / w) |
|---|---:|---:|---:|---:|---:|---:|---:|---|---|---|
| masses3_N2 | 81.9 | 15.3 | 6.8 | 104.1 | 89.7 | 11.1 | 100.8 | 23.0 / 22.9 | 3.55 / 3.91 | 0.61 / 3.29 |
| masses3_N3 | 136.8 | 23.4 | 5.8 | 166.0 | 136.2 | 40.0 | 176.2 | 31.4 / 33.5 | 4.36 / 4.06 | 1.58 / 4.94 |
| masses3_N4 | 183.0 | 54.1 | 18.7 | 255.8 | 220.3 | 65.6 | 286.0 | 40.0 / 45.2 | 4.57 / 4.87 | 2.65 / 7.81 |
| pop_017 | 84.1 | 16.2 | 10.8 | 111.2 | 93.1 | 17.5 | 110.6 | 23.2 / 24.2 | 3.63 / 3.85 | 2.06 / 0.03 |
| pop_025 | 84.7 | 26.0 | 5.3 | 115.9 | 103.5 | 20.7 | 124.2 | 28.7 / 29.7 | 2.95 / 3.48 | 1.60 / 0.00 |
| pop_049 | 98.8 | 13.5 | 8.1 | 120.4 | 109.8 | 18.5 | 128.3 | 28.2 / 28.2 | 3.51 / 3.89 | 0.92 / 4.10 |
| pop_053 | 67.3 | 11.7 | 4.3 | 83.3 | 70.0 | 16.1 | 86.1 | 19.9 / 19.9 | 3.38 / 3.52 | 1.17 / 3.55 |
| pop_081 | 5.2 | 1.1 | 11.3 | 17.6 | 8.8 | 6.7 | 15.4 | 13.2 / 14.2 | 0.39 / 0.62 | 3.75 / 3.25 |
| rand_t6_x5_m20_s0 | 64.8 | 7.9 | 4.9 | 77.6 | 74.7 | 7.9 | 82.6 | 21.3 / 21.2 | 3.05 / 3.52 | 0.05 / 2.88 |
| rand_t6_x5_m20_s1 | 65.7 | 15.8 | 5.1 | 86.5 | 80.5 | 14.4 | 94.9 | 21.2 / 21.3 | 3.10 / 3.78 | 1.72 / 7.49 |
| pop_004 | 66.2 | 7.4 | 5.6 | 79.1 | 69.4 | 20.0 | 89.4 | 19.7 / 20.8 | 3.36 / 3.33 | 1.79 / 1.02 |
| pop_021 | 84.1 | 32.2 | 6.1 | 122.4 | 88.8 | 7.8 | 96.6 | 20.5 / 20.6 | 4.10 / 4.31 | 2.52 / 3.29 |
| pop_037 | 94.5 | 26.5 | 4.2 | 125.3 | 114.0 | 15.4 | 129.3 | 23.9 / 24.8 | 3.96 / 4.59 | 1.15 / 0.00 |
| pop_054 | 18.0 | 5.8 | 44.8 | 68.6 | 53.8 | 11.9 | 65.6 | 19.3 / 19.9 | 0.93 / 2.70 | 0.90 / 2.30 |
| pop_056 | 47.6 | 5.7 | 6.7 | 59.9 | 52.1 | 12.3 | 64.4 | 17.4 / 18.5 | 2.74 / 2.81 | 0.93 / 0.34 |
| pop_065 | 100.7 | 16.3 | 5.6 | 122.6 | 107.4 | 11.5 | 118.8 | 27.0 / 28.1 | 3.73 / 3.83 | 0.16 / 2.83 |
| pop_068 | 47.7 | 6.4 | 7.9 | 62.0 | 60.4 | 10.2 | 70.6 | 18.8 / 20.0 | 2.54 / 3.02 | 0.55 / 0.17 |
| pop_073 | 53.3 | 11.9 | 17.0 | 82.1 | 39.1 | 36.8 | 75.9 | 20.7 / 21.3 | 2.57 / 1.84 | 0.87 / 2.17 |
| pop_080 | 62.5 | 10.2 | 6.3 | 79.0 | 70.2 | 9.1 | 79.2 | 21.8 / 22.1 | 2.86 / 3.18 | 0.13 / 3.05 |
| pop_085 | 51.7 | 8.8 | 6.3 | 66.9 | 57.7 | 13.3 | 71.0 | 19.6 / 20.7 | 2.64 / 2.79 | 0.54 / 0.32 |
| pop_086 | 154.6 | 37.1 | 5.9 | 197.7 | 141.7 | 36.2 | 177.9 | 34.1 / 35.1 | 4.53 / 4.03 | 2.02 / 3.18 |
| pop_097 | 195.0 | 45.6 | 7.0 | 247.6 | 213.9 | 27.7 | 241.6 | 38.1 / 39.1 | 5.11 / 5.47 | 1.46 / 0.00 |
| masses4_N2 | 201.5 | 32.2 | 8.8 | 242.5 | 223.9 | 13.5 | 237.4 | 28.7 / 29.4 | 7.01 / 7.63 | 0.80 / 2.66 |
| masses4_N3 | 440.2 | 63.6 | 16.6 | 520.4 | 438.9 | 38.3 | 477.3 | 41.2 / 42.6 | 10.69 / 10.30 | 2.98 / 6.47 |
| masses4_N4 | 738.3 | 100.2 | 88.0 | 926.4 | 706.0 | 157.2 | 863.1 | 53.5 / 55.3 | 13.81 / 12.78 | 4.28 / 16.11 |
| pop_007 | 193.5 | 41.1 | 7.4 | 242.0 | 208.3 | 45.7 | 254.0 | 34.9 / 35.7 | 5.55 / 5.83 | 0.72 / 0.04 |
| pop_010 | 111.8 | 34.4 | 22.0 | 168.3 | 132.8 | 19.7 | 152.5 | 33.0 / 33.8 | 3.39 / 3.94 | 1.06 / 0.53 |
| pop_016 | 116.9 | 26.6 | 7.3 | 150.8 | 145.0 | 5.8 | 150.8 | 26.7 / 26.5 | 4.39 / 5.47 | 0.55 / 2.27 |
| pop_027 | 156.4 | 23.7 | 6.9 | 187.0 | 173.9 | 11.8 | 185.7 | 31.6 / 32.7 | 4.95 / 5.32 | 0.25 / 2.48 |
| pop_069 | 88.7 | 18.6 | 21.6 | 129.0 | 120.7 | 7.1 | 127.8 | 23.2 / 23.8 | 3.82 / 5.06 | 1.19 / 2.15 |
| pop_090 | 146.2 | 14.6 | 10.7 | 171.5 | 156.9 | 7.4 | 164.2 | 29.8 / 29.8 | 4.90 / 5.26 | 0.44 / 2.76 |
| pop_098 | 123.3 | 22.7 | 12.5 | 158.5 | 139.5 | 9.8 | 149.3 | 29.6 / 29.6 | 4.16 / 4.71 | 0.71 / 3.05 |
| rand_t8_x5_m20_s1 | 100.8 | 37.7 | 4.7 | 143.2 | 139.1 | 10.8 | 149.9 | 22.8 / 22.9 | 4.43 / 6.09 | 1.27 / 4.83 |
| rand_t8_x6_m18_s0 | 86.0 | 28.1 | 4.5 | 118.6 | 115.4 | 10.2 | 125.6 | 21.5 / 21.5 | 4.00 / 5.37 | 1.09 / 4.32 |
| rand_t8_x6_m24_s0 | 109.6 | 45.8 | 11.7 | 167.1 | 146.6 | 30.5 | 177.2 | 25.7 / 25.7 | 4.27 / 5.70 | 1.11 / 7.60 |
| masses5_N2 | 367.3 | 42.3 | 10.3 | 419.9 | 475.9 | 15.6 | 491.5 | 37.9 / 34.8 | 9.69 / 13.69 | 0.47 / 2.60 |
| masses5_N3 | 1028.3 | 168.7 | 166.2 | 1363.2 | 1096.6 | 102.7 | 1199.3 | 51.2 / 52.2 | 20.08 / 21.02 | 3.73 / 5.52 |
| rand_t10_x5_m20_s0 | 148.8 | 29.0 | 6.3 | 184.1 | 217.5 | 9.5 | 227.0 | 21.3 / 25.0 | 6.98 / 8.72 | 0.72 / 0.00 |
| rand_t10_x5_m20_s1 | 148.7 | 63.1 | 6.1 | 218.0 | 208.1 | 7.7 | 215.8 | 22.5 / 24.9 | 6.61 / 8.36 | 1.78 / 2.90 |
| rand_t10_x6_m24_s0 | 192.5 | 48.6 | 7.5 | 248.7 | 259.8 | 20.3 | 280.2 | 24.8 / 28.4 | 7.77 / 9.15 | 1.05 / 0.00 |
| pop_030 | 56.6 | 0.7 | 3.9 | 61.2 | 71.0 | 5.0 | 76.0 | 18.7 / 18.8 | 3.03 / 3.78 | 0.06 / 2.41 |
| pop_005 | 158.0 | 18.1 | 5.8 | 181.8 | 172.5 | 38.8 | 211.3 | 35.0 / 35.0 | 4.51 / 4.93 | 0.15 / 6.98 |
| pop_018 | 77.4 | 13.7 | 6.1 | 97.3 | 95.3 | 50.1 | 145.5 | 23.6 / 24.6 | 3.28 / 3.88 | 0.18 / 0.00 |
| rand_t8_x5_m15_s0 | 73.7 | 7.2 | 4.8 | 85.7 | 100.9 | 8.2 | 109.1 | 19.1 / 20.2 | 3.85 / 5.00 | 0.02 / 0.02 |
| pop_076 | 104.1 | 25.1 | 5.6 | 134.8 | 134.9 | 21.9 | 156.8 | 27.4 / 28.4 | 3.80 / 4.74 | 1.24 / 5.41 |
| rand_t10_x5_m15_s0 | 115.3 | 19.0 | 5.6 | 139.9 | 187.1 | 7.3 | 194.4 | 19.3 / 23.2 | 5.97 / 8.07 | 0.58 / 0.01 |



### 2.3 Where mplcp's solve goes (percent of the timer solve)

### T4. Where mplcp spends the solve (percent of the timer solve)

| problem | build: box chain | build: rows | build: cheb + start | build: law + facet + guard + shared | build: refused builds | search: with candidate | search: Case-1 known | search: rank-1 answered, no candidate (pm empty + all known + members empty) | search: other | per-region overhead | tableau resolve | all rank-1 answered facets (any outcome) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 30.2 | 34.7 | 6.2 | 5.8 | 0.0 | 4.6 | 0.0 | 10.1 | 0.0 | 1.8 | 0.3 | 9.2 |
| masses3_N3 | 27.1 | 40.4 | 6.1 | 5.1 | 2.0 | 2.9 | 0.1 | 11.0 | 0.0 | 0.9 | 0.3 | 8.9 |
| masses3_N4 | 17.7 | 29.7 | 5.9 | 10.0 | 3.7 | 8.1 | 0.6 | 12.5 | 0.0 | 1.4 | 0.3 | 14.7 |
| pop_017 | 18.0 | 29.3 | 7.4 | 11.9 | 0.0 | 2.6 | 0.0 | 12.0 | 0.0 | 2.6 | 1.6 | 9.9 |
| pop_025 | 21.2 | 34.0 | 5.5 | 7.8 | 0.0 | 4.6 | 0.0 | 17.8 | 0.0 | 1.5 | 0.2 | 18.1 |
| pop_049 | 23.3 | 41.6 | 6.0 | 7.4 | 0.0 | 1.7 | 0.0 | 9.5 | 0.0 | 1.4 | 1.2 | 7.6 |
| pop_053 | 24.4 | 38.9 | 7.0 | 7.1 | 0.0 | 3.7 | 0.0 | 10.3 | 0.0 | 1.9 | 0.7 | 10.6 |
| pop_081 | 12.2 | 9.9 | 3.8 | 8.3 | 0.0 | 2.8 | 0.0 | 2.9 | 0.3 | 1.3 | 2.8 | 2.8 |
| rand_t6_x5_m20_s0 | 32.2 | 37.1 | 5.9 | 5.3 | 0.0 | 1.0 | 0.0 | 9.2 | 0.0 | 2.2 | 1.0 | 5.6 |
| rand_t6_x5_m20_s1 | 27.5 | 34.6 | 5.3 | 6.0 | 0.1 | 4.6 | 0.0 | 13.6 | 0.0 | 2.9 | 0.3 | 15.3 |
| pop_004 | 27.7 | 32.0 | 5.5 | 7.8 | 8.9 | 2.0 | 0.0 | 7.2 | 0.0 | 2.0 | 0.6 | 4.6 |
| pop_021 | 31.0 | 26.2 | 4.8 | 5.0 | 0.0 | 5.0 | 0.0 | 21.3 | 0.0 | 1.9 | 0.1 | 21.6 |
| pop_037 | 29.0 | 33.9 | 5.2 | 5.2 | 0.0 | 4.9 | 0.0 | 16.3 | 0.0 | 1.5 | 0.1 | 17.6 |
| pop_054 | 11.1 | 11.2 | 1.9 | 2.8 | 0.0 | 4.2 | 0.0 | 4.4 | 0.0 | 0.5 | 0.7 | 5.4 |
| pop_056 | 29.8 | 31.5 | 6.6 | 7.9 | 2.2 | 3.9 | 0.0 | 5.5 | 0.0 | 3.1 | 0.6 | 6.9 |
| pop_065 | 26.9 | 43.2 | 4.9 | 4.7 | 0.3 | 1.1 | 0.0 | 12.2 | 0.0 | 1.6 | 0.6 | 7.9 |
| pop_068 | 30.0 | 31.7 | 6.7 | 7.0 | 0.0 | 5.1 | 0.0 | 5.1 | 0.1 | 3.4 | 0.6 | 7.6 |
| pop_073 | 27.0 | 29.0 | 4.3 | 6.3 | 0.0 | 3.0 | 0.0 | 11.5 | 0.0 | 1.0 | 1.2 | 6.8 |
| pop_080 | 27.6 | 37.8 | 5.6 | 5.6 | 0.0 | 0.9 | 0.0 | 12.0 | 0.0 | 2.4 | 0.8 | 8.2 |
| pop_085 | 28.4 | 34.4 | 6.0 | 6.4 | 0.0 | 3.8 | 0.0 | 9.3 | 0.0 | 2.7 | 0.5 | 10.3 |
| pop_086 | 28.0 | 40.3 | 4.1 | 4.2 | 0.0 | 3.4 | 0.0 | 15.4 | 0.0 | 1.0 | 0.1 | 12.6 |
| pop_097 | 26.4 | 42.6 | 3.7 | 4.5 | 0.0 | 3.4 | 0.0 | 15.0 | 0.0 | 1.3 | 0.1 | 13.3 |
| masses4_N2 | 38.2 | 31.4 | 7.0 | 4.4 | 1.2 | 4.0 | 0.1 | 9.1 | 0.1 | 1.1 | 0.1 | 8.0 |
| masses4_N3 | 11.5 | 12.5 | 8.0 | 45.2 | 7.1 | 2.9 | 0.3 | 8.9 | 0.1 | 0.5 | 0.1 | 7.7 |
| masses4_N4 | 0.4 | 0.6 | 8.5 | 58.6 | 11.8 | 3.7 | 0.4 | 6.7 | 0.1 | 0.3 | 0.1 | 6.3 |
| pop_007 | 27.5 | 41.7 | 4.3 | 4.4 | 0.0 | 1.8 | 0.0 | 15.1 | 0.1 | 0.9 | 0.6 | 11.6 |
| pop_010 | 22.2 | 34.7 | 3.2 | 6.6 | 0.0 | 4.4 | 0.0 | 16.0 | 0.1 | 2.7 | 0.5 | 9.9 |
| pop_016 | 32.5 | 35.0 | 4.3 | 4.4 | 0.0 | 3.9 | 0.0 | 13.7 | 0.0 | 1.2 | 0.3 | 10.6 |
| pop_027 | 34.6 | 38.9 | 4.3 | 4.1 | 0.0 | 1.6 | 0.0 | 11.1 | 0.0 | 1.2 | 0.5 | 6.5 |
| pop_069 | 33.8 | 26.4 | 4.1 | 6.2 | 0.0 | 4.3 | 0.0 | 10.0 | 0.1 | 0.8 | 0.7 | 7.5 |
| pop_090 | 23.4 | 27.4 | 9.2 | 14.1 | 0.0 | 2.4 | 0.0 | 6.1 | 0.0 | 1.1 | 0.3 | 5.3 |
| pop_098 | 19.4 | 22.7 | 8.2 | 15.3 | 0.5 | 7.5 | 0.0 | 6.8 | 0.0 | 1.3 | 0.4 | 10.6 |
| rand_t8_x5_m20_s1 | 31.8 | 26.5 | 5.1 | 4.7 | 0.0 | 5.2 | 0.0 | 21.1 | 0.0 | 1.2 | 0.1 | 23.3 |
| rand_t8_x6_m18_s0 | 31.5 | 28.1 | 5.4 | 5.3 | 0.0 | 4.9 | 0.0 | 18.8 | 0.0 | 1.5 | 0.2 | 20.8 |
| rand_t8_x6_m24_s0 | 24.3 | 29.2 | 4.3 | 6.1 | 0.0 | 4.8 | 0.0 | 22.6 | 0.0 | 3.6 | 0.5 | 23.7 |
| masses5_N2 | 30.9 | 40.7 | 8.2 | 4.2 | 2.9 | 1.9 | 0.1 | 8.1 | 0.0 | 0.7 | 0.2 | 5.6 |
| masses5_N3 | 6.6 | 8.9 | 7.5 | 44.4 | 8.6 | 3.9 | 0.4 | 8.1 | 0.0 | 0.4 | 0.1 | 8.6 |
| rand_t10_x5_m20_s0 | 44.4 | 22.2 | 6.1 | 6.2 | 0.0 | 5.8 | 0.0 | 9.9 | 0.0 | 1.3 | 0.1 | 11.8 |
| rand_t10_x5_m20_s1 | 34.4 | 22.2 | 5.3 | 4.6 | 0.0 | 5.1 | 0.0 | 23.9 | 0.0 | 1.1 | 0.1 | 26.2 |
| rand_t10_x6_m24_s0 | 40.4 | 25.3 | 5.6 | 4.6 | 0.0 | 4.4 | 0.0 | 15.2 | 0.0 | 1.4 | 0.2 | 16.1 |
| pop_030 | 24.9 | 43.9 | 11.3 | 7.6 | 0.0 | 1.1 | 0.0 | 0.0 | 0.1 | 2.4 | 0.7 | 0.0 |
| pop_005 | 25.8 | 49.8 | 4.4 | 4.6 | 0.0 | 1.5 | 0.0 | 8.4 | 0.1 | 1.1 | 0.7 | 6.6 |
| pop_018 | 21.8 | 41.0 | 6.0 | 6.9 | 0.0 | 4.6 | 0.0 | 9.5 | 0.0 | 1.9 | 0.8 | 10.8 |
| rand_t8_x5_m15_s0 | 42.6 | 27.5 | 7.5 | 5.6 | 0.0 | 0.5 | 0.0 | 7.8 | 0.0 | 1.9 | 0.6 | 4.5 |
| pop_076 | 24.9 | 39.9 | 4.9 | 5.4 | 0.0 | 4.2 | 0.0 | 14.4 | 0.0 | 1.9 | 0.4 | 14.6 |
| rand_t10_x5_m15_s0 | 41.1 | 24.2 | 8.0 | 6.9 | 0.0 | 6.2 | 0.0 | 7.4 | 0.0 | 1.4 | 0.1 | 10.8 |



### 2.4 The rank-1 member loop by phase (new laps)

#### Where the rank-1 time goes, all classes together (percent of the solve; flat member loop laps)

| problem | ratio | entry to member list | polytope setup | cuts | witness | two-row + DAQP | LP | rank-1 total | members tested per region | members emptied by LP | members emptied by DAQP/two-row |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 1.032 | 2.8 | 1.0 | 0.1 | 0.1 | 1.2 | 1.6 | 6.8 | 1.12 | 88 | 72 |
| masses3_N3 | 0.943 | 2.5 | 0.9 | 0.1 | 0.1 | 0.6 | 2.9 | 7.1 | 1.83 | 1356 | 240 |
| masses3_N4 | 0.895 | 3.3 | 1.5 | 0.6 | 0.1 | 1.2 | 4.3 | 10.9 | 3.08 | 7877 | 2681 |
| pop_017 | 1.006 | 3.8 | 0.7 | 0.1 | 0.1 | 0.4 | 2.7 | 7.8 | 2.27 | 8468 | 543 |
| pop_025 | 0.935 | 5.3 | 1.6 | 0.5 | 0.1 | 1.5 | 5.7 | 14.7 | 1.92 | 8658 | 1523 |
| pop_049 | 0.933 | 3.1 | 0.6 | 0.1 | 0.1 | 1.0 | 1.7 | 6.7 | 1.60 | 8549 | 5879 |
| pop_053 | 0.970 | 3.9 | 0.9 | 0.2 | 0.1 | 0.7 | 3.6 | 9.5 | 1.41 | 2840 | 306 |
| pop_081 | 1.139 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.00 | 0 | 0 |
| rand_t6_x5_m20_s0 | 0.940 | 3.4 | 0.2 | 0.0 | 0.0 | 0.4 | 0.2 | 4.2 | 0.17 | 70 | 231 |
| rand_t6_x5_m20_s1 | 0.913 | 4.5 | 1.4 | 0.4 | 0.2 | 2.3 | 5.1 | 13.9 | 2.58 | 8684 | 3960 |
| pop_004 | 0.877 | 1.7 | 0.3 | 0.0 | 0.0 | 0.4 | 0.8 | 3.3 | 0.23 | 53 | 3 |
| pop_021 | 1.263 | 5.7 | 3.1 | 0.3 | 0.2 | 2.0 | 8.3 | 19.6 | 3.91 | 1678 | 233 |
| pop_037 | 0.972 | 5.8 | 1.9 | 0.4 | 0.2 | 4.5 | 3.4 | 16.2 | 3.45 | 21412 | 41959 |
| pop_054 | 1.052 | 1.0 | 0.2 | 0.0 | 0.0 | 0.2 | 0.1 | 1.5 | 0.20 | 1 | 0 |
| pop_056 | 0.932 | 2.3 | 0.6 | 0.1 | 0.0 | 0.8 | 1.7 | 5.5 | 0.46 | 43 | 0 |
| pop_065 | 1.031 | 4.7 | 0.5 | 0.0 | 0.0 | 1.1 | 0.3 | 6.7 | 0.66 | 109 | 608 |
| pop_068 | 0.878 | 2.0 | 1.0 | 0.1 | 0.1 | 1.2 | 1.7 | 6.0 | 0.63 | 30 | 18 |
| pop_073 | 1.084 | 2.0 | 0.4 | 0.1 | 0.0 | 0.4 | 0.4 | 3.3 | 0.26 | 3 | 0 |
| pop_080 | 0.986 | 3.1 | 0.5 | 0.1 | 0.0 | 2.4 | 0.2 | 6.3 | 0.51 | 17 | 89 |
| pop_085 | 0.939 | 2.4 | 0.9 | 0.1 | 0.1 | 3.7 | 1.8 | 9.1 | 0.82 | 48 | 46 |
| pop_086 | 1.115 | 5.3 | 1.1 | 0.1 | 0.1 | 0.3 | 3.9 | 10.9 | 2.13 | 7290 | 63 |
| pop_097 | 1.030 | 5.2 | 1.4 | 0.2 | 0.1 | 2.4 | 2.7 | 11.9 | 3.56 | 30036 | 41329 |
| masses4_N2 | 1.026 | 2.7 | 0.7 | 0.0 | 0.0 | 0.9 | 1.9 | 6.3 | 1.08 | 208 | 100 |
| masses4_N3 | 1.121 | 2.2 | 0.7 | 0.1 | 0.0 | 0.2 | 3.6 | 6.8 | 2.48 | 6904 | 97 |
| masses4_N4 | 1.089 | 1.5 | 0.5 | 0.1 | 0.0 | 0.8 | 2.7 | 5.8 | 4.40 | 48434 | 20200 |
| pop_007 | 0.996 | 5.2 | 0.9 | 0.1 | 0.1 | 2.0 | 1.5 | 9.8 | 2.21 | 8735 | 16989 |
| pop_010 | 1.148 | 4.2 | 0.8 | 0.0 | 0.1 | 0.6 | 1.2 | 6.9 | 0.81 | 17 | 0 |
| pop_016 | 1.002 | 5.1 | 0.6 | 0.0 | 0.0 | 1.0 | 1.7 | 8.4 | 0.71 | 185 | 59 |
| pop_027 | 1.006 | 3.0 | 0.3 | 0.0 | 0.0 | 0.5 | 0.6 | 4.5 | 0.52 | 346 | 238 |
| pop_069 | 1.006 | 1.9 | 0.7 | 0.0 | 0.0 | 0.6 | 1.3 | 4.5 | 0.54 | 10 | 0 |
| pop_090 | 1.045 | 2.2 | 0.5 | 0.1 | 0.0 | 0.6 | 0.4 | 3.9 | 0.98 | 172 | 214 |
| pop_098 | 1.052 | 1.6 | 1.4 | 0.5 | 0.0 | 1.6 | 2.0 | 7.1 | 0.98 | 155 | 51 |
| rand_t8_x5_m20_s1 | 0.953 | 6.3 | 2.1 | 0.6 | 0.3 | 8.5 | 4.1 | 21.9 | 5.06 | 11047 | 32346 |
| rand_t8_x6_m18_s0 | 0.946 | 6.0 | 1.9 | 0.5 | 0.2 | 6.6 | 4.0 | 19.2 | 3.39 | 10222 | 20841 |
| rand_t8_x6_m24_s0 | 0.946 | 8.1 | 2.3 | 0.5 | 0.2 | 8.3 | 3.0 | 22.3 | 5.36 | 35890 | 136169 |
| masses5_N2 | 0.864 | 2.6 | 0.4 | 0.0 | 0.0 | 0.5 | 0.8 | 4.4 | 0.55 | 95 | 83 |
| masses5_N3 | 1.191 | 1.7 | 0.6 | 0.1 | 0.0 | 0.1 | 3.7 | 6.3 | 2.93 | 14175 | 311 |
| rand_t10_x5_m20_s0 | 0.806 | 5.5 | 1.0 | 0.1 | 0.1 | 0.2 | 3.4 | 10.2 | 0.92 | 4402 | 10 |
| rand_t10_x5_m20_s1 | 1.006 | 7.7 | 2.0 | 0.3 | 0.1 | 4.9 | 6.6 | 21.6 | 3.10 | 26381 | 18644 |
| rand_t10_x6_m24_s0 | 0.902 | 7.0 | 1.2 | 0.2 | 0.1 | 2.7 | 4.0 | 15.1 | 1.84 | 74553 | 52718 |
| pop_030 | 0.801 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.00 | 0 | 0 |
| pop_005 | 0.862 | 2.1 | 0.6 | 0.1 | 0.1 | 1.8 | 0.3 | 5.0 | 1.58 | 1526 | 14274 |
| pop_018 | 0.678 | 3.0 | 1.0 | 0.4 | 0.1 | 3.8 | 1.3 | 9.6 | 2.65 | 3759 | 50727 |
| rand_t8_x5_m15_s0 | 0.795 | 3.1 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 3.3 | 0.02 | 0 | 25 |
| pop_076 | 0.858 | 5.7 | 1.2 | 0.3 | 0.1 | 2.4 | 3.7 | 13.4 | 2.29 | 18553 | 14686 |
| rand_t10_x5_m15_s0 | 0.718 | 4.7 | 0.7 | 0.1 | 0.1 | 0.6 | 3.4 | 9.6 | 0.65 | 1064 | 0 |



### 2.5 Build path on masses and the 10 parameter problems

#### Build path (percent of the solve): box chain, row tests, shared builder, Chebyshev, law, facet bookkeeping

| problem | ratio | builds | box chain | rows | shared builder | Chebyshev + start | law | facet + guard | builds through shared path | box chain switched off | thin regions |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| masses3_N2 | 1.032 | 168 | 30.2 | 34.7 | 0.4 | 6.2 | 2.8 | 2.5 | 0% | False | 8.3% |
| masses3_N3 | 0.943 | 1014 | 27.1 | 40.4 | 0.1 | 6.1 | 3.1 | 1.8 | 0% | False | 12.4% |
| masses3_N4 | 0.895 | 4078 | 17.7 | 29.7 | 0.0 | 5.9 | 6.8 | 2.9 | 0% | False | 16.5% |
| masses4_N2 | 1.026 | 350 | 38.2 | 31.4 | 0.2 | 7.0 | 1.9 | 2.2 | 0% | False | 26.3% |
| masses4_N3 | 1.121 | 3893 | 11.5 | 12.5 | 42.6 | 8.0 | 2.0 | 0.5 | 47% | True | 34.2% |
| masses4_N4 | 1.089 | 24943 | 0.4 | 0.6 | 56.4 | 8.5 | 2.1 | 0.0 | 64% | True | 36.3% |
| rand_t8_x6_m24_s0 | 0.946 | 32487 | 24.3 | 29.2 | 0.1 | 4.3 | 3.6 | 2.3 | 0% | False | 0.2% |
| masses5_N2 | 0.864 | 448 | 30.9 | 40.7 | 0.2 | 8.2 | 1.5 | 2.4 | 0% | False | 29.0% |
| masses5_N3 | 1.191 | 9309 | 6.6 | 8.9 | 41.8 | 7.5 | 2.2 | 0.3 | 39% | True | 42.2% |
| rand_t10_x5_m20_s0 | 0.806 | 6123 | 44.4 | 22.2 | 0.0 | 6.1 | 2.7 | 3.4 | 0% | False | 0.0% |
| rand_t10_x5_m20_s1 | 1.006 | 14862 | 34.4 | 22.2 | 0.0 | 5.3 | 2.1 | 2.4 | 0% | False | 0.2% |
| rand_t10_x6_m24_s0 | 0.902 | 71277 | 40.4 | 25.3 | 0.0 | 5.6 | 2.5 | 2.1 | 0% | False | 0.3% |
| rand_t10_x5_m15_s0 | 0.718 | 1858 | 41.1 | 24.2 | 0.1 | 8.0 | 2.5 | 4.2 | 0% | False | 0.0% |



Reading: on masses4_N3, masses4_N4 and masses5_N3 the box chain is switched off during the solve (the chain's failure guard trips), so 39% to 64% of the builds, and 42% to 56% of the solve, go through the shared builder; at the same time thin regions are 34% to 42% of the output. mplcp's build per region is then within 1% to 5% of the winner's (738 against 706 us on masses4_N4; 1028 against 1097 on masses5_N3).

## 3. Structure (phase 2)

### 3.1 Features of the 63 problems with 6 to 12 parameters, on 6ca552e

n = 63 problems with 6 to 12 parameters (first study: 63).

| feature | partial (params fixed), now | p | first study | rho now | rho masses | rho pop | rho rand |
|---|---:|---:|---:|---:|---:|---:|---:|
| nx | -0.61 | 0.00 | -0.446 | -0.62 | -0.37 | -0.77 |  |
| aset_over_nx | 0.61 | 0.00 | 0.573 | 0.61 | 0.31 | 0.70 | 0.59 |
| case2_share | 0.61 | 0.00 | 0.588 | 0.61 | 0.29 | 0.76 | 0.59 |
| case2_per_region | 0.60 | 0.00 | 0.534 | 0.53 | 0.49 | 0.75 | -0.17 |
| reg_mean | 0.59 | 0.00 | 0.547 | 0.48 | 0.52 | 0.67 | -0.17 |
| lam_mean | -0.53 | 0.00 | -0.341 | -0.50 | -0.17 | -0.70 | -0.39 |
| aset_mean | -0.51 | 0.00 | -0.332 | -0.51 | -0.38 | -0.65 | 0.45 |
| facets_mean | 0.47 | 0.00 | 0.407 | 0.27 | 0.44 | 0.59 | -0.55 |
| m_over_nx | 0.43 | 0.00 | 0.336 | 0.44 | 0.43 | 0.68 | 0.08 |
| build_share | -0.39 | 0.00 | -0.383 | -0.37 | 0.17 | -0.42 | -0.62 |
| search_share | 0.36 | 0.00 | 0.389 | 0.36 | 0.00 | 0.52 | 0.59 |
| log_regions | -0.33 | 0.01 | -0.184 | -0.32 | -0.29 | -0.43 | 0.36 |
| members_per_region | 0.32 | 0.01 | 0.253 | 0.32 | 0.68 | 0.26 | 0.42 |
| mt | -0.29 | 0.02 | -0.304 | -0.18 | 0.31 | -0.33 | -0.55 |
| cands_per_search | -0.26 | 0.04 | -0.210 | -0.26 | 0.20 | -0.67 | 0.56 |
| fresh_mean | -0.25 | 0.05 | -0.237 | -0.26 | 0.19 | -0.68 | 0.56 |
| rows_kept_share | 0.22 | 0.09 | 0.150 | 0.22 | 0.34 | 0.58 | -0.63 |
| fallback_per_region | -0.20 | 0.11 | -0.312 | -0.20 | -0.55 | -0.31 | 0.36 |
| omg_mean | -0.20 | 0.13 | -0.318 | -0.14 | 0.43 | -0.22 | -0.65 |
| rad_lt1e6 | -0.18 | 0.15 | -0.227 | -0.18 | 0.50 | -0.47 | 0.37 |

Within 6 to 12 parameters: 11 problems above 1.07, 25 below 0.93 (comparison 2).

| feature | median above 1.07 | median below 0.93 | median 0.93 to 1.07 |
|---|---:|---:|---:|
| case2_share | 0.589 | 0.341 | 0.431 |
| case2_per_region | 14.550 | 6.924 | 7.475 |
| members_per_region | 0.789 | 0.455 | 0.549 |
| facets_mean | 23.363 | 17.378 | 17.402 |
| aset_over_nx | 0.950 | 0.881 | 0.906 |
| m_over_nx | 17.500 | 5.857 | 5.333 |
| build_share | 0.779 | 0.817 | 0.778 |
| search_share | 0.207 | 0.156 | 0.170 |
| rank1_share | 0.098 | 0.088 | 0.104 |
| fail_build_share | 0.000 | 0.000 | 0.000 |
| rad_lt1e6 | 0.000 | 0.003 | 0.001 |
| us_per_region | 217.102 | 196.026 | 164.915 |

Same problems, first study (cc65f45) against now (6ca552e), median over the 6 to 12 parameter problems:

| quantity | then | now |
|---|---:|---:|
| case2_share | 0.444 | 0.444 |
| build_share | 0.807 | 0.790 |
| search_share | 0.160 | 0.169 |
| rank1_share | 0.098 | 0.093 |
| us_per_region | 214.849 | 187.486 |
| solve ms, geometric mean ratio now / then | | 0.852 |



### 3.2 m sweep

#### m sweep (rand, t = 8, x = 5; mplcp re-timed on 6ca552e, best other solver from the first structure sweep)

| m | seed | regions | mplcp ms (now) | mplcp ms (cc65f45) | best other ms | ratio now | ratio then | now / then | A/A |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 0 | 108 | 6.46 | 7.73 | 9.29 | 0.695 | 0.832 | 0.835 | 1.013 |
| 10 | 1 | 609 | 43.30 | 52.46 | 56.48 | 0.767 | 0.929 | 0.825 | 1.002 |
| 10 | 2 | 634 | 43.97 | 51.71 | 54.98 | 0.800 | 0.941 | 0.850 | 0.999 |
| 15 | 0 | 1035 | 91.75 | 103.69 | 116.52 | 0.787 | 0.890 | 0.885 | 1.002 |
| 15 | 1 | 4169 | 430.80 | 486.42 | 514.77 | 0.837 | 0.945 | 0.886 | 1.004 |
| 15 | 2 | 4206 | 445.24 | 494.75 | 470.60 | 0.946 | 1.051 | 0.900 | 0.997 |
| 20 | 0 | 4111 | 507.11 | 566.78 | 574.90 | 0.882 | 0.986 | 0.895 | 1.002 |
| 20 | 1 | 8737 | 1277.56 | 1493.54 | 1347.04 | 0.948 | 1.109 | 0.855 | 1.001 |
| 20 | 2 | 13583 | 1970.57 | 2146.40 | 1839.68 | 1.071 | 1.167 | 0.918 | 0.999 |
| 25 | 0 | 11237 | 1788.99 | 1937.01 | 1984.08 | 0.902 | 0.976 | 0.924 | 0.996 |
| 25 | 1 | 12006 | 2331.25 | 2715.50 | 2290.74 | 1.018 | 1.185 | 0.858 | 0.996 |
| 25 | 2 | 32412 | 6005.60 | 6811.35 | 5627.35 | 1.067 | 1.210 | 0.882 | 1.000 |
| 30 | 0 | 19735 | 3670.01 | 4082.09 | 4123.34 | 0.890 | 0.990 | 0.899 | 1.000 |
| 30 | 1 | 11862 | 3016.97 | 3449.05 | 2962.32 | 1.018 | 1.164 | 0.875 | 1.000 |
| 30 | 2 | 59157 | 14239.96 | 16255.92 | 12165.67 | 1.171 | 1.336 | 0.876 | 0.997 |

Median over the three seeds:

| m | ratio now | ratio then | mplcp time now / then |
|---:|---:|---:|---:|
| 10 | 0.767 | 0.929 | 0.835 |
| 15 | 0.837 | 0.945 | 0.886 |
| 20 | 0.948 | 1.109 | 0.895 |
| 25 | 1.018 | 1.185 | 0.882 |
| 30 | 1.018 | 1.164 | 0.876 |



Case-2 facets, rank-1 members and LPs by m are in series D of section 5 (question 2). mplcp's cost per region rises 3.1 times from m = 10 to 30 (60 to 186 us) against 2.4 for the best other (86 to 209 us); build is a constant 83% to 86% of mplcp's solve, search rises from 6% to 13% (3.6 to 24 us per region, 6.7 times).

## 4. What changed since diagnosis 1

#### Per-region cost, first ledger against now (us per output region)

| problem | ratio then | ratio now | mplcp build then / now | mplcp search then / now | mplcp other then / now | winner build then / now | winner non-build then / now |
|---|---:|---:|---|---|---|---|---|
| masses3_N2 | 1.076 | 1.032 | 83.3 / 81.9 | 19.3 / 15.3 | 4.7 / 6.8 | 85.9 / 89.7 | 13.3 / 11.1 |
| pop_017 | 1.072 | 1.006 | 81.7 / 84.1 | 23.1 / 16.2 | 2.4 / 10.8 | 83.3 / 93.1 | 15.9 / 17.5 |
| pop_049 | 1.001 | 0.933 | 103.1 / 98.8 | 19.9 / 13.5 | 2.9 / 8.1 | 108.1 / 109.8 | 17.6 / 18.5 |
| pop_053 | 0.997 | 0.970 | 67.0 / 67.3 | 13.9 / 11.7 | 2.1 / 4.3 | 73.0 / 70.0 | 10.3 / 16.1 |
| rand_t6_x5_m20_s0 | 0.991 | 0.940 | 67.5 / 64.8 | 10.7 / 7.9 | 2.5 / 4.9 | 74.5 / 74.7 | 7.0 / 7.9 |
| pop_021 | 1.414 | 1.263 | 93.0 / 84.1 | 38.6 / 32.2 | 3.4 / 6.1 | 88.5 / 88.8 | 6.8 / 7.8 |
| pop_037 | 1.042 | 0.972 | 95.9 / 94.5 | 32.8 / 26.5 | 1.9 / 4.2 | 111.5 / 114.0 | 14.3 / 15.4 |
| pop_054 | 1.101 | 1.052 | 48.0 / 18.0 | 11.2 / 5.8 | 11.3 / 44.8 | 52.0 / 53.8 | 11.9 / 11.9 |
| pop_056 | 0.989 | 0.932 | 50.3 / 47.6 | 7.6 / 5.7 | 4.7 / 6.7 | 51.2 / 52.1 | 12.2 / 12.3 |
| pop_065 | 1.086 | 1.031 | 104.0 / 100.7 | 20.1 / 16.3 | 2.6 / 5.6 | 105.5 / 107.4 | 11.4 / 11.5 |
| pop_073 | 1.133 | 1.084 | 59.3 / 53.3 | 13.6 / 11.9 | 11.7 / 17.0 | 57.1 / 39.1 | 17.6 / 36.8 |
| pop_086 | 1.135 | 1.115 | 146.5 / 154.6 | 41.3 / 37.1 | 2.5 / 5.9 | 154.2 / 141.7 | 13.0 / 36.2 |
| pop_097 | 1.105 | 1.030 | 194.0 / 195.0 | 52.6 / 45.6 | 2.6 / 7.0 | 200.9 / 213.9 | 26.5 / 27.7 |
| masses4_N2 | 1.097 | 1.026 | 211.1 / 201.5 | 36.7 / 32.2 | 5.0 / 8.8 | 206.4 / 223.9 | 26.1 / 13.5 |
| masses4_N3 | 1.221 | 1.121 | 454.7 / 440.2 | 84.7 / 63.6 | 9.8 / 16.6 | 422.6 / 438.9 | 34.5 / 38.3 |
| masses4_N4 | 1.158 | 1.089 | 844.6 / 738.3 | 99.4 / 100.2 | 4.6 / 88.0 | 700.1 / 706.0 | 127.9 / 157.2 |
| pop_007 | 1.175 | 0.996 | 219.2 / 193.5 | 60.7 / 41.1 | 2.9 / 7.4 | 208.3 / 208.3 | 42.4 / 45.7 |
| pop_010 | 1.254 | 1.148 | 110.7 / 111.8 | 37.7 / 34.4 | 25.0 / 22.0 | 122.4 / 132.8 | 15.8 / 19.7 |
| pop_016 | 1.129 | 1.002 | 132.8 / 116.9 | 31.7 / 26.6 | 5.0 / 7.3 | 143.6 / 145.0 | 6.5 / 5.8 |
| pop_027 | 1.142 | 1.006 | 178.2 / 156.4 | 27.6 / 23.7 | 2.9 / 6.9 | 171.5 / 173.9 | 11.3 / 11.8 |
| pop_069 | 1.128 | 1.006 | 110.8 / 88.7 | 23.6 / 18.6 | 34.0 / 21.6 | 118.7 / 120.7 | 18.8 / 7.1 |
| pop_090 | 1.173 | 1.045 | 147.4 / 146.2 | 36.6 / 14.6 | 4.0 / 10.7 | 154.5 / 156.9 | 6.5 / 7.4 |
| pop_098 | 1.142 | 1.052 | 134.9 / 123.3 | 25.6 / 22.7 | 5.5 / 12.5 | 135.5 / 139.5 | 9.9 / 9.8 |
| rand_t8_x5_m20_s1 | 1.098 | 0.953 | 112.5 / 100.8 | 47.5 / 37.7 | 1.9 / 4.7 | 137.7 / 139.1 | 9.9 / 10.8 |
| rand_t8_x6_m18_s0 | 1.075 | 0.946 | 94.5 / 86.0 | 36.6 / 28.1 | 2.3 / 4.5 | 114.5 / 115.4 | 9.5 / 10.2 |
| rand_t8_x6_m24_s0 | 1.107 | 0.946 | 140.1 / 109.6 | 59.3 / 45.8 | 2.6 / 11.7 | 156.5 / 146.6 | 21.5 / 30.5 |
| masses5_N2 | 0.939 | 0.864 | 408.7 / 367.3 | 49.9 / 42.3 | 3.8 / 10.3 | 481.7 / 475.9 | 14.4 / 15.6 |
| masses5_N3 | 1.494 | 1.191 | 1439.8 / 1028.3 | 151.0 / 168.7 | 6.9 / 166.2 | 1058.9 / 1096.6 | 47.7 / 102.7 |
| rand_t10_x5_m20_s1 | 1.159 | 1.006 | 174.1 / 148.7 | 73.1 / 63.1 | 2.9 / 6.1 | 208.8 / 208.1 | 6.9 / 7.7 |
| rand_t10_x6_m24_s0 | 0.992 | 0.902 | 216.7 / 192.5 | 57.5 / 48.6 | 2.7 / 7.5 | 261.5 / 259.8 | 21.6 / 20.3 |

Geometric mean of now / then over the 30 common problems (26 with more than 100 regions): mplcp build 0.923, mplcp search 0.797, mplcp other 2.687, winner build 1.013, winner non-build 1.123. Ratio (mplcp / winner, now over then): 0.911.



#### Levers: mean share of the solve (percent), by family, now

| set | n | build | search | rank-1 searches with no candidate | all rank-1 answered facets | refused builds | box-chain engine fallbacks | per-region overhead | tableau resolve |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop, all | 28 | 74.6 | 14.0 | 10.7 | 9.5 | 0.4 | 2.6 | 1.7 | 0.6 |
| rand, all | 10 | 76.3 | 19.2 | 14.9 | 15.8 | 0.0 | 3.3 | 1.9 | 0.3 |
| masses, all | 8 | 80.4 | 13.6 | 9.3 | 8.6 | 4.7 | 5.9 | 0.9 | 0.2 |
| pop, paired ratio above 1.0 | 14 | 68.8 | 14.9 | 11.3 | 9.3 | 0.1 | 2.8 | 1.4 | 0.7 |
| rand, paired ratio above 1.0 | 1 | 68.2 | 29.0 | 23.9 | 26.2 | 0.0 | 4.4 | 1.1 | 0.1 |
| masses, paired ratio above 1.0 | 5 | 80.3 | 12.7 | 8.6 | 8.0 | 5.7 | 4.9 | 0.8 | 0.2 |
| all above 1.0 | 20 | 71.7 | 15.0 | 11.3 | 9.8 | 1.5 | 3.4 | 1.2 | 0.5 |
| all above 1.07 | 8 | 68.5 | 15.2 | 11.3 | 9.5 | 3.4 | 2.4 | 1.1 | 0.6 |
| controls (winners) | 6 | 84.1 | 11.0 | 7.9 | 7.9 | 0.0 | 2.2 | 1.8 | 0.6 |

Reference, first ledger (mean over family rows, percent of mplcp time; table 2.2 and section 5): rank-1 searches with no candidate pop 12.5, rand 17.7, masses 8.4; refused builds pop 0.2, rand 0.0, masses 13.0; box-chain fallbacks 1.8, 3.2, 5.4; per-region overhead 1.8, 1.3, 0.9; tableau 1.8, 0.3, 0.2.



| item | diagnosis 1 | now |
|---|---|---|
| paired ratio, geometric mean over the 30 common problems | reference | 0.91 of the old ratio (0.91 over the 26 with more than 100 regions) |
| problems above 1.07 (mplcp / winner) | 26 of 34 | 8 of 46 (of the 8, pop_081 and pop_010 are under 10 ms and noisy) |
| mplcp search time per region | reference | 0.80 |
| mplcp build time per region | reference | 0.92 (perf-box, rank1-cost, facet-pair) |
| winner build and non-build per region | reference | 1.01 and 1.12 (one cold solve each; non-build moves on small problems) |
| gap sits in | non-build unit cost +28 (pop), +24 (rand), +12 (masses) | non-build unit cost +20.3 on the 20 above 1.0 |
| Case-2 share of facets (median, 63 problems) | 0.444 | 0.444 |
| refused builds, masses (share of solve) | 13.0 mean of 6 rows; masses4_N3 12.9, masses4_N4 23.8, masses5_N3 29.7 | 4.7 mean of 8 rows; masses4_N3 7.1, masses4_N4 11.8, masses5_N3 8.6 (reject-early-2: a Singular refusal after a tightness-guard refusal is released unless the active rows certify dependence); box chain now switched off on masses4_N3, masses4_N4, masses5_N3 |
| rank-1 searches without candidate, losers | pop 12.5, rand 17.7, masses 8.4 | pop 11.3, rand 23.9 (one problem), masses 8.6 |
| per-region overhead, tableau resolve (pop, mean) | 1.8 and 1.8 | 1.7 and 0.6 |

**Drivers that grew or shrank.** Shrank: the build cost (perf-box, facet-pair, box cut), the search cost per Case-2 facet (rank1-cost), the refused-build share on masses (13.0 to 4.7 on average, 23.8 to 11.8 on masses4_N4), the tableau and per-region overhead. Unchanged: Case-2 share (a property of the problem), the ratio between the Case-2 facets per region and m (m sweep slope). Grew: nothing in share terms except two items that were small: the box-chain engine fallbacks (now 3.4% mean, first ledger 1.8 to 5.4) hold their share, and masses4_N4 and masses5_N3 now show 9.5% and 12.2% of the solve outside the builds and `adjacent` (first ledger 4.6 and 6.9 us per region of "other"; now 88 and 166).

## 5. The required questions

### Q1. Problem types or parameter count?

#### Band geometric means, both comparisons (all problems of the band)

| params | n | comparison 1 (any solver) | comparison 2 (complete partitions) | masses n | masses geomean (1 / 2) | rand and pop n | rand and pop geomean (1 / 2) |
|---:|---:|---:|---:|---:|---|---:|---|
| 6 | 18 | 0.856 | 0.841 | 6 | 0.791 / 0.750 | 12 | 0.891 / 0.891 |
| 7 | 15 | 1.001 | 1.001 | 0 | nan / nan | 15 | 1.001 / 1.001 |
| 8 | 20 | 1.026 | 0.972 | 3 | 1.597 / 1.112 | 17 | 0.949 / 0.949 |
| 10 | 7 | 1.093 | 0.955 | 2 | 1.691 / 1.055 | 5 | 0.918 / 0.918 |
| 7 to 10 | 42 | 1.028 | 0.979 | 5 | 1.634 / 1.089 | 37 | 0.965 / 0.965 |

Per family and parameter count, comparison 2 (geometric mean, n):

| family | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 12 | 14 | 16 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| di | 0.58 (10) |  |  |  |  |  |  |  |  |  |  |
| masses |  |  | 0.47 (7) |  | 0.75 (6) |  | 1.11 (3) | 1.06 (2) | 0.76 (1) | 0.69 (1) | 0.56 (1) |
| pop |  |  | 0.58 (8) | 0.26 (11) | 0.87 (9) | 1.00 (15) | 0.96 (12) |  |  |  |  |
| rand |  |  |  |  | 0.96 (3) |  | 0.91 (5) | 0.92 (5) | 0.66 (2) | 0.51 (1) | 0.46 (1) |
| sys3x2 |  | 0.49 (5) |  |  |  |  |  |  |  |  |  |



#### Within-family series (both comparisons)

**masses N2 (params 4 to 16)**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| masses2_N4 | 4 | 307 | 0.77 | 0.773 |
| masses3_N2 | 6 | 169 | 1.12 | 1.040 |
| masses4_N2 | 8 | 327 | 1.27 | 1.025 |
| masses5_N2 | 10 | 373 | 1.21 | 0.894 |
| masses6_N2 | 12 | 383 | 1.09 | 0.758 |
| masses7_N2 | 14 | 393 | 0.96 | 0.694 |
| masses8_N2 | 16 | 399 | 0.77 | 0.561 |

**rand x5 m15**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| rand_t8_x5_m15_s0 | 8 | 1035 | 0.81 | 0.805 |
| rand_t10_x5_m15_s0 | 10 | 1859 | 0.77 | 0.771 |
| rand_t12_x5_m15_s0 | 12 | 1012 | 0.63 | 0.626 |
| rand_t14_x5_m15_s0 | 14 | 2470 | 0.51 | 0.507 |
| rand_t16_x5_m15_s0 | 16 | 1876 | 0.46 | 0.458 |

**rand x5 m20 (s0)**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| rand_t8_x5_m20_s0 | 8 | 4111 | 0.88 | 0.876 |
| rand_t10_x5_m20_s0 | 10 | 6124 | 0.95 | 0.954 |
| rand_t12_x5_m20_s0 | 12 | 6143 | 0.70 | 0.703 |

**rand x5 m20 at 6, 8, 10 (both seeds)**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| rand_t6_x5_m20_s0 | 6 | 1774 | 0.98 | 0.979 |
| rand_t6_x5_m20_s1 | 6 | 5063 | 0.98 | 0.980 |
| rand_t8_x5_m20_s0 | 8 | 4111 | 0.88 | 0.876 |
| rand_t8_x5_m20_s1 | 8 | 8737 | 0.95 | 0.953 |
| rand_t10_x5_m20_s0 | 10 | 6124 | 0.95 | 0.954 |
| rand_t10_x5_m20_s1 | 10 | 14849 | 1.05 | 1.055 |

**rand x6 m24 and m18**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| rand_t6_x6_m24_s0 | 6 | 17134 | 0.93 | 0.928 |
| rand_t8_x6_m24_s0 | 8 | 32476 | 0.98 | 0.977 |
| rand_t10_x6_m24_s0 | 10 | 71221 | 0.95 | 0.948 |
| rand_t8_x6_m18_s0 | 8 | 9378 | 0.97 | 0.972 |
| rand_t10_x6_m18_s0 | 10 | 15312 | 0.89 | 0.886 |

**masses3, horizon N2 to N7 (6 params fixed)**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| masses3_N2 | 6 | 169 | 1.12 | 1.040 |
| masses3_N3 | 6 | 955 | 1.07 | 0.939 |
| masses3_N4 | 6 | 3643 | 1.00 | 0.898 |
| masses3_N5 | 6 | 10445 | 0.79 | 0.794 |
| masses3_N6 | 6 | 22152 | 0.66 | 0.657 |
| masses3_N7 | 6 | 38353 | 0.39 | 0.389 |

**masses4, horizon N2 to N4 (8 params fixed)**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| masses4_N2 | 8 | 327 | 1.27 | 1.025 |
| masses4_N3 | 8 | 2954 | 1.67 | 1.138 |
| masses4_N4 | 8 | 16343 | 1.93 | 1.180 |

**masses5, horizon N2 to N3 (10 params fixed)**

| problem | params | regions | ratio (1) | ratio (2) |
|---|---:|---:|---:|---:|
| masses5_N2 | 10 | 373 | 1.21 | 0.894 |
| masses5_N3 | 10 | 5273 | 2.36 | 1.246 |



#### Regression, 6 to 12 parameters (n = 63): log(ratio) on family + params + m/nx + log10(regions)

| comparison | term | coefficient | se | p |
|---|---|---:|---:|---:|
| 1 | Intercept | -0.196 | 0.219 | 0.374 |
| 1 | C(fam)[T.pop] | -0.052 | 0.087 | 0.554 |
| 1 | C(fam)[T.rand] | -0.062 | 0.120 | 0.609 |
| 1 | nt | 0.018 | 0.022 | 0.416 |
| 1 | m_nx | 0.014 | 0.006 | 0.022 |
| 1 | lreg | -0.021 | 0.031 | 0.500 |
| 1 | R2 | 0.22 | | |
| 2 | Intercept | -0.203 | 0.168 | 0.231 |
| 2 | C(fam)[T.pop] | 0.157 | 0.067 | 0.023 |
| 2 | C(fam)[T.rand] | 0.195 | 0.092 | 0.038 |
| 2 | nt | -0.011 | 0.017 | 0.511 |
| 2 | m_nx | 0.014 | 0.005 | 0.003 |
| 2 | lreg | -0.018 | 0.024 | 0.441 |
| 2 | R2 | 0.22 | | |
| 2 (|A|/nx) | Intercept | -0.893 | 0.236 | 0.000 |
| 2 (|A|/nx) | C(fam)[T.pop] | 0.109 | 0.057 | 0.060 |
| 2 (|A|/nx) | C(fam)[T.rand] | 0.112 | 0.069 | 0.111 |
| 2 (|A|/nx) | nt | -0.008 | 0.015 | 0.590 |
| 2 (|A|/nx) | aset_over_nx | 1.146 | 0.246 | 0.000 |
| 2 (|A|/nx) | lreg | -0.066 | 0.021 | 0.003 |

#### Regression, 4 to 16 parameters (n = 93): log(ratio) on family + params + m/nx + log10(regions)

| comparison | term | coefficient | se | p |
|---|---|---:|---:|---:|
| 1 | Intercept | -1.133 | 0.461 | 0.016 |
| 1 | C(fam)[T.pop] | 0.085 | 0.218 | 0.699 |
| 1 | C(fam)[T.rand] | 0.259 | 0.334 | 0.441 |
| 1 | nt | 0.050 | 0.038 | 0.188 |
| 1 | m_nx | 0.036 | 0.018 | 0.045 |
| 1 | lreg | 0.014 | 0.083 | 0.865 |
| 1 | R2 | 0.11 | | |
| 2 | Intercept | -1.125 | 0.455 | 0.015 |
| 2 | C(fam)[T.pop] | 0.216 | 0.215 | 0.318 |
| 2 | C(fam)[T.rand] | 0.449 | 0.330 | 0.177 |
| 2 | nt | 0.031 | 0.038 | 0.416 |
| 2 | m_nx | 0.035 | 0.018 | 0.052 |
| 2 | lreg | 0.013 | 0.082 | 0.873 |
| 2 | R2 | 0.08 | | |
| 2 (|A|/nx) | Intercept | -2.255 | 0.805 | 0.006 |
| 2 (|A|/nx) | C(fam)[T.pop] | 0.042 | 0.194 | 0.828 |
| 2 (|A|/nx) | C(fam)[T.rand] | 0.159 | 0.264 | 0.549 |
| 2 (|A|/nx) | nt | 0.037 | 0.036 | 0.306 |
| 2 (|A|/nx) | aset_over_nx | 2.047 | 0.922 | 0.029 |
| 2 (|A|/nx) | lreg | -0.052 | 0.080 | 0.517 |



**Answer.** Not parameter count. (a) Within a family the ratio falls as parameters grow: masses N2 1.04 (6), 1.03 (8), 0.89 (10), 0.76 (12), 0.69 (14), 0.56 (16) against complete partitions (any solver: 1.12, 1.27, 1.21, 1.09, 0.96, 0.77); rand x5 m15 0.81, 0.77, 0.63, 0.51, 0.46 at 8, 10, 12, 14, 16 (both comparisons equal); rand x5 m20 s0 0.88, 0.95, 0.70 at 8, 10, 12. (b) Along the constraint and horizon axes at fixed parameter count the ratio moves by as much as across the whole band and in both directions: masses4 N2 to N4 1.03, 1.14, 1.18 (worse), masses5 N2 to N3 0.89, 1.25 (worse), masses3 N2 to N7 1.04 to 0.39 (better); rand t8 m15, m20, m24 0.81, 0.88 (0.95 for seed 1), 0.98; the m sweep 0.77 to 1.02. (c) In the regression on family, params, m/nx and log regions (63 problems with 6 to 12 parameters) the parameter coefficient is -0.011 (p = 0.51, comparison 2) and +0.018 (p = 0.42, comparison 1), m/nx is +0.014 per unit (p = 0.003 and 0.022), the pop and rand terms are +0.157 and +0.195 against masses (p = 0.02, 0.04); with the active-set size over nx in place of m/nx the coefficient is 1.15 (p < 0.001), log regions -0.066 (p = 0.003) and params -0.008 (p = 0.59). With the Case-2 share in the model (pooled 6 to 12, R2 0.33) the parameter term is +0.001 (p = 0.95), Case-2 share +0.50 (p < 0.001), log regions -0.044 (p = 0.04); per family: pop Case-2 +0.47 (p < 0.001, R2 0.59), masses +2.56 (p < 0.001, R2 0.79), params +0.036 (p = 0.02) within masses only. So the 7 to 10 band is the problems that fall in it: pop with a Case-2 share of 0.5 to 0.7 (pop_021 0.59, pop_086, pop_090) and masses with k of 4 or 5 and thin regions. (d) The 4 to 16 parameter pooled fit is weaker (R2 0.08 to 0.11) because the 12 to 16 parameter problems are all masses and rand winners.

### Q2. Facet count against constraint combinations: is there a crossover?

Work units per region. mplcp: facets of the region (rows), Case-2 facets (from `structure_feat`), rank-1 members tested, builds, LPs outside the chain plus box-chain objectives. Winner: candidate active sets generated (`CandGen`, for `parametric_daqp` the `PdTests`), LICQ or rank rejections (`CombRankFail`, `PdLicq`), infeasible (`CombInfeasible`, `PdEmpty`), LPs. One cold solve per solver each; the counts are exact, not timed. For `graph`/`combinatorial_graph` the rank rejections are zero in the census (the graph family removes dependent sets before it counts them), so compare their LPs and candidates.

#### Work units per region, 46 problems (mplcp ledger solve against the winner census solve)

| problem | params | m | regions | mplcp: facets / region | mplcp: Case-2 facets / region | mplcp: rank-1 members tested / region | mplcp: builds / region | mplcp: LPs + chain objectives / region | winner | winner: candidates / region | winner: LICQ or rank rejections / region | winner: infeasible / region | winner: pd tests / region | winner: LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| masses3_N2 | 6 |  | 169 | 17.4 | 10.1 | 1.1 | 0.99 | 23.7 | graph | 5.1 | 0.0 | 0.0 | 0.0 | 25.7 |
| masses3_N3 | 6 |  | 955 | 15.4 | 8.6 | 1.8 | 1.06 | 33.0 | graph | 5.5 | 0.0 | 0.0 | 0.0 | 38.4 |
| masses3_N4 | 6 |  | 3643 | 14.7 | 8.0 | 3.1 | 1.12 | 42.7 | graph | 6.7 | 0.0 | 0.0 | 0.0 | 53.0 |
| pop_017 | 6 |  | 4142 | 13.7 | 7.5 | 2.3 | 1.00 | 25.3 | parametric_daqp | 14.5 | 10.2 | 3.3 | 14.5 | 24.2 |
| pop_025 | 6 |  | 5441 | 11.4 | 5.9 | 1.9 | 1.00 | 30.3 | parametric_daqp | 16.5 | 11.1 | 4.4 | 16.5 | 29.7 |
| pop_049 | 6 |  | 9341 | 13.7 | 6.0 | 1.6 | 1.00 | 29.1 | graph | 3.0 | 0.0 | 0.0 | 0.0 | 32.3 |
| pop_053 | 6 |  | 2441 | 12.2 | 4.2 | 1.4 | 1.00 | 21.1 | graph | 2.6 | 0.0 | 0.0 | 0.0 | 23.4 |
| pop_081 | 6 |  | 4 | 13.5 | 0.5 | 0.0 | 0.75 | 16.8 | parametric_daqp | 1.8 | 0.8 | 0.0 | 1.8 | 17.5 |
| rand_t6_x5_m20_s0 | 6 |  | 1774 | 14.9 | 6.8 | 0.2 | 1.00 | 21.3 | graph | 1.9 | 0.0 | 0.0 | 0.0 | 24.1 |
| rand_t6_x5_m20_s1 | 6 |  | 5063 | 9.7 | 4.6 | 2.6 | 1.00 | 22.9 | combinatorial_graph | 7.8 | 0.0 | 0.0 | 0.0 | 28.8 |
| pop_004 | 7 |  | 247 | 19.8 | 4.7 | 0.2 | 1.39 | 21.5 | parametric_daqp | 14.7 | 10.7 | 2.5 | 14.7 | 21.9 |
| pop_021 | 7 |  | 679 | 18.1 | 11.6 | 3.9 | 1.00 | 23.1 | combinatorial_graph | 7.3 | 0.0 | 0.0 | 0.0 | 23.9 |
| pop_037 | 7 |  | 18615 | 11.9 | 7.1 | 3.5 | 1.00 | 25.0 | parametric_daqp | 7.8 | 4.9 | 1.9 | 7.8 | 24.8 |
| pop_054 | 7 |  | 20 | 16.4 | 14.6 | 0.2 | 0.95 | 20.1 | combinatorial_graph | 11.6 | 0.0 | 0.0 | 0.0 | 22.1 |
| pop_056 | 7 |  | 107 | 16.3 | 3.3 | 0.5 | 1.08 | 18.3 | parametric_daqp | 10.0 | 6.3 | 2.7 | 10.0 | 18.8 |
| pop_065 | 7 |  | 1089 | 19.9 | 10.6 | 0.7 | 1.01 | 27.1 | combinatorial | 0.0 | 1.7 | 0.2 | 0.0 | 30.9 |
| pop_068 | 7 |  | 86 | 16.4 | 4.1 | 0.6 | 0.99 | 19.3 | parametric_daqp | 8.3 | 5.8 | 1.5 | 8.3 | 20.2 |
| pop_073 | 7 |  | 23 | 17.7 | 15.7 | 0.3 | 0.96 | 21.6 | combinatorial_graph | 12.0 | 0.0 | 0.0 | 0.0 | 23.4 |
| pop_080 | 7 |  | 273 | 17.1 | 7.4 | 0.5 | 1.00 | 21.9 | graph | 3.3 | 0.0 | 0.0 | 0.0 | 24.9 |
| pop_085 | 7 |  | 121 | 14.2 | 3.8 | 0.8 | 0.99 | 20.1 | parametric_daqp | 10.0 | 6.0 | 3.0 | 10.0 | 21.0 |
| pop_086 | 7 |  | 3625 | 18.0 | 14.3 | 2.1 | 1.00 | 36.2 | combinatorial | 0.0 | 6.4 | 0.2 | 0.0 | 38.3 |
| pop_097 | 7 |  | 20574 | 18.7 | 12.8 | 3.6 | 1.00 | 39.6 | parametric_daqp | 24.5 | 20.2 | 3.4 | 24.5 | 39.1 |
| masses4_N2 | 8 |  | 327 | 28.2 | 15.4 | 1.1 | 1.07 | 29.5 | combinatorial | 0.0 | 6.3 | 0.2 | 0.0 | 32.0 |
| masses4_N3 | 8 |  | 2954 | 25.1 | 13.9 | 2.5 | 1.32 | 44.1 | combinatorial | 0.0 | 8.4 | 0.3 | 0.0 | 49.1 |
| masses4_N4 | 8 |  | 16343 | 22.9 | 12.1 | 4.4 | 1.53 | 57.8 | combinatorial | 0.0 | 12.9 | 0.3 | 0.0 | 71.4 |
| pop_007 | 8 |  | 12235 | 21.3 | 13.9 | 2.2 | 1.00 | 35.6 | parametric_daqp | 28.3 | 23.5 | 3.9 | 28.3 | 35.7 |
| pop_010 | 8 |  | 36 | 37.1 | 27.6 | 0.8 | 0.97 | 34.0 | parametric_daqp | 18.5 | 17.5 | 0.0 | 18.5 | 34.3 |
| pop_016 | 8 |  | 384 | 26.0 | 18.1 | 0.7 | 1.00 | 27.2 | combinatorial_graph | 10.6 | 0.0 | 0.0 | 0.0 | 28.8 |
| pop_027 | 8 |  | 1472 | 25.7 | 16.6 | 0.5 | 1.00 | 31.9 | combinatorial | 0.0 | 0.6 | 0.1 | 0.0 | 35.2 |
| pop_069 | 8 |  | 26 | 23.7 | 18.9 | 0.5 | 0.96 | 24.4 | combinatorial_graph | 13.5 | 0.0 | 0.0 | 0.0 | 26.0 |
| pop_090 | 8 |  | 438 | 23.2 | 20.0 | 1.0 | 1.00 | 30.2 | combinatorial_graph | 17.4 | 0.0 | 0.0 | 0.0 | 32.6 |
| pop_098 | 8 |  | 269 | 26.3 | 15.7 | 1.0 | 1.01 | 30.3 | combinatorial_graph | 16.7 | 0.0 | 0.0 | 0.0 | 32.7 |
| rand_t8_x5_m20_s1 | 8 |  | 8737 | 13.6 | 8.2 | 5.1 | 1.00 | 24.0 | combinatorial_graph | 5.8 | 0.0 | 0.0 | 0.0 | 27.7 |
| rand_t8_x6_m18_s0 | 8 |  | 9378 | 16.4 | 6.8 | 3.4 | 1.00 | 22.6 | combinatorial_graph | 5.2 | 0.0 | 0.0 | 0.0 | 25.8 |
| rand_t8_x6_m24_s0 | 8 |  | 32476 | 16.6 | 8.7 | 5.4 | 1.00 | 26.8 | combinatorial_graph | 9.8 | 0.0 | 0.0 | 0.0 | 33.3 |
| masses5_N2 | 10 |  | 373 | 42.7 | 19.2 | 0.5 | 1.20 | 38.4 | combinatorial | 0.0 | 7.8 | 0.2 | 0.0 | 37.4 |
| masses5_N3 | 10 |  | 5273 | 38.5 | 19.3 | 2.9 | 1.77 | 54.9 | combinatorial | 0.0 | 12.1 | 0.2 | 0.0 | 57.7 |
| rand_t10_x5_m20_s0 | 10 |  | 6124 | 29.5 | 10.8 | 0.9 | 1.00 | 22.0 | parametric_daqp | 8.5 | 6.8 | 0.7 | 8.5 | 25.0 |
| rand_t10_x5_m20_s1 | 10 |  | 14849 | 19.3 | 9.5 | 3.1 | 1.00 | 24.3 | combinatorial_graph | 3.9 | 0.0 | 0.0 | 0.0 | 27.8 |
| rand_t10_x6_m24_s0 | 10 |  | 71221 | 21.6 | 9.5 | 1.8 | 1.00 | 25.8 | parametric_daqp | 9.9 | 7.0 | 1.9 | 9.9 | 28.4 |
| pop_030 | 7 |  | 286 | 6.8 | 0.0 | 0.0 | 1.00 | 18.8 | graph | 1.1 | 0.0 | 0.0 | 0.0 | 21.0 |
| pop_005 | 7 |  | 10289 | 15.5 | 5.4 | 1.6 | 1.00 | 35.1 | graph | 4.4 | 0.0 | 0.0 | 0.0 | 42.0 |
| pop_018 | 6 |  | 20800 | 10.8 | 3.2 | 2.6 | 1.00 | 23.8 | parametric_daqp | 24.6 | 10.1 | 13.4 | 24.6 | 24.6 |
| rand_t8_x5_m15_s0 | 8 |  | 1035 | 21.9 | 6.8 | 0.0 | 1.00 | 19.1 | parametric_daqp | 8.5 | 6.1 | 1.4 | 8.5 | 20.2 |
| pop_076 | 8 |  | 15008 | 15.1 | 6.7 | 2.3 | 1.00 | 28.6 | combinatorial | 0.0 | 2.0 | 0.0 | 0.0 | 33.9 |
| rand_t10_x5_m15_s0 | 10 |  | 1859 | 28.5 | 6.9 | 0.6 | 1.00 | 19.9 | parametric_daqp | 6.6 | 4.8 | 0.8 | 6.6 | 23.2 |

#### Series A: masses, horizon N2, params 6 to 16

| problem | params | m | regions | mplcp: facets / region | mplcp: Case-2 facets / region | mplcp: rank-1 members tested / region | mplcp: builds / region | mplcp: LPs + chain objectives / region | winner | winner: candidates / region | winner: LICQ or rank rejections / region | winner: infeasible / region | winner: pd tests / region | winner: LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| masses3_N2 | 6 | 23 | 169 | 17.4 | 10.1 | 1.1 | 0.99 | 23.7 | graph | 5.1 | 0.0 | 0.0 | 0.0 | 25.7 |
| masses4_N2 | 8 |  | 327 | 28.2 | 15.4 | 1.1 | 1.07 | 29.5 | combinatorial | 0.0 | 6.3 | 0.2 | 0.0 | 32.0 |
| masses5_N2 | 10 |  | 373 | 42.7 | 19.2 | 0.5 | 1.20 | 38.4 | combinatorial | 0.0 | 7.8 | 0.2 | 0.0 | 37.4 |
| masses6_N2 | 12 |  | 383 | 56.7 | 20.2 | 0.5 | 1.20 | 45.5 | combinatorial | 0.0 | 7.6 | 0.1 | 0.0 | 41.1 |
| masses7_N2 | 14 |  | 393 | 69.8 | 20.7 | 0.4 | 1.19 | 52.9 | combinatorial | 0.0 | 7.4 | 0.1 | 0.0 | 44.4 |
| masses8_N2 | 16 |  | 399 | 82.7 | 21.2 | 0.1 | 1.19 | 66.0 | combinatorial | 0.0 | 7.3 | 0.1 | 0.0 | 48.0 |

#### Series B: rand x5 m15, params 8 to 16

| problem | params | m | regions | mplcp: facets / region | mplcp: Case-2 facets / region | mplcp: rank-1 members tested / region | mplcp: builds / region | mplcp: LPs + chain objectives / region | winner | winner: candidates / region | winner: LICQ or rank rejections / region | winner: infeasible / region | winner: pd tests / region | winner: LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| rand_t8_x5_m15_s0 | 8 | 15 | 1035 | 21.9 | 6.8 | 0.0 | 1.00 | 19.1 | parametric_daqp | 8.5 | 6.1 | 1.4 | 8.5 | 20.2 |
| rand_t10_x5_m15_s0 | 10 | 15 | 1859 | 28.5 | 6.9 | 0.6 | 1.00 | 19.9 | parametric_daqp | 6.6 | 4.8 | 0.8 | 6.6 | 23.2 |
| rand_t12_x5_m15_s0 | 12 | 15 | 1012 | 37.3 | 7.6 | 0.2 | 1.00 | 23.9 | graph | 1.4 | 0.0 | 0.0 | 0.0 | 28.0 |
| rand_t14_x5_m15_s0 | 14 | 15 | 2470 | 41.9 | 6.6 | 0.3 | 1.00 | 27.9 | graph | 1.5 | 0.0 | 0.0 | 0.0 | 31.9 |
| rand_t16_x5_m15_s0 | 16 | 15 | 1876 | 44.7 | 6.9 | 0.6 | 1.00 | 31.5 | graph | 1.4 | 0.0 | 0.0 | 0.0 | 36.4 |

#### Series C: rand x5 m20 s0, params 6 to 12 (two winners per problem)

| problem | params | m | regions | mplcp: facets / region | mplcp: Case-2 facets / region | mplcp: rank-1 members tested / region | mplcp: builds / region | mplcp: LPs + chain objectives / region | winner | winner: candidates / region | winner: LICQ or rank rejections / region | winner: infeasible / region | winner: pd tests / region | winner: LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| rand_t6_x5_m20_s0 | 6 | 20 | 1774 | 14.9 | 6.8 | 0.2 | 1.00 | 21.3 | combinatorial_graph | 15.9 | 0.0 | 0.0 | 0.0 | 27.2 |
| rand_t6_x5_m20_s0 | 6 | 20 | 1774 | 14.9 | 6.8 | 0.2 | 1.00 | 21.3 | parametric_daqp | 15.9 | 12.0 | 2.9 | 15.9 | 22.3 |
| rand_t7_x5_m20_s0 | 7 | 20 | 3685 | 17.1 | 7.2 | 0.4 | 1.00 | 22.0 | combinatorial_graph | 9.0 | 0.0 | 0.0 | 0.0 | 25.9 |
| rand_t7_x5_m20_s0 | 7 | 20 | 3685 | 17.1 | 7.2 | 0.4 | 1.00 | 22.0 | parametric_daqp | 9.0 | 6.8 | 1.2 | 9.0 | 22.9 |
| rand_t8_x5_m20_s0 | 8 | 20 | 4111 | 21.7 | 8.8 | 0.3 | 1.00 | 22.4 | combinatorial_graph | 8.7 | 0.0 | 0.0 | 0.0 | 25.2 |
| rand_t8_x5_m20_s0 | 8 | 20 | 4111 | 21.7 | 8.8 | 0.3 | 1.00 | 22.4 | parametric_daqp | 8.7 | 6.8 | 0.8 | 8.7 | 23.1 |
| rand_t9_x5_m20_s0 | 9 | 20 | 5914 | 24.4 | 9.7 | 0.7 | 1.00 | 24.0 | combinatorial_graph | 8.9 | 0.0 | 0.0 | 0.0 | 26.4 |
| rand_t9_x5_m20_s0 | 9 | 20 | 5914 | 24.4 | 9.7 | 0.7 | 1.00 | 24.0 | parametric_daqp | 8.9 | 6.9 | 1.0 | 8.9 | 24.3 |
| rand_t10_x5_m20_s0 | 10 | 20 | 6124 | 29.5 | 10.8 | 0.9 | 1.00 | 22.0 | combinatorial_graph | 8.5 | 0.0 | 0.0 | 0.0 | 26.7 |
| rand_t10_x5_m20_s0 | 10 | 20 | 6124 | 29.5 | 10.8 | 0.9 | 1.00 | 22.0 | parametric_daqp | 8.5 | 6.8 | 0.7 | 8.5 | 25.0 |
| rand_t12_x5_m20_s0 | 12 | 20 | 6143 | 38.7 | 11.3 | 0.2 | 1.00 | 24.9 | combinatorial_graph | 9.2 | 0.0 | 0.0 | 0.0 | 30.1 |
| rand_t12_x5_m20_s0 | 12 | 20 | 6143 | 38.7 | 11.3 | 0.2 | 1.00 | 24.9 | parametric_daqp | 9.3 | 7.3 | 1.0 | 9.3 | 28.1 |

#### Series D: rand t8 x5 s0, m 10 to 30 (two winners per problem)

| problem | params | m | regions | mplcp: facets / region | mplcp: Case-2 facets / region | mplcp: rank-1 members tested / region | mplcp: builds / region | mplcp: LPs + chain objectives / region | winner | winner: candidates / region | winner: LICQ or rank rejections / region | winner: infeasible / region | winner: pd tests / region | winner: LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| rand_t8_x5_m10_s0 | 8 | 10 | 108 | 22.1 | 4.7 | 0.0 | 0.99 | 18.0 | combinatorial_graph | 8.3 | 0.0 | 0.0 | 0.0 | 23.1 |
| rand_t8_x5_m10_s0 | 8 | 10 | 108 | 22.1 | 4.7 | 0.0 | 0.99 | 18.0 | parametric_daqp | 8.3 | 4.2 | 3.2 | 8.3 | 18.9 |
| rand_t8_x5_m15_s0 | 8 | 15 | 1035 | 21.9 | 6.8 | 0.0 | 1.00 | 19.1 | combinatorial_graph | 8.5 | 0.0 | 0.0 | 0.0 | 22.6 |
| rand_t8_x5_m15_s0 | 8 | 15 | 1035 | 21.9 | 6.8 | 0.0 | 1.00 | 19.1 | parametric_daqp | 8.5 | 6.1 | 1.4 | 8.5 | 20.2 |
| rand_t8_x5_m20_s0 | 8 | 20 | 4111 | 21.7 | 8.8 | 0.3 | 1.00 | 22.4 | combinatorial_graph | 8.7 | 0.0 | 0.0 | 0.0 | 25.2 |
| rand_t8_x5_m20_s0 | 8 | 20 | 4111 | 21.7 | 8.8 | 0.3 | 1.00 | 22.4 | parametric_daqp | 8.7 | 6.8 | 0.8 | 8.7 | 23.1 |
| rand_t8_x5_m25_s0 | 8 | 25 | 11237 | 21.5 | 10.0 | 0.6 | 1.00 | 26.8 | combinatorial_graph | 11.5 | 0.0 | 0.0 | 0.0 | 30.1 |
| rand_t8_x5_m25_s0 | 8 | 25 | 11237 | 21.5 | 10.0 | 0.6 | 1.00 | 26.8 | parametric_daqp | 11.5 | 9.4 | 1.2 | 11.5 | 27.2 |
| rand_t8_x5_m30_s0 | 8 | 30 | 19735 | 21.7 | 10.8 | 0.8 | 1.00 | 31.0 | combinatorial_graph | 15.3 | 0.0 | 0.0 | 0.0 | 35.3 |
| rand_t8_x5_m30_s0 | 8 | 30 | 19735 | 21.7 | 10.8 | 0.8 | 1.00 | 31.0 | parametric_daqp | 15.3 | 12.7 | 1.6 | 15.3 | 31.6 |



**Answer.** There is no crossover in LP counts and none in facet counts; the crossing is in the non-LP work.
* *Within a family along the parameter count* mplcp's facets per region grow linearly (rand x5 m20: 14.9, 17.1, 21.7, 24.4, 29.5, 38.7 at 6, 7, 8, 9, 10, 12 parameters; masses N2 17 to 83 at 6 to 16; rand m15 22 to 45 at 8 to 16) because a region has about one facet per decision variable of the parameter space. Its Case-2 facets grow slowly (6.8 to 11.3; masses N2 10 to 21; rand m15 flat at 6.6 to 7.6), rank-1 members tested stay under one per region (0.1 to 0.9), builds are 1.0 per region (1.2 on masses), and LPs plus chain objectives per region rise from 21 to 25 (rand x5 m20), from 19 to 32 (rand m15), from 24 to 66 (masses N2). The winners' LPs per region rise 27 to 30, 20 to 36 and 26 to 48; their candidate sets per region fall 16 to 9 (cg) and 8.5 to 1.4 (graph). So mplcp's LP-equivalent count is below the winner's at every parameter count except masses N2 at 10 to 16 parameters (38.4 against 37.4, 45.5 against 41.1, 52.9 against 44.4, 66.0 against 48.0), where the ratio is nevertheless 0.89, 0.76, 0.69 and 0.56 (complete partitions): the count of LP-like events does not decide the time. Nothing in these counts changes sign between 6 and 10 parameters in the other two families.
* *Along m at fixed parameters (series D, t = 8, x = 5)* facets per region are constant (21.5 to 22.1) while Case-2 facets per region double (4.7, 6.8, 8.8, 10.0, 10.8) and rank-1 members per region go from 0 to 0.8; the winners' candidate sets rise 8.3 to 15.3 and their LPs 23 to 35 (cg) or 19 to 32 (pd tests with LICQ rejections 4.2 to 12.7); mplcp's LP-equivalents rise 18.0 to 31.0. Both sides grow at the same rate in LPs. mplcp's lead in time (cost per region 60 against 86 us at m = 10) shrinks because the part that grows only for mplcp is the search: 3.6 us per region at m = 10, 24 us at m = 30, which is what turns 0.77 into 1.02. The winner's advantage is therefore not fewer LPs or fewer candidates but fewer non-LP operations per candidate: on pop_021, pop_090 and pop_098 the winners spend 7 to 10 us per region outside their builds against mplcp's 25 to 38 for search and other, with equal build time per region (88.8 against 84.1 us on pop_021).
* *Where the time curves cross:* the median ratio over three seeds reaches 1.0 at m of about 23 and stays at 1.02 for m = 25 and 30 (the seeds scatter 0.89 to 1.17, and the largest instances of each m are the dearest: seed 2 at m = 30 has 59,157 regions and 1.17).

### Q3. The builder boundary at 6 to 7 parameters

**Correction of the premise.** The clip covers 2 to 5 parameters (`clip_flags`, arms 2 to 5) and the box-chain LP path starts at 6 (`nt >= 6 && chain_on()`); the shared LP builder is only the fallback when the chain is off. So the implementation boundary is between 5 and 6 parameters, not between 6 and 7. Switch: statics `CLIP_MAX` (default 5) and `CHAIN_MIN` (default 6), set by `builder_ab` through `set_builder_boundary`; the same binary runs the default (D, twice, one as A/A) and the variant (V) in shuffled order in each task, 5 alternations, region counts equal in all 24 problem-variants.

#### Builder boundary: variant time over default time (same binary, same task, shuffled; A/A = second default copy)

| problem | params | variant | V / D median | range | A/A (D2 / D) | D ms | V ms | regions D / V | tasks |
|---|---:|---|---:|---|---:|---:|---:|---|---:|
| pop_009 | 4 | LP path forced from 2 params | 1.236 | 1.22 to 1.25 | 1.000 | 1.76 | 2.19 | 63 / 63 | 5 |
| pop_012 | 5 | LP path forced from 2 params | 1.009 | 1.00 to 1.03 | 1.002 | 66.32 | 66.00 | 1047 / 1047 | 5 |
| pop_040 | 5 | LP path forced from 2 params | 1.437 | 1.33 to 1.59 | 1.008 | 133.53 | 194.60 | 2007 / 2007 | 5 |
| pop_043 | 4 | LP path forced from 2 params | 1.369 | 1.36 to 1.39 | 1.002 | 27.99 | 38.77 | 899 / 899 | 5 |
| pop_059 | 4 | LP path forced from 2 params | 1.109 | 1.10 to 1.14 | 0.995 | 1.63 | 1.81 | 53 / 53 | 5 |
| pop_075 | 5 | LP path forced from 2 params | 0.891 | 0.71 to 1.55 | 1.025 | 4.91 | 4.05 | 119 / 119 | 5 |
| pop_083 | 5 | LP path forced from 2 params | 1.103 | 1.09 to 1.19 | 0.974 | 1036.14 | 1157.15 | 13266 / 13266 | 5 |
| masses3_N2 | 6 | clip up to 6 params | 2.762 | 2.76 to 2.77 | 1.003 | 17.34 | 47.98 | 169 / 169 | 5 |
| pop_011 | 6 | clip up to 6 params | 1.757 | 1.73 to 1.76 | 0.996 | 21.82 | 38.30 | 397 / 397 | 5 |
| pop_049 | 6 | clip up to 6 params | 1.580 | 1.56 to 1.59 | 1.006 | 1155.27 | 1837.44 | 9341 / 9341 | 5 |
| pop_053 | 6 | clip up to 6 params | 1.772 | 1.73 to 1.78 | 1.002 | 196.46 | 348.29 | 2441 / 2441 | 5 |
| rand_t6_x5_m20_s0 | 6 | clip up to 6 params | 2.335 | 2.29 to 2.76 | 0.999 | 138.16 | 322.58 | 1774 / 1774 | 5 |
| masses3_N2 | 6 | clip up to 6 params (no budget) | 2.967 | 2.96 to 2.98 | 0.998 | 17.44 | 51.91 | 169 / 169 | 5 |
| pop_011 | 6 | clip up to 6 params (no budget) | 2.052 | 1.90 to 2.08 | 1.006 | 22.52 | 46.81 | 397 / 397 | 5 |
| pop_004 | 7 | clip up to 7 params | 8.015 | 7.08 to 8.23 | 1.001 | 19.82 | 158.85 | 247 / 247 | 5 |
| pop_021 | 7 | clip up to 7 params | 6.308 | 6.26 to 6.34 | 0.999 | 83.55 | 526.91 | 679 / 679 | 5 |
| pop_054 | 7 | clip up to 7 params | 7.550 | 3.33 to 9.68 | 1.004 | 1.43 | 10.90 | 20 / 20 | 5 |
| pop_056 | 7 | clip up to 7 params | 6.721 | 6.67 to 6.78 | 1.003 | 6.47 | 43.42 | 107 / 107 | 5 |
| pop_065 | 7 | clip up to 7 params | 4.783 | 4.74 to 4.81 | 1.002 | 133.86 | 640.57 | 1089 / 1089 | 5 |
| pop_073 | 7 | clip up to 7 params | 7.839 | 7.84 to 7.93 | 1.000 | 1.92 | 15.10 | 23 / 23 | 5 |
| pop_010 | 8 | clip up to 8 params | 5.780 | 5.77 to 5.81 | 1.000 | 5.80 | 33.54 | 36 / 36 | 5 |
| pop_016 | 8 | clip up to 8 params | 6.059 | 6.05 to 6.07 | 0.998 | 58.68 | 355.45 | 384 / 384 | 5 |
| pop_069 | 8 | clip up to 8 params | 6.475 | 6.44 to 6.53 | 0.999 | 3.36 | 21.80 | 26 / 26 | 5 |
| pop_098 | 8 | clip up to 8 params | 6.019 | 5.98 to 6.07 | 1.001 | 41.47 | 249.29 | 269 / 269 | 5 |



**Answer.** The boundary is where it should be and costs nothing: at 4 and 5 parameters the clip beats the box-chain LP path by 0.9 to 1.44 times (median over the 7 problems 1.11; pop_075 0.89 with a 0.71 to 1.55 range is noise at 4 ms); at 6 the clip costs 1.6 to 2.8 times (2.05 and 2.97 with the vertex budget removed, so the budget is not what makes it slow); at 7 and 8 it costs 4.8 to 8.0 and 5.8 to 6.5 times (the clip gives up at its budget or vertex guard and the box chain runs afterwards). The jump in the ratio from 5 to 6 parameters (0.26 to 0.84) is 3.3 times, the builder boundary accounts for at most 1.4 of it, and the band at 7 to 10 is not caused by it. The LP path forced at 4 to 5 parameters uses a chain tuned for 6 and more, so it is a fair upper bound of the cost of lacking the clip there, not of a re-tuned LP path.

### Q4. The 10 parameter band

Band geometric means, both comparisons, are in the first table of question 1: 10 parameters 1.093 (any solver) and 0.955 (complete partitions), 7 problems: masses5_N2, masses5_N3 and five rand_t10 problems.

| set (10 parameters) | n | any solver | complete partitions |
|---|---:|---:|---:|
| band | 7 | 1.093 | 0.955 |
| masses | 2 | 1.691 | 1.055 |
| rand | 5 | 0.918 | 0.918 |
| band without masses5_N3 | 6 | not defined by rule (parametric_daqp on masses) | 0.914 |

| problem | goal status 4 (1) | goal status 4 (2) | paired now | winner |
|---|---:|---:|---:|---|
| masses5_N2 | 1.209 | 0.894 | 0.864 | combinatorial |
| masses5_N3 | 2.364 | 1.246 | 1.191 | combinatorial |
| rand_t10_x5_m20_s0 | 0.954 | 0.954 | 0.806 | parametric_daqp |
| rand_t10_x5_m20_s1 | 1.055 | 1.055 | 1.006 | combinatorial_graph |
| rand_t10_x6_m18_s0 | 0.886 | 0.886 | not re-timed | parametric_daqp |
| rand_t10_x6_m24_s0 | 0.948 | 0.948 | 0.902 | parametric_daqp |
| rand_t10_x5_m15_s0 | 0.771 | 0.771 | 0.718 | parametric_daqp |

**Answer.** The user is right that the 10 parameter bump has a different cause. Against any solver it is `parametric_daqp` on masses (1.09 against 1.69 on two problems), a reference that loses 23% to 31% of the thin regions (task #70). Against complete partitions the band is 0.955 and, without masses5_N3, 0.914. What is real is masses5_N3 (1.19 paired, 1.25 in goal status 4) and nothing else: rand_t10_x5_m20_s1 is 1.006 paired (1.055 in goal status 4 was inside the cross-run noise). The cause of masses5_N3 is the masses mechanism of the first structure study, not driver 1: 42% of its output regions are thin (radius below 1e-6), the box chain is switched off (`box_chain` off flag true), 39% of builds and 42% of the solve use the shared builder, extra regions are 3.3% of the solve (extra-region part of the gap), and 12.2% of the solve lies outside the builds and the neighbour search (166 us per region of "other", against 6.9 us in the first ledger). The rank-1 phase of masses5_N3 is only 6.3% of its solve, so the rank-1 lever of the other problems does not apply there. Of the rand_t10 problems only rand_t10_x5_m20_s1 shows the rank-1 signature (23.9% of its solve in rank-1 searches without candidate) and it is 1.006 paired; the others are 0.72 to 0.90.

### Q5. Size: fixed per-solve cost against per-region cost

#### Size within pop (comparison 2), 6 to 8 parameters

| problem | params | regions | mplcp ms | best other ms | ratio | mplcp us per region | other us per region |
|---|---:|---:|---:|---:|---:|---:|---:|
| pop_081 | 6 | 4 | 0.08 | 0.08 | 0.963 | 20.0 | 20.0 |
| pop_054 | 7 | 20 | 1.42 | 1.26 | 1.129 | 71.0 | 63.0 |
| pop_073 | 7 | 23 | 1.97 | 1.69 | 1.163 | 85.7 | 73.5 |
| pop_046 | 6 | 24 | 0.67 | 1.15 | 0.584 | 27.9 | 47.9 |
| pop_069 | 8 | 26 | 3.47 | 3.25 | 1.069 | 133.5 | 125.0 |
| pop_010 | 8 | 36 | 5.95 | 5.08 | 1.171 | 165.3 | 141.1 |
| pop_068 | 7 | 86 | 5.61 | 5.95 | 0.943 | 65.2 | 69.2 |
| pop_056 | 7 | 107 | 6.79 | 6.74 | 1.007 | 63.5 | 63.0 |
| pop_085 | 7 | 121 | 8.07 | 8.10 | 0.997 | 66.7 | 66.9 |
| pop_004 | 7 | 247 | 20.31 | 21.62 | 0.940 | 82.2 | 87.5 |
| pop_098 | 8 | 269 | 42.46 | 39.39 | 1.078 | 157.8 | 146.4 |
| pop_080 | 7 | 273 | 22.23 | 23.08 | 0.963 | 81.4 | 84.5 |
| pop_030 | 7 | 286 | 17.76 | 21.55 | 0.824 | 62.1 | 75.3 |
| pop_016 | 8 | 384 | 60.61 | 56.91 | 1.065 | 157.8 | 148.2 |
| pop_011 | 6 | 397 | 23.00 | 25.62 | 0.898 | 57.9 | 64.5 |
| pop_090 | 8 | 438 | 77.96 | 70.91 | 1.099 | 178.0 | 161.9 |
| pop_084 | 6 | 665 | 35.73 | 39.71 | 0.900 | 53.7 | 59.7 |
| pop_021 | 7 | 679 | 83.77 | 67.66 | 1.238 | 123.4 | 99.6 |
| pop_065 | 7 | 1089 | 137.16 | 126.98 | 1.080 | 126.0 | 116.6 |
| pop_027 | 8 | 1472 | 284.16 | 270.07 | 1.052 | 193.0 | 183.5 |
| pop_053 | 6 | 2441 | 202.01 | 213.54 | 0.946 | 82.8 | 87.5 |
| pop_086 | 7 | 3625 | 676.19 | 605.74 | 1.116 | 186.5 | 167.1 |
| pop_017 | 6 | 4142 | 433.14 | 420.23 | 1.031 | 104.6 | 101.5 |
| pop_025 | 6 | 5441 | 636.58 | 674.21 | 0.944 | 117.0 | 123.9 |
| pop_049 | 6 | 9341 | 1141.52 | 1207.84 | 0.945 | 122.2 | 129.3 |
| pop_005 | 7 | 10289 | 1837.10 | 2089.09 | 0.879 | 178.5 | 203.0 |
| pop_007 | 8 | 12235 | 2948.08 | 3008.36 | 0.980 | 241.0 | 245.9 |
| pop_076 | 8 | 15008 | 2326.97 | 3082.83 | 0.755 | 155.0 | 205.4 |
| pop_037 | 7 | 18615 | 2336.11 | 2332.59 | 1.002 | 125.5 | 125.3 |
| pop_097 | 7 | 20574 | 5079.20 | 4805.23 | 1.057 | 246.9 | 233.6 |
| pop_018 | 6 | 20800 | 2025.76 | 2863.50 | 0.707 | 97.4 | 137.7 |
| pop_061 | 8 | 33587 | 5725.10 | 6327.53 | 0.905 | 170.5 | 188.4 |
| pop_047 | 8 | 48144 | 11458.65 | 15547.83 | 0.737 | 238.0 | 322.9 |
| pop_028 | 8 | 82118 | 22321.87 | 24304.96 | 0.918 | 271.8 | 296.0 |
| pop_091 | 7 | 145023 | 29525.87 | 37170.18 | 0.794 | 203.6 | 256.3 |
| pop_032 | 8 | 178950 | 45993.14 | 54087.48 | 0.850 | 257.0 | 302.2 |

Regression on pop, 6 to 8 parameters (n=36): log(ratio) = -0.326 + -0.047 log10(regions) + 0.060 params; p(regions) = 0.027, R2 0.18.

* mplcp: time = -249 us + 79.2 us x regions (weights 1/time, pop, 6 to 8 parameters).
* best other: time = -297 us + 92.9 us x regions (weights 1/time, pop, 6 to 8 parameters).

Regression on pop, 7 to 8 parameters (n=27): log(ratio) = 0.196 + -0.067 log10(regions) + -0.000 params; p(regions) = 0.001, R2 0.37.

* mplcp: time = -757 us + 107.4 us x regions (weights 1/time, pop, 7 to 8 parameters).
* best other: time = -1007 us + 112.1 us x regions (weights 1/time, pop, 7 to 8 parameters).



Paired re-time, pop problems with 6 to 8 parameters (28 problems): regression of log(ratio) on log10(regions): slope -0.044 per decade (p = 0.045, R2 0.15); on the 22 problems with 7 or 8 parameters the slope is -0.018 (p = 0.47). By size, the median paired ratio is 1.08 for the 5 problems with at most 50 regions (pop_081 1.14, pop_054 1.05, pop_073 1.08, pop_010 1.15, pop_069 1.01), 0.93 for 50 to 300 regions (7 problems), 1.02 for 300 to 3000 (6) and 0.95 above 3000 (10). A fixed-plus-per-region fit of the time gap gives an intercept of 18 ms with p = 0.65 for the 28 problems and -3 ms for the 22 (not different from zero).

**Answer.** The size effect is small and the fixed cost is not the explanation. The absolute gaps of the small losers are 0.01 ms (pop_081, 4 regions), 0.06 (pop_054), 0.14 (pop_073), 0.03 (pop_069) and 0.57 (pop_010, whose paired range is 0.89 to 1.42); mplcp's total time for 4 regions is 70 us, so its start-up (root region, setup, first tableau) is of the order of 10 us above the winner's, not of 100 us. The loss of the mid-size pop problems (pop_021, pop_086, pop_090, pop_098, pop_016, pop_065) is per region: 25 to 38 us of search and other per region against 6 to 12 us for the winners' non-build part, at equal build cost (section 2.2). The goal status 4 ratios of the large winners (pop_091 0.79, pop_047 0.74, pop_032 0.85) are winners because their per-region cost is lower than the best other's (204 against 256 us on pop_091, 238 against 323 on pop_047). In the pooled goal status 4 data the per-region cost of the pop problems at 7 to 8 parameters ranges 62 to 270 us, so region count alone does not predict the time per region.

### Q6. Why combinatorial_graph wins on the small and mid-size pop problems

Per region (section 2.2): on pop_021, pop_090, pop_098, pop_016 and pop_069 the winner is `combinatorial_graph`; its build is 6% to 36% dearer (88.8, 156.9, 139.5, 145.0, 120.7 us against mplcp's 84.1, 146.2, 123.3, 116.9, 88.7) but its non-build part is 7.8, 7.4, 9.8, 5.8 and 7.1 us against mplcp's search plus other of 38.3, 25.4, 35.2, 33.9 and 40.2 (pop_069 with a 21.6 us start-up share from one cold solve). So the combinatorial graph walk is cheaper per region where its candidate generation is cheap: the number of candidate active sets it tests per region is 7.3, 17.4, 16.7, 10.6 and 13.5 (section 5, question 2), while mplcp has 11.6 to 20 Case-2 facets per region (pop_021 11.6, pop_090 20.0, pop_098 15.7, pop_016 18.1, pop_069 18.9) each of which runs the rank-1 prologue and mostly finds every member already known. The build per event is about equal (mplcp 4.10, combinatorial_graph 4.31 us on pop_021). The callgrind of `combinatorial_graph` on pop_021 by diag2-flame gives the instruction-level split of the winner's non-build 7.8 us; from the ledger side the answer is: mplcp pays 25 to 38 us per region for deciding that facets have no new neighbour, `combinatorial_graph` pays 6 to 10 for generating its candidates.

## 6. Remaining levers, ranked, each with its measured ceiling

Ceiling = share of mplcp's solve if the item cost nothing, mean over the 20 problems above 1.0 (8 above 1.07 in brackets); not additive. The gap to close is 6.2% (11.8%).

| rank | lever | ceiling, % of solve | measured how | remark |
|---:|---|---:|---|---|
| 1 | Rank-1 searches that return no candidate (pm empty 2.0, all members known 2.6 entry, members tested and all empty 2.7 in laps; 11.3 as `adjacent` time) | 11.3 (11.3) | `sc_ns` classes 11 to 13 | an oracle would skip all of it; real replacements are capped: certified global tests 1.7 (`mplcp_mix_ceiling.md`), proving empties differently 0.35 to 1.9 (`mplcp_infeas_proof.md`) |
| 1a | of which member machinery: polytope setup 0.9, cuts 0.1, witness 0.05, two-row + DAQP 1.0, LP 2.3 (4.3 in all) | 4.3 (4.5) | new flat-loop laps | LP part is the empties the LP proves (LP emptied 14,175 members on masses5_N3, 4,402 on rand_t10_x5_m20_s0) |
| 1b | of which entry prologue (vanishing rows, multipliers, member lookups) | 3.3 (3.1) | new lap slot 0 | all-known facets pay it with no member to test: 2.6 |
| 2 | Box-chain engine fallbacks | 3.4 (2.4) | `BOX_FB` phase | 0.2 to 7% by problem |
| 3 | Time outside builds and `adjacent` on masses4_N4 and masses5_N3 | 9.5 and 12.2 (not counted in the mean) | solve minus builds minus search | unexplained: not tableau (0.1%) and not overhead (0.3% to 0.4%); refused builds (11.8% and 8.6%) are already inside the build share; the facet loop wall time is 19.9% and 24.0% against `adjacent` 10.8% and 12.4%; next step is a timer around the code of the facet loop outside `adjacent` on masses |
| 4 | Refused builds | 1.5 (3.4); masses 5.7 | `b_ns` outcomes | masses only; reject-early-2 took the share from 13.0 to 4.7 |
| 5 | Per-region overhead outside the loop | 1.2 (1.1) | `ov_ns` | no lever |
| 6 | Tableau resolve | 0.5 (0.6) | `tab_ns` | no lever |
| 7 | Extra regions (genuine on pop and rand) | 0.4 (0.8) | gap split | not a loss |

Build-side levers are exhausted for this purpose: mplcp's build per region is 0.84 of the winners' (geometric mean over the 46 problems, 41 below 1), and the box chain plus the row tests are about 50% to 70% of the solve outside the three masses problems with the chain off.

## 7. Limits

* One cold solve per (problem, solver) for shares and counters; single solves of problems under 5 ms are noisy (pop_054, pop_073, pop_069, pop_081 "other" times). The gap split uses the shares scaled to the paired time, so a cold-solve shift moves the winner's build share (pop_086: winner non-build 13 us in the first ledger, 36 now).
* The m sweep ratio uses the first study's times for the other solvers (same files, unchanged code): a cross-run ratio.
* The `builder_ab` variants test the boundary with the same search code; they do not retune the chain for 4 and 5 parameters.
* The regressions use goal status 4 ratios (cross-run, noise about 3%) and the first study's structural features (m, nx, aset_over_nx), which are properties of the problem; the Case-2 share and the other solver-dependent features come from the new `structure_feat` runs.
* The structure table of 24 further problems and the 63-problem feature table are in `mplcp_gap_ledger_2_raw/`.

## Reproduction

Sources and scripts: Negishi `/scratch/negishi/hsuhsing/diag2` (`pair_short.sbatch`, `pair_long.sbatch`, `led.sbatch`, `led2.sbatch`, `feat.sbatch`, `sweep.sbatch`, `builder.sbatch`, lists `short.txt`, `long.txt`, `prob.txt`, `jobs2.txt`, `builder_man.txt`, raw JSON in `out/`). Analysis scripts and the derived tables: `bench/results/mplcp_gap_ledger_2_raw/` (`analyze_ledger.py`, `analyze_gs.py`, `analyze2.py`, `analyze3.py`, `analyze4.py`, `compose.py`, `features_now.tsv`, `ledger_rows.csv`, `sweep_summary.csv`).
