
### masses5_N3__combinatorial  (total 52,498,850,775 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 44,081,823,299 | 83.97 | `solver::lp_core::rev::iterate` |
| 2,518,772,826 | 4.80 | `solver::lp_core::Tab::iterate` |
| 1,181,777,080 | 2.25 | `core::iter::traits::iterator::Iterator::try_fold` |
| 1,099,398,293 | 2.09 | `solver::lp_core::rev::run` |
| 462,205,313 | 0.88 | `mpqp_utils::propagate_box` |
| 403,657,957 | 0.77 | `mpqp_utils::lp_flags` |
| 234,505,534 | 0.45 | `__memset_avx2_unaligned_erms` |
| 216,483,497 | 0.41 | `mpqp_utils::gen_cr_from_kkt` |
| 200,156,889 | 0.38 | `boxlp::engine_bound` |
| 196,360,562 | 0.37 | `program::MpProgram::region_rows` |
| 179,104,203 | 0.34 | `solver::lp_core::solve_in` |
| 174,875,116 | 0.33 | `__memcpy_avx_unaligned_erms` |
| 163,462,189 | 0.31 | `_int_malloc` |
| 141,201,470 | 0.27 | `solver::lp_core::rev::crash_eq` |
| 121,398,012 | 0.23 | `_int_free` |
| 95,276,860 | 0.18 | `utils::remove_duplicate_rows` |
| 83,728,125 | 0.16 | `mpqp_utils::gen_cr_from_law_lambda_first` |
| 59,816,685 | 0.11 | `linalg::Lu::solve` |
| 45,745,508 | 0.09 | `solver::lp_core::solve_from` |
| 44,933,981 | 0.09 | `malloc` |
| 30,262,014 | 0.06 | `free` |
| 27,618,252 | 0.05 | `calloc` |
| 26,596,790 | 0.05 | `linalg::Mat::select_rows` |
| 22,665,938 | 0.04 | `malloc_consolidate` |
| 18,089,956 | 0.03 | `realloc` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 52,474,493,607 | 99.95 | `algorithms::combinatorial` |
| 52,341,516,864 | 99.70 | `algorithms::combinatorial_mask::{{closure}}` |
| 52,260,417,369 | 99.55 | `algorithms::GroupCtx::check` |
| 51,777,258,684 | 98.63 | `mpqp_utils::gen_cr_from_law_lambda_first` |
| 51,201,537,103 | 97.53 | `mpqp_utils::gen_cr_from_kkt` |
| 48,476,655,850 | 92.34 | `solver::lp_core::solve_from` |
| 46,628,593,496 | 88.82 | `solver::lp_core::rev::solve` |
| 46,618,944,065 | 88.80 | `solver::lp_core::rev::run` |
| 45,265,177,680 | 86.22 | `solver::lp_core::rev::iterate` |
| 37,219,057,732 | 70.89 | `mpqp_utils::lp_flags` |
| 22,200,849,234 | 42.29 | `boxlp::engine_bound` |
| 14,503,921,875 | 27.63 | `solver::lp::lp_feasible_from` |
| 2,981,184,083 | 5.68 | `solver::lp_core::solve_in` |
| 2,614,839,861 | 4.98 | `solver::lp_core::Tab::iterate` |
| 1,295,339,570 | 2.47 | `solver::lp::lp_feasible_point` |
| 1,181,777,080 | 2.25 | `core::iter::traits::iterator::Iterator::try_fold` |
| 716,912,354 | 1.37 | `utils::chebyshev_ball` |

