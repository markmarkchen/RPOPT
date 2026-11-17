# mplcp saturated-region fast path (task satpath)

Branch `satpath` (from main 8b22949c). **Status: results only on main.** The code (`src/algorithms/mplcp_sat.rs`, the hooks in `mplcp.rs`, `examples/gen_sat.rs`, `examples/sat_cost.rs`) lives on the tag `satpath-ee1e8a65`, not on main; the scripts in `bench/satpath/` need it (`gen_sat` and `sat_cost` are examples of that tree). The note was corrected after a Fable review (`docs/review/reviews/satpath.md`); corrections are marked "review". Switch `mplcp::set_sat_path(bool)` / `MPLCP_SATPATH=1` (2 = with the tableau audit, 3 = also skips the z-column check), default off.
Stage 2 switches `MPLCP_SATSTAGE2` (bit 0 circuit cache, bit 1 data-residual certification with one refinement step), `MPLCP_SATCOND` (cond threshold, default 1e9),
`MPLCP_SATSTRESS` (test factor on the bound). Code: `src/algorithms/mplcp_sat.rs`, hook in `adjacent` / `rank1_inner` of `mplcp.rs`. Scripts and manifests: `bench/satpath/`.
Cluster runs: binaries `sp` (base) and `sp3` (stage 2), node-local build, 1-CPU tasks.

## Result in one paragraph

The path is exact on every gate (sorted region sets identical to the current path on 157 programs + 22 synthetic, 50 walk variants, pop_047 and its 16 scale variants,
and the same under both stage 2 routes), the signs are "certified or zero by rule" (0 sign disagreements with the tableau on 8.2 million facets where both sides exceed nu = 1e-9; 85 facets of 8.2 million
fall back; but 8.13 million entries, about one per facet, rest on the zero rule and not on the certificate, section 2), and it is slower: paired serial timing, median over 32 problems, 1.056 (A/A 1.000). The certified solve alone (`solve_bounded`: 800 instructions at nx 4, 1.7k at nx 8, 5.0k at nx 16, 16.8k at nx 32) is not the whole per-facet cost: the gate counters give about 310 ns per facet and 3.9 us per region, and the factorization is a large part of the path's time (section 3). The "2k to 5k instructions" of the checks it replaces is quoted from another note, not measured here; section 9 measures it on the off path. Recommendation: default off.

## 1. What was built

For a facet with a single vanishing slack row c (the rank-1 case) in a region with |A| = nx (no equality rows), A = (S G_A)^T, S = diagonal of exact powers of two (rows scaled to unit magnitude
scale, exact), is square. At the region's first such facet (lazy) the path forms: LU with partial pivoting, a Hager/Higham 1-norm estimate of cond(A) (at most 5 iterations,
O(nx^2) each), then X = A^-1 by nx solves and B = |X| |L||U| (O(nx^3), needed by the bound). A region is switched off when A is singular (pivot at or below n u max|A|), when the cond estimate
exceeds `MPLCP_SATCOND` (1e9), or when rho = gamma_3n ||B||_inf > 1/8. Per facet: m = A^-1 a_c by two triangular solves, mu_j = s_j m_j, bound_j below, a sign per row.
The facet is taken by the path when every sign is certified; otherwise it goes to the current path unchanged. When taken, `rank1_inner` skips the pivot measure, the
refined dependency, the multiplier bands and the tableau multiplier scan, and reads P- and mu (values for the ratios lambda_j / mu_j of the member tests) from the certified solve only.
The lambda laws, the row scan and the member tests are the current code. The z-column check is kept (see section 4: dropping it loses a region).

## 2. Error bound

LU with partial pivoting and two triangular substitutions give the computed solution m^ of A m = b with (Higham, Accuracy and Stability of Numerical Algorithms, Thm 9.4 with Thm 8.5)

    (A + dA) m^ = b,   |dA| <= gamma_3n |L^| |U^|,   gamma_k = k u / (1 - k u),   u = 2^-53,

