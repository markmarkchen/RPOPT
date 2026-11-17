# masses4_N5

Solve 165.8 s (fb_diag build, gate profile), 68286 regions, 119625 candidate builds (68285 built, 51340 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 119625 | 90446 | 54.57% |
| built | 68285 | 69514 | 41.94% |
| no region | 51340 | 20932 | 12.63% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 33729 | 23875 | 9854 | 29.2% | 6636 | 4.00% | 673 |
| Case-1 basis only | 15351 | 2566 | 12785 | 83.3% | 4230 | 2.55% | 331 |
| rank-1 member | 65902 | 41089 | 24813 | 37.7% | 9106 | 5.49% | 367 |
| layer-1 fallback member | 295 | 79 | 216 | 73.2% | 121 | 0.07% | 562 |
| walk leaf | 3867 | 350 | 3517 | 90.9% | 770 | 0.46% | 219 |
| Across probe | 481 | 326 | 155 | 32.2% | 68 | 0.04% | 442 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 26142 | 11486 | 6.93% | 15008 | 439 |
| Singular | 15220 | 1216 | 0.73% | 13266 | 80 |
| Thin (final) | 7445 | 4150 | 2.50% | 0 | 557 |
| Undecided | 2071 | 3304 | 1.99% | 2071 | 1595 |
| memo skip | 404 | 677 | 0.41% | 0 | 1675 |
| release: margin refusal | 9 | 8 | 0.00% | 0 | 857 |
| retry refused by the margin check | 49 | 93 | 0.06% | 49 | 1906 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| built, refused later (tightness guard, margin check, release) | 209 | 326 | 0.20% |
| cold LP gave no point | 9111 | 6938 | 4.19% |
| cold radius <= 1e-8 | 19194 | 11850 | 7.15% |
| singular law | 15220 | 1216 | 0.73% |
| facet-pair certificate (both LPs skipped) | 7606 | 603 | 0.36% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 464 | 2.21% | 0.28% |
| start-point LP (no hint) | 4 | 0.02% | 0.00% |
| warm Chebyshev LP | 7584 | 36.23% | 4.58% |
| cold Chebyshev LP | 9778 | 46.71% | 5.90% |
| rest of build_region (clip, redundancy, QP guard inside) | 1100 | 5.25% | 0.66% |
| rest of build_cand (tableau law, margin check, release checks) | 2003 | 9.57% | 1.21% |

Built candidates for comparison: warm LP 10058 ms, cold LP 346 ms of 69514 ms.

## Table 4: calls refused at the Chebyshev stage (38543 calls, warm+cold 17362 ms = 10.48% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 9714 | 3603 | 2.17% |
| Case-1 toggle | active set | retry | 7863 | 2304 | 1.39% |
| Case-1 basis only | tableau | first | 5134 | 3114 | 1.88% |
| Case-1 basis only | active set | retry | 412 | 301 | 0.18% |
| rank-1 member | tableau | first | 12593 | 6843 | 4.13% |
| rank-1 member | active set | retry | 387 | 439 | 0.27% |
| layer-1 fallback member | tableau | first | 84 | 83 | 0.05% |
| layer-1 fallback member | active set | retry | 10 | 14 | 0.01% |
| walk leaf | tableau | first | 1347 | 429 | 0.26% |
| walk leaf | active set | retry | 818 | 173 | 0.10% |
| Across probe | tableau | first | 147 | 44 | 0.03% |
| Across probe | active set | retry | 34 | 14 | 0.01% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 21234 | 6860 | 4.14% |
| has the facet row itself only | 53 | 21 | 0.01% |
| has both (candidate lies in the facet hyperplane) | 15739 | 10239 | 6.18% |
| neither | 1517 | 242 | 0.15% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 2493 | 1754 | 1.06% |
| pair, bound in (1e-8, 1e-6] | 19605 | 12364 | 7.46% |
| pair, bound in (1e-6, 1e-3] | 11305 | 2926 | 1.77% |
| pair, bound above 1e-3 or no box | 5140 | 319 | 0.19% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 136 | 36 | 280 | 12501 | 13001 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 3 | 69 | 4063 | 8039 |
| <= 1e-3 | 0 | 0 | 0 | 6 | 390 |

Of the 2493 calls with a certifying pair, 910 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 19851 | 2069 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 10171 | 1033 | 0.62% |
| warm undecided; cold built | 211 | 188 | 0.11% |
| warm undecided; cold refused | 8057 | 2602 | 1.57% |
| warm verified r <= 1e-8; cold no point | 312 | 1227 | 0.74% |
| warm verified r <= 1e-8; cold other class | 850 | 266 | 0.16% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 66 | 18 | 0.01% |
| warm verified r <= 1e-8; cold same class | 18743 | 4790 | 2.89% |

|log10(warm r / cold r)| over 18502 flat calls with both radii positive: median 0.00, 90th percentile 0.20, max 9.09.
Warm radius exactly 0 (verified): 132 calls.
Refused calls with a cold LP (38133): median warm LP 45 us, median cold LP 55 us; mean warm 201 us, mean cold 260 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 663 (175 ms) | 483 (114 ms) | 18 (1 ms) | 58 (18 ms) | 0 (0 ms) | 45 (148 ms) |
| warm B [1e-12, 1e-9) | 270 (111 ms) | 10682 (2648 ms) | 47 (17 ms) | 0 (0 ms) | 0 (0 ms) | 193 (690 ms) |
| warm C [1e-9, 1e-8] | 7 (11 ms) | 25 (12 ms) | 7398 (1967 ms) | 8 (1 ms) | 0 (0 ms) | 74 (388 ms) |
| warm undecided or no radius | 50 (25 ms) | 168 (69 ms) | 44 (28 ms) | 211 (188 ms) | 538 (247 ms) | 7257 (2233 ms) |
| warm proved infeasible | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 9475 (913 ms) | 696 (120 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 2243 | 91 | 0.05% |
| 50 to 200 us | 30789 | 3195 | 1.93% |
| 0.2 to 1 ms | 2389 | 636 | 0.38% |
| 1 to 5 ms | 2529 | 8931 | 5.39% |
| 5 ms or more | 593 | 4510 | 2.72% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 10013 | 1902 | 1.15% |
| undecided | 8242 | 5503 | 3.32% |
| radius A | 985 | 604 | 0.36% |
| radius B | 11358 | 5557 | 3.35% |
| radius C | 7508 | 3771 | 2.27% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 68288.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 30 | -1.310e-8 |
| facet pair bound <= 1e-8 | 0 | 1.000e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 12364 | |
| facet pair bound <= 1e-7 | 4609 | |

On the refused calls: facet pair bound <= 1e-8 fires on 631 of 38543 (669 ms warm+cold, 0.40% of the solve); the general pair bound on 2493 (1754 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 27 | 29 | 0.02% |
| Case-1 toggle (active set) | 18 | 16 | 0.01% |
| Case-1 basis only (tableau) | 185 | 252 | 0.15% |
| Case-1 basis only (active set) | 23 | 19 | 0.01% |
| rank-1 member (tableau) | 360 | 323 | 0.19% |
| rank-1 member (active set) | 17 | 30 | 0.02% |
| walk leaf (tableau) | 1 | 0 | 0.00% |

Facet-pair scan: mean 2.50 us per analysed call, so 375 ms (0.23%) on all 150050 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 669 ms + cold-skip on the rest 5443 ms = 6112 ms (3.69%); cold-skip alone (same-class rule) 5703 ms (3.44%); general pair test alone 1754 ms (1.06%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 38543 analysed calls: mean 27.2 us per call at 104 rows on average (all pairs, no early exit); 150050 build_region calls in all, so the test on every call would cost 4086 ms (2.46%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 201 | 0.12% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 1552 | 0.94% | of which cold radius >= 1e-12 (final refusal, no retry): 1120 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 12 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 0 | 0.00% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 6017 | 3.63% | calls where warm said flat and cold found radius above 1e-8: 66; calls with a different class: 850 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 7584 | 4.58% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 9778 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 6636 | 4.00% | 9854 no-region candidates |
| (d) drop generator `Case-1 basis only` | 4230 | 2.55% | 12785 no-region candidates |
| (d) drop generator `rank-1 member` | 9106 | 5.49% | 24813 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 121 | 0.07% | 216 no-region candidates |
| (d) drop generator `walk leaf` | 770 | 0.46% | 3517 no-region candidates |
| (d) drop generator `Across probe` | 68 | 0.04% | 155 no-region candidates |

Walk and probe counters (`walk_stats`): empty exit 494, budget stop 66, cycle stop 14480, probe failed 12869, probe capped 160, facet LP failed 340, probe Lemke none 8692, probe tableau refused 4177, probe lex-infeasible 0.

`lex_lemke`: 41799 calls (33107 returned a basis, 8692 none), 46731 ms = 28.19% of the solve, 1118 us per call.

| (d') drop candidates whose rows contain both the facet row and its opposite | 10239 | 6.18% | decided from the rows without a build |
