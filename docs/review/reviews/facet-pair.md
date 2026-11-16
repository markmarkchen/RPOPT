# Review: facet-pair (0916cda), Fable, 2026-11-16

Verdict: merge with default on at fraction 0.1, after the turn-on edits below. No soundness blocker. Read-only review.

## Answers
1. Bound valid for any pair. Rows unit-normalised before the certificate (mplcp_build.rs ~281-287); pair_bound gets exactly the e, f the two LPs get (only zero rows dropped). Support term sign right: max over box of -s.t = sum max(-s_k lo_k, -s_k hi_k), origin-independent. Equality rows do not enter (both Chebyshev LPs get an empty equality set). Box containment: box from A_t: those rows are in e (mpqp_utils.rs:157), centre in box up to the 1e-9 pad. Box from the (x, theta) projection (A_t empty or unbounded): containment holds only as far as the law satisfies the active rows; error enters times |s| <= 2.8e-3, so a 1e-7 law error moves the bound ~3e-10: harmless at 0.1, a reason not to run at exactly 1. It bounds the builder's rows, not the exact polytope.
2. Active-set-law Empty sound under Lean finding 29 and at least as conservative as an exact LP rule (radius <= 1e-9 proven where the LP rule refuses at <= 1e-8). Fired calls the LPs left Undecided (737 / 2,034 at 0.1 in counters.txt) become Empty or class 3, justified by the bound. Tableau law strictly safer than before (certificate gives class 3; RETRY_MASK 0x4f has bit 3 set). The safety depends on that bit: say so in the comment.
3. Fraction-1 losses not genuine by the builder's own rule: bound proves radius <= 9.1e-9; the LP kept them by over-reading 3e-10 to 2.6e-10 above threshold (row variants) or a ball violating its rows by twice its radius (theta:1e3). Slivers on the 1e-8 threshold decided by noise; #89 should QP-check those five. 0.1 is mostly a parity band-aid (F1). Default 0.1 now; revisit 0.5 to 1 after #89 with gate "no QP-confirmed region lost" (0.606 vs 0.737 on masses5_N4).
4. Cand.facet plumbing correct: three Cand literals; main push (mplcp.rs:5333: Case-1, rank-1, layer-1, walk) and Nbr::Across probe (5297) use facet_row(cur, k); across_fallback (4204) passes None. v3 retry and release reuse the stored Cand through build_checked (5913). trace_probe and margin_probe pass None. Missing facet: bound infinity, certificate off. A wrong facet cannot be unsound (only selects pairs). with_facet == calls on both big problems.
5. Merge with a442f34: one content conflict, README.md (long mplcp row). mplcp.rs and MAP.md auto-merge. (Main since then also merged lp-cert2 at ed5a1e9, which touches mplcp_build.rs: check.)
6. Docs: no em dashes; honest apart from F1 to F3.

## Findings
- F1 (medium, docs). "0.1 keeps the certificate out of that band" is not what the raw file shows: scaled_variants_check.txt line 2: bound 0.000e0, cold radius 2.194e-8, row violation 7.3e-8, set [9,28,47], tableau law: fires at any fraction while the LP would pass the radius test. Identity at 0.1 holds there because tableau-law fires are retried, not because of the margin. Reword section 3 and the FP_FRAC comment: identity at 0.1 is empirical.
- F2 (medium, docs). Section 3 numbers for the lost regions ([13,27,50], [18,23,54], [3,4,57]) are not in the committed raw files, no FPWARM line there. Commit those lines or say they are not kept.
- F3 (low, docs). "Fired and built 0" reported for the 161 only; line 2 of the scaled-variant file would count as fired-and-built in check mode. Report counter 5 for the 50 variants.
- F4 (medium, needed for default on). fpc(0..4) bump process-global atomics on every build in mode 1 (mplcp_build.rs ~340-356): shared cache line on the hot path, hurts mplcp_parallel. Count only in modes 2 and 3.
- F5 (low). mplcp.rs ~4319: set_facet_pair_frac doc says "default 1", it is 0.1. FP_COUNT comment says "bound <= THIN_RADIUS" without the fraction.
- F6 (low). pair_bound: (-sk*l).max(-sk*h) swallows a NaN box side; return infinity if l or h is NaN.
- F7 (low). facet_row allocates a vector per candidate and duplicates entry for toggles; the offset in Cand.facet is never read ((a, _)); across_fallback could pass the normal g it already has.
- F8 (low). eprintln! FPWARM / FPNEAR in library code, reachable only in modes 2 and 3; fine if stated.

## Edits to turn it on
- mplcp_build.rs ~108: FACET_PAIR initial 0 -> 1; update its doc and mplcp::set_facet_pair's.
- F4, F5, F6.
- tests/mplcp_facet_pair.rs: trailing set_facet_pair(0) -> set_facet_pair(1); say base is mode 0 explicitly.
- MAP.md (row 6, switches row), README row, note sections 3 and 5: "off by default" -> "on by default"; add I9 wording if it lists final refusals.
- No re-timing needed (timing gate set the switch via env). Rerun the 161 + 50 set gate and the six tests on the merged tree.

## Edits to remove COLD_SKIP
- mplcp_build.rs: delete COLD_SKIP static (~110), set_cold_skip (~129), COLD_TAB and cold_table (~148-152), radius_class (~155); delete warm_class block (~367-376), the cs load and skip block (~381-398), the cs & 0x80 block (~425-437); keep let warm_raw = cheb_from(..), the FPWARM check and let warm = warm_raw.filter(|s| s.x[nt] > THIN_RADIUS).
- mplcp.rs: delete set_cold_skip (~4323-4327); facet_pair_stats returns [u64; 10] only.
- examples/region_hash.rs, examples/walk_scale.rs: drop the COLD_SKIP env block and the cold_table print; let (fp, tab) -> let fp.
- tests/mplcp_facet_pair.rs: let (before, _) / let (after, _) -> plain bindings.
- Docs: delete the MAP COLD_SKIP switch row and the COLD_SKIP row in the note's table; keep section 4 and the results table as the record, with "switch removed; numbers from 0916cda". cold_table lines in counters.txt stay as raw data.
