# Review of chain-skip 14ee00ae (Fable, chainskip-review), read only

Verdict: merge with T = 3.667 as is, after wording fixes. No code change needed.

## Findings
1. Medium: the write-up and README misstated where the losses are. `mplcp_chain_skip.md:11` said gains of 8 to 30 percent where the rule fires on every build and at most 3 percent loss where it fires in part; four problems that fire on every build contradict it (rand_t10_x5_m15 1.018, rand_t12_x5_m20 1.005, pop_004 0.973, rand_t20_x5_m20 0.960). README:167 said 0.89 to 0.92x on rand_t12, t14, t20, t30 (real range 0.89 to 0.96; rand_t12_x5_m20 neutral). `mplcp_chain_skip.md:164` said effects under about 2 percent are noise, wrong for the three losses below. (Fixed.)
2. Low: the three losses are real but small; all nine alternations above 1: pop_030 1.023 to 1.037 (A/A 0.990 to 1.007), rand_t10_x5_m15 1.005 to 1.033 (0.994 to 1.009), rand_t10_x6_m18 1.010 to 1.025 (0.993 to 1.015); pop_084 1.008, 9 of 9 above 1, marginal. Every claimed gain is disjoint from its A/A range; rand_t30_x5_m20 has one alternation at 1.083 and an A/A median of 0.977, so quote about 0.93.
3. Low: no simple refinement separates losers from winners: an nt floor fails (losers at nt 7 and 10, winners at 6 to 30); region count, minimum m_c and partial-fire share fail (pop_011 fires on 57% and gains 7.6%, pop_030 fires on 52% and loses 3%). T = 3.5 would stop firing on rand_t10_x5_m15 (35 live rows) and rand_t12_x5_m20 (44 vs 42) by arithmetic; effect on pop_004, pop_068, pop_011, pop_073, pop_030 unknown (only lt_3.667, lt_4.5, lt_6 counters exist). Optional follow-up.
4. Soundness holds: with skip_box, bbox is None (mplcp_build.rs:822), so the row test (875-919) goes to the projection test and lp_row_binds; boxflat stays None and box points are consumed only as parent_box (mplcp.rs:7079, 7203); the root and every parallel-path item already carry None (7060, 7479); centre and hints come from prep, not the box; guard.note is not called for skipped builds (the chain counter counts chain builds only, as documented); the live count is computed before the chain and does not depend on parent_box, so the fire set is the same with the skip on or off.
5. Low: tests/mplcp_chain_skip.rs:35 resets T to 0.0 rather than the default (harmless in a one-test file); nothing asserts the default 3.667.

## Standing (goal status 6)
pop_081 1.206 to about 0.85: above 1 goes from 6 to 5 (106 of 111). Already below 1 and moving down: pop_054 0.930 to 0.74, pop_073 0.919 to 0.71, pop_085 0.884 to 0.81, pop_068 0.808 to 0.76, pop_056 0.774 to 0.68, pop_004 0.803 to 0.78. Unchanged: pop_021, pop_010 (0 fires), pop_014, pop_059, pop_009 (below 6 parameters, not on lp_path). pop_010 gains only at T = 6 (0.863), which costs 4 to 12% elsewhere.

## Merge requirements
- Slow-tier tests not needed: they use masses4_N3 and masses15_N2, which fire on 0 builds at 3.667.
- Lean: no new round; note in the next round that the skip is the existing bbox = None branch.
- Gate: the hash gate (163 + 50, T = 3.667, 4.5, 6) ran with T through the environment on 7a969cef; on the default build (14ee00ae) only the tests were rerun; the difference is the parse line and the default value, so the path is the same.
- No em dashes.
- Optional after merge: an lt_3.5 counter and timing T = 3.5 on pop_004, pop_011, pop_030, pop_068, pop_073, pop_084, rand_t10_x5_m15, rand_t10_x6_m18.
