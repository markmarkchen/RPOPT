# Where the rest of the gap sits: a per-problem ledger of mplcp against the winning solver (main cc65f45, masses on 6a44485)

Measurement only, no solver change. Timers and counters are behind the existing feature `radius_split` (`src/bprof.rs`, new counters `G_*`; new examples `gap_pair` and `gap_ledger`), off by default;
the LP and QP counts by purpose come from the existing `lp_census` build. Branch `gap-ledger`. Serial, 1-CPU Negishi tasks (AMD EPYC 7763), shared nodes.

## Scope and method

* **Problems (34).** Every problem of `mplcp_goal_status_3.md` with mplcp / best complete solver above 1.07 (rule 2 for `masses`), plus pop_014 and pop_059: 21 pop, 7 rand, 6 masses. Winner per problem as in goal status 3
  (parametric_daqp 11, combinatorial_graph 11, combinatorial 8 in the list, graph 4).
* **Re-timing (phase 0).** One task per (problem, alternation), 5 alternations. A task solves `mplcp`, the winner and a second `mplcp` (the A/A pair) in a shuffled order. Per solver one discarded warm-up solve, then 3 timed solves (1 to 5 s),
  7 (4 ms to 1 s), 51 or 301 (below 4 ms or 0.5 ms); above 5 s the one cold solve is the timing. The ratio is computed inside a task, the table gives the median over the 5 tasks. Binaries: `gap_pair` of 04e24e578fc1 (cc65f45 plus the
  measurement code, md5 94ee9846) and of cbc180ee0dea (6a44485 plus the same code, md5 10806f35, `masses` only); cache keys under `~/rpopt/bincache`. A/A median over the 34 problems 1.000, range 0.942 to 1.014.
* **Layer 1.** Main moved to 6a44485 (layer 1) during this work. The `masses` rows are measured on 6a44485 (timing, counters, census, extra regions); pop and rand rows on cc65f45 (the coordinator allowed this). On cc65f45 the `masses` ratios were
  masses3_N2 1.076, masses4_N2 1.110, masses4_N3 1.217, masses4_N4 1.218, masses5_N2 0.936, masses5_N3 1.496; on 6a44485 1.076, 1.097, 1.221, 1.158, 0.939, 1.494: layer 1 helps only masses4_N4 here.
* **Counters.** One cold solve per (problem, solver) with the phase timers (`gap_ledger`, overhead 1% to 3%, as in `mplcp_losers_profile.md`) and one with the LP/QP census (`lp_census --pair`). Shares come from the timer solve and are scaled to the paired median time.
  mplcp: search = neighbour search, build = every `build_cand` call (including refused ones), other = the rest of the solve. Winner: build = the sum of its region-build phase timers, non-build = the rest of its solve (candidate generation, facet steps, QP tests).
* **Gap split (exact).** With T the time, R the output regions, X a part (build or non-build), e its events per region (LPs, plus box-chain objectives for mplcp, plus QPs and `PdTests` outside the build) and c = X / events:
  gap = (R_m - R_w) / R_w * T_w  [extra regions]  +  sum over parts of R_m * (e_m - e_w) * c_w  [event counts]  +  R_m * e_m * (c_m - c_w)  [unit cost, which includes all non-LP work].
  Where the winner has under 0.2 events per region outside the build the whole part goes to the unit term. The five parts add to the gap exactly (checked to 0.001 ms on all 34 rows).
* **Noise.** A ratio from 0.93 to 1.07 is within noise (A/A of single tasks); rows marked so are not losses and their gap parts are noise-level. Several problems that were losses in goal status 3 are now within noise
  (pop_049, pop_053, pop_056, rand_t6_x5_m20_s0, pop_037 at 1.04); this is the fresh paired measurement, not a change of the code.
* **Not done.** Phase 5 (structure) was moved to another teammate; the counters are exported as `mplcp_gap_ledger_counters.tsv` for it. Whether the exploration order changes later facet costs was not re-measured (it needs a solver change);
  see `mplcp_order_study.md`: a canonical candidate order made every build 0% to 14% slower and left the ratio unchanged.

## 1. Baseline: paired timing against the winner (phase 0)

| family | params | problem | tree | regions mplcp / winner | winner | mplcp ms | winner ms | ratio (median of 5) | range | A/A | load |
|---|---:|---|---|---|---|---:|---:|---:|---|---:|---:|
| pop | 4 | pop_009 | cc65f45 | 63 / 63 | parametric_daqp | 1.71 | 1.53 | 1.112 | 1.10 to 1.13 | 1.001 | 97 |
| pop | 4 | pop_014 | cc65f45 | 19 / 19 | parametric_daqp | 0.43 | 0.36 | 1.195 | 1.19 to 1.22 | 0.997 | 97 |
| pop | 4 | pop_059 | cc65f45 | 53 / 54 | parametric_daqp | 1.56 | 1.20 | 1.302 | 1.29 to 1.32 | 0.999 | 42 |
| pop | 6 | pop_017 | cc65f45 | 4142 / 4106 | parametric_daqp | 443.99 | 407.36 | 1.072 | 1.06 to 1.09 | 1.000 | 42 |
| pop | 6 | pop_049 | cc65f45 | 9341 / 9340 | graph | 1175.46 | 1173.98 | 1.001 | 0.99 to 1.09 | 1.014 | 52 |
| pop | 6 | pop_053 | cc65f45 | 2441 / 2441 | graph | 202.64 | 203.34 | 0.997 | 0.99 to 1.04 | 0.993 | 41 |
| pop | 7 | pop_021 | cc65f45 | 679 / 679 | combinatorial_graph | 91.68 | 64.73 | 1.414 | 1.41 to 1.42 | 1.001 | 41 |
| pop | 7 | pop_037 | cc65f45 | 18615 / 18598 | parametric_daqp | 2432.17 | 2338.60 | 1.042 | 1.04 to 1.19 | 0.998 | 41 |
| pop | 7 | pop_054 | cc65f45 | 20 / 20 | combinatorial_graph | 1.41 | 1.28 | 1.101 | 1.09 to 1.11 | 0.999 | 41 |
| pop | 7 | pop_056 | cc65f45 | 107 / 107 | parametric_daqp | 6.70 | 6.79 | 0.989 | 0.98 to 1.01 | 1.001 | 71 |
| pop | 7 | pop_065 | cc65f45 | 1089 / 1089 | combinatorial | 137.91 | 127.28 | 1.086 | 1.08 to 1.18 | 1.001 | 133 |
| pop | 7 | pop_073 | cc65f45 | 23 / 23 | combinatorial_graph | 1.95 | 1.72 | 1.133 | 1.13 to 1.14 | 1.000 | 11 |
| pop | 7 | pop_086 | cc65f45 | 3625 / 3625 | combinatorial | 689.84 | 606.29 | 1.135 | 1.13 to 1.16 | 0.999 | 43 |
| pop | 7 | pop_097 | cc65f45 | 20574 / 20476 | parametric_daqp | 5128.41 | 4657.65 | 1.105 | 1.09 to 1.11 | 1.003 | 43 |
| pop | 8 | pop_007 | cc65f45 | 12235 / 11680 | parametric_daqp | 3460.80 | 2928.98 | 1.175 | 1.17 to 1.20 | 0.998 | 50 |
| pop | 8 | pop_010 | cc65f45 | 36 / 36 | parametric_daqp | 6.25 | 4.97 | 1.254 | 1.22 to 1.37 | 0.999 | 50 |
| pop | 8 | pop_016 | cc65f45 | 384 / 384 | combinatorial_graph | 65.08 | 57.64 | 1.130 | 1.13 to 1.14 | 0.998 | 50 |
| pop | 8 | pop_027 | cc65f45 | 1472 / 1472 | combinatorial | 307.33 | 269.10 | 1.142 | 1.14 to 1.16 | 1.002 | 124 |
| pop | 8 | pop_069 | cc65f45 | 26 / 26 | combinatorial_graph | 4.38 | 3.57 | 1.128 | 0.84 to 1.22 | 0.942 | 97 |
| pop | 8 | pop_090 | cc65f45 | 438 / 438 | combinatorial_graph | 82.38 | 70.51 | 1.173 | 1.16 to 1.21 | 1.002 | 36 |
| pop | 8 | pop_098 | cc65f45 | 269 / 269 | combinatorial_graph | 44.66 | 39.11 | 1.142 | 1.13 to 1.14 | 1.001 | 36 |
| rand | 6 | rand_t6_x5_m20_s0 | cc65f45 | 1774 / 1774 | graph | 143.26 | 144.56 | 0.991 | 0.98 to 1.00 | 0.999 | 41 |
| rand | 8 | rand_t8_x5_m20_s1 | cc65f45 | 8737 / 8737 | combinatorial_graph | 1414.57 | 1289.13 | 1.098 | 1.09 to 1.11 | 0.998 | 36 |
| rand | 8 | rand_t8_x6_m18_s0 | cc65f45 | 9378 / 9377 | combinatorial_graph | 1250.85 | 1163.55 | 1.075 | 1.07 to 1.11 | 0.995 | 36 |
| rand | 8 | rand_t8_x6_m24_s0 | cc65f45 | 32476 / 32476 | combinatorial_graph | 6558.75 | 5781.27 | 1.107 | 1.07 to 1.14 | 1.007 | 36 |
| rand | 10 | rand_t10_x5_m20_s1 | cc65f45 | 14849 / 14849 | combinatorial_graph | 3715.06 | 3202.30 | 1.159 | 1.11 to 1.16 | 1.002 | 75 |
| rand | 10 | rand_t10_x6_m18_s0 | cc65f45 | 15312 / 15126 | parametric_daqp | 2829.24 | 3111.90 | 0.917 | 0.89 to 1.03 | 1.007 | 75 |
| rand | 10 | rand_t10_x6_m24_s0 | cc65f45 | 71221 / 70298 | parametric_daqp | 19724.79 | 19898.97 | 0.992 | 0.98 to 1.09 | 0.990 | 75 |
| masses | 6 | masses3_N2 | 6a44485 | 169 / 169 | graph | 18.14 | 16.76 | 1.076 | 1.06 to 1.10 | 0.997 | 54 |
| masses | 8 | masses4_N2 | 6a44485 | 327 / 325 | combinatorial | 82.66 | 75.55 | 1.097 | 1.09 to 1.11 | 0.999 | 54 |
| masses | 8 | masses4_N3 | 6a44485 | 2953 / 2891 | combinatorial | 1621.79 | 1321.60 | 1.221 | 1.20 to 1.32 | 0.998 | 68 |
| masses | 8 | masses4_N4 | 6a44485 | 16342 / 16072 | combinatorial | 15501.50 | 13308.31 | 1.158 | 1.16 to 1.17 | 0.997 | 60 |
| masses | 10 | masses5_N2 | 6a44485 | 373 / 369 | combinatorial | 172.44 | 183.06 | 0.939 | 0.93 to 0.96 | 1.002 | 59 |
| masses | 10 | masses5_N3 | 6a44485 | 5273 / 5077 | combinatorial | 8424.55 | 5617.96 | 1.494 | 1.47 to 1.51 | 1.003 | 30 |

