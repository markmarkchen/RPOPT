# mplcp facet-pair certificate: skipping both Chebyshev LPs for flat candidates

Base main `67ee914`, change branch `facet-pair` (note: `docs/review/changes/facet-pair.md`, proof of the bound in its section 1). Negishi, serial, 1-CPU tasks, `gate` profile for sets and counters, `release` for timing. Raw lines: `mplcp_facet_pair_raw/`. Switch: `FACET_PAIR=1` (default off), fraction `FACET_PAIR_FRAC` (default 0.1).

## Answer

1. The certificate decides like the LP rule: region sets and `region_hash` lines (floats at 1e-9) equal on 161 of 161 problems (157 + the 20 and 30 parameter set), and on 50 of 50 row-scaled and theta-scaled walk variants, at the default fraction 0.1.
2. It fires on no built region: fired-and-built 0 and warm radius above 1e-8 on a fired call 0, on `masses4_N5`, `masses5_N4` and over all 161 problems (mode 3, every near-opposite pair, 66,375 firings).
3. Serial time falls 9% to 26% on the four large `masses` problems at 4 to 5 parameters and is unchanged elsewhere (table below).
4. (b), the skip of the cold LP on the warm LP's verdict, is not done: no class agrees 100%.

## Counters (one solve each, check mode 2 or 3, fraction 1 unless noted)

| | masses4_N5 | masses5_N4 |
|:--|--:|--:|
| calls reaching the certificate | 116,252 | 97,098 |
| fired, facet pair (fraction 1) | 21,770 (18.7%) | 34,450 (35.5%) |
| fired, facet pair (fraction 0.1, default) | 11,332 (9.7%) | 21,280 (21.9%) |
| fired, every near-opposite pair (mode 3) | 22,267 | 35,176 |
| of the fired (fraction 1): active-set law / tableau law | 1,291 / 20,479 | 3,132 / 31,318 |
| fired and the LPs built a region | **0** | **0** |
| fired and the warm LP radius above 1e-8 | **0** | **0** |
| fired and the LPs refused / ended undecided | 20,528 / 1,242 | 31,520 / 2,930 |
| calls in mode 1 (retries of certified tableau-law calls add) | 122,534 | 104,687 |

Over the 161 problems: mode 3 fired 66,375, built 0; mode 1 fired 82,251 (fraction 1).
The diagnosis' general pair test fired on built regions (30 and 10); with the support term of the note's section 1 it fires on none.
The diagnosis' count of 21,537 / 34,349 certified refusals is matched (21,770 / 34,450 here, on a run whose retries differ).

## Sets

| comparison | result |
|:--|:--|
| mode 1, fraction 0.1, 161 problems against 67ee914 | 161 identical (sets and hash line) |
| mode 1, fraction 1 | 161 identical |
| mode 3 (check), fraction 1 | 161 identical |
| 50 walk-scale variants (`masses4_N3`, `masses5_N3`, `masses3_N6`, `pop_005`, `rand_t12_x5_m15_s0`; `base`, `budget1`, row 0.1/0.4/0.7 x 1e-6/1e6, theta 1e-3/1e3), fraction 0.1 | 50 identical |
| same, fraction 1 | 47 identical; `masses5_N3` `row:0.1:1e6` lacks [13,27,50] and [18,23,54], `row:0.4:1e6` lacks [13,27,50], `theta:1e3` lacks [3,4,57]; none gained |

The five lost regions are regions the bound proves have radius at most 9.1e-9 under the builder's rows, where the LP read 1.003e-8 and 1.026e-8 (`row` variants), or 1.4e-7 for a ball whose row violation is 2.7e-7 (`theta:1e3`): the LP radius is noise at these scales (`scaled_variants_check.txt`, columns `row_violation` and `box_violation`: the centre is in the box, the ball is not in the rows). The default fraction 0.1 keeps the certificate out of that band.

## (b) cold LP after a warm LP without a radius: share of calls with the same class (check run, base behaviour)

| warm class | masses4_N5 calls, same class | masses5_N4 calls, same class | cold LP builds a region |
|:--|--:|--:|--:|
| optimum below 1e-12 | 5,633, 46.6% | 9,795, 52.0% | 77 / 29 |
| optimum in [1e-12, 1e-9) | 21,751, 90.1% | 24,493, 85.3% | 0 / 1 |
| optimum in [1e-9, 1e-8] | 9,552, 97.6% | 10,310, 97.2% | 13 / 4 |
| proved infeasible | 9,395, 98.4% | 5,869, 93.4% | 0 / 0 |
| undecided | 1,491 | 2,527 | 207 / 144 |

No class is at 100%, and "warm optimum at most 1e-8, cold radius above 1e-8" occurs (13 and 4), so skipping would lose regions. The switch `COLD_SKIP` was removed after review (numbers from 0916cda).

## Paired serial timing, new / old (`solve_s`, one solve each per task, order shuffled, release profile)

Medians over the alternations; ranges in the raw files. Node loads 15 to 85 of 128 cores.

