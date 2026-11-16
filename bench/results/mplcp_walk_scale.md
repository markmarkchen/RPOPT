# mplcp: scale-free Case-2 walk and probe

Branch `worktree-agent-ad0ce8ed072a2036e`, one commit on main 308d384 (history before the squash on branch `walkfix-backup-t12`).
Cluster: Negishi, 1-CPU tasks (2 CPUs for masses4_N5 and masses5_N4), `gate` profile for sets, `release` for timing.
Files: `examples/walk_scale.rs` (the scale tests), `examples/walk_scale_main.rs` (the same for builds before this change), `bench/walk_fix/` (cluster scripts).
Switches: `RPOPT_FIX_OFF=<mask>` turns each fix back to the earlier rule (1 walk measures, 2 lost sub-facets, 4 probe steps, 8 lex floors, 16 vanishing rule, 32 pivot floors, 64 band probe, 128 LP status; 256 to 2048 the single walk tests, 4096 the pure scale-free form, 8192 no floor on added rows, 16384 the raw-ratio floor instead of the scaled one).

## What this change is and is not

- It fixes small real entries being dropped by absolute tolerances, and several absolute floors (the audit findings 1 to 4 and the sub-facet LP status).
- It does not make the walk scale invariant. The membership tests are the union of the old absolute rule and a scale-free rule. The absolute branch still pivots on rounding entries above 1e-10, and a row scaled up by 1e6 passes it on rounding. Under row x1e6 the walk still does far more work than on the unscaled problem: on masses4_N3 at row 0.1 the silent exits go from 0 to 3284, the probe failures from 0 to 11896 and the budget stops from 0 to 378 (sets stay equal); on masses3_N6 the silent exits go from 162 to 4867 and the probe failures from 414 to 7727.
- The first, purely scale-free form (threshold 1e-9) was tried and rejected: it promoted rounding entries to rows (alpha-column entries of 1e-11 to 1e-18 divided by a rounding-level gradient norm, entries multiplied by unit ratios of 9e4) and, through the rows it added, lost a genuine region (masses3_N7 [1,4,5,6,17,49,61]).

## Tests (step 1) on the unfixed code

`walk_scale <problem> <variant> <sets_out>` scales the processed program (one row by 1e-6 or 1e6, theta by 1e3 or 1e-3) or sets the walk budget to 1, and prints the region count, release counters and the lexicographic infeasibility counts.
On the unfixed code: row x1e6 changed sets on masses5_N3 (+2, +1, +1) and masses3_N6 (+2/-2, +1/-4) and drove the walk's silent exits and probe failures up 10 to 40 times on every problem; row x1e-6 changed masses3_N6 (+2/-1, +2/-5); budget 1 lost 4 sets on masses3_N6. Theta runs changed the region counts of the masses problems by large factors: the builder's absolute thresholds in theta units (radius 1e-8, the zero-row cut), reported separately and not fixed here. With `MPLCP_NO_RANK1=1` the set deltas are the same, so rank-1 is not the cause.

## Fixes

