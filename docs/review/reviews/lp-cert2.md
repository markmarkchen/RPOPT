# Review of lp-cert2 (Fable reviewer; verdict: merge after named fixes A to D)

Saved from the coordinator's condensed copy (the reviewer's full text was not available to the implementer).

**Soundness.** Farkas margin (`lp_core.rs:197-285`): sound, mode 1 accepts a subset of mode 0, so the only effect is Infeasible becoming Undecided. Kept rows: sound as a cost, pending B. `plain_box` (`program.rs:1386-1415`): correct. Rev multiplier check (`lp_rev.rs:593-608`): sign and tolerance right. Relaxed-row ball retry: no false region (the region builder has its own full-dimension test), but it creates false facets, since relaxing by 1e-9(1+|b|) lifts radii past the `<= 1e-9` skip at `mplp_lex.rs:~731`. Reversed-row retry is exact. mplcp sliver moves on 5 problems: accept as task #89 noise (+4 unconfirmed sets).

**A. Add the mplp_lex retry switch, default off, and re-gate that default.**
- No switch exists. Add `pub static BALL_RETRY: AtomicU8` (default 0) in `mplp_lex.rs`, with `set_ball_retry(level)` and `RPOPT_LEXRETRY` in `region_hash`, `alg_time`, `gapcheck`:
  - 0: count `WALK_UND[slot]`, then return `r` (goes at `mplp_lex.rs:66-69`, after the status test);
  - 1: reversed-row retry only (`:70-75`);
  - 2: reversed, then relaxed (`:76-84`).
- Keep the counters and `build_counted` on.
- Keep the pre-filter change (`mpqp_utils.rs:131-138`) on, outside the switch.
- If level 2 is ever turned on, raise the skip threshold by the relaxation; note this in the doc comment.
- Rerun at level 0: the 4 changed mpLP sets (expect the same +17 regions) and masses15inf_N1 timing (expect about 1.00). If masses15inf_N1 stays near 1.2, find the cause before merge and report.

**B. Region sets for the non-mplcp mpQP solvers.** `KEEP_UNDECIDED` defaults to true (`lp.rs:145`), which changes `gen_cr_from_kkt` (`mpqp_utils.rs:312, 976, 1067, 1127`) for `graph`, `geometric` and `combinatorial`. Run `region_hash` for graph, and geometric where it finishes, against cc65f45, on the problems with `rows_kept_undecided > 0`: masses5_N3, masses15_N2 and a few masses. Identical is expected; explain any difference.

**C. Fix stale and contradictory text.**
- `mpqp_utils.rs:131-132` says the pre-filter dropped "148 sets on masses15inf_N1"; results section 7 says 0 in the final build. Reconcile.
- The doc of `KeepUndecidedRows` (`lp.rs:148-149`) still says other solvers read undecided as "does not bind". The guard at `mplcp_build.rs:111` is now a no-op; say so or remove it.
- Change note risk 5 and the hand-off must list all uncertified `theta_bbox` cases: (a) the xtheta fallback; (b) the equality fallback (`program.rs:314-326`); (c) a bounded A_t with no plain bounds on some variable (`plain_box` None, `off == 0`); (d) `engine_bound` returning None, where `?` at `program.rs:292,294` drops to the fallback.
- Facet-ball counts disagree (371, 398, "191 in the earlier build"); give the final build's numbers.
- After A, the README row and the MAP `WALK_UND` row should say "can retry (off by default)".
- Low: `MARGINAL` is set whenever `old_ok && !new_ok`, including rays refused by the residual-times-R term (R defaults to 1e4). Set it only when `lhs + gamma*abs_terms < 0` and the `allow` term alone fails.

**D. Merge main (67ee914) into your branch and resolve.** Conflicts: `lp_core.rs` `solve_in` Unbounded arm (keep both, marginal return first); `README.md` mplcp row (take main's, append the lp-cert2 sentence after the perf-box sentence). Check the two `row_box` lines in `mplcp_build.rs` sit directly before `clip_flags`. Run the full suite once on the merged head.
