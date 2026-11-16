# mplcp and mplp_lex at 20 and 30 parameters

Measurement only, no solver change (main 74d530c; `gapcheck` gains a hit-and-run coverage sample and a `mplcp_stats` line). Negishi (AMD EPYC 7763), release
profile, serial, one CPU per task. No PPOPT (Python) runs.

## Problems

| problem | kind | parameters | constraints | generator |
|---|---|---:|---:|---|
| masses10_N2 | mpQP | 20 | 84 | `mpc_problems.py --highdim30` (10 masses, horizon 2) |
| masses15_N2 | mpQP | 30 | 124 | same (15 masses) |
| rand_t20_x5_m15_s0, rand_t20_x5_m20_s0 | mpQP | 20 | | `gen_random 20:5:15:0`, `20:5:20:0` |
| rand_t30_x5_m15_s0, rand_t30_x5_m20_s0 | mpQP | 30 | | `gen_random 30:5:15:0`, `30:5:20:0` |
| masses10inf_N1 | mpLP | 20 | 84 | `gen_highdim_lp.py 10:1:inf` |
| masses15inf_N1 | mpLP | 30 | 124 | `gen_highdim_lp.py 15:1:inf` |
| randlp_t20_x4_m30_s0, randlp_t30_x4_m30_s0 | mpLP | 20, 30 | | `gen_random --lp 20:4:30:0`, `30:4:30:0` |

The two m20 mpQPs were added because the m15 ones solved in under 3 s. The JSON files are in `bench/problems_highdim` and `bench/problems_lp_highdim`.

## Method

* **Stage 1, screening and coverage:** one 1-CPU task per (problem, solver), `gapcheck` (one cold solve, then a coverage sample), 2 h limit, 1,900 MB.
  Nothing timed out; one run ran out of memory (below). The coverage sample has two parts, 2,000 points each: uniform in the bounding box of the parameter set
  (only the feasible ones are checked, 3 to 150 on the masses problems because the feasible set is a thin part of the box), and a hit-and-run walk through the feasible
  set (2 steps per point), so the points are feasible by construction. A gap is a feasible point that no region contains; the feasibility test is the QP or LP
  solve at that parameter (`MpProgram::solve_theta`). Screening times are not used in the tables (stage 2 times are).
* **Stage 2, timing:** one task per (problem, alternation, pair), the pair being `mplcp` (mpLP: `mplp_lex`) against one other solver, plus an A/A pair
  (the reference against a second copy of itself). Inside a task the two binaries run in a shuffled order on one node with `alg_time` (one warm-up solve, then
  1 timed solve when either solver needs 5 s or more, 3 from 1 to 5 s, 7 below). 3 alternations for the first case, 5 for the others. Ratio = reference time /
  other time within a task; the table gives the median over the alternations and, in brackets, the range. 225 tasks, 26 nodes.
* **Peak memory:** `/usr/bin/time -v` of one `mplcp` solve with the coverage sample (sacct `MaxRSS` polls every 30 s and showed 1 to 3 MB for these 6 to 20 s tasks, so it was not used).
* **Best complete:** the fastest other solver whose result has no sampled gap and, where the others disagree with each other, is not the one that returns clearly fewer regions.
  `parametric_daqp` is counted separately wherever it returns fewer regions than the rest.

## Summary

