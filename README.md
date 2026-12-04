<div align="center">

# RPOPT

**Fast, exact multiparametric programming in Rust**

A rewrite of [PPOPT](https://github.com/TAMUparametric/PPOPT) for explicit model predictive control:
mpLP, mpQP, mpMILP and mpMIQP solvers, plus fast exact point location.

![license](https://img.shields.io/badge/license-MIT-blue)
![rust](https://img.shields.io/badge/rust-2024%20edition-orange)
![python](https://img.shields.io/badge/python-PPOPT--compatible%20bindings-3776AB)
![tests](https://img.shields.io/badge/tests-133%20Rust%20%2B%2072%20Python-brightgreen)

</div>

## Speedup over PPOPT

**Against each of PPOPT's four solvers** (same algorithm, one thread, runs where PPOPT finished with a gap-free
answer; median, then range):

| PPOPT solver | mpQP | mpLP |
|---|---:|---:|
| `combinatorial` | **1,003x** (705x to 1,656x) | **922x** (780x to 1,475x) |
| `graph` | **1,090x** (600x to 2,608x) | **1,195x** (1 run) |
| `geometric` | **997x** (554x to 2,252x) | **231x** (185x to 968x) |
| `combinatorial_graph` | **1,034x** (408x to 2,751x) | **234x** (213x to 261x) |

**Other comparisons:**

| comparison | cases | median | range |
|---|---:|---:|---:|
| mpQP, PPOPT's fastest solver against RPOPT's fastest | 9 problems | **1,739x** | 753x to 4,062x |
| mpQP, parallel against parallel | 7 runs | **2,063x** | 1,387x to 5,889x |
| mpLP, RPOPT's fastest against PPOPT's fastest gap-free solver | 6 problems | **1,422x** | 836x to 18,028x |
| mpLP, no gap-free PPOPT answer within 120 s | 7 problems | **> 134,000x** | > 6,400x to > 305,000x |
| point location, per query (PPOPT numba, RPOPT hash table) | 9 problems | **676x** | 593x to 3,603x |

<sub>Same Apple M4 Max; PPOPT `main` with Gurobi 12. "> " is a lower bound (PPOPT hit its time limit). Details and
caveats: [Performance](#performance).</sub>

## Highlights

- **Exact and verified.** Each benchmark run checks that all algorithms agree. It also samples 2000 parameters
  against direct QP solves, looking for gaps, overlaps and wrong control laws.
- **All of PPOPT's algorithms, plus twelve from the literature:**
  - Arnström-Axehill with DAQP, as published;
  - Ahmadi-Moshkenani;
  - mp-LCP pivoting, and mp-LCP enumeration;
  - lexicographic mpLP;
  - active-set dynamic programming;
  - randomized MPR;
  - approximate mpQP;
  - mpMILP comparison (Dua-Pistikopoulos), and mpMILP branch and bound;
  - exact mpMIQP comparison (Oberdieck-Pistikopoulos);
  - combinatorial with constraint-pair pruning (Kenefake-Pistikopoulos).
- **Robust on degenerate problems.** RPOPT closes holes that facet stepping (as implemented in PPOPT) leaves at
  degenerate points. On degenerate mpLPs, every RPOPT exact solver returns a gap-free partition; PPOPT's geometric
  and graph solvers leave 10% to 77% of the feasible parameter set uncovered on most of them.
- **Duplicate rows merged.** Rows of `[A | F | b]` that are equal after scaling are merged during preprocessing (an
  equality replaces an inequality it duplicates). The enumerating methods no longer report a region once per copy
  on POP problems that repeat their variable bounds (pop_010, 052, 071, 081, 093).
- **Weakly active constraints.** For mpQPs, a region labelled `A \ {i}` is dropped when the region labelled `A` has
  the same law and `lambda_i = 0` on it, so one region is reported once (pop_031: 4 regions, as POP v1.5).
- **Exact mixed-integer comparison.** mp-MIQP solutions with quadric region boundaries (Oberdieck and
  Pistikopoulos 2015), in addition to PPOPT's overlapping enumeration.
- **Fast online evaluation.** Point location takes 9 to 32 ns per query with a hash table built to a storage
  budget. Ten other exact locators are included. The table, trees, walking and sequential methods return the same
  region as `Solution::get_region` on every tested query, including points on region boundaries.
- **Drop-in Python.** PPOPT-compatible bindings: `rpopt.install_as_ppopt()` runs existing PPOPT scripts unchanged.
- **Deployable.** Solutions and point location indexes save to a bit-exact binary format and load in about 1 ms.

**Contents:** [Install](#install) · [Quick start](#quick-start) · [Algorithms](#algorithms) ·
[Point location](#point-location) · [Saving and loading](#saving-and-loading) · [Performance](#performance) ·
[Correctness](#correctness) · [How it is fast](#how-it-is-fast) · [Differences from PPOPT](#differences-from-ppopt) ·
[Project layout](#project-layout) · [References](#references) · [License](#license)

## Install

Rust 1.85 or newer (edition 2024):

```toml
[dependencies]
rpopt = { git = "https://github.com/markmarkchen/RPOPT" }
```

The release profile uses fat LTO and one codegen unit. `.cargo/config.toml` sets `target-cpu=native` for local
builds; remove it to build portable binaries. The `mimalloc` feature (on by default) uses mimalloc as the global
allocator in the binaries and examples.

Python bindings (PyO3, maturin, abi3, Python 3.9 or newer):

```bash
cd python
python3 -m venv .venv && source .venv/bin/activate
pip install maturin numpy pytest
maturin develop --release
```

## Quick start

Rust:

```rust
use rpopt::{solve_mpqp, Format, MpProgram, MpqpAlgorithm, Solution};
use rpopt::point_location::{HashTable, PartitionGeometry, PointLocator};
use std::sync::Arc;

// min 1/2 x'Qx + (c + H theta)'x  s.t.  A x <= b + F theta,  A_t theta <= b_t   (PPOPT's convention)
let prog = Arc::new(MpProgram::from_json_file("bench/problems/di_doc_N3.json".as_ref())?);
let sol = solve_mpqp(&prog, MpqpAlgorithm::Geometric);
println!("{} critical regions", sol.critical_regions.len());

// online evaluation: build an exact point locator within a 4 MB budget
let geom = PartitionGeometry::new(&sol);
let table = HashTable::with_storage_limit(&geom, 4 << 20);
let theta = [1.5, -0.5];
let x = table.locate(&theta).map(|i| sol.critical_regions[i].evaluate(&theta));

// save the explicit solution and the index, load them in the controller
sol.save("controller.rpopt", Format::Binary)?;
table.save("controller.index")?;
let sol2 = Solution::load("controller.rpopt")?;
```

Python, with PPOPT's API:

```python
import rpopt
rpopt.install_as_ppopt()          # optional: makes `import ppopt...` resolve to RPOPT

from rpopt.mpqp_program import MPQP_Program
from rpopt.mp_solvers.solve_mpqp import solve_mpqp, mpqp_algorithm
from rpopt.point_location import HashTable

prog = MPQP_Program(A, b, c, H, Q, A_t, b_t, F)
sol = solve_mpqp(prog, mpqp_algorithm.geometric)    # the GIL is released while solving
ht = HashTable.with_storage_limit(sol, 4 << 20)
idx = ht.locate_many(thetas)                        # parallel, GIL-free
sol.save("controller.rpopt")
```

`cargo run --release --example explicit_mpc` solves the double integrator example of PPOPT's documentation and
writes an SVG plot of the partition.

## Algorithms

Each method below is either a `MpqpAlgorithm` variant, run with `solve_mpqp(&prog, alg)`, or a dedicated
function. Every exact method returns the same set of critical regions as PPOPT on non-degenerate problems.

### Exact mpQP / mpLP

| name | method | origin | notes |
|---|---|---|---|
| `combinatorial`, `combinatorial_parallel` | Gupta, Bhartiya, Nataraj 2011 | PPOPT | exhaustive over active sets; exponential in the horizon |
| `combinatorial_kp`, `combinatorial_kp_parallel` | Kenefake, Pistikopoulos 2023 | paper | `combinatorial` plus pruning by constraints and constraint pairs that can never be active together (pair LPs with complementarity branching in place of the paper's MILP); same regions; switches on above 2M candidates per level: 1.5x faster on sys3x2_N5, 1.2x slower on di_N10 |
| `graph`, `graph_exp`, `graph_parallel` | Oberdieck et al. 2017, connected graph | PPOPT | `graph_exp` has no pruning list; on mpLPs, one-pivot swaps plus a facet-completion pass make the partition gap-free |
| `geometric`, `geometric_parallel` | facet stepping (Spjøtvold et al. 2006) | PPOPT | handles every program class; fixed for degenerate problems (see below); skips facets whose neighbour is already known |
| `combinatorial_graph`, `combinatorial_graph_parallel` | Arnström, Axehill 2024, as simplified in PPOPT | PPOPT | breadth-first visit order |
| `parametric_daqp` | Arnström, Axehill 2024, as published | paper | least-distance transformation and DAQP subproblems; 1.5x to 2.9x faster than the authors' `pdaqp` |
| `ahmadi` | Ahmadi-Moshkenani, Johansen, Olaru 2018 | paper | handles LICQ and strict-complementarity violations (PPOPT ships an empty stub) |
| `mplcp`, `mplcp_parallel` | Jones, Morari 2006, mp-LCP pivoting | paper | **at or below 0.7 of the best complete-partition solver on 61 of 111 problems (the standing bar: above 0.7 is a loser; goal status 8: 57; 4 of the 61 at 0.686 to 0.694 and 4 more at 0.708 to 0.720, so 57 at or below 0.68 and 65 at or below 0.73; 62 if the reference must return mplcp's region count)**, at or below 1 on 108 (108), geometric mean 0.579 (0.585) and median 0.672 (0.698) (goal status 9, main 3e1ca860, after sat-fast, the smaller per-row LPs and the sat-fast guard fix: the 80 problems re-timed at goal status 8 re-timed again with the goal-status-8 `mplcp` in the same task, 31 carried; new against old median 0.990, lower on 56 of 80, sign test p = 4.5e-4; 4 crossings below 0.7 and none above: masses4_N4 0.742 to 0.669, the one clear gain, and pop_091, pop_005 and pop_054 within noise; 50 still above 0.7, with pop_021 1.048, pop_014 1.019 and pop_059 1.005 above 1; `bench/results/mplcp_goal_status_9.md`). Earlier standing: goal status 8, 57 of 111 at or below 0.7 (goal status 7: 47; 59 strict), at or below 1 on 108 (105), geometric mean 0.585 (0.617) and median 0.698, both biased high by the 31 carried rows (about 0.57 if they fell alike) (goal status 8, main 099a51eb, after clip-fast, column-major box-chain R and the neighbour-search speedups: the 64 problems above 0.7 at goal status 7, the 11 in 0.65 to 0.7 and 5 controls re-timed in paired 1-CPU tasks, 31 carried; seven of the ten crossings have goal-status-4 baselines, only masses3_N4, pop_073 and rand_t10_x5_m20_s0 are attributable to this round, all narrow, so the gain from 47 is mostly a stale-baseline effect; of the 54 measured at goal status 7, 51 lower and 3 higher, no significance claimed (different nodes, a real p-value needs old and new binaries in one task); 54 still above 0.7, median cut needed 13.7%; pop_014 1.02, pop_021 1.02, pop_010 1.00 still above 1, pop_059 0.996 and pop_009 0.968 now below; `bench/results/mplcp_goal_status_8.md`); goal status 7, at or below the best complete-partition solver on 105 of 111 problems at 2 to 16 parameters (goal status 6: 105; pop_081 crosses below 1 and pop_086 above, within noise) and at or below the best of any kind on 99, geometric mean 0.617 and 0.635 (goal status 7, main 59fdbce8, after chain thin, chain skip and alloc-cut: the 46 problems of goal status 6 and 17 more that the changes touched re-timed in paired tasks, 63 of 111, the other 48 keep their goal-status-4 ratios; A/A median 0.999, range 0.983 to 1.028; above 1: pop_014 1.15, pop_021 1.13, pop_059 1.10 (above 1.07), pop_009 1.07, pop_010 1.04, pop_086 1.01 (within noise); pop_081 1.21 to 0.82, pop_073 0.92 to 0.72, pop_054 0.93 to 0.74, the masses problems 0.90 to 0.94 of their goal-status-6 ratio; rand_t8_x5_m20_s1, rand_t8_x6_m18_s0, rand_t10_x5_m20_s0 and s1 are 4.7% to 6.4% higher, most likely a node effect (all 16 tasks ran on a009 at load 86 to 96, and the competitors rose 1.02 to 1.06 there too; each change was paired neutral on them in its own notes; a regression is not excluded until the paired check, still below 1); full CI 243 passed, 0 failed, 8 ignored; `bench/results/mplcp_goal_status_7.md`; goal status 6, main b5aec56a, 105 of 111 and 97, geometric mean 0.638 and 0.658, implied rows removed by default for all solvers with dual certificates: the same 46 problems re-timed in paired tasks, solve only and end to end, plus pop_045; the other 65 keep their goal-status-4 ratios; A/A median 1.000, range 0.981 to 1.019; a re-timed ratio moves by a median 0.01 and up to 0.07 to 0.10 between runs; still clearly above 1.07 (solve only): pop_014 1.22, pop_081 1.21 (rounding; 1.03 end to end), pop_059 1.15 (1.38 before the presolve removed 2 of its rows, 53 to 52 regions), pop_009 1.12, pop_021 1.11; masses4_N3 0.96 and masses5_N3 0.99 are now below 1 (within noise, likely the box-chain guard), pop_010 1.02 is within noise; `bench/results/mplcp_goal_status_6.md`; goal status 5, main 13aff10: 103 of 111 and 97, geometric mean 0.643 and 0.662, the census pointing at the neighbour search on the small POP problems (unconfirmed) and at construction on the masses problems, `bench/results/mplcp_goal_status_5.md`); goal status 4: at or below the best other serial mpQP solver on 83 of 111 problems, geometric mean 0.695 (Negishi, main 6ca552e against the stored times of the other solvers; 87 of 111 and 0.674 against the best solver that returns complete partitions, which leaves `parametric_daqp` out on the `masses` problems; by parameter count 0.26 to 0.86 at 2 to 6, 1.00 at 7, 1.03 at 8, 1.09 at 10, 0.59 to 0.78 at 12 to 16, and the fastest on all six problems at 20 and 30 parameters (0.30 to 0.71); against complete partitions only masses4_N3, masses4_N4 and masses5_N3 stay above 1.07, `bench/results/mplcp_goal_status_4.md`; earlier measurements 61 of 111 on 05e7aee, `bench/results/mplcp_goal_status_3.md`, 42 on 59b2afb, `bench/results/mplcp_goal_status_2.md`, and 38 on f234e64, `bench/results/mplcp_goal_status.md`); lexicographic perturbation: no gaps or overlaps at degenerate vertices (the Case-2 sign test is scale-free since the pop_001 twin-row fix, so no end filter is needed: 0 lexico-infeasible regions on 135 problems; serial 1.04x faster, 1.45x to 1.58x on the two largest degenerate cases, `bench/results/mplcp_case2_tolerance.md`); mpLPs are routed to `mplp_lex`; the neighbour search on the facet a region was entered through by a single pivot is skipped (it can only return the parent; about 2% faster serial, same regions; measured on Negishi, median ratio 1.02 to 1.03 against an A/A noise band of 0.99 to 1.01 on the larger problems, see `bench/results/negishi_entry_skip_ab.md`; no resolvable gain at 16 threads); a facet certificate (a facet whose Case-2 neighbour search would only return a known region is skipped when a known region has the opposite row on the same hyperplane and contains the facet, checked on the facet's clip vertices, 3 to 5 parameters only; 11% to 41% of the Case-2 facets skipped, 1.05x to 1.15x faster serial on `masses2_N4` to `N8` and `pop_006`, `bench/results/mplcp_facet_certificate.md`) is **off by default** since a re-timing on the current code (Negishi, 15 problems of 3 to 5 parameters, 5 to 11 paired alternations: with it off the solve takes a median 0.986 of the time against an A/A of 1.00 (masses4_N3 A/A 1.019, so its figure resolves about 3%)1, `pop_019` 0.788, `pop_001` 0.939, `masses2_N4` 0.970, only `pop_006` slower at 1.037; region sets identical on 157 of 157 problems either way, `bench/results/mplcp_retry_census.md`) (`mplcp::set_certificate(1)` or `RPOPT_CERT=1` in the examples turns it on at 3 to 5 parameters; modes 3 and 4 extend it to 2 to 6 parameters and stay experimental because the check costs more than it saves at 6): after the stray-region fix (below) it returns the same regions as without it on 48 of 48 problems (41 problems of 3 to 5 parameters and the seven 12 to 16 parameter problems, where it does nothing) and on 27 more at 2 to 6 parameters; the loss it showed on `masses3_N4` came with the stray overlapping regions of `pop_005`, `pop_007` and `pop_011`, which could pass as the known neighbour, `bench/results/mplcp_stray_regions.md`; the Case-2 facet walk (`pivot_facet`) runs on an explicit stack with an exact cycle check and a pivot budget of 2n per facet in place of the old `depth > 6` and `8n + 50` caps (a facet whose walk is stopped also gets the QP just across it; the cycle check never fired), skips the Chebyshev LP of a leaf branch whose active set is already known (0% to 52% of the leaf branches) and starts each Case-2 neighbour from the centre of its own sub-facet (the old hint lay outside it for 52% to 84%); serial effect against the previous build: 1.5x to 2.3x on `pop_005` and `rand_t12_x5_m20_s0`, 0.8x to 0.9x on `masses3_N4`, `masses4_N3` and `masses7_N2`, 0.98x to 0.99x at 2 to 5 parameters, regions identical except `masses4_N3` (one fewer) and `masses8_N2` (one more), no gaps, `bench/results/mplcp_case2_phase3.md`; a non-leaf Case-2 branch is accepted as nonempty without its Chebyshev LP when a known point clears every row of its piece by 1e-8 (the parent's centre or witness, or the region centre on the facet; 10% to 30% of the branch checks), and that point is then the hint of a leaf below it (same regions as before, hashes identical on 49 problems; 1.00x at 2 to 3 parameters, 1.02x at 4 to 7, 1.04x to 1.06x at 8 to 16, `rand_t12_x5_m20_s0` 5.8 s to 5.5 s, `bench/results/mplcp_case2_witness.md`); Case 2 with one vanishing slack row and a zero pivot (97% to 100% of the Case-2 calls on all but the `masses` problems at 6 or more parameters, where it is 93% to 97%) is enumerated directly instead of walked: the neighbours are A + {c} - {j} for the active rows j whose multiplier in the dependency a_c = sum mu_j a_j is positive, known sets are dropped, and a sub-facet test (witness, else one Chebyshev LP) decides the rest (hypotheses checked as in the Lean lemma `DependentFacet`, ties and other cases fall back to the walk; `mplcp::set_rank1(false)` restores the walk); serial 1.02x to 1.77x faster per problem, geometric mean 1.28x, than the previous build at 2 to 16 parameters (`rand_t12_x5_m20_s0` 5.6 s to 3.7 s, `rand_t8_x5_m20_s0` 1.0 s to 0.63 s, `pop_005` 5.2 s to 4.3 s), regions identical on 141 of 147 problems (six differ: four in rounded rows only, `masses5_N3` one region fewer, `rand_t8_x6_m24_s0` one more; no gap or overlap on 151 of 159 sampled problems), `bench/results/mplcp_rank1.md`; a facet whose walk is stopped is also probed at the centre of every sub-facet it did not finish, with the lexicographic Lemke basis at each probe point as the candidate; each region's law is read from the pivot tableau instead of a fresh KKT solve (same regions; coefficients agree with the KKT solve to about 6e-9 relative, so not bit-identical; `mplcp::set_tableau_law(false)` restores the KKT solve); child tableaux are pivoted lazily when popped (a shared parent, no time change, 4% to 29% less peak memory on 3 to 8 parameter problems) and rebuilt from scratch every 32 levels instead of 8 (the pivot drift does not grow with depth; 1% to 6% faster serial on sys3x2_N3 to N7 and masses2_N8, same active sets and order, facet rows within 2e-12 except 1.6e-8 on pop_005; measured on Negishi against an A/A band of 0.98 to 1.00, see `bench/results/mplcp_tableau_handling.md`); the tableaux the serial search keeps alive (shared parents of queued children and tableaux owned by queued Case-2 children) are capped at 512 MiB (`mplcp::set_tab_budget`; beyond it children rebuild their tableau from the active set; peak resident size pop_033 9.1 GB to 3.5 GB at +4.8% time, pop_002 3.14 GB to 1.38 GB at +0.0%, the stored regions are 3.3 KB each; pop_036 (6.66 M regions) now solves in 56 min and pop_095 (5.01 M regions) in 40 min at 18.3 GB, `graph` ran out of memory on pop_036 (26.6 GB) and out of time on pop_095 (10,500 s), and the old build ran out of memory on both at 32.7 GB; nothing changes below the budget; a tableau rebuilt from the active set has rounding noise where a pivoted one has exact zeros, which on twin constraints flipped ties (pop_001 with a 1 MB budget gave 4,710 overlapping regions instead of 3,529), so a rebuilt tableau gets a numerical safeguard for exact-zero structure that zeroes noise entries on twin rows where two pivot orders disagree (the same noise exists after the REFACTOR rebuild every 32 levels, untouched since pop_001 passes there); a region whose tableau cannot be factored takes a probe-across fallback and is counted by `mplcp::resolve_fallbacks()` (0 in the test suite) instead of being skipped silently, `bench/results/mplcp_memory_and_daqp.md`), and the DAQP kernel of `parametric_daqp` answers the sub-facet emptiness tests of the Case-2 neighbour search when it returns a checked infeasibility certificate (clamped multipliers, facet coordinates bounded by the Euclidean radius of the parameter box, no certificate accepted when the box is unbounded; the LP decides everything else; regions identical on 58 of 58 problems; serial -10% on `pop_005` and -6% on `masses3_N4`, 1.00 elsewhere, `bench/results/mplcp_memory_and_daqp.md`); the Case-2 walk computes the scaled rows of P once per iteration for its lexicographic and cut tests and clones the sub-facet polytope only for branches that survive them (same decisions; regions and hashes identical on 158 of 158 problems, tests 144/0/3; serial 1.23x on `masses3_N4`, 1.27x on `pop_005`, 1.12x on `masses3_N3`, 1.08x on `masses4_N3`, 1.00 elsewhere, geometric mean 1.012 over 51 problems at 2 to 16 parameters against an A/A of 1.000, `bench/results/mplcp_case2_cost.md`); the rank-1 enumeration decides each multiplier of the dependency in its own scale (nu = |mu_j| sqrt(M_jj / M_cc): zero up to 1e-9, nonzero above 1e-6, the walk for the band between) instead of refusing every multiplier below 1e-7 of the largest and testing the symmetry of the tableau in absolute terms, which had sent 88% to 99.8% of the walk time of the five slowest problems to the walk (walks on masses4_N3 3,517 to 635; serial 1.30x on the 12 `masses` problems, 2.1x on `masses6_N2` and `masses8_N2`, 1.40x on `pop_005`, 1.18x over the 21 problems of 6 to 16 parameters, 1.002 at 2 to 5, A/A 1.00; tests 144/0/3; region sets identical on 147 of 158 problems, rows only differ at 1e-9 on nine, `masses5_N3` loses two genuine regions, [2,15,49] (Chebyshev radius 2.2e-6) and [37,46,53] (3.9e-8), which the QP at their centres confirms and no other region covers (**known defect, fixed**: the region builder started its Chebyshev LP at the hint, a point on the new region's boundary, which stopped at radius 0 or failed on thin regions (the set then stayed claimed in `Seen`, so no other facet tried again); a cold Chebyshev LP now decides when the warm one gives radius <= 1e-8 or fails. On the 158 problems the fix finds 87 regions that main lacked on 12 problems (77 genuine by the QP at the centre, masses3_N5 +8, masses3_N6 +9, masses3_N7 +17, masses4_N3 +6, masses4_N4 +30, masses5_N3 +7, pop_091 +4, and one to two on five more), loses none, and its region sets equal a walk-only oracle with the same builder on 157 of 158 problems (masses3_N7 has one genuine region more); 10 of the 87 are edge slivers of radius 1e-8 to 4e-8 (6 with no QP solution at the centre, 4 overlapping a neighbour: masses5_N3 [9,36,39], masses4_N4 [6,21,28] and [7,12,37,39], rand_t10_x6_m24_s0 [4,5,7,10,11,15]), of the kind main already outputs; timing 0.993 over 51 problems, `bench/results/mplcp_thin_regions.md`), `lexcheck` clean; `bench/results/mplcp_mu_guard.md`); the gap-band multipliers of the rank-1 enumeration (nu between 1e-9 and 1e-6, rounding of exact zeros) are recomputed from the original data (equilibrated Gram solve plus two refinement steps, 1 us) and decided as zero or nonzero instead of sending the facet to the walk (on by default, `MPLCP_REFINE=0` in the examples turns it off; region sets identical on 157 of 158 problems, masses3_N7 gains one boundary sliver [5,7,8,9,10,64,97] of the kind main already has; serial 1.33x on `masses4_N3`, 1.29x on `rand_t12_x5_m20_s0`, 1.06x on `pop_005`, 1.04 geometric mean over 17 problems, A/A 1.00, `bench/results/mplcp_mu_refine.md`); a pivot whose scale-free measure lies in the undecided band (1e-9 to 1e-6) is decided by the squared distance rho of the constraint from the span of the active rows, formed from the original rows (structural zeros at 1e-21 and below, small real pivots at 1e-18 to 1e-12, nothing between), on both the toggle and the rank-1 path; the walk's share of the solve falls from 59% and 61% to 14% and 28% on `masses5_N4` and `masses4_N5`, which solve 2.2x and 2.0x faster (`bench/results/mplcp_pivot_gap.md`); duplicated constraints (inequality rows of [A | F | b] that are a positive multiple of an earlier row; 52 of the 150 benchmark problems, all `pop_*`) are removed inside `mplcp::solve` and the regions are reported in the original numbering, lowest-index row of each group in `active_set`, `lambda_set`, `regular_set` (`mplcp::set_dedupe`, `MPLCP_NO_DEDUPE=1`; `MpProgram` and the other solvers untouched; `A_t` duplicates kept): identical sorted sets on 144 of 145 compared problems (the exception, `pop_076`, gains a 1.5e-6 region that fills a hole), 0.93 to 0.95 of the time on twin problems above 10 ms and 16x to 50x on the three dependent-start problems, and the twin-row snap no longer fires, `bench/results/mplcp_memory_and_daqp.md`; the region build no longer repeats the KKT rows and the Chebyshev LP when it falls back to the LP path, and uses vertex clipping only up to 5 parameters (6 parameters: 1.6x to 21x faster, 7 to 10 parameters: 1.01x to 1.04x, 3 to 5 parameters: 1.01x to 1.06x, see `bench/results/mplcp_build_speed.md`); from 6 parameters on, the 2n bounding-box LPs of the redundancy screen are chained through one vertex (the first starts at a vertex of the parent's box on the shared facet, the others are a verified rank-one primal simplex from the previous optimum, any failure goes back to the engine; serial 1.08x on `rand_t8_x5_m20_s0`, 1.18x on `rand_t10_x5_m20_s0`, 1.11x on `rand_t12_x5_m20_s0`, 1.8x on `rand_t14_x5_m15_s0`, 2.0x on `rand_t16_x5_m15_s0`, 1.00x to 1.08x on the masses and POP problems (a guard could switch the chain off where more than 20% of the objectives fall back to the engine, `masses5_N3`; inactive since guard-default, default infinity); same active sets, region counts and coverage on 64 of 64 problems at 6 or more parameters, facet rows up to 0.06% more; `mplcp::set_box_chain(false)` restores the shared builder; `bench/results/mplcp_box_chain.md`); each optimum of the chain is certified from the data with a gap g (the multiplier and residual terms against the propagated parameter box, accepted when g is at most 1e-6 relative) and the box it returns is widened by g, so the row screening is sound for any conditioning of the basis (a failed check rebuilds the state from the basis rows once before the objective goes to the engine); the counters that steer a solve (the fallback guard of the chain and the count of live parent tableaux) belong to that solve, which removes a race that made the live-parent count wrap when solves overlapped (an overflow panic with overflow checks on, found by a concurrency test that fails on the previous code); serial timing against the previous build within 2%: masses4_N3 1.02 (the widened box keeps more rows, and the guard now also counts chains that could not start at a vertex), masses5_N3 0.99, rand_t12_x5_m20_s0 0.98, 2 to 5 parameters unchanged (the chain is not used), sorted active sets identical on 20 of 20 problems, `bench/results/mplcp_box_chain_certify.md`); the chain has an optional box cut (`boxlp::set_box_cut(3)`; **on by default from `BOX_CUT_MIN_NT` = 10 parameters, off below**; `set_box_cut(0)` or `RPOPT_BOXCUT=0` in the examples turns it off) that solves only the 2n objectives a plan expects to reject rows with (the plan reads the parent's box points; a bound left out is the outer bound, so the screening stays sound): sorted active sets identical to c71865f on 163 of 163 problems under the default (157 problems and the 20 and 30 parameter set); at 10 to 30 parameters serial 0.76 to 0.99 of the uncut time on 10 problems (median 0.91, A/A 1.00: `masses15_N2` 0.76, `masses10_N2` 0.83, `rand_t16_x5_m15_s0` 0.89, `rand_t12_x5_m20_s0` 0.90, `rand_t30_x5_m15_s0` 0.90, `rand_t20_x5_m15_s0` 0.91, `rand_t20_x5_m20_s0` and `rand_t30_x5_m20_s0` 0.99, `masses5_N3` 0.99), and as a switch at 6 to 8 parameters 0.97 to 1.01 on the six losers with `pop_005` 1.03 slower (so it is off there); on `masses15_N2` the uncut chain drops 4 rows that bound the region (up to 30 beyond the row) and the cut run does not, `bench/results/mplcp_box_cut.md`; the vertex clip of the region build (2 to 5 parameters) has a work budget of 2^18 units (about 0.4 ms) after which the region takes the LP path (before, a clip that passed 600 vertices spent 12 to 170 ms before giving up: 98% of the solve on pop_001, 88% on pop_048): pop_001 63x, pop_019 6.6x, pop_048 8.8x, pop_096 3.4x faster, other problems unchanged, identical regions and rows on 60 problems (`mplcp::set_clip_budget(u64::MAX)` switches it off; `bench/results/mplcp_clip_budget.md`); the test of whether a neighbour is already known no longer builds its active set: sets are keyed by the XOR of one random 128-bit word per constraint index, so a Case-1 neighbour or a rank-1 member A + {c} - {j} is looked up with the key of A XOR one or two words in a flat open-addressing table (32-byte entries, a stored set verified on every hit, 0 mismatches on 4.2 M hits), a known Case-1 neighbour is not built, and the per-call vectors of `adjacent` and `rank1_case2` come from a thread-local pool (same decisions: region hashes identical on 51 of 51 problems against 59b2afb, and sorted active sets with rows rounded to 1e-6 identical on 54 of 54 problems against the box-chain tree df4176c; serial, first measured on 59b2afb: 0.905 to 0.995 of the previous time on all 33 problems of 20 ms or more, geometric mean 0.947 against an A/A of 1.000, `rand_t8_x5_m20_s0` 0.92, `pop_017` 0.92, `rand_t10_x5_m20_s0` 0.93, `rand_t12_x5_m20_s0` 0.94, `pop_002` 0.96; rechecked on df4176c with 3 paired alternations and an A/A of 1.00: `rand_t8_x5_m20_s0` 0.93, `pop_017` 0.92, `rand_t10_x5_m20_s0` 0.91, `rand_t12_x5_m20_s0` 0.93; a local cache of parent and sibling keys was measured and rejected: at most 7% of the hits fall in the last 8 created regions, `bench/results/mplcp_seen_table.md`); a facet is settled by row index when the builder recorded its hyperplane as shared with no other row and the neighbour A xor {i} (the facet's constraint toggled) is a built region in the Seen table: no tableau, classification or `adjacent` call, and a popped region with every facet settled never resolves its tableau (`mplcp::set_index_first`; region sets identical on 63 of 63 problems against main 1feb98b, 0 unknown candidates in 8.0 M audited skips; 0.99 to 1.00 of the previous time at 6 to 16 parameters, 0.935 on `pop_002` where 42% of the regions skip their tableau, `bench/results/mplcp_seen_table.md`); the Case-2 walk and its probe judge their entries by a scale-free measure as well as the old absolute tolerance (a row the old test misses is added when its measure in the units of the row and column is above 1e-6 and it clears a relative floor of 1e-10 of its row; the vanishing-row test is relative to the row's own size; the lexicographic and pivot floors are relative; budget and cycle stops put the centres of the lost sub-facets into the probe, with three step sizes; an undecided sub-facet LP no longer counts as empty): sorted region sets identical to the previous build on 155 of 157 problems (masses4_N5 loses one stray with no QP solution), serial cost 1.00 to 1.01 on pop_005, masses4_N3 and masses5_N3 and 1.034 on masses3_N6, where the branch adds the most rows; **not scale invariant**: the old absolute branch still pivots on rounding, and masses3_N6 loses the genuine region [1,4,8,33,50] when one row is scaled by 1e-6 (the previous build finds it), `bench/results/mplcp_walk_scale.md`; the region builder retries a refused candidate with the law formed from its active set, treats an undecided build as unknown instead of rejected, and refuses regions whose centre lies outside the feasible set (v3: +0.8% to +11% serial time for 64 more QP-confirmed regions and 341 of the 355 genuine regions that an earlier build lost, see "mplcp builder v3" under Correctness, `bench/results/mplcp_builder_v3.md`); the dependency residual of the original rows decides every pivot measure up to 1e-3 in the rank-1 gate and, on the branch with a pivot at most 1e-10, in the neighbour search (tableau noise of a structural zero reaches 1e-4 on masses4_N5: 723 facets and 13.3 s of walk went to the walk with rho at most 1e-19): region sets identical to main `2b2412f` on 156 of 157 problems, masses4_N5 gains one stray, serial 0.889 on masses4_N5, 0.918 on masses3_N6, 0.99 on masses5_N4, 0.98 on masses3_N7, and 0.999 to 1.008 (within noise) on masses4_N3, masses4_N4, masses5_N3, pop_005 and pop_091 (serial only; parallel not run), "mplcp reason-3 walks" under Correctness, `bench/results/mplcp_r3.md`; the bounding-box bound of an objective solved by the LP engine (the chain's fallback and the shared builder's `region_bbox_pts`, which every solver uses through the redundancy screen) is certified from the engine's multipliers instead of being the engine's point (`boxlp::set_engine_cert`, on): the engine verifies feasibility and not optimality (621 of 29,498 rebuilt-tableau acceptances on `masses15_N2` had a negative multiplier, down to -7e6), and with the engine's point as the bound an exact LP per row finds 10 genuine rows dropped by the chain and 41 by the shared builder on `masses15_N2` and 2 to 24 on four mpLPs, 0 with the certificate; mplcp and mplp_lex sorted active sets identical to the previous build on 163 of 163 and 58 of 58 problems, rows +1 to +109 where rows had been dropped, serial cost 0.98 to 1.02 on mplcp and mplp_lex, +2% to +3% on `graph`; the matching exit check in the LP engine (`solver::lp::set_dual_check_mode`) is **off**: it changes region sets (`mplp_lex` on `masses7one_N1` loses a region), `bench/results/mplcp_box_118.md`, `docs/review/changes/box-118.md`; the chain's low-level overhead is cut without changing arithmetic (rank-one updates by slices and `zip`, flat box points and reused scratch and LU buffers in `boxlp`): `region_hash` equal at 1e-9 on 161 of 161 problems (same operations in the same order by construction), 9.2% (`pop_021`) and 17.8% (`rand_t8_x5_m20_s1`) fewer instructions, serial time 0.89 to 0.92 on the 8 to 12 parameter random problems, 0.95 to 0.97 on `pop_017`, `pop_021`, `masses4_N3` against an A/A of 1.00; a DAQP `ldl_add` rewrite cost 0.7% more instructions and was dropped, `bench/results/mplcp_perf_box.md`, `docs/review/changes/perf-box.md`; the rank-1 member loop runs on flat buffers (one facet matrix, pair cuts shared by sign, member sets built when emitted, pooled vectors) with a certified two-row test before DAQP (`MPLCP_R1COST`, default on; 0 restores the previous loop; serial 0.983 median, 0.980 geometric mean over 26 losers and 6 non-losers against an A/A of 1.000, 0.945 to 0.96 on the rand and pop problems with 100k or more tested members; sorted active sets and rows at 1e-6 identical on 163 of 163 problems and 50 of 50 walk-scale variants); the early skip of facets whose neighbours are all known does not pay (+1%) and is off; the remaining cost of empty members is the LP proof of infeasible polytopes DAQP does not certify (`bench/results/mplcp_rank1_cost.md`, `docs/review/changes/rank1-cost.md`; the Farkas ray that declares an LP infeasible must now clear the primal tolerance band (`b.y + sum |s_k| R_k + 1e-9 sum |y| (1 + |b|) < 0` on the clamped multipliers; inside the band the LP is Undecided and a row test keeps the row, for every solver), the optimal exit of the revised LP path refuses a negative basic multiplier (0.36% to 0.42% of its exits; 17 regions gained on four mpLPs, all QP-confirmed), the root parameter box is certified against the plain bounds of A_t, and `mplp_lex` can retry a facet ball whose LP was undecided (off by default, `mplp_lex::set_ball_retry`, `RPOPT_LEXRETRY`; the retry costs 1.10 (reversed rows) to 1.20 (rows relaxed too) on `masses15inf_N1` and changes no region there): exact LP-per-row audit 0 genuine drops in 23 of 23 runs (4 on `masses5_N3` before), mplcp sets identical on 158 of 163 problems (five edge slivers move), `mplp_lex` identical on 54 of 58, serial cost 1.006 to 1.053 (mplcp), 1.008 to 1.025 (graph), 1.007 to 1.009 (mplp_lex), `masses15inf_N1` 1.00 with the retry off; task #112 (4.5% uncovered) is **not** explained by undecided LPs: 137 of 4000 points uncovered before and after (`bench/results/lp_cert2.md`, `docs/review/changes/lp-cert2.md`); **facet-pair certificate (on by default at fraction 0.85 since fp-frac, 0.1 before; `mplcp::set_facet_pair(0)`, `FACET_PAIR=0` in the examples restore the previous build):** a candidate whose rows hold the parent facet and its opposite is flat; the pair bounds the Chebyshev radius above by (f_i + f_j + box support of -(e_i+e_j)) / 2, and a bound at most 1e-9 skips both Chebyshev LPs (active-set law: Empty; tableau law: retried with the active-set law), region sets identical on 161 of 161 problems and 49 of 50 row- and theta-scaled variants on the merged tree at ed5a1e9 (one region, [18,37,51] of `masses5_N3` `theta:1e3`, is lost: bound 0, LP radius 3e-8 with row violation 1e-6), fires on no built region of the 161 (0 in 66,375 firings), serial 0.74 on `masses5_N4`, 0.87 on `masses4_N5`, 0.83 on `masses5_N3`, 0.91 on `masses4_N4`, 1.00 elsewhere (A/A 1.00) (identity at 0.1 is empirical, not a consequence of the margin); the cold-LP skip (b) is not done (no class of warm verdict agrees 100%, switch removed); `bench/results/mplcp_facet_pair.md`, `docs/review/changes/facet-pair.md`; every tableau read goes through one `Basis` interface (QR stage 1, no behaviour change: region hashes bit-identical on 157 problems and 50 walk-scale variants, serial median 1.001, `bench/results/mplcp_qr_stage1.md`, `docs/review/changes/qr-stage1.md`); a refused Farkas ray is refined (two minimum-norm steps) and re-tested by the same bound, and the Chebyshev LP claims emptiness up to a 1e-12 band (row tests keep 1e-9), which removes the walk cycles audit-lp caused: masses4_N5 0.646, masses5_N4 0.662, masses4_N4 0.883, masses5_N3 0.874 of the previous main, region sets identical on 153 of 157 (four non-QP slivers), `bench/results/lemke_regress.md`, `docs/review/changes/lemke-regress.md`; QR stage 2a: Case-1 and rank-1 pivot decisions from a QR factorization of the active rows behind `set_qr_decisions` / `MPLCP_QR=1`, off by default (switch off bit-identical on 157 problems; switch on: sets identical on 156 of 157, one stray on masses4_N5, 0 data-route fallbacks against main's 224 to 6,443 per problem, serial median 1.016; not yet a default: the law repair and two pop_047 scale variants are open for step 2), `bench/results/mplcp_qr_stage2a.md`, `docs/review/reviews/qr-stage2a.md`; the box chain's pivot loop is branch-free in its ratio test, R update and leaving-multiplier choice (same operations in the same order, bit-identical on every replayed call and on 161 problems and 50 walk variants): whole solve 0.927 to 0.933 on pop_021, rand_t8 and rand_t10, `bench/results/mplcp_box_loops.md`, `docs/review/changes/box-loops.md`; search cuts (always on; the switch `MPLCP_SEARCH_CUT` and the old paths were removed in `docs/review/changes/search-cut-cleanup.md`, the test compares a stored reference): per-region caches for the gradient norms of the law rows, the key and bit set of the active set, the pivot measure and the slack columns, so work that decides nothing is not formed again for every facet; region sets identical on 163 of 163 problems and 50 of 50 walk-scale variants, 1.0% to 4.2% fewer instructions, serial median 0.987 against an A/A of 1.002; a pre-filter for the rank-1 calls that end before the member loop was measured and not built, ceiling 1.7% to 4.0% before lookups, at most about 1% to 3% net (`bench/results/mplcp_r1_prefilter.md`); (`bench/results/mplcp_search_cut.md`, `docs/review/changes/search-cut.md`, `docs/review/reviews/search-cut.md`) |
| `mplcp_enum` | Herceg, Jones, Kvasnica, Morari 2015 | paper | basis enumeration for general M (mpQP and mpLP); exponential |
| `mplp_lex` | Jones, Kerrigan, Maciejowski 2007 | paper | lexicographic mpLP: unique, gap- and overlap-free partition for degenerate mpLPs; the fastest valid exact mpLP solver on every benchmark mpLP up to 16 parameters (`bench/problems_lp` and `bench/problems_lp_highdim`, 54 problems, 51 with another valid finisher; `mplp_lex` is the only finisher on the other 3) and 3x to 30x faster than `graph` at 5 to 12 parameters; for an mpLP with H = 0 and at most about 20,000 basis subsets (2 of the 46 benchmark mpLPs: 48 and 52 regions at 10 and 12 parameters) it enumerates the dual lexicographically feasible bases instead of walking, with the same regions and rows (0.58x and 0.65x of the walk's time, now faster than `combinatorial` there; `bench/results/mplp_lex_enumeration.md`); at 5 or more parameters the walk crosses a facet by one dual lexicographic pivot instead of a facet LP when a running success rate says it pays (same regions, 5 to 14% faster on random mpLPs, never slower beyond noise on the 46 benchmark mpLPs; `bench/results/mplp_lex_enumeration.md`, Round 7); a facet where no inequality row can leave the basis (every T_jp <= 0) has nothing feasible beyond it and is skipped without an LP (exact, as the LP path's infeasible verdict; 0.50x to 0.96x of the previous time on random mpLPs at 8 to 16 parameters, 0.96x to 1.01x elsewhere, same regions, except `masses8inf_N1` at 1.10x, which now builds the region it lost (see the Chebyshev LP bug below); `bench/results/mplp_lex_14_16_params.md`); the facet interior point comes from the region center's foot on the facet plane, with the facet LP as fallback (4 to 18% faster, same regions) |
| `algorithms::dp::solve_mpc_dp` | Mitze, Mönnigmann 2020, 2022; Mitze, Kvasnica, Mönnigmann 2023 | paper | active-set dynamic programming over the MPC horizon; takes the MPC model (`mpc::MpcProblem`) |

Box-chain skip in `mplcp` (6 or more parameters): a region build with fewer than 3.667 x nt live rows skips the bounding-box chain and tests every live row exactly (`MPLCP_CHAIN_SKIP_T`, 0 = off). Same regions on the 163 gate programs and 50 walk variants; solve time 0.70x on pop_081, 0.77x pop_073, 0.79x pop_054, 0.84x pop_046, 0.87x rand_t16, 0.89 to 0.96x on rand_t12_x5_m15, t14, t20, t30; rand_t12_x5_m20 neutral; up to 1.03x on pop_030, rand_t10_x5_m15 and rand_t10_x6_m18. A/A median 1.000. pop_081 moves from 1.21 to about 0.85 against the fastest complete solver (goal status 6: above 1 on 5 of 111 instead of 6). `bench/results/mplcp_chain_skip.md`.

Allocation cut in the `mplcp` region builder (`mplcp_build.rs`: scratch buffers for the vertex clip and the row order, borrowed box bounds, pre-sized result vectors). Bit-identical on the 163 gate programs and 50 walk variants; solve time 0.933x pop_014, 0.943x pop_059, 0.943x pop_009 (A/A 1.002), unchanged on pop_021, pop_010 and four controls (glibc allocator, as in `alg_time` and `hw_profile`; under mimalloc the gain is unmeasured and probably smaller). Allocation in mplcp-only code was 8.5 to 10.5% of the solve on the three small problems and 2.5% on pop_021 and pop_010. `bench/results/mplcp_alloc_cut.md`.

Clip fast in the mplcp vertex clip (`mplcp_build.rs`, `clip_n` / `clip_body`): the duplicate scan visits only the vertices on the new plane (`MPLCP_CLIP_FAST` bit 0, default on; value 3 runs both scans and asserts bitwise equality), hash key built once, row sliced once. Bit-identical on the 163 gate programs and 50 walk variants; instructions 0.917x to 0.928x on pop_014, pop_059 and pop_009; solve time median 0.924x on the nine clip problems (A/A 1.000), controls 0.997x and 0.999x. Note: `bench/results/mplcp_clip_fast.md`.

Neighbour search stack (`MPLCP_NBR_FAST`, bitmask, default 15): exact speedups of mplcp's neighbour search (compile-time parameter count for nt 2 to 12 in the `adjacent` row loop and the rank-1 dot products, a branch-free z-column pre-scan, a branch-free `pivot_measure`); `region_hash` identical on 163/163 and 50/50; instructions down 2.5% to 6.0% and time 0.964 to 0.988 on the five losers (median 0.975, A/A 0.997; pop_009 and pop_010 within A/A); see `bench/results/mplcp_nbr_stack.md`.

Scan elision for single facets of saturated regions (`MPLCP_SATFAST`, bitmask, default 1; 2 audits): `adjacent` tests only the facet's own row and the multiplier rows when the builder says no other row lies on the hyperplane (no small-gradient row in the region) and |offset| <= 1e2; otherwise the full scan. Guards after Lean round 36 (findings 61, 62): `has_tiny_row` also clears the flags of a region with a kept row of gradient norm below 2e-3 (was 1e-6) or a dropped zero row with `|f| <= 100 ||e|| + 2e-9`, and a NaN offset is refused; 5,422 of 7.92 M elided facets on the 163 gate problems (0.07%) now take the full scan, regions unchanged, time ratio to the unguarded version 0.997 to 1.008 on five problems (A/A 0.996 to 1.003). `region_hash` and sets identical on 163/163 and 50/50, audit clean over 7.9 M + 1.9 M elided facets; time median 0.995 over 26 problems (A/A 0.9995), pop_010 0.943, pop_073 0.966, three problems about 1% slower; instructions 0.913x on pop_010 and 0.987x on pop_014; see `bench/results/mplcp_sat_fast_on.md`.

chain-colmajor: the box chain stores R column-major (contiguous ratio-test and slack scans, packed column updates with a select that keeps zero-multiplier rows); bit-identical on 163 + 50; median 0.961 over 13 problems (A/A 1.002), pop_021 0.950, pop_010 0.984, rand_t12 and rand_t16 flat. Note: `bench/results/mplcp_chain_colmajor.md`.

### Approximate and supporting methods

| function | method | notes |
|---|---|---|
| `algorithms::mpr::solve_mpqp_mpr` | Falsone, Bianchi, Prandini 2026, randomized MPR | probabilistic coverage guarantee; returns only exact regions |
| `algorithms::approx::solve_mpqp_approx` | Bemporad, Filippi 2003 | value error within eps; fewer regions only at large eps |
| `trimming` | Hou, You 2024 | constraint trimming for sequences of related QPs (closed-loop MPC) |
| `lowrank::compress` | Nielsen, Axehill 2016 | about 2x less memory for the stored laws and facets, about 10x slower evaluation |
| `reduction::merge_regions` | Geyer, Torrisi, Morari 2008, optimal region merging | merges regions with the same law of the target outputs; `ReduceTarget::FirstInputs(k)` merges by the first control move only (7 to 11 regions become 3 on the double integrators); greedy fallback above 20,000 arrangement cells |
| `reduction::clip_reduce` | Kvasnica, Fikar 2012, clipping | removes saturated regions and clips the law; 33% to 60% fewer regions on the larger problems, 1 region on the double integrators |

### Mixed integer

| function | method | notes |
|---|---|---|
| `algorithms::mpmiqp::solve_mpmiqp_enumeration` | PPOPT's enumeration (MITree) | mpMILP and mpMIQP, overlapping partition |
| `algorithms::mpmilp_bb::solve_mpmilp_enumeration_compared` | Dua, Pistikopoulos 2000 comparison | non-overlapping mpMILP partition (dominance LP plus split on the equal-objective hyperplane) |
| `algorithms::mpmilp_bb::solve_mpmilp_bb`, `solve_mpmilp_bb_general` | Oberdieck, Wittmann-Hohlbein, Pistikopoulos 2014 | branch and bound with bound-based pruning; native branching on general integers |
| `algorithms::mpmiqp_exact::solve_mpmiqp_exact` | Oberdieck, Pistikopoulos 2015, exact comparison | non-overlapping mpMIQP partition: overlaps split on the quadric Δz(θ) = 0, which is stored exactly on the piece; emptiness of quadric pieces by spatial branch and bound |

### Which one to use

- **Strictly convex mpQP with up to 5 parameters:** `mplcp`. It is the fastest serial method on all 18 problems at
  2 and 3 parameters and on 23 of 26 at 4 and 5 (geometric mean 0.27x to 0.54x the time of the best other solver per
  parameter count, `bench/results/mplcp_goal_status_3.md`; 0.49x to 0.79x and 19 of 26 in the second measurement), and the reference for degenerate mpQPs. `mplcp_parallel`
  scales to 4.7x on 8 threads on the larger problems and falls back to serial on small ones.
- **Strictly convex mpQP with 6 to 16 parameters:** `parametric_daqp` or `graph`. There `mplcp` is fastest on 20 of
  67 problems and takes 0.84x to 1.30x the best solver's time (geometric mean per parameter count: 0.92x at 6 parameters, 1.11x at 7,
  1.17x at 8, 1.30x at 10; 1.19x to 1.49x in the second measurement and 1.3x to 1.9x in the first); the gap is largest on `masses5_N3`
  (2.8x `parametric_daqp`, 1.5x the best solver with complete partitions) and `masses4_N4` (2.2x and 1.4x), where `parametric_daqp` misses
  23% to 31% of the genuine thin regions. `combinatorial` is worth trying when the constraints are few.
- **Strictly convex mpQP with 20 or 30 parameters:** `mplcp` (`bench/results/highdim_20_30.md`). It is the fastest complete
  solver on all 6 problems measured, at 0.32x to 0.63x the time of the best other solver that covers the parameter set, and
  0.32x to 0.92x of the best solver of any kind (`parametric_daqp` returns 21% and 19% fewer regions on the two masses problems
  and is not counted as complete there).
- **mpLP:** `mplp_lex`. It is the fastest on all 30 mpLPs at 2 to 4 parameters (the `graph` runs that looked faster on dione_N6, N8 and
  N10 return 0 regions) and on all 21 mpLPs at 5 to 16 parameters where another valid solver finished (randlp_t10_x6_m50_s0: 0.97x of
  `combinatorial_graph`, paired; it is the only solver that finishes on masses5inf_N2, masses7one_N1 and masses8one_N1; `bench/results/mplp_lex_14_16_params.md`), where it beats `graph` by 3x to 30x; it gives a
  unique gap-free partition even when the problem is primal and dual degenerate. At 20 and 30 parameters it is the fastest on the random mpLP with 20 parameters (0.84x of the best other solver), ties on the one with 30 (1.01x), and takes 1.4x and 1.2x
  the time of `combinatorial` on the oscillating-masses mpLPs (`bench/results/highdim_20_30.md`). Small H = 0 problems are solved
  by enumeration instead of a walk (see the table row).
- **General fallback:** `geometric`, which handles every program class and is robust on degenerate problems.
- **`combinatorial`:** only for small problems, or when an exhaustive active-set enumeration is the point.
- **`solve_mpc_dp`:** for long MPC horizons with few regions.

## Point location

All locators implement `point_location::PointLocator`: `locate(theta) -> Option<region index>`. Every method is
exact: the candidate region is always verified with the same halfspace test. All methods except the descriptor
function and YANN share one tie rule: a region that contains θ strictly wins over one that contains it only within
the tolerance, so they return the same region as `Solution::get_region` even on facets. A region that holds θ only within the tolerance would extrapolate
its law past its own boundary. Region classification for the trees and the hash table is conservative: interiors
are certified, and thin regions are kept as candidates rather than dropped.

There is one point location tolerance. `Solution::point_location_tolerance` defaults to
`solution::DEFAULT_POINT_LOCATION_TOL` (1e-9, also `point_location::LOCATE_TOL`), and every locator takes the value of
the solution it is built from (`SequentialSearch::new`, `PartitionGeometry::new`, hence the trees, tables and walks), so
`Solution::get_region` and the locators agree. Another value goes in the solution field before building locators
(`sol.point_location_tolerance = 1e-5` gives PPOPT's), or `PartitionGeometry::with_tol` / `SequentialSearch::with_tol`.
PPOPT uses 1e-5; 1e-9 is used here because floating-point seams between neighbouring regions are below 1e-10 on the
benchmark problems, while a 1e-5 tolerance returns a region for points up to 1e-5 outside the partition, whose extended
law violates the constraints by up to about 2e4 times the distance (0.16 at distance 9e-6 on masses2_N10).

| method | module | reference |
|---|---|---|
| sequential search (PPOPT's, plus an early-exit variant) | `sequential` | PPOPT `PointLocation` |
| hash table | `hash_table` | Bayat, Johansen, Jalali 2011, plus RPOPT's storage-limited build |
| binary search tree | `bst` | Tøndel, Johansen, Bemporad 2003 |
| optimized decision tree, facet tree, k-d tree | `opt_tree` | Fuchs, Jones, Morari 2010 (cut search in place of the MILP) |
| multiway tree | `multiway` | Mönnigmann, Kastsian 2011 |
| linear machine | `linear_machine` | Airan, Bhushan, Bhartiya; exists only for facet-to-facet partitions |
| descriptor function | `descriptor` | Baotić, Borrelli, Bemporad, Morari (CDC 2001; SIAM J. Control Optim. 2008) |
| YANN | `yann` | Braniff, Tian 2026 (arXiv 2505.07054) |
| subdivision walking | `walk` | Wang, Jones, Maciejowski 2007 (sequences of nearby queries) |
| graph traversal | `graph_traversal` | Herceg, Mariéthoz, Morari 2013 (sequences of nearby queries) |
| weighted nearest neighbour (power diagram) | `wnn` | Jones, Grieder, Raković 2006; research locator, see below |

**Recommendation: `HashTable::with_storage_limit(&geom, max_bytes)`.** It builds the fastest exact table that fits
the budget. The choice is made by a deterministic predicted cost, so the same input always gives the same table.

Measured on the benchmark (ns per query, 100,000 uniform queries):

| problem (regions) | hash table, 8 MB | BST | sequential | PPOPT numba |
|---|---|---|---|---|
| double integrator (7 to 11) | 9 ns | 34 to 42 ns | 61 to 91 ns | 5.3 to 6.1 µs |
| sys3x2_N3 (211) | 20 ns | 127 ns | 2.3 µs | 17.9 µs |
| masses2_N4 (307) | 31 ns | 186 ns | 5.1 µs | 23.2 µs |
| sys3x2_N5 (973) | 20 ns | 160 ns | 10.2 µs | 68.5 µs |
| masses2_N6 (901) | 37 ns | 251 ns | 14.3 µs | 63.9 µs |

The walking methods start from the previous answer. On closed-loop trajectories they still run 2x to 5x slower than
the hash table on these problems.

**Trees against grids, 2 to 10 parameters** (`examples/pl_dim_sweep.rs`, random mpQPs and spring chains with 11 to
7,919 regions): at equal storage no tree beat the hash table on volume-uniform or closed-loop queries up to 8
parameters. The hash table is 5x to 20x faster at 2 to 4 parameters and 3x to 10x faster at 5 to 8. Trees grow
1.4x to 2x deeper than log2 of the region count, because regions that straddle a cut are copied into both
branches. Trees win only on region-uniform queries at 4 to 6 parameters, where many tiny regions crowd a few grid
cells. The hash table supports up to 16 parameters.

**Weighted nearest neighbour** (`examples/pl_wnn_bench.rs`, `bench/results/pl_wnn.md`): a partition that is a power
diagram can be searched as a nearest-neighbour problem in one dimension more. Every mpLP partition qualifies (its
sites and weights come from the value function, no LP), but most mpQP partitions do not: only the 8 small double
integrator problems of the 12 benchmarks, and none of 15 random and mass-chain mpQPs, because those partitions are not
facet-to-facet. Where it applies, the exact k-d search still scores 25% to 40% of the regions per query and is 5x to
250x slower than the hash table, so it is kept as a tested research locator with the hash table as exact fallback.

## Event-triggered solutions

`event_triggered::EtCache` (Python: `rpopt.EventTriggered`) skips the offline enumeration: regions are built only
where queries land and are cached for the next queries, as in event-triggered mp Benders (Tsai, Brahmbhatt &
Avraamidou) and partial enumeration MPC (Pannocchia, Rawlings & Wright, Automatica 2007). mpLP and mpQP. Switches:
the miss policy (`Exact`, `SolveOnly`, `Deferred` with `flush`, `Report`), a region limit with LRU or LFU eviction,
and parallel batches. A query may carry a stream id: the stream keeps its last region and the slack of every facet,
so a small move passes a safe-ball test in O(n_θ), and only the coordinates that changed update the slacks. Regions
are cached with unreduced rows (no LP) and reduced exactly once they are hit `reduce_after` times.

At a degenerate θ several bases are optimal; they agree on the objective (and, for an mpQP, on x) but not on the
multipliers, and the cache answers every later query in a region with the basis it was built from. The basis rule
fixes the choice: for an mpLP the default is the lexicographically optimal basis (`mplp_lex::lex_optimal_basis`,
unique at every θ, independent of how a solver breaks ties), for an mpQP the solver's active set. `BasisRule::Pareto`
picks Magnanti–Wong multipliers for Benders-type cuts at a user-given core point. `bench/et_benders_focapo.py` runs
the FOCAPO capacity-expansion Benders case study (Gurobi master, RPOPT subproblems; the case study code is not part
of this repository): there the lexicographic basis reproduces the root bound of Gurobi's own dual-simplex cuts on 6
of 6 scenario seeds, and over those 6 seeds at 1,000 scenarios the Benders run took 7.1 s on average against 12.6 s
with the solver's basis, whose cuts left the master up to 11 times as many branch-and-bound nodes.

`cargo run --profile gate --example event_triggered` runs a Benders-like pattern (a drifting master part of θ shared
by 200 scenarios with fixed scenario parts, 50 iterations): 97% to 99.9% of the queries are cache hits, 78% to 95%
of those are settled by the stream memory, and 7 to 230 regions are built.

## Saving and loading

`Solution::save(path, Format::Binary | Format::Json)` and `Solution::load(path)` (the format is detected).

- **Self-contained:** the processed program is stored with the regions, so a loaded solution can evaluate, verify
  and rebuild locators without the original problem.
- **Binary format:** little-endian, with a versioned header and a checksum. Floats are stored bit-exact, and the
  same solution always gives the same bytes.
- **Errors, not panics:** wrong headers, truncation, bit flips and dimension mismatches all return errors.
- **Large solutions:** `Solution::save_streaming` writes the same bytes without holding the whole file in memory,
  and `file_matches` checks a saved file chunk by chunk against a fresh encoding. The archive of all 204 benchmark
  solutions (each from the fastest known solver, 47 GB, the largest `pop_036` with 6.66 M regions at 17.8 GB) was
  written this way, `bench/results/solution_archive.md`.
- **Hash tables:** `HashTable::save/load` stores the built index, so a controller starts in milliseconds instead
  of rebuilding it. Format version 2 also stores the point location tolerance; version 1 files must be rebuilt.

| problem | regions | JSON | binary | binary load | hash table rebuild | hash table load |
|---|---|---|---|---|---|---|
| sys3x2_N3 | 211 | 310 KB | 136 KB | 0.17 ms | 0.3 s | 0.5 ms |
| sys3x2_N5 | 973 | 1.9 MB | 813 KB | 0.72 ms | 2.2 s | 2.0 ms |
| masses2_N6 | 901 | 1.9 MB | 828 KB | 0.68 ms | 4.3 s | 1.8 ms |

These timings come from a heavily loaded machine; `cargo run --release --example io_bench` reproduces them.

## Performance

**mpQP benchmark:** 12 explicit MPC problems (`bench/problems`): double integrators at horizons 3 to 10, two
masses with springs, and an unstable 3-state, 2-input system, with 7 to 973 regions and 2 to 4 parameters.
**mpLP benchmark:** infinity-norm and 1-norm MPC of the same plants (`bench/problems_lp`, generated by
`bench/mplp_problems.py`), heavily primal and dual degenerate, with 20 to 28,336 regions. PPOPT is the current
GitHub source with its default backends (Gurobi 12, quadprog). Both run on the same Apple M4 Max with no other
load.

**Examples:**

| problem | PPOPT | RPOPT | speedup |
|---|---:|---:|---:|
| mpQP sys3x2_N5, 973 regions, `geometric` in both | 18.6 s | 17.6 ms | 1,061x |
| mpQP sys3x2_N5, fastest solver (PPOPT `geometric`, RPOPT `mplcp`) | 18.6 s | 9.7 ms | 1,920x |
| mpQP di_N10, `combinatorial` in both | > 4 h, unfinished | 6.1 s | > 2,344x |
| mpLP masses2one_N2, 828 regions (PPOPT `geometric`, RPOPT `mplp_lex`) | 44.6 s | 24 ms | 1,869x |
| point location, sys3x2_N5, per query | 68.5 µs | 19 ns | 3,603x |

**Against PPOPT, mpQP, same algorithm, one thread** (PPOPT runs one at a time, 300 s limit, plus two 4-hour runs):

| | completed runs | min | median | max |
|---|---|---|---|---|
| speedup | 32 of 32 at 200x or more | 408x (masses2_N6, combinatorial_graph) | 1,034x | 2,751x |

RPOPT times are the faster median of two full runs.

- **Combinatorial on di_N10 and sys3x2_N5:** PPOPT ran 4 hours without finishing, against 6.1 s and 6.5 s in
  RPOPT: more than 2,344x and 2,203x.
- **Combinatorial on di_N8 and masses2_N6:** PPOPT exceeded 300 s, against 0.23 s and 0.29 s: more than 1,324x
  and 1,048x.
- **Parallel against parallel** (PPOPT's process pool, RPOPT's threads): 1,387x to 5,889x, median 2,063x, on the 7
  runs PPOPT finished.
- **Fastest against fastest:** PPOPT's fastest algorithm against RPOPT's fastest is 753x to 4,062x per problem.
  RPOPT's fastest is `mplcp` on 8 of the 9 problems.
- **Time to reach full coverage of the feasible parameter set:** 275x or more on every run.
  [bench/README.md](bench/README.md) has the method and all tables (`bench/results/speedup.md`).

**Against PPOPT, mpLP** (1,000 random parameters per solution checked against direct LP solves). PPOPT's
geometric and graph solvers leave parts of the feasible set uncovered on most of these problems, so RPOPT's
fastest solver is compared with PPOPT's fastest solver that leaves no sampled gap:

| problem | regions | PPOPT, fastest gap-free | PPOPT geometric (uncovered) | RPOPT `mplp_lex` | speedup |
|---|---:|---|---|---:|---:|
| diinf_N2 | 20 | geometric 144 ms | 144 ms (0%) | 0.17 ms | 836x |
| diinf_N3 | 31 | none in 120 s | 200 ms (50%) | 0.40 ms | > 300,000x |
| diinf_N4 | 39 | none in 120 s | 267 ms (50%) | 0.89 ms | > 134,000x |
| diinf_N5 | 47 | none in 120 s | 399 ms (50%) | 1.8 ms | > 65,000x |
| dione_N2 | 20 | combinatorial 3.0 s | 142 ms (0.3%) | 0.17 ms | 18,028x |
| dione_N3 | 30 | none in 120 s | 128 ms (53%) | 0.39 ms | > 300,000x |
| dione_N4 | 43 | none in 120 s | 112 ms (77%) | 0.89 ms | > 134,000x |
| sys3x2inf_N2 | 152 | none in 120 s | 2.5 s (0.4%) | 3.5 ms | > 34,000x |
| sys3x2inf_N3 | 504 | none in 120 s | crashes | 19 ms | > 6,400x |
| masses2inf_N2 | 202 | geometric 8.1 s | 8.1 s (0%) | 7.1 ms | 1,140x |
| masses2inf_N3 | 1,098 | geometric 84 s | 84 s (0%) | 49 ms | 1,703x |
| sys3x2one_N2 | 249 | geometric 4.5 s | 4.5 s (0%) | 5.1 ms | 892x |
| masses2one_N2 | 828 | geometric 45 s | 45 s (0%) | 24 ms | 1,869x |

Same algorithm on mpLP, where PPOPT finished: median 261x over 23 pairs. Graph, combinatorial and
combinatorial_graph are 213x to 17,227x. RPOPT's `geometric` is 185x to 968x on the 5 problems where PPOPT's
geometric covers the feasible set. On the 7 where PPOPT's leaves gaps (0.3% to 77% uncovered, with fewer
regions), it is 16x to 351x. Use `mplp_lex` for mpLPs.

**Against the previous RPOPT release** (commit 778cdb9, frozen binaries, alternating runs, one thread). The
regions are identical, except for mpLP `graph`, whose old partitions had gaps and missing regions:

| | pairs | median | range | below 0.95x |
|---|---:|---:|---|---:|
| mpLP (13 problems above, 5 algorithms) | 54 | **3.48x** | 0.97x to 1,269x | 0 |
| mpQP (12 problems, 5 algorithms) | 60 | **1.10x** | 0.98x to 1.79x | 0 |

- **mpLP:** `mplp_lex` 6.7x, `graph` 14x, `combinatorial_graph` 4.1x. Beyond these 13 problems (busy-machine
  measurements), `mplp_lex` reaches 83x at longer horizons (diinf_N10: 2.7 s to 33 ms), and `geometric` no longer
  stalls at degenerate vertices: diinf_N8 went from 2.1 s to 50 ms, and diinf_N10 from more than 40 s to 0.5 s.
- **mpQP:** `mplcp` 1.27x (1.15x to 1.45x) and `geometric` 1.25x (up to 1.79x). `graph`, `combinatorial_graph` and
  `combinatorial` gain 1.03x to 1.05x: their time is in rank tests and candidate enumeration rather than LPs
  (`bench/results/lp_census.md`).
- **LP census at 3 to 10 parameters** (`bench/results/lp_census_highdim.md`, `--features lp_census`): why `mplcp` and
  `geometric` lose ground to `graph` as the parameter count grows (neighbour search per facet; vertex clipping is
  compiled only for 2 to 5 parameters, and lifting that cap was measured 1.1x to 15x slower, so it is not kept).
- **Region build by parameter count** (`bench/results/mplcp_build_speed.md`, Negishi, serial, paired per task, A/A
  band 0.99 to 1.01 on the larger problems). Speedup over the previous main:

  | parameters | `mplcp` | `graph` | `geometric` |
  |---|---|---|---|
  | 2 to 4 | 1.01x to 1.06x (median 1.02x) | 1.00x (4 parameters) | 1.01x (4 parameters) |
  | 5 | 0.99x to 1.04x (median 1.01x) | not timed | not timed |
  | 6 | 1.66x (rand_t6), 3.5x (masses3_N3), 12x (masses3_N4), 21x (pop_017) | 1.8x to 32x | 1.1x to 4.3x |
  | 7 to 10 | 1.01x to 1.04x | 1.01x (8 parameters) | 0.98x (8 parameters) |

  The 6-parameter gain comes from stopping vertex clipping at 5 parameters in the shared builder and in
  `mplcp`'s builder: on 6 parameters the clip needed hundreds of vertices per region (up to 40 ms) and, when it
  gave up, ran twice before the LP path (about 0.1 ms) took over. Rows differ from the previous clip results on a few
  regions of the tolerance-edge kind, see the results file.

**Against the authors' implementation of Arnström-Axehill 2024** (`pdaqp` 0.7.1, ParametricDAQP.jl):
`parametric_daqp` is 1.5x to 2.9x faster on the larger problems. `geometric` is about 14x faster than `pdaqp` on
sys3x2_N5 (46 ms against 645 ms). On that problem `pdaqp` returns 967 regions against 973. The 6 it drops are
thin but real: direct QP solves confirm them, and its default `lowdim_tol` discards them. With
`lowdim_tol = 0` it returns all 973.

**Fastest serial times in RPOPT:**

| problem | regions | time |
|---|---|---|
| double integrator problems | 7 to 11 | 27 to 65 µs (`mplcp`) |
| sys3x2_N3 | 211 | 1.4 ms (`mplcp`) |
| masses2_N4 | 307 | 6.5 ms (`graph_exp`) |
| sys3x2_N5 | 973 | 9.7 ms (`mplcp`) |
| masses2_N6 | 901 | 27.5 ms (`mplcp`) |

**Larger problems** (`bench/problems_large`, 131 MPC, POP and random problems with up to 428,841 regions and 10
parameters; `bench/results/large.md`): `mplcp` is the fastest exact solver overall, at a geometric mean of 0.92x the
time of `graph` (119 problems solved).
- The advantage holds at few parameters: 0.17x to 0.57x of `graph` at 1 to 3 parameters and 0.91x at 4.
- From 5 parameters on, `graph` is faster: `mplcp` takes 1.29x at 5 and 1.4x to 1.9x at 6 to 10.
- Five `mplcp` and five `geometric` runs returned no regions, because of a start-region bug since fixed. An earlier
  summary counted them as solves and reported 0.76x.
- Those runs come from a shared, busy machine, and they compare `mplcp` with `graph` only. A paired Negishi
  measurement against every exact solver on 111 problems of 2 to 16 parameters (main f234e64, with the rank-1
  enumeration) is in `bench/results/mplcp_goal_status.md`: `mplcp` is fastest on 38. The best other solver is
  `parametric_daqp` on 37 of the other 73, `graph` on 17, `combinatorial_graph` on 14 and `combinatorial` on 5.
  Second measurement on main 59b2afb (`mplcp` re-run only, against the stored best-other times, so ratios carry cross-run noise):
  `mplcp` is at or below the best other on 42 of 111 (47 within 1.07), 0.88x the time of the first measurement, 6 to 16
  parameters 1.19 to 1.49 geometric mean against 1.58 to 1.92 before, `bench/results/mplcp_goal_status_2.md`.
  Third measurement on main 05e7aee (same method): `mplcp` is at or below the best other on 61 of 111 (73 within 1.07), 0.81x the time of the
  second measurement; against the best solver that returns complete partitions (`parametric_daqp` left out on the `masses` problems, which changes
  the reference on 11 of them) on 64 of 111; 6 to 16 parameters 0.84 to 1.30 geometric mean (0.72 to 1.14 against complete partitions); the two
  largest cases take 189 s (masses5_N4) and 153 s (masses4_N5) against 152.9 s and 140.0 s for `graph`; on those two the region build is 77% and
  65% of the solve and the neighbour search 23% and 35%, 84% to 89% of the search being in regions thinner than 1e-6
  (`bench/results/mplcp_profile_05e7aee.md`), `bench/results/mplcp_goal_status_3.md`.
  Seventh measurement on main 59fdbce8 (goal status 7, `bench/results/mplcp_goal_status_7.md`; after the box-chain thin repair, the chain skip and alloc-cut; the 46 problems of goal status 6 plus 17 that the changes touched re-timed paired, 63 of 111, solve only and end to end; the other 48 as in goal status 4; full CI 243 passed, 0 failed, 8 ignored):
  against complete partitions `mplcp` is at or below 1 on 105 of 111 (goal status 6: 105; pop_081 crosses below 1, 1.21 to 0.82, and pop_086 crosses above, 0.99 to 1.01, within noise; 108 within 1.07, goal status 6: 106), geometric mean 0.617 (0.638; about 62% of the drop comes from the 17 added rows, whose earlier figure is the goal-status-4 ratio); against any solver 99 of 111 (97), 0.635 (0.658). Above 1: pop_014 1.15, pop_021 1.13, pop_059 1.10, pop_009 1.07, pop_010 1.04, pop_086 1.01.

  | parameters | problems | re-timed | median ratio (2) | geometric mean (2) | above 1 (2) | worst problem (2) |
  |---:|---:|---:|---:|---:|---:|---|
  | 2 | 13 | 0 | 0.580 | 0.541 | 0 | dinv_N8 (0.71, geometric) |
  | 3 | 5 | 0 | 0.560 | 0.487 | 0 | sys3x2_N6 (0.58, geometric) |
  | 4 | 15 | 3 | 0.563 | 0.512 | 3 | pop_014 (1.15, parametric_daqp) |
  | 5 | 11 | 2 | 0.512 | 0.255 | 0 | pop_083 (0.89, parametric_daqp) |
  | 6 | 18 | 14 | 0.818 | 0.761 | 0 | pop_017 (0.92, parametric_daqp) |
  | 7 | 15 | 15 | 0.784 | 0.833 | 2 | pop_021 (1.13, combinatorial_graph) |
  | 8 | 20 | 18 | 0.871 | 0.843 | 1 | pop_010 (1.04, parametric_daqp) |
  | 10 | 7 | 7 | 0.771 | 0.800 | 0 | rand_t10_x5_m20_s1 (0.95, combinatorial_graph) |
  | 12 | 3 | 2 | 0.611 | 0.609 | 0 | masses6_N2 (0.76, combinatorial) |
  | 14 | 2 | 1 | 0.549 | 0.529 | 0 | masses7_N2 (0.69, combinatorial) |
  | 16 | 2 | 1 | 0.462 | 0.451 | 0 | masses8_N2 (0.56, combinatorial) |
  | all | 111 | 63 | 0.754 | 0.617 | 6 | pop_014 (1.15, parametric_daqp) |

  Sixth measurement on main b5aec56a (goal status 6, `bench/results/mplcp_goal_status_6.md`; the 46 problems above 0.90 in goal status 4 re-timed paired, the other 65 as in goal status 4):
  against complete partitions `mplcp` is at or below 1 on 105 of 111 (103 in goal status 5; the two crossings, masses4_N3 and masses5_N3, are within noise, likely the chain guard; 106 within 1.07, goal status 5: 105), geometric mean 0.638 (0.643); against any solver 97 of 111, 0.658 (0.662).

  | parameters | problems | re-timed | median ratio (2) | geometric mean (2) | above 1 (2) | worst problem (2) |
  |---:|---:|---:|---:|---:|---:|---|
  | 2 | 13 | 0 | 0.580 | 0.541 | 0 | dinv_N8 (0.71, geometric) |
  | 3 | 5 | 0 | 0.560 | 0.487 | 0 | sys3x2_N6 (0.58, geometric) |
  | 4 | 15 | 3 | 0.563 | 0.517 | 3 | pop_014 (1.21, parametric_daqp) |
  | 5 | 11 | 2 | 0.512 | 0.256 | 0 | pop_083 (0.91, parametric_daqp) |
  | 6 | 18 | 10 | 0.857 | 0.806 | 1 | pop_081 (1.21, parametric_daqp) |
  | 7 | 15 | 12 | 0.884 | 0.884 | 1 | pop_021 (1.11, combinatorial_graph) |
  | 8 | 20 | 15 | 0.857 | 0.860 | 1 | pop_010 (1.02, combinatorial_graph) |
  | 10 | 7 | 4 | 0.886 | 0.855 | 0 | masses5_N3 (0.99, combinatorial) |
  | 12 | 3 | 0 | 0.703 | 0.694 | 0 | masses6_N2 (0.76, combinatorial) |
  | 14 | 2 | 0 | 0.601 | 0.593 | 0 | masses7_N2 (0.69, combinatorial) |
  | 16 | 2 | 0 | 0.510 | 0.507 | 0 | masses8_N2 (0.56, combinatorial) |
  | all | 111 | 46 | 0.794 | 0.638 | 6 | pop_014 (1.21, parametric_daqp) |

  Clearly above 1.07: pop_014 1.22, pop_081 1.21 (rounding), pop_059 1.15, pop_009 1.12, pop_021 1.11; pop_010 1.02 is within noise. The presolve is paid equally by every solver (median 0.05 ms), so end-to-end ratios differ from solve-only ones by at most 0.17 (pop_081 1.21 to 1.03; pop_014 1.22 to 1.10). Region counts of the re-timed problems equal goal status 5 except pop_059 (53 to 52 for `mplcp`, 54 to 52 for `parametric_daqp` and `combinatorial_graph`, the presolve effect); pop_045 has 59 regions for all five solvers. Cross-run noise: a re-timed ratio moves by a median 0.01 against goal status 5 (range 0.83 to 1.03).
- **Scale-free pivot test (Case 1 fast path).** `adjacent` and `rank1_case2` decide "nonzero pivot" and "zero pivot" with
  one scale-free measure (thresholds 1e-6 and 1e-9, the measured gap), where an absolute `PTOL` had sent Case-1 facets of badly
  scaled problems to the Case-2 walk; a toggle taken through the relative test hands over its basis only, and a fast-path call
  with `tve` above `PTOL` but a measure at most 1e-9 goes to rank-1. **Correction:** the first timings of this work (masses from 6
  parameters at 0.667 and 0.622 of c345cdc, masses8_N2 0.74, masses5_N4 492 s) were taken while `tableau_for` refused pivots below an
  absolute 1e-11, so 12% to 26% of the regions of masses4 to masses8 (masses5_N3: 1340 of 5067) were popped without a tableau and their
  neighbour search was skipped silently. With a pivot floor relative to M_ii (and a largest-pivot-first retry) `ResolveNone` is 0 on
  all 114 census runs and the masses regions grow by 0.5% to 4% (masses5_N3 5067 to 5268; 0 gaps, 0 overlaps, 0 lexico-infeasible
  at 3000 and 20000 samples). Paired serial time against c345cdc after the fix: masses from 6 parameters geometric mean 0.797
  (masses3_N5 0.54, masses4_N4 0.73, masses5_N3 0.83, masses8_N2 1.40), masses of 2 to 5 parameters 1.010, 13 other problems of 2 to
  16 parameters 0.995 (A/A 0.99 to 1.01). masses5_N4 and masses4_N5 were not re-timed after the fix. Details in
  `bench/results/mplcp_scale_free_pivot.md`.
- **Exploration order (measured, rejected).** A canonical neighbour order (candidates sorted by active set) made every
  build 0% to 14% slower on the masses problems and did not explain the masses8_N2 swing, which came from the pivot rule
  fixed above. After that fix, walks that return only known regions are 2% to 5% of the solve, and walks that find no
  neighbour 0% to 3%, so deferring Case-2 facets or a cheaper boundary proof would gain little. The walk time is in
  walks that find a new region, and 71% to 94% of their Chebyshev LPs prove a sub-facet empty
  (`bench/results/mplcp_order_study.md`).

## Correctness

- **`ppopt_bench`** (`src/bin/ppopt_bench.rs`) checks every problem it runs:
  - every algorithm returns the same set of active sets;
  - 2000 random parameters agree with direct QP solves, with no gaps, no overlaps and no wrong control laws;
  - every point location method agrees with sequential search on 100,000 queries.
- **`examples/mplp_bench.rs`** checks every mpLP solution at 2,000 random parameters against direct LP solves (no
  gaps, feasible laws, optimal objective). Every exact RPOPT solver has 0 gaps and 0 errors on all
  `bench/problems_lp` problems it finishes.
- **`cargo test --profile gate`** (137 tests, 3 more ignored) covers the list below.
  - The `gate` profile is release optimisation without fat LTO, so test builds are fast. A cold build of all
    test binaries takes 42 s instead of 246 s, and a rebuild after a one-file change 3.2 s instead of 242 s
    (Negishi, 16 CPUs).
  - Results match the release profile: region hashes were identical for `mplcp`, `graph`, `geometric` and
    `combinatorial_graph` on 58 problem runs.
  - The integration tests compile as one binary (`tests/all/`). `mplcp_rows` and `mplcp_tableau_law` stay
    separate, because they flip a process-wide switch.
  - Timing builds keep `--release`.

  The tests cover:
  - parity with PPOPT's results and examples;
  - each new algorithm against `geometric` and `combinatorial`, on the benchmark and on random problems;
  - degenerate problems (gaps and overlaps on 20,000 samples), including gap-free graph solvers on degenerate
    mpLPs and the boundary tie rule;
  - mpLP, mpMILP and mpMIQP checks against direct LP, MILP and MIQP solves;
  - point location on uniform queries and closed-loop sequences, and agreement of all 12 locators with
    `Solution::get_region` on 24,000 uniform and near-facet queries at 6 and 8 parameters;
  - binary round trips and corrupted files.
- **Python tests:** `python/tests` (72 tests) compare the bindings with the Rust results, and with PPOPT itself on its
  documentation example.
- **LP solver:** the LP changes were checked against 904,241 captured LPs, with zero changes in feasibility
  decisions.
- **Formal verification:** [`verification/lean/`](verification/lean/README.md) has Lean 4 and Mathlib proofs (no
  `sorry`, standard axioms only) of the exact-arithmetic mathematics behind `mplcp` and `mplp_lex`. They show
  that a pLCP solution gives the unique mp-QP optimizer, that each region's tableau law is optimal on its region
  and equals the KKT-solve law, that pivots and the Case-1 facet step are correct, that lexico-feasible bases
  never overlap (both solvers), and that the entry-facet skip is safe when the parent region is lexico-feasible.
  For the Case-2 degenerate-facet step they show that every basis it returns from a genuine facet is
  lexico-feasible just across it, that its sub-facets cover the facet, and that its pivot walk never repeats a
  state from a lexico-feasible start (so the `depth > 6` and `8n + 50` caps can become a cycle check that reports
  instead of dropping neighbours). The known-region skip of Case-2 facets is safe when the known region is
  lexico-feasible. For the rank-1 enumeration of Case 2 (one vanishing slack row, zero pivot) they show that the
  members A + {c} - {j} chosen by the smallest ratio lambda_j / mu_j are exactly the neighbours across the facet,
  and that dropping known members first leaves the explored set unchanged; ties go to the walk, as in the code.
  For the scale-free pivot test they show that the pivot of a vanishing slack row is nonnegative and bounds its
  slack column (a Schur complement of the positive semidefinite M), so a measure above 1e-6 certifies Case 1 and
  a zero pivot forces the zero column the rank-1 case needs. The DAQP emptiness filter of the sub-facet tests is
  exact with multipliers clamped to be nonnegative and the Euclidean radius of the parameter box, and a tableau
  rebuilt from an active set is the same in any pivot order. Removing duplicated constraints keeps the feasible set
  and the optimizer, and the full program's multipliers are exactly the splits of the reduced ones among the twins.
  The lexicographic partition can change only where a twin group takes part in a primal degeneracy.
  The index-first skip of a Case-1 facet is safe: a facet whose hyperplane no other row shares and whose toggle is
  a built region has a single vanishing row and a nonzero pivot, so the toggle is its only neighbour. Two labels
  of a weakly active constraint have the same region and law.
  For `mplp_lex` they show that a facet whose direct crossing finds no inequality row able to leave the basis has
  no feasible point beyond it (so skipping it without an LP is exact), and that the success-rate gate choosing
  between the direct crossing and the facet LP changes only the speed, not the regions.
  Open: KKT necessity, Case-2 completeness (a Lemke-type termination statement), and the
  facet-graph connectivity behind coverage. Tolerances and floating point are not modelled. The model traced the
  pop_001 overlap to absolute tolerances in the Case-2 sign test of `pivot_facet`; that is fixed (see "Bugs found
  and fixed" below and `bench/results/mplcp_case2_tolerance.md`).

### mplcp reject-early: cheap rejection of non-regions, and a refined release rule

Refused builds are 25% of the serial `masses` solve (32.6% on `masses5_N3`) and nearly all of that is the warm and cold Chebyshev LPs. Candidate tests were
measured on `masses5_N3`, `masses4_N4`, `masses4_N3` (`bench/results/mplcp_reject_early.md`). A DAQP infeasibility certificate on the builder rows certifies
1% to 8% of the failures as is; with the rows tightened by 1e-9, 9% of Empty on `masses5_N3`; with them tightened by 1e-8 (the builder's own Empty rule), 19% of Empty
on `masses5_N3` and 15% on `masses4_N4`. The modelled net is +3.8%, +1.2% and -0.2% of the solve, and the timing could not resolve it (`masses5_N3` 0.958, range
0.81 to 1.00, A/A 0.986). A rank test of the active rows is not a certificate (it also flags about 10% of the built regions; skipping the warm LP for it changed 7
sets on `masses4_N4`). The DAQP test is not in main; it is on the tag `reject-early-daqp`.

What is in main (task #113): a `Singular` refusal after a tightness-guard refusal of a tableau-law region is released (built again on a later arrival, 3 builds in
all) unless the active rows certify their own dependence (duplicate or parallel rows, or the refined residual at most `RHO_ZERO`), in which case it stays final;
`RPOPT_GUARD_SINGULAR_RELEASE=0` makes every such refusal final; with equality rows the refinement is inactive and the release is unrefined. The rule is a soundness fix motivated by the layer-1 tree (it recovered `masses3_N6` row 0.1 x1e6 there); on main it has no measured gain and is switchable. Against `c71865f`: region sets identical on 157 of 157; `left` equal on 155 (pop_007, pop_047, pop_032
stay 0; the unrefined rule gave 23, 14, 2), 213 to 228 on `masses4_N5` and 558 to 560 on `masses5_N4` with no region gained; the walk-scale gate lost none and gained
3 sliver sets (radius 6e-8 to 1e-6, no QP solution at the centre) on two variants. Timing neutral (median 1.005, A/A 1.001). Change note: `docs/review/changes/reject-early.md`.

### mplcp builder v3: what it costs and what it buys

A candidate region that the builder refused on a rounding-sized problem (a violated zero row, an LP without a verified
answer, a radius near 1e-8) used to stay claimed in the `Seen` table, so no later facet tried it again. v3 retries such a
candidate once with the law formed from the active set, releases a set whose build was undecided (up to 3 builds in all, so at most 2 rebuilds),
checks tightness with the QP first, and refuses a retried or release-built region whose centre lies more than 1e-9
outside the feasible set. Measured on Negishi against main `1e32363` (serial; 1-CPU paired tasks, A/A median 0.997 to
1.002; `bench/results/mplcp_builder_v3.md`).

| cost: serial time, v3 / main (median of 5 paired tasks) | ratio |
|---|---:|
| `masses5_N4` (44,263 regions, 176 s) | **1.106** |
| `masses5_N3` (5,273 regions, 8 s) | 1.078 |
| `masses4_N5` (68,285 regions, 172 s) | 1.031 (1.040 after the review fixes, within noise) |
| `masses4_N4`, `masses4_N3` | 1.031, 1.023 |
| `masses3_N5`, `N6`, `N7` | 1.016, 1.008, 1.008 |
| `pop_005`, `rand_t12_x5_m15_s0` (no retries needed) | 0.999, 1.000 |
| median over these 10 problems | 1.020 |

| what it buys | result |
|---|---|
| region sets on 157 problems | 151 identical; 0 regions lost; 72 added on 6 problems; of the 68 with radius up to 1e-6, 62 confirmed by the QP at their centre (the 4 wider ones not checked) |
| genuine regions lost by main (audit of 355) | 341 present in v3 |
| of the 57 that the earlier fix build still lacked | 43 present; the 14 missing have radius 1.0e-8 to 5.1e-8 |
| added regions the QP does not confirm | 6 of the 68 checked: 4 with no QP solution (centre inside the feasible set, radius 1.2e-8 to 1.5e-8), 2 with another QP active set; none has its centre outside the feasible set |
| parallel against serial (`masses4_N4`, `masses5_N3`, `masses3_N7`) | identical sets before the review round (a missing margin test in the parallel path gave 2 extra regions on `masses3_N7`; fixed); not rechecked, parallel work is deferred |

The cost sits in two places: the retries themselves (5.3% of the solve on `masses5_N4`, 2.3% on `masses4_N5`) and the
builds of released sets (922 builds, 3.4% on `masses5_N4`). The signed-depth LP of an earlier draft cost 1.6% to 2.4%
and was removed without changing any set. Still open: a few thin regions of radius near 1e-8 stay missing, and a few
accepted regions have no QP solution at their centre.

After the review (`docs/review/reviews/builder-v3.md`): the memo and rescue log are per-solve, a stale flag in the
builder is cleared, a region rescued by the retry is queued without the tableau whose law was refused, and `left`
(sets still undecided at the end) is now read correctly. Serial sets are unchanged on all 157 problems and the cost is
the same (`masses5_N4` 1.105, `masses4_N5` 1.040, `masses5_N3` 1.078). `left` is nonzero on 8 of the 157 problems (558 on
`masses5_N4`, 213 on `masses4_N5`, 21 on `masses3_N7`, a few on the others; 560 and 228 with the reject-early release rule), so completeness is not proven by the algorithm there; the recovery counts are the
evidence. Parallel parity of release (review F4) is not checked, because parallel work is deferred.

### mplcp reason-3 walks: the rows decide pivot measures up to 1e-3

On masses4_N5 the rank-1 enumeration refused 723 facets (13.3 s of 49 s of neighbour search) because the tableau pivot measure
was 1e-6 to 1e-4, "clearly nonzero". The original rows say zero on all of them (rho at most 1e-19): the tableau pivot is a
difference of Gram entries and carries that much noise. `rank1_case2` now asks the rows (`refined_dependency`) for any measure
up to `MEASURE_RHO_MAX` = 1e-3, and `adjacent` does the same on the branch `tve <= PTOL` (review finding F3: 48, 604 and 45 such
facets on masses3_N6, masses4_N5 and masses5_N4 had rho at most 1e-19: a dependent candidate A+{c} was emitted for 46, 604 and 43 of
them and was already known for 2, 0 and 2; the F3 change altered no set, so no lost region is shown). Switch `MPLCP_RHO_WIDE=0` restores the old cut. Measured on Negishi against main `2b2412f` (serial; 1-CPU paired tasks,
median of per-task ratios, A/A in the last column; `bench/results/mplcp_r3.md`):

| problem | new / main | A/A |
|---|---:|---:|
| `masses4_N5` (68,286 regions, 151 s) | **0.889** | 1.001 |
| `masses3_N6` (22,153 regions, 10 s) | **0.918** | 0.999 |
| `masses3_N7`, `masses3_N5` | 0.982, 0.992 | 0.998, 1.000 |
| `masses5_N4`, `masses4_N4`, `masses4_N3`, `masses5_N3` | 0.990, 1.000, 1.001, 0.999 | 1.000, 1.000, 1.001, 0.998 |
| `pop_005`, `pop_091` | 0.999, 1.008 | 1.000, 1.001 |

Measured after the review fix C1 for `masses4_N5`, `masses3_N6`, `masses5_N4`, `masses3_N7` and `pop_005`; the other rows are from the tree before it (`pop_005` was 1.010 there; A/A ranges of `pop_005` and `pop_091` reach 0.97 to 1.09).

Region sets on 157 problems: 156 identical, `masses4_N5` gains `[1,4,13,55,58]` (radius 1.1e-8, no QP solution, centre outside the
feasible set by 8.9e-6: a stray), none lost, and `masses3_N6` keeps `[1,4,8,33,50]`. The walk-scale gate (50 scaled variants, switch on
against off) shows no set difference. Not checked: parallel runs (deferred).

### mplcp decision layer: a fallback for the rank-1 refusals (layer 1)

The neighbour search reads its zero and sign tests from the tableau against fixed bands. On ill-conditioned active sets (condition 1e5 to 1e8) the tableau is wrong by 1e-8 to 1e-5,
so the walk handled facets that the rank-1 enumeration could have answered (reason 5: 6,381 calls on `masses4_N5`, 3,682 on `masses5_N4`). Layer 1 (`mplcp_decide.rs`) is a fallback: main's
rules decide first, and only when `rank1_case2` refuses with reason 5 (tableau facet law not symmetric) or reason 3 (pivot measure up to 1e-3 with the rows not consulted) is the same call decided
again from the original rows (`refined_dependency`), with the facet law from the KKT system of the active set. `adjacent` Case 1 is main's code. On by default; `MPLCP_LAYER1=0` restores main exactly. Under the defaults (`RHO_WIDE` on) the layer is the reason-5 fallback only. Serial; parallel not checked (deferred). Timings: rebased gate 8, main cc65f45.

| problem | layer / main | A/A |
|---|---:|---:|
| `masses4_N5` | **0.671** | 0.940 |
| `masses5_N4` | **0.760** | 0.997 |
| `masses3_N7` | **0.821** | 0.998 |
| `masses3_N6`, `masses4_N4` | 0.924, 0.953 | 1.001, 0.998 |
| `pop_005`, `rand_t5`, `rand_t12` | 0.997, 0.990, 1.010 | 0.997, 1.000, 1.001 |
| `masses2_N8`, `rand_t4` (4 ms, noise level) | 1.013, 1.038 | 0.993, 1.000 |

Region sets on the 157 problems are identical to main, the three sets that must stay are present, and 38 row-scaled variants give main's sets. Row decisions from the data fall from about 1.16 million to 6,382
(`masses4_N5`); walks from 3,376 to 28 (`masses4_N5`) and from 1,434 to 0 (`masses5_N4`). Findings: the tableau noise is up to 1e6 times the observed asymmetry, so the estimate is a law-trust test and not a bound on pivots,
and the z-column check of a forced rank-1 call is not redundant (dropping it loses `[1,4,8,33,50]` on `masses3_N6` with one row scaled by 1e6). An earlier version that replaced main's decisions cost 4 to 19% on millisecond problems.
Details: `docs/review/changes/mplcp-layer1.md`, `bench/results/mplcp_layer1.md`.

**Numerics audit, A2 (num-scale).** Facets that fall through the vanishing-row test (52 of 157 problems, 143,461 facets) can be sent to the known-toggle check or the Across probe (`mplcp::set_prov_a2`, **off by default**): on 157 problems it loses one genuine thin region (masses5_N4 [3,8,42,58], radius 7.3e-7: three probe arrivals spend its build-retry budget) and gains none, and doubles the solve where it fires (the probes are 53% to 55% of it, 80% of them find no basis). NaN radii and sorts now treated as undecided and a hard assert on the visited-set arena offset (C9, C10) are on. Details: `docs/review/changes/num-scale.md`, `bench/results/num_scale.md`; the scaling-invariance harness and table are in `bench/results/scaling_invariance.md`.

### mplcp against parametric_daqp on small problems (small-search)

Measured, no exact lever above 5%. On pop_059, pop_014, pop_009 and pop_021 mplcp's search costs 1.3x to 2.9x the winner's candidate tests per region while its builds are 3% to 13% cheaper; pop_009's time gap is cycles per instruction, not instructions. An empty-member memo saves 5.8% of the instructions on pop_021 and 0 to 0.5% on the others but is not exact (region sets differ on 6 of 163 problems); it is not in the tree and lives on tag `small-search-memo-2faa6b5`. Details: `bench/results/mplcp_small_search.md`, `docs/review/changes/small-search.md`.

### Saturated rank-1 facets and reason-4 refusals (sat-census)

Measured with a counter build (feature `sat_census`, kept on tag `sat-census-50ed796`, not on main), no change to the default path. On the 163 gate problems 1,581,956 facets reach the rank-1 machinery in a saturated region (|A| = rank = nx) with every A+{c}-{j} already in Seen, and the full path ends with something not in Seen on 2 of them (masses4_N5); a skip before the scan would save 5.1%, 2.0%, 3.8%, 3.8%, 21% of the instructions of pop_059, pop_014, pop_009, pop_021, pop_010 and nothing on the 13 two-parameter problems (never saturated), but is not exact on the row-scaled walk-scale variants (2,610 of 498,001 pre-scan-positive facets end with new sets). pop_059's 38 walks (17.7% of its solve) are reason-1 refusals (36 of 38 with two vanishing rows), not reason 4 (pop_059 has none); reason 4 is 152 facets on masses and a few pop problems, the z entries are 1e-8 to 1e-4 (tableau rounding of a structurally zero row), and the walk returns sets that are not A+{c}-{j} on 81 of 114 forced facets. Details: `bench/results/mplcp_sat_census.md`.

### Multi-row reason-1 facets (multirow)
 The code (`MPLCP_MULTIROW`, feature `multirow_dump`) is kept on tag `multirow-1dbc3b4` and is not on main.
Measured, bar missed. The walks on pop_059 (36 of 38) and pop_045 (17 of 23) are facets with two vanishing rows; the sets the walk returns are always `A + U - S` with U in the vanishing slack rows and S in A (Lean `basis_change_in_Z`). `MPLCP_MULTIROW=1` (default off) skips the walk when every such set is already in Seen: complete, region sets identical on the 14 pilot problems, but it skips 0 of 36 facets on pop_059 and 0 of 17 on pop_045, because 33% (pop_059) to 94% (pop_029) of the candidates are non-regions that no facet ever generated. An exact test per unknown candidate costs about a walk; see `bench/results/mplcp_multirow.md`.

### Matroid certificates for saturated facets (matroid-census)
Measured with a counter build (feature `matroid_census`, kept on tag `matroid-census-72fd32c2`, not on main), no change to the default path. On saturated regions (|A| = rank G_A = nx) a second slack row can vanish on a rank-1 facet only if its augmented row lies in the span of those of A and c (Lean L2). The scan agrees at base scale: 40 pairs on 39 facets (pop_045, pop_059, pop_067, pop_100), all dependent, and no dependent row missed among 8.5 M facets. On three `theta:1e3` walk variants the scan flags 1,262 facets whose second row is certified independent; whether the flag is false or the facet piece is lower-dimensional was not tested. No expanded region has a LICQ-violating active set (1,086,031 expanded of 1,264,046 final regions), so the converse (a degenerate region needs a dependency) is only testable one-sidedly. Certification covers every saturated rank-1 facet and 96.1% of saturated regions, but buys nothing: a graph-family mode on certified regions is bounded by the mix-ceiling oracle (net 1.7%, task #125), and the certification itself costs 8% to 43% of the solve. No matroid mode is built; the small-POP gap is judged structural by a sixth analysis. See `bench/results/mplcp_matroid_census.md`.

### Rows that are combinations of other rows (dep-rows, on by default since presolve-default)

Injecting rows `A_i + A_j` (b and F summed) makes mplcp 3.6x to 45.6x slower on pop_014, pop_009, pop_021, rand_t8_x5_m20_s1 and masses4_N3, and graph 3x to 17x: the walk and the builds of the dependent sets dominate (masses4_N3: walk 120 ms to 46.7 s, Empty builds 561 to 4,063, 80% of the 75,705 candidates already in Seen). Preprocessing used to keep such rows (it removes strongly redundant rows and positive multiples only). The removal of every row the others imply (`MpProgram::remove_implied_rows_guarded`, run by the constructors through the `Presolve` option, see the Presolve section) removes a row when its LP ends `Infeasible` and a certificate verifies (an undecided LP keeps the row). The feasible set, the optimal value function, the set of theta for each tight set and, for strictly convex Q, x*(theta) are unchanged, and the injected problems give the sorted sets and region counts of the uninjected ones at their times (ratios 0.95 to 1.23 against the base, the 1.23 on pop_009 from two theta rows that are not removed). 60 of the 163 benchmark problems have implied rows (174 rows). The output of a solver is not unchanged: where the tight rows are dependent a solver reports bases, and the original problem can report one tight-set region as several pieces (one per basis; same x*(theta), different nonzero multipliers). With the default on, sorted sets and region counts of mplcp are identical on 161 of 163 problems and two change: **pop_059 (53 to 52) and pop_045 (61 to 59)**, whose reason-1 walks (38 and 23, 11% and 22% of the solve instructions) disappear. With implied rows removed, each region is the full set of theta with one set of tight constraints. Without removal, a region where the tight rows are dependent can be reported as several pieces, one per basis; the pieces have the same x*(theta) and differ only in which multipliers are nonzero. Counts with and without removal, and across solvers that choose bases differently, are therefore not comparable on such problems; x*(theta) and the union of the regions are. Results `bench/results/mplcp_dep_rows.md` (study) and `bench/results/presolve_default.md` (default on), review `docs/review/reviews/dep-rows.md`.

### Scan elision for saturated rank-1 facets (sat-fast)

`MPLCP_SATFAST=1` (not merged: code on tag `sat-fast-49d2c517`): for a facet of an inactive constraint of a region with |A| = nx that is alone on its hyperplane (`facet_single`), `adjacent` tests only the facet's own tableau row for vanishing instead of all n rows, and runs the full scan only if the walk is reached. Sorted region sets are identical to the unchanged path on the 163 gate problems and the 50 walk variants, with and without `RPOPT_DEP_ROWS=1`. Warm instructions -1.8% to -4.5% on pop_059, pop_014, pop_009, pop_021, pop_045 and -11% on pop_010; time 1.1% to 2.1% faster on the four losers (bar 5% missed) and 6.6% on pop_010, never slower. The scan is 1.5% to 2.8% of the solve on the losers; the multiplier part of `rank1_inner` (6% to 9% with the scan) cannot be dropped bit-identically. See `bench/results/mplcp_sat_fast.md`.

### Time profile of mplcp against the other solvers (profile report)

Measured, no code change. The region build bounds the speedup: build-only instructions are 0.65 to 0.89 of the fastest complete solver's (pop_081 excepted, where every build is about 20% dearer). On rand_t8_x5_m20_s1 and pop_097 the non-build work costs 17 to 33 points of the winner's instructions, so search and build are levers of similar size. On the small POP losers search is about 22% of the instructions and setup about 2%. Report: `Report/rust migration report/profile/mplcp_profile.tex` (PDF copy `Report/rust migration report/mplcp time profile.pdf`).

### Masses problems against parametric_daqp and combinatorial (masses profile)

Measured, no code change. Against parametric_daqp the regions it does not find (mostly thin) account for the gap: estimates without them are 0.98, 1.05 and 0.97 on masses4_N3, masses5_N3 and masses4_N4 (one logged solve each). A thin build costs 2.2 to 2.4 times a region of radius 1e-4 to 1e-2. Against combinatorial, mplcp's builds win and its search loses; combinatorial returns 63 to 264 fewer regions. See `bench/results/mplcp_masses_profile.md`.

### Saturated-region LU sign path (satpath, rejected)

Rejected (code on tag `satpath-ee1e8a65`, not on main). The sign path for saturated regions gives identical region sets on 179 programs plus 50 walk variants, but is slower: median 1.056 over 32 problems (A/A 1.000), 1.043 with the circuit cache. Its signs are "certified or zero by rule". A lean table for nx <= 3 has a ceiling of 2.86% / 2.52% / 1.13% on pop_014 / pop_009 / pop_021, below the 5% bar, so it was not built. See `bench/results/mplcp_satpath.md`.

### Box-chain guard on the masses problems (masses-build)

The census column "other construction" of `mplcp` on masses5_N3 and masses4_N3 (54% to 59%) is the shared region builder, which took over (before guard-default) after the box chain's fallback guard fired (after 100 regions, fallbacks plus failed starts above 20% of the 2n box objectives; the figure of 25.4% on masses5_N3 is that count, while the 43% of its objectives answered by the engine is a different, larger count): 52.7% and 48.2% of the instructions (callgrind), 7.99 M instructions per region against 6.45 M for the chain. Never switching the chain off (`mplcp::set_guard_frac(f64::INFINITY)`, `RPOPT_GUARD_FRAC=inf` in the examples; **the default since guard-default**, 0.2 before) gives the same sorted active sets on the 163 gate problems and the 50 walk variants (a result of the gate, not a structural identity: the tie rows are facet rows the search reads) (`region_hash` identical on 159 of 163; the other 4 masses problems keep 8 to 245 more tie rows, none cutting by more than 1e-9) and paired times of 0.925 (masses4_N3), 0.946 (masses5_N3) and 0.916 (masses4_N4), A/A 0.999 to 1.004. The guard fired on 5 of the 163 problems, all masses. The default is now infinity: sorted active sets equal to the 0.2 run on the five problems with default tolerances, with `radius.abs=1e-6` (the chain's two tolerance expressions now have the shared builder's shape `tol * radius_u * (1 + |f|)`, equal at radius_u = 1), with `RPOPT_DEP_ROWS=1`, and for `mplcp_parallel` (single-threaded tasks); `region_hash` of the four masses problems changes (8 to 245 more tie rows), the 0.2 run keeps the old hashes bit for bit; test suite 220 passed, 0 failed, 8 ignored; mplcp against `combinatorial` on masses5_N3 1.002 and masses4_N3 0.994 (paired, A/A 0.997 and 1.002), replacing the estimates 1.02 and 0.97; an earlier measurement (`bench/results/mplcp_box_chain_certify.md`) had the opposite sign for a later-firing guard on masses5_N3 (1.019 against 0.993), before the chain's loop and certification costs changed. Details: `bench/results/mplcp_masses_build.md`, `docs/review/changes/masses-build.md`.

### Box chain on thin regions (chain-thin, on by default)

On regions of radius below 1e-6 the box chain (`boxlp::box_chain_cut`) gave up often: 10.5 engine LPs per thin build on masses5_N3 against 0.84 on normal ones, about half from failed starts (fewer than n independent tight rows at the engine optimum) and half from fallbacks, 43% to 60% of which were the gap cap of `certify` (`g <= 1e-6 (1 + |x_k|)`), g being 4 to 100 times the cap. `MPLCP_CHAIN_THIN` (bits, read once, default 2): bit 2 accepts the bound with g capped by the outer gap (sound: the outer box contains the polytope, so min(g, outer gap) is a valid gap, and a larger g only weakens the screening); bit 1 completes a basis of fewer than n tight rows from the engine multipliers and the smallest slacks; bit 4 starts the engine LP at the previous point. `MPLCP_CHAIN_THIN=0` restores main exactly. Per thin build, engine LPs on masses5_N3 / masses4_N4 / masses4_N3: 10.5 / 11.5 / 10.6 (0), 7.3 / 5.7 / 5.3 (2), 6.9 / 5.3 / 4.8 (3), 11.2 / 12.1 / 11.5 (4 alone). Region sets identical on 163 programs and 50 walk variants (settings 2 and 3), zero genuine drops in the `box118_diag` row audit. Release timings against main (paired 1-CPU tasks, A/A 0.994 to 1.008): setting 2 masses4_N3 0.896, masses5_N3 0.926; setting 3 (first array) masses4_N4 0.916, masses4_N3 0.904, masses3_N4 0.938, masses5_N3 0.951; setting 3 does not beat 2 on masses and costs rand_t8 time (bit 1's own work), so 2 is the default; pop_009, pop_014 and pop_097 are unchanged. The box-chain guard no longer fires on masses4_N3 with the repair (its test sets `MPLCP_CHAIN_THIN=0`). `bench/results/mplcp_chain_thin.md`; review `docs/review/reviews/chain-thin.md`.

### Smaller per-row LPs in the LP-path builder (rowlp-p1, on by default)

In `mplcp`'s LP-path region builder (6 or more parameters) each per-row LP now gets the live rows minus the rows already shown tight nowhere on the region (rejected by the box chain, or an earlier decided "does not bind" of the same build), for builds with at least 40 live rows (`MPLCP_ROWLP_MIN`); `MPLCP_ROWLP=0` restores the previous path exactly. Row-LP instructions fall to 0.72 of the full ones on the median of 18 losers; time 0.889 (masses4_N4), 0.938 (masses4_N3), 0.931 (pop_005), 0.941 (pop_097), 0.972 (pop_061), each p = 0.001 in 11 paired alternations, neutral elsewhere. Differences on the gate set are confined to thin `masses` regions (radius 5e-9 to 8e-7): no lost set is both uncovered by the new solution and returned by the QP at its Chebyshev centre, four sets are gained whose QP active set agrees; whether the covering regions of the lost sets carry the QP's x is reported in the write-up. The box-point start (`MPLCP_ROWLP=3`) loses QP-confirmed regions and stays off. `bench/results/mplcp_rowlp_p1.md`.

## How it is fast

<details>
<summary>Exact shortcuts and low-level optimizations (click to expand)</summary>

The algorithms visit the same active sets as PPOPT, but answer most of PPOPT's LP questions without solving an LP:

- **Feasibility witnesses (combinatorial).** A feasible point of a set S that also makes the new constraint
  tight proves the child S ∪ {k} feasible. Each set carries up to 8 such points. This skips 42% to 80% of the
  feasibility LPs.
- **Multiplier rows first.** The region test first checks only λ(θ) ≥ 0 plus the parameter box. That alone rejects
  87% to 99.9% of combinatorial candidates before the full region is built.
- **Rank for free.** A well-conditioned Cholesky factor of the Schur complement A Q⁻¹ A' certifies full rank.
  Supersets of a known set get a bordered (incremental) update instead of a new factorization.
- **Region rows.** Bounding-box and projection tests decide most redundancy questions, which halves those LPs.
  LPs are warm-started from a known point by an exact change of origin.
- **Shared KKT work.** The control law, the rows and the feasible point are computed once per candidate. The QP
  Hessian factorization is cached per program.
- **LP solver.** Allocation-free dense dual simplex. A revised, const-generic path handles up to 16 variables, and a
  fixed-size path handles up to 4. Answers are verified on the original rows, with sparse Farkas certificates.
  The revised path gives up on an objective plateau after K = 1000 iterations without a drop of 1e-9 (relative) and
  hands the LP to the tableau; if the tableau then ends undecided, the revised path is run again without the rule, as
  on main (`RPOPT_LPSTALL=<K>`, 0 = off; branch `lp-stall`). Region sets equal main on 377 of 377 runs and 50 of 50 walk
  variants (6 runs differ in facet-row count and row hash); 3.5% to 6.9% on masses4_N4, masses5_N3 and masses5inf_N2
  (`bench/results/lp_stall.md`).
- **Region construction without redundancy LPs.** The parameter box is tightened by interval propagation and
  clipped exactly against the region's rows, so almost every row is settled as redundant or as a facet without an
  LP (masses2_N6: 21,632 redundancy LPs became 8).
- **Facet skipping in `geometric`.** A facet whose neighbour across it is already known is not stepped over: no
  centre LP and no step QP.
- **Lexicographic pivoting (`mplp_lex`).** The ε identity block of the lexicographic rows is implicit, compared
  only on exact ties, and the basis inverse is updated by rank-1 steps with a periodic refactorization. That
  removed the per-pivot dense rebuild that took 98% of the time (diinf_N10: 16.8 s to 84 ms).
- **mp-LCP tableau (`mplcp`).** Child tableaux are written in one pass, one stored block is reconstructed on demand
  with the same arithmetic, regions are kept by index, and waves go to rayon only when their estimated serial cost
  is at least 20 µs.
- **Degenerate vertices.** When enumerating candidate bases at a degenerate vertex would exceed 1,000 bases, one
  LP over the multiplier polyhedron picks the canonical basis.
- **Data layout.** Active sets are bitmasks, hashing is Fx (with the high bits rotated into the bucket index),
  kernels are specialized for the parameter dimension, counters are padded to separate cache lines, and builds use
  mimalloc, fat LTO and `target-cpu=native`.

`src/stats.rs` still counts every LP, QP and rank test PPOPT would make. The benchmark reports these
"PPOPT-equivalent" counts next to the times.

</details>

## Tolerances

Five groups of tolerances of the region builders and of mplcp are solve parameters. Each group is a `Tol { abs, rel }`; its principal threshold is
`T = max(abs, rel x scale)`, and the group's other cutoffs are fixed multiples of `T` (a cutoff `c` in the code is `c x T / abs_default`).
The default is `abs` = the constant PPOPT-era code used and `rel = 0`: every cutoff is then exactly the old constant and the results are bit-identical to a build without the parameters.

| group | what it judges | unit of `rel` (`scale`) | `abs` default |
|---|---|---|---|
| `pre` | preprocessing (#101): a row moves to the parameter side when the norm of `[A_i, -F_i]` (pass 0) or `A_i` (pass 1) is at most `T` | pass 0: `abs(b_i)`; pass 1: `norm([A_i, F_i])` | 1e-6 |
| `zero` | zero rows of a region's inequalities (entries at most `T`) and the cuts on their rhs (`T`, `100 T`) | per row class (multiplier, inactive-constraint, parameter rows), the median of `max(norm_inf(e_r) theta unit, abs(f_r))` over its nonzero rows | 1e-8 |
| `margin` | b-scaled margins of mplcp: `outside_centre` (cut `T`), `qp_agrees` and `tight_residual` (`1e-6 (u + abs(v))`, `u = T / 1e-9`) | median nonzero `abs(b_i)` | 1e-9 |
| `radius` | thin-region cuts: Chebyshev radius at most `T`, facet radii `T / 10`, full-dimension cuts, the offsets of the clip and of the facet-pair bound, and the row test, clip and LP flags of the shared builder (`mpqp_utils.rs`), so the group means the same in every solver | longest finite side of the Theta box | 1e-8 |
| `floor` | the scale of mplcp's ratio-cut tests: `ztol (abs + m)` for `rel = 0`, `ztol max(abs, rel m)` for `rel > 0` | `m = max abs(mu lambda)` of the pair | 1.0 |

Facet-pair's threshold is `FP_FRAC x` the effective `radius` threshold.

```rust
use rpopt::{MpProgram, MpqpAlgorithm, SolveOptions, Tol, Tolerances, solve_mpqp_with};
// per solve: zero, margin, radius and floor; pre acts when the program is built
let tol = Tolerances { zero: Tol::new(0.0, 1e-8), ..Default::default() };
let sol = solve_mpqp_with(&prog, MpqpAlgorithm::Mplcp, &SolveOptions { tolerances: Some(tol), ..Default::default() });
let prog = MpProgram::from_json_file_tol(path, true, tol)?;   // pre (and the others) from the start
```

The tolerances live in the `MpProgram` (read them with `prog.tolerances()`; the field is private so that the cached margin unit cannot go stale); `SolveOptions::tolerances` replaces `zero`, `margin`, `radius` and `floor` for one solve (`MpProgram::with_tolerances`; the returned `Solution` holds that per-solve copy, not the caller's program) and is checked by `Tolerances::validate()` (NaN, infinite and negative parts panic). The sub-programs that `solve_mpmilp_*` and `solve_mpmiqp_*` build inherit the parent's tolerances. **Breaking change:** `SolveOptions` gained the field `tolerances`, so a struct literal without `..Default::default()` no longer compiles; always write `SolveOptions { .., ..Default::default() }`. (`#[non_exhaustive]` is not added: the in-crate and example literals would break.) Entry points without `SolveOptions` (`solve_mpqp`, mpr, approx, DP) read the program's own tolerances.
Python: `MPQP_Program(..., tolerances={"pre": (abs, rel)})` and `solve_mpqp(prog, alg, tolerances={"zero": (0.0, 1e-8)})` (each value any sequence of two floats; a per-solve `pre` raises, since it acts when the program is built). The Python binding was only `cargo check`ed, never run or tested. The examples `region_hash`, `alg_time` and
`scale_variants` read `RPOPT_TOL="zero.abs=0,zero.rel=1e-8"` (or `relative`); the library reads no environment variable.

**What relative settings do** (task #129, `bench/results/scale_tol.md`). `abs = 0` with `rel` = the default constant (`Tolerances::relative()`) makes the tolerances follow the units of the data.
Against an absolute rule this is a trade: scale invariance against QP-confirmed thin regions lost at base scale.
- `zero` alone fixes an objective scaled by 1e-9 (pop_005 loses 16 sets, not 10,289), and at base scale loses QP-confirmed regions (masses4_N5 -43 of which 37 confirmed, masses5_N4 -50/39) and is not invariant to a single row scaled by 1e6.
- `radius` follows a Theta scaling, but at base scale it cuts genuine thin regions when a Theta side is 1e2 to 1e3 (masses3_N6 -1226 with 1097 genuine).
- `pre` keeps rows that PPOPT moves to the parameter side and so changes the program on masses4 and masses5; `margin` only adds unconfirmed sets; `floor` changes nothing measured.
No setting is both base-identical and scale-invariant, so the default stays absolute.

**Not yet exposed** (numerics audit B6): the tableau tolerances (`ZTOL`, `PTOL`, pivot-measure bands), the Lemke tolerances and the lexicographic column units of mplcp, and mplp_lex's own tolerances; also the 1e-8 zero-row tests on the sub-programs of mpMILP and mpMIQP (`mpmilp_bb.rs`, `mpmiqp.rs`), `is_full_dimensional` and `critical_region.rs` (no program in scope), and the census and diagnostic counters of mplcp. `Tolerances::parse` applies `relative` over everything set before it, so write it first. A zero scale (a row with `b_i = 0` in pass 0 of `pre`) counts as 1, so `rel` then acts as an absolute cutoff.
They are why an objective scaled by 1e-6 and all rows scaled by 1e6 are still not invariant with every exposed group relative.

## Presolve

Steps that run when a program is built, after the constructor's own processing (`base_processing`: equality rows first, zero rows moved to `A_t`, row scaling, duplicate merge, and PPOPT's `process_constraints`) and before any solver sees the program. The options are a `Presolve` struct; the first step is **implied rows, on by default for every solver**.

```rust
use rpopt::{MpProgram, Presolve, Tolerances, SolveOptions, solve_mpqp_with, MpqpAlgorithm};
let prog = MpProgram::from_json_file(path)?;                       // Presolve::default(): implied rows removed
let off  = MpProgram::from_json_file_pre(path, true, Tolerances::default(), Presolve::off())?;   // as before the option
let rem  = prog.removal().unwrap();     // removed rows with certificates, kept-to-label map, undecided, uncertified, guarded, box R, seconds
println!("{} rows removed, largest bound {:e}", rem.removed.len(), rem.largest_bound());
let sol  = solve_mpqp_with(&prog, MpqpAlgorithm::Mplcp, &SolveOptions { presolve: Some(Presolve::off()), ..Default::default() }); // this solve on the rows before the removal
```

| field | default | meaning |
|---|---|---|
| `implied_rows` | true | remove the rows of `A x <= b + F theta` that other rows of the (x, theta) polytope imply (equality rows are never removed; implied rows of `A_t` are kept) |
| `implied_eps` | 1e-8 | margin of the test: row k is tested against `b_k + implied_eps (1 + abs(b_k))` |
| `bound_guard` | 1e-8 | a certified row whose composed bound (its largest possible violation inside the Farkas box, `n resid R + max(0, gap) + round`) exceeds `bound_guard (1 + abs(b_k))` is kept; `INFINITY` turns the guard off |

A row goes only when its feasibility LP ends `Infeasible` and the certificate found by the dual LP verifies in plain arithmetic (residual at most 1e-9, gap at most the margin); an undecided or uncertified row stays and is counted. The presolve runs only for programs built with `post_process` (all public constructors; not the raw ones used by tests, and not the sub-programs of mpMILP and mpMIQP, which are built with `Presolve::off()`).

**Labels.** Every solver reports `active_set`, `lambda_set` and `regular_set` in the numbering of the program *before* the removal, which is the numbering the program had without the option (the rows after twin merging and `process_constraints`, as in earlier versions); removed rows never appear. The reduced program is what `prog.a` holds, so `prog.a[label]` is wrong for a label above the first removed row: use `prog.removal().kept` (row of the program to label), `prog.full_rows()` (the rows before the removal) or `prog.without_presolve()`. The mapping is made once at the end of each solver (`MpProgram::relabel_regions`), in the way mplcp already maps its twin dedupe back to the lowest-index row of a group; `regular_set.0` is recomputed for the full list of inactive rows and `c`, `d` keep one row per active constraint. A reduced run and an unreduced run of the same problem differ as follows: a region whose tight set contained a removed row `k` is reported without `k` (label rule: `S' = (S minus removed) union supp(lambda_k)`, `bench/presolve_default/compare_pd.py`).

**What it changes.** Beyond the label sets, the output of a solver can change where the tight rows are dependent (see the dep-rows section): see `bench/results/presolve_default.md` for the counts per solver. Python: `MPQP_Program(..., presolve={"implied_rows": False})`, `solve_mpqp(prog, alg, presolve={...})`, `prog.removed_rows()`, `prog.kept_rows()`, `prog.removal_stats()` (the Python binding was only `cargo check`ed, never run). The benchmark examples read `RPOPT_DEP_ROWS=0` (off; `1` or unset: on), `RPOPT_DEP_EPS` and `RPOPT_DEP_GUARD`; the library reads no environment variable.

**Saved solutions.** A binary or JSON solution saved from a program with removed rows (format v2) stores the label map (`kept`, `rows_before`), so `verify_solution`, `relabel_regions` and `lowrank::compress` work on the loaded solution; a v1 file loads with the identity map. The loaded program is the reduced one: it has no removed rows (`full_rows()` is `None`, and in Python `A_full`, `b_full`, `F_full` raise `ValueError`), and it does not claim the presolve. `MpProgram::to_labels` and `from_labels` convert between the rows of the program and the labels.

**Cost.** Added construction cost of the two-stage test (one LP per inequality row of A first, the equality and sequential LPs only for rows that might be implied), constructor on against off, median of 9 alternating loads, 157 of the 163 benchmark programs (`bench/results/presolve_default2.md`): on the 60 programs with removals the median is 0.23 ms and the mean 0.42 ms (largest 3.6 ms on di_N30; the sequential form of fa99d0b3: 0.18, 0.31, 2.5 ms), a median of 3.3% of the mplcp solve and above 10% of it on 13 programs, whose solves take 0.01 to 4 ms. On the 97 programs without a removable row the cost is 0.024 ms at the median (sequential form 0.080 ms). End to end (solve plus construction, mplcp on / off, paired) the median is 1.081 on the 60 programs with removals and 1.004 on 20 programs without; so the two-stage form did not bring the cost on the programs with removals to near zero, it removed it from the programs without. Taking the certificate multipliers from the duals of the n-variable LP `max a_k z` instead of the dense certificate LP (dense form kept as the fallback) cuts that cost on the programs with removals to 0.53 of main's, measured paired in one process (`presolve_cost`, 157 programs, 60 with removals): median 0.248 ms to 0.105 ms, mean 0.432 to 0.248 ms, largest 3.78 to 3.16 ms (di_N30). The 0.23 ms median and 3.6 ms largest above are from the `presolve_default2` run (a different task and node); the cross-task rerun of main in `presolve_cut` gave 0.226 ms and 3.87 ms. On the gate the removed rows and the solved sets were unchanged, and all 174 removals took the dual path; the equality of the removed sets is an empirical result of the gate, not true by construction (`bench/results/presolve_cut.md`).

**Reading the standing.** "mplcp at or below 1 against the best other solver on 47 of 60 problems, 45 counting the solve only" (`presolve_default.md` section 4) is not an effect of the added time: adding the same time to both sides of a ratio moves it toward 1 and cannot carry it across 1. The two counts differ because the median of per-task ratios and the choice of the best other solver differ between the two columns.

## Differences from PPOPT

<details>
<summary>Deliberate differences and bugs fixed while porting (click to expand)</summary>

Deliberate:

- **Skipped `check_optimality` LP.** PPOPT's combinatorial algorithm runs it before building each region; under
  LICQ its answer equals the region's nonemptiness, which region construction already checks.
- **Combinatorial graph visit order.** PPOPT pops candidates from a Python set, in hash order. RPOPT uses breadth
  first, which finds the large regions early; the explored set is the same.
- **Overlap flag.** `Solution.is_overlapping` is set only for mpLPs and non-convex mpQPs. PPOPT sets it for every
  mpQP.
- **Equality rows.** `get_independent_rows` keeps the last equality row when it is independent.
- **Dual signs.** Duals use the standard sign convention (Qx + c + A'λ = 0, λ ≥ 0).
- **Point location tolerance.** 1e-9 instead of PPOPT's 1e-5, shared by `Solution` and every locator (see
  [Point location](#point-location)); set `point_location_tolerance = 1e-5` for PPOPT's behaviour.

Bugs found and fixed while porting:

- **Facet stepping on degenerate problems** (PPOPT's version and the original port) can leave holes: 16% of the
  parameter set on a 3D degenerate vertex, and no regions at all on another case. There were three causes:
  - zero-width facets are skipped;
  - a degenerate step point picks an arbitrary basis;
  - a facet with several neighbours is stepped across only once.
  RPOPT picks a canonical basis at degenerate points and completes suspect facets (Spjøtvold et al. 2006). Results
  on non-degenerate problems are unchanged.
- **Zero regions from a dependent start.** `mplcp` and `geometric` returned no regions on five POP problems
  (`pop_001`, `pop_019`, `pop_031`, `pop_052`, `pop_071`) because the sampled start active set had linearly
  dependent rows (duplicate bounds binding together), so it had no multiplier law. The start now requires full row
  rank and falls back to a canonical basis (`degenerate_start`, now also used by `mplcp`).
- **Overlapping regions from `mplcp` on degenerate programs.** After that fix `mplcp` returned the same parameter
  set twice on `pop_001`, `pop_019` and `pop_031` (index sets that differ in which of several dependent rows is
  active, for example rows 4 and 23 of `pop_001`), because a basis with an identically vanishing multiplier or slack
  is lexico-infeasible and the fallback start (and, in `pop_001`, a facet pivot) can land on one. `mplcp` now
  replaces a lexico-infeasible start by the lexicographic Lemke basis at the start region's Chebyshev center
  (`lex_feasible_start`). A lexico-infeasible region found by a facet pivot was first dropped by an end filter
  (`drop_lex_infeasible`); the filter is gone since the Case-2 fix below.
- **No start region above 15 parameters.** On `masses8_N2` (16 parameters, `bench/problems_highdim`) every solver
  that walks from a start region (`mplcp`, `graph`, `geometric`, `combinatorial_graph`, `parametric_daqp`) returned no
  regions; only the enumeration solvers found the 394. There were two causes:
  - the feasible-space Chebyshev LP stopped at a point violating one row by 1.1e-8, which the simplex's 1e-9 check
    rejected;
  - the start samplers drew from the cube around the centre, which at 16 parameters lies almost entirely outside
    the feasible set.

  That one LP now falls back to Clarabel, and the samplers fall back to the centre and to points in the Chebyshev
  ball. Both run only where the old code found nothing, so problems that already worked are unchanged.
- **Case-2 sign test of `mplcp` (`pivot_facet`).** The lexico-inequality Γ = a_l row_j − a_j row_l scales with
  a_l a_j, which is 1e-20 for rows with a near the pivot tolerance 1e-10, so the absolute zero tolerance read both
  twins (rows 4 and 23 of `pop_001`) as "zero, so nonnegative" and accepted both. The test now uses the scale-free
  row_j/a_j − row_l/a_l with tolerances relative to its largest entry, and `in_z` uses the same relative tolerance
  as the zero-row test of `adjacent` (it could differ, which sent Case 2 a finite step off the facet). With the end
  filter removed `pop_001` gives 3529 regions (main 3535: six were twins of existing regions), 0 lexico-infeasible
  regions on 135 problems, and the serial solve is 1.04x faster in the median (1.45x on `masses3_N4`, 1.58x on
  `pop_001`). The `depth > 6` guard fired on `pop_005`, `masses4_N3`, `masses3_N4`,
  `masses5_N2` and `masses3_N3`; phase 3 replaced it (see the `mplcp` row). Two more defects of `mplcp` that were
  also on main, found with the same tools, are described next. Details:
  `bench/results/mplcp_case2_tolerance.md`.
- **`mplcp` lost regions when the Case-2 walk met a dependent pair (`pop_081`).** `pivot_facet` returned when no row
  decreased in the entering variable before testing "α rises, so the entering variable replaces α", which is the
  neighbour. With parallel duplicate rows (pop_081: one variable) two of four regions were never found and 3070 of
  4000 feasible samples lay in no region. The test now comes first; pop_081 returns 4 regions and covers all samples.
- **Stray overlapping regions from singular bases (`pop_005`, `pop_007`, `pop_011`).** The Case-2 walk pivoted on a
  candidate row with a = 1.6e-10 in a row of magnitude 4e3 (rounding noise above the absolute pivot tolerance) and
  returned a basis with two parallel rows active, whose tableau law (multipliers of 1e13) gave a region of radius
  0.6 that overlapped the true regions (up to 3% of the feasible parameters inside two regions). A candidate region is
  now rejected when its own law does not make its active constraints tight (relative residual above 1e-3; legitimate
  regions stay below 2e-5, strays are above 0.1). A relative pivot tolerance was tried instead and rejected: it
  also drops real regions of radius 1e-8 to 1e-6. On 135 problems: samples inside two regions 212 to 0, samples in no
  region 3070 to 0, lexico-infeasible regions 0. With the strays gone the facet certificate (mode 3, 2 to 6
  parameters) returns the same regions as without it on 27 standard and census problems.
  `bench/results/mplcp_stray_regions.md`.
- **Dense LP on larger problems.** It reported false infeasibility (from 48 variables up) because the anti-cycling
  rule switched on too early. This is fixed: decisions now match Clarabel up to 192 variables.
- **Genuine regions dropped by the region builder's Chebyshev LP.** On `masses8inf_N1` (16 parameters) every exact
  solver except `graph` returned 59 regions and left 17 of 2,000 sampled parameters uncovered. The missing region
  (basis 30, 48, 49) is genuine: in exact arithmetic its multipliers are positive (smallest 0.707) and its radius
  is 1.60. Its Chebyshev LP in `gen_cr_from_kkt` (95 rows, 17 variables) returned no solution warm or cold, but
  solved once any one of 40 rows was removed or the right-hand side was relaxed by 1e-9. After a failure the
  builder now retries cold, then with the rows reversed, then with the right-hand side relaxed by 1e-9; the
  retries run only after a failure. `masses8inf_N1` now gives 60 regions and no gaps for every solver.
  `masses5inf_N2`, `masses6one_N1` (now 32,767 = 2^15 - 1) and `masses7one_N1` gain 1, 4 and 34 regions, and
  `geometric` on `sys3x2inf_N3` gains 9. Hashes are unchanged on the other 44 mpLPs and on 5 mpQPs for `mplcp`,
  `graph` and `geometric`. The dense LP's fragility above 16 variables remains; this works around it
  (`bench/results/mplp_lex_14_16_params.md`).
- **Parameter bounding box.** When constraint processing drops parameter bounds as redundant, the box now falls
  back to the feasible parameter set.
- **Graph solvers on degenerate mpLPs.** The pruning list blocked the one-pivot step to a neighbouring basis, and
  the search never left lower-dimensional optimal bases. PPOPT's graph solver leaves 10% to 24% of the parameter
  set uncovered on several of the mpLP benchmarks. RPOPT generates the pivot swaps directly and finishes with a
  facet-completion pass, so the partition is gap-free.
- **Large, badly scaled problems.** Three RPOPT defects found by diffing the algorithms' partitions on the large suite:
  `mplcp` tested facet rows for zero with an absolute tolerance and missed regions when the rows were large (2 real
  regions on pop_006); `combinatorial_graph` kept noise slivers and two rank-deficient regions reached through its
  incremental update; and redundancy removal could drop both rows of a near-duplicate pair. All three are fixed. The
  remaining differences between algorithms on these problems are thin regions (Chebyshev radius below 1e-6).
- **Point location at boundaries.** PPOPT returns the first region within its tolerance, or the lowest objective
  among those regions for overlapping solutions. Near a facet, that can be a neighbour whose law, extended past
  its boundary, is infeasible and looks better than the optimum. RPOPT prefers a region that contains the
  parameter strictly.

Not ported: the symbolic modeler (`mpmodel`), the code generators in `upop`, and PPOPT's 1D overlap reduction for
mpMILP. Problems are given as matrices or as JSON (see `bench/mpc_problems.py`).

</details>

## Development

Builds and test runs on the Negishi cluster (measurements in `bench/results/build_speed.md`):

- **Profiles.** `release` (fat LTO) is for headline timings, standings and merge decisions. `gate` (no LTO, incremental) is
  for tests and every untimed check; Rust does not reorder float arithmetic, so results do not depend on LTO. `ab` (thin
  LTO, 16 codegen units, incremental) screens A/B timing: build both source versions with `ab` and compare. The roughly 4%
  absolute slowdown (1.02 to 1.07 on three problems) cancels in the ratio, which agreed with `release` to within 1 point
  on three problems (A/A 0.995 to 1.002). Effects below about 2% need `release`.
- **Cached builds.** `bench/buildtools/build_cached.sh <abs-src-dir> <profile> <features|-> <example>...` (copy at
  `~/rpopt/ci/build_cached.sh` on Negishi, run inside an sbatch job; `build_job.sbatch` is the wrapper) checks the binary
  cache, and otherwise extracts a snapshot of the compiled dependencies and builds only the `rpopt` crate and the requested
  examples in a private node-local directory, keeping `-C target-cpu=native` from `.cargo/config.toml`. After a one-line
  change gate and ab rebuild in 23 to 32 s (56 to 67 s cold); release takes about 133 s (fat LTO of every example, no
  incremental state). Examples that use `env!("CARGO_MANIFEST_DIR")` (`io_bench`, `dp_bench`, `pl_*_bench`) cannot find
  `bench/` from a cached binary: run them from a checkout with plain cargo.
- **Usage rule.**
  1. Build only through `sbatch ~/rpopt/ci/build_job.sbatch <abs-src> <profile> <features|-> <examples>`: absolute paths,
     your own `-J` name.
  2. `gate` for tests and untimed checks; `ab` to screen A/B timing, both sides from the same script and profile.
  3. Any number that is reported, merged on, or under 5%: confirm with `release`, with an A/A pair.
  4. Never compare a `build_cached` binary with one built another way; if in doubt compare md5 and flags
     (`objdump -d <bin> | grep -c ymm`, in a job: tens of thousands means `target-cpu=native`).
  5. If a result looks odd, rebuild with `BC_NO_SNAPSHOT=1` before trusting it.

## Project layout

<details>
<summary>Source tree (click to expand)</summary>

```
src/
  program.rs            MpProgram: problem data, PPOPT's constraint processing, KKT caches
  algorithms/           mpQP/mpLP solvers (mod.rs: PPOPT's algorithms), one file per added method,
                        mpmiqp.rs / mpmilp_bb.rs / mpmiqp_exact.rs (mixed integer), incremental.rs
                        (bordered KKT updates)
  mpqp_utils.rs         critical region construction (PPOPT's gen_cr_from_active_set and shortcuts)
  solver/               LP (lp_core dense dual simplex, lp_rev revised, lp_small fixed size), QP
                        (Goldfarb-Idnani), MILP/MIQP branch and bound, sparse LP via Clarabel
  point_location/       all locators, PartitionGeometry (facets, adjacency)
  event_triggered.rs    on-demand (event-triggered) region cache with streams, eviction and miss policies
  solution.rs, critical_region.rs, solution_io.rs, io.rs   results and binary/JSON persistence
  mpc.rs, problem_generator.rs, reduction/lowrank/trimming  MPC models, test problems, extras
  bin/ppopt_bench.rs    the benchmark and correctness harness
examples/               profiling, LP replay, coverage, I/O, DP, MPR, approximation and sequence benchmarks
tests/                  integration tests: all/ (one module per method or feature, one binary) and two
                        separate binaries that flip a process-wide switch
bench/                  problem generators (problems: mpQP MPC, problems_lp: mpLP MPC, problems_large,
                        problems_highdim: mpQP at 12 to 16 parameters),
                        PPOPT runner, comparison scripts, results (see bench/README.md)
python/                 rpopt-py, the PPOPT-compatible Python bindings
docs/                   technical-report (algorithms, speed techniques, benchmarks, results) and
                        mplcp-report (why pLCP pivoting is fast, and why recent surveys omit it)
verification/lean/      Lean 4 proofs of the mplcp and mplp_lex mathematics (status table in its README)
```

</details>

## References

<details>
<summary>Papers behind the algorithms (click to expand)</summary>

Algorithms (DOIs):
- Gupta, Bhartiya, Nataraj, Automatica 47(9), 2011, 10.1016/j.automatica.2011.06.019
- Spjøtvold et al., Automatica 42(12), 2006, 10.1016/j.automatica.2006.06.026
- Arnström, Axehill, IEEE CDC 2024, 10.1109/cdc56724.2024.10886132
- Arnström, Bemporad, Axehill (DAQP), IEEE TAC 67(8), 2022, 10.1109/TAC.2022.3176430
- Ahmadi-Moshkenani, Johansen, Olaru, IEEE TAC 63(10), 2018, 10.1109/TAC.2018.2791479
- Jones, Morari, IEEE CDC 2006, 10.1109/CDC.2006.377797
- Herceg, Jones, Kvasnica, Morari, Automatica 62, 2015, 10.1016/j.automatica.2015.09.019
- Jones, Kerrigan, Maciejowski, Automatica 43(10), 2007, 10.1016/j.automatica.2007.03.008
- Mitze, Mönnigmann, Automatica 2020, 10.1016/j.automatica.2020.109132
- Falsone, Bianchi, Prandini, Automatica 2026, 10.1016/j.automatica.2026.112873
- Bemporad, Filippi, JOTA 2003, 10.1023/A:1023696221899
- Hou, You, arXiv 2412.11098
- Nielsen, Axehill, IEEE CDC 2016, 10.1109/CDC.2016.7798819
- Dua, Pistikopoulos, Ann. Oper. Res. 99, 2000, 10.1023/A:1019241000636
- Oberdieck, Wittmann-Hohlbein, Pistikopoulos, J. Global Optim. 59, 2014, 10.1007/s10898-014-0143-9

Point location:
- Tøndel, Johansen, Bemporad, Automatica 39(5), 2003
- Bayat, Johansen, Jalali, Automatica 47(3), 2011
- Wang, Jones, Maciejowski, ECC 2007, 10.23919/ECC.2007.7068623
- Herceg, Mariéthoz, Morari, ECC 2013, 10.23919/ECC.2013.6669667
- Braniff, Tian, arXiv 2505.07054

</details>

## License

MIT, see [LICENSE](LICENSE). RPOPT is a port of PPOPT (MIT License, Copyright (c) 2021 Dustin Kenefake,
Efstratios N. Pistikopoulos), whose notice is reproduced in the license file.
