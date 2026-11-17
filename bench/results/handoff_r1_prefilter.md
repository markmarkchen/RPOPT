# Hand-off: r1-prefilter (branch `r1-prefilter`, off main `14837de`; not merged)

Results: `mplcp_r1_prefilter.md`. Change note: `docs/review/changes/search-cut-cleanup.md` (no `r1-prefilter.md`: no part-2 code).

Part 1 (commit "search-cut cleanup"): `MPLCP_SEARCH_CUT` and the old paths removed, debug asserts kept, `tests/mplcp_search_cut.rs` against a stored reference. Gate: region sets 163 of 163, walk 50 of 50, 7 of 7 test binaries; instructions -0.16% (pop_021), -0.26% (pop_010).

Part 2: measured, not built. Rank-1 calls that end before the member loop (pm empty 712, all members known 4,652 on pop_021) cost 7% to 15% of the solve; the skippable part (entry of `rank1_inner` to the member list) is 2% to 6%; the one test that would fire (zero pivot and every A + {c} - {j} known) nets at most about 1% to 3% (zero or negative at the upper lookup cost) and is exact only by gate. Bit 0 of `MPLCP_R1COST` failed because it also required A + {c}, which a rank-1 facet never has in Seen (fired 0 to 10 times).

Merge notes: touches `mplcp.rs` in `toggle_known`, `all_neighbours_known`, `rank1_inner` prologue, `ACache::fill`, `adjacent` (`gc_use`); the QR work (Basis, laws) is not touched. Needs a Fable review before merge.
Cluster: `/scratch/negishi/hsuhsing/search-cut/` (`src-cln`, `src-m14`, `bin/cln`, `bin/m14`, `out_*`); delete when done.
Next (a decision): `r1_mem_empty` (members tested and found empty, 15% of pop_021 and 14.5% of rand_t10) is a proof cost, not a setup cost.