### masses5_N3__mplcp  (total 82,095,058,782 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 61,456,256,399 | 74.86 | `solver::lp_core::rev::iterate` |
| 6,048,970,621 | 7.37 | `solver::lp_core::Tab::iterate` |
| 2,558,610,504 | 3.12 | `boxlp::box_chain_cut` |
| 2,073,161,869 | 2.53 | `algorithms::mplcp::adjacent` |
| 1,124,901,476 | 1.37 | `solver::lp_core::rev::run` |
| 1,023,636,848 | 1.25 | `core::iter::traits::iterator::Iterator::try_fold` |
| 619,366,388 | 0.75 | `__memcpy_avx_unaligned_erms` |
| 487,981,054 | 0.59 | `__memset_avx2_unaligned_erms` |
| 482,925,577 | 0.59 | `mpqp_utils::propagate_box` |
| 458,342,504 | 0.56 | `algorithms::mplcp::facet_polytope` |
| 448,787,904 | 0.55 | `utils::unique_hyperplane_flags` |
| 415,168,615 | 0.51 | `boxlp::fill_r` |
| 365,099,500 | 0.44 | `algorithms::mplcp::build::build_region` |
| 312,464,860 | 0.38 | `_int_free` |
| 286,535,148 | 0.35 | `mpqp_utils::lp_flags` |
| 286,174,998 | 0.35 | `algorithms::mplcp::Tab::flush` |
| 259,088,226 | 0.32 | `_int_malloc` |
| 253,052,044 | 0.31 | `linalg::Lu::solve` |
| 244,664,036 | 0.30 | `algorithms::mplcp::pivot_measure` |
| 236,409,131 | 0.29 | `algorithms::mplcp::null_basis_into` |
| 187,154,686 | 0.23 | `solver::lp_core::solve_in` |
| 164,055,118 | 0.20 | `program::MpProgram::region_rows` |
| 159,686,149 | 0.19 | `boxlp::engine_bound` |
| 144,853,425 | 0.18 | `malloc` |
| 133,174,320 | 0.16 | `solver::lp_core::rev::crash_eq` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 82,075,143,780 | 99.98 | `algorithms::mplcp::solve_with_dedupe` |
| 82,074,332,078 | 99.97 | `algorithms::mplcp::pivot_solve` |
| 75,570,663,266 | 92.05 | `algorithms::mplcp::build_cand` |
| 74,905,159,195 | 91.24 | `algorithms::mplcp::build_checked` |
| 74,896,552,039 | 91.23 | `algorithms::mplcp::build::build_region` |
| 63,842,516,781 | 77.77 | `solver::lp_core::rev::solve` |
| 63,833,217,282 | 77.76 | `solver::lp_core::rev::run` |
| 62,481,303,530 | 76.11 | `solver::lp_core::rev::iterate` |
| 51,224,468,425 | 62.40 | `solver::lp_core::solve_from` |
| 27,701,224,130 | 33.74 | `mpqp_utils::gen_cr_from_prepared` |
| 26,884,460,521 | 32.75 | `mpqp_utils::lp_flags` |
| 19,392,336,002 | 23.62 | `utils::chebyshev_ball` |
| 17,598,352,052 | 21.44 | `boxlp::engine_bound` |
| 17,433,359,697 | 21.24 | `solver::lp::lp_point_from` |
| 16,200,125,251 | 19.73 | `solver::lp::lp_feasible_from` |
| 6,704,481,819 | 8.17 | `solver::lp_core::solve_in` |
| 6,453,866,332 | 7.86 | `algorithms::mplcp::expand_candidates` |
| 6,399,511,071 | 7.80 | `algorithms::mplcp::adjacent` |
| 6,264,334,598 | 7.63 | `solver::lp_core::Tab::iterate` |
| 5,560,552,553 | 6.77 | `boxlp::box_chain_cut` |
| 1,023,636,848 | 1.25 | `core::iter::traits::iterator::Iterator::try_fold` |

