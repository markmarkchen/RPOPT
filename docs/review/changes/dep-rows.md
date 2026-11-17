# dep-rows: removal of rows implied by other rows (switch, default off)

Branch `dep-rows` off main `4540efe`. Results: `bench/results/mplcp_dep_rows.md`. The default path is unchanged: no constructor calls the new functions, and `region_hash` with the switch off is main's.

## Diff map

| item | change |
|---|---|
| `src/program.rs` | `MpProgram::implied_rows_eps(eps)`, `implied_rows()` (eps 1e-8), `remove_implied_rows_eps(eps)`, `remove_implied_rows()`: row k is implied when `-[A_k, -F_k] z <= -(b_k + eps (1 + |b_k|))` with the other rows of the (x, theta) polytope (A_t included, equalities as equalities, rows already found implied dropped) is infeasible (`lp_feasible`). Equality rows are not tested. Rows are removed in order, kept rows keep their order |
| `examples/support/tol_env.rs` | `load(path, tol)`: `MpProgram::from_json_file_tol`, then the removal when `RPOPT_DEP_ROWS=1` (`RPOPT_DEP_EPS` the margin), `DEPROWS removed n of m ms t rows [...]` on stderr |
| `examples/region_hash.rs` | loads through `tol_env::load`; prints `LFREE regions n hash h` (law and normalised facet rows, rounded to 1e-6; not a criterion, see the results note) |
| `examples/alg_time.rs`, `gap_ledger.rs`, `walk_scale.rs` | load through `tol_env::load` |
| `examples/dep_rows.rs` | per problem: rows, theta rows, removed rows and the time of the test |
| `bench/dep_rows/` | scripts, manifests and parsers as run (paths are those of the Negishi tree `~/rpopt/dd`; not rerunnable as committed) |

## Exactness

Row k implied (Farkas: `[A_k, -F_k] = sum lambda_j [A_j, -F_j]`, `lambda >= 0`, `sum lambda_j b_j <= b_k`) means P without k equals P. x*(theta), the feasible theta set and the critical-region partition are unchanged; the tight set at x*(theta) loses k, and k was tight exactly where the support of lambda was tight. The reported labels of the reduced run are in the numbering of the kept rows; the original run may report a finer partition at degenerate vertices (pop_059: `[2, 14]` and `[9, 14]` are the two halves of the reduced `[2, 9]`). The margin eps treats a row that cuts less than eps (relative) off the polytope as implied; at 1e-9 (the LP tolerance) 2 of 42 injected rows were missed.

## Not done

Implied rows of `A_t` (a combination row with a vanishing x-part is moved to `A_t` at load) are kept; equality rows are not tested; the default stays off because three published region counts change (pop_059, pop_045, pop_028).
