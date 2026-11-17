# Review: goal status 5 (goal-status-5 ff5097a on 13aff10), Fable, 2026-11-17

Verdict: MERGE AFTER NAMED FIXES. Timing method and all counts check out; the chart is missing from the commit, and the "gap is the neighbour search" reading is stronger than the census supports. md = bench/results/mplcp_goal_status_5.md.

## Must fix
1. The SVG is not in the commit: ppopt_rs/.gitignore:2 ignores *.svg, so mplcp_goal_status_5_profile.svg is untracked; md:121 embeds it and handoff_goal_status_5.md:3 names it. Fix: git add -f it, or drop the embed and point to bench/gs5_profile.py.
2. SVG labels clipped at the right edge: viewBox 1500 wide (bench/gs5_profile.py:25); right-column labels from x=1405 ("387,633 ms (clipped)" masses3_N4 geometric, "178,304 ms (clipped)" pop_002, "54,255 ms (clipped)" rand_t12) run 10-17 px past the edge. Fix: W = 1540, or shorten to "(clip)". Otherwise the chart is sound.
3. Gap-by-phase table (md:246-261) overreaches on the small POP problems. The census is one cold instrumented solve and does not reproduce the release gap it splits:

   | problem | release gap ms | census gap ms | mplcp census / release |
   |---|---:|---:|---:|
   | pop_009 | 0.21 | 2.25 | 2.17 |
   | pop_014 | 0.07 | 0.04 | 2.33 |
   | pop_059 | 0.50 | 0.89 | 1.24 |
   | pop_010 | 0.22 | 1.07 | 1.19 |
   | pop_021 | 7.3 | 18.8 | 1.14 |

   Winners inflate far less (pop_021 71.28 vs 71.67, pop_009 1.80 vs 1.66). md:255 "neighbour search (55% of the gap)" for pop_009, but other construction there (1.75 ms, 43%) is larger than search (1.45 ms, 36%); pop_014 0.45 vs 0.40. md:261 "LP columns equal or smaller" skips that column: at 4 parameters mplcp's construction is 0.83 / 0.51 / 1.99 ms vs 0.94 / 0.74 / 1.28. The census search column includes Case-2 member tests with their DAQP and LP time; the callgrind search group in mplcp_search_cut.md:7 (14-26%) excludes LP kernels, box chain and builds.
   Suggested md:261 reading: "On the small POP problems the census points at the neighbour search (33% to 51% of mplcp's census time against 2% to 13% for the winners' candidate tests), but this is an indication, not a measurement. The census is one cold solve with two clock reads per LP call and many short timed sections; it inflates mplcp by 1.14 to 2.3 times against the release timing on these problems and the winners by 1.0 to 1.1, and the census gap is 2 to 10 times the release gap on pop_009, pop_010 and pop_021. Its search column includes the Case-2 DAQP and LP time, where the uninstrumented callgrind split of mplcp_search_cut.md (search code outside the kernels) gives 14% to 26% on pop_021 and pop_010. At 4 parameters (pop_059, pop_014, pop_009) 'other construction' is as large as the search (32% to 43%). A callgrind inclusive split of mplcp and the winner on these five problems is needed before choosing a lever." Change md:253-256 and 259 from "neighbour search" to "search (census, unconfirmed)", pop_009 to "search and other construction"; same in handoff_goal_status_5.md:6 and the README clause.
4. The "next lever" (md:261, handoff:6: facet-has-nothing-across proof before the member loop) was measured and rejected on main 04e3be4 (search-cut cleanup: early exits 7-15% of solve, net at most 1-3%, not built). Cite that result or drop the lever.
5. README conflicts with main (git merge-tree 04e3be4 ff5097a: README.md line 162). Resolve by hand. "below the best of any kind on 97" should read "at or below".

## Should fix
6. masses5_N3 labelled "above" on a noisy pair (md:114, md:78): its own A/A is 0.953 over 3 A/A tasks of 2 solves, not the "9 tasks" of md:16; 1.083 with a 5% A/A offset is within this problem's noise. Five above 1.07, three within noise, or flag it.
7. The "tasks" column misleads for the pair design: for the seven problems above 5 s, 9 or 12 counts all pair tasks; each ratio and the A/A rest on 3 (bench/goal_status_5.py:44, n=len(rs)). Say so in md:10 or print tasks per pair.
8. Competitor set chosen from stored times within 10% (md:9), while competitors moved by more than that across runs (rand_t10_x5_m20_s0: parametric_daqp stored winner, now 0.678 with graph 0.786, md:68). Seven rows had one competitor only (pop_009, pop_014, pop_083, pop_049, pop_053, pop_081, pop_028). Add one caveat line; matters for near-1 rows (pop_086 0.996, pop_097 0.962, pop_073 0.958).
9. Combined comparison (1) is staler than (2): target chosen by ratio (2), so masses3_N4 (1.005), masses5_N2 (1.209), masses6_N2 (1.090) keep stored (1) ratios; 97 is conservative. One sentence at md:82.

## Checked and fine
Method (per-task ratio, median over tasks, A/A the same, best other = largest ratio, parametric_daqp left out on masses for (2)); honesty of the mix (md:15, md:82); no problem outside the target plausibly crosses 1 (highest stored outside 0.900); counts recomputed (38, 40, 33; 35, 37; 22 and 5; 103 = 65 + 38, 97 = 62 + 35; per-band rows); 10 rows spot-checked; profile tables against the CSV; other construction on masses worded as unverified at md:123 (add "(census column, cause not re-verified)" at md:257-258); no em dashes.

## Low
masses4_N4 16342 regions vs 16343 in goal status 4 (presumably lemke-regress slivers); a word in the caveats.
