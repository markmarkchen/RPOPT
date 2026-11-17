# masses4_N5

Solve 125.2 s (fb_diag build, gate profile), 68286 regions, 111291 candidate builds (68285 built, 43006 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 111291 | 111829 | 89.29% |
| built | 68285 | 66453 | 53.06% |
| no region | 43006 | 45376 | 36.23% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 28532 | 23657 | 4875 | 17.1% | 2687 | 2.15% | 551 |
| Case-1 basis only | 14264 | 2461 | 11803 | 82.7% | 15053 | 12.02% | 1275 |
| rank-1 member | 67551 | 42049 | 25502 | 37.8% | 27181 | 21.70% | 1066 |
| layer-1 fallback member | 358 | 99 | 259 | 72.3% | 407 | 0.33% | 1572 |
| walk leaf | 584 | 19 | 565 | 96.7% | 47 | 0.04% | 83 |
| Across probe | 2 | 0 | 2 | 100.0% | 0 | 0.00% | 95 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 27027 | 26192 | 20.91% | 4954 | 969 |
| Singular | 5996 | 8394 | 6.70% | 5620 | 1400 |
| Thin (final) | 9387 | 6563 | 5.24% | 0 | 699 |
| Undecided | 306 | 2540 | 2.03% | 306 | 8299 |
| memo skip | 234 | 1595 | 1.27% | 0 | 6816 |
| release: margin refusal | 10 | 8 | 0.01% | 0 | 754 |
| retry refused by the margin check | 46 | 86 | 0.07% | 46 | 1867 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| built, refused later (tightness guard, margin check, release) | 209 | 309 | 0.25% |
| cold LP gave no point | 3810 | 5423 | 4.33% |
| cold radius <= 1e-8 | 32991 | 31251 | 24.95% |
| singular law | 5996 | 8394 | 6.70% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 346 | 0.76% | 0.28% |
| start-point LP (no hint) | 3 | 0.01% | 0.00% |
| warm Chebyshev LP | 19320 | 42.58% | 15.43% |
| cold Chebyshev LP | 23047 | 50.79% | 18.40% |
| rest of build_region (clip, redundancy, QP guard inside) | 285 | 0.63% | 0.23% |
| rest of build_cand (tableau law, margin check, release checks) | 2375 | 5.23% | 1.90% |

Built candidates for comparison: warm LP 10035 ms, cold LP 337 ms of 66453 ms.

## Table 4: calls refused at the Chebyshev stage (47936 calls, warm+cold 42367 ms = 33.83% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 4875 | 1721 | 1.37% |
| Case-1 toggle | active set | retry | 3242 | 682 | 0.54% |
| Case-1 basis only | tableau | first | 11801 | 12952 | 10.34% |
| Case-1 basis only | active set | retry | 681 | 1274 | 1.02% |
| rank-1 member | tableau | first | 25476 | 23332 | 18.63% |
| rank-1 member | active set | retry | 1166 | 2009 | 1.60% |
| layer-1 fallback member | tableau | first | 259 | 354 | 0.28% |
| layer-1 fallback member | active set | retry | 19 | 26 | 0.02% |
| walk leaf | tableau | first | 217 | 9 | 0.01% |
| walk leaf | active set | retry | 198 | 7 | 0.01% |
| Across probe | tableau | first | 2 | 0 | 0.00% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 13549 | 5992 | 4.78% |
| has the facet row itself only | 1 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 33869 | 36343 | 29.02% |
| neither | 517 | 32 | 0.03% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 20935 | 28465 | 22.73% |
| pair, bound in (1e-8, 1e-6] | 18405 | 12196 | 9.74% |
| pair, bound in (1e-6, 1e-3] | 6290 | 1573 | 1.26% |
| pair, bound above 1e-3 or no box | 2306 | 132 | 0.11% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 729 | 1777 | 4985 | 13824 | 16661 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 11 | 192 | 3845 | 5135 |
| <= 1e-3 | 0 | 0 | 0 | 2 | 679 |

Of the 20935 calls with a certifying pair, 12455 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 36636 | 17193 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 9395 | 939 | 0.75% |
| warm undecided; cold built | 207 | 183 | 0.15% |
| warm undecided; cold refused | 1284 | 2718 | 2.17% |
| warm verified r <= 1e-8; cold no point | 1278 | 6962 | 5.56% |
| warm verified r <= 1e-8; cold other class | 4016 | 1794 | 1.43% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 90 | 30 | 0.02% |
| warm verified r <= 1e-8; cold same class | 31552 | 10758 | 8.59% |

|log10(warm r / cold r)| over 31813 flat calls with both radii positive: median 0.00, 90th percentile 0.85, max 16.44.
Warm radius exactly 0 (verified): 865 calls.
Refused calls with a cold LP (47525): median warm LP 50 us, median cold LP 60 us; mean warm 408 us, mean cold 488 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 2624 (1172 ms) | 2481 (1013 ms) | 46 (7 ms) | 77 (29 ms) | 42 (52 ms) | 363 (2104 ms) |
| warm B [1e-12, 1e-9) | 1341 (689 ms) | 19609 (6438 ms) | 64 (29 ms) | 0 (0 ms) | 47 (42 ms) | 690 (3896 ms) |
| warm C [1e-9, 1e-8] | 53 (42 ms) | 31 (16 ms) | 9319 (3147 ms) | 13 (1 ms) | 0 (0 ms) | 136 (867 ms) |
| warm undecided or no radius | 228 (204 ms) | 627 (395 ms) | 92 (91 ms) | 207 (183 ms) | 14 (15 ms) | 323 (2014 ms) |
| warm proved infeasible | 53 (21 ms) | 75 (13 ms) | 0 (0 ms) | 0 (0 ms) | 9242 (792 ms) | 25 (114 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 3656 | 125 | 0.10% |
| 50 to 200 us | 34536 | 3821 | 3.05% |
| 0.2 to 1 ms | 2394 | 635 | 0.51% |
| 1 to 5 ms | 4825 | 17385 | 13.88% |
| 5 ms or more | 2525 | 20401 | 16.29% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 9345 | 1606 | 1.28% |
| undecided | 1518 | 11656 | 9.31% |
| radius A | 4291 | 4992 | 3.99% |
| radius B | 22823 | 17819 | 14.23% |
| radius C | 9522 | 6269 | 5.01% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 68289.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 30 | -1.310e-8 |
| facet pair bound <= 1e-8 | 0 | 1.000e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 12344 | |
| facet pair bound <= 1e-7 | 4626 | |

On the refused calls: facet pair bound <= 1e-8 fires on 21537 of 47936 (30139 ms warm+cold, 24.06% of the solve); the general pair bound on 20935 (28465 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 62 | 88 | 0.07% |
| Case-1 toggle (active set) | 5 | 18 | 0.01% |
| Case-1 basis only (tableau) | 7207 | 10321 | 8.24% |
| Case-1 basis only (active set) | 496 | 1134 | 0.91% |
| rank-1 member (tableau) | 12832 | 16705 | 13.34% |
| rank-1 member (active set) | 774 | 1628 | 1.30% |
| layer-1 fallback member (tableau) | 151 | 233 | 0.19% |
| layer-1 fallback member (active set) | 9 | 11 | 0.01% |
| walk leaf (tableau) | 1 | 0 | 0.00% |

Facet-pair scan: mean 4.15 us per analysed call, so 507 ms (0.41%) on all 122248 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 30139 ms + cold-skip on the rest 5154 ms = 35292 ms (28.18%); cold-skip alone (same-class rule) 11602 ms (9.26%); general pair test alone 28465 ms (22.73%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 47936 analysed calls: mean 30.5 us per call at 105 rows on average (all pairs, no early exit); 122248 build_region calls in all, so the test on every call would cost 3729 ms (2.98%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 2608 | 2.08% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 25858 | 20.65% | of which cold radius >= 1e-12 (final refusal, no retry): 13312 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 90 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 24736 | 19.75% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 17720 | 14.15% | calls where warm said flat and cold found radius above 1e-8: 90; calls with a different class: 4016 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 19320 | 15.43% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 23047 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 2687 | 2.15% | 4875 no-region candidates |
| (d) drop generator `Case-1 basis only` | 15053 | 12.02% | 11803 no-region candidates |
| (d) drop generator `rank-1 member` | 27181 | 21.70% | 25502 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 407 | 0.33% | 259 no-region candidates |
| (d) drop generator `walk leaf` | 47 | 0.04% | 565 no-region candidates |
| (d) drop generator `Across probe` | 0 | 0.00% | 2 no-region candidates |
`lex_lemke`: 270 calls (78 returned a basis, 192 none), 1506 ms = 1.20% of the solve, 5579 us per call.

walk_stats: cycle stop 2, probe failed 234.
| (d') drop candidates whose rows contain both the facet row and its opposite | 36343 | 29.02% | decided from the rows without a build |
