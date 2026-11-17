# Chain thin repairs (MPLCP_CHAIN_THIN)

Two repairs that keep mplcp's box chain (`boxlp::box_chain_cut`) going on thin regions, each behind a bit of `MPLCP_CHAIN_THIN` (read once; default 2 after the review, 0 restores main exactly): bit 1 completes the basis in `init_state` (engine multipliers, then smallest slack, vertex recomputed and checked), bit 2 lets `certify` accept a gap above its cap, capped by the outer gap, bit 4 (cheap variant) starts an engine LP at the previous accepted point and stops calling `init_state` after two failures per call. Only mplcp calls `box_chain_cut` (`mplcp_build.rs`), so no other solver's sets are touched. Scripts: `bench/chain_thin/`, raw outputs: `mplcp_chain_thin_raw/`.

## Why bit 2 is sound

`certify` proves, for any basis and any multipliers y, that every x' of the polytope has sg x'_k <= sg x_k + g (header argument). The outer box contains the polytope, so also sg x'_k <= sg x_k + outer_g, with outer_g = hi_k - x_k (maximum) or x_k - lo_k (minimum). Hence min(g, outer_g) is a valid gap, the box widened by it is never tighter than the truth, and a larger g only weakens screening (the later exact stages decide the rows). The slack check is not relaxed (the vertex is still verified feasible) and a NaN g still fails.

## Counters (degen_profile, gate profile, one repetition; per build, by radius bucket)

Bits: 0 = main behaviour; 1 basis completion; 2 gap cap; 3 = 1+2; 4 cheap variant; 7 all. "repaired" = starts formed by bit 1, "gap accepted" = bit 2 acceptances. Region counts equal main in every run.

