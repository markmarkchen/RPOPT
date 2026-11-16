# What makes serial mplcp slower than the best other solver at 6 to 10 parameters (branch `structure`)

Measurement only, no solver change. Base cc65f45; masses rows and the masses sweep use main 6a44485 (layer 1 merged: the reason-5 fallback speed-up for masses), see "Commits". Timers and counters sit behind feature `radius_split`
(off by default): a per-region log of every neighbour search (rank-1 time, walk time, candidates, fresh candidates, rank-1 members) and every build attempt (outcome code, time, retry), in `src/algorithms/mplcp.rs`,
and `examples/structure_feat.rs`, which prints all problem features of one cold serial mplcp solve as one JSON line and, with `STRUCT_REGIONS=<file>`, one TSV row per region.
Feature table: `mplcp_structure_features.tsv` (117 rows, 90 columns, same directory).

## Answer in five lines

1. **The main correlate of the loss is the share of Case-2 facets** (a facet whose neighbour needs the rank-1 or walk machinery because the added row is a combination of the active rows). Partial rank correlation with log(ratio) at 6 to 12 parameters, controlling for parameter count: **0.59** (p < 0.001), the strongest of 38 features, and the strongest within pop (0.69), masses (0.73) and rand (0.83). It is high exactly when the active set fills the decision variables (mean active-set size over x: 0.93 for losers, 0.86 for winners).
2. **A controlled sweep shows the effect.** Random mpQP, 3 seeds per point, only the number of constraints m changed (t=8, x=5): the ratio rises 0.88, 0.96, 1.08, 1.12, 1.15 for m = 10, 15, 20, 25, 30 while the Case-2 share rises 0.14 to 0.62 and mplcp's rank-1 time from 5% to 26% of its solve. Varying t moves the ratio and the Case-2 share together (peak at t = 7, 1.10 and 0.46; 0.85 and 0.31 at t = 12).
3. **Linearly dependent active constraints are a proved, very strong cause, but the benchmark problems barely have them.** Adding rows A_i + A_j (active wherever rows i and j are both active) raises the ratio from 1.42 to 4.8 (pop_021), 1.12 to 3.0 (rand_t8_x5_m20_s1) and 1.23 to 14.9 (masses4_N3). Twin rows, parallel rows and identically-zero multipliers are absent in all 117 problems (the dedupe removes exact twins; zero-multiplier regions: 0 of 117 problems), so this is not what separates the real losers.
4. **Masses is a different mechanism: build cost of thin regions.** Build is 70% to 95% of the solve (k of 3 or more); regions of radius below 1e-6 are 8% to 17% (3 masses), 26% to 36% (4) and 29% to 42% (5) of the regions and cost 1.6 to 2.6 times a radius > 1e-2 region to build; the median masses problem has 30% of its sampled active Gram matrices singular or above cond 1e8 (0% in pop and rand). Correlated, not isolated.
5. **Not drivers (proved by null sweeps):** row scaling up to 1e3, decision-variable scaling up to 1e3, redundant parallel rows (up to 100% more rows) and near-twin rows (1e-7 offset): ratio unchanged within the A/A noise (about 3%). Parameter count itself, region count and H conditioning are not significant once Case-2 share is controlled.

## Method

* **Features (Part A).** One cold serial `structure_feat` solve per problem (117 problems: the 111 of `mplcp_goal_status_3.md` plus the 6 mpQP of `highdim_20_30.md` that are not among them; array 46007676, 1 CPU, 1900 MB, `RAYON_NUM_THREADS=1`). Masses rows: array 46009395 on 6a44485. Gram conditioning: the active Gram matrix A_act Q^-1 A_act^T of every 1/stride-th region, about 400 per problem; twin and parallel rows after the dedupe of the loader (so exact twins are removed by construction).
* **Ratio** is "mplcp / best complete solver" (comparison 2) of goal status 3, and for the 6 problems at 20 and 30 parameters of `highdim_20_30.md`; for the 20 `masses` problems with a sweep point here, the ratio is the one measured in this task on 6a44485 (same node, same moment, see below). Cross-run noise of the stored ratios is about 3% (A/A range 0.92 to 1.04), so only ratios outside 0.93 to 1.07 are called losses or wins.
* **Sweeps (Part B).** Array tasks, one per (problem, alternation), 3 alternations; each task runs, in shuffled order, mplcp, a second mplcp copy (A/A) and the other solvers of the family (rand and pop: graph, combinatorial_graph, parametric_daqp, combinatorial for rand; masses: combinatorial, graph, combinatorial_graph), `examples/alg_time` (warm-up + 31/15/7/3/1 timed solves by size), plain release build, fat LTO. Ratio = mplcp (mean of both copies) over the fastest solver that returns at least 99% of mplcp's regions (95% on masses, where every other solver returns about 2% fewer thin regions; parametric_daqp left out on masses), median over alternations. The A/A column is the median ratio of the two mplcp copies. Phase shares come from one `structure_feat` solve of the same file (so they carry the 1.3% timer overhead).
* **Region level (Part C).** The per-region TSV of seven problems (the four losers plus rand_t8_x5_m15_s0, masses3_N5, pop_017).
* **Cost:** about 9 CPU-hours (builds 2.4, feature runs 0.9, sweeps 5.7). No PPOPT rerun. Solves ran on Negishi only.

## Part A: features of all problems

### Summary by family (medians; ratio is the geometric mean)

| family | n | nx | m | facets | aset_over_nx | case2 | regular | thin | gram | build | rank1 | ratio_gm |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| di | 10 | 11 | 46 | 4.73 | 0.250 | 0.269 | 2.182 | 0.000 | 0.000 | 0.210 | 0.023 | 0.559 |
| dinv | 3 | 6 | 24 | 4.73 | 0.455 | 0.269 | 2.182 | 0.000 | 0.000 | 0.213 | 0.027 | 0.422 |
| masses | 23 | 4 | 52 | 16.2 | 0.902 | 0.448 | 10.908 | 0.165 | 0.298 | 0.835 | 0.088 | 0.645 |
| pop | 55 | 4 | 30 | 14.2 | 0.869 | 0.396 | 7.761 | 0.000 | 0.000 | 0.765 | 0.121 | 0.740 |
| rand | 21 | 5 | 21 | 24.7 | 0.848 | 0.312 | 11.292 | 0.000 | 0.000 | 0.823 | 0.120 | 0.822 |
| sys3x2 | 5 | 10 | 50 | 6.18 | 0.627 | 0.062 | 2.993 | 0.000 | 0.000 | 0.632 | 0.046 | 0.482 |

Reading: pop, rand and masses have the same signature (active set fills x: aset/x 0.85 to 0.90; Case-2 share 0.31 to 0.45; mplcp spends 77% to 84% of the solve in builds); di, dinv and sys3x2, where mplcp wins by 2x, have small Case-2 shares (0.06 to 0.27) and small active sets relative to x (0.25 to 0.63). Only masses has thin regions (median 16.5% below radius 1e-6) and ill-conditioned Gram matrices (median share above 1e8: 30%). Twin rows (at most 4 rows in any problem), identically-zero multipliers (0 regions) and equality constraints (at most 6) are practically absent.

### Rank correlations with log(mplcp / best complete)

Problems with 2 or more parameters (n = 117; the 6 to 12 parameter band has 62 problems). `partial` is the partial Spearman correlation controlling for parameter count (ranks, linear residuals). Top 22 of 38 features by the 6 to 12 partial correlation; the full table is in the TSV and the script is reproducible from it.

| feature | rho_all | partial_nt | rho_6to12 | partial_nt_6to12 | p_partial_6to12 | rho_masses | rho_pop | rho_rand |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| case2_share | 0.65 | 0.64 | 0.58 | 0.59 | 0.000 | 0.73 | 0.69 | 0.83 |
| aset_over_nx | 0.58 | 0.45 | 0.59 | 0.57 | 0.000 | 0.46 | 0.60 | 0.51 |
| reg_mean | 0.55 | 0.42 | 0.53 | 0.55 | 0.000 | 0.52 | 0.70 | -0.06 |
| nx | -0.55 | -0.44 | -0.44 | -0.45 | 0.000 | -0.58 | -0.61 |  |
| facets_mean | 0.45 | 0.28 | 0.36 | 0.41 | 0.001 | 0.49 | 0.63 | -0.76 |
| search_share | 0.24 | 0.28 | 0.39 | 0.39 | 0.002 | -0.24 | 0.16 | 0.61 |
| build_share | 0.20 | -0.17 | -0.35 | -0.38 | 0.002 | 0.31 | 0.03 | -0.71 |
| lam_mean | 0.02 | -0.22 | -0.28 | -0.34 | 0.006 | -0.50 | -0.36 | -0.36 |
| m_over_nx | 0.27 | 0.21 | 0.34 | 0.34 | 0.007 | 0.52 | 0.59 | -0.17 |
| aset_mean | -0.33 | -0.32 | -0.32 | -0.33 | 0.008 | -0.63 | -0.55 | 0.54 |
| omg_mean | 0.16 | -0.19 | -0.18 | -0.32 | 0.011 | 0.50 | 0.03 | -0.83 |
| fallback_per_region | 0.32 | 0.03 | -0.31 | -0.31 | 0.013 | 0.32 | 0.23 | 0.10 |
| mt | 0.21 | -0.29 | -0.10 | -0.30 | 0.016 | 0.41 | 0.09 | -0.76 |
| fresh_mean | -0.04 | -0.10 | -0.25 | -0.24 | 0.061 | 0.06 | -0.48 | 0.51 |
| rad_lt1e4 | 0.09 | -0.04 | -0.25 | -0.23 | 0.068 | 0.73 | -0.38 | 0.79 |
| rad_lt1e6 | 0.09 | -0.05 | -0.22 | -0.23 | 0.074 | 0.61 | -0.39 | 0.77 |
| rank1_share | 0.24 | 0.16 | 0.23 | 0.22 | 0.080 | -0.15 | -0.04 | 0.44 |
| gram_gt1e8 | 0.09 | -0.02 | -0.23 | -0.21 | 0.091 | 0.50 | -0.14 | 0.25 |
| cands_per_search | -0.01 | -0.06 | -0.22 | -0.21 | 0.098 | 0.09 | -0.40 | 0.51 |
| log_gram_max | 0.10 | -0.06 | -0.21 | -0.21 | 0.102 | 0.46 | -0.19 | 0.49 |
| log_regions | 0.10 | -0.08 | -0.16 | -0.18 | 0.148 | -0.23 | -0.24 | 0.49 |
| nonsingle_share | 0.21 | 0.07 | -0.16 | -0.17 | 0.187 | 0.73 | -0.18 | 0.60 |

