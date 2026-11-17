# mplcp redesign, stage 1: one basis interface for every reader of the tableau

Branch `qr-stage1` on main `a6a7e48`. Final code commit `97b64d8` (change note: `docs/review/changes/qr-stage1.md`). No behaviour change: region hashes, sorted active sets and
walk_scale outputs are identical to main; the interface costs 0.4 to 0.9 percent in instructions and nothing measurable in time.

## Verdict: pass (gates 1 to 4)

| gate | result |
|---|---|
| 1. `region_hash` identical (hash, sets hash, region count, facet rows, sorted sets files, counters) | 157 of 157 problems identical (1,237,982 regions in all), default 1e-9 row rounding |
| 1. walk_scale variants identical (sets, counters) | 50 of 50: 30 `row:<f>:<s>` row-scaled variants, 10 `theta`/`budget1`, 10 `base`, on masses3_N6, masses4_N3, masses5_N3, pop_005, rand_t12_x5_m15_s0 (the list is `~/rpopt/facetpair/ws50.txt`; it holds 30 row-scaled variants, not 38) |
| 2. timing core, 18 problems, paired, shuffled, with A/A | median ratio over problems 1.0009 (A/A 1.0000), geometric mean 1.0016; 17 of 18 problems inside their A/A range; the one outside (rand_t5_x5_m20_s0, 0.990) is faster |
| 3. targeted tests | 6 of 6 pass: lib `mplcp` (12 passed, 1 ignored `error_cost`, includes the decide tests), `mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows`, `mplcp_tableau_law`, `mplcp_undecided` |
| 4. `cargo check --lib --tests --examples` | passes for the default build, `--features lp_census` and `--features radius_split` (laptop) |

## Timing (release, fat LTO, 1-CPU tasks, binary `q1e` = `97b64d8` against main `a6a7e48`)

Per (problem, alternation) task: q1e and main (and a second copy of main, `main2`, for the A/A pair) in shuffled order on one node; ratio inside the task, median over the
problem's tasks. Problems over 5 s: one task per (problem, alternation, pair), 2 solves; pop_002 and pop_033 with 4800M and 11000M. Sub-second problems repeat inside the task
(masses2_N8 and rand_t4/t5 5 times, rand_t8 3 times). The A/A tasks of the first round (same main binaries) are reused beside the A/B tasks of q1e; masses4_N4, masses5_N3,
rand_t8 and rand_t5 got 7 more alternations each (AB and AA in the same rerun) because the first 5 were outside their A/A range on noisy nodes (load 60 to 110 on a420, a423, a436).

| problem | main solve (s) | alts A/B | A/B median | A/B range | alts A/A | A/A median | A/A range | A/B median inside A/A range |
|---|---|---|---|---|---|---|---|---|
| di_N25 | 0.00 | 5 | 1.000 | 1.000 to 1.000 | 5 | 1.000 | 0.007 to 1.000 | yes |
| masses2_N8 | 0.15 | 7 | 1.007 | 0.993 to 1.020 | 7 | 1.000 | 1.000 to 1.013 | yes |
| masses3_N6 | 10.68 | 5 | 0.998 | 0.841 to 1.274 | 5 | 1.002 | 0.995 to 1.022 | yes |
| masses3_N7 | 22.80 | 5 | 0.982 | 0.927 to 1.079 | 5 | 0.994 | 0.977 to 1.020 | yes |
| masses4_N3 | 1.56 | 5 | 1.004 | 0.502 to 2.033 | 5 | 1.015 | 0.976 to 1.102 | yes |
| masses4_N4 | 15.91 | 12 | 1.002 | 0.910 to 1.015 | 12 | 0.999 | 0.973 to 1.032 | yes |
| masses4_N5 | 142.12 | 5 | 1.000 | 0.998 to 1.002 | 5 | 1.003 | 0.980 to 1.020 | yes |
| masses5_N3 | 7.55 | 12 | 1.017 | 0.934 to 1.312 | 12 | 0.989 | 0.888 to 1.075 | yes |
| masses5_N4 | 147.05 | 5 | 1.009 | 1.004 to 1.011 | 5 | 1.016 | 0.984 to 1.018 | yes |
| pop_002 | 67.59 | 5 | 0.994 | 0.991 to 1.011 | 5 | 1.001 | 0.992 to 1.003 | yes |
| pop_005 | 2.01 | 7 | 1.009 | 0.962 to 1.075 | 7 | 0.980 | 0.939 to 1.062 | yes |
| pop_033 | 246.38 | 3 | 0.982 | 0.973 to 1.005 | 3 | 0.992 | 0.980 to 1.033 | yes |
| rand_t12_x5_m20_s0 | 1.58 | 7 | 1.015 | 1.001 to 1.058 | 7 | 0.997 | 0.991 to 1.017 | yes |
| rand_t16_x5_m15_s0 | 0.64 | 5 | 1.008 | 0.998 to 1.999 | 5 | 0.980 | 0.972 to 1.013 | yes |
| rand_t4_x5_m20_s0 | 0.03 | 7 | 1.000 | 0.933 to 1.036 | 7 | 1.000 | 0.933 to 1.000 | yes |
| rand_t5_x5_m20_s0 | 0.10 | 14 | 0.990 | 0.980 to 1.000 | 14 | 1.000 | 0.991 to 1.010 | NO |
| rand_t8_x5_m20_s0 | 0.53 | 12 | 1.012 | 1.002 to 2.128 | 12 | 1.006 | 0.966 to 1.158 | yes |
| sys3x2_N5 | 0.02 | 7 | 1.000 | 1.000 to 1.000 | 7 | 1.000 | 0.957 to 1.045 | yes |

