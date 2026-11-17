# box-loops: branch-free pivot passes in the box chain

Branch `box-loops-merge` (three commits on main `d62077a`, `src/boxlp.rs` only). Source: lever D of `bench/results/mplcp_build_analysis.md`.
Measurements and cause analysis: `bench/results/mplcp_box_loops.md`. No algorithm change: every floating-point operation of every computed value runs in the same order.

## What changed

| commit | change in `optimise` (`src/boxlp.rs`) |
|:--|:--|
| `6bba588` | Leaving multiplier: a running minimum started at the threshold `-1e-10`, selected without a data-dependent branch. Bland mode keeps its old loop. |
| `74dc54e` | Ratio test: pass 1 collects the indices of the rows with `R[j][li] < -1e-11` (index written unconditionally, count advanced by the comparison); pass 2 runs the old tests over those rows in row order. New scratch field `Scr::cand`. |
| `706c90b` | R update: pass 1 does `s_j += bt * R[j][li]` for every row and collects the rows with `R[j][li] != 0`; pass 2 does the rank-one update of those rows. |

Not changed: the W update, `plan`, `init_state`, `fill_w`, `certify`, `lp_row_binds`, `mpqp_utils.rs`, `mplcp_build.rs`.

## Why

On replayed box-chain calls the ratio-test filter, the zero skip of the R update and the leaving-multiplier choice are 46% (`pop_021`) and 40% (`rand_t10`) of the callgrind-simulated branch mispredicts; hardware shows 5.6 to 5.9 mispredicts per 1,000 instructions at IPC 2.65. The tests depend on the sign and exact zeros of matrix entries, which change at every pivot, so the predictor cannot learn them.

## Exactness

* Same rows, same order, same divisions and comparisons; pass 1 of the ratio test only decides membership. Rows with an exact zero in the pivot column are skipped as before, so no signed zero changes; NaN behaves as before in all three tests.
* Replay (`kernel_replay`, bit comparison of lo, hi, the 2n points and the seven `Stats` counters): 0 mismatches on 6 captured runs of `mplcp` (box calls 678, 22, 19, 35, 8,736, 10,000) and 3 `masses` dumps.
* `region_hash` (hash line and sorted active sets): 161 of 161 identical for `mplcp` (the 157 plus `rand_t20/t30_x5_m15/m20_s0`); `combinatorial_graph` 156 of 157 identical, 1 did not finish on either side; `walk_scale` 50 of 50 variants identical.

## Results

| measure | result |
|:--|:--|
| replayed box call, first call (median of 5 paired tasks, A/A 0.996 to 1.021) | `pop_021` 0.800, `rand_t10` 0.801, `rand_t8` 0.810, `pop_054` 0.888, `pop_010` 0.900, `masses4_N4` 0.884 |
| whole solve, paired (A/A 1.000 to 1.003) | `rand_t10` 0.931, `rand_t8` 0.933, `pop_021` 0.927; the 2 to 3 ms problems are below the timer resolution; `masses4_N4` (box chain 0.4% of the solve) not resolved |
| callgrind, whole solve | instructions +4% to +8%, simulated mispredicts -11% to -17% (5 problems) |

## For the reviewer

* Pass 1 of the ratio test and of the R update both write `cand[nc]` before the count is known; `cand` has at least `rows` entries (resized in the ratio test) and the count never exceeds the row index, so the write is in bounds. The R-update pass reuses the buffer after the ratio test has finished with it.
* The replay costs: instructions are 7% to 15% higher (second pass); the gain is entirely in mispredicts. With a trained predictor (the same input replayed) the old code is faster; in a solve every call has new inputs, which the `first` column and the whole-solve timings measure.
* A padded-stride AVX version of the rank-one updates was slower and is not in this branch (tag `box-loops-padding-rejected` on branch `box-loops`).
* The kdump capture and replay (including a new `rows` kernel) live on branch `box-loops`, off by default behind feature `kdump`; they are not part of this change.


## Review (Fable, merge after doc fixes)

Exactness holds by reading in all three commits (ties, NaN, entries at the threshold, -0.0), the `cand` buffer cannot overflow or be read stale and is per thread, and Bland mode keeps the old loop. Applied at merge: the ratio-test commit is `74dc54e` on `box-loops-merge` (`053759b` is its twin on `box-loops`); the 0.184 ns claim in the build analysis now points here; README line. Notes: the branch-free gain depends on LLVM emitting selects for `if c { yi } else { ymin }` and `nc += cond as usize` (measured on rustc 1.92 with the gate's flags); a toolchain change could bring the branches back, which costs speed, not correctness. masses4_N4 whole solve 1.026 (A/A 0.988, range 0.975 to 1.153, 5 tasks) is unresolved; its 309 captured box-chain calls are below the 10,000-record reservoir cap, so they are the full count and the box chain is 0.4% of that solve. The per-call figures of section 5 (375k to 475k) include the replay harness; the kernel-only figures elsewhere are 345k and 437.7k.
