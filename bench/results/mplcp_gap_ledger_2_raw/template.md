# Diagnosis 2 of the 6 to 10 parameter gap: where mplcp still loses to the best other solver, and why (main 6ca552e, branch `diag2-ledger`)

Measurement only, no solver change. Serial, one 1-CPU Negishi task per solve or per alternation (AMD EPYC 7763, shared nodes), release build with fat LTO. Base `a6a7e48` (source tree identical to 6ca552e, goal status 4).
This repeats `mplcp_gap_ledger.md` (tools `gap_pair`, `gap_ledger`, `lp_census --pair`), `mplcp_structure.md` (`structure_feat`, partial correlations, m sweep) and answers six extra questions (section 5).

## Instrumentation (not for merge)

* **Rank-1 phase timers.** Under the default `MPLCP_R1COST` mask (14) the flat member loop `rank1_members_flat` records no phase timers. I added gated laps to it on the branch (feature `radius_split`, off by default; `src/algorithms/mplcp.rs`): slots 1 to 5 of the existing rank-1 table (polytope setup, cuts, witness, two-row test plus DAQP, LP). I did not cherry-pick the per-facet timers of tag `mix-ceiling-0d6dff7` (that tag is not an ancestor of `a6a7e48`: 247 files differ). The laps cost one clock read per phase; the timer solves carry about 1% to 3% overhead, as in the first ledger.
* **Builder boundary switches** (question 3): `mplcp::set_builder_boundary(clip_max, chain_min)` in `mplcp_build.rs`, default (5, 6) = main; the clip key array is widened from 7 to 10 slots so that the clip can run at 6 to 8 parameters. Example `builder_ab`.
* **New examples:** `gap_pair_long` (pair timing above 5 s), `builder_ab`. Branch head `ae06408`. None of the code is for merge; only this file, the hand-off and `mplcp_gap_ledger_2_raw/` merge.
* **Winner work units** (question 2) come from the existing census counters (`CandGen`, `CombGen`, `CombRankFail`, `CombInfeasible`, `Dup`, `PdTests`, `PdLicq`, `PdEmpty`, LP and QP calls by purpose); no new winner instrumentation was needed.
* **Binaries** (md5 prefix): `gap_pair` d19e4db1 and `gap_pair_long` 52953b17 and `builder_ab` 109e5303 (plain release), `gap_ledger` 2fce82dd and `structure_feat` 5537bc1f (`radius_split`), `lp_census` 463dabe9 (`lp_census`), `alg_time` af771f2e (the goal status 4 binary). Built once by job 46045232 (`dl_build`, singleton, node-local `/tmp/$USER-dl-$SLURM_JOB_ID`, `timeout 20m`, sources extracted with `tar -m`); copies in `/scratch/negishi/hsuhsing/diag2/bin`. A first build job failed (a file missing from the commit), no run used it.

## Method