| problem | bucket | bits | builds | engine LPs/build | fallbacks/build | by exit (gap, reb_inf) | failed starts/build (engine, start vertex) | starts repaired/build | gap accepted/build | regions |
|---|---|---|---|---|---|---|---|---|---|---|
| masses5_N3 | <1e-6 | 0 | 2224 | 10.50 | 4.99 | 43%/56% | 4.96, 0.03 | 0.00 | 0.00 | 5273 |
| masses5_N3 | 1e-6..1e-4 | 0 | 1710 | 3.51 | 2.62 | 43%/56% | 0.05, 0.00 | 0.00 | 0.00 | 5273 |
| masses5_N3 | <1e-6 | 1 | 2224 | 10.38 | 5.36 | 43%/57% | 4.43, 0.03 | 0.46 | 0.00 | 5273 |
| masses5_N3 | 1e-6..1e-4 | 1 | 1710 | 3.50 | 2.63 | 43%/56% | 0.03, 0.00 | 0.02 | 0.00 | 5273 |
| masses5_N3 | <1e-6 | 2 | 2224 | 7.27 | 2.37 | 0%/99% | 4.25, 0.03 | 0.00 | 3.27 | 5273 |
| masses5_N3 | 1e-6..1e-4 | 2 | 1710 | 1.89 | 1.00 | 0%/99% | 0.04, 0.00 | 0.00 | 2.62 | 5273 |
| masses5_N3 | <1e-6 | 3 | 2224 | 6.94 | 2.61 | 0%/99% | 3.65, 0.03 | 0.34 | 3.49 | 5273 |
| masses5_N3 | 1e-6..1e-4 | 3 | 1710 | 1.86 | 1.00 | 0%/99% | 0.02, 0.00 | 0.02 | 2.62 | 5273 |
| masses5_N3 | <1e-6 | 4 | 2224 | 11.15 | 4.07 | 44%/55% | 1.09, 0.03 | 0.00 | 0.00 | 5273 |
| masses5_N3 | 1e-6..1e-4 | 4 | 1710 | 3.59 | 2.62 | 43%/57% | 0.04, 0.00 | 0.00 | 0.00 | 5273 |
| masses5_N3 | <1e-6 | 7 | 2224 | 8.11 | 2.02 | 0%/100% | 0.96, 0.02 | 0.14 | 2.89 | 5273 |
| masses5_N3 | 1e-6..1e-4 | 7 | 1710 | 1.89 | 1.00 | 0%/99% | 0.02, 0.00 | 0.01 | 2.59 | 5273 |
| masses4_N4 | <1e-6 | 0 | 5937 | 11.50 | 6.56 | 59%/41% | 4.33, 0.04 | 0.00 | 0.00 | 16342 |
| masses4_N4 | 1e-6..1e-4 | 0 | 5742 | 2.43 | 1.63 | 56%/44% | 0.02, 0.00 | 0.00 | 0.00 | 16342 |
| masses4_N4 | <1e-6 | 1 | 5937 | 11.36 | 6.97 | 59%/41% | 3.75, 0.04 | 0.53 | 0.00 | 16342 |
| masses4_N4 | 1e-6..1e-4 | 1 | 5742 | 2.43 | 1.63 | 56%/44% | 0.01, 0.00 | 0.01 | 0.00 | 16342 |
| masses4_N4 | <1e-6 | 2 | 5937 | 5.68 | 1.89 | 0%/100% | 3.06, 0.05 | 0.00 | 6.20 | 16342 |
| masses4_N4 | 1e-6..1e-4 | 2 | 5742 | 1.17 | 0.38 | 0%/100% | 0.01, 0.00 | 0.00 | 2.40 | 16342 |
| masses4_N4 | <1e-6 | 3 | 5937 | 5.26 | 2.01 | 0%/100% | 2.50, 0.04 | 0.26 | 6.51 | 16342 |
| masses4_N4 | 1e-6..1e-4 | 3 | 5742 | 1.17 | 0.37 | 0%/100% | 0.01, 0.00 | 0.01 | 2.40 | 16342 |
| masses4_N4 | <1e-6 | 4 | 5937 | 12.14 | 5.42 | 59%/41% | 0.92, 0.05 | 0.00 | 0.00 | 16342 |
| masses4_N4 | 1e-6..1e-4 | 4 | 5742 | 2.48 | 1.64 | 56%/44% | 0.02, 0.00 | 0.00 | 0.00 | 16342 |
| masses4_N4 | <1e-6 | 7 | 5937 | 6.54 | 1.63 | 0%/100% | 0.66, 0.04 | 0.13 | 5.67 | 16342 |
| masses4_N4 | 1e-6..1e-4 | 7 | 5742 | 1.18 | 0.38 | 0%/100% | 0.01, 0.00 | 0.01 | 2.40 | 16342 |
| masses4_N3 | <1e-6 | 0 | 1009 | 10.58 | 5.80 | 60%/40% | 4.15, 0.04 | 0.00 | 0.00 | 2954 |
| masses4_N3 | 1e-6..1e-4 | 0 | 1000 | 2.26 | 1.48 | 56%/44% | 0.04, 0.00 | 0.00 | 0.00 | 2954 |
| masses4_N3 | <1e-6 | 1 | 1009 | 10.35 | 6.16 | 60%/40% | 3.56, 0.04 | 0.47 | 0.00 | 2954 |
| masses4_N3 | 1e-6..1e-4 | 1 | 1000 | 2.24 | 1.49 | 56%/44% | 0.02, 0.00 | 0.02 | 0.00 | 2954 |
| masses4_N3 | <1e-6 | 2 | 1009 | 5.25 | 1.54 | 0%/100% | 2.95, 0.04 | 0.00 | 5.60 | 2954 |
| masses4_N3 | 1e-6..1e-4 | 2 | 1000 | 1.12 | 0.35 | 0%/100% | 0.04, 0.00 | 0.00 | 2.17 | 2954 |
| masses4_N3 | <1e-6 | 3 | 1009 | 4.75 | 1.64 | 0%/100% | 2.33, 0.04 | 0.23 | 5.91 | 2954 |
| masses4_N3 | 1e-6..1e-4 | 3 | 1000 | 1.11 | 0.35 | 0%/100% | 0.02, 0.00 | 0.02 | 2.17 | 2954 |
| masses4_N3 | <1e-6 | 4 | 1009 | 11.46 | 4.93 | 60%/40% | 0.87, 0.05 | 0.00 | 0.00 | 2954 |
| masses4_N3 | 1e-6..1e-4 | 4 | 1000 | 2.33 | 1.49 | 56%/44% | 0.04, 0.00 | 0.00 | 0.00 | 2954 |
| masses4_N3 | <1e-6 | 7 | 1009 | 6.40 | 1.33 | 0%/100% | 0.64, 0.04 | 0.09 | 5.07 | 2954 |
| masses4_N3 | 1e-6..1e-4 | 7 | 1000 | 1.16 | 0.35 | 0%/100% | 0.02, 0.00 | 0.02 | 2.17 | 2954 |

