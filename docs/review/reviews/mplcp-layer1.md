# Review of mplcp-layer1 phase A (head 8a59266, base main 9bc883d), by the coordinator, 2026-11-16

Verdict: phase A accepted as a base; phase B must address R1 to R3 before the layer is switched on.

R1 (high, soundness of the pivot verdict). `dependency_m` (mplcp_decide.rs ~303) makes "nonzero pivot" final from the tableau when
`pivot_measure > K max(err, E_MIN)`, which is 6.4e-9 on a clean tableau. `tab_error` cannot bound the error of that measure:
- the pivot entry T[c,kk] is self-paired (`cv == rv`, line ~114 skips it), and its error is cancellation in M_cc - m_c' M_AA^-1 m_c, which no
  off-diagonal asymmetry sees;
- the column part of the measure (T[i,kk] over slack rows) pairs with T[c, col z_i]; both are formed by mirrored operations, so their rounding
  is largely symmetric and the asymmetry underestimates it;
- evidence: the 723 reason-3 facets of masses4_N5 had structural zeros (rho <= 1e-19) reading as measure 1e-6 to 1e-4, column part dominant
  in 644 of them. With err near 1e-7 (typical of these sets) and K = 64 the band is 6.4e-6, so measures of 1e-5 to 1e-4 would be declared
  nonzero from the tableau: a toggle into a dependent set, refused and claimed, the F3 silent miss. This would regress the RHO_WIDE window
  of mplcp-r3-v3 (rows consulted up to 1e-3).
Required: for the pivot decision the tableau verdict "nonzero" is final only above max(K max(err, E_MIN), MEASURE_RHO_MAX) with
MEASURE_RHO_MAX = 1e-3 as a floor. Lower the floor only on audit evidence: run the audit with row verdicts for every pivot call with measure
in (K max(err,E_MIN), 1e-3], on masses4_N5, masses5_N4, masses3_N6, masses3_N7, pop_005, and report disagreements by measure decade and by
err decade. Zero disagreements over those problems is the bar for any lower floor.

R2 (medium, stale estimate). `cached_error` is a thread-local value valid "until `cache_reset`" with no key. A missed reset (walk pivots,
lazy children, the work tableau `adjacent` builds) silently applies another tableau's error. Store the estimate in `Tab`
(e.g. `err: Cell<Option<f64>>`, cleared by every constructor and pivot), or key the cache by a tableau generation id.

R3 (medium, local error). The estimate samples 16 Schur rows; row c of the decision may not be among them. Add a local term for each
pivot decision: the asymmetry over row c and the partners of column kk (O(n)), max with the global estimate.

R4 (low). K = 64 and E_MIN = 1e-10 are provisional. Report the err histogram and, from the audit, the ratio |tableau value - row value| / err
per decision kind; choose K from its upper tail with margin.

Answers to the open questions.
Q1: see R1.
Q2: rows for every rank-1 call with a zero pivot: fine; report count and time from the counters (about 0.75 M calls on masses4_N5).
Q3: port the KKT facet law from big-cost only as far as reason 5 needs (multipliers, gamma, lam rows). `vanish_row`, the ratio ties
(reasons 7 and 8) and the walk tests stay out of this milestone: list them in the change note as layer 1b.
Q4: yes, wait for mplcp-r3-v3 to merge.

Checked and fine: the sign-symmetry rule (diagonal blocks -1 for same-kind pairs as coded, +1 across), `clears` refusing everything when the
band reaches 1/2, finite checks (NaN, Inf, subnormal go to the rows or None), `classify_gap` in the audit uses the rows only (not circular),
legacy path with equality rows, unit tests.

## Scope added from the Fable review of mplcp-r3-v3 (relayed by the original session, 2026-11-16)

