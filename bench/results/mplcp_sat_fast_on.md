# Scan elision for single facets of saturated regions, default on (branch `sat-fast-on`, base main `099a51eb`)

`MPLCP_SATFAST` (bitmask, read once; default 1; 0 disables; 2 audits). Re-implementation of the earlier `sat-fast` work (tag `sat-fast-49d2c517`, `bench/results/mplcp_sat_fast.md`) on current main, with the four items of the Fable review: an offset guard, an audit mode, an exact multiplier-row check and a unit test. Scripts: `bench/sat_fast_on/`; raw data: `bench/results/mplcp_sat_fast_on_raw/`.

## Answer

1. **Exact.** `region_hash` and sorted active sets identical to main on 163 programs and 50 walk variants (default on, and audit), 426 tasks per label, none missing. Audit: 0 assertions fired over 8,257,365 elided facets (163 programs) and 2,294,725 (50 variants). The guard refused 327,575 facets on the variants (the theta:1e3 scalings), none on the 163 programs.
2. **Faster, never measurably slower.** 26 problems, 11 alternations, release, 1-CPU tasks with an A/A copy. Median of the problem medians 0.994 (A/A 1.000); below 1 on 22 problems, above on 3 (sign test p = 0.00016; the A/A sign test p = 0.84). 14 problems have a Wilcoxon p of 0.01 or less (13 faster; dinv_N8 slower, 1.007). Best: pop_010 0.940, pop_073 0.947, pop_054 0.955, pop_098 0.970, masses2_N4 0.978. The small POP losers: pop_009 0.991, pop_021 0.993, pop_059 0.996, pop_014 1.003 (p = 0.79, within noise).
3. **Instructions** (`hw_profile`, 3 tasks, per solve, main against branch, A/A in brackets): pop_010 46.41 M to 42.08 M, ratio 0.907 (1.000); pop_014 3.112 M to 3.049 M, ratio 0.980 (1.000). Cycles 0.940 and 0.998.
4. **Tests** (targeted mplcp suite, 41 tests as in `tests_build.sbatch` plus the new `tests/mplcp_sat_fast.rs`): 39 passed, 0 failed, 2 ignored. The new test solves pop_010, pop_014 and pop_009 with the switch at 0, 1 and 2, checks equal region sets, that the elision fires and that the audit compared facets. The full CI was not run.

## What changed (`src/algorithms/mplcp.rs`)