where A and b are the stored floats (the power-of-two scaling is exact, so the bound is for the data as stored; this is the same data `refined_dependency` reads). Then m - m^ = -A^-1 dA m^ and

    |m - m^|  <=  |A^-1| gamma_3n |L^||U^| |m^|  =  gamma_3n B |m^|,   B = |A^-1| |L^||U^|.

There is no first-order approximation in this step (the error is expressed through m^, not m). B is formed from the computed inverse X in place of |A^-1|. The code requires rho = gamma_3n ||B||_inf <= 1/8 and multiplies the bound by 2.

**Review (finding 2): the factor 2 is an assumption, not a proof, and the test is on the wrong product.**
(a) The factor is a margin meant to cover |A^-1| <= |X| (1 + 2 rho) and the rounding of the products forming B and B |m^|. For the computed inverse the correct statement is |A^-1| <= |X| (I - G)^-1 with G = gamma_3n |L||U||X|, and the correction is additive: an entry of X computed as 0 gets no cover from a per-entry factor.
(b) rho is taken from |X||L||U|, but the test needs the reverse product |L||U||X|. Under row scaling of A (columns equilibrated, rows not) one does not bound the other.
(c) The rigorous fix, not implemented: bound R = I - XA with a rounding term, require ||R||_inf < 1 (this also proves A nonsingular, which the pivot test `n u max|A|` does not), and use |A^-1| <= |X| + ||R||/(1 - ||R||) |X| e e^T. It costs O(n^3) per region.
The Higham step and the pivot permutation of B were checked and are correct. So the bound here is a componentwise bound with a stated margin, not a rigorous certificate. In the units of mu: bound_j = s_j 2 gamma_3n (B |m^|)_j.

Sign rule: mu_j > bound_j certified positive (row j in P-); mu_j < -bound_j certified not in P-; |mu_j| <= bound_j is not certified. An uncertified entry is still taken as zero when
nu_j = |mu_j| / sqrt(M_cc / M_jj) <= 1e-12 (the REFINED_ZERO rule the current path applies to a recomputed multiplier; counted as `zero_by_rule`, 8.13 million entries, almost all structural zeros of the masses
and pop problems); otherwise the facet falls back.

**Review (finding 1): the zero rule bypasses the certificate** (`mplcp_sat.rs:538`): an uncertified entry is called zero whenever nu <= 1e-12, whatever its bound. With 8.13 million such entries against 8.17 million facets, about one per facet rests on a tolerance and not on the bound, so the accurate summary is "certified or zero by rule". A sound version would require |mu| + bound below the threshold, and fall back otherwise.

The exact dependence by count (|A| = nx independent rows) removes the need for any pivot test.

Stage 2 route (bit 1), from the data: r = a_c - A m^ is formed with products and sums in double-double (fma), |r^ - r| <= u |r| + 2 n u^2 sum |A_ij m_j|, and
|m - m^| <= 2 |X| (|r^| + slack) + u |m^|; if that also fails, one refinement step m += A^-1 r^ (same factorization), new residual and bound.
**Review (finding 3):** the route is sound in structure but uses |X| and so inherits the margin above; and its slack (`mplcp_sat.rs:411`) is short by up to a factor n: the low part accumulates n two-sum errors, each up to u times the partial sum, so the error is O(n^2 u^2 mag), not 2 n u^2 mag. The fix is to track the sum of |err| + |e|.

## 3. Cost model by nx (callgrind, `examples/sat_cost.rs`, random well-conditioned data; Ir = instructions)

| nx | factor once (LU, cond est, X, B) | `solve_bounded` alone, per facet | "skipped checks" of the current path (quoted from other notes, not measured here) |
|---|---|---|---|
| 4 | 15.7k | 0.78k | 2k to 5k |
| 8 | 53.3k | 1.70k | 2k to 5k |
| 16 | 284k | 4.99k | 2k to 5k |
| 32 | 1.45M | 16.8k | 2k to 5k |
| 64 | 8.63M | 61.0k | 2k to 5k |

