# qr-stage1: one basis interface for every reader of the mplcp tableau (no behaviour change)

Branch `qr-stage1` on main `a6a7e48`, final code commit see the results file (first version `7915793`, then four performance commits found by callgrind, section 6). Results: `bench/results/mplcp_qr_stage1.md`. MAP rows touched: the tableau paragraph
and "Tableau handling". Plan: `~/.claude/plans/pure-greeting-heron.md`, stage 1.

## 1. Purpose

Stage 2 puts a QR factorization of the active rows behind the quantities the search reads. For that the search must not read the explicit tableau
`Tab` directly. This stage routes every reader of `Tab` (`mplcp.rs`, `mplcp_decide.rs`) through one trait, `Basis`, at the level of quantities,
and changes nothing else: the arithmetic and its order are the code that the calls replace, so region hashes stay bit identical.

## 2. The interface (`trait Basis`, `mplcp.rs` 420; `impl Basis for Tab`, 485)

Static dispatch, every small method `#[inline]`, no trait objects. Callers still name the concrete type `Tab` in signatures (one alias or an enum
replaces it in stage 2); they call only trait methods.

| group | methods |
|---|---|
| shape | `nrows`, `ncols`, `width`, `settled` (no pending pivot) |
| variable maps | `rvar(i)`, `cvar(k)`, `rvars()`, `cvars()`, `col_of(var)`, `row_of(var)` |
| entries | `entry(i,k)` (T, a pending pivot applied), `entry_settled(i,k)` (the caller guarantees no pending pivot; the same value, no test), `law_entry(i,k)` (rho), `pivot_entry(c,kk)` |
| rows, columns, laws | `row_into(i,out)`, `col_into(k,out)`, `law_row(i, buf)` (a slice of the tableau; a basis that stores no law rows forms the row in `buf`) |
| pivot quantities | `pivot_part(p,c,kk)`, `pivot_measure(p,c,kk)`, `row_data_parts(p,i)` |
| lexicographic | `lex_maps()`, `beta_entry(i,j,maps)`, `lex_vec(i,maps,out)` = [law constant, beta row] |
| children | `principal_child(r,c)` (was `pivoted`), `pivot_here(r,c)` (was `pivot`), `pivot_law_row(r,c)`, `child_law(rrow,col,i,out)` |
| memory | `heap_bytes`, `len_bytes` |
| tableau-specific error estimates (stage 3 retires them) | `local_error(p,r)`, `pair_error(p,r,s)`, `measure_and_error(p,c,kk)` |

`law_row(i, buf)`: a QR basis forms its laws, so the signature has to allow both a borrowed row and a formed one without a copy on the tableau path. A first version
returned a `Cow`; it cost 12 instructions per row (section 6), the caller buffer costs none on the tableau path.

## 3. Diff map

