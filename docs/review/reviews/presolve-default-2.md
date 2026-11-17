# Review 2 of presolve-default-2 (50065048 vs fa99d0b3)

Reviewer: Fable (presolve-review2), read only, nothing run. Lines at 50065048 under ppopt_rs/.

Verdict: MERGE. No blocking defect. F1 and F2 before or right after; the rest low.

## Checks

1. Two-stage equivalence: correct in exact arithmetic for feasible programs. `necessary_rows` (src/program.rs:206) tests row k against every other row of `xtheta_polytope()`, equalities as equalities, eps_k = eps_rel (1 + |b_k|), same formula as the sequential pass; equality rows skipped. Scratch restored after every call (no early exit; only a panic would leave it dirty, scratch is local). `find_redundant_constraints_known` (src/utils.rs:205) skips exactly is_eq[i] || known[i]; candidates' LP unchanged. `known` padded with false for A_t rows (program.rs:907). `kept_necessary` re-indexed through `saved` (program.rs:909). Stage 1 ran on a superset of rows, so feasible there implies feasible here.
2. Format v2 safe: version checked before payload (io.rs:321); v1 = identity; JSON label_map serde(default); install_label_map (solution_io.rs:56) checks length, strict increase, last < rows_before (DimensionMismatch, no panic). Label in range but not kept: verify false, compress None.
3. Labels consistent (to_labels, from_labels, reduced_index, relabel_regions, num_labels all gate on label_map()); Python kept_rows, A_full, b_full, F_full consistent; Solution::new holds the solved program (mod.rs:181).
4. Mutators clear the map; direct writes to pub fields not covered (F2).
5. Cost: see below.
6. README Cost paragraph honest (1.081). No em dashes. Three tests check less than their names say (F3).

## Findings

- F1 (low-medium): program.rs:896-911. "L_k feasible implies equality LP feasible" needs P nonempty. If the (x, theta) polytope is empty, off drops every row, merged keeps every row whose L_k is feasible and drops the A_t rows. Example x <= 0, -x <= -1: on keeps both, off m = 0. Arguably better, but an undocumented on/off difference; no gate program exercises it. Fix: docstring + change note sentence; optional test.
- F2 (low-medium): program.rs:1223 stale-map guard is debug_assert only; in release a row count changed through pub fields a, b, f gives a silent mislabel or OOB panic at rem.kept[*v]. Make it assert_eq!, or label_map() (:1250) returns None unless kept.len() == num_constraints(). to_labels (:1262) indexes kept[i] unchecked: Python prog.to_labels([99]) (python/src/lib.rs:361) raises PanicException instead of ValueError.
- F3 (low, tests) tests/presolve.rs: :143-148 compares two-stage against two-stage (rename, or add a unit test calling implied_rows_cert_known(eps, guard, Some(&vec![false; m])) = old sequential pass); :201 second disjunct already asserted at :191, cannot fail; :211 passes when both verify_solution are false (they are: pre-existing dual comparison on the degenerate off fixture), say so; :217-221 tests the save side only: add a JSON load test (non-increasing kept, wrong length, rows_before <= last -> Err); equality row through necessary_rows uncovered.
- F4 (low): loaded program has the map but no `full`: with_presolve/without_presolve (program.rs:1191-1214) drop the map silently (labels in reduced numbering); dp.rs:170 tests full_rows().is_some() so dp on a loaded program solves on reduced rows; Python removed_rows() (lib.rs:283) returns [] and removal_stats() zeros while kept_rows() shows gaps. Fix: keep the map in without_presolve when full is None and the map is present; document dp; removed_rows() returns the complement of kept when removed is empty and the map is present.
- F5 (low): rows_before has no upper bound (solution_io.rs:302 / :35); relabel_regions allocates two arrays of that length (program.rs:1225-1226). Size by kept.last() + 1, or note it.
- F6 (low): Removal::undecided no longer counts a row whose stage-1 LP was feasible but whose sequential LP would have ended Undecided (program.rs:982). Counter only.
- F7 (nit): debug_assert_eq!(k.len(), m) at program.rs:973 is the only guard that `known` matches the rows.

## Cost on the 60 with removals

Per candidate row: (a) stage-1 LP ending Infeasible, (b) equality LP, (c) sequential LP with a fresh select_rows copy, (d) for a removed row the dense certificate LP (program.rs:1003-1022). fa99d0b3 ran (b)-(d); the rise is (a) on candidates, and candidates exceed removed rows (strongly redundant rows, both members of twins or mutually implying groups). Stage 1 also runs on the larger pre-process_constraints system. On necessary rows stage 1 replaces the equality LP one for one (why the 97 improved).

Dominant piece: (d), the dense certificate LP: one variable per alive row, tableau about R x (2R + 2n), order R pivots, never the revised or n <= 4 path. Unchanged from fa99d0b3. Second: infeasible feasibility LPs (two or more per removed row; infeasible verdicts run phase 1 to the end plus Farkas acceptance). By reading; one callgrind run on di_N30 or pop_022 would confirm.

Cuts:
- A (recommended): lambda from the duals of max a_k z over the alive rows (n-variable LP, revised path up to n = 16); same optimum as the dense LP; keep the feasibility LP as the decision, pass duals through sign clean-up and certificate_check, fall back to the dense LP when the check fails. Removed set identical whenever the dense certificate verified (check uncertified = 0 on the gate). Reports (support, resid, bound, possibly guarded) can differ. Needs the N1 vs O1 set gate plus a diff of guarded and uncertified counts.
- B: reuse the Farkas ray (lambda_j = y_j / y_k). Not exposed (farkas_accept, lp_core.rs:318); not the minimum-gap certificate; removed set can change. After A.
- C: skip the equality LP when the sequential LP proves the row implied: NO (order rule; labels change).
- D: reuse the stage-1 status for the first candidate when nothing has been removed yet: at most one LP per program.
- E: cheap necessity witness by ray shooting from an interior point before stage 1: only keeps rows; larger change; only if 0.024 ms on the 97 matters.

Order of value: A, then D or nothing. C is out.
