# Review: qr-stage2a (7b12fd0 on d9d8382), Fable, 2026-11-17

Verdict: merge with the switch OFF after fixes 1 to 4 (docs and one counter, no behaviour change). The switch is not ready to be turned on (findings 5 to 9). Read only. Line numbers from 7b12fd0.

## Fix before merge
1. `state_mismatch 0` is not measured: QRC[5] is never written (mplcp_decide.rs:385, 538, 552, 671 write slots 0 to 4). A mismatch in QrState::dependency_rows (mplcp_qr.rs:492-500) returns (rho, None) and is counted as nonzero/undecided by qr_note. Increment slot 5 there or drop the claim from the change note (section 4) and the results counter table.
2. README not updated (commit e8c2655 says it was; no diff against d9d8382).
3. Variant counts do not add up: 7b12fd0 says 189 of 192 completed, 3 DNF, but the family table lists 1 allrows + 1 obj missing; fcb01c1 says 188 completed, 4 DNF, yet still 180 + 7 + 2 = 189. Make the counts consistent at the head that merges (f3b8736 or later).
4. DEP_TOL = 1e-12 (mplcp_qr.rs:34) missing from the MAP constants table.
Also at merge: run cargo check with box118_diag (not in the note's list).

## Open before the switch can become default (step 2)
5. Skipping reason 5 is justified for mu but not for the laws (mplcp.rs:2189-2205, 2365, 2439-2457; rank1_case2 2124-2130): with QR every call is forced, no symmetry test, no retry, kl = None, so the member loop reads the tableau law exactly on the calls main judged too noisy (6,443 on masses4_N5). "0 data-route fallbacks" is partly a removed law repair. Candidate cause (not shown) of the masses4_N5 stray and pop_047 losses (task #102: 1e-7 law error decisive on masses3_N7). Fix in step 2 (QrBasis::law exists) or keep main's law-trust rule in the QR branch.
6. The 2 worse pop_047 variants are undiagnosed; 4 genuine sets lost fails the plan's stage 2 criterion; walk_scale masses5_N3 theta:1e3 also worse. Second suspect: Case 1 under QR hands over the basis only for rho-decided toggles (mplcp.rs:3799-3801, d.path != Tableau), ~99k children factored from scratch on masses4_N5 where main pivots; it also turns on the layer's Case-1 branch, off by default (PARTS bit 0, mplcp.rs:3685).
7. DEP_TOL inconsistent with decision thresholds (mplcp_qr.rs:166): add_row accepts relative residual > 1e-12, decisions call a row dependent at rho <= 1e-19 (residual 3.2e-10); a row in between enters with R diagonal ~1e-11 and a noise Q column, mu reaches 1e11, and a later independent row can read as zero (unsafe direction). Reachable via from_rows on sets the Gram factorization accepted. Raise DEP_TOL to ~sqrt(RHO_NONZERO) = 1e-9 so such a child falls back to the data route.
8. "A structural zero reads about eps^2 at every conditioning" (mplcp_decide.rs:521-523, note section 1) overclaimed: b = L^-1 a carries eps cond(L) error; safe direction (code 3, walk), but "undecided 0" measured on 5 base problems only.
9. No finite check on mu (mplcp_qr.rs:488-501): a NaN multiplier is silently treated as zero in the all_ref loop (mplcp.rs:2370-2411); return None when any entry is non-finite.

## Answers
1. Switch off costs nothing material: B = A L^-T only under qr_decisions() && eq.is_empty() (mplcp.rs:254); Tab::qr is None everywhere; 8 bytes per Tab; 512 MiB budget unaffected. Not gated: the R1_REFUSED atomic increment on every rank-1 refusal (mplcp.rs:2136-2141, 2146-2149): put it behind radius_split or the sharded counters. masses3_N6 off/main 1.106 (n=3, A/A 0.991-1.005) uncommented; no code reason found, reads as noise.
2. No clash on tu/tfl (tol-params fields unchanged); the branch adds only qrd.
3. Two Gram-Schmidt passes suffice; Givens drop correct; update chains bounded by REFACTOR = 32.
4. Rank-1 gate sound w.r.t. rho_eq_pivot and gram_eq_column; stricter than main; tie checks untouched; reason 5: see 5.
5. Concurrency: QrState is Arc<QrData> + Vecs, Send + Sync; parallel path not run.
6. Switch-off merge readiness: no default-path behaviour change; Dep::qr written but never read; #![allow(dead_code)] over step-2 code.
7. Docs: no em dashes; report() gains two lines for MPLCP_L1_REPORT users; the switch-on gate predates the rebase (only switch off re-gated).
