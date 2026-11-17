# Review of build-census 02889769 (Fable, bcensus-review), read only

Verdict: merge as a measurement after wording fixes; "certified but refused" is not a contradiction; idea 1 repeats an already rejected item. Paths under ppopt_rs/.

## Findings
1. HIGH (wording). "Certified" is a path label, not a proof. `ccls` (src/algorithms/mplcp.rs:6359-6365) records which exit of `adjacent` produced the candidate; nothing proves a full-dimensional child. The report's class (i) definition "single vanishing row, nonzero pivot" (mplcp_build_census.md:44, :38) is not what the code does: the toggle path needs one leaving row (pv.len() == 1, mplcp.rs:3769) but accepts several vanishing rows whenever none is shown blocked (mplcp.rs:3896-3913, undecided passes). The census does not record the vanishing-row count.
2. HIGH (data answers the open question). From cand.tsv, parents of the infeasible-exit toggles are slivers: masses4_N4 class 1 exit "cold LP failed" (843): parent radius median 4.8e-8 (10-90%: 1.2e-8 to 5.3e-7) vs toggles that built (4465) median 7.4e-5; masses5_N3 same (4.0e-8 vs 1.2e-4). 780 of 843 are drops (A minus j), 63 additions. These are crossings of facets of regions within a factor 5 of the 1e-8 threshold. Remove "either the certificate or the build is wrong" (:38).
3. MEDIUM. Idea 1 was already measured and rejected: bench/results/mplcp_retry_census.md:10 (item 2, interior point from the hint: 47-76% pass, no-go; task #48, "under 3%"). Cite it; record the census as the second no-go.
4. MEDIUM. The 4.3% counts across_ok = margin > 0 (mplcp.rs:7222), not margin above the thin radius; on masses 22-97% of built children per class have radius below 1e-6, so part of the counted Chebyshev time is not replaceable.
5. LOW. Refused time on masses4_N4 (cycles): rank-1 member with cold radius at or below threshold 49%, toggle with infeasible LP 22%, Singular and pair-bound under 15%. First group radii 1e-9 to 1e-10, warm and cold in the same decade.
6. LOW. Dead lines `r.n_pred += 0; let _ = unavail;` at the end of bc_record (mplcp.rs ~7232).
7. Fine: shares are cycles (TSC, analyze.py:56, :90), instructions alongside; dropping pop_014/pop_009 moves idea-1 median 4.3 -> 4.2; every hook cfg(feature = "build_census") incl. solver/lp_core.rs, lp_rev.rs, lib.rs; no em dashes.

## Certificate question
Not a contradiction. A Case-1 pivot proves a full-dimensional child only if the crossed row is a true (n-1)-dimensional facet and the only row vanishing on it (or tied rows strictly rise). The code checks neither exactly: facets come from row LPs that keep rows which only touch the region, ties pass when undecided, and the parents here are slivers. An empty, thin or rank-deficient child is legitimate degenerate behaviour. Class (ii) proves only that a piece of the facet has radius above 1e-9, nothing about a region radius above 1e-8. Class (i') Singular is the known nonzero-band vs builder-rank disagreement. Residual risk is different: when a toggle child is empty, the true neighbour across that facet was never emitted from this side. The 4 pop_017 cases first: their parents are not thin (radius about 3e-3).

## Cheap check
All 900 infeasible-exit sets (801 + 55 + 40 + 4), one 1-CPU task per problem, 4 tasks. Each task: solve once and keep the final region list; for each suspect rebuild the parent from `parent`, take the centre c of the facet of the toggled constraint, solve the QP at c + delta*n for delta = 1e-7, 1e-5, 1e-3 times (1 + |c|), skipping points outside Theta; classify the optimal active set: equal to the suspect (genuine region refused), a built region (fine), or neither (hole; report its exact radius). At most 2,700 QPs, under 2 minutes per task. Pass = zero of the first kind and every third-kind set thin.

## Speed lever
Small. The 5.8-10.3% is the region-or-not decision itself; ~70% is two Chebyshev LPs (warm, cold) ending at the same radius. Only exact saving: skip the cold re-solve when the warm LP is optimal at or below threshold, ~3% on masses, already priced in #141 (2.8-3.5%, needs verified LP duals). Suppressing emission from sliver parents is not sound (built toggles also have such parents).

## Idea 1
Not worth building. Sound in narrow form (margin above thin radius on normalised rows proves the thin test; projection test valid from any interior point), but the stored radius becomes a lower bound (read at mplcp.rs:6758, :6829, :6866), hints and probe points move, so sets and hashes change and the full gate is needed. Gain 2-4% before finding 4, same as the item rejected at "under 3%".
