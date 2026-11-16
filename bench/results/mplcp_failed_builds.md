# Why mplcp builds come out without a region: masses4_N5 and masses5_N4

Diagnosis only, no solver change. Main f3a0307, tree `failbuild-diag` (feature `fb_diag`, commit e557f00 plus this file). One cold solve per problem, gate profile (shares count, not seconds), Negishi node a007, 1 task with 2 CPUs, `RAYON_NUM_THREADS=1`. Raw tables: `bench/failbuild/raw/`. Scripts: `bench/failbuild/`. Tool: `examples/fb_diag.rs`.

Default builds are unchanged: `region_hash mplcp` of main and of this tree (no feature) gave the same hash and the same sets on both problems (masses4_N5 `4fa7f42031b3c82d` / `ddb1f0d43e03eff4`, masses5_N4 `15cbd6f191f768c5` / `f6d606566a12bd94`).

Share of the solve is the candidate time over the solve time of the same run. The `fb_diag` run is a different solve from the census run, and its solve time includes the recording, so shares add to 88.6% and 93.5% for all `build_cand` calls.

## 1. Where the no-region time is

| | masses4_N5 | masses5_N4 |
|---|---:|---:|
| candidate builds | 111,291 | 95,418 |
| built | 68,285 (55.1%) | 44,262 (48.3%) |
| no region | 43,006, **33.5%** of the solve | 51,156, **45.3%** of the solve |
| warm Chebyshev LP, no-region candidates | 14.2% | 19.1% |
| cold Chebyshev LP, no-region candidates | 16.9% | 24.2% |
| law and rows, clip, QP guard, `build_cand` rest | 2.4% | 2.0% |

The two Chebyshev LPs are 96% of the time of a no-region candidate. The cost is a tail, not a typical call:

| warm + cold of one refused call | masses4_N5 calls | share of solve | masses5_N4 calls | share of solve |
|---|---:|---:|---:|---:|
| under 200 us | 39,220 | 3.3% | 34,185 | 2.8% |
| 0.2 to 1 ms | 1,379 | 0.3% | 8,185 | 1.5% |
| 1 to 5 ms | 4,990 | 13.9% | 5,766 | 14.2% |
| 5 ms or more | 2,347 | 13.6% | 4,674 | 24.9% |

Median warm LP 44 us (masses4_N5) and 65 us (masses5_N4), mean 334 and 545 us. About 15% of the refused calls are 85% of the LP time. The expensive ones are LPs that end undecided or at a flat radius, not the many cheap infeasibility proofs:

| cold LP ending (refused calls) | masses4_N5 calls | warm+cold share | masses5_N4 calls | warm+cold share |
|---|---:|---:|---:|---:|
| infeasible proof | 9,345 | 1.3% | 5,792 | 0.9% |
| undecided (iteration limit, unverified ray) | 1,518 | **8.1%** | 3,239 | **16.0%** |
| radius below 1e-12 | 4,291 | 3.7% | 7,980 | 7.1% |
| radius in [1e-12, 1e-9) | 22,823 | 13.3% | 25,592 | 14.8% |
| radius in [1e-9, 1e-8] | 9,522 | 4.8% | 10,187 | 4.6% |

## 2. By generator (no-region candidates)

| generator | masses4_N5 cands | refusal rate | share of solve | masses5_N4 cands | refusal rate | share of solve |
|---|---:|---:|---:|---:|---:|---:|
| Case-1 toggle | 28,532 | 17% | 2.1% | 13,534 | 11% | 0.7% |
| Case-1 basis only (toggle replaced by the basis, `nonzero_rel`) | 14,264 | **83%** | 11.0% | 15,395 | **90%** | 15.0% |
| rank-1 member | 67,551 | 38% | **20.1%** | 66,344 | 54% | **29.5%** |
| layer-1 fallback member | 358 | 72% | 0.3% | 128 | 83% | 0.1% |
| walk leaf | 584 | 97% | 0.04% | 17 | 82% | 0.01% |
| Across probe | 2 | 100% | 0 | 0 | | |

