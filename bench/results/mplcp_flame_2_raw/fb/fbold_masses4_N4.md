# masses4_N4

Solve 17.4 s (fb_diag build, gate profile), 16342 regions, 24089 candidate builds (16341 built, 7748 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 24089 | 15622 | 89.97% |
| built | 16341 | 11038 | 63.57% |
| no region | 7748 | 4584 | 26.40% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 5045 | 4435 | 610 | 12.1% | 201 | 1.16% | 329 |
| Case-1 basis only | 1784 | 410 | 1374 | 77.0% | 1108 | 6.38% | 806 |
| rank-1 member | 17211 | 11479 | 5732 | 33.3% | 3250 | 18.72% | 567 |
| layer-1 fallback member | 27 | 13 | 14 | 51.9% | 24 | 0.14% | 1687 |
| walk leaf | 22 | 4 | 18 | 81.8% | 2 | 0.01% | 124 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 5090 | 2749 | 15.83% | 713 | 540 |
| Singular | 555 | 535 | 3.08% | 551 | 964 |
| Thin (final) | 2031 | 858 | 4.94% | 0 | 423 |
| Undecided | 26 | 270 | 1.55% | 26 | 10370 |
| memo skip | 38 | 162 | 0.93% | 0 | 4264 |
| release: margin refusal | 1 | 1 | 0.00% | 0 | 654 |
| retry refused by the margin check | 7 | 10 | 0.06% | 7 | 1442 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| built, refused later (tightness guard, margin check, release) | 9 | 12 | 0.07% |
| cold LP gave no point | 494 | 515 | 2.97% |
| cold radius <= 1e-8 | 6690 | 3522 | 20.28% |
| singular law | 555 | 535 | 3.08% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 53 | 1.15% | 0.30% |
| start-point LP (no hint) | 0 | 0.01% | 0.00% |
| warm Chebyshev LP | 1897 | 41.39% | 10.93% |
| cold Chebyshev LP | 2294 | 50.04% | 13.21% |
| rest of build_region (clip, redundancy, QP guard inside) | 13 | 0.29% | 0.08% |
| rest of build_cand (tableau law, margin check, release checks) | 326 | 7.11% | 1.88% |

Built candidates for comparison: warm LP 1318 ms, cold LP 18 ms of 11038 ms.

## Table 4: calls refused at the Chebyshev stage (8490 calls, warm+cold 4191 ms = 24.14% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 610 | 120 | 0.69% |
| Case-1 toggle | active set | retry | 419 | 55 | 0.32% |
| Case-1 basis only | tableau | first | 1374 | 871 | 5.02% |
| Case-1 basis only | active set | retry | 136 | 170 | 0.98% |
| rank-1 member | tableau | first | 5728 | 2776 | 15.98% |
| rank-1 member | active set | retry | 171 | 175 | 1.01% |
| layer-1 fallback member | tableau | first | 14 | 12 | 0.07% |
| layer-1 fallback member | active set | retry | 2 | 11 | 0.06% |
| walk leaf | tableau | first | 18 | 1 | 0.00% |
| walk leaf | active set | retry | 18 | 1 | 0.00% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 2062 | 547 | 3.15% |
| has the facet row itself only | 0 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 6389 | 3642 | 20.98% |
| neither | 39 | 2 | 0.01% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 3371 | 2674 | 15.40% |
| pair, bound in (1e-8, 1e-6] | 3827 | 1351 | 7.78% |
| pair, bound in (1e-6, 1e-3] | 928 | 148 | 0.85% |
| pair, bound above 1e-3 or no box | 364 | 18 | 0.11% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 61 | 314 | 903 | 2787 | 2548 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 0 | 43 | 821 | 969 |
| <= 1e-3 | 0 | 0 | 0 | 0 | 40 |

Of the 3371 calls with a certifying pair, 2090 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 7302 | 3112 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 1019 | 84 | 0.49% |
| warm undecided; cold built | 17 | 12 | 0.07% |
| warm undecided; cold refused | 141 | 207 | 1.19% |
| warm verified r <= 1e-8; cold no point | 154 | 538 | 3.10% |
| warm verified r <= 1e-8; cold other class | 737 | 159 | 0.92% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 12 | 6 | 0.04% |
| warm verified r <= 1e-8; cold same class | 6422 | 1306 | 7.52% |

|log10(warm r / cold r)| over 6472 flat calls with both radii positive: median 0.00, 90th percentile 0.73, max 7.99.
Warm radius exactly 0 (verified): 108 calls.
Refused calls with a cold LP (8473): median warm LP 42 us, median cold LP 50 us; mean warm 224 us, mean cold 271 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 453 (115 ms) | 455 (89 ms) | 5 (3 ms) | 8 (0 ms) | 8 (3 ms) | 39 (164 ms) |
| warm B [1e-12, 1e-9) | 256 (61 ms) | 3952 (761 ms) | 12 (6 ms) | 1 (0 ms) | 24 (9 ms) | 78 (341 ms) |
| warm C [1e-9, 1e-8] | 3 (0 ms) | 6 (1 ms) | 2017 (431 ms) | 3 (6 ms) | 0 (0 ms) | 5 (21 ms) |
| warm undecided or no radius | 34 (29 ms) | 73 (29 ms) | 6 (6 ms) | 17 (12 ms) | 0 (0 ms) | 28 (142 ms) |
| warm proved infeasible | 13 (1 ms) | 17 (1 ms) | 0 (0 ms) | 0 (0 ms) | 982 (52 ms) | 7 (31 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 535 | 21 | 0.12% |
| 50 to 200 us | 6885 | 668 | 3.85% |
| 0.2 to 1 ms | 134 | 34 | 0.20% |
| 1 to 5 ms | 688 | 1909 | 11.00% |
| 5 ms or more | 248 | 1559 | 8.98% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 1014 | 114 | 0.66% |
| undecided | 157 | 889 | 5.12% |
| radius A | 759 | 502 | 2.89% |
| radius B | 4503 | 1934 | 11.14% |
| radius C | 2040 | 752 | 4.33% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 16341.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 3 | -5.399e-9 |
| facet pair bound <= 1e-8 | 0 | 1.006e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 3250 | |
| facet pair bound <= 1e-7 | 1051 | |

On the refused calls: facet pair bound <= 1e-8 fires on 3580 of 8490 (2919 ms warm+cold, 16.81% of the solve); the general pair bound on 3371 (2674 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 14 | 9 | 0.05% |
| Case-1 basis only (tableau) | 862 | 720 | 4.14% |
| Case-1 basis only (active set) | 111 | 168 | 0.97% |
| rank-1 member (tableau) | 2467 | 1857 | 10.69% |
| rank-1 member (active set) | 118 | 146 | 0.84% |
| layer-1 fallback member (tableau) | 7 | 11 | 0.07% |
| layer-1 fallback member (active set) | 1 | 8 | 0.05% |

Facet-pair scan: mean 3.05 us per analysed call, so 77 ms (0.45%) on all 25386 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 2919 ms + cold-skip on the rest 616 ms = 3535 ms (20.36%); cold-skip alone (same-class rule) 1361 ms (7.84%); general pair test alone 2674 ms (15.40%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 8490 analysed calls: mean 22.0 us per call at 87 rows on average (all pairs, no early exit); 25386 build_region calls in all, so the test on every call would cost 559 ms (3.22%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 277 | 1.59% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 2398 | 13.81% | of which cold radius >= 1e-12 (final refusal, no retry): 1399 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 13 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 2115 | 12.18% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 1844 | 10.62% | calls where warm said flat and cold found radius above 1e-8: 12; calls with a different class: 737 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 1897 | 10.93% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 2294 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 201 | 1.16% | 610 no-region candidates |
| (d) drop generator `Case-1 basis only` | 1108 | 6.38% | 1374 no-region candidates |
| (d) drop generator `rank-1 member` | 3250 | 18.72% | 5732 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 24 | 0.14% | 14 no-region candidates |
| (d) drop generator `walk leaf` | 2 | 0.01% | 18 no-region candidates |
`lex_lemke`: 0 calls (0 returned a basis, 0 none), 0 ms = 0.00% of the solve, 0 us per call.

walk_stats: cycle stop 0, probe failed 0.
| (d') drop candidates whose rows contain both the facet row and its opposite | 3642 | 20.98% | decided from the rows without a build |
