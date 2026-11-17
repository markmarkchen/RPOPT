# Hand-off: diagnosis 2 (branch diag2-ledger off a6a7e48)

Result: `mplcp_gap_ledger_2.md` (tables, "what changed since diagnosis 1", answers to Q1 to Q6, ranked levers); scripts and derived tables in `mplcp_gap_ledger_2_raw/`.

Merge only the two markdown files and the `_raw` folder. The code on the branch (head `ae06408`) is instrumentation and is not for merge: gated laps in `rank1_members_flat` (`radius_split`), builder boundary statics and `set_builder_boundary`, clip key widened to 10 slots, examples `gap_pair_long` and `builder_ab`. `mplcp.rs` and `mplcp_build.rs` stay frozen on main.

Cluster: `/scratch/negishi/hsuhsing/diag2` (bin, out, lists, sbatch); raw JSON in `out/`. Nothing is running; the `/tmp` build directory was removed by its trap.

Open item for the next measurement: 9.5% (masses4_N4) and 12.2% (masses5_N3) of the solve lies outside the builds and `adjacent` (facet loop wall time 19.9% and 24.0% against `adjacent` 10.8% and 12.4%); diag2-flame's masses census may be the place to time the loop code outside `adjacent`.
