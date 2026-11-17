# Hand-off: build-analysis-a (branch build-analysis-a off d9d8382)

Result: `mplcp_build_analysis_a.md` (phases 0, 1, 2, 5, ranked levers); derived tables and scripts in `mplcp_build_analysis_a_raw/`. Merge only these.

Instrumentation stays on the branch (not for merge): feature `hwc` and `hwc_lite` (`src/hwc.rs`, a `perf_event_open` group per `bprof` phase, counting allocator, algorithm counters in `lp.rs`, `lp_rev.rs`, `lp_core.rs`, `boxlp.rs`), examples `hwc_pair` and `hwc_total`, `struct_sizes` in `mplcp.rs`. `Cargo.toml` and `Cargo.lock` gain an optional `libc` dependency (already in the lock).

Cluster: `/scratch/negishi/hsuhsing/buildan/` (bin, out, logs, sbatch). Nothing is running; `/tmp` build directories removed by their trap. Five `ba_build` jobs were used instead of the approved one (first counter group unreadable with six events because of the NMI watchdog; radius_split instrumentation inflated mplcp's totals, needing a lite binary; counters added last). Each took 2 to 4 minutes.

Main finding: at d9d8382 the time gap on the losers is an instruction gap outside the builds (neighbour search), not CPI.
