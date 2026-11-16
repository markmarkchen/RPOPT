# mplcp perf-box: removing low-level overhead from the box chain (flame items 1, 2, 6, 7)

Base main `c537117`, change `perf-box` (note: `docs/review/changes/perf-box.md`). All on Negishi, serial, 1-CPU tasks, binaries
built with the `profiling` profile (release optimisation plus line tables; md5 `region_hash` base `2cdd5ccc...`, new `05671c4b...`).
Work directory `/scratch/negishi/hsuhsing/pbwork` (home quota was full); raw callgrind self reports and timing files are in
`mplcp_perf_box_raw/`.

## Answer

1. **Results are unchanged: the same floating-point operations in the same order by construction, and `region_hash` equal at 1e-9.** `region_hash` (region count, facet rows, hash of active sets and rows with floats at 1e-9, sorted
   sets hash) is equal on 161 of 161 problems: the 157-problem set and `rand_t20_x5_m15_s0`, `rand_t20_x5_m20_s0`,
   `rand_t30_x5_m15_s0`, `rand_t30_x5_m20_s0` (the 20 and 30 parameter set, where the box cut is on).
2. **Instructions fall 9.2% (`pop_021`) and 17.8% (`rand_t8_x5_m20_s1`)**, almost all inside `box_chain_cut`.
3. **Time falls 3% to 11% on the 7 to 12 parameter problems** (medians over 5 paired tasks, A/A 1.00), and not at all on 2 to 4
   parameters, where the chain is not used.
4. **Item 6 (DAQP) did not pay and was dropped** (+0.7% Ir when tried).

## Callgrind (one solve each, `flame_solve mplcp`, valgrind 3.22)

| problem | base Ir | new Ir | change | `box_chain_cut` incl. base | new | change |
|:--|--:|--:|--:|--:|--:|--:|
| pop_021 | 816,455,048 | 741,695,216 | -9.16% | 302.5 M | 236.8 M | -21.7% |
| rand_t8_x5_m20_s1 | 12,689,437,177 | 10,432,693,649 | -17.78% | 5,388.0 M | 3,261.5 M | -39.5% |

(The base totals agree with `mplcp_flame.md`, 816 M and 12,640 M; the second differs by 0.4% because that report was built from
cc65f45.)

Per item, as the change in self instructions of the function that holds it (all fragments summed; the two problems):

| item | what | pop_021 | rand_t8_x5_m20_s1 |
|:--|:--|--:|--:|
| 1 | `box_chain_cut` self (rank-one update loops, ratio test, `optimise` inlined) | -59.5 M | -2,013.8 M |
| 2 | allocator (`malloc`, `free`, `realloc`, `calloc`, `_int_*`) in the whole program | -9.6 M | -135.0 M |
| 7 | `fill_r` self | -0.9 M | -17.9 M |
| 7 | `init_state` self | -0.4 M | -18.4 M |
| 7 | `fill_w` self | +0.2 M | +3.8 M |
| 7 | `Lu::new` + `Lu::solve` to `new_with` + `solve_into` | -0.4 M | -0.8 M |
| 6 | DAQP (`Daqp::run`, `ldl_add`) | 0 | 0 (the tried change gave +72 M, reverted) |

Allocator share of the program: 9.1% to 8.7% (`pop_021`), 7.6% to 8.0% (`rand`, because the total shrank more).
Item 1 carries 80% to 90% of the gain. `index.rs` fragments fell from 4.5% / 5.5% to 1.2% / 1.6% of the total and `cmp.rs`
fragments from 3.7% / 4.5% to under 1%; the updates now show as `zip.rs` iterator code (9.4% / 6.2%), which is the real work.
Items 2 and 7 together are about 1.5% of the instructions on `pop_021` and 1.5% on `rand` (the report estimated 3% to 5%): the
per-call allocations were cheaper than their share in `_int_malloc` and `_int_free` suggested, because most of those calls come
from elsewhere (`adjacent`, `facet_polytope`, items 3 and 4).

## Hash gate

| set | problems | equal |
|:--|--:|--:|
| 157-problem set (`layer1/gate8` manifest) | 157 | 157 |
| 20 and 30 parameter set | 4 | 4 |

Tasks `46014106` (and `46014817` for 15 tasks that died on node a285 with a missing-file error from the home filesystem and were rerun elsewhere).
The compared line is `regions R facet_rows F hash H sets S` of `mplcp`, from the default scale (1e-9, float values included).

