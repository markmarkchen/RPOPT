# Mix ceiling: is settling facets by certified global tests (C) cheaper than mplcp's facet search (F) in saturated regions? (task #125, main a442f34)

Measurement only, no solver change. Instrumentation is behind the existing feature `radius_split` (off by default): `mix_facet` in `src/algorithms/mplcp.rs`, `pdaqp::MixTester`, `bprof::mix`, example `examples/mix_ceiling.rs`, report `bench/mix_ceiling_report.py`. Branch `mix-ceiling`.
Serial, one 1-CPU Negishi task per problem (AMD EPYC 7763, shared nodes, loads 8 to 101 at start, one cold solve each), release build with fat LTO (binary md5 06a167a1, array 46026826 after build 46026825). Raw records (little-endian f64, 16 per record, layout in `bench/mix_ceiling_report.py`): `/scratch/negishi/hsuhsing/mixceil/out`; the build directory is deleted.

## Answer

**Do not build the mix.** The hypothesis is true only in the accounting that charges F with a cost C would also pay; net of that, C is not cheaper, a saturation threshold cannot pick the regions where it would be, and C as defined misses regions of the final solution.

1. **Ceiling (C pays its tests only, F pays the whole facet search, the accounting of the old census).** Over the 26 losers the per-region oracle is 8.4% of the solve (time-weighted; 12.2% as a mean of per-problem shares), the facet-level ceiling a little above it (12.8% mean of shares). This agrees with the old masses numbers (15.0% and 6.9%). 92% of it sits in regions with abs(A)/nx at or above 0.95, which are 78% of the losers' regions. Rank-1 answered facets take 7% to 27% of the solve; the certified tests of the same eligible facets would take 1.3% to 26%.
2. **Net (C also pays the classification of the facet, which it needs to know the facet is Case-1 or tie-free rank-1).** The classification is what F spends on a Case-1 facet, and the prologue (vanishing rows, pivot class, multipliers, tie test) is most of what F spends on a rank-1 facet. What C can replace is only the member tests of the rank-1 facets (`rank1_members_flat`: polytope, cuts, witness, DAQP, LP). The per-region oracle falls to **1.7% of the solve** (time-weighted, 26 losers; 2.0% mean of shares), the facet-level ceiling to 2.6% (mean of shares). Case-1 facets can never gain: F spends nothing on them beyond the classification.
3. **Threshold rule on abs(A)/nx.** In the ceiling accounting a threshold of 0.8 to 0.99 captures 68% of the oracle (5.7% of 8.4%) and C everywhere 73% (6.1%). In the net accounting **every threshold loses**: -1.5% to -1.9% of the solve on the 26 losers (-0.8% to -2.7% on the winners), best global threshold = F everywhere (0.00%). Saturation does not locate the regions where C wins: on the rand problems with 8 and 10 parameters the net oracle is 1.1% to 3.1% but nearly all regions are at or above 0.8, and C everywhere loses 7% to 11% of the solve. With its own best threshold a problem gains only on the small pop problems (under 10 ms, within the noise below) and on masses (0.9% to 2.3%, at threshold 0.5, i.e. C everywhere); the large pop and rand problems gain nothing, and masses is where C is incomplete (point 4).
4. **Agreement: C does not find everything F finds.** Counting distinct sets F emitted at Case-1 and rank-1 facets that C calls LICQ-violated or empty: 13,339 and 5,830 sets, of which 4,779 and 2,846 are regions of the final solution (Table 5). Share of the final regions that a C-settled facet would not have found: masses4 and masses5 14% to 34% (masses4_N3 22%, masses4_N4 24%, masses5_N3 34%), masses3_N2 3.6%, pop_007 4.5%, rand_t10_x6_m18_s0 1.2%, pop_017 0.9%, pop_097 and rand_t10_x5_m20_s1 0.5%, all other problems under 0.4% (most 0). Two causes show in the verdicts: regions whose active set violates LICQ (a degenerate vertex: pop_007 has 416 such regions at Case-1 facets, masses4_N3 169, masses4_N4 546, masses5_N3 227), and thin regions that DAQP calls empty. Conversely C calls nonempty 7,392 sets F did not emit at that facet, 7,048 of them regions of the final solution (found elsewhere) and 344 not in the final solution (for example pop_065 13, masses4_N3 19, masses5_N3 40). The Lean theorem `reach_mixed_facets` assumes C finds every unexplored neighbour across the facets it settles; this C does not on degenerate and thin regions, so a mix would need F as a fallback exactly where C returns LICQ-violated or empty, and that is where the time goes.

**Expected gain if built: at most 1.7% of the solve with a perfect oracle, about -1.5% with a saturation threshold, and not complete on masses.** The gain that exists is in the member tests of rank-1 facets (4% to 15% of the solve on the largest losers, rand_t8/t10), so any further saving belongs inside `rank1_members_flat` (the cost study `mplcp_rank1_cost.md` already took the flat loop and the two-row test), not in a switch to C.

## Method

