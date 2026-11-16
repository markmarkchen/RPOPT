# box-cut: leave out the chain objectives the row screening does not need

Branch `box-cut` (base `c71865f`; code `854b7b7`). Results: `bench/results/mplcp_box_cut.md`. MAP rows touched: 7, 4 (switch `CUT`), 3c (`boxlp::plan`). Off by default.

## 1. Purpose and result

The box chain of the LP-path builder (nt >= 6) solves 2n bounding-box objectives per region; on the six pop and rand losers it is 30% to 56% of the solve
(`mplcp_build_profile.md`). The measurement asked how many of them matter. Answer (Part 1, 14 problems): a minimal set of 55% to 78% of the objectives
produces every row rejection, 66% to 82% once rows that are kept only because they are tight at a box point also keep a point. An oracle could leave out 18% to
34% of the objectives on the six losers (7% to 19% of the solve) and 52% and 69% at 12 and 16 parameters. A child's box equals its parent's within 1e-9 on 16% to
46% of its sides on the six; the parent's vertex is feasible and optimal in the child on 9% to 23% of the sides.

Cut implemented: `boxlp::plan` chooses the objectives from the parent's box points; the rest keep the outer bound. Measured (Negishi, serial, paired against `c71865f`, 10
tasks per problem, A/A 1.001): median 0.975 over 14 problems; the six losers 0.97 to 1.01 (median 0.98: `pop_053` 1.013, `rand_t6` 0.992, `pop_021` 0.980,
`rand_t8_x5_m20_s1` 0.978, `pop_017` 0.972, `rand_t10_x6` 0.968); `rand_t10_x5_m15_s0` 0.924, `rand_t12_x5_m20_s0` 0.900, `rand_t16_x5_m15_s0` 0.890; `pop_005` 1.034 (slower),
`masses3_N4` 1.012. The 10% to 19% estimated in the brief is not reached: the oracle bound needs the points that the objectives compute.

## 2. Diff map

| file | item | what |
|---|---|---|
| `boxlp.rs` | `plan`, `box_chain_cut`, `set_box_cut`, `Stats::skipped` | the cut; `box_chain_in` is `box_chain_cut` with no parent; `shared_start` skips NaN points |
| `algorithms/mplcp_build.rs` | `lp_path` | calls `box_chain_cut` with the parent's points and whether the child has an entry facet; `boxflat` writes NaN for a left-out objective; the tight-at-point test skips empty points |
| `boxdiag.rs`, `bprof.rs` hooks, `examples/build_profile.rs` | measurement | feature `radius_split` only |
| `examples/{region_hash,alg_time,build_profile,box_cut_rows_diff}.rs` | `RPOPT_BOXCUT` | switch for the examples; `box_cut_rows_diff` compares rows of a cut and an uncut solve |
| `tests/box_cut.rs` | | sorted active sets identical for modes 1, 2, 3 on `rand_t6_x5_m20_s0`, `rand_t8_x5_m20_s0` |

## 3. The cut and why it is sound

Notation: the region is {x : E x <= f}; (lo, hi) the propagated parameter box (the outer box, contains the region); a live row p is rejected when
box_max(e_p; lo', hi') < f_p - 1e-7 (1 + |f_p|) for the chain box (lo', hi').

1. **Plan (`plan`).** A row needs a total tightening d_p = box_max(e_p; outer box) - (f_p - tol) from the objectives that appear in it (max of x_q if e_pq > 0, min if
   e_pq < 0), each worth |e_pq| times the tightening of its outer bound. The tightening of an objective is estimated: mode 3 takes the parent's bound for the same objective,
   clamped between the best value at a known feasible point (the Chebyshev centre, the shared start vertex) and the outer bound; without a parent, the certified potential (outer bound less the
   best known value) is used. A row whose estimated total reaches d_p is a target; the objectives are the ones a target cannot do without, then a greedy cover of the rest. All
   others are left out. **Soundness:** the estimates only choose which LPs run. A left-out objective contributes its outer bound to (lo', hi'), which contains the region, so
   `reject_by` rejects only rows that the region cannot reach, whatever the estimate was. A wrong estimate costs a row that goes to the later stages, not a wrong flag.
2. **Left-out points.** The chain returns an empty point for a left-out objective; `lp_path` skips it in the tight-at-a-box-point test (which keeps a row tight to 1e-9 at a
   certified point of the region; an empty point could otherwise read as the origin and keep a row with f near 0). `boxflat` carries NaN for it, so the child's `shared_start` ignores it
   (a NaN comparison is false, so without the explicit test a NaN point would be taken as the start vertex) and the child's plan reads no estimate from it.
