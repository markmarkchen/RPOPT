# small-search: measurement tools and a failed switch (default off)


**Update:** the `MPLCP_EMPTY_MEMO` code was removed from `mplcp.rs` and the counter `R1EmptyMemoHit` from `census.rs`; both stay on tag `small-search-memo-2faa6b5` (2faa6b5). The tools, `PdGen` counters, pdaqp bumps and results remain.

Branch `small-search` off main `04e3be4`. Results: `bench/results/mplcp_small_search.md`. Nothing here changes a default; the branch is not proposed for merge as code (the tools could be taken alone).

## Diff map

| item | change |
|---|---|
| `src/algorithms/mplcp.rs` | `MPLCP_EMPTY_MEMO` (`empty_memo_on`, `EMPTY_MEMO`, default 0): in `rank1_members_flat` a member whose facet piece was proved empty (two-row test, DAQP, LP) is remembered for the solve (cleared at the start of `pivot_solve`) and skipped when another facet proposes the same active set. `zof` moved above the cut loop (lazy, called only with the switch on or where it was called before). **Failed its gate** (sets differ on 6 of 163 problems, `region_hash` on 46, walk-scale 10 of 50 identical): not exact, not for merge. Remove before merging the tools. |
| `src/census.rs` | counters `PdGen`, `PdGenKnown`, `R1EmptyMemoHit` appended before `CounterEnd` (indices of existing counters unchanged) |
| `src/algorithms/pdaqp.rs` | `PdGen` and `PdGenKnown` bumped in `push` (census builds only: `census_bump!` is empty otherwise) |
| `examples/ss_warm.rs` | one warm solve inside `timed_solve`, for `valgrind --toggle-collect=timed_solve` |
| `examples/ss_cpi.rs` | cycles, instructions and event counts per warm solve via `perf_event_open` (raw syscall, no new dependency; Linux x86 only), paired blocks in rotated order with an A/A slot |
| `bench/small_search/` | sbatch scripts, manifests, parsers (`ssfn.py`, `sstab2.py`, `sspd.py`, `sscpi.py`) |

## Why it is not exact

The memo assumes that a member whose piece of one facet is empty has an empty piece of every other facet of the same dependent set. It does not: the member can reach another facet, which then emits it with a different hint (different floats) or, on six problems, not at all (masses3_N7, masses4_N3, masses4_N5, masses5_N4, pop_032, pop_097: one or two regions fewer or more).

## Gate (Negishi, serial, 1 CPU, `--exclude=a420`)

Same binary, switch off against on: `region_hash` (gate profile) 117 of 163 identical (hash and sets), sets identical 157 of 163; walk-scale 10 of 50. Callgrind warm solve: pop_021 -5.83%, pop_059 -0.54%, pop_014 +0.43%, pop_009 +0.15%.
