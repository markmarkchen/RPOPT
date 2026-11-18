# Box chain: packed row updates (`chain-simd`), result: exact, but 0.3% faster, not worth merging

Base main `8a583f20`; branch `chain-simd` (one change in `src/boxlp.rs`). Negishi, AMD EPYC 7763, release (fat LTO, `target-cpu=native`); scripts in `bench/chain_simd/`.

## Answer

1. **The update loops were not packed for the sizes that occur.** In main's `box_chain_cut`, the `*x -= c * a` loops (`zip`, lines 848, 859, 867) vectorise to a 16-element body (four ymm `vmulpd`/`vsubpd`, no FMA) that is entered only for n >= 16; the problem rows have n = 7 to 10, so they run the scalar remainder. The same holds for `fill_r` (`*x += aq * wi`).
2. **Change:** `sub_scaled` and `add_scaled` process four lanes per chunk (`chunks_exact(4)`) with a scalar tail of at most three. Each element still gets one multiply then one subtract (or add): bit-identical, no FMA (`vfmadd`/`vfnmadd` count 0 in both binaries). The new asm has a one-chunk ymm loop (`vmulpd`, `vsubpd` on ymm) plus a three-step scalar tail with a runtime overlap check; main has only the 16-element body (scalar `vsubsd` count in `box_chain_cut`: 45 before, 27 after).
3. **Gate:** sets and region_hash identical to main on 163 programs and 50 walk variants (0 differ, 0 missing). Tests (private gate-profile build): 39 of 39 pass (`box_cut`, `box_118` with `--ignored`, `mplcp_guard_frac`, `mplcp_chain_skip`, `mplcp_certificate`, the boxlp lib tests, and the other mplcp tests of the `alloc_cut` list).
4. **Timing** (1-CPU tasks, release; `main`, `main#2` (A/A) and `br` in shuffled order; 9 alternations per problem; ratio inside the task, median):

| problem | A/A | chain-simd / main (min..max) |
|:--|--:|:--|
| pop_021 | 1.001 | 0.997 (0.973..1.014) |
| pop_010 | 1.000 | 0.997 (0.985..1.032) |
| pop_017 | 0.999 | 0.995 (0.984..1.009) |
| pop_086 | 1.001 | 0.993 (0.987..1.017) |
| pop_090 | 1.000 | 0.993 (0.974..1.001) |
| pop_097 | 1.008 | 0.998 (0.985..0.999) |
| masses4_N3 | 1.001 | 1.000 (0.992..1.014) |
| rand_t6_x5_m20_s1 | 1.002 | 0.994 (0.978..1.009) |
| rand_t8_x5_m20_s0 | 1.002 | 0.991 (0.978..1.001) |
| rand_t8_x5_m20_s1 | 1.000 | 0.997 (0.985..1.007) |
| rand_t10_x5_m20_s0 | 0.999 | 0.999 (0.983..1.016) |
| rand_t12_x5_m20_s0 | 1.003 | 0.998 (0.986..1.006) |
| rand_t16_x5_m15_s0 | 0.999 | 0.999 (0.989..1.020) |

Median over the 13 problems: 0.997 (A/A 1.001). A gain of 0.3% is at the noise floor of single problems (A/A ranges reach 0.97 to 1.04).

5. **Instructions** (callgrind, `solve_cg`, solves only): pop_021 3.595 G to 3.493 G for 5 solves (-2.8%); pop_010 0.989 G to 0.996 G for 20 solves (+0.8%: n = 8 gives two chunks and no tail, and the overlap checks cost as much as the scalar loop did). Simulated branch mispredicts are in `out/cg/*.self.txt` on Negishi.

## Where the chain's instructions go (pop_021, main, per solve)

The box chain (`boxlp`, mplcp-only) is 245 M of 719 M instructions per solve. `engine_bound_mode` (23.9 M, `lp_core::rev::iterate`) and the LU calls `Lu::new_with` / `solve_into` (4.4 M + 6.2 M, linalg) are shared code and outside this 245 M. The line-level counts of `hotlines.py` cover only `boxlp.rs` lines; the rest of `box_chain_cut`'s self cost sits on inlined library lines (zip.rs, index.rs, arith.rs), which is why line 848 alone (16.6 M) understates the row updates.

| item | M instructions |
|:--|--:|
| row updates of R, W, y (lines 848, 859, 867 with their zip.rs and arith.rs lines) | about 71 (9.9% of the solve) |
| ratio test passes 1 and 2 (lines 796 to 833, with iter.rs and take.rs lines) | about 26 |
| slack and nz pass (lines 837 to 843) | about 19 |
| candidate bookkeeping (lines 844 to 851) and bounds checks (index.rs) | about 25 |
| `certify`, head of `optimise`, `dot` | about 32 |
| other inlined library lines, not attributable without `--dump-instr=yes` | about 55 |
| self cost of `fill_r` 9.5, `gs_add` 3.0, `init_state` 1.9, `fill_w` 1.3, `shared_start` 1.5 | 17 |

Only the row-update figure is pinned down (the main-to-branch difference); the other splits are the review's estimates (`docs/review/reviews/chain-simd.md`). On pop_010 the chain is 10.4 M (plus 0.5 M) of 49.4 M.

The change cut `box_chain_cut`'s self cost from 227.9 M to 208.5 M and it still spends about 50 M on the row updates; the three-element tail alone (line 469) is 15.6 M. A 2.8% cut in solve instructions gave 0.3% in time, so instruction counts overstate the time gain here.

## Decision

Exact and cheap, but the gain is within noise. Not recommended for merge; the code stays on a tag only.

## Next lever (the review's)

- **Column-major R** (not a transposed copy, which would double the update): the scans of column `li` become contiguous, and the update becomes n column updates of length m = 33 to 45, long enough for the packed body. Bound about 120 M, 17% of pop_021 and roughly 10% of pop_010 (scaled, not measured); realistic 6 to 10% of instructions, less in time. Bit-identical if rows with a zero entry stay skipped or masked; unmasked, a -0.0 can become +0.0. Prototype it only with paired timing as well as region_hash, after one callgrind task with `--dump-instr=yes` to attribute the 55 M.
- **Incremental `init_state`** (18.1 M inclusive, 2.5%): reuse across calls changes the start basis, so it is not bit-identical; below the bar.
- **Skipping the `fill_w` / `fill_r` refreshes** (8.5 M, 1.2%): not bit-identical; rejected.

Raw files on Negishi: `~/rpopt/chain-simd/out/{gate,time,cg}`, asm in `~/rpopt/chain-simd/asm`.
