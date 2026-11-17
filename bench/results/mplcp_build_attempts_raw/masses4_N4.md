# masses4_N4

constraints 70, nx 4, nt 8, equalities 0, duplicate rows 70, winner max depth 8

Winner `combinatorial`: 16078 regions, 14.6 s (instrumented gate build), 320917 sets tested: rank deficient 206883, LP infeasible 4880, lambda rows empty 12153, passed lambda but no region 80924, region 16077.

mplcp: 16342 regions, 14.4 s (instrumented gate build), 24604 attempts (16341 built, 8263 refused), 525 duplicate candidates skipped before a build.

## T1: attempts by generator and outcome (count; ms; share of solve)

| generator | attempts | duplicates skipped | Empty | Empty by facet-pair | Singular | Thin | Undecided | built | memo skip | release: margin refusal | retry margin refusal |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 5521 | 1 | 860 (308 ms) | 18 (1 ms) | 14 (8 ms) | 121 (45 ms) | 39 (47 ms) | 4465 (2973 ms) | 4 (1 ms) | 0 (0 ms) | 0 (0 ms) |
| Case-1 basis only | 1860 | 0 | 418 (136 ms) | 359 (15 ms) | 538 (24 ms) | 116 (37 ms) | 6 (13 ms) | 415 (362 ms) | 5 (14 ms) | 0 (0 ms) | 3 (4 ms) |
| rank-1 member | 17153 | 0 | 1914 (559 ms) | 1129 (58 ms) | 1277 (61 ms) | 1386 (411 ms) | 2 (12 ms) | 11439 (7563 ms) | 1 (4 ms) | 1 (1 ms) | 4 (5 ms) |
| layer-1 fallback member | 27 | 0 | 6 (1 ms) | 2 (0 ms) | 5 (0 ms) | 1 (0 ms) | 0 (0 ms) | 13 (8 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| walk leaf | 39 | 437 | 28 (6 ms) | 1 (0 ms) | 5 (0 ms) | 0 (0 ms) | 0 (0 ms) | 5 (2 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| Across probe | 4 | 87 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 4 (2 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| all | 24604 | 525 | 3226 (1010 ms, 7.04%) | 1509 (74 ms, 0.52%) | 1839 (93 ms, 0.65%) | 1624 (493 ms, 3.44%) | 47 (71 ms, 0.50%) | 16341 (10909 ms, 76.01%) | 10 (19 ms, 0.13%) | 1 (1 ms, 0.00%) | 7 (8 ms, 0.06%) |

Re-attempts of a released (undecided) set: 11 (20 ms, 0.14%), 0 of them built.
Attempts with a second build_region call (law retry): 4306 (second calls 215 ms, 1.50%), 0 of them ended built.

## T2: what the winner does with the set of each mplcp attempt

| winner status | attempts | ms | share of solve | Empty | Empty by facet-pair | Singular | Thin | Undecided | built | memo skip | release: margin refusal | retry margin refusal |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| LP infeasible | 2 | 1 | 0.00% | 0 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 |
| lambda rows empty | 16 | 3 | 0.02% | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| not tested: pruned by a | 12 | 2 | 0.02% | 3 | 5 | 1 | 0 | 2 | 1 | 0 | 0 | 0 |
| passed lambda, no region | 8490 | 1933 | 13.47% | 3207 | 1504 | 1830 | 1624 | 43 | 272 | 10 | 0 | 0 |
| rank deficient | 7 | 0 | 0.00% | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| region | 16077 | 10740 | 74.84% | 0 | 0 | 0 | 0 | 1 | 16068 | 0 | 1 | 7 |

## T3: the winner's cheap pre-test on the refused attempts (law from the active set, then the lambda and parameter rows LP)

| mplcp outcome | attempts | mplcp ms | law ms | lambda LP ms | rejected by the lambda rows | share rejected |
|---|---:|---:|---:|---:|---:|---:|
| Empty | 2741 | 880 | 2 | 6 | 17 | 0.6% |
| Empty (no law) | 485 | 130 | 0 | 0 | 0 | 0.0% |
| Empty by facet-pair | 1509 | 74 | 1 | 3 | 0 | 0.0% |
| Singular (no law) | 1839 | 93 | 0 | 0 | 0 | 0.0% |
| Thin | 1514 | 466 | 1 | 3 | 0 | 0.0% |
| Thin (no law) | 110 | 28 | 0 | 0 | 0 | 0.0% |
| Undecided | 47 | 71 | 0 | 0 | 0 | 0.0% |
| built | 16076 | 10742 | 8 | 25 | 0 | 0.0% |
| built (no law) | 265 | 167 | 0 | 0 | 0 | 0.0% |
| memo skip | 10 | 19 | 0 | 0 | 0 | 0.0% |
| release: margin refusal | 1 | 1 | 0 | 0 | 0 | 0.0% |
| retry margin refusal | 7 | 8 | 0 | 0 | 0 | 0.0% |

Law plus lambda LP over all attempts: 47 ms (0.33%), of which the LP 36 ms (0.25%).

## T5: the winner's whole region test run on the same sets, against mplcp's attempt (ms; repeat 1, same process)

| mplcp outcome | attempts | mplcp ms | winner-style ms | winner builds a region |
|---|---:|---:|---:|---:|
| Empty | 3226 | 1010 | 268 | 0 |
| Empty by facet-pair | 1509 | 74 | 637 | 0 |
| Singular | 1839 | 93 | 1 | 0 |
| Thin | 1624 | 493 | 211 | 0 |
| Undecided | 47 | 71 | 3 | 1 |
| built | 16341 | 10909 | 10226 | 16069 |
| memo skip | 10 | 19 | 1 | 0 |
| release: margin refusal | 1 | 1 | 1 | 1 |
| retry margin refusal | 7 | 8 | 3 | 7 |

## T6: calls that ran the cold Chebyshev LP, by the warm LP's result and the cold LP's result

build_region calls 28910, warm LP time 1713 ms (11.94%), cold LP calls 5954 (824 ms, 5.74%).

| warm result | cold result | calls | cold ms | share of solve | warm ms |
|---|---|---:|---:|---:|---:|
| warm optimal r in [1e-12,1e-9) | cold optimal r in [1e-12,1e-9) | 2241 | 253 | 1.76% | 196 |
| warm optimal r in [1e-9,1e-8] | cold optimal r in [1e-9,1e-8] | 1613 | 248 | 1.73% | 151 |
| warm infeasible no radius | cold infeasible no radius | 1215 | 82 | 0.57% | 67 |
| warm undecided no radius | cold undecided no radius | 490 | 74 | 0.52% | 60 |
| warm optimal r in [1e-12,1e-9) | cold undecided no radius | 33 | 57 | 0.40% | 2 |
| warm optimal r<1e-12 | cold undecided no radius | 14 | 27 | 0.19% | 1 |
| warm optimal r<1e-12 | cold optimal r<1e-12 | 97 | 18 | 0.13% | 11 |
| warm optimal r in [1e-9,1e-8] | cold undecided no radius | 4 | 12 | 0.08% | 0 |
| warm undecided no radius | cold optimal r>1e-8 | 18 | 10 | 0.07% | 69 |
| warm optimal r<1e-12 | cold optimal r in [1e-12,1e-9) | 86 | 9 | 0.06% | 10 |
| warm optimal r in [1e-12,1e-9) | cold optimal r<1e-12 | 55 | 9 | 0.06% | 5 |
| warm infeasible no radius | cold undecided no radius | 7 | 5 | 0.04% | 3 |
| warm optimal r in [1e-9,1e-8] | cold optimal r>1e-8 | 3 | 5 | 0.03% | 2 |
| warm optimal r in [1e-12,1e-9) | cold optimal r in [1e-9,1e-8] | 10 | 5 | 0.03% | 0 |

## T4: refused attempts, last build_region call by cause

| last call | attempts | ms | share of solve |
|---|---:|---:|---:|
| built, refused later | 9 | 10 | 0.07% |
| cold LP no point | 874 | 375 | 2.62% |
| cold radius <= 1e-8 | 4032 | 1218 | 8.48% |
| singular law | 1839 | 93 | 0.65% |
| facet-pair certificate | 1509 | 74 | 0.52% |

