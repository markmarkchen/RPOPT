# qr-stage2a: mplcp pivot decisions from a QR factorization of the active rows (switch, default off)

Branch `qr-stage2a`, gated on main `c83ce3d` with code commit `93dc1b9`; rebased afterwards onto main `d9d8382` (code commit `c7361d8`; conflicts only in the three `Plcp` literals that gained `tu` and `tfl`; `cargo check` passes for all feature sets). Re-gate after the rebase (head `5a7222c`, switch off): `region_hash` hash and sorted sets identical to main `d9d8382` on 157 of 157. Results: `bench/results/mplcp_qr_stage2a.md`. MAP rows touched: the `Basis` paragraph (new QR paragraph) and the switch table.
Plan: `~/.claude/plans/pure-greeting-heron.md`, stage 2, step 1. Spike: `bench/results/mplcp_qr_stage0.md`; stage 1: `docs/review/changes/qr-stage1.md`.

## 1. Purpose

The Gram tableau squares the conditioning of the active rows: a structural zero pivot reads 1e-6 to 1e-4 on the masses problems, and main repairs it by calling the data route (`refined_dependency`: an equilibrated KKT-style solve
per decision) in the gap band and by retrying every reason-5 refusal of the first rank-1 pass through the layer. This step takes the two pivot decisions from a thin QR factorization of the active rows, which reads the same
structural zero at about eps^2:

