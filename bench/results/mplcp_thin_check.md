# Thin check: are the C-only sets and the facet-pair drops genuine regions? (tasks #127 and #89, main 5ab53dc, branch `thin-check`)

Measurement only. No solver change; the instrumentation is the mix-ceiling code (cherry-picked from tag `mix-ceiling-0d6dff7`, behind feature `radius_split`) plus example `examples/thin_check.rs`, `bench/thin_exact.py`, `bench/thin_report.py`, scripts in `bench/thincheck/`. Raw per-set records: `bench/results/mplcp_thin_check_raw/`.
Serial, one 1-CPU Negishi task per problem (job array 46029820 and re-runs 46032519, 46032524, 46032526, `--profile gate` build, binary md5 8d0e1101 for (a), a0200741 for (b); the second build only adds the exact-centre mode and progress lines), scratch target directory deleted.

## Answer

**(a) No genuine miss.** All 321 distinct sets that C calls nonempty, F did not emit and the final solution lacks are thin or empty: the exact Chebyshev radius of every one is at most 1e-8 (largest 9.98e-9). None is a covered duplicate, none has a radius above 1e-8. 201 of the 321 have a radius at or below 0 (the KKT region is empty in exact arithmetic: C false positives in the strict sense), 91 lie in (0, 1e-12], 16 in (1e-12, 1e-10], 6 in (1e-10, 1e-9], 7 in (1e-9, 1e-8]. Nothing here is fixable on the mplcp side: the member polytopes that F's tests refused (LP infeasible, LP radius at most 1e-9) are the same slivers.

* The thin class is not all noise: at 7 of the 321 sets the QP at the builder's Chebyshev centre has the set's own active set (or the same x within 1e-6), so they are regions in the strict sense, radius 9.2e-11 to 9.98e-9 (Table 3). Four of them (masses4_N4, pop_097) are within a factor 2 of THIN_RADIUS (5.8e-9 to 9.98e-9). Four of the seven (three on masses4_N4, one on pop_097) are uncovered by mplcp's solution and by the archive solution at the centre (gaps about 1e-8 wide); a user who wants them needs a lower threshold than 1e-8.

