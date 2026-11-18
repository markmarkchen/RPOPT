# Redundancy census of mplcp on the losers (main 2c238728)

Measurement only. Question: on the 54 problems above 0.7 at goal status 8 (`mplcp_goal_status_8.md`), how much of an mplcp solve is repeated work (a pure hot call made again with the same input bits) or discarded work (computed, then thrown away)? Feature `dup_census` (off by default) counts both; 54 losers (groups A 6, B 31, C 5, D 12 of the goal-status-8 table) and 3 controls below 0.7 (pop_046, pop_056, rand_t12_x5_m15_s0, group X) were solved once each, counted.

## Result in five lines

1. **Repeated work is essentially absent.** Over the 57 solves the strict-repeat share (a call with every input bit equal to an earlier call) is 0.00% of the solve for the row-redundancy LPs, the warm Chebyshev LP, `box_chain_cut`, the vertex clip, both laws, the rank-1 member tests (DAQP and LP) and the QP verdict; the largest single figure over all classes is 0.2% (cold Chebyshev on masses4_N4/masses5_N3, 6 and 4 repeats in 5,994 and 1,540 calls). Seen-key computation repeats on 80% of its calls (the key of a set is formed again by `contains_key` then `insert`), but costs 0.01% of the solve. **No cache over these calls would pay**: the solver's `Seen` table and the entry-skip already prevent them.
2. **Discarded work, the one large class: the row LPs whose answer is "redundant".** In the LP-path builder (6 or more parameters; groups B, C, D) 83% of the row LPs (median; range 31% to 95%) end with the row proved redundant, and the answer is one flag. They cost a median 19% (B), 21% (C), 30% (D) of the solve, up to 37%; 47 of the 54 losers are above 2%. The LPs that find the row binding cost 2.9% (B), 14.9% (C), 2.4% (D).
3. **Refused builds are small except on the masses problems.** Builds that ended refused (empty, thin, undecided, singular) cost 11.3% of masses4_N4, 8.0% masses5_N3, 6.4% masses4_N3, 2.6% masses5_N2, 2.1% masses3_N3, 1.6% masses4_N2, and under 0.1% on the other 48 losers. Their stages are the warm and cold Chebyshev LPs (4.1% and 5.2% at most). They are the proofs that a candidate set is empty or thin, so they are not removable unless an exact predictor refuses the candidate earlier (the facet-pair certificate is one).
4. **Small exact-waste classes are already at zero:** exact twin rows (0 on all 57 solves: the twin dedupe works), rows dropped by `remove_duplicate_rows` (0), multiplier work for zero rows (at most 0.1%), owned tableaux dropped unread (at most 4 per solve), facets whose candidates were all already seen (0.0% median, 1.3% at most), built-then-refused after the margin check (8 regions on masses4_N4).
5. **Facets that return no candidate** cost 11 to 15% of the solve (median per group) and are an upper bound on waste, not waste: most prove that the neighbour is outside Theta or empty. Their split by class is in `mplcp_reprofile_gs7.md` (degen_profile).

## Method

- **Feature `dup_census`** (`src/dupcensus.rs`, hooks in `mplcp_build.rs`, `mplcp.rs`, `seen_set.rs`; `examples/dup_census.rs`). Standalone: it does not switch on `lp_census`, `degen_profile` or `radius_split`. Counters are thread-local, used on the solving thread (RAYON_NUM_THREADS=1).
- **Repeat census.** At the entry of each call `dupcensus::enter` hashes the inputs with a 64-bit multiply-xorshift hash over the `to_bits` of every f64 and every index, inserts the hash in a per-solve set, and times the call from the end of hashing to the guard's drop with `rdtsc`. Two keys: **strict** (every input that determines the output bits) and **loose** (problem data only: rows and offsets, not the starting point, the hint or the order). A strict repeat is a call a cache would answer with the same bits; a loose repeat that is not strict would give the same answer up to the solver's path. A 64-bit collision can only add a false repeat (probability about n^2/2^65, below 1e-6 at 1e7 calls); nothing is ever read back from the sets.
- **Hooked calls and the hashed inputs** (why they suffice):

