# Hand-off: mplcp-layer1 (phase B fix round: layer as a fallback)

Branch `mplcp-layer1` in its own worktree, rebased onto main cc65f45 (conflicts in `mplcp.rs`, `walk_scale.rs`, resolved; see change note section 8). Not merged, not pushed.

## State

- `rank1_case2` is a wrapper over `rank1_inner(.., layer)`: main's rules first; on refusal reason 3 (rows not consulted, measure <= 1e-3) or 5 the call is decided again with `layer = true` (rows, KKT facet law). Reasons 6 and 9 are not retried (the layer meets the same band). `adjacent` Case 1 is main's (part bit 0 off, default `PARTS` 14). The z-column check stays. `MPLCP_LAYER1=0` restores main.
- Counters: `L1 fallback reason3 tried/decided reason5 tried/decided` in the layer report.
- Under the defaults (`RHO_WIDE` on) the layer is the reason-5 fallback only; census reason counts include refusals the fallback later settled.
- Gate 8: sets 157/157 and 38 variants identical; masses4_N5 0.671, masses5_N4 0.760, masses3_N7 0.821; 39 targeted tests pass (full suite not rerun).
- Notes: `docs/review/changes/mplcp-layer1.md`, `bench/results/mplcp_layer1.md`, README entry, MAP rows, `docs/tableau-numerics.md` (what layer 2 claims).
- Remote: `~/rpopt/layer1/` (`src-m8`, `src-l8`, `bins/{m8,l8}`, `gate8/`).

## Open

- pop_047: one region has a different row count from main (same sets), see section 1 of the results file.
- masses4_N5: rows differ by up to 4.2e-5 relative on 10 rows (16 regions); the sets are equal.
- Layer 1b: `vanish_row`, ratio ties (reasons 7, 8), the walk's own tests, absolute `tve` tests.
- Parallel parity: not checked, deferred (serial focus).
