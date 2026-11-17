# Where serial mplp_lex loses at 20 and 30 parameters (callgrind profile), and two fixes that did not pay

Measurement, plus two experiments that were not kept. Base a6a7e48 (main). Negishi (AMD EPYC 7763), one 1-CPU task per run.
The experiment code is on branch `lex-highdim-exp` (4 commits, switch `RPOPT_LEXBALL`, default off); main is unchanged.

## Answer

1. **The whole gap is the facet Chebyshev LP of the walk (`ball_retry`), on the two masses problems only.** Counted in instructions (Ir), `mplp_lex` runs 1.40x
   (masses10inf_N1) and 1.18x (masses15inf_N1) the instructions of `combinatorial`, matching the measured time ratios (1.41, 1.19). Without the facet balls it would
   run 0.83 to 0.87x.
2. **randlp_t30 (1.01x) is a tie, not a loss.** Both solvers build the same 589 regions with the same work (15.42 G Ir in `gen_cr_from_law_lambda_first` for each); `mplp_lex`
   executes 0.946x the instructions of `combinatorial` (15.95 G against 16.87 G) and has no facet LPs (the direct crossing handles every facet). The measured 1.009 is inside the A/A band (0.97 to 1.03).
3. **randlp_t20 (0.84x, a win) is the same picture:** 0.79 G against 1.88 G Ir, no facet LPs; `combinatorial` spends the difference on 580 more active-set checks.
4. **The lex pivots are not the cost:** `Lex::solve` (all pivots of all crossings) is 1.1% of Ir on masses10inf_N1 (7,566 calls), 0.2% on masses15inf_N1. 94 to 98% of Ir is inside
   the LP engine (`lp_core::solve_in`) in every run, for both solvers.
5. **No fix of over 5% was found.** Two attempts on the facet ball changed nothing or made it slower (below), so no change is proposed.

## Profile (Ir, one solve each, `flame_solve`, profiling build, md5 938efc3f...)

| problem | solver | regions | total Ir | region builds (`gen_cr_from_law_lambda_first`, calls) | facet balls (`ball_retry`, calls) | `Lex::solve` |
|:--|:--|--:|--:|--:|--:|--:|
| masses10inf_N1 (20 par) | mplp_lex | 68 | 7.998 G | 4.55 G (56.9%, 333) | 3.26 G (40.7%, 1,528) | 0.09 G (1.1%) |
| | combinatorial | 68 | 5.719 G | 5.50 G (96.2%, 580 checks) | none | none |
| masses15inf_N1 (30 par) | mplp_lex | 81 | 70.45 G | 48.93 G (69.5%, 622) | 21.13 G (30.0%, 1,906) | 0.16 G |
| | combinatorial | 81 | 59.52 G | 58.97 G (99.1%, 880 checks) | none | none |
| randlp_t30_x4_m30 (30 par) | mplp_lex | 589 | 15.95 G | 15.54 G (97.4%, 589) | none | 5,227 calls, negligible |
| | combinatorial | 589 | 16.87 G | 15.55 G (92.2%, 589) | none | none |
| randlp_t20_x4_m30 (20 par) | mplp_lex | 80 | 0.791 G | 0.750 G (94.8%, 80) | none | negligible |
| | combinatorial | 80 | 1.882 G | 0.773 G (41.1%, 80) | none | none |

Inside a region build, in both solvers, the cost is the same two things: the redundancy row LPs (`lp_flags`, 43% of mplp_lex on masses10inf) and the box-bound LPs
(`boxlp::engine_bound`, 39%; they overlap, the second is called by the first). On masses10inf_N1 mplp_lex does 333 builds (68 regions, 265 refused) against
combinatorial's 580 checks, so its build total is 0.83x of combinatorial's; the facet balls (+3.26 G) then turn that into 1.40x. Per call a facet ball costs 2.1 M Ir
(masses10inf) and 11.1 M Ir (masses15inf), about 20 to 26 simplex iterations on a 21 or 31 column LP with about 115 rows.

Counters (`LEXF`, `WALK_UND`, region_hash on main): of the facet balls, **1,028 of about 1,460 (70%) on masses10inf_N1 and 1,209 of about 1,825 (66%) on masses15inf_N1 end with
radius <= 1e-9** (`WALK_UND[8]`), i.e. the row of the region is a facet only in the weak sense: the LP proves that its relative interior is empty and the walk skips it. A further
221 and 118 crossings fail in the lex solve (`WALK_UND[7]`; 217 and 115 of them Infeasible = facet on the boundary of the feasible set). So at most about 200 of the 1,500 facet LPs
per run yield a neighbour; the rest buy a refusal.

## Experiments (not kept)

Both were gated on identical sorted active sets and the hit-and-run coverage was not reached because neither paid.

1. **Warm start of the facet ball** (`RPOPT_LEXBALL=1`): when the foot of the region centre on the facet plane is refused, `lp_point_from` starts the simplex at that foot with
   radius 0 (exact change of variables; a warm LP without a verified answer is repeated cold). Sets identical on 57 of 57 (masses8one_N1 not compared). It did not pay:
   masses10inf 8.07 G Ir against 7.998 G, masses15inf 74.26 G against 70.45 G (+5.4%); solve time (gate build, one solve) 0.871 s against 0.876 s and 10.09 s against 8.53 s. A first
   version that repeated the cold LP on every radius <= 1e-9 was 18% slower still (88 to 94% of warm LPs fell back). Proving radius 0 takes a full simplex run from any start.
2. **Skip of slab facets** (`RPOPT_LEXBALL=2`): skip the ball LP when another row of the region is the exact mirror of the facet row (width-0 slab, radius 0 for certain). It fired
   0 times on masses10inf_N1, masses15inf_N1 and masses5one_N1; Ir unchanged (7.999 G, 70.456 G). So the zero-radius facets are not parallel pairs.

## What could still help (not tried, needs a design)

The 70% refusals are the target: about 28% of masses10inf Ir and 20% of masses15inf. A cheap certificate of "no relative interior" is needed (for instance from the active
set and multipliers of the region build, which already know which rows are weakly redundant), or the region builder could mark such rows so that `cr.e` keeps only rows
with a (d-1)-dimensional facet. Either touches the shared builder (`mpqp_utils.rs`, currently under another task), not `mplp_lex.rs`.

## Method and files

* Builds: job `lh_build` (node-local /tmp, singleton), binaries in `/scratch/negishi/hsuhsing/lexhd/<tag>/`; callgrind 3.22 (`valgrind --tool=callgrind`, `callgrind_annotate`
  self, inclusive and caller-tree reports) on `flame_solve mplp_lex|combinatorial <problem>`, 8 tasks (array 46043243); hash and counters from `region_hash` (gate profile),
  58 tasks per tag. Raw outputs: `~/rpopt/lexhd2/cg/`, `~/rpopt/lexhd2/hash_<tag>/`, scripts `~/rpopt/lexhd2/lh_*.sbatch`.
* Region sets: main `hash_main` against `hash_new3` (warm start) and `hash_new4` (slab skip): identical region counts, hashes (rows included) and set hashes on every problem that
  ran; `masses8one_N1` (nx 18, walk path) has a main result (8 CPUs, 16 GB, 19.5 min) but was not compared (the coordinator capped it at 3.9 GB, it was cancelled).
* No paired timing was run: no change reached that gate.
