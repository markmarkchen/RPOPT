# Scan elision for single facets of saturated regions, default on (branch `sat-fast-on`, base main `1198c246`)

`MPLCP_SATFAST` (bitmask, read once; default 1; 0 disables; bit 1 = audit; bit 2 = count `satfast_stats`, which audit also does). Re-implementation of the earlier `sat-fast` work (tag `sat-fast-49d2c517`, `bench/results/mplcp_sat_fast.md`) on current main, with the items of the Fable reviews. Scripts: `bench/sat_fast_on/`; raw data: `bench/results/mplcp_sat_fast_on_raw/`.

## Answer

1. **Exact.** `region_hash` and sorted active sets identical to main on 163 programs and 50 walk variants, at the default and at audit (426 tasks per label, none missing). Audit: 0 assertions over 7,924,557 elided facets (163 programs) and 1,905,371 (50 variants). Refusals (fall back to the full scan): own row 28,860 + 20,490, multiplier row 608 + 763, offset guard 0 + 313,857 (the theta variants).
2. **Faster on some problems, within noise or about 1% slower on a few.** 26 problems, release, 1-CPU tasks with an A/A copy, 11 alternations (31 on the five named below). Median of the problem medians 0.995 (A/A 0.9995); below 1 on 18 problems, above on 8 (sign test p = 0.076; A/A p = 0.56). 11 problems have a Wilcoxon p of 0.01 or less: 8 faster (pop_010 0.943, pop_073 0.966, pop_054 0.965, pop_009 0.994, pop_059 0.991, pop_021 0.993, pop_004 0.993, pop_005 0.994) and 3 slower (pop_081 1.010, pop_075 1.009, pop_014 1.005). dinv_N8, whose earlier 1.007 was one 1 us quantum at 0.142 ms, is now 1.001 (p = 0.78, 31 alternations, nanosecond timer).
3. **Instructions** (`hw_profile`, 3 tasks, per solve, main to branch; A/A 1.000): pop_010 46.40 M to 42.36 M, ratio 0.913 (cycles 0.938); pop_014 3.112 M to 3.070 M, ratio 0.987 (cycles 1.000). On pop_014 the instructions fall but the time does not: the removed scan is a short, predictable loop.
4. **Tests** (targeted mplcp suite, 43 tests): 41 passed, 0 failed, 2 ignored. `tests/mplcp_sat_fast.rs` has three: off/on/audit on pop_010, pop_014, pop_009; theta:1e3 on pop_014 (the guard refuses facets, regions unchanged, audit clean); and the small-gradient rule (`has_tiny_row` unit cases, and a row scaled by 1e-9, regions unchanged). The full CI was not run.

## What changed (`src/algorithms/mplcp.rs`, `src/utils.rs`, `src/mpqp_utils.rs`, `src/algorithms/mplcp_build.rs`)

* `satfast()` / `set_satfast(mask)` / `satfast_stats()`; `SATFAST_BMAX` = 1e2.
* `expand_candidates`: `sat_region` (switch on, `|A| = nx`) and, per facet, `elide` = inactive-constraint facet of such a region with `facet_single[k]`, not the certificate audit.
* `adjacent(.., elide)`: the full row scan is the function `adj_scan` (one copy). With `elide`, a prelude tests the facet's own row with the scan's expression (`vanish_row_g`) and the multiplier rows; `zrows = [c]`, `gam`, `gn`, `rowsc` are filled for them only. The full scan runs instead when |b| (unit normal offset) exceeds 1e2, the own row does not vanish, or a multiplier row vanishes or is in the gap band. It also runs before the walk, so the walk sees main's state. Census builds never elide. Counters are updated only when bit 1 or 2 is set (the first version did two to three atomic adds per offered facet at the default).
* **Small-gradient rows** (review, exactness): the "identically zero" branch of `vanish_row_gk` (`own <= ZTOL * rds`) is not a proportionality test, so a kept slack row with an unnormalised gradient norm in [1e-8, 1e-6) can vanish on any facet, and a dropped zero row with a small offset (`|f| <= 1e-6 unit`) likewise. `utils::has_tiny_row` detects both and the builders (`mplcp_build.rs`, `mpqp_utils.rs`) then set `dropped_zero`, which clears every single-facet flag of the region, so it takes the full scan (index-first uses the same flags and also stands down). A first version cleared the flags for every row of norm below 1e-6, including dropped zero rows with a large offset (their law is far from zero and cannot vanish); that cut the elided facets from 7.9 M to 6.3 M on the 163 programs and the gains with them, so the dropped case is limited to small offsets.
* Audit (`MPLCP_SATFAST=2`): on every elided facet the full scan runs first and is kept, the prelude runs, and the vanishing rows, `gam` of the facet row and every multiplier row, `gn` and `rowsc` of the facet row are asserted bit-equal; the run then continues on the full scan.
* `examples/alg_time.rs` prints the median in ms with six decimals (was three); `region_hash` and `walk_scale` print the counters when `MPLCP_SATFAST` is set.

