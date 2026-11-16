/-
The Farkas acceptance of lp-cert2 (merged at ed5a1e9; lines at 5ab53dc): `solver/lp_core.rs`
`farkas_accept` (193-289), called by `Data::certificate_holds` (602-647) and `certificate_dense`
(650-673) of the tableau and by `certificate` (`lp_rev.rs` 488-511) of the revised path. The row
tests set the box through `lp_row_binds` (`lp.rs` 110-124, `row_box` 133).

The test runs on the LP as solved: variable `z = x - x0` (the shift point `x0`), rows `A z ≤ b`
with `b = b_orig - A x0`, equality rows marked. It clamps the multipliers (`y_i` free on equality
rows, `max(y_i, 0)` on inequality rows) and accepts when
`b·y + Σ_k |s_k| R_k + γ · absTerms + allow < 0`, `s = Aᵀ y`, `allow = Σ_i |y_i| 1e-9 (1 + |b_i|)`.

* `farkas_accept_sound`: such a `y` excludes every `z` with `|z_k| ≤ R_k` that satisfies the
  inequality rows up to `t_i` and the equality rows up to `t_i`; the code's `t_i` is
  `1e-9 (1 + |b_i|)` (`farkas_accept_code`). `γ · absTerms ≥ 0` only asks for more.
* `farkas_accept_exact`, `farkas_accept_shift`: the exact system, and the unshifted variable.
* `rowBox_covers`, `row_test_sound`: the half-widths of `lp_row_binds` cover the box `[lo, hi]`,
  so an accepted ray in a row test proves that no point of a polytope inside the box puts the row
  at equality.
* `farkas_box_of_accept`: `farkas_box` (the DAQP filter) is the case without equality rows, with
  one `R`, `t = 0` and nothing extra.
* What it does not cover: `farkas_default_box_gap`, a system that the code's full acceptance (the
  old checks and the bound with `R_k = FARKAS_R_DEFAULT = 1e4`) accepts although it is feasible:
  all its points lie at least `1e9` from the shift point.
* Review A1: `a1_old_accepts`, `a1_feasible`: the pre-lp-cert2 test, which
  `lp_small::certificate_revised` (`lp_small.rs` 281-322) still uses, accepts the ray of the audit's
  trace on a feasible LP; `a1_new_refuses`: the merged acceptance refuses every multiplier vector
  on it as soon as the box holds the feasible point `(-1, 1/100)`.
-/
import RpoptProofs.Foundations.Farkas

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

variable {ι κ : Type*} [Fintype ι] [Fintype κ]

/-- `|r · x| ≤ Σ_k |r_k| R_k` when `|x_k| ≤ R_k`: the per-coordinate form of
`dot_le_l1_mul_bound`. -/
theorem dot_ge_neg_weighted (r x R : κ → ℝ) (hx : ∀ k, |x k| ≤ R k) :
    -(∑ k, |r k| * R k) ≤ r ⬝ᵥ x := by
  have : ∀ k, -(|r k| * R k) ≤ r k * x k := by
    intro k
    have h1 : |r k * x k| ≤ |r k| * R k := by
      rw [abs_mul]; exact mul_le_mul_of_nonneg_left (hx k) (abs_nonneg _)
    linarith [neg_abs_le (r k * x k)]
  simp only [dotProduct]
  rw [← Finset.sum_neg_distrib]
  exact Finset.sum_le_sum fun k _ => this k

/-- The multipliers `farkas_accept` checks: the value itself on an equality row, `max(y, 0)` on an
inequality row (`lp_core.rs` 239, 261). -/
noncomputable def clampMult (isEq : ι → Prop) [DecidablePred isEq] (val : ι → ℝ) : ι → ℝ :=
  fun i => if isEq i then val i else max (val i) 0

theorem clampMult_nonneg (isEq : ι → Prop) [DecidablePred isEq] (val : ι → ℝ) :
    ∀ i, ¬ isEq i → 0 ≤ clampMult isEq val i := by
  intro i hi
  have h : clampMult isEq val i = max (val i) 0 := by simp [clampMult, hi]
  rw [h]; exact le_max_right _ _

