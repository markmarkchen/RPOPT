# masses5_N3

constraints 58, nx 3, nt 10, equalities 0, duplicate rows 58, winner max depth 10

Winner `combinatorial`: 5077 regions, 6.1 s (instrumented gate build), 76021 sets tested: rank deficient 61297, LP infeasible 900, lambda rows empty 300, passed lambda but no region 8448, region 5076.

mplcp: 5273 regions, 6.8 s (instrumented gate build), 9260 attempts (5272 built, 3988 refused), 198 duplicate candidates skipped before a build.

## T1: attempts by generator and outcome (count; ms; share of solve)

| generator | attempts | duplicates skipped | Empty | Empty by facet-pair | Singular | Thin | Undecided | built | memo skip |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 1162 | 0 | 60 (20 ms) | 4 (0 ms) | 1 (0 ms) | 18 (10 ms) | 10 (7 ms) | 1069 (971 ms) | 0 (0 ms) |
| Case-1 basis only | 974 | 2 | 70 (24 ms) | 243 (7 ms) | 368 (7 ms) | 51 (23 ms) | 0 (0 ms) | 238 (279 ms) | 4 (14 ms) |
| rank-1 member | 7112 | 0 | 645 (202 ms) | 899 (30 ms) | 1040 (21 ms) | 566 (185 ms) | 2 (13 ms) | 3960 (4152 ms) | 0 (0 ms) |
| layer-1 fallback member | 1 | 0 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 1 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| walk leaf | 8 | 146 | 2 (1 ms) | 0 (0 ms) | 3 (0 ms) | 0 (0 ms) | 1 (0 ms) | 2 (1 ms) | 0 (0 ms) |
| Across probe | 3 | 50 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 3 (1 ms) | 0 (0 ms) |
| all | 9260 | 198 | 777 (247 ms, 3.63%) | 1146 (37 ms, 0.55%) | 1412 (29 ms, 0.42%) | 636 (218 ms, 3.21%) | 13 (21 ms, 0.31%) | 5272 (5405 ms, 79.58%) | 4 (14 ms, 0.20%) |

Re-attempts of a released (undecided) set: 4 (14 ms, 0.20%), 0 of them built.
Attempts with a second build_region call (law retry): 2653 (second calls 47 ms, 0.70%), 0 of them ended built.

## T2: what the winner does with the set of each mplcp attempt

| winner status | attempts | ms | share of solve | Empty | Empty by facet-pair | Singular | Thin | Undecided | built | memo skip |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| not tested: prefix 2 LP | 1 | 0 | 0.00% | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| not tested: pruned by a | 2 | 1 | 0.01% | 0 | 0 | 0 | 0 | 1 | 1 | 0 |
| passed lambda, no region | 4182 | 760 | 11.18% | 777 | 1146 | 1411 | 636 | 12 | 196 | 4 |
| region | 5075 | 5210 | 76.70% | 0 | 0 | 0 | 0 | 0 | 5075 | 0 |

## T3: the winner's cheap pre-test on the refused attempts (law from the active set, then the lambda and parameter rows LP)

| mplcp outcome | attempts | mplcp ms | law ms | lambda LP ms | rejected by the lambda rows | share rejected |
|---|---:|---:|---:|---:|---:|---:|
| Empty | 638 | 210 | 0 | 2 | 0 | 0.0% |
| Empty (no law) | 139 | 36 | 0 | 0 | 0 | 0.0% |
| Empty by facet-pair | 1146 | 37 | 1 | 3 | 0 | 0.0% |
| Singular (no law) | 1412 | 29 | 0 | 0 | 0 | 0.0% |
| Thin | 549 | 200 | 0 | 1 | 0 | 0.0% |
| Thin (no law) | 87 | 18 | 0 | 0 | 0 | 0.0% |
| Undecided | 13 | 21 | 0 | 0 | 0 | 0.0% |
| built | 5076 | 5210 | 3 | 12 | 0 | 0.0% |
| built (no law) | 196 | 195 | 0 | 0 | 0 | 0.0% |
| memo skip | 4 | 14 | 0 | 0 | 0 | 0.0% |

Law plus lambda LP over all attempts: 23 ms (0.33%), of which the LP 19 ms (0.28%).

## T5: the winner's whole region test run on the same sets, against mplcp's attempt (ms; repeat 1, same process)

| mplcp outcome | attempts | mplcp ms | winner-style ms | winner builds a region |
|---|---:|---:|---:|---:|
| Empty | 777 | 247 | 80 | 0 |
| Empty by facet-pair | 1146 | 37 | 522 | 0 |
| Singular | 1412 | 29 | 1 | 0 |
| Thin | 636 | 218 | 82 | 0 |
| Undecided | 13 | 21 | 1 | 0 |
| built | 5272 | 5405 | 5072 | 5076 |
| memo skip | 4 | 14 | 1 | 0 |

## T6: calls that ran the cold Chebyshev LP, by the warm LP's result and the cold LP's result

build_region calls 11913, warm LP time 656 ms (9.66%), cold LP calls 1540 (264 ms, 3.89%).

| warm result | cold result | calls | cold ms | share of solve | warm ms |
|---|---|---:|---:|---:|---:|
| warm optimal r in [1e-9,1e-8] | cold optimal r in [1e-9,1e-8] | 627 | 97 | 1.43% | 64 |
| warm optimal r in [1e-12,1e-9) | cold optimal r in [1e-12,1e-9) | 691 | 95 | 1.39% | 59 |
| warm optimal r in [1e-12,1e-9) | cold undecided no radius | 11 | 18 | 0.26% | 3 |
| warm optimal r<1e-12 | cold undecided no radius | 5 | 15 | 0.22% | 1 |
| warm optimal r<1e-12 | cold optimal r<1e-12 | 30 | 8 | 0.11% | 2 |
| warm infeasible no radius | cold infeasible no radius | 93 | 7 | 0.10% | 6 |
| warm undecided no radius | cold undecided no radius | 38 | 6 | 0.09% | 3 |
| warm undecided no radius | cold optimal r in [1e-9,1e-8] | 7 | 6 | 0.08% | 24 |
| warm optimal r in [1e-9,1e-8] | cold undecided no radius | 1 | 5 | 0.07% | 3 |
| warm undecided no radius | cold optimal r>1e-8 | 4 | 3 | 0.04% | 15 |
| warm undecided no radius | cold optimal r<1e-12 | 3 | 3 | 0.04% | 5 |
| warm optimal r in [1e-12,1e-9) | cold optimal r<1e-12 | 8 | 1 | 0.01% | 1 |
| warm optimal r<1e-12 | cold optimal r in [1e-12,1e-9) | 11 | 1 | 0.01% | 3 |
| warm undecided no radius | cold optimal r in [1e-12,1e-9) | 3 | 0 | 0.00% | 5 |

## T4: refused attempts, last build_region call by cause

| last call | attempts | ms | share of solve |
|---|---:|---:|---:|
| cold LP no point | 72 | 53 | 0.79% |
| cold radius <= 1e-8 | 1358 | 446 | 6.56% |
| singular law | 1412 | 29 | 0.42% |
| facet-pair certificate | 1146 | 37 | 0.55% |

