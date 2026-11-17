# masses5_N4

Solve 181.9 s (fb_diag build, gate profile), 44263 regions, 100590 candidate builds (44262 built, 56328 with no region).

| | candidates | ms | share of solve |
|---|---:|---:|---:|
| all `build_cand` calls | 100590 | 108557 | 59.68% |
| built | 44262 | 87265 | 47.98% |
| no region | 56328 | 21292 | 11.71% |

## Table 1: candidates by generator

| generator | candidates | built | no region | refusal rate | no-region ms | share of solve | us per refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 16379 | 12010 | 4369 | 26.7% | 5090 | 2.80% | 1165 |
| Case-1 basis only | 17169 | 1662 | 15507 | 90.3% | 4618 | 2.54% | 298 |
| rank-1 member | 65153 | 30241 | 34912 | 53.6% | 10924 | 6.01% | 313 |
| layer-1 fallback member | 111 | 15 | 96 | 86.5% | 73 | 0.04% | 756 |
| walk leaf | 1428 | 195 | 1233 | 86.3% | 476 | 0.26% | 386 |
| Across probe | 350 | 139 | 211 | 60.3% | 111 | 0.06% | 526 |

## Table 2: no-region candidates by final outcome

| outcome | count | ms | share of solve | retried | us per candidate |
|---|---:|---:|---:|---:|---:|
| Empty | 23749 | 10457 | 5.75% | 14467 | 440 |
| Singular | 23558 | 1582 | 0.87% | 20229 | 67 |
| Thin (final) | 7079 | 4706 | 2.59% | 0 | 665 |
| Undecided | 1639 | 3662 | 2.01% | 1639 | 2234 |
| memo skip | 297 | 873 | 0.48% | 0 | 2940 |
| release: margin refusal | 3 | 4 | 0.00% | 0 | 1245 |
| retry refused by the margin check | 3 | 8 | 0.00% | 3 | 2714 |

By the cause of the last build_region call (refused candidates): 

| last call | count | ms | share of solve |
|---|---:|---:|---:|
| built, refused later (tightness guard, margin check, release) | 7 | 14 | 0.01% |
| cold LP gave no point | 4237 | 6649 | 3.66% |
| cold radius <= 1e-8 | 16896 | 12344 | 6.79% |
| singular law | 23558 | 1582 | 0.87% |
| facet-pair certificate (both LPs skipped) | 11630 | 703 | 0.39% |

## Table 3: where the time of a no-region candidate goes

| part | ms | share of no-region time | share of solve |
|---|---:|---:|---:|
| law and rows (build_region up to the start point) | 500 | 2.35% | 0.28% |
| start-point LP (no hint) | 4 | 0.02% | 0.00% |
| warm Chebyshev LP | 7674 | 36.04% | 4.22% |
| cold Chebyshev LP | 10584 | 49.71% | 5.82% |
| rest of build_region (clip, redundancy, QP guard inside) | 765 | 3.59% | 0.42% |
| rest of build_cand (tableau law, margin check, release checks) | 1764 | 8.28% | 0.97% |

Built candidates for comparison: warm LP 11201 ms, cold LP 392 ms of 87265 ms.

## Table 4: calls refused at the Chebyshev stage (26274 calls, warm+cold 18258 ms = 10.04% of the solve)

By generator, law and call:

| generator | law | call | count | warm+cold ms | share of solve |
|---|---|---|---:|---:|---:|
| Case-1 toggle | tableau | first | 4285 | 2661 | 1.46% |
| Case-1 toggle | active set | retry | 3485 | 2050 | 1.13% |
| Case-1 basis only | tableau | first | 3302 | 3202 | 1.76% |
| Case-1 basis only | active set | retry | 569 | 730 | 0.40% |
| rank-1 member | tableau | first | 13481 | 8592 | 4.72% |
| rank-1 member | active set | retry | 211 | 439 | 0.24% |
| layer-1 fallback member | tableau | first | 42 | 66 | 0.04% |
| layer-1 fallback member | active set | retry | 2 | 0 | 0.00% |
| walk leaf | tableau | first | 476 | 306 | 0.17% |
| walk leaf | active set | retry | 189 | 114 | 0.06% |
| Across probe | tableau | first | 206 | 84 | 0.05% |
| Across probe | active set | retry | 26 | 13 | 0.01% |

Relation of the rows to the parent facet (unit row a, offset f; opposite = a row equal to (-a, -f)):

| relation | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no facet (probe or fallback) | 0 | 0 | 0.00% |
| has the opposite row only (normal) | 11021 | 6861 | 3.77% |
| has the facet row itself only | 0 | 0 | 0.00% |
| has both (candidate lies in the facet hyperplane) | 14914 | 11248 | 6.18% |
| neither | 339 | 149 | 0.08% |

