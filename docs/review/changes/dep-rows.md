# dep-rows: removal of rows implied by other rows (switch, default off)

Branch `dep-rows` off main `4540efe`. Results: `bench/results/mplcp_dep_rows.md`. Review: `docs/review/reviews/dep-rows.md` (F1 to F12 and Review 2, R1 to R7, applied; branch `dep-rows-r2`). The default path is unchanged: no constructor calls the new functions, and `region_hash` with the switch off is main's.

## Diff map

| item | change |
|---|---|
| `src/program.rs` | `MpProgram::implied_rows_cert(eps)` (row k is implied when `-[A_k, -F_k] z <= -(b_k + eps (1 + |b_k|))` with the other rows of the (x, theta) polytope, `A_t` included, equalities as equalities, rows already found implied dropped, is infeasible; removed only when `last_status() == Infeasible` (F1) and the certificate of the dual LP verifies in plain arithmetic, residual at most 1e-9 and gap at most the margin (F3)); `implied_rows_eps`, `implied_rows` (eps 1e-8), `remove_implied_rows_eps`, `remove_implied_rows` returning `Removal { removed (ImpliedRow: k, support, resid, gap, bound), kept (new to old index), undecided, uncertified }`. Equality rows are not tested; kept rows keep their order; of two rows that imply each other the lower index goes |
| R1 to R3 (Review 2) | the certificate is sign-cleaned before the check (`l_j` clamped at 0 on inequality rows, entries below 1e-12 dropped; the cleaned vector is checked and stored); chained removals are composed in descending k and `resid`, `gap`, `bound` are recomputed against the final kept rows (`ImpliedRow::support` composed, `direct` the step certificate, `ImpliedRows::box_r` / `Removal::box_r` the box R = `max(1e4, 100 offset)`); `bound = n resid R + max(0, gap)`, valid for |z_i| <= R |
| `examples/support/tol_env.rs` | `load(path, tol)`: `MpProgram::from_json_file_tol`, then the removal when `RPOPT_DEP_ROWS=1` (`RPOPT_DEP_EPS` the margin); `DEPROWS ...` and `DEPSUPP ...` on stderr |
| `examples/region_hash.rs` | loads through `tol_env::load`; prints `LFREE` (not a criterion) |
| `examples/alg_time.rs`, `gap_ledger.rs`, `walk_scale.rs`, `lp_census.rs` | load through `tol_env::load` (`from_json_file_tol(path, true, Tolerances::default())`, the same chain as before) |
| `examples/dep_rows.rs` | rows, theta rows, removed rows, undecided, uncertified, bound, time of the test (ignores `RPOPT_TOL`) |
| `examples/dep_locate.rs` | point-location check: solve as loaded and reduced, interior points of the original regions located in the reduced solution |
| `tests/dep_rows.rs` | 12 tests (twins, near-twins, cycle, `A_i + A_j` with positive multipliers, `A_t` help with a support index >= m, theta-dependent, equality with a negative multiplier (asserted), strongly redundant, infeasible program, a cut with a large offset (not an F5 box test), chained removals with composed certificate and label closure, end to end); the Undecided fixture is not written (it needs a hook in `solver/`) |
| `bench/dep_rows/` | scripts, manifests and parsers as run (paths are those of the Negishi tree `~/rpopt/dd`; not rerunnable as committed) |

## Exactness

Row k implied (Farkas: `[A_k, -F_k] = sum lambda_j [A_j, -F_j]`, `lambda >= 0`, `sum lambda_j b_j <= b_k`) means P without k equals P. The feasible set, the optimal value function, the set of theta for each tight set T(theta) and, for strictly convex Q, x*(theta) are unchanged (for an mpLP x* may be another optimal vertex; none of the benchmark problems with implied rows is an mpLP). A solver reports bases, not tight sets: where T(theta) is dependent the original problem has several bases for one tight-set region and the output of the original problem refines the reduced one (pop_059: bases `{2, 14}` and `{9, 14}` meet where the multiplier ratios `mu_2/l_2 = mu_9/l_9` are equal; the reduced run reports `{2, 9}` once). Counts with and without removal are not comparable on such problems; x*(theta) and the union of the regions are. Labels: the reduced run reports kept-row numbers (`kept` map); the rule is `S' = (S minus removed) union supp(lambda_k)`, applied by `bench/dep_rows/compare_sets.py`. The infeasibility is certified inside the Farkas box of `lp_core` (F5); with a margin the relaxations of several removed rows add up (F6); the effective margin is eps plus or minus the Farkas band `1e-9 (1 + |b|)` (at 1e-9, 2 of 42 injected rows were missed).

## Not done

Implied rows of `A_t` are kept; equality rows are never removed and were not exercised on the benchmark; the default stays off (two published region counts change: pop_059, pop_045).
