# Hand-off: gap ledger (branch gap-ledger, off cc65f45; masses re-run on 6a44485 in a scratch branch)

Result: `mplcp_gap_ledger.md` (tables, family summary, ranked levers); counters for the structure study: `mplcp_gap_ledger_counters.tsv` (one row per problem, `tree` column says which main the row is from).

Code (measurement only, nothing changes unless `--features radius_split`):
* `src/bprof.rs`: counters `G_*` (tableau rebuilds and their time, depth-cap and budget causes, lp_core refactor path).
* `src/algorithms/mplcp.rs`, `src/solver/lp_core.rs`: the `#[cfg(feature = "radius_split")]` hooks.
* `examples/gap_pair.rs` (paired timing with an A/A copy), `examples/gap_ledger.rs` (all counters of one solve, optional `.rpsol` save; needs the feature).

Cluster: sources `~/rpopt/ledger/src` (cc65f45 + code) and `src_l1` (6a44485 + code); binaries in `~/rpopt/bincache/src-04e24e578fc1-...` and `src-cbc180ee0dea-...`; raw JSON in `~/rpopt/ledger/out`, `out_l1`, `out_x`.
The `gap-ledger-l1` branch holds only the cherry-pick of the measurement commit onto 6a44485 (used to build the masses binaries); it is not for merging.
Home quota was at 100% during the run (failed tasks were rerun); big `.rpsol` files went to `/scratch`.
