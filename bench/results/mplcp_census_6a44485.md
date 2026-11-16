# Where the mplcp solve time goes on main 6a44485: masses4_N5 and masses5_N4

Measurement only, no solver change. Two feature builds of main 6a44485 (gate profile, not fat LTO, so absolute times are not release times; shares are what counts), one cold solve each on Negishi, 1 CPU task, `RAYON_NUM_THREADS=1`.

* `--features radius_split`, `examples/profile_split.rs`: neighbour search against region build, and the Case-2 time split into rank-1 answered, rank-1 refused, walk (`pivot_facet`). Two clock reads per call, no census work.
* `--features lp_census`, `examples/lp_census.rs --highdim`: tables 3l, 3n, 3w (walk calls and time by class of vanishing rows, refusal counts by reason). This build carries the census laps, so its solve is a different run from the split build.

## Table 1: neighbour search against region build (radius_split)

| problem | regions | solve s | neighbour search | region build, kept | region build, no region (empty, refused or undecided) | region build, total | tableau resolve |
|---|---:|---:|---|---|---|---|---:|
| masses4_N5 | 68,286 | 175.5 | 19.1 s, **10.9%** (67,056 calls) | 96.2 s, 54.8% (68,295 builds) | 59.3 s, 33.8% (42,996) | 155.5 s, **88.6%** | 0.4% |
| masses5_N4 | 44,263 | 162.8 | 10.5 s, **6.5%** (43,807 calls) | 75.8 s, 46.6% (44,265 builds) | 76.0 s, 46.7% (51,153) | 151.8 s, **93.3%** | 0.2% |

Search by region radius: masses4_N5 below 1e-6 10.0 s (5.7%), 1e-6 and above 9.0 s (5.1%); masses5_N4 5.2 s (3.2%) and 5.3 s (3.3%).

Case-2 work, which sits inside the search (same run):

| problem | rank-1 answered | rank-1 refused (attempt only) | walk (`pivot_facet`) | walk share of search |
|---|---|---|---|---:|
| masses4_N5 | 763,406 calls, 9.82 s, 5.6% of solve | 2,329 calls, 3 ms | 2,329 calls, 2.92 s, **1.7%** of solve | 15% |
| masses5_N4 | 730,462 calls, 7.50 s, 4.6% | 997 calls, 51 ms | 997 calls, 0.06 s, **0.04%** | 0.6% |

## Table 2: Case-2 walk by class (lp_census)

Census run: masses4_N5 solve 114.1 s, masses5_N4 solve 164.6 s. Time is without census work. Classes are the vanishing-row classes of table 3n; they are mapped to refusal reasons by call count against table 3w (the counts agree exactly, see below).

| problem | refusal reason | walk calls | us/call | ms | share of the walk | share of solve |
|---|---|---:|---:|---:|---:|---:|
| masses4_N5 | 1 (multi-row: 2 z rows 788, 3 or more rows 1,446) | 2,234 | 35 to 44 | 91 | 5.6% | 0.08% |
| masses4_N5 | 3, with 7, 8, 10 (not separable) | 32 | 149 to 449 | 6 | 0.4% | 0.01% |
| masses4_N5 | 4 (one slack row, nonzero pivot) | 59 | 25,814 | 1,523 | **94.0%** | **1.33%** |
| masses4_N5 | 5, 6, 9 | 0 | | 0 | | |
| masses5_N4 | 1 (2 z rows 476, 3 or more rows 459) | 935 | 41 to 47 | 41 | 29.8% | 0.02% |
| masses5_N4 | 3, with 7, 8, 10 (not separable) | 61 | 259 to 2,339 | 97 | 70.2% | 0.06% |
| masses5_N4 | 4, 5, 6, 9 | 0 | | 0 | | |
| masses4_N5 | all | 2,325 | 697 | 1,621 | | 1.4% |
| masses5_N4 | all | 996 | 138 | 138 | | 0.08% |