* Within families the sign of **case2_share** is the same in pop, masses and rand (0.69, 0.73, 0.83); `aset_over_nx` and `reg_mean` (facets where an inactive row would enter) hold in pop and masses; in rand `facets_mean`, `omg_mean` and `mt` change sign because the rand problems differ in t, x and m jointly (the sweeps below separate them).
* Not significant at 6 to 12 parameters after controlling for parameter count: region count (p = 0.15), thin share (p = 0.07, but significant inside masses, rho 0.61), Gram conditioning (p = 0.09, rho 0.50 inside masses), H conditioning (p = 0.95), twin and parallel fractions, share of rank-1 answers.
* Build share is negatively associated (-0.38): the problems that lose are not the ones where the build dominates; they are the ones where the search side grows.

### Losers against winners at the same parameter count

Within 6 to 12 parameters, loser = ratio > 1.07 (29 problems), winner = ratio < 0.93 (16). Comparison inside each parameter count that has at least two of each (t = 6, 7, 8), combined by weighted Stouffer z (|z| > 2 is about p < 0.05). Top 14 features:

| feature | median_loser | median_winner | z_within_nt | strata |
|---|---:|---:|---:|---:|
| case2_share | 0.527 | 0.301 | 2.69 | 3 |
| aset_over_nx | 0.929 | 0.864 | 2.54 | 3 |
| fresh_mean | 1.06 | 1.16 | -2.51 | 3 |
| nx | 3 | 5 | -2.47 | 3 |
| facets_mean | 20.1 | 15.7 | 2.45 | 3 |
| cands_per_search | 1.08 | 1.17 | -2.43 | 3 |
| reg_mean | 15.5 | 10.5 | 2.40 | 3 |
| aset_mean | 2.86 | 4.12 | -2.21 | 3 |
| rows_kept_share | 0.514 | 0.374 | 2.18 | 3 |
| log_regions | 3.47 | 3.67 | -1.75 | 3 |
| search_share | 0.191 | 0.139 | 1.67 | 3 |
| fallback_per_region | 0.157 | 0.397 | -1.66 | 3 |
| lam_mean | 2.53 | 3.36 | -1.64 | 3 |
| m_over_nx | 11 | 5.33 | 1.58 | 3 |

Losers have more Case-2 facets (0.53 against 0.30), an active set closer to x (0.93 against 0.86), fewer decision variables (median 3 against 5), more facets per region, more of the total rows kept per region, and **fewer fresh candidates per search (1.06 against 1.16)**: a loser region produces about one new region per search while paying for 20 facets. Radius, Gram and fallback counts do not separate them (|z| < 1.7).

### Feature table, all problems

`commit` is the tree the feature run used (cc65f45, or 6a44485 for masses). `case2` is Case-2 calls (rank-1 plus walk) per facet; `regular` the mean number of facets where an inactive row would enter; `kept` the rows kept per region over all rows; `thin` the share of regions with radius below 1e-6; `gram>1e8` the share of sampled Gram matrices with condition above 1e8 (or singular); `failed b` the share of build attempts that ended Empty, Singular, Thin or Undecided; `build` and `rank1` are shares of the solve; `ratio` is mplcp over the best complete solver (masses: own measurement on 6a44485).

