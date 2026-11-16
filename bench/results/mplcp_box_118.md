# Box chain and shared builder: engine bounds taken as exact (task #118)

Branch `box-118` (base `a6bd7ad` plus main `4d42c5d`). Final code `3818090` (gated); earlier gates on `e2f64ce` (lp_core check in mode 2) are kept where they explain the decision.
Negishi, 1 CPU per task, `gate` profile for untimed work, `release` for timings. Change note: `docs/review/changes/box-118.md`. Raw output: `mplcp_box_118_raw/`
(`diag_summary.txt`, `brd/`, `aud*/`, `t*/`, `sets/`, `x/`, `h/`). Base binaries are 4d42c5d (the box cut is not on main, so `RPOPT_BOXCUT` does nothing there).

## Answer

The reviewer's diagnosis is confirmed, with two additions: the shared builder has the same defect, and the lp_core exit check that the diagnosis suggests is not a safe default.

1. **The chain took an engine point as an exact bound.** When the rank-one simplex fails, the engine LP gives a point and `gaps[j]` stays 0. The engine verifies that its point is
   feasible (`primal_ok`) and not that it is optimal. A tableau rebuilt from a drifted basis passes `primal_ok` and is accepted without iterating again, with a negative multiplier.
2. **The shared builder (`region_bbox_pts`, every solver through `lp_flags`) did the same**, so it was not a valid reference: on `masses15_N2` it drops 38 genuine rows of the
   chain's regions, and mpLPs lose rows too.
3. **Fix that stays on:** the engine bound is certified from the engine's multipliers (`boxlp::engine_bound`, `RPOPT_ENGCERT=1`). **The lp_core exit check is a switch that stays off**
   (`RPOPT_LPDUAL=0`): it also removes the defect, but it changes region sets (`mplp_lex` loses a genuine region of `masses7one_N1`, mplcp loses 1 to 2 edge slivers).

Exact LP per row (`box118_diag` with `AUDIT=1`: row p binds when max e_p.x over the other rows exceeds f_p by more than 1e-7 (1 + |f_p|)); old = 4d42c5d behaviour, fixed = final defaults:

| problem, builder | rows checked (old / fixed) | dropped although binding, old | fixed |
|---|---:|---:|---:|
| `masses15_N2` chain (cut off) | 68,690 / 68,690 | 10 | 0 |
| `masses15_N2` shared builder | 69,048 / 69,048 | 41 | 0 |
| `masses15inf_N1` (mpLP, shared) | 27,856 / 27,856 | 2 | 0 |
| `masses5inf_N2` (mpLP, shared) | 824,228 / 824,228 | 8 | 0 |
| `masses5one_N1` (mpLP, shared) | 817,748 / 817,748 | 8 | 0 |
| `masses6one_N1` (mpLP, shared) | 3,920,820 / 3,920,820 | 24 | 0 |
| `masses10inf_N1` (mpLP, shared) | 18,726 / 18,726 | 0 | 0 |
| `masses5_N3` (shared, `lp_flags` path) | 848,120 / 848,120 | 4 | **4** (with every switch: not the engine) |

`box_rows_diff` (chain against shared builder) saw only the 4 rows of region [17] because the other chain drops coincide with shared-builder drops.

## Confirmation (array 45998931, `masses15_N2`, cut off, old behaviour: `diag_summary.txt`)

| item | result |
|---|---|
| (a) objectives of the chain run | 18,178 solved by the chain (0 beaten by another known point), 2,462 by the engine (**13 beaten by more than 1e-7**: 1.1e-7 to 3.7e-3 for ten, 0.48, 2.2, and 8.0 three times, where `min x` returned the maximum 4 while -4 is attained) |
| (b) lp_core acceptances after a refactor on `primal_ok` alone (4 solves) | 29,498; **621 with a negative multiplier or a nonzero artificial**; minimum multiplier -7.3e6; maximum \|artificial\| 1.6e-17 (the artificial-basic suspicion is not the cause) |
| (c) `region_bbox_pts` in the shared-builder run | 412 calls, **181 returned None** (44%), 22 with a bound beaten by another point |
| (d) outer bound for engine objectives (`ENGCERT=2`, old lp_core) | 0 genuine rows dropped either way; the 4 rows of [17] come back |
| attribution | engine certificate alone: 0; lp_core check alone: 0; both: 0 |

## Why the lp_core check is off (`mplcp_box_118_raw/h/`, `gp/`, `x/`)