## 2. Gap accounting (phase 1)

### 2.1 The gap split into named parts (percent of mplcp time)
The five parts add up to the gap column. "Build: LPs per region" is the difference in LP count (mplcp counts its box-chain objectives as LPs) times the winner's cost per LP; "build: cost per LP" is the difference in cost per
LP (it includes refused builds on masses, see 3.1); "search+other: LP/QP count" is mplcp's fewer LPs, QPs or pd tests outside the build, valued at the winner's cost per event (negative = mplcp does fewer);
"search+other: non-LP work" is everything else outside the build: rank-1 enumeration algebra, multiplier and member lookups, tableau pivots, queue and Seen table.

| problem | ratio | gap ms | gap % | extra regions | build: LPs per region | build: cost per LP | search+other: LP/QP count | search+other: non-LP work | read as |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| pop_009 | 1.112 | 0.18 | 10.3 | 0.0 | -33.3 | 8.7 | -20.8 | 55.7 |  |
| pop_014 | 1.195 | 0.07 | 16.3 | 0.0 | -15.2 | 5.5 | -48.3 | 74.3 |  |
| pop_059 | 1.302 | 0.36 | 22.9 | -1.4 | -26.8 | 1.4 | -18.0 | 67.9 |  |
| pop_017 | 1.072 | 36.62 | 8.2 | 0.8 | -3.1 | 1.6 | -12.7 | 21.7 |  |
| pop_049 | 1.001 | 1.47 | 0.1 | 0.0 | -0.1 | -3.9 | -10.9 | 14.9 | noise (ratio within 0.93 to 1.07) |
| pop_053 | 0.997 | -0.70 | -0.3 | 0.0 | -0.0 | -7.2 | -11.2 | 18.1 | noise (ratio within 0.93 to 1.07) |
| pop_021 | 1.414 | 26.95 | 29.4 | 0.0 | -0.2 | 3.5 | 0.2 | 25.9 |  |
| pop_037 | 1.042 | 93.56 | 3.8 | 0.1 | -3.4 | -8.5 | -9.3 | 24.9 | noise (ratio within 0.93 to 1.07) |
| pop_054 | 1.101 | 0.13 | 9.3 | 0.0 | -2.2 | -3.4 | -10.3 | 25.3 |  |
| pop_056 | 0.989 | -0.08 | -1.2 | 0.0 | -5.0 | 3.6 | -17.7 | 18.0 | noise (ratio within 0.93 to 1.07) |
| pop_065 | 1.086 | 10.64 | 7.7 | 0.0 | -3.2 | 2.0 | -8.4 | 17.4 |  |
| pop_073 | 1.133 | 0.23 | 11.8 | 0.0 | -1.8 | 4.4 | -12.5 | 21.6 |  |
| pop_086 | 1.135 | 83.56 | 12.1 | 0.0 | -2.3 | -1.8 | -2.5 | 18.7 |  |
| pop_097 | 1.105 | 470.76 | 9.2 | 0.4 | -2.0 | -0.8 | -10.0 | 21.5 |  |
| pop_007 | 1.175 | 531.82 | 15.4 | 4.0 | -1.7 | 5.5 | -14.5 | 21.9 |  |
| pop_010 | 1.254 | 1.27 | 20.4 | 0.0 | -1.6 | -5.1 | -8.6 | 35.7 |  |
| pop_016 | 1.130 | 7.44 | 11.4 | 0.0 | 0.4 | -6.8 | -2.9 | 20.7 |  |
| pop_027 | 1.142 | 38.23 | 12.4 | 0.0 | -2.7 | 5.9 | -4.9 | 14.1 |  |
| pop_069 | 1.128 | 0.80 | 18.3 | 0.0 | -1.8 | -2.9 | -5.0 | 28.0 |  |
| pop_090 | 1.173 | 11.87 | 14.4 | 0.0 | -0.1 | -3.7 | -2.9 | 21.1 |  |
| pop_098 | 1.142 | 5.54 | 12.4 | 0.0 | 0.1 | -0.5 | -4.5 | 17.3 |  |
| rand_t6_x5_m20_s0 | 0.991 | -1.29 | -0.9 | 0.0 | 0.1 | -8.7 | -8.5 | 16.2 | noise (ratio within 0.93 to 1.07) |
| rand_t8_x5_m20_s1 | 1.098 | 125.44 | 8.9 | 0.0 | -0.3 | -15.2 | -4.5 | 28.9 |  |
| rand_t8_x6_m18_s0 | 1.075 | 87.30 | 7.0 | 0.0 | -0.1 | -14.9 | -5.3 | 27.3 |  |
| rand_t8_x6_m24_s0 | 1.107 | 777.47 | 11.9 | 0.0 | -0.2 | -8.0 | -9.1 | 29.1 |  |
| rand_t10_x5_m20_s1 | 1.159 | 512.76 | 13.8 | 0.0 | -8.0 | -5.9 | -1.1 | 28.7 |  |
| rand_t10_x6_m18_s0 | 0.917 | -282.66 | -10.0 | 1.4 | -19.9 | -3.3 | -6.6 | 18.4 |  |
| rand_t10_x6_m24_s0 | 0.992 | -174.18 | -0.9 | 1.3 | -12.0 | -4.2 | -7.0 | 20.9 | noise (ratio within 0.93 to 1.07) |
| masses3_N2 | 1.076 | 1.37 | 7.6 | 0.0 | 0.4 | -2.8 | -10.1 | 20.1 |  |
| masses4_N2 | 1.097 | 7.11 | 8.6 | 0.6 | -1.7 | 3.6 | -7.1 | 13.2 |  |
| masses4_N3 | 1.221 | 300.19 | 18.5 | 1.7 | -2.6 | 8.4 | -3.4 | 14.3 |  |
| masses4_N4 | 1.158 | 2193.19 | 14.1 | 1.4 | -2.3 | 17.6 | -10.2 | 7.7 |  |
| masses5_N2 | 0.939 | -10.62 | -6.2 | 1.2 | 9.4 | -25.2 | -2.2 | 10.7 | noise (ratio within 0.93 to 1.07) |
| masses5_N3 | 1.494 | 2806.59 | 33.3 | 2.6 | -1.1 | 24.9 | -0.7 | 7.6 |  |