| problem | parameters | regions (mplcp / mplp_lex) | reference time | reference / best other | best other | reference / best complete | best complete | A/A |
|---|---:|---:|---:|---:|---|---:|---|---:|
| masses10_N2 | 20 | 405 | 2.24 s | 0.915 | parametric_daqp (319 regions) | 0.627 | combinatorial | 1.010 |
| masses15_N2 | 30 | 411 | 9.59 s | 0.740 | parametric_daqp (334 regions) | 0.579 | combinatorial | 1.000 |
| rand_t20_x5_m15 | 20 | 2,552 | 1.36 s | 0.508 | combinatorial | 0.508 | combinatorial | 0.999 |
| rand_t20_x5_m20 | 20 | 10,563 | 7.19 s | 0.508 | combinatorial | 0.508 | combinatorial | 0.997 |
| rand_t30_x5_m15 | 30 | 2,464 | 2.78 s | 0.357 | combinatorial (4 regions short, 5 gaps) | 0.332 | combinatorial_graph | 0.969 |
| rand_t30_x5_m20 | 30 | 9,670 | 12.32 s | 0.317 | graph | 0.317 | graph | 1.025 |
| masses10inf_N1 (mpLP) | 20 | 68 | 0.86 s | 1.413 | combinatorial | 1.413 | combinatorial | 1.003 |
| masses15inf_N1 (mpLP) | 30 | 81 | 8.24 s | 1.191 | combinatorial | none (all have gaps) | | 0.993 |
| randlp_t20_x4_m30 (mpLP) | 20 | 80 | 0.081 s | 0.840 | combinatorial_graph | 0.840 | combinatorial_graph | 0.993 |
| randlp_t30_x4_m30 (mpLP) | 30 | 589 | 1.71 s | 1.009 | combinatorial | 1.009 | combinatorial | 0.998 |

Below 1 the reference (`mplcp` for mpQP, `mplp_lex` for mpLP) is faster. The A/A column is the median of reference / second copy; its ranges are 0.998 to 1.017 on masses10_N2,
0.914 to 1.093 on rand_t30_x5_m15 (the widest), 0.969 to 1.033 on rand_t30_x5_m20, and 0.978 to 1.006 on the mpLPs. Treat a ratio within about 0.07 of 1 as a tie.

`mplcp` statistics on every problem: `resolve_fallbacks` 0. `undecided_sets()` (recorded, released, built after release, left): 0, 0, 0, 0 on the four random mpQPs;
(5, 10, 0, 5) on masses10_N2 and (7, 14, 0, 7) on masses15_N2, so on the two masses problems 5 and 7 active sets were left undecided and completeness of the
result is not proven (it is also the pattern at 12 to 16 parameters, where `mplcp` returns more regions than the other solvers, see below).
Peak resident memory of a solve with the coverage sample: `mplcp` 35 MB (masses10_N2), 47 MB (masses15_N2), 70 and 238 MB (rand_t20 m15, m20), 98 and 375 MB
(rand_t30 m15, m20); `mplp_lex` 14, 18, 12 and 33 MB (masses10inf, masses15inf, randlp_t20, randlp_t30). The only out-of-memory run is `graph` on
masses15inf_N1 (killed at the 1,900 MB limit after 28 s; it finished masses10inf_N1, in 61 s).

## mpQP problems

Each table: regions and sampled coverage per solver. Uniform = feasible points of the 2,000 uniform samples (gaps); hit-and-run = gaps among 2,000 points.
Time is the median over the stage 2 tasks of that solver (ms); `mplcp` / solver is the paired ratio (range over the alternations).

### masses10_N2 (20 parameters)

| solver | regions | time ms | mplcp / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplcp | 405 | 2,240 | | 26 (0) | 0 |
| parametric_daqp | 319 | 2,402 | 0.915 (0.905 to 0.935) | 26 (0) | 0 |
| combinatorial | 401 | 3,591 | 0.627 (0.616 to 0.653) | 26 (0) | 0 |
| graph | 401 | 4,794 | 0.536 (0.532 to 0.578) | 26 (0) | 0 |
| combinatorial_graph | 401 | 4,928 | 0.443 (0.437 to 0.460) | 26 (0) | 0 |
| geometric | 401 | 119,166 | 0.019 (0.019 to 0.020) | 26 (0) | 0 |

### masses15_N2 (30 parameters)