### pop_021__combinatorial_graph  (total 530,028,613 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 386,308,337 | 72.88 | `solver::lp_core::rev::iterate` |
| 27,351,441 | 5.16 | `solver::lp_core::rev::run` |
| 14,310,558 | 2.70 | `mpqp_utils::lp_flags` |
| 13,155,871 | 2.48 | `boxlp::engine_bound` |
| 9,510,144 | 1.79 | `_int_malloc` |
| 9,102,203 | 1.72 | `mpqp_utils::propagate_box` |
| 8,558,856 | 1.61 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 8,477,609 | 1.60 | `mpqp_utils::gen_cr_from_kkt` |
| 8,290,142 | 1.56 | `_int_free` |
| 3,844,478 | 0.73 | `utils::remove_duplicate_rows` |
| 3,048,977 | 0.58 | `__memcpy_avx_unaligned_erms` |
| 2,893,795 | 0.55 | `malloc` |
| 2,537,794 | 0.48 | `solver::lp_core::rev::crash_eq` |
| 2,331,338 | 0.44 | `__memset_avx2_unaligned_erms` |
| 2,185,441 | 0.41 | `calloc` |
| 2,065,215 | 0.39 | `free` |
| 2,038,622 | 0.38 | `algorithms::combinatorial_graph` |
| 1,891,044 | 0.36 | `linalg::Mat::select_rows` |
| 1,767,409 | 0.33 | `program::MpProgram::region_rows` |
| 1,584,252 | 0.30 | `solver::lp_core::solve_from` |
| 1,279,240 | 0.24 | `malloc_consolidate` |
| 1,278,445 | 0.24 | `mpqp_utils::lambda_rows_feasible_raw` |
| 1,138,684 | 0.21 | `realloc` |
| 844,530 | 0.16 | `_int_realloc` |
| 814,130 | 0.15 | `utils::numerically_nonzero_rows` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 525,938,912 | 99.23 | `algorithms::combinatorial_graph` |
| 522,008,567 | 98.49 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 476,484,702 | 89.90 | `mpqp_utils::gen_cr_from_kkt` |
| 421,399,586 | 79.51 | `solver::lp_core::rev::solve` |
| 420,862,742 | 79.40 | `solver::lp_core::rev::run` |
| 412,696,947 | 77.86 | `solver::lp_core::solve_from` |
| 407,699,121 | 76.92 | `mpqp_utils::lp_flags` |
| 386,437,073 | 72.91 | `solver::lp_core::rev::iterate` |
| 305,482,164 | 57.64 | `boxlp::engine_bound` |
| 82,652,792 | 15.59 | `solver::lp::lp_feasible_from` |
| 14,718,147 | 2.78 | `solver::lp::lp_feasible_point` |
| 10,839,104 | 2.05 | `_int_malloc` |
| 10,431,078 | 1.97 | `mpqp_utils::lambda_rows_feasible_raw` |
| 10,237,711 | 1.93 | `calloc` |
| 10,067,735 | 1.90 | `free` |
| 9,773,869 | 1.84 | `solver::lp::lp_feasible` |
| 9,102,203 | 1.72 | `mpqp_utils::propagate_box` |
| 8,953,965 | 1.69 | `_int_free` |
| 6,676,400 | 1.26 | `alloc::raw_vec::RawVecInner<A>::finish_grow` |
| 5,717,804 | 1.08 | `realloc` |
| 5,650,054 | 1.07 | `malloc` |

### pop_021__mplcp  (total 815,521,355 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 245,931,002 | 30.16 | `boxlp::box_chain_cut` |
| 180,941,710 | 22.19 | `solver::lp_core::rev::iterate` |
| 62,125,434 | 7.62 | `algorithms::mplcp::adjacent` |
| 32,246,630 | 3.95 | `algorithms::mplcp::facet_polytope` |
| 25,727,577 | 3.15 | `_int_free` |
| 24,060,496 | 2.95 | `algorithms::mplcp::build::build_region` |
| 20,067,782 | 2.46 | `_int_malloc` |
| 15,889,670 | 1.95 | `algorithms::mplcp::null_basis_into` |
| 15,062,347 | 1.85 | `solver::lp_core::rev::run` |
| 13,432,593 | 1.65 | `algorithms::pdaqp::daqp::Daqp::run` |
| 12,661,820 | 1.55 | `utils::unique_hyperplane_flags` |
| 11,866,687 | 1.46 | `malloc` |
| 10,414,815 | 1.28 | `boxlp::fill_r` |
| 9,527,925 | 1.17 | `algorithms::mplcp::null_basis` |
| 9,122,477 | 1.12 | `mpqp_utils::propagate_box` |
| 6,739,945 | 0.83 | `__memcpy_avx_unaligned_erms` |
| 6,504,928 | 0.80 | `free` |
| 6,129,013 | 0.75 | `linalg::Lu::solve` |
| 6,033,156 | 0.74 | `algorithms::mplcp::pivot_measure` |
| 5,906,940 | 0.72 | `algorithms::pdaqp::daqp::Daqp::ldl_add` |
| 5,082,905 | 0.62 | `boxlp::init_state` |
| 4,976,944 | 0.61 | `realloc` |
| 4,960,307 | 0.61 | `<alloc::vec::Vec<T> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<T,I>>::from_iter` |
| 4,831,986 | 0.59 | `utils::chebyshev_ball` |
| 4,748,076 | 0.58 | `program::MpProgram::region_rows` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 811,224,420 | 99.47 | `algorithms::mplcp::solve_with_dedupe` |
| 810,528,580 | 99.39 | `algorithms::mplcp::pivot_solve` |
| 510,897,063 | 62.65 | `algorithms::mplcp::build_cand` |
| 500,969,912 | 61.43 | `algorithms::mplcp::build_checked` |
| 500,040,199 | 61.32 | `algorithms::mplcp::build::build_region` |
| 303,915,712 | 37.27 | `boxlp::box_chain_cut` |
| 294,967,569 | 36.17 | `algorithms::mplcp::expand_candidates` |
| 291,522,821 | 35.75 | `algorithms::mplcp::adjacent` |
| 199,272,037 | 24.43 | `solver::lp_core::rev::solve` |
| 199,022,260 | 24.40 | `solver::lp_core::rev::run` |
| 181,050,871 | 22.20 | `solver::lp_core::rev::iterate` |
| 132,558,167 | 16.25 | `solver::lp_core::solve_from` |
| 82,095,123 | 10.07 | `solver::lp::lp_feasible_from` |
| 75,718,277 | 9.28 | `utils::chebyshev_ball` |
| 58,615,383 | 7.19 | `algorithms::mplcp::facet_polytope` |
| 33,293,333 | 4.08 | `alloc::raw_vec::RawVecInner<A>::finish_grow` |
| 28,805,052 | 3.53 | `free` |
| 28,614,601 | 3.51 | `solver::lp::lp_point_from` |
| 27,855,154 | 3.42 | `realloc` |
| 26,694,685 | 3.27 | `_int_free` |
| 23,112,074 | 2.83 | `boxlp::engine_bound` |
| 22,986,443 | 2.82 | `_int_malloc` |
| 22,877,817 | 2.81 | `_int_realloc` |
| 22,298,921 | 2.73 | `algorithms::mplcp::daqp_certainly_empty` |
| 21,818,938 | 2.68 | `boxlp::init_state` |

