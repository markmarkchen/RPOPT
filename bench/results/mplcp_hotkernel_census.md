# mplcp hot-kernel census: instruction-level attribution on the 54 losers of goal status 8

Measurement only, no solver change. Base: main `2c238728` (goal status 8 sources), profiling build of `solve_cg` (release flags, fat LTO, `target-cpu=native`, `debug = line-tables-only`), Negishi (AMD EPYC 7763), 1-CPU callgrind tasks. A problem is a loser when mplcp's ratio to the fastest complete solver is above 0.7; goal status 8 lists 54.

## Summary

1. **Coverage.** 49 of the 54 losers were run under callgrind (A 6 of 6, B 31 of 31, C 5 of 5, D 7 of 12); the other 5 (masses4_N4, rand_t10_x6_m24_s0, pop_028, pop_091, pop_032) take more than 6 s per solve (a task over 10 minutes) and are described by their existing `degen_profile` class shares, section 9. Winners were not re-run: their instruction and area numbers come from the goal-status-7 reprofile tables, whose code is unchanged.
2. **The loops are in a few kernels, and library code hides them.** After folding inlined standard-library lines into the source line that called them, 68% to 76% of an average solve sits in spots with a proposed restructuring (section 6); the rest (a median of 25%) is a long tail where no spot exceeds 1.5% of the solve. In the box chain, 62% of `box_chain_cut`'s instructions on pop_021 are inlined library or callee code charged to the calling `boxlp.rs` line (section 3).
3. **Largest kernels per group (median share of the solve, spots listed in section 5):**
   - A, vertex clip (4 to 5 parameters): clip_body<N> mplcp_build.rs:1414-1417 11.9% (CL3); clip_body<N> mplcp_build.rs:1435-1438 6.7% (CL5); algorithms::mplcp::build::c~ mplcp_build.rs:1271-1284 4.1% (CL7); clip_body<N> mplcp_build.rs:1507-1514 3.7% (CL6); clip_body<N> mplcp_build.rs:1425-1432 3.3% (CL3)
   - B, box chain plus LP engine (6 to 12 parameters): price<N> lp_rev.rs:326-332 7.7% (LP1); dotn<N> lp_rev.rs:281-283 7.7% (LP1); optimise boxlp.rs:800-811 4.7% (BX1); dot linalg.rs:275-276 4.2% (BX4); optimise boxlp.rs:858-861 3.7% (BX2)
   - C, LP-path builds: dotn<N> lp_rev.rs:281-283 10.8% (LP1); price<N> lp_rev.rs:326-332 8.4% (LP1); dot linalg.rs:275-276 4.6% (BR1); pivot<N> lp_rev.rs:637-646 4.0% (LP2); linalg::min_eigenvalue_sym linalg.rs:604-607 2.6% (SETUP1)
   - D, masses and large: price<N> lp_rev.rs:326-332 11.3% (LP1); dotn<N> lp_rev.rs:281-283 9.8% (LP1); optimise boxlp.rs:858-861 4.6% (BX2); optimise boxlp.rs:800-811 4.5% (BX1); dot linalg.rs:275-276 2.9% (BX4)
4. **Ceilings (ESTIMATES: share times an assumed cut of that spot, section 6).** If every proposed restructuring reached its assumed cut, the instructions fall by the median per group of:
   A 27.7%, B 30.6%, C 30.8%, D 30.5% (computed with BX1 at 35%; with BX1 at the 10% its corrected exactness argument allows, section 6, B and D are about 1.2 points lower: B 29.4%, D 29.4%). The LP-engine share (LP1, LP2) is shared code, and the review estimates that cutting it raises mplcp's ratio (section 10). Needed time cut to reach 0.7, median per group: A 17.2%, B 13.9%, C 10.5%, D 18.6%. The needed time cut is the one of goal status 8's table. The ceilings are larger than the needed cuts only if every fix reaches its assumed cut at once; for scale, column-major alone cut pop_021's instructions by 7.8% (`mplcp_chain_colmajor.md`).
5. **Against the winner** (section 8): mplcp retires fewer instructions than the winner on 35 of 42 problems with a winner table (median instruction ratio 0.879), so the loss against the 0.7 bar is not a general instruction deficit. Areas where mplcp executes more than the winner, ranked by the median excess in % of the winner's instructions: box chain +18.43%, search stack (mplcp) / search (winner) +8.85%, region build +2.92%, linear algebra +0.66%, copy +0.59% (section 8; the neighbour search as a whole is below the winner's, the mplcp-only box chain and LP engine being the winners' pdaqp/combinatorial search replaced). Group D has no winner table (the winners' goal-status-7 solves were over 3 s).

## 1. Method

- **Run:** `valgrind --tool=callgrind --dump-instr=yes --collect-jumps=yes --branch-sim=yes --toggle-collect=solve_cg::run_solve` on `solve_cg mplcp <n> <problem>`, n solves chosen so one task stays near 1 s of native time (1 to 20); the slowest task (pop_007, 2.8 s native) took 2 min 35 s. Branch simulation gives conditional branches and mispredicts per instruction; `--collect-jumps` gives taken and executed counts per branch (a backward branch with taken/executed = 1 - 1/T is a loop of about T iterations). Positions are stored uncompressed (`--compress-pos=no`).
- **Attribution** (`reduce.py`): every executed instruction address is mapped with `addr2line -a -i -f -C -e <binary>` to its inline chain and charged to the innermost frame whose file is under `ppopt_rs/src`; the next frame outward is kept as the caller. Instructions with no such frame (libc `malloc`, `memcpy`, `hashbrown` instances that were not inlined) are charged to their function as `[lib]`. The count of unmapped instructions is 0 on every problem.
- **Hot spot** = a run of source lines of one function (inlined functions are their own function) with gaps of at most 2 lines and at most 30 lines per run, clustered over all problems so the same loop has the same id everywhere. Const-generic instances (`clip_body<4>`, `<5>`; `dotn<7>`, `<8>`) are one spot. Share of the solve = its self instructions (inline library code included) over the solve's total.
- **Loop shape columns:** `trip` = executed/(executed - taken) of the backward branch with most taken jumps in the spot (an ESTIMATE of the innermost trip count; blank when no backward branch has taken < executed); `exec/call` = executions of the spot's hottest instruction per call of its enclosing non-inlined function (iterations of all enclosing loops); `misp` = simulated conditional mispredicts over conditional branches in the spot; `inl` = share of the spot's instructions that are inlined library or callee code. `M` = mplcp-only function, `S` = the function also appears in a winner's callgrind table (shared code).
- **Bound tag** (skill section 1): from counters, not from latency measurements. `data-dep. branches` when the spot's mispredict rate is at least 4% and its share of all mispredicts is at least half its instruction share; `allocation`, `hashing`, `memory (copy)` by function; else `instruction count` (goal-status-7 IPC is 2.5 to 2.9 on these solves, so fewer instructions is the lever; whether a dependent add chain limits a spot is stated in its restructuring).
- **Skill sections** next to each suggestion are those of `rust-code-optimization`: 1 profile, 2 data types and layout, 3 memory allocation, 4 hot kernels (bounds checks, branch-free selects, compile-time sizes, hoisting), 5 SIMD without reassociation, 7 compiler settings. Every restructuring keeps each output bit: lanes or passes change, the per-element operation order does not (no FMA, no reassociation). None is implemented here; each needs the usual gate (region_hash, walk).

## 2. Scope and data