| solver | regions | time ms | mplcp / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplcp | 411 | 9,585 | | 3 (0) | 0 |
| parametric_daqp | 334 | 12,889 | 0.740 (0.739 to 0.740) | 3 (0) | 0 |
| combinatorial | 405 | 20,374 | 0.579 (0.556 to 0.593) | 3 (0) | 0 |
| graph | 407 | 19,167 | 0.500 (0.499 to 0.511) | 3 (0) | 0 |
| combinatorial_graph | 403 | 27,293 | 0.442 (0.437 to 0.463) | 3 (0) | 0 |
| geometric | 405 | 745,364 | 0.012 (0.012 to 0.014) | 3 (0) | 0 |

### rand_t20_x5_m15_s0 (20 parameters)

| solver | regions | time ms | mplcp / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplcp | 2,552 | 1,356 | | 2,000 (0) | 0 |
| combinatorial | 2,552 | 2,685 | 0.508 (0.504 to 0.509) | 2,000 (0) | 0 |
| parametric_daqp | 2,552 | 3,127 | 0.489 (0.448 to 0.502) | 2,000 (0) | 0 |
| graph | 2,552 | 2,762 | 0.493 (0.479 to 0.494) | 2,000 (0) | 0 |
| combinatorial_graph | 2,552 | 2,808 | 0.483 (0.475 to 0.484) | 2,000 (0) | 0 |
| geometric | 2,552 | 7,203 | 0.188 (0.180 to 0.191) | 2,000 (0) | 0 |

### rand_t20_x5_m20_s0 (20 parameters)

| solver | regions | time ms | mplcp / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplcp | 10,563 | 7,186 | | 2,000 (0) | 0 |
| combinatorial | 10,562 | 16,377 | 0.508 (0.494 to 0.519) | 2,000 (0) | 0 |
| graph | 10,563 | 14,465 | 0.498 (0.487 to 0.503) | 2,000 (0) | 0 |
| parametric_daqp | 10,561 | 14,311 | 0.501 (0.463 to 0.510) | 2,000 (0) | 0 |
| combinatorial_graph | 10,563 | 15,208 | 0.477 (0.468 to 0.520) | 2,000 (0) | 0 |
| geometric | 10,563 | 42,560 | 0.167 (0.165 to 0.174) | 2,000 (0) | 0 |

### rand_t30_x5_m15_s0 (30 parameters)

| solver | regions | time ms | mplcp / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplcp | 2,464 | 2,785 | | 2,000 (0) | 0 |
| parametric_daqp | 2,464 | 8,567 | 0.321 (0.297 to 0.333) | 2,000 (0) | 0 |
| combinatorial | 2,460 | 7,805 | 0.357 (0.339 to 0.358) | 2,000 (0) | **5** |
| combinatorial_graph | 2,464 | 8,555 | 0.332 (0.319 to 0.333) | 2,000 (0) | 0 |
| graph | 2,464 | 8,411 | 0.330 (0.323 to 0.331) | 2,000 (0) | 0 |
| geometric | 2,464 | 22,414 | 0.124 (0.121 to 0.125) | 2,000 (0) | 0 |

### rand_t30_x5_m20_s0 (30 parameters)

| solver | regions | time ms | mplcp / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplcp | 9,670 | 12,318 | | 1,024 (0) | 0 |
| graph | 9,670 | 39,692 | 0.317 (0.312 to 0.317) | 1,024 (0) | 0 |
| combinatorial_graph | 9,670 | 37,697 | 0.310 (0.304 to 0.313) | 1,024 (0) | 0 |
| combinatorial | 9,670 | 38,339 | 0.306 (0.287 to 0.306) | 1,024 (0) | 0 |
| parametric_daqp | 9,667 | 46,158 | 0.306 (0.300 to 0.333) | 1,024 (0) | 0 |
| geometric | 9,670 | 114,045 | 0.103 (0.101 to 0.105) | 1,024 (0) | 0 |

## mpLP problems

Same columns, reference `mplp_lex`. The exact mpLP solvers are those of `mplp_lex_14_16_params.md`.

### masses10inf_N1 (20 parameters)