1. Walk tests (P membership, alpha leaf, fast-path gam, blocked): the old absolute test, or a scale-free measure above 1e-6 (|T| unit(col) / unit(row), unit(w_j) = sqrt(M_jj), unit(z_j) = 1/sqrt(M_jj); the alpha column against the row's gradient norm, floored at 1e-9 of its constraint's gradient data; the gate `norm < 1e-6` on that floor is an absolute constant, kept because a multiplier row's gradient data can be huge). The measure is computed only where the old test does not decide.
   - A row only the scale-free test adds must also have a scaled entry above 1e-10 of the largest scaled entry of its row (scaled = |T| times the unit of the column); the alpha column needs no such floor, and the leaf test uses the same scaled form. The raw-ratio form was rejected because the entries of one row sit in columns of different units.
   - An entry that the old test rejects and whose measure lies between 1e-10 and 1e-6 (the leaf: up to 1e-6) leaves an otherwise empty walk to the probe instead of ending it silently.
   - Behaviour change: the gap band between the old and the exact pivot decision is still read by the old absolute rule plus this measure; the exact decision (`classify_pivot` / `classify_gap_rows`) is not used in the walk's leaf test, because it works on a region tableau and the walk has a work tableau. Pending a z-set variant.
2. Lost sub-facets: Budget and Cycle carry the staged children, the branch in hand and a cycled branch's own centre into `lost`; probe cap 64; probe steps 1e-6, 1e-8, 1e-10 with each distinct basis kept (a band probe uses 1e-6 only); a failed facet LP probes theta_f = 0 only when nothing else is known.
3. Floors: `lex_cmp` per position, `lex_lemke` pivots and ratios in units, `lex_feasible` against the data scale, `pivot_floor` = max(1e-11 M_ii, 1e-13 unreduced M_ii), `candidate_law` floor in units.
4. Vanishing rows (`vanish_row` / `vanishes_on_facet`): the row must pass the old test and also be within 1e-9 of its own size, or be identically zero against its data scale. The vanishing set only shrinks, with one exception: the default scales of variables that are not basic in the region's tableau (they enter during the walk) are the data scale of their constraint capped at the old 1, and the alpha row uses 1 + |b| instead of 1. Both follow the switch `FIX_VANISH` (off restores 1), but the alpha row is the one place where the in-walk vanishing test is looser than in 308d384. Rows between 1e-9 and 1e-6 of their size are counted and stay non-vanishing.
5. Sub-facet Chebyshev LP (`chebyshev_ball_status`): a verified infeasible LP or a ball of radius at most 1e-9 drops the branch; any other result without a solution is undecided: the walk is marked incomplete and the parent's centre goes into `lost`, so the Across probe runs. The branch is not kept as a child frame and uses no walk budget. At depth 0 the facet-centre probe runs. The `rank1_case2` LP arm is not changed (mplcp-case2-cost).

## Genuine losses found and their causes

Switching each fix off in turn (`RPOPT_FIX_OFF`):
- masses3_N7 [1,4,5,6,17,49,61] (radius 9e-7, QP agrees) came back only with the P-membership test reverted to the old rule. The rows added by the first scale-free form were rounding or unit-inflated (dump: alpha-column entries of 1e-11 to 1e-18 against a rounding-level gradient norm, and z-column entries of 1e-13 against slack rows with M_rr = 1e-8 to 1e-10). Fixed by the clear-measure requirement and the floors; the region is present again.
- masses3_N6 [1,4,8,33,50] (radius 9.7e-6): under row 0.1 x1e6 the same cause, fixed.
- Not the LP status: the LP-status switch changes none of these.

## Accepted open items

- masses3_N6 [1,4,8,33,50] under row 0.1 scaled by 1e-6 is lost on this branch (`has=0`). 308d384 finds it under the same scaling (22153 regions: it gains 2 and loses 1 other set against its own base), and loses it under x1e6. So this is a regression in the scaled test; the benchmark sets are unaffected. The set comes back when the new vanishing rule is switched off, so 308d384 found it because the scaled-down row vanished on every facet (the old floor 1). The builder's absolute zero-row test (`numerically_nonzero_rows`, utils.rs:60-62) is an untraced candidate for what acts on the scaled row; it belongs with the preprocessing and builder work.
- The same set is lost with a walk budget of 1 pivot (a stress test; the default budget keeps it). Probe counters of that run, run-wide (not per facet): 1523 probe failures, of which 1281 Lemke returned None, 242 `tableau_for` refused its basis and 0 were lexicographically infeasible; 232 facet Chebyshev LPs failed and 700 budget stops. The completeness of the probe on this facet goes to the second wave.
- The masses3_N7 class-3 check (does 308d384 reach [1,4,5,6,17,49,61] through an entry of scale-free size 1.8e-12, raw 4.7e-10, row w_12 column w_37, or through a rounding pivot?) is moved to the second wave with audit-search's finding 3.
- Not established: no added row was recomputed from the original data. The rows where the raw and scaled floors disagree were alpha-column entries, which a fresh factorization does not contain. "The rows kept are genuine" rests on the ratio argument only.

## Gate against fresh 308d384 sets

157 problems (`mplcp-audit/gate_probs.txt`), `region_hash mplcp` with `RPOPT_SETS_OUT`, sorted sets, no canonical labels, hash scale default:
- 155 identical, with masses3_N7 [1,4,5,6,17,49,61] present.
- masses4_N5: 68252 to 68251, nothing gained, one lost set [2, 5, 59, 70, 75]; `set_audit` class c3_qp_infeasible (radius 1.25e-8, no QP solution at its centre), `pair_check` finds no full-dimensional region from the active set: a stray that 308d384 emits.
- `set_audit` on the ten masses problems (masses3_N3 to N7, masses4_N3 to N5, masses5_N3 and N4): nine have no difference, masses4_N5 the single stray above; no genuine region lost or gained, no c1 overlap.
- Twin problems pop_001, pop_005 and pop_081: identical to 308d384 with dedupe on (in the gate) and off.

Scale runs on the final build (sets against the same build's base):

| problem | row x1e6 | row x1e-6 | budget 1 |
|---|---|---|---|
| masses4_N3 | equal | equal | equal |
| masses5_N3 | +2, +1, +1 gained (sets not buildable from their active sets) | equal | equal |
| masses3_N6 | row 0.1 +2/-1, row 0.4 +1/-4, row 0.7 equal | row 0.1 +2/-2, row 0.4 +2/-5, row 0.7 equal | -1 ([1,4,8,33,50]) |
| pop_005, rand_t12 | equal | equal | equal |

Theta runs are unchanged by these fixes (builder thresholds). The other masses3_N6 deltas are thin regions (radius below 1e-7) or sets that cannot be rebuilt; masses3_N6 row 0.1 x1e6 keeps [1,4,8,33,50].

## Rows added by the scale-free test (after the floor)

Per problem, base runs: alpha-column rows / other rows (smallest scaled ratio among the other rows):
- masses4_N3 5 / 0; masses5_N3 8 / 0; pop_005 0 / 0; rand_t12 0 / 0.
- masses3_N6 396 / 51 (2.6e-10): the branch adds most rows on this problem.
- masses3_N6 row 0.1: x1e6 24376 / 9294, x1e-6 492 / 176 (smallest scaled ratio 2.6e-10): the branch still behaves differently on the scaled problem.
The alpha-column rows are not empty by design: they are judged by the gradient-norm measure with its data floor, not by a row ratio.
Before the floor, masses3_N6 had 447 added rows (raw ratio down to 1e-15, scaled down to 1e-14); the raw floor of 1e-12 would remove 250 and the scaled floor of 1e-10 removes 301. Both floors keep masses3_N7 and the x1e6 recovery.

## Paired timing against 308d384

Release, 5 alternations, new / 308d384 (median, range; the A/A pair is 308d384 again):

| problem | new / main | range | A/A |
|---|---|---|---|
| pop_005 | 1.008 | 0.991 to 1.014 | 0.996 |
| masses5_N3 | 1.001 | 0.993 to 1.011 | 1.005 |
| masses4_N3 | 1.006 | 1.004 to 1.022 | 0.999 |
| masses3_N6 | 1.034 | 1.017 to 1.041 | 1.012 |

The overhead found by a callgrind profile (instruction counts) was entirely in `adjacent`'s per-row loop: the default-scale loop run on every call (moved to just before the walk), and the vanishing-row direction residual computed for every row (now lazy, as in the old test). Instruction counts of the all-fixes-off build against main on pop_005 went from +6.6% to +0.75% (full build +0.89%), masses4_N3 +0.8%.
Cost split on masses3_N6 (full build = 1.000; 5 alternations; A/A 1.008): all fixes off 0.991, walk measures off 1.008, band probe off 0.984, no floor on added rows 1.037. So the 3.4% on this problem is not overhead: it comes with the added rows (447 without the floor, 51 plus 396 with it) and the band probes they trigger.

## Not done

- The per-problem class-3 check, the masses3_N6 x1e-6 trace to its absolute test and the walk's leaf test on the exact pivot decision (z-set variant of `classify_pivot`).
- The `tableau_for` pivot order (needs its own gate) and the `rank1_case2` LP arm (mplcp-case2-cost).
- Build note: an early version of the cluster build script shared one cargo target between source tags and a queued build could reuse the previous binary; two logs (ratio histograms t17 and t18) were void and were rerun on a clean build. The script now touches the sources before building.