| problem | group | params | GS8 ratio | winner | regions | mplcp ms (GS7) | solves | Minstr / solve | winner table |
|---|---|---:|---:|---|---:|---:|---:|---:|---|
| pop_081 | C | 6 | 0.840 | parametric_daqp | 4 | 0.06 | 20 | 0.5 | yes |
| pop_014 | A | 4 | 1.018 | parametric_daqp | 19 | 0.43 | 20 | 3.1 | yes |
| pop_054 | C | 7 | 0.715 | combinatorial_graph | 20 | 1.06 | 20 | 8.1 | yes |
| pop_059 | A | 4 | 0.996 | parametric_daqp | 52 | 1.21 | 20 | 8.6 | yes |
| pop_009 | A | 4 | 0.968 | parametric_daqp | 63 | 1.7 | 20 | 12.1 | yes |
| pop_069 | B | 8 | 0.832 | combinatorial_graph | 26 | 3.08 | 20 | 26.6 | yes |
| pop_068 | C | 7 | 0.759 | parametric_daqp | 86 | 4.29 | 20 | 33.8 | yes |
| pop_075 | A | 5 | 0.751 | graph | 119 | 4.38 | 20 | 29.6 | yes |
| pop_085 | C | 7 | 0.798 | combinatorial_graph | 121 | 5.75 | 20 | 45.4 | yes |
| pop_010 | B | 8 | 1.002 | combinatorial_graph | 36 | 6.84 | 20 | 47.4 | yes |
| pop_004 | C | 7 | 0.782 | parametric_daqp | 247 | 11.65 | 20 | 93.9 | yes |
| masses3_N2 | B | 6 | 0.813 | graph | 169 | 16.1 | 20 | 130.7 | yes |
| pop_030 | B | 7 | 0.741 | graph | 286 | 17.93 | 20 | 149.4 | yes |
| pop_080 | B | 7 | 0.854 | graph | 273 | 19.46 | 20 | 157.9 | yes |
| pop_011 | B | 6 | 0.807 | graph | 397 | 20.49 | 20 | 154.1 | yes |
| pop_084 | B | 6 | 0.795 | parametric_daqp | 665 | 33.58 | 20 | 255.3 | yes |
| pop_098 | B | 8 | 0.864 | parametric_daqp | 269 | 36.73 | 20 | 312.5 | yes |
| pop_012 | A | 5 | 0.751 | graph | 1047 | 55.71 | 17 | 409.2 | yes |
| pop_016 | B | 8 | 0.847 | combinatorial_graph | 384 | 56.35 | 17 | 475.5 | yes |
| masses4_N2 | B | 8 | 0.804 | combinatorial | 327 | 69.14 | 14 | 595.9 | yes |
| pop_090 | B | 8 | 0.866 | combinatorial_graph | 438 | 70.59 | 14 | 617.3 | yes |
| pop_021 | B | 7 | 1.016 | combinatorial_graph | 679 | 80.96 | 12 | 619.6 | yes |
| pop_065 | B | 7 | 0.849 | combinatorial_graph | 1089 | 122.01 | 8 | 1012.5 | yes |
| rand_t6_x5_m20_s0 | B | 6 | 0.777 | graph | 1774 | 134.03 | 7 | 1104.8 | yes |
| masses3_N3 | B | 6 | 0.748 | graph | 955 | 139.05 | 7 | 1196.7 | yes |
| masses5_N2 | B | 10 | 0.752 | combinatorial | 373 | 141.88 | 7 | 1297.2 | yes |
| pop_053 | B | 6 | 0.819 | graph | 2441 | 195.15 | 5 | 1494.2 | yes |
| pop_027 | B | 8 | 0.844 | parametric_daqp | 1472 | 253.53 | 3 | 2242.3 | yes |
| pop_017 | B | 6 | 0.854 | parametric_daqp | 4142 | 399.47 | 2 | 3164.8 | yes |
| rand_t6_x5_m20_s1 | B | 6 | 0.787 | combinatorial_graph | 5063 | 444.84 | 2 | 3383.1 | yes |
| rand_t8_x5_m20_s0 | B | 8 | 0.705 | parametric_daqp | 4111 | 490.79 | 2 | 3887.9 | yes |
| pop_025 | B | 6 | 0.809 | parametric_daqp | 5441 | 602.44 | 1 | 4939.4 | yes |
| pop_086 | B | 7 | 0.906 | parametric_daqp | 3625 | 676.46 | 1 | 5491.1 | yes |
| pop_083 | A | 5 | 0.733 | parametric_daqp | 13266 | 943.77 | 1 | 7049.9 | yes |
| pop_049 | B | 6 | 0.797 | graph | 9341 | 1114.01 | 1 | 9089.0 | yes |
| rand_t8_x6_m18_s0 | B | 8 | 0.825 | combinatorial_graph | 9378 | 1155.76 | 1 | 9027.2 | yes |
| masses4_N3 | B | 8 | 0.839 | combinatorial | 2954 | 1230.57 | 1 | 10985.8 | yes |
| rand_t8_x5_m20_s1 | B | 8 | 0.840 | combinatorial_graph | 8737 | 1303.56 | 1 | 10478.9 | yes |
| pop_005 | B | 7 | 0.722 | graph | 10289 | 1786.33 | 1 | 15841.5 | yes |
| rand_t6_x6_m24_s0 | B | 6 | 0.779 | parametric_daqp | 17134 | 1824.25 | 1 | 14674.9 | yes |
| pop_076 | B | 8 | 0.802 | combinatorial | 15008 | 2013.78 | 1 | 16314.7 | yes |
| pop_037 | B | 7 | 0.813 | parametric_daqp | 18615 | 2318.29 | 1 | 18145.6 | yes |
| rand_t10_x6_m18_s0 | D | 10 | 0.722 | parametric_daqp | 15312 | 2346.74 | 1 | 19933.9 | no |
| pop_007 | D | 8 | 0.860 | parametric_daqp | 12235 | 2810.64 | 1 | 24695.9 | no |
| rand_t10_x5_m20_s1 | D | 10 | 0.878 | combinatorial_graph | 14849 | 3228.15 | 1 | 26024.4 | no |
| pop_097 | D | 7 | 0.883 | parametric_daqp | 20574 | 4806.51 | 1 | 41706.0 | no |
| rand_t8_x6_m24_s0 | D | 8 | 0.837 | combinatorial_graph | 32476 | 5173.39 | 1 | 46097.6 | no |
| masses5_N3 | D | 10 | 0.895 | combinatorial | 5273 | 5201.95 | 1 | 47595.7 | no |
| pop_061 | D | 8 | 0.796 | parametric_daqp | 33587 | 5331.57 | 1 | 45686.2 | no |
| masses4_N4 | D | 8 | 0.742 | combinatorial | 16342 | 10450.01 | not run |  |  |
| rand_t10_x6_m24_s0 | D | 10 | 0.771 | parametric_daqp | 71221 | 16398.39 | not run |  |  |
| pop_028 | D | 8 | 0.820 | parametric_daqp | 82118 | 21492.38 | not run |  |  |
| pop_091 | D | 7 | 0.720 | parametric_daqp | 145023 | 27057.32 | not run |  |  |
| pop_032 | D | 8 | 0.741 | parametric_daqp | 178950 | 45993.14 | not run |  |  |

## 3. Attribution check on pop_021

Reference (`mplcp_chain_colmajor.md`, main `8a583f20`, before column-major, via `bench/chain_colmajor/attr.py`): `box_chain_cut` self 227.9 M per solve of 719 M, of which 85.6 M on `boxlp.rs` lines and 142.3 M (62%) on inlined library lines; rank-one update of R about 87 M, ratio test about 28 M, slack pass about 22 M.

```
box_chain_cut self per solve (function level): 166.3 M of 619.6 M (26.8%)
total on boxlp.rs lines: own 62.8 M, library/inlined-callee code 103.4 M; not charged to a boxlp.rs line 0.0 M
fill_r, setup, certify             own   12.3 M + library   38.6 M =   50.9 M
ratio test (cand pass + tests)     own   17.1 M + library   17.3 M =   34.5 M
slacks, column li, cv              own    1.2 M + library    4.2 M =    5.4 M
rank-one update of R               own   17.1 M + library   19.1 M =   36.3 M
W and y                            own   14.4 M + library   16.6 M =   31.0 M
after the pivot                    own    0.7 M + library    7.5 M =    8.2 M
```

The census reproduces the structure after column-major, roughly: the library-inlined share is again 62% (103 M of 166 M), the rank-one update fell from about 87 M to 36 M (column-major, the change under test), the slack pass from 22 M to 5 M, and the ratio test is 34 M (28 M before; line numbers moved). The total fell from 719 M (GS7 hardware counters) to 620 M with clip-fast and nbr-stack. Here the library code is charged to the calling `boxlp.rs` line through the inline chain (the earlier note charged it to the nearest preceding line in address order); the two attributions agree on the totals per region to within the line shifts.

## 4. Where the solve goes, by area (this census, mplcp)

Median share of mplcp's instructions per group, by the reprofile's areas (`bench/losers_gs7/analyze.py`, first match wins), then the mplcp-only levers of `analyze_all.py` (they overlap the areas). The reprofile's `clip` lever (function `clip_flags`) no longer exists after clip-fast: the clip is `clip_n`/`clip_body`, which the `build_region` lever (`mplcp::build::`) now contains; the last column is the clip alone (spots CL1 to CL7 of section 6).

| group | n | Minstr median | LP engine | box chain | mplcp search stack | region build | DAQP | alloc | copy | hash | linalg | setup | other | lever adjacent | lever rank1+pivot | lever boxchain | lever build_region | clip (CL1-7) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 6 | 21 | 8.2 | 0.2 | 18.3 | 53.9 | 1.7 | 8.8 | 2.1 | 1.2 | 0.1 | 4.6 | 0.1 | 5.6 | 10.8 | 0.0 | 52.0 | 44.6 |
| B | 31 | 1297 | 32.8 | 30.2 | 10.4 | 6.9 | 1.3 | 3.7 | 2.1 | 0.1 | 1.4 | 6.6 | 0.2 | 3.5 | 6.0 | 25.8 | 6.4 | 0.0 |
| C | 5 | 34 | 45.9 | 4.4 | 8.4 | 14.1 | 0.4 | 8.1 | 1.5 | 0.2 | 0.1 | 8.5 | 0.1 | 2.5 | 5.5 | 0.0 | 13.5 | 0.0 |
| D | 7 | 41706 | 35.5 | 28.5 | 9.4 | 4.5 | 2.9 | 2.9 | 2.2 | 0.1 | 1.8 | 8.6 | 0.1 | 1.9 | 6.0 | 26.3 | 4.4 | 0.0 |

Figure (vector): `mplcp_hotkernel_census.pdf`, panel (a) is this table, panel (b) the ranking of section 8.

## 5. Top 25 hot spots per group

Ranked by the group's median share of the solve (inline library code folded in). `med (range)` in % of the solve over the group's losers; `n>3%` = losers of the group with the spot above 3%. `via` = the caller frame when the spot is an inlined helper. Fix ids refer to section 6.

### Group A, vertex clip (4 to 5 parameters) (6 losers run)