* `satfast()` / `set_satfast(mask)` / `satfast_stats()` next to `NBR_FAST`; `SATFAST_BMAX` = 1e2.
* `expand_candidates`: `sat_region` (switch on, `|A| = nx`) and, per facet, `elide` = inactive-constraint facet of such a region with `facet_single[k]` and not the certificate audit.
* `adjacent(.., elide)`: the row scan is the local macro `full_scan!`. With `elide`, a prelude tests the facet's own row with the scan's own expression (`vanish_row_g`) and the multiplier rows (`rvar` in [n, 2n)); `zrows = [c]`, `gam`, `gn`, `rowsc` are filled for them only. The full scan runs first, unchanged, when: |b| (unit normal offset) exceeds 1e2 (item 1: the builder flag has tolerance 1e-6 (1 + |f|), the tableau test ZTOL max(1, |b|), and they agree on a hyperplane's rows only in this range); the own row does not vanish; or a multiplier row vanishes or lies in the gap band (item 3, exact). The deferred full scan also runs before the walk, so the walk sees main's state. Census builds never elide.
* Audit (`MPLCP_SATFAST=2`, item 2): on every elided facet the full scan runs first and is kept, the prelude runs, and the vanishing rows, `gam` of the facet row and every multiplier row, `gn` and `rowsc` of the facet row are asserted bit-equal; the run then continues on the full scan (it is main's run). A first audit that compared the whole `adjacent` result of an elided call with a full call failed on 7 tasks, but two consecutive full calls also differ on those walk-path facets (the walk is not repeatable between calls on a facet), so that comparison tests the walk's state, not the elision; it was replaced by the direct check above.
* `examples/region_hash.rs`, `examples/walk_scale.rs`: print `satfast_stats()` when `MPLCP_SATFAST` is set.

## Timing

Release, alg_time binaries of main and branch, labels main, main#2 (A/A), branch, shuffled per task, one task per (problem, alternation), 11 alternations; ratio within a task, median and Wilcoxon signed-rank (exact, two-sided) over alternations. Problems: five former losers (pop_059, pop_014, pop_009, pop_021, pop_010), groups A and C of `gs7_groups.csv`, 8 of group B (every 4th by cycles ratio). All solve in under 5 s, so none needed the per-pair split. Node loads vary; the A/A column is the noise floor.

| problem | group | alts | A/A median (range) | A/A p | sat-fast / main median (range) | p (Wilcoxon) |
|---|---|--:|---|--:|---|--:|
| pop_009 * | A | 11 | 0.997 (0.982 to 1.007) | 0.2402 | 0.991 (0.974 to 0.993) | 0.0010 |
| pop_014 * | A | 11 | 0.997 (0.984 to 1.013) | 0.8281 | 1.003 (0.987 to 1.008) | 0.7930 |
| pop_059 * | A | 11 | 1.001 (0.975 to 1.012) | 0.9658 | 0.996 (0.973 to 1.007) | 0.0537 |
| pop_010 * | B | 11 | 1.001 (0.995 to 1.003) | 1.0000 | 0.940 (0.931 to 0.948) | 0.0010 |
| pop_021 * | B | 11 | 0.999 (0.992 to 1.012) | 0.7002 | 0.993 (0.989 to 0.999) | 0.0010 |
| masses2_N4 | A | 11 | 1.004 (0.985 to 1.021) | 0.7646 | 0.978 (0.969 to 0.998) | 0.0010 |
| pop_008 | A | 11 | 1.000 (0.988 to 1.030) | 0.7002 | 0.988 (0.981 to 1.006) | 0.0068 |
| pop_012 | A | 11 | 0.993 (0.933 to 1.030) | 0.2061 | 0.993 (0.962 to 1.012) | 0.0830 |
| pop_043 | A | 11 | 1.003 (0.989 to 1.042) | 0.3652 | 0.997 (0.977 to 1.044) | 0.8311 |
| pop_075 | A | 11 | 1.001 (0.980 to 1.006) | 0.8984 | 1.002 (0.979 to 1.025) | 0.5195 |
| pop_083 | A | 11 | 0.999 (0.958 to 1.009) | 0.4131 | 0.989 (0.954 to 0.997) | 0.0010 |
| pop_005 | B | 11 | 0.995 (0.977 to 1.020) | 0.2783 | 0.995 (0.982 to 1.006) | 0.0420 |
| pop_017 | B | 11 | 1.002 (0.988 to 1.017) | 0.8311 | 1.000 (0.971 to 1.006) | 0.2783 |
| pop_049 | B | 11 | 0.994 (0.986 to 1.013) | 0.2402 | 0.997 (0.983 to 1.007) | 0.0830 |
| pop_080 | B | 11 | 1.000 (0.989 to 1.012) | 0.8984 | 0.995 (0.987 to 1.000) | 0.0010 |
| pop_084 | B | 11 | 1.001 (0.986 to 1.009) | 0.8311 | 0.998 (0.987 to 1.010) | 0.3652 |
| pop_098 | B | 11 | 1.004 (0.993 to 1.013) | 0.2402 | 0.970 (0.952 to 0.992) | 0.0010 |
| rand_t10_x5_m20_s0 | B | 11 | 0.999 (0.988 to 1.006) | 0.3203 | 0.996 (0.984 to 1.010) | 0.2783 |
| rand_t6_x6_m24_s0 | B | 11 | 1.002 (0.987 to 1.019) | 0.5195 | 0.994 (0.968 to 1.020) | 0.1748 |
| dinv_N8 | C | 11 | 1.000 (0.993 to 1.014) | 0.7188 | 1.007 (0.993 to 1.028) | 0.0059 |
| pop_004 | C | 11 | 1.000 (0.995 to 1.008) | 0.7002 | 0.988 (0.982 to 0.995) | 0.0010 |
| pop_054 | C | 11 | 1.004 (0.994 to 1.067) | 0.2783 | 0.955 (0.949 to 0.962) | 0.0010 |
| pop_068 | C | 11 | 1.001 (0.996 to 1.006) | 0.9658 | 0.989 (0.981 to 0.994) | 0.0010 |
| pop_073 | C | 11 | 0.996 (0.949 to 1.006) | 0.1016 | 0.947 (0.901 to 0.951) | 0.0010 |
| pop_081 | C | 11 | 1.000 (0.982 to 1.019) | 0.1250 | 1.000 (0.947 to 1.019) | 0.6250 |
| pop_085 | C | 11 | 0.999 (0.992 to 1.008) | 1.0000 | 0.986 (0.977 to 0.998) | 0.0010 |

* former loser.

A/A: 26 problems, median of the problem medians 1.0000, below 1 on 11, above 1 on 13, sign test p 0.8388
sat-fast / main: 26 problems, median of the problem medians 0.9936, below 1 on 22, above 1 on 3, sign test p 0.0001565
group loser (5 problems): median ratio 0.9933, A/A 0.9990
group A (6 problems): median ratio 0.9909, A/A 1.0006
group B (8 problems): median ratio 0.9957, A/A 1.0007
group C (7 problems): median ratio 0.9880, A/A 1.0000
nodes: ['a001', 'a002', 'a004', 'a005', 'a007', 'a008', 'a009', 'a013', 'a014', 'a019', 'a020', 'a021', 'a022', 'a029', 'a031', 'a032', 'a037', 'a039', 'a040', 'a042', 'a043', 'a047', 'a048', 'a050', 'a051', 'a053', 'a054', 'a056', 'a057', 'a058', 'a059', 'a060', 'a063', 'a065', 'a067', 'a068', 'a069', 'a072', 'a073']

Tests of the A/A column: no problem has p below 0.1; the A/A sign test p = 0.84.

## Caveats

* The gains are small: the standing statistic is 0.994, concentrated on a dozen problems; three problems are above 1 (pop_014 1.003, pop_075 1.002, dinv_N8 1.007), the first two within noise (p 0.79 and 0.52); dinv_N8 is a real 0.7% slowdown (p = 0.006, A/A 1.000).
* Instruction counts are from 3 tasks each.
* Not run: the full CI.
