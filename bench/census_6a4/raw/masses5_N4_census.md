### Overview

| problem | algorithm | regions | solve ms | LPs | LPs/region | QPs | LP time / solve | build kept | build dup | build empty |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 44263 | 164590.0 | 3200073 | 72.3 | 36 | 91% | 44283 | 1385 | 0 |

### Share of LP count (and of LP time) by purpose

| problem | algorithm | redundancy | feasibility | neighbour | chebyshev | bbox | init | other |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 65% (21%) | - | 5% (2%) | 5% (57%) | 26% (20%) | 0% (0%) | 0% (0%) |

### Share of total solve time by purpose (LP+QP time) and Amdahl bound 1/(1-f)

| problem | algorithm | LP+QP / solve | redundancy | feasibility | neighbour | chebyshev | bbox | init | other |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 91% | 19% (x1.24) | - | 2% (x1.02) | 51% (x2.06) | 18% (x1.22) | 0% (x1.00) | 0% (x1.00) |

### Region construction (inside gen_cr_*): share of solve time and Amdahl bound if its LPs are cut

| problem | algorithm | construction / solve | of which LP | non-LP part | x if LP -50% | x if LP -80% | x if LP -100% | x if construction free |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 40% | 37% | 3% | 1.23 | 1.42 | 1.59 | 1.66 |

### QP solves by purpose

| problem | algorithm | QPs | by purpose |
|---|---|---:|---|
| masses5_N4 | mplcp | 36 | init 36 (34 infeasible, 0.3 ms) |

### Redundancy removal (rows entering, kept, decided without an LP, tested by LP)

| problem | algorithm | region builds | rows in | rows in / build | kept / build | no LP | LP | LP rows infeasible (redundant) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 44283 | 4638520 | 104.7 | 34.2 | 2573597 (55%) | 2064923 (45%) | 1894223 |

### Combinatorial candidates

| problem | algorithm | generated | pruned by list | rank deficient | accepted by witness | tested by LP | LP infeasible |
|---|---|---:|---:|---:|---:|---:|---:|

### High-dimension 1: cost per region

| problem | algorithm | regions | solve ms | us/region | LP/region | QP/region | LP+QP share | facets/region | build ms/region |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 44263 | 164590 | 3718 | 72.3 | 0.0 | 91% | 34.2 | 4.93 |

### High-dimension 2: LP calls per region by purpose (time share of solve in brackets)

| problem | algorithm | redundancy | feasibility | neighbour | chebyshev | bbox | init | other |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 46.7 (19%) | - | 3.7 (2%) | 3.4 (51%) | 18.5 (18%) | 0.0 (0%) | 0.0 (0%) |

### High-dimension 3: mplcp neighbour search (per `adjacent` call) and time split

| problem | regions | adjacent/region | no zero row | Case 1 fast | Case 2 | us/call none | us/call fast | us/call Case 2 | Case 2 share of adjacent time | neighbour search | region build | tableau update | rest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 44263 | 20.8 | 4% | 17% | 79% | 2.5 | 3.4 | 14.0 | 94% | 7% | 93% | 0% | 0% |

### High-dimension 3b: mplcp candidates that end at a known region

| problem | candidates/region | fast returned | fast already seen | slow returned | slow already seen | adjacent calls with candidates | all seen (fast) | all seen (slow) | clip rows sharing a hyperplane/region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 2.2 | 13554 | 0% | 83274 | 2% | 2.1/region | 0% | 2% | 0.0 |

### High-dimension 3c: mplcp `pivot_facet` (degenerate slow path)

| problem | calls/region | Case-1 iters | Case-2 iters | branches | cut by lex_nonneg | Chebyshev LPs | empty facet | repeated basis | depth 0/1/2/3/4/5/6/7+ | depth>6 returns | iteration-limit exits |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|
| masses5_N4 | 0.0 | 2773 | 61 | 145 | 0% | 164881 | 104% | 0% | 996/71/0/0/0/0/0/0 | 0 | 0 |

### High-dimension 3d: mplcp facet certificate (RPOPT_CERT=1 skips, 2 audits; asked only for Case-2 facets)

| problem | regions | Case-2 facets/region | certified | search skipped | audit: search also found a new region | check us/facet | check share of solve |
|---|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3e: mplcp Case-2 leaf pruning, sub-facet hints and walk limits

| problem | regions | LP/region | Chebyshev LPs/region in pivot_facet | leaf branches skipped | leaves kept | leaves with own centre | old hint inside / outside the leaf sub-facet | cycle stops | budget stops | fallbacks found / failed |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---|
| masses5_N4 | 44263 | 72.3 | 3.7 | 0 (-) | 0 | 71 | 55 / 951 | 0 | 0 | 50 / 25 |

