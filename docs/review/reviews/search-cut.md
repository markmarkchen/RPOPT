# Review: search-cut (9535ca8 on d62077a), Fable, 2026-11-17

Verdict: MERGE. No stale-cache use found, no blocking finding; four small fixes worth doing before or right after the merge. Read only. Line numbers are src/algorithms/mplcp.rs at 9535ca8.

## Exactness
- Bit 0 (row norms): exact. row_gnorm (3542) is the old inline expression, same iterator and order; the region tableau is &Tab with no interior mutability, so it cannot change between the facets of one expand_candidates; the fill pass (3768-3775) reads the same law_row as the main loop.
- Bit 1 (key and bit set): exact. ACache::ensure (2171) is the old loop of toggle_known and all_neighbours_known line for line; rank1_inner's key0 (2638-2647) differs only in XOR order; Seen::words() equals the old width (new_seen 4963 passes the same max, zob has max + 1 entries); cached zrows in ascending row order as the old filter gave.
- Bit 2 (pivot measure): exact. pm_full (3897) set only when single holds (zrows.len() == 1, pv[0] == zrows[0], var < n, kk the same col_of(comp(var, n)) as rank1_inner 2292-2297); none of zrows, pv, tab changed between 3897 and the calls at 4044 and 4068; Tab::pivot_measure is pure.
- Bit 3 (slack column): exact. ccols[ai] (2493) indexes the unfiltered enumerate of zall, copied from the same cache.
- Invalidation by structure only: adjacent has one call site (6214); toggle_known, all_neighbours_known, rank1_case2 are called only from adjacent; no child module calls them; the walk's work tableau never reaches a cached function; the deferred pivot is resolved before expand_candidates.

## Concurrency
REGION_EPOCH, A_CACHE, ADJ_BUFS, R1_BUFS are thread-local; no rayon call beneath expand_candidates (par sites only at 7386, 7418). Parallel path not run with the switch on; not needed for the merge.

## Findings, ranked
1. Unguarded cache validity (should fix, cheap): mplcp.rs:2171 (ensure) and 3769 (gcache) are keyed on the thread epoch alone; a future caller of adjacent or rank1_case2 outside expand_candidates, or with another tableau in the same epoch (QR step 2b, a hybrid node, a unit test), would silently read the previous region's key, bits, columns and norms. Add a debug_assert in ensure and at the gcache read that recomputes and compares (or stores and compares tab.rvars()), plus a one-line comment at 6115 that every cached function must stay under this bump.
2. Stray files (fix): bench/search_cut/sets_task.sh.bak, sv_task.sh.bak, ws_task.sh.bak and test_task.sh-e (a sed -i leftover) are committed.
3. Missing parsing scripts (docs): mplcp_search_cut.md section 1 names agg.py, callers.py, lines.py as the source of the section 2 tables, not in bench/search_cut/. Commit them or say they were not kept.
4. "Every combination" overstated (docs): tests/mplcp_search_cut.rs:26, the a33bcca message and results Answer 2 say every combination; the test runs masks 1, 2, 4, 10, 15 against 0. Reword; also say bit 3 does nothing without bit 1 (c_cut = a_cut && ..., 2416), so mask 8 equals mask 0.
5. README (project rule): no line for MPLCP_SEARCH_CUT; the Review section of the change note is still "to be filled".
6. Mid-solve mask change (minor): mplcp.rs:2134, set_search_cut is public and process-global; if bit 3 is switched on by another thread mid-region, ccols is empty while c_cut is true and 2493 panics. A doc comment "set between solves only" is enough.
7. Eager col_of (minor): mplcp.rs:2194, ensure now calls tab.col_of(x - n) (which unwraps) for every z row on the first cached call of a region, including from toggle_known, which never did that lookup; safe for a complementary region basis; a new panic surface only if that ever stops holding. A comment is enough.
8. MAP line numbers (pre-existing): rows 4a, 4b, 4d cite adjacent 2548 and rank1_case2 1683; the real lines are 3734 and 2242.

## Switch-off layout cost
Paid only at mask 0. Recommendation: merge with the switch now, then delete the old paths and the switch in a small follow-up before QR 2b resumes; that follow-up re-measures instructions and replaces the mask-0 test with a stored reference.

## Merge
git merge-tree e145b4f 9535ca8: clean. Docs: no em dashes; numbers agree across note, results and hand-off.
