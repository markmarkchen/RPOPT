# Hand-off: box-118 (engine bounds taken as exact)

Branch `box-118` (base `a6bd7ad` of `box-cut`, main `4d42c5d` merged); not merged. Review `docs/review/changes/box-118.md`, results `bench/results/mplcp_box_118.md`, tests `tests/box_118.rs`
(slow tier) and `boxlp::engine_bound_tests`. The box-cut branch is not mergeable on its own without this: its default (cut from 10 parameters) hid the defect on `masses15_N2`, nothing more.

## What the branch holds

- `lp_core::solve_in`: a multiplier check on the dual tableau as a switch (`solver::lp::set_dual_check_mode(0|1|2)`, `RPOPT_LPDUAL`): 0 = the old exit (default), 1 = a rebuilt tableau must pass
  the check or is iterated again, 2 = the check at every exit. Modes 1 and 2 remove the defect but change region sets, so they stay off.
- `boxlp::engine_bound`: the bound of a box objective solved by the engine is certified from the engine's multipliers, used by the chain fallback and by the shared builder's
  `region_bbox_pts` (so by every solver). `boxlp::set_engine_cert(0|1|2)` / `RPOPT_ENGCERT`: old, certified (default), outer bound.
- Review fixes for `box-cut`: the claim "any failure goes to the engine LP, never to a wrong flag" qualified in MAP row 7, `box-cut.md` section 3 item 3 and the `boxlp.rs` header;
  `BOX_CUT_MIN_NT` comment updated; regression test `tests/box_118.rs`.
- Measurement (feature `box118_diag`, `examples/box118_diag.rs`): the confirmation of the diagnosis and an exact LP-per-row audit of both builders.

## Results in one table (serial, Negishi, 1 CPU per task)

| gate | result |
|---|---|
| genuine rows dropped, exact LP per row, `masses15_N2` | old: chain 10, shared builder 41; fixed: 0 and 0 |
| genuine rows dropped, four mpLPs (shared builder) | old 2, 8, 8, 24; fixed 0 |
| `box_rows_diff` and exact LP per row, 13 and 8 problems at 12 to 30 parameters, cut off and default | 0 genuine drops by either builder |
| mplcp sorted sets, 163 problems | identical on 163 of 163 (rows: `masses15_N2` +13, `masses4_N4` +1) |
| mplp_lex sorted sets, mpLP benchmarks | identical on 58 of 58; rows +1 to +109 on six |
| full suite | 161 passed, 0 failed, 3 ignored (164 tests, slow tier included; tag box118f) |
| paired timing against 4d42c5d (A/A 0.99 to 1.01) | mplcp 0.98 to 1.016; mplp_lex 1.00 to 1.02; graph 1.022 and 1.028 |

## Open for the reviewer

- `masses5_N3` (shared builder, `lp_flags` path): 4 rows dropped although binding in an exact LP, with every switch combination. Not the engine; not located (note section 6).
- **The lp_core multiplier check removes the defect but changes region sets** (`mplp_lex` `masses7one_N1` loses a region, sampled gap; mplcp loses 1 to 2 slivers on `masses3_N7`, `masses4_N4`), also when
  applied to rebuilt tableaux only. Cause not found; so the engine still returns non-optimal points to other callers, and only the box bounds are protected.
- `graph`: +2% to +3% for the multipliers; a flag from `lp_core` ("this optimum passed the multiplier check") would let `region_bbox_pts` skip the certificate.
- The revised LP path (n <= 16) is not covered by the check.
- Earlier statements that the shared builder is "exact" (`mplcp_box_chain.md`, `mplcp_box_cut.md`, `box-cut.md`) rest on a reference with the same defect.

Remote: `~/rpopt/box118/` (scripts `b118_*.sbatch`, `b118_build.sh`, `b118_mk.sh`, manifests `man/`, outputs `out/`, binaries `bin/`). The Negishi target directory `/scratch/negishi/hsuhsing/box118` is deleted.