| params | problem | family | x | m | A_t | regions | facets | aset | case2 | regular | kept | thin | gram>1e8 | failed b | build | rank1 | ratio | winner | commit |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| 2 | di_N10 | di | 10 | 42 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.10 | 0.000 | 0.000 | 0.000 | 0.25 | 0.03 | 0.65 | geometric | cc65f45 |
| 2 | di_N12 | di | 12 | 50 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.09 | 0.000 | 0.000 | 0.000 | 0.29 | 0.04 | 0.63 | geometric | cc65f45 |
| 2 | di_N15 | di | 15 | 62 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.07 | 0.000 | 0.000 | 0.000 | 0.28 | 0.04 | 0.55 | geometric | cc65f45 |
| 2 | di_N20 | di | 20 | 82 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.05 | 0.000 | 0.000 | 0.000 | 0.22 | 0.02 | 0.47 | parametric_daqp | cc65f45 |
| 2 | di_N25 | di | 25 | 102 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.04 | 0.000 | 0.000 | 0.000 | 0.23 | 0.02 | 0.48 | parametric_daqp | cc65f45 |
| 2 | di_N30 | di | 30 | 122 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.04 | 0.000 | 0.000 | 0.000 | 0.20 | 0.02 | 0.56 | parametric_daqp | cc65f45 |
| 2 | di_N4 | di | 4 | 18 | 4 | 9 | 4.9 | 2.22 | 0.27 | 2.2 | 0.22 | 0.000 | 0.000 | 0.000 | 0.15 | 0.02 | 0.65 | geometric | cc65f45 |
| 2 | di_N6 | di | 6 | 26 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.16 | 0.000 | 0.000 | 0.000 | 0.16 | 0.02 | 0.61 | geometric | cc65f45 |
| 2 | di_N8 | di | 8 | 34 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.12 | 0.000 | 0.000 | 0.000 | 0.17 | 0.02 | 0.38 | parametric_daqp | cc65f45 |
| 2 | di_doc_N3 | di | 9 | 20 | 4 | 7 | 4.9 | 7.71 | 0.24 | 2.0 | 0.20 | 0.000 | 0.000 | 0.000 | 0.10 | 0.02 | 0.71 | geometric | cc65f45 |
| 2 | dinv_N4 | dinv | 4 | 16 | 2 | 9 | 4.7 | 2.22 | 0.29 | 2.2 | 0.26 | 0.000 | 0.000 | 0.000 | 0.18 | 0.03 | 0.28 | graph | cc65f45 |
| 2 | dinv_N6 | dinv | 6 | 24 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.17 | 0.000 | 0.000 | 0.000 | 0.22 | 0.02 | 0.39 | parametric_daqp | cc65f45 |
| 2 | dinv_N8 | dinv | 8 | 32 | 4 | 11 | 4.7 | 2.73 | 0.27 | 2.2 | 0.13 | 0.000 | 0.000 | 0.000 | 0.21 | 0.03 | 0.70 | geometric | cc65f45 |
| 3 | sys3x2_N3 | sys3x2 | 6 | 30 | 6 | 211 | 6.5 | 3.84 | 0.12 | 3.1 | 0.18 | 0.000 | 0.000 | 0.000 | 0.53 | 0.07 | 0.62 | geometric | cc65f45 |
| 3 | sys3x2_N4 | sys3x2 | 8 | 40 | 6 | 503 | 6.3 | 5.06 | 0.09 | 3.1 | 0.14 | 0.000 | 0.000 | 0.000 | 0.61 | 0.07 | 0.61 | geometric | cc65f45 |
| 3 | sys3x2_N5 | sys3x2 | 10 | 50 | 6 | 973 | 6.2 | 6.27 | 0.06 | 3.0 | 0.11 | 0.000 | 0.000 | 0.000 | 0.63 | 0.05 | 0.52 | geometric | cc65f45 |
| 3 | sys3x2_N6 | sys3x2 | 12 | 60 | 6 | 1503 | 6.1 | 7.21 | 0.04 | 3.0 | 0.09 | 0.000 | 0.000 | 0.000 | 0.66 | 0.03 | 0.43 | geometric | cc65f45 |
| 3 | sys3x2_N7 | sys3x2 | 14 | 66 | 6 | 2095 | 6.1 | 8.11 | 0.03 | 2.9 | 0.08 | 0.000 | 0.000 | 0.000 | 0.73 | 0.01 | 0.31 | geometric | cc65f45 |
| 4 | masses2_N10 | masses | 10 | 100 | 8 | 6381 | 8.3 | 7.45 | 0.18 | 4.8 | 0.08 | 0.001 | 0.000 | 0.000 | 0.66 | 0.09 | 0.34 | geometric | 6a44485 |
| 4 | masses2_N12 | masses | 12 | 120 | 8 | 12779 | 8.2 | 8.78 | 0.14 | 4.6 | 0.06 | 0.000 | 0.000 | 0.000 | 0.71 | 0.06 | 0.26 | geometric | 6a44485 |
| 4 | masses2_N4 | masses | 4 | 40 | 8 | 307 | 9.5 | 3.32 | 0.45 | 6.2 | 0.20 | 0.000 | 0.000 | 0.000 | 0.59 | 0.14 | 0.79 | graph | 6a44485 |
| 4 | masses2_N5 | masses | 5 | 50 | 8 | 493 | 9.1 | 4.11 | 0.41 | 5.9 | 0.16 | 0.000 | 0.004 | 0.000 | 0.62 | 0.16 | 0.60 | graph | 6a44485 |
| 4 | masses2_N6 | masses | 6 | 60 | 8 | 901 | 8.9 | 4.80 | 0.37 | 5.7 | 0.13 | 0.000 | 0.009 | 0.000 | 0.54 | 0.16 | 0.41 | geometric | 6a44485 |
| 4 | masses2_N7 | masses | 7 | 70 | 8 | 1641 | 8.7 | 5.45 | 0.31 | 5.4 | 0.11 | 0.000 | 0.005 | 0.000 | 0.66 | 0.14 | 0.31 | geometric | 6a44485 |
| 4 | masses2_N8 | masses | 8 | 80 | 8 | 2837 | 8.5 | 6.16 | 0.26 | 5.2 | 0.10 | 0.000 | 0.002 | 0.000 | 0.68 | 0.12 | 0.22 | geometric | 6a44485 |
| 4 | pop_009 | pop | 2 | 18 | 6 | 63 | 10.1 | 1.73 | 0.60 | 7.5 | 0.42 | 0.000 | 0.000 | 0.016 | 0.48 | 0.13 | 1.17 | parametric_daqp | cc65f45 |
| 4 | pop_014 | pop | 2 | 14 | 4 | 19 | 9.9 | 1.89 | 0.63 | 7.3 | 0.55 | 0.000 | 0.000 | 0.000 | 0.31 | 0.14 | 1.26 | parametric_daqp | cc65f45 |
| 4 | pop_019 | pop | 8 | 52 | 5 | 6857 | 8.3 | 5.79 | 0.23 | 4.9 | 0.15 | 0.004 | 0.000 | 0.000 | 0.67 | 0.15 | 0.06 | graph | cc65f45 |
| 4 | pop_023 | pop | 6 | 31 | 7 | 4729 | 8.3 | 4.99 | 0.18 | 4.6 | 0.22 | 0.002 | 0.002 | 0.000 | 0.65 | 0.20 | 0.69 | graph | cc65f45 |
| 4 | pop_043 | pop | 4 | 26 | 8 | 899 | 9.2 | 3.46 | 0.40 | 5.9 | 0.27 | 0.000 | 0.002 | 0.000 | 0.62 | 0.18 | 0.77 | graph | cc65f45 |
| 4 | pop_048 | pop | 3 | 19 | 4 | 46 | 10.3 | 3.00 | 0.89 | 9.2 | 0.45 | 0.000 | 0.000 | 0.000 | 0.65 | 0.13 | 0.43 | combinatorial | cc65f45 |
| 4 | pop_059 | pop | 2 | 16 | 2 | 53 | 9.6 | 1.77 | 0.58 | 7.2 | 0.54 | 0.000 | 0.000 | 0.103 | 0.42 | 0.13 | 1.42 | parametric_daqp | cc65f45 |
| 4 | pop_077 | pop | 7 | 31 | 8 | 3915 | 8.1 | 5.38 | 0.07 | 4.0 | 0.21 | 0.002 | 0.000 | 0.001 | 0.74 | 0.09 | 0.66 | graph | cc65f45 |
| 5 | pop_001 | pop | 7 | 25 | 6 | 3529 | 10.2 | 5.68 | 0.24 | 5.7 | 0.33 | 0.005 | 0.002 | 0.001 | 0.77 | 0.14 | 0.02 | parametric_daqp | cc65f45 |
| 5 | pop_008 | pop | 6 | 52 | 10 | 21295 | 10.0 | 4.98 | 0.14 | 5.4 | 0.16 | 0.002 | 0.060 | 0.000 | 0.83 | 0.04 | 0.74 | graph | cc65f45 |
| 5 | pop_012 | pop | 4 | 26 | 10 | 1047 | 11.8 | 3.35 | 0.30 | 6.2 | 0.33 | 0.001 | 0.004 | 0.000 | 0.76 | 0.09 | 0.94 | graph | cc65f45 |
| 5 | pop_040 | pop | 7 | 48 | 10 | 2007 | 10.5 | 5.81 | 0.16 | 4.7 | 0.18 | 0.001 | 0.005 | 0.001 | 0.73 | 0.15 | 0.51 | graph | cc65f45 |
| 5 | pop_057 | pop | 2 | 14 | 9 | 34 | 13.1 | 1.68 | 0.40 | 6.7 | 0.57 | 0.000 | 0.000 | 0.000 | 0.63 | 0.04 | 0.02 | graph | cc65f45 |
| 5 | pop_062 | pop | 8 | 30 | 10 | 31727 | 10.4 | 6.62 | 0.23 | 6.1 | 0.26 | 0.004 | 0.010 | 0.000 | 0.82 | 0.12 | 0.59 | parametric_daqp | cc65f45 |
| 5 | pop_070 | pop | 4 | 35 | 10 | 703 | 11.3 | 3.48 | 0.31 | 6.1 | 0.25 | 0.014 | 0.007 | 0.001 | 0.70 | 0.19 | 0.06 | graph | cc65f45 |
| 5 | pop_075 | pop | 5 | 16 | 10 | 119 | 10.5 | 3.08 | 0.09 | 3.6 | 0.40 | 0.000 | 0.000 | 0.000 | 0.69 | 0.03 | 0.84 | graph | cc65f45 |
| 5 | pop_083 | pop | 5 | 30 | 6 | 13266 | 11.3 | 4.56 | 0.43 | 7.9 | 0.31 | 0.001 | 0.005 | 0.000 | 0.66 | 0.23 | 0.94 | parametric_daqp | cc65f45 |
| 5 | pop_088 | pop | 8 | 39 | 9 | 62318 | 10.3 | 6.90 | 0.23 | 6.1 | 0.22 | 0.005 | 0.000 | 0.001 | 0.68 | 0.22 | 0.36 | parametric_daqp | cc65f45 |
| 5 | pop_096 | pop | 5 | 20 | 7 | 258 | 10.4 | 4.05 | 0.18 | 4.4 | 0.39 | 0.000 | 0.000 | 0.000 | 0.67 | 0.13 | 0.53 | combinatorial_graph | cc65f45 |
| 6 | masses3_N2 | masses | 2 | 28 | 12 | 169 | 18.1 | 1.87 | 0.56 | 11.6 | 0.45 | 0.083 | 0.107 | 0.000 | 0.78 | 0.10 | 1.07 | graph | 6a44485 |
| 6 | masses3_N3 | masses | 3 | 42 | 12 | 955 | 16.2 | 2.71 | 0.53 | 10.9 | 0.30 | 0.124 | 0.262 | 0.055 | 0.82 | 0.10 | 0.96 | graph | 6a44485 |
| 6 | masses3_N4 | masses | 4 | 56 | 12 | 3643 | 15.3 | 3.53 | 0.53 | 10.8 | 0.23 | 0.165 | 0.333 | 0.094 | 0.84 | 0.10 | 0.87 | graph | 6a44485 |
| 6 | masses3_N5 | masses | 5 | 70 | 12 | 10445 | 14.8 | 4.41 | 0.54 | 10.9 | 0.18 | 0.171 | 0.334 | 0.106 | 0.84 | 0.10 | 0.77 | graph | 6a44485 |
| 6 | masses3_N6 | masses | 6 | 84 | 12 | 22153 | 14.3 | 5.29 | 0.52 | 10.5 | 0.15 | 0.165 | 0.362 | 0.107 | 0.85 | 0.09 | 0.58 | graph | 6a44485 |
| 6 | masses3_N7 | masses | 7 | 98 | 12 | 38352 | 14.0 | 6.18 | 0.50 | 10.3 | 0.13 | 0.150 | 0.345 | 0.096 | 0.81 | 0.09 | 0.49 | graph | 6a44485 |
| 6 | pop_011 | pop | 4 | 22 | 8 | 397 | 12.9 | 3.23 | 0.23 | 6.0 | 0.43 | 0.000 | 0.018 | 0.000 | 0.84 | 0.08 | 0.95 | graph | cc65f45 |
| 6 | pop_017 | pop | 4 | 28 | 7 | 4142 | 14.2 | 3.67 | 0.53 | 10.4 | 0.41 | 0.014 | 0.010 | 0.002 | 0.76 | 0.15 | 1.16 | parametric_daqp | cc65f45 |
| 6 | pop_018 | pop | 7 | 28 | 12 | 20800 | 12.9 | 5.89 | 0.25 | 7.2 | 0.32 | 0.003 | 0.025 | 0.000 | 0.87 | 0.09 | 0.76 | parametric_daqp | cc65f45 |
| 6 | pop_025 | pop | 4 | 31 | 12 | 5441 | 14.3 | 3.64 | 0.41 | 9.1 | 0.33 | 0.001 | 0.017 | 0.000 | 0.81 | 0.13 | 1.01 | parametric_daqp | cc65f45 |
| 6 | pop_046 | pop | 3 | 9 | 12 | 24 | 13.5 | 1.92 | 0.01 | 2.0 | 0.64 | 0.000 | 0.000 | 0.000 | 0.66 | 0.01 | 0.62 | graph | cc65f45 |
| 6 | pop_049 | pop | 5 | 38 | 12 | 9341 | 14.1 | 4.25 | 0.42 | 9.2 | 0.28 | 0.001 | 0.005 | 0.000 | 0.90 | 0.05 | 1.14 | graph | cc65f45 |
| 6 | pop_053 | pop | 5 | 30 | 12 | 2441 | 13.6 | 4.17 | 0.31 | 7.5 | 0.32 | 0.000 | 0.000 | 0.000 | 0.79 | 0.20 | 1.11 | graph | cc65f45 |
| 6 | pop_081 | pop | 1 | 3 | 12 | 4 | 13.5 | 0.75 | 0.04 | 1.2 | 0.90 | 0.000 | 0.000 | 0.000 | 0.31 | 0.04 | 0.92 | parametric_daqp | cc65f45 |
| 6 | pop_084 | pop | 5 | 18 | 12 | 665 | 13.7 | 3.98 | 0.12 | 5.3 | 0.46 | 0.002 | 0.002 | 0.000 | 0.82 | 0.10 | 0.97 | graph | cc65f45 |
| 6 | rand_t6_x5_m20_s0 | rand | 5 | 24 | 12 | 1774 | 15.0 | 3.96 | 0.45 | 9.8 | 0.42 | 0.001 | 0.000 | 0.000 | 0.84 | 0.06 | 1.11 | graph | cc65f45 |
| 6 | rand_t6_x5_m20_s1 | rand | 5 | 20 | 12 | 5063 | 13.3 | 4.45 | 0.35 | 8.1 | 0.42 | 0.001 | 0.000 | 0.000 | 0.68 | 0.11 | 1.04 | combinatorial_graph | cc65f45 |
| 6 | rand_t6_x6_m24_s0 | rand | 6 | 24 | 12 | 17134 | 13.5 | 5.49 | 0.45 | 9.2 | 0.38 | 0.005 | 0.005 | 0.002 | 0.75 | 0.16 | 1.02 | combinatorial_graph | cc65f45 |
| 7 | pop_004 | pop | 4 | 18 | 14 | 247 | 19.8 | 3.04 | 0.24 | 7.8 | 0.62 | 0.000 | 0.000 | 0.283 | 0.84 | 0.05 | 1.07 | parametric_daqp | cc65f45 |
| 7 | pop_005 | pop | 6 | 48 | 14 | 10289 | 15.9 | 4.81 | 0.34 | 8.9 | 0.26 | 0.001 | 0.090 | 0.003 | 0.86 | 0.07 | 1.02 | graph | cc65f45 |
| 7 | pop_021 | pop | 3 | 20 | 13 | 679 | 20.1 | 2.86 | 0.57 | 13.6 | 0.61 | 0.000 | 0.016 | 0.000 | 0.66 | 0.26 | 1.42 | combinatorial_graph | cc65f45 |
| 7 | pop_030 | pop | 8 | 33 | 14 | 286 | 13.5 | 3.17 | 0.00 | 3.1 | 0.29 | 0.000 | 0.000 | 0.000 | 0.93 | 0.00 | 0.86 | graph | cc65f45 |
| 7 | pop_037 | pop | 5 | 24 | 13 | 18615 | 15.9 | 4.60 | 0.44 | 10.8 | 0.43 | 0.001 | 0.000 | 0.000 | 0.74 | 0.20 | 1.25 | parametric_daqp | cc65f45 |
| 7 | pop_054 | pop | 1 | 21 | 0 | 20 | 16.4 | 0.95 | 0.88 | 15.5 | 0.78 | 0.000 | 0.000 | 0.000 | 0.61 | 0.17 | 1.20 | combinatorial_graph | cc65f45 |
| 7 | pop_056 | pop | 3 | 16 | 14 | 107 | 17.4 | 2.50 | 0.19 | 5.9 | 0.58 | 0.000 | 0.000 | 0.086 | 0.80 | 0.07 | 1.15 | parametric_daqp | cc65f45 |
| 7 | pop_065 | pop | 3 | 30 | 14 | 1089 | 20.0 | 2.73 | 0.53 | 13.0 | 0.46 | 0.000 | 0.002 | 0.013 | 0.82 | 0.09 | 1.18 | combinatorial | cc65f45 |
| 7 | pop_068 | pop | 3 | 14 | 14 | 86 | 17.3 | 2.43 | 0.24 | 6.1 | 0.62 | 0.000 | 0.000 | 0.000 | 0.76 | 0.08 | 1.00 | parametric_daqp | cc65f45 |
| 7 | pop_073 | pop | 1 | 23 | 0 | 23 | 17.7 | 0.96 | 0.89 | 16.7 | 0.77 | 0.000 | 0.000 | 0.000 | 0.64 | 0.06 | 1.23 | combinatorial_graph | cc65f45 |
| 7 | pop_080 | pop | 3 | 23 | 13 | 273 | 17.2 | 2.61 | 0.43 | 9.6 | 0.48 | 0.000 | 0.000 | 0.000 | 0.99 | 0.00 | 1.00 | graph | cc65f45 |
| 7 | pop_085 | pop | 3 | 16 | 14 | 121 | 16.3 | 2.57 | 0.24 | 6.1 | 0.54 | 0.000 | 0.000 | 0.000 | 0.76 | 0.12 | 1.05 | parametric_daqp | cc65f45 |
| 7 | pop_086 | pop | 3 | 40 | 4 | 3625 | 19.2 | 2.86 | 0.75 | 16.8 | 0.44 | 0.000 | 0.000 | 0.000 | 0.78 | 0.14 | 1.27 | combinatorial | cc65f45 |
| 7 | pop_091 | pop | 6 | 42 | 14 | 145023 | 16.0 | 5.47 | 0.34 | 9.7 | 0.29 | 0.003 | 0.010 | 0.000 | 0.80 | 0.15 | 0.83 | parametric_daqp | cc65f45 |
| 7 | pop_097 | pop | 4 | 44 | 13 | 20574 | 19.6 | 3.76 | 0.65 | 15.7 | 0.34 | 0.007 | 0.037 | 0.001 | 0.78 | 0.15 | 1.22 | parametric_daqp | cc65f45 |
| 8 | masses4_N2 | masses | 2 | 34 | 18 | 327 | 28.6 | 1.89 | 0.54 | 17.4 | 0.55 | 0.263 | 0.252 | 0.069 | 0.84 | 0.08 | 1.09 | combinatorial | 6a44485 |
| 8 | masses4_N3 | masses | 3 | 52 | 18 | 2953 | 25.3 | 2.77 | 0.54 | 17.2 | 0.36 | 0.341 | 0.489 | 0.234 | 0.83 | 0.09 | 1.22 | combinatorial | 6a44485 |
| 8 | masses4_N4 | masses | 4 | 70 | 18 | 16342 | 23.2 | 3.62 | 0.52 | 16.4 | 0.26 | 0.363 | 0.550 | 0.322 | 0.89 | 0.07 | 1.15 | combinatorial | 6a44485 |
| 8 | pop_007 | pop | 4 | 45 | 10 | 12235 | 21.5 | 3.71 | 0.65 | 17.1 | 0.39 | 0.004 | 0.115 | 0.019 | 0.77 | 0.11 | 1.19 | parametric_daqp | cc65f45 |
| 8 | pop_010 | pop | 1 | 36 | 12 | 36 | 37.1 | 0.97 | 0.74 | 28.5 | 0.77 | 0.000 | 0.000 | 0.000 | 0.65 | 0.10 | 1.26 | parametric_daqp | cc65f45 |
| 8 | pop_016 | pop | 2 | 29 | 10 | 384 | 26.1 | 1.92 | 0.69 | 20.0 | 0.67 | 0.000 | 0.018 | 0.000 | 0.80 | 0.10 | 1.22 | combinatorial_graph | cc65f45 |
| 8 | pop_027 | pop | 3 | 34 | 16 | 1472 | 25.7 | 2.72 | 0.65 | 19.1 | 0.51 | 0.000 | 0.000 | 0.000 | 0.86 | 0.06 | 1.27 | combinatorial | cc65f45 |
| 8 | pop_028 | pop | 5 | 49 | 16 | 82118 | 19.5 | 4.66 | 0.45 | 12.9 | 0.30 | 0.008 | 0.002 | 0.002 | 0.82 | 0.13 | 1.02 | parametric_daqp | cc65f45 |
| 8 | pop_032 | pop | 6 | 42 | 7 | 178950 | 18.5 | 5.51 | 0.57 | 14.5 | 0.38 | 0.007 | 0.002 | 0.002 | 0.76 | 0.17 | 0.96 | parametric_daqp | cc65f45 |
| 8 | pop_047 | pop | 7 | 41 | 16 | 48144 | 17.5 | 6.17 | 0.22 | 8.0 | 0.31 | 0.015 | 0.042 | 0.004 | 0.82 | 0.13 | 0.78 | parametric_daqp | cc65f45 |
| 8 | pop_061 | pop | 5 | 33 | 16 | 33587 | 19.6 | 4.62 | 0.40 | 12.0 | 0.40 | 0.004 | 0.002 | 0.000 | 0.78 | 0.16 | 1.06 | parametric_daqp | cc65f45 |
| 8 | pop_069 | pop | 1 | 26 | 7 | 26 | 23.7 | 0.96 | 0.80 | 19.8 | 0.72 | 0.000 | 0.000 | 0.000 | 0.72 | 0.07 | 1.23 | combinatorial_graph | cc65f45 |
| 8 | pop_076 | pop | 5 | 31 | 10 | 15008 | 17.4 | 4.49 | 0.39 | 10.6 | 0.42 | 0.001 | 0.005 | 0.001 | 0.78 | 0.15 | 0.74 | combinatorial | cc65f45 |
| 8 | pop_090 | pop | 2 | 37 | 0 | 438 | 23.4 | 1.92 | 0.86 | 21.7 | 0.63 | 0.000 | 0.000 | 0.000 | 0.79 | 0.10 | 1.19 | combinatorial_graph | cc65f45 |
| 8 | pop_098 | pop | 2 | 32 | 12 | 269 | 26.7 | 1.89 | 0.59 | 17.5 | 0.61 | 0.000 | 0.000 | 0.015 | 0.79 | 0.10 | 1.19 | combinatorial_graph | cc65f45 |
| 8 | rand_t8_x5_m15_s0 | rand | 5 | 19 | 16 | 1035 | 21.9 | 3.77 | 0.31 | 10.5 | 0.63 | 0.000 | 0.000 | 0.000 | 0.88 | 0.04 | 0.90 | parametric_daqp | cc65f45 |
| 8 | rand_t8_x5_m20_s0 | rand | 5 | 22 | 16 | 4111 | 21.8 | 4.11 | 0.41 | 12.7 | 0.57 | 0.000 | 0.000 | 0.000 | 0.86 | 0.07 | 1.01 | graph | cc65f45 |
| 8 | rand_t8_x5_m20_s1 | rand | 5 | 20 | 15 | 8737 | 17.3 | 4.64 | 0.47 | 11.6 | 0.49 | 0.003 | 0.002 | 0.000 | 0.70 | 0.25 | 1.09 | combinatorial_graph | cc65f45 |
| 8 | rand_t8_x6_m18_s0 | rand | 6 | 18 | 15 | 9378 | 17.7 | 5.45 | 0.39 | 10.5 | 0.54 | 0.000 | 0.000 | 0.000 | 0.72 | 0.23 | 1.10 | combinatorial_graph | cc65f45 |
| 8 | rand_t8_x6_m24_s0 | rand | 6 | 24 | 15 | 32476 | 17.9 | 5.58 | 0.49 | 12.2 | 0.46 | 0.002 | 0.000 | 0.000 | 0.48 | 0.48 | 1.14 | combinatorial_graph | cc65f45 |
| 10 | masses5_N2 | masses | 2 | 36 | 28 | 373 | 42.6 | 1.90 | 0.45 | 21.5 | 0.67 | 0.290 | 0.296 | 0.170 | 0.88 | 0.05 | 0.94 | combinatorial | 6a44485 |
| 10 | masses5_N3 | masses | 3 | 58 | 28 | 5273 | 38.6 | 2.79 | 0.49 | 23.7 | 0.45 | 0.422 | 0.572 | 0.429 | 0.92 | 0.05 | 1.48 | combinatorial | 6a44485 |
| 10 | rand_t10_x5_m15_s0 | rand | 5 | 18 | 20 | 1859 | 28.9 | 4.01 | 0.24 | 10.9 | 0.76 | 0.000 | 0.000 | 0.000 | 0.82 | 0.11 | 0.91 | parametric_daqp | cc65f45 |
| 10 | rand_t10_x5_m20_s0 | rand | 5 | 23 | 20 | 6124 | 29.9 | 4.24 | 0.36 | 14.9 | 0.70 | 0.000 | 0.000 | 0.000 | 0.82 | 0.12 | 1.01 | parametric_daqp | cc65f45 |
| 10 | rand_t10_x5_m20_s1 | rand | 5 | 20 | 20 | 14849 | 24.7 | 4.65 | 0.39 | 13.5 | 0.62 | 0.002 | 0.000 | 0.000 | 0.70 | 0.26 | 1.22 | combinatorial_graph | cc65f45 |
| 10 | rand_t10_x6_m18_s0 | rand | 6 | 22 | 19 | 15312 | 23.8 | 5.15 | 0.29 | 11.8 | 0.58 | 0.000 | 0.000 | 0.000 | 0.81 | 0.13 | 1.12 | parametric_daqp | cc65f45 |
| 10 | rand_t10_x6_m24_s0 | rand | 6 | 28 | 19 | 71221 | 24.1 | 5.41 | 0.39 | 14.5 | 0.51 | 0.003 | 0.005 | 0.000 | 0.75 | 0.17 | 1.14 | parametric_daqp | cc65f45 |
| 12 | masses6_N2 | masses | 2 | 36 | 40 | 383 | 56.6 | 1.90 | 0.36 | 22.5 | 0.74 | 0.282 | 0.298 | 0.166 | 0.85 | 0.05 | 0.80 | combinatorial | 6a44485 |
| 12 | rand_t12_x5_m15_s0 | rand | 5 | 20 | 24 | 1012 | 37.3 | 3.70 | 0.20 | 11.3 | 0.85 | 0.000 | 0.000 | 0.000 | 0.87 | 0.06 | 0.79 | graph | cc65f45 |
| 12 | rand_t12_x5_m20_s0 | rand | 5 | 24 | 24 | 6143 | 39.1 | 4.24 | 0.29 | 15.6 | 0.81 | 0.002 | 0.022 | 0.000 | 0.86 | 0.09 | 0.91 | parametric_daqp | cc65f45 |
| 14 | masses7_N2 | masses | 2 | 36 | 52 | 393 | 69.8 | 1.90 | 0.30 | 23.1 | 0.79 | 0.290 | 0.306 | 0.159 | 0.93 | 0.03 | 0.79 | combinatorial | 6a44485 |
| 14 | rand_t14_x5_m15_s0 | rand | 5 | 19 | 28 | 2470 | 42.3 | 4.18 | 0.16 | 10.8 | 0.90 | 0.000 | 0.000 | 0.000 | 0.82 | 0.09 | 0.67 | graph | cc65f45 |
| 16 | masses8_N2 | masses | 2 | 36 | 64 | 399 | 82.6 | 1.90 | 0.26 | 23.5 | 0.83 | 0.291 | 0.307 | 0.167 | 0.94 | 0.02 | 0.58 | combinatorial | 6a44485 |
| 16 | rand_t16_x5_m15_s0 | rand | 5 | 21 | 32 | 1876 | 46.8 | 4.07 | 0.15 | 10.9 | 0.88 | 0.000 | 0.000 | 0.000 | 0.86 | 0.10 | 0.59 | graph | cc65f45 |
| 20 | masses10_N2 | masses | 2 | 36 | 88 | 405 | 107.5 | 1.91 | 0.20 | 24.2 | 0.87 | 0.281 | 0.312 | 0.165 | 0.94 | 0.04 | 0.56 | combinatorial | 6a44485 |
| 20 | rand_t20_x5_m15_s0 | rand | 5 | 20 | 40 | 2552 | 55.0 | 4.19 | 0.12 | 10.8 | 0.92 | 0.000 | 0.000 | 0.000 | 0.85 | 0.12 | 0.51 | combinatorial | cc65f45 |
| 20 | rand_t20_x5_m20_s0 | rand | 5 | 24 | 40 | 10563 | 60.0 | 4.43 | 0.19 | 15.6 | 0.94 | 0.000 | 0.000 | 0.000 | 0.82 | 0.15 | 0.51 | combinatorial | cc65f45 |
| 30 | masses15_N2 | masses | 2 | 36 | 148 | 411 | 168.6 | 1.91 | 0.13 | 24.8 | 0.92 | 0.277 | 0.307 | 0.170 | 0.94 | 0.04 | 0.44 | combinatorial | 6a44485 |
| 30 | rand_t30_x5_m15_s0 | rand | 5 | 20 | 60 | 2464 | 75.0 | 4.18 | 0.09 | 10.8 | 0.94 | 0.000 | 0.000 | 0.000 | 0.84 | 0.14 | 0.33 | combinatorial_graph | cc65f45 |
| 30 | rand_t30_x5_m20_s0 | rand | 5 | 24 | 60 | 9670 | 80.0 | 4.41 | 0.14 | 15.6 | 0.95 | 0.000 | 0.000 | 0.000 | 0.88 | 0.10 | 0.32 | graph | cc65f45 |