/-- The bound of the acceptance in exact arithmetic: `b·y + Σ_k |s_k| R_k + Σ_i |y_i| t_i` with
`s = Aᵀ y`. The code's `lhs` is the first two terms, its `allow` the third with
`t_i = 1e-9 (1 + |b_i|)`. -/
def acceptBound (A : Matrix ι κ ℝ) (b : ι → ℝ) (R : κ → ℝ) (t : ι → ℝ) (y : ι → ℝ) : ℝ :=
  y ⬝ᵥ b + ∑ k, |(y ᵥ* A) k| * R k + ∑ i, |y i| * t i

/-- **Soundness of the Farkas acceptance.** If `y_i ≥ 0` on the inequality rows and
`b·y + Σ_k |s_k| R_k + Σ_i |y_i| t_i + extra < 0` with `extra ≥ 0`, no `z` with `|z_k| ≤ R_k`
satisfies the inequality rows up to `t_i` and the equality rows up to `t_i`. -/
theorem farkas_accept_sound (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (y : ι → ℝ) (hy : ∀ i, ¬ isEq i → 0 ≤ y i) (R : κ → ℝ) (t : ι → ℝ) {extra : ℝ}
    (hextra : 0 ≤ extra) (hacc : acceptBound A b R t y + extra < 0) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧ (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + t i) ∧
      ∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ t i := by
  rintro ⟨z, hz, hI, hE⟩
  have hterm : ∀ i, y i * (A *ᵥ z) i ≤ y i * b i + |y i| * t i := by
    intro i
    by_cases he : isEq i
    · have h := hE i he
      have : y i * ((A *ᵥ z) i - b i) ≤ |y i| * t i := by
        calc y i * ((A *ᵥ z) i - b i) ≤ |y i * ((A *ᵥ z) i - b i)| := le_abs_self _
          _ = |y i| * |(A *ᵥ z) i - b i| := abs_mul _ _
          _ ≤ |y i| * t i := mul_le_mul_of_nonneg_left h (abs_nonneg _)
      linarith
    · have h0 := hy i he
      have h := hI i he
      have : y i * (A *ᵥ z) i ≤ y i * (b i + t i) := mul_le_mul_of_nonneg_left h h0
      rw [abs_of_nonneg h0]; linarith
  have h1 : y ⬝ᵥ (A *ᵥ z) ≤ y ⬝ᵥ b + ∑ i, |y i| * t i := by
    simp only [dotProduct]
    rw [← Finset.sum_add_distrib]
    exact Finset.sum_le_sum fun i _ => hterm i
  have h2 := dot_ge_neg_weighted (y ᵥ* A) z R hz
  rw [← dotProduct_mulVec] at h2
  unfold acceptBound at hacc
  linarith

/-- The rounding allowance's sum (`absb` plus `abs_terms`, `lp_core.rs` 242, 264-267):
`Σ_i |b_i y_i| + Σ_k (Σ_i |a_ik y_i|) R_k`, nonnegative when every `R_k ≥ 0`. -/
def absTerms (A : Matrix ι κ ℝ) (b : ι → ℝ) (R : κ → ℝ) (y : ι → ℝ) : ℝ :=
  ∑ i, |b i * y i| + ∑ k, (∑ i, |A i k * y i|) * R k

theorem absTerms_nonneg (A : Matrix ι κ ℝ) (b : ι → ℝ) (R : κ → ℝ) (y : ι → ℝ)
    (hR : ∀ k, 0 ≤ R k) : 0 ≤ absTerms A b R y := by
  unfold absTerms
  refine add_nonneg (Finset.sum_nonneg fun i _ => abs_nonneg _)
    (Finset.sum_nonneg fun k _ => mul_nonneg (Finset.sum_nonneg fun i _ => abs_nonneg _) (hR k))

/-- `FARKAS_MARGIN` (`lp_core.rs` 136). -/
noncomputable def farkasMargin : ℝ := 1 / 10 ^ 9

/-- **The code's acceptance** (`new_ok` of `farkas_accept`, mode 1): with the clamped multipliers,
`R_k ≥ 0`, `γ ≥ 0` and `lhs + γ · abs_terms + allow < 0`, no `z` with `|z_k| ≤ R_k` satisfies the
inequality rows up to `1e-9 (1 + |b_i|)` and the equality rows within `1e-9 (1 + |b_i|)`. -/
theorem farkas_accept_code (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (val : ι → ℝ) (R : κ → ℝ) (hR : ∀ k, 0 ≤ R k) {γ : ℝ} (hγ : 0 ≤ γ)
    (hacc : acceptBound A b R (fun i => farkasMargin * (1 + |b i|)) (clampMult isEq val) +
      γ * absTerms A b R (clampMult isEq val) < 0) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧
      (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + farkasMargin * (1 + |b i|)) ∧
      ∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ farkasMargin * (1 + |b i|) :=
  farkas_accept_sound A b isEq _ (clampMult_nonneg isEq val) R _
    (mul_nonneg hγ (absTerms_nonneg A b R _ hR)) hacc

/-- **The exact system.** With `t ≥ 0` the accepted ray excludes every `z` of the box with
`A_I z ≤ b_I` and `A_E z = b_E`. -/
theorem farkas_accept_exact (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (y : ι → ℝ) (hy : ∀ i, ¬ isEq i → 0 ≤ y i) (R : κ → ℝ) (t : ι → ℝ) (ht : ∀ i, 0 ≤ t i)
    {extra : ℝ} (hextra : 0 ≤ extra) (hacc : acceptBound A b R t y + extra < 0) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧ (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i) ∧
      ∀ i, isEq i → (A *ᵥ z) i = b i := by
  rintro ⟨z, hz, hI, hE⟩
  refine farkas_accept_sound A b isEq y hy R t hextra hacc ⟨z, hz, fun i hi => ?_, fun i hi => ?_⟩
  · linarith [hI i hi, ht i]
  · rw [hE i hi, sub_self, abs_zero]; exact ht i

/-- **The shift.** The LP runs on `z = x - x0` with `b - A x0`; an accepted ray excludes every `x`
with `|x_k - x0_k| ≤ R_k` that satisfies the original rows up to `t`. -/
theorem farkas_accept_shift (A : Matrix ι κ ℝ) (b : ι → ℝ) (x0 : κ → ℝ) (isEq : ι → Prop)
    [DecidablePred isEq] (y : ι → ℝ) (hy : ∀ i, ¬ isEq i → 0 ≤ y i) (R : κ → ℝ) (t : ι → ℝ)
    {extra : ℝ} (hextra : 0 ≤ extra) (hacc : acceptBound A (b - A *ᵥ x0) R t y + extra < 0) :
    ¬ ∃ x : κ → ℝ, (∀ k, |x k - x0 k| ≤ R k) ∧ (∀ i, ¬ isEq i → (A *ᵥ x) i ≤ b i + t i) ∧
      ∀ i, isEq i → |(A *ᵥ x) i - b i| ≤ t i := by
  rintro ⟨x, hx, hI, hE⟩
  have hAz : ∀ i, (A *ᵥ (x - x0)) i = (A *ᵥ x) i - (A *ᵥ x0) i := by
    intro i; rw [mulVec_sub]; rfl
  refine farkas_accept_sound A (b - A *ᵥ x0) isEq y hy R t hextra hacc
    ⟨x - x0, fun k => hx k, fun i hi => ?_, fun i hi => ?_⟩
  · rw [hAz i, Pi.sub_apply]; linarith [hI i hi]
  · rw [hAz i, Pi.sub_apply]
    have : (A *ᵥ x) i - (A *ᵥ x0) i - (b i - (A *ᵥ x0) i) = (A *ᵥ x) i - b i := by ring
    rw [this]; exact hE i hi

/-- The half-width of `lp_row_binds` (`lp.rs` 114) covers the box: `lo ≤ θ ≤ hi` gives
`|θ - x0| ≤ max(|x0 - lo|, |hi - x0|) (1 + 1e-9) + 1e-9`. -/
theorem rowBox_covers {lo hi x0 θ : ℝ} (h : lo ≤ θ ∧ θ ≤ hi) :
    |θ - x0| ≤ max |x0 - lo| |hi - x0| * (1 + 1 / 10 ^ 9) + 1 / 10 ^ 9 := by
  have hm : |θ - x0| ≤ max |x0 - lo| |hi - x0| := by
    rcases le_total x0 θ with hx | hx
    · rw [abs_of_nonneg (by linarith)]
      exact le_max_of_le_right (le_trans (by linarith [h.2]) (le_abs_self _))
    · rw [abs_of_nonpos (by linarith)]
      exact le_max_of_le_left (le_trans (by linarith [h.1]) (le_abs_self _))
  have h0 : 0 ≤ max |x0 - lo| |hi - x0| := le_max_of_le_left (abs_nonneg _)
  nlinarith

/-- **A row test is a proof inside its box.** If every point of the system lies in `[lo, hi]`
(the box `row_box` declares) and the ray is accepted with the half-widths of `lp_row_binds` about
the shift point `x0`, the system has no point: the row tested at equality does not bind. -/
theorem row_test_sound (A : Matrix ι κ ℝ) (b : ι → ℝ) (x0 lo hi : κ → ℝ) (isEq : ι → Prop)
    [DecidablePred isEq] (y : ι → ℝ) (hy : ∀ i, ¬ isEq i → 0 ≤ y i) (t : ι → ℝ)
    (ht : ∀ i, 0 ≤ t i) {extra : ℝ} (hextra : 0 ≤ extra)
    (hbox : ∀ x : κ → ℝ, (∀ i, ¬ isEq i → (A *ᵥ x) i ≤ b i) → (∀ i, isEq i → (A *ᵥ x) i = b i) →
      ∀ k, lo k ≤ x k ∧ x k ≤ hi k)
    (hacc : acceptBound A (b - A *ᵥ x0)
      (fun k => max |x0 k - lo k| |hi k - x0 k| * (1 + 1 / 10 ^ 9) + 1 / 10 ^ 9) t y + extra < 0) :
    ¬ ∃ x : κ → ℝ, (∀ i, ¬ isEq i → (A *ᵥ x) i ≤ b i) ∧ ∀ i, isEq i → (A *ᵥ x) i = b i := by
  rintro ⟨x, hI, hE⟩
  refine farkas_accept_shift A b x0 isEq y hy _ t hextra hacc
    ⟨x, fun k => rowBox_covers (hbox x hI hE k), fun i hi => ?_, fun i hi => ?_⟩
  · linarith [hI i hi, ht i]
  · rw [hE i hi, sub_self, abs_zero]; exact ht i

/-- **`farkas_box` is a special case**: no equality rows, one `R`, `t = 0`, nothing extra. -/
theorem farkas_box_of_accept (A : Matrix ι κ ℝ) (b : ι → ℝ) {p : ι → ℝ} (hp : ∀ i, 0 ≤ p i)
    {R : ℝ} (hcert : p ⬝ᵥ b + (∑ k, |(p ᵥ* A) k|) * R < 0) :
    ¬ ∃ x : κ → ℝ, (∀ k, |x k| ≤ R) ∧ ∀ i, (A *ᵥ x) i ≤ b i := by
  rintro ⟨x, hx, hAx⟩
  have hacc : acceptBound A b (fun _ => R) (fun _ => 0) p + 0 < 0 := by
    simp only [acceptBound, mul_zero, Finset.sum_const_zero, add_zero]
    rw [← Finset.sum_mul]; exact hcert
  exact farkas_accept_exact A b (fun _ => False) p (fun i _ => hp i) (fun _ => R) (fun _ => 0)
    (fun _ => le_rfl) le_rfl hacc ⟨x, hx, fun i _ => hAx i, fun i h => h.elim⟩

/-! ### What the acceptance does not cover -/

/-- The pre-lp-cert2 acceptance (old `certificate_holds`; `lp_small::certificate_revised`, 301-321,
unchanged): multipliers at least `-1e-9 Σ|y|`, residual at most `1e-9 Σ|y| amax`, and
`b·y < -1e-12 Σ|y|` (inequality rows only). -/
def oldAccept (A : Matrix ι κ ℝ) (b y : ι → ℝ) (amax : ℝ) : Prop :=
  (∀ i, -(1 / 10 ^ 9) * (∑ j, |y j|) ≤ y i) ∧
    (∀ k, |(y ᵥ* A) k| ≤ 1 / 10 ^ 9 * (∑ j, |y j|) * amax) ∧
    y ⬝ᵥ b < -(1 / 10 ^ 12) * ∑ j, |y j|

/-- The merged acceptance on a system without equality rows: the old checks (`old_ok`), a nonzero
clamped vector (`ycs > 0`) and the bound (`new_ok`), `γ = 1e-15 (cnt + 4)`. -/
def codeAccept (A : Matrix ι κ ℝ) (b : ι → ℝ) (R : κ → ℝ) (y : ι → ℝ) (amax γ : ℝ) : Prop :=
  oldAccept A b y amax ∧ 0 < ∑ i, |max (y i) 0| ∧
    acceptBound A b R (fun i => farkasMargin * (1 + |b i|)) (fun i => max (y i) 0) +
      γ * absTerms A b R (fun i => max (y i) 0) < 0

/-- Rows `z₁ ≤ 0` and `-z₁ + 1e-9 z₂ ≤ -1`. -/
noncomputable def gapA : Matrix (Fin 2) (Fin 2) ℝ := !![1, 0; -1, 1 / 10 ^ 9]
noncomputable def gapB : Fin 2 → ℝ := ![0, -1]

/-- **The box is an assumption.** With `R = FARKAS_R_DEFAULT = 1e4` on both variables, the merged
acceptance (old checks and bound, `γ = 6e-15` for two multipliers) accepts `y = (1, 1)` on a
feasible system: `(0, -1e9)` satisfies both rows, and every feasible point has `z₂ ≤ -1e9`. -/
theorem farkas_default_box_gap :
    codeAccept gapA gapB ![10 ^ 4, 10 ^ 4] ![1, 1] 1 (6 / 10 ^ 15) ∧
      ∀ i, (gapA *ᵥ ![0, -(10 ^ 9)]) i ≤ gapB i := by
  refine ⟨⟨⟨?_, ?_, ?_⟩, ?_, ?_⟩, ?_⟩
  · intro i; fin_cases i <;> norm_num
  · intro k; fin_cases k <;>
      norm_num [gapA, Matrix.vecMul, dotProduct, Fin.sum_univ_two]
  · norm_num [gapB, dotProduct, Fin.sum_univ_two]
  · norm_num [Fin.sum_univ_two]
  · norm_num [acceptBound, absTerms, farkasMargin, gapA, gapB, Matrix.vecMul, dotProduct,
      Fin.sum_univ_two]
  · intro i; fin_cases i <;> norm_num [gapA, gapB, Matrix.mulVec, dotProduct, Fin.sum_univ_two]

/-- The LP of review A1: rows `1e8 t₁ ≤ -5e7`, `0.05 t₁ + t₂ ≤ -0.03`, `-t₂ ≤ 0`. -/
noncomputable def a1A : Matrix (Fin 3) (Fin 2) ℝ := !![10 ^ 8, 0; 1 / 20, 1; 0, -1]
noncomputable def a1B : Fin 3 → ℝ := ![-(5 * 10 ^ 7), -(3 / 100), 0]
/-- The ray `lp_small`'s simplex ends with on it: `y_e = 1` for row 3, `y_B = -u = (-5e-10, 1)`. -/
noncomputable def a1Y : Fin 3 → ℝ := ![-(5 / 10 ^ 10), 1, 1]

/-- **A1 survives in `lp_small`**: the old test accepts the ray (`amax = 1e8`). -/
theorem a1_old_accepts : oldAccept a1A a1B a1Y (10 ^ 8) := by
  refine ⟨?_, ?_, ?_⟩
  · intro i; fin_cases i <;> norm_num [a1Y, Fin.sum_univ_three]
  · intro k; fin_cases k <;>
      norm_num [a1A, a1Y, Matrix.vecMul, dotProduct, Fin.sum_univ_three]
  · norm_num [a1B, a1Y, dotProduct, Fin.sum_univ_three]

/-- The LP of A1 is feasible: `(-1, 1/100)` satisfies its three rows (with slack). -/
theorem a1_feasible : ∀ i, (a1A *ᵥ ![-1, 1 / 100]) i ≤ a1B i := by
  intro i; fin_cases i <;> norm_num [a1A, a1B, Matrix.mulVec, dotProduct, Fin.sum_univ_two]

/-- **The merged acceptance refuses every ray on A1's LP** once the box about the shift point
`0` holds `(-1, 1/100)`, for any tolerances `t ≥ 0` and any extra term `≥ 0`. -/
theorem a1_new_refuses (val : Fin 3 → ℝ) (R : Fin 2 → ℝ) (hR0 : 1 ≤ R 0) (hR1 : 1 / 100 ≤ R 1)
    (t : Fin 3 → ℝ) (ht : ∀ i, 0 ≤ t i) {extra : ℝ} (hextra : 0 ≤ extra) :
    ¬ acceptBound a1A a1B R t (clampMult (fun _ => False) val) + extra < 0 := by
  intro hacc
  refine farkas_accept_exact a1A a1B (fun _ => False) _ (clampMult_nonneg _ val) R t ht hextra hacc
    ⟨![-1, 1 / 100], fun k => ?_, fun i _ => a1_feasible i, fun i h => h.elim⟩
  fin_cases k
  · simpa using hR0
  · simpa [abs_of_pos] using hR1

end Rpopt
