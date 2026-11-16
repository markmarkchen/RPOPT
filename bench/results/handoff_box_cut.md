# Hand-off: box-cut (leave out the box-chain objectives the screening does not need)

Branch `box-cut` on `c71865f` (the gated timers); not merged. Review the change note `docs/review/changes/box-cut.md`, results `bench/results/mplcp_box_cut.md`, tests `tests/box_cut.rs`.

## What the branch holds

- Part 1 (measurement, feature `radius_split`): `src/boxdiag.rs`, hooks in `lp_path`, `examples/build_profile.rs` prints the `bd` counters. Which objectives decide a rejection, which rows depend on a box point,
  child box against parent box.
- Part 2: `boxlp::plan` and `box_chain_cut`, switch `boxlp::set_box_cut(mode)` (`RPOPT_BOXCUT` in `region_hash`, `alg_time`, `build_profile`, `box_cut_rows_diff`). Default: mode 3 from `BOX_CUT_MIN_NT` = 10 parameters, off below. Mode 3 is the measured one.
- Not taken: reuse of a parent bound as a bound (not valid for the child), early stop, a cheaper warm start, a cost-benefit plan (measured, removed).

## Results in one table (serial, Negishi, 1 CPU per task)

| gate | result |
|---|---|
| sets, 157 problems, mode 3 against `c71865f` | identical on 157 of 157; rows differ on 13 problems by -22 to +4 rows (grazing rows, none cuts the region by more than 1e-9 on the 7 checked) |
| timing mode 3 / `c71865f`, 14 problems, 10 tasks each, A/A 1.001 | median 0.975; six losers 0.97 to 1.01 (median 0.98); `rand_t12_x5_m20_s0` 0.90, `rand_t16_x5_m15_s0` 0.89; `pop_005` 1.03 |
| tests (`ci_build.sh boxcut1` on 854b7b7, `boxcut2` on 04c4539 with the default) | 159 passed, 0 failed, 3 ignored (162 tests, slow tier included, tag boxcut1, tree 854b7b7; the lp_census feature build check passed) |

## Open for the reviewer

- The gain on the six losers is 0% to 3%, not the 10% to 19% of the brief: the oracle needs the points the objectives compute, and a left-out objective costs about 2 LPs per region (rows that were tight at its point).
- Default: on from 10 parameters (coordinator's decision): ten problems at 10 to 30 parameters, D/A median 0.907, range 0.76 to 0.99. Sets identical to c71865f on 163 of 163.
- **c71865f defect on `masses15_N2`**: the uncut chain drops 4 genuine rows (regions too large by up to 30 beyond a row); the cut run does not. Cause not found (change note section 7).
- `pop_005` (7 parameters) 1.03 and `masses3_N4` 1.01 are slower with the cut: many LP rows per region already.
- Rows: the cut can drop a row that only grazes the region (and, on 2 of the 7 problems checked, keep one row the uncut run dropped). The sets are not affected.
- Serial only; the parallel solver passes no parent box.

Remote: `~/rpopt/boxcut/` (scripts `bc_build.sbatch`, `p3_task.sbatch`, `t1_task.sbatch`, `g1_task.sbatch`, `rd_task.sbatch`, outputs `out/{p1,p2,p3,t1,t2,g1,g2,rd}`, binaries `bins/`). The Negishi target directory `/scratch/negishi/hsuhsing/boxcut` is deleted at the end of the task.