## Paired serial timing (`solve_s` of `region_hash`)

One task per (problem, alternation); each task runs base, new and base again (A/A) in shuffled order; 5 alternations; 5 solves
per binary inside a task for the short problems (`pop_021`, `pop_001`, `pop_040`, `masses3_N3`, `rand_t4`), 1 for the others.
Ratios are computed inside a task, then the median is taken over the tasks. Node loads were 10 to 113 at start (busy cluster);
16 tasks that landed on a285 at load 60 to 98 were discarded and rerun on other nodes.

| problem | parameters | base s | new/base median | range | A/A median | A/A range |
|:--|--:|--:|--:|:--|--:|:--|
| rand_t8_x5_m20_s1 | 8 | 1.488 | 0.919 | 0.887 to 0.960 | 1.003 | 0.998 to 1.056 |
| rand_t10_x6_m18_s0 | 10 | 2.816 | 0.917 | 0.916 to 1.742 | 1.003 | 0.997 to 2.364 |
| rand_t12_x5_m20_s0 | 12 | 1.709 | 0.892 | 0.833 to 0.897 | 1.001 | 0.952 to 1.024 |
| pop_017 | 7 | 0.473 | 0.966 | 0.964 to 0.970 | 0.996 | 0.996 to 1.006 |
| pop_021 | 7 | 0.098 | 0.969 | 0.959 to 0.969 | 1.000 | 1.000 to 1.000 |
| masses4_N3 | 8 | 1.753 | 0.952 | 0.812 to 0.992 | 1.019 | 0.836 to 1.140 |
| masses3_N3 | 6 | 0.165 | 0.976 | 0.976 to 0.979 | 1.000 | 1.000 to 1.000 |
| pop_001 | 3 | 0.261 | 0.988 | 0.973 to 2.354 | 1.000 | 0.996 to 2.426 |
| pop_040 | 3 | 0.134 | 0.993 | 0.985 to 1.000 | 1.000 | 1.000 to 1.008 |
| rand_t4_x5_m20_s0 | 4 | 0.027 | 1.000 | 1.000 to 1.000 | 1.000 | 1.000 to 1.000 |

Reading: the 8 to 12 parameter random problems gain 8% to 11%, `pop_017` and `pop_021` 3%, `masses4_N3` 5% (A/A 1.019, so only
about 3% is resolvable), 6 parameters 2.4%. The 3 and 4 parameter problems do not use the chain: 0.99 to 1.00. The outliers (2.4,
1.74) are single tasks hit by a neighbour job on the node and appear in the A/A column too. `solve_s` has 3 decimals, so
`pop_021` resolves 1%. The time gain is smaller than the Ir gain for `rand_t8` (0.919 against 0.822 in total instructions): the removed work was
well predicted, so each instruction removed was worth less than the average one.

## Tests (1-CPU tasks, gate profile build of the same tree)

| binary | filter | result |
|:--|:--|:--|
| `box_cut` | all | 1 passed (3.2 s) |
| `all` | `pdaqp` | 2 passed (1.8 s) |
| lib | `engine_bound` | 1 passed |
| `box_118` | all | its one test is in the slow tier (ignored by default); not run, the hash gate covers the chain |

`cargo check` also passes with `--features radius_split,box118_diag --examples` and `--features lp_census --examples`.

## Item 6: what was tried

`Rows::dot_rows` rewritten as `cols[i..].iter().step_by(stride).zip(cols[j..].iter().step_by(stride))` and the inner loop of
`ldl_add` as a zip over split row slices of L. Callgrind on `rand_t8_x5_m20_s1`: `ldl_add` 370.6 M to 442.8 M (+72 M, +0.7%
of the total), `Daqp::run` self unchanged. Strided access makes a stepped iterator dearer than two checked loads. Reverted; the
DAQP workspace (`DQ_WS`, `Daqp`) is already reused between calls, so there is no per-call rebuild to remove. A gain needs the
Gram products over contiguously stored rows (a layout change), left for the DAQP owner.

## Limits

- Ir is not time; the time table is the arbiter. Nodes were loaded, so effects below about 3% on a problem are unresolved.
- One callgrind solve per problem, two problems.
- Not covered: items 3, 4, 5 of the flame report (other owners).