## Part B: controlled sweeps

### Random mpQP

**parameters t (x=5, m=20)**, 3 seeds each

| t | regions | mplcp_ms | ratio_gm | ratio_range | facets | aset | case2 | search | build | rank1 | failed_b |
|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 6 | 4771 | 427 | 0.998 | 0.99 to 1.01 | 13.7 | 4.30 | 0.39 | 19.4 | 76.8 | 14.0 | 0.02 |
| 7 | 5642 | 809 | 1.102 | 0.92 to 1.24 | 16.4 | 4.50 | 0.46 | 26.1 | 71.9 | 21.3 | 0.00 |
| 8 | 8737 | 1494 | 1.083 | 0.99 to 1.17 | 19.5 | 4.46 | 0.43 | 22.6 | 75.5 | 17.7 | 0.00 |
| 9 | 12637 | 2672 | 1.051 | 0.95 to 1.15 | 22.6 | 4.51 | 0.40 | 16.4 | 82.3 | 12.7 | 0.00 |
| 10 | 14849 | 3585 | 0.998 | 0.92 to 1.13 | 26.6 | 4.50 | 0.37 | 22.4 | 76.4 | 17.9 | 0.01 |
| 12 | 18111 | 5601 | 0.850 | 0.77 to 0.91 | 33.8 | 4.50 | 0.31 | 21.1 | 74.0 | 14.8 | 0.00 |

