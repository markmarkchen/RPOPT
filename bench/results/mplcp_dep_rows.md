# Rows that are combinations of other rows in mplcp (branch `dep-rows`, base main `4540efe`)

Task #123. The structure study (`mplcp_structure.md`, driver 2) found by injection that rows `A_i + A_j` (b and F summed) make mplcp slow by factors of 4 to 15. This note reproduces it, gives the census of what explodes, reads what preprocessing does with such rows, and tests one exact fix, `MpProgram::remove_implied_rows` (switch, default off, not called by any constructor). Serial, 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`, release build of the branch (the default path is unchanged: with the switch off the code is main's). Scripts, manifests and parsers: `bench/dep_rows/`; compact raw data: `bench/results/mplcp_dep_rows_raw/`.

## Answer

1. **The injection reproduces, and is worse than the study's table when measured against mplcp's own base time.** Injecting `combo1` (one combination row per original row, after twin merging 42 new rows on masses4_N3) slows mplcp by 3.6x (pop_014), 3.9x (pop_009), 14.0x (pop_021), 21.8x (rand_t8_x5_m20_s1) and 45.6x (masses4_N3) (medians of 3 to 5 paired tasks, A/A 0.998 to 1.006). The other solvers slow down too, so against the best other solver with at least 95% of mplcp's regions the ratio goes 1.12 to 5.02 (pop_021), 0.85 to 2.81 (rand_t8) and 1.05 to 14.48 (masses4_N3).
2. **What explodes is the walk and the builds of dependent sets, not the rank-1 path.** On masses4_N3 the walk goes from 120 ms to 46.7 s of a 62.5 s solve; Empty builds go from 561 to 4,063, Singular from 103 to 1,794; candidates from 3,976 to 75,705, of which 60,567 are already in Seen (duplicates of known sets). Details in section 2.
3. **Preprocessing keeps these rows.** `process_constraints` removes only strongly redundant rows (never active); a combination row is tight on the face where both parts are tight, so its test LP is feasible and the row stays. `remove_duplicate_rows` catches only positive multiples. Weak redundancy is removed only for region facets (`process_region_constraints`), not for the program. Section 3.
4. **An exact fix exists and is simple.** A row is implied when the other rows of the (x, theta) polytope imply it (LP duality: a nonnegative combination with right-hand side at most `b_k`). Removing it leaves the feasible set, x*(theta) and the critical-region partition unchanged; only the active-set labels can change. Implemented as `MpProgram::implied_rows` / `remove_implied_rows` (one feasibility LP per row, at most 2.5 ms on any of the 168 problems, 0.4 to 0.6 ms on the injected masses4_N3). It belongs in the program preprocessing, next to `process_constraints`, not in mplcp: every solver slows down and every solver gets its regions back (graph: 22/69/1017/21832/3315 regions on the injected problems, 19/63/679/8737/2891 with the fix, the base counts).
5. **Gate.** On the injected problems the fix gives the uninjected program: sorted sets identical to the uninjected solve on all 5 (region hash identical on 4; pop_009 keeps two more theta rows, below). Timing after the fix, injected over uninjected without fix: 0.954, 1.225 (pop_009), 0.994, 1.007, 0.996. The fix speeds the injected solves up by 3.7x, 3.2x, 13.7x, 21.8x, 45.7x.
6. **But the benchmark is not free of such rows: 68 of the 163 problems have at least one (216 rows).** The study's "absent" referred to zero multipliers. On those 68 the region count is equal in 65 and the sorted sets are verbatim identical in 65 (the removed rows were never in a reported set). Three problems change: pop_059 (53 to 52 regions), pop_045 (61 to 59) and pop_028 (82,118 to 82,116). For pop_059 the facet rows show why: two regions of the original run, labelled `[2, 14]` and `[9, 14]` with 14 the removed row, are the two halves of the single region `[2, 9]` of the reduced run, split along the hyperplane of row 14. The reduced run returns the true critical region. So "nothing changes" does not hold for the default path: the switch changes three published region counts, and that is why it stays off until the lead decides.
7. **Two limits.** (a) Implied rows of `A_t` (a combination row whose x-part vanishes is moved to `A_t` at load) are not removed: pop_009 combo1 keeps two such rows and runs 22% slower than the base after the fix. (b) The margin: at 1e-9 the LP tolerance missed 2 of 42 combinations on masses4_N3 (2,983 regions, not 2,954); the default is 1e-8.

## 1. Reproduction

Injection: `bench/results/mplcp_structure_raw/gen_variants.py <out> <base.json> <tag>`, variant `combo1` (rng seed 7, k = round(1.0 m) rows A_i + A_j, b and F summed; duplicates are merged at load, so the added rows are 6 (pop_014), 9 (pop_009), 15 (pop_021), 18 (rand_t8) and 42 (masses4_N3)). The base files are the processed benchmark programs.