### rand_t8_x5_m20_s1__combinatorial_graph  (total 9,832,875,091 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 7,650,702,748 | 77.81 | `solver::lp_core::rev::iterate` |
| 467,252,005 | 4.75 | `solver::lp_core::rev::run` |
| 199,071,217 | 2.02 | `boxlp::engine_bound` |
| 159,255,531 | 1.62 | `mpqp_utils::lp_flags` |
| 147,179,267 | 1.50 | `_int_malloc` |
| 144,922,053 | 1.47 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 130,748,602 | 1.33 | `mpqp_utils::propagate_box` |
| 118,885,853 | 1.21 | `_int_free` |
| 95,807,938 | 0.97 | `__memset_avx2_unaligned_erms` |
| 89,247,248 | 0.91 | `mpqp_utils::gen_cr_from_kkt` |
| 45,531,849 | 0.46 | `program::MpProgram::region_rows` |
| 40,842,371 | 0.42 | `malloc` |
| 39,380,320 | 0.40 | `__memcpy_avx_unaligned_erms` |
| 33,321,755 | 0.34 | `solver::lp_core::rev::crash_eq` |
| 32,766,867 | 0.33 | `utils::remove_duplicate_rows` |
| 32,165,930 | 0.33 | `calloc` |
| 29,504,546 | 0.30 | `free` |
| 24,168,538 | 0.25 | `mpqp_utils::lambda_rows_feasible_raw` |
| 23,132,676 | 0.24 | `linalg::Mat::select_rows` |
| 22,618,379 | 0.23 | `solver::lp_core::solve_from` |
| 21,179,784 | 0.22 | `algorithms::combinatorial_graph` |
| 19,923,675 | 0.20 | `malloc_consolidate` |
| 15,069,184 | 0.15 | `realloc` |
| 14,071,985 | 0.14 | `program::MpProgram::complete_primal_law` |
| 13,189,294 | 0.13 | `linalg::is_full_rank_rows` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 9,805,853,476 | 99.73 | `algorithms::combinatorial_graph` |
| 9,764,937,481 | 99.31 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 8,688,879,748 | 88.37 | `mpqp_utils::gen_cr_from_kkt` |
| 8,242,239,136 | 83.82 | `solver::lp_core::rev::solve` |
| 8,234,264,338 | 83.74 | `solver::lp_core::rev::run` |
| 8,155,132,930 | 82.94 | `solver::lp_core::solve_from` |
| 7,724,698,158 | 78.56 | `mpqp_utils::lp_flags` |
| 7,652,862,109 | 77.83 | `solver::lp_core::rev::iterate` |
| 6,180,822,704 | 62.86 | `boxlp::engine_bound` |
| 1,308,532,021 | 13.31 | `solver::lp::lp_feasible_from` |
| 465,712,434 | 4.74 | `solver::lp::lp_feasible_point` |
| 210,797,428 | 2.14 | `calloc` |
| 166,486,058 | 1.69 | `_int_malloc` |
| 147,503,851 | 1.50 | `free` |
| 143,071,006 | 1.46 | `mpqp_utils::lambda_rows_feasible_raw` |
| 131,555,390 | 1.34 | `_int_free` |
| 131,500,262 | 1.34 | `mpqp_utils::propagate_box` |
| 113,285,586 | 1.15 | `solver::lp::lp_feasible` |
| 110,372,110 | 1.12 | `__rustc::__rust_alloc_zeroed` |
| 95,807,938 | 0.97 | `__memset_avx2_unaligned_erms` |