### High-dimension 3f: mplcp sub-facet witnesses (non-leaf Case-2 branches accepted without a Chebyshev LP)

| problem | regions | Chebyshev LPs/region in pivot_facet | branches accepted by a witness | of which piece = parent | candidates tried, none cleared | LPs found empty |
|---|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 44263 | 3.7 | 5 (0%) | 0 | 140 | 171297 |

### High-dimension 3g: mplcp Case-2 calls by class (rank-1 census)

| problem | Case-2 calls | one slack row, zero pivot, slack columns zero | one slack row, zero pivot, slack columns not zero | one slack row, other | one multiplier row | two rows | three or more rows | time share of the same classes (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| masses5_N4 | 731462 | 61 (0%) | 0 (0%) | 0 (0%) | 0 (0%) | 476 (0%) | 459 (0%) | 94 / 0 / 0 / 0 / 20 / 22 |

### High-dimension 3h: mplcp rank-1 calls (one slack row, zero pivot, slack columns zero): |P-|, the candidate set S, depth of the current walk

| problem | calls | |P-| = 0 / 1 / 2 / 3 / 4 / 5 / 6 / 7+ | members of S | already in Seen | calls with all of S in Seen | unseen members with an empty sub-facet | unseen with a nonempty sub-facet | calls with a structural tie | current walk depth 0 / 1 / 2 / 3-5 / 6+ |
|---|---:|---|---:|---:|---:|---:|---:|---:|---|
| masses5_N4 | 61 | 0 / 16 / 21 / 11 / 13 / 0 / 0 / 0 | 143 | 90 (63%) | 22 (36%) | 51 | 2 | 0 | 6 / 55 / 0 / 0 / 0 |

### High-dimension 3i: mplcp rank-1 enumeration of Case 2

| problem | Case-2 calls | answered by the enumeration | handed to the walk | candidates emitted | members dropped as known | emitted on a witness | sub-facet LPs | members with an empty sub-facet | neighbour LPs/region | distinct active sets tested | repeated tests | of which empty | fast path by relative pivot | pivot measure in the gap | fast path demoted to rank-1 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 731462 | 730506 | 996 | 66654 | 905289 | 3546 | 164742 | 171223 | 3.7 | 130697 | 107180 | 104543 | 108576 | 11017 | 0 |

### High-dimension 3j: parametric_daqp active-set tests and region builds

| problem | regions | solve ms | tests/region | LICQ violated | empty | nonempty | empty before any DAQP solve | DAQP solves (stage 1 / stage 2) | LP fallbacks | ms in the tests | of which DAQP | of which LDL | ms in gen_cr_from_kkt | us per test | us per DAQP solve | other ms |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3k: mplcp sub-facet emptiness tests answered by DAQP

| problem | regions | solve ms | DAQP empty / region | sent on to the LP / region | share answered by DAQP | us per DAQP test | LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 44263 | 164590 | 1.57 | 0.58 | 73% | 10.02 | 3.7 |

### High-dimension 3l: mplcp Case-2 cost by component (rank-1 = case 2, walk = case 3)

Per `adjacent` call that ended in the case. `us` is microseconds per call, `al` allocations per call. The census overhead (basis_seen, rank-1 probe, tested map, hint check) is taken out of the total and of the rest. Timer cost per lap is in the last column; every lap costs two clock reads and counter updates, so components with many laps are inflated by about that much per lap.

**masses5_N4** (44263 regions, solve 164590 ms, 16.5 Case-2 calls/region, lap cost 77 ns)

| case | component | us/call | al/call | KB/call | laps/call | share of solve |
|---|---|---:|---:|---:|---:|---:|
| rank-1 (2) | **total** (730466 calls, census removed) | 13.66 | 38.7 | 8.4 | - | 6% |
| rank-1 (2) | pre | 2.31 | 0.0 | 0.0 | 1.0 | 1% |
| rank-1 (2) | gate | 0.33 | 0.1 | 0.0 | 1.0 | 0% |
| rank-1 (2) | rank-1 entry/members/lambda | 0.79 | 0.0 | 0.0 | 0.8 | 0% |
| rank-1 (2) | rank-1 facet polytope | 1.73 | 29.3 | 4.1 | 0.2 | 1% |
| rank-1 (2) | rank-1 member cuts | 0.21 | 2.5 | 3.0 | 0.3 | 0% |
| rank-1 (2) | rank-1 output | 0.02 | 0.3 | 0.0 | 0.1 | 0% |
| rank-1 (2) | Seen lookups (leaf) | 1.32 | 4.0 | 0.2 | 1.6 | 1% |
| rank-1 (2) | witness tests | 0.04 | 0.0 | 0.0 | 0.3 | 0% |
| rank-1 (2) | DAQP tests | 1.33 | 0.0 | 0.0 | 0.3 | 1% |
| rank-1 (2) | Chebyshev LPs | 4.68 | 1.3 | 1.0 | 0.2 | 2% |
| rank-1 (2) | rest (untimed code, timer cost) | 0.89 | 1.3 | 0.1 | - | 0% |
| walk (3) | **total** (996 calls, census removed) | 138.30 | 175.2 | 49.0 | - | 0% |
| walk (3) | pre | 2.69 | 0.0 | 0.0 | 1.0 | 0% |
| walk (3) | gate | 0.07 | 0.0 | 0.0 | 1.0 | 0% |
| walk (3) | rank-1 try (failed) | 52.21 | 7.6 | 1.4 | 1.0 | 0% |
| walk (3) | walk setup | 16.33 | 114.4 | 17.4 | 2.0 | 0% |
| walk (3) | walk prelude (P, Z sets) | 13.62 | 33.4 | 11.0 | 3.9 | 0% |
| walk (3) | Case-1 lex choice | 2.03 | 10.1 | 6.3 | 2.8 | 0% |
| walk (3) | Case-2 Gamma tests | 0.15 | 0.3 | 0.2 | 0.2 | 0% |
| walk (3) | pivots | 4.84 | 2.9 | 3.8 | 2.9 | 0% |
| walk (3) | tableau clones | 0.22 | 0.4 | 4.2 | 0.1 | 0% |
| walk (3) | cycle key | 0.22 | 2.1 | 1.3 | 2.9 | 0% |
| walk (3) | Seen lookups (leaf) | 0.14 | 0.6 | 1.1 | 0.1 | 0% |
| walk (3) | witness tests | 0.02 | 0.0 | 0.0 | 0.1 | 0% |
| walk (3) | DAQP tests | 0.38 | 0.0 | 0.0 | 0.1 | 0% |
| walk (3) | Chebyshev LPs | 38.29 | 1.2 | 0.6 | 0.1 | 0% |
| walk (3) | leaf output | 0.45 | 1.7 | 0.2 | 1.0 | 0% |
| walk (3) | stack handling | 0.10 | 0.1 | 0.2 | 0.3 | 0% |
| walk (3) | post-walk | 3.76 | 0.4 | 0.1 | 2.0 | 0% |
| walk (3) | rest (untimed code, timer cost) | 2.77 | 0.1 | 1.1 | - | 0% |


### High-dimension 3m: mplcp walk Chebyshev LPs against the parent piece (warm-start potential)

| problem | walk LPs | polytope rows (child) | rows added: 0 / 1 / 2 / 3+ | cold pivots/LP | with a parent point | child rows the point violates (all / added) | point inside child | cold pivots on those | shifted-start pivots/LP | shifted us/LP | cold us/LP | same decision and radius |
|---|---:|---:|---|---:|---:|---|---:|---:|---:|---:|---:|---:|

### High-dimension 3n: mplcp walk calls by class of vanishing rows (time without census work)

| problem | class | walk calls | share of calls | us/call | share of solve | LP share of class time | DAQP share | Gamma share |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 1 slack, zero pivot | 39 | 4% | 2339 | 0% | 39% | 0% | 0% |
| masses5_N4 | 1 slack, pivot in gap | 22 | 2% | 259 | 0% | 43% | 2% | 1% |
| masses5_N4 | 2 z | 476 | 48% | 41 | 0% | 0% | 0% | 0% |
| masses5_N4 | 3 or more | 459 | 46% | 47 | 0% | 0% | 0% | 0% |

### High-dimension 3o: walk Chebyshev LPs, leaf against non-leaf, and the phase-1 feasibility LP for non-leaf branches

| problem | leaf LPs | leaf us/LP | leaf pivots/LP | non-leaf LPs | non-leaf us/LP | non-leaf pivots/LP | non-leaf share of LP time | phase-1 pivots/LP | phase-1 us/LP | phase-1 same verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3q: walk Chebyshev LPs by outcome, cold against shifted start from the parent point and against the phase-1 feasibility LP

| problem | outcome | LPs | share of LPs | share of LP time | cold pivots/LP | cold us/LP | shifted pivots/LP | shifted us/LP | phase-1 pivots/LP | phase-1 us/LP |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3p: region-box prefilter on the pieces that reach the DAQP / LP stage, exact row redundancy, repeated hyperplanes, DAQP cost split

| problem | tests | box proves empty | of those: DAQP empty / LP empty / LP nonempty (must be 0) | rows/piece | rows redundant over the box | cut rows/piece | redundant cut rows | non-redundant rows (exact, sample of walk LPs) | walks | walks on a hyperplane walked before | from the other side | share of walk time in repeats | DAQP tests | build us | solve us | certificate us |
|---|---:|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3s: rank-1 multipliers under the scale-free rule (nu = |mu_j| sqrt(M_jj / M_cc), zero below 1e-9, nonzero above 1e-6)

| problem | Case-2 calls | answered by the enumeration | handed to the walk | members the old guard refused, now in P- | refused by the old guard, now zero | tiny (<= PTOL) now in P- | in the gap | mismatch refusals now passed |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 731462 | 730506 | 996 | 136816 | 28375 | 5494 | 25745 | 6021 |

### High-dimension 3j: mplcp tableau rebuilds refused

| problem | regions | `tableau_for` refusals | of which pivot / M_ii above 1e-6 | regions popped without a tableau (neighbour search skipped) | `candidate_law`: fresh tableau refused | `candidate_law`: one-pivot step below 1e-9| bases accepted in the second pivot order | tableaux rebuilt for popped children (tableau budget) | entries set to zero as rounding noise |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 44263 | 2716 | 0 | 0 | 2714 | 0 | 0 | 16992 | 0 |

### High-dimension 3t: gap-band multipliers recomputed from the original data (Gram solve plus 2 refinement steps)

| problem | gap-band calls | entries in the band | refined nu <= 1e-12 (noise) | refined nu >= 1e-6 (real) | still between | calls with every entry decided | us per recomputation | large entries compared | disagreeing | tableau zeros not zero when refined | refined nu decade of the band entries (1e0 ... 1e-14, below) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|

### High-dimension 3u: refined multipliers in the enumeration, and the audit against the walk

| problem | band entries decided zero | decided real | still between (walk) | audited calls | same neighbour sets | walk has extra sets, all linearly dependent (no region) | walk has other extra sets, no real positive multiplier (walk wandered on a noise multiplier) | walk has other extra sets, a real positive multiplier exists | enumeration has a set the walk lacks | walk incomplete | enumeration undecided (back to the walk) | P- empty with a positive multiplier decided zero | of those handed to the walk | walk calls left |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 0 | 0 | 10602 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 28576 | 0 | 996 |

### High-dimension 3v: pivots in the undecided band, decided by the dependency residual rho = r'Q^-1 r / M_cc (zero when rho <= 1e-20)

| problem | gap calls | decided zero | left to the walk | decade histogram of rho (decade: calls; 0 is rho in [0.1, 1), 40 is 1e-40 and below) |
|---|---:|---:|---:|---|
| masses5_N4 | 9617 | 9596 | 21 | 15: 21, 20: 3, 21: 93, 22: 680, 23: 1724, 24: 2042, 25: 1754, 26: 1163, 27: 357, 28: 231, 29: 178, 30: 36, 31: 12, 32: 6, 33: 2, 34: 7, 35: 18, 36: 60, 37: 56, 38: 19, 39: 9, 40: 1146 |

### High-dimension 3w: Case-2 calls refused by the rank-1 enumeration, by reason (1 shape, 2 slack row, 3 pivot, 4 z column of row c, 5 symmetry, 6 band multiplier, 9 empty P-, 0 none recorded)

| problem | refused | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 9 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 996 | 0 | 935 | 0 | 21 | 0 | 0 | 0 | 0 |

### High-dimension 3y: rank-1 member LPs that ended undecided (the call goes to the walk)

| problem | undecided member LPs | forced calls with a z-column entry above 1e-8 |
|---|---:|---:|
| masses5_N4 | 40 | 6256 |

### High-dimension 3z: facets of `adjacent` with a single vanishing row and a measure in (1e-6, 1e-3] on the branch tve <= PTOL, asked of the rows (`refined_dependency`), by the answer

| problem | facets asked | rho <= 1e-19 (to Case 2) | rho >= 1e-18 (toggle) | between (toggle) |
|---|---:|---:|---:|---:|
| masses5_N4 | 73103 | 45 | 73058 | 0 |

### High-dimension 3x: refined multipliers left in the band (nu between 1e-12 and 1e-6), by decade of nu

| problem | 6 | 7 | 8 | 9 | 10 | 11 | 12 | below |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 9126 | 1476 | 0 | 0 | 0 | 0 | 0 | 0 |

### High-dimension 4: vertex clipping (`clip_flags`) outcomes per call

| problem | algorithm | clip calls/region | ok | nt outside 2..=6 | more than 128 hyperplanes | infinite box | more than 600 vertices | too few vertices | vertex violates a row | redundancy LPs/region |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 1.00 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 46.7 |

### High-dimension 5: candidates and facet steps per region

| problem | algorithm | regions | candidates tried/region | duplicates/region | neighbour LP+QP/region | feasibility LP/region |
|---|---|---:|---:|---:|---:|---:|
| masses5_N4 | mplcp | 44263 | 2.2 | 0.0 | 3.7 | 0.0 |
