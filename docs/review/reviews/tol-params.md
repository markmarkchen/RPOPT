# Review: tol-params (60f1b80), Fable, 2026-11-16

Verdict: MERGE AFTER NAMED FIXES. Default path exact by construction; F1 to F3 required, all outside the default path. Read only. Line numbers on 60f1b80.

## Required before merge
F1. mplcp.rs:4225 (dedupe_program): the reduced program is built with MpProgram::from_raw_parts, which sets tol: Tolerances::default() (program.rs:238). solve_with_dedupe (:4130) then runs Plcp::new(&reduced) and pivot_solve(&reduced, ..), so on any program with duplicate rows mplcp ignores every non-default tolerance (per-solve and program-level). Same at count_lex_infeasible (:7547). Fix: reduced.tol = program.tol after the constructor.

F2. examples/scale_variants.rs conflict with num-scale-r (main 3f9a7c4). Keep everything from both: main's RPOPT_A2 block (set_prov_a2), then the branch's `let tol = tol_env::from_env();` and `MpProgram::from_json_file_tol(.., true, tol)`; main's `let ps = prov_stats();` and renamed labels (prov_known, prov_probe, prov_new) in wsstr; in the is_base block the branch's centre line (x / theta_div) plus main's PROV println before RESULT (fix that RESULT line's indentation); main's second PROV println before the variant RESULT; the branch's budget1 variant, SV_DUMP, `#[path] mod tol_env`, and solve_mpqp_with(.., SolveOptions { tolerances: Some(tol), .. }). No semantic conflict in src/ between c83ce3d..3f9a7c4 and this branch. After the merge, rebuild and rerun the tests plus a short default-identity sample against 3f9a7c4.

F3. Docs (two statements not true as written):
- README "Tolerances" does not say SolveOptions gained a field (breaking for downstream struct literals without ..Default::default()). Add a sentence; consider #[non_exhaustive].
- README and tolerances.rs table say radius covers "the offsets of the clip": true only in mplcp's builder. The shared builder keeps constants at mpqp_utils.rs:306, 309, 316 (row test), :783, :833, :866-872 (clip_n), :1086, :1118, :1131 (lp_flags), serving graph, combinatorial, geometric and mplcp via mplcp_build.rs:495 (gen_cr_from_prepared when the chain is off). Either thread program.radius_u() there or state the limit.

## Check 1 default identity: PASS (Tol::threshold returns abs when rel == 0 without max; all units abs/base = exactly 1.0; every default expression equals the old one). Non-arithmetic: zr.kept.clone() (extra Vec per build), program.margin_u() evaluated per element inside all(..) closures at mplcp.rs:6210, 6528 (hoist).

## Check 2 leftover constants
1. mplcp.rs:4071 (rank1_census s.x[d1] <= 1e-9), :1354 (lp_census), :1575, 1593, 1668, 1674-1676 (cold-check diagnostics): still 1e-9 without p.tu; counters disagree under non-default radius. Low: fix or comment.
2. mpqp_utils.rs:540 is_full_dimensional (1e-8), critical_region.rs:78, 81 (r > 1e-8): no program in scope; list as not covered.
3. mplp_lex.rs:1232 (B6): fine.
4. mpmilp_bb.rs:377-382, mpmiqp.rs:108: 1e-8 zero-row tests on sub-programs: add to the not-exposed list.
5. mpqp_utils.rs:6 unused import numerically_nonzero_rows.
6. Trace/doc strings print "1e-8" (mplcp_build.rs:276, 414): cosmetic.

## Check 3 per-solve copy: PASS (fresh Arc reaches all solvers incl. graph_parallel, PivotParallel; no static/thread-local carries a tolerance). Notes: MpProgram::tol is pub but tol_b caches the margin unit, so prog.tol.margin = .. after a solve leaves a stale unit: make the field private (tolerances() getter exists) or cache only the median. Solution holds the copy (not pointer-equal to caller's program): one line in the note. mpMILP/mpMIQP sub-programs (mpmilp_bb.rs:421, 765, mpmiqp.rs:138) built with MpProgram::new do not inherit a program-level tolerance; with Some(t) each node clones once. README sentence about reaching mpmilp/mpmiqp is true only for SolveOptions: set sub.tol from the parent, or say so.

## Check 4 API
- Breaking change: see F3. SolveOptions::tolerances not validated (NaN/negative pass): add Tolerances::validate() called in solve_mpqp_with, or document.
- parse: `relative` resets earlier entries ("zero.abs=1,relative" drops the first): require it first or document; abs = 0, rel = 0 accepted (threshold 0).
- floor discontinuous in rel (documented). Tol::threshold maps scale 0 to 1 (pre pass 0, b_i = 0 row gets absolute rel cutoff): a word in the table.
- Python (python/src/lib.rs:127-137, 614-620): solve(.., tolerances={"pre": ..}) silently ignored (raise or warn); lists [abs, rel] raise TypeError (accept sequences); no way to request relative; untested: README must not present it as tested.

## Check 6 docs: honest about the trade-off; B6 listed; no em dashes.

## Ranking: F1; F3; F2 + regate; mpMILP/mpMIQP inheritance; breaking-change sentence + validation; pub tol cache; Python pre; census 1e-9 sites, unused import, margin_u hoist, kept.clone().
