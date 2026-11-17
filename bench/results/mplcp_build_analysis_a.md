# Where the non-facet part of serial mplcp loses time: hardware counters, build ledger by counts, memory and layout (build-analysis-a)

Measurement only, no solver change. Base d9d8382 (main). Branch `build-analysis-a` holds the instrumentation (feature `hwc`, `hwc_lite`, `src/hwc.rs`, `examples/hwc_pair.rs`, `examples/hwc_total.rs`); only this file merges. Negishi (AMD EPYC 7763), serial, 1 CPU per task, release profile, mimalloc.

## Answer

1. **At d9d8382 the time gap on the losing problems is an instruction gap, not a cycles-per-instruction gap.** Measured on the same node at the same moment (order mplcp, winner, winner, mplcp; six counter sets), user-mode cycles ratio equals the time ratio to within 1.5% on 38 of 46 problems, and the CPI ratio (mplcp over winner) has median 1.004 on the 11 core problems. On the five worst losers it is 0.978 (pop_021), 0.903 (pop_073), 0.938 (pop_054), 0.955 (pop_010) and 1.004 (pop_086): mplcp's CPI is lower than the winner's there, and the losses come from 28.5%, 23.3%, 19.3%, 21.1% and 7.6% more instructions. The 5% to 18% "time over instructions" of `mplcp_flame_2.md` did not reproduce. The instruction ratios of this run (1.19 to 1.29 on the three 7-parameter losers) are higher than the callgrind ratios of that flame (1.00 to 1.12) because the winners now execute fewer instructions (pop_021 winner 522 M here against 645 M there); the cause was not isolated (different commit, glibc malloc under callgrind).
2. **Where the excess instructions are (section 2):** outside the region builds, in the search (neighbour search `adjacent`, per-region overhead, tableau work): +27.5, +14.3, +11.4, +23.4 and +10.5 points of the winner's instruction count on pop_021, pop_073, pop_054, pop_010, pop_086. Inside the builds the redundancy step (box chain plus row tests against the winner's one shared LP step) is +7.8 points on pop_073 and pop_054 and about zero or negative elsewhere. The law, the Chebyshev LPs and the facet bookkeeping are within 3 points everywhere. Build calls are equal (679 / 679 on pop_021) except on the masses problems, where mplcp makes 34% to 82% more build attempts (3,887 against 2,891 on masses4_N3, 24,605 against 16,078 on masses4_N4, 9,261 against 5,077 on masses5_N3): that is call-count excess.
3. **The excess is not more LPs, not bigger LPs, not slower LPs.** mplcp solves fewer LPs per region (5.5 against 8.8 on pop_021) with fewer pivots per LP (23 against 31; 12 against 29 on pop_073), on the same row counts (33 against 29 rows) and the same number of variables. What mplcp adds is the box chain: 47 to 79 rank-one simplex steps per region on the pop and rand problems, plus 1.4 to 2.1 factorisations per region, and the neighbour search.
4. **Cause of the CPI differences (small).** The box chain and the row tests run at IPC 2.5 (dispatch stalls, 5.1 to 5.3 branch mispredicts per 1000 instructions) against 2.9 to 3.3 for the winner's LP code (3.3 to 3.7 mispredicts per 1000). Over the whole solve mplcp has 3.1 times the L2 misses, 3.9 times the DRAM fills, 1.7 times the L1d fills, 1.2 times the instruction-cache L2 fills and 3.7 times the instruction fills from beyond L2 per instruction, but 0.88 times the branch mispredicts and 0.77 times the dispatch stalls; the two nearly cancel (CPI ratio 1.00). The one phase where memory is the visible cause is the law read from the parent's tableau (`law_tab`: 48 L1d fills and 7 L2 misses per 1000 instructions, IPC 2.3), which is 0.5% to 1.5% of the cycles. Page faults and allocation are not causes: allocations per region are 0.7 to 1.0 of the winner's except masses5_N3 and rand_t10 (the chain's engine fallbacks), and minor faults cost under 0.5% of the time.
5. **Ranked levers, with ceilings, are at the end.** The first is the search overhead (neighbour search and the per-region work outside the builds), ceiling 13% of mplcp time on pop_021 and 15% to 25% on rand_t8_x5_m20_s1 and rand_t10_x5_m20_s1.

## Method

* **Builds.** Job 46061744 (`gap_pair`, first `hwc_pair`), 46062130 (`gap_ledger`, `lp_census`, `flame_solve`), 46062200 (`hwc_pair`, five events per group), 46063991 (`hwc_total`), 46064553 (`hwc_total2`, with the algorithm counters). Node-local `/tmp`, `timeout 20m cargo build --release`, `tar -m`, `CC=gcc`. Binaries in `/scratch/negishi/hsuhsing/buildan/bin/`. Five build jobs, not one: the first `hwc_pair` could not read its counters (see "Counter route"), the radius_split instrumentation inflated mplcp's instruction count so the totals needed a second binary without it, and the algorithm counters came last.
* **Phase 0 (T0).** `gap_pair` (mplcp, winner, A/A copy in shuffled order), 46 problems times 3 alternations, array 46062202. The winner of each problem is the one of `mplcp_gap_ledger_2.md` T1 (complete-partition `combinatorial` for masses4 and masses5, `graph` for masses3). Counts: `gap_ledger` one cold solve per (problem, solver), arrays 46062818 and `lp_census --pair`, 46062819.
* **Counter route.** `perf_event_paranoid` is 2, so a user-mode group on the own thread works. perf is not installed, so the route is `perf_event_open` through the `libc` crate (already in `Cargo.lock`, no download). The first probe (46062149) showed that the group opened but read nothing: the NMI watchdog (`nmi_watchdog` 1) holds one of the six counters and the pinned group of six could not be scheduled. Five events per group worked, with `enabled` equal to `running` (no multiplexing). Six sets of five events (cycles and instructions in each): A branches, branch mispredicts, frontend stalls (generic); B L1d fills, DRAM fills, L2 misses; C dTLB L1 and L2 misses, iTLB L2 misses; D L1i misses, instruction fills from L2 and from beyond; E uop queue empty, dispatch stalls; F fetch stall, load-store stall, fills from L3. Events are AMD Zen 3 raw codes written from the PPR: B, C and D give plausible magnitudes; the E and F events (0xae, 0xaf, 0x87, 0x25) are unvalidated and are quoted only as indications. L3 misses are not available per process on this CPU (L3 is an uncore PMU); the DRAM fills event stands in for them. Page faults come from the software event in the same group.
* **Whole-solve counters (T1, event rates).** `hwc_total` (feature `hwc_lite`, no radius_split): per position one discarded warm-up solve, then 1 to 21 timed solves (1 above 1.5 s, 3 above 100 ms, 7 above 10 ms, 21 below), counters read only around each solve. Order mplcp, winner, winner, mplcp so that heap state and position average out. 6 sets times 46 problems = 276 tasks (array 46064181), each one 1-CPU task; ratios are medians over the six sets. The time ratio of this run agrees with the pair ratio of T0 to within 5% on 37 of 46 problems (pop_086 1.089 against 1.195; pop_081 takes 0.07 ms and pop_004 had one outlier set).
* **Per-phase counters (T6 and the phase tables).** `hwc_pair` (feature `hwc` = `hwc_lite` + `radius_split`): a counter snapshot (one `read(2)`, about 230 instructions and 230 cycles per phase pair, measured by calibration and subtracted) at every `bprof` phase boundary of the builds, for both solvers. The instrumented build inflates mplcp's cycles by 1.04 to 1.35 (the radius_split laps in the search, and indirect cache effects of the reads, which calibration does not remove) and the winner's by 1.00 to 1.04. So per-phase shares use the clean total cycles as the denominator, and the phase table is reliable for problems of 100 ms and more; on the 1 to 8 ms problems (pop_073, pop_054, pop_010) the phase cycle shares carry up to 30% error and "rest of solve" even goes negative. The decomposition into groups uses instructions (exact to the calibration) rather than cycles for that reason.
* **Counts of section 2.** Algorithm counters of `hwc_total2` (feature `hwc_lite`; plain load and store, serial): LP calls and their rows and columns, pivots of `lp_rev` and `lp_core`, box-chain simplex steps, optimise calls, state starts, LU factorisations (`fill_w`), chain calls; set A, 46 tasks (array 46064616). `lp_census` pivot counters (`LpPivots`) are declared but never bumped, so pivots come from the new counters. The LP entry-point split of the new counters is not reliable (three of four entry slots read zero, all LPs land in one slot), so only totals are used.
* **Memory (section 3).** Counting allocator (`hwc::Counting` around mimalloc, in `hwc_pair` and `hwc_total`), struct sizes (`hwc_pair ... sizes`, 46 tasks, array 46064248), cachegrind on 3 problems times 2 solvers (array 46064247; `--cache-sim=yes --branch-sim=yes`, I1 and D1 32 KB 8-way, LL set to 512 KB 8-way to stand for L2; glibc malloc, `flame_solve`, cold single solve).

## 1. Fresh baseline (phase 0)

A/A median 1.000, range 0.937 (masses4_N4, load 96) to 1.019 (pop_097, load 98). The ratio is the median of 3 alternations. On the core set the ratios are 1.241 (pop_021), 1.095 (pop_073), 1.057 (pop_054), 1.150 (pop_010), 1.195 (pop_086), 1.011 (pop_017), 0.957 (rand_t8_x5_m20_s1), 1.008 (rand_t10_x5_m20_s1), 1.024 (masses4_N3), 0.951 (masses4_N4), 1.073 (masses5_N3); the task is on the same node for most problems, as the table shows, but the three alternations of one problem often share one node, so a node effect is not averaged out.

**Lemke probe.** `lex_lemke` is the probe of the Case-2 facet walk. The sends to the probe (`walk_stats` slots 12 and 18) are 0 on all 46 problems, against 1,428 (masses5_N3) and 4,017 (masses4_N4) at the flame of `mplcp_flame_2.md`: lemke-regress brought the probe back to zero. The refused Lemke bases (slot 3) are 7 (masses4_N3), 47 (masses4_N4) and 37 (masses5_N3), 0 elsewhere; facets with a vanishing-row gap (slot 13) are the usual count (0 to 29,227, largest on masses4_N4). Walk fallbacks (`resolve_fallbacks`) are 0 everywhere.

