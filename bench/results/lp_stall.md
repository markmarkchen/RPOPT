# lp-stall: the revised simplex's cycling on a plateau (lever B of `mplcp_build_analysis.md`)

Branch `lp-stall` on main `d62077a`. Serial, Negishi (1 CPU, 1900M, a420 excluded). Tools: `examples/lp_stall_probe.rs` (replay of the captured LPs with a per-iteration trace), `examples/lp_stall_census.rs` (whole solve, every LP), both behind `--features stall_probe`; gate scripts in `bench/lp_stall/`. Raw outputs: `/scratch/negishi/hsuhsing/lp-stall/` and `~/rpopt/lp-stall/out/`.

## Summary

1. **What the stalls are.** The 2.4% of LPs that reach the iteration limit are not hard geometry and not exact cycles: after about 100 pivots the objective sits on a plateau, the revised iteration then visits the same 70 to 900 bases over and over (median one basis 211 times) while the objective moves in its 9th digit (rounding noise of the basis inverse, which is never refactorized), until the limit (about 6,200 iterations). Bland's rule is almost never on (median 0 iterations): the interleaved pivots have ratios just above 1e-12 and reset the degenerate counter. No state ever repeats bit for bit (0 of 1,535), so an exact-repeat detector cannot work.
2. **A rule that leaves every finishing LP unchanged does not exist.** On the 1% sample of finishing LPs that the capture holds, the longest plateau of any finishing LP is 430 iterations. In a whole solve (census, all 909,187 revised LPs of masses4_N4) 7 finishing LPs have a plateau longer than 1,000 iterations and 3 longer than 2,000; the longest finishing LP used 6,177 iterations, just inside the limit. These LPs are the same noisy cycles that happen to escape. Any rule that ends the attempt before the limit changes the route of these LPs (answer from the tableau instead of from the revised path). The only rule with zero changed LPs is the limit itself.
3. **The rule.** `lp_rev::Stall`: a phase that has not lowered its best objective by more than `1e-9 (1 + |best|)` within `K = 1000` iterations gives up (`Undecided`, the tableau runs). It reads the state only, so an LP that never has such a gap is untouched, bit for bit. It catches 1,534 of 1,535 captured stalls (the other is a feasibility LP without an objective) and 715 of 715 (masses4_N4 mplcp) in the census.
4. **Merge rule.** At K = 1000 the two regions lost on mplcp masses4_N5 are QP-confirmed (exact radii 1.1e-8 and 4.4e-8), so the rule "no QP-confirmed region lost" fails; the one region gained on graph masses5_N4 is empty (exact radius -4.5e-11). At K = 4000 the sorted sets equal main on 377 of 377 runs and 50 of 50 walk variants (4 runs differ in facet-row count and row hash), for a gain of 1.2% to 3.5% instead of 7.6% to 10%. Section 10.

## 1. Pivot counts (captured LPs, `dump/`, 20 files, 135,675 records)

| | records | iterations of the revised attempt |
|---|--:|---|
| revised path finished (`lp_rev` files, a 1% reservoir of 909,187 calls on masses4_N4) | 96,967 | median 15, p90 43, p99 89, p99.9 144, max 479; 96,434 at most 100, 533 in 101 to 500, none above 500 |
| revised attempt hit the limit (`lp_dense` files) | 1,535 | 6,159 to 6,431 (limit `50 (2n + m + neq) + 1000`) |
| revised attempt refused for another reason, tableau answers (`lp_dense`) | 37,173 | median 53, max 4,262 (infeasibility without an accepted certificate, no certificate for a ray, multiplier check) |

The reservoir misses the tail: the census (whole solve, every LP) finds finishing LPs far beyond the sample's 479:

| solve | revised finished | hit the limit | other refusals | finishing with a gap above 500 / 1,000 / 2,000 | longest finishing LP (iterations) |
|---|--:|--:|--:|--|--:|
| mplcp masses4_N3 | 115,335 | 58 | 1,054 | 0 / 0 / 0 | 479 |
| mplcp masses4_N4 | 909,187 | 715 | 11,961 | 12 / 7 / 3 | 6,177 |
| mplcp masses5_N3 | 267,831 | 227 | 7,438 | 3 / 0 / 0 | 627 |
| graph masses4_N3 | 166,988 | 69 | 3,669 | 1 / 0 / 0 | 659 |
| graph masses4_N4 | 1,303,171 | 753 | 47,932 | 9 / 6 / 3 | 5,768 |
| graph masses5_N3 | 407,218 | 338 | 27,477 | 16 / 8 / 5 | 5,476 |
| mplcp pop_021 | 6,967 | 0 | 2 | 0 / 0 / 0 | 51 |
| mplcp rand_t8_x5_m20_s1 | 78,256 | 0 | 13 | 0 / 0 / 0 | 82 |

