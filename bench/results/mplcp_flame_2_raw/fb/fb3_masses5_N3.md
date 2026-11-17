# masses5_N3

Solve 8.7 s (fb_diag build, gate profile), 5273 regions, 9309 candidate builds (5272 built, 4037 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 9309 | 6689 | 76.76% |
| built | 5272 | 6014 | 69.02% |
| no region | 4037 | 675 | 7.74% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 1178 | 1061 | 117 | 9.9% | 60 | 0.68% | 510 |
| Case-1 basis only | 993 | 238 | 755 | 76.0% | 88 | 1.01% | 117 |
| rank-1 member | 7111 | 3962 | 3149 | 44.3% | 524 | 6.01% | 166 |
| layer-1 fallback member | 1 | 0 | 1 | 100.0% | 0 | 0.00% | 111 |
| walk leaf | 21 | 6 | 15 | 71.4% | 3 | 0.04% | 207 |
| Across probe | 5 | 5 | 0 | 0.0% | 0 | 0.00% | 0 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 1932 | 320 | 3.67% | 1237 | 166 |
| Singular | 1425 | 30 | 0.35% | 1423 | 21 |
| Thin (final) | 636 | 258 | 2.96% | 0 | 405 |
| Undecided | 40 | 50 | 0.58% | 40 | 1262 |
| memo skip | 4 | 17 | 0.19% | 0 | 4163 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| cold LP gave no point | 97 | 80 | 0.92% |
| cold radius <= 1e-8 | 1362 | 525 | 6.03% |
| singular law | 1425 | 30 | 0.35% |
| facet-pair certificate (both LPs skipped) | 1153 | 39 | 0.45% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 29 | 4.35% | 0.34% |
| start-point LP (no hint) | 0 | 0.05% | 0.00% |
| warm Chebyshev LP | 227 | 33.60% | 2.60% |
| cold Chebyshev LP | 318 | 47.19% | 3.65% |
| rest of build_region (clip, redundancy, QP guard inside) | 30 | 4.47% | 0.35% |
| rest of build_cand (tableau law, margin check, release checks) | 70 | 10.34% | 0.80% |

Built candidates for comparison: warm LP 589 ms, cold LP 4 ms of 6014 ms.

## Table 4: calls refused at the Chebyshev stage (1594 calls, warm+cold 545 ms = 6.26% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 111 | 36 | 0.41% |
| Case-1 toggle | active set | retry | 89 | 18 | 0.20% |
| Case-1 basis only | tableau | first | 131 | 63 | 0.72% |
| Case-1 basis only | active set | retry | 14 | 5 | 0.06% |
| rank-1 member | tableau | first | 1217 | 403 | 4.63% |
| rank-1 member | active set | retry | 15 | 18 | 0.21% |
| layer-1 fallback member | tableau | first | 1 | 0 | 0.00% |
| walk leaf | tableau | first | 10 | 2 | 0.02% |
| walk leaf | active set | retry | 6 | 1 | 0.01% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 439 | 130 | 1.50% |
| has the facet row itself only | 0 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 1155 | 415 | 4.76% |
| neither | 0 | 0 | 0.00% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 152 | 76 | 0.87% |
| pair, bound in (1e-8, 1e-6] | 1272 | 451 | 5.18% |
| pair, bound in (1e-6, 1e-3] | 120 | 14 | 0.16% |
| pair, bound above 1e-3 or no box | 50 | 4 | 0.04% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 0 | 3 | 25 | 821 | 234 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 2 | 0 | 334 | 173 |
| <= 1e-3 | 0 | 0 | 0 | 0 | 2 |

Of the 152 calls with a certifying pair, 74 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 1390 | 148 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 96 | 12 | 0.13% |
| warm undecided; cold built | 4 | 4 | 0.04% |
| warm undecided; cold refused | 102 | 21 | 0.25% |
| warm verified r <= 1e-8; cold no point | 19 | 47 | 0.53% |
| warm verified r <= 1e-8; cold other class | 23 | 2 | 0.02% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 2 | 0 | 0.00% |
| warm verified r <= 1e-8; cold same class | 1354 | 237 | 2.72% |

|log10(warm r / cold r)| over 1327 flat calls with both radii positive: median 0.00, 90th percentile 0.02, max 1.87.
Warm radius exactly 0 (verified): 3 calls.
Refused calls with a cold LP (1594): median warm LP 54 us, median cold LP 68 us; mean warm 142 us, mean cold 200 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 36 (10 ms) | 11 (1 ms) | 0 (0 ms) | 2 (0 ms) | 0 (0 ms) | 7 (19 ms) |
| warm B [1e-12, 1e-9) | 8 (1 ms) | 691 (111 ms) | 3 (0 ms) | 0 (0 ms) | 0 (0 ms) | 11 (22 ms) |
| warm C [1e-9, 1e-8] | 0 (0 ms) | 1 (0 ms) | 627 (116 ms) | 0 (0 ms) | 0 (0 ms) | 1 (6 ms) |
| warm undecided or no radius | 3 (3 ms) | 3 (0 ms) | 7 (7 ms) | 4 (4 ms) | 4 (0 ms) | 85 (11 ms) |
| warm proved infeasible | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 84 (8 ms) | 12 (4 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 5 | 0 | 0.00% |
| 50 to 200 us | 1333 | 161 | 1.85% |
| 0.2 to 1 ms | 168 | 44 | 0.50% |
| 1 to 5 ms | 72 | 233 | 2.67% |
| 5 ms or more | 16 | 107 | 1.23% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 88 | 12 | 0.14% |
| undecided | 116 | 86 | 0.99% |
| radius A | 47 | 23 | 0.26% |
| radius B | 706 | 193 | 2.22% |
| radius C | 637 | 231 | 2.65% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 5272.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 3 | -6.255e-9 |
| facet pair bound <= 1e-8 | 0 | 1.025e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 1525 | |
| facet pair bound <= 1e-7 | 507 | |

On the refused calls: facet pair bound <= 1e-8 fires on 96 of 1594 (52 ms warm+cold, 0.60% of the solve); the general pair bound on 152 (76 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 2 | 0 | 0.00% |
| Case-1 basis only (tableau) | 12 | 8 | 0.09% |
| rank-1 member (tableau) | 78 | 40 | 0.46% |
| rank-1 member (active set) | 4 | 4 | 0.05% |

Facet-pair scan: mean 1.81 us per analysed call, so 22 ms (0.25%) on all 12009 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 52 ms + cold-skip on the rest 228 ms = 281 ms (3.22%); cold-skip alone (same-class rule) 244 ms (2.81%); general pair test alone 76 ms (0.87%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 1594 analysed calls: mean 21.5 us per call at 84 rows on average (all pairs, no early exit); 12009 build_region calls in all, so the test on every call would cost 258 ms (2.96%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 0 | 0.01% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 76 | 0.87% | of which cold radius >= 1e-12 (final refusal, no retry): 55 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 1 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 0 | 0.00% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 283 | 3.25% | calls where warm said flat and cold found radius above 1e-8: 2; calls with a different class: 23 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 227 | 2.60% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 318 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 60 | 0.68% | 117 no-region candidates |
| (d) drop generator `Case-1 basis only` | 88 | 1.01% | 755 no-region candidates |
| (d) drop generator `rank-1 member` | 524 | 6.01% | 3149 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 0 | 0.00% | 1 no-region candidates |
| (d) drop generator `walk leaf` | 3 | 0.04% | 15 no-region candidates |

Walk and probe counters (`walk_stats`): empty exit 0, budget stop 0, cycle stop 476, probe failed 368, probe capped 0, facet LP failed 84, probe Lemke none 285, probe tableau refused 83, probe lex-infeasible 0.

`lex_lemke`: 1428 calls (1143 returned a basis, 285 none), 1099 ms = 12.61% of the solve, 769 us per call.

| (d') drop candidates whose rows contain both the facet row and its opposite | 415 | 4.76% | decided from the rows without a build |
