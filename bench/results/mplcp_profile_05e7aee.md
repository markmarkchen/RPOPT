# Serial time profile of mplcp on masses4_N5 and masses5_N4, split by region radius (main 05e7aee)

Measurement only. The solver code is unchanged; the split comes from timers added under a cargo feature that is off in the release timing build
(`radius_split`, `mplcp::radius_split`, `examples/profile_split.rs`, commit e3b80ab on branch `standing-3`).

## How it was measured

* **Low overhead.** Two clock reads per neighbour search (the `expand_candidates` call of a popped region) and two per build attempt (the `build_cand` call, which
  includes the retry with the active-set law), plus two around the tableau resolve of a popped region. No per-LP clock and no per-region record, unlike the
  census of `mplcp_facet_census.md` (run fr3), whose instrumented solves took 319 s and 438 s. Each timed call takes 0.2 to 2 ms, so two clock reads are negligible (see the overhead line below).
* **Radius.** A search is classed by the Chebyshev radius of the region whose neighbours are searched (`cheb_radius` of the popped region), a build by the
  radius of the region it produced: below 1e-6, or 1e-6 and above. A build that gave no region (empty, refused or undecided candidate) has no radius and is
  its own row. Every region had a radius (no "none" searches).
* **Other** is the solve time minus the four timed parts (candidate bookkeeping, the Seen table, pending queue, region storage).
* **Runs.** Binaries from one source tree (main 05e7aee plus the example file; the radius build adds only the feature-gated code, tree e3b80ab): plain
  release build job 45982514 (`profile_split`, md5 0665fc4b, same tree and flags as the `alg_time` of `mplcp_goal_status_3.md`), instrumented build job 45982515
  (`profile_split_rs`, md5 5363595f), both fat LTO, `target-cpu=native`. Array 45982585: 12 tasks, 1 CPU, 1900 MB, one cold solve each,
  3 per (problem, build), `RAYON_NUM_THREADS=1`. Shown are medians of the three. Both problems ran on shared 128-core nodes.

| problem | build | runs (s) | median s | node, load average at start and end |
|---|---|---|---:|---|
| masses4_N5 | plain release | 154.35, 152.98, 153.26 | 153.26 | a011, 50 to 42 (all three) |
| masses4_N5 | radius split | 152.49, 152.91, 155.16 | 152.91 | a011, 50 to 42 (two); a017, 72 to 71 (the third, 155.16) |
| masses5_N4 | plain release | 191.12, 189.18, 188.90 | 189.18 | a017, 72 to 70 (all three) |
| masses5_N4 | radius split | 188.59, 188.02, 188.09 | 188.09 | a017, 72 to 71 (all three) |

**Overhead:** the instrumented solve takes 0.998 (masses4_N5) and 0.994 (masses5_N4) of the plain release time, that is, none that the run-to-run spread
(1%) can show. The shares below are therefore shares of the release solve.

**Counters (same on every run).** `resolve_fallbacks()` = 0 on both problems. `undecided_sets()` = (recorded, released, regions built by a release, still undecided at the end):
masses4_N5 (227, 330, 3, 213), masses5_N4 (562, 922, 1, 558). The last number is not 0, so by the documented meaning of that counter the
completeness of both solves is not proven for those 213 and 558 active sets (they are claimed in `Seen` as rejected or undecided). Regions: 68,286 and 44,263.

## Result

### masses4_N5: 68,286 regions, solve 152.9 s (instrumented median; plain 153.3 s)
| phase | radius | calls | time s | share of solve | ms per call |
|---|---|---:|---:|---:|---:|
| neighbour search | below 1e-6 | 26,008 | 45.12 | 29.5% | 1.735 |
| neighbour search | 1e-6 and above | 41,049 | 8.50 | 5.6% | 0.207 |
| **neighbour search, total** | | 67,057 | 53.62 | 35.1% | 0.800 |
| region build, kept | below 1e-6 | 26,017 | 29.89 | 19.5% | 1.149 |
| region build, kept | 1e-6 and above | 42,275 | 30.26 | 19.8% | 0.716 |
| region build, no region (empty, refused or undecided) | none | 48,211 | 38.76 | 25.3% | 0.804 |
| **region build, total** | | 116,503 | 98.91 | 64.7% | 0.849 |
| tableau resolve | | | 0.37 | 0.2% | |
| other | | | 0.01 | 0.0% | |

### masses5_N4: 44,263 regions, solve 188.1 s (instrumented median; plain 189.2 s)
| phase | radius | calls | time s | share of solve | ms per call |
|---|---|---:|---:|---:|---:|
| neighbour search | below 1e-6 | 20,652 | 38.24 | 20.3% | 1.852 |
| neighbour search | 1e-6 and above | 23,155 | 4.87 | 2.6% | 0.210 |
| **neighbour search, total** | | 43,807 | 43.11 | 22.9% | 0.984 |
| region build, kept | below 1e-6 | 20,653 | 41.28 | 21.9% | 1.999 |
| region build, kept | 1e-6 and above | 23,610 | 29.19 | 15.5% | 1.236 |
| region build, no region (empty, refused or undecided) | none | 53,851 | 74.19 | 39.4% | 1.378 |
| **region build, total** | | 98,114 | 144.65 | 76.9% | 1.474 |
| tableau resolve | | | 0.21 | 0.1% | |
| other | | | 0.12 | 0.1% | |

### Reading
* **The thin regions carry the search, as the census found.** Regions of radius below 1e-6 are 38.8% (masses4_N5) and 47.1% (masses5_N4) of the searched
  regions and take **84.1%** and **88.7%** of the neighbour search (census: 86% on masses4_N5), at 8.4x and 8.8x the search time per region of the thick
  ones.
* **But the search is the smaller part of the solve now.** It is 35% and 23% of the release solve; the region build is 65% and 77%. Of the build, the
  attempts that gave no region (48,211 and 53,851 calls, 0.71 and 1.22 per kept region) take 25% and 39% of the whole solve, more than the thin regions' search
  on masses5_N4 (20%) and as much on masses4_N5 (30%). A thin region also costs more to build: 1.15 and 2.00 ms against 0.72 and 1.24 ms.
* Tableau resolve (0.2% and 0.1%) and everything else are negligible; the solve is search plus build.
* Where the 1e-6 line sits in the cost: the thin regions (below 1e-6) account for 29.5% + 19.5% = 49.0% (masses4_N5) and 20.3% + 21.9% = 42.2% (masses5_N4) of the
  solve through their own search and build, not counting the refused builds (a refused candidate has no region, so it cannot be classed by radius).

## Reproduce
`sbatch --array=0-11 ~/rpopt/standing3/partA.sbatch` on Negishi (task i: problem i/6, build (i/3) mod 2, run i mod 3); the raw JSON lines are in
`~/rpopt/standing3/pa_out/` (not kept after this branch is merged). The tool is `examples/profile_split.rs`
(`cargo build --release --example profile_split [--features radius_split]`).
