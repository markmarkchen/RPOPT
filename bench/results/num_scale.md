# num-scale results (A2 on against main a1b3648, C9, C10)

Branch `num-scale`; note `docs/review/changes/num-scale.md`; harness `examples/scale_variants.rs` and `bench/scale_gate/` (scale-gate). Negishi, `gate` profile,
serial, one task per solve. A cell is `=` or `-lost/+gained` sets against the unscaled solve with the same build.

## 1. Region sets on the 157 problems, A2 on (`e7f048e`)

155 identical. masses5_N4: -1 ([3,8,42,58], QP equal at the centre, radius 7.3e-7). masses4_N5: -5/+1 (4 `qp_none`, 1 `qp_other`; gained `qp_none`).
A2 off (`3e058c7`): identical on the 7 problems run (masses3_N6, masses4_N3, masses4_N4, masses4_N5, masses5_N4, pop_005, pop_047).
Counters over the 157: 1,398 facets settled by a known toggle, 143,461 sent to the probe, 7,427 candidates not yet claimed, 52 problems affected.

## 2. Variants, main (A2 off)

| problem | allrows_1e6 | obj_1e-3 | obj_1e-6 | obj_1e-9 | obj_1e3 | obj_1e6 | row_0.1_1e-6 | row_0.1_1e6 | row_0.4_1e-6 | row_0.4_1e6 | row_0.7_1e-6 | row_0.7_1e6 | theta_1e-3 | theta_1e3 | xs_1e-3 | xs_1e3 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| diinf_N4 | = | = | = | -39/+3 | = | = | = | = | = | = | = | = | = | = | = | = |
| masses2inf_N2 | = | = | = | -202/+0 | = | = | = | = | = | = | = | = | = | = | = | = |
| masses3_N6 |  | -3/+7 | -25/+6 | -3125/+2268 | -6/+6 | -9/+8 | -1/+3 | -2/+2 | -2/+2 | -3/+1 | = | = | -6758/+0 | -7/+1746 | -7/+7 | -6/+4 |
| masses4_N3 | = | = | -0/+1 | -67/+38 | = | = | = | = | = | = | = | = | -1464/+0 | -0/+733 | = | = |
| masses4_N4 |  | -2/+6 | -16/+8 | -453/+331 | -4/+3 | -8/+3 | -0/+1 | -3/+2 | -0/+1 | -2/+2 | = | = | -8707/+0 | -2/+5122 | -4/+6 | -3/+7 |
| masses4one_N1 | = | = | = | -192/+192 | = | = | = | = | = | = | = | = | -512/+0 | = | = | = |
| pop_005 | -10/+0 | = | -9/+0 | -10289/+0 | = | = | = | = | = | = | = | = | -41/+0 | = | = | = |
| pop_047 | -89/+0 | -1/+0 | -70/+0 | -48144/+0 | = | = | = | = | = | = | = | -1/+0 | -2123/+0 | -0/+75 | = | = |
| rand_t12_x5_m20_s0 | = | = | = | -2/+0 | = | = | = | = | = | = | = | = | -96/+0 | = | = | = |
| rand_t8_x5_m20_s0 | = | = | = | -34/+98 | = | = | = | = | = | = | = | = | -12/+0 | = | = | = |
| sys3x2_N5 | = | = | = | -972/+0 | = | = | = | = | = | = | = | = | -6/+0 | = | = | = |
| sys3x2inf_N3 | -0/+2 | = | = | -471/+2645 | = | -0/+1 | = | = | = | = | = | = | = | = | = | = |

## 3. Variants, A2 on