* **Problems (32).** The 26 problems above 1.07 in `mplcp_gap_ledger.md` (17 pop, 4 rand, 5 masses), plus 6 winners: pop_049, pop_053, pop_056, rand_t6_x5_m20_s0, rand_t10_x6_m18_s0, masses5_N2. One cold solve each on the default configuration, default `MPLCP_R1COST` mask (14).
* **Phase timers under the default mask.** The default mask's flat member loop skips the rank-1 phase timers (bprof slots 1 to 5), so none of them is used. Instead, two timers that run under every mask: the whole `adjacent` call per facet (F), and the call of `rank1_members_flat` (the member tests). The difference F minus member tests is the classification prologue. No run used `MPLCP_R1COST=0`.
* **Facet classes** (set inside `adjacent`): 1 Case-1 toggle already in Seen; 2 Case-1 candidate returned; 3 rank-1 answered (tie-free by construction: a tie returns reason 7 and the facet is refused); 4 rank-1 refused, then the walk (time split into the refused attempt and the walk); 0 the rest (no vanishing row, certificate skip, nothing returned). Entry-skipped and index-first-skipped facets cost no search and are outside all classes.
* **C for a facet.** Case-1 candidate: the set A xor {c} if not in Seen. Rank-1 answered: the members A + {c} - {j}, j in P-, that `rank1_inner` found unseen, plus the LICQ test of A + {c} (Seen lookup first). Each set goes through the graph family's certified test `pdaqp::test_set` (LICQ check by the Gram matrix and the parallel-row mask, then DAQP with a checked certificate, LP on breakdown), timed in place in the same run, after F finished on the facet. The block time includes the set building and the Seen lookups. The instrumented solve time is corrected by the time of every `mix_facet` call (set building, tests, comparison, record); the tables use that corrected time.
* **Agreement.** For every facet, F's emitted sets against C's verdicts: F emitted but C says LICQ-violated (kind 1), F emitted but C says empty (kind 4), C nonempty but F did not emit (kind 2), A + {c} of a rank-1 facet that C calls a region (kind 3). Each distinct set is checked at the end of the solve against the final regions (sets mapped to the deduplicated row numbering).
* **Two accountings of the same facets** (eligible = classes 1 to 3). *Ceiling*: C pays its block time, F pays the whole facet time. *Net*: both pay the classification; F's own part is the member tests only (Case-1 facets: nothing), C's part is its block time. Facet-level = sum over facets of max(0, F - C); per-region oracle = sum over regions of max(0, sum over the region's facets of (F - C)), a region choosing F or C wholesale for its eligible facets.
* **Threshold rule.** Regions with abs(A)/nx at or above a threshold settle their eligible facets by C, the others by F; saving = sum over the C regions of (F - C), negative when C is dearer. abs(A)/nx is known at pop time (abs(A) the active set size, nx the number of variables of the QP; no region has abs(A)/nx in [0.9, 0.95) because nx is at most 8 on these pop and masses problems, so the bin is empty by construction).
* **Cost of the switch itself.** In the net accounting it is the classification (above), which dominates; the branch and the Seen lookups are inside the block time. One cost is not measured: a candidate from F's rank-1 facet carries a point on the facet as the hint for the build, and a C candidate would carry the DAQP point instead. A first bound (every C candidate charged a start LP at the measured mean start-LP cost) was dropped: the START phase runs for few builds and its mean is not a usable estimate. It would only lower the net numbers.
* **Noise.** Each problem is one cold solve. Problems under about 10 ms (pop_009, pop_014, pop_059, pop_054, pop_073 and the other 4 to 8 parameter pop problems) move by up to 8 points of the ceiling between two runs (pop_009 11.9% and 18.1%, pop_054 19.4% and 11.1%); problems above 100 ms agree within 0.5 points (pop_097 11.02% and 11.11%, rand_t8_x6_m24_s0 6.93% and 6.99%, masses4_N4 6.43% and 6.42%). The time-weighted rows are dominated by the large problems.

## Tables

### Table 1. Per problem: saturation and the time of the facet search by class (percent of the solve)

| problem | role | params | regions | mean abs(A)/nx | solve ms | Case-1 known | Case-1 candidate | rank-1 answered | (member tests) | rank-1 refused | walk | other | C tests, eligible facets |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_009 | loser | 4 | 63 | 0.885 | 3.4 | 0.00% | 6.51% | 16.71% | 5.46% | 0.00% | 0.00% | 0.03% | 5.37% |
| pop_014 | loser | 4 | 19 | 0.947 | 1.7 | 0.00% | 7.88% | 13.61% | 6.61% | 0.00% | 0.00% | 0.05% | 3.55% |
| pop_059 | loser | 4 | 53 | 0.912 | 3.1 | 0.06% | 4.72% | 17.28% | 8.55% | 0.13% | 9.08% | 0.02% | 4.95% |
| pop_017 | loser | 6 | 4142 | 0.924 | 508.7 | 0.03% | 0.49% | 18.30% | 7.64% | 0.00% | 0.00% | 0.00% | 9.66% |
| pop_021 | loser | 7 | 679 | 0.985 | 100.3 | 0.00% | 0.12% | 25.86% | 13.71% | 0.00% | 0.30% | 0.01% | 15.59% |
| pop_054 | loser | 7 | 20 | 1.000 | 2.4 | 0.00% | 0.60% | 13.11% | 0.68% | 0.00% | 0.00% | 0.00% | 3.60% |
| pop_065 | loser | 7 | 1089 | 0.911 | 166.1 | 0.00% | 0.51% | 13.46% | 2.01% | 0.00% | 0.00% | 0.01% | 5.48% |
| pop_073 | loser | 7 | 23 | 1.000 | 3.3 | 0.00% | 0.47% | 13.35% | 0.95% | 0.00% | 0.00% | 0.00% | 2.95% |
| pop_086 | loser | 7 | 3625 | 0.972 | 778.1 | 0.00% | 0.12% | 19.23% | 5.59% | 0.00% | 0.00% | 0.00% | 5.53% |
| pop_097 | loser | 7 | 20574 | 0.950 | 5597.4 | 0.01% | 0.11% | 18.41% | 6.78% | 0.00% | 0.00% | 0.01% | 7.50% |
| pop_007 | loser | 8 | 12235 | 0.928 | 3496.9 | 0.01% | 0.30% | 16.64% | 4.40% | 0.00% | 0.00% | 0.06% | 7.34% |
| pop_010 | loser | 8 | 36 | 1.000 | 8.2 | 0.00% | 0.14% | 20.88% | 2.53% | 0.00% | 0.00% | 0.07% | 2.82% |
| pop_016 | loser | 8 | 384 | 0.965 | 73.7 | 0.00% | 0.22% | 18.21% | 3.57% | 0.00% | 0.00% | 0.02% | 3.63% |
| pop_027 | loser | 8 | 1472 | 0.906 | 333.0 | 0.00% | 0.28% | 12.88% | 1.49% | 0.00% | 0.00% | 0.00% | 3.47% |
| pop_069 | loser | 8 | 26 | 1.000 | 5.7 | 0.00% | 2.94% | 13.55% | 3.41% | 0.00% | 0.00% | 0.06% | 2.27% |
| pop_090 | loser | 8 | 438 | 0.964 | 95.1 | 0.00% | 0.24% | 18.91% | 2.95% | 0.00% | 0.00% | 0.00% | 3.73% |
| pop_098 | loser | 8 | 269 | 0.953 | 53.6 | 0.00% | 0.42% | 16.65% | 4.05% | 0.00% | 0.00% | 0.01% | 3.46% |
| rand_t8_x5_m20_s1 | loser | 8 | 8737 | 0.982 | 1470.9 | 0.00% | 0.16% | 27.09% | 16.44% | 0.00% | 0.00% | 0.00% | 23.85% |
| rand_t8_x6_m18_s0 | loser | 8 | 9378 | 0.919 | 1336.9 | 0.00% | 0.23% | 23.54% | 13.32% | 0.00% | 0.00% | 0.00% | 23.33% |
| rand_t8_x6_m24_s0 | loser | 8 | 32476 | 0.942 | 6221.5 | 0.00% | 0.17% | 26.27% | 15.53% | 0.00% | 0.00% | 0.00% | 26.43% |
| rand_t10_x5_m20_s1 | loser | 10 | 14849 | 0.982 | 3312.3 | 0.01% | 0.12% | 26.33% | 14.59% | 0.00% | 0.00% | 0.00% | 22.34% |
| masses3_N2 | loser | 6 | 169 | 0.960 | 52.2 | 0.02% | 0.53% | 13.75% | 4.36% | 0.00% | 0.00% | 0.02% | 3.85% |
| masses4_N2 | loser | 8 | 327 | 0.955 | 178.3 | 0.10% | 0.10% | 11.27% | 3.76% | 0.00% | 0.07% | 0.04% | 2.12% |
| masses4_N3 | loser | 8 | 2953 | 0.927 | 1616.0 | 0.31% | 0.14% | 10.64% | 4.24% | 0.00% | 0.06% | 0.08% | 2.79% |
| masses4_N4 | loser | 8 | 16342 | 0.912 | 15285.7 | 0.35% | 0.10% | 8.31% | 3.85% | 0.00% | 0.05% | 0.10% | 2.71% |
| masses5_N3 | loser | 10 | 5273 | 0.934 | 8366.5 | 0.26% | 0.05% | 7.39% | 3.64% | 0.00% | 0.03% | 0.03% | 1.32% |
| pop_049 | winner | 6 | 9341 | 0.854 | 1353.4 | 0.00% | 0.53% | 13.03% | 4.13% | 0.00% | 0.00% | 0.00% | 8.00% |
| pop_053 | winner | 6 | 2441 | 0.855 | 247.9 | 0.00% | 0.49% | 13.44% | 5.57% | 0.00% | 0.00% | 0.00% | 11.17% |
| pop_056 | winner | 7 | 107 | 0.852 | 9.2 | 0.00% | 0.56% | 9.88% | 4.18% | 0.00% | 0.00% | 0.05% | 3.50% |
| rand_t6_x5_m20_s0 | winner | 6 | 1774 | 0.792 | 175.8 | 0.00% | 0.66% | 10.09% | 0.74% | 0.00% | 0.00% | 0.00% | 5.23% |
| rand_t10_x6_m18_s0 | winner | 10 | 15312 | 0.872 | 2546.9 | 0.01% | 0.27% | 16.11% | 5.35% | 0.00% | 0.00% | 0.00% | 7.68% |
| masses5_N2 | winner | 10 | 373 | 0.952 | 174.1 | 0.12% | 0.22% | 9.46% | 1.66% | 0.00% | 0.17% | 0.04% | 1.54% |

"Other" is the facets with no vanishing row, certificate skips and searches that returned nothing outside the four classes; entry-skipped and index-first-skipped facets cost no search. The solve time is the wall time of the instrumented run minus the time of every `mix_facet` call.

### Table 2. Per problem: the ceilings (savings as a percent of the solve)

| problem | role | facet-level, ceiling | facet-level, net | per-region oracle, ceiling | per-region oracle, net | C is cheaper in this share of regions (net) | all regions on C, ceiling | all regions on C, net |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| pop_009 | loser | 18.66% | 3.46% | 18.11% | 2.44% | 18% | 17.85% | 0.09% |
| pop_014 | loser | 18.45% | 5.57% | 18.26% | 5.25% | 16% | 17.95% | 3.06% |
| pop_059 | loser | 17.81% | 6.21% | 17.66% | 5.39% | 26% | 17.11% | 3.60% |
| pop_017 | loser | 11.73% | 2.22% | 11.19% | 1.52% | 34% | 9.16% | -2.02% |
| pop_021 | loser | 18.16% | 7.49% | 16.33% | 5.49% | 62% | 10.40% | -1.88% |
| pop_054 | loser | 11.11% | 0.38% | 11.11% | 0.07% | 5% | 10.12% | -2.92% |
| pop_065 | loser | 10.33% | 0.34% | 9.50% | 0.20% | 4% | 8.50% | -3.47% |
| pop_073 | loser | 11.39% | 0.57% | 11.39% | 0.34% | 4% | 10.87% | -2.00% |
| pop_086 | loser | 14.12% | 1.69% | 13.92% | 1.01% | 26% | 13.83% | 0.06% |
| pop_097 | loser | 11.44% | 1.36% | 11.11% | 0.83% | 19% | 11.03% | -0.72% |
| pop_007 | loser | 12.02% | 1.02% | 11.27% | 0.62% | 13% | 9.60% | -2.94% |
| pop_010 | loser | 18.30% | 1.66% | 18.30% | 1.53% | 6% | 18.20% | -0.29% |
| pop_016 | loser | 15.29% | 2.19% | 15.26% | 2.01% | 8% | 14.79% | -0.07% |
| pop_027 | loser | 10.68% | 0.63% | 9.83% | 0.37% | 7% | 9.68% | -1.98% |
| pop_069 | loser | 14.46% | 2.87% | 14.46% | 2.72% | 4% | 14.22% | 1.14% |
| pop_090 | loser | 15.86% | 1.41% | 15.63% | 1.16% | 6% | 15.42% | -0.78% |
| pop_098 | loser | 13.91% | 2.31% | 13.68% | 1.87% | 14% | 13.60% | 0.59% |
| rand_t8_x5_m20_s1 | loser | 11.70% | 3.40% | 9.98% | 1.96% | 23% | 3.40% | -7.41% |
| rand_t8_x6_m18_s0 | loser | 9.93% | 2.38% | 8.27% | 1.36% | 13% | 0.43% | -10.01% |
| rand_t8_x6_m24_s0 | loser | 9.17% | 2.10% | 6.99% | 1.10% | 10% | 0.01% | -10.90% |
| rand_t10_x5_m20_s1 | loser | 14.70% | 4.54% | 12.97% | 3.10% | 34% | 4.12% | -7.75% |
| masses3_N2 | loser | 10.80% | 2.02% | 10.60% | 1.64% | 18% | 10.45% | 0.50% |
| masses4_N2 | loser | 9.55% | 2.57% | 9.43% | 2.33% | 20% | 9.35% | 1.65% |
| masses4_N3 | loser | 9.00% | 2.69% | 8.80% | 2.31% | 50% | 8.30% | 1.45% |
| masses4_N4 | loser | 6.62% | 2.14% | 6.42% | 1.77% | 48% | 6.05% | 1.14% |
| masses5_N3 | loser | 6.82% | 2.99% | 6.68% | 2.76% | 53% | 6.39% | 2.32% |
| pop_049 | winner | 7.44% | 0.33% | 6.37% | 0.07% | 4% | 5.57% | -3.87% |
| pop_053 | winner | 7.58% | 1.09% | 6.43% | 0.47% | 13% | 2.75% | -5.60% |
| pop_056 | winner | 8.06% | 2.95% | 7.70% | 2.44% | 26% | 6.95% | 0.68% |
| rand_t6_x5_m20_s0 | winner | 8.04% | 0.15% | 6.33% | 0.02% | 2% | 5.53% | -4.49% |
| rand_t10_x6_m18_s0 | winner | 11.09% | 1.50% | 10.16% | 0.96% | 18% | 8.71% | -2.33% |
| masses5_N2 | winner | 8.50% | 1.18% | 8.34% | 1.04% | 12% | 8.26% | 0.11% |
| mean over the losers | | 12.77% | 2.55% | 12.20% | 1.97% | | | |
| mean over the winners | | 8.45% | 1.20% | 7.55% | 0.83% | | | |

Ceiling: C pays its tests only, F pays the whole facet search (the accounting of the old census). Net: C also pays the classification of the facet, so only the member tests of the rank-1 facets are replaced.

### Table 3. By saturation bin of the region (abs(A)/nx known at pop time): all 32 problems

Shares are of the total solve time of these problems (sum over problems), so a bin is weighted by the time it holds.

| bin | regions | share of regions | F search time, eligible facets | C tests | oracle per region, ceiling | oracle per region, net | facet-level, ceiling | facet-level, net |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| < 0.8 | 22851 | 15.0% | 0.82% | 0.46% | 0.53% | 0.05% | 0.63% | 0.08% |
| 0.8 to 0.9 | 19422 | 12.7% | 0.60% | 0.47% | 0.26% | 0.03% | 0.32% | 0.05% |
| 0.9 to 0.95 | 0 | 0.0% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| >= 0.95 | 110040 | 72.2% | 13.73% | 8.00% | 7.60% | 1.57% | 8.17% | 2.09% |

### Table 3. By saturation bin of the region (abs(A)/nx known at pop time): the 26 losers

Shares are of the total solve time of these problems (sum over problems), so a bin is weighted by the time it holds.

| bin | regions | share of regions | F search time, eligible facets | C tests | oracle per region, ceiling | oracle per region, net | facet-level, ceiling | facet-level, net |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| < 0.8 | 17855 | 14.3% | 0.82% | 0.37% | 0.56% | 0.06% | 0.64% | 0.08% |
| 0.8 to 0.9 | 10147 | 8.1% | 0.32% | 0.34% | 0.10% | 0.02% | 0.13% | 0.03% |
| 0.9 to 0.95 | 0 | 0.0% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| >= 0.95 | 97111 | 77.6% | 14.04% | 8.34% | 7.71% | 1.67% | 8.31% | 2.21% |

### Table 3. By saturation bin of the region (abs(A)/nx known at pop time): the 6 winners

Shares are of the total solve time of these problems (sum over problems), so a bin is weighted by the time it holds.

| bin | regions | share of regions | F search time, eligible facets | C tests | oracle per region, ceiling | oracle per region, net | facet-level, ceiling | facet-level, net |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| < 0.8 | 4996 | 18.4% | 0.88% | 1.42% | 0.23% | 0.01% | 0.50% | 0.04% |
| 0.8 to 0.9 | 9275 | 34.1% | 3.68% | 1.91% | 1.96% | 0.14% | 2.38% | 0.28% |
| 0.9 to 0.95 | 0 | 0.0% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| >= 0.95 | 12929 | 47.5% | 10.35% | 4.29% | 6.40% | 0.49% | 6.70% | 0.75% |

### Table 3b. Per problem and bin: regions in the bin, and the per-region oracle (ceiling / net, percent of the solve)

| problem | < 0.8 | 0.8 to 0.9 | 0.9 to 0.95 | >= 0.95 |
|---|---|---|---|---|
| pop_009 | 14: 0.88 / 0.01 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 47: 17.24 / 2.43 |
| pop_014 | 2: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 17: 18.26 / 5.25 |
| pop_059 | 9: 0.04 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 42: 17.62 / 5.39 |
| pop_017 | 986: 0.22 / 0.02 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 2990: 10.97 / 1.49 |
| pop_021 | 23: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 588: 16.32 / 5.49 |
| pop_054 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 19: 11.11 / 0.07 |
| pop_065 | 263: 0.57 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 818: 8.93 / 0.19 |
| pop_073 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 22: 11.39 / 0.34 |
| pop_086 | 261: 0.18 / 0.02 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 3142: 13.74 / 0.99 |
| pop_097 | 3489: 0.69 / 0.04 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 16128: 10.42 / 0.78 |
| pop_007 | 3018: 0.89 / 0.02 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 9118: 10.38 / 0.59 |
| pop_010 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 35: 18.30 / 1.53 |
| pop_016 | 27: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 354: 15.26 / 2.01 |
| pop_027 | 380: 1.40 / 0.06 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 1091: 8.43 / 0.31 |
| pop_069 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 25: 14.46 / 2.72 |
| pop_090 | 31: 0.09 / 0.00 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 402: 15.54 / 1.16 |
| pop_098 | 25: 0.37 / 0.08 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 240: 13.30 / 1.79 |
| rand_t8_x5_m20_s1 | 88: 0.00 / 0.00 | 427: 0.02 / 0.01 | 0: 0.00 / 0.00 | 6263: 9.96 / 1.95 |
| rand_t8_x6_m18_s0 | 830: 0.08 / 0.01 | 2371: 0.86 / 0.15 | 0: 0.00 / 0.00 | 5450: 7.34 / 1.21 |
| rand_t8_x6_m24_s0 | 1782: 0.04 / 0.01 | 6594: 0.60 / 0.13 | 0: 0.00 / 0.00 | 21561: 6.34 / 0.96 |
| rand_t10_x5_m20_s1 | 119: 0.00 / 0.00 | 755: 0.04 / 0.01 | 0: 0.00 / 0.00 | 10652: 12.93 / 3.09 |
| masses3_N2 | 13: 0.26 / 0.03 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 148: 10.34 / 1.61 |
| masses4_N2 | 29: 0.22 / 0.06 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 292: 9.20 / 2.27 |
| masses4_N3 | 598: 0.69 / 0.05 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 2316: 8.11 / 2.25 |
| masses4_N4 | 4884: 0.94 / 0.11 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 11109: 5.48 / 1.65 |
| masses5_N3 | 984: 0.46 / 0.06 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 4242: 6.22 / 2.70 |
| pop_049 | 1443: 0.21 / 0.00 | 3398: 2.06 / 0.02 | 0: 0.00 / 0.00 | 4166: 4.10 / 0.05 |
| pop_053 | 365: 0.21 / 0.01 | 763: 1.49 / 0.16 | 0: 0.00 / 0.00 | 1063: 4.73 / 0.31 |
| pop_056 | 35: 0.44 / 0.11 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 64: 7.25 / 2.32 |
| rand_t6_x5_m20_s0 | 515: 0.67 / 0.00 | 657: 2.00 / 0.00 | 0: 0.00 / 0.00 | 597: 3.66 / 0.02 |
| rand_t10_x6_m18_s0 | 2602: 0.22 / 0.00 | 4457: 2.09 / 0.22 | 0: 0.00 / 0.00 | 6703: 7.85 / 0.74 |
| masses5_N2 | 36: 0.17 / 0.04 | 0: 0.00 / 0.00 | 0: 0.00 / 0.00 | 336: 8.17 / 1.00 |

### Table 4. One-threshold rule on abs(A)/nx: regions with abs(A)/nx >= th settle their Case-1 and tie-free rank-1 facets by C, the others by F

* all problems, ceiling: best global threshold 0.51, mean saving 9.78% of the solve (mean of per-problem shares); C everywhere (th 0.50) 9.77%, F everywhere (th 1.20) 0.00%.
* all problems, net: best global threshold 1.01, mean saving 0.00% of the solve (mean of per-problem shares); C everywhere (th 0.50) -1.50%, F everywhere (th 1.20) 0.00%.
* losers problems, ceiling: best global threshold 0.61, mean saving 10.54% of the solve (mean of per-problem shares); C everywhere (th 0.50) 10.53%, F everywhere (th 1.20) 0.00%.
* losers problems, net: best global threshold 1.01, mean saving 0.00% of the solve (mean of per-problem shares); C everywhere (th 0.50) -1.34%, F everywhere (th 1.20) 0.00%.

| problem | role | oracle, ceiling | rule, ceiling (global th) | rule, ceiling (own th) | oracle, net | rule, net (global th) | rule, net (own th, its th) | share of the net oracle captured by the global rule |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| pop_009 | loser | 18.11% | 17.24% | 18.01% | 2.44% | 0.00% | 1.19% (0.51) | 0% |
| pop_014 | loser | 18.26% | 18.26% | 18.26% | 5.25% | 0.00% | 3.71% (0.51) | 0% |
| pop_059 | loser | 17.66% | 17.62% | 17.62% | 5.39% | 0.00% | 4.58% (0.51) | 0% |
| pop_017 | loser | 11.19% | 9.39% | 9.78% | 1.52% | 0.00% | 0.00% (1.01) | 0% |
| pop_021 | loser | 16.33% | 10.42% | 10.51% | 5.49% | 0.00% | 0.00% (1.01) | 0% |
| pop_054 | loser | 11.11% | 11.11% | 11.11% | 0.07% | 0.00% | 0.00% (1.01) | 0% |
| pop_065 | loser | 9.50% | 8.84% | 8.93% | 0.20% | 0.00% | 0.00% (1.01) | 0% |
| pop_073 | loser | 11.39% | 11.39% | 11.39% | 0.34% | 0.00% | 0.00% (1.01) | 0% |
| pop_086 | loser | 13.92% | 13.86% | 13.86% | 1.01% | 0.00% | 0.25% (0.67) | 0% |
| pop_097 | loser | 11.11% | 11.05% | 11.05% | 0.83% | 0.00% | 0.00% (1.01) | 0% |
| pop_007 | loser | 11.27% | 9.69% | 9.69% | 0.62% | 0.00% | 0.00% (1.01) | 0% |
| pop_010 | loser | 18.30% | 18.30% | 18.30% | 1.53% | 0.00% | 0.00% (1.01) | 0% |
| pop_016 | loser | 15.26% | 15.26% | 15.26% | 2.01% | 0.00% | 0.63% (0.51) | 0% |
| pop_027 | loser | 9.83% | 9.74% | 9.74% | 0.37% | 0.00% | 0.00% (1.01) | 0% |
| pop_069 | loser | 14.46% | 14.46% | 14.46% | 2.72% | 0.00% | 1.51% (0.50) | 0% |
| pop_090 | loser | 15.63% | 15.54% | 15.54% | 1.16% | 0.00% | 0.00% (1.01) | 0% |
| pop_098 | loser | 13.68% | 13.30% | 13.63% | 1.87% | 0.00% | 0.83% (0.51) | 0% |
| rand_t8_x5_m20_s1 | loser | 9.98% | 3.40% | 3.61% | 1.96% | 0.00% | 0.00% (1.01) | 0% |
| rand_t8_x6_m18_s0 | loser | 8.27% | 0.59% | 0.90% | 1.36% | 0.00% | 0.00% (1.01) | 0% |
| rand_t8_x6_m24_s0 | loser | 6.99% | 0.09% | 0.35% | 1.10% | 0.00% | 0.00% (1.01) | 0% |
| rand_t10_x5_m20_s1 | loser | 12.97% | 4.14% | 4.24% | 3.10% | 0.00% | 0.00% (1.01) | 0% |
| masses3_N2 | loser | 10.60% | 10.34% | 10.49% | 1.64% | 0.00% | 0.88% (0.51) | 0% |
| masses4_N2 | loser | 9.43% | 9.20% | 9.37% | 2.33% | 0.00% | 1.82% (0.51) | 0% |
| masses4_N3 | loser | 8.80% | 8.32% | 8.32% | 2.31% | 0.00% | 1.63% (0.67) | 0% |
| masses4_N4 | loser | 6.42% | 5.98% | 6.05% | 1.77% | 0.00% | 1.16% (0.51) | 0% |
| masses5_N3 | loser | 6.68% | 6.39% | 6.39% | 2.76% | 0.00% | 2.33% (0.50) | 0% |
| pop_049 | winner | 6.37% | 5.74% | 5.93% | 0.07% | 0.00% | 0.00% (1.01) | 0% |
| pop_053 | winner | 6.43% | 2.86% | 2.86% | 0.47% | 0.00% | 0.00% (1.01) | 0% |
| pop_056 | winner | 7.70% | 7.26% | 7.26% | 2.44% | 0.00% | 1.89% (0.67) | 0% |
| rand_t6_x5_m20_s0 | winner | 6.33% | 5.87% | 5.87% | 0.02% | 0.00% | 0.00% (1.01) | 0% |
| rand_t10_x6_m18_s0 | winner | 10.16% | 9.24% | 9.46% | 0.96% | 0.00% | 0.00% (1.01) | 0% |
| masses5_N2 | winner | 8.34% | 8.17% | 8.27% | 1.04% | 0.00% | 0.48% (0.51) | 0% |

Global thresholds: ceiling 0.51, net 1.01 (each maximises the mean over the problems of the share of the solve saved). A threshold of 1.01 means F everywhere, 0.50 C everywhere.

### Table 4b. Time-weighted saving of fixed thresholds (sum of savings over the problems / sum of their solve times)

| problems | th | ceiling | net | share of regions on C |
|---|---:|---:|---:|---:|
| the 26 losers | oracle | 8.38% | 1.74% | |
| the 26 losers | 0.50 | 6.14% | -1.92% | 100% |
| the 26 losers | 0.80 | 5.68% | -1.72% | 86% |
| the 26 losers | 0.90 | 5.70% | -1.55% | 78% |
| the 26 losers | 0.95 | 5.70% | -1.55% | 78% |
| the 26 losers | 0.99 | 5.70% | -1.55% | 78% |
| the 6 winners | oracle | 8.59% | 0.64% | |
| the 6 winners | 0.50 | 7.46% | -2.70% | 98% |
| the 6 winners | 0.80 | 7.83% | -1.66% | 82% |
| the 6 winners | 0.90 | 6.06% | -0.83% | 48% |
| the 6 winners | 0.95 | 6.06% | -0.83% | 48% |
| the 6 winners | 0.99 | 6.06% | -0.83% | 48% |
| losers with a solve of 100 ms or more | oracle | 8.34% | 1.74% | |
| losers with a solve of 100 ms or more | 0.50 | 6.09% | -1.93% | 100% |
| losers with a solve of 100 ms or more | 0.80 | 5.63% | -1.73% | 86% |
| losers with a solve of 100 ms or more | 0.90 | 5.65% | -1.57% | 77% |
| losers with a solve of 100 ms or more | 0.95 | 5.65% | -1.57% | 77% |
| losers with a solve of 100 ms or more | 0.99 | 5.65% | -1.57% | 77% |

### Table 5. Does C find what F finds? (per problem, over the facets of class Case-1 candidate and rank-1 answered)

Mismatches are counted as distinct sets; "in final" is how many of them are regions of the final solution (mapped to the deduplicated numbering).

| problem | class | facets | sets C tested | C: LICQ violated | C: empty | C: nonempty | F emitted | F emitted, C says LICQ-violated: sets (in final) | F emitted, C says empty: sets (in final) | C nonempty, F did not emit: sets (in final) | A+{c} LICQ test: violated / empty / region |
|---|---|---:|---:|---:|---:|---:|---:|---|---|---|---|
| pop_009 | Case-1 | 28 | 28 | 0 | 0 | 28 | 28 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_009 | rank-1 | 383 | 49 | 0 | 8 | 41 | 35 | 0 (0) | 0 (0) | 6 (5) | 383 / 0 / 0 |
| pop_014 | Case-1 | 10 | 10 | 0 | 0 | 10 | 10 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_014 | rank-1 | 120 | 17 | 0 | 9 | 8 | 8 | 0 (0) | 0 (0) | 0 (0) | 120 / 0 / 0 |
| pop_059 | Case-1 | 28 | 28 | 0 | 0 | 28 | 28 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_059 | rank-1 | 260 | 54 | 0 | 21 | 33 | 26 | 0 (0) | 0 (0) | 4 (1) | 260 / 0 / 0 |
| pop_017 | Case-1 | 2971 | 2971 | 1 | 32 | 2938 | 2971 | 1 (0) | 32 (30) | 0 (0) | - |
| pop_017 | rank-1 | 30959 | 9409 | 10 | 8091 | 1308 | 1177 | 0 (0) | 7 (6) | 93 (87) | 30959 / 0 / 0 |
| pop_021 | Case-1 | 142 | 142 | 0 | 0 | 142 | 142 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_021 | rank-1 | 7843 | 2655 | 1 | 2045 | 609 | 536 | 1 (1) | 0 (0) | 71 (71) | 7843 / 0 / 0 |
| pop_054 | Case-1 | 15 | 15 | 0 | 0 | 15 | 15 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_054 | rank-1 | 291 | 4 | 0 | 0 | 4 | 4 | 0 (0) | 0 (0) | 0 (0) | 291 / 0 / 0 |
| pop_065 | Case-1 | 1003 | 1003 | 0 | 0 | 1003 | 1003 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_065 | rank-1 | 11501 | 722 | 0 | 589 | 133 | 99 | 0 (0) | 0 (0) | 29 (16) | 11501 / 0 / 0 |
| pop_073 | Case-1 | 16 | 16 | 0 | 0 | 16 | 16 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_073 | rank-1 | 362 | 6 | 0 | 0 | 6 | 6 | 0 (0) | 0 (0) | 0 (0) | 362 / 0 / 0 |
| pop_086 | Case-1 | 755 | 755 | 0 | 0 | 755 | 755 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_086 | rank-1 | 51998 | 7732 | 0 | 4588 | 3144 | 2869 | 0 (0) | 0 (0) | 214 (214) | 51998 / 0 / 0 |
| pop_097 | Case-1 | 4515 | 4515 | 0 | 9 | 4506 | 4515 | 0 (0) | 9 (9) | 0 (0) | - |
| pop_097 | rank-1 | 263479 | 73265 | 79 | 54885 | 18301 | 16065 | 5 (5) | 86 (84) | 1607 (1604) | 263479 / 0 / 0 |
| pop_007 | Case-1 | 8421 | 8421 | 427 | 17 | 7977 | 8421 | 427 (416) | 17 (14) | 0 (0) | - |
| pop_007 | rank-1 | 169614 | 27024 | 774 | 22469 | 3781 | 3830 | 127 (125) | 0 (0) | 65 (63) | 169614 / 0 / 0 |
| pop_010 | Case-1 | 6 | 6 | 0 | 0 | 6 | 6 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_010 | rank-1 | 992 | 29 | 0 | 0 | 29 | 29 | 0 (0) | 0 (0) | 0 (0) | 992 / 0 / 0 |
| pop_016 | Case-1 | 169 | 169 | 0 | 0 | 169 | 169 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_016 | rank-1 | 6935 | 273 | 0 | 53 | 220 | 214 | 0 (0) | 0 (0) | 6 (6) | 6935 / 0 / 0 |
| pop_027 | Case-1 | 1010 | 1010 | 0 | 0 | 1010 | 1010 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_027 | rank-1 | 24461 | 771 | 0 | 264 | 507 | 461 | 0 (0) | 0 (0) | 42 (42) | 24461 / 0 / 0 |
| pop_069 | Case-1 | 11 | 11 | 0 | 0 | 11 | 11 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_069 | rank-1 | 492 | 14 | 0 | 0 | 14 | 14 | 0 (0) | 0 (0) | 0 (0) | 492 / 0 / 0 |
| pop_090 | Case-1 | 222 | 222 | 0 | 0 | 222 | 222 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_090 | rank-1 | 8770 | 429 | 0 | 210 | 219 | 215 | 0 (0) | 0 (0) | 4 (4) | 8770 / 0 / 0 |
| pop_098 | Case-1 | 67 | 67 | 0 | 0 | 67 | 67 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_098 | rank-1 | 4223 | 263 | 0 | 51 | 212 | 205 | 0 (0) | 0 (0) | 4 (0) | 4223 / 0 / 0 |
| rand_t8_x5_m20_s1 | Case-1 | 2525 | 2525 | 0 | 1 | 2524 | 2525 | 0 (0) | 1 (1) | 0 (0) | - |
| rand_t8_x5_m20_s1 | rank-1 | 71536 | 44154 | 1 | 37330 | 6823 | 6211 | 1 (1) | 20 (20) | 504 (501) | 71536 / 0 / 0 |
| rand_t8_x6_m18_s0 | Case-1 | 3919 | 3919 | 0 | 0 | 3919 | 3919 | 0 (0) | 0 (0) | 0 (0) | - |
| rand_t8_x6_m18_s0 | rank-1 | 63932 | 31766 | 0 | 25582 | 6184 | 5458 | 0 (0) | 0 (0) | 612 (610) | 63928 / 0 / 4 |
| rand_t8_x6_m24_s0 | Case-1 | 10909 | 10909 | 0 | 15 | 10894 | 10909 | 0 (0) | 15 (15) | 0 (0) | - |
| rand_t8_x6_m24_s0 | rank-1 | 282912 | 174152 | 2 | 149657 | 24493 | 21568 | 0 (0) | 85 (84) | 2487 (2482) | 282912 / 0 / 0 |
| rand_t10_x5_m20_s1 | Case-1 | 4252 | 4252 | 0 | 1 | 4251 | 4252 | 0 (0) | 1 (0) | 0 (0) | - |
| rand_t10_x5_m20_s1 | rank-1 | 141637 | 46024 | 1 | 34796 | 11227 | 10602 | 1 (0) | 73 (71) | 532 (529) | 141637 / 0 / 0 |
| masses3_N2 | Case-1 | 51 | 51 | 0 | 0 | 51 | 51 | 0 (0) | 0 (0) | 0 (0) | - |
| masses3_N2 | rank-1 | 1706 | 189 | 0 | 78 | 111 | 117 | 0 (0) | 6 (6) | 0 (0) | 1706 / 0 / 0 |
| masses4_N2 | Case-1 | 98 | 98 | 11 | 3 | 84 | 98 | 11 (10) | 3 (3) | 0 (0) | - |
| masses4_N2 | rank-1 | 5010 | 351 | 43 | 105 | 203 | 252 | 21 (16) | 31 (17) | 2 (2) | 5010 / 0 / 0 |
| masses4_N3 | Case-1 | 1462 | 1462 | 296 | 164 | 1002 | 1462 | 296 (169) | 161 (81) | 0 (0) | - |
| masses4_N3 | rank-1 | 40684 | 7186 | 1563 | 4158 | 1465 | 2392 | 571 (246) | 393 (165) | 28 (9) | 40684 / 0 / 0 |
| masses4_N4 | Case-1 | 6836 | 6836 | 1641 | 1103 | 4092 | 6836 | 1630 (546) | 1098 (353) | 0 (0) | - |
| masses4_N4 | rank-1 | 195732 | 70978 | 17483 | 44004 | 9491 | 17244 | 5869 (1872) | 2474 (1221) | 430 (200) | 195730 / 0 / 0 |
| masses5_N3 | Case-1 | 2092 | 2092 | 831 | 193 | 1068 | 2092 | 818 (227) | 190 (89) | 0 (0) | - |
| masses5_N3 | rank-1 | 100452 | 14834 | 6294 | 5684 | 2856 | 7152 | 3486 (1101) | 869 (352) | 64 (24) | 100452 / 0 / 0 |
| pop_049 | Case-1 | 7022 | 7022 | 0 | 6 | 7016 | 7022 | 0 (0) | 6 (6) | 0 (0) | - |
| pop_049 | rank-1 | 56072 | 14953 | 2 | 12229 | 2722 | 2318 | 0 (0) | 4 (4) | 270 (270) | 56072 / 0 / 0 |
| pop_053 | Case-1 | 1350 | 1350 | 0 | 3 | 1347 | 1350 | 0 (0) | 3 (3) | 0 (0) | - |
| pop_053 | rank-1 | 10219 | 3442 | 0 | 2203 | 1239 | 1091 | 0 (0) | 1 (1) | 113 (113) | 10219 / 0 / 0 |
| pop_056 | Case-1 | 78 | 78 | 0 | 0 | 78 | 78 | 0 (0) | 0 (0) | 0 (0) | - |
| pop_056 | rank-1 | 357 | 49 | 0 | 0 | 49 | 38 | 0 (0) | 0 (0) | 10 (0) | 357 / 0 / 0 |
| rand_t6_x5_m20_s0 | Case-1 | 1695 | 1695 | 0 | 0 | 1695 | 1695 | 0 (0) | 0 (0) | 0 (0) | - |
| rand_t6_x5_m20_s0 | rank-1 | 12060 | 309 | 0 | 229 | 80 | 78 | 0 (0) | 0 (0) | 2 (2) | 12060 / 0 / 0 |
| rand_t10_x6_m18_s0 | Case-1 | 8342 | 8342 | 0 | 55 | 8287 | 8342 | 0 (0) | 55 (54) | 0 (0) | - |
| rand_t10_x6_m18_s0 | rank-1 | 105142 | 13208 | 0 | 6139 | 7069 | 6972 | 0 (0) | 132 (131) | 193 (193) | 105142 / 0 / 0 |
| masses5_N2 | Case-1 | 327 | 327 | 64 | 44 | 219 | 327 | 64 (34) | 44 (17) | 0 (0) | - |
| masses5_N2 | rank-1 | 7128 | 197 | 20 | 80 | 97 | 121 | 10 (10) | 14 (9) | 0 (0) | 7128 / 0 / 0 |

Sum over the 32 problems of distinct sets (in final): F emitted but C says LICQ-violated 13339 (4779), F emitted but C says empty 5830 (2846), C nonempty but F did not emit 7392 (7048).

### Table 5b. Regions of the final solution that a C-settled facet would not find (F emitted them, C says LICQ-violated or empty)

| problem | regions | missed by C: LICQ-violated | missed by C: empty | share of the regions | share of the sets F emitted at Case-1 and rank-1 facets that C does not confirm |
|---|---:|---:|---:|---:|---:|
| pop_009 | 63 | 0 | 0 | 0.0% | 0.0% |
| pop_014 | 19 | 0 | 0 | 0.0% | 0.0% |
| pop_059 | 53 | 0 | 0 | 0.0% | 0.0% |
| pop_017 | 4142 | 0 | 36 | 0.9% | 1.0% |
| pop_021 | 679 | 1 | 0 | 0.1% | 0.1% |
| pop_054 | 20 | 0 | 0 | 0.0% | 0.0% |
| pop_065 | 1089 | 0 | 0 | 0.0% | 0.0% |
| pop_073 | 23 | 0 | 0 | 0.0% | 0.0% |
| pop_086 | 3625 | 0 | 0 | 0.0% | 0.0% |
| pop_097 | 20574 | 5 | 93 | 0.5% | 0.5% |
| pop_007 | 12235 | 541 | 14 | 4.5% | 4.7% |
| pop_010 | 36 | 0 | 0 | 0.0% | 0.0% |
| pop_016 | 384 | 0 | 0 | 0.0% | 0.0% |
| pop_027 | 1472 | 0 | 0 | 0.0% | 0.0% |
| pop_069 | 26 | 0 | 0 | 0.0% | 0.0% |
| pop_090 | 438 | 0 | 0 | 0.0% | 0.0% |
| pop_098 | 269 | 0 | 0 | 0.0% | 0.0% |
| rand_t8_x5_m20_s1 | 8737 | 1 | 21 | 0.3% | 0.3% |
| rand_t8_x6_m18_s0 | 9378 | 0 | 0 | 0.0% | 0.0% |
| rand_t8_x6_m24_s0 | 32476 | 0 | 99 | 0.3% | 0.3% |
| rand_t10_x5_m20_s1 | 14849 | 0 | 71 | 0.5% | 0.5% |
| masses3_N2 | 169 | 0 | 6 | 3.6% | 3.6% |
| masses4_N2 | 327 | 26 | 20 | 14.1% | 18.9% |
| masses4_N3 | 2953 | 415 | 246 | 22.4% | 37.0% |
| masses4_N4 | 16342 | 2418 | 1574 | 24.4% | 46.1% |
| masses5_N3 | 5273 | 1328 | 441 | 33.5% | 58.5% |
| pop_049 | 9341 | 0 | 10 | 0.1% | 0.1% |
| pop_053 | 2441 | 0 | 4 | 0.2% | 0.2% |
| pop_056 | 107 | 0 | 0 | 0.0% | 0.0% |
| rand_t6_x5_m20_s0 | 1774 | 0 | 0 | 0.0% | 0.0% |
| rand_t10_x6_m18_s0 | 15312 | 0 | 185 | 1.2% | 1.2% |
| masses5_N2 | 373 | 44 | 26 | 18.8% | 29.5% |

Problems where the DAQP tester could not be built (not a QP, or more than 128 constraints): none.