| # | spot (file lines, function) | via | med % (range) | n>3% | M/S | trip | exec/call | misp % | inl % | bound | fix (skill sec.) |
|---:|---|---|---:|---:|:--:|---:|---:|---:|---:|---|---|
| 1 | algorithms/mplcp_build.rs:1414-1417 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 11.9 (8.1-16.7) | 6/6 | M | 13 | 1240 | 4.3 | 69 | data-dep. branches | CL3 (sec. 4, 2, 5) |
| 2 | algorithms/mplcp_build.rs:1435-1438 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 6.7 (3.5-10.4) | 6/6 | M |  | 735 | 0.0 | 49 | instruction count | CL5 (sec. 4, 2, 5) |
| 3 | algorithms/mplcp_build.rs:1271-1284 `algorithms::mplcp::build::clip_n` |  | 4.1 (3.8-5.0) | 6/6 | M |  | 735 | 7.1 | 98 | instruction count | CL7 (sec. 3, 4) |
| 4 | algorithms/mplcp_build.rs:1507-1514 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 3.7 (3.2-4.9) | 6/6 | M | 8 | 108 | 7.2 | 34 | instruction count | CL6 (sec. 5, 4) |
| 5 | algorithms/mplcp_build.rs:1425-1432 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 3.3 (2.2-4.5) | 3/6 | M |  | 825 | 9.8 | 64 | data-dep. branches | CL3 (sec. 4, 2, 5) |
| 6 | algorithms/mplcp_build.rs:1485-1488 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 3.3 (3.0-3.9) | 5/6 | M |  | 216 | 1.4 | 80 | instruction count | CL6 (sec. 5, 4) |
| 7 | algorithms/mplcp_build.rs:1382-1388 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 3.0 (2.3-4.0) | 3/6 | M |  | 376 | 3.4 | 80 | instruction count | CL1 (sec. 4, 2, 5) |
| 8 | linalg.rs:604-607 `linalg::min_eigenvalue_sym` |  | 2.6 (1.3-3.9) | 3/6 | S | 1 | 1 | 6.7 | 100 | data-dep. branches | SETUP1 (sec. 3, 1) |
| 9 | algorithms/mplcp_build.rs:1394-1404 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 2.3 (2.0-2.9) | 0/6 | M |  | 210 | 7.8 | 73 | data-dep. branches | CL2 (sec. 4, 3) |
| 10 | algorithms/mplcp_build.rs:1379-1379 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 2.2 (1.6-3.3) | 1/6 | M |  | 376 | 0.0 | 0 | instruction count | CL1 (sec. 4, 2, 5) |
| 11 | solver/lp_rev.rs:281-283 `dotn<N>` | solver/lp_rev.rs:307 | 2.1 (1.5-2.3) | 0/6 | S |  | 17 | 0.0 | 0 | instruction count | LP1 (sec. 2, 5, 4) |
| 12 | linalg.rs:65-65 `row` | utils.rs:157 | 1.7 (1.4-1.9) | 0/6 | M |  | 238 | 1.1 | 58 | instruction count | none |
| 13 | solver/lp_rev.rs:326-332 `price<N>` | solver/lp_rev.rs:505 | 1.7 (1.3-2.0) | 0/6 | S | 4 | 17 | 2.5 | 35 | instruction count | LP1 (sec. 2, 5, 4) |
| 14 | linalg.rs:275-276 `dot` | linalg.rs:283 | 1.5 (1.2-1.8) | 0/6 | M | 4 | 110 | 1.5 | 99 | instruction count | none |
| 15 | algorithms/pdaqp.rs:672-679 `test_set` | algorithms/pdaqp.rs:787 | 1.4 (0.7-2.0) | 0/6 | S |  | 1 | 8.6 | 93 | data-dep. branches | TEST1 (sec. 4) |
| 16 | algorithms/mplcp.rs:655-659 `pivot_measure` |  | 1.1 (0.2-1.7) | 0/6 | M | 1 | 16 | 5.9 | 67 | data-dep. branches | TAB1 (sec. 4) |
| 17 | [libc/std] `_int_malloc` |  | 1.0 (0.5-1.4) | 0/6 | S | 29 | 1 | 13.6 | 0 | allocation | ALLOC1 (sec. 3) |
| 18 | algorithms/mplcp_build.rs:1463-1464 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 0.8 (0.8-1.0) | 0/6 | M |  | 94 | 0.0 | 100 | instruction count | CL5 (sec. 4, 2, 5) |
| 19 | algorithms/mplcp_build.rs:1311-1316 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 0.8 (0.6-1.4) | 0/6 | M |  | 24 | 28.2 | 30 | data-dep. branches | CL7 (sec. 3, 4) |
| 20 | algorithms/mplcp.rs:3695-3699 `adj_rows<N>` | algorithms/mplcp.rs:3816 | 0.8 (0.3-1.2) | 0/6 | M |  | 16 | 1.5 | 62 | instruction count | ADJ1 (sec. 2, 4) |
| 21 | [libc/std] `hashbrown::map::HashMap<>::insert` |  | 0.7 (0.5-0.9) | 0/6 | S | 1 | 1 | 2.7 | 0 | hashing | HASH1 (sec. 3, 4) |
| 22 | utils.rs:158-158 `{closure#0}` | utils.rs:167 | 0.7 (0.5-0.9) | 0/6 | M | 2 | 238 | 0.6 | 16 | instruction count | UH1 (sec. 4, 2) |
| 23 | utils.rs:151-154 `{closure#0}` | utils.rs:167 | 0.7 (0.5-0.9) | 0/6 | M | 1 | 248 | 2.8 | 70 | instruction count | UH1 (sec. 4, 2) |
| 24 | algorithms/mplcp_build.rs:1420-1422 `clip_body<N>` | algorithms/mplcp_build.rs:1271 | 0.7 (0.7-0.8) | 0/6 | M |  | 94 | 0.0 | 68 | instruction count | CL3 (sec. 4, 2, 5) |
| 25 | [libc/std] `algorithms::mplcp::adjacent` |  | 0.7 (0.3-1.0) | 0/6 | M |  | 16 | 0.0 | 0 | instruction count | none |

### Group B, box chain plus LP engine (6 to 12 parameters) (31 losers run)

| # | spot (file lines, function) | via | med % (range) | n>3% | M/S | trip | exec/call | misp % | inl % | bound | fix (skill sec.) |
|---:|---|---|---:|---:|:--:|---:|---:|---:|---:|---|---|
| 1 | solver/lp_rev.rs:326-332 `price<N>` | solver/lp_rev.rs:505 | 7.7 (5.7-20.4) | 31/31 | S | 1 | 46 | 1.3 | 35 | instruction count | LP1 (sec. 2, 5, 4) |
| 2 | solver/lp_rev.rs:281-283 `dotn<N>` | solver/lp_rev.rs:307 | 7.7 (4.1-19.0) | 31/31 | S |  | 46 | 0.0 | 0 | instruction count | LP1 (sec. 2, 5, 4) |
| 3 | boxlp.rs:800-811 `optimise` | boxlp.rs:994 | 4.7 (1.9-8.3) | 27/31 | M | 36 | 1924 | 3.2 | 51 | instruction count | BX1 (sec. 4, 5) |
| 4 | linalg.rs:275-276 `dot` | boxlp.rs:661 | 4.2 (1.9-6.1) | 23/31 | M | 7 | 1378 | 0.8 | 89 | instruction count | BX4 (sec. 2, 5, 4) |
| 5 | boxlp.rs:858-861 `optimise` | boxlp.rs:994 | 3.7 (1.6-8.4) | 22/31 | M | 5 | 1440 | 0.2 | 40 | instruction count | BX2 (sec. 2, 4, 5) |
| 6 | solver/lp_rev.rs:305-310 `score<N>` | solver/lp_rev.rs:329 | 2.2 (1.6-4.5) | 7/31 | S | 1 | 46 | 6.7 | 0 | data-dep. branches | LP1 (sec. 2, 5, 4) |
| 7 | solver/lp_rev.rs:637-646 `pivot<N>` | solver/lp_rev.rs:617 | 2.0 (1.6-4.1) | 1/31 | S | 8 | 22 | 7.4 | 11 | instruction count | LP2 (sec. 2, 5, 4) |
| 8 | boxlp.rs:868-877 `optimise` | boxlp.rs:994 | 1.9 (0.8-3.3) | 3/31 | M | 3 | 751 | 3.5 | 67 | instruction count | BX3 (sec. 4, 2, 5) |
| 9 | boxlp.rs:467-468 `boxlp::fill_r` |  | 1.7 (0.6-3.2) | 3/31 | M | 7 | 1286 | 12.2 | 67 | data-dep. branches | BX5 (sec. 2, 4, 5) |
| 10 | linalg.rs:65-65 `row` | utils.rs:157 | 1.7 (1.0-2.6) | 0/31 | M |  | 677 | 1.2 | 56 | instruction count | none |
| 11 | solver/lp_core.rs:477-484 `{closure#4}` |  | 1.4 (0.6-2.1) | 0/31 | S | 8 | 29 | 4.9 | 24 | data-dep. branches | LP3 (sec. 4, 5) |
| 12 | solver/lp_rev.rs:501-507 `solver::lp_core::rev::iterate` |  | 1.3 (0.8-5.7) | 3/31 | S |  | 46 | 5.7 | 97 | instruction count | LP2 (sec. 2, 5, 4) |
| 13 | boxlp.rs:864-865 `optimise` | boxlp.rs:994 | 1.3 (0.5-2.3) | 0/31 | M | 5 | 233 | 0.8 | 22 | instruction count | BX2 (sec. 2, 4, 5) |
| 14 | boxlp.rs:844-850 `optimise` | boxlp.rs:994 | 1.2 (0.6-2.0) | 0/31 | M | 10 | 550 | 3.7 | 73 | instruction count | BX2 (sec. 2, 4, 5) |
| 15 | linalg.rs:604-607 `linalg::min_eigenvalue_sym` |  | 1.1 (0.5-2.4) | 0/31 | S |  | 1 | 7.0 | 100 | data-dep. branches | SETUP1 (sec. 3, 1) |
| 16 | algorithms/mplp_lex.rs:742-742 `{closure#11}` | algorithms/mplp_lex.rs:742 | 0.9 (0.2-1.4) | 0/31 | S | 3 | 100 | 0.7 | 100 | instruction count | LEX1 (sec. 3) |
| 17 | solver/lp_rev.rs:803-803 `solver::lp_core::rev::certificate~` |  | 0.9 (0.4-1.4) | 0/31 | S |  | 0 | 0.1 | 31 | instruction count | LP2 (sec. 2, 5, 4) |
| 18 | boxlp.rs:651-657 `certify` | boxlp.rs:768 | 0.9 (0.3-1.5) | 0/31 | M | 7 | 658 | 5.2 | 60 | data-dep. branches | BX4 (sec. 2, 5, 4) |
| 19 | solver/lp_rev.rs:371-371 `ftran<N>` | solver/lp_rev.rs:525 | 0.8 (0.6-1.4) | 0/31 | S |  | 5 | 0.0 | 0 | instruction count | LP2 (sec. 2, 5, 4) |
| 20 | boxlp.rs:991-997 `{closure#2}` | boxlp.rs:961 | 0.8 (0.4-1.4) | 0/31 | M |  | 351 | 5.8 | 98 | instruction count | BX6 (sec. 4) |
| 21 | linalg.rs:445-463 `linalg::Lu::solve_into` |  | 0.8 (0.4-1.7) | 0/31 | S | 4 | 21 | 11.1 | 52 | data-dep. branches | LU1 (sec. 4) |
| 22 | boxlp.rs:683-690 `certify` | boxlp.rs:768 | 0.8 (0.3-1.3) | 0/31 | M | 7 | 658 | 5.9 | 60 | data-dep. branches | BX4 (sec. 2, 5, 4) |
| 23 | algorithms/mplcp.rs:655-659 `pivot_measure` |  | 0.8 (0.0-2.4) | 0/31 | M | 1 | 28 | 6.7 | 67 | instruction count | TAB1 (sec. 4) |
| 24 | [libc/std] `solver::lp_core::rev::iterate` |  | 0.7 (0.5-1.1) | 0/31 | S |  | 11 | 0.0 | 0 | instruction count | LP2 (sec. 2, 5, 4) |
| 25 | solver/lp_rev.rs:529-533 `solver::lp_core::rev::iterate` |  | 0.7 (0.4-1.1) | 0/31 | S | 10 | 23 | 20.1 | 19 | data-dep. branches | LP2 (sec. 2, 5, 4) |

