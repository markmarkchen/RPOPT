# Hand-off: mplcp-layer1 (phase A)

Branch `mplcp-layer1` in its own worktree, base main 9bc883d. Not merged, not pushed.

## State

- New `src/algorithms/mplcp_decide.rs` (decision module, error estimate), included from `mplcp.rs` by one `mod decide;` line and a `pub use` list. Switch `set_layer1` (off),
  audit `set_layer1_audit`, parameters `set_layer1_params(K, E_MIN)`. `rank1_case2` and `adjacent` are untouched (branch `mplcp-r3-v3` owns them).
- Note: `docs/review/changes/mplcp-layer1.md` (inventory, API, estimate, planned gate).
- Unit tests: `cargo test --release --lib decide` (5 tests plus the ignored `error_cost` timing) on Negishi: sources `~/rpopt/layer1/src-a`, target
  `/scratch/negishi/hsuhsing/layer1`, job name `l1_build`, logs `~/rpopt/layer1/logs/`. Results: see the end of this file once filled.

## Phase B plan

1. Rebase onto main with `mplcp-r3-v3` merged.
2. `expand_candidates`: `decide::cache_reset()` once per region tableau.
3. `adjacent` Case 1: `dependency` for the pivot (F3 follows: a toggle needs a Nonzero verdict), `entry_sign` for `blocked`.
4. `rank1_case2`: the gate (reasons 3, 5, 6, 9) becomes one `dependency` call; multipliers and P- from `Dep::mult`; RHO_WIDE absorbed.
5. Port the KKT facet law (`kkt_lambda`, big-cost 8321756) for the `lam` rows (needs `kq, kc, kh, kb, kf` in `Plcp`: `Plcp::new`, `lp_plcp`, `permuted`); the refined builder law
   (b92e853) only if a region is lost.
6. Optional `Tab` fields for growth and smallest pivot (see the change note, section 4).
7. Gate as in the change note.

## Phase A results (commit 22357df, Negishi job 45981482, log `~/rpopt/layer1/logs/l1_build_45981482.out`)

- Unit tests: 6 passed, 0 failed (error estimate, threshold, dependency zero and nonzero, audit, entry_sign with NaN, Inf and subnormal).
- Cost of the error estimate on generated mpQPs (release, one core): n 42, |A| 6: full 4.3 us, sampled(4) 1.9 us, one pivot 0.9 us; n 71, |A| 8: full 7.4 us,
  sampled(4) 3.0 us, pivot 2.3 us. At these small n the 16 Schur rows dominate (full is about 3 pivots); the ratio falls with n. Measure on masses in phase B.

## Not done

Wiring, gate, timings, README entry, MAP update (phase B).
