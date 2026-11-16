# perf-box: low-overhead fixes in the box chain (flame items 1, 2, 7; item 6 tried and dropped)

Branch `perf-box` from main `c537117`. Source: `bench/results/mplcp_flame.md`. No algorithm change: every floating-point operation
runs in the same order, so results are unchanged by construction; `region_hash` (floats at 1e-9) is equal on 161 of 161 (below). Measurements: `bench/results/mplcp_perf_box.md`.

## What changed

| file | change |
|:--|:--|
| `src/boxlp.rs` `optimise` | Rank-one updates of R, W and y use `chunks_exact_mut(n)` and `zip` against one `alpha` slice (no per-element bounds checks); the ratio test reads column `li` with `chunks_exact(n).zip(s)`; `alpha` is one `copy_from_slice`. The tolerance `1e-12 * (1 + min(bt, 1e300))` is kept in a variable and refreshed only when `bt` changes (the same value the old code recomputed per row). |
| `src/boxlp.rs` `box_chain_cut` | Points are returned as one flat `Vec<f64>` of 2n x n (NaN for an objective the box cut left out), not `Vec<Vec<f64>>`. `BoxPts` is now `(Vec<f64>, Vec<f64>, Vec<f64>)`. `order`, `gaps` and a `got` flag vector live in the thread-local `Scr`; `known` is a stack array. |
| `src/boxlp.rs` `init_state`, `fill_w`, `fill_r` | Gram-Schmidt basis is one flat buffer in `Scr` (was `Vec<Vec<f64>>` plus a `to_vec` per tight row); `fill_w` reuses the matrix, LU buffers and solve vectors of `Scr` (signature is now `fill_w(e, sc)`); `fill_r` uses `zip`. |
| `src/linalg.rs` | Added `Lu::new_with` (caller-owned buffers), `Lu::into_bufs`, `Lu::solve_into`. `Lu::new` and `Lu::solve` call them; the arithmetic is unchanged. |
| `src/algorithms/mplcp_build.rs` | The flat points feed `boxflat` directly (`pts.clone()`); the row-binding test loops over `chunks_exact(nt)`, skipping NaN points. |
| `src/boxdiag.rs`, `src/census_diag.rs` | Diagnostics (features `radius_split`, `lp_census`) convert with the new `boxlp::unflatten`. `cargo check --examples` passes with `radius_split,box118_diag` and with `lp_census`. |

Not touched: `plan` (it runs only from 10 parameters, not on the 6 to 10 parameter losers), `pdaqp.rs`, `mplcp.rs`.

## Item 6 (DAQP) was tried and removed

`Rows::dot_rows` over `step_by(stride)` and a split-borrow `ldl_add` cost 72 M Ir more on `rand_t8_x5_m20_s1` (`ldl_add`
370.6 M to 442.8 M, +0.7% of the total). The column access is strided, so `zip` against a stepped iterator is dearer than two
checked loads. `Daqp::run` self was unchanged (823.6 M). The workspace is already reused across calls (`DQ_WS`), so the
`calloc`s the flame report suspected are not from DAQP. The change was reverted; `pdaqp.rs` is identical to main. A real fix
needs a different layout (rows of M stored contiguously for the Gram products), which is a design change.

## Results (details in `bench/results/mplcp_perf_box.md`)

| gate | result |
|:--|:--|
| Identical (1e-9 hash; same operations by construction) | `region_hash` (regions, facet rows, active sets, 1e-9 float values) equal on 161 of 161 problems: the 157 problems and `rand_t20/t30_x5_m15/m20_s0`. |
| Callgrind Ir | `pop_021` 816.5 M to 741.7 M (-9.2%); `rand_t8_x5_m20_s1` 12,689 M to 10,433 M (-17.8%). `box_chain_cut` inclusive: 302.5 M to 236.8 M (-21.7%) and 5,388 M to 3,262 M (-39.5%). Allocator functions: -9.6 M and -135 M. |
| Paired serial timing (median of 5 tasks) | `rand_t10_x6_m18_s0` 0.917, `rand_t8_x5_m20_s1` 0.919, `rand_t12_x5_m20_s0` 0.892, `pop_017` 0.966, `pop_021` 0.969, `masses4_N3` 0.952, small problems 0.976 to 1.000; A/A medians 0.996 to 1.019. |
| Tests | `box_cut` 1/1, `pdaqp` 2/2, lib `engine_bound` 1/1 pass. `box_118` has one test, ignored in the default tier (slow); the hash gate covers it. No full suite. |

## Reading the timings

Nodes were busy (load 10 to 113 on 128 cores); individual tasks swing (A/A ranges up to 0.84 to 1.14 on `masses4_N3`, one
outlier at 2.4 on `pop_001` and `rand_t10_x6_m18_s0`), so judge the medians. The timer prints 3 decimals, so `pop_021` (98 ms)
resolves 1%. Time ratios on the 7 to 8 parameter problems (0.92 to 0.97) are close to the Ir ratios (0.82 to 0.91 total); the
time gain is smaller than the instruction gain, as expected when part of what was removed was cheap, well-predicted work.
Binaries are the `profiling` profile (release plus line tables, same optimisation) so one build serves hash, timing and callgrind.

## For the reviewer

- Why the flat return is safe: `got[j]` replaces `pts[j].is_empty()` for `lo`/`hi`; callers test `v[0].is_nan()`. A real point
  with NaN in coordinate 0 would be read as left out, as `shared_start` already did on the flat buffer.
- Extra memory: none beyond the scratch (a few kB per thread).
- Not done (belongs to other items): `facet_polytope`, `adjacent`, `null_basis`, cold Chebyshev LPs.
