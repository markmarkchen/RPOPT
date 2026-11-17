# Scan elision for saturated rank-1 facets (branch `sat-fast`, base main `8e6f61ce`)

Switch `MPLCP_SATFAST=1` (default off; `mplcp::set_satfast` in process). Measured, **bar missed**: 1.1% to 2.1% faster on the four losers (bar: 5% on at least two), exact on the whole gate. Serial, 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`. Scripts, manifests: `bench/sat_fast/`; raw data: `bench/results/mplcp_sat_fast_raw/`. Design review notes: `docs/review/changes/sat-fast.md`.

## Answer

1. **The ceiling is below the brief's cut-off for an exact change.** Callgrind (profiling build, warm solve, `ss_warm`, line level) on main, with and without `RPOPT_DEP_ROWS=1`. Scan = the row loop of `adjacent` plus `vanish_row_g` (the gradient-norm cache fill included); multiplier part = `rank1_inner` minus `rank1_members_flat` (inclusive, so the pivot measure, the z-column check of row c, the QR dependency and the Seen lookups of the members are in it). Share of the solve:

   | problem | dep-rows | solve (M instr) | scan | multiplier part | scan + multiplier |
   |---|--:|--:|--:|--:|--:|
   | pop_059 | off | 13.38 | 2.2% | 4.5% | 6.6% |
   | pop_059 | on | 9.77 | 2.2% | 5.9% | 8.2% |
   | pop_014 | off | 3.73 | 2.7% | 6.6% | 9.3% |
   | pop_014 | on | 3.54 | 2.5% | 6.7% | 9.2% |
   | pop_009 | off | 14.36 | 2.8% | 6.1% | 8.9% |
   | pop_009 | on | 13.96 | 2.7% | 6.1% | 8.8% |
   | pop_021 | off / on | 717.1 | 1.5% | 5.9% | 7.4% |
   | pop_010 | off | 49.82 | 4.9% | 5.6% | 10.5% |
   | pop_010 | on | 49.20 | 4.8% | 5.6% | 10.4% |
   | pop_045 | off | 11.73 | 1.8% | 2.3% | 4.2% |
   | pop_045 | on | 7.46 | 2.1% | 3.7% | 5.7% |

   These are gross: every facet, including those that need the member loop, and the multiplier part contains work that must stay for exactness (the QR dependency that gives mu, the z-column check of row c, the Seen lookups). The part a change can drop without changing a float is the scan, 1.5% to 2.8% on the four losers (4.9% on pop_010). The multiplier part could only be replaced by a different computation (a small nx x nx solve), whose mu differ in the last bits, so hints, Chebyshev centres and every threshold decision (the bands `MU_ZERO`, `MU_NONZERO`, `REFINED_ZERO`) would move; at most about half of the 6% to 9% would be saved, and the sat-census found that a skip not tied to the tableau checks is not exact on the walk variants (2,610 positive facets with something new on 14 of the 50). That variant was not built.

2. **What was built: elide the scan, keep every decision.** For a facet of an inactive constraint c in a saturated region (|A| = nx) whose row is alone on its hyperplane in the unreduced system (`facet_single`, the flag index-first already relies on), `adjacent` tests only row c with the same code as the scan (`vanish_row_g`), and fills `gam` only for c and the multiplier rows (the only rows `rank1_inner` reads). Everything after the scan (pivot measure, layer-1/QR dependency, z-column check, band tests, ties, members, Seen) runs unchanged on the same floats. If row c does not pass its vanishing test, or `rank1_case2` refuses and the walk would run, the full scan runs first (state identical to main). So the only claim to prove is "no other row vanishes on the facet", which is `facet_single` (builder tolerance 1e-6 on unit rows against the tableau test at `ZTOL`, within `VANISH_GAP_HI`); see `docs/review/changes/sat-fast.md`.

3. **Instructions** (callgrind, warm solve, switch off against on; region counts equal in every run):

   | problem | dep-rows off | dep-rows on |
   |---|--:|--:|
   | pop_059 | -2.88% | -3.88% |
   | pop_014 | -4.55% | -3.90% |
   | pop_009 | -4.31% | -4.51% |
   | pop_021 | -2.88% | -2.88% |
   | pop_010 | -11.02% | -10.78% |
   | pop_045 | -1.81% | -3.57% |

   More than the scan share alone; the extra was not isolated (candidates: the per-region gradient-norm cache fill, which a region whose facets are all elided never runs, and the lines of `adjacent` around the loop).

4. **Gate: exact.** Same binary, `MPLCP_SATFAST=0` against `1` (`region_hash mplcp` with `RPOPT_SETS_OUT`, `walk_scale` for the variants), `RPOPT_DEP_ROWS` 0 and 1, 852 tasks, all completed:

   | set | dep-rows | problems | sorted sets identical | `region_hash` line (region count, hash) identical |
   |---|--:|--:|--:|--:|
   | 157 + masses10_N2, masses15_N2, rand_t20_x5_m15/m20_s0, rand_t30_x5_m15/m20_s0 | off | 163 | 163 | 163 |
   | same | on | 163 | 163 | 163 |
   | 50 walk-scale variants | off | 50 | 50 | not recorded |
   | same | on | 50 | 50 | not recorded |

   No difference, so no QP check was needed. (The switch-off path is main's path: the scan runs in full; the diff is the macro around the loop, the `elide` argument and the deferred-scan call.)

5. **Timing** (release `ss_cpi`, one binary, switch toggled per block; per task blocks of 40 to 300 solves in rotated order, slots off / on / off, 7 rounds, 5 tasks per problem; ratio = on / mean of the two off slots, median over the 5 tasks; A/A = off / off):

   | problem | dep-rows off: time on/off (tasks) | dep-rows on: time on/off | instr on/off (off) | A/A median (range), off |
   |---|--:|--:|--:|--:|
   | pop_059 | 0.989 (0.988 to 1.018) | 0.984 | 0.967 | 1.005 (0.996 to 1.067) |
   | pop_014 | 0.981 | 0.985 | 0.953 | 1.000 (0.997 to 1.004) |
   | pop_009 | 0.982 | 0.980 | 0.952 | 1.002 (1.001 to 1.018) |
   | pop_021 | 0.987 | 0.984 | 0.970 | 1.000 (0.981 to 1.013) |
   | pop_010 | **0.934** | **0.936** | 0.887 | 1.000 (1.000 to 1.001) |
   | pop_045 | 0.992 | 0.989 | 0.980 | 1.002 |
   | rand_t8_x5_m20_s1 | 0.992 | | 0.982 | 1.000 |
   | masses4_N3 | 0.986 | | 0.978 | 1.000 |

   The four losers gain 1.1% to 2.1% (instructions 3% to 5%; the time gain is smaller than the instruction gain, CPI rising a little, cause not isolated). Nothing is slower; the controls gain 0.8% to 1.4%. pop_010 (nx = 1) gains 6.6%. Nodes: loads 33 to 92 (24 of 70 tasks on a020); the A/A medians are 1.000 to 1.005, so the 1% to 2% effects on pop_009, pop_014, pop_021 are above the noise floor of the medians but below the 5% bar.

## Verdict

Bar missed (2.1% best on the four losers, against 5% on two). The change is exact on the gate and never slower, and it is worth 6.6% on pop_010; it is left on the branch behind `MPLCP_SATFAST` (default off) for the coordinator to decide. Reaching 5% on the losers needs the multiplier part replaced, which is not exact in floats (point 1).

## Method

* Builds: `bench/sat_fast/build_prof.sbatch` (profiling `ss_warm`; the base binary was built from main plus the `ss_warm` change that applies `RPOPT_DEP_ROWS`), `build_all.sbatch` (gate `region_hash`, `walk_scale`, release `ss_cpi`); job name `rp_build`, singleton, node-local target, `timeout 20m`.
* Callgrind: `cg.sbatch`, `--toggle-collect=timed_solve`, `callgrind_annotate --auto=yes`; per-line sums by `cglines.py`, shares by `share.py` (line numbers of main: scan loop 3659 to 3700, `vanish_row_g` 3438 to 3480). Totals: `mplcp_sat_fast_raw/cg_{base,sf}_totals.txt`, `share_base.txt`.
* Gate: `gate.sbatch`, manifests `manifest_gate_all.txt` (`mkgate.py`), comparison `gate_cmp.sh` (`mplcp_sat_fast_raw/gate_cmp.txt`).
* Timing: `cpi.sbatch`, `manifest_cpi.txt`, ratios `cpi_ratio.py` over `mplcp_sat_fast_raw/cpi/`.

## Caveats

* The shares are gross and include the facets that are not rank-1 (a few percent of the facets on these problems).
* `ss_cpi` counters are multiplexed (instruction counts read about half); ratios only.
* The 5 tasks of a problem ran on up to 5 nodes with loads of 33 to 92.
* Only one run of the callgrind shares per problem (deterministic).

## Review (Fable, 2026-11-17) and status

Not merged; the code is kept on tag `sat-fast-49d2c517`. The review found the equivalence holds given the assumption (identical floats downstream when `facet_single` is true and no other row passes `vanish_row_g`), but the assumption is not a float theorem: (F1) the builder flag uses 1e-6 absolute on the unit normal and 1e-6 (1 + |f|) on the offset (`utils.rs:143-166`) while the tableau test allows ZTOL max(1, |b|) with ZTOL = 1e-9, so for |f_k| above about 1e3 a second row can vanish in the tableau with the flag true (no rounding needed; fits the theta:1e3 variants) and its neighbours would not be emitted from this facet; (F2) no audit mode, so identical sets do not show the assumption held; (F3) the multiplier rows can be checked exactly in the prelude almost for free. Path to default on, if nx = 1 problems like pop_010 (0.934) ever matter: guard on |f_k| <= 1e2, an audit mode `MPLCP_SATFAST=2` with 0 violations on 163 + 50 and the scaled variants, exact multiplier-row checks in the prelude, a test with the switch on, CI, and the doc-comment placement fix (F4). The gain on the small POP losers is 1% to 2%, below the 5% bar.