### Group C, LP-path builds (5 losers run)

| # | spot (file lines, function) | via | med % (range) | n>3% | M/S | trip | exec/call | misp % | inl % | bound | fix (skill sec.) |
|---:|---|---|---:|---:|:--:|---:|---:|---:|---:|---|---|
| 1 | solver/lp_rev.rs:281-283 `dotn<N>` | solver/lp_rev.rs:307 | 10.8 (5.4-13.0) | 5/5 | S |  | 25 | 0.0 | 0 | instruction count | LP1 (sec. 2, 5, 4) |
| 2 | solver/lp_rev.rs:326-332 `price<N>` | solver/lp_rev.rs:505 | 8.4 (4.1-10.9) | 5/5 | S | 1 | 25 | 2.0 | 40 | instruction count | LP1 (sec. 2, 5, 4) |
| 3 | linalg.rs:275-276 `dot` | algorithms/mplcp_build.rs:997 | 4.6 (3.9-7.0) | 5/5 | M | 7 | 1583 | 1.5 | 99 | instruction count | BR1 (sec. 3, 5, 4) |
| 4 | solver/lp_rev.rs:637-646 `pivot<N>` | solver/lp_rev.rs:617 | 4.0 (2.3-4.3) | 4/5 | S | 8 | 15 | 12.5 | 10 | data-dep. branches | LP2 (sec. 2, 5, 4) |
| 5 | linalg.rs:604-607 `linalg::min_eigenvalue_sym` |  | 2.6 (2.6-7.4) | 1/5 | S |  | 1 | 5.5 | 100 | data-dep. branches | SETUP1 (sec. 3, 1) |
| 6 | solver/lp_rev.rs:305-310 `score<N>` | solver/lp_rev.rs:329 | 2.4 (1.3-3.1) | 1/5 | S | 1 | 25 | 9.1 | 0 | data-dep. branches | LP1 (sec. 2, 5, 4) |
| 7 | solver/lp_core.rs:477-484 `{closure#4}` |  | 2.3 (0.0-2.6) | 0/5 | S | 8 | 37 | 5.7 | 24 | data-dep. branches | LP3 (sec. 4, 5) |
| 8 | linalg.rs:65-65 `row` | utils.rs:157 | 2.2 (1.7-3.5) | 1/5 | M |  | 371 | 2.3 | 59 | instruction count | none |
| 9 | solver/lp_rev.rs:371-371 `ftran<N>` | solver/lp_rev.rs:525 | 1.6 (0.8-1.8) | 0/5 | S |  | 4 | 0.0 | 0 | instruction count | LP2 (sec. 2, 5, 4) |
| 10 | solver/lp_rev.rs:803-803 `solver::lp_core::rev::certificate~` |  | 1.5 (0.0-1.7) | 0/5 | S |  | 0 | 0.0 | 32 | instruction count | LP2 (sec. 2, 5, 4) |
| 11 | solver/lp_rev.rs:529-533 `solver::lp_core::rev::iterate` |  | 1.3 (0.2-1.6) | 0/5 | S | 9 | 18 | 20.4 | 18 | data-dep. branches | LP2 (sec. 2, 5, 4) |
| 12 | algorithms/pdaqp.rs:672-679 `test_set` | algorithms/pdaqp.rs:787 | 1.3 (1.3-4.0) | 1/5 | S |  | 1 | 8.8 | 94 | data-dep. branches | TEST1 (sec. 4) |
| 13 | utils.rs:158-158 `{closure#0}` | utils.rs:167 | 1.3 (0.5-2.0) | 0/5 | M | 3 | 371 | 8.0 | 50 | data-dep. branches | UH1 (sec. 4, 2) |
| 14 | [libc/std] `solver::lp_core::rev::iterate` |  | 1.2 (1.1-1.3) | 0/5 | S |  | 10 | 0.0 | 0 | instruction count | LP2 (sec. 2, 5, 4) |
| 15 | solver/lp_rev.rs:501-507 `solver::lp_core::rev::iterate` |  | 1.2 (0.7-1.5) | 0/5 | S |  | 25 | 13.0 | 92 | instruction count | LP2 (sec. 2, 5, 4) |
| 16 | solver/lp_rev.rs:807-823 `solver::lp_core::rev::run` |  | 1.0 (0.8-1.1) | 0/5 | S | 5 | 5 | 4.3 | 39 | instruction count | LP2 (sec. 2, 5, 4) |
| 17 | algorithms/mplcp_build.rs:995-998 `{closure#3}` | algorithms/mplcp_build.rs:1024 | 0.8 (0.7-1.1) | 0/5 | M | 18 | 236 | 4.0 | 98 | instruction count | BR1 (sec. 3, 5, 4) |
| 18 | [libc/std] `_int_malloc` |  | 0.8 (0.8-2.0) | 0/5 | S | 31 | 1 | 16.9 | 0 | allocation | ALLOC1 (sec. 3) |
| 19 | [libc/std] `std::thread::local::LocalKey<>::w~` |  | 0.8 (0.0-0.8) | 0/5 | S |  | 33 | 5.0 | 0 | instruction count | TLS1 (sec. 3, 4) |
| 20 | utils.rs:151-154 `{closure#0}` | utils.rs:167 | 0.8 (0.6-0.9) | 0/5 | M | 1 | 387 | 4.3 | 70 | instruction count | UH1 (sec. 4, 2) |
| 21 | mpqp_utils.rs:582-586 `mpqp_utils::propagate_box` |  | 0.7 (0.6-1.2) | 0/5 | S | 3 | 328 | 14.6 | 14 | data-dep. branches | PB1 (sec. 4) |
| 22 | solver/lp_rev.rs:293-293 `dot_seq<N>` | solver/lp_rev.rs:821 | 0.7 (0.6-0.9) | 0/5 | S |  | 5 | 0.0 | 0 | instruction count | LP1 (sec. 2, 5, 4) |
| 23 | solver/lp_rev.rs:649-661 `pivot<N>` | solver/lp_rev.rs:617 | 0.7 (0.5-0.8) | 0/5 | S | 9 | 4 | 7.6 | 0 | instruction count | LP2 (sec. 2, 5, 4) |
| 24 | algorithms/pdaqp.rs:659-662 `test_set` | algorithms/pdaqp.rs:787 | 0.7 (0.7-1.9) | 0/5 | S |  | 1 | 0.8 | 24 | instruction count | TEST1 (sec. 4) |
| 25 | solver/lp_rev.rs:352-353 `merge_lanes` | solver/lp_rev.rs:343 | 0.7 (0.6-0.7) | 0/5 | S |  | 5 | 39.0 | 0 | data-dep. branches | LP1 (sec. 2, 5, 4) |

### Group D, masses and large (7 losers run)

