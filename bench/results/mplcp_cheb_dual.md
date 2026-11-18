# Dual certificate for the warm Chebyshev LP (branch `cheb-dual`, from main 920bb503)

Question: after a warm Chebyshev LP ends at an optimum with radius at or below the threshold (1e-8 times the radius unit), can a verified dual certificate replace the cold re-solve? Switch `MPLCP_CHEBDUAL` (read once): 0 off (byte-identical to main), 1 skip on a verified certificate (default), 2 audit (certify, still run the cold LP, count disagreements). Knob `MPLCP_CHEBDUAL_FRAC` (default 0.1): the certificate must prove `r* <= frac * thin`.

**Result: sound and set-identical at fraction 0.1, but no measurable speedup.** Instructions fall 0.9% on masses4_N4 and 0.9% on masses5_N3; wall time ratios are 1.00 within noise (a sign test over 10 problems leans slightly slower, p = 0.039, probably code layout). The 3.5% ceiling of `mplcp_build_attempts.md` is not reached, because at the fraction that keeps the region sets identical only 10% (masses4_N4) and 7% (masses5_N3) of the warm optima are certified. Not recommended as default-on; the code is left default 1 as the brief asked, one line (`unwrap_or(1)` in `cheb_dual_mode`) turns it off.

## Certificate

`cheb_dual_upper` in `src/algorithms/mplcp_build.rs` (doc comment holds the full chain). For the LP `min -r`, rows `e_i theta + n_i r <= f_i`, `r >= 0`, take the engine's multipliers `y` (the existing `lp_point_dual_from` path, `Want::Full`; no change under `solver/`, so graph, combinatorial and mplp_lex are untouched by construction). Clamp negative entries to 0, set `rho = sum y_i e_i`, `D = sum y_i n_i`, `G = sum y_i f_i`. For a feasible `(theta, r)` with theta in the parameter box: `D r <= G - rho.theta <= G + S`, `S = sum_k max(-rho_k lo_k, -rho_k hi_k)`, so `r* <= max(G + S, 0) / D`. Exactness of `rho = 0` is not needed. Rounding: a factor `g = 2 gamma_{m+nt+8}` times the absolute sums on every sum, `D (1 - g)` in the denominator, a final `1 + g`; box padded as in `pair_bound`. Non-finite data, missing box, or a non-positive denominator mean uncertified and the cold LP runs. Under a tableau law the refusal class depends on the cold radius (flat below 1e-12, Empty below 1e-9, else Thin class 5), so a lower bound from the warm centre (`cheb_primal_lower`) must put both bounds in one class with a 20 to 25% margin (`cheb_class`); otherwise uncertified ("ambiguous"). Unit tests (`cheb_dual_tests`: one verifying case on a thin strip with the engine's own multipliers, one refusing case set: loose rho, no box, NaN, zero or negative y, short y, infinite box, radius above the cut, ambiguous class) pass on Negishi, with the 23 mplcp lib tests and the integration tests mplcp_facet_pair, mplcp_undecided, mplcp_certificate, mplcp_rows, mplcp_tableau_law, lp_status (job cd_test 46176203).

## Gate (Negishi, release binaries, `bench/cheb_dual/`)

Programs: the 161 distinct problems of the facet-pair list plus masses4_N5 and masses5_N4 listed twice (163 lines; 161 distinct, 2 duplicate runs raced and were not used), the 50 walk variants, the 4 problems with 20 or 30 parameters.

| run | 161 programs | 50 walk variants | 20/30-param (4) |
|---|---|---|---|
| switch 0 vs main (0.85-build) | identical | identical | identical |
| switch 1, fraction 0.85 | identical | **2 differ** (masses4_N3 and masses5_N3, `theta:1e3`, 2 regions lost each) | identical |
| switch 1, fraction 0.3 | not run | identical | not run |
| **switch 1, fraction 0.1 (final)** | **identical** | **identical** | **identical** |
| **switch 2, fraction 0.1 (final)** | **identical** | **identical** | **identical** |