Each cell is a median over 5 alternations (masses4_N3: 3) of paired 1-CPU tasks, two entries per task in shuffled order (`alg_time`, reps 15 / 15 / 5 / 5 / 1 timed solves after one warm-up). Ratios are computed inside a task; node and load are in the raw files.

Absolute times in ms (median over all tasks that ran the entry; "fix" is the switch on, graph shown with it too):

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

The study's base ratios (pop_021 1.42, rand_t8 1.12, masses4_N3 1.23) were measured on an older tree; on main `4540efe` they are 1.12, 0.85 and 1.05. The injected ratios match the study for masses4_N3 (14.5 against 14.9) and rand_t8 (2.8 against 3.0) and pop_021 (5.0 against 4.8). parametric_daqp returns fewer regions on masses4_N3 (2,292 of 2,954) and is excluded by the 95% rule there. Where the other solvers are far worse than mplcp (pop_009 combo1: 86 ms against 7.3 ms) their cost is the enumeration of the dependent sets (graph returns 69 regions, mplcp 66, the fix 63).

Paired ratios (A/B, median over the tasks; min to max in `mplcp_dep_rows_raw/time_pairs.md`):

| problem | A/A (base) | injection: combo1 / base (mplcp) | fix on the injected: off / on | parity: combo1+fix / base | fix on the base: on / off | graph: combo1 / combo1+fix |
|---|--:|--:|--:|--:|--:|--:|
| pop_014 | 1.006 | 3.578 | 3.748 | 0.954 | 0.955 (2 rows removed) | 4.993 |
| pop_009 | 1.003 | 3.937 | 3.190 | 1.225 | 0.972 (1 row removed) | 17.098 |
| pop_021 | 0.998 | 13.968 | 13.691 | 0.994 | 0.990 (0 removed) | 3.059 |
| rand_t8_x5_m20_s1 | 1.000 | 21.766 | 21.835 | 1.007 | 1.009 (0 removed) | 6.799 |
| masses4_N3 | 1.002 (0.891 to 1.012) | 45.592 | 45.657 | 0.996 | 0.973 (0 removed, range 0.966 to 1.001) | 3.100 |

The two benchmark rows that the fix removes on its own (pop_014: 2, pop_009: 1) make mplcp 4.5% and 2.8% faster; the rows with 0 removed show the noise (0.973 to 1.009).

## 2. Census of the explosion (mplcp, one cold solve, counter build `radius_split`)

Counters of `gap_ledger` (counts are deterministic; times are of the counter build). Full table with all five problems: `mplcp_dep_rows_raw/census_table.md`. Three of the five:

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

* **The rank-1 path does not break; it is bypassed more often.** Its exits (all known, members empty, pm empty) keep roughly their counts. What appears is a new class of facets: those with a dependent set on them (`walk_empty`, `known Case-1 toggle, not single`, `regular facet, several rows`). They are refused by the rank-1 shape check (two or more vanishing rows, as in the multirow note) and go to the walk.
* **The walk is the cost, and it mostly finds nothing.** Walk time is 709 of 1,161 ms (pop_021), 16.3 of 24.6 s (rand_t8) and 46.7 of 62.5 s (masses4_N3). Walks that end silently (no row decreasing) or by a cycle stop: 1,087 + 312 (pop_021), 9,959 + 528 (rand_t8), 15,274 + 3,062 (masses4_N3); at base none, none and 7 cycle stops.
* **Candidates are almost all duplicates.** 90% (pop_021), 95% (rand_t8) and 80% (masses4_N3) of the candidates are sets already in Seen: a dependent set `{i, j, k}` and its sub-labels `{i, k}`, `{j, k}` describe one face, so each is reached from several neighbours. Search takes 79% (pop_021), 79% (rand_t8) and 94% (masses4_N3) of the solve against 31%, 30% and 13% at base.
* **Builds fail on the same sets.** Empty builds go from 0 to 823 (pop_021), 1 to 18,173 (rand_t8), 561 to 4,063 (masses4_N3); Singular from 0 / 0 / 103 to 168 / 256 / 1,794, and sets left undecided from 5 to 141 on masses4_N3. The study's "failed builds from 0 to about 19,000" is the rand_t8 Empty count.
* **Regions are added.** 679 to 1,014, 8,737 to 21,441, 2,954 to 3,469: the same regions under several labels or split by the lexicographic rule (section 4).
* With the fix every count of pop_021, rand_t8 and masses4_N3 equals the base count (constraints, regions, LP calls, exits, builds, walk statistics); only times differ by noise. pop_014 and pop_009 differ from their base columns because the base itself has implied rows (2 and 1) and, for pop_009, two extra theta rows (section 3).
* Not measured: `bench/dep_rows` counts exits by class, not per-facet reasons; the split of the 14,916 walks by refusal reason (1 shape, 4 z-column) was not made.