## Why no audit may call `adjacent` twice

A first audit compared the whole result of an elided call with a full call. It failed on 7 tasks, but two consecutive full-scan calls on the same facet also differ there. The cause is the walk's DAQP filter, whose adaptive pause window (`DQ_WS`, the thread-local `DqState`) changes with every call, so the Across probes and the Chebyshev centres of a later call are not those of an earlier one. The elision cannot change the walk (the deferred scan restores main's state first), so the audit checks the quantities the elision replaces, directly, and never repeats a call.

## Timing

Release `alg_time` of main (1198c246 plus the six-decimal print) and of the branch, labels main, main#2 (A/A), branch, shuffled per task, one task per (problem, alternation); ratio within a task; median and exact two-sided Wilcoxon signed-rank (midranks for tied |differences|, zero differences dropped) over alternations. Problems: five former losers, groups A and C of `gs7_groups.csv`, 8 of group B. All solve in under 5 s, so none needed the per-pair split. Alternations ran on the nodes listed below.

| problem | group | alts | A/A median (range) | A/A p | sat-fast / main median (range) | p (Wilcoxon) |
|---|---|--:|---|--:|---|--:|
| pop_009 * | A | 11 | 1.004 (0.998 to 1.020) | 0.0186 | 0.994 (0.989 to 0.998) | 0.0010 |
| pop_014 * | A | 31 | 1.001 (0.976 to 1.029) | 0.6807 | 1.005 (0.981 to 1.025) | 0.0086 |
| pop_059 * | A | 11 | 1.000 (0.984 to 1.013) | 0.8984 | 0.991 (0.986 to 1.001) | 0.0029 |
| pop_010 * | B | 31 | 1.000 (0.859 to 1.026) | 0.5967 | 0.943 (0.816 to 0.958) | 0.0000 |
| pop_021 * | B | 11 | 1.003 (0.992 to 1.012) | 1.0000 | 0.993 (0.987 to 1.003) | 0.0029 |
| masses2_N4 | A | 11 | 0.999 (0.964 to 1.020) | 0.7002 | 0.983 (0.970 to 1.066) | 0.0537 |
| pop_008 | A | 11 | 1.000 (0.991 to 1.013) | 0.9658 | 0.998 (0.992 to 1.008) | 0.5195 |
| pop_012 | A | 11 | 0.999 (0.989 to 1.017) | 0.7646 | 1.000 (0.972 to 1.012) | 0.8311 |
| pop_043 | A | 11 | 0.999 (0.980 to 1.020) | 0.7646 | 1.001 (0.977 to 1.016) | 0.7646 |
| pop_075 | A | 11 | 0.999 (0.993 to 1.003) | 0.3652 | 1.009 (1.004 to 1.017) | 0.0010 |
| pop_083 | A | 11 | 1.002 (0.985 to 1.009) | 0.7646 | 0.995 (0.957 to 1.025) | 0.1748 |
| pop_005 | B | 11 | 1.001 (0.997 to 1.012) | 0.1230 | 0.994 (0.980 to 1.003) | 0.0098 |
| pop_017 | B | 11 | 0.997 (0.944 to 1.023) | 0.2061 | 0.979 (0.943 to 1.037) | 0.0830 |
| pop_049 | B | 11 | 0.998 (0.957 to 1.006) | 0.5771 | 0.989 (0.979 to 1.004) | 0.0137 |
| pop_080 | B | 11 | 0.999 (0.995 to 1.004) | 0.4131 | 1.006 (0.992 to 1.011) | 0.0537 |
| pop_084 | B | 11 | 1.003 (0.987 to 1.058) | 0.4131 | 1.004 (0.988 to 1.014) | 0.4131 |
| pop_098 | B | 11 | 1.000 (0.997 to 1.012) | 0.2402 | 0.995 (0.950 to 1.006) | 0.0674 |
| rand_t10_x5_m20_s0 | B | 11 | 0.998 (0.982 to 1.016) | 0.3203 | 0.995 (0.987 to 1.009) | 0.0244 |
| rand_t6_x6_m24_s0 | B | 11 | 0.991 (0.942 to 1.050) | 0.3203 | 0.993 (0.972 to 1.033) | 0.4131 |
| dinv_N8 | C | 31 | 0.997 (0.843 to 1.055) | 0.1526 | 1.001 (0.842 to 1.207) | 0.7838 |
| pop_004 | C | 11 | 0.998 (0.988 to 1.007) | 0.0420 | 0.993 (0.975 to 1.001) | 0.0029 |
| pop_054 | C | 11 | 1.001 (0.996 to 1.028) | 0.4131 | 0.965 (0.962 to 0.977) | 0.0010 |
| pop_068 | C | 11 | 1.000 (0.992 to 1.005) | 0.4131 | 0.999 (0.989 to 1.003) | 0.0674 |
| pop_073 | C | 31 | 1.000 (0.983 to 1.008) | 0.9375 | 0.966 (0.948 to 1.005) | 0.0000 |
| pop_081 | C | 31 | 1.002 (0.973 to 1.023) | 0.3779 | 1.010 (0.977 to 1.038) | 0.0001 |
| pop_085 | C | 11 | 0.999 (0.923 to 1.003) | 0.1230 | 0.997 (0.920 to 1.010) | 0.1475 |

