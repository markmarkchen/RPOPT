# Where serial mplcp still spends instructions and time against its winners: second callgrind flame (diag2-flame)

Measurement only, no solver change. Base a6a7e48 (main). The flame binary is `examples/flame_solve.rs` of the tree 7605629 (a6a7e48 plus the `fb_diag` port, which is compiled out without the feature), profile `profiling` (fat LTO, line tables), one solve per run, no warm-up. The first flame is `mplcp_flame.md` (base cc65f45); the failed-build census of the same round is `mplcp_failed_builds_2.md`. Branch `diag2-flame` holds the instrumentation; only these results merge.

## Answer

1. **In instructions (Ir) the picture of the first flame has changed.** mplcp executes 1.00 (pop_054), 1.04 (pop_073), 1.12 (pop_021), 0.885 (pop_017 against `parametric_daqp`), 0.91 (rand_t8_x5_m20_s1), 0.86 (rand_t10_x5_m20_s1), 1.12 (masses4_N4) and 1.22 (masses5_N3) of its winner's instructions. At the first flame the three problems measured were 1.54, 1.29 and 1.56. Two things moved: mplcp's own count fell (pop_021 816 to 722 M, rand_t8 12.6 to 11.2 G), and the winners' count rose (combinatorial_graph 530 to 645 M on pop_021 and 9.8 to 12.3 G on rand_t8; combinatorial 52.5 to 74.3 G on masses5_N3; the cause was not isolated: the LP layer changed with lp-cert2 and audit-lp, and the rise is in `rev::iterate`, the same simplex loop mplcp uses).
2. **perf-box shows.** `box_chain_cut` costs 351 k Ir per call on pop_021 (was 448 k, -22%) and 428 k on rand_t8 (was 620 k, -31%); its share of mplcp's instructions fell from 37% and 43% to 33% and 33%. The chain is still a third of mplcp's instructions at 7 to 10 parameters.
3. **Instructions do not explain the time gap on the 6 to 10 parameter problems that still lose.** The measured time ratio (goal status 4) exceeds the Ir ratio by a factor of 1.13 (pop_054), 1.12 (pop_073), 1.11 (pop_021), 1.16 (pop_017), 1.22 (rand_t10), 1.05 (rand_t8). A cache and branch-predictor simulation (callgrind `--cache-sim --branch-sim`) moves the estimated cycle ratio by only 2 to 3 points from the Ir ratio, so the extra time is not modelled cache or branch misses either (section "Time against instructions"). rand_t10 is the sharpest case: 14% fewer instructions, 5.5% more time.
4. **masses4_N4 and masses5_N3 lose by one function: `lex_lemke`.** Its inclusive cost is 23.4 G Ir (12.5%) and 14.1 G (15.5%), against a total excess of 20.3 G and 16.7 G over combinatorial. Without it mplcp would execute 0.98 and 1.03 of combinatorial's instructions. The function is the probe of the Case-2 facet walk (`Nbr::Across`); it was called 3 times on masses5_N3 and 0 times on masses4_N4 at the first flame and at f3a0307, and 1,428 and 4,017 times now; only 5 and 46 of those probes became candidate builds (a build, built or refused). A bisect puts the jump in commit e3fac37 (audit-lp: the Farkas acceptance of `lp_small`). On the wall clock it takes 12.6% (masses5_N3), 10.7% (masses4_N4), and 28.2% and 28.1% of masses4_N5 and masses5_N4. Details in the section on the long-horizon masses problems.
5. **Remaining excess elsewhere is Chebyshev LPs in `build_region`** on the 8 and 10 parameter masses (19.0 G against 4.6 G on masses4_N4, 7.7 G against 1.5 G on masses5_N3), the DAQP emptiness test on rand (13.1% of rand_t8 Ir, 7.6% of rand_t10), and per-instruction cost of the chain and neighbour code (finding 3).

## Method

