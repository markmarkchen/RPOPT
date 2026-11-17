# Per-region and per-facet price of mplcp's neighbour search against the certified DAQP region test, on mplcp's own candidates

Census (`examples/lp_census` with `RPOPT_FACETREC`, tool `bench/facetsearch_report.py`), branch big-cost, one 2-CPU task per problem on Negishi (RAYON_NUM_THREADS=1). Base: the stacked tree run with LP_FIX_A=0 LP_FIX_B=0 LP_LAST_RESORT=0, i.e. main's LP layer plus the v3 builder (7 to 14% more than main 308d384 on the two big problems). The DAQP side is the graph family's `test_set` (`pdaqp.rs`) run on the candidates mplcp itself produced or would have to test, timed per call; the census time of those tests is not in mplcp's search time. Verdicts: LICQ violated, empty by a DAQP or interval proof (certified), nonempty (a DAQP primal point), LP fallback after a DAQP breakdown.

### Per region: mplcp search against the certified DAQP test on all unseen one-index changes

| problem | regions | mplcp search ms | DAQP ms on all unseen one-index changes | regions where mplcp is cheaper | per-region ideal saving, share of solve | candidates tested | certified empty | nonempty | LP fallback | LICQ violated |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rand_t12_x5_m20_s0 | 6090 | 261.0 | 58.7 | 13% | 8.1% | 100067 | 5726 | 4980 | 1 | 89360 |
| pop_017 | 3977 | 127.1 | 55.7 | 24% | 18.8% | 90644 | 12476 | 3193 | 116 | 74859 |
| pop_005 | 10005 | 314.5 | 548.9 | 64% | 5.7% | 418765 | 136753 | 8899 | 3 | 273110 |
| masses3_N4 | 3478 | 167.3 | 124.0 | 30% | 9.8% | 179369 | 32254 | 1493 | 66 | 145556 |
| masses4_N3 | 2916 | 211.8 | 59.5 | 16% | 6.3% | 137057 | 10218 | 1126 | 11 | 125702 |
| masses5_N3 | 5226 | 985.9 | 140.8 | 12% | 4.4% | 268804 | 12121 | 1212 | 41 | 255430 |
| masses4_N5 | 67119 | 51876.4 | 6852.6 | 30% | 15.5% | 5456760 | 848692 | 28040 | 2089 | 4577939 |
| masses5_N4 | 43854 | 32217.4 | 3131.4 | 18% | 7.0% | 3142593 | 243990 | 11896 | 898 | 2885809 |

### Per facet type: mplcp search against the certified DAQP test on the same candidates