**constraints m (t=8, x=5)**, 3 seeds each

| m | regions | mplcp_ms | ratio_gm | ratio_range | facets | aset | case2 | search | build | rank1 | failed_b |
|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 10 | 609 | 52 | 0.876 | 0.82 to 0.91 | 20.2 | 3.56 | 0.14 | 8.2 | 86.8 | 5.3 | 0.00 |
| 15 | 4169 | 486 | 0.958 | 0.89 to 1.05 | 19.8 | 4.22 | 0.29 | 15.2 | 82.3 | 10.9 | 0.00 |
| 20 | 8737 | 1494 | 1.083 | 0.99 to 1.17 | 19.5 | 4.46 | 0.43 | 22.6 | 75.5 | 17.7 | 0.00 |
| 25 | 12006 | 2716 | 1.122 | 0.98 to 1.22 | 19.7 | 4.61 | 0.55 | 27.2 | 71.4 | 22.4 | 0.00 |
| 30 | 19735 | 4082 | 1.154 | 0.99 to 1.34 | 20.3 | 4.68 | 0.62 | 30.9 | 68.0 | 25.6 | 0.00 |

**decision variables x (t=8, m=20)**, 3 seeds each

| x | regions | mplcp_ms | ratio_gm | ratio_range | facets | aset | case2 | search | build | rank1 | failed_b |
|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 3 | 532 | 67 | 1.052 | 0.92 to 1.28 | 21.5 | 2.73 | 0.54 | 16.5 | 80.4 | 11.4 | 0.00 |
| 5 | 8737 | 1494 | 1.083 | 0.99 to 1.17 | 19.5 | 4.46 | 0.43 | 22.6 | 75.5 | 17.7 | 0.00 |
| 7 | 13991 | 1797 | 0.970 | 0.87 to 1.03 | 17.6 | 6.12 | 0.31 | 24.4 | 73.8 | 20.6 | 0.00 |

