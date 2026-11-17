# search-cut-cleanup: the switch and the old paths removed

Branch `r1-prefilter` off main `14837de`. Results: `bench/results/mplcp_r1_prefilter.md` section 1. Follow-up of `search-cut.md` (review `docs/review/reviews/search-cut.md`, recommended before QR step 2b resumes).

## Diff map (`src/algorithms/mplcp.rs`, `tests/mplcp_search_cut.rs`)

| item | change |
|---|---|
| `MPLCP_SEARCH_CUT`, `set_search_cut`, `search_cut()`, `SEARCH_CUT`, `SC_GNORM`, `SC_AKEY`, `SC_PMEAS`, `SC_COLW`, `SC_DEFAULT` | removed (the constants were `pub`; nothing outside the test used them) |
| `toggle_known`, `all_neighbours_known` | the old path (bit set and key rebuilt from `tab.rvars()` per call) removed; only the `A_CACHE` path remains |
| `rank1_inner` | `pm_cell` starts from the handed-over `pmeas` and `pmeas_of` forms it at most once; the bit-set / z-row / slack-column preparation uses the cache whenever `seen` is given (`a_cut = seen.is_some()`); without a Seen table the z rows come from the scan as before and the columns from `tab.col_of` |
| `ACache::fill` | the slack columns are always formed (bit 3 was always on with bit 1) |
| `adjacent` | `gc_use = epoch != 0` (the gradient-norm cache is used inside `expand_candidates`; a caller outside it, epoch 0, forms the norm in place) |
| debug asserts | kept: `ACache::ensure` (key, size, bits, z rows, columns) and the `gcache` read |
| `tests/mplcp_search_cut.rs` | the mask-0 comparison is replaced by a stored reference: region count, facet-row count, hash and sorted-set hash of `region_hash` (same program loading, solve call and hashing: `from_json_file_tol`, `solve_mpqp_with(.., MpqpAlgorithm::Mplcp, ..)`, E and f rounded to 1e-9) on masses2_N4, sys3x2_N3, masses3_N2, pop_073, pop_054, taken from main `14837de` (`out_sets/main`) |
| `bench/search_cut/` | `cln_build.sh`, `sets_cln.txt`, `ws_cln.txt`, `cg_cln.txt`, `cg_m14.txt`; older scripts keep their `MPLCP_SEARCH_CUT` argument (the variable is now ignored) |
| MAP rows 4a, 4b, 4d, README | the switch mentioned in them removed |

What the old test checked that the new one does not: the order of the regions (the new test sorts them), the exact bits of E and f (the new one rounds to 1e-9), and the Chebyshev radius (not hashed). What it checks that the old one did not: the regions of main, not only agreement between code paths of one binary, so a change elsewhere in `mplcp` that alters the regions also fails it (regenerate the constants as the header of the test says). Review: `docs/review/reviews/search-cut-cleanup.md`; after it, the unreachable `else if let Some(sn) = seen` branch of `rank1_inner` (the old key and bit-set rebuild) and the alias `c_cut` were removed.

## Why it is exact

The removed code is the mask-0 path, which the gate of `search-cut` showed to give the same regions as the cached path. The remaining code is the cached path as merged: the arithmetic of every computed quantity is unchanged. The file contains nothing else changed.

## Gate (Negishi, serial, 1 CPU, `--exclude=a420`)

* `region_hash mplcp` (gate profile), 157 problems + six 20/30 problems, against `out_sets/main` (14837de): identical on 163 of 163 (count, rows, hash, sorted-set hash, `.sets`).
* `walk_scale`, 50 variants, against `out_ws/main`: identical on 50 of 50.
* Tests: lib `algorithms::mplcp`, `mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows`, `mplcp_search_cut` (new reference), `mplcp_tableau_law`, `mplcp_undecided`: 7 of 7 pass (gate profile; the debug-assert build of the previous gate was not repeated, the assert code is unchanged).
* Instructions (callgrind): pop_021 716,625,940 to 715,509,874 (-0.16%), pop_010 52,715,176 to 52,577,096 (-0.26%).
