# Box chain and shared builder: engine bounds taken as exact (task #118)

Branch `box-118` (base `a6bd7ad` plus main `4d42c5d`; gated code `e2f64ce`, diagnostics `box118_diag` feature up to the branch head). Negishi, 1 CPU per task, `gate`
profile for untimed work, `release` for the timings. Change note: `docs/review/changes/box-118.md`. Raw output: `mplcp_box_118_raw/` (`diag_summary.txt`, `brd/`, `aud/`,
`aud3/`, `t/`, `t2/`, `sets/`). Base binaries are 4d42c5d (the box cut code is not on main, so `RPOPT_BOXCUT` does nothing there).

## Answer

The cause is the engine, in two places, and it hits more than the 4 rows.

1. **The chain took an engine point as an exact bound.** When the rank-one simplex fails, the engine LP gives a point and `gaps[j]` stays 0. The engine verifies that its point
   is feasible (`primal_ok`) and not that it is optimal. A tableau rebuilt from a drifted basis passes `primal_ok` and is accepted without iterating again, with a negative
   multiplier: a feasible point that is not the optimum.
2. **The shared builder (`region_bbox_pts`, every solver through `lp_flags`) did the same**, so it is not a valid reference: on `masses15_N2` it drops 38 genuine rows of the
   chain's regions.

An exact LP per row (`box118_diag` with `AUDIT=1`: row p binds when max e_p.x over the other rows exceeds f_p by more than 1e-7 (1 + |f_p|)):

| problem, builder | rows checked | dropped although binding, old | dropped although binding, fixed |
|---|---:|---:|---:|
| `masses15_N2` chain (cut off) | 68,690 / 60,119 | 10 | 0 |
| `masses15_N2` shared builder | 69,048 / 60,439 | 41 | 0 |
| `masses15inf_N1` (mpLP, shared) | 27,856 / 23,906 | 2 | 0 |
| `masses5inf_N2` (mpLP, shared) | 824,228 / 824,112 | 8 | 0 |
| `masses5one_N1` (mpLP, shared) | 817,748 / 817,744 | 8 | 0 |
| `masses6one_N1` (mpLP, shared) | 3,920,820 / 3,920,594 | 24 | 0 |
| `masses10inf_N1` (mpLP, shared) | 18,726 / 17,984 | 0 | 0 |
| `masses5_N3` (shared, `lp_flags` path) | 848,120 / 848,042 | 4 | **4** (same with every switch: not the engine, see Risks) |

`box_rows_diff` (chain against shared builder) saw only the 4 rows of region [17] because the other chain drops coincide with shared-builder drops.

## Confirmation (task array 45998931, `masses15_N2`, cut off, old behaviour: `diag_summary.txt`)

| item | result |
|---|---|
| (a) chain objectives / engine objectives in the chain run | 18,178 chain (0 beaten by another known point), 2,462 engine (**13 beaten by more than 1e-7**: 3e-6, 1.1e-7, 1.2e-6, 9e-5, 2.8e-5, 2.4e-7, 1.7e-5, 3.7e-3, 0.48, 2.2, and 8.0 three times, where `min x` returned the maximum 4 while -4 is attained) |
| (b) lp_core acceptances after a refactor on `primal_ok` alone (4 solves) | 29,498; **621 with a negative multiplier or a nonzero artificial**; minimum multiplier -7.3e6; maximum \|artificial\| 1.6e-17 (so the artificial-basic suspicion is not the cause) |
| (c) `region_bbox_pts` in the shared-builder run | 412 calls, **181 returned None** (44%), 22 with a bound beaten by another point |
| (d) outer bound for engine objectives (`RPOPT_ENGCERT=2`, old lp_core) | 0 genuine rows dropped either way; the 4 rows of [17] come back |
| attribution | engine certificate alone (`RPOPT_ENGCERT=1`, `RPOPT_LPDUAL=0`): 0; lp_core check alone (`ENGCERT=0`, `LPDUAL=1`): 0; both: 0 |

## Gates (new = this branch with both switches on)