### 2.2 Summary by family (mean over the family's rows, percent of mplcp time)
| family | problems | mplcp / winner (geo mean) | gap % of mplcp time | extra regions | build LPs per region | build cost per LP | search+other LP/QP count | search+other unit cost | search % of solve | avoidable search % | productive search % | Theta-boundary search % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop | 21 | 1.131 | 11.6 | 0.2 | -5.1 | -0.1 | -11.2 | 27.8 | 19.1 | 12.5 | 4.5 | 0.0 |
| rand | 7 | 1.045 | 4.2 | 0.4 | -5.8 | -8.6 | -6.0 | 24.2 | 23.9 | 17.7 | 4.4 | 0.0 |
| masses | 6 | 1.152 | 12.7 | 1.2 | 0.3 | 4.4 | -5.6 | 12.3 | 13.1 | 8.6 | 3.3 | 0.1 |

### 2.3 Time per output region, side by side (us)
| problem | mplcp build | mplcp search | mplcp other | winner build | winner non-build | build LPs/region (m / w) | us per build LP (m / w) | non-build LP+QP per region (m / w) | us per non-build event (m / w) |
|---|---:|---:|---:|---:|---:|---|---|---|---|
| pop_009 | 11.7 | 6.1 | 9.3 | 18.4 | 6.0 | 1.0 / 2.0 | 11.49 / 9.18 | 0.63 / 11.10 | 24.3 / 0.5 |
| pop_014 | 5.1 | 3.7 | 13.9 | 7.3 | 11.8 | 1.1 / 2.0 | 4.83 / 3.65 | 0.84 / 12.84 | 21.0 / 0.9 |
| pop_059 | 8.6 | 8.1 | 12.7 | 16.1 | 6.2 | 1.0 / 2.0 | 8.43 / 8.04 | 1.45 / 10.48 | 14.3 / 0.6 |
| pop_017 | 81.7 | 23.1 | 2.4 | 83.3 | 15.9 | 23.2 / 24.2 | 3.52 / 3.44 | 2.05 / 14.50 | 12.4 / 1.1 |
| pop_049 | 103.1 | 19.9 | 2.9 | 108.1 | 17.6 | 28.2 / 28.2 | 3.66 / 3.83 | 0.92 / 4.10 | 24.8 / 4.3 |
| pop_053 | 67.0 | 13.9 | 2.1 | 73.0 | 10.3 | 19.9 / 19.9 | 3.37 / 3.67 | 0.36 / 3.55 | 44.4 / 2.9 |
| pop_021 | 93.0 | 38.6 | 3.4 | 88.5 | 6.8 | 20.5 / 20.6 | 4.53 / 4.30 | 3.41 / 3.29 | 12.3 / 2.1 |
| pop_037 | 95.9 | 32.8 | 1.9 | 111.5 | 14.3 | 23.9 / 24.8 | 4.02 / 4.49 | 1.15 / 7.77 | 30.1 / 1.8 |
| pop_054 | 48.0 | 11.2 | 11.3 | 52.0 | 11.9 | 19.3 / 19.9 | 2.49 / 2.61 | 0.90 / 2.30 | 25.0 / 5.2 |
| pop_056 | 50.3 | 7.6 | 4.7 | 51.2 | 12.2 | 17.4 / 18.5 | 2.90 / 2.77 | 0.93 / 10.34 | 13.2 / 1.2 |
| pop_065 | 104.0 | 20.1 | 2.6 | 105.5 | 11.4 | 27.0 / 28.1 | 3.85 / 3.76 | 0.16 / 2.83 | 138.8 / 4.0 |
| pop_073 | 59.3 | 13.6 | 11.7 | 57.1 | 17.6 | 20.7 / 21.3 | 2.86 / 2.68 | 0.87 / 2.17 | 29.1 / 8.1 |
| pop_086 | 146.5 | 41.3 | 2.5 | 154.2 | 13.0 | 34.1 / 35.1 | 4.29 / 4.39 | 2.02 / 3.18 | 21.7 / 4.1 |
| pop_097 | 194.0 | 52.6 | 2.6 | 200.9 | 26.5 | 38.1 / 39.1 | 5.09 / 5.14 | 1.47 / 24.55 | 37.7 / 1.1 |
| pop_007 | 219.3 | 60.7 | 2.9 | 208.3 | 42.4 | 34.9 / 35.7 | 6.28 / 5.84 | 1.02 / 28.37 | 62.4 / 1.5 |
| pop_010 | 110.7 | 37.7 | 25.0 | 122.4 | 15.8 | 33.0 / 33.8 | 3.36 / 3.63 | 1.06 / 19.06 | 59.5 / 0.8 |
| pop_016 | 132.8 | 31.7 | 5.0 | 143.6 | 6.5 | 26.7 / 26.5 | 4.98 / 5.41 | 0.55 / 2.27 | 67.1 / 2.9 |
| pop_027 | 178.2 | 27.6 | 2.9 | 171.5 | 11.3 | 31.6 / 32.7 | 5.64 / 5.25 | 0.25 / 2.48 | 123.2 / 4.5 |
| pop_069 | 110.8 | 23.5 | 34.0 | 118.7 | 18.8 | 23.2 / 23.8 | 4.77 / 4.98 | 1.19 / 2.15 | 48.2 / 8.7 |
| pop_090 | 147.4 | 36.6 | 4.0 | 154.5 | 6.5 | 29.8 / 29.8 | 4.94 / 5.18 | 0.44 / 2.76 | 93.2 / 2.4 |
| pop_098 | 134.9 | 25.6 | 5.5 | 135.5 | 9.9 | 29.6 / 29.6 | 4.55 / 4.58 | 0.71 / 3.05 | 43.5 / 3.2 |
| rand_t6_x5_m20_s0 | 67.5 | 10.7 | 2.5 | 74.5 | 7.0 | 21.3 / 21.2 | 3.18 / 3.51 | 0.05 / 2.88 | 275.8 / 2.4 |
| rand_t8_x5_m20_s1 | 112.5 | 47.5 | 1.9 | 137.7 | 9.9 | 22.8 / 22.9 | 4.94 / 6.02 | 1.27 / 4.83 | 38.9 / 2.0 |
| rand_t8_x6_m18_s0 | 94.5 | 36.6 | 2.3 | 114.5 | 9.5 | 21.5 / 21.5 | 4.40 / 5.33 | 1.09 / 4.32 | 35.5 / 2.2 |
| rand_t8_x6_m24_s0 | 140.1 | 59.3 | 2.6 | 156.5 | 21.5 | 25.7 / 25.7 | 5.46 / 6.09 | 1.11 / 7.60 | 55.9 / 2.8 |
| rand_t10_x5_m20_s1 | 174.1 | 73.1 | 2.9 | 208.8 | 6.9 | 22.5 / 24.9 | 7.74 / 8.39 | 1.78 / 2.90 | 42.7 / 2.4 |
| rand_t10_x6_m18_s0 | 149.7 | 32.6 | 2.5 | 192.6 | 13.1 | 19.9 / 24.6 | 7.51 / 7.82 | 0.59 / 7.43 | 59.9 / 1.8 |
| rand_t10_x6_m24_s0 | 216.7 | 57.5 | 2.7 | 261.5 | 21.6 | 24.8 / 28.4 | 8.75 / 9.21 | 1.05 / 9.91 | 57.6 / 2.2 |
| masses3_N2 | 83.3 | 19.3 | 4.7 | 85.9 | 13.3 | 23.0 / 22.9 | 3.61 / 3.74 | 0.61 / 3.29 | 39.4 / 4.0 |
| masses4_N2 | 211.1 | 36.7 | 5.0 | 206.4 | 26.1 | 28.7 / 29.4 | 7.35 / 7.03 | 0.84 / 2.66 | 49.7 / 9.8 |
| masses4_N3 | 454.7 | 84.7 | 9.8 | 422.6 | 34.5 | 41.2 / 42.6 | 11.05 / 9.93 | 2.98 / 6.43 | 31.7 / 5.4 |
| masses4_N4 | 844.6 | 99.4 | 4.6 | 700.1 | 127.9 | 53.4 / 55.2 | 15.81 / 12.69 | 3.88 / 15.89 | 26.8 / 8.0 |
| masses5_N2 | 408.7 | 49.9 | 3.8 | 481.7 | 14.4 | 37.9 / 34.8 | 10.78 / 13.86 | 0.73 / 2.60 | 73.0 / 5.5 |
| masses5_N3 | 1439.8 | 151.0 | 6.9 | 1058.9 | 47.7 | 51.2 / 52.1 | 28.12 / 20.33 | 4.30 / 5.50 | 36.8 / 8.7 |

