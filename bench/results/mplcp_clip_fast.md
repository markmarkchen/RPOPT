# mplcp vertex clip: cheaper, same output (branch clip-fast)

Base: main 8a583f20. Scripts: `bench/clip_fast/`; raw data: `bench/clip_fast/raw_time/` (121 paired tasks), `raw_hw/` (9 hw_profile tasks).

## Change (`clip_n` / `clip_body`, `src/algorithms/mplcp_build.rs`)

1. **Duplicate scan over the on-plane vertices only** (switch `MPLCP_CLIP_FAST` bit 0, default on). The original scan visits index `idx` when `idx >= kept || ntight[idx] & rbit != 0`. A kept vertex's bit set is fixed during the scan, because the only write is `|= bits` (which contains `rbit`) on a vertex that already had it. So the visited indices are the kept vertices with the plane's bit, then every new vertex, in increasing order. A list `onp` of exactly those indices is built while the kept vertices are copied and extended when a new vertex is pushed. Same vertices tested in the same order with the same distance code, so the first match, the pushed vertices, the tight masks and `*work` are unchanged. Bit 0 off runs the original scan.
2. Hash key built once per row (lookup and insert shared one `[i64; 7]`).
3. Row slice `a[..N]` taken once per row (`&[f64; N]`), not per dot product; the dot product keeps the same summation order (`s = 0; s += a[k]*x[k]`), so every value is bit-identical. Applied in the classification loop and the final smin loop. `dotn` removed.
4. Classification and kept-copy loops iterate with zips (no bounds checks); `pts[u]`, `tight[u]` hoisted out of the inner `w` loop.

No arithmetic or its order changed. The dominant cost left is the distance work and the pair loop, which are untouched.

## Verify mode (`MPLCP_CLIP_FAST` bit 1, value 3)

Both scans bump the census counters, so those count double in verify mode. A unit test (`clip_fast_scan_equals_original_scan`) runs both scans through `clip_body` on the unit cube in CI.

Runs the original scan on fresh buffers beside the fast one in every `clip_n` call and asserts bitwise: output flags and vertex list, the `*work` counter, the final vertex array and tight masks. It ran over all 163 programs plus the 50 walk variants (release build): no assertion fired.

## Gate (release, 1-CPU tasks, main vs branch vs verify)

- region_hash programs: 163 of 163 sets and region_hash identical (main vs br, main vs verify).
- walk-scale variants: 50 of 50 sets identical (br and verify).

## Instructions per solve (hw_profile, 3 alternations, A/A 1.000)

| problem | main | clip-fast | ratio |
|---|---|---|---|
| pop_014 | 3.487 M | 3.222 M | 0.924 |
| pop_059 | 9.592 M | 8.905 M | 0.928 |
| pop_009 | 13.793 M | 12.642 M | 0.917 |

(`instructions` of counter group A divided by 20 reps.) The cut is 7% to 8%, well above the 2% stop line. Branches drop about 16% (2.35 M to 1.97 M per solve on pop_009).

## Timing (release, paired 1-CPU tasks, 11 alternations, shuffled order, median ratio, min..max)

| problem | A/A | clip-fast / main |
|---|---|---|
| pop_014 | 1.005 (0.993..1.017) | 0.913 (0.904..0.938) |
| pop_059 | 1.002 (0.995..1.005) | 0.939 (0.919..0.972) |
| pop_009 | 0.999 (0.978..1.010) | 0.942 (0.920..0.952) |
| pop_083 | 0.999 (0.989..1.330) | 0.906 (0.890..1.072) |
| pop_012 | 1.001 (0.839..1.091) | 0.900 (0.799..0.906) |
| pop_075 | 1.000 (0.990..1.010) | 0.922 (0.910..0.928) |
| pop_008 | 0.995 (0.969..1.035) | 0.924 (0.913..0.949) |
| pop_043 | 1.016 (0.917..1.051) | 0.967 (0.870..1.006) |
| masses2_N4 | 1.000 (0.996..1.027) | 0.957 (0.949..0.982) |
| pop_017 (control) | 1.001 (0.992..1.014) | 0.997 (0.988..1.011) |
| rand_t8_x5_m20_s1 (control) | 0.999 (0.989..1.007) | 0.999 (0.986..1.018) |

Median over the nine clip problems 0.924 (A/A 1.000); controls 0.998. Estimate only (standing ratio times the measured ratio, not re-timed against the other solvers): pop_014 1.145 goes to about 1.05, pop_059 1.095 to about 1.03, pop_009 1.069 to about 1.01: pop_009 and pop_059 are close to 1 and pop_014 stays above (targets for pop_009, pop_059, pop_014 were 6.7%, 8.8%, 12.8%; gained 5.8%, 6.1%, 8.7%). Nodes: a001 to a042 (18 nodes), load not controlled; A/A max excursions on pop_083, pop_012 and pop_043 are node noise, judge by medians.

## Tests (private 8-CPU gate-profile build, 1 task per test)

40 tests in 14 integration binaries (mplcp_rows, mplcp_certificate, mplcp_tableau_law, duplicate_rows, presolve, weakly_active, scale_tol, mplcp_chain_skip, mplcp_search_cut, mplcp_facet_pair, mplcp_guard_frac, mplcp_undecided, box_cut, box_118) plus boxlp lib tests: 38 passed, 0 failed, 2 ignored. No test targets the clip alone; `clip_n` is covered through the region builds above.

## Not touched

`mpqp_utils::clip_flags` (shared, 1% to 2% of the solve).