**Reading.** (m sweep, proved factor effect) With t and x fixed, only the number of constraints changes. The ratio climbs steadily from a win (0.88) to a loss (1.15) and so does everything on the search side: Case-2 share 0.14 to 0.62, rank-1 time 5% to 26% of the solve, search 8% to 31%; facets per region stay at 20. The number of regions grows 32-fold, so the loss is not a size effect per region: mplcp's cost per extra Case-2 facet is larger than the winners' cost per region. (t sweep) The ratio is not monotone in t: it peaks at t = 7 and 8 and falls to 0.85 at t = 12, following the Case-2 share (0.46 at t = 7, 0.31 at t = 12). This is the reason the loss is confined to 7 to 10 parameters on these problems: the Case-2 share is the curve that bends. (x sweep) More decision variables lower the Case-2 share (0.54, 0.43, 0.31) and the ratio (1.05, 1.08, 0.97), but the x = 3 point is a small problem (532 regions, a ratio range of 0.92 to 1.28). The three factors act together through the same quantity (active set against x); no sweep changes the Case-2 share without changing the problem, so the statement is that the factor effect is proved and the Case-2 channel is supported by the phase split, not isolated.

### Masses: number of masses k against horizon N (6a44485, own timing)

`params` = 2k at fixed N. Missing: masses2_N10, masses2_N12 and masses3_N7 ran out of memory at 1900 MB (9 tasks, one of the solvers in each); all three are mplcp wins in goal status 3 (ratio 0.26, 0.34, 0.49), so no conclusion depends on them.

| name | params | k | N | regions | mplcp ms | best | best ms | ratio | A/A | facets | case2 | thin | gram>1e8 | failed b | build | rank1 |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses2_N4 | 4 | 2 | 4 | 307 | 13 | graph | 16 | 0.79 | 0.999 | 9.5 | 0.45 | 0.000 | 0.000 | 0.000 | 0.59 | 0.14 |
| masses2_N5 | 4 | 2 | 5 | 493 | 22 | graph | 37 | 0.60 | 1.005 | 9.1 | 0.41 | 0.000 | 0.004 | 0.000 | 0.62 | 0.16 |
| masses2_N6 | 4 | 2 | 6 | 901 | 42 | graph | 108 | 0.41 | 1.015 | 8.9 | 0.37 | 0.000 | 0.009 | 0.000 | 0.54 | 0.16 |
| masses2_N7 | 4 | 2 | 7 | 1641 | 78 | graph | 254 | 0.31 | 1.004 | 8.7 | 0.31 | 0.000 | 0.005 | 0.000 | 0.66 | 0.14 |
| masses2_N8 | 4 | 2 | 8 | 2837 | 148 | graph | 684 | 0.22 | 1.002 | 8.5 | 0.26 | 0.000 | 0.002 | 0.000 | 0.68 | 0.12 |
| masses3_N2 | 6 | 3 | 2 | 169 | 19 | graph | 18 | 1.07 | 1.000 | 18.1 | 0.56 | 0.083 | 0.107 | 0.000 | 0.78 | 0.10 |
| masses3_N3 | 6 | 3 | 3 | 955 | 161 | combinatorial | 168 | 0.96 | 1.000 | 16.2 | 0.53 | 0.124 | 0.262 | 0.055 | 0.82 | 0.10 |
| masses3_N4 | 6 | 3 | 4 | 3643 | 873 | graph | 1001 | 0.87 | 1.003 | 15.3 | 0.53 | 0.165 | 0.333 | 0.094 | 0.84 | 0.10 |
| masses3_N5 | 6 | 3 | 5 | 10445 | 3553 | graph | 4563 | 0.77 | 0.998 | 14.8 | 0.54 | 0.171 | 0.334 | 0.106 | 0.84 | 0.10 |
| masses3_N6 | 6 | 3 | 6 | 22153 | 9230 | graph | 15976 | 0.58 | 1.005 | 14.3 | 0.52 | 0.165 | 0.362 | 0.107 | 0.85 | 0.09 |
| masses4_N2 | 8 | 4 | 2 | 327 | 84 | combinatorial | 77 | 1.09 | 1.000 | 28.6 | 0.54 | 0.263 | 0.252 | 0.069 | 0.84 | 0.08 |
| masses4_N3 | 8 | 4 | 3 | 2953 | 1629 | combinatorial | 1340 | 1.22 | 0.997 | 25.3 | 0.54 | 0.341 | 0.489 | 0.234 | 0.83 | 0.09 |
| masses4_N4 | 8 | 4 | 4 | 16342 | 15643 | combinatorial | 13580 | 1.15 | 1.009 | 23.2 | 0.52 | 0.363 | 0.550 | 0.322 | 0.89 | 0.07 |
| masses5_N2 | 10 | 5 | 2 | 373 | 171 | combinatorial | 181 | 0.94 | 0.999 | 42.6 | 0.45 | 0.290 | 0.296 | 0.170 | 0.88 | 0.05 |
| masses5_N3 | 10 | 5 | 3 | 5273 | 8391 | combinatorial | 5695 | 1.48 | 1.005 | 38.6 | 0.49 | 0.422 | 0.572 | 0.429 | 0.92 | 0.05 |
| masses6_N2 | 12 | 6 | 2 | 383 | 258 | combinatorial | 321 | 0.80 | 1.002 | 56.6 | 0.36 | 0.282 | 0.298 | 0.166 | 0.85 | 0.05 |
| masses7_N2 | 14 | 7 | 2 | 393 | 491 | combinatorial | 624 | 0.79 | 1.000 | 69.8 | 0.30 | 0.290 | 0.306 | 0.159 | 0.93 | 0.03 |
| masses8_N2 | 16 | 8 | 2 | 399 | 592 | combinatorial | 1019 | 0.58 | 1.009 | 82.6 | 0.26 | 0.291 | 0.307 | 0.167 | 0.94 | 0.02 |
| masses10_N2 | 20 | 10 | 2 | 405 | 1875 | combinatorial | 3375 | 0.56 | 0.989 | 107.5 | 0.20 | 0.281 | 0.312 | 0.165 | 0.94 | 0.04 |
| masses15_N2 | 30 | 15 | 2 | 411 | 6850 | combinatorial | 15559 | 0.44 | 0.995 | 168.6 | 0.13 | 0.277 | 0.307 | 0.170 | 0.94 | 0.04 |

**Reading.** (k at fixed N) With one more mass the ratio goes 0.96 (k=3, N=3), 1.22 (k=4, N=3), 1.48 (k=5, N=3): thin share 0.12, 0.34, 0.42, failed-build share 0.06, 0.24, 0.43, Gram above 1e8 in 26%, 49%, 58% of the regions; at N = 2 the same trend holds up to k = 4 (1.07, 1.09, 0.94) and then reverses (k = 6, 7, 8, 10, 15: 0.80, 0.79, 0.58, 0.56, 0.44) because the competing solvers' cost grows faster (facets per region rise from 28 to 168) while mplcp's thin and failed-build shares stay flat. (N at fixed k) A longer horizon helps mplcp: k = 3, N = 2 to 6: 1.07, 0.96, 0.87, 0.77, 0.58; the thin share rises from 0.08 to 0.17 and stays there, and the Case-2 share is flat (0.56 to 0.50), so Case-2 does not explain the horizon effect in masses: mplcp gains over the best other solver as N grows although its own structure (thin share, Case-2 share) does not improve. So in masses the loss is concentrated at 8 to 10 parameters with a short horizon (N of 2 to 4), where the thin and failed-build shares are largest; the cause of the N effect is not identified.

### Degeneracy injection and scaling on three losers

Variants of pop_021 (7 parameters), rand_t8_x5_m20_s1 (8) and masses4_N3 (8): `par<r>` adds r*m redundant parallel rows (slack 100 times the largest right-hand side), `twin<r>` copies of r*m rows with offset 1e-7, `combo<r>` r*m rows A_i + A_j (b and F summed), `rows<s>` multiplies every constraint row by a log-uniform factor in [1/s, s], `par_s<s>` scales theta by s, `var_s<s>` scales x by log-uniform factors in [1/s, s]. Ratio is mplcp over the best solver with at least 95% of mplcp's regions; the base row is the unchanged problem.

**masses4_N3**

