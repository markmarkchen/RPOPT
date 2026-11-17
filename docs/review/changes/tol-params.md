# tol-params

## Purpose
User request: "provide both abs and rel tol as arguments/parameters". The five tolerance groups that task #129 (`bench/results/scale_tol.md`, tag `scale-tol-c30c6a8`) made relative
behind the env switches `TOL_SCALE` / `TOL_OFF` are now parameters, per group, through the API. Branch `tol-params`, based on main `d0e9e52` and merged with main `c83ce3d` (QR stage 1). Not merged.

## Design
- `src/tolerances.rs`: `Tol { abs, rel }` and `Tolerances { pre, zero, margin, radius, floor }`. Principal threshold `T = max(abs, rel x scale)`; the group's other cutoffs are
  `c x T / abs_default` (`Tol::unit`, exactly 1.0 at the default). Default `abs` = today's constant, `rel = 0`. `Tolerances::relative()` = task #129's `TOL_SCALE=1`
  (`abs = 0`, `rel` = the default constant). `Tolerances::parse("zero.abs=0,zero.rel=1e-8")` for examples and Python.
- Where they live: `MpProgram::tol` (serde-skipped). `MpProgram::with_tolerances(t)` copies the program with `t` (keeps `pre`, which acts at construction) and resets the
  unit caches. `new_opts_tol`, `from_problem_data_tol`, `from_json_file_tol` build with `pre`.
