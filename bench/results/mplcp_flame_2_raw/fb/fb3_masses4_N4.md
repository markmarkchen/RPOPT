# masses4_N4

Solve 17.7 s (fb_diag build, gate profile), 16343 regions, 24943 candidate builds (16342 built, 8601 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 24943 | 13730 | 77.36% |
| built | 16342 | 11596 | 65.34% |
| no region | 8601 | 2134 | 12.02% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 5689 | 4473 | 1216 | 21.4% | 550 | 3.10% | 452 |
| Case-1 basis only | 1906 | 416 | 1490 | 78.2% | 289 | 1.63% | 194 |
| rank-1 member | 17066 | 11369 | 5697 | 33.4% | 1263 | 7.11% | 222 |
| layer-1 fallback member | 27 | 12 | 15 | 55.6% | 2 | 0.01% | 104 |
| walk leaf | 209 | 35 | 174 | 83.3% | 29 | 0.16% | 165 |
| Across probe | 46 | 37 | 9 | 19.6% | 2 | 0.01% | 202 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 4793 | 1179 | 6.64% | 2474 | 246 |
| Singular | 1934 | 120 | 0.67% | 1857 | 62 |
| Thin (final) | 1628 | 559 | 3.15% | 0 | 344 |
| Undecided | 206 | 232 | 1.31% | 206 | 1125 |
| memo skip | 33 | 36 | 0.20% | 0 | 1093 |
| release: margin refusal | 1 | 1 | 0.00% | 0 | 661 |
| retry refused by the margin check | 6 | 7 | 0.04% | 6 | 1169 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| built, refused later (tightness guard, margin check, release) | 8 | 9 | 0.05% |
| cold LP gave no point | 1069 | 526 | 2.96% |
| cold radius <= 1e-8 | 4060 | 1399 | 7.89% |
| singular law | 1934 | 120 | 0.67% |
| facet-pair certificate (both LPs skipped) | 1530 | 80 | 0.45% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 62 | 2.88% | 0.35% |
| start-point LP (no hint) | 1 | 0.02% | 0.00% |
| warm Chebyshev LP | 722 | 33.82% | 4.07% |
| cold Chebyshev LP | 1011 | 47.39% | 5.70% |
| rest of build_region (clip, redundancy, QP guard inside) | 101 | 4.72% | 0.57% |
| rest of build_cand (tableau law, margin check, release checks) | 238 | 11.16% | 1.34% |

Built candidates for comparison: warm LP 1326 ms, cold LP 17 ms of 11596 ms.

## Table 4: calls refused at the Chebyshev stage (6372 calls, warm+cold 1733 ms = 9.76% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 1193 | 288 | 1.62% |
| Case-1 toggle | active set | retry | 988 | 195 | 1.10% |
| Case-1 basis only | tableau | first | 595 | 205 | 1.16% |
| Case-1 basis only | active set | retry | 69 | 21 | 0.12% |
| rank-1 member | tableau | first | 3328 | 970 | 5.46% |
| rank-1 member | active set | retry | 46 | 29 | 0.16% |
| layer-1 fallback member | tableau | first | 7 | 1 | 0.01% |
| walk leaf | tableau | first | 84 | 15 | 0.09% |
| walk leaf | active set | retry | 50 | 7 | 0.04% |
| Across probe | tableau | first | 9 | 1 | 0.00% |
| Across probe | active set | retry | 3 | 0 | 0.00% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 2999 | 582 | 3.28% |
| has the facet row itself only | 0 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 3315 | 1147 | 6.46% |
| neither | 58 | 4 | 0.02% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 435 | 197 | 1.11% |
| pair, bound in (1e-8, 1e-6] | 3823 | 1286 | 7.24% |
| pair, bound in (1e-6, 1e-3] | 1446 | 212 | 1.19% |
| pair, bound above 1e-3 or no box | 668 | 38 | 0.21% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 5 | 3 | 48 | 2331 | 1827 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 0 | 9 | 829 | 1272 |
| <= 1e-3 | 0 | 0 | 0 | 0 | 44 |

Of the 435 calls with a certifying pair, 176 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 4195 | 389 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 1246 | 92 | 0.52% |
| warm undecided; cold built | 18 | 11 | 0.06% |
| warm undecided; cold refused | 899 | 159 | 0.90% |
| warm verified r <= 1e-8; cold no point | 54 | 126 | 0.71% |
| warm verified r <= 1e-8; cold other class | 162 | 28 | 0.16% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 8 | 6 | 0.03% |
| warm verified r <= 1e-8; cold same class | 3996 | 607 | 3.42% |

|log10(warm r / cold r)| over 3949 flat calls with both radii positive: median 0.00, 90th percentile 0.09, max 4.22.
Warm radius exactly 0 (verified): 12 calls.
Refused calls with a cold LP (6357): median warm LP 39 us, median cold LP 46 us; mean warm 113 us, mean cold 159 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 132 (23 ms) | 88 (11 ms) | 3 (0 ms) | 4 (0 ms) | 0 (0 ms) | 15 (32 ms) |
| warm B [1e-12, 1e-9) | 56 (10 ms) | 2247 (293 ms) | 10 (6 ms) | 1 (0 ms) | 0 (0 ms) | 35 (78 ms) |
| warm C [1e-9, 1e-8] | 0 (0 ms) | 5 (1 ms) | 1617 (290 ms) | 3 (6 ms) | 0 (0 ms) | 4 (16 ms) |
| warm undecided or no radius | 12 (1 ms) | 22 (1 ms) | 3 (3 ms) | 18 (11 ms) | 72 (19 ms) | 790 (135 ms) |
| warm proved infeasible | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 1175 (84 ms) | 71 (8 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 474 | 20 | 0.11% |
| 50 to 200 us | 5367 | 500 | 2.82% |
| 0.2 to 1 ms | 164 | 42 | 0.23% |
| 1 to 5 ms | 311 | 858 | 4.84% |
| 5 ms or more | 56 | 313 | 1.76% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 1247 | 189 | 1.06% |
| undecided | 915 | 392 | 2.21% |
| radius A | 200 | 66 | 0.37% |
| radius B | 2362 | 601 | 3.38% |
| radius C | 1633 | 485 | 2.73% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 16342.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 3 | -5.399e-9 |
| facet pair bound <= 1e-8 | 0 | 1.006e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 3281 | |
| facet pair bound <= 1e-7 | 1044 | |

On the refused calls: facet pair bound <= 1e-8 fires on 133 of 6372 (94 ms warm+cold, 0.53% of the solve); the general pair bound on 435 (197 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 4 | 3 | 0.02% |
| Case-1 toggle (active set) | 1 | 0 | 0.00% |
| Case-1 basis only (tableau) | 25 | 27 | 0.15% |
| Case-1 basis only (active set) | 4 | 6 | 0.03% |
| rank-1 member (tableau) | 97 | 56 | 0.31% |
| rank-1 member (active set) | 2 | 3 | 0.02% |

Facet-pair scan: mean 1.88 us per analysed call, so 55 ms (0.31%) on all 29486 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 94 ms + cold-skip on the rest 657 ms = 751 ms (4.23%); cold-skip alone (same-class rule) 690 ms (3.89%); general pair test alone 197 ms (1.11%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 6372 analysed calls: mean 20.6 us per call at 86 rows on average (all pairs, no early exit); 29486 build_region calls in all, so the test on every call would cost 607 ms (3.42%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 14 | 0.08% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 183 | 1.03% | of which cold radius >= 1e-12 (final refusal, no retry): 132 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 2 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 0 | 0.00% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 732 | 4.13% | calls where warm said flat and cold found radius above 1e-8: 8; calls with a different class: 162 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 722 | 4.07% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 1011 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 550 | 3.10% | 1216 no-region candidates |
| (d) drop generator `Case-1 basis only` | 289 | 1.63% | 1490 no-region candidates |
| (d) drop generator `rank-1 member` | 1263 | 7.11% | 5697 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 2 | 0.01% | 15 no-region candidates |
| (d) drop generator `walk leaf` | 29 | 0.16% | 174 no-region candidates |
| (d) drop generator `Across probe` | 2 | 0.01% | 9 no-region candidates |

Walk and probe counters (`walk_stats`): empty exit 2, budget stop 1, cycle stop 1364, probe failed 1119, probe capped 0, facet LP failed 78, probe Lemke none 831, probe tableau refused 288, probe lex-infeasible 0.

`lex_lemke`: 4017 calls (3186 returned a basis, 831 none), 1903 ms = 10.72% of the solve, 474 us per call.

| (d') drop candidates whose rows contain both the facet row and its opposite | 1147 | 6.46% | decided from the rows without a build |