The 0.78k at nx 4 is `solve_bounded` alone. **Review (finding 6): it is not the per-facet cost of the path, and the attribution that followed it here (the solve is the loss, "the LU is not visible") was wrong.** The gate counters (`t0` at `mplcp_sat.rs:549`) give 2.73 s in the factorization and 5.29 s on the solve side over the gate, which is about 310 ns per facet (3 times the model of the table) plus 3.9 us per region (701,069 factored regions). The factorization is therefore a large share of the path's time on the gate, not invisible (2.73 s of the 8.0 s of the two counters, one third; the review put it at half, the counters are the note's own sections 4 and 7 values and were not re-derived here).

Where the extra cost per facet and per region comes from (read from the code, not each separately measured):
- two `Instant::now` calls per facet and about six lock-prefixed atomics, always on and inside the timed ratios;
- a sqrt and two divides per row in `ujj`, the `pos` Vec, thread-local borrows, `dyn` closures;
- the factorization does about 600 flops at nx 4 but costs 15.7k instructions: about 17 heap allocations, `s_of` recomputed per element (`:228-236`), and the condition estimate (not needed for soundness once rho is tested).
On the synthetic nx 4 problems there are 45 facets over about 32 factored regions, so the factorization is the loss there, not the per-facet solve.

The solve is about 19 n^2 instructions (two substitutions, the B product, the sign loop with sqrt and divide per row); the factorization is O(n^3) per region. The statement that the skipped work is O(n) in the tableau (pivot measure, z-column scan, band tests) stands, but "2k to 5k instructions skipped" is a quotation. Section 9 measures it.

Whole solves (callgrind of one warm solve, total instructions, path on / off):

| problem | nx | off | on | ratio |
|---|---|---|---|---|
| sat_x4_t3_s2_i0 | 4 | 2.72M | 2.94M | 1.080 |
| sat_x8_t4_s3_i0 | 8 | 390M | 412M | 1.057 |
| sat_x16_t3_s2_i0 | 16 | 3.13G | 3.58G | 1.143 |
| sat_x16_t4_s3_i0 | 16 | 13.2G | 14.3G | 1.085 |
| sat_x32_t2_s1_i0 | 32 | 1.54G | 1.55G | 1.007 |
| pop_014 | | 3.56M | 3.70M | 1.040 |
| pop_059 | | 9.86M | 10.15M | 1.029 |
| pop_009 | | 14.06M | 14.40M | 1.024 |
| pop_021 | | 718M | 731M | 1.018 |
| pop_081 | | 747k | 761k | 1.019 |
| masses4_N3 | | 12.66G | 12.65G | 0.999 |
| rand_t6_x5_m20_s0 | | 1.23G | 1.25G | 1.013 |

## 4. Per-region switch statistics

Gate set (157 programs, 141 with the path reached; `by_nx.py`), path on:

| | regions | reached (a facet entered the path) | saturated, factored | off by cond / singular / rho | certified facets | fallback facets |
|---|---|---|---|---|---|---|
| gate programs | 1,237,849 | 1,038,754 | 701,069 (57% of regions) | 0 / 0 / 0 | 8,172,753 | 85 |

Synthetic set (`examples/gen_sat.rs`, m = 4 nx, ntheta 2 to 4, seeds fixed, "ill" = row scales 10^(+-k/2) and nearly parallel row pairs, k 3 to 8):

| nx | regions | saturated | certified facets | fallback | LU + solve time share of the solve (off) |
|---|---|---|---|---|---|
| 4 | 57 / 103 (ill) | 56% / 39% | 45 / 59 | 0 | 5% / 8% |
| 8 | 2071 / 3844 | 27% / 28% | 1217 / 2393 | 0 | 9.5% / 7.9% |
| 16 | 40,677 / 18,077 | 16% / 15% | 13,528 / 5133 | 0 | 11.9% / 9.3% |
| 32 | 68,476 / 45,085 | 3% / 1% | 3870 / 528 | 0 | 3.5% / 1.2% |

