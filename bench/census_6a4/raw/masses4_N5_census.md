### Overview

| problem | algorithm | regions | solve ms | LPs | LPs/region | QPs | LP time / solve | build kept | build dup | build empty |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 68286 | 114146.1 | 4776262 | 69.9 | 882 | 84% | 68728 | 2587 | 0 |

### Share of LP count (and of LP time) by purpose

| problem | algorithm | redundancy | feasibility | neighbour | chebyshev | bbox | init | other |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 70% (28%) | - | 4% (2%) | 3% (48%) | 22% (23%) | 0% (0%) | 0% (0%) |

### Share of total solve time by purpose (LP+QP time) and Amdahl bound 1/(1-f)

| problem | algorithm | LP+QP / solve | redundancy | feasibility | neighbour | chebyshev | bbox | init | other |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 84% | 23% (x1.30) | - | 2% (x1.02) | 40% (x1.67) | 19% (x1.24) | 0% (x1.00) | 0% (x1.00) |

### Region construction (inside gen_cr_*): share of solve time and Amdahl bound if its LPs are cut

| problem | algorithm | construction / solve | of which LP | non-LP part | x if LP -50% | x if LP -80% | x if LP -100% | x if construction free |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 45% | 42% | 3% | 1.27 | 1.51 | 1.73 | 1.83 |

### QP solves by purpose

| problem | algorithm | QPs | by purpose |
|---|---|---:|---|
| masses4_N5 | mplcp | 882 | init 882 (837 infeasible, 8.8 ms) |

### Redundancy removal (rows entering, kept, decided without an LP, tested by LP)

| problem | algorithm | region builds | rows in | rows in / build | kept / build | no LP | LP | LP rows infeasible (redundant) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 68728 | 7025503 | 102.2 | 22.2 | 3687611 (52%) | 3337892 (48%) | 3232035 |

### Combinatorial candidates

| problem | algorithm | generated | pruned by list | rank deficient | accepted by witness | tested by LP | LP infeasible |
|---|---|---:|---:|---:|---:|---:|---:|

### High-dimension 1: cost per region

| problem | algorithm | regions | solve ms | us/region | LP/region | QP/region | LP+QP share | facets/region | build ms/region |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 68286 | 114146 | 1672 | 69.9 | 0.0 | 84% | 22.3 | 2.23 |

### High-dimension 2: LP calls per region by purpose (time share of solve in brackets)

| problem | algorithm | redundancy | feasibility | neighbour | chebyshev | bbox | init | other |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 48.9 (23%) | - | 2.9 (2%) | 2.4 (40%) | 15.7 (19%) | 0.0 (0%) | 0.0 (0%) |

### High-dimension 3: mplcp neighbour search (per `adjacent` call) and time split

| problem | regions | adjacent/region | no zero row | Case 1 fast | Case 2 | us/call none | us/call fast | us/call Case 2 | Case 2 share of adjacent time | neighbour search | region build | tableau update | rest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 68286 | 14.5 | 7% | 16% | 78% | 2.3 | 3.2 | 13.7 | 94% | 11% | 88% | 0% | 1% |

### High-dimension 3b: mplcp candidates that end at a known region

| problem | candidates/region | fast returned | fast already seen | slow returned | slow already seen | adjacent calls with candidates | all seen (fast) | all seen (slow) | clip rows sharing a hyperplane/region |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 1.7 | 28657 | 0% | 85455 | 3% | 1.6/region | 0% | 3% | 0.0 |

### High-dimension 3c: mplcp `pivot_facet` (degenerate slow path)

| problem | calls/region | Case-1 iters | Case-2 iters | branches | cut by lex_nonneg | Chebyshev LPs | empty facet | repeated basis | depth 0/1/2/3/4/5/6/7+ | depth>6 returns | iteration-limit exits |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|
| masses4_N5 | 0.1 | 8166 | 1516 | 33263 | 3% | 199941 | 201% | 2% | 2325/197/113/44/46/87/81/1394 | 0 | 0 |

### High-dimension 3d: mplcp facet certificate (RPOPT_CERT=1 skips, 2 audits; asked only for Case-2 facets)

| problem | regions | Case-2 facets/region | certified | search skipped | audit: search also found a new region | check us/facet | check share of solve |
|---|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3e: mplcp Case-2 leaf pruning, sub-facet hints and walk limits