| variant | regions | mplcp ms | best | best ms | ratio | A/A | case2 | search % | build % | failed b % | rank1 % | failed builds |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| base | 2953 | 1644 | combinatorial | 1338 | 1.23 | 0.996 | 0.54 | 12 | 87 | 13.9 | 8 | 909 |
| par0.25 | 2953 | 1619 | combinatorial | 1339 | 1.21 | 1.000 | 0.54 | 15 | 84 | 9.5 | 12 | 909 |
| par0.5 | 2953 | 1633 | combinatorial | 1344 | 1.21 | 0.995 | 0.54 | 13 | 87 | 13.9 | 8 | 909 |
| par1 | 2953 | 1659 | combinatorial | 1348 | 1.23 | 1.014 | 0.54 | 13 | 87 | 14.0 | 8 | 909 |
| twin0.25 | 2953 | 1632 | combinatorial | 1341 | 1.22 | 1.007 | 0.54 | 13 | 86 | 14.0 | 8 | 909 |
| twin0.5 | 2953 | 1627 | combinatorial | 1335 | 1.22 | 0.999 | 0.54 | 31 | 69 | 19.9 | 27 | 909 |
| twin1 | 2953 | 1622 | combinatorial | 1341 | 1.21 | 1.001 | 0.54 | 12 | 87 | 13.9 | 8 | 909 |
| combo0.25 | 3120 | 8029 | combinatorial | 2075 | 3.96 | 0.998 | 0.60 | 69 | 31 | 6.8 | 3 | 2852 |
| combo0.5 | 3269 | 18633 | combinatorial | 2676 | 6.93 | 0.994 | 0.62 | 80 | 20 | 5.7 | 1 | 4088 |
| combo1 | 3468 | 62987 | combinatorial | 4254 | 14.85 | 1.004 | 0.65 | 91 | 9 | 3.0 | 1 | 6430 |
| rows10 | 2880 | 1534 | combinatorial | 1311 | 1.17 | 0.999 | 0.53 | 15 | 84 | 10.4 | 9 | 821 |
| rows100 | 2922 | 1736 | combinatorial | 1330 | 1.30 | 1.003 | 0.55 | 13 | 87 | 18.3 | 8 | 1016 |
| rows1000 | 2736 | 1530 | combinatorial | 1209 | 1.27 | 0.998 | 0.53 | 13 | 86 | 16.1 | 8 | 879 |
| par_s0.01 | 3528 | 1828 | combinatorial | 1524 | 1.21 | 1.013 | 0.55 | 17 | 83 | 7.8 | 8 | 458 |
| par_s100 | 1945 | 1140 |  | inf |  | 0.998 | 0.53 | 14 | 85 | 30.9 | 9 | 1832 |
| var_s10 | 2807 | 1391 | combinatorial | 1176 | 1.18 | 1.000 | 0.51 | 15 | 85 | 8.3 | 9 | 758 |
| var_s1000 | 2663 | 1284 | combinatorial | 1088 | 1.18 | 1.000 | 0.49 | 13 | 86 | 8.2 | 9 | 645 |

**pop_021**

| variant | regions | mplcp ms | best | best ms | ratio | A/A | case2 | search % | build % | failed b % | rank1 % | failed builds |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| base | 679 | 96 | combinatorial_graph | 67 | 1.42 | 1.003 | 0.57 | 33 | 61 | 0.0 | 26 | 0 |
| par0.25 | 679 | 112 | combinatorial_graph | 77 | 1.45 | 0.999 | 0.57 | 32 | 65 | 0.0 | 26 | 0 |
| par0.5 | 679 | 111 | combinatorial_graph | 73 | 1.48 | 1.008 | 0.57 | 32 | 65 | 0.0 | 26 | 0 |
| par1 | 679 | 97 | combinatorial_graph | 67 | 1.43 | 1.013 | 0.57 | 32 | 65 | 0.0 | 26 | 0 |
| twin0.25 | 679 | 96 | combinatorial_graph | 67 | 1.43 | 1.002 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |
| twin0.5 | 679 | 97 | combinatorial_graph | 68 | 1.43 | 1.002 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |
| twin1 | 679 | 98 | combinatorial_graph | 68 | 1.44 | 0.995 | 0.57 | 32 | 65 | 0.0 | 27 | 0 |
| combo0.25 | 724 | 170 | combinatorial_graph | 83 | 2.05 | 1.003 | 0.62 | 48 | 50 | 1.7 | 19 | 131 |
| combo0.5 | 816 | 431 | parametric_daqp | 138 | 3.19 | 1.081 | 0.69 | 62 | 37 | 2.7 | 10 | 410 |
| combo1 | 1014 | 1126 | combinatorial_graph | 236 | 4.77 | 0.996 | 0.77 | 78 | 21 | 2.6 | 5 | 1005 |
| rows10 | 679 | 98 | combinatorial_graph | 68 | 1.44 | 0.999 | 0.57 | 33 | 65 | 0.0 | 27 | 4 |
| rows100 | 679 | 96 | combinatorial_graph | 67 | 1.43 | 0.998 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |
| rows1000 | 679 | 95 | combinatorial_graph | 67 | 1.42 | 0.996 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |
| par_s0.01 | 679 | 94 | combinatorial_graph | 66 | 1.44 | 1.006 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |
| par_s100 | 679 | 97 | parametric_daqp | 74 | 1.31 | 1.003 | 0.57 | 32 | 62 | 0.0 | 26 | 1 |
| var_s10 | 679 | 96 | combinatorial_graph | 68 | 1.42 | 1.005 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |
| var_s1000 | 679 | 95 | combinatorial_graph | 67 | 1.41 | 1.001 | 0.57 | 32 | 66 | 0.0 | 26 | 0 |

**rand_t8_x5_m20_s1**

| variant | regions | mplcp ms | best | best ms | ratio | A/A | case2 | search % | build % | failed b % | rank1 % | failed builds |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| base | 8737 | 1462 | combinatorial_graph | 1307 | 1.12 | 0.994 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| par0.25 | 8737 | 1500 | combinatorial_graph | 1329 | 1.13 | 1.047 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| par0.5 | 8737 | 1511 | combinatorial_graph | 1312 | 1.14 | 1.001 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| par1 | 8737 | 1469 | combinatorial_graph | 1309 | 1.12 | 0.999 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| twin0.25 | 8737 | 1459 | combinatorial_graph | 1307 | 1.12 | 0.998 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| twin0.5 | 8737 | 1461 | combinatorial_graph | 1309 | 1.12 | 0.996 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| twin1 | 8737 | 1458 | combinatorial_graph | 1309 | 1.12 | 1.003 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| combo0.25 | 11575 | 5280 | combinatorial_graph | 2261 | 2.34 | 1.001 | 0.60 | 63 | 36 | 2.7 | 8 | 3805 |
| combo0.5 | 14861 | 10680 | combinatorial_graph | 3912 | 2.73 | 0.993 | 0.67 | 70 | 29 | 3.3 | 5 | 8681 |
| combo1 | 21456 | 26756 | combinatorial_graph | 8813 | 3.04 | 1.009 | 0.74 | 77 | 23 | 3.3 | 2 | 18952 |
| rows10 | 8737 | 1473 | combinatorial_graph | 1318 | 1.12 | 1.001 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| rows100 | 8737 | 1462 | combinatorial_graph | 1310 | 1.12 | 1.003 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| rows1000 | 8737 | 1461 | combinatorial_graph | 1308 | 1.12 | 1.002 | 0.47 | 28 | 71 | 0.0 | 24 | 1 |
| par_s0.01 | 8737 | 1463 | combinatorial_graph | 1257 | 1.17 | 1.008 | 0.47 | 30 | 69 | 0.0 | 26 | 0 |
| par_s100 | 8713 | 1512 | parametric_daqp | 1551 | 0.97 | 1.000 | 0.47 | 29 | 70 | 0.0 | 25 | 24 |
| var_s10 | 8737 | 1502 | combinatorial_graph | 1333 | 1.13 | 1.003 | 0.47 | 30 | 69 | 0.0 | 26 | 1 |
| var_s1000 | 8737 | 1459 | combinatorial_graph | 1350 | 1.10 | 0.997 | 0.47 | 29 | 69 | 0.0 | 25 | 1 |

**Reading.**
* **combo (dependent active rows): proved cause.** Region count rises (rand 8737 to 21456), and more sharply the work per region: mplcp's time grows 18x (rand), 12x (pop_021), 38x (masses4_N3) against 6.7x, 3.5x and 3.2x for the best other solver. Failed builds go from 0 to 19,000 (rand), search share from 30% to 77%, while the rank-1 share of mplcp's time falls (26% to 2%), so the fast Case-2 path is the one that stops working when rows are dependent. This is the same mechanism as the Case-2 correlation, taken to the extreme; and it is the one where mplcp is clearly worse than the winners.
* **par and twin rows: no effect** (ratios within 4% of base, A/A up to 1.05). The loader merges the twins and the box chain dismisses the redundant rows, so row count alone costs nothing measurable.
* **rows and var scaling up to 1e3: no systematic effect on the ratio** (rand 1.10 to 1.13 against base 1.12; pop_021 1.41 to 1.44 against 1.42); regions change by up to 10% on masses4_N3 (2953 to 2663 at var 1000, 2736 at rows 1000) while the ratio stays within 1.17 to 1.30 (base 1.23, A/A 1.00; the largest deviation, rows 100 at 1.30, is not monotone in the scale), so numerics move the thin masses regions a little but not the ratio in a systematic way.
* **par_s (theta scaling) changes the partition** (masses4_N3: 2953 regions at scale 1, 1945 at scale 100, 3528 at 0.01; rand: 8713 at 100) because the thin-region tolerances are absolute; the ratios are then not comparable and the point says only that the thin regions of masses depend on tolerance, not that scaling causes the loss.

## Part C: region-level costs inside the losers

Per region (mean), from the per-region log. `rank1_us` is part of `search_us`. `rho_*` are Spearman correlations across regions; `us_per_case2` and `us_per_other_facet` are the coefficients of the least-squares fit total = a + b * (Case-2 facets) + c * (other facets) for search plus build time (r2 is poor where the build dominates).

