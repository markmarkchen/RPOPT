# rank1-cost: cheaper rank-1 member search (flat member loop, certified two-row proof, pooled vectors); early all-known skip kept off

Branch `rank1-cost` on `b7cdb35`. Results: `bench/results/mplcp_rank1_cost.md`. Hand-off: `bench/results/handoff_rank1_cost.md`. MAP row touched: 4d.

## 1. Purpose

The gap ledger ranks rank-1 searches that return nothing first (13.4% of the solve on the 26 losers, up to 36%). Four levers were tried, each behind a bit of `MPLCP_R1COST`
(env var, read once; `mplcp::set_r1cost(mask)`; default `R1C_DEFAULT` = 14; `MPLCP_R1COST=0` is the code of `b7cdb35`).

Result, stated plainly: bits 1 to 3 save 2% of the serial solve (geometric mean 0.980 over 32 problems, 0.945 to 0.96 on the rand and pop problems with 100k+ tested members, A/A 1.000).
Bit 0 (skip a facet whose neighbours are all known) does not pay and is off. The big cost is not setup: 14% to 50% of the tested members are proved empty by the LP because DAQP and the
two-row test cannot certify them (results file, section 3). The lever left is a cheaper exact infeasibility proof for those, not cheaper setup.

## 2. Diff map (`src/algorithms/mplcp.rs`, `src/bprof.rs`)

| bit | item | what |
|---|---|---|
| 0 | `all_neighbours_known`, call in `adjacent` after `pv` | one vanishing slack row, decreasing: look up every A + {c} - {j} (j in A), then A + {c}; skip the facet when all are in Seen. Off |
| 1 | `rank1_members_flat` (replaces the member loop of `rank1_inner`), `null_basis_into` | facet polytope built once into one matrix (no per-row `Vec`), members' cuts appended and truncated again, cut of a pair of members computed once, z rows of a member built when emitted, flat null basis and flat witnesses |
| 2 | `two_row_empty` | before DAQP: a member whose polytope has no ball of radius above 5e-10 by one or two of its rows is empty |
| 3 | `R1Bufs.{zall,pmv,pmu,zpos}` | the four small vectors of `rank1_inner` live in the thread-local pool (taken at the top of the call, returned by `R1Hold`) |
| | `r1c_pair` (example), `bench/rank1_cost/*` | paired timing of masks in one binary; gate, test, count scripts |
| | `bprof` slots 13 to 20 (`radius_split` only) | early checks, skips, all-j-known, two-row tests and hits, LP empties by kind, members without a coordinate bound |

Not touched: `vanish_row`, the walk, `boxlp.rs`, `pdaqp.rs`, `lp_*`, `program.rs`. `adjacent`'s own allocations (flame item 4) are the pooled vectors above and the flat `null_basis_into`; `null_basis` stays for the bit-1-off path.

## 3. Why each is sound

- **Bit 1 (same arithmetic).** Every float is computed by the same expression in the same order as the loop it replaces: null basis (`null_basis_into` is the flat copy of `null_basis`, same
  Gram-Schmidt order), facet rows (`sum` of products, then the division by the norm), witnesses, cuts. The one reuse is the pair cut: for members a < b the cut rows are
  `d(a,b)_k = mu_b lam_a,k - mu_a lam_b,k` and `d(b,a)_k = mu_a lam_b,k - mu_b lam_a,k`, the exact negative (IEEE subtraction is anti-symmetric); the norm, the scale (a max of the same two
  absolute values) and hence the tie test are equal, the normalised row and `-d0/nrm` are the exact negatives (division is sign-symmetric). So member b uses `-row`, `-f` of the stored pair. Order of
  rows, order of witnesses, decisions and error returns (reason 8, 10) are unchanged. Gate: sorted active sets and rows rounded to 1e-6 identical (section 5).
- **Bit 2 (certified, same decision as the LP).** Rows are unit (normalised when built). A ball (x, r) in the polytope has `e_i x + r <= f_i`; on the facet box `|x|_inf <= B` (`coord_bound`, the
  assumption `daqp_certainly_empty` already makes) `e_i x >= -|e_i|_1 B`, so `r <= f_i + |e_i|_1 B`; for two rows `2r <= f_i + f_j + |e_i + e_j|_1 B`. The test accepts when the bound on r is below 5e-10, so
  the LP (which emits a member only for radius above 1e-9, and calls infeasible and thin the same) would also discard it. Not covered: an LP that returns neither a ball nor "infeasible" (reason 10, walk)
  on a member the test discards; the walk is skipped then. Never fired on a nonempty member in the gate. Only enabled when `coord_bound >= 0`.
