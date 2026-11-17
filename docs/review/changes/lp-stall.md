# lp-stall: stall rule of the revised simplex (lever B of `mplcp_build_analysis.md`)

Branch `lp-stall` on main `d62077a`. Results, tables and method: `bench/results/lp_stall.md`. Gate scripts: `bench/lp_stall/`. **Not merged. Status after the Fable review: bug fixed (phase-1 stall), K = 1000 fails the merge rule (2 QP-confirmed regions lost on mplcp masses4_N5); K = 4000 keeps all sorted sets (section 5).**

## 1. Problem

About 2.4% of the LPs of the masses programs hit the revised simplex's iteration limit (`50 (2n + m + neq) + 1000`, about 6,200), are refused (`Undecided`) and are solved again by the dense tableau. That is 13% of the masses4_N4 solve for mplcp and 14% for the winner (`mplcp_build_analysis_b.md`, finding 5).

## 2. What the stalls are (measured, 1,535 captured stalls and whole-solve census)

- Numerical cycling on a plateau: the objective stops moving after about 100 pivots (last improvement of the best objective: median iteration 62), then the iteration revisits 30 to 879 bases (one basis up to 1,001 times) while the objective changes in its 9th digit (the basis inverse is never refactorized). Bland's rule is on for a median of 0 iterations. No numeric state ever repeats bit for bit (0 of 1,535), so an exact-repeat test cannot fire.
- Size does not predict it (n = 8 to 11, m 26 to 89, like many finishing LPs).
- The tableau alone: median 111 pivots on these LPs, but 13.4% of them take more than 5,000 pivots there too.
- A 1% sample of finishing LPs has gaps of at most 430 iterations, but the census (every LP of a solve) finds finishing LPs with plateaus of 1,000 to 6,000 iterations (masses4_N4: 909,187 finishing, 7 above 1,000, 3 above 2,000, longest 6,177 iterations). They are the same noisy cycles that escape by chance.

## 3. Change

`src/solver/lp_rev.rs`:
- `Stall` (`STALL_EPS = 1e-9`, `STALL_K` = 1000): at the start of each iteration of a phase with an objective (not the zero-objective feasibility loop), the objective (`objective`: sum of the artificials in phase 1, dual objective `b'y` in phase 2) is compared with the best so far; a phase with no drop of more than `1e-9 (1 + |best|)` in `K` iterations returns `Out::Stalled`, i.e. `Rev::Undecided`, and the tableau runs, as after the iteration limit. The rule only reads the state. Cost: one O(n) sum per iteration (below noise in the timings).
- `REV_STALLED` counter; `solver::lp::{set_stall_k, stall_k, rev_stalled, STALL_K_DEFAULT}`; `RPOPT_LPSTALL=<k>` in `region_hash` (0 = off). MAP row added.
- Feature `stall_probe` (off by default): per-iteration trace and whole-solve census (`examples/lp_stall_probe.rs`, `lp_stall_census.rs`). `src/solver/lp_core.rs`: dense pivot counter under the feature, `set_stall_k` wrappers.
- Tests: `tests/lp_stall.rs` with two captured stalling LPs (`tests/data/lp_stall_{a,b}.txt`, floats as hex bits) and a finishing LP; 3 unit tests of `Stall` in `lp_rev.rs`.

## 4. Results (details: `bench/results/lp_stall.md`)

- **Replay, bit-identity on the captured LPs:** 135,675 records (96,967 finishing, 1,535 stalling, 37,173 other refusals), rule on and off: 0 bit mismatches; the rule takes 1,534 of 1,535 stalls (the other has no objective).
- **Gate, K = 1000, main `d62077a` against the branch:** 370 of 377 runs identical (mplcp 160 of 163, graph 154 of 157, mplp_lex 56 of 57); walk_scale 50 of 50. The 7 others differ in facet-row count and row hash, and on two runs in the sorted sets: **mplcp masses4_N5 loses 2 regions** (68,286 to 68,284), graph masses5_N4 gains 1.
- **Cause and the limit of the approach:** each difference comes from the rare finishing LP (plateau above K) that now gets the tableau's answer. A sweep of K (2000, 3000, 4000, 5000) on the 7 problems still leaves differences at K = 5000 (three problems; the longest finishing LPs run 5,476 to 6,177 iterations). **No rule that ends the attempt before the limit is bit-identical on every finishing LP.** The task asked for approval in that case.
- **Time** (release, 1 CPU, paired, A/A 0.99 to 1.04): masses4_N4 0.900, masses5_N3 0.924, masses4_N3 0.944, masses5inf_N2 (mplp_lex) 0.905; pop_021, rand_t8, masses6one_N1 0.99 to 1.00.
- **Tests:** `lp_stall`, `lp_status`, `mplcp_certificate`, `mplcp_undecided`, lib: all pass.

## 5. After the review (details: `bench/results/lp_stall.md` section 10, `docs/review/reviews/lp-stall.md`)

- **Fixes:** a phase-1 stall now reaches the tableau (it was read as "phase 1 done"; new test, which fails on the old code); the stall test is acted on after the optimal exit; the rule gives up when the gap reaches K (was K + 1); doc comment corrected (census 6,177, not 429).
- **Classification at K = 1000 (exact rational recheck, QP at the exact centre):** mplcp masses4_N5 lost [14, 29, 55, 58, 76] (radius 1.10e-8, QP agrees, covered by another region) and [6, 8, 21, 43] (radius 4.41e-8, QP agrees, **covered by nothing**): both QP-confirmed, so the merge rule fails. graph masses5_N4 gained [6, 12, 44, 61]: exact radius -4.5e-11, an empty set (QP finds [4, 5, 6]). Cause: diverted finishing LPs on which the tableau also gives up: `undecided_count` +20 (mplcp masses4_N5: 22,743 to 22,763) and +127 (graph masses5_N4).
- **Re-gate, fixed code, K = 1000:** identical to the first gate (370 of 377 runs identical, walk 50 of 50).
- **Re-gate, K = 4000:** sorted sets equal main on 377 of 377 runs and 50 of 50 walk variants; 4 runs differ in facet-row count and row hash only (mplcp masses5_N4, graph masses3_N7 and masses5_N4, mplp_lex masses5inf_N2). Time 0.965 (masses4_N4), 0.979 (masses5_N3), 0.988 (masses5inf_N2) against 0.900, 0.924, 0.905 at K = 1000.
- **Tests:** `lp_stall` (2 tests), `lp_status`, `mplcp_certificate`, `mplcp_undecided`, lib: PASS on the fixed code.

## 6. Decision for the user

1. K = 1000: about 10%, but loses 2 QP-confirmed regions on one problem: fails the merge rule.
2. K = 4000 (set `STALL_K_DEFAULT` to 4000, one constant): sets identical on every run, 1% to 3.5% gain; the facet-row hash still differs on 4 runs.
3. Keep main.

The default in this branch is still 1000.

## 7. Not done

- Refactorizing the basis inverse at a plateau; the dense path's own plateau (13.4% of the stalls take 5,000+ tableau pivots).
- Timing at K = 1000 after the review fixes (the first timing, section 8 of the results, is of the code before the fixes; the changes are an O(1) reordering).
