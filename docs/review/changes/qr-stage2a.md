# qr-stage2a: mplcp pivot decisions from a QR factorization of the active rows (switch, default off)

Branch `qr-stage2a` on main `c83ce3d`. Results: `bench/results/mplcp_qr_stage2a.md`. MAP rows touched: the `Basis` paragraph and the Case 1 / rank-1 gate paragraphs.
Plan: `~/.claude/plans/pure-greeting-heron.md`, stage 2, step 1. Spike: `bench/results/mplcp_qr_stage0.md`; stage 1: `docs/review/changes/qr-stage1.md`.

## 1. Purpose

The Gram tableau squares the conditioning of the active rows: a structural zero pivot reads 1e-6 to 1e-4 on the masses problems, and layer 1 repairs it by calling the data
route (`refined_dependency`: one equilibrated KKT-style solve per decision). This step takes the two pivot decisions from a thin QR factorization of the active rows, which
reads the same structural zero at about eps^2:

- **Case 1 of `adjacent`:** toggle or not, from rho = |r_c|^2 / |b_c|^2, r_c = (I - Q_A Q_A') b_c, with the data route's thresholds `RHO_ZERO` = 1e-19 and `RHO_NONZERO` = 1e-18;
- **the rank-1 gate of `rank1_inner`:** the structural zero from the same rho, and the dependency multipliers mu = R_A^-1 Q_A' b_c.

Laws, rows, children (`Tab` pivots) and the walk stay on the tableau; they are steps 2 to 4 of stage 2.

## 2. Design

### 2.1 Where the QR lives

- `src/algorithms/mplcp_qr.rs` (new): `QrData` (rows b_i = L^-1 a_i with Q = L L', their squared norms, u = L^-1 [c | H], [b | F]; formed once per program),
  `QrBasis` (thin QR of B_A', `add_row` = classical Gram-Schmidt with one reorthogonalization, `drop_row` = Givens, `residual`, `mu`, `law`, `slack_law`), and `QrState`
  (`Arc<QrData>` + `QrBasis`; `toggle(var)` is the principal pivot of a row variable: a slack enters = `add_row`, a multiplier leaves = `drop_row`).
- `Plcp::qrd: Option<Arc<QrData>>`, formed in `Plcp::new` only when the switch is on and the program has no equality rows (`qrd` is `None` for `lp_plcp`, `permuted`, mpLPs).
  Cholesky of Q is `linalg::Cholesky` of `Plcp::kq` (the QP data the KKT route already keeps).
- `Tab::qr: Option<Box<QrState>>`: the basis of the z-basic rows beside the tableau. It is `None` with the switch off, for programs with equality rows (they keep the
  tableau path), for the walk's work tableau (`with_shape`, `fill_from`), and after a refused update.

### 2.2 Children

- `tableau_for` (root, `rebuild_dropped`, REFACTOR rebuilds): the tableau is factored as before (`tableau_for_gram`), then `QrState::from_rows` adds the z rows in order.
- `principal_child(r, c)` and `pivot_here(r, c)` (the lazy child of a shared parent and the last holder's in-place pivot): the child's QR is the parent's plus one `toggle` of the row
  variable `row_var[r]` (read before the pivot). Both paths use `Tab::qr_toggled`, so the shared-parent and in-place children agree (unit test `tableau_qr_follows_principal_pivots`).
- A `toggle` that would add a row dependent on the active rows (residual below `DEP_TOL` = 1e-12 of its norm) is refused: the child has `qr = None` and decides from the data route, as with the switch off
  (counter `data_fallback`).

### 2.3 Send + Sync

`QrData` and `QrBasis` are plain `Vec<f64>`/`Vec<usize>`; `QrState` adds an `Arc`. There is no `RefCell`, `Cell` or lazy cache: every quantity a decision needs is formed from the factors in the call
(two small vectors of length n_x and k, freed on return). `mplcp_parallel` shares `&Plcp` and moves `Tab`s between threads, which compiles (`cargo check` default, tests, examples); the parallel path is not run (serial focus).

### 2.4 The decisions (`mplcp_decide.rs`)

`decide::dependency(p, tab, c, kk)` is the one decision for both sites. With `tab.qr` present it calls `dependency_qr`:

1. a pivot part above the floor (1e-3) that clears the health probe of its row is nonzero by the tableau, as before (the cheap proof; counter `cheap_tableau_nonzero`);
2. otherwise rho = |r_c|^2 / |b_c|^2 from the factors: `<= RHO_ZERO` structural zero, `>= RHO_NONZERO` nonzero, between undecided (the walk). The full pivot measure (an O(n) column read, `measure_argmax`) is not formed for
   these: every slack entry of the pivot column is b_i . r_c, at most |r_c| |b_i|, so it cannot exceed sqrt(rho) in exact arithmetic;
3. a structural zero also returns the multipliers mu = R^-1 Q' b_c, judged exactly as `dependency_rows` judges the recomputed ones (`REFINED_ZERO`, `MU_NONZERO`, band flag; multiplier signs keep their data-route thresholds). The measure that `zrelax`
   reads (the 1e-5 / 1e-8 bound of the z-column check) is the full measure, formed for structural zeros only.

`Dep.path` is `Data` for a decision taken from the factors (so Case 1 hands over the basis only and the child is factored, as for a data-route decision) and `Dep.qr` marks it.

`rank1_case2` takes the layer decision on the first pass when `tab.qr` is present (`qr_first`): `rank1_inner(layer = true)` runs the gate, the zero-column check (reason 4), the multipliers and the facet-law choice (KKT law when the tableau's local error exceeds the law trust).
The tableau symmetry test (reason 5 of the first pass) is not run, since it measures the tableau, not the decision, and the retry of the old flow would repeat the same call.
With the switch off nothing changes: `qr_first` is false and the first pass is the old one.

## 3. Diff map

| where | change |
|---|---|
| `mplcp_qr.rs` (new, 780 lines with tests) | `QrData`, `QrBasis`, `QrState`; 6 unit tests (the spike's 5, minus the shadow machinery, plus `tableau_qr_follows_principal_pivots`) |
| `mplcp.rs` | `mod qr`; `QR_DECISIONS` + `set_qr_decisions`; `Plcp::qrd` (+ the three constructors); `Tab::qr` (+ the five literals); `qr_toggled`; `principal_child`, `pivot_here`; `len_bytes`, `heap_bytes`; `tableau_for` wrapper over `tableau_for_gram`; `rank1_case2` `qr_first`; `R1_REFUSED` counters and `r1_refusals()`; `radius_split` timers in `rank1_inner` |
| `mplcp_decide.rs` | `Dep::qr`; `dependency_qr`; `QRC` counters, `qr_counts()`, lines in `report()`; `MPLCP_QR=1` in `env_init`; the data-route fallback counter in `dependency_rows` |
| `bprof.rs` | `qrcost_add`, `qrcost_get` (feature-independent storage, written only under `radius_split`) |

## 4. Why it is sound

- The pivot residual is the same quantity as the data route's rho: `refined_dependency` returns r' Q^-1 r / M_cc for r = a_c - sum mu_j a_j, and with b = L^-1 a this is |b_c - B_A' mu|^2 / |b_c|^2, the squared relative distance from the span.
  The QR computes it as |(I - Q Q') b_c|^2 / |b_c|^2 with two orthogonalization passes (stage-0 table: structural zeros 1e-30 to 1e-38, nonzero minima equal to the data route's, 0 disagreements on 1.8 M decisions).
- mu = R^-1 Q' b_c solves B_A' mu = proj(b_c), the same normal equations without forming the Gram matrix (unit tests against `refined_dependency` and `kkt_lambda`).
- The thresholds, the class names and the multiplier judgement are the data route's, so a decision changes only where the two rho values differ across a threshold: not at 1e-19 to 1e-18 on the stage-0 sample.
- `DEP_TOL` refusal and the counters make a failure visible: `data_fallback` counts every decision the data route had to take with the switch on.

## 5. Gate

See the results file for the tables; remote work directory `/scratch/negishi/hsuhsing/qr-stage2a/` (sources `src-main` = c83ce3d, `src-q2`; binaries `bin/`; outputs `out_sets`, `out_sv`, `out_ws`, `out_time`, `out_cnt`, `out_test`; scripts and manifests in `bench/qr_stage2a/`).

GATE_PLACEHOLDER

## 6. Risks

- Multipliers keep their kappa^2 sensitivity: the sign classes are the data route's thresholds applied to a more accurate mu, not a new rule.
- A first-pass layer decision for every rank-1 call changes which calls reach the walk (refusal reasons 3 and 5 of the old first pass no longer exist as such); the gate counts walks by reason.
- The QR basis adds about 8 n_x k bytes and one clone per child; the tableau, 8 n^2, is unchanged (step 1 does not retire it). Equality-row programs and refused updates use the tableau path.
- Each `rho_mu` call allocates two short vectors; a scratch buffer is possible if the counters show it.