| problem | class | facets | mplcp ms | DAQP ms (same candidates) | candidates | emitted by mplcp | certified empty | nonempty | nonempty point on the facet | LP fallback | LICQ |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rand_t12_x5_m20_s0 | Case 1 | 5184 | 6.6 | 47.8 | 4876 | 4876 | 82 | 4793 | 2160 | 1 | 0 |
| rand_t12_x5_m20_s0 | rank-1 | 36150 | 75.2 | 0.0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rand_t12_x5_m20_s0 | other Case 2 (walks, rank-1 with empty or several members) | 33401 | 179.0 | - | 0 | 1266 | 0 | 0 | 0 | 0 | 0 |
| rand_t12_x5_m20_s0 | no vanishing row | 193 | 0.2 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pop_017 | Case 1 | 3082 | 3.1 | 7.8 | 2970 | 2971 | 32 | 2938 | 2161 | 0 | 0 |
| pop_017 | rank-1 | 9182 | 17.5 | 0.6 | 167 | 167 | 0 | 167 | 92 | 0 | 0 |
| pop_017 | other Case 2 (walks, rank-1 with empty or several members) | 21778 | 106.4 | - | 0 | 1010 | 0 | 0 | 0 | 0 | 0 |
| pop_017 | no vanishing row | 8 | 0.0 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pop_005 | Case 1 | 8345 | 11.7 | 31.4 | 8328 | 8335 | 9 | 8311 | 6195 | 0 | 8 |
| pop_005 | rank-1 | 16979 | 53.6 | 2.9 | 644 | 644 | 0 | 644 | 349 | 0 | 0 |
| pop_005 | other Case 2 (walks, rank-1 with empty or several members) | 38778 | 248.2 | - | 0 | 1668 | 0 | 0 | 0 | 0 | 0 |
| pop_005 | no vanishing row | 1211 | 1.1 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| masses3_N4 | Case 1 | 2951 | 4.7 | 4.7 | 1382 | 1450 | 102 | 1279 | 728 | 1 | 0 |
| masses3_N4 | rank-1 | 10317 | 34.5 | 3.2 | 839 | 839 | 32 | 806 | 360 | 1 | 0 |
| masses3_N4 | other Case 2 (walks, rank-1 with empty or several members) | 18988 | 127.6 | - | 0 | 1791 | 0 | 0 | 0 | 0 | 0 |
| masses3_N4 | no vanishing row | 506 | 0.5 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| masses4_N3 | Case 1 | 4406 | 6.2 | 3.5 | 1073 | 1472 | 84 | 905 | 638 | 0 | 84 |
| masses4_N3 | rank-1 | 15160 | 44.8 | 2.4 | 723 | 723 | 24 | 524 | 242 | 0 | 175 |
| masses4_N3 | other Case 2 (walks, rank-1 with empty or several members) | 25588 | 159.9 | - | 0 | 1751 | 0 | 0 | 0 | 0 | 0 |
| masses4_N3 | no vanishing row | 1144 | 1.0 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| masses5_N3 | Case 1 | 13031 | 23.3 | 7.5 | 1123 | 2192 | 101 | 929 | 506 | 0 | 93 |
| masses5_N3 | rank-1 | 38080 | 178.8 | 6.8 | 1972 | 1971 | 71 | 929 | 363 | 0 | 972 |
| masses5_N3 | other Case 2 (walks, rank-1 with empty or several members) | 62459 | 781.5 | - | 0 | 5467 | 0 | 0 | 0 | 0 | 0 |
| masses5_N3 | no vanishing row | 2141 | 2.3 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| masses4_N5 | Case 1 | 158541 | 344.4 | 206.8 | 28667 | 43778 | 6098 | 19736 | 12102 | 25 | 2808 |
| masses4_N5 | rank-1 | 218632 | 1085.1 | 86.5 | 16825 | 16818 | 1168 | 8781 | 4475 | 13 | 6863 |
| masses4_N5 | other Case 2 (walks, rank-1 with empty or several members) | 546914 | 50364.2 | - | 0 | 81694 | 0 | 0 | 0 | 0 | 0 |
| masses4_N5 | no vanishing row | 65054 | 82.7 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| masses5_N4 | Case 1 | 153563 | 340.2 | 126.8 | 13093 | 29165 | 2085 | 8661 | 4643 | 29 | 2318 |
| masses5_N4 | rank-1 | 224640 | 1353.8 | 53.5 | 14861 | 14843 | 726 | 4657 | 2068 | 10 | 9468 |
| masses5_N4 | other Case 2 (walks, rank-1 with empty or several members) | 506830 | 30474.1 | - | 0 | 63423 | 0 | 0 | 0 | 0 | 0 |
| masses5_N4 | no vanishing row | 34758 | 49.3 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### Ceilings, and facets skippable by a Seen lookup

| problem | split: Case 1 mplcp, rank-1 DAQP, multi-row walk: saving, share of solve | ideal per-facet choice (Case 1 and rank-1): saving | per-region ideal: saving | rank-1 facets whose members are all in Seen | all Case-2 facets with that property | Case-1 facets whose toggle is in Seen |
|---|---:|---:|---:|---|---|---|
| rand_t12_x5_m20_s0 | 2.8% | 2.8% | 8.1% | 221 of 36150 (1%), search 0.5 ms, violations 0 | 2382 of 69551 Case-2 (3%) | Case 1: 308 of 5184 skippable, 0.4 ms, violations 0 |
| pop_017 | 2.9% | 2.9% | 18.8% | 2277 of 9182 (25%), search 3.9 ms, violations 0 | 9136 of 30960 Case-2 (30%) | Case 1: 109 of 3082 skippable, 0.1 ms, violations 0 |
| pop_005 | 1.8% | 1.8% | 5.7% | 89 of 16979 (1%), search 0.2 ms, violations 0 | 378 of 55757 Case-2 (1%) | Case 1: 10 of 8345 skippable, 0.0 ms, violations 0 |
| masses3_N4 | 2.4% | 2.6% | 9.8% | 352 of 10317 (3%), search 1.0 ms, violations 0 | 1234 of 29305 Case-2 (4%) | Case 1: 1076 of 2951 skippable, 1.7 ms, violations 0 |
| masses4_N3 | 1.4% | 1.6% | 6.3% | 3885 of 15160 (26%), search 9.1 ms, violations 0 | 10849 of 40748 Case-2 (27%) | Case 1: 2730 of 4406 skippable, 3.6 ms, violations 0 |
| masses5_N3 | 0.8% | 0.9% | 4.4% | 14680 of 38080 (39%), search 40.5 ms, violations 0 | 41118 of 100539 Case-2 (41%) | Case 1: 9939 of 13031 skippable, 16.9 ms, violations 0 |
| masses4_N5 | 0.3% | 0.4% | 15.5% | 6220 of 218632 (3%), search 23.3 ms, violations 0 | 28638 of 765546 Case-2 (4%) | Case 1: 57386 of 158541 skippable, 122.0 ms, violations 0 |
| masses5_N4 | 0.3% | 0.4% | 7.0% | 40121 of 224640 (18%), search 143.0 ms, violations 0 | 153347 of 731470 Case-2 (21%) | Case 1: 87167 of 153563 skippable, 187.0 ms, violations 0 |

