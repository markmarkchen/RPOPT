# small-search: measurement tools and counters (the memo was removed)

Branch `small-search` off main `04e3be4`. Results: `bench/results/mplcp_small_search.md`. Review: `docs/review/reviews/small-search.md`. `src/algorithms/mplcp.rs` is byte-identical to `04e3be4`; no default changes. The candidate `MPLCP_EMPTY_MEMO` (commit 2faa6b5) failed its gate and is not in the tree: it is on tag `small-search-memo-2faa6b5`.

## Diff map

| item | change |
|---|---|
| `src/census.rs` | counters `PdGen`, `PdGenKnown` appended before `CounterEnd` (indices of existing counters unchanged). The tagged build also had `R1EmptyMemoHit` after them, so the committed `cen*.json` have the counters after `CounterEnd` one position later than this tree. |
| `src/algorithms/pdaqp.rs` | `PdGen` and `PdGenKnown` bumped in `push` (census builds only: `census_bump!` expands to nothing otherwise) |
| `examples/ss_warm.rs` | one warm solve inside `timed_solve`, for `valgrind --toggle-collect=timed_solve` |
| `examples/ss_cpi.rs` | cycles, instructions and event counts per warm solve via `perf_event_open` (raw syscall, no new dependency), paired blocks in rotated order with an A/A slot; `read_format` 3 and the running fraction printed; compiled only on Linux x86-64, a stub elsewhere |
| `bench/small_search/` | a record of the scripts, manifests and parsers as run (paths are those of the Negishi scratch trees and `/tmp`; not rerunnable as committed) |

## The removed candidate

The memo skipped a member whose facet piece had been proved empty, keyed on the member's active set. Gate (same memo binary, switch off against on): `region_hash` identical on 117 of 163 problems, sorted sets on 157 of 163 (masses3_N7, masses4_N3, masses4_N5, masses5_N4, pop_032, pop_097 differ by one or two regions), walk-scale 10 of 50. Callgrind warm solve: pop_021 -5.83%, pop_059 -0.54%, pop_014 +0.43%, pop_009 +0.15%.
