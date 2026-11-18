# Review of gs7 6df939e7 (Fable, gs7-review), read only

Verdict: MERGE AFTER FIXES. Numbers hold; the "unexplained rises" paragraph and its README echo need rewording.

Verified: goal_status_7.py rerun on the committed raw records reproduces report.txt byte for byte. 63 unique re-timed + 48 carried = 111, none doubled or missing. Against complete 105, geomean 0.617, median 0.754; against any 99, 0.635. The six above 1 match. 0 of 159 region pairs differ. No em dashes. Method parity with goal status 6 holds (manifest of the 46 inherited, pair tasks over 5 s incl. pop_047, pop_091, node and load in every record; competitor cross-run medians 0.994 to 0.999). pop_010 node effect supported (3 of 5 tasks on a033 with every solver 1.2-1.4x slower; the two on a005/a008 reproduce goal status 6 to 0.1 ms, ratios 1.03, 1.04). pop_086 within noise (A/A 1.028; with the copy's times 0.984 vs parametric_daqp), so 105 is 105 plus or minus 1.

## Findings
1. HIGH (mplcp_goal_status_7.md:174, README:162): the four rand rises are confounded with one node: all 16 tasks ran on a009 at load 86-96 (goal status 6: a055/a056, load 50-63). Competitors rose 1.02-1.06 on these four (0.994-0.999 is the 46-problem median); the net rise is the ratio rise 4.7-6.4%, not "5% to 10%". Goal status 6 had one task of rand_t8_x6_m18_s0 on a loaded node (a013, load 117): mplcp 1151 ms, ratio 0.876; goal status 7 gives 1156 ms and 0.872. Sister problems elsewhere did not rise (rand_t8_x6_m24_s0 0.993, rand_t10_x6_m24_s0 0.969, rand_t6_* 0.99-1.02). Per-task A/A on a009 0.957-1.084, wider than the effect.
2. HIGH (same line): "alloc-cut was not measured on them" is wrong: mplcp_alloc_cut.md:71 has rand_t8_x5_m20_s1 as control 0.996. Chain skip at 3.667 paired on all four, n=9: 1.004, 1.001, 0.998, 0.998 (mplcp_chain_skip.md:142,143,159,160). Chain thin 1.008 (mplcp_chain_thin.md:75). The skip fires on 14% of rand_t8_x6_m18_s0 builds (mplcp_chain_skip.md:85), not 0-1%. Reword: "most likely a node effect (a009); regression not excluded until the paired check".
3. MEDIUM (:174): pop_016: all 5 tasks on a033; the rise comes from two tasks with A/A 1.048 and 1.059; the other two match goal status 6 (54.0 vs 53.6 ms). Call it noise.
4. MEDIUM (:126, README:433): about 62% of the geomean drop 0.638 to 0.617 comes from the 17 added rows, whose "before" is goal status 4 (so it includes everything merged since then). Say so next to the figure.
5. LOW (time_task.py:16-19, :12): reversing a per-alternation random shuffle does not balance order: 12 of 27 pair groups ran the same order every alternation. Harmless (earlier/later A/A median 1.001 over 289 tasks) but the "now in effect" claim is wrong; fix by seeding without alt.
6. LOW (:30): A/A range 0.983-1.028 is over per-problem medians; single tasks range 0.865-1.121 (3.8% outside 0.95-1.05). Label it.
7. LOW (README:162): "masses problems 0.90 to 0.93" -> 0.90 to 0.94 (masses3_N2 and masses5_N3 0.938).
8. LOW (:16): single-competitor rows fair for the counts (worst pop_076 0.793); state the geomean may be slightly optimistic.

## Bisect plan
One array, 5 problems x 5 alternations, each task shuffled: gs7 binary, gs7 copy (A/A), cached goal-status-6 binary, gs7 with MPLCP_CHAIN_SKIP_T=0, gs7 with chain-thin at its pre-repair mode. If gs7/gs6 within the A/A spread: close as the a009 effect. If above 1.03 and neither switch restores it: alloc-cut by elimination; confirm with the cached 41533d22 binary.