### Correlation parent to child (Pearson)

| problem | parent-child pairs | facets f | rank-1 facets | other-Case-2 facets | empty rate of rank-1 members | search time |
|---|---:|---:|---:|---:|---:|---:|
| rand_t12_x5_m20_s0 | 6089 | 0.61 | 0.76 | 0.60 | - | 0.18 |
| pop_017 | 3976 | 0.36 | 0.37 | 0.39 | - | 0.27 |
| pop_005 | 10004 | 0.41 | 0.48 | 0.51 | - | 0.28 |
| masses3_N4 | 3477 | 0.43 | 0.31 | 0.29 | 0.23 | 0.18 |
| masses4_N3 | 2915 | 0.46 | 0.27 | 0.20 | -0.05 | 0.33 |
| masses5_N3 | 5225 | 0.39 | 0.26 | 0.10 | 0.00 | 0.10 |
| masses4_N5 | 67118 | 0.47 | 0.41 | 0.44 | 0.22 | 0.02 |
| masses5_N4 | 43853 | 0.44 | 0.33 | 0.31 | 0.12 | 0.00 |

### Spatial pattern

| problem | bin | regions | mean facets | mean rank-1 facets | mean other-Case-2 facets | empty rate of rank-1 members | mean search us per region |
|---|---|---:|---:|---:|---:|---:|---:|
| rand_t12_x5_m20_s0 | margin [5.87006e-08, 0.144529) | 1522 | 36.1 | 6.51 | 6.20 | - | 50.9 |
| rand_t12_x5_m20_s0 | margin [0.144529, 1.41566) | 1522 | 38.5 | 6.52 | 5.54 | - | 46.7 |
| rand_t12_x5_m20_s0 | margin [1.41566, 10.0278) | 1522 | 39.6 | 5.37 | 5.68 | - | 40.0 |
| rand_t12_x5_m20_s0 | margin [10.0278, 100.293) | 1522 | 42.0 | 5.33 | 4.52 | - | 33.8 |
| rand_t12_x5_m20_s0 | no Theta row [1e+08, 1e+10) | 2 | 19.0 | 7.00 | 4.50 | - | 31.4 |
| rand_t12_x5_m20_s0 | log10 radius [-8, -6) | 13 | 33.3 | 5.23 | 6.08 | - | 125.4 |
| rand_t12_x5_m20_s0 | log10 radius [-6, -4) | 131 | 37.2 | 5.60 | 7.53 | - | 111.3 |
| rand_t12_x5_m20_s0 | log10 radius [-4, -2) | 709 | 35.2 | 6.64 | 6.25 | - | 47.1 |
| rand_t12_x5_m20_s0 | log10 radius [-2, 0) | 1876 | 37.8 | 6.60 | 5.57 | - | 44.0 |
| rand_t12_x5_m20_s0 | log10 radius [0, 4) | 3361 | 40.7 | 5.43 | 5.19 | - | 38.3 |
| pop_017 | margin [1.1951e-08, 0.103138) | 555 | 13.6 | 2.60 | 5.58 | 0.00 | 36.6 |
| pop_017 | margin [0.103138, 1.33139) | 555 | 16.2 | 2.21 | 5.94 | 0.00 | 39.9 |
| pop_017 | margin [1.33139, 5.43348) | 555 | 16.4 | 2.39 | 5.85 | 0.00 | 36.1 |
| pop_017 | margin [5.43348, 16.1408) | 556 | 16.6 | 2.42 | 5.81 | 0.00 | 34.8 |
| pop_017 | no Theta row [1e+08, 1e+10) | 1756 | 12.5 | 2.18 | 5.07 | 0.00 | 25.8 |
| pop_017 | log10 radius [-8, -6) | 57 | 9.8 | 1.95 | 4.00 | - | 17.4 |
| pop_017 | log10 radius [-6, -4) | 451 | 11.8 | 2.43 | 4.22 | 0.00 | 21.3 |
| pop_017 | log10 radius [-4, -2) | 862 | 12.3 | 2.49 | 4.97 | 0.00 | 27.6 |
| pop_017 | log10 radius [-2, 0) | 2592 | 15.4 | 2.24 | 5.92 | 0.00 | 35.5 |
| pop_017 | log10 radius [0, 4) | 15 | 20.2 | 0.80 | 2.13 | 0.00 | 38.7 |
| pop_005 | margin [1.54395e-08, 0.0108116) | 2428 | 13.9 | 1.59 | 3.24 | 0.00 | 32.4 |
| pop_005 | margin [0.0108116, 0.0860613) | 2429 | 14.0 | 1.61 | 3.86 | 0.00 | 31.1 |
| pop_005 | margin [0.0860613, 0.314115) | 2428 | 16.9 | 1.75 | 4.26 | 0.00 | 33.6 |
| pop_005 | margin [0.314115, 15.4093) | 2429 | 19.7 | 1.89 | 4.15 | 0.00 | 29.7 |
| pop_005 | no Theta row [1e+08, 1e+10) | 291 | 11.2 | 1.26 | 3.86 | 0.00 | 22.7 |
| pop_005 | log10 radius [-8, -6) | 6 | 8.3 | 1.00 | 1.33 | 0.00 | 17.4 |
| pop_005 | log10 radius [-6, -4) | 232 | 11.8 | 1.30 | 2.66 | 0.00 | 37.5 |
| pop_005 | log10 radius [-4, -2) | 2481 | 14.0 | 1.57 | 3.42 | 0.00 | 31.5 |
| pop_005 | log10 radius [-2, 0) | 7036 | 16.5 | 1.75 | 4.15 | 0.00 | 31.7 |
| pop_005 | log10 radius [0, 4) | 250 | 24.5 | 1.76 | 1.86 | 0.00 | 18.3 |
| masses3_N4 | margin [1.03451e-08, 1.17621e-05) | 812 | 13.7 | 2.88 | 5.06 | 0.17 | 50.4 |
| masses3_N4 | margin [1.17621e-05, 0.000774628) | 813 | 15.6 | 2.95 | 6.25 | 0.04 | 50.3 |
| masses3_N4 | margin [0.000774628, 0.0737929) | 813 | 16.7 | 3.43 | 6.27 | 0.01 | 54.4 |
| masses3_N4 | margin [0.0737929, 2.96055) | 813 | 17.1 | 2.85 | 5.01 | 0.02 | 45.0 |
| masses3_N4 | no Theta row [1e+08, 1e+10) | 227 | 9.4 | 2.08 | 2.79 | 0.32 | 20.3 |
| masses3_N4 | log10 radius [-8, -6) | 602 | 12.8 | 2.90 | 4.29 | 0.23 | 47.8 |
| masses3_N4 | log10 radius [-6, -4) | 1230 | 14.4 | 2.81 | 5.35 | 0.08 | 43.1 |
| masses3_N4 | log10 radius [-4, -2) | 1187 | 15.8 | 2.94 | 6.16 | 0.01 | 50.9 |
| masses3_N4 | log10 radius [-2, 0) | 455 | 19.9 | 3.45 | 5.30 | 0.00 | 52.3 |
| masses3_N4 | log10 radius [0, 4) | 4 | 53.0 | 14.50 | 24.50 | 0.00 | 280.9 |
| masses4_N3 | margin [1.013e-08, 4.81687e-07) | 729 | 22.6 | 4.80 | 8.46 | 0.03 | 70.9 |
| masses4_N3 | margin [4.81687e-07, 1.16359e-05) | 729 | 24.5 | 4.86 | 9.38 | 0.07 | 74.9 |
| masses4_N3 | margin [1.16359e-05, 0.000565067) | 729 | 25.4 | 5.24 | 8.64 | 0.03 | 69.2 |
| masses4_N3 | margin [0.000565067, 1.85579) | 729 | 28.8 | 5.90 | 8.62 | 0.02 | 75.5 |
| masses4_N3 | log10 radius [-8, -6) | 1009 | 23.4 | 4.73 | 8.73 | 0.02 | 71.4 |
| masses4_N3 | log10 radius [-6, -4) | 1000 | 24.3 | 5.13 | 8.68 | 0.06 | 69.2 |
| masses4_N3 | log10 radius [-4, -2) | 659 | 27.3 | 5.58 | 9.22 | 0.03 | 77.0 |
| masses4_N3 | log10 radius [-2, 0) | 246 | 31.8 | 6.34 | 7.93 | 0.00 | 78.1 |
| masses4_N3 | log10 radius [0, 4) | 2 | 62.0 | 7.00 | 36.00 | 0.00 | 317.5 |
| masses5_N3 | margin [9.70475e-09, 1.8399e-07) | 1306 | 35.1 | 6.87 | 12.12 | 0.04 | 240.3 |
| masses5_N3 | margin [1.8399e-07, 2.97338e-06) | 1307 | 36.6 | 7.05 | 12.18 | 0.03 | 203.2 |
| masses5_N3 | margin [2.97338e-06, 0.000105918) | 1306 | 38.8 | 7.45 | 11.69 | 0.05 | 156.1 |
| masses5_N3 | margin [0.000105918, 1.9637) | 1307 | 43.6 | 7.78 | 11.82 | 0.02 | 155.1 |
| masses5_N3 | log10 radius [-8, -6) | 2223 | 35.9 | 7.00 | 12.22 | 0.03 | 231.5 |
| masses5_N3 | log10 radius [-6, -4) | 1710 | 37.9 | 7.26 | 11.67 | 0.04 | 161.1 |
| masses5_N3 | log10 radius [-4, -2) | 888 | 42.4 | 7.73 | 12.22 | 0.02 | 154.0 |
| masses5_N3 | log10 radius [-2, 0) | 403 | 46.8 | 8.00 | 10.90 | 0.01 | 144.0 |
| masses5_N3 | log10 radius [0, 4) | 2 | 82.0 | 8.00 | 44.00 | 0.00 | 566.7 |
| masses4_N5 | margin [9.99413e-09, 5.99513e-07) | 16017 | 20.9 | 2.76 | 7.48 | 0.11 | 1790.6 |
| masses4_N5 | margin [5.99513e-07, 3.07861e-05) | 16017 | 21.5 | 3.35 | 8.25 | 0.09 | 317.1 |
| masses4_N5 | margin [3.07861e-05, 0.0131148) | 16017 | 24.2 | 3.68 | 9.03 | 0.04 | 145.3 |
| masses4_N5 | margin [0.0131148, 5.83243) | 16017 | 23.7 | 3.48 | 8.38 | 0.08 | 805.3 |
| masses4_N5 | no Theta row [1e+08, 1e+10) | 3051 | 13.7 | 1.99 | 5.25 | 0.09 | 948.2 |
| masses4_N5 | log10 radius [-8, -6) | 26067 | 20.7 | 2.78 | 7.49 | 0.12 | 1720.1 |
| masses4_N5 | log10 radius [-6, -4) | 24748 | 21.6 | 3.41 | 8.25 | 0.08 | 191.7 |
| masses4_N5 | log10 radius [-4, -2) | 13696 | 24.2 | 3.62 | 8.92 | 0.03 | 138.0 |
| masses4_N5 | log10 radius [-2, 0) | 2604 | 32.2 | 4.57 | 9.61 | 0.00 | 154.4 |
| masses4_N5 | log10 radius [0, 4) | 4 | 89.5 | 23.50 | 45.00 | 0.00 | 762.2 |
| masses5_N4 | margin [9.5972e-09, 1.2345e-07) | 10962 | 31.4 | 4.65 | 11.13 | 0.05 | 1764.0 |
| masses5_N4 | margin [1.2345e-07, 1.61011e-06) | 10962 | 32.6 | 4.93 | 11.62 | 0.07 | 670.2 |
| masses5_N4 | margin [1.61011e-06, 5.0795e-05) | 10962 | 33.8 | 5.23 | 11.46 | 0.06 | 260.5 |
| masses5_N4 | margin [5.0795e-05, 2.19927) | 10962 | 39.1 | 5.67 | 12.02 | 0.03 | 244.3 |
| masses5_N4 | no Theta row [1e+08, 1e+10) | 6 | 12.3 | 1.67 | 3.00 | - | 43.8 |
| masses5_N4 | log10 radius [-8, -6) | 20662 | 31.7 | 4.75 | 11.27 | 0.06 | 1285.3 |
| masses5_N4 | log10 radius [-6, -4) | 14932 | 34.3 | 5.29 | 11.63 | 0.05 | 260.5 |
| masses5_N4 | log10 radius [-4, -2) | 6485 | 38.3 | 5.51 | 12.06 | 0.04 | 214.6 |
| masses5_N4 | log10 radius [-2, 0) | 1771 | 46.8 | 6.51 | 12.33 | 0.00 | 210.0 |
| masses5_N4 | log10 radius [0, 4) | 4 | 100.0 | 24.50 | 45.00 | 0.00 | 1593.8 |