### 2.4 LP and QP counts by purpose, one solve each
The census does not see mplcp's box chain (own simplex); its objectives are in the last column and enter the events of 2.1.

| problem | solver | Chebyshev | redundancy / row | neighbour + feasibility | bbox + init + other | QP | chain objectives (mplcp) |
|---|---|---:|---:|---:|---:|---:|---:|
| pop_009 | mplcp | 68 | 0 | 22 | 13 | 1 | 0 |
| pop_009 | parametric_daqp | 130 | 0 | 0 | 12 | 0 | - |
| pop_014 | mplcp | 20 | 0 | 4 | 11 | 1 | 0 |
| pop_014 | parametric_daqp | 38 | 0 | 0 | 10 | 0 | - |
| pop_059 | mplcp | 78 | 0 | 40 | 12 | 1 | 0 |
| pop_059 | parametric_daqp | 120 | 0 | 0 | 11 | 0 | - |
| pop_017 | mplcp | 4159 | 42296 | 8471 | 2853 | 1 | 46856 |
| pop_017 | parametric_daqp | 8224 | 41825 | 0 | 49379 | 0 | - |
| pop_049 | mplcp | 9342 | 141673 | 8549 | 4977 | 1 | 107129 |
| pop_049 | graph | 9340 | 141844 | 38263 | 112093 | 60 | - |
| pop_053 | mplcp | 2446 | 16800 | 863 | 1522 | 1 | 27784 |
| pop_053 | graph | 2442 | 16808 | 8592 | 29306 | 72 | - |
| pop_021 | mplcp | 680 | 3761 | 2283 | 796 | 1 | 8739 |
| pop_021 | combinatorial_graph | 679 | 3777 | 2229 | 9535 | 1 | - |
| pop_037 | mplcp | 18618 | 164822 | 21412 | 14243 | 1 | 246385 |
| pop_037 | parametric_daqp | 37198 | 164492 | 0 | 260391 | 0 | - |
| pop_054 | mplcp | 21 | 85 | 1 | 37 | 1 | 259 |
| pop_054 | combinatorial_graph | 20 | 84 | 44 | 295 | 1 | - |
| pop_056 | mplcp | 148 | 252 | 43 | 116 | 1 | 1398 |
| pop_056 | parametric_daqp | 234 | 268 | 0 | 1514 | 0 | - |
| pop_065 | mplcp | 1142 | 13051 | 109 | 558 | 1 | 14693 |
| pop_065 | combinatorial | 2671 | 13075 | 2641 | 15260 | 0 | - |
| pop_073 | mplcp | 24 | 131 | 3 | 41 | 1 | 297 |
| pop_073 | combinatorial_graph | 23 | 131 | 48 | 337 | 1 | - |
| pop_086 | mplcp | 3626 | 69405 | 7290 | 3102 | 1 | 47666 |
| pop_086 | combinatorial | 9445 | 69399 | 9323 | 50766 | 0 | - |
| pop_097 | mplcp | 20589 | 475674 | 30117 | 19088 | 1 | 269004 |
| pop_097 | parametric_daqp | 40963 | 472576 | 0 | 286687 | 0 | - |
| pop_007 | mplcp | 12450 | 219219 | 12119 | 9452 | 45 | 187105 |
| pop_007 | parametric_daqp | 23366 | 206765 | 0 | 187364 | 0 | - |
| pop_010 | mplcp | 37 | 574 | 17 | 90 | 1 | 506 |
| pop_010 | parametric_daqp | 72 | 567 | 0 | 595 | 0 | - |
| pop_016 | mplcp | 385 | 3706 | 185 | 344 | 1 | 5819 |
| pop_016 | combinatorial_graph | 384 | 3636 | 868 | 6167 | 1 | - |
| pop_027 | mplcp | 1473 | 21512 | 346 | 1191 | 1 | 22379 |
| pop_027 | combinatorial | 3366 | 21608 | 3227 | 23568 | 0 | - |
| pop_069 | mplcp | 27 | 161 | 10 | 51 | 1 | 385 |
| pop_069 | combinatorial_graph | 26 | 160 | 54 | 435 | 1 | - |
| pop_090 | mplcp | 439 | 5611 | 172 | 294 | 1 | 6732 |
| pop_090 | combinatorial_graph | 438 | 5611 | 1208 | 7025 | 1 | - |
| pop_098 | mplcp | 286 | 3399 | 155 | 266 | 1 | 4058 |
| pop_098 | combinatorial_graph | 273 | 3373 | 814 | 4323 | 1 | - |
| rand_t6_x5_m20_s0 | mplcp | 1775 | 14655 | 70 | 548 | 1 | 20754 |
| rand_t6_x5_m20_s0 | graph | 1774 | 14623 | 5028 | 21301 | 77 | - |
| rand_t8_x5_m20_s1 | mplcp | 8742 | 50329 | 11046 | 8115 | 1 | 131703 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 8783 | 50695 | 42226 | 140185 | 1 | - |
| rand_t8_x6_m18_s0 | mplcp | 9379 | 41944 | 10222 | 10911 | 1 | 139166 |
| rand_t8_x6_m18_s0 | combinatorial_graph | 9380 | 42055 | 40544 | 150076 | 1 | - |
| rand_t8_x6_m24_s0 | mplcp | 32482 | 281078 | 35885 | 30919 | 1 | 488726 |
| rand_t8_x6_m24_s0 | combinatorial_graph | 32562 | 282141 | 246882 | 520316 | 1 | - |
| rand_t10_x5_m20_s1 | mplcp | 14867 | 106873 | 26377 | 24108 | 1 | 188409 |
| rand_t10_x5_m20_s1 | combinatorial_graph | 14906 | 57136 | 42986 | 297521 | 1 | - |
| rand_t10_x6_m18_s0 | mplcp | 15321 | 73677 | 8914 | 15075 | 1 | 201042 |
| rand_t10_x6_m18_s0 | parametric_daqp | 30259 | 39722 | 0 | 302560 | 0 | - |
| rand_t10_x6_m24_s0 | mplcp | 71246 | 597091 | 74484 | 82938 | 1 | 1013533 |
| rand_t10_x6_m24_s0 | parametric_daqp | 140616 | 449049 | 0 | 1406139 | 0 | - |
| masses3_N2 | mplcp | 170 | 1697 | 88 | 287 | 1 | 1755 |
| masses3_N2 | graph | 169 | 1668 | 468 | 2041 | 87 | - |
| masses4_N2 | mplcp | 376 | 3838 | 207 | 1071 | 1 | 4179 |
| masses4_N2 | combinatorial | 746 | 3632 | 812 | 5216 | 0 | - |
| masses4_N3 | mplcp | 4856 | 71333 | 6884 | 33694 | 1 | 13571 |
| masses4_N3 | combinatorial | 10695 | 69592 | 15131 | 46261 | 0 | - |
| masses4_N4 | mplcp | 33335 | 595974 | 45513 | 257996 | 31 | 3725 |
| masses4_N4 | combinatorial | 107146 | 585787 | 192207 | 257029 | 0 | - |
| masses5_N2 | mplcp | 530 | 9922 | 95 | 1036 | 1 | 2827 |
| masses5_N2 | combinatorial | 881 | 4578 | 933 | 7397 | 0 | - |
| masses5_N3 | mplcp | 13825 | 172516 | 14088 | 79964 | 1 | 12267 |
| masses5_N3 | combinatorial | 18015 | 148514 | 24334 | 101456 | 0 | - |

