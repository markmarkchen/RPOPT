## 1. Per problem: chain share, D, R, L

Cycles and instructions of the instrumented gate build, one repetition; the solve total is from the counting repetition, the per-build values from the logged solve. C = box chain call (engine fallbacks included), D = rows the chain decided (rejected by the chain box plus tight at a chain point), R = rows left to per-row LPs, L = mean per-row LP cost (row-LP sub-phase / rows sent to an LP).

| problem | regions | builds (ok/failed, chain ran) | nt | solve Mcyc | C share (cyc) | C share (instr) | failed-build C share | rows m (mean) | D/build | D/m | R/build | C/build (kcyc) | L (kcyc) | D*L/build (kcyc) | X = LP cost + projection test of the chain-decided rows/build (kcyc) | tight rows also done by the projection | LP setup per LP (kinstr) | per iteration (kinstr) | R^2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| pop_014 | 19 | 18 (no chain: nt below 6) | | 1.8 | 0 | 0 | | | | | | | | | | | | | |
| pop_081 | 4 | 3/0, 3 | 6 | 0.4 | 26.7% | 37.8% | 0.0% | 13.7 | 13.0 | 0.95 | 0.0 | 35.7 | 7.17* | 93.1 | 7.4 (5.4 LP) | 28/39 | - | - | - |
| pop_059 | 52 | 51 (no chain: nt below 6) | | 4.5 | 0 | 0 | | | | | | | | | | | | | |
| pop_009 | 63 | 62 (no chain: nt below 6) | | 5.6 | 0 | 0 | | | | | | | | | | | | | |
| pop_021 | 679 | 678/0, 678 | 7 | 216.4 | 30.6% | 39.1% | 0.0% | 32.7 | 27.0 | 0.83 | 5.5 | 97.6 | 7.27 | 196.3 | 111.6 (100.5 LP) | 5557/12528 | 8.61 | 1.63 | 0.96 |
| pop_010 | 36 | 35/0, 35 | 8 | 14.9 | 25.7% | 28.5% | 0.0% | 44.1 | 27.8 | 0.63 | 15.8 | 109.0 | 5.60 | 155.6 | 75.2 (57.7 LP) | 425/898 | -0.85 | 3.39 | 0.95 |
| masses2_N4 | 307 | 306 (no chain: nt below 6) | | 32.2 | 0 | 0 | | | | | | | | | | | | | |
| masses2_N6 | 901 | 900 (no chain: nt below 6) | | 107.7 | 0 | 0 | | | | | | | | | | | | | |
| masses2_N8 | 2837 | 2836 (no chain: nt below 6) | | 357.4 | 0 | 0 | | | | | | | | | | | | | |
| masses3_N2 | 169 | 168/0, 168 | 6 | 45.2 | 27.8% | 32.6% | 0.0% | 34.3 | 24.1 | 0.70 | 10.1 | 74.7 | 6.46 | 155.5 | 91.9 (82.9 LP) | 1179/2837 | 7.11 | 1.95 | 0.99 |
| masses3_N3 | 955 | 954/0, 954 | 6 | 414.3 | 21.4% | 26.6% | 0.0% | 47.1 | 28.5 | 0.61 | 18.4 | 92.9 | 7.26 | 206.9 | 146.4 (131.9 LP) | 6605/14262 | 6.98 | 2.56 | 0.99 |
| masses3_N4 | 3643 | 3642/0, 3642 | 6 | 2304.9 | 18.4% | 22.7% | 0.0% | 59.9 | 32.7 | 0.55 | 27.0 | 116.5 | 8.22 | 268.9 | 201.8 (180.7 LP) | 25235/51959 | 8.40 | 2.98 | 0.99 |
| masses4_N2 | 327 | 326/0, 326 | 8 | 177.9 | 33.6% | 37.7% | 0.0% | 47.1 | 35.1 | 0.74 | 11.9 | 183.3 | 11.46 | 402.1 | 232.5 (208.7 LP) | 2926/8429 | 13.10 | 2.25 | 0.98 |
| masses4_N3 | 2954 | 2953/0, 2953 | 8 | 3121.8 | 26.5% | 28.6% | 0.0% | 64.0 | 39.5 | 0.62 | 24.3 | 280.2 | 14.77 | 583.5 | 375.3 (339.1 LP) | 26292/67331 | 19.35 | 2.60 | 0.99 |
| masses4_N4 | 16342 | 16341/9, 16350 | 16 | 27200.3 | 21.5% | 22.9% | 0.0% | 81.1 | 44.4 | 0.55 | 36.6 | 357.0 | 17.52 | 778.2 | 518.9 (467.2 LP) | 145531/346228 | 26.02 | 2.88 | 0.99 |
| pop_017 | 4142 | 4141/0, 4141 | 6 | 1153.5 | 24.5% | 32.4% | 0.0% | 31.7 | 21.4 | 0.67 | 10.2 | 68.3 | 5.79 | 123.7 | 74.3 (67.0 LP) | 29377/55278 | 5.01 | 2.19 | 0.99 |
| pop_053 | 2441 | 2440/0, 2440 | 6 | 558.4 | 23.3% | 30.6% | 0.0% | 28.8 | 21.8 | 0.76 | 6.9 | 53.3 | 5.50 | 120.0 | 71.2 (64.3 LP) | 18248/31143 | 0.33 | 2.80 | 0.98 |
| pop_097 | 20574 | 20573/0, 20573 | 7 | 12802.5 | 27.1% | 32.1% | 0.0% | 56.4 | 33.1 | 0.59 | 23.1 | 168.4 | 9.25 | 306.4 | 205.0 (181.6 LP) | 169477/353171 | 11.77 | 2.34 | 0.99 |
| rand_t10_x5_m20_s0 | 6124 | 6123/0, 6123 | 10 | 2735.7 | 41.1% | 48.9% | 0.0% | 40.0 | 32.9 | 0.82 | 6.7 | 183.9 | 11.46 | 377.5 | 233.4 (209.8 LP) | 69892/154847 | 2.85 | 3.21 | 0.98 |
| rand_t12_x5_m15_s0 | 1012 | 791/0, 791 | 12 | 421.8 | 35.6% | 39.8% | 0.0% | 39.0 | 30.3 | 0.78 | 6.9 | 189.9 | 8.79 | 265.9 | 175.4 (150.1 LP) | 9844/22730 | 2.57 | 3.10 | 1.00 |
| rand_t16_x5_m15_s0 | 1876 | 1039/0, 1039 | 16 | 1396.8 | 29.8% | 34.1% | 0.0% | 47.0 | 42.2 | 0.90 | 3.8 | 400.0 | 14.23 | 600.6 | 313.6 (256.8 LP) | 19005/43597 | 6.13 | 3.72 | 1.00 |
| rand_t6_x5_m20_s0 | 1774 | 1773/0, 1773 | 6 | 385.5 | 30.7% | 39.5% | 0.0% | 31.0 | 22.7 | 0.73 | 8.3 | 66.8 | 5.92 | 134.2 | 79.6 (72.0 LP) | 12934/23792 | 8.60 | 1.57 | 0.95 |
| rand_t8_x5_m20_s0 | 4111 | 4110/0, 4110 | 8 | 1203.6 | 42.2% | 50.6% | 0.0% | 36.0 | 30.8 | 0.86 | 5.1 | 123.6 | 9.10 | 280.5 | 164.6 (148.7 LP) | 39027/82057 | 8.26 | 2.11 | 0.96 |
| sys3x2_N3 | 211 | 210 (no chain: nt below 6) | | 10.1 | 0 | 0 | | | | | | | | | | | | | |
| sys3x2_N5 | 973 | 972 (no chain: nt below 6) | | 59.7 | 0 | 0 | | | | | | | | | | | | | |

