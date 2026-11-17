# Review: masses-build (8ecad665 on adbe525e), Fable, 2026-11-17

Verdict: MERGE AS IS (default 0.2). Changing the default to INFINITY is sound as a cost change and can follow after fixes F2, F4, F5 and a full CI run; it is not an "exact" speedup in the hash sense, and "never changes which regions exist" is an empirical result (163 + 50), not a structural one. Read only. Paths under ppopt_rs/.

## What holds
- Default path unchanged: 0x3FC999999999999A is 0.2; the expression at src/algorithms/mplcp_build.rs:643 is the old one.
- Neither builder refuses: gen_cr_from_prepared (src/mpqp_utils.rs:966-1053) and lp_path (mplcp_build.rs:680-857) both end in an unconditional Some.
- Law, centre, radius the same (same Prepared); the children's hint comes from the search, not the builder.
- The guard is a cost rule by origin: bench/results/mplcp_box_chain.md:12,124 and mplcp_box_chain_certify.md:98-102 give only cost reasons; no robustness reason in the history (91633fba, 87349294).
- The chain cannot hang: optimise capped at 20(n+m)+100 pivots (src/boxlp.rs:621); every failure goes to the certified engine_bound; box_chain_cut None falls through to the projection test and the row LP.
- No em dashes in the diff.

## Findings
F1 (medium, claim wording). Facet rows are what the search reads, so tie rows can change the search: expand_candidates makes one candidate per kept row (an extra tie row is an extra facet; a missing one a facet not searched; the chain lacks 2, 3 and 16 rows the shared builder has on masses4_N4, masses4_N5, masses5_N4); facet_single and the cur.e.rows != nl + nr + no test (src/algorithms/mplcp.rs:5949, 5962, 6125) change with the kept rows, switching the index-first settle; for a region the tightness guard flags, build_checked takes a second centre from chebyshev_ball(&cr.e, &cr.f) (mplcp.rs:6917) whose QP verdict can accept or refuse. Arrival order also changes, and the Undecided budget of 3 builds per set depends on it (task #106). Main already has this lottery (the chain builds the first 100+ regions everywhere and all regions on 158 problems), so not a regression, but README, MAP and change note should say "identical on the 163 + 50 gate", not "never".

F2 (medium, before a default change). Different tolerance shapes when radius_u() != 1: chain 1e-7 * (ru + |fp|) and 1e-9 * (ru + |fp|) at mplcp_build.rs:702, 755; shared 1e-7 * ru * (1 + |fp|) and 1e-9 * ru * (1 + |fp|) at mpqp_utils.rs:1088, 1120. Equal at default tolerances (all the gate ran). With a non-default radius tolerance (tol-params), a never-firing guard sends every masses region through the chain's shape. Align the two, or gate one radius setting with the guard at infinity.

F3 (medium, evidence). mplcp_box_chain_certify.md:98-102 reported the opposite sign on masses5_N3 (later-firing guard 1.019 of main vs 0.993 for the earlier-firing one). Plausible reversal after perf-box and box-loops, but cite it: the sign depends on the chain's cost. INFINITY removes the only protection for a problem where nearly every objective falls back (each objective pays up to the pivot cap plus init_state, then the engine; bounded; no such problem in the gate).

F4 (medium, default choice). A finite default "above 0.5" is not covered by the gate: only masses5_N3's final fraction (0.254) is reported; the guard fires on the running fraction at any region from 100 on; the other four firing problems have no fraction reported. Set INFINITY (covered verbatim by the RPOPT_GUARD_FRAC=inf gate), or report the peak running fraction and rerun the gate at the chosen value.

F5 (low, code). GUARD_FRAC is process-global and read every region (mplcp_build.rs:643); CHAIN and GUARD_INIT are read once in ChainGuard::new (:626); the struct doc at :605-607 says two solves never steer each other, which a set_guard_frac call during another thread's solve now breaks. Fix: a frac: f64 field loaded in new(). NaN behaves like infinity, a negative value fires at region 100: neither documented nor validated (:601, mplcp.rs:6394). Not in SolveOptions or Python (fine for a study switch).

F6 (low, docs). mplcp_build.rs:590 and :605 still say "20%"; the MAP row cites "build ~246", note is at :632; README:633 "default 0.2, off by default" is ambiguous (say "default 0.2: the guard is active"); the change note and README compare the 20% threshold with 43% of objectives on the engine without saying the guard counts fallbacks plus failed starts (25.4%), not engine-answered objectives.

F7 (low, test). tests/mplcp_guard_frac.rs never covers the studied case (default fires, infinity does not): on masses3_N2 and masses3_N3 neither fires and only 0.0 switches the chain off; fb0 == 0 || off_zero (:39) is vacuous if no fallback occurs. masses4_N3 fires at region 1,119 (about 1.5 s): a slow-tier case asserting off_default && !off_never with equal sets would cover the claim.

F8 (low, coverage). Not gated with the guard at infinity: mplcp_parallel (pivot_solve_par shares the guard), RPOPT_DEP_ROWS=1, the full test suite.

## Default-on checklist
1. Apply F5 (per-solve read) and F2 (align the shapes or gate one radius setting).
2. Set the default to INFINITY and fix the docs (F1 wording, F6).
3. Run full CI. No test pins a hash or row count of masses4_N4, masses4_N5, masses5_N3, masses5_N4 (tests/mplcp_search_cut.rs:14-20 pins problems where the guard does not fire; tests/all/mplcp.rs:73-78 uses masses4_N3, row count unchanged 74,991).
4. No rerun of the region-hash gate is needed for INFINITY; one is needed for any finite value.
5. Accept the new region_hash on the four masses problems (8 to 245 more tie rows) and note it where stored hashes or archives are compared (bench/masses_build/gate_base.txt, the solution archive).
6. Optional: a paired re-time against combinatorial on masses5_N3 and masses4_N3 (the 1.02 and 0.97 are products of ratios from different runs).