### 2.5 Region count against the winner and what the extra regions cost
"QP agrees" means the QP at the region's Chebyshev centre returns the region's active set (a genuine region the winner misses); "no solution" and "another active set" are the cases `extra_regions_sol` classifies as not confirmed (radius around 5e-8 on masses).
Cost at the winner's mean per-region time is the gap term of 2.1, a fair estimate when the extras are ordinary regions (pop, rand) and an underestimate on masses, where the radius-below-1e-6 regions are
the dearest ones (last column: their share of the whole solve).

| problem | regions mplcp / winner | mplcp-only regions | QP agrees at the centre | QP finds no solution | QP finds another active set | winner-only regions | cost at the winner's mean per-region time: ms (% of mplcp time) | regions with radius below 1e-6: n, search+build % of solve |
|---|---|---:|---:|---:|---:|---:|---|---|
| pop_059 | 53 / 54 | 0 | 0 | 0 | 0 | 1 | -0.02 (-1.4%) | 0, 0.0% |
| pop_017 | 4142 / 4106 | 36 | 36 | 0 | 0 | 0 | 3.57 (0.8%) | 115, 1.8% |
| pop_049 | 9341 / 9340 | 1 | not run | | | | 0.13 (0.0%) | 10, 0.1% |
| pop_037 | 18615 / 18598 | 17 | 17 | 0 | 0 | 0 | 2.14 (0.1%) | 32, 0.2% |
| pop_097 | 20574 / 20476 | 98 | 98 | 0 | 0 | 0 | 22.29 (0.4%) | 272, 1.1% |
| pop_007 | 12235 / 11680 | 555 | 539 | 7 | 9 | 0 | 139.18 (4.0%) | 100, 0.7% |
| rand_t8_x6_m18_s0 | 9378 / 9377 | 1 | not run | | | | 0.12 (0.0%) | 4, 0.0% |
| rand_t10_x6_m18_s0 | 15312 / 15126 | 186 | 186 | 0 | 0 | 0 | 38.27 (1.4%) | 4, 0.0% |
| rand_t10_x6_m24_s0 | 71221 / 70298 | 923 | 921 | 0 | 1 | 0 | 261.27 (1.3%) | 488, 0.8% |
| masses4_N2 | 327 / 325 | 2 | 0 | 0 | 2 | 0 | 0.46 (0.6%) | 172, 33.2% |
| masses4_N3 | 2953 / 2891 | 62 | 35 | 7 | 20 | 0 | 28.34 (1.7%) | 2016, 35.3% |
| masses4_N4 | 16342 / 16072 | 278 | 123 | 97 | 56 | 8 | 223.57 (1.4%) | 11875, 33.5% |
| masses5_N2 | 373 / 369 | 4 | 3 | 0 | 1 | 0 | 1.98 (1.2%) | 216, 34.2% |
| masses5_N3 | 5273 / 5077 | 196 | 133 | 40 | 23 | 0 | 216.88 (2.6%) | 4448, 35.1% |

## 3. Wasted work and fallbacks (phase 2), mplcp
Shares of the timer solve; this is a ceiling for each item (the saving if it cost nothing).

### 3.1 Builds that were refused, retries, duplicates, fallbacks
Share of the timer solve, with the count in parentheses.