## 2. Oracle: skip the chain exactly where C > D*L (successful builds)

Saving = sum over those builds of (C - D*L), as a percentage of the solve total. The first oracle uses the problem's mean L (a problem with under 30 row LPs gets the pooled mean of the problems with the same nt, marked *). The measured oracle replaces D*L by X: the projection test of the D rows (calibrated on the builds whose box cut leaves out every objective, k = 1.79 cycles per m^2 nt, an upper estimate) plus the cost of the per-row LPs that the chain-decided rows would need without the chain (every rejected row, and every tight row that the projection test would not decide), timed in the logged solve; the saving is still a model, because a skipped build also withdraws its box points from its children.

| problem | builds skipped by the oracle (D*L) | oracle saving (cyc), C > D*L | oracle saving (instr) | oracle with measured LP costs (cyc), C > X | builds skipped (measured) | oracle with measured costs (instr) | share of C spent in failed builds | chain off, shared builder: total cyc ratio | instr ratio | regions on/off |
|---|---|---|---|---|---|---|---|---|---|---|
| pop_081 | 0/3 | 0.00% | 0.00% | 21.20% | 3/3 | 32.52% | 0.0% | 0.89 | 0.96 | 4/4 |
| pop_021 | 0/678 | 0.00% | 0.00% | 1.23% | 223/678 | 10.47% | 0.0% | 1.16 | 1.00 | 679/679 |
| pop_010 | 0/35 | 0.00% | 0.00% | 8.24% | 33/35 | 15.24% | 0.0% | 1.17 | 1.08 | 36/36 |
| masses3_N2 | 2/168 | 1.02% | 0.10% | 2.38% | 42/168 | 5.76% | 0.0% | 1.25 | 1.14 | 169/169 |
| masses3_N3 | 20/954 | 0.38% | 0.27% | 0.95% | 125/954 | 2.77% | 0.0% | 1.20 | 1.14 | 955/955 |
| masses3_N4 | 130/3642 | 0.36% | 0.43% | 0.82% | 448/3642 | 1.99% | 0.0% | 1.14 | 1.13 | 3643/3643 |
| masses4_N2 | 18/326 | 1.03% | 0.93% | 3.34% | 51/326 | 5.43% | 0.0% | 1.31 | 1.20 | 327/327 |
| masses4_N3 | 236/2953 | 1.36% | 1.16% | 3.02% | 564/2953 | 3.80% | 0.0% | 1.20 | 1.16 | 2954/2954 |
| masses4_N4 | 1552/16341 | 1.28% | 1.08% | 2.50% | 3074/16341 | 2.99% | 0.2% | 1.16 | 1.14 | 16342/16342 |
| pop_017 | 37/4141 | 0.14% | 0.16% | 3.01% | 2008/4141 | 10.97% | 0.0% | 1.19 | 1.05 | 4142/4142 |
| pop_053 | 0/2440 | 0.00% | 0.00% | 2.16% | 835/2440 | 6.67% | 0.0% | 1.20 | 1.09 | 2441/2441 |
| pop_097 | 235/20573 | 0.19% | 0.19% | 2.01% | 8010/20573 | 7.87% | 0.0% | 1.14 | 1.03 | 20574/20574 |
| rand_t10_x5_m20_s0 | 11/6123 | 0.20% | 0.02% | 1.07% | 1022/6123 | 6.73% | 0.0% | 1.51 | 1.33 | 6124/6124 |
| rand_t12_x5_m15_s0 | 42/791 | 1.05% | 1.05% | 5.78% | 492/791 | 13.04% | 0.0% | 1.92 | 1.81 | 1012/1012 |
| rand_t16_x5_m15_s0 | 39/1039 | 0.45% | 0.40% | 7.22% | 869/1039 | 16.10% | 0.0% | 2.49 | 2.17 | 1876/1876 |
| rand_t6_x5_m20_s0 | 2/1773 | 0.15% | 0.02% | 1.26% | 457/1773 | 8.74% | 0.0% | 1.20 | 1.06 | 1774/1774 |
| rand_t8_x5_m20_s0 | 12/4110 | 0.19% | 0.07% | 0.55% | 380/4110 | 5.92% | 0.0% | 1.39 | 1.16 | 4111/4111 |