### Predictor: one threshold on a quantity known at pop time

| problem | best single rule for choosing DAQP per region | saving as share of the per-region ideal |
|---|---|---:|
| rand_t12_x5_m20_s0 | use DAQP when Case-2 facets >= 7 | 97% |
| pop_017 | use DAQP when |A| >= 4 | 100% |
| pop_005 | use DAQP when |A| >= 6 | 80% |
| masses3_N4 | use DAQP when |A| >= 4 | 94% |
| masses4_N3 | use DAQP when |A| >= 3 | 98% |
| masses5_N3 | use DAQP when Case-2 facets >= 7 | 99% |
| masses4_N5 | use DAQP when unseen one-index changes >= 80 | 97% |
| masses5_N4 | use DAQP when Case-2 facets >= 5 | 98% |


## Correction: what class 3 ("other Case 2 (walks, rank-1 with empty or several members)") is

The class label above is wrong. The census class comes from counter deltas (`census_diag::facet_class`): class 2 is a Case-2 facet that rank-1 answered with exactly one positive multiplier, class 3 is every other Case-2 facet: rank-1 answered with P- empty or two or more members, and every facet that went to the walk, whatever the reason. Facet records carry the vanishing-row count (slot 15) and rank-1's refusal reason (slot 16); `bench/facet_split.py` splits class 3 with them (second census run, same tree):