| gate | result |
|---|---|
| `box_rows_diff`, 13 problems at 12 to 30 parameters, cut off and default | genuine rows dropped by the chain 0, by the shared builder 0 on 26 of 26 runs (`brd/`) |
| exact LP per row (`aud/`, `aud3/`), `masses15_N2`, `masses10_N2`, `rand_t12`, `t16`, `t20` x2, `t30` x2; cut off and default | 0 genuine rows dropped by either builder on 16 of 16 runs |
| mplcp sorted active sets, 163 problems (157 + 6 at 20/30 parameters), new default against 4d42c5d | identical on 161; `masses3_N7` loses [2,5,7,10,31,73] (no full-dimensional region on the new code), `masses4_N4` loses [2,18,35,61] (radius 2.2e-8, centre inside [2,18,51,61]) and [12,44,53,55] (no full-dimensional region): edge slivers of the kind earlier notes already list |
| attribution of the region changes (`h/attribution.txt`) | the sliver losses come from the lp_core check alone (`ENGCERT=0`, `LPDUAL=1`: same 38,351 and 16,340 regions); the engine certificate alone changes only row counts by +1 (`masses4_N4`, `masses5_N4`); `masses5_N3` changes only with both |
| mplcp rows | `masses15_N2` 69,283 to 69,296 (the dropped genuine rows come back), `masses5_N3` 203,284 to 203,281, `masses5_N4` 1,514,537 to 1,514,534 (touching rows no longer kept through a non-optimal engine point), `masses3_N7` -17, `masses4_N4` -36 (the slivers) |
| mplp_lex sorted active sets, mpLP benchmarks (57 of 58 problems; `masses8one_N1` see below) | identical on 56; `masses7one_N1` 131,012 to 131,057 regions (see below); rows differ on 5 more problems (the dropped genuine rows come back; touching rows change) |
| full suite `ci_build.sh box118 full` | 161 passed, 0 failed, 3 ignored (164 tests; the new slow test `chain_keeps_the_genuine_rows_on_masses15_n2` 25 s) |

## Timing (paired, serial, release, 5 alternations; base = 4d42c5d; A/A = the same binary twice)

Median of the per-task ratio new / base. `mode 3` rows compare the branch with the cut on against main, which has no cut: they show the cut, not the fix.

| problem | solver | new0 / base0 (fix) | A/A | new3 / base (cut + fix) |
|---|---|---:|---:|---:|
| `masses15_N2` | mplcp | 1.001 | 1.002 | 0.847 |
| `masses10_N2` | mplcp | 0.983 | 1.012 | 0.858 |
| `rand_t12_x5_m20_s0` | mplcp | 0.997 | 1.001 | 0.905 |
| `rand_t16_x5_m15_s0` | mplcp | 0.996 | 0.999 | 0.887 |
| `rand_t20_x5_m15_s0` | mplcp | 1.007 | 1.002 | 0.919 |
| `pop_005` | mplcp | 0.993 | 1.000 | |
| `masses4_N3` | mplcp | 1.013 | 1.000 | |
| `masses15inf_N1` | mplp_lex | 0.961 | 1.006 | |
| `randlp_t14_x5_m50_s0` | mplp_lex | 1.014 | 1.000 | |
| `randlp_t16_x4_m30_s0` | mplp_lex | 1.012 | 0.997 | |
| `randlp_t20_x4_m30_s0` | mplp_lex | 1.005 | 0.996 | |
| `pop_005` | graph | **1.028** | 0.998 | |
| `masses4_N3` | graph | **1.019** | 1.000 | |

Where the cost sits (`t2/`, 8 alternations, variants of the new binary): `graph` `pop_005` 1.029 (new), 1.005 (engine certificate off), 1.030 (lp_core check off);
`masses4_N3` 1.021, 0.996, 1.020; mplp_lex `randlp_t14` 1.017, 1.006, 1.016; mplp_lex `masses15inf_N1` 0.960, 0.958, 0.993 (the lp_core check is what makes it faster there);
mplcp `masses4_N3` 1.012, 1.002, 1.005. So the price (1% to 3%) is the multipliers that `region_bbox_pts` now asks the engine for; the lp_core check costs nothing measurable.
