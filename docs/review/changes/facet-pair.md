# facet-pair: a certificate that skips both Chebyshev LPs for flat candidates

Branch `facet-pair` from main `67ee914`. Evidence: `bench/results/mplcp_failed_builds.md` (builds without a region take 33.5% and 45.3% of the serial solve on `masses4_N5` and `masses5_N4`, 96% of it in the warm and cold Chebyshev LPs; 70% and 85% of the refused calls carry the parent facet row and its exact opposite). Results: `bench/results/mplcp_facet_pair.md`. MAP rows touched: 6, 3c, switches. Serial only.

**Status after review (branch `facet-pair-fix`):** the certificate is on by default at fraction 0.1 (review: `docs/review/reviews/facet-pair.md`); `COLD_SKIP` is removed; the counters count in the check modes 2 and 3 only. The sections below describe the branch as measured (switch off by default at 0916cda; timings set the switch through the environment).

## What changed

| file | item | what |
|:--|:--|:--|
| `mplcp_build.rs` | `THIN_RADIUS` | the builder's thinness constant (1e-8), now named; the warm filter and the cold test use it (same values) |
| | `pair_bound`, `build_region` | after the start point and before the warm LP: for the parent facet normal a, the rows near +a and near -a are paired; bound `b` below; `b <= THIN_RADIUS * FP_FRAC` skips both LPs |
| | outcome of a certified call | active-set law: `Empty` (as the LP rule). Tableau law: `Thin`, retry class 3 (`flat_or_infeasible`), so the v3 retry with the active-set law decides (finding 29 kept) |
| | `FACET_PAIR` (u8) | 0 off, 1 on (default since facet-pair-fix), 2 check (certificate computed, LPs run, outcomes counted), 3 check with every near-opposite pair (O(rows^2), diagnostic) |
| | `FP_FRAC` | fires at `b <= 0.85 * THIN_RADIUS` (default 0.85 since fp-frac, 0.1 before; see section 3) |
| `mplcp.rs` | `Cand.facet`, `facet_row` | the parent's facet (unit normal, offset) for every candidate that crosses a facet; filled only while `FACET_PAIR != 0`. Setters `set_facet_pair`, `set_facet_pair_frac`, `facet_pair_stats` |
| examples | `region_hash`, `walk_scale` | env `FACET_PAIR`, `FACET_PAIR_FRAC`; counter lines |
| tests | `tests/mplcp_facet_pair.rs` | modes 1, 2, 3 give the sets of mode 0 on three small problems; no certified call builds a region |

Not touched: `adjacent`, `rank1_case2`, `facet_polytope`, `null_basis`, `lp_core`, `lp_rev`, `mplp_lex`, `program.rs`.

## 1. The bound (proof that b bounds the Chebyshev radius from above)

Rows of the builder are normalised: `e_i . t <= f_i`, `|e_i| = 1`. The Chebyshev LP is `max r` s.t. `e_i . c + r <= f_i` for all i (row norms are 1).
Let (c, r) be any feasible point of that LP, and i, j any two rows, `s = e_i + e_j`. Adding the two inequalities: `s . c + 2 r <= f_i + f_j`, so
`r <= (f_i + f_j - s . c) / 2`. The point c satisfies every row, so it lies in the parameter box `[lo, hi]` (the box rows A_t t <= b_t are rows of the set, or the
set lies in the projection the box was taken from). For a box, `max over [lo,hi] of (-s . t) = sum_k max(-s_k lo_k, -s_k hi_k)`. Hence

    r <= b_ij = ( f_i + f_j + sum_k max(-s_k lo_k, -s_k hi_k) ) / 2          for every pair i, j, every feasible (c, r).

This is exact for the box and does not depend on where the box sits relative to the origin. The diagnosis used `(f_i + f_j + |s| R) / 2` with R the half-diagonal of the box:
that is a bound only for a box centred at 0 (`|s . c|` is at most `|s| |c|`, and `|c|` is measured from the origin, not from the box centre), which is why the general pair test fired on
built regions. With the support term the test is sound for any pair; the "near-opposite" selection (dot product within 1e-6 of -1, and of +1 for the facet row) only picks pairs that are useful, it does not carry the proof.
The box coordinates come from LPs accurate to about 1e-9, so each side is padded by `1e-9 (1 + |v|)`. Missing box, or an infinite side where `s_k != 0`: no test.
Since r is the optimum, `r* <= min over pairs of b_ij`. `b <= THIN_RADIUS` therefore proves the cold LP's refusal (`r* <= THIN_RADIUS`) on the very rows the LP would get.

