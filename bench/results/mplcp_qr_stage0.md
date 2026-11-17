# mplcp redesign, stage 0: QR basis of the active rows against the Gram tableau

Branch `qr-spike` (base main e29e758). Spike module `src/algorithms/mplcp_qr.rs`, feature `qr_shadow`, example `examples/qr_shadow.rs`. Nothing here changes a solver decision; this branch is a measurement, only this file is to be merged.

## Verdict: GO (criteria 1, 2, 3 all met on the measured set, with the caveats below)

| criterion | result |
|---|---|
| 1. every changed decision agrees with the data route | met: 33,512 of 1,799,933 vanishing-row decisions differ between the tableau-only class and the QR class; in all 33,512 the QR agrees with the data route and the tableau never does; QR disagrees with the data route on 0 decisions |
| 2. estimated cost at most 1.2x | met in total: QR path 3.70 s against 9.93 s tableau (0.37); 0.33 when the tableau is charged for the data-route call that layer 1 makes on every structural-zero decision. Per problem 0.16 to 0.63, except sys3x2_N5 (1.12 to 1.26, 0.00 s in absolute terms) and rand_t12 / rand_t8 / sys3x2 in the uncharged table (1.2 to 1.55, tens of ms) |
| 3. memory not up | met: 0.4 % to 8 % of the tableau per region (mean 131 to 824 bytes against 4.8 to 84 KB); against the 512 MiB parent budget see the memory section |

Caveats (they bound what "GO" means):
- **The "tableau" class is the tableau-only reading** (scale-free measure at most 1e-9 zero, above 1e-6 nonzero, else undecided). Main's layer 1 already sends the undecided band and every structural zero to the data route, so most of the 33,512 changes are decisions layer 1 corrects today. 820 are tableau "nonzero" calls on structural zeros (measure above 1e-6 yet rho at most 1e-19); layer 1's floor and error test catches these, the raw tableau would not.
- **QR and the data route share the quantity rho** (the same squared residual norm), so agreement is expected; what is new is that the QR reads it at about 1e-30 to 1e-38 for structural zeros (eps squared) at every conditioning, where the tableau reads up to 1e-4 (cond 1e6).
- **Multipliers keep their kappa^2 sensitivity**: sign class differs from the data route on 20 of 1.6M entries at cond 1e2, 951 of 1.6M at 1e3, 5,297 of 374k at 1e4, 1,862 of 31k at 1e5 (tableau: 74,713; 157,726; 54,515; 4,144). Fewer, not none; the data route itself is the reference there and is also kappa^2 limited, so some of these may be the reference's error. Rank-1 sign decisions keep their data-route thresholds, as the plan says.
- **Not instrumented**: the rank-1 member tests inside `rank1_inner` / `rank1_members_flat` (mu, residuals and columns are reported per decision only), lexicographic columns, the walk, `adjacent`'s blocked test beyond the slack column, and the facet-pair gap (not measurable in shadow mode). A member test that reads tableau entries in O(1) today needs a column or residual in the QR path (see the per-operation table: a slack column costs 0.2 to 1.5 us against 0.02 to 0.16 us for the tableau read), so the cost criterion is proven for the decisions, candidate laws and region setup, and open for the member loops. These are the cost centre on pop and rand, so stage 2 must measure them first.
- Reference for accuracy: the KKT system of the active rows (rows scaled, one LU, three refinement steps), in double precision, not double-double; its own error is about kappa eps in the primal part and kappa^2 eps in the multipliers.
- Equality rows are skipped in the spike (as the data route does); none of the 11 problems has them. Candidate bases that the QR refuses as dependent (DEP_TOL 1e-12 of the row norm): 411 of 412 candidates at cond above 1e13, where the tableau law is garbage (error 1.6).
- Outliers: one cond 1e7 candidate has QR law error 2.5e-4 (tableau max 7.3e-2 in the same decade).
- Timers are `Instant` reads inside the solver (gate profile, shadow overhead excluded from the columns used); the microbenchmark is release. In-solver numbers are ratios within one run, not absolute speeds.