* **Problems (46).** Every 6, 7, 8 and 10 parameter problem with mplcp / best above 0.93 in either comparison of goal status 4 (40 problems), plus 6 winners as controls (pop_030, pop_005, pop_018, pop_076, rand_t8_x5_m15_s0, rand_t10_x5_m15_s0). The winner is the comparison 1 winner, except on `masses`, where it is the rule 2 winner (graph or combinatorial): `parametric_daqp` loses thin regions there.
* **Phase 0.** One task per (problem, alternation), 5 alternations: `gap_pair` solves mplcp, the winner and a second mplcp (A/A) in shuffled order (one discarded solve, then 1, 3, 7, 51 or 301 timed solves by size; the ratio is computed inside the task, the table gives the median of 5). Five problems above 5 s (pop_097, masses4_N4, masses5_N3, rand_t8_x6_m24_s0, rand_t10_x6_m24_s0): one task per (problem, alternation, pair), pair = (mplcp, winner) or (mplcp, mplcp) as A/A, 2 solves each in shuffled rounds. 255 tasks.
* **Phase 1.** One cold solve per (problem, solver) with the phase timers (`gap_ledger`) and one with the census (`lp_census --pair`): 184 tasks for the 46 problems, 78 for the series of question 2. Shares come from the timer solve and are scaled to the paired median time. A single cold solve of a problem under about 5 ms carries start-up noise (pop_054 and pop_073 "other" time); read their shares as indicative.
* **Gap split.** As in the first ledger (exact decomposition of T_m - T_w into extra regions, build events, build cost per event, non-build events, non-build unit cost); non-build events here are LPs outside the build plus QPs (the `PdTests` events of the first ledger are not added), so the "count" term of the non-build part is slightly different from the first ledger.
* **Phase 2 (structure).** `structure_feat` on the 63 problems with 6 to 12 parameters (goal status 4 list) and on 24 further problems of the sweeps, ratios from goal status 4 (comparison 2). m sweep: `alg_time` (mplcp and the A/A copy, 3 alternations) on the 15 sweep files of the first study, the other solvers' times taken from the first study (baseline unchanged), so the sweep ratio is a cross-run ratio (A/A of the sweep tasks 0.996 to 1.013). 120 `builder_ab` tasks (question 3).
* **Cost:** about 4.5 CPU-hours of 1-CPU tasks plus 0.9 CPU-hours of builds. Peak memory below the 1.9 GB requested on all tasks. No other solver was re-run except in the paired tasks.
* **Noise.** A/A median over the 46 problems 1.000, range 0.979 to 1.025. A ratio from 0.93 to 1.07 is within noise.

## Answer in eight lines

1. **The gap is much smaller than in diagnosis 1.** Of the 40 problems that were at or above 0.93 in goal status 4, 20 are above 1.0 in the paired re-time and 8 above 1.07 (pop_021 1.26, masses5_N3 1.19, pop_081 1.14 at 0.07 ms, pop_010 1.15 at 6 ms with a noisy range 0.89 to 1.42, masses4_N3 1.12, pop_086 1.12, masses4_N4 1.09, pop_073 1.08); the first ledger had 26 of 34 above 1.07. On the 30 problems common to both ledgers (26 with more than 100 regions) the paired ratio moved by 0.91 (geometric mean now over then, the 26 larger ones), mplcp's per-region search time by 0.80 and its build time by 0.92; the winners' per-region build time did not change (1.01).
2. **What is left sits in one place: the non-build unit cost.** Among the 20 problems above 1.0 the mean gap is +6.2% of mplcp's time: non-build unit cost +20.3, extra regions +0.4, and gains of build unit cost -7.9, non-build event count -4.5, build event count -2.1. mplcp's build per region is cheaper than the winner's on 41 of 46 problems (median 0.88 of the winner's); its search plus other time is dearer than the winner's non-build time on 39 of 46 (median 1.9 times; rank-1 enumeration, mostly facets that return no candidate).
3. **Driver 1 (Case-2 facets per region) is still the cause.** Partial correlation of Case-2 share with log(ratio), parameter count fixed, 6 to 12 parameters: 0.61 (first study 0.59), the strongest feature again (aset_over_nx 0.61, nx -0.61). The Case-2 share itself is unchanged (median 0.444 then and now), as it is a property of the problems; what shrank is the cost per Case-2 facet.
4. **Controlled m sweep (rand, t = 8, x = 5):** ratio 0.77, 0.84, 0.95, 1.02, 1.02 for m = 10, 15, 20, 25, 30 (median of 3 seeds; first study 0.93, 0.95, 1.11, 1.19, 1.16): the same slope, shifted down by about 0.1 to 0.17; the crossing of 1.0 moved from m of about 16 to about 23. Case-2 facets per region rise 4.7 to 10.8 while facets per region stay at 22.
5. **Parameter count is not the cause (question 1).** Within families the ratio falls as parameters rise (masses N2 1.04 at 6 to 0.56 at 16, rand m15 0.81 at 8 to 0.46 at 16). In a regression on family, parameters, Case-2 share and log regions the parameter term is 0.001 (p = 0.95). The 7 to 10 band is the problems that fall in it: pop with a Case-2 share of about 0.6 and masses with k of 4 or 5.
6. **The builder boundary is correctly placed and is not what makes 6 to 10 parameters hard (question 3).** Forcing the LP path at 4 and 5 parameters costs 0.89 to 1.44 times (median 1.10); forcing the clip at 6, 7 and 8 costs 1.6 to 2.8, 4.8 to 8.0 and 5.8 to 6.5 times. The jump from 0.26 (5 parameters) to 0.84 (6) is 3.3 times and the builder explains at most 1.4 of it.
7. **The 10 parameter bump is one problem (question 4).** Band geometric mean 1.093 against any solver, 0.955 against complete partitions (0.914 without masses5_N3); the paired ratio of rand_t10_x5_m20_s1 is 1.006 (goal status 4: 1.055), so the real loss is masses5_N3 (1.19 paired, 1.25 goal status 4). Its mechanism differs: the box chain is switched off, 39% of builds take the shared builder (42% of the solve), thin regions are 42% of the output, and 12% of the solve lies outside both the builds and `adjacent` (unexplained, see lever 3).
8. **Remaining levers, ceilings (share of the solve, mean over the 20 problems above 1.0):** rank-1 searches that return no candidate 11.3 (of which member machinery 4.3, prologue 3.3, a further 3.7 not attributed to a phase), box-chain engine fallbacks 3.4, masses-only unexplained loop time 9.5 to 12.2 on masses4_N4 and masses5_N3, refused builds 1.5, per-region overhead 1.2, tableau 0.5. The earlier measured ceilings for replacing the member tests (1.7%) and for proving empties differently (0.35 to 1.9%) cap what lever 1 can deliver.