(gap: iterations since the best objective of the phase last improved by more than `1e-9 (1 + |best|)`; counts at that tolerance.) The limit-hitters are 17% of all revised iterations on masses4_N4 (4.42 M of 26 M).

## 2. Cycling or degenerate stalling (1,535 stalls)

- Phase 1 takes 9 iterations (median, max 17); the stall is in phase 2 (median 6,250 iterations).
- Last improvement of the best objective (1e-9): median iteration 62, p90 112, p99 2,148, max 4,892. After that the objective is flat to its 9th digit. Gap at the end: 1,519 to 6,431 (p10 5,376).
- Bases visited: 30 to 879 distinct (median 127); the most visited basis was entered 18 to 1,001 times (median 211). Finishing LPs: 10 at most on the sample.
- Exact repeats of the whole numeric state (basis inverse, basic values, multipliers, counters): 0 of 1,535, and 0 of 96,967 finishing LPs. The noise never closes the cycle exactly.
- Bland iterations: median 0, p90 308: the degenerate counter is reset by pivots with a ratio just above 1e-12.
- All have an objective (1,534 of 1,535; one feasibility LP), none has equality rows.

So it is numerical cycling on a plateau, not degenerate stalling with a flat objective by construction.

## 3. Sizes, calls

- Stalls: n = 9 (964), 11 (450), 8 (62), 10 (59); m 26 to 89 (median 86). Finishing LPs of the sample: n mostly 7, 8, 10 (median m 64). Chebyshev and rank-1 LPs of the masses programs: warm `lp_point_from` 1,109, cold `lp_point` 320, `lp_point_dual_from` 105; sites build warm 528 + 248 cold, winner's Chebyshev 638, lp_flags 102, rank-1 member 15. n = 9 and 11 are over-represented, but a size rule would send most n = 9 and 11 LPs, which finish, to the tableau: rejected.

## 4. What the dense path does on them

