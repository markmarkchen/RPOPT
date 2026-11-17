# mplcp profile report data (profile-doc)

Report: `Report/rust migration report/profile/mplcp_profile.tex` (PDF copy one level up as `mplcp time profile.pdf`).
Measurement only; the default solver path is unchanged. New code: `examples/hw_profile.rs` (perf_event_open counters), `examples/alloc_profile.rs`
(cargo feature `alloc_count`, off by default), `examples/solve_cg.rs` (callgrind driver), scripts in `bench/profile_doc/`, trend chart in `bench/profile/`.

* `mplcp_profile_doc.json` all numbers; `mplcp_profile_doc_callgrind.csv` top 25 functions (exclusive and inclusive) and area totals per solver and instance.
* `raw/hw`, `raw/alloc`: task outputs; `raw/cg.tar.gz`: callgrind listings (exclusive and inclusive, all functions).
* Rebuild tables and figure: `analyze.py <data dir> <this dir> <report profile dir>` (needs matplotlib).
* Runs: build job 46121198 and 46122095 (hw_profile rebuild), callgrind array 46122096, alloc array 46122097, counters array 46123279, Negishi `~/rpopt/profdoc`.