* **Callgrind 3.22, Ir only** (`--tool=callgrind`), exactly as in the first flame; the extra simulation runs add `--cache-sim=yes --branch-sim=yes`. perf is not on the nodes. `callgrind_annotate` self and inclusive reports, the caller trees (call counts) and, for the simulation runs, one self report per event.
* **Binary.** `flame_solve`, md5 `d2230b2c...`, built by job 46045007 (`df_build`, singleton, node-local `/tmp/$USER-df-<jobid>`, `timeout 20m cargo build --profile profiling`, sources extracted with `tar -m`), copied to `/scratch/negishi/hsuhsing/diag2f/bin/`. System allocator (glibc malloc), as in the timing builds.
* **Runs.** Array 46045387, 16 one-CPU tasks (1900 MB, `RAYON_NUM_THREADS=1`), one `valgrind` run each: mplcp against the winner of goal status 4 on pop_021, pop_073, pop_054 (winner `combinatorial_graph`), rand_t8_x5_m20_s1 and rand_t10_x5_m20_s1 (`combinatorial_graph`), pop_017 (`parametric_daqp`), masses4_N4 and masses5_N3 (`combinatorial`, the complete-partition reference; `parametric_daqp` misses thin regions there). Region counts agree between mplcp and its winner except pop_017 (4,142 against 4,106, the known `parametric_daqp` misses) and masses5_N3 (5,273 against 5,077). Simulation array 46046652, 8 tasks (pop_021, pop_017, rand_t8, rand_t10, each pair).
* **Groups.** The tables sum the self cost of every function by name prefix (fragments of the same function in std files go to the function): `LP engine` = `solver::lp*`, `box chain` = `boxlp`, `mplcp.rs` = `algorithms::mplcp*` including `build_region`, `lex_lemke`, `adjacent`, `rank1_*`, `Tab::flush`; `DAQP` = `pdaqp`. Percentages are of each program's total. Inclusive costs take the largest fragment of a function.
* **Raw files.** `mplcp_flame_2_raw/` holds the gzipped self and inclusive reports of the 16 runs, the simulation reports, the aggregation scripts, and the `fb_diag` outputs. Caller trees stay on Negishi in `/scratch/negishi/hsuhsing/diag2f/out/*.tree.txt`.

## Totals and the gap in each group

The first table is the gap in each group as a percentage of the winner's total Ir; a column sums to the total row. The LP engine is negative everywhere (mplcp solves fewer and cheaper LPs); the chain and the neighbour code are positive.

| mplcp minus winner, % of the winner total Ir | pop_054 | pop_073 | pop_021 | pop_017 | rand_t8_x5_m20_s1 | rand_t10_x5_m20_s1 | masses4_N4 | masses5_N3 |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| LP engine | -44.8 | -45.1 | -45.1 | -33.0 | -59.4 | -56.7 | -8.4 | -8.5 |
| box chain | +24.4 | +26.1 | +28.5 | +20.5 | +22.5 | +19.6 | +0.2 | +2.9 |
| mplcp.rs (neighbours, rank-1, lex_lemke, tableau) | +21.2 | +23.0 | +25.2 | +17.4 | +17.9 | +14.5 | +21.8 | +25.4 |
| DAQP (mplcp emptiness test, or the winner) | +0.0 | +0.1 | +2.7 | -16.3 | +10.5 | +6.0 | +0.9 | +0.0 |
| allocator, memcpy, memset | -0.8 | -0.6 | +0.4 | +0.1 | -0.3 | +1.3 | +1.0 | +2.0 |
| other | -0.2 | -0.0 | +0.1 | -0.1 | -0.1 | +1.7 | -3.3 | +0.4 |
| **total** | **-0.0** | **+3.6** | **+11.9** | **-11.5** | **-8.8** | **-13.8** | **+12.2** | **+22.4** |

Instruction totals (inclusive), M:

| totals (M Ir) | pop_054 | pop_073 | pop_021 | pop_017 | rand_t8_x5_m20_s1 | rand_t10_x5_m20_s1 | masses4_N4 | masses5_N3 |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| mplcp | 15 | 19 | 722 | 3,686 | 11,242 | 30,138 | 186,593 | 90,919 |
| winner | 15 | 18 | 645 | 4,165 | 12,333 | 34,944 | 166,281 | 74,259 |
| ratio | 1.000 | 1.036 | 1.119 | 0.885 | 0.912 | 0.862 | 1.122 | 1.224 |

The same split by item, inclusive Ir in millions and as a share of that solver's total (`-` = the winner has no such function or it is below the report threshold):