Tableau only (`set_tableau_only`), same 1,535 LPs: median 111 pivots (p10 66), but **13.4% (206) take more than 5,000 pivots** (max 6,561): the tableau runs into the same plateau on about one stall in eight. The answers of the tableau alone are bit-identical to the captured ones on all 38,708 dense records (the capture's answers came from the tableau after the failed attempt). Finishing LPs of the other 37,173 dense records: median 56 pivots, p99 159, max 6,621.


## 5. Rule candidates

| candidate | verdict |
|---|---|
| lower cap | changes every LP that finishes after the cap; the census has finishing LPs at 479, 627, 659, 5,476, 5,768 and 6,177 iterations. Dominated by the gap rule (a long LP that keeps improving is not touched). |
| size or shape predictor | stalls are n = 8 to 11, m 26 to 89, but so are most finishing LPs (section 3): rejected. |
| exact state repeat (Brent) | 0 of 1,535 stalls repeat bit for bit: cannot fire. |
| basis revisit count | finishing LPs reach 357 visits of one basis (census masses4_N4), stalls start at 18: no clean threshold. |
| **gap rule** (`K`, `1e-9`) | all 1,535 captured stalls have a gap of at least 1,519, so `K = 1000` takes every one; the sample's finishing LPs have at most 430. Chosen. |

## 6. Replay on the captured LPs (bit-identity)

`lp_stall_probe` replays all 135,675 records with the rule off and with the rule on (`--rule`, K = 1000) through the public entry points, with the Farkas state of the capture, and compares status, point and multipliers bit for bit with the captured answer:

| run | records | bit mismatches | revised attempts that hit the limit |
|---|--:|--:|--:|
| rule off (main behaviour) | 135,675 | 0 | 1,535 |
| rule on, K = 1000 | 135,675 | 0 | 1 (a feasibility LP, no objective, no rule) |

So on every captured LP, finishing (96,967) and stalling (1,535), the answers are bit-identical. This is a statement about the sample: the 1% reservoir of finishing LPs has no gap above 430 (section 1).

## 7. Gate (main `d62077a` against `lp-stall`, gate profile, `region_hash`, 1 CPU)

Sorted active-set files and the `region_hash` line (regions, facet rows, hash of the rows at 1e-6, hash of the sets):

| set | identical | different |
|---|--:|---|
| mplcp, 157 + the 6 of the 20/30 set | 160 of 163 | masses4_N4 (facet rows 381,069 to 381,066, hash), masses5_N4 (1,528,772 to 1,528,768, hash), **masses4_N5: 2 regions fewer** (68,286 to 68,284; the 2 sets lost, none gained) |
| graph, 157 | 154 of 157 | masses3_N7 (facet rows -4, hash), masses4_N5 (-6, hash), masses5_N4 (**+1 region**, 42,660 to 42,661) |
| mplp_lex, 57 | 56 of 57 | masses5inf_N2 (facet rows +1, hash) |
| walk_scale, 50 variants | 50 of 50 | |

The differences come from the rare finishing LPs that the rule sends to the tableau (section 1; the census covered masses4_N4 and the masses3/5_N3 solves only, so it confirms such LPs on masses4_N4 but was not run on masses4_N5, masses5_N4 and masses3_N7). They change a few facet rows (borderline redundancy decisions) and, on two runs, a region. Fully identical (line and sets): 370 of 377 runs; sorted sets differ on 2 of 377 (mplcp masses4_N5, graph masses5_N4); the other 5 differ in facet-row count and row hash only.

Gap sweep on the 7 problems that differ (`bench/lp_stall/an_k.py`, `RPOPT_LPSTALL=K`):

| K | mplcp masses4_N4 | mplcp masses4_N5 | mplcp masses5_N4 | graph masses3_N7 | graph masses4_N5 | graph masses5_N4 | mplp_lex masses5inf_N2 |
|--:|---|---|---|---|---|---|---|
| 1000 | hash | **-2 sets** | hash | hash | hash | **+1 set** | hash |
| 2000 | hash | -1 set | hash | hash | hash | identical sets, hash | hash |
| 3000 | identical | -1 set | hash | hash | hash | sets, hash | hash |
| 4000 | identical | identical | hash | hash | identical | sets, hash | hash |
| 5000 | identical | identical | hash | hash | identical | sets, hash | identical |

("hash" = same sets, different facet-row count or row hash.) No K below the limit gives bit-identity everywhere: at K = 5000 three problems still differ, because the longest finishing LPs run 5,476 to 6,177 iterations. Reported here for approval: a rule that changes the route of a few LPs per million is the only kind that saves time.

## 8. Time (release, serial, paired alternations, A/A = a second copy of main)

| problem | main solve (s) | lp-stall / main, median (range, n) | A/A median (range, n) |
|---|--:|---|---|
| masses4_N4 | 14.03 | **0.900** (0.890 to 0.917, 5) | 1.013 (1.000 to 1.026, 5) |
| masses5_N3 | 6.50 | **0.924** (0.904 to 0.928, 5) | 1.001 (0.968 to 1.054, 5) |
| masses4_N3 | 1.55 | 0.944 (0.820 to 1.340, 7) | 0.992 (0.869 to 1.377, 7) |
| pop_021 | 0.09 | 1.000 (0.989 to 1.011, 7) | 1.000 (0.989 to 1.000, 7) |
| rand_t8_x5_m20_s1 | 1.32 | 0.997 (0.988 to 1.012, 7) | 0.999 (0.996 to 1.009, 7) |
| masses5inf_N2 (mplp_lex) | 14.15 | **0.905** (0.884 to 0.966, 5) | 1.041 (0.999 to 1.086, 5) |
| masses6one_N1 (mplp_lex) | 22.97 | 0.992 (0.980 to 0.995, 5) | 1.003 (1.002 to 1.009, 5) |

Nodes a422, a423, a425, a431. The gain matches the census: the stalls cost 13% of masses4_N4 and the rule removes 82% of their iterations (K = 1000 against about 6,200), 10% observed. K = 2000 would remove 66%.

## 9. Tests

Gate-profile binaries of the branch, one task each: `lp_stall` (new: two captured stalling LPs go to the tableau through the rule, one stall counted, the answer bit-identical to the rule-off run; a finishing LP is silent), `lp_status`, `mplcp_certificate`, `mplcp_undecided`, and the lib unit tests (3 new for `Stall`): all PASS. `cargo check` passes with the default features and with `lp_census`, `radius_split`, `box118_diag`, `lemke_trace`, `mplcp_trace`, `stall_probe` (all examples).

## 10. Review fixes, classification of the changed regions, re-gate, K = 4000

**Fixes after the Fable review** (`docs/review/reviews/lp-stall.md`): a phase-1 stall now returns `Undecided` like a phase-2 one (it was read as "phase 1 done"; new test `small_gap_stalls_in_either_phase_keep_the_optimum`, which fails on the pre-fix code and passes on the fixed one, both run on Negishi); the stall test is acted on after the optimal exit; the rule gives up when the gap reaches K (it was K + 1; the probe's "gap > K" columns in sections 1 to 6 count the old way, one iteration apart); the `Stall` doc comment now states the census (6,177) instead of 429. All of sections 1 to 6 were measured before these fixes (the replay ran the version with the K + 1 rule); the re-gate below is on the fixed code. Gate tests on the fixed code: `lp_stall`, `lp_status`, `mplcp_certificate`, `mplcp_undecided`, lib: all PASS.

**Re-gate at K = 1000, fixed code, against `d62077a`:** the same result as before the fixes, line for line: mplcp 160 of 163, graph 154 of 157, mplp_lex 56 of 57 identical, walk_scale 50 of 50; the same 7 problems differ with the same region counts and hashes.

**The three changed regions** (`examples/thin_check.rs` mode c on the branch, `bench/thin_exact.py`, exact rational recheck; each solve at K = 1000, one task each):

| run | set | exact radius (certified) | QP at the float centre | QP at the exact centre | covered by a region of the branch's solution |
|---|---|--:|---|---|---|
| mplcp masses4_N5, lost | [14, 29, 55, 58, 76] | 1.103e-8 | none | **agrees** (same active set) | yes: the exact centre lies strictly inside another region |
| mplcp masses4_N5, lost | [6, 8, 21, 43] | 4.409e-8 | no law (Schur complement singular, sigma_min 9.8e-8) | **agrees** (same active set) | **no** |
| graph masses5_N4, gained | [6, 12, 44, 61] | **-4.5e-11** (empty) | QP has another active set, [4, 5, 6] | none | yes ([4, 5, 6]) |

So the gained set is a false positive (an empty set that the tableau's answer let through) and harms nothing. **Both lost masses4_N5 regions are QP-confirmed at their exact centre**, and [6, 8, 21, 43] is covered by nothing: with K = 1000 the merge rule "no QP-confirmed region lost" fails (on a 4.4e-8 sliver).

**Cause (the reviewer's suspicion, checked):** the LPs that finish after a long plateau are diverted to the tableau, and some of those the tableau also gives up on. `undecided_count()` (LPs that ended Undecided, `examples/lp_und.rs`, one solve each): mplcp masses4_N5 22,743 on main, 22,763 on the branch (+20); graph masses5_N4 534,916 against 535,043 (+127). The lost slivers are decided by such LPs.

**Re-gate at K = 4000** (fixed code, `RPOPT_LPSTALL=4000`):

| set | identical | different |
|---|--:|---|
| mplcp, 163 | 162 | masses5_N4: facet rows 1,528,772 to 1,528,770 and hash, sets equal |
| graph, 157 | 155 | masses3_N7 (-4 facet rows), masses5_N4 (-1 facet row): hash only, sets equal |
| mplp_lex, 57 | 56 | masses5inf_N2: +1 facet row, hash only |
| walk_scale, 50 | 50 | |

Sorted sets are identical to main on all 377 runs, and 50 of 50 walk variants (K = 1000 had 2 runs with another region count). Four runs still differ in facet rows and row hash.

Time at K = 4000 (release, paired, A/A 0.999 to 1.005; 5 alternations each):

| problem | K = 1000 | K = 4000 | A/A |
|---|--:|--:|--:|
| masses4_N4 | 0.900 | 0.965 (0.942 to 1.003) | 0.999 |
| masses5_N3 | 0.924 | 0.979 (0.971 to 0.980) | 0.999 |
| masses5inf_N2 (mplp_lex) | 0.905 | 0.988 (0.985 to 1.000) | 1.005 |

K = 4000 gains 3.5%, 2.1% and 1.2% against 10.0%, 7.6% and 9.5% at K = 1000: it removes only the iterations between 4,100 and the 6,200-iteration limit.

## 11. Retry without the rule (the design change that makes K = 1000 mergeable)

**Change.** `Rev::Stalled` is a third outcome of the revised path. When it ends a call and the tableau then ends `Undecided` (no result, or its own limit), `lp_core::retry_without_stall` runs the revised path again from the start with the rule off for that call (`NO_STALL`). The iteration is deterministic, so such an LP ends as on main: the revised answer if it finishes within the old limit, otherwise the tableau's `Undecided`, status restored. Calls where the tableau answers keep the tableau's answer (the rule's gain). Default K = 1000 (`STALL_K_DEFAULT`); `RPOPT_LPSTALL=0` is main's behaviour. Unit test `retry_after_a_stall_runs_the_old_path` (finishing LP: retry returns the rule-off answer bit for bit and counts; captured stalling LP: retry hits the limit, status `Undecided`, rule on again afterwards).

**Undecided LPs (`undecided_count`, release, one solve each, main `d62077a` against the branch):**

| solve | regions main / branch | undecided LPs main | branch |
|---|---|--:|--:|
| mplcp masses4_N5 | 68,286 / 68,286 | 22,743 | 22,743 |
| graph masses5_N4 | 42,660 / 42,660 | 534,916 | 534,907 |

mplcp: equal (before the retry: +20, and 2 regions lost). graph: 9 fewer (a net count over LP streams that may diverge downstream, inferred from the code: LPs that main left undecided and that the tableau answers) after the stall; the region count is main's (before the retry 42,661).

**Region sets (gate profile, fixed code with retry, K = 1000, against `d62077a`):** sorted active sets equal main on **377 of 377 runs** (mplcp 163, graph 157, mplp_lex 57) and on **50 of 50 walk variants**. Different only in facet-row count and row hash: mplcp masses4_N4 (+1 row) and masses5_N4 (-1), graph masses3_N7 (-4), masses4_N5 (-3) and masses5_N4 (+3), mplp_lex masses5inf_N2 (+1): 6 runs (K = 1000 without the retry: 7 runs and 2 sets lost, 1 gained).

**Tests on the final code:** `lp_stall` (3 tests), `lp_status`, `mplcp_certificate`, `mplcp_undecided`, lib: PASS.

**Time (release, serial, paired alternations; A/A = a second copy of main):**

| problem | main solve (s) | branch / main, median (range, n) | A/A median (range, n) | K = 1000 without retry |
|---|--:|---|---|--:|
| masses4_N4 | 13.98 | **0.931** (0.924 to 0.938, 5) | 1.001 (0.997 to 1.016, 5) | 0.900 |
| masses5_N3 | 6.52 | **0.935** (0.922 to 0.959, 5) | 0.999 (0.995 to 1.003, 5) | 0.924 |
| masses5inf_N2 (mplp_lex) | 13.07 | **0.965** (0.953 to 0.970, 5) | 0.998 (0.976 to 1.005, 5) | 0.905 |
| masses4_N3 | 1.54 | 0.966 (0.961 to 1.243, 7) | 0.999 (0.990 to 1.290, 7) | 0.944 |
| rand_t8_x5_m20_s1 | 1.33 | 1.001 (0.990 to 1.017, 7) | 1.001 (0.997 to 1.012, 7) | 0.997 |
| pop_021 | 0.09 | 1.011 (0.776 to 1.011, 7) | 1.000 (0.767 to 1.000, 7) | 1.000 |

The first batch of masses4_N3, pop_021 and rand_t8 ran on a node with load 102 to 107 (all three binaries show outliers of +30% to +50%, the A/A included); the table is the repeat (`out_time_b`), also on a loaded node a422: the unloaded minimum of each binary agrees (1.49 s against 1.54 s). The retry costs about a third of the gain: 6.5% to 6.9% on masses4_N4 and masses5_N3, 3.5% on masses5inf_N2.

**Decision.** The criterion was sets equal to main everywhere with facet-row-only differences and a gain that holds: met. K = 1000 stays the default (K = 4000, section 10, is not needed).
