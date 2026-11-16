# Scaling-invariance gate (mplcp and mplp_lex), main a1b3648

Harness: `examples/scale_variants.rs`, job scripts and manifests in `bench/scale_gate/` (`ns_build.sh` builds, `ns_task.sh` runs one
solve per 1-CPU array task, `summ.py` and `verd.py` aggregate). Negishi, `gate` profile, serial, one task per (problem, variant);
the base solve of each problem is computed once and every variant is compared against it as a set of active sets.

Each variant leaves the partition unchanged: `obj:s` (Q, c, H and theta-only terms times s), `row:f:s` (one row A_i, b_i, F_i times s, at
fraction f of the rows), `allrows:s` (every A, b, F row), `xs:s` (x = s x'), `theta:s` (theta' = s theta; F, H, A_t, c_t, Q_t rescaled).
A cell is `=` (identical) or `-lost/+gained`. For each lost or gained set, `LOST`/`GAINED` lines in the `.diff` files give the QP verdict
at the region centre (taken in base theta units): `qp_equal` (the QP's active set equals the set: a genuine region), `qp_other`,
`qp_none`. Problems: mplcp on masses3_N6, masses4_N3, masses4_N4, pop_005, pop_047, rand_t8_x5_m20_s0, rand_t12_x5_m20_s0, sys3x2_N5;
mplp_lex (routed from `Mplcp`) on diinf_N4 (2 parameters), sys3x2inf_N3 (3), masses2inf_N2 (4), masses4one_N1 (8). Degeneracy of the
four mpLPs was not measured. Two all-rows-1e6 cells (masses3_N6, masses4_N4) did not finish: over 40 min, then cancelled after about 30 min of a 3 h rerun (a normal solve takes about 15 s); attributed to B3 (large b). The #129 fix reruns them.

| problem | allrows_1e6 | obj_1e-3 | obj_1e-6 | obj_1e-9 | obj_1e3 | obj_1e6 | row_0.1_1e-6 | row_0.1_1e6 | row_0.4_1e-6 | row_0.4_1e6 | row_0.7_1e-6 | row_0.7_1e6 | theta_1e-3 | theta_1e3 | xs_1e-3 | xs_1e3 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| diinf_N4 | = | = | = | -39/+3 | = | = | = | = | = | = | = | = | = | = | = | = |
| masses2inf_N2 | = | = | = | -202/+0 | = | = | = | = | = | = | = | = | = | = | = | = |
| masses3_N6 | did not finish | -3/+7 | -25/+6 | -3125/+2268 | -6/+6 | -9/+8 | -1/+3 | -2/+2 | -2/+2 | -3/+1 | = | = | -6758/+0 | -7/+1746 | -7/+7 | -6/+4 |
| masses4_N3 | = | = | -0/+1 | -67/+38 | = | = | = | = | = | = | = | = | -1464/+0 | -0/+733 | = | = |
| masses4_N4 | did not finish | -2/+6 | -16/+8 | -453/+331 | -4/+3 | -8/+3 | -0/+1 | -3/+2 | -0/+1 | -2/+2 | = | = | -8707/+0 | -2/+5122 | -4/+6 | -3/+7 |
| masses4one_N1 | = | = | = | -192/+192 | = | = | = | = | = | = | = | = | -512/+0 | = | = | = |
| pop_005 | -10/+0 | = | -9/+0 | -10289/+0 | = | = | = | = | = | = | = | = | -41/+0 | = | = | = |
| pop_047 | -89/+0 | -1/+0 | -70/+0 | -48144/+0 | = | = | = | = | = | = | = | -1/+0 | -2123/+0 | -0/+75 | = | = |
| rand_t12_x5_m20_s0 | = | = | = | -2/+0 | = | = | = | = | = | = | = | = | -96/+0 | = | = | = |
| rand_t8_x5_m20_s0 | = | = | = | -34/+98 | = | = | = | = | = | = | = | = | -12/+0 | = | = | = |
| sys3x2_N5 | = | = | = | -972/+0 | = | = | = | = | = | = | = | = | -6/+0 | = | = | = |
| sys3x2inf_N3 | -0/+2 | = | = | -471/+2645 | = | -0/+1 | = | = | = | = | = | = | = | = | = | = |

## Reading (attribution to the numerics audit, inferred from the pattern, not yet confirmed by a counter)

- **obj 1e-9** breaks every problem: pop_005 loses all 10,289 regions, pop_047 48,144, masses3_N6 loses 3,125 and gains 2,268. The lost
  sets are mostly `qp_equal` (genuine); the gains mostly `qp_other`. B1 (absolute 1e-8 zero-row and rhs cuts in multiplier units). The four
  mpLPs also break (diinf_N4, masses2inf_N2, masses4one_N1, sys3x2inf_N3): B5 (absolute 1e-9 and 1e-8 in `mplp_lex`).
- **obj 1e-6 and 1e-3** lose sets on pop_005 (9), pop_047 (70, 1), masses3_N6 (25, 3) and masses4_N4 (16): B1 and B2 at a smaller scale.
- **allrows 1e6** (large b) loses 10 sets on pop_005 and 89 on pop_047, all `qp_equal`: B3 (absolute margin and rhs cuts with large |b|).
- **theta 1e-3** loses most of the partition on the masses problems and pop_047 (masses4_N4 8,707, masses3_N6 6,758, masses4_N3 1,464,
  pop_047 2,123); **theta 1e3** gains sets (masses4_N4 +5,122, masses3_N6 +1,746, masses4_N3 +733) of which most are `qp_equal`: the base
  scale misses genuine thin regions. This is not in the audit list: absolute radius and width thresholds on the parameter side (Chebyshev
  radius 1e-9, full-dimension 1e-8). Inferred from the direction of the change only.
- **row** and **xs** variants differ only on masses3_N6 and masses4_N4 by 0 to 8 sets, mostly slivers (`qp_none`): the known walk
  non-invariance (`mplcp_walk_scale.md`).
- Invariant everywhere: obj 1e-3 to 1e6 on pop_005, rand_t8, rand_t12, sys3x2_N5, masses4_N3 (1e-6: +1), diinf, masses2inf, masses4one;
  all row and xs variants on the other six problems.