| item (inclusive Ir, M; share of the solver total) | pop_054 | pop_073 | pop_021 | pop_017 | rand_t8_x5_m20_s1 | rand_t10_x5_m20_s1 | masses4_N4 | masses5_N3 |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| box_chain_cut, mplcp | 4 (30.6%) | 6 (31.3%) | 238 (33.0%) | 1,070 (29.0%) | 3,735 (33.2%) | 10,228 (33.9%) | - | 5,328 (5.9%) |
| adjacent, mplcp | 3 (18.2%) | 4 (19.5%) | 234 (32.4%) | 797 (21.6%) | 3,724 (33.1%) | 8,869 (29.4%) | 16,471 (8.8%) | 7,604 (8.4%) |
| rank1_inner, mplcp | 1 (6.5%) | 1 (7.2%) | 190 (26.4%) | 565 (15.3%) | 3,327 (29.6%) | 7,980 (26.5%) | 8,971 (4.8%) | 5,052 (5.6%) |
| daqp empty test, mplcp | - | - | 20 (2.8%) | - | 1,474 (13.1%) | 2,277 (7.6%) | 1,936 (1.0%) | - |
| lex_lemke, mplcp | - | - | - | - | - | - | 23,372 (12.5%) | 14,068 (15.5%) |
| chebyshev_ball, mplcp | 0 (1.2%) | 0 (1.4%) | 76 (10.5%) | 237 (6.4%) | 539 (4.8%) | 2,421 (8.0%) | 19,038 (10.2%) | 7,659 (8.4%) |
| chebyshev_ball, winner | - | - | - | - | - | - | 4,643 (2.8%) | 1,470 (2.0%) |
| lp_point_from, mplcp | 1 (4.0%) | 1 (3.8%) | 36 (5.0%) | 216 (5.8%) | 645 (5.7%) | 1,790 (5.9%) | 26,152 (14.0%) | 10,395 (11.4%) |
| lp_row_binds, mplcp | 2 (10.7%) | 3 (13.5%) | 107 (14.9%) | 851 (23.1%) | 1,708 (15.2%) | 6,032 (20.0%) | 46,378 (24.9%) | 23,053 (25.4%) |
| lp_row_binds, winner | 2 (10.6%) | 3 (14.0%) | 108 (16.7%) | 838 (20.1%) | 1,723 (14.0%) | 3,611 (10.3%) | 45,611 (27.4%) | 20,684 (27.9%) |
| engine_bound, mplcp | 1 (3.9%) | 1 (3.7%) | 29 (4.0%) | 105 (2.8%) | 458 (4.1%) | 1,682 (5.6%) | 46,122 (24.7%) | 24,047 (26.4%) |
| engine_bound, winner | 8 (52.0%) | 10 (52.6%) | 378 (58.5%) | 1,747 (41.9%) | 7,782 (63.1%) | 25,689 (73.5%) | 46,225 (27.8%) | 29,924 (40.3%) |
| lp_flags, mplcp | 0 (2.9%) | 0 (2.5%) | - | - | - | - | 92,855 (49.8%) | 36,967 (40.7%) |
| lp_flags, winner | 10 (65.7%) | 13 (69.8%) | 505 (78.3%) | 2,709 (65.0%) | 9,761 (79.1%) | 29,860 (85.5%) | 93,267 (56.1%) | 51,169 (68.9%) |
| build_region, mplcp | 8 (57.0%) | 11 (60.2%) | 461 (63.9%) | 2,740 (74.3%) | 7,158 (63.7%) | 20,630 (68.5%) | 141,088 (75.6%) | 67,684 (74.4%) |
| expand_candidates, mplcp | 3 (19.0%) | 4 (20.3%) | 237 (32.9%) | 822 (22.3%) | 3,768 (33.5%) | 8,955 (29.7%) | 42,112 (22.6%) | 22,296 (24.5%) |
| rev::run (LP solves), mplcp | 4 (28.7%) | 5 (29.2%) | 239 (33.1%) | 1,348 (36.6%) | 3,243 (28.8%) | 11,567 (38.4%) | 129,378 (69.3%) | 60,329 (66.4%) |
| rev::run (LP solves), winner | 11 (74.1%) | 14 (75.9%) | 533 (82.6%) | 2,742 (65.8%) | 10,619 (86.1%) | 31,528 (90.2%) | 138,636 (83.4%) | 64,590 (87.0%) |

## Time against instructions

Time ratios are goal status 4 (ratio (1) for the pop and rand problems, ratio (2), the complete-partition reference, for the masses). `time / Ir` is the factor by which the time ratio exceeds the instruction ratio.

| problem | winner | Ir ratio | time ratio | time / Ir |
|:--|:--|--:|--:|--:|
| pop_054 | combinatorial_graph | 1.000 | 1.129 | 1.13 |
| pop_073 | combinatorial_graph | 1.036 | 1.163 | 1.12 |
| pop_021 | combinatorial_graph | 1.119 | 1.238 | 1.11 |
| pop_017 | parametric_daqp | 0.885 | 1.031 | 1.16 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 0.912 | 0.953 | 1.05 |
| rand_t10_x5_m20_s1 | combinatorial_graph | 0.862 | 1.055 | 1.22 |
| masses4_N4 | combinatorial | 1.122 | 1.180 | 1.05 |
| masses5_N3 | combinatorial | 1.224 | 1.246 | 1.02 |

The winners spend 66 to 93% of their instructions in the LP engine, mostly `rev::iterate`, a dense loop with the const-generic dimension that the compiler vectorises (one counted instruction does several floating-point operations). mplcp's chain and neighbour code is made of short scalar loops (n = 7 to 10) and branches, so an instruction there costs more time. That is the likely cause of `time / Ir` above 1, but it is an inference: callgrind counts instructions, and neither cache misses nor branch mispredictions explain it (next table).