| class | entry point | strict key | loose key |
|---|---|---|---|
| row_lp | `lp_row_binds` in `lp_path` and in the clip-failure path of `build_region` | bits of the live rows `el`, offsets `fl`, box `blo`/`bhi` (the `row_box` input of the Farkas test), row index p, centre (start point) | rows, offsets, box, p |
| cheb_warm | `cheb_from(e, f, start_r)` | `e`, `f`, start point and radius | `e`, `f` |
| cheb_cold | `chebyshev_ball(e, f, [])` in `build_region` | `e`, `f` (the LP has no other input) | same |
| start_lp | `lp_feasible_point(e, f, [], None)` | `e`, `f` | same |
| box_chain | `box_chain_cut` | `el`, `fl`, box, centre, start point, parent box points and the entry flag; global modes constant in a solve | `el`, `fl`, box |
| clip | `clip_flags` (wrapper of `clip_n`) | `e`, `f`, box, row order, `want`, `ru`; the clip budget is a constant of the solve | `e`, `f`, box |
| law_active | `optimal_control_law_dual(active_set)` | active set (the program is fixed) | same |
| law_tableau | `candidate_law` | active set, pivot (row, column), and for a pivot of the parent: the parent's law rows of the pivot row and of every basic z of the set, and the pivot-column entries (everything `child_law`/`pivot_law_row` read) | active set, pivot |
| member_daqp | `daqp_certainly_empty(e, f, d1, bound)` | rows, offsets, d1, bound. Not pure when the adaptive pause (`DqState`) is on: a paused call answers false without solving | same |
| member_lp | `chebyshev_ball_status` at the three rank-1 member/facet sites | rows, offsets | same |
| seen_key | `SeenSet::key_of` | the index set | same |
| qp_verdict | `solve_theta(centre)` inside `qp_verdict_inner` | centre | same |

- **Discard census.** `build_checked` is wrapped (`build_checked_att`) so that the stage cycles of an attempt (tableau law, KKT law, start LP, facet-pair bound, warm and cold Chebyshev, primal law, clip, box chain, row tests, tightness/QP) are charged to its outcome (built, empty, thin, undecided, singular; tableau law or active-set law). Stages of attempts that ended refused are discarded work. Also counted: a tableau-law attempt replaced by a rescue, a built region refused by the margin check, KKT cycles times the dropped-row share for zero rows (an estimate), exact twin rows and the rows `remove_duplicate_rows` drops, owned tableaux dropped unread (count only), and per facet of `expand_candidates` the cycles and the candidates, with a flag per candidate from the claim loop (all-known facets).
- **Run.** `examples/dup_census` (release, fat LTO, cache key `src-d26dc7dcfe14-...-ex-5a57d938f831`), one task per problem (1 CPU, 1900M, array 46173019, all 57 COMPLETED): one uncounted solve (the plain reference), then one counted solve. Scripts `bench/redundancy_census/`, raw `bench/results/mplcp_redundancy_census_raw/census/`.
- **Cost of the instrumentation (estimates).** Hashing and set inserts take a median 4.6% of the counted solve (group medians 4.5% to 5.5%) (`hash_cycles`); timers inside the guards add about 25 cycles per timed call, subtracted in the repeat shares. Counted over plain: 1.08 median on the 20 solves above 1 s (range 1.03 to 1.10, groups B and D 1.06 and 1.07). The plain reference is the first solve in the process (cold caches), so on sub-second problems the ratio is noisy and below 1 (A 0.90, C 0.89): read those as "no more than a few percent".
- **Coverage limit.** Group A (4 to 5 parameters) builds regions with the vertex clip; the row LPs, box chain and the shared-builder row tests of `mpqp_utils` are not hooked (they are not reached unless the clip fails), so those classes read 0 there. The clip itself, the laws, warm Chebyshev and the member tests are hooked and show no repeats.

## Check that the default build is unchanged and that counting changes no result

- Every hook is behind `cfg(feature = "dup_census")`. The lines that exist in both builds are macro calls (`dup_time!`, `dup_call!`) that expand to the original expression when the feature is off, the rewrite of the clip-failure row map into a block with the same condition, the split of the row-test `collect` under `cfg`, and `use self::build_checked as build_checked_att` (an alias of the same function). `CARGO_BUILD_JOBS=2 cargo check` with and without the feature: both finish with the same 13 warnings of the library (all existing).
- **region_hash gate, 163 programs** (`bench/redundancy_census/gate_cmp.py`, array 46173077, 489 tasks all COMPLETED): the sorted active sets of `main 2c238728`, of this tree with the feature off, and of this tree with the feature on and the counters running are identical on 163 of 163, and the `region_hash` lines are identical too.

