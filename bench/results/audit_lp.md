# audit-lp results (Negishi, serial 1-CPU arrays, base ed5a1e9)

Raw: `bench/results/audit_lp/` (`timing.txt` = four tables: t_fin = mpQP and a first mpLP pass with A3 = 45 (the 1.92 on masses5inf_N2), t2 = A3 = 12, t3 = final A3 = 8, t_a3all47 = partial; `counters_mplp.txt`, `gap.txt`). Sets are on Negishi (`/scratch/negishi/hsuhsing/auditlp/out/{lp,mq,gr}`). Builds: job name `al_build`, singleton, one target directory per tag under scratch (deleted at the end). Tags: base = ed5a1e9; fin = A1 code final, A3 = 45; fin2 = A3 = 12; fin3 = final (A3 = 8; only the mplp_lex default differs from fin).

## 1. Region sets against ed5a1e9 (sorted sets)

| set | result |
|---|---|
| mplcp, 163 problems (157 plus 6 of 12 to 30 parameters) | 163 identical (fin) |
| graph, same 163 | 163 identical (fin) |
| mplp_lex, 57 distinct mpLPs (`problems_lp`, `problems_lp_highdim`) | 57 identical (fin3); with the thin-facet release on (A3 bit 2): 56 identical, `masses15inf_N1` +1 region |

The gained region (basis [5, 23, 77]): Chebyshev radius 2.6e-8; `extra_regions` (QP at its centre) gives the same active set; it is not contained in the 81 existing regions. It was dropped by the `radius <= 1e-9` facet skip. No region lost anywhere.

## 2. Counters of the A3 paths on `masses15inf_N1` (mplp_lex)

| counter | ed5a1e9 | A3 bits 1+2+4+8 (47) | final (8) |
|---|---:|---:|---:|
| lex solves Infeasible (boundary of the feasible parameter set) | not counted (118 failed solves) | 885 | 115 |
| Stalled, final / retries / recovered | 3 (inside the 118) | 131 / 262 / 0 | 3 / 0 / 0 |
| Singular, Unbounded | 0 | 0 | 0 |
| thin facets (radius <= 1e-9) | 1209 skipped | 1247 released, 9 built a region (1 new set) | skipped, counted |
| builds None with an LP undecided | 148 (basis kept in `seen`) | 164 released | 148, kept |
| Infeasible contradicted by an LP inside Theta (bit 16 check) | | 0 (31 outside Theta: unrecognised Theta facets) | |
| ambiguous direct-crossing pivots sent to the LP path (bit 8) | | 0 | 0 |

So of the 118 failed lex solves of #112, 115 are legitimate Infeasible and 3 Stalled; none is spurious. Other mpLPs: stalls recovered 230 of 4820 retries on `masses5inf_N2`, 8 of 4062 on `masses6one_N1`, no set change (`counters_mplp.txt`).

## 3. Coverage (hit-and-run 4000, masses15inf_N1)

137 uncovered at every setting (`gap.txt`: ed5a1e9, every bit alone and all together, retry levels 1 and 2). Region count 81, or 82 with the thin release. **A3 does not explain #112.**

## 4. Farkas acceptance counters (fin, all problems)

| set | accepted rays | on an assumed box | with less than a factor 100 of headroom |
|---|---:|---:|---:|
| mplcp, 163 | 21,789,414 | 954,042 (4.4%) | 58,622 (0.27%; masses5_N4 24,823, masses4_N5 23,739) |
| graph, 163 | 34,516,693 | 1,547,689 (4.5%) | 4,970 (0.014%) |
| mplp_lex, 57 | 3,069,484 | 303 | 65 |

(first pass; the A1 code is identical in fin). All benchmark parameter sets have `|b_t| <= 192`, against R = 1e4.

## 5. Paired serial timing (median of 4 alternations; A/A = same binary twice)

mpQP (fin; the mpQP code is unchanged in fin3): masses4_N3 mplcp 0.999, graph 1.000; pop_005 mplcp 1.009, graph 1.010; masses15_N2 mplcp 0.997; rand_t12_x5_m20_s0 mplcp 0.997. Median over the six 1.002, A/A 1.001. (A first pass that scanned the rows on every call gave 1.016 to 1.043 on the same problems; the scan is now skipped when the box is fully declared.)

mpLP: final (fin3, 3 problems) median 0.988 (A/A 0.993); fin2 (12 problems, A3 = 12) median 1.000 (A/A 0.999). Single results: masses15inf_N1 1.110 with A3 = 12 (released builds, now off), 0.988 final; masses5inf_N2 1.924 with A3 = 45 (stall retries), 1.000 with 12, 0.991 final. Noise: A/A of single heavy problems ranges 0.89 to 1.03.

## 6. Tests (Negishi, one task per test, gate profile)

82 tests: lib `solver::`, `boxlp::`, `mpqp_utils::`, `program::`, `utils::`; test binaries `all` (mplp_lex, mplp_graph_gaps, reduction, mplcp, lp, farkas), `lp_status`, `box_118`, `box_cut`, `mplp_lex_enum`, `mplcp_certificate`, `mplcp_undecided`, `mplcp_rows`, `duplicate_rows`, `mplcp_tableau_law`. 82 passed, 0 failed on fin2 (fin3 differs by one default). The first run had one failure, `audit_row_norm_1e8_is_feasible_in_every_path`: it asserted feasibility, but the small path answers Undecided on that system (no wrong Infeasible). The test now asserts "never Infeasible"; audit-lp-fix measured the answers (lp_feasible false, lp_feasible_point None, tableau path: all Undecided) and asserts exactly that. Slow tier not included.