### masses4_N5: search time by what the facet was (total 51242.9 ms)

| facet | facets | ms | share of search |
|---|---:|---:|---:|
| walk, single vanishing row, rank-1 declined: reason 5 | 6397 | 28715.8 | 56.0% |
| walk, single vanishing row, rank-1 declined: reason 3 | 749 | 13795.2 | 26.9% |
| rank-1 answered, P- empty or two or more members (nz=1) | 537472 | 7175.9 | 14.0% |
| rank-1 answered, one member | 218632 | 1055.8 | 2.1% |
| Case 1 (fast toggle) | 158541 | 331.7 | 0.6% |
| no vanishing row / other | 65054 | 82.2 | 0.2% |
| walk, two or more vanishing rows (reason 1) | 2275 | 71.8 | 0.1% |
| walk, single vanishing row, rank-1 declined: reason 10 | 21 | 14.6 | 0.0% |

### masses5_N4: search time by what the facet was (total 31739.9 ms)

| facet | facets | ms | share of search |
|---|---:|---:|---:|
| walk, single vanishing row, rank-1 declined: reason 5 | 3675 | 18893.4 | 59.5% |
| rank-1 answered, P- empty or two or more members (nz=1) | 502043 | 9736.5 | 30.7% |
| rank-1 answered, one member | 224640 | 1336.1 | 4.2% |
| walk, single vanishing row, rank-1 declined: reason 3 | 81 | 1173.9 | 3.7% |
| Case 1 (fast toggle) | 153563 | 332.5 | 1.0% |
| walk, single vanishing row, rank-1 declined: reason 10 | 114 | 189.4 | 0.6% |
| no vanishing row / other | 34758 | 48.6 | 0.2% |
| walk, two or more vanishing rows (reason 1) | 917 | 29.5 | 0.1% |

