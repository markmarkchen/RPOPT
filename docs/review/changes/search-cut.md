# search-cut: per-region caches for the neighbour search (work that decided nothing removed, results bit-identical)

Branch `search-cut` on main `d62077a`. Results: `bench/results/mplcp_search_cut.md`. Hand-off: `bench/results/handoff_search_cut.md`. MAP rows touched: 4a, 4b, 4d.

**Note (search-cut-cleanup):** the switch `MPLCP_SEARCH_CUT`, `set_search_cut` and the old paths described below were removed; the code is the always-on cached path. See `docs/review/changes/search-cut-cleanup.md`.

## 1. Purpose

Lever A of `mplcp_build_analysis.md`: the serial excess over the winner sits in the neighbour search outside the LP kernels and the builds. A callgrind split of
that code (four problems) found one kind of waste that decides nothing: quantities that depend on the region only (or on one row and column) and were formed again
for every facet. Four switchable cuts remove them: 1.0% to 4.2% of the instructions of a solve (pop_021 -1.99%, pop_010 -4.23%, pop_073 -3.69%, rand_t10
-0.96%) and 1% to 4.5% of the serial time on the pop problems. Nothing that picks between a candidate, the walk and "nothing across" was changed.

Result stated plainly: the search group is 14% to 26% of an mplcp solve and the cuts remove 7% to 21% of it; the rest computes decisions (section 4).

## 2. Diff map (`src/algorithms/mplcp.rs`, `src/algorithms/seen_set.rs`)

Switch: `MPLCP_SEARCH_CUT` (environment, bit mask, read once) or `mplcp::set_search_cut(mask)`; default `SC_DEFAULT` = 15; 0 = the search of d62077a.

| bit | commit | item | what |
|---|---|---|---|
| 0 | d2b5215, 6fb69d2, 0f29bc3 | `row_gnorm`, `vanish_row_g`, `AdjBufs.gcache`, `REGION_EPOCH` | the gradient norm of every law row of the region tableau is formed in the first facet of the region (its own pass) and read by the other facets; `vanish_row` is `vanish_row_g(.., row_gnorm(..))` for the other caller |
| 1 | e3c541d | `ACache` (thread-local), `Seen::words()`, `toggle_known`, `all_neighbours_known`, `rank1_inner` prologue | key (XOR of Zobrist words), size, bit set and z rows of the region's active set A, formed once per region; the bit-set width comes from the Seen table |
| 2 | 304c4f1 | `rank1_case2` / `rank1_inner` argument `pmeas`, `pm_full` in `adjacent`, `pmeas_of` | the pivot measure of (c, kk): `adjacent` hands over the value it formed, `rank1_inner` forms it at most once |
| 3 | ebbcb7f | `ACache.colw`, `R1Bufs.ccols` | the column of w_j for each z row, searched once per region |
| | a33bcca | `tests/mplcp_search_cut.rs` | masks 1, 2, 4, 10, 15 against mask 0 on five problems: active sets, `to_bits` of E and f, Chebyshev radius, same order |
| | | `examples/sc_time.rs`, `bench/search_cut/*` | in-process timing; builds, tasks, manifests, analysis |

`REGION_EPOCH` (per thread) is bumped at the top of `expand_candidates`; both caches are valid for one value of it (0 = none). `adjacent` is called only from
`expand_candidates` (`grep`), with the region's tableau, so a cache filled by the first facet belongs to every later facet of that region. In the parallel path
each rayon thread has its own epoch and caches.

Not touched: the walk, `build_cand`, the builder, the LP engine, DAQP, `decide`, the QR code (the forked QR step 2b edits `Basis` and the laws; `rank1_inner`'s
QR branch is read-only here, only its argument list and the prologue changed).

## 3. Why each is exact

- **Bit 0.** `row_gnorm` is the expression `sqrt(sum_k rr[1+k]^2)` that `vanish_row` evaluated inline, same iterator, same order. `rr` is a row of the region
  tableau's law (`tab.law_row(i)`), which has no pending pivot in `expand_candidates` and does not depend on the facet. `vanish_row_g` receives the value instead of
  forming it. The gradient part of `VanishRow` (`gnorm`, later maxed with `rds` on the rare path) is unchanged.
- **Bit 1.** The key of A is an XOR of Zobrist words (`Seen::z`), which is order free, so the cached key equals the one built in the old order; the old `key0` of
  `rank1_inner` is `key(A) ^ z(c)` and the cached form adds the word of c last. The bit set is a function of A (and `Seen::words()`, which equals the old
  `(max index >> 6) + 1` because `Seen::new` allocates `max + 1` words); `rank1_inner` copies it and sets the bit of c as before. The z rows (rows whose variable is a
  multiplier) are listed in row order as the old `(0..n).filter(..)` did. The cache is filled from the same `Seen` the facet searches read.