### Cache and branch simulation (callgrind model)

Model: callgrind's default (D1 and LL sized from the host, simple predictor); `est. cycles` = Ir + 10 (L1 misses) + 100 (LL misses) + 10 (conditional mispredictions) + 20 (indirect mispredictions), callgrind's own formula.

| problem | solver | Ir (M) | data refs (M) | D1 misses (M) | LL misses (M) | cond. branches (M) | cond. mispredicted (M) | indirect mispredicted | est. cycles (M) | est. cycles / Ir |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | mplcp | 722 | 201 | 1.12 | 0.081 | 103 | 6.79 (6.58%) | 0.036 | 810 | 1.122 |
| pop_021 | combinatorial_graph | 645 | 166 | 0.59 | 0.042 | 73 | 5.30 (7.27%) | 0.025 | 709 | 1.099 |
| pop_017 | mplcp | 3,686 | 970 | 6.63 | 0.441 | 528 | 36.02 (6.83%) | 0.237 | 4,162 | 1.129 |
| pop_017 | parametric_daqp | 4,165 | 1,040 | 3.81 | 0.243 | 508 | 37.20 (7.32%) | 0.181 | 4,603 | 1.105 |
| rand_t8_x5_m20_s1 | mplcp | 11,242 | 3,201 | 15.86 | 0.796 | 1,665 | 108.66 (6.53%) | 0.496 | 12,577 | 1.119 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 12,333 | 3,140 | 9.47 | 0.483 | 1,263 | 92.02 (7.29%) | 0.628 | 13,409 | 1.087 |
| rand_t10_x5_m20_s1 | mplcp | 30,138 | 8,654 | 37.06 | 1.644 | 4,223 | 241.50 (5.72%) | 0.784 | 33,103 | 1.098 |
| rand_t10_x5_m20_s1 | combinatorial_graph | 34,944 | 9,627 | 19.43 | 1.041 | 3,183 | 212.99 (6.69%) | 0.482 | 37,382 | 1.070 |

| problem | Ir ratio mplcp/winner | est. cycle ratio | measured time ratio (goal status 4) | D1 miss ratio | branch mispredict ratio |
|:--|--:|--:|--:|--:|--:|
| pop_021 | 1.119 | 1.143 | 1.238 | 1.90 | 1.28 |
| pop_017 | 0.885 | 0.904 | 1.031 | 1.74 | 0.97 |
| rand_t8_x5_m20_s1 | 0.912 | 0.938 | 0.953 | 1.67 | 1.18 |
| rand_t10_x5_m20_s1 | 0.862 | 0.886 | 1.055 | 1.91 | 1.13 |

#### pop_021: share of D1 misses, LL misses and conditional mispredictions by group

| group | mplcp Ir | D1 miss | LL miss | branch miss | combinatorial_graph Ir | D1 miss | LL miss | branch miss |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| LP engine (solver::lp*) | 33.1% | 5.1% | 0.1% | 27.9% | 82.2% | 6.6% | 0.1% | 71.2% |
| box chain (boxlp) | 27.4% | 2.3% | 0.0% | 26.4% | 2.2% | 0.0% | 0.0% | 2.5% |
| mplcp.rs (search, neighbours, rank-1, law) | 22.5% | 24.8% | 0.9% | 19.2% | 0.0% | 0.0% | 0.0% | 0.0% |
| utils / mpqp_utils | 4.2% | 0.4% | 0.0% | 5.6% | 5.8% | 5.3% | 0.0% | 11.3% |
| allocator (libc) | 3.8% | 18.3% | 3.3% | 7.4% | 4.7% | 21.4% | 4.0% | 8.6% |
| memcpy/memset | 1.7% | 34.5% | 81.5% | 1.9% | 1.0% | 30.3% | 60.6% | 1.1% |
| DAQP / parametric_daqp | 2.4% | 0.1% | 0.0% | 3.3% | 0.0% | 0.0% | 0.0% | 0.0% |

#### pop_017: share of D1 misses, LL misses and conditional mispredictions by group