- `SolveOptions::tolerances: Option<Tolerances>` (default `None`: the program's own). `solve_mpqp_with` takes the copy only when the tolerances differ from the
  program's, so the default path is the old one. All `SolveOptions` solvers (`solve_mpmilp_*`, `solve_mpmiqp_*`) reach `solve_mpqp_with`, so they carry it. Entry points without
  `SolveOptions` (`solve_mpqp`, mpr, approx, DP, KP) read the program's own tolerances: build the program with them.
- Units: `MpProgram::radius_u()` (radius factor, theta box unit), `margin_u()` (b unit, median nonzero |b|), `tol_theta()` (theta unit of the zero rows, 1 unless `radius.rel` is set),
  `ZeroRows` / `class_unit` (class medians), `Plcp::{tu, tfl}` (radius factor and floor `Tol` for mplcp). At `rel = 0` no unit is computed (the Theta box LPs are not run).
- Call sites (all from #129 except the last): `mplcp_build.rs` (thin radius, facet radii, clip and `pair_bound` offsets, zero rows; facet-pair fires at `FP_FRAC x` the radius threshold),
  `mpqp_utils.rs` (zero rows and rhs cuts, full-dimension cut, `lambda_omega_feasible`), `mplcp.rs` (facet radii, `two_row_empty`, floors, `outside_centre`, `qp_agrees`,
  `qp_verdict_inner`, `tight_residual`), `program.rs` (#101 preprocessing). New: `gen_cr_from_active_set_1d` (one-parameter programs) read `zero` and `radius`; #129 left its
  hard-coded 1e-8 cuts. `mplcp.rs` edits are `p.tu`, `p.tfl.floor_scale(..)` and `program.margin_u()` in place of constants.
- `floor` is the one group whose default is not a pure threshold: `ztol x (abs + m)` for `rel = 0` (today's `1 + m`), `ztol x max(abs, rel x m)` for `rel > 0`.
- Examples: `region_hash`, `alg_time`, `scale_variants` read `RPOPT_TOL` (`examples/support/tol_env.rs`); the library reads no environment variable. Python: `tolerances={"zero": (abs, rel)}`
  on `solve` / `solve_mpqp` and on the program constructors (`pre`); `cargo check` of `python/` passes, no wheel was built or run.
- Not exposed (B6): tableau, Lemke and lexicographic tolerances (`ZTOL`, `PTOL`, `MEASURE_*`, mplp_lex `TOL`); listed in the README and MAP 3e.
- `bench/scale_tol` of the tag is replaced by `bench/tol_params` (sbatch scripts, `compare.py`).

## Gate (Negishi, serial 1-CPU tasks, gate profile; remote `/scratch/negishi/hsuhsing/tolparams/`)
1. Default identity against main `c83ce3d` (`region_hash`: regions, facet rows, hash, sets hash, and the sorted sets files byte for byte; `compare.py`):
   mplcp 161 of 161 (the 157 plus the four 20/30 problems), `walk_scale` 50 of 50 variants (sets and counters), graph 157 of 157, mplp_lex 57 of 57 mpLPs.
   Main's mplcp outputs for the 157 are the qr-stage1 ones (main before stage 1, proved identical to c83ce3d there); the other sides are fresh builds.
2. Parameters through the API (`scale_variants` with `RPOPT_TOL`):
   | cell | setting | result |
   |---|---|---|
   | pop_005, objective x 1e-9 | defaults | loses 10,289 of 10,289 |
   | pop_005, objective x 1e-9 | `zero.abs=0,zero.rel=1e-8` | **loses 16** (16 QP-confirmed), as in `scale_tol.md`; with `margin` and `floor` relative as well, the same 16 |
   | masses3_N6, same problem | defaults | 0 lost |
   | masses3_N6, same problem | `radius.abs=0,radius.rel=1e-8` | **loses 1,226, 1,097 QP-confirmed** (the known loss) |
3. Tests (one test per task): `scale_tol` 7 of 7, `mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows` (2), `weakly_active`, `duplicate_rows` (3): 15 of 15 pass. `scale_tol`: defaults equal the
   old constants and the unit factor is exactly 1.0 for any scale; `max(abs, rel x scale)`; spec parsing; `pre` reaches the preprocessing (row kept or moved), `zero` the `ZeroRows` test,
   `margin` the b unit, `radius` the builder cut through `SolveOptions` and through the program (3 regions kept at the default, 1 with the cut raised by `abs` or `rel`, 1-parameter builder width cut).
   The `floor` group is covered by its `floor_scale` unit test and the gate cell above, not by a test that reaches the private mplcp sites.
4. Timing at the defaults (release `region_hash`, 1-CPU tasks, 5 alternations, both orders shuffled inside a task, node and load recorded in `out/time`):
   masses4_N4 tol/main median 1.005 (0.995 to 1.012; 2 solves each, about 15.4 s), A/A median 0.998 (0.992 to 1.003); pop_021 median 1.000 (0.989 to 1.000; 4 solves each, 0.087 s), A/A 1.000.
   Within noise (node loads 2 to 30).

## Review points
- `radius_u()` and `tol_theta()` differ on purpose: `tol_theta` is the theta unit that the zero rows divide by and is 1 unless `radius.rel` is set (as with `TOL_OFF=radius` in #129).
- With both `abs` and `rel` set the group follows `max`, not the sum; `abs = 0` is needed to reproduce `TOL_SCALE=1` (`Tolerances::relative()`).
- The per-solve copy clones the program (including its caches), so a non-default `SolveOptions::tolerances` costs one clone per solve; the defaults take none.
- `Solution` holds the per-solve copy of the program, so it is not pointer-equal to the caller's.
- Review fixes (`tol-params-fix`): see `docs/review/reviews/tol-params.md`; the shared builder's row test, clip and LP flags now read `radius_u()`.
- `SolveOptions` gained a field: struct literals without `..Default::default()` break (the Python binding was the only one).

## Hand-off
Code: branch `tol-params` (merged main `c83ce3d`), not merged. Docs: README "Tolerances", MAP 3e. Cluster: `/scratch/negishi/hsuhsing/tolparams/{src,bin,man,out}`
(`out/compare.txt`, `out/sv`, `out/time`, `out/tests`).

## Review-fix gate (tol-params-fix, Negishi, serial, gate profile, against main 3c36839)
- Default identity, byte for byte (region_hash facet rows, hash, sets file; walk_scale counters): mplcp 161 of 161 (157 plus the 20/30 set), graph 157 of 157, mplp_lex 57 of 57, walk_scale 50 of 50. `mplp_lex masses8one_N1` died of out-of-memory (1900M, 4:46) on main and on the branch alike, so it is not a regression.
- API cells: pop_005 objective x 1e-9 with `zero.rel=1e-8` loses 16 sets (default 10,289); masses3_N6 `radius.rel=1e-8` loses 1,227 (1,097 QP-confirmed). graph on masses3_N6 now reacts to `radius.rel` (22,147 regions at the default, 22,145 with it; the hash differs), so the group reaches the shared builder.
- Tests: scale_tol (9, with `validate_rejects_nan_and_negative`), mplcp_certificate, mplcp_facet_pair, mplcp_rows, weakly_active, duplicate_rows, and the unit test `dedupe_program_keeps_tolerances`: all 17 pass. No timing run (the default path is unchanged apart from the `margin_u` hoist).

Follow-up (Lean round 31, finding 44): tolerances set on the program were not validated; `new_opts_tol` and `with_tolerances` now panic and `from_json_file_tol` returns InvalidInput on NaN, infinite or negative parts, as `SolveOptions` already did. A negative threshold falls outside the facet-pair theorem, and NaN makes every comparison false (flat sets built, walk branches dropped silently).