| problem | regions | LP/region | Chebyshev LPs/region in pivot_facet | leaf branches skipped | leaves kept | leaves with own centre | old hint inside / outside the leaf sub-facet | cycle stops | budget stops | fallbacks found / failed |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---|
| masses4_N5 | 68286 | 69.9 | 2.9 | 8 (1%) | 715 | 791 | 160 / 2865 | 0 | 8 | 36 / 234 |

### High-dimension 3f: mplcp sub-facet witnesses (non-leaf Case-2 branches accepted without a Chebyshev LP)

| problem | regions | Chebyshev LPs/region in pivot_facet | branches accepted by a witness | of which piece = parent | candidates tried, none cleared | LPs found empty |
|---|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 68286 | 2.9 | 1197 (1%) | 170 | 30442 | 402733 |

### High-dimension 3g: mplcp Case-2 calls by class (rank-1 census)

| problem | Case-2 calls | one slack row, zero pivot, slack columns zero | one slack row, zero pivot, slack columns not zero | one slack row, other | one multiplier row | two rows | three or more rows | time share of the same classes (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| masses4_N5 | 765732 | 32 (0%) | 59 (0%) | 0 (0%) | 0 (0%) | 788 (0%) | 1446 (0%) | 6 / 1526 / 0 / 0 / 28 / 65 |

### High-dimension 3h: mplcp rank-1 calls (one slack row, zero pivot, slack columns zero): |P-|, the candidate set S, depth of the current walk

| problem | calls | |P-| = 0 / 1 / 2 / 3 / 4 / 5 / 6 / 7+ | members of S | already in Seen | calls with all of S in Seen | unseen members with an empty sub-facet | unseen with a nonempty sub-facet | calls with a structural tie | current walk depth 0 / 1 / 2 / 3-5 / 6+ |
|---|---:|---|---:|---:|---:|---:|---:|---:|---|
| masses4_N5 | 32 | 0 / 5 / 13 / 10 / 2 / 2 / 0 / 0 | 79 | 58 (73%) | 17 (53%) | 21 | 0 | 0 | 1 / 31 / 0 / 0 / 0 |

### High-dimension 3i: mplcp rank-1 enumeration of Case 2

| problem | Case-2 calls | answered by the enumeration | handed to the walk | candidates emitted | members dropped as known | emitted on a witness | sub-facet LPs | members with an empty sub-facet | neighbour LPs/region | distinct active sets tested | repeated tests | of which empty | fast path by relative pivot | pivot measure in the gap | fast path demoted to rank-1 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 765732 | 763413 | 2325 | 67974 | 813993 | 7850 | 197457 | 372703 | 2.9 | 228038 | 212639 | 209992 | 86023 | 14239 | 0 |

### High-dimension 3j: parametric_daqp active-set tests and region builds

| problem | regions | solve ms | tests/region | LICQ violated | empty | nonempty | empty before any DAQP solve | DAQP solves (stage 1 / stage 2) | LP fallbacks | ms in the tests | of which DAQP | of which LDL | ms in gen_cr_from_kkt | us per test | us per DAQP solve | other ms |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|

### High-dimension 3k: mplcp sub-facet emptiness tests answered by DAQP

| problem | regions | solve ms | DAQP empty / region | sent on to the LP / region | share answered by DAQP | us per DAQP test | LPs / region |
|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 68286 | 114146 | 3.87 | 0.77 | 83% | 8.30 | 2.9 |

### High-dimension 3l: mplcp Case-2 cost by component (rank-1 = case 2, walk = case 3)

Per `adjacent` call that ended in the case. `us` is microseconds per call, `al` allocations per call. The census overhead (basis_seen, rank-1 probe, tested map, hint check) is taken out of the total and of the rest. Timer cost per lap is in the last column; every lap costs two clock reads and counter updates, so components with many laps are inflated by about that much per lap.

**masses4_N5** (68286 regions, solve 114146 ms, 11.2 Case-2 calls/region, lap cost 77 ns)

| case | component | us/call | al/call | KB/call | laps/call | share of solve |
|---|---|---:|---:|---:|---:|---:|
| rank-1 (2) | **total** (763407 calls, census removed) | 11.41 | 44.4 | 6.9 | - | 8% |
| rank-1 (2) | pre | 2.22 | 0.0 | 0.0 | 1.0 | 1% |
| rank-1 (2) | gate | 0.30 | 0.2 | 0.0 | 1.0 | 0% |
| rank-1 (2) | rank-1 entry/members/lambda | 0.47 | 0.0 | 0.0 | 0.8 | 0% |
| rank-1 (2) | rank-1 facet polytope | 1.26 | 28.8 | 2.9 | 0.3 | 1% |
| rank-1 (2) | rank-1 member cuts | 0.28 | 5.1 | 2.8 | 0.6 | 0% |
| rank-1 (2) | rank-1 output | 0.02 | 0.2 | 0.0 | 0.1 | 0% |
| rank-1 (2) | Seen lookups (leaf) | 1.47 | 6.2 | 0.3 | 1.6 | 1% |
| rank-1 (2) | witness tests | 0.06 | 0.0 | 0.0 | 0.6 | 0% |
| rank-1 (2) | DAQP tests | 2.05 | 0.0 | 0.0 | 0.6 | 1% |
| rank-1 (2) | Chebyshev LPs | 2.18 | 1.4 | 0.7 | 0.3 | 1% |
| rank-1 (2) | rest (untimed code, timer cost) | 1.10 | 2.5 | 0.2 | - | 1% |
| walk (3) | **total** (2325 calls, census removed) | 697.36 | 233.5 | 1595.8 | - | 1% |
| walk (3) | pre | 2.59 | 0.0 | 0.0 | 1.0 | 0% |
| walk (3) | gate | 0.10 | 0.3 | 0.0 | 1.0 | 0% |
| walk (3) | rank-1 try (failed) | 1.47 | 1.0 | 0.1 | 1.0 | 0% |
| walk (3) | walk setup | 11.99 | 82.6 | 9.3 | 2.0 | 0% |
| walk (3) | walk prelude (P, Z sets) | 15.91 | 45.2 | 16.0 | 5.4 | 0% |
| walk (3) | Case-1 lex choice | 2.90 | 16.6 | 11.4 | 3.5 | 0% |
| walk (3) | Case-2 Gamma tests | 20.79 | 6.7 | 13.9 | 15.0 | 0% |
| walk (3) | pivots | 8.07 | 4.4 | 6.3 | 4.4 | 0% |
| walk (3) | tableau clones | 2.65 | 4.4 | 60.7 | 0.9 | 0% |
| walk (3) | cycle key | 0.32 | 3.7 | 2.6 | 4.4 | 0% |
| walk (3) | Seen lookups (leaf) | 34.82 | 57.3 | 1429.4 | 13.9 | 0% |
| walk (3) | witness tests | 33.75 | 0.4 | 0.0 | 13.5 | 0% |
| walk (3) | DAQP tests | 472.58 | 0.0 | 0.4 | 13.4 | 1% |
| walk (3) | Chebyshev LPs | 82.12 | 6.2 | 43.3 | 1.1 | 0% |
| walk (3) | leaf output | 0.49 | 2.4 | 0.3 | 1.3 | 0% |
| walk (3) | stack handling | 0.35 | 0.7 | 1.0 | 3.2 | 0% |
| walk (3) | post-walk | 0.32 | 0.6 | 0.1 | 2.0 | 0% |
| walk (3) | rest (untimed code, timer cost) | 6.13 | 1.0 | 1.0 | - | 0% |


### High-dimension 3m: mplcp walk Chebyshev LPs against the parent piece (warm-start potential)

| problem | walk LPs | polytope rows (child) | rows added: 0 / 1 / 2 / 3+ | cold pivots/LP | with a parent point | child rows the point violates (all / added) | point inside child | cold pivots on those | shifted-start pivots/LP | shifted us/LP | cold us/LP | same decision and radius |
|---|---:|---:|---|---:|---:|---|---:|---:|---:|---:|---:|---:|

### High-dimension 3n: mplcp walk calls by class of vanishing rows (time without census work)

| problem | class | walk calls | share of calls | us/call | share of solve | LP share of class time | DAQP share | Gamma share |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 1 slack, zero pivot | 5 | 0% | 449 | 0% | 6% | 1% | 1% |
| masses4_N5 | 1 slack, pivot in gap | 27 | 1% | 149 | 0% | 37% | 4% | 1% |
| masses4_N5 | 1 slack, nonzero pivot | 59 | 3% | 25814 | 1% | 12% | 72% | 3% |
| masses4_N5 | 2 z | 788 | 34% | 35 | 0% | 0% | 0% | 0% |
| masses4_N5 | 3 or more | 1446 | 62% | 44 | 0% | 0% | 0% | 0% |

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
| masses4_N5 | 765732 | 763413 | 2325 | 82562 | 61696 | 1470 | 53040 | 9651 |

### High-dimension 3j: mplcp tableau rebuilds refused

| problem | regions | `tableau_for` refusals | of which pivot / M_ii above 1e-6 | regions popped without a tableau (neighbour search skipped) | `candidate_law`: fresh tableau refused | `candidate_law`: one-pivot step below 1e-9| bases accepted in the second pivot order | tableaux rebuilt for popped children (tableau budget) | entries set to zero as rounding noise |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 68286 | 418 | 0 | 0 | 376 | 0 | 0 | 27051 | 0 |

### High-dimension 3t: gap-band multipliers recomputed from the original data (Gram solve plus 2 refinement steps)

| problem | gap-band calls | entries in the band | refined nu <= 1e-12 (noise) | refined nu >= 1e-6 (real) | still between | calls with every entry decided | us per recomputation | large entries compared | disagreeing | tableau zeros not zero when refined | refined nu decade of the band entries (1e0 ... 1e-14, below) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|

### High-dimension 3u: refined multipliers in the enumeration, and the audit against the walk

| problem | band entries decided zero | decided real | still between (walk) | audited calls | same neighbour sets | walk has extra sets, all linearly dependent (no region) | walk has other extra sets, no real positive multiplier (walk wandered on a noise multiplier) | walk has other extra sets, a real positive multiplier exists | enumeration has a set the walk lacks | walk incomplete | enumeration undecided (back to the walk) | P- empty with a positive multiplier decided zero | of those handed to the walk | walk calls left |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 0 | 0 | 9153 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50497 | 0 | 2325 |

### High-dimension 3v: pivots in the undecided band, decided by the dependency residual rho = r'Q^-1 r / M_cc (zero when rho <= 1e-20)

| problem | gap calls | decided zero | left to the walk | decade histogram of rho (decade: calls; 0 is rho in [0.1, 1), 40 is 1e-40 and below) |
|---|---:|---:|---:|---|
| masses4_N5 | 24774 | 24748 | 26 | 13: 3, 15: 6, 16: 15, 17: 2, 20: 143, 21: 709, 22: 2456, 23: 4160, 24: 5551, 25: 4817, 26: 2860, 27: 772, 28: 554, 29: 210, 30: 89, 31: 81, 32: 70, 33: 52, 34: 60, 35: 85, 36: 175, 37: 141, 38: 92, 39: 39, 40: 1632 |

### High-dimension 3w: Case-2 calls refused by the rank-1 enumeration, by reason (1 shape, 2 slack row, 3 pivot, 4 z column of row c, 5 symmetry, 6 band multiplier, 9 empty P-, 0 none recorded)

| problem | refused | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 9 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 2325 | 0 | 2234 | 0 | 26 | 59 | 0 | 0 | 0 |

### High-dimension 3y: rank-1 member LPs that ended undecided (the call goes to the walk)

| problem | undecided member LPs | forced calls with a z-column entry above 1e-8 |
|---|---:|---:|
| masses4_N5 | 6 | 41264 |

### High-dimension 3z: facets of `adjacent` with a single vanishing row and a measure in (1e-6, 1e-3] on the branch tve <= PTOL, asked of the rows (`refined_dependency`), by the answer

| problem | facets asked | rho <= 1e-19 (to Case 2) | rho >= 1e-18 (toggle) | between (toggle) |
|---|---:|---:|---:|---:|
| masses4_N5 | 58903 | 604 | 58299 | 0 |

### High-dimension 3x: refined multipliers left in the band (nu between 1e-12 and 1e-6), by decade of nu

| problem | 6 | 7 | 8 | 9 | 10 | 11 | 12 | below |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 8085 | 943 | 80 | 0 | 17 | 28 | 0 | 0 |

### High-dimension 4: vertex clipping (`clip_flags`) outcomes per call

| problem | algorithm | clip calls/region | ok | nt outside 2..=6 | more than 128 hyperplanes | infinite box | more than 600 vertices | too few vertices | vertex violates a row | redundancy LPs/region |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 1.01 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 48.9 |

### High-dimension 5: candidates and facet steps per region

| problem | algorithm | regions | candidates tried/region | duplicates/region | neighbour LP+QP/region | feasibility LP/region |
|---|---|---:|---:|---:|---:|---:|
| masses4_N5 | mplcp | 68286 | 1.6 | 0.0 | 2.9 | 0.0 |