| # | spot (file lines, function) | via | med % (range) | n>3% | M/S | trip | exec/call | misp % | inl % | bound | fix (skill sec.) |
|---:|---|---|---:|---:|:--:|---:|---:|---:|---:|---|---|
| 1 | solver/lp_rev.rs:326-332 `price<N>` | solver/lp_rev.rs:505 | 11.3 (6.8-15.9) | 7/7 | S | 1 | 74 | 0.9 | 36 | instruction count | LP1 (sec. 2, 5, 4) |
| 2 | solver/lp_rev.rs:281-283 `dotn<N>` | solver/lp_rev.rs:307 | 9.8 (4.3-22.3) | 7/7 | S |  | 74 | 0.0 | 0 | instruction count | LP1 (sec. 2, 5, 4) |
| 3 | boxlp.rs:858-861 `optimise` | boxlp.rs:994 | 4.6 (2.1-6.1) | 5/7 | M | 5 | 3441 | 0.6 | 38 | instruction count | BX2 (sec. 2, 4, 5) |
| 4 | boxlp.rs:800-811 `optimise` | boxlp.rs:994 | 4.5 (2.3-5.6) | 6/7 | M | 41 | 3143 | 2.6 | 51 | instruction count | BX1 (sec. 4, 5) |
| 5 | linalg.rs:275-276 `dot` | boxlp.rs:661 | 2.9 (1.7-3.8) | 3/7 | M | 7 | 794 | 0.6 | 74 | instruction count | BX4 (sec. 2, 5, 4) |
| 6 | algorithms/mplcp.rs:2115-2115 `{closure#0}<N>` |  | 2.6 (0.4-4.0) | 2/7 | M |  | 1 | 0.1 | 0 | instruction count | none |
| 7 | solver/lp_rev.rs:305-310 `score<N>` | solver/lp_rev.rs:329 | 2.5 (1.9-4.5) | 2/7 | S | 1 | 74 | 6.5 | 0 | data-dep. branches | LP1 (sec. 2, 5, 4) |
| 8 | solver/lp_rev.rs:637-646 `pivot<N>` | solver/lp_rev.rs:617 | 2.3 (2.0-4.0) | 3/7 | S | 8 | 57 | 7.2 | 14 | data-dep. branches | LP2 (sec. 2, 5, 4) |
| 9 | boxlp.rs:467-468 `boxlp::fill_r` |  | 2.2 (1.8-3.2) | 1/7 | M | 8 | 2035 | 9.6 | 67 | data-dep. branches | BX5 (sec. 2, 4, 5) |
| 10 | boxlp.rs:868-877 `optimise` | boxlp.rs:994 | 1.7 (0.7-3.0) | 0/7 | M | 3 | 1266 | 3.6 | 66 | instruction count | BX3 (sec. 4, 2, 5) |
| 11 | solver/lp_rev.rs:501-507 `solver::lp_core::rev::iterate` |  | 1.7 (0.7-4.0) | 2/7 | S |  | 74 | 5.6 | 97 | instruction count | LP2 (sec. 2, 5, 4) |
| 12 | [libc/std] `core::iter::traits::iterator::Ite~` |  | 1.3 (0.0-2.0) | 0/7 | M |  | 1 | 0.0 | 0 | instruction count | none |
| 13 | linalg.rs:65-65 `row` | utils.rs:157 | 1.3 (0.7-1.5) | 0/7 | M |  | 962 | 1.1 | 55 | instruction count | none |
| 14 | boxlp.rs:864-865 `optimise` | boxlp.rs:994 | 1.2 (0.6-1.4) | 0/7 | M | 5 | 404 | 0.9 | 20 | instruction count | BX2 (sec. 2, 4, 5) |
| 15 | solver/lp_core.rs:477-484 `{closure#4}` |  | 1.2 (1.0-1.7) | 0/7 | S | 9 | 41 | 4.1 | 24 | data-dep. branches | LP3 (sec. 4, 5) |
| 16 | boxlp.rs:844-850 `optimise` | boxlp.rs:994 | 1.1 (0.4-1.4) | 0/7 | M | 10 | 777 | 4.1 | 71 | instruction count | BX2 (sec. 2, 4, 5) |
| 17 | linalg.rs:445-463 `linalg::Lu::solve_into` |  | 1.1 (0.5-1.9) | 0/7 | S | 4 | 29 | 9.4 | 53 | data-dep. branches | LU1 (sec. 4) |
| 18 | algorithms/mplp_lex.rs:742-742 `{closure#11}` | algorithms/mplp_lex.rs:742 | 1.1 (0.9-1.2) | 0/7 | S | 4 | 145 | 0.4 | 100 | instruction count | LEX1 (sec. 3) |
| 19 | solver/lp_rev.rs:371-371 `ftran<N>` | solver/lp_rev.rs:525 | 1.0 (0.6-1.3) | 0/7 | S |  | 7 | 0.0 | 0 | instruction count | LP2 (sec. 2, 5, 4) |
| 20 | boxlp.rs:651-657 `certify` | boxlp.rs:768 | 0.9 (0.2-1.2) | 0/7 | M | 8 | 987 | 4.3 | 61 | data-dep. branches | BX4 (sec. 2, 5, 4) |
| 21 | linalg.rs:604-607 `linalg::min_eigenvalue_sym` |  | 0.8 (0.6-1.2) | 0/7 | S |  | 1 | 6.5 | 100 | data-dep. branches | SETUP1 (sec. 3, 1) |
| 22 | boxlp.rs:683-690 `certify` | boxlp.rs:768 | 0.8 (0.1-1.0) | 0/7 | M | 8 | 975 | 4.7 | 60 | data-dep. branches | BX4 (sec. 2, 5, 4) |
| 23 | boxlp.rs:991-997 `{closure#2}` | boxlp.rs:961 | 0.8 (0.3-0.9) | 0/7 | M |  | 692 | 3.7 | 99 | instruction count | BX6 (sec. 4) |
| 24 | solver/lp_rev.rs:529-533 `solver::lp_core::rev::iterate` |  | 0.8 (0.6-0.9) | 0/7 | S | 2 | 60 | 19.0 | 20 | data-dep. branches | LP2 (sec. 2, 5, 4) |
| 25 | solver/lp_rev.rs:803-803 `solver::lp_core::rev::certificate~` |  | 0.7 (0.7-1.1) | 0/7 | S |  | 0 | 0.1 | 31 | instruction count | LP2 (sec. 2, 5, 4) |

## 6. Restructuring catalogue and ceilings

One row per exact restructuring. `share` = median over the group's losers of the instructions of all spots the fix covers (every spot, not only the top 25); `ceiling` = share times the assumed cut (an ESTIMATE from the loop shape, same for all groups); `n>3%` = losers of the group where the covered share is above 3%. Exactness: the argument in the last column; each fix still needs a bitwise gate.