* former loser.

A/A: 26 problems, median of the problem medians 0.9995, below 1 on 15, above 1 on 11, sign test p 0.5572
sat-fast / main: 26 problems, median of the problem medians 0.9950, below 1 on 18, above 1 on 8, sign test p 0.07552
group loser (5 problems): median ratio 0.9931, A/A 1.0011
group A (6 problems): median ratio 0.9992, A/A 0.9989
group B (8 problems): median ratio 0.9944, A/A 0.9985
group C (7 problems): median ratio 0.9968, A/A 0.9995

Nodes per problem:
  pop_009: a002 a004
  pop_014: a002 a007 a020 a036
  pop_059: a014
  pop_010: a019 a021 a032
  pop_021: a004 a021
  masses2_N4: a023 a050
  pop_008: a023
  pop_012: a039 a044 a047 a050
  pop_043: a009 a020 a023
  pop_075: a039 a050
  pop_083: a011 a032 a037 a044
  pop_005: a004 a039 a040 a043
  pop_017: a007
  pop_049: a002
  pop_080: a002 a007 a014
  pop_084: a004 a013
  pop_098: a007
  rand_t10_x5_m20_s0: a036 a037
  rand_t6_x6_m24_s0: a013 a014
  dinv_N8: a009 a012 a025 a033 a036
  pop_004: a019
  pop_054: a025
  pop_068: a019 a025
  pop_073: a009 a012 a025 a029
  pop_081: a009 a017 a020 a021 a022 a031 a034 a037 a050
  pop_085: a019 a020

## Caveats

* The effect is small: median 0.995, a sign test of p = 0.076 over 26 problems, and three problems about 1% slower. The clear gains are pop_010 (nx = 1), pop_073, pop_054.
* Instruction counts are from 3 tasks each.
* Not run: the full CI.