## 2. Why this keeps finding 29

A final refusal must reject only non-regions. Under the active-set law the LP rule's refusal (radius <= 1e-8, or infeasible) is already final and the certificate proves the same radius bound, so it is `Empty` as before. Under a tableau law the LP classes differ
(below 1e-12 retried; [1e-12, 1e-9) `Empty`; [1e-9, 1e-8] `Thin` class 5); the certificate gives no lower bound, so the certified call becomes class 3 and the v3 retry decides with the law from the active set. That retry is itself certified (or runs its LPs). More retries than before, never fewer
(`calls` rise 5.4% on `masses4_N5`, 7.8% on `masses5_N4`); cost included in the timings.

## 3. Why the default fraction is 0.85 (0.1 until fp-frac)

**Update (fp-frac, main 827fbfd, Negishi, same gate binary with `FACET_PAIR_FRAC` 0.85 against 0.1):** 161 of 161 problems identical; of the 50 walk variants 49 identical, the one difference is `masses5_N3` `theta:1e3` losing [3,4,57] (exact radius 2.21e-9, certified; QP at the centre has another active set, so not confirmed; `bench/results/mplcp_thin_check.md` part b). The two QP-confirmed slivers of fraction 1 ([13,27,50], exact radius 9.09e-9, and [18,23,54], 8.71e-9; bounds equal to the exact radius) stay above 0.85 * 1e-8 = 8.5e-9 and are kept, so no QP-confirmed region is lost; the fraction must stay below 0.87. Paired serial time 0.85 / 0.1: `masses5_N4` 0.780, `masses4_N5` 0.906, `masses5_N3` 0.870, `masses4_N4` 0.916, `masses4_N3` 0.945; the rest 0.98 to 1.00. The text below is the earlier reasoning for 0.1.

At `b <= THIN_RADIUS` the certificate agreed with the LP rule on 161 of 161 problems (sets and `region_hash` floats equal), but on the 50 walk-scale variants (5 problems x 10) 3 differed: `masses5_N3` `row:0.1:1e6` (2 regions fewer, [13,27,50] and [18,23,54]), `row:0.4:1e6` ([13,27,50]) and `theta:1e3` ([3,4,57]), none gained. The check mode shows why:
the LP's ball is not inside its own rows there. `[13,27,50]`: bound 9.09e-9, warm LP radius 1.003e-8; `[18,23,54]`: bound 8.71e-9, LP radius 1.026e-8 with row violation 4.6e-9; `theta:1e3`: bound 6.1e-11 to 6e-9, LP radius 1.4e-7 to 1.6e-7 with row violation 2.7e-7 to 3.3e-7 (violation about twice the radius), the centre inside the box in every case.
So the bound holds and the LP's radius reading is the noise (1e-9 to 1e-7 at those scales); the lost regions are ones whose radius under the builder's own rows is at most 9.1e-9, not regions in the exact sense, but the gate asks for identical sets, so the certificate fires only at `FP_FRAC` = 0.1, that is `b <= 1e-9`. With it 161 of 161 and 50 of 50 are identical. This identity is empirical, not a consequence of the margin: in the raw file `scaled_variants_check.txt` (line 2) a call with bound 0 has cold radius 2.194e-8 and row violation 7.3e-8, and under a tableau law it fires at any fraction while the LP rule would pass the radius test; the identity holds there because tableau-law fires are retried (class 3, `RETRY_MASK` bit 3), not because of the margin. The per-region lines for the three lost regions above ([13,27,50], [18,23,54], [3,4,57]; the `FPWARM`/`FPNEAR` lines) were read on the cluster and are not kept in the committed raw files. It fires on about half as many calls (9.7% and 21.9% of the calls against 18.7% and 35.5%) and still gives most of the time gain.