| problem | refused builds, first arrival % (n) | builds of released sets % (n) | v3 retries % (n) | duplicates (seen_claim %) | across_fallback probes | tableau rebuilds % (n) | depth-cap / budget rebuilds (n, n) | box engine fallbacks % (n chains / n objectives) | lp_core refactor / accepted (n, n) |
|---|---|---|---|---|---:|---|---|---|---|
| pop_009 | 0.44 (1) | 0.00 (0) | 0.19 (1) | 0 (0.14) | 0 | 6.38 (1) | 0, 0 | 0.00 (0 / 0) | 0, 0 |
| pop_014 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.07) | 0 | 11.46 (1) | 0, 0 | 0.00 (0 / 0) | 0, 0 |
| pop_059 | 1.66 (6) | 0.00 (0) | 0.73 (6) | 33 (0.19) | 0 | 5.86 (1) | 0, 0 | 0.00 (0 / 0) | 0, 0 |
| pop_017 | 0.03 (7) | 0.00 (0) | 0.00 (1) | 0 (0.15) | 0 | 0.03 (1) | 0, 0 | 2.30 (1184 / 2836) | 3, 3 |
| pop_049 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.10) | 0 | 0.02 (1) | 0, 0 | 1.51 (1414 / 4951) | 1, 1 |
| pop_053 | 0.01 (1) | 0.00 (0) | 0.00 (1) | 0 (0.19) | 0 | 0.01 (1) | 0, 0 | 2.09 (290 / 1496) | 170, 170 |
| pop_021 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 4 (0.05) | 0 | 0.20 (1) | 0, 0 | 2.68 (175 / 753) | 1, 1 |
| pop_037 | 0.00 (1) | 0.00 (0) | 0.00 (0) | 1 (0.09) | 0 | 0.01 (1) | 0, 0 | 2.75 (532 / 14211) | 0, 0 |
| pop_054 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.06) | 0 | 0.32 (1) | 0, 0 | 1.19 (0 / 7) | 0, 0 |
| pop_056 | 2.11 (10) | 0.00 (0) | 0.91 (10) | 0 (0.07) | 0 | 0.09 (1) | 0, 0 | 2.52 (37 / 86) | 0, 0 |
| pop_065 | 0.25 (14) | 0.00 (0) | 0.10 (12) | 0 (0.13) | 0 | 0.01 (1) | 0, 0 | 1.44 (41 / 539) | 0, 0 |
| pop_073 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.06) | 0 | 0.35 (1) | 0, 0 | 1.29 (0 / 11) | 0, 0 |
| pop_086 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.07) | 0 | 0.03 (1) | 0, 0 | 2.24 (0 / 3070) | 0, 0 |
| pop_097 | 0.01 (12) | 0.00 (0) | 0.00 (0) | 151 (0.08) | 0 | 0.00 (1) | 0, 0 | 2.57 (1751 / 19018) | 0, 0 |
| pop_007 | 0.26 (237) | 0.00 (0) | 0.01 (93) | 2560 (0.05) | 0 | 0.01 (1) | 0, 0 | 1.59 (3269 / 8639) | 4, 4 |
| pop_010 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.03) | 0 | 2.11 (1) | 0, 0 | 3.23 (22 / 54) | 0, 0 |
| pop_016 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.04) | 0 | 0.25 (1) | 0, 0 | 2.58 (19 / 309) | 2, 2 |
| pop_027 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.08) | 0 | 0.05 (1) | 0, 0 | 1.79 (375 / 1157) | 0, 0 |
| pop_069 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.03) | 0 | 3.39 (1) | 0, 0 | 1.61 (0 / 15) | 0, 0 |
| pop_090 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.03) | 0 | 0.20 (1) | 0, 0 | 1.60 (0 / 260) | 0, 0 |
| pop_098 | 0.15 (4) | 0.00 (0) | 0.06 (4) | 0 (0.04) | 0 | 0.25 (1) | 0, 0 | 2.49 (9 / 230) | 0, 0 |
| rand_t6_x5_m20_s0 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.10) | 0 | 0.01 (1) | 0, 0 | 1.27 (9 / 522) | 4, 4 |
| rand_t8_x5_m20_s1 | 0.00 (1) | 0.00 (0) | 0.00 (1) | 3 (0.09) | 0 | 0.00 (1) | 0, 0 | 3.19 (1368 / 8073) | 0, 0 |
| rand_t8_x6_m18_s0 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.11) | 0 | 0.00 (1) | 0, 0 | 3.22 (4803 / 10866) | 4, 4 |
| rand_t8_x6_m24_s0 | 0.00 (2) | 0.00 (0) | 0.00 (0) | 0 (0.08) | 0 | 0.00 (1) | 0, 0 | 2.47 (7514 / 30874) | 7, 7 |
| rand_t10_x5_m20_s1 | 0.01 (6) | 0.00 (0) | 0.00 (2) | 2 (0.08) | 0 | 0.00 (1) | 0, 0 | 4.11 (12455 / 24066) | 15, 14 |
| rand_t10_x6_m18_s0 | 0.01 (3) | 0.00 (0) | 0.00 (1) | 0 (0.08) | 0 | 0.00 (1) | 0, 0 | 4.05 (7029 / 15014) | 286, 286 |
| rand_t10_x6_m24_s0 | 0.00 (11) | 0.00 (0) | 0.00 (0) | 0 (0.05) | 0 | 0.00 (1) | 0, 0 | 4.15 (35508 / 82879) | 1271, 1270 |
| masses3_N2 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0 (0.06) | 0 | 0.06 (1) | 0, 0 | 5.71 (129 / 261) | 0, 0 |
| masses4_N2 | 1.32 (24) | 0.00 (0) | 0.00 (0) | 4 (0.03) | 0 | 0.02 (1) | 0, 0 | 10.90 (780 / 1037) | 2, 2 |
| masses4_N3 | 12.85 (895) | 0.38 (6) | 1.48 (66) | 56 (0.17) | 0 | 0.00 (1) | 0, 0 | 3.38 (3581 / 4333) | 36, 27 |
| masses4_N4 | 23.84 (7709) | 0.87 (39) | 2.36 (1297) | 331 (0.03) | 0 | 0.00 (1) | 0, 0 | 0.14 (1004 / 1251) | 322, 185 |
| masses5_N2 | 6.80 (76) | 0.00 (0) | 0.07 (3) | 8 (0.02) | 0 | 0.01 (1) | 0, 0 | 9.95 (739 / 994) | 8, 8 |
| masses5_N3 | 29.68 (3906) | 2.35 (48) | 4.46 (727) | 126 (0.03) | 0 | 0.00 (1) | 0, 0 | 2.52 (6689 / 7978) | 332, 191 |

Refused builds by class (time of the whole `build_cand` call of a candidate that ended without a region, first arrival plus released sets):

| problem | Empty % (n) | Singular % (n) | Thin % (n) | Undecided % (n) | margin / forced / release / memo % (n) |
|---|---|---|---|---|---|
| pop_009 | 0.44 (1) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_014 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_059 | 1.66 (6) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_017 | 0.01 (1) | 0.00 (0) | 0.03 (6) | 0.00 (0) | 0.00 (0) |
| pop_049 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_053 | 0.01 (1) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_021 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_037 | 0.00 (1) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_054 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_056 | 2.11 (10) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_065 | 0.25 (14) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_073 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_086 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_097 | 0.00 (1) | 0.00 (5) | 0.01 (6) | 0.00 (0) | 0.00 (0) |
| pop_007 | 0.05 (31) | 0.22 (205) | 0.00 (1) | 0.00 (0) | 0.00 (0) |
| pop_010 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_016 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_027 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_069 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_090 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| pop_098 | 0.15 (4) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| rand_t6_x5_m20_s0 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| rand_t8_x5_m20_s1 | 0.00 (1) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| rand_t8_x6_m18_s0 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| rand_t8_x6_m24_s0 | 0.00 (0) | 0.00 (0) | 0.00 (2) | 0.00 (0) | 0.00 (0) |
| rand_t10_x5_m20_s1 | 0.01 (3) | 0.00 (0) | 0.00 (3) | 0.00 (0) | 0.00 (0) |
| rand_t10_x6_m18_s0 | 0.00 (1) | 0.00 (0) | 0.00 (2) | 0.00 (0) | 0.00 (0) |
| rand_t10_x6_m24_s0 | 0.00 (4) | 0.00 (0) | 0.00 (7) | 0.00 (0) | 0.00 (0) |
| masses3_N2 | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 0.00 (0) |
| masses4_N2 | 0.43 (8) | 0.00 (0) | 0.89 (16) | 0.00 (0) | 0.00 (0) |
| masses4_N3 | 8.74 (559) | 0.54 (19) | 3.01 (314) | 0.55 (3) | 0.38 (6) |
| masses4_N4 | 15.02 (5090) | 2.84 (555) | 4.52 (2031) | 1.42 (26) | 0.92 (46) |
| masses5_N2 | 2.68 (33) | 0.03 (1) | 4.08 (42) | 0.00 (0) | 0.00 (0) |
| masses5_N3 | 18.37 (2481) | 3.86 (409) | 4.36 (990) | 3.10 (26) | 2.35 (48) |