The generator's polytope at large nx is dominated by edge and face regions, so the saturated share falls with nx here (the gate programs are 57%). Conditioning never switched a region off
(cond up to about 1e8 in the ill variants, threshold 1e9). The 85 fallbacks sit at cond estimates 1e2 to 1e6, nx up to 8, all entries with |mu| between the bound and the zero rule.
The audit (MPLCP_SATPATH=2) compared the LU multipliers with the tableau's on 8,199,611 facets: sign disagreements 0 (**review, finding 5: counted only when both sides exceed nu = 1e-9**, the tableau's noise level, so "0 on 8.2 million" says nothing about the 1e-12 to 1e-9 band, where the zero rule decides); 2,216,217 facets (27%) have a value difference above
bound + 1e-9 u, which is tableau rounding (1e-10 to 1e-9 on these problems) against an LU error of about 1e-14. The tableau multipliers are the less accurate side.

## 5. Gate

Sorted region sets, path on against off (`gate_cmp.py`, `gate_cmp2.py`; same sets means byte-identical sorted set files):

| run | programs | result |
|---|---|---|
| mode 1 (path on, z check kept), 157 gate programs + 22 synthetic | 179 | 179 identical |
| mode 1, 50 walk-scale variants (masses3_N6 and others) | 50 | 50 identical |
| mode 2 (audit) | 179 + 50 | all identical |
| mode 3 (z-column check skipped), walk variants | 50 | 49 identical; masses3_N6 row 0.4 x1e6 loses [1,3,4,33,38,83], the region the layer-1 review named for exactly this check (a facet whose row c has z entries of 1e-8 to 1e-5 builds with a worse centre). Not re-checked by QP here; the walk finds it. So the check stays. |
| pop_047 + 16 scale variants (`scale_variants`) | 17 | lost and gained counts identical to the current path in every variant (QP-genuine counts too: 0, 1, 70, 89, 2123, 48144 lost; 76 gained of which 50 genuine, the same in both). No difference to QP-check. In obj:1e3 the walk counters fall (cycle 2 to 0, probe_fail 3 to 0): fewer facets reach the walk |

The synthetic sets did not differ, so no QP check of a difference was needed.

## 6. Timing (paired, serial, 1 CPU, 5 alternations per problem, 3 labels per task in shuffled order, A/A = the same binary against itself)

Ratio on / off, median over the 5 alternations; A/A in the last column (per-problem A/A ranges are in `out/time_sp`, 0.88 to 1.06 for the shortest problems). Same binary, switch by environment.

| problem | on/off | A/A |
|---|---|---|
| pop_009 | 1.034 | 1.001 |
| pop_014 | 1.058 | 1.009 |
| pop_021 | 1.028 | 1.004 |
| pop_059 | 1.046 | 0.999 |
| pop_081 | 1.038 | 1.000 |
| masses4_N3 | 1.000 | 0.999 |
| masses4_N4 | 0.996 | 0.998 |
| masses5_N3 | 0.999 | 1.001 |
| pop_047 | 1.004 | 1.002 |
| rand_t6_x5_m20_s0 | 1.013 | 1.000 |
| synthetic nx 4 | 1.08 to 1.14 | 1.00 |
| synthetic nx 8 | 1.04 to 1.12 | 1.00 |
| synthetic nx 16 | 1.06 to 1.18 | 1.00 |
| synthetic nx 32 | 1.00 to 1.03 | 0.99 to 1.01 |
| median over 32 problems | 1.056 (geomean 1.060) | 1.000 |

The overhead is the factorization plus the per-facet solve, against skipped work that is small. At nx 32 the path is neutral to slightly slower only because few regions are saturated there.

## 7. Stage 2

Run on `sp3`; each addition reported against the base path (mode 1) and against off.

