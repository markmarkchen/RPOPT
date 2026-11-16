# mplcp tableau numerics: findings and a permanent fix (proposal)

Status: design proposal, not implemented (2026-11-16). Based on the reason-3 and reason-5 measurements, a survey of open-source
solvers (source and documentation read online) and the literature. Items marked "unverified" were not checked in source.

## 1. The problem, as measured

- On masses4_N5 the single-row facets that rank-1 declines take 83% of the neighbour search (41.0 s of 49.5 s; masses5_N4 64%). All of
  them are plain rank-1 facets by the rows: `refined_dependency` gives rho <= 1e-19 on 100%.
- **Reason 5** (6,397 facets, 27.7 s): the tableau symmetry test fails. Tableau multipliers are off by 1e-8 to 1e-5 relative (mode
  1e-7); the active sets have condition 1e5 to 1e8. 95% to 99% of the refusals are on a freshly factored tableau, so refactoring does
  not help (`bench/results/mplcp_reason5.md`, branch `big-cost`).
- **Reason 3** (723 facets, 13.3 s): a structural zero pivot reads as a scale-free measure of 1e-6 to 1e-4 (`bench/results/mplcp_r3.md`,
  branch `mplcp-r3-fix`).
- **Cause:** the tableau is the Gram form M = A Q^-1 A^T pivoted on M_AA. The Gram form squares the conditioning of the active rows,
  and the pivot M_cc - m_c^T M_AA^-1 m_c of a row in their span is a difference of two numbers of size M_cc, so only rounding is left.
- **The data route works:** rho from the original rows separates structural zeros (1e-21 and below) from small real pivots (1e-18 to
  1e-12); the KKT law of the active set (rows scaled, one LU, three refinement steps) was accepted on 100% of the reason-5 calls at
  about 6 us, against 4.4 ms per walk.
- **The patches keep coming:** scale-free pivot test, multiplier rule, gap-band refinement, rho decision, RHO_WIDE (pending), reason-5
  data route (pending). The reason-3 review then found one more unguarded test (F3: `adjacent`, `nonzero_rel` toggles a structural
  zero with positive noise without asking rho, a possible silent miss on main).

## 2. How other solvers handle it

| project | representation | zero and sign tests | repair |
|---|---|---|---|
| qpOASES | TQ factorization of the active constraints plus Cholesky, Givens updates | separate linear-independence test (`epsLITests`) | refactor every k iterations, drift correction, regularized retry |
| DAQP | LDL^T of the working-set Gram matrix, updated per change | smallest pivot `min_D` as a health signal | rebuild when `min_D < refactor_tol`; one refinement step; drop constraints implied by rounding; noise floor against cycling |
| HiGHS | LU with updates | cost perturbation | refactor when the measured solve error exceeds a tolerance; back up to the last full-rank basis |
| SoPlex | LU with fill and update thresholds | enter and leave tolerances, bound shifting | iterative refinement with rational residuals; exact mode; precision boosting |
| Siconos `lcp_lexicolemke` | dense explicit tableau, never refactored | tolerances max\|M\| x eps; lexicographic ties by cross-multiplication with two tolerances | none |
| lrslib | exact integers (64-bit, 128-bit, GMP, restart on overflow) | exact | none needed |
| PPOPT | each active set rebuilt from scratch, no tableau | rank test on the active rows (`is_full_rank`), unit-norm rows | none |

No project read keeps a chain of explicitly pivoted Gram tableaux. MPT3's LCP solver (Jones) could not be read (unverified; from
memory, LU updates with a refactor every 50 pivots and row normalization). Recurring techniques, most common first: refactor on a
health trigger; scale rows before sign tests; decide independence by a rank test on the rows; one bounded refinement step; turn a
flagged singular state into a recovery action; perturbation or a lexicographic rule; exact arithmetic last.

## 3. What the literature says

- A principal pivot is a Gauss-Jordan step; such elimination can be unstable even with pivoting, and errors build up over chained
  pivots (Peters and Wilkinson 1975; Higham 2002).
- Forming A Q^-1 A^T squares the condition number; Goldfarb and Idnani (1983) keep a factorization of the active constraints updated
  when a row enters or leaves (update methods: Gill, Golub, Murray and Saunders 1974).
- Simplex codes need tolerances built into their tests to be stable (Ogryczak 1988); Harris's two-pass ratio test; bound shifting and
  perturbation (Koberstein and Suhl 2007; Bixby 2002).
- Sign tests: evaluate in double, accept when an error bound decides, otherwise raise the precision (Shewchuk 1997). Iterative
  refinement certifies a basis but does not repair a wrong one (Gleixner, Steffy and Wolter 2016); QSopt_ex raises the precision
  step by step (Applegate et al. 2007).
- No paper found on zero-pivot numerics in mpLCP or explicit MPC solvers.

## 4. Proposal: three layers

