# Box-chain loops: cause of the low IPC and an exact fix (lever D of `mplcp_build_analysis.md`)

Base main `d62077a`. Code change: branch `box-loops-merge` (three commits on `d62077a`, `src/boxlp.rs` only; note `docs/review/changes/box-loops.md`).
Instrumentation and the rejected experiments: branch `box-loops` (cherry-picks of the `build-analysis-b` kdump capture and replay, a new `rows` kernel, hardware counter sets, tag `box-loops-padding-rejected`).
Serial, 1-CPU tasks on Negishi (AMD EPYC 7763), binaries built with the `profiling` profile (release optimisation plus line tables), `target-cpu=native` from `.cargo/config.toml`. Raw outputs and scripts: `mplcp_box_loops_raw/`.

## Answer

1. **Cause: three data-dependent branches in the box chain's pivot loop** (`optimise`, inlined in `box_chain_cut`). Callgrind's branch simulation on 300 replayed calls puts 46% (`pop_021`) and 40% (`rand_t10`) of all mispredicts of the call on three lines: the ratio-test filter `rjl < -1e-11` (25% and 19%), the skip `rjl != 0.0` in the R update (13% and 14%), and the choice of the leaving multiplier (8.5% and 6.6%). The outcome of each test is a property of the matrix entry (sign, exact zero), so no predictor can learn it across records. Hardware: 1.9k to 3.4k mispredicts per call, 5.6 to 5.9 per 1,000 instructions, IPC 2.6 to 2.7, in both `pop_021` and `rand_t10`.
2. **The "10 parameters are slower per instruction" finding (0.184 against 0.12 to 0.15 ns per Ir) is a sampling artifact.** The Ir came from callgrind on the first 300 captured records; the time was the mean of all 10,000. The first 300 records of `rand_t10` take 59.8 us on average, all 10,000 take 80.0 us (+34%). Matched, `rand_t10` costs 0.137 ns per Ir (hardware: 587 k instructions, 220 k cycles per call, IPC 2.67), the same as `pop_021` (347 k instructions, 131 k cycles, IPC 2.65). There is no 10-parameter effect to fix.
3. **Fix (exact):** the three branches are replaced by branch-free passes that keep every floating-point operation and its order (three commits below). Results are bit-identical on all replayed calls and on every gate set.
4. **Gain:** replayed box-chain call, first call, -20% (`pop_021`, `rand_t10`, `rand_t8`), -10% to -12% (`pop_054`, `pop_010`, `masses4_N4`); callgrind mispredicts of the call -33% to -44%, instructions +7% to +15%. Whole solve: `rand_t10` 0.931, `rand_t8` 0.933, `pop_021` 0.927 (A/A 1.000 to 1.003); full-solve mispredicts -11% to -17%, instructions +4% to +8%. The 2 to 3 ms problems (`pop_073`, `pop_054`) are below the timer's resolution.
5. **The row-test loops are not a separate lever.** On the replayed `rows` kernel the `lp_row_binds` LPs are 75% (`pop_021`) to 86% (`rand_t10`) of the instructions and 79% of the mispredicts; the rest (box test, point test, projection) is 47 k instructions per call on `pop_021`, about a seventh of one box-chain call. Nothing was changed there, and `lp_row_binds` was not touched.
6. **Tried and rejected: 4-wide vector updates with a padded row stride.** Callgrind instructions fell back to the base's, but the replay got slower than the branch-free scalar version (0.866 to 0.879 against 0.800 on `pop_021`, first call). Cause not found; kept as tag `box-loops-padding-rejected`.

## Method