How the mapping was made (table 3w, refused calls by reason): masses4_N5 reason 1: 2,234, reason 3: 26, reason 4: 59, reasons 5, 6, 9: 0, remaining 6 calls in reasons 7, 8, 10 (table 3w does not print those columns). Class counts: multi-row 788 + 1,446 = 2,234, nonzero pivot 59, zero pivot 5 + pivot in gap 27 = 32 = 26 + 6. masses5_N4: reason 1: 935, reason 3: 21, reasons 4, 5, 6, 9: 0, remaining 40 in 7, 8, 10; class counts multi-row 476 + 459 = 935, zero pivot 39 + pivot in gap 22 = 61 = 21 + 40.

In the walk, DAQP is 72% of the reason-4 class time on masses4_N5 and the Chebyshev LPs 12%; on masses5_N4 the Chebyshev LPs are 39% to 43% of the class time of the zero-pivot and pivot-in-gap classes.

## What main does not give

* **Walk time per refusal reason.** Main has the reason only as a call count (`PG_BASE + 48 + r`, table 3w, which prints reasons 0 to 6 and 9) and the walk time only by vanishing-row class (table 3n). The per-reason walk time table (3r) and the kept reason are in commit 4dd7d70 and b450e5f on `big-cost` and `mplcp-r3-diag`, not on main. Reasons 7, 8 and 10 therefore cannot be separated from reason 3 in time, and not even in count in the printed table.
* **Walks that found no region (empty exit) and walks that found only known regions.** No per-walk counter. Closest: table 3b "all seen (slow)" is the share of adjacent calls with candidates whose candidates were all known, 3% (masses4_N5) and 2% (masses5_N4); it counts the whole slow path, not the walk alone. Table 3c "empty facet" is a ratio of Chebyshev LPs (201%, 104%), not a count of walks.

## Comparison with run fr3 (`mplcp_facet_census.md`, before layer 1 and the reason-3 fix)

* Reason 5 was 56% (masses4_N5) and 60% (masses5_N4) of the search: it is now 0 calls on both problems. Reason 3 was 27% and 4% of the search: it is now at most 0.1% and 0.6% (reasons 3, 7, 8, 10 together, 6 ms and 97 ms).
* The whole walk is now 1.7% and 0.04% of the solve (15% and 0.6% of the search), and the search is 10.9% and 6.5% of the solve, against 35% and 23% in `mplcp_profile_05e7aee.md`; region build is now 88.6% and 93.3%.
* What is left of the walk: reason 4 on masses4_N5 (59 calls of 25.8 ms, 1.3% of the solve, DAQP) and about 0.1% on masses5_N4. Rank-1 answered calls (5.6% and 4.6% of the solve) cost more than the whole walk.

## Runs

* Sources: `git archive 6a44485:ppopt_rs | tar -x -m` into `~/rpopt/census-6a4/src` on Negishi. Scripts: `bench/census_6a4/build.sbatch`, `task.sbatch`. Raw outputs: `bench/census_6a4/raw/` (census tables as `*_census.md`, split JSON as `*_split.json`, node and load as `*.node`).
* Build job 46008137 (`c6_build`, singleton, node a120, 1 min 35 s, peak 0.9 GB), `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/census-6a4` (deleted at the end). Binaries `~/rpopt/census-6a4/bins/{lp_census,profile_split_rs}`.
* Census array 46008138, tasks 0 (masses4_N5, node a272, 2 min, load 91 to 96) and 1 (masses5_N4, node a272, 2 min 49 s, peak 0.85 GB), `-c 2 --mem=3900M`.
* Split array 46008139, task 2 (masses4_N5, node a271, 3 min 1 s, load 92 to 81) and task 3 (masses5_N4, node a272, 2 min 48 s, load 91), 1 CPU, 1900 MB. Outputs in `~/rpopt/census-6a4/out/`.
* The census solve of masses4_N5 (114 s) is faster than the split solve (175 s) in the same gate profile on loaded nodes (load about 90 of 128 cores); the time shares are within each run and the two runs are not compared in seconds.