Implicit-equality structure. Upper bound of the Chebyshev radius from the best near-opposite pair, (w + |e_i + e_j| R) / 2 (w = f_i + f_j, R the radius of the parameter box); a bound at or below 1e-8 certifies the builder's radius rule:

| best pair | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| no near-opposite pair (cos > -1 + 1e-6) | 0 | 0 | 0.00% |
| pair, bound <= 1e-8 (certified) | 2066 | 2131 | 1.17% |
| pair, bound in (1e-8, 1e-6] | 18469 | 14385 | 7.91% |
| pair, bound in (1e-6, 1e-3] | 4691 | 1643 | 0.90% |
| pair, bound above 1e-3 or no box | 1048 | 99 | 0.05% |

Exactness of the best pair (pairs with cos <= -1 + 1e-6): angle |e_i + e_j| and gap w = f_i + f_j:

| angle \ gap | w <= 1e-12 | w <= 1e-9 | w <= 1e-8 | w <= 1e-6 | w larger or negative |
|---|---:|---:|---:|---:|---:|
| exact (<= 1e-12) | 157 | 46 | 344 | 12505 | 5454 |
| <= 1e-9 | 0 | 0 | 0 | 0 | 0 |
| <= 1e-6 | 0 | 1 | 32 | 4297 | 3351 |
| <= 1e-3 | 0 | 0 | 0 | 0 | 82 |

Of the 2066 calls with a certifying pair, 657 have a pair that includes the parent facet row or its opposite.

Rows within 1e-6 of tight at the cold centre (calls with a cold radius):

| tight rows | calls | with certifying pair |
|---|---:|---:|
| 0 to 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 0 | 0 |
| 4 to 6 | 0 | 0 |
| 7 or more | 17524 | 1676 |

## Table 5: does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8). Warm verdict = a verified optimum with radius <= 1e-8; class of a radius: A below 1e-12, B [1e-12, 1e-9), C [1e-9, 1e-8], D above 1e-8.

| group | calls | cold ms | share of solve |
|---|---:|---:|---:|
| warm proved infeasible; cold refused | 3695 | 795 | 0.44% |
| warm undecided; cold built | 151 | 196 | 0.11% |
| warm undecided; cold refused | 4863 | 2705 | 1.49% |
| warm verified r <= 1e-8; cold no point | 429 | 1849 | 1.02% |
| warm verified r <= 1e-8; cold other class | 670 | 224 | 0.12% |
| warm verified r <= 1e-8; cold radius above 1e-8 (warm WRONG) | 14 | 1 | 0.00% |
| warm verified r <= 1e-8; cold same class | 16621 | 5206 | 2.86% |

|log10(warm r / cold r)| over 16212 flat calls with both radii positive: median 0.00, 90th percentile 0.10, max 6.98.
Warm radius exactly 0 (verified): 38 calls.
Refused calls with a cold LP (26278): median warm LP 71 us, median cold LP 89 us; mean warm 299 us, mean cold 410 us.

Warm verdict against cold verdict (calls where the cold LP ran; warm verified optimum, class of its radius; cold: class of its radius, or no point split by LP status):

| warm | cold A | cold B | cold C | cold D (built) | cold infeasible | cold undecided |
|---|---:|---:|---:|---:|---:|---:|
| warm A (r < 1e-12) | 672 (239 ms) | 391 (121 ms) | 9 (1 ms) | 11 (1 ms) | 0 (0 ms) | 78 (317 ms) |
| warm B [1e-12, 1e-9) | 208 (70 ms) | 8914 (2637 ms) | 41 (22 ms) | 1 (0 ms) | 0 (0 ms) | 275 (1032 ms) |
| warm C [1e-9, 1e-8] | 5 (1 ms) | 16 (10 ms) | 7035 (2329 ms) | 2 (0 ms) | 0 (0 ms) | 76 (501 ms) |
| warm undecided or no radius | 45 (19 ms) | 151 (74 ms) | 37 (35 ms) | 151 (196 ms) | 463 (405 ms) | 4167 (2172 ms) |
| warm proved infeasible | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 3206 (643 ms) | 489 (152 ms) |
| warm radius above 1e-8 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |

Cost of the Chebyshev stage of a refused call (warm + cold), by size:

| warm + cold | calls | ms | share of solve |
|---|---:|---:|---:|
| < 50 us | 106 | 5 | 0.00% |
| 50 to 200 us | 16396 | 2290 | 1.26% |
| 0.2 to 1 ms | 7239 | 2117 | 1.16% |
| 1 to 5 ms | 1957 | 8633 | 4.75% |
| 5 ms or more | 576 | 5214 | 2.87% |