### 3.2 Facet searches and walks
| problem | walks % (n) | walks stopped by budget / cycle (n, n) | rank-1 refused then walk % (n) | rank-1 answered % (n) | rank-1 members all empty % (n) | facet searches with no candidate: Theta boundary % (n) | neighbour known % (n) | rank-1 / cert / walk / other % (n) |
|---|---|---|---|---|---|---|---|---|
| pop_009 | 0.00 (0) | 0, 0 | 0.00 (0) | 13.12 (383) | 1.42 (11) | 0.03 (3) | 0.00 (0) | 10.75 (348) |
| pop_014 | 0.00 (0) | 0, 0 | 0.00 (0) | 10.21 (120) | 1.61 (7) | 0.05 (3) | 0.00 (0) | 10.04 (112) |
| pop_059 | 5.98 (38) | 0, 0 | 0.06 (38) | 11.13 (260) | 2.58 (20) | 0.03 (2) | 0.04 (2) | 7.91 (243) |
| pop_017 | 0.00 (1) | 0, 0 | 0.00 (1) | 15.42 (30958) | 10.30 (6500) | 0.00 (9) | 0.02 (118) | 17.04 (29785) |
| pop_049 | 0.00 (0) | 0, 0 | 0.00 (0) | 10.31 (56072) | 6.14 (10044) | 0.00 (11) | 0.00 (7) | 12.19 (53787) |
| pop_053 | 0.00 (0) | 0, 0 | 0.00 (0) | 11.59 (10219) | 5.13 (1667) | 0.00 (7) | 0.00 (0) | 10.28 (9240) |
| pop_021 | 0.04 (2) | 0, 0 | 0.00 (2) | 23.60 (7843) | 16.00 (1968) | 0.01 (26) | 0.00 (4) | 21.23 (7332) |
| pop_037 | 0.00 (1) | 0, 0 | 0.00 (1) | 20.33 (131259) | 12.64 (39326) | 0.00 (8) | 0.00 (38) | 18.23 (120657) |
| pop_054 | 0.00 (0) | 0, 0 | 0.00 (0) | 6.20 (291) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 11.05 (287) |
| pop_056 | 0.00 (0) | 0, 0 | 0.00 (0) | 7.47 (357) | 1.21 (11) | 0.04 (12) | 0.00 (0) | 5.38 (321) |
| pop_065 | 0.00 (0) | 0, 0 | 0.00 (0) | 8.71 (11501) | 3.04 (618) | 0.00 (14) | 0.00 (0) | 12.69 (11403) |
| pop_073 | 0.00 (0) | 0, 0 | 0.00 (0) | 6.30 (362) | 0.00 (0) | 0.00 (0) | 0.00 (0) | 11.20 (356) |
| pop_086 | 0.00 (0) | 0, 0 | 0.00 (0) | 14.26 (51998) | 5.53 (4384) | 0.00 (4) | 0.00 (0) | 16.04 (49217) |
| pop_097 | 0.05 (129) | 0, 0 | 0.00 (129) | 14.79 (263350) | 7.94 (45385) | 0.01 (426) | 0.01 (352) | 15.79 (248481) |
| pop_007 | 2.83 (2084) | 4, 0 | 0.07 (2084) | 10.55 (167530) | 5.64 (18540) | 0.05 (2267) | 0.01 (296) | 13.72 (163845) |
| pop_010 | 0.00 (0) | 0, 0 | 0.00 (0) | 9.95 (992) | 0.00 (0) | 0.06 (8) | 0.00 (0) | 14.63 (963) |
| pop_016 | 0.00 (0) | 0, 0 | 0.00 (0) | 10.27 (6935) | 0.73 (59) | 0.02 (29) | 0.00 (0) | 12.63 (6721) |
| pop_027 | 0.00 (0) | 0, 0 | 0.00 (0) | 6.16 (24461) | 0.88 (305) | 0.00 (10) | 0.00 (0) | 10.01 (24000) |
| pop_069 | 0.00 (0) | 0, 0 | 0.00 (0) | 6.97 (492) | 0.00 (0) | 0.05 (7) | 0.00 (0) | 7.97 (478) |
| pop_090 | 0.00 (0) | 0, 0 | 0.00 (0) | 10.15 (8770) | 1.90 (211) | 0.00 (0) | 0.00 (0) | 14.79 (8555) |
| pop_098 | 0.00 (0) | 0, 0 | 0.00 (0) | 9.05 (4223) | 0.95 (58) | 0.01 (11) | 0.00 (0) | 9.22 (4020) |
| rand_t6_x5_m20_s0 | 0.00 (0) | 0, 0 | 0.00 (0) | 5.90 (12060) | 0.93 (231) | 0.00 (7) | 0.00 (0) | 9.29 (11982) |
| rand_t8_x5_m20_s1 | 0.00 (4) | 0, 0 | 0.00 (4) | 25.28 (71536) | 17.66 (24952) | 0.00 (11) | 0.00 (46) | 22.55 (66475) |
| rand_t8_x6_m18_s0 | 0.00 (0) | 0, 0 | 0.00 (0) | 22.82 (63932) | 15.34 (19810) | 0.00 (10) | 0.00 (4) | 20.47 (59184) |
| rand_t8_x6_m24_s0 | 0.00 (0) | 0, 0 | 0.00 (0) | 25.15 (282912) | 18.48 (106617) | 0.00 (9) | 0.00 (100) | 23.13 (263938) |
| rand_t10_x5_m20_s1 | 0.00 (2) | 0, 0 | 0.00 (2) | 25.18 (141637) | 14.49 (28488) | 0.00 (16) | 0.01 (243) | 22.24 (132761) |
| rand_t10_x6_m18_s0 | 0.00 (0) | 0, 0 | 0.00 (0) | 13.37 (105142) | 3.32 (5522) | 0.00 (18) | 0.01 (276) | 11.59 (98825) |
| rand_t10_x6_m24_s0 | 0.00 (0) | 0, 0 | 0.00 (0) | 16.53 (674533) | 6.92 (70865) | 0.00 (29) | 0.01 (928) | 14.91 (636023) |
| masses3_N2 | 0.00 (0) | 0, 0 | 0.00 (0) | 10.50 (1706) | 1.92 (63) | 0.02 (10) | 0.03 (7) | 10.40 (1593) |
| masses4_N2 | 0.02 (4) | 0, 0 | 0.00 (4) | 8.18 (5010) | 1.07 (99) | 0.05 (63) | 0.12 (114) | 8.73 (4766) |
| masses4_N3 | 0.04 (55) | 0, 0 | 0.00 (55) | 9.53 (40684) | 4.28 (3855) | 0.08 (1138) | 0.36 (2942) | 10.36 (38374) |
| masses4_N4 | 0.03 (340) | 0, 0 | 0.00 (340) | 6.98 (195732) | 4.05 (35053) | 0.09 (10168) | 0.35 (23919) | 7.20 (180249) |
| masses5_N2 | 0.02 (8) | 0, 0 | 0.00 (8) | 5.48 (7128) | 0.77 (76) | 0.04 (80) | 0.11 (173) | 7.65 (7007) |
| masses5_N3 | 0.01 (105) | 0, 1 | 0.00 (105) | 6.47 (100452) | 2.42 (6471) | 0.03 (2142) | 0.28 (10941) | 5.87 (93622) |

## 4. Search-decision quality (phase 4)
Per region the table gives the facets the search handled against the floor. Floor: one productive search per region (R - 1 spanning-tree edges), plus Theta-boundary facets; "final adjacent pairs" is (facets - Theta-boundary facets) / 2 from the final partition's facet count and
is the oracle's lower bound if each adjacency had to be certified once. "Avoidable" is the time in searches that returned no candidate although the facet is not on the Theta boundary: neighbour already known, rank-1 with every member known, no member to test,
members tested and all empty, certificate skip, walk with no candidate. An oracle that knew the final adjacency would spend none of it.

%s

* **Facets searched per region** are 4.2 to 27.9, which is 0.5 to 1.9 times the final adjacent pairs per region (the pair count assumes every facet not counted as Theta boundary is interior). Exactly R - 1 searches return a fresh region (spanning tree: 0.87 to 1.72 productive per region, about 1.0 on the large problems), so 76% to 96% of the searched facets return nothing.
* **Entry (parent-shared) skip** settles only 0% to 6% of the facets; **index-first** settles 2% to 71%. Their sum leaves 30% to 60% of the facets to search, as `mplcp_build_profile.md` found. Across the 34 problems the avoidable share is not
  correlated with the index-skip share (r = 0.0; r = -0.19 over the 27 problems with 100 or more regions) or with facets per region (r = -0.18; -0.41), so a better index-first rate alone does not predict the avoidable share.