S1 (their R1, Case 1 gate). In `adjacent` (~2671 on mplcp-r3-v3) the rho window applies only when `tve <= PTOL`, an absolute test:
tve = -T[v,kk]/gam[v] scales with the row. A structural zero with positive noise (measure 1e-5, tve 1e-13) on a row scaled by 1e6 gives
tve 1e-7 > PTOL, rho is never asked, and the facet toggles to the dependent set A+{c}. Layer 1 replaces this gate: the toggle decision goes
through `dependency` on the scale-free measure (with the R1 floor), never through an absolute tve test. Gate: count this case on the base
problems and on row-scaled variants (one row scaled by 1e6 and by 1e-6, as in the walk-scale gate) before and after.

S2 (their R2, reason 4 on forced calls). The walk's P and leaf tests (~803, ~868; rule `old || new()` at 640-648) accept an entry above
MEASURE_NONZERO without asking rho, so a forced rank-1 call that refuses for reason 4 (z-column check; 59 on masses4_N5, 22 of 22 on
masses3_N6, 990 on a row-scaled variant) can send the walk to emit the dependent set again. In layer 1: drop the z-column check on calls
whose pivot was decided zero from the rows (the earlier review judged it redundant after a forced decision). The walk's own tests stay in
layer 1b. Gate: reason-4 refusals on forced calls before and after, on the base problems and the row-scaled variants.

R5 (low, cost of the error estimate). 4 to 7 us per tableau now, at most one per popped region: about 0.3 to 1 s of a 170 s masses4_N5
solve, so not urgent, but cheap to cut:
- per-decision local term (R3) over row c and the partners of column kk, O(n), about 0.1 to 0.3 us; the global scan becomes sampled
  (Sampled(4)) or audit-only if the audit shows the local term catches what the global one does;
- no allocation per call (row_pos, col_pos and the row list from a pool or stored in `Tab`), `unit_vec` hoisted, no division in the inner
  loop (compare d > worst (1 + nu) instead of d / (1 + nu) > worst), branch-free max so it vectorises;
- report the count of tableaux whose error was computed and its total time from `error_stats` on masses4_N5 and masses5_N4.

## Resolution (d1949f7, 4854278)

R1: `NONZERO_FLOOR` 1e-3 on tableau "nonzero" pivot verdicts (`set_layer1_floor`); audit still to run in phase B. R2: cache removed; the estimate is local and
recomputed with each decision. R3: the decision estimate is now the local one (row c against column c), not the sampled global one. R5: local check fused with
the pivot measure, 0.06 to 0.09 us per decision (table in the change note section 4). R4, S1, S2: phase B.

## Phase B review (head 8548b76, base main 05e7aee), by the coordinator, 2026-11-16

Verdict: correct, not yet mergeable on by default. Fix P1, then merge.

Confirmed from `bench/results/mplcp_layer1.md` and the diff: sets identical to main on all 157 problems, the three required sets present; suite 169/0/4;
reason-5 walks 6,381 and 3,682 to 0; masses4_N5 0.729, masses5_N4 0.828, masses3_N7 0.834 (A/A about 1.00); the cheap decision path and the whole-row
path agree on 3,211,872 decisions; 0 tableau-versus-rows disagreements above the 1e-3 floor.