- **Bit 2.** `pivot_measure(p, tab, c, kk)` is a pure function of its arguments. `adjacent` passes the value only when it formed the full measure for the single
  vanishing row `v == zrows[0] == pv[0]` with `kk = col_of(comp(var, n))`, which are `rank1_inner`'s `c` and `kk`; the layer branch (`l1_dep`) does not use it.
- **Bit 3.** `col_of(var)` is `col_var.position(..)`, a function of the tableau; the cache stores it for the same rows.

Soundness check by test: `tests/mplcp_search_cut.rs`; by gate: sections 5 and 6 of the results file.

## 4. Findings and open points

| point | status |
|---|---|
| Search group is 14% to 26% of mplcp's instructions; the cuts remove 7% to 21% of it | recorded; the ceilings of the synthesis (13% to 25% of time) are not reachable by exact cuts |
| 68% (pop_021) and 97% (pop_010) of the rank-1 calls end before the member loop (no positive multiplier, or all members known) | the n-row vanishing test and the multiplier pass are what decide it; a certified pre-filter is the next lever (a decision) |
| `null_basis_into` runs for 2,000 of 4,500 calls only to feed the tie test (reason 7) when all members are known | cannot be skipped: a tie sends the facet to the walk |
| `rank1_members_flat` builds the facet polytope (33 x 6 x 7 products on pop_021, 18 k instructions on rand_t10) per call with an unknown member | not skippable without a new rule; blocking the sums for speed was not done (not in the allowed set) |
| With the switch off the new binary executes +0.1% to +2.6% instructions against the d62077a binary (code layout of the facet loop) | accepted; default on |
| `idx_ctx` is formed in the pop and again in `expand_candidates` (0.04% of pop_021) | not cut |

## 5. Gate (Negishi, serial, 1 CPU, `--exclude=a420`)

- Region sets, 157 problems plus the six 20/30 problems: `region_hash` hash, sorted-set hash, region and facet-row counts and the `.sets` file identical to main
  `d62077a` on 163 of 163 (main re-run at d62077a).
- walk_scale, 50 variants: result file (without solve time) and `.sets` identical on 50 of 50.
- Instructions (callgrind, `flame_solve`): pop_021 690.29 M to 676.53 M, pop_010 52.65 M to 50.43 M, pop_073 18.02 M to 17.36 M, rand_t10 26.02 G to 25.77 G.
- Paired timing (`sc_time`, in-process medians, A/A pair): sc/main 0.955 to 0.994 on nine problems, median 0.987, A/A median 1.002 (results file section 7).
- Tests: `mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows`, `mplcp_search_cut`, `mplcp_tableau_law`, `mplcp_undecided`, lib `algorithms::mplcp` (19 passed, 1 ignored).
- Not run: the full suite, parallel mplcp.

## Review (Fable, merge)

Full review: `docs/review/reviews/search-cut.md`. Verdict: merge. All four bits found exact (same expressions in the same order, no interior mutability between the facets of a region, invalidation by structure only); no stale-cache use found; no rayon call beneath `expand_candidates`, the parallel path was not run with the switch on.

Findings and what was done on branch `search-cut-fix`:

| # | finding | action |
|---|---|---|
| 1 | cache validity rests on the thread epoch alone | `debug_assert` in `ACache::ensure` (recompute and compare key, size, bits, z rows, columns) and at the `gcache` read (bitwise norms); comment at the epoch bump that every cached function must stay under it |
| 2 | stray `.bak` files and `test_task.sh-e` | deleted |
| 3 | `agg.py`, `callers.py`, `lines.py` not in `bench/search_cut/` | not kept; the results file says so |
| 4 | "every combination" overstated | reworded to masks 1, 2, 4, 10, 15 against 0; bit 3 needs bit 1, so mask 8 equals mask 0 |
| 5 | README line, Review section | done |
| 6 | mask change mid-solve | `set_search_cut` doc comment: set between solves only |
| 7 | eager `col_of` in `ensure` | comment |
| 8 | MAP line numbers of rows 4a, 4b, 4d | corrected |

Gate of the fixes (Negishi, serial, 1 CPU, `--exclude=a420`, `bench/search_cut/scf_build.sh`): the mplcp test binaries, `mplcp_search_cut` included, and lib `algorithms::mplcp` (19 passed, 1 ignored), built with debug assertions on (gate profile with `-C debug-assertions=on`), pass 7 of 7 with the new cache asserts live; `region_hash` (gate profile) on 20 problems (`bench/search_cut/sets_scf.txt`): hash line (without solve time and memory) and `.sets` identical to the 9535ca8 outputs on 20 of 20. No timing.

Follow-up (recommended by the review, not done here): delete the old paths and the switch before QR step 2b resumes, re-measure instructions, replace the mask-0 test with a stored reference.