**Rerun on the merged tree (facet-pair-fix, main ed5a1e9 merged, default on at 0.1, Negishi gate profile, baseline = same binary with `FACET_PAIR=0`):** 161 of 161 identical; the 50 variants: **49 of 50 identical**. The one difference is `masses5_N3` `theta:1e3`, which loses the region [18,37,51] (7804 against 7803 regions). Its check-mode line: `FPNEAR bound 0.000e0 cold_radius 2.987e-8 row_violation 9.572e-7 box_violation -2.914e-8 tableau_law true`: the certificate proves radius 0 under the builder's rows, the cold LP reads 3e-8 with a ball that violates its rows by 30 times its radius, and under a tableau law the certificate fires at any fraction (the class 3 retry is certified too, so it ends Empty). This is a region of the kind in answer 3 of the review (a sliver decided by LP noise), not a finding that the bound is unsound; it also shows that the identity at 0.1 is empirical. Task #89 should QP-check it. Counter 5 (fired and the LPs built) in check mode over the 50 variants: 49, all in this one variant (the same [18,37,51] class: tableau-law fires where the LP would build); fired 24,515, fired and warm radius above 1e-8: 0, LP refused 22,454, LP undecided 2,012. Raw: `bench/results/mplcp_facet_pair_raw/fix_variants_counters.txt`.

## 4. (b) skip of the cold LP: measured, not implemented as a default

(warm class, cold class) from the check run, share of calls with the same class: warm optimum below 1e-12: 46.6% (`masses4_N5`) and 52.0% (`masses5_N4`); in [1e-12, 1e-9): 90.1% and 85.3%; in [1e-9, 1e-8]: 97.6% and 97.2% (13 and 4 calls the cold LP builds); warm proved infeasible: 98.4% and 93.4%. No class reaches 100%, so by the brief nothing is skipped. The switch `COLD_SKIP` was removed after review (numbers from 0916cda).

## 5. Results (Negishi, serial; details in `bench/results/mplcp_facet_pair.md`)

| gate | result |
|:--|:--|
| Sets, 157 problems + 4 (20 and 30 parameters), mode 1 against 67ee914 | identical on 161 of 161, `region_hash` line (floats at 1e-9) identical, at fraction 1 and at 0.1 |
| Row- and theta-scaled walk variants (50) | 50 of 50 identical at 0.1; at 1: 3 differ (section 3) |
| Counters `masses4_N5` / `masses5_N4` (fraction 1, mode 2) | fired 21,770 / 34,450 of 116,252 / 97,098 calls; fired and built 0 / 0; warm radius above 1e-8 on a fired call 0 / 0; LPs ended undecided on 1,242 / 2,930 fired calls (decided by the bound). Mode 3 (all pairs): fired 22,267 / 35,176, built 0; over all 161 problems fired 66,375, built 0 |
| Same, fraction 0.1 | fired 11,332 / 21,280; built 0 / 0 |
| Paired serial time, new / old, median (3 to 5 alternations) | default fraction 0.1: `masses5_N4` 0.737, `masses4_N5` 0.870, `masses5_N3` 0.828, `masses4_N4` 0.913, `masses4_N3` 0.965, `masses3_N7` 1.006; `pop_017` 1.007, `pop_021` 1.000, `rand_t10_x6_m18_s0` 0.991, `rand_t8_x5_m20_s1` 1.000; A/A `masses4_N4` 0.998, `pop_021` 1.000. Fraction 1 (not gate-clean): 0.606, 0.769, 0.725, 0.841, 0.920, 0.991 |
| Tests | `mplcp_facet_pair`, `mplcp_undecided`, `mplcp_certificate`, `mplcp_rows`, `mplcp_tableau_law`, `lp_status`: all pass (Negishi, one task each). No full suite |

## For the reviewer

- Attack the bound first (section 1): is the centre of the LP's ball always in the box? Rows of the set include the A_t rows, so yes when the box comes from `A_t`; when `A_t` is empty the box is the projection of the (x, t) polytope, which contains every t of a region whose rows hold the inactive-constraint rows. The check modes saw no violation (fired and built 0 in 1.4 M calls at 161 problems).
- The 50 scaled variants decide the fraction; `theta:1e3` shows LP radius readings of 1.4e-7 that violate the rows, i.e. the LP threshold itself is below the LP's resolution there.
- Retry volume rises for certified tableau-law calls (class 3). The v3 retry is bounded (3 builds in all), no loop.
- Timing nodes were busy (load 65 to 85 on 128 cores); judge medians.
