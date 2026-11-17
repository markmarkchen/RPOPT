# Review of goal status 6 (753023e4)

Reviewer: Fable (gs6-review), read only. Verdict: merge after named fixes. The numbers hold; the fixes are wording, one wrong README sentence and two table-format slips. All eight were applied in 5d207932.

## What was checked

- Re-ran `bench/goal_status_6.py` on the unpacked `time_out.tar.gz` (260 records): the output equals `report.txt` line for line, except the lines that need the goal-status-5 records (finding 3).
- Recomputed medians of ratios independently for 12 problems: pop_014 1.215, pop_081 1.206, pop_059 1.152, pop_009 1.116, pop_021 1.106, masses4_N3 0.964, masses5_N3 0.989, pop_010 1.021, pop_028 0.848, masses4_N4 0.846, pop_097 0.957 and pop_045. All match the results file and the README, as do the end-to-end ratios.
- Combined standing 105 and 97 of 111, geometric means 0.638 and 0.658 over all 111: reproduced.
- Design: 1 CPU, 1900M, shuffled order per task, A/A in every short task, one task per (problem, alternation, pair) above 5 s, node and load recorded. Complies with the timing rules.
- Construction is solver-independent: `examples/alg_time.rs:51` loads before the algorithm is used, and the raw load of X over the load of mplcp has a median of 0.976 to 1.006 per solver. The first process of a task loads 1.77x slower (cold file), so the per-task median construction time is the right choice.
- The mixing of the 65 stored goal-status-5 ratios with the re-timed ones is labelled correctly in both files; the geomean set is right.
- No em dashes.

## Findings

1. Medium: wrong README sentence ("Sixth measurement" bullet). "End-to-end ratios differ from solve-only ones by at most 0.11 (pop_059 1.15 to 1.11)" is false. pop_059 moves 0.046; the largest moves are pop_081 (1.206 to 1.034, 0.17) and pop_014 (1.215 to 1.098, 0.12). Fix: "by at most 0.17 (pop_081 1.21 to 1.03; pop_014 1.22 to 1.10)".
2. Medium: "105 vs 103" stated too firmly in the README. masses5_N3 rests on 3 tasks with ratios 0.989, 0.989, 1.013; masses4_N3 on 5, ranging 0.939 to 1.009. Both crossings are inside the noise band, and the README gave the box-chain cause as fact while the results file says "likely, not re-verified". Fix: "105 (103 in goal status 5; the two crossings, masses4_N3 and masses5_N3, are within noise, likely the chain guard)".
3. Medium: the goal-status-5-dependent results were not reproducible from the commit. The cross-run table and the 156-of-159 region check read `~/rpopt/gs5/time_out` on the cluster, which was not archived. Fix: archive the goal-status-5 records in `mplcp_goal_status_6_raw/`, or state their path in the Method section.
4. Medium (inherited): parametric_daqp returns fewer regions than mplcp on some non-masses problems but counts as a complete-partition reference there (pop_028 81,255 vs 82,118, its only competitor; pop_097 20,476 vs 20,574; pop_021 678 vs 679). The region check compares each solver only with itself in goal status 5, so this was invisible. No count changes. Fix: a caveat line in the results file and a cross-solver count line in `goal_status_6.py`.
5. Low: two tables would not render (no blank line before them); the script printed them that way.
6. Low: pair order on long problems. `time_task.py` seeds the shuffle per task, so a two-label pair can get the same order in all 3 alternations (sampled masses4_N4 and pop_097 records were mostly mplcp first; the full count was not finished). Each process does a warm-up, so the bias is likely small. Fix for next time: alternate the order by alternation parity.
7. Low: the end-to-end A/A is not independent evidence; with a shared construction term it equals the solve A/A by construction. Say so.
8. Low: the header of `examples/alg_time.rs` documented four output columns.
