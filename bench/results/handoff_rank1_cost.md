# Hand-off: rank1-cost (branch `rank1-cost`, off `b7cdb35`; not merged)

Result: `mplcp_rank1_cost.md`. Change note: `docs/review/changes/rank1-cost.md` (soundness of each bit).

Outcome: bits 1 to 3 of `MPLCP_R1COST` (default 14) save about 2% serial (median 0.983 over 32 problems, 0.945 to 0.96 on the large rand and pop problems; A/A 1.000), sets identical on 163 of 163 and 50 of 50 walk-scale variants.
Bit 0 (early all-known skip) is slower (1.010) and off. The time of empty searches is the LP proof of infeasible members that DAQP does not certify (14% to 50% of tested members); that is the next lever
(`daqp_certainly_empty` margin and pause, or an exact infeasibility proof), outside this branch's files.

Code: `src/algorithms/mplcp.rs` (`rank1_inner` prologue pool, `rank1_members_flat`, `two_row_empty`, `all_neighbours_known`, `r1cost`), `src/bprof.rs` (slots 13 to 20, `radius_split`), `examples/r1c_pair.rs`, `bench/rank1_cost/` (build, sets, scale, time, count, test tasks; `diff_sets.py`, `an_time.py`).
Cluster: `~/rpopt/rank1cost/` (sources, `bins/`, manifests, small `out/`); big outputs were on `/scratch/negishi/hsuhsing/rank1cost/`, deleted with the targets. Binaries are not in `bincache`.
Merge notes: layer 1b edits `vanish_row` and the walk; this branch touches `rank1_inner` only at the `zrows_all`/`pm`/`pm_mu` declarations (now pooled references) and replaces the member loop under a switch. After a merge rerun the 163-problem set gate and `r1c_pair`.
Not done: full suite, parallel mplcp, full-precision row comparison.