| solver | regions | time ms | mplp_lex / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplp_lex | 68 | 857 | | 150 (0) | 0 |
| combinatorial | 68 | 693 | 1.413 (1.411 to 1.426) | 150 (0) | 0 |
| combinatorial_graph | 68 | 722 | 1.362 (1.360 to 1.390) | 150 (0) | 0 |
| mplcp_enum | 68 | 2,699 | 0.312 (0.310 to 0.317) | 150 (0) | 0 |
| geometric | 68 | 12,066 | 0.070 (0.070 to 0.071) | 150 (0) | 0 |
| graph | 68 | 63,767 | 0.013 (0.013) | 150 (0) | 0 |

### masses15inf_N1 (30 parameters)

| solver | regions | time ms | mplp_lex / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplp_lex | 81 | 8,239 | | 43 (1) | **91** |
| combinatorial | 82 | 6,940 | 1.191 (1.189 to 1.198) | 43 (1) | **91** |
| combinatorial_graph | 82 | 7,474 | 1.111 (1.079 to 1.117) | 43 (1) | **91** |
| mplcp_enum | 82 | 14,631 | 0.563 (0.559 to 0.566) | 43 (1) | **91** |
| geometric | 76 | 46,560 | 0.176 (0.176 to 0.183) | 43 (1) | **91** |
| graph | out of memory at 1,900 MB after 28 s | | | | |

**Every solver that finished leaves 91 of the 2,000 hit-and-run points (4.5%) and 1 of 43 uniform points uncovered**, the same count for all five, although the region counts
are 76, 81 and 82. The gap is therefore shared by the common region builder, not by one search. It is the failure described in
`mplp_lex_14_16_params.md` (Finding 1: the Chebyshev LP of the builder returns no solution for some nonempty systems with more than 16 LP variables, here 31) or a
related one; this measurement did not isolate it. Nothing was changed. None of the times of this problem should be read as a time to a complete answer.

### randlp_t20_x4_m30_s0 (20 parameters)

| solver | regions | time ms | mplp_lex / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplp_lex | 80 | 81 | | 128 (0) | 0 |
| combinatorial_graph | 80 | 97.5 | 0.840 (0.822 to 0.959) | 128 (0) | 0 |
| combinatorial | 80 | 178 | 0.455 (0.450 to 0.473) | 128 (0) | 0 |
| geometric | 80 | 325 | 0.260 (0.252 to 0.261) | 128 (0) | 0 |
| graph | 80 | 376 | 0.220 (0.218 to 0.226) | 128 (0) | 0 |
| mplcp_enum | 80 | 1,158 | 0.070 (0.070 to 0.072) | 128 (0) | 0 |

### randlp_t30_x4_m30_s0 (30 parameters)

| solver | regions | time ms | mplp_lex / solver | uniform: feasible (gaps) | hit-and-run gaps |
|---|---:|---:|---|---:|---:|
| mplp_lex | 589 | 1,714 | | 47 (0) | 0 |
| combinatorial | 589 | 1,719 | 1.009 (0.989 to 1.022) | 47 (0) | 0 |
| combinatorial_graph | 589 | 1,696 | 1.008 (0.997 to 1.046) | 47 (0) | 0 |
| geometric | 589 | 7,808 | 0.217 (0.215 to 0.222) | 47 (0) | 0 |
| mplcp_enum | 589 | 8,609 | 0.199 (0.197 to 0.206) | 47 (0) | 0 |
| graph | 589 | 9,854 | 0.178 (0.177 to 0.188) | 47 (0) | 0 |

## Region counts and what the coverage sample can show

* **Masses mpQPs:** `mplcp` returns 405 and 411 regions, the exact solvers 401 to 407, `parametric_daqp` 319 and 334 (21% and 19% fewer). The same pattern held at 12 to 16 parameters
  (`mplcp_goal_status_2.md`: `mplcp` 383, 393, 399 against 380, 390, 395 at masses6/7/8_N2). A hit-and-run sample of 2,000 feasible points found no gap for any solver, so the
  regions that separate the counts are thin (the walk does not land in them). `parametric_daqp` is known to miss thin regions on masses problems; here the sample does
  not show it either, so the only evidence that it is incomplete is its region count. Whether the extra `mplcp` regions (4 or more) are real is not decided by this measurement
  (5 and 7 undecided active sets are left).