**Layer 1, a decision layer from the data (first milestone).** Every combinatorial decision of the search goes through a few functions:
pivot zero or not, multiplier sign, tableau entry trusted or not. Each takes the tableau value and the error of that tableau. A value
that clears the error with margin is final; otherwise the value is recomputed from the original rows (`refined_dependency`, the KKT
law; double-double residuals as a further tier only if refinement cannot decide). The fixed bands (1e-9, 1e-6, the 1e-3 window) become
bands scaled by each tableau's error. Scope: Case 1 including F3, rank-1 (reasons 3 and 5, gap band), the walk's zero and sign tests.
Counters: decisions by path (tableau, data, higher tier) and their time.

**Layer 2, one error estimate per tableau.** Computed once when the tableau is made, for example from the symmetry residual that the
reason-5 test already evaluates. Refactoring is not the remedy (95% to 99% of reason-5 refusals are on fresh tableaux).

What layer 2 claims, as built (mplcp-layer1, audit of 2026-11-16): the asymmetry estimate does **not** bound the error of a pivot or of a multiplier. In the audit
the tableau noise of a structural-zero pivot reached 1e6 to 1e7 times the estimate, and the tableau-minus-rows multiplier error per unit of the estimate spans 1e-3 to 1e10.
Its two roles are the law-trust test (above a local estimate of 1e-10 the facet law comes from the KKT system) and the blocked test of Case 1. Pivot verdicts are
protected by the floor on the scale-free measure (a tableau answers "nonzero" only above 1e-3), not by the estimate. Layer 1 as merged is a fallback for the refusals of the fixed
bands (rank-1 reasons 3 and 5), not a replacement of them.

**Layer 3, factor the active rows (only if layer 1's counters ask for it).** QR of the active rows updated by Givens rotations, as in
Goldfarb-Idnani and qpOASES; tableau columns computed on demand. Removes the squared conditioning at the source; may also save memory
(an n x |A| factor instead of an m x m tableau, against the 512 MiB tableau budget). Time cost unknown: each column read becomes a
solve. Trigger: the data path is taken often enough to cost measurable time after layer 1.

**What it buys.** Decisions correct whatever the conditioning, with no new refusal reason per case; the reason-3 and reason-5 walks go
(28% of the solve on masses4_N5, 14.5% on masses5_N4, per-reason table of `mplcp_reason5.md`); fewer floating-point departures from
the Lean statements.

**What stays (problem-level, not numerics).** What counts as zero in data that was itself rounded (the gap between 1e-21 and 1e-18 is
what the cut-off relies on); regions thinner than 1e-8 dropped by the builder; LP failures (audit finding 15), which need their own fix.

## 5. Order

v3 builder (merged) -> reason-3 fix rebased (change 1 only) -> LP fix (finding 15) -> reason-5 data route with the refined law ->
layer 1 as one milestone that absorbs both data routes and F3 -> measure -> layer 3 only if the counters justify it.

## References

- Applegate, Cook, Dash, Espinoza (2007), Exact solutions to linear programming problems. https://doi.org/10.1016/j.orl.2006.12.010
- Arnström, Bemporad, Axehill (2022), A dual active-set solver for embedded quadratic programming using recursive LDL^T updates (DAQP). https://doi.org/10.1109/TAC.2022.3176430
- Bixby (2002), Solving real-world linear programs: a decade and more of progress. https://doi.org/10.1287/opre.50.1.3.17780
- Gill, Golub, Murray, Saunders (1974), Methods for modifying matrix factorizations. https://doi.org/10.2307/2005923
- Gleixner, Steffy, Wolter (2016), Iterative refinement for linear programming. https://doi.org/10.1287/ijoc.2016.0692
- Goldfarb, Idnani (1983), A numerically stable dual method for solving strictly convex quadratic programs. https://doi.org/10.1007/BF02591962
- Harris (1973), Pivot selection methods of the Devex LP code. https://doi.org/10.1007/BF01580108
- Higham (2002), Accuracy and Stability of Numerical Algorithms. https://doi.org/10.1137/1.9780898718027
- Koberstein, Suhl (2007), Progress in the dual simplex method for large scale LP problems: practical dual phase 1 algorithms. https://doi.org/10.1007/s10589-007-9022-3
- Ogryczak (1988), The simplex method is not always well behaved. https://doi.org/10.1016/0024-3795(88)90197-8
- Peters, Wilkinson (1975), On the stability of Gauss-Jordan elimination with pivoting. https://doi.org/10.1145/360569.360653
- Shewchuk (1997), Adaptive precision floating-point arithmetic and fast robust geometric predicates. https://doi.org/10.1007/PL00009321

Solver sources: qpOASES `src/QProblem.cpp`, DAQP `src/daqp.c`, HiGHS `highs/simplex/HEkk.cpp`, SoPlex `src/soplex/spxsolver.h`,
Siconos `numerics/src/LCP/lcp_lexicolemke.c`, lrslib user guide, PPOPT `src/ppopt/mplp_program.py`.