| problem | allrows_1e6 | obj_1e-3 | obj_1e-6 | obj_1e-9 | obj_1e3 | obj_1e6 | row_0.1_1e-6 | row_0.1_1e6 | row_0.4_1e-6 | row_0.4_1e6 | row_0.7_1e-6 | row_0.7_1e6 | theta_1e-3 | theta_1e3 | xs_1e-3 | xs_1e3 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| diinf_N4 | = | = | = | -39/+3 | = | = | = | = | = | = | = | = | = | = | = | = |
| masses2inf_N2 | = | = | = | -202/+0 | = | = | = | = | = | = | = | = | = | = | = | = |
| masses3_N6 | -22/+6 | -3/+7 | -9/+7 | -2768/+2276 | -6/+6 | -9/+8 | -1/+3 | -2/+2 | -2/+2 | -3/+1 | = | = | -6758/+0 | -7/+1746 | -7/+7 | -6/+4 |
| masses4_N3 | = | = | -0/+1 | -66/+38 | = | = | = | = | = | = | = | = | -1464/+0 | -0/+733 | = | = |
| masses4_N4 |  | -3/+6 | -15/+8 | -446/+331 | -4/+3 | -8/+3 | -0/+1 | -3/+2 | -0/+1 | -2/+2 | = | = | -8707/+0 | -2/+5122 | -4/+6 | -3/+7 |
| masses4one_N1 | = | = | = | -192/+192 | = | = | = | = | = | = | = | = | -512/+0 | = | = | = |
| pop_005 | -10/+0 | = | -9/+0 | -10289/+0 | = | = | = | = | = | = | = | = | -41/+0 | = | = | = |
| pop_047 | -92/+0 | -1/+0 | -70/+0 | -48144/+0 | = | = | -1/+0 | -2/+0 | = | = | = | -1/+0 | -2123/+0 | -0/+75 | = | = |
| rand_t12_x5_m20_s0 | = | = | = | -2/+0 | = | = | = | = | = | = | = | = | -96/+0 | = | = | = |
| rand_t8_x5_m20_s0 | = | = | = | -34/+98 | = | = | = | = | = | = | = | = | -12/+0 | = | = | = |
| sys3x2_N5 | = | = | = | -972/+0 | = | = | = | = | = | = | = | = | -6/+0 | = | = | = |
| sys3x2inf_N3 | -0/+2 | = | = | -471/+2645 | = | -0/+1 | = | = | = | = | = | = | = | = | = | = |

masses4_N4 all-rows x 1e6 did not finish in either run (B3). Differences from section 2: masses3_N6 all-rows finishes (-22/+6; main timed out);
pop_047 row 0.1 x 1e-6 -1, row 0.1 x 1e6 -2, all-rows -92 (main -89); masses3_N6 obj 1e-6 -9/+7 (main -25/+6).

## 4. Cost of A2 (same binary, A2 off / probe only / full)

| problem | off s | probe-only s | on s | probe facets | known toggle | probes with basis | without | probe s | share of on |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses3_N5 | 3.61 | 8.40 | 8.43 | 2,599 | 23 | 2,857 | 4,940 | 4.49 | 53% |
| masses4_N3 | 3.19 | 3.28 | 3.32 | 1,123 | 0 | 834 | 2,535 | 1.58 | 47% |
| pop_008 | 1.47 | 2.10 | 2.12 | 1,300 | 0 | 3,900 | 0 | 0.62 | 29% |
| masses5_N4 | 153.1 | | 346.3 | 34,018 (157-problem run) | 214 | 20,598 | 81,456 | 190.4 | 55% |

Probe-only (candidates dropped) costs the same as full A2: the probe solves are the cost, not the candidate builds. masses4_N3 is 1.04x here
against 7x in an unpaired comparison with the main binary from another node; use the paired figures.

## 5. Trace of the lost region (masses5_N4, `RPOPT_A2_WATCH=3,8,42,58`)

Main: arrival from [3,5,42,58] row 8 (kind 3): refused, undecided; arrival from [3,28,42,58] row 10: built, radius 7.33e-7.
A2 on: arrival from [3,5,42,58]: refused, undecided; provenance facet of [0,3,42,58] row 8 emits the set three times (probe steps), two builds
refused undecided; the budget of 3 builds (`UNDECIDED_TRIES`) is spent and the [3,28,42,58] arrival is dropped.

## 6. Tests

Lib (with `seen_set`), `mplcp_rows`, `mplcp_undecided`, `mplcp_tableau_law`, `mplcp_certificate`, `box_118`, `duplicate_rows`: 35 passed, 0 failed, 2 ignored.
