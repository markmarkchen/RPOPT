/-
Round 36, item 1: sat-fast (merged at 7e720e6e, default on since then; lines at 6cd9b982).
`MPLCP_SATFAST` bit 0: for a single facet of a saturated region (`expand_candidates`, mplcp.rs 6343
and 6444: an inactive-constraint facet with `facet_single[k]`), `adjacent` (3834) tests only the
facet's own row and the multiplier rows (the prelude, 3873-3943) instead of every tableau row
(`adj_scan`, 3751-3784), and runs the full scan later, before the walk (4246-4250).

Part A, the scan (any arithmetic). The per-row test is one function of the row (`vanish_row_g` with
its α entry): `scan` is `adj_scan`, `prelude` the accepting prelude.
* `scan_congr`, `prelude_then_scan`, `refused_then_scan`: the full scan overwrites every entry the
  prelude wrote, so the deferred scan (and the fallback scan after a refusal) leaves main's state.
* `filter_single`, `elided_reads`: when the prelude accepts and no other slack row vanishes, the
  vanishing rows are `[ci]` in both, and `gam` on the facet row and every multiplier row, `gn` and
  `rowsc` of the facet row's variable agree; `downstream_eq`, `pv_eq`: so does everything the code
  reads before the walk (the Case-1 path, `rank1_case2`, which reads `gam` only on `P⁻`).

