# Box chain: R stored column-major (`chain-colmajor`), result: exact, median 0.961 over 13 problems (also over the 11 controls)

Base main `8a583f20`; one change in `src/boxlp.rs` (`Scr::r`, `fill_r`, the pivot loop of `optimise`). Negishi, AMD EPYC 7763, release (fat LTO, `target-cpu=native`); scripts in `bench/chain_colmajor/`.

## Answer

1. **Attribution (callgrind `--dump-instr=yes`, main `solve_cg`, pop_021, `bench/chain_colmajor/attr.py`).** `box_chain_cut` self is 227.9 M per solve: 85.6 M on `boxlp.rs` lines, 142.3 M on inlined library lines (zip, index, arith, iter), each charged to the nearest preceding `boxlp.rs` line in address order. The rank-one update of R (lines 844 to 851) is about 87 M with its library lines (848: 16.6 + 31.2; 846: 3.3 + 14.4; 845: 4.4 + 6.7; 850: 1.1 + 4.4); the ratio-test lines 796 to 807 about 28 M; the slack and nz pass 837 to 843 about 22 M. So the strided column scans and the length-n row updates (a scalar remainder loop with bounds checks) are about 135 M of 719 M per solve; column-major could plausibly cut well over 5%.
2. **Change.** R is column-major (entry (j, q) at `q*m + j`). The ratio test and the slack pass read column `li` contiguously. Pass 1 copies column `li` to `rl` and computes `cv = rl / ali` for all rows (packed `vdivpd`); pass 2 updates each column q != li as `x = if rl != 0 { x - cv*alpha[q] } else { x }` (select, so a row with a zero multiplier keeps its value exactly, `-0.0` included), and column `li` becomes `cv` where `rl != 0`. `fill_r` keeps the same terms in the same order per element (scatter into columns). W and y stay row-major. No env switch: both layouts would double the pivot code, so it is unconditional and rests on the gate.
3. **Asm** (`box_chain_cut`, profiling build): main has 15 `vmulpd ymm` and 19 `vsubpd ymm` (the n >= 16 body, not entered for n = 7 to 10), 0 `vfmadd`; the branch has 13 and 16 `ymm` plus a packed `vdivpd ymm` and `vblendvpd ymm` for the select over m = 33 to 45 rows, 0 `vfmadd`; scalar `vsubsd` 45 to 37.
4. **Gate.** Sets and region_hash identical to main on 163 programs and 50 walk variants (0 differ, 0 missing). The box-loops capture replay was not rerun (the region sets are equal on all 213 runs). Tests, private gate-profile build, one task per test with `--include-ignored`: 40 of 40 pass (`box_cut`, `box_118` including the ignored test, `mplcp_guard_frac`, `mplcp_chain_skip`, `mplcp_certificate`, the boxlp lib tests and the other mplcp tests of the `alloc_cut` list).
5. **Instructions** (`hw_profile`, 2 alternations, identical within 0.01%): pop_021 3.584 G to 3.304 G for 5 solves (-7.8%; cycles 1.237 G to 1.162 G, -6.1%); pop_010 970.4 M to 954.2 M for 20 solves (-1.7%; cycles -3.7% in 2 alternations; the result for pop_010 is the timing, 0.984 over 9 alternations). Cycles fell more than instructions here (contiguous loads replace strided ones, one packed division replaces up to four scalar), the reverse of chain-simd, where an instruction cut overstated the time gain.
6. **Timing** (1-CPU tasks, release; `main`, `main#2` (A/A) and `br` in shuffled order; 9 alternations per problem; ratio inside the task, median, min..max):

| problem | A/A | colmajor / main |
|:--|--:|:--|
| pop_021 | 0.998 | 0.950 (0.943..0.980) |
| pop_010 | 1.000 | 0.984 (0.965..0.989) |
| pop_017 | 1.003 | 0.962 (0.945..0.971) |
| pop_086 | 1.004 | 0.945 (0.939..0.953) |
| pop_090 | 1.007 | 0.977 (0.972..0.985) |
| pop_097 | 1.003 | 0.940 (0.928..0.957) |
| masses4_N3 | 1.001 | 0.988 (0.979..1.060) |
| rand_t6_x5_m20_s1 | 0.996 | 0.950 (0.932..0.988) |
| rand_t8_x5_m20_s0 | 1.002 | 0.932 (0.912..0.943) |
| rand_t8_x5_m20_s1 | 1.005 | 0.961 (0.952..0.968) |
| rand_t10_x5_m20_s0 | 1.002 | 0.954 (0.930..0.960) |
| rand_t12_x5_m20_s0 | 1.000 | 1.000 (0.994..1.009) |
| rand_t16_x5_m15_s0 | 0.997 | 0.993 (0.987..0.998) |

Median over the 13 problems: 0.961; over the 11 controls other than pop_021 and pop_010: 0.961 (A/A 1.002). rand_t12 (1.000) and rand_t16 (0.993) are flat and within the A/A range: for rand_t16, m = 15 < n = 16, so a column is no longer than a row and the old row update already reached the packed body; for rand_t12 the reason is unexplained (the chain's instruction share was not measured for either). pop_021 needed 11.8% to reach 1 against the fastest complete solver; 5.0% closes about 40% of that. Raw outputs on Negishi: `~/rpopt/chain-colmajor/out/{hw,gate,time}`.

## Not done

Box-loops replay (see 4); W and y remain row-major (n x n, small).