| problem | winner | regions | mplcp ms | winner ms | ratio (median of 3) | A/A | nodes | load at start | Lemke probes (walk_stats 12 + 18) | refused Lemke bases (slot 3) | facets with a vanishing-row gap (slot 13) |
|:--|:--|--:|--:|--:|--:|--:|:--|--:|--:|--:|--:|
| pop_021 | combinatorial_graph | 679 | 83.80 | 67.14 | 1.241 | 1.000 | a019,a021 | 91 | 0 | 0 | 21 |
| pop_073 | combinatorial_graph | 23 | 1.93 | 1.77 | 1.095 | 1.000 | a023,a025,a029 | 51 | 0 | 0 | 0 |
| pop_054 | combinatorial_graph | 20 | 1.39 | 1.31 | 1.057 | 1.000 | a023 | 51 | 0 | 0 | 0 |
| pop_010 | parametric_daqp | 36 | 5.84 | 5.07 | 1.150 | 1.001 | a031 | 75 | 0 | 0 | 0 |
| pop_086 | combinatorial | 3625 | 792.61 | 645.23 | 1.195 | 0.985 | a030 | 74 | 0 | 0 | 0 |
| pop_017 | parametric_daqp | 4142 | 433.07 | 428.86 | 1.011 | 1.000 | a019 | 17 | 0 | 0 | 99 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 8737 | 1271.01 | 1328.21 | 0.957 | 0.998 | a020,a032 | 40 | 0 | 0 | 45 |
| rand_t10_x5_m20_s1 | combinatorial_graph | 14849 | 3251.06 | 3220.48 | 1.008 | 1.015 | a020 | 91 | 0 | 0 | 191 |
| masses4_N3 | combinatorial | 2954 | 1652.01 | 1599.26 | 1.024 | 0.990 | a030 | 75 | 0 | 7 | 4448 |
| masses4_N4 | combinatorial | 16342 | 15844.15 | 16812.39 | 0.951 | 0.937 | a037,a039 | 96 | 0 | 47 | 29227 |
| masses5_N3 | combinatorial | 5273 | 6544.42 | 6099.97 | 1.073 | 0.994 | a007,a008,a013 | 92 | 0 | 37 | 11423 |
| pop_081 | parametric_daqp | 4 | 0.07 | 0.06 | 1.151 | 1.001 | a019 | 17 | 0 | 0 | 0 |
| masses4_N2 | combinatorial | 327 | 92.67 | 85.24 | 1.087 | 1.005 | a030 | 75 | 0 | 0 | 358 |
| pop_097 | parametric_daqp | 20574 | 6405.19 | 6051.36 | 1.081 | 1.019 | a037 | 98 | 0 | 0 | 662 |
| rand_t8_x6_m18_s0 | combinatorial_graph | 9378 | 1425.14 | 1377.87 | 1.048 | 0.953 | a020 | 91 | 0 | 0 | 5 |
| pop_090 | combinatorial_graph | 438 | 76.89 | 73.48 | 1.044 | 1.002 | a032 | 40 | 0 | 0 | 0 |
| pop_098 | combinatorial_graph | 269 | 42.28 | 40.98 | 1.032 | 1.000 | a032 | 40 | 0 | 0 | 0 |
| pop_065 | combinatorial | 1089 | 137.13 | 133.70 | 1.026 | 1.003 | a023 | 51 | 0 | 0 | 3 |
| masses3_N2 | graph | 169 | 18.05 | 17.73 | 1.018 | 1.012 | a004,a017,a019 | 66 | 0 | 0 | 27 |
| pop_016 | combinatorial_graph | 384 | 59.34 | 58.67 | 1.012 | 0.997 | a031,a032 | 39 | 0 | 0 | 19 |
| pop_027 | combinatorial | 1472 | 282.42 | 279.12 | 1.009 | 1.002 | a032 | 40 | 0 | 0 | 0 |
| pop_069 | combinatorial_graph | 26 | 3.41 | 3.39 | 1.007 | 1.005 | a032 | 40 | 0 | 0 | 0 |
| pop_007 | parametric_daqp | 12235 | 3061.49 | 3064.34 | 1.004 | 0.994 | a031 | 75 | 0 | 0 | 2358 |
| pop_080 | graph | 273 | 21.65 | 21.90 | 0.989 | 1.000 | a029,a030 | 23 | 0 | 0 | 0 |
| pop_037 | parametric_daqp | 18615 | 2335.11 | 2409.96 | 0.972 | 1.003 | a021,a022,a023 | 57 | 0 | 0 | 34 |
| pop_053 | graph | 2441 | 200.74 | 212.60 | 0.945 | 1.002 | a019 | 17 | 0 | 0 | 0 |
| pop_056 | parametric_daqp | 107 | 6.53 | 6.91 | 0.945 | 1.002 | a023 | 51 | 0 | 0 | 0 |
| pop_085 | parametric_daqp | 121 | 8.03 | 8.57 | 0.938 | 1.000 | a030 | 74 | 0 | 0 | 2 |
| rand_t6_x5_m20_s0 | graph | 1774 | 140.83 | 150.25 | 0.937 | 0.999 | a019 | 17 | 0 | 0 | 0 |
| rand_t8_x6_m24_s0 | combinatorial_graph | 32476 | 5467.36 | 5858.36 | 0.933 | 0.995 | a039 | 77 | 0 | 0 | 79 |
| pop_025 | parametric_daqp | 5441 | 645.73 | 692.69 | 0.932 | 0.999 | a019 | 17 | 0 | 0 | 17 |
| pop_049 | graph | 9341 | 1169.98 | 1253.58 | 0.932 | 0.999 | a019 | 17 | 0 | 0 | 8 |
| masses3_N3 | graph | 955 | 158.56 | 171.41 | 0.923 | 0.996 | a019 | 17 | 0 | 0 | 235 |
| rand_t6_x5_m20_s1 | combinatorial_graph | 5063 | 449.40 | 490.36 | 0.916 | 0.997 | a019 | 17 | 0 | 0 | 13 |
| rand_t10_x6_m24_s0 | parametric_daqp | 71221 | 18127.21 | 20195.24 | 0.911 | 0.984 | a008,a013 | 96 | 0 | 0 | 742 |
| masses5_N2 | combinatorial | 373 | 189.47 | 189.20 | 0.904 | 1.009 | a020 | 91 | 0 | 0 | 491 |
| pop_004 | parametric_daqp | 247 | 19.86 | 22.20 | 0.895 | 1.002 | a019 | 17 | 0 | 0 | 0 |
| pop_068 | parametric_daqp | 86 | 5.42 | 6.13 | 0.884 | 1.001 | a023 | 51 | 0 | 0 | 0 |
| pop_005 | graph | 10289 | 1956.07 | 2217.77 | 0.884 | 0.978 | a020 | 91 | 0 | 0 | 1214 |
| pop_076 | combinatorial | 15008 | 2117.56 | 2428.41 | 0.875 | 1.005 | a033,a036 | 39 | 0 | 0 | 25 |
| masses3_N4 | graph | 3643 | 890.34 | 1068.67 | 0.835 | 1.000 | a019 | 17 | 0 | 0 | 1729 |
| rand_t10_x5_m20_s0 | parametric_daqp | 6124 | 1152.39 | 1398.01 | 0.824 | 0.999 | a020 | 91 | 0 | 0 | 0 |
| pop_030 | graph | 286 | 17.53 | 21.82 | 0.803 | 1.006 | a020 | 91 | 0 | 0 | 0 |
| rand_t8_x5_m15_s0 | parametric_daqp | 1035 | 85.73 | 111.93 | 0.766 | 0.999 | a029 | 24 | 0 | 0 | 0 |
| rand_t10_x5_m15_s0 | parametric_daqp | 1859 | 260.56 | 356.94 | 0.727 | 0.999 | a036 | 42 | 0 | 0 | 0 |
| pop_018 | parametric_daqp | 20800 | 2070.42 | 3065.51 | 0.675 | 0.995 | a020 | 91 | 0 | 0 | 169 |

## 2. Hardware counters, whole solve (phase 1)

### Time, cycles, instructions and CPI

