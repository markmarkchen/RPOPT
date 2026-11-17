# Scale-relative tolerances (task #129, branch scale-tol): gate result

Harness: `examples/scale_variants.rs`, job scripts in `bench/scale_tol/` (`sv_task.sbatch`, `build.sbatch`, `hash_task.sbatch`, `time_task.sbatch`).
Negishi, `gate` profile, serial, one task per (problem, variant), set of active sets compared with the unscaled solve; `lg` and `gg` are lost and gained sets
that the QP at the region centre confirms (`qp_equal`). `TOL_SCALE=1` is the relative rule, `0` PPOPT's absolute rule. Builds v1 (63cc48a), v2 (1bb5b38), v3
(median b unit), v4 (`TOL_OFF` groups; same as v3 by default).

**Verdict: the gate did not pass. Default stays `TOL_SCALE=0`; the relative rule is opt-in.**

## Gate 1: scale harness, TOL_SCALE=1 against the unscaled solve (lost/gained)

| cell | main (TOL_SCALE=0, a1b3648) | v1 | v2 | v3 |
|---|---|---|---|---|
| pop_005 obj 1e-9 | -10289/+0 | -10288/+0 | -16/+0 | -16/+0 |
| pop_047 obj 1e-9 | -48144/+0 | -47851/+0 | -135/+0 | -135/+0 |
| sys3x2_N5 obj 1e-9 | -972/+0 | -972/+0 | -4/+0 | -4/+0 |
| masses3_N6 obj 1e-9 | -3125/+2268 | -741/+1 | -731/+1 | -732/+1 |
| masses4_N4 obj 1e-9 | -453/+331 | | -23/+0 | -23/+0 |
| pop_047 obj 1e-6 | -70/+0 | -72/+0 | -72/+0 | -72/+0 |
| pop_005 obj 1e-6 | -9/+0 | -9/+0 | -9/+0 | -9/+0 |
| masses3_N6 theta 1e3 | -7/+1746 | | -0/+1 | -0/+1 |
| masses4_N4 theta 1e3 | -2/+5122 | | -0/+0 | -0/+0 |
| masses3_N6 theta 1e-3 | -6758/+0 | | -0/+38 (33 genuine) | -0/+38 |
| masses4_N4 theta 1e-3 | -8707/+0 | | -1/+21 (18 genuine) | -1/+21 |
| pop_005 allrows 1e6 | -10/+0 | -10/+0 | -10/+0 | -10/+0 |
| pop_047 allrows 1e6 | -89/+0 | -88/+34 | -88/+34 | -88/+4 |
| masses4_N3 allrows 1e6 | = | | = (477 s, normal 15 s) | |
| masses3_N6, masses4_N4 allrows 1e6 | did not finish | | did not finish in 30 min | did not finish in 30 min |
| pop_047 row 0.4 1e6 | = | -1/+180 | -0/+138 | -0/+27 |
| masses4_N4 row 0.1 1e6 | -3/+2 | -17/+11774 | -7/+904 | -8/+904 |
| masses3_N6 row 0.1 1e6 | -2/+2 | -1/+13061 | -1/+69 | -1/+69 |
| pop_005 row 0.4 1e6 | = | -6/+609 | -0/+29 | -0/+16 |

Where the rule helps: objective 1e-9 (B1) and both theta scalings. Where it fails: obj 1e-6 and allrows 1e6 are unchanged from main (tableau and Lemke
tolerances in multiplier units, outside the tolerances changed here: probe_fail rises from 2 to 159 on pop_047 at obj 1e-9, to 146k on masses3_N6);
row 1e6 and row 1e-6 gain sets that the QP does not confirm (`qp_other`, `qp_none`), where `TOL_SCALE=0` is exactly invariant (pop_047 row 0.4 1e6,
masses4_N3 row 0.1 1e6, masses4_N4 row 0.1 1e6, pop_005 row 0.4 1e6 and pop_005 allrows 1e6 all `=` at `TOL_SCALE=0` on v3). A theta 1e-3 variant now gains
genuine thin regions instead of losing thousands: the base scale misses those (absolute radius), the relative rule finds them.