| group | mplcp Ir | D1 miss | LL miss | branch miss | parametric_daqp Ir | D1 miss | LL miss | branch miss |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| LP engine (solver::lp*) | 36.8% | 4.8% | 0.0% | 26.6% | 65.6% | 4.5% | 0.0% | 47.6% |
| box chain (boxlp) | 25.1% | 2.3% | 0.0% | 23.1% | 1.7% | 0.0% | 0.0% | 1.7% |
| mplcp.rs (search, neighbours, rank-1, law) | 19.7% | 32.8% | 14.4% | 18.1% | 0.0% | 0.0% | 0.0% | 0.0% |
| DAQP / parametric_daqp | 0.3% | 0.0% | 0.0% | 0.5% | 16.6% | 10.6% | 0.9% | 22.3% |
| utils / mpqp_utils | 7.6% | 0.1% | 0.0% | 13.9% | 8.3% | 3.8% | 0.0% | 17.7% |
| allocator (libc) | 4.1% | 16.7% | 3.3% | 7.8% | 3.7% | 19.5% | 5.5% | 6.1% |
| memcpy/memset | 1.3% | 28.6% | 73.1% | 1.6% | 0.9% | 26.2% | 53.4% | 1.3% |

#### rand_t8_x5_m20_s1: share of D1 misses, LL misses and conditional mispredictions by group

| group | mplcp Ir | D1 miss | LL miss | branch miss | combinatorial_graph Ir | D1 miss | LL miss | branch miss |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| LP engine (solver::lp*) | 28.9% | 3.6% | 0.0% | 21.1% | 85.7% | 6.4% | 0.0% | 75.8% |
| box chain (boxlp) | 26.7% | 2.6% | 0.0% | 27.2% | 1.8% | 0.0% | 0.0% | 2.3% |
| mplcp.rs (search, neighbours, rank-1, law) | 19.7% | 25.3% | 2.7% | 17.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| DAQP / parametric_daqp | 11.6% | 0.6% | 0.0% | 14.7% | 0.0% | 0.0% | 0.0% | 0.0% |
| utils / mpqp_utils | 3.2% | 0.4% | 0.0% | 4.4% | 3.9% | 5.5% | 0.0% | 8.9% |
| allocator (libc) | 2.9% | 17.2% | 2.9% | 5.5% | 3.6% | 23.3% | 5.5% | 7.1% |
| memcpy/memset | 2.0% | 34.5% | 84.2% | 1.7% | 1.1% | 29.9% | 74.3% | 0.8% |

#### rand_t10_x5_m20_s1: share of D1 misses, LL misses and conditional mispredictions by group

| group | mplcp Ir | D1 miss | LL miss | branch miss | combinatorial_graph Ir | D1 miss | LL miss | branch miss |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| LP engine (solver::lp*) | 38.3% | 5.4% | 0.0% | 27.9% | 89.8% | 6.1% | 0.0% | 80.1% |
| box chain (boxlp) | 24.6% | 3.4% | 3.8% | 27.8% | 1.6% | 0.1% | 0.0% | 2.1% |
| mplcp.rs (search, neighbours, rank-1, law) | 16.8% | 24.5% | 2.1% | 14.5% | 0.0% | 0.0% | 0.0% | 0.0% |
| utils / mpqp_utils | 3.4% | 1.0% | 0.0% | 4.9% | 3.2% | 5.2% | 0.0% | 8.1% |
| DAQP / parametric_daqp | 6.9% | 0.2% | 0.0% | 9.2% | 0.0% | 0.0% | 0.0% | 0.0% |
| allocator (libc) | 3.0% | 16.7% | 2.8% | 6.2% | 2.3% | 22.0% | 3.1% | 5.7% |
| memcpy/memset | 2.0% | 34.7% | 86.6% | 1.4% | 0.8% | 34.8% | 84.0% | 0.8% |

Reading: mplcp misses L1 1.7 to 1.9 times as often as its winner (tableau copies, rank-one scratch, `memcpy`; 53 to 87% of all LL misses of both solvers are in `memcpy`/`memset`, i.e. large copies), and its misprediction count is 0.97 to 1.28 times. But the L1 miss rate is below 0.7% of data references and the misprediction rate is 5.7 to 7.3% for both solvers, so the model adds only 2 to 3% to the instruction gap, where the measured time gap is 5 to 22% larger. The model does not see store-to-load stalls, dependent floating-point chains (the rank-one update is a chain over n elements), SIMD width, or frequency. The conclusion is only negative: cache and branch effects, as callgrind models them, are not the missing 5 to 22%.

## What changed since the first flame

Inclusive Ir in millions (one solve each; first flame base cc65f45, this flame a6a7e48).

