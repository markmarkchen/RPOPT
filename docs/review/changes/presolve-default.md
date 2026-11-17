# presolve-default: implied-row removal on by default for every solver, as a `Presolve` option

Branch `presolve-default` off main `56bc3c9a`. User decision (2026-11-17): implied-row removal is on by default for all solvers. Results: `bench/results/presolve_default.md`. The step itself is the one of `dep-rows` (`docs/review/changes/dep-rows.md`, reviews `docs/review/reviews/dep-rows.md`, Lean README "Round 33", findings 48 to 51); this branch changes where it runs, what is reported and the numbering of the labels. Not merged: a Fable review and a short Lean round follow.

## Diff map

| item | change |
|---|---|
| `src/presolve.rs` (new) | `Presolve { implied_rows: bool = true, implied_eps: f64 = 1e-8, bound_guard: f64 = 1e-8 }`, `Presolve::off()`, `parse("implied_rows=0,bound_guard=1e-6")`, `validate()`. Room for later steps: add a field; `Copy` and `PartialEq` stay |
| `src/program.rs`, construction | `MpProgram` carries `presolve`, `removal: Option<Removal>` and `full: Option<Arc<FullRows>>` (the rows `A`, `b`, `F` and the equality indices before the removal, only when a row was removed); all `serde(skip)`. New `new_opts_pre(..., tol, pre)`, `from_problem_data_pre`, `from_json_file_pre`; `new_opts_tol`, `new`, `from_json_file*`, `from_problem_data*` use `Presolve::default()`. `run_presolve()` runs after `process_constraints`, only when `post_process` is true (the raw constructors of tests keep their rows), and stores the `Removal` even when nothing was removed (undecided and uncertified counts). `from_raw_parts` keeps `Presolve::off()` |
| `src/program.rs`, bound guard | `implied_rows_cert_guarded(eps, guard)`; `implied_rows_cert(eps)` is the guard-off form (unchanged output). In the composition pass (descending k) a certified row with `bound > guard (1 + abs(b_k))` is not composed and not removed; it goes to `ImpliedRows::guarded`. Rows certified earlier through it are composed against it as a kept row (the mechanism of finding 50). `remove_implied_rows_guarded(eps, guard)`; `remove_implied_rows_eps` and `remove_implied_rows` are guard-off and do not record anything on the program (call them on a program built with `Presolve::off()`) |
| `Removal` | adds `guarded: Vec<ImpliedRow>`, `rows_before`, `seconds`, `largest_bound()`. `removed[i].k` is the label (row before the removal), `kept[new] = label` |
| Accessors | `presolve()`, `removal()`, `num_labels()`, `full_rows()`, `without_presolve()`, `with_presolve(pre)`, `reduced_index(label)`, `relabel_regions(&mut [CriticalRegion])` |
| Labels | `relabel_regions` maps `active_set`, `lambda_set`, `regular_set.1` through `kept` and recomputes `regular_set.0` over the full inactive list (the code of mplcp's `unreduce_regions`, which maps its twin dedupe back the same way); `c`, `d` keep one row per active constraint, `omega_set` indexes `A_t` and is unchanged. Called at the end of `solve_mpqp_with` (after `drop_weakly_active_duplicates`), `dp`, `approx` and `mpr`. Not in `Solution::new`: `lp_repair` and `geometric` build a `Solution` in the middle of a solve and keep working in the program's numbering. `Solution::verify_solution` maps labels with `reduced_index`; `lowrank::compress` compresses against `without_presolve()` |
| `SolveOptions` | `presolve: Option<Presolve>`; a value different from the program's solves on `program.with_presolve(p)` (undo the removal from `full`, run the steps of `p`); labels are the same numbering either way |
| mpMILP, mpMIQP | the sub-programs they build use `Presolve::off()` (cost, and their regions are not relabelled) |
| `python/src/lib.rs`, `solve_mpqp.py` | `presolve={"implied_rows": bool, "implied_eps": x, "bound_guard": x}` next to `tolerances` on both program constructors and `solve`; `removed_rows()`, `kept_rows()`, `removal_stats()`. Only `cargo check`ed |
| Examples | `tol_env::load` builds with `Presolve` from `RPOPT_DEP_ROWS` (`0` off, else on), `RPOPT_DEP_EPS`, `RPOPT_DEP_GUARD`; prints `DEPROWS`, `DEPSUPP`, `DEPGUARD`, `LABELS original`, `LOAD ms`. `alg_time` prints `load_ms` and `presolve_ms`. `dep_rows` loads with the presolve off and lists every certified row with bound and bound / (1 + abs(b_k)). `dep_locate <file> <n> <algorithm>` compares the presolve-off program to the default for any solver |
| Tests | new `tests/presolve.rs` (5: default removes and reports, six solvers report original labels and never the removed row, `SolveOptions::presolve` both ways, the guard, parse). Changed: `mplcp::dedupe_keeps_the_regions_and_the_output_shape`, `dedupe_lex_count_is_zero_on_twin_problem`, `mplcp_case2_scale::mplcp_pop_001_twin_rows_lex_feasible` (these build twin-bearing programs on purpose; they now pass `Presolve::off()` together with the merge switch, as do the other `from_json_file_opts(.., false)` uses in `mplcp.rs` and `dependent_start.rs`); `approx_methods::lowrank_matches_uncompressed` failed because `compress` indexed the reduced rows with full-numbering labels (fixed in `lowrank.rs`). No stored hash changed |
| `bench/presolve_default/` | scripts, manifests and analysis as run (Negishi tree `~/rpopt/pd`) |

## Decisions

* **Where the numbering is fixed.** Labels are the rows of the program as it stood before the removal, which is what the earlier versions printed (twin merging and `process_constraints` already renumber the user's rows, with no map back to the file; this follows that: the label space is the processed program, not the user's file). The alternative, labels of the reduced program, would need every caller to carry `kept`.
* **Guard.** `bound_guard (1 + abs(b_k))` with 1e-8: the size of the margin the test itself accepts (`implied_eps`). A removal can then cut the feasible set by no more than the margin the test already tolerates, inside the Farkas box. Relative to `1 + abs(b_k)` so that it follows the units of the row: on the problems with huge data (box R = 1e9, bounds up to 5.3e-4 on pop_063) the absolute bound looks large but the row's own scale is 1e5 to 1e7. The guard keeps 0 of the 174 benchmark removals; at 1e-9 it keeps 3 (di_N25, di_N30), at 1e-10 39.
* **What stays off.** Implied rows of `A_t`, equality rows, and an `Undecided` or uncertified LP are never removed.

## Numbers

In `bench/results/presolve_default.md`: the gate on the 163 + 50 for the seven solvers, point location for all solvers on pop_059 and pop_045, the cost of the step per program, the paired end-to-end standing of mplcp.

## Not done

* Lean round and Fable review (hand-off).
* The Python binding is checked by `cargo check` only. The raw examples that call `MpProgram::from_json_file` and index `prog.a` with labels (a few diagnostics: `aset_dump`, `set_audit`, ...) see the reduced rows on the 60 problems; pass `Presolve::off()` there if they need the rows of the labels.
* (Fixed in presolve-default-2, see below.) A binary-saved solution used to lose the label map.

## presolve-default-2 (branch `presolve-default-2`, off the merge of main 4b73704c onto fa99d0b3)

Review of presolve-default: `docs/review/reviews/presolve-default.md`. Results: `bench/results/presolve_default2.md`; scripts and manifests: `bench/presolve_default2/`.

| item | change |
|---|---|
| Two-stage test | with the presolve on, `new_opts_pre` calls `process_constraints_merged`, then `run_presolve(Some(necessary))`. `necessary_rows`: one LP per inequality row of A against the full system (one scratch matrix, row k overwritten by the reversed row, then restored); a feasible LP means the row is necessary and gets no equality LP and no sequential LP. Candidates run the old code unchanged. `Presolve::off()` runs the old `process_constraints` path |
| Saved solutions | binary format v2 (tag byte, `kept`, `rows_before` after `equality_indices`), v1 loads as identity; JSON carries `label_map`; `validate` range-checks the labels; `relabel_regions`, `reduced_index`, `num_labels` use the map; `lowrank::compress` maps labels through `from_labels`; a deserialised program is `Presolve::off()`. Mutators drop a stale map |
| API | `MpProgram::to_labels`, `from_labels`, `has_label_map`; Python `A_full`, `b_full`, `F_full` (ValueError for a loaded solution without the removed rows), `to_labels`, `from_labels` |
| dp | `solve_mpc_dp` solves on `without_presolve()` when rows were removed (example `dp_sets`) |
| Other | mpMILP/mpMIQP sub-solves pass `presolve: None`; `Presolve::equivalent`; `reduced_index` by binary search; `alg_time` `presolve_ms` is the real added construction cost (constructor on against off) |
| Tests | `tests/presolve.rs`: implied row in the middle (kept [0,2,3,4]), parallel solvers, merged against sequential kept set, label conversion, save/load in both formats with `verify_solution` and `compress`, out-of-range label, deserialised program. Not covered: mpLP/mplp_lex, an equality row, approx and mpr, `SolveOptions::presolve` on MI solvers. The off-case check after a round trip compares with the unsaved solution: the implied row is then active together with rows 0 and 3, its dual is not unique, and `verify_solution` of that degenerate LP failed on the loaded solution at first |

Gates (mplcp 163 programs, six other solvers on the 60, 50 walk variants, dp on three): the presolve off equals main bit for bit (N0 against M0) on every pair; the presolve on equals fa99d0b3 (N1 against O1) on every pair, so the two-stage test removes the same rows and gives the same sets. The cost did not become near zero on the programs with removals (section Numbers of `presolve_default2.md`).
