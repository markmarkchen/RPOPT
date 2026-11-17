# masses-build: a switch for the box-chain fallback guard

Branch `masses-build` (base main `adbe525e`). Results: `bench/results/mplcp_masses_build.md`. MAP rows touched: 7 (box chain), parameter table row `ChainGuard::note`. **Default unchanged** (`GUARD_FRAC` = 0.2, the old constant); the change is a switch for the coordinator to decide on.

## 1. Purpose and result

The census column "other construction" of `mplcp` on masses5_N3 (59%) and masses4_N3 (54%) is the shared region builder (`mpqp_utils::gen_cr_from_prepared`), which takes the regions after `ChainGuard::note` has switched the box chain off (after 100 regions, more than 20% of the 2n box objectives answered by the engine). It is 52.7% and 48.2% of `mplcp`'s instructions and costs 7.99 M instructions per region on masses5_N3 against 6.45 M for the chain, which still runs with 43% of its objectives on the engine. The shared builder refuses nothing, so the guard changes cost and tie rows only.

Switch: `mplcp::set_guard_frac(f)`; `f64::INFINITY` never switches the chain off. Never switching off: sorted active sets identical on 163 of 163 gate problems and 50 of 50 walk variants; `region_hash` identical on 159 of 163 (masses4_N4, masses4_N5, masses5_N3, masses5_N4 keep 8 to 245 more tie rows, 0.002% to 0.016%; none cuts the other builder's region by more than 1e-9); paired time 0.925 (masses4_N3), 0.946 (masses5_N3), 0.916 (masses4_N4), A/A 0.999 to 1.004; instructions -3.9% and -3.0% (masses4_N3, masses5_N3).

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

## 4. Decision for the coordinator

* To enable by default: set `GUARD_FRAC` to `f64::INFINITY` (or a value above 0.5, which no measured problem reaches: masses5_N3 ends at 0.254), run the full suite and the region-hash gate again with the new default, and accept the extra tie rows in `region_hash` of four masses problems (tests that pin the hash of those problems would need new constants; not searched for).
* Not done: a cost-based guard (compare the measured chain cost per region with the shared cost).