| problem | time ratio (ABBA, 6 sets) | cycles ratio | instructions ratio | CPI ratio | IPC mplcp | IPC winner |
|:--|--:|--:|--:|--:|--:|--:|
| pop_021 | 1.261 | 1.257 | 1.285 | 0.978 | 2.60 | 2.54 |
| pop_073 | 1.117 | 1.113 | 1.233 | 0.903 | 2.50 | 2.25 |
| pop_054 | 1.121 | 1.119 | 1.193 | 0.938 | 2.37 | 2.22 |
| pop_010 | 1.160 | 1.157 | 1.211 | 0.955 | 2.67 | 2.55 |
| pop_086 | 1.089 | 1.081 | 1.076 | 1.004 | 2.84 | 2.85 |
| pop_017 | 1.044 | 1.037 | 0.998 | 1.039 | 2.50 | 2.60 |
| rand_t8_x5_m20_s1 | 0.985 | 0.980 | 0.998 | 0.982 | 2.44 | 2.39 |
| rand_t10_x5_m20_s1 | 1.027 | 1.023 | 0.998 | 1.025 | 2.52 | 2.58 |
| masses4_N3 | 1.079 | 1.075 | 1.050 | 1.024 | 2.91 | 2.98 |
| masses4_N4 | 0.962 | 0.957 | 0.948 | 1.009 | 3.12 | 3.15 |
| masses5_N3 | 1.082 | 1.077 | 1.055 | 1.021 | 2.92 | 2.98 |
| pop_081 | 1.260 | 1.216 | 1.174 | 1.036 | 2.85 | 2.96 |
| masses4_N2 | 1.003 | 1.003 | 0.976 | 1.027 | 2.63 | 2.70 |
| pop_097 | 1.073 | 1.060 | 0.997 | 1.063 | 2.87 | 3.05 |
| rand_t8_x6_m18_s0 | 0.971 | 0.967 | 0.962 | 1.005 | 2.32 | 2.34 |
| pop_090 | 1.076 | 1.075 | 1.090 | 0.987 | 2.40 | 2.37 |
| pop_098 | 1.041 | 1.039 | 1.023 | 1.016 | 2.53 | 2.57 |
| pop_065 | 1.036 | 1.035 | 1.044 | 0.991 | 2.76 | 2.74 |
| masses3_N2 | 1.037 | 1.040 | 1.055 | 0.986 | 2.60 | 2.56 |
| pop_016 | 1.015 | 1.013 | 1.026 | 0.988 | 2.48 | 2.45 |
| pop_027 | 1.012 | 1.010 | 0.964 | 1.048 | 2.59 | 2.72 |
| pop_069 | 1.027 | 1.023 | 1.068 | 0.958 | 2.39 | 2.29 |
| pop_007 | 1.002 | 0.991 | 0.902 | 1.099 | 2.62 | 2.88 |
| pop_080 | 1.006 | 1.004 | 1.030 | 0.975 | 2.58 | 2.52 |
| pop_037 | 0.982 | 0.972 | 0.945 | 1.029 | 2.68 | 2.75 |
| pop_053 | 0.964 | 0.959 | 0.971 | 0.988 | 2.44 | 2.41 |
| pop_056 | 0.946 | 0.944 | 0.906 | 1.041 | 2.43 | 2.53 |
| pop_085 | 0.948 | 0.946 | 0.911 | 1.039 | 2.51 | 2.61 |
| rand_t6_x5_m20_s0 | 0.982 | 0.982 | 0.976 | 1.006 | 2.44 | 2.46 |
| rand_t8_x6_m24_s0 | 0.962 | 0.957 | 0.957 | 1.000 | 2.54 | 2.54 |
| pop_025 | 0.949 | 0.946 | 0.887 | 1.066 | 2.67 | 2.85 |
| pop_049 | 0.962 | 0.943 | 0.918 | 1.027 | 2.66 | 2.74 |
| masses3_N3 | 0.948 | 0.936 | 0.928 | 1.009 | 2.70 | 2.72 |
| rand_t6_x5_m20_s1 | 0.935 | 0.920 | 0.935 | 0.984 | 2.51 | 2.47 |
| rand_t10_x6_m24_s0 | 0.937 | 0.919 | 0.865 | 1.062 | 2.46 | 2.61 |
| masses5_N2 | 0.924 | 0.923 | 0.879 | 1.050 | 2.59 | 2.72 |
| pop_004 | 1.083 | 0.901 | 0.866 | 1.041 | 2.52 | 2.62 |
| pop_068 | 0.907 | 0.904 | 0.860 | 1.052 | 2.36 | 2.49 |
| pop_005 | 0.847 | 0.849 | 0.805 | 1.055 | 2.93 | 3.09 |
| pop_076 | 0.871 | 0.871 | 0.845 | 1.031 | 2.44 | 2.52 |
| masses3_N4 | 0.851 | 0.830 | 0.801 | 1.036 | 2.79 | 2.89 |
| rand_t10_x5_m20_s0 | 0.855 | 0.857 | 0.770 | 1.112 | 2.29 | 2.55 |
| pop_030 | 0.810 | 0.807 | 0.826 | 0.977 | 2.59 | 2.53 |
| rand_t8_x5_m15_s0 | 0.710 | 0.773 | 0.744 | 1.039 | 2.32 | 2.41 |
| rand_t10_x5_m15_s0 | 0.618 | 0.730 | 0.702 | 1.040 | 2.39 | 2.49 |
| pop_018 | 0.673 | 0.673 | 0.607 | 1.109 | 2.64 | 2.92 |

Reading: cycles ratio = time ratio, so user-mode cycles carry the whole gap and kernel time (page faults, 0 to 80,000 minor faults per solve, about 0.5 microseconds each) is under 0.5%. Instruction ratio against CPI ratio decides each problem: the five worst losers are instruction losses, the three "near ties" pop_017, rand_t8_x5_m20_s1 and rand_t10_x5_m20_s1 have equal instructions and a CPI within -2% to +4%, which is inside the noise of one task (A/A single problems 0.93 to 1.03), and the three masses problems have both (instructions +5.0%, +5.5%, CPI +2.4%, +2.1% on masses4_N3 and masses5_N3).

### Event rates per 1000 instructions, mplcp against the winner (median ratio over the 11 core problems, then over the 21 problems where the T0 ratio is 1.0 or more)

| event | what it is | mplcp / winner, core | mplcp / winner, the 21 problems at ratio 1.0 or more | mplcp per 1000 instr (core median) | winner per 1000 instr |
|:--|:--|--:|--:|--:|--:|
| branches | retired branches | 1.23 | 1.24 | 173 | 132 |
| br_miss | branch mispredicts | 0.88 | 0.90 | 4.4 | 4.9 |
| stall_fe | generic frontend stall | 0.80 | 0.87 | 1.1 | 1.3 |
| l1d_fill | L1d demand fills | 1.69 | 1.67 | 2.9 | 1.7 |
| l2_miss | L2 misses (instruction and data) | 3.08 | 3.00 | 1.13 | 0.36 |
| dram_fill | data fills from DRAM | 3.89 | 3.89 | 0.073 | 0.012 |
| dtlb_l1m, dtlb_l2m | data TLB misses (L1, L2) | 1.63, 2.08 | 1.85, 2.49 | 0.070, 0.004 | 0.045, 0.001 |
| itlb_l2m | instruction TLB L2 miss | 1.9 | 1.9 | 0.000 | 0.000 |
| ic_fill_l2, ic_fill_sys | instruction fills from L2, from beyond L2 | 1.22, 3.71 | 1.34, 4.60 | 2.9, 0.38 | 2.0, 0.10 |
| uopq_empty | uop queue empty (frontend starved) | 0.99 | 1.06 | 28 | 30 |
| disp_st1, disp_st2 | dispatch stalls (unvalidated) | 0.77, 1.80 | 0.77, 1.92 | 30, 22 | 45, 12 |
| allocs | allocations | 0.73 | 0.72 | 0.12 | 0.15 |
| cpi | cycles per instruction | 1.004 | 1.005 | | |

Crude cost of the memory events (L2 miss 35 cycles, DRAM fill 200, instruction fill from L2 10 and from beyond 35, dTLB L2 miss 25, branch mispredict 16, taken as an upper bound because the out-of-order core overlaps them): the extra L2 misses cost up to +6% to +8% of the winner's CPI, the extra instruction fills up to +3% to +7%, and the saved mispredicts about -3%. The observed CPI ratio is 1.00, so a part of the memory cost is hidden. These rates are therefore real but second order: on the losing problems the misses add at most a few percent of cycles, against 19% to 28% of extra instructions.

### Per phase (mplcp builds, calibrated; core problems summed, so masses4_N4 dominates the totals)

IPC and rates per 1000 instructions. The winner's phases are in the second block. `shared` is the winner's one redundancy step and, for mplcp, only the shared-builder fallback (3% to 49% of cycles on masses, 0 to 4% elsewhere).

| phase | solver | IPC | br_miss | stall_fe | l1d_fill | l2_miss | dram_fill | dtlb_l1m | ic_fill_l2 | ic_fill_sys | uopq_empty | allocs |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| law (tableau read, `law_tab`) | mplcp | 2.33 | 1.6 | 1.1 | 48.7 | 7.3 | 0.56 | 1.1 | 6.1 | 2.6 | 34 | 0.30 |
| law (active set + KKT, `law_kkt`) | mplcp | 2.88 | 1.8 | 1.3 | 15.4 | 6.4 | 0.10 | 0.8 | 5.7 | 1.7 | 31 | 0.48 |
| law (`law_kkt`) | winner | 2.99 | 1.1 | 0.9 | 15.6 | 1.6 | 0.05 | 1.2 | 9.5 | 0.5 | 24 | 0.58 |
| Chebyshev LP (warm, cold) | mplcp | 3.23 | 2.1 | 1.1 | 0.8 | 0.6 | 0.00 | 0.05 | 0.8 | 0.3 | 12 | 0.02 |
| Chebyshev LP | winner | 3.28 | 1.8 | 1.0 | 0.5 | 0.2 | 0.00 | 0.02 | 0.5 | 0.1 | 9 | 0.01 |
| box chain | mplcp | 2.49 | 5.3 | 1.2 | 1.3 | 0.6 | 0.01 | 0.08 | 1.6 | 0.3 | 27 | 0.07 |
| of which engine fallbacks | mplcp | 2.67 | 4.7 | 1.1 | 1.3 | 0.7 | 0.00 | 0.09 | 3.8 | 0.5 | 26 | 0.05 |
| row tests (after the box) | mplcp | 2.55 | 5.1 | 1.4 | 1.3 | 0.6 | 0.03 | 0.09 | 1.7 | 0.3 | 31 | 0.14 |
| shared redundancy step | mplcp (fallback) | 3.06 | 3.3 | 0.7 | 0.4 | 0.2 | 0.01 | 0.02 | 0.3 | 0.1 | 17 | 0.03 |
| shared redundancy step | winner | 2.93 | 3.7 | 0.9 | 0.4 | 0.1 | 0.00 | 0.01 | 0.5 | 0.0 | 19 | 0.04 |
| facet bookkeeping and guard | mplcp | 3.14 | 3.7 | 0.9 | 5.5 | 2.1 | 0.29 | 0.5 | 4.3 | 0.8 | 30 | 0.44 |
| facet bookkeeping and misc | winner | 2.50 | 4.2 | 1.3 | 14.7 | 4.5 | 0.81 | 1.3 | 10.2 | 1.3 | 50 | 0.66 |

Reading: the box chain and the row tests are the only phases whose IPC (2.5) sits clearly below the LP code and whose mispredict rate is 1.5 times higher (5.1 to 5.3 against 3.3 to 3.7); they are short scalar loops over n = 6 to 10 elements and per-row branches (ratio tests, sign tests). Per 1000 instructions their frontend-starved cycles (uop queue empty) are also higher (27 to 31 against 17 to 19). At the winner's LP IPC of 2.93 these two phases would use 13% fewer cycles. The Chebyshev LPs run at the same IPC and with the same rates in both solvers (3.23 against 3.28): there is no CPI loss in the LP kernel itself.

