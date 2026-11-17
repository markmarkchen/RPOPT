# Hand-off: matroid-census

Branch `matroid-census` (base main `56bc3c9a`), not merged. Numbers and Lean statements: `bench/results/mplcp_matroid_census.md`. Code: feature `matroid_census` (off by default; `src/matroid_census.rs`, hooks at the end of `src/algorithms/mplcp.rs` and in `adjacent`, `rank1_inner`, `expand_candidates`; `pdaqp::MixTester` with verified Empty verdicts; `examples/matroid_census.rs`). Scripts, manifests and `report.py` in `bench/matroid_census/`; raw records in `bench/results/mplcp_matroid_census_raw/`. The Negishi directory `~/rpopt/mc` is deleted.

## State
- Measurement finished: 326 consistency runs (163 problems, dep rows off and on), 50 walk variants, 75 pricing runs, 44 + 50 multi-row runs, 0 failures, no run hit the hook budget.
- `cargo check` with and without the feature passes; nothing in the default path changed (all hooks are `cfg(feature = "matroid_census")`, plus a `built` field in pdaqp's `Work` under the same cfg).

## Findings for the coordinator
1. H1: 0 refutations in 8.5 M saturated slack facets (40 second-row pairs on 4 problems, all explained; the other facets only show that no dependent row was missed); 1,262 disagreements only in the three `theta:1e3` walk variants. H1 is a theorem (L2), so either the scan's flag is false or the facet piece is lower-dimensional; not tested. Scan and LP disagree on 144, 26 and 173 multiplier flags in exactly these variants.
2. H2: no found region has a LICQ-violating active set (builder refuses them), so H2 is tested one-sidedly (c independent of A on every slack facet). A direct test needs degenerate regions built on purpose.
3. Coverage 100% of 8,382,838 saturated rank-1 facets; 96.1% of saturated expanded regions certified (the census counts expanded regions: 1,086,031 against 1,264,046 final). Lambda facets carry no certificate for multiplier ties.
4. Price table biased against C: the oracle charges C for every member A + c - j (j in P-) of an eligible facet, F only for the unseen ones, so net (0.0 to 0.4% on the four losers, 2.0% pop_010, 0.0% pop_017) and ceiling (up to 4.7%) are not upper bounds. The recommendation rests on task #125 (C timed on unseen members only: net saving 1.7%) plus the overlap: certification selects 687,667 of 715,473 saturated regions (96.1%). The matroid adds no saving beyond #125's, and its certification cost (8% to 43% of the solve, unoptimised) and the one-time table (more than a whole solve on pop_009, pop_014, pop_059) only subtract. Recommendation: do not build a matroid mode on this evidence.
5. Audit: with the LP-verified Empty verdicts C misses no final region by emptiness; its Gram LICQ test calls 296 final regions LICQ-violated (masses4_N3 203, pop_007 75); their full G-rank is inferred from the builder (no code computes it), the three causes of the verdict are not separated, and the sets are not all stored.
6. After a DAQP `Empty` verdict the LP finds a feasible point within tolerance in 83% (masses4_N2), 57% (masses4_N3), 41% (masses3_N2), 16% (pop_017) of the cases; whether those sets are regions was not tested (thin-check #127 found such sets thin or empty on masses). Verification cost: 2% to 22% of C.
7. Multi-row candidates: rank, dependency sign and theta conditions remove 0.7% of the never-region candidates (pop_045 83%, pop_059 35%, masses 0%); the rest is LP (25.6% infeasible, 23.7% feasible, 50.1% undecided in my LP). The theta conditions were not evaluated on 3,537 of 5,828 facets (bounding box failed; masses10_N2 8 of 8, masses3_N7 688 of 835), so the 0.7% and "masses 0%" are lower bounds. Sound on 3,584 truly adjacent final regions except 33 LP-class slivers; dependency sign needs the exact-map gate.

## Open
- The LP formulation of the multi-row classification leaves 50% undecided; a better-posed LP (facet coordinates, nu >= 0 and residual inside the facet's affine hull) would turn that into infeasible / feasible.
- H2 direct test with built degenerate regions; the Lean round of section 5 of the note (L1 to L5).
- The overlap of the stored polytopes of thin neighbouring regions in the masses partitions (section 4 of the note) was not examined.