median over problems: A/B 1.0009, A/A 1.0000; geometric mean A/B 1.0016; problems with A/B median outside A/A range: 1 of 18

- di_N25 solves in under a millisecond: its ratios carry no information (the 0.007 in its A/A range is one noisy sample). sys3x2_N5 and rand_t4 are 20 and 30 ms.
- Nodes are recorded per task in `out_time_q1e/*.time` (first line: node and load average); the busiest nodes ran at load 60 to 120, which is where the wide ranges come from
  (masses4_N3 0.50 to 2.03, rand_t8 1.00 to 2.13).

## Instruction counts (callgrind, release binaries, deterministic)

Timing at 1 to 2 percent is below the noise of the shared nodes, so each iteration was judged by instruction counts with `valgrind --tool=callgrind` on three problems (1-CPU tasks,
`bench/qr_stage1/cg_task.sh`, `cgdiff.py` lists the functions that changed).

| build | what changed | rand_t5 | masses2_N8 | rand_t8 |
|---|---|---|---|---|
| main `a6a7e48` | | 849.4 M | 1167.5 M | 3692.7 M |
| q1 `7915793` (first version; timing median 1.020, 8 of 18 outside A/A) | interface as written | not counted | not counted | not counted |
| q1b `6a75f9d` | law row bound as a slice outside the element loops (timing median 1.015) | +3.2% | +7.3% | +3.2% |
| q1c `d8787eb` | settled path of `entry`, `law_entry`, `law_row` forced inline | +1.7% | +3.8% | +2.0% |
| q1d `7e46008` | `law_row(i, buf)` returns a slice (the `Cow` cost 12 instructions per row) | +1.5% | +3.3% | +1.8% |
| q1e `97b64d8` | `vanish_row` takes the law row; `entry_settled` in `adjacent`, `rank1_*` and `decide::dependency` | +0.4% | +0.9% | +0.5% |

What the first version cost: `Tab::tv` and `Basis::law_row` no longer inlined (a call per row in `adjacent`, 52 M of 84 M extra instructions on masses2_N8), a `Cow` match per element,
and the pending-pivot test in every entry read of `adjacent` and `rank1`. The remaining +10 M in `adjacent` (masses2_N8) is the pending-pivot test of `law_row` and the caller buffer.

## Remote paths and jobs (Negishi)

Work dir `/scratch/negishi/hsuhsing/qr-stage1/`: sources `src-main`, `src-q1`, `src-q1b`, `src-q1c`, `src-q1d`, `src-q1e`; binaries `bin/<tag>/{gate,release,tests}`; outputs
`out_sets/<tag>/`, `out_ws/<tag>/`, `out_time*/`, `out_test*/`, `out_cg/`; scripts and manifests beside them (copies in `bench/qr_stage1/`). Builds in node-local `/tmp`
(`q1_build.sh`, job name `q1_build`, singleton), `timeout 20m`.

| step | jobs |
|---|---|
| builds | main 46043248; q1 46043247; q1b 46045508; q1c 46047955; q1d 46048042; q1e 46048982 |
| first round (q1): sets, walk_scale, tests, timing | 46043949, 46043950, 46043730, 46043951 to 46043953 |
| q1b | sets 46045743, walk_scale 46045744, tests 46045745, timing 46045746 to 46045748 |
| callgrind | 46047856, 46048017, 46048808, 46049436 |
| final gate (q1e): sets, walk_scale, tests, timing | 46049662, 46049663, 46049664, 46049665 to 46049667; rerun 46050747, 46050791 |

Comparison: `python3 bench/qr_stage1/cmp_sets.py <res dir>` (hash line fields, sets files byte for byte, and the whole output after removing the timers); timing:
`python3 bench/qr_stage1/an_time.py <out_time dir>`.

## Not routed through the interface

See section 4 of the change note: tableau construction and pivoting (`tableau_for`, the walk's own `flush`/`defer_pivot` of its concrete work tableau, `Tab::pivoted`),
`snap_noise`, the layer 1 error estimates inside `mplcp_decide.rs` (behind `local_error`, `pair_error`, `measure_and_error` for callers), the decide unit tests, `lex_lemke`, and the
census-only `rank1_census` (reads the walk's concrete work tableau).