## Share of the solve by call class and by discard class, per group

Shares are of the counted solve's cycles, median over the group with the maximum in brackets (not only repeats: the cost of the whole class). The strict-repeat shares are in `tables.md` and are 0.00 everywhere except seen_key.

| class | A | B | C | D |
|---|---:|---:|---:|---:|
| row_lp | 0.0% (0%) | 21.3% (40%) | 33.3% (40%) | 31.7% (40%) |
| cheb_warm | 8.3% (10%) | 6.0% (13%) | 7.7% (9%) | 5.5% (10%) |
| cheb_cold | 0.0% (0%) | 0.0% (3%) | 0.0% (0%) | 0.0% (5%) |
| start_lp | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) |
| box_chain | 0.0% (0%) | 23.6% (36%) | 0.0% (0%) | 22.5% (33%) |
| clip | 39.6% (53%) | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) |
| law_active | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) |
| law_tableau | 2.8% (4%) | 1.3% (3%) | 1.1% (1%) | 1.7% (2%) |
| member_daqp | 1.5% (5%) | 1.1% (10%) | 0.4% (6%) | 2.5% (10%) |
| member_lp | 1.9% (3%) | 2.3% (11%) | 0.9% (3%) | 3.5% (8%) |
| seen_key | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) |
| qp_verdict | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) |

| discard key | A | B | C | D |
|---|---:|---:|---:|---:|
| rowlp_red | 0.0% (0%) | 19.3% (35%) | 21.1% (24%) | 30.0% (37%) |
| rowlp_bind | 0.0% (0%) | 2.9% (16%) | 14.9% (19%) | 2.4% (8%) |
| refused_total | 0.0% (0%) | 0.0% (6%) | 0.0% (0%) | 0.0% (11%) |
| fac_empty | 12.2% (25%) | 11.2% (24%) | 6.4% (14%) | 14.6% (24%) |
| fac_allknown | 0.0% (0%) | 0.0% (0%) | 0.0% (0%) | 0.0% (1%) |
| expand | 23.7% (33%) | 16.0% (32%) | 14.5% (19%) | 19.1% (31%) |

Row LPs: 47 losers run any; the share of row-LP calls that end "redundant" has median 0.828 (min 0.310, max 0.948). Refused builds above 2% of the solve: masses4_N4 (D) 11.3%, masses5_N3 (D) 8.0%, masses4_N3 (B) 6.4%, masses5_N2 (B) 2.6%, masses3_N3 (B) 2.1%.


Figure: `bench/redundancy_census/fig_redundancy.pdf` (per loser: loose-repeat cycles by class, and discarded work by class; vector PDF).

## Classes above 2% of the solve on several losers

Only two discard classes are above 2% on several losers, and no repeat class is. For each, the exactness condition for a cache or skip, the cache design the `rust-code-optimization` skill requires (full key, collision check, memory bound), and the number of losers touched.

**1. Row LPs that return "redundant" (47 of 54 losers above 2%; B median 19%, C 21%, D 30%; maximum 37%).**
- *Cache:* not worth building. Strict repeats are 0 in all 47 solves, loose repeats at most 33 (row_lp: 598,287 calls on masses4_N4, 1,669,475 on pop_028). Nothing to hit.
- *Design if a hit rate ever appeared* (as the skill requires): key = the bits of `el`, `fl`, the box `blo`/`bhi`, the row index and the centre (the strict key above, 8 bytes per word); on a hash hit compare the stored key words in full before using the stored flag; bound = entries x key bytes. The measured key bytes of the distinct calls are median 1.3 MB and maximum 316 MB per solve (row_lp, `bytes_first`), so a cache would need a byte cap (for example 64 MB with eviction) and per-thread copies counted.
- *Exactness of a skip (the useful idea, not measured here):* the flag is a pure function of (rows, offsets, box, p, centre) only when the LP is decided; an undecided LP keeps the row (`lp_row_binds`), so a skip must return the same flag including that case. A redundancy proof that does not need the LP is an exact certificate: multipliers y >= 0 with e_p = sum y_i e_i and f_p >= sum y_i f_i (checked in O(rows x nt) in floating point with the same tolerance the Farkas acceptance uses). Whether a child's rows contain the certificate rows of its parent's tests is the open question; this census cannot answer it, because it hashes whole row sets, not subsets. The 83% redundant fraction and the 37% maximum share bound the gain.