**(B) Circuit cache** (K = A + {c}, y by constraint index, keyed per solve by the Zobrist key of K; a hit gives mu' = -y_i / y_c for the entering row and certifies from the stored bounds):
- (review, finding 4: the circuit-cache bound is too small, `mplcp_sat.rs:580-589`: with ybc/|yc| < 0.25 the quotient error factor reaches 1/(1 - 0.25) = 4/3, the code uses 1.2; use 4/3 or require the ratio <= 1/6. The cache numbers below were taken with 1.2; the sets were identical, but the bound itself is short.)
- lookups 8,199,612, hits 5,610,614 (68.4%), hits whose signs were not certified 61, facets falling back 85 to 48;
- saturated regions that needed a factorization: 714,758 to 552,154 (-22.8%): 162,540 regions got through on hits alone, 452,339 formed one after a hit anyway (their other facets miss);
- factorization time 2.73 s to 1.97 s over the gate (-28%), solve-side time up (6.87 s against 5.29 s: the circuit is copied out of the map under a mutex, vectors allocated);
- region sets identical to the base path on 179 + 50 programs: the two sides of a facet deciding from the same certified data changes no set;
- timing on/off (median over 32): base 1.056, with cache 1.043 (A/A 1.000): about 1.3 points better, still a loss (POP losers 1.04 to 1.16, synthetic nx 16 1.02 to 1.09, nx 32 0.96 to 1.02, which is the noise of those 0.2 s solves).
- hit rate by nx on the synthetic set follows the saturated shares above (the share of regions needing a factorization at nx 16 falls from 16% to 5%, at nx 32 from 3% to 1%).

**Certify from data and one refinement step** (bit 1; residual in double-double, |X| (|r| + slack)):
- sets identical on 179 + 50 programs;
- the 85 facets on which the Higham bound failed were all rescued by one refinement step (the residual bound alone rescued none of them: those entries are near the zero rule, 1e-9 scale). Failure counts by n band (<=4, <=8, <=16, >16) x cond band (<1e2, <1e4, <1e6, >=1e6): n<=4: 0, 10, 3, 0; n<=8: 0, 40, 32, 0; the rest 0;
- with a test factor of 1e10 on the Higham bound (33 problems, sets identical to the current path): 6892 facets rescued by the residual bound alone, 13 by refinement, 0 still falling back. Failing and rescued counts by n band x cond band: n<=4: 4, 10, 3, 0; n<=8: 135, 75, 33, 0; n<=16: 533, 1780, 291, 0; n>16: 68, 3813, 160, 0. Factor 1e6: 13 refinements, 0 other rescues;
- the residual bound is cheap enough (n^2, double-double) but it only matters on the 85 fallback facets of 8.2 million.

**(A') Anchors with Woodbury correction: not implemented, by a measurement that was read wrongly.** The factorization (LU, estimate, X, B) was measured as a share of the *solve* time: 5.5% at nx 16 (112 ms of 2040 ms on the synthetic set), 1.7% at nx 32, 0.6% over the whole gate (2.5 s of 411 s). That share is small because few regions are saturated and the solves are long; it is not its share of the *path's* time, which is the relevant one for the decision: on the gate the counters give 2.73 s for the factorization against 5.29 s on the solve side (section 3). Anchors would save part of the former and do nothing for the latter (their per-facet cost is O(nx^2 + r nx)), so they cannot turn the +4% to +18% into a win by themselves, but the earlier sentence that "the LU is not visible in the profile at nx up to 32" is false for the path itself (review, finding 6).
**(C) determinant signs:** not done (overlaps (B), and the per-facet solve it would replace is the cost).

## 8. Recommendation

- Default off. Keep the switch and the module as a certified cross-check of the multiplier signs of saturated facets (0 sign disagreements with the tableau on 8.2 million facets where both sides exceed 1e-9; signs "certified or zero by rule"; a componentwise bound with the margin and the wrong-product test stated in section 2, so a cross-check and not a certificate).
- Threshold if it is ever enabled: cond estimate 1e9 (never reached here), rho <= 1/8; per-region rule: on when |A| = nx and the estimate is below the threshold, per-facet fallback when a sign is not certified or not at the zero rule.
- Keep the z-column check (mode 3 loses a region); the stage-2 circuit cache is the only addition that reduced work (-23% factorizations), and it is not enough.
- Do not add the minor table for nx <= 3: the ceiling of the skipped work is 2.9% (pop_014), 2.5% (pop_009) and 1.1% (pop_021), below the 5% bar (section 9); the earlier nx 4 argument (780 instructions per solve) stands as well.

**Review (finding 7): the hook changes behaviour.** In `rank1_case2` (`mplcp.rs:2173`) `qr_first` now includes `sat.is_some()`, so a certified facet that fails with reason 3 or 5 loses the layer retry. The gate does not expose it (no such failure occurred), and the path is untested. Together with seven hook sites in `rank1_inner`, changed signatures of `rank1_case2` and `rank1_inner`, a Mutex field in `Plcp` in three constructors, and always-on atomics and timers, this is why the code stays on the tag and not on main.

Not done: a QP check of the single mode 3 loss, the nx <= 3 minor tables with orient2d/orient3d filters, anchors (A') and determinant signs (C).

## 9. Ceiling of a lean nx <= 3 minors table (review request)

Question: would a table of minors for nx <= 3 (Cramer with filtered orient2d, no factorization, no allocation, no counters, about 100 instructions per facet with exact zeros) pay? The most it can save is the work the satpath skips on a zero-pivot facet: the pivot measure, the refined dependency, the band tests and the multiplier scan. The row scan, the z-column check, the member tests and the lambda laws stay. The review's rule: build the table only if the ceiling is 5% or more on pop_014 or pop_009.

**Method.** One callgrind run per problem (job 46125558, array 0 to 2, 1 CPU, 1900M, 8 to 31 s per task, `bench/satpath/cg_lines.sbatch`) of the off path: `~/rpopt/degprof/bin/alg_time mplcp 4` (sources of 93f25bfb, release with line tables, no satpath code; its `mplcp.rs` differs from main 015fb007 only by 3 lines elsewhere, so the line numbers are main's), 5 solves per run. `bench/satpath/ceiling.py` reads the callgrind file and, for `rank1_inner`, sums the line-level self cost plus the inclusive cost of every call at a line (`calls=` records) over four source regions: A (the tableau pivot test, the gap decision with `refined_dependency`), B (the `mu_ref` block), C (the multiplier scan and band tests), D (the `zeroed_pos` safeguard). It adds the inclusive cost of `pivot_measure` called from `adjacent` and from the `pmeas_of` closure of `rank1_inner`. The denominator is the inclusive cost of `solve_with_dedupe` (the file also holds the JSON load). Raw outputs: `results/mplcp_satpath_ceiling/<problem>.txt`.

| problem | solve Ir (5 solves) | regions A+B+C+D | pivot_measure from adjacent | pivot_measure from rank1_inner | ceiling | share of class 3a (degeneracy profile, 16.4% / 16.0% / 11.1% of instructions) |
|---|---|---|---|---|---|---|
| pop_014 | 17.5M | 1.67% | 0.57% | 0.61% | **2.86%** | about 17% |
| pop_009 | 69.1M | 1.16% | 0.47% | 0.89% | **2.52%** | about 16% |
| pop_021 | 3.57G | 0.52% | 0.24% | 0.38% | **1.13%** | about 10% |

**How exact it is.** It is an upper bound on the saving, for three reasons: (1) `pivot_measure` and the dependency are also called for nonzero pivots (toggles), which the satpath never skips, and the callgrind file does not separate them; (2) it counts every rank-1 call, not only those in saturated regions; (3) the table would not be free (about 100 instructions per facet plus the hooks), which would take roughly 0.1 to 0.2 pp off, using pop_014's 120 zero-pivot facets and 3.6M instructions per solve as the scale. The attribution to regions is by source line: inlined code (other files, or other functions of `mplcp.rs` such as the `pivot_measure` wrapper) is charged to the last `rank1_inner` line seen in the callgrind stream, so a region boundary can move a few tenths of a percentage point between regions, which does not change the total of the four regions plus `pivot_measure`. The totals agree with the profile: class 3a (scan, dependency, sign set) is 16.4% of pop_014's instructions in the degeneracy profile, and the skipped part is about a sixth of it.

**Result.** 2.9% on pop_014, 2.5% on pop_009, 1.1% on pop_021, all below the 5% bar; with the time per instruction of these classes (0.3 TSC per instruction, as in the degeneracy profile) the time ceiling is of the same size. A lean table cannot move pop_014 from 1.22 to below about 1.19, and no loser crosses 1.07. **Do not build it.** The review's estimate (2 to 5%, not measured) is confirmed at its lower end. The remaining zero-pivot cost on these problems sits in the parts that stay (row scan, z-column check 0.9% to 1.7%, member tests and laws 5.8% to 22.7% of the solve).
