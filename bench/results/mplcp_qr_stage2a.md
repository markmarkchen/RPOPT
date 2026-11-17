# mplcp redesign, stage 2 step 1: pivot decisions from a QR factorization of the active rows

Branch `qr-stage2a`, gated on main `c83ce3d` with code commit `93dc1b9`; rebased afterwards onto main `d9d8382` (code commit `c7361d8`; the only conflicts were the three `Plcp` literals that gained `tu` and `tfl`, `cargo check` passes for all feature sets). Re-gate after the rebase (head `5a7222c`, switch off, `region_hash` gate profile, 1 CPU, 1900M, a420 excluded): hash and sorted sets identical to main `d9d8382` on 157 of 157 (switch `mplcp::set_qr_decisions`, `MPLCP_QR=1` in the examples, default off). Design and diff map:
`docs/review/changes/qr-stage2a.md`. Plan: `~/.claude/plans/pure-greeting-heron.md`, stage 2. Everything ran on Negishi (gate-profile and fat-LTO release builds in node-local `/tmp`, 1-CPU array tasks);
scripts and manifests are in `bench/qr_stage2a/`, remote work directory `/scratch/negishi/hsuhsing/qr-stage2a/`.

## Verdict

| gate | result |
|---|---|
| 1. switch off, `region_hash` against main | bit-identical on **157 of 157** (hash, sorted sets) |
| 2. switch on, sorted region sets on the 157 | identical on 156; **masses4_N5 gains one set**, `[0, 9, 25, 55, 58]`, the QP at its centre has no solution (`qp_none`: a stray, not a genuine region); 0 sets lost |
| 3. variants (scale_variants 188 of 192 completed, 4 DNF, walk_scale 50) | scale_variants: 180 identical, 7 improved, 2 worse; walk_scale: 47 identical, 2 improved, 1 worse (details below; the worse ones are 4 more genuine sets lost on `pop_047`, where main already loses 70 to 90, and 2 extra sets on `masses5_N3` `theta:1e3`) |
| 4. timing core (18 problems, paired, shuffled, A/A) | on/main median **1.016**, geometric mean 1.016; off/main median 1.002; A/A median 0.999 (nodes at load 80 to 140: A/A ranges 0.81 to 1.13). Large masses 0.97 to 1.01, small problems 2 to 5% slower, pop_002 1.045, pop_033 1.025 |
| 5. counters | data-route fallbacks 0 (main: 224 to 6,443 per problem with `reason5` retries); QR decisions: zero 1.1 M, nonzero 99 k, cheap tableau proofs 27 k, undecided 0, state mismatch 0 on masses4_N5 |
| 6. targeted tests | mplcp lib 18 passed (1 ignored), QR unit tests 6 of 6, mplcp_certificate, mplcp_facet_pair, mplcp_rows, mplcp_tableau_law, mplcp_undecided all pass |

Recommendation: **keep the switch off for now.** At step 1 the QR changes no region set on the 157 (one stray gained) and is 1 to 5% slower; its benefits (laws, rows, facet-pair gap, A2 provenance) arrive with steps 2 to 4.

## Versions measured

