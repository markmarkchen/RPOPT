# Review of profile-doc 4d642116 (Fable, profdoc-review), read only

Verdict: merge after named fixes (text, one mapping rule, regenerate tables; no new runs).
Paths: tex = Report/rust migration report/profile/mplcp_profile.tex; an = ppopt_rs/bench/profile_doc/analyze.py.

## What holds (recomputed from raw/cg.tar.gz, raw/hw, json)
- Areas: exclusive Ir sums to the solve total exactly; no double counting. build_cand inclusive equals class 6 of Section 3 (pop_021 492,277 vs 491,454 kinstr), so member tests are not in "build"; initial_region does not call build_cand.
- Counters: perf_event_open attr correct (pinned, user only), taskset, enabled = running to 0.02%, A/A cycles 0.991 to 1.018 confirmed.
- pop_014, pop_021, masses4_N3 and the IPC table match the data. CPI shares 27/54/19/14%, L1d +50 to 70%, "10 of 13, 3 to 23%", build 68 to 92% all reproduce. Cycle ratios equal time ratios within 0.007.
- New code is examples only plus feature alloc_count; no src/ change. Degeneracy note: clean log, no dangling refs, 11 pages. No em dashes; tables inside margins.

## High
1. Build-bound conclusion contradicts Table 15 (tex:509, 585, 588). The floor is in instructions; the "ratios seen, 0.84 to 0.97" are times that already include the IPC gain. Like for like: rand_t8 floor 0.65/0.70 vs measured instructions 0.96/1.03; pop_097 0.83/0.80 vs 1.01/0.97. So non-build work costs 17 to 33 points of the winner's instructions; in time the floor is about 0.57 (rand_t8) and 0.75 to 0.79 (pop_097) vs 0.84 and 0.91 to 0.96. "Sit just above that floor" and "a larger win needs a cheaper build, not a cheaper search" are not supported: the search is the larger remaining lever on these two. Fix: compare instructions with instructions, state both levers.
2. The 0.65 to 0.89 range (tex:509, 585) silently drops rows of the same table: pop_081 1.008 and parametric_daqp on masses 0.93 to 1.28. Say "against the fastest complete solver, pop_081 excepted".
3. pop_081 verdict (tex:594, also 375, 602): "fixed cost of the first region" is not what the data show. initial_region is 173 kinstr, the other three builds are 494/3 = 165 each, vs 137 for parametric_daqp. Every build is about 20% dearer (box chain 200 k vs 54 k, LP saving only 135 k). Reword to a per-build excess with almost no search to offset it.

## Medium
4. Extra-region estimate is an identity presented as two facts (tex:577, 598): ratio x (1 - share) = ratio x R_pd/R_mplcp = the per-region ratio of Table 17. "Extras explain three quarters, and mplcp is still 10/22/10% slower per region" is one number twice. Say so, and add a half-cost column beside the 2x one. Unlabelled as estimate at tex:602 ("the whole of the loss") and in the degeneracy pointer ("is mostly the extra regions").
5. Setup area is contaminated (an:168-170): mplcp search helpers fall through to the catch-all `rpopt::` rule (idx_settled, ACache::ensure, daqp_certainly_empty, lex_lemke, tableau_for_gram, build_cand self): 113 of 202 kinstr on pop_014, 407 of 732 on pop_009, 322 of 524 on pop_059, 152 M on rand_t8. Search is understated and "allocation and setup second" overstated. Add an `algorithms::mplcp::` rule after `rb`, regenerate Tables 6, 7, 9 and tex:447, 592-593. Allocation itself is sound (92% malloc family).
6. tex:592: "class 3a, 0.071 ms of the 0.079 ms gap" is wrong. 0.071 is the whole search difference vs p2 to p5; 3a is 0.072 absolute (tex:375 says so).
7. tex:505: masses4_N4 combinatorial dTLB 0.22 "is one outlier run": all three tasks give 0.21 to 0.23 (also L1d 3.3, same node a021). Call it unexplained.
8. tex:563: "the excess is the same on every region" has no per-region data behind it. Delete.
9. "A third to two thirds of the instruction gap" (tex:535, 539, 602): a share of a net gap whose terms have opposite signs (pop_009: search +2.07, build -2.23, net 0.73). Give Minstr and say "of the net gap".

## Low
- tex:489: ms is the median of the pass, not the mean; "within 0.03" fails for pop_021 and pop_010 (0.033, 0.034).
- tex:539: allocation counts are allocator-independent; only the instruction shares are glibc. Say timings here are glibc too.
- tex:482: pop_059, pop_021, pop_010, pop_081 ran all five tasks on one node (a029).
- tex:586: "(fewer branch misses)" is an association, as tex:504 already says.
- tex:585: "78% to 98% of the other solvers": comb_graph on pop_059 is 76.1%.
- tex:383-385: "masses (pending)" stub; name task #159 or drop.
- degeneracy.tex:558: "Section 10 measures" is now a pointer.
- Layout: pages 12 to 20 are nine float-only pages between text on 11 and 21; Fig 6 fills half of page 12 with unreadable tick and legend text (3 columns, larger font); Fig 1 scatter labels overlap.