| problem | item | first flame | now | change |
|:--|:--|--:|--:|--:|
| pop_021 | mplcp total | 816 | 722 | -11.5% |
| pop_021 | `box_chain_cut` (per call) | 304 (448 k) | 238 (351 k) | -22% |
| pop_021 | `adjacent` | 292 | 234 | -20% |
| pop_021 | LP solves (`rev::run`) | 199 | 239 | +20% |
| pop_021 | Chebyshev (`chebyshev_ball`) | 76 | 76 | 0 |
| pop_021 | combinatorial_graph total | 530 | 645 | +22% |
| rand_t8 | mplcp total | 12,640 | 11,242 | -11.1% |
| rand_t8 | `box_chain_cut` (per call) | 5,413 (620 k) | 3,735 (428 k) | -31% |
| rand_t8 | `adjacent` | 4,032 | 3,724 | -8% |
| rand_t8 | LP solves | 2,440 | 3,243 | +33% |
| rand_t8 | DAQP emptiness test | 1,223 | 1,474 | +21% |
| rand_t8 | combinatorial_graph total | 9,833 | 12,333 | +25% |
| masses5_N3 | mplcp total | 82,095 | 90,919 | +10.7% |
| masses5_N3 | `chebyshev_ball` | 19,392 | 7,659 | -60% |
| masses5_N3 | `box_chain_cut` | 5,561 | 5,328 | -4% |
| masses5_N3 | `adjacent` | 6,400 | 7,604 | +19% |
| masses5_N3 | `expand_candidates` (includes `adjacent`, `lex_lemke`) | 6,454 | 22,296 | +15,842 |
| masses5_N3 | `lex_lemke` (calls) | 3.4 (3) | 14,068 (1,428) | x 4,100 |
| masses5_N3 | combinatorial total | 52,499 | 74,259 | +41% |

* **perf-box, rank1-cost, layer 1:** the chain and the neighbour search are 8 to 31% cheaper per call, as perf-box's own measurement (-9.2% and -17.8% of total Ir on pop_021 and rand_t8) predicted; here the totals fell 11.5% and 11.1% (the same two changes plus rank1-cost's flat member loop).
* **facet-pair at 0.85:** the cold Chebyshev LPs of masses5_N3 fell from 19.4 G to 7.7 G (-60%), so the first flame's hot spot 5 (the one lever it named for the 10-parameter loss) is mostly gone. What is left (7.7 G, 8.4% of mplcp) is still 5 times the winner's.
* **LP engine:** `rev::run` grew in mplcp on the pop and rand problems (+20% and +33% of its first-flame value) and far more in the winners (combinatorial_graph and combinatorial +22% to +41% in total Ir). The call counts are the same as before (combinatorial on masses5_N3: 401,915 `rev::iterate` calls against 401,101 at the first flame, 155 k Ir per call against 110 k; mplcp 382,264 calls against 390,999, 152 k against 157 k). Not attributed; it is outside mplcp.
* **lp-cert2 and audit-lp:** see the `lex_lemke` finding below; this is the one change since the first flame that costs mplcp a function worth 10% to 28% of a solve.

## Why `combinatorial_graph` wins the small pop problems (pop_021, pop_073, pop_054)

The question was what it does cheaper, per region and per solve, with the fixed per-solve cost separated.

| problem | regions | solver | total Ir (M) | json + Program::new | initial_region | Plcp::new | per-region Ir (M) = (total - fixed) / regions |
|:--|--:|:--|--:|--:|--:|--:|--:|
| pop_054 | 20 | mplcp | 14.52 | 1.44 | 0.62 | 0.39 | 0.604 |
| pop_054 | 20 | combinatorial_graph | 14.52 | 1.44 | 0.00 | 0.00 | 0.654 |
| pop_073 | 23 | mplcp | 18.78 | 1.39 | 0.68 | 0.48 | 0.706 |
| pop_073 | 23 | combinatorial_graph | 18.13 | 1.39 | 0.00 | 0.00 | 0.728 |
| pop_021 | 679 | mplcp | 721.71 | 0.00 | 0.00 | 0.00 | 1.063 |
| pop_021 | 679 | combinatorial_graph | 645.06 | 0.00 | 0.00 | 0.00 | 0.950 |