P1 (high, regressions on clean problems). rand_t4 1.185, masses2_N8 1.124, rand_t5 1.123, rand_t12 1.074, pop_005 1.059, sys3x2_N5 1.045,
masses4_N3 1.040 (A/A about 1.000); median 1.028. Cause: every pivot decision at or below the floor and every multiplier sign goes to the rows (one LU per
call: 1.16 M row decisions on masses4_N5), including the calls main already decides correctly from a clean tableau. These sizes are where mplcp wins
(2 to 5 parameters) or is close; the regression is not acceptable for the goal. Required: make the layer a fallback for main's refusals instead of a
replacement of main's decisions. Keep main's path (its bands, the scale-free multiplier rule, the gap-band refinement, RHO_WIDE) wherever it decides;
where main would refuse (reason 3, 5, 6, or an undecided band) decide from the rows as the layer does now; keep the S1 replacement of the absolute
`tve <= PTOL` test in `adjacent` only if its cost is small (it never fired on 40 variants). Gate: sets on 157, the timing table of section 6 plus
pop_081, pop_021 and two more 2 to 5 parameter problems, CI full, counters (row decisions should fall to roughly main's gap-band and refusal count).

P2 (medium, builder, not this branch). Dropping the z-column check lost [1,4,8,33,50] and [1,3,4,33,38,83] on row-scaled masses3_N6 because rank-1
emitted the set with its own centre, the builder failed there, and the set stayed claimed while the walk's centre would have succeeded. That is a
builder or release-rule issue (v3), passed to the original session; the check stays here.

P3 (low, documentation). The audit shows the tableau noise reaches 1e6 to 1e7 times the asymmetry for pivots, and the multiplier ratio spans 1e-3 to
1e10: the layer-2 estimate does not bound pivot or multiplier errors. Its real roles are the law-trust test and the blocked test; the floor is what
protects pivot verdicts. Say so in the change note and in `docs/tableau-numerics.md` (layer 2 claims).

P4 (low). Rows differ at the 1e-6 rounding on 16 problems with equal sets (the KKT law); report the largest relative row difference.

P5 (low). Parallel parity not checked: record as "not checked, deferred (serial focus)" in the change note.

## Fix-round review (head 688141e), by the coordinator, 2026-11-16

Verdict: merge. P1 resolved: the layer is a fallback for main's rank-1 refusals. Sets identical to main on all 157 problems and on the 38 row-scaled
variants; the three named sets present; CI l1-7 169/0/4; masses4_N5 0.705, masses5_N4 0.807, masses3_N7 0.830, masses3_N6 0.929 (A/A 0.97 to 1.00);
the clean problems back in the A/A band (0.981 to 1.006, median 1.000); row decisions 6,382 on masses4_N5 (was 1.16 M); reason-5 walks to 0.

Read in the code (`rank1_case2` now wraps `rank1_inner(.., layer)`; main's pass first, the layer pass only on `Err(3)` or `Err(5)`):
- The reason-3 retry needs `!gap` and a measure at or below the floor. With RHO_WIDE on (default) `gap` already covers every measure up to 1e-3, so the
  retry cannot fire: under the defaults the layer is the reason-5 fallback (KKT facet law) only, as the counters show. The change note should say so
  plainly; the reason-3 retry matters only with `MPLCP_RHO_WIDE=0`.
- A refused first pass leaves no state behind (`seen` is read-only there, the thread-local buffers return on drop); the census reason counter is bumped
  by both passes, so census reason counts include refusals that the fallback later settled. Census only; note it in the change note.

Follow-ups (not blocking, layer 1b list):
- P4: on masses4_N5, 10 of 1.5 M rows differ from main above 1e-6 (largest 4.2e-5 relative), masses5_N4 2.1e-6, others below 5e-8. Classify which side is
  right by recomputing those rows from the KKT system of their active set with refinement.
- pop_047: one region with the same set has a different row count than main (a near-redundant row kept or dropped); classify.
- The per-decision cost of the O(1) path was not benchmarked; with 6,382 fallback decisions per large solve it no longer matters for this milestone.

## Rebase check (head 41d9afe on main cc65f45), by the coordinator, 2026-11-16

Approved for merge (fast-forward onto cc65f45). Main's reject-early-2 release, `active_rows_dependent` and the `radius_split` timers are kept; the timers sit in
`rank1_inner`, so a refused first pass and the fallback pass are both counted. Gate 8: sets identical to main on 157 of 157, the three named sets present,
38 row-scaled variants identical with the layer on and off; masses4_N5 0.671, masses5_N4 0.760, masses3_N7 0.821, masses3_N6 0.924, clean problems
0.990 to 1.038 inside their A/A ranges; reason-5 fallbacks 6,382 of 6,382 and 3,677 of 3,681 decided; the 39 targeted mplcp and decide tests pass
(full suite not rerun, per the user's rule; last full run l1-7 169/0/4 before the rebase).