Facets with two or more vanishing rows are 0.1% of the search time. 83% (masses4_N5) and 63% (masses5_N4) are single-vanishing-row facets that rank-1 declined for reason 5 (symmetry) or 3 (pivot undecided) and that then walked; 14% and 31% are rank-1 facets answered with P- empty or two or more members (537,472 and 502,043 facets, 13 to 19 us each).

## Run fr3 (e96d8fc): reason-3 split, rank-1 facets with empty or several members priced

Negishi array 45971646 (masses4_N5, masses5_N4; census solve 319.1 s and 438.5 s, instrumented), reports by job 45972782 (`facet_split.py`, `facetsearch_report.py` on `out_fr3`). Collected by the coordinator after the teammate was stopped. The walk columns (regions found already known) are not in this run.

#### facet_split masses4_N5

##### masses4_N5: search time by what the facet was (total 49481.5 ms)

| facet | facets | ms | share of search |
|---|---:|---:|---:|
| walk, single vanishing row, rank-1 declined: reason 5 | 6397 | 27707.5 | 56.0% |
| walk, single vanishing row, rank-1 declined: reason 3 (a clearly nonzero pivot (measure above 1e-6)) | 723 | 13263.6 | 26.8% |
| rank-1 answered, P- empty or two or more members (nz=1) | 537472 | 7004.5 | 14.2% |
| rank-1 answered, one member | 218632 | 1019.3 | 2.1% |
| Case 1 (fast toggle) | 158541 | 321.1 | 0.6% |
| no vanishing row / other | 65054 | 80.8 | 0.2% |
| walk, two or more vanishing rows (reason 1) | 2275 | 68.4 | 0.1% |
| walk, single vanishing row, rank-1 declined: reason 10 | 21 | 14.5 | 0.0% |
| walk, single vanishing row, rank-1 declined: reason 3 (rho nonzero (a toggle the Case-1 path did not take)) | 26 | 1.8 | 0.0% |
#### facetsearch_report masses4_N5
##### Per region: mplcp search against the certified DAQP test on all unseen one-index changes

| problem | regions | mplcp search ms | DAQP ms on all unseen one-index changes | regions where mplcp is cheaper | per-region ideal saving, share of solve | candidates tested | certified empty | nonempty | LP fallback | LICQ violated |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 67119 | 49481.5 | 6439.8 | 29% | 15.0% | 5456760 | 848692 | 28040 | 2089 | 4577939 |

##### Per facet type: mplcp search against the certified DAQP test on the same candidates

| problem | class | facets | mplcp ms | DAQP ms (same candidates) | candidates | emitted by mplcp | certified empty | nonempty | nonempty point on the facet | LP fallback | LICQ |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | Case 1 | 158541 | 321.1 | 173.0 | 28667 | 43778 | 6098 | 19736 | 12102 | 25 | 2808 |
| masses4_N5 | rank-1 | 218632 | 1019.3 | 69.5 | 16825 | 16818 | 1168 | 8781 | 4475 | 13 | 6863 |
| masses4_N5 | other Case 2 (walks, rank-1 with empty or several members) | 546914 | 48060.3 | - | 956371 | 81694 | 295971 | 31518 | 15154 | 1687 | 627195 |
| masses4_N5 | no vanishing row | 65054 | 80.8 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

##### Ceilings, and facets skippable by a Seen lookup