(`json + Program::new` is shared by both solvers; at pop_021 it is below the report threshold. `initial_region` and `Plcp::new` are mplcp's own per-solve setup.)

* **Per solve (fixed).** Parsing the problem and building the `MpProgram` cost 1.4 M Ir in both solvers, 10% of a 14.5 M Ir solve. mplcp's own setup (`initial_region`, `Plcp::new`) adds 1.0 to 1.2 M Ir: 7% of pop_054, 6% of pop_073, 0.15% of pop_021. So a fixed cost exists but is 6 to 7% of Ir on the two 20-region problems and nothing beyond 100 regions.
* **Per region.** On the 20-region and 23-region problems mplcp needs *fewer* instructions per region than `combinatorial_graph` (0.60 against 0.65 M and 0.71 against 0.73 M): the two totals are equal (14.52 M each on pop_054; 18.8 against 18.1 M on pop_073). On pop_021 mplcp needs 1.06 M per region against 0.95 M.
* **So what is cheaper in the winner, on pop_021.** `combinatorial_graph` spends 82% of its Ir in the LP engine, mostly `lp_flags` (505 M, 78%) with `engine_bound` (378 M: the LPs that bound each region's box). mplcp replaces most of those with its own code: `box_chain_cut` (238 M) takes the box bound, `adjacent` (234 M, of which `rank1_inner` 190 M) finds the neighbours, and the LP engine falls from 530 to 239 M. The exchange is -291 M (LP) against +184 M (box chain) and +163 M (mplcp.rs neighbour and law code), +17 M DAQP: net +77 M (+12%). The neighbour search plus the chain costs 0.35 M per region more than the LPs it saves, and that is the Ir gap.
* **The time gap is larger than the Ir gap on all three** (1.13, 1.16, 1.24 against Ir 1.00, 1.04, 1.12). On pop_054 and pop_073 the instruction counts differ by 0 and 4% while the times differ by 13% and 16%; at 1.3 to 2 ms per solve the non-instruction part is what separates them. Candidates that callgrind cannot see and that scale with the solve rather than with the region count: first-touch page faults and allocator growth of mplcp's larger working set (it allocates tableau, chain and `Seen` structures that the winner does not), and the cost of cold instruction cache for a larger code path. None was measured here; the timing teammate (diag2-ledger) has the wall-clock side.

## Why the long-horizon masses still lose to `combinatorial`

masses4_N3, masses4_N4 and masses5_N3 lose by 1.14, 1.18 and 1.25 to `combinatorial` (complete-partition reference), while masses4_N5 and masses5_N4 gained most from layer 1 and facet-pair. Facts from `mplcp_failed_builds_2.md` (same five problems, current main) and from this flame:

* **The failed-build mix does not separate them.** After facet-pair the no-region candidates are 7.6% (masses4_N3), 12.0% (masses4_N4), 7.7% (masses5_N3), 12.6% (masses4_N5) and 11.7% (masses5_N4) of the solve; the final classes (Empty 3.7 to 6.9%, Thin 2.5 to 3.2%, Undecided 0.1 to 2.0%, Singular 0.1 to 0.9%) and the generators are alike. N5 and N4 gained most because they had the most to lose: 33.5% and 45.3% of the solve before, so layer 1 and facet-pair removed 21 and 34 points of it; the three that still lose had little failed-build time to remove.
* **What differs is the instruction mix of the successful path.** The winner is `combinatorial` (not `graph`): its enumeration is LP-bound (93% of its Ir in the LP engine) and costs 166 G (masses4_N4) and 74 G (masses5_N3). mplcp executes 187 G and 91 G. The excess (20.3 G and 16.7 G, self cost by group) is, for masses4_N4 and masses5_N3: `lex_lemke` +21.8 G and +14.1 G; the rest of mplcp.rs (`adjacent` 4.0 G and 1.8 G, `Tab::flush` 2.2 G and 0.5 G, `build_region` own code 2.6 G and 1.0 G, rank-1 and law code) +14.4 G and +4.8 G; Chebyshev LPs of built regions (inside the LP engine line) +14.4 G and +6.2 G; box chain +0.3 G and +2.1 G; allocation and `memcpy` +1.5 G each; and the LPs mplcp does not solve, -28.4 G and -12.5 G; all other lines -1.9 G and +0.5 G.
* **`lex_lemke` is that difference.** Calls, wall share and yield (from `fb_diag`, gate profile):

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| regions | 2,954 | 16,343 | 5,273 | 68,286 | 44,263 |
| `lex_lemke` calls | 327 | 4,017 | 1,428 | 41,799 | 38,703 |
| of them returned a basis | 280 | 3,186 | 1,143 | 33,107 | 29,415 |
| probe candidates that reached a build | 7 | 46 | 5 | 481 | 350 |
| wall time in `lex_lemke` | 1.2% | 10.7% | 12.6% | 28.2% | 28.1% |
| Ir share (callgrind, inclusive) | | 12.5% | 15.5% | | |
| walks that stopped on a cycle | 109 | 1,364 | 476 | 14,480 | 13,258 |

  The probe is the fallback of the Case-2 walk: when a walk cycles, `expand_candidates` solves a lexicographic Lemke at a point just across the facet (`Nbr::Across`, `mplcp.rs` near 5680) and rebuilds the neighbour from that basis. Between 0.4% and 2.5% of the bases become a candidate build; the rest are found again through other facets (they are in `Seen`; inferred from the counters, the drop point was not instrumented). Per call it costs 0.5 to 1.3 ms.
* **A bisect puts the jump in e3fac37.** `lex_lemke` calls and cycle stops on masses4_N4 / masses5_N3 (instrumented gate builds, job 46049006, 46049570): f3a0307 0 / 3; 2f61a6b (rank1-cost) 0 / 3; ed5a1e9 (lp-cert2) 0 / 3; 6e0eec4 and b8e532f (facet-pair, fp-frac) 0 / 3; e3fac37 (audit-lp: "Farkas acceptance in lp_small, LP-derived box...") 4,020 / 1,425 calls and 1,365 / 475 cycle stops; 1d91c1d, b821fce and a6a7e48 the same. e3fac37 touches `lp_small::certificate_revised` (now `farkas_accept`: a certificate the old tolerances accepted is Undecided if the rigorous bound refuses it), `lp_core.rs`, `lp.rs`, `lp_rev.rs` and `mplp_lex.rs`, not `mplcp.rs`; region counts rose by one on both problems (16,342 to 16,343 on masses4_N4), as in goal status 4. The mechanism (LP verdicts of the walk's facet LPs becoming Undecided, so the walk cycles) is inferred from the diff and the counters, not traced.
* **Ceiling.** Dropping all `lex_lemke` time would leave mplcp at about 0.98 and 1.03 of `combinatorial`'s instructions on masses4_N4 and masses5_N3 (time ratios 1.180 and 1.246 times 0.893 and 0.874, i.e. about 1.05 and 1.09, if the wall share is the time share). The lever is not "drop the probe" (it is the completeness fallback of the walk; 5 to 326 regions per problem were built from a probe, and whether other facets would find them was not tested), but to avoid calling it where the answer is already known, or to make the call cheaper, or to repair the LP verdict that sends the walk there.

## Remaining levers, ranked by measured ceiling

Ceilings are upper bounds on the share removed from the solve; Ir shares are callgrind, wall shares are `fb_diag` (gate profile). None was tried.

| rank | lever | where | ceiling | evidence |
|--:|:--|:--|:--|:--|
| 1 | Avoid or cheapen the walk's Lemke probes (or restore the LP verdicts that stopped the walk before audit-lp) | masses4_N3 to masses5_N4 (8 to 10 parameters, long horizons) | 1.2% (masses4_N3), 10.7 to 12.5% (masses4_N4), 12.6 to 15.5% (masses5_N3), 28% (masses4_N5, masses5_N4) | `lex_lemke` timing and Ir; only 0.4 to 2.5% of probes produce a build |
| 2 | Cycles per instruction in the chain and neighbour code (column-major or padded `R` for the ratio test, const-generic `n`, fewer short loops) | pop_021, pop_017, rand_t10, pop_054, pop_073 | up to 9.6% (pop_021), 14% (pop_017), 18% (rand_t10), 4% (rand_t8) of mplcp's time if its instructions ran at the winner's rate (`1 - Ir ratio / time ratio`); not reachable in full | time / Ir table; the cache model does not explain it |
| 3 | Chebyshev LPs of built regions (`chebyshev_ball` from `build_region`) | masses4_N4, masses5_N3, rand_t10 | 7.7% and 6.8% of Ir (the excess over the winner's Chebyshev), 8.0% of rand_t10 in total | 19.0 G against 4.6 G; 7.7 G against 1.5 G |
| 4 | The DAQP emptiness test | rand_t8, rand_t10, pop_021 | 13.1%, 7.6%, 2.8% of Ir; `mplcp_infeas_proof.md` measured that never pausing the test saves at most 0.35 to 1.9%; whether dropping it saves more was not measured | `daqp_certainly_empty` inclusive |
| 5 | Allocation, `memcpy` and `memset` | all | at most 2% (excess over the winner: -0.8 to +2.0 points of Ir; 2.7 to 6.9% of mplcp's Ir in total) | group table |
| 6 | mplcp's per-solve setup (`initial_region`, `Plcp::new`) | sub-2 ms problems (pop_054, pop_073, pop_009, pop_014) | 6 to 7% of Ir at 20 regions, nothing above 100 regions | fixed-cost table |

## Limits

* Ir is not time (finding 3 measures how far apart they are); the simulation is a model of caches and branch prediction, not the hardware (no counters on the nodes).
* One solve per problem and solver; callgrind totals are exact for that run.
* `lex_lemke` wall shares come from the gate profile with the `fb_diag` recording on loaded nodes (a001 load 72 to 75, a004 load 50); the Ir shares come from the release-like `profiling` build. They agree within 1 to 3 points on masses4_N4 and masses5_N3.
* The probe yield (0.4 to 2.5%) counts probe candidates that reached a build; candidates dropped earlier as already seen are inferred, not counted.
* The attribution of the rise of the winners' instructions (+22 to +41%) is open.
