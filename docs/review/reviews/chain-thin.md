# Review of chain-thin 7e4a5059 + e8ee36a4 (Fable, chainthin-review), read only

Verdict: FIX FIRST (small fixes), then merge with default 2; bit 2 is sound, bit 1 stays behind the switch.

## Findings (paths under ppopt_rs/)
1. HIGH. Lib tests cannot compile: `engine_bound_mode` now returns a 3-tuple but src/boxlp.rs:1067 still has `let (x, g) = engine_bound_mode(...).unwrap();`. No `cargo test` ran on the branch; the gate used release binaries only. Fix: `let (x, g, _) = ...`.
2. HIGH. Default not changed: src/boxlp.rs:262 still `unwrap_or(0)`; header (lines 11-40) still describes the cap as the acceptance rule; README has no entry.
3. MEDIUM. Gate is 157 because 6 tasks hit the 10 min limit in every label, main included (`*.out.tmp` left in gate/hash_*): masses10_N2, masses15_N2, rand_t20_x5_m15_s0, rand_t20_x5_m20_s0, rand_t30_x5_m15_s0, rand_t30_x5_m20_s0. The note does not say so. These are the high-dimension set incl. the #118 problem. Soundness is covered (box cut from 10 params covered by rand_t10..t16 in the 157; audit ran all 6 at cut default and 0 with 0/0 drops); set identity is not. Rerun those 6 for main and the chosen default with a longer limit.
4. MEDIUM. No timing for setting 2; all 79 timing files compare main with 3. rand_t8 +0.8% is real: 7 of 7 ratios above 1 vs both main copies (1.002..1.012), A/A 0.997..1.004, one node. Gate outputs point at bit 1: engine LPs 8073 (main), 7854 (2), 7075 (3); fallbacks 1368, 1148, 367; row LPs do not rise (rev_dual 22283, 22064, 21285) yet time rises, so the cost is bit 1's own work: `complete_basis` (src/boxlp.rs:524: a Vec and a sort over all m rows per call, Gram-Schmidt), then fill_w, fill_r and an O(mn) check, paid also when the vertex is rejected (most attempts on masses: 0.34 repaired vs 3.65 still failing). Bit 2 alone gives 85-93% of the LP reduction (7.27 / 5.68 / 5.25 vs 6.94 / 5.26 / 4.75). Hence default 2, confirmed by one small array (main, main#2, 2, 3 on rand_t8_x5_m20_s1, masses4_N3, masses5_N3). If 3 beats 2 on masses by more than it loses on rand_t8, take 3.
5. Bit 2 soundness holds. Outer box (blo, bhi) from src/algorithms/mplcp_build.rs:752-758: the theta box propagated through the region's rows (all rows of e, before the live filter); not the parent box, not built from chain results; constant for the call (`ob`), so no order-of-updates issue (accepted bounds only reach gaps[]/pts[], never outer). Same assumption main already uses in certify (D_q) and engine_bound (min with outer_g). Signs right for both sg (boxlp.rs:694 matches 304 and 1030-1031); clamping outer_g at 0 only when x_k already outside, which widens. Never tighter than truth. LOW design: bit 2 returns before the one-off rebuild_state retry (line 782); consider accepting only when `rebuilt` is true; price by counters. LOW: gap-accepted points enter pts and the tight-point keep test (mplcp_build.rs:841), only keeps rows.
6. Bit 1 invariants kept (gs_add 1e-6 + fill_w; vertex recomputed as W b_T and checked on every row (line 590); slacks marked stale; y only orders candidates; infeasible vertex returns false). LOW: line 538 `partial_cmp(..).unwrap_or(Equal)` can panic in sort on a NaN slack (Rust 1.92 checks total order); use `total_cmp`.
7. Setting 7: one extra set [7,37,40] on masses5_N3.theta_1e3 (7802 vs 7801); from bit 4 (engine started at the last chain point returns another optimal vertex). QP-check before bit 4 is ever proposed.
8. Lean: yes, a short round, not blocking: acceptance without the cap at a point that need not be a vertex or optimal; check the existing model of certify assumes neither s_T = 0 nor optimality, then add min(g, outer_g).
9. No em dashes.

## Before merge
1. Fix boxlp.rs:1067; unit tests for bit 2 (gap above cap, bound holds, both signs) and bit 1 (start inside a face).
2. Timing array of item 4; set the default at boxlp.rs:262; update header, README, note (the 6 timeouts, why 2 or 3).
3. Rerun the 6 high-dimension programs, main and default, longer limit.
4. Cluster tests: lib unit tests (boxlp::engine_bound_tests), tests/box_118.rs, tests/box_cut.rs, tests/mplcp_guard_frac.rs.
5. total_cmp at line 538.
