# Failed builds again: masses4_N3, masses4_N4, masses5_N3 (and masses4_N5, masses5_N4 re-run) on main a6a7e48

Diagnosis only, no solver change. Tree: a6a7e48 plus the `fb_diag` port of `failbuild-diag` (e557f00; branch `diag2-flame`, commit 7605629 and later, not for merge). The instrumentation is compiled out without `--features fb_diag`; the tool is `examples/fb_diag.rs`. One cold solve per problem, gate profile (shares count, not seconds), 1 CPU, `RAYON_NUM_THREADS=1`, nodes a001 (load 72 to 75) and a004 (load 50). The first diagnosis is `mplcp_failed_builds.md` (main f3a0307; masses4_N5 and masses5_N4 only).

What the port added: the facet-pair certificate of main (`FACET_PAIR`, fraction 0.85) returns before the Chebyshev LPs, so those calls used to leave no record; they are now recorded as cause 7 ("facet-pair certificate, both LPs skipped") with their time. The tables of structure (pairs, warm against cold) cover only the calls that still reach the LPs, i.e. the remainder after the certificate. `fb_diag` also prints the walk counters and, since this round, the time of `lex_lemke` (gated). Region counts of the runs equal goal status 4 (2,954; 16,343; 5,273) and the `flame_solve` profiling binary without the feature returned the same counts.

## Answer