## Gate 2: base scale, TOL_SCALE=1 against TOL_SCALE=0 (161 problems: 157 plus 20/30)

| setting | problems with a difference | worst |
|---|---|---|
| all groups relative (v3) | 59 of 161 | masses4_N5 -62584/+50951, masses3_N6 -1226/+0 (1097 genuine), pop_032 -461/+0 |
| `TOL_OFF=radius` | 10 of 161 | masses4_N5 -62078/+62585, masses3_N7 -1/+18, pop_007 -3/+0 (3 genuine) |
| `TOL_OFF=radius,pre` (8 probe problems) | 1 of 8 | masses4_N3 -3/+0 (2 genuine) |

Bisect on eight problems (masses3_N5, masses4_N3, pop_032, rand_t10_x6_m24_s0, pop_047, pop_091, rand_t6_x6_m24_s0, pop_088), one group at a time back to absolute:
`radius` (theta unit, the longest finite Theta side, in the facet-radius and full-dimension cuts) removes every difference except masses4_N3 (1905/+1942);
`pre` (the #101 preprocessing cutoff, 1e-12 relative) turns masses4_N3 from -2000/+1633 into -367/+0; `zero`, `margin` and `floor` change nothing on these.
The radius rule loses genuine thin regions at base scale (masses3_N6 1097 genuine, pop_047 276, rand_t10_x6_m24 536): a Theta side of 1e2 to 1e3 turns 1e-8 into a
cut above those regions' radius. The #101 rule keeps rows that PPOPT's absolute 1e-6 moves to the parameter side, so it changes the program on the masses4 and
masses5 families (masses4_N4 -13393/+13539 at `TOL_OFF=radius`, almost all gained sets genuine).

Walk-scale set (50 variants, 5 problems), `TOL_OFF=radius` against `TOL_SCALE=0`: the same differences, e.g. masses4_N3 same -1905/+1942, masses5_N3 same -3674/+3890,
pop_005 row 0.4 1e6 -65/+109.

## Reading

No tolerance group is both scale-free and base-identical:
- `radius` (theta unit): scale-free for theta scalings, but not base-identical (59 against 10 differing problems); the unit is a property of the Theta box, not of the region.
- `pre` (#101): relative as chosen, changes the program on masses4/5 (a deliberate difference from PPOPT, not a numerical one).
- `zero`, `margin`, `floor`: no measured effect at base scale; their effect on obj 1e-9 is the part of v2's gain not owed to `radius` or `pre` (not separated).
- Not touched: tableau and Lemke pivot tolerances, lexicographic column units (B6), mplp_lex (B5). They carry the remaining obj and allrows breaks.
The recommendation is to keep the absolute rule and normalise the data instead (power-of-two row, objective and theta scaling before the solve), which makes every
tolerance see unit data.

## Timing, TOL_SCALE=1 over 0 (same release binary v5, 1-CPU tasks, node a420 and a422, one task per problem, alternation and pair, 1 solve each, shuffled)

| problem | alternations | median 1/0 | range | A/A median (0/0b) |
|---|---|---|---|---|
| masses4_N4 | 5 | 0.794 | 0.771 to 0.796 | 1.003 |
| pop_021 | 5 | 1.000 | 1.000 to 1.022 | 1.011 |
| rand_t8_x5_m20_s1 | 5 | 1.006 | 0.999 to 1.010 | 1.009 |
| pop_005 | 5 | 1.008 | 1.002 to 1.013 | 0.963 |
| masses5_N4 | 3 | 0.820 | 0.764 to 0.822 | 1.019 |
| masses4_N5 | 3 | 0.616 | 0.613 to 0.638 | 0.983 |

The speed-ups on the masses problems are not a gain: `TOL_SCALE=1` returns a different region set there (gate 2), so it solves a different problem. Elsewhere the
relative rule costs nothing within the noise (A/A 0.96 to 1.02).

## Tests (v5, gate profile, one binary per task)

`scale_tol`, `mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows`, `weakly_active`, `duplicate_rows`: all pass at the default `TOL_SCALE=0`. No full suite.
Gate 3 (graph sets on the 157) was not run: the gate stopped at gate 2 and the default is unchanged.

## Round 2: `TOL_SCALE=1 TOL_OFF=radius,pre` (relative `zero`, `margin`, `floor`) as the default? No

Binary v4-gate (same as v3 by default; settings are env vars), base sets `g2_t0`, outputs `out/g2_rp`, `g2w_rp_*`, `g1_rp`, `g2c_*`, `g1_fl` on Negishi. `lg`/`gg`: lost/gained sets that the QP at the region centre confirms.

**Gate 1, base scale (161 problems), 8 differ**, all but one with QP-confirmed losses:
masses3_N6 -0/+6 (1 genuine gain), masses3_N7 -1/+18 (1 genuine loss), masses4_N3 -3/+0 (2 lg), masses4_N4 -14/+9 (12 lg), masses4_N5 -43/+90 (37 lg, 2 gg),
masses5_N3 -2/+0 (2 lg), masses5_N4 -50/+17 (39 lg), pop_007 -3/+0 (3 lg). The other 153 are identical. Walk-scale set (50 variants): the same, plus
variants that lose many QP-confirmed sets (masses3_N6 row 0.1 1e6 -317/+280 with 303 lg; theta 1e3: masses3_N6 -574/+93, masses5_N3 -547/+242, pop_005 -154).

**Bisect of the 8 (one group relative at a time, `radius`, `pre` absolute), `g2c_*`:**
| group relative | result |
|---|---|
| `zero` | every loss above (masses4_N5 -44/+14, masses5_N4 -50/+10, masses4_N4 -14/+2, masses4_N3 -3, pop_007 -3, masses5_N3 -2, masses3_N7 -1) |
| `margin` | no loss; gains 5 to 76 sets per problem (masses4_N5 +76, masses3_N7 +18) that the QP does not confirm |
| `floor` | no difference |

**Gate 2, scale harness (`g1_rp`, 8 problems, base compared at the same setting):**
- obj 1e-9: pop_005 -16, pop_047 -135, sys3x2_N5 -4 (the fix holds; before, -10289, -48144, -972);
- the obj 1e-9 fix comes from `zero` alone: with only `floor` relative (`g1_fl`, `TOL_OFF=radius,pre,zero,margin`) the losses are the absolute rule's (-10289, -48144, -972), so `floor` does nothing;
- obj 1e-6 unchanged (pop_005 -9, pop_047 -69);
- single-row 1e6 is **not** invariant: pop_005 row 0.4 1e6 -65/+109 (65 lg), pop_047 row 0.4 1e6 -264/+63 (264 lg), masses4_N3 row 0.1 1e6 -61/+71 (61 lg), sys3x2_N5 row 0.1 1e6 -5/+2; row 1e-6 loses sets too (pop_047 row 0.4 -139, masses4_N4 row 0.4 -551). The absolute rule is invariant on pop_005, pop_047 and masses4_N3 row 1e6;
- theta 1e-3 loses most sets (masses4_N4 -8703, masses3_N6 -6763: the `radius` group is off).

**Verdict: no.** The one group that fixes obj 1e-9 (`zero`) loses QP-confirmed regions at base scale (the 8 problems above), and `margin` adds unconfirmed sets; `floor` is inert. With `zero` relative the row 1e6 invariance of the absolute rule is also lost. Default stays `TOL_SCALE=0`; no code change, no graph sets, timing or test runs (they gate a default that was not changed). The QP check is the one built into `scale_variants` (centre QP, `lg`); `thin_exact.py` and `thin_check` were not run, since the losses are QP-confirmed at the region centre already.