**(b) The certificate at fraction 1 loses six (task, set) pairs, five distinct sets; none has a radius above THIN_RADIUS, two are QP-confirmed slivers.** Exact radius (rational arithmetic, certified): [13,27,50] 9.09e-9 (`row:0.1:1e6`, `row:0.4:1e6`), [18,23,54] 8.71e-9 (`row:0.1:1e6`), [3,4,57] 2.21e-9 (`theta:1e3`), [18,37,51] 1.5e-13 (`theta:1e3`, at fraction 0.1 and 1). The QP at the builder's centre has the set's active set for [13,27,50] (`row:0.4:1e6`) and [18,23,54]; for [13,27,50] at `row:0.1:1e6` the QP returns no solution; [3,4,57] and [18,37,51] are not confirmed (QP has another active set; [18,37,51] is empty up to 1e-13 and its centre is inside 7 regions). At the centre of the exact LP the QP gives no solution for the first three (centre 8e-9 from the box of theta and from the feasible set: below the QP solver's resolution, so this is not a refutation).
So the review's condition "no QP-confirmed region lost" is **not literally true at fraction 1**: two sets of radius 8.7e-9 and 9.1e-9 are real full-dimensional regions in exact arithmetic that sit under the builder's own 1e-8 threshold and are kept by the LP rule only because its radius reading (1.003e-8, 1.026e-8) is 1% above the truth. The bound the certificate computes is exactly their radius (9.09e-9 and 8.71e-9), so the certificate is sound and tight, and the loss is of regions the builder's definition calls not full-dimensional. At the default fraction 0.1 the only loss is [18,37,51], radius 1.5e-13, not confirmed. **Raising `FACET_PAIR_FRAC` toward 1 would drop, on these 4 variants, sets whose radius is 8.7e-9 to 9.1e-9 (about 90% of THIN_RADIUS): safe under the definition "radius above 1e-8", not safe under "identical sets" or "no QP-confirmed region lost".** The certificate fires on a set when its bound is at most the fraction times THIN_RADIUS, so these two sets (bounds 8.71e-9 and 9.09e-9) survive at any fraction below 0.87; that is an argument from the bounds, not a measured gate. [18,37,51] is lost at every fraction, because under a tableau law the certificate fires at any fraction (facet-pair.md section 3); it is empty up to 1e-13, so it needs no QP check.

## Classes

R = certified exact Chebyshev radius of the set's KKT region (below), builder's value where the exact one is missing.

| class | rule |
|---|---|
| thin | R <= 1e-8 (R <= 0: empty, a strict C false positive) |
| covered duplicate | R > 1e-8 and the centre lies in a region of mplcp's final solution (tolerance 1e-9) |
| genuine miss | R > 1e-8, uncovered, QP at the centre has this active set or the same x within 1e-6 |
| C false positive | R > 1e-8, uncovered, QP does not confirm (also: Schur complement singular in exact arithmetic) |

## Method

For each set (original numbering, equalities first), `examples/thin_check.rs` and `bench/thin_exact.py` compute:

1. **Builder radius and centre.** `region_rows` of the set's control law, rows with all entries at most 1e-8 dropped and the others normalised exactly as `gen_cr_from_kkt` does, then `chebyshev_signed` (the signed-depth LP: negative = distance from nonempty).
2. **Exact recheck.** The KKT region is recomputed in exact rational arithmetic from the processed program's doubles (lambda(theta) = L theta + l, inactive-constraint rows, A_t rows), row norms at 60 digits, and the Chebyshev LP is solved by an exact two-phase revised simplex on its dual (Bland). `certified` means the primal point it returns satisfies every row and attains the dual value. All 321 + 6 sets certified (327 certified, none failed).
3. **LICQ.** Rank and smallest singular value of the active rows (builder, double) and rank (exact).
4. **QP.** `solve_theta` at the centre (builder centre; for (b) also the exact centre); agree = same active set or same x within 1e-6 relative.
5. **Coverage.** Number of regions of mplcp's final solution whose rows hold at the centre (tolerance 1e-9 and strict), and of a reference solution. The reference is the archive solution of the problem (`rpopt-solutions/1feb98b3ced6`): parametric_daqp for masses4_N3, masses4_N4, masses5_N3, pop_007, pop_009, pop_017, pop_056, pop_059, pop_097; combinatorial for pop_065; combinatorial_graph for pop_098 and the four rand problems. A stored solution of `graph` itself does not exist for any of the 15 problems. Coverage is computed only for sets with R above 1e-12 (the others have no usable centre).
6. **(a) collection.** The mix-ceiling instrumentation on one cold mplcp solve per problem: for every Case-1 and rank-1 facet, C's certified DAQP verdict on the unseen candidates; the sets with verdict nonempty that F did not emit and that are not in the final solution are kept with the facet they hang off (parent region, facet row, entering constraint, removed constraint) and F's reason for dropping the member (new: `bprof::mix::push_reason` in `rank1_members_flat`).
7. **(b) collection.** Two solves per variant in one process: `FACET_PAIR=0`, then the default with `FACET_PAIR_FRAC` from the environment; the sets of the first and not the second are analysed (and the sets gained, none). Variants as in `examples/walk_scale.rs`.

## Tables

### Table 1. (a) per problem

C-only distinct sets on current main against the tag (the tag counts distinct minus final per facet class, so one set can be counted in two classes; main also differs by the certificate and lp-cert2, hence masses4_N4 203 against 230 and masses5_N3 44 against 40; total 321 against 344).

| problem | sets here | on the tag | thin | covered | genuine miss | false positive | QP agrees | max R |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N4 | 203 | 230 | 203 | 0 | 0 | 0 | 4 | 9.98e-09 |
| masses5_N3 | 44 | 40 | 44 | 0 | 0 | 0 | 1 | 1.20e-10 |
| masses4_N3 | 19 | 19 | 19 | 0 | 0 | 0 | 1 | 3.19e-09 |
| pop_065 | 13 | 13 | 13 | 0 | 0 | 0 | 0 | 8.68e-16 |
| pop_056 | 10 | 10 | 10 | 0 | 0 | 0 | 0 | 9.05e-16 |
| pop_017 | 6 | 6 | 6 | 0 | 0 | 0 | 0 | -1.85e-09 |
| rand_t8_x6_m24_s0 | 5 | 5 | 5 | 0 | 0 | 0 | 0 | -7.79e-09 |
| pop_098 | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 6.94e-16 |
| pop_059 | 3 | 3 | 3 | 0 | 0 | 0 | 0 | -7.01e-18 |
| pop_097 | 3 | 3 | 3 | 0 | 0 | 0 | 1 | 8.81e-09 |
| rand_t10_x5_m20_s1 | 3 | 3 | 3 | 0 | 0 | 0 | 0 | -5.11e-09 |
| rand_t8_x5_m20_s1 | 3 | 3 | 3 | 0 | 0 | 0 | 0 | -5.32e-09 |
| pop_007 | 2 | 2 | 2 | 0 | 0 | 0 | 0 | -1.91e-08 |
| rand_t8_x6_m18_s0 | 2 | 2 | 2 | 0 | 0 | 0 | 0 | -1.34e-08 |
| pop_009 | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 8.07e-17 |
| total | 321 | 344 | 321 | 0 | 0 | 0 | 7 | |

The other 17 problems of the 32 have no C-only set on the tag (none was run here).

### Table 2. (a) exact radius of the sets, by decade

| problem | R <= 0 (empty) | 0 < R <= 1e-12 | 1e-12 < R <= 1e-10 | 1e-10 < R <= 1e-9 | 1e-9 < R <= 1e-8 | R > 1e-8 |
|---|---:|---:|---:|---:|---:|---:|
| masses4_N4 | 142 | 43 | 9 | 4 | 5 | 0 |
| masses5_N3 | 20 | 19 | 4 | 1 | 0 | 0 |
| masses4_N3 | 11 | 4 | 2 | 1 | 1 | 0 |
| pop_065 | 3 | 10 | 0 | 0 | 0 | 0 |
| pop_056 | 0 | 10 | 0 | 0 | 0 | 0 |
| pop_017 | 6 | 0 | 0 | 0 | 0 | 0 |
| rand_t8_x6_m24_s0 | 5 | 0 | 0 | 0 | 0 | 0 |
| pop_098 | 0 | 4 | 0 | 0 | 0 | 0 |
| pop_059 | 3 | 0 | 0 | 0 | 0 | 0 |
| pop_097 | 1 | 0 | 1 | 0 | 1 | 0 |
| rand_t10_x5_m20_s1 | 3 | 0 | 0 | 0 | 0 | 0 |
| rand_t8_x5_m20_s1 | 3 | 0 | 0 | 0 | 0 | 0 |
| pop_007 | 2 | 0 | 0 | 0 | 0 | 0 |
| rand_t8_x6_m18_s0 | 2 | 0 | 0 | 0 | 0 | 0 |
| pop_009 | 0 | 1 | 0 | 0 | 0 | 0 |
| total | 201 | 91 | 16 | 6 | 7 | 0 |

The builder's value (double LP, `radius_signed`) is at most 1e-8 for all 321 as well; it differs from the exact one only in the empty cases (negative against about 1e-13).

### Table 3. (a) the 7 sets at which the QP at the centre agrees, with the facet they hang off

All have a rank-1 answered facet (class 3), i.e. F tested the member A + {entering} - {removed} and refused it: F's reason 4 = the LP of the member polytope infeasible (radius 0). Coverage columns: mplcp / archive solution (regions containing the centre, tolerance 1e-9).

| problem | set | R exact | theta margin | x margin | QP x difference | covered | parent region | entering | removed | F reason | sigma_min of A_A |
|---|---|---:|---:|---:|---:|---|---|---:|---:|---|---:|
| masses4_N4 | [6,16,45,64] | 9.81e-09 | 8.81e-09 | 4.11e-09 | 1.26e-05 | 0 / 0 | [6,7,16,64] | 45 | 7 | LP infeasible | 2.5e-07 |
| masses4_N4 | [9,45,52] | 9.89e-09 | 9.89e-09 | 9.87e-09 | 9.26e-09 | 0 / 0 | [6,9,52] | 45 | 6 | LP infeasible | 3.8e-06 |
| masses4_N4 | [2,27,53,56] | 9.98e-09 | 4.64e-01 | 7.93e-09 | 1.04e-06 | 0 / 0 | [7,27,53,56] | 2 | 7 | LP infeasible | 1.3e-06 |
| masses4_N4 | [12,44,53,56] | 5.79e-09 | 5.76e-09 | 5.27e-09 | 2.03e-05 | 1 / 0 | [7,44,53,56] | 12 | 7 | LP infeasible | 1.1e-07 |
| masses4_N3 | [15,45,51] | 2.65e-10 | 2.65e-10 | 2.53e-10 | 3.30e-07 | 6 / 4 | [42,45,51] | 15 | 42 | LP infeasible | 1.5e-07 |
| masses5_N3 | [32,50,55] | 9.21e-11 | 8.26e-11 | 1.03e-07 | 3.31e-07 | 9 / 6 | [5,32,50] | 55 | 5 | LP infeasible | 1.2e-07 |
| pop_097 | [4,20,30,33] | 8.81e-09 | 8.77e+00 | 4.43e-01 | 8.63e-09 | 0 / 0 | [4,20,28,33] | 30 | 28 | not recorded | 3.9e-05 |

The four with covered 0 / 0 are gaps of width about 2e-8 in both solutions; at the other three the centre is covered by regions of the neighbours, the QP agreeing with this set only because the two laws coincide there to 1e-6.
All 321 sets: LICQ holds in exact arithmetic (rank = |A|) for every set, so none is a degenerate-vertex duplicate; the smallest singular value of the active rows ranges from 3.8e-12 to 1.0 over the 321 sets (LICQ passes, so C's test goes on to DAQP, whose feasibility tolerance accepts them).

### Table 4. (a) F's reason for the dropped member

LP infeasible 155, LP radius at most 1e-9 109, not recorded 57 (the member count of the layer-1 retry path or an `rank1_inner` call that the scratch did not capture; not resolved, it does not change a class: those 57 are among the thin sets as well).

### Table 5. (b) the sets lost by the certificate

Counts: `row:0.1:1e6` baseline 5275 regions, certificate 5273; `row:0.4:1e6` 5274, 5273; `theta:1e3` at fraction 0.1 7804, 7803; at fraction 1 7804, 7802. Nothing gained. (The `row:0.1:1e6` solves take 7 minutes each in this gate build.)

| variant, fraction | set | R exact | certificate bound (facet-pair.md) | R builder | QP at builder centre | QP at exact centre | covered by certificate on / baseline at exact centre | x margin at exact centre |
|---|---|---:|---:|---:|---|---|---|---:|
| row:0.1:1e6, 1 | [13,27,50] | 9.09e-09 | 9.09e-09 | 9.09e-09 | none | none | 0 / 1 | 9.08e-09 |
| row:0.1:1e6, 1 | [18,23,54] | 8.71e-09 | 8.71e-09 | 8.71e-09 | agree | none | 0 / 1 | 7.79e-09 |
| row:0.4:1e6, 1 | [13,27,50] | 9.09e-09 | 9.09e-09 | 9.09e-09 | agree | none | 0 / 1 | 9.08e-09 |
| theta:1e3, 1 | [3,4,57] | 2.21e-09 | (not listed) | no law (Cholesky) | not run | other (8 active) | 0 / 0 | 2.0e-12 |
| theta:1e3, 1 and 0.1 | [18,37,51] | 1.51e-13 | 0 | -6.0e-13 | not run | other, covered by 7 regions | 7 / 7 | -1.7e-16 |

All sets: LICQ rank 3 of 3 (exact). "none" at the exact centre: the centre is within 1e-8 of the box of theta and of the feasible set, where the QP solver gives no answer; the exact centre is by construction as close to the boundary as the region allows.

## Reproduce

Source: branch `thin-check` (commits e78c5b8, 1bda6ac) on main 5ab53dc. Cluster layout: `~/rpopt/thincheck/{src,bin}`, outputs `/scratch/negishi/hsuhsing/thincheck/out`.

```
# sources, then the build job (job name tc_build, singleton, gate profile, scratch target dir)
git archive HEAD ppopt_rs/src ppopt_rs/examples ppopt_rs/Cargo.toml ppopt_rs/Cargo.lock ppopt_rs/bench/thin_exact.py | ssh negishi 'cd ~/rpopt/thincheck/src && tar -m -xf -'
sbatch bench/thincheck/tc_build.sbatch
# one task per line of bench/thincheck/manifest.txt: 15 problems of (a), 4 variants of (b)
sbatch --array=0-18 bench/thincheck/tc_run.sbatch bench/thincheck/manifest.txt
# exact recheck again on the saved sets (the simplex replaced a float-LP certificate that failed on radii near 1e-9)
sbatch --array=0-18 bench/thincheck/tc_exact.sbatch bench/thincheck/manifest.txt
# (b) only: QP and coverage at the exact centre
sbatch --array=15-18 bench/thincheck/tc_bcentre.sbatch bench/thincheck/manifest.txt
python3 bench/thin_report.py bench/results/mplcp_thin_check_raw      # tables
```

Single runs by hand: `thin_check a <problem.json> <outdir> [ref.rpsol]`, `thin_check b <problem.json> <variant> <outdir> [exact.jsonl]` with `FACET_PAIR_FRAC` in the environment, `thin_exact.py <name>.prog <name>.jsonl`.

## Limits

* Every (a) number is one cold solve per problem on main 5ab53dc, with the mix-ceiling instrumentation (it only reads). C is the tag's `MixTester` (graph family's certified DAQP test with LICQ check), limited to programs with at most 128 constraints (all 32 problems qualify).
* The 17 problems without C-only sets on the tag were not rerun; the sets found here differ from the tag's by 23 (main differs, see Table 1).
* The classification uses the 1e-8 radius threshold of the builder (`THIN_RADIUS`). 7 sets lie between 1e-9 and 1e-8 and 4 of them above 5.7e-9; with a threshold of 5e-9 four would become candidates.
* Coverage and QP are single-point tests at the centre. A set with R above 1e-12 whose centre is uncovered is a gap of at least that size; none of them reaches 1e-8.
* The ungated part of the change is the `bprof::mix` module of the mix-ceiling tag (inert data structures, never called without `radius_split`) with the new `Extra` record and reason vector; every call is behind `radius_split`.