1. **No-region builds are now 7.6% to 12.6% of the solve on all five problems** (masses4_N3 7.6%, masses4_N4 12.0%, masses5_N3 7.7%, masses4_N5 12.6%, masses5_N4 11.7%). At diagnosis 1 they were 33.5% (masses4_N5) and 45.3% (masses5_N4). Facet-pair at 0.85, together with layer 1 and rank1-cost, removed about 21 and 34 points, as the ceilings of diagnosis 1 predicted (22.0% and 36.9% saved by the certificate alone).
2. **The certificate decides 15% to 29% of the refused candidates by count** (215 of 940, 1,530 of 8,601, 1,153 of 4,037, 7,606 of 51,340, 11,630 of 56,328) at 0.35% to 0.45% of the solve, because it skips both LPs. Diagnosis 1 had estimated 45% and 65% of the refused Chebyshev-stage calls (by count); the fraction 0.85 and the facet-row condition catch about a third of that.
3. **What remains is the same kind of candidate, not a new kind.** In every problem the rows of the refused call hold the parent facet and its exact opposite in 4.3 to 6.5% of the solve (class "has both"), with a pair bound between 1e-8 and 1e-6 (4.7 to 7.9% of the solve), so the bound cannot prove the radius, and the cold LP then ends at a radius below 1e-8 (classes A, B, C: 5.1 to 6.5% of the solve) or fails (Undecided or no point: 0.6 to 4.2%). Classes by final outcome: Empty 3.7 to 6.9%, Thin 2.5 to 3.2%, Undecided 0.1 to 2.0%, Singular 0.1 to 0.9%, memo skip 0 to 0.5%.
4. **The facet-pair margin costs 0.4 to 0.74% of the solve.** Refused calls with a facet-pair bound between 0.85e-8 and 1e-8 (fired at fraction 1, not at 0.85): 41, 133, 96, 631 and 847 calls. The smallest bound of a built region is 9.817e-9 (masses4_N3, one region), 1.006e-8, 1.025e-8, 1.000e-8 and 1.000e-8 in the others, so 0.85 is the margin that keeps the one built region at 9.8e-9 on masses4_N3 (and the QP-confirmed slivers at 9.09e-9 and 8.71e-9 of `mplcp_thin_check.md`).
5. **The largest remaining cost per call is a tail.** Refused Chebyshev stages of 1 ms or more are 4% to 10% of the refused calls (27, 367, 88, 3,122, 2,533 calls) and 3.4%, 6.6%, 3.9%, 8.1% and 7.7% of the solve. Undecided cold LPs are 0.12% (masses4_N3) to 3.4% (masses5_N4).
6. **Failed builds do not explain the masses4_N3, masses4_N4, masses5_N3 losses; `lex_lemke` does.** A second table below puts the five solves side by side: the share of `lex_lemke` is 1.2%, 10.7%, 12.6%, 28.2% and 28.1% (it was absent before audit-lp's e3fac37). See `mplcp_flame_2.md` for the bisect.

## What changed since diagnosis 1

masses4_N5 and masses5_N4, the two problems of diagnosis 1 (old: main f3a0307, node a007 load 30; new: a6a7e48, nodes a001 and a004 load 50 to 75; shares are within each run, absolute times are not comparable).

| | masses4_N5 old | masses4_N5 now | masses5_N4 old | masses5_N4 now |
|:--|--:|--:|--:|--:|
| solve (s, gate, with recording) | 111.6 | 165.8 | 149.9 | 181.9 |
| candidate builds | 111,291 | 119,625 | 95,418 | 100,590 |
| no-region candidates | 43,006 | 51,340 | 51,156 | 56,328 |
| time of no-region candidates (s) | 37.4 | 20.9 | 67.8 | 21.3 |
| **share of the solve** | **33.5%** | **12.6%** | **45.3%** | **11.7%** |
| warm Chebyshev LP, share | 14.2% | 4.6% | 19.1% | 4.2% |
| cold Chebyshev LP, share | 16.9% | 5.9% | 24.2% | 5.8% |
| Empty | 19.3% | 6.9% | 22.6% | 5.8% |
| Singular | 6.0% | 0.7% | 8.6% | 0.9% |
| Thin (final) | 5.0% | 2.5% | 4.7% | 2.6% |
| Undecided | 1.9% | 2.0% | 5.4% | 2.0% |
| rank-1 member, share (refusal rate) | 20.1% (38%) | 5.5% (38%) | 29.5% (54%) | 6.0% (54%) |
| Case-1 basis only, share (refusal rate) | 11.0% (83%) | 2.6% (83%) | 15.0% (90%) | 2.5% (90%) |
| Case-1 toggle, share (refusal rate) | 2.1% (17%) | 4.0% (29%) | 0.7% (11%) | 2.8% (27%) |
| cold ending: undecided, share | 8.1% | 3.3% | 16.0% | 3.4% |
| refusals with both facet rows, warm+cold share | 26.6% | 6.2% | 39.0% | 6.2% |

* **The time per refused candidate fell by half or more** (masses4_N5 869 to 408 us; masses5_N4 1,326 to 378 us) while the count rose by 19% and 10%. The certificate is cheap on the calls it decides, and the LPs of the rest are shorter in the tail: the median warm LP is unchanged (44 to 45 us and 65 to 71 us), the mean fell (334 to 201 us and 545 to 299 us), and the calls of 5 ms or more were 13.6% and 24.9% of the solve then, 2.7% and 2.9% now.
* **Refusal rates by generator did not change** (rank-1 members 38% and 54%, Case-1 basis only 83% and 90%), so the candidates are the same; what changed is the cost of refusing them. The Case-1 toggle's refusal rate rose from 17% and 11% to 29% and 27% (not investigated; the toggle candidates are now numerous, 33,729 and 16,379, and the certificate counts them as refused calls).
* **The solve itself got longer** (111.6 to 165.8 s and 149.9 to 181.9 s) although no-region time fell by 16 and 46 s: the extra time is outside the builds. `lex_lemke` takes 46.7 s and 51.1 s of it. Load differs (30 against 50 to 75), so only the shares are comparable. The same old tree with `lex_lemke` timed (instrumented gate build, job 46048406, array 46048408) spends 1.5 s in 270 calls (1.2%) on masses4_N5.

## 1. The five solves side by side

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| solve (s; gate profile with recording) | 1.7 | 17.7 | 8.7 | 165.8 | 181.9 |
| regions | 2,954 | 16,343 | 5,273 | 68,286 | 44,263 |
| candidate builds (per region) | 3,893 (1.32) | 24,943 (1.53) | 9,309 (1.77) | 119,625 (1.75) | 100,590 (2.27) |
| no-region candidates (refusal rate) | 940 (24.1%) | 8,601 (34.5%) | 4,037 (43.4%) | 51,340 (42.9%) | 56,328 (56.0%) |
| built regions, share of the solve | 77.2% | 65.3% | 69.0% | 41.9% | 48.0% |
| **no-region candidates, share of the solve** | **7.6%** | **12.0%** | **7.7%** | **12.6%** | **11.7%** |
| `lex_lemke` (walk probes), share of the solve | 1.2% | 10.7% | 12.6% | 28.2% | 28.1% |
| rest (search, neighbours, dedupe, margin and release checks) | 14.0% | 11.9% | 10.6% | 17.2% | 12.2% |
| `lex_lemke` calls | 327 | 4,017 | 1,428 | 41,799 | 38,703 |

## 2. No-region candidates by final outcome and by last call (share of the solve)

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| Empty | 4.18% | 6.64% | 3.67% | 6.93% | 5.75% |
| Singular | 0.12% | 0.67% | 0.35% | 0.73% | 0.87% |
| Thin (final) | 3.21% | 3.15% | 2.96% | 2.50% | 2.59% |
| Undecided | 0.09% | 1.31% | 0.58% | 1.99% | 2.01% |
| memo skip | 0.01% | 0.20% | 0.19% | 0.41% | 0.48% |

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| cold radius at most 1e-8 | 6.56% (568) | 7.89% (4060) | 6.03% (1362) | 7.15% (19194) | 6.79% (16896) |
| cold LP gave no point | 0.59% (54) | 2.96% (1069) | 0.92% (97) | 4.19% (9111) | 3.66% (4237) |
| singular law | 0.12% (103) | 0.67% (1934) | 0.35% (1425) | 0.73% (15220) | 0.87% (23558) |
| facet-pair certificate (LPs skipped) | 0.35% (215) | 0.45% (1530) | 0.45% (1153) | 0.36% (7606) | 0.39% (11630) |
| built, refused later | - (-) | 0.05% (8) | - (-) | 0.20% (209) | 0.01% (7) |

Time inside the no-region candidates:

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| law and rows | 0.30% | 0.35% | 0.34% | 0.28% | 0.28% |
| warm Chebyshev | 2.53% | 4.07% | 2.60% | 4.58% | 4.22% |
| cold Chebyshev | 3.54% | 5.70% | 3.65% | 5.90% | 5.82% |
| rest of build_region | 0.32% | 0.57% | 0.35% | 0.66% | 0.42% |
| rest of build_cand | 0.92% | 1.34% | 0.80% | 1.21% | 0.97% |

By generator (no-region share of the solve; refusal rate):

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| Case-1 toggle | 1.24%; 7.2% | 3.10%; 21.4% | 0.68%; 9.9% | 4.00%; 29.2% | 2.80%; 26.7% |
| Case-1 basis only | 1.47%; 49.1% | 1.63%; 78.2% | 1.01%; 76.0% | 2.55%; 83.3% | 2.54%; 90.3% |
| rank-1 member | 4.90%; 27.8% | 7.11%; 33.4% | 6.01%; 44.3% | 5.49%; 37.7% | 6.01%; 53.6% |
| layer-1 fallback | 0.00%; 0.0% | 0.01%; 55.6% | 0.00%; 100.0% | 0.07%; 73.2% | 0.04%; 86.5% |
| walk leaf | 0.01%; 66.7% | 0.16%; 83.3% | 0.04%; 71.4% | 0.46%; 90.9% | 0.26%; 86.3% |
| Across probe | 0.00%; 0.0% | 0.01%; 19.6% | 0.00%; 0.0% | 0.04%; 32.2% | 0.06%; 60.3% |

## 3. Remaining classes after the facet-pair certificate

These are the calls that reach the Chebyshev LPs. By how the cold LP ends:

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| infeasible proof | 0.33% | 1.06% | 0.14% | 1.15% | 0.86% |
| undecided | 0.12% | 2.21% | 0.99% | 3.32% | 3.38% |
| radius A | 0.18% | 0.37% | 0.26% | 0.36% | 0.36% |
| radius B | 2.67% | 3.38% | 2.22% | 3.35% | 3.05% |
| radius C | 2.76% | 2.73% | 2.65% | 2.27% | 2.39% |

Classes A, B, C are cold radius below 1e-12, in [1e-12, 1e-9) and in [1e-9, 1e-8]: the builder's radius rule (r at most 1e-8) refuses all three; A is retried under the active-set law, B is Empty, C is Thin. "Undecided" is an LP that ran to its iteration limit or ended in a ray it could not verify; the candidate is refused as Undecided, which the retry may rescue.

Flat pairs not caught. The upper bound of the Chebyshev radius from the best near-opposite pair of rows, `(w + |e_i + e_j| R) / 2` with `w = f_i + f_j` and `R` the radius of the parameter box (calls, share of the solve):

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| pair, bound <= 1e-8 | 0.70% (62) | 1.11% (435) | 0.87% (152) | 1.06% (2493) | 1.17% (2066) |
| pair, bound in (1e-8 | 4.68% (480) | 7.24% (3823) | 5.18% (1272) | 7.46% (19605) | 7.91% (18469) |
| pair, bound in (1e-6 | 0.49% (102) | 1.19% (1446) | 0.16% (120) | 1.77% (11305) | 0.90% (4691) |
| pair, bound above | 0.20% (38) | 0.21% (668) | 0.04% (50) | 0.19% (5140) | 0.05% (1048) |

The first row is the general pair test (any two near-opposite rows), which includes calls the facet-pair test (a row near the parent facet and one near its opposite, at 0.85e-8) did not fire on. The row with a bound in (1e-8, 1e-6] is the bulk (4.7 to 7.9% of the solve): the pair is exactly antiparallel (angle at most 1e-12 in almost every call, as in diagnosis 1) but its gap is 1e-8 to 1e-6, so a bound from two rows cannot prove r <= 1e-8 although the cold LP ends there. Of the facet-pair test, 0.40 to 0.74% of the solve is the 0.85 margin (bound between 0.85e-8 and 1e-8). Relation to the parent facet:

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| has the opposite row only | 1.75% (236) | 3.28% (2999) | 1.50% (439) | 4.14% (21234) | 3.77% (11021) |
| has both | 4.32% (442) | 6.46% (3315) | 4.76% (1155) | 6.18% (15739) | 6.18% (14914) |
| neither | 0.01% (4) | 0.02% (58) | 0.00% (0) | 0.15% (1517) | 0.08% (339) |

Cost of one refused Chebyshev stage (warm plus cold):

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| < 50 us | 0.26% (109) | 0.11% (474) | 0.00% (5) | 0.05% (2243) | 0.00% (106) |
| 50 to 200 us | 2.35% (545) | 2.82% (5367) | 1.85% (1333) | 1.93% (30789) | 1.26% (16396) |
| 0.2 to 1 ms | 0.02% (1) | 0.23% (164) | 0.50% (168) | 0.38% (2389) | 1.16% (7239) |
| 1 to 5 ms | 3.44% (27) | 4.84% (311) | 2.67% (72) | 5.39% (2529) | 4.75% (1957) |
| 5 ms or more | 0.00% (0) | 1.76% (56) | 1.23% (16) | 2.72% (593) | 2.87% (576) |

Warm LP against cold LP:

| | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 |
|:--|--:|--:|--:|--:|--:|
| warm proved infeasible; cold refused | 0.22% (71) | 0.52% (1246) | 0.13% (96) | 0.62% (10171) | 0.44% (3695) |
| warm undecided; cold refused | 0.10% (40) | 0.90% (899) | 0.25% (102) | 1.57% (8057) | 1.49% (4863) |
| warm undecided; cold built | 0.23% (6) | 0.06% (18) | 0.04% (4) | 0.11% (211) | 0.11% (151) |
| warm verified r <= 1e-8; cold no point | 0.00% (2) | 0.71% (54) | 0.53% (19) | 0.74% (312) | 1.02% (429) |
| warm verified r <= 1e-8; cold other class | 0.01% (4) | 0.16% (162) | 0.02% (23) | 0.16% (850) | 0.12% (670) |
| warm verified r <= 1e-8; cold radius above | 0.01% (1) | 0.03% (8) | 0.00% (2) | 0.01% (66) | 0.00% (14) |
| warm verified r <= 1e-8; cold same class | 3.22% (565) | 3.42% (3996) | 2.72% (1354) | 2.89% (18743) | 2.86% (16621) |

## 4. What would cost more to certify

* **Radius in [1e-12, 1e-8] with a pair bound above 1e-8 (the 4.7 to 7.9% row).** A certificate needs a lower-dimensional dual (more than two rows), that is a small Farkas or Chebyshev dual; it costs about what the warm LP costs (median 30 to 65 us, mean 66 to 545 us at diagnosis 1), so it saves only if the support is found without an LP.
* **Undecided cold LPs (0.12% to 3.4% of the solve).** The LP stopped without a verified answer; certifying means a more robust LP (more iterations, exact or rational verification) or the Farkas acceptance of lp-cert2 on a longer pivot budget. This is the one class where certifying costs more than the LP now costs.
* **The long tail (1 ms or more; 3.4 to 8.1% of the solve in 4 to 10% of the refused calls).** These are the LPs on nearly flat polytopes with many rows (68 rows on average on masses4_N3); neither a start point nor a bound shortens them; only avoiding the LP does.
* **Thin classes B and C (2.2 to 3.4% and 2.3 to 2.8% of the solve).** Real thin regions and noise are separated only by the radius threshold; certifying them as empty at 1e-8 is the pair test above, which stops at the gap.
* **Singular law after the retry (0.1 to 0.9%).** Small; cheap already (23 to 78 us per candidate).

## 5. Ranked remaining levers, with measured ceilings (share of the solve; upper bounds)

| rank | lever | masses4_N3 | masses4_N4 | masses5_N3 | masses4_N5 | masses5_N4 | note |
|--:|:--|--:|--:|--:|--:|--:|:--|
| 1 | avoid or cheapen the walk's `lex_lemke` probes (not a failed-build lever; see `mplcp_flame_2.md`) | 1.2% | 10.7% | 12.6% | 28.2% | 28.1% | wall share of the call; 0.4 to 2.5% of the probes produce a build |
| 2 | cold-LP skip when the warm LP is a verified optimum of the same class (b) | 3.2% | 4.1% | 3.3% | 3.6% | 3.9% | changes the retry class of 4 to 850 calls and decides 1 to 66 calls the other way, so it is not sound as a plain rule; only the same-class cases are |
| 3 | decide the (1e-8, 1e-6] pair-bound calls without an LP | 4.7% | 7.2% | 5.2% | 7.5% | 7.9% | upper bound; no cheap test is known |
| 4 | the whole warm LP of refused calls (a better start) | 2.5% | 4.1% | 2.6% | 4.6% | 4.2% | the cold LP from another start costs the same; a start does not shorten a flat LP |
| 5 | remaining facet-pair margin (fraction 0.85 to 1.0) | 0.5% | 0.5% | 0.6% | 0.4% | 0.7% | fraction must stay below 0.87 (QP-confirmed slivers) and the one built region at 9.8e-9 |
| 6 | Undecided cold LPs | 0.1% | 2.2% | 1.0% | 3.3% | 3.4% | needs a more robust LP |

The four levers 2 to 5 overlap (they all concern the same refused LPs); their sum is not a ceiling. The whole Chebyshev stage of the refused calls that reach it, which bounds levers 2 to 6 together, is 6.1%, 9.8%, 6.3%, 10.5% and 10.0% of the solve (masses4_N3, masses4_N4, masses5_N3, masses4_N5, masses5_N4).

## 6. Runs

Sources: `git archive` of tree 7605629 and later commits of `diag2-flame`, extracted with `tar -m`, built in node-local `/tmp/$USER-df-<jobid>` under `timeout 20m cargo build --profile gate --features fb_diag --example fb_diag` (job names `df_build`, singleton; jobs 46045007, 46045739, 46047864), binary copied to `/scratch/negishi/hsuhsing/diag2f/bin/` (md5 `a33d910e...`). Runs: arrays 46045388 and 46045741 (first and second outputs, same counts), 46047992 (final, with the `lex_lemke` timing: the tables above), 1 CPU, 1900 MB (peak 0.9 GB on masses4_N5 and masses5_N4). Old-tree control with `lex_lemke` timing: build 46048406, array 46048408 (f3a0307 plus the same gated timing). Bisect of the `lex_lemke` calls: builds 46049005 and 46049569, arrays 46049006 and 46049570. Raw outputs in `mplcp_flame_2_raw/` (`fb3_*.md` are the tables above, `fbold_*.md` the old-tree control).