* **Rank-1 enumeration hit rate** (members emitted / members tested; the other tested members were proven empty): 0.12 to 0.60 on the 19 problems with 1000 or more regions (pop_007 0.14, pop_097 0.22, rand_t8_x6_m24_s0 0.12), 0.5 to 1.0 on the small ones; so 40% to 88% of the tested members on the large problems are empty.
  Rank-1 calls refused (then the walk runs): 0 to 2084 per problem, at most 1.2% of the calls (pop_007); the walk is not a cost centre.

## 5. Levers, ranked (mean over the 26 problems still above 1.07; ceiling = share of mplcp solve if the item cost nothing; max is the largest row)

| rank | lever | pop | rand | masses | the 26 losers: mean (max) | status |
|---:|---|---:|---:|---:|---|---|
| 1 | Rank-1 searches that return no candidate (members all known, none to test, tested and all empty) | 12.5 | 17.7 | 8.4 | 13.4 (36.4) | measured time; a decision made before the enumeration (3 of 4 members are empty) would need the final adjacency or a cheap emptiness test |
| 2 | Refused builds (Empty, Singular, Thin, Undecided, margin, release) | 0.2 | 0.0 | 13.0 | 2.9 (32.0) | measured; only masses (24%/30% of masses4_N4/masses5_N3); an earlier rejection test before the box chain (reject-early) targets it |
| 3 | Box-chain engine fallbacks | 1.8 | 3.2 | 5.4 | 2.5 (10.9) | measured; 0.1% to 11% (masses4_N2 10.9%), the chain starts that fail |
| 4 | Per-region overhead outside the facet loop (pop check, setup, claim, enqueue, skipped lookups) | 1.8 | 1.3 | 0.9 | 1.5 (7.1) | measured |
| 5 | Tableau pivots (resolve) | 1.8 | 0.3 | 0.2 | 1.5 (11.9) | measured; no rebuild beyond the root: depth cap and budget rebuilds are 0 on all 34 |
| 6 | Walks | 0.4 | 0.0 | 0.0 | 0.3 (6.0) | measured; 2084 walks on pop_007, 0 to 340 elsewhere; 4 budget stops in total |
| 7 | v3 retries | 0.1 | 0.0 | 1.4 | 0.4 (4.5) | measured; no retry rescued a region on these problems either |

Of these, only the first accounts for the gap on pop and rand: the mean gap of the pop problems is 11.6% of mplcp time and of the rand problems 4.2%, against 12.5% and 17.7% of rank-1 searches that return nothing; the box chain and the row LPs cost as much as at the winners (2.3) and are not gap levers (their share of the whole solve: box chain 28.3%, row LPs 26.6%, Chebyshev LP 4.7%, law and facet bookkeeping 4.2%).

## 6. What the ledger says

1. **The build is not the gap on pop and rand; the non-build part is.** Per output region mplcp's build is cheaper than the winner's on 26 of 34 problems (median -6.3 us; 18 of the 26 losers) and its non-build part (search + other) is dearer on 33 of 34 (median +21 us; +25 us on the losers).
   Build LPs per region (box-chain objectives counted as LPs): 0.5 to 1.1 times the winner's; cost per LP: within 10% on 19 of the 27 rows with 100 or more regions, 10% to 22% cheaper on 5 (pop_037, three rand rows, masses5_N2), 11%, 25% and 38% dearer on masses4_N3, masses4_N4 and masses5_N3.
2. **Inside the non-build part the LP and QP count is not the cause; the non-LP work is.** mplcp does fewer LPs and QPs outside the build than the winners (0.05 to 4.3 per region against 2.2 to 28), so the "count" term is negative (2.1, 2.2),
   and the "non-LP work" term is +28%, +24% and +12% of mplcp's time on the average pop, rand and masses row. That work is the Case-2 rank-1 enumeration (multiplier support, member lookup, the polytope setup of each member): 6.0 + 5.3 + 2.1 = 13.4% of the solve
   on the losers for searches that return nothing (members all known, tested and all empty, none to test), and 4.5% for the productive searches that make the spanning tree.
3. **Masses (largest three) are a different case.** The build side is the gap there: mplcp's build per region is +32 us (masses4_N3), +145 us (masses4_N4) and +381 us (masses5_N3) above the winner's, while its non-build part is +60, -24 and +110 us. The
   build includes the refused builds: Empty, Singular, Thin and Undecided candidates cost 13.0% of the solve on average over the six masses rows, 23.8% on masses4_N4 (7,709 builds) and 29.7% on masses5_N3 (3,906 builds). The winners test the
   same candidates with an LP and never build a region for them. Thin regions (radius below 1e-6) take 33% to 35% of the whole solve on all five masses rows with extra regions.
4. **Extra regions.** On pop and rand the regions mplcp has and the winner lacks are genuine: the QP at their centre returns their active set on 99% of them (1,797 of 1,815; pop_007 539 of 555, rand_t10_x6_m24_s0 921 of 923, the rest 100%),
   at a cost of 0 to 4% of mplcp's time (pop_007 4.0%). The winner here is parametric_daqp, so its time buys fewer regions. On masses (6a44485) a larger share is not confirmed by the QP: masses4_N3 27 of 62, masses4_N4 153 of 276 classified, masses5_N3 63 of 196
   (radius near 5e-8; 'no solution' means the centre is 1e-6 to 1e-5 outside the feasible set, 'another active set' means the QP at the centre has a different active set). The winner has 8 regions mplcp lacks on masses4_N4 and one on pop_059.
5. **Wasted work that is not a lever.** `across_fallback` probes 0 on all 34; tableau rebuilds only the root (1 per solve; depth-cap and budget rebuilds 0); duplicates 3,279 in all (2,560 on pop_007; 0.02% to 0.19% of the solve in the Seen claim); walks stopped by the budget 4 and by a cycle 1;
   v3 retries 0.0% to 4.5% of the solve and no retry builds a region here; box-chain engine fallbacks 0.0% to 10.9% of the solve (masses4_N2 10.9%, masses5_N2 10.0%, masses3_N2 5.7%); lp_core refactor-path: 2,468 refactors, 2,179 accepted, on
   masses4_N4 (322) and masses5_N3 (332) mostly, 0.1% to 0.4% of the LPs there (not timed).
6. **Small problems.** Under 10 ms (pop_009, 014, 054, 059, 069, 073) the gap is 9% to 23% of 0.4 to 4 ms, and "other" (root region, setup, initial rebuild) is 9 to 34 us per region; a fixed cost of mplcp's start-up of the order of 0.1 to 0.5 ms
   is a visible part of the ratio there (pop_059: 1.56 ms against 1.20).

## 7. Reading the ceilings
The ceilings in section 5 are not additive and not all reachable: (a) "rank-1 searches that return nothing" is what an oracle that knew the final adjacency would skip; a real rule has to decide from information available at the facet;
(b) the refused-build ceiling covers the whole call of a candidate that fails, but a candidate that is refused must still be proven empty, by something cheaper than the build (the winners use an LP);
(c) cross-run noise is not an issue here (same-task ratios, A/A 1.000 median, 0.942 to 1.014), but a ratio within 0.93 to 1.07 is noise, and 8 of the 34 problems are there now.

Files: `ppopt_rs/bench/results/mplcp_gap_ledger_counters.tsv` (per-problem counters for the structure study: regions, facets per region, Case-2 and thin shares, refusal classes, fallbacks, LP counts by purpose), raw JSON on Negishi `~/rpopt/ledger/out`, `out_l1`, `out_x`.