| id | spot and restructuring | skill sec. | assumed cut | A share / ceiling (n>3%) | B | C | D | exactness |
|---|---|---|---:|---|---|---|---|---|
| LP1 | **LP pricing: dotn over each row, score, select chains (lp_rev.rs 281-332).** Keep a transposed copy of `rows` (rowsT[k*m + j]) and run the four partial sums s0..s3 with lanes = rows (4 rows per ymm), then the same combine (s0+s1)+(s2+s3) per lane; the flag select for basic rows and the 4 running minima become lane blends. | 2 (SoA, lanes = items), 5 (SIMD without reassociation), 4 | 50% | 4.8 / 2.4 (6/6) | 18.9 / 9.4 (31/31) | 23.5 / 11.8 (5/5) | 20.7 / 10.4 (7/7) | per row the products and the sum order are the ones of `dotn` |
| LP2 | **LP basis update: ftran, pivot, ratio test, merge (lp_rev.rs 340-375, 500-535, 630-661).** N is compile-time already; pad the N-vectors to 8 lanes (N = 7 or 8) so each column update is one ymm pair with no scalar remainder; hoist the `leave` select out of the column loop (a blend with a precomputed lane mask). | 2 (padding), 5, 4 (compile-time sizes) | 25% | 3.4 / 0.9 (3/6) | 11.4 / 2.9 (31/31) | 19.1 / 4.8 (5/5) | 12.6 / 3.2 (7/7) | lanes are independent, padding lanes unused |
| CL3 | **clip: pair loop over (inside, outside) vertices, interpolation (1414-1432).** Gather `tight[w]` of the outside vertices into one contiguous array, filter the pairs with the popcount test by compaction (branch-free), then interpolate only the accepted pairs; vertices padded to a power-of-two width so the lerp is one ymm op per vertex (N = 4) or two (N = 5), lanes independent. | 4 (branch-free), 2 (padding), 5 (SIMD without reassociation) | 30% | 17.0 / 5.1 (6/6) | 0.0 / 0.0 (0/31) | 0.0 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | same pairs in the same order, the lerp is per coordinate |
| BX2 | **box chain: rank-one update of R (boxlp.rs 840-865).** Rows are contiguous per column already; remaining cost is the n-1 columns times m rows with a `rjl != 0` blend. Pad m up to a multiple of 4 in the R/rl/cv buffers (scratch only) so the update has no scalar remainder and no bounds checks (`chunks_exact(4)`); compute `cv` once per pivot into the padded buffer. | 2 (layout), 4 (bounds checks), 5 | 30% | 0.0 / 0.0 (0/6) | 7.0 / 2.1 (31/31) | 0.0 / 0.0 (0/5) | 8.1 / 2.4 (7/7) | padding rows never read back |
| CL5 | **clip: duplicate scan over the new vertices (1435-1465).** `max_k |q_k - p_k| <= tol` is `all_k |q_k - p_k| <= tol` for non-NaN: one packed compare and a movemask per candidate instead of a scalar max chain; coordinate 0 of the candidates in a contiguous array as a first reject; a bucket by the rounded first coordinate keeps the scan order (first match wins) by scanning only the matching bucket's indices in increasing order. | 4 (branch-free select, dedup), 2 (layout), 5 | 35% | 7.7 / 2.7 (6/6) | 0.0 / 0.0 (0/31) | 0.0 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | the test is a conjunction; the bucket only skips candidates that cannot match |
| CL6 | **clip: bounds and the final row check (1480-1520).** cur_lo/cur_hi folded into the compaction pass (one pass fewer); the `smin` dot per (row, vertex) vectorised across vertices from the SoA layout, min over vertices is exact. | 5 (SIMD without reassociation), 4 (fewer passes) | 45% | 7.6 / 3.4 (6/6) | 0.0 / 0.0 (0/31) | 0.0 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | per-vertex dots unchanged; min/max are order independent for non-NaN |
| CL1 | **clip: classify each vertex against the new plane (mplcp_build.rs 1376-1390).** SoA vertex coordinates (x_k[v]) so the dot over k runs 4 vertices per ymm lane with the per-vertex k order unchanged; write `outs`/`ins` indices unconditionally and advance the counts by the predicate (`outs[no] = v; no += (s > tol) as usize`); the tight-bit OR as a mask select. | 4 (branch-free selects), 2 (SoA), 5 (SIMD without reassociation) | 40% | 5.9 / 2.4 (6/6) | 0.0 / 0.0 (0/31) | 0.0 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | per-vertex arithmetic and order identical (no reassociation), only the control flow changes |
| BX4 | **box chain: certify, slacks of all rows `f[j] - dot(row_j, x)` (boxlp.rs 640-700, linalg::dot).** m dots of length n with a serial chain per dot (about 4 cycles per add). Transpose A once per region (columns contiguous), then compute the m slacks as n axpys over a slack vector with lanes = rows: each row still adds a_jq * x_q in q order starting from 0.0, so the sum is bitwise the serial `dot`. | 2 (SoA), 5 (SIMD without reassociation), 4 (dependency chain) | 55% | 0.0 / 0.0 (0/6) | 5.5 / 3.0 (29/31) | 0.0 / 0.0 (0/5) | 4.7 / 2.6 (6/7) | per row the same sequence of mul and add (no FMA, no reassociation) |
| BR1 | **build_region: Chebyshev-centre check, collect and dots per row (mplcp_build.rs 940-1000).** `q` collected into a fresh Vec per candidate row: use a stack array / reused scratch (n <= 12); the `inside` loop is `dot` per row of el with a serial chain: lanes = rows from a transposed copy of el (as BX4). | 3 (allocation), 5, 4 (dependency chain) | 40% | 0.7 / 0.3 (0/6) | 1.9 / 0.7 (3/31) | 5.4 / 2.2 (5/5) | 1.1 / 0.4 (0/7) | same arithmetic per row |
| UH1 | **unique_hyperplane_flags: all-pairs row comparison (utils.rs 140-170).** Sort the row indices by f once; for row p only the rows with |f[q] - f[p]| <= tol(1 + |f[p]|) can match, and the test is an existence test, so scanning only that window (binary search) gives the same boolean. `Mat::row` slicing replaced by `chunks_exact(cols)`. | 4 (dedup, hoisting), 2 | 70% | 3.4 / 2.4 (5/6) | 2.8 / 1.9 (9/31) | 5.0 / 3.5 (4/5) | 1.8 / 1.3 (0/7) | existence test: the set of candidate q is unchanged, the order is irrelevant |
| CL7 | **clip: per-call wrapper, ten Vec moves and the 2^N box start (1271-1284, 1300-1317).** Keep one persistent `ClipOwned` in the caller and pass `&mut` (no field-by-field moves in and out); precompute the 2^N box vertices and their tight bits per (lo, hi, m) once per region. | 3 (caller-owned scratch), 4 (hoisting) | 60% | 4.8 / 2.9 (6/6) | 0.0 / 0.0 (0/31) | 0.0 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | same buffers contents after `clear` |
| BX1 | **box chain: ratio test on column li (boxlp.rs 796-826).** Pass 1 already compacts candidates without a branch; pack only the division `s/-r` over the compacted candidates into a buffer; `sc.cand.resize` outside the loop. The selection pass 2 stays a sequential scan (corrected after review: `tt < bt - tol` compares against a moving best with a tolerance, which is order dependent, so lane-wise minima plus one final tie rule do NOT reproduce it). | 4 (hoisting), 5 (division only) | 10% (was 35%) | 0.0 / 0.0 (0/6) | 4.8 / 0.5 (27/31) | 0.0 / 0.0 (0/5) | 4.6 / 0.5 (6/7) | same tt per row; selection scan unchanged, same candidate order |
| PB1 | **propagate_box: sign branch per entry (mpqp_utils.rs 560-600).** The `a > 0 / a < 0 / continue` branch (mispredicted 14% in the census) as a select: t = select(a > 0, a*lo, select(a < 0, a*hi, 0.0)); the product is computed on both arms and discarded, `ninf` counts only entries with a != 0 through the same masks; s never becomes -0.0 (it starts at +0.0), so adding the skipped 0.0 is a no-op. | 4 (branch-free select) | 40% | 0.2 / 0.1 (0/6) | 3.2 / 1.3 (18/31) | 3.1 / 1.3 (4/5) | 1.7 / 0.7 (1/7) | bitwise equal for finite and infinite bounds because the select picks the same product |
| TEST1 | **daqp test_set: scale loops over the columns (pdaqp.rs 655-690).** Fuse the three column passes (`c *= s`, `rhs *= s`, zeroing of the active entries) into one pass; the zero-assignments are stores of 0.0 that can be done by the scaling select. | 4 (fewer passes) | 30% | 3.0 / 0.9 (3/6) | 1.2 / 0.4 (0/31) | 2.8 / 0.8 (1/5) | 1.0 / 0.3 (0/7) | same values |
| LP3 | **LP certificate / farkas sums over the basis rows (lp_core.rs 470-490, lp_rev.rs 800-823).** Loop interchange: accumulate s_k, sa_k for all k in one pass over the basis rows (rows contiguous, k as the lane axis) instead of one strided column walk per k; per k the terms are added in the same q order, so the sums are identical; `is_eq(i)` as a precomputed mask. | 4 (loop order, branch-free select), 5 | 50% | 0.0 / 0.0 (0/6) | 1.7 / 0.9 (0/31) | 2.8 / 1.4 (1/5) | 1.4 / 0.7 (0/7) | per-k sum order unchanged |
| BX5 | **box chain: fill_r, R = A W scatter (boxlp.rs 455-472).** Scatter `r[q*m + j]` is a stride-m store per element; loop over q outermost with a gather-free contiguous column of A^T (A transposed once per region) so the store is contiguous and the `aq == 0.0` skip stays as a select on the whole column product. | 2 (layout), 4 (loop order), 5 | 40% | 0.0 / 0.0 (0/6) | 2.1 / 0.8 (8/31) | 0.0 / 0.0 (0/5) | 2.7 / 1.1 (2/7) | per element the same terms in the same order j, then w-row order |
| SETUP1 | **min_eigenvalue_sym via nalgebra SymmetricEigen, once per solve (linalg.rs 600-607; program.rs 1396).** Shared setup: compute once per `MpProgram` (cache in the program) instead of once per solve; the dense eigensolver allocates. Shared by every solver, so it lowers both sides of the ratio. | 3 (allocation), 1 (remove repeated setup) | 90% | 2.6 / 2.4 (3/6) | 1.1 / 1.0 (0/31) | 2.6 / 2.3 (1/5) | 0.8 / 0.8 (0/7) | same value, computed once |
| CL2 | **clip: compaction of the kept vertices (1394-1406).** Fuse with CL1 into one pass that stores every vertex at `npts[k]` and advances k by `keep`; `onp` the same; `with_capacity` once so the stores need no push check. | 4 (branch-free, fewer passes), 3 (no push growth check) | 40% | 2.3 / 0.9 (0/6) | 0.0 / 0.0 (0/31) | 0.0 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | same kept vertices in the same order |
| BX3 | **box chain: update of W and y after the pivot (boxlp.rs 866-880).** W is n x n row-major with a per-row `wl != 0` branch; make it a branch-free blend over fixed-width rows (n <= 12: pad the row stride to 8 or 16) and drop the per-row zero test when the row update is a no-op for wl = 0 only if -0.0 is preserved by the select (keep the select). | 4 (branch-free), 2 (stride), 5 | 30% | 0.0 / 0.0 (0/6) | 2.2 / 0.7 (4/31) | 0.0 / 0.0 (0/5) | 1.9 / 0.6 (2/7) | select keeps old value bitwise |
| LEX1 | **mplp_lex: facet matrix built from cloned row vectors (mplp_lex.rs 742).** `Mat::from_rows(&facets.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>())` clones every normal then copies it again into the Mat: write the rows straight into one flat buffer with capacity reserved. | 3 (allocation) | 50% | 1.6 / 0.8 (0/6) | 1.7 / 0.8 (0/31) | 1.1 / 0.5 (0/5) | 1.7 / 0.9 (0/7) | same matrix |
| ADJ1 | **adjacent: per-row law row dot and vanish test (mplcp.rs 3690-3720).** Rows are gathered through `law_row` (a copy when the row is a multiplier row); precompute the contiguous law-row block once per tableau; `dotk::<NT>` compile-time already. | 2 (layout), 4 | 25% | 1.3 / 0.3 (0/6) | 0.9 / 0.2 (0/31) | 0.4 / 0.1 (0/5) | 0.5 / 0.1 (0/7) | same dot order |
| BX6 | **box chain: per-direction driver (boxlp.rs 985-1000).** Copies of `sc.x` into `pts` and bookkeeping per direction; reuse caller buffers (`copy_from_slice` already); remaining cost is the library-inlined slice code, so hoist the bounds with one re-slice per direction. | 4 (bounds checks) | 20% | 0.0 / 0.0 (0/6) | 1.2 / 0.2 (0/31) | 0.0 / 0.0 (0/5) | 1.1 / 0.2 (0/7) | no arithmetic change |
| TAB1 | **Tab::pivot_measure: sqrt and divide per row (mplcp.rs 640-662).** Already branch-free (nbr_fast bit 8). Precompute the clamped diagonal `max(p.m[v*n+v], 1e-300)` per variable once per Plcp (one array read per row instead of an indexed load plus max); sqrt/div stay (exact). | 4 (hoisting) | 30% | 1.2 / 0.3 (0/6) | 0.8 / 0.2 (0/31) | 0.3 / 0.1 (0/5) | 0.5 / 0.1 (0/7) | same operands |
| LU1 | **Lu::solve_into forward and back substitution (linalg.rs 445-463).** Serial dependence chain per row; for several right-hand sides at once (callers solve one rhs at a time) nothing to share. Only bounds checks: re-slice `self.lu[i*n..i*n+i]` once per row and use `zip`. | 4 (bounds checks) | 20% | 0.0 / 0.0 (0/6) | 0.8 / 0.2 (0/31) | 0.0 / 0.0 (0/5) | 1.1 / 0.2 (0/7) | same order of subtraction |
| ALLOC1 | **allocation: malloc, free, realloc (_int_malloc ...).** Remaining per-call Vec growth in the clip, region build and facet code; caller-owned scratch with `clear()` (alloc-cut already took the largest sites). | 3 (allocation) | 30% | 1.0 / 0.3 (0/6) | 0.4 / 0.1 (0/31) | 0.8 / 0.2 (0/5) | 0.3 / 0.1 (0/7) | no arithmetic change |
| HASH1 | **hashing: hashbrown insert/lookup.** Pre-size the sets (`with_capacity`) from the previous region's size; a cheaper hasher is exact for membership tests but the iteration order of a HashSet then changes, so only where the code never iterates. | 3 (capacity), 4 | 20% | 0.8 / 0.2 (0/6) | 0.0 / 0.0 (0/31) | 0.1 / 0.0 (0/5) | 0.0 / 0.0 (0/7) | membership unchanged |
| TLS1 | **thread-local access `LocalKey::with` inside loops.** Take the thread-local borrow once outside the loop and pass `&mut` scratch down. | 3 (scratch ownership), 4 (hoisting) | 60% | 0.0 / 0.0 (0/6) | 0.5 / 0.3 (0/31) | 0.8 / 0.5 (0/5) | 0.4 / 0.2 (0/7) | no arithmetic change |

