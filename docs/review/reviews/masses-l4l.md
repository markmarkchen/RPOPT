# Review of masses-l4l ab4cacd4 (Fable, l4l-review), read only

Verdict: merge after fixes. Totals right; per-class split misaligned; the rescale has a better form in the committed data.

## Findings (file bench/results/mplcp_masses_l4l.md)
1. HIGH, lines 44, 48, 66: "failed builds 76/0, 407/0, 1171/0" compares against zero. parametric_daqp's rejections are on its side but inside its search row (p3 law, p4 DAQP, p5 LP: 47, 94, 1022 ms; 8,809, 9,090, 190,259 sets rejected). So "search" nets mplcp's facet search against pd's rejection tests, and "failed builds" nets against nothing; on masses4_N4 this gives both "-366 search" and "+1171 failed". Fix: split pd's column into generation (p1+p2+p7) and rejection (p3 to p5), table below. Line 66 "407 ms, 13%" becomes "+313 ms over pd's own rejection tests".
2. HIGH, line 23: uniform build factor. The unlogged profile already has thin and other builds apart (classes 6a, 6b). Rescaling each band to its own class total gives factors thin 1.10, 1.05, 1.09 and other 0.93, 0.94, 0.93 of the uniform one: the log inflates thin builds less, not more. Like-for-like becomes 0.906, 0.993, 0.924 (estimates), so masses5_N3 is at or below 1. Line 23's last sentence and line 67 name the wrong direction as the risk; resolution about +-0.03 is honest. Fix in resid.py:37 (two factors).
3. MEDIUM, lines 50-59: the band table scales pd's region lines to p2 to p6, spreading pd's rejection cost over regions (fp 1.14 on masses4_N4). Scaled to p6 only, pd is 1452, 3232, 1669, 356 there: mplcp 10-11% cheaper below 1e-4, equal at 1e-4 to 1e-2, 22% dearer above 1e-2. "Cheaper in every band below 1e-2" fails on masses4_N4.
4. MEDIUM, line 42: pd builds 2,448, 3,868, 13,557 sets for 2,292, 3,504, 12,346 regions (pdaqp.rs:827, gen_cr_from_kkt returns None), so the "successful" row holds 156, 364, 1,211 pd failed builds. Their cost looks near zero (estimate). State it.
5. MEDIUM: only-mplcp vs shared failed builds not separated (no parent in F lines, pd does not log rejected sets). The pro rata column is an assumption; say so at line 44 too.
6. LOW: log/ not committed, so analyze.py and resid.py cannot be rerun; buckets.py:47 and chk.py:2 hard-code /tmp/l4l_out. No em dashes; estimates labelled.

## Corrected residual (ms, mplcp / pd, two-factor rescale, estimates)
| class | masses4_N3 | masses5_N3 | masses4_N4 |
|---|---:|---:|---:|
| builds (pd: p6) | 633 / 868 | 2262 / 2963 | 5163 / 6710 |
| candidate search (pd: p1, p2, p7) | 131 / 26 | 369 / 38 | 947 / 291 |
| rejection (failed builds; pd: p3 to p5) | 76 / 47 | 407 / 94 | 1171 / 1022 |
| other | 13 / 0 | 34 / 0 | 130 / 0 |
| net | -89 | -23 | -612 |
masses4_N4: failed builds 11.2% of mplcp's solve but only +149 ms (1.4%) over pd's rejections (in line with lever C). masses5_N3: 7.9%, excess +313 ms (6.1%).

## Levers, bound as share of mplcp's solve (4_N3, 5_N3, 4_N4), all removed entirely
1. Cold Chebyshev re-solve after the warm one in failed builds (674, 1534, 5968 calls, always paired): 2.6, 3.5, 5.1%. Lever C's dual-bound item; needs LP duals in solver/, not mplcp-only.
2. Warm Chebyshev of Empty and Thin: 2.5, 2.8, 4.0%; no cheaper exact proof known (thin-check, facet-pair).
3. Zero-pivot scan 3a: 6.6, 4.7, 4.9% gross, the largest mplcp-only class; satpath's area. Member tests all empty (3c): 4.0, 3.2, 3.8%, closed by infeas-proof.
4. Retry second calls 0.5, 0.8, 1.6%; Undecided 0.1, 0.7, 0.9%; Singular 0.1, 0.5, 0.8%.
No new mplcp-only item exceeds 5%; against pd only masses5_N3's rejection excess (6.1%) and search (+331 ms, 6.4%) are real gaps.
