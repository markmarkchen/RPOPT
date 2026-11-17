# Lever C: the extra build attempts of mplcp on masses (build-attempts, base main d62077a)

Measurement only, no solver change. Instrumentation (not for merge): branch `build-attempts`, feature `fb_diag` (the `fbd` recorder of `diag2-flame` ported onto d62077a, plus the set and the parent of every attempt, a winner-side table in `GroupCtx::check`, `examples/attempt_diag.rs`). Raw per-attempt files: `mplcp_build_attempts_raw/<problem>.tsv` (one row per mplcp `build_cand`: generator, release flag, outcome, calls, microseconds, the winner's verdict on the same set, parent region, set) and `<problem>.md` (all tables). Serial, 1 CPU, Negishi (array 46066032, gate profile; shares are within one run, not seconds). Each task runs the winner (`combinatorial`) once, then mplcp once, in one process, and joins the two by sorted active set.

## Answer

1. **The "1.34x, 1.53x, 1.82x the winner's build attempts" was a counting artefact, so the "20%, 26%, 36% if free" ceiling is wrong.** The ledger of `mplcp_build_analysis_a.md` divided mplcp's `build_region` calls (24,604 on masses4_N4) by the winner's region count (16,078, its `lp_flags` calls, one per built region). The winner also tests every set mplcp refuses, and rejects it at the same stage. Of the 8,263, 933 and 3,988 sets mplcp refuses (N4, N3, 5_N3), the winner tests all but 19, 1 and 3; of those it does test, almost all (8,490 of the 8,490 non-region verdicts on N4 apart from 18 cheap ones) pass the lambda rows and are rejected at the region stage (law rows, Chebyshev LP, full-dimension test). So the winner makes its own "attempts" at those sets; it just does not call them builds. The winner passes 80,924 sets through that stage on masses4_N4 (against mplcp's 8,490), and its warm Chebyshev LPs (22,389) equal mplcp's (22,286).
2. **The cost of all refused attempts together is 12.1%, 7.1% and 8.3% of the solve** (N4, N3, 5_N3), and the part mplcp pays over the winner-style test on the same sets is **+4.4%, +2.4% and -1.8%** (section 3). No class of attempts is something the winner prunes cheaply: sets the winner never reaches (LICQ or infeasible prefix) are 12, 1 and 3 attempts; sets the winner rejects before the region stage (rank deficient, LP infeasible, lambda rows empty) are 25, 0 and 0 attempts.
3. **No class has a ceiling above 5% with a sound certificate, so nothing was prototyped.** The largest exact-in-principle item is a dual-bound certificate from the warm Chebyshev LP that lets the cold re-solve be skipped (3.5%, 2.8%, 2.8% of the solve); it needs the LP's duals and lives in `solver/` (lever B's area), and its ceiling is under the 5% bar. See section 4.

## Method

* Winner side: under `fb_diag`, `GroupCtx::check` (shared by `combinatorial` for any m) records, per tested set (128-bit key of the sorted set), one of: rank deficient, LP infeasible, lambda rows empty (`lambda_omega_feasible` rejects), passed lambda but no region, region. masses4_N4: 320,917 sets tested (rank deficient 206,883, LP infeasible 4,880, lambda empty 12,153, no region 80,924, region 16,077); masses4_N3 33,052; masses5_N3 76,021.
* mplcp side: one record per `build_cand` call that follows a fresh `seen_claim` (a set is attempted once, plus re-arrivals of an undecided set). The generator is the tag of `fb_diag` (Case-1 toggle, Case-1 basis only, rank-1 member, layer-1 fallback member, walk leaf, Across probe). The outcome is the final code of `build_cand`. Candidates already in `Seen` are counted per generator and cost no build.
* Join: a set missing from the winner's table is classified by its first prefix the winner failed or did not test, else "pruned by a non-prefix subset" or "beyond max depth". The index sets agree between the two sides (at least 99.9% of attempts are found on N4 and N3, 99.97% on 5_N3).
* Section 3 runs the winner's whole region test (`gen_cr_from_active_set_lambda_first`: law, lambda rows LP, region rows, Chebyshev, full-dimension test) once on each attempted set in the same process after the mplcp solve. It lacks the winner's witness reuse, so it is an upper bound for the winner's real cost per set, and the fairest same-set comparison available without a second instrumented solver.

## 1. Which generator, which outcome

masses4_N4:

| generator | attempts | refused | refusal rate | duplicates skipped before a build |
|---|--:|--:|--:|--:|
| rank-1 member | 17,153 | 5,714 | 33% | 0 |
| Case-1 toggle | 5,521 | 1,056 | 19% | 1 |
| Case-1 basis only | 1,860 | 1,445 | 78% | 0 |
| walk leaf | 39 | 34 | 87% | 437 |
| layer-1 fallback member | 27 | 14 | 52% | 0 |
| Across probe | 4 | 0 | 0% | 87 |
| all | 24,604 | 8,263 | 34% | 525 |

masses4_N3: 3,886 attempts, 933 refused; refusal rates 7% toggle, 28% rank-1, 49% basis only. masses5_N3: 9,260 attempts, 3,988 refused; 8%, 44%, 76%.

Outcome of all attempts (count and share of the instrumented solve, 14.2 s, 1.6 s, 6.6 s):

| outcome | masses4_N4 | masses4_N3 | masses5_N3 |
|---|--:|--:|--:|
| built | 16,341 (76.3%) | 2,953 (79.2%) | 5,272 (79.6%) |
| Empty (LPs) | 3,226 (6.90%) | 348 (3.60%) | 777 (3.64%) |
| Thin | 1,624 (3.39%) | 262 (2.99%) | 636 (3.22%) |
| Empty by facet-pair certificate | 1,509 (0.52%) | 213 (0.35%) | 1,146 (0.54%) |
| Singular | 1,839 (0.62%) | 103 (0.11%) | 1,412 (0.41%) |
| Undecided | 47 (0.49%) | 5 (0.07%) | 13 (0.31%) |
| memo skip, margin refusals | 18 (0.19%) | 2 (0.01%) | 4 (0.21%) |
| **all refused** | **8,263 (12.1%)** | **933 (7.1%)** | **3,988 (8.3%)** |

New against already attempted: an attempt is on a fresh set except a re-arrival of an undecided set: 11, 2 and 4 attempts (0.13%, 0.01%, 0.21%), none built. Candidates already in `Seen` (525, 83, 198) are dropped before any build, so dedup is complete. Retries (second `build_region` call with the active-set law after a tableau-law Thin or Undecided): 4,306, 370 and 2,653 attempts; second calls 211 ms (1.48%), 7 ms (0.44%), 46 ms (0.69%); none ended built in this tree. Release margin and retry margin refusals are 8 attempts on N4.

## 2. What the winner does with the same sets

| winner verdict on mplcp's attempted set | masses4_N4 | masses4_N3 | masses5_N3 |
|---|--:|--:|--:|
| region (mplcp built almost all of them) | 16,077 | 2,889 | 5,075 |
| passed lambda rows, no region (rejected at the region stage) | 8,490 | 996 | 4,182 |
| lambda rows empty (cheap rejection) | 16 | 0 | 0 |
| rank deficient / LP infeasible | 7 / 2 | 0 / 0 | 0 / 0 |
| not reached (pruned) | 12 | 1 | 3 |

Every mplcp Empty, Thin, Singular and facet-pair outcome that the winner tests is a "passed lambda, no region" set for it (masses4_N4: Empty 3,207, Empty by pair 1,504, Singular 1,830, Thin 1,624 of the 8,490). The winner's lambda-rows pre-test would reject 17 of mplcp's 2,741 Empty attempts that have a law (0.6%) and its LP costs 36 ms over all attempts, so a pre-test before the build removes nothing worth removing.

## 3. Same sets, same process: winner-style test against mplcp's attempt (ms)

| outcome | N4 attempts | N4 mplcp | N4 winner-style | N3 mplcp / winner | 5_N3 mplcp / winner |
|---|--:|--:|--:|--:|--:|
| Empty | 3,226 | 1,010 | 268 | 58 / 22 | 247 / 80 |
| Thin | 1,624 | 493 | 211 | 48 / 14 | 218 / 82 |
| Empty by facet-pair | 1,509 | 74 | 637 | 6 / 41 | 37 / 522 |
| Singular | 1,839 | 93 | 1 | 2 / 0 | 29 / 1 |
| Undecided, memo, margins | 65 | 99 | 8 | 1 / 0 | 35 / 2 |
| **refused total** | 8,263 | **1,769** | **1,125** | 115 / 77 | 566 / 687 |
| built | 16,341 | 10,909 | 10,226 | 1,262 / 1,224 | 5,405 / 5,072 |

On the same sets mplcp's refused attempts cost 0.64 s more than the winner-style test on masses4_N4 (+4.4% of the solve), 0.04 s more on masses4_N3 (+2.4%), and 0.12 s less on masses5_N3 (-1.8%). The facet-pair certificate is already worth 563 ms on N4 against the winner-style test; without it the excess would be larger. The built sets cost 0.7 s more than the winner-style test on N4 (+6.7%); that part is the box chain, redundancy step and tightness guard, not attempts.

## 4. Ceilings by class (share of the solve, N4 / N3 / 5_N3)

| class | cost | what would avoid it exactly | ceiling |
|---|--:|---|--:|
| Empty by facet-pair (already certified) | 0.52 / 0.35 / 0.54% | done | 0 |
| Singular law (1,839 / 103 / 1,412) | 0.62 / 0.11 / 0.41% | an LICQ test from the tableau before the law; the winner's rank test costs about 0.5 us, mplcp's first call about 50 us (law factorisation), and the retry fails again | at most 0.6% |
| Undecided, memo, margins | 0.6 / 0.1 / 0.7% | a more robust LP (lever B) | at most 0.6% |
| Retry second calls | 1.48 / 0.44 / 0.69% | skip a retry that cannot change the verdict; no certificate known, and 9 retries on masses4_N4 built in the earlier tree (`mplcp_build_analysis_b.md`), so not exact | at most 1.5% |
| Cold LP after a warm optimum of the same class (2,241 + 1,613 calls on N4) | 3.49 / 2.82 / 2.82% | dual-bound certificate from the warm LP: a dual-feasible y with sum(y f)/sum(y) at most 1e-8 proves r* at most 1e-8, as the facet-pair bound does with two rows; needs verified duals; the 8, 1 and 2 earlier "rescues" are warm LPs that were not optimal, whose duals would not verify | at most 3.5% |
| Cold LP after a warm infeasible proof (1,215 / 71 / 93 calls) | 0.57 / 0.21 / 0.10% | the verified Farkas certificate of the warm LP already decides | at most 0.6% |
| Empty and Thin radius verdicts that need a warm LP | about 4 / 3 / 3% | a certificate that proves r at most 1e-8 without an LP: the pair bound stops at the (1e-8, 1e-6] band (`mplcp_failed_builds_2.md`); no cheaper test known | not available |
| Duplicates, release | 0.13 / 0.01 / 0.21% | none (not attempts) | 0.2% |

The classes overlap (the cold LP row and the Empty and Thin rows contain the retries), so the ceilings do not add; all refused attempts together cost 12.1 / 7.1 / 8.3%, of which the part above the winner-style test is 4.4 / 2.4 / -1.8%. The largest single item, the cold re-solve that agrees with the warm LP (2,241 calls at 253 ms in [1e-12, 1e-9) and 1,613 calls at 248 ms in [1e-9, 1e-8] on masses4_N4), is lever 2 of `mplcp_build_analysis_b.md`; its exact form needs the LP duals and is under 5%.

## 5. Decision

No code to merge, no change note, no gate run (no switch prototyped). The extra attempts do not explain the masses gap: mplcp attempts a subset of the sets the winner tests at the same stage and pays at most +4.4% for them (masses4_N4), +2.4% (masses4_N3), and nothing on masses5_N3. If the dual-bound certificate is tried, it belongs with lever B (`solver/lp*`, duals of `cheb_from`), with the task's gate (157 plus the 20/30 set and the 50 walk variants, or QP-checked differences with `bench/thin_exact.py`, then paired timing with an A/A pair) and a ceiling of 3.5% on masses4_N4.

## Files

`mplcp_build_attempts_raw/` (per-problem tables and per-attempt TSV); `examples/attempt_diag.rs` and the `fb_diag` hooks on branch `build-attempts`. Cluster: `~/rpopt/build-attempts/` (`at_build.sbatch`, `at_run.sbatch`), output in `/scratch/negishi/hsuhsing/buildatt/out/`. Run array 46066032: 3 one-CPU tasks of 10 to 41 s, 1900M requested.