| problem | alternations | default fraction 0.1 | fraction 1 |
|:--|--:|--:|--:|
| masses5_N4 | 3 | 0.737 | 0.606 |
| masses4_N5 | 3 | 0.870 | 0.769 |
| masses5_N3 | 5 | 0.828 | 0.725 |
| masses4_N4 | 5 | 0.913 | 0.841 |
| masses4_N3 | 5 | 0.965 | 0.920 |
| masses3_N7 | 5 | 1.006 | 0.991 |
| pop_017 | 5 | 1.007 | 0.998 |
| pop_021 | 5 | 1.000 | 1.011 |
| rand_t10_x6_m18_s0 | 5 | 0.991 | 1.007 |
| rand_t8_x5_m20_s1 | 5 | 1.000 | 1.015 |
| A/A masses4_N4 (old, old) | 5 | 0.998 (0.997 to 1.000) | |
| A/A pop_021 | 5 | 1.000 (0.989 to 1.011) | |

The ceiling from the diagnosis (22% and 37% of the solve at fraction 1) is met on `masses5_N4` (39%); the default fraction gives about two thirds of it. Single tasks on `pop_021`, `rand_t8_x5_m20_s1` and `rand_t10_x6_m18_s0` swing (0.64 to 1.7) on busy nodes; read the medians.

## Tests

`mplcp_facet_pair` (new), `mplcp_undecided`, `mplcp_certificate`, `mplcp_rows`, `mplcp_tableau_law`, `lp_status`: all passed on the final commit (Negishi, one task each, `gate` profile). No full suite.

## Runs

Sources `git archive` of 67ee914 and of the branch, extracted with `tar -x -m`; build jobs `fp_build` (singleton), `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/facetpair/target` (deleted at the end); outputs in `/scratch/negishi/hsuhsing/facetpair/`. Scripts: `bench/facetpair/`. The 157-problem manifest is the one of `rejectfix/man157.txt`, the 20 and 30 parameter set is `boxcut/hd.txt` (last four lines). Binaries for the sets and counters were built before the fraction default moved to 0.1 and ran it explicitly through `FACET_PAIR_FRAC=0.1`; the final commit's own binaries ran the timings and the tests.

## Rerun on the merged tree (facet-pair-fix, main ed5a1e9 merged, default on at 0.1)

Gate profile, serial 1-CPU tasks, baseline = the same binary with `FACET_PAIR=0`. Sets: 161 of 161 identical (157 problems plus the 20 and 30 parameter set). Row- and theta-scaled walk variants: 49 of 50 identical; `masses5_N3` `theta:1e3` loses [18,37,51] (bound 0, cold LP radius 2.987e-8, row violation 9.572e-7). Check mode (`FACET_PAIR=2`) gives sets identical to mode 0 on all 50. Counter 5 over the 50 variants: 49, all in `masses5_N3` `theta:1e3` (`fix_variants_counters.txt`). Tests `mplcp_facet_pair`, `mplcp_undecided`, `mplcp_certificate`, `mplcp_rows`, `mplcp_tableau_law`, `lp_status`: all pass. No re-timing.

## Fraction 0.85 against 0.1 (fp-frac, main 827fbfd, default moved to 0.85)

Same binary, env `FACET_PAIR_FRAC` 0.85 against 0.1, Negishi serial 1-CPU tasks (`gate` profile for sets, `release` for timing; scripts `bench/facetpair/`, builds `ff_build`, fresh target directory, `tar -m`). Raw times: `mplcp_facet_pair_raw/times_frac085.txt`.

Sets: 161 of 161 problems identical (157 + the 20 and 30 parameter set). 50 walk variants: 49 identical; `masses5_N3` `theta:1e3` loses [3,4,57] (7803 to 7802), none gained. [3,4,57] has certified exact radius 2.21e-9 and the QP at the builder's centre has another active set (`mplcp_thin_check.md` part b, `mplcp_thin_check_raw/masses5_N3.theta_1e3.*`), so it is an unconfirmed sliver. The QP-confirmed slivers [13,27,50] (9.09e-9) and [18,23,54] (8.71e-9), lost at fraction 1, are kept (bounds above 8.5e-9). So no QP-confirmed region is lost; fraction 1 and anything above 0.87 would lose them.

Paired serial timing, 0.85 / 0.1 (`solve_s`, one task per problem and alternation, order shuffled, node loads 85 to 98 of 128):

| problem | alternations | median (range) |
|:--|--:|:--|
| masses5_N4 | 3 | 0.780 (0.771 to 0.969) |
| masses4_N5 | 3 | 0.906 (0.903 to 0.922) |
| masses5_N3 | 5 | 0.870 (0.859 to 0.904) |
| masses4_N4 | 5 | 0.916 (0.914 to 0.935) |
| masses4_N3 | 5 | 0.945 (0.938 to 0.952) |
| masses3_N7 | 5 | 0.983 (0.983 to 0.992) |
| pop_021 | 5 | 1.000 (0.989 to 1.012) |
| rand_t8_x5_m20_s1 | 5 | 0.999 (0.995 to 1.004) |
| A/A masses4_N4 | 5 | 1.000 (0.993 to 1.009) |
| A/A pop_021 | 5 | 1.000 (0.989 to 1.000) |

Tests: see the last line of this section.

Tests on the 0.85 build (Negishi, `gate` profile, one task each): `mplcp_facet_pair`, `mplcp_undecided`, `mplcp_certificate`, `mplcp_rows`, `mplcp_tableau_law`, `lp_status`: all pass. The first scratch-target builds of this run hung (rustc at near-zero CPU on Lustre); the test build used a node-local target directory.