3. **Solved objectives** are unchanged: the verified rank-one simplex, the certified gap g, the fallback to the engine (`mplcp_box_chain_certify.md`). The chain simply continues
   from the previous optimum after a left-out objective; no state is shared with the plan.
4. **Rows that may differ.** A row tight at a left-out objective's point was kept by the tight-at-point shortcut (tolerance 1e-9, so also a row that only touches the region at that
   vertex); now it reaches the projected-centre test and `lp_row_binds`, which are exact and call a touching row redundant. So the cut run can drop grazing rows and, rarely,
   keep one the uncut run dropped (the exact stages deciding a tie differently). Measured with `box_cut_rows_diff` on 7 problems: 0 to 3 rows dropped per solve and 0 to 1 added; no dropped row cuts the cut run's region
   by more than 1e-9 (column `dropped_rows_cutting_the_chain_region_by_over_1e-9`: 0 on all 7).
5. **Modes** (`set_box_cut`): 1 certified potentials only, 2 parent's box when the child has an entry facet, 3 parent's box for any child with a parent box. Children without a
   parent box (the start region, the parallel solver, which passes none) solve every objective in all modes; so do nt < 6 and a solve whose guard switched the chain off.

## 4. Gate (Negishi, 1 CPU per task, serial)

| gate | result |
|---|---|
| region sets, 157 problems (`region_hash mplcp`, sorted active sets), `c71865f` against mode 3 | **identical on 157 of 157** (also on 155 of 155 for mode 1) |
| rows (`RPOPT_HASH_SCALE=1e6` hash of the rows) | identical on 144 of 157. The other 13 differ by 1 to 22 rows of 55,768 to 3.3 million (item 4); `pop_032` has equal counts and a different hash (rows moved by rounding) |
| test suite `ci_build.sh boxcut1 full` | 159 passed, 0 failed, 3 ignored (162 tests, slow tier included, tag boxcut1, tree 854b7b7; the lp_census feature build check passed) |
| paired timing, 14 problems x 10 tasks | median 0.975, geometric mean 0.970, A/A 1.001 (140 tasks); table in the results file |

## 5. Candidates examined and what was done

| candidate (from the brief) | outcome |
|---|---|
| skip objectives whose bound no screened row needs | done as the plan; mode 1 (certified potentials only) is slower than the uncut run on 13 of 14 problems (1.00 to 1.06): the potentials are too loose to leave out much, and the plan costs O(m n) per region |
| reuse the parent's bounds | as a **bound**: not done. The child's bound is looser than the parent's on 16% to 26% of the sides, so a parent bound is not valid for the child, and a verified certificate for the child needs the child's own optimum. As an **estimate** for the plan: done (mode 3) |
| stop early once every row is decided | not done: rows left for the LP stage never become "decided", and the prefix of the chain that reaches the final rejected set is 84% to 98% of the chain on the six (`pre_rej`), so stopping saves 2% to 16% before the points are counted. Subsumed by the plan, which can leave out any objective |
| cheaper warm start | not done: the parent's vertex is feasible and optimal in the child on 9% to 23% of the sides, and forming the basis at it (`init_state`: LU and R = A W) costs about as much as the 3 to 5 pivots an objective takes (2.8 to 4.9 steps per objective on the six) |
| cost-benefit plan (an objective is solved while it advances q/2 rows' worth), modes 103 to 403 | measured and removed: 0.976 to 1.00 median against 0.973 for mode 3, and `pop_005` 1.09 to 1.11 |
| inflating the estimate by 1.5 (mode 13) | measured and removed: no difference from mode 3 (0.984 against 0.974) |

## 6. Default and risks

Off. At 6 to 8 parameters the gain is 0% to 3% and `pop_005` (7 parameters) and `masses3_N4` lose 1% to 3% (more LP rows per region, 20 and 27 already); at 10 to 16 parameters
all five problems measured gain (0.6% on `masses5_N3`, 3% to 11% on the others). A rule such as "mode 3 from nt >= 10" fits the data but rests on five problems at nt >= 10 (the 157-problem gate holds the sets, not the timing). Not run: the
parallel solver (it passes no parent box, so the cut would use only mode 1), the 20-30 parameter set. Peak memory: `boxflat` keeps its size.