## 1. Paired re-time (phase 0)

{{T1}}

## 2. Gap ledger (phase 1)

### 2.1 Gap split

The five parts add to the gap (exactly, checked on all rows). "Build: events per region" is mplcp's difference in build events (LPs plus box-chain objectives) times the winner's cost per event; "build: cost per event" is the difference in cost per event; "search+other: event count" is the difference in LPs and QPs outside the build; "search+other: non-LP and unit cost" is the rest (rank-1 enumeration, multiplier support, member lookups, tableau, queue). Rows whose ratio is inside 0.93 to 1.07 are noise-level and are not losses.

{{T2}}

Mean over the problems above 1.0 (20): gap 6.2%, extra regions 0.4, build events -2.1, build cost per event -7.9, non-build event count -4.5, non-build unit cost +20.3. Over the 8 above 1.07: gap 11.8%, extra regions 0.8, build events -2.0, build cost per event +0.2, non-build event count -4.6, non-build unit cost +17.2. Over all 46: gap -4.6%.

### 2.2 Time per output region (us), side by side

{{T3}}

### 2.3 Where mplcp's solve goes (percent of the timer solve)

{{T4}}

### 2.4 The rank-1 member loop by phase (new laps)

{{R1PH}}

### 2.5 Build path on masses and the 10 parameter problems

{{BPATH}}