By cold LP ending (refused calls): infeasible proof, undecided, radius below 1e-12 / [1e-12, 1e-9) / [1e-9, 1e-8]:

| cold ending | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| infeasible proof | 3669 | 1560 | 0.86% |
| undecided | 5061 | 6146 | 3.38% |
| radius A | 930 | 648 | 0.36% |
| radius B | 9472 | 5550 | 3.05% |
| radius C | 7122 | 4353 | 2.39% |

## Table 6: the two row tests on built regions (they must not fire)

Built build_region calls analysed: 44262.

| test | fires on built | smallest bound among built |
|---|---:|---:|
| general pair bound <= 1e-8 | 10 | -9.921e-9 |
| facet pair bound <= 1e-8 | 0 | 1.000e-8 |
| rows contain the facet row and its opposite (tolerance 1e-8 in angle, 1e-6 in offset) | 13215 | |
| facet pair bound <= 1e-7 | 4055 | |

On the refused calls: facet pair bound <= 1e-8 fires on 847 of 26274 (1353 ms warm+cold, 0.74% of the solve); the general pair bound on 2066 (2131 ms).

| facet pair certified, by generator and law | calls | warm+cold ms | share of solve |
|---|---:|---:|---:|
| Case-1 toggle (tableau) | 14 | 35 | 0.02% |
| Case-1 toggle (active set) | 6 | 2 | 0.00% |
| Case-1 basis only (tableau) | 177 | 267 | 0.15% |
| Case-1 basis only (active set) | 40 | 64 | 0.04% |
| rank-1 member (tableau) | 582 | 864 | 0.48% |
| rank-1 member (active set) | 24 | 120 | 0.07% |
| walk leaf (tableau) | 4 | 1 | 0.00% |

Facet-pair scan: mean 2.58 us per analysed call, so 353 ms (0.19%) on all 136952 build_region calls.

Combined: facet-pair test first, then skip the cold LP where the warm LP is a verified optimum of the same class (or proved infeasible and cold infeasible): facet test 1353 ms + cold-skip on the rest 5501 ms = 6854 ms (3.77%); cold-skip alone (same-class rule) 5849 ms (3.22%); general pair test alone 2131 ms (1.17%).


## Ceilings (share of the solve; upper bounds, before the cost of the new test)

Pair test measured on 26274 analysed calls: mean 32.9 us per call at 106 rows on average (all pairs, no early exit); 136952 build_region calls in all, so the test on every call would cost 4511 ms (2.48%).

| remedy | saved ms | share of solve | note |
|---|---:|---:|---|
| (a1) pair test on active-set-law calls | 234 | 0.13% | identical refusals: the certificate proves the builder's own rule (radius <= 1e-8) on the same rows |
| (a2) pair test on tableau-law first calls | 1897 | 1.04% | of which cold radius >= 1e-12 (final refusal, no retry): 1227 ms; the other part is retried today, and the retry must stay (the certificate gives no lower bound), so it saves only the first call; a call certified but not retried today would start a retry (law 11 ms extra) |
| (a) net of test cost (a1 + a2 - cost) | 0 | 0.00% | |
| (b) skip the cold LP when the warm LP is a verified optimum <= 1e-8 | 7055 | 3.88% | calls where warm said flat and cold found radius above 1e-8: 14; calls with a different class: 670 |
| (c) bound for a better warm start: the whole warm LP of no-region candidates | 7674 | 4.22% | cheaper only if a start inside the flat polytope shortens the LP; the cold LP (default start) costs 10584 ms for the same candidates |
| (d) drop generator `Case-1 toggle` | 5090 | 2.80% | 4369 no-region candidates |
| (d) drop generator `Case-1 basis only` | 4618 | 2.54% | 15507 no-region candidates |
| (d) drop generator `rank-1 member` | 10924 | 6.01% | 34912 no-region candidates |
| (d) drop generator `layer-1 fallback member` | 73 | 0.04% | 96 no-region candidates |
| (d) drop generator `walk leaf` | 476 | 0.26% | 1233 no-region candidates |
| (d) drop generator `Across probe` | 111 | 0.06% | 211 no-region candidates |

Walk and probe counters (`walk_stats`): empty exit 111, budget stop 16, cycle stop 13258, probe failed 13431, probe capped 380, facet LP failed 1171, probe Lemke none 9288, probe tableau refused 4143, probe lex-infeasible 0.

`lex_lemke`: 38703 calls (29415 returned a basis, 9288 none), 51094 ms = 28.09% of the solve, 1320 us per call.

| (d') drop candidates whose rows contain both the facet row and its opposite | 11248 | 6.18% | decided from the rows without a build |
