# masses-build: a switch for the box-chain fallback guard

Branch `masses-build` (base main `adbe525e`). Results: `bench/results/mplcp_masses_build.md`. MAP rows touched: 7 (box chain), parameter table row `ChainGuard::note`. **Default changed to INFINITY in branch `guard-default`** (section 5); on `masses-build` alone it was unchanged (0.2).

## 1. Purpose and result

The census column "other construction" of `mplcp` on masses5_N3 (59%) and masses4_N3 (54%) is the shared region builder (`mpqp_utils::gen_cr_from_prepared`), which takes the regions after `ChainGuard::note` has switched the box chain off (after 100 regions, fallbacks plus failed starts above 20% of the 2n box objectives; this is not the share of objectives the engine answered, which is 43% on masses5_N3 against 25.4% by the guard's count). It is 52.7% and 48.2% of `mplcp`'s instructions and costs 7.99 M instructions per region on masses5_N3 against 6.45 M for the chain, which still runs with 43% of its objectives on the engine. The shared builder refuses nothing, so the guard changes cost and tie rows. Tie rows are facet rows the search reads, so the sets could in principle change; they do not on the 163 + 50 gate, which is an empirical result, not a structural one.

Switch: `mplcp::set_guard_frac(f)`; `f64::INFINITY` never switches the chain off. Never switching off: sorted active sets identical on the 163 + 50 gate (163 problems, 50 walk variants); `region_hash` identical on 159 of 163 (masses4_N4, masses4_N5, masses5_N3, masses5_N4 keep 8 to 245 more tie rows, 0.002% to 0.016%; none cuts the other builder's region by more than 1e-9); paired time 0.925 (masses4_N3), 0.946 (masses5_N3), 0.916 (masses4_N4), A/A 0.999 to 1.004; instructions -3.9% and -3.0% (masses4_N3, masses5_N3).

## 2. Diff map

| file | item | what |
|---|---|---|
| `src/algorithms/mplcp_build.rs` | `GUARD_FRAC`, `set_guard_frac`, `ChainGuard::note` | the 0.2 of the guard is read from a static (bits of an f64, default `0x3FC999999999999A` = 0.2); the comparison `fb > frac * regions * 2n` is unchanged at the default |
| `src/algorithms/mplcp.rs` | `set_guard_frac` | public setter next to `set_box_chain` and `set_guard_count_init` |
| `examples/{region_hash,walk_scale,build_profile,flame_solve,sc_time,box_rows_diff}.rs` | `RPOPT_GUARD_FRAC` | read once at the start of `main` |
| `tests/mplcp_guard_frac.rs` | `guard_fraction_changes_the_builder_not_the_regions` | masses3_N2 and masses3_N3: sorted active sets equal for fractions 0.2, 0.0 and infinity; the default and infinity do not switch off here; 0.0 switches off as soon as one objective fell back |
| `bench/masses_build/` | scripts and manifests | builds, callgrind, phase timers, paired timing, gate, row comparison, tests |

## 3. Checks

* Test binaries (gate profile) on Negishi: `mplcp_guard_frac` and `mplcp_search_cut` (its pinned hashes of the default code) pass (jobs 46088066, 46088133).
* The default path is the old code: `GUARD_FRAC` holds 0.2 and the comparison is the same f64 expression (`0.2 * regions * 2n`); `mplcp_search_cut` pins hashes of the default path and passes.
* Not run: the full test suite (the change is a read of a static in one expression and does not alter the default).

## 4. Decision for the coordinator (taken: default INFINITY, section 5)

* To enable by default: set `GUARD_FRAC` to `f64::INFINITY` (covered verbatim by the `RPOPT_GUARD_FRAC=inf` gate; a finite value above 0.5 would need the peak running fraction and a new gate), run the full suite and the gate with the new default, and accept the extra tie rows in `region_hash` of four masses problems.
* Not done: a cost-based guard (compare the measured chain cost per region with the shared cost).

## 5. guard-default (default INFINITY; Fable review `docs/review/reviews/masses-build.md`)

| file | item | what |
|---|---|---|
| `src/algorithms/mplcp_build.rs` | `GUARD_FRAC` | default `0x7FF0000000000000` (INFINITY); doc: read once per solve, NaN behaves like infinity, a negative value or 0.0 switches off at region 100 after the first fallback (F5) |
| `src/algorithms/mplcp_build.rs` | `ChainGuard::frac` | loaded in `ChainGuard::new`, so a `set_guard_frac` call during another thread's solve cannot steer it (F5) |
| `src/algorithms/mplcp_build.rs` | `lp_path` `reject_by`, `tol` | `1e-7 * ru * (1 + abs(fp))` and `1e-9 * ru * (1 + abs(fp))`, the shape of `lp_flags` and `gen_cr_from_prepared` in `mpqp_utils.rs`; equal to the old `(ru + abs(fp))` at ru = 1, so the default tolerances are bit-identical (F2). Other `(ru + ...)` expressions of the chain (the clip floors and the `inside` test) were not part of F2 and are unchanged |
| `tests/mplcp_guard_frac.rs` | `guard_fires_at_0_2_and_not_at_infinity_on_masses4_n3` | slow tier (`slow_tests` feature): the guard at 0.2 switches the chain off, at infinity it does not, sorted sets equal (F7) |
| `bench/guard_default/` | scripts, manifests, `compare.py` | build and CI job with a node-local target, gate, paired time |

Checks (Negishi, `bench/results/mplcp_masses_build.md` section 8): sets equal between the new default and 0.2 on masses4_N3, masses5_N3, masses4_N4, masses4_N5, masses5_N4 under default tolerances, `radius.abs=1e-6`, `RPOPT_DEP_ROWS=1`, and `mplcp_parallel` (single-threaded); the 0.2 run reproduces the old `region_hash` of all five bit for bit; the new default reproduces the earlier `inf` hashes; full suite 220 passed, 0 failed, 8 ignored, plus the new slow test passed on its own. Stored hashes: none of the tests or manifests contains the old `region_hash` of these problems (`mplcp_search_cut` pins problems where the guard does not fire); `bench/masses_build/gate_base.txt` is a problem list without hashes and is unchanged. The `region_hash` of masses5_N3, masses4_N4, masses4_N5 and masses5_N4 changes (8 to 245 more tie rows); that of masses4_N3 does not.
