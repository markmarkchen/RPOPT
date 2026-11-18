# Thin and other builds of parametric_daqp and combinatorial on the masses problems, and combinatorial's missing regions (main b9bb8f9d plus the hooks below)

Measurement only. Question (Figure 6 of the profile report): the figure split successful builds into thin (radius < 1e-6, class 6a) and other (6b) for `mplcp` only; `parametric_daqp` (p6) and `combinatorial` (c5) were drawn as all "other". Does `combinatorial` return all regions?

## Answer

* **Thin builds are a large part of all three solvers**, not only of `mplcp` (table 1). On masses5_N3: thin builds are 45.0% of the solve of `mplcp`, 20.0% of `parametric_daqp` (623 of 3109 ms, 612 builds) and 41.1% of `combinatorial` (2302 of 5600 ms, 2026 builds). A thin build costs about the same in all three (1018, 1136 and 1124 us on masses5_N3); other builds cost 784, 798 and 629 us. `combinatorial` builds nearly all of `mplcp`'s thin regions; `parametric_daqp` builds a quarter of them.
* **`combinatorial` does not return every region, but it misses few** (table 2): 63, 196 and 272 regions of `mplcp` on masses4_N3, masses5_N3 and masses4_N4, 0 to 4 on the five smaller problems; all but one or two are thin (radius 1e-8 to 4e-7). Checked on `mplcp`'s own region (QP at its Chebyshev centre has the region's active set or the same x, and no `combinatorial` region contains the centre): **35, 131 and 120 are QP-confirmed genuine** (56%, 67%, 44%), 2, 2 and 3 are covered by a `combinatorial` region, 26, 63 and 149 are not confirmed (QP returns another active set or no solution; at radius 1e-8 the centre is within the QP's resolution of the boundary, so this is not a proof of emptiness). Reverse direction: `combinatorial` has no region that `mplcp` lacks except 8 thin ones on masses4_N4, 1 QP-confirmed.

## 1. Thin / other split

Method. New feature-gated hook `degprof::solver_build` (feature `degen_profile`, called at the region-build site of `pdaqp.rs` and of `GroupCtx::check` in `algorithms/mod.rs`; default path unchanged; the region_hash gate was not run because only code under the feature changed, `cargo check` without the feature is untouched by it). It computes the Chebyshev radius of every built region after the timed span and adds the build's cycles to the accumulators BT2 (thin, and builds returning no region) in the instrumented solves themselves; the logged solve gets lines K (built: set, cycles, instructions, radius) and G (none returned). So no rescale of a logged solve is needed (the two-factor rescale of masses-l4l was for solvers without a thin accumulator). Time of a class = the ms of the old table (`masses_tables.json`: share of instrumented cycles times plain time) split in the measured cycle ratio thin / class. One 1-CPU task per (problem, solver), reps 3 to 31, one logged solve each (array 46166187, 24 tasks, longest 1 min 15 s). `parametric_daqp` p6 also holds builds that return no region (156 to 1211, 0.2% to 1.5% of its solve); they are separated in `split.json` and kept in "other" in the figure and table.

Table 1 (ms per solve; n = builds per solve). `mplcp` ms are the old 6a, 6b and 5a.

| problem | solver | thin n | other n | none n | thin ms | other ms | none ms | thin share of successful builds |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | mplcp | 14 | 154 | | 2.1 | 11.5 | 0.0 | 0.117 |
| | pd | 10 | 153 | 0 | 1.2 | 14.6 | 0.0 | 0.079 |
| | comb | 14 | 154 | 82 | 1.8 | 15.1 | 0.6 | 0.109 |
| masses4_N2 | mplcp | 86 | 240 | | 23.2 | 36.9 | 1.1 | 0.355 |
| | pd | 42 | 239 | 4 | 11.1 | 53.1 | 0.1 | 0.173 |
| | comb | 85 | 239 | 82 | 23.5 | 52.9 | 1.4 | 0.307 |
| masses5_N2 | mplcp | 108 | 264 | | 52.3 | 80.2 | 3.8 | 0.380 |
| | pd | 40 | 263 | 14 | 21.4 | 113.4 | 0.7 | 0.159 |
| | comb | 104 | 264 | 112 | 64.1 | 115.0 | 3.9 | 0.358 |
| masses6_N2 | mplcp | 108 | 274 | | 82.1 | 121.5 | 5.7 | 0.394 |
| | pd | 39 | 271 | 12 | 34.4 | 194.8 | 0.9 | 0.150 |
| | comb | 104 | 274 | 102 | 97.4 | 203.3 | 15.1 | 0.324 |
| masses3_N4 | mplcp | 602 | 3040 | | 177.1 | 499.4 | 30.3 | 0.215 |
| | pd | 404 | 3027 | 222 | 100.3 | 573.1 | 6.5 | 0.149 |
| | comb | 601 | 3040 | 28311 | 158.2 | 593.8 | 250.4 | 0.210 |
| masses4_N3 | mplcp | 1009 | 1944 | | 545.1 | 522.6 | 76.7 | 0.460 |
| | pd | 387 | 1905 | 156 | 174.9 | 687.6 | 9.9 | 0.203 |
| | comb | 946 | 1944 | 5106 | 465.4 | 710.7 | 145.5 | 0.396 |
| masses5_N3 | mplcp | 2224 | 3048 | | 2500.5 | 1918.4 | 412.4 | 0.550 |
| | pd | 612 | 2892 | 364 | 622.9 | 2268.6 | 73.4 | 0.215 |
| | comb | 2026 | 3050 | 8748 | 2301.9 | 2432.7 | 741.1 | 0.486 |
| masses4_N4 | mplcp | 5937 | 10404 | | 4756.1 | 4216.9 | 1207.3 | 0.486 |
| | pd | 2179 | 10167 | 1211 | 1429.7 | 5212.7 | 125.1 | 0.215 |
| | comb | 5672 | 10405 | 93077 | 4197.5 | 5455.5 | 2926.4 | 0.435 |

Checks. The thin counts of the instrumented solves equal those of the logged solve (`split.json`, `log.thin`) and the old `mplcp` 6a counts; `parametric_daqp`'s 612 and 364 builds on masses5_N3 equal the earlier counts (612 thin sets; 364 returning nothing). The radius is the Chebyshev radius of the returned region (same value as `mplcp`'s logged radius on common sets: median ratio 1.0). For `parametric_daqp`, table 1's "other ms" (2268.6 on masses5_N3) excludes its 73.4 ms of failed builds (the "none" column); only the report's figure and Table 6 (75.3% on masses5_N3) keep them inside "other". In the figure `combinatorial`'s c6 (builds that return no region) is now drawn red as failed builds (it was drawn as a successful build before, against its own legend); this is the largest change to the comb bar (13% to 21% of its solve on the large problems).