Part B, why no other slack row vanishes (exact real arithmetic for the tests' formulas).
* `tabVanish` is `vanish_row_gk` (3582-3615): the main branch `dev ≤ ε own` and the
  identically-zero branch `own ≤ ε rds`; `early_exit_not_vanish`: its early return agrees.
* `prop_of_dev`, `own_le`: a row with `dev ≤ D` has its unit row within `2 D / ‖r‖` of `±g` and its
  offset within `D (1 + |b|) / ‖r‖` of `±b`; in the main branch `(1 - ε) own ≤ max(1, |b|) ‖r‖`.
* `flag_catches`, `main_caught`: the builder flag (`unique_hyperplane_flags`, utils.rs 151-176)
  then finds the row a duplicate of the facet row whenever `|b| ≤ 100` (5x margin at the code's
  constants, `main_margin_code`), with room for a disagreement of the builder's unit row.
* `zero_branch_bounds`, `zero_caught`: the identically-zero branch needs `own < 1`, `dev ≤ ε`,
  `max(|c|, ‖r‖) ≤ ε rds`; the flag catches it when `‖r‖ ≥ 2e-3`; `has_tiny_row` (utils.rs 143-145)
  when `‖r‖ < 1e-6`.
* `dropped_vanish_offset`, `dropped_row_no_vanish`: a dropped (numerically zero) row vanishes only
  with `|c| ≤ |b| ‖r‖ + ε max(1, ...)`.
* `kept_row_no_vanish`: the case analysis for a kept row.
* `kept_zero_gap`, `dropped_gap`: both residual windows are not empty: a kept row with
  `‖r‖ = 1e-5` and data scale `1e5`, and a dropped row with `|c| = 1.25e-6`, pass every guard of the
  code and vanish in the full scan, not in the prelude.
* `sat_fast_exact`: Parts A and B together.
-/
import RpoptProofs.Optimizations.ChainThin

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace SatFast

/-! ## Part A: the scan and the prelude -/

/-- One row's result of the test (`vanish_row_g` with `gi`): the α entry `gam`, the gradient-norm
entry `gn` and the scale `sc` written for the row's variable, and the flags `vanishes`, `gap`. The
values are of any type: the theorems of Part A hold for floating point as computed. -/
structure Res (R : Type*) where
  gam : R
  gn : R
  sc : R
  van : Bool
  gap : Bool

/-- What the scan and the prelude write: `gam` by row, `gn` and `rowsc` by variable, `zrows`. -/
structure St (n : ℕ) (V R : Type*) where
  gam : Fin n → R
  gn : V → R
  rowsc : V → R
  zrows : List (Fin n)

variable {n : ℕ} {V R : Type*}

/-- `adj_scan` (mplcp.rs 3751-3784, rows in `adj_rows` 3720-3748): for every row `i` it writes
`gam[i]`, and `gn`, `rowsc` at the row's variable; `zrows` is the vanishing rows in row order.
`rowOf v` is `tab.row_of(v)`: the row whose basic variable is `v`, if any. -/
def scan (rowOf : V → Option (Fin n)) (T : Fin n → Res R) (s : St n V R) : St n V R where
  gam i := (T i).gam
  gn v := match rowOf v with
    | some i => (T i).gn
    | none => s.gn v
  rowsc v := match rowOf v with
    | some i => (T i).sc
    | none => s.rowsc v
  zrows := (List.finRange n).filter (fun i => (T i).van)

/-- The prelude's acceptance (mplcp.rs 3896-3918): the facet row `ci` vanishes, and no multiplier
row vanishes or lies in the gap band. -/
def preludeOK (isMult : Fin n → Bool) (T : Fin n → Res R) (ci : Fin n) : Prop :=
  (T ci).van = true ∧ ∀ i, isMult i = true → i ≠ ci → (T i).van = false ∧ (T i).gap = false

variable [DecidableEq V]

/-- The accepting prelude (3896-3924): `gam` of the facet row and of every multiplier row, `gn` and
`rowsc` of the facet row's variable, `zrows = [ci]`; nothing else is written. -/
def prelude (rv : Fin n → V) (isMult : Fin n → Bool) (T : Fin n → Res R) (ci : Fin n)
    (s : St n V R) : St n V R where
  gam i := if i = ci ∨ isMult i = true then (T i).gam else s.gam i
  gn v := if v = rv ci then (T ci).gn else s.gn v
  rowsc v := if v = rv ci then (T ci).sc else s.rowsc v
  zrows := [ci]

/-- **The scan overwrites everything it reads back.** Two states that agree on `gn` and `rowsc` at
the variables that are basic in no row give the same state after the scan. -/
theorem scan_congr (rowOf : V → Option (Fin n)) (T : Fin n → Res R) {s1 s2 : St n V R}
    (hgn : ∀ v, rowOf v = none → s1.gn v = s2.gn v)
    (hsc : ∀ v, rowOf v = none → s1.rowsc v = s2.rowsc v) :
    scan rowOf T s1 = scan rowOf T s2 := by
  unfold scan
  congr 1
  · funext v
    cases h : rowOf v with
    | none => exact hgn v h
    | some i => rfl
  · funext v
    cases h : rowOf v with
    | none => exact hsc v h
    | some i => rfl

/-- **The deferred scan restores main's state** (4246-4250): after an accepting prelude the full scan
gives what the full scan alone gives. `hrow`: the facet row's variable is basic in that row. -/
theorem prelude_then_scan (rowOf : V → Option (Fin n)) (rv : Fin n → V) (isMult : Fin n → Bool)
    (T : Fin n → Res R) (ci : Fin n) (hrow : rowOf (rv ci) = some ci) (s : St n V R) :
    scan rowOf T (prelude rv isMult T ci s) = scan rowOf T s := by
  apply scan_congr
  · intro v hv
    have : v ≠ rv ci := by rintro rfl; simp [hrow] at hv
    simp [prelude, this]
  · intro v hv
    have : v ≠ rv ci := by rintro rfl; simp [hrow] at hv
    simp [prelude, this]

/-- **A refused prelude changes nothing** (3919-3922 then 3944-3946): whatever it wrote before it
refused (`gam` of some rows, `gn` and `rowsc` of the facet row's variable, `zrows`), the full scan that
follows gives main's state. -/
theorem refused_then_scan (rowOf : V → Option (Fin n)) (rv : Fin n → V) (T : Fin n → Res R)
    (ci : Fin n) (hrow : rowOf (rv ci) = some ci) (s s' : St n V R)
    (hgn : ∀ v, v ≠ rv ci → s'.gn v = s.gn v) (hsc : ∀ v, v ≠ rv ci → s'.rowsc v = s.rowsc v) :
    scan rowOf T s' = scan rowOf T s := by
  apply scan_congr
  · intro v hv
    exact hgn v (by rintro rfl; simp [hrow] at hv)
  · intro v hv
    exact hsc v (by rintro rfl; simp [hrow] at hv)

/-- The vanishing rows in row order are `[ci]` when exactly `ci` vanishes. -/
theorem filter_single (T : Fin n → Res R) (ci : Fin n) (hci : (T ci).van = true)
    (hoth : ∀ i, i ≠ ci → (T i).van = false) :
    (List.finRange n).filter (fun i => (T i).van) = [ci] := by
  have hcongr : (List.finRange n).filter (fun i => (T i).van) =
      (List.finRange n).filter (fun i => decide (i = ci)) := by
    apply List.filter_congr
    intro i _
    by_cases h : i = ci
    · subst h; simp [hci]
    · simp [h, hoth i h]
  rw [hcongr, List.filter_eq,
    List.count_eq_one_of_mem (List.nodup_finRange n) (List.mem_finRange ci)]
  rfl

/-- **The elided path reads what the full scan writes** (3924-3925 against 3944-3946). If the
prelude accepts and no slack row other than `ci` vanishes, both have `zrows = [ci]`, and they agree on
`gam` at the facet row and every multiplier row and on `gn`, `rowsc` at the facet row's variable. -/
theorem elided_reads (rowOf : V → Option (Fin n)) (rv : Fin n → V) (isMult : Fin n → Bool)
    (T : Fin n → Res R) (ci : Fin n) (hrow : rowOf (rv ci) = some ci) (s : St n V R)
    (hok : preludeOK isMult T ci) (hslack : ∀ i, isMult i = false → i ≠ ci → (T i).van = false) :
    (scan rowOf T s).zrows = [ci] ∧ (prelude rv isMult T ci s).zrows = [ci] ∧
      (∀ i, (i = ci ∨ isMult i = true) →
        (scan rowOf T s).gam i = (prelude rv isMult T ci s).gam i) ∧
      (scan rowOf T s).gn (rv ci) = (prelude rv isMult T ci s).gn (rv ci) ∧
      (scan rowOf T s).rowsc (rv ci) = (prelude rv isMult T ci s).rowsc (rv ci) := by
  have hoth : ∀ i, i ≠ ci → (T i).van = false := by
    intro i hi
    cases hm : isMult i
    · exact hslack i hm hi
    · exact (hok.2 i hm hi).1
  refine ⟨filter_single T ci hok.1 hoth, rfl, fun i hi => ?_, ?_, ?_⟩
  · simp [scan, prelude, hi]
  · simp [scan, prelude, hrow]
  · simp [scan, prelude, hrow]

/-- **Everything read before the walk is the same.** A downstream computation that reads `zrows`,
`gam` only at the facet row and the multiplier rows (`rank1_case2` reads `gam` on `P⁻`, a set of
multiplier rows, 2638, 2707, 2769; the Case-1 path at `pv[0]` and at the other vanishing rows), and `gn`,
`rowsc` at the facet row's variable gives the same result on both states. -/
theorem downstream_eq {α : Type*} (rowOf : V → Option (Fin n)) (rv : Fin n → V)
    (isMult : Fin n → Bool) (T : Fin n → Res R) (ci : Fin n) (hrow : rowOf (rv ci) = some ci)
    (s : St n V R) (hok : preludeOK isMult T ci)
    (hslack : ∀ i, isMult i = false → i ≠ ci → (T i).van = false)
    (D : List (Fin n) → (Fin n → R) → R → R → α)
    (hD : ∀ z g1 g2 x y, (∀ i, (i = ci ∨ isMult i = true) → g1 i = g2 i) → D z g1 x y = D z g2 x y) :
    D (scan rowOf T s).zrows (scan rowOf T s).gam ((scan rowOf T s).gn (rv ci))
        ((scan rowOf T s).rowsc (rv ci)) =
      D (prelude rv isMult T ci s).zrows (prelude rv isMult T ci s).gam
        ((prelude rv isMult T ci s).gn (rv ci)) ((prelude rv isMult T ci s).rowsc (rv ci)) := by
  obtain ⟨h1, h2, h3, h4, h5⟩ := elided_reads rowOf rv isMult T ci hrow s hok hslack
  rw [h1, h2, h4, h5]
  exact hD _ _ _ _ _ h3

/-- `pv` (3997, the rows of `zrows` with `gam[i] < -PTOL` under the walk rule on `gn[rvar(i)]`) is
the same list on both states. -/
theorem pv_eq (rowOf : V → Option (Fin n)) (rv : Fin n → V) (isMult : Fin n → Bool)
    (T : Fin n → Res R) (ci : Fin n) (hrow : rowOf (rv ci) = some ci) (s : St n V R)
    (hok : preludeOK isMult T ci) (hslack : ∀ i, isMult i = false → i ≠ ci → (T i).van = false)
    (P : R → R → Bool) :
    (scan rowOf T s).zrows.filter (fun i => P ((scan rowOf T s).gam i) ((scan rowOf T s).gn (rv i))) =
      (prelude rv isMult T ci s).zrows.filter
        (fun i => P ((prelude rv isMult T ci s).gam i) ((prelude rv isMult T ci s).gn (rv i))) := by
  obtain ⟨h1, h2, h3, h4, _⟩ := elided_reads rowOf rv isMult T ci hrow s hok hslack
  rw [h1, h2]
  simp only [List.filter_cons, List.filter_nil]
  rw [h3 ci (Or.inl rfl), h4]

/-! ## Part B: the tableau test, the builder flag and the guards (exact real arithmetic) -/

variable {κ : Type*} [Fintype κ]

/-- The Euclidean norm `√(v · v)` (`row_gnorm`, the norms of `vanish_row_gk` and `linalg::norm`). -/
noncomputable def enorm (v : κ → ℝ) : ℝ := Real.sqrt (v ⬝ᵥ v)

theorem dot_self_nonneg (v : κ → ℝ) : 0 ≤ v ⬝ᵥ v :=
  Finset.sum_nonneg fun i _ => mul_self_nonneg (v i)

theorem enorm_nonneg (v : κ → ℝ) : 0 ≤ enorm v := Real.sqrt_nonneg _

theorem enorm_sq (v : κ → ℝ) : enorm v ^ 2 = v ⬝ᵥ v := Real.sq_sqrt (dot_self_nonneg v)

/-- Cauchy-Schwarz. -/
theorem abs_dot_le (v w : κ → ℝ) : |v ⬝ᵥ w| ≤ enorm v * enorm w := by
  have h := Finset.sum_mul_sq_le_sq_mul_sq Finset.univ v w
  have hvw : (v ⬝ᵥ w) ^ 2 ≤ (v ⬝ᵥ v) * (w ⬝ᵥ w) := by
    simpa [dotProduct, sq] using h
  rw [← Real.sqrt_sq_eq_abs, enorm, enorm, ← Real.sqrt_mul (dot_self_nonneg v)]
  exact Real.sqrt_le_sqrt hvw

theorem enorm_add_le (v w : κ → ℝ) : enorm (v + w) ≤ enorm v + enorm w := by
  have hv := enorm_nonneg v
  have hw := enorm_nonneg w
  have hcs := abs_dot_le v w
  have hexp : (v + w) ⬝ᵥ (v + w) = v ⬝ᵥ v + 2 * (v ⬝ᵥ w) + w ⬝ᵥ w := by
    simp only [add_dotProduct, dotProduct_add, dotProduct_comm w v]; ring
  have hle : (v + w) ⬝ᵥ (v + w) ≤ (enorm v + enorm w) ^ 2 := by
    rw [hexp, add_sq, enorm_sq, enorm_sq]
    nlinarith [le_abs_self (v ⬝ᵥ w)]
  calc enorm (v + w) = Real.sqrt ((v + w) ⬝ᵥ (v + w)) := rfl
    _ ≤ Real.sqrt ((enorm v + enorm w) ^ 2) := Real.sqrt_le_sqrt hle
    _ = enorm v + enorm w := Real.sqrt_sq (by linarith)

theorem enorm_smul (c : ℝ) (v : κ → ℝ) : enorm (c • v) = |c| * enorm v := by
  have : (c • v) ⬝ᵥ (c • v) = c ^ 2 * (v ⬝ᵥ v) := by
    simp only [smul_dotProduct, dotProduct_smul, smul_eq_mul]; ring
  rw [enorm, this, Real.sqrt_mul (sq_nonneg c), Real.sqrt_sq_eq_abs]
  rfl

theorem enorm_neg (v : κ → ℝ) : enorm (-v) = enorm v := by
  simp [enorm]

theorem enorm_sub_comm (v w : κ → ℝ) : enorm (v - w) = enorm (w - v) := by
  rw [← neg_sub, enorm_neg]

/-- The reverse triangle inequality. -/
theorem abs_enorm_sub_le (v w : κ → ℝ) : |enorm v - enorm w| ≤ enorm (v - w) := by
  have h1 : enorm v ≤ enorm (v - w) + enorm w := by
    simpa using enorm_add_le (v - w) w
  have h2 : enorm w ≤ enorm (v - w) + enorm v := by
    rw [enorm_sub_comm]; simpa using enorm_add_le (w - v) v
  rw [abs_le]; constructor <;> linarith

/-- A coordinate is at most the norm (the flag compares coordinates, 166 and 169). -/
theorem abs_apply_le_enorm (v : κ → ℝ) (k : κ) : |v k| ≤ enorm v := by
  rw [← Real.sqrt_sq_eq_abs, enorm]
  apply Real.sqrt_le_sqrt
  have : v k ^ 2 = v k * v k := sq _
  rw [this]
  exact Finset.single_le_sum (f := fun i => v i * v i) (fun i _ => mul_self_nonneg (v i))
    (Finset.mem_univ k)

/-- `own = max(|c|, |b gi|, ‖r‖)` of `vanish_row_gk` (3584), for the law row `c + r · θ` on the facet
`g · θ + b = 0`, `gi = r · g`. -/
noncomputable def own (c : ℝ) (r g : κ → ℝ) (b : ℝ) : ℝ :=
  max (max |c| |b * (r ⬝ᵥ g)|) (enorm r)

/-- `dev = max(|c - b gi|, ‖r - gi g‖)` (3585, 3593). -/
noncomputable def dev (c : ℝ) (r g : κ → ℝ) (b : ℝ) : ℝ :=
  max |c - b * (r ⬝ᵥ g)| (enorm (r - (r ⬝ᵥ g) • g))

/-- The main branch of the test (3600-3602): `dev ≤ ZTOL own`. -/
def mainVanish (ε c : ℝ) (r g : κ → ℝ) (b : ℝ) : Prop := dev c r g b ≤ ε * own c r g b

/-- `vanish_row_gk`'s `vanishes` (3599-3612, the default with the vanishing fix on): `dev ≤ ZTOL
max(1, own)` and either the main branch or the identically-zero branch `own ≤ ZTOL rds`
(`rds = row_data_scale`). -/
def tabVanish (ε rds c : ℝ) (r g : κ → ℝ) (b : ℝ) : Prop :=
  dev c r g b ≤ ε * max 1 (own c r g b) ∧
    (dev c r g b ≤ ε * own c r g b ∨ own c r g b ≤ ε * rds)

theorem own_nonneg (c : ℝ) (r g : κ → ℝ) (b : ℝ) : 0 ≤ own c r g b :=
  le_max_of_le_right (enorm_nonneg r)

/-- The early return (3589-3591) agrees with the test: an offset residual above `ε max(1, own)`
already fails it. -/
theorem early_exit_not_vanish {ε rds c b : ℝ} {r g : κ → ℝ}
    (h : ε * max 1 (own c r g b) < |c - b * (r ⬝ᵥ g)|) : ¬ tabVanish ε rds c r g b := by
  rintro ⟨h1, _⟩
  have : |c - b * (r ⬝ᵥ g)| ≤ dev c r g b := le_max_left _ _
  linarith

/-- **A row with `dev ≤ D` is proportional to the facet.** With `ρ = ‖r‖ > 0` and `s` the sign of
`gi`, the unit row `r / ρ` is within `2 D / ρ` of `s g` and the unit offset `c / ρ` within
`D (1 + |b|) / ρ` of `s b`. -/
theorem prop_of_dev {D c b : ℝ} {r g : κ → ℝ} (hg : enorm g = 1) (hr : 0 < enorm r)
    (hD : dev c r g b ≤ D) :
    ∃ s : ℝ, (s = 1 ∨ s = -1) ∧ enorm ((enorm r)⁻¹ • r - s • g) ≤ 2 * D / enorm r ∧
      |c / enorm r - s * b| ≤ D * (1 + |b|) / enorm r := by
  set ρ := enorm r with hρ
  set γ := r ⬝ᵥ g with hγ
  have hoff : |c - b * γ| ≤ D := le_trans (le_max_left _ _) hD
  have hdir : enorm (r - γ • g) ≤ D := le_trans (le_max_right _ _) hD
  -- | |γ| - ρ | ≤ D
  have hγn : enorm (γ • g) = |γ| := by rw [enorm_smul, hg, mul_one]
  have hgap : |(|γ|) - ρ| ≤ D := by
    have := abs_enorm_sub_le (γ • g) r
    rw [hγn, enorm_sub_comm] at this
    exact le_trans this hdir
  set s : ℝ := if 0 ≤ γ then 1 else -1 with hs
  have hs1 : s = 1 ∨ s = -1 := by by_cases h : 0 ≤ γ <;> simp [hs, h]
  have hsγ : s * γ = |γ| := by
    by_cases h : 0 ≤ γ
    · simp [hs, h, abs_of_nonneg h]
    · simp [hs, h, abs_of_neg (not_le.mp h)]
  have hss : s * s = 1 := by rcases hs1 with h | h <;> rw [h] <;> norm_num
  -- |γ - s ρ| ≤ D
  have hγs : |γ - s * ρ| ≤ D := by
    have : γ - s * ρ = s * (|γ| - ρ) := by
      rw [← hsγ]; linear_combination (-γ) * hss
    rw [this, abs_mul]
    have : |s| = 1 := by rcases hs1 with h | h <;> rw [h] <;> norm_num
    rw [this, one_mul]; exact hgap
  have hρ0 : ρ ≠ 0 := hr.ne'
  refine ⟨s, hs1, ?_, ?_⟩
  · have hsplit : ρ⁻¹ • r - s • g = ρ⁻¹ • (r - γ • g) + (ρ⁻¹ * (γ - s * ρ)) • g := by
      ext k
      simp only [Pi.sub_apply, Pi.add_apply, Pi.smul_apply, smul_eq_mul]
      field_simp
      ring
    rw [hsplit]
    calc enorm (ρ⁻¹ • (r - γ • g) + (ρ⁻¹ * (γ - s * ρ)) • g)
        ≤ enorm (ρ⁻¹ • (r - γ • g)) + enorm ((ρ⁻¹ * (γ - s * ρ)) • g) := enorm_add_le _ _
      _ = ρ⁻¹ * enorm (r - γ • g) + ρ⁻¹ * |γ - s * ρ| := by
          rw [enorm_smul, enorm_smul, hg, mul_one, abs_mul, abs_of_pos (inv_pos.mpr hr)]
      _ ≤ ρ⁻¹ * D + ρ⁻¹ * D := by
          have hi := (inv_pos.mpr hr).le
          gcongr
      _ = 2 * D / ρ := by ring
  · have hsplit : c / ρ - s * b = (c - b * γ) / ρ + b * (γ - s * ρ) / ρ := by
      field_simp
      ring
    rw [hsplit]
    calc |(c - b * γ) / ρ + b * (γ - s * ρ) / ρ| ≤ |(c - b * γ) / ρ| + |b * (γ - s * ρ) / ρ| :=
          abs_add_le _ _
      _ = |c - b * γ| / ρ + |b| * |γ - s * ρ| / ρ := by
          rw [abs_div, abs_div, abs_mul, abs_of_pos hr]
      _ ≤ D / ρ + |b| * D / ρ := by
          gcongr
      _ = D * (1 + |b|) / ρ := by ring

/-- **The main branch bounds `own`:** `(1 - ε) own ≤ max(1, |b|) ‖r‖`, so `B = own / ‖r‖ ≤
max(1, |b|) / (1 - ε)`. -/
theorem own_le {ε c b : ℝ} {r g : κ → ℝ} (hε : 0 ≤ ε) (hg : enorm g = 1)
    (hm : mainVanish ε c r g b) : (1 - ε) * own c r g b ≤ max 1 |b| * enorm r := by
  have hown := own_nonneg c r g b
  have hρ := enorm_nonneg r
  have hγ : |r ⬝ᵥ g| ≤ enorm r := by simpa [hg] using abs_dot_le r g
  have hbγ : |b * (r ⬝ᵥ g)| ≤ |b| * enorm r := by
    rw [abs_mul]; exact mul_le_mul_of_nonneg_left hγ (abs_nonneg b)
  have hoff : |c - b * (r ⬝ᵥ g)| ≤ ε * own c r g b := le_trans (le_max_left _ _) hm
  have hc : |c| ≤ ε * own c r g b + |b| * enorm r := by
    have := abs_sub_abs_le_abs_sub c (b * (r ⬝ᵥ g))
    linarith
  have hM1 : |b| * enorm r ≤ max 1 |b| * enorm r := mul_le_mul_of_nonneg_right (le_max_right _ _) hρ
  have hM2 : enorm r ≤ max 1 |b| * enorm r := by
    have := mul_le_mul_of_nonneg_right (le_max_left 1 |b|) hρ
    linarith
  have hεo : 0 ≤ ε * own c r g b := mul_nonneg hε hown
  have : own c r g b ≤ ε * own c r g b + max 1 |b| * enorm r :=
    calc own c r g b = max (max |c| |b * (r ⬝ᵥ g)|) (enorm r) := rfl
      _ ≤ ε * own c r g b + max 1 |b| * enorm r :=
          max_le (max_le (by linarith) (by linarith)) (by linarith)
  linarith

/-- The builder flag's duplicate test (`unique_hyperplane_flags`, utils.rs 166-171) of row `q`
against the facet row `p` (unit rows, offsets `f`), in either orientation. -/
def dupOf (τ : ℝ) (ep : κ → ℝ) (fp : ℝ) (eq : κ → ℝ) (fq : ℝ) : Prop :=
  (|fq - fp| ≤ τ * (1 + |fp|) ∧ ∀ k, |ep k - eq k| ≤ τ) ∨
    (|fq + fp| ≤ τ * (1 + |fp|) ∧ ∀ k, |ep k + eq k| ≤ τ)

/-- **The flag catches a proportional row.** The facet row is `(g, -b)` (`e_p`, `f_p`; `g = e_p /
‖e_p‖`, `b = -f_p / ‖e_p‖` at 3846-3852). The builder's unit row of the law row `c + r · θ ≥ 0` is
`(-r / ρ, c / ρ)` up to `δe` per coordinate and `δf` (the builder's law and the tableau's agree up to
rounding). If the unit row is within `Δ` of `s g` and the offset within `Φ` of `s b`, with
`Δ + δe ≤ τ` and `Φ + δf ≤ τ (1 + |b|)`, the flag finds the row a duplicate. -/
theorem flag_catches {τ Δ Φ δe δf c b s : ℝ} {r g eq : κ → ℝ} {fq : ℝ} (hs : s = 1 ∨ s = -1)
    (hΔ : enorm ((enorm r)⁻¹ • r - s • g) ≤ Δ) (hΦ : |c / enorm r - s * b| ≤ Φ)
    (heq : ∀ k, |eq k + (enorm r)⁻¹ * r k| ≤ δe) (hfq : |fq - c / enorm r| ≤ δf)
    (hτe : Δ + δe ≤ τ) (hτf : Φ + δf ≤ τ * (1 + |b|)) :
    dupOf τ g (-b) eq fq := by
  have hcoord : ∀ k, |(enorm r)⁻¹ * r k - s * g k| ≤ Δ := by
    intro k
    have := abs_apply_le_enorm ((enorm r)⁻¹ • r - s • g) k
    simp only [Pi.sub_apply, Pi.smul_apply, smul_eq_mul] at this
    linarith
  unfold dupOf
  rw [abs_neg]
  rcases hs with rfl | rfl
  · -- s = 1: the row is the facet's with the other orientation
    right
    refine ⟨?_, fun k => ?_⟩
    · have : fq + -b = (fq - c / enorm r) + (c / enorm r - 1 * b) := by ring
      rw [this]
      calc |(fq - c / enorm r) + (c / enorm r - 1 * b)| ≤ |fq - c / enorm r| + |c / enorm r - 1 * b| :=
            abs_add_le _ _
        _ ≤ δf + Φ := add_le_add hfq hΦ
        _ ≤ τ * (1 + |b|) := by linarith
    · have : g k + eq k = (eq k + (enorm r)⁻¹ * r k) - ((enorm r)⁻¹ * r k - 1 * g k) := by ring
      rw [this]
      calc |(eq k + (enorm r)⁻¹ * r k) - ((enorm r)⁻¹ * r k - 1 * g k)|
          ≤ |eq k + (enorm r)⁻¹ * r k| + |(enorm r)⁻¹ * r k - 1 * g k| := abs_sub _ _
        _ ≤ δe + Δ := add_le_add (heq k) (hcoord k)
        _ ≤ τ := by linarith
  · -- s = -1: the same orientation
    left
    refine ⟨?_, fun k => ?_⟩
    · have : fq - -b = (fq - c / enorm r) + (c / enorm r - -1 * b) := by ring
      rw [this]
      calc |(fq - c / enorm r) + (c / enorm r - -1 * b)| ≤ |fq - c / enorm r| + |c / enorm r - -1 * b| :=
            abs_add_le _ _
        _ ≤ δf + Φ := add_le_add hfq hΦ
        _ ≤ τ * (1 + |b|) := by linarith
    · have : g k - eq k = -((eq k + (enorm r)⁻¹ * r k) - ((enorm r)⁻¹ * r k - -1 * g k)) := by ring
      rw [this, abs_neg]
      calc |(eq k + (enorm r)⁻¹ * r k) - ((enorm r)⁻¹ * r k - -1 * g k)|
          ≤ |eq k + (enorm r)⁻¹ * r k| + |(enorm r)⁻¹ * r k - -1 * g k| := abs_sub _ _
        _ ≤ δe + Δ := add_le_add (heq k) (hcoord k)
        _ ≤ τ := by linarith

/-- **The main branch is caught when `|b| ≤ β`** (the guard `SATFAST_BMAX`, 3883): with
`B = own / ‖r‖ ≤ max(1, β) / (1 - ε)`, the unit row is within `2 ε B` of `±g` and the offset within
`ε B (1 + |b|)` of `±b`. -/
theorem main_caught {ε τ β δe δf c b : ℝ} {r g eq : κ → ℝ} {fq : ℝ} (hε0 : 0 ≤ ε) (hε1 : ε < 1)
    (hg : enorm g = 1) (hr : 0 < enorm r) (hb : |b| ≤ β) (hm : mainVanish ε c r g b)
    (heq : ∀ k, |eq k + (enorm r)⁻¹ * r k| ≤ δe) (hfq : |fq - c / enorm r| ≤ δf)
    (hτe : 2 * ε * max 1 β / (1 - ε) + δe ≤ τ)
    (hτf : ε * max 1 β / (1 - ε) * (1 + |b|) + δf ≤ τ * (1 + |b|)) :
    dupOf τ g (-b) eq fq := by
  obtain ⟨s, hs, hΔ, hΦ⟩ := prop_of_dev hg hr hm
  have hown := own_le hε0 hg hm
  have h1ε : 0 < 1 - ε := by linarith
  -- ε own / ρ ≤ ε max(1, β) / (1 - ε)
  have hM : (1 - ε) * own c r g b ≤ max 1 β * enorm r :=
    le_trans hown (mul_le_mul_of_nonneg_right (max_le_max le_rfl hb) (enorm_nonneg r))
  have hB : ε * own c r g b / enorm r ≤ ε * max 1 β / (1 - ε) := by
    rw [div_le_div_iff₀ hr h1ε]
    have := mul_le_mul_of_nonneg_left hM hε0
    nlinarith [this]
  refine flag_catches hs hΔ hΦ heq hfq ?_ ?_
  · have : 2 * (ε * own c r g b) / enorm r ≤ 2 * ε * max 1 β / (1 - ε) := by
      have := mul_le_mul_of_nonneg_left hB (by norm_num : (0:ℝ) ≤ 2)
      calc 2 * (ε * own c r g b) / enorm r = 2 * (ε * own c r g b / enorm r) := by ring
        _ ≤ 2 * (ε * max 1 β / (1 - ε)) := this
        _ = 2 * ε * max 1 β / (1 - ε) := by ring
    linarith
  · have : ε * own c r g b * (1 + |b|) / enorm r ≤ ε * max 1 β / (1 - ε) * (1 + |b|) := by
      have h1b : 0 ≤ 1 + |b| := by positivity
      calc ε * own c r g b * (1 + |b|) / enorm r = ε * own c r g b / enorm r * (1 + |b|) := by ring
        _ ≤ ε * max 1 β / (1 - ε) * (1 + |b|) := mul_le_mul_of_nonneg_right hB h1b
    linarith

/-- **The margin at the code's constants** (`ZTOL` 1e-9, `TOL` 1e-6, `SATFAST_BMAX` 1e2): the
proportional row is within `2.0000001e-7` of `±g` per unit row, and the builder's unit row may differ
from the tableau's by `7e-7` per coordinate and by `8e-7 (1 + |b|)` in its offset. -/
theorem main_margin_code {δe δf c b : ℝ} {r g eq : κ → ℝ} {fq : ℝ}
    (hg : enorm g = 1) (hr : 0 < enorm r) (hb : |b| ≤ 100)
    (hm : mainVanish (1 / 10 ^ 9) c r g b)
    (heq : ∀ k, |eq k + (enorm r)⁻¹ * r k| ≤ δe) (hfq : |fq - c / enorm r| ≤ δf)
    (hδe : δe ≤ 7 / 10 ^ 7) (hδf : δf ≤ 8 / 10 ^ 7 * (1 + |b|)) :
    dupOf (1 / 10 ^ 6) g (-b) eq fq := by
  refine main_caught (β := 100) (by norm_num) (by norm_num) hg hr hb hm heq hfq ?_ ?_
  · have : max (1:ℝ) 100 = 100 := by norm_num
    rw [this]; norm_num; linarith
  · have : max (1:ℝ) 100 = 100 := by norm_num
    rw [this]
    have h1b : 0 ≤ 1 + |b| := by positivity
    have hc : (1:ℝ) / 10 ^ 9 * 100 / (1 - 1 / 10 ^ 9) ≤ 2 / 10 ^ 7 := by norm_num
    nlinarith [mul_le_mul_of_nonneg_right hc h1b]

/-- **The identically-zero branch is small** (3603-3611): it accepts only with `own < 1`,
`dev ≤ ε` (absolute) and `max(|c|, ‖r‖) ≤ own ≤ ε rds`. -/
theorem zero_branch_bounds {ε rds c b : ℝ} {r g : κ → ℝ} (hε0 : 0 ≤ ε)
    (hv : tabVanish ε rds c r g b) (hm : ¬ mainVanish ε c r g b) :
    own c r g b < 1 ∧ dev c r g b ≤ ε ∧ max |c| (enorm r) ≤ ε * rds := by
  obtain ⟨h1, h2⟩ := hv
  have hzero : own c r g b ≤ ε * rds := by
    rcases h2 with h | h
    · exact absurd h hm
    · exact h
  have hlt : own c r g b < 1 := by
    by_contra hge
    push Not at hge
    have : max 1 (own c r g b) = own c r g b := max_eq_right hge
    rw [this] at h1
    exact hm h1
  refine ⟨hlt, ?_, ?_⟩
  · have : max 1 (own c r g b) = 1 := max_eq_left hlt.le
    rw [this, mul_one] at h1; exact h1
  · refine le_trans (max_le ?_ ?_) hzero
    · exact le_trans (le_max_left _ _) (le_max_left _ _)
    · exact le_max_right _ _

/-- **The zero branch is caught when `‖r‖ ≥ ρ0`** with `2 ε / ρ0 + δe ≤ τ` (at the code's constants
and an exact builder row, `ρ0 = 2e-3`). -/
theorem zero_caught {ε τ ρ0 δe δf rds c b : ℝ} {r g eq : κ → ℝ} {fq : ℝ} (hε0 : 0 ≤ ε)
    (hg : enorm g = 1) (hρ0 : 0 < ρ0) (hr : ρ0 ≤ enorm r)
    (hv : tabVanish ε rds c r g b) (hm : ¬ mainVanish ε c r g b)
    (heq : ∀ k, |eq k + (enorm r)⁻¹ * r k| ≤ δe) (hfq : |fq - c / enorm r| ≤ δf)
    (hτe : 2 * ε / ρ0 + δe ≤ τ) (hτf : ε * (1 + |b|) / ρ0 + δf ≤ τ * (1 + |b|)) :
    dupOf τ g (-b) eq fq := by
  obtain ⟨_, hdev, _⟩ := zero_branch_bounds hε0 hv hm
  have hrpos : 0 < enorm r := lt_of_lt_of_le hρ0 hr
  obtain ⟨s, hs, hΔ, hΦ⟩ := prop_of_dev hg hrpos hdev
  refine flag_catches hs hΔ hΦ heq hfq ?_ ?_
  · have : 2 * ε / enorm r ≤ 2 * ε / ρ0 :=
      div_le_div_of_nonneg_left (by linarith) hρ0 hr
    linarith
  · have : ε * (1 + |b|) / enorm r ≤ ε * (1 + |b|) / ρ0 :=
      div_le_div_of_nonneg_left (by positivity) hρ0 hr
    linarith

/-- **A kept row (in the builder's system) passes the test only inside the window.** For a kept
slack row other than the facet's: the elision's guards are `|b| ≤ β`, the facet's flag (no kept row is
a duplicate, `hsingle`) and `has_tiny_row` false (`‖r‖² ≥ 1e-12`). If in addition the row is not in
the window `‖r‖ < ρ0`, `max(|c|, ‖r‖) ≤ ε rds` (which `has_tiny_row` does not see), the row does not
vanish. -/
theorem kept_row_no_vanish {ε τ β ρ0 δe δf rds c b : ℝ} {r g eq : κ → ℝ} {fq : ℝ}
    (hε0 : 0 ≤ ε) (hε1 : ε < 1) (hg : enorm g = 1) (hb : |b| ≤ β) (hρ0 : 0 < ρ0)
    (htiny : ¬ r ⬝ᵥ r < 1 / 10 ^ 12)
    (heq : ∀ k, |eq k + (enorm r)⁻¹ * r k| ≤ δe) (hfq : |fq - c / enorm r| ≤ δf)
    (hmΔ : 2 * ε * max 1 β / (1 - ε) + δe ≤ τ)
    (hmΦ : ε * max 1 β / (1 - ε) * (1 + |b|) + δf ≤ τ * (1 + |b|))
    (hzΔ : 2 * ε / ρ0 + δe ≤ τ) (hzΦ : ε * (1 + |b|) / ρ0 + δf ≤ τ * (1 + |b|))
    (hsingle : ¬ dupOf τ g (-b) eq fq)
    (hwin : ¬ (enorm r < ρ0 ∧ max |c| (enorm r) ≤ ε * rds)) :
    ¬ tabVanish ε rds c r g b := by
  intro hv
  have hrpos : 0 < enorm r := by
    rw [enorm]
    apply Real.sqrt_pos.mpr
    push Not at htiny
    linarith [show (0:ℝ) < 1 / 10 ^ 12 by norm_num]
  by_cases hm : mainVanish ε c r g b
  · exact hsingle (main_caught hε0 hε1 hg hrpos hb hm heq hfq hmΔ hmΦ)
  · by_cases hlt : enorm r < ρ0
    · exact hwin ⟨hlt, (zero_branch_bounds hε0 hv hm).2.2⟩
    · exact hsingle (zero_caught hε0 hg hρ0 (not_lt.mp hlt) hv hm heq hfq hzΔ hzΦ)

/-- `has_tiny_row` (utils.rs 143-145) for a kept row: a gradient norm below `1e-6` clears every flag
of the region, so the elision never runs with such a row. In exact agreement the builder's
unnormalised row is `(-r, c)`, of the same norm. -/
theorem tiny_iff_norm_lt {r : κ → ℝ} : r ⬝ᵥ r < 1 / 10 ^ 12 ↔ enorm r < 1 / 10 ^ 6 := by
  have h0 : (0:ℝ) ≤ 1 / 10 ^ 6 := by norm_num
  have : (1:ℝ) / 10 ^ 12 = (1 / 10 ^ 6) ^ 2 := by norm_num
  rw [this, enorm, Real.sqrt_lt' (by norm_num)]

/-- A row the builder drops as numerically zero (every entry at most `1e-8`, tolerances.rs 194) has
`‖r‖² < 1e-12` when there are fewer than `10^4` parameters, so `has_tiny_row` only reads its offset. -/
theorem dropped_norm_small {r : κ → ℝ} (hr : ∀ k, |r k| ≤ 1 / 10 ^ 8)
    (hcard : Fintype.card κ < 10 ^ 4) : r ⬝ᵥ r < 1 / 10 ^ 12 := by
  have hk : ∀ k, r k * r k ≤ 1 / 10 ^ 16 := by
    intro k
    have h := hr k
    have : r k * r k = |r k| ^ 2 := by rw [sq_abs, sq]
    rw [this]
    have h0 := abs_nonneg (r k)
    nlinarith
  have hsum : r ⬝ᵥ r ≤ Fintype.card κ * (1 / 10 ^ 16) := by
    simp only [dotProduct]
    calc ∑ i, r i * r i ≤ ∑ _i : κ, (1:ℝ) / 10 ^ 16 := Finset.sum_le_sum fun i _ => hk i
      _ = Fintype.card κ * (1 / 10 ^ 16) := by simp
  have hc : (Fintype.card κ : ℝ) < 10 ^ 4 := by exact_mod_cast hcard
  have : (Fintype.card κ : ℝ) * (1 / 10 ^ 16) < 10 ^ 4 * (1 / 10 ^ 16) :=
    mul_lt_mul_of_pos_right hc (by norm_num)
  calc r ⬝ᵥ r ≤ _ := hsum
    _ < 10 ^ 4 * (1 / 10 ^ 16) := this
    _ = 1 / 10 ^ 12 := by norm_num

/-- **The offset of a vanishing row** (both branches): `|c| ≤ |b| ‖r‖ + ε max(1, max(1, |b|) ‖r‖ /
(1 - ε))`. -/
theorem dropped_vanish_offset {ε rds c b : ℝ} {r g : κ → ℝ} (hε0 : 0 ≤ ε) (hε1 : ε < 1)
    (hg : enorm g = 1) (hv : tabVanish ε rds c r g b) :
    |c| ≤ |b| * enorm r + ε * max 1 (max 1 |b| * enorm r / (1 - ε)) := by
  have hγ : |r ⬝ᵥ g| ≤ enorm r := by simpa [hg] using abs_dot_le r g
  have hbγ : |b * (r ⬝ᵥ g)| ≤ |b| * enorm r := by
    rw [abs_mul]; exact mul_le_mul_of_nonneg_left hγ (abs_nonneg b)
  have hc : |c| ≤ |c - b * (r ⬝ᵥ g)| + |b| * enorm r := by
    have := abs_sub_abs_le_abs_sub c (b * (r ⬝ᵥ g))
    linarith
  have hoff : |c - b * (r ⬝ᵥ g)| ≤ dev c r g b := le_max_left _ _
  have h1ε : 0 < 1 - ε := by linarith
  by_cases hm : mainVanish ε c r g b
  · have hown := own_le hε0 hg hm
    have : own c r g b ≤ max 1 |b| * enorm r / (1 - ε) := by
      rw [le_div_iff₀ h1ε]; linarith
    have hmax : ε * own c r g b ≤ ε * max 1 (max 1 |b| * enorm r / (1 - ε)) :=
      mul_le_mul_of_nonneg_left (le_trans this (le_max_right _ _)) hε0
    have : |c - b * (r ⬝ᵥ g)| ≤ ε * own c r g b := le_trans hoff hm
    linarith
  · have hdev := (zero_branch_bounds hε0 hv hm).2.1
    have : ε ≤ ε * max 1 (max 1 |b| * enorm r / (1 - ε)) := by
      have := mul_le_mul_of_nonneg_left (le_max_left 1 (max 1 |b| * enorm r / (1 - ε))) hε0
      linarith
    linarith

/-- **A dropped row vanishes only with a small offset.** If `|c|` exceeds
`β ‖r‖ + ε max(1, max(1, β) ‖r‖ / (1 - ε))`, it vanishes on no facet with `|b| ≤ β`. The code's cut
for dropped rows, `|f| ≤ 1e-6` (`has_tiny_row`), and `|f| ≤ 1e-8` (`dropped_zero`), is this only when
`100 ‖r‖ + 1e-9 ≤ 1e-6`: a dropped row with `‖r‖` up to `1e-8 √nt` escapes it (`dropped_gap`). -/
theorem dropped_row_no_vanish {ε β rds c b : ℝ} {r g : κ → ℝ} (hε0 : 0 ≤ ε) (hε1 : ε < 1)
    (hg : enorm g = 1) (hb : |b| ≤ β)
    (hcut : β * enorm r + ε * max 1 (max 1 β * enorm r / (1 - ε)) < |c|) :
    ¬ tabVanish ε rds c r g b := by
  intro hv
  have h := dropped_vanish_offset hε0 hε1 hg hv
  have h1ε : 0 < 1 - ε := by linarith
  have hρ := enorm_nonneg r
  have h1 : |b| * enorm r ≤ β * enorm r := mul_le_mul_of_nonneg_right hb hρ
  have h2 : max 1 |b| * enorm r / (1 - ε) ≤ max 1 β * enorm r / (1 - ε) := by
    apply div_le_div_of_nonneg_right _ h1ε.le
    exact mul_le_mul_of_nonneg_right (max_le_max le_rfl hb) hρ
  have h3 : ε * max 1 (max 1 |b| * enorm r / (1 - ε)) ≤ ε * max 1 (max 1 β * enorm r / (1 - ε)) :=
    mul_le_mul_of_nonneg_left (max_le_max le_rfl h2) hε0
  linarith

/-! ### The two residual windows are not empty -/

/-- The facet of the first example: `g = (1, 0)`, `b = 0`. -/
noncomputable def gK : Fin 2 → ℝ := ![1, 0]
/-- A kept row nearly parallel to the facet: `r = (-1e-5, 5e-10)`, `c = 0`. -/
noncomputable def rK : Fin 2 → ℝ := ![-(1 / 10 ^ 5), 1 / (2 * 10 ^ 9)]

theorem enorm_gK : enorm gK = 1 := by
  simp [enorm, gK, dotProduct, Fin.sum_univ_two]

theorem rK_dot : rK ⬝ᵥ rK = 1 / 10 ^ 10 + 1 / (4 * 10 ^ 18) := by
  simp [rK, dotProduct, Fin.sum_univ_two]; norm_num

theorem enorm_rK_bounds : 1 / 10 ^ 5 ≤ enorm rK ∧ enorm rK ≤ 2 / 10 ^ 5 := by
  constructor
  · rw [enorm, rK_dot]
    rw [show (1:ℝ) / 10 ^ 5 = Real.sqrt ((1 / 10 ^ 5) ^ 2) from (Real.sqrt_sq (by norm_num)).symm]
    exact Real.sqrt_le_sqrt (by norm_num)
  · rw [enorm, rK_dot]
    rw [show (2:ℝ) / 10 ^ 5 = Real.sqrt ((2 / 10 ^ 5) ^ 2) from (Real.sqrt_sq (by norm_num)).symm]
    exact Real.sqrt_le_sqrt (by norm_num)

theorem gK0 : gK 0 = 1 := by simp [gK]
theorem gK1 : gK 1 = 0 := by simp [gK]
theorem rK0 : rK 0 = -(1 / 10 ^ 5) := by simp [rK]
theorem rK1 : rK 1 = 1 / (2 * 10 ^ 9) := by simp [rK]

/-- **The kept-row window is not empty.** The row `rK` with `c = 0` and data scale `rds = 1e5` is
kept (an entry above `1e-8`), not tiny (`‖r‖² ≥ 1e-12`), the facet passes the guard (`|b| = 0`), no
orientation of its unit row is within `1e-6` of the facet's (so the flag can be true), and yet it
passes the tableau test through the identically-zero branch (`dev = 5e-10 ≤ 1e-9`,
`own ≤ 2e-5 ≤ 1e-9 · 1e5`). The full scan finds two vanishing rows where the prelude finds one. -/
theorem kept_zero_gap :
    1 / 10 ^ 8 < |rK 0| ∧ ¬ rK ⬝ᵥ rK < 1 / 10 ^ 12 ∧ |(0:ℝ)| ≤ 100 ∧
      ¬ dupOf (1 / 10 ^ 6) gK (-0) (fun k => -((enorm rK)⁻¹ * rK k)) (0 / enorm rK) ∧
      tabVanish (1 / 10 ^ 9) (10 ^ 5) 0 rK gK 0 := by
  obtain ⟨hlo, hhi⟩ := enorm_rK_bounds
  have hpos : 0 < enorm rK := lt_of_lt_of_le (by norm_num) hlo
  refine ⟨?_, ?_, by norm_num, ?_, ?_⟩
  · rw [rK0]; norm_num
  · rw [rK_dot]; norm_num
  · rintro (⟨_, h⟩ | ⟨_, h⟩)
    · -- coordinate 1: |0 + 5e-10 / ρ| ≤ 1e-6 fails, as ρ ≤ 2e-5
      have h1 := h 1
      simp only [gK1, rK1] at h1
      rw [sub_neg_eq_add, zero_add, abs_of_pos (by positivity), inv_mul_le_iff₀ hpos] at h1
      nlinarith
    · -- coordinate 0: 1 + 1e-5 / ρ is above 1
      have h0 := h 0
      simp only [gK0, rK0] at h0
      have hp : 0 ≤ (enorm rK)⁻¹ * (1 / 10 ^ 5) := by positivity
      have := le_abs_self (1 + -((enorm rK)⁻¹ * -(1 / 10 ^ 5)))
      nlinarith
  · -- the identically-zero branch
    have hγ : rK ⬝ᵥ gK = -(1 / 10 ^ 5) := by simp [rK, gK, dotProduct, Fin.sum_univ_two]
    have hres : rK - (rK ⬝ᵥ gK) • gK = ![0, 1 / (2 * 10 ^ 9)] := by
      rw [hγ]; ext k; fin_cases k <;> simp [rK, gK]
    have hn : enorm (![0, 1 / (2 * 10 ^ 9)] : Fin 2 → ℝ) = 1 / (2 * 10 ^ 9) := by
      simp only [enorm, dotProduct, Fin.sum_univ_two, Matrix.cons_val_zero, Matrix.cons_val_one,
        Matrix.head_cons, mul_zero, zero_add]
      rw [← sq, Real.sqrt_sq (by norm_num)]
    have hdevv : dev 0 rK gK 0 = 1 / (2 * 10 ^ 9) := by
      unfold dev
      rw [hres, hn]
      simp only [zero_mul, sub_zero, abs_zero]
      exact max_eq_right (by norm_num)
    have hownv : own 0 rK gK 0 = enorm rK := by
      unfold own
      simp only [abs_zero, zero_mul, max_self]
      exact max_eq_right (enorm_nonneg _)
    refine ⟨?_, Or.inr ?_⟩
    · rw [hdevv, hownv, max_eq_left (by linarith)]; norm_num
    · rw [hownv]; linarith

/-- The facet of the second example: `g = (3/5, 4/5)`, `b = -100` (the guard allows `|b| ≤ 100`). -/
noncomputable def gD : Fin 2 → ℝ := ![3 / 5, 4 / 5]
/-- A dropped row: `r = -1.25e-8 g = (-7.5e-9, -1e-8)`, every entry at most `1e-8`. -/
noncomputable def rD : Fin 2 → ℝ := ![-(3 / (4 * 10 ^ 8)), -(1 / 10 ^ 8)]

theorem enorm_gD : enorm gD = 1 := by
  simp only [enorm, gD, dotProduct, Fin.sum_univ_two, Matrix.cons_val_zero, Matrix.cons_val_one,
    Matrix.head_cons]
  norm_num

/-- **The dropped-row window is not empty.** The row `rD` with offset `c = 1.25e-6` is dropped as
numerically zero, escapes `has_tiny_row` (`|f| > 1e-6`) and `dropped_zero` (`|f| > 1e-8`), the facet
passes the guard (`|b| = 100`), and the row passes the tableau test in the main branch (it is a
positive multiple, by `1.25e-8`, of the facet's own row: `dev = 0`). The builder never compares it
with the facet, so the flag can be true. -/
theorem dropped_gap (rds : ℝ) :
    (∀ k, |rD k| ≤ 1 / 10 ^ 8) ∧ rD ⬝ᵥ rD < 1 / 10 ^ 12 ∧ 1 / 10 ^ 6 < |(5 / (4 * 10 ^ 6) : ℝ)| ∧
      |(-100 : ℝ)| ≤ 100 ∧ tabVanish (1 / 10 ^ 9) rds (5 / (4 * 10 ^ 6)) rD gD (-100) := by
  have hγ : rD ⬝ᵥ gD = -(5 / (4 * 10 ^ 8)) := by
    simp [rD, gD, dotProduct, Fin.sum_univ_two]; norm_num
  have hres : rD - (rD ⬝ᵥ gD) • gD = 0 := by
    rw [hγ]; ext k; fin_cases k <;> simp [rD, gD] <;> norm_num
  have hdev : dev (5 / (4 * 10 ^ 6)) rD gD (-100) = 0 := by
    unfold dev
    rw [hres, hγ]
    simp [enorm, dotProduct]
    norm_num
  refine ⟨?_, ?_, by norm_num, by norm_num, ?_⟩
  · intro k; fin_cases k <;> simp [rD] <;> norm_num [abs_of_pos]
  · simp [rD, dotProduct, Fin.sum_univ_two]; norm_num
  · have hown := own_nonneg (5 / (4 * 10 ^ 6)) rD gD (-100)
    refine ⟨?_, Or.inl ?_⟩
    · rw [hdev]; exact mul_nonneg (by norm_num) (le_trans zero_le_one (le_max_left _ _))
    · rw [hdev]; exact mul_nonneg (by norm_num) hown

/-! ### Parts A and B together -/

/-- **sat-fast is exact outside the two windows.** Rows `Fin n` of the region tableau, each a law row
`c i + r i · θ` (exact real values) with data scale `rds i`; the scan's verdict of row `i` on the facet
`(g, b)`, `‖g‖ = 1`, is the test `tabVanish` (`hvan`). The prelude accepted; `|b| ≤ 100`. Every slack
row other than `ci` is either kept by the builder, with its unit row within `7e-7` (per coordinate) and
`8e-7 (1 + |b|)` (offset) of the tableau's, not a duplicate of the facet row (`facet_single`), not tiny
(`has_tiny_row`), and outside the kept window (`‖r‖ < 7e-3` and `max(|c|, ‖r‖) ≤ 1e-9 rds`), or
dropped with an offset above the cut of `dropped_row_no_vanish`. Then the elided path reads what the
full scan writes. -/
theorem sat_fast_exact (rowOf : V → Option (Fin n)) (rv : Fin n → V) (isMult : Fin n → Bool)
    (ci : Fin n) (hrow : rowOf (rv ci) = some ci) (s : St n V ℝ) (T : Fin n → Res ℝ)
    (c rds : Fin n → ℝ) (r : Fin n → κ → ℝ) (g : κ → ℝ) (b : ℝ) (hg : enorm g = 1)
    (hb : |b| ≤ 100)
    (hvan : ∀ i, (T i).van = true → tabVanish (1 / 10 ^ 9) (rds i) (c i) (r i) g b)
    (hok : preludeOK isMult T ci)
    (hrows : ∀ i, isMult i = false → i ≠ ci →
      (∃ (eq : κ → ℝ) (fq : ℝ), (∀ k, |eq k + (enorm (r i))⁻¹ * r i k| ≤ 7 / 10 ^ 7) ∧
          |fq - c i / enorm (r i)| ≤ 8 / 10 ^ 7 * (1 + |b|) ∧
          ¬ dupOf (1 / 10 ^ 6) g (-b) eq fq ∧ ¬ r i ⬝ᵥ r i < 1 / 10 ^ 12 ∧
          ¬ (enorm (r i) < 7 / 10 ^ 3 ∧ max |c i| (enorm (r i)) ≤ 1 / 10 ^ 9 * rds i)) ∨
        100 * enorm (r i) + 1 / 10 ^ 9 * max 1 (max 1 100 * enorm (r i) / (1 - 1 / 10 ^ 9)) < |c i|) :
    (scan rowOf T s).zrows = [ci] ∧ (prelude rv isMult T ci s).zrows = [ci] ∧
      (∀ i, (i = ci ∨ isMult i = true) →
        (scan rowOf T s).gam i = (prelude rv isMult T ci s).gam i) ∧
      (scan rowOf T s).gn (rv ci) = (prelude rv isMult T ci s).gn (rv ci) ∧
      (scan rowOf T s).rowsc (rv ci) = (prelude rv isMult T ci s).rowsc (rv ci) := by
  refine elided_reads rowOf rv isMult T ci hrow s hok fun i hm hne => ?_
  have hnot : ¬ tabVanish (1 / 10 ^ 9) (rds i) (c i) (r i) g b := by
    rcases hrows i hm hne with ⟨eq, fq, heq, hfq, hsingle, htiny, hwin⟩ | hcut
    · refine kept_row_no_vanish (β := 100) (τ := 1 / 10 ^ 6) (ρ0 := 7 / 10 ^ 3) (by norm_num)
        (by norm_num) hg hb (by norm_num) htiny heq hfq ?_ ?_ ?_ ?_ hsingle hwin
      · rw [show max (1:ℝ) 100 = 100 by norm_num]; norm_num
      · rw [show max (1:ℝ) 100 = 100 by norm_num]
        have h1b : 0 ≤ 1 + |b| := by positivity
        have hc : (1:ℝ) / 10 ^ 9 * 100 / (1 - 1 / 10 ^ 9) ≤ 2 / 10 ^ 7 := by norm_num
        nlinarith [mul_le_mul_of_nonneg_right hc h1b]
      · norm_num
      · have h1b : 0 ≤ 1 + |b| := by positivity
        have : (1:ℝ) / 10 ^ 9 * (1 + |b|) / (7 / 10 ^ 3) = (1 + |b|) * (1 / (7 * 10 ^ 6)) := by ring
        rw [this]
        nlinarith
    · exact dropped_row_no_vanish (by norm_num) (by norm_num) hg hb hcut
  cases hv : (T i).van
  · rfl
  · exact absurd (hvan i hv) hnot

end SatFast

end Rpopt
