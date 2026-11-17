# Rows that are combinations of other rows in mplcp (branch `dep-rows`, base main `4540efe`)

Task #123. The structure study (`mplcp_structure.md`, driver 2) found by injection that rows `A_i + A_j` (b and F summed) make mplcp slow by factors of 4 to 15. This note reproduces it, gives the census of what explodes, reads what preprocessing does with such rows, and tests one fix, `MpProgram::remove_implied_rows` (switch, default off, not called by any constructor). Serial, 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`. The default path is unchanged: with the switch off the code is main's. Scripts, manifests and parsers: `bench/dep_rows/`; compact raw data: `bench/results/mplcp_dep_rows_raw/`. Review (Fable, merge as an option, default off): `docs/review/reviews/dep-rows.md`; the review's F1 to F9 are applied in sections 4 to 7.

## Answer

1. **The injection reproduces.** Injecting `combo1` (one combination row per original row; after twin merging 6, 9, 15, 18 and 42 new rows) slows mplcp by 3.6x (pop_014), 3.9x (pop_009), 14.0x (pop_021), 21.8x (rand_t8_x5_m20_s1) and 45.6x (masses4_N3) (medians of 3 to 5 paired tasks, A/A 0.998 to 1.006). The other solvers slow down too; against the best other solver with at least 95% of mplcp's regions the ratio goes 1.12 to 5.02 (pop_021), 0.85 to 2.81 (rand_t8) and 1.05 to 14.48 (masses4_N3).
2. **What explodes is the walk and the builds of dependent sets, not the rank-1 path.** On masses4_N3 the walk goes from 120 ms to 46.7 s of a 62.5 s solve; Empty builds from 561 to 4,063, Singular from 103 to 1,794; candidates from 3,976 to 75,705, of which 60,567 are already in Seen. Section 2.
3. **Preprocessing keeps these rows.** `process_constraints` removes only strongly redundant rows; a combination row is tight on a nonempty face, so its test LP is feasible and the row stays. `remove_duplicate_rows` and mplcp's `dedupe_program` catch only positive multiples. Weak redundancy is removed only for region facets, not for the program. Section 3.
4. **The fix** removes a row only when its feasibility LP ends `Infeasible` (F1) and a certificate (multipliers `lambda`, found by the dual LP) verifies in plain arithmetic (F3). For exact certificates it leaves the feasible set, the optimal value function, the set of theta for each tight set T(theta) and, for strictly convex Q, x*(theta) unchanged; for accepted certificates this holds up to the reported bound (resid, gap and a floating-point allowance). **It does not leave a solver's output unchanged**: where T(theta) is dependent a solver reports bases, and the original problem can have several bases for one tight-set region (section 4). It belongs in the program preprocessing, not in mplcp: every solver is slowed, and graph (the only other solver run with the fix) returns its base region counts again.
5. **Injected problems.** With the fix the injected problems give the sorted sets and the region counts of the uninjected ones (all 5, region hash identical on 4; pop_009 keeps two theta rows). Timing, injected with the fix over the base without: 0.954, 1.225 (pop_009), 0.994, 1.007, 0.996. The fix speeds the injected solves up by 3.7x, 3.2x, 13.7x, 21.8x, 45.7x. These runs and the sets were made before F1; on the final code the removed rows are the same (6, 9, 15, 18, 42 injected rows, 0 undecided, 0 uncertified) and the test now costs 0.2 to 25.7 ms (masses4_N3: 25.7 ms, 1.8% of a base solve).
6. **F1 changed the benchmark numbers.** The first version removed a row when `lp_feasible` returned false, which includes undecided LPs. On the 163 problems 42 rows in 12 problems were removed on an undecided LP; with F1 they are kept (and counted). After F1, 60 of the 163 problems have implied rows (174 rows; before: 68 problems, 216 rows). The earlier pop_028 change (82,118 to 82,116 regions) and pop_019's graph speed-up came from such rows and are gone. On the 60, region counts and sorted sets are identical in 58; **two change: pop_059 (53 to 52) and pop_045 (61 to 59)**, in both of which the original run reports one region as several pieces.
7. **The two-row facets are the implied rows.** pop_059 and pop_045 lose their reason-1 refusals (38 and 23) completely: 0 refusals and no `walk_one` call with the fix; mplcp becomes 28% (pop_059) and 40% (pop_045) faster. Section 6.
8. **Sweep on the 68 problems with implied rows (before F1), 12 re-run after F1** (section 7): over the 60 problems that still have a removal, median mplcp on/off 0.956 (28 of 60 below 0.95, extremes 0.604 and 1.047); the other 8 (pop_019, pop_028, pop_034, pop_049, pop_053, pop_075, pop_078, pop_099) have no removal after F1, their runs are the same program twice (ratios 0.986 to 1.022, noise); standing against complete partitions: 100 of 111 at or below 1 as published, 101 with the fix for mplcp only (pop_059 1.375 to 0.982), 100 with the fix for both (pop_059 1.151, because parametric_daqp gains 15% too).
9. **Point location** (F4's deciding check): on pop_045 and pop_059 every original region lies in one reduced region, and x* is equal at all 904 sampled points; pop_028 now has no removal (section 5).
10. **Limits.** Implied rows of `A_t` are kept (pop_009 combo1 runs 22% slower than base after the fix); equality rows are never removed and were not exercised on the benchmark; an Undecided fixture cannot be built in `tests/dep_rows.rs` without a hook in `solver/` (the stall needs an `lp_core` fixture), so the F1 rule is covered by reading, not by a test. Section 8.

## 1. Reproduction

Injection: `bench/results/mplcp_structure_raw/gen_variants.py <out> <base.json> <tag>`, variant `combo1` (rng seed 7, k = round(1.0 m) rows A_i + A_j, b and F summed; twins are merged at load). The base files are the processed benchmark programs.

Each cell is a median over 5 alternations (masses4_N3: 3) of paired 1-CPU tasks, two entries per task in shuffled order (`alg_time`, reps 15 / 15 / 5 / 5 / 1 timed solves after one warm-up). Ratios are computed inside a task; node and load are in the raw files. Binary: the first build of the branch (before F1; it removes the same rows on these ten programs).

Absolute times in ms (median over all tasks that ran the entry; "fix" is the switch on):

| problem | variant | mplcp | mplcp fix | graph | graph fix | combinatorial | parametric_daqp | mplcp / best other (at least 95% of mplcp's regions) |
|---|---|--:|--:|--:|--:|--:|--:|--:|
| pop_014 | base | 0.49 | 0.47 | 0.47 | | 0.59 | 0.42 | 1.17 |
| pop_014 | combo1 | 1.74 | 0.47 | 2.19 | 0.44 | 2.47 | 2.04 | 0.86 |
| pop_009 | base | 1.85 | 1.80 | 1.71 | | 1.81 | 1.67 | 1.11 |
| pop_009 | combo1 | 7.25 | 2.27 | 86.39 | 5.05 | 86.68 | 86.26 | 0.08 |
| pop_021 | base | 80.22 | 79.81 | 71.64 | | 75.63 | 74.26 | 1.12 |
| pop_021 | combo1 | 1106.20 | 79.20 | 220.32 | 72.01 | 236.73 | 213.52 | 5.02 |
| rand_t8_x5_m20_s1 | base | 1192.88 | 1194.13 | 1398.97 | | 1470.23 | 1421.44 | 0.85 |
| rand_t8_x5_m20_s1 | combo1 | 26155.32 | 1198.61 | 9363.08 | 1387.15 | timeout (240 s) | 9318.23 | 2.81 |
| masses4_N3 | base | 1471.37 | 1442.50 | 1941.16 | | 1404.03 | 969.09 | 1.05 |
| masses4_N3 | combo1 | 65170.57 | 1422.26 | 5843.13 | 1886.55 | 4499.43 | 2909.65 | 14.48 |

The study's base ratios (pop_021 1.42, rand_t8 1.12, masses4_N3 1.23) were measured on an older tree; on main `4540efe` they are 1.12, 0.85 and 1.05. The injected ratios match the study (masses4_N3 14.5 against 14.9, rand_t8 2.8 against 3.0, pop_021 5.0 against 4.8). parametric_daqp returns fewer regions on masses4_N3 (2,292 of 2,954) and is excluded by the 95% rule there.

Paired ratios (A/B, median over the tasks):

| problem | A/A (base) | injection: combo1 / base (mplcp) | fix on the injected: off / on | parity: combo1+fix / base | fix on the base: on / off | graph: combo1 / combo1+fix |
|---|--:|--:|--:|--:|--:|--:|
| pop_014 | 1.006 | 3.578 | 3.748 | 0.954 | 0.955 (2 rows removed) | 4.993 |
| pop_009 | 1.003 | 3.937 | 3.190 | 1.225 | 0.972 (1 row removed) | 17.098 |
| pop_021 | 0.998 | 13.968 | 13.691 | 0.994 | 0.990 (0 removed) | 3.059 |
| rand_t8_x5_m20_s1 | 1.000 | 21.766 | 21.835 | 1.007 | 1.009 (0 removed) | 6.799 |
| masses4_N3 | 1.002 (0.891 to 1.012) | 45.592 | 45.657 | 0.996 | 0.973 (0 removed, range 0.966 to 1.001) | 3.100 |

## 2. Census of the explosion (mplcp, one cold solve, counter build `radius_split`)

Counters of `gap_ledger` (counts are deterministic; times are of the counter build). Full table: `mplcp_dep_rows_raw/census_table.md`. Three of the five problems (the fix column: margin 1e-8):

| counter | pop_021 base | pop_021 combo1 | pop_021 combo1 + fix | rand_t8 base | rand_t8 combo1 | rand_t8 combo1 + fix | masses4_N3 base | masses4_N3 combo1 | masses4_N3 combo1 + fix |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| constraints | 20 | 35 | 20 | 20 | 38 | 20 | 52 | 94 | 52 |
| regions | 679 | 1,014 | 679 | 8,737 | 21,441 | 8,737 | 2,954 | 3,469 | 2,954 |
| solve ms | 103 | 1,161 | 98 | 1,353 | 24,626 | 1,424 | 1,475 | 62,500 | 1,517 |
| search ms / build ms | 32 / 67 | 925 / 217 | 30 / 65 | 407 / 924 | 19,397 / 5,027 | 433 / 958 | 191 / 1,269 | 58,520 / 3,830 | 197 / 1,307 |
| LP calls | 6,921 | 85,258 | 6,921 | 78,232 | 2,086,250 | 78,232 | 116,375 | 575,117 | 122,398 |
| facets with candidates | 655 | 12,927 | 655 | 7,590 | 314,221 | 7,590 | 3,873 | 25,993 | 3,873 |
| candidates / already in Seen | 682 / 4 | 30,593 / 27,696 | 682 / 4 | 8,740 / 3 | 909,989 / 868,118 | 8,740 / 3 | 3,976 / 83 | 75,705 / 60,567 | 3,976 / 83 |
| exit rank-1 all known | 4,652 | 3,221 | 4,652 | 38,957 | 15,424 | 38,957 | 22,318 | 21,919 | 22,318 |
| exit rank-1 members empty | 1,968 | 3,060 | 1,968 | 24,956 | 23,886 | 24,956 | 3,896 | 7,444 | 3,896 |
| exit rank-1 pm empty | 712 | 752 | 712 | 2,566 | 2,101 | 2,566 | 12,280 | 13,499 | 12,280 |
| exit refused rank-1, walk finds nothing (walk_empty) | 0 | 3,181 | 0 | 0 | 52,739 | 0 | 0 | 8,204 | 0 |
| exit known Case-1 toggle, not single | 4 | 972 | 4 | 46 | 56,400 | 46 | 996 | 2,516 | 996 |
| exit regular facet, several rows | 0 | 24 | 0 | 0 | 2,085 | 0 | 0 | 515 | 0 |
| builds Empty / Singular / Thin / Undecided | 0 / 0 / 0 / 0 | 823 / 168 / 11 / 5 | 0 / 0 / 0 / 0 | 1 / 0 / 0 / 0 | 18,173 / 256 / 618 / 1 | 1 / 0 / 0 / 0 | 561 / 103 / 262 / 5 | 4,063 / 1,794 / 405 / 169 | 561 / 103 / 262 / 5 |
| builds refused by the margin check | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 |
| walk time ms | 24 | 709 | 23 | 343 | 16,289 | 361 | 120 | 46,694 | 123 |
| walks that ended with no row decreasing (silent) | 0 | 1,087 | 0 | 0 | 9,959 | 0 | 0 | 15,274 | 0 |
| walk cycle stops / probes whose basis was refused | 0 / 0 | 312 / 877 | 0 / 0 | 0 / 0 | 528 / 1,383 | 0 / 0 | 7 / 7 | 3,062 / 5,247 | 8 / 7 |
| sets left undecided | 0 | 3 | 0 | 0 | 1 | 0 | 5 | 141 | 5 |

Reading.

* **The rank-1 path does not break; it is bypassed more often.** Its exits keep roughly their counts. What appears is a class of facets with a dependent set on them (`walk_empty`, `known Case-1 toggle, not single`, `regular facet, several rows`), refused by the rank-1 shape check and sent to the walk.
* **The walk is the cost, and it mostly finds nothing.** Walk time is 709 of 1,161 ms (pop_021), 16.3 of 24.6 s (rand_t8) and 46.7 of 62.5 s (masses4_N3). Silent and cycle-stopped walks: 1,087 + 312, 9,959 + 528, 15,274 + 3,062; at base none, none and 7 cycle stops.
* **Candidates are almost all duplicates**: 90% (pop_021), 95% (rand_t8) and 80% (masses4_N3) are sets already in Seen. Search takes 79%, 79% and 94% of the solve against 31%, 30% and 13% at base.
* **Builds fail on the same sets.** Empty builds 0 to 823, 1 to 18,173, 561 to 4,063; Singular 0 / 0 / 103 to 168 / 256 / 1,794; sets left undecided 5 to 141 on masses4_N3.
* **Regions are added**: 679 to 1,014, 8,737 to 21,441, 2,954 to 3,469 (the same regions under several labels or split by the lexicographic rule).
* With the fix every count of pop_021, rand_t8 and masses4_N3 equals the base count; only times differ by noise. pop_014 and pop_009 differ from their base columns because the base itself has implied rows (2 and 1) and, for pop_009, two more theta rows.
* Not measured: the split of the walks by refusal reason on the injected problems.

## 3. What preprocessing does with redundant rows today

(`src/program.rs`, `src/utils.rs`)

| step | removes | combination rows |
|---|---|---|
| `process_program_constraints` | rows with zero `[A, -F]` (pass 0) or zero `A` (pass 1): moved to `A_t` | a row `A_i + A_j` with `A_i = -A_j` becomes a theta row and stays in `A_t` (pop_009 combo1: 8 theta rows against 6) |
| `scale_constraints` | none, unit norm of `[A, -F]` | |
| `remove_duplicate_rows` | exact twins after scaling (positive multiples), 1e-12 relative | not caught |
| `find_implicit_equalities` | pairs of opposite rows (`[A_i, -F_i, b_i] = -[A_j, -F_j, b_j]`) become equalities | not caught |
| `process_constraints` (PPOPT's, `post_process`) | strongly redundant rows: row i with `{row i as equality}` infeasible in the (x, theta) polytope (`find_redundant_constraints`, one `lp_feasible` per row; it too treats an undecided LP as infeasible, which is PPOPT's rule) | kept: the face where both parts are tight is nonempty |
| `process_region_constraints` / `facet_ball_elimination` | weakly redundant rows, only for the facet rows of a region | not applied to the program |
| mplcp `dedupe_program` | twins inside the pivoting methods, labels mapped to the lowest index | not caught |

A weakly redundant row is detected nowhere in the program path. PPOPT's `process_constraints`, as ported, does the same. The other solvers' region counts on the injected problems (graph 22, 69, 1,017, 21,832, 3,315 against 19, 63, 679, 8,737, 2,891 at base) show that they also return extra regions for the dependent sets; their active sets were not dumped.

## 4. The fix, its exactness and its labels

**What is removed.** Row k of `A x <= b + F theta` is implied when `-[A_k, -F_k] z <= -(b_k + eps_k)`, `eps_k = 1e-8 (1 + |b_k|)` (rows have unit norm), has no solution with the other rows (rows already found implied dropped, `A_t theta <= b_t`, equalities as equalities). By LP duality that is a certificate `[A_k, -F_k] = sum_j l_j [A_j, -F_j]`, `l_j >= 0` on inequality rows (free on equality rows), `sum_j l_j b_j <= b_k + eps_k`. `MpProgram::implied_rows_cert(eps)` returns for each removed row its index, the support of `l`, the residual `max_i |[A_k, -F_k]_i - sum_j l_j [A_j, -F_j]_i|`, the gap `sum l_j b_j - b_k` and a bound; `remove_implied_rows_eps(eps)` returns the removed rows with certificates, `kept[new index] = old index`, and the counts of undecided and uncertified rows.

**Safe direction (F1, F3).** A row goes only if the LP's status is `Infeasible` (not `Undecided`: those rows are kept and counted) and the certificate found by the dual LP verifies in plain arithmetic (residual at most 1e-9, gap at most `eps_k`; rows whose certificate does not verify are kept and counted). On the 163 problems: 42 rows undecided (12 problems), 0 uncertified; largest composed bound of a removed row `n resid R + max(0, gap) + round` = 5.26e-4 on the 60 problems after the rounding allowance of review 3 (s = len + 6; the composed certificate is also gated like the direct one, which changes no removal) (5.1e-4 without it; pop_063, R = 1e9; with R = 1e4 the largest is 9.3e-9, di_N30). The earlier 8.6e-7 was per step with R = 1e4 and understated the problems whose offsets raise the box (13 of the 60 have R = 1e9, 11 more between 1.6e4 and 2.1e5). The Farkas test of `lp_core` certifies infeasibility only inside a box (half-width `R = max(1e4, 100 offset)` per variable; F5); "implied" therefore means that no point of that box violates row k by the margin, and the verified `l` is valid for |z_i| <= R: inside that box row k can be violated by at most the bound above (resid times R times n, plus the positive part of the gap), outside it nothing is claimed. Before the certificate is verified its sign is cleaned (R1: `l_j` clamped at 0 on inequality rows, entries below 1e-12 dropped, and the cleaned vector is the one checked and stored). Chained removals are composed (R3): going through the removed rows in descending k, a support row removed later is replaced by its own composed certificate, and resid, gap and bound are recomputed against the final kept rows in plain arithmetic; `support` holds the composed certificate (no removed row in it), `direct` the certificate of the step.

**Margin (F6).** A removed row relaxes the feasible set by at most its margin, and the relaxations can add up: row k accepted through a certificate that uses a row j removed later is implied only within the composed gap `gap_k^c = gap_k + sum_j l_j gap_j^c` (not only `eps_k + l_j eps_j`), `l_j` unbounded. The LP's box may exceed `box_r` by `100 eps_k/amx_k` per variable, which does not affect the bound. The bound is exact only for eps = 0 and holds per step with a margin. The effective margin is eps plus or minus the Farkas band `1e-9 (1 + |b|)` weighted by the ray, which is why 1e-9 missed 2 of the 42 injected rows on masses4_N3 and 1e-8 finds all.

**Order (F8).** Rows are tested in index order and an accepted row is dropped before the next test: of two rows that imply each other the lower index goes and the higher stays (`dedupe_program` keeps the lowest of twins).

**What stays the same, and what does not (F4).** For exact certificates, removing implied rows leaves the feasible set, the optimal value function, the set of theta for each tight set T(theta) = {rows tight at x*(theta)} and, for strictly convex Q, x*(theta) unchanged; for accepted certificates this holds up to the reported bound (mpQP: the 63 of the 68 first-version problems whose files are in the repository have a Q; di_N12 to di_N30 are double-integrator MPC programs like the other di_*; none is an mpLP; for an mpLP or a dual-degenerate QP the value function is unchanged but x* may be another optimal vertex). Row k is tight exactly where `sum l_j b_j = b_k` and the support of `l` is tight, so T'(theta) = T(theta) minus {k}, and the map `S' to S' union {k : supp l_k subseteq S'}` is a bijection between the sets of theta of the two problems, provided the theta rows (`A_t`) are in the tight sets or theta is in the interior of Theta. Solvers however report bases, not tight sets. Where T(theta) is dependent the original problem has several bases for one tight-set region, and mplcp reports pieces, one per basis; the pieces have the same x*(theta) and differ only in which multipliers are nonzero. With `a_14 = l_2 a_2 + l_9 a_9` the bases `{2, 14}` and `{9, 14}` of pop_059 meet where `mu_2(theta)/l_2 = mu_9(theta)/l_9` (the multiplier-ratio hyperplane), not along the hyperplane of row 14, which is tight on both pieces. The reduced run reports the whole set `{2, 9}` once. So the original output refines the reduced one, never the reverse; the number of regions with and without removal, and across solvers that choose bases differently, are not comparable on such problems; x*(theta) and the union of the regions are.

Text for the user: *With implied rows removed, each region is the full set of theta with one set of tight constraints. Without removal, a region where the tight rows are dependent can be reported as several pieces, one per basis; the pieces have the same x*(theta) and differ only in which multipliers are nonzero. Counts with and without removal, and across solvers that choose bases differently, are therefore not comparable on such problems; x*(theta) and the union of the regions are.*

**Labels.** The reduced run reports sets in the numbering of the kept rows (`kept` map). The label rule is `S' = (S minus removed) union supp(l_k)` for every removed k in S, closed under later removals; `bench/dep_rows/compare_sets.py` applies it (the supports are printed by `tol_env::load` as `DEPSUPP`). `region_hash` prints the kept-row numbering unless `RPOPT_CANON=1` maps to the original numbering (F9). On the benchmark the removed rows are the last rows, so kept indices do not move.

**Where it belongs.** In the program preprocessing, next to `process_constraints`: one LP per row (plus the dual LP for each removed row), every solver is slowed by the rows, graph gets its base counts back. The mplcp-side alternative (treat k as a twin of the combination, as `dedupe_program` does for positive multiples) would need the closure map and a certificate per row and would leave a dependent system at `{i, j, k}` in the build. Not implemented.

**Implementation.** `src/program.rs` (`implied_rows_cert`, `implied_rows_eps`, `implied_rows`, `remove_implied_rows_eps`, `remove_implied_rows`, types `ImpliedRow`, `ImpliedRows`, `Removal`; default margin 1e-8). Examples `region_hash`, `alg_time`, `gap_ledger`, `walk_scale`, `lp_census` load through `examples/support/tol_env.rs::load`, which calls the removal when `RPOPT_DEP_ROWS=1` (margin `RPOPT_DEP_EPS`) and prints `DEPROWS ...` and `DEPSUPP ...` on stderr; `gap_ledger` and `walk_scale` call `from_json_file_tol(path, true, Tolerances::default())`, the same chain as before, and `dep_rows.rs` ignores `RPOPT_TOL` (F10). The library reads no environment variable and no constructor calls the removal. Cost: O(m^2 n) copying, fine to a few thousand rows (F11).

**Tests (F2).** `tests/dep_rows.rs`, 11 tests, run on Negishi (1 CPU, 0.00 s): exact twin after scaling (the lower index goes); near-twins at 1e-10, 5e-9 (inside the margin) and 1e-6 (outside; the looser row goes, never both); three rows implying each other (two go, one stays); `A_i + A_j` with b and F summed (removed, certificate support `{i, j}`, residual and bound verified), and the same lowered by 1e-6 (kept); a row implied only with the help of an `A_t` row (removed) and with that row deleted (kept); implied at one theta only (kept); implied through an equality row with a negative multiplier (removed; the equality row is kept, `equality_indices` correct and leading, `kept` map); a strongly redundant row; an infeasible program keeps its two contradicting rows and stays infeasible; a cut beyond 1e4 (kept, F5); end to end on a small mpQP: same x*(theta) at 19 sampled theta and the tight sets related by the label rule. **Not written:** the Undecided fixture (an LP from the lp_core stall fixtures that must keep the row); F1 is checked by the 42 undecided rows of the benchmark instead.

## 5. Gate

| check | result |
|---|---|
| detection on the 163 problems of `manifest_sets` (157 + the 6 problems of 20 and 30 parameters) and the 5 bases of the 50 walk variants, final code | 60 of the 163 have implied rows (174 rows, 1 to 12 per problem); 42 rows in 12 problems stay because their LP was undecided; 0 uncertified; none of the 5 walk bases has any; the test costs 48.8 ms in all (largest 3.8 ms, di_N30 with 122 rows) |
| problems with 0 rows removed | the program is identical, so the solve is identical; no solve repeated |
| the 60 problems with removed rows: `region_hash mplcp`, switch off against on | region counts and sorted sets identical in 58 (checked on the first-version removals for 48 problems whose removal is unchanged, and on the final code for the 12 whose removal changed; 12 of 12 identical) |
| the 2 that differ | pop_059 53 to 52 and pop_045 61 to 59 |
| pop_059, facet rows | the original's `[2, 14]` and `[9, 14]` are the two pieces of the reduced `[2, 9]` |
| point location on pop_059 and pop_045 (`examples/dep_locate.rs`, final code) | Chebyshev centre of every original region and 2 nt points at half the radius, 477 and 427 points, located in the reduced solution: not found 0, original regions split over several reduced regions 0, x* differing 0 (1e-6 relative); one reduced region holds two original regions in each |
| pop_028, final code | no removal (5 undecided); 82,118 regions both ways; 602 sampled regions, 10,234 points, not found 0, split 0, x* differs 0 (trivial: the programs are identical) |
| the 50 walk variants | the variants act on the loaded program; their 5 bases have no implied rows, so the variants are identical with the switch on |
| injected problems | sorted sets of base (off), base (on) and combo1 (on) identical on all 5; `region_hash` identical on pop_014, pop_021, rand_t8, masses4_N3; pop_009 combo1 has two more theta rows. Regions with the fix 19 / 63 / 679 / 8,737 / 2,954 (without it 20 / 66 / 1,014 / 21,441 / 3,469) |
| paired timing | section 1 and section 7 |

`LFREE` (a hash of the law and normalised facet rows) differed on 21 of the 68 first-version problems even where the sets were identical (the facet rows of a region include the removed constraints that touch it in a lower-dimensional face); it was not used as a criterion.

## 6. Reason-1 walks on pop_059 and pop_045 (the question of the two-row facets)

One cold solve each, base and with the fix. `lp_census --pair` counters (refusals of the rank-1 enumeration by reason) and callgrind (`region_hash`, profiling build, instructions of the whole process including the load; inclusive instructions of `solve_with_dedupe` and of `walk_one`). The binaries are from the first version of the branch; the removals on these two problems are unchanged by F1 (0 undecided).

| problem | | regions | reason-1 refusals (walks) | `solve_with_dedupe` instructions | `walk_one` instructions | walk share of the solve | process total |
|---|---|--:|--:|--:|--:|--:|--:|
| pop_059 | base | 53 | 38 | 13,437,313 | 1,508,837 | 11.2% | 16,010,854 |
| pop_059 | fix | 52 | 0 | 9,796,373 | 0 (no call) | 0 | 12,478,341 |
| pop_045 | base | 61 | 23 | 11,743,847 | 2,531,999 | 21.6% | 14,891,234 |
| pop_045 | fix | 59 | 0 | 7,339,579 | 0 (no call) | 0 | 11,057,776 |

Every reason-1 refusal disappears, and with it the walk: the two-row facets of these two problems are the implied rows (rows 14 and 15 of pop_059, rows 25 to 29 of pop_045). The solve instruction count falls by 27% (pop_059) and 37% (pop_045); the walk accounts for 1.51 M of the 3.64 M saved on pop_059 and 2.53 M of the 4.40 M on pop_045, the rest is fewer regions and facets. The sat-census shares (17.7% and 27% of the solve) count the walk's callees and its callers' setup; `walk_one` inclusive is 9.4% and 17.0% of the process here.

## 7. Paired sweep on the 68 problems with implied rows

Design (CLAUDE.md): one task per (problem, alternation), 5 alternations (3 for the three problems over 5 s, which use the pair design: tasks of two entries with 2 solves each, 6 pairs, 3 alternations), entries mplcp off, mplcp off again (A/A), mplcp on, the winner off, the winner on in shuffled order; repetitions by a calibration solve (301, 51, 7, 3, 1 timed solves for under 0.4 ms, 4 ms, 1 s, 5 s, more). The winner is the best complete-partition solver of `mplcp_goal_status_5.md` (target set) or `mplcp_goal_status_4.md` (others); 28 of the 68 problems are in neither, so they have mplcp entries only (pop_045 also graph and parametric_daqp). 379 tasks, 1 CPU, `--mem=1900M`, `--exclude=a420`, all within 10 min, none failed. pop_028 and pop_091 fit (3 alternations of pairs). The 56 problems whose removals are unchanged by F1 were timed with the first build; the 12 problems whose removals F1 changed were re-run with the final build (`sweep_rerun/`). Full table: `mplcp_dep_rows_raw/sweep_table.md`.

Summary over the 60 problems that still have a removal (mplcp on/off, within tasks): median 0.956, 57 of 60 at or below 1.0, 28 below 0.95, two above 1.02 (max 1.047), A/A median 1.000 (0.974 to 1.022). The winner on/off: median 0.964 over 35 winners. The other 8 of the 68 have no removal after F1 (pop_019, pop_028, pop_034, pop_049, pop_053, pop_075, pop_078, pop_099: the same program twice, ratios 0.986 to 1.022); over all 68 the median is 0.965 and 60 of 68 are at or below 1.0.

Per problem, the 40 with a goal-status winner (ratio = mplcp over the winner; (a) fix for mplcp only, (b) fix for both; the last column is the goal-status ratio (2) as published):

| problem | winner | regions mplcp off / on | winner regions off / on | A/A | mplcp on/off | winner on/off | base | (a) | (b) | goal status |
|---|---|---|---|--:|--:|--:|--:|--:|--:|--:|
| di_N10 | geometric | 11 / 11 | 11 / 11 | 0.994 | 0.978 | 0.978 | 0.654 | 0.637 | 0.654 | 0.674 |
| di_N12 | geometric | 11 / 11 | 11 / 11 | 1.004 | 0.973 | 0.976 | 0.659 | 0.629 | 0.652 | 0.697 |
| di_N15 | geometric | 11 / 11 | 11 / 11 | 0.996 | 0.939 | 0.969 | 0.580 | 0.543 | 0.561 | 0.58 |
| di_N20 | parametric_daqp | 11 / 11 | 11 / 11 | 1.000 | 0.910 | 0.950 | 0.484 | 0.438 | 0.470 | 0.517 |
| di_N25 | parametric_daqp | 11 / 11 | 11 / 11 | 0.997 | 1.038 | 0.964 | 0.495 | 0.511 | 0.538 | 0.489 |
| di_N30 | parametric_daqp | 11 / 11 | 11 / 11 | 1.008 | 1.047 | 0.951 | 0.522 | 0.533 | 0.550 | 0.525 |
| di_N4 | geometric | 9 / 9 | 9 / 9 | 1.000 | 0.944 | 0.961 | 0.695 | 0.651 | 0.677 | 0.677 |
| di_N6 | geometric | 11 / 11 | 11 / 11 | 1.008 | 0.969 | 0.964 | 0.658 | 0.643 | 0.663 | 0.64 |
| di_N8 | parametric_daqp | 11 / 11 | 11 / 11 | 1.000 | 0.967 | 0.966 | 0.394 | 0.379 | 0.391 | 0.385 |
| pop_001 | parametric_daqp | 3529 / 3529 | 3506 / 3506 | 0.993 | 0.977 | 1.077 | 0.015 | 0.015 | 0.014 | 0.014 |
| pop_004 | parametric_daqp | 247 / 247 | 247 / 247 | 0.993 | 0.630 | 0.627 | 0.801 | 0.507 | 0.807 | 0.799 |
| pop_008 | graph | 21295 / 21295 | 21295 / 21295 | 1.001 | 0.997 | 1.001 | 0.739 | 0.738 | 0.746 | 0.716 |
| pop_009 | parametric_daqp | 63 / 63 | 63 / 63 | 1.002 | 0.965 | 0.967 | 1.098 | 1.063 | 1.100 | 1.127 |
| pop_010 | parametric_daqp | 36 / 36 | 36 / 36 | 1.005 | 0.988 | 0.993 | 1.029 | 1.019 | 1.026 | 1.04 |
| pop_014 | parametric_daqp | 19 / 19 | 19 / 19 | 1.004 | 0.956 | 0.935 | 1.182 | 1.127 | 1.202 | 1.184 |
| pop_018 | parametric_daqp | 20800 / 20800 | 20729 / 20729 | 1.001 | 0.971 | 0.961 | 0.627 | 0.614 | 0.636 | 0.707 |
| pop_019 (re-run) | graph | 6857 / 6857 | 6842 / 6842 | 1.000 | 0.996 | 0.999 | 0.133 | 0.132 | 0.132 | 0.055 |
| pop_025 | parametric_daqp | 5441 / 5441 | 5434 / 5434 | 1.002 | 0.980 | 0.970 | 0.885 | 0.874 | 0.901 | 0.878 |
| pop_027 | parametric_daqp | 1472 / 1472 | 1472 / 1472 | 1.001 | 0.965 | 0.968 | 0.882 | 0.852 | 0.881 | 0.876 |
| pop_028 (re-run, no removal) | parametric_daqp | 82118 / 82118 | 81255 / 81255 | 1.005 | 1.004 | 1.007 | 0.849 | 0.847 | 0.859 | 0.849 |
| pop_040 | graph | 2007 / 2007 | 2007 / 2007 | 0.996 | 0.935 | 0.942 | 0.478 | 0.448 | 0.475 | 0.473 |
| pop_043 | graph | 899 / 899 | 899 / 899 | 0.999 | 0.978 | 0.976 | 0.676 | 0.662 | 0.679 | 0.708 |
| pop_046 | graph | 24 / 24 | 24 / 24 | 1.001 | 0.967 | 0.993 | 0.709 | 0.688 | 0.701 | 0.584 |
| pop_049 (re-run) | graph | 9341 / 9341 | 9340 / 9340 | 0.994 | 1.001 | 0.997 | 0.860 | 0.859 | 0.862 | 0.861 |
| pop_053 (re-run) | graph | 2441 / 2441 | 2441 / 2441 | 0.987 | 0.986 | 1.016 | 0.875 | 0.863 | 0.851 | 0.856 |
| pop_056 | parametric_daqp | 107 / 107 | 107 / 107 | 0.997 | 0.828 | 0.841 | 0.842 | 0.696 | 0.827 | 0.835 |
| pop_059 | parametric_daqp | 53 / 52 | 54 / 52 | 1.001 | 0.717 | 0.851 | 1.375 | 0.982 | 1.151 | 1.381 |
| pop_061 | parametric_daqp | 33587 / 33587 | 33403 / 33403 | 1.002 | 1.009 | 0.991 | 0.802 | 0.802 | 0.810 | 0.809 |
| pop_062 | parametric_daqp | 31727 / 31727 | 31673 / 31673 | 0.996 | 0.978 | 0.863 | 0.501 | 0.490 | 0.564 | 0.512 |
| pop_065 | combinatorial | 1089 / 1089 | 1089 / 1089 | 1.010 | 0.929 | 0.929 | 0.931 | 0.859 | 0.931 | 0.915 |
| pop_068 | parametric_daqp | 86 / 86 | 86 / 86 | 1.005 | 0.868 | 0.833 | 0.820 | 0.716 | 0.857 | 0.796 |
| pop_070 | graph | 703 / 703 | 703 / 703 | 1.017 | 0.982 | 0.995 | 0.061 | 0.060 | 0.059 | 0.06 |
| pop_075 (re-run) | graph | 119 / 119 | 119 / 119 | 0.999 | 1.000 | 1.009 | 0.850 | 0.850 | 0.835 | 0.847 |
| pop_076 | combinatorial | 15008 / 15008 | 15007 / 15007 | 0.994 | 0.978 | 0.973 | 0.778 | 0.760 | 0.781 | 0.755 |
| pop_080 | graph | 273 / 273 | 273 / 273 | 1.001 | 0.930 | 0.950 | 0.884 | 0.818 | 0.865 | 0.864 |
| pop_084 | graph | 665 / 665 | 665 / 665 | 1.000 | 0.987 | 0.993 | 0.793 | 0.782 | 0.788 | 0.9 |
| pop_085 | parametric_daqp | 121 / 121 | 121 / 121 | 1.004 | 0.821 | 0.786 | 0.844 | 0.693 | 0.883 | 0.861 |
| pop_091 | parametric_daqp | 145023 / 145023 | 144484 / 144485 | 1.003 | 0.937 | 0.915 | 0.766 | 0.720 | 0.780 | 0.794 |
| pop_096 | combinatorial_graph | 258 / 258 | 258 / 258 | 0.997 | 0.954 | 0.766 | 0.480 | 0.458 | 0.597 | 0.516 |
| pop_098 | combinatorial_graph | 269 / 269 | 269 / 269 | 1.014 | 0.916 | 0.928 | 0.900 | 0.824 | 0.885 | 0.93 |

The 28 problems without a goal-status winner (mplcp on/off): pop_003 0.881, pop_013 0.988, pop_015 0.994, pop_020 0.870, pop_022 0.913, pop_026 0.769, pop_029 0.975, pop_034 1.022 (no removal after F1), pop_035 0.979, pop_038 0.976, pop_044 0.956, pop_045 0.604, pop_055 0.958, pop_058 0.838, pop_063 0.865, pop_066 0.758, pop_067 0.818, pop_071 0.944, pop_072 0.938, pop_078 1.005 (no removal after F1), pop_082 0.983, pop_087 0.990, pop_089 0.923, pop_092 0.932, pop_093 0.959, pop_094 0.896, pop_099 1.001 (no removal after F1), pop_100 0.938; values in `sweep_table.md` (the re-run ones are from the final build). pop_045 with the three solvers: mplcp 1.69 to 1.01 ms (61 to 59 regions), graph 1.72 to 1.44 (61 to 59), parametric_daqp 2.65 to 2.07 (62 to 59).

**Standing against complete partitions** (ratio (2), the 111 problems of the goal-status standing; the 40 problems of the sweep are replaced, the 71 others keep their published ratio; the published column is computed from the tables of `mplcp_goal_status_4.md` and `_5.md`):

| | at or below 1 | above 1.07 |
|---|--:|--:|
| goal status as published | 100 of 111 | 8 |
| sweep, both off (re-measured) | 100 of 111 | 8 |
| (a) fix for mplcp only | 101 of 111 | 6 |
| (b) fix for both | 100 of 111 | 8 |

(a) moves pop_059 from 1.375 to 0.982 and brings pop_009 (1.098 to 1.063) and pop_014 (1.182 to 1.127) down; they stay above 1. Under (b) the winner gains as much (parametric_daqp on pop_059 0.851, pop_014 0.935), so the standing does not move: pop_059 1.151, pop_014 1.202, pop_009 1.100, pop_010 1.026.

**Do the winner's region counts coarsen the same way?** pop_059: parametric_daqp 54 to 52 regions (mplcp 53 to 52), so yes and both end at 52. pop_045: graph 61 to 59, parametric_daqp 62 to 59, mplcp 61 to 59: yes. pop_028: after F1 nothing is removed, so there is nothing to coarsen (the first-version run had parametric_daqp 81,255 to 81,254 and mplcp 82,118 to 82,116 on removals that F1 now refuses). parametric_daqp's counts differ from mplcp's by 1 to 2 regions at base on all three, so a count match with another solver is not a correctness criterion.

## 5b. Gate after Review 2 (R1 to R3)

Final code (`dep-rows-r2`), Negishi, `region_hash mplcp` switch off against on, the 60 problems with removals (120 one-CPU tasks, none over 10 min): region counts and sorted sets identical in 58, pop_059 (53 to 52) and pop_045 (61 to 59) differ as before; the number of removed rows per problem is the same as in the earlier gate (174 rows, 0 uncertified; 9 rows undecided in these 60); `compare_sets.py` with the composed certificates: label rule equal on 60 of 60. The composed recomputation only reports (it rejects no row) and the sign clean-up rejected none, so the removed rows are the same and no timing was repeated. `tests/dep_rows.rs` (12 tests) and the lib tests pass (gate profile).

## 8. What is not settled

* **Default on or off.** The user decides: switching on changes two published region counts (pop_059, pop_045) and gives the pieces-merged version of those regions; it removes implied rows from 60 of 163 programs. mplcp becomes up to 40% faster on some problems (pop_045, pop_004 0.63, pop_059 0.72) and the standing moves by one problem (pop_059) for mplcp alone.
* **`A_t` rows.** A combination row with a vanishing x-part is moved to `A_t` at load and is not removed; removing implied `A_t` rows would also renumber `omega_set`. pop_009 combo1 shows the cost (22%).
* **Equality rows** are never removed and enter the test as equalities; whether any of the 163 problems has equality rows was not checked, so that path is exercised only by the unit test.
* Only `lambda = (1, 1)` sums were injected; the test is general.
* The Undecided fixture test is not written: it needs a solver-side hook (section 4). The sign clean-up of the certificate (R1) is not reachable from a test either, since the dual LP honours the sign constraint on the fixtures.
* The gate binaries of the first version had default margin 1e-9 with `RPOPT_DEP_EPS=1e-8` set in every task; the committed default is 1e-8. Detection, the 12-problem gate, the point-location runs and the sweep re-run used the final code.
* Walks on the injected problems were not split by refusal reason; the other solvers' active sets were not dumped.