| version | commit | what | result |
|---|---|---|---|
| v1 | `6958610` | QR decision through the layer on the first pass of every rank-1 call, Case 1 unchanged | sets 157 of 157 identical, but gate-profile solve sum +13%: `pop_032` 1.83x, `pop_028` 2.04x (the layer's KKT law on 1.87 M calls where main reads the tableau law). Not carried further |
| v2 | `976742e` | rank-1 gate decides inside main's first pass (forced call, QR rho and mu, tableau laws), Case 1 takes the QR decision | sets 156 of 157 (masses4_N5 stray), timing median 1.034, geometric mean 1.048, 11 of 18 outside A/A |
| v3 | `93dc1b9` | no allocation or clock read per decision (scratch residual, multipliers gathered from the row variables, Case 1 reads the class only) | the figures in this file |

## 1 and 2. Region sets (157 problems, `region_hash`, gate profile)

`out_sets/{main,off,on}` on the remote directory, one task per (variant, problem), 1900 MB.

- off against main: hash and sets files identical on 157 of 157.
- on against main: sorted sets identical on 156 of 157. `masses4_N5`: 68,287 regions against 68,286; the extra set `[0, 9, 25, 55, 58]`; the `scale_variants same` run (QP at the centre, `out_sv/on/masses4_N5__same.diff`) gives
  `GAINED [0, 9, 25, 55, 58] qp_none`, lost 0, `lost_qp_genuine` 0, `gained_qp_genuine` 0. The same kind of stray was already in the earlier measurements of this problem (stage-1 results).

## 3. Variants, against main's base solve

`scale_variants` (objective, row, all rows x 1e6, x and theta scaling; 12 problems, 16 variants each, `man_var.txt`): the solve under main and under the switch on are each compared with main's unscaled solve; a variant is
*identical* when both diff files are equal, *improved* when the switch has fewer lost plus gained sets, *worse* when more.

| family | variants | identical | improved | worse | missing |
|---|---|---|---|---|---|
| allrows | 10 | 8 | 1 | 1 | 1 |
| obj | 59 | 56 | 2 | 1 | 1 |
| row | 72 | 72 | 0 | 0 | 0 |
| theta | 24 | 20 | 4 | 0 | 0 |
| xs | 24 | 24 | 0 | 0 | 0 |
| all | 189 | 180 | 7 | 2 | 3 |

Not identical (lost / gained sets against the unscaled solve, genuine = confirmed by the QP at the centre):

| problem, variant | main | switch on |
|---|---|---|
| masses3_N6 obj:1e-9 | lost 2925, gained 2261 (genuine 2866 / 3) | lost 2887, gained 2262 (2829 / 2) |
| masses3_N6 theta:1e3 | lost 7, gained 1759 (2 / 1031) | lost 7, gained 1758 (2 / 1029) |
| masses4_N3 theta:1e3 | lost 0, gained 741 (0 / 368) | lost 0, gained 740 (0 / 367) |
| masses4_N4 obj:1e-6 | lost 18, gained 7 (3 / 0) | lost 11, gained 7 (1 / 0) |
| masses4_N4 theta:1e3 | lost 2, gained 5212 (1 / 2116) | lost 0, gained 5207 (0 / 2112) |
| pop_005 allrows:1e6 | lost 10 (10 / 0) | lost 9 (9 / 0) |
| pop_047 theta:1e3 | lost 0, gained 76 (0 / 50) | lost 0, gained 75 (0 / 49) |
| **pop_047 obj:1e-6** | lost 70 (70 / 0) | lost 74 (74 / 0): 4 genuine sets lost that main keeps, `[6,7,9,12,29,33,39]`, `[6,8,16,22,27,33,39]`, `[6,8,16,27,31,33,39]`, `[6,8,9,16,27,33,39]` |
| **pop_047 allrows:1e6** | lost 90 (90 / 0) | lost 94 (94 / 0): 6 sets lost that main keeps, 2 sets main loses that the switch keeps |

Not completed (4 of 192, counting both main and the switch): `masses3_N6 allrows:1e6` and `masses4_N4 allrows:1e6` are DNF as on main (B3, #129; main needs 3,732 s on the first and did not finish the second); `masses4_N4 obj:1e-9` did not finish in 32 min with the switch on and was cancelled by the coordinator (main needs 2,411 s; the objective-scaling breaks are B1, #129).
The variants where the base solve differs from the scaled solve by thousands of sets (obj:1e-9, theta:1e3) are the known scale failures of main; the switch moves them by a handful of sets in either direction.

`walk_scale` (50 variants of 5 problems, `ws_all.txt`: 10 base, 30 row-scaled, 10 theta or budget1), the sets of the solve under the switch against main's base: 47 identical, 2 improved, 1 worse.

| family | variants | identical | improved | worse |
|---|---|---|---|---|
| base | 5 | 5 | 0 | 0 |
| budget1 | 5 | 5 | 0 | 0 |
| row | 30 | 30 | 0 | 0 |
| theta | 10 | 7 | 2 | 1 |

`masses3_N6 theta:1e3` improved (main differs from base by 1,766 sets, the switch by 1,765), `masses4_N3 theta:1e3` improved (741, 740), `masses5_N3 theta:1e3` worse (2,529, 2,531; two extra sets).

## 4. Timing core (release, fat LTO, serial 1-CPU tasks)

`on` = q2 with `MPLCP_QR=1`, `off` = q2 with the switch off, `main` = c83ce3d, `main2` = a second copy of main for the A/A pair; per task the binaries run in shuffled order on one node, ratio inside the task, median over the problem's tasks.
Problems over 5 s: one task per (problem, alternation, pair) with 2 solves (5 alternations on/main, 3 off/main, 3 A/A; `masses4_N5`, `masses5_N4` and `pop_033` have no off pair); short problems: one task with all four binaries (7 alternations, 5 repeats inside the task for the sub-second ones).
`pop_002` and `pop_033` with 3 and 6 CPUs (4800M, 11000M). The nodes were loaded at 60 to 140 by other jobs, which is why the A/A ranges are wide.

| problem | params | main solve (s) | on/main median | on/main range (n) | off/main median (n) | A/A median | A/A range (n) | on inside A/A range |
|---|---|---|---|---|---|---|---|---|
| di_N25 | 2 | 0.00 | 1.000 | 1.000 to 1.000 (5) | 1.000 (3) | 1.000 | 1.000 to 1.000 (3) | yes |
| sys3x2_N5 | 3 | 0.02 | 1.045 | 1.045 to 1.045 (7) | 1.000 (7) | 1.000 | 1.000 to 1.000 (7) | NO |
| masses2_N8 | 4 | 0.15 | 1.028 | 1.027 to 1.034 (7) | 1.000 (7) | 1.000 | 0.993 to 1.007 (7) | NO |
| rand_t4_x5_m20_s0 | 4 | 0.03 | 1.038 | 1.000 to 1.038 (7) | 1.000 (7) | 1.000 | 0.966 to 1.000 (7) | NO |
| rand_t5_x5_m20_s0 | 5 | 0.10 | 1.040 | 1.040 to 1.051 (7) | 1.010 (7) | 1.000 | 0.990 to 1.010 (7) | NO |
| masses3_N6 | 6 | 10.15 | 1.004 | 1.003 to 1.027 (5) | 1.106 (3) | 0.997 | 0.991 to 1.005 (3) | yes |
| masses3_N7 | 6 | 22.48 | 0.974 | 0.939 to 0.978 (5) | 1.008 (3) | 0.816 | 0.813 to 0.988 (3) | yes |
| pop_002 | 7 | 66.72 | 1.045 | 1.042 to 1.047 (5) | 0.999 (3) | 1.002 | 1.001 to 1.007 (3) | NO |
| pop_005 | 7 | 2.01 | 1.062 | 0.828 to 1.199 (7) | 1.027 (7) | 1.060 | 0.810 to 1.132 (7) | yes |
| masses4_N3 | 8 | 1.53 | 1.003 | 0.998 to 1.007 (5) | 0.999 (3) | 0.989 | 0.981 to 1.024 (3) | yes |
| masses4_N4 | 8 | 15.75 | 0.970 | 0.965 to 1.020 (5) | 1.018 (3) | 0.980 | 0.976 to 1.019 (3) | NO |
| masses4_N5 | 8 | 138.95 | 0.998 | 0.991 to 0.999 (5) | - | 1.000 | 1.000 to 1.003 (3) | NO |
| pop_033 | 8 | 243.65 | 1.025 | 1.000 to 1.032 (5) | - | 1.013 | 1.008 to 1.015 (3) | NO |
| rand_t8_x5_m20_s0 | 8 | 0.51 | 1.019 | 1.017 to 1.020 (5) | 1.006 (3) | 0.996 | 0.983 to 1.004 (3) | NO |
| masses5_N3 | 10 | 7.42 | 1.013 | 0.991 to 1.019 (5) | 1.017 (3) | 0.998 | 0.997 to 1.000 (3) | NO |
| masses5_N4 | 10 | 145.77 | 1.008 | 0.979 to 1.021 (5) | - | 0.985 | 0.983 to 1.017 (3) | yes |
| rand_t12_x5_m20_s0 | 12 | 1.61 | 1.019 | 0.841 to 1.297 (7) | 0.994 (7) | 0.984 | 0.825 to 1.004 (7) | NO |
| rand_t16_x5_m15_s0 | 16 | 0.59 | 1.000 | 0.876 to 1.026 (5) | 1.002 (3) | 0.866 | 0.809 to 0.995 (3) | NO |

Median over the 18 problems: on/main 1.016, off/main 1.002, A/A 0.999; geometric mean on/main 1.016, off/main 1.012, A/A 0.981; on/main outside the A/A range on 12 of 18 (all above 1: the small problems and pop_002, pop_033).

| parameters | problems | on/main median | on/main geometric mean | off/main median | A/A median |
|---|---|---|---|---|---|
| 2 to 3 | 2 | 1.023 | 1.023 | 1.000 | 1.000 |
| 4 to 5 | 3 | 1.039 | 1.035 | 1.000 | 1.000 |
| 6 to 8 | 9 | 1.004 | 1.011 | 1.008 | 0.997 |
| 10 to 16 | 4 | 1.011 | 1.010 | 1.002 | 0.985 |

The cost sits in the small problems (2 to 5%) and in `pop_002` (4.5%, 321 k regions): the instruction counts below put it at 1 to 2.4% on four problems after the last change (the part of the timing above that is node noise cannot be told apart at 1 to 2%).

### Instruction counts (callgrind, release, deterministic)

| problem | main | on (v3) | change | on (v2) change |
|---|---|---|---|---|
| rand_t8_x5_m20_s0 | 3,676.2 M | 3,762.8 M | +2.35% | +4.67% |
| rand_t16_x5_m15_s0 | 4,466.6 M | 4,501.1 M | +0.77% | +1.31% |
| masses2_N8 | 1,166.3 M | 1,190.8 M | +2.10% | +4.18% |
| pop_005 | 16,611.8 M | 16,764.9 M | +0.92% | +1.97% |

Where the v3 instructions go (rand_t8): `QrBasis::residual_into` +61 M, `Tab::pivot_measure` -32 M (no longer formed), `rank1_inner` +24 M (the multiplier gather over the row variables), `malloc`/`free` +20 M (QR child updates: `add_row`, `drop_row`, the clone of the parent's basis),
`add_row` +6 M. The next saving is allocation-free `add_row`/`drop_row` (in-place re-layout of R, scratch for the temporary vectors), worth about 1%.

## 5. Counters (`region_hash` built with `--features radius_split`, gate profile; `MPLCP_L1_REPORT=1`)

Decisions of the QR path against main's data-route calls. In the off run the data route is asked for the gap band only (`L1 decision pivot_zero data`) and every reason-5 refusal of the first rank-1 pass retries through the layer.

| problem | off: data-route calls (reason-5 retries) | on: QR zero | QR nonzero | cheap tableau nonzero | undecided | data-route fallbacks | state mismatch |
|---|---|---|---|---|---|---|---|
| masses4_N5 | 6,443 (6,443) | 1,101,197 | 99,208 | 27,094 | 0 | 0 | 0 |
| masses5_N4 | 3,755 (3,755) | 1,138,692 | 115,461 | 17,897 | 0 | 0 | 0 |
| pop_005 | 224 (224) | 82,209 | 2,342 | 5,839 | 0 | 0 | 0 |
| pop_021 | 0 | 10,807 | 39 | 35 | 0 | 0 | 0 |
| rand_t8_x5_m20_s1 | 0 | 97,356 | 3 | 80 | 0 | 0 | 0 |

(The QR zero count is larger than the rank-1 call count because Case 1 asks first and a zero pivot is then asked again by the rank-1 gate.)

Rank-1 refusals, the facet goes to the walk, by the code `rank1_inner` returns (1 shape, 3 pivot, 4 z column of row c, 7 tie, 10 LP undecided; code 0 is a retry that main's first pass refused with reason 3 or 5 and the layer then also refused):

| problem | off | on |
|---|---|---|
| masses4_N5 | 0:26, 1:2766, 4:59, 10:11,049 | 1:2765, 3:26, 4:59, 7:4, 10:11,234 |
| masses5_N4 | 0:21, 1:1176, 10:13,093 | 1:1180, 3:21, 7:1, 10:12,982 |
| pop_005 | none | none |
| pop_021 | 4:2 | 4:2 |
| rand_t8_x5_m20_s1 | 1:4 | 1:4 |

The 26 and 21 code-0 refusals of main are the same calls as the code-3 refusals of the QR path (a nonzero pivot, no rank-1 facet). Region counts equal main's on all five (masses4_N5 one more).

### The rank-1 member loops under both paths (`radius_split` timers)

The member loop (`rank1_members_flat`) and the code around it read the basis only through the law rows of the positive-multiplier rows (a slice of the tableau, or the KKT rows) and mu: it does not depend on how the zero pivot was decided, so step 1 cannot change its cost, and it does not.
Seconds in the rank-1 call, gate profile, by phase: gate = entry to the multipliers (the decision), pre-member = KKT law, member list, facet laws, member loop = `rank1_members_flat`.

| problem | solve (s) off / on | rank-1 calls | gate off / on | pre-member off / on | member loop off / on | member loop share of the solve | members tested off / on | law rows read |
|---|---|---|---|---|---|---|---|---|
| masses4_N5 | 141.5 / 140.2 | 768,782 / 768,888 | 0.919 / 0.790 | 0.426 / 0.387 | 4.197 / 4.190 | 3.0% | 446,575 / 451,504 | 790,276 |
| masses5_N4 | 147.4 / 145.4 | 743,163 / 743,165 | 0.746 / 0.620 | 0.396 / 0.362 | 5.798 / 5.645 | 3.9% | 250,724 / 252,597 | 491,551 |
| pop_005 | 2.376 / 2.410 | 55,754 / 55,785 | 0.048 / 0.051 | 0.013 / 0.013 | 0.066 / 0.068 | 2.8% | 16,240 / 16,259 | 31,261 |
| pop_021 | 0.133 / 0.128 | 7,843 / 7,843 | 0.0027 / 0.0034 | 0.0022 / 0.0022 | 0.0178 / 0.0167 | 13% | 2,655 / 2,655 | 5,659 |
| rand_t8_x5_m20_s1 | 1.637 / 1.667 | 71,545 / 71,545 | 0.028 / 0.044 | 0.038 / 0.038 | 0.254 / 0.250 | 15.5% | 44,173 / 44,173 | 99,196 |

Findings: (1) the member loop is the cost centre on the small random and pop problems (13% to 15.5% of the solve on `rand_t8_x5_m20_s1` and `pop_021`), not on the masses problems (3% to 4%) or `pop_005` (2.8%); the whole rank-1 call is 4 to 5% on the masses problems and 17% to 20% on those two.
(2) The member loop costs the same under both paths (4.197 against 4.190 s, 5.798 against 5.645 s; the members tested differ by 1% because the QR decisions move 5 to 6 facets). (3) The decision itself (gate column) costs about the same, 0.79 against 0.92 s, because the QR replaces the tableau measure and the data-route retries of the first pass.
(4) For step 2 (laws from the QR) each member loop reads about 1 law row per call (790 k on masses4_N5): a slack law row from the factors is O(n_x w) (n_x = 5, w = 9 on masses4_N5), about 0.1 s over the solve, so the loops are not an obstacle to forming laws from the QR.

## 6. Memory

- `region_hash` `rss_peak_mb` (gate profile), 157 problems: median on/main 1.013 (integer MB of small problems), over 200 MB: masses4_N5 752 against 742, masses5_N4 744 against 742, pop_091 916 against 906, pop_032 1,149 against 1,142, pop_088 340 against 287 (+18%, the largest), pop_047 401 against 380.
- `peak_parent_mb` (live parent tableaux): masses4_N5 230 against 252 MB (different order of the lazy children), masses5_N4 261 against 262.
- `sacct` MaxRSS of the timing tasks (batch, the larger of the two binaries): `pop_002` 1.43 to 1.44 GB with the switch on against 1.41 GB (main against main) and 1.39 to 1.41 GB (off against main); `pop_033` 3.78 GB in every pairing.
- The QR adds about 8 n_x k bytes and a clone per tableau (hundreds of bytes against 5 to 80 KB of tableau).

## 7. Targeted tests (gate profile, serial, 1900M)

`rpopt` lib `mplcp` filter 18 passed, 1 ignored; `mplcp::qr` 6 of 6 (QR against `tableau_for`, `kkt_lambda` and `refined_dependency`; add and drop against scratch with nearly parallel rows; a dependent row is refused; `tableau_qr_follows_principal_pivots`);
`mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows`, `mplcp_tableau_law`, `mplcp_undecided` pass. `cargo check` passes for the default build, `--features lp_census`, `--features radius_split`, `--features mplcp_trace`, `--tests`, `--examples`.

## Jobs and files

Builds (singleton `q2_build`, node-local `/tmp`): main 46053921, q2 v1 46053922, v2 46056495, v3 46058522. v3 arrays: sets 46058523 (off and on; main from 46054014), scale_variants 46058524 (main bases 46054015, main variants 46054016), walk_scale 46058525 (main 46054017), counters 46058526, tests 46058527,
callgrind 46058528, timing 46058529 / 46058530 (pop_002) / 46058531 (pop_033). Outputs: `out_sets/{main,off,on}`, `out_sv/{main,on}`, `out_ws/{main,on}`, `out_cnt/{off,on}`, `out_test`, `out_cg`, `out_time`; the v1 and v2 outputs are in `v1/` and `v2/`.
Remote binaries `bin/{main,q2}/{gate,gate_rs,release,tests}`; analysis scripts `bench/qr_stage2a/an_*.py`. The scratch directory was deleted after the gate; the text outputs (timing, counters, tests, callgrind annotations, scale_variants and walk_scale RESULT and diff files, `region_hash` outputs) are archived in `~/rpopt/qr-stage2a-raw/raw.tgz` on Negishi.