The walk and the probe are irrelevant here. Two generators carry it: rank-1 members (about 60% of the no-region time) and Case-1 basis-only (about 30%). The Case-1 toggle with its entry hyperplane is almost clean (11% to 17% refused). The v3 retry and release are not generators: 4,954 + 5,620 retried candidates ended Empty or Singular on masses4_N5 (Singular: the retry's active-set law is singular, 5,996 candidates, 6.0% of the solve; the first law is a fresh factorization).

## 3. By refusal class

| final outcome | masses4_N5 cands | share | masses5_N4 cands | share |
|---|---:|---:|---:|---:|
| Empty | 27,027 | 19.3% | 28,316 | 22.6% |
| Singular (after the retry) | 5,996 | 6.0% | 11,276 | 8.6% |
| Thin, final (cold radius in [1e-9, 1e-8]) | 9,387 | 5.0% | 10,078 | 4.7% |
| Undecided | 306 | 1.9% | 562 | 5.4% |
| memo skip | 234 | 1.1% | 918 | 3.9% |
| margin refusals | 56 | 0.1% | 6 | 0 |

By the last `build_region` call: cold radius at most 1e-8 is 33,000 / 37,400 candidates (23% / 27% of the solve), the cold LP giving no point 3,810 / 2,458 (4% / 9.4%), a singular law 5,996 / 11,276 (6% / 8.6%), built and refused later by the guard or release only 209 / 7 (0.4% / 0.01%).

## 4. Structure of the flat polytopes

Calls refused at the Chebyshev stage: 47,936 (masses4_N5, 31% of the solve in warm+cold) and 52,810 (masses5_N4, 43%).

**Relation to the parent facet.** Rows of the refused candidate against the parent's facet row (a, f) and its opposite (-a, -f):

| rows contain | masses4_N5 calls | warm+cold share | masses5_N4 calls | warm+cold share |
|---|---:|---:|---:|---:|
| the opposite only (what a normal neighbour has) | 13,487 | 4.5% | 7,780 | 4.3% |
| the facet row itself only | 1 | 0 | 0 | 0 |
| **both the facet row and its opposite** | **33,499** | **26.6%** | **44,979** | **39.0%** |
| neither | 511 | 0 | 31 | 0 |

So about 70% (masses4_N5) and 85% (masses5_N4) of the refused calls are candidates that lie in the facet hyperplane: their rows carry the facet twice, with opposite signs, and the gap between the two decides whether the slab has any thickness. (Tolerance of this test: angle 1e-8, offset 1e-6 relative. It also fires on 12,344 and 13,141 built regions, which are thin but real, so it is a classification, not a test. See 5.)

**How exact the implicit equality is.** The two rows are exactly antiparallel (angle at most 1e-12) in nearly every case; the gap w = f_i + f_j is not exact:

| best pair, gap w | w <= 1e-12 | <= 1e-9 | <= 1e-8 | <= 1e-6 | larger or negative |
|---|---:|---:|---:|---:|---:|
| masses4_N5 (exact angle) | 729 | 1,777 | 4,985 | 13,554 | 16,661 |
| masses5_N4 (exact angle) | 2,215 | 4,664 | 8,662 | 15,645 | 14,557 |

The gap is the rounding noise of the law, 1e-12 to 1e-6, not zero. A bound on the Chebyshev radius from a pair is (w + |e_i + e_j| R) / 2 with R the radius of the parameter box. Bound at most 1e-8 certifies the builder's radius rule (r <= 1e-8):

| test | refused calls certified (masses4_N5 / masses5_N4) | warm+cold share certified | fires on built regions |
|---|---:|---:|---:|
| facet pair (a row near a, a row near -a), O(rows) | 21,537 / 34,349 | 22.0% / 36.9% | **0 of 68,289 / 0 of 44,262** |
| any pair of near-opposite rows, O(rows^2) | 20,935 / 31,301 | 20.7% / 33.4% | 30 / 10 (bounds down to -1.3e-8) |

The general pair test is not sound as written: it fires on built regions (cause not investigated; rows of a built region with a negative gap and an angle above zero). The facet pair test fires on no built region; the smallest bound among built regions is 1.000e-8 (a built region has r > 1e-8, so its bound exceeds 1e-8). Other near-opposite pairs add nothing: the facet test certifies more calls than the general test (21,537 against 20,935 on masses4_N5), so the facet pair is the structure. The refused calls the facet test does not certify (55% and 35% by count) mostly have a pair bound between 1e-8 and 1e-6 (17,967 and 18,691 calls): the same implicit equality with a gap too large for the bound to be conclusive, or a flatness from several rows. The near-tight row count at the cold centre does not separate them (every row is within 1e-6 when r is near 0), so that table is uninformative and is not used.

## 5. Does the warm LP alone decide?

Calls where the cold LP ran (the warm LP gave no radius above 1e-8): 48,000 and 53,000 per problem. Warm verdict = a verified optimum with radius at most 1e-8.

| warm verdict, cold verdict | masses4_N5 calls | cold ms (share) | masses5_N4 calls | cold ms (share) |
|---|---:|---:|---:|---:|
| warm proved infeasible, cold infeasible | 9,242 | 675 (0.6%) | 5,484 | 494 (0.3%) |
| warm optimum, cold same radius class | 31,552 | 9,067 (8.1%) | 36,009 | 13,565 (9.1%) |
| warm optimum, cold other class | 4,016 | 1,514 (1.4%) | 5,814 | 2,557 (1.7%) |
| warm optimum, cold no point (infeasible or undecided) | 1,278 | 5,303 (4.8%) | 2,741 | 13,563 (9.1%) |
| warm optimum <= 1e-8, cold radius above 1e-8 (warm wrong) | 90 | 25 | 34 | 3 |
| warm undecided or no radius | 1,491 | 2,282 (2.0%) | 2,527 | 6,116 (4.1%) |

The median ratio of warm to cold radius is 1.0; the 90th percentile is 7x (masses4_N5) and 10x. A verified flat warm optimum is the cold answer in 31,552 of 37,000 cases; the classes differ in 4,016 (radius near a class edge: A below 1e-12 retry, B [1e-12, 1e-9) Empty, C [1e-9, 1e-8] Thin final), and in 90 and 34 cases the warm LP calls flat what the cold LP finds thicker than 1e-8. The cold LP costs about the same as the warm one on a flat polytope (median 52 us against 44 us), so the start is not what makes the LP slow: a start at the facet gains nothing on a flat polytope.

## 6. Ceilings (share of the solve, upper bounds, before the cost of the test)

| remedy | masses4_N5 | masses5_N4 | keeps refusals sound (finding 29)? |
|---|---:|---:|---|
| (a) exact implicit-equality test before the build: facet pair bound <= 1e-8 on the rows (cost 0.45% / 0.27% on every call, 4 us) | 22.0% saved, **net 21.5%** | 36.9% saved, **net 36.6%** | yes, if used as described below |
| (a') the general pair test (cost 3.3% / 2.6%, fires on built regions) | 20.7% | 33.4% | no |
| (b) skip the cold LP when the warm LP is a verified optimum of the same class (or both infeasible) | 8.8% | 9.4% | yes for same-class cases; the 90 and 34 "warm wrong" calls show a rule must not use the warm radius alone |
| (b') skip the cold LP whenever the warm LP is a verified flat optimum (also across classes) | 13.0% | 18.1% | no: changes the class (retry or not) of 4,016 / 5,814 calls and decides the 90 / 34 wrong ones the other way |
| (a) then (b) on the rest | 25.9% | 39.6% | as above |
| (c) better warm start: bound is the whole warm LP of no-region candidates | 14.2% | 19.1% | irrelevant: the cold LP, which starts elsewhere, costs the same per call (median 52 against 44 us), so a start does not shorten a flat LP |
| (d) drop one generator: rank-1 members / Case-1 basis only | 20.1% / 11.0% | 29.5% / 15.0% | not a test: 62% (masses4_N5) and 46% (masses5_N4) of rank-1 members are built, so the generator cannot be dropped; the filter has to be the row test of (a) |
| (d') candidates whose rows hold both the facet row and its opposite | 26.6% | 39.0% | the tolerance classification would drop 12,344 / 13,141 built regions: not sound, so use (a) with the radius bound |

How (a) keeps finding 29. The certificate proves r <= 1e-8 on the very rows the builder would feed to its LP, so it proves the builder's own radius rule without the LP; it refuses nothing the LP would accept. For an active-set-law build the refusal is already final, so a certified call is `Empty` as before, identical outcomes. For a tableau-law build the LP classes differ: radius below 1e-12 is retried today, [1e-12, 1e-9) is `Empty` final, [1e-9, 1e-8] is `Thin` final. The certificate gives only r <= 1e-8, no lower bound, so the sound rule is to treat a certified tableau-law call as class 3 (flat or infeasible, retried with the law formed from the active set), which is the refusal that already keeps the real region if the noise was the cause (31 and 26 such rescues in these solves). Cost of that rule: certified calls that are final today (cold radius >= 1e-12: 11,100 ms / 17,400 ms of LP) would also run a retry (law formation about 75 and 111 ms in all), and whether the retry's rows are certified in turn was not measured (the active-set-law calls certified here save 2,097 and 7,290 ms); sets could gain a region only in the direction of more regions. The built-region check supports the facet test (0 firings in 112,551 built calls); the tight margin (smallest bound 1.000e-8) is the radius rule itself.

## 7. Recommendation: one implementation task

**Facet-pair certificate before the Chebyshev LPs in `build_region`.** After `kept_rows` are normalized and before the warm LP:

1. Take the parent facet row (unit a, offset f) of the candidate (pass it with `Cand`, it is the row `adjacent` was called with).
2. Scan the rows once (O(rows x nt)): collect rows with e.a >= 1 - 1e-6 and rows with e.a <= -1 + 1e-6; for each such pair compute b = (f_i + f_j + |e_i + e_j| R) / 2 with R = the radius of `theta_bbox`. No box: no test.
3. If any b <= 1e-8, skip both LPs and refuse as the cold LP would: active-set law `Empty`; tableau law class 3 (`flat_or_infeasible()`), so the retry runs.
4. Gate: sets identical on the 157 problems (a gain of a region is allowed and to be explained; a loss is not), plus the cold-radius cross-check that the cold LP radius of every certified call is at most 1e-8 (it was on all 21,537 + 34,349 certified calls here: 0 built regions certified), under the statistics counters of this tree.

Expected gain: 22% (masses4_N5) and 37% (masses5_N4) of the solve, minus 0.3% to 0.5% for the scan, from refused calls alone; the built regions pay only the scan. Follow-ups, in order: (b) skip of the cold LP on same-class warm optima for the rest (+4% to +3% beyond (a)); the undecided cold LPs (8% / 16% of the solve before (a)), of which the share that (a) certifies was not measured; the rest still needs a cheaper LP path.

Not recommended: the general pair test (unsound as written), generator removal, a better warm start.

## 8. Runs

Sources `git archive` of e557f00:ppopt_rs (`failbuild-run/src2`), main f3a0307 for the region_hash baseline; `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/failbuild3` (round 3; the first target directory hung on a lock and was cancelled), deleted at the end. Home quota was full during the run, so the work directory was `/scratch/negishi/hsuhsing/failbuild-run`. Build jobs 46011984 (region_hash main and tree, 6 min), 46014722, 46019073 (fb_diag, 2:50), diag arrays 46011985 (first round), 46014723 (round 2), 46019074 (final, the tables above); hash arrays 46011986. Runs on a loaded node (load 30 to 100 of 128); shares are within each run.