Reading: bit 2 removes the gap exits (43% to 60% of the fallbacks) and cuts engine LPs per thin build from 10.5 to 7.3 (masses5_N3), 11.5 to 5.7 (masses4_N4), 10.6 to 5.3 (masses4_N3). Bit 1 alone repairs only 0.46 starts per build (most completed vertices are infeasible beyond the 1e-8 margin), but on top of bit 2 it gives a further 0.3 to 0.5 LPs (setting 3: 6.9, 5.3, 4.8). Bit 4 cuts failed starts but not engine LPs (11.1, 12.1, 11.5 alone) and added to 3 (setting 7) makes it worse (8.1, 6.5, 6.4). Failed starts remain at 2.3 to 3.7 per build under setting 3, and the *reb_inf* exits (conditioning) are untouched.

## Gate (settings 2, 3, 7 against the binary of main 3e5d2cd4)

- Region sets (sorted active sets plus rows rounded to 1e-6), the 157 gate programs that ran and 50 walk variants: settings 2 and 3 identical in 207 of 207 (region_hash equal too); the 6 high-dimension programs are in the next section. Setting 7 differs on one walk variant (`masses5_N3.theta_1e3`, not examined: 7 is not recommended).
- `box118_diag` exact LP-per-row audit (AUDIT=1, 23 runs per setting, box cut default and 0): rows flagged out although binding by over 1e-7, and within 1e-9..1e-7: 0 and 0 in every run of settings 2, 3 and 7.
- No QP check needed (no set difference for 2 and 3).

## Timing (release, paired 1-CPU tasks, shuffled order, A/A = main against itself)

Setting 3 against main, ratio branch/main per task, median (min..max):

| problem | A/B median (min..max) | A/A median (min..max) | regions main / branch |
|---|---|---|---|
| masses3_N4 | 0.938 (0.927..0.943, n=7) | 1.001 (0.995..1.004, n=7) | 3643 / 3643 |
| masses4_N2 | 0.923 (0.917..0.954, n=7) | 1.003 (0.998..1.029, n=7) | 327 / 327 |
| masses4_N3 | 0.904 (0.887..0.911, n=7) | 0.999 (0.986..1.007, n=7) | 2954 / 2954 |
| masses4_N4 | 0.916 (0.876..0.919, n=5) | 1.005 (0.972..1.033, n=5) | 16342 / 16342 |
| masses5_N2 | 0.959 (0.958..0.964, n=7) | 0.997 (0.995..1.004, n=7) | 373 / 373 |
| masses5_N3 | 0.951 (0.942..0.972, n=5) | 0.998 (0.997..1.124, n=5) | 5273 / 5273 |
| pop_009 | 0.996 (0.990..1.003, n=7) | 0.994 (0.989..0.999, n=7) | 63 / 63 |
| pop_014 | 1.000 (0.983..1.011, n=7) | 1.004 (0.987..1.011, n=7) | 19 / 19 |
| pop_097 | 1.002 (0.994..1.014, n=5) | 1.008 (0.998..1.023, n=5) | 20574 / 20574 |
| rand_t8_x5_m20_s1 | 1.008 (1.003..1.013, n=7) | 0.999 (0.997..1.004, n=7) | 8737 / 8737 |

