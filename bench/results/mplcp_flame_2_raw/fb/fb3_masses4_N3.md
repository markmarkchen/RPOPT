# masses4_N3

Solve 1.7 s (fb_diag build, gate profile), 2954 regions, 3893 candidate builds (2953 built, 940 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 3893 | 1455 | 84.76% |
| built | 2953 | 1324 | 77.15% |
| no region | 940 | 131 | 7.62% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 1097 | 1018 | 79 | 7.2% | 21 | 1.24% | 269 |
| Case-1 basis only | 401 | 204 | 197 | 49.1% | 25 | 1.47% | 128 |
| rank-1 member | 2383 | 1721 | 662 | 27.8% | 84 | 4.90% | 127 |
| layer-1 fallback member | 2 | 2 | 0 | 0.0% | 0 | 0.00% | 0 |
| walk leaf | 3 | 1 | 2 | 66.7% | 0 | 0.01% | 91 |
| Across probe | 7 | 7 | 0 | 0.0% | 0 | 0.00% | 0 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 565 | 72 | 4.18% | 266 | 127 |
| Singular | 103 | 2 | 0.12% | 103 | 20 |
| Thin (final) | 262 | 55 | 3.21% | 0 | 210 |
| Undecided | 8 | 2 | 0.09% | 8 | 200 |
| memo skip | 2 | 0 | 0.01% | 0 | 80 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| cold LP gave no point | 54 | 10 | 0.59% |
| cold radius <= 1e-8 | 568 | 113 | 6.56% |
| singular law | 103 | 2 | 0.12% |
| facet-pair certificate (both LPs skipped) | 215 | 6 | 0.35% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 5 | 3.94% | 0.30% |
| start-point LP (no hint) | 0 | 0.04% | 0.00% |
| warm Chebyshev LP | 43 | 33.19% | 2.53% |
| cold Chebyshev LP | 61 | 46.53% | 3.54% |
| rest of build_region (clip, redundancy, QP guard inside) | 5 | 4.16% | 0.32% |
| rest of build_cand (tableau law, margin check, release checks) | 16 | 12.13% | 0.92% |

Built candidates for comparison: warm LP 124 ms, cold LP 4 ms of 1324 ms.

## Table 4: calls refused at the Chebyshev stage (682 calls, warm+cold 104 ms = 6.07% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 76 | 14 | 0.81% |
| Case-1 toggle | active set | retry | 49 | 4 | 0.26% |
| Case-1 basis only | tableau | first | 109 | 19 | 1.11% |
| Case-1 basis only | active set | retry | 7 | 1 | 0.03% |
| rank-1 member | tableau | first | 436 | 66 | 3.84% |
| rank-1 member | active set | retry | 1 | 0 | 0.00% |
| walk leaf | tableau | first | 2 | 0 | 0.00% |
| walk leaf | active set | retry | 2 | 0 | 0.00% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 236 | 30 | 1.75% |
| has the facet row itself only | 0 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 442 | 74 | 4.32% |
| neither | 4 | 0 | 0.01% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 62 | 12 | 0.70% |
| pair, bound in (1e-8, 1e-6] | 480 | 80 | 4.68% |
| pair, bound in (1e-6, 1e-3] | 102 | 8 | 0.49% |
| pair, bound above 1e-3 or no box | 38 | 3 | 0.20% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 0 | 0 | 1 | 282 | 159 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 0 | 0 | 111 | 127 |
| <= 1e-3 | 0 | 0 | 0 | 0 | 2 |

Of the 62 calls with a certifying pair, 43 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 575 | 62 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 71 | 4 | 0.22% |
| warm undecided; cold built | 6 | 4 | 0.23% |
| warm undecided; cold refused | 40 | 2 | 0.10% |
| warm verified r <= 1e-8; cold no point | 2 | 0 | 0.00% |
| warm verified r <= 1e-8; cold other class | 4 | 0 | 0.01% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 1 | 0 | 0.01% |
| warm verified r <= 1e-8; cold same class | 565 | 55 | 3.22% |

|log10(warm r / cold r)| over 556 flat calls with both radii positive: median 0.00, 90th percentile 0.00, max 1.04.
Warm radius exactly 0 (verified): 0 calls.
Refused calls with a cold LP (682): median warm LP 30 us, median cold LP 35 us; mean warm 64 us, mean cold 89 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 12 (2 ms) | 1 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| warm B [1e-12, 1e-9) | 1 (0 ms) | 293 (24 ms) | 1 (0 ms) | 0 (0 ms) | 0 (0 ms) | 2 (0 ms) |
| warm C [1e-9, 1e-8] | 0 (0 ms) | 1 (0 ms) | 260 (28 ms) | 1 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| warm undecided or no radius | 0 (0 ms) | 5 (0 ms) | 1 (0 ms) | 6 (4 ms) | 6 (0 ms) | 28 (1 ms) |
| warm proved infeasible | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 69 (4 ms) | 2 (0 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 109 | 5 | 0.26% |
| 50 to 200 us | 545 | 40 | 2.35% |
| 0.2 to 1 ms | 1 | 0 | 0.02% |
| 1 to 5 ms | 27 | 59 | 3.44% |
| 5 ms or more | 0 | 0 | 0.00% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 75 | 6 | 0.33% |
| undecided | 32 | 2 | 0.12% |
| radius A | 13 | 3 | 0.18% |
| radius B | 300 | 46 | 2.67% |
| radius C | 262 | 47 | 2.76% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 2953.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 4 | -7.303e-9 |
| facet pair bound <= 1e-8 | 1 | 9.817e-9 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 590 | |
| facet pair bound <= 1e-7 | 191 | |

On the refused calls: facet pair bound <= 1e-8 fires on 41 of 682 (9 ms warm+cold, 0.51% of the solve); the general pair bound on 62 (12 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 3 | 4 | 0.24% |
| Case-1 basis only (tableau) | 9 | 0 | 0.03% |
| rank-1 member (tableau) | 29 | 4 | 0.24% |

Facet-pair scan: mean 1.37 us per analysed call, so 6 ms (0.34%) on all 4270 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 9 ms + cold-skip on the rest 52 ms = 60 ms (3.52%); cold-skip alone (same-class rule) 59 ms (3.43%); general pair test alone 12 ms (0.70%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 682 analysed calls: mean 12.9 us per call at 68 rows on average (all pairs, no early exit); 4270 build_region calls in all, so the test on every call would cost 55 ms (3.22%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 0 | 0.01% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 12 | 0.69% | of which cold radius >= 1e-12 (final refusal, no retry): 12 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 0 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 0 | 0.00% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 55 | 3.22% | calls where warm said flat and cold found radius above 1e-8: 1; calls with a different class: 4 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 43 | 2.53% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 61 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 21 | 1.24% | 79 no-region candidates |
| (d) drop generator `Case-1 basis only` | 25 | 1.47% | 197 no-region candidates |
| (d) drop generator `rank-1 member` | 84 | 4.90% | 662 no-region candidates |
| (d) drop generator `walk leaf` | 0 | 0.01% | 2 no-region candidates |

Walk and probe counters (`walk_stats`): empty exit 0, budget stop 0, cycle stop 109, probe failed 58, probe capped 0, facet LP failed 5, probe Lemke none 47, probe tableau refused 11, probe lex-infeasible 0.

`lex_lemke`: 327 calls (280 returned a basis, 47 none), 21 ms = 1.24% of the solve, 65 us per call.

| (d') drop candidates whose rows contain both the facet row and its opposite | 74 | 4.32% | decided from the rows without a build |
