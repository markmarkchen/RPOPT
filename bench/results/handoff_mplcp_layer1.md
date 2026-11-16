# Hand-off: mplcp-layer1 (phase B)

Branch `mplcp-layer1` in its own worktree, rebased on main 05e7aee. Not merged, not pushed.

## State

- Layer on by default (`set_layer1`, `MPLCP_LAYER1=0` off). Wired: `adjacent` Case 1 (`dependency`, `entry_sign`), `rank1_case2` (gate, multipliers, signs, KKT facet law `kkt_lambda`).
  The z-column check stays (S2 is not done: dropping it loses regions on row-scaled variants).
- The decision is the cheap path (pivot part and probe, argmax entry pair error, no error below the floor); `dependency_full` is the whole-row version, kept for tests and the audit.
- Notes: `docs/review/changes/mplcp-layer1.md`, `bench/results/mplcp_layer1.md`, README entry, MAP rows.
- Remote: `~/rpopt/layer1/` (`src-l6`, `bins/{main,l6}`, `gate6/`); target `/scratch/negishi/hsuhsing/layer1`.

## Open

- Layer 1b: `vanish_row`, ratio ties (reasons 7, 8), the walk's own tests, absolute `tve` tests.
- Cost on millisecond problems (1.0 to 1.19): a tableau-side zero verdict would cut it.
- 16 large problems have rows differing at 1e-6 with equal sets: unclassified.
- Parallel parity not checked.