* **rand_t30_x5_m15:** `combinatorial` returns 2,460 regions and 5 of 2,000 hit-and-run points lie in none, the only gap in the random mpQPs. `parametric_daqp` returns 9,667 against 9,670 on rand_t30_x5_m20 and 10,561 against 10,563 on rand_t20_x5_m20,
  with no sampled gap (3 and 2 regions short); `combinatorial` returns 10,562 on rand_t20_x5_m20.
* The coverage sample checks coverage only (a feasible point in some region); it does not compare the region law with the QP solution.

## How the picture changes from 16 to 20 to 30 parameters

At 12 to 16 parameters `mplcp` took 1.4x to 1.5x the time of the best other solver on the masses problems (`parametric_daqp` in each case: 1.51, 1.54 and 1.41x on masses6/7/8_N2, from `mplcp_goal_status_2.md`, a cross-run ratio). At 20
parameters it is level with `parametric_daqp` on masses10_N2 (0.92x), and at 30 it is ahead (0.74x on masses15_N2); against the best solver that returns the full set of regions
it is at 0.63x and 0.58x, because `parametric_daqp` returns 21% and 19% fewer regions there. `combinatorial`, `graph` and `combinatorial_graph`, whose counts are within 4 to 8 regions of `mplcp`'s, are slower than it by 1.6x to 2.3x at 20 and 1.7x to 2.3x at 30
(`geometric` by 53x and 83x). On the random mpQPs, the advantage grows with the parameter count: about 0.5x of every other solver at 20 parameters and 0.31x to 0.36x at 30
(`geometric` 0.10x to 0.19x), for 2,500 to 10,600 regions; the memory stays below 0.4 GB. The A/A pairs are within 0.97 to 1.03 and all effects
reported are far larger. For mpLP the picture is the reverse of mpQP on the masses problems: `mplp_lex` is 1.41x the time of `combinatorial` at 20 parameters and 1.19x at 30 (the gap narrows), and it is the fastest on the
random mpLP at 20 parameters (0.84x) and level at 30 (1.01x), where it was 1.4x to 1.6x slower than `combinatorial_graph` on the random mpLPs with 14 and 16 parameters
(`mplp_lex_14_16_params.md`). `graph` and `geometric` fall far behind on both (`graph` is out of memory on masses15inf_N1, and 0.013x on masses10inf_N1). The one correctness
finding is on masses15inf_N1, where all five solvers that finished leave 4.5% of feasible points uncovered, so no solver gives a complete answer there.

## Hand-off

Branch `highdim-20-30`, not merged. Open item: the shared gap on masses15inf_N1 (all solvers, 4.5% of feasible points) has not been traced; the first thing to try is the retry
ladder of `chebyshev_ball_from_or_cold` and the exact radius of the regions around a gap point (`bench/exact_regions.py`). Remote files are in `~/rpopt/highdim2030/` (`scr_out2`, `time_out`, `scr_out5`).

## Files

* Inputs: `bench/problems_highdim/{masses10_N2, masses15_N2, rand_t20_x5_m15_s0, rand_t20_x5_m20_s0, rand_t30_x5_m15_s0, rand_t30_x5_m20_s0}.json` (and `.model.json` for the masses),
  `bench/problems_lp_highdim/{masses10inf_N1, masses15inf_N1, randlp_t20_x4_m30_s0, randlp_t30_x4_m30_s0}.json`.
* Tools: `examples/gapcheck.rs` (hit-and-run sample and `mplcp_stats` line added), `bench/mpc_problems.py --highdim30`.
* Negishi: builds 45984441 and 45985392 (`hd_build`), screening arrays 45984514 and 45985484, timing array 45985631 (225 tasks), memory array 45988073.