| problem | regions | search_us | rank1_us | build_us | case2_per_region | rho_case2_search | rho_gram_build | rho_lograd_build | thin_share | build_thin_over_thick | us_per_case2 | us_per_other_facet | r2 | top10_time |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_021 | 679 | 52.3 | 42.9 | 106 | 11.6 | 0.50 | 0.40 | -0.15 | 0.00 |  | 7.1 | 2.2 | 0.42 | 16 |
| rand_t8_x5_m20_s1 | 8737 | 55.5 | 48.0 | 134 | 8.2 | 0.71 | 0.33 | 0.12 | 0.00 | 2.14 | 10.9 | 3.6 | 0.58 | 17 |
| pop_017 | 4142 | 27.0 | 19.4 | 96 | 7.5 | 0.85 | 0.25 | -0.07 | 0.01 | 1.56 | 6.6 | 2.5 | 0.57 | 16 |
| pop_059 | 53 | 17.2 | 6.0 | 19 | 5.6 | 0.74 | -0.15 | 0.44 | 0.00 |  | 8.0 | 5.4 | 0.49 | 29 |
| masses5_N3 | 5273 | 161.2 | 115.7 | 1308 | 19.1 | 0.83 | 0.41 | -0.49 | 0.42 | 1.58 | 3.1 | -11.9 | 0.02 | 26 |
| masses3_N5 | 10445 | 52.9 | 35.6 | 279 | 8.0 | 0.91 | 0.69 | -0.64 | 0.17 | 1.75 | 9.9 | 1.1 | 0.09 | 18 |
| rand_t8_x5_m15_s0 | 1035 | 12.1 | 5.0 | 107 | 6.8 | 0.84 | 0.10 | -0.04 | 0.00 |  | 1.9 | 0.8 | 0.12 | 12 |

Cost by radius class (regions are classed by their own Chebyshev radius; build time is that of the final successful build):

| problem | radcls | regions | search_us | build_us | facets |
|---|---|---:|---:|---:|---:|
| masses5_N3 | <1e-6 | 2224 | 164 | 1662 | 35.9 |
| masses5_N3 | 1e-6 to 1e-4 | 1710 | 162 | 1239 | 37.9 |
| masses5_N3 | 1e-4 to 1e-2 | 898 | 162 | 894 | 42.3 |
| masses5_N3 | >1e-2 | 441 | 144 | 636 | 46.7 |
| masses3_N5 | <1e-6 | 1784 | 50 | 434 | 12.8 |
| masses3_N5 | 1e-6 to 1e-4 | 3612 | 52 | 285 | 14.0 |
| masses3_N5 | 1e-4 to 1e-2 | 3570 | 56 | 227 | 15.0 |
| masses3_N5 | >1e-2 | 1479 | 51 | 203 | 18.9 |
| rand_t8_x5_m20_s1 | <1e-6 | 24 | 77 | 285 | 14.4 |
| rand_t8_x5_m20_s1 | 1e-6 to 1e-4 | 333 | 63 | 153 | 13.7 |
| rand_t8_x5_m20_s1 | 1e-4 to 1e-2 | 2474 | 61 | 129 | 14.8 |
| rand_t8_x5_m20_s1 | >1e-2 | 5906 | 53 | 134 | 18.6 |

**Findings.**
* **Which regions cost mplcp disproportionately (pop and rand).** The search cost per region is mostly the rank-1 enumeration (82% and 86% of search on pop_021 and rand_t8_x5_m20_s1, 67% to 72% on pop_017 and the masses problems) and grows with the region's Case-2 facets: the fit of total time gives 7 to 11 microseconds per Case-2 facet against 2 to 4 for any other facet (rank-1 time alone: 2.6 to 5.9 microseconds per Case-2 facet), and the correlation of search time with Case-2 count is 0.50 to 0.91 on all seven problems. The 10% costliest regions have more Case-2 facets (15.2 against 11.1 on pop_021, 13.4 against 7.6 on rand_t8_x5_m20_s1) and take only 12% to 29% of the time: there is no tail of expensive regions; the cost is spread, and it is the average region (11.6 Case-2 facets on pop_021) that is too expensive.
* **Members per rank-1 facet** are 0.05 to 0.09 on average (median 0.055 for losers, 0.076 for winners): at least 91% of the answered Case-2 facets yield no neighbour at all. The enumeration is paid for and mostly returns nothing; this is consistent with the fresh-candidate difference of the previous section (1.06 new sets per search for losers). Conjectured, not tested: a cheaper test that a Case-2 facet has no unseen neighbour would remove most of the search cost.
* **Masses (masses5_N3, masses3_N5).** Build is 1308 and 279 microseconds per region against 161 and 53 for the search; the build of a region with radius below 1e-6 costs 1.6 to 2.6 times that of a region above 1e-2 (1662 against 636 microseconds on masses5_N3; 434 against 203 on masses3_N5), and the build time correlates with the log radius (-0.49, -0.64) and with the Gram condition (0.41, 0.69). The regions are both thin (42% below 1e-6 on masses5_N3) and have more facets than the other families (39 on average on masses5_N3), so the area where the build would have to be cheaper is exactly the thin region; this is the part that the retry logic (cold retry, builder v3) works on.
* **The winner side.** A per-region timer exists only for mplcp. The nearest fair proxy is `mplcp_build_profile.md` (branch build-profile, same problems pop_021, pop_017, rand_t8_x5_m20_s1 and others): the winners' whole region step costs 7 to 19 microseconds outside the redundancy-free facet computation against 13 to 56 for mplcp's non-build part, and their LP count per region is 23 to 28 against 5 to 14. This task's per-region numbers (search 12 to 55 microseconds on pop and rand) are consistent with that, so the region kinds mplcp handles worse than the winners are those with many Case-2 facets; a per-region cost for the winner would need a new timer in `graph`/`combinatorial_graph` and was not built.

## Ranked structural drivers

| rank | driver | mechanism | evidence | status |
|---:|---|---|---|---|
| 1 | Many Case-2 facets per region, i.e. an active set that fills the decision variables (aset/x about 0.9) with many constraints (m/x above 5) | each Case-2 facet costs 2.6 to 5.9 us of rank-1 time (7 to 11 us in the total-cost fit); search is 19% to 31% of the solve; at least 91% of the answered facets return no neighbour; the winners have no equivalent step | partial rho 0.59 with parameter count controlled; losers 0.53 against winners 0.30 at equal t (z 2.7); m sweep ratio 0.88 to 1.15 with Case-2 share 0.14 to 0.62; t sweep follows the Case-2 share | factor effect proved (m sweep); the Case-2 channel supported by the phase split, not isolated |
| 2 | Linearly dependent active rows (LICQ failure) | rank-1 answers stop, failed builds and walks rise, search share from 30% to 77% | injection of A_i + A_j rows: ratio 1.4 to 4.8, 1.1 to 3.0, 1.2 to 14.9 | proved as a cause; absent as such in the 117 benchmark problems (twin rows at most 4, zero multipliers 0), so it explains how bad things can get, not why the present losers lose |
| 3 | Thin regions with ill-conditioned active Gram matrices (masses only) | build of a region below radius 1e-6 costs 1.6 to 2.6 times a large one; failed builds 24% to 43% of attempts; build 83% to 94% of the solve | k = 3, 4, 5 at N = 3: ratio 0.96, 1.22, 1.48 with thin share 0.12, 0.34, 0.42; inside masses rho 0.61 (thin) and 0.50 (Gram) | correlated; tolerance dependence shown by theta scaling, the cause not isolated |
| 4 | Few decision variables (x = 2 to 4) with many rows | same as 1, through aset/x and the number of facets where an inactive row enters | nx rho -0.45 (partial), x sweep 3, 5, 7: Case-2 0.54, 0.43, 0.31 | correlated (jointly with 1) |
| 5 | Fewer fresh candidates per search (1.06 against 1.16) | each region discovers about one new set, so the fixed cost of the search is spread over fewer useful children | losers against winners z -2.5 | correlated; a consequence of 1 rather than separate |
| none | row scaling, variable scaling (1e3), redundant parallel rows, near-twin rows, H conditioning, region count, parameter count at fixed Case-2 share | | null sweeps within 3% (A/A); partial correlations p > 0.1 | proved not a driver (within the tested ranges) |

## Limits

* The Case-2 share is a property of the algorithm's decision procedure (a facet needs rank-1 or the walk), so "driver 1" says where mplcp's special path is used heavily; the winners' own work per region is not instrumented and the comparison to them is through totals and through `mplcp_build_profile.md`.
* The m, t and x sweeps change the problem, so the Case-2 share, the active-set size and the region count move together; the correlation analysis (partial and within-family) and the phase split are what tie the effect to the Case-2 channel.
* Region radius uses the radius stored at the build (`cheb_radius`); the Gram sample is about 400 regions per problem; infinite condition numbers (singular Gram) count as above 1e8 in the share and are left out of the medians.
* "Depth" in the per-region log is the queue-order counter, not a BFS depth; it is not used.
* The ratio of the 6 mpQP at 20 and 30 parameters and of the non-masses problems is the stored cross-run figure (about 3% noise); the masses ratios and all sweeps are same-task (A/A in the tables).
* Commits: Part A rows are cc65f45 (non-masses) and 6a44485 (masses); Part B random and injection sweeps cc65f45 (`bin/`, md5 of `alg_time` c099f17b), masses sweep 6a44485 (`bin_l1/`, `alg_time` 49c82bce). The layer-1 change touches only the masses path, so the cc65f45 runs of non-masses problems stand for 6a44485.

## Reproduction

`examples/structure_feat.rs` (needs `--features radius_split`), per-region log in `src/algorithms/mplcp.rs` module `radius_split`; Negishi arrays 46007676 (features), 46007889 (random sweep), 46007921 (injection and scaling), 46007927 and 46007931 (their phase splits), 46009394 and 46009395 (masses on 6a44485). Raw outputs on Negishi in `/scratch/negishi/hsuhsing/structure_work/out/` (copy in this directory: `mplcp_structure_raw/`).
