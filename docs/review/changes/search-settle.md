# search-settle

## Purpose
Measure which searched facets return no candidate and what each class costs (base c71865f), to decide cuts for the non-build part of serial mplcp.
Result (bench/results/mplcp_search_settle.md): Theta-boundary facets 0.0%, Case 1 toggles missed by index-first under 0.3%, per-region overhead
outside the facet loop about 1.5 us per region; rank-1 facets are 6 to 27% of the solve on the six problems. No solver change was made: the
proposed cuts have nothing to cut.

## Diff map
Only feature `radius_split` code (off by default, no effect on the default build):
- `src/bprof.rs`: facet class table, overhead slots, rank-1 phase scratch, exit tag.
- `src/algorithms/mplcp.rs`: `expand_candidates` (class and timing per facet, `idx_why`), `adjacent` and `rank1_case2` (`set_exit` tags, phase timers), `pivot_solve` (overhead timers).
- `examples/build_profile.rs`: prints `sc_n`, `sc_ns`, `ov_ns`, `r1`, `tab_ns`.

## Soundness
No skip rule added, so nothing to argue. MAP rows unchanged.

## Gate
Not run: the default build is unchanged (all edits are behind `radius_split`; `cargo check` with and without the feature passes).

## Risks / open
A rank-1 speed-up would have to change `rank1_case2` or its decision sites (layer 1 overlap); candidates are the polytope setup and the emptiness proof of the unknown member.
