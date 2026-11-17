# masses4_N3

constraints 52, nx 3, nt 8, equalities 0, duplicate rows 52, winner max depth 8

Winner `combinatorial`: 2891 regions, 1.4 s (instrumented gate build), 33052 sets tested: rank deficient 24184, LP infeasible 872, lambda rows empty 382, passed lambda but no region 4724, region 2890.

mplcp: 2954 regions, 1.6 s (instrumented gate build), 3886 attempts (2953 built, 933 refused), 83 duplicate candidates skipped before a build.

## T1: attempts by generator and outcome (count; ms; share of solve)

| generator | attempts | duplicates skipped | Empty | Empty by facet-pair | Singular | Thin | Undecided | built | memo skip |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 1094 | 0 | 51 (10 ms) | 2 (0 ms) | 0 (0 ms) | 18 (8 ms) | 2 (0 ms) | 1021 (421 ms) | 0 (0 ms) |
| Case-1 basis only | 400 | 0 | 49 (7 ms) | 56 (1 ms) | 31 (1 ms) | 56 (13 ms) | 3 (1 ms) | 204 (115 ms) | 1 (0 ms) |
| rank-1 member | 2388 | 1 | 246 (41 ms) | 155 (4 ms) | 72 (1 ms) | 188 (27 ms) | 0 (0 ms) | 1726 (726 ms) | 1 (0 ms) |
| layer-1 fallback member | 2 | 0 | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 2 (1 ms) | 0 (0 ms) |
| walk leaf | 2 | 68 | 2 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) | 0 (0 ms) |
| all | 3886 | 83 | 348 (58 ms, 3.65%) | 213 (6 ms, 0.36%) | 103 (2 ms, 0.12%) | 262 (48 ms, 3.00%) | 5 (1 ms, 0.07%) | 2953 (1262 ms, 79.02%) | 2 (0 ms, 0.01%) |

Re-attempts of a released (undecided) set: 2 (0 ms, 0.01%), 0 of them built.
Attempts with a second build_region call (law retry): 370 (second calls 7 ms, 0.45%), 0 of them ended built.

## T2: what the winner does with the set of each mplcp attempt

| winner status | attempts | ms | share of solve | Empty | Empty by facet-pair | Singular | Thin | Undecided | built | memo skip |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| not tested: pruned by a | 1 | 0 | 0.02% | 0 | 0 | 0 | 0 | 0 | 1 | 0 |
| passed lambda, no region | 996 | 138 | 8.63% | 348 | 213 | 103 | 262 | 5 | 63 | 2 |
| region | 2889 | 1239 | 77.57% | 0 | 0 | 0 | 0 | 0 | 2889 | 0 |

## T3: the winner's cheap pre-test on the refused attempts (law from the active set, then the lambda and parameter rows LP)

| mplcp outcome | attempts | mplcp ms | law ms | lambda LP ms | rejected by the lambda rows | share rejected |
|---|---:|---:|---:|---:|---:|---:|
| Empty | 297 | 54 | 0 | 1 | 0 | 0.0% |
| Empty (no law) | 51 | 5 | 0 | 0 | 0 | 0.0% |
| Empty by facet-pair | 213 | 6 | 0 | 0 | 0 | 0.0% |
| Singular (no law) | 103 | 2 | 0 | 0 | 0 | 0.0% |
| Thin | 246 | 47 | 0 | 0 | 0 | 0.0% |
| Thin (no law) | 16 | 1 | 0 | 0 | 0 | 0.0% |
| Undecided | 5 | 1 | 0 | 0 | 0 | 0.0% |
| built | 2891 | 1240 | 1 | 4 | 0 | 0.0% |
| built (no law) | 62 | 22 | 0 | 0 | 0 | 0.0% |
| memo skip | 2 | 0 | 0 | 0 | 0 | 0.0% |

Law plus lambda LP over all attempts: 7 ms (0.46%), of which the LP 6 ms (0.36%).

## T5: the winner's whole region test run on the same sets, against mplcp's attempt (ms; repeat 1, same process)

| mplcp outcome | attempts | mplcp ms | winner-style ms | winner builds a region |
|---|---:|---:|---:|---:|
| Empty | 348 | 58 | 22 | 0 |
| Empty by facet-pair | 213 | 6 | 41 | 0 |
| Singular | 103 | 2 | 0 | 0 |
| Thin | 262 | 48 | 14 | 0 |
| Undecided | 5 | 1 | 0 | 0 |
| built | 2953 | 1262 | 1224 | 2890 |
| memo skip | 2 | 0 | 0 | 0 |

## T6: calls that ran the cold Chebyshev LP, by the warm LP's result and the cold LP's result

build_region calls 4256, warm LP time 145 ms (9.09%), cold LP calls 679 (55 ms, 3.47%).

| warm result | cold result | calls | cold ms | share of solve | warm ms |
|---|---|---:|---:|---:|---:|
| warm optimal r in [1e-9,1e-8] | cold optimal r in [1e-9,1e-8] | 260 | 24 | 1.51% | 12 |
| warm optimal r in [1e-12,1e-9) | cold optimal r in [1e-12,1e-9) | 293 | 21 | 1.31% | 15 |
| warm infeasible no radius | cold infeasible no radius | 71 | 3 | 0.21% | 2 |
| warm undecided no radius | cold optimal r>1e-8 | 6 | 3 | 0.21% | 16 |
| warm optimal r<1e-12 | cold optimal r<1e-12 | 12 | 2 | 0.13% | 0 |
| warm undecided no radius | cold undecided no radius | 24 | 1 | 0.07% | 1 |
| warm undecided no radius | cold optimal r in [1e-12,1e-9) | 5 | 0 | 0.02% | 3 |
| warm optimal r in [1e-9,1e-8] | cold optimal r>1e-8 | 1 | 0 | 0.01% | 0 |
| warm optimal r in [1e-12,1e-9) | cold undecided no radius | 2 | 0 | 0.00% | 0 |
| warm optimal r in [1e-9,1e-8] | cold optimal r in [1e-12,1e-9) | 1 | 0 | 0.00% | 0 |
| warm optimal r in [1e-12,1e-9) | cold optimal r<1e-12 | 1 | 0 | 0.00% | 0 |
| warm optimal r<1e-12 | cold optimal r in [1e-12,1e-9) | 1 | 0 | 0.00% | 0 |
| warm undecided no radius | cold optimal r in [1e-9,1e-8] | 1 | 0 | 0.00% | 3 |
| warm optimal r in [1e-12,1e-9) | cold optimal r in [1e-9,1e-8] | 1 | 0 | 0.00% | 2 |

## T4: refused attempts, last build_region call by cause

| last call | attempts | ms | share of solve |
|---|---:|---:|---:|
| cold LP no point | 49 | 9 | 0.58% |
| cold radius <= 1e-8 | 568 | 98 | 6.15% |
| singular law | 103 | 2 | 0.12% |
| facet-pair certificate | 213 | 6 | 0.36% |

