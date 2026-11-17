# Review of goal status 6 (753023e4)

Fable review, one-shot. Verdict: merge after the fixes below; the numbers hold. Fixes applied in the follow-up commit.

## Findings

1. README "Sixth measurement" bullet: the end-to-end against solve-only difference is at most 0.17 (pop_081 1.21 to 1.03; pop_014 1.22 to 1.10), not 0.11. Fixed.
2. README standing cell and bullet: "105 against 103" stated the box-chain cause as fact. Now: 105 (103 in goal status 5; the two crossings, masses4_N3 and masses5_N3, are within noise, likely the chain guard). Fixed.
3. Reproducibility: the goal-status-5 task records used for the cross-run table and the 156-of-159 region check were not in the repository. Added as `bench/results/mplcp_goal_status_6_raw/gs5_time_out.tar.gz` (255 records from `~/rpopt/gs5/time_out`); source stated in Method. Fixed.
4. Caveat: `parametric_daqp` returns fewer regions than `mplcp` on some non-masses problems (pop_028 81,255 against 82,118; pop_097 20,476 against 20,574; pop_021 678 against 679) yet counts as a complete-partition reference. No standing count changes. Caveat added to the results file; `goal_status_6.py` prints a cross-solver region-count line (27 differing counts). Fixed.
5. Tables lacked a blank line before them in two places of the results file; `goal_status_6.py` now prints one before every table. Fixed.
6. Method note: the shuffle is seeded per task, so two-label pair tasks may have had the same order in every alternation. Stated in the results file; `time_task.py` reverses a two-label pair on odd alternations for the next run (not rerun). Fixed.
7. The end-to-end A/A equals the solve A/A by construction (shared term c). Stated. Fixed.
8. `examples/alg_time.rs` header did not list the load and presolve columns. Fixed.

## Checks summarised

The reviewer found the reported numbers (standing counts, A/A floor, ratios, region counts) to hold. The coordinator's brief for this follow-up lists the eight findings above; the reviewer's own text is not reproduced. No solver code changed (the only source change is the example's doc comment).