## 3. What preprocessing does with redundant rows today

(`src/program.rs`, `src/utils.rs`)

| step | removes | combination rows |
|---|---|---|
| `process_program_constraints` | rows with zero `[A, -F]` (pass 0) or zero `A` (pass 1): moved to `A_t` | a row `A_i + A_j` with `A_i = -A_j` becomes a theta row and stays in `A_t` (pop_009 combo1: 8 theta rows against 6) |
| `scale_constraints` | none, unit norm of `[A, -F]` | |
| `remove_duplicate_rows` | exact twins after scaling (positive multiples), 1e-12 relative | not caught (a different hyperplane) |
| `find_implicit_equalities` | pairs of opposite rows (`[A_i, -F_i, b_i] = -[A_j, -F_j, b_j]`) become equalities | not caught |
| `process_constraints` (PPOPT's, `post_process`) | strongly redundant rows: row i with `{row i as equality}` infeasible in the (x, theta) polytope (`find_redundant_constraints`, one `lp_feasible` per row) | kept: the face where both parts are tight is nonempty |
| `process_region_constraints` / `facet_ball_elimination` | weakly redundant rows, but only for the facet rows of a region (not the program) | not applied to the program |
| mplcp `dedupe_program` | twins (positive multiples) inside the pivoting methods, labels mapped to the lowest index | not caught |

So a weakly redundant row is detected nowhere in the program path: it is kept. The same holds for the other solvers (they use the same program), and PPOPT's `process_constraints` as ported does the same. What the other solvers report for active sets on the injected problems was not dumped; their region counts (pop_014 22, pop_009 69, pop_021 1,017, rand_t8 21,832, masses4_N3 3,315 for graph, against 19, 63, 679, 8,737, 2,891 on the base) show that they also return extra regions for the dependent sets.

## 4. The fix and its exactness

**Statement.** Let P = {(x, theta): A x <= b + F theta, A_t theta <= b_t, equalities} and let row k (an inequality of `A`) be implied by the other rows: there is `lambda >= 0` on the other rows with `[A_k, -F_k] = sum_j lambda_j [A_j, -F_j]` and `sum_j lambda_j b_j <= b_k` (Farkas; the LP "`[A_k, -F_k] z >= b_k + eps` with the other rows" is then infeasible). Then P without row k equals P.

1. The mpQP is a function of P and the objective only, so x*(theta) and the feasible set of theta are unchanged, and any dual optimal solution can be rewritten with multiplier 0 on k (move its multiplier onto the certificate rows, scaled by `lambda`).
2. Let T(theta) be the set of rows tight at x*(theta). Row k is tight exactly where `sum_j lambda_j b_j = b_k` and the rows of the certificate's support are tight (otherwise k is never tight, a strongly redundant row). So `T'(theta) = T(theta) \ {k}` and `k in T(theta)` iff `supp(lambda) subseteq T'(theta)`.
3. The critical region of the reduced problem for the set S' is `{theta : T'(theta) = S'}`; the critical region of the original problem for `S = S' union {k : supp(lambda_k) subseteq S'}` is the same set of theta. So S' to S is a bijection between the critical regions of the two problems with the same theta-sets and the same law: **the same partition**. (Rows are tested in order and an accepted row is dropped before the next test, so two rows implying each other, and chains of them, are not both removed.)
4. **Labels.** A solver that reports the reduced problem's set S' reports it in the numbering of the kept rows. Removed rows are never reported, as with twins (`dedupe_program`). The original problem's solver may report any subset of S with the same face, for instance `{i, k}` and `{j, k}` for the closure `{i, j, k}`; the label rule is `S' = (S minus removed) union supp(lambda_k)` for every removed k in S. On the benchmark the removed rows are the last rows of the programs, so the indices of kept rows do not change.
5. **Not exact: the original's partition can be finer.** For a degenerate vertex the pivoting method splits the closure region by the hyperplane of the dependent row (documented in `solve`, "lexico-feasible regions"). pop_059 shows it (section 5). The reduced run's partition is the exact critical-region partition, so the original run is a refinement of it, never the reverse.
6. **Tolerance.** The test row is `-[A_k, -F_k] z <= -(b_k + eps (1 + |b_k|))` with eps = 1e-8 (rows have unit norm). A row cutting less than eps off P is treated as implied: the feasible set grows by at most eps in that direction. At 1e-9, equal to the LP feasibility tolerance, 2 of the 42 combinations on masses4_N3 were not found (margins 1e-9, 1e-8, 1e-7, 1e-6 on the five bases and five injected programs: 1e-8, 1e-7 and 1e-6 find 42, 8, 10, 15, 18 and 42 rows on masses4_N3, pop_014, pop_009, pop_021, rand_t8 injected (the removed counts include the benchmark's own implied rows), 1e-9 finds 40 on masses4_N3 and the same on the others; the base counts are the same for all four margins).

**Where it belongs.** In the program preprocessing, as a step after `process_constraints`, not in mplcp: the cost is one LP per row (0.4 to 0.6 ms on masses4_N3's 94 rows against 1.4 s of solving), every solver is slowed by the rows (section 1, graph 3x to 17x), and graph, the only other solver run with the fix, gets its base region counts back. The mplcp-side alternative (treat `k` as a twin of the combination in the search and the build, as `dedupe_program` does for positive multiples) would need the closure map S' to S in `unreduce_regions` and a certificate per row; it removes nothing the preprocessing does not and the build would still see a dependent system at `{i, j, k}`. Not implemented.

**Implementation.** `MpProgram::implied_rows_eps(eps)`, `implied_rows()`, `remove_implied_rows_eps(eps)`, `remove_implied_rows()` in `src/program.rs` (default margin 1e-8). The examples `region_hash`, `alg_time`, `gap_ledger`, `walk_scale` load through `examples/support/tol_env.rs::load`, which calls it when `RPOPT_DEP_ROWS=1` (margin `RPOPT_DEP_EPS`) and prints `DEPROWS removed n of m ms t rows [...]`. The library reads no environment variable and no constructor calls the removal. Binaries: the timing, detection and gate runs used a build whose default margin was still 1e-9 with `RPOPT_DEP_EPS=1e-8` set in every task (the committed default is 1e-8, the only source change after that build); the final census (`gap_ledger`) was built from the committed source.

## 5. Gate

| check | result |
|---|---|
| detection on the 163 problems of `manifest_sets` (157 + the 6 problems of 20 and 30 parameters) and the 5 bases of the 50 walk variants | 68 of the 163 have implied rows (216 in all, 1 to 12 per problem; none of the 5 walk bases has any); the test costs 28.7 ms in all (largest 2.5 ms, di_N30 with 122 rows, 21% of that program's load time at most) |
| problems with 0 rows removed (95 + 5) | the program is identical, so the solve is identical; no solve repeated |
| the 68 problems with removed rows: `region_hash mplcp`, switch off against on | regions equal in 65, sorted sets verbatim identical in 65 |
| the 3 that differ | pop_059 53 to 52, pop_045 61 to 59, pop_028 82,118 to 82,116 (sets of the original run contain a removed row); pop_059 checked on the facet rows: the original's `[2, 14]` and `[9, 14]` are the two halves of the reduced `[2, 9]`, split by the hyperplane of row 14; pop_045 shows the same pattern in the sets (`[0, 10, 21, 27]` of the original against `[0, 10, 18, 21]` of the reduced run, with 27 removed) and pop_028 lists sets with the removed row 46 that the reduced run lacks; neither was checked on facet rows |
| the 50 walk variants | the variants act on the loaded program; their 5 bases have 0 implied rows, so the variants are identical with the switch on |
| injected problems: sorted sets of base (off), base (on) and combo1 (on) | identical on all 5 (md5 of the sorted set files equal); `region_hash` (rows included) identical on pop_014, pop_021, rand_t8, masses4_N3; pop_009 combo1 has two more theta rows (facet rows 662 against 634 on base with the fix) |
| injected problems: regions | 19 / 63 / 679 / 8,737 / 2,954 with the fix, equal to the base (without it 20 / 66 / 1,014 / 21,441 / 3,469) |
| paired timing, fix on injected against base, with an A/A pair | section 1; A/A 0.998 to 1.006 (masses4_N3 0.891 to 1.012 over 3 tasks) |

`LFREE` (a hash of the law and the normalised facet rows) differs on 21 of the 68 even where sets are identical: the facet rows of a region include the rows of the removed constraints that touch it in a lower-dimensional face. It was not used as a criterion.

## 6. What is not settled

* **Default on or off.** Default on changes three published region counts and gives the true critical regions there; it also removes implied rows from 68 of 163 benchmark programs (a small speed-up on pop_014 and pop_009, 4.5% and 2.8%). The timings of the 68 were not repeated (only pop_014 and pop_009 were timed with the removal on the base). Left off.
* **`A_t` rows.** A combination row with a vanishing x-part is moved to `A_t` and is not removed; removing implied `A_t` rows would also renumber `omega_set`. Not done; pop_009 combo1 shows the cost (22%).
* **Equality rows** are never removed and enter the test as equalities; whether any of the 163 problems has equality rows was not checked, so that path is not exercised by this gate.
* **Walk reasons** and the other solvers' active sets were not dumped (section 2 and 3).
* The note's `combo` injection is the only dependency type tested: sums of two rows with `lambda = (1, 1)`. The test is general (any nonnegative combination), but only these and the benchmark's rows were run.