## 3. Rules: saving as a percentage of the solve (cycles), chosen threshold = best mean over the six losers with no problem worse than 0.3 points

Skip rules turn the whole chain off for a build; the early-stop rule keeps the rows decided so far and sends the rest to LPs (saving = C - C_k - X*(D - D_k)/D). Savings use the measured cost X of the LPs the chain-decided rows would need (early stop: X scaled by the share of D decided after step k), so they are model values; they leave out the effect on the children's chains.

| rule | threshold | pop_081 | pop_021 | pop_010 | masses3_N2 | masses3_N3 | masses3_N4 | masses4_N2 | masses4_N3 | masses4_N4 | pop_017 | pop_053 | pop_097 | rand_t10_x5_m20_s0 | rand_t12_x5_m15_s0 | rand_t16_x5_m15_s0 | rand_t6_x5_m20_s0 | rand_t8_x5_m20_s0 | mean (6 losers) | mean (all) | closeness to the oracle (all) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| oracle (measured X) | per build | 21.20 | 1.23 | 8.24 | 2.38 | 0.95 | 0.82 | 3.34 | 3.02 | 2.50 | 3.01 | 2.16 | 2.01 | 1.07 | 5.78 | 7.22 | 1.26 | 0.55 | 10.22 | 3.93 | 1.00 |
| skip if m_c < T | T = 22 | 21.20 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.01 | 0.47 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 7.07 | 1.27 | 0.32 |
| skip if m_c/nt < T | T = 3.667 | 21.20 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.00 | 0.45 | 0.00 | 0.00 | 2.72 | 6.43 | 0.00 | 0.00 | 7.07 | 1.81 | 0.46 |
| skip if parent decided fraction < T | T = 0.365 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.10 | 0.00 | 0.00 | 0.01 | 0.00 | 0.00 | 0.00 | 0.03 | 0.55 | 0.27 | 0.00 | 0.00 | 0.00 | 0.04 | 0.01 |
| skip if parent decided rows < T | T = 15 | 11.81 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.04 | -0.10 | 0.00 | 0.03 | 0.55 | 0.00 | 0.00 | 0.00 | 3.94 | 0.73 | 0.18 |
| skip if m_c*nt < T | T = 138 | 21.20 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.00 | 0.45 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 7.07 | 1.27 | 0.32 |
| skip if parent decided rows/nt < T | T = 1.2 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.03 | 0.55 | 0.27 | 0.00 | 0.00 | 0.00 | 0.05 | 0.01 |
| skip if m_c >= T | T = 88 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.00 | -0.00 |
| skip if m_c/nt >= T | T = 11.333 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | -0.00 | -0.00 |
| skip if nt <= T | none within the limit |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  | | | |
| skip if nt >= T | T = 12 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 2.72 | 6.43 | 0.00 | 0.00 | 0.00 | 0.54 | 0.14 |
| early stop (chain's own progress) | stop after k = 2 steps if fewer than 6 rows decided | 13.10 | 0.01 | 0.00 | -0.06 | 0.00 | 0.00 | -0.04 | 0.01 | -0.00 | 0.13 | 0.09 | 0.00 | 0.00 | 0.00 | 0.12 | 0.00 | 0.00 | 4.37 | 0.79 | 0.20 |

## 4. Audit: rows the chain decided differently from the per-row LP (logged solve only)

A row the chain rejects but the LP keeps (rej_keeps), and a row tight at a chain point that the LP drops (tight_drops, for example duplicates of one hyperplane), counted over successful builds; undecided LPs count as kept.

| problem | rows rejected by the chain | rej_keeps (of which the LP was undecided) | rows tight at chain points | tight_drops (of which duplicates of another row) |
|---|---|---|---|---|
| pop_081 | 0 | 0 (0) | 39 | 0 (0) |
| pop_021 | 5770 | 0 (0) | 12528 | 0 (0) |
| pop_010 | 74 | 0 (0) | 898 | 0 (0) |
| masses3_N2 | 1209 | 0 (0) | 2837 | 0 (0) |
| masses3_N3 | 12939 | 0 (0) | 14262 | 0 (0) |
| masses3_N4 | 67191 | 0 (0) | 51959 | 7 (0) |
| masses4_N2 | 3005 | 1 (1) | 8429 | 0 (0) |
| masses4_N3 | 49368 | 16 (16) | 67331 | 2 (0) |
| masses4_N4 | 379420 | 107 (107) | 346228 | 96 (15) |
| pop_017 | 33175 | 0 (0) | 55278 | 1 (0) |
| pop_053 | 22098 | 0 (0) | 31143 | 0 (0) |
| pop_097 | 328149 | 1 (1) | 353171 | 0 (0) |
| rand_t10_x5_m20_s0 | 46858 | 0 (0) | 154847 | 0 (0) |
| rand_t12_x5_m15_s0 | 1208 | 0 (0) | 22730 | 0 (0) |
| rand_t16_x5_m15_s0 | 251 | 0 (0) | 43597 | 0 (0) |
| rand_t6_x5_m20_s0 | 16397 | 0 (0) | 23792 | 0 (0) |
| rand_t8_x5_m20_s0 | 44609 | 0 (0) | 82057 | 0 (0) |

## 5. Builds whose box cut leaves out every objective (idle chain call)

These builds call `box_chain_cut` but every objective is cut, so the call is idle; the census above (table 1) lists only builds with at least one objective. The projection constant k = 1.79 cycles per m^2 nt comes from them. Cost columns: C = chain call, rows = the row tests of the build including real row LPs; for all-cut builds measured (row-test sub-phase), for full-chain builds estimated as real row-LP cost plus (m - D) projection tests at k (the logged row-test sub-phase there contains the audit LPs); successful builds only. Extending the all-cut cost to every full-chain build: saving = n_full * (mean full - mean all-cut) / solve; the sample is selected (children of full-chain parents), so it is indicative.

| problem | chain calls | all-cut builds | idle C per call (kcyc) | idle C share of solve | C share incl. idle | full-chain build: C + rows (kcyc) | all-cut build: C + rows (kcyc) | all-cut: row LPs/build (kcyc/LP) | full-chain: real row LPs/build, mean X per real LP (kcyc) | extension saving |
|---|---|---|---|---|---|---|---|---|---|---|
| rand_t12_x5_m15_s0 | 1011 | 220 | 19.8 | 1.0% | 36.6% | 257 | 224 | 23.8 (6.9) | 6.9 real, 21.9 mean X/real-LP | 6.3% |
| rand_t16_x5_m15_s0 | 1875 | 836 | 23.1 | 1.4% | 31.1% | 460 | 397 | 27.5 (11.4) | 3.8 real, 68.1 mean X/real-LP | 4.7% |
