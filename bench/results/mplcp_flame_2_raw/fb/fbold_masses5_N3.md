# masses5_N3

Solve 10.0 s (fb_diag build, gate profile), 5273 regions, 9226 candidate builds (5272 built, 3954 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 9226 | 9231 | 92.00% |
| built | 5272 | 5966 | 59.45% |
| no region | 3954 | 3266 | 32.55% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 1124 | 1071 | 53 | 4.7% | 23 | 0.23% | 436 |
| Case-1 basis only | 961 | 238 | 723 | 75.2% | 781 | 7.79% | 1081 |
| rank-1 member | 7138 | 3961 | 3177 | 44.5% | 2461 | 24.53% | 775 |
| layer-1 fallback member | 1 | 0 | 1 | 100.0% | 0 | 0.00% | 112 |
| walk leaf | 2 | 2 | 0 | 0.0% | 0 | 0.00% | 0 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 2481 | 1851 | 18.45% | 292 | 746 |
| Singular | 409 | 405 | 4.03% | 409 | 989 |
| Thin (final) | 990 | 429 | 4.28% | 0 | 434 |
| Undecided | 26 | 331 | 3.30% | 26 | 12717 |
| memo skip | 48 | 250 | 2.50% | 0 | 5216 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| cold LP gave no point | 92 | 576 | 5.74% |
| cold radius <= 1e-8 | 3453 | 2285 | 22.78% |
| singular law | 409 | 405 | 4.03% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 23 | 0.72% | 0.23% |
| start-point LP (no hint) | 0 | 0.01% | 0.00% |
| warm Chebyshev LP | 1255 | 38.42% | 12.50% |
| cold Chebyshev LP | 1842 | 56.40% | 18.35% |
| rest of build_region (clip, redundancy, QP guard inside) | 2 | 0.06% | 0.02% |
| rest of build_cand (tableau law, margin check, release checks) | 144 | 4.40% | 1.43% |

Built candidates for comparison: warm LP 586 ms, cold LP 1 ms of 5966 ms.

## Table 4: calls refused at the Chebyshev stage (4272 calls, warm+cold 3096 ms = 30.86% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 53 | 18 | 0.18% |
| Case-1 toggle | active set | retry | 29 | 3 | 0.03% |
| Case-1 basis only | tableau | first | 723 | 652 | 6.50% |
| Case-1 basis only | active set | retry | 104 | 98 | 0.98% |
| rank-1 member | tableau | first | 3177 | 1977 | 19.70% |
| rank-1 member | active set | retry | 185 | 348 | 3.47% |
| layer-1 fallback member | tableau | first | 1 | 0 | 0.00% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 496 | 284 | 2.83% |
| has the facet row itself only | 0 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 3776 | 2813 | 28.03% |
| neither | 0 | 0 | 0.00% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 2471 | 2213 | 22.06% |
| pair, bound in (1e-8, 1e-6] | 1675 | 869 | 8.66% |
| pair, bound in (1e-6, 1e-3] | 106 | 12 | 0.12% |
| pair, bound above 1e-3 or no box | 20 | 2 | 0.02% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 86 | 467 | 799 | 1333 | 995 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 2 | 51 | 385 | 152 |
| <= 1e-3 | 0 | 0 | 0 | 0 | 2 |

Of the 2471 calls with a certifying pair, 1587 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 4005 | 2293 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 138 | 14 | 0.14% |
| warm undecided; cold built | 3 | 0 | 0.00% |
| warm undecided; cold refused | 86 | 132 | 1.32% |
| warm verified r <= 1e-8; cold no point | 162 | 777 | 7.74% |
| warm verified r <= 1e-8; cold other class | 545 | 125 | 1.24% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 4 | 0 | 0.00% |
| warm verified r <= 1e-8; cold same class | 3341 | 795 | 7.92% |

|log10(warm r / cold r)| over 3292 flat calls with both radii positive: median 0.00, 90th percentile 0.83, max 6.74.
Warm radius exactly 0 (verified): 69 calls.
Refused calls with a cold LP (4272): median warm LP 55 us, median cold LP 69 us; mean warm 294 us, mean cold 431 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 499 (141 ms) | 346 (73 ms) | 0 (0 ms) | 4 (0 ms) | 10 (10 ms) | 61 (354 ms) |
| warm B [1e-12, 1e-9) | 185 (50 ms) | 1864 (446 ms) | 9 (1 ms) | 0 (0 ms) | 13 (4 ms) | 74 (388 ms) |
| warm C [1e-9, 1e-8] | 1 (0 ms) | 4 (1 ms) | 978 (208 ms) | 0 (0 ms) | 0 (0 ms) | 4 (20 ms) |
| warm undecided or no radius | 32 (24 ms) | 34 (18 ms) | 6 (7 ms) | 3 (0 ms) | 0 (0 ms) | 14 (83 ms) |
| warm proved infeasible | 19 (8 ms) | 27 (2 ms) | 1 (0 ms) | 0 (0 ms) | 91 (4 ms) | 0 (0 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 52 | 2 | 0.02% |
| 50 to 200 us | 3281 | 393 | 3.92% |
| 0.2 to 1 ms | 408 | 112 | 1.11% |
| 1 to 5 ms | 332 | 1096 | 10.93% |
| 5 ms or more | 199 | 1493 | 14.88% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 114 | 33 | 0.33% |
| undecided | 153 | 1001 | 9.98% |
| radius A | 736 | 581 | 5.79% |
| radius B | 2275 | 1087 | 10.83% |
| radius C | 994 | 394 | 3.93% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 5272.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 3 | -6.255e-9 |
| facet pair bound <= 1e-8 | 0 | 1.025e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 1517 | |
| facet pair bound <= 1e-7 | 507 | |

On the refused calls: facet pair bound <= 1e-8 fires on 2915 of 4272 (2639 ms warm+cold, 26.30% of the solve); the general pair bound on 2471 (2213 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 4 | 4 | 0.04% |
| Case-1 toggle (active set) | 1 | 0 | 0.00% |
| Case-1 basis only (tableau) | 611 | 596 | 5.94% |
| Case-1 basis only (active set) | 97 | 97 | 0.97% |
| rank-1 member (tableau) | 2029 | 1611 | 16.06% |
| rank-1 member (active set) | 173 | 330 | 3.29% |

Facet-pair scan: mean 2.20 us per analysed call, so 22 ms (0.22%) on all 9953 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 2639 ms + cold-skip on the rest 215 ms = 2854 ms (28.45%); cold-skip alone (same-class rule) 809 ms (8.06%); general pair test alone 2213 ms (22.06%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 4272 analysed calls: mean 23.5 us per call at 85 rows on average (all pairs, no early exit); 9953 build_region calls in all, so the test on every call would cost 234 ms (2.33%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 393 | 3.91% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 1821 | 18.15% | of which cold radius >= 1e-12 (final refusal, no retry): 775 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 8 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 1979 | 19.72% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 1571 | 15.66% | calls where warm said flat and cold found radius above 1e-8: 4; calls with a different class: 545 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 1255 | 12.50% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 1842 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 23 | 0.23% | 53 no-region candidates |
| (d) drop generator `Case-1 basis only` | 781 | 7.79% | 723 no-region candidates |
| (d) drop generator `rank-1 member` | 2461 | 24.53% | 3177 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 0 | 0.00% | 1 no-region candidates |
`lex_lemke`: 3 calls (3 returned a basis, 0 none), 1 ms = 0.01% of the solve, 279 us per call.

walk_stats: cycle stop 1, probe failed 0.
| (d') drop candidates whose rows contain both the facet row and its opposite | 2813 | 28.03% | decided from the rows without a build |