Share of the clean cycles by phase (phase-run cycles over the clean total of `hwc_total`; the 1 to 8 ms problems are unreliable, see Method):

| problem | solver | clean cycles (M) | law_tab | law_kkt | start_lp | cheb | clip | box | rows | shared | facet | rest of solve (search, tableau, Seen, queue) |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | mplcp | 257.7 | 1.2 | 1.7 | 0.1 | 5.7 | 0.1 | 37.5 | 33.2 | 0.1 | 2.6 | 17.9 |
| pop_021 | combinatorial_graph | 205.0 | 0.0 | 1.2 | 0.0 | 6.6 | 0.0 | 0.0 | 0.0 | 81.9 | 1.1 | 4.7 |
| pop_073 | mplcp | 6.1 | 0.5 | 1.7 | 0.1 | 5.6 | 0.1 | 39.5 | 46.5 | 3.1 | 2.3 | 0.6 |
| pop_073 | combinatorial_graph | 5.5 | 0.0 | 1.1 | 0.0 | 5.4 | 0.0 | 0.0 | 0.0 | 86.0 | 0.8 | 3.6 |
| pop_054 | mplcp | 4.8 | 0.5 | 1.8 | 0.2 | 6.0 | 0.1 | 42.1 | 45.5 | 3.7 | 2.4 | -2.3 |
| pop_054 | combinatorial_graph | 4.3 | 0.0 | 1.1 | 0.0 | 5.7 | 0.0 | 0.0 | 0.0 | 83.4 | 0.9 | 5.1 |
| pop_010 | mplcp | 18.0 | 0.9 | 1.6 | 0.1 | 4.3 | 0.1 | 30.6 | 50.1 | 2.2 | 4.2 | 6.0 |
| pop_010 | parametric_daqp | 15.6 | 0.0 | 1.1 | 1.2 | 5.1 | 0.0 | 0.0 | 0.0 | 89.5 | 1.5 | 1.0 |
| pop_086 | mplcp | 2094.4 | 1.5 | 1.5 | 0.0 | 4.7 | 0.1 | 31.9 | 48.7 | 0.0 | 1.7 | 9.7 |
| pop_086 | combinatorial | 1938.1 | 0.0 | 1.2 | 1.4 | 4.7 | 0.0 | 0.0 | 0.0 | 85.8 | 0.6 | 6.3 |
| pop_017 | mplcp | 1350.8 | 1.2 | 2.4 | 0.1 | 5.9 | 0.1 | 31.9 | 46.3 | 0.0 | 2.2 | 9.9 |
| pop_017 | parametric_daqp | 1302.8 | 0.0 | 1.2 | 1.9 | 5.5 | 0.0 | 0.0 | 0.0 | 73.8 | 0.8 | 15.7 |
| rand_t8_x5_m20_s1 | mplcp | 4025.4 | 1.4 | 1.5 | 0.1 | 5.6 | 0.1 | 35.8 | 31.2 | 0.0 | 1.9 | 22.4 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 4108.0 | 0.0 | 1.0 | 0.0 | 5.5 | 0.0 | 0.0 | 0.0 | 81.7 | 0.6 | 7.4 |
| rand_t10_x5_m20_s1 | mplcp | 10062.7 | 0.9 | 1.3 | 0.0 | 5.5 | 0.1 | 37.1 | 24.3 | 0.0 | 2.2 | 28.5 |
| rand_t10_x5_m20_s1 | combinatorial_graph | 9835.4 | 0.0 | 0.8 | 0.0 | 5.6 | 0.0 | 0.0 | 0.0 | 85.9 | 0.8 | 3.5 |
| masses4_N3 | mplcp | 4586.8 | 0.9 | 1.0 | 0.0 | 8.4 | 0.0 | 11.8 | 13.8 | 46.1 | 0.5 | 17.4 |
| masses4_N3 | combinatorial | 4266.9 | 0.0 | 0.9 | 1.5 | 14.8 | 0.0 | 0.0 | 0.0 | 75.6 | 0.4 | 6.8 |
| masses4_N4 | mplcp | 41842.7 | 1.4 | 1.0 | 0.0 | 9.5 | 0.0 | 0.4 | 0.7 | 64.4 | 0.0 | 22.6 |
| masses4_N4 | combinatorial | 43743.9 | 0.0 | 1.3 | 1.3 | 20.4 | 0.0 | 0.0 | 0.0 | 60.7 | 0.2 | 16.1 |
| masses5_N3 | mplcp | 20011.7 | 0.8 | 0.8 | 0.0 | 8.7 | 0.0 | 7.8 | 11.1 | 49.0 | 0.3 | 21.4 |
| masses5_N3 | combinatorial | 18589.4 | 0.0 | 0.5 | 1.2 | 21.2 | 0.0 | 0.0 | 0.0 | 71.9 | 0.3 | 4.8 |

## 3. Build ledger by counts (phase 2)

### Split of the excess by group