| problem | split: Case 1 mplcp, rank-1 DAQP, multi-row walk: saving, share of solve | ideal per-facet choice (Case 1 and rank-1): saving | per-region ideal: saving | rank-1 facets whose members are all in Seen | all Case-2 facets with that property | Case-1 facets whose toggle is in Seen |
|---|---:|---:|---:|---|---|---|
| masses4_N5 | 0.3% | 0.4% | 15.0% | 6220 of 218632 (3%), search 21.7 ms, violations 0 | 28638 of 765546 Case-2 (4%) | Case 1: 57386 of 158541 skippable, 112.9 ms, violations 0 |

##### Rank-1 facets answered with P- empty or several members, priced by DAQP

| problem | rank-1 facets with empty P- or several members | mplcp ms | DAQP ms (members and the facet's A xor {c}) | candidates | certified empty | nonempty | LICQ violated | LP fallback |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 537472 | 7004.5 | 3388.5 | 956371 | 295971 | 31518 | 627195 | 1687 |

##### Completed ceiling of the split

| problem | split ceiling with all rank-1-answered facets priced by DAQP, share of solve | same, with the reason 3, 5 and 10 walks counted as rank-1 | walk time of those facets ms |
|---|---:|---:|---:|
| masses4_N5 | 1.4% | 14.3% | 40987.4 |

##### Correlation parent to child (Pearson)

| problem | parent-child pairs | facets f | rank-1 facets | multi-row facets | empty rate of rank-1 members | search time |
|---|---:|---:|---:|---:|---:|---:|
| masses4_N5 | 67118 | 0.47 | 0.41 | 0.44 | 0.22 | 0.02 |

##### Spatial pattern

| problem | bin | regions | mean facets | mean rank-1 facets | mean multi-row facets | empty rate of rank-1 members | mean search us per region |
|---|---|---:|---:|---:|---:|---:|---:|
| masses4_N5 | margin [9.99413e-09, 5.99513e-07) | 16017 | 20.9 | 2.76 | 7.48 | 0.11 | 1708.4 |
| masses4_N5 | margin [5.99513e-07, 3.07861e-05) | 16017 | 21.5 | 3.35 | 8.25 | 0.09 | 301.5 |
| masses4_N5 | margin [3.07861e-05, 0.0131148) | 16017 | 24.2 | 3.68 | 9.03 | 0.04 | 138.5 |
| masses4_N5 | margin [0.0131148, 5.83243) | 16017 | 23.7 | 3.48 | 8.38 | 0.08 | 768.4 |
| masses4_N5 | no Theta row [1e+08, 1e+10) | 3051 | 13.7 | 1.99 | 5.25 | 0.09 | 905.6 |
| masses4_N5 | log10 radius [-8, -6) | 26067 | 20.7 | 2.78 | 7.49 | 0.12 | 1641.7 |
| masses4_N5 | log10 radius [-6, -4) | 24748 | 21.6 | 3.41 | 8.25 | 0.08 | 181.8 |
| masses4_N5 | log10 radius [-4, -2) | 13696 | 24.2 | 3.62 | 8.92 | 0.03 | 131.5 |
| masses4_N5 | log10 radius [-2, 0) | 2604 | 32.2 | 4.57 | 9.61 | 0.00 | 147.1 |
| masses4_N5 | log10 radius [0, 4) | 4 | 89.5 | 23.50 | 45.00 | 0.00 | 738.6 |

##### Predictor: one threshold on a quantity known at pop time

| problem | best single rule for choosing DAQP per region | saving as share of the per-region ideal |
|---|---|---:|
| masses4_N5 | use DAQP when unseen one-index changes >= 80 | 97% |
#### facet_split masses5_N4

##### masses5_N4: search time by what the facet was (total 31147.0 ms)

| facet | facets | ms | share of search |
|---|---:|---:|---:|
| walk, single vanishing row, rank-1 declined: reason 5 | 3675 | 18601.0 | 59.7% |
| rank-1 answered, P- empty or two or more members (nz=1) | 502043 | 9498.4 | 30.5% |
| rank-1 answered, one member | 224640 | 1299.3 | 4.2% |
| walk, single vanishing row, rank-1 declined: reason 3 (a clearly nonzero pivot (measure above 1e-6)) | 60 | 1154.6 | 3.7% |
| Case 1 (fast toggle) | 153563 | 328.0 | 1.1% |
| walk, single vanishing row, rank-1 declined: reason 10 | 114 | 187.2 | 0.6% |
| no vanishing row / other | 34758 | 49.3 | 0.2% |
| walk, two or more vanishing rows (reason 1) | 917 | 27.9 | 0.1% |
| walk, single vanishing row, rank-1 declined: reason 3 (rho nonzero (a toggle the Case-1 path did not take)) | 21 | 1.2 | 0.0% |
#### facetsearch_report masses5_N4
##### Per region: mplcp search against the certified DAQP test on all unseen one-index changes

| problem | regions | mplcp search ms | DAQP ms on all unseen one-index changes | regions where mplcp is cheaper | per-region ideal saving, share of solve | candidates tested | certified empty | nonempty | LP fallback | LICQ violated |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 43854 | 31147.0 | 2868.0 | 18% | 6.9% | 3142593 | 243990 | 11896 | 898 | 2885809 |

##### Per facet type: mplcp search against the certified DAQP test on the same candidates

| problem | class | facets | mplcp ms | DAQP ms (same candidates) | candidates | emitted by mplcp | certified empty | nonempty | nonempty point on the facet | LP fallback | LICQ |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | Case 1 | 153563 | 328.0 | 104.1 | 13093 | 29165 | 2085 | 8661 | 4643 | 29 | 2318 |
| masses5_N4 | rank-1 | 224640 | 1299.3 | 44.1 | 14861 | 14843 | 726 | 4657 | 2068 | 10 | 9468 |
| masses5_N4 | other Case 2 (walks, rank-1 with empty or several members) | 506830 | 29470.3 | - | 725415 | 63423 | 98681 | 16628 | 8253 | 482 | 609624 |
| masses5_N4 | no vanishing row | 34758 | 49.3 | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

##### Ceilings, and facets skippable by a Seen lookup

| problem | split: Case 1 mplcp, rank-1 DAQP, multi-row walk: saving, share of solve | ideal per-facet choice (Case 1 and rank-1): saving | per-region ideal: saving | rank-1 facets whose members are all in Seen | all Case-2 facets with that property | Case-1 facets whose toggle is in Seen |
|---|---:|---:|---:|---|---|---|
| masses5_N4 | 0.3% | 0.4% | 6.9% | 40121 of 224640 (18%), search 137.6 ms, violations 0 | 153347 of 731470 Case-2 (21%) | Case 1: 87167 of 153563 skippable, 182.5 ms, violations 0 |

##### Rank-1 facets answered with P- empty or several members, priced by DAQP

| problem | rank-1 facets with empty P- or several members | mplcp ms | DAQP ms (members and the facet's A xor {c}) | candidates | certified empty | nonempty | LICQ violated | LP fallback |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 502043 | 9498.4 | 1385.4 | 725415 | 98681 | 16628 | 609624 | 482 |

##### Completed ceiling of the split

| problem | split ceiling with all rank-1-answered facets priced by DAQP, share of solve | same, with the reason 3, 5 and 10 walks counted as rank-1 | walk time of those facets ms |
|---|---:|---:|---:|
| masses5_N4 | 2.1% | 6.7% | 19944.0 |

##### Correlation parent to child (Pearson)

| problem | parent-child pairs | facets f | rank-1 facets | multi-row facets | empty rate of rank-1 members | search time |
|---|---:|---:|---:|---:|---:|---:|
| masses5_N4 | 43853 | 0.44 | 0.33 | 0.31 | 0.12 | 0.00 |

##### Spatial pattern

| problem | bin | regions | mean facets | mean rank-1 facets | mean multi-row facets | empty rate of rank-1 members | mean search us per region |
|---|---|---:|---:|---:|---:|---:|---:|
| masses5_N4 | margin [9.5972e-09, 1.2345e-07) | 10962 | 31.4 | 4.65 | 11.13 | 0.05 | 1712.7 |
| masses5_N4 | margin [1.2345e-07, 1.61011e-06) | 10962 | 32.6 | 4.93 | 11.62 | 0.07 | 640.8 |
| masses5_N4 | margin [1.61011e-06, 5.0795e-05) | 10962 | 33.8 | 5.23 | 11.46 | 0.06 | 251.9 |
| masses5_N4 | margin [5.0795e-05, 2.19927) | 10962 | 39.1 | 5.67 | 12.02 | 0.03 | 235.9 |
| masses5_N4 | no Theta row [1e+08, 1e+10) | 6 | 12.3 | 1.67 | 3.00 | - | 41.5 |
| masses5_N4 | log10 radius [-8, -6) | 20662 | 31.7 | 4.75 | 11.27 | 0.06 | 1242.4 |
| masses5_N4 | log10 radius [-6, -4) | 14932 | 34.3 | 5.29 | 11.63 | 0.05 | 252.4 |
| masses5_N4 | log10 radius [-4, -2) | 6485 | 38.3 | 5.51 | 12.06 | 0.04 | 207.0 |
| masses5_N4 | log10 radius [-2, 0) | 1771 | 46.8 | 6.51 | 12.33 | 0.00 | 202.7 |
| masses5_N4 | log10 radius [0, 4) | 4 | 100.0 | 24.50 | 45.00 | 0.00 | 1415.6 |

##### Predictor: one threshold on a quantity known at pop time

| problem | best single rule for choosing DAQP per region | saving as share of the per-region ideal |
|---|---|---:|
| masses5_N4 | use DAQP when Case-2 facets >= 5 | 98% |