Reading: on masses4_N3, masses4_N4 and masses5_N3 the box chain is switched off during the solve (the chain's failure guard trips), so 39% to 64% of the builds, and 42% to 56% of the solve, go through the shared builder; at the same time thin regions are 34% to 42% of the output. mplcp's build per region is then within 1% to 5% of the winner's (738 against 706 us on masses4_N4; 1028 against 1097 on masses5_N3).

## 3. Structure (phase 2)

### 3.1 Features of the 63 problems with 6 to 12 parameters, on 6ca552e

{{A3}}

### 3.2 m sweep

{{SWP}}

Case-2 facets, rank-1 members and LPs by m are in series D of section 5 (question 2). mplcp's cost per region rises 3.1 times from m = 10 to 30 (60 to 186 us) against 2.4 for the best other (86 to 209 us); build is a constant 83% to 86% of mplcp's solve, search rises from 6% to 13% (3.6 to 24 us per region, 6.7 times).

## 4. What changed since diagnosis 1

{{PERREG}}

{{LEV}}

| item | diagnosis 1 | now |
|---|---|---|
| paired ratio, geometric mean over the 30 common problems | reference | 0.91 of the old ratio (0.91 over the 26 with more than 100 regions) |
| problems above 1.07 (mplcp / winner) | 26 of 34 | 8 of 46 (of the 8, pop_081 and pop_010 are under 10 ms and noisy) |
| mplcp search time per region | reference | 0.80 |
| mplcp build time per region | reference | 0.92 (perf-box, rank1-cost, facet-pair) |
| winner build and non-build per region | reference | 1.01 and 1.12 (one cold solve each; non-build moves on small problems) |
| gap sits in | non-build unit cost +28 (pop), +24 (rand), +12 (masses) | non-build unit cost +20.3 on the 20 above 1.0 |
| Case-2 share of facets (median, 63 problems) | 0.444 | 0.444 |
| refused builds, masses (share of solve) | 13.0 mean of 6 rows; masses4_N3 12.9, masses4_N4 23.8, masses5_N3 29.7 | 4.7 mean of 8 rows; masses4_N3 7.1, masses4_N4 11.8, masses5_N3 8.6 (reject-early-2: a Singular refusal after a tightness-guard refusal is released unless the active rows certify dependence); box chain now switched off on masses4_N3, masses4_N4, masses5_N3 |
| rank-1 searches without candidate, losers | pop 12.5, rand 17.7, masses 8.4 | pop 11.3, rand 23.9 (one problem), masses 8.6 |
| per-region overhead, tableau resolve (pop, mean) | 1.8 and 1.8 | 1.7 and 0.6 |

**Drivers that grew or shrank.** Shrank: the build cost (perf-box, facet-pair, box cut), the search cost per Case-2 facet (rank1-cost), the refused-build share on masses (13.0 to 4.7 on average, 23.8 to 11.8 on masses4_N4), the tableau and per-region overhead. Unchanged: Case-2 share (a property of the problem), the ratio between the Case-2 facets per region and m (m sweep slope). Grew: nothing in share terms except two items that were small: the box-chain engine fallbacks (now 3.4% mean, first ledger 1.8 to 5.4) hold their share, and masses4_N4 and masses5_N3 now show 9.5% and 12.2% of the solve outside the builds and `adjacent` (first ledger 4.6 and 6.9 us per region of "other"; now 88 and 166).

## 5. The required questions

### Q1. Problem types or parameter count?

{{GBAND}}

{{GSERIES}}

{{GREG}}

**Answer.** Not parameter count. (a) Within a family the ratio falls as parameters grow: masses N2 1.04 (6), 1.03 (8), 0.89 (10), 0.76 (12), 0.69 (14), 0.56 (16) against complete partitions (any solver: 1.12, 1.27, 1.21, 1.09, 0.96, 0.77); rand x5 m15 0.81, 0.77, 0.63, 0.51, 0.46 at 8, 10, 12, 14, 16 (both comparisons equal); rand x5 m20 s0 0.88, 0.95, 0.70 at 8, 10, 12. (b) Along the constraint and horizon axes at fixed parameter count the ratio moves by as much as across the whole band and in both directions: masses4 N2 to N4 1.03, 1.14, 1.18 (worse), masses5 N2 to N3 0.89, 1.25 (worse), masses3 N2 to N7 1.04 to 0.39 (better); rand t8 m15, m20, m24 0.81, 0.88 (0.95 for seed 1), 0.98; the m sweep 0.77 to 1.02. (c) In the regression on family, params, m/nx and log regions (63 problems with 6 to 12 parameters) the parameter coefficient is -0.011 (p = 0.51, comparison 2) and +0.018 (p = 0.42, comparison 1), m/nx is +0.014 per unit (p = 0.003 and 0.022), the pop and rand terms are +0.157 and +0.195 against masses (p = 0.02, 0.04); with the active-set size over nx in place of m/nx the coefficient is 1.15 (p < 0.001), log regions -0.066 (p = 0.003) and params -0.008 (p = 0.59). With the Case-2 share in the model (pooled 6 to 12, R2 0.33) the parameter term is +0.001 (p = 0.95), Case-2 share +0.50 (p < 0.001), log regions -0.044 (p = 0.04); per family: pop Case-2 +0.47 (p < 0.001, R2 0.59), masses +2.56 (p < 0.001, R2 0.79), params +0.036 (p = 0.02) within masses only. So the 7 to 10 band is the problems that fall in it: pop with a Case-2 share of 0.5 to 0.7 (pop_021 0.59, pop_086, pop_090) and masses with k of 4 or 5 and thin regions. (d) The 4 to 16 parameter pooled fit is weaker (R2 0.08 to 0.11) because the 12 to 16 parameter problems are all masses and rand winners.

### Q2. Facet count against constraint combinations: is there a crossover?

Work units per region. mplcp: facets of the region (rows), Case-2 facets (from `structure_feat`), rank-1 members tested, builds, LPs outside the chain plus box-chain objectives. Winner: candidate active sets generated (`CandGen`, for `parametric_daqp` the `PdTests`), LICQ or rank rejections (`CombRankFail`, `PdLicq`), infeasible (`CombInfeasible`, `PdEmpty`), LPs. One cold solve per solver each; the counts are exact, not timed. For `graph`/`combinatorial_graph` the rank rejections are zero in the census (the graph family removes dependent sets before it counts them), so compare their LPs and candidates.

{{WU}}

**Answer.** There is no crossover in LP counts and none in facet counts; the crossing is in the non-LP work.
* *Within a family along the parameter count* mplcp's facets per region grow linearly (rand x5 m20: 14.9, 17.1, 21.7, 24.4, 29.5, 38.7 at 6, 7, 8, 9, 10, 12 parameters; masses N2 17 to 83 at 6 to 16; rand m15 22 to 45 at 8 to 16) because a region has about one facet per decision variable of the parameter space. Its Case-2 facets grow slowly (6.8 to 11.3; masses N2 10 to 21; rand m15 flat at 6.6 to 7.6), rank-1 members tested stay under one per region (0.1 to 0.9), builds are 1.0 per region (1.2 on masses), and LPs plus chain objectives per region rise from 21 to 25 (rand x5 m20), from 19 to 32 (rand m15), from 24 to 66 (masses N2). The winners' LPs per region rise 27 to 30, 20 to 36 and 26 to 48; their candidate sets per region fall 16 to 9 (cg) and 8.5 to 1.4 (graph). So mplcp's LP-equivalent count is below the winner's at every parameter count except masses N2 at 10 to 16 parameters (38.4 against 37.4, 45.5 against 41.1, 52.9 against 44.4, 66.0 against 48.0), where the ratio is nevertheless 0.89, 0.76, 0.69 and 0.56 (complete partitions): the count of LP-like events does not decide the time. Nothing in these counts changes sign between 6 and 10 parameters in the other two families.
* *Along m at fixed parameters (series D, t = 8, x = 5)* facets per region are constant (21.5 to 22.1) while Case-2 facets per region double (4.7, 6.8, 8.8, 10.0, 10.8) and rank-1 members per region go from 0 to 0.8; the winners' candidate sets rise 8.3 to 15.3 and their LPs 23 to 35 (cg) or 19 to 32 (pd tests with LICQ rejections 4.2 to 12.7); mplcp's LP-equivalents rise 18.0 to 31.0. Both sides grow at the same rate in LPs. mplcp's lead in time (cost per region 60 against 86 us at m = 10) shrinks because the part that grows only for mplcp is the search: 3.6 us per region at m = 10, 24 us at m = 30, which is what turns 0.77 into 1.02. The winner's advantage is therefore not fewer LPs or fewer candidates but fewer non-LP operations per candidate: on pop_021, pop_090 and pop_098 the winners spend 7 to 10 us per region outside their builds against mplcp's 25 to 38 for search and other, with equal build time per region (88.8 against 84.1 us on pop_021).
* *Where the time curves cross:* the median ratio over three seeds reaches 1.0 at m of about 23 and stays at 1.02 for m = 25 and 30 (the seeds scatter 0.89 to 1.17, and the largest instances of each m are the dearest: seed 2 at m = 30 has 59,157 regions and 1.17).

### Q3. The builder boundary at 6 to 7 parameters

**Correction of the premise.** The clip covers 2 to 5 parameters (`clip_flags`, arms 2 to 5) and the box-chain LP path starts at 6 (`nt >= 6 && chain_on()`); the shared LP builder is only the fallback when the chain is off. So the implementation boundary is between 5 and 6 parameters, not between 6 and 7. Switch: statics `CLIP_MAX` (default 5) and `CHAIN_MIN` (default 6), set by `builder_ab` through `set_builder_boundary`; the same binary runs the default (D, twice, one as A/A) and the variant (V) in shuffled order in each task, 5 alternations, region counts equal in all 24 problem-variants.

{{BLD}}

**Answer.** The boundary is where it should be and costs nothing: at 4 and 5 parameters the clip beats the box-chain LP path by 0.9 to 1.44 times (median over the 7 problems 1.11; pop_075 0.89 with a 0.71 to 1.55 range is noise at 4 ms); at 6 the clip costs 1.6 to 2.8 times (2.05 and 2.97 with the vertex budget removed, so the budget is not what makes it slow); at 7 and 8 it costs 4.8 to 8.0 and 5.8 to 6.5 times (the clip gives up at its budget or vertex guard and the box chain runs afterwards). The jump in the ratio from 5 to 6 parameters (0.26 to 0.84) is 3.3 times, the builder boundary accounts for at most 1.4 of it, and the band at 7 to 10 is not caused by it. The LP path forced at 4 to 5 parameters uses a chain tuned for 6 and more, so it is a fair upper bound of the cost of lacking the clip there, not of a re-tuned LP path.

### Q4. The 10 parameter band

Band geometric means, both comparisons, are in the first table of question 1: 10 parameters 1.093 (any solver) and 0.955 (complete partitions), 7 problems: masses5_N2, masses5_N3 and five rand_t10 problems.

| set (10 parameters) | n | any solver | complete partitions |
|---|---:|---:|---:|
| band | 7 | 1.093 | 0.955 |
| masses | 2 | 1.691 | 1.055 |
| rand | 5 | 0.918 | 0.918 |
| band without masses5_N3 | 6 | not defined by rule (parametric_daqp on masses) | 0.914 |

| problem | goal status 4 (1) | goal status 4 (2) | paired now | winner |
|---|---:|---:|---:|---|
| masses5_N2 | 1.209 | 0.894 | 0.864 | combinatorial |
| masses5_N3 | 2.364 | 1.246 | 1.191 | combinatorial |
| rand_t10_x5_m20_s0 | 0.954 | 0.954 | 0.806 | parametric_daqp |
| rand_t10_x5_m20_s1 | 1.055 | 1.055 | 1.006 | combinatorial_graph |
| rand_t10_x6_m18_s0 | 0.886 | 0.886 | not re-timed | parametric_daqp |
| rand_t10_x6_m24_s0 | 0.948 | 0.948 | 0.902 | parametric_daqp |
| rand_t10_x5_m15_s0 | 0.771 | 0.771 | 0.718 | parametric_daqp |

**Answer.** The user is right that the 10 parameter bump has a different cause. Against any solver it is `parametric_daqp` on masses (1.09 against 1.69 on two problems), a reference that loses 23% to 31% of the thin regions (task #70). Against complete partitions the band is 0.955 and, without masses5_N3, 0.914. What is real is masses5_N3 (1.19 paired, 1.25 in goal status 4) and nothing else: rand_t10_x5_m20_s1 is 1.006 paired (1.055 in goal status 4 was inside the cross-run noise). The cause of masses5_N3 is the masses mechanism of the first structure study, not driver 1: 42% of its output regions are thin (radius below 1e-6), the box chain is switched off (`box_chain` off flag true), 39% of builds and 42% of the solve use the shared builder, extra regions are 3.3% of the solve (extra-region part of the gap), and 12.2% of the solve lies outside the builds and the neighbour search (166 us per region of "other", against 6.9 us in the first ledger). The rank-1 phase of masses5_N3 is only 6.3% of its solve, so the rank-1 lever of the other problems does not apply there. Of the rand_t10 problems only rand_t10_x5_m20_s1 shows the rank-1 signature (23.9% of its solve in rank-1 searches without candidate) and it is 1.006 paired; the others are 0.72 to 0.90.

### Q5. Size: fixed per-solve cost against per-region cost

{{GSIZE}}

Paired re-time, pop problems with 6 to 8 parameters (28 problems): regression of log(ratio) on log10(regions): slope -0.044 per decade (p = 0.045, R2 0.15); on the 22 problems with 7 or 8 parameters the slope is -0.018 (p = 0.47). By size, the median paired ratio is 1.08 for the 5 problems with at most 50 regions (pop_081 1.14, pop_054 1.05, pop_073 1.08, pop_010 1.15, pop_069 1.01), 0.93 for 50 to 300 regions (7 problems), 1.02 for 300 to 3000 (6) and 0.95 above 3000 (10). A fixed-plus-per-region fit of the time gap gives an intercept of 18 ms with p = 0.65 for the 28 problems and -3 ms for the 22 (not different from zero).

**Answer.** The size effect is small and the fixed cost is not the explanation. The absolute gaps of the small losers are 0.01 ms (pop_081, 4 regions), 0.06 (pop_054), 0.14 (pop_073), 0.03 (pop_069) and 0.57 (pop_010, whose paired range is 0.89 to 1.42); mplcp's total time for 4 regions is 70 us, so its start-up (root region, setup, first tableau) is of the order of 10 us above the winner's, not of 100 us. The loss of the mid-size pop problems (pop_021, pop_086, pop_090, pop_098, pop_016, pop_065) is per region: 25 to 38 us of search and other per region against 6 to 12 us for the winners' non-build part, at equal build cost (section 2.2). The goal status 4 ratios of the large winners (pop_091 0.79, pop_047 0.74, pop_032 0.85) are winners because their per-region cost is lower than the best other's (204 against 256 us on pop_091, 238 against 323 on pop_047). In the pooled goal status 4 data the per-region cost of the pop problems at 7 to 8 parameters ranges 62 to 270 us, so region count alone does not predict the time per region.

### Q6. Why combinatorial_graph wins on the small and mid-size pop problems

Per region (section 2.2): on pop_021, pop_090, pop_098, pop_016 and pop_069 the winner is `combinatorial_graph`; its build is 6% to 36% dearer (88.8, 156.9, 139.5, 145.0, 120.7 us against mplcp's 84.1, 146.2, 123.3, 116.9, 88.7) but its non-build part is 7.8, 7.4, 9.8, 5.8 and 7.1 us against mplcp's search plus other of 38.3, 25.4, 35.2, 33.9 and 40.2 (pop_069 with a 21.6 us start-up share from one cold solve). So the combinatorial graph walk is cheaper per region where its candidate generation is cheap: the number of candidate active sets it tests per region is 7.3, 17.4, 16.7, 10.6 and 13.5 (section 5, question 2), while mplcp has 11.6 to 20 Case-2 facets per region (pop_021 11.6, pop_090 20.0, pop_098 15.7, pop_016 18.1, pop_069 18.9) each of which runs the rank-1 prologue and mostly finds every member already known. The build per event is about equal (mplcp 4.10, combinatorial_graph 4.31 us on pop_021). The callgrind of `combinatorial_graph` on pop_021 by diag2-flame gives the instruction-level split of the winner's non-build 7.8 us; from the ledger side the answer is: mplcp pays 25 to 38 us per region for deciding that facets have no new neighbour, `combinatorial_graph` pays 6 to 10 for generating its candidates.

## 6. Remaining levers, ranked, each with its measured ceiling

Ceiling = share of mplcp's solve if the item cost nothing, mean over the 20 problems above 1.0 (8 above 1.07 in brackets); not additive. The gap to close is 6.2% (11.8%).

| rank | lever | ceiling, % of solve | measured how | remark |
|---:|---|---:|---|---|
| 1 | Rank-1 searches that return no candidate (pm empty 2.0, all members known 2.6 entry, members tested and all empty 2.7 in laps; 11.3 as `adjacent` time) | 11.3 (11.3) | `sc_ns` classes 11 to 13 | an oracle would skip all of it; real replacements are capped: certified global tests 1.7 (`mplcp_mix_ceiling.md`), proving empties differently 0.35 to 1.9 (`mplcp_infeas_proof.md`) |
| 1a | of which member machinery: polytope setup 0.9, cuts 0.1, witness 0.05, two-row + DAQP 1.0, LP 2.3 (4.3 in all) | 4.3 (4.5) | new flat-loop laps | LP part is the empties the LP proves (LP emptied 14,175 members on masses5_N3, 4,402 on rand_t10_x5_m20_s0) |
| 1b | of which entry prologue (vanishing rows, multipliers, member lookups) | 3.3 (3.1) | new lap slot 0 | all-known facets pay it with no member to test: 2.6 |
| 2 | Box-chain engine fallbacks | 3.4 (2.4) | `BOX_FB` phase | 0.2 to 7% by problem |
| 3 | Time outside builds and `adjacent` on masses4_N4 and masses5_N3 | 9.5 and 12.2 (not counted in the mean) | solve minus builds minus search | unexplained: not tableau (0.1%) and not overhead (0.3% to 0.4%); refused builds (11.8% and 8.6%) are already inside the build share; the facet loop wall time is 19.9% and 24.0% against `adjacent` 10.8% and 12.4%; next step is a timer around the code of the facet loop outside `adjacent` on masses |
| 4 | Refused builds | 1.5 (3.4); masses 5.7 | `b_ns` outcomes | masses only; reject-early-2 took the share from 13.0 to 4.7 |
| 5 | Per-region overhead outside the loop | 1.2 (1.1) | `ov_ns` | no lever |
| 6 | Tableau resolve | 0.5 (0.6) | `tab_ns` | no lever |
| 7 | Extra regions (genuine on pop and rand) | 0.4 (0.8) | gap split | not a loss |

Build-side levers are exhausted for this purpose: mplcp's build per region is 0.84 of the winners' (geometric mean over the 46 problems, 41 below 1), and the box chain plus the row tests are about 50% to 70% of the solve outside the three masses problems with the chain off.

## 7. Limits

* One cold solve per (problem, solver) for shares and counters; single solves of problems under 5 ms are noisy (pop_054, pop_073, pop_069, pop_081 "other" times). The gap split uses the shares scaled to the paired time, so a cold-solve shift moves the winner's build share (pop_086: winner non-build 13 us in the first ledger, 36 now).
* The m sweep ratio uses the first study's times for the other solvers (same files, unchanged code): a cross-run ratio.
* The `builder_ab` variants test the boundary with the same search code; they do not retune the chain for 4 and 5 parameters.
* The regressions use goal status 4 ratios (cross-run, noise about 3%) and the first study's structural features (m, nx, aset_over_nx), which are properties of the problem; the Case-2 share and the other solver-dependent features come from the new `structure_feat` runs.
* The structure table of 24 further problems and the 63-problem feature table are in `mplcp_gap_ledger_2_raw/`.

## Reproduction

Sources and scripts: Negishi `/scratch/negishi/hsuhsing/diag2` (`pair_short.sbatch`, `pair_long.sbatch`, `led.sbatch`, `led2.sbatch`, `feat.sbatch`, `sweep.sbatch`, `builder.sbatch`, lists `short.txt`, `long.txt`, `prob.txt`, `jobs2.txt`, `builder_man.txt`, raw JSON in `out/`). Analysis scripts and the derived tables: `bench/results/mplcp_gap_ledger_2_raw/` (`analyze_ledger.py`, `analyze_gs.py`, `analyze2.py`, `analyze3.py`, `analyze4.py`, `compose.py`, `features_now.tsv`, `ledger_rows.csv`, `sweep_summary.csv`).