Excess of mplcp over the winner, as a percentage of the winner's whole-solve count. Groups are matched: law (`law_tab` + `law_kkt` against `law_kkt`), start and Chebyshev LPs (start, Chebyshev, clip against start, Chebyshev), redundancy (box chain + row tests + shared fallback against the winner's shared step), facet bookkeeping and guard (against facet and misc), and "search and other" = the clean whole-solve count minus the phase groups (the neighbour search `adjacent`, the per-region overhead, the tableau, the Seen table, the queue). The first column is the cycles gap, the next two its split into instructions and CPI (instruction excess at the winner's CPI is the first part, the rest is CPI); the group columns are instruction excess. pop_081 (4 regions, 0.07 ms) is left out.

| problem | gap, cycles % | of which instructions % | of which CPI % | law | start+Chebyshev | redundancy (box, rows, shared) | facet, guard | search and other | build calls m / w |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | +25.7 | +28.5 | -2.2 | +2.4 | +0.5 | +0.0 | -2.0 | +27.5 | 679 / 679 |
| pop_073 | +11.3 | +23.3 | -9.7 | +1.4 | +0.9 | +7.9 | -1.1 | +14.3 | 23 / 23 |
| pop_054 | +11.9 | +19.3 | -6.2 | +1.3 | +0.7 | +7.8 | -1.9 | +11.4 | 20 / 20 |
| pop_010 | +15.7 | +21.1 | -4.5 | +1.4 | -1.3 | -6.4 | +3.9 | +23.4 | 36 / 36 |
| pop_086 | +8.1 | +7.6 | +0.4 | +1.7 | -1.1 | -5.1 | +1.6 | +10.5 | 3625 / 3625 |
| pop_017 | +3.7 | -0.2 | +3.9 | +2.3 | -1.0 | +2.6 | +0.5 | -4.6 | 4152 / 4106 |
| rand_t8_x5_m20_s1 | -2.0 | -0.2 | -1.8 | +2.0 | -0.1 | -20.6 | -2.3 | +20.8 | 8738 / 8760 |
| rand_t10_x5_m20_s1 | +2.3 | -0.2 | +2.5 | +1.6 | +0.0 | -27.6 | -1.5 | +27.3 | 14858 / 14875 |
| masses4_N3 | +7.5 | +5.0 | +2.4 | +0.9 | -7.5 | -0.7 | +0.3 | +12.0 | 3887 / 2891 |
| masses4_N4 | -4.3 | -5.2 | +0.9 | +0.5 | -13.2 | +1.5 | -0.1 | +6.0 | 24605 / 16078 |
| masses5_N3 | +7.7 | +5.5 | +2.1 | +1.1 | -14.7 | +0.8 | +0.1 | +18.2 | 9261 / 5077 |
| masses4_N2 | +0.3 | -2.4 | +2.7 | +1.1 | -1.1 | -11.1 | +2.2 | +6.5 | 351 / 325 |
| pop_097 | +6.0 | -0.3 | +6.3 | +1.9 | -1.3 | -5.7 | +0.7 | +4.1 | 20581 / 20476 |
| rand_t8_x6_m18_s0 | -3.3 | -3.8 | +0.5 | +2.5 | -0.0 | -17.8 | -2.8 | +14.3 | 9378 / 9379 |
| pop_090 | +7.5 | +9.0 | -1.3 | +1.4 | +0.3 | -8.5 | -0.5 | +16.2 | 438 / 438 |
| pop_098 | +3.9 | +2.3 | +1.6 | +1.6 | +0.2 | -8.8 | +0.0 | +9.3 | 273 / 269 |
| pop_065 | +3.5 | +4.4 | -0.9 | +0.7 | -1.3 | +0.1 | +2.6 | +2.2 | 1103 / 1089 |
| masses3_N2 | +4.0 | +5.5 | -1.4 | +2.3 | +0.9 | -1.2 | -1.0 | +4.5 | 169 / 169 |
| pop_016 | +1.3 | +2.6 | -1.2 | +1.5 | +0.2 | -13.2 | -0.3 | +14.3 | 384 / 384 |
| pop_027 | +1.0 | -3.6 | +4.8 | +0.7 | -1.4 | -9.3 | +2.4 | +4.0 | 1472 / 1472 |
| pop_069 | +2.3 | +6.8 | -4.2 | +1.1 | +0.2 | -7.8 | +0.1 | +13.2 | 26 / 26 |
| pop_007 | -0.9 | -9.8 | +9.9 | +1.2 | -0.8 | -6.4 | +1.0 | -4.9 | 12252 / 11680 |
| pop_080 | +0.4 | +3.0 | -2.5 | +1.4 | +0.5 | +2.2 | -1.8 | +0.8 | 273 / 273 |
| pop_037 | -2.8 | -5.5 | +2.9 | +2.6 | -1.6 | -10.6 | +0.5 | +3.6 | 18616 / 18598 |
| pop_053 | -4.1 | -2.9 | -1.2 | +3.4 | +0.7 | -0.7 | -3.0 | -3.3 | 2442 / 2442 |
| pop_056 | -5.6 | -9.4 | +4.1 | +2.7 | -0.9 | +3.4 | +2.4 | -17.0 | 117 / 107 |
| pop_085 | -5.4 | -8.9 | +3.9 | +1.8 | -1.3 | +2.5 | +1.9 | -13.8 | 121 / 121 |
| rand_t6_x5_m20_s0 | -1.8 | -2.4 | +0.6 | +1.8 | +0.6 | +0.4 | -2.4 | -2.7 | 1774 / 1774 |
| rand_t8_x6_m24_s0 | -4.3 | -4.3 | +0.0 | +2.2 | -0.1 | -17.5 | -2.3 | +13.3 | 32480 / 32518 |
| pop_025 | -5.4 | -11.3 | +6.6 | +2.9 | -1.2 | -1.5 | +0.5 | -12.0 | 5444 / 5434 |
| pop_049 | -5.7 | -8.2 | +2.7 | +2.0 | +0.5 | -1.1 | -2.3 | -7.3 | 9341 / 9340 |
| masses3_N3 | -6.4 | -7.2 | +0.9 | +2.2 | -0.8 | -9.0 | -1.5 | +1.9 | 1015 / 1011 |
| rand_t6_x5_m20_s1 | -8.0 | -6.5 | -1.6 | +3.0 | +0.3 | -2.6 | -3.5 | -3.7 | 5067 / 5070 |
| rand_t10_x6_m24_s0 | -8.1 | -13.5 | +6.2 | +1.7 | -2.0 | -23.8 | +0.8 | +9.7 | 71235 / 70298 |
| masses5_N2 | -7.7 | -12.1 | +5.0 | +0.7 | -3.1 | -20.2 | +1.9 | +8.6 | 449 / 369 |
| pop_004 | -9.9 | -13.4 | +4.1 | +3.0 | -0.8 | -1.9 | +2.2 | -15.9 | 344 / 247 |
| pop_068 | -9.6 | -14.0 | +5.2 | +1.7 | -1.5 | -4.7 | +2.2 | -11.8 | 86 / 86 |
| pop_005 | -15.1 | -19.5 | +5.5 | +1.3 | +0.4 | -5.1 | -2.2 | -14.0 | 10289 / 10287 |
| pop_076 | -12.9 | -15.5 | +3.1 | +1.1 | -1.4 | -15.1 | +1.7 | -1.9 | 15028 / 15007 |
| masses3_N4 | -17.0 | -19.9 | +3.6 | +2.2 | -3.3 | -11.9 | -1.5 | -5.3 | 4035 / 4031 |
| rand_t10_x5_m20_s0 | -14.3 | -23.0 | +11.2 | +1.9 | -1.7 | -33.2 | +1.7 | +8.3 | 6124 / 6124 |
| pop_030 | -19.3 | -17.4 | -2.3 | +2.2 | +1.5 | -6.1 | -3.4 | -11.6 | 286 / 286 |
| rand_t8_x5_m15_s0 | -22.7 | -25.6 | +3.9 | +1.0 | -1.3 | -19.7 | +2.2 | -7.8 | 1035 / 1035 |
| rand_t10_x5_m15_s0 | -27.0 | -29.8 | +4.0 | +1.5 | -1.1 | -38.0 | +2.0 | +5.8 | 1859 / 1859 |
| pop_018 | -32.7 | -39.3 | +10.9 | +1.6 | -1.0 | -3.5 | +0.3 | -36.8 | 20801 / 20729 |


Reading the table: on the three 7-parameter losers "search and other" carries +27.5, +14.3 and +11.4 points of instructions, the redundancy step +0.0, +7.9 and +7.8; the builds as a whole are about the winner's (law +1 to +2 points, facets -2 to -1). The masses rows show negative Chebyshev groups (-7.5, -13.2, -14.7 points) because mplcp makes fewer and cheaper Chebyshev LPs than the winner (8% to 9.5% of its cycles against 15% to 21%), compensated by the search (+12 to +18 points) and by the extra build calls.

### Where the non-build time goes (ledger, one instrumented cold solve; clock laps)

| problem | instrumented solve ms | builds (all phases) % | adjacent (neighbour search) % | per-region overhead outside adjacent % | tableau (rebuild + update) % | rest % | adjacent us per region | overhead us per region |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | 101.8 | 69.8 | 25.9 | 3.7 | 0.1 | 0.6 | 38.8 | 5.5 |
| pop_073 | 3.2 | 67.5 | 19.4 | 3.5 | 1.7 | 8.0 | 27.2 | 5.0 |
| pop_054 | 2.6 | 63.1 | 22.2 | 3.8 | 2.2 | 8.7 | 28.5 | 4.8 |
| pop_010 | 8.5 | 66.1 | 21.2 | 5.2 | 0.8 | 6.8 | 50.2 | 12.4 |
| pop_086 | 803.8 | 78.5 | 18.6 | 2.5 | 0.1 | 0.2 | 41.2 | 5.6 |
| pop_017 | 528.4 | 76.9 | 18.3 | 3.7 | 0.7 | 0.4 | 23.4 | 4.7 |
| rand_t8_x5_m20_s1 | 1470.6 | 70.9 | 26.2 | 2.6 | 0.1 | 0.2 | 44.1 | 4.3 |
| rand_t10_x5_m20_s1 | 3565.9 | 70.8 | 26.4 | 2.5 | 0.1 | 0.3 | 63.4 | 6.0 |
| masses4_N3 | 1624.3 | 78.3 | 12.5 | 1.7 | 0.3 | 7.2 | 68.6 | 9.5 |
| masses4_N4 | 13804.5 | 75.9 | 10.4 | 1.4 | 0.1 | 12.2 | 87.5 | 11.9 |
| masses5_N3 | 6546.5 | 78.9 | 10.5 | 1.9 | 0.0 | 8.7 | 130.7 | 23.0 |

(Instrumented solve ms are about 20% above the clean solve because of the laps. The builds share is 63% to 79% and `adjacent` 18% to 26% on the pop and rand problems, 10% to 12.5% on masses: the neighbour search is the place of the instruction excess, and it costs most per region on rand_t10_x5_m20_s1 (63 microseconds) and the masses problems (69 to 131 microseconds).)

### Calls, sizes, pivots

Per region, mplcp (m) against the winner (w). `LPs/reg` are the engine LPs (`lp_solve`, `lp_feasible*`); the box chain objectives are not LPs but rank-one simplex steps (chain steps per region, with factorisations `fill_w` and chain calls per region). `rows per LP` and `n vars` are the average LP dimensions. Row tests per region: rows entering the redundancy step and rows kept (the row LPs themselves are among the LPs/reg).

| problem | regions | facets/reg | LPs/reg m / w | rows per LP m / w | n vars | pivots/LP m / w | LP pivots/reg m / w | chain steps/reg | chain LU/reg | chain calls/reg | row tests/reg (rows in -> kept) | allocs/solve m / w (per region) | minor faults m / w |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | 679 | 20.1 | 5.5 / 8.8 | 32.7 / 29.0 | 7 | 23.1 / 31.3 | 128 / 277 | 60.6 | 1.66 | 1.00 | 33.0 -> 20.1 | 96025 / 110349 (141 / 163) | 45 / 12 |
| pop_073 | 23 | 17.7 | 5.7 / 7.8 | 22.9 / 20.0 | 7 | 12.5 / 29.2 | 72 / 227 | 58.3 | 1.61 | 0.96 | 23.0 -> 17.7 | 2621 / 3581 (114 / 156) | 0 / 0 |
| pop_054 | 20 | 16.4 | 4.3 / 6.4 | 21.0 / 17.6 | 7 | 13.5 / 32.0 | 58 / 204 | 51.5 | 1.45 | 0.95 | 21.0 -> 16.4 | 2206 / 3057 (110 / 153) | 0 / 0 |
| pop_010 | 36 | 37.1 | 16.0 / 16.8 | 44.6 / 44.8 | 8 | 9.0 / 18.6 | 143 / 311 | 47.4 | 1.39 | 0.97 | 48.0 -> 37.1 | 5351 / 6103 (149 / 170) | 0 / 0 |
| pop_086 | 3625 | 19.2 | 19.1 / 22.4 | 43.1 / 40.6 | 7 | 12.1 / 20.6 | 232 / 461 | 68.3 | 1.76 | 1.00 | 44.0 -> 19.2 | 565575 / 791898 (156 / 218) | 2131 / 1307 |
| pop_017 | 4142 | 14.2 | 10.2 / 11.2 | 32.5 / 32.7 | 6 | 12.2 / 23.1 | 124 / 259 | 47.4 | 1.68 | 1.00 | 35.0 -> 14.2 | 565958 / 568477 (137 / 137) | 1011 / 350 |
| rand_t8_x5_m20_s1 | 8737 | 17.3 | 5.8 / 10.6 | 34.8 / 31.4 | 8 | 21.5 / 39.0 | 124 / 415 | 76.1 | 2.07 | 1.00 | 35.0 -> 17.3 | 1137030 / 1566850 (130 / 179) | 6786 / 3242 |
| rand_t10_x5_m20_s1 | 14849 | 24.7 | 7.2 / 6.7 | 39.7 / 36.5 | 10 | 26.9 / 78.5 | 193 / 530 | 78.8 | 2.04 | 1.00 | 40.0 -> 24.7 | 3045695 / 2644417 (205 / 178) | 11394 / 8845 |
| masses4_N3 | 2954 | 25.4 | 24.2 / 29.2 | 64.1 / 60.6 | 8 | 41.4 / 39.6 | 1001 / 1156 | 34.4 | 2.45 | 0.38 | 25.5 -> 10.6 | 784613 / 866219 (266 / 293) | 5805 / 2215 |
| masses4_N4 | 16342 | 23.3 | 36.5 / 48.3 | 81.2 / 73.9 | 8 | 45.3 / 39.0 | 1650 / 1886 | 1.9 | 0.12 | 0.02 | 1.6 -> 0.6 | 5950092 / 8280589 (364 / 507) | 79468 / 50626 |
| masses5_N3 | 5273 | 38.7 | 32.7 / 33.7 | 81.1 / 77.9 | 10 | 63.9 / 70.8 | 2091 / 2386 | 32.0 | 2.11 | 0.32 | 26.4 -> 13.5 | 2474084 / 1795701 (469 / 341) | 22029 / 10654 |
| pop_081 | 4 | 13.5 | 0.2 / 1.2 | 14.0 / 14.6 | 6 | 124.0 / 37.2 | 31 / 46 | 6.8 | 0.75 | 0.75 | 14.5 -> 13.5 | 479 / 500 (120 / 125) | 0 / 0 |
| masses4_N2 | 327 | 28.6 | 11.7 / 13.7 | 47.1 / 44.9 | 8 | 27.0 / 46.1 | 317 / 633 | 79.7 | 5.06 | 1.00 | 50.1 -> 28.6 | 49573 / 67368 (152 / 206) | 4 / 9 |
| pop_097 | 20574 | 19.6 | 23.1 / 24.1 | 56.4 / 56.4 | 7 | 12.7 / 21.7 | 295 / 524 | 67.0 | 1.88 | 1.00 | 57.0 -> 19.6 | 3507902 / 3572064 (171 / 174) | 40476 / 17842 |
| rand_t8_x6_m18_s0 | 9378 | 17.7 | 4.5 / 8.8 | 31.1 / 28.9 | 8 | 22.4 / 39.6 | 100 / 349 | 62.8 | 1.78 | 1.00 | 33.0 -> 17.7 | 1164648 / 1639943 (124 / 175) | 4262 / 3149 |
| pop_090 | 438 | 23.4 | 12.8 / 15.6 | 37.0 / 33.9 | 8 | 12.4 / 27.8 | 159 / 433 | 93.5 | 2.22 | 1.00 | 37.0 -> 23.4 | 56079 / 85046 (128 / 194) | 4 / 39 |
| pop_098 | 269 | 26.7 | 12.6 / 15.6 | 41.5 / 39.0 | 8 | 12.4 / 23.5 | 156 / 366 | 63.0 | 1.74 | 1.00 | 44.0 -> 26.7 | 35604 / 53364 (132 / 198) | 14 / 12 |
| pop_065 | 1089 | 20.0 | 12.0 / 14.9 | 38.2 / 36.7 | 7 | 10.7 / 20.4 | 128 / 303 | 49.5 | 1.35 | 1.00 | 44.0 -> 20.0 | 133673 / 197702 (123 / 182) | 60 / 118 |
| masses3_N2 | 169 | 18.1 | 10.0 / 12.6 | 34.5 / 32.7 | 6 | 14.2 / 24.6 | 142 / 311 | 42.9 | 2.46 | 0.99 | 38.1 -> 18.1 | 21662 / 34575 (128 / 205) | 0 / 0 |
| pop_016 | 384 | 26.1 | 9.7 / 11.7 | 37.9 / 35.5 | 8 | 14.7 / 33.6 | 142 / 394 | 79.7 | 2.00 | 1.00 | 39.0 -> 26.1 | 47409 / 67578 (123 / 176) | 18 / 0 |
| pop_027 | 1472 | 25.7 | 14.6 / 17.3 | 49.3 / 47.0 | 8 | 12.7 / 26.1 | 185 / 452 | 92.4 | 2.08 | 1.00 | 50.0 -> 25.7 | 189287 / 272500 (129 / 185) | 468 / 305 |
| pop_069 | 26 | 23.7 | 6.2 / 8.2 | 32.6 / 29.6 | 8 | 16.8 / 42.1 | 105 / 346 | 94.0 | 2.15 | 0.96 | 33.0 -> 23.7 | 3141 / 4393 (121 / 169) | 0 / 0 |
| pop_007 | 12235 | 21.5 | 17.9 / 18.7 | 52.1 / 52.2 | 8 | 13.6 / 27.5 | 244 / 516 | 86.6 | 2.26 | 1.00 | 55.0 -> 21.5 | 2193615 / 2013638 (179 / 165) | 24581 / 7988 |
| pop_080 | 273 | 17.2 | 6.8 / 9.8 | 29.6 / 28.4 | 7 | 9.6 / 20.1 | 66 / 197 | 33.7 | 1.12 | 1.00 | 35.5 -> 17.2 | 30477 / 51511 (112 / 189) | 5 / 0 |
| pop_037 | 18615 | 15.9 | 8.9 / 9.8 | 36.5 / 36.5 | 7 | 14.6 / 33.4 | 129 / 329 | 50.2 | 1.46 | 1.00 | 37.0 -> 15.9 | 2454948 / 2714881 (132 / 146) | 10968 / 8684 |
| pop_053 | 2441 | 13.6 | 6.9 / 10.4 | 30.6 / 29.8 | 6 | 12.1 / 20.6 | 83 / 215 | 33.8 | 1.07 | 1.00 | 41.9 -> 13.6 | 299788 / 438494 (123 / 180) | 165 / 78 |
| pop_056 | 107 | 17.4 | 2.4 / 3.6 | 24.1 / 25.9 | 7 | 21.1 / 44.1 | 50 / 159 | 37.9 | 1.04 | 0.99 | 30.0 -> 17.4 | 11650 / 14141 (109 / 132) | 0 / 0 |
| pop_085 | 121 | 16.3 | 4.6 / 5.9 | 26.4 / 27.1 | 7 | 13.4 / 28.4 | 61 / 166 | 29.6 | 1.03 | 0.99 | 29.9 -> 16.3 | 13359 / 16308 (110 / 135) | 0 / 0 |
| rand_t6_x5_m20_s0 | 1774 | 15.0 | 8.3 / 11.1 | 31.1 / 29.7 | 6 | 10.5 / 22.8 | 87 / 253 | 50.1 | 1.45 | 1.00 | 36.0 -> 15.0 | 190372 / 303578 (107 / 171) | 65 / 63 |
| rand_t8_x6_m24_s0 | 32476 | 17.9 | 8.7 / 16.3 | 37.2 / 33.7 | 8 | 18.4 / 28.5 | 159 / 465 | 69.1 | 1.92 | 1.00 | 39.0 -> 17.9 | 4514038 / 7034736 (139 / 217) | 26380 / 28838 |
| pop_025 | 5441 | 14.3 | 15.7 / 16.7 | 42.2 / 42.3 | 6 | 10.6 / 18.0 | 167 / 300 | 39.9 | 1.24 | 1.00 | 43.0 -> 14.3 | 774419 / 813512 (142 / 150) | 975 / 742 |
| pop_049 | 9341 | 14.1 | 15.2 / 19.3 | 44.5 / 42.0 | 6 | 9.8 / 16.2 | 148 / 312 | 41.2 | 1.20 | 1.00 | 49.8 -> 14.1 | 1269248 / 1920738 (136 / 206) | 3001 / 3597 |
| masses3_N3 | 955 | 16.2 | 18.4 / 24.6 | 47.2 / 44.5 | 6 | 13.9 / 19.7 | 256 / 485 | 40.9 | 3.08 | 1.00 | 51.3 -> 16.2 | 155612 / 235293 (163 / 246) | 136 / 16 |
| rand_t6_x5_m20_s1 | 5063 | 13.3 | 8.2 / 15.8 | 30.7 / 27.7 | 6 | 14.1 / 18.4 | 115 / 291 | 42.7 | 1.29 | 1.00 | 32.0 -> 13.3 | 644299 / 945386 (127 / 187) | 1365 / 440 |
| rand_t10_x6_m24_s0 | 71221 | 24.1 | 8.4 / 7.4 | 42.9 / 43.4 | 10 | 26.1 / 84.0 | 219 / 621 | 96.1 | 2.84 | 1.00 | 47.0 -> 24.1 | 15493773 / 11874873 (218 / 167) | 128530 / 81455 |
| masses5_N2 | 373 | 42.7 | 26.6 / 14.9 | 60.1 / 57.8 | 10 | 22.2 / 73.1 | 590 / 1093 | 66.3 | 3.92 | 1.00 | 62.1 -> 42.7 | 101543 / 89014 (272 / 239) | 131 / 60 |
| pop_004 | 247 | 19.8 | 4.7 / 6.3 | 29.2 / 29.8 | 7 | 18.2 / 34.8 | 85 / 219 | 41.9 | 1.07 | 1.00 | 32.0 -> 19.8 | 32123 / 36737 (130 / 149) | 34 / 26 |
| pop_068 | 86 | 17.3 | 3.8 / 5.0 | 25.9 / 26.3 | 7 | 17.1 / 39.1 | 64 / 196 | 33.1 | 1.00 | 0.99 | 28.0 -> 17.3 | 9264 / 11366 (108 / 132) | 0 / 0 |
| pop_005 | 10289 | 15.9 | 20.0 / 27.0 | 58.0 / 52.9 | 7 | 9.9 / 16.4 | 197 / 443 | 46.4 | 1.37 | 1.00 | 62.0 -> 15.9 | 1580339 / 2663157 (154 / 259) | 9495 / 3326 |
| pop_076 | 15008 | 17.4 | 10.4 / 15.6 | 37.4 / 34.2 | 8 | 13.4 / 24.7 | 139 / 385 | 48.7 | 1.38 | 1.00 | 41.0 -> 17.4 | 2035427 / 3270698 (136 / 218) | 10500 / 14784 |
| masses3_N4 | 3643 | 15.3 | 27.0 / 38.7 | 60.1 / 56.1 | 6 | 14.3 / 18.0 | 387 / 698 | 40.9 | 3.58 | 1.00 | 64.6 -> 15.3 | 734058 / 1125600 (201 / 309) | 1897 / 1573 |
| rand_t10_x5_m20_s0 | 6124 | 29.9 | 6.7 / 4.0 | 40.0 / 40.8 | 10 | 22.0 / 138.4 | 147 / 547 | 88.1 | 2.12 | 1.00 | 43.0 -> 29.9 | 1162568 / 987534 (190 / 161) | 4253 / 3597 |
| pop_030 | 286 | 13.5 | 3.7 / 5.9 | 29.2 / 30.2 | 7 | 13.2 / 31.1 | 49 / 184 | 25.2 | 1.00 | 1.00 | 47.0 -> 13.5 | 29230 / 43625 (102 / 153) | 0 / 0 |
| rand_t8_x5_m15_s0 | 1035 | 21.9 | 2.1 / 3.2 | 31.0 / 32.3 | 8 | 20.7 / 96.6 | 44 / 306 | 74.5 | 1.93 | 1.00 | 35.0 -> 21.9 | 97772 / 144507 (94 / 140) | 44 / 41 |
| rand_t10_x5_m15_s0 | 1859 | 28.9 | 6.6 / 2.2 | 35.0 / 36.4 | 10 | 18.9 / 221.0 | 125 / 485 | 64.3 | 1.76 | 1.00 | 38.0 -> 28.9 | 313142 / 291009 (168 / 157) | 852 / 1408 |
| pop_018 | 20800 | 12.9 | 10.6 / 11.6 | 37.5 / 37.7 | 6 | 10.1 / 23.6 | 107 / 272 | 37.4 | 1.18 | 1.00 | 40.0 -> 12.9 | 2505783 / 2950518 (120 / 142) | 8694 / 9546 |


* **More calls?** Per region mplcp makes fewer LPs (0.4 to 0.9 of the winner's on 7 pop and rand problems, 0.8 to 1.0 on masses) and, on masses only, more build attempts (1.34, 1.53, 1.82 times the winner's builds on masses4_N3, masses4_N4, masses5_N3; equal on the pop and rand problems).
* **Bigger calls?** About the same: rows per LP are 3 to 10% larger for mplcp (33 against 29 on pop_021: the box chain runs on the unreduced rows), and the variable counts are the same.
* **Slower calls?** The LPs are cheaper (23 against 31 pivots on pop_021, 13 against 32 on pop_054, 27 against 79 on rand_t10_x5_m20_s1) and run at the same IPC (Chebyshev 3.23 against 3.28). The slower calls are the box chain and the row tests (IPC 2.5, 5.1 to 5.3 mispredicts per 1000 instructions), which have no counterpart in the winner.

Hence the answer to "more calls, bigger calls or slower calls": on the pop and rand losers it is the neighbour search and the redundancy step (instructions), not LP calls; on masses it is more build attempts plus the search.

## 4. Memory and layout (phase 5)

### Allocations per region, by phase (counting allocator; phase-run counts)

Allocations per region are 110 to 205 for mplcp and 153 to 218 for the winner on the pop and rand problems, 266 to 469 against 293 to 507 on the masses problems. The row tests carry 63% to 86% of mplcp's allocations on the pop and rand problems (84 to 128 per region) and the shared step 52% to 68% of the winner's. The extra allocations of mplcp appear only where the chain falls back to the engine (rand_t10_x5_m20_s1 `box` 74 per region; masses5_N3 `box` 53). Allocation costs mimalloc fast-path instructions, about 0.11 to 0.15 allocations per 1000 instructions in both solvers (mplcp 0.73 times the winner's): not a lever on the gap. Bytes per region are 27 to 221 KB for mplcp and 23 to 180 KB for the winner.

| problem | solver | total allocs / region | bytes / region | law_tab | law_kkt | start_lp | cheb | clip | box | rows | shared | facet | guard | misc |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | mplcp | 141 | 34837 | 9.5 | 15.0 | 1.0 | 7.0 | 2.0 | 7.5 | 89.3 | 0.1 | 18.3 | 0.0 | 0.0 |
| pop_021 | combinatorial_graph | 163 | 30393 | 0.0 | 10.0 | 0.0 | 5.0 | 0.0 | 0.0 | 0.0 | 87.1 | 8.0 | 0.0 | 23.5 |
| pop_073 | mplcp | 114 | 28606 | 5.0 | 13.8 | 1.0 | 7.1 | 1.9 | 4.8 | 89.4 | 3.5 | 16.7 | 0.0 | 0.0 |
| pop_073 | combinatorial_graph | 156 | 24012 | 0.0 | 9.0 | 0.0 | 5.0 | 0.0 | 0.0 | 0.0 | 86.5 | 7.9 | 0.0 | 21.5 |
| pop_054 | mplcp | 110 | 27161 | 4.7 | 13.8 | 1.0 | 6.9 | 1.9 | 4.2 | 84.2 | 4.0 | 16.4 | 0.0 | 0.0 |
| pop_054 | combinatorial_graph | 153 | 23153 | 0.0 | 9.0 | 0.0 | 5.0 | 0.0 | 0.0 | 0.0 | 83.4 | 7.9 | 0.0 | 21.4 |
| pop_010 | mplcp | 149 | 56188 | 7.9 | 15.8 | 1.0 | 7.0 | 1.9 | 8.9 | 128.0 | 3.2 | 20.7 | 0.0 | 0.0 |
| pop_010 | parametric_daqp | 170 | 43754 | 0.0 | 10.0 | 1.0 | 5.0 | 0.0 | 0.0 | 0.0 | 115.7 | 7.9 | 0.0 | 8.0 |
| pop_086 | mplcp | 156 | 49266 | 9.5 | 16.0 | 1.0 | 7.0 | 2.0 | 6.4 | 116.6 | 0.0 | 17.1 | 0.0 | 0.0 |
| pop_086 | combinatorial | 218 | 42051 | 0.0 | 16.1 | 1.0 | 5.0 | 0.0 | 0.0 | 0.0 | 114.4 | 8.0 | 0.0 | 0.0 |
| pop_017 | mplcp | 137 | 32463 | 6.3 | 15.1 | 1.0 | 7.1 | 2.0 | 5.8 | 87.8 | 0.0 | 16.5 | 0.0 | 0.0 |
| pop_017 | parametric_daqp | 137 | 25080 | 0.0 | 9.9 | 1.0 | 5.0 | 0.0 | 0.0 | 0.0 | 87.4 | 7.9 | 0.0 | 6.9 |
| rand_t8_x5_m20_s1 | mplcp | 130 | 35413 | 10.4 | 14.1 | 1.0 | 7.0 | 2.0 | 6.7 | 93.5 | 0.0 | 17.5 | 0.0 | 0.0 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 179 | 38513 | 0.0 | 10.0 | 0.0 | 5.0 | 0.0 | 0.0 | 0.0 | 95.9 | 8.0 | 0.0 | 22.9 |
| rand_t10_x5_m20_s1 | mplcp | 205 | 55167 | 10.4 | 14.1 | 1.0 | 7.0 | 2.0 | 74.1 | 58.2 | 0.0 | 19.4 | 0.0 | 0.0 |
| rand_t10_x5_m20_s1 | combinatorial_graph | 178 | 45549 | 0.0 | 10.0 | 0.0 | 5.0 | 0.0 | 0.0 | 0.0 | 108.0 | 8.0 | 0.0 | 23.1 |
| masses4_N3 | mplcp | 266 | 104734 | 11.8 | 24.5 | 1.4 | 9.3 | 2.0 | 7.2 | 53.7 | 97.5 | 7.4 | 0.0 | 0.0 |
| masses4_N3 | combinatorial | 293 | 79237 | 0.0 | 26.9 | 1.3 | 7.1 | 0.0 | 0.0 | 0.0 | 133.4 | 7.8 | 0.0 | 0.0 |
| masses4_N4 | mplcp | 364 | 167401 | 15.2 | 30.8 | 1.7 | 9.7 | 2.0 | 0.4 | 3.3 | 179.8 | 0.4 | 0.0 | 0.0 |
| masses4_N4 | combinatorial | 507 | 179610 | 0.0 | 60.0 | 1.5 | 9.1 | 0.0 | 0.0 | 0.0 | 160.8 | 7.8 | 0.0 | 0.0 |
| masses5_N3 | mplcp | 469 | 221023 | 17.7 | 35.5 | 2.0 | 10.0 | 2.0 | 52.7 | 44.8 | 136.0 | 7.0 | 0.0 | 0.0 |
| masses5_N3 | combinatorial | 341 | 109823 | 0.0 | 23.1 | 1.4 | 10.1 | 0.0 | 0.0 | 0.0 | 169.1 | 7.7 | 0.0 | 0.0 |

### Page faults

mplcp takes 1.5 to 3 times the minor faults of the winner (pop_021 45 against 12, pop_086 2,131 against 1,307, masses4_N3 5,805 against 2,215, masses4_N4 79,468 against 50,626) because its live tableaux and queued items grow the heap more. At about 0.5 microseconds per fault that is 0.2% to 0.4% of a solve: not a cause.

### Hot structs and the working set against L1 (32 KB) and L2 (512 KB)

Sizes (bytes) of `Item` 288, `Cand` 160, `Tab` 168 (header; data on the heap), `TabSrc` 168, `Plcp` 600, `CriticalRegion` 424, Seen `Entry` 32 (one cache line holds two), `Mat` 40. The data of one region build (law rows, Chebyshev LP matrix, box state) is under 10 KB at 20 to 40 rows and 7 to 10 variables: it stays in L1 while the build runs, so build phases are not memory bound (L1d fills 1.3 per 1000 instructions in the box chain and row tests). The queue holds live parent tableaux of n x n + n x (1 + nt) doubles:

| problem | seen entries (fresh candidates) | table bytes (60% load, 32 B entries, power of two) | lookups per region (candidates + index probes) | peak live parent tableaux | bytes per tableau (T + rho) | live tableaux total |
|:--|--:|--:|--:|--:|--:|--:|
| pop_021 | 678 | 64 KB | 7.2 | 70 | 4.4 KB | 306 KB |
| pop_073 | 22 | 32 KB | 1.5 | 1 | 5.6 KB | 6 KB |
| pop_054 | 19 | 32 KB | 1.4 | 1 | 4.8 KB | 5 KB |
| pop_010 | 35 | 32 KB | 10.0 | 1 | 12.7 KB | 13 KB |
| pop_086 | 3624 | 256 KB | 4.3 | 250 | 15.0 KB | 3750 KB |
| pop_017 | 4151 | 256 KB | 5.8 | 579 | 7.7 KB | 4433 KB |
| rand_t8_x5_m20_s1 | 8737 | 512 KB | 6.0 | 957 | 4.5 KB | 4336 KB |
| rand_t10_x5_m20_s1 | 14857 | 1024 KB | 10.4 | 1802 | 4.8 KB | 8728 KB |
| masses4_N3 | 3886 | 256 KB | 10.3 | 236 | 24.8 KB | 5848 KB |
| masses4_N4 | 24604 | 2048 KB | 9.5 | 1937 | 43.2 KB | 83684 KB |
| masses5_N3 | 9260 | 512 KB | 17.9 | 553 | 31.3 KB | 17290 KB |

Struct sizes and region size:

| problem | rows n | nt | region bytes (mean) | Item | Cand | Tab | CriticalRegion |
|:--|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | 20 | 7 | 1738 | 288 | 160 | 168 | 424 |
| pop_073 | 23 | 7 | 1270 | 288 | 160 | 168 | 424 |
| pop_054 | 21 | 7 | 1192 | 288 | 160 | 168 | 424 |
| pop_010 | 36 | 8 | 2892 | 288 | 160 | 168 | 424 |
| pop_086 | 40 | 7 | 1648 | 288 | 160 | 168 | 424 |
| pop_017 | 28 | 6 | 1284 | 288 | 160 | 168 | 424 |
| rand_t8_x5_m20_s1 | 20 | 8 | 2023 | 288 | 160 | 168 | 424 |
| rand_t10_x5_m20_s1 | 20 | 10 | 3147 | 288 | 160 | 168 | 424 |
| masses4_N3 | 52 | 8 | 2330 | 288 | 160 | 168 | 424 |
| masses4_N4 | 70 | 8 | 2311 | 288 | 160 | 168 | 424 |
| masses5_N3 | 58 | 10 | 4060 | 288 | 160 | 168 | 424 |

* Live tableaux: 5 to 13 KB on the tiny problems, 306 KB (pop_021, 70 parents), 3.8 to 8.7 MB (pop_086, pop_017, rand_t8, rand_t10), 5.8 MB (masses4_N3), 17 MB (masses5_N3) and 84 MB (masses4_N4). Beyond pop_021 they exceed L2 and, for the masses problems, the L3 slice; they are read once per child (the `law_tab` phase), which is why that phase has 48 L1d fills per 1000 instructions. Its share is 0.5% to 1.5% of the cycles, so the ceiling of any tableau-layout work is about 1%.
* Seen table: 32 B entries at load at most 0.6, doubling from 1024: 64 KB (pop_021), 256 KB (pop_086, pop_017, masses4_N3), 0.5 to 1 MB (rand_t8, rand_t10, masses5_N3), 2 MB (masses4_N4). Access is a random 64-byte line per lookup (key low bits), 1.4 to 18 lookups per region (candidates plus index-first probes). At about 10 lookups per region and one L2 miss each that is under 0.5% of a region's 100 to 300 microseconds. The Seen table is not a lever.

### Cachegrind cross-check (3 problems, cold single solve, L2-sized last level)

| problem | solver | Ir (M) | D1 miss (k) | L2-size LL miss (k) | I1 miss (k) | branches (M) | mispredicts (k) |
|:--|:--|--:|--:|--:|--:|--:|--:|
| pop_054 | mplcp | 13.97 | 30.1 | 17.7 | 45.6 | 2.26 | 145.5 |
| pop_054 | combinatorial_graph | 12.32 | 21.9 | 13.5 | 42.5 | 1.57 | 139.6 |
| pop_073 | mplcp | 18.07 | 34.2 | 18.3 | 53.8 | 2.91 | 188.1 |
| pop_073 | combinatorial_graph | 15.40 | 24.1 | 13.6 | 48.1 | 1.94 | 177.5 |
| pop_021 | mplcp | 693.12 | 1277.7 | 243.9 | 3041.1 | 109.04 | 6786.5 |
| pop_021 | combinatorial_graph | 548.10 | 627.7 | 75.3 | 1487.5 | 66.63 | 4912.3 |

| problem | Ir ratio (cachegrind) | Ir ratio (perf) | D1 miss ratio per Ir (cg) | L1d fills per instr ratio (perf) | LL(L2) miss per Ir (cg) | L2 miss per instr (perf) | mispredict per Ir ratio (cg) | br_miss per instr ratio (perf) |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_054 | 1.133 | 1.193 | 1.21 | 1.29 | 1.16 | 3.09 | 0.92 | 0.80 |
| pop_073 | 1.174 | 1.233 | 1.21 | 1.39 | 1.15 | 2.04 | 0.90 | 0.76 |
| pop_021 | 1.265 | 1.285 | 1.61 | 1.59 | 2.56 | 2.61 | 1.09 | 0.84 |


Cachegrind agrees with the hardware counters on the instruction ratio (1.13, 1.17, 1.27 against 1.19, 1.23, 1.29: cachegrind's include process start-up and a cold heap) and on pop_021, the one problem long enough to be steady, on the L1d miss ratio per instruction (1.61 against 1.59) and the L2 miss ratio (2.56 against 2.61). It disagrees on the branch mispredicts (1.09 against 0.84 on pop_021; callgrind's predictor is a simple model, the hardware counter decides) and on the 1 to 2 ms problems, where cold-start misses dominate cachegrind.

## 5. Ranked levers and measured ceilings

Ceilings are the exact gap closed on the clean counters of this run: the cycles of the part removed divided by mplcp's cycles, so a lever listed with ceiling c brings the mplcp over winner ratio from r to r(1 - c). All are upper bounds (the part removed is taken to cost nothing).

| rank | lever | evidence | ceiling | exactness-preserving? |
|--:|:--|:--|:--|:--|
| 1 | **Search overhead outside the builds**: the per-facet neighbour search (`adjacent`, with the rank-1 member loop) and the per-region work around it (pop, Seen lookup, enqueue). The winner's equivalent is 3% to 7% of its cycles. | "search and other" is 17.9% of mplcp cycles on pop_021 (winner 4.7%), 22.4% on rand_t8_x5_m20_s1 (7.4%), 28.5% on rand_t10_x5_m20_s1 (3.5%), 9.7% on pop_086 (6.3%), 17.4% and 21.4% on masses4_N3 and masses5_N3 (6.8%, 4.8%); `adjacent` is 18% to 26% of the instrumented solve at 23 to 63 microseconds per region. | pop_021 13% (ratio 1.241 to 1.08); rand_t8_x5_m20_s1 15% (0.957 to 0.81); rand_t10_x5_m20_s1 25% (1.008 to 0.76); pop_086 3%; masses4_N3 11%, masses5_N3 17%. If only the winner's share is taken as the floor and half of the excess is removed: pop_021 7%. | yes if it removes work that decides nothing (skips, earlier exits, fewer candidates tested) and no if it changes which candidates are tested |
| 2 | **Redundancy step on the small 7 parameter problems** (box chain plus row tests): IPC 2.5 against 2.9 to 3.3 for the LP code, mispredicts 5.1 to 5.3 against 3.3 to 3.7 per 1000 instructions, +7.8 points of instructions on pop_073 and pop_054 | The two phases are 70% to 90% of mplcp cycles on pop_073, pop_054 and pop_010 (phase table; up to 30% error on these 1 to 8 ms problems) and 67% to 81% on pop_021, pop_086, pop_017 and rand_t8 | at the winner's LP IPC: 13% of those phases, which is up to 9% to 11% of the solve on pop_073, pop_054, pop_010 (ratios 1.095, 1.057, 1.150 would become about 1.0, 0.96, 1.04), 9% to 10% on the larger pop problems | partly: branch-free or batched loops that keep each element's operations and their order are exact; vectorising a reduction (changing the order of additions) is not |
| 3 | **Fewer build attempts on masses** (call-count excess): 1.34, 1.53, 1.82 times the winner's builds on masses4_N3, masses4_N4, masses5_N3 | the extra builds are candidates that give no region (refused thin sets, or duplicates by another route); builds are 76% to 79% of the instrumented solve | at most the share of the extra builds: 20% (masses4_N3), 26% (masses4_N4), 36% (masses5_N3) if they were free; they are cheaper than a built region, so realistically half | only if the avoided builds are proved empty or duplicate by an exact certificate; otherwise no |
| 4 | **Law read from the parent tableau** (`law_tab`): memory bound, IPC 2.3, 48 L1d fills and 7 L2 misses per 1000 instructions | 0.5% to 1.5% of cycles | about 1% | yes (a layout change: fewer bytes read per child) |
| 5 | **Instruction cache and L2 pressure of the whole solve**: 3.1 times the L2 misses, 3.9 times the DRAM fills, 3.7 times the instruction fills from beyond L2 per instruction, mostly from the search and the facet code, not from the LP loops | crude upper bound +6% to +8% of CPI each, but the measured CPI ratio is 1.00 | at most the crude cost (5% to 10% of the solve); the observed net CPI excess is only 2% to 4% on the near ties pop_017 and rand_t10, so about 3% is the realistic size | yes (code layout, hot/cold splitting, allocator behaviour) |
| 6 | Allocation, page faults, the Seen table | allocations 0.7 to 1.0 of the winner's; faults under 0.5% of time; Seen lookups under 0.5% of a region | under 1% each | not worth a change |

A caveat on level 1: its ceiling comes from the residual of the clean cycles less the build-phase cycles of the instrumented run, and the instrumented run inflates the phases by up to 4% to 35% (1.04 to 1.35 on mplcp, 1.00 to 1.04 on the winner); the instruction version of the same split (T2) agrees in sign and size on the large problems, so the ceilings of pop_021, rand_t8, rand_t10, pop_086 and the masses problems are within about 5 points. On the 1 to 8 ms problems the residual is not measurable with this method: the residual of pop_073, pop_054 is negative in cycles and +11 to +14 points in instructions.

## What this does not show

* No kernel microbenchmark and no masses Chebyshev study (build-analysis-b).
* L3 misses per process are not available (uncore PMU); DRAM fills stand in.
* The winner counts differ from the callgrind flame of `mplcp_flame_2.md` (cause not isolated).
* The three alternations of a problem in T0 usually ran on one node.
* hpctoolkit and uProf were not tried: the `perf_event_open` route worked on the first probe once the group was cut to five events.

## Files

Raw JSON (per task) and the analysis scripts are on Negishi in `/scratch/negishi/hsuhsing/buildan/out/` and `.../buildan/` (sbatch scripts `ba_task.sbatch`, `ba_build*.sbatch`, `ba_probe.sbatch`, `ba_cg.sbatch`); the derived tables are in `mplcp_build_analysis_a_raw/`.