| where | before | after |
|---|---|---|
| `Tab` impl | `tv`, `rv`, `col_of` inherent | `col_of` moved to the trait; `tv`/`rv` stay inherent and are what `entry`/`law_entry` call |
| `walk_one` | direct `tv`, `rv`, `row_var`, `col_var`; local `wcol`/`wrow` loops | `entry`, `law_entry`, `rvar`, `cvar`, `lex_maps` + `beta_entry` (the `rfull` closure) |
| `adjacent` | `tab.t[i*n+kk]`, `tab.rho[...]`, `row_var[..]` | `entry_settled`, `law_row`, `rvar`; `vanish_row` takes the law row of the caller; the work tableau is built by `Tab::fill_from(&Basis, gam, b, nb)` (rows through `row_into`, law through `law_row`, variable maps through `rvar`/`cvar`) |
| `rank1_inner`, `rank1_probe`, `rank1_census`, `refine_probe` | direct `t`, `rho`, `row_var` | `entry_settled`, `law_row`, `rvar`, `row_of` (`rank1_census` keeps `work.rho`: its argument is the walk's concrete work tableau) |
| `pivot_measure`, `pivot_part`, `row_data_parts` | free functions reading `t` | one-line wrappers of the trait methods (same bodies, direct stored reads) |
| `vanish_row`, `vanishes_on_facet` | `tab.rho[..]` | `law_row`, `law_entry` |
| `candidate_law`, `diag_tab_rows` | `tv`, `rv`, `row_var` | `entry`, `pivot_law_row`, `child_law`, `row_of`, `cvar` |
| `lex_feasible`, `lex_feasible_rel`, `lex_diagnostic` | three copies of the `wcol`/`wrow` loops | `lex_maps` + `lex_vec` |
| `TabSrc::resolve`, `pivot_solve_par`/Case 1 child | `pivot`, `pivoted` | `pivot_here`, `principal_child` |
| `tableau_for` diagonal | `tab.t[i*n+i]` | `pivot_entry(i,i)` |
| memory counters | `t.t.len() + ...` | `len_bytes`, `heap_bytes` |
| `mplcp_decide.rs` | `row_var`, `col_var`, `t` in `dependency`, `cheap_path`, `probe_error`, `measure_argmax`, `dependency_m`, `dependency_rows` | `rvar`, `entry`, `col_of`, and the error estimates through `local_error`/`pair_error`/`measure_and_error` |

## 4. What still touches `Tab` fields, and why

- Construction and mutation of a tableau: `tableau_for` (fresh tableau, `pivot`), `Tab::empty`, `Tab::with_shape`, `Tab::fill_from`, `Tab::pivoted`/`flush`/`defer_pivot`,
  the walk's own `flush` + `defer_pivot` of its work tableau (a concrete `Tab`, nc = n + 1, non-principal pivots; stage 2 feeds it through `fill_from`).
- `snap_noise` (rebuild noise cleaning of a freshly factored tableau; it compares two tableaux entry by entry, specific to the explicit form).
- `mplcp_decide.rs`: `aligned`, `row_check_aligned`, `row_check_general`, `local_error`, `pair_error`, `measure_and_error`, `tab_error` read `t` directly
  (they are the tableau's error estimates; stage 3 replaces them); the unit tests of that file perturb `t` directly.
- `lex_lemke` builds its own array from `p.m` (out of scope).

## 5. Why behaviour is preserved

- Every replaced expression is moved, not rewritten: `entry`/`law_entry` call `tv`/`rv`, which return the stored value when no pivot is pending (the case of every
  direct `t[..]`/`rho[..]` read they replace); the three bulk methods (`pivot_part`, `pivot_measure`, `row_data_parts`) keep the direct stored reads; `lex_vec`,
  `pivot_law_row`, `child_law` evaluate the same expressions in the same order (`rv * -inv`, `rho + f * rrow`).
- `Tab::fill_from` writes the same values as the loops it replaces (a row copy, the gamma column, `rr[0] - b * gam[i]`, the same per-column sums), in a different
  statement order that does not affect any value.
- `law_row` returns the stored slice when no pivot is pending, so no value is copied or rounded; with a pending pivot it forms the row with `rv`; only the walk's own
  calls (`entry`, `law_entry`, which test for a pending pivot) can see one. `entry_settled` asserts `settled()` in debug builds (the unit tests).
- Gate: region hashes, sorted active sets and the walk_scale outputs identical to main (see the results file).

## 6. Gate and what it found

Results: `bench/results/mplcp_qr_stage1.md`. Remote: `/scratch/negishi/hsuhsing/qr-stage1/` (sources `src-main`, `src-q1*`; binaries `bin/`; outputs `out_sets`, `out_ws`,
`out_time*`, `out_test*`, `out_cg`; scripts in `bench/qr_stage1/`).

- Final code `97b64d8`: 157 of 157 `region_hash` outputs identical (hash, sets hash, counts, sorted sets files), 50 of 50 walk_scale variants identical, 6 of 6 targeted tests pass,
  timing median over the 18 problems 1.0009 (A/A 1.0000).
- The first version (`7915793`) was identical in every region but 2.0% slower in the median (8 of 18 problems outside their A/A range). Callgrind showed why: the `Cow` return of
  `law_row`, `tv` and `law_row` not inlined, and the pending-pivot test in `adjacent`'s entry reads cost 7% of the instructions on masses2_N8. Four commits removed it (the table of
  instruction counts is in the results file): force-inline of the settled path, `law_row(i, buf)`, `vanish_row` taking the law row, `entry_settled`. Lesson for stage 2: any accessor
  that `adjacent` calls once per row must inline to the old code on the tableau path, so a QR implementation should be selected statically (an alias or an enum with `#[inline]`
  dispatch), never through a call that the optimizer may keep out of line.

## 7. Risks

- A reader that used to read a stored `t[..]` directly while a pivot was pending (a latent bug) would now read the pivoted value through `entry`. The sets and walk_scale
  gates show none; `settled()` is asserted in the decide estimates.
- `law_row` forms the row (an allocation) only when a pivot is pending, which no hot path does.
- The trait is generic over nothing yet: `fill_from<B: Basis>` is the only generic use, so stage 2 still has to change the `Tab` in the signatures (an alias or an enum).
- `child_law` and `pivot_law_row` recompute `1/T[r,c]` per call set; with a QR basis stage 2 can cache the pivot row inside the trait implementation.