## 2. Completeness of combinatorial

Sets are the sorted active sets of the built regions of one logged solve per solver (same code; `match.json`): the initial region (empty set) is in both and excluded. `thin_check` mode d (new in this branch) takes a set that is a region of solver A, computes the Chebyshev centre of that region, solves the QP there (agree = same active set or same x within 1e-6) and counts the regions of solver B that contain the centre (tolerance 1e-9). Classes: genuine = QP agrees and not covered by B; covered = a region of B contains the centre; unconfirmed = uncovered and the QP does not agree. Arrays 46166995 (mode c, see below), 46167117 (mode d, 16 tasks, longest 28 s).

Table 2. Regions that only `mplcp` returns (A = `mplcp`, B = `combinatorial`).

| problem | regions mplcp / comb | only mplcp | thin | genuine (QP-confirmed, uncovered) | covered | unconfirmed (QP other / none) |
|---|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 169 / 169 | 0 | 0 | 0 | 0 | 0 |
| masses4_N2 | 327 / 325 | 2 | 2 | 0 | 0 | 2 (2 / 0) |
| masses5_N2 | 373 / 369 | 4 | 4 | 3 | 0 | 1 (1 / 0) |
| masses6_N2 | 383 / 379 | 4 | 4 | 3 | 0 | 1 (0 / 1) |
| masses3_N4 | 3643 / 3642 | 1 | 1 | 1 | 0 | 0 |
| masses4_N3 | 2954 / 2891 | 63 | 63 | 35 | 2 | 26 (18 / 8) |
| masses5_N3 | 5273 / 5077 | 196 | 194 | 131 | 2 | 63 (21 / 42) |
| masses4_N4 | 16342 / 16078 | 272 | 272 | 120 | 3 | 149 (53 / 96) |

Reverse direction (A = `combinatorial`, B = `mplcp`): no region on masses3_N2 to masses5_N3; masses4_N4: 8 thin regions (radius 1.0e-8 up to the thin limit), 1 genuine, 7 unconfirmed (QP none). Radii of the mplcp-only regions: 9.8e-9 to 3.8e-7. On every problem each solver also has one region of radius 0.2 to 1.9 that the other lacks by active set (the region around the unconstrained optimum; mplcp has the empty set, which the set files drop as a blank line); the other solver covers it by QP and coverage, so it is not counted (the region counts above include it).

Earlier attempt, mode c (`thin_check c`, array 46166995, `qp/`): it recomputes the set's control law with `optimal_control_law`, which fails (Schur complement singular at the default tolerance) for 62 of 63, 196 of 196 and 265 of 272 of the mplcp-only sets, so it gives no centre. The 40 common sets per problem it also checked (sanity) all have a law and are covered, so the numbering of logs and solutions is the same. Mode d does not need the law because it uses the built region. Mode c's results are kept in `qp_summary.json` but not used.

Limits. The "unconfirmed" regions may or may not be real: the QP at a radius 1e-8 centre is at its resolution (as in `mplcp_thin_check.md`, where 7 of 321 C-only thin sets were confirmed and the rest not). No exact-rational recheck was run here. One logged solve per solver; the table 1 ms depend on the old plain times (same profile).

## Files

`bench/masses_thin_split/`: `task.sbatch`, `manifest.txt` (stage 1), `analyze.py` (table 1, `split.json`), `sets.py` (matching, set files), `check.sbatch` / `check_manifest.txt` and `qp_summary.py` (mode c), `check2.sbatch` / `check2_manifest.txt` and `qp2_summary.py` (mode d), `make_figure.py` (Figure 6 PDF and table `tab_masses_shares.tex`). Raw: `bench/results/mplcp_masses_thin_split_raw/` (`prof/`, `log/` of the 24 logged solves, `sets/`, `qp/`, `qp2/`, `split.json`, `qp2_summary.json`). Report: `Report/rust migration report/profile/mplcp_profile.tex` (Figure 6 `mplcp_masses_profile.pdf`, Table `tab:masses-shares`, new paragraph "The regions combinatorial does not return").

Code: `src/degprof.rs` (`solver_build`, BT2, `built_thin_ext` in the dump), call sites in `src/algorithms/pdaqp.rs` and `src/algorithms/mod.rs` (all under `degen_profile`), `examples/thin_check.rs` mode d. Builds through `build_job.sbatch` (jobs 46163512, 46163513, 46167065), binaries in the bincache.