* **Capture and replay.** `build-analysis-b`'s `kdump` capture and `kernel_replay` were cherry-picked onto `d62077a` (six commits, no conflicts). Added: a `rows` kernel (the per-row decision of the redundancy step, extracted from `lp_path` as `row_flags`, including its `lp_row_binds` LPs), `--hw-set k` (three sets of four perf events, so a set needs no multiplexing in principle) and counters that are enabled around the calls and read once. New captures of `mplcp` on `pop_021`, `pop_073`, `pop_054`, `pop_010`, `rand_t8_x5_m20_s1`, `rand_t10_x5_m20_s1` (`kdump_capture`, 6 one-CPU tasks); `masses4_N3`, `masses4_N4`, `masses5_N3` use the dumps of `build-analysis-b`. Calls kept per run: box chain 678, 22, 19, 35, 8,736, 10,000 (all calls on all but `rand_t10`, which has 14,848); rows the same.
* **Replay checks bit identity** of the whole output (lo, hi, 2n points, the seven `Stats` counters) for every record. One mismatch exists in the base itself: `pop_021` rows, 1 of 678 records (the replay does not restore the Farkas state of that `lp_row_binds` call); the rows kernel never calls the box chain, so the fixes cannot change it (it was not replayed again).
* **Paired replay timing.** One task per (dump, alternation); in a task every binary replays the dump once (all records, each record's first call timed after its inputs were read once; two more calls give `rep`, the minimum), in shuffled order; the same binary twice (`base2`, `base2b`) is the A/A pair. Ratios are computed inside a task, then the median is taken over 5 alternations (1 for the three `masses` dumps other than `masses4_N4`). `first` is what a solve pays (a new input each call); `rep` is the best of two repeats on the same input, where the predictor has learned that input's branches and the original code is favoured, so it is not used for conclusions.
* **Full-solve checks.** Gate and timing binaries are `d62077a` (`main0`) and `d62077a` plus the three boxlp commits (`fin`; `diff -rq` shows `src/boxlp.rs` as the only difference). Timing: one task per (problem, alternation); each task runs `main0`, `fin` and `main0` again (A/A) in shuffled order, `region_hash mplcp` `solve_s` per run, 1 solve per binary for the problems of 1 s or more, 5 to 40 for the short ones; mean per binary inside the task, ratio inside the task, median over tasks.
* **Nodes were busy** (load 60 to 110 at start). Judge medians; A/A ranges are in the tables.

## 1. Cause analysis

### Hardware counters per call (base, replay, all records of the dump)

The counters are scaled for multiplexing (`max_multiplex_scale` 4.0 to 4.2, so the PMU gave each of the four events a quarter of the time on these nodes); instruction counts agree with callgrind where the record sets agree (`pop_021`: 347 k against 345 k), so they are usable for the whole-pass ratios below; per-call sets with scale `inf` (the 19 to 35 record dumps) are not.

| dump | rows x cols (median) | cycles | instructions | IPC | branch mispredicts | per 1,000 instr | L1d reads | L1d read misses | first-call time (us) |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| `pop_021` | 33 x 7 | 131 k | 347 k | 2.65 | 1,929 | 5.6 | 118 k | 4.1 k (3.5%) | 45.0 |
| `rand_t8` | 35 x 8 | 137 k | 352 k | 2.58 | 2,323 | 6.6 | 144 k | 4.2 k (2.9%) | 52.8 |
| `rand_t10` | 40 x 10 | 220 k | 588 k | 2.67 | 3,402 | 5.8 | 223 k | 6.3 k (2.8%) | 81.3 |
| `pop_010` | 45 x 8 | 98 k | 344 k | 3.5 (scale 10, unreliable) | 2,113 | 6.1 | | | 57.5 |

The working set is small: R and E are m x n doubles each (1.8 KB at 33 x 7, 3.2 KB at 40 x 10, 5.2 KB at 82 x 8 for `masses4_N4`), W is n x n; under 12 KB in all cases against 32 KB of L1d. L1d misses are 3% of reads, and the last-level misses of callgrind's 300-record runs are 4.8 k of 112 M instructions: not memory bound. Cycles per instruction are the same at 7 and at 10 parameters.

### Which branches mispredict (callgrind `--branch-sim=yes`, 300 records, base `d62077a`)

Total mispredicts (simulated) for 300 calls: `pop_021` 972,797 (112.4 M instructions), `rand_t10` 1,334,039 (142.4 M). Hardware gives 1.9 k and 3.4 k per call; the simulation gives 3.2 k and 4.4 k, the same order. Lines of `src/boxlp.rs`:

| line (in `optimise`) | what it tests | mispredicts `pop_021` | share | mispredicts `rand_t10` | share |
|:--|:--|--:|--:|--:|--:|
| `if rjl < -1e-11` | ratio test: does row j block the pivot column | 242,802 | 25.0% | 254,478 | 19.1% |
| `if rjl != 0.0` | R update: skip rows with a zero entry in the pivot column | 126,103 | 13.0% | 190,931 | 14.3% |
| `if sc.y[i] < -1e-10 && (...)` | choice of the leaving multiplier | 82,861 | 8.5% | 88,456 | 6.6% |
| `if tt < bt - tol` | running minimum of the ratio test | 43,161 | 4.4% | 38,618 | 2.9% |
| `if wl != 0.0` and the W loop | W update | 36,300 | 3.7% | 57,000 | 4.3% |
| first three lines | | 451,766 | 46.4% | 533,865 | 40.0% |
| everything else (loop exits in `fill_w`, `fill_r`, `certify`, `init_state`, LU, the engine LP of `engine_bound`) | | 520,000 | 53.6% | 800,000 | 60.0% |

All three are entry-dependent: the sign of a column of R and the exact zeros of R (structural zeros of the data, which `pop_021` has many of) change at every pivot of every region. The loop-exit branches (7 to 10 iterations) are the rest; the hardware predictor learns them, callgrind's simple model does not, so the share of the three lines on real hardware is probably higher than the simulation says. At about 16 cycles per mispredict, 1.9 k to 3.4 k mispredicts per call are 24% to 25% of the cycles of a call.

The tight work is scalar: the rank-one update `x -= c * a` over n = 7 to 10 elements and its `zip` overhead are 36 M of the 112 M instructions on `pop_021` (the loop vectorizer does not enter its vector body below 8 or 16 elements, so the remainder loop runs). That is real work, not a stall.

### The 10-parameter anomaly

`mplcp_build_analysis_b.md` found 0.184 ns per Ir for the box chain on `rand_t10` against 0.134 on `pop_021`. Ir per call came from callgrind on the first 300 records of the dump, time from the mean over all 10,000. The records are reservoir slots filled in call order, so the first 300 are the first calls of the solve, which are cheaper:

| dump | records | mean first-call time, all (us) | mean, first 300 (us) | rows (mean, all / first 300) |
|:--|--:|--:|--:|:--|
| `rand_t10` | 10,000 | 80.0 | 59.8 | 39.7 / 39.6 |
| `pop_021` | 678 | 56.8 | 62.3 | 32.7 / 32.6 |

Same matrix sizes, 34% more time: the later regions need more pivots. With matched samples, `rand_t10` is 59.8 us / 437.7 k Ir = 0.137 ns per Ir, or 80.0 us / 588 k instructions = 0.136 ns per instruction (hardware count), against 0.130 for `pop_021`. The excess disappears.

### Row-test loops (`row_flags`, with its LPs)

Replay of the `rows` kernel (300 records, callgrind):

| dump | instructions | of them in `lp_row_binds` (LPs) | mispredicts | of them in `lp_row_binds` | LP calls per record |
|:--|--:|--:|--:|--:|--:|
| `pop_021` | 56.3 M | 42.3 M (75%) | 399,614 | 316,424 (79%) | 5.3 |
| `rand_t10` | 133.1 M | 114.8 M (86%) | 964,581 | 811,744 (84%) | 10.6 |
| `pop_073` | 8.9 M | not split | 43,997 | | |

The code in `row_flags` outside the LPs is 14 M instructions for 300 calls on `pop_021` (47 k per call, 14% of a box-chain call's 345 k) and costs about 5 us of the 20.5 us first-call time of the kernel. The only mispredicting lines are `box_max` (`a[k] > 0.0`, 19,893 of 399,614) and the point test; there is no tight loop with a data-dependent branch like the box chain's. The IPC of the "row test" phase reported by build-analysis-a is the LP engine's IPC inside `lp_row_binds`; it is lever B's code (`solver/`), not changed here.

## 2. Fixes

Each is its own commit on `box-loops-merge`; all keep, for every computed value, the same operations in the same order.

| commit | change | exactness argument |
|:--|:--|:--|
| `6bba588` | **Leaving multiplier**: a running minimum started at the threshold (`ymin = -1e-10`; `c = y[i] < ymin`; `ymin`, `li` selected with `c`) instead of `y[i] < -1e-10 && (li == MAX \|\| y[i] < y[li])`. Bland mode (smallest basis index) keeps its old loop. | With `li == MAX` the old test is `y[i] < -1e-10`; with `li` set, `y[li] < -1e-10` already holds, so the test is `y[i] < y[li]`; `ymin` is `-1e-10` then `y[li]`. First of equals wins in both. NaN compares false in both. |
| `74dc54e` | **Ratio test**: pass 1 writes the index of every row unconditionally and advances the count by `(R[j][li] < -1e-11) as usize` (no branch); pass 2 runs the old test (`tt = max(s_j, 0) / -R[j][li]`, `tt < bt - tol`, the Bland tie rule) over the listed rows in row order. | Same rows, same order, same divisions and comparisons; pass 1 only decides membership. |
| `706c90b` | **R update**: pass 1 does `s_j += bt * R[j][li]` for every row and lists the rows with `R[j][li] != 0` the same way; pass 2 does `c = R[j][li] / ali; R[j] -= c * alpha; R[j][li] = c` for the listed rows. | `s_j` is updated for all rows as before; the row updates are independent of each other (`alpha` is a copy), so doing them from a list changes no value. Rows with an exact zero are skipped as before (no signed-zero change). NaN is `!= 0` in both. |

Not changed: the W update (`wl != 0.0`, 3.7% to 4.3% of the mispredicts), `plan`, `init_state`, `fill_w` (LU), `certify`.

### Callgrind before and after (300 replayed records, branch simulation)

| dump | instructions base | fixed | change | mispredicts base | fixed | change |
|:--|--:|--:|--:|--:|--:|--:|
| `pop_021` | 112.4 M | 129.5 M | +15.1% | 972,797 | 541,889 | -44.3% |
| `rand_t10` | 142.4 M | 159.6 M | +12.1% | 1,334,039 | 825,093 | -38.2% |
| `pop_073` (22 records) | 11.9 M | 12.8 M | +7.0% | 76,771 | 51,731 | -32.6% |

The extra instructions are the second pass over the rows (about 10 per row at the ratio test and the R update). The lines of the three branches show 0 mispredicts afterwards; what remains is loop exits and the `tt < bt - tol` of the candidate rows (34,126). Line tables: `mplcp_box_loops_raw/lines_{base,fixed}_{pop_021,rand_t10}.txt`.

### Paired replay timing, box chain (`first` = a new input per call; 5 alternations, median)

| dump | calls | base first-call mean (us) | fixed / base, first | range | A/A first | fixed / base, rep (trained predictor) |
|:--|--:|--:|--:|:--|--:|--:|
| `pop_021` | 678 | 45.0 | **0.800** | 0.79 to 0.85 | 1.003 | 1.140 |
| `rand_t10` | 10,000 | 81.3 | **0.801** | 0.70 to 0.80 | 0.996 | 1.074 |
| `rand_t8` | 8,736 | 52.8 | **0.810** | 0.76 to 0.82 | 1.005 | 1.207 |
| `pop_073` | 22 | 44.7 | 0.810 | 0.78 to 1.38 | 1.108 | 1.053 |
| `pop_054` | 19 | 39.3 | 0.888 | 0.76 to 1.12 | 1.021 | 1.091 |
| `pop_010` | 35 | 57.5 | 0.900 | 0.87 to 0.96 | 0.993 | 1.215 |
| `masses4_N4` | 309 | 192.3 | 0.884 | 0.88 to 0.90 | 1.002 | 1.026 |
| `masses4_N3` (1 task) | | 154.6 | 0.866 | | 0.990 | 1.021 |
| `masses5_N3` (1 task) | | 297.7 | 0.918 | | 1.001 | 0.982 |

Bit identity: 0 mismatching records in every dump above, for the three binaries that contain the fixes and the base (`mismatch records: {}` in `replay_pair_table.md`). The `rep` column shows why `first` is the right measure: with the branches memorised the branchy original is faster than the two-pass code, which has 7% to 15% more instructions.

## 3. Gate: whole-solve results

### Bit identity (region_hash with sorted active sets; `walk_scale`)

| set | solver | problems | identical to `d62077a` |
|:--|:--|--:|:--|
| 157 plus `rand_t20/t30_x5_m15/m20_s0` | `mplcp` | 161 | 161 (hash line `regions, facet_rows, hash, sets` and the sorted-sets file) |
| the 157 | `combinatorial_graph` | 157 | 156; 1 did not finish in 560 s on either side |
| walk_scale variants (`ws50`: 30 row-scaled, 10 theta/budget1, 10 base on masses3_N6, masses4_N3, masses5_N3, pop_005, rand_t12) | `mplcp` | 50 | 50 (RESULT line without timing, sorted sets) |

`combinatorial_graph` calls `boxlp::engine_bound` only (unchanged); `box_chain_cut` has one caller, `lp_path` in `mplcp_build.rs`, so the graph gate is a check that nothing else moved.

### Paired timing of the whole solve (`region_hash mplcp`, `solve_s`)

| problem | parameters | base solve (s) | fixed / base median | range | A/A median | A/A range | tasks |
|:--|--:|--:|--:|:--|--:|:--|--:|
| `rand_t10_x5_m20_s1` | 10 | 3.332 | **0.931** | 0.921 to 0.943 | 1.003 | 0.995 to 1.030 | 7 |
| `rand_t8_x5_m20_s1` | 8 | 1.332 | **0.933** | 0.929 to 0.943 | 1.000 | 0.988 to 1.006 | 7 |
| `pop_021` | 7 | 0.090 | **0.927** | 0.880 to 1.434 | 1.002 | 0.996 to 1.320 | 9 |
| `pop_021` (second run, 20 solves per binary) | 7 | 0.0975 | 0.937 | 0.860 to 0.998 | 0.994 | 0.959 to 1.022 | 7 |
| `pop_010` | 8 | 0.0070 | 0.972 / 0.989 | 0.94 to 1.00 / 0.65 to 1.32 | 1.000 / 0.993 | | 9 / 7 |
| `pop_073` | 7 | 0.0030 | 1.000 / 0.968 | | 1.000 / 1.000 | | 9 / 7 |
| `pop_054` | 7 | 0.0020 | 1.000 / 1.000 | | 1.000 / 1.000 | | 9 / 7 |
| `masses4_N4` | 8 | 14.50 | 1.026 | 0.975 to 1.153 | 0.988 | 0.978 to 1.024 | 5 |

`pop_073` (3 ms) and `pop_054` (2 ms) are below the three-decimal `solve_s`; the ranges are timer quantisation, not signal. `masses4_N4` calls the box chain 309 times (0.4% of the solve), so no effect is expected and 5 tasks cannot resolve 2.6%.

### Callgrind, whole solve (`flame_solve mplcp`, branch simulation)

| problem | instructions base | fixed | change | mispredicts base | fixed | change |
|:--|--:|--:|--:|--:|--:|--:|
| `pop_021` | 690.3 M | 730.5 M | +5.8% | 6.66 M | 5.69 M | -14.5% |
| `rand_t8_x5_m20_s1` | 10,006 M | 10,765 M | +7.6% | 110.5 M | 92.2 M | -16.6% |
| `pop_073` | 18.03 M | 19.03 M | +5.5% | 185,138 | 160,759 | -13.2% |
| `pop_054` | 13.92 M | 14.62 M | +5.0% | 142,898 | 126,654 | -11.4% |
| `pop_010` | 52.66 M | 54.94 M | +4.3% | 444,858 | 390,758 | -12.2% |

On `pop_073` and `pop_054` the instructions and mispredicts move as on the larger problems; the wall-clock gain there is unresolved, not zero. Against the ceilings of `mplcp_build_analysis.md` (9% to 11% on `pop_073`, `pop_054`, `pop_010`; 7.3% of `rand_t10`): `rand_t10` reaches 6.9% (the ceiling was an estimate at the winner's IPC; the box chain is 28% of that solve and the fix removes about a fifth of its time), `rand_t8` and `pop_021` 6.7% and 7.3%.

## 4. What was tried and not kept

* **Padded stride and 4-wide updates** (tag `box-loops-padding-rejected`): rows of W and R padded to a multiple of 4 so that the rank-one updates run over whole chunks. Compiler-vectorised chunks (`new1`) and explicit AVX intrinsics (`new2`, mul then sub, no FMA, bit-identical) both replayed slower than the branch-free scalar version: first call `pop_021` 0.866 and 0.879, `rand_t10` 0.866 and 0.827, `rand_t8` 0.914 and 0.906, against 0.800, 0.801, 0.810; `rep` 1.06 to 1.37. Callgrind showed instructions back near the base (`pop_021` 132.3 M and 116.2 M, base 112.4 M) but 3 M to 8 M more data reads; the disassembly of `new1` shows the chunk loop vectorised four chunks at a time with a scalar remainder, which at 2 to 3 chunks per row always runs. Per-call setup of the chunk iterators (19.7 M instructions in `zip`) is the likely overhead for `new2`; not isolated. A version with pointer arithmetic and aligned storage was not tried.
* **`box_chain_cut` allocation, `plan`, `init_state`, LU**: each under 5% of the mispredicts or instructions of a call; not touched.

## 5. Remaining headroom

After the fix, the box chain runs 430 k to 530 k instructions per call (375 k to 475 k before) at a higher IPC. What is left in it is the scalar rank-one update of R and W (about a third of the instructions on `pop_021`), the LU/inverse in `fill_w` (about 5%), and the engine LP of `engine_bound` (309 of 678 calls on `pop_021` need it; 8% of instructions): none is a branch problem. A faster update needs a layout that lets the vector loop run at n = 7 to 10 without a remainder and without per-call iterator setup (see section 4).

## 6. Limits

* Replay `first` is measured after the inputs were read once and on a node with other jobs; ratios inside a task are reliable to about 3% (A/A 0.993 to 1.021 on the 5-alternation dumps; `pop_073` 1.108 with 22 records).
* Hardware counters: four events were multiplexed on one counter on these nodes (scale 4); totals over thousands of calls are consistent with callgrind, per-call sets of 19 to 35 records are not usable.
* Callgrind's predictor is a simple model; the line shares are an indication, the hardware mispredict counts are the arbiter for sizes.
* The whole-solve test of masses is not informative for this change (box chain 0.4% of the solve).
* Solve timing on the 2 to 3 ms problems is not resolved by `solve_s`.

## Files

* `mplcp_box_loops_raw/`: `replay_pair_table.md` (all paired replay ratios, including the two rejected variants), `solve_time_table_a.md`, `solve_time_table_b_short_problems.md` and the per-task `time_a/`, `time_b/` files, `gate_summary.txt`, `callgrind_full_solve_summaries.txt`, `lines_*` (per-line callgrind), `hw_base2/` (hardware counters), `scripts/` (build, capture, replay, pair, time, gate and callgrind scripts, analysis scripts).
* Job ids: builds 46065724, 46066252, 46066253, 46066278, 46067558, 46070484, 46070485; captures 46065818; replay and callgrind 46065819, 46066004, 46066503 to 46066505, 46068858, 46068859; paired replay 46066463, 46068858; gate 46071433; whole-solve timing 46071432, 46072296; whole-solve callgrind 46072297.