Identical means region_hash line and sorted active sets. At fraction 0.85 the cold LP reports radii of 1.3e-8 to 1.4e-7 where the certificate proves at most 8.5e-9 (the LP's own noise at `theta:1e3`, the same effect as in `mplcp_facet_pair.md`); at 0.1 and 0.3 the sets agree.

## Counts at the final setting (fraction 0.1)

Programs and 20/30 set, switch 1: warm optima at or below thin 49,158, certified and skipped 5,083 (Empty 5,008, flat 75, Thin5 0 here); refused: bound above the cut 42,003, class ambiguous 1,896, denominator 176, no dual 0, non-finite 0, no box 0; warm LP gave no optimum (cold runs as before) 30,126. Walk variants: 35,292 reached, 4,944 skipped, refused above 28,888, ambiguous 1,229, denominator 231. masses4_N4: 4,167 reached, 421 skipped (417 Empty, 4 flat); masses5_N3: 1,388 reached, 103 skipped. The warm-LP-failed share (30,126 of 79,000) is the other half of the cold-LP cost and is not addressed by a dual.

**Audit (switch 2), disagreements are not zero.** Programs and 20/30 set: 5,103 certified, 4,963 agree with the cold LP, 140 disagree: 72 cold LP undecided (the skip returns a final refusal where the cold LP would have given up), 68 other class (tableau law: cold radius reads 0 or 2e-10 where the bounds say 5e-10, i.e. LP noise at the class cuts), 0 cold radius above thin. Walk variants: 4,962 certified, 4,900 agree, 62 disagree (13 cold radius above thin, 27 undecided, 22 other class). So the skip does not give exactly the cold LP's verdict on about 2% of certified calls, always where the cold LP itself is noisy; none changed a region set at 0.1.

At fraction 0.85: certified 15,848 (programs) and 15,510 (walk), 26 cold-above-thin disagreements, the cause of the lost regions.

## Timing (1 CPU tasks, shuffled on one node, A/A = main against main, 9 alternations)

Per-problem ratio branch/main = median over alternations of the in-task ratio of mean solve times. Long problems (above 5 s: masses4_N4 11 s, masses5_N3 5.3 s, pop_032 43 s, rand_t10_x6_m24_s0 16 s): one task per (problem, alternation, pair), 2 solves each; masses4_N3 (1.2 s) one task with 3 labels once each; sub-second problems 10 repeats per label. Exact two-sided Wilcoxon on log ratios.

| problem | branch/main | min | max | Wilcoxon p | A/A median | A/A p | gs8 ratio | with effect |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| masses4_N4 | 1.0040 | 0.926 | 1.981 | 0.91 | 0.992 | 0.25 | 0.742 | 0.745 |
| masses4_N3 | 0.9898 | 0.773 | 1.022 | 0.30 | 0.998 | 0.55 | 0.839 | 0.830 |
| masses5_N3 | 1.0008 | 0.945 | 1.028 | 1.00 | 1.013 | 0.36 | 0.895 | 0.896 |
| masses5_N2 | 1.0000 | 0.903 | 1.046 | 0.64 | 0.999 | 0.65 | 0.752 | 0.752 |
| masses3_N3 | 1.0025 | 0.909 | 1.015 | 0.91 | 0.991 | 0.20 | 0.748 | 0.750 |
| masses4_N2 | 1.0237 | 0.907 | 1.070 | 0.30 | 1.002 | 0.91 | 0.804 | 0.823 |
| control pop_017 | 1.0126 | 0.995 | 1.081 | 0.012 | 1.000 | 0.74 | 0.854 | 0.865 |
| control pop_021 | 1.0079 | 0.953 | 1.131 | 0.098 | 1.001 | 0.38 | 1.016 | 1.024 |
| control pop_032 | 1.0122 | 0.918 | 1.397 | 0.16 | 1.001 | 0.91 | 0.741 | 0.750 |
| control rand_t10_x6_m24_s0 | 1.0212 | 0.932 | 1.503 | 0.055 | 0.995 | 0.50 | 0.771 | 0.787 |

Sign test over the 10 problems: branch faster on 1, slower on 8, p = 0.039. The "with effect" column is the gs8 ratio times the measured median (winner held fixed): no gain, and on the controls (where no cold LP is skipped) the same small loss, so the loss is not the certificate but the different binary (layout, and the multipliers read at the end of every warm LP). A/A medians 0.99 to 1.01; single large maxima come from loaded nodes (`time_out/*.time` list node and load).

## Instructions (`hw_profile`, 3 tasks each, user mode)

| problem | main | branch | change |
|---|--:|--:|--:|
| masses4_N4 | 99.923e9 (all 3 tasks) | 99.009e9 to 99.021e9 | -0.91% |
| masses5_N3 | 46.886e9 (all 3) | 46.483e9 (all 3) | -0.86% |

## Left open

- Zero audit disagreements was not reached (2% of certified calls, all at the cold LP's noise: undecided and class cuts). A stricter class margin would trade more skips for fewer disagreements; the skip gain is already below 1%.
- A bound that proves `r* <= thin` for the 40,000 warm optima it refuses ("above": multipliers of the warm LP are not tight enough or the optimum is genuinely above 0.1 thin) would need a second LP; not tried.
- The brief's 163 programs: 161 distinct problems are in the lists.
- The release binary tested for timing and the gates was built from commit 2606e32a; later commits change only this note and `analyze.py`.

Files: `bench/cheb_dual/` (gate_task, ws_task, time_task, hw_task, test sbatch scripts, gate_diff.py, analyze.py), raw timing and hw records in `bench/results/mplcp_cheb_dual_raw/`. Negishi: `~/rpopt/chebdual`, outputs `/scratch/negishi/hsuhsing/chebdual`.

## Decision (coordinator, 2026-11-18)

Not merged. The code stays on tag `cheb-dual-25a8ce16`; only this note, its raw data and the scripts are on main. Reasons:

- No significant gain. Instructions fall 0.9% on masses4_N4 and masses5_N3, but no masses problem is significantly faster (Wilcoxon p at least 0.30), and over the 10 problems the branch is slower on 8 (sign test p = 0.039). The ratios do not move (masses4_N4 0.742 to 0.745, masses5_N3 0.895 to 0.896).
- The audit did not reach zero disagreements. Most disagreements sit at the cold LP's own noise (cold LP undecided, or a different tableau-law class), but 13 walk variants at fraction 0.1 have a cold radius above the threshold where the certificate proved the radius below 0.1 of it. Either the cold LP's point is only feasible within the engine's primal tolerance on the scaled variants, or the certificate's allowance misses a term. This is open and would need a Lean round or an exact-arithmetic check before any reuse of `cheb_dual_upper`.
- The larger part of the cold-LP cost is warm LPs that end without an optimum (30,126 of about 79,000), which a dual bound cannot address.