**2. Refused builds (5 losers above 2%: masses4_N4 11.3%, masses5_N3 8.0%, masses4_N3 6.4%, masses5_N2 2.6%, masses3_N3 2.1%; masses4_N2 1.6%).**
- *Cache:* no. The refused sets are claimed in `Seen`, so the same set is not built again except the undecided releases (rescues: 1 in all 57 solves, on pop_091).
- *Exactness of a skip:* a candidate may be refused without its Chebyshev LPs only if an exact certificate proves the refusal the LPs would give; the facet-pair bound is one (it fires before the warm LP, stage `facet_pair`). The refused stages are 5.2% cold and 4.1% warm Chebyshev at most, law and KKT 0.9%. Design for a certificate memo: key = active set (index words) plus the parent facet row bits; collision check = compare the stored set; memory = 8 bytes per index word per entry, one entry per refused set (up to 12,603 on masses4_N4, about 1 MB).

**Below 2% on all but one or two losers (not worth a cache or skip):** twin rows 0, dedupe-dropped rows 0, zero-row KKT work at most 0.1%, tableau-law rescues 1, owned tableaux dropped 4 at most, all-known facets 1.3% at most (masses5_N3), member tests 2.5% to 3.5% in total and 0 repeats, laws 1% to 3% and 0 repeats, Seen-key repeats 80% of calls at 0.01% of the solve.

**Facets with no candidate (11% to 15% by group, 53 losers above 2%).** These are the proofs that no neighbour exists (or that it is outside Theta); the census cannot tell the avoidable ones. They need a certificate, not a cache; the facet classes (entry skip, index-first, Theta boundary, known toggle, rank-1) with their cycles are in `mplcp_reprofile_gs7.md`.

## Reading for the next round

- The census rules out "cache a repeated call": every hot call of mplcp is already made once per distinct input. The remaining waste is in decisions whose result is a single bit: 19% to 30% of a B/C/D solve is LPs that answer "this row is redundant". A cheaper exact certificate for that bit (or an exact reason to skip the test) is the one class with a double-digit share on most losers.
- Group A (clip) shows no waste in the classes counted; its time is the clip and the facet search.
- Not covered: the shared-builder row tests for 4 to 5 parameters, `pivot_solve_par`, and the facet search internals (see the degen_profile classes).

## Tables

### Summary of the counted solves

| group | n | median counted/plain | median hash share |
|---|---:|---:|---:|
| A | 6 | 0.90 | 0.046 |
| B | 31 | 1.06 | 0.045 |
| C | 5 | 0.89 | 0.055 |
| D | 12 | 1.07 | 0.045 |
| X | 3 | 0.83 | 0.054 |

### Repeated work: share of the solve spent in strict repeats (median over the group; max over problems in brackets)

| class | A | B | C | D | X | all losers: problems with strict repeat share above 2% |
|---|---:|---:|---:|---:|---:|---:|
| row_lp | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| cheb_warm | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| cheb_cold | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.2) | 0.00 (0.0) | 0 |
| start_lp | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| box_chain | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| clip | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| law_active | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| law_tableau | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| member_daqp | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| member_lp | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| seen_key | 0.03 (0.0) | 0.01 (0.0) | 0.02 (0.0) | 0.01 (0.0) | 0.02 (0.0) | 0 |
| qp_verdict | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |

### Repeated work: repeat fraction of calls (strict / loose), median over losers