The long tail (`OTHER`, median 32.1% of the solve in A, 24.4% in B, 29.2% in C, 24.5% in D) is made of spots under 1.5% each: `adjacent`, `rank1_inner`, `Tab::flush`, `region_rows`, `build_region`, `Daqp::run`, `farkas_raw`, `memcpy` and the like. No single restructuring there reaches 1.5%.

## 7. Where mplcp spends against the 0.7 bar

The instruction cut that would bring mplcp's instruction count to 0.7 times the winner's (a rough proxy; time ratios also depend on IPC): `mplcp - 0.7 * winner`, as a percentage of mplcp's instructions; negative means mplcp is already below the proxy. Medians per group over problems with a winner table.

| group | problems | median mplcp/winner instr | median needed cut to 0.7 x winner (% of mplcp) | median GS8 time ratio |
|---|---:|---:|---:|---:|
| A | 6 | 0.817 | 13.1 | 0.859 |
| B | 31 | 0.880 | 20.5 | 0.813 |
| C | 5 | 0.806 | 13.1 | 0.782 |
| D | 0 | | | |

## 8. Excess against the winner, by area

Per problem: mplcp (this census) minus the winner (goal-status-7 callgrind of the winner named in the table, same problem, winner code unchanged), by the reprofile's areas, in million instructions per solve; the neighbour search groups the search, DAQP, box chain, LP, combinatorial and pdaqp areas of both solvers because they do the same job with different code (as in `mplcp_reprofile_gs7.md`). `ratio` = mplcp / winner instructions.

| problem | grp | winner | Minstr mplcp | ratio | neighbour search | region build | allocation | copy | hashing | setup, other |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_014 | A | parametric_daqp | 3.1 | 1.005 | +0.00 | -0.10 | +0.00 | +0.04 | -0.04 | +0.11 |
| pop_059 | A | parametric_daqp | 8.6 | 0.986 | +0.07 | -0.43 | +0.00 | +0.10 | -0.12 | +0.25 |
| pop_009 | A | parametric_daqp | 12.1 | 0.916 | -0.36 | -1.11 | -0.04 | +0.16 | -0.21 | +0.44 |
| pop_075 | A | graph | 29.6 | 0.712 | -2.18 | -6.43 | -1.65 | +0.01 | -0.13 | -1.58 |
| pop_012 | A | graph | 409.2 | 0.719 | -15.38 | -99.01 | -23.43 | +0.72 | -1.85 | -20.79 |
| pop_083 | A | parametric_daqp | 7049.9 | 0.680 | -2383.23 | -927.09 | -18.60 | -50.97 | -91.26 | +159.40 |
| pop_021 | B | combinatorial_graph | 619.6 | 1.113 | +27.20 | +23.64 | -2.67 | +6.09 | -0.03 | +8.43 |
| pop_010 | B | combinatorial_graph | 47.4 | 1.145 | -0.30 | +1.69 | -0.38 | +1.09 | -0.03 | +3.91 |
| pop_086 | B | parametric_daqp | 5491.1 | 0.931 | -634.13 | +191.53 | -11.79 | +66.35 | -25.39 | +5.50 |
| pop_090 | B | combinatorial_graph | 617.3 | 1.071 | -20.04 | +17.08 | -7.97 | +10.89 | -0.44 | +41.50 |
| pop_098 | B | combinatorial_graph | 312.5 | 0.999 | -28.62 | +10.32 | -5.21 | +4.08 | -0.21 | +19.31 |
| pop_080 | B | combinatorial_graph | 157.9 | 0.903 | -20.03 | +8.49 | -4.94 | +0.93 | -0.05 | -1.37 |
| pop_017 | B | parametric_daqp | 3164.8 | 0.887 | -529.52 | +127.19 | -10.66 | +9.25 | -21.40 | +23.86 |
| pop_065 | B | combinatorial | 1012.5 | 0.934 | -79.34 | +31.94 | -23.55 | +8.64 | -0.13 | -9.26 |
| pop_016 | B | combinatorial | 475.5 | 1.002 | -36.67 | +11.34 | -9.46 | +7.65 | -0.57 | +28.89 |
| pop_027 | B | parametric_daqp | 2242.3 | 0.938 | -307.35 | +55.94 | -24.84 | +25.11 | -8.31 | +112.19 |
| rand_t8_x5_m20_s1 | B | combinatorial_graph | 10478.9 | 1.007 | -818.28 | +246.07 | -112.04 | +103.35 | +1.99 | +654.30 |
| masses4_N3 | B | combinatorial | 10985.8 | 0.880 | -2025.06 | +223.05 | -77.04 | +148.70 | -4.07 | +236.12 |
| pop_069 | B | combinatorial_graph | 26.6 | 1.050 | -1.35 | +0.69 | -0.31 | +0.39 | -0.01 | +1.86 |
| rand_t8_x6_m18_s0 | B | combinatorial_graph | 9027.2 | 0.960 | -1002.95 | +245.05 | -133.38 | +43.03 | +2.45 | +467.72 |
| pop_053 | B | graph | 1494.2 | 0.879 | -120.05 | +53.59 | -52.01 | +7.59 | -0.68 | -94.50 |
| masses3_N2 | B | graph | 130.7 | 0.885 | -13.97 | +4.91 | -4.35 | +1.04 | -0.26 | -4.34 |
| pop_037 | B | parametric_daqp | 18145.6 | 0.850 | -3843.85 | +615.55 | -61.84 | +14.46 | -56.87 | +140.74 |
| pop_025 | B | parametric_daqp | 4939.4 | 0.812 | -1245.22 | +205.65 | -17.20 | -50.61 | -27.73 | -11.29 |
| pop_011 | B | graph | 154.1 | 0.828 | -25.27 | +8.41 | -6.98 | +0.66 | -0.18 | -8.68 |
| masses4_N2 | B | combinatorial | 595.9 | 0.888 | -121.60 | +15.60 | -6.57 | +10.69 | -0.43 | +26.78 |
| pop_076 | B | combinatorial | 16314.7 | 0.847 | -3066.39 | +107.59 | -432.43 | +81.79 | -2.48 | +357.70 |
| pop_049 | B | graph | 9089.0 | 0.831 | -866.04 | +261.38 | -253.79 | +71.64 | -4.13 | -1055.25 |
| pop_084 | B | parametric_daqp | 255.3 | 0.857 | -57.99 | +14.42 | -4.51 | +0.41 | -1.35 | +6.40 |
| rand_t6_x5_m20_s1 | B | combinatorial_graph | 3383.1 | 0.860 | -552.91 | +136.31 | -80.37 | +13.86 | +0.15 | -67.26 |
| rand_t6_x6_m24_s0 | B | parametric_daqp | 14674.9 | 0.758 | -5044.53 | +515.75 | -56.73 | -27.32 | -84.64 | +12.18 |
| rand_t6_x5_m20_s0 | B | graph | 1104.8 | 0.879 | -109.76 | +38.13 | -43.38 | +6.61 | -0.09 | -43.32 |
| masses5_N2 | B | combinatorial | 1297.2 | 0.811 | -403.15 | +36.07 | +3.65 | +14.55 | -0.50 | +47.33 |
| masses3_N3 | B | graph | 1196.7 | 0.789 | -267.91 | +32.88 | -28.59 | +14.53 | -1.49 | -68.49 |
| pop_030 | B | graph | 149.4 | 0.813 | -38.35 | +8.32 | -4.69 | +0.15 | +0.03 | +0.20 |
| pop_005 | B | graph | 15841.5 | 0.734 | -3737.68 | +254.27 | -411.62 | +49.34 | -7.17 | -1875.94 |
| rand_t8_x5_m20_s0 | B | graph | 3887.9 | 0.836 | -912.89 | +99.92 | -106.10 | +51.26 | +0.34 | +106.85 |
| pop_081 | C | parametric_daqp | 0.5 | 0.791 | -0.18 | +0.05 | -0.01 | +0.00 | -0.00 | +0.01 |
| pop_085 | C | combinatorial_graph | 45.4 | 0.881 | -9.66 | +4.07 | -1.31 | +0.19 | +0.02 | +0.54 |
| pop_004 | C | parametric_daqp | 93.9 | 0.826 | -28.25 | +8.23 | -2.18 | +0.19 | -0.23 | +2.48 |
| pop_068 | C | parametric_daqp | 33.8 | 0.806 | -11.08 | +2.68 | -0.61 | +0.09 | -0.08 | +0.86 |
| pop_054 | C | combinatorial_graph | 8.1 | 0.789 | -2.58 | +0.60 | -0.22 | +0.09 | -0.01 | -0.06 |