## Checks
- Unit tests (`mplcp::qr::tests`, 5): 4 passed on Negishi (QR against `tableau_for` entries, laws, columns, mu; against `refined_dependency` and `kkt_lambda`; add/drop against scratch with nearly parallel rows (1e-3 and 1e-5); dependent row refused; ill-conditioned set). The fifth (`structural_zero_reads_eps_squared`) failed on a wrong expectation (the program's preprocessing normalizes the rows, so mu is not 0.7 and -1.3); it compares with the data route now (commit 44a48e1) and compiles (`cargo check --tests`), but was not rerun on the cluster.
- Orthogonality: max |Q'Q - I| 6.7e-16 over every region basis (k up to 9 Gram-Schmidt adds with reorthogonalization) and 6.7e-16 for drop/add chains in the unit test; reconstruction |B' - QR| at most 5.2e-16.
- Bit identity of the default build: `region_hash` (gate profile, default features) of the branch and of main e29e758 on sys3x2_N5 (973 regions, hash 92af88afbb387a45), rand_t12_x5_m20_s0 (6143, 9041085fb19394b4) and masses3_N6 (22152, ff0e5e790976a243): identical on all three.
- Problems: masses4_N5, masses5_N4, masses3_N7, pop_002, pop_005, rand_t12_x5_m20_s0, sys3x2_N5, and the lead's additions masses4_N4, masses5_N3, pop_021, rand_t8_x5_m20_s1. The near-singular masses4_N4 and masses5_N3 show the accuracy gain most; the QR/tableau cost ratio of pop_021 and rand_t8 (clean conditioning, many rank-1 facets) is 0.44 to 0.88 (charged 0.44, 0.57).
- Cluster: build 46033584 (cancelled in the release fat-LTO step), 46034707 (release, node-excluded a420), tests 46034709, hash 46034710 to 46034717, shadow 46034711 to 46034726, microbench 46035850; work dir `/scratch/negishi/hsuhsing/qr-spike/`; the sampled active sets are the `QRSAMPLE` lines of `out/<problem>.shadow.out`.

## Method
- B = A L^-T (Cholesky Q = L L'); thin QR of B_A' updated by Gram-Schmidt (add, one reorthogonalization) and Givens (drop). Pivot rho_c = |r_c|^2 / |b_c|^2 with r_c = (I - Q Q') b_c; mu = R^-1 Q' b_c; law y = Q(R^-T r_A + Q'u) - u, lambda = -R^-1(R^-T r_A + Q'u), slack w_i = [b|F]_i - b_i.y (same layout and signs as `Tab::rho`).
- Shadow (per expanded region, per Case-1 or rank-1 call with one vanishing slack row, per built candidate law): the QR value is computed beside the tableau's and the data route's. Classes: tableau by measure (1e-9, 1e-6), QR and data by rho (1e-19, 1e-18). A candidate's QR basis is the parent's cloned and updated by one drop per removed row and one add per added row.
- Condition: cond of B_A with unit-norm rows, |R D^-1|_F |(R D^-1)^-1|_F.
- Per-region cost estimate: QR path = candidate clone + add + drop + law, plus residual, mu and slack column per decision; tableau path = region setup (`TabSrc::resolve`) + `candidate_law` + `pivot_measure` (+ the data route on zero decisions in the second table). The count columns are in the overview table; per-call times are in the decision-cost table.

## Tables

| problem | regions | mean k | n (rows) | n_x | pivot decisions | structural zeros (data) | toggles (data) | candidate laws | solve s (gate, with shadow) |
|---|---|---|---|---|---|---|---|---|---|
| masses4_N5 | 68286 | 4.51 | 88 | 5 | 458477 | 332248 | 126229 | 117556 | 160 |
| masses5_N4 | 44263 | 3.67 | 80 | 4 | 528881 | 395611 | 133270 | 97402 | 174 |
| masses3_N7 | 38353 | 6.23 | 98 | 7 | 129999 | 113090 | 16909 | 43472 | 26 |
| pop_002 | 321026 | 6.44 | 61 | 8 | 387421 | 102915 | 284506 | 321889 | 87 |
| pop_005 | 10289 | 4.83 | 48 | 6 | 34035 | 25878 | 8157 | 10285 | 3 |
| rand_t12_x5_m20_s0 | 6143 | 4.25 | 24 | 5 | 35791 | 30935 | 4856 | 6142 | 2 |
| sys3x2_N5 | 973 | 6.09 | 50 | 10 | 951 | 228 | 723 | 971 | 0 |
| masses4_N4 | 16343 | 3.65 | 70 | 4 | 145891 | 122961 | 22930 | 24872 | 18 |
| masses5_N3 | 5273 | 2.80 | 58 | 3 | 49531 | 39050 | 10481 | 9324 | 9 |
| pop_021 | 679 | 2.95 | 20 | 3 | 3062 | 2988 | 74 | 678 | 0 |
| rand_t8_x5_m20_s1 | 8737 | 4.91 | 20 | 5 | 25894 | 25811 | 83 | 8739 | 2 |

**ACCURACY (law error against the KKT reference, worst row per region, by decade of cond(B_A))**

| cond decade | regions | slack law: tableau gm / max | slack law: QR gm / max | multiplier law: tableau gm / max | multiplier law: QR gm / max |
|---|---|---|---|---|---|
| 1e0 | 34637 | 2.7e-14 / 6.6e-08 | 1.3e-14 / 1.3e-09 | 1.5e-15 / 1.6e-07 | 7.1e-16 / 4.2e-13 |
| 1e1 | 83413 | 6.1e-13 / 4.4e-07 | 3.5e-14 / 1.6e-08 | 2.3e-14 / 8.6e-08 | 1.6e-15 / 1.2e-11 |
| 1e2 | 148237 | 1.4e-11 / 3.9e-06 | 2.7e-14 / 5.3e-08 | 1.7e-12 / 1.9e-09 | 3.5e-15 / 4.8e-11 |
| 1e3 | 91883 | 6.7e-10 / 3.4e-05 | 6.3e-14 / 4.3e-08 | 9.0e-11 / 2.3e-08 | 1.3e-14 / 3.6e-10 |
| 1e4 | 19157 | 1.0e-07 / 5.4e-04 | 2.5e-12 / 3.4e-08 | 6.5e-09 / 7.2e-07 | 1.1e-13 / 1.8e-10 |
| 1e5 | 2744 | 2.3e-05 / 2.6e-03 | 2.6e-10 / 6.3e-08 | 5.1e-07 / 3.2e-05 | 1.9e-12 / 2.2e-10 |
| 1e6 | 76 | 1.0e-03 / 8.9e-03 | 2.5e-09 / 2.2e-08 | 2.8e-05 / 1.6e-04 | 1.5e-11 / 6.5e-11 |

**CANDIDATE LAWS (multiplier law of each built candidate, QR basis updated from the parent by drop/add)**

| cond decade | candidates | QR refused (dependent) | tableau gm / max | QR gm / max |
|---|---|---|---|---|
| 1e0 | 43488 | 0 | 3.9e-15 / 8.1e-07 | 7.8e-16 / 5.8e-13 |
| 1e1 | 105094 | 0 | 3.9e-14 / 2.9e-06 | 1.7e-15 / 2.0e-11 |
| 1e2 | 262498 | 0 | 2.0e-12 / 1.9e-07 | 3.2e-15 / 1.1e-10 |
| 1e3 | 139754 | 0 | 8.9e-11 / 2.3e-08 | 1.7e-14 / 6.2e-10 |
| 1e4 | 50591 | 0 | 1.1e-08 / 8.3e-07 | 3.5e-13 / 2.0e-09 |
| 1e5 | 27353 | 0 | 9.9e-07 / 6.7e-05 | 4.1e-12 / 8.7e-10 |
| 1e6 | 9783 | 0 | 4.0e-05 / 4.2e-03 | 2.6e-11 / 9.5e-10 |
| 1e7 | 2595 | 0 | 2.6e-03 / 7.3e-02 | 3.8e-10 / 2.5e-04 |
| 1e8 | 173 | 0 | - / 0.0e+00 | - / 0.0e+00 |
| 1e13+ | 412 | 411 | 1.6e+00 / 1.6e+00 | 1.0e+10 / 4.5e+16 |

**PIVOT VALUES (T[c,c]/M_cc of the tableau, rho of the QR path, rho of the data route) on the vanishing-row decisions, by decade**

| cond decade | decisions | data: zero / nonzero / undecided | structural zeros: tableau max (gm) | QR max (gm) | data max (gm) | nonzero: smallest tableau | smallest QR | smallest data |
|---|---|---|---|---|---|---|---|---|
| 1e0 | 224463 | 136499 / 87964 / 0 | 4.6e-15 (1.1e-16) | 5.5e-31 (3.0e-38) | 1.4e-30 (2.2e-36) | 3.4e-13 | 3.4e-13 | 3.4e-13 |
| 1e1 | 527949 | 341458 / 186491 / 0 | 7.6e-13 (3.0e-16) | 2.7e-29 (7.6e-39) | 2.2e-28 (3.5e-35) | 1.2e-15 | 1.8e-15 | 1.8e-15 |
| 1e2 | 633345 | 351964 / 281381 / 0 | 4.8e-11 (1.7e-15) | 8.0e-28 (7.2e-39) | 1.2e-26 (9.4e-35) | 7.3e-17 | 1.2e-16 | 1.2e-16 |
| 1e3 | 331890 | 284664 / 47226 / 0 | 6.4e-09 (9.2e-15) | 7.8e-26 (3.2e-39) | 1.4e-24 (2.0e-33) | 2.7e-18 | 4.5e-17 | 4.5e-17 |
| 1e4 | 75885 | 71171 / 4714 / 0 | 3.4e-07 (4.6e-13) | 1.0e-24 (2.3e-39) | 1.0e-22 (1.6e-31) | 8.7e-17 | 1.6e-16 | 1.6e-16 |
| 1e5 | 6227 | 5791 / 436 / 0 | 1.4e-05 (6.0e-10) | 8.9e-24 (1.3e-39) | 2.4e-21 (5.9e-27) | 4.0e-11 | 4.2e-11 | 4.2e-11 |
| 1e6 | 174 | 168 / 6 / 0 | 1.0e-04 (8.7e-07) | 7.8e-23 (2.3e-39) | 9.3e-21 (2.8e-23) | 2.8e-06 | 2.8e-06 | 2.8e-06 |

**DECISIONS (zero / nonzero / undecided). Tableau class: scale-free measure <= 1e-9 zero, > 1e-6 nonzero, else undecided. QR and data class: rho <= 1e-19 zero, >= 1e-18 nonzero, else undecided.**

| problem | decisions | tableau != QR | of those: QR = data | tableau = data | neither = data | QR != data (all) | tableau != data (all) |
|---|---|---|---|---|---|---|---|
| masses4_N5 | 458477 | 15085 | 15085 | 0 | 0 | 0 | 15085 |
| masses5_N4 | 528881 | 11330 | 11330 | 0 | 0 | 0 | 11330 |
| masses3_N7 | 129999 | 2405 | 2405 | 0 | 0 | 0 | 2405 |
| pop_002 | 387421 | 844 | 844 | 0 | 0 | 0 | 844 |
| pop_005 | 34035 | 956 | 956 | 0 | 0 | 0 | 956 |
| rand_t12_x5_m20_s0 | 35791 | 8 | 8 | 0 | 0 | 0 | 8 |
| sys3x2_N5 | 951 | 0 | 0 | 0 | 0 | 0 | 0 |
| masses4_N4 | 145891 | 2778 | 2778 | 0 | 0 | 0 | 2778 |
| masses5_N3 | 49531 | 76 | 76 | 0 | 0 | 0 | 76 |
| pop_021 | 3062 | 14 | 14 | 0 | 0 | 0 | 14 |
| rand_t8_x5_m20_s1 | 25894 | 16 | 16 | 0 | 0 | 0 | 16 |
| all | 1799933 | 33512 | 33512 | 0 | 0 | 0 | 33512 |

| cond decade | decisions | tableau != QR | QR = data | tableau = data | neither | QR != data | tableau != data |
|---|---|---|---|---|---|---|---|
| 1e0 | 224463 | 16 | 16 | 0 | 0 | 0 | 16 |
| 1e1 | 527949 | 2409 | 2409 | 0 | 0 | 0 | 2409 |
| 1e2 | 633345 | 5237 | 5237 | 0 | 0 | 0 | 5237 |
| 1e3 | 331890 | 3946 | 3946 | 0 | 0 | 0 | 3946 |
| 1e4 | 75885 | 17172 | 17172 | 0 | 0 | 0 | 17172 |
| 1e5 | 6227 | 4564 | 4564 | 0 | 0 | 0 | 4564 |
| 1e6 | 174 | 168 | 168 | 0 | 0 | 0 | 168 |
| 1e7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1e8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1e13+ | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

**Changed decisions by (tableau class -> QR class) and the data route's class:**

| tableau -> QR | data Z | data N | data U |
|---|---|---|---|
| Z -> N | 0 | 0 | 0 |
| Z -> U | 0 | 0 | 0 |
| N -> Z | 820 | 0 | 0 |
| N -> U | 0 | 0 | 0 |
| U -> Z | 22488 | 0 | 0 |
| U -> N | 0 | 10204 | 0 |

**MULTIPLIER SIGNS of structural zeros (class zero / positive / negative / band judged on nu = |mu| / sqrt(M_cc / M_jj), against the data route's mu)**

| cond decade | entries | class differs: tableau | class differs: QR | |mu - mu_data| / unit: tableau max (gm) | QR max (gm) |
|---|---|---|---|---|---|
| 1e0 | 561611 | 0 | 0 | 6.9e-14 (1.3e-18) | 2.4e-15 (2.2e-21) |
| 1e1 | 1547982 | 15 | 0 | 3.2e-11 (1.8e-15) | 1.8e-13 (3.5e-18) |
| 1e2 | 1616023 | 74713 | 20 | 2.1e-08 (4.4e-13) | 1.5e-11 (2.9e-16) |
| 1e3 | 1591388 | 157726 | 951 | 3.0e-05 (6.3e-11) | 1.3e-09 (1.7e-15) |
| 1e4 | 374276 | 54515 | 5297 | 1.4e-02 (3.2e-08) | 7.3e-08 (2.6e-13) |
| 1e5 | 30653 | 4144 | 1862 | 3.6e+00 (9.2e-05) | 3.4e-06 (1.9e-10) |
| 1e6 | 906 | 69 | 22 | 1.1e+02 (1.8e-01) | 2.1e-05 (3.0e-08) |

**QR HEALTH (region bases built by k Gram-Schmidt adds): worst orthogonality loss |Q'Q - I| and reconstruction error |B' - QR|**

| cond decade | orthogonality loss max | reconstruction error max |
|---|---|---|
| 1e0 | 6.7e-16 | 4.0e-16 |
| 1e1 | 6.7e-16 | 4.4e-16 |
| 1e2 | 6.7e-16 | 5.2e-16 |
| 1e3 | 6.7e-16 | 4.5e-16 |
| 1e4 | 6.7e-16 | 4.4e-16 |
| 1e5 | 6.7e-16 | 4.2e-16 |
| 1e6 | 4.4e-16 | 3.1e-16 |
| 1e7 | 0.0e+00 | 0.0e+00 |
| 1e8 | 0.0e+00 | 0.0e+00 |
| 1e13+ | 0.0e+00 | 0.0e+00 |

**COST (in-solver timers of the shadow run, totals per problem; the tableau path = what the solver does today)**

| problem | regions | tableau: region setup s | tableau: candidate law s | tableau: pivot measure s | tableau total s | QR: candidate update+law s | QR: residual+mu+column s | QR total s | QR / tableau |
|---|---|---|---|---|---|---|---|---|---|
| masses4_N5 | 67046 | 0.46 | 1.57 | 0.20 | 2.23 | 0.35 | 0.42 | 0.77 | 0.35 |
| masses5_N4 | 43808 | 0.23 | 1.20 | 0.21 | 1.64 | 0.27 | 0.42 | 0.69 | 0.42 |
| masses3_N7 | 36667 | 0.26 | 0.93 | 0.10 | 1.29 | 0.14 | 0.10 | 0.24 | 0.18 |
| pop_002 | 187198 | 3.25 | 0.76 | 0.13 | 4.14 | 1.08 | 0.61 | 1.69 | 0.41 |
| pop_005 | 10004 | 0.04 | 0.03 | 0.01 | 0.08 | 0.03 | 0.02 | 0.05 | 0.60 |
| rand_t12_x5_m20_s0 | 6090 | 0.01 | 0.01 | 0.00 | 0.02 | 0.02 | 0.01 | 0.03 | 1.55 |
| sys3x2_N5 | 723 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 1.26 |
| masses4_N4 | 15996 | 0.02 | 0.31 | 0.06 | 0.39 | 0.06 | 0.08 | 0.14 | 0.37 |
| masses5_N3 | 5226 | 0.00 | 0.08 | 0.02 | 0.10 | 0.02 | 0.02 | 0.05 | 0.44 |
| pop_021 | 611 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.88 |
| rand_t8_x5_m20_s1 | 6778 | 0.00 | 0.02 | 0.00 | 0.03 | 0.02 | 0.01 | 0.03 | 1.21 |
| all | | 4.27 | 4.92 | 0.73 | 9.93 | 2.00 | 1.70 | 3.70 | 0.37 |

**DECISION COST per call (microseconds, in-solver timers; the data route is `refined_dependency`, which the tableau path calls on every structural-zero decision)**

| problem | zero decisions (rank-1) | toggles | QR zero: residual + mu | tableau zero: measure + data route | QR toggle: residual + slack column | tableau toggle: measure | rows per slack column |
|---|---|---|---|---|---|---|---|
| masses4_N5 | 332248 | 126229 | 0.34 | 1.53 | 2.47 | 0.44 | 83 |
| masses5_N4 | 395611 | 133270 | 0.32 | 1.30 | 2.18 | 0.40 | 76 |
| masses3_N7 | 113090 | 16909 | 0.42 | 2.42 | 3.12 | 0.79 | 92 |
| pop_002 | 102915 | 284506 | 0.66 | 1.78 | 1.92 | 0.33 | 55 |
| pop_005 | 25878 | 8157 | 0.34 | 1.52 | 1.54 | 0.31 | 43 |
| rand_t12_x5_m20_s0 | 30935 | 4856 | 0.27 | 1.13 | 0.88 | 0.13 | 20 |
| sys3x2_N5 | 228 | 723 | 0.76 | 1.84 | 1.74 | 0.24 | 44 |
| masses4_N4 | 122961 | 22930 | 0.27 | 1.30 | 1.97 | 0.39 | 66 |
| masses5_N3 | 39050 | 10481 | 0.22 | 1.06 | 1.47 | 0.32 | 55 |
| pop_021 | 2988 | 74 | 0.20 | 0.84 | 0.99 | 0.11 | 17 |
| rand_t8_x5_m20_s1 | 25811 | 83 | 0.30 | 1.26 | 1.00 | 0.12 | 15 |

**COST with the data route charged to the tableau path (structural-zero decisions pay `refined_dependency`, as layer 1 does)**

| problem | tableau + data route s | QR s | QR / tableau |
|---|---|---|---|
| masses4_N5 | 2.59 | 0.77 | 0.30 |
| masses5_N4 | 2.00 | 0.69 | 0.35 |
| masses3_N7 | 1.47 | 0.24 | 0.16 |
| pop_002 | 4.29 | 1.69 | 0.40 |
| pop_005 | 0.11 | 0.05 | 0.43 |
| rand_t12_x5_m20_s0 | 0.05 | 0.03 | 0.63 |
| sys3x2_N5 | 0.00 | 0.00 | 1.12 |
| masses4_N4 | 0.50 | 0.14 | 0.28 |
| masses5_N3 | 0.13 | 0.05 | 0.34 |
| pop_021 | 0.00 | 0.00 | 0.44 |
| rand_t8_x5_m20_s1 | 0.06 | 0.03 | 0.57 |
| all | 11.22 | 3.70 | 0.33 |

**MEMORY (bytes per expanded region: tableau t + rho + variable maps; QR Q + R)**

| problem | tableau mean | QR mean | tableau max | QR max | QR / tableau |
|---|---|---|---|---|---|
| masses4_N5 | 69696 | 347 | 69696 | 400 | 0.0050 |
| masses5_N4 | 59520 | 228 | 59520 | 256 | 0.0038 |
| masses3_N7 | 83888 | 668 | 83888 | 784 | 0.0080 |
| pop_002 | 34648 | 760 | 34648 | 1024 | 0.0219 |
| pop_005 | 22272 | 427 | 22272 | 576 | 0.0192 |
| rand_t12_x5_m20_s0 | 7488 | 319 | 7488 | 400 | 0.0427 |
| sys3x2_N5 | 22400 | 824 | 22400 | 1600 | 0.0368 |
| masses4_N4 | 45360 | 226 | 45360 | 256 | 0.0050 |
| masses5_N3 | 32944 | 131 | 32944 | 144 | 0.0040 |
| pop_021 | 4800 | 141 | 4800 | 144 | 0.0294 |
| rand_t8_x5_m20_s1 | 4960 | 390 | 4960 | 400 | 0.0787 |

**MICROBENCHMARK (release, ns per operation, median over the sampled active sets; p10-p90 in brackets)**

| operation | masses4_N5 | masses5_N4 | masses3_N7 | pop_002 | pop_005 | rand_t12_x5_m20_s0 | sys3x2_N5 | masses4_N4 | masses5_N3 | pop_021 | rand_t8_x5_m20_s1 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| data_kkt_lambda | 11166 (8932-11565) | 10422 (8976-10593) | 16844 (12980-19944) | 16145 (12829-20881) | 12243 (9093-14418) | 15339 (13028-16717) | 11735 (8262-15455) | 8648 (7432-8865) | 7671 (6330-7763) | 5729 (5639-6812) | 11154 (11027-11480) |
| data_refined_dependency | 827 (550-854) | 612 (483-628) | 1370 (987-1712) | 942 (655-1346) | 936 (688-1166) | 772 (559-940) | 1010 (540-1658) | 658 (495-677) | 479 (390-490) | 486 (476-503) | 821 (807-841) |
| k | 5 (3-5) | 4 (3-4) | 7 (5-7) | 6 (4-8) | 5 (3-6) | 4 (3-5) | 6 (3-9) | 4 (3-4) | 3 (2-3) | 3 (3-3) | 5 (5-5) |
| qr_add | 274 (232-297) | 207 (170-230) | 435 (370-551) | 320 (255-408) | 350 (268-402) | 302 (235-333) | 382 (231-546) | 238 (175-249) | 163 (145-172) | 175 (164-198) | 278 (263-295) |
| qr_drop_first | 182 (111-189) | 133 (95-136) | 352 (246-439) | 222 (130-330) | 237 (120-300) | 163 (110-220) | 229 (97-408) | 131 (92-134) | 91 (59-94) | 93 (87-118) | 196 (193-199) |
| qr_drop_last | 62 (42-74) | 33 (26-38) | 134 (100-172) | 70 (36-104) | 101 (52-122) | 63 (46-93) | 83 (39-158) | 35 (26-44) | 27 (22-36) | 32 (25-44) | 65 (61-77) |
| qr_law | 1772 (1224-1826) | 1678 (1319-1719) | 2255 (1711-2624) | 2028 (1462-2748) | 1807 (1334-2155) | 2248 (1748-2651) | 1188 (684-1763) | 1402 (1110-1437) | 1275 (975-1306) | 967 (938-1006) | 1749 (1709-1792) |
| qr_mu | 40 (28-42) | 32 (24-33) | 70 (40-70) | 51 (31-84) | 40 (28-53) | 33 (25-41) | 52 (24-104) | 32 (24-34) | 24 (18-26) | 24 (24-29) | 40 (39-40) |
| qr_residual | 156 (110-160) | 120 (97-122) | 236 (192-301) | 212 (154-274) | 168 (135-204) | 142 (109-161) | 242 (141-345) | 120 (97-122) | 90 (72-92) | 90 (89-94) | 156 (153-156) |
| qr_scratch | 843 (449-895) | 510 (361-530) | 1702 (1144-2040) | 1126 (617-1813) | 1070 (546-1365) | 683 (471-992) | 1309 (482-2621) | 528 (363-544) | 365 (221-401) | 377 (364-413) | 818 (800-854) |
| qr_slack_column | 1070 (1040-1103) | 927 (899-957) | 1495 (1377-1881) | 694 (685-709) | 652 (607-703) | 276 (269-289) | 630 (612-645) | 810 (786-835) | 640 (626-658) | 206 (205-210) | 216 (214-219) |
| qr_slack_law_row | 49 (45-53) | 38 (34-49) | 66 (60-83) | 60 (47-70) | 64 (59-71) | 80 (74-83) | 41 (39-42) | 34 (28-40) | 32 (27-38) | 23 (20-26) | 43 (35-50) |
| tab_column_read | 101 (92-110) | 91 (78-116) | 157 (141-199) | 60 (59-78) | 67 (61-69) | 31 (28-32) | 53 (51-57) | 84 (68-108) | 67 (57-82) | 20 (19-24) | 19 (19-22) |
| tab_from_scratch | 14221 (10666-15920) | 8961 (7102-25701) | 31720 (24124-38531) | 7057 (5147-9208) | 4950 (3120-6908) | 2598 (1861-3063) | 5902 (3548-8795) | 6745 (5380-7496) | 4197 (3301-4931) | 1021 (943-1241) | 1786 (1556-2144) |
| tab_law_rows | 239 (167-299) | 224 (153-286) | 333 (240-466) | 203 (151-282) | 282 (202-364) | 231 (178-264) | 171 (112-232) | 186 (145-242) | 161 (132-198) | 127 (114-144) | 163 (148-180) |
| tab_pivot | 3446 (3395-3716) | 2290 (2091-2475) | 5739 (5192-7268) | 1472 (1426-1530) | 1682 (1513-1889) | 720 (686-796) | 1447 (1425-1544) | 1847 (1813-1993) | 1440 (1379-1658) | 439 (391-528) | 439 (409-511) |
| tab_pivot_entry | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) | 2 (2-2) |
| tab_pivot_measure | 368 (361-374) | 333 (329-339) | 408 (401-417) | 241 (231-249) | 188 (182-196) | 86 (82-92) | 193 (179-205) | 289 (285-294) | 240 (236-244) | 72 (70-73) | 64 (62-65) |

**Parents that fit in the 512 MiB live-parent budget (mean bytes per region)**

| problem | tableau parents | QR parents |
|---|---|---|
| masses4_N5 | 7,703 | 1,547,178 |
| masses5_N4 | 9,020 | 2,354,696 |
| masses3_N7 | 6,399 | 803,698 |
| pop_002 | 15,495 | 706,409 |
| pop_005 | 24,105 | 1,257,308 |
| rand_t12_x5_m20_s0 | 71,697 | 1,682,980 |
| sys3x2_N5 | 23,967 | 651,542 |
| masses4_N4 | 11,835 | 2,375,535 |
| masses5_N3 | 16,296 | 4,098,251 |
| pop_021 | 111,848 | 3,807,595 |
| rand_t8_x5_m20_s1 | 108,240 | 1,376,592 |

The tableau column is what the budget holds today (pop_002: 15,500 parents of 34.6 KB in this measurement; the 53 KB per parent quoted earlier includes allocator overhead); a QR basis is 0.1 to 0.8 KB, so the budget would stop binding on every problem measured, and the rebuild-from-active-set path would not be needed.