| class | median calls | strict repeat fraction | loose repeat fraction | loose repeat share of solve (median, max) | class share of solve (median, max) | key bytes of distinct calls (median, max) |
|---|---:|---:|---:|---:|---:|---:|
| row_lp | 18394 | 0.000 | 0.000 | 0.00%, 0.0% | 21.99%, 40.2% | 1.32 MB, 315.6 MB |
| cheb_warm | 2108 | 0.000 | 0.000 | 0.00%, 0.0% | 6.11%, 12.6% | 5.64 MB, 650.8 MB |
| cheb_cold | 0 | 0.000 | 0.000 | 0.00%, 0.2% | 0.00%, 5.2% | 0.00 MB, 37.3 MB |
| start_lp | 0 | 0.000 | 0.000 | 0.00%, 0.0% | 0.00%, 0.0% | 0.00 MB, 0.0 MB |
| box_chain | 1622 | 0.000 | 0.000 | 0.00%, 0.0% | 21.35%, 35.8% | 4.93 MB, 857.4 MB |
| clip | 2106 | 0.000 | 0.000 | 0.00%, 0.0% | 0.02%, 53.1% | 6.49 MB, 735.8 MB |
| law_active | 0 | 0.000 | 0.000 | 0.00%, 0.0% | 0.00%, 0.1% | 0.00 MB, 0.2 MB |
| law_tableau | 2107 | 0.000 | 0.000 | 0.00%, 0.0% | 1.39%, 3.9% | 0.36 MB, 35.4 MB |
| member_daqp | 1758 | 0.000 | 0.000 | 0.00%, 0.0% | 1.33%, 10.2% | 2.14 MB, 1205.9 MB |
| member_lp | 1442 | 0.000 | 0.000 | 0.00%, 0.0% | 2.68%, 11.4% | 1.79 MB, 327.1 MB |
| seen_key | 10408 | 0.796 | 0.796 | 0.01%, 0.0% | 0.01%, 0.1% | 0.09 MB, 9.3 MB |
| qp_verdict | 0 | 0.000 | 0.000 | 0.00%, 0.0% | 0.00%, 0.0% | 0.00 MB, 0.0 MB |

### Discarded work: share of the solve (median; max)

| class | A | B | C | D | X | losers above 2% |
|---|---:|---:|---:|---:|---:|---:|
| row LPs that proved the row redundant (result: one flag) | 0.00 (0.0) | 19.26 (34.6) | 21.15 (23.6) | 29.97 (37.2) | 11.43 (17.1) | 47 |
| row LPs that found the row binding | 0.00 (0.0) | 2.87 (16.0) | 14.90 (18.7) | 2.45 (7.8) | 14.42 (41.4) | 35 |
| attempts that ended refused (all stages) | 0.00 (0.0) | 0.00 (6.4) | 0.00 (0.0) | 0.02 (11.3) | 0.00 (0.0) | 5 |
|   of which tableau-law first attempt replaced by a rescue | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| built then refused afterwards (margin) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| multiplier/KKT work of zero rows (estimate) | 0.00 (0.1) | 0.00 (0.1) | 0.00 (0.1) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| row tests of exact twin rows | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| row tests of rows dropped by remove_duplicate_rows | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |
| facets whose candidates were all already seen | 0.00 (0.0) | 0.00 (0.3) | 0.00 (0.0) | 0.00 (1.3) | 0.00 (0.0) | 0 |
| facets with no candidate (needed to prove emptiness; upper bound of waste) | 12.24 (24.6) | 11.21 (24.4) | 6.36 (14.2) | 14.57 (24.1) | 5.26 (6.4) | 53 |
| owned tableaux dropped unread (estimate) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0.00 (0.0) | 0 |

### Refused attempts by stage: share of the solve (median over losers; max)

| stage | median | max |
|---|---:|---:|
| law_tableau | 0.00% | 0.6% |
| kkt_law | 0.00% | 0.3% |
| start_lp | 0.00% | 0.0% |
| facet_pair | 0.00% | 0.7% |
| cheb_warm | 0.00% | 4.1% |
| cheb_cold | 0.00% | 5.2% |
| primal_law | 0.00% | 0.0% |
| clip | 0.00% | 0.0% |
| box_chain | 0.00% | 0.0% |
| row_tests | 0.00% | 0.0% |
| tight_qp | 0.00% | 0.0% |

### Per problem