### rand_t8_x5_m20_s1__mplcp  (total 12,640,244,735 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 4,418,132,010 | 34.95 | `boxlp::box_chain_cut` |
| 2,214,007,375 | 17.52 | `solver::lp_core::rev::iterate` |
| 823,614,124 | 6.52 | `algorithms::pdaqp::daqp::Daqp::run` |
| 680,695,066 | 5.39 | `algorithms::mplcp::adjacent` |
| 370,600,107 | 2.93 | `algorithms::pdaqp::daqp::Daqp::ldl_add` |
| 325,485,443 | 2.57 | `_int_free` |
| 283,091,170 | 2.24 | `algorithms::mplcp::facet_polytope` |
| 272,294,957 | 2.15 | `algorithms::mplcp::build::build_region` |
| 271,845,471 | 2.15 | `_int_malloc` |
| 183,268,666 | 1.45 | `solver::lp_core::rev::run` |
| 178,400,153 | 1.41 | `algorithms::mplcp::null_basis_into` |
| 150,309,826 | 1.19 | `algorithms::mplcp::daqp_certainly_empty` |
| 149,543,591 | 1.18 | `boxlp::fill_r` |
| 147,988,389 | 1.17 | `malloc` |
| 145,980,622 | 1.15 | `utils::unique_hyperplane_flags` |
| 137,038,920 | 1.08 | `linalg::Lu::solve` |
| 133,301,686 | 1.05 | `mpqp_utils::propagate_box` |
| 119,653,843 | 0.95 | `__memset_avx2_unaligned_erms` |
| 104,208,777 | 0.82 | `<alloc::vec::Vec<T> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<T,I>>::from_iter` |
| 98,484,983 | 0.78 | `algorithms::mplcp::null_basis` |
| 93,011,817 | 0.74 | `linalg::Lu::new` |
| 89,266,833 | 0.71 | `__memcpy_avx_unaligned_erms` |
| 80,725,490 | 0.64 | `free` |
| 80,466,962 | 0.64 | `algorithms::mplcp::Tab::flush` |
| 78,022,540 | 0.62 | `realloc` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 12,613,493,136 | 99.79 | `algorithms::mplcp::solve_with_dedupe` |
| 12,612,269,018 | 99.78 | `algorithms::mplcp::pivot_solve` |
| 8,489,736,901 | 67.16 | `algorithms::mplcp::build_cand` |
| 8,307,568,847 | 65.72 | `algorithms::mplcp::build_checked` |
| 8,290,370,117 | 65.59 | `algorithms::mplcp::build::build_region` |
| 5,412,581,190 | 42.82 | `boxlp::box_chain_cut` |
| 4,073,884,997 | 32.23 | `algorithms::mplcp::expand_candidates` |
| 4,032,277,710 | 31.90 | `algorithms::mplcp::adjacent` |
| 2,440,411,604 | 19.31 | `solver::lp_core::rev::solve` |
| 2,437,837,469 | 19.29 | `solver::lp_core::rev::run` |
| 2,215,179,629 | 17.52 | `solver::lp_core::rev::iterate` |
| 2,107,683,860 | 16.67 | `solver::lp_core::solve_from` |
| 1,378,410,967 | 10.90 | `algorithms::mplcp::daqp_certainly_empty` |
| 1,297,173,558 | 10.26 | `solver::lp::lp_feasible_from` |
| 1,223,216,559 | 9.68 | `algorithms::pdaqp::daqp::Daqp::solve` |
| 1,215,694,601 | 9.62 | `algorithms::pdaqp::daqp::Daqp::run` |
| 562,950,845 | 4.45 | `algorithms::mplcp::facet_polytope` |
| 465,605,045 | 3.68 | `alloc::raw_vec::RawVecInner<A>::finish_grow` |
| 464,331,443 | 3.67 | `solver::lp::lp_point_from` |
| 394,055,166 | 3.12 | `utils::chebyshev_ball` |
| 382,805,284 | 3.03 | `realloc` |
| 371,111,116 | 2.94 | `algorithms::pdaqp::daqp::Daqp::ldl_add` |
| 363,785,795 | 2.88 | `boxlp::engine_bound` |
| 357,148,725 | 2.83 | `free` |
| 336,896,880 | 2.67 | `boxlp::init_state` |