Long problems (masses4_N4, masses5_N3, pop_097): one task per (alternation, pair), 2 solves each, 5 alternations. The others: triples (main, main#2, branch), 7 alternations, reps so that a label takes about 2 s. Region counts identical.

## Setting 2 against setting 3 (second timing array, release)

Tasks: main, main#2, 2 and 3 in each 1-CPU task in shuffled order (masses4_N3 with 1 solve, rand_t8_x5_m20_s1 with 2 solves, 7 alternations); masses5_N3 one task per (alternation, pair) with pairs main/2, main/3, main/main#2 and 2/3, 2 solves each, 5 alternations. Ratio of the second label to the first, median (min..max):

| problem | A/A (main#2/main) | 2/main | 3/main | 3/2 |
|---|---|---|---|---|
| masses4_N3 | 0.992 (0.959..1.062, n=7) | 0.896 (0.883..0.954, n=7) | 0.894 (0.867..0.952, n=7) | 0.994 (0.967..1.054, n=7) |
| masses5_N3 | 0.998 (0.995..1.003, n=5) | 0.926 (0.883..0.929, n=5) | 0.947 (0.943..1.017, n=5) | 1.020 (1.011..1.026, n=5) |
| rand_t8_x5_m20_s1 | 1.037 (0.946..1.089, n=7) | 1.044 (0.968..1.097, n=7) | 1.018 (0.945..1.062, n=7) | 0.976 (0.917..1.013, n=7) |

Setting 3 does not beat setting 2 on masses: masses4_N3 0.894 against 0.896, masses5_N3 0.947 against 0.926 (direct 3/2 ratio 1.020, 5 of 5 above 1). So the extra work of bit 1 (`complete_basis`, a refactorisation and an O(mn) check, paid also when the completed vertex is rejected) is not repaid, and nothing is gained on masses to set against the rand_t8 cost. **Default: `MPLCP_CHAIN_THIN=2`** (bit 1 stays behind the switch). The rand_t8 task was noisy in this array (A/A median 1.037, range 0.946..1.089, one node), so its 2/main and 3/main ratios (1.044, 1.018) are within the noise; the first array gave 3/main 1.008 with A/A 0.999.

## The 6 high-dimension programs (set identity, main against setting 2)

masses10_N2, masses15_N2, rand_t20_x5_m15_s0, rand_t20_x5_m20_s0, rand_t30_x5_m15_s0 and rand_t30_x5_m20_s0 are missing from the 157 above. They did not time out: the tasks died at once, because the manifest paths (`/home/hsuhsing/rpopt/sf/...`) no longer exist (`tol_env.rs:33` unwrap on a missing file; empty `*.out.tmp` left in every label, main included). Rerun with the problems of `box118/src-new` (1 CPU, `--time=60`, 1900M, one task per problem and binary, 12 tasks; each ran 32 to 43 s, no OOM): sorted sets identical for main and setting 2 on all 6, and `region_hash` equal (regions 405, 411, 2552, 10563, 2464, 9670). With these the gate is 163 programs and 50 walk variants for main and setting 2 (setting 3 not rerun on the 6; the audit ran all 6 for settings 2, 3 and 7 with 0 genuine drops).

## Tests (gate profile, one 1-CPU task per test, `--exact --test-threads=1`)

Built in a private node-local target dir by `bench/chain_thin/tests_build.sbatch` (`build_cached.sh` builds examples only). Lib `boxlp::` tests (4: `engine_bound_tests::engine_bounds_hold` and the three new `chain_thin_tests`), `tests/box_cut.rs` (1), `tests/mplcp_guard_frac.rs` (2), `tests/box_118.rs` (1): 8 tests, 8 pass, 0 fail. Two of them are ignored by default (`box_118::chain_keeps_the_genuine_rows_on_masses15_n2`, 26 s; `guard_fires_at_0_2_and_not_at_infinity_on_masses4_n3`, 3 s) and were run with `--ignored`.

The ignored guard test failed with the repair on: the guard at 0.2 no longer fires on masses4_N3, because the repair removes most of the fallbacks the guard counts. That is the intended effect; the test now sets `MPLCP_CHAIN_THIN` to 0 (`set_chain_thin(0)`) so that it still tests the guard, and passes. The unit tests: bit 2 (a gap above the cap is refused without the bit; accepted with it, capped by the outer gap, the bound holds against the true optimum for both signs; a vertex that violates a row is still refused) and bit 1 (a start on a face fails without the bit, is completed with it to a feasible vertex, positive multipliers go first).

## Review items left open (Fable review, `docs/review/reviews/chain-thin.md`)

- Rebuild before accepting: bit 2 returns before the one-off `rebuild_state` retry, so a gap above the cap is accepted on the first look. Accepting only when `rebuilt` is true would keep more of the old path; priced by counters, not done.
- Bit 4 and `masses5_N3.theta_1e3`: setting 7 returns one extra set ([7,37,40], 7802 against 7801 regions), from bit 4 (the engine LP started at the last chain point returns another optimal vertex). To be QP-checked before bit 4 is ever proposed; bit 4 stays off.
- Lean: a short round on the acceptance without the cap at a point that need not be a vertex or optimal, not blocking.

## Recommendation

Default `MPLCP_CHAIN_THIN=2`: masses4_N3 0.896, masses5_N3 0.926 of main's time (setting 3 in the first array: masses4_N4 0.916, masses3_N4 0.938, masses4_N2 0.923, masses5_N2 0.959), no change in region sets on 163 gate programs and 50 walk variants, zero genuine drops in the audit. `MPLCP_CHAIN_THIN=0` restores main exactly. Bits 1 and 4 stay behind the switch.