### Ranking of the areas

An area is ranked by the median over problems of (mplcp - winner) in that area as a percentage of the winner's total instructions; `n>0` counts problems where mplcp executes more in that area; the last two columns give the area's median share of each solver's own solve.

| rank | area | median excess (% of winner instr) | n>0 of 42 | sum of excess (Ginstr) | median mplcp share of its solve (%) | median winner share (%) |
|---:|---|---:|---:|---:|---:|---:|
| 1 | region build | +2.92 | 36 | +2.58 | 7.9 | 3.7 |
| 2 | setup and other | +1.28 | 28 | -0.80 | 7.7 | 5.6 |
| 3 | copy | +0.59 | 39 | +0.65 | 2.1 | 1.2 |
| 4 | hashing | -0.09 | 6 | -0.34 | 0.1 | 0.2 |
| 5 | allocation | -1.59 | 3 | -2.04 | 4.5 | 5.4 |
| 6 | neighbour search | -13.22 | 3 | -28.36 | 77.5 | 81.2 |

### Ranking at the reprofile's finer areas

The same ranking with the 13 areas of the reprofile. The mplcp-only areas (LP engine, box chain, search stack) have their winner counterpart in the winner's own search areas, so a positive excess there is the cost of mplcp's method set against the winner's, not of a shared loop.

| rank | area | median excess (% of winner instr) | n>0 of 42 | sum of excess (Ginstr) | median mplcp share (%) | median winner share (%) |
|---:|---|---:|---:|---:|---:|---:|
| 1 | box chain | +18.43 | 31 | +31.74 | 28.1 | 5.3 |
| 2 | search stack (mplcp) / search (winner) | +8.85 | 42 | +14.73 | 10.5 | 0.0 |
| 3 | region build | +2.92 | 36 | +2.58 | 7.9 | 3.7 |
| 4 | linear algebra | +0.66 | 34 | +1.23 | 1.2 | 0.2 |
| 5 | copy | +0.59 | 39 | +0.65 | 2.1 | 1.2 |
| 6 | setup | +0.49 | 23 | -2.10 | 6.1 | 5.3 |
| 7 | DAQP | +0.46 | 27 | -8.02 | 1.3 | 0.0 |
| 8 | other | +0.03 | 29 | +0.08 | 0.2 | 0.1 |
| 9 | pdaqp-specific | +0.00 | 0 | +0.00 | 0.0 | 0.0 |
| 10 | combinatorial / graph | +0.00 | 0 | -0.60 | 0.0 | 0.0 |
| 11 | hashing | -0.09 | 6 | -0.34 | 0.1 | 0.2 |
| 12 | allocation | -1.59 | 3 | -2.04 | 4.5 | 5.4 |
| 13 | LP engine | -38.13 | 1 | -66.21 | 32.5 | 71.4 |

Group D has no row in any of the excess tables: the goal-status-7 reprofile ran the winners under callgrind only when both solvers took at most 3 s, and every D problem is above that for at least one solver.

## 9. Losers not run under callgrind (existing `degen_profile` class shares)

mplcp's share of time per class of work in one instrumented solve (goal-status-7 data, `deg/<problem>.mplcp.txt`; classes: search = index-first, nondegenerate and boundary steps and the zero-region steps that find a neighbour; failed builds; build (thin and other); setup; bookkeeping). The code of these paths is the same as in the run problems, so the group's kernels (section 5, groups D and B) apply; the shares tell how much of the solve they can touch.

| problem | group | params | regions | GS8 ratio | ms | search % | failed builds % | build (thin) % | build (other) % | setup % | bookkeeping % |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N4 | D | 8 | 16342 | 0.742 | 10924 | 13 | 11 | 37 | 39 | 0 | 1 |
| rand_t10_x6_m24_s0 | D | 10 | 71221 | 0.771 | 17357 | 21 | 0 | 1 | 76 | 0 | 2 |
| pop_028 | D | 8 | 82118 | 0.820 | 24140 | 17 | 0 | 1 | 80 | 0 | 2 |
| pop_091 | D | 7 | 145023 | 0.720 | 29239 | 18 | 0 | 1 | 79 | 0 | 3 |
| pop_032 | D | 8 | 178950 | 0.741 | 51901 | 22 | 0 | 1 | 75 | 0 | 2 |

## 10. Caveats

- Callgrind counts instructions, not cycles. A spot with a high share can still be cheap (high IPC) and one with a low share costly (mispredicts, dependent chains); the mispredict and trip columns are the only hints of that, both from simulation (`--branch-sim` models a simple predictor, not the EPYC's). All ceilings are share times an assumed cut and are estimates; they sum over a group's spots only if the spots are independent, and gains in time can be smaller than in instructions (chain-simd) or larger (chain-colmajor).
- The winners are the goal-status-7 tables (code unchanged). Seven problems have no winner table (the winner's solve was over 3 s in GS7). For 5 of the 42 problems with a table (pop_080, pop_098, pop_016, pop_065, rand_t8_x5_m20_s0) the goal-status-8 winner has no goal-status-7 table, and `analyze.py` (lines 204-213) falls back to another complete solver's table, still labelled "winner"; treat their rows in sections 7 and 8 as a comparison with that solver.
- `trip` is an estimate from branch counts; `exec/call` mixes all enclosing loops. Trip counts of the box chain (n = 6 to 12 columns, m = 33 to 45 rows) are read from the code, the counts only confirm them.
- Several hot spots are shared with the winners (LP engine, `min_eigenvalue_sym`, `test_set`, `propagate_box`). A saving there lowers both sides of the ratio, and the side that spends more instructions in the shared code gains more. For the LP engine that is the winner: it spends 71% of its (larger) solve there against mplcp's 32.5% (section 8, excess -38%), so a proportional cut saves the winner about 2.5 times as many instructions as mplcp and RAISES mplcp's ratio (review estimate for group B with LP1 at 50%: instruction ratio 0.88 to about 1.00). Shared fixes help mplcp's ratio only where mplcp spends more there than the winner (corrected after review; an earlier version of this caveat had the direction wrong).

## 11. Files

- Scripts: `bench/hotkernel_census/` (`mk_set.py`, `sync.sh`, `cg.sbatch`, `reduce.sbatch`, `reduce.py`, `analyze.py`, `sugg.py`, `excess.py`, `check_pop021.py`, `report.py`, `show.py`). Order: `sync.sh`; build `solve_cg` (profiling) with `~/rpopt/ci/build_job.sbatch`; `sbatch --array=0-48 cg.sbatch man_cg.txt`; `sbatch --array=0-48 reduce.sbatch man_cg.txt`; rsync `out/red` to `bench/results/mplcp_hotkernel_census_raw/red`; `analyze.py`; `report.py`.
- Raw data reduced to what the scripts need: `bench/results/mplcp_hotkernel_census_raw/red/<problem>.json.gz` (per-key instruction, branch and loop data) and `.self.txt.gz` (callgrind function table), `hotspots.json`. The callgrind files stay on Negishi in `~/rpopt/hotkernel-census/out/cg`.
- Figure: `bench/results/mplcp_hotkernel_census.pdf` (vector).
