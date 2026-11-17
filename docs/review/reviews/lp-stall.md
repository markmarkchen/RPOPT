# Review of lp-stall (Fable, one-shot, on branch `lp-stall` 12b6203)

Verdict: merge at K = 1000 after one fix, and only if the QP check clears the two regions lost on mplcp masses4_N5.

Findings and what was done (gist of the review text as relayed by the coordinator):

1. **Bug (`lp_rev.rs`, phase-1 exit):** `if let Out::IterLimit = iterate::<N, true, false>(...)` did not match `Out::Stalled`, so a phase-1 stall continued as if phase 1 had finished (infeasibility test on a half-finished phase, then phase 2). Fixed: `Out::IterLimit | Out::Stalled` returns `Rev::Undecided`. New test `small_gap_stalls_in_either_phase_keep_the_optimum` (`tests/lp_stall.rs`): 600 random bounded LPs with a gap of 1 or 2 iterations, every answer must equal the rule-off optimum, and more than 5 must stall.
2. **Low:**
   - the stall check ran before the `enter == usize::MAX` optimal exit, so an LP that is optimal at the iteration where the gap reaches K lost its answer. Fixed: the check is made at the top of the iteration (it must see every objective) but acted on after the optimal exit;
   - the rule gave up at gap K+1 while the docs said K. Fixed: `Stall::step` returns true when the gap reaches K (`since >= k`); unit tests adjusted;
   - reuse of the phase-1 sum computed at the top of the loop: not done (one O(n) sum per iteration, below the timing noise).
3. **Classification of the lost regions:** the reviewer suspected diverted finishing LPs whose tableau also hit its limit and returned Undecided where main had an answer. Checked with `undecided_count()` on masses4_N5 for main and the branch (`examples/lp_und.rs`) and with the QP at the centre (`examples/thin_check.rs` mode c, `bench/thin_exact.py`): see `bench/results/lp_stall.md` section 10.
4. **Docs:** the `Stall` doc comment claimed "changes no finishing LP" with a longest gap of 429 (the census shows 6,177): rewritten. `lp_stall.md` item 3 said 1,535 of 1,535 (1,534 is right): fixed. README line states the region-set differences. Change note status and classification updated.
5. **Re-gate after the fixes:** mplcp, graph and mplp_lex sets and the 50 walk variants at K = 1000 against `d62077a` (section 10 of the results).


## Review 2 (Fable, f39a4c7: review fixes and the retry fallback)

Verdict: merge, no blocking finding. NO_STALL is a thread-local set and cleared around one rev::solve on the same thread (no race under the parallel solvers; STALL_K is never toggled by the retry). The cold rerun rebuilds flags, bs, inv and St from the inputs, so it is bit-identical to main's revised run; stale MARGINAL is cleared by both consumers before the certificate. All exit paths match main (finishes; Infeasible with a verified certificate; cap or refusal leaves the tableau's Undecided, which main would also have). At most three runs per LP (revised to the stall, tableau, revised to the cap), no recursion. The graph -9 undecided is a net count, consistent with the code (main's revised run can end Undecided after the plateau without running the tableau; the branch's tableau may answer those, with the usual primal or Farkas checks). Applied at merge: a drop guard around NO_STALL; the unreachable shifted-path retry marked; the Stall doc comment says Rev::Stalled; the 'more than 5' test wording; the -9 described as a net count. Open (low): report rev_retried() (retried, finished) in examples/lp_und.rs at the next run; an end-to-end test of the exact retry condition (stalled && out.is_none() && Undecided) with a captured LP.