| problem | grp | regions | s (counted) | counted/plain | refused attempts | refused share | tableau-law refused / rescued | row-LP redundant / binding (count) | row-LP redundant share | fac all-known share | strict-repeat shares: row_lp, cheb_warm, cheb_cold, box_chain, clip, law_tab, member_daqp, member_lp, seen_key, qp |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| pop_009 | A | 63 | 0.00 | 0.55 | 0 / 62 | 0.0% | 0 | 0 / 0 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_012 | A | 1047 | 0.05 | 0.99 | 0 / 1046 | 0.0% | 0 | 0 / 0 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_014 | A | 19 | 0.00 | 0.32 | 0 / 18 | 0.0% | 0 | 0 / 0 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_059 | A | 52 | 0.00 | 0.89 | 0 / 51 | 0.0% | 0 | 0 / 0 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_075 | A | 119 | 0.00 | 0.90 | 0 / 118 | 0.0% | 0 | 0 / 0 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_083 | A | 13266 | 0.93 | 1.02 | 2 / 13267 | 0.0% | 0 | 0 / 0 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses3_N2 | B | 169 | 0.02 | 1.01 | 0 / 168 | 0.0% | 0 | 1523 / 178 | 21.7% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses3_N3 | B | 955 | 0.15 | 1.04 | 66 / 1020 | 2.1% | 0 | 16547 / 1019 | 31.2% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses4_N2 | B | 327 | 0.07 | 1.00 | 30 / 356 | 1.6% | 0 | 3049 / 818 | 21.0% | 0.1% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses4_N3 | B | 2954 | 1.24 | 1.04 | 1305 / 4258 | 6.4% | 0 | 64746 / 7142 | 30.7% | 0.3% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses5_N2 | B | 373 | 0.15 | 1.02 | 123 / 495 | 2.6% | 0 | 4525 / 5399 | 23.9% | 0.1% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_005 | B | 10289 | 1.91 | 1.09 | 0 / 10288 | 0.0% | 0 | 195145 / 10610 | 34.6% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_010 | B | 36 | 0.01 | 0.86 | 0 / 35 | 0.0% | 0 | 171 / 381 | 8.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_011 | B | 397 | 0.02 | 0.97 | 0 / 396 | 0.0% | 0 | 2407 / 1078 | 16.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_016 | B | 384 | 0.06 | 1.02 | 0 / 383 | 0.0% | 0 | 2452 / 1247 | 15.6% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_017 | B | 4142 | 0.44 | 1.09 | 14 / 4155 | 0.1% | 0 | 39621 / 3526 | 20.1% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_021 | B | 679 | 0.08 | 1.05 | 0 / 678 | 0.0% | 0 | 2752 / 1004 | 10.6% | 0.1% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_025 | B | 5441 | 0.64 | 1.08 | 4 / 5444 | 0.0% | 0 | 76714 / 7151 | 29.4% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_027 | B | 1472 | 0.26 | 1.04 | 0 / 1471 | 0.0% | 0 | 15360 / 5267 | 23.7% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_030 | B | 286 | 0.02 | 1.08 | 0 / 285 | 0.0% | 0 | 1922 / 588 | 20.5% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_037 | B | 18615 | 2.36 | 1.08 | 1 / 18615 | 0.0% | 0 | 144626 / 20188 | 18.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_049 | B | 9341 | 1.18 | 1.09 | 0 / 9340 | 0.0% | 0 | 132187 / 9471 | 27.7% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_053 | B | 2441 | 0.22 | 1.09 | 2 / 2442 | 0.0% | 0 | 15966 / 3256 | 15.2% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_065 | B | 1089 | 0.13 | 1.08 | 0 / 1088 | 0.0% | 0 | 9034 / 2728 | 20.1% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_069 | B | 26 | 0.00 | 0.87 | 0 / 25 | 0.0% | 0 | 122 / 37 | 11.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_076 | B | 15008 | 2.14 | 1.07 | 2 / 15009 | 0.0% | 0 | 147602 / 20258 | 20.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_080 | B | 273 | 0.02 | 1.07 | 0 / 272 | 0.0% | 0 | 1447 / 615 | 13.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_084 | B | 665 | 0.04 | 0.98 | 0 / 664 | 0.0% | 0 | 3230 / 2166 | 15.5% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_086 | B | 3625 | 0.66 | 1.06 | 0 / 3624 | 0.0% | 0 | 62100 / 7285 | 28.8% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_090 | B | 438 | 0.08 | 1.04 | 0 / 437 | 0.0% | 0 | 4740 / 863 | 21.7% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_098 | B | 269 | 0.04 | 1.02 | 0 / 268 | 0.0% | 0 | 2023 / 975 | 17.3% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t6_x5_m20_s0 | B | 1774 | 0.16 | 0.97 | 0 / 1773 | 0.0% | 0 | 12129 / 2517 | 18.1% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t6_x5_m20_s1 | B | 5063 | 0.52 | 1.09 | 6 / 5068 | 0.1% | 0 | 37493 / 4409 | 18.5% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t6_x6_m24_s0 | B | 17134 | 2.11 | 1.09 | 43 / 17176 | 0.1% | 0 | 165461 / 15361 | 19.3% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t8_x5_m20_s0 | B | 4111 | 0.47 | 1.07 | 0 / 4110 | 0.0% | 0 | 13735 / 7348 | 11.7% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t8_x5_m20_s1 | B | 8737 | 1.32 | 1.08 | 2 / 8738 | 0.0% | 0 | 42124 / 8635 | 12.4% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t8_x6_m18_s0 | B | 9378 | 1.19 | 1.08 | 0 / 9377 | 0.0% | 0 | 40190 / 18507 | 11.8% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_004 | C | 247 | 0.02 | 0.87 | 0 / 246 | 0.0% | 0 | 1353 / 2340 | 21.6% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_054 | C | 20 | 0.00 | 0.89 | 0 / 19 | 0.0% | 0 | 90 / 148 | 16.6% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_068 | C | 86 | 0.00 | 1.01 | 0 / 85 | 0.0% | 0 | 535 / 707 | 23.6% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_081 | C | 4 | 0.00 | 0.10 | 0 / 3 | 0.0% | 0 | 0 / 11 | 0.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_085 | C | 121 | 0.01 | 1.09 | 0 / 120 | 0.0% | 0 | 680 / 834 | 21.1% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses4_N4 | D | 16342 | 10.78 | 1.03 | 12603 / 28952 | 11.3% | 0 | 565991 / 32296 | 37.2% | 0.4% | 0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| masses5_N3 | D | 5273 | 5.27 | 1.03 | 6641 / 11913 | 8.0% | 0 | 149867 / 45887 | 32.6% | 1.3% | 0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_007 | D | 12235 | 3.01 | 1.06 | 18 / 12252 | 0.0% | 0 | 199258 / 19640 | 29.1% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_028 | D | 82118 | 23.10 | 1.08 | 283 / 82400 | 0.1% | 0 | 1533594 / 135881 | 32.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_032 | D | 178950 | 47.14 | 1.09 | 223 / 179172 | 0.0% | 0 | 3334971 / 251197 | 30.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_061 | D | 33587 | 5.83 | 1.07 | 14 / 33600 | 0.0% | 0 | 285062 / 47235 | 21.3% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_091 | D | 145023 | 27.82 | 1.09 | 65 / 145087 | 0.0% | 1 | 2541347 / 143188 | 31.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_097 | D | 20574 | 4.99 | 1.08 | 7 / 20580 | 0.0% | 0 | 427199 / 48460 | 33.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t10_x5_m20_s1 | D | 14849 | 3.27 | 1.06 | 15 / 14863 | 0.0% | 0 | 67315 / 41090 | 12.5% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t10_x6_m18_s0 | D | 15312 | 2.53 | 1.07 | 6 / 15317 | 0.0% | 0 | 62141 / 67630 | 13.3% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t10_x6_m24_s0 | D | 71221 | 17.84 | 1.06 | 16 / 71236 | 0.0% | 0 | 409190 / 187218 | 16.0% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t8_x6_m24_s0 | D | 32476 | 5.79 | 1.08 | 6 / 32481 | 0.0% | 0 | 241887 / 39866 | 17.7% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_046 | X | 24 | 0.00 | 0.44 | 0 / 23 | 0.0% | 0 | 56 / 128 | 11.4% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| pop_056 | X | 107 | 0.01 | 0.83 | 0 / 106 | 0.0% | 0 | 403 / 804 | 17.1% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
| rand_t12_x5_m15_s0 | X | 1012 | 0.16 | 1.06 | 0 / 1011 | 0.0% | 0 | 1717 / 23037 | 8.9% | 0.0% | 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 |