| change | effect |
|---|---|
| check on (mode 2 at every exit, or mode 1 on rebuilt tableaux only) | `mplp_lex` `masses7one_N1`: 131,012 to 131,057 (mode 2) or 131,055 (mode 1) regions, 46 sets added (`masses8one_N1`: 523,189 to 524,205), `[16,19,21,22,24,26,29,31,32,34,37,38,41,43,44,45]` lost, and a sampled gap (sample 13660 of 20000 lies in no region, nearest region violated by 0.24); the old exit has 0 gaps |
| | mplcp `masses3_N7` -1 region, `masses4_N4` -2: radius at most 2.2e-8 or no full-dimensional region; from the check alone (`ENGCERT=0`, `LPDUAL=1`) |
| certificate only (final defaults) | sorted sets identical to 4d42c5d on 163 of 163 mplcp problems and 58 of 58 mpLPs, `masses7one_N1` 0 gaps in 20,000 samples |

## Final gates (defaults: certificate on, check off; against 4d42c5d)

| gate | result |
|---|---|
| `box_rows_diff`, 13 problems at 12 to 30 parameters, cut off and default | genuine rows dropped by the chain 0, by the shared builder 0 on 26 of 26 runs (`brd2/`) |
| exact LP per row, 8 mpQPs (cut off and default) and 5 mpLPs | 0 genuine drops by either builder on 21 of 21 runs |
| mplcp sorted sets, 163 problems (157 + 6 at 20/30 parameters) | **identical on 163 of 163** |
| mplcp rows | `masses15_N2` 69,283 to 69,296 (+13, the dropped rows) and `masses4_N4` +1; `masses5_N3` -3, `masses5_N4` -3 are the box cut (default from 10 parameters), as in `mplcp_box_cut.md`; the other 159 have identical hashes at 1e-6 |
| mplp_lex sorted sets, mpLP benchmarks (58) | **identical on 58 of 58** (`masses8one_N1`: 523,189 regions, +266 rows, 12 GB task); rows: `masses10inf_N1` +5, `masses15inf_N1` +1, `masses5inf_N2` +4, `masses5one_N1` +4, `masses6one_N1` +12, `masses7one_N1` +109 (the rows the old shared builder dropped); 0 gaps in 20,000 samples on `masses7one_N1` |
| full suite `ci_build.sh box118f full` | 161 passed, 0 failed, 3 ignored (164 tests, slow tier included; tag box118f) |

## Timing (paired, serial, release, 5 alternations; base = 4d42c5d; A/A = the same binary twice)

Median of the per-task ratio final / base (cut 0 for mplcp, so the cut is not in it).

| problem | solver | final / base | A/A |
|---|---|---:|---:|
| `masses10_N2` | mplcp | 0.980 | 0.996 |
| `masses15_N2` | mplcp | 1.011 | 1.000 |
| `rand_t12_x5_m20_s0` | mplcp | 1.000 | 1.001 |
| `rand_t16_x5_m15_s0` | mplcp | 0.998 | 1.000 |
| `rand_t20_x5_m15_s0` | mplcp | 1.014 | 1.006 |
| `pop_005` | mplcp | 1.016 | 0.998 |
| `masses4_N3` | mplcp | 1.013 | 1.001 |
| `masses15inf_N1` | mplp_lex | 1.001 | 0.988 |
| `randlp_t14_x5_m50_s0` | mplp_lex | 1.018 | 1.000 |
| `randlp_t16_x4_m30_s0` | mplp_lex | 1.018 | 1.010 |
| `randlp_t20_x4_m30_s0` | mplp_lex | 1.019 | 1.006 |
| `pop_005` | graph | **1.028** | 1.002 |
| `masses4_N3` | graph | **1.022** | 1.001 |

(`t_fin2/`, 88 of 90 tasks finished when this was written; the median of `masses15_N2` has a 0.80 outlier among 5.) A first run of the same design overlapped the 178-task
hash array and was too noisy to use (A/A on `pop_005` graph 0.956, range 0.82 to 1.11: `t_fin/`). Earlier, with the lp_core check on (mode 2, binary `e2f64ce`), the same pairs gave
`graph` 1.028 and 1.019, and switching the certificate off brought them to 1.005 and 0.996 while switching the check off did not (`t2/`): the price is the multipliers that
`region_bbox_pts` asks the engine for, 1% to 3% on the solvers that use it heavily.