- **Bit 3.** Allocation only.
- **Bit 0 (off; argued for completeness).** For a facet with one vanishing slack row c and a decreasing rate, crossing it adds c and drops at most one row: the neighbour is A + {c}
  (Case 1) or one A + {c} - {j} (Case 2). All of those in Seen (`find` returns Built and Rejected slots only; a released set is tombstoned and is not found, so it is not counted known) leaves nothing to add.
  Both A + {c} and every A + {c} - {j} must be known because the case is not decided before the pivot measure, which is the work being skipped. In Case 2 A + {c} is dependent and never claimed,
  so the skip fires only when it is a refused toggle: 0% to 7% of the facets (section 2 of the results). Not covered: an `Across` probe point from a stopped walk is not a set.

## 4. Findings and open points

| point | status |
|---|---|
| Early skip fires on 0% to 7% of the facets that reach it; all A + {c} - {j} are known on 4% to 97% (median 30%) but A + {c} is not, since the dependent set is never claimed | off. A cheap decision "Case 2" before the pivot measure would make it fire; none exists that is certified without the rows |
| `m1` (bit 0 alone) is 1.010 (slower) | off by default |
| Two-row test hits: 0.3% of tested members (pop_021 25%, pop_014 69% of 17); 0 on the rand problems | kept: zero cost elsewhere (guards on gaps), worth 1% to 2% on pop_021 |
| LP-empty members are infeasible, not thin (pop_017 7491 of 7491; masses4_N4 29349 vs 715 thin); DAQP certifies 539 of them on pop_017 (adaptive pause, a margin of 1e-10 against `res * bound`) | open: the lever. Not in scope here (`daqp_certainly_empty` and `pdaqp.rs`) |
| Bit 1 changes the order of nothing; `rank1_inner`'s tail (non-flat path) still holds the old loop | kept for switch 0 |
| Overlap with layer 1b: `rank1_inner` prologue touched only by the pooled vectors; `vanish_row` untouched | merge conflicts are limited to the `zrows_all`, `pm`, `pm_mu` declarations |

## 5. Gate (Negishi, serial, `bench/results/mplcp_rank1_cost.md`)

Trees: `b7cdb35` (gate profile) against `rank1-cost` (`MPLCP_R1COST` 15 and 14). Tests run with `MPLCP_R1COST`=15 and 14.
- Region sets, 157 problems plus the 20/30 set (6 problems): identical sorted active sets and identical `region_hash` lines (region count, rows rounded to 1e-6, hash), 163 of 163, at 15 and at 14.
- Walk-scale variants (`manifest_step1`, 50 variants of the row-scaled, theta-scaled and budget-1 runs): identical sets, 50 of 50, at 15 and at 14.
- Paired serial timing (`r1c_pair`, one task per problem and alternation, shuffled order, A/A copy in each task, 26 losers and 6 non-losers, 5 alternations, 9 for problems under 10 ms):
  mask 14 against mask 0 median 0.983, geometric mean 0.980; losers 0.983 / 0.981, non-losers 0.982 / 0.977; A/A median 1.000 (0.976 to 1.093). Mask 15: median 0.991 (second run), 0.988 (first).
- Tests (`mplcp_certificate`, `mplcp_rows`, `mplcp_tableau_law`, `mplcp_undecided`, `mplp_lex_enum`, lib `decide::*`, `algorithms::mplcp::tests`, `seen_set`): 19 passed, 1 ignored (`error_cost`), 0 failed, masks 15 and 14.
- Not run: the full suite, parallel mplcp.


## Review (Fable, merge)

No blocking finding. Recorded here: (1) under the default mask the flat member loop does not record the rank-1 phase timers (bprof slots 1-5, census laps `R1Poly`..`R1Out`, the `RPOPT_WANT` trace), so profiles must run with `MPLCP_R1COST=0`; (2) bit 2 discards a member the LP would leave undecided, and a two-row hit shifts DAQP's adaptive pause window; (3) the pair-cut reuse gives identical values but can flip the sign of an exact zero (+0.0 against -0.0), which no comparison here reads; (4) the one-row test has no rounding guard for `coord_bound` near 1e5 or above. Optional: a `RPOPT_HASH_SCALE=1e9` comparison of mask 14 against 0.