- **Case 1 of `adjacent`:** toggle or not, from rho = |r_c|^2 / |b_c|^2, r_c = (I - Q_A Q_A') b_c, with the data route's thresholds `RHO_ZERO` = 1e-19 and `RHO_NONZERO` = 1e-18;
- **the rank-1 gate of `rank1_inner`:** the structural zero from the same rho, and the dependency multipliers mu = R_A^-1 Q_A' b_c.

Laws, rows, children (the `Tab` pivots) and the walk stay on the tableau; they are steps 2 to 4 of stage 2.

## 2. Design

### 2.1 Where the QR lives

- `src/algorithms/mplcp_qr.rs` (new): `QrData` (rows b_i = L^-1 a_i with Q = L L', their squared norms, u = L^-1 [c | H], [b | F]; formed once per program), `QrBasis` (thin QR of B_A': `add_row` = classical Gram-Schmidt with one
  reorthogonalization, `drop_row` = Givens, `residual`, `residual_into`, `mu`, `law`, `slack_law`), and `QrState` (`Arc<QrData>` + `QrBasis`; `toggle(var)` is the principal pivot of a row variable: a slack enters = `add_row`, a multiplier leaves =
  `drop_row`; `rho`, `dependency_rows`).
- `Plcp::qrd: Option<Arc<QrData>>`, formed in `Plcp::new` only when the switch is on and the program has no equality rows (`None` for `lp_plcp`, `permuted`, mpLPs). The Cholesky of Q is `linalg::Cholesky` of `Plcp::kq`.
  **Programs with equality rows keep the tableau path** (their `arows` are empty, so there is no QR data and no data route either); Stage 2 step 3 puts equality rows into the QR.
- `Tab::qr: Option<Box<QrState>>`: the basis of the z-basic rows beside the tableau. `None` with the switch off, for equality-row programs, for the walk's work tableau (`with_shape`, `fill_from`), and after a refused update.

### 2.2 Children

- `tableau_for` (root, `rebuild_dropped`, REFACTOR rebuilds): the tableau is factored as before (`tableau_for_gram`), then `QrState::from_rows` adds the z rows in order.
- `principal_child(r, c)` and `pivot_here(r, c)` (the lazy child of a shared parent and the last holder's in-place pivot): the child's QR is the parent's plus one `toggle` of the row variable `row_var[r]` (read before the pivot), through `Tab::qr_toggled`; both paths
  agree (unit test `tableau_qr_follows_principal_pivots`). The walk's non-principal pivots work on a work tableau without QR.
- A `toggle` that would add a row dependent on the active rows (residual below `DEP_TOL` = 1e-12 of its norm) is refused: the child has `qr = None` and decides from the data route, as with the switch off (counter `data_fallback`, 0 in the gate).

### 2.3 Send + Sync

`QrData` and `QrBasis` are plain `Vec<f64>`/`Vec<usize>`, and `QrState` adds an `Arc`: no `RefCell`, `Cell` or lazy cache in the basis. The decision calls use a thread-local scratch (`SCRATCH` in `mplcp_qr.rs`: the residual and the projection
coefficients), which lives outside the factors, so `mplcp_parallel` can share `&Plcp` and move `Tab`s between threads (compiles; the parallel path is not run, serial focus).

### 2.4 The decisions

**Case 1 (`adjacent`).** With `tab.qr` present the single-vanishing-row decision is `decide::dependency` (the layer's decision, normally off by `PARTS` bit 0; a region with a QR basis always takes it), which calls `decide::dependency_qr`:

1. a pivot part above the floor (1e-3) that clears the health probe of its row is nonzero by the tableau, as before (the cheap proof; counter `cheap_tableau_nonzero`);
2. otherwise rho = |r_c|^2 / |b_c|^2 from the factors: `<= RHO_ZERO` structural zero, `>= RHO_NONZERO` nonzero, between undecided (the walk). The full pivot measure (an O(n) column read) is not formed: every slack entry of the pivot column is
   b_i . r_c, at most |r_c| |b_i|, so it cannot exceed sqrt(rho) in exact arithmetic.

`Dep.path` is `Data` for a decision taken from the factors (Case 1 then hands over the basis only and the child is factored, as for a data-route decision), `Dep.qr` marks it. The class is all Case 1 reads. The O(n) local error of the old `blocked` test is formed
only when another row vanishes too.

**Rank-1 gate (`rank1_inner`).** A third branch of the decision block, after the layer branch and before main's pivot-measure branch: with `tab.qr` present (and a data route, `refine`, `PIVDD_ON`) rho and mu come from `QrState::dependency_rows` for every call, in
place of main's tableau measure and its data-route solve of the gap band. A zero is then a *forced* call exactly as a pivot the rows decided is in main (`forced`, `first_dep = (mu, rho)`): the multipliers are the QR's (`mu_ref`), the tableau symmetry test (reason 5) is not run
(it measures the tableau, not the decision), the laws are the tableau's (`law_row`), no KKT law is solved (that is the layer's `kl`, which on pop problems would cost 20 us per call: version v1). A nonzero or undecided rho is a refusal with code 3. The z-column check of row c (reason 4)
keeps main's bound, 1e-5 for the calls main would have decided from the rows and 1e-8 otherwise, which is `measure > MEASURE_ZERO`; the measure is formed only when an entry is above 1e-8. `rank1_case2` does not retry a QR region through the layer (it would repeat the decision).
With the switch off nothing changes: `tab.qr` is `None`, the first pass is main's.

Multiplier signs keep the data route's thresholds (`REFINED_ZERO`, `MU_NONZERO`, the band rule): mu is kappa^2-sensitive to the data and only its computation is more accurate.

## 3. Diff map

| where | change |
|---|---|
| `mplcp_qr.rs` (new, about 900 lines with tests) | `QrData`, `QrBasis`, `QrState`, scratch; 6 unit tests (the spike's 5 without the shadow machinery, plus `tableau_qr_follows_principal_pivots`) |
| `mplcp.rs` | `mod qr`; `QR_DECISIONS`, `set_qr_decisions`; `Plcp::qrd` (+ the three constructors); `Tab::qr` (+ the five literals); `qr_toggled`; `principal_child`, `pivot_here`; `len_bytes`, `heap_bytes`; `tableau_for` over `tableau_for_gram`; `adjacent` Case-1 `l1_dep` condition and the lazy `derr`; `rank1_inner` QR decision branch, `qr_decided`, lazy `zrelax`; `rank1_case2` `qr_first` (no retry); `R1_REFUSED`, `r1_refusals()`; `radius_split` timers in `rank1_inner` |
| `mplcp_decide.rs` | `Dep::qr`; `dependency_qr`; `QRC` counters, `qr_counts()`, `qr_note()`, lines in `report()`; `MPLCP_QR=1` in `env_init`; the data-route fallback counter in `dependency_rows` |
| `bprof.rs` | `qrcost_add`, `qrcost_get` (storage always, written only under `radius_split`) |
| `bench/qr_stage2a/` | build, sets, scale_variants, walk_scale, timing, counter, callgrind and test task scripts; manifests are generated by `mkman`-style scripts and live on the remote; analysis scripts `an_*.py` |

## 4. Why it is sound

- The pivot residual is the same quantity as the data route's rho: `refined_dependency` returns r' Q^-1 r / M_cc for r = a_c - sum mu_j a_j, which with b = L^-1 a is |b_c - B_A' mu|^2 / |b_c|^2, the squared relative distance from the span. The QR computes it as
  |(I - Q Q') b_c|^2 / |b_c|^2 with two orthogonalization passes (stage 0: structural zeros 1e-30 to 1e-38, nonzero minima equal to the data route's, 0 disagreements on 1.8 M decisions; the QR agrees with the data route at 1e-8 relative on the unit tests).
- mu = R^-1 Q' b_c solves B_A' mu = proj(b_c): the same normal equations without forming the Gram matrix (unit tests against `refined_dependency` and `kkt_lambda`).
- Thresholds, classes and the multiplier judgement are the data route's, so a decision changes only where the two rho values differ across a threshold. In the gate it changes none of the region sets on 156 of 157 problems and adds one stray to the 157th.
- A failure is visible: `data_fallback` counts every decision the data route still had to take with the switch on (0), `state_mismatch` every zero pivot of the rank-1 gate whose multipliers could not be formed from the QR active set (0).
- The old behaviour stays one switch away and bit-identical (157 of 157 hashes), including the first pass of `rank1_inner` and Case 1 of `adjacent`.

## 5. Gate (details and tables in the results file)

Remote work directory `/scratch/negishi/hsuhsing/qr-stage2a/` (deleted after the gate; text outputs archived in `~/rpopt/qr-stage2a-raw/raw.tgz`) (sources `src-main` = c83ce3d, `src-q2`; binaries `bin/`; outputs `out_sets`, `out_sv`, `out_ws`, `out_time`, `out_cnt`, `out_test`, `out_cg`; earlier versions v1 and v2 in `v1/` and `v2/`).

1. switch off: `region_hash` bit-identical on 157 of 157;
2. switch on: sorted sets identical on 156 of 157; `masses4_N5` gains `[0, 9, 25, 55, 58]` (QP at the centre: no solution, a stray); 0 sets lost;
3. variants: scale_variants 189 of 192 completed, 3 DNF: 180 identical, 7 improved, 2 worse (`pop_047` obj:1e-6 and allrows:1e6: 4 genuine sets lost that main keeps, where main already loses 70 and 90; `masses3_N6` and `masses4_N4` allrows:1e6 DNF as on main (B3, #129); `masses4_N4` obj:1e-9 not finished in 32 min with the switch on, cancelled by the coordinator); walk_scale 50: 47 identical, 2 improved, 1 worse;
4. timing (18 problems, paired, A/A): on/main median 1.016, geometric mean 1.016, off/main 1.002, A/A 0.999; callgrind +0.8% to +2.4% on four problems;
5. counters: data-route fallbacks 0, QR zero 1.1 M and nonzero 99 k on masses4_N5, undecided 0; the rank-1 member loops cost the same under both paths (they read law rows, not the basis) and are 13% to 15.5% of the solve on `rand_t8_x5_m20_s1` and `pop_021`, 3% to 4% on the masses problems;
6. tests: mplcp lib 18, QR 6, five integration binaries, all pass.

## 6. Risks

- Multipliers keep their kappa^2 sensitivity: the sign classes are the data route's thresholds applied to a more accurate mu, not a new rule.
- Every rank-1 call now asks the QR (main asked the tableau, and the data route only in the gap band): about 0.5 us per call; the remaining overhead is the QR child updates (clone, `add_row`, `drop_row` allocate) and the multiplier gather. 1% to 5% on small problems, 0.3% on masses4_N5.
- `pop_047` scaled variants lose 4 more genuine sets under the switch (obj:1e-6, allrows:1e6) than under main, where 70 to 90 are lost already (floors outside the decisions): to look at in step 2 when the laws come from the factors.
- A refused update (dependent added row) leaves the child on the data route; 0 in the gate. Equality-row programs use the tableau path.
- The QR adds about 8 n_x k bytes and one clone per child; the tableau, 8 n^2, is unchanged (step 1 does not retire it).
- Default stays off: the step is speed-neutral to 1% to 5% slower and changes no region set. The first benefits (facet-pair gap, A2 vanishing by provenance, tolerance bands) need the QR law of step 2.
