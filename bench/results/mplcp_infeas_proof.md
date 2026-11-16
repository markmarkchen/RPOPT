# Infeasible rank-1 members: results (Negishi, serial 1-CPU tasks, AMD EPYC 7763, base `2f61a6b`)

Branch `infeas-proof`; change note `docs/review/changes/infeas-proof.md`. Scripts: `bench/infeas_proof/`. Remote: `~/rpopt/infeas/` (sources, `bins/`, manifests, small `out/`); scratch targets deleted.

## 1. Why DAQP "misses" the members (feature `infeas_diag`, one cold solve, gate profile, pause ignored, LP on every member)

Cells of the cross table (members tested by `rank1_members_flat`), DAQP outcome against LP class. us = mean microseconds per member.

| problem | tested | DAQP feasible | DAQP infeasible, certified | DAQP infeasible, not certified | DAQP unknown | certified while paused in the merged build | DAQP us / LP us (certified) |
|---|---:|---:|---:|---:|---:|---:|---:|
| pop_017 | 9,011 | 977 | 7,762 | 200 | 72 | 7,530 | 1.5 / 3.1 |
| pop_021 | 1,911 | 419 | 1,467 | 0 | 25 | 1,234 | 2.0 / 4.7 |
| rand_t8_x5_m20_s1 | 43,374 | 5,431 | 37,682 | 17 | 244 | 7,495 | 2.4 / 4.5 to 5.2 |
| masses4_N4 | 69,154 | 15,502 | 48,940 | 4,545 | 167 | 26,034 | 3.6 / 7.3 to 8.0 |

Every certified member is LP-infeasible. All uncertified infeasible members that the LP also calls infeasible fail the bound term (gap below 0, `gap + res*R` not): 3,383 (`masses4_N4`), 128 (`pop_017`), 15 (`rand_t8`). DAQP is `Unknown` (iteration cap) on 0.2% to 1.3% of members at 100 to 200 us each.

Rows with a cert on a non-LP-infeasible member, 163 problems (`diag46`, mask 46, 4,391,421 tested members): 1-norm certificates 3,624,714, all LP-infeasible; 2-norm adds 5,839 (uncertified LP-infeasible: 62,158 remain); certified yet thin or feasible: **0**.

Ceiling (LP time on tested members against the solve, gate-profile timings): `pop_017` 28 ms of 437 ms, `pop_021` 9 of 189, `rand_t8` 206 of 1433, `masses4_N4` 568 of 15,443. Unpausing saves 8, 1, 5 and 60 ms net of the DAQP calls that would be wasted (1.9%, 0.5%, 0.35%, 0.4%).

## 2. Gate

| check | result |
|---|---|
| region sets, 157 + 6 (20/30) problems, mask 30 against `2f61a6b` | 163 of 163 identical |
| walk-scale variants (row, theta, budget-1), mask 30 | 50 of 50 identical |
| tests (18: `mplcp_*`, `mplp_lex_enum`, `decide::*`, `mplcp::tests`) at mask 30 | all passed |
| paired serial timing, mask 30 against 14 (same binary; mask 14 is `2f61a6b`'s path), 26 losers + 6 non-losers | median 0.9995, geometric mean 0.999 (losers 0.9995 / 0.9996, non-losers 0.996 / 0.997); A/A median 0.9999 (0.994 to 1.007) |

Best problems: `pop_017` 0.990, `masses5_N3` 0.991, `masses4_N4` 0.992, `pop_097` 0.993; worst `rand_t10_x5_m20_s1` 1.015, `rand_t8_x5_m20_s1` 1.007, `rand_t8_x6_m18_s0` 1.007 (A/A 1.007 there).

## 3. Reading

The unpaused filter saves what the ceiling says (0.4% to 1.9% on the four problems) and nothing is resolvable on the 32 at the mean. Bits 4 and 5 stay off. A cheaper proof than DAQP's would help only on the LP share that remains (4% to 14% of these solves), and a certified member already costs half an LP.
